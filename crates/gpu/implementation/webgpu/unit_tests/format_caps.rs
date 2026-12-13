//! What the back end declares of formats, limits and its adapter.
//!
//! What the back end declares of each format, its limits and its adapter, stated from WebGPU's
//! format table, the adapter's own report and the Vulkan loader's rules.
//!
//! The format table: WebGPU's "Texture Format Capabilities" (https://www.w3.org/TR/webgpu/,
//! section 26.1), on a device made without `texture-adapter-specific-format-features`, so that
//! only what WebGPU guarantees counts, and without the optional features named in each case.
//! Then the back end's own rules on top: converted formats (packed.rs) keep what their held
//! format has of sampling, filtering, copying out and (where drawn into) drawing, blending and
//! resolving; BC formats held decoded keep sampling, filtering and copying out; a float format
//! WebGPU does not resolve is resolved by a draw where it is drawn into multisampled.
//!
//! Needs a GPU; `WEBGPU_API` as in unit_tests/scenes.rs.

use super::draw;

use wcontainers_gpu::{Gpu, caps::FormatUse, format::Format};
use wcontainers_gpu_webgpu::WebGpu;

fn backends() -> wgpu::Backends {
    match std::env::var("WEBGPU_API").as_deref() {
        Ok("dx12") => wgpu::Backends::DX12,
        Ok("vulkan") => wgpu::Backends::VULKAN,
        Ok("metal") => wgpu::Backends::METAL,
        _ => wgpu::Backends::PRIMARY,
    }
}

/// A device with only WebGPU's guaranteed format features.
///
/// The device made without the adapter's own format features, BC, `bgra8unorm` storage and the
/// float32 filtering and blending features.
fn guaranteed() -> WebGpu {
    let without = wgpu::Features::TEXTURE_ADAPTER_SPECIFIC_FORMAT_FEATURES
        .union(wgpu::Features::TEXTURE_COMPRESSION_BC)
        .union(wgpu::Features::BGRA8UNORM_STORAGE)
        .union(wgpu::Features::FLOAT32_FILTERABLE)
        .union(wgpu::Features::FLOAT32_BLENDABLE);
    pollster::block_on(draw::device_without(&draw::instance(backends()), without))
        .expect("a GPU adapter")
        .0
}

/// Formats declare WebGPU's guarantees and the back end's additions.
///
/// Each format's uses, sample counts (a bit a count) and the WebGPU usages its textures are made
/// with, on a device with only WebGPU's guarantees.
#[test]
fn formats_declare_what_webgpu_guarantees_and_the_back_end_adds() {
    use FormatUse as U;
    let b = guaranteed();
    let colour = U::SAMPLE | U::FILTER | U::RENDER | U::BLEND | U::RESOLVE | U::COPY_OUT;
    let storage = U::STORAGE_READ | U::STORAGE_WRITE;
    let kept = U::SAMPLE | U::FILTER | U::COPY_OUT;
    let w = wgpu::TextureUsages::TEXTURE_BINDING;
    let copies = wgpu::TextureUsages::COPY_SRC.union(wgpu::TextureUsages::COPY_DST);
    let render = wgpu::TextureUsages::RENDER_ATTACHMENT;
    // wgpu lets every format drawn into also be a transient attachment; converted formats take
    // only drawing into from their held format.
    let drawn = render | wgpu::TextureUsages::TRANSIENT_ATTACHMENT;
    let store = wgpu::TextureUsages::STORAGE_BINDING;
    let one_and_four = 1 | 4;
    // (format, uses, samples, usages its textures are made with; None where not stated).
    let rows: [(Format, FormatUse, u8, Option<wgpu::TextureUsages>); 12] = [
        (
            Format::Rgba8Unorm,
            colour | storage | U::PRESENT,
            one_and_four,
            Some(w | copies | drawn | store),
        ),
        // Integers neither filter, blend nor resolve.
        (
            Format::Rgba8Uint,
            U::SAMPLE | U::RENDER | storage | U::COPY_OUT,
            one_and_four,
            Some(w | copies | drawn | store),
        ),
        // Unfilterable without float32-filterable; WebGPU does not resolve it, a draw does.
        (
            Format::R32Float,
            U::SAMPLE | U::RENDER | U::RESOLVE | storage | U::COPY_OUT,
            one_and_four,
            None,
        ),
        // Not multisampled, so never resolved.
        (
            Format::Rgba32Float,
            U::SAMPLE | U::RENDER | storage | U::COPY_OUT,
            1,
            None,
        ),
        // Depth: never filtered. WebGPU never copies `depth24plus`; the back end reads it back
        // by a draw, and wgpu's table makes every format with copies.
        (
            Format::Depth24Plus,
            U::SAMPLE | U::DEPTH_STENCIL | U::COPY_OUT,
            one_and_four,
            Some(w | copies | drawn),
        ),
        (
            Format::Depth32Float,
            U::SAMPLE | U::DEPTH_STENCIL | U::COPY_OUT,
            one_and_four,
            None,
        ),
        // Stored into only with bgra8unorm-storage.
        (
            Format::Bgra8Unorm,
            colour | U::PRESENT,
            one_and_four,
            Some(w | copies | drawn),
        ),
        // Converted and drawn into: rgba8unorm's colour uses.
        (
            Format::B5g6r5Unorm,
            colour,
            one_and_four,
            Some(w | copies | render),
        ),
        // Converted, drawn into and stored into: also rgba8unorm's storage.
        (
            Format::A8Unorm,
            colour | storage,
            one_and_four,
            Some(w | copies | render | store),
        ),
        // Converted, only sampled: rgba32float's sampling and copying, one sample.
        (
            Format::Rgb32Float,
            U::SAMPLE | U::COPY_OUT,
            1,
            Some(w | copies),
        ),
        // Held decoded: rgba8unorm's and rgba16float's sampling, filtering and copying.
        (Format::Bc1RgbaUnorm, kept, 1, Some(w | copies)),
        (Format::Bc6hRgbUfloat, kept, 1, Some(w | copies)),
    ];
    let caps = b.caps();
    let mut differ = Vec::new();
    for (format, uses, samples, usages) in rows {
        let i = format as usize;
        let got = (caps.formats.uses[i], caps.formats.samples[i]);
        if got != (uses, samples) {
            differ.push(format!("{format:?}: {got:?}, stated {:?}", (uses, samples)));
        }
        if usages.is_some_and(|u| u != b.usages[i]) {
            differ.push(format!("{format:?}: {:?}, stated {usages:?}", b.usages[i]));
        }
    }
    assert!(differ.is_empty(), "{differ:#?}");
}

/// 32-bit floats filter and blend only with their device features.
///
/// 32-bit floats filter and blend only on a device with float32-filterable and float32-blendable,
/// whatever the adapter's own format features say.
///
/// On a device made with the adapter's own format features: without the two features, `r32float`
/// and `rgba32float` neither filter nor blend; with them (where the adapter has them), both do.
#[test]
fn float32_filters_and_blends_only_with_its_features() {
    let floats = wgpu::Features::FLOAT32_FILTERABLE.union(wgpu::Features::FLOAT32_BLENDABLE);
    let both = FormatUse::FILTER | FormatUse::BLEND;
    for (without, has) in [(floats, false), (wgpu::Features::empty(), true)] {
        let b = pollster::block_on(draw::device_without(&draw::instance(backends()), without))
            .expect("a GPU adapter")
            .0;
        if has && !b.device.features().contains(floats) {
            eprintln!("the adapter lacks the float32 features: nothing more to check");
            continue;
        }
        for format in [Format::R32Float, Format::Rgba32Float] {
            let uses = b.caps().formats.uses[format as usize];
            let want = if has { both } else { FormatUse::empty() };
            assert_eq!(
                uses.intersection(both),
                want,
                "{format:?} with the features {has}"
            );
        }
    }
}

/// `bgra8unorm` takes storage only with its device feature.
///
/// `bgra8unorm` is stored into only on a device with bgra8unorm-storage, whatever the adapter's
/// own format features say.
#[test]
fn bgra8unorm_is_stored_into_only_with_its_feature() {
    let storage = FormatUse::STORAGE_READ | FormatUse::STORAGE_WRITE;
    let feature = wgpu::Features::BGRA8UNORM_STORAGE;
    for (without, has) in [(feature, false), (wgpu::Features::empty(), true)] {
        let b = pollster::block_on(draw::device_without(&draw::instance(backends()), without))
            .expect("a GPU adapter")
            .0;
        if has && !b.device.features().contains(feature) {
            eprintln!("the adapter lacks bgra8unorm-storage: nothing more to check");
            continue;
        }
        let i = Format::Bgra8Unorm as usize;
        let uses = b.caps().formats.uses[i];
        assert_eq!(
            uses.contains(FormatUse::STORAGE_WRITE),
            has,
            "with it {has}"
        );
        assert_eq!(uses.intersects(storage), has, "any storage, with it {has}");
        assert_eq!(
            b.usages[i].contains(wgpu::TextureUsages::STORAGE_BINDING),
            has,
            "made with storage, with it {has}"
        );
    }
}

/// The device takes the adapter's highest limits, and says a CPU adapter is software.
///
/// Stated from the adapter's own report through wgpu, which shares no code with the back end.
#[test]
fn the_device_takes_the_adapters_limits_and_kind() {
    let instance = draw::instance(backends());
    let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::HighPerformance,
        ..Default::default()
    }))
    .expect("an adapter");
    let (want, info) = (adapter.limits(), adapter.get_info());
    let b = guaranteed();
    let l = &b.caps().limits;
    assert_eq!(
        [
            l.max_texture_2d,
            l.max_texture_3d,
            l.max_texture_layers,
            l.color_bytes_per_sample,
            l.compute_workgroup_storage,
        ],
        [
            want.max_texture_dimension_2d,
            want.max_texture_dimension_3d,
            want.max_texture_array_layers,
            want.max_color_attachment_bytes_per_sample,
            want.max_compute_workgroup_storage_size,
        ]
    );
    assert_eq!(l.max_buffer_size, want.max_buffer_size);
    assert_eq!(
        b.caps().adapter.software,
        info.device_type == wgpu::DeviceType::Cpu
    );
}

/// The variable marking the child run of [`lavapipe_is_taken_only_where_the_loader_names_it`].
const CHILD: &str = "WEBGPU_LAVAPIPE_CHILD";

/// Lavapipe is taken only where the Vulkan loader's variables name it as the only driver.
///
/// On a run with lavapipe named alone (the build machines), the test runs itself again with the
/// same manifest given to the loader as an added driver (`VK_ADD_DRIVER_FILES`) and neither
/// `VK_DRIVER_FILES` nor `VK_ICD_FILENAMES`: the loader still finds lavapipe, and the back end
/// must refuse it, as it refuses any CPU adapter it was not told to take. Elsewhere it says so
/// and checks nothing.
#[test]
fn lavapipe_is_taken_only_where_the_loader_names_it() {
    let config = wcontainers_gpu_webgpu::WebGpuConfig {
        backends: wgpu::Backends::VULKAN,
        lavapipe: true,
        software: false,
        required: wgpu::Features::empty(),
        without: wgpu::Features::empty(),
    };
    if std::env::var_os(CHILD).is_some() {
        let made = <WebGpu as wcontainers_gpu::StandaloneGpu>::new(config);
        println!(
            "CHILD-ANSWER {}",
            if made.is_ok() { "taken" } else { "refused" }
        );
        return;
    }
    let named = ["VK_DRIVER_FILES", "VK_ICD_FILENAMES"]
        .iter()
        .find_map(|v| {
            std::env::var(v)
                .ok()
                .filter(|f| f.contains(crate::LAVAPIPE_MANIFEST))
        });
    let Some(manifest) = named else {
        eprintln!("lavapipe is not named here: nothing to check");
        return;
    };
    let run = |extra: &[(&str, &str)], remove: bool| {
        let mut child = std::process::Command::new(std::env::current_exe().unwrap());
        child.args([
            "--exact",
            "unit_tests::format_caps::lavapipe_is_taken_only_where_the_loader_names_it",
            "--nocapture",
        ]);
        child.env(CHILD, "1");
        if remove {
            child
                .env_remove("VK_DRIVER_FILES")
                .env_remove("VK_ICD_FILENAMES");
        }
        for (k, v) in extra {
            child.env(k, v);
        }
        let out = child.output().expect("the test runs itself");
        let text = String::from_utf8_lossy(&out.stdout).into_owned();
        text.lines()
            .find_map(|l| l.strip_prefix("CHILD-ANSWER "))
            .map(str::to_owned)
            .unwrap_or_else(|| format!("no answer: {text}"))
    };
    assert_eq!(run(&[], false), "taken", "named alone");
    assert_eq!(
        run(&[("VK_ADD_DRIVER_FILES", &manifest)], true),
        "refused",
        "only added"
    );
}

/// Textures are made with the WebGPU usages their uses need.
///
/// Each texture is made with the WebGPU usages its own uses ask, the copies its format allows,
/// and what the back end's slow paths need of it.
///
/// Read backs and ordered writes copy every texture its format lets copy; a converted format is
/// drawn into and sampled by the copies between it and a buffer; depth and stencil are read back
/// by a draw sampling them and written by a draw into them; a multisampled texture of a float
/// format WebGPU does not resolve (`r32float` on a device without float32 resolves) is sampled
/// by the draw that resolves it, and no other multisampled texture is.
#[test]
fn textures_are_made_with_the_usages_their_uses_need() {
    use wcontainers_gpu::resource::{TextureDesc, TextureDimension, TextureUsage as T};
    use wgpu::TextureUsages as W;
    let mut b = guaranteed();
    let copies = W::COPY_SRC | W::COPY_DST;
    let rows: [(Format, u32, T, W); 10] = [
        (
            Format::Rgba8Unorm,
            1,
            T::SAMPLE,
            W::TEXTURE_BINDING | copies,
        ),
        // Copies into a colour texture are copies, never draws.
        (Format::Rgba8Unorm, 1, T::COPY_DST, copies),
        (
            Format::Rgba8Unorm,
            4,
            T::RENDER,
            W::RENDER_ATTACHMENT | copies,
        ),
        (
            Format::Rgba8Uint,
            4,
            T::RENDER,
            W::RENDER_ATTACHMENT | copies,
        ),
        (
            Format::R32Float,
            1,
            T::RENDER,
            W::RENDER_ATTACHMENT | copies,
        ),
        (
            Format::R32Float,
            4,
            T::RENDER,
            W::RENDER_ATTACHMENT | W::TEXTURE_BINDING | copies,
        ),
        (
            Format::B5g6r5Unorm,
            1,
            T::SAMPLE,
            W::TEXTURE_BINDING | W::RENDER_ATTACHMENT | copies,
        ),
        (
            Format::Depth32Float,
            1,
            T::COPY_SRC,
            W::TEXTURE_BINDING | copies,
        ),
        (
            Format::Depth24Plus,
            1,
            T::COPY_DST,
            W::RENDER_ATTACHMENT | copies,
        ),
        (
            Format::Bc1RgbaUnorm,
            1,
            T::SAMPLE,
            W::TEXTURE_BINDING | copies,
        ),
    ];
    let mut differ = Vec::new();
    for (format, samples, usage, want) in rows {
        let t = b
            .create_texture(&TextureDesc {
                dimension: TextureDimension::D2,
                format,
                width: 4,
                height: 4,
                depth_or_layers: 1,
                mip_levels: 1,
                samples,
                usage,
                cube: false,
                reinterpret: false,
            })
            .unwrap();
        let got = crate::texture_of(&b, &t).unwrap().raw().usage();
        if got != want {
            differ.push(format!(
                "{format:?} x{samples} {usage:?}: {got:?}, stated {want:?}"
            ));
        }
    }
    assert!(differ.is_empty(), "{differ:#?}");
    assert_eq!(b.status(), wcontainers_gpu::error::DeviceStatus::Ok);
}

/// A converted format refuses a use it does not declare, and the device stays sound.
///
/// On a device with only WebGPU's guarantees, a converted format (packed.rs) is drawn into only
/// where its draws write it whole (8-bit alpha, the 5-6-5, 5-5-5-1 and both BGRX formats) and
/// stored into only as 8-bit alpha (rgba8unorm's storage). A texture of a converted format asked
/// for any other drawing or storage use breaks a rule of the interface: it is refused as
/// `Invalid` (error.rs) and never made. The device stays sound after each refusal, and a sampled
/// texture of the same format is still made.
#[test]
fn a_converted_format_refuses_a_use_it_does_not_declare() {
    use Format::*;
    use wcontainers_gpu::{
        error::{DeviceStatus, GpuError},
        resource::{TextureDesc, TextureDimension, TextureUsage as T},
    };
    let mut b = guaranteed();
    let converted = [
        A8Unorm,
        B5g6r5Unorm,
        Bgr5a1Unorm,
        Bgra4Unorm,
        Rgbg8Unorm,
        Grgb8Unorm,
        Bgrx8Unorm,
        Bgrx8UnormSrgb,
        Rgb32Float,
        Rgb32Uint,
        Rgb32Sint,
    ];
    let taken = [
        (A8Unorm, T::RENDER),
        (A8Unorm, T::STORAGE),
        (B5g6r5Unorm, T::RENDER),
        (Bgr5a1Unorm, T::RENDER),
        (Bgrx8Unorm, T::RENDER),
        (Bgrx8UnormSrgb, T::RENDER),
    ];
    let desc = |format, usage| TextureDesc {
        dimension: TextureDimension::D2,
        format,
        width: 4,
        height: 4,
        depth_or_layers: 1,
        mip_levels: 1,
        samples: 1,
        usage,
        cube: false,
        reinterpret: false,
    };
    let refusal = GpuError::Invalid("a use of a converted format this back end does not declare");
    let (mut differ, mut refused) = (Vec::new(), 0);
    for format in converted {
        for usage in [T::RENDER, T::STORAGE] {
            let got = b.create_texture(&desc(format, usage)).map(|_| ());
            let want = if taken.contains(&(format, usage)) {
                Ok(())
            } else {
                refused += 1;
                Err(refusal)
            };
            if got != want {
                differ.push(format!("{format:?} {usage:?}: {got:?}, stated {want:?}"));
            }
            assert_eq!(b.status(), DeviceStatus::Ok, "{format:?} {usage:?}");
            b.create_texture(&desc(format, T::SAMPLE))
                .unwrap_or_else(|e| panic!("{format:?} sampled after {usage:?}: {e:?}"));
        }
    }
    assert!(differ.is_empty(), "{differ:#?}");
    assert_eq!(refused, 16);
    let fence = b.submit();
    b.wait_fence(&fence);
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// A converted format asked for several uses at once is made only when it declares every one.
///
/// The same device and converted formats as `a_converted_format_refuses_a_use_it_does_not_declare`.
/// Every converted format is sampled and copied in both directions; drawing and storage are
/// declared only as listed there. A texture asked for any set of sampling, drawing, storage and
/// both copies is made when each asked use is declared, and refused as `Invalid` when one of them
/// is not, though the others are. The device stays sound after each answer.
#[test]
fn a_converted_format_asked_for_combined_uses_needs_each_declared() {
    use Format::*;
    use wcontainers_gpu::{
        error::{DeviceStatus, GpuError},
        resource::{TextureDesc, TextureDimension, TextureUsage as T},
    };
    let mut b = guaranteed();
    let converted = [
        A8Unorm,
        B5g6r5Unorm,
        Bgr5a1Unorm,
        Bgra4Unorm,
        Rgbg8Unorm,
        Grgb8Unorm,
        Bgrx8Unorm,
        Bgrx8UnormSrgb,
        Rgb32Float,
        Rgb32Uint,
        Rgb32Sint,
    ];
    let drawn = [
        A8Unorm,
        B5g6r5Unorm,
        Bgr5a1Unorm,
        Bgrx8Unorm,
        Bgrx8UnormSrgb,
    ];
    let stored = [A8Unorm];
    let uses = [T::SAMPLE, T::RENDER, T::STORAGE, T::COPY_SRC, T::COPY_DST];
    let refusal = GpuError::Invalid("a use of a converted format this back end does not declare");
    let (mut differ, mut made, mut refused) = (Vec::new(), 0, 0);
    for format in converted {
        for set in 1..1u32 << uses.len() {
            let mut usage = T::empty();
            for (bit, one) in uses.iter().enumerate() {
                if set & 1 << bit != 0 {
                    usage |= *one;
                }
            }
            let declared = (!usage.contains(T::RENDER) || drawn.contains(&format))
                && (!usage.contains(T::STORAGE) || stored.contains(&format));
            let want = if declared {
                made += 1;
                Ok(())
            } else {
                refused += 1;
                Err(refusal)
            };
            let got = b
                .create_texture(&TextureDesc {
                    dimension: TextureDimension::D2,
                    format,
                    width: 4,
                    height: 4,
                    depth_or_layers: 1,
                    mip_levels: 1,
                    samples: 1,
                    usage,
                    cube: false,
                    reinterpret: false,
                })
                .map(|_| ());
            if got != want {
                differ.push(format!("{format:?} {usage:?}: {got:?}, stated {want:?}"));
            }
            assert_eq!(b.status(), DeviceStatus::Ok, "{format:?} {usage:?}");
        }
    }
    assert!(differ.is_empty(), "{differ:#?}");
    // Per format 31 sets: 7 without drawing or storage, and 8 each with drawing alone, storage
    // alone and both. Made: all 31 of A8, 15 of each other drawn format, 7 of the other six.
    assert_eq!(
        (made, refused),
        (31 + 4 * 15 + 6 * 7, 11 * 31 - (31 + 4 * 15 + 6 * 7))
    );
    let fence = b.submit();
    b.wait_fence(&fence);
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// A converted format asked to be presented is made only where it is drawn into.
///
/// A surface's texture is the target frames are drawn into, so `PRESENT` asks what `RENDER` asks.
/// The same device and converted formats as `a_converted_format_refuses_a_use_it_does_not_declare`:
/// a texture asked to be presented and sampled is made for the five drawn formats (8-bit alpha,
/// B5G6R5, B5G5R5A1 and the two BGRX) and refused as `Invalid` for the other six; the device stays
/// sound after each answer.
#[test]
fn a_converted_format_asked_to_be_presented_needs_drawing_declared() {
    use Format::*;
    use wcontainers_gpu::{
        error::{DeviceStatus, GpuError},
        resource::{TextureDesc, TextureDimension, TextureUsage as T},
    };
    let mut b = guaranteed();
    let refusal = GpuError::Invalid("a use of a converted format this back end does not declare");
    for (format, drawn) in [
        (A8Unorm, true),
        (B5g6r5Unorm, true),
        (Bgr5a1Unorm, true),
        (Bgrx8Unorm, true),
        (Bgrx8UnormSrgb, true),
        (Bgra4Unorm, false),
        (Rgbg8Unorm, false),
        (Grgb8Unorm, false),
        (Rgb32Float, false),
        (Rgb32Uint, false),
        (Rgb32Sint, false),
    ] {
        let got = b
            .create_texture(&TextureDesc {
                dimension: TextureDimension::D2,
                format,
                width: 4,
                height: 4,
                depth_or_layers: 1,
                mip_levels: 1,
                samples: 1,
                usage: T::PRESENT | T::SAMPLE,
                cube: false,
                reinterpret: false,
            })
            .map(|_| ());
        assert_eq!(got, if drawn { Ok(()) } else { Err(refusal) }, "{format:?}");
        assert_eq!(b.status(), DeviceStatus::Ok, "{format:?}");
    }
    let fence = b.submit();
    b.wait_fence(&fence);
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// WebGPU's blendable column for `raw` on a device with `features`, written out from the
/// specification's "Plain color formats" table (section 26.1.1, the editor's draft and the
/// recommendation agreeing): ten formats always, the 32-bit floats with float32-blendable,
/// `rg11b10ufloat` with rg11b10ufloat-renderable, the 8-bit signed and 16-bit normalised formats
/// with texture-formats-tier1 (natively 16-bit-norm with the adapter's own format features). No
/// packed, depth or compressed format has the column.
fn webgpu_blendable(raw: wgpu::TextureFormat, features: wgpu::Features) -> bool {
    use wgpu::TextureFormat as T;
    let always = [
        T::R8Unorm,
        T::Rg8Unorm,
        T::Rgba8Unorm,
        T::Rgba8UnormSrgb,
        T::Bgra8Unorm,
        T::Bgra8UnormSrgb,
        T::R16Float,
        T::Rg16Float,
        T::Rgba16Float,
        T::Rgb10a2Unorm,
    ];
    let float32 = [T::R32Float, T::Rg32Float, T::Rgba32Float];
    let tier1 = [
        T::R8Snorm,
        T::Rg8Snorm,
        T::Rgba8Snorm,
        T::R16Unorm,
        T::R16Snorm,
        T::Rg16Unorm,
        T::Rg16Snorm,
        T::Rgba16Unorm,
        T::Rgba16Snorm,
    ];
    let has = |f: wgpu::Features| features.contains(f);
    always.contains(&raw)
        || (float32.contains(&raw) && has(wgpu::Features::FLOAT32_BLENDABLE))
        || (raw == T::Rg11b10Ufloat && has(wgpu::Features::RG11B10UFLOAT_RENDERABLE))
        || (tier1.contains(&raw)
            && has(wgpu::Features::TEXTURE_FORMAT_16BIT_NORM)
            && has(wgpu::Features::TEXTURE_ADAPTER_SPECIFIC_FORMAT_FEATURES))
}

/// Every wgpu format the back end holds a format of ours in, with the depth and stencil ones.
fn held_formats() -> Vec<wgpu::TextureFormat> {
    let mut raws: Vec<wgpu::TextureFormat> = (0..wcontainers_gpu::format::FORMAT_COUNT)
        .filter_map(|i| crate::convert::texture_format(crate::format_at(i)))
        .collect();
    raws.sort_by_key(|r| format!("{r:?}"));
    raws.dedup();
    raws
}

/// The back end's blending table is WebGPU's blendable column for every format it holds, under
/// each feature the column names alone, none of them, and all of them.
#[test]
fn the_blending_table_is_webgpus_blendable_column() {
    use wgpu::Features as F;
    let tier1 = F::TEXTURE_FORMAT_16BIT_NORM.union(F::TEXTURE_ADAPTER_SPECIFIC_FORMAT_FEATURES);
    let sets = [
        F::empty(),
        F::FLOAT32_BLENDABLE,
        F::RG11B10UFLOAT_RENDERABLE,
        F::TEXTURE_FORMAT_16BIT_NORM,
        F::TEXTURE_ADAPTER_SPECIFIC_FORMAT_FEATURES,
        tier1,
        F::FLOAT32_BLENDABLE | F::RG11B10UFLOAT_RENDERABLE | tier1,
    ];
    let raws = held_formats();
    // Every format of the column is among those held.
    let blendable_somewhere = raws
        .iter()
        .filter(|&&r| webgpu_blendable(r, sets[6]))
        .count();
    assert_eq!(blendable_somewhere, 10 + 3 + 1 + 9);
    let mut differ = Vec::new();
    for features in sets {
        for &raw in &raws {
            let (got, stated) = (
                crate::table_blendable(raw, features),
                webgpu_blendable(raw, features),
            );
            if got != stated {
                differ.push(format!("{raw:?} with {features:?}: {got}, stated {stated}"));
            }
        }
    }
    assert!(differ.is_empty(), "{differ:#?}");
}

/// Every format the device answers blendable takes a blending draw, and wgpu refuses none: a
/// triangle added onto a cleared target of each, the device still sound after each draw; every
/// one of them blendable in WebGPU's column with the device's features.
#[test]
fn every_format_answered_blendable_takes_a_blending_draw() {
    let mut b = pollster::block_on(draw::device(backends()))
        .expect("a GPU adapter")
        .0;
    let drawn = blend_into_every_format_answered_blendable(&mut b);
    assert!(drawn.contains(&Format::Rgba8Unorm), "{drawn:?}");
}

/// Draws a blending triangle into a cleared target of each format `b` answers blendable, the
/// device still sound after each draw; every one of them blendable in WebGPU's
/// column with the device's features. Returns the formats drawn into.
fn blend_into_every_format_answered_blendable(b: &mut WebGpu) -> Vec<Format> {
    use wcontainers_gpu::{
        draw::{ColorAttachment, DrawCall, DrawRange, LoadOp, PassDesc, StoreOp},
        error::DeviceStatus,
        resource::TextureUsage,
        state::{BlendComponent, BlendFactor, BlendOp, Topology},
    };
    let features = b.device.features();
    let program = draw::program(
        b,
        "
@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
    let p = vec2f(f32((i << 1u) & 2u), f32(i & 2u));
    return vec4f(p * 4.0 - 1.0, 0.0, 1.0);
}
@fragment fn ps() -> @location(0) vec4f { return vec4f(0.25, 0.5, 0.75, 1.0); }
",
    )
    .unwrap();
    let mut desc = draw::opaque();
    let add = BlendComponent {
        src: BlendFactor::One,
        dst: BlendFactor::One,
        op: BlendOp::Add,
    };
    desc.targets[0].blend = Some((add, add));
    let blend = b.create_blend(&desc).unwrap();
    let depth_stencil = b.create_depth_stencil(&draw::no_depth()).unwrap();
    let raster = b.create_raster(&draw::solid()).unwrap();
    let layout = b.create_vertex_layout(&draw::layout(&[], &[])).unwrap();
    let mut drawn = Vec::new();
    for i in 0..wcontainers_gpu::format::FORMAT_COUNT {
        let format = crate::format_at(i);
        if !b.caps().formats.uses[i].contains(FormatUse::BLEND) {
            continue;
        }
        // A converted format is held, drawn and blended as its held format.
        let held = crate::convert::texture_format(format).unwrap();
        assert!(
            webgpu_blendable(held, features),
            "{format:?} held as {held:?}"
        );
        let (_target, view) = draw::texture_2d(b, format, 4, 4, TextureUsage::RENDER).unwrap();
        let mut pass = PassDesc {
            colors: Default::default(),
            depth: None,
            empty: None,
            occlusion: None,
        };
        pass.colors[0] = Some(ColorAttachment {
            view: &view,
            depth_slice: 0,
            resolve: None,
            load: LoadOp::Clear([0; 4]),
            store: StoreOp::Store,
        });
        b.begin_pass(&pass);
        b.draw(&DrawCall {
            program: &program,
            blend: &blend,
            depth_stencil: &depth_stencil,
            raster: &raster,
            vertex_layout: &layout,
            bindings: [None; 4],
            vertex_buffers: &[],
            index: None,
            topology: Topology::TriangleList,
            restart: false,
            viewports: &[],
            scissors: &[],
            blend_constant: [0; 4],
            stencil_reference: [0; 2],
            immediates: &[],
            range: DrawRange::Vertices {
                first: 0,
                count: 3,
                first_instance: 0,
                instances: 1,
            },
        });
        b.end_pass();
        let fence = b.submit();
        b.wait_fence(&fence);
        assert_eq!(b.status(), DeviceStatus::Ok, "{format:?}");
        drawn.push(format);
    }
    eprintln!("blending draws into {} formats: {drawn:?}", drawn.len());
    drawn
}

/// A device made with the adapter's own format features takes the adapter's sample counts.
///
/// wgpu checks a multisampled texture by the adapter's flags on such a device
/// (`Device::describe_format_features`): every format held as itself (neither converted nor held
/// decoded) is answered with the counts the adapter reports for it.
#[test]
fn a_device_with_the_adapters_format_features_takes_its_sample_counts() {
    let b = pollster::block_on(draw::device(backends()))
        .expect("a GPU adapter")
        .0;
    let features = b.device.features();
    assert!(features.contains(wgpu::Features::TEXTURE_ADAPTER_SPECIFIC_FORMAT_FEATURES));
    let sum = |flags: wgpu::TextureFormatFeatureFlags| -> u8 {
        flags
            .supported_sample_counts()
            .into_iter()
            .filter_map(|count| u8::try_from(count).ok())
            .sum()
    };
    let (mut differ, mut beyond) = (Vec::new(), 0);
    for i in 0..wcontainers_gpu::format::FORMAT_COUNT {
        let format = crate::format_at(i);
        let decoded = crate::blocks::decoded(format)
            .filter(|_| !features.contains(wgpu::Features::TEXTURE_COMPRESSION_BC));
        if crate::packed::held(format).is_some() || decoded.is_some() {
            continue;
        }
        let Some(raw) = crate::convert::texture_format(format) else {
            continue;
        };
        if !features.contains(raw.required_features()) {
            continue;
        }
        let stated = sum(b.adapter.get_texture_format_features(raw).flags);
        if stated != sum(raw.guaranteed_format_features(features).flags) {
            beyond += 1;
        }
        if b.caps().formats.samples[i] != stated {
            differ.push(format!(
                "{format:?}: {}, stated {stated}",
                b.caps().formats.samples[i]
            ));
        }
    }
    eprintln!("formats whose adapter's counts are not WebGPU's: {beyond}");
    assert!(differ.is_empty(), "{differ:#?}");
}

/// A downlevel device takes every use its formats are answered with, and one without view formats
/// is refused.
///
/// wgpu's OpenGL adapter never claims WebGPU's format support nor view formats (wgpu-hal 30.0.2,
/// gles adapter: neither `WEBGPU_TEXTURE_FORMAT_SUPPORT` nor `VIEW_FORMATS`). Without view formats
/// no texture can be made that a view as its sRGB twin may take, which the interface always allows
/// (`TextureDesc::reinterpret`) and `Rgba8Unorm`, served by every back end, needs: the back end is
/// refused on such a device.
///
/// What the back end answers of each format on that device, made without the adapter's own format
/// features, is still its rule for every downlevel adapter: wgpu checks every texture's uses and
/// every blend by the adapter's flags there (wgpu-core 30.0.2, `Device::describe_format_features`).
/// So a texture of every format, each use and sample count answered, made as the back end makes
/// it (but with no view formats), and a blending pipeline into each format answered blendable,
/// are each taken by wgpu with no error.
#[test]
fn a_downlevel_device_takes_every_use_its_formats_are_answered_with() {
    use wcontainers_gpu::resource::{TextureDesc, TextureDimension, TextureUsage as T};
    let instance = draw::instance(wgpu::Backends::GL);
    let Ok(adapter) =
        pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions::default()))
    else {
        // The build machines' runs give it Mesa's EGL (llvmpipe); a host with no OpenGL has none.
        eprintln!("no OpenGL adapter here: the downlevel case is not run");
        return;
    };
    eprintln!("adapter: {:?}", adapter.get_info());
    let flags = adapter.get_downlevel_capabilities().flags;
    assert!(!flags.contains(wgpu::DownlevelFlags::WEBGPU_TEXTURE_FORMAT_SUPPORT));
    assert!(!flags.contains(wgpu::DownlevelFlags::VIEW_FORMATS));
    let mut desc = WebGpu::device_descriptor(&adapter);
    desc.required_features
        .remove(wgpu::Features::TEXTURE_ADAPTER_SPECIFIC_FORMAT_FEATURES);
    let (device, queue) = pollster::block_on(adapter.request_device(&desc)).unwrap();
    let refused = WebGpu::new(&adapter, device.clone(), queue).err();
    assert!(
        refused.as_deref().is_some_and(|why| why.ends_with(
            "makes no texture with view formats, which a view as a format's sRGB twin needs"
        )),
        "{refused:?}"
    );
    let (caps, tables) = crate::caps(&adapter, &device);
    let decode = !device
        .features()
        .contains(wgpu::Features::TEXTURE_COMPRESSION_BC);
    let taken = |what: &str, scope: wgpu::ErrorScopeGuard| {
        let error = pollster::block_on(scope.pop());
        assert!(error.is_none(), "{what}: {error:?}");
    };
    let uses = [
        (FormatUse::SAMPLE, T::SAMPLE),
        (FormatUse::RENDER, T::RENDER),
        (FormatUse::DEPTH_STENCIL, T::RENDER),
        (FormatUse::STORAGE_READ, T::STORAGE),
        (FormatUse::STORAGE_WRITE, T::STORAGE),
        (FormatUse::COPY_OUT, T::COPY_SRC),
    ];
    let (mut made, mut served) = (0, 0);
    for i in 0..wcontainers_gpu::format::FORMAT_COUNT {
        let format = crate::format_at(i);
        let answered = caps.formats.uses[i];
        let counts = caps.formats.samples[i];
        served += usize::from(!answered.is_empty());
        for (format_use, usage) in uses {
            if !answered.contains(format_use) {
                continue;
            }
            let multisampled =
                format_use == FormatUse::RENDER || format_use == FormatUse::DEPTH_STENCIL;
            for samples in [1u32, 2, 4, 8, 16] {
                if samples > 1 && !(multisampled && u32::from(counts) & samples != 0) {
                    continue;
                }
                let desc = TextureDesc {
                    dimension: TextureDimension::D2,
                    format,
                    width: 4,
                    height: 4,
                    depth_or_layers: 1,
                    mip_levels: 1,
                    samples,
                    usage,
                    cube: false,
                    reinterpret: false,
                };
                let what = format!("{format:?} {usage:?} x{samples}");
                let (_, raw, usage) = crate::made_as(
                    &caps.formats,
                    &tables.usages,
                    &tables.resolved_by_draw,
                    decode,
                    &desc,
                )
                .unwrap_or_else(|e| panic!("{what}: {e:?}"));
                let scope = device.push_error_scope(wgpu::ErrorFilter::Validation);
                let _texture = device.create_texture(&wgpu::TextureDescriptor {
                    label: None,
                    size: wgpu::Extent3d {
                        width: 4,
                        height: 4,
                        depth_or_array_layers: 1,
                    },
                    mip_level_count: 1,
                    sample_count: samples,
                    dimension: wgpu::TextureDimension::D2,
                    format: raw,
                    usage,
                    view_formats: &[],
                });
                taken(&what, scope);
                made += 1;
            }
        }
    }
    eprintln!("formats served: {served}; textures made: {made}");
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: None,
        source: wgpu::ShaderSource::Wgsl(
            "
@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
    let p = vec2f(f32((i << 1u) & 2u), f32(i & 2u));
    return vec4f(p * 4.0 - 1.0, 0.0, 1.0);
}
@fragment fn ps() -> @location(0) vec4f { return vec4f(0.25, 0.5, 0.75, 1.0); }
"
            .into(),
        ),
    });
    let add = wgpu::BlendComponent {
        src_factor: wgpu::BlendFactor::One,
        dst_factor: wgpu::BlendFactor::One,
        operation: wgpu::BlendOperation::Add,
    };
    let mut blended = Vec::new();
    for i in 0..wcontainers_gpu::format::FORMAT_COUNT {
        let format = crate::format_at(i);
        if !caps.formats.uses[i].contains(FormatUse::BLEND) {
            continue;
        }
        // A converted format is blended as its held format.
        let held = crate::convert::texture_format(format).unwrap();
        let scope = device.push_error_scope(wgpu::ErrorFilter::Validation);
        let _pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: None,
            layout: None,
            vertex: wgpu::VertexState {
                module: &module,
                entry_point: Some("vs"),
                compilation_options: Default::default(),
                buffers: &[],
            },
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: Default::default(),
            fragment: Some(wgpu::FragmentState {
                module: &module,
                entry_point: Some("ps"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format: held,
                    blend: Some(wgpu::BlendState {
                        color: add,
                        alpha: add,
                    }),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            multiview_mask: None,
            cache: None,
        });
        taken(&format!("blending into {format:?}"), scope);
        blended.push(format);
    }
    eprintln!(
        "blending pipelines into {} formats: {blended:?}",
        blended.len()
    );
    assert!(blended.contains(&Format::R8Unorm), "{blended:?}");
}
