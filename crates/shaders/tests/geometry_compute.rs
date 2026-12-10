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

/// One draw of `count` vertices of `topology` through vertex program `vs` and geometry program
/// `gs` (DXIL, each from its folder), the vertex program pulling `vertices` when it takes any,
/// streamed out as `so` says into four buffers: each buffer's bytes and the statistics' words.
fn streamed(
    vs: (&str, &str),
    gs: (&str, &str),
    vertices: &[f32],
    (topology, count): (InputTopology, u32),
    so: &StreamOutput,
) -> (Vec<Vec<u8>>, Vec<u32>) {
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
    let gs_code = dxil(gs.0, gs.1);
    let gs = convert(Source::Dxil(&gs_code), &VariantKey::default(), None)
        .unwrap_or_else(|e| panic!("{e}"));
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
    stages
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
        .expect("the draw");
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
    let words = read(&filled, 4 * STREAM_FILLED_WORDS as u64)
        .chunks(4)
        .map(|w| u32::from_le_bytes(w.try_into().unwrap()))
        .collect();
    assert_eq!(b.status(), wcontainers_gpu::error::DeviceStatus::Ok);
    (buffers, words)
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
        let (buffers, words) = streamed(
            ("linux", "vs_clip_two"),
            ("linux", gs),
            &[],
            (InputTopology::PointList, 3),
            &so,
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
    let (buffers, words) = streamed(
        ("own", "vs_geometry"),
        ("own", "gs_clip"),
        &vertices,
        (InputTopology::TriangleList, 6),
        &so,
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
