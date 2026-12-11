//! A search of the counts of cores above the largest that Kani's harnesses try: each core gets a memory holding no block.
//!
//! SEARCH EXHAUSTIVENESS FALLBACK: Kani's harness of one large count finishes for `MANY_CORES` cores and runs past twenty minutes
//! for four times as many (measured), so it cannot reach the counts above it. proptest draws them instead, from just above
//! `MANY_CORES` up to `DRAWN_CORES`, most often next to either end and next to each power of two between, where a cap would sit.
use super::*;
use proptest::prelude::*;

/// The most cores a draw asks memories for: far more logical cores than a host has, still under a millisecond a draw.
const DRAWN_CORES: u64 = 1 << u16::BITS;

/// How many counts the search draws.
const CASES: u32 = 1024;

/// Draws a count above `MANY_CORES` up to `DRAWN_CORES`: anywhere, or next to either end or to a power of two between.
fn any_count_above_kani() -> impl Strategy<Value = u64> {
    let powers = (MANY_CORES.ilog2() + 1)..=DRAWN_CORES.ilog2();
    prop_oneof![
        1 => (MANY_CORES + 1)..=DRAWN_CORES,
        1 => (0..=8u64).prop_map(|step| MANY_CORES + 1 + step),
        1 => (0..=8u64).prop_map(|step| DRAWN_CORES - step),
        1 => (powers, 0..=2u64).prop_map(|(power, step)| (1u64 << power) - 1 + step),
    ]
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(CASES))]

    #[test]
    fn each_of_more_cores_than_kani_tries_gets_a_memory_holding_no_block(cores in any_count_above_kani()) {
        let memories = StaticCoreMemory::for_cores(cores);
        prop_assert_eq!(memories.len() as u64, cores);
        prop_assert!(memories.iter().all(|memory| memory.chunks.is_empty()));
    }
}
