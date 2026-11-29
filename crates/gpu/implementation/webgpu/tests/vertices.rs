//! Vertex formats WebGPU lacks, read through shadow streams (plan 5.7, `VertexFormatConverted`):
//! every one of them, with a float beside it in the same stream, read by points at a stream offset
//! and compared with the values the format means; the shadow is kept while its source is unwritten
//! and made again after a write (tests/scenes/vertices.rs; the same runs in Chrome through
//! web/check).
//!
//! Needs a GPU; `WEBGPU_API` as in unit_tests/scenes.rs. `WEBGPU_SEED` picks the bytes (default
//! 188), `WEBGPU_CASES` how many vertices each format draws (default 64).

use wcontainers_graphics_test::scene;

#[allow(dead_code)]
#[path = "scenes/draw.rs"]
mod draw;

#[path = "scenes/vertices.rs"]
mod vertices;

use wcontainers_gpu_webgpu::WebGpu;

fn device() -> WebGpu {
    let backends = match std::env::var("WEBGPU_API").as_deref() {
        Ok("dx12") => wgpu::Backends::DX12,
        Ok("vulkan") => wgpu::Backends::VULKAN,
        Ok("metal") => wgpu::Backends::METAL,
        _ => wgpu::Backends::PRIMARY,
    };
    pollster::block_on(draw::device(backends))
        .expect("a GPU adapter")
        .0
}

fn env(name: &str, default: u64) -> u64 {
    std::env::var(name)
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(default)
}

#[test]
fn lacking_vertex_formats_are_read_through_shadows() {
    let seed = env("WEBGPU_SEED", 188);
    let n = env("WEBGPU_CASES", 64) as u32;
    println!("seed {seed}, {n} vertices per format");
    vertices::lacking_vertex_formats(&mut device(), seed, n);
}

/// `Bgra8Unorm` vertices, which serve Direct3D's `B8G8R8A8_UNORM` and `B8G8R8X8_UNORM` (X read as
/// written), read as their bytes mean (Direct3D 11's own reading: tests/direct3d.rs).
#[test]
fn bgra_vertices_read_as_they_mean() {
    let seed = env("WEBGPU_SEED", 188);
    let n = env("WEBGPU_CASES", 64) as u32;
    println!(
        "{}",
        vertices::bgra_vertices(&mut device(), seed, n).unwrap()
    );
}

/// A stream converted by two rows of workgroups reads right at its last elements.
#[test]
fn a_stream_past_one_row_of_workgroups_is_converted_to_its_end() {
    let seed = env("WEBGPU_SEED", 188);
    println!(
        "{}",
        vertices::a_stream_past_one_row_of_workgroups(&mut device(), seed).unwrap()
    );
}

/// A draw reaching past a converted stream's last whole element is refused.
#[test]
fn a_draw_past_a_converted_streams_last_whole_element_is_refused() {
    let seed = env("WEBGPU_SEED", 188);
    println!(
        "{}",
        vertices::a_draw_past_a_converted_streams_last_whole_element_is_refused(
            &mut device(),
            seed
        )
        .unwrap()
    );
}
