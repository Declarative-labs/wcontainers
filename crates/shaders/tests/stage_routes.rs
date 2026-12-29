//! The stage helper's routes on a WebGPU device (lavapipe on the build machines, decision D6 of the
//! graphics brief), and the replay route a front takes on a back end without compute
//! (`GeometryReplay`) on the recording back end, with what Direct3D 11 writes stated by a model of
//! its rules in this file (it shares no code with either route): input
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
use wcontainers_gpu::reflect::{
    AddedBinding, DrawBaseSource, HelperValue, LinkedValues, Reflection, SlotKind, SystemValue,
    VariantFlags, VariantKey,
};
use wcontainers_gpu::resource::{
    BindingEntry, BindingResource, BufferDesc, BufferRange, BufferUsage, MapIntent, ReadSource,
    WriteMode,
};
use wcontainers_gpu::shader::{ShaderStage, StageSet};
use wcontainers_gpu::slow::SlowPath;
use wcontainers_gpu::state::{
    IndexFormat, ProvokingVertex, StepMode, Topology, VertexAttribute, VertexFormat,
    VertexLayoutDesc, VertexStream,
};
use wcontainers_gpu::{
    Gpu, StandaloneGpu, draw::DrawRange, draw::IndexBinding, draw::VertexBinding, draw::Viewport,
};
use wcontainers_gpu_recording::{Recorder, RecorderConfig};
use wcontainers_gpu_trace::{Replay, Traced, TracedConfig};
use wcontainers_gpu_webgpu::{WebGpu, WebGpuConfig};
use wcontainers_shaders::stage::tess;
use wcontainers_shaders::stage::{
    DomainSets, FinalDraw, GeometryReplay, InputTopology, ReplayDraw, STREAM_BUFFERS,
    STREAM_FILLED_WORDS, STREAMS, StageDraw, StageError, StageIndex, Stages, StreamOutput,
    StreamOutputEntry, StreamTargets,
};
use wcontainers_shaders::staged::{
    self, GeometryInput, GeometryOutput, GeometryProgram, Place, StageVariable,
};
use wcontainers_shaders::{ConvertError, Converted, Source, convert};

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

/// The device the routes run on: WebGPU, through the back end that keeps its calls as a stream
/// ([`rules_kept`]).
type Device = Traced<WebGpu>;

fn device() -> Device {
    traced(None)
}

/// The device, its calls written into `stream` where one is named.
fn traced(stream: Option<std::path::PathBuf>) -> Device {
    <Device as StandaloneGpu>::new(TracedConfig {
        inner: WebGpuConfig {
            backends: wgpu::Backends::PRIMARY,
            lavapipe: true,
            software: false,
            required: wgpu::Features::empty(),
            without: wgpu::Features::empty(),
        },
        file: stream,
    })
    .expect("a WebGPU device (lavapipe where VK_DRIVER_FILES names it)")
}

/// A device whose calls [`rules_kept`] checks, and the file they go into: one of its own per device.
fn checked_device() -> (Device, std::path::PathBuf) {
    static MADE: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    let n = MADE.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let stream = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("stage-routes-{}-{n}.stream", std::process::id()));
    (traced(Some(stream.clone())), stream)
}

/// The most groups the recording back end runs in one dispatch of a replay: its evaluator takes
/// seconds for a few hundred groups of 64, and the dispatches past them read records the dispatches
/// it does not run left unwritten.
const REPLAYED_GROUPS: u32 = 512;

/// The calls `b` made, replayed from `stream` on the recording back end, break no rule of the
/// interface: that back end runs each program and checks each call, among them that every buffer is
/// used only as the usage it was made with allows (`BufferUsage`), which WebGPU's back end does not
/// check. It declares the WebGPU device's abilities. What it cannot carry out itself is no broken
/// rule: a program whose workgroup shares memory (its bindings checked first), drawing points and
/// lines, and indirect draws (their arguments' usage checked first); nor a dispatch of more than
/// [`REPLAYED_GROUPS`] groups, which it is made to refuse, its bindings checked first; nor a
/// vertex fetched past the vertex buffer's end, which the interface lets a back end answer as its API
/// does and the program takes as zero. Nor are this file's own read backs of the helper's buffers,
/// which the helper makes without `READ_BACK` as nothing of a front's reads them back. The calls it
/// then refuses for the device being lost are left out with them.
fn rules_kept(b: Device, stream: std::path::PathBuf) {
    let mut caps = b.caps().clone();
    drop(b);

    caps.limits.max_dispatch = REPLAYED_GROUPS;
    let calls = std::fs::read(&stream).expect("the stream file");
    std::fs::remove_file(&stream).expect("the stream file removed");
    let mut rec = <Recorder as StandaloneGpu>::new(RecorderConfig { caps: Some(caps) })
        .expect("a recording back end");
    let mut replay = Replay::new(calls);
    let mut refused = Vec::new();
    while let Some(frame) = replay.frame(&mut rec, None, &mut |_, _| {}) {
        refused.extend(frame.expect("the stream decodes").failures);
    }
    refused.retain(|f| {
        ![
            "dispatch: Invalid(\"dispatch refused\")",
            "read_back_now: Invalid(\"read back the recording back end refused\")",
        ]
        .contains(&f.as_str())
    });
    assert_eq!(refused, Vec::<String>::new());
    let broken: Vec<&String> = rec
        .violations()
        .iter()
        .filter(|v| {
            !(v.as_str() == "a dispatch of more groups than max_dispatch"
                || v.as_str()
                    == "a program whose workgroup shares memory is not run by the recording back end"
                || v.as_str() == "indirect draws, which this back end reports absent"
                || past_vertices(v)
                || v.ends_with(" is not drawn by the recording back end yet")
                || (v.starts_with("a read back of buffer ")
                    && v.ends_with(" made without BufferUsage(READ_BACK)")))
        })
        .collect();
    assert_eq!(broken, Vec::<&String>::new());
}

/// Whether a broken rule is a read from the vertex buffer's end on, which only a vertex's fetch makes.
fn past_vertices(broken: &str) -> bool {
    let at = broken.strip_prefix("read at ");
    let at = at.and_then(|v| v.strip_suffix(" past the bound range"));
    at.is_some_and(|at| at.parse::<u32>().expect("a place") >= VERTICES * VERTEX_BYTES)
}

thread_local! {
    /// How many calls the devices of this thread's helpers refused so far, where a test has each refused in turn
    /// ([`each_call_refused`]).
    static REFUSED: std::cell::Cell<Option<u32>> = const { std::cell::Cell::new(None) };
}

/// The objects a helper's own calls leave held on a traced device.
#[derive(Default)]
struct Own(usize);

impl Own {
    /// The helper `make` makes; or why it is refused, which leaves nothing.
    fn made<B: Gpu, H>(
        &mut self,
        b: &mut Traced<B>,
        mut make: impl FnMut(&mut Traced<B>) -> Result<H, StageError>,
    ) -> Result<H, StageError> {
        let before = b.held();
        let made = refused_in_turn(b, |b| {
            let made = make(b);
            if let Err(e) = &made {
                assert_eq!(b.held(), before, "objects left by a helper refused: {e}");
            }
            made
        });
        self.0 = b.held() - before;
        made
    }

    /// What `draw` of the helper gives, the objects it leaves held counted.
    fn drawn<B: Gpu, T>(
        &mut self,
        b: &mut Traced<B>,
        draw: impl FnMut(&mut Traced<B>) -> Result<T, StageError>,
    ) -> Result<T, StageError> {
        let before = b.held();
        let drawn = refused_in_turn(b, draw);
        self.0 = self.0 + b.held() - before;
        drawn
    }

    /// The helper's own `destroy` releases them all.
    fn released<B: Gpu>(self, b: &mut Traced<B>, destroy: impl FnOnce(&mut Traced<B>)) {
        let before = b.held();
        destroy(b);
        assert_eq!(before - b.held(), self.0, "the objects of the helper");
    }
}

/// What `call` gives; on a thread counting refusals ([`REFUSED`]) once the device refused each of its fallible calls in
/// turn, as one out of memory would, and `call` gave each refusal. What a refused call made and kept the next one does not
/// ask for again, so the next refusal comes sooner by the two calls each such object takes at the most.
fn refused_in_turn<B: Gpu, T>(
    b: &mut Traced<B>,
    mut call: impl FnMut(&mut Traced<B>) -> Result<T, StageError>,
) -> Result<T, StageError> {
    let Some(mut counted) = REFUSED.get() else {
        return call(b);
    };
    let refused = StageError::Gpu(wcontainers_gpu::error::GpuError::OutOfMemory);
    let mut calls = 0u32;
    loop {
        let before = b.held();
        b.refuse_after(Some(calls));
        let given = call(b);
        // Past its last call nothing was refused.
        if b.refuse_after(None) != Some(0) || given.is_ok() {
            return given;
        }
        assert_eq!(given.err(), Some(refused.clone()), "call {calls}");
        counted += 1;
        assert!(counted < 300, "each refusal leaves an object more");
        REFUSED.set(Some(counted));
        let kept = b.held().saturating_sub(before) as u32;
        calls = (calls + 1).saturating_sub(2 * kept);
    }
}

/// Runs `run` with each fallible call of its helper refused in turn: how many there were.
fn each_call_refused<T>(run: impl FnOnce() -> Result<T, StageError>) -> u32 {
    REFUSED.set(Some(0));
    let ran = run();
    let refused = REFUSED.take().expect("counted");
    assert_eq!(ran.map(|_| ()), Ok(()));
    refused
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
    /// The indices held as 32-bit words (a restart index then 0xffffffff), not 16-bit ones.
    wide: bool,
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
        "gs_clip" => vec![
            input
                .iter()
                .map(|t| Out {
                    ids: [t.ids[0], t.ids[1], primitive, 0],
                    ..*t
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
        "gs_points" | "gs_cull_points" => 1,
        "gs_lines" | "gs_line_adjacent" | "gs_cull_lines" => 2,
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
    streamed_of(made(draw, gs), so, sizes, start)
}

/// The same of the `primitives` made, in their order.
fn streamed_of(
    primitives: Vec<Vec<Out>>,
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
    for primitive in primitives {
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

fn buffer<B: Gpu>(b: &mut B, bytes: &[u8], usage: BufferUsage) -> B::Buffer {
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

fn read<B: Gpu>(b: &mut B, buffer: &B::Buffer, size: u64) -> Vec<u32> {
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
/// words from the alignment below the offset, and reads from the rest of it. An odd number of
/// 16-bit indices on; 32-bit ones start at a multiple of four, as Direct3D's index buffer offset
/// for them must.
fn index_past_alignment(wide: bool) -> u64 {
    if wide { 4 } else { 6 }
}

/// How the helper is made: of `vs_geometry` and a geometry shader (`gs`, none when empty) with
/// stream output where declared (`Stages::new`), or of a vertex shader writing cull distances alone
/// (`Stages::culled`).
#[derive(Clone, Copy)]
enum Made<'a> {
    Geometry(&'a str, Option<&'a StreamOutput>),
    Culled(&'a str, Option<&'a StreamOutput>),
    /// A geometry shader's primitives drawn with flat values from the vertex the API names (the
    /// first) by a final draw taking them from the vertex the second names (`Stages::provoking`).
    Turned(&'a str, ProvokingVertex, ProvokingVertex),
    /// A geometry shader's primitives streamed where the vertex named provokes, for the API and the final draw alike, by a helper
    /// that an earlier draw asked for the other vertex.
    Streamed(&'a str, ProvokingVertex, &'a StreamOutput),
    /// `vs_line` for `ps_primitive`, which reads its primitive's number (`Stages::primitive_numbered`).
    Numbered,
    /// `vs_line` for `ps_line` with alpha-antialiased lines (`Stages::antialiased_lines`), into a
    /// viewport of [`LINE_VIEWPORT`] pixels.
    Lines,
    /// `vs_line` for `ps_line` with Direct3D's aliased line rule into a multisampled target
    /// (`LINE_DIAMOND`), drawn through `Stages::run_lines` with the viewport [`ALIASED_VIEWPORT`].
    Aliased,
    /// `vs_line` and `gs_patch`, a geometry shader taking patches of four control points.
    Patched,
    /// As [`Made::Turned`] from Direct3D's last vertex to the first, then turned back to the first
    /// for both, as a front's later draw may ask.
    TurnedBack(&'a str),
}

/// The viewport of the line route's draws, in pixels.
const LINE_VIEWPORT: [f32; 2] = [64.0, 32.0];

/// The aliased line route's viewport: 64 by 32 pixels, its top left corner at (3, 5).
fn aliased_viewport() -> Viewport {
    Viewport {
        x: 3.0f32.to_bits(),
        y: 5.0f32.to_bits(),
        width: 64.0f32.to_bits(),
        height: 32.0f32.to_bits(),
        min_depth: 0,
        max_depth: 1.0f32.to_bits(),
    }
}

/// What a run gave: each stream output buffer's words and the filled words, where declared, and the
/// primitives the final draw draws and its topology, where there is one.
struct Ran {
    /// The workgroups the helper ran.
    workgroups: u64,
    streamed: Option<(Vec<Vec<u32>>, Vec<u32>)>,
    drawn: Option<Vec<Vec<Out>>>,
    topology: Option<Topology>,
}

/// The slow paths the stage helper takes, of those a run's device records.
const HELPER_PATHS: [SlowPath; 9] = [
    SlowPath::GeometryAsCompute,
    SlowPath::StreamOutAsCompute,
    SlowPath::TessellationAsCompute,
    SlowPath::CullDistanceAsGeometry,
    SlowPath::ProvokingRewrite,
    SlowPath::VertexStorageAsCompute,
    SlowPath::PrimitiveIdAsGeometry,
    SlowPath::AntialiasedLinesAsQuads,
    SlowPath::AliasedLinesAsQuads,
];

/// The slow paths the replay route takes.
const REPLAY_PATHS: [SlowPath; 6] = [
    SlowPath::GeometryAsReplay,
    SlowPath::CullDistanceAsGeometry,
    SlowPath::PrimitiveIdAsGeometry,
    SlowPath::AntialiasedLinesAsQuads,
    SlowPath::AliasedLinesAsQuads,
    SlowPath::StreamOutAfterReplay,
];

/// The helper's slow paths `b` has recorded since it was made, in the order of [`HELPER_PATHS`].
fn helper_paths(b: &mut Device) -> Vec<SlowPath> {
    let counts = b.slow_paths().counts;
    HELPER_PATHS
        .into_iter()
        .filter(|&p| counts[p as usize] > 0)
        .collect()
}

/// The vertex shader's key as a front makes it: its inputs pulled, its bases from the helpers.
fn vertex_key() -> VariantKey {
    VariantKey {
        pulled: vec![(0, VertexFormat::Float32x3), (1, VertexFormat::Float32x4)],
        draw_base: DrawBaseSource::Helpers,
        ..Default::default()
    }
}

/// `name`'s program under `key`, its clip distances (if it writes any) linked past its values, as a
/// front links the last stage before the pixel stage.
fn linked(name: &str, key: VariantKey) -> Converted {
    let file = format!("{name}.dxbc");
    let plain = program(&file, &key);
    let clips: u32 = plain
        .reflection
        .outputs
        .iter()
        .filter(|v| v.system == Some(SystemValue::ClipDistance))
        .map(|v| v.mask.count_ones())
        .sum();
    if clips == 0 {
        return plain;
    }
    let location = plain
        .reflection
        .outputs
        .iter()
        .filter(|v| v.system.is_none())
        .map(|v| v.location + 1)
        .max()
        .unwrap_or(0);
    let linked = VariantKey {
        flags: key.flags | VariantFlags::CLIP_DISTANCE,
        linked: LinkedValues {
            location,
            clip_distances: clips as u8,
        },
        ..key
    };
    program(&file, &linked)
}

/// Runs `draw` through the helper made as `made` says, its stream output into buffers of `sizes`
/// filled from `start`; or the helper's refusal.
fn run(
    draw: &Draw,
    made: Made,
    sizes: [Option<u32>; STREAM_BUFFERS],
    start: [u32; STREAM_BUFFERS],
) -> Result<Ran, StageError> {
    let (mut ran, _) = run_each(
        std::slice::from_ref(draw),
        made,
        sizes,
        start,
        STREAM_FILLED_WORDS,
    )?;
    Ok(ran.remove(0))
}

/// `stages` once turned by each of `turns`; or released, where one is refused.
fn turned<B: Gpu>(
    b: &mut B,
    mut stages: Stages<B>,
    turns: &[(ProvokingVertex, ProvokingVertex)],
) -> Result<Stages<B>, StageError> {
    for &(api, drawn) in turns {
        if let Err(e) = stages.provoking(b, api, drawn) {
            stages.destroy(b);
            return Err(e);
        }
    }
    Ok(stages)
}

/// As [`run`], each of `draws` in turn through one helper on one device, with a filled block of
/// `filled_words` words: what each gave, and the helper's slow paths ([`helper_paths`]) after them
/// all; or the first refusal.
fn run_each(
    draws: &[Draw],
    made: Made,
    sizes: [Option<u32>; STREAM_BUFFERS],
    start: [u32; STREAM_BUFFERS],
    filled_words: usize,
) -> Result<(Vec<Ran>, Vec<SlowPath>), StageError> {
    let (mut b, stream) = checked_device();
    let (vs, gs_program, so) = match made {
        Made::Geometry(gs, so) => (
            program("vs_geometry.dxbc", &vertex_key()),
            (!gs.is_empty()).then(|| linked(gs, VariantKey::default())),
            so,
        ),
        Made::Streamed(gs, _, so) => (
            program("vs_geometry.dxbc", &vertex_key()),
            Some(linked(gs, VariantKey::default())),
            Some(so),
        ),
        Made::Turned(gs, ..) | Made::TurnedBack(gs) => (
            program("vs_geometry.dxbc", &vertex_key()),
            Some(linked(gs, VariantKey::default())),
            None,
        ),
        Made::Culled(vs, so) => (linked(vs, vertex_key()), None, so),
        Made::Numbered | Made::Lines | Made::Aliased => {
            (program("vs_line.dxbc", &vertex_key()), None, None)
        }
        Made::Patched => (
            program("vs_line.dxbc", &vertex_key()),
            Some(linked("gs_patch", VariantKey::default())),
            None,
        ),
    };
    let mut own = Own::default();
    let mut stages = own.made(&mut b, |b| {
        let turns: &[(ProvokingVertex, ProvokingVertex)] = match made {
            Made::Turned(_, api, drawn) => &[(api, drawn)],
            Made::Streamed(_, ProvokingVertex::First, _) => &[
                (ProvokingVertex::Last, ProvokingVertex::Last),
                (ProvokingVertex::First, ProvokingVertex::First),
            ],
            Made::Streamed(_, ProvokingVertex::Last, _) => &[
                (ProvokingVertex::First, ProvokingVertex::First),
                (ProvokingVertex::Last, ProvokingVertex::Last),
            ],
            Made::TurnedBack(_) => &[
                (ProvokingVertex::Last, ProvokingVertex::First),
                (ProvokingVertex::First, ProvokingVertex::First),
            ],
            _ => &[],
        };
        let stages = match made {
            Made::Culled(_, so) => Stages::culled(b, &vs, so),
            Made::Lines | Made::Aliased => Stages::antialiased_lines(b, &vs, &pixel_key(made, &vs)),
            Made::Numbered => Stages::primitive_numbered(b, &vs, &pixel_key(made, &vs)),
            _ => Stages::new(b, &vs, gs_program.as_ref(), so),
        };
        turned(b, stages?, turns)
    })?;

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
    let mut each = Vec::new();
    for draw in draws {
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
        let mut start_words = vec![0u32; filled_words];
        start_words[..STREAM_BUFFERS].copy_from_slice(&start);
        let start_bytes: Vec<u8> = start_words.iter().flat_map(|w| w.to_le_bytes()).collect();
        let filled = buffer(&mut b, &start_bytes, usage);
        // The indices from an odd number of half words past the storage binding alignment, the buffer a
        // whole number of words long.
        let index_offset = u64::from(b.caps().limits.min_storage_offset_alignment)
            + index_past_alignment(draw.wide);
        let index_bytes: Option<Vec<u8>> = draw.indexed.as_ref().map(|(indices, _)| {
            let mut bytes = vec![0xee; index_offset as usize];
            for &i in indices {
                match (draw.wide, i) {
                    (true, RESTART) => bytes.extend(u32::MAX.to_le_bytes()),
                    (true, i) => bytes.extend(u32::from(i).to_le_bytes()),
                    (false, i) => bytes.extend(i.to_le_bytes()),
                }
            }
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
        let draw_call = &StageDraw {
            vertex_sets: [Some(&vertex_set), None, None, Some(&vertex_helpers)],
            geometry_sets: [geometry_set.as_ref(), None, None, None],
            index: index_buffer.as_ref().map(|buffer| StageIndex {
                buffer,
                size: index_bytes.as_ref().unwrap().len() as u64,
                offset: index_offset,
                format: if draw.wide {
                    IndexFormat::U32
                } else {
                    IndexFormat::U16
                },
            }),
            topology: draw.topology,
            range,
            stream_output: so.map(|_| StreamTargets {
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
        };
        let before = b.workgroups();
        let last = own.drawn(&mut b, |b| match made {
            Made::Lines => stages.run_antialiased_lines(b, draw_call, LINE_VIEWPORT),
            Made::Aliased => stages.run_lines(b, draw_call, &aliased_viewport()),
            _ => stages.run(b, draw_call),
        });
        let last = match last {
            Ok(last) => last,
            Err(e) => {
                own.released(&mut b, |b| stages.destroy(b));
                return Err(e);
            }
        };
        let workgroups = b.workgroups() - before;
        let streamed = so.map(|_| {
            let words: Vec<Vec<u32>> = targets
                .iter()
                .map(|t| {
                    t.as_ref()
                        .map_or(Vec::new(), |(t, size)| read(&mut b, t, *size))
                })
                .collect();
            (words, read(&mut b, &filled, start_bytes.len() as u64))
        });
        let last_stage = gs_program.as_ref().unwrap_or(&vs);
        let topology = last.as_ref().map(|l| l.topology);
        let drawn = last.map(|last| {
            assert!(last.tessellated.is_none());
            let layout = stages.vertex_layout().expect("a final draw's layout");
            // The front draws it with the helper's vertex program.
            let passthrough = stages.passthrough().expect("a final draw's vertex program");
            draw_final(&mut b, passthrough, &layout, &last);
            let words = final_words(&mut b, &last, &layout);
            decode(
                &words,
                &last,
                &layout,
                &last_stage.reflection,
                last_words(made),
            )
        });
        assert_eq!(b.status(), DeviceStatus::Ok);
        each.push(Ran {
            workgroups,
            streamed,
            drawn,
            topology,
        });
    }
    own.released(&mut b, |b| stages.destroy(b));
    assert_eq!(b.status(), DeviceStatus::Ok);
    let paths = helper_paths(&mut b);
    rules_kept(b, stream);
    Ok((each, paths))
}

/// The pixel program's key as a front makes it for `made` (`Numbered`, `Lines` or `Aliased`) after
/// `vs`: its primitive's number from the stage, or its alpha by the line's coverage, linked past
/// every value either program passes.
fn pixel_key(made: Made, vs: &Converted) -> VariantKey {
    let (ps, flags) = match made {
        Made::Lines => ("ps_line", VariantFlags::LINE_COVERAGE),
        Made::Aliased => ("ps_line", VariantFlags::LINE_DIAMOND),
        _ => ("ps_primitive", VariantFlags::PRIMITIVE_ID_FROM_STAGE),
    };
    let plain = program(&format!("{ps}.dxbc"), &VariantKey::default());
    let location = vs
        .reflection
        .outputs
        .iter()
        .chain(&plain.reflection.inputs)
        .filter(|v| v.system.is_none())
        .map(|v| v.location + 1)
        .max()
        .unwrap_or(0);
    VariantKey {
        flags,
        linked: LinkedValues {
            location,
            clip_distances: 0,
        },
        ..Default::default()
    }
}

/// Words of the slot after every other a final draw's records hold: the primitive's number, or a
/// line's coverage values (its distance across, its distance along, its length).
fn last_words(made: Made) -> usize {
    match made {
        Made::Numbered => 1,
        Made::Lines => 3,
        _ => 0,
    }
}

/// The route a draw takes: the stage helper (compute, on WebGPU), or the replay route a front takes
/// on a back end without compute (`GeometryReplay`: the stages captured as transform feedback), run
/// on the recording back end ([`replay_each`]).
#[derive(Clone, Copy, Debug)]
enum Route {
    Helper,
    Replay,
}

/// [`run`] through `route`.
fn run_on(
    route: Route,
    draw: &Draw,
    made: Made,
    sizes: [Option<u32>; STREAM_BUFFERS],
    start: [u32; STREAM_BUFFERS],
) -> Result<Ran, StageError> {
    match route {
        Route::Helper => run(draw, made, sizes, start),
        Route::Replay => {
            let one = std::slice::from_ref(draw);
            replay_each(one, made, (sizes, start), STREAM_FILLED_WORDS, None)
                .map(|mut r| r.remove(0))
        }
    }
}

/// The vertex buffer's layout as a front declares it for a draw reading vertices as drawn: the
/// position (three floats) at location 0, the colour (four) at location 1, [`VERTEX_BYTES`] a vertex.
fn drawn_layout() -> VertexLayoutDesc {
    let mut layout = VertexLayoutDesc {
        streams: [None; wcontainers_gpu::MAX_VERTEX_STREAMS],
        attributes: [None; wcontainers_gpu::MAX_VERTEX_STREAMS],
    };
    layout.streams[0] = Some(VertexStream {
        stride: VERTEX_BYTES,
        step: StepMode::Vertex,
    });
    for (location, offset, format) in [
        (0, 0, VertexFormat::Float32x3),
        (1, POSITION_BYTES, VertexFormat::Float32x4),
    ] {
        layout.attributes[location as usize] = Some(VertexAttribute {
            location,
            stream: 0,
            offset,
            format,
        });
    }
    layout
}

/// As [`run_each`], each of `draws` in turn through one replay route (`GeometryReplay`) made as
/// `made` says (`Geometry`, `Culled` without stream output, `Numbered`, `Lines` or `Aliased`), as a
/// front on a back end without compute draws it: the vertex shader's inputs as drawn, its bases from
/// its helper block. It runs on the recording back end, which checks every rule of the interface as
/// each call comes (among them that each buffer is used only as the usage it was made with allows),
/// and must find none broken. The filled block is `filled_words` words; `widest`, where given, is
/// the back end's widest texture. What each draw gave; or the first refusal.
fn replay_each(
    draws: &[Draw],
    made: Made,
    (sizes, start): ([Option<u32>; STREAM_BUFFERS], [u32; STREAM_BUFFERS]),
    filled_words: usize,
    widest: Option<u32>,
) -> Result<Vec<Ran>, StageError> {
    let recorder = |caps| {
        <Traced<Recorder> as StandaloneGpu>::new(TracedConfig {
            inner: RecorderConfig { caps },
            file: None,
        })
        .expect("a recording back end")
    };
    let mut b = recorder(None);
    if let Some(widest) = widest {
        let mut caps = b.caps().clone();
        caps.limits.max_texture_2d = widest;
        b = recorder(Some(caps));
    }
    let key = VariantKey {
        draw_base: DrawBaseSource::Helpers,
        ..Default::default()
    };
    let replayed = VariantKey {
        flags: VariantFlags::GEOMETRY_REPLAY,
        ..Default::default()
    };
    let (vs, gs_program, so) = match made {
        Made::Geometry(gs, so) => (
            program("vs_geometry.dxbc", &key),
            (!gs.is_empty()).then(|| linked(gs, replayed)),
            so,
        ),
        Made::Culled(vs, None) => (linked(vs, key), None, None),
        Made::Numbered | Made::Lines | Made::Aliased => (program("vs_line.dxbc", &key), None, None),
        _ => unreachable!("no replay route of this test is made so"),
    };
    let mut own = Own::default();
    let mut replay = own.made(&mut b, |b| match (made, &gs_program, so) {
        (Made::Geometry(..), Some(gs), so) => GeometryReplay::new(b, &vs, gs, so),
        (Made::Geometry(..), None, Some(so)) => GeometryReplay::streamed(b, &vs, so),
        (Made::Culled(..), ..) => GeometryReplay::culled(b, &vs),
        (Made::Lines | Made::Aliased, ..) => {
            GeometryReplay::antialiased_lines(b, &vs, &pixel_key(made, &vs))
        }
        (Made::Numbered, ..) => GeometryReplay::primitive_numbered(b, &vs, &pixel_key(made, &vs)),
        _ => unreachable!("a vertex shader alone is replayed for its stream output"),
    })?;
    let vertices = vertex_bytes();
    let vertex_buffer = buffer(&mut b, &vertices, BufferUsage::VERTEX);
    let vertex_layout = b.create_vertex_layout(&drawn_layout()).unwrap();
    let mut each = Vec::new();
    for draw in draws {
        let base = match &draw.indexed {
            Some((_, base)) => *base,
            None => draw.first as i32,
        };
        let mut helpers = vec![0u8; vs.reflection.helper_size as usize];
        for h in &vs.reflection.helpers {
            assert!(matches!(h.value, HelperValue::DrawBase), "{h:?}");
            let at = h.offset as usize;
            for (i, w) in [base as u32, draw.first_instance].iter().enumerate() {
                helpers[at + 4 * i..at + 4 * i + 4].copy_from_slice(&w.to_le_bytes());
            }
        }
        let helper_buffer = buffer(&mut b, &helpers, BufferUsage::UNIFORM);
        let vertex_helpers = b
            .create_binding_set(&[BindingEntry {
                binding: ShaderStage::Vertex.helper_binding(),
                stages: StageSet::VERTEX,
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
                        stages: StageSet::VERTEX,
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
        // Stream output is written on the host: the buffers and the filled block written and read.
        let usage = BufferUsage::COPY_DST;
        let targets: Vec<_> = sizes
            .iter()
            .map(|s| s.map(|s| (buffer(&mut b, &vec![0xcd; s as usize], usage), u64::from(s))))
            .collect();
        let mut start_words = vec![0u32; filled_words];
        start_words[..STREAM_BUFFERS].copy_from_slice(&start);
        let start_bytes: Vec<u8> = start_words.iter().flat_map(|w| w.to_le_bytes()).collect();
        let filled = buffer(&mut b, &start_bytes, usage);
        // The indices from the same offset as the helper's, which an index binding takes too.
        let index_offset = u64::from(b.caps().limits.min_storage_offset_alignment)
            + index_past_alignment(draw.wide);
        let index_bytes: Option<Vec<u8>> = draw.indexed.as_ref().map(|(indices, _)| {
            let mut bytes = vec![0xee; index_offset as usize];
            for &i in indices {
                match (draw.wide, i) {
                    (true, RESTART) => bytes.extend(u32::MAX.to_le_bytes()),
                    (true, i) => bytes.extend(u32::from(i).to_le_bytes()),
                    (false, i) => bytes.extend(i.to_le_bytes()),
                }
            }
            bytes.resize(bytes.len().next_multiple_of(4), 0xee);
            bytes
        });
        // The route reads an indexed strip's indices back.
        let index_buffer = index_bytes
            .as_ref()
            .map(|bytes| buffer(&mut b, bytes, BufferUsage::INDEX | BufferUsage::COPY_SRC));
        let range = || match &draw.indexed {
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
        let vertex_buffers = [Some(VertexBinding {
            buffer: &vertex_buffer,
            offset: 0,
        })];
        let replay_draw = || ReplayDraw {
            vertex_sets: [None, None, None, Some(&vertex_helpers)],
            vertex_layout: &vertex_layout,
            vertex_buffers: &vertex_buffers,
            index: index_buffer.as_ref().map(|buffer| IndexBinding {
                buffer,
                offset: index_offset,
                format: if draw.wide {
                    IndexFormat::U32
                } else {
                    IndexFormat::U16
                },
            }),
            immediates: &[],
            geometry_sets: [geometry_set.as_ref(), None, None, None],
            topology: draw.topology,
            range: range(),
            stream_output: so.map(|_| StreamTargets {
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
        };
        let last = own.drawn(&mut b, |b| match made {
            Made::Lines => replay.run_antialiased_lines(b, replay_draw(), LINE_VIEWPORT),
            Made::Aliased => replay.run_lines(b, replay_draw(), &aliased_viewport()),
            _ => replay.run(b, replay_draw()),
        });
        let last = match last {
            Ok(last) => last,
            Err(e) => {
                own.released(&mut b, |b| replay.destroy(b));
                return Err(e);
            }
        };
        let streamed = so.map(|_| {
            let words: Vec<Vec<u32>> = targets
                .iter()
                .map(|t| {
                    t.as_ref()
                        .map_or(Vec::new(), |(t, size)| read(&mut b, t, *size))
                })
                .collect();
            (words, read(&mut b, &filled, start_bytes.len() as u64))
        });
        let last_stage = gs_program.as_ref().unwrap_or(&vs);
        let topology = last.as_ref().map(|l| l.topology);
        let drawn = last.map(|last| {
            let layout = replay.vertex_layout();
            let words = probed(&mut b, &last, &layout);
            decode(
                &words,
                &last,
                &layout,
                &last_stage.reflection,
                last_words(made),
            )
        });
        assert_eq!(b.inner().violations(), Vec::<String>::new());
        each.push(Ran {
            workgroups: 0,
            streamed,
            drawn,
            topology,
        });
    }
    own.released(&mut b, |b| replay.destroy(b));
    assert_eq!(b.inner().violations(), Vec::<String>::new());
    assert_eq!(b.status(), DeviceStatus::Ok);
    // Each route records what it does in place of the draw, and writing stream output on the host.
    let counts = b.slow_paths().counts;
    let taken: Vec<SlowPath> = REPLAY_PATHS
        .into_iter()
        .filter(|&p| counts[p as usize] > 0)
        .collect();
    let mut want = match made {
        Made::Geometry(..) if gs_program.is_none() => Vec::new(),
        Made::Geometry(..) => vec![SlowPath::GeometryAsReplay],
        Made::Culled(..) => vec![SlowPath::CullDistanceAsGeometry],
        Made::Numbered => vec![SlowPath::PrimitiveIdAsGeometry],
        Made::Lines => vec![SlowPath::AntialiasedLinesAsQuads],
        _ => vec![SlowPath::AliasedLinesAsQuads],
    };
    want.extend(so.map(|_| SlowPath::StreamOutAfterReplay));
    if each.iter().all(|r| r.drawn.is_none()) {
        want.clear();
    }
    assert_eq!(taken, want, "the slow paths of the replay");
    Ok(each)
}

/// The words of `last`'s records as a front's draw reads them through `layout` (each attribute a
/// `Uint32x4`, as a final draw's records are): each vertex captured by a vertex program passing every
/// attribute on unchanged, read back, and laid out at its attributes' places in records of the
/// layout's stride (a word no attribute covers is 0).
fn probed<B: Gpu>(b: &mut B, last: &FinalDraw<B>, layout: &VertexLayoutDesc) -> Vec<u32> {
    use wcontainers_gpu::draw::DrawCall;
    use wcontainers_gpu::shader::{Program, ShaderModule};
    assert_eq!(
        last.index_offset, None,
        "a replay's final draw is not indexed"
    );
    let attributes: Vec<VertexAttribute> = layout.attributes.iter().flatten().copied().collect();
    for (i, a) in attributes.iter().enumerate() {
        assert_eq!((a.location, a.format), (i as u32, VertexFormat::Uint32x4));
    }
    let slots = attributes.len();
    let names: Vec<String> = (0..slots).map(|i| format!("s{i}")).collect();
    let fields: String = names
        .iter()
        .enumerate()
        .map(|(i, n)| format!("@location({i}) @interpolate(flat) {n}: vec4<u32>, "))
        .collect();
    let inputs: Vec<String> = names
        .iter()
        .enumerate()
        .map(|(i, n)| format!("@location({i}) {n}: vec4<u32>"))
        .collect();
    let source = format!(
        "struct Out {{ @builtin(position) p: vec4<f32>, {fields} }}\n\
         @vertex fn probe({}) -> Out {{ return Out(vec4<f32>(0.0), {}); }}",
        inputs.join(", "),
        names.join(", ")
    );
    let module = ShaderModule::from_wgsl(&source, "probe", ShaderStage::Vertex).unwrap();
    let vertex = b.create_shader(&module).unwrap();
    let program = b
        .create_program(&Program::Render {
            vertex: &vertex,
            fragment: None,
        })
        .unwrap();
    let vertex_layout = b.create_vertex_layout(layout).unwrap();
    let (blend, depth_stencil, raster) = draw_states(b);
    let size = u64::from(last.count) * slots as u64 * 16;
    let target = b
        .create_buffer(&BufferDesc {
            size,
            usage: BufferUsage::CAPTURE | BufferUsage::COPY_SRC,
            intent: MapIntent::Rarely,
        })
        .unwrap();
    b.capture_vertices(
        &DrawCall {
            program: &program,
            blend: &blend,
            depth_stencil: &depth_stencil,
            raster: &raster,
            vertex_layout: &vertex_layout,
            bindings: [None; 4],
            vertex_buffers: &[Some(VertexBinding {
                buffer: &last.buffer,
                offset: 0,
            })],
            index: None,
            topology: Topology::PointList,
            restart: false,
            // Nothing is drawn; one texel fits the narrowest back end a test makes.
            viewports: &[Viewport {
                x: 0,
                y: 0,
                width: 1.0f32.to_bits(),
                height: 1.0f32.to_bits(),
                min_depth: 0,
                max_depth: 1.0f32.to_bits(),
            }],
            scissors: &[],
            blend_constant: [0; 4],
            stencil_reference: [0; 2],
            immediates: &[],
            range: DrawRange::Vertices {
                first: 0,
                count: last.count,
                first_instance: 0,
                instances: 1,
            },
        },
        &[BufferRange {
            buffer: &target,
            offset: 0,
            size,
        }],
        false,
    )
    .expect("the records captured");
    let captured = read(b, &target, size);
    let stride = layout.streams[0].expect("stream 0").stride as usize / 4;
    let mut words = vec![0; last.count as usize * stride];
    for (v, record) in captured.chunks_exact(4 * slots).enumerate() {
        for (a, slot) in attributes.iter().zip(record.as_chunks::<4>().0) {
            let at = v * stride + a.offset as usize / 4;
            words[at..at + 4].copy_from_slice(slot);
        }
    }
    words
}

/// Where a record holds an output of the drawn stream: after the position, a slot for each location the stage writes
/// values at in any stream, in order of location; the output's first component in its slot.
fn output_at(
    layout: &VertexLayoutDesc,
    reflection: &Reflection,
    semantic: &str,
) -> Option<(usize, usize)> {
    let mut locations: Vec<u32> = reflection
        .outputs
        .iter()
        .filter(|v| v.system.is_none())
        .map(|v| v.location)
        .collect();
    locations.sort_unstable();
    locations.dedup();
    let v = reflection
        .outputs
        .iter()
        .find(|v| v.semantic == semantic && v.semantic_index == 0 && v.stream == 0)?;
    let slot = 1 + locations.iter().position(|&l| l == v.location)?;
    let attribute = layout.attributes[slot].expect("an attribute per slot");
    Some((attribute.offset as usize / 4, usize::from(v.component)))
}

/// The words of `last`'s buffer up to the end of what it draws, read back.
fn final_words<B: Gpu>(b: &mut B, last: &FinalDraw<B>, layout: &VertexLayoutDesc) -> Vec<u32> {
    let stride = layout.streams[0].expect("stream 0").stride;
    let end = match last.index_offset {
        Some(at) => at + 4 * u64::from(last.count),
        None => u64::from(last.count) * u64::from(stride),
    };
    read(b, &last.buffer, end)
}

/// The primitives `last` draws, from `words`, its buffer's words: its records by the layout (the
/// position first, then each location), listed by its indices where it has them (a restart index
/// ending a strip) and by its topology, less those lying wholly outside one plane of the clip
/// volume, which draw nothing.
fn decode<B: Gpu>(
    words: &[u32],
    last: &FinalDraw<B>,
    layout: &VertexLayoutDesc,
    reflection: &Reflection,
    last_words: usize,
) -> Vec<Vec<Out>> {
    let stride = layout.streams[0].expect("stream 0").stride as usize / 4;
    // The four numbers, or `vs_line`'s vertex number and `last_words` words of the slot after every
    // other.
    let ids = output_at(layout, reflection, "TEXCOORD").or(output_at(layout, reflection, "ID"));
    let number = (last_words > 0).then(|| {
        let last = layout.attributes.iter().flatten().last().expect("a slot");
        last.offset as usize / 4
    });
    let colour = output_at(layout, reflection, "COLOR");
    let places: Vec<Option<usize>> = match last.index_offset {
        Some(at) => words[at as usize / 4..]
            .iter()
            .map(|&i| (i != u32::MAX).then_some(i as usize))
            .collect(),
        None => (0..last.count as usize).map(Some).collect(),
    };
    let vertex = |r: usize| {
        let record = &words[r * stride..(r + 1) * stride];
        let numbers = |at: Option<(usize, usize)>, n: usize| -> [u32; 4] {
            std::array::from_fn(|k| match at {
                Some((slot, first)) if k < n => record[slot + first + k],
                _ => 0,
            })
        };
        Out {
            position: std::array::from_fn(|k| f32::from_bits(record[k])),
            colour: numbers(colour, 4).map(f32::from_bits),
            ids: match number {
                Some(at) => [
                    record[ids.expect("ID").0 + ids.expect("ID").1],
                    record[at],
                    if last_words > 1 { record[at + 1] } else { 0 },
                    if last_words > 2 { record[at + 2] } else { 0 },
                ],
                None => numbers(ids, 4),
            },
        }
    };
    let (per, strips) = match last.topology {
        Topology::PointList => (1, false),
        Topology::LineList => (2, false),
        Topology::LineStrip => (2, true),
        Topology::TriangleList => (3, false),
        Topology::TriangleStrip => (3, true),
        t => unreachable!("{t:?}"),
    };
    let primitives: Vec<Vec<Out>> = match strips {
        false => places
            .chunks_exact(per)
            .map(|c| {
                c.iter()
                    .map(|p| vertex(p.expect("no restart in a list")))
                    .collect()
            })
            .collect(),
        true => places
            .split(Option::is_none)
            .flat_map(|run| {
                let run: Vec<Out> = run.iter().flatten().map(|&r| vertex(r)).collect();
                listed(&run, per)
            })
            .collect(),
    };
    primitives
        .into_iter()
        .filter(|p| !clipped_away(p))
        .collect()
}

/// Whether every vertex of a primitive lies outside one plane of Direct3D's clip volume (-w <= x, y
/// <= w, 0 <= z <= w): it draws nothing.
fn clipped_away(primitive: &[Out]) -> bool {
    let outside = |plane: fn(&[f32; 4]) -> bool| primitive.iter().all(|v| plane(&v.position));
    outside(|p| p[0] < -p[3])
        || outside(|p| p[0] > p[3])
        || outside(|p| p[1] < -p[3])
        || outside(|p| p[1] > p[3])
        || outside(|p| p[2] < 0.0)
        || outside(|p| p[2] > p[3])
}

/// Floats a shader computes in more than one rounding step may differ from the model's by this.
const ROUNDING: f32 = 1e-6;

/// Whether two values agree: their numbers exactly, their floats to within rounding.
fn alike(a: &Out, b: &Out, ids: usize) -> bool {
    let near = |x: &[f32; 4], y: &[f32; 4]| x.iter().zip(y).all(|(x, y)| (x - y).abs() <= ROUNDING);
    near(&a.position, &b.position) && near(&a.colour, &b.colour) && a.ids[..ids] == b.ids[..ids]
}

/// Compares the primitives a final draw draws with the model's, in order.
fn compare_drawn(name: &str, want: &[Vec<Out>], got: &[Vec<Out>], ids: usize) {
    assert_eq!(want.len(), got.len(), "{name}: primitives drawn");
    for (i, (w, g)) in want.iter().zip(got).enumerate() {
        assert!(
            w.len() == g.len() && w.iter().zip(g).all(|(w, g)| alike(w, g, ids)),
            "{name}: primitive {i}: {w:?}, drawn {g:?}"
        );
    }
}

/// Runs a case through a geometry shader (or none) with `so` declared and compares every word of
/// every buffer and the filled words with the model's, and the primitives the final draw draws, if
/// there is one, with those the model makes.
fn check(
    name: &str,
    draw: &Draw,
    gs: &str,
    so: &StreamOutput,
    sizes: [Option<u32>; STREAM_BUFFERS],
    start: [u32; STREAM_BUFFERS],
) {
    check_on(Route::Helper, name, draw, gs, so, sizes, start);
}

/// [`check`] through `route`. The replay route draws a vertex shader alone from its capture, each
/// primitive the draw makes.
fn check_on(
    route: Route,
    name: &str,
    draw: &Draw,
    gs: &str,
    so: &StreamOutput,
    sizes: [Option<u32>; STREAM_BUFFERS],
    start: [u32; STREAM_BUFFERS],
) {
    let name = &format!("{route:?} {name}");
    let (want, want_filled) = streamed(draw, gs, so, sizes, start);
    let ran = run_on(route, draw, Made::Geometry(gs, Some(so)), sizes, start)
        .unwrap_or_else(|e| panic!("{name}: {e}"));
    let (got, got_filled) = ran.streamed.expect("stream output");
    assert_eq!(got_filled, want_filled, "{name}: filled words");
    compare_words(name, &want, &got);
    match (gs.is_empty(), route, ran.drawn) {
        (true, Route::Helper, drawn) => assert!(
            drawn.is_none(),
            "{name}: a vertex shader alone is drawn by the front"
        ),
        (_, _, drawn) => compare_drawn(name, &made(draw, gs), &drawn.expect("a final draw"), 4),
    }
}

/// Each buffer the draw `name` wrote holds the words wanted.
fn compare_words(name: &str, want: &[Vec<Word>], got: &[Vec<u32>]) {
    for (b, (want, got)) in want.iter().zip(got).enumerate() {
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

/// Stream output takes an odd triangle of a geometry shader's strip with its last two vertices exchanged where its first provokes
/// (Direct3D's order), and with its first two where its last does (table 11.2 of OpenGL 4.6); a line as it is.
#[test]
fn a_streamed_strips_odd_triangles_are_turned_about_the_vertex_that_provokes() {
    let so = declaration();
    for (gs, draw) in [
        ("gs_cut", listed_draw(InputTopology::TriangleList, 0, 9, 2)),
        ("gs_quads", listed_draw(InputTopology::PointList, 1, 5, 1)),
        ("gs_lines", listed_draw(InputTopology::LineStrip, 0, 5, 2)),
    ] {
        for api in [ProvokingVertex::First, ProvokingVertex::Last] {
            let name = format!("{gs} {api:?} {draw:?}");
            let mut primitives = Vec::new();
            for instance in 0..draw.instances {
                for (primitive, input) in assemble(&draw, instance).iter().enumerate() {
                    for g in 0..gs_instances(gs) {
                        for s in emit(gs, input, primitive as u32, g) {
                            let mut of = listed(&s, output_vertices(gs));
                            if (api, output_vertices(gs)) == (ProvokingVertex::Last, 3) {
                                for (i, w) in s.windows(3).enumerate().skip(1).step_by(2) {
                                    of[i] = vec![w[1], w[0], w[2]];
                                }
                            }
                            primitives.extend(of);
                        }
                    }
                }
            }
            let (want, want_filled) = streamed_of(primitives, &so, SIZES, START);
            let ran = run(&draw, Made::Streamed(gs, api, &so), SIZES, START)
                .unwrap_or_else(|e| panic!("{name}: {e}"));
            let (got, got_filled) = ran.streamed.expect("stream output");
            assert_eq!(got_filled, want_filled, "{name}: filled words");
            compare_words(&name, &want, &got);
        }
    }
}

/// Runs a case through a geometry shader with no stream output and compares the primitives drawn
/// with the model's.
fn check_drawn(name: &str, draw: &Draw, gs: &str) {
    check_drawn_on(Route::Helper, name, draw, gs);
}

/// [`check_drawn`] through `route`.
fn check_drawn_on(route: Route, name: &str, draw: &Draw, gs: &str) {
    let name = &format!("{route:?} {name}");
    let ran = run_on(route, draw, Made::Geometry(gs, None), SIZES, START)
        .unwrap_or_else(|e| panic!("{name}: {e}"));
    assert!(ran.streamed.is_none());
    compare_drawn(name, &made(draw, gs), &ran.drawn.expect("a final draw"), 4);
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
        wide: false,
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
        wide: false,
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
        for route in [Route::Helper, Route::Replay] {
            assert_eq!(
                run_on(route, &draw, Made::Geometry(gs, Some(&so)), SIZES, START).map(|_| ()),
                Err(StageError::TopologyMismatch),
                "{route:?} {gs} {topology:?}"
            );
        }
    }
    // Without a geometry shader, patches reach no stage that takes them.
    let draw = listed_draw(InputTopology::PatchList(3), 0, 12, 1);
    assert_eq!(
        run(&draw, Made::Geometry("", Some(&so)), SIZES, START).map(|_| ()),
        Err(StageError::TopologyMismatch)
    );
}

#[test]
fn geometry_shaders_draw_the_primitives_direct3d_lists_of_them() {
    let cases: Vec<(&str, Draw)> = vec![
        ("gs_quads", listed_draw(InputTopology::PointList, 3, 7, 2)),
        ("gs_points", listed_draw(InputTopology::PointList, 0, 12, 2)),
        ("gs_cut", listed_draw(InputTopology::TriangleList, 3, 9, 2)),
        ("gs_cut", listed_draw(InputTopology::TriangleStrip, 2, 8, 2)),
        (
            "gs_instances",
            listed_draw(InputTopology::TriangleList, 0, 6, 2),
        ),
        // Thirty triangles of three geometry instances each: more runs than one workgroup takes.
        (
            "gs_instances",
            listed_draw(InputTopology::TriangleStrip, 0, VERTICES, 1),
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
        (
            "gs_cut",
            Draw {
                indexed: Some((indices(3, 12, 3, &[5]), 3)),
                ..listed_draw(InputTopology::TriangleStrip, 3, 12, 2)
            },
        ),
        (
            "gs_quads",
            Draw {
                indexed: Some((indices(1, 9, -2, &[]), -2)),
                ..listed_draw(InputTopology::PointList, 1, 9, 2)
            },
        ),
    ];
    for (gs, draw) in &cases {
        check_drawn(&format!("{gs} {draw:?}"), draw, gs);
    }
}

/// `vs_cull` of the vertex at `place` of the draw in API instance `instance`: `vs_geometry`'s values
/// with four numbers (vertex, instance, 0, 0), and its three cull distances, from the vertex's own
/// position: wholly left of x = -0.3, wholly above y = 0.2, or of even vertex numbers alone.
fn shade_culled(draw: &Draw, place: u32, instance: u32) -> Option<(Out, [f32; 3])> {
    let out = shade(draw, place, instance)?;
    let element = match &draw.indexed {
        Some((indices, base)) => {
            (i64::from(indices[(draw.first + place) as usize]) + i64::from(*base)) as u32
        }
        None => draw.first + place,
    };
    let (p, _) = vertex(element);
    let id = out.ids[0];
    let cull = [p[0] + 0.3, 0.2 - p[1], if id & 1 != 0 { 1.0 } else { -1.0 }];
    Some((out, cull))
}

/// The primitives Direct3D draws of a draw through `vs_cull`: each it assembles, less those all of
/// whose vertices are below zero on one cull distance.
fn culled(draw: &Draw) -> Vec<Vec<Out>> {
    let mut out = Vec::new();
    for instance in 0..draw.instances {
        let shaded: Vec<Option<(Out, [f32; 3])>> = (0..draw.count)
            .map(|p| shade_culled(draw, p, instance))
            .collect();
        let n = per_primitive(draw.topology);
        let primitives: Vec<Vec<(Out, [f32; 3])>> = match strip(draw.topology) {
            false => shaded
                .chunks_exact(n)
                .map(|c| c.iter().map(|v| v.expect("no restart in a list")).collect())
                .collect(),
            true => shaded
                .split(Option::is_none)
                .flat_map(|run| {
                    let run: Vec<(Out, [f32; 3])> = run.iter().flatten().copied().collect();
                    strip_primitives(draw.topology, run.len())
                        .into_iter()
                        .map(move |places| places.iter().map(|&k| run[k]).collect::<Vec<_>>())
                })
                .collect(),
        };
        out.extend(
            primitives
                .into_iter()
                .filter(|p| !(0..3).any(|k| p.iter().all(|(_, cull)| cull[k] < 0.0)))
                .map(|p| p.into_iter().map(|(v, _)| v).collect()),
        );
    }
    out
}

#[test]
fn cull_distances_drop_the_primitives_direct3d_drops() {
    let cases = [
        listed_draw(InputTopology::TriangleList, 3, 24, 2),
        listed_draw(InputTopology::TriangleStrip, 1, 14, 2),
        listed_draw(InputTopology::LineList, 0, 16, 1),
        listed_draw(InputTopology::LineStrip, 2, 9, 2),
        listed_draw(InputTopology::PointList, 1, 20, 2),
        Draw {
            indexed: Some((indices(2, 15, 4, &[6]), 4)),
            ..listed_draw(InputTopology::TriangleStrip, 2, 15, 2)
        },
        Draw {
            indexed: Some((indices(0, 18, -1, &[]), -1)),
            ..listed_draw(InputTopology::TriangleList, 0, 18, 1)
        },
    ];
    for draw in &cases {
        let name = format!("vs_cull {draw:?}");
        let (mut ran, paths) = run_each(
            std::slice::from_ref(draw),
            Made::Culled("vs_cull", None),
            SIZES,
            START,
            STREAM_FILLED_WORDS,
        )
        .unwrap_or_else(|e| panic!("{name}: {e}"));
        let ran = ran.remove(0);
        compare_drawn(&name, &culled(draw), &ran.drawn.expect("a final draw"), 4);
        assert_eq!(paths, [SlowPath::CullDistanceAsGeometry], "{name}");
        let ran = run_on(
            Route::Replay,
            draw,
            Made::Culled("vs_cull", None),
            SIZES,
            START,
        )
        .unwrap_or_else(|e| panic!("replayed {name}: {e}"));
        compare_drawn(
            &format!("replayed {name}"),
            &culled(draw),
            &ran.drawn.expect("a final draw"),
            4,
        );
    }
}

/// Two vertex shaders whose records hold their distances at unlike places, one after the other and the first again, each drop the
/// primitives its own distances say.
#[test]
fn distances_are_read_where_each_shader_keeps_them() {
    let draw = listed_draw(InputTopology::TriangleList, 3, 24, 2);
    for vs in ["vs_cull", "vs_cull_read", "vs_cull"] {
        let made = Made::Culled(vs, None);
        let ran = run(&draw, made, SIZES, START).unwrap_or_else(|e| panic!("{vs}: {e}"));
        let mut want = culled(&draw);
        if vs == "vs_cull_read" {
            // It gives no colour.
            for vertex in want.iter_mut().flatten() {
                vertex.colour = [0.0; 4];
            }
        }
        compare_drawn(vs, &want, &ran.drawn.expect("a final draw"), 4);
    }
}

#[test]
fn each_draw_through_one_helper_reads_its_own_indices_and_has_room() {
    // An indexed strip is first listed; a later draw through the same helper reads its own indices
    // (or none), and a larger one has room for all it makes.
    let draws = [
        Draw {
            indexed: Some((indices(1, 13, 2, &[6]), 2)),
            ..listed_draw(InputTopology::TriangleStrip, 1, 13, 2)
        },
        Draw {
            indexed: Some((indices(0, 18, -1, &[]), -1)),
            ..listed_draw(InputTopology::TriangleList, 0, 18, 1)
        },
        listed_draw(InputTopology::TriangleStrip, 0, VERTICES, 2),
    ];
    let (ran, paths) = run_each(
        &draws,
        Made::Geometry("gs_cut", None),
        SIZES,
        START,
        STREAM_FILLED_WORDS,
    )
    .unwrap();
    for (draw, ran) in draws.iter().zip(ran) {
        let name = format!("gs_cut {draw:?}");
        compare_drawn(
            &name,
            &made(draw, "gs_cut"),
            &ran.drawn.expect("a final draw"),
            4,
        );
    }
    assert_eq!(paths, [SlowPath::GeometryAsCompute]);
}

/// The replay route keeps its records texture while it holds every record of a draw (three slots a
/// vertex of `vs_geometry`: its position and two locations) and makes a larger one when not: draws
/// of 1 to 13 points in turn through one replay each draw the quads `gs_quads` makes of all their
/// points, whatever room the draws before them left.
#[test]
fn each_draw_through_one_replay_has_room_for_all_its_records() {
    let draws: Vec<Draw> = (1..=13)
        .map(|n| listed_draw(InputTopology::PointList, 0, n, 1))
        .collect();
    let made_as = Made::Geometry("gs_quads", None);
    let ran = replay_each(&draws, made_as, (SIZES, START), STREAM_FILLED_WORDS, None)
        .unwrap_or_else(|e| panic!("gs_quads: {e}"));
    for (draw, ran) in draws.iter().zip(ran) {
        let name = format!("gs_quads {draw:?}");
        compare_drawn(
            &name,
            &made(draw, "gs_quads"),
            &ran.drawn.expect("a final draw"),
            4,
        );
    }
}

/// The records texture is at most the back end's widest texture on each side, its rows that wide:
/// with textures at most 4 texels wide, 5 points (15 record slots, 4 rows of 4) are drawn in full,
/// and 6 (18 slots, 5 rows) are refused as out of memory.
#[test]
fn the_records_of_a_replay_fill_rows_up_to_the_widest_texture() {
    let replayed = |points| {
        let draw = listed_draw(InputTopology::PointList, 0, points, 1);
        let one = std::slice::from_ref(&draw);
        let made_as = Made::Geometry("gs_quads", None);
        replay_each(one, made_as, (SIZES, START), STREAM_FILLED_WORDS, Some(4))
            .map(|mut r| (draw.clone(), r.remove(0)))
    };
    let (draw, ran) = replayed(5).unwrap_or_else(|e| panic!("5 points: {e}"));
    compare_drawn(
        "gs_quads 5 points in rows of 4",
        &made(&draw, "gs_quads"),
        &ran.drawn.expect("a final draw"),
        4,
    );
    assert_eq!(
        replayed(6).map(|_| ()),
        Err(StageError::from(
            wcontainers_gpu::error::GpuError::OutOfMemory
        ))
    );
}

#[test]
fn adjacency_without_a_geometry_shader_is_refused_by_name() {
    let so = declaration();
    for topology in [
        InputTopology::LineListAdjacency,
        InputTopology::LineStripAdjacency,
        InputTopology::TriangleListAdjacency,
        InputTopology::TriangleStripAdjacency,
    ] {
        let draw = listed_draw(topology, 0, 12, 1);
        for route in [Route::Helper, Route::Replay] {
            for (made, name) in [
                (Made::Geometry("", Some(&so)), "StreamOutputAdjacency"),
                (Made::Culled("vs_cull", None), "CullDistanceAdjacency"),
            ] {
                assert_eq!(
                    run_on(route, &draw, made, SIZES, START).map(|_| ()),
                    Err(StageError::Unsupported(name)),
                    "{route:?} {topology:?}"
                );
            }
        }
    }
}

#[test]
fn a_draw_of_no_whole_primitive_or_no_instance_makes_nothing() {
    let so = declaration();
    for (gs, draw) in [
        ("gs_cut", listed_draw(InputTopology::TriangleList, 0, 2, 1)),
        ("gs_cut", listed_draw(InputTopology::TriangleStrip, 0, 2, 1)),
        ("gs_cut", listed_draw(InputTopology::TriangleList, 0, 9, 0)),
        (
            "gs_adjacent",
            listed_draw(InputTopology::TriangleStripAdjacency, 0, 5, 1),
        ),
        ("gs_lines", listed_draw(InputTopology::LineStrip, 0, 1, 1)),
    ] {
        let name = format!("{gs} {draw:?}");
        let ran = run(&draw, Made::Geometry(gs, Some(&so)), SIZES, START)
            .unwrap_or_else(|e| panic!("{name}: {e}"));
        assert!(ran.drawn.is_none(), "{name}");
        let (words, filled) = ran.streamed.expect("stream output");
        // Nothing written: the buffers keep their pattern and the filled words their start.
        let mut start = vec![0; STREAM_FILLED_WORDS];
        start[..STREAM_BUFFERS].copy_from_slice(&START);
        assert_eq!(filled, start, "{name}");
        assert!(words.iter().flatten().all(|&w| w == UNWRITTEN), "{name}");
    }
}

#[test]
fn the_replay_route_streams_out_and_draws_what_direct3d_lists() {
    // As the helper's cases, on the replay route a front takes without compute; it refuses strips
    // with adjacency by name, whose own test follows.
    let so = declaration();
    let indexed = |topology, first, count, base, cuts: &[u32], instances, wide| Draw {
        indexed: Some((indices(first, count, base, cuts), base)),
        wide,
        ..listed_draw(topology, first, count, instances)
    };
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
            "gs_line_adjacent",
            listed_draw(InputTopology::LineListAdjacency, 1, 8, 1),
        ),
        (
            "gs_numbered",
            listed_draw(InputTopology::TriangleStrip, 1, 6, 2),
        ),
        (
            "gs_cut",
            indexed(InputTopology::TriangleStrip, 3, 12, 3, &[5], 2, false),
        ),
        (
            "gs_quads",
            indexed(InputTopology::PointList, 3, 9, 5, &[], 2, true),
        ),
        // A vertex shader alone, captured for its stream output and drawn from the capture.
        ("", listed_draw(InputTopology::TriangleList, 0, 9, 2)),
        ("", listed_draw(InputTopology::LineStrip, 1, 6, 1)),
        (
            "",
            indexed(InputTopology::TriangleStrip, 1, 11, 2, &[5], 2, false),
        ),
    ];
    for (gs, draw) in &cases {
        check_on(
            Route::Replay,
            &format!("{gs} {draw:?}"),
            draw,
            gs,
            &so,
            SIZES,
            START,
        );
    }
    // Room for seven of the twelve triangles in buffer 1: none written past them, all counted.
    let sizes = [Some(36 * 64), Some(40 + 20 * 3 * 7 + 8), None, None];
    let draw = listed_draw(InputTopology::PointList, 0, 6, 1);
    check_on(
        Route::Replay,
        "gs_quads past buffer 1",
        &draw,
        "gs_quads",
        &so,
        sizes,
        START,
    );
    for (gs, draw) in [
        (
            "gs_clip",
            listed_draw(InputTopology::TriangleList, 3, 21, 2),
        ),
        (
            "gs_cut",
            listed_draw(InputTopology::TriangleStrip, 0, VERTICES, 1),
        ),
    ] {
        check_drawn_on(Route::Replay, &format!("{gs} {draw:?}"), &draw, gs);
    }
}

#[test]
fn the_replay_route_refuses_strips_with_adjacency_by_name() {
    for (gs, topology) in [
        ("gs_adjacent", InputTopology::TriangleStripAdjacency),
        ("gs_line_adjacent", InputTopology::LineStripAdjacency),
    ] {
        let draw = listed_draw(topology, 0, 12, 1);
        assert_eq!(
            run_on(Route::Replay, &draw, Made::Geometry(gs, None), SIZES, START).map(|_| ()),
            Err(StageError::Unsupported("GeometryReplayAdjacentStrip")),
            "{gs}"
        );
    }
}

/// A strip of output vertices as a final draw taking flat values from the vertex `drawn` names
/// lists it, where the API names `api`: Direct3D's list ([`listed`]), each primitive turned (its
/// winding kept) so the vertex the final draw takes is the one the API names, where the two differ.
/// The API's flat values of a strip's triangle `i` come from its vertex `i` (the first) or `i + 2`
/// (the last), whatever the triangle's place; a line is reversed, a point is as it is.
fn listed_turned(
    strip: &[Out],
    per: usize,
    api: ProvokingVertex,
    drawn: ProvokingVertex,
) -> Vec<Vec<Out>> {
    if api == drawn || per == 1 {
        return listed(strip, per);
    }
    if per == 2 {
        return strip.windows(2).map(|w| vec![w[1], w[0]]).collect();
    }
    (0..strip.len().saturating_sub(2))
        .map(|i| {
            // Places in the strip: Direct3D's list order, and the one the API takes flat values from.
            let order = match i % 2 {
                0 => [i, i + 1, i + 2],
                _ => [i, i + 2, i + 1],
            };
            let named = match api {
                ProvokingVertex::First => i,
                ProvokingVertex::Last => i + 2,
            };
            let at = match drawn {
                ProvokingVertex::First => 0,
                ProvokingVertex::Last => 2,
            };
            let mut turned = order;
            while turned[at] != named {
                turned.rotate_left(1);
            }
            turned.iter().map(|&k| strip[k]).collect()
        })
        .collect()
}

/// [`made`], each primitive listed for a final draw taking flat values from the vertex `drawn`
/// names where the API names `api` ([`listed_turned`]).
fn made_turned(
    draw: &Draw,
    gs: &str,
    api: ProvokingVertex,
    drawn: ProvokingVertex,
) -> Vec<Vec<Out>> {
    let mut out = Vec::new();
    for instance in 0..draw.instances {
        for (primitive, input) in assemble(draw, instance).iter().enumerate() {
            for g in 0..gs_instances(gs) {
                for s in emit(gs, input, primitive as u32, g) {
                    out.extend(listed_turned(&s, output_vertices(gs), api, drawn));
                }
            }
        }
    }
    out
}

#[test]
fn a_final_draw_taking_flat_values_from_the_other_end_draws_each_primitive_turned() {
    use ProvokingVertex::{First, Last};
    for (gs, draw) in [
        ("gs_cut", listed_draw(InputTopology::TriangleList, 0, 9, 2)),
        ("gs_quads", listed_draw(InputTopology::PointList, 1, 5, 1)),
        ("gs_lines", listed_draw(InputTopology::LineStrip, 0, 5, 2)),
        ("gs_points", listed_draw(InputTopology::PointList, 0, 9, 1)),
        (
            "gs_numbered",
            listed_draw(InputTopology::TriangleStrip, 2, 7, 1),
        ),
    ] {
        for (api, drawn) in [(Last, First), (First, Last), (First, First), (Last, Last)] {
            let name = format!("{gs} {api:?} drawn {drawn:?} {draw:?}");
            let (mut ran, paths) = run_each(
                std::slice::from_ref(&draw),
                Made::Turned(gs, api, drawn),
                SIZES,
                START,
                STREAM_FILLED_WORDS,
            )
            .unwrap_or_else(|e| panic!("{name}: {e}"));
            let ran = ran.remove(0);
            let want = made_turned(&draw, gs, api, drawn);
            compare_drawn(&name, &want, &ran.drawn.expect("a final draw"), 4);
            // Turned primitives are listed; a point needs no turning, and strips are drawn as made.
            let turned = api != drawn && output_vertices(gs) > 1;
            let mut want_paths = vec![SlowPath::GeometryAsCompute];
            if turned {
                want_paths.push(SlowPath::ProvokingRewrite);
            }
            assert_eq!(paths, want_paths, "{name}");
            assert_eq!(
                ran.topology,
                Some(made_topology(gs, turned)),
                "{name}: the final draw's topology"
            );
        }
    }
    // A helper turned and then turned back draws the geometry stage's strips as made.
    for (gs, draw) in [
        ("gs_cut", listed_draw(InputTopology::TriangleList, 0, 9, 2)),
        ("gs_lines", listed_draw(InputTopology::LineStrip, 0, 5, 2)),
    ] {
        let name = format!("{gs} turned back {draw:?}");
        let (mut ran, paths) = run_each(
            std::slice::from_ref(&draw),
            Made::TurnedBack(gs),
            SIZES,
            START,
            STREAM_FILLED_WORDS,
        )
        .unwrap_or_else(|e| panic!("{name}: {e}"));
        let ran = ran.remove(0);
        compare_drawn(
            &name,
            &made(&draw, gs),
            &ran.drawn.expect("a final draw"),
            4,
        );
        assert_eq!(paths, [SlowPath::GeometryAsCompute], "{name}");
        assert_eq!(ran.topology, Some(made_topology(gs, false)), "{name}");
    }
}

/// The topology of the final draw of geometry shader `gs`'s output: its strips, or lists where its
/// primitives are `listed` (turned or culled).
fn made_topology(gs: &str, listed: bool) -> Topology {
    match (output_vertices(gs), listed) {
        (1, _) => Topology::PointList,
        (2, false) => Topology::LineStrip,
        (2, true) => Topology::LineList,
        (_, false) => Topology::TriangleStrip,
        (_, true) => Topology::TriangleList,
    }
}

/// `cull_vertex` of `geometry.hlsl`: corner `k` of a triangle's strip (the fourth, `k = 3`, closing
/// its parallelogram), with its three cull distances: wholly left of x = -0.3, none of the corners
/// `kept` names, every fourth primitive.
fn cull_vertex(t: &[Out], primitive: u32, k: u32, kept: u32) -> (Out, [f32; 3]) {
    let corner = k.min(2) as usize;
    let position = match k {
        3 => std::array::from_fn(|i| t[0].position[i] + t[2].position[i] - t[1].position[i]),
        _ => t[corner].position,
    };
    let out = Out {
        position,
        colour: t[corner].colour,
        ids: [t[corner].ids[0], t[corner].ids[1], primitive, k],
    };
    let cull = [
        position[0] + 0.3,
        if (kept >> k) & 1 != 0 { 1.0 } else { -1.0 },
        if primitive % 4 == 1 { -1.0 } else { 0.25 },
    ];
    (out, cull)
}

/// What `gs_cull`, `gs_cull_lines` and `gs_cull_points` emit for one triangle: their strips, by
/// their source.
fn emit_culled(gs: &str, t: &[Out], primitive: u32) -> Vec<Vec<(Out, [f32; 3])>> {
    let v = |k, kept| cull_vertex(t, primitive, k, kept);
    match gs {
        "gs_cull" => {
            let kept = if primitive.is_multiple_of(2) { 1 } else { 15 };
            match primitive % 3 {
                0 => vec![
                    vec![v(0, kept), v(1, kept), v(2, kept)],
                    vec![v(1, kept), v(2, kept), v(3, kept)],
                ],
                _ => vec![vec![v(0, kept), v(1, kept), v(2, kept), v(3, kept)]],
            }
        }
        "gs_cull_lines" => {
            let kept = if primitive.is_multiple_of(2) { 9 } else { 15 };
            match primitive % 3 {
                0 => vec![
                    vec![v(0, kept), v(1, kept)],
                    vec![v(1, kept), v(2, kept), v(3, kept)],
                ],
                _ => vec![vec![v(0, kept), v(1, kept), v(2, kept), v(3, kept)]],
            }
        }
        "gs_cull_points" => {
            let kept = if primitive.is_multiple_of(2) { 13 } else { 15 };
            vec![(0..4).map(|k| v(k, kept)).collect()]
        }
        _ => unreachable!("{gs}"),
    }
}

/// The primitives Direct3D draws of a draw through a geometry shader writing cull distances: each
/// it emits, less those all of whose vertices are below zero on one distance.
fn made_culled(draw: &Draw, gs: &str) -> Vec<Vec<Out>> {
    let per = match gs {
        "gs_cull_points" => 1,
        "gs_cull_lines" => 2,
        _ => 3,
    };
    let mut out = Vec::new();
    for instance in 0..draw.instances {
        for (primitive, input) in assemble(draw, instance).iter().enumerate() {
            for strip in emit_culled(gs, input, primitive as u32) {
                let places: Vec<usize> = (0..strip.len()).collect();
                let listed: Vec<Vec<usize>> = match per {
                    1 => places.iter().map(|&p| vec![p]).collect(),
                    2 => places.windows(2).map(<[usize]>::to_vec).collect(),
                    _ => places
                        .windows(3)
                        .enumerate()
                        .map(|(i, w)| match i % 2 {
                            0 => w.to_vec(),
                            _ => vec![w[0], w[2], w[1]],
                        })
                        .collect(),
                };
                for p in listed {
                    let dropped = (0..3).any(|d| p.iter().all(|&k| strip[k].1[d] < 0.0));
                    if !dropped {
                        out.push(p.iter().map(|&k| strip[k].0).collect());
                    }
                }
            }
        }
    }
    out
}

#[test]
fn geometry_shaders_writing_cull_distances_draw_what_direct3d_keeps() {
    for (gs, draw) in [
        (
            "gs_cull",
            listed_draw(InputTopology::TriangleList, 0, 24, 2),
        ),
        (
            "gs_cull",
            listed_draw(InputTopology::TriangleStrip, 1, 12, 1),
        ),
        (
            "gs_cull_lines",
            listed_draw(InputTopology::TriangleList, 3, 18, 2),
        ),
        (
            "gs_cull_points",
            listed_draw(InputTopology::TriangleList, 0, 15, 1),
        ),
        // More runs of the shader than a workgroup's.
        (
            "gs_cull_lines",
            listed_draw(InputTopology::TriangleStrip, 1, 31, 3),
        ),
        (
            "gs_cull",
            Draw {
                indexed: Some((indices(1, 13, 2, &[6]), 2)),
                ..listed_draw(InputTopology::TriangleStrip, 1, 13, 2)
            },
        ),
    ] {
        let name = format!("{gs} {draw:?}");
        let (mut ran, paths) = run_each(
            std::slice::from_ref(&draw),
            Made::Geometry(gs, None),
            SIZES,
            START,
            STREAM_FILLED_WORDS,
        )
        .unwrap_or_else(|e| panic!("{name}: {e}"));
        let ran = ran.remove(0);
        if draw.indexed.is_none() {
            // A workgroup is 64 vertices, runs of the shader, or runs' primitives; each instance has its own but the last.
            let runs = assemble(&draw, 0).len() as u32;
            let of = |units: u32| u64::from(units.div_ceil(64));
            let rows = (of(draw.count) + of(runs)) * u64::from(draw.instances);
            let want = rows + of(runs * draw.instances);
            assert_eq!(ran.workgroups, want, "{name}: workgroups");
        }
        compare_drawn(
            &name,
            &made_culled(&draw, gs),
            &ran.drawn.expect("a final draw"),
            4,
        );
        assert_eq!(
            paths,
            [
                SlowPath::GeometryAsCompute,
                SlowPath::CullDistanceAsGeometry
            ],
            "{name}"
        );
        assert_eq!(ran.topology, Some(made_topology(gs, true)), "{name}");
    }
    // Clip distances alone drop nothing: the rasteriser clips.
    for draw in [
        listed_draw(InputTopology::TriangleList, 3, 21, 2),
        listed_draw(InputTopology::TriangleStrip, 0, 9, 1),
    ] {
        check_drawn(&format!("gs_clip {draw:?}"), &draw, "gs_clip");
    }
}

#[test]
fn flat_values_from_another_vertex_need_a_geometry_or_tessellation_stage() {
    let mut b = device();
    let vs = linked("vs_cull", vertex_key());
    let mut stages = Stages::culled(&mut b, &vs, None).unwrap();
    assert_eq!(
        stages.provoking(&mut b, ProvokingVertex::Last, ProvokingVertex::First),
        Err(StageError::Unsupported("ProvokingWithoutStages"))
    );
    assert_eq!(
        stages.provoking(&mut b, ProvokingVertex::First, ProvokingVertex::Last),
        Err(StageError::Unsupported("ProvokingWithoutStages"))
    );
    // Both the same: nothing to turn.
    assert_eq!(
        stages.provoking(&mut b, ProvokingVertex::Last, ProvokingVertex::Last),
        Ok(())
    );
    assert_eq!(
        stages.provoking(&mut b, ProvokingVertex::First, ProvokingVertex::First),
        Ok(())
    );
}

/// `vs_line` of the vertex at `place` of the draw: its position as given, its colour, and (vertex
/// number, the primitive's number), the number set by the caller.
fn shade_line(draw: &Draw, place: u32) -> Option<Out> {
    let out = shade(draw, place, 0)?;
    Some(Out {
        ids: [out.ids[0], 0, 0, 0],
        ..out
    })
}

/// The primitives of a draw through `vs_line` with each vertex given its primitive's number:
/// Direct3D's `SV_PrimitiveID`, counting the primitives each API instance assembles from 0.
fn numbered(draw: &Draw) -> Vec<Vec<Out>> {
    let mut out = Vec::new();
    for _ in 0..draw.instances {
        let shaded: Vec<Option<Out>> = (0..draw.count).map(|p| shade_line(draw, p)).collect();
        let n = per_primitive(draw.topology);
        let primitives: Vec<Vec<Out>> = match strip(draw.topology) {
            false => shaded
                .chunks_exact(n)
                .map(|c| c.iter().map(|v| v.expect("no restart in a list")).collect())
                .collect(),
            true => shaded
                .split(Option::is_none)
                .flat_map(|run| {
                    let run: Vec<Out> = run.iter().flatten().copied().collect();
                    strip_primitives(draw.topology, run.len())
                        .into_iter()
                        .map(move |places| places.iter().map(|&k| run[k]).collect::<Vec<_>>())
                })
                .collect(),
        };
        for (number, p) in primitives.into_iter().enumerate() {
            out.push(
                p.into_iter()
                    .map(|v| Out {
                        ids: [v.ids[0], number as u32, 0, 0],
                        ..v
                    })
                    .collect(),
            );
        }
    }
    out
}

#[test]
fn each_vertex_of_a_primitive_carries_its_number_to_a_pixel_shader_reading_it() {
    for draw in [
        listed_draw(InputTopology::TriangleList, 3, 18, 2),
        listed_draw(InputTopology::TriangleStrip, 1, 11, 2),
        listed_draw(InputTopology::LineList, 0, 14, 1),
        listed_draw(InputTopology::LineStrip, 2, 9, 2),
        listed_draw(InputTopology::PointList, 1, 13, 2),
        Draw {
            indexed: Some((indices(2, 16, 3, &[7]), 3)),
            ..listed_draw(InputTopology::TriangleStrip, 2, 16, 2)
        },
    ] {
        for route in [Route::Helper, Route::Replay] {
            let name = format!("{route:?} vs_line numbered {draw:?}");
            let ran = run_on(route, &draw, Made::Numbered, SIZES, START)
                .unwrap_or_else(|e| panic!("{name}: {e}"));
            compare_drawn(
                &name,
                &numbered(&draw),
                &ran.drawn.expect("a final draw"),
                2,
            );
        }
    }
    // Adjacency is refused by name: Direct3D numbers its primitives without the adjacent vertices.
    let draw = listed_draw(InputTopology::TriangleListAdjacency, 0, 12, 1);
    for route in [Route::Helper, Route::Replay] {
        assert_eq!(
            run_on(route, &draw, Made::Numbered, SIZES, START).map(|_| ()),
            Err(StageError::Unsupported("PrimitiveIdAdjacency")),
            "{route:?}"
        );
    }
}

/// A point the domain stage writes (`Streamed` of `tessellation.hlsl`): its location in the domain
/// and its patch's number.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Streamed {
    location: [f32; 3],
    primitive: u32,
}

/// The isolines Direct3D's tessellator makes of a patch with integer factors (detail, density):
/// `detail` lines at v = i / detail (the last below 1), each of `density` segments from u = 0 to 1,
/// the points of each line in order along it; as lines, or as their points once each.
fn isolines(patch: u32, [detail, density]: [u32; 2], lines: bool) -> Vec<Vec<Streamed>> {
    let point = |i: u32, j: u32| Streamed {
        location: [j as f32 / density as f32, i as f32 / detail as f32, 0.0],
        primitive: patch,
    };
    (0..detail)
        .flat_map(|i| match lines {
            true => (0..density)
                .map(|j| vec![point(i, j), point(i, j + 1)])
                .collect::<Vec<_>>(),
            false => (0..=density).map(|j| vec![point(i, j)]).collect(),
        })
        .collect()
}

/// `gs_tess_line` of one line: the line reversed with each location's components turned, then a line
/// from its midpoint to its second end.
fn gs_tess_line(line: &[Streamed]) -> Vec<Vec<Streamed>> {
    let turned = |s: Streamed| Streamed {
        location: [s.location[1], s.location[2], s.location[0]],
        ..s
    };
    let (a, b) = (line[0], line[1]);
    let middle = Streamed {
        location: std::array::from_fn(|k| (a.location[k] + b.location[k]) * 0.5),
        ..a
    };
    vec![vec![turned(b), turned(a)], vec![middle, b]]
}

/// Runs patches of one control point through `vs_patch`, `hs`, `ds_line` (and `gs` where given)
/// with the domain location and patch number streamed out, each patch's factors `factors`: the
/// streamed words, and the filled words.
fn tessellated(hs: &str, gs: Option<&str>, factors: &[[u32; 2]]) -> (Vec<u32>, Vec<u32>) {
    let (streamed, _) = tessellated_with(hs, "ds_line", gs, true, factors);
    streamed.expect("stream output")
}

/// What a tessellated run gave: the streamed and filled words, and the primitives drawn.
type TessellatedRun = (Option<(Vec<u32>, Vec<u32>)>, Option<Vec<Vec<Out>>>);

/// As [`tessellated`], through domain shader `ds`, with stream output where `streamed`: the
/// streamed and filled words where streamed, and the primitives the final draw draws where there is
/// one.
fn tessellated_with(
    hs: &str,
    ds: &str,
    gs: Option<&str>,
    streamed: bool,
    factors: &[[u32; 2]],
) -> TessellatedRun {
    let ran = tessellate(&Tessellate {
        streamed,
        ..Tessellate::of_lines(hs, ds, gs, factors)
    });
    (ran.streamed, ran.drawn)
}

/// A tessellated draw: `patches` patches of `points` control points (`vs_patch`'s, each its own
/// number) through hull shader `hs` reading its factors from `constants`, domain shader `ds` and
/// geometry shader `gs`, stream output of the domain location and the primitive's number (16
/// bytes a vertex) where `streamed`, and the final draw's flat values turned from Direct3D's first
/// vertex where `provoking` says.
struct Tessellate<'a> {
    hs: &'a str,
    ds: &'a str,
    gs: Option<&'a str>,
    streamed: bool,
    points: u32,
    patches: u32,
    constants: Vec<u8>,
    /// The first constants of the domain and of the geometry shader, each its own.
    moves: [[f32; 4]; 2],
    provoking: Option<(ProvokingVertex, ProvokingVertex)>,
    instances: u32,
}

impl<'a> Tessellate<'a> {
    /// Isoline patches of one control point, patch `p`'s detail and density factors at row `2p` of
    /// the hull's constants.
    fn of_lines(hs: &'a str, ds: &'a str, gs: Option<&'a str>, factors: &[[u32; 2]]) -> Self {
        let mut constants = vec![0u8; 64 * 16];
        for (p, f) in factors.iter().enumerate() {
            for (i, v) in f.iter().enumerate() {
                constants[p * 32 + i * 4..][..4].copy_from_slice(&(*v as f32).to_le_bytes());
            }
        }
        Tessellate {
            hs,
            ds,
            gs,
            streamed: true,
            points: 1,
            patches: factors.len() as u32,
            constants,
            moves: [[0.0; 4]; 2],
            provoking: None,
            instances: 1,
        }
    }
}

/// What [`tessellate`] gave: the streamed and filled words where streamed; the primitives drawn
/// where the final draw is not the tessellated draw, else the tessellator's index words after its
/// header and the draw's indirect arguments; the final draw's topology and index count; and the
/// helper's slow paths.
struct Tessellated {
    /// The workgroups the helper ran.
    workgroups: u64,
    /// The second buffer stream output is written to, where the shader has two streams.
    other: Vec<u32>,
    streamed: Option<(Vec<u32>, Vec<u32>)>,
    drawn: Option<Vec<Vec<Out>>>,
    indices: Option<(Vec<u32>, Vec<u32>)>,
    last: Option<(Topology, u32)>,
    paths: Vec<SlowPath>,
}

/// The sets a stage reads its one uniform buffer, register 0, through.
fn uniform_sets(
    b: &mut Device,
    reflection: &Reflection,
    constants: &[u8],
) -> [Option<<Device as Gpu>::BindingSet>; 4] {
    let constant_buffer = buffer(b, constants, BufferUsage::UNIFORM);
    let mut by_set: [Vec<BindingEntry<'_, Device>>; 4] = Default::default();
    for r in &reflection.bindings {
        assert_eq!((r.kind, r.register), (SlotKind::Uniform, 0), "{r:?}");
        by_set[r.set as usize].push(BindingEntry {
            binding: r.binding,
            stages: StageSet::COMPUTE,
            resource: BindingResource::UniformBuffer(BufferRange {
                buffer: &constant_buffer,
                offset: 0,
                size: constants.len() as u64,
            }),
        });
    }
    by_set.map(|e| (!e.is_empty()).then(|| b.create_binding_set(&e).unwrap()))
}

/// The program of `tests/own` (DXBC) or, where it is not there, of `tests/linux` (DXIL) named `name`.
fn stage_program(name: &str) -> Converted {
    let tests = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests");
    let plain = VariantKey::default();
    let own = format!("{name}.dxbc");
    if tests.join("own").join(&own).exists() {
        return program(&own, &plain);
    }
    let bytes = std::fs::read(tests.join("linux").join(format!("{name}.dxil")));
    let bytes = bytes.unwrap_or_else(|e| panic!("{name}: {e}"));
    convert(Source::Dxil(&bytes), &plain, None).unwrap_or_else(|e| panic!("{name}: {e}"))
}

/// Runs `t` on a device of its own.
fn tessellate(t: &Tessellate) -> Tessellated {
    try_tessellate(t).expect("the run")
}

/// As [`tessellate`]; or the helper's refusal.
fn try_tessellate(t: &Tessellate) -> Result<Tessellated, StageError> {
    let (mut b, stream) = checked_device();
    let [vs, hull, domain] = ["vs_patch", t.hs, t.ds].map(stage_program);
    let geometry = t.gs.map(|gs| match gs {
        TWO_STREAMS => two_streams(&domain),
        STRIP => strip_of_four(&domain),
        _ => stage_program(gs),
    });
    let entry = |semantic: &str, count| StreamOutputEntry {
        stream: 0,
        semantic: Some(semantic.into()),
        semantic_index: 0,
        start_component: 0,
        component_count: count,
        slot: 0,
    };
    let so = match t.gs {
        // The program of another route names no semantic.
        Some(TWO_STREAMS) => StreamOutput {
            entries: vec![
                entry("", 1),
                StreamOutputEntry {
                    stream: 1,
                    slot: 1,
                    ..entry("", 2)
                },
            ],
            strides: [4, 8, 0, 0],
        },
        Some(STRIP) => StreamOutput {
            entries: vec![entry("", 1)],
            strides: [4, 0, 0, 0],
        },
        _ => StreamOutput {
            entries: vec![entry("DOMAIN", 3), entry("PRIMITIVE", 1)],
            strides: [16, 0, 0, 0],
        },
    };
    let so = t.streamed.then_some(so);
    let mut own = Own::default();
    let mut stages = own.made(&mut b, |b| {
        let (geometry, so) = (geometry.as_ref(), so.as_ref());
        let stages = Stages::tessellated_with(b, &vs, &hull, &domain, geometry, so)?;
        turned(b, stages, t.provoking.as_slice())
    })?;
    let hull_sets = uniform_sets(&mut b, &hull.reflection, &t.constants);
    let moves = t.moves.map(|m| m.map(f32::to_le_bytes).concat());
    let domain_sets = uniform_sets(&mut b, &domain.reflection, &moves[0]);
    let geometry_sets = match &geometry {
        Some(g) => uniform_sets(&mut b, &g.reflection, &moves[1]),
        None => [None; 4],
    };
    let room = 16 * 1024;
    let target = buffer(&mut b, &vec![0xcd; room], BufferUsage::STORAGE);
    let other = buffer(&mut b, &vec![0xcd; room], BufferUsage::STORAGE);
    let filled = buffer(
        &mut b,
        &[0u8; 4 * STREAM_FILLED_WORDS],
        BufferUsage::STORAGE,
    );
    let draw = StageDraw {
        vertex_sets: [None; 4],
        geometry_sets: hull_sets.each_ref().map(Option::as_ref),
        index: None,
        topology: InputTopology::PatchList(t.points as u8),
        range: DrawRange::Vertices {
            first: 0,
            count: t.patches * t.points,
            first_instance: 0,
            instances: t.instances,
        },
        stream_output: so.as_ref().map(|_| StreamTargets {
            buffers: [
                Some(BufferRange {
                    buffer: &target,
                    offset: 0,
                    size: room as u64,
                }),
                (t.gs == Some(TWO_STREAMS)).then_some(BufferRange {
                    buffer: &other,
                    offset: 0,
                    size: room as u64,
                }),
                None,
                None,
            ],
            filled: BufferRange {
                buffer: &filled,
                offset: 0,
                size: 4 * STREAM_FILLED_WORDS as u64,
            },
        }),
    };
    // A draw after a domain stage running as compute goes through `run_after_domain`, a tessellated
    // draw alone through `run`.
    let alone = matches!(
        (t.gs, t.streamed, stages.passthrough()),
        (None, false, None)
    );
    let before = b.workgroups();
    let last = own.drawn(&mut b, |b| match alone {
        true => stages.run(b, &draw),
        false => stages.run_after_domain(
            b,
            &draw,
            &DomainSets {
                domain_sets: domain_sets.each_ref().map(Option::as_ref),
                geometry_sets: geometry_sets.each_ref().map(Option::as_ref),
            },
        ),
    });
    let last = match last {
        Ok(last) => last,
        Err(e) => {
            own.released(&mut b, |b| stages.destroy(b));
            return Err(e);
        }
    };
    let workgroups = b.workgroups() - before;
    let streamed = so.map(|_| {
        let words = read(&mut b, &target, room as u64);
        (words, read(&mut b, &filled, 4 * STREAM_FILLED_WORDS as u64))
    });
    let other = read(&mut b, &other, room as u64);
    let last_stage = geometry.as_ref().unwrap_or(&domain);
    let indices = last.as_ref().and_then(|l| l.tessellated.as_ref()).map(|d| {
        let arguments = read(&mut b, &d.arguments, 20);
        let header = arguments[2];
        let words = read(
            &mut b,
            &last.as_ref().unwrap().buffer,
            4 * u64::from(header + arguments[0]),
        );
        (words[header as usize..].to_vec(), arguments)
    });
    if let Some(last) = last.as_ref().filter(|l| l.tessellated.is_some()) {
        // Drawn as a front draws it: an indexed indirect draw of the tessellator's indices and
        // arguments, here through a program placing every point at the origin.
        let points = wcontainers_gpu::shader::ShaderModule::from_wgsl(
            "@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
                 return vec4<f32>(0.0, 0.0, 0.0, 1.0);
             }",
            "vs",
            ShaderStage::Vertex,
        )
        .unwrap();
        let layout = VertexLayoutDesc {
            streams: [None; wcontainers_gpu::MAX_VERTEX_STREAMS],
            attributes: [None; wcontainers_gpu::MAX_VERTEX_STREAMS],
        };
        draw_final(&mut b, &points, &layout, last);
    }
    let drawn = last
        .as_ref()
        .filter(|l| l.tessellated.is_none())
        .map(|last| {
            let layout = stages.vertex_layout().expect("a final draw's layout");
            let passthrough = stages.passthrough().expect("a final draw's vertex program");
            draw_final(&mut b, passthrough, &layout, last);
            let words = final_words(&mut b, last, &layout);
            decode(&words, last, &layout, &last_stage.reflection, 0)
        });
    own.released(&mut b, |b| stages.destroy(b));
    assert_eq!(b.status(), DeviceStatus::Ok);
    let paths = helper_paths(&mut b);
    rules_kept(b, stream);
    Ok(Tessellated {
        workgroups,
        other,
        streamed,
        drawn,
        indices,
        last: last.as_ref().map(|l| (l.topology, l.count)),
        paths,
    })
}

/// Compares streamed words with the model's primitives, each point four words: its location and its
/// patch's number; and the filled words.
fn compare_streamed(name: &str, primitives: &[Vec<Streamed>], words: &[u32], filled: &[u32]) {
    let points: Vec<&Streamed> = primitives.iter().flatten().collect();
    let mut want = vec![0u32; STREAM_FILLED_WORDS];
    want[0] = 16 * points.len() as u32;
    want[STREAM_BUFFERS] = primitives.len() as u32;
    want[STREAM_BUFFERS + 1] = primitives.len() as u32;
    assert_eq!(filled, want, "{name}: filled words");
    for (i, p) in points.iter().enumerate() {
        let got = &words[4 * i..4 * i + 4];
        let location: [f32; 3] = std::array::from_fn(|k| f32::from_bits(got[k]));
        assert!(
            location
                .iter()
                .zip(&p.location)
                .all(|(a, b)| (a - b).abs() <= ROUNDING)
                && got[3] == p.primitive,
            "{name}: point {i}: {p:?}, streamed {location:?} {}",
            got[3]
        );
    }
    assert!(
        words[4 * points.len()..].iter().all(|&w| w == UNWRITTEN),
        "{name}: past the points"
    );
}

#[test]
fn isolines_stream_out_as_direct3d_tessellates_them() {
    // Powers of two, so each location is exact: the tessellator places points in fixed point.
    let factors = [[1, 1], [2, 4], [4, 2], [1, 8], [2, 1]];
    for (hs, lines) in [
        ("hs_line_integer_line", true),
        ("hs_line_integer_point", false),
    ] {
        let (words, filled) = tessellated(hs, None, &factors);
        let want: Vec<Vec<Streamed>> = factors
            .iter()
            .zip(0..)
            .flat_map(|(f, p)| isolines(p, *f, lines))
            .collect();
        compare_streamed(hs, &want, &words, &filled);
    }
    // A geometry shader after the domain stage: each line it is given becomes two.
    let (words, filled) = tessellated("hs_line_integer_line", Some("gs_tess_line"), &factors);
    let want: Vec<Vec<Streamed>> = factors
        .iter()
        .zip(0..)
        .flat_map(|(f, p)| isolines(p, *f, true))
        .flat_map(|line| gs_tess_line(&line))
        .collect();
    compare_streamed("gs_tess_line", &want, &words, &filled);
}

/// `culled` of `tessellation.hlsl` at domain location `l` of patch `p`: the patch's cell of a 4 by 2
/// grid, coloured by the location, with its two cull distances (left of u = (1 + p % 4) / 8, past
/// v = 5 / 8).
fn culled_point(l: [f32; 3], p: u32) -> (Out, [f32; 2]) {
    let out = Out {
        position: [
            (l[0] + (p % 4) as f32) * 0.5 - 1.0,
            l[1] + (p / 4 % 2) as f32 - 1.0,
            0.5,
            1.0,
        ],
        colour: [l[0], l[1], l[2], 1.0],
        ids: [0; 4],
    };
    (out, [l[0] - (1 + p % 4) as f32 * 0.125, 0.625 - l[1]])
}

#[test]
fn domain_cull_distances_drop_the_tessellated_primitives_direct3d_drops() {
    let factors = [
        [1, 1],
        [2, 4],
        [4, 2],
        [1, 8],
        [2, 1],
        [4, 4],
        [1, 2],
        [8, 1],
    ];
    for (hs, lines) in [
        ("hs_line_integer_line", true),
        ("hs_line_integer_point", false),
    ] {
        let ran = tessellate(&Tessellate {
            streamed: false,
            ..Tessellate::of_lines(hs, "ds_line_cull", None, &factors)
        });
        // Beside the tessellated draw alone: a workgroup for each 64 points, and for each 64 primitives, there can be.
        let alone = tessellate(&Tessellate {
            streamed: false,
            ..Tessellate::of_lines(hs, "ds_line", None, &factors)
        });
        let (points, indices) = tess::PATCH_BOUND;
        let of = |each: u32| u64::from((factors.len() as u32 * each).div_ceil(64));
        let more = of(points) + of(indices / if lines { 2 } else { 1 });
        assert_eq!(ran.workgroups - alone.workgroups, more, "{hs}");
        let (streamed, drawn) = (ran.streamed, ran.drawn);
        assert!(streamed.is_none());
        // The kept primitives are listed in a list with a place for every primitive the patches
        // can make: the tessellator's bound of indices a patch (its hull's largest factor is 64),
        // in whole primitives.
        let (vertices, topology) = match lines {
            true => (2, Topology::LineList),
            false => (1, Topology::PointList),
        };
        let per_patch = tess::PATCH_BOUND.1 / vertices * vertices;
        assert_eq!(
            ran.last,
            Some((topology, factors.len() as u32 * per_patch)),
            "{hs}: the final draw"
        );
        assert_eq!(
            ran.paths,
            [
                SlowPath::TessellationAsCompute,
                SlowPath::CullDistanceAsGeometry
            ],
            "{hs}"
        );
        let want: Vec<Vec<Out>> = factors
            .iter()
            .zip(0..)
            .flat_map(|(f, p)| {
                isolines(p, *f, lines)
                    .into_iter()
                    .filter_map(move |primitive| {
                        let points: Vec<(Out, [f32; 2])> = primitive
                            .iter()
                            .map(|s| culled_point(s.location, p))
                            .collect();
                        let dropped = (0..2).any(|d| points.iter().all(|(_, c)| c[d] < 0.0));
                        (!dropped).then(|| points.into_iter().map(|(o, _)| o).collect())
                    })
            })
            .collect();
        compare_drawn(
            &format!("{hs} ds_line_cull"),
            &want,
            &drawn.expect("a final draw"),
            0,
        );
    }
}

#[test]
fn a_tessellated_draw_alone_draws_lines_or_points_as_its_hull_shader_declares() {
    // `outputtopology("line")` gives a list of segments, `("point")` a list of points.
    for (hs, topology) in [
        ("hs_line_integer_line", Topology::LineList),
        ("hs_line_integer_point", Topology::PointList),
    ] {
        let ran = tessellate(&Tessellate {
            streamed: false,
            ..Tessellate::of_lines(hs, "ds_line", None, &[[2, 4], [1, 2]])
        });
        assert_eq!(ran.last.map(|l| l.0), Some(topology), "{hs}");
        assert!(
            ran.indices.is_some(),
            "{hs}: an indirect draw of the tessellator's indices"
        );
        assert_eq!(ran.paths, [SlowPath::TessellationAsCompute], "{hs}");
    }
}

#[test]
fn a_tessellated_draw_turned_for_the_other_end_lists_each_line_reversed() {
    use ProvokingVertex::{First, Last};
    // The tessellator's own list, then the same draw for a final draw taking flat values from the
    // other end than Direct3D's first vertex: each segment reversed, the same count.
    let factors = [[1, 1], [2, 4], [4, 2], [1, 8]];
    let lines = |provoking| {
        tessellate(&Tessellate {
            streamed: false,
            provoking,
            ..Tessellate::of_lines("hs_line_integer_line", "ds_line", None, &factors)
        })
    };
    let made = lines(None);
    let (words, arguments) = made.indices.expect("the tessellator's indices");
    let segments: u32 = factors.iter().map(|[d, n]| d * n).sum();
    assert_eq!(arguments[0], 2 * segments);
    assert_eq!(made.paths, [SlowPath::TessellationAsCompute]);
    let reversed: Vec<u32> = words.chunks(2).flat_map(|l| [l[1], l[0]]).collect();
    for provoking in [(First, Last), (Last, First)] {
        let turned = lines(Some(provoking));
        assert_eq!(
            turned.indices,
            Some((reversed.clone(), arguments.clone())),
            "{provoking:?}"
        );
        assert_eq!(
            turned.paths,
            [SlowPath::TessellationAsCompute, SlowPath::ProvokingRewrite],
            "{provoking:?}"
        );
    }
    // Both ends the same: the tessellator's list as it is.
    let same = lines(Some((Last, Last)));
    assert_eq!(same.indices, Some((words, arguments)));
    assert_eq!(same.paths, [SlowPath::TessellationAsCompute]);
}

#[test]
fn a_geometry_shader_after_tessellation_takes_its_lines_unturned() {
    use ProvokingVertex::{First, Last};
    // The turning is the geometry stage's: its input, and so its stream output, keep the
    // tessellator's order whatever the final draw takes flat values from.
    let factors = [[1, 1], [2, 4], [4, 2], [1, 8], [2, 1]];
    let want: Vec<Vec<Streamed>> = factors
        .iter()
        .zip(0..)
        .flat_map(|(f, p)| isolines(p, *f, true))
        .flat_map(|line| gs_tess_line(&line))
        .collect();
    for provoking in [None, Some((Last, First)), Some((First, Last))] {
        let ran = tessellate(&Tessellate {
            provoking,
            ..Tessellate::of_lines(
                "hs_line_integer_line",
                "ds_line",
                Some("gs_tess_line"),
                &factors,
            )
        });
        let (words, filled) = ran.streamed.expect("stream output");
        compare_streamed(
            &format!("gs_tess_line {provoking:?}"),
            &want,
            &words,
            &filled,
        );
        let mut paths = vec![
            SlowPath::GeometryAsCompute,
            SlowPath::StreamOutAsCompute,
            SlowPath::TessellationAsCompute,
        ];
        if provoking.is_some() {
            paths.push(SlowPath::ProvokingRewrite);
        }
        assert_eq!(ran.paths, paths, "{provoking:?}");
    }
}

#[test]
fn the_domain_and_geometry_stages_read_what_the_hull_stage_gave() {
    // `tessellation_values.hlsl`: three control points in and four out, each with several values,
    // and patch constants beside the factors. `ds_values` moves its location by two where one value
    // is not what the hull gave; `gs_values_tess` (two instances) by four where its primitive's
    // number is not its patch's, which Direct3D gives a geometry shader after tessellation.
    let patches = 4u32;
    let mut constants = vec![0u8; 64 * 16];
    for p in 0..patches as usize {
        // Patch p's three edge factors at row 2p, its inside factor at row 2p + 1.
        for (at, f) in [
            (32 * p, 3.0f32),
            (32 * p + 4, 3.0),
            (32 * p + 8, 3.0),
            (32 * p + 16, 3.0),
        ] {
            constants[at..at + 4].copy_from_slice(&f.to_le_bytes());
        }
    }
    let mut written = Vec::new();
    for gs in [None, Some("gs_values_tess")] {
        let ran = tessellate(&Tessellate {
            hs: "hs_values_odd_ccw",
            ds: "ds_values",
            gs,
            streamed: true,
            points: 3,
            patches,
            constants: constants.clone(),
            moves: [[0.0; 4]; 2],
            provoking: None,
            instances: 1,
        });
        let (words, filled) = ran.streamed.expect("stream output");
        let primitives = filled[STREAM_BUFFERS] as usize;
        assert_eq!(filled[STREAM_BUFFERS + 1] as usize, primitives, "{gs:?}");
        assert_eq!(filled[0] as usize, 16 * 3 * primitives, "{gs:?}");
        let mut seen = vec![false; patches as usize];
        for (i, v) in words[..12 * primitives].chunks(4).enumerate() {
            let location: [f32; 3] = std::array::from_fn(|k| f32::from_bits(v[k]));
            assert!(
                location.iter().all(|l| (0.0..=1.0).contains(l)),
                "{gs:?}: vertex {i} at {location:?}, a value not as the hull gave it"
            );
            seen[v[3] as usize] = true;
        }
        assert_eq!(
            seen,
            vec![true; patches as usize],
            "{gs:?}: every patch streamed"
        );
        written.push(primitives);
    }
    // Each patch of factor 3 makes several triangles; the geometry shader writes each twice.
    assert!(written[0] > patches as usize, "{written:?}");
    assert_eq!(written[1], 2 * written[0]);
}

#[test]
fn the_filled_words_are_each_buffers_size_then_each_streams_two_counts() {
    // D3D11_SO_BUFFER_SLOT_COUNT buffers, then D3D11_SO_STREAM_COUNT streams' primitives written and
    // made (D3D11_QUERY_DATA_SO_STATISTICS).
    assert_eq!((STREAM_BUFFERS, STREAMS, STREAM_FILLED_WORDS), (4, 4, 12));
}

/// One value a stream's vertex holds: its semantic, semantic index and components.
type Valued = (&'static str, u32, Vec<Word>);

/// What `gs_streams` writes to each of its four streams for one point, each vertex a point of its
/// own, by its source: positioned points to stream 0 (as many as its vertex number modulo 3), its
/// numbers to stream 1 (the vertex number over 3, modulo 4), a mixed value to stream 2 for an even
/// vertex number, and its place scaled to stream 3 (the vertex number modulo 5, at most 3).
fn emit_streams(p: &Out, primitive: u32) -> [Vec<Vec<Valued>>; 4] {
    let v = p.ids[0];
    let floats = |f: &[f32]| f.iter().map(|&x| Word::Float(x)).collect::<Vec<_>>();
    let numbers = |n: &[u32]| n.iter().map(|&x| Word::Number(x)).collect::<Vec<_>>();
    let s0 = (0..v % 3)
        .map(|i| {
            let mut position = p.position;
            position[0] += i as f32 * SIZE[0];
            vec![
                ("SV_Position", 0, floats(&position)),
                ("COLOR", 0, floats(&p.colour)),
            ]
        })
        .collect();
    let s1 = (0..(v / 3) % 4)
        .map(|j| vec![("TEXCOORD", 0, numbers(&[p.ids[0], p.ids[1], primitive, j]))])
        .collect();
    let s2 = match v % 2 {
        0 => vec![vec![
            ("TEXCOORD", 0, numbers(&[primitive, v, p.ids[1], 7])),
            ("COLOR", 0, floats(&p.colour.map(|c| c + 1.0))),
        ]],
        _ => Vec::new(),
    };
    let s3 = (0..(v % 5).min(3))
        .map(|k| {
            let scale = (k + 1) as f32;
            vec![(
                "TEXCOORD",
                1,
                floats(&[p.position[0] * scale, p.position[1] * scale]),
            )]
        })
        .collect();
    [s0, s1, s2, s3]
}

/// `gs_streams`' declaration: a buffer for each of its four streams.
fn four_streams() -> StreamOutput {
    let entry = |stream, semantic: Option<&str>, index, start, count, slot| StreamOutputEntry {
        stream,
        semantic: semantic.map(String::from),
        semantic_index: index,
        start_component: start,
        component_count: count,
        slot,
    };
    StreamOutput {
        entries: vec![
            entry(0, Some("SV_Position"), 0, 0, 2, 0),
            entry(0, Some("COLOR"), 0, 1, 3, 0),
            entry(1, Some("TEXCOORD"), 0, 0, 4, 1),
            entry(2, Some("COLOR"), 0, 0, 2, 2),
            entry(2, None, 0, 0, 1, 2),
            entry(2, Some("TEXCOORD"), 0, 1, 3, 2),
            entry(3, Some("TEXCOORD"), 1, 0, 2, 3),
        ],
        strides: [20, 16, 28, 8],
    }
}

#[test]
fn a_filled_block_without_two_counts_for_each_stream_is_refused() {
    // The filled words: each buffer's filled size, then two counts per stream the shader writes. A
    // vertex shader writes one stream, `gs_streams` four.
    let refused = StageError::Convert(ConvertError::Malformed(
        "the filled sizes block shorter than the shader's streams".into(),
    ));
    let one = declaration();
    let four = four_streams();
    for (gs, so, sizes, words) in [
        ("", &one, SIZES, STREAM_BUFFERS + 2),
        (
            "gs_streams",
            &four,
            [Some(20 * 64), Some(16 * 64), Some(28 * 64), Some(8 * 64)],
            STREAM_BUFFERS + 2 * STREAMS,
        ),
    ] {
        let draw = listed_draw(InputTopology::PointList, 0, 6, 1);
        let made = Made::Geometry(gs, Some(so));
        let one = std::slice::from_ref(&draw);
        for route in [Route::Helper, Route::Replay] {
            let run_with = |filled| match route {
                Route::Helper => run_each(one, made, sizes, START, filled).map(|_| ()),
                Route::Replay => replay_each(one, made, (sizes, START), filled, None).map(|_| ()),
            };
            assert_eq!(run_with(words), Ok(()), "{route:?} {gs}: {words} words");
            assert_eq!(
                run_with(words - 1),
                Err(refused.clone()),
                "{route:?} {gs}: {} words",
                words - 1
            );
        }
    }
}

#[test]
fn each_stream_writes_its_own_buffers_and_counts_its_own_primitives() {
    let so = four_streams();
    // Buffer 2 starts filled to 28 bytes, buffer 3 has room for five points alone.
    let sizes = [
        Some(20 * 64),
        Some(16 * 64),
        Some(28 + 28 * 64),
        Some(8 * 5),
    ];
    let start = [0, 0, 28, 0];
    let draw = listed_draw(InputTopology::PointList, 2, 13, 2);
    // The model: each stream's points in the draw's order, each written while every buffer of its
    // stream has room.
    let mut buffers: Vec<Vec<Word>> = sizes
        .iter()
        .map(|s| vec![Word::Number(UNWRITTEN); s.unwrap() as usize / 4])
        .collect();
    let mut filled = start;
    let mut counts = [[0u32; 2]; 4];
    for instance in 0..draw.instances {
        for (primitive, input) in assemble(&draw, instance).iter().enumerate() {
            for (stream, points) in emit_streams(&input[0], primitive as u32).iter().enumerate() {
                let slots: Vec<usize> = (0..STREAM_BUFFERS)
                    .filter(|&b| {
                        so.entries
                            .iter()
                            .any(|e| usize::from(e.stream) == stream && usize::from(e.slot) == b)
                    })
                    .collect();
                for point in points {
                    counts[stream][1] += 1;
                    let room = slots
                        .iter()
                        .all(|&b| filled[b] + so.strides[b] <= sizes[b].unwrap());
                    if !room || counts[stream][0] + 1 != counts[stream][1] {
                        continue;
                    }
                    counts[stream][0] += 1;
                    for &b in &slots {
                        let mut at = filled[b] as usize / 4;
                        for e in so.entries.iter().filter(|e| usize::from(e.slot) == b) {
                            let value = e.semantic.as_deref().map(|s| {
                                &point
                                    .iter()
                                    .find(|(n, i, _)| *n == s && *i == e.semantic_index)
                                    .expect("a value the stream writes")
                                    .2
                            });
                            for k in e.start_component..e.start_component + e.component_count {
                                if let Some(value) = value {
                                    buffers[b][at] = value[usize::from(k)];
                                }
                                at += 1;
                            }
                        }
                        filled[b] += so.strides[b];
                    }
                }
            }
        }
    }
    let mut want_filled = filled.to_vec();
    want_filled.extend(counts.iter().flatten());
    for route in [Route::Helper, Route::Replay] {
        let ran = run_on(
            route,
            &draw,
            Made::Geometry("gs_streams", Some(&so)),
            sizes,
            start,
        )
        .unwrap_or_else(|e| panic!("{route:?} gs_streams: {e}"));
        let (got, got_filled) = ran.streamed.expect("stream output");
        assert_eq!(
            got_filled, want_filled,
            "{route:?} gs_streams: filled words"
        );
        for (b, (want, got)) in buffers.iter().zip(&got).enumerate() {
            for (i, (w, g)) in want.iter().zip(got).enumerate() {
                let alike = match *w {
                    Word::Number(n) => n == *g,
                    Word::Float(f) => (f - f32::from_bits(*g)).abs() <= ROUNDING,
                };
                assert!(
                    alike,
                    "{route:?} gs_streams: buffer {b} word {i}: {w:?}, written {g:#x}"
                );
            }
        }
    }
}

/// The lines of a draw through `vs_line`, each as its two ends, in Direct3D's order.
fn line_ends(draw: &Draw) -> Vec<[Out; 2]> {
    let mut lines = Vec::new();
    for _ in 0..draw.instances {
        let shaded: Vec<Option<Out>> = (0..draw.count).map(|p| shade_line(draw, p)).collect();
        let runs: Vec<Vec<Out>> = match strip(draw.topology) {
            false => shaded
                .as_chunks::<2>()
                .0
                .iter()
                .map(|c| c.iter().map(|v| v.expect("no restart in a list")).collect())
                .collect(),
            true => shaded
                .split(Option::is_none)
                .map(|run| run.iter().flatten().copied().collect())
                .collect(),
        };
        for run in runs {
            lines.extend(run.windows(2).map(|w| [w[0], w[1]]));
        }
    }
    lines
}

#[test]
fn each_antialiased_line_is_drawn_as_a_rectangle_around_it_with_its_first_vertexs_flat_values() {
    let [width, height] = LINE_VIEWPORT;
    let pixels = |p: &[f32; 4]| [p[0] / p[3] * width / 2.0, p[1] / p[3] * height / 2.0];
    // The rectangle's reach past each end and across the axis, the same for every line.
    let mut reach: Option<[f32; 2]> = None;
    for (route, draw) in [
        listed_draw(InputTopology::LineList, 1, 14, 2),
        listed_draw(InputTopology::LineStrip, 0, 9, 2),
        Draw {
            indexed: Some((indices(1, 12, 2, &[5]), 2)),
            ..listed_draw(InputTopology::LineStrip, 1, 12, 1)
        },
    ]
    .into_iter()
    .flat_map(|draw| [Route::Helper, Route::Replay].map(|route| (route, draw.clone())))
    {
        let name = format!("{route:?} vs_line lines {draw:?}");
        let ran = run_on(route, &draw, Made::Lines, SIZES, START)
            .unwrap_or_else(|e| panic!("{name}: {e}"));
        let drawn = ran.drawn.expect("a final draw");
        let lines = line_ends(&draw);
        assert_eq!(drawn.len(), 2 * lines.len(), "{name}: two triangles a line");
        for (i, ([a, b], pair)) in lines.iter().zip(drawn.as_chunks::<2>().0).enumerate() {
            let corners: Vec<&Out> = pair.iter().flatten().collect();
            // A line's flat values are its first vertex's.
            assert!(
                corners.iter().all(|c| c.ids[0] == a.ids[0]),
                "{name}: line {i}: {corners:?}"
            );
            let (pa, pb) = (pixels(&a.position), pixels(&b.position));
            let length = ((pb[0] - pa[0]).powi(2) + (pb[1] - pa[1]).powi(2)).sqrt();
            let along = [(pb[0] - pa[0]) / length, (pb[1] - pa[1]) / length];
            // Each corner's place from the line's first end: along it, and across it.
            let placed: Vec<[f32; 2]> = corners
                .iter()
                .map(|c| {
                    let p = pixels(&c.position);
                    let d = [p[0] - pa[0], p[1] - pa[1]];
                    [
                        d[0] * along[0] + d[1] * along[1],
                        d[1] * along[0] - d[0] * along[1],
                    ]
                })
                .collect();
            let first = placed.iter().map(|p| -p[0]).fold(f32::MIN, f32::max);
            let past = placed
                .iter()
                .map(|p| p[0] - length)
                .fold(f32::MIN, f32::max);
            let across = placed.iter().map(|p| p[1].abs()).fold(f32::MIN, f32::max);
            let near = |x: f32, y: f32| (x - y).abs() <= 1e-3;
            // Every corner reaches as far past its end, and as far to either side.
            for p in &placed {
                let end = if p[0] < length / 2.0 {
                    -p[0]
                } else {
                    p[0] - length
                };
                assert!(
                    near(end, first) && near(p[1].abs(), across),
                    "{name}: line {i}: {placed:?}"
                );
            }
            assert!(
                near(first, past) && first > 0.0 && across > 0.0,
                "{name}: line {i}: {placed:?}"
            );
            // Each corner's coverage slot: its distance from the line's axis, its distance along the
            // line from the first end, and the line's length, in pixels.
            for (c, p) in corners.iter().zip(&placed) {
                let coverage = [c.ids[1], c.ids[2], c.ids[3]].map(f32::from_bits);
                assert!(
                    near(coverage[0].abs(), p[1].abs())
                        && near(coverage[1], p[0])
                        && near(coverage[2], length),
                    "{name}: line {i}: coverage {coverage:?} at {p:?}, length {length}"
                );
            }
            // The two triangles cover the rectangle: four corners, two at each end, one each side.
            let mut sides: Vec<(bool, bool)> = placed
                .iter()
                .map(|p| (p[0] > length / 2.0, p[1] > 0.0))
                .collect();
            sides.sort_unstable();
            sides.dedup();
            assert_eq!(sides.len(), 4, "{name}: line {i}: {placed:?}");
            match reach {
                Some(r) => assert!(near(r[0], first) && near(r[1], across), "{name}: line {i}"),
                None => reach = Some([first, across]),
            }
        }
    }
}

#[test]
fn stream_output_beside_cull_distances_writes_every_primitive_before_any_is_dropped() {
    // Direct3D streams a vertex shader's primitives out before the rasteriser drops any by its cull
    // distances; the final draw draws those it keeps.
    let so = declaration();
    for draw in [
        listed_draw(InputTopology::TriangleList, 3, 24, 2),
        listed_draw(InputTopology::LineStrip, 0, 9, 1),
        Draw {
            indexed: Some((indices(2, 15, 4, &[6]), 4)),
            ..listed_draw(InputTopology::TriangleStrip, 2, 15, 2)
        },
    ] {
        let name = format!("vs_cull streamed {draw:?}");
        let (want, want_filled) = streamed(&draw, "", &so, SIZES, START);
        let ran = run(&draw, Made::Culled("vs_cull", Some(&so)), SIZES, START)
            .unwrap_or_else(|e| panic!("{name}: {e}"));
        let (got, got_filled) = ran.streamed.expect("stream output");
        assert_eq!(got_filled, want_filled, "{name}: filled words");
        for (b, (want, got)) in want.iter().zip(&got).enumerate() {
            for (i, (w, g)) in want.iter().zip(got).enumerate() {
                let alike = match *w {
                    Word::Number(n) => n == *g,
                    Word::Float(f) => (f - f32::from_bits(*g)).abs() <= ROUNDING,
                };
                assert!(alike, "{name}: buffer {b} word {i}: {w:?}, written {g:#x}");
            }
        }
        compare_drawn(&name, &culled(&draw), &ran.drawn.expect("a final draw"), 4);
    }
}

#[test]
fn a_geometry_shader_takes_patches_without_tessellation_as_lists_of_control_points() {
    // `gs_patch`: each patch of four becomes a strip through its points 0, 1, 3 and 2, its colour
    // scaled by a quarter per patch number (modulo 4) plus a quarter.
    for draw in [
        listed_draw(InputTopology::PatchList(4), 1, 16, 2),
        Draw {
            indexed: Some((indices(2, 12, 3, &[]), 3)),
            ..listed_draw(InputTopology::PatchList(4), 2, 12, 1)
        },
    ] {
        let name = format!("gs_patch {draw:?}");
        let mut want = Vec::new();
        for _ in 0..draw.instances {
            let shaded: Vec<Out> = (0..draw.count)
                .map(|p| shade_line(&draw, p).expect("no restart"))
                .collect();
            for (primitive, patch) in shaded.as_chunks::<4>().0.iter().enumerate() {
                let scale = ((primitive % 4) + 1) as f32 * 0.25;
                let strip: Vec<Out> = (0..4)
                    .map(|k| {
                        let v = patch[k ^ (k >> 1)];
                        let c = v.colour;
                        Out {
                            colour: [c[0] * scale, c[1] * scale, c[2] * scale, c[3]],
                            ..v
                        }
                    })
                    .collect();
                want.extend(listed(&strip, 3));
            }
        }
        let ran = run(&draw, Made::Patched, SIZES, START).unwrap_or_else(|e| panic!("{name}: {e}"));
        compare_drawn(&name, &want, &ran.drawn.expect("a final draw"), 1);
    }
    // A patch of another size is not the shader's input.
    let draw = listed_draw(InputTopology::PatchList(3), 0, 12, 1);
    assert_eq!(
        run(&draw, Made::Patched, SIZES, START).map(|_| ()),
        Err(StageError::TopologyMismatch)
    );
}

#[test]
fn thirty_two_bit_indices_are_read_as_whole_words() {
    let so = declaration();
    let wide = |topology, first, count, base, cuts: &[u32], instances| Draw {
        indexed: Some((indices(first, count, base, cuts), base)),
        wide: true,
        ..listed_draw(topology, first, count, instances)
    };
    for (gs, draw) in [
        ("gs_quads", wide(InputTopology::PointList, 3, 9, 5, &[], 2)),
        (
            "gs_cut",
            wide(InputTopology::TriangleStrip, 1, 12, 3, &[5], 2),
        ),
        (
            "gs_cut",
            wide(InputTopology::TriangleList, 2, 9, -2, &[], 1),
        ),
    ] {
        check(&format!("{gs} {draw:?}"), &draw, gs, &so, SIZES, START);
    }
    let draw = wide(InputTopology::TriangleStrip, 2, 15, 4, &[6], 2);
    let ran = run(&draw, Made::Culled("vs_cull", None), SIZES, START).expect("vs_cull");
    compare_drawn(
        "vs_cull wide",
        &culled(&draw),
        &ran.drawn.expect("a final draw"),
        4,
    );
}

/// Runs `draw` through `vs_store_raw` alone, which stores each vertex's number at its own word of
/// a raw buffer: the buffer's words afterwards (it starts at [`UNWRITTEN`]).
fn stored(draw: &Draw) -> Result<Vec<u32>, StageError> {
    let mut b = device();
    let vs = program("vs_store_raw.dxbc", &vertex_key());
    let mut stages = Stages::stored(&mut b, &vs, None)?;
    let words = 64u64;
    let raw = buffer(
        &mut b,
        &vec![0xcd; 4 * words as usize],
        BufferUsage::STORAGE,
    );
    let entries: Vec<_> = vs
        .reflection
        .bindings
        .iter()
        .map(|r| {
            assert!(r.added.is_none() && r.set == 0, "{r:?}");
            BindingEntry {
                binding: r.binding,
                stages: StageSet::COMPUTE,
                resource: BindingResource::StorageBuffer {
                    range: BufferRange {
                        buffer: &raw,
                        offset: 0,
                        size: 4 * words,
                    },
                    writable: true,
                },
            }
        })
        .collect();
    let set = b.create_binding_set(&entries).unwrap();
    let base = match &draw.indexed {
        Some((_, base)) => *base,
        None => draw.first as i32,
    };
    let mut helpers = vec![0u8; vs.reflection.helper_size as usize];
    for h in &vs.reflection.helpers {
        let at = h.offset as usize;
        if let HelperValue::DrawBase = h.value {
            helpers[at..at + 4].copy_from_slice(&(base as u32).to_le_bytes());
            helpers[at + 4..at + 8].copy_from_slice(&draw.first_instance.to_le_bytes());
        }
    }
    let helper_buffer = buffer(&mut b, &helpers, BufferUsage::UNIFORM);
    let helper_set = (!helpers.is_empty()).then(|| {
        b.create_binding_set(&[BindingEntry {
            binding: ShaderStage::Compute.helper_binding(),
            stages: StageSet::COMPUTE,
            resource: BindingResource::UniformBuffer(BufferRange {
                buffer: &helper_buffer,
                offset: 0,
                size: helpers.len() as u64,
            }),
        }])
        .unwrap()
    });
    let range = DrawRange::Vertices {
        first: draw.first,
        count: draw.count,
        first_instance: draw.first_instance,
        instances: draw.instances,
    };
    stages.run(
        &mut b,
        &StageDraw {
            vertex_sets: [Some(&set), None, None, helper_set.as_ref()],
            geometry_sets: [None; 4],
            index: None,
            topology: draw.topology,
            range,
            stream_output: None,
        },
    )?;
    let got = read(&mut b, &raw, 4 * words);
    assert_eq!(b.status(), DeviceStatus::Ok);
    // It writes no cull distance, so its records are drawn whole.
    assert_eq!(helper_paths(&mut b), [SlowPath::VertexStorageAsCompute]);
    Ok(got)
}

#[test]
fn a_vertex_shader_writing_storage_runs_for_each_vertex_of_the_draw() {
    for draw in [
        listed_draw(InputTopology::TriangleList, 3, 12, 2),
        listed_draw(InputTopology::LineStrip, 0, 7, 1),
        listed_draw(InputTopology::PointList, 5, 9, 1),
    ] {
        // Each vertex stores its number (counted from the draw's first, as Direct3D's leave the
        // bases out) at its own word; no other word is written.
        let want: Vec<u32> = (0..64)
            .map(|w| if w < draw.count { w } else { UNWRITTEN })
            .collect();
        assert_eq!(stored(&draw), Ok(want), "vs_store_raw {draw:?}");
    }
    // Adjacency is refused by name: Direct3D runs no adjacent vertex of a primitive it draws without.
    let draw = listed_draw(InputTopology::TriangleListAdjacency, 0, 12, 1);
    assert_eq!(
        stored(&draw),
        Err(StageError::Unsupported("VertexStorageAdjacency"))
    );
}

#[test]
fn aliased_lines_are_drawn_as_two_triangles_with_the_first_vertexs_flat_values() {
    for draw in [
        listed_draw(InputTopology::LineList, 1, 14, 2),
        listed_draw(InputTopology::LineStrip, 0, 9, 1),
    ]
    .into_iter()
    .flat_map(|draw| [Route::Helper, Route::Replay].map(|route| (route, draw.clone())))
    {
        let (route, draw) = draw;
        let name = format!("{route:?} vs_line aliased {draw:?}");
        let ran = run_on(route, &draw, Made::Aliased, SIZES, START)
            .unwrap_or_else(|e| panic!("{name}: {e}"));
        let drawn = ran.drawn.expect("a final draw");
        let lines = line_ends(&draw);
        assert_eq!(drawn.len(), 2 * lines.len(), "{name}: two triangles a line");
        for (i, ([a, _], pair)) in lines.iter().zip(drawn.as_chunks::<2>().0).enumerate() {
            assert!(
                pair.iter().flatten().all(|c| c.ids[0] == a.ids[0]),
                "{name}: line {i}: {pair:?}"
            );
        }
    }
}

#[test]
fn the_line_route_takes_lines_alone() {
    for (made, topology) in [
        (Made::Lines, InputTopology::TriangleList),
        (Made::Lines, InputTopology::PointList),
        (Made::Aliased, InputTopology::TriangleStrip),
    ] {
        let draw = listed_draw(topology, 0, 12, 1);
        for route in [Route::Helper, Route::Replay] {
            assert_eq!(
                run_on(route, &draw, made, SIZES, START).map(|_| ()),
                Err(StageError::Unsupported("AntialiasedLinesTopology")),
                "{route:?} {topology:?}"
            );
        }
    }
}

#[test]
fn a_geometry_shader_writing_a_layer_selects_its_primitives_per_layer() {
    let mut b = device();
    let vs = program("vs_geometry.dxbc", &vertex_key());
    for (gs, selects) in [
        ("gs_numbered_layer", true),
        ("gs_layers", true),
        ("gs_cut", false),
    ] {
        let g = linked(gs, VariantKey::default());
        let stages = Stages::new(&mut b, &vs, Some(&g), None).expect(gs);
        assert_eq!(stages.selects(), selects, "{gs}");
    }
}

#[test]
fn tessellation_stages_refuse_what_direct3d_refuses() {
    let mut b = device();
    let plain = VariantKey::default();
    let vs = program("vs_patch.dxbc", &plain);
    let hull = program("hs_line_integer_line.dxbc", &plain);
    // A domain shader of another domain than its hull shader's: Direct3D refuses the pair.
    let tri = program("ds_tri.dxbc", &plain);
    let gs = program("gs_tess_line.dxbc", &plain);
    for gs in [None, Some(&gs)] {
        let made = Stages::tessellated_with(&mut b, &vs, &hull, &tri, gs, None);
        assert_eq!(made.map(|_| ()), Err(StageError::Declaration));
    }
    // Stream output from a domain shader writing cull distances, with no geometry shader.
    let culling = program("ds_line_cull.dxbc", &plain);
    let so = declaration();
    assert_eq!(
        Stages::tessellated_with(&mut b, &vs, &hull, &culling, None, Some(&so)).map(|_| ()),
        Err(StageError::Unsupported("DomainCullDistanceStreamOutput"))
    );
}

#[test]
fn a_tessellated_draw_alone_draws_the_tessellators_indices_indirectly() {
    // Without a geometry shader, stream output or cull distances after it, the domain program runs in
    // the final draw: an indexed indirect draw whose arguments (WebGPU's drawIndexedIndirect: index
    // count, instance count, first index, base vertex, first instance) hold every isoline segment's
    // two indices, once, from past the tessellator's index header of four words (`TessellatedDraw`).
    let factors: [[u32; 2]; 4] = [[1, 1], [2, 4], [4, 2], [1, 8]];
    let mut b = device();
    let plain = VariantKey::default();
    let vs = program("vs_patch.dxbc", &plain);
    let hull = program("hs_line_integer_line.dxbc", &plain);
    let domain = program("ds_line.dxbc", &plain);
    let mut stages = Stages::tessellated(&mut b, &vs, &hull, &domain).unwrap();
    let mut constants = vec![0u8; 64 * 16];
    for (p, f) in factors.iter().enumerate() {
        for (i, v) in f.iter().enumerate() {
            constants[p * 32 + i * 4..][..4].copy_from_slice(&(*v as f32).to_le_bytes());
        }
    }
    let constant_buffer = buffer(&mut b, &constants, BufferUsage::UNIFORM);
    let mut by_set: [Vec<BindingEntry<'_, Device>>; 4] = Default::default();
    for r in &hull.reflection.bindings {
        by_set[r.set as usize].push(BindingEntry {
            binding: r.binding,
            stages: StageSet::COMPUTE,
            resource: BindingResource::UniformBuffer(BufferRange {
                buffer: &constant_buffer,
                offset: 0,
                size: constants.len() as u64,
            }),
        });
    }
    let hull_sets = by_set.map(|e| (!e.is_empty()).then(|| b.create_binding_set(&e).unwrap()));
    let draw = StageDraw {
        vertex_sets: [None; 4],
        geometry_sets: hull_sets.each_ref().map(Option::as_ref),
        index: None,
        topology: InputTopology::PatchList(1),
        range: DrawRange::Vertices {
            first: 0,
            count: factors.len() as u32,
            first_instance: 0,
            instances: 1,
        },
        stream_output: None,
    };
    let later = DomainSets {
        domain_sets: [None; 4],
        geometry_sets: [None; 4],
    };
    // Its draws go through `run`: the other stages' sets are for a helper running the domain stage.
    assert!(matches!(
        stages.run_after_domain(&mut b, &draw, &later),
        Err(StageError::Convert(_))
    ));
    let last = stages.run(&mut b, &draw).unwrap().expect("a final draw");
    let tessellated = last.tessellated.as_ref().expect("a tessellated draw");
    let segments: u32 = factors.iter().map(|[d, n]| d * n).sum();
    assert_eq!(
        read(&mut b, &tessellated.arguments, 20),
        [2 * segments, 1, 4, 0, 0]
    );
    // The most indices four patches of the hull shader's largest factor, 64, can make, from the buffer's start;
    // and the domain program's patches and points whole: the patches' header, whose first word is a patch's
    // words, then the patches, and four words for each point there can be.
    let (points, indices) = tess::PATCH_BOUND;
    assert_eq!((last.count, last.index_offset), (4 * indices, Some(0)));
    let patches = &tessellated.patches;
    let words = read(&mut b, &patches.buffer, 4)[0];
    assert_eq!(
        (patches.offset, patches.size),
        (0, 4 * u64::from(tess::HEADER_WORDS + 4 * words))
    );
    assert_eq!(tessellated.points.offset, 0);
    assert!(tessellated.points.size >= 16 * 4 * u64::from(points));
    assert_eq!(b.status(), DeviceStatus::Ok);
}

#[test]
fn eight_bit_indices_are_refused_by_name() {
    // Direct3D's index buffers hold 16- or 32-bit indices; the helper reads whole words and names
    // an 8-bit format (OpenGL's) it does not take.
    let mut b = device();
    let vs = program("vs_geometry.dxbc", &vertex_key());
    let gs = linked("gs_cut", VariantKey::default());
    let so = declaration();
    let mut stages = Stages::new(&mut b, &vs, Some(&gs), Some(&so)).unwrap();
    let indices = buffer(
        &mut b,
        &[0u8; 64],
        BufferUsage::INDEX | BufferUsage::STORAGE,
    );
    let got = stages.run(
        &mut b,
        &StageDraw {
            vertex_sets: [None; 4],
            geometry_sets: [None; 4],
            index: Some(StageIndex {
                buffer: &indices,
                size: 64,
                offset: 0,
                format: IndexFormat::U8,
            }),
            topology: InputTopology::TriangleList,
            range: DrawRange::Indexed {
                first: 0,
                count: 9,
                base_vertex: 0,
                first_instance: 0,
                instances: 1,
            },
            stream_output: None,
        },
    );
    assert_eq!(
        got.map(|_| ()),
        Err(StageError::Unsupported("StageIndexU8"))
    );
}

#[test]
fn a_tessellated_draw_takes_patches() {
    // A hull shader reads patches: a draw of another topology gives it nothing it takes.
    let mut b = device();
    let plain = VariantKey::default();
    let vs = program("vs_patch.dxbc", &plain);
    let hull = program("hs_tri_integer_ccw.dxbc", &plain);
    let domain = program("ds_tri.dxbc", &plain);
    let mut stages = Stages::tessellated(&mut b, &vs, &hull, &domain).unwrap();
    for topology in [
        InputTopology::TriangleList,
        InputTopology::PointList,
        InputTopology::LineStrip,
    ] {
        let draw = StageDraw {
            vertex_sets: [None; 4],
            geometry_sets: [None; 4],
            index: None,
            topology,
            range: DrawRange::Vertices {
                first: 0,
                count: 6,
                first_instance: 0,
                instances: 1,
            },
            stream_output: None,
        };
        assert_eq!(
            stages.run(&mut b, &draw).map(|_| ()),
            Err(StageError::TopologyMismatch),
            "{topology:?}"
        );
    }
}

/// Draws `last` as a front draws it, with the helper's vertex program and a pixel program writing a
/// colour, into a target of 16 by 16 pixels: the device takes the draw (its buffer as vertex stream
/// and index buffer, by the layout) without an error.
fn draw_final<B: Gpu>(
    b: &mut B,
    passthrough: &wcontainers_gpu::shader::ShaderModule,
    layout: &VertexLayoutDesc,
    last: &FinalDraw<B>,
) {
    use wcontainers_gpu::draw::{ColorAttachment, DrawCall, LoadOp, PassDesc, StoreOp};
    use wcontainers_gpu::format::Format;
    use wcontainers_gpu::resource::{
        TextureDesc, TextureDimension, TextureUsage, TextureViewDesc, ViewDimension,
    };
    use wcontainers_gpu::shader::{Program, ShaderModule};
    const SIDE: u32 = 16;
    let vertex = b.create_shader(passthrough).unwrap();
    let pixel = ShaderModule::from_wgsl(
        "@fragment fn fs() -> @location(0) vec4<f32> { return vec4<f32>(1.0); }",
        "fs",
        ShaderStage::Fragment,
    )
    .unwrap();
    let fragment = b.create_shader(&pixel).unwrap();
    let program = b
        .create_program(&Program::Render {
            vertex: &vertex,
            fragment: Some(&fragment),
        })
        .unwrap();
    let vertex_layout = b.create_vertex_layout(layout).unwrap();
    let (blend, depth_stencil, raster) = draw_states(b);
    let target = b
        .create_texture(&TextureDesc {
            dimension: TextureDimension::D2,
            format: Format::Rgba8Unorm,
            width: SIDE,
            height: SIDE,
            depth_or_layers: 1,
            mip_levels: 1,
            samples: 1,
            usage: TextureUsage::RENDER,
            cube: false,
            reinterpret: false,
        })
        .unwrap();
    let view = b
        .create_view(
            &target,
            &TextureViewDesc {
                format: Format::Rgba8Unorm,
                dimension: ViewDimension::D2,
                base_mip: 0,
                mip_count: 1,
                base_layer: 0,
                layer_count: 1,
                stencil: false,
            },
        )
        .unwrap();
    let mut pass = PassDesc {
        colors: Default::default(),
        depth: None,
        empty: None,
        occlusion: None,
    };
    pass.colors[0] = Some(ColorAttachment {
        view: &view,
        depth_slice: 0,
        resolve: None,
        load: LoadOp::Clear([0; 4]),
        store: StoreOp::Store,
    });
    b.begin_pass(&pass);
    let range = match last.index_offset {
        Some(_) => DrawRange::Indexed {
            first: 0,
            count: last.count,
            base_vertex: 0,
            first_instance: 0,
            instances: 1,
        },
        None => DrawRange::Vertices {
            first: 0,
            count: last.count,
            first_instance: 0,
            instances: 1,
        },
    };
    // A tessellated draw takes no vertex buffer: its indices from the start of the tessellator's
    // index words, its counts from its arguments.
    let streams = [Some(VertexBinding {
        buffer: &last.buffer,
        offset: 0,
    })];
    let (vertex_buffers, index_offset, range) = match &last.tessellated {
        Some(t) => (
            &[][..],
            Some(0),
            DrawRange::IndexedIndirect {
                args: &t.arguments,
                offset: 0,
            },
        ),
        None => (&streams[..], last.index_offset, range),
    };
    b.draw(&DrawCall {
        program: &program,
        blend: &blend,
        depth_stencil: &depth_stencil,
        raster: &raster,
        vertex_layout: &vertex_layout,
        bindings: [None; 4],
        vertex_buffers,
        index: index_offset.map(|offset| IndexBinding {
            buffer: &last.buffer,
            offset,
            format: IndexFormat::U32,
        }),
        topology: last.topology,
        // Strips restart at the largest index; a list has no restart (WebGPU's strip index format).
        restart: matches!(last.topology, Topology::LineStrip | Topology::TriangleStrip),
        viewports: &[Viewport {
            x: 0,
            y: 0,
            width: (SIDE as f32).to_bits(),
            height: (SIDE as f32).to_bits(),
            min_depth: 0,
            max_depth: 1.0f32.to_bits(),
        }],
        scissors: &[],
        blend_constant: [0; 4],
        stencil_reference: [0; 2],
        immediates: &[],
        range,
    });
    b.end_pass();
    let _ = b.submit();
    assert_eq!(b.status(), DeviceStatus::Ok, "the final draw drawn");
}

/// The states of a draw that writes every colour, tests no depth, culls nothing and takes flat
/// values from the first vertex.
fn draw_states<B: Gpu>(b: &mut B) -> (B::Blend, B::DepthStencil, B::Raster) {
    use wcontainers_gpu::state::{
        BlendDesc, ColorWrites, CullMode, DepthStencilDesc, FillMode, FrontFace, RasterDesc,
        RenderTargetBlend,
    };
    let blend = b
        .create_blend(&BlendDesc {
            targets: [RenderTargetBlend {
                blend: None,
                writes: ColorWrites::all(),
            }; 8],
            same_for_all: true,
            alpha_to_coverage: false,
            logic_op: None,
        })
        .unwrap();
    let depth_stencil = b
        .create_depth_stencil(&DepthStencilDesc {
            depth_compare: None,
            depth_write: false,
            stencil: None,
            stencil_read_mask: [0xff; 2],
            stencil_write_mask: [0xff; 2],
            depth_bounds: None,
        })
        .unwrap();
    let raster = b
        .create_raster(&RasterDesc {
            fill: FillMode::Solid,
            cull: CullMode::None,
            front: FrontFace::Clockwise,
            depth_bias: 0,
            depth_bias_slope: 0,
            depth_bias_clamp: 0,
            depth_clip: true,
            scissor: false,
            line_width: 1.0f32.to_bits(),
            provoking: ProvokingVertex::First,
            depth_minus_one: false,
            sample_mask: !0,
        })
        .unwrap();
    (blend, depth_stencil, raster)
}

/// The least capture limit (`Limits::capture_components`, from 4 to 128) a replay route is made
/// under by `make`: below it the route is refused for its records (`GeometryReplayComponents`), at
/// and above it made.
fn least_capture(make: impl Fn(&mut Recorder) -> Result<(), StageError>) -> u32 {
    let mut least = None;
    for limit in 4..=128 {
        let mut caps = <Recorder as StandaloneGpu>::new(RecorderConfig { caps: None })
            .expect("a recording back end")
            .caps()
            .clone();
        caps.limits.capture_components = limit;
        let mut b = <Recorder as StandaloneGpu>::new(RecorderConfig { caps: Some(caps) })
            .expect("a recording back end");
        match make(&mut b) {
            Ok(()) => {
                least.get_or_insert(limit);
            }
            Err(StageError::Unsupported("GeometryReplayComponents")) => {
                assert_eq!(least, None, "refused at {limit}, made under less");
            }
            Err(other) => panic!("{other:?} at {limit}"),
        }
    }
    least.expect("made under some limit")
}

/// A vertex's record: its position, each output location and its clip distances, four components a
/// slot (`StreamedPrograms::slots`).
fn record_slots(vs: &Converted) -> u32 {
    let outputs = &vs.reflection.outputs;
    let locations = outputs.iter().filter(|v| v.system.is_none()).count() as u32;
    let clips: u32 = outputs
        .iter()
        .filter(|v| v.system == Some(SystemValue::ClipDistance))
        .map(|v| v.mask.count_ones())
        .sum();
    1 + locations + clips.div_ceil(4)
}

/// A replay route is made exactly when the capture holds what it captures, four components a slot:
/// stream output from a vertex shader alone its vertex's record, and antialiased lines the record
/// and one slot more, the rectangle's corner the line replay adds.
#[test]
fn replay_routes_are_made_exactly_when_the_capture_holds_their_records() {
    let key = VariantKey {
        draw_base: DrawBaseSource::Helpers,
        ..Default::default()
    };
    let so = declaration();
    let vs = program("vs_geometry.dxbc", &key);
    let streamed = least_capture(|b| GeometryReplay::streamed(b, &vs, &so).map(|_| ()));
    assert_eq!(streamed, 4 * record_slots(&vs), "stream output");
    let vs = program("vs_line.dxbc", &key);
    let pixel = pixel_key(Made::Lines, &vs);
    let lines = least_capture(|b| GeometryReplay::antialiased_lines(b, &vs, &pixel).map(|_| ()));
    assert_eq!(lines, 4 * (record_slots(&vs) + 1), "antialiased lines");
    // A geometry shader: the larger of the record it reads (`gs_quads` its position and two values) and the one it
    // writes, which ends with a word saying whether its primitive is whole.
    let gs = program(
        "gs_quads.dxbc",
        &VariantKey {
            flags: VariantFlags::GEOMETRY_REPLAY,
            ..Default::default()
        },
    );
    let quads = program("vs_geometry.dxbc", &key);
    let least = least_capture(|b| GeometryReplay::new(b, &quads, &gs, None).map(|_| ()));
    let written = record_slots(&gs);
    assert_eq!(written, 3);
    assert_eq!(least, 4 * written + 1, "a geometry shader");
    // Primitive numbers: the record with the number's slot (`ReplayedPrimitivePrograms::drawn_slots`).
    let pixel = pixel_key(Made::Numbered, &vs);
    let numbered =
        least_capture(|b| GeometryReplay::primitive_numbered(b, &vs, &pixel).map(|_| ()));
    assert_eq!(numbered, 4 * (record_slots(&vs) + 1), "primitive numbers");
    // Cull distances: the record with its cull distances' slots.
    let vs = linked("vs_cull", key);
    let culls: u32 = vs
        .reflection
        .outputs
        .iter()
        .filter(|v| v.system == Some(SystemValue::CullDistance))
        .map(|v| v.mask.count_ones())
        .sum();
    assert!(culls > 0);
    let culled = least_capture(|b| GeometryReplay::culled(b, &vs).map(|_| ()));
    assert_eq!(
        culled,
        4 * (record_slots(&vs) + culls.div_ceil(4)),
        "cull distances"
    );
}

/// On the replay route too, a draw of no whole primitive or of no instance makes nothing: no
/// stream output is written and nothing is drawn.
#[test]
fn a_replayed_draw_of_no_whole_primitive_or_no_instance_makes_nothing() {
    let so = declaration();
    for (gs, draw) in [
        ("gs_cut", listed_draw(InputTopology::TriangleList, 0, 2, 1)),
        ("gs_cut", listed_draw(InputTopology::TriangleStrip, 0, 2, 1)),
        ("gs_cut", listed_draw(InputTopology::TriangleList, 0, 9, 0)),
        ("gs_lines", listed_draw(InputTopology::LineStrip, 0, 1, 1)),
        ("", listed_draw(InputTopology::TriangleList, 0, 2, 1)),
    ] {
        let name = format!("{gs} {draw:?}");
        let ran = run_on(
            Route::Replay,
            &draw,
            Made::Geometry(gs, Some(&so)),
            SIZES,
            START,
        )
        .unwrap_or_else(|e| panic!("{name}: {e}"));
        assert!(ran.drawn.is_none(), "{name}");
        let (words, filled) = ran.streamed.expect("stream output");
        let mut start = vec![0; STREAM_FILLED_WORDS];
        start[..STREAM_BUFFERS].copy_from_slice(&START);
        assert_eq!(filled, start, "{name}");
        assert!(words.iter().flatten().all(|&w| w == UNWRITTEN), "{name}");
    }
}

/// Makes the first value `converted` passes at a location the size of its points.
fn sized_points(converted: &mut Converted) {
    use naga::{Binding, BuiltIn, TypeInner};
    let module = &mut converted.modules[0].module;
    let types: Vec<_> = module.types.iter().map(|(h, t)| (h, t.clone())).collect();
    let result = module.entry_points[0].function.result.as_ref();
    let result = result.expect("outputs").ty;
    let (_, mut ty) = types
        .into_iter()
        .find(|(h, _)| *h == result)
        .expect("a type");
    let TypeInner::Struct { members, .. } = &mut ty.inner else {
        panic!("{ty:?}")
    };
    let located = |m: &&mut naga::StructMember| matches!(m.binding, Some(Binding::Location { .. }));
    let first = members.iter_mut().find(located).expect("a location");
    first.binding = Some(Binding::BuiltIn(BuiltIn::PointSize));
    module.types.replace(result, ty);
}

/// What each route refuses when it is made: no stage to run; a declaration of a stream a vertex shader does not write;
/// a geometry shader that takes other primitives than the tessellator before it makes; and on the replay route a
/// geometry shader without its replay form, or one whose replay form GLSL ES cannot declare.
#[test]
fn routes_refuse_what_they_cannot_run_when_they_are_made() {
    let mut b = device();
    // The device numbers every object asked of it: what the programs alone refuse asks for none.
    let asked = format!("{b:?}");
    let vs = program("vs_geometry.dxbc", &vertex_key());
    let malformed = |what: &str| Err(StageError::Convert(ConvertError::Malformed(what.into())));
    let made = Stages::new(&mut b, &vs, None, None).map(|_| ());
    assert_eq!(made, malformed("the stage helper without work"));
    let mut second = declaration();
    second.entries[1].stream = 1;
    second.entries[1].slot = 2;
    let refused = Err(StageError::Declaration);
    // Nor a gap of that stream, which names no value.
    let mut gap = declaration();
    let of = StreamOutputEntry {
        stream: 1,
        semantic: None,
        slot: 2,
        ..gap.entries[0].clone()
    };
    gap.entries.push(of);
    let culling = linked("vs_cull", vertex_key());
    for declared in [&second, &gap] {
        let made = Stages::new(&mut b, &vs, None, Some(declared)).map(|_| ());
        assert_eq!(made, refused);
        let made = Stages::culled(&mut b, &culling, Some(declared)).map(|_| ());
        assert_eq!(made, refused);
    }
    // The tessellator's lines are no geometry shader's points or triangles.
    let plain = VariantKey::default();
    let [patch, hull, domain] = ["vs_patch", "hs_line_integer_line", "ds_line"]
        .map(|name| program(&format!("{name}.dxbc"), &plain));
    for gs in ["gs_tess_point", "gs_tess_tri"] {
        let gs_program = program(&format!("{gs}.dxbc"), &plain);
        let gs_program = Some(&gs_program);
        let made = Stages::tessellated_with(&mut b, &patch, &hull, &domain, gs_program, None);
        let want = Err(StageError::TopologyMismatch);
        assert_eq!(made.map(|_| ()), want, "{gs}");
    }
    // Clip and cull distances its domain shader does not write, to a geometry shader reading them.
    let unsupported = |what| Err(StageError::Convert(ConvertError::Unsupported(what)));
    let [hull, domain] = ["hs_tri_integer_ccw.dxbc", "ds_tri.dxbc"].map(|n| program(n, &plain));
    let gs = linked("gs_distances", plain.clone());
    let made = Stages::tessellated_with(&mut b, &patch, &hull, &domain, Some(&gs), None);
    assert_eq!(made.map(|_| ()), unsupported("GeometryDistancesRead"));
    // Stream output of a domain shader writing cull distances, and one of them passing on a value no record holds.
    let mut domain = linked("ds_tri_cull", plain.clone());
    let so = Some(&second);
    let made = Stages::tessellated_with(&mut b, &patch, &hull, &domain, None, so);
    let want = Err(StageError::Unsupported("DomainCullDistanceStreamOutput"));
    assert_eq!(made.map(|_| ()), want);
    sized_points(&mut domain);
    let made = Stages::tessellated(&mut b, &patch, &hull, &domain);
    assert_eq!(made.map(|_| ()), unsupported("VertexOutputForGeometry"));
    assert_eq!((format!("{b:?}"), b.held()), (asked, 0));
    assert_eq!(b.status(), DeviceStatus::Ok);

    let mut r = <Traced<Recorder> as StandaloneGpu>::new(TracedConfig {
        inner: RecorderConfig { caps: None },
        file: None,
    })
    .expect("a recording back end");
    let vs = program("vs_geometry.dxbc", &VariantKey::default());
    for declared in [&second, &gap] {
        let made = GeometryReplay::streamed(&mut r, &vs, declared).map(|_| ());
        assert_eq!(made, refused);
    }
    let gs = program("gs_cut.dxbc", &plain);
    let made = GeometryReplay::new(&mut r, &vs, &gs, None).map(|_| ());
    assert_eq!(
        made,
        malformed("a geometry shader converted without its replay form")
    );
    let replayed = VariantKey {
        flags: VariantFlags::GEOMETRY_REPLAY,
        ..Default::default()
    };
    let bytes =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/own/gs_rows_lines.dxil");
    let bytes = std::fs::read(bytes).expect("gs_rows_lines.dxil");
    let gs = convert(Source::Dxil(&bytes), &replayed, None).expect("gs_rows_lines.dxil");
    let made = GeometryReplay::new(&mut r, &vs, &gs, None).map(|_| ());
    assert_eq!(
        made,
        Err(StageError::Unsupported("GeometryReplayArrayOfArrays"))
    );
    assert_eq!(r.held(), 0);
    assert_eq!(r.inner().violations(), Vec::<String>::new());
}

/// A line route is run with its viewport and no other is; one by the aliased rule, whose lines' ends are places in
/// the viewport, not without its corner.
#[test]
fn the_line_routes_viewport_is_given_to_them_alone() {
    let viewport = "the viewport's size, given to the line route alone";
    let origin = "the antialiased line route run by a helper made for none";
    let refused = |what: &str| Err(StageError::Convert(ConvertError::Malformed(what.into())));
    fn range<'a, B: Gpu>() -> DrawRange<'a, B> {
        DrawRange::Vertices {
            first: 0,
            count: 4,
            first_instance: 0,
            instances: 1,
        }
    }
    let mut b = device();
    let vs = program("vs_line.dxbc", &vertex_key());
    let call = StageDraw {
        vertex_sets: [None; 4],
        geometry_sets: [None; 4],
        index: None,
        topology: InputTopology::LineList,
        range: range(),
        stream_output: None,
    };
    let key = pixel_key(Made::Aliased, &vs);
    let mut lines = Stages::antialiased_lines(&mut b, &vs, &key).expect("made");
    let ran = lines.run(&mut b, &call).map(|_| ());
    assert_eq!(ran, refused(viewport));
    let ran = lines.run_antialiased_lines(&mut b, &call, LINE_VIEWPORT);
    assert_eq!(ran.map(|_| ()), refused(origin));
    let key = pixel_key(Made::Numbered, &vs);
    let mut numbered = Stages::primitive_numbered(&mut b, &vs, &key).expect("made");
    let ran = numbered.run_lines(&mut b, &call, &aliased_viewport());
    assert_eq!(ran.map(|_| ()), refused(viewport));

    let mut r =
        <Recorder as StandaloneGpu>::new(RecorderConfig { caps: None }).expect("a recorder");
    let plain = VariantKey {
        draw_base: DrawBaseSource::Helpers,
        ..Default::default()
    };
    let vs = program("vs_line.dxbc", &plain);
    let layout = r.create_vertex_layout(&drawn_layout()).expect("a layout");
    let call = || ReplayDraw {
        vertex_sets: [None; 4],
        vertex_layout: &layout,
        vertex_buffers: &[],
        index: None,
        immediates: &[],
        geometry_sets: [None; 4],
        topology: InputTopology::LineList,
        range: range(),
        stream_output: None,
    };
    let key = pixel_key(Made::Aliased, &vs);
    let mut lines = GeometryReplay::antialiased_lines(&mut r, &vs, &key).expect("made");
    let ran = lines.run(&mut r, call()).map(|_| ());
    assert_eq!(ran, refused(viewport));
    let ran = lines.run_antialiased_lines(&mut r, call(), LINE_VIEWPORT);
    assert_eq!(ran.map(|_| ()), refused(origin));
    let key = pixel_key(Made::Numbered, &vs);
    let mut numbered = GeometryReplay::primitive_numbered(&mut r, &vs, &key).expect("made");
    let ran = numbered.run_lines(&mut r, call(), &aliased_viewport());
    assert_eq!(ran.map(|_| ()), refused(viewport));
}

/// Of a geometry shader writing several streams, a draw without stream output draws stream 0.
#[test]
fn a_geometry_shader_of_several_streams_draws_the_first() {
    let draw = listed_draw(InputTopology::PointList, 2, 13, 2);
    let mut want = Vec::new();
    for instance in 0..draw.instances {
        for (primitive, input) in assemble(&draw, instance).iter().enumerate() {
            let p = input[0];
            let [first, ..] = emit_streams(&p, primitive as u32);
            want.extend((0..first.len()).map(|i| {
                let mut position = p.position;
                position[0] += i as f32 * SIZE[0];
                vec![Out {
                    position,
                    colour: p.colour,
                    ids: [0; 4],
                }]
            }));
        }
    }
    for route in [Route::Helper, Route::Replay] {
        let ran = run_on(
            route,
            &draw,
            Made::Geometry("gs_streams", None),
            SIZES,
            START,
        )
        .unwrap_or_else(|e| panic!("{route:?}: {e}"));
        let name = format!("{route:?} gs_streams");
        compare_drawn(&name, &want, &ran.drawn.expect("a final draw"), 0);
    }
}

/// Elements of a buffer that is not bound are left out and those of the others written; with none bound nothing is
/// written, no size advances, and the primitives made are counted.
#[test]
fn stream_output_leaves_out_the_buffers_that_are_not_bound() {
    let so = declaration();
    let draw = listed_draw(InputTopology::PointList, 0, 6, 2);
    for route in [Route::Helper, Route::Replay] {
        for (sizes, start) in [
            ([None, SIZES[1], None, None], START),
            ([SIZES[0], None, None, None], [36, 0, 0, 0]),
        ] {
            check_on(route, "one buffer", &draw, "gs_quads", &so, sizes, start);
        }
        for (gs, primitives) in [("gs_quads", 2 * 2 * 6), ("", 2 * 6)] {
            let made = Made::Geometry(gs, Some(&so));
            let ran = run_on(route, &draw, made, [None; 4], [7, 40, 3, 1])
                .unwrap_or_else(|e| panic!("{route:?} {gs}: {e}"));
            let (_, filled) = ran.streamed.expect("the filled words");
            let mut want = vec![0; STREAM_FILLED_WORDS];
            want[..STREAM_BUFFERS].copy_from_slice(&[7, 40, 3, 1]);
            want[STREAM_BUFFERS + 1] = primitives;
            assert_eq!(filled, want, "{route:?} {gs}");
        }
    }
}

/// A declaration of the most elements the stream output program's table holds, 64, writes them all: here a vertex's
/// components one by one, eight times over, into two buffers by turns.
#[test]
fn a_declaration_of_the_most_elements_writes_each() {
    let components = [("TEXCOORD", 2), ("COLOR", 4), ("SV_Position", 2)]
        .into_iter()
        .flat_map(|(semantic, n)| (0..n).map(move |c| (semantic, c)));
    let entries: Vec<StreamOutputEntry> = std::iter::repeat_n(components, 8)
        .flatten()
        .enumerate()
        .map(|(i, (semantic, start))| StreamOutputEntry {
            stream: 0,
            semantic: Some(semantic.into()),
            semantic_index: 0,
            start_component: start,
            component_count: 1,
            slot: (i % 2) as u8,
        })
        .collect();
    assert_eq!(entries.len(), 64);
    let so = StreamOutput {
        entries,
        strides: [128, 128, 0, 0],
    };
    let sizes = [Some(128 * 64), Some(128 * 64), None, None];
    for route in [Route::Helper, Route::Replay] {
        for gs in ["", "gs_quads"] {
            let draw = listed_draw(InputTopology::PointList, 1, 7, 1);
            check_on(route, "64 elements", &draw, gs, &so, sizes, [128, 0, 0, 0]);
        }
    }
}

/// Each API instance of a tessellated draw makes its patches again, numbered from 0 as `SV_PrimitiveID` counts them.
#[test]
fn each_instance_tessellates_its_patches_from_number_zero() {
    // Three patches an instance, and one alone.
    let factors = [[1, 1], [2, 4], [4, 2]];
    for (gs, patches) in [(None, 3), (Some("gs_tess_line"), 3), (None, 1)] {
        let factors = &factors[..patches];
        let once: Vec<Vec<Streamed>> = factors
            .iter()
            .zip(0..)
            .flat_map(|(f, p)| isolines(p, *f, true))
            .collect();
        let ran = tessellate(&Tessellate {
            instances: 5,
            ..Tessellate::of_lines("hs_line_integer_line", "ds_line", gs, factors)
        });
        let (words, filled) = ran.streamed.expect("stream output");
        let made: Vec<Vec<Streamed>> = match gs {
            None => once.clone(),
            Some(_) => once.iter().flat_map(|line| gs_tess_line(line)).collect(),
        };
        let want: Vec<Vec<Streamed>> = std::iter::repeat_n(made, 5).flatten().collect();
        compare_streamed(&format!("five instances, {gs:?}"), &want, &words, &filled);
    }
}

/// The tessellator takes the hull shader's own partitioning: an isoline of detail 1 and density 3 is cut in 3 segments
/// under integer and fractional odd, and in 4 under fractional even.
#[test]
fn a_hull_shaders_partitioning_is_the_tessellators() {
    for (hs, segments) in [
        ("hs_line_integer_line", 3),
        ("hs_line_odd_line", 3),
        ("hs_line_even_line", 4),
    ] {
        let (_, filled) = tessellated(hs, None, &[[1, 3]]);
        assert_eq!(filled[STREAM_BUFFERS + 1], segments, "{hs}");
        assert_eq!(filled[0], 16 * 2 * segments, "{hs}");
    }
}

/// A geometry shader reads the clip and cull distances its domain shader writes, of every point its patches can make: a
/// domain shader writing cull distances runs for that stage, not for the cull route.
#[test]
fn a_geometry_stage_reads_its_domain_stages_distances() {
    let ran = tessellate(&Tessellate::of_lines(
        "hs_line_integer_line",
        "ds_line_measured",
        Some("gs_line_measured"),
        &[[64, 64]; 2],
    ));
    // The last line of the second patch, each point's distances as `ds_line_measured` works them out.
    let last = isolines(1, [64, 64], true).split_off(63 * 64);
    let want: Vec<Vec<Streamed>> = last
        .into_iter()
        .map(|line| {
            let measured = line.iter().map(|s| {
                let [u, v, _] = s.location;
                Streamed {
                    location: [u + 3.0, v + 5.0, u * 2.0 - 9.0],
                    ..*s
                }
            });
            measured.collect()
        })
        .collect();
    let (words, filled) = ran.streamed.expect("stream output");
    compare_streamed("distances", &want, &words, &filled);
    assert_eq!(
        ran.paths,
        [
            SlowPath::GeometryAsCompute,
            SlowPath::StreamOutAsCompute,
            SlowPath::TessellationAsCompute
        ]
    );
}

/// A patch of fewer control points than the hull shader takes gives it none it can run on.
#[test]
fn a_patch_smaller_than_the_hull_shaders_is_refused() {
    let mut b = device();
    let plain = VariantKey::default();
    let [vs, hull, domain] = ["vs_patch", "hs_values_odd_ccw", "ds_values"]
        .map(|name| program(&format!("{name}.dxbc"), &plain));
    let mut stages = Stages::tessellated(&mut b, &vs, &hull, &domain).expect("made");
    let ran = stages.run(
        &mut b,
        &StageDraw {
            vertex_sets: [None; 4],
            geometry_sets: [None; 4],
            index: None,
            topology: InputTopology::PatchList(2),
            range: DrawRange::Vertices {
                first: 0,
                count: 6,
                first_instance: 0,
                instances: 1,
            },
            stream_output: None,
        },
    );
    assert_eq!(ran.map(|_| ()), Err(StageError::TopologyMismatch));
}

/// The geometry shaders [`two_streams`] and [`strip_of_four`] make, as [`Tessellate::gs`] names them.
const TWO_STREAMS: &str = "two streams";
const STRIP: &str = "a strip of four";

/// A geometry shader of points with two streams after `domain`, for the points of a tessellated patch: to the first its
/// patch's number, and to the second two vertices of that number and their own, from 100 on.
fn two_streams(domain: &Converted) -> Converted {
    let text = "
        var<private> patch_number: array<u32, 1>;
        var<private> a: u32;
        var<private> b: vec2<u32>;
        fn emit_a() {}
        fn emit_b() {}
        fn cut() {}
        fn main() {
            a = patch_number[0] * 10u;
            emit_a();
            for (var k = 100u; k < 102u; k++) {
                b = vec2<u32>(patch_number[0], k);
                emit_b();
            }
        }";
    let values = [(true, 0, 0), (true, 1, 1)];
    of_points(domain, text, &values, (GeometryOutput::Points, 2))
}

/// A geometry shader after `domain` that makes a strip of four vertices of each point of a tessellated patch: ten times its
/// patch's number, and the vertex's own.
fn strip_of_four(domain: &Converted) -> Converted {
    let text = "
        var<private> patch_number: array<u32, 1>;
        var<private> a: u32;
        fn emit() {}
        fn cut() {}
        fn main() {
            for (var k = 0u; k < 4u; k++) {
                a = patch_number[0] * 10u + k;
                emit();
            }
        }";
    let made = (GeometryOutput::TriangleStrip, 4);
    of_points(domain, text, &[(true, 0, 0)], made)
}

/// The geometry shader `text` of points after `domain`, whose first variable is the patch's number and whose others are `outputs`
/// (written, their location, their stream); its functions are one that emits for each stream, one that cuts and its main one. It
/// makes `output`, of so many vertices at the most.
fn of_points(
    domain: &Converted,
    text: &str,
    outputs: &[(bool, u32, u32)],
    (output, max_vertices): (GeometryOutput, u32),
) -> Converted {
    let m = naga::front::wgsl::parse_str(text).expect("parses");
    let given = domain.reflection.outputs.iter();
    let mut number = given.filter(|v| v.semantic == "PRIMITIVE");
    let number = number.next().expect("the patch's number").location;
    let read = [(false, number, 0)];
    let values = m.global_variables.iter().zip(read.iter().chain(outputs));
    let values = values.map(
        |((variable, _), &(output, location, stream))| StageVariable {
            variable,
            output,
            place: Place::Location {
                location,
                component: 0,
            },
            stream,
            patch: false,
        },
    );
    let functions: Vec<_> = m.functions.iter().map(|(h, _)| h).collect();
    let [ref emit @ .., cut, main] = functions[..] else {
        panic!("{functions:?}")
    };
    let values = values.collect();
    let program = GeometryProgram {
        main,
        emit: emit.to_vec(),
        cut,
        input: GeometryInput::Points,
        output,
        max_vertices,
        instances: 1,
        values,
    };
    let reflection = Reflection {
        bindings: Vec::new(),
        helpers: Vec::new(),
        ..domain.reflection.clone()
    };
    staged::geometry(m, &program, reflection, &VariantKey::default(), &[5; 32]).expect("made")
}

/// A geometry shader's strips are streamed after tessellation too in Direct3D's order until a front says that the last vertex
/// provokes, and in OpenGL's then.
#[test]
fn strips_made_after_tessellation_are_streamed_in_the_order_asked() {
    use ProvokingVertex::Last;
    let factors = [[1, 1], [2, 4]];
    for (provoking, order) in [
        (None, [0, 1, 2, 1, 3, 2]),
        (Some((Last, Last)), [0, 1, 2, 2, 1, 3]),
    ] {
        let ran = tessellate(&Tessellate {
            provoking,
            ..Tessellate::of_lines("hs_line_integer_point", "ds_line", Some(STRIP), &factors)
        });
        let mut want = Vec::new();
        for (patch, f) in (0..).zip(&factors) {
            for _ in isolines(patch, *f, false) {
                want.extend(order.map(|k| 10 * patch + k));
            }
        }
        let (words, filled) = ran.streamed.expect("stream output");
        assert_eq!(words[..want.len()], want, "{provoking:?}");
        let triangles = want.len() as u32 / 3;
        assert_eq!(filled[0], 12 * triangles);
        assert_eq!(filled[STREAM_BUFFERS..][..2], [triangles; 2]);
    }
}

/// Each stream of a geometry shader after tessellation has the vertices written to it, whatever the patches and points.
#[test]
fn two_streams_after_tessellation_are_each_their_own() {
    let factors = [[1, 1], [2, 4], [1, 3]];
    let ran = tessellate(&Tessellate::of_lines(
        "hs_line_integer_point",
        "ds_line",
        Some(TWO_STREAMS),
        &factors,
    ));
    let (mut first, mut second) = (Vec::new(), Vec::new());
    for (patch, f) in factors.iter().enumerate() {
        for _ in isolines(patch as u32, *f, false) {
            let patch = patch as u32;
            first.push(patch * 10);
            second.extend([patch, 100, patch, 101]);
        }
    }
    let (words, filled) = ran.streamed.expect("stream output");
    assert_eq!(words[..first.len()], first);
    assert_eq!(ran.other[..second.len()], second);
    let mut want = vec![0; STREAM_FILLED_WORDS];
    let points = first.len() as u32;
    want[..2].copy_from_slice(&[4 * points, 16 * points]);
    want[STREAM_BUFFERS..STREAM_BUFFERS + 4].copy_from_slice(&[
        points,
        points,
        2 * points,
        2 * points,
    ]);
    assert_eq!(filled, want);
    assert!(
        words[first.len()..]
            .iter()
            .chain(&ran.other[second.len()..])
            .all(|&w| w == UNWRITTEN)
    );
}

/// Every object, ring write, dispatch and capture a helper asks of its device may be refused, a device out of memory
/// refusing at any one: the helper gives that refusal, and leaves no object of its making, nor of its draw once destroyed.
#[test]
fn a_device_refusing_any_call_of_a_helper_is_left_nothing() {
    let so = declaration();
    let strip = Draw {
        indexed: Some((indices(0, 12, 0, &[4]), 0)),
        ..listed_draw(InputTopology::TriangleStrip, 0, 12, 1)
    };
    let list = |topology| listed_draw(topology, 0, 6, 1);
    let points = list(InputTopology::PointList);
    let lines = list(InputTopology::LineList);
    let triangles = list(InputTopology::TriangleList);
    for (what, draw, made) in [
        ("streamed", &points, Made::Geometry("gs_quads", Some(&so))),
        ("a strip", &strip, Made::Geometry("gs_cut", None)),
        ("culled", &triangles, Made::Culled("vs_cull", Some(&so))),
        ("culls", &triangles, Made::Geometry("gs_cull_points", None)),
        (
            "turned",
            &points,
            Made::Turned("gs_quads", ProvokingVertex::Last, ProvokingVertex::First),
        ),
        ("numbered", &lines, Made::Numbered),
        ("lines", &lines, Made::Aliased),
    ] {
        let calls = each_call_refused(|| run_on(Route::Helper, draw, made, SIZES, START));
        // At least two programs and a dispatch of each: a shader, a program, values and a set.
        assert!(calls >= 10, "{what}: {calls} calls");
    }
}

/// As above, of a tessellated helper: more calls than its vertex, hull and tessellator's programs and their five
/// dispatches make.
fn refused_tessellated(ds: &str, gs: Option<&str>, streamed: bool) {
    let calls = each_call_refused(|| {
        try_tessellate(&Tessellate {
            streamed,
            ..Tessellate::of_lines("hs_line_integer_line", ds, gs, &[[2, 3]])
        })
    });
    assert!(calls >= 16, "{calls} calls");
}

#[test]
fn a_device_refusing_any_call_of_a_tessellated_helper_is_left_nothing() {
    refused_tessellated("ds_line", None, false);
}

#[test]
fn a_device_refusing_any_call_of_a_tessellated_geometry_stage_is_left_nothing() {
    refused_tessellated("ds_line", Some("gs_tess_line"), true);
}

#[test]
fn a_device_refusing_any_call_of_a_culling_domain_stage_is_left_nothing() {
    refused_tessellated("ds_line_cull", None, false);
}

/// As above on the replay route, its captures and read backs among them.
#[test]
fn a_device_refusing_any_call_of_a_replay_is_left_nothing() {
    let so = declaration();
    let strip = Draw {
        indexed: Some((indices(0, 12, 0, &[4]), 0)),
        ..listed_draw(InputTopology::TriangleStrip, 0, 12, 1)
    };
    let list = |topology| listed_draw(topology, 0, 6, 1);
    let points = list(InputTopology::PointList);
    let lines = list(InputTopology::LineList);
    let triangles = list(InputTopology::TriangleList);
    for (what, draw, made) in [
        (
            "a geometry shader",
            &points,
            Made::Geometry("gs_quads", Some(&so)),
        ),
        ("a strip", &strip, Made::Geometry("gs_cut", None)),
        ("streamed", &triangles, Made::Geometry("", Some(&so))),
        ("culled", &triangles, Made::Culled("vs_cull", None)),
        ("numbered", &lines, Made::Numbered),
        ("lines", &lines, Made::Aliased),
    ] {
        let calls = each_call_refused(|| run_on(Route::Replay, draw, made, SIZES, START));
        // A program and the three states, then the capture and its buffer.
        assert!(calls >= 7, "{what}: {calls} calls");
    }
}

/// The stages after the tessellator each read their own constants, no other stage's, and a geometry shader of two
/// instances runs twice a line.
#[test]
fn each_stage_after_the_tessellator_reads_its_own_constants() {
    let factors = [[1, 1], [2, 4]];
    let moves = [[0.25, 0.5, 2.0, 0.0], [4.0, 8.0, 16.0, 0.0]];
    let moved = |s: &Streamed, by: [f32; 4]| Streamed {
        location: std::array::from_fn(|k| s.location[k] + by[k]),
        ..*s
    };
    let lines = factors.iter().zip(0..);
    let lines: Vec<Vec<Streamed>> = lines.flat_map(|(f, p)| isolines(p, *f, true)).collect();
    for gs in [None, Some("gs_line_moved")] {
        let ran = tessellate(&Tessellate {
            moves,
            ..Tessellate::of_lines("hs_line_integer_line", "ds_line_moved", gs, &factors)
        });
        let want: Vec<Vec<Streamed>> = lines
            .iter()
            .map(|l| l.iter().map(|s| moved(s, moves[0])).collect::<Vec<_>>())
            .flat_map(|l| match gs {
                None => vec![l],
                Some(_) => (0..2)
                    .map(|n| {
                        let numbered = l.iter().map(|s| Streamed {
                            primitive: 2 * s.primitive + n,
                            ..moved(s, moves[1])
                        });
                        numbered.collect()
                    })
                    .collect(),
            })
            .collect();
        let (words, filled) = ran.streamed.expect("stream output");
        compare_streamed(&format!("{gs:?}"), &want, &words, &filled);
    }
}

/// Helpers and replays of programs, draws and declarations of every kind, made and run one after another in one process and then again the
/// other way round, each keep to their own: nothing one of them was made with is another's.
#[test]
fn helpers_of_every_kind_keep_to_their_own_one_after_another() {
    let runs: [fn(); 19] = [
        geometry_shaders_of_each_input_primitive_stream_as_direct3d_lists_them,
        stream_output_of_a_vertex_shader_alone_lists_the_draws_primitives,
        geometry_shaders_draw_the_primitives_direct3d_lists_of_them,
        cull_distances_drop_the_primitives_direct3d_drops,
        distances_are_read_where_each_shader_keeps_them,
        geometry_shaders_writing_cull_distances_draw_what_direct3d_keeps,
        each_vertex_of_a_primitive_carries_its_number_to_a_pixel_shader_reading_it,
        isolines_stream_out_as_direct3d_tessellates_them,
        domain_cull_distances_drop_the_tessellated_primitives_direct3d_drops,
        a_geometry_shader_after_tessellation_takes_its_lines_unturned,
        each_stream_writes_its_own_buffers_and_counts_its_own_primitives,
        each_antialiased_line_is_drawn_as_a_rectangle_around_it_with_its_first_vertexs_flat_values,
        aliased_lines_are_drawn_as_two_triangles_with_the_first_vertexs_flat_values,
        a_geometry_shader_writing_a_layer_selects_its_primitives_per_layer,
        a_tessellated_draw_takes_patches,
        a_geometry_shader_of_several_streams_draws_the_first,
        each_instance_tessellates_its_patches_from_number_zero,
        two_streams_after_tessellation_are_each_their_own,
        the_replay_route_streams_out_and_draws_what_direct3d_lists,
    ];
    for run in runs.iter().chain(runs.iter().rev()) {
        run();
    }
}
