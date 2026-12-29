//! The capability list: what WebGL 2 and the context's extensions give, as far as this back end
//! serves it. A feature WebGL 2 has whose route is not built yet is declared absent until it is.

use std::collections::BTreeSet;
use wcontainers_gpu::{
    caps::AdapterInfo, caps::Caps, caps::Features, caps::FormatCaps, caps::FormatUse, caps::Limits,
    format::FORMAT_COUNT, format::FORMAT_FACTS, format::Format, format::FormatKind,
    resource::TextureDesc,
};

use crate::format::{self, FormatExtensions};
use crate::platform;
use wcontainers_opengl_es::OpenGlEs;
use wcontainers_opengl_es::constants as gles;

/// The format at index `i` of [`FormatCaps`] (its number, which serde's derive reads as the variant's
/// position).
pub(crate) fn format_at(i: usize) -> Format {
    use serde::Deserialize;
    use serde::de::value::{Error, U32Deserializer};
    Format::deserialize(U32Deserializer::<Error>::new(i as u32))
        .expect("every index below FORMAT_COUNT is a format")
}

/// Whether a renderer draws on the CPU: WebGL names the GPU only in its renderer string, and the software renderers say so in it.
fn software(renderer: &str) -> bool {
    ["SwiftShader", "llvmpipe", "Microsoft Basic Render Driver"]
        .iter()
        .any(|name| renderer.contains(name))
}

pub(crate) fn caps(
    gl: &impl OpenGlEs,
    unusable_uniform_blocks: u32,
    ext: &BTreeSet<&'static str>,
    renderer: &str,
) -> Caps {
    let get = |name| platform::integer(gl, name) as u32;
    // FRACTIONAL_DEPTH_BIAS is not among these: polygonOffset takes float units, but GL may round them, so the back end's probe
    // sets it.
    let mut features = [
        Features::READ_BACK_NOW,
        // GL's provoking vertex is the last; its rule for every topology is Direct3D 9's and OpenGL's.
        Features::PROVOKING_VERTEX_LAST,
        // TRIANGLE_FAN and LINE_LOOP are WebGL 2 topologies.
        Features::FAN_AND_LOOP,
        // GL's own clip depth; with EXT_clip_control set per raster block.
        Features::CLIP_DEPTH_MINUS_ONE,
        Features::INDEX_U8,
        // Transform feedback is GLES 3.0 core.
        Features::TRANSFORM_FEEDBACK,
        // vertexAttribDivisor takes any rate.
        Features::INSTANCE_STEP_RATE,
        // gl_PointSize, up to ALIASED_POINT_SIZE_RANGE; programs that write none draw 1.
        Features::POINT_SIZE,
        Features::BLEND_CONSTANT_ALPHA,
    ]
    .into_iter()
    .collect::<Features>();
    features.set(
        Features::CLIP_DEPTH_ZERO_ONE,
        ext.contains("EXT_clip_control"),
    );
    features.set(
        Features::PROVOKING_VERTEX_FIRST,
        ext.contains("WEBGL_provoking_vertex"),
    );
    features.set(
        Features::BLOCK_COMPRESSION,
        [
            "WEBGL_compressed_texture_s3tc",
            "WEBGL_compressed_texture_s3tc_srgb",
            "EXT_texture_compression_rgtc",
            "EXT_texture_compression_bptc",
        ]
        .iter()
        .all(|e| ext.contains(e)),
    );
    for (name, feature) in [
        ("OES_draw_buffers_indexed", Features::INDEPENDENT_BLEND),
        ("WEBGL_blend_func_extended", Features::DUAL_SOURCE_BLEND),
        // Lines only; WebGL has no point filling.
        ("WEBGL_polygon_mode", Features::POLYGON_MODE),
        ("EXT_depth_clamp", Features::DEPTH_CLAMP),
        ("EXT_polygon_offset_clamp", Features::DEPTH_BIAS_CLAMP),
        ("EXT_texture_mirror_clamp_to_edge", Features::MIRROR_ONCE),
    ] {
        features.set(feature, ext.contains(name));
    }
    // Programs run per sample where they read the sample number, and read and write the mask.
    features.set(
        Features::SAMPLE_SHADING,
        ext.contains(crate::platform::SAMPLE_VARIABLES)
            && ext.contains(crate::platform::MULTISAMPLE_INTERPOLATION),
    );
    // CLIP_DISTANCE and CULL_DISTANCE stay absent although WEBGL_clip_cull_distance is there: with
    // the distances written and enabled, Chrome on the RTX 3080 clipped nothing (not found why).
    let anisotropic = ext.contains("EXT_texture_filter_anisotropic");
    let units_vertex = get(gles::MAX_VERTEX_TEXTURE_IMAGE_UNITS);
    let units_fragment = get(gles::MAX_TEXTURE_IMAGE_UNITS);
    let blocks = get(gles::MAX_VERTEX_UNIFORM_BLOCKS).min(get(gles::MAX_FRAGMENT_UNIFORM_BLOCKS))
        - unusable_uniform_blocks;
    let targets = get(gles::MAX_DRAW_BUFFERS).min(get(gles::MAX_COLOR_ATTACHMENTS));
    let uniform_alignment = get(gles::UNIFORM_BUFFER_OFFSET_ALIGNMENT);
    let limits = Limits {
        max_texture_2d: get(gles::MAX_TEXTURE_SIZE),
        max_texture_cube: get(gles::MAX_CUBE_MAP_TEXTURE_SIZE),
        max_texture_3d: get(gles::MAX_3D_TEXTURE_SIZE),
        max_texture_layers: get(gles::MAX_ARRAY_TEXTURE_LAYERS),
        // WebGL 2 implementations take buffer sizes up to the largest 32-bit signed number.
        max_buffer_size: i32::MAX as u64,
        max_uniform_buffer_size: get(gles::MAX_UNIFORM_BLOCK_SIZE),
        max_storage_buffer_size: 0,
        uniform_buffers_per_stage: blocks,
        textures_per_stage: units_vertex.min(units_fragment),
        // Combined samplers: one unit per texture and sampler pair.
        samplers_per_stage: units_vertex.min(units_fragment),
        storage_buffers_per_stage: 0,
        storage_textures_per_stage: 0,
        vertex_streams: get(gles::MAX_VERTEX_ATTRIBS),
        vertex_attributes: get(gles::MAX_VERTEX_ATTRIBS),
        // WebGL's vertexAttribPointer takes strides up to 255.
        max_vertex_stride: 255,
        color_targets: targets,
        color_bytes_per_sample: targets * 16,
        inter_stage_slots: get(gles::MAX_VARYING_VECTORS),
        min_uniform_offset_alignment: uniform_alignment,
        min_storage_offset_alignment: uniform_alignment,
        buffer_copy_alignment: 1,
        // Immediates are plain uniforms: Direct3D 12's largest root signature (64 words) fits in 16
        // of the 224 uniform vectors WebGL 2 gives a stage at least.
        immediate_bytes: 256,
        compute_workgroup_storage: 0,
        compute_invocations: 0,
        compute_size: [0; 3],
        max_dispatch: 0,
        max_point_size: {
            let mut range = [1.0; 2];
            gl.get_floatv(gles::ALIASED_POINT_SIZE_RANGE, &mut range);
            range[1]
        },
        // Lines are drawn 1 wide (WIDE_LINES is absent), whatever range GL has.
        max_line_width: 1.0,
        max_anisotropy: if anisotropic {
            platform::float(gl, gles::MAX_TEXTURE_MAX_ANISOTROPY_EXT) as u16
        } else {
            1
        },
        capture_buffers: get(gles::MAX_TRANSFORM_FEEDBACK_SEPARATE_ATTRIBS),
        capture_components: get(gles::MAX_TRANSFORM_FEEDBACK_INTERLEAVED_COMPONENTS),
    };
    let format_ext = FormatExtensions::found(ext);
    let mut formats = FormatCaps {
        uses: [FormatUse::empty(); FORMAT_COUNT],
        samples: [0; FORMAT_COUNT],
    };
    let each = formats.uses.iter_mut().zip(&mut formats.samples);
    for (i, (uses, samples)) in each.enumerate() {
        let format = format_at(i);
        *uses = format::uses(format, format_ext);
        if uses.is_empty() {
            continue;
        }
        *samples = 1;
        let targets = FormatUse::RENDER.union(FormatUse::DEPTH_STENCIL);
        // WebGL's getInternalformatParameter refuses the signed normalised formats even with
        // EXT_render_snorm, so they take one sample.
        let snorm = format::Class::Norm { render: false };
        if let (true, Some(g)) = (
            uses.intersects(targets),
            format::gl_format(format).filter(|g| g.class != snorm),
        ) {
            *samples |= sample_bits(platform::sample_counts(gl, g.internal));
            // Blits average the samples of colour formats that are not integers.
            if resolves(*samples, FORMAT_FACTS[format as usize].kind) {
                *uses |= FormatUse::RESOLVE;
            }
        }
    }
    Caps {
        adapter: AdapterInfo {
            name: renderer.into(),
            vendor: 0,
            device: 0,
            software: software(renderer),
        },
        features,
        limits,
        formats,
    }
}

/// The sample counts GL names for a format as the interface's bits (the bit of value n for n
/// samples): the powers of two from 2 to 128 among them, as GL may also name others. Every power
/// of two from 2 that fits a byte is at most 128.
fn sample_bits(counts: Vec<i32>) -> u8 {
    counts
        .into_iter()
        .filter_map(|c| u8::try_from(c).ok())
        .filter(|c| *c >= 2 && c.is_power_of_two())
        .fold(0, |bits, c| bits | c)
}

/// Whether a format of `kind` drawn with the sample counts `samples` (as bits) is resolved: where it
/// is drawn with several samples and holds no integers (WebGPU's rule).
fn resolves(samples: u8, kind: FormatKind) -> bool {
    TextureDesc::multisampled(samples.into()) && kind == FormatKind::Float
}

#[cfg(test)]
mod tests {
    use wcontainers_gpu::format::FormatKind;

    /// Several samples of a float format resolve; one sample, or integers, do not.
    #[test]
    fn multisampled_float_formats_alone_resolve() {
        assert!(super::resolves(1 | 4, FormatKind::Float));
        assert!(super::resolves(2, FormatKind::Float));
        assert!(!super::resolves(1, FormatKind::Float));
        assert!(!super::resolves(1 | 4, FormatKind::Uint));
        assert!(!super::resolves(1 | 4, FormatKind::Sint));
    }

    /// Only the powers of two from 2 to 128 become bits: one sample, three, six, 256 and a
    /// negative count are dropped, and a count named twice is one bit. Counts past a byte name no
    /// bit, whatever their low byte: 260 and -252 (low byte 4) and 512 (low byte 0) give none.
    #[test]
    fn sample_bits_take_the_powers_of_two_from_2_to_128() {
        assert_eq!(
            super::sample_bits(vec![1, 2, 3, 4, 4, 6, 8, 128, 256, -4]),
            2 | 4 | 8 | 128
        );
        assert_eq!(super::sample_bits(vec![260, -252, 512]), 0);
    }

    /// The limits a context gives are GL's own less what the back end keeps: the uniform blocks
    /// both stages take less those the caller says a stage cannot use, and 16 bytes a sample in
    /// every colour target at once (the widest colour format, four 32-bit channels).
    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn the_limits_are_the_contexts_less_what_the_back_end_keeps() {
        use wcontainers_opengl_es::OpenGlEs;
        use wcontainers_opengl_es::constants as gles;
        let library = crate::platform::library(None).expect("the system's EGL library");
        let (gl, _held) =
            crate::platform::context::<_, wcontainers_opengl_es_direct::OpenGlEsContext>(library)
                .expect("an OpenGL ES 3.0 context");
        let get = |name| {
            let mut value = [0];
            gl.get_integerv(name, &mut value);
            u32::try_from(value[0]).unwrap()
        };
        let kept = 2;
        let caps = super::caps(&gl, kept, &std::collections::BTreeSet::new(), "");
        let blocks =
            get(gles::MAX_VERTEX_UNIFORM_BLOCKS).min(get(gles::MAX_FRAGMENT_UNIFORM_BLOCKS));
        let targets = get(gles::MAX_DRAW_BUFFERS).min(get(gles::MAX_COLOR_ATTACHMENTS));
        assert_eq!(caps.limits.uniform_buffers_per_stage, blocks - kept);
        assert_eq!(caps.limits.color_targets, targets);
        assert_eq!(caps.limits.color_bytes_per_sample, targets * 16);
    }

    /// Each renderer that draws on the CPU is known by its name, wherever that is in what the browser tells.
    #[test]
    fn each_software_renderer_is_known() {
        for (renderer, drawn_by_the_cpu) in [
            (
                "ANGLE (Google, Vulkan 1.3.0 (SwiftShader Device (Subzero) (0x0000C0DE)), SwiftShader driver)",
                true,
            ),
            ("llvmpipe (LLVM 20.1.8, 128 bits)", true),
            (
                "ANGLE (Microsoft, Microsoft Basic Render Driver Direct3D11 vs_5_0 ps_5_0)",
                true,
            ),
            (
                "ANGLE (NVIDIA, NVIDIA GeForce RTX 3080 Direct3D11 vs_5_0 ps_5_0, D3D11)",
                false,
            ),
            ("Adreno (TM) 740", false),
        ] {
            assert_eq!(super::software(renderer), drawn_by_the_cpu, "{renderer}");
        }
    }
}
