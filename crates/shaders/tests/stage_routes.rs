//! The stage helper's routes on a WebGPU device (lavapipe on the build machines, decision D6 of the
//! graphics brief), with what Direct3D 11 writes stated by a model of its rules in this file (it
//! shares no code with the helper): input
//! assembly of each topology (a strip's odd triangle listed with its first vertex leading and its
//! winding kept, `(i, i + 2, i + 1)`; a restart index ending a strip; a triangle strip with adjacency
//! as the OpenGL table of it lists it, turned to lead with its first vertex), the system values
//! (`SV_VertexID` leaving the draw's bases out, the index itself in an indexed draw; `SV_InstanceID`
//! from 0; `SV_PrimitiveID` counting the primitives each API instance assembles), each geometry
//! shader of `tests/own/geometry.hlsl` as its source says, and stream output (each primitive written
//! whole to every buffer of its stream or to none, from the buffer's filled size, its elements in
//! declaration order with gaps skipped, the statistics counting primitives written and made).

#![cfg(not(target_arch = "wasm32"))]

use wcontainers_gpu::error::DeviceStatus;
use wcontainers_gpu::reflect::{AddedBinding, DrawBaseSource, HelperValue, SlotKind, VariantKey};
use wcontainers_gpu::resource::{
    BindingEntry, BindingResource, BufferDesc, BufferRange, BufferUsage, MapIntent, ReadSource,
    WriteMode,
};
use wcontainers_gpu::shader::{ShaderStage, StageSet};
use wcontainers_gpu::state::{IndexFormat, VertexFormat};
use wcontainers_gpu::{Gpu, StandaloneGpu, draw::DrawRange};
use wcontainers_gpu_webgpu::{WebGpu, WebGpuConfig};
use wcontainers_shaders::stage::{
    InputTopology, STREAM_BUFFERS, STREAM_FILLED_WORDS, StageDraw, StageError, StageIndex, Stages,
    StreamOutput, StreamOutputEntry, StreamTargets,
};
use wcontainers_shaders::{Converted, Source, convert};

/// Vertices in the vertex buffer.
const VERTICES: u32 = 32;
/// Bytes of a vertex: a position (three floats) and a colour (four).
const POSITION_BYTES: u32 = 12;
const VERTEX_BYTES: u32 = 28;
/// Direct3D's strip cut index for 16-bit indices.
const RESTART: u16 = u16::MAX;
/// The geometry shaders' constants: the quad and offset size, then the tint (one, so colours pass
/// unchanged).
const SIZE: [f32; 2] = [0.125, 0.0625];
const TINT: [f32; 4] = [1.0; 4];
/// The pattern stream output buffers are filled with before a draw: bytes not written keep it.
const UNWRITTEN: u32 = 0xcdcd_cdcd;

/// The device the routes run on.
type Device = WebGpu;

fn device() -> Device {
    <WebGpu as StandaloneGpu>::new(WebGpuConfig {
        backends: wgpu::Backends::PRIMARY,
        lavapipe: true,
        software: false,
        required: wgpu::Features::empty(),
        without: wgpu::Features::empty(),
    })
    .expect("a WebGPU device (lavapipe where VK_DRIVER_FILES names it)")
}

fn program(name: &str, key: &VariantKey) -> Converted {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/own")
        .join(name);
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    convert(Source::Dxbc(&bytes), key, None).unwrap_or_else(|e| panic!("{name}: {e}"))
}

/// Vertex `k`: a position of eighths and quarters (so every sum the shaders make is exact) and a
/// colour of its own.
fn vertex(k: u32) -> ([f32; 3], [f32; 4]) {
    let position = [(k % 8) as f32 / 8.0 - 0.5, (k / 8) as f32 / 8.0 - 0.25, 0.5];
    let colour = [
        k as f32 / 32.0,
        (k % 5) as f32 / 8.0,
        ((k * 3) % 8) as f32 / 16.0,
        1.0,
    ];
    (position, colour)
}

fn vertex_bytes() -> Vec<u8> {
    (0..VERTICES)
        .flat_map(|k| {
            let (p, c) = vertex(k);
            p.into_iter().chain(c).flat_map(f32::to_le_bytes)
        })
        .collect()
}

/// A value a stage writes: its position, colour and four numbers.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Out {
    position: [f32; 4],
    colour: [f32; 4],
    ids: [u32; 4],
}

/// One draw: the topology, its places (vertices, or 16-bit indices from `first`), and instances.
#[derive(Clone, Debug)]
struct Draw {
    topology: InputTopology,
    first: u32,
    count: u32,
    first_instance: u32,
    instances: u32,
    /// The index buffer and base vertex of an indexed draw.
    indexed: Option<(Vec<u16>, i32)>,
}

/// `vs_geometry` of the vertex at `place` of the draw in API instance `instance`: the position moved
/// by a quarter per instance, the colour, and (vertex number, instance number).
fn shade(draw: &Draw, place: u32, instance: u32) -> Option<Out> {
    let (element, id) = match &draw.indexed {
        Some((indices, base)) => {
            let index = indices[(draw.first + place) as usize];
            if index == RESTART {
                return None;
            }
            (
                (i64::from(index) + i64::from(*base)) as u32,
                u32::from(index),
            )
        }
        None => (draw.first + place, place),
    };
    let (p, colour) = vertex(element);
    Some(Out {
        position: [p[0] + instance as f32 * 0.25, p[1], p[2], 1.0],
        colour,
        ids: [id, instance, 0, 0],
    })
}

/// Vertices per primitive of a topology.
fn per_primitive(t: InputTopology) -> usize {
    match t {
        InputTopology::PointList => 1,
        InputTopology::LineList | InputTopology::LineStrip => 2,
        InputTopology::TriangleList | InputTopology::TriangleStrip => 3,
        InputTopology::LineListAdjacency | InputTopology::LineStripAdjacency => 4,
        InputTopology::TriangleListAdjacency | InputTopology::TriangleStripAdjacency => 6,
        InputTopology::PatchList(n) => n.into(),
    }
}

/// The primitives of one strip of `v` vertices, each as places in the strip.
fn strip_primitives(t: InputTopology, v: usize) -> Vec<Vec<usize>> {
    match t {
        InputTopology::LineStrip => (0..v.saturating_sub(1)).map(|i| vec![i, i + 1]).collect(),
        InputTopology::TriangleStrip => (0..v.saturating_sub(2))
            .map(|i| match i % 2 {
                0 => vec![i, i + 1, i + 2],
                _ => vec![i, i + 2, i + 1],
            })
            .collect(),
        InputTopology::LineStripAdjacency => (0..v.saturating_sub(3))
            .map(|i| (i..i + 4).collect())
            .collect(),
        InputTopology::TriangleStripAdjacency => {
            // OpenGL's table of triangle strips with adjacency (1-based there), each triangle turned
            // to lead with its first vertex as Direct3D lists it: (vertex, adjacent, vertex,
            // adjacent, vertex, adjacent).
            let n = if v < 6 { 0 } else { (v - 4) / 2 };
            (0..n)
                .map(|t| {
                    let i = 2 * t;
                    let before = if t == 0 { i + 1 } else { i - 2 };
                    let after = if t + 1 == n { i + 5 } else { i + 6 };
                    match t % 2 {
                        0 => vec![i, before, i + 2, after, i + 4, i + 3],
                        _ => vec![i, i + 3, i + 4, after, i + 2, before],
                    }
                })
                .collect()
        }
        _ => unreachable!("not a strip"),
    }
}

fn strip(t: InputTopology) -> bool {
    matches!(
        t,
        InputTopology::LineStrip
            | InputTopology::TriangleStrip
            | InputTopology::LineStripAdjacency
            | InputTopology::TriangleStripAdjacency
    )
}

/// The draw's primitives in one API instance, in Direct3D's order, each as its vertices' values.
fn assemble(draw: &Draw, instance: u32) -> Vec<Vec<Out>> {
    let shaded: Vec<Option<Out>> = (0..draw.count).map(|p| shade(draw, p, instance)).collect();
    let n = per_primitive(draw.topology);
    if !strip(draw.topology) {
        return shaded
            .chunks_exact(n)
            .map(|c| c.iter().map(|o| o.expect("no restart in a list")).collect())
            .collect();
    }
    shaded
        .split(Option::is_none)
        .flat_map(|run| {
            let run: Vec<Out> = run.iter().flatten().copied().collect();
            strip_primitives(draw.topology, run.len())
                .into_iter()
                .map(move |places| places.iter().map(|&k| run[k]).collect::<Vec<_>>())
        })
        .collect()
}

/// What a geometry shader of `geometry.hlsl` emits for one input primitive: its strips (a cut ends
/// one), each a list of vertices, by its source.
type Emitted = Vec<Vec<Out>>;

fn lerp(a: [f32; 4], b: [f32; 4], s: f32) -> [f32; 4] {
    std::array::from_fn(|k| a[k] + (b[k] - a[k]) * s)
}

fn emit(gs: &str, input: &[Out], primitive: u32, gs_instance: u32) -> Emitted {
    let add = |a: [f32; 4], b: [f32; 4]| -> [f32; 4] { std::array::from_fn(|k| a[k] + b[k]) };
    let mul = |a: [f32; 4], b: [f32; 4]| -> [f32; 4] { std::array::from_fn(|k| a[k] * b[k]) };
    match gs {
        "gs_quads" => {
            let p = input[0];
            vec![
                (0..4)
                    .map(|i: u32| {
                        let corner = [(i & 1) as f32 * 2.0 - 1.0, (i >> 1) as f32 * 2.0 - 1.0];
                        Out {
                            position: add(
                                p.position,
                                [corner[0] * SIZE[0], corner[1] * SIZE[1], 0.0, 0.0],
                            ),
                            colour: add(
                                mul(p.colour, TINT),
                                [0.0, 0.0, (primitive % 4) as f32 / 4.0, 0.0],
                            ),
                            ids: [p.ids[0], p.ids[1], primitive, 0],
                        }
                    })
                    .collect(),
            ]
        }
        "gs_cut" => {
            let copies = primitive % 3;
            let centre: [f32; 4] = std::array::from_fn(|k| {
                (input[0].position[k] + input[1].position[k] + input[2].position[k]) / 3.0
            });
            (0..copies)
                .map(|c| {
                    let scale = 1.0 - c as f32 * 0.4;
                    let mut strip: Vec<Out> = input
                        .iter()
                        .map(|t| Out {
                            position: lerp(centre, t.position, scale),
                            colour: mul(t.colour, [1.0, scale, 1.0, 1.0]),
                            ids: [t.ids[0], t.ids[1], primitive, c],
                        })
                        .collect();
                    if c == 1 {
                        strip.push(Out {
                            position: add(centre, [0.0, -0.2, 0.0, 0.0]),
                            colour: [1.0, 1.0, 0.0, 1.0],
                            ids: [input[0].ids[0], input[0].ids[1], primitive, 7],
                        });
                    }
                    strip
                })
                .collect()
        }
        "gs_instances" => {
            let i = gs_instance as f32;
            vec![
                input
                    .iter()
                    .map(|t| Out {
                        position: add(t.position, [i * 0.3 - 0.3, i * 0.1, 0.0, 0.0]),
                        colour: mul(t.colour, [i / 2.0, 1.0, 1.0 - i / 2.0, 1.0]),
                        ids: [t.ids[0], t.ids[1], gs_instance, 0],
                    })
                    .collect(),
            ]
        }
        "gs_lines" => {
            let ids = [
                input[0].ids[0],
                input[0].ids[1],
                input[1].ids[0],
                input[1].ids[1],
            ];
            let middle = add(
                lerp(input[0].position, input[1].position, 0.5),
                [SIZE[0], SIZE[1], 0.0, 0.0],
            );
            vec![vec![
                Out { ids, ..input[0] },
                Out {
                    position: middle,
                    colour: TINT,
                    ids,
                },
                Out { ids, ..input[1] },
            ]]
        }
        "gs_points" => {
            let p = input[0];
            vec![
                (0..p.ids[0] % 5)
                    .map(|i| Out {
                        position: add(p.position, [i as f32 * SIZE[0], 0.0, 0.0, 0.0]),
                        colour: mul(p.colour, TINT),
                        ids: [p.ids[0], p.ids[1], i, 0],
                    })
                    .collect(),
            ]
        }
        "gs_adjacent" => vec![
            (0..3)
                .map(|k| {
                    let (t, next) = (input[2 * k], input[2 * k + 1]);
                    Out {
                        position: t.position,
                        colour: next.colour,
                        ids: [t.ids[0], next.ids[0], primitive, 0],
                    }
                })
                .collect(),
        ],
        "gs_line_adjacent" => vec![
            input
                .iter()
                .zip(0..)
                .map(|(l, i)| Out {
                    position: l.position,
                    colour: mul(l.colour, TINT),
                    ids: [l.ids[0], l.ids[1], primitive, i],
                })
                .collect(),
        ],
        "gs_numbered" => (0..2)
            .map(|c| {
                input
                    .iter()
                    .map(|t| Out {
                        position: add(t.position, [c as f32 * 0.25, c as f32 * -0.2, 0.0, 0.0]),
                        colour: t.colour,
                        ids: [t.ids[0], t.ids[1], primitive, c],
                    })
                    .collect()
            })
            .collect(),
        _ => unreachable!("{gs}"),
    }
}

/// Vertices per primitive a geometry shader writes.
fn output_vertices(gs: &str) -> usize {
    match gs {
        "gs_points" => 1,
        "gs_lines" | "gs_line_adjacent" => 2,
        _ => 3,
    }
}

/// Geometry shader instances (`[instance(n)]`).
fn gs_instances(gs: &str) -> u32 {
    if gs == "gs_instances" { 3 } else { 1 }
}

/// A strip of output vertices as the primitives Direct3D lists of it.
fn listed(strip: &[Out], per: usize) -> Vec<Vec<Out>> {
    match per {
        1 => strip.iter().map(|o| vec![*o]).collect(),
        2 => strip.windows(2).map(<[Out]>::to_vec).collect(),
        _ => strip
            .windows(3)
            .enumerate()
            .map(|(i, w)| match i % 2 {
                0 => w.to_vec(),
                _ => vec![w[0], w[2], w[1]],
            })
            .collect(),
    }
}

/// Every primitive the draw makes after its geometry shader (or its vertex shader alone, `gs` empty),
/// in Direct3D's order: API instance, input primitive, geometry instance.
fn made(draw: &Draw, gs: &str) -> Vec<Vec<Out>> {
    let mut out = Vec::new();
    for instance in 0..draw.instances {
        for (primitive, input) in assemble(draw, instance).iter().enumerate() {
            if gs.is_empty() {
                out.push(input.clone());
                continue;
            }
            for g in 0..gs_instances(gs) {
                for s in emit(gs, input, primitive as u32, g) {
                    out.extend(listed(&s, output_vertices(gs)));
                }
            }
        }
    }
    out
}

/// A word of a buffer as the model writes it: a number, a float (compared to within rounding), or a
/// byte pattern the draw must leave.
#[derive(Clone, Copy, Debug)]
enum Word {
    Number(u32),
    Float(f32),
}

/// What the draw's stream output writes: each bound buffer's words, and the filled words.
fn streamed(
    draw: &Draw,
    gs: &str,
    so: &StreamOutput,
    sizes: [Option<u32>; STREAM_BUFFERS],
    start: [u32; STREAM_BUFFERS],
) -> (Vec<Vec<Word>>, Vec<u32>) {
    let mut buffers: Vec<Vec<Word>> = sizes
        .iter()
        .map(|s| vec![Word::Number(UNWRITTEN); s.unwrap_or(0) as usize / 4])
        .collect();
    let mut filled = start;
    let used: Vec<usize> = (0..STREAM_BUFFERS)
        .filter(|&b| sizes[b].is_some() && so.entries.iter().any(|e| usize::from(e.slot) == b))
        .collect();
    let (mut written, mut made_count) = (0u32, 0u32);
    for primitive in made(draw, gs) {
        made_count += 1;
        let room = used
            .iter()
            .all(|&b| filled[b] + primitive.len() as u32 * so.strides[b] <= sizes[b].unwrap());
        if !room || written + 1 != made_count {
            continue;
        }
        written += 1;
        for v in &primitive {
            for &b in &used {
                let mut at = filled[b] as usize / 4;
                for e in so.entries.iter().filter(|e| usize::from(e.slot) == b) {
                    let comps = e.start_component as usize
                        ..(e.start_component + e.component_count) as usize;
                    for k in comps.clone() {
                        let word = match e.semantic.as_deref() {
                            None => None,
                            Some("TEXCOORD") => Some(Word::Number(v.ids[k])),
                            Some("COLOR") => Some(Word::Float(v.colour[k])),
                            Some("SV_Position") => Some(Word::Float(v.position[k])),
                            Some(other) => unreachable!("{other}"),
                        };
                        if let Some(word) = word {
                            buffers[b][at] = word;
                        }
                        at += 1;
                    }
                }
                filled[b] += so.strides[b];
            }
        }
    }
    let mut words = vec![0u32; STREAM_FILLED_WORDS];
    words[..STREAM_BUFFERS].copy_from_slice(&filled);
    words[STREAM_BUFFERS] = written;
    words[STREAM_BUFFERS + 1] = made_count;
    (buffers, words)
}

fn buffer(b: &mut Device, bytes: &[u8], usage: BufferUsage) -> <Device as Gpu>::Buffer {
    let buffer = b
        .create_buffer(&BufferDesc {
            size: bytes.len().next_multiple_of(4) as u64,
            usage: usage | BufferUsage::COPY_DST | BufferUsage::COPY_SRC,
            intent: MapIntent::Rarely,
        })
        .unwrap();
    b.write_buffer(&buffer, 0, bytes, WriteMode::Ordered);
    buffer
}

fn read(b: &mut Device, buffer: &<Device as Gpu>::Buffer, size: u64) -> Vec<u32> {
    let mut out = vec![0; size as usize];
    b.read_back_now(
        &ReadSource::Buffer {
            buffer,
            offset: 0,
            size,
        },
        &mut out,
    )
    .unwrap();
    out.chunks(4)
        .map(|w| u32::from_le_bytes(w.try_into().unwrap()))
        .collect()
}

/// Bytes past the storage binding alignment where the indices start: the helper binds the index
/// words from the alignment below the offset, and reads from the rest of it.
const INDEX_PAST_ALIGNMENT: u64 = 6;

/// Runs `draw` through the helper made of `vs_geometry` and `gs` (none when empty) with `so`
/// declared, into buffers of `sizes` filled from `start`: each buffer's words and the filled words,
/// or the helper's refusal.
fn run(
    draw: &Draw,
    gs: &str,
    so: &StreamOutput,
    sizes: [Option<u32>; STREAM_BUFFERS],
    start: [u32; STREAM_BUFFERS],
) -> Result<(Vec<Vec<u32>>, Vec<u32>), StageError> {
    let mut b = device();
    let vs_key = VariantKey {
        pulled: vec![(0, VertexFormat::Float32x3), (1, VertexFormat::Float32x4)],
        draw_base: DrawBaseSource::Helpers,
        ..Default::default()
    };
    let vs = program("vs_geometry.dxbc", &vs_key);
    let gs_program =
        (!gs.is_empty()).then(|| program(&format!("{gs}.dxbc"), &VariantKey::default()));
    let mut stages = Stages::new(&mut b, &vs, gs_program.as_ref(), Some(so))?;

    let vertices = vertex_bytes();
    let vertex_buffer = buffer(
        &mut b,
        &vertices,
        BufferUsage::VERTEX | BufferUsage::STORAGE,
    );
    let entries: Vec<_> = vs
        .reflection
        .bindings
        .iter()
        .map(|r| {
            assert!(
                matches!(r.added, Some(AddedBinding::PulledStream(_))),
                "{r:?}"
            );
            BindingEntry {
                binding: r.binding,
                stages: StageSet::COMPUTE,
                resource: BindingResource::StorageBuffer {
                    range: BufferRange {
                        buffer: &vertex_buffer,
                        offset: 0,
                        size: vertices.len() as u64,
                    },
                    writable: false,
                },
            }
        })
        .collect();
    let vertex_set = b.create_binding_set(&entries).unwrap();
    // The draw's bases as a front writes them: Direct3D's vertex and instance numbers leave them out.
    let base = match &draw.indexed {
        Some((_, base)) => *base,
        None => draw.first as i32,
    };
    let mut helpers = vec![0u8; vs.reflection.helper_size as usize];
    for h in &vs.reflection.helpers {
        let words = match h.value {
            HelperValue::PulledStream { input } => [
                if input == 0 { 0 } else { POSITION_BYTES },
                VERTEX_BYTES,
                0,
                0,
            ],
            HelperValue::DrawBase => [base as u32, draw.first_instance, 0, 0],
            _ => panic!("{h:?}"),
        };
        let at = h.offset as usize;
        for (i, w) in words.iter().enumerate() {
            helpers[at + 4 * i..at + 4 * i + 4].copy_from_slice(&w.to_le_bytes());
        }
    }
    let helper_buffer = buffer(&mut b, &helpers, BufferUsage::UNIFORM);
    let vertex_helpers = b
        .create_binding_set(&[BindingEntry {
            binding: ShaderStage::Compute.helper_binding(),
            stages: StageSet::COMPUTE,
            resource: BindingResource::UniformBuffer(BufferRange {
                buffer: &helper_buffer,
                offset: 0,
                size: helpers.len() as u64,
            }),
        }])
        .unwrap();
    let constants: Vec<u8> = [SIZE[0], SIZE[1], 0.0, 0.0]
        .into_iter()
        .chain(TINT)
        .flat_map(f32::to_le_bytes)
        .collect();
    let constant_buffer = buffer(&mut b, &constants, BufferUsage::UNIFORM);
    let geometry_set = gs_program.as_ref().map(|g| {
        let entries: Vec<_> = g
            .reflection
            .bindings
            .iter()
            .map(|r| {
                assert_eq!((r.kind, r.register), (SlotKind::Uniform, 0), "{r:?}");
                BindingEntry {
                    binding: r.binding,
                    stages: StageSet::COMPUTE,
                    resource: BindingResource::UniformBuffer(BufferRange {
                        buffer: &constant_buffer,
                        offset: 0,
                        size: constants.len() as u64,
                    }),
                }
            })
            .collect();
        b.create_binding_set(&entries).unwrap()
    });
    let usage = BufferUsage::STORAGE;
    let targets: Vec<_> = sizes
        .iter()
        .map(|s| s.map(|s| (buffer(&mut b, &vec![0xcd; s as usize], usage), u64::from(s))))
        .collect();
    let mut start_words = [0u32; STREAM_FILLED_WORDS];
    start_words[..STREAM_BUFFERS].copy_from_slice(&start);
    let start_bytes: Vec<u8> = start_words.iter().flat_map(|w| w.to_le_bytes()).collect();
    let filled = buffer(&mut b, &start_bytes, usage);
    // The indices from an odd number of half words past the storage binding alignment, the buffer a
    // whole number of words long.
    let index_offset =
        u64::from(b.caps().limits.min_storage_offset_alignment) + INDEX_PAST_ALIGNMENT;
    let index_bytes: Option<Vec<u8>> = draw.indexed.as_ref().map(|(indices, _)| {
        let mut bytes = vec![0xee; index_offset as usize];
        bytes.extend(indices.iter().flat_map(|i| i.to_le_bytes()));
        bytes.resize(bytes.len().next_multiple_of(4), 0xee);
        bytes
    });
    let index_buffer = index_bytes
        .as_ref()
        .map(|bytes| buffer(&mut b, bytes, BufferUsage::INDEX | BufferUsage::STORAGE));
    let range = match &draw.indexed {
        Some((_, base_vertex)) => DrawRange::Indexed {
            first: draw.first,
            count: draw.count,
            base_vertex: *base_vertex,
            first_instance: draw.first_instance,
            instances: draw.instances,
        },
        None => DrawRange::Vertices {
            first: draw.first,
            count: draw.count,
            first_instance: draw.first_instance,
            instances: draw.instances,
        },
    };
    stages.run(
        &mut b,
        &StageDraw {
            vertex_sets: [Some(&vertex_set), None, None, Some(&vertex_helpers)],
            geometry_sets: [geometry_set.as_ref(), None, None, None],
            index: index_buffer.as_ref().map(|buffer| StageIndex {
                buffer,
                size: index_bytes.as_ref().unwrap().len() as u64,
                offset: index_offset,
                format: IndexFormat::U16,
            }),
            topology: draw.topology,
            range,
            stream_output: Some(StreamTargets {
                buffers: std::array::from_fn(|i| {
                    targets[i].as_ref().map(|(t, size)| BufferRange {
                        buffer: t,
                        offset: 0,
                        size: *size,
                    })
                }),
                filled: BufferRange {
                    buffer: &filled,
                    offset: 0,
                    size: start_bytes.len() as u64,
                },
            }),
        },
    )?;
    let words: Vec<Vec<u32>> = targets
        .iter()
        .map(|t| {
            t.as_ref()
                .map_or(Vec::new(), |(t, size)| read(&mut b, t, *size))
        })
        .collect();
    let filled_words = read(&mut b, &filled, start_bytes.len() as u64);
    assert_eq!(b.status(), DeviceStatus::Ok);
    Ok((words, filled_words))
}

/// Floats a shader computes in more than one rounding step may differ from the model's by this.
const ROUNDING: f32 = 1e-6;

/// Runs a case and compares every word of every buffer and the filled words with the model.
fn check(
    name: &str,
    draw: &Draw,
    gs: &str,
    so: &StreamOutput,
    sizes: [Option<u32>; STREAM_BUFFERS],
    start: [u32; STREAM_BUFFERS],
) {
    let (want, want_filled) = streamed(draw, gs, so, sizes, start);
    let (got, got_filled) =
        run(draw, gs, so, sizes, start).unwrap_or_else(|e| panic!("{name}: {e}"));
    assert_eq!(got_filled, want_filled, "{name}: filled words");
    for (b, (want, got)) in want.iter().zip(&got).enumerate() {
        assert_eq!(want.len(), got.len(), "{name}: buffer {b}");
        for (i, (w, g)) in want.iter().zip(got).enumerate() {
            let alike = match *w {
                Word::Number(n) => n == *g,
                Word::Float(f) => (f - f32::from_bits(*g)).abs() <= ROUNDING,
            };
            assert!(
                alike,
                "{name}: buffer {b} word {i}: {w:?}, the draw wrote {g:#x} ({})",
                f32::from_bits(*g)
            );
        }
    }
}

/// The declaration of the geometry shaders' tests: the four numbers and the colour in buffer 0
/// (stride 36, a word past them left), and a gap then the position in buffer 1 (stride 20).
fn declaration() -> StreamOutput {
    let entry = |semantic: Option<&str>, start, count, slot| StreamOutputEntry {
        stream: 0,
        semantic: semantic.map(String::from),
        semantic_index: 0,
        start_component: start,
        component_count: count,
        slot,
    };
    StreamOutput {
        entries: vec![
            entry(Some("TEXCOORD"), 0, 4, 0),
            entry(Some("COLOR"), 0, 4, 0),
            entry(None, 0, 1, 1),
            entry(Some("SV_Position"), 0, 4, 1),
        ],
        strides: [36, 20, 0, 0],
    }
}

/// Buffer 0 large, buffer 1 appended to from its 40th byte.
const SIZES: [Option<u32>; STREAM_BUFFERS] = [Some(36 * 200), Some(40 + 20 * 200), None, None];
const START: [u32; STREAM_BUFFERS] = [0, 40, 0, 0];

fn listed_draw(topology: InputTopology, first: u32, count: u32, instances: u32) -> Draw {
    Draw {
        topology,
        first,
        count,
        first_instance: 1,
        instances,
        indexed: None,
    }
}

/// Indices of the draw from `first`, each inside the vertex buffer with `base` added, restarting at
/// the places `cuts` names.
fn indices(first: u32, count: u32, base: i32, cuts: &[u32]) -> Vec<u16> {
    (0..first + count)
        .map(|i| match cuts.contains(&i.wrapping_sub(first)) {
            true => RESTART,
            false => {
                ((i * 7 + 3) % (VERTICES - base.max(0) as u32 - 2) + (-base).max(0) as u32) as u16
            }
        })
        .collect()
}

#[test]
fn geometry_shaders_of_each_input_primitive_stream_as_direct3d_lists_them() {
    let so = declaration();
    let cases: Vec<(&str, Draw)> = vec![
        ("gs_quads", listed_draw(InputTopology::PointList, 3, 7, 2)),
        ("gs_points", listed_draw(InputTopology::PointList, 0, 12, 1)),
        ("gs_cut", listed_draw(InputTopology::TriangleList, 3, 9, 2)),
        ("gs_cut", listed_draw(InputTopology::TriangleStrip, 2, 8, 2)),
        (
            "gs_instances",
            listed_draw(InputTopology::TriangleList, 0, 6, 2),
        ),
        ("gs_lines", listed_draw(InputTopology::LineList, 1, 6, 2)),
        ("gs_lines", listed_draw(InputTopology::LineStrip, 0, 5, 1)),
        (
            "gs_adjacent",
            listed_draw(InputTopology::TriangleListAdjacency, 2, 12, 2),
        ),
        (
            "gs_adjacent",
            listed_draw(InputTopology::TriangleStripAdjacency, 1, 11, 2),
        ),
        (
            "gs_line_adjacent",
            listed_draw(InputTopology::LineListAdjacency, 1, 8, 1),
        ),
        (
            "gs_line_adjacent",
            listed_draw(InputTopology::LineStripAdjacency, 0, 7, 2),
        ),
        (
            "gs_numbered",
            listed_draw(InputTopology::TriangleStrip, 1, 6, 2),
        ),
    ];
    for (gs, draw) in &cases {
        check(&format!("{gs} {draw:?}"), draw, gs, &so, SIZES, START);
    }
}

#[test]
fn indexed_geometry_draws_read_sixteen_bit_indices_from_their_offset_with_the_base_vertex() {
    let so = declaration();
    let indexed = |topology, first, count, base, cuts: &[u32], instances| Draw {
        topology,
        first,
        count,
        first_instance: 2,
        instances,
        indexed: Some((indices(first, count, base, cuts), base)),
    };
    let cases: Vec<(&str, Draw)> = vec![
        (
            "gs_quads",
            indexed(InputTopology::PointList, 3, 9, 5, &[], 2),
        ),
        (
            "gs_cut",
            indexed(InputTopology::TriangleList, 1, 9, -2, &[], 1),
        ),
        (
            "gs_cut",
            indexed(InputTopology::TriangleStrip, 3, 12, 3, &[5], 2),
        ),
        (
            "gs_lines",
            indexed(InputTopology::LineStrip, 0, 9, 0, &[4], 1),
        ),
        (
            "gs_line_adjacent",
            indexed(InputTopology::LineStripAdjacency, 1, 12, 2, &[6], 1),
        ),
        (
            "gs_adjacent",
            indexed(InputTopology::TriangleStripAdjacency, 2, 14, 1, &[], 2),
        ),
    ];
    for (gs, draw) in &cases {
        check(&format!("{gs} {draw:?}"), draw, gs, &so, SIZES, START);
    }
}

#[test]
fn stream_output_of_a_vertex_shader_alone_lists_the_draws_primitives() {
    let entry = |semantic: Option<&str>, start, count, slot| StreamOutputEntry {
        stream: 0,
        semantic: semantic.map(String::from),
        semantic_index: 0,
        start_component: start,
        component_count: count,
        slot,
    };
    let so = StreamOutput {
        entries: vec![
            entry(Some("SV_Position"), 0, 2, 2),
            entry(Some("TEXCOORD"), 0, 2, 0),
            entry(None, 0, 2, 0),
            entry(Some("COLOR"), 1, 3, 0),
        ],
        strides: [28, 0, 12, 0],
    };
    let sizes = [Some(28 * 64), None, Some(8 + 12 * 64), None];
    let start = [28, 0, 8, 0];
    let cases = [
        listed_draw(InputTopology::PointList, 2, 7, 2),
        listed_draw(InputTopology::LineList, 1, 8, 1),
        listed_draw(InputTopology::LineStrip, 0, 6, 2),
        listed_draw(InputTopology::TriangleList, 0, 9, 2),
        listed_draw(InputTopology::TriangleStrip, 2, 9, 1),
        Draw {
            indexed: Some((indices(1, 11, 2, &[5]), 2)),
            ..listed_draw(InputTopology::TriangleStrip, 1, 11, 2)
        },
    ];
    for draw in &cases {
        check(&format!("vertex {draw:?}"), draw, "", &so, sizes, start);
    }
}

#[test]
fn a_primitive_without_room_in_every_buffer_of_its_stream_is_written_to_none() {
    let so = declaration();
    // Six quads are twelve triangles; buffer 1 has room past its filled 40 bytes for seven (and 8
    // bytes more), so the eighth is written to neither buffer, nor any after it, and all twelve are
    // counted as made.
    let sizes = [Some(36 * 64), Some(40 + 20 * 3 * 7 + 8), None, None];
    check(
        "gs_quads past buffer 1",
        &listed_draw(InputTopology::PointList, 0, 6, 1),
        "gs_quads",
        &so,
        sizes,
        START,
    );
    // A buffer full before the draw: nothing written, every primitive made.
    let full = [Some(36 * 4), Some(40 + 20 * 200), None, None];
    check(
        "gs_cut into a full buffer",
        &listed_draw(InputTopology::TriangleList, 0, 9, 1),
        "gs_cut",
        &so,
        full,
        [36 * 4, 40, 0, 0],
    );
}

#[test]
fn draws_whose_topology_is_not_the_shaders_input_are_refused_as_direct3d_draws_nothing() {
    let so = declaration();
    for (gs, topology) in [
        ("gs_cut", InputTopology::PointList),
        ("gs_cut", InputTopology::LineStrip),
        ("gs_quads", InputTopology::TriangleList),
        ("gs_lines", InputTopology::LineListAdjacency),
        ("gs_adjacent", InputTopology::TriangleList),
        ("gs_cut", InputTopology::PatchList(4)),
    ] {
        let draw = listed_draw(topology, 0, 12, 1);
        assert_eq!(
            run(&draw, gs, &so, SIZES, START).map(|_| ()),
            Err(StageError::TopologyMismatch),
            "{gs} {topology:?}"
        );
    }
    // Without a geometry shader, patches reach no stage that takes them.
    let draw = listed_draw(InputTopology::PatchList(3), 0, 12, 1);
    assert_eq!(
        run(&draw, "", &so, SIZES, START).map(|_| ()),
        Err(StageError::TopologyMismatch)
    );
}
