//! Occlusion counts carried across pass splits add up stretch by stretch.
//!
//! The first stretch of a query begun outside its own slot replaces what that slot held, and a
//! query begun again drops the stretches of its last run.
//!
//! The counts are stated from one triangle's count in a query that never splits (WebGPU's own
//! resolve, which shares nothing with the carrying): a query drawing that triangle in `d` of its
//! stretches counts `d` times it. The sums the back end adds on the GPU are stated from 64-bit
//! integer addition.
//!
//! Needs a GPU; `WEBGPU_API` as in unit_tests/scenes.rs.

use super::writes::{buffer, device, finish, read_buffer_back, words};
use super::{draw, scene};

use crate::memory::{REPLACE, add_segments};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use wcontainers_gpu::{
    Gpu, draw::ColorAttachment, draw::LoadOp, draw::PassDesc, draw::StoreOp, error::DeviceStatus,
    resource::BufferUsage, resource::MapIntent, resource::QueryKind, resource::WriteMode,
    slow::SlowPath,
};
use wcontainers_gpu_webgpu::WebGpu;

/// Every case of one, two and three stretches: (stretches, the stretches that draw as bits).
fn cases() -> Vec<(u32, u32)> {
    (1..=3u32)
        .flat_map(|n| (0..1u32 << n).map(move |mask| (n, mask)))
        .collect()
}

/// Runs one query over its stretches, drawing in those the mask marks.
///
/// Runs query `index` across `stretches` stretches, drawing the triangle in those `mask` marks;
/// each stretch after the first follows an ordered write of `scratch` that splits the pass.
fn run(
    b: &mut WebGpu,
    p: &draw::Prepared,
    scratch: &<WebGpu as Gpu>::Buffer,
    index: u32,
    (stretches, mask): (u32, u32),
) {
    b.begin_query(index);
    for s in 0..stretches {
        if s > 0 {
            b.write_buffer(scratch, 0, &words(s), WriteMode::Ordered);
        }
        if (mask >> s) & 1 == 1 {
            draw::draw(b, p);
        }
    }
    b.end_query();
}

/// A pass drawing into `t` whose occlusion queries write into `set`.
fn pass_of<'a>(t: &'a draw::Targets, set: &'a <WebGpu as Gpu>::QuerySet) -> PassDesc<'a, WebGpu> {
    let mut pass = PassDesc {
        colors: Default::default(),
        depth: None,
        empty: None,
        occlusion: Some(set),
    };
    pass.colors[0] = Some(ColorAttachment {
        view: &t.color_view,
        depth_slice: 0,
        resolve: None,
        load: LoadOp::Clear(scene::CLEAR.map(f32::to_bits)),
        store: StoreOp::Store,
    });
    pass
}

/// The WebGPU query sets (pages) `set` uses so far.
fn pages(b: &WebGpu, set: &<WebGpu as Gpu>::QuerySet) -> usize {
    b.objects.query_sets[&set.0].0.pages.borrow().len()
}

/// The results of queries `first..first + count`, resolved and read back.
fn results(
    b: &mut WebGpu,
    set: &<WebGpu as Gpu>::QuerySet,
    first: u32,
    count: u32,
) -> (Vec<u64>, Vec<u64>) {
    let bytes = u64::from(count) * 8;
    let into = buffer(b, bytes, BufferUsage::empty(), MapIntent::Rarely);
    b.resolve_queries(set, first, count, &into, 0).unwrap();
    let read = b.read_queries(set, first, count).unwrap();
    let answers = read_buffer_back(b, &into, bytes);
    b.submit();
    let as_words = |bytes: Vec<u8>| -> Vec<u64> {
        bytes
            .chunks(8)
            .map(|c| u64::from_le_bytes(c.try_into().unwrap()))
            .collect()
    };
    let resolved = as_words(finish(b, answers, bytes as usize));
    let read = as_words(finish(b, read, bytes as usize));
    (resolved, read)
}

/// Each stretch that drew counts once, in and out of a query's own slot.
///
/// Every case of one, two and three stretches, resolved and read alike.
///
/// Set A has 32 queries and so 32 spare slots: each case runs in its own slot, its later stretches
/// in spare slots of the same page; query 31 draws once in one stretch, the reference count.
/// Set B has 16: in frame 0 each case query draws twice in its own slot, a count no later result
/// may hold. In frame 1 query 15 is carried across 17 splits, which takes the page's 16 spare slots
/// and moves the pass onto a further page, drawing in its first and last stretch; each case query
/// then begins on that page, outside its own slot. In frame 2 each case query is begun again in
/// its own slot and draws once: the stretches of frame 1 are dropped.
#[test]
fn carried_queries_count_each_stretch_that_drew() {
    let mut b = device();
    let p = draw::prepare(&mut b, scene::Scene::Triangle, draw::Twist::None).unwrap();
    let t = draw::targets(&mut b, None).unwrap();
    let scratch = buffer(&mut b, 16, BufferUsage::empty(), MapIntent::Rarely);
    let sink = buffer(&mut b, 16, BufferUsage::empty(), MapIntent::Rarely);
    let set_a = b.create_query_set(QueryKind::OcclusionAny, 32).unwrap();
    let set_b = b.create_query_set(QueryKind::OcclusionAny, 16).unwrap();
    let cases = cases();
    let n = cases.len() as u32;
    let segmented = |b: &mut WebGpu| b.slow_paths().counts[SlowPath::QueriesSegmented as usize];

    // Set A: in own slots.
    let before = segmented(&mut b);
    b.copy_buffer(&scratch, 0, &sink, 0, 16);
    b.begin_pass(&pass_of(&t, &set_a));
    b.begin_query(31);
    draw::draw(&mut b, &p);
    b.end_query();
    for (i, &case) in cases.iter().enumerate() {
        run(&mut b, &p, &scratch, i as u32, case);
    }
    b.end_pass();
    let carried: u64 = cases.iter().map(|&(s, _)| u64::from(s - 1)).sum();
    assert_eq!(
        segmented(&mut b) - before,
        carried,
        "set A's carried stretches"
    );
    // A set's own page holds as many spare slots again as it has queries: set A's carried
    // stretches all go on in its own page.
    assert_eq!(pages(&b, &set_a), 1, "set A's pages");
    let (reference, reference_read) = results(&mut b, &set_a, 31, 1);
    let one = reference[0];
    assert_eq!(reference_read, [one]);
    assert!(one > 0, "the triangle passes samples");
    let want: Vec<u64> = cases
        .iter()
        .map(|&(_, mask)| u64::from(mask.count_ones()) * one)
        .collect();
    let (resolved, read) = results(&mut b, &set_a, 0, n);
    assert_eq!(resolved, want, "set A resolved, {cases:?}");
    assert_eq!(read, want, "set A read, {cases:?}");

    // Set B, frame 0: a stale count of two triangles in each case query's own slot.
    b.begin_pass(&pass_of(&t, &set_b));
    for i in 0..n {
        b.begin_query(i);
        draw::draw(&mut b, &p);
        draw::draw(&mut b, &p);
        b.end_query();
    }
    b.end_pass();
    b.submit();
    let (stale, _) = results(&mut b, &set_b, 0, n);
    assert_eq!(stale, vec![2 * one; n as usize], "frame 0");

    // Frame 1: begun outside their own slots.
    let before = segmented(&mut b);
    b.copy_buffer(&scratch, 0, &sink, 0, 16);
    b.begin_pass(&pass_of(&t, &set_b));
    let filler = (18, 1 | (1 << 17));
    run(&mut b, &p, &scratch, 15, filler);
    for (i, &case) in cases.iter().enumerate() {
        run(&mut b, &p, &scratch, i as u32, case);
    }
    b.end_pass();
    assert_eq!(
        segmented(&mut b) - before,
        17 + carried,
        "set B's carried stretches"
    );
    // Query 15's 17th stretch found the own page's 16 spare slots taken: one further page.
    assert_eq!(pages(&b, &set_b), 2, "set B's pages");
    let (resolved, read) = results(&mut b, &set_b, 0, n);
    assert_eq!(resolved, want, "set B resolved, {cases:?}");
    assert_eq!(read, want, "set B read, {cases:?}");
    let (resolved, read) = results(&mut b, &set_b, 15, 1);
    assert_eq!((resolved, read), (vec![2 * one], vec![2 * one]), "query 15");

    // Frame 2: begun again in their own slots, one triangle each.
    b.begin_pass(&pass_of(&t, &set_b));
    for i in 0..n {
        b.begin_query(i);
        draw::draw(&mut b, &p);
        b.end_query();
    }
    b.end_pass();
    let (resolved, read) = results(&mut b, &set_b, 0, n);
    assert_eq!(resolved, vec![one; n as usize], "frame 2 resolved");
    assert_eq!(read, vec![one; n as usize], "frame 2 read");
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// Spare slots a query gave back are taken again, so a set keeps its pages frame after frame.
///
/// A set of 2 queries has one page of 4 slots: its 2 queries' own slots and as many spare slots
/// again (`create_query_set`). In each of 6 frames query 0 is carried across 2 splits, which takes
/// both spare slots, and query 1 draws once in its own slot. Query 0 begun again in the next frame
/// gives its 2 spare slots back, so every frame finds them free: the set keeps 1 page and every
/// frame counts 3 triangles for query 0 and 1 for query 1. Kept, the slots would run out in frame 2
/// and a further page of 4096 slots be made.
#[test]
fn spare_slots_given_back_are_taken_again() {
    let mut b = device();
    let p = draw::prepare(&mut b, scene::Scene::Triangle, draw::Twist::None).unwrap();
    let t = draw::targets(&mut b, None).unwrap();
    let scratch = buffer(&mut b, 16, BufferUsage::empty(), MapIntent::Rarely);
    let sink = buffer(&mut b, 16, BufferUsage::empty(), MapIntent::Rarely);
    let set = b.create_query_set(QueryKind::OcclusionAny, 2).unwrap();
    // The reference: one triangle in query 1's own slot, in a pass with no split.
    b.begin_pass(&pass_of(&t, &set));
    run(&mut b, &p, &scratch, 1, (1, 1));
    b.end_pass();
    let (reference, _) = results(&mut b, &set, 1, 1);
    let one = reference[0];
    assert!(one > 0, "the triangle passes samples");
    for frame in 0..6 {
        b.copy_buffer(&scratch, 0, &sink, 0, 16);
        b.begin_pass(&pass_of(&t, &set));
        run(&mut b, &p, &scratch, 0, (3, 0b111));
        run(&mut b, &p, &scratch, 1, (1, 1));
        b.end_pass();
        b.submit();
        assert_eq!(pages(&b, &set), 1, "frame {frame}'s pages");
        let (resolved, read) = results(&mut b, &set, 0, 2);
        assert_eq!(resolved, [3 * one, one], "frame {frame} resolved");
        assert_eq!(read, [3 * one, one], "frame {frame} read");
    }
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// Slots given back wait for their pass part to end.
///
/// A slot given back in an open pass part is taken again only after that part, also on a
/// further page.
///
/// A set of 1 query has one page of 2 slots: the query's own and 1 spare. Query 0 carried
/// across 2 splits takes the spare slot, then finds the page full and moves the pass onto a
/// further page of 4096 slots, taking its slot 0. Begun again there it takes a spare slot of that
/// page (slot 1), and begun once more it gives slot 1 back and takes slot 2: slot 1 was written
/// in this part, and WebGPU refuses a slot written twice in one pass. In a second frame the same
/// run finds every slot it gave back free again: still 2 pages. The counts: the query's last run
/// draws twice.
#[test]
fn slots_given_back_wait_for_the_part_to_end() {
    let mut b = device();
    let p = draw::prepare(&mut b, scene::Scene::Triangle, draw::Twist::None).unwrap();
    let t = draw::targets(&mut b, None).unwrap();
    let scratch = buffer(&mut b, 16, BufferUsage::empty(), MapIntent::Rarely);
    let sink = buffer(&mut b, 16, BufferUsage::empty(), MapIntent::Rarely);
    let set = b.create_query_set(QueryKind::OcclusionAny, 1).unwrap();
    b.begin_pass(&pass_of(&t, &set));
    run(&mut b, &p, &scratch, 0, (1, 1));
    b.end_pass();
    let (reference, _) = results(&mut b, &set, 0, 1);
    let one = reference[0];
    assert!(one > 0, "the triangle passes samples");
    for frame in 0..2 {
        b.copy_buffer(&scratch, 0, &sink, 0, 16);
        b.begin_pass(&pass_of(&t, &set));
        run(&mut b, &p, &scratch, 0, (3, 0b111));
        assert_eq!(pages(&b, &set), 2, "frame {frame}: the further page");
        run(&mut b, &p, &scratch, 0, (1, 1));
        run(&mut b, &p, &scratch, 0, (1, 0));
        b.begin_query(0);
        draw::draw(&mut b, &p);
        draw::draw(&mut b, &p);
        b.end_query();
        b.end_pass();
        b.submit();
        assert_eq!(b.status(), DeviceStatus::Ok, "frame {frame}");
        assert_eq!(pages(&b, &set), 2, "frame {frame}'s pages");
        let (resolved, read) = results(&mut b, &set, 0, 1);
        assert_eq!(
            (resolved, read),
            (vec![2 * one], vec![2 * one]),
            "frame {frame}"
        );
    }
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// A resolve of queries `0..1` leaves query 1, carried across splits just past the range, out.
///
/// Query 0 draws once and query 1 three times over 3 stretches; the range `0..1` resolves and
/// reads one triangle, and `0..2` both.
#[test]
fn a_resolve_ends_before_a_carried_query() {
    let mut b = device();
    let p = draw::prepare(&mut b, scene::Scene::Triangle, draw::Twist::None).unwrap();
    let t = draw::targets(&mut b, None).unwrap();
    let scratch = buffer(&mut b, 16, BufferUsage::empty(), MapIntent::Rarely);
    let sink = buffer(&mut b, 16, BufferUsage::empty(), MapIntent::Rarely);
    let set = b.create_query_set(QueryKind::OcclusionAny, 4).unwrap();
    b.copy_buffer(&scratch, 0, &sink, 0, 16);
    b.begin_pass(&pass_of(&t, &set));
    run(&mut b, &p, &scratch, 0, (1, 1));
    run(&mut b, &p, &scratch, 1, (3, 0b111));
    b.end_pass();
    let (first, first_read) = results(&mut b, &set, 0, 1);
    let one = first[0];
    assert!(one > 0, "the triangle passes samples");
    assert_eq!(first_read, [one], "query 0 alone, read");
    let (whole, whole_read) = results(&mut b, &set, 0, 2);
    assert_eq!(
        (whole, whole_read),
        (vec![one, 3 * one], vec![one, 3 * one])
    );
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// Spare counts add into results as 64-bit sums, or replace them.
///
/// The low word carries into the high one, pieces are taken in order (none to three a result),
/// and a piece marked `REPLACE` takes the place of what the result held.
#[test]
fn spare_counts_add_as_64_bit_integers_or_replace() {
    let mut gpu = device();
    // Each result as it was resolved, then the pieces (spare slot, replaces) added into it.
    let pieces: [(u64, &[(u32, bool)]); 7] = [
        (0x1_ffff_fff0, &[(0, false)]),
        (5, &[(1, false)]),
        (7, &[(1, false), (2, false)]),
        (9, &[(3, true), (4, false), (5, false)]),
        (100, &[(5, true)]),
        (0xffff_ffff, &[(4, false), (4, false), (4, false)]),
        (11, &[]),
    ];
    let spare: [u64; 6] = [0x20, 3, 0x2_0000_0004, 0xffff_ffff, 1, 6];
    let mut want = Vec::new();
    let mut pairs = Vec::new();
    for (place, &(start, added)) in pieces.iter().enumerate() {
        let mut v = start;
        for &(slot, replaces) in added {
            v = if replaces { 0 } else { v } + spare[slot as usize];
            pairs.extend([place as u32, slot + if replaces { REPLACE } else { 0 }]);
        }
        want.push(v);
    }
    assert_eq!(
        want,
        [
            0x2_0000_0010,
            8,
            0x2_0000_000e,
            0x1_0000_0006,
            6,
            0x1_0000_0002,
            11
        ]
    );
    let usage = wgpu::BufferUsages::STORAGE
        .union(wgpu::BufferUsages::COPY_SRC)
        .union(wgpu::BufferUsages::COPY_DST);
    let of = |gpu: &WebGpu, values: &[u64]| {
        let bytes: Vec<u8> = values.iter().flat_map(|v| v.to_le_bytes()).collect();
        let b = gpu.device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: bytes.len() as u64,
            usage,
            mapped_at_creation: false,
        });
        gpu.queue.write_buffer(&b, 0, &bytes);
        b
    };
    let starts: Vec<u64> = pieces.iter().map(|r| r.0).collect();
    let sums = of(&gpu, &starts);
    let spares = of(&gpu, &spare);
    let size = (starts.len() * 8) as u64;
    add_segments(
        &mut gpu,
        (&sums, 0, size),
        (&spares, 0, (spare.len() * 8) as u64),
        &pairs,
    );
    gpu.submit();
    let read = gpu.device.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size,
        usage: wgpu::BufferUsages::MAP_READ.union(wgpu::BufferUsages::COPY_DST),
        mapped_at_creation: false,
    });
    let mut encoder = gpu.device.create_command_encoder(&Default::default());
    encoder.copy_buffer_to_buffer(&sums, 0, &read, 0, size);
    let index = gpu.queue.submit([encoder.finish()]);
    let mapped = Arc::new(AtomicBool::new(false));
    let flag = mapped.clone();
    read.slice(..).map_async(wgpu::MapMode::Read, move |_| {
        flag.store(true, Ordering::Release);
    });
    crate::wait::until(&gpu.device, Some(index), || mapped.load(Ordering::Acquire));
    let got: Vec<u64> = read
        .slice(..)
        .get_mapped_range()
        .expect("the read buffer maps")
        .chunks(8)
        .map(|c| u64::from_le_bytes(c.try_into().unwrap()))
        .collect();
    assert_eq!(got, want);
    assert_eq!(gpu.status(), DeviceStatus::Ok);
}

/// Queries begun or ended out of turn fail the device.
///
/// Out of turn: a begin in a pass without an occlusion set, a begin while one runs, an end with
/// none running, and an end outside a pass. One begun and ended in turn is taken.
#[test]
fn queries_out_of_turn_fail_the_device() {
    use wcontainers_gpu::error::LossReason;
    let refused = DeviceStatus::Lost(LossReason::Error);
    let cases: [(&str, bool, &[bool]); 5] = [
        ("begin and end", true, &[true, false]),
        ("a begin without a set", false, &[true]),
        ("two begins", true, &[true, true]),
        ("an end with none running", true, &[false]),
        ("a begin, an end, an end", true, &[true, false, false]),
    ];
    for (what, with_set, calls) in cases {
        let mut b = device();
        let t = draw::targets(&mut b, None).unwrap();
        let set = b.create_query_set(QueryKind::OcclusionAny, 2).unwrap();
        let mut pass = pass_of(&t, &set);
        if !with_set {
            pass.occlusion = None;
        }
        b.begin_pass(&pass);
        for (k, &begin) in calls.iter().enumerate() {
            if begin {
                b.begin_query(k as u32);
            } else {
                b.end_query();
            }
        }
        b.end_pass();
        b.submit();
        let want = if what == "begin and end" {
            DeviceStatus::Ok
        } else {
            refused
        };
        assert_eq!(b.status(), want, "{what}");
    }
    let mut b = device();
    b.end_query();
    assert_eq!(b.status(), refused, "an end outside a pass");
}

/// A resolve of the last query of the first page leaves the first query of the next page out.
///
/// A set of 4097 queries has two own pages. Query 4095 draws once in its own slot; query 4096,
/// whose own page is the second, is begun on the first (in a spare slot of the second, after a
/// split) and carried across 2 more splits, drawing in each stretch. The resolve of `4095..4096`
/// gives one triangle; that of `4096..4097` three.
#[test]
fn a_resolve_ends_at_a_page_before_a_carried_query() {
    let mut b = device();
    let p = draw::prepare(&mut b, scene::Scene::Triangle, draw::Twist::None).unwrap();
    let t = draw::targets(&mut b, None).unwrap();
    let scratch = buffer(&mut b, 16, BufferUsage::empty(), MapIntent::Rarely);
    let sink = buffer(&mut b, 16, BufferUsage::empty(), MapIntent::Rarely);
    let set = b.create_query_set(QueryKind::OcclusionAny, 4097).unwrap();
    b.copy_buffer(&scratch, 0, &sink, 0, 16);
    b.begin_pass(&pass_of(&t, &set));
    run(&mut b, &p, &scratch, 4095, (1, 1));
    run(&mut b, &p, &scratch, 4096, (3, 0b111));
    b.end_pass();
    let (last, last_read) = results(&mut b, &set, 4095, 1);
    let one = last[0];
    assert!(one > 0, "the triangle passes samples");
    assert_eq!(last_read, [one], "query 4095 read");
    let (next, next_read) = results(&mut b, &set, 4096, 1);
    assert_eq!(
        (next, next_read),
        (vec![3 * one], vec![3 * one]),
        "query 4096"
    );
    assert_eq!(b.status(), DeviceStatus::Ok);
}
