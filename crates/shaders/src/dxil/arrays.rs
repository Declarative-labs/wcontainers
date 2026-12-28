//! Arrays of textures, storage textures and typed buffers (`Texture2D t[8] : register(t0)`): WebGPU
//! has no binding arrays, so each element becomes a resource of its own at its own register, as
//! Direct3D 12 numbers a range; an array declared without a length takes the rest of the root
//! signature's range holding its first register (`VariantKey::register_ranges`). An element picked by a constant is that texture; one read after a pick at run time is a
//! call of a function that switches on the index and uses the element it names, and a store to one
//! is a switch in place.

use super::{Placed, Resources, functions_first, place_calls};
use crate::ConvertError;
use alloc::vec::Vec;
use naga::{
    ArraySize, Block, Expression, Function, FunctionArgument, FunctionResult, GlobalVariable,
    Handle, ImageClass, ImageDimension, ImageQuery, Literal, LocalVariable, Module, Range,
    ResourceBinding, SampleLevel, Span, Statement, SwitchCase, SwitchValue, Type, TypeInner,
};
use wcontainers_gpu::reflect::VariantKey;

type Result<T> = core::result::Result<T, ConvertError>;

pub(super) fn refused() -> ConvertError {
    ConvertError::Unsupported(crate::refusal::RESOURCE_ARRAY)
}

/// One use of an element picked at run time: the image expression using it, rewritten as a call.
struct Dynamic {
    /// The function (index into functions, then entry points) and the using expression.
    function: usize,
    user: Handle<Expression>,
    /// The arrays its image and its sampler are picked from, at one index.
    image: Option<usize>,
    sampler: Option<usize>,
    /// Whether the index is signed (the switch's cases are of its type).
    signed: bool,
    /// Operands passed to the helper, with their types; the rest are copied into it.
    passed: Vec<(Handle<Expression>, Handle<Type>)>,
    result: Handle<Type>,
}

/// The operands of an image expression other than its image, in a fixed order.
pub(crate) fn operands(e: &mut Expression) -> Result<Vec<&mut Handle<Expression>>> {
    let mut out = Vec::new();
    match e {
        Expression::ImageSample {
            sampler,
            coordinate,
            array_index,
            offset,
            level,
            depth_ref,
            ..
        } => {
            out.extend([sampler, coordinate]);
            out.extend(array_index.as_mut());
            out.extend(offset.as_mut());
            match level {
                SampleLevel::Exact(h) | SampleLevel::Bias(h) => out.push(h),
                SampleLevel::Gradient { x, y } => out.extend([x, y]),
                SampleLevel::Auto | SampleLevel::Zero => {}
            }
            out.extend(depth_ref.as_mut());
        }
        Expression::ImageLoad {
            coordinate,
            array_index,
            sample,
            level,
            ..
        } => {
            out.push(coordinate);
            out.extend(array_index.as_mut());
            out.extend(sample.as_mut());
            out.extend(level.as_mut());
        }
        Expression::ImageQuery { query, .. } => {
            if let ImageQuery::Size { level: Some(l) } = query {
                out.push(l);
            }
        }
        _ => return Err(refused()),
    }
    Ok(out)
}

pub(crate) fn image_of(e: &mut Expression) -> Option<&mut Handle<Expression>> {
    match e {
        Expression::ImageSample { image, .. }
        | Expression::ImageLoad { image, .. }
        | Expression::ImageQuery { image, .. } => Some(image),
        _ => None,
    }
}

fn sampler_of(e: &mut Expression) -> Option<&mut Handle<Expression>> {
    match e {
        Expression::ImageSample { sampler, .. } => Some(sampler),
        _ => None,
    }
}

/// Whether `a` and `b` of `f` give the same value wherever both are used: the same expression, or
/// the same operations on the same values with nothing read from memory.
fn same_value(f: &Function, a: Handle<Expression>, b: Handle<Expression>) -> bool {
    use Expression as E;
    if a == b {
        return true;
    }
    match (&f.expressions[a], &f.expressions[b]) {
        (E::Literal(x), E::Literal(y)) => x == y,
        (E::Constant(x), E::Constant(y)) => x == y,
        (E::FunctionArgument(x), E::FunctionArgument(y)) => x == y,
        (E::GlobalVariable(x), E::GlobalVariable(y)) => x == y,
        (
            E::As {
                expr: x,
                kind: k,
                convert: c,
            },
            E::As {
                expr: y,
                kind: l,
                convert: d,
            },
        ) => k == l && c == d && same_value(f, *x, *y),
        (E::Unary { op, expr: x }, E::Unary { op: other, expr: y }) => {
            op == other && same_value(f, *x, *y)
        }
        (
            E::Binary {
                op,
                left: x,
                right: r,
            },
            E::Binary {
                op: other,
                left: y,
                right: s,
            },
        ) => op == other && same_value(f, *x, *y) && same_value(f, *r, *s),
        (E::AccessIndex { base: x, index: i }, E::AccessIndex { base: y, index: j }) => {
            i == j && same_value(f, *x, *y)
        }
        _ => false,
    }
}

/// Whether `e` of `f` is a value known before the program runs, which the helper copies.
pub(crate) fn constant(f: &Function, e: Handle<Expression>) -> bool {
    match f.expressions[e] {
        Expression::Literal(_) | Expression::Constant(_) | Expression::ZeroValue(_) => true,
        Expression::Compose { ref components, .. } => components.iter().all(|&c| constant(f, c)),
        Expression::Splat { value, .. } => constant(f, value),
        _ => false,
    }
}

/// Copies the constant `e` of `from` into `to`, emitting what is made at run time.
pub(crate) fn copy_constant(
    from: &Function,
    to: &mut Function,
    e: Handle<Expression>,
) -> Handle<Expression> {
    let made = match from.expressions[e] {
        Expression::Compose { ty, ref components } => Expression::Compose {
            ty,
            components: components
                .iter()
                .map(|&c| copy_constant(from, to, c))
                .collect(),
        },
        Expression::Splat { size, value } => Expression::Splat {
            size,
            value: copy_constant(from, to, value),
        },
        ref other => return to.expressions.append(other.clone(), Span::UNDEFINED),
    };
    let h = to.expressions.append(made, Span::UNDEFINED);
    to.body.push(
        Statement::Emit(Range::new_from_bounds(h, h)),
        Span::UNDEFINED,
    );
    h
}

/// A constant index's value.
pub(super) fn constant_index(module: &Module, f: &Function, e: Handle<Expression>) -> Option<u32> {
    let literal = |e: &Expression| match *e {
        Expression::Literal(Literal::U32(v)) => Some(v),
        Expression::Literal(Literal::I32(v)) => u32::try_from(v).ok(),
        _ => None,
    };
    match f.expressions[e] {
        Expression::Constant(c) => literal(&module.global_expressions[module.constants[c].init]),
        ref other => literal(other),
    }
}

/// Splits every array of textures, storage textures and typed buffers into its elements, numbered
/// after the resources `resources` lists, and rewrites the uses. Runs right after reading: it moves
/// the module's functions and compacts it. Arrays of anything else stay refused.
pub(super) fn split(
    module: &mut Module,
    resources: &mut Resources,
    declared: &mut Vec<super::images::Declared>,
    variant: &VariantKey,
) -> Result<()> {
    let vec4 = super::depth::vec4(module);
    super::buffer_arrays::split(module, resources, variant, |module, f| {
        super::depth::as_widened(module, f, vec4)
    })?;
    split_with(
        module,
        |module, binding, base, size| {
            // Typed buffers were read as 1D images (`images::prepare`).
            let buffer = super::images::typed_buffer_at(declared, binding);
            match module.types[base].inner {
                TypeInner::Image {
                    dim,
                    class:
                        ImageClass::Sampled { .. }
                        | ImageClass::Depth { .. }
                        | ImageClass::Storage { .. },
                    ..
                } if dim != ImageDimension::D1 || buffer => {}
                _ => return Err(refused()),
            }
            let &[class, space, register] = resources
                .get(binding.binding as usize)
                .ok_or(ConvertError::Malformed(super::PAST_THE_LIST.into()))?;
            let n = array_length(variant, class, space, register, size)?;
            let first = resources.len() as u32;
            super::images::declare_elements(declared, binding, first..first + n);
            resources.extend((0..n).map(|i| [class, space, register + i]));
            Ok((first..first + n)
                .map(|binding_of_element| ResourceBinding {
                    group: binding.group,
                    binding: binding_of_element,
                })
                .collect())
        },
        |module, f| super::depth::as_widened(module, f, vec4),
    )
    .map(|_| ())
}

/// Splits every binding array into its elements, each a resource of its own at the binding
/// `elements` gives it (from the array's binding, element type and size), and rewrites the uses: an
/// element picked by a constant is that resource; an image read with its image, its sampler or both
/// picked at run time (at one index) becomes a call of a function switching on the index; a store to
/// an image picked at run time a switch in place. `typed` gives the copy of a function its
/// expressions are typed in. Moves the module's functions and compacts it.
pub(crate) fn split_with(
    module: &mut Module,
    mut elements: impl FnMut(
        &Module,
        ResourceBinding,
        Handle<Type>,
        ArraySize,
    ) -> Result<Vec<ResourceBinding>>,
    typed: impl Fn(&Module, &Function) -> Result<Function>,
) -> Result<bool> {
    let mut arrays: Vec<(Handle<GlobalVariable>, Vec<Handle<GlobalVariable>>)> = Vec::new();
    let found: Vec<_> = module
        .global_variables
        .iter()
        .filter_map(|(g, v)| match module.types[v.ty].inner {
            TypeInner::BindingArray { base, size } => Some((g, base, size, v.binding)),
            _ => None,
        })
        .collect();
    if found.is_empty() {
        return Ok(false);
    }
    for (g, base, size, binding) in found {
        let binding = binding.ok_or(refused())?;
        let bindings = elements(module, binding, base, size)?;
        let made = bindings
            .into_iter()
            .map(|binding| {
                module.global_variables.append(
                    GlobalVariable {
                        name: module.global_variables[g].name.clone(),
                        space: naga::AddressSpace::Handle,
                        binding: Some(binding),
                        ty: base,
                        init: None,
                        memory_decorations: module.global_variables[g].memory_decorations,
                    },
                    Span::UNDEFINED,
                )
            })
            .collect();
        arrays.push((g, made));
    }
    let array_of = |e: &Expression| match *e {
        Expression::GlobalVariable(g) => arrays.iter().position(|(a, _)| *a == g),
        _ => None,
    };
    // Per function: accesses picked by constants (expression, array, element) and run-time uses.
    let n = module.functions.len();
    let mut fixed = Vec::new();
    let mut dynamic = Vec::new();
    // Run-time picks per function, for stores.
    let mut stored = Vec::new();
    let functions = module.functions.iter().map(|(_, f)| f);
    let all: Vec<&Function> = functions
        .chain(module.entry_points.iter().map(|ep| &ep.function))
        .collect();
    for (i, f) in all.iter().enumerate() {
        let mut picked = Vec::new();
        for (h, e) in f.expressions.iter() {
            let (base, k) = match *e {
                Expression::Access { base, index } => (base, constant_index(module, f, index)),
                Expression::AccessIndex { base, index } => (base, Some(index)),
                _ => continue,
            };
            let Some(a) = array_of(&f.expressions[base]) else {
                continue;
            };
            match k {
                Some(k) if (k as usize) < arrays[a].1.len() => {
                    fixed.push((i, h, arrays[a].1[k as usize]))
                }
                Some(_) => return Err(refused()),
                None => {
                    let Expression::Access { index, .. } = *e else {
                        unreachable!("AccessIndex has a constant index");
                    };
                    picked.push((h, a, index));
                }
            }
        }
        // Run-time picks used as images and samplers; one passed to a function is refused, as is an
        // array passed whole.
        for (h, e) in f.expressions.iter() {
            let mut e = e.clone();
            let pick_of = |o: Option<&mut Handle<Expression>>| {
                o.and_then(|o| picked.iter().find(|p| p.0 == *o).copied())
            };
            let image = pick_of(image_of(&mut e));
            let sampler = pick_of(sampler_of(&mut e));
            let index = match (image, sampler) {
                (None, None) => continue,
                (Some((_, a, index)), Some((_, b, other))) => {
                    if !same_value(f, index, other) || arrays[a].1.len() != arrays[b].1.len() {
                        return Err(ConvertError::Unsupported(
                            crate::refusal::RESOURCE_ARRAY_PAIR,
                        ));
                    }
                    index
                }
                (Some((_, _, index)), None) | (None, Some((_, _, index))) => index,
            };
            dynamic.push((i, h, image.map(|p| p.1), sampler.map(|p| (p.0, p.1)), index));
        }
        let is_pick = |o| {
            picked
                .iter()
                .any(|p: &(Handle<Expression>, usize, _)| p.0 == o)
        };
        // An atomic operation on a texel of an element picked at run time stays refused.
        let atomic_on_pick = |s: &Statement| match *s {
            Statement::Atomic { pointer, .. } => matches!(
                f.expressions[pointer],
                Expression::Access { base, .. } | Expression::AccessIndex { base, .. } if is_pick(base)
            ),
            Statement::ImageAtomic { image, .. } => is_pick(image),
            _ => false,
        };
        let passes_pick = |s: &Statement| match s {
            Statement::Call { arguments, .. } => arguments
                .iter()
                .any(|&a| is_pick(a) || array_of(&f.expressions[a]).is_some()),
            _ => false,
        };
        if any_statement(&f.body, &|s| passes_pick(s) || atomic_on_pick(s)) {
            return Err(refused());
        }
        stored.push(
            picked
                .into_iter()
                .map(|(access, elements, index)| Pick {
                    access,
                    elements,
                    index,
                })
                .collect::<Vec<_>>(),
        );
    }
    // Elements picked by constants are their resources from here, so a helper copies them.
    for &(i, h, element) in &fixed {
        let f = match i < n {
            true => module.functions.iter_mut().nth(i).expect("a function").1,
            false => &mut module.entry_points[i - n].function,
        };
        *f.expressions.get_mut(h) = Expression::GlobalVariable(element);
    }
    // The types of what the helpers take and give, in the copies `typed` gives.
    let functions = module.functions.iter().map(|(_, f)| f);
    let all: Vec<&Function> = functions
        .chain(module.entry_points.iter().map(|ep| &ep.function))
        .collect();
    let mut plans = Vec::new();
    for &(i, h, image, sampler, index) in &dynamic {
        let f = &typing_copy(module, all[i], &typed)?;
        let mut typifier = naga::front::Typifier::new();
        let ctx = naga::proc::ResolveContext::with_locals(module, &f.local_variables, &f.arguments);
        let mut e = f.expressions[h].clone();
        let mut passed = Vec::new();
        let mut wanted = alloc::vec![index];
        for o in operands(&mut e)? {
            let o = *o;
            let picked_sampler = sampler.is_some_and(|(s, _)| s == o);
            if !constant(f, o)
                && !picked_sampler
                && !matches!(f.expressions[o], Expression::GlobalVariable(_))
            {
                wanted.push(o);
            }
        }
        wanted.push(h);
        let mut inners = Vec::new();
        for &w in &wanted {
            typifier
                .grow(w, &f.expressions, &ctx)
                .map_err(|e| ConvertError::Malformed(alloc::format!("{e}")))?;
            inners.push(typifier.get(w, &module.types).clone());
        }
        let result = inners.pop().expect("the user's");
        // `inners` no longer holds the user's, so the zip stops before it.
        passed.extend(wanted.iter().copied().zip(inners));
        plans.push((i, h, image, sampler.map(|s| s.1), passed, result));
    }
    let mut made = Vec::new();
    for (i, h, image, sampler, passed, result) in plans {
        let mut ty = |inner| {
            module
                .types
                .insert(Type { name: None, inner }, Span::UNDEFINED)
        };
        let passed: Vec<_> = passed
            .into_iter()
            .map(|(e, inner)| (e, ty(inner)))
            .collect();
        let result = ty(result);
        let signed = is_signed(&module.types[passed[0].1].inner);
        made.push(Dynamic {
            function: i,
            user: h,
            image,
            sampler,
            signed,
            passed,
            result,
        });
    }
    let mut built = Vec::new();
    for d in &made {
        let f = match d.function < n {
            true => {
                module
                    .functions
                    .iter()
                    .nth(d.function)
                    .expect("a function")
                    .1
            }
            false => &module.entry_points[d.function - n].function,
        };
        let elements_of = |a: Option<usize>| a.map(|a| arrays[a].1.as_slice());
        built.push(helper(f, d, elements_of(d.image), elements_of(d.sampler))?);
    }
    let (helpers, moved) = functions_first(module, |module| -> Vec<Handle<Function>> {
        built
            .into_iter()
            .map(|h| module.functions.append(h, Span::UNDEFINED))
            .collect()
    });
    for (i, picks) in stored.iter().enumerate() {
        let f = match moved.get(i) {
            Some(&h) => &mut module.functions[h],
            None => &mut module.entry_points[i - n].function,
        };
        let calls: Vec<Placed> = made
            .iter()
            .zip(&helpers)
            .filter(|(d, _)| d.function == i)
            .map(|(d, &helper)| Placed {
                result: d.user,
                function: helper,
                arguments: d.passed.iter().map(|p| p.0).collect(),
                pre: None,
            })
            .collect();
        place_calls(f, &calls);
        if !picks.is_empty() {
            let mut expressions = core::mem::take(&mut f.expressions);
            super::each_block(&mut f.body, &mut |block| {
                switch_stores(block, &mut expressions, picks, &arrays)
            });
            f.expressions = expressions;
        }
        let mut dead = Vec::new();
        for &(j, h, element) in &fixed {
            if j == i {
                *f.expressions.get_mut(h) = Expression::GlobalVariable(element);
                dead.push(h);
            }
        }
        unemit(&mut f.body, &dead);
    }
    // Drops the arrays, now unused.
    naga::compact::compact(module, naga::compact::KeepUnused::No);
    Ok(true)
}

/// The copy of `f` its expressions are typed in: `typed`'s, with each texel pointer (an access into
/// an image, which atomic operations use, and which has no type) standing for its image.
pub(super) fn typing_copy(
    module: &Module,
    f: &Function,
    typed: &impl Fn(&Module, &Function) -> Result<Function>,
) -> Result<Function> {
    let mut f = typed(module, f)?;
    let global_is = |e: &Expression, is: fn(&TypeInner) -> bool| match *e {
        Expression::GlobalVariable(g) => is(&module.types[module.global_variables[g].ty].inner),
        _ => false,
    };
    let handles: Vec<_> = f.expressions.iter().map(|(h, _)| h).collect();
    for h in handles {
        let Expression::Access { base, .. } = f.expressions[h] else {
            continue;
        };
        let image = match f.expressions[base] {
            ref e @ Expression::GlobalVariable(_) => {
                global_is(e, |t| matches!(t, TypeInner::Image { .. }))
            }
            Expression::Access { base, .. } | Expression::AccessIndex { base, .. } => {
                global_is(&f.expressions[base], |t| {
                    matches!(t, TypeInner::BindingArray { .. })
                })
            }
            _ => false,
        };
        if image {
            *f.expressions.get_mut(h) = f.expressions[base].clone();
        }
    }
    Ok(f)
}

/// An element of an array picked at run time: the access, the array and the index.
struct Pick {
    access: Handle<Expression>,
    elements: usize,
    index: Handle<Expression>,
}

/// The length of the resource array of `size` at `register`: a constant one's own, an unbounded one's
/// to the end of the variant's range; refused past the slots of its kind or the register space.
pub(super) fn array_length(
    variant: &VariantKey,
    class: u32,
    space: u32,
    register: u32,
    size: ArraySize,
) -> Result<u32> {
    let n = match size {
        ArraySize::Constant(n) => n.get(),
        ArraySize::Dynamic => return unbounded_length(variant, class, space, register),
        ArraySize::Pending(_) => return Err(refused()),
    };
    let kind =
        super::slot_kind(class).ok_or_else(|| ConvertError::Malformed(super::NO_CLASS.into()))?;
    if n > wcontainers_gpu::reflect::SLOT_KINDS[kind as usize].slots {
        return Err(ConvertError::Unsupported(
            crate::refusal::BINDINGS_BEYOND_LIMIT,
        ));
    }
    if register.checked_add(n).is_none() {
        return Err(ConvertError::Malformed(PAST_THE_REGISTERS.into()));
    }
    Ok(n)
}

/// Why a resource array is malformed: its registers pass the last.
const PAST_THE_REGISTERS: &str = "a resource array past the last register";

fn unbounded_length(variant: &VariantKey, class: u32, space: u32, register: u32) -> Result<u32> {
    let kind =
        super::slot_kind(class).ok_or_else(|| ConvertError::Malformed(super::NO_CLASS.into()))?;
    let length = variant
        .register_ranges
        .iter()
        .find(|(k, s, range)| *k == kind && *s == space && range.contains(&register))
        .map(|(_, _, range)| range.end - register)
        .ok_or(ConvertError::Unsupported(
            crate::refusal::UNBOUNDED_RESOURCE_ARRAY,
        ))?;
    if length > wcontainers_gpu::reflect::SLOT_KINDS[kind as usize].slots {
        return Err(ConvertError::Unsupported(
            crate::refusal::BINDINGS_BEYOND_LIMIT,
        ));
    }
    Ok(length)
}

pub(super) fn is_signed(inner: &TypeInner) -> bool {
    matches!(
        *inner,
        TypeInner::Scalar(naga::Scalar {
            kind: naga::ScalarKind::Sint,
            ..
        })
    )
}

/// The case of a switch on an index that runs for element `k` of `count` (the last for any index
/// past the array, which Direct3D leaves undefined).
pub(super) fn case_value(k: usize, count: usize, signed: bool) -> SwitchValue {
    match k + 1 == count {
        true => SwitchValue::Default,
        false if signed => SwitchValue::I32(k as i32),
        false => SwitchValue::U32(k as u32),
    }
}

/// Replaces each store in `block` to an element picked at run time with a switch on the index,
/// read as unsigned, storing to the element named.
fn switch_stores(
    block: &mut Block,
    expressions: &mut naga::Arena<Expression>,
    picks: &[Pick],
    arrays: &[(Handle<GlobalVariable>, Vec<Handle<GlobalVariable>>)],
) {
    for (s, span) in core::mem::take(block).span_into_iter() {
        let image = match s {
            Statement::ImageStore { image, .. } => image,
            s => {
                block.push(s, span);
                continue;
            }
        };
        let Some(pick) = picks.iter().find(|p| p.access == image) else {
            block.push(s, span);
            continue;
        };
        let elements = &arrays[pick.elements].1;
        let selector = expressions.append(
            Expression::As {
                expr: pick.index,
                kind: naga::ScalarKind::Uint,
                convert: None,
            },
            span,
        );
        block.push(
            Statement::Emit(Range::new_from_bounds(selector, selector)),
            span,
        );
        let cases = elements
            .iter()
            .enumerate()
            .map(|(k, &element)| {
                let mut s = s.clone();
                let Statement::ImageStore { ref mut image, .. } = s else {
                    unreachable!("matched above");
                };
                *image = expressions.append(Expression::GlobalVariable(element), span);
                let mut body = Block::new();
                body.push(s, span);
                SwitchCase {
                    value: case_value(k, elements.len(), false),
                    body,
                    fall_through: false,
                }
            })
            .collect();
        block.push(Statement::Switch { selector, cases }, span);
    }
}

/// The helper for one run-time pick: its arguments are the index and the passed operands; a
/// switch on the index runs the user on the image and sampler elements it names (the last for any
/// index past the array, which Direct3D leaves undefined).
fn helper(
    f: &Function,
    d: &Dynamic,
    images: Option<&[Handle<GlobalVariable>]>,
    samplers: Option<&[Handle<GlobalVariable>]>,
) -> Result<Function> {
    let mut h = Function {
        arguments: d
            .passed
            .iter()
            .map(|&(_, ty)| FunctionArgument {
                name: None,
                ty,
                binding: None,
            })
            .collect(),
        result: Some(FunctionResult {
            ty: d.result,
            binding: None,
        }),
        ..Default::default()
    };
    let args: Vec<_> = (0..d.passed.len() as u32)
        .map(|i| {
            h.expressions
                .append(Expression::FunctionArgument(i), Span::UNDEFINED)
        })
        .collect();
    let mut user = f.expressions[d.user].clone();
    let picked_sampler = samplers.and(sampler_of(&mut user).map(|s| *s));
    for o in operands(&mut user)? {
        if Some(*o) == picked_sampler {
            continue;
        }
        *o = match d.passed.iter().position(|p| p.0 == *o) {
            Some(i) => args[i],
            None => copy_constant(f, &mut h, *o),
        };
    }
    if images.is_none() {
        let image = image_of(&mut user).expect("an image expression");
        if !matches!(f.expressions[*image], Expression::GlobalVariable(_)) {
            return Err(refused());
        }
        *image = copy_constant(f, &mut h, *image);
    }
    let elements = images.or(samplers).expect("a pick").len();
    let var = h.local_variables.append(
        LocalVariable {
            name: None,
            ty: d.result,
            init: None,
        },
        Span::UNDEFINED,
    );
    let pointer = h
        .expressions
        .append(Expression::LocalVariable(var), Span::UNDEFINED);
    let mut cases = Vec::new();
    for k in 0..elements {
        let mut body = Block::new();
        let mut e = user.clone();
        if let Some(images) = images {
            *image_of(&mut e).expect("an image expression") = h
                .expressions
                .append(Expression::GlobalVariable(images[k]), Span::UNDEFINED);
        }
        if let Some(samplers) = samplers {
            *sampler_of(&mut e).expect("a sample") = h
                .expressions
                .append(Expression::GlobalVariable(samplers[k]), Span::UNDEFINED);
        }
        let value = h.expressions.append(e, Span::UNDEFINED);
        body.push(
            Statement::Emit(Range::new_from_bounds(value, value)),
            Span::UNDEFINED,
        );
        body.push(Statement::Store { pointer, value }, Span::UNDEFINED);
        cases.push(SwitchCase {
            value: case_value(k, elements, d.signed),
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
    let load = h
        .expressions
        .append(Expression::Load { pointer }, Span::UNDEFINED);
    h.body.push(
        Statement::Emit(Range::new_from_bounds(load, load)),
        Span::UNDEFINED,
    );
    h.body
        .push(Statement::Return { value: Some(load) }, Span::UNDEFINED);
    Ok(h)
}

/// Takes `dead` out of every emitted range in `block` and the blocks in it.
pub(super) fn unemit(block: &mut Block, dead: &[Handle<Expression>]) {
    if dead.is_empty() {
        return;
    }
    super::each_block(block, &mut |block| {
        for (s, span) in core::mem::take(block).span_into_iter() {
            let Statement::Emit(range) = s else {
                block.push(s, span);
                continue;
            };
            let mut run: Option<(Handle<Expression>, Handle<Expression>)> = None;
            for h in range {
                if dead.contains(&h) {
                    if let Some((first, last)) = run.take() {
                        block.push(Statement::Emit(Range::new_from_bounds(first, last)), span);
                    }
                    continue;
                }
                run = Some((run.map_or(h, |r| r.0), h));
            }
            if let Some((first, last)) = run {
                block.push(Statement::Emit(Range::new_from_bounds(first, last)), span);
            }
        }
    });
}

/// Whether a statement in `block` or the blocks in it is one `is` picks.
fn any_statement(block: &Block, is: &impl Fn(&Statement) -> bool) -> bool {
    block.iter().any(|s| {
        is(s)
            || match s {
                Statement::Block(b) => any_statement(b, is),
                Statement::If { accept, reject, .. } => {
                    any_statement(accept, is) || any_statement(reject, is)
                }
                Statement::Loop {
                    body, continuing, ..
                } => any_statement(body, is) || any_statement(continuing, is),
                Statement::Switch { cases, .. } => cases.iter().any(|c| any_statement(&c.body, is)),
                _ => false,
            }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Conversions of one value to integers of two widths give two values.
    #[test]
    fn conversions_to_two_widths_are_two_values() {
        let module = naga::front::wgsl::parse_str(
            "fn f(x: f32) -> i32 { let a = i32(x); let b = i64(x); return a + i32(b); }",
        )
        .expect("parses");
        let (_, f) = module.functions.iter().next().expect("f");
        let widths: Vec<(Handle<Expression>, u8)> = f
            .expressions
            .iter()
            .filter_map(|(h, e)| match *e {
                Expression::As {
                    convert: Some(w),
                    expr,
                    ..
                } if matches!(f.expressions[expr], Expression::FunctionArgument(0)) => Some((h, w)),
                _ => None,
            })
            .collect();
        let [(a, 4), (b, 8)] = widths[..] else {
            panic!("{widths:?}");
        };
        assert!(same_value(f, a, a));
        assert!(!same_value(f, a, b));
    }

    /// A module with two constants (5 and 9, unsigned) and two private float variables.
    fn module() -> Module {
        naga::front::wgsl::parse_str(
            "const five: u32 = 5u; const nine: u32 = 9u; var<private> p: f32; var<private> q: f32;",
        )
        .expect("parses")
    }

    /// Two expressions of each kind `same_value` compares, equal in all but the part a pair names,
    /// give the same value only where every part is the same: literals by value, constants,
    /// arguments and globals by which, conversions by kind, width and operand, unary and binary
    /// operations by operator and operands, member accesses by index and base. A load (a read of
    /// memory) gives the same value only as the same expression, and two expressions of different
    /// kinds never do.
    #[test]
    fn values_are_the_same_only_where_every_part_is() {
        use naga::{BinaryOperator as B, ScalarKind, UnaryOperator as U};
        let m = module();
        let mut f = Function::default();
        let mut e = |x: Expression| f.expressions.append(x, Span::UNDEFINED);
        let [five, nine] = [0, 1].map(|k| m.constants.iter().nth(k).expect("a constant").0);
        let [p, q] = [0, 1].map(|k| m.global_variables.iter().nth(k).expect("a global").0);
        let (one, one_too, two) = (
            e(Expression::Literal(Literal::F32(1.0))),
            e(Expression::Literal(Literal::F32(1.0))),
            e(Expression::Literal(Literal::F32(2.0))),
        );
        let (c, c_too, c_other) = (
            e(Expression::Constant(five)),
            e(Expression::Constant(five)),
            e(Expression::Constant(nine)),
        );
        let (a, a_too, a_other) = (
            e(Expression::FunctionArgument(0)),
            e(Expression::FunctionArgument(0)),
            e(Expression::FunctionArgument(1)),
        );
        let (g, g_too, g_other) = (
            e(Expression::GlobalVariable(p)),
            e(Expression::GlobalVariable(p)),
            e(Expression::GlobalVariable(q)),
        );
        let cast = |expr, kind, convert| Expression::As {
            expr,
            kind,
            convert,
        };
        let (cast_a, cast_b, cast_kind, cast_width, cast_operand) = (
            e(cast(one, ScalarKind::Sint, Some(4))),
            e(cast(one_too, ScalarKind::Sint, Some(4))),
            e(cast(one, ScalarKind::Uint, Some(4))),
            e(cast(one, ScalarKind::Sint, None)),
            e(cast(two, ScalarKind::Sint, Some(4))),
        );
        let unary = |op, expr| Expression::Unary { op, expr };
        let (un_a, un_b, un_op, un_operand) = (
            e(unary(U::Negate, one)),
            e(unary(U::Negate, one_too)),
            e(unary(U::BitwiseNot, one)),
            e(unary(U::Negate, two)),
        );
        let binary = |op, left, right| Expression::Binary { op, left, right };
        let (bin_a, bin_b, bin_op, bin_left, bin_right) = (
            e(binary(B::Add, one, a)),
            e(binary(B::Add, one_too, a_too)),
            e(binary(B::Subtract, one, a)),
            e(binary(B::Add, two, a)),
            e(binary(B::Add, one, a_other)),
        );
        let member = |base, index| Expression::AccessIndex { base, index };
        let (m_a, m_b, m_index, m_base) = (
            e(member(g, 1)),
            e(member(g_too, 1)),
            e(member(g, 2)),
            e(member(g_other, 1)),
        );
        let (load, load_too) = (
            e(Expression::Load { pointer: g }),
            e(Expression::Load { pointer: g_too }),
        );
        let same = [
            (one, one_too),
            (c, c_too),
            (a, a_too),
            (g, g_too),
            (cast_a, cast_b),
            (un_a, un_b),
            (bin_a, bin_b),
            (m_a, m_b),
            (load, load),
        ];
        let different = [
            (one, two),
            (c, c_other),
            (a, a_other),
            (g, g_other),
            (cast_a, cast_kind),
            (cast_a, cast_width),
            (cast_a, cast_operand),
            (un_a, un_op),
            (un_a, un_operand),
            (bin_a, bin_op),
            (bin_a, bin_left),
            (bin_a, bin_right),
            (m_a, m_index),
            (m_a, m_base),
            (load, load_too),
            (one, c),
        ];
        for (x, y) in same {
            assert!(
                same_value(&f, x, y),
                "{:?} {:?}",
                f.expressions[x],
                f.expressions[y]
            );
        }
        for (x, y) in different {
            assert!(
                !same_value(&f, x, y),
                "{:?} {:?}",
                f.expressions[x],
                f.expressions[y]
            );
        }
    }

    /// A literal, a constant and a zero value are known before the program runs, and so are a
    /// composite and a splat of known values; a composite or splat holding an argument is not, nor is
    /// an argument.
    #[test]
    fn only_values_built_of_constants_are_constant() {
        let m = module();
        let ty = m.types.iter().next().expect("a type").0;
        let mut f = Function::default();
        let mut e = |x: Expression| f.expressions.append(x, Span::UNDEFINED);
        let one = e(Expression::Literal(Literal::F32(1.0)));
        let five = e(Expression::Constant(
            m.constants.iter().next().expect("five").0,
        ));
        let zero = e(Expression::ZeroValue(ty));
        let argument = e(Expression::FunctionArgument(0));
        let compose = |components| Expression::Compose { ty, components };
        let splat = |value| Expression::Splat {
            size: naga::VectorSize::Bi,
            value,
        };
        let known = [
            one,
            five,
            zero,
            e(compose(alloc::vec![one, five, zero])),
            e(splat(one)),
        ];
        let unknown = [
            argument,
            e(compose(alloc::vec![one, argument])),
            e(splat(argument)),
        ];
        for x in known {
            assert!(constant(&f, x), "{:?}", f.expressions[x]);
        }
        for x in unknown {
            assert!(!constant(&f, x), "{:?}", f.expressions[x]);
        }
    }

    /// A constant index is an unsigned literal, a signed literal that is not negative, or a constant
    /// holding one (here 9); a negative or float literal is none.
    #[test]
    fn constant_indices_are_unsigned_or_non_negative() {
        let m = module();
        let nine = m.constants.iter().nth(1).expect("nine").0;
        let mut f = Function::default();
        let cases = [
            (Expression::Literal(Literal::U32(5)), Some(5)),
            (Expression::Literal(Literal::I32(7)), Some(7)),
            (Expression::Literal(Literal::I32(-1)), None),
            (Expression::Literal(Literal::F32(3.0)), None),
            (Expression::Constant(nine), Some(9)),
        ];
        for (x, want) in cases {
            let h = f.expressions.append(x.clone(), Span::UNDEFINED);
            assert_eq!(constant_index(&m, &f, h), want, "{x:?}");
        }
    }

    /// A constant made of others is copied with them, each made part emitted in the function it is copied into, so that
    /// function is valid and gives the same value.
    #[test]
    fn a_copied_constant_is_emitted_where_it_goes() {
        let text = "fn f() -> vec4f { return vec4f(vec2f(3.0), 1.0, 2.0); }";
        let mut m = naga::front::wgsl::parse_str(text).expect("parses");
        let from = m.functions.iter().next().expect("f").1.clone();
        let returned = from.body.iter().find_map(|s| match *s {
            Statement::Return { value } => value,
            _ => None,
        });
        let mut to = Function {
            result: from.result.clone(),
            ..Default::default()
        };
        let made = copy_constant(&from, &mut to, returned.expect("a value"));
        let value = Some(made);
        to.body.push(Statement::Return { value }, Span::UNDEFINED);
        m.functions.append(to, Span::UNDEFINED);
        naga::valid::Validator::new(
            naga::valid::ValidationFlags::all(),
            naga::valid::Capabilities::all(),
        )
        .validate(&m)
        .expect("valid");
    }

    /// The 128 texture slots bound a texture array: a constant length of 128 is taken and 129
    /// refused, and one reaching past the last register is malformed; an array with no length takes the rest of the range holding its first register,
    /// counted from that register, and is refused where that rest is 129.
    #[test]
    fn array_lengths_stop_at_the_slots_of_their_kind() {
        use crate::ir::class::VIEW;
        use wcontainers_gpu::reflect::SlotKind;
        let beyond = Err(ConvertError::Unsupported(
            crate::refusal::BINDINGS_BEYOND_LIMIT,
        ));
        let constant = |n| ArraySize::Constant(core::num::NonZeroU32::new(n).expect("not zero"));
        let plain = VariantKey::default();
        assert_eq!(array_length(&plain, VIEW, 0, 5, constant(128)), Ok(128));
        assert_eq!(array_length(&plain, VIEW, 0, 5, constant(129)), beyond);
        let past = Err(ConvertError::Malformed(PAST_THE_REGISTERS.into()));
        let near = |register| array_length(&plain, VIEW, 0, register, constant(128));
        assert_eq!(near(u32::MAX - 128), Ok(128));
        assert_eq!(near(u32::MAX - 127), past);
        let ranged = |range| VariantKey {
            register_ranges: alloc::vec![(SlotKind::Texture, 0, range)],
            ..Default::default()
        };
        let unbounded = |variant: &VariantKey, register| {
            array_length(variant, VIEW, 0, register, ArraySize::Dynamic)
        };
        assert_eq!(unbounded(&ranged(3..131), 3), Ok(128));
        assert_eq!(unbounded(&ranged(3..131), 4), Ok(127));
        assert_eq!(unbounded(&ranged(3..132), 3), beyond);
    }

    /// In the copy a function is typed in, each texel pointer (an access into an image, into an
    /// element of an array of images picked by a constant, or into one picked at run time) stands for
    /// its image; the picks themselves, an access into an array of words, however deep, and one into a vector stay.
    #[test]
    fn texel_pointers_stand_for_their_image_when_typed() {
        let m = naga::front::wgsl::parse_str(
            "enable wgpu_binding_array;
             @group(0) @binding(0) var one_image: texture_storage_2d<r32uint, read_write>;
             @group(0) @binding(1) var images: binding_array<texture_storage_2d<r32uint, read_write>, 4>;
             var<private> words: array<u32, 4>;
             var<private> deep: array<array<array<u32, 2>, 2>, 2>;",
        )
        .expect("parses");
        let [g_image, g_images, g_words, g_deep] =
            [0, 1, 2, 3].map(|k| m.global_variables.iter().nth(k).expect("a global").0);
        let mut f = Function::default();
        let mut e = |x: Expression| f.expressions.append(x, Span::UNDEFINED);
        let one = e(Expression::Literal(Literal::U32(1)));
        let image = e(Expression::GlobalVariable(g_image));
        let images = e(Expression::GlobalVariable(g_images));
        let words = e(Expression::GlobalVariable(g_words));
        let fixed = e(Expression::AccessIndex {
            base: images,
            index: 2,
        });
        let picked = e(Expression::Access {
            base: images,
            index: one,
        });
        let texel = e(Expression::Access {
            base: image,
            index: one,
        });
        let fixed_texel = e(Expression::Access {
            base: fixed,
            index: one,
        });
        let picked_texel = e(Expression::Access {
            base: picked,
            index: one,
        });
        let word = e(Expression::Access {
            base: words,
            index: one,
        });
        let mut within = e(Expression::GlobalVariable(g_deep));
        for _ in 0..2 {
            within = e(Expression::Access {
                base: within,
                index: one,
            });
        }
        let deepest = e(Expression::Access {
            base: within,
            index: one,
        });
        let vector = e(Expression::Splat {
            size: naga::VectorSize::Quad,
            value: one,
        });
        let component = e(Expression::Access {
            base: vector,
            index: one,
        });
        let typed = typing_copy(&m, &f, &|_: &Module, f: &Function| Ok(f.clone())).expect("typed");
        let want = [
            (texel, Expression::GlobalVariable(g_image)),
            (
                fixed_texel,
                Expression::AccessIndex {
                    base: images,
                    index: 2,
                },
            ),
            (
                picked_texel,
                Expression::Access {
                    base: images,
                    index: one,
                },
            ),
            (
                picked,
                Expression::Access {
                    base: images,
                    index: one,
                },
            ),
            (
                fixed,
                Expression::AccessIndex {
                    base: images,
                    index: 2,
                },
            ),
            (
                word,
                Expression::Access {
                    base: words,
                    index: one,
                },
            ),
            (
                deepest,
                Expression::Access {
                    base: within,
                    index: one,
                },
            ),
            (
                component,
                Expression::Access {
                    base: vector,
                    index: one,
                },
            ),
        ];
        for (h, want) in want {
            assert_eq!(typed.expressions[h], want, "{h:?}");
        }
    }

    /// Bindings 10 and up for the elements of the array of constant length at binding 0, 20 and up
    /// for those of the one at binding 1.
    fn elements_from_ten(
        _: &Module,
        binding: ResourceBinding,
        _: Handle<Type>,
        size: ArraySize,
    ) -> Result<Vec<ResourceBinding>> {
        let ArraySize::Constant(n) = size else {
            return Err(refused());
        };
        Ok((0..n.get())
            .map(|k| ResourceBinding {
                group: binding.group,
                binding: 10 + 10 * binding.binding + k,
            })
            .collect())
    }

    /// What a statement made for a body uses: the function, the array of four storage textures, the
    /// index (an argument) and the function `take` of one word.
    type Made =
        fn(&mut Function, Handle<Expression>, Handle<Expression>, Handle<Function>) -> Statement;

    /// `split_with` over a module with an array of four storage textures and a function `take`,
    /// whose compute entry point holds `made`'s statement at `depth`: 0 the top of its body, 1 a
    /// block, 2 and 3 the accepting and rejecting branch of an if, 4 and 5 a loop's body and its
    /// continuing, 6 a switch's case.
    fn split_made(made: Made, depth: usize) -> Result<()> {
        let span = Span::UNDEFINED;
        let mut m = naga::front::wgsl::parse_str(
            "enable wgpu_binding_array;
             @group(0) @binding(0) var t: binding_array<texture_storage_2d<r32uint, read_write>, 4>;
             fn take(x: u32) {}",
        )
        .expect("parses");
        let take = m.functions.iter().next().expect("take").0;
        let t = m.global_variables.iter().next().expect("t").0;
        let word = m.types.insert(
            Type {
                name: None,
                inner: TypeInner::Scalar(naga::Scalar::U32),
            },
            span,
        );
        let mut f = Function {
            arguments: alloc::vec![FunctionArgument {
                name: None,
                ty: word,
                binding: None,
            }],
            ..Default::default()
        };
        let array = f.expressions.append(Expression::GlobalVariable(t), span);
        let index = f.expressions.append(Expression::FunctionArgument(0), span);
        let s = made(&mut f, array, index, take);
        let one = |s| Block::from_vec(alloc::vec![s]);
        let s = match depth {
            0 => s,
            1 => Statement::Block(one(s)),
            2 | 3 => {
                let condition = f
                    .expressions
                    .append(Expression::Literal(Literal::Bool(true)), span);
                let (accept, reject) = match depth {
                    2 => (one(s), Block::new()),
                    _ => (Block::new(), one(s)),
                };
                Statement::If {
                    condition,
                    accept,
                    reject,
                }
            }
            4 | 5 => {
                let (body, continuing) = match depth {
                    4 => (one(s), Block::new()),
                    _ => (Block::new(), one(s)),
                };
                Statement::Loop {
                    body,
                    continuing,
                    break_if: None,
                }
            }
            _ => Statement::Switch {
                selector: index,
                cases: alloc::vec![SwitchCase {
                    value: SwitchValue::Default,
                    body: one(s),
                    fall_through: false,
                }],
            },
        };
        f.body.push(s, span);
        m.entry_points.push(naga::EntryPoint {
            name: crate::ENTRY_POINT.into(),
            stage: naga::ShaderStage::Compute,
            early_depth_test: None,
            workgroup_size: [1; 3],
            workgroup_size_overrides: None,
            function: f,
            mesh_info: None,
            task_payload: None,
            incoming_ray_payload: None,
        });
        split_with(&mut m, elements_from_ten, |_, f| Ok(f.clone())).map(|_| ())
    }

    /// A pick at run time passed to a function, the whole array passed, and an atomic operation on a
    /// texel of a pick (through a pointer or on the image) are refused wherever they stand, as is a
    /// constant pick past the array's end. A call passing a word, an atomic operation on a texel of
    /// an element picked by a constant, and a constant pick of the last element are taken.
    #[test]
    fn picks_that_escape_and_atomics_on_picks_are_refused_at_any_depth() {
        /// `e` appended to `f`, and the statement emitting it.
        fn emitted(f: &mut Function, e: Expression) -> (Handle<Expression>, Statement) {
            let h = f.expressions.append(e, Span::UNDEFINED);
            (h, Statement::Emit(Range::new_from_bounds(h, h)))
        }
        let refused_made: [(&str, Made); 5] = [
            ("a pick passed", |f, array, index, take| {
                let (pick, _) = emitted(f, Expression::Access { base: array, index });
                Statement::Call {
                    function: take,
                    arguments: alloc::vec![pick],
                    result: None,
                }
            }),
            ("the array passed", |_, array, _, take| Statement::Call {
                function: take,
                arguments: alloc::vec![array],
                result: None,
            }),
            ("an atomic on a texel of a pick", |f, array, index, _| {
                let (pick, _) = emitted(f, Expression::Access { base: array, index });
                let (texel, _) = emitted(f, Expression::Access { base: pick, index });
                Statement::Atomic {
                    pointer: texel,
                    fun: naga::AtomicFunction::Add,
                    value: index,
                    result: None,
                }
            }),
            ("an image atomic on a pick", |f, array, index, _| {
                let (pick, _) = emitted(f, Expression::Access { base: array, index });
                Statement::ImageAtomic {
                    image: pick,
                    coordinate: index,
                    array_index: None,
                    fun: naga::AtomicFunction::Add,
                    value: index,
                }
            }),
            ("element 4 of four", |f, array, _, _| {
                emitted(
                    f,
                    Expression::AccessIndex {
                        base: array,
                        index: 4,
                    },
                )
                .1
            }),
        ];
        let taken_made: [(&str, Made); 3] = [
            ("a word passed", |_, _, index, take| Statement::Call {
                function: take,
                arguments: alloc::vec![index],
                result: None,
            }),
            ("an atomic on a texel of element 1", |f, array, index, _| {
                let (element, _) = emitted(
                    f,
                    Expression::AccessIndex {
                        base: array,
                        index: 1,
                    },
                );
                let (texel, _) = emitted(
                    f,
                    Expression::Access {
                        base: element,
                        index,
                    },
                );
                Statement::Atomic {
                    pointer: texel,
                    fun: naga::AtomicFunction::Add,
                    value: index,
                    result: None,
                }
            }),
            ("element 3 of four", |f, array, _, _| {
                emitted(
                    f,
                    Expression::AccessIndex {
                        base: array,
                        index: 3,
                    },
                )
                .1
            }),
        ];
        for depth in 0..7 {
            for (what, made) in refused_made {
                assert_eq!(split_made(made, depth), Err(refused()), "{what} at {depth}");
            }
            for (what, made) in taken_made {
                assert_eq!(split_made(made, depth), Ok(()), "{what} at {depth}");
            }
        }
    }

    /// Splits a fragment program sampling an array of `textures` textures and one of `samplers`
    /// samplers (bound from 10 and 20 up): at run time with the texture picked by `i` and the sampler by
    /// `sampler_index`, and with both picked by constants (texture 2, sampler 1), in an entry point
    /// placed after a function of the module's own.
    fn split_samples(textures: u32, samplers: u32, sampler_index: &str) -> Result<Module> {
        let mut m = naga::front::wgsl::parse_str(&alloc::format!(
            "enable wgpu_binding_array;
             @group(0) @binding(0) var t: binding_array<texture_2d<f32>, {textures}>;
             @group(0) @binding(1) var s: binding_array<sampler, {samplers}>;
             fn twice(x: f32) -> f32 {{ return x * 2.0; }}
             @fragment fn main(@location(0) uv: vec2<f32>, @location(1) @interpolate(flat) i: u32,
                 @location(2) @interpolate(flat) j: u32) -> @location(0) vec4<f32> {{
                 return textureSampleLevel(t[i], s[{sampler_index}], uv, 0.0)
                     + textureSampleLevel(t[2], s[1], uv, twice(0.5));
             }}"
        ))
        .expect("parses");
        split_with(&mut m, elements_from_ten, |_, f| Ok(f.clone()))?;
        Ok(m)
    }

    /// The binding of the global `e` of `f` names.
    fn binding_of(m: &Module, f: &Function, e: Handle<Expression>) -> u32 {
        match f.expressions[e] {
            Expression::GlobalVariable(g) => m.global_variables[g].binding.expect("bound").binding,
            ref other => panic!("{other:?} is no global"),
        }
    }

    /// A sample whose texture and sampler are both picked at run time by one index becomes a call
    /// of a helper taking the index and the coordinate (the constant level copied in), whose switch
    /// samples texture element k (binding 10 + k) with sampler element k (binding 20 + k) in case k,
    /// the last as the default; a sample of texture 2 with sampler 1 uses bindings 12 and 21, in an
    /// entry point
    /// placed after a function. The module is valid. Picks at two indices, or from arrays of
    /// different lengths, are refused as a pair.
    #[test]
    fn a_sample_picked_at_run_time_switches_over_the_elements() {
        use naga::valid::{Capabilities, ValidationFlags, Validator};
        let m = split_samples(4, 4, "i").expect("split");
        Validator::new(ValidationFlags::all(), Capabilities::all())
            .validate(&m)
            .expect("valid");
        let (_, helper) = m
            .functions
            .iter()
            .find(|(_, f)| f.body.iter().any(|s| matches!(s, Statement::Switch { .. })))
            .expect("the helper");
        let arguments: Vec<&TypeInner> = helper
            .arguments
            .iter()
            .map(|a| &m.types[a.ty].inner)
            .collect();
        assert_eq!(
            arguments,
            [
                &TypeInner::Scalar(naga::Scalar::U32),
                &TypeInner::Vector {
                    size: naga::VectorSize::Bi,
                    scalar: naga::Scalar::F32
                }
            ]
        );
        let cases = helper
            .body
            .iter()
            .find_map(|s| match s {
                Statement::Switch { cases, .. } => Some(cases),
                _ => None,
            })
            .expect("a switch");
        let mut seen = Vec::new();
        for c in cases {
            let sample = c
                .body
                .iter()
                .find_map(|s| match *s {
                    Statement::Store { value, .. } => Some(value),
                    _ => None,
                })
                .expect("a store");
            let Expression::ImageSample { image, sampler, .. } = helper.expressions[sample] else {
                panic!("{:?}", helper.expressions[sample]);
            };
            seen.push((
                c.value,
                binding_of(&m, helper, image),
                binding_of(&m, helper, sampler),
            ));
        }
        assert_eq!(
            seen,
            [
                (SwitchValue::U32(0), 10, 20),
                (SwitchValue::U32(1), 11, 21),
                (SwitchValue::U32(2), 12, 22),
                (SwitchValue::Default, 13, 23),
            ]
        );
        let main = &m.entry_points[0].function;
        let fixed: Vec<(u32, u32)> = main
            .expressions
            .iter()
            .filter_map(|(_, e)| match *e {
                Expression::ImageSample { image, sampler, .. } => {
                    Some((binding_of(&m, main, image), binding_of(&m, main, sampler)))
                }
                _ => None,
            })
            .collect();
        assert_eq!(fixed, [(12, 21)]);
        let pair = Err(ConvertError::Unsupported(
            crate::refusal::RESOURCE_ARRAY_PAIR,
        ));
        for (textures, samplers, index) in [(4, 4, "j"), (4, 3, "i"), (3, 4, "i")] {
            assert_eq!(
                split_samples(textures, samplers, index).map(|_| ()),
                pair,
                "{textures} {samplers} {index}"
            );
        }
    }

    /// A sampler picked at run time for a texture that a function was given is refused by name: the helper made for the pick can
    /// name no texture but the module's own.
    #[test]
    fn a_sampler_picked_for_a_texture_passed_in_is_refused() {
        let mut m = naga::front::wgsl::parse_str(
            "enable wgpu_binding_array;
             @group(0) @binding(0) var t: texture_2d<f32>;
             @group(0) @binding(1) var s: binding_array<sampler, 4>;
             fn seen(given: texture_2d<f32>, uv: vec2<f32>, i: u32) -> vec4<f32> {
                 return textureSampleLevel(given, s[i], uv, 0.0);
             }
             @fragment fn main(@location(0) uv: vec2<f32>, @location(1) @interpolate(flat) i: u32)
                 -> @location(0) vec4<f32> { return seen(t, uv, i); }",
        )
        .expect("parses");
        let split = split_with(&mut m, elements_from_ten, |_, f| Ok(f.clone()));
        assert_eq!(split, Err(refused()));
    }

    /// An array of textures is read at a signed index as at an unsigned one: element k at k, the last past the
    /// end, by a switch whose cases are of the index's own kind, as naga's validator asks.
    #[test]
    fn a_signed_index_picks_as_an_unsigned_one() {
        use crate::evaluator::{Machine, Texture, Value, f, i, parts, u};
        let mut none = naga::front::wgsl::parse_str(
            "@group(0) @binding(33) var t: texture_2d<f32>;
             @fragment fn main() -> @location(0) vec4f { return textureLoad(t, vec2<i32>(1, 2), 0); }",
        )
        .expect("parses");
        assert_eq!(crate::common::split_arrays(&mut none), Ok(false));
        for signed in [false, true] {
            let kind = if signed { "i32" } else { "u32" };
            let mut m = naga::front::wgsl::parse_str(&alloc::format!(
                "enable wgpu_binding_array;
                 @group(0) @binding(33) var t: binding_array<texture_2d<f32>, 3>;
                 @fragment fn main(@location(0) @interpolate(flat) i: {kind}) -> @location(0) vec4f {{
                     return textureLoad(t[i], vec2<i32>(1, 2), 0);
                 }}"
            ))
            .expect("parses");
            assert_eq!(crate::common::split_arrays(&mut m), Ok(true));
            crate::validate(&m).unwrap_or_else(|e| panic!("{e}"));
            for (index, element) in [(0, 0), (1, 1), (2, 2), (7, 2)] {
                let mut machine = Machine::new(&m).textured(|_| parts(f, &[1.0; 4]));
                let at: Value = if signed { i(index as i32) } else { u(index) };
                machine.enter(alloc::vec![at]);
                let [Texture::Load { image, .. }] = machine.textures[..] else {
                    panic!("{:?}", machine.textures)
                };
                let binding = m.global_variables[image].binding.expect("bound").binding;
                assert_eq!(binding, 33 + element, "{index} as {kind}");
            }
        }
    }

    /// An array of typed buffers is told by its own declaration, wherever among those of the other images it is.
    #[test]
    fn an_array_of_typed_buffers_is_found_among_other_images() {
        let dxil = include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/own/cs_typed_array.dxil"
        ));
        let (words, resources) = super::super::to_spirv(dxil, 0).unwrap();
        let mut spirv = super::super::staged::load(&words).unwrap();
        let declared = super::super::images::prepare(&mut spirv);
        assert!(declared.len() > 1, "{declared:?}");
        let options = naga::front::spv::Options {
            adjust_coordinate_space: false,
            strict_capabilities: false,
            block_ctx_dump_prefix: None,
        };
        let module = super::super::widths::read(&spirv, &options).unwrap();
        // The arrays without a length are as long as the root signature says.
        let variant = VariantKey {
            register_ranges: alloc::vec![
                (crate::dxil::SlotKind::Texture, 0, 3..6),
                (crate::dxil::SlotKind::Storage, 0, 0..4),
            ],
            ..Default::default()
        };
        for turn in 0..declared.len() {
            let mut declared = declared.clone();
            declared.rotate_left(turn);
            let (mut module, mut resources) = (module.clone(), resources.clone());
            let done = split(&mut module, &mut resources, &mut declared, &variant);
            assert_eq!(done, Ok(()), "{turn}");
        }
    }
}
