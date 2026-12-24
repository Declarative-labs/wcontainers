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
    error::DeviceStatus,
    format::Format,
    resource::{BufferUsage, Extent, Origin, ReadSource, TextureRegion, TextureUsage},
    slow::SlowPath,
    state::{BlendComponent, BlendFactor, BlendOp, IndexFormat, Topology},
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
        // indirect arguments or restarting indices ends one more first.
        let reads = u64::from(
            matches!(case.range, Range::Indirect(_) | Range::IndexedIndirect(_))
                || (case.topology == Topology::TriangleStrip && case.indices.is_some()),
        );
        let strip = case.topology == Topology::TriangleStrip;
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
