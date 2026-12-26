//! A call stream recorded through [`Traced`] into a file replays on a new back end to the same bytes
//! as the recorded run read back.

use wcontainers_gpu::resource::{
    BufferDesc, BufferUsage, MapIntent, ReadSource, ReadState, WriteMode,
};
use wcontainers_gpu::{Gpu, StandaloneGpu, error::DeviceStatus};
use wcontainers_gpu_recording::{Recorder, RecorderConfig};
use wcontainers_gpu_trace::{Replay, Traced, TracedConfig};

/// The bytes the recorded run writes, copies and reads back.
const WRITTEN: [u8; 16] = [3, 1, 4, 1, 5, 9, 2, 6, 5, 3, 5, 8, 9, 7, 9, 3];

/// Writes [`WRITTEN`] into one buffer, copies it into a second and reads the second back.
fn copy_and_read<B: Gpu>(b: &mut B) -> Vec<u8> {
    let size = WRITTEN.len() as u64;
    let desc = |usage| BufferDesc {
        size,
        usage,
        intent: MapIntent::Rarely,
    };
    let src = b
        .create_buffer(&desc(BufferUsage::COPY_SRC | BufferUsage::COPY_DST))
        .expect("create_buffer");
    let dst = b
        .create_buffer(&desc(BufferUsage::COPY_SRC | BufferUsage::COPY_DST))
        .expect("create_buffer");
    b.write_buffer(&src, 0, &WRITTEN, WriteMode::Ordered);
    b.copy_buffer(&src, 0, &dst, 0, size);
    let mut read = vec![0; WRITTEN.len()];
    b.read_back_now(
        &ReadSource::Buffer {
            buffer: &dst,
            offset: 0,
            size,
        },
        &mut read,
    )
    .expect("read_back_now");
    read
}

#[test]
fn a_recorded_stream_replays_to_the_bytes_the_recorded_run_read() {
    let path =
        std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("gpu-trace-recorded.stream");
    let recorded = {
        let mut b = <Traced<Recorder> as StandaloneGpu>::new(TracedConfig {
            inner: RecorderConfig { caps: None },
            file: Some(path.clone()),
        })
        .expect("a recorder and the stream file");
        let read = copy_and_read(&mut b);
        assert_eq!(b.status(), DeviceStatus::Ok);
        read
    };
    assert_eq!(recorded, WRITTEN);
    let stream = std::fs::read(&path).expect("the stream file");
    assert!(!stream.is_empty(), "the stream holds the calls");
    let mut b =
        <Recorder as StandaloneGpu>::new(RecorderConfig { caps: None }).expect("a recorder");
    let mut replay = Replay::new(stream);
    while let Some(frame) = replay.frame(&mut b, None, &mut |_, _| {}) {
        let frame = frame.expect("the stream decodes");
        assert_eq!(frame.failures, Vec::<String>::new());
    }
    assert_eq!(b.status(), DeviceStatus::Ok);
    assert_eq!(replay.read(), WRITTEN);
}

/// A replayed frame lists each call the back end refused, in order, by name with its reason: here
/// two binding sets of a buffer made for copies alone, which the recording back end refuses.
#[test]
fn a_replayed_frame_lists_every_refused_call_in_order() {
    use wcontainers_gpu::resource::{BindingEntry, BindingResource, BufferRange};
    use wcontainers_gpu::shader::StageSet;
    let path =
        std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("gpu-trace-refused.stream");
    {
        let mut b = <Traced<Recorder> as StandaloneGpu>::new(TracedConfig {
            inner: RecorderConfig { caps: None },
            file: Some(path.clone()),
        })
        .expect("a recorder and the stream file");
        let buffer = b
            .create_buffer(&BufferDesc {
                size: 256,
                usage: BufferUsage::COPY_SRC | BufferUsage::COPY_DST,
                intent: MapIntent::Rarely,
            })
            .expect("create_buffer");
        let range = BufferRange {
            buffer: &buffer,
            offset: 0,
            size: 16,
        };
        let storage = BindingResource::StorageBuffer {
            range,
            writable: false,
        };
        for resource in [storage, BindingResource::UniformBuffer(range)] {
            let entry = BindingEntry {
                binding: 0,
                stages: StageSet::COMPUTE,
                resource,
            };
            assert!(b.create_binding_set(&[entry]).is_err());
        }
    }
    let stream = std::fs::read(&path).expect("the stream file");
    let mut b =
        <Recorder as StandaloneGpu>::new(RecorderConfig { caps: None }).expect("a recorder");
    let mut replay = Replay::new(stream);
    let frame = replay
        .frame(&mut b, None, &mut |_, _| {})
        .expect("a frame")
        .expect("the stream decodes");
    assert_eq!(
        frame.failures,
        [
            "create_binding_set: Invalid(\"a storage binding of a buffer without STORAGE\")",
            "create_binding_set: Invalid(\"a uniform binding of a buffer without UNIFORM\")",
        ]
    );
    assert!(replay.frame(&mut b, None, &mut |_, _| {}).is_none());
}

/// A replayed frame counts each kind of call and the time inside the back end the clock gives
/// around each, a copy between textures named by their formats. The clock here reads the squares
/// 0, 1, 4, 9, ..., so call `j` (from 0) takes `(2j + 1)^2 - (2j)^2 = 4j + 1`.
#[test]
fn a_replayed_frame_counts_each_kind_of_call_and_its_time() {
    use wcontainers_gpu::format::Format;
    use wcontainers_gpu::resource::{
        Extent, Origin, TextureDesc, TextureDimension, TextureRegion, TextureUsage,
    };
    let path = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("gpu-trace-kinds.stream");
    {
        let mut b = <Traced<Recorder> as StandaloneGpu>::new(TracedConfig {
            inner: RecorderConfig { caps: None },
            file: Some(path.clone()),
        })
        .expect("a recorder and the stream file");
        let desc = TextureDesc {
            dimension: TextureDimension::D2,
            format: Format::Rgba8Unorm,
            width: 4,
            height: 4,
            depth_or_layers: 1,
            mip_levels: 1,
            samples: 1,
            usage: TextureUsage::COPY_SRC | TextureUsage::COPY_DST,
            cube: false,
            reinterpret: false,
        };
        let from = b.create_texture(&desc).expect("create_texture");
        let into = b.create_texture(&desc).expect("create_texture");
        let region = |texture| TextureRegion {
            texture,
            mip: 0,
            layer: 0,
            origin: Origin::default(),
            stencil: false,
        };
        let extent = Extent {
            width: 4,
            height: 4,
            depth_or_layers: 1,
        };
        b.copy_texture(&region(&from), &region(&into), extent);
        assert_eq!(copy_and_read(&mut b), WRITTEN);
        assert_eq!(b.status(), DeviceStatus::Ok);
    }
    let stream = std::fs::read(&path).expect("the stream file");
    let mut b =
        <Recorder as StandaloneGpu>::new(RecorderConfig { caps: None }).expect("a recorder");
    let mut replay = Replay::new(stream);
    let readings = std::cell::Cell::new(0.0f64);
    let clock = || {
        let k = readings.get();
        readings.set(k + 1.0);
        k * k
    };
    let frame = replay
        .frame(&mut b, Some(&clock), &mut |_, _| {})
        .expect("a frame")
        .expect("the stream decodes");
    let kinds: Vec<(&str, u32, f64)> = frame
        .kinds
        .iter()
        .map(|(name, count, ms)| (name.as_str(), *count, *ms))
        .collect();
    assert_eq!(
        kinds,
        [
            ("create_texture", 2, 1.0 + 5.0),
            ("copy_texture(Some(Rgba8Unorm),Some(Rgba8Unorm))", 1, 9.0),
            ("create_buffer", 2, 13.0 + 17.0),
            ("write_buffer", 1, 21.0),
            ("copy_buffer", 1, 25.0),
            ("read_back_now", 1, 29.0),
        ]
    );
    assert_eq!(frame.failures, Vec::<String>::new());
}

/// A replay hands the host each window a surface is made on before making it, and ends a frame at
/// each present: here a surface on window 7 and its present (refused, the surface never
/// configured), then a buffer in the next frame.
#[test]
fn a_replay_names_each_surfaces_window_and_ends_a_frame_at_each_present() {
    let path =
        std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("gpu-trace-present.stream");
    {
        let mut b = <Traced<Recorder> as StandaloneGpu>::new(TracedConfig {
            inner: RecorderConfig { caps: None },
            file: Some(path.clone()),
        })
        .expect("a recorder and the stream file");
        let surface = b.create_surface(7).expect("create_surface");
        assert!(b.present(&surface).is_err());
        b.create_buffer(&BufferDesc {
            size: 16,
            usage: BufferUsage::COPY_DST,
            intent: MapIntent::Rarely,
        })
        .expect("create_buffer");
    }
    let stream = std::fs::read(&path).expect("the stream file");
    let mut b =
        <Recorder as StandaloneGpu>::new(RecorderConfig { caps: None }).expect("a recorder");
    let mut replay = Replay::new(stream);
    let mut windows = Vec::new();
    let mut frames = Vec::new();
    while let Some(frame) = replay.frame(&mut b, None, &mut |_, w| windows.push(w)) {
        let frame = frame.expect("the stream decodes");
        let kinds: Vec<(String, u32)> = frame.kinds.iter().map(|k| (k.0.clone(), k.1)).collect();
        let refused: Vec<bool> = frame
            .failures
            .iter()
            .map(|f| f.starts_with("present: "))
            .collect();
        frames.push((kinds, refused, frame.presented));
    }
    assert_eq!(windows, [7]);
    let kind = |name: &str| (name.to_string(), 1);
    assert_eq!(
        frames,
        [
            (
                vec![kind("create_surface"), kind("present")],
                vec![true],
                true
            ),
            (vec![kind("create_buffer")], vec![], false),
        ]
    );
}

/// A traced device over the recording back end, recording into no file.
fn unrecorded(caps: Option<wcontainers_gpu::caps::Caps>) -> Traced<Recorder> {
    <Traced<Recorder> as StandaloneGpu>::new(TracedConfig {
        inner: RecorderConfig { caps },
        file: None,
    })
    .expect("a recorder")
}

/// A read back finishes after a later submit (`Gpu::read_back`), and the traced device gives the
/// state its back end gives: pending before the submit, ready after it.
#[test]
fn a_traced_read_back_is_pending_until_a_later_submit() {
    let mut b = unrecorded(None);
    let buffer = b
        .create_buffer(&BufferDesc {
            size: 4,
            usage: BufferUsage::COPY_SRC | BufferUsage::COPY_DST | BufferUsage::READ_BACK,
            intent: MapIntent::Rarely,
        })
        .expect("create_buffer");
    let read = b
        .read_back(&ReadSource::Buffer {
            buffer: &buffer,
            offset: 0,
            size: 4,
        })
        .expect("read_back");
    assert_eq!(b.read_state(&read), ReadState::Pending);
    b.submit();
    assert_eq!(b.read_state(&read), ReadState::Ready);
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// Whether timestamps were disjoint is the back end's answer: the recording back end never reports
/// a disjoint time, and without timestamps the question is refused as that feature absent.
#[test]
fn a_traced_device_answers_disjoint_timestamps_as_its_back_end() {
    use wcontainers_gpu::caps::Features;
    use wcontainers_gpu::error::GpuError;
    let mut b = unrecorded(None);
    assert_eq!(b.timestamps_disjoint(), Ok(false));
    let mut caps = b.caps().clone();
    caps.features -= Features::TIMESTAMPS;
    let mut b = unrecorded(Some(caps));
    assert_eq!(
        b.timestamps_disjoint(),
        Err(GpuError::Absent(Features::TIMESTAMPS))
    );
}

/// A traced device keeps no resource tables: making one is refused as absent where the device traced has none, and where it
/// has them by the trace's own name, as writing into one is whatever object is named.
#[test]
fn a_traced_device_refuses_a_resource_table() {
    use wcontainers_gpu::{caps::Features, error::GpuError};
    const KEPT: GpuError = GpuError::Invalid("trace: a traced device keeps no resource tables");
    let caps = unrecorded(None).caps().clone();
    for has in [false, true] {
        let mut caps = caps.clone();
        caps.features.set(Features::RESOURCE_TABLES, has);
        let mut b = unrecorded(Some(caps));
        let made = b.create_resource_table(8).map(|_| ());
        let want = match has {
            true => KEPT,
            false => GpuError::Absent(Features::RESOURCE_TABLES),
        };
        assert_eq!(made, Err(want), "a device with tables: {has}");
        let buffer = b
            .create_buffer(&BufferDesc {
                size: 4,
                usage: BufferUsage::COPY_DST,
                intent: MapIntent::Rarely,
            })
            .expect("create_buffer");
        assert_eq!(b.write_resource_table(&buffer, 0, &[]), Err(KEPT));
    }
}

/// The calls that wait, ask, prepare or free are recorded with the rest, as often as each was made; preparing a combination of
/// objects the stream holds as other kinds fails when replayed, and nothing else does.
#[test]
fn a_stream_holds_every_call_that_waits_asks_prepares_or_frees() {
    use wcontainers_gpu::resource::{BindingLayoutKey, QueryKind};
    use wcontainers_gpu::state::{TargetLayout, Topology};
    use wcontainers_gpu::{MAX_BINDING_SETS, MAX_COLOR_TARGETS, Object, PrepareDesc};
    let path = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("gpu-trace-waits.stream");
    {
        let mut b = <Traced<Recorder> as StandaloneGpu>::new(TracedConfig {
            inner: RecorderConfig { caps: None },
            file: Some(path.clone()),
        })
        .expect("a recorder and the stream file");
        let times = b.create_query_set(QueryKind::Timestamp, 1);
        let times = times.expect("create_query_set");
        assert_eq!(b.write_timestamp(&times, 0), Ok(()));
        let read = b.read_queries(&times, 0, 1).expect("read_queries");
        b.wait_read(&read);
        assert_eq!(b.read_state(&read), ReadState::Ready);
        for _ in 0..2 {
            let fence = b.submit();
            b.wait_fence(&fence);
            assert!(b.fence_done(&fence));
        }
        b.prepare(&PrepareDesc {
            program: &times,
            blend: &times,
            depth_stencil: &times,
            raster: &times,
            vertex_layout: &times,
            targets: TargetLayout {
                colors: [None; MAX_COLOR_TARGETS],
                depth_stencil: None,
                samples: 1,
            },
            topology: Topology::TriangleList,
            layouts: [BindingLayoutKey::default(); MAX_BINDING_SETS],
        });
        b.destroy(Object::QuerySet(times));
    }
    let stream = std::fs::read(&path).expect("the stream file");
    let mut b =
        <Recorder as StandaloneGpu>::new(RecorderConfig { caps: None }).expect("a recorder");
    let frame = Replay::new(stream)
        .frame(&mut b, None, &mut |_, _| {})
        .expect("a frame")
        .expect("the stream decodes");
    let kinds: Vec<(&str, u32)> = frame.kinds.iter().map(|k| (k.0.as_str(), k.1)).collect();
    let held = [
        ("create_query_set", 1),
        ("write_timestamp", 1),
        ("read_queries", 1),
        ("wait_read", 1),
        ("read_state", 1),
        ("submit", 2),
        ("wait_fence", 2),
        ("fence_done", 2),
        ("prepare", 1),
        ("destroy", 1),
    ];
    assert_eq!(kinds, held);
    let [failure] = &frame.failures[..] else {
        panic!("{:?}", frame.failures);
    };
    assert!(failure.starts_with("prepare: "), "{failure}");
}

/// A traced device keeps one set of helpers over its life, says how many objects it numbered, and gives a set's
/// layout key as its back end does: here the third texture's bit, whose format cannot be filtered.
#[test]
fn a_traced_device_answers_as_the_one_it_wraps() {
    use wcontainers_gpu::caps::FormatUse;
    use wcontainers_gpu::format::Format;
    use wcontainers_gpu::resource::{
        BindingEntry, BindingResource, TextureDesc, TextureDimension, TextureUsage,
        TextureViewDesc, ViewDimension,
    };
    use wcontainers_gpu::shader::StageSet;
    let mut caps = unrecorded(None).caps().clone();
    let format = Format::R32Float;
    caps.formats.uses[format as usize].remove(FormatUse::FILTER);
    let mut b = unrecorded(Some(caps));
    let helpers = core::ptr::from_mut(b.helpers());
    assert!(core::ptr::eq(helpers, b.helpers()));
    let texture = b.create_texture(&TextureDesc {
        dimension: TextureDimension::D2,
        format,
        width: 1,
        height: 1,
        depth_or_layers: 1,
        mip_levels: 1,
        samples: 1,
        usage: TextureUsage::SAMPLE,
        cube: false,
        reinterpret: false,
    });
    let texture = texture.expect("create_texture");
    let view = b.create_view(
        &texture,
        &TextureViewDesc {
            format,
            dimension: ViewDimension::D2,
            base_mip: 0,
            mip_count: 1,
            base_layer: 0,
            layer_count: 1,
            stencil: false,
        },
    );
    let view = view.expect("create_view");
    let set = b.create_binding_set(&[BindingEntry {
        binding: 34,
        stages: StageSet::FRAGMENT,
        resource: BindingResource::Texture(&view),
    }]);
    let set = set.expect("create_binding_set");
    assert_eq!(b.binding_layout_key(&set).unfilterable_textures, 0b100);
    assert_eq!(format!("{b:?}"), "Traced(3 objects)");
}

/// A traced device holds each object from its making to its destruction: a shader, the program made of it, a buffer
/// and a set, a query set and a surface, not a read back, a fence, a frame or the helpers' ring; destroying an object again changes nothing. Its workgroups are those every dispatch ran.
#[test]
fn a_traced_device_counts_what_it_holds_and_the_workgroups_it_ran() {
    use wcontainers_gpu::draw::{DispatchCall, DispatchGroups};
    use wcontainers_gpu::format::Format;
    use wcontainers_gpu::resource::{BindingEntry, BindingResource, BufferRange, QueryKind};
    use wcontainers_gpu::shader::{Program, ShaderModule, ShaderStage, StageSet};
    use wcontainers_gpu::{Object, RingKind};
    let mut b = unrecorded(None);
    assert_eq!((b.held(), b.workgroups()), (0, 0));
    let text = "@group(0) @binding(0) var<storage, read_write> ran: array<u32, 4>;
        @compute @workgroup_size(1) fn main() { ran[0] += 1u; }";
    let module = ShaderModule::from_wgsl(text, "main", ShaderStage::Compute).expect("a module");
    let shader = b.create_shader(&module).expect("a shader");
    assert_eq!(b.held(), 1);
    let program = b.create_program(&Program::Compute(&shader));
    let program = program.expect("a program");
    assert_eq!(b.held(), 2);
    b.destroy(Object::Shader(shader));
    assert_eq!(b.held(), 1);
    let buffer = b
        .create_buffer(&BufferDesc {
            size: 16,
            usage: BufferUsage::STORAGE | BufferUsage::COPY_SRC | BufferUsage::READ_BACK,
            intent: MapIntent::Rarely,
        })
        .expect("a buffer");
    let set = b
        .create_binding_set(&[BindingEntry {
            binding: 0,
            stages: StageSet::COMPUTE,
            resource: BindingResource::StorageBuffer {
                range: BufferRange {
                    buffer: &buffer,
                    offset: 0,
                    size: 16,
                },
                writable: true,
            },
        }])
        .expect("a set");
    assert_eq!(b.held(), 3);
    for groups in [[2, 3, 1], [5, 1, 2]] {
        b.dispatch(&DispatchCall {
            program: &program,
            bindings: [Some(&set), None, None, None],
            immediates: &[],
            groups: DispatchGroups::Direct(groups),
        })
        .expect("a dispatch");
    }
    assert_eq!(b.workgroups(), 16);
    let source = ReadSource::Buffer {
        buffer: &buffer,
        offset: 0,
        size: 4,
    };
    let mut ran = [0; 4];
    b.read_back_now(&source, &mut ran).expect("read back");
    assert_eq!(u32::from_le_bytes(ran), 16);
    b.read_back(&source).expect("a read back");
    b.write_buffer_ring(RingKind::Data, &[&[0; 4]], 4, &mut [0])
        .expect("the ring");
    b.submit();
    assert_eq!(b.held(), 3);
    // Queries and a surface are held; what is read of them, and the frame a surface gives, are not.
    let queries = b.create_query_set(QueryKind::Timestamp, 2);
    let queries = queries.expect("a query set");
    let surface = b.create_surface(1).expect("a surface");
    assert_eq!(b.held(), 5);
    b.read_queries(&queries, 0, 2).expect("the queries read");
    b.configure_surface(&surface, Format::Rgba8Unorm, 2, 2, false)
        .expect("a configured surface");
    b.current_texture(&surface).expect("a frame");
    b.submit();
    assert_eq!(b.held(), 5);
    b.destroy(Object::QuerySet(queries));
    b.destroy(Object::Surface(surface));
    assert_eq!(b.held(), 3);
    b.destroy(Object::BindingSet(set));
    b.destroy(Object::Buffer(buffer));
    b.destroy(Object::Program(program));
    assert_eq!(b.held(), 0);
    b.destroy(Object::Program(program));
    assert_eq!(b.held(), 0);
    assert_eq!(b.inner().violations(), [""; 0]);
}
