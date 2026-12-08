//! How a copy into depth reads its source, and how a draw reads depth or stencil into a colour
//! texture, for every pair of formats: the routes fill.rs chooses, against the rules written out
//! here (WebGPU copies depth only within a typeless group; Direct3D's colour formats of that group
//! hold the depth's float, its bits, or its unorm integers).

use crate::fill::{AspectRead, DepthSource};
use wcontainers_gpu::format::Format;

/// Every format of the interface, in its order.
const FORMATS: [Format; 78] = {
    use Format::*;
    [
        R8Unorm,
        R8Snorm,
        R8Uint,
        R8Sint,
        R16Unorm,
        R16Snorm,
        R16Uint,
        R16Sint,
        R16Float,
        Rg8Unorm,
        Rg8Snorm,
        Rg8Uint,
        Rg8Sint,
        R32Uint,
        R32Sint,
        R32Float,
        Rg16Unorm,
        Rg16Snorm,
        Rg16Uint,
        Rg16Sint,
        Rg16Float,
        Rgba8Unorm,
        Rgba8UnormSrgb,
        Rgba8Snorm,
        Rgba8Uint,
        Rgba8Sint,
        Bgra8Unorm,
        Bgra8UnormSrgb,
        Bgrx8Unorm,
        Bgrx8UnormSrgb,
        Rgb10a2Unorm,
        Rgb10a2Uint,
        Rg11b10Float,
        Rgb9e5Float,
        B5g6r5Unorm,
        Bgr5a1Unorm,
        Bgra4Unorm,
        Rgbg8Unorm,
        Grgb8Unorm,
        Rg32Uint,
        Rg32Sint,
        Rg32Float,
        Rgba16Unorm,
        Rgba16Snorm,
        Rgba16Uint,
        Rgba16Sint,
        Rgba16Float,
        Rgb32Uint,
        Rgb32Sint,
        Rgb32Float,
        Rgba32Uint,
        Rgba32Sint,
        Rgba32Float,
        A8Unorm,
        Stencil8,
        Depth16Unorm,
        Depth24Plus,
        Depth24PlusStencil8,
        Depth32Float,
        Depth32FloatStencil8,
        Bc1RgbaUnorm,
        Bc1RgbaUnormSrgb,
        Bc2RgbaUnorm,
        Bc2RgbaUnormSrgb,
        Bc3RgbaUnorm,
        Bc3RgbaUnormSrgb,
        Bc4RUnorm,
        Bc4RSnorm,
        Bc5RgUnorm,
        Bc5RgSnorm,
        Bc6hRgbUfloat,
        Bc6hRgbFloat,
        Bc7RgbaUnorm,
        Bc7RgbaUnormSrgb,
        Etc2Rgb8Unorm,
        Etc2Rgb8UnormSrgb,
        Etc2Rgba8Unorm,
        Etc2Rgba8UnormSrgb,
    ]
};

#[test]
fn a_copy_into_depth_reads_only_its_group_by_the_sources_kind() {
    use Format::*;
    // (destination, source, route): 32-bit float depth from itself or `r32float` as floats, from
    // `r32uint` and `r32sint` as the float's bits; 16-bit depth from itself or `r16unorm` as floats,
    // from `r16uint` as its unorm integers; 24-bit and combined formats only from themselves.
    let routes = [
        (Depth32Float, Depth32Float, DepthSource::Float),
        (Depth32Float, R32Float, DepthSource::Float),
        (Depth32Float, R32Uint, DepthSource::FloatBits),
        (Depth32Float, R32Sint, DepthSource::FloatBitsSigned),
        (
            Depth32FloatStencil8,
            Depth32FloatStencil8,
            DepthSource::Float,
        ),
        (Depth24Plus, Depth24Plus, DepthSource::Depth24),
        (
            Depth24PlusStencil8,
            Depth24PlusStencil8,
            DepthSource::Depth24,
        ),
        (Depth16Unorm, Depth16Unorm, DepthSource::Float),
        (Depth16Unorm, R16Unorm, DepthSource::Float),
        (Depth16Unorm, R16Uint, DepthSource::Unorm16),
    ];
    for dst in FORMATS {
        for src in FORMATS {
            let want = routes
                .iter()
                .find(|r| (r.0, r.1) == (dst, src))
                .map(|r| r.2);
            assert_eq!(DepthSource::of(src, dst), want, "{src:?} into {dst:?}");
        }
    }
}

#[test]
fn a_draw_reads_each_aspect_into_the_colour_format_of_its_bytes() {
    use Format::*;
    // Stencil of any format holding it into `r8uint`; 16-bit depth into `r16uint`, 24-bit into the
    // low bits of `r32uint`, 32-bit float depth's bits into `r32uint`.
    let reads = [
        (true, Stencil8, AspectRead::Stencil, R8Uint),
        (true, Depth24PlusStencil8, AspectRead::Stencil, R8Uint),
        (true, Depth32FloatStencil8, AspectRead::Stencil, R8Uint),
        (false, Depth16Unorm, AspectRead::Unorm16, R16Uint),
        (false, Depth24Plus, AspectRead::Unorm24, R32Uint),
        (false, Depth24PlusStencil8, AspectRead::Unorm24, R32Uint),
        (false, Depth32Float, AspectRead::Float, R32Uint),
        (false, Depth32FloatStencil8, AspectRead::Float, R32Uint),
    ];
    for stencil in [true, false] {
        for format in FORMATS {
            let want = reads
                .iter()
                .find(|r| (r.0, r.1) == (stencil, format))
                .map(|r| (r.2, r.3));
            assert_eq!(
                AspectRead::of(format, stencil),
                want,
                "{format:?} stencil {stencil}"
            );
        }
    }
}
