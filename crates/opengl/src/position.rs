//! What the driver changes of the values the last program before the rasterizer returns: the position, so that stream output takes a
//! geometry program's depth as written and the host draws it in its own clip space; and the distances it clips by, of which OpenGL
//! takes those the application enables.

use crate::outputs::restruct;
use naga::{
    Arena, BinaryOperator, Binding, Block, BuiltIn, Expression, Function, Handle, Literal, Module,
    Range, Span, Statement, SwitchCase, Type, TypeInner, UnaryOperator,
};
use wcontainers_nir::mesa::PositionTransform;

/// Half, which takes OpenGL's depth from -w..w to the host's 0..w.
const HALF: f32 = 0.5;

/// A value made of the one returned, from the function's expressions and the literal the change is given; none to return it no more.
type Change<'c> = &'c dyn Fn(
    &mut Arena<Expression>,
    Handle<Expression>,
    Handle<Expression>,
) -> Option<Handle<Expression>>;

/// Where the returned value holds the one changed, and how it is.
#[derive(Clone, Copy)]
struct Place<'c> {
    /// The result's struct as it is to be, the member changed and how many there were; `None` when the result is the value.
    member: Option<(Handle<Type>, u32, u32)>,
    literal: f32,
    change: Change<'c>,
}

/// The member of the entry point's result that `is` tells, with its struct and how many members that has, or the whole result; none
/// where the program returns no such value.
fn returned_at(
    module: &Module,
    is: impl Fn(&Binding) -> bool,
) -> Option<(Handle<Type>, Option<(Handle<Type>, u32, u32)>)> {
    let result = module.entry_points.first()?.function.result.as_ref()?;
    if result.binding.as_ref().is_some_and(&is) {
        return Some((result.ty, None));
    }
    let TypeInner::Struct { members, .. } = &module.types[result.ty].inner else {
        return None;
    };
    let index = members
        .iter()
        .position(|m| m.binding.as_ref().is_some_and(&is))?;
    let member = (result.ty, index as u32, members.len() as u32);
    Some((members[index].ty, Some(member)))
}

/// Gives at every return of the entry point what `place` changes.
fn change(module: &mut Module, place: Place<'_>) {
    if let Some(entry) = module.entry_points.first_mut() {
        let body = std::mem::take(&mut entry.function.body);
        entry.function.body = rewritten(body, &mut entry.function, place);
    }
}

/// Applies `t` to the position the entry point returns.
pub fn transform(module: &mut Module, t: PositionTransform) -> Result<(), String> {
    let is_position = |b: &Binding| matches!(b, Binding::BuiltIn(BuiltIn::Position { .. }));
    let Some((ty, member)) = returned_at(module, is_position) else {
        return crate::guest::refused(format_args!("a pass-through without a position"));
    };
    let turned =
        |of: &mut Arena<Expression>, position, half| Some(transformed(of, position, half, ty, t));
    change(
        module,
        Place {
            member,
            literal: HALF,
            change: &turned,
        },
    );
    Ok(())
}

/// Leaves the distances `disabled`, a bit each, out of those the entry point clips by: the host clips by every one a program returns,
/// and by none below nought.
pub fn unclipped(module: &mut Module, disabled: u8) {
    let is_distances = |b: &Binding| matches!(b, Binding::BuiltIn(BuiltIn::ClipDistances));
    let Some((ty, member)) = returned_at(module, is_distances) else {
        return;
    };
    let TypeInner::Array {
        size: naga::ArraySize::Constant(count),
        ..
    } = module.types[ty].inner
    else {
        return;
    };
    let clips = |n: u32| disabled.checked_shr(n).is_none_or(|bits| bits & 1 == 0);
    if (0..count.get()).all(clips) {
        return;
    }
    // A device need not know such distances where a program returns none that clips.
    let none = !(0..count.get()).any(clips);
    let member = member.map(|(old, index, members)| match none {
        true => (without(module, old, index), index, members),
        false => (old, index, members),
    });
    let enabled = |of: &mut Arena<Expression>, distances, zero| {
        let mut add = |e| of.append(e, Span::UNDEFINED);
        let components = (0..count.get())
            .map(|index| match clips(index) {
                true => add(Expression::AccessIndex {
                    base: distances,
                    index,
                }),
                false => zero,
            })
            .collect();
        (!none).then(|| add(Expression::Compose { ty, components }))
    };
    change(
        module,
        Place {
            member,
            literal: 0.0,
            change: &enabled,
        },
    );
}

/// The struct `old` without its member `index`, which the entry point returns from now on.
fn without(module: &mut Module, old: Handle<Type>, index: u32) -> Handle<Type> {
    let TypeInner::Struct { members, .. } = &module.types[old].inner else {
        return old;
    };
    let mut members = members.clone();
    members.remove(index as usize);
    let new = restruct(module, old, members);
    let result = module
        .entry_points
        .first_mut()
        .map(|e| &mut e.function.result);
    if let Some(Some(result)) = result {
        result.ty = new;
    }
    new
}

/// `block` with each return's value changed.
fn rewritten(block: Block, f: &mut Function, place: Place<'_>) -> Block {
    let mut out = Block::with_capacity(block.len());
    for (statement, span) in block.span_into_iter() {
        let statement = match statement {
            Statement::Return { value: Some(value) } => Statement::Return {
                value: Some(returned(f, &mut out, value, place)),
            },
            Statement::Block(b) => Statement::Block(rewritten(b, f, place)),
            Statement::If {
                condition,
                accept,
                reject,
            } => Statement::If {
                condition,
                accept: rewritten(accept, f, place),
                reject: rewritten(reject, f, place),
            },
            Statement::Switch { selector, cases } => Statement::Switch {
                selector,
                cases: cases
                    .into_iter()
                    .map(|c| SwitchCase {
                        body: rewritten(c.body, f, place),
                        ..c
                    })
                    .collect(),
            },
            Statement::Loop {
                body,
                continuing,
                break_if,
            } => Statement::Loop {
                body: rewritten(body, f, place),
                continuing: rewritten(continuing, f, place),
                break_if,
            },
            other => other,
        };
        out.push(statement, span);
    }
    out
}

/// The value returned in place of `value`, the part `place` says changed, made in `out`.
fn returned(
    f: &mut Function,
    out: &mut Block,
    value: Handle<Expression>,
    place: Place<'_>,
) -> Handle<Expression> {
    let literal = Expression::Literal(Literal::F32(place.literal));
    let literal = f.expressions.append(literal, Span::UNDEFINED);
    let start = f.expressions.len();
    let member = |of: &mut Arena<Expression>, index| {
        of.append(
            Expression::AccessIndex { base: value, index },
            Span::UNDEFINED,
        )
    };
    let value = match place.member {
        None => (place.change)(&mut f.expressions, value, literal).unwrap_or(value),
        Some((ty, changed, members)) => {
            let old = member(&mut f.expressions, changed);
            let new = (place.change)(&mut f.expressions, old, literal);
            let components = (0..members)
                .filter_map(|m| match m == changed {
                    true => new,
                    false => Some(member(&mut f.expressions, m)),
                })
                .collect();
            let made = Expression::Compose { ty, components };
            f.expressions.append(made, Span::UNDEFINED)
        }
    };
    let made: Range<Expression> = f.expressions.range_from(start);
    out.push(Statement::Emit(made), Span::UNDEFINED);
    value
}

/// `position` as OpenGL's clip space is taken to the host's: y negated, depth halved onto 0..w, then reversed.
fn transformed(
    of: &mut Arena<Expression>,
    position: Handle<Expression>,
    half: Handle<Expression>,
    ty: Handle<Type>,
    t: PositionTransform,
) -> Handle<Expression> {
    let mut add = |e| of.append(e, Span::UNDEFINED);
    let [x, mut y, mut z, w] = std::array::from_fn(|index| {
        add(Expression::AccessIndex {
            base: position,
            index: index as u32,
        })
    });
    if t.flip_y {
        y = add(Expression::Unary {
            op: UnaryOperator::Negate,
            expr: y,
        });
    }
    if t.half_z {
        let sum = add(Expression::Binary {
            op: BinaryOperator::Add,
            left: z,
            right: w,
        });
        z = add(Expression::Binary {
            op: BinaryOperator::Multiply,
            left: sum,
            right: half,
        });
    }
    if t.reverse_z {
        z = add(Expression::Binary {
            op: BinaryOperator::Subtract,
            left: w,
            right: z,
        });
    }
    add(Expression::Compose {
        ty,
        components: vec![x, y, z, w],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The value of every return of `block`, wherever it is.
    fn returns(block: &Block) -> Vec<Handle<Expression>> {
        let of = |statement: &Statement| match statement {
            Statement::Return { value } => value.iter().copied().collect(),
            Statement::Block(b) => returns(b),
            Statement::If { accept, reject, .. } => [returns(accept), returns(reject)].concat(),
            Statement::Switch { cases, .. } => {
                cases.iter().flat_map(|c| returns(&c.body)).collect()
            }
            Statement::Loop {
                body, continuing, ..
            } => [returns(body), returns(continuing)].concat(),
            _ => Vec::new(),
        };
        block.iter().flat_map(of).collect()
    }

    /// Distances none of which is enabled are returned no more, wherever they are among the values; each other value is still the one
    /// returned under its name.
    #[test]
    fn distances_that_clip_nothing_go_from_among_the_others() {
        let values = [
            ("far", "@builtin(clip_distances) far: array<f32, 2>"),
            ("place", "@builtin(position) place: vec4<f32>"),
            ("last", "@location(0) last: f32"),
        ];
        for turned in 0..values.len() {
            let mut values = values;
            values.rotate_left(turned);
            let source = format!(
                "enable clip_distances;
struct Out {{ {} }}
@vertex fn main() -> Out {{ var own: Out; return own; }}",
                values.map(|(_, declared)| declared).join(", ")
            );
            let mut module = naga::front::wgsl::parse_str(&source).expect("a program");
            unclipped(&mut module, 0b11);
            let function = &module.entry_points[0].function;
            let result = function.result.as_ref().expect("a result").ty;
            let TypeInner::Struct { members, .. } = &module.types[result].inner else {
                panic!("{:?}", module.types[result]);
            };
            let names: Vec<_> = members.iter().filter_map(|m| m.name.as_deref()).collect();
            let others = || (0u32..).zip(values).filter(|(_, (name, _))| *name != "far");
            assert_eq!(
                names,
                others().map(|(_, (name, _))| name).collect::<Vec<_>>()
            );
            let given = returns(&function.body);
            let [value] = given[..] else {
                panic!("{given:?}");
            };
            let Expression::Compose { components, .. } = &function.expressions[value] else {
                panic!("{:?}", function.expressions[value]);
            };
            let taken: Vec<_> = components
                .iter()
                .map(|c| match function.expressions[*c] {
                    Expression::AccessIndex { index, .. } => index,
                    ref other => panic!("{other:?}"),
                })
                .collect();
            assert_eq!(taken, others().map(|(at, _)| at).collect::<Vec<_>>());
        }
    }

    /// Of three distances each that is enabled is given and the others are noughts, whichever one or two are enabled, after three other
    /// values.
    #[test]
    fn each_distance_that_is_enabled_is_given() {
        let source = "enable clip_distances;
struct Out {
    @builtin(position) place: vec4<f32>,
    @location(0) first: f32,
    @location(1) second: f32,
    @builtin(clip_distances) far: array<f32, 3>,
}
@vertex fn main() -> Out { var own: Out; return own; }";
        for enabled in 1..7u8 {
            let mut module = naga::front::wgsl::parse_str(source).expect("a program");
            unclipped(&mut module, 0b111 & !enabled);
            let function = &module.entry_points[0].function;
            let at = |e: Handle<Expression>| &function.expressions[e];
            let given = returns(&function.body);
            let [value] = given[..] else {
                panic!("{given:?}");
            };
            let Expression::Compose { components, .. } = at(value) else {
                panic!("{:?}", at(value));
            };
            for (n, member) in (0..3).zip(components) {
                let own =
                    matches!(at(*member), Expression::AccessIndex { index, .. } if *index == n);
                assert!(own, "member {n}: {:?}", at(*member));
            }
            let Expression::Compose { components, .. } = at(components[3]) else {
                panic!("{:?}", at(components[3]));
            };
            for (n, distance) in (0..3).zip(components) {
                match at(*distance) {
                    Expression::AccessIndex { base, index } => {
                        assert_eq!((enabled >> n & 1, *index), (1, n));
                        let from = matches!(at(*base), Expression::AccessIndex { index: 3, .. });
                        assert!(from, "distance {n} of {:?}", at(*base));
                    }
                    _ => assert_eq!(enabled >> n & 1, 0, "distance {n}"),
                }
            }
        }
    }

    /// Every return gives a position made anew of the one it gave, in whichever branch, case or loop it is, and the other values it
    /// gave as they were, whichever place the position has among them.
    #[test]
    fn each_returns_position_is_transformed() {
        let source = "struct Out {
    @location(0) before: vec2<f32>,
    @builtin(position) place: vec4<f32>,
    @location(1) after: f32,
}
@vertex fn main(@builtin(vertex_index) n: u32) -> Out {
    let own = Out(vec2<f32>(1.0), vec4<f32>(2.0), 3.0);
    switch n {
        case 0u: { return own; }
        case 1u, 2u: { return own; }
        default: { if n > 5u { return own; } else { if n < 4u { return own; } } }
    }
    loop { if n == 3u { return own; } { return own; } }
    return own;
}";
        let mut module = naga::front::wgsl::parse_str(source).expect("a program");
        let before = module.entry_points[0].function.expressions.len();
        let turned = PositionTransform {
            flip_y: true,
            half_z: true,
            reverse_z: true,
        };
        transform(&mut module, turned).expect("a position");
        let capabilities = naga::valid::Capabilities::all();
        let flags = naga::valid::ValidationFlags::all();
        let checked = naga::valid::Validator::new(flags, capabilities).validate(&module);
        checked.unwrap_or_else(|e| panic!("{e:?}"));
        let function = &module.entry_points[0].function;
        let given = returns(&function.body);
        assert_eq!(given.len(), 7);
        for value in given {
            assert!(value.index() >= before, "a return as it was");
            let Expression::Compose { components, .. } = &function.expressions[value] else {
                panic!("no result made anew");
            };
            // The first and the last member are the old result's, and the position between them is made of four parts.
            let members = components.iter().map(|c| &function.expressions[*c]);
            let kinds: Vec<_> = members
                .map(|e| match e {
                    Expression::AccessIndex { index, .. } => Some(*index),
                    Expression::Compose { components, .. } => {
                        assert_eq!(components.len(), 4);
                        None
                    }
                    other => panic!("{other:?}"),
                })
                .collect();
            assert_eq!(kinds, [Some(0), None, Some(2)]);
        }
    }
}
