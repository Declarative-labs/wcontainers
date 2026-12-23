// Cull distances (Direct3D drops a primitive when all its vertices are below zero on one of them): one
// invocation per API primitive writes its vertices' record numbers into the index list, in the API's
// order, or the empty record's number for each when the primitive is dropped. Triangles of a strip
// are listed with their first vertex leading and their winding kept. After a tessellation stage the
// primitives are those `list` lists (the tessellator's: its index total, then from word LIST_HEADER
// record numbers), and the places past them hold the empty record. Invocation 0 also writes the empty
// record: a position outside every clip volume and zeros.

struct Values {
    // API primitives times API instances.
    units: u32,
    // API primitives per instance.
    primitives: u32,
    // API vertices per instance: records per instance.
    count: u32,
    // Vertices per primitive: 1, 2 or 3.
    vertices: u32,
    // Primitives come from a strip.
    strip: u32,
    // Words per record.
    record_words: u32,
    // The word of a record where the cull distances start, and how many there are.
    cull_word: u32,
    cull_count: u32,
    // The word where the index list starts.
    index_base: u32,
    // The empty record's number.
    empty: u32,
    // 1 when the primitives are those `list` lists.
    listed: u32,
    pad: u32,
}

// The records, then the index list.
@group(1) @binding(0) var<uniform> values: Values;
@group(1) @binding(1) var<storage, read_write> data: array<u32>;
@group(1) @binding(2) var<storage, read> list: array<u32>;

const LIST_HEADER: u32 = 4u;
const MOST_VERTICES: u32 = 3u;
// The position's w, which no clip volume holds.
const OUTSIDE_W: f32 = -1.0;
const W_COMPONENT: u32 = 3u;

@compute @workgroup_size(64)
fn main(@builtin(global_invocation_id) id: vec3<u32>) {
    let unit = id.x;
    if unit == 0u {
        let empty = values.empty * values.record_words;
        for (var w = 0u; w < values.record_words; w++) {
            data[empty + w] = 0u;
        }
        data[empty + W_COMPONENT] = bitcast<u32>(OUTSIDE_W);
    }
    if unit >= values.units {
        return;
    }
    let instance = unit / values.primitives;
    let primitive = unit % values.primitives;
    let n = values.vertices;
    let strip = values.strip != 0u;
    var first = primitive * n;
    if strip {
        first = primitive;
    }
    var records: array<u32, MOST_VERTICES>;
    for (var k = 0u; k < n; k++) {
        var v = first + k;
        // An odd triangle of a strip: (first, first + 2, first + 1).
        if strip && n == MOST_VERTICES && (primitive & 1u) == 1u && k != 0u {
            v = first + MOST_VERTICES - k;
        }
        records[k] = instance * values.count + v;
    }
    var dropped = false;
    if values.listed != 0u {
        dropped = unit >= list[0] / n;
        for (var k = 0u; k < n && !dropped; k++) {
            records[k] = list[LIST_HEADER + unit * n + k];
        }
    }
    for (var d = 0u; d < values.cull_count; d++) {
        var below = true;
        for (var k = 0u; k < n; k++) {
            let at = records[k] * values.record_words + values.cull_word + d;
            below = below && bitcast<f32>(data[at]) < 0.0;
        }
        dropped = dropped || below;
    }
    for (var k = 0u; k < n; k++) {
        data[values.index_base + unit * n + k] = select(records[k], values.empty, dropped);
    }
}
