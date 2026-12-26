//! What the stream holds of a call is what its caller named, and what the back end below is given: a traced device over
//! another writes the stream the one below it writes, and a replay of either writes it again.
//!
//! The calls of the shared suite pass here too (`conformance_run.rs`); these are the ones the recording back end refuses,
//! or answers alike whatever they name.

use super::*;
use wcontainers_gpu_recording::{Recorder, RecorderConfig};

type Twice = Traced<Traced<Recorder>>;

/// Two streams, of the outer device and of the one below it, in files named by `test` and this run of it.
fn files(test: &str) -> [std::path::PathBuf; 2] {
    let (folder, run) = (std::env::temp_dir(), std::process::id());
    ["outer", "inner"].map(|of| folder.join(format!("gpu-trace-{run}-{test}-{of}.stream")))
}

fn twice([outer, inner]: &[std::path::PathBuf; 2]) -> Twice {
    <Twice as StandaloneGpu>::new(TracedConfig {
        inner: TracedConfig {
            inner: RecorderConfig { caps: None },
            file: Some(inner.clone()),
        },
        file: Some(outer.clone()),
    })
    .expect("two traced devices")
}

/// Every call of `stream`, as text.
fn calls(mut stream: &[u8]) -> Vec<String> {
    let mut all = Vec::new();
    while !stream.is_empty() {
        let (call, rest) = decode(stream).expect("a call");
        all.push(format!("{call:?}"));
        stream = rest;
    }
    all
}

/// Runs `make`, then replays the outer stream: all three streams are one, whose calls are given.
fn written(test: &str, make: impl FnOnce(&mut Twice)) -> Vec<String> {
    let paths = files(test);
    make(&mut twice(&paths));
    let [outer, inner] = paths
        .each_ref()
        .map(|p| std::fs::read(p).expect("a stream"));
    assert_eq!(calls(&outer), calls(&inner));
    let again = files(&format!("{test}-again"));
    {
        let mut b = twice(&again);
        let mut replay = Replay::new(outer.clone());
        while let Some(frame) = replay.frame(&mut b, None, &mut |_, _| {}) {
            frame.expect("the stream decodes");
        }
    }
    for path in &again {
        assert_eq!(
            calls(&std::fs::read(path).expect("a stream")),
            calls(&outer)
        );
    }
    for path in paths.iter().chain(&again) {
        std::fs::remove_file(path).expect("removed");
    }
    calls(&outer)
}

/// The calls of `all` whose name starts as `name` does.
fn named<'a>(all: &'a [String], name: &str) -> Vec<&'a str> {
    all.iter()
        .filter(|c| c.starts_with(name))
        .map(String::as_str)
        .collect()
}

const BUFFER: BufferDesc = BufferDesc {
    size: 64,
    usage: BufferUsage::COPY_SRC
        .union(BufferUsage::COPY_DST)
        .union(BufferUsage::INDEX),
    intent: MapIntent::Rarely,
};

/// The blocks a draw names, each the plainest there is.
struct Blocks {
    program: H,
    blend: H,
    depth_stencil: H,
    raster: H,
    vertex_layout: H,
}

impl Blocks {
    fn new(b: &mut Twice) -> Blocks {
        let text = "@vertex fn main() -> @builtin(position) vec4<f32> { return vec4<f32>(0.0); }";
        let module = ShaderModule::from_wgsl(text, "main", ShaderStage::Vertex).expect("a module");
        let vertex = b.create_shader(&module).expect("a shader");
        let program = b.create_program(&Program::Render {
            vertex: &vertex,
            fragment: None,
        });
        let blend = b.create_blend(&BlendDesc {
            targets: [RenderTargetBlend {
                blend: None,
                writes: ColorWrites::all(),
            }; MAX_COLOR_TARGETS],
            same_for_all: true,
            alpha_to_coverage: false,
            logic_op: None,
        });
        let depth_stencil = b.create_depth_stencil(&DepthStencilDesc {
            depth_compare: None,
            depth_write: false,
            stencil: None,
            stencil_read_mask: [0xff; 2],
            stencil_write_mask: [0xff; 2],
            depth_bounds: None,
        });
        let raster = b.create_raster(&RasterDesc {
            fill: FillMode::Solid,
            cull: CullMode::None,
            front: FrontFace::CounterClockwise,
            depth_bias: 0,
            depth_bias_slope: 0,
            depth_bias_clamp: 0,
            depth_clip: true,
            scissor: false,
            line_width: 1.0f32.to_bits(),
            provoking: ProvokingVertex::First,
            depth_minus_one: false,
            sample_mask: !0,
        });
        let vertex_layout = b.create_vertex_layout(&VertexLayoutDesc {
            streams: [None; MAX_VERTEX_STREAMS],
            attributes: [None; MAX_VERTEX_STREAMS],
        });
        Blocks {
            program: program.expect("a program"),
            blend: blend.expect("a blend"),
            depth_stencil: depth_stencil.expect("a depth block"),
            raster: raster.expect("a raster block"),
            vertex_layout: vertex_layout.expect("a layout"),
        }
    }

    fn call<'a>(&'a self, index: &'a H, range: DrawRange<'a, Twice>) -> DrawCall<'a, Twice> {
        DrawCall {
            program: &self.program,
            blend: &self.blend,
            depth_stencil: &self.depth_stencil,
            raster: &self.raster,
            vertex_layout: &self.vertex_layout,
            bindings: [None; MAX_BINDING_SETS],
            vertex_buffers: &[],
            index: Some(IndexBinding {
                buffer: index,
                offset: 2,
                format: IndexFormat::U16,
            }),
            topology: Topology::TriangleList,
            restart: false,
            viewports: &[],
            scissors: &[],
            blend_constant: [0; 4],
            stencil_reference: [0; 2],
            immediates: &[],
            range,
        }
    }
}

/// The end of a call's text, from `mark` on.
fn from<'a>(call: &'a str, mark: &str) -> &'a str {
    &call[call
        .find(mark)
        .unwrap_or_else(|| panic!("{mark} in {call}"))..]
}

/// A draw and a dispatch whose arguments are in a buffer name the place in it, and a fan its indices, base vertex and
/// instances.
#[test]
fn a_draw_keeps_where_its_arguments_and_indices_are() {
    let mut buffer = H(0);
    let all = written("draws", |b| {
        buffer = b.create_buffer(&BUFFER).expect("a buffer");
        let blocks = Blocks::new(b);
        let args = &buffer;
        b.draw(&blocks.call(args, DrawRange::Indirect { args, offset: 20 }));
        b.draw(&blocks.call(args, DrawRange::IndexedIndirect { args, offset: 24 }));
        let whole = DrawRange::Vertices {
            first: 0,
            count: 0,
            first_instance: 0,
            instances: 1,
        };
        let source = IndexSource::Guest {
            indices: &[3, 4, 5],
            format: IndexFormat::U8,
            base_vertex: -7,
        };
        let _ = b.draw_fan_or_loop(
            &blocks.call(args, whole),
            FanOrLoop::TriangleFan,
            source,
            ProvokingVertex::Last,
            9,
            11,
        );
        let _ = b.dispatch(&DispatchCall {
            program: &blocks.program,
            bindings: [None; MAX_BINDING_SETS],
            immediates: &[1, 2, 3, 4],
            groups: DispatchGroups::Indirect { args, offset: 28 },
        });
    });
    let [indirect, indexed] = named(&all, "Draw(")[..] else {
        panic!("{all:?}")
    };
    assert_eq!(
        from(indirect, "range: "),
        format!("range: Indirect({buffer:?}, 20) }})")
    );
    assert!(indirect.contains("index: None"));
    assert_eq!(
        from(indexed, "range: "),
        format!("range: IndexedIndirect({buffer:?}, 24) }})")
    );
    assert!(indexed.contains(&format!("index: Some(({buffer:?}, 2, U16))")));
    let [fan] = named(&all, "DrawFanOrLoop(")[..] else {
        panic!("{all:?}")
    };
    assert_eq!(
        from(fan, "TriangleFan"),
        "TriangleFan, Guest([3, 4, 5], U8, -7), Last, 9, 11)"
    );
    let [dispatch] = named(&all, "Dispatch(")[..] else {
        panic!("{all:?}")
    };
    assert_eq!(
        from(dispatch, "immediates: "),
        format!("immediates: [1, 2, 3, 4], groups: Err(({buffer:?}, 28)) }})")
    );
}

/// A set names each range's place and size, its format, and what may be written.
#[test]
fn a_binding_set_keeps_its_ranges_and_what_may_be_written() {
    let mut made = [H(0); 2];
    let all = written("sets", |b| {
        let buffer = b.create_buffer(&BUFFER).expect("a buffer");
        let texture = b.create_texture(&TextureDesc {
            dimension: TextureDimension::D2,
            format: Format::Rgba8Unorm,
            width: 2,
            height: 2,
            depth_or_layers: 1,
            mip_levels: 1,
            samples: 1,
            usage: TextureUsage::SAMPLE,
            cube: false,
            reinterpret: false,
        });
        let view = b.create_view(
            &texture.expect("a texture"),
            &TextureViewDesc {
                format: Format::Rgba8Unorm,
                dimension: ViewDimension::D2,
                base_mip: 0,
                mip_count: 1,
                base_layer: 0,
                layer_count: 1,
                stencil: false,
            },
        );
        made = [buffer, view.expect("a view")];
        let [buffer, view] = &made;
        for writable in [false, true] {
            let resources = [
                BindingResource::StorageTexture { view, writable },
                BindingResource::TexelBuffer {
                    range: BufferRange {
                        buffer,
                        offset: 16,
                        size: 32,
                    },
                    format: Format::R32Uint,
                    writable,
                },
            ];
            for resource in resources {
                let _ = b.create_binding_set(&[BindingEntry {
                    binding: 5,
                    stages: StageSet::COMPUTE,
                    resource,
                }]);
            }
        }
    });
    let [buffer, view] = made;
    let sets = named(&all, "CreateBindingSet(");
    let resources: Vec<&str> = sets.iter().map(|s| from(s, "resource: ")).collect();
    let want = [false, true].map(|writable| {
        [
            format!("resource: StorageTexture({view:?}, {writable}) }}])"),
            format!("resource: TexelBuffer({buffer:?}, 16, 32, R32Uint, {writable}) }}])"),
        ]
    });
    assert_eq!(resources, want.concat());
}

/// A window's size and pace, a ring write's alignment, a timestamp's place and the levels of a texture are kept, and a
/// read back's length: what the last read gave is as long as the caller took.
#[test]
fn windows_rings_times_and_reads_keep_their_numbers() {
    let all = written("others", |b| {
        let buffer = b.create_buffer(&BUFFER).expect("a buffer");
        let times = b.create_query_set(QueryKind::Timestamp, 4);
        let times = times.expect("a query set");
        b.write_timestamp(&times, 3).expect("a time");
        for align in [4, 16] {
            b.write_buffer_ring(RingKind::Data, &[&[1; 4], &[2; 8]], align, &mut [0; 2])
                .expect("the ring");
        }
        let desc = TextureDesc {
            dimension: TextureDimension::D2,
            format: Format::Rgba8Unorm,
            width: 8,
            height: 8,
            depth_or_layers: 3,
            mip_levels: 4,
            samples: 1,
            usage: TextureUsage::SAMPLE | TextureUsage::RENDER,
            cube: false,
            reinterpret: false,
        };
        let texture = b.create_texture(&desc).expect("a texture");
        b.generate_mips(&texture, &desc, Format::Rgba8Unorm, 1..3, 1..2)
            .expect("levels");
        let source = |size| ReadSource::Buffer {
            buffer: &buffer,
            offset: 4,
            size,
        };
        let read = b.read_back(&source(12)).expect("a read back");
        b.submit();
        b.wait_read(&read);
        b.finish_read(read, &mut [0xee; 12]);
        b.read_back_now(&source(8), &mut [0xee; 8]).expect("read");
        let surface = b.create_surface(6).expect("a surface");
        for vsync in [true, false] {
            b.configure_surface(&surface, Format::Rgba8Unorm, 5, 3, vsync)
                .expect("a configured surface");
        }
    });
    let ends = |name, mark| -> Vec<String> {
        let calls = named(&all, name);
        calls.iter().map(|c| from(c, mark).to_string()).collect()
    };
    assert_eq!(ends("WriteTimestamp(", "), "), ["), 3)"]);
    let parts = "[[1, 1, 1, 1], [2, 2, 2, 2, 2, 2, 2, 2]]";
    assert_eq!(
        ends("WriteBufferRing(", "Data"),
        [4, 16].map(|align| format!("Data, {parts}, {align})"))
    );
    assert_eq!(ends("GenerateMips(", "[1, 3]"), ["[1, 3], [1, 2])"]);
    assert_eq!(ends("FinishRead(", "), "), ["), 12)"]);
    assert_eq!(ends("ReadBackNow(", ", 4, "), [", 4, 8), 8)"]);
    assert_eq!(ends("CreateSurface(", "), "), ["), 6)"]);
    assert_eq!(
        ends("ConfigureSurface(", "Rgba8Unorm"),
        ["Rgba8Unorm, 5, 3, true)", "Rgba8Unorm, 5, 3, false)"]
    );
}

/// A shader is written with its key and is given to the back end below with it, recorded or replayed.
#[test]
fn a_shader_keeps_its_key() {
    let text = "@compute @workgroup_size(1) fn main() {}";
    let mut module = ShaderModule::from_wgsl(text, "main", ShaderStage::Compute).expect("a module");
    module.key = core::array::from_fn(|i| i as u8);
    let all = written("keys", |b| {
        b.create_shader(&module).expect("a shader");
    });
    let [shader] = named(&all, "CreateShader(")[..] else {
        panic!("{all:?}")
    };
    assert_eq!(from(shader, "key: "), format!("key: {:?} }})", module.key));
}

/// A frame is in the file once it is presented, so a program stopped later leaves it whole; nothing of the next is.
#[test]
fn a_presented_frame_is_in_the_file() {
    let paths = files("presented");
    let mut b = twice(&paths);
    let surface = b.create_surface(1).expect("a surface");
    let now = || {
        paths
            .each_ref()
            .map(|p| calls(&std::fs::read(p).expect("a stream")).len())
    };
    assert_eq!(now(), [0, 0]);
    let _ = b.present(&surface);
    assert_eq!(now(), [2, 2]);
    b.create_buffer(&BUFFER).expect("a buffer");
    assert_eq!(now(), [2, 2]);
    drop(b);
    assert_eq!(now(), [3, 3]);
    for path in &paths {
        std::fs::remove_file(path).expect("removed");
    }
}

/// A stream cut inside a call ends the replay with the reason, once.
#[test]
fn a_stream_cut_inside_a_call_ends_the_replay() {
    let mut b = Recorder::new(RecorderConfig { caps: None }).expect("a recorder");
    let mut replay = Replay::new(vec![0xff; 3]);
    let frame = replay.frame(&mut b, None, &mut |_, _| {});
    assert!(frame.expect("a frame").is_err());
    assert!(replay.frame(&mut b, None, &mut |_, _| {}).is_none());
}
