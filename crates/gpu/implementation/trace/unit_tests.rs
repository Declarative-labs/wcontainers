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

/// A call as a stream holds it, as text.
fn told(call: &Call) -> String {
    let bytes = postcard::to_allocvec(call).expect("a call's bytes");
    calls(&bytes).remove(0)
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

/// Each shader is written with its program, its entry point, its stage and its key, and is given to the back end below with them,
/// recorded or replayed.
#[test]
fn a_shader_keeps_its_program_and_its_key() {
    let vertex = "@vertex fn placed() -> @builtin(position) vec4<f32> { return vec4<f32>(0.5); }";
    let modules = [
        (
            "@compute @workgroup_size(1) fn main() {}",
            "main",
            ShaderStage::Compute,
            0,
        ),
        (vertex, "placed", ShaderStage::Vertex, 100),
    ]
    .map(|(text, entry, stage, first)| {
        let mut module = ShaderModule::from_wgsl(text, entry, stage).expect("a module");
        module.key = core::array::from_fn(|i| first + i as u8);
        module
    });
    let all = written("keys", |b| {
        for module in &modules {
            b.create_shader(module).expect("a shader");
        }
    });
    let mut all = all.into_iter().zip(1..);
    for m in &modules {
        let shader = Shader {
            module: m.module.clone(),
            entry_point: m.entry_point.clone(),
            stage: m.stage,
            key: m.key,
        };
        let (got, h) = all.next().expect("a call");
        assert_eq!(got, told(&Call::CreateShader(H(h), Box::new(shader))));
    }
}

/// Of two calls of a kind, unlike in everything they name, each is written as itself: two passes, draws, dispatches and preparations,
/// and ring writes of three parts.
#[test]
fn a_call_is_not_the_one_of_its_kind_before_it() {
    let mut want = Vec::new();
    let all = written("pairs", |b| {
        let buffer = b.create_buffer(&BUFFER).expect("a buffer");
        let sides = [2, 4].map(|side| {
            let texture = b.create_texture(&TextureDesc {
                dimension: TextureDimension::D2,
                format: Format::Rgba8Unorm,
                width: side,
                height: side,
                depth_or_layers: 1,
                mip_levels: 1,
                samples: 1,
                usage: TextureUsage::RENDER,
                cube: false,
                reinterpret: false,
            });
            let whole = TextureViewDesc {
                format: Format::Rgba8Unorm,
                dimension: ViewDimension::D2,
                base_mip: 0,
                mip_count: 1,
                base_layer: 0,
                layer_count: 1,
                stencil: false,
            };
            b.create_view(&texture.expect("a texture"), &whole)
                .expect("a view")
        });
        let sets = [2, 3].map(|n| {
            let set = b.create_query_set(QueryKind::OcclusionAny, n);
            set.expect("a query set")
        });
        let blocks = [Blocks::new(b), Blocks::new(b)];
        let red = [1.0f32.to_bits(), 0, 0, 0];
        let passes = [
            (LoadOp::Clear(red), StoreOp::Store, 0),
            (LoadOp::Load, StoreOp::Discard, 1),
        ];
        for ((load, store, at), side) in passes.into_iter().zip([2, 4]) {
            let mut colors = [const { None }; MAX_COLOR_TARGETS];
            colors[at] = Some(ColorAttachment {
                view: &sides[at],
                depth_slice: 0,
                resolve: None,
                load,
                store,
            });
            b.begin_pass(&PassDesc {
                colors,
                depth: None,
                empty: None,
                occlusion: Some(&sets[at]),
            });
            let mut colors = [None; MAX_COLOR_TARGETS];
            colors[at] = Some(Color {
                view: sides[at],
                depth_slice: 0,
                resolve: None,
                load,
                store,
            });
            want.push(Call::BeginPass(Box::new(Pass {
                colors,
                depth: None,
                empty: None,
                occlusion: Some(sets[at]),
            })));
            let last = at == 1;
            let own = &blocks[at];
            let viewport = Viewport {
                x: 0,
                y: 0,
                width: (side as f32).to_bits(),
                height: (side as f32).to_bits(),
                min_depth: 0,
                max_depth: 1.0f32.to_bits(),
            };
            let scissor = ScissorRect {
                x: 0,
                y: 0,
                width: side,
                height: 1,
            };
            let immediates = [side as u8; 4];
            let mut drawn = own.call(
                &buffer,
                DrawRange::Vertices {
                    first: side,
                    count: 3,
                    first_instance: 0,
                    instances: side,
                },
            );
            drawn.restart = last;
            drawn.topology = [Topology::TriangleList, Topology::TriangleStrip][at];
            drawn.viewports = core::slice::from_ref(&viewport);
            drawn.scissors = core::slice::from_ref(&scissor);
            drawn.blend_constant = [side; 4];
            drawn.stencil_reference = [side as u8; 2];
            drawn.immediates = &immediates;
            drawn.index = None;
            b.draw(&drawn);
            want.push(Call::Draw(Box::new(Draw {
                program: own.program,
                blend: own.blend,
                depth_stencil: own.depth_stencil,
                raster: own.raster,
                vertex_layout: own.vertex_layout,
                bindings: [None; MAX_BINDING_SETS],
                vertex_buffers: Vec::new(),
                index: None,
                topology: drawn.topology,
                restart: last,
                viewports: vec![viewport],
                scissors: vec![scissor],
                blend_constant: [side; 4],
                stencil_reference: [side as u8; 2],
                immediates: immediates.to_vec(),
                range: Range::Vertices([side, 3, 0, side]),
            })));
            b.end_pass();
            let mut targets = TargetLayout {
                colors: [None; MAX_COLOR_TARGETS],
                depth_stencil: None,
                samples: side,
            };
            targets.colors[at] = Some(Format::Rgba8Unorm);
            let layouts = [BindingLayoutKey {
                unfilterable_textures: side.into(),
            }; MAX_BINDING_SETS];
            b.prepare(&PrepareDesc {
                program: &own.program,
                blend: &own.blend,
                depth_stencil: &own.depth_stencil,
                raster: &own.raster,
                vertex_layout: &own.vertex_layout,
                targets,
                topology: drawn.topology,
                layouts,
            });
            want.push(Call::Prepare(Box::new(Prepare {
                program: own.program,
                blend: own.blend,
                depth_stencil: own.depth_stencil,
                raster: own.raster,
                vertex_layout: own.vertex_layout,
                targets,
                topology: drawn.topology,
                layouts,
            })));
            let _ = b.dispatch(&DispatchCall {
                program: &own.program,
                bindings: [None; MAX_BINDING_SETS],
                immediates: &immediates,
                groups: DispatchGroups::Direct([side, 1, 1]),
            });
            want.push(Call::Dispatch(Box::new(Dispatch {
                program: own.program,
                bindings: [None; MAX_BINDING_SETS],
                immediates: immediates.to_vec(),
                groups: Ok([side, 1, 1]),
            })));
        }
        for first in [1u8, 7] {
            let parts = [[first; 4], [first + 1; 4], [first + 2; 4]];
            let ring = b
                .write_buffer_ring(
                    RingKind::Data,
                    &parts.each_ref().map(|p| &p[..]),
                    4,
                    &mut [0; 3],
                )
                .expect("the ring");
            let parts = parts.map(|p| p.to_vec()).to_vec();
            want.push(Call::WriteBufferRing(ring, RingKind::Data, parts, 4));
        }
    });
    let kinds = [
        "BeginPass(",
        "Draw(",
        "Prepare(",
        "Dispatch(",
        "WriteBufferRing(",
    ];
    let got: Vec<&String> = all
        .iter()
        .filter(|c| kinds.iter().any(|k| c.starts_with(k)))
        .collect();
    let want: Vec<String> = want.iter().map(told).collect();
    assert_eq!(got, want.iter().collect::<Vec<_>>());
}

/// A frame counts copies between textures by the formats of each two it names.
#[test]
fn a_frame_counts_copies_by_their_textures_formats() {
    let mut b = twice(&files("formats"));
    let formats = [Format::Rgba8Unorm, Format::R32Uint, Format::R32Float];
    let copied = |b: &mut Twice, of: Format| {
        let [from, into] = [0, 1].map(|_| {
            b.create_texture(&TextureDesc {
                dimension: TextureDimension::D2,
                format: of,
                width: 2,
                height: 2,
                depth_or_layers: 1,
                mip_levels: 1,
                samples: 1,
                usage: TextureUsage::COPY_SRC | TextureUsage::COPY_DST,
                cube: false,
                reinterpret: false,
            })
            .expect("a texture")
        });
        let whole = |texture| TextureRegion {
            texture,
            mip: 0,
            layer: 0,
            origin: Origin { x: 0, y: 0, z: 0 },
            stencil: false,
        };
        let extent = Extent {
            width: 2,
            height: 2,
            depth_or_layers: 1,
        };
        b.copy_texture(&whole(&from), &whole(&into), extent);
    };
    for of in formats {
        copied(&mut b, of);
    }
    copied(&mut b, formats[1]);
    drop(b);
    let [outer, inner] = files("formats");
    let stream = std::fs::read(&outer).expect("a stream");
    let mut again = Recorder::new(RecorderConfig { caps: None }).expect("a recorder");
    let frame = Replay::new(stream).frame(&mut again, None, &mut |_, _| {});
    let frame = frame.expect("a frame").expect("the stream decodes");
    let mut counted: Vec<(String, u32)> = frame
        .kinds
        .into_iter()
        .filter(|(name, ..)| name.starts_with("copy_texture"))
        .map(|(name, calls, _)| (name, calls))
        .collect();
    counted.sort();
    let want = [("R32Float", 1), ("R32Uint", 2), ("Rgba8Unorm", 1)];
    let want = want.map(|(f, n)| (format!("copy_texture(Some({f}),Some({f}))"), n));
    assert_eq!(counted, want);
    for path in [outer, inner] {
        std::fs::remove_file(path).expect("removed");
    }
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

/// A stream cut inside a call ends the replay with the reason, once, however long it is.
#[test]
fn a_stream_cut_inside_a_call_ends_the_replay() {
    let mut b = Recorder::new(RecorderConfig { caps: None }).expect("a recorder");
    for length in [3, 5, 4] {
        let mut replay = Replay::new(vec![0xff; length]);
        let frame = replay.frame(&mut b, None, &mut |_, _| {});
        assert!(frame.expect("a frame").is_err());
        assert!(replay.frame(&mut b, None, &mut |_, _| {}).is_none());
    }
}

/// Each replay runs its own stream, one after another.
#[test]
fn each_replay_runs_its_own_stream() {
    for (test, sizes) in [("one-size", &[16][..]), ("two-sizes", &[32, 48])] {
        let calls = written(test, |b| {
            for &size in sizes {
                let desc = BufferDesc { size, ..BUFFER };
                b.create_buffer(&desc).expect("a buffer");
            }
        });
        let made = named(&calls, "CreateBuffer");
        assert_eq!(made.len(), sizes.len(), "{calls:?}");
        for (call, size) in made.iter().zip(sizes) {
            assert!(call.contains(&format!("size: {size}")), "{call}");
        }
    }
}

/// A shader replayed comes with what the validator says of its own module.
#[test]
fn each_shader_replayed_is_validated_as_itself() {
    let fragment =
        "@fragment fn f(@builtin(position) at: vec4<f32>) { if at.x > 9.0 { discard; } }";
    let compute = "@compute @workgroup_size(1) fn f() {}";
    for (source, stage, discards) in [
        (fragment, ShaderStage::Fragment, true),
        (compute, ShaderStage::Compute, false),
    ] {
        let given = ShaderModule::from_wgsl(source, "f", stage).expect("a module");
        let shader = Shader::of(&given);
        let info = shader.module().expect("it validates").info;
        let entry = info.get_entry_point(0);
        assert_eq!(entry.may_kill, discards, "{source}");
    }
}
