//! Shaders needing a feature the device lacks are refused, naming it (`GpuError::Absent`).

use wcontainers_gpu::{
    Gpu, StandaloneGpu, caps::Features, error::GpuError, shader::ShaderModule, shader::ShaderStage,
};

type Gl = wcontainers_gpu_webgl::Gl<wcontainers_opengl_es_direct::OpenGlEsContext>;

/// A vertex shader writing two clip distances.
const CLIPPED: &str = "
enable clip_distances;
struct Out { @builtin(position) p: vec4<f32>, @builtin(clip_distances) d: array<f32, 2> }
@vertex fn vs(@location(0) p: vec2<f32>) -> Out {
    return Out(vec4<f32>(p, 0.5, 1.0), array<f32, 2>(p.x, -p.y));
}
";

/// A shader writing clip distances is refused as needing `CLIP_DISTANCE`, which no WebGL device has.
#[test]
fn a_shader_writing_clip_distances_is_refused_as_needing_them() {
    let mut gl = Gl::new(wcontainers_gpu_webgl::GlConfig {
        egl: std::env::var_os("WEBGL_ANGLE_DIR").map(std::path::PathBuf::from),
        off: Vec::new(),
    })
    .expect("an OpenGL ES 3.0 context from the EGL library in WEBGL_ANGLE_DIR, or the system's");
    assert!(!gl.caps().features.contains(Features::CLIP_DISTANCE));
    let module = naga::front::wgsl::parse_str(CLIPPED).expect("parses");
    let info = naga::valid::Validator::new(
        naga::valid::ValidationFlags::all(),
        naga::valid::Capabilities::CLIP_DISTANCES,
    )
    .validate(&module)
    .expect("validates");
    let made = gl.create_shader(&ShaderModule {
        module,
        info,
        entry_point: "vs".into(),
        stage: ShaderStage::Vertex,
        key: [0; 32],
    });
    assert_eq!(made.err(), Some(GpuError::Absent(Features::CLIP_DISTANCE)));
}
