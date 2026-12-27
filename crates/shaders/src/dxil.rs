//! DXIL through dxil-spirv (C++, through wcontainers-shader-converters) to SPIR-V, read by naga's SPIR-V reader, then
//! given the interface's binding rule and stripped of what WGSL cannot express.

mod aliases;
pub(crate) mod arrays;
mod buffer_arrays;
mod components;
mod depth;
mod evaluate;
mod geometry;
pub(crate) mod images;
mod lod;
mod nonfinite;
mod one_d;
mod registers;
mod selected;
#[cfg(test)]
mod several;
pub(crate) mod staged;
mod tessellation;
mod widths;

use crate::ConvertError;
use crate::container::{self, Element, signature};
use crate::converters::{self, Entry, Failure};
use crate::variant::each_block;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use naga::{
    AddressSpace, Binding, BuiltIn, Expression, Function, FunctionArgument, GlobalVariable, Handle,
    Literal, Module, Range, Scalar, ScalarKind, Span, Statement, StructMember, Type, TypeInner,
};
use wcontainers_gpu::{
    reflect::DrawBaseSource, reflect::HELPER_SET, reflect::HelperSlot, reflect::HelperValue,
    reflect::Interpolation, reflect::ReflectedBinding, reflect::Reflection, reflect::SLOT_KINDS,
    reflect::ScalarKind as ValueKind, reflect::SlotKind, reflect::SourceStage,
    reflect::StageExtras, reflect::StageValue, reflect::SystemValue, reflect::VariantKey,
    shader::ShaderStage,
};

/// The reason the carried patch of dxil-spirv's reader logs for a type of LLVM outside DXIL
/// (`converter-patches/dxil-spirv/bc/module.cpp.patch`).
const OUTSIDE_DXIL: &str = "LLVM type outside DXIL";

/// The refusal of a call that gave nothing: by name for a type outside DXIL, otherwise the
/// converter's own reason (a log line, its line end dropped).
fn rejected(failure: Failure) -> ConvertError {
    let (Failure::Refused(reason) | Failure::Ended(reason)) = failure;
    match reason.trim_end() {
        OUTSIDE_DXIL => ConvertError::Unsupported(crate::refusal::TYPE_OUTSIDE_DXIL),
        reason => ConvertError::Rejected(reason.into()),
    }
}

/// The resource classes of Direct3D 12 the SPIR-V's descriptor sets name (`cpp/boundary.h`).
pub(super) use crate::ir::class::COUNTER;
use crate::ir::class::{CONSTANTS, SAMPLER, STORAGE, VIEW};

/// One resource's (class, space, register).
type Resource = [u32; crate::ir::table_word::COUNT];

/// The words of one [`Resource`], and of one constant buffer's (space, register, size in bytes) on
/// both routes.
pub(crate) const TRIPLE: usize = core::mem::size_of::<Resource>() / core::mem::size_of::<u32>();

/// Each resource, at the index the SPIR-V's binding names.
type Resources = Vec<Resource>;

/// DXIL to SPIR-V words, the targets' sample count fixed where `samples` is not zero, with the
/// resources the SPIR-V's bindings index.
fn to_spirv(dxil: &[u8], samples: u8) -> Result<(Vec<u32>, Resources), ConvertError> {
    let [spirv, table] =
        converters::call(&converters::DXIL_TO_SPIRV, dxil, samples.into()).map_err(rejected)?;
    let resources = converters::words(&table).as_chunks::<TRIPLE>().0.to_vec();
    Ok((converters::words(&spirv), resources))
}

/// The words `entry` gives for `dxil`.
fn resource_list(dxil: &[u8], entry: &Entry<1>) -> Result<Vec<u32>, ConvertError> {
    let [words] = converters::call(entry, dxil, converters::NO_SAMPLES).map_err(rejected)?;
    Ok(converters::words(&words))
}

/// (space, register, size in bytes) of every constant buffer the DXIL declares.
fn constant_sizes(dxil: &[u8]) -> Result<Vec<u32>, ConvertError> {
    resource_list(dxil, &converters::DXIL_CONSTANT_SIZES)
}

/// The channel of each comparison gather the DXIL calls, `u32::MAX` for one not constant.
fn compared_gather_channels(dxil: &[u8]) -> Result<Vec<u32>, ConvertError> {
    resource_list(dxil, &converters::DXIL_COMPARED_GATHER_CHANNELS)
}

/// Every register the DXIL's resource list declares, used by the program or not, as resources.
fn declared_registers(dxil: &[u8]) -> Result<Resources, ConvertError> {
    Ok(resource_list(dxil, &converters::DXIL_DECLARED_REGISTERS)?
        .as_chunks::<TRIPLE>()
        .0
        .to_vec())
}

/// The views of the DXIL's resource list, as `cpp/dxil.cpp`'s `views` gives them
/// (`container::dxil_views`).
pub(crate) fn views(dxil: &[u8]) -> Result<Vec<u32>, ConvertError> {
    resource_list(dxil, &converters::DXIL_VIEWS)
}

/// The bytes of the constant buffer at `register` of `space`, of [`constant_sizes`]' `sizes`: an element of an array of them
/// (`buffer_arrays`) has its array's, the last to start at or before it.
fn declared_size(sizes: &[u32], space: u32, register: u32) -> Option<u32> {
    sizes
        .as_chunks::<TRIPLE>()
        .0
        .iter()
        .filter(|d| d[0] == space && d[1] <= register)
        .max_by_key(|d| d[1])
        .map(|d| d[2])
}

/// dxil-spirv declares every dynamically indexed constant buffer 64 KiB long, so WebGPU would require
/// 64 KiB bound. Such a buffer is declared with the size the bytecode gives it, which a program binds
/// at least. Runs before `bindings`, while a binding still indexes `resources`.
fn declared_sizes(
    dxil: &[u8],
    resources: &Resources,
    module: &mut Module,
) -> Result<(), ConvertError> {
    let mut sizes = None;
    let mut resized = false;
    for (_, var) in module.global_variables.iter_mut() {
        let (AddressSpace::Uniform, Some(binding)) = (var.space, var.binding) else {
            continue;
        };
        let TypeInner::Struct { ref members, .. } = module.types[var.ty].inner else {
            continue;
        };
        let [member] = &members[..] else {
            continue;
        };
        let TypeInner::Array {
            base,
            size: naga::ArraySize::Constant(length),
            stride,
        } = module.types[member.ty].inner
        else {
            continue;
        };
        // dxil-spirv declares a buffer it indexes statically with its declared size, so only the
        // 64 KiB arrays it declares for dynamically indexed ones are longer (`declared >= length`).
        let sizes = match &sizes {
            Some(s) => s,
            None => sizes.insert(constant_sizes(dxil)?),
        };
        let Some(&[CONSTANTS, space, register]) = resources.get(binding.binding as usize) else {
            continue;
        };
        let declared = declared_size(sizes, space, register).map(|bytes| bytes.div_ceil(stride));
        let Some(declared) = declared.and_then(core::num::NonZeroU32::new) else {
            continue;
        };
        if declared >= length {
            continue;
        }
        let member = member.clone();
        let name = module.types[var.ty].name.clone();
        let array = module.types.insert(
            Type {
                name: None,
                inner: TypeInner::Array {
                    base,
                    size: naga::ArraySize::Constant(declared),
                    stride,
                },
            },
            Span::UNDEFINED,
        );
        var.ty = module.types.insert(
            Type {
                name,
                inner: TypeInner::Struct {
                    members: alloc::vec![StructMember {
                        ty: array,
                        ..member
                    }],
                    span: declared.get() * stride,
                },
            },
            Span::UNDEFINED,
        );
        resized = true;
    }
    if resized {
        // Drops the 64 KiB types, which writers would still declare.
        naga::compact::compact(module, naga::compact::KeepUnused::No);
    }
    Ok(())
}

/// Why the DXIL route refuses a container: it holds no whole `DXIL` chunk.
const NO_DXIL_CHUNK: &str = "a container holding no DXIL program";

/// Converts DXIL into a naga module and its reflection.
pub(crate) fn lower(
    dxil: &[u8],
    variant: &VariantKey,
) -> Result<(Module, Reflection, ShaderStage), ConvertError> {
    // dxil-spirv would take a DXBC program through its own copy of dxbc-spirv.
    if !container::holds_dxil(dxil) {
        return Err(ConvertError::Rejected(NO_DXIL_CHUNK.into()));
    }
    let (words, mut resources) = to_spirv(dxil, variant.samples)?;
    let mut spirv = staged::load(&words)?;
    if let Some(name) = absent_extension(&spirv) {
        return Err(ConvertError::Unsupported(name));
    }
    widths::widen(&mut spirv)?;
    aliases::merge(&mut spirv)?;
    registers::encode(&mut spirv);
    let geometry = geometry::prepare(&mut spirv, dxil)?;
    let tessellation = tessellation::prepare(&mut spirv, dxil)?;
    let selected = selected::prepare(&mut spirv)?;
    let mut declared = images::prepare(&mut spirv);
    let position = evaluate::position_sampling(&spirv);
    let options = naga::front::spv::Options {
        adjust_coordinate_space: false,
        strict_capabilities: false,
        block_ctx_dump_prefix: None,
    };
    let mut module = widths::read(&spirv, &options)?;
    nonfinite::calls(&mut module)?;
    arrays::split(&mut module, &mut resources, &mut declared, variant)?;
    // The reader keeps a gather's run-time offset, which the common form takes only as a constant.
    crate::common::gather_offsets(&mut module)?;
    depth::widen(&mut module)?;
    depth::compared_gathers(&mut module, &compared_gather_channels(dxil)?)?;
    one_d::as_two_d(&mut module, &declared)?;
    // Before the atomics' stand-ins are made, as it moves the module's functions.
    components::rows(&mut module)?;
    let mut atomics = images::texel_atomics(&mut module)?;
    // WebGPU's storage buffers are read-only or read-write; one the program only writes is the latter.
    for (_, v) in module.global_variables.iter_mut() {
        if let AddressSpace::Storage { access } = &mut v.space
            && *access == naga::StorageAccess::STORE
        {
            *access |= naga::StorageAccess::LOAD;
        }
    }
    sample_mask_input(&mut module);
    sample_mask_output(&mut module);
    unconverted(&module, variant)?;
    if !module.overrides.is_empty() {
        // dxil-spirv's only specialisation constant here: the targets' sample count.
        return Err(ConvertError::Unsupported(crate::refusal::SAMPLE_COUNT));
    }
    if let Some(moved) = direct3d_conversions(&mut module)? {
        images::remap(&mut atomics, &moved);
    }
    declared_sizes(dxil, &resources, &mut module)?;
    let images = images::globals(&module, &declared);
    crate::lower::derivatives_anywhere(&mut module);
    let added = evaluate::inputs(&mut module, variant.samples, position)?;
    let ep = module
        .entry_points
        .first()
        .ok_or(ConvertError::Malformed("no entry point".into()))?;
    let (stage, source_stage, set) = match ep.stage {
        naga::ShaderStage::Vertex => (ShaderStage::Vertex, SourceStage::Vertex, 0),
        naga::ShaderStage::Fragment => (ShaderStage::Fragment, SourceStage::Pixel, 1),
        naga::ShaderStage::Compute => (ShaderStage::Compute, SourceStage::Compute, 0),
        _ => return Err(ConvertError::Unsupported(crate::refusal::STAGE)),
    };
    let extras = match stage {
        ShaderStage::Compute => StageExtras::Compute {
            workgroup_size: ep.workgroup_size,
        },
        ShaderStage::Fragment => pixel_extras(&module, !atomics.is_empty()),
        _ => StageExtras::None,
    };
    module.entry_points[0].name = crate::ENTRY_POINT.into();
    module.entry_points[0].early_depth_test = None;
    let placed = match stage {
        ShaderStage::Compute => Vec::new(),
        _ => registers::lay_out(&mut module)?,
    };
    if stage == ShaderStage::Vertex {
        output_interpolation(&mut module, &variant.output_interpolation);
    }
    let mut reflection = Reflection {
        stage: source_stage,
        inputs: Vec::new(),
        outputs: Vec::new(),
        bindings: Vec::new(),
        helpers: Vec::new(),
        helper_size: 0,
        sampled_pairs: Vec::new(),
        extras,
        slow_paths: Vec::new(),
    };
    if atomic_signedness_differs(&spirv) {
        reflection
            .slow_paths
            .push(wcontainers_gpu::slow::SlowPath::AtomicExchangeLoop);
    }
    let ep = &module.entry_points[0].function;
    let inputs = signature(dxil, &container::ISG1);
    let outputs = signature(dxil, &container::OSG1);
    let pixel = stage == ShaderStage::Fragment;
    for a in &ep.arguments {
        stage_values(&module, a.ty, a.binding.as_ref(), &mut reflection.inputs);
    }
    if let Some(r) = &ep.result {
        stage_values(&module, r.ty, r.binding.as_ref(), &mut reflection.outputs);
    }
    // What the evaluations elsewhere in the pixel read is not the program's.
    reflection
        .inputs
        .retain(|v| !v.system.is_some_and(|s| added.contains(&s)));
    container::place_system_values(&mut reflection.outputs, &outputs);
    for p in &placed {
        let (signature, into) = match p.output {
            false => (&inputs, &mut reflection.inputs),
            true => (&outputs, &mut reflection.outputs),
        };
        into.push(placed_value(&module, p, pixel && p.output, signature));
    }
    let slots = bindings(
        &mut module,
        &resources,
        &declared_registers(dxil)?,
        set,
        &mut reflection,
    )?;
    reflection.sampled_pairs = sampled_pairs(&module, &slots)?;
    lod::queries(&mut module, stage, variant, &slots, &mut reflection)?;
    draw_bases(&mut module, variant, &mut reflection)?;
    images::finish(
        &mut module,
        variant,
        &images,
        &mut atomics,
        stage,
        &mut reflection,
    )?;
    selected::finish(&mut module, &selected, variant, &mut reflection, &inputs)?;
    let stage = match &geometry {
        Some(declared) => {
            let (extras, [inputs, outputs]) =
                geometry::finish(&mut module, declared, variant, [&inputs, &outputs])?;
            reflection.stage = SourceStage::Geometry;
            reflection.extras = extras;
            reflection.inputs = inputs;
            reflection.outputs = outputs;
            match module.entry_points[0].stage {
                naga::ShaderStage::Vertex => ShaderStage::Vertex,
                _ => ShaderStage::Compute,
            }
        }
        None => match &tessellation {
            Some(declared) => {
                let (source, extras, inputs) =
                    tessellation::finish(&mut module, declared, [&inputs, &outputs])?;
                reflection.stage = source;
                reflection.extras = extras;
                reflection.inputs = inputs;
                stage
            }
            None => stage,
        },
    };
    helper_invocations(&mut module);
    Ok((module, reflection, stage))
}

/// What a pixel program asks of the pipeline beyond its code: early tests (reported, since WGSL cannot
/// force them), writes to storage (`texel_atomics` where it runs atomics on typed views), discards,
/// and running once per sample.
fn pixel_extras(module: &Module, texel_atomics: bool) -> StageExtras {
    let ep = &module.entry_points[0];
    let functions =
        || core::iter::once(&ep.function).chain(module.functions.iter().map(|(_, f)| f));
    let storage = |f: &Function, pointer: Handle<Expression>| {
        let mut e = pointer;
        loop {
            match f.expressions[e] {
                Expression::Access { base, .. } | Expression::AccessIndex { base, .. } => e = base,
                Expression::GlobalVariable(g) => {
                    return matches!(
                        module.global_variables[g].space,
                        AddressSpace::Storage { .. }
                    );
                }
                _ => return false,
            }
        }
    };
    let mut side_effects = texel_atomics;
    let mut discards = false;
    for f in functions() {
        let mut body = f.body.clone();
        each_block(&mut body, &mut |block| {
            for s in block.iter() {
                match s {
                    Statement::Kill => discards = true,
                    Statement::ImageStore { .. } | Statement::Atomic { .. } => side_effects = true,
                    Statement::Store { pointer, .. } if storage(f, *pointer) => side_effects = true,
                    _ => {}
                }
            }
        });
    }
    // naga's SPIR-V reader gives each entry-point input its own argument and binding.
    let per_sample = ep.function.arguments.iter().any(|a| {
        matches!(
            a.binding,
            Some(
                Binding::BuiltIn(BuiltIn::SampleIndex)
                    | Binding::Location {
                        sampling: Some(naga::Sampling::Sample),
                        ..
                    }
            )
        )
    });
    StageExtras::Pixel {
        // `Allow` is conservative depth, only a hint.
        early_tests: ep.early_depth_test == Some(naga::EarlyDepthTest::Force),
        side_effects,
        discards,
        per_sample,
    }
}

/// dxil-spirv declares the coverage input as SPIR-V's one-element array, which the reader keeps; the
/// common form takes a u32. The entry point's argument becomes the u32, stored into element 0 of the
/// reader's private copy.
fn sample_mask_input(module: &mut Module) {
    let u32_ty = module.types.insert(
        Type {
            name: None,
            inner: TypeInner::Scalar(Scalar::U32),
        },
        Span::UNDEFINED,
    );
    let Some(ep) = module.entry_points.first_mut() else {
        return;
    };
    let f = &mut ep.function;
    let Some(index) = f.arguments.iter().position(|a| {
        matches!(a.binding, Some(Binding::BuiltIn(BuiltIn::SampleMask)))
            && matches!(module.types[a.ty].inner, TypeInner::Array { .. })
    }) else {
        return;
    };
    f.arguments[index].ty = u32_ty;
    let argument = f
        .expressions
        .iter()
        .find(|(_, e)| matches!(e, Expression::FunctionArgument(i) if *i as usize == index))
        .map(|(h, _)| h);
    let Some(argument) = argument else {
        return;
    };
    let mut body = naga::Block::with_capacity(f.body.len());
    for (s, span) in core::mem::take(&mut f.body).span_into_iter() {
        match s {
            Statement::Store { pointer, value } if value == argument => {
                let element = f.expressions.append(
                    Expression::AccessIndex {
                        base: pointer,
                        index: 0,
                    },
                    span,
                );
                body.push(
                    Statement::Emit(Range::new_from_bounds(element, element)),
                    span,
                );
                body.push(
                    Statement::Store {
                        pointer: element,
                        value,
                    },
                    span,
                );
            }
            s => body.push(s, span),
        }
    }
    f.body = body;
}

/// Refuses by name what the reader's module has that the common form cannot take as it stands.
fn unconverted(module: &Module, variant: &VariantKey) -> Result<(), ConvertError> {
    let ep = module
        .entry_points
        .first()
        .ok_or(ConvertError::Malformed("no entry point".into()))?;
    // Every built-in the entry point reads or writes, with its type.
    let mut builtins = Vec::new();
    let mut add = |ty: Handle<Type>, binding: Option<&Binding>| {
        let mut one = |ty, binding: Option<&Binding>| {
            if let Some(Binding::BuiltIn(b)) = binding {
                builtins.push((*b, ty));
            }
        };
        match (binding, &module.types[ty].inner) {
            (None, TypeInner::Struct { members, .. }) => {
                for m in members {
                    one(m.ty, m.binding.as_ref());
                }
            }
            _ => one(ty, binding),
        }
    };
    for a in &ep.function.arguments {
        add(a.ty, a.binding.as_ref());
    }
    if let Some(r) = ep.function.result.as_ref() {
        add(r.ty, r.binding.as_ref());
    }
    if ep.stage != naga::ShaderStage::Fragment
        && builtins.iter().any(|(b, _)| *b == BuiltIn::PrimitiveIndex)
    {
        return Err(ConvertError::Unsupported(crate::refusal::PRIMITIVE_ID));
    }
    // Cull distances are drawn through the stage helper from a vertex or domain program only (both
    // vertex programs here), and a pixel program reads clip and cull distances from the linked values
    // alone.
    let culls = ep.stage == naga::ShaderStage::Fragment
        && variant
            .flags
            .contains(wcontainers_gpu::reflect::VariantFlags::CULL_DISTANCE_LINKED);
    if ep.stage != naga::ShaderStage::Vertex
        && !culls
        && builtins.iter().any(|(b, _)| *b == BuiltIn::CullDistance)
    {
        return Err(ConvertError::Unsupported(crate::refusal::CULL_DISTANCE));
    }
    let linked = variant
        .flags
        .contains(wcontainers_gpu::reflect::VariantFlags::CLIP_DISTANCE)
        && variant.linked.clip_distances > 0;
    if ep.stage == naga::ShaderStage::Fragment
        && !linked
        && builtins.iter().any(|(b, _)| *b == BuiltIn::ClipDistances)
    {
        return Err(ConvertError::Unsupported(crate::refusal::CLIP_DISTANCE));
    }
    // WebGPU's subgroups serve pixel and compute programs only, and have no subgroup barrier.
    if module.uses_subgroups() && ep.stage == naga::ShaderStage::Vertex {
        return Err(ConvertError::Unsupported(
            crate::refusal::SUBGROUPS_IN_VERTEX,
        ));
    }
    let functions = core::iter::once(&ep.function).chain(module.functions.iter().map(|(_, f)| f));
    for f in functions {
        let mut body = f.body.clone();
        let mut barrier = false;
        each_block(&mut body, &mut |b| {
            barrier |= b.iter().any(|s| {
                matches!(s, Statement::ControlBarrier(b) | Statement::MemoryBarrier(b)
                    if b.contains(naga::Barrier::SUB_GROUP))
            });
        });
        if barrier {
            return Err(ConvertError::Unsupported(crate::refusal::SUBGROUP_BARRIER));
        }
    }
    if builtins.iter().any(|(b, ty)| {
        *b == BuiltIn::SampleMask && matches!(module.types[*ty].inner, TypeInner::Array { .. })
    }) {
        return Err(ConvertError::Reader(
            "the sample mask stays an array".into(),
        ));
    }
    Ok(())
}

/// dxil-spirv declares the coverage output as SPIR-V's one-element array too: the entry point's result
/// structure takes a u32 in its place, the array's element 0, composed again before each return.
fn sample_mask_output(module: &mut Module) {
    let Some(result) = module
        .entry_points
        .first()
        .and_then(|e| e.function.result.as_ref())
    else {
        return;
    };
    let old = result.ty;
    let TypeInner::Struct { members, span } = module.types[old].inner.clone() else {
        return;
    };
    let Some(mask) = members.iter().position(|m| {
        matches!(m.binding, Some(Binding::BuiltIn(BuiltIn::SampleMask)))
            && matches!(module.types[m.ty].inner, TypeInner::Array { .. })
    }) else {
        return;
    };
    let u32_ty = module.types.insert(
        Type {
            name: None,
            inner: TypeInner::Scalar(Scalar::U32),
        },
        Span::UNDEFINED,
    );
    // The reader starts the private array at its element's value (all samples covered): the
    // array of that value.
    let array = members[mask].ty;
    for (_, v) in module.global_variables.iter_mut() {
        if let Some(init) = v.init
            && v.ty == array
            && matches!(module.global_expressions[init], Expression::Literal(_))
        {
            v.init = Some(module.global_expressions.append(
                Expression::Compose {
                    ty: array,
                    components: alloc::vec![init],
                },
                Span::UNDEFINED,
            ));
        }
    }
    let mut members = members;
    members[mask].ty = u32_ty;
    let new = module.types.insert(
        Type {
            name: module.types[old].name.clone(),
            inner: TypeInner::Struct { members, span },
        },
        Span::UNDEFINED,
    );
    let count = match &module.types[new].inner {
        TypeInner::Struct { members, .. } => members.len() as u32,
        _ => return,
    };
    let f = &mut module.entry_points[0].function;
    f.result.as_mut().unwrap().ty = new;
    let mut body = core::mem::take(&mut f.body);
    each_block(&mut body, &mut |block| {
        let mut out = naga::Block::with_capacity(block.len());
        for (s, span) in core::mem::take(block).span_into_iter() {
            let Statement::Return { value: Some(value) } = s else {
                out.push(s, span);
                continue;
            };
            let first = f.expressions.len();
            let components = (0..count)
                .map(|index| {
                    let member = f
                        .expressions
                        .append(Expression::AccessIndex { base: value, index }, span);
                    if index as usize != mask {
                        return member;
                    }
                    f.expressions.append(
                        Expression::AccessIndex {
                            base: member,
                            index: 0,
                        },
                        span,
                    )
                })
                .collect();
            let composed = f.expressions.append(
                Expression::Compose {
                    ty: new,
                    components,
                },
                span,
            );
            let start = f.expressions.iter().nth(first).map(|(h, _)| h).unwrap();
            out.push(
                Statement::Emit(Range::new_from_bounds(start, composed)),
                span,
            );
            out.push(
                Statement::Return {
                    value: Some(composed),
                },
                span,
            );
        }
        *block = out;
    });
    f.body = body;
}

/// Sets the flag naga's SPIR-V reader reads for `OpIsHelperInvocationEXT` (`IsHelperLane()` and the
/// guards dxil-spirv puts around wave operations in pixel shaders). WGSL has no helper query, so a
/// pixel program takes it from its coverage, which is zero in helper invocations, and sets it at each
/// demotion (`Kill`, which WGSL's `discard` makes a helper). Elsewhere the flag stays false. Both
/// routes use the flag: DXIL's helper queries, and the compare-exchange loops of either route.
pub(crate) fn helper_invocations(module: &mut Module) {
    let Some((flag, _)) = module
        .global_variables
        .iter()
        .find(|(_, v)| v.name.as_deref() == Some(naga::front::spv::HELPER_INVOCATION))
    else {
        return;
    };
    let demotions = |f: &mut Function| {
        let pointer = f
            .expressions
            .append(Expression::GlobalVariable(flag), Span::UNDEFINED);
        let yes = f
            .expressions
            .append(Expression::Literal(Literal::Bool(true)), Span::UNDEFINED);
        each_block(&mut f.body, &mut |block| {
            let mut out = naga::Block::with_capacity(block.len());
            for (s, span) in core::mem::take(block).span_into_iter() {
                if matches!(s, Statement::Kill) {
                    out.push(
                        Statement::Store {
                            pointer,
                            value: yes,
                        },
                        span,
                    );
                }
                out.push(s, span);
            }
            *block = out;
        });
    };
    for (_, f) in module.functions.iter_mut() {
        demotions(f);
    }
    for ep in &mut module.entry_points {
        demotions(&mut ep.function);
    }
    let ep = &mut module.entry_points[0];
    if ep.stage != naga::ShaderStage::Fragment {
        return;
    }
    let u32_ty = module.types.insert(
        Type {
            name: None,
            inner: TypeInner::Scalar(Scalar::U32),
        },
        Span::UNDEFINED,
    );
    let f = &mut ep.function;
    // The coverage argument: both routes give each entry-point input its own argument.
    let found = f
        .arguments
        .iter()
        .position(|a| matches!(a.binding, Some(Binding::BuiltIn(BuiltIn::SampleMask))));
    let index = found.unwrap_or_else(|| {
        f.arguments.push(FunctionArgument {
            name: Some("coverage".into()),
            ty: u32_ty,
            binding: Some(Binding::BuiltIn(BuiltIn::SampleMask)),
        });
        f.arguments.len() - 1
    });
    let e = &mut f.expressions;
    let zero = e.append(Expression::Literal(Literal::U32(0)), Span::UNDEFINED);
    let coverage = e.append(Expression::FunctionArgument(index as u32), Span::UNDEFINED);
    let helper = e.append(
        Expression::Binary {
            op: naga::BinaryOperator::Equal,
            left: coverage,
            right: zero,
        },
        Span::UNDEFINED,
    );
    let pointer = e.append(Expression::GlobalVariable(flag), Span::UNDEFINED);
    let mut start = naga::Block::new();
    start.push(
        Statement::Emit(Range::new_from_bounds(helper, helper)),
        Span::UNDEFINED,
    );
    start.push(
        Statement::Store {
            pointer,
            value: helper,
        },
        Span::UNDEFINED,
    );
    for (s, span) in core::mem::take(&mut f.body).span_into_iter() {
        start.push(s, span);
    }
    f.body = start;
}

/// A conversion from f32: to an integer of a kind, of a vector size, or of a pair to the halves of a word.
#[derive(Clone, Copy, PartialEq)]
enum FromFloat {
    Int(ScalarKind, Option<naga::VectorSize>),
    Halves,
}

/// A conversion's expression, its kind and its operand.
type Conversion = (Handle<Expression>, FromFloat, Handle<Expression>);

/// Each f32 to i32 or u32 conversion in `f`, and each to halves.
fn from_floats(module: &Module, f: &Function) -> Result<Vec<Conversion>, ConvertError> {
    let mut typifier = naga::front::Typifier::new();
    let ctx = naga::proc::ResolveContext::with_locals(module, &f.local_variables, &f.arguments);
    let mut found = Vec::new();
    for (h, e) in f.expressions.iter() {
        if let Expression::Math {
            fun: naga::MathFunction::Pack2x16float,
            arg,
            ..
        } = *e
        {
            found.push((h, FromFloat::Halves, arg));
            continue;
        }
        // The integer is 32-bit: `widths` gave 16-bit integers 32 bits and refused 64-bit ones.
        let Expression::As {
            expr,
            kind: kind @ (ScalarKind::Sint | ScalarKind::Uint),
            convert: Some(_),
        } = *e
        else {
            continue;
        };
        typifier
            .grow(expr, &f.expressions, &ctx)
            .map_err(|e| ConvertError::Malformed(format!("{e}")))?;
        let (size, scalar) = match *typifier.get(expr, &module.types) {
            TypeInner::Scalar(s) => (None, s),
            TypeInner::Vector { size, scalar } => (Some(size), scalar),
            _ => continue,
        };
        if scalar.kind != ScalarKind::Float {
            continue;
        }
        if scalar.width != FLOAT_BYTES {
            return Err(ConvertError::Unsupported(
                crate::refusal::FLOAT_TO_INT_WIDTH,
            ));
        }
        found.push((h, FromFloat::Int(kind, size), expr));
    }
    Ok(found)
}

/// The bytes of the 32-bit floats and integers Direct3D's conversions take.
const FLOAT_BYTES: u8 = core::mem::size_of::<f32>() as u8;

/// A function giving Direct3D's f32 to integer conversion: 0 for NaN, the integer's limits at and
/// past them.
fn float_to_int_function(
    module: &mut Module,
    kind: ScalarKind,
    size: Option<naga::VectorSize>,
) -> Function {
    let mut ty = |kind| {
        let scalar = Scalar {
            kind,
            width: FLOAT_BYTES,
        };
        let inner = match size {
            None => TypeInner::Scalar(scalar),
            Some(size) => TypeInner::Vector { size, scalar },
        };
        module
            .types
            .insert(Type { name: None, inner }, Span::UNDEFINED)
    };
    let float = ty(ScalarKind::Float);
    let int = ty(kind);
    let mut f = Function {
        name: Some(String::from(if kind == ScalarKind::Sint {
            "d3d_ftoi"
        } else {
            "d3d_ftou"
        })),
        arguments: alloc::vec![FunctionArgument {
            name: Some("x".into()),
            ty: float,
            binding: None,
        }],
        result: Some(naga::FunctionResult {
            ty: int,
            binding: None,
        }),
        ..Default::default()
    };
    let e = &mut f.expressions;
    let x = e.append(Expression::FunctionArgument(0), Span::UNDEFINED);
    let (above, below, max, min, zero) = if kind == ScalarKind::Sint {
        let (max, min) = (Literal::I32(i32::MAX), Literal::I32(i32::MIN));
        // i32::MIN as f32 is exact, and the first float above the range is its negation.
        (
            -(i32::MIN as f32),
            i32::MIN as f32,
            max,
            min,
            Literal::I32(0),
        )
    } else {
        let (max, zero) = (Literal::U32(u32::MAX), Literal::U32(0));
        // u32::MAX rounds up to 2^32, the first float above the range.
        (u32::MAX as f32, 0.0, max, zero, zero)
    };
    let literals = [
        Literal::F32(above),
        Literal::F32(below),
        max,
        min,
        zero,
        Literal::U32(!(-0.0f32).to_bits()),
        Literal::U32(f32::INFINITY.to_bits()),
    ]
    .map(|l| e.append(Expression::Literal(l), Span::UNDEFINED));
    let start = e.len();
    let [above, below, max, min, zero, magnitude, infinity] = literals.map(|value| match size {
        None => value,
        Some(size) => e.append(Expression::Splat { size, value }, Span::UNDEFINED),
    });
    let mut add = |expr| e.append(expr, Span::UNDEFINED);
    let converted = add(Expression::As {
        expr: x,
        kind,
        convert: Some(FLOAT_BYTES),
    });
    let bits = add(Expression::As {
        expr: x,
        kind: ScalarKind::Uint,
        convert: None,
    });
    let bits = add(Expression::Binary {
        op: naga::BinaryOperator::And,
        left: bits,
        right: magnitude,
    });
    let nan = add(Expression::Binary {
        op: naga::BinaryOperator::Greater,
        left: bits,
        right: infinity,
    });
    let high = add(Expression::Binary {
        op: naga::BinaryOperator::GreaterEqual,
        left: x,
        right: above,
    });
    let low = add(Expression::Binary {
        op: naga::BinaryOperator::LessEqual,
        left: x,
        right: below,
    });
    let value = add(Expression::Select {
        condition: high,
        accept: max,
        reject: converted,
    });
    let value = add(Expression::Select {
        condition: low,
        accept: min,
        reject: value,
    });
    let value = add(Expression::Select {
        condition: nan,
        accept: zero,
        reject: value,
    });
    let range = Range::from_index_range(start as u32..f.expressions.len() as u32, &f.expressions);
    f.body.push(Statement::Emit(range), Span::UNDEFINED);
    f.body
        .push(Statement::Return { value: Some(value) }, Span::UNDEFINED);
    f
}

/// A function giving Direct3D's conversion of two floats to the halves of a word: it rounds toward zero, so only an
/// infinity becomes one and every finite value is kept to the half's range first, as the DXBC route keeps it.
fn halves_function(module: &mut Module) -> Function {
    let size = naga::VectorSize::Bi;
    let mut types = [
        TypeInner::Vector {
            size,
            scalar: Scalar::F32,
        },
        TypeInner::Scalar(Scalar::U32),
    ]
    .map(|inner| {
        let ty = Type { name: None, inner };
        module.types.insert(ty, Span::UNDEFINED)
    })
    .into_iter();
    let (pair, word) = (types.next().expect("a pair"), types.next().expect("a word"));
    let mut f = Function {
        name: Some("d3d_halves".into()),
        arguments: alloc::vec![FunctionArgument {
            name: Some("x".into()),
            ty: pair,
            binding: None,
        }],
        result: Some(naga::FunctionResult {
            ty: word,
            binding: None,
        }),
        ..Default::default()
    };
    let e = &mut f.expressions;
    let x = e.append(Expression::FunctionArgument(0), Span::UNDEFINED);
    let literals = [
        Literal::U32(!crate::build::F32_SIGN_MASK),
        Literal::U32(crate::build::F32_EXPONENT_MASK),
        Literal::F32(-crate::build::HALF_MAX),
        Literal::F32(crate::build::HALF_MAX),
    ]
    .map(|l| e.append(Expression::Literal(l), Span::UNDEFINED));
    let start = e.len();
    let mut add = |expr| e.append(expr, Span::UNDEFINED);
    let [magnitude, infinity, low, high] =
        literals.map(|value| add(Expression::Splat { size, value }));
    let bits = add(Expression::As {
        expr: x,
        kind: ScalarKind::Uint,
        convert: None,
    });
    let bits = add(Expression::Binary {
        op: naga::BinaryOperator::And,
        left: bits,
        right: magnitude,
    });
    let finite = add(Expression::Binary {
        op: naga::BinaryOperator::Less,
        left: bits,
        right: infinity,
    });
    let math = |fun, arg, arg1, arg2| Expression::Math {
        fun,
        arg,
        arg1,
        arg2,
        arg3: None,
    };
    let kept = add(math(naga::MathFunction::Clamp, x, Some(low), Some(high)));
    let kept = add(Expression::Select {
        condition: finite,
        accept: kept,
        reject: x,
    });
    let value = add(math(naga::MathFunction::Pack2x16float, kept, None, None));
    let range = Range::from_index_range(start as u32..f.expressions.len() as u32, &f.expressions);
    f.body.push(Statement::Emit(range), Span::UNDEFINED);
    f.body
        .push(Statement::Return { value: Some(value) }, Span::UNDEFINED);
    f
}

/// naga's float to integer conversion is not Direct3D's, which gives 0 for NaN and the integer's
/// limits at and past them (WGSL and naga's HLSL stop at the largest float below the limit, and
/// differ on NaN). dxbc-spirv builds Direct3D's for DXBC; here every f32 to i32 or u32 conversion of
/// the DXIL module becomes a call of a function that gives it, and every conversion to halves of one that gives
/// Direct3D's ([`halves_function`]). Gives where the module's functions
/// went, if they moved.
fn direct3d_conversions(
    module: &mut Module,
) -> Result<Option<Vec<Handle<Function>>>, ConvertError> {
    // (function index, or entry point index + functions, and its conversions)
    let mut found = Vec::new();
    for (i, (_, f)) in module.functions.iter().enumerate() {
        found.push((i, from_floats(module, f)?));
    }
    let n = module.functions.len();
    for (i, ep) in module.entry_points.iter().enumerate() {
        found.push((n + i, from_floats(module, &ep.function)?));
    }
    found.retain(|(_, c)| !c.is_empty());
    if found.is_empty() {
        return Ok(None);
    }
    let (helpers, moved) = functions_first(module, |module| {
        let mut helpers: Vec<(FromFloat, Handle<Function>)> = Vec::new();
        for (_, conversions) in &found {
            for &(_, key, _) in conversions {
                if !helpers.iter().any(|(k, _)| *k == key) {
                    let f = match key {
                        FromFloat::Int(kind, size) => float_to_int_function(module, kind, size),
                        FromFloat::Halves => halves_function(module),
                    };
                    helpers.push((key, module.functions.append(f, Span::UNDEFINED)));
                }
            }
        }
        helpers
    });
    for (i, conversions) in found {
        let f = match moved.get(i) {
            Some(&h) => &mut module.functions[h],
            None => &mut module.entry_points[i - n].function,
        };
        let calls: Vec<Placed> = conversions
            .iter()
            .map(|&(h, key, arg)| {
                let helper = helpers.iter().find(|(k, _)| *k == key).map(|(_, h)| *h);
                Placed {
                    result: h,
                    function: helper.expect("made above"),
                    arguments: alloc::vec![arg],
                    pre: None,
                }
            })
            .collect();
        place_calls(f, &calls);
    }
    Ok(Some(moved))
}

/// Copies of the module's functions, then of its entry points' functions, in the order an index
/// into "functions, then entry points" names them.
fn all_functions(module: &Module) -> Vec<Function> {
    module
        .functions
        .iter()
        .map(|(_, f)| f.clone())
        .chain(module.entry_points.iter().map(|ep| ep.function.clone()))
        .collect()
}

/// One expression to be computed by a helper: the function holding it (an index into functions,
/// then entry points), the expression, and the run-time operands passed to the helper with their
/// types.
pub(crate) struct Read {
    pub(crate) function: usize,
    pub(crate) user: Handle<Expression>,
    pub(crate) passed: Vec<(Handle<Expression>, Handle<Type>)>,
}

/// Makes each expression of `found` (function index, expression) a call of the helper `build` makes
/// for it, which takes the expression's operands that are neither constants nor globals. Each
/// function's operands are typed after `stand_in` edits a copy of it with its expressions of `found`.
pub(crate) fn outline(
    module: &mut Module,
    found: &[(usize, Handle<Expression>)],
    stand_in: impl Fn(&mut Function, &[Handle<Expression>]),
    build: impl Fn(&mut Module, &Function, &Read) -> Result<Function, ConvertError>,
) -> Result<(), ConvertError> {
    let n = module.functions.len();
    let mut reads = Vec::new();
    for (i, mut f) in all_functions(module).into_iter().enumerate() {
        let here: Vec<_> = found.iter().filter(|r| r.0 == i).map(|r| r.1).collect();
        if here.is_empty() {
            continue;
        }
        let original = f.expressions.clone();
        stand_in(&mut f, &here);
        let mut typifier = naga::front::Typifier::new();
        let ctx = naga::proc::ResolveContext::with_locals(module, &f.local_variables, &f.arguments);
        for &h in &here {
            let mut user = original[h].clone();
            let mut passed = Vec::new();
            for o in arrays::operands(&mut user)? {
                let o = *o;
                if arrays::constant(&f, o)
                    || matches!(f.expressions[o], Expression::GlobalVariable(_))
                {
                    continue;
                }
                typifier
                    .grow(o, &f.expressions, &ctx)
                    .map_err(|e| ConvertError::Malformed(format!("{e}")))?;
                passed.push((o, typifier.get(o, &module.types).clone()));
            }
            reads.push((i, h, passed));
        }
    }
    let reads: Vec<Read> = reads
        .into_iter()
        .map(|(function, user, passed)| Read {
            function,
            user,
            passed: passed
                .into_iter()
                .map(|(e, inner)| {
                    let ty = module
                        .types
                        .insert(Type { name: None, inner }, Span::UNDEFINED);
                    (e, ty)
                })
                .collect(),
        })
        .collect();
    let mut built = Vec::new();
    for r in &reads {
        let f = match r.function < n {
            true => {
                module
                    .functions
                    .iter()
                    .nth(r.function)
                    .expect("a function")
                    .1
            }
            false => &module.entry_points[r.function - n].function,
        }
        .clone();
        built.push(build(module, &f, r)?);
    }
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
        let calls: Vec<Placed> = reads
            .iter()
            .zip(&helpers)
            .filter(|(r, _)| r.function == i)
            .map(|(r, &helper)| Placed {
                result: r.user,
                function: helper,
                arguments: r.passed.iter().map(|p| p.0).collect(),
                pre: None,
            })
            .collect();
        place_calls(f, &calls);
    }
    Ok(())
}

/// Runs `make`, which appends functions, so that they come before every function the module had
/// (callees precede their callers in naga's arena). Returns what `make` gives and where each of the
/// module's functions went.
fn functions_first<T>(
    module: &mut Module,
    make: impl FnOnce(&mut Module) -> T,
) -> (T, Vec<Handle<Function>>) {
    let old: Vec<_> = module.functions.drain().collect();
    let made = make(module);
    let moved: Vec<Handle<Function>> = old
        .into_iter()
        .map(|(_, f, span)| module.functions.append(f, span))
        .collect();
    let remap = |f: &mut Function| {
        each_block(&mut f.body, &mut |block| {
            for s in block.iter_mut() {
                if let Statement::Call { function, .. } = s {
                    *function = moved[function.index()];
                }
            }
        });
        for (_, e) in f.expressions.iter_mut() {
            if let Expression::CallResult(function) = e {
                *function = moved[function.index()];
            }
        }
    };
    for &h in &moved {
        remap(&mut module.functions[h]);
    }
    for ep in module.entry_points.iter_mut() {
        remap(&mut ep.function);
    }
    (made, moved)
}

/// A call that takes the place of expression `result`, its arguments made by the expressions in
/// `pre` (appended for it, not yet emitted), which are emitted just before it.
struct Placed {
    result: Handle<Expression>,
    function: Handle<Function>,
    arguments: Vec<Handle<Expression>>,
    pre: Option<Range<Expression>>,
}

/// Makes each of `calls` a call statement where its result was emitted, and its result the call's.
fn place_calls(f: &mut Function, calls: &[Placed]) {
    if calls.is_empty() {
        return;
    }
    each_block(&mut f.body, &mut |block| {
        let placed = |s: &Statement| matches!(s, Statement::Emit(r) if r.clone().any(|h| calls.iter().any(|c| c.result == h)));
        if !block.iter().any(placed) {
            return;
        }
        for (s, span) in core::mem::take(block).span_into_iter() {
            let Statement::Emit(range) = s else {
                block.push(s, span);
                continue;
            };
            // The emitted run so far, split at each call.
            let mut run: Option<(Handle<Expression>, Handle<Expression>)> = None;
            for h in range {
                let Some(c) = calls.iter().find(|c| c.result == h) else {
                    run = Some((run.map_or(h, |r| r.0), h));
                    continue;
                };
                if let Some((first, last)) = run.take() {
                    block.push(Statement::Emit(Range::new_from_bounds(first, last)), span);
                }
                if let Some(pre) = &c.pre {
                    block.push(Statement::Emit(pre.clone()), span);
                }
                block.push(
                    Statement::Call {
                        function: c.function,
                        arguments: c.arguments.clone(),
                        result: Some(h),
                    },
                    span,
                );
            }
            if let Some((first, last)) = run {
                block.push(Statement::Emit(Range::new_from_bounds(first, last)), span);
            }
        }
    });
    for c in calls {
        *f.expressions.get_mut(c.result) = Expression::CallResult(c.function);
    }
}

/// Writes the vertex program's float outputs with the interpolation the variant asks for their locations.
fn output_interpolation(module: &mut Module, asked: &[(u32, Interpolation)]) {
    let types = &mut module.types;
    let ep = &mut module.entry_points[0].function;
    let Some(result) = ep.result.as_mut() else {
        return;
    };
    let set = |binding: &mut Binding, ty: &TypeInner| {
        if let Binding::Location {
            location,
            interpolation,
            sampling,
            ..
        } = binding
            && ty.scalar_kind() == Some(ScalarKind::Float)
        {
            (*interpolation, *sampling) =
                crate::lower::naga_interpolation(crate::lower::output_modes(asked, *location));
        }
    };
    if let Some(binding) = result.binding.as_mut() {
        set(binding, &types[result.ty].inner);
        return;
    }
    let old = result.ty;
    let TypeInner::Struct { mut members, span } = types[old].inner.clone() else {
        return;
    };
    for m in &mut members {
        if let Some(binding) = m.binding.as_mut() {
            set(binding, &types[m.ty].inner);
        }
    }
    let name = types[old].name.clone();
    let new = types.insert(
        Type {
            name,
            inner: TypeInner::Struct { members, span },
        },
        Span::UNDEFINED,
    );
    result.ty = new;
    // The result is made where naga's reader composes it from the outputs; no local of the entry
    // point holds it (the reader's wrapper has none, and no pass before this adds one of its type).
    for (_, e) in ep.expressions.iter_mut() {
        if let Expression::Compose { ty, .. } | Expression::ZeroValue(ty) = e
            && *ty == old
        {
            *ty = new;
        }
    }
}

/// dxil-spirv reads `SV_VertexID` and `SV_InstanceID` as `VertexIndex - BaseVertex` and `InstanceIndex -
/// BaseInstance`; WGSL has no base built-ins. The entry point becomes a function called by a new entry
/// point that passes the bases from the variant's source: zero (the front promises bases of zero) or
/// the vertex stage's helper constants (which the variant pass reads from an indirect draw's
/// arguments for [`DrawBaseSource::Arguments`]).
pub(crate) fn draw_bases(
    module: &mut Module,
    variant: &VariantKey,
    reflection: &mut Reflection,
) -> Result<(), ConvertError> {
    let is_base = |a: &FunctionArgument| {
        matches!(
            a.binding,
            Some(Binding::BuiltIn(
                BuiltIn::BaseVertex | BuiltIn::BaseInstance
            ))
        )
    };
    if !module.entry_points[0]
        .function
        .arguments
        .iter()
        .any(is_base)
    {
        return Ok(());
    }
    let helpers = match variant.draw_base {
        DrawBaseSource::None => None,
        DrawBaseSource::Helpers | DrawBaseSource::Arguments => {
            Some(helper_block(module, reflection))
        }
    };
    let mut inner = core::mem::take(&mut module.entry_points[0].function);
    let arguments = core::mem::take(&mut inner.arguments);
    inner.arguments = arguments
        .iter()
        .map(|a| FunctionArgument {
            binding: None,
            ..a.clone()
        })
        .collect();
    let result = inner.result.clone();
    if let Some(r) = inner.result.as_mut() {
        r.binding = None;
    }
    inner.name = Some("shader".into());
    let callee = module.functions.append(inner, Span::UNDEFINED);

    let mut f = Function {
        result,
        ..Default::default()
    };
    let mut passed = Vec::new();
    for a in &arguments {
        if !is_base(a) {
            let n = f.arguments.len() as u32;
            f.arguments.push(a.clone());
            passed.push(
                f.expressions
                    .append(Expression::FunctionArgument(n), Span::UNDEFINED),
            );
            continue;
        }
        let instance = a.binding == Some(Binding::BuiltIn(BuiltIn::BaseInstance));
        let sint =
            matches!(module.types[a.ty].inner, TypeInner::Scalar(s) if s.kind == ScalarKind::Sint);
        let Some(g) = helpers else {
            let zero = if sint {
                Literal::I32(0)
            } else {
                Literal::U32(0)
            };
            passed.push(
                f.expressions
                    .append(Expression::Literal(zero), Span::UNDEFINED),
            );
            continue;
        };
        let base = f
            .expressions
            .append(Expression::GlobalVariable(g), Span::UNDEFINED);
        let emit = |f: &mut Function, e| {
            let h = f.expressions.append(e, Span::UNDEFINED);
            f.body.push(
                Statement::Emit(Range::new_from_bounds(h, h)),
                Span::UNDEFINED,
            );
            h
        };
        // base_vertex is an i32 at index 0, first_instance a u32 at index 1.
        let pointer = emit(
            &mut f,
            Expression::AccessIndex {
                base,
                index: u32::from(instance),
            },
        );
        let mut value = emit(&mut f, Expression::Load { pointer });
        if sint == instance {
            value = emit(
                &mut f,
                Expression::As {
                    expr: value,
                    kind: if sint {
                        ScalarKind::Sint
                    } else {
                        ScalarKind::Uint
                    },
                    convert: None,
                },
            );
        }
        passed.push(value);
    }
    let returned = f.result.is_some().then(|| {
        f.expressions
            .append(Expression::CallResult(callee), Span::UNDEFINED)
    });
    f.body.push(
        Statement::Call {
            function: callee,
            arguments: passed,
            result: returned,
        },
        Span::UNDEFINED,
    );
    f.body
        .push(Statement::Return { value: returned }, Span::UNDEFINED);
    module.entry_points[0].function = f;
    Ok(())
}

/// The vertex stage's helper constants: the draw's bases at offset 0, laid out as the DXBC route's.
fn helper_block(module: &mut Module, reflection: &mut Reflection) -> Handle<GlobalVariable> {
    let (ty, size) = crate::build::draw_bases_block(module);
    reflection.helpers.push(HelperSlot {
        value: HelperValue::DrawBase,
        offset: 0,
    });
    reflection.helper_size = size;
    module.global_variables.append(
        GlobalVariable {
            name: Some(crate::build::HELPERS.into()),
            space: AddressSpace::Uniform,
            binding: Some(naga::ResourceBinding {
                group: HELPER_SET,
                binding: wcontainers_gpu::shader::ShaderStage::helper_binding(ShaderStage::Vertex),
            }),
            ty,
            init: None,
            memory_decorations: Default::default(),
        },
        Span::UNDEFINED,
    )
}

/// The reflection's built-in inputs or outputs: the entry point's, named from the signature later
/// ([`crate::container::place_system_values`]).
fn stage_values(
    module: &Module,
    ty: Handle<Type>,
    binding: Option<&Binding>,
    out: &mut Vec<StageValue>,
) {
    if let TypeInner::Struct { ref members, .. } = module.types[ty].inner {
        for m in members {
            stage_values(module, m.ty, m.binding.as_ref(), out);
        }
        return;
    }
    let Some(Binding::BuiltIn(b)) = binding else {
        return;
    };
    let (kind, size) = match module.types[ty].inner {
        TypeInner::Scalar(s) => (s.kind, 1),
        TypeInner::Vector { size, scalar } => (scalar.kind, size as u32),
        TypeInner::Array { .. } => (ScalarKind::Float, 1),
        _ => return,
    };
    let system = match b {
        BuiltIn::Position { .. } => SystemValue::Position,
        BuiltIn::VertexIndex => SystemValue::VertexId,
        BuiltIn::InstanceIndex => SystemValue::InstanceId,
        BuiltIn::PrimitiveIndex => SystemValue::PrimitiveId,
        BuiltIn::FrontFacing => SystemValue::FrontFacing,
        BuiltIn::SampleIndex => SystemValue::SampleIndex,
        BuiltIn::SampleMask => SystemValue::Coverage,
        BuiltIn::FragDepth => SystemValue::Depth,
        BuiltIn::ClipDistances => SystemValue::ClipDistance,
        BuiltIn::CullDistance => SystemValue::CullDistance,
        _ => return,
    };
    let scalar = value_kind(kind);
    let interpolation = if scalar == ValueKind::Float {
        Interpolation::Perspective
    } else {
        Interpolation::Flat
    };
    out.push(StageValue {
        semantic: String::new(),
        semantic_index: 0,
        register: 0,
        mask: ((1u32 << size) - 1) as u8,
        scalar,
        interpolation,
        system: Some(system),
        location: 0,
        component: 0,
        stream: 0,
    });
}

fn value_kind(kind: ScalarKind) -> ValueKind {
    match kind {
        ScalarKind::Float => ValueKind::Float,
        ScalarKind::Sint => ValueKind::Sint,
        _ => ValueKind::Uint,
    }
}

/// The reflection of a value at a register, named from the signature, with the interpolation its
/// register has in the finished entry point.
fn placed_value(
    module: &Module,
    p: &registers::Placed,
    pixel_output: bool,
    signature: &[Element],
) -> StageValue {
    use crate::ir::sysval;
    let (kind, size) = match module.types[p.ty].inner {
        TypeInner::Vector { size, scalar } => (scalar.kind, size as u32),
        TypeInner::Scalar(s) => (s.kind, 1),
        _ => (ScalarKind::Float, 1),
    };
    let scalar = value_kind(kind);
    let ep = &module.entry_points[0].function;
    let at = |b: &Option<Binding>| match b {
        Some(Binding::Location {
            location,
            interpolation,
            sampling,
            ..
        }) if *location == p.register => Some((*interpolation, *sampling)),
        _ => None,
    };
    let modes = if p.output {
        ep.result.as_ref().and_then(|r| {
            at(&r.binding).or_else(|| match &module.types[r.ty].inner {
                TypeInner::Struct { members, .. } => members.iter().find_map(|m| at(&m.binding)),
                _ => None,
            })
        })
    } else {
        ep.arguments.iter().find_map(|a| at(&a.binding))
    };
    use naga::{Interpolation as I, Sampling as S};
    let interpolation = match modes.unwrap_or_default() {
        _ if scalar != ValueKind::Float => Interpolation::Flat,
        (Some(I::Flat), _) => Interpolation::Flat,
        (Some(I::Linear), Some(S::Centroid)) => Interpolation::LinearCentroid,
        (Some(I::Linear), Some(S::Sample)) => Interpolation::LinearSample,
        (Some(I::Linear), _) => Interpolation::Linear,
        (_, Some(S::Centroid)) => Interpolation::PerspectiveCentroid,
        (_, Some(S::Sample)) => Interpolation::PerspectiveSample,
        _ => Interpolation::Perspective,
    };
    let element = signature.iter().find(|e| {
        e.register == p.register
            && (e.system == sysval::NONE || e.system == sysval::TARGET)
            && e.mask.trailing_zeros() == p.component
    });
    let own_mask = (((1u32 << size) - 1) << p.component) as u8;
    StageValue {
        semantic: element.map(|e| e.semantic.clone()).unwrap_or_default(),
        semantic_index: element.map_or(0, |e| e.index),
        register: p.register,
        mask: element.map_or(own_mask, |e| e.mask),
        scalar,
        interpolation,
        system: pixel_output.then_some(SystemValue::Target(p.register as u8)),
        location: p.register,
        component: p.component as u8,
        stream: 0,
    }
}

/// The (texture slot, sampler slot) pairs the program samples with, in the order its code first uses
/// them.
fn sampled_pairs(
    module: &Module,
    registers: &[(Handle<GlobalVariable>, u32)],
) -> Result<Vec<(u32, u32)>, ConvertError> {
    let register = |f: &Function, e: Handle<Expression>| match f.expressions[e] {
        Expression::GlobalVariable(g) => registers.iter().find(|(h, _)| *h == g).map(|r| r.1),
        _ => None,
    };
    let functions = module.functions.iter().map(|(_, f)| f);
    let mut pairs = Vec::new();
    for f in core::iter::once(&module.entry_points[0].function).chain(functions) {
        for (_, e) in f.expressions.iter() {
            let Expression::ImageSample { image, sampler, .. } = *e else {
                continue;
            };
            let (Some(texture), Some(sampler)) = (register(f, image), register(f, sampler)) else {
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

/// Numbers every resource by Direct3D 12's rule: within the stage's set, each kind's slots are
/// the registers of that kind the DXIL's resource list declares (`declared`, used by the program or
/// not, so the numbering is the one a front reads from the container) in (space, register) order,
/// from the kind's first binding, so register spaces and registers of any size fit while the program has no more resources
/// of a kind than its range holds. Kinds follow Direct3D's register classes as on the DXBC route
/// (shader resource views, buffers among them, are textures; unordered access views are storage); a
/// counter takes its view's slot. A slot (`binding - kind.first_binding()`) is what the variant's
/// per-slot fields and the sampled pairs name. Returns each resource's slot.
fn bindings(
    module: &mut Module,
    resources: &Resources,
    declared_registers: &Resources,
    set: u32,
    reflection: &mut Reflection,
) -> Result<Vec<(Handle<GlobalVariable>, u32)>, ConvertError> {
    let mut declared = Vec::new();
    for (handle, var) in module.global_variables.iter() {
        let Some(binding) = var.binding else {
            continue;
        };
        if let TypeInner::BindingArray { .. } = module.types[var.ty].inner {
            return Err(ConvertError::Unsupported(crate::refusal::RESOURCE_ARRAY));
        }
        let &[class, space, register] = resources
            .get(binding.binding as usize)
            .ok_or_else(|| ConvertError::Malformed(PAST_THE_LIST.into()))?;
        let kind =
            slot_kind(binding.group).ok_or_else(|| ConvertError::Malformed(NO_CLASS.into()))?;
        if binding.group != class && !(binding.group == COUNTER && class == STORAGE) {
            return Err(ConvertError::Malformed(
                "a resource of another class".into(),
            ));
        }
        declared.push((handle, kind, space, register));
    }
    // Counters are numbered by their views, so they are ranked among the storage slots.
    let rank = |kind: SlotKind| match kind {
        SlotKind::Counter => SlotKind::Storage as u32,
        k => k as u32,
    };
    let listed = declared_registers
        .iter()
        .filter_map(|&[class, space, register]| Some((rank(slot_kind(class)?), space, register)));
    let mut order: Vec<(u32, u32, u32)> = declared
        .iter()
        .map(|&(_, kind, space, register)| (rank(kind), space, register))
        .chain(listed)
        .collect();
    order.sort_unstable();
    order.dedup();
    let mut slots = Vec::new();
    for (handle, kind, space, register) in declared {
        let key = (rank(kind), space, register);
        let first = order.partition_point(|o| o.0 < key.0);
        let slot = (order.partition_point(|o| *o < key) - first) as u32;
        let number = (slot < SLOT_KINDS[kind as usize].slots)
            .then(|| SLOT_KINDS[kind as usize].first_binding + slot)
            .ok_or(ConvertError::Unsupported(
                crate::refusal::BINDINGS_BEYOND_LIMIT,
            ))?;
        module.global_variables[handle].binding = Some(naga::ResourceBinding {
            group: set,
            binding: number,
        });
        reflection.bindings.push(ReflectedBinding {
            kind,
            space,
            register,
            count: 1,
            set,
            binding: number,
            added: None,
            stride: 0,
        });
        slots.push((handle, slot));
    }
    Ok(slots)
}

/// Why a resource is malformed: its class is none of Direct3D's.
const NO_CLASS: &str = "a resource of no class";
/// Why a resource is malformed: its binding names no entry of the resource list.
const PAST_THE_LIST: &str = "a binding past the resource list";

/// The slot kind of a resource class (`cpp/boundary.h`).
fn slot_kind(class: u32) -> Option<SlotKind> {
    match class {
        CONSTANTS => Some(SlotKind::Uniform),
        VIEW => Some(SlotKind::Texture),
        STORAGE => Some(SlotKind::Storage),
        SAMPLER => Some(SlotKind::Sampler),
        COUNTER => Some(SlotKind::Counter),
        _ => None,
    }
}

/// The name of the feature WebGPU lacks that `spirv` asks for by a SPIR-V extension: fragment
/// interlock (rasterizer ordered views), the stencil reference from a pixel program, and the layer
/// or viewport chosen before the geometry stage. The names are the DXBC route's.
fn absent_extension(spirv: &rspirv::dr::Module) -> Option<&'static str> {
    use rspirv::dr::Operand;
    use spirv::{BuiltIn, Decoration};
    let has = |name: &str| {
        spirv
            .extensions
            .iter()
            .any(|e| e.operands.first() == Some(&Operand::LiteralString(name.into())))
    };
    let layer = spirv.annotations.iter().any(|i| {
        staged::decorates(i, Decoration::BuiltIn)
            && i.operands.get(staged::DECORATION_LITERAL) == Some(&Operand::BuiltIn(BuiltIn::Layer))
    });
    let (_, name) = ABSENT_EXTENSIONS.iter().find(|(e, _)| has(e))?;
    Some(match *name {
        crate::refusal::VIEWPORT_ARRAY_INDEX if layer => crate::refusal::RENDER_TARGET_ARRAY_INDEX,
        name => name,
    })
}

/// SPIR-V extensions for features WebGPU lacks, and the features' names.
const ABSENT_EXTENSIONS: [(&str, &str); 3] = [
    (
        "SPV_EXT_fragment_shader_interlock",
        crate::refusal::RASTERIZER_ORDERED_VIEW,
    ),
    ("SPV_EXT_shader_stencil_export", crate::refusal::STENCIL_REF),
    (
        "SPV_EXT_shader_viewport_index_layer",
        crate::refusal::VIEWPORT_ARRAY_INDEX,
    ),
];

/// Whether an atomic minimum or maximum in `spirv` is of the other signedness than the integers it
/// works on, which naga's reader makes a compare-exchange loop.
fn atomic_signedness_differs(spirv: &rspirv::dr::Module) -> bool {
    use spirv::Op;
    use staged::SIGNEDNESS;
    use std::collections::HashMap;
    const SIGNED: [Op; 2] = [Op::AtomicSMin, Op::AtomicSMax];
    const UNSIGNED: [Op; 2] = [Op::AtomicUMin, Op::AtomicUMax];
    // The instructions giving pointers: variables, access chains, texel pointers, parameters.
    const POINTERS: [Op; 6] = [
        Op::Variable,
        Op::AccessChain,
        Op::InBoundsAccessChain,
        Op::PtrAccessChain,
        Op::ImageTexelPointer,
        Op::FunctionParameter,
    ];
    /// An atomic instruction's pointer.
    const ATOMIC_POINTER: usize = 0;
    // Signedness of integer types, pointee of pointer types, type of each result.
    let mut signed = HashMap::new();
    let mut pointee = HashMap::new();
    let mut types = HashMap::new();
    let mut atomics = Vec::new();
    for i in spirv.all_inst_iter() {
        let op = i.class.opcode;
        match (op, i.result_id) {
            (Op::TypeInt, Some(result)) => {
                signed.insert(result, staged::literal(i, SIGNEDNESS) != Some(0));
            }
            (Op::TypePointer, Some(result)) => {
                pointee.extend(staged::id(i, staged::POINTEE).map(|p| (result, p)));
            }
            _ if SIGNED.contains(&op) || UNSIGNED.contains(&op) => {
                atomics.extend(staged::id(i, ATOMIC_POINTER).map(|p| (SIGNED.contains(&op), p)));
            }
            _ => {}
        }
        if let (true, Some(ty), Some(result)) = (POINTERS.contains(&op), i.result_type, i.result_id)
        {
            types.insert(result, ty);
        }
    }
    atomics.iter().any(|&(op_signed, pointer)| {
        types
            .get(&pointer)
            .and_then(|t| pointee.get(t))
            .and_then(|p| signed.get(p))
            .is_some_and(|&memory_signed| memory_signed != op_signed)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A constant buffer's bytes are those of the last declared at or before its register in its space, not of the largest.
    #[test]
    fn a_constant_buffer_has_the_size_of_the_last_declared_before_it() {
        // In no order of theirs.
        let sizes = [0, 9, 320, 0, 0, 640, 0, 4, 16, 1, 5, 48];
        for (space, register, want) in [
            (0, 0, Some(640)),
            (0, 3, Some(640)),
            (0, 4, Some(16)),
            (0, 8, Some(16)),
            (0, 9, Some(320)),
            (1, 4, None),
            (1, 6, Some(48)),
            (2, 0, None),
        ] {
            assert_eq!(
                declared_size(&sizes, space, register),
                want,
                "{space} {register}"
            );
        }
    }

    /// A compute program has no stage values to lay out in registers, so its entry point stays the program's own.
    #[test]
    fn a_compute_programs_entry_point_is_its_own() {
        let bytes = include_bytes!("../tests/linux/cs_float_to_int.dxil");
        let made = crate::convert(crate::Source::Dxil(bytes), &VariantKey::default(), None);
        let made = made.expect("converts");
        let module = &made.modules[0].module;
        let mut names = module.functions.iter().map(|(_, f)| f.name.as_deref());
        assert!(names.all(|name| name != Some("shader")));
    }

    /// Each f32 to integer conversion becomes a call of a helper of its own kind and vector size, so
    /// conversions of two sizes each call a helper taking and giving that size, in the entry point
    /// and in a function before it, and the module validates.
    #[test]
    fn conversions_of_each_vector_size_call_a_helper_of_that_size() {
        let mut module = naga::front::wgsl::parse_str(
            "fn half(x: f32) -> i32 { return i32(x * 0.5); }
             @fragment fn main(@builtin(position) p: vec4<f32>) -> @location(0) vec4<i32> {
                 let a = vec2<i32>(p.xy);
                 let b = vec3<i32>(p.xyz);
                 return vec4<i32>(a, b.z, half(p.w));
             }",
        )
        .expect("parses");
        direct3d_conversions(&mut module).expect("converted");
        let mut sizes: Vec<Option<naga::VectorSize>> = module
            .functions
            .iter()
            .filter(|(_, f)| f.name.as_deref() != Some("half"))
            .map(|(_, f)| match module.types[f.arguments[0].ty].inner {
                TypeInner::Vector { size, .. } => Some(size),
                _ => None,
            })
            .collect();
        sizes.sort_by_key(|s| s.map(|s| s as u8));
        assert_eq!(
            sizes,
            [
                None,
                Some(naga::VectorSize::Bi),
                Some(naga::VectorSize::Tri)
            ]
        );
        crate::validate(&module).expect("the module validates");
    }

    /// The conversions of every entry point are rewritten, not only of the first: in a module of two
    /// entry points and no function, each converting an f32 to an i32, each entry point calls the
    /// helper `d3d_ftoi`, the second one `d3d_halves` too for the halves it makes, and the module validates.
    #[test]
    fn the_conversions_of_every_entry_point_call_the_helper() {
        let mut module = naga::front::wgsl::parse_str(
            "@fragment fn a(@builtin(position) p: vec4<f32>) -> @location(0) vec4<i32> {
                 return vec4<i32>(p);
             }
             @fragment fn b(@builtin(position) p: vec4<f32>) -> @location(0) vec4<i32> {
                 return vec4<i32>(i32(p.x * 0.5), i32(pack2x16float(p.xy)), 0, 0);
             }",
        )
        .expect("parses");
        direct3d_conversions(&mut module).expect("converted");
        let called: Vec<Vec<String>> = module
            .entry_points
            .iter()
            .map(|ep| {
                let mut body = ep.function.body.clone();
                let mut names = Vec::new();
                each_block(&mut body, &mut |b| {
                    for s in b.iter() {
                        if let Statement::Call { function, .. } = s {
                            names.extend(module.functions[*function].name.clone());
                        }
                    }
                });
                names
            })
            .collect();
        assert_eq!(called, [vec!["d3d_ftoi"], vec!["d3d_ftoi", "d3d_halves"]]);
        crate::validate(&module).expect("the module validates");
    }

    /// A DXIL pixel program's coverage, an array of one in SPIR-V, is one word on both sides: `ps_modes` adds the mask it
    /// is given to its colour, and `msaa.ps_coverage` gives a mask of its position beside a colour, whatever else its
    /// body does first.
    #[test]
    fn a_pixel_programs_coverage_is_one_word_in_and_out() {
        use crate::evaluator::{End, Machine, Value, f, parts, u};
        let run = |bytes: &[u8], coverage: u32, x: f32, y: f32| -> Vec<u32> {
            let made = crate::convert(crate::Source::Dxil(bytes), &VariantKey::default(), None);
            let made = made.expect("converts");
            let module = &made.modules[0].module;
            let given = |ty: Handle<Type>, binding: &Option<Binding>| -> Value {
                match (binding, &module.types[ty].inner) {
                    (Some(Binding::BuiltIn(BuiltIn::Position { .. })), _) => {
                        parts(f, &[x, y, 0.0, 1.0])
                    }
                    (Some(Binding::BuiltIn(BuiltIn::SampleMask)), _) => u(coverage),
                    (_, inner) => zeros(inner),
                }
            };
            let mut arguments = Vec::new();
            for a in &module.entry_points[0].function.arguments {
                arguments.push(match &module.types[a.ty].inner {
                    TypeInner::Struct { members, .. } => {
                        let members = members.iter().map(|m| given(m.ty, &m.binding));
                        Value::Parts(members.collect())
                    }
                    _ => given(a.ty, &a.binding),
                });
            }
            match Machine::new(module).enter(arguments) {
                End::Returned(Some(v)) => v.words(),
                _ => panic!("no value"),
            }
        };
        fn zeros(inner: &TypeInner) -> Value {
            match *inner {
                TypeInner::Scalar(s) => Value::Scalar(s.kind, [0; crate::evaluator::LANES]),
                TypeInner::Vector { size, scalar } => {
                    let one = Value::Scalar(scalar.kind, [0; crate::evaluator::LANES]);
                    Value::Parts(alloc::vec![one; size as usize])
                }
                ref other => panic!("{other:?}"),
            }
        }
        let modes = include_bytes!("../tests/linux/ps_modes.dxil");
        for mask in [0u32, 1, 5, 0xf] {
            // Beside the position's w, one.
            let want = [0.0, 0.0, 0.0, 1.0].map(|w| (mask as f32 + w).to_bits());
            assert_eq!(run(modes, mask, 0.0, 0.0), want, "{mask}");
        }
        let written = include_bytes!("../../graphics-test/shaders/dxil/msaa.ps_coverage.dxil");
        for (x, y) in [(0.5f32, 0.5f32), (8.5, 0.5), (40.5, 17.5), (120.5, 3.5)] {
            let mask = ((x as u32 / 8) + (y as u32 / 8)) & 0xf;
            assert_eq!(run(written, 0, x, y), [0, 0, 0, 0, mask], "{x} {y}");
        }
    }

    /// A packed half keeps its float's sign and size; a finite float past the range is the range's end on its side, an
    /// infinity stays one, and a not-a-number is one.
    #[test]
    fn a_packed_half_keeps_its_sign_and_size() {
        use crate::evaluator::{End, Machine, f};
        let mut m = naga::front::wgsl::parse_str(
            "@fragment fn main(@location(0) a: f32, @location(1) b: f32) -> @location(0) u32 {
                 return pack2x16float(vec2<f32>(a, b));
             }",
        )
        .expect("parses");
        direct3d_conversions(&mut m).expect("converted");
        let packed = |v: f32| {
            let mut machine = Machine::new(&m);
            let End::Returned(Some(got)) = machine.enter(alloc::vec![f(v), f(-v)]) else {
                panic!("a word")
            };
            got.bits()
        };
        for (v, half) in [
            (0.0f32, 0x0000),
            (0.5, 0x3800),
            (1.0, 0x3c00),
            (1.5, 0x3e00),
            (2.0, 0x4000),
            (1000.0, 0x63d0),
            (2048.0, 0x6800),
            (65504.0, 0x7bff),
            (65519.0, 0x7bff),
            (70000.0, 0x7bff),
            (f32::MAX, 0x7bff),
            (f32::INFINITY, 0x7c00),
        ] {
            assert_eq!(packed(v), (half | 0x8000) << 16 | half, "{v}");
        }
        for half in [packed(f32::NAN) & 0xffff, packed(f32::NAN) >> 16] {
            assert!(half & 0x7c00 == 0x7c00 && half & 0x3ff != 0, "{half:#x}");
        }
    }

    /// Whether a pixel is a helper is its coverage at the start, and true from a discard on, in a function the entry point
    /// calls as in itself.
    #[test]
    fn a_pixel_is_a_helper_without_coverage_or_after_a_discard() {
        use crate::evaluator::{End, Machine, f, u};
        let flag = naga::front::spv::HELPER_INVOCATION;
        let text = format!(
            "var<private> {flag}: bool;
             var<private> x: f32;
             fn asked() -> f32 {{ if x > 2.0 {{ discard; }} return select(0.0, 1.0, {flag}); }}
             @fragment fn main(@location(0) v: f32) -> @location(0) vec4<f32> {{
                 x = v;
                 let before = select(0.0, 1.0, {flag});
                 if v < 1.0 {{ discard; }}
                 let here = select(0.0, 1.0, {flag});
                 return vec4<f32>(before, here, asked(), 0.0);
             }}"
        );
        let mut m = naga::front::wgsl::parse_str(&text).expect("parses");
        helper_invocations(&mut m);
        crate::validate(&m).unwrap_or_else(|e| panic!("{e}"));
        for (v, coverage, want) in [
            (1.5, 1, [0.0, 0.0, 0.0]),
            (1.5, 0, [1.0, 1.0, 1.0]),
            (0.5, 3, [0.0, 1.0, 1.0]),
            (2.5, 1, [0.0, 0.0, 1.0]),
        ] {
            let mut machine = Machine::new(&m);
            machine.demotes = true;
            let End::Returned(Some(got)) = machine.enter(alloc::vec![f(v), u(coverage)]) else {
                panic!("a colour")
            };
            assert_eq!(got.floats()[..3], want, "{v} covered {coverage}");
        }
    }

    /// Registers the resource list declares but the program leaves unused still take their slots, as
    /// a front reading the container numbers them.
    #[test]
    fn declared_but_unused_registers_keep_their_slots() {
        let mut module = Module::default();
        let ty = module.types.insert(
            Type {
                name: None,
                inner: TypeInner::Image {
                    dim: naga::ImageDimension::D2,
                    arrayed: false,
                    class: naga::ImageClass::Storage {
                        format: naga::StorageFormat::R32Sint,
                        access: naga::StorageAccess::LOAD,
                    },
                },
            },
            Span::UNDEFINED,
        );
        // The program uses u1 and u3 of space 0; the resource list declares u0 to u3.
        let used = [1, 3];
        let resources: Resources = used.iter().map(|&r| [STORAGE, 0, r]).collect();
        let vars: Vec<_> = (0..used.len() as u32)
            .map(|binding| {
                module.global_variables.append(
                    naga::GlobalVariable {
                        name: None,
                        space: AddressSpace::Handle,
                        binding: Some(naga::ResourceBinding {
                            group: STORAGE,
                            binding,
                        }),
                        ty,
                        init: None,
                        memory_decorations: Default::default(),
                    },
                    Span::UNDEFINED,
                )
            })
            .collect();
        let declared: Resources = (0..=used[1]).map(|r| [STORAGE, 0, r]).collect();
        let mut reflection = Reflection {
            stage: SourceStage::Compute,
            inputs: Vec::new(),
            outputs: Vec::new(),
            bindings: Vec::new(),
            helpers: Vec::new(),
            helper_size: 0,
            sampled_pairs: Vec::new(),
            extras: StageExtras::None,
            slow_paths: Vec::new(),
        };
        let slots = bindings(&mut module, &resources, &declared, 0, &mut reflection).unwrap();
        assert_eq!(slots, [(vars[0], used[0]), (vars[1], used[1])]);
        let slots: Vec<u32> = reflection
            .bindings
            .iter()
            .map(|b| b.binding - SLOT_KINDS[b.kind as usize].first_binding)
            .collect();
        assert_eq!(slots, used);
    }

    /// A resource is taken only where the resource list names its own class, or a storage view for
    /// its counter: of every resource and every class the list may name, a view, a constant buffer,
    /// a sampler and a storage view are taken only under their own class, a counter under its own or
    /// as storage, and every other pairing is refused by name as a resource of another class.
    #[test]
    fn a_resource_listed_as_another_class_is_refused() {
        let reflection = || Reflection {
            stage: SourceStage::Compute,
            inputs: Vec::new(),
            outputs: Vec::new(),
            bindings: Vec::new(),
            helpers: Vec::new(),
            helper_size: 0,
            sampled_pairs: Vec::new(),
            extras: StageExtras::None,
            slow_paths: Vec::new(),
        };
        let taken_pairs = [
            (VIEW, VIEW),
            (CONSTANTS, CONSTANTS),
            (SAMPLER, SAMPLER),
            (STORAGE, STORAGE),
            (COUNTER, COUNTER),
            (COUNTER, STORAGE),
        ];
        let classes = [VIEW, CONSTANTS, SAMPLER, STORAGE, COUNTER];
        for (group, class) in classes.iter().flat_map(|&g| classes.map(|c| (g, c))) {
            let taken = taken_pairs.contains(&(group, class));
            let mut module = Module::default();
            let ty = module.types.insert(
                Type {
                    name: None,
                    inner: TypeInner::Scalar(Scalar::U32),
                },
                Span::UNDEFINED,
            );
            module.global_variables.append(
                naga::GlobalVariable {
                    name: None,
                    space: AddressSpace::Handle,
                    binding: Some(naga::ResourceBinding { group, binding: 0 }),
                    ty,
                    init: None,
                    memory_decorations: Default::default(),
                },
                Span::UNDEFINED,
            );
            let listed: Resources = alloc::vec![[class, 0, 0]];
            let got = bindings(&mut module, &listed, &listed, 0, &mut reflection()).map(|_| ());
            let want = match taken {
                true => Ok(()),
                false => Err(ConvertError::Malformed(
                    "a resource of another class".into(),
                )),
            };
            assert_eq!(got, want, "group {group} listed as {class}");
        }
    }

    /// A counter takes its storage view's slot, ranked among the storage slots by (space, register):
    /// with storage views at u1 and u3 and the counter of u3, the views take storage slots 0 and 1 and
    /// the counter counter slot 1.
    #[test]
    fn a_counter_takes_its_views_slot() {
        let mut module = Module::default();
        let ty = module.types.insert(
            Type {
                name: None,
                inner: TypeInner::Scalar(Scalar::U32),
            },
            Span::UNDEFINED,
        );
        let vars: Vec<_> = [STORAGE, STORAGE, COUNTER]
            .into_iter()
            .zip(0u32..)
            .map(|(group, binding)| {
                module.global_variables.append(
                    naga::GlobalVariable {
                        name: None,
                        space: AddressSpace::Handle,
                        binding: Some(naga::ResourceBinding { group, binding }),
                        ty,
                        init: None,
                        memory_decorations: Default::default(),
                    },
                    Span::UNDEFINED,
                )
            })
            .collect();
        let listed: Resources = alloc::vec![[STORAGE, 0, 1], [STORAGE, 0, 3], [STORAGE, 0, 3]];
        let mut reflection = Reflection {
            stage: SourceStage::Compute,
            inputs: Vec::new(),
            outputs: Vec::new(),
            bindings: Vec::new(),
            helpers: Vec::new(),
            helper_size: 0,
            sampled_pairs: Vec::new(),
            extras: StageExtras::None,
            slow_paths: Vec::new(),
        };
        let slots = bindings(&mut module, &listed, &listed, 0, &mut reflection).unwrap();
        assert_eq!(slots, [(vars[0], 0), (vars[1], 1), (vars[2], 1)]);
        let numbers: Vec<(SlotKind, u32)> = reflection
            .bindings
            .iter()
            .map(|b| (b.kind, b.binding))
            .collect();
        assert_eq!(
            numbers,
            [
                (SlotKind::Storage, 160),
                (SlotKind::Storage, 161),
                (SlotKind::Counter, 225),
            ]
        );
    }

    /// A value the signature does not name (a container with no signature chunk, as a guest may
    /// give) takes the components its own type covers from its first component, a bit each (x = 1):
    /// a two-float value at y takes y and z (0b0110), a three-float one at x takes x to z (0b0111) and
    /// one float at w takes w (0b1000). A value the signature names takes the signature's mask.
    #[test]
    fn a_value_the_signature_does_not_name_takes_its_own_components() {
        let mut module = naga::front::wgsl::parse_str(
            "@fragment fn main(@location(2) v: vec2<f32>) -> @location(0) vec4<f32> {
                 return vec4<f32>(v, 0.0, 1.0);
             }",
        )
        .expect("parses");
        let vec2 = module.entry_points[0].function.arguments[0].ty;
        let mut ty = |inner| {
            module
                .types
                .insert(Type { name: None, inner }, Span::UNDEFINED)
        };
        let vec3 = ty(TypeInner::Vector {
            size: naga::VectorSize::Tri,
            scalar: Scalar::F32,
        });
        let float = ty(TypeInner::Scalar(Scalar::F32));
        let placed = |ty, component| registers::Placed {
            output: false,
            register: 2,
            component,
            ty,
        };
        for (ty, component, mask) in [(vec2, 1, 0b0110), (vec3, 0, 0b0111), (float, 3, 0b1000)] {
            let value = placed_value(&module, &placed(ty, component), false, &[]);
            assert_eq!(value.mask, mask, "component {component}");
            assert_eq!((&*value.semantic, value.semantic_index), ("", 0));
        }
        let named = Element {
            semantic: "TEXCOORD".into(),
            index: 5,
            system: crate::ir::sysval::NONE,
            component: 3,
            register: 2,
            mask: 0b1110,
            stream: 0,
        };
        let value = placed_value(&module, &placed(vec2, 1), false, &[named]);
        assert_eq!(value.mask, 0b1110);
        assert_eq!((&*value.semantic, value.semantic_index), ("TEXCOORD", 5));
    }

    /// A signed base instance no draw gives is the signed zero.
    #[test]
    fn a_signed_base_no_draw_gives_is_a_signed_zero() {
        let mut m = naga::front::wgsl::parse_str(
            "@vertex fn main(@location(0) n: i32) -> @builtin(position) vec4<f32> {
                 return vec4<f32>(f32(n + 3)); }",
        )
        .expect("parses");
        m.entry_points[0].function.arguments[0].binding =
            Some(Binding::BuiltIn(BuiltIn::BaseInstance));
        let mut reflection = Reflection {
            stage: SourceStage::Vertex,
            inputs: Vec::new(),
            outputs: Vec::new(),
            bindings: Vec::new(),
            helpers: Vec::new(),
            helper_size: 0,
            sampled_pairs: Vec::new(),
            extras: StageExtras::None,
            slow_paths: Vec::new(),
        };
        draw_bases(&mut m, &VariantKey::default(), &mut reflection).expect("taken");
        crate::validate(&m).unwrap_or_else(|e| panic!("{e}"));
        use crate::evaluator::{End, Machine, f, parts};
        let end = Machine::new(&m).enter(Vec::new());
        assert_eq!(end, End::Returned(Some(parts(f, &[3.0; 4]))));
        assert!(reflection.helpers.is_empty());
    }

    /// The entry point of a vertex program writing the primitive number in its result structure is
    /// refused by name, as one writing it alone would be.
    #[test]
    fn a_vertex_result_structure_writing_the_primitive_number_is_refused() {
        let mut module = naga::front::wgsl::parse_str(
            "struct Out { @builtin(position) p: vec4<f32>, @location(0) @interpolate(flat) n: u32 }
             @vertex fn main() -> Out { return Out(vec4<f32>(0.0), 0u); }",
        )
        .expect("parses");
        assert_eq!(unconverted(&module, &VariantKey::default()), Ok(()));
        let out = module.entry_points[0]
            .function
            .result
            .as_ref()
            .expect("a result")
            .ty;
        let TypeInner::Struct { mut members, span } = module.types[out].inner.clone() else {
            panic!("the result is a structure")
        };
        members[1].binding = Some(Binding::BuiltIn(BuiltIn::PrimitiveIndex));
        module.types.replace(
            out,
            Type {
                name: Some("Out".into()),
                inner: TypeInner::Struct { members, span },
            },
        );
        assert_eq!(
            unconverted(&module, &VariantKey::default()),
            Err(ConvertError::Unsupported(crate::refusal::PRIMITIVE_ID))
        );
    }

    /// Only a pixel program reads the primitive number: a compute program taking it as an argument
    /// is refused by name, as a vertex program is, and a pixel program taking it is not.
    #[test]
    fn only_a_pixel_program_takes_the_primitive_number() {
        let texts = [
            (
                "@compute @workgroup_size(1) fn main(@builtin(local_invocation_index) i: u32) {}",
                false,
            ),
            (
                "@fragment fn main(@builtin(sample_index) i: u32) -> @location(0) vec4<f32> {
                     return vec4<f32>(f32(i));
                 }",
                true,
            ),
        ];
        for (text, taken) in texts {
            let mut module = naga::front::wgsl::parse_str(text).expect("parses");
            assert_eq!(
                unconverted(&module, &VariantKey::default()),
                Ok(()),
                "{text}"
            );
            module.entry_points[0].function.arguments[0].binding =
                Some(Binding::BuiltIn(BuiltIn::PrimitiveIndex));
            let want = match taken {
                true => Ok(()),
                false => Err(ConvertError::Unsupported(crate::refusal::PRIMITIVE_ID)),
            };
            assert_eq!(unconverted(&module, &VariantKey::default()), want, "{text}");
        }
    }

    /// The built-in argument of a vertex, a pixel and a compute program, each taken as it stands.
    fn with_builtin_argument() -> [(naga::ShaderStage, Module); 3] {
        [
            "@vertex fn main(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
                 return vec4<f32>(f32(i));
             }",
            "@fragment fn main(@builtin(sample_index) i: u32) -> @location(0) vec4<f32> {
                 return vec4<f32>(f32(i));
             }",
            "@compute @workgroup_size(1) fn main(@builtin(local_invocation_index) i: u32) {}",
        ]
        .map(|text| {
            let module = naga::front::wgsl::parse_str(text).expect("parses");
            assert_eq!(
                unconverted(&module, &VariantKey::default()),
                Ok(()),
                "{text}"
            );
            (module.entry_points[0].stage, module)
        })
    }

    /// Cull distances are read by a vertex program, and by a pixel program only from the linked
    /// values: an argument read as a cull distance is taken in a vertex program with or without the
    /// flag that links them, in a pixel program only with it, and in a compute program never.
    #[test]
    fn only_a_vertex_program_or_a_linked_pixel_program_reads_cull_distances() {
        use naga::ShaderStage::{Fragment, Vertex};
        let taken = [(Vertex, false), (Vertex, true), (Fragment, true)];
        for (stage, mut module) in with_builtin_argument() {
            module.entry_points[0].function.arguments[0].binding =
                Some(Binding::BuiltIn(BuiltIn::CullDistance));
            for linked in [false, true] {
                let variant = VariantKey {
                    flags: match linked {
                        true => wcontainers_gpu::reflect::VariantFlags::CULL_DISTANCE_LINKED,
                        false => wcontainers_gpu::reflect::VariantFlags::empty(),
                    },
                    ..Default::default()
                };
                let want = match taken.contains(&(stage, linked)) {
                    true => Ok(()),
                    false => Err(ConvertError::Unsupported(crate::refusal::CULL_DISTANCE)),
                };
                assert_eq!(
                    unconverted(&module, &variant),
                    want,
                    "{stage:?} linked {linked}"
                );
            }
        }
    }

    /// WebGPU's subgroups serve pixel and compute programs only: an argument read as the subgroup
    /// invocation is refused by name in a vertex program and taken in a pixel or a compute program.
    #[test]
    fn subgroups_are_refused_in_a_vertex_program_only() {
        for (stage, mut module) in with_builtin_argument() {
            module.entry_points[0].function.arguments[0].binding =
                Some(Binding::BuiltIn(BuiltIn::SubgroupInvocationId));
            let want = match stage {
                naga::ShaderStage::Vertex => Err(ConvertError::Unsupported(
                    crate::refusal::SUBGROUPS_IN_VERTEX,
                )),
                _ => Ok(()),
            };
            assert_eq!(
                unconverted(&module, &VariantKey::default()),
                want,
                "{stage:?}"
            );
        }
    }

    /// A sample mask the coverage rewrites leave an array (a pixel program's result that is the mask
    /// alone) is refused by name; the same result as one word is taken.
    #[test]
    fn a_sample_mask_left_an_array_is_refused() {
        let mut module = naga::front::wgsl::parse_str(
            "@fragment fn main() -> @builtin(sample_mask) u32 { return 1u; }",
        )
        .expect("parses");
        assert_eq!(unconverted(&module, &VariantKey::default()), Ok(()));
        let word = module.entry_points[0]
            .function
            .result
            .as_ref()
            .expect("a result")
            .ty;
        let array = module.types.insert(
            Type {
                name: None,
                inner: TypeInner::Array {
                    base: word,
                    size: naga::ArraySize::Constant(core::num::NonZeroU32::MIN),
                    stride: 4,
                },
            },
            Span::UNDEFINED,
        );
        if let Some(result) = module.entry_points[0].function.result.as_mut() {
            result.ty = array;
        }
        sample_mask_output(&mut module);
        assert_eq!(
            unconverted(&module, &VariantKey::default()),
            Err(ConvertError::Reader(
                "the sample mask stays an array".into()
            ))
        );
    }

    /// A subgroup barrier anywhere in the program, in the entry point or in a function it calls, is
    /// refused by name (WebGPU has none), whether a control barrier or a memory barrier of subgroup
    /// memory; the same program without it is taken.
    #[test]
    fn a_subgroup_barrier_in_any_function_is_refused() {
        let text = "fn other(x: f32) -> f32 { return x * 2.0; }
             @fragment fn main() -> @location(0) vec4<f32> { return vec4<f32>(other(0.5)); }";
        let plain = naga::front::wgsl::parse_str(text).expect("parses");
        assert_eq!(unconverted(&plain, &VariantKey::default()), Ok(()));
        for barrier in [
            Statement::ControlBarrier(naga::Barrier::SUB_GROUP),
            Statement::MemoryBarrier(naga::Barrier::SUB_GROUP),
        ] {
            let mut in_function = plain.clone();
            let (h, _) = in_function.functions.iter().next().expect("a function");
            in_function.functions[h]
                .body
                .push(barrier.clone(), Span::UNDEFINED);
            let mut in_entry = plain.clone();
            in_entry.entry_points[0]
                .function
                .body
                .push(barrier.clone(), Span::UNDEFINED);
            for module in [in_function, in_entry] {
                assert_eq!(
                    unconverted(&module, &VariantKey::default()),
                    Err(ConvertError::Unsupported(crate::refusal::SUBGROUP_BARRIER)),
                    "{barrier:?}"
                );
            }
        }
    }

    /// A 1D texture read in the entry point of a program that has other functions becomes a call, from
    /// the entry point, of a helper reading the texture as 2D, and the module validates.
    #[test]
    fn a_one_d_read_in_the_entry_point_beside_other_functions_is_outlined() {
        let mut module = naga::front::wgsl::parse_str(
            "@group(0) @binding(0) var t: texture_1d<f32>;
             fn other(x: f32) -> f32 { return x * 2.0; }
             @fragment fn main() -> @location(0) vec4<f32> {
                 return textureLoad(t, 3, 0) * other(0.5);
             }",
        )
        .expect("parses");
        one_d::as_two_d(&mut module, &[]).expect("made 2D");
        let (_, t) = module.global_variables.iter().next().expect("the texture");
        assert!(matches!(
            module.types[t.ty].inner,
            TypeInner::Image {
                dim: naga::ImageDimension::D2,
                ..
            }
        ));
        let mut called = Vec::new();
        each_block(
            &mut module.entry_points[0].function.body.clone(),
            &mut |b| {
                for s in b.iter() {
                    if let Statement::Call { function, .. } = s {
                        called.push(*function);
                    }
                }
            },
        );
        let reads = |f: &Function| {
            f.expressions
                .iter()
                .any(|(_, e)| matches!(e, Expression::ImageLoad { .. }))
        };
        let readers: Vec<_> = called
            .iter()
            .filter(|&&h| reads(&module.functions[h]))
            .collect();
        assert_eq!(readers.len(), 1, "helpers called that read the texture");
        assert!(
            !reads(&module.entry_points[0].function),
            "the entry point reads it itself"
        );
        crate::validate(&module).expect("the module validates");
    }

    /// The viewport or layer chosen before the geometry stage is refused by the name of the one the program
    /// writes, though both ask for one extension; a program asking for none is not.
    #[test]
    fn a_layer_and_a_viewport_are_told_apart() {
        use rspirv::dr::Operand;
        use spirv::{BuiltIn as Told, Decoration};
        let named = |extension: Option<&str>, built_in| {
            let mut b = rspirv::dr::Builder::new();
            if let Some(extension) = extension {
                b.extension(extension);
            }
            let id = b.id();
            b.decorate(id, Decoration::BuiltIn, [Operand::BuiltIn(built_in)]);
            absent_extension(&b.module())
        };
        let one = Some("SPV_EXT_shader_viewport_index_layer");
        assert_eq!(
            named(one, Told::Layer),
            Some(crate::refusal::RENDER_TARGET_ARRAY_INDEX)
        );
        assert_eq!(
            named(one, Told::ViewportIndex),
            Some(crate::refusal::VIEWPORT_ARRAY_INDEX)
        );
        assert_eq!(named(None, Told::Layer), None);
        assert_eq!(
            named(Some("SPV_EXT_shader_stencil_export"), Told::Layer),
            Some(crate::refusal::STENCIL_REF)
        );
    }

    /// A minimum or maximum of the other signedness than its memory's is found; one of its memory's own, and
    /// any other atomic operation or a load, is not.
    #[test]
    fn only_an_extreme_of_the_other_signedness_differs() -> Result<(), rspirv::dr::Error> {
        use spirv::{FunctionControl, StorageClass};
        for (signed, operation, differs) in [
            (true, "smin", false),
            (true, "umin", true),
            (true, "smax", false),
            (true, "umax", true),
            (false, "smin", true),
            (false, "umin", false),
            (false, "smax", true),
            (false, "umax", false),
            (true, "add", false),
            (false, "add", false),
            (true, "load", false),
            (false, "load", false),
        ] {
            let mut b = rspirv::dr::Builder::new();
            let void = b.type_void();
            let ty = b.type_int(32, signed.into());
            let words = b.type_int(32, 0);
            let pointer = b.type_pointer(None, StorageClass::Workgroup, ty);
            let memory = b.variable(pointer, None, StorageClass::Workgroup, None);
            let one = b.constant_bit32(ty, 1);
            let scope = b.constant_bit32(words, 1);
            let function = b.type_function(void, []);
            b.begin_function(void, None, FunctionControl::NONE, function)?;
            b.begin_block(None)?;
            match operation {
                "smin" => b.atomic_s_min(ty, None, memory, scope, scope, one)?,
                "umin" => b.atomic_u_min(ty, None, memory, scope, scope, one)?,
                "smax" => b.atomic_s_max(ty, None, memory, scope, scope, one)?,
                "umax" => b.atomic_u_max(ty, None, memory, scope, scope, one)?,
                "add" => b.atomic_i_add(ty, None, memory, scope, scope, one)?,
                _ => b.load(ty, None, memory, None, [])?,
            };
            b.ret()?;
            b.end_function()?;
            assert_eq!(
                atomic_signedness_differs(&b.module()),
                differs,
                "{operation} on signed {signed}"
            );
        }
        Ok(())
    }

    /// A type LLVM has and DXIL has not is refused by name, whatever ends the line the converter gives; any other reason is
    /// the converter's own.
    #[test]
    fn a_type_outside_dxil_is_refused_by_name() {
        let refused = ConvertError::Unsupported(crate::refusal::TYPE_OUTSIDE_DXIL);
        for text in ["LLVM type outside DXIL", "LLVM type outside DXIL\r\n"] {
            assert_eq!(rejected(Failure::Refused(text.into())), refused);
            assert_eq!(rejected(Failure::Ended(text.into())), refused);
        }
        let other = rejected(Failure::Refused("LLVM type outside\n".into()));
        assert_eq!(other, ConvertError::Rejected("LLVM type outside".into()));
    }

    /// The pairs a program samples with are of textures and samplers it lists: one passed to a function is refused by name,
    /// though another call before it is of listed ones.
    #[test]
    fn a_sample_through_a_functions_argument_is_refused() {
        let pairs = |given: &str| {
            let text = alloc::format!(
                "@group(0) @binding(0) var first: texture_2d<f32>;
                 @group(0) @binding(1) var second: texture_2d<f32>;
                 @group(0) @binding(2) var filtering: sampler;
                 fn taken(t: texture_2d<f32>, s: sampler) -> vec4f {{
                     return textureSampleLevel({given}, vec2f(), 0.0);
                 }}
                 @fragment fn main() -> @location(0) vec4f {{
                     return textureSampleLevel(second, filtering, vec2f(), 0.0);
                 }}"
            );
            let m = naga::front::wgsl::parse_str(&text).expect("parses");
            let globals: Vec<_> = m.global_variables.iter().map(|(h, _)| h).collect();
            let listed = [(globals[0], 5), (globals[1], 3), (globals[2], 1)];
            sampled_pairs(&m, &listed)
        };
        assert_eq!(pairs("first, filtering"), Ok(alloc::vec![(3, 1), (5, 1)]));
        let refused = crate::refusal::SAMPLED_THROUGH_ARGUMENT;
        for given in ["t, filtering", "first, s", "t, s"] {
            assert_eq!(
                pairs(given),
                Err(ConvertError::Unsupported(refused)),
                "{given}"
            );
        }
    }

    /// Every array of resources is split before each is bound at its slot: one left whole, after a resource alone, is
    /// refused by name.
    #[test]
    fn an_array_of_resources_left_whole_is_not_bound() {
        let bound = |second: &str| {
            let text = alloc::format!(
                "enable wgpu_binding_array;
                 @group({VIEW}) @binding(0) var first: texture_2d<f32>;
                 @group({VIEW}) @binding(1) var second: {second};"
            );
            let mut m = naga::front::wgsl::parse_str(&text).expect("parses");
            let listed: Resources = alloc::vec![[VIEW, 0, 0], [VIEW, 0, 7]];
            let mut reflection = Reflection {
                stage: SourceStage::Compute,
                inputs: Vec::new(),
                outputs: Vec::new(),
                bindings: Vec::new(),
                helpers: Vec::new(),
                helper_size: 0,
                sampled_pairs: Vec::new(),
                extras: StageExtras::None,
                slow_paths: Vec::new(),
            };
            bindings(&mut m, &listed, &listed, 0, &mut reflection)
                .map(|slots| slots.iter().map(|s| s.1).collect::<Vec<_>>())
        };
        assert_eq!(bound("texture_2d<f32>"), Ok(alloc::vec![0, 1]));
        let refused = ConvertError::Unsupported(crate::refusal::RESOURCE_ARRAY);
        assert_eq!(bound("binding_array<texture_2d<f32>, 2>"), Err(refused));
    }
}
