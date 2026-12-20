//! Components of a constant buffer picked at run time. dxil-spirv reads them through a second view
//! of the buffer, an array of scalars (or pairs) packed 4 bytes apart; WebGPU's uniform arrays step
//! by 16 bytes, and WGSL takes one variable per binding. Each read of that view becomes a call of a
//! function reading the same bytes through the buffer's own view of 16-byte rows; the second view
//! goes.

use super::{Placed, functions_first, place_calls};
use crate::ConvertError;
use crate::build::{VEC4 as ROW_COMPONENTS, WORD};
use alloc::vec::Vec;
use naga::proc::Alignment;
use naga::{
    AddressSpace, BinaryOperator, Expression, Function, FunctionArgument, FunctionResult,
    GlobalVariable, Handle, Literal, Module, Range, Scalar, ScalarKind, Span, Statement, Type,
    TypeInner, VectorSize,
};

type Result<T> = core::result::Result<T, ConvertError>;

fn refused() -> ConvertError {
    ConvertError::Unsupported(crate::refusal::CONSTANT_COMPONENT_INDEXING)
}

/// The array a constant buffer's view holds: its element type and stride.
fn array_of(module: &Module, v: &GlobalVariable) -> Option<(Handle<Type>, u32)> {
    let TypeInner::Struct { ref members, .. } = module.types[v.ty].inner else {
        return None;
    };
    match members[..] {
        [ref m] => match module.types[m.ty].inner {
            TypeInner::Array { base, stride, .. } => Some((base, stride)),
            _ => None,
        },
        _ => None,
    }
}

/// The element a read picks: at run time, or by a constant.
#[derive(Clone, Copy)]
enum Index {
    Run(Handle<Expression>),
    Constant(u32),
}

/// A view of words, and the view of rows at its binding.
struct View {
    words: Handle<GlobalVariable>,
    rows: Handle<GlobalVariable>,
    /// The element read: its scalar and its count of components.
    scalar: Scalar,
    components: u32,
    /// The scalar of the rows' components.
    row_scalar: Scalar,
    ty: Handle<Type>,
}

/// The function reading element `index` of `view` through its rows.
fn reader(module: &mut Module, view: &View) -> Function {
    let u32_ty = module.types.insert(
        Type {
            name: None,
            inner: TypeInner::Scalar(Scalar::U32),
        },
        Span::UNDEFINED,
    );
    let mut f = Function {
        arguments: alloc::vec![FunctionArgument {
            name: None,
            ty: u32_ty,
            binding: None,
        }],
        result: Some(FunctionResult {
            ty: view.ty,
            binding: None,
        }),
        ..Default::default()
    };
    let span = Span::UNDEFINED;
    let index = f.expressions.append(Expression::FunctionArgument(0), span);
    let literal = |f: &mut Function, n: u32| {
        f.expressions
            .append(Expression::Literal(Literal::U32(n)), span)
    };
    let words_per = literal(&mut f, view.components);
    let per_row = literal(&mut f, ROW_COMPONENTS);
    let rows = f
        .expressions
        .append(Expression::GlobalVariable(view.rows), span);
    let first = f.expressions.append(
        Expression::Binary {
            op: BinaryOperator::Multiply,
            left: index,
            right: words_per,
        },
        span,
    );
    let row = f.expressions.append(
        Expression::Binary {
            op: BinaryOperator::Divide,
            left: first,
            right: per_row,
        },
        span,
    );
    let column = f.expressions.append(
        Expression::Binary {
            op: BinaryOperator::Modulo,
            left: first,
            right: per_row,
        },
        span,
    );
    let array = f.expressions.append(
        Expression::AccessIndex {
            base: rows,
            index: 0,
        },
        span,
    );
    let pointer = f.expressions.append(
        Expression::Access {
            base: array,
            index: row,
        },
        span,
    );
    let value = f.expressions.append(Expression::Load { pointer }, span);
    let start = first;
    let mut components = Vec::new();
    for k in 0..view.components {
        let at = if k == 0 {
            column
        } else {
            let k = literal(&mut f, k);
            f.expressions.append(
                Expression::Binary {
                    op: BinaryOperator::Add,
                    left: column,
                    right: k,
                },
                span,
            )
        };
        let mut c = f.expressions.append(
            Expression::Access {
                base: value,
                index: at,
            },
            span,
        );
        if view.scalar.kind != view.row_scalar.kind {
            c = f.expressions.append(
                Expression::As {
                    expr: c,
                    kind: view.scalar.kind,
                    convert: None,
                },
                span,
            );
        }
        components.push(c);
    }
    let result = match components[..] {
        [one] => one,
        _ => f.expressions.append(
            Expression::Compose {
                ty: view.ty,
                components,
            },
            span,
        ),
    };
    // Literals are not emitted; every other expression from the first product on is.
    let emitted: Vec<Handle<Expression>> = f
        .expressions
        .iter()
        .filter(|(h, e)| *h >= start && !matches!(e, Expression::Literal(_)))
        .map(|(h, _)| h)
        .collect();
    for h in emitted {
        f.body
            .push(Statement::Emit(Range::new_from_bounds(h, h)), span);
    }
    f.body.push(
        Statement::Return {
            value: Some(result),
        },
        span,
    );
    f
}

/// Rewrites every read of a constant buffer's view of words (above). A view used otherwise than by
/// such reads, or of elements that straddle rows, stays refused.
pub(super) fn rows(module: &mut Module) -> Result<()> {
    let uniform = |(h, v): (Handle<GlobalVariable>, &GlobalVariable)| {
        (v.space == AddressSpace::Uniform).then_some(h)
    };
    let uniforms: Vec<_> = module.global_variables.iter().filter_map(uniform).collect();
    let mut views = Vec::new();
    for &words in &uniforms {
        let v = &module.global_variables[words];
        let Some((element, stride)) = array_of(module, v) else {
            continue;
        };
        if Alignment::MIN_UNIFORM.is_aligned(stride) {
            continue;
        }
        let (scalar, components) = match module.types[element].inner {
            TypeInner::Scalar(s) => (s, 1),
            TypeInner::Vector { size, scalar } => (scalar, size as u32),
            _ => return Err(refused()),
        };
        // An element must lie inside one row.
        if scalar.width as u32 != WORD
            || stride != components * WORD
            || !ROW_COMPONENTS.is_multiple_of(components)
        {
            return Err(refused());
        }
        let rows = uniforms.iter().copied().find(|&r| {
            let other = &module.global_variables[r];
            r != words
                && other.binding == v.binding
                && array_of(module, other).is_some_and(|(row, row_stride)| {
                    Alignment::MIN_UNIFORM.is_aligned(row_stride)
                        && matches!(module.types[row].inner,
                            TypeInner::Vector { size: VectorSize::Quad, scalar } if scalar.width as u32 == WORD)
                })
        });
        let Some(rows) = rows else {
            return Err(refused());
        };
        let row_scalar =
            match module.types[array_of(module, &module.global_variables[rows]).unwrap().0].inner {
                TypeInner::Vector { scalar, .. } => scalar,
                _ => unreachable!("checked above"),
            };
        views.push(View {
            words,
            rows,
            scalar,
            components,
            row_scalar,
            ty: element,
        });
    }
    if views.is_empty() {
        return Ok(());
    }

    // Each read: the function (index into functions, then entry points), the load, the element's
    // index (an expression, or a constant), and the view.
    let n = module.functions.len();
    let all: Vec<&Function> = module
        .functions
        .iter()
        .map(|(_, f)| f)
        .chain(module.entry_points.iter().map(|e| &e.function))
        .collect();
    let mut reads: Vec<(usize, Handle<Expression>, Index, usize)> = Vec::new();
    for (i, f) in all.iter().enumerate() {
        let view_of = |g: Handle<Expression>| match f.expressions[g] {
            Expression::GlobalVariable(v) => views.iter().position(|w| w.words == v),
            _ => None,
        };
        // Every use of a view must be a read of one element: member 0, an element, a load.
        for (h, e) in f.expressions.iter() {
            match *e {
                Expression::AccessIndex { base, index } if view_of(base).is_some() => {
                    if index != 0 {
                        return Err(refused());
                    }
                }
                Expression::Load { pointer } => {
                    let (base, index) = match f.expressions[pointer] {
                        Expression::Access { base, index } => (base, Index::Run(index)),
                        Expression::AccessIndex { base, index } => (base, Index::Constant(index)),
                        _ => continue,
                    };
                    let Expression::AccessIndex { base: g, .. } = f.expressions[base] else {
                        continue;
                    };
                    if let Some(v) = view_of(g) {
                        reads.push((i, h, index, v));
                    }
                }
                _ => {}
            }
        }
        let members = f
            .expressions
            .iter()
            .filter(|(_, e)| {
                matches!(**e, Expression::Access { base, .. } | Expression::AccessIndex { base, .. }
                    if matches!(f.expressions[base], Expression::AccessIndex { base: g, .. } if view_of(g).is_some()))
            })
            .count();
        let read_here = reads.iter().filter(|r| r.0 == i).count();
        if members != read_here {
            return Err(refused());
        }
    }
    let built: Vec<Function> = (0..views.len())
        .map(|v| reader(module, &views[v]))
        .collect();
    let (helpers, moved) = functions_first(module, |module| -> Vec<Handle<Function>> {
        built
            .into_iter()
            .map(|h| module.functions.append(h, Span::UNDEFINED))
            .collect()
    });
    for i in 0..n + module.entry_points.len() {
        let f = match moved.get(i) {
            Some(&h) => &mut module.functions[h],
            None => &mut module.entry_points[i - n].function,
        };
        let mut calls = Vec::new();
        for &(_, load, index, v) in reads.iter().filter(|r| r.0 == i) {
            let (argument, pre) = match index {
                Index::Run(index) => {
                    let a = f.expressions.append(
                        Expression::As {
                            expr: index,
                            kind: ScalarKind::Uint,
                            convert: None,
                        },
                        Span::UNDEFINED,
                    );
                    (a, Some(Range::new_from_bounds(a, a)))
                }
                Index::Constant(k) => (
                    f.expressions
                        .append(Expression::Literal(Literal::U32(k)), Span::UNDEFINED),
                    None,
                ),
            };
            // The view's pointer, no longer loaded, points at the first row instead.
            if let Expression::Load { pointer } = f.expressions[load]
                && let Expression::Access { base, .. } | Expression::AccessIndex { base, .. } =
                    f.expressions[pointer]
            {
                *f.expressions.get_mut(pointer) = Expression::AccessIndex { base, index: 0 };
            }
            calls.push(Placed {
                result: load,
                function: helpers[v],
                arguments: alloc::vec![argument],
                pre,
            });
        }
        // The views of words, read no more, become their rows'.
        for (_, e) in f.expressions.iter_mut() {
            if let Expression::GlobalVariable(g) = e
                && let Some(view) = views.iter().find(|w| w.words == *g)
            {
                *g = view.rows;
            }
        }
        place_calls(f, &calls);
    }
    naga::compact::compact(module, naga::compact::KeepUnused::No);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::num::NonZeroU32;
    use naga::{ArraySize, EntryPoint, ResourceBinding, ShaderStage, StructMember};

    fn ty(module: &mut Module, inner: TypeInner) -> Handle<Type> {
        module
            .types
            .insert(Type { name: None, inner }, Span::UNDEFINED)
    }

    /// A uniform variable at binding (0, 0) holding one array of `count` elements of `element`,
    /// `stride` bytes apart.
    fn view(
        module: &mut Module,
        element: TypeInner,
        stride: u32,
        count: u32,
    ) -> Handle<GlobalVariable> {
        let base = ty(module, element);
        let array = ty(
            module,
            TypeInner::Array {
                base,
                size: ArraySize::Constant(NonZeroU32::new(count).expect("a count")),
                stride,
            },
        );
        let block = ty(
            module,
            TypeInner::Struct {
                members: alloc::vec![StructMember {
                    name: None,
                    ty: array,
                    binding: None,
                    offset: 0,
                }],
                span: 64,
            },
        );
        module.global_variables.append(
            GlobalVariable {
                name: None,
                space: AddressSpace::Uniform,
                binding: Some(ResourceBinding {
                    group: 0,
                    binding: 0,
                }),
                ty: block,
                init: None,
                memory_decorations: Default::default(),
            },
            Span::UNDEFINED,
        )
    }

    /// How an element of the view of words is read.
    #[derive(Clone, Copy)]
    enum Read {
        /// Picked at run time (by an index not folded to a constant), the element given.
        Run(u32),
        Constant(u32),
        /// One pointer to the element, loaded twice.
        Twice(u32),
        /// A member of the view other than its array, read by nothing.
        Member(u32),
        /// A pointer to the element, loaded by nothing.
        Unloaded(u32),
        /// Component 1 of the element, loaded through a pointer to the element.
        Component(u32),
    }

    /// A compute program reading the view of words of `element` (`stride` bytes apart, 64 bytes in
    /// all) in each way of `reads`, beside a view of rows of `row` 16 bytes apart at the same binding;
    /// each value read is stored into a private variable of its own.
    fn program(element: TypeInner, stride: u32, row: TypeInner, reads: &[Read]) -> Module {
        let mut module = Module::default();
        let words = view(&mut module, element.clone(), stride, 64 / stride);
        view(&mut module, row, 16, 4);
        let element = ty(&mut module, element);
        let mut f = Function::default();
        let span = Span::UNDEFINED;
        let emit = |f: &mut Function, e: Expression| {
            let h = f.expressions.append(e, span);
            f.body
                .push(Statement::Emit(Range::new_from_bounds(h, h)), span);
            h
        };
        let base = f
            .expressions
            .append(Expression::GlobalVariable(words), span);
        let array = emit(&mut f, Expression::AccessIndex { base, index: 0 });
        for &read in reads {
            let (pointer, loads) = match read {
                Read::Unloaded(k) | Read::Component(k) => {
                    let index = f
                        .expressions
                        .append(Expression::Literal(Literal::U32(k)), span);
                    let element = emit(&mut f, Expression::Access { base: array, index });
                    if matches!(read, Read::Component(_)) {
                        let component = emit(
                            &mut f,
                            Expression::AccessIndex {
                                base: element,
                                index: 1,
                            },
                        );
                        emit(&mut f, Expression::Load { pointer: component });
                    }
                    continue;
                }
                Read::Member(m) => {
                    emit(&mut f, Expression::AccessIndex { base, index: m });
                    continue;
                }
                Read::Run(k) | Read::Twice(k) => {
                    let index = f
                        .expressions
                        .append(Expression::Literal(Literal::U32(k)), span);
                    let loads = if matches!(read, Read::Twice(_)) { 2 } else { 1 };
                    (
                        emit(&mut f, Expression::Access { base: array, index }),
                        loads,
                    )
                }
                Read::Constant(k) => (
                    emit(
                        &mut f,
                        Expression::AccessIndex {
                            base: array,
                            index: k,
                        },
                    ),
                    1,
                ),
            };
            for _ in 0..loads {
                let value = emit(&mut f, Expression::Load { pointer });
                let out = module.global_variables.append(
                    GlobalVariable {
                        name: None,
                        space: AddressSpace::Private,
                        binding: None,
                        ty: element,
                        init: None,
                        memory_decorations: Default::default(),
                    },
                    span,
                );
                let pointer = f.expressions.append(Expression::GlobalVariable(out), span);
                f.body.push(Statement::Store { pointer, value }, span);
            }
        }
        module.entry_points.push(EntryPoint {
            name: crate::ENTRY_POINT.into(),
            stage: ShaderStage::Compute,
            early_depth_test: None,
            workgroup_size: [1; 3],
            workgroup_size_overrides: None,
            function: f,
            mesh_info: None,
            task_payload: None,
            incoming_ray_payload: None,
        });
        module
    }

    /// A value the reader works with: a word, a row of four, the rows, or a vector of words.
    #[derive(Clone, Debug, PartialEq)]
    enum Value {
        Word(u32),
        Row([u32; 4]),
        Rows,
        Words(Vec<u32>),
    }

    /// The bits `f` (a reader made by `rows`) returns for element `index` when row `r` holds the
    /// words `4r` to `4r + 3` plus 100: interpreted expression by expression.
    fn read(f: &Function, index: u32) -> Vec<u32> {
        fn eval(f: &Function, e: Handle<Expression>, index: u32) -> Value {
            let word = |e| match eval(f, e, index) {
                Value::Word(w) => w,
                v => panic!("{v:?} is not a word"),
            };
            match f.expressions[e] {
                Expression::FunctionArgument(0) => Value::Word(index),
                Expression::Literal(Literal::U32(k)) => Value::Word(k),
                Expression::Binary { op, left, right } => {
                    let (l, r) = (word(left), word(right));
                    Value::Word(match op {
                        BinaryOperator::Multiply => l * r,
                        BinaryOperator::Divide => l / r,
                        BinaryOperator::Modulo => l % r,
                        BinaryOperator::Add => l + r,
                        op => panic!("{op:?}"),
                    })
                }
                Expression::GlobalVariable(_) => Value::Rows,
                Expression::AccessIndex { base, index: 0 }
                    if eval(f, base, index) == Value::Rows =>
                {
                    Value::Rows
                }
                Expression::Access { base, index: at } => match eval(f, base, index) {
                    Value::Rows => {
                        let r = word(at);
                        Value::Row([0, 1, 2, 3].map(|c| 100 + 4 * r + c))
                    }
                    Value::Row(row) => Value::Word(row[word(at) as usize]),
                    v => panic!("{v:?} cannot be indexed"),
                },
                Expression::Load { pointer } => eval(f, pointer, index),
                Expression::As {
                    expr,
                    convert: None,
                    ..
                } => eval(f, expr, index),
                Expression::Compose { ref components, .. } => {
                    Value::Words(components.iter().map(|&c| word(c)).collect())
                }
                ref e => panic!("{e:?}"),
            }
        }
        let value = f.body.iter().find_map(|s| match *s {
            Statement::Return { value: Some(v) } => Some(v),
            _ => None,
        });
        match eval(f, value.expect("a return"), index) {
            Value::Word(w) => alloc::vec![w],
            Value::Words(w) => w,
            v => panic!("{v:?}"),
        }
    }

    /// Whether the module is valid to naga.
    fn valid(module: &Module) -> bool {
        use naga::valid::{Capabilities, ValidationFlags, Validator};
        Validator::new(ValidationFlags::all(), Capabilities::all())
            .validate(module)
            .is_ok()
    }

    /// The argument of each call of a function in the entry point, as a literal word where it is one,
    /// and whether it is the index read as unsigned.
    fn arguments(module: &Module) -> Vec<(Option<u32>, bool)> {
        let f = &module.entry_points[0].function;
        f.body
            .iter()
            .filter_map(|s| match *s {
                Statement::Call { ref arguments, .. } => Some(match f.expressions[arguments[0]] {
                    Expression::Literal(Literal::U32(k)) => (Some(k), false),
                    Expression::As {
                        expr,
                        kind: ScalarKind::Uint,
                        convert: None,
                    } => (
                        match f.expressions[expr] {
                            Expression::Literal(Literal::U32(k)) => Some(k),
                            _ => None,
                        },
                        true,
                    ),
                    _ => (None, false),
                }),
                _ => None,
            })
            .collect()
    }

    const VEC2_F32: TypeInner = TypeInner::Vector {
        size: VectorSize::Bi,
        scalar: Scalar::F32,
    };
    const VEC4_U32: TypeInner = TypeInner::Vector {
        size: VectorSize::Quad,
        scalar: Scalar::U32,
    };
    const VEC4_F32: TypeInner = TypeInner::Vector {
        size: VectorSize::Quad,
        scalar: Scalar::F32,
    };

    /// A view of float pairs packed 8 bytes apart, read through rows of unsigned words: element `i`
    /// is words `2i` and `2i + 1` (row `2i / 4`, from column `2i % 4`), each taken as a float from
    /// its bits; a read picked at run time passes its index as unsigned, a constant one the constant;
    /// the module is valid and the view of words is gone.
    #[test]
    fn a_pair_is_read_from_its_own_two_words() {
        let mut module = program(VEC2_F32, 8, VEC4_U32, &[Read::Run(3), Read::Constant(5)]);
        assert_eq!(rows(&mut module), Ok(()));
        assert!(valid(&module), "{module:?}");
        assert_eq!(module.functions.len(), 1);
        let (_, reader) = module.functions.iter().next().expect("the reader");
        for i in 0..8 {
            assert_eq!(read(reader, i), [100 + 2 * i, 101 + 2 * i], "element {i}");
        }
        assert_eq!(arguments(&module), [(Some(3), true), (Some(5), false)]);
        let uniforms = module
            .global_variables
            .iter()
            .filter(|(_, v)| v.space == AddressSpace::Uniform)
            .count();
        assert_eq!(uniforms, 1);
    }

    /// A view of single floats read through rows of floats takes word `i` with no conversion of its
    /// bits.
    #[test]
    fn a_float_read_through_float_rows_is_not_converted() {
        let mut module = program(TypeInner::Scalar(Scalar::F32), 4, VEC4_F32, &[Read::Run(6)]);
        assert_eq!(rows(&mut module), Ok(()));
        assert!(valid(&module), "{module:?}");
        let (_, reader) = module.functions.iter().next().expect("the reader");
        for i in 0..16 {
            assert_eq!(read(reader, i), [100 + i], "element {i}");
        }
        let converted = reader
            .expressions
            .iter()
            .filter(|(_, e)| matches!(e, Expression::As { .. }))
            .count();
        assert_eq!(converted, 0);
    }

    /// An element that does not fill its stride or would straddle two rows, an element of a scalar
    /// that is not one word wide (16 or 64 bits) even where it fills its stride, a view with no rows
    /// of four 32-bit words beside it, a pointer to an element loaded twice or loaded by nothing, one
    /// component read through a pointer to the element, and a member of the view other than its
    /// array are refused by name.
    #[test]
    fn a_view_rows_cannot_read_is_refused() {
        let vec3 = TypeInner::Vector {
            size: VectorSize::Tri,
            scalar: Scalar::F32,
        };
        let vec2_u32 = TypeInner::Vector {
            size: VectorSize::Bi,
            scalar: Scalar::U32,
        };
        let half = Scalar {
            kind: ScalarKind::Float,
            width: 2,
        };
        let double = Scalar {
            kind: ScalarKind::Float,
            width: 8,
        };
        let vec4 = |scalar| TypeInner::Vector {
            size: VectorSize::Quad,
            scalar,
        };
        let cases = [
            (
                "a float 8 bytes apart",
                program(TypeInner::Scalar(Scalar::F32), 8, VEC4_U32, &[Read::Run(1)]),
            ),
            ("three floats", program(vec3, 12, VEC4_U32, &[Read::Run(1)])),
            (
                "a 16-bit float 4 bytes apart",
                program(TypeInner::Scalar(half), 4, VEC4_U32, &[Read::Run(1)]),
            ),
            (
                "a 64-bit float 4 bytes apart",
                program(TypeInner::Scalar(double), 4, VEC4_U32, &[Read::Run(1)]),
            ),
            (
                "member 1 of the view",
                program(VEC2_F32, 8, VEC4_U32, &[Read::Run(1), Read::Member(1)]),
            ),
            (
                "rows of two words",
                program(VEC2_F32, 8, vec2_u32, &[Read::Run(1)]),
            ),
            (
                "rows of four 16-bit words",
                program(VEC2_F32, 8, vec4(half), &[Read::Run(1)]),
            ),
            (
                "rows of four 64-bit words",
                program(VEC2_F32, 8, vec4(double), &[Read::Run(1)]),
            ),
            (
                "a pointer loaded twice",
                program(VEC2_F32, 8, VEC4_U32, &[Read::Twice(1)]),
            ),
            (
                "a pointer to an element loaded by nothing",
                program(VEC2_F32, 8, VEC4_U32, &[Read::Run(1), Read::Unloaded(2)]),
            ),
            (
                "one component of an element loaded through its pointer",
                program(VEC2_F32, 8, VEC4_U32, &[Read::Component(1)]),
            ),
        ];
        for (what, mut module) in cases {
            assert_eq!(rows(&mut module), Err(refused()), "{what}");
        }
    }
}
