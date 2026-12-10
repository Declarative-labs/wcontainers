//! The shared suite again on a recorder that declares almost no optional feature, and no blending of
//! 32-bit float formats (WebGPU's optional `float32-blendable`).
//!
//! It keeps one of each pair a device must have one of (the last provoking vertex and clip depth from zero to one),
//! so each test takes its course for a device without the others and each call that needs one is refused.

use wcontainers_gpu::caps::{Features, FormatUse};
use wcontainers_gpu::format::Format;
use wcontainers_gpu::{Gpu, StandaloneGpu};
use wcontainers_gpu_recording::{Recorder, RecorderConfig};

/// A recorder declaring every format it holds, none of the 32-bit float formats blended, and, of the optional
/// features, only the last provoking vertex and clip depth from zero to one.
fn without_features() -> Recorder {
    let full = <Recorder as StandaloneGpu>::new(RecorderConfig { caps: None })
        .expect("a recorder never fails to open");
    let mut caps = full.caps().clone();
    caps.features = Features::PROVOKING_VERTEX_LAST | Features::CLIP_DEPTH_ZERO_ONE;
    for format in [Format::R32Float, Format::Rg32Float, Format::Rgba32Float] {
        caps.formats.uses[format as usize].remove(FormatUse::BLEND);
    }
    <Recorder as StandaloneGpu>::new(RecorderConfig { caps: Some(caps) })
        .expect("a recorder never fails to open")
}

wcontainers_gpu_conformance::tests!(without_features(); StandaloneGpu: yes);

/// The suite takes the route of a device without 32-bit float blending here only (occlusion sums in
/// 16-bit floats, whose bound a few thousand draws reach): none of the three formats is blendable.
#[test]
fn no_32_bit_float_format_is_blended() {
    let b = without_features();
    for format in [Format::R32Float, Format::Rg32Float, Format::Rgba32Float] {
        let uses = b.caps().formats.uses[format as usize];
        assert!(!uses.contains(FormatUse::BLEND), "{format:?}");
    }
}
