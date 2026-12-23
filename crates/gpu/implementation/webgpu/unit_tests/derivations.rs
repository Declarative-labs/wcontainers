//! What the back end derives from what wgpu reports, stated for reports handed to it.
//!
//! The uses each format is declared to take from its usages and feature flags (WebGPU's "Texture Format
//! Capabilities", https://www.w3.org/TR/webgpu/, section 26.1, and the back end's resolve by a draw), and which
//! adapters it takes.

use crate::{
    LAVAPIPE_DRIVER, WebGpuConfig, adapter_refusal, format_uses, timestamps_in_nanoseconds,
};
use wcontainers_gpu::{caps::FormatUse, format::Format};
use wgpu::{TextureFormat as T, TextureFormatFeatureFlags as F, TextureUsages as U};

fn all_usages() -> U {
    U::TEXTURE_BINDING | U::RENDER_ATTACHMENT | U::COPY_SRC | U::COPY_DST | U::STORAGE_BINDING
}

/// A colour format takes its uses from its usages and flags.
///
/// A colour format with every usage and flag takes every use, resolved by WebGPU; without
/// WebGPU's resolve but drawn multisampled and sampled, a float format is resolved by a draw; a
/// usage or a sample count missing takes that draw away.
#[test]
fn colour_formats_take_their_uses_from_usages_and_flags() {
    let every = F::FILTERABLE
        | F::BLENDABLE
        | F::MULTISAMPLE_RESOLVE
        | F::MULTISAMPLE_X4
        | F::STORAGE_READ_ONLY
        | F::STORAGE_WRITE_ONLY;
    let full = FormatUse::SAMPLE
        | FormatUse::FILTER
        | FormatUse::RENDER
        | FormatUse::BLEND
        | FormatUse::RESOLVE
        | FormatUse::STORAGE_READ
        | FormatUse::STORAGE_WRITE
        | FormatUse::COPY_OUT
        | FormatUse::PRESENT;
    let rgba = |u, flags| format_uses(Format::Rgba8Unorm, T::Rgba8Unorm, u, flags);
    assert_eq!(rgba(all_usages(), every), (full, false));
    // Resolved by a draw where WebGPU does not resolve it.
    let unresolved = every - F::MULTISAMPLE_RESOLVE;
    assert_eq!(rgba(all_usages(), unresolved), (full, true));
    // Not sampled: no draw can resolve it.
    assert_eq!(
        rgba(all_usages() - U::TEXTURE_BINDING, unresolved),
        (full - FormatUse::SAMPLE - FormatUse::RESOLVE, false)
    );
    // Not drawn into: neither route resolves it, though the flags say it resolves.
    let not_drawn = full - FormatUse::RENDER - FormatUse::BLEND - FormatUse::RESOLVE;
    assert_eq!(
        rgba(all_usages() - U::RENDER_ATTACHMENT, every),
        (not_drawn, false)
    );
    assert_eq!(
        rgba(all_usages() - U::RENDER_ATTACHMENT, unresolved),
        (not_drawn, false)
    );
    // Never multisampled: no resolve.
    assert_eq!(
        rgba(all_usages(), unresolved - F::MULTISAMPLE_X4),
        (full - FormatUse::RESOLVE, false)
    );
    // Not blendable, filterable or stored into, and not copied out.
    assert_eq!(
        rgba(
            all_usages() - U::COPY_SRC,
            F::MULTISAMPLE_RESOLVE | F::MULTISAMPLE_X4
        ),
        (
            FormatUse::SAMPLE | FormatUse::RENDER | FormatUse::RESOLVE | FormatUse::PRESENT,
            false
        )
    );
    // Integers are never averaged, so never resolved; r32uint is not presented.
    assert_eq!(
        format_uses(Format::R32Uint, T::R32Uint, all_usages(), every),
        (full - FormatUse::RESOLVE - FormatUse::PRESENT, false)
    );
}

/// A canvas is configured only in `bgra8unorm`, `rgba8unorm` and `rgba16float` (WebGPU, "Canvas
/// Rendering": the supported context formats of `GPUCanvasContext.configure()`): those three
/// formats, and no other, are presented, whatever their usages and flags.
#[test]
fn only_the_three_canvas_formats_are_presented() {
    let flags = F::all();
    let canvas = [Format::Bgra8Unorm, Format::Rgba8Unorm, Format::Rgba16Float];
    for format in (0..wcontainers_gpu::format::FORMAT_COUNT).map(crate::format_at) {
        let raw = crate::convert::texture_format(format).unwrap_or(T::Rgba8Unorm);
        for usages in [all_usages(), U::empty()] {
            let (uses, _) = format_uses(format, raw, usages, flags);
            assert_eq!(
                uses.contains(FormatUse::PRESENT),
                canvas.contains(&format),
                "{format:?} with {usages:?}"
            );
        }
    }
}

/// A depth format takes depth uses only.
///
/// A depth format is drawn into as depth, never as colour: never filtered, blended or resolved,
/// whatever the flags; and only where it may be a render attachment.
#[test]
fn depth_formats_take_depth_uses_only() {
    let every = F::FILTERABLE | F::BLENDABLE | F::MULTISAMPLE_RESOLVE | F::MULTISAMPLE_X4;
    let depth = |u| format_uses(Format::Depth32Float, T::Depth32Float, u, every);
    assert_eq!(
        depth(U::TEXTURE_BINDING | U::RENDER_ATTACHMENT | U::COPY_SRC),
        (
            FormatUse::SAMPLE | FormatUse::DEPTH_STENCIL | FormatUse::COPY_OUT,
            false
        )
    );
    assert_eq!(
        depth(U::TEXTURE_BINDING | U::COPY_SRC),
        (FormatUse::SAMPLE | FormatUse::COPY_OUT, false)
    );
    // Drawn multisampled and sampled with no resolve of WebGPU's, where a float colour format is
    // resolved by a draw: no depth or stencil format is (WebGPU samples them as depth or
    // integers, never as floats, so none averages).
    let mut depth_formats = 0;
    for i in 0..wcontainers_gpu::format::FORMAT_COUNT {
        let format = crate::format_at(i);
        if !wcontainers_gpu::format::FORMAT_FACTS[i].depth_stencil {
            continue;
        }
        let raw = crate::convert::texture_format(format).expect("a depth format is held");
        depth_formats += 1;
        assert!(
            !format_uses(format, raw, all_usages(), F::MULTISAMPLE_X4).1,
            "{format:?} resolved by a draw"
        );
    }
    assert_eq!(depth_formats, 6, "depth and stencil formats");
}

fn info(name: &str, device_type: wgpu::DeviceType, backend: wgpu::Backend) -> wgpu::AdapterInfo {
    wgpu::AdapterInfo {
        name: name.into(),
        ..wgpu::AdapterInfo::new(device_type, backend)
    }
}

fn config(software: bool, lavapipe: bool) -> WebGpuConfig {
    WebGpuConfig {
        backends: wgpu::Backends::all(),
        lavapipe,
        software,
        required: wgpu::Features::empty(),
        without: wgpu::Features::empty(),
    }
}

/// Adapters are taken by their kind and the config.
///
/// A GPU is taken unless a software adapter was asked for; a software adapter is taken where one
/// was asked for, or where lavapipe is allowed, it is Vulkan's lavapipe and the loader names it.
#[test]
fn adapters_are_taken_by_kind_and_config() {
    use wgpu::{Backend::*, DeviceType::*};
    let named = format!("{LAVAPIPE_DRIVER} (LLVM 21.1.8, 128 bits)");
    let lavapipe = info(&named, Cpu, Vulkan);
    let gpu = info("a GPU", DiscreteGpu, Vulkan);
    let taken = |c: &WebGpuConfig, i: &wgpu::AdapterInfo, named: bool| {
        adapter_refusal(c, i, named).is_none()
    };
    // A GPU: taken unless software was asked for.
    assert!(taken(&config(false, false), &gpu, false));
    assert!(taken(&config(false, true), &gpu, false));
    assert!(!taken(&config(true, false), &gpu, true));
    // Software asked for: any software adapter.
    assert!(taken(&config(true, false), &lavapipe, false));
    assert!(taken(
        &config(true, false),
        &info("SwiftShader", Cpu, Vulkan),
        false
    ));
    // Lavapipe allowed: only Vulkan's lavapipe the loader names.
    assert!(taken(&config(false, true), &lavapipe, true));
    assert!(!taken(&config(false, true), &lavapipe, false));
    assert!(!taken(&config(false, false), &lavapipe, true));
    assert!(!taken(
        &config(false, true),
        &info(LAVAPIPE_DRIVER, Cpu, Gl),
        true
    ));
    assert!(!taken(
        &config(false, true),
        &info("SwiftShader", Cpu, Vulkan),
        true
    ));
}

/// TIMESTAMPS is declared only where timestamps resolve in nanoseconds: the device has timestamp
/// queries and its period is exactly one nanosecond a tick.
#[test]
fn timestamps_are_declared_only_in_nanoseconds() {
    let q = wgpu::Features::TIMESTAMP_QUERY;
    for (features, period, declared) in [
        (q, 1.0, true),
        (q, 0.5, false),
        (q, 83.333, false),
        (wgpu::Features::empty(), 1.0, false),
        (wgpu::Features::TEXTURE_COMPRESSION_BC, 1.0, false),
    ] {
        assert_eq!(
            timestamps_in_nanoseconds(features, period),
            declared,
            "{features:?} {period}"
        );
    }
}
