//! The bounds the arena generator (arena_ranges.rs) does not make.
//!
//! Vertex and index buffers bound past their end are refused before wgpu sees them, a read back of
//! bytes inside a word gives those bytes, and a read back finished into fewer bytes than it holds
//! gives the first of them and drops the rest.
//!
//! Needs a GPU; `WEBGPU_API` as in unit_tests/scenes.rs.

use super::{draw, scene};

use vstd::prelude::Ghost;
use wcontainers_gpu::HeldBytesMut;
use wcontainers_gpu::{
    Gpu, draw::DrawCall, draw::DrawRange, draw::IndexBinding, draw::VertexBinding,
    error::DeviceStatus, error::LossReason, format::Format, resource::BufferDesc,
    resource::BufferUsage, resource::Extent, resource::MapIntent, resource::Origin,
    resource::ReadSource, resource::TextureDesc, resource::TextureDimension,
    resource::TextureRegion, resource::TextureUsage, resource::WriteMode, state::IndexFormat,
    state::Topology,
};
use wcontainers_gpu_webgpu::WebGpu;
use wcontainers_memory_write_logs::memory_writer::MemoryWriter as _;
use wcontainers_memory_write_logs_atomic_invariant::MemoryWriter;
use wcontainers_volatile_bytes_exclusive_slice::ExclusiveSlice;

type Buf = <WebGpu as Gpu>::Buffer;
type Tex = <WebGpu as Gpu>::Texture;

/// Bytes of the pattern [`held`] gives.
const S: u64 = 256;

/// What a refused call leaves: the device reports an invalid command.
const REFUSED: DeviceStatus = DeviceStatus::Lost(LossReason::Error);

/// The first texel of [`texels`]; no buffer holds it.
const FIRST_TEXEL: u8 = 0xf0;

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

/// What buffer `k` holds before the call under test.
///
/// Each byte has `k` in the high four bits and its place in the low four.
fn held(k: u8) -> Vec<u8> {
    (0..S).map(|i| (k << 4) | (i as u8 & 15)).collect()
}

/// A buffer of its own of `size` bytes holding `held(7)` repeated, which copies may read and write.
fn other(b: &mut WebGpu, size: u64) -> Buf {
    let buffer = b
        .create_buffer(&BufferDesc {
            size,
            usage: BufferUsage::COPY_SRC | BufferUsage::COPY_DST | BufferUsage::READ_BACK,
            intent: MapIntent::Often,
        })
        .unwrap();
    let bytes: Vec<u8> = held(7).into_iter().cycle().take(size as usize).collect();
    b.write_buffer(&buffer, 0, &bytes, WriteMode::Ordered);
    buffer
}

/// Submits and waits for the GPU to finish everything.
///
/// [`Gpu::wait_read`] returns at once on a device a refused call has marked lost, so a read back
/// after one waits here.
fn settle(b: &mut WebGpu) {
    b.submit();
    b.device
        .poll(wgpu::PollType::wait_indefinitely())
        .expect("the GPU finishes");
}

/// The last encoder whose work used `buffer`: 0 while none has (encoders count from 1).
fn used_in(b: &WebGpu, buffer: &Buf) -> u64 {
    crate::buffer_of(b, buffer).unwrap().used_in.get()
}

fn read(b: &mut WebGpu, buffer: &Buf, offset: u64, size: u64) -> Vec<u8> {
    let rb = b
        .read_back(&ReadSource::Buffer {
            buffer,
            offset,
            size,
        })
        .unwrap();
    settle(b);
    let mut got = vec![0; size as usize];
    b.finish_read(rb, &mut got);
    got
}

/// An 8-bit texture of `width` by `height` and `layers`, its texels counting down from 0xf0.
fn texels(b: &mut WebGpu, width: u32, height: u32, layers: u32) -> (Tex, Vec<u8>) {
    let t = b
        .create_texture(&TextureDesc {
            dimension: TextureDimension::D2,
            format: Format::R8Uint,
            width,
            height,
            depth_or_layers: layers,
            mip_levels: 1,
            samples: 1,
            usage: TextureUsage::COPY_SRC | TextureUsage::COPY_DST,
            cube: false,
            reinterpret: false,
        })
        .unwrap();
    let bytes: Vec<u8> = (0..width * height * layers)
        .map(|i| FIRST_TEXEL - i as u8)
        .collect();
    b.write_texture(
        &at(&t),
        Extent {
            width,
            height,
            depth_or_layers: layers,
        },
        &bytes,
        width,
        height,
        WriteMode::Ordered,
    );
    (t, bytes)
}

fn at(texture: &Tex) -> TextureRegion<'_, WebGpu> {
    TextureRegion {
        texture,
        mip: 0,
        layer: 0,
        origin: Origin::default(),
        stencil: false,
    }
}

/// Bytes read back from inside a word come back as they are.
///
/// The buffer is one of its own, whose API buffer ends with it, and its last bytes are among them.
#[test]
fn read_backs_of_bytes_inside_a_word() {
    let mut b = device();
    let x = other(&mut b, 16);
    assert_eq!(read(&mut b, &x, 6, 3), held(7)[6..9]);
    assert_eq!(read(&mut b, &x, 13, 3), held(7)[13..16]);
    assert_eq!(read(&mut b, &x, 12, 4), held(7)[12..16]);
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// A draw of the triangle scene with its vertices bound at `vertex_offset`.
///
/// When given, an index buffer of three 16-bit indices is bound at `index_offset`. Answers the
/// encoders whose work last used the vertex and index buffers (0 for none), and the encoder the
/// draw was recorded in.
fn draw_at(b: &mut WebGpu, vertex_offset: u64, index_offset: Option<u64>) -> ((u64, u64), u64) {
    draw_of(b, vertex_offset, index_offset, 3)
}

/// [`draw_at`], of `count` vertices or indices.
fn draw_of(
    b: &mut WebGpu,
    vertex_offset: u64,
    index_offset: Option<u64>,
    count: u32,
) -> ((u64, u64), u64) {
    let p = draw::prepare(b, scene::Scene::Triangle, draw::Twist::None).unwrap();
    let t = draw::targets(b, None).unwrap();
    let indices = b
        .create_buffer(&BufferDesc {
            size: 6,
            usage: BufferUsage::INDEX | BufferUsage::COPY_DST,
            intent: MapIntent::Often,
        })
        .unwrap();
    b.write_buffer(&indices, 0, &[0, 0, 1, 0, 2, 0], WriteMode::Ordered);
    draw::begin(b, &t, true);
    let vertex_buffers = [Some(VertexBinding {
        buffer: &p.vertices,
        offset: vertex_offset,
    })];
    b.draw(&DrawCall {
        program: &p.program,
        blend: &p.blend,
        depth_stencil: &p.depth_stencil,
        raster: &p.raster,
        vertex_layout: &p.vertex_layout,
        bindings: [None; 4],
        vertex_buffers: &vertex_buffers,
        index: index_offset.map(|offset| IndexBinding {
            buffer: &indices,
            offset,
            format: IndexFormat::U16,
        }),
        topology: Topology::TriangleList,
        restart: false,
        viewports: &[],
        scissors: &[],
        blend_constant: [0; 4],
        stencil_reference: [0; 2],
        immediates: &[],
        range: match index_offset {
            Some(_) => DrawRange::Indexed {
                first: 0,
                count,
                base_vertex: 0,
                first_instance: 0,
                instances: 1,
            },
            None => DrawRange::Vertices {
                first: 0,
                count,
                first_instance: 0,
                instances: 1,
            },
        },
    });
    b.end_pass();
    let used = (used_in(b, &p.vertices), used_in(b, &indices));
    let now = b.serial;
    b.submit();
    (used, now)
}

#[test]
fn vertex_and_index_buffers_bound_past_their_end_are_refused() {
    // The triangle's 60 bytes of vertices, and 6 bytes of indices (8 in the API's buffer).
    let size = bytemuck::cast_slice::<_, u8>(&scene::TRIANGLE).len() as u64;
    let mut b = device();
    assert_eq!(draw_at(&mut b, size + 1, None).0, (0, 0));
    assert_eq!(b.status(), REFUSED, "vertices bound one byte past the end");
    for offset in [7, 9] {
        let mut b = device();
        assert_eq!(
            draw_at(&mut b, 0, Some(offset)).0,
            (0, 0),
            "indices at {offset}"
        );
        assert_eq!(
            b.status(),
            REFUSED,
            "indices bound past the end at {offset}"
        );
    }
    // Nothing is read past the end where a draw of nothing binds them there.
    let mut b = device();
    draw_of(&mut b, size, None, 0);
    draw_of(&mut b, 0, Some(6), 0);
    assert_eq!(b.status(), DeviceStatus::Ok, "bound at their end");
    draw_of(&mut b, 0, Some(6), 1);
    assert_eq!(b.status(), REFUSED, "an index past the end");
    let mut b = device();
    let (used, now) = draw_at(&mut b, 0, Some(0));
    assert_eq!(used, (now, now), "both buffers used by the draw's encoder");
    assert_eq!(b.status(), DeviceStatus::Ok, "the same draw bound at zero");
}

/// A uniform-only buffer written often given to a draw as its vertices, indices or arguments is refused.
///
/// Such a buffer lives in the uniform arena, here past its start (a second one), and [`BufferUsage`]
/// gives a draw's streams, indices and arguments only to buffers made with `VERTEX`, `INDEX` and
/// `INDIRECT`: each of the three draws leaves the device reporting an invalid command.
#[test]
fn uniform_only_buffers_given_as_draw_inputs_are_refused() {
    for input in ["vertices", "indices", "arguments"] {
        let mut b = device();
        let p = draw::prepare(&mut b, scene::Scene::Triangle, draw::Twist::None).unwrap();
        let t = draw::targets(&mut b, None).unwrap();
        let uniform = |b: &mut WebGpu| {
            b.create_buffer(&BufferDesc {
                size: 256,
                usage: BufferUsage::UNIFORM,
                intent: MapIntent::Often,
            })
            .unwrap()
        };
        let _first = uniform(&mut b);
        let second = uniform(&mut b);
        let own = [Some(VertexBinding {
            buffer: &p.vertices,
            offset: 0,
        })];
        let arena = [Some(VertexBinding {
            buffer: &second,
            offset: 0,
        })];
        let (vertex_buffers, index, range) = match input {
            "vertices" => (
                &arena,
                None,
                DrawRange::Vertices {
                    first: 0,
                    count: 3,
                    first_instance: 0,
                    instances: 1,
                },
            ),
            "indices" => (
                &own,
                Some(IndexBinding {
                    buffer: &second,
                    offset: 0,
                    format: IndexFormat::U16,
                }),
                DrawRange::Indexed {
                    first: 0,
                    count: 3,
                    base_vertex: 0,
                    first_instance: 0,
                    instances: 1,
                },
            ),
            _ => (
                &own,
                None,
                DrawRange::Indirect {
                    args: &second,
                    offset: 0,
                },
            ),
        };
        draw::begin(&mut b, &t, true);
        b.draw(&DrawCall {
            program: &p.program,
            blend: &p.blend,
            depth_stencil: &p.depth_stencil,
            raster: &p.raster,
            vertex_layout: &p.vertex_layout,
            bindings: [None; 4],
            vertex_buffers,
            index,
            topology: Topology::TriangleList,
            restart: false,
            viewports: &[],
            scissors: &[],
            blend_constant: [0; 4],
            stencil_reference: [0; 2],
            immediates: &[],
            range,
        });
        b.end_pass();
        settle(&mut b);
        assert_eq!(
            b.status(),
            REFUSED,
            "a uniform-only buffer as the draw's {input}"
        );
    }
}

/// A buffer of 16 bytes read back into 10 bytes gives the first 10, and into 20 keeps the last 4.
///
/// The same holds through `finish_read_into`.
#[test]
fn buffer_read_backs_finish_into_fewer_bytes_than_they_hold() {
    let mut b = device();
    let x = other(&mut b, 16);
    let want = &held(7)[..16];
    for len in [10, 20] {
        for into in [false, true] {
            let rb = b
                .read_back(&ReadSource::Buffer {
                    buffer: &x,
                    offset: 0,
                    size: 16,
                })
                .unwrap();
            b.submit();
            b.wait_read(&rb);
            let mut got = vec![0xcc; len];
            if into {
                let mut memory_writer = MemoryWriter::new();
                let mut guest = ExclusiveSlice::new(
                    got.as_mut_slice(),
                    Ghost::assume_new(),
                    &mut memory_writer,
                );
                b.finish_read_into(
                    rb,
                    HeldBytesMut {
                        bytes: &mut guest,
                        memory_writer: &mut memory_writer,
                    },
                );
            } else {
                b.finish_read(rb, &mut got);
            }
            let n = len.min(16);
            assert_eq!(got[..n], want[..n], "{len} bytes, into {into}");
            assert!(got[n..].iter().all(|&v| v == 0xcc), "{len} bytes past 16");
        }
    }
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// A texture of two rows of four read back into 6 bytes gives the first row and two more bytes.
///
/// The same holds through `finish_read_into`.
#[test]
fn texture_read_backs_finish_into_fewer_bytes_than_they_hold() {
    let mut b = device();
    let (t, bytes) = texels(&mut b, 4, 2, 1);
    let extent = Extent {
        width: 4,
        height: 2,
        depth_or_layers: 1,
    };
    for into in [false, true] {
        let rb = b
            .read_back(&ReadSource::Texture {
                region: at(&t),
                extent,
            })
            .unwrap();
        b.submit();
        b.wait_read(&rb);
        let mut got = vec![0; 6];
        if into {
            let mut memory_writer = MemoryWriter::new();
            let mut guest =
                ExclusiveSlice::new(got.as_mut_slice(), Ghost::assume_new(), &mut memory_writer);
            b.finish_read_into(
                rb,
                HeldBytesMut {
                    bytes: &mut guest,
                    memory_writer: &mut memory_writer,
                },
            );
        } else {
            b.finish_read(rb, &mut got);
        }
        assert_eq!(got, bytes[..6], "into {into}");
    }
    assert_eq!(b.status(), DeviceStatus::Ok);
}
