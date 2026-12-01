//! Every call that turns a guest's offset into a place in a buffer keeps to that buffer's bytes.
//!
//! Uniform-only buffers written often share one API buffer, each in a slice of its own (memory.rs
//! `Arena`), so a range past one's end would reach the next one's bytes, which WebGPU's own checks
//! cannot see. Each such call is refused when its range ends one byte or four bytes past the end, or
//! when offset plus length passes 2^64, and the buffers on either side keep every byte; a range
//! starting at zero or ending exactly at the end lands in the buffer alone. A read back finished into
//! fewer bytes than it holds gives the first of them and drops the rest.
//!
//! Needs a GPU; `WEBGPU_API` as in unit_tests/scenes.rs.

use super::{draw, scene};

use core::cell::RefCell;
use wcontainers_gpu::{
    Gpu, draw::ColorAttachment, draw::DrawCall, draw::DrawRange, draw::IndexBinding, draw::LoadOp,
    draw::PassDesc, draw::StoreOp, draw::VertexBinding, error::DeviceStatus, error::GpuError,
    error::LossReason, format::Format, resource::BindingEntry, resource::BindingResource,
    resource::BufferDesc, resource::BufferRange, resource::BufferUsage,
    resource::CopyBufferTexture, resource::Extent, resource::MapIntent, resource::Origin,
    resource::QueryKind, resource::ReadSource, resource::TextureDesc, resource::TextureDimension,
    resource::TextureRegion, resource::TextureUsage, resource::WriteMode, shader::StageSet,
    state::IndexFormat, state::Topology,
};
use wcontainers_gpu_webgpu::WebGpu;

type Buf = <WebGpu as Gpu>::Buffer;
type Tex = <WebGpu as Gpu>::Texture;

/// Bytes of each arena buffer: one whole slice, so the next buffer starts at its end.
const S: u64 = 256;

/// What a refused call leaves: the device reports an invalid command.
const REFUSED: DeviceStatus = DeviceStatus::Lost(LossReason::Error);

/// Ranges (offset, length) ending one byte past the end, four bytes past it, and past 2^64.
const PAST: [(u64, u64); 3] = [(S - 1, 2), (S - 4, 8), (u64::MAX - 1, 4)];

/// The byte every call under test writes; no buffer holds it before.
const NEW: u8 = 0xf5;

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

/// What buffer `k` holds before the call under test: `k` in the high four bits, the place in the
/// low four, so no two buffers below 15 share a byte and none holds [`NEW`].
fn held(k: u8) -> Vec<u8> {
    (0..S).map(|i| (k << 4) | (i as u8 & 15)).collect()
}

/// A device and three uniform buffers written often, each holding `held(k)`, which lie in a row in
/// one API buffer.
fn arena() -> (WebGpu, [Buf; 3]) {
    let mut b = device();
    assert_eq!(
        S % u64::from(b.caps().limits.min_uniform_offset_alignment),
        0
    );
    let bufs = [0, 1, 2].map(|k| {
        let buffer = b
            .create_buffer(&BufferDesc {
                size: S,
                usage: BufferUsage::UNIFORM,
                intent: MapIntent::Often,
            })
            .unwrap();
        b.write_buffer(&buffer, 0, &held(k), WriteMode::Ordered);
        buffer
    });
    let objs = bufs
        .each_ref()
        .map(|buffer| crate::buffer_of(&b, buffer).unwrap());
    assert!(objs.iter().all(|o| o.in_arena));
    assert_eq!(objs[1].base.get(), objs[0].base.get() + S);
    assert_eq!(objs[2].base.get(), objs[1].base.get() + S);
    assert_eq!(objs[0].storage.get(), objs[2].storage.get());
    (b, bufs)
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

/// Submits and waits for the GPU to finish everything: [`Gpu::wait_read`] returns at once on a device
/// a refused call has marked lost, so a read back after one waits here.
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

fn contents(b: &mut WebGpu, bufs: &[Buf; 3]) -> [Vec<u8>; 3] {
    bufs.each_ref().map(|buffer| read(b, buffer, 0, S))
}

/// `held(1)` with `bytes` at `at`.
fn middle_with(at: usize, bytes: &[u8]) -> Vec<u8> {
    let mut want = held(1);
    want[at..at + bytes.len()].copy_from_slice(bytes);
    want
}

/// Runs `call` on a fresh arena's middle buffer for each range of [`PAST`]: it is refused and the
/// three buffers keep every byte.
fn refused_each(what: &str, call: impl Fn(&mut WebGpu, &[Buf; 3], u64, u64)) {
    for (offset, len) in PAST {
        let (mut b, bufs) = arena();
        call(&mut b, &bufs, offset, len);
        assert_eq!(b.status(), REFUSED, "{what} of {len} bytes at {offset}");
        assert_eq!(used_in(&b, &bufs[1]), 0, "{what} recorded work");
        assert_eq!(
            contents(&mut b, &bufs),
            [held(0), held(1), held(2)],
            "{what} of {len} bytes at {offset} changed a buffer"
        );
    }
}

#[test]
fn writes_past_a_buffers_end_are_refused() {
    refused_each("write_buffer", |b, bufs, offset, len| {
        b.write_buffer(
            &bufs[1],
            offset,
            &vec![NEW; len as usize],
            WriteMode::Ordered,
        );
    });
    refused_each("write_buffer_from", |b, bufs, offset, len| {
        let mut bytes = vec![NEW; len as usize];
        let guest = RefCell::new(bytes.as_mut_slice());
        b.write_buffer_from(&bufs[1], offset, &guest, WriteMode::Ordered);
    });
}

#[test]
fn writes_at_a_buffers_ends_land_in_it_alone() {
    let (mut b, bufs) = arena();
    b.write_buffer(&bufs[1], 0, &[NEW; 4], WriteMode::Ordered);
    let mut bytes = [NEW; 3];
    let guest = RefCell::new(&mut bytes[..]);
    b.write_buffer_from(&bufs[1], S - 3, &guest, WriteMode::Ordered);
    let mut want = middle_with(0, &[NEW; 4]);
    want[S as usize - 3..].copy_from_slice(&[NEW; 3]);
    assert_eq!(contents(&mut b, &bufs), [held(0), want, held(2)]);
    assert_eq!(b.status(), DeviceStatus::Ok);
}

#[test]
fn copies_into_or_out_of_past_a_buffers_end_are_refused() {
    refused_each("copy_buffer into", |b, bufs, offset, len| {
        let src = other(b, 16);
        b.copy_buffer(&src, 0, &bufs[1], offset, len);
    });
    for (offset, len) in PAST {
        let (mut b, bufs) = arena();
        let dst = other(&mut b, 16);
        b.copy_buffer(&bufs[1], offset, &dst, 0, len);
        assert_eq!(b.status(), REFUSED, "copy_buffer out of {len} at {offset}");
        assert_eq!(used_in(&b, &bufs[1]), 0, "copy_buffer out of recorded work");
        assert_eq!(read(&mut b, &dst, 0, 16), held(7)[..16], "the destination");
        assert_eq!(contents(&mut b, &bufs), [held(0), held(1), held(2)]);
    }
}

#[test]
fn copies_at_a_buffers_ends_take_its_bytes_alone() {
    let (mut b, bufs) = arena();
    let x = other(&mut b, 16);
    b.copy_buffer(&x, 0, &bufs[1], 0, 2);
    b.copy_buffer(&x, 4, &bufs[1], S - 3, 3);
    b.copy_buffer(&bufs[2], 0, &x, 8, 1);
    b.copy_buffer(&bufs[1], S - 1, &x, 9, 1);
    let mut want = middle_with(0, &held(7)[..2]);
    want[S as usize - 3..].copy_from_slice(&held(7)[4..7]);
    let mut x_want = held(7)[..16].to_vec();
    x_want[8] = held(2)[0];
    // The middle buffer's last byte is the one the second copy put there.
    x_want[9] = held(7)[6];
    assert_eq!(read(&mut b, &x, 0, 16), x_want);
    assert_eq!(contents(&mut b, &bufs), [held(0), want, held(2)]);
    assert_eq!(b.status(), DeviceStatus::Ok);
}

#[test]
fn clears_past_a_buffers_end_are_refused() {
    refused_each("clear_buffer", |b, bufs, offset, len| {
        b.clear_buffer(&bufs[1], offset, len, &[NEW]);
    });
}

#[test]
fn clears_at_a_buffers_ends_land_in_it_alone() {
    let (mut b, bufs) = arena();
    b.clear_buffer(&bufs[1], 0, 2, &[NEW]);
    b.clear_buffer(&bufs[1], S - 1, 1, &[NEW]);
    let mut want = middle_with(0, &[NEW; 2]);
    want[S as usize - 1] = NEW;
    assert_eq!(contents(&mut b, &bufs), [held(0), want, held(2)]);
    assert_eq!(b.status(), DeviceStatus::Ok);
}

#[test]
fn read_backs_past_a_buffers_end_are_refused() {
    for (offset, size) in PAST {
        let (mut b, bufs) = arena();
        let got = b.read_back(&ReadSource::Buffer {
            buffer: &bufs[1],
            offset,
            size,
        });
        assert!(
            matches!(got, Err(GpuError::Invalid(_))),
            "a read back of {size} at {offset}: {got:?}"
        );
    }
    let (mut b, bufs) = arena();
    assert_eq!(read(&mut b, &bufs[1], 0, 3), held(1)[..3]);
    assert_eq!(read(&mut b, &bufs[1], S - 3, 3), held(1)[S as usize - 3..]);
    // A buffer of its own, whose API buffer ends with it: bytes from inside a word, its last ones
    // among them.
    let x = other(&mut b, 16);
    assert_eq!(read(&mut b, &x, 6, 3), held(7)[6..9]);
    assert_eq!(read(&mut b, &x, 13, 3), held(7)[13..16]);
    assert_eq!(read(&mut b, &x, 12, 4), held(7)[12..16]);
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// An 8-bit texture of `width` by `height` and `layers`, its texels numbered from [`NEW`] down.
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
        .map(|i| NEW - i as u8)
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

fn read_texture(b: &mut WebGpu, t: &Tex, extent: Extent) -> Vec<u8> {
    let rb = b
        .read_back(&ReadSource::Texture {
            region: at(t),
            extent,
        })
        .unwrap();
    settle(b);
    let mut got = vec![0; (extent.width * extent.height * extent.depth_or_layers) as usize];
    b.finish_read(rb, &mut got);
    got
}

const ROW: Extent = Extent {
    width: 4,
    height: 1,
    depth_or_layers: 1,
};

/// Two rows of four in each of two layers, rows 8 bytes apart and layers 3 rows apart in the
/// buffer: the copy covers 8 * (3 + 1) + 4 = 36 bytes from its offset.
const LAYERS: Extent = Extent {
    width: 4,
    height: 2,
    depth_or_layers: 2,
};
const LAYERS_PITCH: u32 = 8;
const LAYERS_ROWS: u32 = 3;
const LAYERS_BYTES: u64 = 36;

#[test]
fn texture_copies_past_a_buffers_end_are_refused() {
    // A row of 4 bytes ending one and four bytes past the end, and past 2^64.
    let rows = [S - 3, S, u64::MAX - 1];
    for offset in rows {
        let (mut b, bufs) = arena();
        let (t, _) = texels(&mut b, 4, 1, 1);
        b.copy_texture_to_buffer(
            &at(&t),
            &CopyBufferTexture {
                buffer: &bufs[1],
                offset,
                row_pitch: 4,
                rows_per_layer: 1,
            },
            ROW,
        );
        assert_eq!(b.status(), REFUSED, "a copy into the buffer at {offset}");
        assert_eq!(
            used_in(&b, &bufs[1]),
            0,
            "a copy into the buffer recorded work"
        );
        assert_eq!(contents(&mut b, &bufs), [held(0), held(1), held(2)]);
    }
    for offset in rows {
        let (mut b, bufs) = arena();
        let (t, bytes) = texels(&mut b, 4, 1, 1);
        b.copy_buffer_to_texture(
            &CopyBufferTexture {
                buffer: &bufs[1],
                offset,
                row_pitch: 4,
                rows_per_layer: 1,
            },
            &at(&t),
            ROW,
        );
        assert_eq!(b.status(), REFUSED, "a copy from the buffer at {offset}");
        assert_eq!(
            used_in(&b, &bufs[1]),
            0,
            "a copy from the buffer recorded work"
        );
        assert_eq!(read_texture(&mut b, &t, ROW), bytes, "the texture");
    }
    // Rows and layers apart: the last byte one past the end.
    let (mut b, bufs) = arena();
    let (t, _) = texels(&mut b, 4, 2, 2);
    b.copy_texture_to_buffer(
        &at(&t),
        &CopyBufferTexture {
            buffer: &bufs[1],
            offset: S - LAYERS_BYTES + 1,
            row_pitch: LAYERS_PITCH,
            rows_per_layer: LAYERS_ROWS,
        },
        LAYERS,
    );
    assert_eq!(
        b.status(),
        REFUSED,
        "a copy of layers one byte past the end"
    );
    assert_eq!(used_in(&b, &bufs[1]), 0, "a copy of layers recorded work");
    assert_eq!(contents(&mut b, &bufs), [held(0), held(1), held(2)]);
    // Pitches whose product passes 2^64 (2^31 bytes a row, 2^31 rows a layer, five layers).
    let (mut b, bufs) = arena();
    let (t, _) = texels(&mut b, 4, 1, 5);
    b.copy_texture_to_buffer(
        &at(&t),
        &CopyBufferTexture {
            buffer: &bufs[1],
            offset: 0,
            row_pitch: 1 << 31,
            rows_per_layer: 1 << 31,
        },
        Extent {
            width: 4,
            height: 1,
            depth_or_layers: 5,
        },
    );
    assert_eq!(b.status(), REFUSED, "a copy whose layers lie past 2^64");
    assert_eq!(used_in(&b, &bufs[1]), 0, "a copy past 2^64 recorded work");
    assert_eq!(contents(&mut b, &bufs), [held(0), held(1), held(2)]);
}

#[test]
fn texture_copies_at_a_buffers_ends_land_in_it_alone() {
    let (mut b, bufs) = arena();
    let (t, bytes) = texels(&mut b, 4, 2, 2);
    b.copy_texture_to_buffer(
        &at(&t),
        &CopyBufferTexture {
            buffer: &bufs[1],
            offset: S - LAYERS_BYTES,
            row_pitch: LAYERS_PITCH,
            rows_per_layer: LAYERS_ROWS,
        },
        LAYERS,
    );
    let (one, _) = texels(&mut b, 4, 1, 1);
    b.copy_texture_to_buffer(
        &at(&one),
        &CopyBufferTexture {
            buffer: &bufs[1],
            offset: 0,
            row_pitch: 4,
            rows_per_layer: 1,
        },
        ROW,
    );
    // Each row of four lands at its pitch and layer; the bytes between keep what they held.
    let mut want = middle_with(0, &bytes[..4]);
    let start = (S - LAYERS_BYTES) as usize;
    for (k, row) in bytes.chunks(4).enumerate() {
        let (layer, r) = (k / 2, k % 2);
        let place = start + (layer * LAYERS_ROWS as usize + r) * LAYERS_PITCH as usize;
        want[place..place + 4].copy_from_slice(row);
    }
    assert_eq!(contents(&mut b, &bufs), [held(0), want, held(2)]);
    // And from the buffer's last four bytes into a texture.
    b.copy_buffer_to_texture(
        &CopyBufferTexture {
            buffer: &bufs[2],
            offset: S - 4,
            row_pitch: 4,
            rows_per_layer: 1,
        },
        &at(&one),
        ROW,
    );
    assert_eq!(read_texture(&mut b, &one, ROW), held(2)[S as usize - 4..]);
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// An occlusion set of two queries, each begun and ended in a pass that draws nothing, so each
/// counts zero samples.
fn zero_queries(b: &mut WebGpu) -> <WebGpu as Gpu>::QuerySet {
    let set = b.create_query_set(QueryKind::OcclusionAny, 2).unwrap();
    let t = draw::targets(b, None).unwrap();
    let mut pass = PassDesc {
        colors: Default::default(),
        depth: None,
        empty: None,
        occlusion: Some(&set),
    };
    pass.colors[0] = Some(ColorAttachment {
        view: &t.color_view,
        depth_slice: 0,
        resolve: None,
        load: LoadOp::Clear(scene::CLEAR.map(f32::to_bits)),
        store: StoreOp::Store,
    });
    b.begin_pass(&pass);
    for i in 0..2 {
        b.begin_query(i);
        b.end_query();
    }
    b.end_pass();
    set
}

#[test]
fn query_results_past_a_buffers_end_are_refused() {
    // Results are 8 bytes at multiples of 8: two from the last 8 bytes end 8 past the end.
    for (offset, count) in [(S - 8, 2), (u64::MAX - 7, 1)] {
        let (mut b, bufs) = arena();
        let set = zero_queries(&mut b);
        let got = b.resolve_queries(&set, 0, count, &bufs[1], offset);
        assert!(
            matches!(got, Err(GpuError::Invalid(_))),
            "{count} results at {offset}: {got:?}"
        );
        assert_eq!(contents(&mut b, &bufs), [held(0), held(1), held(2)]);
    }
    let (mut b, bufs) = arena();
    let set = zero_queries(&mut b);
    b.resolve_queries(&set, 0, 1, &bufs[1], 0).unwrap();
    b.resolve_queries(&set, 1, 1, &bufs[1], S - 8).unwrap();
    let mut want = middle_with(0, &[0; 8]);
    want[S as usize - 8..].copy_from_slice(&[0; 8]);
    assert_eq!(contents(&mut b, &bufs), [held(0), want, held(2)]);
    assert_eq!(b.status(), DeviceStatus::Ok);
}

#[test]
fn bindings_past_a_buffers_end_are_refused() {
    let (mut b, bufs) = arena();
    fn entry(range: BufferRange<&Buf>, storage: bool) -> BindingEntry<'_, WebGpu> {
        BindingEntry {
            binding: 0,
            stages: StageSet::FRAGMENT,
            resource: if storage {
                BindingResource::StorageBuffer {
                    range,
                    writable: true,
                }
            } else {
                BindingResource::UniformBuffer(range)
            },
        }
    }
    let range = |offset, size| BufferRange {
        buffer: &bufs[1],
        offset,
        size,
    };
    // Offsets are multiples of 256 and storage sizes multiples of 4, as the interface asks.
    for (offset, size) in [(0, S + 1), (0, S + 4), (u64::MAX - 255, 256)] {
        let got = b.create_binding_set(&[entry(range(offset, size), false)]);
        assert!(
            matches!(got, Err(GpuError::Invalid(_))),
            "a uniform binding of {size} at {offset}"
        );
    }
    let got = b.create_binding_set(&[entry(range(0, S + 4), true)]);
    assert!(
        matches!(got, Err(GpuError::Invalid(_))),
        "a storage binding"
    );
    assert!(b.create_binding_set(&[entry(range(0, S), false)]).is_ok());
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// A draw of the triangle scene with its vertices bound at `vertex_offset`, and, when given, an
/// index buffer of three 16-bit indices bound at `index_offset`; answers the encoders whose work
/// last used the vertex and index buffers (0 for none), and the encoder the draw was recorded in.
fn draw_at(b: &mut WebGpu, vertex_offset: u64, index_offset: Option<u64>) -> ((u64, u64), u64) {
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
                count: 3,
                base_vertex: 0,
                first_instance: 0,
                instances: 1,
            },
            None => DrawRange::Vertices {
                first: 0,
                count: 3,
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
    let mut b = device();
    let (used, now) = draw_at(&mut b, 0, Some(0));
    assert_eq!(used, (now, now), "both buffers used by the draw's encoder");
    assert_eq!(b.status(), DeviceStatus::Ok, "the same draw bound at zero");
}

/// A buffer of 16 bytes, read back whole into 10 bytes and into 20: the first 10 land, and past the
/// 16 the longer destination keeps what it held; the same through `finish_read_into`.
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
                let mut guest = RefCell::new(got.as_mut_slice());
                b.finish_read_into(rb, &mut guest);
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

/// A texture of two rows of four, read back into 6 bytes: the first row and the start of the
/// second land; the same through `finish_read_into`.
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
            let mut guest = RefCell::new(got.as_mut_slice());
            b.finish_read_into(rb, &mut guest);
        } else {
            b.finish_read(rb, &mut got);
        }
        assert_eq!(got, bytes[..6], "into {into}");
    }
    assert_eq!(b.status(), DeviceStatus::Ok);
}
