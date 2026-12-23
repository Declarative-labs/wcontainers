//! The tessellator (`tessellator.wgsl`) beside Microsoft's reference tessellator, whose points and indices of the
//! patches `tests/tessellator/tessellations.cpp` names are in `tessellations.bin`.

use super::*;

/// The words of a patch in the file: its domain, partitioning and output, its six factors' bits, how many points and
/// indices it has, and their hash, low word first.
const PATCH_WORDS: usize = 13;
const PATCHES: &[u8] = include_bytes!("../../../tests/tessellator/tessellations.bin");

/// The codes of `tessellator.wgsl`'s outputs and passes.
const LINE: u32 = 1;
const CLOCKWISE: u32 = 2;
const COUNTED: u32 = 0;
const WRITTEN: u32 = 2;

/// Words before the first patch's counts, and before the first index.
const COUNTS: usize = tess::COUNTS_BASE as usize;
const INDICES: usize = tess::INDEX_HEADER as usize;

/// The place of the patch made among those of its draw.
const PATCH: usize = 5;

struct Patch {
    domain: u32,
    partitioning: u32,
    output: u32,
    factors: [u32; 6],
    points: u32,
    indices: u32,
    hash: u64,
}

fn patches() -> Vec<Patch> {
    let words: Vec<u32> = PATCHES
        .as_chunks::<4>()
        .0
        .iter()
        .map(|w| u32::from_le_bytes(*w))
        .collect();
    let (patches, rest) = words.as_chunks::<PATCH_WORDS>();
    assert!(rest.is_empty() && patches.len() > 1000);
    patches
        .iter()
        .map(|p| Patch {
            domain: p[0],
            partitioning: p[1],
            output: p[2],
            factors: core::array::from_fn(|k| p[3 + k]),
            points: p[9],
            indices: p[10],
            hash: u64::from(p[11]) | u64::from(p[12]) << 32,
        })
        .collect()
}

/// The 64-bit FNV-1a hash of `words`, taken a word at a time.
fn hashed(words: impl Iterator<Item = u32>) -> u64 {
    words.fold(0xcbf2_9ce4_8422_2325, |hash, w| {
        (hash ^ u64::from(w)).wrapping_mul(0x100_0000_01b3)
    })
}

/// What the tessellator leaves of `patch`, the last of six patches of a draw of two instances of three whose others are
/// culled: its points, each with the patch's number and its number in the instance, and its indices from the draw's
/// first of its points. Its points and indices go after `before` of each.
fn made(program: &Module, patch: &Patch, rotate: u32, before: u32) -> (Vec<[u32; 4]>, Vec<u32>) {
    // The hull stage's header says how many words a patch's record has and where its factors start in it.
    let mut hull = alloc::vec![77; tess::HEADER_WORDS as usize];
    hull[tess::PATCH_WORDS as usize] = 8;
    hull[tess::FACTOR_BASE as usize] = 2;
    hull.extend([0; 8 * PATCH]);
    hull.extend([66, 66]);
    hull.extend(patch.factors);
    let run = |mode: u32, counts: &[u32]| {
        let mut machine = Machine::new(program);
        let values = [
            PATCH as u32 + 1,
            mode,
            patch.domain,
            patch.partitioning,
            patch.output,
            3,
            rotate,
            0,
        ];
        machine.set("tv", constants(&values, &[]));
        machine.set("patches", parts(u, &hull));
        machine.set("counts", parts(u, counts));
        let untouched = parts(u, &[u32::MAX; 4]);
        let points = alloc::vec![untouched; (before + patch.points + 1) as usize];
        machine.set("points", Value::Parts(points));
        let indices = alloc::vec![u32::MAX; INDICES + (before + patch.indices + 1) as usize];
        machine.set("indices", parts(u, &indices));
        // The invocation after the last patch's does nothing.
        for place in [PATCH as u32, PATCH as u32 + 1] {
            machine.enter(alloc::vec![parts(u, &[place, 0, 0]), u(place)]);
        }
        ["counts", "points", "indices"].map(|name| machine.global(name).words())
    };
    const OWN: usize = COUNTS + 2 * PATCH;
    let unset = [9; OWN + 4];
    let [counts, ..] = run(COUNTED, &unset);
    assert_eq!(counts[OWN..], [patch.points, patch.indices, 9, 9]);
    assert_eq!(counts[..OWN], unset[..OWN]);
    let mut placed = unset;
    placed[OWN..OWN + 2].copy_from_slice(&[before, INDICES as u32 + before]);
    let [_, points, indices] = run(WRITTEN, &placed);
    let points = points.as_chunks::<4>().0;
    let own = before as usize..(before + patch.points) as usize;
    let listed = INDICES + before as usize..INDICES + (before + patch.indices) as usize;
    let beside = |k: usize, own: &core::ops::Range<usize>| !own.contains(&k);
    assert!(
        points
            .iter()
            .enumerate()
            .all(|(k, p)| beside(k, &own) == (*p == [u32::MAX; 4]))
    );
    assert!(
        indices
            .iter()
            .enumerate()
            .all(|(k, &i)| beside(k, &listed) == (i == u32::MAX))
    );
    (points[own].to_vec(), indices[listed].to_vec())
}

/// Checks the patches of `domain` the file has.
fn check(domain: u32) {
    let program = tessellator_program().expect("the program").module;
    let mut whole = 0;
    for (n, patch) in patches()
        .iter()
        .enumerate()
        .filter(|(_, p)| p.domain == domain)
    {
        let before = (n % 5) as u32;
        let what = || {
            let factors = patch.factors.map(f32::from_bits);
            format!(
                "{domain} {} {}: {factors:?}",
                patch.partitioning, patch.output
            )
        };
        let (points, indices) = made(&program, patch, 0, before);
        assert!(
            points.iter().all(|p| p[2..] == [PATCH as u32, 2]),
            "{}",
            what()
        );
        let places = points.iter().flat_map(|p| [p[0], p[1]]);
        let hash = hashed(places.chain(indices.iter().map(|i| i - before)));
        assert_eq!(hash, patch.hash, "{}", what());
        whole += u32::from(patch.points != 0);
        // Turned so that the vertex flat values come from is where the draw takes them: the last of each line or
        // triangle leads, or the first trails.
        if n % 7 != 0 || patch.output < LINE || patch.output == LINE && domain != 2 {
            continue;
        }
        for rotate in [1, 2] {
            let (turned_points, turned) = made(&program, patch, rotate, before);
            assert_eq!(turned_points, points, "{}", what());
            let size = if patch.output >= CLOCKWISE { 3 } else { 2 };
            let want: Vec<u32> = indices
                .chunks(size)
                .flat_map(|primitive| {
                    let mut primitive = primitive.to_vec();
                    match rotate {
                        1 => primitive.rotate_right(1),
                        _ => primitive.rotate_left(1),
                    }
                    primitive
                })
                .collect();
            assert_eq!(turned, want, "{}, turned {rotate}", what());
        }
    }
    assert!(whole > 300, "{whole} patches of the domain are drawn");
}

#[test]
fn triangle_patches_are_the_references() {
    check(0);
}

#[test]
fn quad_patches_are_the_references() {
    check(1);
}

#[test]
fn isoline_patches_are_the_references() {
    check(2);
}

/// The pass between the two gives each patch its first point and index, after every one of the patches before it,
/// and writes the draw's arguments, for fewer patches than the program's workgroup, as many and more.
#[test]
fn each_patch_is_placed_after_the_ones_before_it() {
    let program = tessellator_program().expect("the program").module;
    let mut numbers = Numbers(4);
    for patches in [1u32, 2, 63, 64, 65, 200] {
        let made: Vec<[u32; 2]> = (0..patches)
            .map(|_| [numbers.below(9), 3 * numbers.below(9)])
            .collect();
        let mut counts = alloc::vec![9; COUNTS];
        counts.extend(made.iter().flatten());
        counts.extend([8, 8]);
        let values = constants(&[patches, 1, 0, 0, CLOCKWISE, 1, 0, 0], &[]);
        let given = [
            ("tv", values),
            ("counts", parts(u, &counts)),
            ("indices", parts(u, &[7; INDICES + 1])),
        ];
        for backwards in [false, true] {
            let left = workgroup_of(&program, 64, backwards, &given, &["counts", "indices"]);
            let [placed, indices] = [0, 1].map(|k| left[k].words());
            let mut at = [0, INDICES as u32];
            let mut want = Vec::new();
            for made in &made {
                want.extend(at);
                at = [at[0] + made[0], at[1] + made[1]];
            }
            let [points, total] = [at[0], at[1] - INDICES as u32];
            // An indexed indirect draw: its indices, one instance, from the first index, base vertex and instance
            // zero; then the points.
            let mut arguments = alloc::vec![total, 1, INDICES as u32, 0, 0, points, 9, 9];
            arguments.extend(want);
            arguments.extend([8, 8]);
            assert_eq!(placed, arguments, "{patches} patches");
            assert_eq!(indices, [total, 7, 7, 7, 7]);
        }
    }
}
