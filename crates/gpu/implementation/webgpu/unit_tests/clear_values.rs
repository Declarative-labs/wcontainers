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
    draw::{AspectOps, ColorAttachment, DepthAttachment, LoadOp, PassDesc, StoreOp},
    error::DeviceStatus,
    format::Format,
    resource::{
        Extent, Origin, ReadSource, TextureDesc, TextureDimension, TextureRegion, TextureUsage,
        TextureViewDesc, ViewDimension,
    },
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
pub(super) fn clears_keep_their_bits_and_are_drawn_only_where_needed() {
    let past = (1u32 << 24) + 1;
    let negative = |v: i32| v as u32;
    // (format, bits, drawn through floats as (integer, float), drawn through doubles).
    let cases: [(Format, [u32; 4], (u64, u64), (u64, u64)); 9] = [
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
        (Format::Rgba32Sint, [past, 0, 0, 0], (1, 0), (0, 0)),
        (
            Format::Rgba32Sint,
            [0, negative(-(1 << 24) - 1), 0, 0],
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

/// A clear by a draw is made for the pass it is in: of one sample, beside a depth, and of four samples, whose average is what is not a
/// number too.
#[test]
pub(super) fn a_clear_drawn_meets_the_pass_it_is_in() {
    let mut b = device();
    b.float_clears = true;
    let none = [0x7fc1_2345, 0, 0, 0x3f80_0000];
    let texture = |b: &mut WebGpu, format, samples, usage| {
        let desc = TextureDesc {
            dimension: TextureDimension::D2,
            format,
            width: 2,
            height: 2,
            depth_or_layers: 1,
            mip_levels: 1,
            samples,
            usage,
            cube: false,
            reinterpret: false,
        };
        let made = b.create_texture(&desc).unwrap();
        let whole = TextureViewDesc {
            format,
            dimension: ViewDimension::D2,
            base_mip: 0,
            mip_count: 1,
            base_layer: 0,
            layer_count: 1,
            stencil: false,
        };
        let view = b.create_view(&made, &whole).unwrap();
        (made, view)
    };
    let drawn = |b: &mut WebGpu| b.slow_paths().counts[SlowPath::FloatBitsClearByDraw as usize];
    for (samples, deep) in [(1, false), (1, true), (4, false), (1, false)] {
        let usage = TextureUsage::RENDER | TextureUsage::COPY_SRC;
        let (told, single) = texture(&mut b, Format::R32Float, 1, usage);
        let own = (samples > 1).then(|| {
            let usage = TextureUsage::RENDER | TextureUsage::SAMPLE;
            texture(&mut b, Format::R32Float, samples, usage)
        });
        let depth = deep.then(|| texture(&mut b, Format::Depth32Float, samples, usage));
        let mut pass = PassDesc {
            colors: Default::default(),
            depth: depth.as_ref().map(|(_, view)| DepthAttachment {
                view,
                depth: Some(AspectOps {
                    load: LoadOp::Clear(0.5f32.to_bits()),
                    store: StoreOp::Store,
                    read_only: false,
                }),
                stencil: None,
            }),
            empty: None,
            occlusion: None,
        };
        pass.colors[0] = Some(ColorAttachment {
            view: own.as_ref().map_or(&single, |(_, view)| view),
            depth_slice: 0,
            resolve: own.is_some().then_some(&single),
            load: LoadOp::Clear(none),
            store: StoreOp::Store,
        });
        let before = drawn(&mut b);
        b.begin_pass(&pass);
        b.end_pass();
        assert_eq!(drawn(&mut b), before + 1, "{samples} samples, {deep}");
        let source = ReadSource::Texture {
            region: TextureRegion {
                texture: &told,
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
        let mut bytes = [0; 16];
        b.read_back_now(&source, &mut bytes).unwrap();
        assert_eq!(b.status(), DeviceStatus::Ok, "{samples} samples, {deep}");
        let texels = bytes.as_chunks().0.iter().map(|t| f32::from_le_bytes(*t));
        assert!(
            texels.into_iter().all(f32::is_nan),
            "{samples} samples, {deep}"
        );
    }
}

/// Each target of a pass is cleared by its own format and value, and a clear drawn into one target
/// writes no other: target 0 (`rgba32float`) cleared to (0.5, 0.25, 2, 1) by the API, target 1
/// (`rgba32uint`) to a value past 2^24 by a draw (through floats), target 2 (`rgba32float`)
/// cleared to a NaN by a draw. Each reads back its own clear, with one integer and one float clear
/// drawn, and the depth beside them its own.
#[test]
pub(super) fn each_target_is_cleared_by_its_own_format_and_value() {
    let mut b = device();
    let native = b.float_clears;
    b.float_clears = true;
    let usage = TextureUsage::RENDER | TextureUsage::COPY_SRC;
    let cases = [
        (
            Format::Rgba32Float,
            [0.5f32, 0.25, 2.0, 1.0].map(f32::to_bits),
        ),
        (Format::Rgba32Uint, [1, 2, 3, (1 << 24) + 1]),
        (Format::Rgba32Float, [0x7fc1_2345, 0, 0, 0x3f80_0000]),
    ];
    let made: Vec<_> = cases
        .iter()
        .map(|(format, _)| draw::texture_2d(&mut b, *format, 2, 2, usage).unwrap())
        .collect();
    let count = |b: &mut WebGpu| {
        let c = &b.slow_paths().counts;
        (
            c[SlowPath::IntegerClearByDraw as usize],
            c[SlowPath::FloatBitsClearByDraw as usize],
        )
    };
    let before = count(&mut b);
    let mut pass = PassDesc {
        colors: Default::default(),
        depth: None,
        empty: None,
        occlusion: None,
    };
    for (i, ((_, view), (_, bits))) in made.iter().zip(&cases).enumerate() {
        pass.colors[i] = Some(ColorAttachment {
            view,
            depth_slice: 0,
            resolve: None,
            load: LoadOp::Clear(*bits),
            store: StoreOp::Store,
        });
    }
    let depth = Format::Depth32Float;
    let (kept, view) = draw::texture_2d(&mut b, depth, 2, 2, usage).unwrap();
    pass.depth = Some(DepthAttachment {
        view: &view,
        depth: Some(AspectOps {
            load: LoadOp::Clear(0.5f32.to_bits()),
            store: StoreOp::Store,
            read_only: false,
        }),
        stencil: None,
    });
    b.begin_pass(&pass);
    b.end_pass();
    let after = count(&mut b);
    assert_eq!((after.0 - before.0, after.1 - before.1), (1, 1), "drawn");
    let whole = |texture| ReadSource::Texture {
        region: TextureRegion {
            texture,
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
    let mut depths = vec![0; 16];
    b.read_back_now(&whole(&kept), &mut depths).unwrap();
    assert_eq!(depths, 0.5f32.to_le_bytes().repeat(4), "depth");
    for ((t, _), (format, bits)) in made.iter().zip(&cases) {
        let mut bytes = vec![0; 64];
        b.read_back_now(&whole(t), &mut bytes).unwrap();
        let words: Vec<u32> = bytes
            .as_chunks::<4>()
            .0
            .iter()
            .map(|c| u32::from_le_bytes(*c))
            .collect();
        assert_eq!(words, bits.repeat(4), "{format:?}");
    }
    b.float_clears = native;
    assert_eq!(b.status(), DeviceStatus::Ok);
}
