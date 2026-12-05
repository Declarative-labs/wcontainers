//! The interface's words given as WebGPU's words of the same meaning.
//!
//! The interface's words given as WebGPU's, each by what both name: a view's dimension, a blend
//! operation, the winding taken as the front, and the filter between mip levels.
//!
//! Needs no device.

use crate::convert::{blend_op, front_face, mip_filter, view_dimension};
use wcontainers_gpu::{
    resource::Filter, resource::ViewDimension, state::BlendOp, state::FrontFace,
};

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
