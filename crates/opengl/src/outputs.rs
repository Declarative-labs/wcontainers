//! A fragment program's outputs fitted to the framebuffer's targets: the host requires each output
//! to hold every component of its target's format, of the target's kind, where OpenGL leaves the
//! components a program does not write undefined. An output of another kind reaches its target as
//! its bits, as Gallium's targets take them (st/mesa's clears hand integers through float outputs).

use crate::guest::refused;

use naga::{
    Arena, Block, Expression, Handle, Literal, Module, Scalar, ScalarKind, Span, Statement,
    StructMember, Type, TypeInner, VectorSize,
};

/// The kind of the target at each location.
pub type Targets = Vec<(u32, ScalarKind)>;

/// The bytes of a scalar of every kind the outputs take.
const WIDTH: u8 = Scalar::F32.width;
/// The components of a target's widest format.
const WIDE: u32 = VectorSize::Quad as u32;

/// The value an output fills a component it does not write with: a vertex attribute's, (0, 0, 0,
/// 1).
fn filler(kind: ScalarKind, last: bool) -> Literal {
    match (kind, last) {
        (ScalarKind::Float, false) => Literal::F32(0.0),
        (ScalarKind::Float, true) => Literal::F32(1.0),
        (ScalarKind::Sint, false) => Literal::I32(0),
        (ScalarKind::Sint, true) => Literal::I32(1),
        (_, false) => Literal::U32(0),
        (_, true) => Literal::U32(1),
    }
}

/// The components and kind of a value of type `inner`.
fn shape(inner: &TypeInner) -> Option<(u32, ScalarKind)> {
    match *inner {
        TypeInner::Scalar(s) => Some((1, s.kind)),
        TypeInner::Vector { size, scalar } => Some((size as u32, scalar.kind)),
        _ => None,
    }
}

/// One output to fit: its member of the program's result, a structure as the route makes every one,
/// its shape, the target's kind and the output's new type.
struct Fit {
    member: u32,
    components: u32,
    kind: ScalarKind,
    target: ScalarKind,
    ty: Handle<Type>,
}

/// Fits the first entry point's outputs to `targets`; outputs at no target are left as they are.
pub fn fit(module: &mut Module, targets: &Targets) {
    let Some(result) = module
        .entry_points
        .first()
        .and_then(|e| e.function.result.as_ref())
    else {
        return;
    };
    let target_at = |binding: &Option<naga::Binding>| match binding {
        Some(naga::Binding::Location {
            location,
            blend_src: None | Some(0 | SECOND_SOURCE),
            ..
        }) => targets.iter().find(|(l, _)| l == location).map(|&(_, k)| k),
        _ => None,
    };
    let result_ty = result.ty;
    let TypeInner::Struct { members, .. } = &module.types[result_ty].inner else {
        return;
    };
    let mut members = members.clone();
    let mut fits = Vec::new();
    for (member, m) in (0..).zip(&members) {
        let Some(target) = target_at(&m.binding) else {
            continue;
        };
        let Some((components, kind)) = shape(&module.types[m.ty].inner) else {
            continue;
        };
        if components == WIDE && kind == target {
            continue;
        }
        let ty = module.types.insert(
            Type {
                name: None,
                inner: TypeInner::Vector {
                    size: VectorSize::Quad,
                    scalar: Scalar {
                        kind: target,
                        width: WIDTH,
                    },
                },
            },
            Span::UNDEFINED,
        );
        fits.push(Fit {
            member,
            components,
            kind,
            target,
            ty,
        });
    }
    if fits.is_empty() {
        return;
    }
    for f in &fits {
        members[f.member as usize].ty = f.ty;
    }
    let count = members.len() as u32;
    let new_ty = restruct(module, result_ty, members);
    let function = &mut module.entry_points[0].function;
    if let Some(result) = function.result.as_mut() {
        result.ty = new_ty;
    }
    let body = std::mem::take(&mut function.body);
    let make = |value: Handle<Expression>, exprs: &mut Arena<Expression>| {
        // Literals first: they are never emitted.
        let fillers: Vec<Vec<Handle<Expression>>> = fits
            .iter()
            .map(|f| {
                (f.components..WIDE)
                    .map(|c| {
                        let literal = Expression::Literal(filler(f.target, c + 1 == WIDE));
                        exprs.append(literal, Span::UNDEFINED)
                    })
                    .collect()
            })
            .collect();
        let start = exprs.len();
        let mut fitted = Vec::new();
        for (f, fill) in fits.iter().zip(fillers) {
            let mut e = exprs.append(
                Expression::AccessIndex {
                    base: value,
                    index: f.member,
                },
                Span::UNDEFINED,
            );
            if f.kind != f.target {
                let cast = Expression::As {
                    expr: e,
                    kind: f.target,
                    convert: None,
                };
                e = exprs.append(cast, Span::UNDEFINED);
            }
            if f.components != WIDE {
                let mut components = vec![e];
                components.extend(fill);
                e = exprs.append(
                    Expression::Compose {
                        ty: f.ty,
                        components,
                    },
                    Span::UNDEFINED,
                );
            }
            fitted.push((f.member, e));
        }
        let components = (0..count)
            .map(|index| match fitted.iter().find(|p| p.0 == index) {
                Some(&(_, e)) => e,
                None => exprs.append(
                    Expression::AccessIndex { base: value, index },
                    Span::UNDEFINED,
                ),
            })
            .collect();
        let compose = Expression::Compose {
            ty: new_ty,
            components,
        };
        let new = exprs.append(compose, Span::UNDEFINED);
        (exprs.range_from(start), new)
    };
    function.body = rewrite_returns(body, &mut function.expressions, &make);
}

/// A copy of the structure `old` with `members`, laid out anew.
pub(crate) fn restruct(
    module: &mut Module,
    old: Handle<Type>,
    mut members: Vec<StructMember>,
) -> Handle<Type> {
    let mut layouter = naga::proc::Layouter::default();
    // The members' types are in the module; a failed layout keeps the old offsets.
    if layouter.update(module.to_ctx()).is_err() {
        return old;
    }
    let mut offset = 0;
    let mut alignment = naga::proc::Alignment::ONE;
    for m in &mut members {
        let layout = layouter[m.ty];
        offset = layout.alignment.round_up(offset);
        m.offset = offset;
        offset += layout.size;
        alignment = alignment.max(layout.alignment);
    }
    let name = module.types[old].name.clone();
    module.types.insert(
        Type {
            name,
            inner: TypeInner::Struct {
                members,
                span: alignment.round_up(offset),
            },
        },
        Span::UNDEFINED,
    )
}

/// What a return's value is replaced by: the expressions to emit first, and the new value.
type Remake<'a> = dyn Fn(Handle<Expression>, &mut Arena<Expression>) -> (naga::Range<Expression>, Handle<Expression>)
    + 'a;

/// `block` with every return of a value replaced by what `make` builds from it.
fn rewrite_returns(block: Block, exprs: &mut Arena<Expression>, make: &Remake<'_>) -> Block {
    let mut out = Block::new();
    for (statement, span) in block.span_into_iter() {
        let statement = match statement {
            Statement::Return { value: Some(value) } => {
                let (emitted, new) = make(value, exprs);
                out.push(Statement::Emit(emitted), span);
                Statement::Return { value: Some(new) }
            }
            Statement::Block(b) => Statement::Block(rewrite_returns(b, exprs, make)),
            Statement::If {
                condition,
                accept,
                reject,
            } => Statement::If {
                condition,
                accept: rewrite_returns(accept, exprs, make),
                reject: rewrite_returns(reject, exprs, make),
            },
            Statement::Switch { selector, cases } => Statement::Switch {
                selector,
                cases: cases
                    .into_iter()
                    .map(|c| naga::SwitchCase {
                        body: rewrite_returns(c.body, exprs, make),
                        ..c
                    })
                    .collect(),
            },
            Statement::Loop {
                body,
                continuing,
                break_if,
            } => Statement::Loop {
                body: rewrite_returns(body, exprs, make),
                continuing: rewrite_returns(continuing, exprs, make),
                break_if,
            },
            other => other,
        };
        out.push(statement, span);
    }
    out
}

/// The blend's second source: the colour a fragment program gives beside its first at location 0.
const SECOND_SOURCE: u32 = 1;

/// Adds to the first entry point a second source for blending at location 0 holding `alpha` (f32
/// bits) in every channel, for a blend block reading the blend constant's colour and its alpha on
/// a back end with only the first as a factor (`BlendInShader`): the alpha is read as the second
/// source's. The draw has one target, so the outputs at other locations, which the second source
/// excludes, are dropped: they reach no target.
pub fn second_source(module: &mut Module, alpha: u32) -> Result<(), String> {
    let Some(result) = module
        .entry_points
        .first()
        .and_then(|e| e.function.result.as_ref())
    else {
        return refused(format_args!(
            "a second source for a program without outputs"
        ));
    };
    let result_ty = result.ty;
    let TypeInner::Struct { members, .. } = &module.types[result_ty].inner else {
        return refused(format_args!(
            "a second source for a program whose result is no structure"
        ));
    };
    // The members the draw takes, each with its place in the result.
    let mut kept = Vec::new();
    for (index, mut m) in (0u32..).zip(members.iter().cloned()) {
        if let Some(naga::Binding::Location {
            location,
            blend_src,
            ..
        }) = &mut m.binding
        {
            if *location != 0 {
                continue;
            }
            *blend_src = Some(0);
        }
        kept.push((index, m));
    }
    let colour =
        |(_, m): &(u32, StructMember)| matches!(m.binding, Some(naga::Binding::Location { .. }));
    if !kept.iter().any(colour) {
        return refused(format_args!(
            "a second source for a program writing no colour"
        ));
    }
    let (kept, mut members): (Vec<u32>, Vec<StructMember>) = kept.into_iter().unzip();
    let ty = module.types.insert(
        Type {
            name: None,
            inner: TypeInner::Vector {
                size: VectorSize::Quad,
                scalar: Scalar::F32,
            },
        },
        Span::UNDEFINED,
    );
    members.push(StructMember {
        name: None,
        ty,
        binding: Some(naga::Binding::Location {
            location: 0,
            interpolation: None,
            sampling: None,
            blend_src: Some(SECOND_SOURCE),
            per_primitive: false,
        }),
        offset: 0,
    });
    let new_ty = restruct(module, result_ty, members);
    let function = &mut module.entry_points[0].function;
    if let Some(result) = function.result.as_mut() {
        result.ty = new_ty;
    }
    let body = std::mem::take(&mut function.body);
    let make = |value: Handle<Expression>, exprs: &mut Arena<Expression>| {
        let literal = exprs.append(
            Expression::Literal(Literal::F32(f32::from_bits(alpha))),
            Span::UNDEFINED,
        );
        let start = exprs.len();
        let mut components: Vec<Handle<Expression>> = kept
            .iter()
            .map(|&index| {
                exprs.append(
                    Expression::AccessIndex { base: value, index },
                    Span::UNDEFINED,
                )
            })
            .collect();
        components.push(exprs.append(
            Expression::Splat {
                size: VectorSize::Quad,
                value: literal,
            },
            Span::UNDEFINED,
        ));
        let compose = Expression::Compose {
            ty: new_ty,
            components,
        };
        let new = exprs.append(compose, Span::UNDEFINED);
        (exprs.range_from(start), new)
    };
    function.body = rewrite_returns(body, &mut function.expressions, &make);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The one member of each entry of a program's result: its offset, the bytes it takes and its binding.
    fn members(module: &Module) -> (Vec<(u32, u32, naga::Binding)>, u32) {
        let result = module.entry_points[0].function.result.as_ref();
        let result = result.expect("a result");
        assert!(result.binding.is_none());
        let TypeInner::Struct { members, span } = &module.types[result.ty].inner else {
            panic!("no structure");
        };
        let each = members.iter().map(|m| {
            let size = module.types[m.ty].inner.size(module.to_ctx());
            (m.offset, size, m.binding.clone().expect("a binding"))
        });
        (each.collect(), *span)
    }

    fn valid(module: &Module) {
        let capabilities = naga::valid::Capabilities::all();
        let flags = naga::valid::ValidationFlags::all();
        let checked = naga::valid::Validator::new(flags, capabilities).validate(module);
        checked.unwrap_or_else(|e| panic!("{e:?}"));
    }

    fn at(location: u32, blend_src: Option<u32>) -> naga::Binding {
        naga::Binding::Location {
            location,
            interpolation: None,
            sampling: None,
            blend_src,
            per_primitive: false,
        }
    }

    const NARROW: &str = "struct Out {
    @builtin(frag_depth) depth: f32,
    @location(0) first: vec2<f32>,
    @location(1) second: u32,
    @location(2) third: vec4<f32>,
}
@fragment fn main() -> Out { return Out(0.5, vec2<f32>(0.25), 7u, vec4<f32>(1.0)); }";

    /// Each output at a target is as wide as four and of the target's kind, the others as they were, laid out one after another
    /// as each is aligned.
    #[test]
    fn a_result_is_laid_out_anew_where_its_outputs_grow() {
        let mut module = naga::front::wgsl::parse_str(NARROW).expect("a program");
        fit(
            &mut module,
            &vec![(0, ScalarKind::Float), (1, ScalarKind::Sint)],
        );
        valid(&module);
        let depth = naga::Binding::BuiltIn(naga::BuiltIn::FragDepth);
        let mut want = vec![(0, 4, depth.clone())];
        want.extend([0, 1, 2].map(|n| (16 * (n + 1), 16, at(n, None))));
        let (got, span) = members(&module);
        let plain = |(offset, size, binding): (u32, u32, naga::Binding)| match binding {
            naga::Binding::Location { location, .. } => (offset, size, Some(location)),
            _ => (offset, size, None),
        };
        let [got, want] = [got, want].map(|m| m.into_iter().map(plain).collect::<Vec<_>>());
        assert_eq!((got, span), (want, 64));
        // The second is a number of its target's kind.
        let result = module.entry_points[0].function.result.as_ref();
        let ty = result.expect("a result").ty;
        let TypeInner::Struct { members, .. } = &module.types[ty].inner else {
            panic!("no structure");
        };
        let second = module.types[members[2].ty].inner.scalar();
        assert_eq!(second.map(|s| s.kind), Some(ScalarKind::Sint));
    }

    /// Of four outputs each is of the kind of its own target, whichever places the targets come in, and what it lacks is a nought or an
    /// alpha of one of that kind; two programs one after the other each have their own.
    #[test]
    fn each_of_four_outputs_is_of_its_own_targets_kind() {
        use ScalarKind::{Float, Sint, Uint};
        let source = "struct Out {
    @location(0) a: f32, @location(1) b: vec2<f32>, @location(2) c: vec3<u32>, @location(3) d: vec2<i32>,
}
@fragment fn main() -> Out { return Out(1.0, vec2<f32>(2.0), vec3<u32>(3u), vec2<i32>(4)); }";
        for kinds in [[Sint, Float, Float, Uint], [Float, Uint, Sint, Float]] {
            let mut module = naga::front::wgsl::parse_str(source).expect("a program");
            let mut targets: Targets = (0..).zip(kinds).collect();
            targets.reverse();
            fit(&mut module, &targets);
            valid(&module);
            let function = &module.entry_points[0].function;
            let result = function.result.as_ref().expect("a result").ty;
            let TypeInner::Struct { members, .. } = &module.types[result].inner else {
                panic!("no structure");
            };
            let given: Vec<_> = members
                .iter()
                .map(|m| {
                    let inner = &module.types[m.ty].inner;
                    let TypeInner::Vector { size, scalar } = *inner else {
                        panic!("{inner:?}");
                    };
                    assert_eq!(size, VectorSize::Quad);
                    scalar.kind
                })
                .collect();
            assert_eq!(given, kinds);
            // What fills an output is of its kind: the last of it a one, and the others noughts.
            let Some(naga::Statement::Return { value: Some(value) }) = function.body.last() else {
                panic!("{:?}", function.body);
            };
            let Expression::Compose { components, .. } = &function.expressions[*value] else {
                panic!("{:?}", function.expressions[*value]);
            };
            for ((output, kind), own) in components.iter().zip(kinds).zip([1usize, 2, 3, 2]) {
                let Expression::Compose { components, .. } = &function.expressions[*output] else {
                    panic!("{:?}", function.expressions[*output]);
                };
                let fills: Vec<_> = components
                    .iter()
                    .filter_map(|c| match function.expressions[*c] {
                        Expression::Literal(literal) => Some(literal),
                        _ => None,
                    })
                    .collect();
                let of = |one: bool| match kind {
                    Sint => Literal::I32(one.into()),
                    Uint => Literal::U32(one.into()),
                    _ => Literal::F32(if one { 1.0 } else { 0.0 }),
                };
                let want: Vec<_> = (own..4).map(|c| of(c == 3)).collect();
                assert_eq!(fills, want, "{own} numbers of {kind:?}");
            }
        }
    }

    /// A second source is found beside a colour that comes after two values that are none, which are given as they were.
    #[test]
    fn a_colour_after_two_others_takes_a_second_source() {
        let source = "struct Out {
    @builtin(frag_depth) depth: f32,
    @builtin(sample_mask) mask: u32,
    @location(1) other: vec4<f32>,
    @location(0) colour: vec4<f32>,
}
@fragment fn main() -> Out { return Out(0.5, 3u, vec4<f32>(0.0), vec4<f32>(1.0)); }";
        let mut module = naga::front::wgsl::parse_str(source).expect("a program");
        second_source(&mut module, 0.75f32.to_bits()).expect("a second source");
        valid(&module);
        let (got, _) = members(&module);
        let colours = got.iter().map(|(_, _, binding)| match binding {
            naga::Binding::Location {
                location,
                blend_src,
                ..
            } => Some((*location, *blend_src)),
            _ => None,
        });
        let want = [None, None, Some((0, Some(0))), Some((0, Some(1)))];
        assert_eq!(colours.collect::<Vec<_>>(), want);
        let function = &module.entry_points[0].function;
        let Some(naga::Statement::Return { value: Some(value) }) = function.body.last() else {
            panic!("{:?}", function.body);
        };
        let Expression::Compose { components, .. } = &function.expressions[*value] else {
            panic!("{:?}", function.expressions[*value]);
        };
        let taken: Vec<_> = components
            .iter()
            .map(|c| match function.expressions[*c] {
                Expression::AccessIndex { index, .. } => Some(index),
                _ => None,
            })
            .collect();
        assert_eq!(taken, [Some(0), Some(1), Some(3), None]);
    }

    /// Every return gives the new result, in whichever branch, case or loop it is.
    #[test]
    fn each_return_gives_the_result_that_is_fitted() {
        let source = "struct Out { @location(0) colour: vec2<f32> }
@fragment fn main(@location(0) @interpolate(flat) n: i32) -> Out {
    switch n {
        case 0: { return Out(vec2<f32>(0.0)); }
        case 1, 2: { return Out(vec2<f32>(1.0)); }
        default: { if n > 5 { return Out(vec2<f32>(2.0)); } else { if n < 0 { return Out(vec2<f32>(3.0)); } } }
    }
    loop { if n == 3 { return Out(vec2<f32>(4.0)); } { return Out(vec2<f32>(5.0)); } }
    return Out(vec2<f32>(6.0));
}";
        let mut module = naga::front::wgsl::parse_str(source).expect("a program");
        fit(&mut module, &vec![(0, ScalarKind::Float)]);
        // A return of the old result is none of the new one's type.
        valid(&module);
        fn returns(block: &naga::Block) -> usize {
            let of = |s: &naga::Statement| match s {
                naga::Statement::Return { .. } => 1,
                naga::Statement::Block(block) => returns(block),
                naga::Statement::If { accept, reject, .. } => returns(accept) + returns(reject),
                naga::Statement::Loop {
                    body, continuing, ..
                } => returns(body) + returns(continuing),
                naga::Statement::Switch { cases, .. } => {
                    cases.iter().map(|case| returns(&case.body)).sum()
                }
                _ => 0,
            };
            block.iter().map(of).sum()
        }
        assert_eq!(returns(&module.entry_points[0].function.body), 7);
        let (got, _) = members(&module);
        let [(offset, size, naga::Binding::Location { location, .. })] = got[..] else {
            panic!("{got:?}");
        };
        assert_eq!((offset, size, location), (0, 16, 0));
    }

    /// A second source stands beside the colour at location 0 and what is no colour, in place of the colours after it; a program
    /// without a colour there has none to give.
    #[test]
    fn a_second_source_takes_the_place_of_the_later_colours() {
        let mut module = naga::front::wgsl::parse_str(NARROW).expect("a program");
        // As the driver does, after the outputs are as wide as their targets.
        fit(&mut module, &vec![(0, ScalarKind::Float)]);
        second_source(&mut module, 0.75f32.to_bits()).expect("a second source");
        valid(&module);
        let (got, span) = members(&module);
        let sources: Vec<_> = got
            .iter()
            .map(|(offset, _, binding)| match binding {
                naga::Binding::Location {
                    location,
                    blend_src,
                    ..
                } => (*offset, Some((*location, *blend_src))),
                _ => (*offset, None),
            })
            .collect();
        let want = [
            (0, None),
            (16, Some((0, Some(0)))),
            (32, Some((0, Some(1)))),
        ];
        assert_eq!((sources.as_slice(), span), (&want[..], 48));
        let last = "struct Out { @location(0) first: vec4<f32>, @builtin(frag_depth) depth: f32 }
@fragment fn main() -> Out { return Out(vec4<f32>(1.0), 0.5); }";
        let mut module = naga::front::wgsl::parse_str(last).expect("a program");
        second_source(&mut module, 0).expect("a second source");
        valid(&module);
        let none = "struct Out { @builtin(frag_depth) depth: f32, @location(1) second: vec4<f32> }
@fragment fn main() -> Out { return Out(0.5, vec4<f32>(1.0)); }";
        let mut module = naga::front::wgsl::parse_str(none).expect("a program");
        assert!(second_source(&mut module, 0).is_err());
    }
}
