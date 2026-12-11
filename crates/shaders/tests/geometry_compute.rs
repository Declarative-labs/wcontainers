//! Geometry programs built by dxc run through the stage helper's compute route on a WebGPU device
//! (lavapipe on the build machines, decision D6 of the graphics brief), their vertices streamed out:
//! what each stream holds is worked out here from the HLSL, apart from the conversion.

#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;
use wcontainers_gpu::{
    Gpu, StandaloneGpu, draw::DrawRange, reflect::AddedBinding, reflect::DrawBaseSource,
    reflect::HelperValue, reflect::SlotKind, reflect::VariantKey, resource::BindingEntry,
    resource::BindingResource, resource::BufferDesc, resource::BufferRange, resource::BufferUsage,
    resource::MapIntent, resource::ReadSource, resource::WriteMode, shader::ShaderStage,
    shader::StageSet, state::VertexFormat,
};
use wcontainers_gpu_webgpu::{WebGpu, WebGpuConfig};
use wcontainers_shaders::stage::{
    InputTopology, STREAM_BUFFERS, STREAM_FILLED_WORDS, StageDraw, Stages, StreamOutput,
    StreamOutputEntry, StreamTargets,
};
use wcontainers_shaders::{Source, convert};

/// Floats per vertex of the pulled vertex buffer: a position of three, a colour of four.
const VERTEX_FLOATS: usize = 7;
/// Bytes of a pulled vertex's position.
const POSITION_BYTES: u32 = 12;
/// Bytes a stream output buffer is made of, more than any case writes.
const TARGET_BYTES: u64 = 4096;
/// The byte a stream output buffer is filled with, so a byte not written shows.
const UNWRITTEN: u8 = 0xcd;

/// A DXIL program of `folder` (`tests/linux` or `tests/own`).
fn dxil(folder: &str, name: &str) -> Vec<u8> {
    std::fs::read(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests")
            .join(folder)
            .join(format!("{name}.dxil")),
    )
    .unwrap_or_else(|e| panic!("{name}: {e}"))
}

/// DXIL program `name` of `folder` converted with the default key.
fn converted(folder: &str, name: &str) -> wcontainers_shaders::Converted {
    convert(
        Source::Dxil(&dxil(folder, name)),
        &VariantKey::default(),
        None,
    )
    .unwrap_or_else(|e| panic!("{name}: {e}"))
}

fn webgpu() -> WebGpu {
    <WebGpu as StandaloneGpu>::new(WebGpuConfig {
        backends: wgpu::Backends::PRIMARY,
        lavapipe: true,
        software: false,
        required: wgpu::Features::empty(),
        without: wgpu::Features::empty(),
    })
    .expect("a WebGPU device (lavapipe where VK_DRIVER_FILES names it)")
}

fn buffer(b: &mut WebGpu, data: &[u8], usage: BufferUsage) -> <WebGpu as Gpu>::Buffer {
    let buf = b
        .create_buffer(&BufferDesc {
            size: data.len().max(16) as u64,
            usage: usage | BufferUsage::COPY_DST,
            intent: MapIntent::Rarely,
        })
        .expect("create_buffer");
    b.write_buffer(&buf, 0, data, WriteMode::Ordered);
    buf
}

fn entry(stream: u8, semantic: &str, count: u8, slot: u8) -> StreamOutputEntry {
    StreamOutputEntry {
        stream,
        semantic: Some(semantic.into()),
        semantic_index: 0,
        start_component: 0,
        component_count: count,
        slot,
    }
}

/// What one draw through the stage helper left: each stream output buffer's bytes, the statistics'
/// words, and the final draw's vertex records (`FinalDraw::buffer`) as words, `record_words` a
/// record.
struct Streamed {
    buffers: Vec<Vec<u8>>,
    words: Vec<u32>,
    records: Vec<u32>,
    record_words: usize,
}

/// One draw of `count` vertices of `topology` through vertex program `vs` and geometry program
/// `gs` (DXIL, each from its folder), the vertex program pulling `vertices` when it takes any,
/// streamed out as `so` says into four buffers; the first `records` vertex records of the final
/// draw read back.
fn streamed(
    vs: (&str, &str),
    gs: (&str, &str),
    vertices: &[f32],
    (topology, count): (InputTopology, u32),
    so: &StreamOutput,
    records: usize,
) -> Streamed {
    let mut b = webgpu();
    let pulled = match vertices.is_empty() {
        true => Vec::new(),
        false => vec![(0, VertexFormat::Float32x3), (1, VertexFormat::Float32x4)],
    };
    let vs_key = VariantKey {
        pulled,
        draw_base: DrawBaseSource::Helpers,
        ..Default::default()
    };
    let vs_code = dxil(vs.0, vs.1);
    let vs = convert(Source::Dxil(&vs_code), &vs_key, None).unwrap_or_else(|e| panic!("{e}"));
    let gs = converted(gs.0, gs.1);
    let mut stages = Stages::new(&mut b, &vs, Some(&gs), Some(so)).expect("the stage helper");
    // The vertex stage's sets: the pulled streams in set 0, their layout and the draw's bases in its
    // helper block.
    let bytes: Vec<u8> = vertices.iter().flat_map(|v| v.to_le_bytes()).collect();
    let vertex_buffer = buffer(&mut b, &bytes, BufferUsage::VERTEX | BufferUsage::STORAGE);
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
                        size: bytes.len().max(16) as u64,
                    },
                    writable: false,
                },
            }
        })
        .collect();
    let vertex_set = (!entries.is_empty()).then(|| b.create_binding_set(&entries).unwrap());
    let mut helpers = vec![0u8; vs.reflection.helper_size as usize];
    for h in &vs.reflection.helpers {
        let words = match h.value {
            HelperValue::PulledStream { input } => [
                if input == 0 { 0 } else { POSITION_BYTES },
                (VERTEX_FLOATS * 4) as u32,
                0,
                0,
            ],
            HelperValue::DrawBase => [0; 4],
            _ => panic!("{h:?}"),
        };
        let at = h.offset as usize;
        for (i, w) in words.iter().enumerate() {
            helpers[at + 4 * i..at + 4 * i + 4].copy_from_slice(&w.to_le_bytes());
        }
    }
    let helper_buffer = buffer(&mut b, &helpers, BufferUsage::UNIFORM);
    let vertex_helpers = (!helpers.is_empty()).then(|| {
        b.create_binding_set(&[BindingEntry {
            binding: ShaderStage::helper_binding(ShaderStage::Compute),
            stages: StageSet::COMPUTE,
            resource: BindingResource::UniformBuffer(BufferRange {
                buffer: &helper_buffer,
                offset: 0,
                size: helpers.len() as u64,
            }),
        }])
        .unwrap()
    });
    // The geometry stage's constant buffers, zeros: none of these programs reads one.
    let zeros = buffer(&mut b, &[0; 256], BufferUsage::UNIFORM);
    let geometry_entries: Vec<_> = gs
        .reflection
        .bindings
        .iter()
        .map(|r| {
            assert_eq!(r.kind, SlotKind::Uniform, "{r:?}");
            BindingEntry {
                binding: r.binding,
                stages: StageSet::COMPUTE,
                resource: BindingResource::UniformBuffer(BufferRange {
                    buffer: &zeros,
                    offset: 0,
                    size: 256,
                }),
            }
        })
        .collect();
    let geometry_set =
        (!geometry_entries.is_empty()).then(|| b.create_binding_set(&geometry_entries).unwrap());
    let usage = BufferUsage::STORAGE | BufferUsage::COPY_SRC;
    let targets: Vec<_> = (0..STREAM_BUFFERS)
        .map(|_| buffer(&mut b, &[UNWRITTEN; TARGET_BYTES as usize], usage))
        .collect();
    let filled = buffer(&mut b, &[0; 4 * STREAM_FILLED_WORDS], usage);
    let whole = |buffer, size| BufferRange {
        buffer,
        offset: 0,
        size,
    };
    let record_words = stages
        .vertex_layout()
        .and_then(|l| l.streams[0])
        .map_or(0, |stream| stream.stride as usize / 4);
    let last = stages
        .run(
            &mut b,
            &StageDraw {
                vertex_sets: [vertex_set.as_ref(), None, None, vertex_helpers.as_ref()],
                geometry_sets: [geometry_set.as_ref(), None, None, None],
                index: None,
                topology,
                range: DrawRange::Vertices {
                    first: 0,
                    count,
                    first_instance: 0,
                    instances: 1,
                },
                stream_output: Some(StreamTargets {
                    buffers: std::array::from_fn(|i| Some(whole(&targets[i], TARGET_BYTES))),
                    filled: whole(&filled, 4 * STREAM_FILLED_WORDS as u64),
                }),
            },
        )
        .expect("the draw")
        .expect("a final draw");
    let mut read = |buffer, size: u64| {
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
        out
    };
    let buffers = targets.iter().map(|t| read(t, TARGET_BYTES)).collect();
    let as_words = |bytes: Vec<u8>| -> Vec<u32> {
        bytes
            .chunks(4)
            .map(|w| u32::from_le_bytes(w.try_into().unwrap()))
            .collect()
    };
    let words = as_words(read(&filled, 4 * STREAM_FILLED_WORDS as u64));
    let records = match records * record_words {
        0 => Vec::new(),
        n => as_words(read(&last.buffer, 4 * n as u64)),
    };
    assert_eq!(b.status(), wcontainers_gpu::error::DeviceStatus::Ok);
    Streamed {
        buffers,
        words,
        records,
        record_words,
    }
}

/// The words `values` are, then bytes not written up to `TARGET_BYTES`.
fn written(values: &[u32]) -> Vec<u8> {
    let mut bytes: Vec<u8> = values.iter().flat_map(|w| w.to_le_bytes()).collect();
    bytes.resize(TARGET_BYTES as usize, UNWRITTEN);
    bytes
}

/// Each stream's primitives written and made, as the statistics' words hold them.
fn counts(words: &[u32], stream: usize) -> [u32; 2] {
    let at = STREAM_BUFFERS + 2 * stream;
    [words[at], words[at + 1]]
}

/// `gs_two_streams` and `gs_streams_apart` after `vs_clip_two`, three points: vertex `v`'s position
/// is (v, 0, 0, 1), and each stream appends one point, so each stream's buffer holds three positions
/// in order: the first stream's the vertex's, the second's the vertex's (`gs_two_streams`) or twice
/// it (`gs_streams_apart`).
#[test]
fn each_stream_streams_the_position_it_writes() {
    let so = StreamOutput {
        entries: vec![entry(0, "SV_Position", 4, 0), entry(1, "SV_Position", 4, 1)],
        strides: [16, 16, 0, 0],
    };
    let positions = |scale: f32| -> Vec<u32> {
        (0..3u32)
            .flat_map(|v| [v as f32, 0.0, 0.0, 1.0].map(|x| (x * scale).to_bits()))
            .collect()
    };
    for (gs, second) in [("gs_two_streams", 1.0), ("gs_streams_apart", 2.0)] {
        let Streamed { buffers, words, .. } = streamed(
            ("linux", "vs_clip_two"),
            ("linux", gs),
            &[],
            (InputTopology::PointList, 3),
            &so,
            0,
        );
        assert_eq!(buffers[0], written(&positions(1.0)), "{gs}: stream 0");
        assert_eq!(buffers[1], written(&positions(second)), "{gs}: stream 1");
        assert_eq!(buffers[2], written(&[]), "{gs}");
        assert_eq!(
            (counts(&words, 0), counts(&words, 1)),
            ([3, 3], [3, 3]),
            "{gs}"
        );
    }
}

/// The record of stream `stream`'s vertex of point `point` in the final draw of a geometry program
/// of points whose streams each append one vertex, of at most `max` vertices, over `points` points:
/// each stream's vertex slots after the stream's before it, `max` a primitive.
fn record(s: &Streamed, stream: usize, point: usize, (points, max): (usize, usize)) -> &[u32] {
    let at = ((stream * points + point) * max) * s.record_words;
    &s.records[at..at + s.record_words]
}

/// The bits of four floats.
fn floats(v: [f32; 4]) -> [u32; 4] {
    v.map(f32::to_bits)
}

/// `gs_both_streams` after `vs_clip_two`, three points: each stream writes every built-in a stream
/// may hold and texture coordinates, its own values (the HLSL: stream 0 the vertex's position
/// (v, 0, 0, 1), clip distance 1, cull distance 2, layer 3, viewport 4, the primitive's number and
/// coordinates (11, 12, 13, 14); stream 1 twice the position, 5, 6, 7, 8, the number plus 10 and
/// (21, 22, 23, 24)). Direct3D 11 rasterises stream 0 alone, so each vertex record of the final draw
/// holds the position, the coordinates' slot, then the layer and viewport slot, the clip distance's
/// slot, the primitive number's slot and the cull distance's slot (`extra_slots`): stream 0's own
/// values, stream 1's position and coordinates with zeros in the rest. Each stream streams out its
/// own position and coordinates. The reflection lists each system value at every element of the
/// output signature naming it, in its element's stream (`place_system_values`: DXBC's output
/// registers are the streams' together): all six in each stream, with each stream's coordinates.
#[test]
fn each_stream_records_its_own_built_ins() {
    let gs = "gs_both_streams";
    let so = StreamOutput {
        entries: vec![
            entry(0, "SV_Position", 4, 0),
            entry(0, "TEXCOORD", 4, 0),
            entry(1, "SV_Position", 4, 1),
            entry(1, "TEXCOORD", 4, 1),
        ],
        strides: [32, 32, 0, 0],
    };
    let s = streamed(
        ("linux", "vs_clip_two"),
        ("linux", gs),
        &[],
        (InputTopology::PointList, 3),
        &so,
        2 * 3 * 2,
    );
    assert_eq!(s.record_words, 6 * 4, "{gs}");
    let (uv0, uv1) = (
        floats([11.0, 12.0, 13.0, 14.0]),
        floats([21.0, 22.0, 23.0, 24.0]),
    );
    for p in 0..3usize {
        let v = p as f32;
        let own: Vec<u32> = [
            floats([v, 0.0, 0.0, 1.0]),
            uv0,
            [3, 4, 0, 0],
            floats([1.0, 0.0, 0.0, 0.0]),
            [p as u32, 0, 0, 0],
            floats([2.0, 0.0, 0.0, 0.0]),
        ]
        .concat();
        assert_eq!(record(&s, 0, p, (3, 2)), own, "{gs}: stream 0, point {p}");
        let second: Vec<u32> = [
            floats([2.0 * v, 0.0, 0.0, 2.0]),
            uv1,
            [0; 4],
            [0; 4],
            [0; 4],
            [0; 4],
        ]
        .concat();
        assert_eq!(
            record(&s, 1, p, (3, 2)),
            second,
            "{gs}: stream 1, point {p}"
        );
    }
    let streamed_out = |scale: f32, uv: [u32; 4]| -> Vec<u32> {
        (0..3u32)
            .flat_map(|v| {
                floats([v as f32, 0.0, 0.0, 1.0].map(|x| x * scale))
                    .into_iter()
                    .chain(uv)
            })
            .collect()
    };
    assert_eq!(s.buffers[0], written(&streamed_out(1.0, uv0)), "{gs}");
    assert_eq!(s.buffers[1], written(&streamed_out(2.0, uv1)), "{gs}");
    assert_eq!(
        (counts(&s.words, 0), counts(&s.words, 1)),
        ([3, 3], [3, 3]),
        "{gs}"
    );
    let c = converted("linux", gs);
    let mut reflected: Vec<(u32, String)> = c
        .reflection
        .outputs
        .iter()
        .map(|o| (u32::from(o.stream), format!("{:?}", o.system)))
        .collect();
    reflected.sort();
    let mut stated: Vec<(u32, String)> = [
        (0, "ClipDistance"),
        (0, "CullDistance"),
        (0, "Position"),
        (0, "PrimitiveId"),
        (0, "RenderTargetArrayIndex"),
        (0, "ViewportArrayIndex"),
        (0, "None"),
        (1, "ClipDistance"),
        (1, "CullDistance"),
        (1, "Position"),
        (1, "PrimitiveId"),
        (1, "RenderTargetArrayIndex"),
        (1, "ViewportArrayIndex"),
        (1, "None"),
    ]
    .map(|(stream, system)| match system {
        "None" => (stream, system.into()),
        _ => (stream, format!("Some({system})")),
    })
    .into();
    stated.sort();
    assert_eq!(reflected, stated, "{gs}");
}

/// `gs_viewport_only` after `vs_clip_two`, three points: the program writes the vertex's position
/// (v, 0, 0, 1) and viewport 5 but no layer, so each vertex record of the final draw holds the
/// position, then the layer and viewport slot: Direct3D 11's layer 0 where none is written, and
/// viewport 5. The position streams out.
#[test]
fn a_viewport_written_without_a_layer_reaches_the_draw() {
    let gs = "gs_viewport_only";
    let so = StreamOutput {
        entries: vec![entry(0, "SV_Position", 4, 0)],
        strides: [16, 0, 0, 0],
    };
    let s = streamed(
        ("linux", "vs_clip_two"),
        ("linux", gs),
        &[],
        (InputTopology::PointList, 3),
        &so,
        3,
    );
    assert_eq!(s.record_words, 2 * 4, "{gs}");
    for p in 0..3usize {
        let own: Vec<u32> = [floats([p as f32, 0.0, 0.0, 1.0]), [0, 5, 0, 0]].concat();
        assert_eq!(record(&s, 0, p, (3, 1)), own, "{gs}: point {p}");
    }
    let positions: Vec<u32> = (0..3u32)
        .flat_map(|v| floats([v as f32, 0.0, 0.0, 1.0]))
        .collect();
    assert_eq!(s.buffers[0], written(&positions), "{gs}");
    assert_eq!(counts(&s.words, 0), [3, 3], "{gs}");
}

/// `gs_clip_cull_apart` after `vs_clip_two`, three points: stream 0 writes its position and a clip
/// distance of 1, stream 1 twice the position, a cull distance of 2 and the primitive's number plus
/// 10. Stream 0's records hold its position and its clip distance's slot alone (the cull distance
/// and the number are stream 1's, which is not drawn), stream 1's its position and a zero slot.
/// Stream 1's cull distance and number are reflected nowhere, stream 0 having neither to place at
/// their elements, and the clip distance at stream 0's element alone.
#[test]
fn a_clip_and_a_cull_distance_on_two_streams_stay_their_own() {
    let so = StreamOutput {
        entries: vec![entry(0, "SV_Position", 4, 0), entry(1, "SV_Position", 4, 1)],
        strides: [16, 16, 0, 0],
    };
    let s = streamed(
        ("linux", "vs_clip_two"),
        ("linux", "gs_clip_cull_apart"),
        &[],
        (InputTopology::PointList, 3),
        &so,
        2 * 3 * 2,
    );
    assert_eq!(s.record_words, 2 * 4);
    for p in 0..3usize {
        let v = p as f32;
        let own = [floats([v, 0.0, 0.0, 1.0]), floats([1.0, 0.0, 0.0, 0.0])].concat();
        assert_eq!(record(&s, 0, p, (3, 2)), own, "stream 0, point {p}");
        let second = [floats([2.0 * v, 0.0, 0.0, 2.0]), [0; 4]].concat();
        assert_eq!(record(&s, 1, p, (3, 2)), second, "stream 1, point {p}");
    }
    let c = converted("linux", "gs_clip_cull_apart");
    let mut reflected: Vec<(u32, String)> = c
        .reflection
        .outputs
        .iter()
        .map(|o| (u32::from(o.stream), format!("{:?}", o.system)))
        .collect();
    reflected.sort();
    let stated: Vec<(u32, String)> = [(0, "ClipDistance"), (0, "Position"), (1, "Position")]
        .map(|(stream, system)| (stream, format!("Some({system})")))
        .into();
    assert_eq!(reflected, stated);
}

/// `gs_clip` after `vs_geometry` (dxc's builds), two triangles: the geometry program passes each
/// corner's position, colour and vertex number on with the primitive's number, beside three clip
/// distances over two registers, which take one record slot; each corner streams out as written.
#[test]
fn a_geometry_program_writing_clip_distances_in_two_registers_streams_its_corners() {
    let so = StreamOutput {
        entries: vec![
            entry(0, "SV_Position", 4, 0),
            entry(0, "COLOR", 4, 0),
            entry(0, "TEXCOORD", 4, 0),
        ],
        strides: [48, 0, 0, 0],
    };
    // Six vertices of distinct positions and colours, inside the clip volume.
    let vertices: Vec<f32> = (0..6)
        .flat_map(|v| {
            let f = v as f32;
            [
                f * 0.125 - 0.5,
                0.25 - f * 0.0625,
                0.5,
                0.125 * f,
                1.0 - 0.125 * f,
                0.5,
                1.0,
            ]
        })
        .collect();
    let Streamed { buffers, words, .. } = streamed(
        ("own", "vs_geometry"),
        ("own", "gs_clip"),
        &vertices,
        (InputTopology::TriangleList, 6),
        &so,
        0,
    );
    // Corner v of primitive v / 3: vs_geometry's position (x, y, z, 1) and colour, then the ids
    // (vertex, instance, primitive, 0).
    let expected: Vec<u32> = (0..6u32)
        .flat_map(|v| {
            let at = v as usize * VERTEX_FLOATS;
            let p = &vertices[at..at + VERTEX_FLOATS];
            [p[0], p[1], p[2], 1.0, p[3], p[4], p[5], p[6]]
                .map(f32::to_bits)
                .into_iter()
                .chain([v, 0, v / 3, 0])
        })
        .collect();
    assert_eq!(buffers[0], written(&expected));
    assert_eq!(counts(&words, 0), [2, 2]);
}
