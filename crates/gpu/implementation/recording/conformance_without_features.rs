//! The shared suite again on a recorder that declares almost no optional feature.
//!
//! It keeps one of each pair a device must have one of (the last provoking vertex and clip depth from zero to one),
//! so each test takes its course for a device without the others and each call that needs one is refused.

use wcontainers_gpu::caps::Features;
use wcontainers_gpu::{Gpu, StandaloneGpu};
use wcontainers_gpu_recording::{Recorder, RecorderConfig};

/// A recorder declaring every format it holds and, of the optional features, only the last provoking vertex and
/// clip depth from zero to one.
fn without_features() -> Recorder {
    let full = <Recorder as StandaloneGpu>::new(RecorderConfig { caps: None })
        .expect("a recorder never fails to open");
    let mut caps = full.caps().clone();
    caps.features = Features::PROVOKING_VERTEX_LAST | Features::CLIP_DEPTH_ZERO_ONE;
    <Recorder as StandaloneGpu>::new(RecorderConfig { caps: Some(caps) })
        .expect("a recorder never fails to open")
}

wcontainers_gpu_conformance::tests!(without_features(); StandaloneGpu: yes);
