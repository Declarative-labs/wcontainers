//! Lines drawn as rectangles, in one dispatch (`lines.wgsl`) and a vertex at a time (`line_replay.wgsl`).

use super::*;

/// The screen a line is drawn on: half its viewport's size and its corner, in pixels, and how far past the line and
/// past its ends its rectangle reaches.
pub(super) struct Screen {
    pub(super) half_size: [f64; 2],
    pub(super) origin: [f64; 2],
    pub(super) across: f64,
    pub(super) along: f64,
}

const SCREEN: Screen = Screen {
    half_size: [64.0, 32.0],
    origin: [8.0, 4.0],
    across: 1.25,
    along: 0.75,
};

/// Slots after the position: taken with perspective, taken without, the first vertex's, and with perspective again.
pub(super) const SLOTS_AFTER: usize = 4;
const LINEAR: usize = 1;
const FIRST: usize = 2;
const INTERPOLATED: u32 = 0b1011;
const LINEAR_BITS: u32 = 0b0110;
/// Slots of a vertex record: the position and the ones after it.
const RECORD_SLOTS: usize = 1 + SLOTS_AFTER;

pub(super) type Four = [f64; 4];

/// A line's vertex: its clip position and its slots, floats.
#[derive(Clone, Copy, Debug)]
pub(super) struct Vertex {
    pub(super) position: Four,
    pub(super) slots: [Four; SLOTS_AFTER],
}

impl Vertex {
    pub(super) fn words(&self) -> Vec<[u32; 4]> {
        let four = |v: Four| v.map(|c| (c as f32).to_bits());
        core::iter::once(self.position)
            .chain(self.slots)
            .map(four)
            .collect()
    }
}

/// `t` of the way from `a` to `b`.
fn between(a: Four, b: Four, t: f64) -> Four {
    core::array::from_fn(|c| a[c] + (b[c] - a[c]) * t)
}

/// The corner `k` of a line's rectangle: before its first end (0 and 1) or past its second, on either side.
pub(super) struct Corner {
    /// Where it is drawn, in pixels from the viewport's centre with y up, and its depth and w.
    place: [f64; 4],
    slots: [Four; SLOTS_AFTER],
    coverage: Four,
}

/// The rectangle about the line from `p` to `q`, cut where it crosses the plane of the points whose z plus `near_w`
/// times w is zero; none where nothing of it is in front of that plane or on the screen. What a corner's values are
/// at follows the screen: one over w and a value over w are linear there, and so is a value taken without
/// perspective.
pub(super) fn rectangle(
    p: &Vertex,
    q: &Vertex,
    near_w: f64,
    ends: bool,
    screen: &Screen,
) -> Option<[Corner; 4]> {
    let Screen {
        half_size,
        origin,
        across,
        along: beyond,
    } = screen;
    let near = |v: &Vertex| v.position[2] + near_w * v.position[3];
    let at = |t: f64| Vertex {
        position: between(p.position, q.position, t),
        slots: core::array::from_fn(|s| between(p.slots[s], q.slots[s], t)),
    };
    let crossing = near(p) / (near(p) - near(q));
    let (from, to) = match (near(p) < 0.0, near(q) < 0.0) {
        (true, true) => return None,
        (true, false) => (at(crossing), *q),
        (false, true) => (*p, at(crossing)),
        (false, false) => (*p, *q),
    };
    let placed = |v: &Vertex| {
        let [x, y, _, w] = v.position;
        [x / w * half_size[0], y / w * half_size[1]]
    };
    let ([ax, ay], [bx, by]) = (placed(&from), placed(&to));
    let length = (bx - ax).hypot(by - ay);
    if from.position[3] <= 0.0 || to.position[3] <= 0.0 || length == 0.0 {
        return None;
    }
    let along = [(bx - ax) / length, (by - ay) / length];
    let side = match ends {
        false => [-along[1], along[0]],
        // The aliased rule widens along the axis the line runs along less.
        true if along[0].abs() >= along[1].abs() => [0.0, 1.0],
        true => [1.0, 0.0],
    };
    // A window position on the grid of 1/256 pixel, y down.
    let window = |[x, y]: [f64; 2]| {
        let place = [origin[0] + half_size[0] + x, origin[1] + half_size[1] - y];
        place.map(|v| (v * 256.0).round_ties_even() / 256.0)
    };
    Some(core::array::from_fn(|k| {
        let past = if k < 2 { -beyond } else { length + beyond };
        let beside = if k % 2 == 0 { -across } else { *across };
        let s = past / length;
        let inverse = |v: &Vertex| 1.0 / v.position[3];
        let w = 1.0 / (inverse(&from) * (1.0 - s) + inverse(&to) * s);
        let perspective = |a: Four, b: Four| -> Four {
            core::array::from_fn(|c| {
                w * (a[c] * inverse(&from) * (1.0 - s) + b[c] * inverse(&to) * s)
            })
        };
        let z = perspective(from.position, to.position)[2];
        Corner {
            place: [
                ax + along[0] * past + side[0] * beside,
                ay + along[1] * past + side[1] * beside,
                z,
                w,
            ],
            slots: core::array::from_fn(|n| match n {
                LINEAR => between(from.slots[n], to.slots[n], s),
                FIRST => p.slots[n],
                _ => perspective(from.slots[n], to.slots[n]),
            }),
            coverage: match ends {
                false => [beside, past, length, 0.0],
                true => {
                    let ([x0, y0], [x1, y1]) = (window([ax, ay]), window([bx, by]));
                    [x0, y0, x1, y1]
                }
            },
        }
    }))
}

fn close(got: Four, want: Four, what: &str) {
    for (got, want) in got.into_iter().zip(want) {
        let near = (got - want).abs() <= 2e-4 * want.abs().max(1.0);
        assert!(near, "{got} of {want}: {what}");
    }
}

/// Corner record `record` is corner `k` of `want`, or for a line not drawn a record whose position is `first`'s.
pub(super) fn check(
    record: &[[u32; 4]],
    want: &Option<[Corner; 4]>,
    k: usize,
    first: [u32; 4],
    screen: &Screen,
    what: &str,
) {
    let floats = |slot: [u32; 4]| slot.map(|w| f64::from(f32::from_bits(w)));
    let Some(corners) = want else {
        assert_eq!(
            record[0], first,
            "a line not drawn has four equal corners: {what}"
        );
        assert!(
            floats(first).iter().all(|v| v.is_finite()),
            "{first:x?}: {what}"
        );
        return;
    };
    let corner = &corners[k];
    let [x, y, z, w] = floats(record[0]);
    let half_size = screen.half_size;
    let place = [x / w * half_size[0], y / w * half_size[1], z, w];
    close(place, corner.place, what);
    for (slot, want) in record[1..].iter().zip(&corner.slots) {
        close(floats(*slot), *want, what);
    }
    // Pixels, and places on a grid of 1/256 of one.
    let coverage = floats(record[RECORD_SLOTS]);
    let near = coverage
        .iter()
        .zip(&corner.coverage)
        .all(|(got, want)| (got - want).abs() < 1e-3);
    assert!(near, "{coverage:?} of {:?}: {what}", corner.coverage);
}

/// Lines in every direction, with ends of differing w, crossing the near plane either way, behind it, of no length,
/// and with an end behind the eye.
pub(super) fn vertices() -> Vec<Vertex> {
    let mut numbers = Numbers(7);
    let positions: [Four; 36] = [
        [-0.5, -0.25, 0.25, 1.0],
        [0.5, 0.375, 0.5, 1.0],
        [0.25, -1.5, 0.5, 2.0],
        [0.5, 2.0, 3.0, 4.0],
        [1.0, 0.25, 0.5, 2.0],
        [-0.5, 0.125, 0.25, 0.5],
        [0.0, 0.5, 0.25, 1.0],
        [0.0, -0.5, 0.25, 1.0],
        // The first end behind the plane, then the second.
        [-0.5, 0.25, -0.5, 1.0],
        [0.75, 0.5, 1.5, 3.0],
        [0.5, -0.5, 0.75, 1.5],
        [-1.0, 0.75, -0.25, 2.0],
        // Behind it.
        [0.5, 0.5, -0.5, 1.0],
        [-0.5, 0.25, -0.125, 1.0],
        // Of no length on the screen, and with one of no size at all.
        [0.25, 0.25, 0.5, 1.0],
        [0.5, 0.5, 0.5, 2.0],
        // An end behind the eye.
        [0.25, 0.5, 0.5, -1.0],
        [0.5, 0.25, 0.5, 1.0],
        [0.5, 0.25, 0.5, 1.0],
        [0.25, 0.5, 0.5, -1.0],
        // On the plane, at an end.
        [0.5, 0.25, 0.0, 1.0],
        [-0.5, 0.25, 0.5, 1.0],
        // Along the diagonal of the screen's pixels.
        [-0.25, -0.5, 0.5, 1.0],
        [0.25, 0.5, 0.5, 1.0],
        // Between places off the grid of window positions.
        [-0.123, 0.456, 0.5, 1.0],
        [0.789, -0.321, 0.75, 1.25],
        // With the first end in front of a plane at -w alone.
        [-0.5, 0.25, -1.5, 2.0],
        [0.75, 0.5, 1.0, 1.0],
        // On the plane, all of it.
        [-0.5, 0.25, 0.0, 1.0],
        [0.75, 0.5, 0.0, 1.0],
        // Half a pixel long.
        [0.25, 0.25, 0.5, 1.0],
        [0.2578125, 0.25, 0.5, 1.0],
        // An end in the plane of the eye.
        [0.25, 0.5, 0.5, 0.0],
        [0.5, 0.25, 0.5, 1.0],
        [0.5, 0.25, 0.5, 1.0],
        [0.25, 0.5, 0.5, 0.0],
    ];
    let mut value = || f64::from(numbers.below(4096)) / 64.0 - 32.0;
    let vertex = |position| Vertex {
        position,
        // The last slot's as a slot of two clip distances: its other places zero.
        slots: core::array::from_fn(|n| {
            core::array::from_fn(|c| {
                if n + 1 < SLOTS_AFTER || c < 2 {
                    value()
                } else {
                    0.0
                }
            })
        }),
    };
    positions.map(vertex).to_vec()
}

/// The order of a rectangle's corners in its two triangles.
pub(super) const TRIANGLES: [u32; 6] = [0, 1, 2, 2, 1, 3];

/// One dispatch writes each line's rectangle and its triangles' indices, for the lines of a list or a strip, of each
/// instance.
#[test]
fn a_dispatch_writes_each_lines_rectangle() {
    let program = line_program().expect("the program").module;
    let all = vertices();
    let words: Vec<u32> = all.iter().flat_map(Vertex::words).flatten().collect();
    // A list of eighteen lines or a strip of thirty-five, and two instances of lists and strips of half as many
    // vertices.
    for (strip, primitives, count, instances) in [
        (0, 18, 36, 1),
        (1, 35, 36, 1),
        (0, 8, 18, 2),
        (1, 17, 18, 2),
    ] {
        for ends in [false, true] {
            let units = primitives * instances;
            let out_slots = RECORD_SLOTS + 1;
            let index_base = units * 4 * 4 * out_slots as u32 + 3;
            let size = (index_base + units * 6 + 2) as usize;
            let values = constants(
                &[
                    units,
                    primitives,
                    count,
                    strip,
                    4 * RECORD_SLOTS as u32,
                    4 * out_slots as u32,
                    index_base,
                    INTERPOLATED,
                    LINEAR_BITS,
                    ends.into(),
                ],
                &[
                    SCREEN.half_size[0] as f32,
                    SCREEN.half_size[1] as f32,
                    SCREEN.across as f32,
                    SCREEN.along as f32,
                    SCREEN.origin[0] as f32,
                    SCREEN.origin[1] as f32,
                ],
            );
            let before = untouched(size);
            let given = [
                ("values", values),
                ("records", parts(u, &words)),
                ("corners", parts(u, &before)),
            ];
            let left = dispatched(&program, 0..units + 3, &given, "corners");
            let record = |n: usize| {
                let words = &left[n * 4 * out_slots..][..4 * out_slots];
                words.as_chunks::<4>().0
            };
            for unit in 0..units {
                let (instance, line) = (unit / primitives, unit % primitives);
                let first = instance * count + if strip == 1 { line } else { 2 * line };
                let [p, q] = [first, first + 1].map(|v| &all[v as usize]);
                let want = rectangle(p, q, 0.0, ends, &SCREEN);
                let base = 4 * unit as usize;
                for k in 0..4 {
                    let what = format!("line {unit}, strip {strip}, corner {k}, ends {ends}");
                    check(record(base + k), &want, k, record(base)[0], &SCREEN, &what);
                }
                let at = (index_base + 6 * unit) as usize;
                let indices = TRIANGLES.map(|c| base as u32 + c);
                assert_eq!(left[at..at + 6], indices);
            }
            // Nothing is written between the two lists or past them.
            let gap = (index_base - 3) as usize..index_base as usize;
            assert_eq!(left[gap.clone()], before[gap]);
            assert_eq!(left[size - 2..], before[size - 2..]);
        }
    }
}

/// Without compute each vertex of the two triangles is its corner, of records read from a texture, before a near
/// plane at a clip depth of zero or, where the depth was rewritten, of -w.
#[test]
fn a_replay_gives_each_vertex_its_corner() {
    let slots = RECORD_SLOTS as u32 + 1;
    let program = line_replay_program(slots).expect("the program").module;
    let all = vertices();
    let words: Vec<[u32; 4]> = all.iter().flat_map(Vertex::words).collect();
    for near_w in [0.0, 1.0, 0.25] {
        for ends in [false, true] {
            let values = Value::Parts(alloc::vec![
                u(INTERPOLATED),
                u(LINEAR_BITS),
                f(near_w as f32),
                u(ends.into()),
                f(SCREEN.half_size[0] as f32),
                f(SCREEN.half_size[1] as f32),
                f(SCREEN.across as f32),
                f(SCREEN.along as f32),
                f(SCREEN.origin[0] as f32),
                f(SCREEN.origin[1] as f32),
                parts(u, &[0, 0]),
            ]);
            for unit in 0..all.len() / 2 {
                let mut records = Vec::new();
                for k in 0..6 {
                    let mut machine = Machine::new(&program).textured(|t| texel(t, 7, &words));
                    machine.set("values", values.clone());
                    let vertex = (6 * unit + k) as u32;
                    let corner = machine.run(LINE_REPLAY_FUNCTION, alloc::vec![u(vertex)]);
                    let corner = corner.expect("a record").words();
                    records.push(corner.as_chunks::<4>().0.to_vec());
                }
                let want = rectangle(&all[2 * unit], &all[2 * unit + 1], near_w, ends, &SCREEN);
                for (record, k) in records.iter().zip(TRIANGLES) {
                    let what = format!("line {unit}, corner {k}, ends {ends}, near {near_w}");
                    check(record, &want, k as usize, records[0][0], &SCREEN, &what);
                }
            }
        }
    }
}
