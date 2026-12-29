//! A draw's indices rewritten on the host where the host draws its primitives otherwise than
//! OpenGL: flat values from the other provoking vertex (`ProvokingRewrite`), restart in lists and
//! in strips drawn without it (`RestartRewrite`), fans, loops and primitives with adjacency, and
//! 8-bit indices a back end lacks. Each primitive is taken in the order of OpenGL 4.6's section 10.1,
//! its provoking vertex as its table 13.2 names it.

use wcontainers_gpu::{
    state::INDEX_FORMATS, state::IndexFormat, state::ProvokingVertex, state::Topology,
};

use crate::guest::refused;
use crate::pipe::*;

/// A draw's indices as the host draws them.
#[derive(Debug, PartialEq, Eq)]
pub struct Rewritten {
    /// Mesa's primitive of the indices: a list or strip, or a list with adjacency.
    pub primitive: mesa_prim,
    pub format: IndexFormat,
    /// The indices, little-endian.
    bytes: Vec<u8>,
}

impl Rewritten {
    /// `indices` in `format`, each of which fits it.
    fn new(primitive: mesa_prim, format: IndexFormat, indices: impl Iterator<Item = u32>) -> Self {
        let size = INDEX_FORMATS[format as usize].size as usize;
        Rewritten {
            primitive,
            format,
            bytes: indices
                .flat_map(|i| i.to_le_bytes().into_iter().take(size))
                .collect(),
        }
    }

    pub fn indices(&self) -> &[u8] {
        &self.bytes
    }

    pub fn count(&self) -> u32 {
        (self.bytes.len() / INDEX_FORMATS[self.format as usize].size as usize) as u32
    }

    /// The host's topology of the indices, which have no adjacency.
    pub fn topology(&self) -> Result<Topology, String> {
        Ok(match self.primitive {
            MESA_PRIM_POINTS => Topology::PointList,
            MESA_PRIM_LINES => Topology::LineList,
            MESA_PRIM_LINE_STRIP => Topology::LineStrip,
            MESA_PRIM_TRIANGLES => Topology::TriangleList,
            MESA_PRIM_TRIANGLE_STRIP => Topology::TriangleStrip,
            other => return Err(format!("indices rewritten as primitive {other}")),
        })
    }
}

/// Lists, which never restart on the host.
const LISTS: &[mesa_prim] = &[
    MESA_PRIM_POINTS,
    MESA_PRIM_LINES,
    MESA_PRIM_TRIANGLES,
    MESA_PRIM_LINES_ADJACENCY,
    MESA_PRIM_TRIANGLES_ADJACENCY,
];
/// The strips the host draws as they come.
const STRIPS: &[mesa_prim] = &[MESA_PRIM_LINE_STRIP, MESA_PRIM_TRIANGLE_STRIP];

/// Whether the host's lists and strips would draw `mode` otherwise than OpenGL with restart as
/// given: lists never restart there.
pub fn restarts_otherwise(mode: mesa_prim, restart: bool) -> bool {
    restart && LISTS.contains(&mode)
}

/// The vertices of a list's primitive of each kind.
const LINE: u32 = 2;
const TRIANGLE: u32 = 3;
const LINE_ADJACENCY: u32 = 4;
const TRIANGLE_ADJACENCY: u32 = 6;

/// The whole primitives `count` vertices of `mode` make, ignoring restart.
pub fn primitives(mode: mesa_prim, count: u32) -> u32 {
    let past = |first: u32| count.saturating_sub(first - 1);
    match mode {
        MESA_PRIM_POINTS => count,
        MESA_PRIM_LINES => count / LINE,
        MESA_PRIM_LINE_LOOP if count >= LINE => count,
        MESA_PRIM_LINE_STRIP => past(LINE),
        MESA_PRIM_TRIANGLES => count / TRIANGLE,
        MESA_PRIM_TRIANGLE_STRIP | MESA_PRIM_TRIANGLE_FAN => past(TRIANGLE),
        MESA_PRIM_LINES_ADJACENCY => count / LINE_ADJACENCY,
        MESA_PRIM_LINE_STRIP_ADJACENCY => past(LINE_ADJACENCY),
        MESA_PRIM_TRIANGLES_ADJACENCY => count / TRIANGLE_ADJACENCY,
        MESA_PRIM_TRIANGLE_STRIP_ADJACENCY => past(TRIANGLE_ADJACENCY - 1) / LINE,
        _ => 0,
    }
}

/// Refuses `count` vertices of `mode` whose list of indices could be longer than `largest` bytes,
/// before it is made: a guest names any count.
fn listable(mode: mesa_prim, count: u32, largest: u64) -> Result<(), String> {
    let indices = u64::from(primitives(mode, count)) * u64::from(TRIANGLE_ADJACENCY);
    if indices * size_of::<u32>() as u64 > largest {
        return refused(format_args!(
            "a draw of {count} vertices whose list of indices no buffer holds"
        ));
    }
    Ok(())
}

/// One primitive: the places of its own vertices among the draw's, in the order that gives its
/// facing, and of the vertex beside each edge (a line's: before its first and after its second).
struct Primitive {
    own: [u32; 3],
    beside: [u32; 3],
    /// Which of its own vertices provokes under the first and under the last vertex convention.
    provoking: [usize; 2],
}

/// Primitive `i` of the `n` that a draw's vertices make as `mode`.
fn primitive(mode: mesa_prim, i: u32, n: u32) -> Primitive {
    let line = |own: [u32; 2], beside: [u32; 2]| Primitive {
        own: [own[0], own[1], 0],
        beside: [beside[0], beside[1], 0],
        provoking: [0, 1],
    };
    let triangle = |own, beside, provoking| Primitive {
        own,
        beside,
        provoking,
    };
    let odd = !i.is_multiple_of(2);
    match mode {
        MESA_PRIM_LINES => line([LINE * i, LINE * i + 1], [0; 2]),
        MESA_PRIM_LINE_STRIP => line([i, i + 1], [0; 2]),
        // The last line of a loop ends at its first vertex.
        MESA_PRIM_LINE_LOOP => line([i, (i + 1) % n], [0; 2]),
        MESA_PRIM_LINES_ADJACENCY | MESA_PRIM_LINE_STRIP_ADJACENCY => {
            let first = match mode {
                MESA_PRIM_LINES_ADJACENCY => LINE_ADJACENCY * i,
                _ => i,
            };
            line([first + 1, first + 2], [first, first + 3])
        }
        MESA_PRIM_TRIANGLES => {
            let first = TRIANGLE * i;
            triangle([first, first + 1, first + 2], [0; 3], [0, 2])
        }
        // An odd triangle of a strip is turned; its first vertex in the strip provokes first.
        MESA_PRIM_TRIANGLE_STRIP if odd => triangle([i + 1, i, i + 2], [0; 3], [1, 2]),
        MESA_PRIM_TRIANGLE_STRIP => triangle([i, i + 1, i + 2], [0; 3], [0, 2]),
        MESA_PRIM_TRIANGLE_FAN => triangle([0, i + 1, i + 2], [0; 3], [1, 2]),
        MESA_PRIM_TRIANGLES_ADJACENCY => {
            let v = |k| TRIANGLE_ADJACENCY * i + k;
            triangle([v(0), v(2), v(4)], [v(1), v(3), v(5)], [0, 2])
        }
        MESA_PRIM_TRIANGLE_STRIP_ADJACENCY => {
            // Vertices 2i, 2i + 2 and 2i + 4 are its own. Beside the edge to the triangle before
            // is that one's first vertex, or the strip's second for the first triangle; beside
            // the edge to the next, that one's last, or the strip's last for the last triangle.
            let first = LINE * i;
            let before = if i == 0 { 1 } else { first - 2 };
            let after = if i + 1 == n { first + 5 } else { first + 6 };
            let outer = first + 3;
            match odd {
                false => triangle(
                    [first, first + 2, first + 4],
                    [before, after, outer],
                    [0, 2],
                ),
                true => triangle(
                    [first + 2, first, first + 4],
                    [before, outer, after],
                    [1, 2],
                ),
            }
        }
        _ => line([i, i], [0; 2]),
    }
}

/// The list `mode`'s primitives make, and the vertices of one.
fn list_of(mode: mesa_prim) -> (mesa_prim, u32) {
    match mode {
        MESA_PRIM_LINES | MESA_PRIM_LINE_STRIP | MESA_PRIM_LINE_LOOP => (MESA_PRIM_LINES, LINE),
        MESA_PRIM_TRIANGLES | MESA_PRIM_TRIANGLE_STRIP | MESA_PRIM_TRIANGLE_FAN => {
            (MESA_PRIM_TRIANGLES, TRIANGLE)
        }
        MESA_PRIM_LINES_ADJACENCY | MESA_PRIM_LINE_STRIP_ADJACENCY => {
            (MESA_PRIM_LINES_ADJACENCY, LINE_ADJACENCY)
        }
        MESA_PRIM_TRIANGLES_ADJACENCY | MESA_PRIM_TRIANGLE_STRIP_ADJACENCY => {
            (MESA_PRIM_TRIANGLES_ADJACENCY, TRIANGLE_ADJACENCY)
        }
        _ => (MESA_PRIM_POINTS, 1),
    }
}

/// The places of the vertices `count` of `mode` as a list's, each primitive turned, its facing kept, so that
/// the vertex that provokes under `api` stands where `host` takes it from.
fn listed(
    mode: mesa_prim,
    count: u32,
    api: ProvokingVertex,
    host: ProvokingVertex,
) -> impl Iterator<Item = u32> {
    let n = primitives(mode, count);
    let (_, vertices) = list_of(mode);
    (0..n).flat_map(move |i| {
        let p = primitive(mode, i, n);
        let provoking = p.provoking[usize::from(api == ProvokingVertex::Last)];
        let last = host == ProvokingVertex::Last;
        let places: [u32; 6] = match vertices {
            LINE | LINE_ADJACENCY => {
                let turned = (provoking == 1) != last;
                let [a, b] = if turned { [1, 0] } else { [0, 1] };
                match vertices {
                    LINE => [p.own[a], p.own[b], 0, 0, 0, 0],
                    _ => [p.beside[a], p.own[a], p.own[b], p.beside[b], 0, 0],
                }
            }
            _ => {
                let first = if last { provoking + 1 } else { provoking };
                let at = |k: usize| (first + k) % TRIANGLE as usize;
                let own = [0, 1, 2].map(|k| p.own[at(k)]);
                let beside = [0, 1, 2].map(|k| p.beside[at(k)]);
                match vertices {
                    TRIANGLE_ADJACENCY => [own[0], beside[0], own[1], beside[1], own[2], beside[2]],
                    TRIANGLE => [own[0], own[1], own[2], 0, 0, 0],
                    _ => [i, 0, 0, 0, 0, 0],
                }
            }
        };
        places.into_iter().take(vertices as usize)
    })
}

/// A list with adjacency as the list of its primitives without their adjacent vertices
/// (`AdjacencyDropped`), as OpenGL draws it where no geometry program runs; any other as it is.
pub fn without_adjacency(rewritten: Rewritten) -> Rewritten {
    let (primitive, each, own): (mesa_prim, u32, &[usize]) = match rewritten.primitive {
        MESA_PRIM_LINES_ADJACENCY => (MESA_PRIM_LINES, LINE_ADJACENCY, &[1, 2]),
        MESA_PRIM_TRIANGLES_ADJACENCY => (MESA_PRIM_TRIANGLES, TRIANGLE_ADJACENCY, &[0, 2, 4]),
        _ => return rewritten,
    };
    let size = INDEX_FORMATS[rewritten.format as usize].size as usize;
    let bytes = rewritten
        .bytes
        .chunks_exact(each as usize * size)
        .flat_map(|vertices| own.iter().map(move |at| &vertices[at * size..][..size]))
        .flatten()
        .copied()
        .collect();
    Rewritten {
        primitive,
        format: rewritten.format,
        bytes,
    }
}

/// Whether `mode` stays the strip it is, drawn by the host as it comes with OpenGL's provoking vertex.
fn as_it_comes(
    mode: mesa_prim,
    lists_only: bool,
    api: ProvokingVertex,
    host: ProvokingVertex,
) -> bool {
    api == host && STRIPS.contains(&mode) && !lists_only
}

/// The vertices `first..first + count` drawn as `mode` without indices, as indices that draw them
/// (as lists only where `lists_only`) with the host's provoking vertex `host` where OpenGL's is
/// `api`; none where they make no whole primitive. Refused where no buffer of `largest` bytes might
/// hold them.
pub fn generated(
    mode: mesa_prim,
    first: u32,
    count: u32,
    lists_only: bool,
    (api, host): (ProvokingVertex, ProvokingVertex),
    largest: u64,
) -> Result<Option<Rewritten>, String> {
    if primitives(mode, count) == 0 {
        return Ok(None);
    }
    listable(mode, count, largest)?;
    // Below the largest index of 16 bits, at which the host's strips restart.
    let format = match u64::from(first) + u64::from(count) <= u64::from(u16::MAX) {
        true => IndexFormat::U16,
        false => IndexFormat::U32,
    };
    let vertex = |place: u32| first.wrapping_add(place);
    Ok(Some(if as_it_comes(mode, lists_only, api, host) {
        Rewritten::new(mode, format, (0..count).map(vertex))
    } else {
        let places = listed(mode, count, api, host);
        Rewritten::new(list_of(mode).0, format, places.map(vertex))
    }))
}

/// The indices `bytes` of `format`, each as a number.
pub fn numbers(bytes: &[u8], format: IndexFormat) -> Vec<u32> {
    match format {
        IndexFormat::U8 => bytes.iter().map(|&i| u32::from(i)).collect(),
        IndexFormat::U16 => {
            let (indices, _) = bytes.as_chunks::<{ size_of::<u16>() }>();
            indices
                .iter()
                .map(|i| u32::from(u16::from_le_bytes(*i)))
                .collect()
        }
        IndexFormat::U32 => {
            let (indices, _) = bytes.as_chunks::<{ size_of::<u32>() }>();
            indices.iter().map(|i| u32::from_le_bytes(*i)).collect()
        }
    }
}

/// A draw's indices `bytes` of `format`, drawn as `mode`, as indices that draw them as OpenGL does on
/// the host: cut at each index equal to `restart` where one is given, as lists only where `lists_only`
/// (the host's strips restart at the largest value) or where they are cut, and with the host's
/// provoking vertex `host` where OpenGL's is `api`; none where they make no whole primitive. Refused
/// where no buffer of `largest` bytes might hold them.
pub fn translated(
    mode: mesa_prim,
    bytes: &[u8],
    format: IndexFormat,
    restart: Option<u32>,
    lists_only: bool,
    (api, host): (ProvokingVertex, ProvokingVertex),
    largest: u64,
) -> Result<Option<Rewritten>, String> {
    let indices = numbers(bytes, format);
    listable(mode, indices.len() as u32, largest)?;
    let format = match format {
        IndexFormat::U8 => IndexFormat::U16,
        wider => wider,
    };
    let pieces: Vec<&[u32]> = indices
        .split(|i| restart == Some(*i))
        .filter(|piece| primitives(mode, piece.len() as u32) > 0)
        .collect();
    if pieces.is_empty() {
        return Ok(None);
    }
    // Strips cut apart are one strip no more.
    if as_it_comes(mode, lists_only || pieces.len() > 1, api, host) {
        let indices = pieces.iter().copied().flatten();
        return Ok(Some(Rewritten::new(mode, format, indices.copied())));
    }
    let indices = pieces.iter().flat_map(|piece| {
        listed(mode, piece.len() as u32, api, host).map(|place| piece[place as usize])
    });
    let made = Rewritten::new(list_of(mode).0, format, indices);
    Ok(Some(made))
}

#[cfg(test)]
mod tests {
    use super::*;
    use ProvokingVertex::{First, Last};

    /// The bytes of a buffer that holds every list made here.
    const MANY: u64 = 1 << 20;

    /// The vertices of each primitive of `n` vertices drawn as `mode`, for each pair of conventions.
    fn lists(
        mode: mesa_prim,
        n: u32,
        api: ProvokingVertex,
        host: ProvokingVertex,
    ) -> Vec<Vec<u32>> {
        let made = generated(mode, 10, n, true, (api, host), MANY)
            .expect("a list")
            .expect("a whole primitive");
        let (list, each) = list_of(mode);
        assert_eq!(made.primitive, list);
        let indices = numbers(made.indices(), made.format);
        assert_eq!(indices.len() as u32, made.count());
        let one = |p: &[u32]| p.iter().map(|i| i - 10).collect();
        indices.chunks(each as usize).map(one).collect()
    }

    /// OpenGL 4.6's section 10.1 orders each primitive's vertices, and table 13.2 names the vertex that provokes: under the
    /// first convention and under the last, taken by a host of either.
    #[test]
    fn each_primitive_keeps_its_facing_and_its_provoking_vertex() {
        // (mode, vertices, each primitive as a host of the first convention draws OpenGL's first, and one of the last its last).
        let cases: [(mesa_prim, u32, &[&[u32]], &[&[u32]]); 10] = [
            (MESA_PRIM_LINES, 5, &[&[0, 1], &[2, 3]], &[&[0, 1], &[2, 3]]),
            (
                MESA_PRIM_LINE_STRIP,
                3,
                &[&[0, 1], &[1, 2]],
                &[&[0, 1], &[1, 2]],
            ),
            (
                MESA_PRIM_LINE_LOOP,
                3,
                &[&[0, 1], &[1, 2], &[2, 0]],
                &[&[0, 1], &[1, 2], &[2, 0]],
            ),
            (
                MESA_PRIM_TRIANGLES,
                7,
                &[&[0, 1, 2], &[3, 4, 5]],
                &[&[0, 1, 2], &[3, 4, 5]],
            ),
            (
                MESA_PRIM_TRIANGLE_STRIP,
                5,
                &[&[0, 1, 2], &[1, 3, 2], &[2, 3, 4]],
                &[&[0, 1, 2], &[2, 1, 3], &[2, 3, 4]],
            ),
            (
                MESA_PRIM_TRIANGLE_FAN,
                4,
                &[&[1, 2, 0], &[2, 3, 0]],
                &[&[0, 1, 2], &[0, 2, 3]],
            ),
            (
                MESA_PRIM_LINES_ADJACENCY,
                8,
                &[&[0, 1, 2, 3], &[4, 5, 6, 7]],
                &[&[0, 1, 2, 3], &[4, 5, 6, 7]],
            ),
            (
                MESA_PRIM_LINE_STRIP_ADJACENCY,
                5,
                &[&[0, 1, 2, 3], &[1, 2, 3, 4]],
                &[&[0, 1, 2, 3], &[1, 2, 3, 4]],
            ),
            (
                MESA_PRIM_TRIANGLES_ADJACENCY,
                12,
                &[&[0, 1, 2, 3, 4, 5], &[6, 7, 8, 9, 10, 11]],
                &[&[0, 1, 2, 3, 4, 5], &[6, 7, 8, 9, 10, 11]],
            ),
            // The first, a middle one of either turn and the last of a strip of four.
            (
                MESA_PRIM_TRIANGLE_STRIP_ADJACENCY,
                12,
                &[
                    &[0, 1, 2, 6, 4, 3],
                    &[2, 5, 6, 8, 4, 0],
                    &[4, 2, 6, 10, 8, 7],
                    &[6, 9, 10, 11, 8, 4],
                ],
                &[
                    &[0, 1, 2, 6, 4, 3],
                    &[4, 0, 2, 5, 6, 8],
                    &[4, 2, 6, 10, 8, 7],
                    &[8, 4, 6, 9, 10, 11],
                ],
            ),
        ];
        for (mode, n, first, last) in cases {
            assert_eq!(lists(mode, n, First, First), first, "{mode}, first");
            assert_eq!(lists(mode, n, Last, Last), last, "{mode}, last");
            // A host of the other convention draws the same primitives, the provoking vertex at its own end.
            for (api, host, own) in [(First, Last, first), (Last, First, last)] {
                for (made, own) in lists(mode, n, api, host).iter().zip(own) {
                    let adjacent = own.len() > 3;
                    let mut want = own.to_vec();
                    match (own.len(), host) {
                        (2 | 4, _) => want.reverse(),
                        (_, Last) => want.rotate_left(if adjacent { 2 } else { 1 }),
                        (_, First) => want.rotate_right(if adjacent { 2 } else { 1 }),
                    }
                    assert_eq!(made, &want, "{mode}, {api:?} on a host of {host:?}");
                }
            }
        }
        // Points are themselves, and the fourth and fifth of a list lie as the first.
        for (mode, each) in [
            (MESA_PRIM_POINTS, 1),
            (MESA_PRIM_LINES, 2),
            (MESA_PRIM_TRIANGLES, 3),
            (MESA_PRIM_LINES_ADJACENCY, 4),
            (MESA_PRIM_TRIANGLES_ADJACENCY, 6),
        ] {
            let own: Vec<u32> = (0..5 * each).collect();
            let own: Vec<_> = own.chunks(each as usize).map(<[u32]>::to_vec).collect();
            assert_eq!(lists(mode, 5 * each, First, First), own, "five of {mode}");
        }
        let strip = lists(MESA_PRIM_TRIANGLE_STRIP_ADJACENCY, 6, First, First);
        assert_eq!(strip, [[0, 1, 2, 5, 4, 3]], "a strip of one");
    }

    /// Too few vertices for a primitive draw nothing, and one more than enough for some the same.
    #[test]
    fn unfinished_primitives_are_none() {
        for (mode, least) in [
            (MESA_PRIM_POINTS, 1),
            (MESA_PRIM_LINES, 2),
            (MESA_PRIM_LINE_STRIP, 2),
            (MESA_PRIM_LINE_LOOP, 2),
            (MESA_PRIM_TRIANGLES, 3),
            (MESA_PRIM_TRIANGLE_STRIP, 3),
            (MESA_PRIM_TRIANGLE_FAN, 3),
            (MESA_PRIM_LINES_ADJACENCY, 4),
            (MESA_PRIM_LINE_STRIP_ADJACENCY, 4),
            (MESA_PRIM_TRIANGLES_ADJACENCY, 6),
            (MESA_PRIM_TRIANGLE_STRIP_ADJACENCY, 6),
        ] {
            assert_eq!(
                generated(mode, 0, least - 1, false, (Last, Last), MANY),
                Ok(None)
            );
            assert_eq!(primitives(mode, least - 1), 0, "{mode}");
            // A loop of two vertices goes there and back.
            let one = if mode == MESA_PRIM_LINE_LOOP { 2 } else { 1 };
            assert_eq!(primitives(mode, least), one, "{mode}");
            assert!(
                generated(mode, 0, least, false, (Last, Last), MANY)
                    .is_ok_and(|made| made.is_some())
            );
        }
        let after = primitives(MESA_PRIM_TRIANGLE_STRIP_ADJACENCY, 7);
        assert_eq!(after, 1, "one vertex of the next of a strip with adjacency");
    }

    /// Indices are cut at the restart value into primitives of their own; a strip not cut stays one where strips may be drawn,
    /// and a list's unfinished primitives go. Bytes widen to 16 bits.
    #[test]
    fn indices_are_cut_at_the_restart_value() {
        let made = |mode, bytes: &[u8], restart, lists_only| {
            translated(
                mode,
                bytes,
                IndexFormat::U8,
                restart,
                lists_only,
                (Last, Last),
                MANY,
            )
            .expect("a list")
            .map(|r| {
                assert_eq!(r.format, IndexFormat::U16);
                (r.primitive, numbers(r.indices(), r.format))
            })
        };
        let strip = MESA_PRIM_TRIANGLE_STRIP;
        let whole = [5, 6, 7, 8];
        let kept = Some((strip, vec![5, 6, 7, 8]));
        assert_eq!(made(strip, &whole, None, false), kept);
        assert_eq!(made(strip, &whole, Some(9), false), kept);
        let listed = Some((MESA_PRIM_TRIANGLES, vec![5, 6, 7, 7, 6, 8]));
        assert_eq!(made(strip, &whole, None, true), listed);
        let cut = [1, 2, 3, 9, 4, 5, 9, 9, 6, 7, 8, 5];
        let pieces = Some((MESA_PRIM_TRIANGLES, vec![1, 2, 3, 6, 7, 8, 8, 7, 5]));
        assert_eq!(made(strip, &cut, Some(9), false), pieces);
        let twice = [1, 2, 3, 9, 4, 5, 6, 9, 6, 7, 8];
        let three = Some((MESA_PRIM_TRIANGLES, vec![1, 2, 3, 4, 5, 6, 6, 7, 8]));
        assert_eq!(made(strip, &twice, Some(9), false), three);
        let list = [1, 2, 3, 4, 9, 5, 6, 9, 6, 7, 8, 5];
        let lists = Some((MESA_PRIM_TRIANGLES, vec![1, 2, 3, 6, 7, 8]));
        assert_eq!(made(MESA_PRIM_TRIANGLES, &list, Some(9), false), lists);
        assert_eq!(made(strip, &[1, 2, 9, 3, 4], Some(9), false), None);
        let words = [0x1_0000u32, 7, u32::MAX, 9].map(u32::to_le_bytes).concat();
        let lines = translated(
            MESA_PRIM_LINES,
            &words,
            IndexFormat::U32,
            None,
            false,
            (Last, First),
            MANY,
        )
        .expect("a list")
        .expect("two lines");
        // Six bytes of four are too few for the longest list of a triangle.
        let short = translated(strip, &whole, IndexFormat::U8, None, true, (Last, Last), 47);
        assert!(short.is_err());
        assert_eq!(
            lines.indices(),
            [7, 0x1_0000, 9, u32::MAX].map(u32::to_le_bytes).concat()
        );
    }

    /// Lists with adjacency lose the vertices beside, others nothing; and indices take 16 bits up to the largest below 2^16 - 1.
    #[test]
    fn adjacent_vertices_are_dropped() {
        let own = |mode, n| {
            let made = generated(mode, 0, n, true, (Last, Last), MANY)
                .expect("a list")
                .expect("whole primitives");
            let made = without_adjacency(made);
            (made.primitive, numbers(made.indices(), made.format))
        };
        let lines = (MESA_PRIM_LINES, vec![1, 2, 5, 6]);
        assert_eq!(own(MESA_PRIM_LINES_ADJACENCY, 8), lines);
        let triangles = (MESA_PRIM_TRIANGLES, vec![0, 2, 4, 6, 8, 10]);
        assert_eq!(own(MESA_PRIM_TRIANGLES_ADJACENCY, 12), triangles);
        assert_eq!(own(MESA_PRIM_LINES, 4), (MESA_PRIM_LINES, vec![0, 1, 2, 3]));
        for (first, format) in [(0xfffc, IndexFormat::U16), (0xfffd, IndexFormat::U32)] {
            let made = generated(MESA_PRIM_TRIANGLES, first, 3, false, (Last, Last), MANY)
                .expect("a list");
            let made = made.expect("a triangle");
            assert_eq!(made.format, format, "from {first}");
            assert_eq!(
                numbers(made.indices(), format),
                [first, first + 1, first + 2]
            );
        }
    }

    /// A strip or a list that needs no other order and no restart stays what it is, its last unfinished primitive left out of a
    /// list; one that does not is a list of its primitives.
    #[test]
    fn a_draw_is_made_over_only_where_it_must() {
        let made = |mode, lists, api, host| {
            let r = generated(mode, 4, 8, lists, (api, host), MANY)
                .expect("a list")
                .expect("primitives");
            (r.primitive, r.count())
        };
        for (mode, kept, listed) in [
            (
                MESA_PRIM_TRIANGLES,
                (MESA_PRIM_TRIANGLES, 6),
                (MESA_PRIM_TRIANGLES, 6),
            ),
            (MESA_PRIM_LINES, (MESA_PRIM_LINES, 8), (MESA_PRIM_LINES, 8)),
            (
                MESA_PRIM_TRIANGLE_STRIP,
                (MESA_PRIM_TRIANGLE_STRIP, 8),
                (MESA_PRIM_TRIANGLES, 18),
            ),
            (
                MESA_PRIM_LINE_STRIP,
                (MESA_PRIM_LINE_STRIP, 8),
                (MESA_PRIM_LINES, 14),
            ),
        ] {
            assert_eq!(made(mode, false, Last, Last), kept, "{mode:?}");
            assert_eq!(made(mode, true, First, First), listed, "{mode:?} as a list");
            assert_eq!(made(mode, false, Last, First), listed, "{mode:?} turned");
        }
        assert_eq!(
            made(MESA_PRIM_TRIANGLE_FAN, false, First, First),
            (MESA_PRIM_TRIANGLES, 18)
        );
    }

    /// A list is made only where a buffer holds the longest its primitives may need, of six vertices each.
    #[test]
    fn a_list_no_buffer_holds_is_refused() {
        for (mode, count, primitives) in [
            (MESA_PRIM_TRIANGLE_FAN, 12, 10u64),
            (MESA_PRIM_LINE_LOOP, 12, 12),
            (MESA_PRIM_TRIANGLES, 12, 4),
        ] {
            let bytes = primitives * 6 * 4;
            assert!(listable(mode, count, bytes).is_ok(), "{mode:?}");
            assert!(listable(mode, count, bytes - 1).is_err(), "{mode:?}");
        }
        assert!(listable(MESA_PRIM_TRIANGLE_FAN, u32::MAX, u32::MAX.into()).is_err());
        // By vertices and by indices alike, and of no whole primitive none is needed.
        for (count, primitives) in [(12u32, 4u64), (2, 0)] {
            let bytes = primitives * 6 * 4;
            let indices = vec![0; 2 * count as usize];
            let made = |largest| {
                let mode = MESA_PRIM_TRIANGLES;
                let of = (Last, Last);
                let short = IndexFormat::U16;
                [
                    generated(mode, 0, count, false, of, largest),
                    translated(mode, &indices, short, None, false, of, largest),
                ]
            };
            for made in made(bytes) {
                assert_eq!(made.map(|made| made.is_some()), Ok(primitives != 0));
            }
            if primitives != 0 {
                assert!(made(bytes - 1).iter().all(Result::is_err));
            }
        }
    }
}
