//! Each primitive's blend into a packed target reads what the one before it left rounded.
//!
//! A `b5g6r5unorm` target holds 5, 6 and 5 bits; a blend reading it must see those bits, so a draw
//! of several primitives is drawn primitive by primitive (`PackedTargetReadByBlend`). Every
//! primitive here covers the whole target and adds 0.7 of a step to each channel: rounded to the
//! format's bits after each, every primitive adds exactly one step, so a texel holds as many steps
//! as the draw has primitives. Added up unrounded, the same draw would hold fewer (0.7 to 0.75 of a
//! step a primitive). The count of primitives is stated from each draw's range by the primitive
//! rules of WebGPU's topologies: a list takes whole groups of 3 vertices, a strip one triangle per
//! vertex from its third, starting again after each restart index, all of it once per instance.
//!
//! Needs a GPU; `WEBGPU_API` as in unit_tests/scenes.rs.

use super::writes::device;
use super::{TARGET_SIDE, draw};

use wcontainers_gpu::{
    Gpu,
    draw::{ColorAttachment, DrawCall, DrawRange, IndexBinding, LoadOp, PassDesc, StoreOp},
    error::{DeviceStatus, LossReason},
    format::Format,
    resource::{BufferUsage, Extent, Origin, ReadSource, TextureRegion, TextureUsage},
    slow::SlowPath,
    state::{
        BlendComponent, BlendFactor, BlendOp, CullMode, FrontFace, IndexFormat, RasterDesc,
        Topology,
    },
};
use wcontainers_gpu_webgpu::WebGpu;

/// What each fragment adds, in steps of each channel's bits.
const STEP_PART: f32 = 0.7;

/// A triangle covering the target whatever vertex of it comes first: corner `vertex_index % 3`. Vertices below
/// `outside` all lie at one point beyond the target, so a triangle of them draws nothing.
fn program_text(outside: u32) -> String {
    let (five, six) = (STEP_PART / 31.0, STEP_PART / 63.0);
    format!(
        "
@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {{
    if i < {outside}u {{
        return vec4f(9.0, 9.0, 0.0, 1.0);
    }}
    let corner = i % 3u;
    let p = vec2f(f32((corner << 1u) & 2u), f32(corner & 2u));
    return vec4f(p * 4.0 - 1.0, 0.0, 1.0);
}}
@fragment fn ps() -> @location(0) vec4f {{
    return vec4f({five:.9}, {six:.9}, {five:.9}, 1.0);
}}
"
    )
}

/// Where a draw's indices come from: their format, the bytes before the first, and the indices.
struct Indices {
    format: IndexFormat,
    offset: u64,
    values: Vec<u32>,
}

/// The largest index of a format, which restarts a strip.
fn restart(format: IndexFormat) -> u32 {
    match format {
        IndexFormat::U16 => u32::from(u16::MAX),
        _ => u32::MAX,
    }
}

impl Indices {
    fn bytes(&self) -> Vec<u8> {
        let mut out = vec![0xab; self.offset as usize];
        for &v in &self.values {
            match self.format {
                IndexFormat::U16 => out.extend((v as u16).to_le_bytes()),
                _ => out.extend(v.to_le_bytes()),
            }
        }
        out.resize(out.len().next_multiple_of(4), 0);
        out
    }
}

/// How the draw is called, with its arguments as words where they come from a buffer.
enum Range {
    Direct(DrawRange<'static, WebGpu>),
    Indirect([u32; 4]),
    IndexedIndirect([u32; 5]),
}

/// One case: its name, topology, indices if any, range, and the primitives it draws.
struct Case {
    name: &'static str,
    topology: Topology,
    indices: Option<Indices>,
    range: Range,
    primitives: u32,
}

fn cases() -> Vec<Case> {
    let x16 = restart(IndexFormat::U16);
    let x32 = restart(IndexFormat::U32);
    let vertices = |first, count, first_instance, instances| {
        Range::Direct(DrawRange::Vertices {
            first,
            count,
            first_instance,
            instances,
        })
    };
    let indexed = |first, count, base_vertex, first_instance, instances| {
        Range::Direct(DrawRange::Indexed {
            first,
            count,
            base_vertex,
            first_instance,
            instances,
        })
    };
    vec![
        Case {
            name: "a list of 3 triangles from vertex 3, instances 1 and 2",
            topology: Topology::TriangleList,
            indices: None,
            range: vertices(3, 9, 1, 2),
            primitives: 6,
        },
        Case {
            name: "a list of 7 vertices: 2 whole triangles",
            topology: Topology::TriangleList,
            indices: None,
            range: vertices(0, 7, 0, 1),
            primitives: 2,
        },
        Case {
            name: "one triangle",
            topology: Topology::TriangleList,
            indices: None,
            range: vertices(0, 3, 0, 1),
            primitives: 1,
        },
        Case {
            name: "an indexed list from index 2, base vertex -3, 3 instances from 2",
            topology: Topology::TriangleList,
            indices: Some(Indices {
                format: IndexFormat::U32,
                offset: 8,
                values: vec![9, 9, 3, 4, 5, 6, 7, 8],
            }),
            range: indexed(2, 6, -3, 2, 3),
            primitives: 6,
        },
        Case {
            name: "a 16-bit strip restarting once, from index 2 at offset 4",
            topology: Topology::TriangleStrip,
            indices: Some(Indices {
                format: IndexFormat::U16,
                offset: 4,
                values: vec![x16, x16, 0, 1, 2, 3, x16, 4, 5, 6, 7, 8],
            }),
            range: indexed(2, 10, 0, 0, 1),
            primitives: 5,
        },
        Case {
            name: "a 32-bit strip restarting twice, the second in its last index",
            topology: Topology::TriangleStrip,
            indices: Some(Indices {
                format: IndexFormat::U32,
                offset: 4,
                values: vec![0, 1, 2, x32, 3, 4, 5, 6, x32],
            }),
            range: indexed(0, 9, 0, 0, 2),
            primitives: 6,
        },
        Case {
            name: "a 16-bit strip from the buffer's start restarting once",
            topology: Topology::TriangleStrip,
            indices: Some(Indices {
                format: IndexFormat::U16,
                offset: 0,
                values: vec![0, 1, 2, x16, 3, 4, 5],
            }),
            range: indexed(0, 7, 0, 0, 1),
            primitives: 2,
        },
        Case {
            name: "a 16-bit strip whose restart ends it: 1 triangle",
            topology: Topology::TriangleStrip,
            indices: Some(Indices {
                format: IndexFormat::U16,
                offset: 0,
                values: vec![0, 1, 2, x16],
            }),
            range: indexed(0, 4, 0, 0, 1),
            primitives: 1,
        },
        Case {
            name: "a 16-bit strip of 6 indices whose values are past 255",
            topology: Topology::TriangleStrip,
            indices: Some(Indices {
                format: IndexFormat::U16,
                offset: 2,
                values: vec![300, 301, 302, 303, 304, 305],
            }),
            range: indexed(0, 6, 0, 0, 1),
            primitives: 4,
        },
        Case {
            name: "a strip of 5 vertices",
            topology: Topology::TriangleStrip,
            indices: None,
            range: vertices(1, 5, 0, 1),
            primitives: 3,
        },
        // Each beside indices that would restart the strip were they its own.
        Case {
            name: "a strip of 5 vertices beside indices",
            topology: Topology::TriangleStrip,
            indices: Some(Indices {
                format: IndexFormat::U16,
                offset: 0,
                values: vec![0, 1, 2, x16, 3, 4, 5],
            }),
            range: vertices(1, 5, 0, 1),
            primitives: 3,
        },
        Case {
            name: "indirect: a strip of 5 vertices beside indices",
            topology: Topology::TriangleStrip,
            indices: Some(Indices {
                format: IndexFormat::U32,
                offset: 0,
                values: vec![0, 1, 2, x32, 3, 4],
            }),
            range: Range::Indirect([5, 1, 0, 0]),
            primitives: 3,
        },
        Case {
            name: "indirect: 6 vertices from 0, 2 instances from 1",
            topology: Topology::TriangleList,
            indices: None,
            range: Range::Indirect([6, 2, 0, 1]),
            primitives: 4,
        },
        Case {
            name: "indexed indirect: 6 indices from 1, base vertex 3",
            topology: Topology::TriangleList,
            indices: Some(Indices {
                format: IndexFormat::U32,
                offset: 0,
                values: vec![7, 0, 1, 2, 3, 4, 5],
            }),
            range: Range::IndexedIndirect([6, 1, 1, 3, 0]),
            primitives: 2,
        },
    ]
}

/// The bits of a `b5g6r5unorm` texel holding `n` steps in each channel.
fn texel(n: u32) -> u16 {
    ((n << 11) | (n << 5) | n) as u16
}

/// Each case's target holds a step a primitive in every channel and texel.
#[test]
fn each_primitive_blends_with_what_the_last_left_rounded() {
    steps_are_primitives(cases(), 0);
}

/// Draws of 2 triangles from vertex 3, where the three vertices before it draw nothing: called with their range, from a
/// buffer, and both by indices whose first three name those vertices.
#[test]
fn primitives_start_at_the_draws_first_vertex() {
    let indices = || Indices {
        format: IndexFormat::U32,
        offset: 0,
        values: (0..9).collect(),
    };
    let case = |name, indices, range| Case {
        name,
        topology: Topology::TriangleList,
        indices,
        range,
        primitives: 2,
    };
    let vertices = DrawRange::Vertices {
        first: 3,
        count: 6,
        first_instance: 0,
        instances: 1,
    };
    let indexed = DrawRange::Indexed {
        first: 3,
        count: 6,
        base_vertex: 0,
        first_instance: 0,
        instances: 1,
    };
    let cases = vec![
        case("vertices", None, Range::Direct(vertices)),
        case("indices", Some(indices()), Range::Direct(indexed)),
        case("indirect vertices", None, Range::Indirect([6, 1, 3, 0])),
        case(
            "indirect indices",
            Some(indices()),
            Range::IndexedIndirect([6, 1, 3, 0, 0]),
        ),
    ];
    steps_are_primitives(cases, 3);
}

/// Draws each case with the vertices below `outside` beyond the target, and compares every texel with the case's steps, and
/// the pass parts with its primitives.
fn steps_are_primitives(cases: Vec<Case>, outside: u32) {
    let mut b = device();
    let program = draw::program(&mut b, &program_text(outside)).unwrap();
    let mut desc = draw::opaque();
    let add = BlendComponent {
        src: BlendFactor::One,
        dst: BlendFactor::One,
        op: BlendOp::Add,
    };
    desc.targets[0].blend = Some((add, add));
    let blend = b.create_blend(&desc).unwrap();
    let depth_stencil = b.create_depth_stencil(&draw::no_depth()).unwrap();
    let raster = b.create_raster(&draw::solid()).unwrap();
    let layout = b.create_vertex_layout(&draw::layout(&[], &[])).unwrap();
    for case in cases {
        let usage = TextureUsage::RENDER | TextureUsage::COPY_SRC;
        let (target, view) =
            draw::texture_2d(&mut b, Format::B5g6r5Unorm, TARGET_SIDE, TARGET_SIDE, usage).unwrap();
        let index_buffer = case.indices.as_ref().map(|i| {
            let usage = BufferUsage::INDEX | BufferUsage::COPY_SRC;
            draw::buffer(&mut b, &i.bytes(), usage).unwrap()
        });
        let words: Vec<u32> = match &case.range {
            Range::Indirect(w) => w.to_vec(),
            Range::IndexedIndirect(w) => w.to_vec(),
            Range::Direct(_) => vec![0],
        };
        let args_bytes: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
        let usage = BufferUsage::INDIRECT | BufferUsage::COPY_SRC;
        let args = draw::buffer(&mut b, &args_bytes, usage).unwrap();
        // Each primitive after the first is drawn after the pass part before it ends; a read of
        // indirect arguments, and one of the indices a strip may restart at, ends one more first.
        let strip = case.topology == Topology::TriangleStrip;
        let arguments = matches!(case.range, Range::Indirect(_) | Range::IndexedIndirect(_));
        let indexed = matches!(
            case.range,
            Range::IndexedIndirect(_) | Range::Direct(DrawRange::Indexed { .. })
        );
        let reads = u64::from(arguments) + u64::from(strip && indexed);
        let range = match case.range {
            Range::Direct(r) => r,
            Range::Indirect(_) => DrawRange::Indirect {
                args: &args,
                offset: 0,
            },
            Range::IndexedIndirect(_) => DrawRange::IndexedIndirect {
                args: &args,
                offset: 0,
            },
        };
        let index = case
            .indices
            .as_ref()
            .zip(index_buffer.as_ref())
            .map(|(i, buffer)| IndexBinding {
                buffer,
                offset: i.offset,
                format: i.format,
            });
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
        let before = b.slow_paths().counts[SlowPath::PackedTargetReadByBlend as usize];
        b.begin_pass(&pass);
        b.draw(&DrawCall {
            program: &program,
            blend: &blend,
            depth_stencil: &depth_stencil,
            raster: &raster,
            vertex_layout: &layout,
            bindings: [None; 4],
            vertex_buffers: &[],
            index,
            topology: case.topology,
            restart: strip,
            viewports: &[],
            scissors: &[],
            blend_constant: [0; 4],
            stencil_reference: [0; 2],
            immediates: &[],
            range,
        });
        b.end_pass();
        let split = b.slow_paths().counts[SlowPath::PackedTargetReadByBlend as usize] - before;
        let source = ReadSource::Texture {
            region: TextureRegion {
                texture: &target,
                mip: 0,
                layer: 0,
                origin: Origin::default(),
                stencil: false,
            },
            extent: Extent {
                width: TARGET_SIDE,
                height: TARGET_SIDE,
                depth_or_layers: 1,
            },
        };
        let rb = b.read_back(&source).unwrap();
        b.submit();
        b.wait_read(&rb);
        let mut bytes = vec![0; (TARGET_SIDE * TARGET_SIDE * 2) as usize];
        b.finish_read(rb, &mut bytes);
        let got: Vec<u16> = bytes
            .as_chunks::<2>()
            .0
            .iter()
            .map(|c| u16::from_le_bytes(*c))
            .collect();
        let want = vec![texel(case.primitives); (TARGET_SIDE * TARGET_SIDE) as usize];
        assert_eq!(got, want, "{}", case.name);
        assert_eq!(b.status(), DeviceStatus::Ok, "{}", case.name);
        assert_eq!(
            split,
            u64::from(case.primitives - 1) + reads,
            "{}: splits",
            case.name
        );
    }
}

/// Blends reading a packed slot split the pass between primitives.
///
/// A blend that reads the target in a packed slot splits the pass between primitives; one that
/// does not, or reads only an unpacked slot, does not.
///
/// A list of 4 triangles. Colour slot 0 is `rgba8unorm`, slot 1 `b5g6r5unorm`; each blend case
/// gives slot 0's and slot 1's blends (none: written over). A blend reads the target where its
/// destination factor is not zero, where its operation is min or max, or where its source factor
/// names the destination (`Dst`, `OneMinusDst`, their alphas, `SrcAlphaSaturated`): colour or
/// alpha alike. Reading slot 1 splits the pass 3 times (`PackedTargetReadByBlend`) and leaves
/// slot 1 rounded after each triangle; a blend adding with no split would leave fewer steps.
#[test]
fn blends_reading_a_packed_slot_split_between_primitives() {
    use wcontainers_gpu::state::BlendDesc;
    let c = |src, dst, op| BlendComponent { src, dst, op };
    let (one, zero) = (BlendFactor::One, BlendFactor::Zero);
    let add = c(one, one, BlendOp::Add);
    let over = c(one, zero, BlendOp::Add);
    let max = c(one, zero, BlendOp::Max);
    let times_dst = c(BlendFactor::Dst, zero, BlendOp::Add);
    let saturated = c(BlendFactor::SrcAlphaSaturated, zero, BlendOp::Add);
    // (case, slot 0's blend, slot 1's blend, splits, slot 1's steps: None where not stated).
    type Blend = Option<(BlendComponent, BlendComponent)>;
    let cases: [(&str, Blend, Blend, u64, Option<u32>); 9] = [
        ("slot 1 adds", None, Some((add, add)), 3, Some(4)),
        (
            "slot 1 adds colour, alpha written over",
            None,
            Some((add, over)),
            3,
            Some(4),
        ),
        (
            "slot 1 colour written over, alpha adds",
            None,
            Some((over, add)),
            3,
            Some(1),
        ),
        (
            "slot 1 takes the larger",
            None,
            Some((max, max)),
            3,
            Some(1),
        ),
        (
            "slot 1 times its target",
            None,
            Some((times_dst, times_dst)),
            3,
            Some(0),
        ),
        (
            "slot 1 source alpha saturated",
            None,
            Some((saturated, over)),
            3,
            None,
        ),
        ("slot 1 written over", None, Some((over, over)), 0, Some(1)),
        ("slot 1 with no blend", Some((add, add)), None, 0, Some(1)),
        (
            "slot 0 adds, slot 1 written over",
            Some((add, add)),
            Some((over, over)),
            0,
            Some(1),
        ),
    ];
    let mut b = device();
    let (five, six) = (STEP_PART / 31.0, STEP_PART / 63.0);
    let source = format!(
        "
struct Out {{ @location(0) a: vec4f, @location(1) b: vec4f }}
@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {{
    let corner = i % 3u;
    let p = vec2f(f32((corner << 1u) & 2u), f32(corner & 2u));
    return vec4f(p * 4.0 - 1.0, 0.0, 1.0);
}}
@fragment fn ps() -> Out {{
    let c = vec4f({five:.9}, {six:.9}, {five:.9}, 0.5);
    return Out(c, c);
}}
"
    );
    let program = draw::program(&mut b, &source).unwrap();
    let depth_stencil = b.create_depth_stencil(&draw::no_depth()).unwrap();
    let raster = b.create_raster(&draw::solid()).unwrap();
    let layout = b.create_vertex_layout(&draw::layout(&[], &[])).unwrap();
    for (what, slot0, slot1, splits, steps) in cases {
        let mut desc: BlendDesc = draw::opaque();
        desc.same_for_all = false;
        desc.targets[0].blend = slot0;
        desc.targets[1].blend = slot1;
        let blend = b.create_blend(&desc).unwrap();
        let usage = TextureUsage::RENDER | TextureUsage::COPY_SRC;
        let (_, plain) =
            draw::texture_2d(&mut b, Format::Rgba8Unorm, TARGET_SIDE, TARGET_SIDE, usage).unwrap();
        let (packed, packed_view) =
            draw::texture_2d(&mut b, Format::B5g6r5Unorm, TARGET_SIDE, TARGET_SIDE, usage).unwrap();
        let mut pass = PassDesc {
            colors: Default::default(),
            depth: None,
            empty: None,
            occlusion: None,
        };
        for (slot, view) in [&plain, &packed_view].into_iter().enumerate() {
            pass.colors[slot] = Some(ColorAttachment {
                view,
                depth_slice: 0,
                resolve: None,
                load: LoadOp::Clear([0; 4]),
                store: StoreOp::Store,
            });
        }
        let before = b.slow_paths().counts[SlowPath::PackedTargetReadByBlend as usize];
        b.begin_pass(&pass);
        b.draw(&DrawCall {
            program: &program,
            blend: &blend,
            depth_stencil: &depth_stencil,
            raster: &raster,
            vertex_layout: &layout,
            bindings: [None; 4],
            vertex_buffers: &[],
            index: None,
            topology: Topology::TriangleList,
            restart: false,
            viewports: &[],
            scissors: &[],
            blend_constant: [0; 4],
            stencil_reference: [0; 2],
            immediates: &[],
            range: DrawRange::Vertices {
                first: 0,
                count: 12,
                first_instance: 0,
                instances: 1,
            },
        });
        b.end_pass();
        let split = b.slow_paths().counts[SlowPath::PackedTargetReadByBlend as usize] - before;
        assert_eq!(split, splits, "{what}: splits");
        let source = ReadSource::Texture {
            region: TextureRegion {
                texture: &packed,
                mip: 0,
                layer: 0,
                origin: Origin::default(),
                stencil: false,
            },
            extent: Extent {
                width: TARGET_SIDE,
                height: TARGET_SIDE,
                depth_or_layers: 1,
            },
        };
        let rb = b.read_back(&source).unwrap();
        b.submit();
        b.wait_read(&rb);
        let mut bytes = vec![0; (TARGET_SIDE * TARGET_SIDE * 2) as usize];
        b.finish_read(rb, &mut bytes);
        if let Some(n) = steps {
            let want: Vec<u8> = (0..TARGET_SIDE * TARGET_SIDE)
                .flat_map(|_| texel(n).to_le_bytes())
                .collect();
            assert_eq!(bytes, want, "{what}: slot 1");
        }
        assert_eq!(b.status(), DeviceStatus::Ok, "{what}");
    }
}

/// A draw drawn primitive by primitive keeps each piece's instance and the draw's base vertex.
///
/// One triangle of 16-bit indices 0, 1, 2 with base vertex 3, two instances, added into a cleared
/// `b5g6r5unorm` target. The program sees vertex 3 first (index plus base vertex) and instance 0
/// then 1 ([`DrawRange`]'s rule); each instance draws only into the column of its own number, red
/// and blue taking `instance + 1` steps and green as many as the first vertex's number. So column 0
/// holds 1, 3, 1 steps, column 1 holds 2, 3, 2, and columns 2 and 3 stay zero, in every row.
#[test]
fn pieces_keep_their_instance_and_the_base_vertex() {
    const WGSL: &str = "
struct O { @builtin(position) p: vec4f, @location(0) @interpolate(flat) id: vec2u }
@vertex fn vs(@builtin(vertex_index) v: u32, @builtin(instance_index) i: u32) -> O {
    let corner = v % 3u;
    let p = vec2f(f32((corner << 1u) & 2u), f32(corner & 2u));
    return O(vec4f(p * 4.0 - 1.0, 0.0, 1.0), vec2u(v, i));
}
@fragment fn ps(o: O) -> @location(0) vec4f {
    if u32(o.p.x) != o.id.y {
        discard;
    }
    let side = f32(o.id.y + 1u) / 31.0;
    return vec4f(side, f32(o.id.x) / 63.0, side, 1.0);
}";
    let mut b = device();
    let program = draw::program(&mut b, WGSL).unwrap();
    let mut desc = draw::opaque();
    let add = BlendComponent {
        src: BlendFactor::One,
        dst: BlendFactor::One,
        op: BlendOp::Add,
    };
    desc.targets[0].blend = Some((add, add));
    let blend = b.create_blend(&desc).unwrap();
    let depth_stencil = b.create_depth_stencil(&draw::no_depth()).unwrap();
    let raster = b.create_raster(&draw::solid()).unwrap();
    let layout = b.create_vertex_layout(&draw::layout(&[], &[])).unwrap();
    let usage = TextureUsage::RENDER | TextureUsage::COPY_SRC;
    let (target, view) =
        draw::texture_2d(&mut b, Format::B5g6r5Unorm, TARGET_SIDE, TARGET_SIDE, usage).unwrap();
    let indices: Vec<u8> = [0u16, 1, 2, 0]
        .iter()
        .flat_map(|i| i.to_le_bytes())
        .collect();
    let index_buffer = draw::buffer(&mut b, &indices, BufferUsage::INDEX).unwrap();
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
    let before = b.slow_paths().counts[SlowPath::PackedTargetReadByBlend as usize];
    b.begin_pass(&pass);
    b.draw(&DrawCall {
        program: &program,
        blend: &blend,
        depth_stencil: &depth_stencil,
        raster: &raster,
        vertex_layout: &layout,
        bindings: [None; 4],
        vertex_buffers: &[],
        index: Some(IndexBinding {
            buffer: &index_buffer,
            offset: 0,
            format: IndexFormat::U16,
        }),
        topology: Topology::TriangleList,
        restart: false,
        viewports: &[],
        scissors: &[],
        blend_constant: [0; 4],
        stencil_reference: [0; 2],
        immediates: &[],
        range: DrawRange::Indexed {
            first: 0,
            count: 3,
            base_vertex: 3,
            first_instance: 0,
            instances: 2,
        },
    });
    b.end_pass();
    let split = b.slow_paths().counts[SlowPath::PackedTargetReadByBlend as usize] - before;
    let source = ReadSource::Texture {
        region: TextureRegion {
            texture: &target,
            mip: 0,
            layer: 0,
            origin: Origin::default(),
            stencil: false,
        },
        extent: Extent {
            width: TARGET_SIDE,
            height: TARGET_SIDE,
            depth_or_layers: 1,
        },
    };
    let rb = b.read_back(&source).unwrap();
    b.submit();
    b.wait_read(&rb);
    let mut bytes = vec![0; (TARGET_SIDE * TARGET_SIDE * 2) as usize];
    b.finish_read(rb, &mut bytes);
    let got: Vec<u16> = bytes
        .as_chunks::<2>()
        .0
        .iter()
        .map(|c| u16::from_le_bytes(*c))
        .collect();
    let steps = |side: u16, green: u16| (side << 11) | (green << 5) | side;
    let row = [steps(1, 3), steps(2, 3), 0, 0];
    let want: Vec<u16> = (0..TARGET_SIDE).flat_map(|_| row).collect();
    assert_eq!(got, want);
    assert_eq!(b.status(), DeviceStatus::Ok);
    assert_eq!(
        split, 1,
        "the second instance's triangle is drawn after a split"
    );
}

/// A strip drawn a primitive at a time keeps the face of each of its triangles, whose corners turn the other way every second time:
/// with back faces left out, a strip of two over the whole target draws both or, the front the other way, neither.
#[test]
pub(super) fn pieces_of_a_strip_keep_their_face() {
    const WGSL: &str = "
@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
    return vec4f(f32(i >> 1u) * 2.0 - 1.0, 1.0 - f32(i & 1u) * 2.0, 0.0, 1.0);
}
@fragment fn ps() -> @location(0) vec4f { return vec4f(1.0 / 31.0, 1.0 / 63.0, 1.0 / 31.0, 1.0); }";
    let mut b = device();
    let program = draw::program(&mut b, WGSL).unwrap();
    let mut desc = draw::opaque();
    let add = BlendComponent {
        src: BlendFactor::One,
        dst: BlendFactor::One,
        op: BlendOp::Add,
    };
    desc.targets[0].blend = Some((add, add));
    let blend = b.create_blend(&desc).unwrap();
    let depth_stencil = b.create_depth_stencil(&draw::no_depth()).unwrap();
    let layout = b.create_vertex_layout(&draw::layout(&[], &[])).unwrap();
    // The first corners go down the left side and over to the right: against the clock.
    for (front, drawn) in [
        (FrontFace::CounterClockwise, true),
        (FrontFace::Clockwise, false),
    ] {
        let raster = b
            .create_raster(&RasterDesc {
                cull: CullMode::Back,
                front,
                ..draw::solid()
            })
            .unwrap();
        let usage = TextureUsage::RENDER | TextureUsage::COPY_SRC;
        let (target, view) =
            draw::texture_2d(&mut b, Format::B5g6r5Unorm, TARGET_SIDE, TARGET_SIDE, usage).unwrap();
        let before = b.slow_paths().counts[SlowPath::PackedTargetReadByBlend as usize];
        b.begin_pass(&cleared(&[&view]));
        b.draw(&DrawCall {
            program: &program,
            blend: &blend,
            depth_stencil: &depth_stencil,
            raster: &raster,
            vertex_layout: &layout,
            bindings: [None; 4],
            vertex_buffers: &[],
            index: None,
            topology: Topology::TriangleStrip,
            restart: false,
            viewports: &[],
            scissors: &[],
            blend_constant: [0; 4],
            stencil_reference: [0; 2],
            immediates: &[],
            range: DrawRange::Vertices {
                first: 0,
                count: 4,
                first_instance: 0,
                instances: 1,
            },
        });
        b.end_pass();
        let split = b.slow_paths().counts[SlowPath::PackedTargetReadByBlend as usize] - before;
        assert_eq!(split, 1, "{front:?}: a part a triangle");
        let source = ReadSource::Texture {
            region: TextureRegion {
                texture: &target,
                mip: 0,
                layer: 0,
                origin: Origin::default(),
                stencil: false,
            },
            extent: Extent {
                width: TARGET_SIDE,
                height: TARGET_SIDE,
                depth_or_layers: 1,
            },
        };
        let rb = b.read_back(&source).unwrap();
        b.submit();
        b.wait_read(&rb);
        let mut bytes = vec![0; (TARGET_SIDE * TARGET_SIDE * 2) as usize];
        b.finish_read(rb, &mut bytes);
        let want = if drawn { texel(1) } else { 0 };
        let want = want
            .to_le_bytes()
            .repeat((TARGET_SIDE * TARGET_SIDE) as usize);
        assert_eq!(bytes, want, "{front:?}");
        assert_eq!(b.status(), DeviceStatus::Ok);
    }
}

/// A draw blending into a packed target that ends where its buffers do draws its triangles. Past them an indirect draw, whose
/// arguments a guest writes, draws nothing and keeps the device: one whose indices or instances reach past them, or whose
/// vertices do without indices, however many they are. A direct draw there is refused, as every draw past its buffers is. Each
/// stream's element ends with the attribute that reaches farthest, declared before one that ends earlier and after another.
#[test]
fn a_draw_past_its_buffers_draws_nothing_or_is_refused() {
    use wcontainers_gpu::MAX_VERTEX_STREAMS;
    use wcontainers_gpu::draw::VertexBinding;
    use wcontainers_gpu::state::{
        StepMode, VertexAttribute, VertexFormat, VertexLayoutDesc, VertexStream,
    };
    const PLACED: &str = "
@vertex fn vs(@location(0) p: vec2f, @location(1) by: vec2f) -> @builtin(position) vec4f {
    return vec4f(p + by, 0.0, 1.0);
}
@fragment fn ps() -> @location(0) vec4f {
    return vec4f(1.0 / 31.0, 1.0 / 63.0, 1.0 / 31.0, 1.0);
}";
    let mut b = device();
    let program = draw::program(&mut b, PLACED).unwrap();
    let mut desc = draw::opaque();
    let add = BlendComponent {
        src: BlendFactor::One,
        dst: BlendFactor::One,
        op: BlendOp::Add,
    };
    desc.targets[0].blend = Some((add, add));
    let blend = b.create_blend(&desc).unwrap();
    let depth_stencil = b.create_depth_stencil(&draw::no_depth()).unwrap();
    let raster = b.create_raster(&draw::solid()).unwrap();
    let mut layout = VertexLayoutDesc {
        streams: [None; MAX_VERTEX_STREAMS],
        attributes: [None; MAX_VERTEX_STREAMS],
    };
    for (slot, stride, step) in [(0, 12, StepMode::Vertex), (1, 16, StepMode::Instance(1))] {
        layout.streams[slot] = Some(VertexStream { stride, step });
    }
    // The second and the last end after four bytes of their elements, the others after twelve.
    let (word, corner) = (VertexFormat::Float32x1, VertexFormat::Float32x2);
    for (at, (location, stream, offset, format)) in [
        (0, 0, 4, corner),
        (2, 1, 0, word),
        (1, 1, 4, corner),
        (3, 0, 0, word),
    ]
    .into_iter()
    .enumerate()
    {
        layout.attributes[at] = Some(VertexAttribute {
            location,
            stream,
            offset,
            format,
        });
    }
    let layout = b.create_vertex_layout(&layout).unwrap();
    // A corner is eight bytes, four into its element of twelve: the last element ends with its corner.
    let corners = [[-1.0f32, -1.0], [3.0, -1.0], [-1.0, 3.0]];
    let element = |[x, y]: [f32; 2]| [0.0, x, y].map(f32::to_le_bytes).concat();
    // Each stream is bound past an element that is none of it, and ends with the first words of one it does not hold whole.
    let vertices = [element([9.0; 2]), corners.map(element).concat(), vec![0; 4]].concat();
    let place = [element([0.0; 2]), vec![0; 4]].concat();
    let places = [place.clone(), place, element([0.0; 2]), vec![0; 8]].concat();
    let indices = [9u16, 0, 1, 2].map(u16::to_le_bytes).concat();
    let usage = BufferUsage::VERTEX | BufferUsage::COPY_SRC;
    let vertices = draw::buffer(&mut b, &vertices, usage).unwrap();
    let places = draw::buffer(&mut b, &places, usage).unwrap();
    let usage = BufferUsage::INDEX | BufferUsage::COPY_SRC;
    let index = draw::buffer(&mut b, &indices, usage).unwrap();
    let from = |buffer, offset| Some(VertexBinding { buffer, offset });
    // The last buffer is of no stream, so it ends no draw.
    let streams = [
        from(&vertices, 12),
        from(&places, 16),
        None,
        from(&places, 40),
    ];
    let far = u32::MAX;
    // (count, instances, first, base vertex of an indexed draw, first instance), and the triangles drawn.
    let cases: [([u32; 5], bool, u32); 19] = [
        ([0, 1, 0, 0, 0], false, 0),
        ([0, 1, 1, 0, 0], true, 0),
        ([3, 1, 0, 0, 0], false, 1),
        ([3, 2, 0, 0, 0], false, 2),
        ([4, 1, 0, 0, 0], false, 0),
        ([3, 1, 1, 0, 0], false, 0),
        ([3, 3, 0, 0, 0], false, 0),
        ([3, 1, 0, 0, 1], false, 1),
        ([3, 2, 0, 0, 1], false, 0),
        ([3, 1, far - 1, 0, 0], false, 0),
        ([3, 2, 0, 0, far], false, 0),
        ([far, far, 0, 0, 0], false, 0),
        ([3, 1, 1, 0, 0], true, 1),
        ([3, 2, 1, 0, 0], true, 2),
        ([4, 1, 1, 0, 0], true, 0),
        ([3, 1, 2, 0, 0], true, 0),
        ([3, 1, 1, 0, 2], true, 0),
        ([3, 1, far, 0, 0], true, 0),
        ([far, far, 1, 0, 0], true, 0),
    ];
    for (words, indexed, drawn) in cases {
        let words = match indexed {
            true => words.to_vec(),
            false => vec![words[0], words[1], words[2], words[4]],
        };
        let bytes: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
        let usage = BufferUsage::INDIRECT | BufferUsage::COPY_SRC;
        let args = draw::buffer(&mut b, &bytes, usage).unwrap();
        for (refuses, topology) in [
            (false, Topology::TriangleList),
            (false, Topology::TriangleStrip),
            (true, Topology::TriangleList),
            (true, Topology::TriangleStrip),
        ] {
            let range = match (refuses, indexed) {
                (false, true) => DrawRange::IndexedIndirect {
                    args: &args,
                    offset: 0,
                },
                (false, false) => DrawRange::Indirect {
                    args: &args,
                    offset: 0,
                },
                (true, true) => DrawRange::Indexed {
                    first: words[2],
                    count: words[0],
                    base_vertex: 0,
                    first_instance: words[4],
                    instances: words[1],
                },
                (true, false) => DrawRange::Vertices {
                    first: words[2],
                    count: words[0],
                    first_instance: words[3],
                    instances: words[1],
                },
            };
            let usage = TextureUsage::RENDER | TextureUsage::COPY_SRC;
            let format = Format::B5g6r5Unorm;
            let (target, view) = draw::texture_2d(&mut b, format, 2, 2, usage).unwrap();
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
            b.draw(&DrawCall {
                program: &program,
                blend: &blend,
                depth_stencil: &depth_stencil,
                raster: &raster,
                vertex_layout: &layout,
                bindings: [None; 4],
                vertex_buffers: &streams,
                index: Some(IndexBinding {
                    buffer: &index,
                    offset: 0,
                    format: IndexFormat::U16,
                }),
                topology,
                restart: topology == Topology::TriangleStrip,
                viewports: &[],
                scissors: &[],
                blend_constant: [0; 4],
                stencil_reference: [0; 2],
                immediates: &[],
                range,
            });
            b.end_pass();
            let what = format!("{words:?}, indexed {indexed}, {topology:?}, direct {refuses}");
            // A draw of nothing is refused nowhere.
            if refuses && drawn == 0 && words[0] != 0 {
                b.submit();
                let lost = DeviceStatus::Lost(LossReason::Error);
                assert_eq!(b.status(), lost, "{what}");
                *b.lost.lock().unwrap() = None;
                continue;
            }
            let source = ReadSource::Texture {
                region: TextureRegion {
                    texture: &target,
                    mip: 0,
                    layer: 0,
                    origin: Origin::default(),
                    stencil: false,
                },
                extent: Extent {
                    width: 2,
                    height: 2,
                    depth_or_layers: 1,
                },
            };
            let mut got = [0; 8];
            b.read_back_now(&source, &mut got).unwrap();
            assert_eq!(got[..], texel(drawn).to_le_bytes().repeat(4), "{what}");
            assert_eq!(b.status(), DeviceStatus::Ok, "{what}");
        }
    }
}

/// Indirect arguments that number a vertex or an instance past 32 bits draw nothing, though no stream or index ends the draw; a direct
/// draw that does is refused, whether the device blends into its target or the back end does.
#[test]
fn indirect_arguments_past_every_number_draw_nothing() {
    let mut b = device();
    let program = draw::program(&mut b, &program_text(0)).unwrap();
    let mut desc = draw::opaque();
    let add = BlendComponent {
        src: BlendFactor::One,
        dst: BlendFactor::One,
        op: BlendOp::Add,
    };
    desc.targets[0].blend = Some((add, add));
    let blend = b.create_blend(&desc).unwrap();
    let depth_stencil = b.create_depth_stencil(&draw::no_depth()).unwrap();
    let raster = b.create_raster(&draw::solid()).unwrap();
    let layout = b.create_vertex_layout(&draw::layout(&[], &[])).unwrap();
    let far = u32::MAX;
    let cases = [
        ([3, 1, far - 3, 0], true),
        ([3, 1, far - 1, 0], false),
        ([3, 1, 0, far - 1], true),
        ([3, 2, 0, far - 1], false),
    ];
    let (own, devices) = (Format::B5g6r5Unorm, Format::Rgba8Unorm);
    let ways = [(false, own), (true, own), (true, devices)];
    let each = cases.map(|case| ways.map(|way| (case, way))).concat();
    for ((words, drawn), (direct, format)) in each {
        if format == devices && drawn {
            continue;
        }
        let bytes: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
        let usage = BufferUsage::INDIRECT | BufferUsage::COPY_SRC;
        let args = draw::buffer(&mut b, &bytes, usage).unwrap();
        let usage = TextureUsage::RENDER | TextureUsage::COPY_SRC;
        let (target, view) = draw::texture_2d(&mut b, format, 2, 2, usage).unwrap();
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
        b.draw(&DrawCall {
            program: &program,
            blend: &blend,
            depth_stencil: &depth_stencil,
            raster: &raster,
            vertex_layout: &layout,
            bindings: [None; 4],
            vertex_buffers: &[],
            index: None,
            topology: Topology::TriangleList,
            restart: false,
            viewports: &[],
            scissors: &[],
            blend_constant: [0; 4],
            stencil_reference: [0; 2],
            immediates: &[],
            range: match direct {
                true => DrawRange::Vertices {
                    first: words[2],
                    count: words[0],
                    first_instance: words[3],
                    instances: words[1],
                },
                false => DrawRange::Indirect {
                    args: &args,
                    offset: 0,
                },
            },
        });
        b.end_pass();
        if direct && !drawn {
            let lost = DeviceStatus::Lost(LossReason::Error);
            assert_eq!(b.status(), lost, "{words:?}");
            *b.lost.lock().unwrap() = None;
            continue;
        }
        let source = ReadSource::Texture {
            region: TextureRegion {
                texture: &target,
                mip: 0,
                layer: 0,
                origin: Origin::default(),
                stencil: false,
            },
            extent: Extent {
                width: 2,
                height: 2,
                depth_or_layers: 1,
            },
        };
        let mut got = [0; 8];
        b.read_back_now(&source, &mut got).unwrap();
        assert_eq!(
            got,
            *texel(drawn.into()).to_le_bytes().repeat(4),
            "{words:?}"
        );
        assert_eq!(b.status(), DeviceStatus::Ok, "{words:?}");
    }
}

/// Draws `range` as covering triangles adding to every target of `pass`.
fn add_triangles(b: &mut WebGpu, pass: &PassDesc<'_, WebGpu>, range: DrawRange<'_, WebGpu>) {
    let program = draw::program(b, &program_text(0)).unwrap();
    let mut desc = draw::opaque();
    let add = BlendComponent {
        src: BlendFactor::One,
        dst: BlendFactor::One,
        op: BlendOp::Add,
    };
    desc.targets[0].blend = Some((add, add));
    let blend = b.create_blend(&desc).unwrap();
    let depth_stencil = b.create_depth_stencil(&draw::no_depth()).unwrap();
    let raster = b.create_raster(&draw::solid()).unwrap();
    let layout = b.create_vertex_layout(&draw::layout(&[], &[])).unwrap();
    b.begin_pass(pass);
    b.draw(&DrawCall {
        program: &program,
        blend: &blend,
        depth_stencil: &depth_stencil,
        raster: &raster,
        vertex_layout: &layout,
        bindings: [None; 4],
        vertex_buffers: &[],
        index: None,
        topology: Topology::TriangleList,
        restart: false,
        viewports: &[],
        scissors: &[],
        blend_constant: [0; 4],
        stencil_reference: [0; 2],
        immediates: &[],
        range,
    });
    b.end_pass();
}

/// A pass clearing `views`, its colour targets.
fn cleared<'a>(views: &[&'a <WebGpu as Gpu>::TextureView]) -> PassDesc<'a, WebGpu> {
    let mut pass = PassDesc {
        colors: Default::default(),
        depth: None,
        empty: None,
        occlusion: None,
    };
    for (colour, &view) in pass.colors.iter_mut().zip(views) {
        *colour = Some(ColorAttachment {
            view,
            depth_slice: 0,
            resolve: None,
            load: LoadOp::Clear([0; 4]),
            store: StoreOp::Store,
        });
    }
    pass
}

/// A draw of more primitives than a part holds submits each part once the next begins, and waits for it, and the last with what
/// follows it; each primitive after the first is drawn after a split. On a lost device it ends with its first part, however many a guest names.
#[test]
fn a_draw_of_many_primitives_is_submitted_a_part_at_a_time() {
    let part = crate::draw::PART as u32;
    let mut b = device();
    let usage = TextureUsage::RENDER | TextureUsage::COPY_SRC;
    let (_target, view) = draw::texture_2d(&mut b, Format::B5g6r5Unorm, 1, 1, usage).unwrap();
    let far = u32::MAX / 3;
    for (triangles, instances, lost, parts, drawn) in [
        (part, 1, false, 0, part),
        (part + 1, 1, false, 1, part + 1),
        (part, 2, false, 1, 2 * part),
        (part, 3, false, 2, 3 * part),
        (far, 1, true, 1, part),
        (1, u32::MAX, true, 1, part),
    ] {
        let what = format!("{triangles} triangles of {instances} instances, lost {lost}");
        *b.lost.lock().unwrap() = lost.then_some(LossReason::Error);
        let counted = |b: &mut WebGpu| {
            let splits = b.slow_paths().counts[SlowPath::PackedTargetReadByBlend as usize];
            (b.serial, splits)
        };
        let before = counted(&mut b);
        let range = DrawRange::Vertices {
            first: 0,
            count: 3 * triangles,
            first_instance: 0,
            instances,
        };
        add_triangles(&mut b, &cleared(&[&view]), range);
        let after = counted(&mut b);
        // The split a lost device's draw ends at was made.
        let splits = if lost { drawn } else { drawn - 1 };
        assert_eq!(
            (after.0 - before.0, after.1 - before.1),
            (parts, u64::from(splits)),
            "{what}"
        );
        // The last part submitted was waited for, though nothing asked the device since.
        if parts != 0 && !lost {
            let done = b.completed.load(std::sync::atomic::Ordering::Acquire);
            assert_eq!(done, b.serial - 1, "{what}");
        }
        b.submit();
        let want = match lost {
            true => DeviceStatus::Lost(LossReason::Error),
            false => DeviceStatus::Ok,
        };
        assert_eq!(b.status(), want, "{what}");
    }
}

/// A pass whose draw submits what was recorded before it, to read its arguments, still draws into its targets after that: a
/// write into any of them once the pass ends lands after what it drew, and one destroyed then is destroyed after it.
#[test]
fn a_target_drawn_into_across_a_submit_is_still_in_use() {
    use wcontainers_gpu::{Object, resource::WriteMode};
    let mut b = device();
    let words = [3u32, 1, 0, 0].map(u32::to_le_bytes).concat();
    let args = draw::buffer(&mut b, &words, BufferUsage::INDIRECT).unwrap();
    let usage = TextureUsage::RENDER | TextureUsage::COPY_SRC | TextureUsage::COPY_DST;
    let formats = [
        Format::B5g6r5Unorm,
        Format::Bgr5a1Unorm,
        Format::B5g6r5Unorm,
    ];
    for destroyed in [false, true] {
        let made = formats.map(|format| draw::texture_2d(&mut b, format, 1, 1, usage).unwrap());
        let pass = cleared(&[&made[0].1, &made[1].1, &made[2].1]);
        let before = b.serial;
        let range = DrawRange::Indirect {
            args: &args,
            offset: 0,
        };
        add_triangles(&mut b, &pass, range);
        assert_eq!(b.serial - before, 1, "the arguments are read back");
        let extent = Extent {
            width: 1,
            height: 1,
            depth_or_layers: 1,
        };
        let texel = |i: usize| [0x5a, 0x21 + i as u8];
        let region = |i: usize| TextureRegion {
            texture: &made[i].0,
            mip: 0,
            layer: 0,
            origin: Origin::default(),
            stencil: false,
        };
        for (i, (texture, _)) in made.iter().enumerate() {
            match destroyed {
                true => b.destroy(Object::Texture(texture.clone())),
                false => {
                    b.write_texture(&region(i), extent, &texel(i), 2, 1, WriteMode::Ordered);
                }
            }
        }
        for i in (0..3).filter(|_| !destroyed) {
            let source = ReadSource::Texture {
                region: region(i),
                extent,
            };
            let mut got = [0; 2];
            b.read_back_now(&source, &mut got).unwrap();
            assert_eq!(got, texel(i), "target {i}");
        }
        b.submit();
        assert_eq!(b.status(), DeviceStatus::Ok, "destroyed: {destroyed}");
    }
}
