//! Unaligned buffer copies: exact bytes, and the edge cost.
//!
//! WebGPU copies whole words at word offsets (`COPY_BUFFER_ALIGNMENT`, 4). A copy whose source and
//! destination sit at the same place in a word is copied natively but for its edges: the bytes up
//! to the destination's next word and those after its last whole word are merged by the edge
//! program (`UnalignedBufferEdge`). One whose places differ is merged whole. The program merges in
//! pieces as large as the device's limits allow: at most `max_compute_workgroups_per_dimension - 1`
//! workgroups of 64 words (one more may be needed for the words a piece starts and ends in), and
//! a window of the destination no larger than `max_storage_buffer_binding_size` less an offset
//! alignment and a word, in whole words.
//!
//! Needs a GPU; `WEBGPU_API` as in unit_tests/scenes.rs.

use super::draw;
use super::writes::{buffer, device, finish, read_buffer_back};

use wcontainers_gpu::{
    Gpu,
    error::DeviceStatus,
    resource::{BufferUsage, MapIntent, WriteMode},
};
use wcontainers_gpu_webgpu::WebGpu;

use crate::GROUP;
use wcontainers_gpu::STORAGE_WORD as WORD;

/// The words a merge of `n` bytes from `at` touches, one invocation of the program each.
fn touched(at: u64, n: u64) -> u64 {
    (at + n).div_ceil(WORD) - at / WORD
}

/// The largest piece the edge program merges on a device with `limits`.
fn largest_piece(limits: &wgpu::Limits) -> u64 {
    let groups = (u64::from(limits.max_compute_workgroups_per_dimension) - 1) * GROUP * WORD;
    let window = limits.max_storage_buffer_binding_size
        - u64::from(limits.min_storage_buffer_offset_alignment)
        - WORD;
    groups.min(window) / WORD * WORD
}

/// Copies between two buffers, checked on the host; answers the edge cost.
///
/// Copies `size` bytes from `src_at` to `dst_at` between two buffers of `total` bytes, the source
/// counting up and the destination 0xee; checks the bytes against the copy done on the host and
/// answers the edge bytes and pieces the copy took.
fn copy(b: &mut WebGpu, total: u64, src_at: u64, dst_at: u64, size: u64) -> (u64, u64, u64) {
    let (s, d) = (
        buffer(b, total, BufferUsage::empty(), MapIntent::Rarely),
        buffer(b, total, BufferUsage::empty(), MapIntent::Rarely),
    );
    let src: Vec<u8> = (0..total).map(|i| (i * 7 + i / 251) as u8).collect();
    b.write_buffer(&s, 0, &src, WriteMode::Ordered);
    b.write_buffer(&d, 0, &vec![0xee; total as usize], WriteMode::Ordered);
    let counts = |b: &WebGpu| {
        let c = b.counters();
        (c.edge_bytes, c.edge_pieces, c.edge_words)
    };
    let before = counts(b);
    b.copy_buffer(&s, src_at, &d, dst_at, size);
    let after = counts(b);
    let rb = read_buffer_back(b, &d, total);
    b.submit();
    let got = finish(b, rb, total as usize);
    let mut want = vec![0xee; total as usize];
    let (s0, d0, n) = (src_at as usize, dst_at as usize, size as usize);
    want[d0..d0 + n].copy_from_slice(&src[s0..s0 + n]);
    let wrong = got.iter().zip(&want).filter(|(a, b)| a != b).count();
    assert_eq!(
        wrong, 0,
        "bytes wrong copying {size} from {src_at} to {dst_at}"
    );
    assert_eq!(b.status(), DeviceStatus::Ok);
    (after.0 - before.0, after.1 - before.1, after.2 - before.2)
}

/// Copies at the same place in a word merge only their edges; others merge whole.
///
/// (source, destination, size): the edge bytes and pieces stated from the rule above.
#[test]
fn copies_merge_only_the_words_they_part_cover() {
    let mut b = device();
    // (source, destination, size, the merged ranges of the destination as (start, bytes)).
    let cases: [(u64, u64, u64, &[(u64, u64)]); 7] = [
        // In whole words: no merge.
        (4, 8, 16, &[]),
        // The same place: 3 bytes to the next word, 996 natively, 1 after.
        (1, 5, 1000, &[(5, 3), (1004, 1)]),
        // The same place, no head: 4 natively, 2 after.
        (4, 8, 6, &[(12, 2)]),
        // The same place, inside one word.
        (3, 7, 1, &[(7, 1)]),
        // The same place, a head and nothing after: 2 bytes, then 8 natively.
        (6, 10, 10, &[(10, 2)]),
        // Different places: merged whole.
        (1, 2, 1000, &[(2, 1000)]),
        (0, 3, 9, &[(3, 9)]),
    ];
    for (src_at, dst_at, size, merged) in cases {
        let got = copy(&mut b, 1100, src_at, dst_at, size);
        let bytes = merged.iter().map(|m| m.1).sum();
        let words = merged.iter().map(|&(at, n)| touched(at, n)).sum();
        let want = (bytes, merged.len() as u64, words);
        assert_eq!(got, want, "{size} bytes from {src_at} to {dst_at}");
    }
}

/// A copy within one buffer keeps the source's place in a word through its temporary.
///
/// 1000 bytes from byte 1 to byte 5 of one buffer go through a temporary buffer: both copies, into
/// it and out of it, are at the same place in a word, so each merges only its 3-byte head and
/// 1-byte tail: 8 bytes in 4 pieces.
#[test]
fn a_copy_within_one_buffer_merges_only_its_edges() {
    let mut b = device();
    let total = 1100u64;
    let x = buffer(&mut b, total, BufferUsage::empty(), MapIntent::Rarely);
    let bytes: Vec<u8> = (0..total).map(|i| (i * 7 + i / 251) as u8).collect();
    b.write_buffer(&x, 0, &bytes, WriteMode::Ordered);
    let counts = |b: &WebGpu| {
        let c = b.counters();
        (c.edge_bytes, c.edge_pieces, c.edge_words)
    };
    let before = counts(&b);
    b.copy_buffer(&x, 1, &x, 5, 1000);
    let after = counts(&b);
    // Into the temporary at byte 1: 3 bytes from 1, 1 from 1000; out of it to byte 5: 3 from 5,
    // 1 from 1004. A word each.
    let delta = (after.0 - before.0, after.1 - before.1, after.2 - before.2);
    assert_eq!(delta, (8, 4, 4));
    let rb = read_buffer_back(&mut b, &x, total);
    b.submit();
    let got = finish(&mut b, rb, total as usize);
    let mut want = bytes.clone();
    want[5..1005].copy_from_slice(&bytes[1..1001]);
    assert_eq!(got, want);
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// A merge as large as a piece is one piece; one byte more is two, and one byte more than four is five.
///
/// On the device as made (its limits the adapter's), and on one made with a storage binding of
/// 1 MiB, where the window bounds the piece; there the copy starts past the binding size, at byte
/// 9 past 3 MiB, in a word on no 16-byte boundary, so its window starts at the boundary below.
#[test]
fn merges_split_into_pieces_within_the_limits() {
    let instance = draw::instance(wgpu::Backends::all());
    let adapter =
        pollster::block_on(instance.request_adapter(&Default::default())).expect("an adapter");
    for small in [false, true] {
        let mut desc = WebGpu::device_descriptor(&adapter);
        if small {
            desc.required_limits.max_storage_buffer_binding_size = 1 << 20;
        }
        let (device, queue) = pollster::block_on(adapter.request_device(&desc)).expect("a device");
        if small {
            assert_eq!(device.limits().max_storage_buffer_binding_size, 1 << 20);
        }
        let piece = largest_piece(&device.limits());
        let mut b = WebGpu::new(&adapter, device, queue).expect("the back end");
        let start = if small { 3 << 20 } else { 0 };
        let whole = if small { 4 * piece + 1 } else { piece };
        for (size, pieces) in [(piece, 1), (piece + 1, 2), (whole, whole.div_ceil(piece))] {
            let total = start + size + 24;
            let got = copy(&mut b, total, start + 9, start + 10, size);
            // Pieces of `piece` bytes from the destination's start, the last the rest.
            let words = (0..pieces)
                .map(|k| touched(start + 10 + k * piece, piece.min(size - k * piece)))
                .sum();
            let want = (size, pieces, words);
            assert_eq!(got, want, "{size} bytes, small binding {small}");
        }
    }
}

/// The program for bytes not in whole words, two pipelines, is made at the first copy that needs it and never again.
#[test]
fn the_edge_program_is_made_once() {
    let instance = draw::instance(wgpu::Backends::all());
    let adapter =
        pollster::block_on(instance.request_adapter(&Default::default())).expect("an adapter");
    let desc = WebGpu::device_descriptor(&adapter);
    let (device, queue) = pollster::block_on(adapter.request_device(&desc)).expect("a device");
    let mut b = WebGpu::new(&adapter, device, queue).expect("the back end");
    let made = |b: &mut WebGpu, src_at, dst_at, size| {
        let before = b.counters().pipelines;
        copy(b, 64, src_at, dst_at, size);
        b.counters().pipelines - before
    };
    assert_eq!(made(&mut b, 0, 0, 8), 0);
    assert_eq!(made(&mut b, 1, 2, 5), 2);
    assert_eq!(made(&mut b, 2, 1, 9), 0);
}
