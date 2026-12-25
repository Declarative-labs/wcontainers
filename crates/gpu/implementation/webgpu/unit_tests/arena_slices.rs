//! Buffers living in the uniform arena never share a byte, however they come and go.
//!
//! The arena hands each uniform buffer written often a slice of one API buffer (memory.rs
//! `Arena`): a buffer dropped gives its slice back once the work recorded with it is submitted,
//! a discard of a buffer recorded work still reads moves it to a free slice, and a full arena
//! is replaced by one twice as large. A slice handed out twice, or one reaching past its API
//! buffer, would let one guest's buffer read or write another's. A seeded run of creations,
//! drops, discards under recorded copies, partial writes and submits is checked against a
//! model: every live buffer holds the bytes last written to it, every copy recorded before a
//! discard took the bytes from before it, and no two live slices of one API buffer overlap.
//!
//! Needs a GPU; `WEBGPU_API` as in unit_tests/scenes.rs.

use super::draw;

use wcontainers_gpu::{
    Gpu, Object, error::DeviceStatus, resource::BufferDesc, resource::BufferUsage,
    resource::MapIntent, resource::ReadSource, resource::WriteMode,
};
use wcontainers_gpu_webgpu::WebGpu;

type Buf = <WebGpu as Gpu>::Buffer;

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

/// A uniform buffer written often, so in the arena, holding `bytes`.
fn uniform(b: &mut WebGpu, bytes: &[u8]) -> Buf {
    let buffer = b
        .create_buffer(&BufferDesc {
            size: bytes.len() as u64,
            usage: BufferUsage::UNIFORM,
            intent: MapIntent::Often,
        })
        .unwrap();
    assert!(crate::buffer_of(b, &buffer).unwrap().in_arena);
    b.write_buffer(&buffer, 0, bytes, WriteMode::Ordered);
    buffer
}

/// A buffer of its own of `size` bytes a copy may write.
fn own(b: &mut WebGpu, size: u64) -> Buf {
    b.create_buffer(&BufferDesc {
        size,
        usage: BufferUsage::COPY_DST | BufferUsage::READ_BACK,
        intent: MapIntent::Rarely,
    })
    .unwrap()
}

fn read(b: &mut WebGpu, buffer: &Buf, size: u64) -> Vec<u8> {
    let mut got = vec![0; size as usize];
    b.read_back_now(
        &ReadSource::Buffer {
            buffer,
            offset: 0,
            size,
        },
        &mut got,
    )
    .unwrap();
    got
}

/// The arena slice a buffer of `size` bytes takes: whole multiples of the uniform offset alignment.
fn slice(b: &WebGpu, size: u64) -> u64 {
    let align = u64::from(b.caps().limits.min_uniform_offset_alignment);
    size.next_multiple_of(align).max(align)
}

/// No two live slices of one API buffer overlap, and each ends inside its API buffer.
fn slices_apart(b: &WebGpu, live: &[(Buf, Vec<u8>)], step: usize) {
    let mut placed: Vec<(u64, u64, u64)> = live
        .iter()
        .map(|(buffer, bytes)| {
            let o = crate::buffer_of(b, buffer).unwrap();
            let (base, end) = (o.base.get(), o.base.get() + slice(b, bytes.len() as u64));
            assert!(
                end <= o.raw.borrow().size(),
                "step {step}: a slice ends at {end}, past its API buffer's {} bytes",
                o.raw.borrow().size()
            );
            (o.storage.get(), base, end)
        })
        .collect();
    placed.sort_unstable();
    for pair in placed.windows(2) {
        let ((s0, _, end0), (s1, base1, _)) = (pair[0], pair[1]);
        assert!(
            s0 != s1 || end0 <= base1,
            "step {step}: two live slices overlap: {:?} and {:?}",
            pair[0],
            pair[1]
        );
    }
}

fn random_bytes(rng: &mut fastrand::Rng, n: u64) -> Vec<u8> {
    (0..n).map(|_| rng.u8(..)).collect()
}

/// The sizes buffers are made with: below, at and above a slice, and large enough to fill an arena.
const SIZES: [u64; 11] = [1, 3, 4, 100, 255, 256, 257, 1000, 4096, 65_536, 200_000];

#[test]
fn arena_buffers_never_share_a_byte() {
    let mut b = device();
    let mut rng = fastrand::Rng::with_seed(0x5eed_a7e4a);
    let mut live: Vec<(Buf, Vec<u8>)> = Vec::new();
    // Copies recorded out of a buffer before a discard of it, with the bytes they must take.
    let mut copies: Vec<(Buf, Vec<u8>)> = Vec::new();
    let mut storages = std::collections::BTreeSet::new();
    let mut moved = 0;
    for step in 0..900 {
        match rng.u32(0..100) {
            0..35 => {
                let size = SIZES[rng.usize(..SIZES.len())];
                let bytes = random_bytes(&mut rng, size);
                let buffer = uniform(&mut b, &bytes);
                live.push((buffer, bytes));
            }
            35..50 if !live.is_empty() => {
                let (buffer, _) = live.swap_remove(rng.usize(..live.len()));
                b.destroy(Object::Buffer(buffer));
            }
            50..75 if !live.is_empty() => {
                // A copy out of the buffer recorded, then a discard of the whole of it: the buffer
                // moves to a free slice and the copy still takes the bytes from before.
                let k = rng.usize(..live.len());
                let size = live[k].1.len() as u64;
                let dst = own(&mut b, size);
                b.copy_buffer(&live[k].0, 0, &dst, 0, size);
                copies.push((dst, live[k].1.clone()));
                let before = crate::buffer_of(&b, &live[k].0).unwrap().base.get();
                let bytes = random_bytes(&mut rng, size);
                b.write_buffer(&live[k].0, 0, &bytes, WriteMode::Discard);
                moved +=
                    usize::from(crate::buffer_of(&b, &live[k].0).unwrap().base.get() != before);
                live[k].1 = bytes;
            }
            75..85 if !live.is_empty() => {
                let k = rng.usize(..live.len());
                let size = live[k].1.len() as u64;
                let at = rng.u64(..size);
                let n = rng.u64(1..=size - at);
                let bytes = random_bytes(&mut rng, n);
                b.write_buffer(&live[k].0, at, &bytes, WriteMode::Ordered);
                live[k].1[at as usize..at as usize + bytes.len()].copy_from_slice(&bytes);
            }
            _ => {
                b.submit();
            }
        }
        for (buffer, _) in &live {
            storages.insert(crate::buffer_of(&b, buffer).unwrap().storage.get());
        }
        slices_apart(&b, &live, step);
        if step % 50 == 49 {
            for (dst, want) in std::mem::take(&mut copies) {
                assert_eq!(
                    read(&mut b, &dst, want.len() as u64),
                    want,
                    "step {step}: a copy"
                );
            }
            for (k, (buffer, want)) in live.iter().enumerate() {
                let got = read(&mut b, buffer, want.len() as u64);
                assert!(
                    got == *want,
                    "step {step}: live buffer {k} of {} bytes",
                    want.len()
                );
            }
            assert_eq!(b.status(), DeviceStatus::Ok, "step {step}");
        }
    }
    // The run reached what it is for: moves, and arenas replaced as they filled.
    assert!(moved > 50, "{moved} moves");
    assert!(storages.len() > 2, "{} arenas", storages.len());
}

/// A full arena is replaced by one twice as large.
///
/// An arena made for a large buffer holds at least four slices of its size.
#[test]
fn full_arenas_are_replaced_by_larger_ones() {
    let mut b = device();
    let size_of =
        |b: &WebGpu, buffer: &Buf| crate::buffer_of(b, buffer).unwrap().raw.borrow().size();
    let storage = |b: &WebGpu, buffer: &Buf| crate::buffer_of(b, buffer).unwrap().storage.get();
    let mut kept = vec![uniform(&mut b, &[1; 256])];
    let first = size_of(&b, &kept[0]);
    loop {
        let next = uniform(&mut b, &[2; 256]);
        if storage(&b, &next) != storage(&b, &kept[0]) {
            assert_eq!(size_of(&b, &next), 2 * first, "the arena after the first");
            break;
        }
        kept.push(next);
    }
    assert_eq!(
        kept.len() as u64,
        first / slice(&b, 256),
        "slices the first arena held"
    );
    // Larger than what the second arena has left, so an arena is made for it.
    let large = 2 * first;
    let big = uniform(&mut b, &vec![3; large as usize]);
    assert!(
        size_of(&b, &big) >= 4 * slice(&b, large),
        "an arena of {} bytes for slices of {large}",
        size_of(&b, &big)
    );
}

/// The slices of dropped buffers are taken again once their work is submitted.
///
/// A buffer dropped gives its slice back after the submit that ends the work recorded with it; the
/// next buffers of that size take those slices before any new one.
#[test]
fn dropped_buffers_slices_are_taken_again() {
    let mut b = device();
    let base = |b: &WebGpu, buffer: &Buf| crate::buffer_of(b, buffer).unwrap().base.get();
    let first: Vec<Buf> = (0..8).map(|k| uniform(&mut b, &[k; 100])).collect();
    let mut bases: Vec<u64> = first.iter().map(|x| base(&b, x)).collect();
    for buffer in first {
        b.destroy(Object::Buffer(buffer));
    }
    b.submit();
    let again: Vec<Buf> = (0..8).map(|k| uniform(&mut b, &[k; 100])).collect();
    let mut taken: Vec<u64> = again.iter().map(|x| base(&b, x)).collect();
    bases.sort_unstable();
    taken.sort_unstable();
    assert_eq!(taken, bases);
}

/// A buffer discarded behind recorded work again and again stays in the first arena, however often: the slice it leaves is
/// free after the submit.
#[test]
fn a_buffer_discarded_each_frame_stays_in_one_arena() {
    let mut b = device();
    let buffer = uniform(&mut b, &[0; 256]);
    let storage = |b: &WebGpu| crate::buffer_of(b, &buffer).unwrap().storage.get();
    let size = |b: &WebGpu| crate::buffer_of(b, &buffer).unwrap().raw.borrow().size();
    let (first, held) = (storage(&b), size(&b));
    let to = own(&mut b, 256);
    let slices = held / slice(&b, 256);
    for frame in 0..2 * slices {
        b.copy_buffer(&buffer, 0, &to, 0, 256);
        b.write_buffer(&buffer, 0, &[frame as u8; 256], WriteMode::Discard);
        b.submit();
    }
    assert_eq!(storage(&b), first);
    let last = (2 * slices - 1) as u8;
    assert_eq!(read(&mut b, &buffer, 256), [last; 256]);
}

/// Only a buffer used for uniforms alone and written often takes an arena slice: written rarely,
/// or used for anything more, it has an API buffer of its own.
#[test]
fn only_uniform_buffers_written_often_live_in_the_arena() {
    let mut b = device();
    for (usage, intent, in_arena) in [
        (BufferUsage::UNIFORM, MapIntent::Often, true),
        (BufferUsage::UNIFORM, MapIntent::Rarely, false),
        (
            BufferUsage::UNIFORM | BufferUsage::COPY_DST,
            MapIntent::Often,
            false,
        ),
        (BufferUsage::COPY_DST, MapIntent::Often, false),
    ] {
        let buffer = b
            .create_buffer(&BufferDesc {
                size: 64,
                usage,
                intent,
            })
            .unwrap();
        assert_eq!(
            crate::buffer_of(&b, &buffer).unwrap().in_arena,
            in_arena,
            "{usage:?} {intent:?}"
        );
    }
    assert_eq!(b.status(), DeviceStatus::Ok);
}
