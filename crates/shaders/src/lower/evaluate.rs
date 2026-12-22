//! A pixel program's inputs taken at another place in the pixel than where they were interpolated
//! (`eval_centroid`, `eval_sample_index`, `eval_snapped`), which WGSL lacks, and its position where
//! Direct3D gives it at another place than WGSL does (the pixel's centre in a program run per sample,
//! the centroid where declared so). An interpolated value is affine on the screen (over w where
//! perspective-correct), so the entry point, where every lane of a quad runs, takes its slopes with
//! derivatives (exact for an affine value at any precision of control), and the value anywhere in the pixel is its value plus the slopes times the
//! distance. Places are in pixels from the pixel's centre; samples are at Direct3D's standard
//! positions; the centroid is Direct3D's: the centre where every sample is covered, else the first
//! covered sample.

use super::{Emit, FunctionLowering, Lowering, Result, malformed, unsupported};
use crate::ir::{Op, builtin, code, interp};
use crate::variant::{FOUR_SAMPLES, SAMPLE_POSITION_STEPS};
use alloc::format;
use alloc::vec::Vec;
use naga::{
    AddressSpace, BinaryOperator, Block, DerivativeAxis, DerivativeControl, Expression, Function,
    FunctionArgument, GlobalVariable, Handle, Literal, MathFunction, Scalar, Span, Statement,
    TypeInner,
};

/// Where a pixel's centre is from its corner, along each axis.
pub(crate) const PIXEL_CENTRE: f32 = 0.5;

/// The names of the private values the entry point leaves for the evaluations (both routes): w's
/// slopes, where the centroid is, the table of sample positions, and per evaluated input its slopes,
/// its w and its place (followed by the input's number).
pub(crate) const W_SLOPE: &str = "w_slope";
pub(crate) const CENTROID: &str = "centroid";
pub(crate) const SAMPLE_POSITIONS: &str = "sample_positions";
pub(crate) const SLOPE_X: &str = "slope_x";
pub(crate) const SLOPE_Y: &str = "slope_y";
pub(crate) const W_AT: &str = "w_at";
pub(crate) const PLACE: &str = "evaluated_at";

/// What a malformed program names.
const EVALUATION_WITHOUT_INPUT: &str = "an evaluation without its input";
const POSITION_NOT_VECTOR: &str = "the position is not a vector";

/// What the entry point leaves for the evaluations in the program.
#[derive(Default)]
pub(super) struct Evaluated {
    /// Per input declaration read at another place: its companions.
    inputs: Vec<(u32, Companions)>,
    /// w's slopes (the position's w, one over the clip w), along x and y.
    w_slope: Option<Handle<GlobalVariable>>,
    /// Where the centroid is.
    centroid: Option<Handle<GlobalVariable>>,
    /// The sample positions of the targets' sample count.
    samples: Option<Handle<GlobalVariable>>,
}

#[derive(Clone, Copy)]
struct Companions {
    /// The slopes of the value (times w where perspective-correct) along x and y.
    x: Handle<GlobalVariable>,
    y: Handle<GlobalVariable>,
    /// w where the value was interpolated, and that place.
    w: Handle<GlobalVariable>,
    place: Handle<GlobalVariable>,
}

impl Lowering<'_> {
    /// Declares the companions of every input a pixel program evaluates elsewhere.
    pub(super) fn declare_evaluated(&mut self) -> Result<()> {
        let evaluating = |c: u16| {
            matches!(
                c,
                code::INTERPOLATE_AT_CENTROID
                    | code::INTERPOLATE_AT_SAMPLE
                    | code::INTERPOLATE_AT_OFFSET
            )
        };
        let mut dcls: Vec<u32> = Vec::new();
        for op in self.ir.ops.iter().filter(|op| evaluating(op.code)) {
            let dcl = *op
                .refs
                .first()
                .ok_or_else(|| malformed(EVALUATION_WITHOUT_INPUT.into()))?;
            if !dcls.contains(&dcl) {
                dcls.push(dcl);
            }
        }
        // Where the centroid is depends on the targets' sample count.
        if self.centroid_position() && self.variant.samples == 0 {
            return Err(unsupported(crate::refusal::SAMPLE_COUNT));
        }
        if dcls.is_empty() && !self.position_moved() {
            return Ok(());
        }
        if self.position_moved() && self.per_sample() && self.centroid_position() {
            return Err(unsupported(crate::refusal::CENTROID_POSITION_PER_SAMPLE));
        }
        if self.per_sample() {
            for &dcl in &dcls {
                self.interpolate_at_sample(dcl, evaluating);
            }
        }
        let vec2 = self.vec_ty(2, Scalar::F32)?;
        let f32_ty = self.scalar_ty(Scalar::F32);
        self.evaluated.w_slope =
            Some(self.global(W_SLOPE.into(), AddressSpace::Private, None, vec2, None));
        self.evaluated.centroid =
            Some(self.global(CENTROID.into(), AddressSpace::Private, None, vec2, None));
        for dcl in dcls {
            let i = *self
                .io_index
                .get(&dcl)
                .ok_or_else(|| malformed(format!("evaluated input {dcl}")))?;
            let ty = self.module.global_variables[self.io[i].1.var].ty;
            let mut companion = |what: &str, ty| {
                self.global(
                    format!("{what}{dcl}"),
                    AddressSpace::Private,
                    None,
                    ty,
                    None,
                )
            };
            let companions = Companions {
                x: companion(SLOPE_X, ty),
                y: companion(SLOPE_Y, ty),
                w: companion(W_AT, f32_ty),
                place: companion(PLACE, vec2),
            };
            self.evaluated.inputs.push((dcl, companions));
        }
        Ok(())
    }

    /// Interpolates input `dcl` at the sample being run where the program runs per sample, reads it
    /// only through evaluations at samples and shares its location with nothing, so that an
    /// evaluation at that sample is the interpolated value itself, as the hardware gives it.
    fn interpolate_at_sample(&mut self, dcl: u32, evaluating: impl Fn(u16) -> bool) {
        let used_otherwise = self.ir.ops.iter().any(|op| {
            op.refs.first() == Some(&dcl)
                && (op.code == code::INPUT_LOAD
                    || evaluating(op.code) && op.code != code::INTERPOLATE_AT_SAMPLE)
        });
        let Some(&i) = self.io_index.get(&dcl) else {
            return;
        };
        let location = self.io[i].1.location.map(|(l, _)| l);
        let shared = self
            .io
            .iter()
            .filter(|(_, io)| location.is_some() && io.location.map(|(l, _)| l) == location)
            .count()
            > 1;
        let io = &mut self.io[i].1;
        if !used_otherwise
            && !shared
            && location.is_some()
            && [interp::FLAT, interp::CENTROID]
                .iter()
                .all(|mode| io.interpolation & mode == 0)
        {
            io.interpolation |= interp::SAMPLE;
        }
    }

    /// The program's position input, which it has at most one of. Only a pixel program's is
    /// interpolated: another stage declares its inputs with no interpolation mode, so its position
    /// is never moved.
    fn position_input(&self) -> Option<&super::Io> {
        self.io
            .iter()
            .map(|(_, io)| io)
            .find(|io| io.builtin == Some(builtin::POSITION))
    }

    /// The position is declared at a place WGSL does not give it: the centre in a program run per
    /// sample, or the centroid, of several samples.
    fn position_moved(&self) -> bool {
        self.position_input().is_some_and(|io| {
            io.interpolation & interp::CENTROID != 0
                || (self.per_sample() && io.interpolation & interp::SAMPLE == 0)
        })
            // With one sample every place is the centre.
            && self.variant.samples > 1
    }

    fn centroid_position(&self) -> bool {
        self.position_input()
            .is_some_and(|io| io.interpolation & interp::CENTROID != 0)
    }

    fn per_sample(&self) -> bool {
        self.io.iter().any(|(_, io)| {
            io.builtin == Some(builtin::SAMPLE_ID) || io.interpolation & interp::SAMPLE != 0
        })
    }

    /// The table of sample positions of the targets' sample count, in pixels from the centre.
    fn sample_positions(&mut self) -> Result<Handle<GlobalVariable>> {
        if let Some(g) = self.evaluated.samples {
            return Ok(g);
        }
        let positions: &[(f32, f32)] = match self.variant.samples {
            1 => &[(0.0, 0.0)],
            n if usize::from(n) == FOUR_SAMPLES.len() => &FOUR_SAMPLES,
            _ => return Err(unsupported(crate::refusal::SAMPLE_COUNT)),
        };
        let vec2 = self.vec_ty(2, Scalar::F32)?;
        let array = self.ty(TypeInner::Array {
            base: vec2,
            size: naga::ArraySize::Constant(
                core::num::NonZeroU32::new(positions.len() as u32).unwrap(),
            ),
            stride: core::mem::size_of::<[f32; 2]>() as u32,
        });
        let mut components = Vec::new();
        for &(x, y) in positions {
            let mut at = |v: f32| {
                self.module.global_expressions.append(
                    Expression::Literal(Literal::F32(v / SAMPLE_POSITION_STEPS)),
                    Span::UNDEFINED,
                )
            };
            let xy = [at(x), at(y)].to_vec();
            components.push(self.module.global_expressions.append(
                Expression::Compose {
                    ty: vec2,
                    components: xy,
                },
                Span::UNDEFINED,
            ));
        }
        let init = self.module.global_expressions.append(
            Expression::Compose {
                ty: array,
                components,
            },
            Span::UNDEFINED,
        );
        let g = self.global(
            SAMPLE_POSITIONS.into(),
            AddressSpace::Private,
            None,
            array,
            Some(init),
        );
        self.evaluated.samples = Some(g);
        Ok(g)
    }

    /// In the entry point, after the inputs are stored: the slopes and places the evaluations read,
    /// and the position moved to its declared place.
    pub(super) fn evaluate_prologue(
        &mut self,
        f: &mut Function,
        body: &mut Block,
        e: &mut Emit,
    ) -> Result<()> {
        let Some(w_slope) = self.evaluated.w_slope else {
            return Ok(());
        };
        let vec2 = self.vec_ty(2, Scalar::F32)?;
        let vec4 = self.vec_ty(naga::VectorSize::Quad as u8, Scalar::F32)?;
        let u32_ty = self.scalar_ty(Scalar::U32);
        let position = argument(
            f,
            body,
            e,
            naga::BuiltIn::Position { invariant: false },
            vec4,
        );
        let xy = e.swizzle(f, body, position, 0, 2)?;
        let floor = math(f, body, e, MathFunction::Floor, &[xy]);
        let half = e.add(f, body, Expression::Literal(Literal::F32(PIXEL_CENTRE)));
        let half = e.add(
            f,
            body,
            Expression::Splat {
                size: naga::VectorSize::Bi,
                value: half,
            },
        );
        let centre = bin(f, body, e, BinaryOperator::Add, floor, half);
        // Where the position was taken, from the centre.
        let taken = bin(f, body, e, BinaryOperator::Subtract, xy, centre);
        let w_index = (naga::VectorSize::Quad as u32) - 1;
        let w = e.add(
            f,
            body,
            Expression::AccessIndex {
                base: position,
                index: w_index,
            },
        );
        let slopes = |f: &mut Function, body: &mut Block, e: &mut Emit, v| {
            [DerivativeAxis::X, DerivativeAxis::Y].map(|axis| {
                e.add(
                    f,
                    body,
                    Expression::Derivative {
                        axis,
                        ctrl: DerivativeControl::None,
                        expr: v,
                    },
                )
            })
        };
        let [wx, wy] = slopes(f, body, e, w);
        let w_slopes = e.add(
            f,
            body,
            Expression::Compose {
                ty: vec2,
                components: [wx, wy].to_vec(),
            },
        );
        store(f, body, e, w_slope, w_slopes);
        let zero = e.add(f, body, Expression::ZeroValue(vec2));

        // Direct3D's centroid: the centre where every sample is covered, else the first covered one.
        let samples = self.variant.samples;
        let centroid = if samples > 1 {
            let table = self.sample_positions()?;
            let mask = argument(f, body, e, naga::BuiltIn::SampleMask, u32_ty);
            let all = e.add(
                f,
                body,
                Expression::Literal(Literal::U32(u32::MAX >> (u32::BITS - u32::from(samples)))),
            );
            let full = bin(f, body, e, BinaryOperator::Equal, mask, all);
            let first = math(f, body, e, MathFunction::FirstTrailingBit, &[mask]);
            let first = sample_position(f, body, e, table, first);
            e.add(
                f,
                body,
                Expression::Select {
                    condition: full,
                    accept: zero,
                    reject: first,
                },
            )
        } else {
            zero
        };
        let centroid_global = self.evaluated.centroid.expect("declared with the slopes");
        store(f, body, e, centroid_global, centroid);
        for (dcl, c) in self.evaluated.inputs.clone() {
            let io = &self.io[self.io_index[&dcl]].1;
            let (var, modes) = (io.var, io.interpolation);
            if modes & interp::FLAT != 0 {
                continue;
            }
            let place = if modes & interp::SAMPLE != 0 {
                let table = self.sample_positions()?;
                let index = argument(f, body, e, naga::BuiltIn::SampleIndex, u32_ty);
                sample_position(f, body, e, table, index)
            } else if modes & interp::CENTROID != 0 {
                // The hardware's centroid is not Direct3D's rule everywhere, and the slopes between
                // lanes interpolated at different places are not the value's.
                if samples > 1 {
                    return Err(unsupported(crate::refusal::EVALUATED_CENTROID_INPUT));
                }
                zero
            } else {
                zero
            };
            store(f, body, e, c.place, place);
            let moved = bin(f, body, e, BinaryOperator::Subtract, place, taken);
            let along = dot(f, body, e, w_slopes, moved);
            let w_at = bin(f, body, e, BinaryOperator::Add, w, along);
            store(f, body, e, c.w, w_at);
            let p = e.add(f, body, Expression::GlobalVariable(var));
            let mut v = e.add(f, body, Expression::Load { pointer: p });
            if modes & interp::NO_PERSPECTIVE == 0 {
                v = bin(f, body, e, BinaryOperator::Multiply, v, w_at);
            }
            let [x, y] = slopes(f, body, e, v);
            store(f, body, e, c.x, x);
            store(f, body, e, c.y, y);
        }

        // The position at its declared place.
        if self.position_moved() {
            let io = self
                .io
                .iter()
                .find(|(_, io)| io.builtin == Some(builtin::POSITION))
                .map(|(_, io)| (io.var, io.interpolation, io.ty.basic()));
            let (var, modes, Some(member)) = io.expect("a moved position is declared") else {
                return Err(malformed(POSITION_NOT_VECTOR.into()));
            };
            let target = if modes & interp::CENTROID != 0 {
                centroid
            } else {
                zero
            };
            let moved = bin(f, body, e, BinaryOperator::Subtract, target, taken);
            let [px, py] = slopes(f, body, e, position);
            let (mx, my) = (
                e.add(
                    f,
                    body,
                    Expression::AccessIndex {
                        base: moved,
                        index: 0,
                    },
                ),
                e.add(
                    f,
                    body,
                    Expression::AccessIndex {
                        base: moved,
                        index: 1,
                    },
                ),
            );
            let along_x = bin(f, body, e, BinaryOperator::Multiply, px, mx);
            let along_y = bin(f, body, e, BinaryOperator::Multiply, py, my);
            let at = bin(f, body, e, BinaryOperator::Add, position, along_x);
            let at = bin(f, body, e, BinaryOperator::Add, at, along_y);
            let at = if usize::from(member.size) < naga::VectorSize::Quad as usize {
                e.swizzle(f, body, at, 0, member.size)?
            } else {
                at
            };
            store(f, body, e, var, at);
        }
        Ok(())
    }
}

impl FunctionLowering<'_, '_> {
    /// An input evaluated at the centroid, a sample, or an offset from the centre.
    pub(super) fn evaluate(&mut self, b: &mut Block, op: &Op) -> Result<Handle<Expression>> {
        let r = &op.refs;
        let (dcl, address) = (r[0], r.get(1).copied().unwrap_or(0));
        let (var, ty) = self.memory_var(code::INPUT_LOAD, dcl)?;
        let v = self.load(b, var, &ty, address, &op.ty)?;
        let modes = self.l.io[self.l.io_index[&dcl]].1.interpolation;
        if modes & interp::FLAT != 0 {
            return Ok(v);
        }
        let c = self
            .l
            .evaluated
            .inputs
            .iter()
            .find(|(d, _)| *d == dcl)
            .map(|(_, c)| *c)
            .ok_or_else(|| malformed(format!("evaluated input {dcl} undeclared")))?;
        let target = match op.code {
            code::INTERPOLATE_AT_CENTROID => {
                let g = self
                    .l
                    .evaluated
                    .centroid
                    .expect("declared with the companions");
                let p = self.add(b, Expression::GlobalVariable(g));
                self.add(b, Expression::Load { pointer: p })
            }
            code::INTERPOLATE_AT_SAMPLE => {
                let table = self.l.sample_positions()?;
                let index = self.get_as(b, r[2], Scalar::U32)?;
                let p = self.add(b, Expression::GlobalVariable(table));
                let p = self.add(b, Expression::Access { base: p, index });
                self.add(b, Expression::Load { pointer: p })
            }
            _ => self.get_as(b, r[2], Scalar::F32)?,
        };
        let p = self.add(b, Expression::GlobalVariable(c.place));
        let place = self.add(b, Expression::Load { pointer: p });
        let d = self.bin(b, BinaryOperator::Subtract, target, place);
        let dx = self.add(b, Expression::AccessIndex { base: d, index: 0 });
        let dy = self.add(b, Expression::AccessIndex { base: d, index: 1 });
        let sx = self.load(b, c.x, &ty, address, &op.ty)?;
        let sy = self.load(b, c.y, &ty, address, &op.ty)?;
        let along_x = self.bin(b, BinaryOperator::Multiply, sx, dx);
        let along_y = self.bin(b, BinaryOperator::Multiply, sy, dy);
        let along = self.bin(b, BinaryOperator::Add, along_x, along_y);
        if modes & interp::NO_PERSPECTIVE != 0 {
            return Ok(self.bin(b, BinaryOperator::Add, v, along));
        }
        let p = self.add(b, Expression::GlobalVariable(c.w));
        let w = self.add(b, Expression::Load { pointer: p });
        let g = self
            .l
            .evaluated
            .w_slope
            .expect("declared with the companions");
        let p = self.add(b, Expression::GlobalVariable(g));
        let slopes = self.add(b, Expression::Load { pointer: p });
        let w_along = self.math(b, MathFunction::Dot, &[slopes, d]);
        let w_there = self.bin(b, BinaryOperator::Add, w, w_along);
        let scaled = self.bin(b, BinaryOperator::Multiply, v, w);
        let there = self.bin(b, BinaryOperator::Add, scaled, along);
        let there = self.bin(b, BinaryOperator::Divide, there, w_there);
        // At the place the value was interpolated, the value itself, unrounded by the w division.
        let vec2 = self.l.vec_ty(2, Scalar::F32)?;
        let zero = self.add(b, Expression::ZeroValue(vec2));
        let same = self.bin(b, BinaryOperator::Equal, d, zero);
        let same = self.add(
            b,
            Expression::Relational {
                fun: naga::RelationalFunction::All,
                argument: same,
            },
        );
        Ok(self.add(
            b,
            Expression::Select {
                condition: same,
                accept: v,
                reject: there,
            },
        ))
    }
}

/// The entry point's argument for `builtin`, added where the program has none.
fn argument(
    f: &mut Function,
    body: &mut Block,
    e: &mut Emit,
    builtin: naga::BuiltIn,
    ty: Handle<naga::Type>,
) -> Handle<Expression> {
    let binding = Some(naga::Binding::BuiltIn(builtin));
    let index = match f.arguments.iter().position(|a| a.binding == binding) {
        Some(i) => i,
        None => {
            f.arguments.push(FunctionArgument {
                name: None,
                ty,
                binding,
            });
            f.arguments.len() - 1
        }
    };
    e.add(f, body, Expression::FunctionArgument(index as u32))
}

fn sample_position(
    f: &mut Function,
    body: &mut Block,
    e: &mut Emit,
    table: Handle<GlobalVariable>,
    index: Handle<Expression>,
) -> Handle<Expression> {
    let p = e.add(f, body, Expression::GlobalVariable(table));
    let p = e.add(f, body, Expression::Access { base: p, index });
    e.add(f, body, Expression::Load { pointer: p })
}

fn store(
    f: &mut Function,
    body: &mut Block,
    e: &mut Emit,
    g: Handle<GlobalVariable>,
    value: Handle<Expression>,
) {
    let pointer = e.add(f, body, Expression::GlobalVariable(g));
    e.stmt(f, body, Statement::Store { pointer, value });
}

fn bin(
    f: &mut Function,
    body: &mut Block,
    e: &mut Emit,
    op: BinaryOperator,
    left: Handle<Expression>,
    right: Handle<Expression>,
) -> Handle<Expression> {
    e.add(f, body, Expression::Binary { op, left, right })
}

fn math(
    f: &mut Function,
    body: &mut Block,
    e: &mut Emit,
    fun: MathFunction,
    args: &[Handle<Expression>],
) -> Handle<Expression> {
    e.add(
        f,
        body,
        Expression::Math {
            fun,
            arg: args[0],
            arg1: args.get(1).copied(),
            arg2: None,
            arg3: None,
        },
    )
}

fn dot(
    f: &mut Function,
    body: &mut Block,
    e: &mut Emit,
    a: Handle<Expression>,
    b: Handle<Expression>,
) -> Handle<Expression> {
    math(f, body, e, MathFunction::Dot, &[a, b])
}

#[cfg(test)]
mod tests {
    use super::{CENTROID, PLACE, SAMPLE_POSITIONS, SLOPE_X};
    use alloc::vec::Vec;
    use naga::{BinaryOperator, Block, Expression, Function, Handle, Literal, Module, Statement};
    use wcontainers_gpu::reflect::VariantKey;

    /// `tests/own/ps_evaluate.dxbc` (its inputs: a colour, a uv without perspective and a value
    /// interpolated per sample, each evaluated elsewhere; the position, read in a program run per
    /// sample) converted by the DXBC route into `samples` samples.
    fn evaluate(samples: u8) -> Module {
        converted(
            include_bytes!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/tests/own/ps_evaluate.dxbc"
            )),
            samples,
        )
    }

    /// `dxbc` converted by the DXBC route into `samples` samples.
    fn converted(dxbc: &[u8], samples: u8) -> Module {
        let key = VariantKey {
            samples,
            ..VariantKey::default()
        };
        crate::convert(crate::Source::Dxbc(dxbc), &key, None)
            .unwrap_or_else(|e| panic!("{e}"))
            .modules
            .swap_remove(0)
            .module
    }

    /// Every function of `m`, entry points last.
    fn functions(m: &Module) -> Vec<&Function> {
        m.functions
            .iter()
            .map(|(_, f)| f)
            .chain(m.entry_points.iter().map(|ep| &ep.function))
            .collect()
    }

    /// Every statement of `block`, nested ones too.
    fn statements(block: &Block) -> Vec<&Statement> {
        let mut found = Vec::new();
        let mut stack = alloc::vec![block];
        while let Some(b) = stack.pop() {
            for s in b.iter() {
                found.push(s);
                match *s {
                    Statement::Block(ref b) => stack.push(b),
                    Statement::If {
                        ref accept,
                        ref reject,
                        ..
                    } => stack.extend([accept, reject]),
                    Statement::Loop {
                        ref body,
                        ref continuing,
                        ..
                    } => stack.extend([body, continuing]),
                    Statement::Switch { ref cases, .. } => {
                        stack.extend(cases.iter().map(|c| &c.body));
                    }
                    _ => {}
                }
            }
        }
        found
    }

    /// The values stored into the globals whose names start with `prefix`, with their function.
    fn stored<'a>(m: &'a Module, prefix: &str) -> Vec<(&'a Function, Handle<Expression>)> {
        let mut found = Vec::new();
        for f in functions(m) {
            for s in statements(&f.body) {
                if let Statement::Store { pointer, value } = *s
                    && let Expression::GlobalVariable(g) = f.expressions[pointer]
                    && m.global_variables[g]
                        .name
                        .as_deref()
                        .is_some_and(|n| n.starts_with(prefix))
                {
                    found.push((f, value));
                }
            }
        }
        found
    }

    /// The entry point's arguments bound to the sample mask.
    fn sample_masks(m: &Module) -> usize {
        m.entry_points[0]
            .function
            .arguments
            .iter()
            .filter(|a| a.binding == Some(naga::Binding::BuiltIn(naga::BuiltIn::SampleMask)))
            .count()
    }

    /// Into four samples, Direct3D's centroid is the centre where all four samples are covered: the
    /// coverage is compared with 0b1111; into one sample the coverage is not read.
    #[test]
    fn the_centroid_is_the_centre_where_all_four_samples_are_covered() {
        let m = evaluate(4);
        assert_eq!(sample_masks(&m), 1);
        let full = functions(&m).iter().any(|f| {
            f.expressions.iter().any(|(_, e)| {
                matches!(*e, Expression::Binary { op: BinaryOperator::Equal, right, .. }
                    if f.expressions[right] == Expression::Literal(Literal::U32(0b1111)))
            })
        });
        assert!(full);
        assert_eq!(sample_masks(&evaluate(1)), 0);
    }

    /// The sample positions are Direct3D's standard four, in sixteenths of a pixel from the centre:
    /// (-2, -6), (6, -2), (-6, 2), (2, 6).
    #[test]
    fn the_sample_positions_are_direct3ds_standard_four() {
        let m = evaluate(4);
        let (_, table) = m
            .global_variables
            .iter()
            .find(|(_, g)| g.name.as_deref() == Some(SAMPLE_POSITIONS))
            .expect("the table");
        let e = &m.global_expressions;
        let Expression::Compose { ref components, .. } = e[table.init.expect("its values")] else {
            panic!("{:?}", table.init);
        };
        let positions: Vec<[f32; 2]> = components
            .iter()
            .map(|&c| {
                let Expression::Compose { ref components, .. } = e[c] else {
                    panic!("{:?}", e[c]);
                };
                [0, 1].map(|i| match e[components[i]] {
                    Expression::Literal(Literal::F32(v)) => v,
                    ref other => panic!("{other:?}"),
                })
            })
            .collect();
        assert_eq!(
            positions,
            [
                [-0.125, -0.375],
                [0.375, -0.125],
                [-0.375, 0.125],
                [0.125, 0.375]
            ]
        );
    }

    /// Each of the three inputs evaluated elsewhere has its place stored once: the one interpolated
    /// per sample at the sample's position (read from the table), the others at the centre (zero).
    /// Its slopes are taken of the value times w, but of the value alone for the one without
    /// perspective. No place nor the position is moved to the centroid: none is declared there.
    #[test]
    fn each_evaluated_input_is_placed_where_it_was_interpolated() {
        for samples in [1, 4] {
            let m = evaluate(samples);
            let places = stored(&m, PLACE);
            let kinds: Vec<&str> = places
                .iter()
                .map(|&(f, v)| match f.expressions[v] {
                    Expression::ZeroValue(_) => "centre",
                    Expression::Load { .. } => "sample",
                    _ => "other",
                })
                .collect();
            let count = |k: &str| kinds.iter().filter(|&&x| x == k).count();
            assert_eq!((count("centre"), count("sample")), (2, 1), "{kinds:?}");
            let slopes: Vec<&str> = stored(&m, SLOPE_X)
                .iter()
                .map(|&(f, v)| match f.expressions[v] {
                    Expression::Derivative { expr, .. } => match f.expressions[expr] {
                        Expression::Load { .. } => "value",
                        Expression::Binary {
                            op: BinaryOperator::Multiply,
                            ..
                        } => "times w",
                        _ => "other",
                    },
                    _ => "other",
                })
                .collect();
            let count = |k: &str| slopes.iter().filter(|&&x| x == k).count();
            assert_eq!((count("value"), count("times w")), (1, 2), "{slopes:?}");
            let centroid: Vec<_> = stored(&m, CENTROID).iter().map(|&(_, v)| v).collect();
            assert_eq!(centroid.len(), 1);
            // Into one sample the centroid is the centre, the same zero every centre place takes.
            if samples == 1 {
                continue;
            }
            let from_centroid = functions(&m)
                .iter()
                .flat_map(|f| f.expressions.iter())
                .filter(|&(_, e)| {
                    matches!(*e, Expression::Binary { op: BinaryOperator::Subtract, left, .. }
                        if left == centroid[0])
                })
                .count();
            assert_eq!(from_centroid, 0);
        }
    }

    /// An evaluation of a perspective-correct input divides by w where it moved, and gives the
    /// value itself where it did not (a select on the move being zero); one without perspective
    /// (the uv's) adds its slopes alone. The colour is evaluated three times and the value
    /// interpolated per sample once.
    #[test]
    fn only_perspective_correct_evaluations_divide_by_w() {
        let m = evaluate(4);
        let selects = functions(&m)
            .iter()
            .map(|f| {
                f.expressions
                    .iter()
                    .filter(|&(_, e)| {
                        matches!(*e, Expression::Select { condition, .. }
                            if matches!(f.expressions[condition], Expression::Relational {
                                fun: naga::RelationalFunction::All, .. }))
                    })
                    .count()
            })
            .sum::<usize>();
        assert_eq!(selects, 4);
    }

    /// The derivatives taken of the position argument itself, which only moving the position takes.
    fn position_slopes(m: &Module) -> usize {
        let f = &m.entry_points[0].function;
        f.expressions
            .iter()
            .filter(|&(_, e)| {
                matches!(*e, Expression::Derivative { expr, .. }
                    if matches!(f.expressions[expr], Expression::FunctionArgument(i)
                        if f.arguments[i as usize].binding
                            == Some(naga::Binding::BuiltIn(naga::BuiltIn::Position { invariant: false }))))
            })
            .count()
    }

    /// The position is moved to the centre (by its slopes along x and y) in a program run per sample
    /// into four samples, where WGSL gives the sample's place; into one sample every place is the
    /// centre, and in a program run once a pixel WGSL's place is Direct3D's: neither moves it, nor
    /// takes w's slopes.
    #[test]
    fn the_position_moves_only_in_a_program_run_per_sample_into_several() {
        assert_eq!(position_slopes(&evaluate(4)), 2);
        assert_eq!(position_slopes(&evaluate(1)), 0);
        let early = include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/own/ps_early.dxbc"
        ));
        for samples in [1, 4] {
            let m = converted(early, samples);
            assert_eq!(position_slopes(&m), 0, "{samples}");
            assert!(
                !m.global_variables
                    .iter()
                    .any(|(_, g)| g.name.as_deref() == Some(super::W_SLOPE)),
                "{samples}"
            );
        }
    }
}
