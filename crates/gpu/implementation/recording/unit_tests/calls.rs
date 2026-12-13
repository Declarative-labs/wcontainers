//! The call stream's shaders: two are the same call argument exactly when their content keys, entry
//! points and stages are, whatever modules they hold, and each shows as its stage and entry point;
//! a recorder shows how many calls it holds.

use crate::recorder::full;
use crate::stream::Shader;
use std::rc::Rc;
use wcontainers_gpu::Gpu;
use wcontainers_gpu::shader::{ShaderModule, ShaderStage};

const PROGRAMS: &str = "
@vertex fn a() -> @builtin(position) vec4<f32> { return vec4<f32>(0.0); }
@vertex fn b() -> @builtin(position) vec4<f32> { return vec4<f32>(1.0); }
@fragment fn c() -> @location(0) vec4<f32> { return vec4<f32>(0.0); }
";

/// A shader of `entry` and `stage` with content key `key`, from a module of `source`.
fn shader(source: &str, entry: &str, stage: ShaderStage, key: u8) -> Shader {
    let module = naga::front::wgsl::parse_str(source).unwrap();
    let info = naga::valid::Validator::new(
        naga::valid::ValidationFlags::all(),
        naga::valid::Capabilities::empty(),
    )
    .validate(&module)
    .unwrap();
    Shader(Rc::new(ShaderModule {
        module,
        info,
        entry_point: entry.into(),
        stage,
        key: [key; 32],
    }))
}

#[test]
fn shaders_are_equal_exactly_when_key_entry_point_and_stage_are() {
    let first = shader(PROGRAMS, "a", ShaderStage::Vertex, 1);
    let other_module = shader(
        "@vertex fn a() -> @builtin(position) vec4<f32> { return vec4<f32>(2.0); }",
        "a",
        ShaderStage::Vertex,
        1,
    );
    let cases = [
        (other_module, true),
        (shader(PROGRAMS, "a", ShaderStage::Vertex, 2), false),
        (shader(PROGRAMS, "b", ShaderStage::Vertex, 1), false),
        (shader(PROGRAMS, "a", ShaderStage::Fragment, 1), false),
    ];
    for (other, equal) in cases {
        assert_eq!(first == other, equal, "{other:?}");
    }
}

#[test]
fn a_shader_shows_its_stage_and_entry_point() {
    assert_eq!(
        format!("{:?}", shader(PROGRAMS, "c", ShaderStage::Fragment, 0)),
        "Shader(Fragment c)"
    );
}

#[test]
fn a_recorder_shows_how_many_calls_it_holds() {
    let mut r = full();
    assert_eq!(format!("{r:?}"), "Recorder (0 calls)");
    r.submit();
    assert_eq!(format!("{r:?}"), "Recorder (1 calls)");
}
