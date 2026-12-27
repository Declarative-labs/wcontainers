//! Stream output (`stream_out.wgsl`) beside Direct3D's stage (functional specification, 14), worked out here.

use super::*;

/// Words per vertex record.
const WORDS: u32 = 12;

/// An element of the stream's vertices: its buffer, its first component and how many, its byte in the vertex and its
/// slot of the record.
#[derive(Clone, Copy, Debug)]
struct Element {
    buffer: u32,
    first: u32,
    count: u32,
    offset: u32,
    slot: u32,
}

/// Where a draw's primitives come from.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Source {
    /// A geometry shader's strips, of its invocations' index slots.
    Geometry,
    /// The same where an API's last vertex provokes, OpenGL's order (OpenGL 4.6, 13.4).
    GeometryLast,
    /// The API's vertices, a list's or a strip's, of two instances.
    List,
    Strip,
    /// The primitives a stage before listed.
    Listed,
    /// An indexed strip's, listed for each instance, fewer than its indices could make.
    ListedStrip,
}

const ELEMENTS: [Element; 4] = [
    Element {
        buffer: 0,
        first: 1,
        count: 2,
        offset: 4,
        slot: 1,
    },
    Element {
        buffer: 2,
        first: 0,
        count: 4,
        offset: 0,
        slot: 2,
    },
    Element {
        buffer: 0,
        first: 3,
        count: 1,
        offset: 12,
        slot: 0,
    },
    Element {
        buffer: 2,
        first: 2,
        count: 1,
        offset: 16,
        slot: 0,
    },
];
/// Bytes per vertex in each buffer.
const STRIDES: [u32; 4] = [20, 0, 24, 0];

/// A draw of `units` units (invocations, or primitives) of primitives of `vertices` each into buffers of `sizes`
/// bytes filled as `filled` says, for stream `stream`: what the program leaves is what the stage writes.
fn check(
    source: Source,
    units: u32,
    vertices: u32,
    sizes: [u32; 4],
    filled: [u32; 4],
    stream: u32,
) {
    let program = stream_program().expect("the program").module;
    let what = format!("{source:?}, {units} units of {vertices}, {sizes:?} from {filled:?}");
    let mut numbers = Numbers(u64::from(units) + 11);
    const SLOTS: u32 = 7;
    let instances = if matches!(source, Source::List | Source::Strip) {
        2
    } else {
        1
    };
    let primitives = units.div_ceil(instances).max(1);
    let units = primitives.min(units) * instances;
    let count = match source {
        Source::Strip => primitives + vertices - 1,
        _ => primitives * vertices,
    };
    let records = 700 + instances * count;
    let mut data: Vec<u32> = (0..records * WORDS).map(|k| 0x1000_0000 + k).collect();
    let index_base = data.len() as u32;
    let mut list = alloc::vec![0, 7, 7, 7];
    // Each primitive's records, in the order the stage has them.
    let mut made: Vec<Vec<u32>> = Vec::new();
    match source {
        Source::Geometry | Source::GeometryLast => {
            for _ in 0..units {
                let places: Vec<u32> = (0..SLOTS)
                    .map(|_| match numbers.below(5) {
                        0 => u32::MAX,
                        _ => numbers.below(records),
                    })
                    .collect();
                for strip in places.split(|&v| v == u32::MAX) {
                    let whole = (strip.len() + 1).saturating_sub(vertices as usize);
                    made.extend((0..whole as u32).map(|n| {
                        let mut of = of_strip(n, vertices);
                        if source == Source::GeometryLast && vertices == 3 && n % 2 == 1 {
                            of = alloc::vec![n + 1, n, n + 2];
                        }
                        of.into_iter().map(|k| strip[k as usize]).collect()
                    }));
                }
                data.extend(places);
            }
        }
        Source::Listed => {
            list.extend((0..units * vertices).map(|_| numbers.below(records)));
            list[0] = units * vertices;
            made.extend(list[4..].chunks(vertices as usize).map(<[u32]>::to_vec));
        }
        Source::List | Source::Strip | Source::ListedStrip => {
            let kept = match source {
                Source::ListedStrip => primitives - primitives / 3,
                _ => primitives,
            };
            list[0] = kept * vertices;
            for unit in 0..units {
                let (instance, n) = (unit / primitives, unit % primitives);
                let of = match source {
                    Source::Strip => of_strip(n, vertices),
                    _ => (0..vertices).map(|k| n * vertices + k).collect(),
                };
                if n < kept {
                    made.push(of.into_iter().map(|v| instance * count + v).collect());
                }
            }
        }
    }
    // As many whole primitives are written as every bound buffer has room for.
    let room = |b: usize| sizes[b].saturating_sub(filled[b]) / (STRIDES[b] * vertices);
    let bound = (0..4).filter(|&b| STRIDES[b] != 0);
    let written = bound
        .map(room)
        .min()
        .expect("a bound buffer")
        .min(made.len() as u32);
    let size = sizes.map(|bytes| bytes.div_ceil(4) as usize + 2);
    let mut want = size.map(untouched);
    for (n, records) in made.iter().take(written as usize).enumerate() {
        for (k, record) in records.iter().enumerate() {
            let vertex = n * vertices as usize + k;
            for e in ELEMENTS {
                let b = e.buffer as usize;
                let byte = filled[b] as usize + vertex * STRIDES[b] as usize + e.offset as usize;
                for c in 0..e.count {
                    let from = record * WORDS + 4 * e.slot + e.first + c;
                    want[b][byte / 4 + c as usize] = data[from as usize];
                }
            }
        }
    }
    let table = |n: usize| {
        // An element past those the draw has would be written over the others'.
        let past = parts(u, &[2 << 16, 0, 0, 0]);
        ELEMENTS.get(n).map_or(past, |e| {
            let packed = e.buffer | e.first << 8 | e.count << 16;
            parts(u, &[packed, e.offset, e.slot, 0])
        })
    };
    let mut members: Vec<Value> = [
        if source == Source::Listed { 77 } else { units },
        matches!(source, Source::Geometry | Source::GeometryLast).into(),
        vertices,
        (source == Source::Strip).into(),
        SLOTS,
        index_base,
        WORDS,
        ELEMENTS.len() as u32,
        primitives,
        count,
        (source == Source::Listed).into(),
        stream,
        (source == Source::ListedStrip).into(),
        (source == Source::GeometryLast).into(),
        0,
        0,
    ]
    .map(u)
    .to_vec();
    members.extend([parts(u, &STRIDES), parts(u, &sizes)]);
    members.push(Value::Parts((0..64).map(table).collect()));
    let mut counts = filled.to_vec();
    counts.extend(untouched(8));
    let mut given = alloc::vec![
        ("so", Value::Parts(members)),
        ("data", parts(u, &data)),
        ("filled", parts(u, &counts)),
        ("list", parts(u, &list)),
    ];
    let outs = ["out0", "out1", "out2", "out3"];
    for (name, size) in outs.into_iter().zip(size) {
        given.push((name, parts(u, &untouched(size))));
    }
    for b in 0..4 {
        counts[b] += written * vertices * STRIDES[b];
    }
    counts[4 + 2 * stream as usize] = written;
    counts[5 + 2 * stream as usize] = made.len() as u32;
    let kept = ["filled", "out0", "out1", "out2", "out3"];
    for backwards in [false, true] {
        let left = workgroup(&program, 256, backwards, &given, &kept);
        assert_eq!(left[0].words(), counts, "{what}");
        for (b, want) in want.iter().enumerate() {
            assert_eq!(&left[1 + b].words(), want, "buffer {b}: {what}");
        }
    }
}

const ROOMY: [u32; 4] = [120_000, 0, 120_000, 0];

/// Every primitive of a draw is written, in the draw's order, whatever makes them and however many there are: none,
/// fewer than the program's workgroup, as many, and several for each of its invocations.
#[test]
fn a_stream_holds_every_primitive_in_order() {
    let sources = [
        Source::Geometry,
        Source::GeometryLast,
        Source::List,
        Source::Strip,
        Source::Listed,
        Source::ListedStrip,
    ];
    for (at, source) in sources.into_iter().enumerate() {
        for (k, units) in [0, 1, 7, 256, 257, 600].into_iter().enumerate() {
            let vertices = 1 + ((at + k) % 3) as u32;
            check(
                source,
                units,
                vertices,
                ROOMY,
                [0, 0, 48, 0],
                (k % 4) as u32,
            );
        }
        check(source, 9, 3, ROOMY, [40, 0, 0, 0], 0);
        check(source, 9, 2, ROOMY, [0, 0, 0, 0], 1);
    }
}

/// Writing stops for every buffer at the first primitive one of them has no room for, which counts among those the
/// draw made; a buffer filled past its size takes none.
#[test]
fn a_stream_stops_at_the_first_primitive_past_a_buffer() {
    for (sizes, filled) in [
        // Room for five triangles and a part of a sixth, in either buffer; for one exactly; for none.
        ([20 * 3 * 5 + 59, 0, 120_000, 0], [0; 4]),
        ([120_000, 0, 48 + 24 * 3 * 5 + 71, 0], [0, 0, 48, 0]),
        ([60, 0, 72, 0], [0; 4]),
        ([59, 0, 72, 0], [0; 4]),
        ([100, 0, 120_000, 0], [160, 0, 0, 0]),
        ([100, 0, 120_000, 0], [100, 0, 0, 0]),
    ] {
        for source in [Source::Geometry, Source::List, Source::Listed] {
            check(source, 30, 3, sizes, filled, 2);
        }
    }
}

/// A stream none of whose buffers is bound writes nothing, and counts the primitives the draw made.
#[test]
fn a_stream_without_buffers_counts_its_primitives() {
    let program = stream_program().expect("the program").module;
    let mut members = [5u32, 0, 3, 0, 0, 0, WORDS, 0, 5, 15, 0, 1, 0, 0, 0, 0]
        .map(u)
        .to_vec();
    members.extend([parts(u, &[0; 4]), parts(u, &[64; 4])]);
    members.push(Value::Parts(alloc::vec![parts(u, &[0; 4]); 64]));
    let given = [
        ("so", Value::Parts(members)),
        ("data", parts(u, &[0; 200])),
        (
            "filled",
            parts(u, &[4, 8, 12, 16, 90, 91, 92, 93, 94, 95, 96, 97]),
        ),
        ("list", parts(u, &[0; 4])),
    ];
    let left = workgroup(&program, 256, false, &given, &["filled"]);
    assert_eq!(
        left[0].words(),
        [4, 8, 12, 16, 90, 91, 0, 5, 94, 95, 96, 97]
    );
}
