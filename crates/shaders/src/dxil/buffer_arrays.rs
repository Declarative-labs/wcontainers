//! Arrays of constant and structured buffers (`ConstantBuffer<T> b[4]`, `StructuredBuffer<T> s[]`),
//! which the reader takes as one buffer holding an array of blocks: WebGPU has no binding arrays, so
//! each element becomes a buffer of its own at its own register, as `arrays` does for textures. A
//! pointer into an element picked by a constant points into that buffer; each load, store, atomic
//! operation and length taken through an element picked at run time is a call of a function that
//! switches on the index and uses the element it names.

use super::arrays::{
    array_length, case_value, constant, constant_index, copy_constant, is_signed, refused,
    typing_copy, unemit,
};
use super::{Placed, Resources, each_block, functions_first, place_calls};
use crate::ConvertError;
use alloc::vec::Vec;
use naga::{
    AddressSpace, AtomicFunction, Block, Expression, Function, FunctionArgument, FunctionResult,
    GlobalVariable, Handle, LocalVariable, Module, Range, ResourceBinding, Scalar, Span, Statement,
    SwitchCase, Type, TypeInner,
};
use wcontainers_gpu::reflect::VariantKey;

type Result<T> = core::result::Result<T, ConvertError>;

/// Why a module is malformed: an atomic operation's result is another expression.
const NOT_AN_ATOMIC_RESULT: &str = "an atomic operation's result of another kind";

/// One step from a block's pointer towards the pointer used: a member or element by a constant, or
/// an element at an index expression.
#[derive(Clone, Copy)]
enum Step {
    Constant(u32),
    Index(Handle<Expression>),
}

/// A pointer through an element picked at run time: the array, the index and the steps after it.
#[derive(Clone)]
struct Chain {
    array: usize,
    index: Handle<Expression>,
    steps: Vec<Step>,
}

/// What is done through such a pointer.
#[derive(Clone, Copy)]
enum Operation {
    Load,
    Length,
    Store {
        value: Handle<Expression>,
    },
    Atomic {
        fun: AtomicFunction,
        value: Handle<Expression>,
        result: Option<Handle<Expression>>,
    },
}

/// One use through an element picked at run time, made a call of a helper.
struct Use {
    /// The function (index into functions, then entry points).
    function: usize,
    /// The load or length the call's result stands for; none for a statement.
    user: Option<Handle<Expression>>,
    chain: Chain,
    operation: Operation,
    /// The operands passed (the index first), with their types; the rest are constants copied in.
    passed: Vec<(Handle<Expression>, Handle<Type>)>,
    result: Option<Handle<Type>>,
    signed: bool,
}

/// The pointer a statement stores or operates through.
fn pointer_of(s: &Statement) -> Option<Handle<Expression>> {
    match *s {
        Statement::Store { pointer, .. } | Statement::Atomic { pointer, .. } => Some(pointer),
        _ => None,
    }
}

/// Splits every array of constant or structured buffers into its elements, numbered after the
/// resources `resources` lists (an array declared without a length sized by
/// `VariantKey::register_ranges`), and rewrites the uses. `typed` gives the copy of a function its
/// expressions are typed in. Moves the module's functions and compacts it.
pub(super) fn split(
    module: &mut Module,
    resources: &mut Resources,
    variant: &VariantKey,
    typed: impl Fn(&Module, &Function) -> Result<Function>,
) -> Result<()> {
    let found: Vec<_> = module
        .global_variables
        .iter()
        .filter_map(|(g, v)| {
            let binding = v.binding?;
            if !matches!(
                v.space,
                AddressSpace::Uniform | AddressSpace::Storage { .. }
            ) {
                return None;
            }
            match module.types[v.ty].inner {
                TypeInner::Array { base, size, .. }
                    if matches!(module.types[base].inner, TypeInner::Struct { .. }) =>
                {
                    Some((g, binding, base, size))
                }
                _ => None,
            }
        })
        .collect();
    if found.is_empty() {
        return Ok(());
    }
    let mut arrays: Vec<(Handle<GlobalVariable>, Vec<Handle<GlobalVariable>>)> = Vec::new();
    for (g, binding, base, size) in found {
        let &[class, space, register] = resources
            .get(binding.binding as usize)
            .ok_or(ConvertError::Malformed(super::PAST_THE_LIST.into()))?;
        let n = array_length(variant, class, space, register, size)?;
        let first = resources.len() as u32;
        resources.extend((0..n).map(|i| [class, space, register + i]));
        let array = module.global_variables[g].clone();
        let elements = (first..first + n)
            .map(|b| {
                module.global_variables.append(
                    GlobalVariable {
                        binding: Some(ResourceBinding {
                            group: binding.group,
                            binding: b,
                        }),
                        ty: base,
                        ..array.clone()
                    },
                    Span::UNDEFINED,
                )
            })
            .collect();
        arrays.push((g, elements));
    }
    let n = module.functions.len();
    let all = super::all_functions(module);
    // Accesses picked by constants (function, expression, element), run-time picks (function,
    // expression), and every pointer through a run-time pick, per function.
    let mut fixed = Vec::new();
    let mut picks = Vec::new();
    let mut through: Vec<Vec<Option<Chain>>> = Vec::new();
    let mut uses = Vec::new();
    for (i, f) in all.iter().enumerate() {
        let array_of = |e: Handle<Expression>| match f.expressions[e] {
            Expression::GlobalVariable(g) => arrays.iter().position(|a| a.0 == g),
            _ => None,
        };
        let mut chains: Vec<Option<Chain>> = alloc::vec![None; f.expressions.len()];
        for (h, e) in f.expressions.iter() {
            let (base, step) = match *e {
                Expression::Access { base, index } => (
                    base,
                    constant_index(module, f, index).map_or(Step::Index(index), Step::Constant),
                ),
                Expression::AccessIndex { base, index } => (base, Step::Constant(index)),
                _ => continue,
            };
            if let Some(a) = array_of(base) {
                match step {
                    Step::Constant(k) => {
                        let element = *arrays[a].1.get(k as usize).ok_or(refused())?;
                        fixed.push((i, h, element));
                    }
                    Step::Index(index) => {
                        picks.push((i, h, a));
                        chains[h.index()] = Some(Chain {
                            array: a,
                            index,
                            steps: Vec::new(),
                        });
                    }
                }
            } else if let Some(c) = &chains[base.index()] {
                let mut c = c.clone();
                c.steps.push(step);
                chains[h.index()] = Some(c);
            }
        }
        // Loads and lengths, then stores and atomic operations in the order `each_block` meets them;
        // a pointer passed to a function is refused.
        let mut here = Vec::new();
        for (h, e) in f.expressions.iter() {
            let (pointer, operation) = match *e {
                Expression::Load { pointer } => (pointer, Operation::Load),
                Expression::ArrayLength(pointer) => (pointer, Operation::Length),
                _ => continue,
            };
            if let Some(c) = &chains[pointer.index()] {
                here.push((Some(h), c.clone(), operation));
            }
        }
        let mut body = f.body.clone();
        let mut passed_pointer = false;
        each_block(&mut body, &mut |block| {
            for s in block.iter() {
                if let Statement::Call { arguments, .. } = s {
                    passed_pointer |= arguments.iter().any(|a| chains[a.index()].is_some());
                }
                let Some(c) = pointer_of(s).and_then(|p| chains[p.index()].as_ref()) else {
                    continue;
                };
                let operation = match *s {
                    Statement::Store { value, .. } => Operation::Store { value },
                    Statement::Atomic {
                        fun, value, result, ..
                    } => Operation::Atomic { fun, value, result },
                    _ => unreachable!("pointer_of names stores and atomic operations"),
                };
                here.push((None, c.clone(), operation));
            }
        });
        if passed_pointer {
            return Err(refused());
        }
        if !here.is_empty() {
            uses.extend(typed_uses(module, f, i, here, &typed)?);
        }
        through.push(chains);
    }
    let mut built = Vec::new();
    for u in &uses {
        built.push(helper(&all[u.function], u, &arrays[u.chain.array].1));
    }
    let (helpers, moved) = functions_first(module, |module| -> Vec<Handle<Function>> {
        built
            .into_iter()
            .map(|h| module.functions.append(h, Span::UNDEFINED))
            .collect()
    });
    for (i, chains) in through.iter().enumerate() {
        let f = match moved.get(i) {
            Some(&h) => &mut module.functions[h],
            None => &mut module.entry_points[i - n].function,
        };
        let mut dead = Vec::new();
        for &(j, h, element) in &fixed {
            if j == i {
                *f.expressions.get_mut(h) = Expression::GlobalVariable(element);
                dead.push(h);
            }
        }
        let here: Vec<_> = uses
            .iter()
            .zip(&helpers)
            .filter(|(u, _)| u.function == i)
            .collect();
        // Statements, in the order they were found.
        let mut statements = here.iter().filter(|(u, _)| u.user.is_none());
        let mut results = Vec::new();
        each_block(&mut f.body, &mut |block| {
            for s in block.iter_mut() {
                if !pointer_of(s).is_some_and(|p| chains[p.index()].is_some()) {
                    continue;
                }
                let &(u, &function) = statements.next().expect("one use a statement");
                let result = match u.operation {
                    Operation::Atomic { result, .. } => result,
                    _ => None,
                };
                results.extend(result.map(|r| (r, function)));
                *s = Statement::Call {
                    function,
                    arguments: u.passed.iter().map(|p| p.0).collect(),
                    result,
                };
            }
        });
        for (r, function) in results {
            *f.expressions.get_mut(r) = Expression::CallResult(function);
        }
        let calls: Vec<Placed> = here
            .iter()
            .filter_map(|&(u, &function)| {
                Some(Placed {
                    result: u.user?,
                    function,
                    arguments: u.passed.iter().map(|p| p.0).collect(),
                    pre: None,
                })
            })
            .collect();
        place_calls(f, &calls);
        unemit(&mut f.body, &dead);
    }
    // Drops the arrays, now unused.
    naga::compact::compact(module, naga::compact::KeepUnused::No);
    Ok(())
}

/// The uses `here` (the load or length a call stands for, the chain, the operation) of function `i`
/// with the types of their passed operands and results.
fn typed_uses(
    module: &mut Module,
    f: &Function,
    i: usize,
    here: Vec<(Option<Handle<Expression>>, Chain, Operation)>,
    typed: &impl Fn(&Module, &Function) -> Result<Function>,
) -> Result<Vec<Use>> {
    let typing = typing_copy(module, f, typed)?;
    let mut typifier = naga::front::Typifier::new();
    let ctx =
        naga::proc::ResolveContext::with_locals(module, &typing.local_variables, &typing.arguments);
    let mut inner = |e: Handle<Expression>| -> Result<TypeInner> {
        typifier
            .grow(e, &typing.expressions, &ctx)
            .map_err(|e| ConvertError::Malformed(alloc::format!("{e}")))?;
        Ok(typifier.get(e, &module.types).clone())
    };
    use naga::proc::TypeResolution as Given;
    let mut plans = Vec::new();
    for (user, chain, operation) in here {
        let mut wanted = alloc::vec![chain.index];
        wanted.extend(chain.steps.iter().filter_map(|s| match *s {
            Step::Index(e) => Some(e),
            Step::Constant(_) => None,
        }));
        match operation {
            Operation::Store { value } | Operation::Atomic { value, .. } => wanted.push(value),
            Operation::Load | Operation::Length => {}
        }
        if let Operation::Atomic {
            fun: AtomicFunction::Exchange {
                compare: Some(compare),
            },
            ..
        } = operation
        {
            wanted.push(compare);
        }
        wanted.retain(|&e| e == chain.index || !constant(f, e));
        let passed = wanted
            .iter()
            .map(|&e| Ok((e, inner(e)?)))
            .collect::<Result<Vec<_>>>()?;
        let result = match operation {
            Operation::Load => Some(Given::Value(inner(user.expect("a load"))?)),
            Operation::Length => Some(Given::Value(TypeInner::Scalar(Scalar::U32))),
            Operation::Atomic {
                result: Some(r), ..
            } => match f.expressions[r] {
                // The type itself: an exchange's is a structure of its own name.
                Expression::AtomicResult { ty, .. } => Some(Given::Handle(ty)),
                _ => {
                    return Err(ConvertError::Malformed(NOT_AN_ATOMIC_RESULT.into()));
                }
            },
            Operation::Atomic { .. } | Operation::Store { .. } => None,
        };
        plans.push((user, chain, operation, passed, result));
    }
    let mut ty = |inner| {
        module
            .types
            .insert(Type { name: None, inner }, Span::UNDEFINED)
    };
    Ok(plans
        .into_iter()
        .map(|(user, chain, operation, passed, result)| {
            let signed = is_signed(&passed[0].1);
            Use {
                function: i,
                user,
                chain,
                operation,
                passed: passed.into_iter().map(|(e, t)| (e, ty(t))).collect(),
                result: result.map(|given| match given {
                    Given::Handle(ty) => ty,
                    Given::Value(inner) => ty(inner),
                }),
                signed,
            }
        })
        .collect())
}

/// The helper for one use: its arguments are the index and the passed operands; a switch on the
/// index runs the operation through the element it names (the last for any index past the array,
/// which Direct3D leaves undefined).
fn helper(f: &Function, u: &Use, elements: &[Handle<GlobalVariable>]) -> Function {
    let mut h = Function {
        arguments: u
            .passed
            .iter()
            .map(|&(_, ty)| FunctionArgument {
                name: None,
                ty,
                binding: None,
            })
            .collect(),
        result: u.result.map(|ty| FunctionResult { ty, binding: None }),
        ..Default::default()
    };
    let args: Vec<_> = (0..u.passed.len() as u32)
        .map(|i| {
            h.expressions
                .append(Expression::FunctionArgument(i), Span::UNDEFINED)
        })
        .collect();
    let operand =
        |h: &mut Function, e: Handle<Expression>| match u.passed.iter().position(|p| p.0 == e) {
            Some(i) => args[i],
            None => copy_constant(f, h, e),
        };
    let steps: Vec<_> = u
        .chain
        .steps
        .iter()
        .map(|s| match *s {
            Step::Constant(k) => Step::Constant(k),
            Step::Index(e) => Step::Index(operand(&mut h, e)),
        })
        .collect();
    let operation = match u.operation {
        Operation::Store { value } => Operation::Store {
            value: operand(&mut h, value),
        },
        Operation::Atomic { fun, value, result } => Operation::Atomic {
            fun: match fun {
                AtomicFunction::Exchange {
                    compare: Some(compare),
                } => AtomicFunction::Exchange {
                    compare: Some(operand(&mut h, compare)),
                },
                fun => fun,
            },
            value: operand(&mut h, value),
            result,
        },
        other => other,
    };
    let local = u.result.map(|ty| {
        let var = h.local_variables.append(
            LocalVariable {
                name: None,
                ty,
                init: None,
            },
            Span::UNDEFINED,
        );
        h.expressions
            .append(Expression::LocalVariable(var), Span::UNDEFINED)
    });
    let mut cases = Vec::new();
    for (k, &element) in elements.iter().enumerate() {
        let mut body = Block::new();
        let mut pointer = h
            .expressions
            .append(Expression::GlobalVariable(element), Span::UNDEFINED);
        let mut emitted = Vec::new();
        let mut emit = |h: &mut Function, e| {
            let e = h.expressions.append(e, Span::UNDEFINED);
            emitted.push(e);
            e
        };
        for &step in &steps {
            pointer = emit(
                &mut h,
                match step {
                    Step::Constant(index) => Expression::AccessIndex {
                        base: pointer,
                        index,
                    },
                    Step::Index(index) => Expression::Access {
                        base: pointer,
                        index,
                    },
                },
            );
        }
        let value = match operation {
            Operation::Load => Some(emit(&mut h, Expression::Load { pointer })),
            Operation::Length => Some(emit(&mut h, Expression::ArrayLength(pointer))),
            Operation::Store { .. } | Operation::Atomic { .. } => None,
        };
        if let (Some(&first), Some(&last)) = (emitted.first(), emitted.last()) {
            body.push(
                Statement::Emit(Range::new_from_bounds(first, last)),
                Span::UNDEFINED,
            );
        }
        let value = match operation {
            Operation::Store { value } => {
                body.push(Statement::Store { pointer, value }, Span::UNDEFINED);
                None
            }
            Operation::Atomic { fun, value, result } => {
                let result = result.map(|r| {
                    h.expressions
                        .append(f.expressions[r].clone(), Span::UNDEFINED)
                });
                body.push(
                    Statement::Atomic {
                        pointer,
                        fun,
                        value,
                        result,
                    },
                    Span::UNDEFINED,
                );
                result
            }
            Operation::Load | Operation::Length => value,
        };
        if let (Some(pointer), Some(value)) = (local, value) {
            body.push(Statement::Store { pointer, value }, Span::UNDEFINED);
        }
        cases.push(SwitchCase {
            value: case_value(k, elements.len(), u.signed),
            body,
            fall_through: false,
        });
    }
    h.body.push(
        Statement::Switch {
            selector: args[0],
            cases,
        },
        Span::UNDEFINED,
    );
    if let Some(pointer) = local {
        let load = h
            .expressions
            .append(Expression::Load { pointer }, Span::UNDEFINED);
        h.body.push(
            Statement::Emit(Range::new_from_bounds(load, load)),
            Span::UNDEFINED,
        );
        h.body
            .push(Statement::Return { value: Some(load) }, Span::UNDEFINED);
    }
    h
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ir::class::STORAGE;

    /// A compute program over an array of four storage blocks of four words at binding 0, whose
    /// entry point runs `body` with `i` its invocation index, beside an array of four plain words at
    /// binding 1; the resource list holds both (unordered access views at registers 0 and 4).
    fn program(body: &str) -> Module {
        naga::front::wgsl::parse_str(&alloc::format!(
            "struct Block {{ v: array<u32, 4>, }}
             @group(0) @binding(0) var<storage, read_write> b: array<Block, 4>;
             @group(0) @binding(1) var<storage, read_write> words: array<u32, 4>;
             fn take(x: u32) {{}}
             @compute @workgroup_size(1) fn main(@builtin(local_invocation_index) i: u32) {{ {body} }}"
        ))
        .expect("parses")
    }

    fn split_program(module: &mut Module) -> Result<Resources> {
        let mut resources: Resources = alloc::vec![[STORAGE, 0, 0], [STORAGE, 0, 4]];
        split(module, &mut resources, &VariantKey::default(), |_, f| {
            Ok(f.clone())
        })?;
        Ok(resources)
    }

    /// The store of each helper made: its pointer's element binding, the steps after it, and its
    /// value, per case.
    fn stores(m: &Module, h: &Function) -> Vec<(u32, Vec<u32>, Expression)> {
        let Some(Statement::Switch { cases, .. }) = h.body.iter().next() else {
            panic!("no switch");
        };
        cases
            .iter()
            .map(|c| {
                let (pointer, value) = c
                    .body
                    .iter()
                    .find_map(|s| match *s {
                        Statement::Store { pointer, value } => Some((pointer, value)),
                        _ => None,
                    })
                    .expect("a store");
                let mut steps = Vec::new();
                let mut p = pointer;
                let binding = loop {
                    match h.expressions[p] {
                        Expression::AccessIndex { base, index } => {
                            steps.push(index);
                            p = base;
                        }
                        Expression::GlobalVariable(g) => {
                            break m.global_variables[g].binding.expect("bound").binding;
                        }
                        ref e => panic!("{e:?}"),
                    }
                };
                steps.reverse();
                (binding, steps, h.expressions[value].clone())
            })
            .collect()
    }

    /// Each element of the array of blocks becomes a buffer bound after the resource list (bindings
    /// 2 to 5, registers 0 to 3); a store of a value made at run time through an element picked at
    /// run time is a helper taking the index and the value, storing the value (argument 1) through
    /// element k's word 1 in case k; a store of a constant one takes only the index and stores the
    /// constant. The array of plain words is no array of blocks and stays as it is.
    #[test]
    fn stores_through_a_pick_store_their_own_value_in_each_element() {
        let mut m = program("b[i].v[1] = i + 1u; b[i].v[2] = 7u; words[i] = 3u;");
        let resources = split_program(&mut m).expect("split");
        assert_eq!(
            resources,
            [
                [STORAGE, 0, 0],
                [STORAGE, 0, 4],
                [STORAGE, 0, 0],
                [STORAGE, 0, 1],
                [STORAGE, 0, 2],
                [STORAGE, 0, 3]
            ]
        );
        let words: Vec<_> = m
            .global_variables
            .iter()
            .filter(|(_, v)| v.binding.is_some_and(|b| b.binding == 1))
            .map(|(_, v)| m.types[v.ty].inner.clone())
            .collect();
        assert!(matches!(words[..], [TypeInner::Array { .. }]), "{words:?}");
        let helpers: Vec<&Function> = m
            .functions
            .iter()
            .map(|(_, f)| f)
            .filter(|f| matches!(f.body.iter().next(), Some(Statement::Switch { .. })))
            .collect();
        let [run_time, constant_value] = helpers[..] else {
            panic!("{} helpers", helpers.len());
        };
        assert_eq!(run_time.arguments.len(), 2);
        assert_eq!(
            stores(&m, run_time),
            (2..6)
                .map(|b| (b, alloc::vec![0, 1], Expression::FunctionArgument(1)))
                .collect::<Vec<_>>()
        );
        assert_eq!(constant_value.arguments.len(), 1);
        assert_eq!(
            stores(&m, constant_value),
            (2..6)
                .map(|b| (
                    b,
                    alloc::vec![0, 2],
                    Expression::Literal(naga::Literal::U32(7))
                ))
                .collect::<Vec<_>>()
        );
    }

    /// A pointer through an element picked at run time passed to a function is refused; a word
    /// loaded through it and passed is not.
    #[test]
    fn a_pointer_through_a_pick_passed_to_a_function_is_refused() {
        for (passes_pointer, want) in [(true, Err(refused())), (false, Ok(()))] {
            let mut m = program("let w = b[i].v[1]; take(w);");
            let f = &mut m.entry_points[0].function;
            let (pointer, word) = f
                .expressions
                .iter()
                .find_map(|(h, e)| match *e {
                    Expression::Load { pointer } => Some((pointer, h)),
                    _ => None,
                })
                .expect("a load");
            let argument = if passes_pointer { pointer } else { word };
            let call = f
                .body
                .iter_mut()
                .find_map(|s| match s {
                    Statement::Call { arguments, .. } => Some(arguments),
                    _ => None,
                })
                .expect("a call");
            call[0] = argument;
            assert_eq!(
                split_program(&mut m).map(|_| ()),
                want,
                "pointer passed: {passes_pointer}"
            );
        }
    }

    /// A buffer picked at a signed index is picked by a switch of signed cases, and at an unsigned one of
    /// unsigned cases, as naga's validator asks, for a load, a store and an atomic operation alike.
    #[test]
    fn a_pick_switches_on_its_indexs_own_kind() {
        for (index, signed) in [("i", false), ("bitcast<i32>(i)", true)] {
            let mut m = program(&alloc::format!(
                "let n = {index}; b[n].v[1] = 5u; words[0] = b[n].v[2];"
            ));
            split_program(&mut m).expect("split");
            crate::validate(&m).unwrap_or_else(|e| panic!("{e}"));
            let switches: Vec<Vec<naga::SwitchValue>> = m
                .functions
                .iter()
                .filter_map(|(_, f)| match f.body.iter().next() {
                    Some(Statement::Switch { cases, .. }) => {
                        Some(cases.iter().map(|c| c.value).collect())
                    }
                    _ => None,
                })
                .collect();
            assert_eq!(switches.len(), 2);
            let case = |k: u32| match signed {
                true => naga::SwitchValue::I32(k as i32),
                false => naga::SwitchValue::U32(k),
            };
            for cases in switches {
                assert_eq!(
                    cases,
                    [case(0), case(1), case(2), naga::SwitchValue::Default]
                );
            }
        }
    }

    /// A word of a buffer picked at run time is exchanged where it holds what the program compares it with, a value made
    /// at run time too: the picked element's word alone, and what it held is what the program goes on with.
    #[test]
    fn a_picked_buffers_word_is_exchanged_where_it_compares() {
        use crate::evaluator::{Machine, Value, parts, u};
        let mut m = naga::front::wgsl::parse_str(
            "struct Block { v: array<atomic<u32>, 4>, }
             @group(0) @binding(0) var<storage, read_write> b: array<Block, 4>;
             @group(0) @binding(1) var<storage, read_write> words: array<u32, 4>;
             @compute @workgroup_size(1) fn main(@builtin(local_invocation_index) i: u32) {
                 let was = atomicCompareExchangeWeak(&b[i].v[2], words[1], words[2] + i);
                 words[0] = was.old_value;
             }",
        )
        .expect("parses");
        split_program(&mut m).expect("split");
        crate::validate(&m).unwrap_or_else(|e| panic!("{e}"));
        let named = |k: u32| {
            let mut all = m.global_variables.iter();
            let at = |v: &naga::GlobalVariable| v.binding.is_some_and(|b| b.binding == k);
            all.find(|(_, v)| at(v)).expect("a buffer").0
        };
        for (picked, compared, taken) in [(0u32, 12u32, true), (3, 42, true), (3, 12, false)] {
            let mut machine = Machine::new(&m);
            for k in 0..4u32 {
                let words = parts(u, &[0, 1, 2, 3].map(|w| 10 * (k + 1) + w));
                machine
                    .globals
                    .insert(named(2 + k), Value::Parts(alloc::vec![words]));
            }
            machine
                .globals
                .insert(named(1), parts(u, &[0, compared, 700, 0]));
            machine.enter(alloc::vec![u(picked)]);
            let held = 10 * (picked + 1) + 2;
            assert_eq!(machine.globals[&named(1)].words()[0], held, "{picked}");
            for k in 0..4u32 {
                let mut want = [0, 1, 2, 3].map(|w| 10 * (k + 1) + w);
                if k == picked && taken {
                    want[2] = 700 + picked;
                }
                assert_eq!(
                    machine.globals[&named(2 + k)].words(),
                    want,
                    "{picked}: {k}"
                );
            }
        }
    }

    /// The length of a buffer picked at run time is the picked element's own.
    #[test]
    fn a_picked_buffers_length_is_its_own() {
        let mut m = naga::front::wgsl::parse_str(
            "struct Block { v: array<u32>, }
             @group(0) @binding(0) var<storage, read_write> b: array<Block, 4>;
             @group(0) @binding(1) var<storage, read_write> words: array<u32, 4>;
             @compute @workgroup_size(1) fn main(@builtin(local_invocation_index) i: u32) {
                 words[0] = arrayLength(&b[i].v);
             }",
        )
        .expect("parses");
        split_program(&mut m).expect("split");
        crate::validate(&m).unwrap_or_else(|e| panic!("{e}"));
        let measured: Vec<u32> = m
            .functions
            .iter()
            .flat_map(|(_, f)| f.expressions.iter().map(move |(_, e)| (f, e)))
            .filter_map(|(f, e)| match *e {
                Expression::ArrayLength(pointer) => crate::variant::global_of(f, pointer),
                _ => None,
            })
            .map(|g| m.global_variables[g].binding.expect("bound").binding)
            .collect();
        assert_eq!(measured, [2, 3, 4, 5]);
    }
}
