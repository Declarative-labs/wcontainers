//! Whole draws through both of the stage helper's routes, run on the recording back end, which runs every program on
//! the CPU and names each broken rule of the interface: compute ([`Stages`]), and capture without compute
//! ([`GeometryReplay`]). Each draw's vertices are compared with the primitives Direct3D assembles of it.

use super::lines::{Four, SLOTS_AFTER, Screen, TRIANGLES, Vertex, rectangle, vertices};
use super::*;
use crate::{Converted, Source, convert};
use alloc::boxed::Box;
use wcontainers_gpu::caps::{Caps, Features};
use wcontainers_gpu::draw::{DrawCall, DrawRange, IndexBinding, VertexBinding, Viewport};
use wcontainers_gpu::error::DeviceStatus;
use wcontainers_gpu::helpers::Making;
use wcontainers_gpu::reflect::{LinkedValues, VariantFlags};
use wcontainers_gpu::resource::{
    BufferDesc, BufferRange, BufferUsage, MapIntent, ReadSource, WriteMode,
};
use wcontainers_gpu::shader::{Program, ShaderModule, ShaderStage};
use wcontainers_gpu::slow::{SLOW_PATHS, SlowPath};
use wcontainers_gpu::state::{IndexFormat, Topology, VertexLayoutDesc};
use wcontainers_gpu::{Gpu, Object, StandaloneGpu};
use wcontainers_gpu_recording::{Recorder, RecorderConfig};
use wcontainers_gpu_trace::{Traced, TracedConfig};

type Device = Traced<Recorder>;

/// A device with `change` made to what the recording back end declares.
fn device(change: impl FnOnce(&mut Caps)) -> Device {
    let make = |caps| {
        let inner = RecorderConfig { caps };
        <Device as StandaloneGpu>::new(TracedConfig { inner, file: None }).expect("a device")
    };
    let mut caps = make(None).caps().clone();
    change(&mut caps);
    make(Some(caps))
}

/// Which of the helper's routes a draw takes.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Route {
    Compute,
    /// Without what WebGL 2 lacks, its clip depth from zero or not.
    Capture {
        clip_zero_one: bool,
    },
}

const ROUTES: [Route; 3] = [
    Route::Compute,
    Route::Capture {
        clip_zero_one: true,
    },
    Route::Capture {
        clip_zero_one: false,
    },
];

impl Route {
    fn device(self) -> Device {
        device(|caps| {
            if let Route::Capture { clip_zero_one } = self {
                caps.features.remove(
                    Features::COMPUTE
                        | Features::FORMAT_REINTERPRET
                        | Features::TEXTURE_VIEWS
                        | Features::VERTEX_STORAGE_READ
                        | Features::FRAGMENT_STORAGE_WRITE,
                );
                if !clip_zero_one {
                    caps.features.remove(Features::CLIP_DEPTH_ZERO_ONE);
                    caps.features.insert(Features::CLIP_DEPTH_MINUS_ONE);
                }
            }
        })
    }

    /// The multiple of w a line's z is measured from for the near plane.
    fn near_w(self) -> f64 {
        match self {
            Route::Capture {
                clip_zero_one: false,
            } => 1.0,
            _ => 0.0,
        }
    }
}

/// What a draw goes through the helper for.
#[derive(Clone, Copy, Debug, PartialEq)]
enum For {
    /// Lines drawn as rectangles, antialiased or by the aliased rule.
    Lines { aliased: bool },
    /// Each vertex with its primitive's number.
    Numbers,
    /// The primitives its cull distances keep.
    Culls,
}

/// One draw: its places are vertices from `first`, or the indices from `first` of `index`.
#[derive(Clone, Debug)]
struct Draw {
    topology: InputTopology,
    first: u32,
    count: u32,
    first_instance: u32,
    instances: u32,
    index: Option<(IndexFormat, Vec<u32>, i32)>,
}

fn drawn(topology: InputTopology, first: u32, count: u32, instances: u32) -> Draw {
    Draw {
        topology,
        first,
        count,
        first_instance: 3,
        instances,
        index: None,
    }
}

impl Draw {
    /// Vertices per primitive, and whether they come from a strip.
    fn shape(&self) -> (u32, bool) {
        match self.topology {
            InputTopology::PointList => (1, false),
            InputTopology::LineList => (2, false),
            InputTopology::LineStrip => (2, true),
            InputTopology::TriangleList => (3, false),
            InputTopology::TriangleStrip => (3, true),
            other => panic!("{other:?}"),
        }
    }

    /// The vertex number of each primitive's vertices, in Direct3D's order, of one instance: the largest index of a
    /// strip's format starts another strip, and is a vertex of a list.
    fn primitives(&self) -> Vec<Vec<u32>> {
        let (vertices, strip) = self.shape();
        let places = self.first..self.first + self.count;
        let numbers: Vec<Option<u32>> = match &self.index {
            None => places.map(Some).collect(),
            Some((format, indices, base)) => {
                let restart = match format {
                    IndexFormat::U8 => 0xff,
                    IndexFormat::U16 => 0xffff,
                    IndexFormat::U32 => 0xffff_ffff,
                };
                let of = |p: u32| {
                    let index = indices[p as usize];
                    (!strip || index != restart).then(|| index.wrapping_add_signed(*base))
                };
                places.map(of).collect()
            }
        };
        let mut made = Vec::new();
        for run in numbers.split(Option::is_none) {
            let run: Vec<u32> = run.iter().flatten().copied().collect();
            if !strip {
                made.extend(run.chunks_exact(vertices as usize).map(<[u32]>::to_vec));
                continue;
            }
            let whole = (run.len() + 1).saturating_sub(vertices as usize);
            made.extend((0..whole as u32).map(|n| {
                let of = of_strip(n, vertices).into_iter();
                of.map(|k| run[k as usize]).collect()
            }));
        }
        made
    }
}

/// The locations its values are at, and its cull distances.
const LOCATIONS: [u32; 3] = [0, 3, 5];
const CULLS: u32 = 5;
/// What an instance adds to two of a vertex's values.
const INSTANCE_STEP: f64 = 64.0;

/// Vertex `number` of instance `instance` as [`vertex_program`] gives it.
fn seen(number: u32, instance: u32) -> Vertex {
    let all = vertices();
    let mut v = all[number as usize % all.len()];
    for slot in &mut v.slots[1..3] {
        *slot = slot.map(|c| c + INSTANCE_STEP * f64::from(instance));
    }
    v
}

/// Cull distance `k` of vertex `number`.
fn cull_distance(number: u32, k: u32) -> f32 {
    if (number * 5 + k * 7) % 11 < 5 {
        -1.0
    } else {
        0.0
    }
}

/// A vertex program giving vertex number `i` the position and the values [`seen`] says, its outputs declared in no
/// order, two clip distances among them, and where `culls` the [`CULLS`] cull distances [`cull_distance`] says.
fn vertex_program(culls: bool) -> Converted {
    let all = vertices();
    let four = |v: Four| format!("vec4<f32>({:?}, {:?}, {:?}, {:?})", v[0], v[1], v[2], v[3]);
    let table: Vec<String> = all
        .iter()
        .flat_map(|v| core::iter::once(v.position).chain(v.slots))
        .map(four)
        .collect();
    let [a, b, c] = LOCATIONS;
    let (declared, given) = match culls {
        true => (
            format!("@builtin(clip_distances) culls: array<f32, {CULLS}>,"),
            format!(
                "for (var k = 0u; k < {CULLS}u; k++) {{
                     o.culls[k] = select(0.0, -1.0, (i * 5u + k * 7u) % 11u < 5u);
                 }}"
            ),
        ),
        false => Default::default(),
    };
    let text = format!(
        "enable clip_distances;
         struct Out {{
             @location({c}) @interpolate(flat) c: vec4<f32>,
             @builtin(position) p: vec4<f32>,
             {declared}
             @location({a}) a: vec4<f32>,
             @builtin(clip_distances) d: array<f32, 2>,
             @location({b}) @interpolate(linear) b: vec4<f32>,
         }}
         @vertex fn {}(@builtin(instance_index) n: u32, @builtin(vertex_index) i: u32) -> Out {{
             var table = array<vec4<f32>, {}>({});
             let at = i % {}u * {}u;
             let step = vec4<f32>({INSTANCE_STEP:?} * f32(n));
             var o: Out;
             o.p = table[at];
             o.a = table[at + 1u];
             o.b = table[at + 2u] + step;
             o.c = table[at + 3u] + step;
             o.d[0] = table[at + 4u].x;
             o.d[1] = table[at + 4u].y;
             {given}
             return o;
         }}",
        crate::ENTRY_POINT,
        table.len(),
        table.join(", "),
        all.len(),
        1 + SLOTS_AFTER,
    );
    given_as(&text)
}

/// `text`'s vertex program as a converted one that reflects no values.
pub(super) fn given_as(text: &str) -> Converted {
    let mut made = file("tests/linux/vs_clip_one.dxil", &VariantKey::default());
    let mut module = naga::front::wgsl::parse_str(text).unwrap_or_else(|e| panic!("{e}: {text}"));
    // WGSL has no cull distances: a member named so is declared as clip distances.
    let types: Vec<(Handle<Type>, Type)> =
        module.types.iter().map(|(h, t)| (h, t.clone())).collect();
    for (h, mut t) in types {
        let TypeInner::Struct { members, .. } = &mut t.inner else {
            continue;
        };
        let mut named = members
            .iter_mut()
            .filter(|m| m.name.as_deref() == Some("culls"));
        if let Some(m) = named.next() {
            m.binding = Some(Binding::BuiltIn(BuiltIn::CullDistance));
            module.types.replace(h, t);
        }
    }
    made.modules[0].info = crate::validate(&module).expect("validates");
    made.modules[0].module = module;
    made.reflection.outputs.clear();
    made
}

/// The program in `path` of this crate converted with `key`.
fn file(path: &str, key: &VariantKey) -> Converted {
    let from = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(path);
    let bytes = std::fs::read(&from).unwrap_or_else(|e| panic!("{path}: {e}"));
    let source = match path.ends_with(".dxil") {
        true => Source::Dxil(&bytes),
        false => Source::Dxbc(&bytes),
    };
    convert(source, key, None).unwrap_or_else(|e| panic!("{path}: {e}"))
}

/// The pixel program's key, as a front makes it for `what`.
fn pixel_key(what: For) -> VariantKey {
    let own = match what {
        For::Lines { aliased: false } => VariantFlags::LINE_COVERAGE,
        For::Lines { aliased: true } => VariantFlags::LINE_DIAMOND,
        For::Numbers => VariantFlags::PRIMITIVE_ID_FROM_STAGE,
        For::Culls => VariantFlags::empty(),
    };
    VariantKey {
        flags: own | VariantFlags::CLIP_DISTANCE,
        linked: LinkedValues {
            location: 6,
            clip_distances: 2,
        },
        ..Default::default()
    }
}

/// The viewport of the lines' draws: 128 by 64 pixels, its corner at (8, 4).
fn viewport() -> Viewport {
    let [x, y, width, height] = [8.0f32, 4.0, 128.0, 64.0].map(f32::to_bits);
    Viewport {
        x,
        y,
        width,
        height,
        min_depth: 0,
        max_depth: 1.0f32.to_bits(),
    }
}

fn screen(aliased: bool) -> Screen {
    // An antialiased line is one pixel wide and its coverage taken over a pixel's box: half of both past its axis
    // and half the box past its ends. By the aliased rule, a pixel and a half every way.
    let (across, along) = if aliased { (1.5, 1.5) } else { (1.0, 0.5) };
    Screen {
        half_size: [64.0, 32.0],
        // An antialiased line's place on the screen is not asked for.
        origin: [8.0, 4.0],
        across,
        along,
    }
}

/// The helper made for a route.
enum Made {
    Compute(Box<Stages<Device>>),
    Capture(Box<GeometryReplay<Device>>),
}

impl Made {
    fn new(b: &mut Device, route: Route, what: For) -> Made {
        let vs = vertex_program(what == For::Culls);
        let pixel = pixel_key(what);
        match (route, what) {
            (Route::Compute, For::Lines { .. }) => Made::Compute(Box::new(
                Stages::antialiased_lines(b, &vs, &pixel).expect("made"),
            )),
            (Route::Compute, For::Numbers) => Made::Compute(Box::new(
                Stages::primitive_numbered(b, &vs, &pixel).expect("made"),
            )),
            (Route::Compute, For::Culls) => {
                Made::Compute(Box::new(Stages::culled(b, &vs, None).expect("made")))
            }
            (_, For::Lines { .. }) => {
                let made = GeometryReplay::antialiased_lines(b, &vs, &pixel);
                Made::Capture(Box::new(made.expect("made")))
            }
            (_, For::Numbers) => {
                let made = GeometryReplay::primitive_numbered(b, &vs, &pixel);
                Made::Capture(Box::new(made.expect("made")))
            }
            (_, For::Culls) => {
                Made::Capture(Box::new(GeometryReplay::culled(b, &vs).expect("made")))
            }
        }
    }

    fn layout(&self) -> VertexLayoutDesc {
        match self {
            Made::Compute(m) => m.vertex_layout().expect("a layout"),
            Made::Capture(m) => m.vertex_layout(),
        }
    }

    fn destroy(self, b: &mut Device) {
        match self {
            Made::Compute(m) => m.destroy(b),
            Made::Capture(m) => m.destroy(b),
        }
    }

    /// Runs `draw`, with a viewport where it is `given`: what the front draws after it. A draw without indices has an
    /// index buffer bound beside it, which it does not read.
    fn run(
        &mut self,
        b: &mut Device,
        draw: &Draw,
        given: Option<&Viewport>,
    ) -> core::result::Result<Option<FinalDraw<Device>>, StageError> {
        let mut own = Vec::new();
        let unread = (IndexFormat::U16, alloc::vec![7, 0xffff, 5, 5], 0);
        let (format, indices, _) = draw.index.as_ref().unwrap_or(&unread);
        let (buffer, size, offset, format) = {
            // From an offset inside a word past what a binding is aligned to.
            let size = match format {
                IndexFormat::U8 => 1,
                IndexFormat::U16 => 2,
                IndexFormat::U32 => 4,
            };
            let offset = 256 + if size == 4 { 4 } else { 3 * size };
            let mut bytes = alloc::vec![0xee; offset];
            for index in indices {
                bytes.extend_from_slice(&index.to_le_bytes()[..size]);
            }
            bytes.resize(bytes.len().next_multiple_of(4), 0xee);
            let usage = match self {
                Made::Compute(_) => BufferUsage::STORAGE,
                Made::Capture(_) => BufferUsage::COPY_SRC,
            };
            let buffer = b.create_buffer(&BufferDesc {
                size: bytes.len() as u64,
                usage: BufferUsage::INDEX | BufferUsage::COPY_DST | usage,
                intent: MapIntent::Rarely,
            });
            let buffer = buffer.expect("a buffer");
            b.write_buffer(&buffer, 0, &bytes, WriteMode::Ordered);
            own.push(Object::Buffer(buffer));
            (buffer, bytes.len() as u64, offset as u64, *format)
        };
        let range = match &draw.index {
            Some((_, _, base_vertex)) => DrawRange::Indexed {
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
        let ran = match self {
            Made::Compute(m) => {
                let call = StageDraw {
                    vertex_sets: [None; 4],
                    geometry_sets: [None; 4],
                    index: Some(StageIndex {
                        buffer: &buffer,
                        size,
                        offset,
                        format,
                    }),
                    topology: draw.topology,
                    range,
                    stream_output: None,
                };
                match given {
                    Some(v) => m.run_lines(b, &call, v),
                    None => m.run(b, &call),
                }
            }
            Made::Capture(m) => {
                let vertex_layout = b.create_vertex_layout(&VertexLayoutDesc {
                    streams: [None; wcontainers_gpu::MAX_VERTEX_STREAMS],
                    attributes: [None; wcontainers_gpu::MAX_VERTEX_STREAMS],
                });
                let vertex_layout = vertex_layout.expect("a layout");
                own.push(Object::VertexLayout(vertex_layout));
                let call = ReplayDraw {
                    vertex_sets: [None; 4],
                    vertex_layout: &vertex_layout,
                    vertex_buffers: &[],
                    index: Some(IndexBinding {
                        buffer: &buffer,
                        offset,
                        format,
                    }),
                    immediates: &[],
                    geometry_sets: [None; 4],
                    topology: draw.topology,
                    range,
                    stream_output: None,
                };
                match given {
                    Some(v) => m.run_lines(b, call, v),
                    None => m.run(b, call),
                }
            }
        };
        for object in own {
            b.destroy(object);
        }
        ran
    }
}

/// The records of the vertices `last` draws through `layout`, in the order the draw takes them: each of its
/// attributes captured as it is read.
fn read(b: &mut Device, last: &FinalDraw<Device>, layout: &VertexLayoutDesc) -> Vec<Vec<[u32; 4]>> {
    let slots = layout.attributes.iter().flatten().count();
    let each = |of: &dyn Fn(usize) -> String| (0..slots).map(of).collect::<Vec<_>>();
    let text = format!(
        "struct Out {{ @builtin(position) p: vec4<f32>, {} }}
         @vertex fn probe({}) -> Out {{ return Out(vec4<f32>(0.0), {}); }}",
        each(&|i| format!("@location({i}) @interpolate(flat) s{i}: vec4<u32>")).join(", "),
        each(&|i| format!("@location({i}) s{i}: vec4<u32>")).join(", "),
        each(&|i| format!("s{i}")).join(", "),
    );
    let module = ShaderModule::from_wgsl(&text, "probe", ShaderStage::Vertex).expect("a program");
    let shader = b.create_shader(&module).expect("a shader");
    let program = b.create_program(&Program::Render {
        vertex: &shader,
        fragment: None,
    });
    let program = program.expect("a program");
    let mut making = Making::new(b);
    let states = super::super::replay::capture_states(&mut making).expect("the states");
    making.keep();
    let vertex_layout = b.create_vertex_layout(layout).expect("a layout");
    let size = u64::from(last.count) * slots as u64 * 16;
    let target = b.create_buffer(&BufferDesc {
        size,
        usage: BufferUsage::CAPTURE | BufferUsage::COPY_SRC,
        intent: MapIntent::Rarely,
    });
    let target = target.expect("a buffer");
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
    b.capture_vertices(
        &DrawCall {
            program: &program,
            blend: &states.blend,
            depth_stencil: &states.depth_stencil,
            raster: &states.raster,
            vertex_layout: &vertex_layout,
            bindings: [None; 4],
            vertex_buffers: &[Some(VertexBinding {
                buffer: &last.buffer,
                offset: 0,
            })],
            index: last.index_offset.map(|offset| IndexBinding {
                buffer: &last.buffer,
                offset,
                format: IndexFormat::U32,
            }),
            topology: last.topology,
            restart: false,
            viewports: &[viewport()],
            scissors: &[],
            blend_constant: Default::default(),
            stencil_reference: Default::default(),
            immediates: &[],
            range,
        },
        &[BufferRange {
            buffer: &target,
            offset: 0,
            size,
        }],
        false,
    )
    .expect("captured");
    let mut bytes = alloc::vec![0; size as usize];
    let source = ReadSource::Buffer {
        buffer: &target,
        offset: 0,
        size,
    };
    b.read_back_now(&source, &mut bytes).expect("read back");
    for object in [
        Object::Shader(shader),
        Object::Program(program),
        Object::Blend(states.blend),
        Object::DepthStencil(states.depth_stencil),
        Object::Raster(states.raster),
        Object::VertexLayout(vertex_layout),
        Object::Buffer(target),
    ] {
        b.destroy(object);
    }
    let words = bytes
        .as_chunks::<4>()
        .0
        .iter()
        .map(|w| u32::from_le_bytes(*w));
    let words: Vec<u32> = words.collect();
    let records = words.chunks_exact(4 * slots);
    records.map(|r| r.as_chunks::<4>().0.to_vec()).collect()
}

/// The empty record's position, which no clip volume holds.
const OUTSIDE: [u32; 4] = [0, 0, 0, OUTSIDE_W.to_bits()];

/// What `draw` leaves to draw is what Direct3D draws of it.
fn compare(route: Route, what: For, draw: &Draw, last: &FinalDraw<Device>, got: &[Vec<[u32; 4]>]) {
    let named = format!("{route:?} {what:?} {draw:?}");
    let (vertices, _) = draw.shape();
    let lines = matches!(what, For::Lines { .. });
    let (per, topology) = match (lines, vertices) {
        (true, _) => (6, Topology::TriangleList),
        (false, 1) => (1, Topology::PointList),
        (false, 2) => (2, Topology::LineList),
        (false, _) => (3, Topology::TriangleList),
    };
    assert_eq!(last.topology, topology, "{named}");
    let primitives = draw.primitives();
    let count = primitives.len() as u32 * draw.instances * per;
    assert_eq!(last.count, count, "{named}");
    assert_eq!(got.len(), last.count as usize, "{named}");
    // Primitives of the empty record alone draw nothing.
    let mut drawn = got.chunks_exact(per as usize).filter(|p| {
        let empty = p.iter().all(|r| r[0] == OUTSIDE);
        if empty && !lines {
            // Its other slots hold nothing, but the number's.
            let own = r_slots(what);
            assert!(p.iter().all(|r| r[1..own].iter().all(|s| *s == [0; 4])));
        }
        !empty
    });
    for instance in draw.first_instance..draw.first_instance + draw.instances {
        for (number, primitive) in primitives.iter().enumerate() {
            let what_is = format!("{named}: primitive {number} of instance {instance}");
            let below = |k| primitive.iter().all(|&v| cull_distance(v, k) < 0.0);
            if what == For::Culls && (0..CULLS).any(below) {
                continue;
            }
            let records = drawn
                .next()
                .unwrap_or_else(|| panic!("{what_is} is not drawn"));
            let seen: Vec<Vertex> = primitive.iter().map(|&v| seen(v, instance)).collect();
            if let For::Lines { aliased } = what {
                let on = screen(aliased);
                let want = rectangle(&seen[0], &seen[1], route.near_w(), aliased, &on);
                for (record, k) in records.iter().zip(TRIANGLES) {
                    lines::check(record, &want, k as usize, records[0][0], &on, &what_is);
                }
                continue;
            }
            for (record, v) in records.iter().zip(&seen) {
                let mut want = v.words();
                if what == For::Numbers {
                    want.push([number as u32, 0, 0, 0]);
                }
                assert_eq!(*record, want, "{what_is}");
            }
        }
    }
    assert!(drawn.next().is_none(), "{named}: more than it makes");
}

/// The slots of a record that hold its vertex's position and values.
fn r_slots(what: For) -> usize {
    assert!(!matches!(what, For::Lines { .. }));
    1 + SLOTS_AFTER
}

/// Draws of every shape: from a first vertex and a first instance, of more primitives than a workgroup takes, listed
/// by indices of each size from inside a word, with restarts, past sixteen bits, and the largest index in a list.
fn draws(what: For) -> Vec<Draw> {
    use InputTopology as T;
    let topologies: &[InputTopology] = match what {
        For::Lines { .. } => &[T::LineList, T::LineStrip],
        _ => &[
            T::PointList,
            T::LineList,
            T::LineStrip,
            T::TriangleList,
            T::TriangleStrip,
        ],
    };
    let mut all = Vec::new();
    for &topology in topologies {
        all.push(drawn(topology, 2, 34, 2));
        let scattered = |n: u32, cuts: &[u32], restart, past| {
            (0..n)
                .map(|i| match cuts.contains(&i) {
                    true => restart,
                    false => past + (i * 7 + 3) % 40,
                })
                .collect::<Vec<u32>>()
        };
        let cut: &[u32] = match topology {
            T::LineStrip | T::TriangleStrip => &[1, 7, 8, 14],
            _ => &[],
        };
        all.push(Draw {
            index: Some((IndexFormat::U16, scattered(21, cut, 0xffff, 9), -4)),
            ..drawn(topology, 3, 17, 2)
        });
        all.push(Draw {
            index: Some((
                IndexFormat::U32,
                scattered(16, cut, u32::MAX, 70_000),
                -69_998,
            )),
            ..drawn(topology, 1, 15, 1)
        });
    }
    // The largest index is a vertex of a list like any other.
    let (topology, count) = match what {
        For::Lines { .. } => (T::LineList, 6),
        _ => (T::TriangleList, 6),
    };
    all.push(Draw {
        index: Some((
            IndexFormat::U16,
            alloc::vec![4, 0xffff, 9, 11, 0xffff, 6],
            2,
        )),
        ..drawn(topology, 0, count, 1)
    });
    all
}

/// Each draw through one helper, on either route, leaves what Direct3D draws of it, takes the route's slow path
/// alone, runs no more workgroups than it has work for, breaks no rule, and leaves no object once the helper is
/// destroyed.
#[test]
fn every_draw_of_a_route_draws_what_direct3d_assembles() {
    for route in ROUTES {
        for what in [
            For::Lines { aliased: false },
            For::Lines { aliased: true },
            For::Numbers,
            For::Culls,
        ] {
            let mut b = route.device();
            let before = b.held();
            let mut made = Made::new(&mut b, route, what);
            let given = viewport();
            let given = matches!(what, For::Lines { .. }).then_some(&given);
            for draw in draws(what) {
                // The program listing an indexed strip shares memory in its workgroup, which this back end does not
                // run: tests/stage_routes.rs draws them on a WebGPU device.
                let (_, strip) = draw.shape();
                if route == Route::Compute && strip && draw.index.is_some() {
                    continue;
                }
                let ran = b.workgroups();
                let last = made
                    .run(&mut b, &draw, given)
                    .expect("run")
                    .expect("a draw");
                let ran = b.workgroups() - ran;
                let layout = made.layout();
                let got = read(&mut b, &last, &layout);
                compare(route, what, &draw, &last, &got);
                let of = |units: u32| u64::from(units.div_ceil(64));
                let units = draw.primitives().len() as u32 * draw.instances;
                let want = match route {
                    Route::Compute => of(draw.count) * u64::from(draw.instances) + of(units),
                    Route::Capture { .. } => 0,
                };
                assert_eq!(ran, want, "{route:?} {what:?} {draw:?}: workgroups");
            }
            let counts = b.slow_paths().counts;
            // The vertices read back here wait too.
            let taken = SLOW_PATHS
                .into_iter()
                .filter(|&p| counts[p as usize] > 0 && p != SlowPath::ReadBackWait);
            let own = match what {
                For::Lines { aliased: false } => SlowPath::AntialiasedLinesAsQuads,
                For::Lines { aliased: true } => SlowPath::AliasedLinesAsQuads,
                For::Numbers => SlowPath::PrimitiveIdAsGeometry,
                For::Culls => SlowPath::CullDistanceAsGeometry,
            };
            assert_eq!(taken.collect::<Vec<_>>(), [own], "{route:?} {what:?}");
            made.destroy(&mut b);
            assert_eq!(b.held(), before, "{route:?} {what:?}: objects left");
            assert_eq!(b.inner().violations(), [""; 0], "{route:?} {what:?}");
            assert_eq!(b.status(), DeviceStatus::Ok);
        }
    }
}

/// A geometry shader with one cull distance drops each point where it is below zero and lists the others, whatever a run of
/// it makes, one run or more than a workgroup's: its records hold the point's position and number.
#[test]
fn one_cull_distance_drops_the_points_below_zero() {
    use crate::ir::{Basic, Ty, builtin, primitive, scalar};
    use crate::lower::geometry::{Geometry, GeometryPass, GeometryValue, Side};
    use wcontainers_gpu::reflect::{Reflection, SourceStage};
    let vs = given_as(
        "@vertex fn main(@builtin(vertex_index) i: u32, @builtin(instance_index) n: u32) -> @builtin(position) vec4<f32> {
             return vec4<f32>(f32(i), f32(n), 0.5, 1.0);
         }",
    );
    let text = "
        var<private> place: array<vec4<f32>, 1>;
        var<private> number: u32;
        var<private> placed: vec4<f32>;
        var<private> numbered: vec2<u32>;
        var<private> culls: array<f32, 1>;
        fn emit() {}
        fn cut() {}
        fn main() {
            for (var k = 0u; k < 2u; k++) {
                placed = place[0];
                numbered = vec2<u32>(number, k);
                culls[0] = select(0.0, -0.5, (number + k) % 3u == 0u);
                emit();
            }
        }";
    let m = naga::front::wgsl::parse_str(text).expect("parses");
    let variable = |name: &str| {
        let mut all = m.global_variables.iter();
        let found = all.find(|(_, g)| g.name.as_deref() == Some(name));
        found.expect("a variable").0
    };
    let function = |name: &str| {
        let mut all = m.functions.iter();
        let found = all.find(|(_, f)| f.name.as_deref() == Some(name));
        found.expect("a function").0
    };
    let basic = |scalar, size, dims: &[u32]| Ty {
        dims: dims.to_vec(),
        members: alloc::vec![Basic { scalar, size }],
    };
    let value = |name, side, location: Option<u32>, builtin, ty| GeometryValue {
        var: variable(name),
        side,
        location: location.map(|l| (l, 0)),
        builtin,
        stream: 0,
        ty,
    };
    let (four, one) = (basic(scalar::F32, 4, &[]), basic(scalar::U32, 1, &[]));
    let position = Some(builtin::POSITION);
    let values = [
        value(
            "place",
            Side::Input,
            None,
            position,
            basic(scalar::F32, 4, &[1]),
        ),
        value(
            "number",
            Side::Input,
            None,
            Some(builtin::PRIMITIVE_ID),
            one,
        ),
        value("placed", Side::Output, None, position, four),
        value(
            "culls",
            Side::Output,
            None,
            Some(builtin::CULL_DISTANCE),
            basic(scalar::F32, 1, &[1]),
        ),
        value(
            "numbered",
            Side::Output,
            Some(0),
            None,
            basic(scalar::U32, 2, &[]),
        ),
    ];
    let (main, emit, cut) = (function("main"), function("emit"), function("cut"));
    let points = primitive::POINTS;
    let mut geometry = Geometry::declared(points, points, 2, 1, 1).expect("declared");
    geometry.emit = alloc::vec![emit];
    geometry.cut = Some(cut);
    let plain = VariantKey::default();
    let mut m = m.clone();
    let mut pass = GeometryPass {
        module: &mut m,
        variant: &plain,
        geometry: &mut geometry,
        values: &values,
        reflected: Vec::new(),
    };
    pass.functions().expect("made");
    let extras = pass.entry_point(main).expect("made");
    let placed = crate::dxil::staged::place(pass.reflected, |_| 0, [&[], &[]]);
    let [inputs, outputs] = placed;
    let reflection = Reflection {
        stage: SourceStage::Geometry,
        inputs,
        outputs,
        bindings: Vec::new(),
        extras,
        ..vs.reflection.clone()
    };
    let compute = ShaderStage::Compute;
    let gs = crate::finished(m, reflection, compute, &plain, [3; 32]).expect("made");
    for (count, instances) in [(5, 1), (70, 1), (40, 3)] {
        let mut b = Route::Compute.device();
        let mut stages = Stages::new(&mut b, &vs, Some(&gs), None).expect("made");
        let call = StageDraw {
            vertex_sets: [None; 4],
            geometry_sets: [None; 4],
            index: None,
            topology: InputTopology::PointList,
            range: DrawRange::Vertices {
                first: 0,
                count,
                first_instance: 0,
                instances,
            },
            stream_output: None,
        };
        let last = stages.run(&mut b, &call);
        assert_eq!(b.inner().violations(), [""; 0]);
        let last = last.expect("run").expect("a draw");
        // The vertices, the runs, and the runs' primitives: 64 a workgroup, an instance a row, the last pass one row.
        let of = |units: u32| u64::from(units.div_ceil(64));
        let rows = 2 * of(count) * u64::from(instances);
        assert_eq!(b.workgroups(), rows + of(count * instances));
        let paths = b.slow_paths().counts;
        assert_eq!(paths[SlowPath::CullDistanceAsGeometry as usize], 1);
        let layout = stages.vertex_layout().expect("a layout");
        let got = read(&mut b, &last, &layout);
        let mut want = Vec::new();
        for n in 0..instances {
            for i in 0..count {
                for k in (0..2).filter(|k| (i + k) % 3 != 0) {
                    let place = [i as f32, n as f32, 0.5, 1.0].map(f32::to_bits);
                    want.push([place, [i, k, 0, 0]]);
                }
            }
        }
        let got: Vec<_> = got
            .iter()
            .filter(|r| r[0] != OUTSIDE)
            .map(|r| [r[0], r[1]])
            .collect();
        assert_eq!(got, want, "{count} points, {instances} instances");
        stages.destroy(&mut b);
        assert_eq!(b.inner().violations(), [""; 0]);
    }
}

/// A captured draw's program is given the draw's immediates, every byte of them: a back end that takes seven refuses
/// eight, and one that takes eight draws.
#[test]
fn a_captured_draw_hands_on_its_immediates() {
    for (limit, drawn) in [(7, false), (8, true)] {
        let mut b = device(|caps| caps.limits.immediate_bytes = limit);
        let mut made = GeometryReplay::culled(&mut b, &vertex_program(true)).expect("made");
        let vertex_layout = b.create_vertex_layout(&VertexLayoutDesc {
            streams: [None; wcontainers_gpu::MAX_VERTEX_STREAMS],
            attributes: [None; wcontainers_gpu::MAX_VERTEX_STREAMS],
        });
        let vertex_layout = vertex_layout.expect("a layout");
        let ran = made.run(
            &mut b,
            ReplayDraw {
                vertex_sets: [None; 4],
                vertex_layout: &vertex_layout,
                vertex_buffers: &[],
                index: None,
                immediates: &[1, 2, 3, 4, 5, 6, 7, 8],
                geometry_sets: [None; 4],
                topology: InputTopology::PointList,
                range: DrawRange::Vertices {
                    first: 0,
                    count: 1,
                    first_instance: 0,
                    instances: 1,
                },
                stream_output: None,
            },
        );
        assert_eq!(ran.is_ok(), drawn, "{limit}");
    }
}

/// A helper made for lines drawn smoothly alone draws them so, by every route: one made for anything else is refused. None of
/// them selects a layer or a viewport, which a geometry program alone names.
#[test]
fn smooth_lines_are_of_a_helper_made_for_them() {
    for route in ROUTES {
        for (what, smooth) in [
            (For::Lines { aliased: false }, true),
            (For::Lines { aliased: true }, false),
            (For::Numbers, false),
            (For::Culls, false),
        ] {
            let mut b = route.device();
            let vertex_layout = b.create_vertex_layout(&VertexLayoutDesc {
                streams: [None; wcontainers_gpu::MAX_VERTEX_STREAMS],
                attributes: [None; wcontainers_gpu::MAX_VERTEX_STREAMS],
            });
            let vertex_layout = &vertex_layout.expect("a layout");
            let mut made = Made::new(&mut b, route, what);
            let (topology, size) = (InputTopology::LineList, [128.0, 64.0]);
            let range = DrawRange::Vertices {
                first: 0,
                count: 2,
                first_instance: 0,
                instances: 1,
            };
            let (selects, ran) = match &mut made {
                Made::Compute(m) => {
                    let call = StageDraw {
                        vertex_sets: [None; 4],
                        geometry_sets: [None; 4],
                        index: None,
                        topology,
                        range,
                        stream_output: None,
                    };
                    (m.selects(), m.run_antialiased_lines(&mut b, &call, size))
                }
                Made::Capture(m) => {
                    let call = ReplayDraw {
                        vertex_sets: [None; 4],
                        vertex_layout,
                        vertex_buffers: &[],
                        index: None,
                        immediates: &[],
                        geometry_sets: [None; 4],
                        topology,
                        range,
                        stream_output: None,
                    };
                    (m.selects(), m.run_antialiased_lines(&mut b, call, size))
                }
            };
            assert!(!selects, "{route:?} {what:?}");
            let refused = ConvertError::Malformed(crate::stage::helper::LINE_ORIGIN.into());
            match ran {
                Ok(last) => assert!(smooth && last.is_some(), "{route:?} {what:?}"),
                Err(e) => assert_eq!((e, smooth), (refused.into(), false), "{route:?} {what:?}"),
            }
        }
    }
}

/// Stream output from a vertex stage run as compute is of the values its records hold first: a program reflecting a value
/// they do not hold is refused, on the cull route and on the storage route.
#[test]
fn stream_output_is_of_the_values_the_records_hold() {
    use crate::stage::helper::StreamOutputEntry;
    let stores = given_as(
        "@group(0) @binding(0) var<storage, read_write> kept: array<u32>;
         struct Out { @builtin(position) p: vec4<f32>, @location(0) a: vec4<f32> }
         @vertex fn main(@builtin(vertex_index) i: u32) -> Out {
             kept[i] = i;
             return Out(vec4<f32>(0.0), vec4<f32>(1.0));
         }",
    );
    let from = file("tests/own/vs_clip.dxbc", &VariantKey::default());
    let mut values = from.reflection.outputs.iter();
    let value = values.find(|v| v.system.is_none()).expect("a value");
    let streamed = StreamOutput {
        entries: alloc::vec![StreamOutputEntry {
            stream: 0,
            semantic: Some(value.semantic.clone()),
            semantic_index: value.semantic_index,
            start_component: 0,
            component_count: 1,
            slot: 0,
        }],
        strides: [4, 0, 0, 0],
    };
    let made = |culls: bool, location| {
        let mut b = device(|caps| caps.limits.compute_workgroup_storage = 1 << 14);
        let mut vs = if culls {
            vertex_program(true)
        } else {
            stores.clone()
        };
        let mut value = value.clone();
        value.location = location;
        vs.reflection.outputs.push(value);
        match culls {
            true => Stages::culled(&mut b, &vs, Some(&streamed)),
            false => Stages::stored(&mut b, &vs, Some(&streamed)),
        }
        .map(|_| ())
    };
    for culls in [true, false] {
        assert_eq!(made(culls, 0), Ok(()), "{culls}");
        let refused = StageError::Unsupported("CullDistanceStreamLocations");
        assert_eq!(made(culls, 30), Err(refused), "{culls}");
    }
}

/// A draw whose arguments are in a buffer is refused on both routes, which place their records by its counts.
#[test]
fn a_draw_of_unknown_counts_is_refused() {
    for route in ROUTES {
        let mut b = route.device();
        let mut made = Made::new(&mut b, route, For::Culls);
        let buffer = b.create_buffer(&BufferDesc {
            size: 20,
            usage: BufferUsage::INDIRECT | BufferUsage::COPY_DST,
            intent: MapIntent::Rarely,
        });
        let args = &buffer.expect("a buffer");
        let vertex_layout = b.create_vertex_layout(&VertexLayoutDesc {
            streams: [None; wcontainers_gpu::MAX_VERTEX_STREAMS],
            attributes: [None; wcontainers_gpu::MAX_VERTEX_STREAMS],
        });
        let vertex_layout = &vertex_layout.expect("a layout");
        for indexed in [false, true] {
            let range = match indexed {
                false => DrawRange::Indirect { args, offset: 0 },
                true => DrawRange::IndexedIndirect { args, offset: 0 },
            };
            let topology = InputTopology::PointList;
            let ran = match &mut made {
                Made::Compute(m) => m.run(
                    &mut b,
                    &StageDraw {
                        vertex_sets: [None; 4],
                        geometry_sets: [None; 4],
                        index: None,
                        topology,
                        range,
                        stream_output: None,
                    },
                ),
                Made::Capture(m) => m.run(
                    &mut b,
                    ReplayDraw {
                        vertex_sets: [None; 4],
                        vertex_layout,
                        vertex_buffers: &[],
                        index: None,
                        immediates: &[],
                        geometry_sets: [None; 4],
                        topology,
                        range,
                        stream_output: None,
                    },
                ),
            };
            let refused = ran.err();
            assert_eq!(
                refused,
                Some(StageError::Unsupported("StageIndirect")),
                "{route:?}"
            );
        }
    }
}
