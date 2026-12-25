//! Objects destroyed while recorded work still uses them.
//!
//! The interface's `destroy` lets the caller give up a handle at once: work already recorded keeps
//! its own hold on the object, so it still runs at the next submit and the device stays working.
#![cfg(not(target_arch = "wasm32"))]

use vstd::prelude::Ghost;
use wcontainers_gpu::HeldBytes;
use wcontainers_memory_write_logs::memory_writer::MemoryWriter as _;
use wcontainers_memory_write_logs_atomic_invariant::MemoryWriter;
use wcontainers_volatile_bytes_exclusive_slice::ExclusiveSlice;

use wcontainers_gpu::{
    Gpu, Object, StandaloneGpu,
    error::DeviceStatus,
    format::Format,
    resource::{
        Extent, Origin, ReadSource, TextureDesc, TextureDimension, TextureRegion, TextureUsage,
        WriteMode,
    },
};
use wcontainers_gpu_webgpu::{WebGpu, WebGpuConfig};

fn device() -> WebGpu {
    <WebGpu as StandaloneGpu>::new(WebGpuConfig {
        backends: wgpu::Backends::PRIMARY,
        lavapipe: true,
        software: false,
        required: wgpu::Features::empty(),
        without: wgpu::Features::empty(),
    })
    .expect("a WebGPU adapter")
}

fn texture(b: &mut WebGpu) -> <WebGpu as Gpu>::Texture {
    b.create_texture(&TextureDesc {
        dimension: TextureDimension::D2,
        format: Format::Rgba8Unorm,
        width: 4,
        height: 4,
        depth_or_layers: 1,
        mip_levels: 1,
        samples: 1,
        usage: TextureUsage::COPY_DST | TextureUsage::COPY_SRC,
        cube: false,
        reinterpret: false,
    })
    .expect("create_texture")
}

fn whole(texture: &<WebGpu as Gpu>::Texture) -> TextureRegion<'_, WebGpu> {
    TextureRegion {
        texture,
        mip: 0,
        layer: 0,
        origin: Origin::default(),
        stencil: false,
    }
}

const EXTENT: Extent = Extent {
    width: 4,
    height: 4,
    depth_or_layers: 1,
};

/// Two textures are written from bytes another party holds before any command uses them, so the
/// copies are recorded ahead of every command; one is destroyed before the submit. The submit runs
/// the other's copy (it reads back the bytes written) and the device stays working.
#[test]
fn a_texture_written_ahead_and_destroyed_before_the_submit_leaves_the_device_working() {
    let mut b = device();
    let (gone, kept) = (texture(&mut b), texture(&mut b));
    let mut bytes: Vec<u8> = (0..64u8).map(|i| i.wrapping_mul(37) ^ 0x5a).collect();
    let expected = bytes.clone();
    let mut memory_writer = MemoryWriter::new();
    let guest = ExclusiveSlice::new(
        bytes.as_mut_slice(),
        Ghost::assume_new(),
        &mut memory_writer,
    );
    b.write_texture_from(
        &whole(&gone),
        EXTENT,
        HeldBytes {
            bytes: &guest,
            memory_writer: &mut memory_writer,
        },
        16,
        4,
        WriteMode::Ordered,
    );
    b.write_texture_from(
        &whole(&kept),
        EXTENT,
        HeldBytes {
            bytes: &guest,
            memory_writer: &mut memory_writer,
        },
        16,
        4,
        WriteMode::Ordered,
    );
    b.destroy(Object::Texture(gone));
    let fence = b.submit();
    b.wait_fence(&fence);
    let mut got = vec![0u8; 64];
    b.read_back_now(
        &ReadSource::Texture {
            region: whole(&kept),
            extent: EXTENT,
        },
        &mut got,
    )
    .expect("read_back_now");
    assert_eq!(got, expected, "the kept texture's copy ran");
    assert_eq!(b.status(), DeviceStatus::Ok);
}
