//! The rewrites made on a program another route brought into the common form: arrays of
//! textures, storage textures and samplers split into their elements, storage textures with nothing
//! bound read as zeros, gathers whose offset is known only at run time, and storage textures given the
//! bound view's format.

use crate::ConvertError;
use crate::dxil::arrays::{constant, copy_constant, image_of, operands, split_with};
use crate::dxil::images::{Declared, finish};
use crate::dxil::{Read, all_functions, outline};
use crate::variant::{each_block, each_function, global_of};
use alloc::vec::Vec;
use naga::{
    ArraySize, BinaryOperator, Expression, Function, FunctionArgument, FunctionResult,
    GlobalVariable, Handle, ImageClass, ImageDimension, ImageQuery, Literal, Module, Range,
    ResourceBinding, Scalar, ScalarKind, Span, Statement, TypeInner, VectorSize,
};
use wcontainers_gpu::{
    reflect::Reflection, reflect::SLOT_KINDS, reflect::SlotKind, reflect::VariantKey,
    shader::ShaderStage,
};

type Result<T> = core::result::Result<T, ConvertError>;

/// How many low bits of each component of a gather's offset Direct3D takes, signed; Vulkan leaves
/// offsets outside its smaller range undefined, so the same bits serve both.
pub(crate) const GATHER_OFFSET_BITS: u32 = 6;

/// Splits each binding array of textures, storage textures or samplers into its elements, element
/// `k` bound at the array's binding plus `k` (the consecutive slots its reflected `count` names).
/// Returns whether any array was split.
pub(crate) fn split_arrays(module: &mut Module) -> Result<bool> {
    split_with(
        module,
        |module, binding, base, size| {
            let kind = match module.types[base].inner {
                TypeInner::Image {
                    class: ImageClass::Storage { .. },
                    ..
                } => SlotKind::Storage,
                TypeInner::Image { .. } => SlotKind::Texture,
                TypeInner::Sampler { .. } => SlotKind::Sampler,
                _ => return Err(ConvertError::Unsupported(crate::refusal::RESOURCE_ARRAY)),
            };
            let ArraySize::Constant(n) = size else {
                return Err(ConvertError::Unsupported(
                    crate::refusal::UNBOUNDED_RESOURCE_ARRAY,
                ));
            };
            let end = binding
                .binding
                .checked_sub(SLOT_KINDS[kind as usize].first_binding)
                .and_then(|slot| slot.checked_add(n.get()))
                .filter(|&end| end <= SLOT_KINDS[kind as usize].slots)
                .ok_or(ConvertError::Unsupported(
                    crate::refusal::BINDINGS_BEYOND_LIMIT,
                ))?
                + SLOT_KINDS[kind as usize].first_binding;
            Ok((binding.binding..end)
                .map(|b| ResourceBinding {
                    group: binding.group,
                    binding: b,
                })
                .collect())
        },
        |_, f| Ok(f.clone()),
    )
}

/// Makes the program as it runs with nothing bound at the storage textures `reflection` lists no binding
/// for: each read of one gives zeros, its size too, and nothing is written.
pub(crate) fn unbound_textures(module: &mut Module, reflection: &Reflection) -> Result<()> {
    let listed = |at: ResourceBinding| {
        reflection
            .bindings
            .iter()
            .any(|r| r.set == at.group && (r.binding..r.binding + r.count).contains(&at.binding))
    };
    let unbound: Vec<Handle<GlobalVariable>> = module
        .global_variables
        .iter()
        .filter(|(_, g)| {
            let storage = matches!(
                module.types[g.ty].inner,
                TypeInner::Image {
                    class: ImageClass::Storage { .. },
                    ..
                }
            );
            storage && g.binding.is_some_and(|at| !listed(at))
        })
        .map(|(h, _)| h)
        .collect();
    if unbound.is_empty() {
        return Ok(());
    }
    let is_unbound =
        |f: &Function, image| global_of(f, image).is_some_and(|g| unbound.contains(&g));
    each_function(module, |f| {
        let mut body = core::mem::take(&mut f.body);
        each_block(&mut body, &mut |block| {
            for (s, span) in core::mem::take(block).span_into_iter() {
                match s {
                    Statement::ImageStore { image, .. } | Statement::ImageAtomic { image, .. }
                        if is_unbound(f, image) => {}
                    s => block.push(s, span),
                }
            }
        });
        f.body = body;
    });
    let mut found = Vec::new();
    for (i, f) in all_functions(module).iter().enumerate() {
        for (h, e) in f.expressions.iter() {
            if let Expression::ImageLoad { image, .. } | Expression::ImageQuery { image, .. } = *e
                && is_unbound(f, image)
            {
                found.push((i, h));
            }
        }
    }
    outline(module, &found, |_, _| {}, zeros_read)
}

/// The helper for one read of [`unbound_textures`]: zeros of the read's type.
fn zeros_read(module: &mut Module, f: &Function, r: &Read) -> Result<Function> {
    let mut typifier = naga::front::Typifier::new();
    let ctx = naga::proc::ResolveContext::with_locals(module, &f.local_variables, &f.arguments);
    typifier
        .grow(r.user, &f.expressions, &ctx)
        .map_err(|e| ConvertError::Malformed(alloc::format!("{e}")))?;
    let inner = typifier.get(r.user, &module.types).clone();
    let ty = module
        .types
        .insert(naga::Type { name: None, inner }, Span::UNDEFINED);
    let mut h = Function {
        arguments: r
            .passed
            .iter()
            .map(|&(_, ty)| FunctionArgument {
                name: None,
                ty,
                binding: None,
            })
            .collect(),
        ..Function::default()
    };
    zeros_returned(&mut h, ty);
    Ok(h)
}

/// Gives `f`, which has no body, the result `ty` and a body returning zeros of it.
pub(crate) fn zeros_returned(f: &mut Function, ty: Handle<naga::Type>) {
    f.result = Some(FunctionResult { ty, binding: None });
    let zeros = f
        .expressions
        .append(Expression::ZeroValue(ty), Span::UNDEFINED);
    f.body
        .push(Statement::Return { value: Some(zeros) }, Span::UNDEFINED);
}

/// The (texture slot, sampler slot) pairs the program samples with, in the order its code first uses
/// them, each image and sampler a global of its own.
pub(crate) fn sampled_pairs(module: &Module) -> Result<Vec<(u32, u32)>> {
    let slot = |f: &Function, e: Handle<Expression>, kind: SlotKind| match f.expressions[e] {
        Expression::GlobalVariable(g) => module.global_variables[g]
            .binding
            .map(|b| b.binding - SLOT_KINDS[kind as usize].first_binding),
        _ => None,
    };
    let functions = module.functions.iter().map(|(_, f)| f);
    let mut pairs = Vec::new();
    for f in functions.chain(module.entry_points.iter().map(|ep| &ep.function)) {
        for (_, e) in f.expressions.iter() {
            let Expression::ImageSample { image, sampler, .. } = *e else {
                continue;
            };
            let texture = slot(f, image, SlotKind::Texture);
            let sampler = slot(f, sampler, SlotKind::Sampler);
            let (Some(texture), Some(sampler)) = (texture, sampler) else {
                return Err(ConvertError::Unsupported(
                    crate::refusal::SAMPLED_THROUGH_ARGUMENT,
                ));
            };
            if !pairs.contains(&(texture, sampler)) {
                pairs.push((texture, sampler));
            }
        }
    }
    Ok(pairs)
}

/// Makes each gather whose offset is not a constant a call of a helper that moves the coordinate by
/// the offset in texels of level 0, which picks the same four texels, and gathers there.
pub(crate) fn gather_offsets(module: &mut Module) -> Result<()> {
    let functions = module.functions.iter().map(|(_, f)| f);
    let mut found = Vec::new();
    for (i, f) in functions
        .chain(module.entry_points.iter().map(|ep| &ep.function))
        .enumerate()
    {
        for (h, e) in f.expressions.iter() {
            if let Expression::ImageSample {
                gather: Some(_),
                offset: Some(o),
                ..
            } = *e
                && !constant(f, o)
            {
                found.push((i, h));
            }
        }
    }
    if found.is_empty() {
        return Ok(());
    }
    outline(module, &found, |_, _| {}, moved_gather)
}

/// The helper for one gather of [`gather_offsets`]: it takes the gather's run-time operands.
fn moved_gather(module: &mut Module, f: &Function, r: &Read) -> Result<Function> {
    let mut gather = f.expressions[r.user].clone();
    let Expression::ImageSample { image, .. } = gather else {
        unreachable!("a gather");
    };
    let Expression::GlobalVariable(var) = f.expressions[image] else {
        return Err(ConvertError::Unsupported(
            crate::refusal::SAMPLED_THROUGH_ARGUMENT,
        ));
    };
    let scalar = match module.types[module.global_variables[var].ty].inner {
        TypeInner::Image {
            dim: ImageDimension::D2,
            class: ImageClass::Sampled { kind, .. },
            ..
        } => Scalar {
            kind,
            width: Scalar::U32.width,
        },
        TypeInner::Image {
            dim: ImageDimension::D2,
            class: ImageClass::Depth { .. },
            ..
        } => Scalar::F32,
        _ => return Err(ConvertError::Unsupported(crate::refusal::DYNAMIC_OFFSET)),
    };
    let result = crate::variant::vector(module, VectorSize::Quad as u8, scalar);
    let mut h = Function {
        arguments: r
            .passed
            .iter()
            .map(|&(_, ty)| FunctionArgument {
                name: None,
                ty,
                binding: None,
            })
            .collect(),
        result: Some(FunctionResult {
            ty: result,
            binding: None,
        }),
        ..Default::default()
    };
    let args: Vec<_> = (0..r.passed.len() as u32)
        .map(|i| {
            h.expressions
                .append(Expression::FunctionArgument(i), Span::UNDEFINED)
        })
        .collect();
    for o in operands(&mut gather)? {
        *o = match r.passed.iter().position(|p| p.0 == *o) {
            Some(i) => args[i],
            None => copy_constant(f, &mut h, *o),
        };
    }
    let image_here = copy_constant(f, &mut h, image);
    *image_of(&mut gather).expect("a gather") = image_here;
    let Expression::ImageSample {
        coordinate,
        offset: Some(offset),
        ..
    } = gather
    else {
        unreachable!("a gather with an offset");
    };
    let mut add = |e: Expression| h.expressions.append(e, Span::UNDEFINED);
    let shift = add(Expression::Literal(Literal::U32(
        u32::BITS - GATHER_OFFSET_BITS,
    )));
    let level = add(Expression::Literal(Literal::U32(0)));
    let first = add(Expression::Splat {
        size: VectorSize::Bi,
        value: shift,
    });
    let signed = add(Expression::As {
        expr: offset,
        kind: ScalarKind::Sint,
        convert: None,
    });
    let up = add(Expression::Binary {
        op: BinaryOperator::ShiftLeft,
        left: signed,
        right: first,
    });
    let low = add(Expression::Binary {
        op: BinaryOperator::ShiftRight,
        left: up,
        right: first,
    });
    let texels = add(Expression::As {
        expr: low,
        kind: ScalarKind::Float,
        convert: Some(Scalar::F32.width),
    });
    let size = add(Expression::ImageQuery {
        image: image_here,
        query: ImageQuery::Size { level: Some(level) },
    });
    let size = add(Expression::As {
        expr: size,
        kind: ScalarKind::Float,
        convert: Some(Scalar::F32.width),
    });
    let moved = add(Expression::Binary {
        op: BinaryOperator::Divide,
        left: texels,
        right: size,
    });
    let moved = add(Expression::Binary {
        op: BinaryOperator::Add,
        left: coordinate,
        right: moved,
    });
    if let Expression::ImageSample {
        coordinate, offset, ..
    } = &mut gather
    {
        *coordinate = moved;
        *offset = None;
    }
    let value = add(gather);
    h.body.push(
        Statement::Emit(Range::new_from_bounds(first, value)),
        Span::UNDEFINED,
    );
    h.body
        .push(Statement::Return { value: Some(value) }, Span::UNDEFINED);
    Ok(h)
}

/// Gives each storage texture whose slot `storage_formats` or `texels_through_buffer` names the
/// bound view's format, or its route through a buffer, as the Direct3D routes do; one it does not
/// name keeps the module's format.
pub(crate) fn storage_textures(
    module: &mut Module,
    variant: &VariantKey,
    stage: ShaderStage,
    reflection: &mut Reflection,
) -> Result<()> {
    let named = |slot: u32| {
        variant.storage_formats.iter().any(|(s, _)| *s == slot)
            || crate::variant::in_set(variant.texels_through_buffer.into(), slot)
    };
    let globals: Vec<(Handle<GlobalVariable>, Declared)> = module
        .global_variables
        .iter()
        .filter_map(|(h, g)| {
            let binding = g.binding?;
            let storage = matches!(
                module.types[g.ty].inner,
                TypeInner::Image {
                    class: ImageClass::Storage { .. },
                    ..
                }
            );
            let slot = binding
                .binding
                .checked_sub(SLOT_KINDS[SlotKind::Storage as usize].first_binding)?;
            (storage && named(slot)).then(|| (h, Declared::storage_image(binding)))
        })
        .collect();
    finish(module, variant, &globals, &mut [], stage, reflection)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parsed(text: &str) -> Module {
        naga::front::wgsl::parse_str(text).unwrap_or_else(|e| panic!("{e}: {text}"))
    }

    /// An array of resources is split into its elements where it says how many it has: one that does not is refused by name,
    /// after one that does.
    #[test]
    fn an_array_of_resources_without_a_length_is_refused() {
        let [textures, samplers] =
            [SlotKind::Texture, SlotKind::Sampler].map(|k| SLOT_KINDS[k as usize].first_binding);
        let split = |length: &str| {
            let mut m = parsed(&alloc::format!(
                "enable wgpu_binding_array;
                 @group(0) @binding({textures}) var pictures: binding_array<texture_2d<f32>, 2>;
                 @group(0) @binding({samplers}) var filtering: binding_array<sampler{length}>;"
            ));
            split_arrays(&mut m)
        };
        assert_eq!(split(", 3"), Ok(true));
        let refused = crate::refusal::UNBOUNDED_RESOURCE_ARRAY;
        assert_eq!(split(""), Err(ConvertError::Unsupported(refused)));
    }

    /// Two textures and a sampler, a function sampling `given` and one gathering from `gathered`.
    /// A storage texture at a binding the reflection lists none for gives zeros where it is loaded and measured, and takes no store
    /// and no atomic operation, in the function a program calls as in its own. One listed is used as it was, alone or by the count
    /// of the one before it, and so is a sampled texture whether listed or not.
    #[test]
    fn a_storage_texture_no_binding_is_listed_for_reads_as_zeros() {
        use crate::evaluator::{Machine, Texture, Value, f, i, parts, u};
        use wcontainers_gpu::reflect::{ReflectedBinding, SourceStage, StageExtras};
        let first = SLOT_KINDS[SlotKind::Storage as usize].first_binding;
        let text = format!(
            "@group(0) @binding({}) var listed: texture_storage_2d<r32float, read_write>;
             @group(0) @binding({}) var counted: texture_storage_2d<r32float, read_write>;
             @group(0) @binding({}) var unlisted: texture_storage_2d<r32float, read_write>;
             @group(1) @binding({first}) var elsewhere: texture_storage_3d<r32uint, read_write>;
             @group(0) @binding({}) var summed: texture_storage_2d<r32uint, atomic>;
             @group(0) @binding({}) var sampled: texture_2d<f32>;
             fn loaded(at: vec2<i32>) -> vec4<f32> {{
                 textureStore(unlisted, at, vec4<f32>(3.0));
                 textureAtomicAdd(summed, at, 5u);
                 return textureLoad(unlisted, at) + textureLoad(listed, at) + textureLoad(sampled, at, 0);
             }}
             fn far(at: vec3<i32>) -> vec4<u32> {{
                 textureStore(elsewhere, at, vec4<u32>(3u));
                 return textureLoad(elsewhere, at) + vec4<u32>(1u);
             }}
             fn measured() -> vec4<u32> {{
                 textureStore(counted, vec2<i32>(8, 9), vec4<f32>(3.0));
                 let size = textureDimensions(elsewhere);
                 return vec4<u32>(textureDimensions(counted), textureDimensions(unlisted).x + size.x, size.y + size.z);
             }}
             @compute @workgroup_size(1) fn main() {{
                 _ = loaded(vec2<i32>()); _ = far(vec3<i32>()); _ = measured();
             }}",
            first + 2,
            first + 3,
            first + 4,
            first + 5,
            SLOT_KINDS[SlotKind::Texture as usize].first_binding
        );
        let mut m = parsed(&text);
        let reflection = Reflection {
            stage: SourceStage::Compute,
            inputs: Vec::new(),
            outputs: Vec::new(),
            bindings: alloc::vec![ReflectedBinding {
                kind: SlotKind::Storage,
                space: 0,
                register: 2,
                count: 2,
                set: 0,
                binding: first + 2,
                added: None,
                stride: 0,
            }],
            helpers: Vec::new(),
            helper_size: 0,
            sampled_pairs: Vec::new(),
            extras: StageExtras::None,
            slow_paths: Vec::new(),
        };
        unbound_textures(&mut m, &reflection).expect("rewritten");
        crate::validate(&m).expect("validates");
        let mut machine = Machine::new(&m);
        let [listed, counted, sampled] = ["listed", "counted", "sampled"].map(|n| machine.named(n));
        machine = machine.textured(move |t| match *t {
            Texture::Load { image, .. } if image == listed => parts(f, &[7.0, 0.0, 0.0, 1.0]),
            Texture::Load { image, .. } if image == sampled => parts(f, &[0.5, 0.25, 0.0, 1.0]),
            Texture::Size { image, .. } if image == counted => parts(u, &[20, 30]),
            _ => panic!("a read of another texture: {t:?}"),
        });
        let at = |place: &[i32]| parts(i, place);
        let seen = |image, coordinate, level| Texture::Load {
            image,
            coordinate,
            layer: None,
            sample: None,
            level,
        };
        let loaded = machine.run("loaded", alloc::vec![at(&[3, 4])]);
        assert_eq!(loaded, Some(parts(f, &[7.5, 0.25, 0.0, 2.0])));
        let used: Vec<Texture> = core::mem::take(&mut machine.textures);
        let level: Option<Value> = Some(i(0));
        assert_eq!(
            used,
            [
                seen(listed, at(&[3, 4]), None),
                seen(sampled, at(&[3, 4]), level)
            ]
        );
        let far = machine.run("far", alloc::vec![at(&[1, 2, 3])]);
        assert_eq!(far, Some(parts(u, &[1; 4])));
        assert_eq!(machine.textures, []);
        let measured = machine.run("measured", Vec::new());
        assert_eq!(measured, Some(parts(u, &[20, 30, 0, 0])));
        let stored = Texture::Store {
            image: counted,
            coordinate: at(&[8, 9]),
            layer: None,
            value: parts(f, &[3.0; 4]),
        };
        let size = Texture::Size {
            image: counted,
            level: None,
        };
        assert_eq!(machine.textures, [stored, size]);
    }

    fn sampling(given: &str, gathered: &str) -> Module {
        let [textures, samplers] =
            [SlotKind::Texture, SlotKind::Sampler].map(|k| SLOT_KINDS[k as usize].first_binding);
        parsed(&alloc::format!(
            "@group(0) @binding({textures}) var first: texture_2d<f32>;
             @group(0) @binding({}) var second: texture_2d<f32>;
             @group(0) @binding({}) var around: texture_cube<f32>;
             @group(0) @binding({}) var depths: texture_depth_2d;
             @group(0) @binding({samplers}) var filtering: sampler;
             fn sampled(t: texture_2d<f32>, s: sampler) -> vec4f {{
                 return textureSampleLevel({given}, vec2f(), 0.0);
             }}
             fn gathered(moved: vec2<i32>, t: texture_2d<f32>) -> vec4f {{
                 let at = vec3f();
                 return {gathered};
             }}
             @fragment fn main() -> @location(0) vec4f {{
                 return textureSampleLevel(second, filtering, vec2f(), 0.0);
             }}",
            textures + 1,
            textures + 2,
            textures + 3,
        ))
    }

    /// The pairs a program samples with are of its own textures and samplers: one passed to a function is refused by name.
    #[test]
    fn a_pair_through_a_functions_argument_is_refused() {
        let pairs = |given| sampled_pairs(&sampling(given, "vec4f(at, 0.0)"));
        assert_eq!(pairs("first, filtering"), Ok(alloc::vec![(0, 0), (1, 0)]));
        let refused = crate::refusal::SAMPLED_THROUGH_ARGUMENT;
        for given in ["t, filtering", "second, s", "t, s"] {
            assert_eq!(
                pairs(given),
                Err(ConvertError::Unsupported(refused)),
                "{given}"
            );
        }
    }

    /// A gather moved by an offset known at run time is made again as a gather elsewhere in a texture of two axes the program
    /// names: of a cube, or of a texture passed to a function, it is refused by name.
    #[test]
    fn a_gather_moved_at_run_time_is_of_a_named_flat_texture() {
        let moved = |gathered: &str| {
            let mut m = sampling("first, filtering", gathered);
            for (_, f) in m.functions.iter_mut() {
                let mut all = f.expressions.iter();
                let argument = all.find(|(_, e)| **e == Expression::FunctionArgument(0));
                let argument = argument.expect("an argument").0;
                drop(all);
                for (_, e) in f.expressions.iter_mut() {
                    if let Expression::ImageSample {
                        gather: Some(_),
                        offset,
                        ..
                    } = e
                    {
                        *offset = Some(argument);
                    }
                }
            }
            gather_offsets(&mut m).map(|()| crate::validate(&m).map(|_| ()))
        };
        for flat in [
            "textureGather(1, second, filtering, at.xy)",
            "textureGather(depths, filtering, at.xy)",
        ] {
            assert_eq!(moved(flat), Ok(Ok(())), "{flat}");
        }
        let cube = moved("textureGather(1, around, filtering, at)");
        let refused = ConvertError::Unsupported(crate::refusal::DYNAMIC_OFFSET);
        assert_eq!(cube, Err(refused));
        let passed = moved("textureGather(1, t, filtering, at.xy)");
        let refused = ConvertError::Unsupported(crate::refusal::SAMPLED_THROUGH_ARGUMENT);
        assert_eq!(passed, Err(refused));
    }
}
