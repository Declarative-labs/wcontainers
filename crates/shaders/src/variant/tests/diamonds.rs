//! Direct3D's aliased line rule in the program (`LINE_DIAMOND`), beside the rule worked out here in whole
//! numbers: a line covers the pixels whose diamond it leaves (functional specification, 3.4.2).

use super::*;

/// Half a pixel in steps of 1/256 pixel, Direct3D's grid.
const HALF: i128 = 128;

type Point = [i64; 2];

/// Whether the point `x / d`, `y / d` lies in the diamond about the origin: nearer than half a pixel, x and y
/// added, or on its lower edges and bottom corner, or for a y-major line on its right corner.
fn inside([x, y, d]: [i128; 3], y_major: bool) -> bool {
    match (x.abs() + y.abs()).cmp(&(HALF * d)) {
        core::cmp::Ordering::Less => true,
        core::cmp::Ordering::Equal => y > 0 || y_major && y == 0 && x > 0,
        core::cmp::Ordering::Greater => false,
    }
}

/// Whether the line from `p` to `q`, steps from the pixel's centre, leaves the pixel's diamond: some point of it
/// is inside and its end is not. How far along the line a point is x and y added falls and then rises, turning
/// only where the line crosses an axis, so its ends, those crossings and a point between each two decide.
fn leaves(p: Point, q: Point) -> bool {
    let [px, py, qx, qy] = [p[0], p[1], q[0], q[1]].map(i128::from);
    let (dx, dy) = (qx - px, qy - py);
    let y_major = dy.abs() > dx.abs();
    // The places along the line, as fractions of it.
    let mut places = alloc::vec![(0, 1), (1, 1)];
    for (from, by) in [(px, dx), (py, dy)] {
        let (n, d) = if by < 0 { (from, -by) } else { (-from, by) };
        if d != 0 && (0..=d).contains(&n) {
            places.push((n, d));
        }
    }
    places.sort_by(|a, b| (a.0 * b.1).cmp(&(b.0 * a.1)));
    let between: Vec<_> = places
        .windows(2)
        .map(|w| (w[0].0 * w[1].1 + w[1].0 * w[0].1, 2 * w[0].1 * w[1].1))
        .collect();
    places.extend(between);
    let met = |&(n, d): &(i128, i128)| inside([px * d + dx * n, py * d + dy * n, d], y_major);
    !inside([qx, qy, 1], y_major) && places.iter().any(met)
}

/// A pixel program that keeps the pixels the rule gives lines whose ends it takes at location 1.
fn ruled() -> Program {
    program(
        ShaderStage::Fragment,
        &[],
        "@fragment fn main(@location(0) c: vec4<f32>) -> @location(0) vec4<f32> { return c; }",
    )
    .rewritten(&VariantKey {
        linked: LinkedValues {
            location: 1,
            clip_distances: 0,
        },
        ..flags(VariantFlags::LINE_DIAMOND)
    })
}

/// Whether `program` keeps the pixel of centre (10.5, 20.5), run at `at` in it, of the line from `p` to `q`, each
/// moved off the grid by `off` steps.
fn keeps(program: &Program, at: [f32; 2], p: Point, q: Point, off: f32) -> bool {
    let place = |[x, y]: Point| {
        [
            (x as f32 + off) / 256.0 + 10.5,
            (y as f32 - off) / 256.0 + 20.5,
        ]
    };
    let ([x0, y0], [x1, y1]) = (place(p), place(q));
    let mut machine = program.machine(|v| panic!("{v:?}"));
    let end = machine.enter(program.arguments(|binding| match binding {
        Binding::Location { location: 0, .. } => vec4([0.5; 4]),
        Binding::Location { location: 1, .. } => vec4([x0, y0, x1, y1]),
        Binding::BuiltIn(BuiltIn::Position { .. }) => vec4([at[0], at[1], 0.25, 1.0]),
        other => panic!("{other:?}"),
    }));
    match end {
        End::Killed => false,
        end => {
            assert_eq!(located(&program.outputs(end), 0), &vec4([0.5; 4]));
            true
        }
    }
}

/// Whole numbers below `n` that follow no pattern of the rule's.
struct Numbers(u64);

impl Numbers {
    fn below(&mut self, n: u64) -> i64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        ((self.0 >> 33) % n) as i64
    }
}

/// Lines between places a quarter of a pixel apart, which run through the diamond's corners and along its edges,
/// and between ones an eighth and a 256th apart: the program keeps the pixels the rule gives.
#[test]
fn lines_cover_the_pixels_whose_diamond_they_leave() {
    let program = ruled();
    let at = [10.5, 20.5];
    let grid: Vec<Point> = (-3..=3)
        .flat_map(|x| (-3..=3).map(move |y| [64 * x, 64 * y]))
        .collect();
    let mut kept = 0;
    for &p in &grid {
        for &q in &grid {
            let want = leaves(p, q);
            kept += u32::from(want);
            assert_eq!(keeps(&program, at, p, q, 0.0), want, "{p:?} to {q:?}");
        }
    }
    assert!(
        (400..2000).contains(&kept),
        "{kept} of the 2401 lines cover the pixel"
    );
    let mut numbers = Numbers(1);
    // Ends on the diamond's outline, in each quarter of it.
    for k in [0, 1, 40, 127, 128] {
        for [x, y] in [[k, 128 - k], [-k, 128 - k], [k, k - 128], [-k, k - 128]] {
            for _ in 0..40 {
                let other = [(); 2].map(|()| numbers.below(600) - 300);
                for (p, q) in [([x, y], other), (other, [x, y])] {
                    assert_eq!(
                        keeps(&program, at, p, q, 0.0),
                        leaves(p, q),
                        "{p:?} to {q:?}"
                    );
                }
            }
        }
    }
    for (step, reach) in [(32, 8), (1, 300), (1, 130)] {
        for _ in 0..1500 {
            let [a, b, c, d] =
                [(); 4].map(|()| step * (numbers.below(2 * reach + 1) - reach as i64));
            let (p, q) = ([a, b], [c, d]);
            assert_eq!(
                keeps(&program, at, p, q, 0.0),
                leaves(p, q),
                "{p:?} to {q:?}"
            );
        }
    }
}

/// Lines with ends as far as 32,768 pixels from the pixel, which pass close by it, are told apart exactly.
#[test]
fn long_lines_are_told_apart_exactly() {
    let program = ruled();
    let mut numbers = Numbers(2);
    let mut kept = 0;
    for _ in 0..3000 {
        let reach = 1 << (9 + numbers.below(15));
        let [x, y] = [(); 2].map(|()| numbers.below(2 * reach + 1) - reach as i64);
        // The other end beyond the pixel, near the line through its centre.
        let [n, d] = [1 + numbers.below(8), 1 + numbers.below(8)];
        let near = |v: i64, off: i64| (-v * n / d + off).clamp(-(1 << 23), 1 << 23);
        let (p, q) = (
            [x, y],
            [
                near(x, numbers.below(600) - 300),
                near(y, numbers.below(600) - 300),
            ],
        );
        let want = leaves(p, q);
        kept += u32::from(want);
        assert_eq!(
            keeps(&program, [10.5, 20.5], p, q, 0.0),
            want,
            "{p:?} to {q:?}"
        );
    }
    assert!(
        (600..2700).contains(&kept),
        "{kept} of 3000 lines cover the pixel"
    );
    // Through a corner of the diamond exactly.
    for corner in [[0, -128], [0, 128], [-128, 0], [128, 0]] {
        for _ in 0..200 {
            let along = [(); 2].map(|()| numbers.below(2000) - 1000);
            let [back, on] = [(); 2].map(|()| 1 + numbers.below(8000));
            let end = |by: i64| [corner[0] + by * along[0], corner[1] + by * along[1]];
            let (p, q) = (end(-back), end(on));
            assert_eq!(
                keeps(&program, [10.5, 20.5], p, q, 0.0),
                leaves(p, q),
                "{p:?} to {q:?}"
            );
        }
    }
}

/// The ends are taken on Direct3D's grid, the nearest place of it to each, and the pixel is the one a sample lies
/// in, wherever in it the sample is.
#[test]
fn a_line_is_ruled_on_the_grid_for_the_whole_pixel() {
    let program = ruled();
    let ends: Vec<Point> = [-128, 0, 128, 300]
        .into_iter()
        .flat_map(|x| [-128, 0, 128, 300].map(|y| [x, y]))
        .collect();
    let lines = ends.iter().flat_map(|&p| ends.iter().map(move |&q| (p, q)));
    for (p, q) in lines {
        let want = leaves(p, q);
        for off in [-0.375, 0.0, 0.375] {
            for at in [[10.5, 20.5], [10.0625, 20.9375], [10.0, 20.0]] {
                assert_eq!(
                    keeps(&program, at, p, q, off),
                    want,
                    "{p:?} to {q:?} at {at:?}"
                );
            }
        }
    }
}
