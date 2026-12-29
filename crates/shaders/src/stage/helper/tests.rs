//! The domain stage's compute form on a WebGPU device (lavapipe on the build machines, decision D6 of
//! the graphics brief): its dispatch covers the most points the patches can make, and the invocations
//! past the tessellator's point total write a record outside every clip volume instead of running
//! the domain program on points the tessellator never made.

use super::*;
use crate::{Source, convert};
use wcontainers_gpu::error::{DeviceStatus, LossReason};
use wcontainers_gpu::reflect::{
    DrawBaseSource, LinkedValues, ScalarKind, SlotKind, VariantFlags, VariantKey,
};
use wcontainers_gpu::resource::{BufferDesc, MapIntent, ReadSource, WriteMode};
use wcontainers_gpu::{Object, StandaloneGpu};
use wcontainers_gpu_webgpu::{WebGpu, WebGpuConfig};

fn device() -> WebGpu {
    <WebGpu as StandaloneGpu>::new(WebGpuConfig {
        backends: wgpu::Backends::PRIMARY,
        lavapipe: true,
        software: false,
        required: wgpu::Features::empty(),
        without: wgpu::Features::empty(),
    })
    .expect("a WebGPU device (lavapipe where VK_DRIVER_FILES names it)")
}

/// `name` of `tests/own` converted with `key`.
fn keyed(name: &str, key: &VariantKey) -> Converted {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/own")
        .join(name);
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    convert(Source::Dxbc(&bytes), key, None).unwrap_or_else(|e| panic!("{name}: {e}"))
}

/// Patches in the draw; the hull shaders' constant buffer holds 32.
const PATCHES: u32 = 8;
/// Control points per patch, as `vs_patch` makes them and the triangle hull shaders read them.
const PATCH_POINTS: u32 = 3;
/// Every factor of every patch: a few points each, far below what the hull's largest factor allows.
const FACTOR: f32 = 3.0;
/// Bytes of the hull shaders' constant buffer (`float4 factors[64]`).
const FACTOR_BYTES: usize = 64 * 16;

fn program(name: &str) -> Converted {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/own")
        .join(name);
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    convert(Source::Dxbc(&bytes), &VariantKey::default(), None)
        .unwrap_or_else(|e| panic!("{name}: {e}"))
}

fn words<B: Gpu>(b: &mut B, buffer: &B::Buffer, size: u64) -> Vec<u32> {
    let mut out = alloc::vec![0u8; usize::try_from(size).unwrap()];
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

#[test]
fn domain_invocations_past_the_point_total_write_no_point() {
    let mut b = <WebGpu as StandaloneGpu>::new(WebGpuConfig {
        backends: wgpu::Backends::PRIMARY,
        lavapipe: true,
        software: false,
        required: wgpu::Features::empty(),
        without: wgpu::Features::empty(),
    })
    .expect("a WebGPU device (lavapipe where VK_DRIVER_FILES names it)");
    let vs = program("vs_patch.dxbc");
    let hull = program("hs_tri_integer_ccw.dxbc");
    let domain = program("ds_tri.dxbc");
    let entry = |semantic: &str, count| StreamOutputEntry {
        stream: 0,
        semantic: Some(semantic.into()),
        semantic_index: 0,
        start_component: 0,
        component_count: count,
        slot: 0,
    };
    let so = StreamOutput {
        entries: alloc::vec![entry("DOMAIN", 3), entry("PRIMITIVE", 1)],
        strides: [16, 0, 0, 0],
    };
    let mut stages =
        Stages::tessellated_with(&mut b, &vs, &hull, &domain, None, Some(&so)).unwrap();

    let mut constants = alloc::vec![0u8; FACTOR_BYTES];
    for word in constants.chunks_mut(4) {
        word.copy_from_slice(&FACTOR.to_le_bytes());
    }
    let constant_buffer = b
        .create_buffer(&BufferDesc {
            size: constants.len() as u64,
            usage: BufferUsage::UNIFORM | BufferUsage::COPY_DST,
            intent: MapIntent::Rarely,
        })
        .unwrap();
    b.write_buffer(&constant_buffer, 0, &constants, WriteMode::Ordered);
    let mut by_set: [Vec<BindingEntry<'_, WebGpu>>; MAX_BINDING_SETS] = Default::default();
    for r in &hull.reflection.bindings {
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
    let hull_sets = by_set.map(|e| (!e.is_empty()).then(|| b.create_binding_set(&e).unwrap()));

    let streamed_bytes = 4096;
    let target = b
        .create_buffer(&BufferDesc {
            size: streamed_bytes,
            usage: BufferUsage::STORAGE | BufferUsage::COPY_SRC,
            intent: MapIntent::Rarely,
        })
        .unwrap();
    let filled = b
        .create_buffer(&BufferDesc {
            size: 32,
            usage: BufferUsage::STORAGE | BufferUsage::COPY_SRC | BufferUsage::COPY_DST,
            intent: MapIntent::Rarely,
        })
        .unwrap();
    b.write_buffer(&filled, 0, &[0; 32], WriteMode::Ordered);
    let none = [None; MAX_BINDING_SETS];
    stages
        .run_after_domain(
            &mut b,
            &StageDraw {
                vertex_sets: none,
                geometry_sets: hull_sets.each_ref().map(Option::as_ref),
                index: None,
                topology: InputTopology::PatchList(PATCH_POINTS as u8),
                range: DrawRange::Vertices {
                    first: 0,
                    count: PATCHES * PATCH_POINTS,
                    first_instance: 0,
                    instances: 1,
                },
                stream_output: Some(StreamTargets {
                    buffers: [
                        Some(BufferRange {
                            buffer: &target,
                            offset: 0,
                            size: streamed_bytes,
                        }),
                        None,
                        None,
                        None,
                    ],
                    filled: BufferRange {
                        buffer: &filled,
                        offset: 0,
                        size: 32,
                    },
                }),
            },
            &DomainSets {
                domain_sets: none,
                geometry_sets: none,
            },
        )
        .unwrap();
    assert_eq!(b.status(), DeviceStatus::Ok);

    let h = stages.hull.as_ref().unwrap();
    let (counts, _, _) = h.tessellator.owned();
    let (counts_buffer, counts_size) = (counts.buffer.clone(), counts.size);
    let (per_points, _) = tess::PATCH_BOUND;
    let d = stages.domain.as_ref().unwrap();
    let (record_words, records) = (d.words, d.records.as_ref().unwrap());
    let (records_buffer, records_size) = (records.buffer.clone(), records.size);
    let total = words(&mut b, &counts_buffer, counts_size)[tess::POINT_TOTAL as usize];
    let bound = PATCHES * per_points;
    assert!(
        0 < total && total < bound,
        "the patches make {total} points, fewer than the {bound} the dispatch covers"
    );
    let records = words(&mut b, &records_buffer, records_size);
    let w = |point: u32| records[(point * record_words) as usize + 3];
    let outside = super::super::OUTSIDE_W.to_bits();
    for point in 0..total {
        assert_ne!(w(point), outside, "point {point} of {total} was drawn");
    }
    for point in total..bound {
        let at = (point * record_words) as usize;
        assert_eq!(
            records[at..at + 4],
            [0, 0, 0, outside],
            "invocation {point}, past the {total} points, wrote no point"
        );
    }
    stages.destroy(&mut b);
    for set in hull_sets.into_iter().flatten() {
        b.destroy(Object::BindingSet(set));
    }
    for buffer in [constant_buffer, target, filled] {
        b.destroy(Object::Buffer(buffer));
    }
}

/// The geometry stage binds the primitives' numbers only for a geometry program reading them
/// (`SV_PrimitiveID`): not for one reading the position and clip distances alone.
#[test]
fn only_geometry_programs_reading_primitive_numbers_take_them() {
    let mut b = <WebGpu as StandaloneGpu>::new(WebGpuConfig {
        backends: wgpu::Backends::PRIMARY,
        lavapipe: true,
        software: false,
        required: wgpu::Features::empty(),
        without: wgpu::Features::empty(),
    })
    .expect("a WebGPU device (lavapipe where VK_DRIVER_FILES names it)");
    let read = |dir: &str, name: &str| {
        std::fs::read(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join(dir)
                .join(name),
        )
        .unwrap()
    };
    // And a cull program only for one writing cull distances (`gs_cull` three); clip distances
    // the rasteriser clips.
    for (source, numbered, distances) in [
        (
            Source::Dxil(&read("tests/linux", "gs_clip_two.dxil")),
            false,
            None,
        ),
        (
            Source::Dxbc(&read("tests/own", "gs_quads.dxbc")),
            true,
            None,
        ),
        (
            Source::Dxbc(&read("tests/own", "gs_cull.dxbc")),
            true,
            Some(3),
        ),
    ] {
        let mut g = convert(source, &VariantKey::default(), None).unwrap();
        // Wherever among the inputs the number is.
        for _ in 0..g.reflection.inputs.len() {
            g.reflection.inputs.rotate_right(1);
            let parts = geometry_parts(
                &mut Making::new(&mut b),
                &g,
                GeometryShape::of(&g).expect("a shape"),
            )
            .unwrap_or_else(|e| panic!("{e:?}"));
            assert_eq!(parts.numbered, numbered, "{source:?}");
            assert_eq!(parts.cull.map(|c| c.distances), distances, "{source:?}");
        }
    }
}

/// A stream output entry's first word packs its buffer in bits 0 to 7, its first component in bits 8
/// to 15 and its component count in bits 16 to 23 ([`PACKED_FIRST_SHIFT`],
/// [`PACKED_COUNT_SHIFT`]): each field read alone, from words setting its highest and lowest bits
/// and the bit above the count, of the stream asked for only.
#[test]
fn a_stream_entrys_packed_word_gives_buffer_first_and_count() {
    let declaration = StreamDeclaration {
        entries: alloc::vec![
            (1, [0x0185_8381, 12, 2]),
            (0, [0x0001_0100, 0, 1]),
            (1, [0x0000_0000, 4, 0]),
        ],
        strides: [0; STREAM_BUFFERS],
        buffer_streams: [0; STREAM_BUFFERS],
    };
    let read = |stream| {
        declaration
            .elements(stream)
            .map(|e| (e.buffer, e.word, e.count, e.offset))
            .collect::<Vec<_>>()
    };
    let vec4 = crate::build::VEC4;
    assert_eq!(read(1), [(0x81, 2 * vec4 + 0x83, 0x85, 12), (0, 0, 0, 4)]);
    assert_eq!(read(0), [(0, vec4 + 1, 1, 0)]);
}

/// An output value of a stage: `semantic` (index `index`) at `location` from `component`, or the
/// system value `system`, of stream `stream`.
fn value(
    semantic: &str,
    index: u32,
    system: Option<SystemValue>,
    (location, component): (u32, u8),
    stream: u8,
) -> StageValue {
    StageValue {
        semantic: semantic.into(),
        semantic_index: index,
        register: location,
        mask: 0xf,
        scalar: ScalarKind::Float,
        interpolation: wcontainers_gpu::reflect::Interpolation::Perspective,
        system,
        location,
        component,
        stream,
    }
}

/// A geometry shader's outputs: the position; `COLOR` at location 2; `TEXCOORD0` at location 5's
/// third component, `TEXCOORD1` at location 7's second; a clip distance; and stream 1's `OTHER` at
/// location 5. Its record slots after the position are locations 2, 5 and 7, in that order.
fn outputs() -> Vec<StageValue> {
    vec![
        value("SV_POSITION", 0, Some(SystemValue::Position), (0, 0), 0),
        value("COLOR", 0, None, (2, 0), 0),
        value("TEXCOORD", 0, None, (5, 2), 0),
        value("TEXCOORD", 1, None, (7, 1), 0),
        value(
            "SV_ClipDistance",
            0,
            Some(SystemValue::ClipDistance),
            (9, 0),
            0,
        ),
        value("OTHER", 0, None, (5, 0), 1),
    ]
}

fn so_entry(
    stream: u8,
    semantic: Option<&str>,
    index: u32,
    start: u8,
    count: u8,
    slot: u8,
) -> StreamOutputEntry {
    StreamOutputEntry {
        stream,
        semantic: semantic.map(String::from),
        semantic_index: index,
        start_component: start,
        component_count: count,
        slot,
    }
}

/// A declaration [`stream_declaration`] takes: the position from its second component and a gap of
/// six components in buffer 0 (Direct3D's gaps may span more than a register), then `TEXCOORD0`;
/// `COLOR` from its third in buffer 1; stream 1's `OTHER` in buffer 3.
fn declared() -> StreamOutput {
    StreamOutput {
        entries: vec![
            so_entry(0, Some("sv_position"), 0, 1, 3, 0),
            so_entry(0, None, 0, 0, 6, 0),
            so_entry(0, Some("texcoord"), 0, 0, 2, 0),
            so_entry(0, Some("COLOR"), 0, 2, 2, 1),
            so_entry(1, Some("OTHER"), 0, 0, 1, 3),
        ],
        strides: [0, 16, 0, 0],
    }
}

/// Direct3D's stream output declaration (`D3D11_SO_DECLARATION_ENTRY`): each element's components
/// at the next place of its buffer's vertex (a gap only moving it), its first word in the record
/// the element's location's slot holds (slot 0 the position) plus its start component; a buffer
/// declared without a stride packs its elements; each buffer takes one stream's elements.
#[test]
fn a_stream_declaration_places_each_element_as_direct3d_does() {
    let got = stream_declaration(&declared(), &outputs(), 2).unwrap();
    let packed = |buffer: u32, first: u32, count: u32| buffer | first << 8 | count << 16;
    assert_eq!(
        got.entries,
        [
            // The position from its second component: slot 0's word 1, three words, at byte 0.
            (0, [packed(0, 1, 3), 0, 0]),
            // TEXCOORD0 (location 5's third component, slot 2) after the 12 bytes and the gap's 24.
            (0, [packed(0, 2, 2), 36, 2]),
            // COLOR from its third component (location 2, slot 1).
            (0, [packed(1, 2, 2), 0, 1]),
            // Stream 1's OTHER, location 5's first component.
            (1, [packed(3, 0, 1), 0, 2]),
        ]
    );
    // Buffer 0 packed to its 44 bytes; buffer 1 as declared; buffer 2 holds nothing; buffer 3
    // packed to its one word.
    assert_eq!(got.strides, [44, 16, 0, 4]);
    assert_eq!(got.buffer_streams, [0, 0, 0, 1]);
}

/// What Direct3D refuses when the shader is made (`E_INVALIDARG`), each from [`declared`] changed
/// in one place; and what the helper does not take, by name.
#[test]
fn a_stream_declaration_direct3d_refuses_is_refused() {
    let refused = |change: &dyn Fn(&mut StreamOutput), streams| {
        let mut so = declared();
        change(&mut so);
        stream_declaration(&so, &outputs(), streams).map(|_| ())
    };
    let declaration = Err(StageError::Declaration);
    // A buffer past the fourth.
    assert_eq!(refused(&|so| so.entries[2].slot = 4, 2), declaration);
    // More entries than Direct3D's 512, gaps of the most components among them: 508 gaps more.
    let gap = so_entry(0, None, 0, 0, u8::MAX, 0);
    assert_eq!(
        refused(&|so| so.entries.extend(vec![gap.clone(); 508]), 2),
        declaration
    );
    // No component, in a value and in a gap.
    assert_eq!(
        refused(&|so| so.entries[2].component_count = 0, 2),
        declaration
    );
    assert_eq!(
        refused(&|so| so.entries[1].component_count = 0, 2),
        declaration
    );
    // Past a register's four components: the position from its second, four.
    assert_eq!(
        refused(&|so| so.entries[0].component_count = 4, 2),
        declaration
    );
    // And a value from the second of its components, four.
    assert_eq!(
        refused(
            &|so| {
                so.entries[2].start_component = 1;
                so.entries[2].component_count = 4;
            },
            2
        ),
        declaration
    );
    // Past the value's register: TEXCOORD1 starts at its location's second component, so four
    // components from its first reach a fifth.
    assert_eq!(
        refused(
            &|so| {
                so.entries[2].semantic_index = 1;
                so.entries[2].component_count = 4;
            },
            2
        ),
        declaration
    );
    // A stream the shader does not write.
    assert_eq!(refused(&|_| {}, 1), declaration);
    // One buffer taking two streams' elements: stream 1's in buffer 1, which takes stream 0's.
    assert_eq!(refused(&|so| so.entries[4].slot = 1, 2), declaration);
    // An output the shader does not write.
    assert_eq!(
        refused(&|so| so.entries[2].semantic_index = 2, 2),
        declaration
    );
    // A stride shorter than its buffer's elements, and one not a whole number of words.
    assert_eq!(refused(&|so| so.strides[1] = 4, 2), declaration);
    assert_eq!(refused(&|so| so.strides[1] = 18, 2), declaration);
    // System values other than the position, by name.
    assert_eq!(
        refused(
            &|so| so.entries[2] = so_entry(0, Some("SV_ClipDistance"), 0, 0, 1, 0),
            2
        ),
        Err(StageError::Unsupported("StreamOutputSystemValue"))
    );
}

/// A declaration of 512 entries, Direct3D's most, is taken: here 507 gaps of the most components
/// after [`declared`]'s five, which buffer 0 then packs.
#[test]
fn a_stream_declaration_of_direct3ds_most_entries_is_taken() {
    let mut so = declared();
    so.entries
        .extend(vec![so_entry(0, None, 0, 0, u8::MAX, 0); 507]);
    let got = stream_declaration(&so, &outputs(), 2).unwrap();
    assert_eq!(got.entries.len(), 4);
    // 44 bytes as before, then 507 gaps of 255 words.
    assert_eq!(got.strides, [44 + 507 * 255 * 4, 16, 0, 4]);
}

/// Each of four buffers has the stride declared of it where its elements fit that, and each value the slot of its location.
#[test]
fn each_buffer_of_four_has_its_own_stride() {
    let [first, second] = [outputs()[0].clone(), outputs()[1].clone()];
    let values: Vec<StageValue> = (0..4u32)
        .map(|n| StageValue {
            semantic: "VALUE".into(),
            semantic_index: n,
            location: 3 * n + 1,
            component: 0,
            system: None,
            stream: 0,
            ..if n % 2 == 0 {
                first.clone()
            } else {
                second.clone()
            }
        })
        .collect();
    let declared = |strides| StreamOutput {
        entries: (0..4)
            .map(|n| so_entry(0, Some("VALUE"), n, 0, n as u8 + 1, n as u8))
            .collect(),
        strides,
    };
    let got = stream_declaration(&declared([4, 8, 12, 16]), &values, 1).unwrap();
    assert_eq!(got.strides, [4, 8, 12, 16]);
    let slots: Vec<u32> = got.entries.iter().map(|(_, [_, _, slot])| *slot).collect();
    assert_eq!(slots, [1, 2, 3, 4]);
    for short in 1..4 {
        let mut strides = [4, 8, 12, 16];
        strides[short] -= 4;
        let refused = stream_declaration(&declared(strides), &values, 1).map(|_| ());
        assert_eq!(refused, Err(StageError::Declaration), "buffer {short}");
    }
    // Of whole words.
    for uneven in 0..4 {
        let mut strides = [4, 8, 12, 16];
        strides[uneven] += 2;
        let refused = stream_declaration(&declared(strides), &values, 1).map(|_| ());
        assert_eq!(refused, Err(StageError::Declaration), "buffer {uneven}");
    }
}

/// The stream output program's table holds 64 elements: a declaration of 64 is taken, one of 65
/// refused by name.
#[test]
fn a_stream_declaration_of_more_elements_than_the_table_holds_is_refused() {
    let of = |n: usize| StreamOutput {
        entries: vec![so_entry(0, Some("COLOR"), 0, 0, 1, 0); n],
        strides: [0; STREAM_BUFFERS],
    };
    let taken = stream_declaration(&of(64), &outputs(), 1).unwrap();
    assert_eq!(taken.entries.len(), 64);
    assert_eq!(taken.strides, [64 * 4, 0, 0, 0]);
    assert_eq!(
        stream_declaration(&of(65), &outputs(), 1).map(|_| ()),
        Err(StageError::Unsupported("StreamOutputEntries"))
    );
}

/// The helper's buffers, each from its layout: stated for sizes where every product and sum
/// differs from the others its operands make.
#[test]
fn each_buffer_holds_its_layout() {
    // Cull route: 5 records of 12 words, the empty record, then 3 primitives of 3 vertices.
    assert_eq!(cull_layout(5, 12, 3, 3), Ok((5, 72, 9, (72 + 9) * 4)));
    // Tessellation: 3 patches of 100 points (300, a whole number of 64-point workgroups is 320) and
    // 600 indices, of triangles (200 each) and of lines (300 each).
    assert_eq!(tessellated_bounds(3, (100, 600), 3), Ok((320, 600)));
    assert_eq!(tessellated_bounds(3, (100, 601), 2), Ok((320, 900)));
    // Geometry: 3 runs, 2 streams of up to 5 vertices of 12 words; listed, the empty record and 7
    // places a run.
    assert_eq!(
        geometry_layout(3, (2, 5, 12), None),
        Ok((360, (360 + 60) * 4))
    );
    assert_eq!(
        geometry_layout(3, (2, 5, 12), Some(7)),
        Ok((372, (372 + 60 + 21) * 4))
    );
    // Lines: 5 lines of 8-word records, four corners of 12 words and 6 indices each.
    assert_eq!(line_layout(5, 8), Ok((240, (240 + 30) * 4)));
    // Numbered: 7 copies of 8 words and a slot.
    assert_eq!(numbered_layout(7, 8), Ok(7 * 12 * 4));
    // Patches: the 72-word header and 3 patches of 50 words.
    assert_eq!(patch_layout(3, 50), (72 + 150) * 4);
    // Domain: 64 points of 8 words; listed, the empty record then 30 lines of 2 vertices.
    assert_eq!(domain_layout(64, 8, None), Ok((512, 0, 512 * 4)));
    assert_eq!(domain_layout(64, 8, Some((30, 2))), Ok((520, 60, 580 * 4)));
    // The strip list: the four-word header, then 10 places.
    assert_eq!(strip_list_bytes(10), 14 * 4);
    // Past the words a program indexes with `u32`: refused.
    let past = Err(GpuError::OutOfMemory);
    assert_eq!(cull_layout(1 << 32, 1, 0, 1).map(|_| ()), past);
    assert_eq!(cull_layout(1 << 20, 1 << 12, 0, 1).map(|_| ()), past);
    assert_eq!(cull_layout(1, 1, 1 << 31, 2).map(|_| ()), past);
    assert_eq!(cull_layout(1, (1 << 31) - 1, 2, 1).map(|_| ()), past);
    assert_eq!(
        tessellated_bounds(1 << 16, (1 << 16, 1), 1).map(|_| ()),
        past
    );
    assert_eq!(
        tessellated_bounds(1 << 16, (1, 1 << 17), 1).map(|_| ()),
        past
    );
    assert_eq!(geometry_layout(1 << 31, (1, 1, 2), None).map(|_| ()), past);
    assert_eq!(
        geometry_layout(1 << 30, (1, 1, 1), Some(1 << 2)).map(|_| ()),
        past
    );
    assert_eq!(line_layout(1 << 28, 8).map(|_| ()), past);
    assert_eq!(line_layout(1 << 26, 1 << 4).map(|_| ()), past);
    // The corners alone fit, their indices no more.
    assert_eq!(line_layout(1 << 26, 11).map(|_| ()), past);
    assert_eq!(numbered_layout(1 << 29, 4).map(|_| ()), past);
    assert_eq!(domain_layout(1 << 31, 2, None).map(|_| ()), past);
    assert_eq!(domain_layout(1, 1 << 31, Some((1, 1))).map(|_| ()), past);
    assert_eq!(
        domain_layout(1 << 30, 2, Some((1 << 30, 2))).map(|_| ()),
        past
    );
}

/// A stream output program counts bytes in 32 bits: a buffer of more is said to hold the most of them, each smaller one what it
/// holds.
#[test]
fn a_buffer_past_32_bits_is_said_to_hold_the_most_they_count() {
    let most = u64::from(u32::MAX);
    let sizes = [0, 28, most - 1, most, most + 1, 1 << 40];
    assert_eq!(
        sizes.map(room),
        [0, 28, u32::MAX - 1, u32::MAX, u32::MAX, u32::MAX]
    );
}

/// The stand-in buffer's four ranges of 16 bytes lie at multiples of the storage offset alignment and
/// apart: 16 bytes apart where the alignment is 16 or less, the alignment apart above it.
#[test]
fn the_stand_ins_ranges_are_aligned_and_apart() {
    assert_eq!(stand_in_layout(4), (16, 64));
    assert_eq!(stand_in_layout(16), (16, 64));
    assert_eq!(stand_in_layout(32), (32, 128));
    assert_eq!(stand_in_layout(256), (256, 1024));
}

/// A stream output dispatch binds each bound buffer's target, and each buffer not bound to its own
/// range of the stand-in: no two of its writable bindings overlap.
#[test]
fn each_unbound_stream_output_buffer_takes_its_own_stand_in_range() {
    fn range(buffer: &u8, offset: u64, size: u64) -> BufferRange<&u8> {
        BufferRange {
            buffer,
            offset,
            size,
        }
    }
    let (target, stand_in) = (1u8, 2u8);
    let bound = Some(range(&target, 512, 100));
    let other = Some(range(&target, 768, 64));
    assert_eq!(
        stream_out_ranges(&[None, bound, None, other], &stand_in, 256),
        [
            range(&stand_in, 0, 16),
            range(&target, 512, 100),
            range(&stand_in, 512, 16),
            range(&target, 768, 64),
        ]
    );
    assert_eq!(
        stream_out_ranges(&[None; STREAM_BUFFERS], &stand_in, 32),
        [
            range(&stand_in, 0, 16),
            range(&stand_in, 32, 16),
            range(&stand_in, 64, 16),
            range(&stand_in, 96, 16),
        ]
    );
}

/// The index words a compute program reads: bytes per index, the bytes from the bound words' start
/// to the API's offset, and the words bound: from the binding alignment at or below the offset to
/// the buffer's end (its size a whole number of words). 8-bit indices are refused by name.
#[test]
fn index_words_bind_from_the_alignment_below_the_offset() {
    let mut b = device();
    let buffer = b
        .create_buffer(&BufferDesc {
            size: 1024,
            usage: BufferUsage::INDEX | BufferUsage::STORAGE,
            intent: MapIntent::Rarely,
        })
        .unwrap();
    let words = |format, offset, size| {
        index_words::<WebGpu>(
            &StageIndex {
                buffer: &buffer,
                size,
                offset,
                format,
            },
            256,
        )
        .map(|(bytes, rest, range)| (bytes, rest, range.offset, range.size))
    };
    assert_eq!(words(IndexFormat::U16, 262, 1020), Ok((2, 6, 256, 764)));
    assert_eq!(words(IndexFormat::U32, 516, 1024), Ok((4, 4, 512, 512)));
    assert_eq!(words(IndexFormat::U16, 0, 8), Ok((2, 0, 0, 8)));
    assert_eq!(
        words(IndexFormat::U8, 0, 64),
        Err(StageError::Unsupported("StageIndexU8"))
    );
    b.destroy(Object::Buffer(buffer));
}

/// A helper's buffer grows to a power of two of at least the stand-in range's 16 bytes when it is
/// too small, and is kept when it is large enough.
#[test]
fn owned_buffers_grow_only_when_too_small() {
    let mut b = device();
    let mut owned = None;
    // The buffer's size, and the number WebGPU's back end keeps it under.
    let held = |o: &Option<Owned<WebGpu>>| o.as_ref().map(|o| (o.size, o.buffer.0));
    grow(&mut b, &mut owned, 3, BufferUsage::STORAGE).unwrap();
    let first = held(&owned).unwrap();
    assert_eq!(first.0, 16);
    grow(&mut b, &mut owned, 16, BufferUsage::STORAGE).unwrap();
    assert_eq!(held(&owned), Some(first));
    grow(&mut b, &mut owned, 300, BufferUsage::STORAGE).unwrap();
    let second = held(&owned).unwrap();
    assert_eq!(second.0, 512);
    grow(&mut b, &mut owned, 512, BufferUsage::STORAGE).unwrap();
    assert_eq!(held(&owned), Some(second));
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// `vs_geometry` with its inputs pulled, as a front converts it for the helper.
fn pulled_geometry_vertex() -> Converted {
    keyed(
        "vs_geometry.dxbc",
        &VariantKey {
            pulled: vec![(0, VertexFormat::Float32x3), (1, VertexFormat::Float32x4)],
            draw_base: DrawBaseSource::Helpers,
            ..Default::default()
        },
    )
}

/// A helper declared with stream output, for a draw with no stream output buffers bound and no
/// stage to run, does nothing: the front draws the vertex shader itself.
#[test]
fn a_draw_without_stream_output_through_a_vertex_shader_alone_runs_nothing() {
    let mut b = device();
    let vs = pulled_geometry_vertex();
    let so = StreamOutput {
        entries: vec![so_entry(0, Some("COLOR"), 0, 0, 4, 0)],
        strides: [0; STREAM_BUFFERS],
    };
    let mut stages = Stages::new(&mut b, &vs, None, Some(&so)).unwrap();
    let got = stages.run(
        &mut b,
        &StageDraw {
            vertex_sets: [None; MAX_BINDING_SETS],
            geometry_sets: [None; MAX_BINDING_SETS],
            index: None,
            topology: InputTopology::TriangleList,
            range: DrawRange::Vertices {
                first: 0,
                count: 9,
                first_instance: 0,
                instances: 1,
            },
            stream_output: None,
        },
    );
    assert!(matches!(got, Ok(None)), "a draw with nothing to run");
    assert!(stages.records.is_none(), "no records made");
    assert_eq!(b.take_slow_path_warnings(), []);
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// After [`Stages::destroy`] its objects are gone: the stand-in buffer's handle names nothing, so
/// destroying it again loses the device (WebGPU's back end answers `GpuError::GONE`).
#[test]
fn destroy_releases_the_helpers_objects() {
    let mut b = device();
    let vs = pulled_geometry_vertex();
    let so = StreamOutput {
        entries: vec![so_entry(0, Some("COLOR"), 0, 0, 4, 0)],
        strides: [0; STREAM_BUFFERS],
    };
    let stages = Stages::new(&mut b, &vs, None, Some(&so)).unwrap();
    let unused = stages.unused.clone();
    stages.destroy(&mut b);
    assert_eq!(b.status(), DeviceStatus::Ok);
    b.destroy(Object::Buffer(unused));
    assert_eq!(b.status(), DeviceStatus::Lost(LossReason::Error));
}

/// The line and numbered routes' records: the position, a slot for each location the pixel program
/// reads, then the slots of the vertex shader's clip distances (`vs_clip` writes two: one slot; `vs_line` none);
/// the final draw's vertices have one slot more, for the coverage values or the number. Each shader's are its own, one after another.
#[test]
fn line_and_numbered_records_hold_the_clip_distances_slot() {
    let mut b = device();
    for (vs, colour, clip_distances) in [
        ("vs_clip.dxbc", VertexFormat::Float32x2, 2),
        ("vs_line.dxbc", VertexFormat::Float32x4, 0),
        ("vs_clip.dxbc", VertexFormat::Float32x2, 2),
    ] {
        let vs = keyed(
            vs,
            &VariantKey {
                pulled: vec![(0, VertexFormat::Float32x3), (1, colour)],
                draw_base: DrawBaseSource::Helpers,
                ..Default::default()
            },
        );
        let location = vs
            .reflection
            .outputs
            .iter()
            .filter(|v| v.system.is_none())
            .map(|v| v.location + 1)
            .max()
            .unwrap_or(0);
        let pixel = |flags| VariantKey {
            flags,
            linked: LinkedValues {
                location,
                clip_distances: 0,
            },
            ..Default::default()
        };
        let clip_slots = clip_distances.min(1);
        let lines = pixel(VariantFlags::LINE_COVERAGE);
        let programs = super::super::line_programs(&vs, &lines).unwrap();
        assert_eq!(programs.clip_distances, clip_distances);
        let slots = programs.locations.len() as u32 + clip_slots;
        let stages = Stages::antialiased_lines(&mut b, &vs, &lines).unwrap();
        assert_eq!(stages.in_words, crate::build::VEC4 * (1 + slots));
        let made = stages.lines.as_ref().unwrap();
        assert_eq!(made.drawn_slots, slots + 1);
        let passed = [programs.interpolated, programs.linear];
        assert_eq!([made.interpolated, made.linear], passed);
        assert_eq!(made.passthrough.key, programs.passthrough.key);
        stages.destroy(&mut b);
        let numbered = pixel(VariantFlags::PRIMITIVE_ID_FROM_STAGE);
        let programs = super::super::primitive_programs(&vs, &numbered).unwrap();
        assert_eq!(programs.clip_distances, clip_distances);
        let slots = programs.locations.len() as u32 + clip_slots;
        let stages = Stages::primitive_numbered(&mut b, &vs, &numbered).unwrap();
        assert_eq!(stages.in_words, crate::build::VEC4 * (1 + slots));
        let made = stages.numbered.as_ref().unwrap();
        assert_eq!(made.drawn_slots, slots + 1);
        assert_eq!(made.passthrough.key, programs.passthrough.key);
        stages.destroy(&mut b);
    }
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// The programs made of a vertex shader for each route pass on that shader's own values, one shader after another: a slot for the
/// position, one for each value, one for its clip distances where it has any, and one for the number or the coverage.
#[test]
fn each_routes_programs_are_of_the_shader_they_are_made_of() {
    // The slots a program takes, or gives.
    let slots = |program: &ShaderModule, given: bool| -> Vec<u32> {
        let module = &program.module;
        let entry = &module.entry_points[0].function;
        let bindings: Vec<_> = match (given, &entry.result) {
            (false, _) => entry.arguments.iter().map(|a| a.binding.clone()).collect(),
            (true, None) => Vec::new(),
            (true, Some(result)) => match &module.types[result.ty].inner {
                naga::TypeInner::Struct { members, .. } => {
                    members.iter().map(|m| m.binding.clone()).collect()
                }
                other => panic!("{other:?}"),
            },
        };
        let mut slots: Vec<_> = bindings
            .iter()
            .filter_map(|b| match b {
                Some(naga::Binding::Location { location, .. }) => Some(*location),
                _ => None,
            })
            .collect();
        slots.sort_unstable();
        slots
    };
    let mut b = device();
    let mut computes = std::collections::HashMap::new();
    for (name, clip, cull) in [
        ("vs_clip.dxbc", 2, 0),
        ("vs_line.dxbc", 0, 0),
        ("vs_patch.dxbc", 0, 0),
        ("vs_cull.dxbc", 1, 3),
        ("vs_cull_read.dxbc", 2, 4),
        ("vs_clip.dxbc", 2, 0),
    ] {
        let vs = keyed(name, &VariantKey::default());
        let second = match name {
            "vs_clip.dxbc" => VertexFormat::Float32x2,
            _ => VertexFormat::Float32x4,
        };
        let pulled = VariantKey {
            pulled: match name {
                "vs_patch.dxbc" => Vec::new(),
                _ => vec![(0, VertexFormat::Float32x3), (1, second)],
            },
            draw_base: DrawBaseSource::Helpers,
            ..Default::default()
        };
        let pulled = keyed(name, &pulled);
        let locations = super::super::locations(&vs.reflection.outputs);
        let values = locations.len() as u32;
        let drawn = 1 + values + u32::from(clip > 0);
        let whole = |count| (0..count).collect::<Vec<_>>();
        let pixel = VariantKey {
            flags: VariantFlags::PRIMITIVE_ID_FROM_STAGE,
            linked: LinkedValues {
                location: 9,
                clip_distances: 0,
            },
            ..Default::default()
        };
        if cull > 0 {
            let programs = super::super::cull_programs(&pulled).unwrap();
            assert_eq!(programs.locations, locations, "{name}");
            let distances = (programs.clip_distances, programs.cull_distances);
            assert_eq!(distances, (clip, cull), "{name}");
            assert_eq!(slots(&programs.passthrough, false), whole(drawn), "{name}");
            let programs = super::super::cull_capture_programs(&vs).unwrap();
            assert_eq!(
                (programs.drawn_slots, programs.cull_distances),
                (drawn, cull)
            );
            assert_eq!(slots(&programs.passthrough, false), whole(drawn), "{name}");
            assert_eq!(slots(&programs.capture, true), whole(drawn + 1), "{name}");
            let stages = Stages::culled(&mut b, &pulled, None).unwrap();
            let vec4 = crate::build::VEC4;
            assert_eq!(stages.in_words, (drawn + 1) * vec4, "{name}");
            let made = stages.cull.as_ref().unwrap();
            assert_eq!(
                (made.words, made.drawn_slots),
                ((drawn + 1) * vec4, drawn - 1)
            );
            assert_eq!((made.cull_word, made.distances), (drawn * vec4, cull));
            stages.destroy(&mut b);
            continue;
        }
        let programs = super::super::streamed_programs(&vs).unwrap();
        assert_eq!(programs.locations, locations, "{name}");
        assert_eq!(programs.slots, drawn, "{name}");
        assert_eq!(slots(&programs.passthrough, false), whole(drawn), "{name}");
        assert_eq!(slots(&programs.capture, true), whole(drawn), "{name}");
        let programs = super::super::primitive_capture_programs(&vs, &pixel).unwrap();
        assert_eq!(
            (programs.drawn_slots, programs.cull_distances),
            (drawn + 1, 0)
        );
        assert_eq!(
            slots(&programs.passthrough, false),
            whole(drawn + 1),
            "{name}"
        );
        assert_eq!(slots(&programs.capture, true), whole(drawn), "{name}");
        let programs = super::super::primitive_programs(&pulled, &pixel).unwrap();
        assert_eq!(programs.locations, locations, "{name}");
        assert_eq!(programs.clip_distances, clip, "{name}");
        assert_eq!(
            slots(&programs.passthrough, false),
            whole(drawn + 1),
            "{name}"
        );
        // Its records are of its own values: no other's are written so.
        let before = computes.insert(programs.compute.key, name);
        assert!(
            before.is_none_or(|before| before == name),
            "{name}: {before:?}"
        );
        let programs = super::super::line_programs(&pulled, &pixel).unwrap();
        assert_eq!(programs.locations, locations, "{name}");
        assert_eq!(programs.clip_distances, clip, "{name}");
        assert_eq!(
            slots(&programs.passthrough, false),
            whole(drawn + 1),
            "{name}"
        );
    }
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// The records of a geometry stage are its own shader's, one after another: a slot for the position, one for each value and one for the
/// clip distances, then its cull distances', whose number and place the cull program is given.
#[test]
fn each_geometry_stages_records_are_its_own_shaders() {
    use wcontainers_gpu::reflect::SystemValue;
    let mut b = device();
    let pulled = VariantKey {
        pulled: vec![(0, VertexFormat::Float32x3), (1, VertexFormat::Float32x4)],
        draw_base: DrawBaseSource::Helpers,
        ..Default::default()
    };
    let [vs, culling] = ["vs_geometry.dxbc", "vs_cull.dxbc"].map(|name| keyed(name, &pulled));
    let whole = keyed("gs_cull.dxbc", &VariantKey::default());
    let distances = keyed("gs_distances.dxbc", &VariantKey::default());
    // As it is, without its second value, and with neither its last cull distance.
    let mut one_value = whole.clone();
    let outputs = &mut one_value.reflection.outputs;
    outputs.retain(|v| v.system.is_some() || v.semantic != "TEXCOORD");
    let mut two_culled = one_value.clone();
    let last =
        |v: &StageValue| v.system == Some(SystemValue::CullDistance) && v.semantic_index == 1;
    two_culled.reflection.outputs.retain(|v| !last(v));
    let plain = keyed("gs_cut.dxbc", &VariantKey::default());
    let vec4 = crate::build::VEC4;
    // The slots of a vertex it reads: the position and two values, or of `gs_distances` one value, the clip and the cull distances.
    for (vs, geometry, read, drawn, culled) in [
        (&vs, &whole, 3, 4, Some(3)),
        (&vs, &one_value, 3, 3, Some(3)),
        (&culling, &distances, 4, 4, Some(3)),
        (&vs, &plain, 3, 3, None),
        (&vs, &two_culled, 3, 3, Some(2)),
        (&vs, &whole, 3, 4, Some(3)),
    ] {
        let stages = Stages::new(&mut b, vs, Some(geometry), None).unwrap();
        assert_eq!(stages.in_words, read * vec4);
        let made = stages.geometry.as_ref().unwrap();
        let cull = made.cull.as_ref().map(|c| (c.cull_word, c.distances));
        assert_eq!(cull, culled.map(|distances| (drawn * vec4, distances)));
        assert_eq!(made.out_words, (drawn + u32::from(culled.is_some())) * vec4);
        assert_eq!(made.out_locations, drawn - 1);
        assert_eq!(made.passthrough.key, geometry.modules[1].key);
        stages.destroy(&mut b);
    }
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// The records of a vertex shader before a hull shader hold what that hull shader reads, and those of a domain shader before stream output
/// every value it gives, one pair of shaders after another.
#[test]
fn each_tessellated_stages_records_are_its_own_shaders() {
    let mut b = device();
    let plain = VariantKey::default();
    let vs = keyed("vs_patch.dxbc", &plain);
    let mut unread = keyed("hs_tri_odd_ccw.dxbc", &plain);
    unread.reflection.inputs.clear();
    let [tri, values] = ["hs_tri_odd_ccw.dxbc", "hs_values_odd_ccw.dxbc"].map(|n| keyed(n, &plain));
    for (hull, domain, read) in [
        (&tri, "ds_tri.dxbc", 1),
        (&values, "ds_values.dxbc", 1),
        (&unread, "ds_tri.dxbc", 0),
        (&tri, "ds_tri.dxbc", 1),
    ] {
        let domain = keyed(domain, &plain);
        let outputs = &domain.reflection.outputs;
        let own = outputs.iter().find(|v| v.system.is_none()).unwrap();
        let so = StreamOutput {
            entries: vec![so_entry(
                0,
                Some(&own.semantic),
                own.semantic_index,
                0,
                1,
                0,
            )],
            strides: [0; 4],
        };
        let stages = Stages::tessellated_with(&mut b, &vs, hull, &domain, None, Some(&so)).unwrap();
        let vec4 = crate::build::VEC4;
        assert_eq!(stages.in_words, (1 + read) * vec4);
        let given = super::super::locations(outputs).len() as u32;
        assert_eq!(stages.domain.as_ref().unwrap().words, (1 + given) * vec4);
        stages.destroy(&mut b);
    }
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// A patch in the hull stage's output: each output control point's locations (four words each),
/// then the patch constants' locations, then the factors (`hs_values_odd_ccw` gives four control
/// points of several values and constants beside its factors).
#[test]
fn a_patch_holds_its_control_points_then_its_constants_then_its_factors() {
    let mut b = device();
    let plain = VariantKey::default();
    let vs = keyed("vs_patch.dxbc", &plain);
    let hull = keyed("hs_values_odd_ccw.dxbc", &plain);
    let domain = keyed("ds_values.dxbc", &plain);
    let StageExtras::Hull {
        output_control_points,
        point_locations,
        constant_locations,
        ..
    } = hull.reflection.extras
    else {
        panic!("a hull shader")
    };
    assert_eq!(output_control_points, 4);
    let (points, constants) = (u32::from(point_locations), u32::from(constant_locations));
    assert!(points > 1 && constants > 1, "{points} {constants}");
    let stages = Stages::tessellated(&mut b, &vs, &hull, &domain).unwrap();
    let vec4 = crate::build::VEC4;
    assert_eq!(
        stages.hull.as_ref().unwrap().patch_words,
        4 * vec4 * points + vec4 * constants + tess::FACTOR_WORDS
    );
    stages.destroy(&mut b);
}

/// The tessellator takes every declaration its numbering has and refuses the others before any
/// pass: a domain past isolines (2), a partitioning past fractional even (3), an output past
/// counter-clockwise triangles (3), and isolines output as triangles. After a run its counts,
/// points and indices are there to draw from.
#[test]
fn the_tessellator_refuses_declarations_past_its_numbering() {
    let mut b = device();
    let mut t = Tessellator::new(&mut b).unwrap();
    let hull = b
        .create_buffer(&BufferDesc {
            size: 256,
            usage: BufferUsage::STORAGE | BufferUsage::COPY_DST,
            intent: MapIntent::Rarely,
        })
        .unwrap();
    let declared = |domain, partitioning, output| Tessellation {
        domain,
        partitioning,
        output,
    };
    let mut run = |b: &mut WebGpu, d: Tessellation| {
        let range = BufferRange {
            buffer: &hull,
            offset: 0,
            size: 256,
        };
        t.run(b, &d, range, 1, 1, 0)
    };
    for bad in [
        declared(3, 0, 3),
        declared(0, 4, 3),
        declared(0, 0, 4),
        declared(2, 0, 2),
    ] {
        assert!(
            matches!(run(&mut b, bad), Err(StageError::Declaration)),
            "{bad:?}"
        );
    }
    for good in [declared(2, 3, 1), declared(1, 1, 3), declared(0, 2, 0)] {
        assert!(run(&mut b, good).is_ok(), "{good:?}");
    }
    assert!(t.counts().is_some() && t.points().is_some() && t.indices().is_some());
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// The counts, points and indices words the tessellator leaves for `n` patches of `domain` with
/// every factor `factor` (integer partitioning, clockwise triangles), read for `points` points and
/// `indices` indices.
fn tessellated(
    domain: u8,
    factor: f32,
    n: u32,
    points: u32,
    indices: u32,
) -> (Vec<u32>, Vec<u32>, Vec<u32>) {
    tessellated_under(domain, 0, factor.to_bits(), n, points, indices)
}

/// As [`tessellated`], of `partitioning` ([`Tessellation`]'s codes), every factor the float of
/// `factor_bits`.
fn tessellated_under(
    domain: u8,
    partitioning: u8,
    factor_bits: u32,
    n: u32,
    points: u32,
    indices: u32,
) -> (Vec<u32>, Vec<u32>, Vec<u32>) {
    let factors = [factor_bits; tess::FACTOR_WORDS as usize];
    tessellated_with(domain, partitioning, factors, n, points, indices)
}

/// As [`tessellated_under`], each patch's factor words `factors` (a triangle's edges in words 0 to
/// 2 and its inner factor in 4; a quad's edges in 0 to 3 and its inner factors in 4 and 5).
fn tessellated_with(
    domain: u8,
    partitioning: u8,
    factors: [u32; tess::FACTOR_WORDS as usize],
    n: u32,
    points: u32,
    indices: u32,
) -> (Vec<u32>, Vec<u32>, Vec<u32>) {
    let declared = Tessellation {
        domain,
        partitioning,
        output: 2,
    };
    tessellated_as(&declared, factors, n, points, indices)
}

/// As [`tessellated_with`], under the declaration `declared` (an isoline patch is drawn as points
/// or lines).
fn tessellated_as(
    declared: &Tessellation,
    factors: [u32; tess::FACTOR_WORDS as usize],
    n: u32,
    points: u32,
    indices: u32,
) -> (Vec<u32>, Vec<u32>, Vec<u32>) {
    tessellated_in(declared, factors, (n, n), points, indices)
}

/// As [`tessellated_as`], of `n` patches, `primitives` of them an instance.
fn tessellated_in(
    declared: &Tessellation,
    factors: [u32; tess::FACTOR_WORDS as usize],
    (n, primitives): (u32, u32),
    points: u32,
    indices: u32,
) -> (Vec<u32>, Vec<u32>, Vec<u32>) {
    let mut b = device();
    let mut t = Tessellator::new(&mut b).unwrap();
    let mut header = alloc::vec![tess::NO_SLOT; tess::HEADER_WORDS as usize];
    header[tess::PATCH_WORDS as usize] = tess::FACTOR_WORDS;
    header[tess::POINT_WORDS as usize] = 0;
    header[tess::CONSTANT_BASE as usize] = 0;
    header[tess::FACTOR_BASE as usize] = 0;
    let factors = (0..n).flat_map(|_| factors);
    let bytes: Vec<u8> = header
        .into_iter()
        .chain(factors)
        .flat_map(u32::to_le_bytes)
        .collect();
    let hull = b
        .create_buffer(&BufferDesc {
            size: bytes.len() as u64,
            usage: BufferUsage::STORAGE | BufferUsage::COPY_DST,
            intent: MapIntent::Rarely,
        })
        .unwrap();
    b.write_buffer(&hull, 0, &bytes, WriteMode::Ordered);
    let range = BufferRange {
        buffer: &hull,
        offset: 0,
        size: bytes.len() as u64,
    };
    t.run(&mut b, declared, range, n, primitives, 0).unwrap();
    let counts = words(
        &mut b,
        t.counts().unwrap(),
        u64::from(tess::COUNTS_BASE + 2 * n) * 4,
    );
    let points = words(&mut b, t.points().unwrap(), u64::from(points) * 16);
    let header = u64::from(tess::INDEX_HEADER);
    let indices = words(
        &mut b,
        t.indices().unwrap(),
        (header + u64::from(indices)) * 4,
    );
    t.destroy(&mut b);
    b.destroy(Object::Buffer(hull));
    assert_eq!(b.status(), DeviceStatus::Ok);
    (counts, points, indices)
}

/// Checks that patch `p`'s `per` indices, from its first index, name points under its own number
/// (patch and primitive), and gives those points' (u, v).
fn patch_points(
    (counts, points, indices): &(Vec<u32>, Vec<u32>, Vec<u32>),
    p: u32,
    per: u32,
) -> Vec<(f32, f32)> {
    // A patch's first index counts the header's words, as the draw does.
    let first = counts[(tess::COUNTS_BASE + 2 * p + 1) as usize] as usize;
    assert_eq!(
        first,
        (tess::INDEX_HEADER + per * p) as usize,
        "patch {p}'s first index"
    );
    indices[first..first + per as usize]
        .iter()
        .map(|&i| {
            let point = &points[4 * i as usize..4 * i as usize + 4];
            assert_eq!((point[2], point[3]), (p, p), "patch {p}'s point {i}");
            (f32::from_bits(point[0]), f32::from_bits(point[1]))
        })
        .collect()
}

/// At factor 1, Direct3D's tessellator makes one triangle a triangle patch, at the domain's three
/// corners, (u, v) = (1, 0), (0, 1) and (0, 0). For 100 patches, more than one workgroup of 64,
/// the draw counts 300 indices and 300 points, and each patch's three indices, from its first
/// index, name three points under its own number at those corners.
#[test]
fn the_tessellator_makes_each_patch_of_more_than_one_workgroup() {
    const N: u32 = 100;
    let made = tessellated(0, 1.0, N, 3 * N, 3 * N);
    assert_eq!(made.0[0], 3 * N, "indices drawn");
    assert_eq!(made.0[tess::POINT_TOTAL as usize], 3 * N, "points made");
    assert_eq!(made.2[0], 3 * N, "the index header holds the total");
    for p in 0..N {
        let mut corners = patch_points(&made, p, 3);
        corners.sort_by(|a, c| a.partial_cmp(c).unwrap());
        assert_eq!(corners, [(0.0, 0.0), (0.0, 1.0), (1.0, 0.0)], "patch {p}");
    }
}

/// The patches of a draw of instances are numbered from zero in each instance: two of one patch are both its patch 0.
#[test]
fn a_patchs_number_starts_again_with_each_instance() {
    let declared = Tessellation {
        domain: 0,
        partitioning: 0,
        output: 2,
    };
    let factors = [1.0f32.to_bits(); tess::FACTOR_WORDS as usize];
    for (primitives, numbers) in [(1, [0, 0]), (2, [0, 1])] {
        let (_, points, _) = tessellated_in(&declared, factors, (2, primitives), 6, 6);
        let held = [0, 3].map(|point| (points[4 * point + 2], points[4 * point + 3]));
        assert_eq!(held, [(0, numbers[0]), (1, numbers[1])], "{primitives}");
    }
}

/// At factor 64 everywhere (Direct3D's largest), a quad patch is a grid of 64 by 64 squares:
/// 65 * 65 = 4225 points and 2 * 64 * 64 = 8192 triangles, 24576 indices. For two patches the
/// draw counts twice that, and every index of each patch names one of its own points.
#[test]
fn the_tessellator_holds_two_quads_at_the_largest_factor() {
    const POINTS: u32 = 65 * 65;
    const INDICES: u32 = 3 * 2 * 64 * 64;
    assert_eq!(tess::PATCH_BOUND, (POINTS, INDICES));
    let made = tessellated(1, 64.0, 2, 2 * POINTS, 2 * INDICES);
    assert_eq!(made.0[0], 2 * INDICES, "indices drawn");
    assert_eq!(
        made.0[tess::POINT_TOTAL as usize],
        2 * POINTS,
        "points made"
    );
    for p in 0..2 {
        assert_eq!(patch_points(&made, p, INDICES).len(), INDICES as usize);
    }
}

/// A factor that is NaN culls its patch, whatever its fraction bits (Direct3D's rule): two triangle
/// patches whose every factor is the quiet NaN 0x7fc00000, or 0x7f800001, draw no index and make no
/// point.
#[test]
fn a_nan_factor_culls_its_patch_whatever_its_fraction() {
    for nan in [0x7fc0_0000, 0x7f80_0001] {
        let made = tessellated_under(0, 0, nan, 2, 3, 3);
        assert_eq!(made.0[0], 0, "indices drawn for {nan:#x}");
        assert_eq!(
            made.0[tess::POINT_TOTAL as usize],
            0,
            "points made for {nan:#x}"
        );
    }
}

/// Integer partitioning rounds a factor up (Direct3D's rule): a triangle patch at 2.5 everywhere
/// is tessellated at 3. An odd factor leaves a triangle at the centre: an outer ring of 3 segments
/// an edge (9 points) around a ring of 1 (3 points), 12 points; 9 + 3 triangles between the rings
/// and the centre one, 13 triangles, 39 indices.
#[test]
fn integer_partitioning_rounds_a_factor_up() {
    let made = tessellated(0, 2.5, 1, 12, 39);
    assert_eq!(made.0[0], 39, "indices drawn");
    assert_eq!(made.0[tess::POINT_TOTAL as usize], 12, "points made");
}

/// Fractional even partitioning takes a factor up to the next even number of segments (Direct3D's
/// rule): a quad patch at 3.0 everywhere has 4 segments on every edge and both inner axes, the grid
/// of a quad at 4: 5 * 5 = 25 points and 2 * 4 * 4 = 32 triangles, 96 indices.
#[test]
fn fractional_even_partitioning_takes_a_factor_up_to_an_even_count() {
    let made = tessellated_under(1, 3, 3f32.to_bits(), 1, 25, 96);
    assert_eq!(made.0[0], 96, "indices drawn");
    assert_eq!(made.0[tess::POINT_TOTAL as usize], 25, "points made");
}

/// The (u, v) of the first `n` points the tessellator made, as f32 bits, sorted.
fn point_bits(made: &(Vec<u32>, Vec<u32>, Vec<u32>), n: usize) -> Vec<(u32, u32)> {
    let mut got: Vec<_> = made.1[..4 * n].chunks(4).map(|p| (p[0], p[1])).collect();
    got.sort_unstable();
    got
}

/// Every (u, v) of a quad grid whose rows and columns lie at `at` (in steps of 2^-16, the
/// reference's fixed point), as f32 bits, sorted.
fn grid_bits(at: &[u32]) -> Vec<(u32, u32)> {
    let bits = |x: u32| (x as f32 / 65536.0).to_bits();
    let mut want: Vec<_> = at
        .iter()
        .flat_map(|&u| at.iter().map(move |&v| (bits(u), bits(v))))
        .collect();
    want.sort_unstable();
    want
}

/// Fractional even partitioning places a factor's points as the blend, by its fraction, of the
/// places at the even counts either side (Direct3D's reference tessellator): at 3.0, halfway between
/// 2 segments (0, 1/2, 1, the two middle points together) and 4 (0, 1/4, 1/2, 3/4, 1), so a quad
/// at 3.0 everywhere is the grid of 0, 3/8, 1/2, 5/8 and 1 on both axes.
#[test]
fn fractional_even_partitioning_places_points_between_the_even_counts() {
    let made = tessellated_under(1, 3, 3f32.to_bits(), 1, 25, 96);
    let want = grid_bits(&[0, 0x6000, 0x8000, 0xa000, 0x10000]);
    assert_eq!(point_bits(&made, 25), want, "the points of a quad at 3.0");
}

/// Fractional odd partitioning blends the places at the odd counts either side (Direct3D's
/// reference tessellator): at 2.0, halfway between 1 segment and 3 (0, 1/3, 2/3, 1), the new points
/// grow from the ends, so a quad at 2.0 everywhere is the grid of 0, 1/6, 5/6 and 1 (to the nearest
/// 2^-16, each measured from its nearer end) on both axes: 16 points, 3 by 3 squares, 54 indices.
#[test]
fn fractional_odd_partitioning_places_points_between_the_odd_counts() {
    let made = tessellated_under(1, 2, 2f32.to_bits(), 1, 16, 54);
    assert_eq!(made.0[0], 54, "indices drawn");
    assert_eq!(made.0[tess::POINT_TOTAL as usize], 16, "points made");
    let want = grid_bits(&[0, 0x2aab, 0x10000 - 0x2aab, 0x10000]);
    assert_eq!(point_bits(&made, 16), want, "the points of a quad at 2.0");
}

/// Integer partitioning places a factor's points evenly: a quad at 3 everywhere is the grid of 0,
/// 1/3, 2/3 and 1 on both axes, each third to the 2^-16 below it measured from its nearer end (the
/// reference's 16-bit reciprocal of 3 is 0x5555): 16 points, 54 indices.
#[test]
fn integer_partitioning_places_points_evenly() {
    let made = tessellated(1, 3.0, 1, 16, 54);
    assert_eq!(made.0[0], 54, "indices drawn");
    assert_eq!(made.0[tess::POINT_TOTAL as usize], 16, "points made");
    let want = grid_bits(&[0, 0x5555, 0x10000 - 0x5555, 0x10000]);
    assert_eq!(point_bits(&made, 16), want, "the points of a quad at 3");
}

/// Fractional even partitioning clamps a factor to at least 2 (Direct3D's rule): a quad at 1.5
/// everywhere is the quad at 2, the grid of 0, 1/2 and 1 on both axes, 9 points and 8 triangles.
#[test]
fn fractional_even_partitioning_takes_a_factor_below_two_as_two() {
    let made = tessellated_under(1, 3, 1.5f32.to_bits(), 1, 9, 24);
    assert_eq!(made.0[0], 24, "indices drawn");
    assert_eq!(made.0[tess::POINT_TOTAL as usize], 9, "points made");
    let want = grid_bits(&[0, 0x8000, 0x10000]);
    assert_eq!(point_bits(&made, 9), want, "the points of a quad at 1.5");
}

/// A NaN inner factor takes the lower bound (Direct3D's rule; only an edge factor culls): a triangle
/// with edges at 3 and its inner factor NaN is tessellated with inner factor 1, its 9 edge points
/// around one point at the centre, 10 points and 9 triangles, 27 indices.
#[test]
fn a_nan_inner_factor_takes_the_lower_bound() {
    for nan in [0x7fc0_0000, 0x7f80_0001] {
        let three = 3f32.to_bits();
        let factors = [three, three, three, 0, nan, 0, 0, 0];
        let made = tessellated_with(0, 0, factors, 1, 10, 27);
        assert_eq!(made.0[0], 27, "indices drawn for {nan:#x}");
        assert_eq!(
            made.0[tess::POINT_TOTAL as usize],
            10,
            "points made for {nan:#x}"
        );
    }
}

/// Under fractional even partitioning a NaN inner factor takes that partitioning's lower bound, 2: a
/// quad with edges at 2 and both inner factors NaN is the quad at 2, the grid of 0, 1/2 and 1 on
/// both axes, its one inner point at the centre.
#[test]
fn a_nan_inner_factor_takes_fractional_evens_lower_bound() {
    for nan in [0x7fc0_0000, 0x7f80_0001] {
        let two = 2f32.to_bits();
        let factors = [two, two, two, two, nan, nan, 0, 0];
        let made = tessellated_with(1, 3, factors, 1, 9, 24);
        assert_eq!(made.0[0], 24, "indices drawn for {nan:#x}");
        assert_eq!(
            made.0[tess::POINT_TOTAL as usize],
            9,
            "points made for {nan:#x}"
        );
        let want = grid_bits(&[0, 0x8000, 0x10000]);
        assert_eq!(point_bits(&made, 9), want, "the points for {nan:#x}");
    }
}

/// A factor past 64, an infinity included, takes 64 (Direct3D's largest): a quad at 1000 or at
/// infinity everywhere is the quad at 64, 65 * 65 points and 24576 indices.
#[test]
fn a_factor_past_the_largest_takes_the_largest() {
    const POINTS: u32 = 65 * 65;
    const INDICES: u32 = 3 * 2 * 64 * 64;
    for big in [1000f32.to_bits(), f32::INFINITY.to_bits()] {
        let made = tessellated_under(1, 0, big, 1, POINTS, INDICES);
        assert_eq!(made.0[0], INDICES, "indices drawn for {big:#x}");
        assert_eq!(
            made.0[tess::POINT_TOTAL as usize],
            POINTS,
            "points made for {big:#x}"
        );
    }
}

/// Fractional odd partitioning clamps a factor to at most 63, its largest odd count (Direct3D's
/// rule): a quad at 64 everywhere is the grid of a quad at 63, 64 * 64 points and 2 * 63 * 63
/// triangles, 23814 indices.
#[test]
fn fractional_odd_partitioning_takes_a_factor_past_63_as_63() {
    const POINTS: u32 = 64 * 64;
    const INDICES: u32 = 3 * 2 * 63 * 63;
    let made = tessellated_under(1, 2, 64f32.to_bits(), 1, POINTS, INDICES);
    assert_eq!(made.0[0], INDICES, "indices drawn");
    assert_eq!(made.0[tess::POINT_TOTAL as usize], POINTS, "points made");
}

/// A factor below 1 takes 1 under fractional odd partitioning (Direct3D's rule): a triangle with
/// edges at 1 and its inner factor 0.5 is the one triangle at the domain's corners, 3 points.
#[test]
fn a_factor_below_the_least_takes_the_least() {
    let one = 1f32.to_bits();
    let factors = [one, one, one, 0, 0.5f32.to_bits(), 0, 0, 0];
    let made = tessellated_with(0, 2, factors, 1, 3, 3);
    assert_eq!(made.0[0], 3, "indices drawn");
    assert_eq!(made.0[tess::POINT_TOTAL as usize], 3, "points made");
}

/// The (u, v) of a domain point in steps of 2^-16 (the reference's fixed point), as f32 bits.
fn at(u: u32, v: u32) -> (u32, u32) {
    let bits = |x: u32| (x as f32 / 65536.0).to_bits();
    (bits(u), bits(v))
}

/// The (u, v) of the `n` points the tessellator made from point `first`, as f32 bits, sorted.
fn points_from(made: &(Vec<u32>, Vec<u32>, Vec<u32>), first: usize, n: usize) -> Vec<(u32, u32)> {
    let mut got: Vec<_> = made.1[4 * first..4 * (first + n)]
        .chunks(4)
        .map(|p| (p[0], p[1]))
        .collect();
    got.sort_unstable();
    got
}

/// Each `(u, v)` of `want`, in steps of 2^-16, as f32 bits, sorted.
fn sorted_at(want: &[(u32, u32)]) -> Vec<(u32, u32)> {
    let mut want: Vec<_> = want.iter().map(|&(u, v)| at(u, v)).collect();
    want.sort_unstable();
    want
}

/// Under fractional odd partitioning, once any factor is past 1 (by more than half of 2^-16), an
/// inner factor is raised to at least 1 + 2^-16 (Direct3D's reference tessellator), so a ring of
/// inner points is made even for an inner factor at or below 1. At 1 + 2^-16 the ring lies at the
/// odd counts 1 and 3 blended by 2^-16, which rounds to 1: on the domain's corners. A quad with
/// edges at 3 (12 points on its border) and both inner factors 0.5, or 1, makes 16 points, its last
/// four at the corners (0, 0), (1, 0), (0, 1) and (1, 1).
#[test]
fn fractional_odd_raises_a_quads_inner_factor_past_one_once_an_edge_is() {
    let three = 3f32.to_bits();
    for inner in [0.5f32, 1.0] {
        let i = inner.to_bits();
        let made = tessellated_with(1, 2, [three, three, three, three, i, i, 0, 0], 1, 16, 0);
        assert_eq!(made.0[tess::POINT_TOTAL as usize], 16, "points at {inner}");
        let corners = [(0, 0), (0x10000, 0), (0, 0x10000), (0x10000, 0x10000)];
        assert_eq!(
            points_from(&made, 12, 4),
            sorted_at(&corners),
            "the inner ring at {inner}"
        );
    }
}

/// As for a quad, a triangle's inner factor under fractional odd partitioning is raised to 1 + 2^-16
/// once an edge is past 1: with edges at 3 (9 points on its border) and an inner factor of 0.5, or 1,
/// it makes 12 points, its last three at the domain's corners (u, v) = (0, 1), (0, 0) and (1, 0).
#[test]
fn fractional_odd_raises_a_triangles_inner_factor_past_one_once_an_edge_is() {
    let three = 3f32.to_bits();
    for inner in [0.5f32, 1.0] {
        let made = tessellated_with(
            0,
            2,
            [three, three, three, 0, inner.to_bits(), 0, 0, 0],
            1,
            12,
            0,
        );
        assert_eq!(made.0[tess::POINT_TOTAL as usize], 12, "points at {inner}");
        let corners = [(0, 0x10000), (0, 0), (0x10000, 0)];
        assert_eq!(
            points_from(&made, 9, 3),
            sorted_at(&corners),
            "the inner ring at {inner}"
        );
    }
}

/// Any one edge past 1 raises the inner factors (fractional odd), however little past 1.5 or 3 it
/// is: a quad with that edge at 1.25 or 3 (3 segments either way), the others at 1 (6 points on its
/// border) and both inner factors 0.5 makes 10 points, its last four at the corners; a triangle with
/// one edge at 1.25 or 3 and the others at 1 (5 border points) makes 8, its last three at its
/// corners.
#[test]
fn fractional_odd_raises_the_inner_factors_for_any_one_edge_past_one() {
    let (one, half) = (1f32.to_bits(), 0.5f32.to_bits());
    for past in [1.25f32, 3.0] {
        for e in 0..4 {
            let mut factors = [one, one, one, one, half, half, 0, 0];
            factors[e] = past.to_bits();
            let made = tessellated_with(1, 2, factors, 1, 10, 0);
            assert_eq!(
                made.0[tess::POINT_TOTAL as usize],
                10,
                "quad points, edge {e} at {past}"
            );
            let corners = [(0, 0), (0x10000, 0), (0, 0x10000), (0x10000, 0x10000)];
            assert_eq!(
                points_from(&made, 6, 4),
                sorted_at(&corners),
                "quad, edge {e} at {past}"
            );
        }
        for e in 0..3 {
            let mut factors = [one, one, one, 0, half, 0, 0, 0];
            factors[e] = past.to_bits();
            let made = tessellated_with(0, 2, factors, 1, 8, 0);
            assert_eq!(
                made.0[tess::POINT_TOTAL as usize],
                8,
                "triangle points, edge {e} at {past}"
            );
            let corners = [(0, 0x10000), (0, 0), (0x10000, 0)];
            assert_eq!(
                points_from(&made, 5, 3),
                sorted_at(&corners),
                "triangle, edge {e} at {past}"
            );
        }
    }
}

/// An inner factor of a quad just past 1 raises the other too (fractional odd): with edges at 1 (4
/// border points), inner factors 1.25 and 0.5 make 8 points. On the axis at 1.25 the ring lies at
/// the odd counts 1 and 3 blended by its half fraction 1/8: the third 0x5555 times 1/8, rounded, is
/// 0xaab from either end; on the axis raised to 1 + 2^-16 it lies at 0 and 1.
#[test]
fn fractional_odd_raises_the_other_inner_factor_for_one_just_past_one() {
    let (one, past, half) = (1f32.to_bits(), 1.25f32.to_bits(), 0.5f32.to_bits());
    let (near, far) = (0xaab, 0x10000 - 0xaab);
    let cases = [
        (
            [past, half],
            [(near, 0), (near, 0x10000), (far, 0), (far, 0x10000)],
        ),
        (
            [half, past],
            [(0, near), (0, far), (0x10000, near), (0x10000, far)],
        ),
    ];
    for (inner, want) in cases {
        let made = tessellated_with(
            1,
            2,
            [one, one, one, one, inner[0], inner[1], 0, 0],
            1,
            8,
            0,
        );
        assert_eq!(
            made.0[tess::POINT_TOTAL as usize],
            8,
            "points for {inner:x?}"
        );
        assert_eq!(
            points_from(&made, 4, 4),
            sorted_at(&want),
            "the ring for {inner:x?}"
        );
    }
}

/// A quad whose every factor is 1 is two triangles over its four corners, under integer and
/// fractional odd partitioning, a factor below 1 taken up to 1 (Direct3D's reference tessellator):
/// 4 points and 6 indices, one triangle (0, 0), (1, 0), (0, 1) and the other (1, 0), (1, 1), (0, 1).
#[test]
fn a_quad_at_one_is_two_triangles_over_its_corners() {
    let (one, half) = (1f32.to_bits(), 0.5f32.to_bits());
    let cases = [
        (0, [one, one, one, one, one, one, 0, 0]),
        (2, [one, one, one, one, one, one, 0, 0]),
        (2, [one, one, one, one, half, half, 0, 0]),
        (2, [half, half, half, half, half, half, 0, 0]),
    ];
    let mut want = [
        sorted_at(&[(0, 0), (0x10000, 0), (0, 0x10000)]),
        sorted_at(&[(0x10000, 0), (0x10000, 0x10000), (0, 0x10000)]),
    ];
    want.sort_unstable();
    for (partitioning, factors) in cases {
        let made = tessellated_with(1, partitioning, factors, 1, 4, 6);
        let case = format!("partitioning {partitioning}, {factors:x?}");
        assert_eq!(made.0[0], 6, "indices drawn, {case}");
        assert_eq!(made.0[tess::POINT_TOTAL as usize], 4, "points made, {case}");
        let mut got: Vec<Vec<(u32, u32)>> = patch_points(&made, 0, 6)
            .chunks(3)
            .map(|t| {
                let mut t: Vec<_> = t.iter().map(|&(u, v)| (u.to_bits(), v.to_bits())).collect();
                t.sort_unstable();
                t
            })
            .collect();
        got.sort_unstable();
        assert_eq!(got, want, "the triangles, {case}");
    }
}

/// Either inner factor of a quad past 1 raises the other (fractional odd): with edges at 1 (4 border
/// points), inner factors 0.5 and 3 make 8 points; the ring's four lie at 0 and 1 on the axis at
/// 1 + 2^-16 and at 1/3 and 2/3 (0x5555 and 0x10000 - 0x5555) on the axis at 3.
#[test]
fn fractional_odd_raises_one_inner_factor_past_one_for_the_other() {
    let (one, three, half) = (1f32.to_bits(), 3f32.to_bits(), 0.5f32.to_bits());
    let (third, two_thirds) = (0x5555, 0x10000 - 0x5555);
    let cases = [
        (
            [half, three],
            [
                (0, third),
                (0, two_thirds),
                (0x10000, third),
                (0x10000, two_thirds),
            ],
        ),
        (
            [three, half],
            [
                (third, 0),
                (third, 0x10000),
                (two_thirds, 0),
                (two_thirds, 0x10000),
            ],
        ),
    ];
    for (inner, want) in cases {
        let made = tessellated_with(
            1,
            2,
            [one, one, one, one, inner[0], inner[1], 0, 0],
            1,
            8,
            0,
        );
        assert_eq!(
            made.0[tess::POINT_TOTAL as usize],
            8,
            "points for {inner:x?}"
        );
        assert_eq!(
            points_from(&made, 4, 4),
            sorted_at(&want),
            "the ring for {inner:x?}"
        );
    }
}

/// Under integer partitioning a quad's inner factor of 1 counts as even (Direct3D's reference
/// tessellator), so it makes one point at the centre, as at 2: with edges at 2 the quad is the grid
/// of 0, 1/2 and 1 on both axes, 9 points and 8 triangles, 24 indices; with edges at 3 it is its 12
/// border points around the centre, 13 points and 12 triangles, 36 indices. An inner factor of 0.5
/// is taken up to 1 and gives the same.
#[test]
fn integer_partitioning_takes_a_quads_inner_factor_of_one_as_even() {
    let (two, three) = (2f32.to_bits(), 3f32.to_bits());
    for inner in [1f32, 0.5] {
        let i = inner.to_bits();
        let made = tessellated_with(1, 0, [two, two, two, two, i, i, 0, 0], 1, 9, 24);
        assert_eq!(made.0[0], 24, "indices drawn, edges 2, inner {inner}");
        assert_eq!(
            made.0[tess::POINT_TOTAL as usize],
            9,
            "points made, edges 2, inner {inner}"
        );
        let want = grid_bits(&[0, 0x8000, 0x10000]);
        assert_eq!(
            point_bits(&made, 9),
            want,
            "the points, edges 2, inner {inner}"
        );
        let made = tessellated_with(1, 0, [three, three, three, three, i, i, 0, 0], 1, 13, 36);
        assert_eq!(made.0[0], 36, "indices drawn, edges 3, inner {inner}");
        assert_eq!(
            made.0[tess::POINT_TOTAL as usize],
            13,
            "points made, edges 3, inner {inner}"
        );
        assert_eq!(
            points_from(&made, 12, 1),
            [at(0x8000, 0x8000)],
            "the centre, inner {inner}"
        );
    }
}

/// A quad whose factors are all 1 but one at 2 (integer partitioning) is no longer the two triangles
/// over its corners: an inner factor at 2 adds the centre, 5 points and a triangle from it to each
/// edge, 12 indices; an edge at 2 adds that edge's middle and the centre (the inner factor of 1
/// counting as even), 6 points and a triangle from the centre to each of the 5 edge segments, 15
/// indices. Edge 0 lies at u = 0, edge 1 at v = 0, edge 2 at u = 1 and edge 3 at v = 1.
#[test]
fn a_quad_with_one_factor_past_one_is_not_two_triangles() {
    let (one, two) = (1f32.to_bits(), 2f32.to_bits());
    let corners = [(0, 0), (0x10000, 0), (0, 0x10000), (0x10000, 0x10000)];
    let centre = (0x8000, 0x8000);
    let middles = [
        (0, 0x8000),
        (0x8000, 0),
        (0x10000, 0x8000),
        (0x8000, 0x10000),
    ];
    for at in 0..6 {
        let mut factors = [one, one, one, one, one, one, 0, 0];
        factors[at] = two;
        let mut want = corners.to_vec();
        want.push(centre);
        if at < 4 {
            want.push(middles[at]);
        }
        let (points, indices) = (want.len() as u32, 3 * (want.len() as u32 - 1));
        let made = tessellated_with(1, 0, factors, 1, points, indices);
        assert_eq!(made.0[0], indices, "indices drawn, factor {at} at 2");
        assert_eq!(
            made.0[tess::POINT_TOTAL as usize],
            points,
            "points made, factor {at} at 2"
        );
        assert_eq!(
            point_bits(&made, points as usize),
            sorted_at(&want),
            "the points, factor {at} at 2"
        );
    }
}

/// As for a quad, a triangle whose factors are all 1 but one at 2 (integer partitioning) is no longer
/// the one triangle over its corners: its inner factor at 2 adds the centre, 4 points and 3
/// triangles, 9 indices; an edge at 2 adds that edge's middle and the centre (the inner factor of 1
/// counting as even), 5 points and 4 triangles, 12 indices.
#[test]
fn a_triangle_with_one_factor_past_one_is_not_one_triangle() {
    let (one, two) = (1f32.to_bits(), 2f32.to_bits());
    for (at, points, indices) in [(4, 4, 9), (0, 5, 12), (1, 5, 12), (2, 5, 12)] {
        let mut factors = [one, one, one, 0, one, 0, 0, 0];
        factors[at] = two;
        let made = tessellated_with(0, 0, factors, 1, points, indices);
        assert_eq!(made.0[0], indices, "indices drawn, factor {at} at 2");
        assert_eq!(
            made.0[tess::POINT_TOTAL as usize],
            points,
            "points made, factor {at} at 2"
        );
    }
}

/// An isoline patch (integer partitioning, drawn as lines) of `density` and `detail`: its point
/// and index totals and its points, read for `points` points and `indices` indices.
fn isolines(
    density: f32,
    detail: f32,
    points: u32,
    indices: u32,
) -> (Vec<u32>, Vec<u32>, Vec<u32>) {
    let declared = Tessellation {
        domain: 2,
        partitioning: 0,
        output: 1,
    };
    let factors = [density.to_bits(), detail.to_bits(), 0, 0, 0, 0, 0, 0];
    tessellated_as(&declared, factors, 1, points, indices)
}

/// An isoline patch's density is clamped to 1 to 64 and taken up to a whole number of lines, which
/// lie at v = k / lines for k below the count (Direct3D's rule: the line at v = 1 is not drawn);
/// at detail 1 each line is one segment from u = 0 to 1. A density of 64, 1000 or infinity makes 64
/// lines, 128 points and 128 indices; 2.5 makes 3 lines at 0, 1/3 and 2/3 (0x5555 and
/// 0x10000 - 0x5555); 0.5 makes the one line at v = 0.
#[test]
fn an_isoline_density_is_clamped_and_taken_up_to_whole_lines() {
    for density in [64f32, 1000.0, f32::INFINITY] {
        let made = isolines(density, 1.0, 128, 128);
        assert_eq!(made.0[0], 128, "indices drawn at density {density}");
        assert_eq!(
            made.0[tess::POINT_TOTAL as usize],
            128,
            "points made at density {density}"
        );
        let want: Vec<_> = (0..64)
            .flat_map(|k| [(0, k * 0x400), (0x10000, k * 0x400)])
            .collect();
        assert_eq!(
            point_bits(&made, 128),
            sorted_at(&want),
            "the lines at density {density}"
        );
    }
    let made = isolines(2.5, 1.0, 6, 6);
    assert_eq!(made.0[0], 6, "indices drawn at density 2.5");
    assert_eq!(
        made.0[tess::POINT_TOTAL as usize],
        6,
        "points made at density 2.5"
    );
    let want: Vec<_> = [0, 0x5555, 0x10000 - 0x5555]
        .into_iter()
        .flat_map(|v| [(0, v), (0x10000, v)])
        .collect();
    assert_eq!(
        point_bits(&made, 6),
        sorted_at(&want),
        "the lines at density 2.5"
    );
    let made = isolines(0.5, 1.0, 2, 2);
    assert_eq!(made.0[0], 2, "indices drawn at density 0.5");
    assert_eq!(
        made.0[tess::POINT_TOTAL as usize],
        2,
        "points made at density 0.5"
    );
    assert_eq!(
        point_bits(&made, 2),
        sorted_at(&[(0, 0), (0x10000, 0)]),
        "the line at density 0.5"
    );
}

/// An isoline patch's detail is clamped to 1 to 64 under integer partitioning: at density 1, a
/// detail of 100 is the line at v = 0 cut in 64 segments at u = k / 64, 65 points and 128 indices,
/// and a detail of 0.5 is one segment, 2 points.
#[test]
fn an_isoline_detail_is_clamped() {
    let made = isolines(1.0, 100.0, 65, 128);
    assert_eq!(made.0[0], 128, "indices drawn at detail 100");
    assert_eq!(
        made.0[tess::POINT_TOTAL as usize],
        65,
        "points made at detail 100"
    );
    let want: Vec<_> = (0..=64).map(|k| (k * 0x400, 0)).collect();
    assert_eq!(
        point_bits(&made, 65),
        sorted_at(&want),
        "the points at detail 100"
    );
    let made = isolines(1.0, 0.5, 2, 2);
    assert_eq!(made.0[0], 2, "indices drawn at detail 0.5");
    assert_eq!(
        made.0[tess::POINT_TOTAL as usize],
        2,
        "points made at detail 0.5"
    );
}

/// A program that is not exactly one vertex entry point is refused by name where a vertex program is
/// captured or run as compute: `vs_patch` with its entry point twice, or with none, or its one entry
/// point taken as a pixel or a compute entry point.
#[test]
fn a_vertex_program_is_exactly_one_vertex_entry_point() {
    let vs = program("vs_patch.dxbc");
    let mut two = vs.clone();
    let entry = two.modules[0].module.entry_points[0].clone();
    two.modules[0].module.entry_points.push(entry);
    let mut pixel = vs.clone();
    pixel.modules[0].module.entry_points[0].stage = naga::ShaderStage::Fragment;
    let mut compute = vs.clone();
    compute.modules[0].module.entry_points[0].stage = naga::ShaderStage::Compute;
    let mut none = vs;
    none.modules[0].module.entry_points.clear();
    let refused = |r: Result<(), ConvertError>, what: &str| {
        assert_eq!(
            r,
            Err(ConvertError::Malformed(
                crate::stage::NOT_A_VERTEX_PROGRAM.into()
            )),
            "{what}"
        );
    };
    for (c, what) in [
        (&two, "two entry points"),
        (&none, "none"),
        (&pixel, "one pixel entry point"),
        (&compute, "one compute entry point"),
    ] {
        refused(
            crate::stage::vertex_as_compute(&c.modules[0].module, &[], None).map(|_| ()),
            what,
        );
        refused(
            crate::stage::capture_program_for(c, &[], (0, 0)).map(|_| ()),
            what,
        );
    }
}

/// Fractional even partitioning takes a factor of 2.25 up to 4 segments, so a quad at 2.25 everywhere has the counts of
/// one at 4, 5 * 5 = 25 points and 32 triangles, 96 indices, and a triangle three rings, of 12 and 6 points around the
/// centre, 19 points and 18 + 6 triangles, 72 indices.
#[test]
fn a_factor_past_an_even_count_makes_the_next_ones_rings() {
    for (domain, points, indices) in [(1, 25, 96), (0, 19, 72)] {
        let made = tessellated_under(domain, 3, 2.25f32.to_bits(), 1, points, indices);
        assert_eq!(made.0[0], indices, "indices drawn, domain {domain}");
        assert_eq!(
            made.0[tess::POINT_TOTAL as usize],
            points,
            "points made, domain {domain}"
        );
    }
}

/// The `n` indices one patch of `domain` with the factor words `factors` makes drawn as points or
/// lines (`output`) under `partitioning`, from its first, once the drawn total is checked as `n`.
fn drawn_as(domain: u8, partitioning: u8, output: u8, factors: [u32; 8], n: u32) -> Vec<u32> {
    let declared = Tessellation {
        domain,
        partitioning,
        output,
    };
    let made = tessellated_as(&declared, factors, 1, 64, n);
    assert_eq!(made.0[0], n, "indices drawn");
    made.2[tess::INDEX_HEADER as usize..][..n as usize].to_vec()
}

/// A triangle or quad patch drawn as points names each point once in the order it was made, and
/// drawn as lines joins each point to the next (Direct3D's reference tessellator dumps them so):
/// at every factor 1 (integer and fractional odd, where the corners alone are made) a quad's 4
/// corners and a triangle's 3; at factor 2 (integer) a quad's grid of 9 points and a triangle's 6
/// border points and its centre, 7. An isoline patch at density 2 and detail 1 drawn as points
/// names its two lines' 4 ends.
#[test]
fn points_and_lines_take_each_point_in_order() {
    let (one, two) = (1f32.to_bits(), 2f32.to_bits());
    let quad = |f| [f, f, f, f, f, f, 0, 0];
    let triangle = |f| [f, f, f, 0, f, 0, 0, 0];
    let cases = [
        (1, 0, quad(one), 4, "quad at 1"),
        (1, 2, quad(one), 4, "quad at 1, fractional odd"),
        (0, 0, triangle(one), 3, "triangle at 1"),
        (0, 2, triangle(one), 3, "triangle at 1, fractional odd"),
        (1, 0, quad(two), 9, "quad at 2"),
        (0, 0, triangle(two), 7, "triangle at 2"),
    ];
    for (domain, partitioning, factors, points, what) in cases {
        let in_order: Vec<u32> = (0..points).collect();
        assert_eq!(
            drawn_as(domain, partitioning, tess::OUTPUT_POINT, factors, points),
            in_order,
            "{what} as points"
        );
        let joined: Vec<u32> = (1..points).flat_map(|p| [p - 1, p]).collect();
        assert_eq!(
            drawn_as(
                domain,
                partitioning,
                tess::OUTPUT_LINE,
                factors,
                2 * (points - 1)
            ),
            joined,
            "{what} as lines"
        );
    }
    let isoline = [two, one, 0, 0, 0, 0, 0, 0];
    assert_eq!(
        drawn_as(2, 0, tess::OUTPUT_POINT, isoline, 4),
        [0, 1, 2, 3],
        "isolines as points"
    );
}

/// One of the programs built on Linux (`tests/linux`), converted with the default key.
fn linux_program(name: &str) -> Converted {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/linux")
        .join(name);
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    convert(Source::Dxil(&bytes), &VariantKey::default(), None)
        .unwrap_or_else(|e| panic!("{name}: {e}"))
}

/// Each route without a cull program takes no cull distance and the cull routes need one: a vertex
/// program writing one or two is refused by name by the line programs and their capture form, the
/// streamed programs and the primitive programs and their capture form, and taken by the cull
/// programs and their capture form with as many; one writing a clip distance alone is taken by the
/// first five and refused by the cull routes. A record is its position's slot, a slot per output
/// location (none here) and one for up to four distances: 2 slots streamed, 3 drawn on the primitive
/// route (its number's slot after), and 1 drawn on the cull route (the cull distances are not drawn).
#[test]
fn each_route_takes_cull_distances_by_its_rule() {
    use crate::stage::{
        LINE_CULL_DISTANCE, NO_CULL_DISTANCES, PRIMITIVE_CULL_DISTANCE, STREAMED_CULL_DISTANCE,
    };
    let pixel = VariantKey {
        flags: VariantFlags::LINE_COVERAGE,
        ..Default::default()
    };
    for (name, culls) in [
        ("vs_cull_one.dxil", 1),
        ("vs_cull_two.dxil", 2),
        ("vs_clip_one.dxil", 0),
    ] {
        let vs = linux_program(name);
        let refused = |what| (culls > 0).then_some(ConvertError::Unsupported(what));
        let line = refused(LINE_CULL_DISTANCE);
        assert_eq!(
            crate::stage::line_programs(&vs, &pixel).err(),
            line,
            "{name} line programs"
        );
        assert_eq!(
            crate::stage::line_capture_programs(&vs, &pixel).err(),
            line,
            "{name} line capture"
        );
        assert_eq!(
            crate::stage::streamed_programs(&vs).map(|p| p.slots).err(),
            refused(STREAMED_CULL_DISTANCE),
            "{name} streamed programs"
        );
        let numbered = refused(PRIMITIVE_CULL_DISTANCE);
        assert_eq!(
            crate::stage::primitive_programs(&vs, &pixel).err(),
            numbered,
            "{name} primitive programs"
        );
        assert_eq!(
            crate::stage::primitive_capture_programs(&vs, &pixel).err(),
            numbered,
            "{name} primitive capture"
        );
        let no_cull = (culls == 0).then(|| ConvertError::Malformed(NO_CULL_DISTANCES.into()));
        assert_eq!(
            crate::stage::cull_programs(&vs).map(|p| p.cull_distances),
            no_cull.clone().map_or(Ok(culls), Err),
            "{name} cull programs"
        );
        assert_eq!(
            crate::stage::cull_capture_programs(&vs).map(|p| (p.drawn_slots, p.cull_distances)),
            no_cull.map_or(Ok((1, culls)), Err),
            "{name} cull capture"
        );
        if culls == 0 {
            let streamed = crate::stage::streamed_programs(&vs).expect("streamed");
            assert_eq!(streamed.slots, 2, "{name} streamed slots");
            let numbered = crate::stage::primitive_capture_programs(&vs, &pixel).expect("numbered");
            assert_eq!(numbered.drawn_slots, 3, "{name} primitive route slots");
        }
    }
}

/// Where a pixel program reads what the stage helper passes after the linked values: the layer at
/// the first location past them (four distances and the depth clamp's value a location), then the
/// line coverage values or ends if the stage names a layer, then the primitive's number past those if
/// a line route passes them, then the cull distances past the number if it is passed. From location
/// 3 with 5 clip distances and the depth clamp's value, two locations: the layer at 5, the coverage at
/// 6, the number at 7 and the cull distances at 8.
#[test]
fn the_helpers_values_follow_the_linked_values() {
    let linked = LinkedValues {
        location: 3,
        clip_distances: 5,
    };
    let key = |flags| VariantKey {
        flags,
        linked,
        ..Default::default()
    };
    let all = VariantFlags::CLIP_DISTANCE
        | VariantFlags::DEPTH_CLAMP
        | VariantFlags::LAYER_FROM_STAGE
        | VariantFlags::PRIMITIVE_ID_FROM_STAGE;
    for line in [VariantFlags::LINE_COVERAGE, VariantFlags::LINE_DIAMOND] {
        let pixel = key(all | line);
        let got = (
            crate::stage::named_layer_location(&pixel),
            crate::stage::line_coverage_location(&pixel),
            crate::stage::primitive_id_location(&pixel),
            crate::stage::cull_distance_location(&pixel),
        );
        assert_eq!(got, (5, 6, 7, 8), "{line:?}");
    }
    let plain = key(VariantFlags::CLIP_DISTANCE);
    let got = (
        crate::stage::named_layer_location(&plain),
        crate::stage::line_coverage_location(&plain),
        crate::stage::primitive_id_location(&plain),
        crate::stage::cull_distance_location(&plain),
    );
    assert_eq!(got, (5, 5, 5, 5), "nothing passed");
    // Distances the program does not take are not linked to it.
    assert_eq!(
        crate::stage::named_layer_location(&key(VariantFlags::empty())),
        3
    );
}

/// The front fills the pass-through's run block (the layer, the viewport and the layer count, one
/// word each in that order) at the offsets the helper slots name: 0, 4 and 8.
#[test]
fn the_pass_throughs_helper_slots_are_its_run_blocks_words() {
    let offsets: Vec<u32> = crate::stage::PASSTHROUGH_HELPERS
        .iter()
        .chain([&crate::stage::PASSTHROUGH_LAYER_COUNT])
        .map(|s| s.offset)
        .collect();
    assert_eq!(offsets, [0, 4, 8]);
}

/// A patch header's word for the control points' positions lies after the slots of the 32 control
/// point locations and the 32 patch constant locations (words 4 to 67), within the header's 72
/// words: word 68.
#[test]
fn a_patch_headers_position_slot_follows_the_location_slots() {
    assert_eq!((tess::POSITION_SLOT, tess::HEADER_WORDS), (68, 72));
}

/// The line route's interpolation masks hold a bit for each of 32 record slots after the position:
/// a vertex program writing 32 float outputs is made with every slot interpolated and none linear,
/// and one writing 33 is refused by name.
#[test]
fn the_line_route_takes_up_to_32_record_slots() {
    let base = linux_program("vs_clip_one.dxil");
    for (outputs, made) in [(32u32, true), (33, false)] {
        let pixel = VariantKey {
            flags: VariantFlags::LINE_COVERAGE,
            linked: LinkedValues {
                location: outputs,
                clip_distances: 0,
            },
            ..Default::default()
        };
        let members: String = (0..outputs)
            .map(|l| format!("@location({l}) v{l}: vec4<f32>,\n"))
            .collect();
        let text = format!(
            "struct Out {{ @builtin(position) p: vec4<f32>,\n{members}}}
             @vertex fn main() -> Out {{ var o: Out; return o; }}"
        );
        let module = naga::front::wgsl::parse_str(&text).expect("parses");
        let mut vs = base.clone();
        vs.modules[0].info = crate::validate(&module).expect("validates");
        vs.modules[0].module = module;
        let got = crate::stage::line_programs(&vs, &pixel).map(|p| (p.interpolated, p.linear));
        let want = match made {
            true => Ok((u32::MAX, 0)),
            false => Err(ConvertError::Unsupported(crate::stage::LINE_SLOTS)),
        };
        assert_eq!(got, want, "{outputs} outputs");
    }
}

/// A domain program is drawn on the cull route only when it writes cull distances: `ds_tri`,
/// `ds_quad` and `ds_line`, which write none, are refused by name there, `ds_tri_cull`,
/// `ds_quad_cull` and `ds_line_cull`, which write two, are taken with both, and `ds_cull_one`
/// (built on Linux), which writes one, is taken with it.
#[test]
fn the_domain_cull_route_takes_exactly_the_programs_writing_cull_distances() {
    for (name, culls) in [
        ("ds_tri.dxbc", 0),
        ("ds_quad.dxbc", 0),
        ("ds_line.dxbc", 0),
        ("ds_tri_cull.dxbc", 2),
        ("ds_quad_cull.dxbc", 2),
        ("ds_line_cull.dxbc", 2),
        ("ds_cull_one.dxil", 1),
    ] {
        let ds = match name.ends_with(".dxil") {
            true => linux_program(name),
            false => program(name),
        };
        assert_eq!(
            crate::stage::writes_cull_distances(&ds),
            culls > 0,
            "{name} writes cull distances"
        );
        let want = match culls {
            0 => Err(ConvertError::Malformed(
                crate::stage::NO_CULL_DISTANCES.into(),
            )),
            n => Ok(n),
        };
        assert_eq!(
            crate::stage::domain_cull_programs(&ds).map(|p| p.cull_distances),
            want,
            "{name} on the cull route"
        );
    }
}

/// `vs_clip_one` with its module replaced by the vertex program `wgsl`.
fn vertex_of(wgsl: &str) -> Converted {
    let module = naga::front::wgsl::parse_str(wgsl).expect("parses");
    let mut vs = linux_program("vs_clip_one.dxil");
    vs.modules[0].info = crate::validate(&module).expect("validates");
    vs.modules[0].module = module;
    vs
}

/// The members of the result structure of `module`'s entry point.
fn result_members(module: &naga::Module) -> Vec<naga::StructMember> {
    let result = module.entry_points[0]
        .function
        .result
        .as_ref()
        .expect("a result");
    match &module.types[result.ty].inner {
        naga::TypeInner::Struct { members, .. } => members.clone(),
        other => panic!("the result is {other:?}"),
    }
}

/// A vertex program is captured whether its result is the position alone or a structure, and a
/// captured output may be a scalar: the capture of one returning only its position writes the one
/// slot of its position, and of one writing a scalar at location 0 beside its position, read at
/// location 0, two slots, flat at the locations 0 and 1; each then the position it is drawn at.
#[test]
fn a_vertex_program_of_a_lone_position_or_a_scalar_output_is_captured() {
    let lone =
        vertex_of("@vertex fn main() -> @builtin(position) vec4<f32> { return vec4<f32>(1.0); }");
    let scalar = vertex_of(
        "struct Out { @builtin(position) p: vec4<f32>, @location(0) x: f32 }
         @vertex fn main() -> Out { return Out(vec4<f32>(1.0), 2.0); }",
    );
    for (vs, inputs, slots) in [(&lone, &[][..], 1u32), (&scalar, &[0][..], 2)] {
        let made = crate::stage::capture_program_for(vs, inputs, (0, 0))
            .unwrap_or_else(|e| panic!("{slots} slots: {e}"));
        let bindings: Vec<_> = result_members(&made.module)
            .into_iter()
            .map(|m| m.binding)
            .collect();
        let mut want: Vec<_> = (0..slots)
            .map(|location| {
                Some(naga::Binding::Location {
                    location,
                    interpolation: Some(naga::Interpolation::Flat),
                    sampling: None,
                    blend_src: None,
                    per_primitive: false,
                })
            })
            .collect();
        want.push(Some(naga::Binding::BuiltIn(naga::BuiltIn::Position {
            invariant: false,
        })));
        assert_eq!(bindings, want, "{slots} slots");
    }
}

/// The line route's pass-through writes each of the vertex program's output locations and the
/// coverage values at the location after them: `vs_line`'s two at their own locations, then the
/// coverage.
#[test]
fn the_line_pass_through_writes_every_output_and_the_coverage() {
    let key = VariantKey {
        pulled: alloc::vec![(0, VertexFormat::Float32x3), (1, VertexFormat::Float32x4),],
        ..Default::default()
    };
    let vs = keyed("vs_line.dxbc", &key);
    let mut outputs = crate::stage::locations(&vs.reflection.outputs);
    assert_eq!(outputs.len(), 2, "vs_line's outputs");
    let location = outputs.last().map_or(0, |l| l + 1);
    let pixel = VariantKey {
        flags: VariantFlags::LINE_COVERAGE,
        linked: LinkedValues {
            location,
            clip_distances: 0,
        },
        ..Default::default()
    };
    let made = crate::stage::line_programs(&vs, &pixel).expect("the line programs");
    let mut written: Vec<u32> = result_members(&made.passthrough.module)
        .iter()
        .filter_map(|m| match m.binding {
            Some(naga::Binding::Location { location, .. }) => Some(location),
            _ => None,
        })
        .collect();
    written.sort_unstable();
    outputs.push(crate::stage::line_coverage_location(&pixel));
    assert_eq!(written, outputs);
}

/// A captured vertex program's distances fill their slots four a slot in order: six clip distances
/// are read whole, each of the six once, into two slots after the position's.
#[test]
fn captured_distances_fill_their_slots_in_order() {
    let vs = vertex_of(
        "enable clip_distances;
         struct Out { @builtin(position) p: vec4<f32>, @builtin(clip_distances) c: array<f32, 6> }
         @vertex fn main() -> Out { return Out(vec4<f32>(1.0), array<f32, 6>(1.0, 2.0, 3.0, 4.0, 5.0, 6.0)); }",
    );
    let made = crate::stage::capture_program_for(&vs, &[], (6, 0)).expect("captured");
    assert_eq!(
        result_members(&made.module).len(),
        4,
        "three slots and the position"
    );
    let f = &made.module.entry_points[0].function;
    let mut read: Vec<u32> =
        f.expressions
            .iter()
            .filter_map(|(_, e)| match *e {
                naga::Expression::AccessIndex { base, index } => match f.expressions[base] {
                    naga::Expression::AccessIndex {
                        base: whole,
                        index: 1,
                    } => matches!(f.expressions[whole], naga::Expression::CallResult(_))
                        .then_some(index),
                    _ => None,
                },
                _ => None,
            })
            .collect();
    read.sort_unstable();
    assert_eq!(read, [0, 1, 2, 3, 4, 5]);
}

/// The record slot numbers of a block's own stores (each store's index the record's first word plus
/// a literal slot number), in order.
fn stored_slots(e: &naga::Arena<naga::Expression>, block: &naga::Block) -> Vec<u32> {
    block
        .iter()
        .filter_map(|s| {
            let naga::Statement::Store { pointer, .. } = *s else {
                return None;
            };
            let naga::Expression::Access { index, .. } = e[pointer] else {
                return None;
            };
            let naga::Expression::Binary {
                op: naga::BinaryOperator::Add,
                right,
                ..
            } = e[index]
            else {
                return None;
            };
            match e[right] {
                naga::Expression::Literal(naga::Literal::U32(slot)) => Some(slot),
                _ => None,
            }
        })
        .collect()
}

/// A vertex program's compute form writes its record's position in slot 0 and its distances four a
/// slot in order after it: six clip distances, each read once (elements of the vertex program's
/// result member 1), fill the slots 1 and 2. An invocation past the listed total writes the same
/// three slots in a block of its own (outside every clip volume).
#[test]
fn the_compute_form_writes_distances_in_order_after_the_position() {
    let module = naga::front::wgsl::parse_str(
        "enable clip_distances;
         struct Out { @builtin(position) p: vec4<f32>, @builtin(clip_distances) c: array<f32, 6> }
         @vertex fn main() -> Out { return Out(vec4<f32>(1.0), array<f32, 6>(1.0, 2.0, 3.0, 4.0, 5.0, 6.0)); }",
    )
    .expect("parses");
    let made = crate::stage::vertex_as_compute(&module, &[], Some((6, 0))).expect("made");
    let f = &made.entry_points[0].function;
    let e = &f.expressions;
    assert_eq!(stored_slots(e, &f.body), [0, 1, 2], "the record's slots");
    let beyond: Vec<Vec<u32>> = f
        .body
        .iter()
        .filter_map(|s| match s {
            naga::Statement::If { accept, .. } => Some(stored_slots(e, accept)),
            _ => None,
        })
        .filter(|slots| !slots.is_empty())
        .collect();
    assert_eq!(beyond, [[0, 1, 2]], "past the listed total");
    let mut read: Vec<u32> = e
        .iter()
        .filter_map(|(_, x)| match *x {
            naga::Expression::AccessIndex { base, index } => match e[base] {
                naga::Expression::AccessIndex {
                    base: whole,
                    index: 1,
                } => matches!(e[whole], naga::Expression::CallResult(_)).then_some(index),
                _ => None,
            },
            _ => None,
        })
        .collect();
    read.sort_unstable();
    assert_eq!(read, [0, 1, 2, 3, 4, 5], "the distances read");
}

/// The result members and elements each of a block's own record stores composes its value of, by
/// the store's literal slot number: for a distance slot, `(member, element)` of every distance read
/// whole from the vertex program's result.
fn stored_distances(
    e: &naga::Arena<naga::Expression>,
    block: &naga::Block,
) -> Vec<(u32, Vec<(u32, u32)>)> {
    let read = |part: naga::Handle<naga::Expression>| {
        let naga::Expression::As { expr, .. } = e[part] else {
            return None;
        };
        let naga::Expression::AccessIndex { base, index } = e[expr] else {
            return None;
        };
        match e[base] {
            naga::Expression::AccessIndex {
                base: whole,
                index: member,
            } if matches!(e[whole], naga::Expression::CallResult(_)) => Some((member, index)),
            _ => None,
        }
    };
    block
        .iter()
        .filter_map(|s| {
            let naga::Statement::Store { pointer, value } = *s else {
                return None;
            };
            let naga::Expression::Access { index, .. } = e[pointer] else {
                return None;
            };
            let naga::Expression::Binary {
                op: naga::BinaryOperator::Add,
                right,
                ..
            } = e[index]
            else {
                return None;
            };
            let naga::Expression::Literal(naga::Literal::U32(slot)) = e[right] else {
                return None;
            };
            let parts = match &e[value] {
                naga::Expression::Compose { components, .. } => {
                    components.iter().filter_map(|&c| read(c)).collect()
                }
                _ => Vec::new(),
            };
            Some((slot, parts))
        })
        .collect()
}

/// A vertex program writing clip and cull distances has its compute form write the clip distances'
/// slots first, then the cull distances': `vs_clip_two_cull_one` (built on Linux) writes two clip
/// distances and one cull distance, so after the position's slot 0, slot 1 holds clip distances 0
/// and 1 and slot 2 cull distance 0, each read from its own member of the vertex program's result.
#[test]
fn the_compute_form_writes_clip_distances_before_cull_distances() {
    let vs = linux_program("vs_clip_two_cull_one.dxil");
    let module = &vs.modules[0].module;
    let member_of = |wanted: naga::BuiltIn| {
        result_members(module)
            .iter()
            .position(|m| m.binding == Some(naga::Binding::BuiltIn(wanted)))
            .and_then(|i| u32::try_from(i).ok())
            .unwrap_or_else(|| panic!("no {wanted:?} member"))
    };
    let clip = member_of(naga::BuiltIn::ClipDistances);
    let cull = member_of(naga::BuiltIn::CullDistance);
    let made = crate::stage::vertex_as_compute(module, &[], Some((2, 1))).expect("made");
    let f = &made.entry_points[0].function;
    let mut got = stored_distances(&f.expressions, &f.body);
    got.retain(|(slot, _)| *slot != 0);
    assert_eq!(
        got,
        [
            (1, alloc::vec![(clip, 0), (clip, 1)]),
            (2, alloc::vec![(cull, 0)]),
        ]
    );
}

/// A vertex program writing no position is given (0, 0, 0, -1), outside every clip volume: its new
/// entry point writes its output and that position.
#[test]
fn a_vertex_program_without_a_position_is_placed_outside_every_clip_volume() {
    let mut module = naga::front::wgsl::parse_str(
        "@vertex fn main() -> @location(0) vec4<f32> { return vec4<f32>(1.0); }",
    )
    .expect("parses");
    crate::stage::clip_unpositioned(&mut module).expect("positioned");
    let f = &module.entry_points[0].function;
    let literal = |h| match f.expressions[h] {
        naga::Expression::Literal(naga::Literal::F32(x)) => Some(x),
        _ => None,
    };
    let placed: Vec<Vec<Option<f32>>> = f
        .expressions
        .iter()
        .filter_map(|(_, x)| match x {
            naga::Expression::Compose { components, .. } if components.len() == 4 => {
                Some(components.iter().map(|&c| literal(c)).collect())
            }
            _ => None,
        })
        .collect();
    assert_eq!(placed, [[Some(0.0), Some(0.0), Some(0.0), Some(-1.0)]]);
}

/// A geometry stage's record holds a slot per input location, then its clip distances and its
/// cull distances four a slot each: two locations, five clip and two cull distances are 2 + 2 + 1
/// slots; none of either, the locations alone.
#[test]
fn a_records_read_slots_are_its_locations_then_each_kinds_distances() {
    assert_eq!(crate::stage::read_slots(&[0, 3], (5, 2)), 5);
    assert_eq!(crate::stage::read_slots(&[1, 2, 4], (0, 0)), 3);
    assert_eq!(crate::stage::read_slots(&[], (4, 4)), 2);
}

/// The pass-through after a geometry stage passes each location's value with its own interpolation
/// if a float and flat otherwise, taking the value at the location and never a system value placed
/// there: a clip distance (perspective) and a linear float share location 0, and a signed integer
/// declared perspective is at location 1; location 0 is passed linear and location 1 flat.
#[test]
fn the_pass_through_takes_each_locations_value_and_its_interpolation() {
    use wcontainers_gpu::reflect::Interpolation as Asked;
    let mut reflection = program("vs_patch.dxbc").reflection;
    let mut clip = value(
        "SV_ClipDistance",
        0,
        Some(SystemValue::ClipDistance),
        (0, 0),
        0,
    );
    clip.mask = 0x1;
    // Beside values of other streams at its location, declared before it and after.
    let other = |stream| {
        let mut other = value("OTHER", 0, None, (0, 0), stream);
        other.scalar = ScalarKind::Uint;
        other
    };
    let mut uv = value("TEXCOORD", 0, None, (0, 1), 0);
    uv.interpolation = Asked::Linear;
    let mut number = value("NUMBER", 0, None, (1, 0), 0);
    number.scalar = ScalarKind::Sint;
    reflection.outputs = alloc::vec![
        value("SV_POSITION", 0, Some(SystemValue::Position), (0, 0), 0),
        clip,
        other(2),
        uv,
        other(1),
        number,
    ];
    let made = crate::stage::passthrough(&reflection, None, None).expect("the pass-through");
    let passed: Vec<_> = result_members(&made)
        .into_iter()
        .filter_map(|m| match m.binding {
            Some(naga::Binding::Location {
                location,
                interpolation,
                ..
            }) => Some((location, interpolation)),
            _ => None,
        })
        .collect();
    assert_eq!(
        passed,
        [
            (0, Some(naga::Interpolation::Linear)),
            (1, Some(naga::Interpolation::Flat))
        ]
    );
}

/// A pass-through after a geometry stage naming layers places a vertex outside the run its helper
/// constants name at (0, 0, 0, -1), outside every clip volume.
#[test]
fn a_pass_through_places_vertices_of_other_runs_outside_every_clip_volume() {
    let mut reflection = program("vs_patch.dxbc").reflection;
    let mut layer = value(
        "SV_RenderTargetArrayIndex",
        0,
        Some(SystemValue::RenderTargetArrayIndex),
        (1, 0),
        0,
    );
    layer.scalar = ScalarKind::Uint;
    reflection.outputs = alloc::vec![
        value("SV_POSITION", 0, Some(SystemValue::Position), (0, 0), 0),
        value("COLOR", 0, None, (0, 0), 0),
        layer,
    ];
    let made = crate::stage::passthrough(&reflection, None, None).expect("the pass-through");
    let f = &made.entry_points[0].function;
    let literal = |h| match f.expressions[h] {
        naga::Expression::Literal(naga::Literal::F32(x)) => Some(x),
        _ => None,
    };
    let placed: Vec<Vec<Option<f32>>> = f
        .expressions
        .iter()
        .filter_map(|(_, x)| match x {
            naga::Expression::Compose { components, .. } if components.len() == 4 => {
                let parts: Vec<_> = components.iter().map(|&c| literal(c)).collect();
                parts.iter().all(Option::is_some).then_some(parts)
            }
            _ => None,
        })
        .collect();
    assert_eq!(placed, [[Some(0.0), Some(0.0), Some(0.0), Some(-1.0)]]);
}

/// The pass-through reads a record's distance slots after its position's slot and its passed
/// values' slots, one location each in order: with one value passed and six clip distances (two
/// slots), the distances are read at the locations 2 and 3.
#[test]
fn the_pass_through_reads_distance_slots_in_order_after_the_values() {
    let mut reflection = program("vs_patch.dxbc").reflection;
    let clip = |index, register, mask| {
        let mut v = value(
            "SV_ClipDistance",
            index,
            Some(SystemValue::ClipDistance),
            (register, 0),
            0,
        );
        v.mask = mask;
        v
    };
    reflection.outputs = alloc::vec![
        value("SV_POSITION", 0, Some(SystemValue::Position), (0, 0), 0),
        value("COLOR", 0, None, (0, 0), 0),
        clip(0, 1, 0xf),
        clip(1, 2, 0x3),
    ];
    let made = crate::stage::passthrough(&reflection, None, None).expect("the pass-through");
    let read: Vec<(String, u32)> = made.entry_points[0]
        .function
        .arguments
        .iter()
        .filter_map(|a| match (&a.name, &a.binding) {
            (Some(name), Some(naga::Binding::Location { location, .. }))
                if name.starts_with("clip") =>
            {
                Some((name.clone(), *location))
            }
            _ => None,
        })
        .collect();
    assert_eq!(read, [("clip0".into(), 2), ("clip1".into(), 3)]);
}

/// Destroying the stages releases the objects they made, each once: the recorder names each one released
/// again.
#[test]
fn destroyed_stages_release_what_they_made() {
    let mut b = super::super::tessellate::tests::recorder();
    let vs = program("vs_patch.dxbc");
    let hull = program("hs_tri_integer_ccw.dxbc");
    let domain = program("ds_tri.dxbc");
    let stages = Stages::tessellated(&mut b, &vs, &hull, &domain).expect("the stages");
    let made = [stages.vertex, stages.hull.as_ref().expect("a hull").program];
    stages.destroy(&mut b);
    super::super::tessellate::tests::released(&mut b, &made);
}
