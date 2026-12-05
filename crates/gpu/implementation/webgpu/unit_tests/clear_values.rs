//! Colour clears keep their bits, drawn only where they must be.
//!
//! Colour clears keep every bit of their value, and are drawn only where the API's clear would
//! change it.
//!
//! An integer clear is drawn (`IntegerClearByDraw`) only where the API clears through a 32-bit
//! float (Direct3D 12: wgpu's `float_clears`) and a channel's magnitude is past 2^24, the largest a
//! float holds exactly; a float clear is drawn (`FloatBitsClearByDraw`) where a 32-bit float
//! channel is subnormal or NaN, whose bits the API's clear may change. Here both routes are run:
//! the device as made (Vulkan, clearing through doubles), and the same device told it clears
//! through floats, as Direct3D 12 does.
//!
//! Needs a GPU; `WEBGPU_API` as in unit_tests/scenes.rs.

use super::draw;
use super::writes::device;

use wcontainers_gpu::{
    Gpu,
    draw::{ColorAttachment, LoadOp, PassDesc, StoreOp},
    error::DeviceStatus,
    format::Format,
    resource::{Extent, Origin, ReadSource, TextureRegion, TextureUsage},
    slow::SlowPath,
};
use wcontainers_gpu_webgpu::WebGpu;

/// Clears a target and answers its words and the clears drawn.
///
/// Clears a 2 by 2 target of `format` to `bits` and answers its texels' words and the clears drawn
/// (integer, float).
fn clear(b: &mut WebGpu, format: Format, bits: [u32; 4]) -> (Vec<u32>, (u64, u64)) {
    let usage = TextureUsage::RENDER | TextureUsage::COPY_SRC;
    let (t, view) = draw::texture_2d(b, format, 2, 2, usage).unwrap();
    let count = |b: &mut WebGpu| {
        let c = &b.slow_paths().counts;
        (
            c[SlowPath::IntegerClearByDraw as usize],
            c[SlowPath::FloatBitsClearByDraw as usize],
        )
    };
    let before = count(b);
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
        load: LoadOp::Clear(bits),
        store: StoreOp::Store,
    });
    b.begin_pass(&pass);
    b.end_pass();
    let after = count(b);
    let source = ReadSource::Texture {
        region: TextureRegion {
            texture: &t,
            mip: 0,
            layer: 0,
            origin: Origin::default(),
            stencil: false,
        },
        extent: Extent {
            width: 2,
            height: 2,
            depth_or_layers: 1,
        },
    };
    let rb = b.read_back(&source).unwrap();
    b.submit();
    b.wait_read(&rb);
    let mut bytes = vec![0; 64];
    b.finish_read(rb, &mut bytes);
    let words = bytes
        .as_chunks::<4>()
        .0
        .iter()
        .map(|c| u32::from_le_bytes(*c))
        .collect();
    (words, (after.0 - before.0, after.1 - before.1))
}

#[test]
fn clears_keep_their_bits_and_are_drawn_only_where_needed() {
    let past = (1u32 << 24) + 1;
    let negative = |v: i32| v as u32;
    // (format, bits, drawn through floats as (integer, float), drawn through doubles).
    let cases: [(Format, [u32; 4], (u64, u64), (u64, u64)); 7] = [
        (Format::Rgba32Uint, [1, 2, 3, 1 << 24], (0, 0), (0, 0)),
        (Format::Rgba32Uint, [1, 2, 3, past], (1, 0), (0, 0)),
        (Format::Rgba32Uint, [u32::MAX, 0, 7, 9], (1, 0), (0, 0)),
        (
            Format::Rgba32Sint,
            [negative(-5), 7, negative(-(1 << 24)), 1 << 24],
            (0, 0),
            (0, 0),
        ),
        (
            Format::Rgba32Sint,
            [negative(-5), 7, negative(i32::MIN), negative(i32::MAX)],
            (1, 0),
            (0, 0),
        ),
        (
            Format::Rgba32Float,
            [0x0000_0001, 0, 0, 0x3f80_0000],
            (0, 1),
            (0, 1),
        ),
        (
            Format::Rgba32Float,
            [0x7fc1_2345, 0, 0, 0x3f80_0000],
            (0, 1),
            (0, 1),
        ),
    ];
    let mut b = device();
    let native = b.float_clears;
    for floats in [false, true] {
        b.float_clears = floats;
        for (format, bits, through_floats, through_doubles) in cases {
            let (words, drawn) = clear(&mut b, format, bits);
            assert_eq!(
                words,
                bits.repeat(4),
                "{format:?} {bits:x?} through floats {floats}"
            );
            let want = if floats {
                through_floats
            } else {
                through_doubles
            };
            assert_eq!(
                drawn, want,
                "{format:?} {bits:x?} drawn, through floats {floats}"
            );
        }
    }
    b.float_clears = native;
    assert_eq!(b.status(), DeviceStatus::Ok);
}
