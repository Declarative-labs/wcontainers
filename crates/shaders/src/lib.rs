//! Turns Direct3D shader bytecode into the common form of `wcontainers-gpu` (a validated naga module)
//! with its reflection: DXBC through dxbc-spirv's own intermediate form, lowered straight into naga.

extern crate alloc;

mod build;
pub mod builtin;
pub mod cache;
mod common;
pub mod container;
mod converters;
mod dxbc;
mod dxil;
#[cfg(test)]
mod evaluator;
pub mod front;
mod ir;
mod lower;
#[cfg(test)]
mod pairs;
pub mod refusal;
pub mod stage;
pub mod staged;
pub mod typed;
mod variant;

use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use naga::valid::{Capabilities, ValidationFlags, Validator};
use wcontainers_gpu::{
    reflect::DrawBaseSource, reflect::Reflection, reflect::StageExtras, reflect::VariantFlags,
    reflect::VariantKey, shader::ShaderModule, shader::ShaderStage,
};

/// Shader bytecode in one of the forms the fronts hand over.
#[derive(Clone, Copy, Debug)]
pub enum Source<'a> {
    /// Direct3D 10 and 11 bytecode (shader model 4 and 5).
    Dxbc(&'a [u8]),
    /// Direct3D 12 bytecode (shader model 6).
    Dxil(&'a [u8]),
    SpirV(&'a [u32]),
}

/// A converted shader.
#[derive(Clone, Debug)]
pub struct Converted {
    /// One module per program stage the shader becomes: one for vertex, pixel and compute shaders;
    /// for a geometry shader its compute form and the vertex program that draws its output
    /// ([`stage::Stages`]).
    pub modules: Vec<ShaderModule>,
    pub reflection: Reflection,
}

/// Why a shader did not convert.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum ConvertError {
    /// The converter refused the bytecode, with its reason.
    #[error("the converter refused the bytecode: {0}")]
    Rejected(String),
    /// The shader uses something this conversion does not provide yet, named.
    #[error("the shader uses what this conversion does not provide yet: {0}")]
    Unsupported(&'static str),
    /// naga's SPIR-V reader cannot read what dxil-spirv wrote: one of the reader's gaps.
    #[error("naga's SPIR-V reader cannot read the converted module: {0}")]
    Reader(String),
    /// The converter's output is not what this crate understands.
    #[error("the converter's output is not what this crate understands: {0}")]
    Malformed(String),
    /// The converted module failed naga's validation.
    #[error("the converted module failed naga's validation: {0}")]
    Invalid(String),
}

/// The optional abilities of naga's validation that WebGPU's core language has.
pub const WEBGPU_CAPABILITIES: Capabilities = Capabilities::MULTISAMPLED_SHADING
    .union(Capabilities::CUBE_ARRAY_TEXTURES)
    .union(Capabilities::SHADER_FLOAT16_IN_FLOAT32);

/// The name of every converted and built program's entry point.
pub const ENTRY_POINT: &str = "main";

/// The name of the draw arguments' offset in a program reading its draw bases from them.
pub use build::ARGUMENTS_OFFSET;
pub use container::token;

/// What goes into every content key besides the source and the variant: this crate's version and the
/// BLAKE3 hashes of everything that makes the module (the converters' C++ as built, this crate's Rust
/// and the carried naga) and of the reflection's types.
pub const CONVERTER_VERSION: &str = concat!(
    env!("CARGO_PKG_VERSION"),
    "+",
    env!("WCS_CONVERTER_SOURCES"),
    "+",
    env!("WCS_REFLECTION_SOURCES")
);

/// `VariantFlags::GEOMETRY_REPLAY` asked of a shader that is not a geometry shader.
const REPLAY_OUTSIDE_GEOMETRY: &str = "a geometry shader's replay form asked of another shader";

/// Converts a shader into the common form, as the variant asks. `root_signature` is the Direct3D 12
/// root signature the shader is used with.
pub fn convert(
    source: Source<'_>,
    variant: &VariantKey,
    root_signature: Option<&[u8]>,
) -> Result<Converted, ConvertError> {
    unbuilt(variant, root_signature)?;
    let (module, reflection, stage) = contained(|| {
        let (mut module, mut reflection, stage) = match source {
            Source::Dxbc(bytes) => {
                let (module, mut reflection, stage) = lower::lower(&dxbc::to_ir(bytes)?, variant)?;
                // dxbc-spirv keeps a domain shader's control point count to itself.
                if let StageExtras::Domain {
                    input_control_points,
                    ..
                } = &mut reflection.extras
                {
                    *input_control_points =
                        container::dxbc_input_control_points(bytes).unwrap_or(0) as u8;
                }
                let inputs = container::dxbc_signature(bytes, true);
                container::place_system_values(&mut reflection.inputs, &inputs);
                let outputs = container::dxbc_signature(bytes, false);
                container::place_system_values(&mut reflection.outputs, &outputs);
                (module, reflection, stage)
            }
            Source::Dxil(bytes) => dxil::lower(bytes, variant)?,
            Source::SpirV(_) => return Err(ConvertError::Unsupported(crate::refusal::SPIR_V)),
        };
        varied(&mut module, &mut reflection, stage, variant)?;
        Ok((module, reflection, stage))
    })?;
    finished(
        module,
        reflection,
        stage,
        variant,
        cache::shader_key(source, variant),
    )
}

/// The interface's name of an entry point's stage; one it has not is refused.
pub(crate) fn stage_of(stage: naga::ShaderStage) -> Result<ShaderStage, ConvertError> {
    match stage {
        naga::ShaderStage::Vertex => Ok(ShaderStage::Vertex),
        naga::ShaderStage::Fragment => Ok(ShaderStage::Fragment),
        naga::ShaderStage::Compute => Ok(ShaderStage::Compute),
        _ => Err(ConvertError::Unsupported(crate::refusal::STAGE)),
    }
}

/// The rewrites a variant asks of a program in the common form, its stage's form already made: a
/// vertex program without a position given one outside every clip volume, then the variant's rewrites.
fn varied(
    module: &mut naga::Module,
    reflection: &mut Reflection,
    stage: ShaderStage,
    variant: &VariantKey,
) -> Result<(), ConvertError> {
    stage::clip_unpositioned(module)?;
    // A geometry shader's forms take no rewrite of the last vertex stage: its pass-through does.
    let geometry = matches!(reflection.extras, StageExtras::Geometry { .. });
    if variant.flags.contains(VariantFlags::GEOMETRY_REPLAY) && !geometry {
        return Err(ConvertError::Malformed(REPLAY_OUTSIDE_GEOMETRY.into()));
    }
    let rewritten = if geometry {
        ShaderStage::Compute
    } else {
        stage
    };
    variant::apply(module, rewritten, variant, reflection)?;
    variant::offset::strides(module, reflection);
    Ok(())
}

/// The converted shader of a program in the common form, rewritten as `variant` asks: the module
/// validated, under `key`, and for a geometry shader the vertex program drawing its output.
fn finished(
    module: naga::Module,
    reflection: Reflection,
    stage: ShaderStage,
    variant: &VariantKey,
    key: [u8; cache::KEY_BYTES],
) -> Result<Converted, ConvertError> {
    let info = validate(&module)?;
    let mut modules = vec![ShaderModule {
        module,
        info,
        entry_point: ENTRY_POINT.into(),
        stage,
        key,
    }];
    if let StageExtras::Geometry { .. } = reflection.extras {
        geometry_variant(variant)?;
        let named_layer = variant
            .flags
            .contains(VariantFlags::LAYER_FROM_STAGE)
            .then(|| stage::named_layer_location(variant));
        let numbered = variant
            .flags
            .contains(VariantFlags::PRIMITIVE_ID_FROM_STAGE)
            .then(|| stage::primitive_id_location(variant));
        let mut module = stage::passthrough(&reflection, named_layer, numbered)?;
        let last_vertex_stage = VariantFlags::CLIP_DISTANCE.union(VariantFlags::DEPTH_CLAMP);
        if variant.flags.intersects(last_vertex_stage) {
            // The pass-through is the last vertex stage: it passes the distances and the unclamped
            // depth to the pixel program.
            let kept = last_vertex_stage
                .union(VariantFlags::LAYER_FROM_STAGE)
                .union(VariantFlags::PRIMITIVE_ID_FROM_STAGE);
            let key = VariantKey {
                flags: variant.flags.intersection(kept),
                linked: variant.linked,
                ..VariantKey::default()
            };
            let mut own = reflection.clone();
            variant::apply(&mut module, ShaderStage::Vertex, &key, &mut own)?;
        }
        modules.push(ShaderModule {
            info: validate(&module)?,
            module,
            entry_point: ENTRY_POINT.into(),
            stage: ShaderStage::Vertex,
            key: cache::module_key(key, 1),
        });
    }
    Ok(Converted {
        modules,
        reflection,
    })
}

/// Makes the rewrites `variant` asks for (and with them arrays of textures, storage textures
/// and samplers split into their elements, gathers whose offset is known only at run time, storage
/// textures of the bound view's format) on a program another route brought into the common form:
/// `module` with one entry point named [`ENTRY_POINT`], bound by the interface's rule with an array's elements
/// at consecutive bindings from the array's, and `reflection` its reflection. A storage texture keeps
/// the module's format unless `storage_formats` names its slot, so a route that read one without a
/// format refuses it where the key does not name it. One at a binding `reflection` does not list has
/// nothing bound: it reads as zeros, its size too, and takes no writes. The reflection's sampled pairs are taken from the
/// module. As [`convert`] gives them, a vertex program writing storage converts
/// ([`stage::writes_storage`]), one writing no position is given one outside every clip volume, and
/// one reading the draw's first vertex or instance (`BuiltIn::BaseVertex`, `BaseInstance`) reads them
/// from where `draw_base` says.
/// `route_key` is the key the route gives the program it made; the module carries
/// [`cache::rewritten_key`] of it. Geometry, hull and domain programs take [`staged`]'s entries;
/// typed buffers are given their functions by [`typed::buffers`] first.
pub fn rewrite(
    module: naga::Module,
    reflection: Reflection,
    variant: &VariantKey,
    route_key: &[u8; cache::KEY_BYTES],
) -> Result<Converted, ConvertError> {
    unbuilt(variant, None)?;
    let (module, reflection, stage) = contained(move || {
        let (mut module, mut reflection) = (module, reflection);
        let stage = match module.entry_points.as_slice() {
            [ep] if ep.name == ENTRY_POINT => stage_of(ep.stage)?,
            _ => return Err(ConvertError::Malformed(ONE_ENTRY_POINT.into())),
        };
        early_tests(&mut module, &mut reflection)?;
        route_rewrites(&mut module, &mut reflection, stage, variant)?;
        // The draw's bases a vertex program reads as built-ins WGSL lacks, as the DXIL route's.
        dxil::draw_bases(&mut module, variant, &mut reflection)?;
        varied(&mut module, &mut reflection, stage, variant)?;
        Ok((module, reflection, stage))
    })?;
    finished(
        module,
        reflection,
        stage,
        variant,
        cache::rewritten_key(route_key, variant),
    )
}

/// Early tests a fragment program forces move into its pixel extras, where the back ends take them
/// from, as on the DXIL route; the module keeps no early test mode (`Allow` is only a hint).
fn early_tests(module: &mut naga::Module, reflection: &mut Reflection) -> Result<(), ConvertError> {
    if module.entry_points[0].early_depth_test.take() != Some(naga::EarlyDepthTest::Force) {
        return Ok(());
    }
    match &mut reflection.extras {
        StageExtras::Pixel { early_tests, .. } => {
            *early_tests = true;
            Ok(())
        }
        _ => Err(ConvertError::Malformed(EARLY_TESTS_OUTSIDE_PIXEL.into())),
    }
}

/// The rewrites that [`rewrite`] makes before the variant's: arrays of textures, storage
/// textures and samplers split (the sampled pairs taken again from the module), storage textures with
/// nothing bound read as zeros, gathers at run-time offsets moved, storage textures given the key's format.
fn route_rewrites(
    module: &mut naga::Module,
    reflection: &mut Reflection,
    stage: ShaderStage,
    variant: &VariantKey,
) -> Result<(), ConvertError> {
    if common::split_arrays(module)? {
        // An element picked at run time is sampled inside a switch on the index, which may differ
        // between a quad's lanes.
        lower::derivatives_anywhere(module);
    }
    common::unbound_textures(module, reflection)?;
    reflection.sampled_pairs = common::sampled_pairs(module)?;
    common::gather_offsets(module)?;
    common::storage_textures(module, variant, stage, reflection)
}

/// Whether `module` writes storage buffers or textures, which a vertex program does only where the
/// back end has `Features::VERTEX_STORAGE_WRITE` or through the stage helper
/// ([`stage::writes_storage`]).
pub(crate) fn writes_storage(module: &naga::Module) -> bool {
    let writable_image = |mut ty: naga::Handle<naga::Type>| loop {
        match module.types[ty].inner {
            naga::TypeInner::BindingArray { base, .. } => ty = base,
            naga::TypeInner::Image {
                class: naga::ImageClass::Storage { access, .. },
                ..
            } => break access.contains(naga::StorageAccess::STORE),
            _ => break false,
        }
    };
    let writable = |g: &naga::GlobalVariable| match g.space {
        naga::AddressSpace::Storage { access } => access.contains(naga::StorageAccess::STORE),
        naga::AddressSpace::Handle => writable_image(g.ty),
        _ => false,
    };
    module.global_variables.iter().any(|(_, g)| writable(g))
}

/// What [`rewrite`] takes a module to have.
const ONE_ENTRY_POINT: &str = "a module of one entry point named by ENTRY_POINT";

/// What [`rewrite`] takes a program forcing early tests to be given.
const EARLY_TESTS_OUTSIDE_PIXEL: &str =
    "a fragment program forcing early tests with a reflection of no pixel extras";

/// Refuses, by name, the rewrites of the last vertex stage for a geometry shader that its draw's vertex
/// program, the stage helper's pass-through, does not make.
fn geometry_variant(variant: &VariantKey) -> Result<(), ConvertError> {
    let vertex_flags = VariantFlags::VIEWPORT_ADJUST
        .union(VariantFlags::VIEWPORT_DEPTH_FLIP)
        .union(VariantFlags::CLIP_DEPTH_REWRITE)
        .union(VariantFlags::CULL_DISTANCE_LINKED);
    if variant.flags.intersects(vertex_flags)
        || !variant.pulled.is_empty()
        || variant.draw_base != DrawBaseSource::None
    {
        return Err(ConvertError::Unsupported(crate::refusal::GEOMETRY_VARIANT));
    }
    Ok(())
}

/// Runs a conversion step on bytecode from the guest, so that a panic in it (our bug) fails this call
/// as `Malformed` instead of ending the host. Where panics abort (WebAssembly) it ends the module
/// instance, which the host reports as a failed conversion. Its calls into the converters are one
/// conversion (`converters::Conversion`).
fn contained<T>(f: impl FnOnce() -> Result<T, ConvertError>) -> Result<T, ConvertError> {
    let _conversion = converters::Conversion::begin();
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).unwrap_or_else(|panic| {
        let text = panic
            .downcast_ref::<&str>()
            .map(|s| String::from(*s))
            .or_else(|| panic.downcast_ref::<String>().cloned())
            .unwrap_or_default();
        Err(ConvertError::Malformed(format!(
            "the conversion panicked: {text}"
        )))
    })
}

/// Refuses, by name, every rewrite the variant asks for that this conversion does not build yet, so no
/// front gets the plain program under a variant's key.
fn unbuilt(variant: &VariantKey, root_signature: Option<&[u8]>) -> Result<(), ConvertError> {
    let VariantKey {
        flags,
        filter_in_shader: _,
        border_in_shader: _,
        mirror_once_in_shader: _,
        lod_bias: _,
        constants_as_storage: _,
        constants_as_texture: _,
        pulled: _,
        storage_formats: _,
        texel_buffers: _,
        texel_formats: _,
        storage_packed,
        texels_through_buffer: _,
        decoded: _,
        targets_in_shader: _,
        min_lod_clamped: _,
        texture_layers: _,
        swizzled: _,
        draw_base: _,
        output_interpolation: _,
        linked: _,
        samples: _,
        layout,
        register_ranges: _,
    } = variant;
    if flags.contains(VariantFlags::PROVOKING_LAST) {
        return Err(ConvertError::Unsupported(crate::refusal::PROVOKING_REWRITE));
    }
    if *storage_packed != 0 {
        return Err(ConvertError::Unsupported(crate::refusal::STORAGE_PACKED));
    }
    if *layout != VariantKey::default().layout || root_signature.is_some() {
        return Err(ConvertError::Unsupported(
            crate::refusal::ROOT_SIGNATURE_LAYOUT,
        ));
    }
    Ok(())
}

/// The capabilities a module needs: WebGPU's core ones, plus the extensions it uses that a front asks
/// for only where the back end has them (dual-source blending, `VariantFlags::DUAL_SOURCE`, clip
/// distances, WebGPU's `clip_distances` and GLSL ES's EXT_clip_cull_distance, and storage views of
/// 16-bit normalised formats, which a front binds only where the format has `STORAGE_WRITE`, and
/// subgroup operations in pixel and compute programs, `Features::SUBGROUPS`), and immediates, which
/// only another route's program declares (Vulkan's push constants, through [`rewrite`]). A type
/// handle out of range (a damaged cache record) counts as no type, for the validator to refuse.
pub fn capabilities(module: &naga::Module) -> Capabilities {
    use naga::StorageFormat as S;
    let inner = |ty: naga::Handle<naga::Type>| module.types.get_handle(ty).ok().map(|t| &t.inner);
    let mut capabilities = WEBGPU_CAPABILITIES;
    if module.uses_subgroups() {
        capabilities |= Capabilities::SUBGROUP;
    }
    for (_, global) in module.global_variables.iter() {
        if global.space == naga::AddressSpace::Immediate {
            capabilities |= Capabilities::IMMEDIATES;
        }
        if let Some(naga::TypeInner::Image {
            class:
                naga::ImageClass::Storage {
                    format:
                        S::R16Unorm
                        | S::R16Snorm
                        | S::Rg16Unorm
                        | S::Rg16Snorm
                        | S::Rgba16Unorm
                        | S::Rgba16Snorm,
                    ..
                },
            ..
        }) = inner(global.ty)
        {
            capabilities |= Capabilities::STORAGE_TEXTURE_16BIT_NORM_FORMATS;
        }
    }
    for ep in &module.entry_points {
        let primitive = |ty: naga::Handle<naga::Type>, b: &Option<naga::Binding>| {
            let index = Some(naga::Binding::BuiltIn(naga::BuiltIn::PrimitiveIndex));
            *b == index
                || matches!(inner(ty), Some(naga::TypeInner::Struct { members, .. })
                    if members.iter().any(|m| m.binding == index))
        };
        if ep
            .function
            .arguments
            .iter()
            .any(|a| primitive(a.ty, &a.binding))
        {
            capabilities |= Capabilities::PRIMITIVE_INDEX;
        }
        let Some(result) = &ep.function.result else {
            continue;
        };
        let bindings: Vec<&naga::Binding> = match inner(result.ty) {
            Some(naga::TypeInner::Struct { members, .. }) => {
                members.iter().filter_map(|m| m.binding.as_ref()).collect()
            }
            _ => result.binding.iter().collect(),
        };
        for b in bindings {
            match b {
                naga::Binding::Location {
                    blend_src: Some(_), ..
                } => capabilities |= Capabilities::DUAL_SOURCE_BLENDING,
                naga::Binding::BuiltIn(naga::BuiltIn::ClipDistances) => {
                    capabilities |= Capabilities::CLIP_DISTANCES
                }
                naga::Binding::BuiltIn(naga::BuiltIn::CullDistance) => {
                    capabilities |= Capabilities::CULL_DISTANCE
                }
                _ => {}
            }
        }
    }
    capabilities
}

/// `module`'s function named `name`, if it has one: how a program's own functions and a library's
/// are found.
pub(crate) fn named_function(
    module: &naga::Module,
    name: &str,
) -> Option<naga::Handle<naga::Function>> {
    module
        .functions
        .iter()
        .find(|(_, f)| f.name.as_deref() == Some(name))
        .map(|(h, _)| h)
}

/// `module`, a program of `stage` this crate made itself, validated. Its key is of the converters'
/// version and all the program holds, so it is another program's only where the two are the same.
fn own_program(module: naga::Module, stage: ShaderStage) -> Result<ShaderModule, ConvertError> {
    Ok(ShaderModule {
        info: validate(&module)?,
        key: cache::program_key(&module),
        module,
        entry_point: ENTRY_POINT.into(),
        stage,
    })
}

/// [`own_program`] of a program's WGSL.
fn own_text(text: &str, stage: ShaderStage) -> Result<ShaderModule, ConvertError> {
    let module = naga::front::wgsl::parse_str(text)
        .map_err(|e| ConvertError::Malformed(format!("a program of the crate's own: {e}")))?;
    own_program(module, stage)
}

/// Validates a module with the capabilities it needs ([`capabilities`]). Contained, since a module read
/// from a cache file may hold handles nothing has checked yet.
fn validate(module: &naga::Module) -> Result<naga::valid::ModuleInfo, ConvertError> {
    contained(|| {
        Validator::new(ValidationFlags::all(), capabilities(module))
            .validate(module)
            .map_err(|e| {
                let mut s = format!("{}", e.as_inner());
                let mut source = core::error::Error::source(e.as_inner());
                while let Some(inner) = source {
                    s.push_str(&format!(": {inner}"));
                    source = inner.source();
                }
                ConvertError::Invalid(s)
            })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A content key changes with the source of any type a reflection is made of: the version ends in the hash of each
    /// such file's name, length and bytes, and the reflection's file takes types from no other file.
    #[test]
    fn the_version_holds_the_reflections_types() {
        extern crate std;
        let gpu = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../gpu");
        let mut hasher = blake3::Hasher::new();
        for name in ["format", "reflect", "state"] {
            let text = std::fs::read_to_string(gpu.join(name).with_extension("rs")).expect(name);
            let text = text.replace('\r', "");
            hasher.update(alloc::format!("../gpu/{name}.rs").as_bytes());
            hasher.update(&(text.len() as u64).to_le_bytes());
            hasher.update(text.as_bytes());
            if name == "reflect" {
                let taken: Vec<&str> = text
                    .lines()
                    .filter_map(|l| l.strip_prefix("use crate::"))
                    .collect();
                assert_eq!(taken, ["format::Format;", "state::VertexFormat;"]);
            }
        }
        let hash = hasher.finalize().to_hex();
        assert_eq!(CONVERTER_VERSION.rsplit('+').next(), Some(hash.as_str()));
    }

    /// A program writes storage through a writable storage buffer, a writable storage texture, or an
    /// array of writable storage textures; read-only ones and other bindings write none.
    #[test]
    fn storage_writes_are_found_through_arrays_of_textures() {
        let cases = [
            ("var<storage, read_write> b: array<u32>;", true),
            ("var<storage, read> b: array<u32>;", false),
            ("var t: texture_storage_2d<rgba8unorm, write>;", true),
            (
                "var t: binding_array<texture_storage_2d<rgba8unorm, write>, 2>;",
                true,
            ),
            (
                "var t: binding_array<texture_storage_2d<rgba8unorm, read>, 2>;",
                false,
            ),
            ("var<uniform> u: vec4<f32>;", false),
            ("var s: sampler;", false),
            ("var t: texture_2d<f32>;", false),
        ];
        for (global, writes) in cases {
            for (other, too) in cases {
                // Every case names its variable with one letter.
                let (space, ty) = other.split_once(':').expect("a type");
                let other = format!("{}other:{ty}", &space[..space.len() - 1]);
                let wgsl = format!(
                    "enable wgpu_binding_array;\n@group(0) @binding(0) {global}\n@group(0) @binding(1) {other}"
                );
                let module = naga::front::wgsl::parse_str(&wgsl).expect("parses");
                assert_eq!(writes_storage(&module), writes || too, "{global} {other}");
            }
        }
    }

    /// What the converter does not build is refused by name of a program another route made too, and a module naga's
    /// validator refuses is refused with each reason under the one before.
    #[test]
    fn a_program_of_another_route_is_refused_with_its_reasons() {
        let given = |text: &str, flags| {
            let module = naga::front::wgsl::parse_str(text).expect("parses");
            let empty = builtin::pixel_program_for_variant(&VariantKey::default());
            let reflection = empty.expect("a pixel program").reflection;
            let variant = VariantKey {
                flags,
                ..VariantKey::default()
            };
            rewrite(module, reflection, &variant, &[0; 32]).map(|_| ())
        };
        let plain = VariantFlags::empty();
        let whole = "@fragment fn main() -> @location(0) vec4<f32> { return vec4<f32>(); }";
        assert_eq!(given(whole, plain), Ok(()));
        let refused = ConvertError::Unsupported(crate::refusal::PROVOKING_REWRITE);
        assert_eq!(given(whole, VariantFlags::PROVOKING_LAST), Err(refused));
        let twice = "struct Out { @location(0) a: vec4<f32>, @location(0) b: vec4<f32> }
             @fragment fn main() -> Out { return Out(); }";
        let Err(ConvertError::Invalid(why)) = given(twice, plain) else {
            panic!("a location given twice")
        };
        let reasons: Vec<&str> = why.split(": ").collect();
        assert!(
            reasons.len() > 1 && reasons.iter().all(|r| !r.is_empty()),
            "{why}"
        );
        assert!(reasons[1..].concat().contains("location"), "{why}");
    }

    /// A geometry shader refuses by name each rewrite its draw's own vertex program does not make, asked
    /// alone, and takes the others.
    #[test]
    fn a_geometry_shader_refuses_each_vertex_rewrite_by_name() {
        use wcontainers_gpu::state::VertexFormat;
        let refused = Err(ConvertError::Unsupported(crate::refusal::GEOMETRY_VARIANT));
        for flag in VariantFlags::all() {
            let asked = [
                VariantFlags::VIEWPORT_ADJUST,
                VariantFlags::VIEWPORT_DEPTH_FLIP,
                VariantFlags::CLIP_DEPTH_REWRITE,
                VariantFlags::CULL_DISTANCE_LINKED,
            ]
            .contains(&flag);
            let key = VariantKey {
                flags: flag,
                ..VariantKey::default()
            };
            let want = if asked { refused.clone() } else { Ok(()) };
            assert_eq!(geometry_variant(&key), want, "{flag:?}");
        }
        for source in [DrawBaseSource::Arguments, DrawBaseSource::Helpers] {
            let key = VariantKey {
                draw_base: source,
                ..VariantKey::default()
            };
            assert_eq!(geometry_variant(&key), refused);
        }
        let key = VariantKey {
            pulled: vec![(0, VertexFormat::Float32x4)],
            ..VariantKey::default()
        };
        assert_eq!(geometry_variant(&key), refused);
    }

    /// Early tests a pixel program forces are told in its reflection and leave the module, one that only
    /// allows them loses the hint and tells none, and a module forcing them with the reflection of another
    /// stage is malformed.
    #[test]
    fn forced_early_tests_move_into_the_reflection() {
        let pixel = StageExtras::Pixel {
            early_tests: false,
            side_effects: false,
            discards: false,
            per_sample: false,
        };
        let told = |mode: &str, extras: &StageExtras| {
            let wgsl = format!("{mode} @fragment fn main() {{}}");
            let mut module = naga::front::wgsl::parse_str(&wgsl).expect("parses");
            let mut reflection = Reflection {
                stage: wcontainers_gpu::reflect::SourceStage::Pixel,
                inputs: Vec::new(),
                outputs: Vec::new(),
                bindings: Vec::new(),
                helpers: Vec::new(),
                helper_size: 0,
                sampled_pairs: Vec::new(),
                extras: extras.clone(),
                slow_paths: Vec::new(),
            };
            early_tests(&mut module, &mut reflection)?;
            assert_eq!(module.entry_points[0].early_depth_test, None);
            match reflection.extras {
                StageExtras::Pixel { early_tests, .. } => Ok(Some(early_tests)),
                _ => Ok(None),
            }
        };
        assert_eq!(told("", &pixel), Ok(Some(false)));
        assert_eq!(told("@early_depth_test(force)", &pixel), Ok(Some(true)));
        assert_eq!(
            told("@early_depth_test(less_equal)", &pixel),
            Ok(Some(false))
        );
        assert_eq!(told("", &StageExtras::None), Ok(None));
        assert_eq!(
            told("@early_depth_test(force)", &StageExtras::None),
            Err(ConvertError::Malformed(EARLY_TESTS_OUTSIDE_PIXEL.into()))
        );
    }

    /// Each ability past WebGPU's core language is asked for by the programs that use it, alone, wherever
    /// in their results or bindings the use stands.
    #[test]
    fn each_capability_is_asked_for_by_its_own_use() {
        let clip = "enable clip_distances; struct O { @builtin(position) p: vec4<f32>,
                    @builtin(clip_distances) d: array<f32, 2> }
                    @vertex fn main() -> O { var o: O; return o; }";
        let blend = "enable dual_source_blending;
                     struct O { @location(0) @blend_src(0) a: vec4<f32>,
                                @location(0) @blend_src(1) b: vec4<f32> }
                     @fragment fn main() -> O { var o: O; return o; }";
        let storage = |format: &str| {
            format!(
                "@group(0) @binding(0) var t: texture_storage_2d<{format}, write>;
                 @compute @workgroup_size(1) fn main() {{ textureStore(t, vec2(0, 0), vec4(0.0)); }}"
            )
        };
        let norm = Capabilities::STORAGE_TEXTURE_16BIT_NORM_FORMATS;
        let none = Capabilities::empty();
        let mut cases = vec![
            (String::from("@fragment fn main() {}"), none),
            (
                String::from("@fragment fn main() -> @location(0) vec4<f32> { return vec4(0.0); }"),
                none,
            ),
            (
                String::from(
                    "@vertex fn main() -> @builtin(position) vec4<f32> { return vec4(0.0); }",
                ),
                none,
            ),
            (String::from(clip), Capabilities::CLIP_DISTANCES),
            (String::from(blend), Capabilities::DUAL_SOURCE_BLENDING),
            (
                String::from(
                    "enable subgroups;
                     @compute @workgroup_size(1) fn main() { _ = subgroupAdd(1u); }",
                ),
                Capabilities::SUBGROUP,
            ),
            (
                String::from(
                    "var<immediate> n: u32;
                     @compute @workgroup_size(1) fn main() { _ = n; }",
                ),
                Capabilities::IMMEDIATES,
            ),
        ];
        for format in [
            "r16unorm",
            "r16snorm",
            "rg16unorm",
            "rg16snorm",
            "rgba16unorm",
            "rgba16snorm",
        ] {
            cases.push((storage(format), norm));
        }
        for format in ["r32float", "rgba8unorm", "rgba16float"] {
            cases.push((storage(format), none));
        }
        for (wgsl, more) in cases {
            let mut module =
                naga::front::wgsl::parse_str(&wgsl).unwrap_or_else(|e| panic!("{wgsl}: {e:?}"));
            assert_eq!(capabilities(&module), WEBGPU_CAPABILITIES | more, "{wgsl}");
            // Cull distances, which WGSL cannot write, in the place of the clip distances.
            if more == Capabilities::CLIP_DISTANCES {
                let types: Vec<_> = module.types.iter().map(|(h, t)| (h, t.clone())).collect();
                for (h, mut ty) in types {
                    if let naga::TypeInner::Struct { members, .. } = &mut ty.inner {
                        members[1].binding =
                            Some(naga::Binding::BuiltIn(naga::BuiltIn::CullDistance));
                        module.types.replace(h, ty);
                    }
                }
                let culls = WEBGPU_CAPABILITIES | Capabilities::CULL_DISTANCE;
                assert_eq!(capabilities(&module), culls);
            }
        }
    }

    /// A rewrite this conversion does not build is refused by its name, a root signature's bytes among
    /// them; a key asking none is taken.
    #[test]
    fn what_is_not_built_is_refused_by_name() {
        let plain = VariantKey::default();
        let name = |name| Err(ConvertError::Unsupported(name));
        assert_eq!(unbuilt(&plain, None), Ok(()));
        assert_eq!(
            unbuilt(&plain, Some(&[])),
            name(crate::refusal::ROOT_SIGNATURE_LAYOUT)
        );
        let packed = VariantKey {
            storage_packed: 2,
            ..plain.clone()
        };
        assert_eq!(unbuilt(&packed, None), name(crate::refusal::STORAGE_PACKED));
        let provoking = VariantKey {
            flags: VariantFlags::PROVOKING_LAST | VariantFlags::DEPTH_CLAMP,
            ..plain
        };
        assert_eq!(
            unbuilt(&provoking, None),
            name(crate::refusal::PROVOKING_REWRITE)
        );
    }

    /// A function is found by its name wherever it stands among the module's functions, and a name
    /// no function has finds none.
    #[test]
    fn functions_are_found_by_name_wherever_they_stand() {
        let module = naga::front::wgsl::parse_str(
            "fn firsts() -> f32 { return 4.0; }
             fn first() -> f32 { return 1.0; }
             fn second() -> f32 { return 2.0; }
             fn third() -> f32 { return first() + second(); }
             fn secon() -> f32 { return 3.0; }",
        )
        .expect("parses");
        // Two pairs where one name begins the other, the longer before and after the shorter.
        for name in ["firsts", "first", "second", "third", "secon"] {
            let h = named_function(&module, name).expect(name);
            assert_eq!(module.functions[h].name.as_deref(), Some(name));
        }
        assert_eq!(named_function(&module, "fourth"), None);
    }

    /// A program reading the primitive number needs PRIMITIVE_INDEX, as an argument of its own or a
    /// member of one; a program reading only locations and other built-ins, plainly or as members,
    /// does not.
    #[test]
    fn only_a_primitive_number_read_needs_primitive_index() {
        let cases = [
            (
                "struct I { @location(0) a: vec4<f32>, @builtin(position) p: vec4<f32> }
                 @fragment fn fs(i: I) -> @location(0) vec4<f32> { return i.a + i.p; }",
                false,
            ),
            (
                "enable primitive_index;
                 struct I { @location(0) a: vec4<f32>, @builtin(primitive_index) n: u32 }
                 @fragment fn fs(i: I) -> @location(0) vec4<f32> { return i.a + f32(i.n); }",
                true,
            ),
            (
                "enable primitive_index;
                 @fragment fn fs(@builtin(primitive_index) n: u32) -> @location(0) vec4<f32> {
                     return vec4<f32>(f32(n));
                 }",
                true,
            ),
            (
                "@fragment fn fs(@location(0) a: vec4<f32>) -> @location(0) vec4<f32> { return a; }",
                false,
            ),
        ];
        for (wgsl, needed) in cases {
            let module = naga::front::wgsl::parse_str(wgsl).expect("parses");
            assert_eq!(
                capabilities(&module).contains(Capabilities::PRIMITIVE_INDEX),
                needed,
                "{wgsl}"
            );
        }
    }

    /// A program handed over as SPIR-V is the OpenGL route's, which gives a module: here it is refused by name.
    #[test]
    fn spir_v_is_refused_by_name() {
        let made = convert(Source::SpirV(&[0x0723_0203]), &VariantKey::default(), None);
        let refused = ConvertError::Unsupported(refusal::SPIR_V);
        assert_eq!(made.map(|_| ()), Err(refused));
    }

    /// A panic in a conversion is told with its own text, one written out and one put together.
    #[test]
    fn a_panic_in_a_conversion_is_told_with_its_text() {
        let told = |f: fn() -> Result<(), ConvertError>| contained(f);
        let said = |text: &str| {
            let text = format!("the conversion panicked: {text}");
            Err(ConvertError::Malformed(text))
        };
        assert_eq!(told(|| Ok(())), Ok(()));
        assert_eq!(told(|| panic!("a text")), said("a text"));
        let made = told(|| {
            let n = core::hint::black_box(7);
            panic!("put together of {n}")
        });
        assert_eq!(made, said("put together of 7"));
    }
}
