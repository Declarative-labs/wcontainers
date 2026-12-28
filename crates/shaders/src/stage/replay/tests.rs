//! The geometry replay's own reading of strips: the primitives a strip of indices makes, as the
//! stage helper's strip program lists them, and the indices read back from a buffer for it.

use super::*;
use wcontainers_gpu::StandaloneGpu;
use wcontainers_gpu::resource::{BufferDesc, MapIntent, WriteMode};
use wcontainers_gpu_recording::{Recorder, RecorderConfig};

const RESTART: u32 = u32::MAX;

/// A strip's triangles in order, each odd one with its last two vertices swapped
/// ([`listed_indices`]' documentation): five indices make three triangles.
#[test]
fn a_strip_lists_its_triangles_with_odd_ones_swapped() {
    assert_eq!(
        listed_strip(&[0, 1, 2, 3, 4], RESTART, 3),
        [0, 1, 2, 1, 3, 2, 2, 3, 4]
    );
}

/// A restart index ends a strip: the next strip starts after it, its first triangle even again,
/// and a restart at the very start lists the strip after it alone.
#[test]
fn a_restart_starts_a_new_strip() {
    assert_eq!(
        listed_strip(&[0, 1, 2, 3, RESTART, 4, 5, 6, 7], RESTART, 3),
        [0, 1, 2, 1, 3, 2, 4, 5, 6, 5, 7, 6]
    );
    assert_eq!(listed_strip(&[RESTART, 0, 1, 2], RESTART, 3), [0, 1, 2]);
}

/// A line strip's segments are listed in order, never swapped.
#[test]
fn a_line_strip_lists_its_segments_in_order() {
    assert_eq!(listed_strip(&[5, 6, 7, 8], RESTART, 2), [5, 6, 6, 7, 7, 8]);
}

fn recorder() -> Recorder {
    <Recorder as StandaloneGpu>::new(RecorderConfig { caps: None }).expect("a recording back end")
}

/// Indices read back from a place off a word: 16-bit indices 10 to 17 in a buffer, the strip from
/// place 3 (byte 6) of three indices, listed as one triangle of indices 13, 14 and 15, and from
/// place 1 (byte 2) as 11, 12 and 13; and 8-bit
/// indices from place 5 of four, two triangles, the second swapped.
#[test]
fn indices_read_from_a_place_off_a_word_are_the_strips() {
    let mut b = recorder();
    let make = |b: &mut Recorder, bytes: &[u8]| {
        let buffer = b
            .create_buffer(&BufferDesc {
                size: bytes.len() as u64,
                usage: BufferUsage::INDEX | BufferUsage::COPY_SRC | BufferUsage::COPY_DST,
                intent: MapIntent::Rarely,
            })
            .expect("create_buffer");
        b.write_buffer(&buffer, 0, bytes, WriteMode::Ordered);
        buffer
    };
    let wide: Vec<u8> = (10u16..18).flat_map(|i| i.to_le_bytes()).collect();
    let buffer = make(&mut b, &wide);
    let index = IndexBinding {
        buffer: &buffer,
        offset: 0,
        format: IndexFormat::U16,
    };
    let listed = listed_indices(&mut b, &index, (3, 3), 3).expect("listed_indices");
    assert_eq!(listed, [13, 14, 15]);
    // From place 1 (byte 2), inside the first word.
    let listed = listed_indices(&mut b, &index, (1, 3), 3).expect("listed_indices");
    assert_eq!(listed, [11, 12, 13]);
    // From place 45 of a longer buffer, byte 90, inside a word past the first few.
    let long: Vec<u8> = (100u16..160).flat_map(|i| i.to_le_bytes()).collect();
    let buffer = make(&mut b, &long);
    let index = IndexBinding {
        buffer: &buffer,
        offset: 0,
        format: IndexFormat::U16,
    };
    let listed = listed_indices(&mut b, &index, (45, 3), 3).expect("listed_indices");
    assert_eq!(listed, [145, 146, 147]);
    assert!(b.violations().is_empty(), "{:?}", b.violations());
    let narrow: Vec<u8> = (20u8..32).collect();
    let buffer = make(&mut b, &narrow);
    let index = IndexBinding {
        buffer: &buffer,
        offset: 0,
        format: IndexFormat::U8,
    };
    let listed = listed_indices(&mut b, &index, (5, 4), 3).expect("listed_indices");
    assert_eq!(listed, [25, 26, 27, 26, 28, 27]);
    // Index 255 of an 8-bit strip, and 65535 of a 16-bit one, start another strip; the other's does not.
    let restarted = make(&mut b, &[1, 2, 3, 255, 4, 5, 6, 0]);
    let index = IndexBinding {
        buffer: &restarted,
        offset: 0,
        format: IndexFormat::U8,
    };
    let listed = listed_indices(&mut b, &index, (0, 7), 3).expect("listed_indices");
    assert_eq!(listed, [1, 2, 3, 4, 5, 6]);
    let words: Vec<u8> = [1u16, 2, 3, 0xffff, 255, 5, 6]
        .into_iter()
        .chain([0])
        .flat_map(|i| i.to_le_bytes())
        .collect();
    let restarted = make(&mut b, &words);
    let index = IndexBinding {
        buffer: &restarted,
        offset: 0,
        format: IndexFormat::U16,
    };
    let listed = listed_indices(&mut b, &index, (0, 7), 3).expect("listed_indices");
    assert_eq!(listed, [1, 2, 3, 255, 5, 6]);
    let long: Vec<u8> = [1u32, 2, 3, u32::MAX, 0xffff, 5, 6]
        .into_iter()
        .flat_map(|i| i.to_le_bytes())
        .collect();
    let restarted = make(&mut b, &long);
    let index = IndexBinding {
        buffer: &restarted,
        offset: 0,
        format: IndexFormat::U32,
    };
    let listed = listed_indices(&mut b, &index, (0, 7), 3).expect("listed_indices");
    assert_eq!(listed, [1, 2, 3, 0xffff, 5, 6]);
    // A buffer of three 16-bit indices, which end off a word.
    let short: Vec<u8> = [0x1234u16, 7, 0xfffe]
        .into_iter()
        .flat_map(|i| i.to_le_bytes())
        .collect();
    let buffer = make(&mut b, &short);
    let index = IndexBinding {
        buffer: &buffer,
        offset: 0,
        format: IndexFormat::U16,
    };
    let listed = listed_indices(&mut b, &index, (0, 3), 3).expect("listed_indices");
    assert_eq!(listed, [0x1234, 7, 0xfffe]);
    assert!(b.violations().is_empty(), "{:?}", b.violations());
}

/// A global array of arrays is what [`nested_array`] finds; a flat array, an array of vectors or a
/// structure holding an array is not one.
#[test]
fn only_a_global_array_of_arrays_is_nested() {
    let nested = |globals: &str| {
        let module = naga::front::wgsl::parse_str(&alloc::format!(
            "{globals}\n@vertex fn vs() -> @builtin(position) vec4<f32> {{ return vec4<f32>(); }}"
        ))
        .expect("parses");
        nested_array(&module)
    };
    assert!(nested("var<private> a: array<array<f32, 2>, 3>;"));
    assert!(!nested("var<private> a: array<f32, 3>;"));
    assert!(!nested("var<private> a: array<vec4<f32>, 3>;"));
    assert!(!nested(
        "struct S { a: array<f32, 2> }\nvar<private> s: array<S, 3>;"
    ));
}

/// The near plane the line replay cuts at: z = 0 where clip depth runs from 0 to w, z = -w where
/// it runs from -w to w (the program measures `z + near_w * w`).
#[test]
fn lines_are_cut_at_the_near_plane_of_the_clip_depth() {
    assert_eq!(near_w(true), 0.0);
    assert_eq!(near_w(false), 1.0);
}

/// `name` of `tests/own` converted with `key`.
fn keyed(name: &str, key: &wcontainers_gpu::reflect::VariantKey) -> Converted {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/own")
        .join(name);
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    crate::convert(crate::Source::Dxbc(&bytes), key, None).unwrap_or_else(|e| panic!("{name}: {e}"))
}

/// The line route's records: the position, a slot for each location the pixel program reads, then
/// one slot for the vertex shader's two clip distances (`vs_clip` writes two).
#[test]
fn the_line_routes_records_hold_the_clip_distances_slot() {
    use wcontainers_gpu::reflect::{DrawBaseSource, LinkedValues, VariantFlags, VariantKey};
    use wcontainers_gpu::state::VertexFormat;
    let mut b = recorder();
    let vs = keyed(
        "vs_clip.dxbc",
        &VariantKey {
            pulled: vec![(0, VertexFormat::Float32x3), (1, VertexFormat::Float32x2)],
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
    let lines = VariantKey {
        flags: VariantFlags::LINE_COVERAGE,
        linked: LinkedValues {
            location,
            clip_distances: 0,
        },
        ..Default::default()
    };
    let programs = super::super::line_capture_programs(&vs, &lines).unwrap();
    assert_eq!(programs.clip_distances, 2);
    let locations = programs.locations.len() as u32;
    let mut replay = GeometryReplay::antialiased_lines(&mut b, &vs, &lines).unwrap();
    assert_eq!(replay.in_slots, 1 + locations + 1);
    // Its records' texture is as wide as the slots need, up to the widest given, and made again only for more
    // slots than it holds.
    let mut made = |slots: u32| {
        let width = replay.records_for(&mut b, slots, 64).expect("a texture");
        let r = replay.records.as_ref().expect("the records");
        (width, r.height, r.texture)
    };
    let (width, height, first) = made(150);
    assert_eq!((width, height), (64, 4));
    assert_eq!(made(256), (64, 4, first));
    let (width, height, second) = made(257);
    assert_eq!((width, height), (64, 8));
    assert!(second != first, "a larger texture is another");
    let refused = replay.records_for(&mut b, 64 * 64 + 1, 64);
    assert!(matches!(refused, Err(GpuError::OutOfMemory)), "{refused:?}");
    // Destroying it releases every object it made, each once: the recorder names each one released again.
    let program = replay.lines.as_ref().expect("the line replay");
    let records = replay.records.as_ref().expect("the records");
    let made = [
        replay.capture,
        replay.states.blend,
        replay.states.depth_stencil,
        replay.states.raster,
        program.program,
        program.no_streams,
        records.view,
        records.texture,
    ];
    replay.destroy(&mut b);
    assert!(b.violations().is_empty(), "{:?}", b.violations());
    for object in made {
        b.destroy(Object::Buffer(object));
    }
    assert_eq!(b.violations().len(), made.len(), "{:?}", b.violations());
}

/// A replayed geometry shader selects its primitives' layer or viewport where it writes one.
#[test]
fn a_replay_selects_where_its_geometry_shader_writes_a_layer() {
    use wcontainers_gpu::reflect::{VariantFlags, VariantKey};
    let mut b = recorder();
    let vs = keyed("vs_geometry.dxbc", &VariantKey::default());
    let key = VariantKey {
        flags: VariantFlags::GEOMETRY_REPLAY,
        ..Default::default()
    };
    for (name, selects) in [
        ("gs_layers.dxbc", true),
        ("gs_numbered_layer.dxbc", true),
        ("gs_quads.dxbc", false),
    ] {
        let replay = GeometryReplay::new(&mut b, &vs, &keyed(name, &key), None);
        assert_eq!(replay.expect(name).selects(), selects, "{name}");
    }
}

/// The state a capture draws under is one its back end has: clip depth from zero to one where that is what it
/// declares, and every sample where it has no sample mask.
#[test]
fn a_capture_draws_under_a_state_its_back_end_has() {
    let mut caps = recorder().caps().clone();
    assert!(caps.features.contains(Features::CLIP_DEPTH_ZERO_ONE));
    caps.features.remove(Features::SAMPLE_MASK);
    let config = RecorderConfig { caps: Some(caps) };
    let mut b = <Recorder as StandaloneGpu>::new(config).expect("a recording back end");
    assert!(capture_states(&mut Making::new(&mut b)).is_ok());
    assert!(b.violations().is_empty(), "{:?}", b.violations());
}

/// The values a pass-through gives lie one after another: the position and two passed values, a slot each; two
/// slots of five clip distances; a slot of the primitive's number; and the word of the named layer.
#[test]
fn the_values_a_pass_through_gives_follow_one_another() {
    use super::super::{ExtraSlot, OUTPUTS_TYPE, location, passthrough_of};
    use naga::{ScalarKind, TypeInner, VectorSize};
    let passed = [3, 4].map(|at| {
        (
            ScalarKind::Float,
            Some(VectorSize::Quad),
            location(at, None),
        )
    });
    let extra = Some(ExtraSlot::PrimitiveId(8));
    let made = passthrough_of(&passed, true, 5, Some(9), extra).expect("a program");
    let mut types = made.types.iter().map(|(_, t)| t);
    let outputs = types.find(|t| t.name.as_deref() == Some(OUTPUTS_TYPE));
    let TypeInner::Struct { members, span } = &outputs.expect("the values").inner else {
        panic!("no structure");
    };
    let offsets: Vec<u32> = members.iter().map(|m| m.offset).collect();
    assert_eq!((offsets, *span), ([0, 16, 32, 48, 80, 96].to_vec(), 112));
}

/// A back end capturing as many components a vertex as `components`.
fn capturing(components: u32) -> Recorder {
    let mut caps = recorder().caps().clone();
    caps.limits.capture_components = components;
    let config = RecorderConfig { caps: Some(caps) };
    <Recorder as StandaloneGpu>::new(config).expect("a recording back end")
}

/// Stream output of a vertex shader alone is of its one stream and of the locations its program writes: an element of
/// another stream, and a program whose reflection names a location it does not write, are refused.
#[test]
fn streamed_vertices_are_of_one_stream_and_of_what_is_written() {
    use crate::stage::helper::StreamOutputEntry;
    let vs = keyed("vs_clip.dxbc", &Default::default());
    let of = |stream| StreamOutput {
        entries: alloc::vec![StreamOutputEntry {
            stream,
            semantic: Some("SV_Position".into()),
            semantic_index: 0,
            start_component: 0,
            component_count: 4,
            slot: 0,
        }],
        strides: [16, 0, 0, 0],
    };
    let made = |vs: &Converted, stream| {
        GeometryReplay::streamed(&mut recorder(), vs, &of(stream)).map(|_| ())
    };
    assert_eq!(made(&vs, 0), Ok(()));
    assert_eq!(made(&vs, 1), Err(StageError::Declaration));
    let mut other = vs.clone();
    let outputs = &mut other.reflection.outputs;
    let value = outputs.iter().find(|v| v.system.is_none());
    let mut value = value.expect("a value").clone();
    value.location = 30;
    outputs.push(value);
    let refused = StageError::Unsupported(STREAMED_LOCATIONS);
    assert_eq!(made(&other, 0), Err(refused));
}

/// A replayed geometry shader is made where the capture holds the wider of the records it reads and those it writes, a
/// word more: here the four slots it reads of three values and a position, sixteen components.
#[test]
fn a_replay_is_made_where_the_capture_holds_the_records_it_reads() {
    use crate::staged::{BuiltIn, GeometryInput, GeometryOutput, GeometryProgram, Place};
    use wcontainers_gpu::reflect::{
        Reflection, SourceStage, StageExtras, VariantFlags, VariantKey,
    };
    let vs = keyed("vs_geometry.dxbc", &Default::default());
    let m = naga::front::wgsl::parse_str(
        "var<private> a: array<vec4<f32>, 1>;
         var<private> b: array<vec4<f32>, 1>;
         var<private> c: array<vec4<f32>, 1>;
         var<private> place: vec4<f32>;
         fn emit() {}
         fn cut() {}
         fn main() { place = a[0] + b[0] + c[0]; emit(); }",
    )
    .expect("parses");
    let functions: Vec<_> = m.functions.iter().map(|(h, _)| h).collect();
    let [emit, cut, main] = functions[..] else {
        panic!("{functions:?}")
    };
    let values = m
        .global_variables
        .iter()
        .zip(0..)
        .map(|((variable, _), at)| {
            let place = match at {
                3 => Place::BuiltIn(BuiltIn::Position),
                _ => Place::Location {
                    location: at,
                    component: 0,
                },
            };
            crate::staged::StageVariable {
                variable,
                output: at == 3,
                place,
                stream: 0,
                patch: false,
            }
        });
    let values = values.collect();
    let program = GeometryProgram {
        main,
        emit: alloc::vec![emit],
        cut,
        input: GeometryInput::Points,
        output: GeometryOutput::Points,
        max_vertices: 1,
        instances: 1,
        values,
    };
    let reflection = Reflection {
        stage: SourceStage::Geometry,
        inputs: Vec::new(),
        outputs: Vec::new(),
        bindings: Vec::new(),
        helpers: Vec::new(),
        extras: StageExtras::None,
        ..vs.reflection.clone()
    };
    let key = VariantKey {
        flags: VariantFlags::GEOMETRY_REPLAY,
        ..Default::default()
    };
    let gs = crate::staged::geometry(m, &program, reflection, &key, &[3; 32]).expect("made");
    for (components, made) in [(15, false), (16, true)] {
        let mut b = capturing(components);
        let got = GeometryReplay::new(&mut b, &vs, &gs, None).map(|_| ());
        let refused = Err(StageError::Unsupported(RECORD_COMPONENTS));
        assert_eq!(got, if made { Ok(()) } else { refused }, "{components}");
    }
}

/// Stream output written on the host appends to each buffer it declares, from where that buffer was filled to, as many
/// primitives as every bound buffer has room for: beside a buffer bound and one that is not.
#[test]
fn streamed_records_append_to_each_buffer_from_its_own_end() {
    let element = |buffer: u32, word: u32, count: u32, offset: u32| {
        (0u8, [buffer | word << 8 | count << 16, offset, 0])
    };
    let declared = |strides| StreamDeclaration {
        entries: alloc::vec![element(0, 0, 1, 0), element(1, 1, 2, 0)],
        strides,
        buffer_streams: [0; STREAM_BUFFERS],
    };
    // Five points of three words, 10 a point apart.
    let captured: Vec<u32> = (0..5).flat_map(|p| [0, 1, 2].map(|w| 10 * p + w)).collect();
    let made = |b: &mut Recorder, words: &[u32]| {
        let buffer = b
            .create_buffer(&BufferDesc {
                size: words.len() as u64 * 4,
                usage: BufferUsage::COPY_SRC | BufferUsage::COPY_DST | BufferUsage::READ_BACK,
                intent: MapIntent::Rarely,
            })
            .expect("a buffer");
        b.write_buffer(&buffer, 0, &words_as_bytes(words), WriteMode::Ordered);
        buffer
    };
    let read = |b: &mut Recorder, buffer: &<Recorder as Gpu>::Buffer, words: usize| {
        let mut bytes = alloc::vec![0; words * 4];
        let source = ReadSource::Buffer {
            buffer,
            offset: 0,
            size: bytes.len() as u64,
        };
        b.read_back_now(&source, &mut bytes).expect("read");
        words_of(&bytes)
    };
    const HELD: u32 = 999;
    // Buffer 1 holds eight words, four of them filled: two pairs more.
    for first_bound in [true, false] {
        let mut b = recorder();
        let out = made(&mut b, &captured);
        let buffers = [made(&mut b, &[HELD; 6]), made(&mut b, &[HELD; 8])];
        let filled = made(&mut b, &[4, 16, 0, 0, 77, 77]);
        let range = |buffer, words: u64| BufferRange {
            buffer,
            offset: 0,
            size: 4 * words,
        };
        let targets = StreamTargets {
            buffers: [
                first_bound.then(|| range(&buffers[0], 6)),
                Some(range(&buffers[1], 8)),
                None,
                None,
            ],
            filled: range(&filled, 6),
        };
        let record = Record {
            words: 3,
            whole_word: false,
        };
        let size = 4 * captured.len() as u64;
        let strides = if first_bound {
            [4, 8, 0, 0]
        } else {
            [0, 8, 0, 0]
        };
        let done = stream_out(
            &mut b,
            &declared(strides),
            &targets,
            (&out, size, record),
            1,
            (0, 1),
        );
        assert_eq!(done, Ok(()));
        let first = match first_bound {
            true => [HELD, 0, 10, HELD, HELD, HELD],
            false => [HELD; 6],
        };
        assert_eq!(read(&mut b, &buffers[0], 6), first);
        let second = [HELD, HELD, HELD, HELD, 1, 2, 11, 12];
        assert_eq!(read(&mut b, &buffers[1], 8), second);
        let ends = [if first_bound { 12 } else { 4 }, 32, 0, 0, 2, 5];
        assert_eq!(read(&mut b, &filled, 6), ends);
        assert_eq!(b.violations(), [""; 0]);
    }
}
