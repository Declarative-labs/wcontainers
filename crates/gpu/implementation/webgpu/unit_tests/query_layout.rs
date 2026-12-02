//! Where resolved query results and carried spare slots lie in the regions they resolve into.
//!
//! Each of memory.rs `query_parts`, `query_places`, `query_place` and `SpareLayout` is stated
//! against a layout built here slot by slot from what WebGPU asks: a resolve writes from a
//! multiple of 256 bytes (32 results), so each page's part starts at the next such place, and no
//! query from a set's count on is resolved.
//!
//! Needs no device.

use crate::memory::{SpareLayout, query_parts, query_place, query_places};

/// Results a resolve's destination offset must be a multiple of: 256 bytes of 8-byte results.
const ALIGN: u32 = 256 / 8;

/// The place of each result of `first..first + count`, laid out one by one.
///
/// In order, a result that begins a new page of `max` queries goes to the next multiple of
/// `ALIGN`.
fn laid_out(first: u32, count: u32, max: u32) -> Vec<u32> {
    let mut places = Vec::new();
    let mut next = 0u32;
    for i in first..first + count {
        if i != first && i % max == 0 {
            next = next.div_ceil(ALIGN) * ALIGN;
        }
        places.push(next);
        next += 1;
    }
    places
}

/// The spare slots in the order they lie in the spare region, `None` for the gap.
///
/// First the last own page's spare slots, then the gap, then each further page's slots from a
/// multiple of `ALIGN`.
fn spare_slots(l: SpareLayout, pages: usize) -> Vec<Option<(usize, u32)>> {
    let mut out: Vec<Option<(usize, u32)>> = (l.own_in_last..l.own_in_last + l.spares_last)
        .map(|slot| Some((l.own_pages - 1, slot)))
        .collect();
    while !out.len().is_multiple_of(ALIGN as usize) {
        out.push(None);
    }
    for page in l.own_pages..pages {
        out.extend((0..l.max).map(|slot| Some((page, slot))));
    }
    out
}

struct Steps(u64);

impl Steps {
    fn below(&mut self, n: u32) -> u32 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        ((self.0 >> 33) % u64::from(n)) as u32
    }
}

/// Every result lies in its place, page by page at resolve alignments.
///
/// Each part's start, results and alignment and the places the region takes are stated too, for
/// ranges inside one page, across several, and at WebGPU's own page size.
#[test]
fn query_results_lie_page_by_page_at_resolve_alignments() {
    let mut steps = Steps(0x0e57_9a9e);
    let mut cases: Vec<(u32, u32, u32)> = vec![
        (0, 0, 4096),
        (0, 1, 4096),
        (4094, 4, 4096),
        (4095, 4098, 4096),
        (0, 10_000, 4096),
        (3, 0, 5),
    ];
    for _ in 0..3000 {
        let max = 1 + steps.below(70);
        let first = steps.below(5 * max);
        cases.push((first, steps.below(6 * max), max));
    }
    for (first, count, max) in cases {
        let what = format!("{count} from {first} in pages of {max}");
        let want = laid_out(first, count, max);
        let parts = query_parts(first, count, max);
        let mut seen = 0;
        for &(r, at, n) in &parts {
            assert_eq!(r, seen, "{what}: parts {parts:?}");
            assert!(n > 0, "{what}: an empty part");
            assert_eq!(at % ALIGN, 0, "{what}: parts {parts:?}");
            for k in 0..n {
                assert_eq!(at + k, want[(r + k) as usize], "{what}: parts {parts:?}");
            }
            seen += n;
        }
        assert_eq!(seen, count, "{what}");
        for i in first..first + count {
            assert_eq!(
                query_place(&parts, first, i, max),
                want[(i - first) as usize],
                "{what}: query {i}"
            );
        }
        assert_eq!(
            query_places(&parts),
            want.last().map_or(1, |p| p + 1),
            "{what}"
        );
    }
}

/// Every spare slot lies after the last own page's, then page by page.
///
/// The places the region takes and the resolves that fill it are stated too: one for the last own
/// page's spare slots when it has any, and one for each further page.
#[test]
fn spare_slots_lie_after_the_last_pages_then_page_by_page() {
    let mut steps = Steps(0x5ba7e);
    let mut cases = vec![
        // A set of WebGPU's largest size: no spare slot of its own, two further pages.
        (
            SpareLayout {
                own_pages: 1,
                own_in_last: 4096,
                spares_last: 0,
                max: 4096,
            },
            3,
        ),
        // Three queries and their three spare slots, two further pages.
        (
            SpareLayout {
                own_pages: 1,
                own_in_last: 3,
                spares_last: 3,
                max: 4096,
            },
            3,
        ),
        // A second own page of 904 queries with as many spare slots.
        (
            SpareLayout {
                own_pages: 2,
                own_in_last: 904,
                spares_last: 904,
                max: 4096,
            },
            4,
        ),
    ];
    for _ in 0..2000 {
        let max = 1 + steps.below(90);
        let own_pages = 1 + steps.below(3) as usize;
        let own_in_last = 1 + steps.below(max);
        let spares_last = steps.below(max - own_in_last + 1);
        let pages = own_pages + steps.below(4) as usize;
        cases.push((
            SpareLayout {
                own_pages,
                own_in_last,
                spares_last,
                max,
            },
            pages,
        ));
    }
    for (l, pages) in cases {
        let what = format!("{l:?} in {pages} pages");
        let slots = spare_slots(l, pages);
        assert_eq!(l.places(pages) as usize, slots.len(), "{what}");
        for (place, slot) in slots.iter().enumerate() {
            if let Some((page, slot)) = *slot {
                assert_eq!(
                    l.place(page, slot) as usize,
                    place,
                    "{what}: {page}, {slot}"
                );
            }
        }
        // The resolves: runs of one page's slots, in order, none empty.
        let mut want: Vec<(usize, std::ops::Range<u32>, u32)> = Vec::new();
        for (place, slot) in slots.iter().enumerate() {
            let Some((page, slot)) = *slot else { continue };
            match want.last_mut() {
                Some((p, range, _)) if *p == page => range.end = slot + 1,
                _ => want.push((page, slot..slot + 1, place as u32)),
            }
        }
        assert_eq!(l.resolves(pages), want, "{what}");
    }
}
