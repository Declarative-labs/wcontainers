//! The interface's words given as WebGPU's words of the same meaning.
//!
//! The interface's words given as WebGPU's, each by what both name: a view's dimension, a blend
//! operation, the winding taken as the front, the filter between mip levels, a texture's format
//! and a vertex attribute's format.
//!
//! Needs no device.

use crate::convert::{
    address, blend_factor, blend_op, compare, cull, fill, filter, front_face, index_format,
    mip_filter, stencil_face, texture_format, topology, vertex_format, view_dimension,
};
use serde::Deserialize;
use wcontainers_gpu::{
    format::FORMAT_COUNT, format::Format, resource::AddressMode, resource::CompareFn,
    resource::Filter, resource::ViewDimension, state::BlendFactor, state::BlendOp, state::CullMode,
    state::FillMode, state::FrontFace, state::IndexFormat, state::StencilFace, state::StencilOp,
    state::Topology, state::VertexFormat,
};

/// Every value of an interface enum, by its number.
fn all<T: for<'de> Deserialize<'de>>() -> Vec<T> {
    (0..)
        .map_while(|n| {
            T::deserialize(serde::de::value::U32Deserializer::<serde::de::value::Error>::new(n))
                .ok()
        })
        .collect()
}

/// A texture of each format is made in WebGPU's format of the same name.
///
/// Except: the two unsigned floats WebGPU names `ufloat`; ASTC 4 by 4 as WebGPU's block and
/// channel; and the formats WebGPU lacks, made in the wider format that holds them (packed.rs):
/// 8-bit alpha, the 16-bit packed ones and the two-pixel ones in `rgba8unorm`, BGRX in BGRA, and
/// the three-channel 32-bit ones in their four-channel twins.
#[test]
fn texture_formats_are_webgpus_of_the_same_name_or_the_one_holding_them() {
    use wgpu::TextureFormat as T;
    let astc = |channel| T::Astc {
        block: wgpu::AstcBlock::B4x4,
        channel,
    };
    let other = [
        (Format::Rg11b10Float, T::Rg11b10Ufloat),
        (Format::Rgb9e5Float, T::Rgb9e5Ufloat),
        (Format::Astc4x4Unorm, astc(wgpu::AstcChannel::Unorm)),
        (Format::Astc4x4UnormSrgb, astc(wgpu::AstcChannel::UnormSrgb)),
        (Format::A8Unorm, T::Rgba8Unorm),
        (Format::B5g6r5Unorm, T::Rgba8Unorm),
        (Format::Bgr5a1Unorm, T::Rgba8Unorm),
        (Format::Bgra4Unorm, T::Rgba8Unorm),
        (Format::Rgbg8Unorm, T::Rgba8Unorm),
        (Format::Grgb8Unorm, T::Rgba8Unorm),
        (Format::Bgrx8Unorm, T::Bgra8Unorm),
        (Format::Bgrx8UnormSrgb, T::Bgra8UnormSrgb),
        (Format::Rgb32Uint, T::Rgba32Uint),
        (Format::Rgb32Sint, T::Rgba32Sint),
        (Format::Rgb32Float, T::Rgba32Float),
    ];
    let every = all::<Format>();
    assert_eq!(every.len(), FORMAT_COUNT);
    for f in every {
        let want = match other.iter().find(|(o, _)| *o == f) {
            Some((_, t)) => format!("{t:?}"),
            None => format!("{f:?}"),
        };
        assert_eq!(
            texture_format(f).map(|t| format!("{t:?}")),
            Some(want),
            "{f:?}"
        );
    }
}

/// An attribute of each vertex format is read as WebGPU's format of the same name.
///
/// WebGPU names a single component without `x1`, and Direct3D 9's BGRA bytes `unorm8x4-bgra`.
/// WebGPU has no three-component 8 or 16-bit formats, no 10-10-10-2 integers, no 11-11-10 floats
/// and no BGRX: for those, none (the back end converts the stream).
#[test]
fn vertex_formats_are_webgpus_of_the_same_name() {
    use VertexFormat as V;
    let none = [
        V::Uint8x3,
        V::Sint8x3,
        V::Unorm8x3,
        V::Snorm8x3,
        V::Uint16x3,
        V::Sint16x3,
        V::Unorm16x3,
        V::Snorm16x3,
        V::Float16x3,
        V::Uint10_10_10_2,
        V::Float11_11_10,
        V::Bgrx8Unorm,
    ];
    for f in all::<VertexFormat>() {
        let ours = format!("{f:?}");
        let want = if none.contains(&f) {
            None
        } else if f == V::Bgra8Unorm {
            Some("Unorm8x4Bgra".to_owned())
        } else {
            Some(ours.strip_suffix("x1").unwrap_or(&ours).to_owned())
        };
        assert_eq!(vertex_format(f).map(|w| format!("{w:?}")), want, "{f:?}");
    }
}

#[test]
fn view_dimensions_are_webgpus_of_the_same_name() {
    use wgpu::TextureViewDimension as W;
    let rows = [
        (ViewDimension::D2, W::D2),
        (ViewDimension::D2Array, W::D2Array),
        (ViewDimension::Cube, W::Cube),
        (ViewDimension::CubeArray, W::CubeArray),
        (ViewDimension::D3, W::D3),
    ];
    for (ours, theirs) in rows {
        assert_eq!(view_dimension(ours), theirs, "{ours:?}");
    }
}

#[test]
fn blend_operations_are_webgpus_of_the_same_name() {
    use wgpu::BlendOperation as W;
    let rows = [
        (BlendOp::Add, W::Add),
        (BlendOp::Subtract, W::Subtract),
        (BlendOp::ReverseSubtract, W::ReverseSubtract),
        (BlendOp::Min, W::Min),
        (BlendOp::Max, W::Max),
    ];
    for (ours, theirs) in rows {
        assert_eq!(blend_op(ours), theirs, "{ours:?}");
    }
}

#[test]
fn front_faces_and_mip_filters_are_webgpus_of_the_same_name() {
    assert_eq!(front_face(FrontFace::Clockwise), wgpu::FrontFace::Cw);
    assert_eq!(
        front_face(FrontFace::CounterClockwise),
        wgpu::FrontFace::Ccw
    );
    assert_eq!(mip_filter(Filter::Nearest), wgpu::MipmapFilterMode::Nearest);
    assert_eq!(mip_filter(Filter::Linear), wgpu::MipmapFilterMode::Linear);
}

/// Each blend factor is WebGPU's of the same name; the constant's alpha alone WebGPU lacks (none).
#[test]
fn blend_factors_are_webgpus_of_the_same_name() {
    for f in all::<BlendFactor>() {
        let want = match f {
            BlendFactor::ConstantAlpha | BlendFactor::OneMinusConstantAlpha => None,
            _ => Some(format!("{f:?}")),
        };
        assert_eq!(blend_factor(f).map(|w| format!("{w:?}")), want, "{f:?}");
    }
}

/// Each comparison is WebGPU's compare function of the same name, and each stencil operation
/// WebGPU's of the same name, in every place of a stencil face (its test, and what it does on a
/// failed test, a failed depth test and a pass).
#[test]
fn comparisons_and_stencil_operations_are_webgpus_of_the_same_name() {
    for f in all::<CompareFn>() {
        assert_eq!(format!("{:?}", compare(f)), format!("{f:?}"));
    }
    let ops = all::<StencilOp>();
    for (i, &op) in ops.iter().enumerate() {
        let other = ops[(i + 1) % ops.len()];
        let third = ops[(i + 2) % ops.len()];
        let face = stencil_face(&StencilFace {
            compare: CompareFn::Less,
            fail: op,
            depth_fail: other,
            pass: third,
        });
        let name = |o: wgpu::StencilOperation| format!("{o:?}");
        assert_eq!(face.compare, wgpu::CompareFunction::Less);
        assert_eq!(
            [
                name(face.fail_op),
                name(face.depth_fail_op),
                name(face.pass_op)
            ],
            [
                format!("{op:?}"),
                format!("{other:?}"),
                format!("{third:?}")
            ]
        );
    }
}

/// Raster and draw words as WebGPU's of the same meaning: the culled face (none for no culling),
/// filled, outlined or dotted polygons, the topology (none for fans and loops, which WebGPU lacks),
/// 16 and 32-bit indices (none for 8-bit ones), the texel filter, and each addressing mode
/// (repeat, mirrored repeat, clamp to the edge; none for a border and mirroring once).
#[test]
fn raster_draw_and_sampler_words_are_webgpus_of_the_same_meaning() {
    use wgpu::PrimitiveTopology as P;
    assert_eq!(cull(CullMode::None), None);
    assert_eq!(cull(CullMode::Front), Some(wgpu::Face::Front));
    assert_eq!(cull(CullMode::Back), Some(wgpu::Face::Back));
    assert_eq!(fill(FillMode::Solid), wgpu::PolygonMode::Fill);
    assert_eq!(fill(FillMode::Line), wgpu::PolygonMode::Line);
    assert_eq!(fill(FillMode::Point), wgpu::PolygonMode::Point);
    let topologies = [
        (Topology::PointList, Some(P::PointList)),
        (Topology::LineList, Some(P::LineList)),
        (Topology::LineStrip, Some(P::LineStrip)),
        (Topology::TriangleList, Some(P::TriangleList)),
        (Topology::TriangleStrip, Some(P::TriangleStrip)),
        (Topology::TriangleFan, None),
        (Topology::LineLoop, None),
    ];
    for (ours, theirs) in topologies {
        assert_eq!(topology(ours), theirs, "{ours:?}");
    }
    assert_eq!(index_format(IndexFormat::U8), None);
    assert_eq!(
        index_format(IndexFormat::U16),
        Some(wgpu::IndexFormat::Uint16)
    );
    assert_eq!(
        index_format(IndexFormat::U32),
        Some(wgpu::IndexFormat::Uint32)
    );
    assert_eq!(filter(Filter::Nearest), wgpu::FilterMode::Nearest);
    assert_eq!(filter(Filter::Linear), wgpu::FilterMode::Linear);
    let modes = [
        (AddressMode::Repeat, Some(wgpu::AddressMode::Repeat)),
        (AddressMode::Mirror, Some(wgpu::AddressMode::MirrorRepeat)),
        (AddressMode::Clamp, Some(wgpu::AddressMode::ClampToEdge)),
        (AddressMode::Border, None),
        (AddressMode::MirrorOnce, None),
    ];
    for (ours, theirs) in modes {
        assert_eq!(address(ours), theirs, "{ours:?}");
    }
}
