//! A rewrite that cannot be made is refused by its own name, before anything is changed for it: a texture or a sampler a
//! function is given, a kind of texture or of value the rewrite does not know.

use super::*;
use crate::refusal;
use wcontainers_gpu::reflect::ViewComponent;

/// What refuses `wgsl` as `variant`: the name of what is not carried out.
fn name_of(
    stage: ShaderStage,
    variant: &VariantKey,
    pairs: &[(u32, u32)],
    wgsl: &str,
) -> Option<&'static str> {
    match program(stage, pairs, wgsl).refused(variant) {
        None => None,
        Some(ConvertError::Unsupported(name)) => Some(name),
        Some(other) => panic!("{other:?}"),
    }
}

/// Each rewrite of a texture's or a sampler's uses needs the one a program names, which a function given it does not say;
/// the same use of the global itself is rewritten.
#[test]
fn a_texture_or_sampler_given_to_a_function_is_refused_by_name() {
    let sampled = VariantKey {
        lod_bias: 1,
        ..Default::default()
    };
    let clamped = VariantKey {
        min_lod_clamped: 1,
        ..Default::default()
    };
    let told = flags(VariantFlags::TEXTURE_INFO);
    let bordered = VariantKey {
        border_in_shader: 1,
        ..Default::default()
    };
    // The use, by its texture and its sampler as the function has them.
    let sample = "textureSampleLevel(%t, %s, vec2<f32>(0.5), 0.0)";
    let load = "textureLoad(%t, vec2<i32>(0), 0)";
    let size = "vec4<f32>(f32(textureNumLevels(%t)))";
    for (variant, used, given, name) in [
        (&sampled, sample, "s: sampler", refusal::SAMPLER_ARGUMENT),
        (
            &sampled,
            sample,
            "t: texture_2d<f32>",
            refusal::TEXTURE_ARGUMENT,
        ),
        (
            &clamped,
            load,
            "t: texture_2d<f32>",
            refusal::TEXTURE_ARGUMENT,
        ),
        (&told, size, "t: texture_2d<f32>", refusal::TEXTURE_ARGUMENT),
        (
            &bordered,
            sample,
            "t: texture_2d<f32>",
            refusal::TEXTURE_ARGUMENT,
        ),
    ] {
        let own = given.starts_with('t');
        for as_argument in [false, true] {
            let (texture, sampler) = match (as_argument, own) {
                (true, true) => ("t", "bound_s"),
                (true, false) => ("bound_t", "s"),
                _ => ("bound_t", "bound_s"),
            };
            let used = used.replace("%t", texture).replace("%s", sampler);
            let (declared, passed) = match as_argument {
                true => (given, if own { "bound_t" } else { "bound_s" }),
                false => ("unused: u32", "0u"),
            };
            let wgsl = alloc::format!(
                "@group(0) @binding(16) var bound_s: sampler;
                 @group(0) @binding(32) var bound_t: texture_2d<f32>;
                 fn take({declared}) -> vec4<f32> {{ return {used}; }}
                 @fragment fn main() -> @location(0) vec4<f32> {{ return take({passed}); }}"
            );
            let refused = name_of(ShaderStage::Fragment, variant, &[(0, 0)], &wgsl);
            assert_eq!(refused, as_argument.then_some(name), "{wgsl}");
        }
    }
}

/// A texture filtered in the program is one of floats, of two dimensions or three.
#[test]
fn a_texture_the_program_does_not_filter_is_refused_by_name() {
    let filtered = VariantKey {
        filter_in_shader: 1,
        ..Default::default()
    };
    for (kind, sample, name) in [
        (
            "texture_2d<f32>",
            "textureSample(t, s, vec2<f32>(0.5))",
            None,
        ),
        (
            "texture_1d<f32>",
            "textureSample(t, s, 0.5)",
            Some(refusal::FILTER_IN_SHADER_DIMENSION),
        ),
        (
            "texture_cube<f32>",
            "textureSample(t, s, vec3<f32>(0.5))",
            Some(refusal::FILTER_IN_SHADER_ON_CUBE),
        ),
        (
            "texture_2d<u32>",
            "vec4<f32>(textureGather(0, t, s, vec2<f32>(0.5)))",
            Some(refusal::FILTER_IN_SHADER_ON_INTEGER),
        ),
    ] {
        let wgsl = alloc::format!(
            "@group(0) @binding(16) var s: sampler;
             @group(0) @binding(32) var t: {kind};
             @fragment fn main() -> @location(0) vec4<f32> {{ return {sample}; }}"
        );
        assert_eq!(
            name_of(ShaderStage::Fragment, &filtered, &[(0, 0)], &wgsl),
            name,
            "{wgsl}"
        );
    }
}

/// A program of a stage the interface has not is refused by the stage's name, one of a stage it has is made.
#[test]
fn a_program_of_no_stage_of_the_interface_is_refused_by_name() {
    use naga::ShaderStage as Of;
    for (stage, name) in [
        (Of::Compute, None),
        (Of::Task, Some(refusal::STAGE)),
        (Of::Mesh, Some(refusal::STAGE)),
    ] {
        let made = program(
            ShaderStage::Compute,
            &[],
            "@compute @workgroup_size(1) fn main() {}",
        );
        let mut module = made.module;
        module.entry_points[0].stage = stage;
        module.entry_points[0].name = crate::ENTRY_POINT.into();
        let key = [0; crate::cache::KEY_BYTES];
        let got = match crate::rewrite(module, made.reflection, &VariantKey::default(), &key) {
            Ok(_) => None,
            Err(ConvertError::Unsupported(name)) => Some(name),
            Err(other) => panic!("{other:?}"),
        };
        assert_eq!(got, name, "{stage:?}");
    }
}

/// A texture held decoded is one of floats of one sample, whose texels the program then decodes.
#[test]
fn a_texture_decoded_from_what_is_no_float_is_refused_by_name() {
    let decoded = VariantKey {
        decoded: alloc::vec![(0, Format::Rgba8Unorm)],
        ..Default::default()
    };
    for (kind, name) in [
        ("texture_2d<f32>", None),
        ("texture_2d<u32>", Some(refusal::DECODED_TEXTURE)),
        (
            "texture_multisampled_2d<f32>",
            Some(refusal::DECODED_TEXTURE),
        ),
    ] {
        let wgsl = alloc::format!(
            "@group(0) @binding(32) var t: {kind};
             @fragment fn main() -> @location(0) vec4<f32> {{ return vec4<f32>(textureLoad(t, vec2<i32>(0), 0)); }}"
        );
        assert_eq!(
            name_of(ShaderStage::Fragment, &decoded, &[], &wgsl),
            name,
            "{wgsl}"
        );
    }
}

/// A target written by the program is one of colour, of values the program writes as numbers; and an input read by the program
/// is a number or a vector.
#[test]
fn a_value_the_program_does_not_write_or_read_is_refused_by_name() {
    let target = |format| VariantKey {
        targets_in_shader: alloc::vec![wcontainers_gpu::reflect::TargetInShader {
            target: 0,
            format,
            combine: false,
        }],
        ..Default::default()
    };
    let writes =
        |ty: &str| alloc::format!("@fragment fn main() -> @location(0) {ty} {{ return {ty}(); }}");
    for (variant, ty, name) in [
        (target(Format::Rgba8Uint), "vec4<f32>", None),
        (
            target(Format::Depth32Float),
            "vec4<f32>",
            Some(refusal::TARGETS_IN_SHADER),
        ),
        (
            target(Format::Rgba8Uint),
            "array<f32, 2>",
            Some(refusal::TARGETS_IN_SHADER),
        ),
    ] {
        let wgsl = writes(ty);
        assert_eq!(
            name_of(ShaderStage::Fragment, &variant, &[], &wgsl),
            name,
            "{wgsl} {variant:?}"
        );
    }
    let pulled = VariantKey {
        pulled: alloc::vec![(0, wcontainers_gpu::state::VertexFormat::Float32x2)],
        ..Default::default()
    };
    for (ty, name) in [
        ("vec2<f32>", None),
        ("f32", None),
        ("array<f32, 2>", Some(refusal::PULLED_INPUT_TYPE)),
    ] {
        let wgsl = alloc::format!(
            "@vertex fn main(@location(0) at: {ty}, @builtin(vertex_index) v: u32, @builtin(instance_index) i: u32)
                 -> @builtin(position) vec4<f32> {{ let held = at; return vec4<f32>(); }}"
        );
        assert_eq!(
            name_of(ShaderStage::Vertex, &pulled, &[], &wgsl),
            name,
            "{wgsl}"
        );
    }
}

/// A view of rearranged channels is of a texture a program loads or samples, not of a storage one.
#[test]
fn a_storage_texture_is_not_rearranged() {
    let swizzled = VariantKey {
        swizzled: alloc::vec![(
            0,
            [
                ViewComponent::B,
                ViewComponent::G,
                ViewComponent::R,
                ViewComponent::A
            ]
        )],
        ..Default::default()
    };
    for (kind, load, name) in [
        ("texture_2d<f32>", "textureLoad(t, vec2<i32>(0), 0)", None),
        (
            "texture_storage_2d<rgba8unorm, read>",
            "textureLoad(t, vec2<i32>(0))",
            Some(refusal::SWIZZLED_DEPTH),
        ),
    ] {
        let wgsl = alloc::format!(
            "@group(0) @binding(32) var t: {kind};
             @fragment fn main() -> @location(0) vec4<f32> {{ return {load}; }}"
        );
        assert_eq!(
            name_of(ShaderStage::Fragment, &swizzled, &[], &wgsl),
            name,
            "{wgsl}"
        );
    }
}

/// A store into a view of alpha alone is of the texture a program names.
#[test]
fn a_store_through_a_function_given_the_texture_is_refused_by_name() {
    let stored = VariantKey {
        storage_formats: alloc::vec![(0, Format::A8Unorm)],
        ..Default::default()
    };
    let ty = "texture_storage_2d<rgba8unorm, write>";
    for (declared, image, passed, name) in [
        ("unused: u32", "a", "0u", None),
        ("given: TY", "given", "a", Some(refusal::TEXTURE_ARGUMENT)),
    ] {
        let wgsl = alloc::format!(
            "@group(0) @binding(160) var a: {ty};
             fn put({}) {{ textureStore({image}, vec2<i32>(1), vec4<f32>(0.5)); }}
             @compute @workgroup_size(1) fn main() {{ put({passed}); }}",
            declared.replace("TY", ty)
        );
        assert_eq!(
            name_of(ShaderStage::Compute, &stored, &[], &wgsl),
            name,
            "{wgsl}"
        );
    }
}
