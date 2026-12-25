//! Texture writes from bytes another party holds land as `write_texture` lands the caller's own:
//! each row at its pitch and each layer at its rows, ahead of recorded commands or in command order
//! as the mode asks, and in call order with writes of the caller's own bytes around them.
//!
//! Needs a GPU; `WEBGPU_API` as in unit_tests/scenes.rs.

use super::draw;

use vstd::prelude::Ghost;
use wcontainers_gpu::HeldBytes;
use wcontainers_gpu::{
    Gpu, error::DeviceStatus, error::LossReason, format::Format, resource::Extent,
    resource::Origin, resource::ReadSource, resource::TextureDesc, resource::TextureDimension,
    resource::TextureRegion, resource::TextureUsage, resource::WriteMode, slow::SlowPath,
};
use wcontainers_gpu_webgpu::WebGpu;
use wcontainers_memory_write_logs::memory_writer::MemoryWriter as _;
use wcontainers_memory_write_logs_atomic_invariant::MemoryWriter;
use wcontainers_volatile_bytes_exclusive_slice::ExclusiveSlice;

type Tex = <WebGpu as Gpu>::Texture;

fn device() -> WebGpu {
    let backends = match std::env::var("WEBGPU_API").as_deref() {
        Ok("dx12") => wgpu::Backends::DX12,
        Ok("vulkan") => wgpu::Backends::VULKAN,
        Ok("metal") => wgpu::Backends::METAL,
        _ => wgpu::Backends::PRIMARY,
    };
    pollster::block_on(draw::device(backends))
        .expect("a GPU adapter")
        .0
}

/// Two layers of two rows of four 8-bit texels.
const EXTENT: Extent = Extent {
    width: 4,
    height: 2,
    depth_or_layers: 2,
};
/// The caller's rows are 8 bytes apart and its layers 3 rows apart.
const PITCH: u32 = 8;
const ROWS: u32 = 3;
/// The bytes the extent covers at that pitch: 8 * (3 + 1) + 4.
const SPAN: usize = 36;

fn texture(b: &mut WebGpu) -> Tex {
    b.create_texture(&TextureDesc {
        dimension: TextureDimension::D2,
        format: Format::R8Uint,
        width: 4,
        height: 2,
        depth_or_layers: 2,
        mip_levels: 1,
        samples: 1,
        usage: TextureUsage::COPY_SRC | TextureUsage::COPY_DST,
        cube: false,
        reinterpret: false,
    })
    .unwrap()
}

fn whole(texture: &Tex) -> TextureRegion<'_, WebGpu> {
    TextureRegion {
        texture,
        mip: 0,
        layer: 0,
        origin: Origin::default(),
        stencil: false,
    }
}

/// Bytes at [`PITCH`] and [`ROWS`] whose texels are `first`, `first + 1`, ... in row order; the
/// bytes between rows hold 0xee, which no texel holds.
fn spaced(first: u8) -> (Vec<u8>, Vec<u8>) {
    let mut bytes = vec![0xee; SPAN];
    let mut texels = Vec::new();
    for layer in 0..2 {
        for row in 0..2 {
            let at = (layer * ROWS as usize + row) * PITCH as usize;
            for x in 0..4 {
                let v = first + texels.len() as u8;
                bytes[at + x] = v;
                texels.push(v);
            }
        }
    }
    (bytes, texels)
}

fn read(b: &mut WebGpu, texture: &Tex) -> Vec<u8> {
    let rb = b
        .read_back(&ReadSource::Texture {
            region: whole(texture),
            extent: EXTENT,
        })
        .unwrap();
    b.submit();
    b.wait_read(&rb);
    let mut got = vec![0; 16];
    b.finish_read(rb, &mut got);
    got
}

fn write_held(b: &mut WebGpu, texture: &Tex, bytes: &mut [u8], mode: WriteMode) {
    let mut memory_writer = MemoryWriter::new();
    let guest = ExclusiveSlice::new(bytes, Ghost::assume_new(), &mut memory_writer);
    b.write_texture_from(
        &whole(texture),
        EXTENT,
        HeldBytes {
            bytes: &guest,
            memory_writer: &mut memory_writer,
        },
        PITCH,
        ROWS,
        mode,
    );
}

/// Ahead of recorded commands, from the lead encoder: the texels land at their rows and layers,
/// and every byte given counts as a texture byte written, as the caller's own do.
#[test]
fn held_texels_land_at_their_rows_and_layers() {
    let mut b = device();
    let t = texture(&mut b);
    let (mut bytes, texels) = spaced(1);
    let before = b.counters().texture_bytes;
    write_held(&mut b, &t, &mut bytes, WriteMode::Ordered);
    assert_eq!(b.counters().texture_bytes - before, SPAN as u64);
    assert_eq!(read(&mut b, &t), texels);
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// Writes of held bytes and of the caller's own into one texture before a submit land in call
/// order, whichever comes first.
#[test]
fn held_and_owned_texel_writes_land_in_call_order() {
    let mut b = device();
    let (held_first, owned_first) = (texture(&mut b), texture(&mut b));
    let (mut held, _) = spaced(1);
    let (owned, owned_texels) = spaced(40);
    write_held(&mut b, &held_first, &mut held.clone(), WriteMode::Ordered);
    b.write_texture(
        &whole(&held_first),
        EXTENT,
        &owned,
        PITCH,
        ROWS,
        WriteMode::Ordered,
    );
    b.write_texture(
        &whole(&owned_first),
        EXTENT,
        &owned,
        PITCH,
        ROWS,
        WriteMode::Ordered,
    );
    write_held(&mut b, &owned_first, &mut held, WriteMode::Ordered);
    assert_eq!(read(&mut b, &held_first), owned_texels, "held, then owned");
    assert_eq!(read(&mut b, &owned_first), spaced(1).1, "owned, then held");
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// A texture recorded work reads: an ordered write lands after that work and before the work
/// recorded after it; so does a discard, which gives the texture fresh storage for the later work.
#[test]
fn held_texel_writes_keep_command_order() {
    for mode in [WriteMode::Ordered, WriteMode::Discard] {
        let mut b = device();
        let (t, early, late) = (texture(&mut b), texture(&mut b), texture(&mut b));
        let (mut first, _) = spaced(1);
        let (mut second, second_texels) = spaced(40);
        write_held(&mut b, &t, &mut first, WriteMode::Ordered);
        b.submit();
        b.copy_texture(&whole(&t), &whole(&early), EXTENT);
        write_held(&mut b, &t, &mut second, mode);
        b.copy_texture(&whole(&t), &whole(&late), EXTENT);
        assert_eq!(read(&mut b, &early), spaced(1).1, "{mode:?}: before");
        assert_eq!(read(&mut b, &late), second_texels, "{mode:?}: after");
        assert_eq!(b.status(), DeviceStatus::Ok);
    }
}

/// Held bytes fewer than the extent covers at its pitch are refused, and the texture keeps its
/// texels.
#[test]
fn held_texels_fewer_than_the_extent_are_refused() {
    let mut b = device();
    let t = texture(&mut b);
    let (mut bytes, texels) = spaced(1);
    write_held(&mut b, &t, &mut bytes, WriteMode::Ordered);
    b.submit();
    let (short, _) = spaced(40);
    write_held(
        &mut b,
        &t,
        &mut short[..SPAN - 1].to_vec(),
        WriteMode::Ordered,
    );
    assert_eq!(b.status(), DeviceStatus::Lost(LossReason::Error));
    let rb = b
        .read_back(&ReadSource::Texture {
            region: whole(&t),
            extent: EXTENT,
        })
        .unwrap();
    // The device is marked lost, so `wait_read` returns at once: wait for the GPU itself.
    b.submit();
    b.device
        .poll(wgpu::PollType::wait_indefinitely())
        .expect("the GPU finishes");
    let mut got = vec![0; 16];
    b.finish_read(rb, &mut got);
    assert_eq!(got, texels);
}

/// A format the device holds wider (`b5g6r5unorm`, held as `rgba8unorm`): texels another party
/// holds are converted as the caller's own are, and read back in the guest's format as written.
#[test]
fn held_texels_of_a_converted_format_read_back_as_written() {
    let mut b = device();
    let t = b
        .create_texture(&TextureDesc {
            dimension: TextureDimension::D2,
            format: Format::B5g6r5Unorm,
            width: 4,
            height: 2,
            depth_or_layers: 1,
            mip_levels: 1,
            samples: 1,
            usage: TextureUsage::COPY_SRC | TextureUsage::COPY_DST,
            cube: false,
            reinterpret: false,
        })
        .unwrap();
    let extent = Extent {
        width: 4,
        height: 2,
        depth_or_layers: 1,
    };
    // 16-bit texels, rows 10 bytes apart: 0xee in the 2 bytes between.
    let mut bytes = vec![0xee; 18];
    let mut texels = Vec::new();
    for row in 0..2 {
        for x in 0..8 {
            let v = ((row * 8 + x) as u8).wrapping_mul(17).wrapping_add(3);
            bytes[row * 10 + x] = v;
            texels.push(v);
        }
    }
    let mut memory_writer = MemoryWriter::new();
    let guest = ExclusiveSlice::new(
        bytes.as_mut_slice(),
        Ghost::assume_new(),
        &mut memory_writer,
    );
    b.write_texture_from(
        &whole(&t),
        extent,
        HeldBytes {
            bytes: &guest,
            memory_writer: &mut memory_writer,
        },
        10,
        2,
        WriteMode::Ordered,
    );
    let rb = b
        .read_back(&ReadSource::Texture {
            region: whole(&t),
            extent,
        })
        .unwrap();
    b.submit();
    b.wait_read(&rb);
    let mut got = vec![0; 16];
    b.finish_read(rb, &mut got);
    assert_eq!(got, texels);
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// A level three texels wide of the formats holding two texels to a block, each row ending in half a block: every row reads
/// back as written (the last block of each says its one green twice).
#[test]
fn rows_ending_inside_a_pair_of_texels_read_back_as_written() {
    for (format, last) in [
        (Format::Rgbg8Unorm, [[5, 6, 7, 6], [45, 46, 47, 46]]),
        (Format::Grgb8Unorm, [[6, 5, 6, 7], [46, 45, 46, 47]]),
    ] {
        let mut b = device();
        let desc = TextureDesc {
            dimension: TextureDimension::D2,
            format,
            width: 6,
            height: 4,
            depth_or_layers: 1,
            mip_levels: 2,
            samples: 1,
            usage: TextureUsage::COPY_SRC | TextureUsage::COPY_DST | TextureUsage::SAMPLE,
            cube: false,
            reinterpret: false,
        };
        let t = b.create_texture(&desc).unwrap();
        let level = TextureRegion {
            mip: 1,
            ..whole(&t)
        };
        let extent = Extent {
            width: 3,
            height: 2,
            depth_or_layers: 1,
        };
        let rows = [[1, 2, 3, 4], last[0], [41, 42, 43, 44], last[1]].concat();
        b.write_texture(&level, extent, &rows, 8, 2, WriteMode::Ordered);
        let source = ReadSource::Texture {
            region: level,
            extent,
        };
        let mut got = [0; 16];
        b.read_back_now(&source, &mut got).unwrap();
        assert_eq!(got, rows[..], "{format:?}");
        assert_eq!(b.status(), DeviceStatus::Ok, "{format:?}");
    }
}

/// Rows longer than the 4 KiB parts held bytes are moved in (4400 bytes, so the last part of each
/// is 304), at a pitch with a gap: every texel lands.
#[test]
fn held_rows_longer_than_a_part_land_whole() {
    const WIDTH: u32 = 4400;
    const ROW_PITCH: usize = 4500;
    let mut b = device();
    let t = b
        .create_texture(&TextureDesc {
            dimension: TextureDimension::D2,
            format: Format::R8Uint,
            width: WIDTH,
            height: 2,
            depth_or_layers: 1,
            mip_levels: 1,
            samples: 1,
            usage: TextureUsage::COPY_SRC | TextureUsage::COPY_DST,
            cube: false,
            reinterpret: false,
        })
        .unwrap();
    let extent = Extent {
        width: WIDTH,
        height: 2,
        depth_or_layers: 1,
    };
    let mut bytes = vec![0xee; ROW_PITCH + WIDTH as usize];
    let mut texels = Vec::new();
    for row in 0..2 {
        for x in 0..WIDTH as usize {
            let v = ((row * 7 + x) % 251) as u8;
            bytes[row * ROW_PITCH + x] = v;
            texels.push(v);
        }
    }
    let mut memory_writer = MemoryWriter::new();
    let guest = ExclusiveSlice::new(
        bytes.as_mut_slice(),
        Ghost::assume_new(),
        &mut memory_writer,
    );
    b.write_texture_from(
        &whole(&t),
        extent,
        HeldBytes {
            bytes: &guest,
            memory_writer: &mut memory_writer,
        },
        ROW_PITCH as u32,
        2,
        WriteMode::Ordered,
    );
    let rb = b
        .read_back(&ReadSource::Texture {
            region: whole(&t),
            extent,
        })
        .unwrap();
    b.submit();
    b.wait_read(&rb);
    let mut got = vec![0; texels.len()];
    b.finish_read(rb, &mut got);
    assert!(got == texels, "the texels read back differ");
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// From the queue, layers further apart than their rows are packed together first, once a write
/// (`RowsRepacked`): not for layers right after each other, nor for one layer whatever its rows.
#[test]
fn owned_layers_further_apart_than_their_rows_are_packed_together_once() {
    let mut b = device();
    let t = texture(&mut b);
    let repacked = |b: &mut WebGpu| b.slow_paths().counts[SlowPath::RowsRepacked as usize];
    let (apart, texels) = spaced(1);
    b.write_texture(&whole(&t), EXTENT, &apart, PITCH, ROWS, WriteMode::Ordered);
    assert_eq!(repacked(&mut b), 1, "two layers three rows apart");
    assert_eq!(read(&mut b, &t), texels);
    // The same texels with the layers two rows apart, right after each other.
    let mut close = apart[..PITCH as usize * 2].to_vec();
    close.extend_from_slice(&apart[PITCH as usize * ROWS as usize..]);
    b.write_texture(&whole(&t), EXTENT, &close, PITCH, 2, WriteMode::Ordered);
    assert_eq!(repacked(&mut b), 1, "two layers right after each other");
    let one = Extent {
        depth_or_layers: 1,
        ..EXTENT
    };
    b.write_texture(&whole(&t), one, &apart, PITCH, ROWS, WriteMode::Ordered);
    assert_eq!(repacked(&mut b), 1, "one layer");
    assert_eq!(read(&mut b, &t), texels);
    assert_eq!(b.status(), DeviceStatus::Ok);
}
