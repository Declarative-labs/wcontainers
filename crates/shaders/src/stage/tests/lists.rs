//! The programs that list a draw's primitives: a strip's (`strips.wgsl`), those cull distances keep (`cull.wgsl`,
//! `geometry_cull.wgsl`), and those copied with their numbers (`primitives.wgsl`, `primitive_replay.wgsl`).

use super::*;

/// The places of the primitives of `vertices` each that strips of places make, each ended by a restart: a triangle
/// strip's odd triangles have their last two exchanged; with adjacency a triangle starts at every other place, its
/// edges' adjacent vertices those Direct3D's documentation numbers.
fn stripped(count: u32, vertices: u32, restarts: impl Fn(u32) -> bool) -> Vec<u32> {
    let mut list = Vec::new();
    let mut start = 0;
    for end in 0..=count {
        if end < count && !restarts(end) {
            continue;
        }
        let places: Vec<u32> = (start..end).collect();
        start = end + 1;
        if vertices == 6 {
            list.extend(with_adjacency(&places));
            continue;
        }
        let whole = (places.len() + 1).saturating_sub(vertices as usize);
        for n in 0..whole as u32 {
            list.extend(
                of_strip(n, vertices)
                    .into_iter()
                    .map(|k| places[k as usize]),
            );
        }
    }
    list
}

/// The triangles of a strip with adjacency, whose vertices are its even places: triangle n has the strip's vertices
/// n, n + 1 and n + 2 (an odd one the last two exchanged), and beside each edge the vertex of the triangle across
/// it, or for an outer edge the odd place given for it. A vertex and the one after it are followed by the place
/// beside the strip's outer edge from the vertex to the second one after it.
fn with_adjacency(places: &[u32]) -> Vec<u32> {
    let triangles = (places.len() / 2).saturating_sub(2);
    let vertex = |n: usize| places[2 * n];
    let mut list = Vec::new();
    for n in 0..triangles {
        // Across the edge from vertex n to n + 1 is the triangle before, whose other vertex is n - 1; the first
        // triangle's is place 1.
        let before = if n == 0 { places[1] } else { vertex(n - 1) };
        // Across the edge from n + 1 to n + 2 is the triangle after, whose other vertex is n + 3; the last
        // triangle's is the place after its last vertex.
        let after = if n + 1 == triangles {
            places[2 * n + 5]
        } else {
            vertex(n + 3)
        };
        // The edge from n to n + 2 is the strip's outer one.
        let outer = places[2 * n + 3];
        list.extend(match n % 2 {
            0 => [
                vertex(n),
                before,
                vertex(n + 1),
                after,
                vertex(n + 2),
                outer,
            ],
            _ => [
                vertex(n),
                outer,
                vertex(n + 2),
                after,
                vertex(n + 1),
                before,
            ],
        });
    }
    list
}

/// Indices of `bytes` each from byte `offset` of `words`' start on, in the words the program reads.
fn packed(indices: &[u32], bytes: u32, offset: u32) -> Vec<u32> {
    let mut held = alloc::vec![0xa5u8; offset as usize];
    for index in indices {
        held.extend_from_slice(&index.to_le_bytes()[..bytes as usize]);
    }
    held.resize(held.len().next_multiple_of(4), 0x5a);
    held.as_chunks::<4>()
        .0
        .iter()
        .map(|w| u32::from_le_bytes(*w))
        .collect()
}

/// A strip of any length, longer than the program's workgroup among them, is listed whole and in order: with no
/// indices, of 16 or 32 bits from any place of the buffer, cut by restarts in every run of the workgroup, each
/// invocation running before or after the ones beside it.
#[test]
fn a_strip_is_listed_whole_whatever_its_length() {
    const RUNS: u32 = 256;
    let program = strip_program().expect("the program").module;
    let mut numbers = Numbers(3);
    for (at, count) in [
        0u32, 1, 6, 7, 60, 256, 257, 300, 600, 768, 300, 520, 768, 1300, 2000,
    ]
    .into_iter()
    .enumerate()
    {
        for vertices in [2, 3, 4, 6] {
            // The last ones are cut by restarts, some within a run and before places of it.
            let bytes = if at > 9 {
                4
            } else {
                [0, 2, 4][(at + vertices as usize) % 3]
            };
            // A draw without indices has no restart, whatever the value says.
            let restart = match bytes {
                0 => 9,
                2 => 0xffff,
                _ => u32::MAX,
            };
            let first = [0, 3, 6][at % 3];
            let offset = if bytes == 2 { 2 } else { 4 };
            // A restart about every `often` places: seldom, so that strips run over many of the workgroup's
            // runs, or often.
            let often = [1000, 9, 90, 9][(at + vertices as usize / 2) % 4];
            // The first two runs of the longest draw, of eight places each, have one restart each, at an even place of
            // its strip: whole primitives before it are listed by the invocation that finds it.
            let cut = |k: u32, seldom: bool| match k.checked_sub(first) {
                Some(place) if count == 2000 && place < 16 => [6, 13].contains(&place),
                _ => seldom,
            };
            let places: Vec<u32> = (0..first + count)
                .map(|k| match bytes != 0 && cut(k, numbers.below(often) == 0) {
                    true => restart,
                    false => 1000 + 3 * k,
                })
                .collect();
            let index = |place: u32| match bytes {
                0 => first + place,
                _ => places[(first + place) as usize],
            };
            let ends = |place: u32| bytes != 0 && index(place) == restart;
            let want: Vec<u32> = stripped(count, vertices, ends)
                .into_iter()
                .map(index)
                .collect();
            let header = 4;
            let list = untouched(header as usize + want.len() + 12);
            let values = constants(
                &[count, first, bytes, offset, vertices, restart, header, 0],
                &[],
            );
            let given = [
                ("values", values),
                ("indices", parts(u, &packed(&places, bytes, offset))),
                ("list", parts(u, &list)),
            ];
            // A strip no longer than the workgroup has a place an invocation.
            for backwards in [false, true].into_iter().take(1 + usize::from(count > 60)) {
                let left = workgroup(&program, RUNS, backwards, &given, &["list"]);
                let left = left[0].words();
                let what = format!("{count} places, {vertices} vertices, {bytes} bytes, {often}");
                assert_eq!(left[0], want.len() as u32, "{what}");
                assert_eq!(left[1..4], list[1..4], "{what}");
                assert_eq!(left[4..4 + want.len()], want, "{what}");
                assert_eq!(left[4 + want.len()..], list[4 + want.len()..], "{what}");
            }
        }
    }
}

/// The words of `count` vertex records of `words` each, whose words from `cull` on are its cull distances, below
/// zero, at zero and above it.
fn records(count: u32, words: u32, cull: u32) -> Vec<u32> {
    let mut numbers = Numbers(5);
    let mut held = Vec::new();
    for record in 0..count {
        for word in 0..words {
            held.push(match word < cull {
                true => 100 * record + word,
                false => [-1.0f32, -0.5, 0.0, 0.5][numbers.below(4) as usize].to_bits(),
            });
        }
    }
    held
}

/// Whether Direct3D drops a primitive of the vertex records `of`: every one of them is below zero on one of the
/// `count` cull distances from word `cull` of each.
fn culled(data: &[u32], words: u32, of: &[u32], cull: u32, count: u32) -> bool {
    (0..count).any(|d| {
        let distance = |record: &u32| f32::from_bits(data[(record * words + cull + d) as usize]);
        of.iter().all(|record| distance(record) < 0.0)
    })
}

/// The empty record: a position outside every clip volume, and zeros.
fn empty_record(words: u32) -> Vec<u32> {
    let mut record = alloc::vec![0; words as usize];
    record[3] = (-1.0f32).to_bits();
    record
}

/// Each primitive of a list or a strip, or of a list a stage before made, keeps its vertices where one is not below
/// zero on each cull distance, and is made of the empty record where all are on one; the empty record is written by
/// a dispatch of any size.
#[test]
fn a_primitive_wholly_past_a_cull_distance_is_dropped() {
    let program = cull_program().expect("the program").module;
    const WORDS: u32 = 8;
    const CULL: u32 = 5;
    let (count, instances) = (20, 2);
    for vertices in 1..=3 {
        for strip in [false, true] {
            for (listed, distances) in [(false, 0), (false, 1), (false, 3), (true, 2)] {
                let primitives = if strip {
                    count + 1 - vertices
                } else {
                    count / vertices
                };
                let units = primitives * instances;
                let empty = count * instances;
                let mut data = records(empty, WORDS, CULL);
                data.extend(untouched((WORDS + units * vertices + 2) as usize));
                let index_base = (empty + 1) * WORDS;
                // The list has room for two primitives more than it holds.
                let held = units - 2;
                let mut numbers = Numbers(6);
                let mut list = alloc::vec![held * vertices, 7, 7, 7];
                list.extend((0..units * vertices).map(|_| numbers.below(empty)));
                let values = constants(
                    &[
                        units,
                        primitives,
                        count,
                        vertices,
                        strip.into(),
                        WORDS,
                        CULL,
                        distances,
                        index_base,
                        empty,
                        listed.into(),
                        0,
                    ],
                    &[],
                );
                let given = [
                    ("values", values),
                    ("data", parts(u, &data)),
                    ("list", parts(u, &list)),
                ];
                let left = dispatched(&program, 0..units + 2, &given, "data");
                let mut want = data[..(empty * WORDS) as usize].to_vec();
                want.extend(empty_record(WORDS));
                for unit in 0..units {
                    let (instance, primitive) = (unit / primitives, unit % primitives);
                    let of: Vec<u32> = match (listed, strip) {
                        (true, _) => {
                            list[(4 + unit * vertices) as usize..][..vertices as usize].to_vec()
                        }
                        (false, true) => of_strip(primitive, vertices),
                        (false, false) => (0..vertices).map(|k| primitive * vertices + k).collect(),
                    };
                    let of: Vec<u32> = match listed {
                        true => of,
                        false => of.into_iter().map(|v| instance * count + v).collect(),
                    };
                    let dropped =
                        listed && unit >= held || culled(&data, WORDS, &of, CULL, distances);
                    want.extend(of.into_iter().map(|v| if dropped { empty } else { v }));
                }
                want.extend(&data[data.len() - 2..]);
                assert_eq!(
                    left, want,
                    "{vertices} vertices, strip {strip}, listed {listed}"
                );
            }
        }
    }
    // A dispatch of no units writes the empty record alone.
    let data = untouched(24);
    let values = constants(&[0, 1, 1, 1, 0, WORDS, CULL, 1, 16, 1, 0, 0], &[]);
    let given = [
        ("values", values),
        ("data", parts(u, &data)),
        ("list", parts(u, &[0])),
    ];
    let left = dispatched(&program, 0..1, &given, "data");
    let want = [&data[..8], &empty_record(WORDS), &data[16..]].concat();
    assert_eq!(left, want);
}

/// A geometry shader's strips are walked an invocation at a time: each primitive of each strip is listed, an odd
/// triangle's winding kept, its vertices turned so that the one flat values are taken from is where the draw takes
/// them, or the empty record's where cull distances drop it; an invocation's places past its primitives are empty.
#[test]
fn a_geometry_shaders_strips_are_listed_and_culled() {
    const NONE: u32 = u32::MAX;
    const WORDS: u32 = 6;
    const CULL: u32 = 4;
    let program = geometry_cull_program().expect("the program").module;
    let (invocations, index_slots, all) = (3u32, 9u32, 24u32);
    let strips = [
        [0, 1, 2, 3, 4, NONE, 5, 6, 7],
        [NONE, 8, 9, 10, NONE, 11, 12, NONE, NONE],
        [13, 14, 15, 16, 17, 18, 19, 20, 21],
    ];
    for vertices in 1..=3 {
        for primitives in [9, 4, 2] {
            for rotate in 0..=2 {
                for distances in [0, 2] {
                    let index_base = (all + 1) * WORDS;
                    let list_base = index_base + invocations * index_slots;
                    let mut data = records(all, WORDS, CULL);
                    data.extend(untouched(WORDS as usize));
                    data.extend(strips.iter().flatten());
                    data.extend(untouched(
                        (invocations * primitives * vertices + 2) as usize,
                    ));
                    let values = constants(
                        &[
                            invocations,
                            index_slots,
                            primitives,
                            vertices,
                            WORDS,
                            CULL,
                            distances,
                            index_base,
                            list_base,
                            all,
                            rotate,
                            0,
                        ],
                        &[],
                    );
                    let given = [("values", values), ("data", parts(u, &data))];
                    let left = dispatched(&program, 0..invocations + 2, &given, "data");
                    let mut want = data[..(all * WORDS) as usize].to_vec();
                    want.extend(empty_record(WORDS));
                    want.extend(strips.iter().flatten());
                    for strips in strips {
                        let mut listed = Vec::new();
                        for strip in strips.split(|&v| v == NONE) {
                            let whole = (strip.len() + 1).saturating_sub(vertices as usize);
                            for n in 0..whole as u32 {
                                let mut of: Vec<u32> = of_strip(n, vertices)
                                    .into_iter()
                                    .map(|k| strip[k as usize])
                                    .collect();
                                let flat = match rotate {
                                    // The strip's last vertex leads.
                                    1 => Some((strip[(n + vertices) as usize - 1], 0)),
                                    // Its first trails.
                                    2 => Some((strip[n as usize], vertices as usize - 1)),
                                    _ => None,
                                };
                                if let Some((vertex, place)) = flat {
                                    while of[place] != vertex {
                                        of.rotate_left(1);
                                    }
                                }
                                if culled(&data, WORDS, &of, CULL, distances) {
                                    of.fill(all);
                                }
                                listed.extend(of);
                            }
                        }
                        // As many as the list has room for.
                        listed.resize((primitives * vertices) as usize, all);
                        want.extend(listed);
                    }
                    want.extend(&data[data.len() - 2..]);
                    let what = format!("{vertices} vertices, {primitives} primitives, {rotate}");
                    assert_eq!(left, want, "{what}, {distances} distances");
                }
            }
        }
    }
    // A dispatch of no invocations writes the empty record alone.
    let data = untouched(20);
    let values = constants(&[0, 1, 1, 1, WORDS, CULL, 1, 12, 13, 1, 0, 0], &[]);
    let given = [("values", values), ("data", parts(u, &data))];
    let left = dispatched(&program, 0..1, &given, "data");
    let want = [&data[..6], &empty_record(WORDS), &data[12..]].concat();
    assert_eq!(left, want);
}

/// Each primitive's vertices are copied in the API's order, each record followed by a slot of the primitive's number
/// in its instance and zeros.
#[test]
fn a_primitives_vertices_are_copied_with_its_number() {
    let program = primitive_program().expect("the program").module;
    const WORDS: u32 = 8;
    let (count, instances) = (11, 3);
    for vertices in 1..=3 {
        for strip in [false, true] {
            let primitives = if strip {
                count + 1 - vertices
            } else {
                count / vertices
            };
            let units = primitives * instances;
            let held = records(count * instances, WORDS, WORDS);
            let copies = untouched((units * vertices * (WORDS + 4) + 3) as usize);
            let values = constants(
                &[
                    units,
                    primitives,
                    count,
                    vertices,
                    strip.into(),
                    WORDS,
                    WORDS + 4,
                    0,
                ],
                &[],
            );
            let given = [
                ("values", values),
                ("records", parts(u, &held)),
                ("copies", parts(u, &copies)),
            ];
            let left = dispatched(&program, 0..units + 2, &given, "copies");
            let mut want = Vec::new();
            for unit in 0..units {
                let (instance, primitive) = (unit / primitives, unit % primitives);
                let of: Vec<u32> = match strip {
                    true => of_strip(primitive, vertices),
                    false => (0..vertices).map(|k| primitive * vertices + k).collect(),
                };
                for v in of {
                    let record = instance * count + v;
                    want.extend(&held[(record * WORDS) as usize..][..WORDS as usize]);
                    want.extend([primitive, 0, 0, 0]);
                }
            }
            want.extend(&copies[copies.len() - 3..]);
            assert_eq!(left, want, "{vertices} vertices, strip {strip}");
        }
    }
}

/// Without compute, each vertex of a list is replayed as its record, with its primitive's number in its instance
/// where asked, or as the empty record where its primitive is past a cull distance, of up to eight.
#[test]
fn a_replayed_vertex_is_its_record_or_empty() {
    // The position and two locations, then two slots of cull distances.
    const KEPT: u32 = 3;
    const RECORD: u32 = KEPT + 2;
    let mut fell = [0; 2];
    for vertices in 1..=3u32 {
        for numbered in [false, true] {
            for distances in [0u32, 1, 4, 6, 8] {
                let slots = KEPT + u32::from(numbered);
                let program = primitive_replay_program(slots, RECORD)
                    .expect("the program")
                    .module;
                let count = vertices * 12;
                let mut held = records(count, 4 * RECORD, 4 * KEPT);
                // Most distances of most vertices are not below zero, so that some primitives stay.
                let mut numbers = Numbers(9);
                for (word, held) in held.iter_mut().enumerate() {
                    if word as u32 % (4 * RECORD) >= 4 * KEPT && numbers.below(3) != 0 {
                        *held = 0;
                    }
                }
                let texels: Vec<[u32; 4]> = held.as_chunks::<4>().0.to_vec();
                let values = constants(&[vertices, distances, 5, numbered.into()], &[]);
                for vertex in 0..count {
                    let mut machine = Machine::new(&program).textured(|t| texel(t, 7, &texels));
                    machine.set("values", values.clone());
                    let got = machine.run(PRIMITIVE_REPLAY_FUNCTION, alloc::vec![u(vertex)]);
                    let primitive = vertex / vertices;
                    let of: Vec<u32> = (0..vertices).map(|k| primitive * vertices + k).collect();
                    let dropped = culled(&held, 4 * RECORD, &of, 4 * KEPT, distances);
                    fell[usize::from(dropped)] += 1;
                    let want = match dropped {
                        true => empty_record(4 * slots),
                        false => {
                            let from = (vertex * 4 * RECORD) as usize;
                            let mut want = held[from..][..4 * KEPT as usize].to_vec();
                            if numbered {
                                want.extend([primitive % 5, 0, 0, 0]);
                            }
                            want
                        }
                    };
                    let got = got.expect("a record").words();
                    assert_eq!(
                        got, want,
                        "vertex {vertex} of {vertices}, {distances} distances"
                    );
                }
            }
        }
    }
    assert!(
        fell.iter().all(|&n| n > 50),
        "{fell:?} vertices kept and dropped"
    );
}
