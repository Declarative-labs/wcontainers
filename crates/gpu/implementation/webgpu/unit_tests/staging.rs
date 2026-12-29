//! The storage renames give up and the rings bytes are staged in, each stated against a model.
//!
//! Each model is what the code's own documentation promises.
//!
//! The pool (memory.rs `Pool`) frees storage once the work of the serial it was retired in has
//! completed, and a buffer or texture destroyed gives back the storage its renames made: free
//! storage of its key is destroyed at once, the rest as it becomes free. The staging ring
//! (memory.rs `Ring`) hands out regions at multiples of 256 bytes, starts again from its beginning
//! after each submit, and is replaced by one twice as large (or as large as the region) when a
//! region does not fit. A clear with a non-zero pattern stages one block of 64 KiB of it at most.
//!
//! Needs a GPU; `WEBGPU_API` as in unit_tests/scenes.rs.

use super::draw;

use crate::memory::{
    PATTERN_BLOCK, Pool, RING_ALIGN, RING_SIZE, Ring, STAGING_USAGE, Spare, SpareBufferKey,
    SpareKey,
};
use std::collections::HashMap;
use wcontainers_gpu::{
    Gpu, Object, error::DeviceStatus, format::Format, resource::BufferDesc, resource::BufferUsage,
    resource::Extent, resource::MapIntent, resource::Origin, resource::ReadSource,
    resource::TextureDesc, resource::TextureDimension, resource::TextureRegion,
    resource::TextureUsage, resource::TextureViewDesc, resource::ViewDimension,
    resource::WriteMode,
};
use wcontainers_gpu_webgpu::WebGpu;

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

/// Whether `buffer` is destroyed: WebGPU refuses a queue write into a destroyed buffer.
fn destroyed(b: &WebGpu, buffer: &wgpu::Buffer) -> bool {
    let scope = b.device.push_error_scope(wgpu::ErrorFilter::Validation);
    b.queue.write_buffer(buffer, 0, &[0; 4]);
    pollster::block_on(scope.pop()).is_some()
}

/// A small generator of the steps, so every run takes the same ones.
struct Steps(u64);

impl Steps {
    fn below(&mut self, n: u64) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 33) % n
    }
}

/// The pool as its documentation states it, holding the numbers of the buffers made.
#[derive(Default)]
struct Model {
    /// Each retired buffer as (serial, buffer, key), in the order retired.
    retired: Vec<(u64, usize, u64)>,
    /// The buffers free to take, by key, the last taken first.
    free: HashMap<u64, Vec<usize>>,
    /// Storage owed back by key.
    owed: HashMap<u64, u64>,
}

impl Model {
    fn reclaim(&mut self, completed: u64, gone: &mut [bool]) -> u64 {
        let mut dropped = 0;
        let mut kept = Vec::new();
        for (serial, n, key) in self.retired.drain(..) {
            if serial > completed {
                kept.push((serial, n, key));
                continue;
            }
            let owed = self.owed.entry(key).or_default();
            if *owed > 0 {
                *owed -= 1;
                gone[n] = true;
                dropped += 1;
            } else {
                self.free.entry(key).or_default().push(n);
            }
        }
        self.retired = kept;
        dropped
    }

    fn give_back(&mut self, key: u64, spares: u64, gone: &mut [bool]) -> u64 {
        let free = self.free.entry(key).or_default();
        let now = spares.min(free.len() as u64);
        for _ in 0..now {
            let n = free.pop().expect("counted");
            gone[n] = true;
        }
        *self.owed.entry(key).or_default() += spares - now;
        now
    }
}

/// Seeded steps on the pool and on a model of it answer alike and destroy the same storage.
///
/// Storage retired at a serial is free only once that serial has completed; taking storage gives
/// back the last freed of its key; giving back storage destroys free storage of its key at once
/// and the rest of what is owed as it becomes free. Every answer (storage taken, how much was
/// destroyed) is the model's, and at each check exactly the storage the model destroyed is
/// destroyed.
#[test]
pub(super) fn the_pool_frees_and_destroys_storage_as_its_model_does() {
    let b = device();
    let sizes = [16u64, 32, 48];
    let mut pool = Pool::default();
    let mut model = Model::default();
    let mut made: Vec<wgpu::Buffer> = Vec::new();
    let mut gone: Vec<bool> = Vec::new();
    let mut taken: Vec<usize> = Vec::new();
    let mut steps = Steps(0x5eed_f900);
    let mut serial = 1;
    for step in 0..600 {
        match steps.below(10) {
            0..=3 => {
                let size = sizes[steps.below(3) as usize];
                let buffer = b.device.create_buffer(&wgpu::BufferDescriptor {
                    label: None,
                    size,
                    usage: wgpu::BufferUsages::COPY_DST,
                    mapped_at_creation: false,
                });
                pool.retire(serial, Spare::Buffer(buffer.clone()));
                model.retired.push((serial, made.len(), size));
                made.push(buffer);
                gone.push(false);
            }
            4 => serial += 1 + steps.below(2),
            5 | 6 => {
                let completed = steps.below(serial + 1);
                let want = model.reclaim(completed, &mut gone);
                assert_eq!(
                    pool.reclaim(completed),
                    want,
                    "step {step}: reclaim {completed}"
                );
            }
            7 | 8 => {
                let size = sizes[steps.below(3) as usize];
                let key = SpareKey::Buffer(SpareBufferKey {
                    size,
                    usage: wgpu::BufferUsages::COPY_DST.bits(),
                });
                let want = model.free.entry(size).or_default().pop();
                let got = pool.take(key);
                match (got, want) {
                    (None, None) => {}
                    (Some(Spare::Buffer(got)), Some(n)) => {
                        assert!(got == made[n], "step {step}: took another buffer of {size}");
                        taken.push(n);
                    }
                    (got, want) => panic!(
                        "step {step}: took {:?}, the model {want:?}",
                        got.map(|_| "storage")
                    ),
                }
            }
            _ => {
                let size = sizes[steps.below(3) as usize];
                let spares = steps.below(4);
                let key = SpareKey::Buffer(SpareBufferKey {
                    size,
                    usage: wgpu::BufferUsages::COPY_DST.bits(),
                });
                let want = model.give_back(size, spares, &mut gone);
                assert_eq!(
                    pool.give_back(key, spares),
                    want,
                    "step {step}: give back {spares} of {size}"
                );
            }
        }
        if step % 100 == 99 {
            for (n, buffer) in made.iter().enumerate() {
                assert_eq!(destroyed(&b, buffer), gone[n], "step {step}: buffer {n}");
            }
        }
    }
    let destroyed_count = gone.iter().filter(|g| **g).count();
    eprintln!(
        "pool: {} buffers made, {destroyed_count} destroyed, {} taken",
        made.len(),
        taken.len()
    );
    assert!(
        destroyed_count > 20 && taken.len() > 20,
        "the steps reached too little"
    );
    assert!(
        taken.iter().all(|n| !gone[*n]),
        "storage taken was destroyed"
    );
}

/// The staging ring's regions, its growth, and its start again after a submit.
///
/// Regions start at multiples of 256 bytes in the order asked; a region that does not fit makes a
/// ring twice as large, or as large as the region when that is larger; a submit starts the ring
/// again from its beginning, keeping its buffer.
#[test]
fn the_staging_ring_doubles_and_starts_again_after_a_submit() {
    let b = device();
    let mut slot: Option<Ring> = None;
    let mut made = 0;
    let region = |slot: &mut Option<Ring>, size: u64, made: &mut u64| {
        Ring::region(slot, &b.device, size, STAGING_USAGE, made)
    };
    let (first, at) = region(&mut slot, 100, &mut made);
    assert_eq!((at, first.size(), made), (0, RING_SIZE, 1));
    let (buffer, at) = region(&mut slot, 300, &mut made);
    assert!(buffer == first);
    assert_eq!((at, made), (RING_ALIGN, 1));
    // 256 + 512 bytes are taken; a region of the rest fills the ring exactly.
    let rest = RING_SIZE - 3 * RING_ALIGN;
    let (buffer, at) = region(&mut slot, rest, &mut made);
    assert!(buffer == first);
    assert_eq!((at, made), (3 * RING_ALIGN, 1));
    // Four bytes more do not fit: a ring twice as large.
    let (second, at) = region(&mut slot, 4, &mut made);
    assert!(second != first);
    assert_eq!((at, second.size(), made), (0, 2 * RING_SIZE, 2));
    slot.as_mut().expect("a ring").submitted();
    let (buffer, at) = region(&mut slot, 2 * RING_SIZE, &mut made);
    assert!(buffer == second, "the submit did not start the ring again");
    assert_eq!((at, made), (0, 2));
    slot.as_mut().expect("a ring").submitted();
    // A region larger than twice the ring makes a ring of its own size, in whole 256 bytes.
    let large = 5 * RING_SIZE + 1;
    let (third, at) = region(&mut slot, large, &mut made);
    assert_eq!(
        (at, third.size(), made),
        (0, large.next_multiple_of(RING_ALIGN), 3)
    );
}

/// Frames that each stage more than half the ring take one ring: each submit starts it again.
#[test]
fn frames_staging_most_of_the_ring_take_one_ring() {
    let mut b = device();
    let buffer = b
        .create_buffer(&BufferDesc {
            size: RING_SIZE,
            usage: BufferUsage::COPY_SRC | BufferUsage::COPY_DST | BufferUsage::READ_BACK,
            intent: MapIntent::Rarely,
        })
        .unwrap();
    let other = b
        .create_buffer(&BufferDesc {
            size: 16,
            usage: BufferUsage::COPY_DST,
            intent: MapIntent::Rarely,
        })
        .unwrap();
    let rings = b.counters().staging_rings;
    let part = (RING_SIZE * 3 / 4) as usize;
    for frame in 0..3u8 {
        // A copy reading the buffer is recorded first, so the write is staged behind it.
        b.copy_buffer(&buffer, 0, &other, 0, 16);
        let bytes = vec![frame + 1; part];
        b.write_buffer(&buffer, 0, &bytes, WriteMode::Ordered);
        let mut got = vec![0; part];
        b.read_back_now(
            &ReadSource::Buffer {
                buffer: &buffer,
                offset: 0,
                size: part as u64,
            },
            &mut got,
        )
        .unwrap();
        assert!(got == bytes, "frame {frame}");
    }
    assert_eq!(b.status(), DeviceStatus::Ok);
    assert_eq!(b.counters().staging_rings - rings, 1, "{:?}", b.counters());
}

/// A clear with a non-zero pattern stages one block of 64 KiB of whole patterns.
///
/// It copies that block over the range: the next region of the ring starts right after the block,
/// and every byte of the megabyte holds the pattern.
#[test]
fn a_pattern_clear_stages_one_block() {
    let mut b = device();
    let size = 1 << 20;
    let buffer = b
        .create_buffer(&BufferDesc {
            size,
            usage: BufferUsage::COPY_SRC | BufferUsage::COPY_DST | BufferUsage::READ_BACK,
            intent: MapIntent::Rarely,
        })
        .unwrap();
    b.submit();
    let pattern = [1u8, 2, 3, 4, 5, 6, 7, 8];
    b.clear_buffer(&buffer, 0, size, &pattern);
    let mut made = 0;
    let (_, next) = Ring::region(&mut b.ring, &b.device, 4, STAGING_USAGE, &mut made);
    assert_eq!(next, PATTERN_BLOCK);
    assert_eq!(PATTERN_BLOCK, 64 * 1024);
    let mut got = vec![0; size as usize];
    b.read_back_now(
        &ReadSource::Buffer {
            buffer: &buffer,
            offset: 0,
            size,
        },
        &mut got,
    )
    .unwrap();
    assert_eq!(b.status(), DeviceStatus::Ok);
    let want: Vec<u8> = pattern
        .iter()
        .copied()
        .cycle()
        .take(size as usize)
        .collect();
    assert!(got == want, "the clear");
}

/// A destroyed texture's spares still in use are destroyed once their work completes.
///
/// The texture is renamed twice and destroyed while the frame using its old storage runs: the
/// A view keeps the API views it was made with while its texture keeps its storage: asked again,
/// it gives the same view. Once a `Discard` write over recorded work renames the texture, it gives
/// a view of the new storage.
#[test]
fn views_are_made_again_only_after_their_texture_is_renamed() {
    let mut b = device();
    let texture = b
        .create_texture(&TextureDesc {
            dimension: TextureDimension::D2,
            format: Format::Rgba8Unorm,
            width: 4,
            height: 4,
            depth_or_layers: 1,
            mip_levels: 1,
            samples: 1,
            usage: TextureUsage::SAMPLE | TextureUsage::COPY_SRC | TextureUsage::COPY_DST,
            cube: false,
            reinterpret: false,
        })
        .unwrap();
    let view = b
        .create_view(
            &texture,
            &TextureViewDesc {
                format: Format::Rgba8Unorm,
                dimension: ViewDimension::D2,
                base_mip: 0,
                mip_count: 1,
                base_layer: 0,
                layer_count: 1,
                stencil: false,
            },
        )
        .unwrap();
    let held = crate::view_of(&b, &view).expect("held");
    let first = held.raw();
    assert_eq!(held.raw(), first, "asked again");
    let region = TextureRegion {
        texture: &texture,
        mip: 0,
        layer: 0,
        origin: Origin::default(),
        stencil: false,
    };
    let extent = Extent {
        width: 4,
        height: 4,
        depth_or_layers: 1,
    };
    b.write_texture(&region, extent, &[1; 64], 16, 4, WriteMode::Discard);
    let _read = b
        .read_back(&ReadSource::Texture {
            region: TextureRegion {
                texture: &texture,
                mip: 0,
                layer: 0,
                origin: Origin::default(),
                stencil: false,
            },
            extent,
        })
        .unwrap();
    b.write_texture(&region, extent, &[2; 64], 16, 4, WriteMode::Discard);
    assert_eq!(b.counters().texture_renames, 1);
    let storage = crate::texture_of(&b, &texture).expect("held").raw();
    assert_eq!(held.raw().texture(), &storage, "after the rename");
}

/// pool owes back the two, and destroys them once that frame completes, counted as dropped.
#[test]
fn a_destroyed_textures_spares_are_destroyed_when_its_work_completes() {
    let mut b = device();
    let texture = b
        .create_texture(&TextureDesc {
            dimension: TextureDimension::D2,
            format: Format::Rgba8Unorm,
            width: 4,
            height: 4,
            depth_or_layers: 1,
            mip_levels: 1,
            samples: 1,
            usage: TextureUsage::SAMPLE | TextureUsage::COPY_SRC | TextureUsage::COPY_DST,
            cube: false,
            reinterpret: false,
        })
        .unwrap();
    let region = TextureRegion {
        texture: &texture,
        mip: 0,
        layer: 0,
        origin: Origin::default(),
        stencil: false,
    };
    let extent = Extent {
        width: 4,
        height: 4,
        depth_or_layers: 1,
    };
    let mut reads = Vec::new();
    for k in 0..3u8 {
        // A read back records work with the texture, so the next `Discard` renames it.
        b.write_texture(&region, extent, &[k; 64], 16, 4, WriteMode::Discard);
        reads.push(
            b.read_back(&ReadSource::Texture {
                region: TextureRegion {
                    texture: &texture,
                    mip: 0,
                    layer: 0,
                    origin: Origin::default(),
                    stencil: false,
                },
                extent,
            })
            .unwrap(),
        );
    }
    let before = *b.counters();
    assert_eq!(before.texture_renames, 2, "{before:?}");
    b.destroy(Object::Texture(texture));
    // Nothing of the frame has completed: no spare is free yet, so none is destroyed.
    assert_eq!(b.counters().spares_dropped, before.spares_dropped);
    let fence = b.submit();
    b.wait_fence(&fence);
    for (k, rb) in reads.into_iter().enumerate() {
        b.wait_read(&rb);
        let mut got = vec![0; 64];
        b.finish_read(rb, &mut got);
        assert_eq!(got, [k as u8; 64], "read back {k}");
    }
    // The next submit reclaims what the completed frame gave up.
    b.submit();
    assert_eq!(b.counters().spares_dropped - before.spares_dropped, 2);
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// Storage a destroyed buffer's renames made and that is free goes at once.
///
/// The buffer is renamed twice and its old storage is free when it is destroyed: the pool
/// destroys both at once, counted as dropped before any submit.
#[test]
fn a_destroyed_buffers_free_spares_are_destroyed_at_once() {
    let mut b = device();
    let buffer = b
        .create_buffer(&BufferDesc {
            size: 64,
            usage: BufferUsage::COPY_SRC | BufferUsage::COPY_DST | BufferUsage::READ_BACK,
            intent: MapIntent::Often,
        })
        .unwrap();
    let mut reads = Vec::new();
    for k in 0..3u8 {
        // A read back records work with the buffer, so the next `Discard` renames it.
        b.write_buffer(&buffer, 0, &[k; 64], WriteMode::Discard);
        reads.push(
            b.read_back(&ReadSource::Buffer {
                buffer: &buffer,
                offset: 0,
                size: 64,
            })
            .unwrap(),
        );
    }
    assert_eq!(b.counters().renames, 2, "{:?}", b.counters());
    let fence = b.submit();
    b.wait_fence(&fence);
    for (k, rb) in reads.into_iter().enumerate() {
        b.wait_read(&rb);
        let mut got = vec![0; 64];
        b.finish_read(rb, &mut got);
        assert_eq!(got, [k as u8; 64], "read back {k}");
    }
    // This submit frees what the completed frame gave up.
    b.submit();
    let before = b.counters().spares_dropped;
    b.destroy(Object::Buffer(buffer));
    assert_eq!(b.counters().spares_dropped - before, 2);
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// A byte's place in its four-byte word, which staged bytes keep: counted from the word's start.
#[test]
fn word_places_count_from_each_words_start() {
    use crate::memory::word_place;
    let places: Vec<u64> = (0..8).map(word_place).collect();
    assert_eq!(places, [0, 1, 2, 3, 0, 1, 2, 3]);
    assert_eq!(word_place(u64::MAX), 3);
    assert_eq!(word_place(1 << 40 | 2), 2);
}

/// Spares given back by one, two and three destroyed buffers and textures add up.
///
/// Each is renamed twice by `Discard` writes behind read backs; once that frame completes their
/// old storage is free, and each destroy drops two more.
#[test]
fn spares_given_back_by_each_destroy_add_up() {
    let mut b = device();
    let buffers: Vec<_> = (0..3)
        .map(|_| {
            b.create_buffer(&BufferDesc {
                size: 64,
                usage: BufferUsage::COPY_SRC | BufferUsage::COPY_DST | BufferUsage::READ_BACK,
                intent: MapIntent::Often,
            })
            .unwrap()
        })
        .collect();
    let textures: Vec<_> = (0..3)
        .map(|_| {
            b.create_texture(&TextureDesc {
                dimension: TextureDimension::D2,
                format: Format::Rgba8Unorm,
                width: 4,
                height: 4,
                depth_or_layers: 1,
                mip_levels: 1,
                samples: 1,
                usage: TextureUsage::SAMPLE | TextureUsage::COPY_SRC | TextureUsage::COPY_DST,
                cube: false,
                reinterpret: false,
            })
            .unwrap()
        })
        .collect();
    let extent = Extent {
        width: 4,
        height: 4,
        depth_or_layers: 1,
    };
    let mut reads = Vec::new();
    for k in 0..3u8 {
        for buffer in &buffers {
            b.write_buffer(buffer, 0, &[k; 64], WriteMode::Discard);
            reads.push(
                b.read_back(&ReadSource::Buffer {
                    buffer,
                    offset: 0,
                    size: 64,
                })
                .unwrap(),
            );
        }
        for texture in &textures {
            let region = TextureRegion {
                texture,
                mip: 0,
                layer: 0,
                origin: Origin::default(),
                stencil: false,
            };
            b.write_texture(&region, extent, &[k; 64], 16, 4, WriteMode::Discard);
            reads.push(
                b.read_back(&ReadSource::Texture { region, extent })
                    .unwrap(),
            );
        }
    }
    assert_eq!(b.counters().renames, 6, "{:?}", b.counters());
    assert_eq!(b.counters().texture_renames, 6, "{:?}", b.counters());
    let fence = b.submit();
    b.wait_fence(&fence);
    // Six read backs a round, each of the round's bytes.
    for (i, rb) in reads.into_iter().enumerate() {
        b.wait_read(&rb);
        let mut got = vec![0; 64];
        b.finish_read(rb, &mut got);
        assert_eq!(got, [(i / 6) as u8; 64], "read back {i}");
    }
    // This submit frees what the completed frame gave up.
    b.submit();
    let before = b.counters().spares_dropped;
    for (k, buffer) in buffers.into_iter().enumerate() {
        b.destroy(Object::Buffer(buffer));
        assert_eq!(
            b.counters().spares_dropped - before,
            2 * (k as u64 + 1),
            "buffer {k}"
        );
    }
    for (k, texture) in textures.into_iter().enumerate() {
        b.destroy(Object::Texture(texture));
        assert_eq!(
            b.counters().spares_dropped - before,
            6 + 2 * (k as u64 + 1),
            "texture {k}"
        );
    }
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// A texture's spare storage stands in for one like it alone: of its size, each way, its levels, samples, dimension, format and use.
#[test]
pub(super) fn a_spare_texture_stands_in_for_one_like_it_alone() {
    use wgpu::{TextureDimension as D, TextureFormat as F, TextureUsages as U};
    let b = device();
    let own = wgpu::TextureDescriptor {
        label: None,
        size: wgpu::Extent3d {
            width: 8,
            height: 8,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: D::D2,
        format: F::Rgba8Unorm,
        usage: U::RENDER_ATTACHMENT | U::TEXTURE_BINDING,
        view_formats: &[],
    };
    let sized = |width, height, depth_or_array_layers| wgpu::TextureDescriptor {
        size: wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers,
        },
        ..own.clone()
    };
    let others = [
        ("width", sized(4, 8, 1)),
        ("height", sized(8, 4, 1)),
        ("layers", sized(8, 8, 2)),
        (
            "levels",
            wgpu::TextureDescriptor {
                mip_level_count: 2,
                ..own.clone()
            },
        ),
        (
            "samples",
            wgpu::TextureDescriptor {
                sample_count: 4,
                ..own.clone()
            },
        ),
        (
            "dimension",
            wgpu::TextureDescriptor {
                dimension: D::D3,
                ..own.clone()
            },
        ),
        (
            "format",
            wgpu::TextureDescriptor {
                format: F::Bgra8Unorm,
                ..own.clone()
            },
        ),
        (
            "use",
            wgpu::TextureDescriptor {
                usage: U::RENDER_ATTACHMENT,
                ..own.clone()
            },
        ),
    ];
    let mut pool = Pool::default();
    let first = b.device.create_texture(&own);
    let own_key = Spare::Texture(first.clone()).key();
    assert!(pool.take(own_key).is_none(), "of an empty pool");
    pool.retire(1, Spare::Texture(first.clone()));
    pool.reclaim(1);
    for (what, other) in others {
        let other = Spare::Texture(b.device.create_texture(&other));
        assert!(pool.take(other.key()).is_none(), "another {what}");
    }
    let like = Spare::Texture(b.device.create_texture(&own));
    let got = pool.take(like.key());
    assert!(matches!(got, Some(Spare::Texture(t)) if t == first));
}
