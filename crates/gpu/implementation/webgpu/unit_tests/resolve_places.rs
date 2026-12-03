//! A resolve writes the one level and layer of the destination its region names.
//!
//! A multisampled 4 by 4 source, cleared to a colour, is resolved into level 1, layer 2 of an 8
//! by 8 destination with 2 levels and 3 layers: that subresource holds the colour in every texel
//! (every sample of a cleared texel is the colour, so the average is too); every other level and
//! layer stays zero. Once in `rgba8unorm`, which WebGPU resolves, and once in `r32float`, which a
//! draw resolves (`ResolveByDraw`).
//!
//! Needs a GPU; `WEBGPU_API` as in unit_tests/scenes.rs.

use super::writes::device;

use wcontainers_gpu::{
    Gpu,
    draw::{ColorAttachment, LoadOp, PassDesc, StoreOp},
    error::DeviceStatus,
    format::{FORMAT_FACTS, Format},
    resource::{
        Extent, Origin, ReadSource, TextureDesc, TextureDimension, TextureRegion, TextureUsage,
        TextureViewDesc, ViewDimension,
    },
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
    let mut b = device();
    // (format, the clear colour's bits, the colour's bytes).
    let half = 0.5f32;
    let cases: [(Format, [u32; 4], Vec<u8>); 2] = [
        (
            Format::Rgba8Unorm,
            [1.0f32, half, 0.0, 1.0].map(f32::to_bits),
            vec![255, 128, 0, 255],
        ),
        (
            Format::R32Float,
            [0.25f32, 0.0, 0.0, 0.0].map(f32::to_bits),
            0.25f32.to_le_bytes().to_vec(),
        ),
    ];
    for (format, clear, colour) in cases {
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
                reinterpret: false,
            })
            .unwrap()
        };
        let src = made(&mut b, 4, 4, 1, 1, TextureUsage::RENDER);
        let dst = made(
            &mut b,
            8,
            1,
            2,
            3,
            TextureUsage::RENDER | TextureUsage::COPY_SRC,
        );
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
        b.resolve(&region(&src, 0, 0), &region(&dst, 1, 2), format);
        let texel = FORMAT_FACTS[format as usize].block.2 as usize;
        for mip in 0..2 {
            for layer in 0..3 {
                let side = 8 >> mip;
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
                let want = if (mip, layer) == (1, 2) {
                    colour.repeat(texels)
                } else {
                    vec![0; texels * texel]
                };
                assert_eq!(got, want, "{format:?} level {mip} layer {layer}");
            }
        }
        assert_eq!(b.status(), DeviceStatus::Ok, "{format:?}");
    }
}
