//! A resolve writes the one level and layer of the destination its region names.
//!
//! Multisampled sources of 4 by 4 and 2 by 2, cleared to a colour, are resolved into level 0,
//! layer 1 and level 1, layer 2 of a 4 by 4 destination with 2 levels and 3 layers: those
//! subresources hold the colour in every texel
//! (every sample of a cleared texel is the colour, so the average is too); every other level and
//! layer stays zero. In `rgba8unorm`, which WebGPU resolves, also in its sRGB twin (every sample
//! the same, so the twin's average is the same bytes); and in `r32float`, which a draw resolves
//! (`ResolveByDraw`) on a device with only WebGPU's guaranteed format features, where it is drawn
//! into multisampled but not resolved.
//!
//! Needs a GPU; `WEBGPU_API` as in unit_tests/scenes.rs.

use super::draw;

use wcontainers_gpu::{
    Gpu,
    draw::{ColorAttachment, LoadOp, PassDesc, StoreOp},
    error::DeviceStatus,
    format::{FORMAT_FACTS, Format},
    resource::{
        Extent, Origin, ReadSource, TextureDesc, TextureDimension, TextureRegion, TextureUsage,
        TextureViewDesc, ViewDimension,
    },
    slow::SlowPath,
};
use wcontainers_gpu_webgpu::WebGpu;

type B = WebGpu;

fn region(texture: &<B as Gpu>::Texture, mip: u32, layer: u32) -> TextureRegion<'_, B> {
    TextureRegion {
        texture,
        mip,
        layer,
        origin: Origin::default(),
        stencil: false,
    }
}

#[test]
fn a_resolve_writes_only_the_level_and_layer_it_names() {
    let mut b = pollster::block_on(draw::device_without(
        &draw::instance(wgpu::Backends::all()),
        wgpu::Features::TEXTURE_ADAPTER_SPECIFIC_FORMAT_FEATURES,
    ))
    .unwrap()
    .0;
    // (format, the format resolved in, the clear colour's bits, the colour's bytes, by a draw).
    let half = 0.5f32;
    let orange = [1.0f32, half, 0.0, 1.0].map(f32::to_bits);
    let cases: [(Format, Format, [u32; 4], Vec<u8>, bool); 3] = [
        (
            Format::Rgba8Unorm,
            Format::Rgba8Unorm,
            orange,
            vec![255, 128, 0, 255],
            false,
        ),
        (
            Format::Rgba8Unorm,
            Format::Rgba8UnormSrgb,
            orange,
            vec![255, 128, 0, 255],
            false,
        ),
        (
            Format::R32Float,
            Format::R32Float,
            [0.25f32, 0.0, 0.0, 0.0].map(f32::to_bits),
            0.25f32.to_le_bytes().to_vec(),
            true,
        ),
    ];
    for (format, resolved_in, clear, colour, by_draw) in cases {
        let made = |b: &mut B, side, samples, mips, layers, usage| {
            b.create_texture(&TextureDesc {
                dimension: TextureDimension::D2,
                format,
                width: side,
                height: side,
                depth_or_layers: layers,
                mip_levels: mips,
                samples,
                usage,
                cube: false,
                reinterpret: resolved_in != format,
            })
            .unwrap()
        };
        let dst = made(
            &mut b,
            4,
            1,
            2,
            3,
            TextureUsage::RENDER | TextureUsage::COPY_SRC,
        );
        // Sources of level 0's size and of level 1's, each resolved into its level.
        for (side, mip, layer) in [(4, 0, 1), (2, 1, 2)] {
            let src = made(&mut b, side, 4, 1, 1, TextureUsage::RENDER);
            let view = b
                .create_view(
                    &src,
                    &TextureViewDesc {
                        format,
                        dimension: ViewDimension::D2,
                        base_mip: 0,
                        mip_count: 1,
                        base_layer: 0,
                        layer_count: 1,
                        stencil: false,
                    },
                )
                .unwrap();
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
                load: LoadOp::Clear(clear),
                store: StoreOp::Store,
            });
            b.begin_pass(&pass);
            b.end_pass();
            let drawn = |b: &mut B| b.slow_paths().counts[SlowPath::ResolveByDraw as usize];
            let before = drawn(&mut b);
            b.resolve(&region(&src, 0, 0), &region(&dst, mip, layer), resolved_in);
            assert_eq!(
                drawn(&mut b) - before,
                u64::from(by_draw),
                "{format:?} by a draw"
            );
        }
        let texel = FORMAT_FACTS[format as usize].block.2 as usize;
        for mip in 0..2 {
            for layer in 0..3 {
                let side = 4 >> mip;
                let texels = (side * side) as usize;
                let source = ReadSource::Texture {
                    region: region(&dst, mip, layer),
                    extent: Extent {
                        width: side,
                        height: side,
                        depth_or_layers: 1,
                    },
                };
                let rb = b.read_back(&source).unwrap();
                b.submit();
                b.wait_read(&rb);
                let mut got = vec![0; texels * texel];
                b.finish_read(rb, &mut got);
                let want = if [(0, 1), (1, 2)].contains(&(mip, layer)) {
                    colour.repeat(texels)
                } else {
                    vec![0; texels * texel]
                };
                assert_eq!(
                    got, want,
                    "{format:?} in {resolved_in:?} level {mip} layer {layer}"
                );
            }
        }
        assert_eq!(b.status(), DeviceStatus::Ok, "{format:?}");
    }
}
