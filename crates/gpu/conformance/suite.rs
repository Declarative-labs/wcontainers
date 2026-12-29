//! The shared back-end suite: tests through the interface that every back end runs. Each uses only
//! what the interface promises every back end, checks exact answers where the APIs promise them and a
//! stated tolerance where they do not, and ends by checking the device is still working. A back end
//! runs them all with [`crate::tests!`].

pub mod keys;
mod series;

pub use series::*;

use wcontainers_gpu::{
    caps::*, draw::*, error::*, format::*, occlusion::*, passes::*, reflect::*, resource::*,
    shader::*, slow::*, state::*, *,
};
use wcontainers_memory_write_logs::memory_writer::MemoryWriter as _;
use wcontainers_memory_write_logs_atomic_invariant::MemoryWriter;

/// Reads the depth of a depth texel, as the recording back end stores it.
fn decode_depth(format: Format, bytes: &[u8]) -> f64 {
    let word =
        |at: usize| u32::from_le_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]]);
    match format {
        Format::Depth16Unorm => f64::from(u16::from_le_bytes([bytes[0], bytes[1]])) / 65535.0,
        Format::Depth24Plus | Format::Depth24PlusStencil8 => {
            f64::from(word(0) & 0xff_ffff) / 16_777_215.0
        }
        Format::Depth32Float | Format::Depth32FloatStencil8 => f64::from(f32::from_bits(word(0))),
        _ => 0.0,
    }
}

/// Writes the depth of a depth texel, leaving its stencil as it is.
fn encode_depth(format: Format, depth: f64, bytes: &mut [u8]) {
    let depth = depth.clamp(0.0, 1.0);
    match format {
        Format::Depth16Unorm => {
            let v = (depth * 65535.0).round_ties_even() as u16;
            bytes[..2].copy_from_slice(&v.to_le_bytes());
        }
        Format::Depth24Plus | Format::Depth24PlusStencil8 => {
            let v = (depth * 16_777_215.0).round_ties_even() as u32;
            bytes[..3].copy_from_slice(&v.to_le_bytes()[..3]);
        }
        Format::Depth32Float | Format::Depth32FloatStencil8 => {
            bytes[..4].copy_from_slice(&(depth as f32).to_bits().to_le_bytes());
        }
        _ => {}
    }
}

/// A quad covering the whole target as a strip: four corners in clip space.
const QUAD: [f32; 8] = [-1.0, -1.0, -1.0, 1.0, 1.0, -1.0, 1.0, 1.0];

/// Bytes no test writes by accident: a fixed pattern.
fn pattern(len: usize, seed: u8) -> Vec<u8> {
    (0..len)
        .map(|i| (i as u8).wrapping_mul(37).wrapping_add(seed))
        .collect()
}

fn ok<B: Gpu>(b: &mut B) {
    assert_eq!(b.status(), DeviceStatus::Ok, "the device was lost");
}

fn needs<B: Gpu>(b: &B, format: Format, uses: FormatUse) {
    let has = b.caps().formats.uses[format as usize];
    assert!(
        has.contains(uses),
        "{format:?} lacks {:?}, which every back end has",
        uses - has
    );
}

fn buffer<B: Gpu>(b: &mut B, size: u64, usage: BufferUsage) -> B::Buffer {
    b.create_buffer(&BufferDesc {
        size,
        usage,
        intent: MapIntent::Rarely,
    })
    .expect("create_buffer")
}

fn texture<B: Gpu>(
    b: &mut B,
    format: Format,
    size: (u32, u32),
    layers: u32,
    mips: u32,
    usage: TextureUsage,
) -> B::Texture {
    b.create_texture(&TextureDesc {
        dimension: TextureDimension::D2,
        format,
        width: size.0,
        height: size.1,
        depth_or_layers: layers,
        mip_levels: mips,
        samples: 1,
        usage,
        cube: false,
        reinterpret: false,
    })
    .expect("create_texture")
}

/// A 2D view of one level and one layer.
fn view<B: Gpu>(b: &mut B, texture: &B::Texture, format: Format) -> B::TextureView {
    b.create_view(
        texture,
        &TextureViewDesc {
            format,
            dimension: ViewDimension::D2,
            base_mip: 0,
            mip_count: 1,
            base_layer: 0,
            layer_count: 1,
            stencil: false,
        },
    )
    .expect("create_view")
}

fn region<B: Gpu>(
    texture: &B::Texture,
    mip: u32,
    layer: u32,
    x: u32,
    y: u32,
) -> TextureRegion<'_, B> {
    TextureRegion {
        texture,
        mip,
        layer,
        origin: Origin { x, y, z: 0 },
        stencil: false,
    }
}

fn extent(width: u32, height: u32, layers: u32) -> Extent {
    Extent {
        width,
        height,
        depth_or_layers: layers,
    }
}

/// Reads back later: records the read, submits, waits and copies the answer out.
fn read<B: Gpu>(b: &mut B, src: &ReadSource<'_, B>, len: usize) -> Vec<u8> {
    let rb = b.read_back(src).expect("read_back");
    b.submit();
    b.wait_read(&rb);
    assert_eq!(
        b.read_state(&rb),
        ReadState::Ready,
        "a read back not ready after wait_read"
    );
    let mut out = vec![0; len];
    b.finish_read(rb, &mut out);
    out
}

fn read_buffer<B: Gpu>(b: &mut B, buffer: &B::Buffer, offset: u64, size: u64) -> Vec<u8> {
    read(
        b,
        &ReadSource::Buffer {
            buffer,
            offset,
            size,
        },
        size as usize,
    )
}

fn read_texture<B: Gpu>(
    b: &mut B,
    region: TextureRegion<'_, B>,
    e: Extent,
    texel: usize,
) -> Vec<u8> {
    let len = (e.width * e.height * e.depth_or_layers) as usize * texel;
    read(b, &ReadSource::Texture { region, extent: e }, len)
}

fn shader<B: Gpu>(b: &mut B, source: &str, entry: &str, stage: ShaderStage) -> B::Shader {
    let module = naga::front::wgsl::parse_str(source).expect("test program parses");
    // Programs reading the sample index run only where the back end declares `SAMPLE_SHADING`.
    let capabilities =
        naga::valid::Capabilities::MULTISAMPLED_SHADING | naga::valid::Capabilities::IMMEDIATES;
    let info = naga::valid::Validator::new(naga::valid::ValidationFlags::all(), capabilities)
        .validate(&module)
        .expect("test program validates");
    let mut hasher = blake3::Hasher::new();
    hasher.update(source.as_bytes());
    hasher.update(entry.as_bytes());
    b.create_shader(&ShaderModule {
        module,
        info,
        entry_point: entry.into(),
        stage,
        key: *hasher.finalize().as_bytes(),
    })
    .expect("create_shader")
}

fn program<B: Gpu>(b: &mut B, source: &str, vs: &str, fs: &str) -> B::Program {
    let v = shader(b, source, vs, ShaderStage::Vertex);
    let f = shader(b, source, fs, ShaderStage::Fragment);
    let p = b
        .create_program(&Program::Render {
            vertex: &v,
            fragment: Some(&f),
        })
        .expect("create_program");
    b.destroy(Object::Shader(v));
    b.destroy(Object::Shader(f));
    p
}

fn f32_bits(v: [f32; 4]) -> [u32; 4] {
    v.map(f32::to_bits)
}

fn opaque() -> RenderTargetBlend {
    RenderTargetBlend {
        blend: None,
        writes: ColorWrites::all(),
    }
}

fn blend<B: Gpu>(b: &mut B, target: RenderTargetBlend) -> B::Blend {
    b.create_blend(&BlendDesc {
        targets: [target; MAX_COLOR_TARGETS],
        same_for_all: true,
        alpha_to_coverage: false,
        logic_op: None,
    })
    .expect("create_blend")
}

fn depth_test<B: Gpu>(b: &mut B, compare: Option<CompareFn>, write: bool) -> B::DepthStencil {
    b.create_depth_stencil(&DepthStencilDesc {
        depth_compare: compare,
        depth_write: write,
        stencil: None,
        stencil_read_mask: [0xff; 2],
        stencil_write_mask: [0xff; 2],
        depth_bounds: None,
    })
    .expect("create_depth_stencil")
}

/// The provoking vertex a test that draws no flat value asks for: Direct3D's first where the back end
/// has it, else the last, which every back end with either has (WebGL 2 without
/// `ANGLE_provoking_vertex`, OpenGL ES).
fn any_provoking<B: Gpu>(b: &B) -> ProvokingVertex {
    if b.caps().features.contains(Features::PROVOKING_VERTEX_FIRST) {
        ProvokingVertex::First
    } else {
        ProvokingVertex::Last
    }
}

fn raster<B: Gpu>(b: &mut B, cull: CullMode) -> B::Raster {
    b.create_raster(&RasterDesc {
        fill: FillMode::Solid,
        cull,
        front: FrontFace::CounterClockwise,
        depth_bias: 0,
        depth_bias_slope: 0,
        depth_bias_clamp: 0,
        depth_clip: true,
        scissor: false,
        line_width: 1.0f32.to_bits(),
        provoking: any_provoking(b),
        depth_minus_one: false,
        sample_mask: !0,
    })
    .expect("create_raster")
}

/// A layout of one stream of `vec2<f32>` positions at location 0.
fn positions<B: Gpu>(b: &mut B) -> B::VertexLayout {
    positions_by(b, StepMode::Vertex)
}

/// As [`positions`], a position each `step`.
fn positions_by<B: Gpu>(b: &mut B, step: StepMode) -> B::VertexLayout {
    let mut desc = VertexLayoutDesc {
        streams: [None; MAX_VERTEX_STREAMS],
        attributes: [None; MAX_VERTEX_STREAMS],
    };
    desc.streams[0] = Some(VertexStream { stride: 8, step });
    desc.attributes[0] = Some(VertexAttribute {
        location: 0,
        stream: 0,
        offset: 0,
        format: VertexFormat::Float32x2,
    });
    b.create_vertex_layout(&desc).expect("create_vertex_layout")
}

/// A layout of two streams of `vec2<f32>`, one element each `step`, at locations 0 and 1.
fn two_streams<B: Gpu>(b: &mut B, step: StepMode) -> B::VertexLayout {
    let mut desc = VertexLayoutDesc {
        streams: [None; MAX_VERTEX_STREAMS],
        attributes: [None; MAX_VERTEX_STREAMS],
    };
    for stream in 0..2 {
        desc.streams[stream] = Some(VertexStream { stride: 8, step });
        desc.attributes[stream] = Some(VertexAttribute {
            location: stream as u32,
            stream: stream as u8,
            offset: 0,
            format: VertexFormat::Float32x2,
        });
    }
    b.create_vertex_layout(&desc).expect("create_vertex_layout")
}

fn viewport(width: u32, height: u32) -> [Viewport; 1] {
    [Viewport {
        x: 0.0f32.to_bits(),
        y: 0.0f32.to_bits(),
        width: (width as f32).to_bits(),
        height: (height as f32).to_bits(),
        min_depth: 0.0f32.to_bits(),
        max_depth: 1.0f32.to_bits(),
    }]
}

fn floats(v: &[f32]) -> Vec<u8> {
    v.iter().flat_map(|f| f.to_le_bytes()).collect()
}

fn color_pass<'a, B: Gpu>(view: &'a B::TextureView, load: LoadOp<[u32; 4]>) -> PassDesc<'a, B> {
    let mut pass = PassDesc {
        colors: Default::default(),
        depth: None,
        empty: None,
        occlusion: None,
    };
    pass.colors[0] = Some(ColorAttachment {
        view,
        depth_slice: 0,
        resolve: None,
        load,
        store: StoreOp::Store,
    });
    pass
}

/// Asserts each byte is within `tolerance` of the expected one, naming the first texel that is not.
fn assert_close(got: &[u8], expected: &[u8], tolerance: u8, texel: usize, width: usize) {
    assert_eq!(got.len(), expected.len());
    for (i, (g, e)) in got.iter().zip(expected).enumerate() {
        if g.abs_diff(*e) > tolerance {
            let t = i / texel;
            panic!(
                "texel ({}, {}) is {:?}, expected {:?} within {tolerance}",
                t % width,
                t / width,
                &got[t * texel..t * texel + texel],
                &expected[t * texel..t * texel + texel]
            );
        }
    }
}

/// Buffer writes at any byte offset land in the order they were recorded, a read back sees the bytes
/// as they were when it was recorded, and reading back now gives the same.
pub fn buffer_writes_land_in_order_and_read_back<B: Gpu>(mut b: B) {
    let usage = BufferUsage::VERTEX | BufferUsage::COPY_SRC | BufferUsage::COPY_DST;
    let buf = buffer(&mut b, 64, usage);
    let mut expected = pattern(64, 11);
    b.write_buffer(&buf, 0, &expected, WriteMode::Discard);
    b.write_buffer(&buf, 3, &[1, 2, 3, 4, 5], WriteMode::Ordered);
    b.write_buffer(&buf, 5, &[9], WriteMode::Ordered);
    b.write_buffer(&buf, 40, &[7; 6], WriteMode::NoOverwrite);
    expected[3..8].copy_from_slice(&[1, 2, 9, 4, 5]);
    expected[40..46].fill(7);
    assert_eq!(read_buffer(&mut b, &buf, 0, 64), expected);

    let mut part = vec![0; 7];
    b.read_back_now(
        &ReadSource::Buffer {
            buffer: &buf,
            offset: 9,
            size: 7,
        },
        &mut part,
    )
    .expect("read_back_now");
    assert_eq!(part, expected[9..16]);

    // A write recorded after a read back does not change what it reads.
    let rb = b
        .read_back(&ReadSource::Buffer {
            buffer: &buf,
            offset: 0,
            size: 8,
        })
        .expect("read_back");
    b.write_buffer(&buf, 0, &[0xee; 8], WriteMode::Ordered);
    b.submit();
    b.wait_read(&rb);
    let mut first = [0; 8];
    b.finish_read(rb, &mut first);
    assert_eq!(first, expected[..8]);
    assert_eq!(read_buffer(&mut b, &buf, 0, 8), [0xee; 8]);
    ok(&mut b);
}

/// Texture writes with padded rows and layers land in the right texels of the right level and layer,
/// and read back tightly packed.
pub fn texture_writes_land_and_read_back<B: Gpu>(mut b: B) {
    needs(
        &b,
        Format::Rgba8Unorm,
        FormatUse::SAMPLE | FormatUse::COPY_OUT,
    );
    let usage = TextureUsage::SAMPLE | TextureUsage::COPY_SRC | TextureUsage::COPY_DST;
    let t = texture(&mut b, Format::Rgba8Unorm, (5, 3), 2, 2, usage);
    // Both layers of level 0, rows 24 bytes apart (20 used), layers 4 rows apart (3 used).
    let data = pattern(24 * 4 * 2, 3);
    b.write_texture(
        &region(&t, 0, 0, 0, 0),
        extent(5, 3, 2),
        &data,
        24,
        4,
        WriteMode::Ordered,
    );
    let level1 = pattern(16, 99);
    b.write_texture(
        &region(&t, 1, 1, 0, 0),
        extent(2, 1, 1),
        &level1,
        16,
        1,
        WriteMode::Ordered,
    );
    let patch = pattern(12 * 2, 200);
    b.write_texture(
        &region(&t, 0, 0, 1, 1),
        extent(3, 2, 1),
        &patch,
        12,
        2,
        WriteMode::Ordered,
    );

    let layer = |l: usize| -> Vec<u8> {
        (0..3)
            .flat_map(|y| data[l * 96 + y * 24..l * 96 + y * 24 + 20].to_vec())
            .collect()
    };
    let mut layer0 = layer(0);
    for y in 0..2 {
        let at = (1 + y) * 20 + 4;
        layer0[at..at + 12].copy_from_slice(&patch[y * 12..y * 12 + 12]);
    }
    let layer1 = layer(1);
    assert_eq!(
        read_texture(&mut b, region(&t, 0, 0, 0, 0), extent(5, 3, 1), 4),
        layer0
    );
    assert_eq!(
        read_texture(&mut b, region(&t, 0, 1, 0, 0), extent(5, 3, 1), 4),
        layer1
    );
    assert_eq!(
        read_texture(&mut b, region(&t, 1, 1, 0, 0), extent(2, 1, 1), 4),
        level1[..8]
    );
    let both: Vec<u8> = layer0.iter().chain(&layer1).copied().collect();
    assert_eq!(
        read_texture(&mut b, region(&t, 0, 0, 0, 0), extent(5, 3, 2), 4),
        both
    );
    let corner: Vec<u8> = (0..2)
        .flat_map(|y| layer0[y * 20 + 8..y * 20 + 16].to_vec())
        .collect();
    assert_eq!(
        read_texture(&mut b, region(&t, 0, 0, 2, 0), extent(2, 2, 1), 4),
        corner
    );

    needs(
        &b,
        Format::R32Float,
        FormatUse::SAMPLE | FormatUse::COPY_OUT,
    );
    let f = texture(&mut b, Format::R32Float, (3, 2), 1, 1, usage);
    let values = floats(&[1.5, -2.25, 1e-3, 65504.0, -0.0, 3.0e38]);
    b.write_texture(
        &region(&f, 0, 0, 0, 0),
        extent(3, 2, 1),
        &values,
        12,
        2,
        WriteMode::Discard,
    );
    assert_eq!(
        read_texture(&mut b, region(&f, 0, 0, 0, 0), extent(3, 2, 1), 4),
        values
    );
    ok(&mut b);
}

/// A copy or a write whose extent has a side of zero, or a copy of no bytes, changes nothing, whatever a back end does
/// for the format or the buffer: colours, half floats, blocks, depth, and buffers of indices alone and of vertices too.
pub fn a_copy_of_nothing_changes_nothing<B: Gpu>(mut b: B) {
    let usage = TextureUsage::SAMPLE | TextureUsage::COPY_SRC | TextureUsage::COPY_DST;
    let copies = BufferUsage::COPY_SRC | BufferUsage::COPY_DST;
    let given = pattern(1024, 5);
    let source = buffer(&mut b, 1024, copies);
    b.write_buffer(&source, 0, &given, WriteMode::Ordered);
    let kept = pattern(1024, 77);
    let buffers = [
        copies,
        copies | BufferUsage::INDEX,
        copies | BufferUsage::INDEX | BufferUsage::VERTEX,
    ]
    .map(|usage| buffer(&mut b, 1024, usage));
    for buffer in &buffers {
        b.write_buffer(buffer, 0, &kept, WriteMode::Ordered);
        b.copy_buffer(&source, 0, buffer, 4, 0);
        b.write_buffer(buffer, 4, &[], WriteMode::Ordered);
        let guest = HeldBytes {
            bytes: &Drifting::new(Vec::new()),
            memory_writer: &mut MemoryWriter::new(),
        };
        b.write_buffer_from(buffer, 4, guest, WriteMode::Ordered);
        b.clear_buffer(buffer, 4, 0, &[1]);
    }
    // One block or texel of each format, four texels wide and high.
    for (format, side, bytes) in [
        (Format::Rgba8Unorm, 1, 4),
        (Format::Rgba16Float, 1, 8),
        (Format::Rgba8Snorm, 1, 4),
        (Format::Bc1RgbaUnorm, 4, 8),
        (Format::Depth32Float, 1, 4),
    ] {
        if !b.caps().formats.uses[format as usize].contains(FormatUse::COPY_OUT) {
            continue;
        }
        let [t, other] = [(); 2].map(|()| texture(&mut b, format, (4, 4), 2, 1, usage));
        let blocks = 4 / side;
        let row = blocks * bytes;
        let texels: Vec<u8> = match format {
            Format::Depth32Float => floats(&[0.25; 32]),
            Format::Rgba16Float => [0x00, 0x3c].repeat(128),
            _ => vec![7; (row * blocks * 2) as usize],
        };
        let whole = extent(4, 4, 2);
        let at = |texture| region(texture, 0, 0, 0, 0);
        b.write_texture(&at(&t), whole, &texels, row, blocks, WriteMode::Ordered);
        let place = |buffer| CopyBufferTexture {
            buffer,
            offset: 0,
            row_pitch: 256,
            rows_per_layer: blocks,
        };
        for none in [extent(0, 4, 2), extent(4, 0, 2), extent(4, 4, 0)] {
            for buffer in &buffers {
                b.copy_texture_to_buffer(&at(&t), &place(buffer), none);
                b.copy_buffer_to_texture(&place(buffer), &at(&t), none);
            }
            b.copy_texture(&at(&other), &at(&t), none);
            for mode in [WriteMode::Ordered, WriteMode::Discard] {
                b.write_texture(&at(&t), none, &given, row, blocks, mode);
                let guest = HeldBytes {
                    bytes: &Drifting::new(given.clone()),
                    memory_writer: &mut MemoryWriter::new(),
                };
                b.write_texture_from(&at(&t), none, guest, row, blocks, mode);
            }
        }
        let len = texels.len();
        let source = ReadSource::Texture {
            region: at(&t),
            extent: whole,
        };
        assert_eq!(read(&mut b, &source, len), texels, "{format:?}");
    }
    for (n, buffer) in buffers.iter().enumerate() {
        // Indices are read through a copy, which takes the bytes a draw's indices are.
        assert_eq!(read_buffer(&mut b, buffer, 0, 1024), kept, "buffer {n}");
        b.copy_buffer(buffer, 0, &source, 0, 1024);
        assert_eq!(read_buffer(&mut b, &source, 0, 1024), kept, "buffer {n}");
    }
    ok(&mut b);
}

/// A read back of no bytes, no texels or no queries is one of nothing: it arrives, holds nothing, and the device goes on.
/// Results of no queries change no byte of the buffer they go to.
pub fn a_read_back_of_nothing_holds_nothing<B: Gpu>(mut b: B) {
    let copies = BufferUsage::COPY_SRC | BufferUsage::COPY_DST;
    let kept = pattern(64, 9);
    let buffer = buffer(&mut b, 64, copies);
    b.write_buffer(&buffer, 0, &kept, WriteMode::Ordered);
    let usage = TextureUsage::RENDER | TextureUsage::COPY_SRC;
    let texture = texture(&mut b, Format::Rgba8Unorm, (4, 4), 2, 1, usage);
    let bytes = |offset| ReadSource::Buffer {
        buffer: &buffer,
        offset,
        size: 0,
    };
    let texels = |extent| ReadSource::Texture {
        region: region(&texture, 0, 0, 0, 0),
        extent,
    };
    let sources = [
        bytes(0),
        bytes(5),
        bytes(64),
        texels(extent(0, 4, 2)),
        texels(extent(4, 0, 2)),
        texels(extent(4, 4, 0)),
    ];
    for (n, source) in sources.iter().enumerate() {
        let nothing = b
            .read_back(source)
            .unwrap_or_else(|e| panic!("source {n}: {e}"));
        b.submit();
        b.wait_read(&nothing);
        b.finish_read(nothing, &mut []);
        assert_eq!(b.status(), DeviceStatus::Ok, "source {n}");
    }
    if let Ok(set) = b.create_query_set(QueryKind::OcclusionAny, 2) {
        for first in [0, 2] {
            let nothing = b.read_queries(&set, first, 0).expect("read_queries");
            b.submit();
            b.wait_read(&nothing);
            b.finish_read(nothing, &mut []);
            let resolved = b.resolve_queries(&set, first, 0, &buffer, 64);
            assert_eq!(resolved, Ok(()), "from query {first}");
            assert_eq!(b.status(), DeviceStatus::Ok, "from query {first}");
        }
    }
    assert_eq!(read_buffer(&mut b, &buffer, 0, 64), kept);
    ok(&mut b);
}

/// A colour target the fragment stage has no output for keeps what it holds, blended or not, whichever of two it is; the
/// other takes the fragment's colour, or the sum of both.
pub fn a_target_the_fragment_stage_has_no_output_for_keeps_its_colours<B: Gpu>(mut b: B) {
    const N: u32 = 4;
    let covering = vertex_buffer(&mut b, &[-1.0, -1.0, 3.0, -1.0, -1.0, 3.0]);
    let vertex = shader(&mut b, CONSTANT, "vs", ShaderStage::Vertex);
    let add = BlendComponent {
        src: BlendFactor::One,
        dst: BlendFactor::One,
        op: BlendOp::Add,
    };
    let blended = RenderTargetBlend {
        blend: Some((add, add)),
        ..opaque()
    };
    let blocks = [opaque(), blended].map(|target| blend(&mut b, target));
    let ds = depth_test(&mut b, None, false);
    let rs = raster(&mut b, CullMode::None);
    let vl = positions(&mut b);
    let vp = viewport(N, N);
    for (written, over) in [(0, false), (1, false), (0, true), (1, true)] {
        let bl = &blocks[usize::from(over)];
        let source = format!(
            "@fragment fn fs() -> @location({written}) vec4<f32> {{ return vec4(1.0, 0.0, 0.0, 1.0); }}"
        );
        let fragment = shader(&mut b, &source, "fs", ShaderStage::Fragment);
        let p = Program::Render {
            vertex: &vertex,
            fragment: Some(&fragment),
        };
        let p = b.create_program(&p).expect("create_program");
        let (first, first_view) = rgba8_target(&mut b, N);
        let (second, second_view) = rgba8_target(&mut b, N);
        let clear = [0.2f32, 0.4, 0.6, 1.0].map(f32::to_bits);
        let mut pass = color_pass::<B>(&first_view, LoadOp::Clear(clear));
        pass.colors[1] = Some(ColorAttachment {
            view: &second_view,
            depth_slice: 0,
            resolve: None,
            load: LoadOp::Clear(clear),
            store: StoreOp::Store,
        });
        b.begin_pass(&pass);
        let streams = [Some(VertexBinding {
            buffer: &covering,
            offset: 0,
        })];
        let range = DrawRange::Vertices {
            first: 0,
            count: 3,
            first_instance: 0,
            instances: 1,
        };
        let topology = Topology::TriangleList;
        b.draw(&call(&p, bl, &ds, &rs, &vl, &streams, &vp, topology, range));
        b.end_pass();
        for (i, target) in [&first, &second].into_iter().enumerate() {
            let colours = read_texture(&mut b, region(target, 0, 0, 0, 0), extent(N, N, 1), 4);
            let texel = match (i == written, over) {
                (true, false) => [255, 0, 0, 255],
                (true, true) => [255, 102, 153, 255],
                (false, _) => [51, 102, 153, 255],
            };
            let texels = (N * N) as usize;
            assert_eq!(
                colours,
                texel.repeat(texels),
                "target {i}, output {written}, blended {over}"
            );
        }
    }
    ok(&mut b);
}

/// A program with no fragment stage draws depth alone: the colour target beside it keeps what it holds, blended or not, by a
/// second colour too.
pub fn a_draw_without_a_fragment_stage_leaves_its_colours<B: Gpu>(mut b: B) {
    const N: u32 = 4;
    let vertex = shader(&mut b, CONSTANT, "vs", ShaderStage::Vertex);
    let p = Program::Render {
        vertex: &vertex,
        fragment: None,
    };
    let p = b.create_program(&p).expect("create_program");
    let covering = vertex_buffer(&mut b, &[-1.0, -1.0, 3.0, -1.0, -1.0, 3.0]);
    let add = BlendComponent {
        src: BlendFactor::One,
        dst: BlendFactor::One,
        op: BlendOp::Add,
    };
    let blended = RenderTargetBlend {
        blend: Some((add, add)),
        ..opaque()
    };
    let by_second = BlendComponent {
        src: BlendFactor::Src1,
        ..add
    };
    let mut targets = vec![opaque(), blended];
    if b.caps().features.contains(Features::DUAL_SOURCE_BLEND) {
        targets.push(RenderTargetBlend {
            blend: Some((by_second, by_second)),
            ..opaque()
        });
    }
    let ds = depth_test(&mut b, Some(CompareFn::Less), true);
    let rs = raster(&mut b, CullMode::None);
    let vl = positions(&mut b);
    let vp = viewport(N, N);
    let usage = TextureUsage::RENDER | TextureUsage::COPY_SRC;
    for target in targets {
        let bl = blend(&mut b, target);
        let (t, v) = rgba8_target(&mut b, N);
        let depth = texture(&mut b, Format::Depth32Float, (N, N), 1, 1, usage);
        let dv = view(&mut b, &depth, Format::Depth32Float);
        let clear = [0.2f32, 0.4, 0.6, 1.0].map(f32::to_bits);
        let mut pass = color_pass::<B>(&v, LoadOp::Clear(clear));
        pass.depth = Some(DepthAttachment {
            view: &dv,
            depth: Some(AspectOps {
                load: LoadOp::Clear(1.0f32.to_bits()),
                store: StoreOp::Store,
                read_only: false,
            }),
            stencil: None,
        });
        b.begin_pass(&pass);
        let streams = [Some(VertexBinding {
            buffer: &covering,
            offset: 0,
        })];
        let range = DrawRange::Vertices {
            first: 0,
            count: 3,
            first_instance: 0,
            instances: 1,
        };
        let topology = Topology::TriangleList;
        b.draw(&call(
            &p, &bl, &ds, &rs, &vl, &streams, &vp, topology, range,
        ));
        b.end_pass();
        let whole = extent(N, N, 1);
        let texels = (N * N) as usize;
        let colours = read_texture(&mut b, region(&t, 0, 0, 0, 0), whole, 4);
        assert_eq!(colours, [51, 102, 153, 255].repeat(texels));
        let depths = read_texture(&mut b, region(&depth, 0, 0, 0, 0), whole, 4);
        assert_eq!(depths, 0.5f32.to_le_bytes().repeat(texels));
    }
    ok(&mut b);
}

/// A query never begun counts nothing: read back beside one that counted a draw, and written into a buffer, it is zero.
pub fn a_query_never_begun_counts_nothing<B: Gpu>(mut b: B) {
    const N: u32 = 4;
    let set = b
        .create_query_set(QueryKind::OcclusionAny, 3)
        .expect("a set");
    let covering = vertex_buffer(&mut b, &[-1.0, -1.0, 3.0, -1.0, -1.0, 3.0]);
    let p = program(&mut b, CONSTANT, "vs", "fs");
    let bl = blend(&mut b, opaque());
    let ds = depth_test(&mut b, None, false);
    let rs = raster(&mut b, CullMode::None);
    let vl = positions(&mut b);
    let vp = viewport(N, N);
    let (_t, v) = rgba8_target(&mut b, N);
    let mut pass = color_pass::<B>(&v, LoadOp::Clear([0; 4]));
    pass.occlusion = Some(&set);
    b.begin_pass(&pass);
    b.begin_query(1);
    let streams = [Some(VertexBinding {
        buffer: &covering,
        offset: 0,
    })];
    let range = DrawRange::Vertices {
        first: 0,
        count: 3,
        first_instance: 0,
        instances: 1,
    };
    let topology = Topology::TriangleList;
    b.draw(&call(
        &p, &bl, &ds, &rs, &vl, &streams, &vp, topology, range,
    ));
    b.end_query();
    b.end_pass();
    let copies = BufferUsage::COPY_SRC | BufferUsage::COPY_DST;
    let out = buffer(&mut b, 24, copies);
    b.write_buffer(&out, 0, &[0xee; 24], WriteMode::Ordered);
    b.resolve_queries(&set, 0, 3, &out, 0)
        .expect("resolve_queries");
    let held = b.read_queries(&set, 0, 3).expect("read_queries");
    b.submit();
    b.wait_read(&held);
    let mut counts = [0xee; 24];
    b.finish_read(held, &mut counts);
    let resolved = read_buffer(&mut b, &out, 0, 24);
    for (what, counts) in [("read", &counts[..]), ("resolved", &resolved[..])] {
        assert_eq!(counts[..8], [0; 8], "{what}: the first, never begun");
        let passed = counts[8..16].iter().any(|byte| *byte > 0);
        assert!(passed, "{what}: the second, whose draw covers the target");
        assert_eq!(counts[16..], [0; 8], "{what}: the third, never begun");
    }
    ok(&mut b);
}

/// A level is never narrower than a texel: of textures one texel high or wide, each level is written, copied into another
/// texture, copied into a buffer and out of it, and read back, whatever a back end does for the format.
pub fn a_level_is_at_least_a_texel_each_way<B: Gpu>(mut b: B) {
    let usage = TextureUsage::SAMPLE | TextureUsage::COPY_SRC | TextureUsage::COPY_DST;
    let copies = BufferUsage::COPY_SRC | BufferUsage::COPY_DST;
    // Each format, whether its stencil is meant, one block's side and its bytes.
    for (format, stencil, side, bytes) in [
        (Format::Rgba8Unorm, false, 1, 4),
        (Format::Rgba8Snorm, false, 1, 4),
        (Format::Rgba16Float, false, 1, 8),
        (Format::Rgb32Float, false, 1, 12),
        (Format::Rgb9e5Float, false, 1, 4),
        (Format::Depth32Float, false, 1, 4),
        (Format::Depth24PlusStencil8, true, 1, 1),
        (Format::Bc1RgbaUnorm, false, 4, 8),
    ] {
        if !b.caps().formats.uses[format as usize].contains(FormatUse::COPY_OUT) {
            continue;
        }
        for (width, height) in [(8 * side, side), (side, 8 * side)] {
            let mips = 4 + side / 2;
            let made = [(); 3].map(|()| texture(&mut b, format, (width, height), 1, mips, usage));
            let [written, copied, through] = &made;
            let at = |texture, mip| TextureRegion {
                stencil,
                ..region(texture, mip, 0, 0, 0)
            };
            // A level's size in blocks, and the texels of its whole blocks.
            let blocks = |mip: u32| [width, height].map(|n: u32| (n >> mip).max(1).div_ceil(side));
            let texels = |mip: u32| {
                let [columns, rows] = blocks(mip);
                let block = |k: u32| (0..bytes).map(move |i| (k + i, i));
                let all = (0..columns * rows).flat_map(block);
                // Every fourth byte is 0x3f, so each float is finite and each depth within one.
                all.map(|(k, i)| match i % 4 {
                    3 => 0x3f,
                    _ => (16 * mip + k) as u8,
                })
                .collect::<Vec<u8>>()
            };
            let buffer = buffer(&mut b, 256 * 8, copies);
            for mip in 0..mips {
                let [columns, rows] = blocks(mip);
                let whole = extent(columns * side, rows * side, 1);
                let row = columns * bytes;
                b.write_texture(
                    &at(written, mip),
                    whole,
                    &texels(mip),
                    row,
                    rows,
                    WriteMode::Ordered,
                );
                // Between textures both aspects go together.
                let both = |texture| region(texture, mip, 0, 0, 0);
                b.copy_texture(&both(written), &both(copied), whole);
                let place = CopyBufferTexture {
                    buffer: &buffer,
                    offset: 0,
                    row_pitch: 256,
                    rows_per_layer: rows,
                };
                b.copy_texture_to_buffer(&at(copied, mip), &place, whole);
                b.copy_buffer_to_texture(&place, &at(through, mip), whole);
            }
            for mip in 0..mips {
                let [columns, rows] = blocks(mip);
                let whole = extent(columns * side, rows * side, 1);
                for texture in &made {
                    let source = ReadSource::Texture {
                        region: at(texture, mip),
                        extent: whole,
                    };
                    let want = texels(mip);
                    assert_eq!(
                        read(&mut b, &source, want.len()),
                        want,
                        "{format:?}, {width} by {height}, level {mip}"
                    );
                }
            }
        }
    }
    ok(&mut b);
}

/// Copies between buffers (at byte offsets, and within one buffer), from a buffer into a texture at a
/// 256-byte and at a tight row pitch over several rows, between textures, and from a texture into a
/// buffer (at offset 0, and at an offset over two layers) move exactly the bytes they name.
pub fn copies_move_bytes_exactly<B: Gpu>(mut b: B) {
    needs(
        &b,
        Format::Rgba8Unorm,
        FormatUse::SAMPLE | FormatUse::COPY_OUT,
    );
    let usage = BufferUsage::COPY_SRC | BufferUsage::COPY_DST;
    let src = buffer(&mut b, 1024, usage);
    let dst = buffer(&mut b, 1024, usage);
    let src_bytes = pattern(1024, 5);
    let mut dst_bytes = pattern(1024, 77);
    b.write_buffer(&src, 0, &src_bytes, WriteMode::Discard);
    b.write_buffer(&dst, 0, &dst_bytes, WriteMode::Discard);
    b.copy_buffer(&src, 1, &dst, 2, 6);
    dst_bytes[2..8].copy_from_slice(&src_bytes[1..7]);
    b.copy_buffer(&dst, 100, &dst, 200, 16);
    dst_bytes.copy_within(100..116, 200);
    // 300 bytes whose ends sit at different places in their words: 76 words touched, more than
    // one workgroup of 64 of a back end merging words in a program.
    b.copy_buffer(&src, 301, &dst, 514, 300);
    dst_bytes[514..814].copy_from_slice(&src_bytes[301..601]);
    assert_eq!(read_buffer(&mut b, &dst, 0, 1024), dst_bytes);

    let tusage = TextureUsage::SAMPLE | TextureUsage::COPY_SRC | TextureUsage::COPY_DST;
    let a = texture(&mut b, Format::Rgba8Unorm, (4, 4), 1, 1, tusage);
    let mut a_bytes = pattern(64, 140);
    b.write_texture(
        &region(&a, 0, 0, 0, 0),
        extent(4, 4, 1),
        &a_bytes,
        16,
        4,
        WriteMode::Ordered,
    );
    // Two rows of three texels from offset 256 at a pitch of 256, then two rows at a tight pitch of
    // 12 bytes (which WebGPU refuses, so its back end repacks them).
    b.copy_buffer_to_texture(
        &CopyBufferTexture {
            buffer: &src,
            offset: 256,
            row_pitch: 256,
            rows_per_layer: 2,
        },
        &region(&a, 0, 0, 1, 1),
        extent(3, 2, 1),
    );
    for y in 0..2 {
        let at = (1 + y) * 16 + 4;
        a_bytes[at..at + 12].copy_from_slice(&src_bytes[256 + y * 256..256 + y * 256 + 12]);
    }
    b.copy_buffer_to_texture(
        &CopyBufferTexture {
            buffer: &src,
            offset: 12,
            row_pitch: 12,
            rows_per_layer: 2,
        },
        &region(&a, 0, 0, 0, 2),
        extent(3, 2, 1),
    );
    for y in 0..2 {
        let at = (2 + y) * 16;
        a_bytes[at..at + 12].copy_from_slice(&src_bytes[12 + y * 12..24 + y * 12]);
    }
    assert_eq!(
        read_texture(&mut b, region(&a, 0, 0, 0, 0), extent(4, 4, 1), 4),
        a_bytes
    );

    let c = texture(&mut b, Format::Rgba8Unorm, (4, 4), 1, 1, tusage);
    let mut c_bytes = pattern(64, 33);
    b.write_texture(
        &region(&c, 0, 0, 0, 0),
        extent(4, 4, 1),
        &c_bytes,
        16,
        4,
        WriteMode::Ordered,
    );
    b.copy_texture(
        &region(&a, 0, 0, 1, 1),
        &region(&c, 0, 0, 0, 2),
        extent(2, 2, 1),
    );
    for y in 0..2 {
        let (from, to) = ((1 + y) * 16 + 4, (2 + y) * 16);
        c_bytes[to..to + 8].copy_from_slice(&a_bytes[from..from + 8]);
    }
    b.copy_texture_to_buffer(
        &region(&c, 0, 0, 0, 0),
        &CopyBufferTexture {
            buffer: &dst,
            offset: 0,
            row_pitch: 256,
            rows_per_layer: 4,
        },
        extent(4, 4, 1),
    );
    for y in 0..4 {
        dst_bytes[y * 256..y * 256 + 16].copy_from_slice(&c_bytes[y * 16..y * 16 + 16]);
    }
    assert_eq!(read_buffer(&mut b, &dst, 0, 1024), dst_bytes);

    // Two layers of two rows of three texels from (1, 1) into a buffer at offset 12, rows 20 bytes
    // apart and layers three rows apart: the bytes between rows and layers keep their values.
    let layered = texture(&mut b, Format::Rgba8Unorm, (4, 4), 2, 1, tusage);
    let l_bytes = pattern(128, 201);
    b.write_texture(
        &region(&layered, 0, 0, 0, 0),
        extent(4, 4, 2),
        &l_bytes,
        16,
        4,
        WriteMode::Ordered,
    );
    let out = buffer(&mut b, 160, usage);
    let mut out_bytes = pattern(160, 3);
    b.write_buffer(&out, 0, &out_bytes, WriteMode::Discard);
    b.copy_texture_to_buffer(
        &region(&layered, 0, 0, 1, 1),
        &CopyBufferTexture {
            buffer: &out,
            offset: 12,
            row_pitch: 20,
            rows_per_layer: 3,
        },
        extent(3, 2, 2),
    );
    for layer in 0..2 {
        for y in 0..2 {
            let to = 12 + layer * 60 + y * 20;
            let from = layer * 64 + (1 + y) * 16 + 4;
            out_bytes[to..to + 12].copy_from_slice(&l_bytes[from..from + 12]);
        }
    }
    assert_eq!(read_buffer(&mut b, &out, 0, 160), out_bytes);
    ok(&mut b);
}

/// A pass's clear load writes the value in each target's format exactly (unorm rounded to nearest), and a buffer clear repeats
/// its pattern over exactly its range.
pub fn clears_fill_exactly<B: Gpu>(mut b: B) {
    let usage = TextureUsage::RENDER | TextureUsage::COPY_SRC;
    for (format, value, expected) in [
        // 63.75, 216.75 and 140.25 steps: rounded to nearest, as WebGPU does and within the 0.6
        // step Direct3D allows.
        (
            Format::Rgba8Unorm,
            f32_bits([0.25, 0.85, 0.55, 1.0]),
            vec![64u8, 217, 140, 255],
        ),
        (
            Format::R32Uint,
            [0xdead_beef, 0, 0, 0],
            0xdead_beefu32.to_le_bytes().to_vec(),
        ),
        (
            Format::R32Float,
            f32_bits([-1.5, 0.0, 0.0, 0.0]),
            (-1.5f32).to_le_bytes().to_vec(),
        ),
    ] {
        needs(&b, format, FormatUse::RENDER | FormatUse::COPY_OUT);
        let t = texture(&mut b, format, (3, 2), 1, 1, usage);
        let v = view(&mut b, &t, format);
        b.begin_pass(&color_pass::<B>(&v, LoadOp::Clear(value)));
        b.end_pass();
        let texel = expected.len();
        let got = read_texture(&mut b, region(&t, 0, 0, 0, 0), extent(3, 2, 1), texel);
        assert_eq!(got, expected.repeat(6), "{format:?}");
    }
    let buf = buffer(&mut b, 32, BufferUsage::COPY_SRC | BufferUsage::COPY_DST);
    let mut bytes = pattern(32, 9);
    b.write_buffer(&buf, 0, &bytes, WriteMode::Discard);
    b.clear_buffer(&buf, 4, 16, &[1, 2, 3, 4]);
    for i in 0..4 {
        bytes[4 + i * 4..8 + i * 4].copy_from_slice(&[1, 2, 3, 4]);
    }
    assert_eq!(read_buffer(&mut b, &buf, 0, 32), bytes);
    ok(&mut b);
}

/// A buffer clear longer than any one write fills exactly its range: in a 2048-byte buffer holding
/// a fixed pattern, clears of 768 and of 1280 bytes from byte 16 (4 and 16-byte patterns) leave
/// their range holding the pattern repeated and every byte around it as it was.
pub fn a_long_buffer_clear_fills_exactly_its_range<B: Gpu>(mut b: B) {
    for (size, fill) in [(768u64, &[1u8, 2, 3, 4][..]), (1280, &[9u8; 16][..])] {
        let fill: Vec<u8> = fill.iter().enumerate().map(|(i, v)| v + i as u8).collect();
        let buf = buffer(&mut b, 2048, BufferUsage::COPY_SRC | BufferUsage::COPY_DST);
        let mut bytes = pattern(2048, 5);
        b.write_buffer(&buf, 0, &bytes, WriteMode::Discard);
        b.clear_buffer(&buf, 16, size, &fill);
        for (i, byte) in bytes[16..16 + size as usize].iter_mut().enumerate() {
            *byte = fill[i % fill.len()];
        }
        assert_eq!(read_buffer(&mut b, &buf, 0, 2048), bytes, "{size} bytes");
    }
    ok(&mut b);
}

const TRIANGLE: &str = "
@vertex fn vs(@location(0) p: vec2<f32>) -> @builtin(position) vec4<f32> {
    return vec4<f32>(p, 0.5, 1.0);
}
@fragment fn fs() -> @location(0) vec4<f32> {
    return vec4<f32>(0.2, 0.6, 1.0, 1.0);
}
";

/// A counter-clockwise triangle colours exactly the pixels whose centres it holds (no centre lies near
/// an edge, so every rule agrees), and a clockwise one is culled as a back face.
pub fn triangle_covers_the_pixels_whose_centres_it_holds<B: Gpu>(mut b: B) {
    needs(
        &b,
        Format::Rgba8Unorm,
        FormatUse::RENDER | FormatUse::COPY_OUT,
    );
    const N: u32 = 16;
    let front = [[-0.927f32, -0.819], [0.855, -0.526], [-0.337, 0.904]];
    let back = [[0.3f32, 0.95], [0.95, 0.95], [0.95, 0.3]];
    let verts: Vec<f32> = front.iter().chain(&back).flatten().copied().collect();
    let vb = buffer(&mut b, 48, BufferUsage::VERTEX | BufferUsage::COPY_DST);
    b.write_buffer(&vb, 0, &floats(&verts), WriteMode::Discard);
    let t = texture(
        &mut b,
        Format::Rgba8Unorm,
        (N, N),
        1,
        1,
        TextureUsage::RENDER | TextureUsage::COPY_SRC,
    );
    let v = view(&mut b, &t, Format::Rgba8Unorm);
    let p = program(&mut b, TRIANGLE, "vs", "fs");
    let (bl, ds, rs, vl) = (
        blend(&mut b, opaque()),
        depth_test(&mut b, None, false),
        raster(&mut b, CullMode::Back),
        positions(&mut b),
    );
    let vp = viewport(N, N);
    let streams = [Some(VertexBinding {
        buffer: &vb,
        offset: 0,
    })];
    b.begin_pass(&color_pass::<B>(
        &v,
        LoadOp::Clear(f32_bits([0.0, 0.0, 0.0, 1.0])),
    ));
    b.draw(&DrawCall {
        program: &p,
        blend: &bl,
        depth_stencil: &ds,
        raster: &rs,
        vertex_layout: &vl,
        bindings: [None; MAX_BINDING_SETS],
        vertex_buffers: &streams,
        index: None,
        topology: Topology::TriangleList,
        restart: false,
        viewports: &vp,
        scissors: &[],
        blend_constant: [0; 4],
        stencil_reference: [0; 2],
        immediates: &[],
        range: DrawRange::Vertices {
            first: 0,
            count: 6,
            first_instance: 0,
            instances: 1,
        },
    });
    b.end_pass();
    let got = read_texture(&mut b, region(&t, 0, 0, 0, 0), extent(N, N, 1), 4);

    // Each centre's signed distance in pixels to each edge of the front triangle.
    let px = |c: [f32; 2]| {
        (
            (f64::from(c[0]) + 1.0) * 0.5 * f64::from(N),
            (1.0 - f64::from(c[1])) * 0.5 * f64::from(N),
        )
    };
    let corners: Vec<(f64, f64)> = front.iter().map(|&c| px(c)).collect();
    let mut expected = Vec::new();
    for y in 0..N {
        for x in 0..N {
            let q = (f64::from(x) + 0.5, f64::from(y) + 0.5);
            let d: Vec<f64> = (0..3)
                .map(|i| {
                    let (a, c) = (corners[i], corners[(i + 1) % 3]);
                    let len = ((c.0 - a.0).powi(2) + (c.1 - a.1).powi(2)).sqrt();
                    ((c.0 - a.0) * (q.1 - a.1) - (c.1 - a.1) * (q.0 - a.0)) / len
                })
                .collect();
            assert!(
                d.iter().all(|e| e.abs() > 0.01),
                "test triangle passes near pixel ({x}, {y})"
            );
            let inside = d.iter().all(|&e| e < 0.0) || d.iter().all(|&e| e > 0.0);
            expected.extend_from_slice(if inside {
                &[51, 153, 255, 255]
            } else {
                &[0, 0, 0, 255]
            });
        }
    }
    assert_close(&got, &expected, 0, 4, N as usize);
    ok(&mut b);
}

const TEXTURED: &str = "
struct Params { color: vec4<f32>, depth: f32 }
@group(0) @binding(0) var<uniform> params: Params;
@group(0) @binding(16) var samp: sampler;
@group(0) @binding(32) var tex: texture_2d<f32>;
struct Out { @builtin(position) pos: vec4<f32>, @location(0) uv: vec2<f32> }
@vertex fn vs(@location(0) p: vec2<f32>) -> Out {
    var o: Out;
    o.pos = vec4<f32>(p, params.depth, 1.0);
    o.uv = vec2<f32>(p.x * 0.5 + 0.5, 0.5 - p.y * 0.5);
    return o;
}
@fragment fn flat() -> @location(0) vec4<f32> {
    return params.color;
}
@fragment fn textured(i: Out) -> @location(0) vec4<f32> {
    return textureSample(tex, samp, i.uv);
}
";

/// Three draws into a colour and a depth target: an opaque left half nearer the viewer; a textured
/// quad over all of it, behind the left half, blended over the clear colour by the texture's alpha;
/// then a quad between the two depths, tested `Greater` and writing green only, which lands on the
/// left half alone. Exact where nothing is blended, within one step where it is.
pub fn textured_draw_with_depth_and_blending<B: Gpu>(mut b: B) {
    needs(
        &b,
        Format::Rgba8Unorm,
        FormatUse::RENDER | FormatUse::BLEND | FormatUse::SAMPLE | FormatUse::COPY_OUT,
    );
    needs(&b, Format::Depth32Float, FormatUse::DEPTH_STENCIL);
    const N: u32 = 4;
    let color = texture(
        &mut b,
        Format::Rgba8Unorm,
        (N, N),
        1,
        1,
        TextureUsage::RENDER | TextureUsage::COPY_SRC,
    );
    let color_view = view(&mut b, &color, Format::Rgba8Unorm);
    let depth = texture(
        &mut b,
        Format::Depth32Float,
        (N, N),
        1,
        1,
        TextureUsage::RENDER,
    );
    let depth_view = view(&mut b, &depth, Format::Depth32Float);

    let mut texels = Vec::new();
    for j in 0..N {
        for i in 0..N {
            texels.extend_from_slice(&[
                (i * 60 + 15) as u8,
                (j * 60 + 15) as u8,
                ((i + j) * 20 + 10) as u8,
                128,
            ]);
        }
    }
    let tex = texture(
        &mut b,
        Format::Rgba8Unorm,
        (N, N),
        1,
        1,
        TextureUsage::SAMPLE | TextureUsage::COPY_DST,
    );
    b.write_texture(
        &region(&tex, 0, 0, 0, 0),
        extent(N, N, 1),
        &texels,
        N * 4,
        N,
        WriteMode::Ordered,
    );
    let tex_view = view(&mut b, &tex, Format::Rgba8Unorm);
    let sampler = b
        .create_sampler(&SamplerDesc {
            min: Filter::Nearest,
            mag: Filter::Nearest,
            mip: Filter::Nearest,
            address: [AddressMode::Clamp; 3],
            lod_range: [0.0f32.to_bits(), 32.0f32.to_bits()],
            anisotropy: 1,
            compare: None,
            border: BorderColor::TransparentBlack,
        })
        .expect("create_sampler");

    // Parameters of the three draws, one per 256-byte step: colour, then depth.
    let step = u64::from(b.caps().limits.min_uniform_offset_alignment.max(256));
    let uniforms = buffer(
        &mut b,
        step * 3,
        BufferUsage::UNIFORM | BufferUsage::COPY_DST,
    );
    for (k, params) in [
        [1.0, 0.0, 0.0, 1.0, 0.25],
        [0.0, 0.0, 0.0, 0.0, 0.5],
        [0.0, 1.0, 0.0, 1.0, 0.375],
    ]
    .iter()
    .enumerate()
    {
        b.write_buffer(
            &uniforms,
            step * k as u64,
            &floats(params),
            WriteMode::Ordered,
        );
    }
    let set = |b: &mut B, k: u64, textured: bool| {
        let mut entries = vec![BindingEntry {
            binding: 0,
            stages: StageSet::VERTEX | StageSet::FRAGMENT,
            resource: BindingResource::UniformBuffer(BufferRange {
                buffer: &uniforms,
                offset: step * k,
                size: 32,
            }),
        }];
        if textured {
            entries.push(BindingEntry {
                binding: 16,
                stages: StageSet::FRAGMENT,
                resource: BindingResource::Sampler(&sampler),
            });
            entries.push(BindingEntry {
                binding: 32,
                stages: StageSet::FRAGMENT,
                resource: BindingResource::Texture(&tex_view),
            });
        }
        b.create_binding_set(&entries).expect("create_binding_set")
    };
    let sets = [
        set(&mut b, 0, false),
        set(&mut b, 1, true),
        set(&mut b, 2, false),
    ];

    let quads = [
        -1.0f32, -1.0, 0.0, -1.0, -1.0, 1.0, 0.0, 1.0, -1.0, -1.0, 1.0, -1.0, -1.0, 1.0, 1.0, 1.0,
    ];
    let vb = buffer(&mut b, 64, BufferUsage::VERTEX | BufferUsage::COPY_DST);
    b.write_buffer(&vb, 0, &floats(&quads), WriteMode::Discard);
    let flat = program(&mut b, TEXTURED, "vs", "flat");
    let textured = program(&mut b, TEXTURED, "vs", "textured");
    let over = blend(
        &mut b,
        RenderTargetBlend {
            blend: Some((
                BlendComponent {
                    src: BlendFactor::SrcAlpha,
                    dst: BlendFactor::OneMinusSrcAlpha,
                    op: BlendOp::Add,
                },
                BlendComponent {
                    src: BlendFactor::One,
                    dst: BlendFactor::Zero,
                    op: BlendOp::Add,
                },
            )),
            writes: ColorWrites::all(),
        },
    );
    let opaque_blend = blend(&mut b, opaque());
    let green_only = blend(
        &mut b,
        RenderTargetBlend {
            blend: None,
            writes: ColorWrites::G,
        },
    );
    let nearer = depth_test(&mut b, Some(CompareFn::Less), true);
    let further = depth_test(&mut b, Some(CompareFn::Greater), false);
    let rs = raster(&mut b, CullMode::None);
    let vl = positions(&mut b);
    let vp = viewport(N, N);
    let streams = [Some(VertexBinding {
        buffer: &vb,
        offset: 0,
    })];

    let mut pass = color_pass::<B>(&color_view, LoadOp::Clear(f32_bits([0.0, 0.0, 1.0, 1.0])));
    pass.depth = Some(DepthAttachment {
        view: &depth_view,
        depth: Some(AspectOps {
            load: LoadOp::Clear(1.0f32.to_bits()),
            store: StoreOp::Store,
            read_only: false,
        }),
        stencil: None,
    });
    b.begin_pass(&pass);
    let draws = [
        (&flat, &opaque_blend, &nearer, &sets[0], 0),
        (&textured, &over, &nearer, &sets[1], 4),
        (&flat, &green_only, &further, &sets[2], 4),
    ];
    for (program, blend, depth_stencil, set, first) in draws {
        b.draw(&DrawCall {
            program,
            blend,
            depth_stencil,
            raster: &rs,
            vertex_layout: &vl,
            bindings: [Some(set), None, None, None],
            vertex_buffers: &streams,
            index: None,
            topology: Topology::TriangleStrip,
            restart: false,
            viewports: &vp,
            scissors: &[],
            blend_constant: [0; 4],
            stencil_reference: [0; 2],
            immediates: &[],
            range: DrawRange::Vertices {
                first,
                count: 4,
                first_instance: 0,
                instances: 1,
            },
        });
    }
    b.end_pass();
    let got = read_texture(&mut b, region(&color, 0, 0, 0, 0), extent(N, N, 1), 4);

    let a = 128.0 / 255.0;
    let mut expected = Vec::new();
    for y in 0..N as usize {
        for x in 0..N as usize {
            if x < 2 {
                expected.extend_from_slice(&[255, 255, 0, 255]);
            } else {
                let t = &texels[(y * N as usize + x) * 4..][..4];
                let mix = |c: u8, d: f64| {
                    ((f64::from(c) / 255.0 * a + d * (1.0 - a)) * 255.0).round() as u8
                };
                expected.extend_from_slice(&[mix(t[0], 0.0), mix(t[1], 0.0), mix(t[2], 1.0), 128]);
            }
        }
    }
    assert_close(&got, &expected, 1, 4, N as usize);
    ok(&mut b);
}

/// The window a back end given to [`tests!`] presents into where its host gave it one.
const PRESENT_WINDOW: u32 = 1;

/// A surface of the host's window takes cleared frames one after another, and the device keeps working;
/// a back end built alone whose host named no window answers that the call broke a rule, asking for a
/// window it was never given, and keeps working too.
///
/// The interface has no call that gives a back end a window: a host names its windows to the
/// implementation itself, so on a machine without a display (the build machines) no value given to
/// [`tests!`] has one. "This host has no window of that number" is [`GpuError::Invalid`], the same
/// answer every time it is asked; a refusal of any other kind (the feature absent, memory, a lost
/// device) is the back end refusing to present, and fails. What the host then shows is read by each
/// implementation's own test, since only the host can see its window.
pub fn presents_cleared_frames<B: Gpu>(mut b: B) {
    needs(&b, Format::Rgba8Unorm, FormatUse::PRESENT);
    let surface = match b.create_surface(PRESENT_WINDOW) {
        Ok(surface) => surface,
        Err(GpuError::Invalid(no_window)) => {
            assert_eq!(
                b.status(),
                DeviceStatus::Ok,
                "a window the host never named loses no device"
            );
            match b.create_surface(PRESENT_WINDOW) {
                Err(GpuError::Invalid(again)) => assert_eq!(
                    again, no_window,
                    "a window the host never named is refused the same way each time"
                ),
                other => panic!(
                    "window {PRESENT_WINDOW} was refused ({no_window}), then answered {:?}",
                    other.map(|_| ())
                ),
            }
            ok(&mut b);
            return;
        }
        Err(refused) => panic!("the back end refused to present: {refused:?}"),
    };
    b.configure_surface(&surface, Format::Rgba8Unorm, 4, 4, true)
        .expect("configure_surface");
    for value in [[0.2, 0.4, 0.6, 1.0], [1.0, 0.0, 0.2, 1.0]] {
        let v = b.current_texture(&surface).expect("current_texture");
        b.begin_pass(&color_pass::<B>(&v, LoadOp::Clear(f32_bits(value))));
        b.end_pass();
        b.present(&surface).expect("present");
        assert_eq!(b.status(), DeviceStatus::Ok);
    }
    ok(&mut b);
}

/// Draws `count` vertices from `first` of `vb` with fixed state into an `n` by `n` viewport.
#[allow(clippy::too_many_arguments)]
fn draw<B: Gpu>(
    b: &mut B,
    program: &B::Program,
    blend: &B::Blend,
    depth_stencil: &B::DepthStencil,
    raster: &B::Raster,
    layout: &B::VertexLayout,
    vb: &B::Buffer,
    topology: Topology,
    first: u32,
    count: u32,
    n: u32,
) {
    let vp = viewport(n, n);
    let streams = [Some(VertexBinding {
        buffer: vb,
        offset: 0,
    })];
    b.draw(&DrawCall {
        program,
        blend,
        depth_stencil,
        raster,
        vertex_layout: layout,
        bindings: [None; MAX_BINDING_SETS],
        vertex_buffers: &streams,
        index: None,
        topology,
        restart: false,
        viewports: &vp,
        scissors: &[],
        blend_constant: [0; 4],
        stencil_reference: [0; 2],
        immediates: &[],
        range: DrawRange::Vertices {
            first,
            count,
            first_instance: 0,
            instances: 1,
        },
    });
}

/// A layout of one stream of a `vec2<f32>` position at location 0 and one `f32` at location 1.
fn positions_and_values<B: Gpu>(b: &mut B) -> B::VertexLayout {
    let mut desc = VertexLayoutDesc {
        streams: [None; MAX_VERTEX_STREAMS],
        attributes: [None; MAX_VERTEX_STREAMS],
    };
    desc.streams[0] = Some(VertexStream {
        stride: 12,
        step: StepMode::Vertex,
    });
    desc.attributes[0] = Some(VertexAttribute {
        location: 0,
        stream: 0,
        offset: 0,
        format: VertexFormat::Float32x2,
    });
    desc.attributes[1] = Some(VertexAttribute {
        location: 1,
        stream: 0,
        offset: 8,
        format: VertexFormat::Float32x1,
    });
    b.create_vertex_layout(&desc).expect("create_vertex_layout")
}

fn raster_with<B: Gpu>(b: &mut B, provoking: ProvokingVertex) -> B::Raster {
    b.create_raster(&RasterDesc {
        fill: FillMode::Solid,
        cull: CullMode::None,
        front: FrontFace::CounterClockwise,
        depth_bias: 0,
        depth_bias_slope: 0,
        depth_bias_clamp: 0,
        depth_clip: true,
        scissor: false,
        line_width: 1.0f32.to_bits(),
        provoking,
        depth_minus_one: false,
        sample_mask: !0,
    })
    .expect("create_raster")
}

/// An `n` by `n` `rgba8unorm` target that can be read back, and its view.
fn rgba8_target<B: Gpu>(b: &mut B, n: u32) -> (B::Texture, B::TextureView) {
    needs(
        b,
        Format::Rgba8Unorm,
        FormatUse::RENDER | FormatUse::COPY_OUT,
    );
    let t = texture(
        b,
        Format::Rgba8Unorm,
        (n, n),
        1,
        1,
        TextureUsage::RENDER | TextureUsage::COPY_SRC,
    );
    let v = view(b, &t, Format::Rgba8Unorm);
    (t, v)
}

/// An `n` by `n` `depth32float` target and its view, cleared to 1 by the pass that uses it.
fn depth_target<B: Gpu>(b: &mut B, n: u32) -> (B::Texture, B::TextureView) {
    needs(b, Format::Depth32Float, FormatUse::DEPTH_STENCIL);
    let t = texture(b, Format::Depth32Float, (n, n), 1, 1, TextureUsage::RENDER);
    let v = view(b, &t, Format::Depth32Float);
    (t, v)
}

fn with_depth<'a, B: Gpu>(mut pass: PassDesc<'a, B>, depth: &'a B::TextureView) -> PassDesc<'a, B> {
    pass.depth = Some(DepthAttachment {
        view: depth,
        depth: Some(AspectOps {
            load: LoadOp::Clear(1.0f32.to_bits()),
            store: StoreOp::Store,
            read_only: false,
        }),
        stencil: None,
    });
    pass
}

const VALUES: &str = "
struct Out { @builtin(position) pos: vec4<f32>, @location(0) @interpolate(flat) v: f32 }
@vertex fn flat(@location(0) p: vec2<f32>, @location(1) v: f32) -> Out {
    return Out(vec4<f32>(p, 0.5, 1.0), v);
}
@vertex fn at_depth(@location(0) p: vec2<f32>, @location(1) z: f32) -> Out {
    return Out(vec4<f32>(p, z, 1.0), 0.0);
}
@fragment fn red(i: Out) -> @location(0) vec4<f32> {
    return vec4<f32>(i.v, 0.0, 0.0, 1.0);
}
@fragment fn white() -> @location(0) vec4<f32> {
    return vec4<f32>(1.0);
}
struct Both {
    @builtin(position) pos: vec4<f32>,
    @location(0) @interpolate(flat) v: f32,
    @location(1) @interpolate(linear) w: f32,
}
@vertex fn flat_beside_linear(@location(0) p: vec2<f32>, @location(1) v: f32) -> Both {
    return Both(vec4<f32>(p, 0.5, 1.0), v, 0.0);
}
@fragment fn red_beside_linear(i: Both) -> @location(0) vec4<f32> {
    return vec4<f32>(i.v, i.w, 0.0, 1.0);
}
struct Masked { @location(0) color: vec4<f32>, @builtin(sample_mask) mask: u32 }
@fragment fn masked() -> Masked {
    return Masked(vec4<f32>(1.0, 0.0, 0.0, 1.0), 0u);
}
@fragment fn masked_past_sample_zero() -> Masked {
    return Masked(vec4<f32>(1.0, 0.0, 0.0, 1.0), 2u);
}
";

/// Two triangles sharing a diagonal through pixel centres, with their other edges along rows and
/// columns of centres: every centre on an edge belongs to exactly one triangle, the one for which the
/// edge is a top or a left edge (Direct3D's top-left rule). Triangle A is written to red, B to green.
pub fn edges_through_pixel_centres_follow_the_top_left_rule<B: Gpu>(mut b: B) {
    const N: u32 = 4;
    let (t, v) = rgba8_target(&mut b, N);
    // In pixels, A is (0.5, 0.5), (3.5, 0.5), (0.5, 3.5): a top edge and a left edge through centres
    // and its right edge the diagonal. B is (3.5, 0.5), (3.5, 3.5), (0.5, 3.5): a right and a bottom
    // edge through centres and its left edge the diagonal.
    let verts = [
        -0.75f32, 0.75, 0.0, 0.75, 0.75, 0.0, -0.75, -0.75, 0.0, //
        0.75, 0.75, 0.0, 0.75, -0.75, 0.0, -0.75, -0.75, 0.0,
    ];
    let vb = buffer(&mut b, 72, BufferUsage::VERTEX | BufferUsage::COPY_DST);
    b.write_buffer(&vb, 0, &floats(&verts), WriteMode::Discard);
    let p = program(&mut b, VALUES, "flat", "white");
    let red = blend(
        &mut b,
        RenderTargetBlend {
            blend: None,
            writes: ColorWrites::R,
        },
    );
    let green = blend(
        &mut b,
        RenderTargetBlend {
            blend: None,
            writes: ColorWrites::G,
        },
    );
    let ds = depth_test(&mut b, None, false);
    let rs = raster(&mut b, CullMode::None);
    let vl = positions_and_values(&mut b);
    b.begin_pass(&color_pass::<B>(
        &v,
        LoadOp::Clear(f32_bits([0.0, 0.0, 0.0, 1.0])),
    ));
    let list = Topology::TriangleList;
    draw(&mut b, &p, &red, &ds, &rs, &vl, &vb, list, 0, 3, N);
    draw(&mut b, &p, &green, &ds, &rs, &vl, &vb, list, 3, 3, N);
    b.end_pass();
    let got = read_texture(&mut b, region(&t, 0, 0, 0, 0), extent(N, N, 1), 4);
    let mut expected = Vec::new();
    for y in 0..N {
        for x in 0..N {
            // A owns its top row and left column and the inside below the diagonal; B the diagonal
            // itself and the inside above it, not its right column or bottom row.
            let a = x + y < 3;
            let on_b = x + y >= 3 && x < 3 && y < 3;
            expected.extend_from_slice(&[
                if a { 255 } else { 0 },
                if on_b { 255 } else { 0 },
                0,
                255,
            ]);
        }
    }
    assert_close(&got, &expected, 0, 4, N as usize);
    ok(&mut b);
}

/// A strip of two triangles with a flat value per vertex: triangle i takes vertex i's value with the
/// first vertex provoking and vertex i + 2's with the last, odd triangles included; so too where the
/// program passes a linear value beside the flat one.
pub fn strips_take_flat_values_from_the_provoking_vertex<B: Gpu>(mut b: B) {
    const N: u32 = 4;
    // Vertices 0 bottom left, 1 top left, 2 bottom right, 3 top right; values 0, 0.2, 0.6, 1.
    let verts = [
        -1.0f32, -1.0, 0.0, -1.0, 1.0, 0.2, 1.0, -1.0, 0.6, 1.0, 1.0, 1.0,
    ];
    let vb = buffer(&mut b, 48, BufferUsage::VERTEX | BufferUsage::COPY_DST);
    b.write_buffer(&vb, 0, &floats(&verts), WriteMode::Discard);
    let alone = program(&mut b, VALUES, "flat", "red");
    let beside = program(&mut b, VALUES, "flat_beside_linear", "red_beside_linear");
    let bl = blend(&mut b, opaque());
    let ds = depth_test(&mut b, None, false);
    let vl = positions_and_values(&mut b);
    let mut ran = 0;
    for (feature, provoking, values) in [
        (
            Features::PROVOKING_VERTEX_FIRST,
            ProvokingVertex::First,
            [0u8, 51],
        ),
        (
            Features::PROVOKING_VERTEX_LAST,
            ProvokingVertex::Last,
            [153, 255],
        ),
    ] {
        if !b.caps().features.contains(feature) {
            continue;
        }
        ran += 1;
        for (p, with) in [(&alone, "alone"), (&beside, "beside a linear value")] {
            let (t, v) = rgba8_target(&mut b, N);
            let rs = raster_with(&mut b, provoking);
            b.begin_pass(&color_pass::<B>(&v, LoadOp::Clear([0; 4])));
            draw(
                &mut b,
                p,
                &bl,
                &ds,
                &rs,
                &vl,
                &vb,
                Topology::TriangleStrip,
                0,
                4,
                N,
            );
            b.end_pass();
            let got = read_texture(&mut b, region(&t, 0, 0, 0, 0), extent(N, N, 1), 4);
            // Triangle 0 lies below the diagonal, triangle 1 above it; centres on it are left out.
            for y in 0..N as usize {
                for x in 0..N as usize {
                    if x != y {
                        let want = values[usize::from(x > y)];
                        assert_eq!(
                            got[(y * N as usize + x) * 4],
                            want,
                            "{provoking:?}, the flat value {with}: texel ({x}, {y})"
                        );
                    }
                }
            }
        }
    }
    assert!(ran > 0, "a back end declares no provoking vertex");
    ok(&mut b);
}

/// A draw that tests depth with writes off leaves the depth as it was: a later draw behind it but in
/// front of the cleared depth still passes.
pub fn depth_writes_off_leave_the_depth<B: Gpu>(mut b: B) {
    const N: u32 = 2;
    let (t, v) = rgba8_target(&mut b, N);
    let (_d, dv) = depth_target(&mut b, N);
    let quads = [
        -1.0f32, -1.0, 0.25, -1.0, 1.0, 0.25, 1.0, -1.0, 0.25, 1.0, 1.0, 0.25, //
        -1.0, -1.0, 0.5, -1.0, 1.0, 0.5, 1.0, -1.0, 0.5, 1.0, 1.0, 0.5,
    ];
    let vb = buffer(&mut b, 96, BufferUsage::VERTEX | BufferUsage::COPY_DST);
    b.write_buffer(&vb, 0, &floats(&quads), WriteMode::Discard);
    let p = program(&mut b, VALUES, "at_depth", "white");
    let red = blend(
        &mut b,
        RenderTargetBlend {
            blend: None,
            writes: ColorWrites::R,
        },
    );
    let green = blend(
        &mut b,
        RenderTargetBlend {
            blend: None,
            writes: ColorWrites::G,
        },
    );
    let test_only = depth_test(&mut b, Some(CompareFn::Less), false);
    let test_and_write = depth_test(&mut b, Some(CompareFn::Less), true);
    let rs = raster(&mut b, CullMode::None);
    let vl = positions_and_values(&mut b);
    let pass = color_pass::<B>(&v, LoadOp::Clear(f32_bits([0.0, 0.0, 0.0, 1.0])));
    b.begin_pass(&with_depth(pass, &dv));
    let strip = Topology::TriangleStrip;
    draw(&mut b, &p, &red, &test_only, &rs, &vl, &vb, strip, 0, 4, N);
    draw(
        &mut b,
        &p,
        &green,
        &test_and_write,
        &rs,
        &vl,
        &vb,
        strip,
        4,
        4,
        N,
    );
    b.end_pass();
    let got = read_texture(&mut b, region(&t, 0, 0, 0, 0), extent(N, N, 1), 4);
    assert_close(&got, &[255, 255, 0, 255].repeat(4), 0, 4, N as usize);
    ok(&mut b);
}

/// A fragment whose program clears every bit of its sample mask covers no sample, so it writes no
/// colour and no depth: a later draw behind it but in front of the cleared depth still passes. So
/// does one whose mask has sample 1 alone, on these one-sample targets. Where the back end has no
/// [`Features::SAMPLE_SHADING`], programs cannot write the mask and the test checks nothing beyond
/// that.
pub fn a_fragment_covering_no_sample_writes_nothing<B: Gpu>(mut b: B) {
    if !b.caps().features.contains(Features::SAMPLE_SHADING) {
        return;
    }
    const N: u32 = 2;
    let (t, v) = rgba8_target(&mut b, N);
    let (_d, dv) = depth_target(&mut b, N);
    let quads = [
        -1.0f32, -1.0, 0.25, -1.0, 1.0, 0.25, 1.0, -1.0, 0.25, 1.0, 1.0, 0.25, //
        -1.0, -1.0, 0.5, -1.0, 1.0, 0.5, 1.0, -1.0, 0.5, 1.0, 1.0, 0.5,
    ];
    let vb = buffer(&mut b, 96, BufferUsage::VERTEX | BufferUsage::COPY_DST);
    b.write_buffer(&vb, 0, &floats(&quads), WriteMode::Discard);
    let white = program(&mut b, VALUES, "at_depth", "white");
    let all = blend(&mut b, opaque());
    let green = blend(
        &mut b,
        RenderTargetBlend {
            blend: None,
            writes: ColorWrites::G,
        },
    );
    let less = depth_test(&mut b, Some(CompareFn::Less), true);
    let rs = raster(&mut b, CullMode::None);
    let vl = positions_and_values(&mut b);
    for entry in ["masked", "masked_past_sample_zero"] {
        let masked = program(&mut b, VALUES, "at_depth", entry);
        let pass = color_pass::<B>(&v, LoadOp::Clear(f32_bits([0.0, 0.0, 0.0, 1.0])));
        b.begin_pass(&with_depth(pass, &dv));
        let strip = Topology::TriangleStrip;
        draw(&mut b, &masked, &all, &less, &rs, &vl, &vb, strip, 0, 4, N);
        draw(&mut b, &white, &green, &less, &rs, &vl, &vb, strip, 4, 4, N);
        b.end_pass();
        let got = read_texture(&mut b, region(&t, 0, 0, 0, 0), extent(N, N, 1), 4);
        assert_close(&got, &[0, 255, 0, 255].repeat(4), 0, 4, N as usize);
    }
    ok(&mut b);
}

/// An sRGB target stores red, green and blue encoded by the sRGB curve and alpha as it is, both from
/// a clear and from a draw (the stored values computed from the curve, one step of tolerance).
pub fn srgb_targets_convert_colour_but_not_alpha<B: Gpu>(mut b: B) {
    needs(
        &b,
        Format::Rgba8UnormSrgb,
        FormatUse::RENDER | FormatUse::COPY_OUT,
    );
    const N: u32 = 2;
    let t = texture(
        &mut b,
        Format::Rgba8UnormSrgb,
        (N, N),
        1,
        1,
        TextureUsage::RENDER | TextureUsage::COPY_SRC,
    );
    let v = view(&mut b, &t, Format::Rgba8UnormSrgb);
    // Linear 0.25, 0.6 and 0.05 encode to 136.96, 203.42 and 63.19; alpha 0.4 is 102.
    b.begin_pass(&color_pass::<B>(
        &v,
        LoadOp::Clear(f32_bits([0.25, 0.6, 0.05, 0.4])),
    ));
    b.end_pass();
    let got = read_texture(&mut b, region(&t, 0, 0, 0, 0), extent(N, N, 1), 4);
    assert_close(&got, &[137, 203, 63, 102].repeat(4), 1, 4, N as usize);

    const SRGB: &str = "
    @vertex fn vs(@location(0) p: vec2<f32>) -> @builtin(position) vec4<f32> {
        return vec4<f32>(p, 0.5, 1.0);
    }
    @fragment fn fs() -> @location(0) vec4<f32> {
        return vec4<f32>(0.6, 0.05, 0.25, 0.4);
    }
    ";
    let quad = [-1.0f32, -1.0, -1.0, 1.0, 1.0, -1.0, 1.0, 1.0];
    let vb = buffer(&mut b, 32, BufferUsage::VERTEX | BufferUsage::COPY_DST);
    b.write_buffer(&vb, 0, &floats(&quad), WriteMode::Discard);
    let p = program(&mut b, SRGB, "vs", "fs");
    let bl = blend(&mut b, opaque());
    let ds = depth_test(&mut b, None, false);
    let rs = raster(&mut b, CullMode::None);
    let vl = positions(&mut b);
    b.begin_pass(&color_pass::<B>(&v, LoadOp::Load));
    draw(
        &mut b,
        &p,
        &bl,
        &ds,
        &rs,
        &vl,
        &vb,
        Topology::TriangleStrip,
        0,
        4,
        N,
    );
    b.end_pass();
    let got = read_texture(&mut b, region(&t, 0, 0, 0, 0), extent(N, N, 1), 4);
    assert_close(&got, &[203, 63, 137, 102].repeat(4), 1, 4, N as usize);
    ok(&mut b);
}

/// `generate_mips` of a texture that may be reinterpreted averages in the format its values are given
/// in: through the sRGB twin in linear light, through the stored format on the stored numbers.
pub fn generate_mips_averages_in_the_values_format<B: Gpu>(mut b: B) {
    // Columns of 0 and 200: stored, the average is 100; as sRGB, 200 is linear 0.5776, the
    // average 0.2888, which encodes to 146.31. Alpha 255 stays 255.
    for (values, expected) in [
        (Format::Rgba8UnormSrgb, [146u8, 146, 146, 255]),
        (Format::Rgba8Unorm, [100, 100, 100, 255]),
    ] {
        for f in [Format::Rgba8Unorm, Format::Rgba8UnormSrgb] {
            needs(
                &b,
                f,
                FormatUse::RENDER | FormatUse::SAMPLE | FormatUse::FILTER | FormatUse::COPY_OUT,
            );
        }
        let desc = TextureDesc {
            dimension: TextureDimension::D2,
            format: Format::Rgba8Unorm,
            width: 2,
            height: 2,
            depth_or_layers: 1,
            mip_levels: 2,
            samples: 1,
            usage: TextureUsage::RENDER
                | TextureUsage::SAMPLE
                | TextureUsage::COPY_SRC
                | TextureUsage::COPY_DST,
            cube: false,
            reinterpret: true,
        };
        let t = b.create_texture(&desc).expect("create_texture");
        let row = [0u8, 0, 0, 255, 200, 200, 200, 255];
        b.write_texture(
            &region(&t, 0, 0, 0, 0),
            extent(2, 2, 1),
            &row.repeat(2),
            8,
            2,
            WriteMode::Ordered,
        );
        b.generate_mips(&t, &desc, values, 1..2, 0..1)
            .expect("generate_mips");
        let got = read_texture(&mut b, region(&t, 1, 0, 0, 0), extent(1, 1, 1), 4);
        assert_close(&got, &expected, 1, 4, 1);
        ok(&mut b);
    }
}

// Suite tests of the draw's fixed stages: interpolation, scissor, stencil, clipping and the depth
// range, sampler addressing and filtering, instancing and indices.

/// What [`CONSTANT`]'s colour 0.25, 0.85, 0.55, 1 stores in 8-bit unorm: 63.75, 216.75 and 140.25
/// steps round to nearest, and truncating or rounding up is off by more than the 0.6 step Direct3D
/// allows.
const ROUNDED_BYTES: [u8; 4] = [64, 217, 140, 255];

const CONSTANT: &str = "
@vertex fn vs(@location(0) p: vec2<f32>) -> @builtin(position) vec4<f32> {
    return vec4<f32>(p, 0.5, 1.0);
}
@fragment fn fs() -> @location(0) vec4<f32> {
    return vec4<f32>(0.25, 0.85, 0.55, 1.0);
}
";

/// A draw call of fixed state but for what each test names.
#[allow(clippy::too_many_arguments)]
fn call<'a, B: Gpu>(
    program: &'a B::Program,
    blend: &'a B::Blend,
    depth_stencil: &'a B::DepthStencil,
    raster: &'a B::Raster,
    layout: &'a B::VertexLayout,
    streams: &'a [Option<VertexBinding<'a, B>>],
    viewports: &'a [Viewport],
    topology: Topology,
    range: DrawRange<'a, B>,
) -> DrawCall<'a, B> {
    DrawCall {
        program,
        blend,
        depth_stencil,
        raster,
        vertex_layout: layout,
        bindings: [None; MAX_BINDING_SETS],
        vertex_buffers: streams,
        index: None,
        topology,
        restart: false,
        viewports,
        scissors: &[],
        blend_constant: [0; 4],
        stencil_reference: [0; 2],
        immediates: &[],
        range,
    }
}

fn vertices<'a, B: Gpu>(first: u32, count: u32) -> DrawRange<'a, B> {
    DrawRange::Vertices {
        first,
        count,
        first_instance: 0,
        instances: 1,
    }
}

fn vertex_buffer<B: Gpu>(b: &mut B, values: &[f32]) -> B::Buffer {
    let vb = buffer(
        b,
        values.len() as u64 * 4,
        BufferUsage::VERTEX | BufferUsage::COPY_DST,
    );
    b.write_buffer(&vb, 0, &floats(values), WriteMode::Discard);
    vb
}

/// Values a program passes to its fragments without `@interpolate` are interpolated with perspective:
/// a quad whose right edge has w = 4 holds, at a pixel a fraction t of the way across, the value
/// (t / 4) / ((1 - t) + t / 4), not t. One step of tolerance; the two differ by up to 64 steps here.
pub fn values_are_interpolated_with_perspective<B: Gpu>(mut b: B) {
    const N: u32 = 8;
    let (t, v) = rgba8_target(&mut b, N);
    const PERSPECTIVE: &str = "
    struct Out { @builtin(position) pos: vec4<f32>, @location(0) u: f32 }
    @vertex fn vs(@location(0) p: vec2<f32>, @location(1) u: f32) -> Out {
        let w = 1.0 + 3.0 * u;
        return Out(vec4<f32>(p * w, 0.5 * w, w), u);
    }
    @fragment fn fs(i: Out) -> @location(0) vec4<f32> {
        return vec4<f32>(i.u, 0.0, 0.0, 1.0);
    }
    ";
    let vb = vertex_buffer(
        &mut b,
        &[
            -1.0, -1.0, 0.0, -1.0, 1.0, 0.0, 1.0, -1.0, 1.0, 1.0, 1.0, 1.0,
        ],
    );
    let p = program(&mut b, PERSPECTIVE, "vs", "fs");
    let bl = blend(&mut b, opaque());
    let ds = depth_test(&mut b, None, false);
    let rs = raster(&mut b, CullMode::None);
    let vl = positions_and_values(&mut b);
    b.begin_pass(&color_pass::<B>(&v, LoadOp::Clear([0; 4])));
    draw(
        &mut b,
        &p,
        &bl,
        &ds,
        &rs,
        &vl,
        &vb,
        Topology::TriangleStrip,
        0,
        4,
        N,
    );
    b.end_pass();
    let got = read_texture(&mut b, region(&t, 0, 0, 0, 0), extent(N, N, 1), 4);
    let mut expected = Vec::new();
    for _ in 0..N {
        for x in 0..N {
            let t = (f64::from(x) + 0.5) / f64::from(N);
            let u = (t / 4.0) / ((1.0 - t) + t / 4.0);
            expected.extend_from_slice(&[(u * 255.0).round() as u8, 0, 0, 255]);
        }
    }
    assert_close(&got, &expected, 1, 4, N as usize);
    ok(&mut b);
}

/// A draw with the scissor switched on writes only inside the scissor rectangle, and its colour
/// values convert to unorm by rounding to nearest.
pub fn the_scissor_bounds_the_draw<B: Gpu>(mut b: B) {
    const N: u32 = 4;
    let (t, v) = rgba8_target(&mut b, N);
    let vb = vertex_buffer(&mut b, &QUAD);
    let p = program(&mut b, CONSTANT, "vs", "fs");
    let bl = blend(&mut b, opaque());
    let ds = depth_test(&mut b, None, false);
    let rs = b
        .create_raster(&RasterDesc {
            scissor: true,
            ..raster_desc(any_provoking(&b))
        })
        .expect("create_raster");
    let vl = positions(&mut b);
    let vp = viewport(N, N);
    let streams = [Some(VertexBinding {
        buffer: &vb,
        offset: 0,
    })];
    let scissor = [ScissorRect {
        x: 1,
        y: 2,
        width: 2,
        height: 1,
    }];
    b.begin_pass(&color_pass::<B>(&v, LoadOp::Clear([0; 4])));
    b.draw(&DrawCall {
        scissors: &scissor,
        ..call(
            &p,
            &bl,
            &ds,
            &rs,
            &vl,
            &streams,
            &vp,
            Topology::TriangleStrip,
            vertices(0, 4),
        )
    });
    b.end_pass();
    let got = read_texture(&mut b, region(&t, 0, 0, 0, 0), extent(N, N, 1), 4);
    let mut expected = Vec::new();
    for y in 0..N {
        for x in 0..N {
            let inside = (1..3).contains(&x) && y == 2;
            expected.extend_from_slice(&if inside { ROUNDED_BYTES } else { [0; 4] });
        }
    }
    assert_close(&got, &expected, 0, 4, N as usize);
    ok(&mut b);
}

/// A scissor reaching past the target, to the largest offsets, is clipped to the target.
pub fn a_scissor_past_the_target_is_clipped_to_it<B: Gpu>(mut b: B) {
    const N: u32 = 4;
    let (t, v) = rgba8_target(&mut b, N);
    let vb = vertex_buffer(&mut b, &QUAD);
    let p = program(&mut b, CONSTANT, "vs", "fs");
    let bl = blend(&mut b, opaque());
    let ds = depth_test(&mut b, None, false);
    let rs = b
        .create_raster(&RasterDesc {
            scissor: true,
            ..raster_desc(any_provoking(&b))
        })
        .expect("create_raster");
    let vl = positions(&mut b);
    let vp = viewport(N, N);
    let streams = [Some(VertexBinding {
        buffer: &vb,
        offset: 0,
    })];
    let scissor = [ScissorRect {
        x: 1,
        y: 2,
        width: u32::MAX,
        height: u32::MAX,
    }];
    b.begin_pass(&color_pass::<B>(&v, LoadOp::Clear([0; 4])));
    b.draw(&DrawCall {
        scissors: &scissor,
        ..call(
            &p,
            &bl,
            &ds,
            &rs,
            &vl,
            &streams,
            &vp,
            Topology::TriangleStrip,
            vertices(0, 4),
        )
    });
    b.end_pass();
    let got = read_texture(&mut b, region(&t, 0, 0, 0, 0), extent(N, N, 1), 4);
    let mut expected = Vec::new();
    for y in 0..N {
        for x in 0..N {
            let inside = x >= 1 && y >= 2;
            expected.extend_from_slice(&if inside { ROUNDED_BYTES } else { [0; 4] });
        }
    }
    assert_close(&got, &expected, 0, 4, N as usize);
    ok(&mut b);
}

/// `clear_rects` clears each rectangle, clipped to the view, one reaching to the largest offsets
/// included, and leaves the rest.
pub fn clear_rects_clear_each_rectangle_clipped_to_the_view<B: Gpu>(mut b: B) {
    const N: u32 = 4;
    let (t, v) = rgba8_target(&mut b, N);
    b.begin_pass(&color_pass::<B>(&v, LoadOp::Clear([0; 4])));
    b.end_pass();
    let rects = [
        ScissorRect {
            x: 0,
            y: 0,
            width: 1,
            height: 1,
        },
        ScissorRect {
            x: 2,
            y: 1,
            width: u32::MAX,
            height: u32::MAX,
        },
    ];
    let value = ClearValue::Color(f32_bits([0.25, 0.85, 0.55, 1.0]));
    b.clear_rects(&v, Format::Rgba8Unorm, value, &rects)
        .expect("clear_rects");
    let got = read_texture(&mut b, region(&t, 0, 0, 0, 0), extent(N, N, 1), 4);
    let mut expected = Vec::new();
    for y in 0..N {
        for x in 0..N {
            let inside = (x == 0 && y == 0) || (x >= 2 && y >= 1);
            expected.extend_from_slice(&if inside { ROUNDED_BYTES } else { [0; 4] });
        }
    }
    assert_close(&got, &expected, 0, 4, N as usize);
    ok(&mut b);
}

/// `clear_rects` clears each kind of colour format by its own value: `rgba8uint` with (7, 200, 0,
/// 255), `rgba8sint` with (-5, 100, -128, 127), and where the device draws into them, `r32float` with
/// 1.5 and `rgba16float` with (0.5, -2, 1, 0.25), each into its rectangle (1, 0) of a 2 by 1 view
/// cleared to zero, the texel beside it left.
pub fn clear_rects_clear_each_kind_of_format_by_its_value<B: Gpu>(mut b: B) {
    let half = |v: f32| {
        // Binary16 of values that hold exactly: sign, exponent (bias 15), ten fraction bits.
        let bits = v.to_bits();
        let exponent = ((bits >> 23) & 0xff) as i32 - 127 + 15;
        (((bits >> 16) & 0x8000) | ((exponent as u32) << 10) | ((bits >> 13) & 0x3ff)) as u16
    };
    let sixteen =
        |v: [f32; 4]| -> Vec<u8> { v.iter().flat_map(|&x| half(x).to_le_bytes()).collect() };
    // (format, the clear value's words, the texel's bytes)
    let cases: [(Format, [u32; 4], Vec<u8>); 4] = [
        (Format::Rgba8Uint, [7, 200, 0, 255], vec![7, 200, 0, 255]),
        (
            Format::Rgba8Sint,
            [-5i32 as u32, 100, -128i32 as u32, 127],
            vec![(-5i8) as u8, 100, (-128i8) as u8, 127],
        ),
        (
            Format::R32Float,
            f32_bits([1.5, 0.0, 0.0, 0.0]),
            1.5f32.to_le_bytes().to_vec(),
        ),
        (
            Format::Rgba16Float,
            f32_bits([0.5, -2.0, 1.0, 0.25]),
            sixteen([0.5, -2.0, 1.0, 0.25]),
        ),
    ];
    let rect = [ScissorRect {
        x: 1,
        y: 0,
        width: 1,
        height: 1,
    }];
    for (format, words, bytes) in cases {
        let uses = FormatUse::RENDER | FormatUse::COPY_OUT;
        // The two integer formats are drawn into and copied out on every back end (WebGL 2 and WebGPU
        // core); the float ones only where the device says so.
        if matches!(format, Format::Rgba8Uint | Format::Rgba8Sint) {
            needs(&b, format, uses);
        } else if !b.caps().formats.uses[format as usize].contains(uses) {
            continue;
        }
        let t = texture(
            &mut b,
            format,
            (2, 1),
            1,
            1,
            TextureUsage::RENDER | TextureUsage::COPY_SRC,
        );
        let v = view(&mut b, &t, format);
        b.begin_pass(&color_pass::<B>(&v, LoadOp::Clear([0; 4])));
        b.end_pass();
        b.clear_rects(&v, format, ClearValue::Color(words), &rect)
            .expect("clear_rects");
        let got = read_texture(&mut b, region(&t, 0, 0, 0, 0), extent(2, 1, 1), bytes.len());
        let mut want = vec![0u8; bytes.len()];
        want.extend_from_slice(&bytes);
        assert_eq!(got, want, "{format:?}");
        b.destroy(Object::TextureView(v));
        b.destroy(Object::Texture(t));
    }
    ok(&mut b);
}

/// Clears pairs of rectangles that differ in one field, and states each picture.
pub fn clear_rects_clear_each_field_of_their_own_rectangle<B: Gpu>(mut b: B) {
    // Each clear covers its own rectangle: for each two following rectangles of `one_field_rects`
    // (which differ in x, y, width or height alone), the 8 by 8 target is cleared whole to zero, then
    // the first rectangle to red and the second to green. Green covers the second; red what of the
    // first the second leaves.
    let n: u32 = 8;
    let (t, v) = rgba8_target(&mut b, n);
    let rect = |r: [u32; 4]| ScissorRect {
        x: r[0],
        y: r[1],
        width: r[2],
        height: r[3],
    };
    let inside = |r: [u32; 4], x: u32, y: u32| {
        (r[0]..r[0] + r[2]).contains(&x) && (r[1]..r[1] + r[3]).contains(&y)
    };
    let (red, green) = ([1.0, 0.0, 0.0, 1.0], [0.0, 1.0, 0.0, 1.0]);
    let rects = one_field_rects();
    assert!(
        rects
            .windows(2)
            .all(|w| (0..4).filter(|&k| w[0][k] != w[1][k]).count() == 1),
        "each rectangle one field from the one before"
    );
    for pair in rects.windows(2) {
        let (first, second) = (pair[0], pair[1]);
        for (r, value) in [([0, 0, n, n], [0.0; 4]), (first, red), (second, green)] {
            b.clear_rects(
                &v,
                Format::Rgba8Unorm,
                ClearValue::Color(f32_bits(value)),
                &[rect(r)],
            )
            .expect("clear_rects");
        }
        let got = read_texture(&mut b, region(&t, 0, 0, 0, 0), extent(n, n, 1), 4);
        let want = picture(n, |x, y| {
            if inside(second, x, y) {
                [0, 255, 0, 255]
            } else if inside(first, x, y) {
                [255, 0, 0, 255]
            } else {
                [0; 4]
            }
        });
        assert_close(&got, &want, 0, 4, n as usize);
    }
    ok(&mut b);
}

/// A copy between `depth24plus-stencil8` textures moves both aspects. The source holds depth 0.75
/// and stencil 7 on its left half and depth 0.25 and stencil 0 on its right; the destination holds
/// depth 1 and stencil 3 before the copy. Draws tested against the destination then find the
/// source's values: a depth test at 0.5 passes on the left only, a stencil test for 7 on the left
/// only, one for 0 on the right only.
pub fn copies_between_depth_stencil_textures_move_both_aspects<B: Gpu>(mut b: B) {
    const N: u32 = 4;
    let f = Format::Depth24PlusStencil8;
    needs(&b, f, FormatUse::DEPTH_STENCIL);
    let (t, v) = rgba8_target(&mut b, N);
    let src = texture(
        &mut b,
        f,
        (N, N),
        1,
        1,
        TextureUsage::RENDER | TextureUsage::COPY_SRC,
    );
    let dst = texture(
        &mut b,
        f,
        (N, N),
        1,
        1,
        TextureUsage::RENDER | TextureUsage::COPY_DST,
    );
    let sv = view(&mut b, &src, f);
    let dv = view(&mut b, &dst, f);
    let vb = vertex_buffer(
        &mut b,
        &[
            -1.0, -1.0, -1.0, 1.0, 0.0, -1.0, 0.0, 1.0, // left half
            -1.0, -1.0, -1.0, 1.0, 1.0, -1.0, 1.0, 1.0, // all
        ],
    );
    let p = program(&mut b, CONSTANT, "vs", "fs");
    let rs = raster(&mut b, CullMode::None);
    let vl = positions(&mut b);
    let streams = [Some(VertexBinding {
        buffer: &vb,
        offset: 0,
    })];
    let block =
        |b: &mut B, depth: Option<(CompareFn, bool)>, stencil: Option<(CompareFn, StencilOp)>| {
            let face = |(compare, pass)| StencilFace {
                compare,
                fail: StencilOp::Keep,
                depth_fail: StencilOp::Keep,
                pass,
            };
            b.create_depth_stencil(&DepthStencilDesc {
                depth_compare: depth.map(|d| d.0),
                depth_write: depth.is_some_and(|d| d.1),
                stencil: stencil.map(|s| (face(s), face(s))),
                stencil_read_mask: [0xff; 2],
                stencil_write_mask: [0xff; 2],
                depth_bounds: None,
            })
            .expect("create_depth_stencil")
        };
    let writes = |b: &mut B, writes| {
        blend(
            b,
            RenderTargetBlend {
                blend: None,
                writes,
            },
        )
    };
    let attach = |view, depth, stencil, store| DepthAttachment::<B> {
        view,
        depth: Some(AspectOps {
            load: depth,
            store,
            read_only: false,
        }),
        stencil: Some(AspectOps {
            load: stencil,
            store,
            read_only: false,
        }),
    };
    let black = LoadOp::Clear(f32_bits([0.0, 0.0, 0.0, 1.0]));

    // The source: depth 0.75 (z 0.5 through the depth range 0.75 to 0.75) and stencil 7 on the
    // left half.
    let at = |depth: f32| {
        [Viewport {
            min_depth: depth.to_bits(),
            max_depth: depth.to_bits(),
            ..viewport(N, N)[0]
        }]
    };
    let setup = block(
        &mut b,
        Some((CompareFn::Always, true)),
        Some((CompareFn::Always, StencilOp::Replace)),
    );
    let none = writes(&mut b, ColorWrites::empty());
    let mut pass = color_pass::<B>(&v, black);
    pass.depth = Some(attach(
        &sv,
        LoadOp::Clear(0.25f32.to_bits()),
        LoadOp::Clear(0),
        StoreOp::Store,
    ));
    let three_quarters = at(0.75);
    b.begin_pass(&pass);
    b.draw(&DrawCall {
        stencil_reference: [7; 2],
        ..call(
            &p,
            &none,
            &setup,
            &rs,
            &vl,
            &streams,
            &three_quarters,
            Topology::TriangleStrip,
            vertices(0, 4),
        )
    });
    b.end_pass();
    // The destination: depth 1 and stencil 3, then the copy.
    let mut pass = color_pass::<B>(&v, black);
    pass.depth = Some(attach(
        &dv,
        LoadOp::Clear(1.0f32.to_bits()),
        LoadOp::Clear(3),
        StoreOp::Store,
    ));
    b.begin_pass(&pass);
    b.end_pass();
    b.copy_texture(
        &region(&src, 0, 0, 0, 0),
        &region(&dst, 0, 0, 0, 0),
        extent(N, N, 1),
    );

    // Red where 0.5 is less than the depth, green where the stencil is 7, blue where it is 0.
    let tests = [
        (
            block(&mut b, Some((CompareFn::Less, false)), None),
            ColorWrites::R,
            0,
        ),
        (
            block(&mut b, None, Some((CompareFn::Equal, StencilOp::Keep))),
            ColorWrites::G,
            7,
        ),
        (
            block(&mut b, None, Some((CompareFn::Equal, StencilOp::Keep))),
            ColorWrites::B,
            0,
        ),
    ];
    let blocks: Vec<_> = tests.iter().map(|(_, w, _)| writes(&mut b, *w)).collect();
    let vp = viewport(N, N);
    let mut pass = color_pass::<B>(&v, black);
    pass.depth = Some(attach(&dv, LoadOp::Load, LoadOp::Load, StoreOp::Discard));
    b.begin_pass(&pass);
    for ((ds, _, reference), bl) in tests.iter().zip(&blocks) {
        b.draw(&DrawCall {
            stencil_reference: [*reference; 2],
            ..call(
                &p,
                bl,
                ds,
                &rs,
                &vl,
                &streams,
                &vp,
                Topology::TriangleStrip,
                vertices(4, 4),
            )
        });
    }
    b.end_pass();
    let got = read_texture(&mut b, region(&t, 0, 0, 0, 0), extent(N, N, 1), 4);
    let mut expected = Vec::new();
    for _ in 0..N {
        for x in 0..N {
            expected.extend_from_slice(&if x < N / 2 {
                [64, 217, 0, 255]
            } else {
                [0, 0, 140, 255]
            });
        }
    }
    assert_close(&got, &expected, 0, 4, N as usize);
    ok(&mut b);
}

/// The raster block every test of this file starts from.
fn raster_desc(provoking: ProvokingVertex) -> RasterDesc {
    RasterDesc {
        fill: FillMode::Solid,
        cull: CullMode::None,
        front: FrontFace::CounterClockwise,
        depth_bias: 0,
        depth_bias_slope: 0,
        depth_bias_clamp: 0,
        depth_clip: true,
        scissor: false,
        line_width: 1.0f32.to_bits(),
        provoking,
        depth_minus_one: false,
        sample_mask: !0,
    }
}

/// Stencil operations and comparisons with the draw's reference: a replace on the left half, a
/// draw passing where the stencil equals the reference, an increment where it does not and an
/// invert where the test fails, each then found by an equal test. In `depth24plus-stencil8`, which
/// every back end has, and in `depth32float-stencil8` and `stencil8` where held, whose stencil
/// sits at another byte of the texel.
pub fn stencil_operations_and_tests<B: Gpu>(mut b: B) {
    needs(&b, Format::Depth24PlusStencil8, FormatUse::DEPTH_STENCIL);
    for format in [
        Format::Depth24PlusStencil8,
        Format::Depth32FloatStencil8,
        Format::Stencil8,
    ] {
        if b.caps().formats.uses[format as usize].contains(FormatUse::DEPTH_STENCIL) {
            stencil_operations_and_tests_in(&mut b, format);
        }
    }
    ok(&mut b);
}

fn stencil_operations_and_tests_in<B: Gpu>(b: &mut B, format: Format) {
    const N: u32 = 4;
    let (t, v) = rgba8_target(b, N);
    let st = texture(b, format, (N, N), 1, 1, TextureUsage::RENDER);
    let sv = view(b, &st, format);
    let vb = vertex_buffer(
        b,
        &[
            -1.0, -1.0, -1.0, 1.0, 0.0, -1.0, 0.0, 1.0, // left half
            -1.0, -1.0, -1.0, 1.0, 1.0, -1.0, 1.0, 1.0, // all
        ],
    );
    let p = program(b, CONSTANT, "vs", "fs");
    let rs = raster(b, CullMode::None);
    let vl = positions(b);
    let vp = viewport(N, N);
    let streams = [Some(VertexBinding {
        buffer: &vb,
        offset: 0,
    })];
    let stencil = |b: &mut B, compare, fail, pass| {
        let face = StencilFace {
            compare,
            fail,
            depth_fail: StencilOp::Keep,
            pass,
        };
        b.create_depth_stencil(&DepthStencilDesc {
            depth_compare: None,
            depth_write: false,
            stencil: Some((face, face)),
            stencil_read_mask: [0xff; 2],
            stencil_write_mask: [0xff; 2],
            depth_bounds: None,
        })
        .expect("create_depth_stencil")
    };
    let writes = |b: &mut B, writes| {
        blend(
            b,
            RenderTargetBlend {
                blend: None,
                writes,
            },
        )
    };
    use StencilOp::{IncrementClamp, Invert, Keep, Replace};
    let draws = [
        // (compare, fail, pass, reference, writes, first vertex)
        (CompareFn::Always, Keep, Replace, 5, ColorWrites::empty(), 0),
        (CompareFn::Equal, Keep, Keep, 5, ColorWrites::R, 4),
        (
            CompareFn::NotEqual,
            Invert,
            IncrementClamp,
            5,
            ColorWrites::empty(),
            4,
        ),
        (CompareFn::Equal, Keep, Keep, 1, ColorWrites::G, 4),
        (CompareFn::Equal, Keep, Keep, !5, ColorWrites::B, 4),
    ];
    let mut pass = color_pass::<B>(&v, LoadOp::Clear(f32_bits([0.0, 0.0, 0.0, 1.0])));
    pass.depth = Some(DepthAttachment {
        view: &sv,
        depth: (format != Format::Stencil8).then_some(AspectOps {
            load: LoadOp::Clear(1.0f32.to_bits()),
            store: StoreOp::Discard,
            read_only: false,
        }),
        stencil: Some(AspectOps {
            load: LoadOp::Clear(0),
            store: StoreOp::Discard,
            read_only: false,
        }),
    });
    let blocks: Vec<_> = draws
        .iter()
        .map(|&(compare, fail, pass_op, _, w, _)| {
            (stencil(b, compare, fail, pass_op), writes(b, w))
        })
        .collect();
    b.begin_pass(&pass);
    for (&(.., reference, _, first), (ds, bl)) in draws.iter().zip(&blocks) {
        b.draw(&DrawCall {
            stencil_reference: [reference; 2],
            ..call(
                &p,
                bl,
                ds,
                &rs,
                &vl,
                &streams,
                &vp,
                Topology::TriangleStrip,
                vertices(first, 4),
            )
        });
    }
    b.end_pass();
    let got = read_texture(b, region(&t, 0, 0, 0, 0), extent(N, N, 1), 4);
    let mut expected = Vec::new();
    for _ in 0..N {
        for x in 0..N {
            // Left: 5, so red; then inverted to 250, so blue. Right: 0, incremented to 1, so green.
            expected.extend_from_slice(&if x < N / 2 {
                [64, 0, 140, 255]
            } else {
                [0, 217, 0, 255]
            });
        }
    }
    assert_close(&got, &expected, 0, 4, N as usize);
}

/// Each face of a block takes its own stencil compare and operations: a strip over the left half and
/// one over the right, wound opposite ways, drawn with one block whose front face replaces the stencil
/// with the reference (5) and whose back face increments it (to 1), then read by draws over the whole
/// target that pass where it equals 5 (red) and where it equals 1 (green). The right strip is
/// counter-clockwise as its positions are given (y up), the front face; the left one the back. Three
/// rounds, the faces differing in one operation each: the one taken where the stencil test fails
/// (compare never), where it passes and the depth test fails (depth compare never), and where both
/// pass.
pub fn each_face_takes_its_own_stencil_operations<B: Gpu>(mut b: B) {
    const N: u32 = 4;
    needs(&b, Format::Depth24PlusStencil8, FormatUse::DEPTH_STENCIL);
    let (t, v) = rgba8_target(&mut b, N);
    let st = texture(
        &mut b,
        Format::Depth24PlusStencil8,
        (N, N),
        1,
        1,
        TextureUsage::RENDER,
    );
    let sv = view(&mut b, &st, Format::Depth24PlusStencil8);
    let vb = vertex_buffer(
        &mut b,
        &[
            -1.0, -1.0, -1.0, 1.0, 0.0, -1.0, 0.0, 1.0, // left half
            0.0, -1.0, 1.0, -1.0, 0.0, 1.0, 1.0, 1.0, // right half, wound the other way
            -1.0, -1.0, -1.0, 1.0, 1.0, -1.0, 1.0, 1.0, // all
        ],
    );
    let p = program(&mut b, CONSTANT, "vs", "fs");
    let rs = raster(&mut b, CullMode::None);
    let vl = positions(&mut b);
    let vp = viewport(N, N);
    let streams = [Some(VertexBinding {
        buffer: &vb,
        offset: 0,
    })];
    let face = |compare, pass| StencilFace {
        compare,
        fail: StencilOp::Keep,
        depth_fail: StencilOp::Keep,
        pass,
    };
    let block = |b: &mut B, depth_compare, front, back| {
        b.create_depth_stencil(&DepthStencilDesc {
            depth_compare,
            depth_write: false,
            stencil: Some((front, back)),
            stencil_read_mask: [0xff; 2],
            stencil_write_mask: [0xff; 2],
            depth_bounds: None,
        })
        .expect("create_depth_stencil")
    };
    let writes = |b: &mut B, writes| {
        blend(
            b,
            RenderTargetBlend {
                blend: None,
                writes,
            },
        )
    };
    let equal = face(CompareFn::Equal, StencilOp::Keep);
    let equal = block(&mut b, None, equal, equal);
    let none = writes(&mut b, ColorWrites::empty());
    let red = writes(&mut b, ColorWrites::R);
    let green = writes(&mut b, ColorWrites::G);
    // (the operation the faces differ in, the stencil compare, the depth compare)
    let rounds = [
        (0, CompareFn::Never, None),
        (1, CompareFn::Always, Some(CompareFn::Never)),
        (2, CompareFn::Always, None),
    ];
    for (op, compare, depth_compare) in rounds {
        let differing = |with| {
            let mut f = face(compare, StencilOp::Keep);
            *[&mut f.fail, &mut f.depth_fail, &mut f.pass][op] = with;
            f
        };
        let two_sided = block(
            &mut b,
            depth_compare,
            differing(StencilOp::Replace),
            differing(StencilOp::IncrementClamp),
        );
        let mut pass = color_pass::<B>(&v, LoadOp::Clear(f32_bits([0.0, 0.0, 0.0, 1.0])));
        pass.depth = Some(DepthAttachment {
            view: &sv,
            depth: Some(AspectOps {
                load: LoadOp::Clear(1.0f32.to_bits()),
                store: StoreOp::Discard,
                read_only: false,
            }),
            stencil: Some(AspectOps {
                load: LoadOp::Clear(0),
                store: StoreOp::Discard,
                read_only: false,
            }),
        });
        b.begin_pass(&pass);
        // (block, writes, reference, first vertex)
        let draws = [
            (&two_sided, &none, 5, 0),
            (&two_sided, &none, 5, 4),
            (&equal, &red, 5, 8),
            (&equal, &green, 1, 8),
        ];
        for (ds, bl, reference, first) in draws {
            b.draw(&DrawCall {
                stencil_reference: [reference; 2],
                ..call(
                    &p,
                    bl,
                    ds,
                    &rs,
                    &vl,
                    &streams,
                    &vp,
                    Topology::TriangleStrip,
                    vertices(first, 4),
                )
            });
        }
        b.end_pass();
        let got = read_texture(&mut b, region(&t, 0, 0, 0, 0), extent(N, N, 1), 4);
        let mut expected = Vec::new();
        for _ in 0..N {
            for x in 0..N {
                // CONSTANT's colour through the green or the red channel alone.
                expected.extend_from_slice(&if x < N / 2 {
                    [0, 217, 0, 255]
                } else {
                    [64, 0, 0, 255]
                });
            }
        }
        assert_close(&got, &expected, 0, 4, N as usize);
    }
    ok(&mut b);
}

/// Primitives are clipped where z < 0 (the clip volume's near side, depth from 0 to 1), and the depth
/// written is the viewport's depth range applied to z: a quad whose z runs from -0.5 on the left to
/// 0.5 on the right, drawn with depths 0.25 to 0.75, covers only the right half, at 0.25 + z / 2.
pub fn near_clipping_and_the_viewport_depth_range<B: Gpu>(mut b: B) {
    const N: u32 = 8;
    needs(
        &b,
        Format::Depth32Float,
        FormatUse::DEPTH_STENCIL | FormatUse::COPY_OUT,
    );
    let (t, v) = rgba8_target(&mut b, N);
    let d = texture(
        &mut b,
        Format::Depth32Float,
        (N, N),
        1,
        1,
        TextureUsage::RENDER | TextureUsage::COPY_SRC,
    );
    let dv = view(&mut b, &d, Format::Depth32Float);
    let vb = vertex_buffer(
        &mut b,
        &[
            -1.0, -1.0, -0.5, -1.0, 1.0, -0.5, 1.0, -1.0, 0.5, 1.0, 1.0, 0.5,
        ],
    );
    let p = program(&mut b, VALUES, "at_depth", "white");
    let bl = blend(&mut b, opaque());
    let ds = depth_test(&mut b, Some(CompareFn::Always), true);
    let rs = raster(&mut b, CullMode::None);
    let vl = positions_and_values(&mut b);
    let vp = [Viewport {
        min_depth: 0.25f32.to_bits(),
        max_depth: 0.75f32.to_bits(),
        ..viewport(N, N)[0]
    }];
    let streams = [Some(VertexBinding {
        buffer: &vb,
        offset: 0,
    })];
    let pass = color_pass::<B>(&v, LoadOp::Clear(f32_bits([0.0, 0.0, 0.0, 1.0])));
    b.begin_pass(&with_depth(pass, &dv));
    b.draw(&call(
        &p,
        &bl,
        &ds,
        &rs,
        &vl,
        &streams,
        &vp,
        Topology::TriangleStrip,
        vertices(0, 4),
    ));
    b.end_pass();
    let got = read_texture(&mut b, region(&t, 0, 0, 0, 0), extent(N, N, 1), 4);
    let depth = read_texture(&mut b, region(&d, 0, 0, 0, 0), extent(N, N, 1), 4);
    for y in 0..N as usize {
        for x in 0..N as usize {
            let at = (y * N as usize + x) * 4;
            let z = 0.5 * ((x as f64 + 0.5) / f64::from(N) * 2.0 - 1.0);
            let (colour, want) = if z < 0.0 {
                ([0, 0, 0, 255], 1.0)
            } else {
                ([255; 4], 0.25 + z * 0.5)
            };
            assert_eq!(got[at..at + 4], colour, "colour at ({x}, {y})");
            let have = f32::from_le_bytes(depth[at..at + 4].try_into().unwrap());
            assert!(
                (f64::from(have) - want).abs() < 1e-6,
                "depth at ({x}, {y}) is {have}, expected {want}"
            );
        }
    }
    ok(&mut b);
}

/// Linear filtering weighs the two nearest texels by distance, and the address mode picks the texel
/// beyond an edge: a 2-texel row of 0 and 255 read at the centres of 4 pixels gives 0, 63.75,
/// 191.25 and 255 clamped and 63.75, 63.75, 191.25 and 191.25 repeated. Two steps of tolerance,
/// since filter weights have the hardware's sub-texel precision.
pub fn linear_filtering_and_address_modes<B: Gpu>(mut b: B) {
    needs(
        &b,
        Format::Rgba8Unorm,
        FormatUse::SAMPLE | FormatUse::FILTER,
    );
    const N: u32 = 4;
    let tex = texture(
        &mut b,
        Format::Rgba8Unorm,
        (2, 1),
        1,
        1,
        TextureUsage::SAMPLE | TextureUsage::COPY_DST,
    );
    b.write_texture(
        &region(&tex, 0, 0, 0, 0),
        extent(2, 1, 1),
        &[0, 0, 0, 255, 255, 0, 0, 255],
        8,
        1,
        WriteMode::Ordered,
    );
    let tv = view(&mut b, &tex, Format::Rgba8Unorm);
    let vb = vertex_buffer(&mut b, &QUAD);
    let p = program(&mut b, TEXTURED, "vs", "textured");
    let uniforms = buffer(&mut b, 32, BufferUsage::UNIFORM | BufferUsage::COPY_DST);
    b.write_buffer(&uniforms, 0, &[0; 32], WriteMode::Discard);
    let bl = blend(&mut b, opaque());
    let ds = depth_test(&mut b, None, false);
    let rs = raster(&mut b, CullMode::None);
    let vl = positions(&mut b);
    let vp = viewport(N, 1);
    let streams = [Some(VertexBinding {
        buffer: &vb,
        offset: 0,
    })];
    for (mode, expected) in [
        (AddressMode::Clamp, [0u8, 64, 191, 255]),
        (AddressMode::Repeat, [64, 64, 191, 191]),
    ] {
        let sampler = b
            .create_sampler(&SamplerDesc {
                min: Filter::Linear,
                mag: Filter::Linear,
                mip: Filter::Nearest,
                address: [mode, AddressMode::Clamp, AddressMode::Clamp],
                lod_range: [0.0f32.to_bits(), 32.0f32.to_bits()],
                anisotropy: 1,
                compare: None,
                border: BorderColor::TransparentBlack,
            })
            .expect("create_sampler");
        let set = b
            .create_binding_set(&[
                BindingEntry {
                    binding: 0,
                    stages: StageSet::VERTEX | StageSet::FRAGMENT,
                    resource: BindingResource::UniformBuffer(BufferRange {
                        buffer: &uniforms,
                        offset: 0,
                        size: 32,
                    }),
                },
                BindingEntry {
                    binding: 16,
                    stages: StageSet::FRAGMENT,
                    resource: BindingResource::Sampler(&sampler),
                },
                BindingEntry {
                    binding: 32,
                    stages: StageSet::FRAGMENT,
                    resource: BindingResource::Texture(&tv),
                },
            ])
            .expect("create_binding_set");
        let t = texture(
            &mut b,
            Format::Rgba8Unorm,
            (N, 1),
            1,
            1,
            TextureUsage::RENDER | TextureUsage::COPY_SRC,
        );
        let v = view(&mut b, &t, Format::Rgba8Unorm);
        b.begin_pass(&color_pass::<B>(&v, LoadOp::Clear([0; 4])));
        b.draw(&DrawCall {
            bindings: [Some(&set), None, None, None],
            ..call(
                &p,
                &bl,
                &ds,
                &rs,
                &vl,
                &streams,
                &vp,
                Topology::TriangleStrip,
                vertices(0, 4),
            )
        });
        b.end_pass();
        let got = read_texture(&mut b, region(&t, 0, 0, 0, 0), extent(N, 1, 1), 4);
        let want: Vec<u8> = expected.iter().flat_map(|&r| [r, 0, 0, 255]).collect();
        assert_close(&got, &want, 2, 4, N as usize);
    }
    ok(&mut b);
}

/// Each uniform block of a program reads the buffer bound at its own binding: a program taking red
/// from the first word of its first block, green from the second word of its second and blue from
/// the third word of its third draws white where the blocks hold (1, 0, 0), (0, 1, 0) and
/// (0, 0, 1); any two swapped would draw a channel black.
pub fn each_uniform_block_reads_its_own_binding<B: Gpu>(mut b: B) {
    const TWO: &str = "
    struct Params { v: vec4<f32> }
    @group(0) @binding(0) var<uniform> first: Params;
    @group(0) @binding(1) var<uniform> second: Params;
    @group(0) @binding(2) var<uniform> third: Params;
    @vertex fn vs(@location(0) p: vec2<f32>) -> @builtin(position) vec4<f32> {
        return vec4<f32>(p, 0.5, 1.0);
    }
    @fragment fn fs() -> @location(0) vec4<f32> {
        return vec4<f32>(first.v.x, second.v.y, third.v.z, 1.0);
    }
    ";
    const N: u32 = 2;
    let (t, v) = rgba8_target(&mut b, N);
    let quad = vertex_buffer(&mut b, &QUAD);
    let make = |b: &mut B, values: [f32; 4]| {
        let u = buffer(b, 16, BufferUsage::UNIFORM | BufferUsage::COPY_DST);
        b.write_buffer(&u, 0, &floats(&values), WriteMode::Discard);
        u
    };
    let one = make(&mut b, [1.0, 0.0, 0.0, 0.0]);
    let two = make(&mut b, [0.0, 1.0, 0.0, 0.0]);
    let three = make(&mut b, [0.0, 0.0, 1.0, 0.0]);
    let set = b
        .create_binding_set(&[
            BindingEntry {
                binding: 0,
                stages: StageSet::FRAGMENT,
                resource: BindingResource::UniformBuffer(BufferRange {
                    buffer: &one,
                    offset: 0,
                    size: 16,
                }),
            },
            BindingEntry {
                binding: 1,
                stages: StageSet::FRAGMENT,
                resource: BindingResource::UniformBuffer(BufferRange {
                    buffer: &two,
                    offset: 0,
                    size: 16,
                }),
            },
            BindingEntry {
                binding: 2,
                stages: StageSet::FRAGMENT,
                resource: BindingResource::UniformBuffer(BufferRange {
                    buffer: &three,
                    offset: 0,
                    size: 16,
                }),
            },
        ])
        .expect("create_binding_set");
    let p = program(&mut b, TWO, "vs", "fs");
    let bl = blend(&mut b, opaque());
    let ds = depth_test(&mut b, None, false);
    let rs = raster(&mut b, CullMode::None);
    let vl = positions(&mut b);
    let vp = viewport(N, N);
    let streams = [Some(VertexBinding {
        buffer: &quad,
        offset: 0,
    })];
    b.begin_pass(&color_pass::<B>(&v, LoadOp::Clear([0; 4])));
    b.draw(&DrawCall {
        bindings: [Some(&set), None, None, None],
        ..call(
            &p,
            &bl,
            &ds,
            &rs,
            &vl,
            &streams,
            &vp,
            Topology::TriangleStrip,
            DrawRange::Vertices {
                first: 0,
                count: 4,
                first_instance: 0,
                instances: 1,
            },
        )
    });
    b.end_pass();
    let got = read_texture(&mut b, region(&t, 0, 0, 0, 0), extent(N, N, 1), 4);
    assert_eq!(got, [255u8; 4].repeat((N * N) as usize));
    ok(&mut b);
}

/// Per-instance streams start at the draw's first instance, and the program's `instance_index`
/// includes it: two instances from instance 2 of a stream of four values, each drawn into its own half.
/// Where the back end has no [`Features::BASE_VERTEX_INSTANCE`] the first instance is 0 and the test
/// checks the two instances from there.
pub fn instances_start_at_the_first_instance<B: Gpu>(mut b: B) {
    const N: u32 = 4;
    let first = if b.caps().features.contains(Features::BASE_VERTEX_INSTANCE) {
        2
    } else {
        0
    };
    const INSTANCED: &str = "
    struct Out { @builtin(position) pos: vec4<f32>, @location(0) @interpolate(flat) v: f32 }
    struct Params { first: f32 }
    @group(0) @binding(0) var<uniform> params: Params;
    @vertex fn vs(@location(0) p: vec2<f32>, @location(1) v: f32,
                  @builtin(instance_index) i: u32) -> Out {
        let x = p.x * 0.5 + (f32(i) - params.first - 0.5);
        return Out(vec4<f32>(x, p.y, 0.5, 1.0), v);
    }
    @fragment fn fs(i: Out) -> @location(0) vec4<f32> {
        return vec4<f32>(i.v, 0.0, 0.0, 1.0);
    }
    ";
    let (t, v) = rgba8_target(&mut b, N);
    let quad = vertex_buffer(&mut b, &QUAD);
    let values = vertex_buffer(&mut b, &[0.2, 0.4, 0.6, 1.0]);
    let uniforms = buffer(&mut b, 16, BufferUsage::UNIFORM | BufferUsage::COPY_DST);
    b.write_buffer(
        &uniforms,
        0,
        &floats(&[first as f32, 0.0, 0.0, 0.0]),
        WriteMode::Discard,
    );
    let set = b
        .create_binding_set(&[BindingEntry {
            binding: 0,
            stages: StageSet::VERTEX,
            resource: BindingResource::UniformBuffer(BufferRange {
                buffer: &uniforms,
                offset: 0,
                size: 16,
            }),
        }])
        .expect("create_binding_set");
    let p = program(&mut b, INSTANCED, "vs", "fs");
    let bl = blend(&mut b, opaque());
    let ds = depth_test(&mut b, None, false);
    let rs = raster(&mut b, CullMode::None);
    let mut desc = VertexLayoutDesc {
        streams: [None; MAX_VERTEX_STREAMS],
        attributes: [None; MAX_VERTEX_STREAMS],
    };
    desc.streams[0] = Some(VertexStream {
        stride: 8,
        step: StepMode::Vertex,
    });
    desc.streams[1] = Some(VertexStream {
        stride: 4,
        step: StepMode::Instance(1),
    });
    desc.attributes[0] = Some(VertexAttribute {
        location: 0,
        stream: 0,
        offset: 0,
        format: VertexFormat::Float32x2,
    });
    desc.attributes[1] = Some(VertexAttribute {
        location: 1,
        stream: 1,
        offset: 0,
        format: VertexFormat::Float32x1,
    });
    let vl = b.create_vertex_layout(&desc).expect("create_vertex_layout");
    let vp = viewport(N, N);
    let streams = [
        Some(VertexBinding {
            buffer: &quad,
            offset: 0,
        }),
        Some(VertexBinding {
            buffer: &values,
            offset: 0,
        }),
    ];
    b.begin_pass(&color_pass::<B>(&v, LoadOp::Clear([0; 4])));
    b.draw(&DrawCall {
        bindings: [Some(&set), None, None, None],
        ..call(
            &p,
            &bl,
            &ds,
            &rs,
            &vl,
            &streams,
            &vp,
            Topology::TriangleStrip,
            DrawRange::Vertices {
                first: 0,
                count: 4,
                first_instance: first,
                instances: 2,
            },
        )
    });
    b.end_pass();
    let got = read_texture(&mut b, region(&t, 0, 0, 0, 0), extent(N, N, 1), 4);
    let shades = [51u8, 102, 153, 255];
    let mut expected = Vec::new();
    for _ in 0..N {
        for x in 0..N {
            let r = shades[(first + x / 2) as usize];
            expected.extend_from_slice(&[r, 0, 0, 255]);
        }
    }
    assert_close(&got, &expected, 0, 4, N as usize);
    ok(&mut b);
}

/// A vertex stream of stride zero gives every vertex and instance its first element: a quad drawn
/// twice, its colour from a stream of three different colours of which only the first is read.
pub fn a_stream_of_stride_zero_reads_its_first_element<B: Gpu>(mut b: B) {
    const N: u32 = 2;
    const COLOURED: &str = "
    struct Out { @builtin(position) pos: vec4<f32>, @location(0) c: vec4<f32> }
    @vertex fn vs(@location(0) p: vec2<f32>, @location(1) c: vec4<f32>) -> Out {
        return Out(vec4<f32>(p, 0.5, 1.0), c);
    }
    @fragment fn fs(i: Out) -> @location(0) vec4<f32> {
        return i.c;
    }
    ";
    let (t, v) = rgba8_target(&mut b, N);
    let quad = vertex_buffer(&mut b, &QUAD);
    let colours = vertex_buffer(
        &mut b,
        &[0.25, 0.5, 0.75, 1.0, 1.0, 0.0, 0.0, 1.0, 0.0, 1.0, 0.0, 1.0],
    );
    let p = program(&mut b, COLOURED, "vs", "fs");
    let bl = blend(&mut b, opaque());
    let ds = depth_test(&mut b, None, false);
    let rs = raster(&mut b, CullMode::None);
    let mut desc = VertexLayoutDesc {
        streams: [None; MAX_VERTEX_STREAMS],
        attributes: [None; MAX_VERTEX_STREAMS],
    };
    desc.streams[0] = Some(VertexStream {
        stride: 8,
        step: StepMode::Vertex,
    });
    desc.streams[1] = Some(VertexStream {
        stride: 0,
        step: StepMode::Vertex,
    });
    desc.attributes[0] = Some(VertexAttribute {
        location: 0,
        stream: 0,
        offset: 0,
        format: VertexFormat::Float32x2,
    });
    desc.attributes[1] = Some(VertexAttribute {
        location: 1,
        stream: 1,
        offset: 0,
        format: VertexFormat::Float32x4,
    });
    let vl = b.create_vertex_layout(&desc).expect("create_vertex_layout");
    let vp = viewport(N, N);
    let streams = [
        Some(VertexBinding {
            buffer: &quad,
            offset: 0,
        }),
        Some(VertexBinding {
            buffer: &colours,
            offset: 0,
        }),
    ];
    b.begin_pass(&color_pass::<B>(&v, LoadOp::Clear([0; 4])));
    b.draw(&call(
        &p,
        &bl,
        &ds,
        &rs,
        &vl,
        &streams,
        &vp,
        Topology::TriangleStrip,
        DrawRange::Vertices {
            first: 0,
            count: 4,
            first_instance: 0,
            instances: 2,
        },
    ));
    b.end_pass();
    let got = read_texture(&mut b, region(&t, 0, 0, 0, 0), extent(N, N, 1), 4);
    let expected: Vec<u8> = (0..N * N).flat_map(|_| [64, 128, 191, 255]).collect();
    assert_close(&got, &expected, 1, 4, N as usize);
    ok(&mut b);
}

/// A comparison sampler compares the reference with the stored depth by its function: a
/// `depth32float` texel cleared to 0.5, compared at each of four pixels with the pixel's x over 4
/// (0.125, 0.375, 0.625, 0.875) by `Less` into red and `GreaterEqual` into green.
pub fn comparison_samplers_compare_with_the_stored_depth<B: Gpu>(mut b: B) {
    needs(
        &b,
        Format::Depth32Float,
        FormatUse::DEPTH_STENCIL | FormatUse::SAMPLE,
    );
    const N: u32 = 4;
    const COMPARED: &str = "
    @group(0) @binding(16) var less: sampler_comparison;
    @group(0) @binding(17) var greater_equal: sampler_comparison;
    @group(0) @binding(32) var depth: texture_depth_2d;
    @vertex fn vs(@location(0) p: vec2<f32>) -> @builtin(position) vec4<f32> {
        return vec4<f32>(p, 0.5, 1.0);
    }
    @fragment fn fs(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
        let r = pos.x / 4.0;
        let at = vec2<f32>(0.5);
        return vec4<f32>(textureSampleCompareLevel(depth, less, at, r),
                         textureSampleCompareLevel(depth, greater_equal, at, r), 0.0, 1.0);
    }
    ";
    let d = texture(
        &mut b,
        Format::Depth32Float,
        (1, 1),
        1,
        1,
        TextureUsage::RENDER | TextureUsage::SAMPLE,
    );
    let dv = view(&mut b, &d, Format::Depth32Float);
    b.begin_pass(&PassDesc {
        colors: Default::default(),
        depth: Some(DepthAttachment {
            view: &dv,
            depth: Some(AspectOps {
                load: LoadOp::Clear(0.5f32.to_bits()),
                store: StoreOp::Store,
                read_only: false,
            }),
            stencil: None,
        }),
        empty: None,
        occlusion: None,
    });
    b.end_pass();
    let sampler = |b: &mut B, compare| {
        b.create_sampler(&SamplerDesc {
            min: Filter::Nearest,
            mag: Filter::Nearest,
            mip: Filter::Nearest,
            address: [AddressMode::Clamp; 3],
            lod_range: [0.0f32.to_bits(), 32.0f32.to_bits()],
            anisotropy: 1,
            compare: Some(compare),
            border: BorderColor::TransparentBlack,
        })
        .expect("create_sampler")
    };
    let less = sampler(&mut b, CompareFn::Less);
    let greater_equal = sampler(&mut b, CompareFn::GreaterEqual);
    let set = b
        .create_binding_set(&[
            BindingEntry {
                binding: 16,
                stages: StageSet::FRAGMENT,
                resource: BindingResource::Sampler(&less),
            },
            BindingEntry {
                binding: 17,
                stages: StageSet::FRAGMENT,
                resource: BindingResource::Sampler(&greater_equal),
            },
            BindingEntry {
                binding: 32,
                stages: StageSet::FRAGMENT,
                resource: BindingResource::Texture(&dv),
            },
        ])
        .expect("create_binding_set");
    let (t, v) = rgba8_target(&mut b, N);
    let quad = vertex_buffer(&mut b, &QUAD);
    let p = program(&mut b, COMPARED, "vs", "fs");
    let bl = blend(&mut b, opaque());
    let ds = depth_test(&mut b, None, false);
    let rs = raster(&mut b, CullMode::None);
    let vl = positions(&mut b);
    let vp = viewport(N, 1);
    let streams = [Some(VertexBinding {
        buffer: &quad,
        offset: 0,
    })];
    b.begin_pass(&color_pass::<B>(&v, LoadOp::Clear([0; 4])));
    b.draw(&DrawCall {
        bindings: [Some(&set), None, None, None],
        ..call(
            &p,
            &bl,
            &ds,
            &rs,
            &vl,
            &streams,
            &vp,
            Topology::TriangleStrip,
            vertices(0, 4),
        )
    });
    b.end_pass();
    let got = read_texture(&mut b, region(&t, 0, 0, 0, 0), extent(N, 1, 1), 4);
    let expected = [
        255, 0, 0, 255, 255, 0, 0, 255, 0, 255, 0, 255, 0, 255, 0, 255,
    ];
    assert_close(&got, &expected, 0, 4, N as usize);
    ok(&mut b);
}

/// A linear value goes evenly across the screen, a perspective one by depth: over a quad whose w is 1 at its left and 3 at its
/// right, x being how far across a pixel's centre is, the first is x and the second x / 3 over 1 - x + x / 3.
pub fn a_linear_value_crosses_the_screen_evenly<B: Gpu>(mut b: B) {
    const CROSSING: &str = "
struct V {
    @builtin(position) at: vec4<f32>,
    @location(0) @interpolate(linear) even: f32,
    @location(1) deep: f32,
}
@vertex fn vs(@location(0) p: vec2<f32>) -> V {
    let x = p.x * 0.5 + 0.5;
    let w = 1.0 + 2.0 * x;
    return V(vec4<f32>(p * w, 0.5 * w, w), x, x);
}
@fragment fn fs(v: V) -> @location(0) vec4<f32> { return vec4<f32>(v.even, v.deep, 0.0, 1.0); }";
    let usage = TextureUsage::RENDER | TextureUsage::COPY_SRC;
    let t = texture(&mut b, Format::Rgba8Unorm, (4, 1), 1, 1, usage);
    let v = view(&mut b, &t, Format::Rgba8Unorm);
    let quad = vertex_buffer(&mut b, &QUAD);
    let p = program(&mut b, CROSSING, "vs", "fs");
    let bl = blend(&mut b, opaque());
    let ds = depth_test(&mut b, None, false);
    let rs = raster(&mut b, CullMode::None);
    let vl = positions(&mut b);
    let vp = viewport(4, 1);
    let streams = [Some(VertexBinding {
        buffer: &quad,
        offset: 0,
    })];
    let topology = Topology::TriangleStrip;
    let drawn = call(
        &p,
        &bl,
        &ds,
        &rs,
        &vl,
        &streams,
        &vp,
        topology,
        vertices(0, 4),
    );
    pass_of(
        &mut b,
        &color_pass::<B>(&v, LoadOp::Clear([0; 4])),
        &[drawn],
    );
    let got = read_texture(&mut b, region(&t, 0, 0, 0, 0), extent(4, 1, 1), 4);
    let want = [
        [32, 12, 0, 255],
        [96, 42, 0, 255],
        [159, 91, 0, 255],
        [223, 179, 0, 255],
    ];
    assert_close(&got, want.as_flattened(), 1, 4, 4);
    ok(&mut b);
}

/// The levels and layers of the texture attached in the tests of a pass that only reads an aspect, and a side of its level 0: its
/// second level is as large as [`APART`] by [`APART`] texels, one for each level and layer.
const APART: u32 = 3;
const APART_SIDE: u32 = 2 * APART;
/// The level and the layer attached there: neither the first nor the last of either.
const ATTACHED: (u32, u32) = (1, 1);

/// What the draws of those tests load: `aspect(at)` is a level's last texel of the layer `at.y` and the level `at.x`, and
/// `beside()` the reds of colour textures bound before, between and after what the pass attaches, in its set and in others.
const APART_WGSL: &str = "
@group(0) @binding(33) var c0: texture_2d<f32>;
@group(1) @binding(32) var c1: texture_2d<f32>;
@group(1) @binding(33) var d: texture_depth_2d_array;
@group(1) @binding(34) var s: texture_2d_array<u32>;
@group(1) @binding(35) var c2: texture_2d<f32>;
@group(2) @binding(33) var c3: texture_2d<f32>;
@vertex fn vs(@location(0) p: vec2<f32>) -> @builtin(position) vec4<f32> { return vec4<f32>(p, 0.5, 1.0); }
fn beside() -> f32 {
    let at = vec2<i32>(0);
    return textureLoad(c0, at, 0).r + textureLoad(c1, at, 0).r + textureLoad(c2, at, 0).r + textureLoad(c3, at, 0).r;
}
@fragment fn depth(@builtin(position) p: vec4<f32>) -> @location(0) vec4<f32> {
    let at = vec2<i32>(p.xy);
    let end = vec2<i32>((6 >> u32(at.x)) - 1);
    return vec4<f32>(textureLoad(d, end, at.y, at.x) * 0.5, 0.0, beside(), 1.0);
}
@fragment fn stencil(@builtin(position) p: vec4<f32>) -> @location(0) vec4<f32> {
    let at = vec2<i32>(p.xy);
    let end = vec2<i32>((6 >> u32(at.x)) - 1);
    return vec4<f32>(0.0, f32(textureLoad(s, end, at.y, at.x).r) / 255.0, beside(), 1.0);
}";

/// The entry binding `view` for the fragment stage at `binding`.
fn loaded<B: Gpu>(binding: u32, view: &B::TextureView) -> BindingEntry<'_, B> {
    BindingEntry {
        binding,
        stages: StageSet::FRAGMENT,
        resource: BindingResource::Texture(view),
    }
}

/// What one level and layer holds: depth and stencil.
type Held = (f32, u8);

/// A pass that only reads one aspect of what it attaches, or both, lets its draws load it from every level and layer of the
/// texture, whatever they do to the other aspect, and wherever it stands among what they bind. Each level and layer holds a depth
/// and a stencil of its own. The pass draws, writes anew the level and layer it attaches and another one, and draws again: its
/// first draws load what was there, the second what is there since. After it the other aspect holds what the draws wrote, and a
/// pass that attaches nothing loads what was cleared into the texture after that; and all of it once more.
pub fn each_aspect_a_pass_only_reads_is_loaded_in_it<B: Gpu>(mut b: B) {
    let quad = vertex_buffer(&mut b, &QUAD);
    let programs = ["depth", "stencil"].map(|entry| program(&mut b, APART_WGSL, "vs", entry));
    let part = |dst| BlendComponent {
        src: BlendFactor::One,
        dst,
        op: BlendOp::Add,
    };
    let added = RenderTargetBlend {
        blend: Some((part(BlendFactor::One), part(BlendFactor::Zero))),
        writes: ColorWrites::all(),
    };
    let bl = blend(&mut b, added);
    let untested = depth_test(&mut b, None, false);
    let rs = raster(&mut b, CullMode::None);
    let vl = positions(&mut b);
    let vp = viewport(APART, APART);
    let streams = [Some(VertexBinding {
        buffer: &quad,
        offset: 0,
    })];
    // Their reds add up to 15 in every draw.
    let usage = TextureUsage::SAMPLE | TextureUsage::COPY_DST;
    let colours = [1u8, 2, 4, 8].map(|red| {
        let t = texture(&mut b, Format::Rgba8Unorm, (1, 1), 1, 1, usage);
        let whole = region(&t, 0, 0, 0, 0);
        let texel = [red, 100, 100, 255];
        b.write_texture(&whole, extent(1, 1, 1), &texel, 4, 1, WriteMode::Ordered);
        view(&mut b, &t, Format::Rgba8Unorm)
    });
    let [first, third] = [0, 3].map(|c| {
        b.create_binding_set(&[loaded::<B>(33, &colours[c])])
            .expect("create_binding_set")
    });
    let usage = TextureUsage::RENDER | TextureUsage::COPY_SRC;
    let t = texture(&mut b, Format::Rgba8Unorm, (APART, APART), 1, 1, usage);
    let v = view(&mut b, &t, Format::Rgba8Unorm);
    for format in [
        Format::Depth32Float,
        Format::Depth24PlusStencil8,
        Format::Depth32FloatStencil8,
    ] {
        let uses = b.caps().formats.uses[format as usize];
        if !uses.contains(FormatUse::DEPTH_STENCIL | FormatUse::SAMPLE | FormatUse::COPY_OUT) {
            continue;
        }
        let stencils = FORMAT_FACTS[format as usize].kind == FormatKind::DepthStencil;
        for (writes_depth, writes_stencil) in [(false, false), (false, true), (true, false)] {
            if !stencils && (writes_depth || writes_stencil) {
                continue;
            }
            let copies = TextureUsage::COPY_SRC | TextureUsage::COPY_DST;
            let usage = TextureUsage::RENDER | TextureUsage::SAMPLE | copies;
            let side = (APART_SIDE, APART_SIDE);
            let both = texture(&mut b, format, side, APART, APART, usage);
            let desc = |dimension, (mip, mips), (layer, layers), stencil| TextureViewDesc {
                format,
                dimension,
                base_mip: mip,
                mip_count: mips,
                base_layer: layer,
                layer_count: layers,
                stencil,
            };
            // Level by level of each layer, as the target's rows hold them.
            let places: Vec<(u32, u32)> = (0..APART)
                .flat_map(|layer| (0..APART).map(move |mip| (mip, layer)))
                .collect();
            let at = |place| places.iter().position(|p| *p == place).expect("a place");
            let one: Vec<B::TextureView> = places
                .iter()
                .map(|&(mip, layer)| {
                    let desc = desc(ViewDimension::D2, (mip, 1), (layer, 1), false);
                    b.create_view(&both, &desc).expect("create_view")
                })
                .collect();
            let mut held: Vec<Held> = (0..9u8)
                .map(|i| (0.5 + f32::from(i) / 32.0, 10 + i))
                .collect();
            let clear = |b: &mut B, place, (depth, stencil): Held| {
                let mut pass = PassDesc {
                    colors: Default::default(),
                    depth: None,
                    empty: None,
                    occlusion: None,
                };
                pass.depth = Some(DepthAttachment {
                    view: &one[at(place)],
                    depth: Some(AspectOps {
                        load: LoadOp::Clear(depth.to_bits()),
                        store: StoreOp::Store,
                        read_only: false,
                    }),
                    stencil: stencils.then_some(AspectOps {
                        load: LoadOp::Clear(stencil),
                        store: StoreOp::Store,
                        read_only: false,
                    }),
                });
                pass_of(b, &pass, &[]);
            };
            for (place, held) in places.iter().zip(&held) {
                clear(&mut b, *place, *held);
            }
            let aspects = if stencils { 2 } else { 1 };
            let all = [false, true][..aspects]
                .iter()
                .map(|stencil| {
                    let desc = desc(ViewDimension::D2Array, (0, APART), (0, APART), *stencil);
                    b.create_view(&both, &desc).expect("create_view")
                })
                .collect::<Vec<_>>();
            let sets: Vec<B::BindingSet> = (33..)
                .zip(&all)
                .map(|(binding, view)| {
                    let entries = [
                        loaded::<B>(32, &colours[1]),
                        loaded::<B>(binding, view),
                        loaded::<B>(35, &colours[2]),
                    ];
                    b.create_binding_set(&entries).expect("create_binding_set")
                })
                .collect();
            let face = StencilFace {
                compare: CompareFn::Always,
                fail: StencilOp::Keep,
                depth_fail: StencilOp::Keep,
                pass: if writes_stencil {
                    StencilOp::Replace
                } else {
                    StencilOp::Keep
                },
            };
            let tested = b
                .create_depth_stencil(&DepthStencilDesc {
                    depth_compare: Some(CompareFn::LessEqual),
                    depth_write: writes_depth,
                    stencil: stencils.then_some((face, face)),
                    stencil_read_mask: [0xff; 2],
                    stencil_write_mask: [0xff; 2],
                    depth_bounds: None,
                })
                .expect("create_depth_stencil");
            let draw = |aspect: usize, ds| DrawCall {
                bindings: [Some(&first), Some(&sets[aspect]), Some(&third), None],
                stencil_reference: [9; 2],
                ..call(
                    &programs[aspect],
                    &bl,
                    ds,
                    &rs,
                    &vl,
                    &streams,
                    &vp,
                    Topology::TriangleStrip,
                    vertices(0, 4),
                )
            };
            let read = [!writes_depth, stencils && !writes_stencil];
            for round in 0..2u8 {
                let what = format!(
                    "{format:?}, depth written {writes_depth}, stencil {writes_stencil}, round {round}"
                );
                let mut pass = color_pass::<B>(&v, LoadOp::Clear([0; 4]));
                pass.depth = Some(DepthAttachment {
                    view: &one[at(ATTACHED)],
                    depth: Some(AspectOps {
                        load: LoadOp::Load,
                        store: StoreOp::Store,
                        read_only: !writes_depth,
                    }),
                    stencil: stencils.then_some(AspectOps {
                        load: LoadOp::Load,
                        store: StoreOp::Store,
                        read_only: !writes_stencil,
                    }),
                });
                // Two draws of each aspect read add up.
                let mut sums = vec![[0.0, 0.0, 0.0]; 9];
                b.begin_pass(&pass);
                for written in [false, true] {
                    for (place, depth, stencil) in [(ATTACHED, 0.9375f32, 3u8), ((0, 2), 0.25, 5)] {
                        if !written {
                            continue;
                        }
                        let (depth, stencil) = (depth - f32::from(round) / 16.0, stencil + round);
                        let side = APART_SIDE >> place.0;
                        let texels = (side * side) as usize;
                        if read[0] {
                            let word = match FORMAT_FACTS[format as usize].kind {
                                FormatKind::DepthStencil
                                    if format == Format::Depth24PlusStencil8 =>
                                {
                                    ((f64::from(depth) * f64::from(0xff_ffff)).round() as u32)
                                        .to_le_bytes()
                                }
                                _ => depth.to_le_bytes(),
                            };
                            b.write_texture(
                                &region(&both, place.0, place.1, 0, 0),
                                extent(side, side, 1),
                                &word.repeat(texels),
                                4 * side,
                                side,
                                WriteMode::Ordered,
                            );
                            held[at(place)].0 = depth;
                        }
                        if read[1] {
                            b.write_texture(
                                &TextureRegion {
                                    stencil: true,
                                    ..region(&both, place.0, place.1, 0, 0)
                                },
                                extent(side, side, 1),
                                &vec![stencil; texels],
                                side,
                                side,
                                WriteMode::Ordered,
                            );
                            held[at(place)].1 = stencil;
                        }
                    }
                    for aspect in (0..2).filter(|aspect| read[*aspect]) {
                        b.draw(&draw(aspect, &tested));
                        for (sum, held) in sums.iter_mut().zip(&held) {
                            sum[aspect] += [held.0 * 127.5, f32::from(held.1)][aspect];
                            sum[2] += 15.0;
                        }
                    }
                }
                b.end_pass();
                let reads = |b: &mut B, sums: &[[f32; 3]], what: &str| {
                    let got = read_texture(b, region(&t, 0, 0, 0, 0), extent(APART, APART, 1), 4);
                    for ((got, sum), place) in got.chunks(4).zip(sums).zip(&places) {
                        let near = got
                            .iter()
                            .zip(sum)
                            .all(|(g, s)| (f32::from(*g) - s).abs() < 2.0);
                        assert!(
                            near,
                            "{what}, level and layer {place:?}: {got:?}, not {sum:?}"
                        );
                    }
                };
                reads(&mut b, &sums, &what);
                if writes_depth {
                    held[at(ATTACHED)].0 = 0.5;
                }
                if writes_stencil {
                    held[at(ATTACHED)].1 = 9;
                }
                for (&(mip, layer), held) in places.iter().zip(&held) {
                    let side = APART_SIDE >> mip;
                    let of = |stencil| TextureRegion {
                        stencil,
                        ..region(&both, mip, layer, 0, 0)
                    };
                    let texels = (side * side) as usize;
                    let depths = read_texture(&mut b, of(false), extent(side, side, 1), 4);
                    let depth = u32::from_le_bytes(depths[..4].try_into().expect("four bytes"));
                    let depth = match format {
                        Format::Depth24PlusStencil8 => {
                            f64::from(depth & 0xff_ffff) / f64::from(0xff_ffff)
                        }
                        _ => f64::from(f32::from_bits(depth)),
                    };
                    let near = (depth - f64::from(held.0)).abs() < 1e-6;
                    assert!(near, "{what}, level {mip} of layer {layer}: {depth}");
                    if stencils {
                        let got = read_texture(&mut b, of(true), extent(side, side, 1), 1);
                        assert_eq!(got, vec![held.1; texels], "{what}, level {mip} of {layer}");
                    }
                }
                // The next pass attaches nothing, and loads what was cleared there since by the same sets.
                let since = (0.5625 + f32::from(round) / 8.0, 21 + round);
                clear(&mut b, ATTACHED, since);
                held[at(ATTACHED)] = since;
                let drawn: Vec<_> = (0..aspects).map(|a| draw(a, &untested)).collect();
                pass_of(&mut b, &color_pass::<B>(&v, LoadOp::Clear([0; 4])), &drawn);
                let sums: Vec<[f32; 3]> = held
                    .iter()
                    .map(|(depth, stencil)| match stencils {
                        true => [depth * 127.5, f32::from(*stencil), 30.0],
                        false => [depth * 127.5, 0.0, 15.0],
                    })
                    .collect();
                reads(&mut b, &sums, &format!("after {what}"));
                ok(&mut b);
            }
        }
    }
}

/// A pass that only reads its depth tests its draws against it while their program loads it from a view of its level and the
/// next one alone: over depths of 0.25 and 0.75 a quad at 0.5 passes the second alone, where it draws the depths it
/// loads.
pub fn a_pass_that_only_reads_depth_lets_a_program_load_it<B: Gpu>(mut b: B) {
    const LOADED: &str = "
@group(0) @binding(32) var plain: texture_2d<f32>;
@group(0) @binding(33) var depth: texture_depth_2d_array;
@vertex fn vs(@location(0) p: vec2<f32>) -> @builtin(position) vec4<f32> { return vec4<f32>(p, 0.5, 1.0); }
@fragment fn fs(@builtin(position) at: vec4<f32>) -> @location(0) vec4<f32> {
    let p = vec2<i32>(at.xy);
    let near = textureLoad(depth, p, 1, 0);
    let far = textureLoad(depth, vec2<i32>(p.x / 2, 0), 2, 1);
    return vec4<f32>(near, far, textureLoad(plain, vec2<i32>(0), 0).r, 1.0);
}";
    let format = Format::Depth32Float;
    needs(&b, format, FormatUse::DEPTH_STENCIL | FormatUse::SAMPLE);
    let usage = TextureUsage::RENDER | TextureUsage::SAMPLE | TextureUsage::COPY_DST;
    let d = texture(&mut b, format, (8, 8), 3, 4, usage);
    // Level 2 of layer 1 is attached, of 2 by 2 texels; level 3 of layer 2, of one, is the last loaded.
    for layer in 0..3 {
        for mip in 0..4 {
            let side = 8u32 >> mip;
            let depths = match (mip, layer) {
                (2, 1) => [0.25f32, 0.75].repeat(2),
                (3, 2) => vec![0.4],
                _ => vec![0.1; (side * side) as usize],
            };
            b.write_texture(
                &region(&d, mip, layer, 0, 0),
                extent(side, side, 1),
                &floats(&depths),
                4 * side,
                side,
                WriteMode::Ordered,
            );
        }
    }
    let part = |dimension, mip_count, (base_layer, layer_count)| TextureViewDesc {
        format,
        dimension,
        base_mip: 2,
        mip_count,
        base_layer,
        layer_count,
        stencil: false,
    };
    let attached = part(ViewDimension::D2, 1, (1, 1));
    let attached = b.create_view(&d, &attached).expect("create_view");
    let arrayed = part(ViewDimension::D2Array, 2, (0, 3));
    let arrayed = b.create_view(&d, &arrayed).expect("create_view");
    let usage = TextureUsage::SAMPLE | TextureUsage::COPY_DST;
    let plain = texture(&mut b, Format::Rgba8Unorm, (1, 1), 1, 1, usage);
    let whole = region(&plain, 0, 0, 0, 0);
    let texel = [40, 0, 0, 255];
    b.write_texture(&whole, extent(1, 1, 1), &texel, 4, 1, WriteMode::Ordered);
    let plain = view(&mut b, &plain, Format::Rgba8Unorm);
    let entries = [loaded::<B>(32, &plain), loaded::<B>(33, &arrayed)];
    let set = b.create_binding_set(&entries).expect("create_binding_set");
    let usage = TextureUsage::RENDER | TextureUsage::COPY_SRC;
    let t = texture(&mut b, Format::Rgba8Unorm, (2, 2), 1, 1, usage);
    let v = view(&mut b, &t, Format::Rgba8Unorm);
    let quad = vertex_buffer(&mut b, &QUAD);
    let p = program(&mut b, LOADED, "vs", "fs");
    let bl = blend(&mut b, opaque());
    let ds = depth_test(&mut b, Some(CompareFn::Less), false);
    let rs = raster(&mut b, CullMode::None);
    let vl = positions(&mut b);
    let vp = viewport(2, 2);
    let streams = [Some(VertexBinding {
        buffer: &quad,
        offset: 0,
    })];
    let drawn = DrawCall {
        bindings: [Some(&set), None, None, None],
        ..call(
            &p,
            &bl,
            &ds,
            &rs,
            &vl,
            &streams,
            &vp,
            Topology::TriangleStrip,
            vertices(0, 4),
        )
    };
    let mut pass = color_pass::<B>(&v, LoadOp::Clear([0; 4]));
    pass.depth = Some(DepthAttachment {
        view: &attached,
        depth: Some(AspectOps {
            load: LoadOp::Load,
            store: StoreOp::Store,
            read_only: true,
        }),
        stencil: None,
    });
    pass_of(&mut b, &pass, &[drawn]);
    let got = read_texture(&mut b, region(&t, 0, 0, 0, 0), extent(2, 2, 1), 4);
    let row = [0, 0, 0, 0, 191, 102, 40, 255];
    assert_close(&got, &row.repeat(2), 1, 4, 2);
    ok(&mut b);
}

/// Each primitive blends into a 16-bit packed target over the bits its format holds after the one before, however many the draw
/// has: a red of 0.4 of its step, added by each, leaves none, where the sum of 5,000 of them rounded once would fill it. A step of
/// blue, added by the 4,096th, the 4,097th and the last of 5,000 alone, tells that each was drawn: from a list, from a list
/// of instances, and into the second of two targets.
pub fn each_of_many_primitives_blends_over_the_bits_a_packed_target_holds<B: Gpu>(mut b: B) {
    const FAINT: &str = "
struct V { @builtin(position) at: vec4<f32>, @location(0) @interpolate(flat, either) id: u32 }
struct F { @location(0) a: vec4<f32>, @location(1) b: vec4<f32> }
@vertex fn vs(@builtin(vertex_index) v: u32, @builtin(instance_index) i: u32) -> V {
    let k = v % 3u;
    let at = vec4<f32>(select(-1.0, 3.0, k == 1u), select(-1.0, 3.0, k == 2u), 0.5, 1.0);
    return V(at, v / 3u + 2500u * i);
}
fn faint(v: V) -> vec4<f32> {
    let marked = v.id == 4095u || v.id == 4096u || v.id == 4999u;
    return vec4<f32>(0.4 / 31.0, 0.0, select(0.0, 1.0 / 31.0, marked), 1.0);
}
@fragment fn one(v: V) -> @location(0) vec4<f32> { return faint(v); }
@fragment fn two(v: V) -> F { return F(vec4<f32>(0.0), faint(v)); }";
    let vl = b
        .create_vertex_layout(&VertexLayoutDesc {
            streams: [None; MAX_VERTEX_STREAMS],
            attributes: [None; MAX_VERTEX_STREAMS],
        })
        .expect("create_vertex_layout");
    let programs = ["one", "two"].map(|entry| program(&mut b, FAINT, "vs", entry));
    let one = BlendComponent {
        src: BlendFactor::One,
        dst: BlendFactor::One,
        op: BlendOp::Add,
    };
    let added = RenderTargetBlend {
        blend: Some((one, one)),
        writes: ColorWrites::all(),
    };
    let bl = blend(&mut b, added);
    let ds = depth_test(&mut b, None, false);
    let rs = raster(&mut b, CullMode::None);
    let vp = viewport(1, 1);
    let uses = FormatUse::RENDER | FormatUse::BLEND | FormatUse::COPY_OUT;
    let usage = TextureUsage::RENDER | TextureUsage::COPY_SRC;
    for (format, slot, triangles, instances, marked) in [
        (Format::B5g6r5Unorm, 0, 4096, 1, 1),
        (Format::B5g6r5Unorm, 1, 4097, 1, 2),
        (Format::B5g6r5Unorm, 0, 5000, 1, 3),
        (Format::Bgr5a1Unorm, 0, 2500, 2, 3),
    ] {
        if !b.caps().formats.uses[format as usize].contains(uses) {
            continue;
        }
        let made = [Format::Rgba8Unorm, format].map(|format| {
            let t = texture(&mut b, format, (1, 1), 1, 1, usage);
            let v = view(&mut b, &t, format);
            (t, v)
        });
        let clear = LoadOp::Clear([0; 4]);
        let mut pass = color_pass::<B>(&made[1 - slot].1, clear);
        if slot == 1 {
            pass.colors[1] = color_pass::<B>(&made[1].1, clear).colors[0].take();
        }
        let range = DrawRange::Vertices {
            first: 0,
            count: 3 * triangles,
            first_instance: 0,
            instances,
        };
        let topology = Topology::TriangleList;
        let drawn = call(
            &programs[slot],
            &bl,
            &ds,
            &rs,
            &vl,
            &[],
            &vp,
            topology,
            range,
        );
        pass_of(&mut b, &pass, &[drawn]);
        let whole = region(&made[1].0, 0, 0, 0, 0);
        let bytes = read_texture(&mut b, whole, extent(1, 1, 1), 2);
        let bits = u16::from_le_bytes([bytes[0], bytes[1]]);
        let red = match format {
            Format::B5g6r5Unorm => bits >> 11,
            _ => bits >> 10 & 31,
        };
        let what = format!("{triangles} triangles of {instances} instances, slot {slot}");
        assert_eq!((red, bits & 31), (0, marked), "{format:?}, {what}");
        ok(&mut b);
    }
}

/// A block that writes depth draws over a target of stencil alone too, which has none to write: the stencil test decides.
pub fn a_target_of_stencil_alone_takes_a_block_that_writes_depth<B: Gpu>(mut b: B) {
    let format = Format::Stencil8;
    if !b.caps().formats.uses[format as usize].contains(FormatUse::DEPTH_STENCIL) {
        return;
    }
    let s = texture(&mut b, format, (1, 1), 1, 1, TextureUsage::RENDER);
    let sv = view(&mut b, &s, format);
    let (t, v) = rgba8_target(&mut b, 1);
    let covering = vertex_buffer(&mut b, &[-1.0, -1.0, 3.0, -1.0, -1.0, 3.0]);
    let p = program(&mut b, CONSTANT, "vs", "fs");
    let bl = blend(&mut b, opaque());
    let equal = StencilFace {
        compare: CompareFn::Equal,
        fail: StencilOp::Keep,
        depth_fail: StencilOp::Keep,
        pass: StencilOp::Keep,
    };
    let desc = DepthStencilDesc {
        depth_compare: Some(CompareFn::LessEqual),
        depth_write: true,
        stencil: Some((equal, equal)),
        stencil_read_mask: [0xff; 2],
        stencil_write_mask: [0xff; 2],
        depth_bounds: None,
    };
    let ds = b.create_depth_stencil(&desc).expect("create_depth_stencil");
    let rs = raster(&mut b, CullMode::None);
    let vl = positions(&mut b);
    let vp = viewport(1, 1);
    let streams = [Some(VertexBinding {
        buffer: &covering,
        offset: 0,
    })];
    let drawn_over = |b: &mut B, reference| {
        let topology = Topology::TriangleList;
        let drawn = DrawCall {
            stencil_reference: [reference; 2],
            ..call(
                &p,
                &bl,
                &ds,
                &rs,
                &vl,
                &streams,
                &vp,
                topology,
                vertices(0, 3),
            )
        };
        let mut pass = color_pass::<B>(&v, LoadOp::Clear([0; 4]));
        pass.depth = Some(DepthAttachment {
            view: &sv,
            depth: None,
            stencil: Some(AspectOps {
                load: LoadOp::Clear(5),
                store: StoreOp::Store,
                read_only: false,
            }),
        });
        pass_of(b, &pass, &[drawn]);
        read_texture(b, region(&t, 0, 0, 0, 0), extent(1, 1, 1), 4) != [0; 4]
    };
    assert_eq!([4, 5].map(|n| drawn_over(&mut b, n)), [false, true]);
    ok(&mut b);
}

/// A program that writes a depth, beside a colour, between two or alone, does so where the pass has a depth target; where it has none,
/// or one of stencil alone, the depth goes nowhere and each colour to its target.
pub fn a_programs_depth_goes_nowhere_without_a_depth_target<B: Gpu>(mut b: B) {
    const BETWEEN: &str = "
struct O { @location(0) a: vec4<f32>, @builtin(frag_depth) d: f32, @location(1) b: vec4<f32> }
@fragment fn fs(@builtin(position) p: vec4<f32>, @builtin(front_facing) f: bool) -> O {
    if p.x < 1.0 && (f || !f) { return O(vec4<f32>(1.0, 0.0, 0.0, 1.0), 0.25, vec4<f32>(0.0, 0.0, 1.0, 1.0)); }
    return O(vec4<f32>(0.0, 1.0, 0.0, 1.0), 0.75, vec4<f32>(1.0));
}";
    const BESIDE: &str = "
struct O { @builtin(frag_depth) d: f32, @location(0) a: vec4<f32> }
@fragment fn fs(@builtin(position) p: vec4<f32>) -> O {
    if p.x < 1.0 { return O(0.25, vec4<f32>(1.0, 0.0, 0.0, 1.0)); }
    return O(0.75, vec4<f32>(0.0, 1.0, 0.0, 1.0));
}";
    const ALONE: &str = "
@fragment fn fs(@builtin(position) p: vec4<f32>) -> @builtin(frag_depth) f32 {
    if p.x < 1.0 { return 0.25; }
    return 0.75;
}";
    let has = |b: &B, format: Format| {
        let uses = b.caps().formats.uses[format as usize];
        uses.contains(FormatUse::DEPTH_STENCIL)
    };
    let (depth, stencil) = (Format::Depth32Float, Format::Stencil8);
    let deep = [None, Some(depth), Some(stencil)];
    let deep: Vec<_> = deep
        .into_iter()
        .filter(|f| f.is_none_or(|f| has(&b, f)))
        .collect();
    let covering = vertex_buffer(&mut b, &[-1.0, -1.0, 3.0, -1.0, -1.0, 3.0]);
    let vertex = shader(&mut b, CONSTANT, "vs", ShaderStage::Vertex);
    let bl = blend(&mut b, opaque());
    let rs = raster(&mut b, CullMode::None);
    let vl = positions(&mut b);
    let vp = viewport(2, 1);
    let streams = [Some(VertexBinding {
        buffer: &covering,
        offset: 0,
    })];
    let (red, green, blue, white) = (
        [255, 0, 0, 255],
        [0, 255, 0, 255],
        [0, 0, 255, 255],
        [255; 4],
    );
    let held = [9; 4];
    for (source, colours) in [
        (BETWEEN, [[red, green], [blue, white]]),
        (BESIDE, [[red, green], [held; 2]]),
        (ALONE, [[held; 2], [held; 2]]),
    ] {
        let fragment = shader(&mut b, source, "fs", ShaderStage::Fragment);
        let p = Program::Render {
            vertex: &vertex,
            fragment: Some(&fragment),
        };
        let p = b.create_program(&p).expect("create_program");
        for &format in &deep {
            let made = [(); 2].map(|()| {
                let usage = TextureUsage::RENDER.union(TextureUsage::COPY_SRC);
                let t = texture(&mut b, Format::Rgba8Unorm, (2, 1), 1, 1, usage);
                let v = view(&mut b, &t, Format::Rgba8Unorm);
                (t, v)
            });
            let below = format.map(|format| {
                let usage = TextureUsage::RENDER.union(TextureUsage::COPY_SRC);
                let t = texture(&mut b, format, (2, 1), 1, 1, usage);
                let v = view(&mut b, &t, format);
                (t, v)
            });
            let ds = depth_test(&mut b, Some(CompareFn::Always), true);
            let grey = LoadOp::Clear(f32_bits([9.0 / 255.0; 4]));
            let mut pass = color_pass::<B>(&made[0].1, grey);
            pass.colors[1] = color_pass::<B>(&made[1].1, grey).colors[0].take();
            pass.depth = below.as_ref().map(|(_, view)| DepthAttachment {
                view,
                depth: (format == Some(depth)).then_some(AspectOps {
                    load: LoadOp::Clear(1.0f32.to_bits()),
                    store: StoreOp::Store,
                    read_only: false,
                }),
                stencil: (format == Some(stencil)).then_some(AspectOps {
                    load: LoadOp::Clear(5),
                    store: StoreOp::Store,
                    read_only: false,
                }),
            });
            let topology = Topology::TriangleList;
            let drawn = call(
                &p,
                &bl,
                &ds,
                &rs,
                &vl,
                &streams,
                &vp,
                topology,
                vertices(0, 3),
            );
            pass_of(&mut b, &pass, &[drawn]);
            for ((t, _), want) in made.iter().zip(colours) {
                let got = read_texture(&mut b, region(t, 0, 0, 0, 0), extent(2, 1, 1), 4);
                assert_eq!(got, want.concat(), "{format:?} of {source}");
            }
            if let (Some((t, _)), true) = (&below, format == Some(depth)) {
                let got = read_texture(&mut b, region(t, 0, 0, 0, 0), extent(2, 1, 1), 4);
                let want = [0.25f32, 0.75].map(f32::to_le_bytes).concat();
                assert_eq!(got, want, "the depths of {source}");
            }
            ok(&mut b);
        }
    }
}

/// One program reads layers of arrays in every way it may: a colour array through two samplers, and a depth array through a
/// comparison sampler, through a plain one at whole and fractional levels, and by loads. Each read takes the layer it names.
pub fn every_way_to_read_an_array_takes_its_layer<B: Gpu>(mut b: B) {
    let format = Format::Depth32Float;
    needs(&b, format, FormatUse::DEPTH_STENCIL | FormatUse::SAMPLE);
    const READ: &str = "
    @group(0) @binding(16) var inside: sampler;
    @group(0) @binding(17) var around: sampler;
    @group(0) @binding(18) var less: sampler_comparison;
    @group(0) @binding(32) var colours: texture_2d_array<f32>;
    @group(0) @binding(33) var depths: texture_depth_2d_array;
    @vertex fn vs(@location(0) p: vec2<f32>) -> @builtin(position) vec4<f32> {
        return vec4<f32>(p, 0.5, 1.0);
    }
    @fragment fn fs(@builtin(position) pos: vec4<f32>) -> @location(0) vec4<f32> {
        let layer = i32(pos.x);
        let centre = vec2<f32>(0.5);
        if pos.y < 1.0 {
            return vec4<f32>(textureSampleLevel(colours, inside, centre, layer, 0.0).x,
                             textureSampleLevel(colours, around, centre + 1.0, layer, 0.0).y,
                             textureSampleCompareLevel(depths, less, centre, layer, 0.5), 1.0);
        }
        return vec4<f32>(textureLoad(depths, vec2<i32>(0), layer, 0),
                         textureSampleLevel(depths, inside, centre, layer, 0),
                         textureSampleLevel(depths, around, centre + 1.0, layer, 0i), 1.0);
    }
    ";
    let usage = TextureUsage::RENDER | TextureUsage::SAMPLE | TextureUsage::COPY_DST;
    let colours = texture(&mut b, Format::Rgba8Unorm, (1, 1), 3, 1, usage);
    let texels = [10, 200, 0, 255, 60, 150, 0, 255, 110, 100, 0, 255];
    let whole = region(&colours, 0, 0, 0, 0);
    b.write_texture(&whole, extent(1, 1, 3), &texels, 4, 1, WriteMode::Ordered);
    let depths = texture(&mut b, format, (1, 1), 3, 1, usage);
    for (layer, depth) in [0.2f32, 0.6, 0.8].into_iter().enumerate() {
        let one = TextureViewDesc {
            format,
            dimension: ViewDimension::D2,
            base_mip: 0,
            mip_count: 1,
            base_layer: layer as u32,
            layer_count: 1,
            stencil: false,
        };
        let into = b.create_view(&depths, &one).expect("create_view");
        b.begin_pass(&PassDesc {
            colors: Default::default(),
            depth: Some(DepthAttachment {
                view: &into,
                depth: Some(AspectOps {
                    load: LoadOp::Clear(depth.to_bits()),
                    store: StoreOp::Store,
                    read_only: false,
                }),
                stencil: None,
            }),
            empty: None,
            occlusion: None,
        });
        b.end_pass();
    }
    let mut array = |texture, format| {
        let all = TextureViewDesc {
            format,
            dimension: ViewDimension::D2Array,
            base_mip: 0,
            mip_count: 1,
            base_layer: 0,
            layer_count: 3,
            stencil: false,
        };
        b.create_view(texture, &all).expect("create_view")
    };
    let [cv, dv] = [array(&colours, Format::Rgba8Unorm), array(&depths, format)];
    let [inside, around, less] = [
        (AddressMode::Clamp, None),
        (AddressMode::Repeat, None),
        (AddressMode::Clamp, Some(CompareFn::Less)),
    ]
    .map(|(address, compare)| {
        b.create_sampler(&SamplerDesc {
            min: Filter::Nearest,
            mag: Filter::Nearest,
            mip: Filter::Nearest,
            address: [address; 3],
            lod_range: [0.0f32.to_bits(), 32.0f32.to_bits()],
            anisotropy: 1,
            compare,
            border: BorderColor::TransparentBlack,
        })
        .expect("create_sampler")
    });
    let entries = [
        (16, BindingResource::Sampler(&inside)),
        (17, BindingResource::Sampler(&around)),
        (18, BindingResource::Sampler(&less)),
        (32, BindingResource::Texture(&cv)),
        (33, BindingResource::Texture(&dv)),
    ]
    .map(|(binding, resource)| BindingEntry {
        binding,
        stages: StageSet::FRAGMENT,
        resource,
    });
    let set = b.create_binding_set(&entries).expect("create_binding_set");
    let usage = TextureUsage::RENDER | TextureUsage::COPY_SRC;
    let t = texture(&mut b, Format::Rgba8Unorm, (3, 2), 1, 1, usage);
    let v = view(&mut b, &t, Format::Rgba8Unorm);
    let quad = vertex_buffer(&mut b, &QUAD);
    let p = program(&mut b, READ, "vs", "fs");
    let bl = blend(&mut b, opaque());
    let ds = depth_test(&mut b, None, false);
    let rs = raster(&mut b, CullMode::None);
    let vl = positions(&mut b);
    let vp = viewport(3, 2);
    let streams = [Some(VertexBinding {
        buffer: &quad,
        offset: 0,
    })];
    let topology = Topology::TriangleStrip;
    let drawn = DrawCall {
        bindings: [Some(&set), None, None, None],
        ..call(
            &p,
            &bl,
            &ds,
            &rs,
            &vl,
            &streams,
            &vp,
            topology,
            vertices(0, 4),
        )
    };
    pass_of(
        &mut b,
        &color_pass::<B>(&v, LoadOp::Clear([0; 4])),
        &[drawn],
    );
    let got = read_texture(&mut b, region(&t, 0, 0, 0, 0), extent(3, 2, 1), 4);
    let want = [
        [10, 200, 0, 255],
        [60, 150, 255, 255],
        [110, 100, 255, 255],
        [51, 51, 51, 255],
        [153, 153, 153, 255],
        [204, 204, 204, 255],
    ];
    assert_close(&got, want.as_flattened(), 1, 4, 3);
    ok(&mut b);
}

/// Indexed strips with 16 and 32-bit indices read from the index buffer's offset, restart at the
/// largest index value, and add the base vertex: two quads, left and right, from one strip of nine
/// indices. Where the back end has no [`Features::BASE_VERTEX_INSTANCE`] the base vertex is 0.
pub fn indexed_strips_restart_and_add_the_base_vertex<B: Gpu>(mut b: B) {
    const N: u32 = 4;
    let base = if b.caps().features.contains(Features::BASE_VERTEX_INSTANCE) {
        3
    } else {
        0
    };
    // `base` unused vertices, then a quad on the left of value 0.2 and one on the right of 0.6.
    let mut verts = vec![9.0f32; base as usize * 3];
    verts.extend_from_slice(&[
        -1.0, -1.0, 0.2, -1.0, 1.0, 0.2, 0.0, -1.0, 0.2, 0.0, 1.0, 0.2, //
        0.0, -1.0, 0.6, 0.0, 1.0, 0.6, 1.0, -1.0, 0.6, 1.0, 1.0, 0.6,
    ]);
    let vb = vertex_buffer(&mut b, &verts);
    let p = program(&mut b, VALUES, "flat", "red");
    let bl = blend(&mut b, opaque());
    let ds = depth_test(&mut b, None, false);
    let rs = raster(&mut b, CullMode::None);
    let vl = positions_and_values(&mut b);
    let vp = viewport(N, N);
    let streams = [Some(VertexBinding {
        buffer: &vb,
        offset: 0,
    })];
    let strip = [0u32, 1, 2, 3, u32::MAX, 4, 5, 6, 7];
    for format in [IndexFormat::U16, IndexFormat::U32] {
        // Two unused indices before the strip, so it starts at a non-zero offset.
        let mut bytes = Vec::new();
        for i in [7u32, 7].iter().chain(&strip) {
            match format {
                IndexFormat::U16 => bytes.extend_from_slice(&(*i as u16).to_le_bytes()),
                _ => bytes.extend_from_slice(&i.to_le_bytes()),
            }
        }
        let size = bytes.len() / (strip.len() + 2);
        let ib = buffer(
            &mut b,
            bytes.len() as u64,
            BufferUsage::INDEX | BufferUsage::COPY_DST,
        );
        b.write_buffer(&ib, 0, &bytes, WriteMode::Discard);
        let (t, v) = rgba8_target(&mut b, N);
        b.begin_pass(&color_pass::<B>(&v, LoadOp::Clear([0; 4])));
        b.draw(&DrawCall {
            index: Some(IndexBinding {
                buffer: &ib,
                offset: size as u64,
                format,
            }),
            restart: true,
            ..call(
                &p,
                &bl,
                &ds,
                &rs,
                &vl,
                &streams,
                &vp,
                Topology::TriangleStrip,
                DrawRange::Indexed {
                    first: 1,
                    count: strip.len() as u32,
                    base_vertex: base,
                    first_instance: 0,
                    instances: 1,
                },
            )
        });
        b.end_pass();
        let got = read_texture(&mut b, region(&t, 0, 0, 0, 0), extent(N, N, 1), 4);
        let mut expected = Vec::new();
        for _ in 0..N {
            for x in 0..N {
                expected.extend_from_slice(&[if x < N / 2 { 51 } else { 153 }, 0, 0, 255]);
            }
        }
        assert_close(&got, &expected, 0, 4, N as usize);
    }
    ok(&mut b);
}

/// An indexed draw one of whose vertices lies past its stream's end, which the interface allows
/// (`DrawRange`'s doc): that vertex reads a value from the buffer, zero or (0, 0, 0, x), or the
/// whole draw is dropped. The stream's bytes are only 0x00, 0x80 and 0xbf, so any value read from
/// it is at most a denormal above zero, and the draw covers no pixel centre right of x = 0 or above
/// y = 0 whichever happens; a draw after it into the top right quarter lands, the device kept.
pub fn an_indexed_draw_past_a_streams_end_covers_only_what_its_stream_allows<B: Gpu>(mut b: B) {
    const N: u32 = 8;
    let low_left = vertex_buffer(&mut b, &[-1.0, -1.0, -1.0, 0.0, 0.0, -1.0]);
    let top_right = vertex_buffer(&mut b, &[0.0, 0.0, 1.0, 0.0, 0.0, 1.0]);
    let indices: Vec<u8> = [0u32, 1, 9].iter().flat_map(|i| i.to_le_bytes()).collect();
    let ib = buffer(&mut b, 12, BufferUsage::INDEX | BufferUsage::COPY_DST);
    b.write_buffer(&ib, 0, &indices, WriteMode::Discard);
    let p = program(&mut b, CONSTANT, "vs", "fs");
    let bl = blend(&mut b, opaque());
    let ds = depth_test(&mut b, None, false);
    let rs = raster(&mut b, CullMode::None);
    let vl = positions(&mut b);
    let vp = viewport(N, N);
    let (t, v) = rgba8_target(&mut b, N);
    b.begin_pass(&color_pass::<B>(&v, LoadOp::Clear([0; 4])));
    let streams = [Some(VertexBinding {
        buffer: &low_left,
        offset: 0,
    })];
    b.draw(&DrawCall {
        index: Some(IndexBinding {
            buffer: &ib,
            offset: 0,
            format: IndexFormat::U32,
        }),
        ..call(
            &p,
            &bl,
            &ds,
            &rs,
            &vl,
            &streams,
            &vp,
            Topology::TriangleList,
            DrawRange::Indexed {
                first: 0,
                count: 3,
                base_vertex: 0,
                first_instance: 0,
                instances: 1,
            },
        )
    });
    let streams = [Some(VertexBinding {
        buffer: &top_right,
        offset: 0,
    })];
    b.draw(&call(
        &p,
        &bl,
        &ds,
        &rs,
        &vl,
        &streams,
        &vp,
        Topology::TriangleList,
        DrawRange::Vertices {
            first: 0,
            count: 3,
            first_instance: 0,
            instances: 1,
        },
    ));
    b.end_pass();
    ok(&mut b);
    let got = read_texture(&mut b, region(&t, 0, 0, 0, 0), extent(N, N, 1), 4);
    let at = |x: u32, y: u32| &got[((y * N + x) * 4) as usize..][..4];
    // Pixel (4, 3)'s centre is at (0.125, 0.125), inside the second triangle.
    assert_eq!(at(4, 3), ROUNDED_BYTES, "the draw after it is missing");
    for y in 0..N {
        for x in 0..N {
            let low_left = x < N / 2 && y >= N / 2;
            // The second triangle's pixels, and those whose centres lie on its long edge.
            let second = x >= N / 2 && y < N / 2 && (x - N / 2) + (N / 2 - 1 - y) < N / 2;
            if !low_left && !second {
                assert_eq!(at(x, y), [0; 4], "pixel ({x}, {y}) drawn");
            }
        }
    }
}

/// Either of two streams or an index buffer bound at its buffer's end holds nothing: a draw of no vertex, index or instance takes either,
/// and fetches nothing wherever its range lies; an indexed draw that fetches from the stream reads zeros (its buffer holds
/// nothing else) or is dropped, and one whose arguments come from a buffer draws nothing without an index. A draw after them
/// all covers the target. The stream bound before each is of another buffer or place.
pub fn draws_over_buffers_bound_at_their_end_draw_nothing<B: Gpu>(mut b: B) {
    const N: u32 = 4;
    // Each of the two streams holds the places of the vertices in its turn, the other zeros.
    const SUM: &str = "
    @vertex fn vs(@location(0) p: vec2<f32>, @location(1) by: vec2<f32>) -> @builtin(position) vec4<f32> {
        return vec4<f32>(p + by, 0.0, 1.0);
    }
    ";
    let zeros = vertex_buffer(&mut b, &[0.0; 6]);
    let covering = vertex_buffer(&mut b, &[-1.0, -1.0, 3.0, -1.0, -1.0, 3.0]);
    let mut indices = |numbers: [u32; 3]| {
        let ib = buffer(&mut b, 12, BufferUsage::INDEX | BufferUsage::COPY_DST);
        let bytes = numbers.map(u32::to_le_bytes).concat();
        b.write_buffer(&ib, 0, &bytes, WriteMode::Discard);
        ib
    };
    let ib = indices([0, 1, 2]);
    // The largest index restarts a strip in some APIs, which a back end then looks for before it draws.
    let largest = indices([0, 1, u32::MAX]);
    let args: Vec<u8> = [3u32, 1, 0, 0, 0]
        .iter()
        .flat_map(|a| a.to_le_bytes())
        .collect();
    let args_usage = BufferUsage::INDIRECT | BufferUsage::COPY_DST;
    let ab = b.caps().features.contains(Features::INDIRECT).then(|| {
        let ab = buffer(&mut b, 20, args_usage);
        b.write_buffer(&ab, 0, &args, WriteMode::Discard);
        ab
    });
    let vertex = shader(&mut b, SUM, "vs", ShaderStage::Vertex);
    let fragment = shader(&mut b, CONSTANT, "fs", ShaderStage::Fragment);
    let p = Program::Render {
        vertex: &vertex,
        fragment: Some(&fragment),
    };
    let p = b.create_program(&p).expect("create_program");
    let bl = blend(&mut b, opaque());
    let ds = depth_test(&mut b, None, false);
    let rs = raster(&mut b, CullMode::None);
    let [vl, by_instance] =
        [StepMode::Vertex, StepMode::Instance(1)].map(|step| two_streams(&mut b, step));
    let vp = viewport(N, N);
    let (t, v) = rgba8_target(&mut b, N);
    let vertices = |first, count, instances| DrawRange::Vertices {
        first,
        count,
        first_instance: 0,
        instances,
    };
    let indexed = |first, count, instances| DrawRange::Indexed {
        first,
        count,
        base_vertex: 0,
        first_instance: 0,
        instances,
    };
    let draws = || {
        let mut draws = vec![
            (&vl, &zeros, 24, None, vertices(0, 0, 1)),
            (&vl, &zeros, 24, None, vertices(0, 3, 0)),
            (&vl, &zeros, 0, None, vertices(9, 3, 0)),
            (&vl, &zeros, 0, None, vertices(9, 0, 1)),
            (&vl, &zeros, 0, None, vertices(u32::MAX, 3, 0)),
            (&vl, &covering, 0, Some((&ib, 0)), indexed(u32::MAX, 3, 0)),
            (&vl, &covering, 0, Some((&ib, 0)), indexed(0, 1, 1)),
            (&vl, &zeros, 24, Some((&ib, 0)), indexed(0, 3, 1)),
            (&vl, &covering, 0, Some((&ib, 12)), indexed(0, 0, 1)),
            (&vl, &covering, 0, Some((&ib, 12)), indexed(0, 3, 0)),
            (&vl, &covering, 0, Some((&ib, 4)), indexed(0, 3, 0)),
            (&vl, &covering, 0, Some((&ib, 0)), indexed(9, 0, 1)),
            (&vl, &covering, 0, Some((&ib, 0)), indexed(9, 3, 0)),
            (&vl, &covering, 0, Some((&largest, 0)), indexed(1, 3, 0)),
            (&by_instance, &zeros, 24, None, vertices(0, 0, 1)),
            (&by_instance, &zeros, 24, Some((&ib, 0)), indexed(0, 0, 1)),
            (&by_instance, &zeros, 24, None, vertices(0, 3, 0)),
        ];
        if let Some(args) = &ab {
            draws.push((
                &vl,
                &covering,
                0,
                Some((&ib, 12)),
                DrawRange::IndexedIndirect { args, offset: 0 },
            ));
        }
        draws
    };
    for (after, placed) in [(false, 0), (false, 1), (true, 0), (true, 1)] {
        b.begin_pass(&color_pass::<B>(&v, LoadOp::Clear([0; 4])));
        let last = after.then_some((&vl, &covering, 0, None, vertices(0, 3, 1)));
        for (layout, buffer, offset, index, range) in draws().into_iter().chain(last) {
            let streams = [0, 1].map(|n| {
                let (buffer, offset) = match n == placed {
                    true => (buffer, offset),
                    false => (&zeros, 0),
                };
                Some(VertexBinding { buffer, offset })
            });
            b.draw(&DrawCall {
                index: index.map(|(buffer, offset)| IndexBinding {
                    buffer,
                    offset,
                    format: IndexFormat::U32,
                }),
                ..call(
                    &p,
                    &bl,
                    &ds,
                    &rs,
                    layout,
                    &streams,
                    &vp,
                    Topology::TriangleList,
                    range,
                )
            });
        }
        b.end_pass();
        let got = read_texture(&mut b, region(&t, 0, 0, 0, 0), extent(N, N, 1), 4);
        let want = if after { ROUNDED_BYTES } else { [0; 4] };
        assert_eq!(
            got,
            want.repeat((N * N) as usize),
            "a draw after: {after}, stream {placed}"
        );
    }
    ok(&mut b);
}

/// A draw without indices covers the target whatever its index binding names: a buffer at its end, past it, off its
/// format's alignment, not made to hold indices, of a format the back end may lack, or destroyed.
pub fn a_draw_without_indices_ignores_its_index_binding<B: Gpu>(mut b: B) {
    const N: u32 = 4;
    let covering = vertex_buffer(&mut b, &[-1.0, -1.0, 3.0, -1.0, -1.0, 3.0]);
    let has = b.caps().features;
    let usage = BufferUsage::INDEX | BufferUsage::COPY_DST;
    let [ib, gone] = [(); 2].map(|()| buffer(&mut b, 12, usage));
    b.destroy(Object::Buffer(gone.clone()));
    let args = has.contains(Features::INDIRECT).then(|| {
        let args = buffer(&mut b, 16, BufferUsage::INDIRECT | BufferUsage::COPY_DST);
        let words = [3u32, 1, 0, 0].map(u32::to_le_bytes).concat();
        b.write_buffer(&args, 0, &words, WriteMode::Discard);
        args
    });
    let p = program(&mut b, CONSTANT, "vs", "fs");
    let bl = blend(&mut b, opaque());
    let ds = depth_test(&mut b, None, false);
    let rs = raster(&mut b, CullMode::None);
    let vl = positions(&mut b);
    let vp = viewport(N, N);
    let (t, v) = rgba8_target(&mut b, N);
    let streams = [Some(VertexBinding {
        buffer: &covering,
        offset: 0,
    })];
    let bindings = [
        (&ib, 12, IndexFormat::U32),
        (&ib, 16, IndexFormat::U32),
        (&ib, 1, IndexFormat::U16),
        (&ib, 0, IndexFormat::U8),
        (&covering, 0, IndexFormat::U32),
        (&gone, 0, IndexFormat::U16),
    ];
    for (n, (buffer, offset, format)) in bindings.into_iter().enumerate() {
        for topology in [Topology::TriangleList, Topology::TriangleStrip] {
            let direct = vertices::<B>(0, 3);
            let indirect = args
                .iter()
                .map(|args| DrawRange::Indirect { args, offset: 0 });
            for (r, range) in [direct].into_iter().chain(indirect).enumerate() {
                b.begin_pass(&color_pass::<B>(&v, LoadOp::Clear([0; 4])));
                b.draw(&DrawCall {
                    index: Some(IndexBinding {
                        buffer,
                        offset,
                        format,
                    }),
                    restart: topology == Topology::TriangleStrip,
                    ..call(&p, &bl, &ds, &rs, &vl, &streams, &vp, topology, range)
                });
                b.end_pass();
                let got = read_texture(&mut b, region(&t, 0, 0, 0, 0), extent(N, N, 1), 4);
                let want = ROUNDED_BYTES.repeat((N * N) as usize);
                assert_eq!(got, want, "binding {n}, {topology:?}, range {r}");
                ok(&mut b);
            }
        }
    }
}

/// Fragment programs write storage buffers, where the back end declares
/// [`Features::FRAGMENT_STORAGE_WRITE`]: each pixel's fragment writes a value made from its position
/// into its own element, read back exactly.
pub fn fragments_write_storage_buffers<B: Gpu>(mut b: B) {
    if !b.caps().features.contains(Features::FRAGMENT_STORAGE_WRITE) {
        return;
    }
    const N: u32 = 4;
    const STORAGE: &str = "
    @group(0) @binding(160) var<storage, read_write> out: array<u32>;
    @vertex fn vs(@location(0) p: vec2<f32>) -> @builtin(position) vec4<f32> {
        return vec4<f32>(p, 0.5, 1.0);
    }
    @fragment fn fs(@builtin(position) p: vec4<f32>) -> @location(0) vec4<f32> {
        let x = u32(p.x);
        let y = u32(p.y);
        out[y * 4u + x] = x * 16u + y + 1u;
        return vec4<f32>(1.0);
    }
    ";
    let (_t, v) = rgba8_target(&mut b, N);
    let vb = vertex_buffer(&mut b, &QUAD);
    let out = buffer(
        &mut b,
        u64::from(N * N * 4),
        BufferUsage::STORAGE | BufferUsage::COPY_SRC | BufferUsage::COPY_DST,
    );
    b.write_buffer(&out, 0, &vec![0; (N * N * 4) as usize], WriteMode::Discard);
    let set = b
        .create_binding_set(&[BindingEntry {
            binding: 160,
            stages: StageSet::FRAGMENT,
            resource: BindingResource::StorageBuffer {
                range: BufferRange {
                    buffer: &out,
                    offset: 0,
                    size: u64::from(N * N * 4),
                },
                writable: true,
            },
        }])
        .expect("create_binding_set");
    let p = program(&mut b, STORAGE, "vs", "fs");
    let bl = blend(&mut b, opaque());
    let ds = depth_test(&mut b, None, false);
    let rs = raster(&mut b, CullMode::None);
    let vl = positions(&mut b);
    let vp = viewport(N, N);
    let streams = [Some(VertexBinding {
        buffer: &vb,
        offset: 0,
    })];
    b.begin_pass(&color_pass::<B>(&v, LoadOp::Clear([0; 4])));
    b.draw(&DrawCall {
        bindings: [Some(&set), None, None, None],
        ..call(
            &p,
            &bl,
            &ds,
            &rs,
            &vl,
            &streams,
            &vp,
            Topology::TriangleStrip,
            vertices(0, 4),
        )
    });
    b.end_pass();
    let got = read_buffer(&mut b, &out, 0, u64::from(N * N * 4));
    let expected: Vec<u8> = (0..N * N)
        .flat_map(|i| ((i % N) * 16 + i / N + 1).to_le_bytes())
        .collect();
    assert_eq!(got, expected);
    ok(&mut b);
}

const COVER: &str = "
@vertex fn vs(@location(0) p: vec2<f32>) -> @builtin(position) vec4<f32> {
    return vec4<f32>(p, 0.5, 1.0);
}
@fragment fn white() -> @location(0) vec4<f32> {
    return vec4<f32>(1.0);
}
";

const PER_SAMPLE: &str = "
@vertex fn vs(@location(0) p: vec2<f32>) -> @builtin(position) vec4<f32> {
    return vec4<f32>(p, 0.5, 1.0);
}
@fragment fn index(@builtin(sample_index) i: u32) -> @location(0) vec4<f32> {
    return vec4<f32>(f32(i) / 3.0, 0.0, 0.0, 1.0);
}
";

/// Writes the red of samples 0 to 3 of a four-sample texture into red, green, blue and alpha.
const SAMPLES_OF: &str = "
@group(0) @binding(32) var samples: texture_multisampled_2d<f32>;
@vertex fn vs(@location(0) p: vec2<f32>) -> @builtin(position) vec4<f32> {
    return vec4<f32>(p, 0.5, 1.0);
}
@fragment fn fs(@builtin(position) p: vec4<f32>) -> @location(0) vec4<f32> {
    let c = vec2<i32>(p.xy);
    return vec4<f32>(
        textureLoad(samples, c, 0).r,
        textureLoad(samples, c, 1).r,
        textureLoad(samples, c, 2).r,
        textureLoad(samples, c, 3).r,
    );
}
";

/// A four-sample `rgba8unorm` target of n by n that programs may read, or none where the back end has no such texture.
fn four_sample_target<B: Gpu>(b: &mut B, n: u32) -> Option<(B::Texture, B::TextureView)> {
    four_sample_target_of(b, n, TextureUsage::RENDER | TextureUsage::SAMPLE)
}

/// A four-sample `rgba8unorm` target of n by n made for `usage`, or none where the back end has no such texture.
fn four_sample_target_of<B: Gpu>(
    b: &mut B,
    n: u32,
    usage: TextureUsage,
) -> Option<(B::Texture, B::TextureView)> {
    if !b.caps().formats.takes_samples(Format::Rgba8Unorm, 4) {
        return None;
    }
    let t = b
        .create_texture(&TextureDesc {
            dimension: TextureDimension::D2,
            format: Format::Rgba8Unorm,
            width: n,
            height: n,
            depth_or_layers: 1,
            mip_levels: 1,
            samples: 4,
            usage,
            cube: false,
            reinterpret: false,
        })
        .expect("create_texture");
    let v = view(b, &t, Format::Rgba8Unorm);
    Some((t, v))
}

/// Reads sample 0 to 3 of each texel of a four-sample target through [`SAMPLES_OF`] into a
/// single-sampled one, and gives its bytes.
fn samples_of<B: Gpu>(b: &mut B, ms: &B::TextureView, n: u32) -> Vec<u8> {
    let (t, v) = rgba8_target(b, n);
    let vb = vertex_buffer(b, &QUAD);
    let p = program(b, SAMPLES_OF, "vs", "fs");
    let bl = blend(b, opaque());
    let ds = depth_test(b, None, false);
    let rs = b
        .create_raster(&raster_desc(any_provoking(b)))
        .expect("create_raster");
    let vl = positions(b);
    let vp = viewport(n, n);
    let streams = [Some(VertexBinding {
        buffer: &vb,
        offset: 0,
    })];
    let set = b
        .create_binding_set(&[BindingEntry {
            binding: 32,
            stages: StageSet::FRAGMENT,
            resource: BindingResource::Texture(ms),
        }])
        .expect("create_binding_set");
    b.begin_pass(&color_pass::<B>(&v, LoadOp::Clear([0; 4])));
    b.draw(&DrawCall {
        bindings: [Some(&set), None, None, None],
        ..call(
            &p,
            &bl,
            &ds,
            &rs,
            &vl,
            &streams,
            &vp,
            Topology::TriangleStrip,
            vertices(0, 4),
        )
    });
    b.end_pass();
    read_texture(b, region(&t, 0, 0, 0, 0), extent(n, n, 1), 4)
}

/// Draws white into the four-sample 4 by 4 `rgba8unorm` target `ms`, cleared to zero: all of row 3,
/// and rows 0 to 2 from the left edge to 1.25, 1.5 and 1.75 pixels, so pixel 1 of those rows has one,
/// two and three of its samples covered. The pass resolves into `resolve` where given.
fn cover_rows<B: Gpu>(b: &mut B, ms: &B::TextureView, resolve: Option<&B::TextureView>) {
    // Rows 0 to 3, each from x = 0 to its right edge, in pixels.
    let edges = [1.25f32, 1.5, 1.75, 4.0];
    let mut quads = Vec::new();
    for (row, edge) in edges.iter().enumerate() {
        let x = |px: f32| px / 2.0 - 1.0;
        let y = |py: f32| 1.0 - py / 2.0;
        let (top, bottom) = (y(row as f32), y(row as f32 + 1.0));
        quads.extend_from_slice(&[
            x(0.0),
            top,
            x(*edge),
            top,
            x(0.0),
            bottom,
            x(*edge),
            top,
            x(*edge),
            bottom,
            x(0.0),
            bottom,
        ]);
    }
    let vb = vertex_buffer(b, &quads);
    let p = program(b, COVER, "vs", "white");
    let bl = blend(b, opaque());
    let ds = depth_test(b, None, false);
    let rs = b
        .create_raster(&raster_desc(any_provoking(b)))
        .expect("create_raster");
    let vl = positions(b);
    let vp = viewport(4, 4);
    let streams = [Some(VertexBinding {
        buffer: &vb,
        offset: 0,
    })];
    let mut pass = color_pass::<B>(ms, LoadOp::Clear([0; 4]));
    if let Some(c) = &mut pass.colors[0] {
        c.resolve = resolve;
    }
    b.begin_pass(&pass);
    b.draw(&call(
        &p,
        &bl,
        &ds,
        &rs,
        &vl,
        &streams,
        &vp,
        Topology::TriangleList,
        vertices(0, 24),
    ));
    b.end_pass();
}

/// Four samples at the standard positions WebGPU, Direct3D and Vulkan share ((0.375, 0.125),
/// (0.875, 0.375), (0.125, 0.625), (0.625, 0.875) in the pixel): rectangles whose right edges cross
/// pixel 1 of rows 0 to 2 at 1.25, 1.5 and 1.75 cover one, two and three of its samples, so its
/// resolved value is 1/4, 1/2 and 3/4 of white, one step of tolerance; resolved at the pass's end and
/// by `resolve`, alike. Where the back end reads samples in programs, each sample's own coverage is
/// checked too: pixel 1 of row 0 covers sample 2 alone.
pub fn multisampled_targets_cover_their_samples_and_resolve<B: Gpu>(mut b: B) {
    const N: u32 = 4;
    let Some((ms, msv)) = four_sample_target(&mut b, N) else {
        return;
    };
    let (resolved, resolved_view) = rgba8_target(&mut b, N);
    let (again, _) = rgba8_target(&mut b, N);
    cover_rows(&mut b, &msv, Some(&resolved_view));
    let at = |t| region(t, 0, 0, 0, 0);
    b.resolve(&at(&ms), &at(&again), Format::Rgba8Unorm);
    let mut expected = Vec::new();
    for row in 0..N as usize {
        for x in 0..N {
            let v = match (row, x) {
                (_, 0) | (3, _) => 255,
                (_, 1) => [64, 128, 191][row],
                _ => 0,
            };
            expected.extend_from_slice(&[v; 4]);
        }
    }
    for t in [&resolved, &again] {
        let got = read_texture(&mut b, at(t), extent(N, N, 1), 4);
        assert_close(&got, &expected, 1, 4, N as usize);
    }
    if b.caps().features.contains(Features::MULTISAMPLE_READ) {
        let got = samples_of(&mut b, &msv, N);
        let mut expected = Vec::new();
        for row in 0..N as usize {
            for x in 0..N {
                expected.extend_from_slice(&match (row, x) {
                    (_, 0) | (3, _) => [255; 4],
                    (0, 1) => [0, 0, 255, 0],
                    (1, 1) => [255, 0, 255, 0],
                    (2, 1) => [255, 0, 255, 255],
                    _ => [0; 4],
                });
            }
        }
        assert_close(&got, &expected, 0, 4, N as usize);
    }
    ok(&mut b);
}

/// `resolve` averages in the format it names: the stored `rgba8unorm` on the stored values, its sRGB
/// twin in linear light (pixel 1's colour of a quarter, half and three quarters of white gives 137,
/// 188 and 225; alpha is linear in both). The bytes follow the format named, not the destination's,
/// so an `rgba8unorm` and an `rgba8unorm-srgb` destination hold the same. Where a back end averages
/// the stored values instead it counts `ResolveInStoredFormat`, and the stored averages are what it
/// must give. The source is made to be drawn into alone: a resolve is no use of its own.
pub fn resolves_average_in_the_format_named<B: Gpu>(mut b: B) {
    const N: u32 = 4;
    let Some((ms, msv)) = four_sample_target_of(&mut b, N, TextureUsage::RENDER) else {
        return;
    };
    let uses = FormatUse::RENDER | FormatUse::COPY_OUT | FormatUse::RESOLVE;
    needs(&b, Format::Rgba8Unorm, uses);
    needs(&b, Format::Rgba8UnormSrgb, uses);
    cover_rows(&mut b, &msv, None);
    let (linear, _) = rgba8_target(&mut b, N);
    let usage = TextureUsage::RENDER | TextureUsage::COPY_SRC;
    let srgb = texture(&mut b, Format::Rgba8UnormSrgb, (N, N), 1, 1, usage);
    let at = |t| region(t, 0, 0, 0, 0);
    for format in [Format::Rgba8Unorm, Format::Rgba8UnormSrgb] {
        for t in [&linear, &srgb] {
            let losses = b.slow_paths().counts[SlowPath::ResolveInStoredFormat as usize];
            b.resolve(&at(&ms), &at(t), format);
            let stored = format == Format::Rgba8Unorm
                || b.slow_paths().counts[SlowPath::ResolveInStoredFormat as usize] > losses;
            let mut expected = Vec::new();
            for row in 0..N as usize {
                for x in 0..N {
                    let (colour, alpha) = match (row, x) {
                        (_, 0) | (3, _) => (255, 255),
                        (_, 1) if stored => ([64, 128, 191][row], [64, 128, 191][row]),
                        (_, 1) => ([137, 188, 225][row], [64, 128, 191][row]),
                        _ => (0, 0),
                    };
                    expected.extend_from_slice(&[colour, colour, colour, alpha]);
                }
            }
            let got = read_texture(&mut b, at(t), extent(N, N, 1), 4);
            assert_close(&got, &expected, 1, 4, N as usize);
        }
    }
    ok(&mut b);
}

/// A whole copy of a four-sample `rgba16float` texture into another keeps each channel's half: its
/// samples cleared to (0.25, 0.5, -2, 1.5), copied, and the copy resolved, every texel reads the
/// half words 0x3400, 0x3800, 0xc000 and 0x3e00 (each value a half exactly, so the average is it).
pub fn a_multisampled_half_float_copy_keeps_each_channel<B: Gpu>(mut b: B) {
    const N: u32 = 4;
    let format = Format::Rgba16Float;
    let uses = FormatUse::RENDER | FormatUse::RESOLVE | FormatUse::COPY_OUT;
    if !b.caps().formats.takes_samples(format, 4)
        || !b.caps().formats.uses[format as usize].contains(uses)
    {
        return;
    }
    let ms = |b: &mut B| {
        b.create_texture(&TextureDesc {
            dimension: TextureDimension::D2,
            format,
            width: N,
            height: N,
            depth_or_layers: 1,
            mip_levels: 1,
            samples: 4,
            usage: TextureUsage::RENDER | TextureUsage::COPY_SRC | TextureUsage::COPY_DST,
            cube: false,
            reinterpret: false,
        })
        .expect("create_texture")
    };
    let (src, dst) = (ms(&mut b), ms(&mut b));
    let src_view = view(&mut b, &src, format);
    let clear = [0.25f32, 0.5, -2.0, 1.5].map(f32::to_bits);
    b.begin_pass(&color_pass::<B>(&src_view, LoadOp::Clear(clear)));
    b.end_pass();
    let at = |t| region(t, 0, 0, 0, 0);
    b.copy_texture(&at(&src), &at(&dst), extent(N, N, 1));
    let usage = TextureUsage::RENDER | TextureUsage::COPY_SRC;
    let single = texture(&mut b, format, (N, N), 1, 1, usage);
    b.resolve(&at(&dst), &at(&single), format);
    let texel: Vec<u8> = [0x3400u16, 0x3800, 0xc000, 0x3e00]
        .iter()
        .flat_map(|h| h.to_le_bytes())
        .collect();
    let expected = texel.repeat((N * N) as usize);
    assert_eq!(
        read_texture(&mut b, at(&single), extent(N, N, 1), 8),
        expected
    );
    ok(&mut b);
}

/// A program reading the sample index runs once per sample and writes that sample alone: each
/// sample i of every texel holds i / 3, read back by a program loading each sample.
pub fn programs_run_per_sample_and_read_samples<B: Gpu>(mut b: B) {
    let features = b.caps().features;
    if !features.contains(Features::SAMPLE_SHADING | Features::MULTISAMPLE_READ) {
        return;
    }
    const N: u32 = 2;
    let Some((_ms, msv)) = four_sample_target(&mut b, N) else {
        return;
    };
    let vb = vertex_buffer(&mut b, &QUAD);
    let p = program(&mut b, PER_SAMPLE, "vs", "index");
    let bl = blend(&mut b, opaque());
    let ds = depth_test(&mut b, None, false);
    let rs = b
        .create_raster(&raster_desc(any_provoking(&b)))
        .expect("create_raster");
    let vl = positions(&mut b);
    let vp = viewport(N, N);
    let streams = [Some(VertexBinding {
        buffer: &vb,
        offset: 0,
    })];
    b.begin_pass(&color_pass::<B>(&msv, LoadOp::Clear([0; 4])));
    b.draw(&call(
        &p,
        &bl,
        &ds,
        &rs,
        &vl,
        &streams,
        &vp,
        Topology::TriangleStrip,
        vertices(0, 4),
    ));
    b.end_pass();
    let got = samples_of(&mut b, &msv, N);
    assert_close(&got, &[0, 85, 170, 255].repeat(4), 0, 4, N as usize);
    ok(&mut b);
}

/// Occlusion queries of "any" kind answer non-zero where a sample passed and zero where none did (a
/// quad drawn, a quad clipped away, no draw), read back by `read_queries` and written to a buffer at
/// an offset by `resolve_queries`, alike.
pub fn occlusion_queries_answer_whether_samples_passed<B: Gpu>(mut b: B) {
    const N: u32 = 4;
    let (_t, v) = rgba8_target(&mut b, N);
    // On screen, then wholly right of it.
    let vb = vertex_buffer(
        &mut b,
        &[
            -1.0, -1.0, -1.0, 1.0, 1.0, -1.0, 1.0, 1.0, //
            2.0, -1.0, 2.0, 1.0, 3.0, -1.0, 3.0, 1.0,
        ],
    );
    let p = program(&mut b, CONSTANT, "vs", "fs");
    let bl = blend(&mut b, opaque());
    let ds = depth_test(&mut b, None, false);
    let rs = b
        .create_raster(&raster_desc(any_provoking(&b)))
        .expect("create_raster");
    let vl = positions(&mut b);
    let vp = viewport(N, N);
    let streams = [Some(VertexBinding {
        buffer: &vb,
        offset: 0,
    })];
    let set = b
        .create_query_set(QueryKind::OcclusionAny, 3)
        .expect("create_query_set");
    let mut pass = color_pass::<B>(&v, LoadOp::Clear([0; 4]));
    pass.occlusion = Some(&set);
    b.begin_pass(&pass);
    for (query, first) in [(0, Some(0)), (1, Some(4)), (2, None)] {
        b.begin_query(query);
        if let Some(first) = first {
            b.draw(&call(
                &p,
                &bl,
                &ds,
                &rs,
                &vl,
                &streams,
                &vp,
                Topology::TriangleStrip,
                vertices(first, 4),
            ));
        }
        b.end_query();
    }
    b.end_pass();
    let answers = |bytes: &[u8]| -> Vec<bool> {
        bytes
            .as_chunks::<8>()
            .0
            .iter()
            .map(|c| u64::from_le_bytes(*c) != 0)
            .collect()
    };
    let rb = b.read_queries(&set, 0, 3).expect("read_queries");
    b.submit();
    b.wait_read(&rb);
    let mut out = [0u8; 24];
    b.finish_read(rb, &mut out);
    assert_eq!(answers(&out), [true, false, false], "read_queries");
    let dst = buffer(&mut b, 40, BufferUsage::COPY_DST | BufferUsage::COPY_SRC);
    b.write_buffer(&dst, 0, &[0xab; 40], WriteMode::Discard);
    b.resolve_queries(&set, 0, 3, &dst, 8)
        .expect("resolve_queries");
    let got = read_buffer(&mut b, &dst, 0, 40);
    assert_eq!(
        answers(&got[8..32]),
        [true, false, false],
        "resolve_queries"
    );
    assert_eq!(&got[..8], [0xab; 8]);
    assert_eq!(&got[32..], [0xab; 8]);
    ok(&mut b);
}

/// A draw writes every colour target up to the limit: as many 1 by 1 `rgba8unorm` targets as
/// `Limits::color_targets` and `Limits::color_bytes_per_sample` allow, target `i` written red
/// `16 (i + 1)` and alpha 255 by one draw, each read back as written; and as many where every other slot holds none, from the
/// first slot and from the second.
pub fn a_draw_writes_every_colour_target_up_to_the_limit<B: Gpu>(mut b: B) {
    let f = Format::Rgba8Unorm;
    needs(&b, f, FormatUse::RENDER | FormatUse::COPY_OUT);
    let limits = b.caps().limits;
    let n = (limits.color_targets.min(limits.color_bytes_per_sample / 4) as usize)
        .min(MAX_COLOR_TARGETS);
    let red = |i: usize| 16 * (i as u8 + 1);
    let fields: String = (0..n)
        .map(|i| format!("@location({i}) c{i}: vec4<f32>, "))
        .collect();
    let values: Vec<String> = (0..n)
        .map(|i| format!("vec4<f32>({:?}, 0.0, 0.0, 1.0)", f32::from(red(i)) / 255.0))
        .collect();
    let source = format!(
        "struct Out {{ {fields} }}
@vertex fn vs(@location(0) p: vec2<f32>) -> @builtin(position) vec4<f32> {{
    return vec4<f32>(p, 0.5, 1.0);
}}
@fragment fn fs() -> Out {{
    return Out({});
}}
",
        values.join(", ")
    );
    let quad = vertex_buffer(&mut b, &QUAD);
    let p = program(&mut b, &source, "vs", "fs");
    let bl = blend(&mut b, opaque());
    let ds = depth_test(&mut b, None, false);
    let rs = raster(&mut b, CullMode::None);
    let vl = positions(&mut b);
    let vp = viewport(1, 1);
    let streams = [Some(VertexBinding {
        buffer: &quad,
        offset: 0,
    })];
    let mut targets = |_| {
        let t = texture(
            &mut b,
            f,
            (1, 1),
            1,
            1,
            TextureUsage::RENDER | TextureUsage::COPY_SRC,
        );
        let v = view(&mut b, &t, f);
        (t, v)
    };
    let slots: [Vec<usize>; 3] = [
        (0..n).collect(),
        (0..n).step_by(2).collect(),
        (1..n).step_by(2).collect(),
    ];
    let slots = slots.map(|slots| {
        slots
            .into_iter()
            .map(|i| (i, targets(i)))
            .collect::<Vec<_>>()
    });
    for targets in &slots {
        let mut pass = PassDesc {
            colors: Default::default(),
            depth: None,
            empty: None,
            occlusion: None,
        };
        for (i, (_, v)) in targets {
            pass.colors[*i] = Some(ColorAttachment {
                view: v,
                depth_slice: 0,
                resolve: None,
                load: LoadOp::Clear([0; 4]),
                store: StoreOp::Store,
            });
        }
        pass_of(
            &mut b,
            &pass,
            &[call(
                &p,
                &bl,
                &ds,
                &rs,
                &vl,
                &streams,
                &vp,
                Topology::TriangleStrip,
                vertices(0, 4),
            )],
        );
        for (i, (t, _)) in targets {
            let got = read_texture(&mut b, region(t, 0, 0, 0, 0), extent(1, 1, 1), 4);
            assert_eq!(got, [red(*i), 0, 0, 255], "target {i} of {}", targets.len());
        }
    }
    ok(&mut b);
}

/// A query used again before the read back of its first result is finished keeps both results
/// apart: query 0 of a pass drawing a quad on screen is read by `read_queries`, then query 0 of a
/// second pass drawing nothing is read again; the first read back answers non-zero, the second
/// zero.
pub fn a_query_used_again_before_its_read_back_finishes_keeps_each_result<B: Gpu>(mut b: B) {
    const N: u32 = 4;
    let (_t, v) = rgba8_target(&mut b, N);
    let vb = vertex_buffer(&mut b, &QUAD);
    let p = program(&mut b, CONSTANT, "vs", "fs");
    let bl = blend(&mut b, opaque());
    let ds = depth_test(&mut b, None, false);
    let rs = b
        .create_raster(&raster_desc(any_provoking(&b)))
        .expect("create_raster");
    let vl = positions(&mut b);
    let vp = viewport(N, N);
    let streams = [Some(VertexBinding {
        buffer: &vb,
        offset: 0,
    })];
    let set = b
        .create_query_set(QueryKind::OcclusionAny, 1)
        .expect("create_query_set");
    let mut pass = color_pass::<B>(&v, LoadOp::Clear([0; 4]));
    pass.occlusion = Some(&set);
    let mut reads = Vec::new();
    for drawn in [true, false] {
        b.begin_pass(&pass);
        b.begin_query(0);
        if drawn {
            b.draw(&call(
                &p,
                &bl,
                &ds,
                &rs,
                &vl,
                &streams,
                &vp,
                Topology::TriangleStrip,
                vertices(0, 4),
            ));
        }
        b.end_query();
        b.end_pass();
        reads.push(b.read_queries(&set, 0, 1).expect("read_queries"));
    }
    b.submit();
    let answers: Vec<bool> = reads
        .into_iter()
        .map(|rb| {
            b.wait_read(&rb);
            let mut out = [0u8; 8];
            b.finish_read(rb, &mut out);
            u64::from_le_bytes(out) != 0
        })
        .collect();
    assert_eq!(answers, [true, false]);
    ok(&mut b);
}

/// The occlusion counter's count on the back end: a quad over 37 by 21 pixels of a 40 by 24 target
/// (sizes no workgroup divides), with one sample and four, through `end` and through `end_into` (a
/// back end that computes sums it on the GPU and copies it; the default reads back). With indirect
/// draws, a query of the quad drawn directly, a flush, and the quad drawn indirectly (whose count of
/// primitives is not known, so it is read back) writes both counts through `end_into`: where the
/// first was summed on the GPU, the GPU's part and the part read back together.
pub fn the_occlusion_counter_counts_every_sample_that_passes<B: Gpu>(mut b: B) {
    const COUNTED: &str = "
    @vertex fn vs(@location(0) p: vec2<f32>) -> @builtin(position) vec4<f32> {
        return vec4<f32>(p, 0.5, 1.0);
    }
    @fragment fn fs() -> @location(0) vec4<f32> {
        return vec4<f32>(0.5);
    }
    @fragment fn counting() -> @location(0) vec4<f32> {
        return vec4<f32>(1.0);
    }
    ";
    let format = Format::Rgba8Unorm;
    needs(&b, format, FormatUse::RENDER);
    let p = program(&mut b, COUNTED, "vs", "fs");
    let counting = program(&mut b, COUNTED, "vs", "counting");
    let vb = vertex_buffer(&mut b, &QUAD);
    let bl = blend(&mut b, opaque());
    let ds = depth_test(&mut b, None, false);
    let rs = raster(&mut b, CullMode::None);
    let vl = positions(&mut b);
    let heap = buffer(&mut b, 24, BufferUsage::COPY_SRC | BufferUsage::COPY_DST);
    let streams = [Some(VertexBinding {
        buffer: &vb,
        offset: 0,
    })];
    let vp = [Viewport {
        width: 37f32.to_bits(),
        height: 21f32.to_bits(),
        ..viewport(40, 24)[0]
    }];
    for samples in [1, 4] {
        let texture = b
            .create_texture(&TextureDesc {
                dimension: TextureDimension::D2,
                format,
                width: 40,
                height: 24,
                depth_or_layers: 1,
                mip_levels: 1,
                samples,
                usage: TextureUsage::RENDER,
                cube: false,
                reinterpret: false,
            })
            .expect("create_texture");
        let v = view(&mut b, &texture, format);
        let mut colors: [Option<ColorTarget<B>>; MAX_COLOR_TARGETS] = Default::default();
        colors[0] = Some(ColorTarget {
            target: Target {
                view: v,
                texture,
                format,
                mip: 0,
                layer: 0,
                depth_slice: 0,
                width: 40,
                height: 24,
                samples,
            },
            resolve: None,
        });
        let mut passes = PassTracker::default();
        let mut counter = OcclusionCounter::default();
        passes
            .set_targets(
                &mut b,
                PassTargets {
                    colors,
                    depth: None,
                    empty: None,
                },
            )
            .expect("set_targets");
        for into in [false, true] {
            counter.begin(&mut b, &mut passes).expect("begin");
            let c = call(
                &p,
                &bl,
                &ds,
                &rs,
                &vl,
                &streams,
                &vp,
                Topology::TriangleStrip,
                vertices(0, 4),
            );
            let facts = CountedDraw {
                counting: &counting,
                alpha_to_coverage: false,
                writes_depth_stencil: false,
                instances_step_by_one: true,
            };
            counter.draw(&mut b, &mut passes, &c, &facts).expect("draw");
            passes.before_draw(&mut b, &[]).expect("before_draw");
            b.draw(&c);
            let count = match into {
                false => counter.end(&mut b, &mut passes).expect("end"),
                true => {
                    counter
                        .end_into(&mut b, &mut passes, &heap, 8)
                        .expect("end_into");
                    passes.close(&mut b).expect("close");
                    let bytes = read_buffer(&mut b, &heap, 8, 8);
                    u64::from_le_bytes(bytes.try_into().unwrap())
                }
            };
            assert_eq!(
                count,
                37 * 21 * u64::from(samples),
                "{samples} samples, into {into}"
            );
        }
        if b.caps().features.contains(Features::INDIRECT) {
            let args = buffer(
                &mut b,
                72,
                BufferUsage::INDIRECT | BufferUsage::COPY_SRC | BufferUsage::COPY_DST,
            );
            // Of no vertex, then the quad; of no index, then the quad by the indices after the first.
            let each = words(&[0, 1, 0, 0, 4, 1, 0, 0, 0, 1, 0, 0, 0, 4, 1, 1, 0, 0]);
            b.write_buffer(&args, 0, &each, WriteMode::Discard);
            let indices = buffer(&mut b, 20, BufferUsage::INDEX | BufferUsage::COPY_DST);
            b.write_buffer(&indices, 0, &words(&[3, 0, 1, 2, 3]), WriteMode::Discard);
            counter.begin(&mut b, &mut passes).expect("begin");
            for range in [
                vertices(0, 4),
                DrawRange::Indirect {
                    args: &args,
                    offset: 16,
                },
                DrawRange::IndexedIndirect {
                    args: &args,
                    offset: 52,
                },
            ] {
                let c = DrawCall {
                    index: Some(IndexBinding {
                        buffer: &indices,
                        offset: 0,
                        format: IndexFormat::U32,
                    }),
                    ..call(
                        &p,
                        &bl,
                        &ds,
                        &rs,
                        &vl,
                        &streams,
                        &vp,
                        Topology::TriangleStrip,
                        range,
                    )
                };
                let facts = CountedDraw {
                    counting: &counting,
                    alpha_to_coverage: false,
                    writes_depth_stencil: false,
                    instances_step_by_one: true,
                };
                counter.draw(&mut b, &mut passes, &c, &facts).expect("draw");
                passes.before_draw(&mut b, &[]).expect("before_draw");
                b.draw(&c);
                counter.flush(&mut b, &mut passes).expect("flush");
            }
            counter
                .end_into(&mut b, &mut passes, &heap, 8)
                .expect("end_into");
            passes.close(&mut b).expect("close");
            let bytes = read_buffer(&mut b, &heap, 8, 8);
            assert_eq!(
                u64::from_le_bytes(bytes.try_into().unwrap()),
                3 * 37 * 21 * u64::from(samples),
                "{samples} samples, direct and indirect"
            );
        }
        // Draws counted apart add up; and a query with no draws after them, which may have been summed on the GPU, is of
        // none.
        for (parts, into) in [(3, false), (0, false), (2, true), (0, true)] {
            counter.begin(&mut b, &mut passes).expect("begin");
            for _ in 0..parts {
                let topology = Topology::TriangleStrip;
                let range = vertices(0, 4);
                let c = call(&p, &bl, &ds, &rs, &vl, &streams, &vp, topology, range);
                let facts = CountedDraw {
                    counting: &counting,
                    alpha_to_coverage: false,
                    writes_depth_stencil: false,
                    instances_step_by_one: true,
                };
                counter.draw(&mut b, &mut passes, &c, &facts).expect("draw");
                counter.flush(&mut b, &mut passes).expect("flush");
            }
            let count = match into {
                false => counter.end(&mut b, &mut passes).expect("end"),
                true => {
                    let ended = counter.end_into(&mut b, &mut passes, &heap, 8);
                    ended.expect("end_into");
                    passes.close(&mut b).expect("close");
                    let bytes = read_buffer(&mut b, &heap, 8, 8);
                    u64::from_le_bytes(bytes.try_into().unwrap())
                }
            };
            let want = parts * 37 * 21 * u64::from(samples);
            assert_eq!(count, want, "{samples} samples, {parts} parts, into {into}");
        }
        passes.close(&mut b).expect("close");
    }
    ok(&mut b);
}

/// The occlusion counter counts each query on a counting target of its own targets' size and sample
/// count, and each draw with its own alpha to coverage. One counter: a quad over 37 by 9 pixels of a
/// single-sampled 40 by 12 target, over 17 by 21 pixels of a single-sampled 20 by 24 one, then over
/// 37 by 21 pixels of a four-sample 40 by 24 one and of a single-sampled 40 by 24 one (each as wide
/// as one earlier target and as high as the other, so a counting target of the earlier ones, or a
/// single-sampled one of them to resolve into, holds too few of its pixels), then over 17 by 9 pixels
/// of a single-sampled 20 by 12 one, each counted alone (37 x 9, 17 x 21, 37 x 21 x 4 samples,
/// 37 x 21, and 17 x 9). Then, on the four-sample target, a draw whose counting program writes alpha
/// 0 with alpha to coverage, which covers no sample (Direct3D 11 and Vulkan: alpha 0 gives an empty
/// coverage mask), counts 0, the same draw without it counts every sample, and so do the two drawn in one query, in
/// either order; and one of alpha 1 on a single sample counts each pixel.
pub fn the_occlusion_counter_uses_a_target_of_each_size_and_coverage<B: Gpu>(mut b: B) {
    const COUNTED: &str = "
    @vertex fn vs(@location(0) p: vec2<f32>) -> @builtin(position) vec4<f32> {
        return vec4<f32>(p, 0.5, 1.0);
    }
    @fragment fn fs() -> @location(0) vec4<f32> {
        return vec4<f32>(0.5);
    }
    @fragment fn counting() -> @location(0) vec4<f32> {
        return vec4<f32>(1.0);
    }
    @fragment fn transparent() -> @location(0) vec4<f32> {
        return vec4<f32>(1.0, 1.0, 1.0, 0.0);
    }
    ";
    let format = Format::Rgba8Unorm;
    needs(&b, format, FormatUse::RENDER);
    let p = program(&mut b, COUNTED, "vs", "fs");
    let counting = program(&mut b, COUNTED, "vs", "counting");
    let transparent = program(&mut b, COUNTED, "vs", "transparent");
    let vb = vertex_buffer(&mut b, &QUAD);
    let bl = blend(&mut b, opaque());
    let covering = b
        .create_blend(&BlendDesc {
            targets: [opaque(); MAX_COLOR_TARGETS],
            same_for_all: true,
            alpha_to_coverage: true,
            logic_op: None,
        })
        .expect("create_blend");
    let ds = depth_test(&mut b, None, false);
    let rs = raster(&mut b, CullMode::None);
    let vl = positions(&mut b);
    let streams = [Some(VertexBinding {
        buffer: &vb,
        offset: 0,
    })];
    let mut passes = PassTracker::default();
    let mut counter = OcclusionCounter::default();
    // (target width, height, samples, counted width, height, counting program, alpha to coverage of each draw,
    // count)
    let (with, without): (&[bool], &[bool]) = (&[true], &[false]);
    let cases = [
        (40, 12, 1, 37, 9, &counting, without, 37 * 9),
        (20, 24, 1, 17, 21, &counting, without, 17 * 21),
        (40, 24, 4, 37, 21, &counting, without, 37 * 21 * 4),
        (40, 24, 1, 37, 21, &counting, without, 37 * 21),
        (20, 12, 1, 17, 9, &counting, without, 17 * 9),
        (40, 24, 4, 37, 21, &transparent, with, 0),
        (40, 24, 4, 37, 21, &transparent, without, 37 * 21 * 4),
        (40, 24, 4, 37, 21, &transparent, &[true, false], 37 * 21 * 4),
        (40, 24, 4, 37, 21, &transparent, &[false, true], 37 * 21 * 4),
        (40, 24, 1, 37, 21, &counting, with, 37 * 21),
    ];
    for (width, height, samples, w, h, program, draws, want) in cases {
        let texture = b
            .create_texture(&TextureDesc {
                dimension: TextureDimension::D2,
                format,
                width,
                height,
                depth_or_layers: 1,
                mip_levels: 1,
                samples,
                usage: TextureUsage::RENDER,
                cube: false,
                reinterpret: false,
            })
            .expect("create_texture");
        let v = view(&mut b, &texture, format);
        let mut colors: [Option<ColorTarget<B>>; MAX_COLOR_TARGETS] = Default::default();
        colors[0] = Some(ColorTarget {
            target: Target {
                view: v,
                texture,
                format,
                mip: 0,
                layer: 0,
                depth_slice: 0,
                width,
                height,
                samples,
            },
            resolve: None,
        });
        passes
            .set_targets(
                &mut b,
                PassTargets {
                    colors,
                    depth: None,
                    empty: None,
                },
            )
            .expect("set_targets");
        let vp = [Viewport {
            width: (w as f32).to_bits(),
            height: (h as f32).to_bits(),
            ..viewport(width, height)[0]
        }];
        counter.begin(&mut b, &mut passes).expect("begin");
        for &coverage in draws {
            let c = call(
                &p,
                if coverage { &covering } else { &bl },
                &ds,
                &rs,
                &vl,
                &streams,
                &vp,
                Topology::TriangleStrip,
                vertices(0, 4),
            );
            let facts = CountedDraw {
                counting: program,
                alpha_to_coverage: coverage,
                writes_depth_stencil: false,
                instances_step_by_one: true,
            };
            counter.draw(&mut b, &mut passes, &c, &facts).expect("draw");
            passes.before_draw(&mut b, &[]).expect("before_draw");
            b.draw(&c);
        }
        let count = counter.end(&mut b, &mut passes).expect("end");
        assert_eq!(
            count, want,
            "{width} by {height}, {samples} samples, {w} by {h} counted, alpha to coverage {draws:?}"
        );
        passes.close(&mut b).expect("close");
        counter.targets.iter().for_each(|t| keys::made(&t.key));
    }
    ok(&mut b);
}

/// The occlusion counter counts draws that write depth on a copy of each pass's own depth target. One
/// counter over depth targets each differing from the one before in one of width, height and
/// format (20 by 24, 40 by 24, 40 by 12 and 40 by 24 of `depth32float`, then 40 by 24, 40 by 12, 20
/// by 12 and 20 by 24 of `depth16unorm`: each of width and height grows after the other changed),
/// one sample each (WebGL 2 copies no multisampled depth), each cleared to depth
/// 0.5. Each query holds two draws of 1,100 instances of a quad at depth 0.25 over all but three
/// columns and rows, testing less and writing depth: the first instance passes everywhere, every
/// later one nowhere (the first wrote 0.25), so each counts the quad's pixels.
pub fn the_occlusion_counter_counts_depth_writing_draws_on_a_copy_of_each_depth_target<B: Gpu>(
    mut b: B,
) {
    const COUNTED: &str = "
    @vertex fn vs(@location(0) p: vec2<f32>) -> @builtin(position) vec4<f32> {
        return vec4<f32>(p, 0.25, 1.0);
    }
    @fragment fn fs() -> @location(0) vec4<f32> {
        return vec4<f32>(0.5);
    }
    @fragment fn counting() -> @location(0) vec4<f32> {
        return vec4<f32>(1.0);
    }
    ";
    let color = Format::Rgba8Unorm;
    let p = program(&mut b, COUNTED, "vs", "fs");
    let counting = program(&mut b, COUNTED, "vs", "counting");
    let vb = vertex_buffer(&mut b, &QUAD);
    let bl = blend(&mut b, opaque());
    let ds = depth_test(&mut b, Some(CompareFn::Less), true);
    let rs = raster(&mut b, CullMode::None);
    let vl = positions(&mut b);
    let streams = [Some(VertexBinding {
        buffer: &vb,
        offset: 0,
    })];
    // Each draw is 1,100 instances of the quad, all in one place (only the first passes the depth
    // test): 4,400 primitives a query, at least the 2,048 a pixel of a 16-bit float counting target
    // (a device without 32-bit float blending) sums exactly, so there the copy is kept to count
    // halves from.
    const INSTANCES: u32 = 1100;
    let mut passes = PassTracker::default();
    let mut counter = OcclusionCounter::default();
    let (d32, d16) = (Format::Depth32Float, Format::Depth16Unorm);
    let cases = [
        (20, 24, d32, 1),
        (40, 24, d32, 1),
        (40, 12, d32, 1),
        (40, 24, d32, 1),
        (40, 24, d16, 1),
        (40, 12, d16, 1),
        (20, 12, d16, 1),
        (20, 24, d16, 1),
    ];
    for (width, height, format, samples) in cases {
        needs(&b, format, FormatUse::DEPTH_STENCIL);
        let make = |b: &mut B, format: Format, usage: TextureUsage| -> B::Texture {
            b.create_texture(&TextureDesc {
                dimension: TextureDimension::D2,
                format,
                width,
                height,
                depth_or_layers: 1,
                mip_levels: 1,
                samples,
                usage,
                cube: false,
                reinterpret: false,
            })
            .expect("create_texture")
        };
        let target = |b: &mut B, format: Format, usage: TextureUsage| -> Target<B> {
            let texture = make(b, format, usage);
            Target {
                view: view(b, &texture, format),
                texture,
                format,
                mip: 0,
                layer: 0,
                depth_slice: 0,
                width,
                height,
                samples,
            }
        };
        let mut colors: [Option<ColorTarget<B>>; MAX_COLOR_TARGETS] = Default::default();
        colors[0] = Some(ColorTarget {
            target: target(&mut b, color, TextureUsage::RENDER),
            resolve: None,
        });
        let depth = target(
            &mut b,
            format,
            TextureUsage::RENDER | TextureUsage::COPY_SRC,
        );
        passes
            .set_targets(
                &mut b,
                PassTargets {
                    colors,
                    depth: Some(depth),
                    empty: None,
                },
            )
            .expect("set_targets");
        passes
            .clear_depth_stencil(&mut b, Some(0.5f32.to_bits()), None)
            .expect("clear_depth_stencil");
        let (w, h) = (width - 3, height - 3);
        let vp = [Viewport {
            width: (w as f32).to_bits(),
            height: (h as f32).to_bits(),
            ..viewport(width, height)[0]
        }];
        counter.begin(&mut b, &mut passes).expect("begin");
        let c = call(
            &p,
            &bl,
            &ds,
            &rs,
            &vl,
            &streams,
            &vp,
            Topology::TriangleStrip,
            DrawRange::Vertices {
                first: 0,
                count: 4,
                first_instance: 0,
                instances: INSTANCES,
            },
        );
        let facts = CountedDraw {
            counting: &counting,
            alpha_to_coverage: false,
            writes_depth_stencil: true,
            instances_step_by_one: true,
        };
        for _ in 0..2 {
            counter.draw(&mut b, &mut passes, &c, &facts).expect("draw");
            passes.before_draw(&mut b, &[]).expect("before_draw");
            b.draw(&c);
        }
        let count = counter.end(&mut b, &mut passes).expect("end");
        assert_eq!(
            count,
            u64::from(w * h * samples),
            "{width} by {height} {format:?}, {samples} samples"
        );
        passes.close(&mut b).expect("close");
        ok(&mut b);
    }
}

// Suite tests of what fronts route through the base: fill modes, values passed between programs
// converted apart, vertices pulled from storage, constants read through a texture, and the
// components a view of a format reads.

/// One draw of fixed state but for what each test names, into a viewport of `size`.
#[allow(clippy::too_many_arguments)]
fn draw_into<B: Gpu>(
    b: &mut B,
    program: &B::Program,
    raster: &B::Raster,
    layout: &B::VertexLayout,
    bindings: [Option<&B::BindingSet>; MAX_BINDING_SETS],
    streams: &[Option<VertexBinding<'_, B>>],
    topology: Topology,
    range: DrawRange<'_, B>,
    size: (u32, u32),
) {
    let bl = blend(b, opaque());
    let ds = depth_test(b, None, false);
    let vp = viewport(size.0, size.1);
    b.draw(&DrawCall {
        program,
        blend: &bl,
        depth_stencil: &ds,
        raster,
        vertex_layout: layout,
        bindings,
        vertex_buffers: streams,
        index: None,
        topology,
        restart: false,
        viewports: &vp,
        scissors: &[],
        blend_constant: [0; 4],
        stencil_reference: [0; 2],
        immediates: &[],
        range,
    });
    b.destroy(Object::Blend(bl));
    b.destroy(Object::DepthStencil(ds));
}

fn quad<B: Gpu>(b: &mut B) -> B::Buffer {
    let vb = buffer(b, 32, BufferUsage::VERTEX | BufferUsage::COPY_DST);
    b.write_buffer(&vb, 0, &floats(&QUAD), WriteMode::Discard);
    vb
}

fn once<'a, B: Gpu>(count: u32) -> DrawRange<'a, B> {
    DrawRange::Vertices {
        first: 0,
        count,
        first_instance: 0,
        instances: 1,
    }
}

const WHITE: &str = "
@vertex fn vs(@location(0) p: vec2<f32>) -> @builtin(position) vec4<f32> {
    return vec4<f32>(p, 0.5, 1.0);
}
@fragment fn fs() -> @location(0) vec4<f32> {
    return vec4<f32>(1.0);
}
";

/// A triangle with corners at the centres of pixels (1, 1), (6, 1) and (1, 6), filled as lines,
/// covers its edges and not its inside, and filled as points only its corners, where the back end
/// declares `POLYGON_MODE` and `POLYGON_MODE_POINT`; where it does not, the raster block is refused
/// as absent of that capability. Line ends are left unchecked, since line rules differ there.
pub fn fill_modes_draw_edges_or_corners<B: Gpu>(mut b: B) {
    const N: u32 = 8;
    let x = |p: f32| (p + 0.5) / N as f32 * 2.0 - 1.0;
    let y = |p: f32| 1.0 - (p + 0.5) / N as f32 * 2.0;
    let corners = [x(1.0), y(1.0), x(6.0), y(1.0), x(1.0), y(6.0)];
    let vb = buffer(&mut b, 24, BufferUsage::VERTEX | BufferUsage::COPY_DST);
    b.write_buffer(&vb, 0, &floats(&corners), WriteMode::Discard);
    let p = program(&mut b, WHITE, "vs", "fs");
    let vl = positions(&mut b);
    let (t, v) = rgba8_target(&mut b, N);
    let cases = [
        (
            FillMode::Line,
            Features::POLYGON_MODE,
            [(3, 1), (1, 3), (3, 4)],
        ),
        (
            FillMode::Point,
            Features::POLYGON_MODE_POINT,
            [(1, 1), (6, 1), (1, 6)],
        ),
    ];
    for (fill, feature, drawn) in cases {
        let desc = RasterDesc {
            fill,
            cull: CullMode::None,
            front: FrontFace::CounterClockwise,
            depth_bias: 0,
            depth_bias_slope: 0,
            depth_bias_clamp: 0,
            depth_clip: true,
            scissor: false,
            line_width: 1.0f32.to_bits(),
            provoking: any_provoking(&b),
            depth_minus_one: false,
            sample_mask: !0,
        };
        let made = b.create_raster(&desc);
        if !b.caps().features.contains(feature) {
            assert!(
                matches!(made, Err(GpuError::Absent(f)) if f == feature),
                "{fill:?} without {feature:?} is not refused as absent of it"
            );
            continue;
        }
        let rs = made.expect("create_raster");
        b.begin_pass(&color_pass::<B>(&v, LoadOp::Clear([0; 4])));
        let streams = [Some(VertexBinding {
            buffer: &vb,
            offset: 0,
        })];
        draw_into(
            &mut b,
            &p,
            &rs,
            &vl,
            [None; MAX_BINDING_SETS],
            &streams,
            Topology::TriangleList,
            once(3),
            (N, N),
        );
        b.end_pass();
        let got = read_texture(&mut b, region(&t, 0, 0, 0, 0), extent(N, N, 1), 4);
        let red = |(px, py): (u32, u32)| got[((py * N + px) * 4) as usize];
        for at in drawn {
            assert_eq!(red(at), 255, "{fill:?} leaves {at:?} undrawn");
        }
        for at in [(2, 2), (3, 3), (6, 6)].into_iter().chain(match fill {
            FillMode::Point => Some((3, 1)),
            _ => None,
        }) {
            assert_eq!(red(at), 0, "{fill:?} draws {at:?}");
        }
        b.destroy(Object::Raster(rs));
    }
    ok(&mut b);
}

/// Combines booleans known only when the program runs, and converts numbers to booleans, and states each
/// texel.
pub fn programs_combine_and_convert_booleans_known_at_run_time<B: Gpu>(mut b: B) {
    // Column x of a 4 by 4 target takes a = bit 0 of x and b = bit 1. Its two upper rows write
    // (a && b, a || b, a & b, a | b); its two lower rows write (bool(x - 1.0), bool(-(x - 1.0)),
    // bool(x as u32), 1), where -(0.0) is -0.0, which converts to false as 0.0 does.
    const N: u32 = 4;
    const LOGIC: &str = "
    @vertex fn vs(@location(0) p: vec2<f32>) -> @builtin(position) vec4<f32> {
        return vec4<f32>(p, 0.5, 1.0);
    }
    @fragment fn fs(@builtin(position) p: vec4<f32>) -> @location(0) vec4<f32> {
        let x = u32(p.x);
        let y = u32(p.y);
        let a = (x & 1u) != 0u;
        let b = (x & 2u) != 0u;
        let logic = vec4<f32>(f32(a && b), f32(a || b), f32(a & b), f32(a | b));
        let c = f32(x) - 1.0;
        let converted = vec4<f32>(f32(bool(c)), f32(bool(-c)), f32(bool(x)), 1.0);
        return select(converted, logic, y < 2u);
    }
    ";
    let (t, v) = rgba8_target(&mut b, N);
    let vb = quad(&mut b);
    let p = program(&mut b, LOGIC, "vs", "fs");
    let rs = raster(&mut b, CullMode::None);
    let vl = positions(&mut b);
    b.begin_pass(&color_pass::<B>(&v, LoadOp::Clear([0; 4])));
    let streams = [Some(VertexBinding {
        buffer: &vb,
        offset: 0,
    })];
    draw_into(
        &mut b,
        &p,
        &rs,
        &vl,
        [None; MAX_BINDING_SETS],
        &streams,
        Topology::TriangleStrip,
        once(4),
        (N, N),
    );
    b.end_pass();
    let got = read_texture(&mut b, region(&t, 0, 0, 0, 0), extent(N, N, 1), 4);
    let logic: [[u8; 4]; 4] = [
        [0, 0, 0, 0],
        [0, 255, 0, 255],
        [0, 255, 0, 255],
        [255, 255, 255, 255],
    ];
    let converted: [[u8; 4]; 4] = [
        [255, 255, 0, 255],
        [0, 0, 255, 255],
        [255, 255, 255, 255],
        [255, 255, 255, 255],
    ];
    let want = picture(N, |x, y| {
        if y < 2 {
            logic[x as usize]
        } else {
            converted[x as usize]
        }
    });
    assert_eq!(
        got, want,
        "booleans of columns 0 to 3, combined above and converted below"
    );
    ok(&mut b);
}

/// A vertex program writing locations 0, 2 and 4 and a fragment program reading 0 and 4 only,
/// as programs converted apart pass `VariantKey::linked` values past the rest: the fragment
/// program reads each value by its location, not by its place among those it reads.
pub fn values_pass_between_programs_by_location<B: Gpu>(mut b: B) {
    const N: u32 = 4;
    const LINKED: &str = "
    struct V {
        @builtin(position) p: vec4<f32>,
        @location(0) a: vec4<f32>,
        @location(2) skipped: vec4<f32>,
        @location(4) linked: vec4<f32>,
    }
    @vertex fn vs(@location(0) p: vec2<f32>) -> V {
        return V(vec4<f32>(p, 0.5, 1.0), vec4<f32>(0.25), vec4<f32>(0.5), vec4<f32>(0.75));
    }
    struct F { @location(0) a: vec4<f32>, @location(4) linked: vec4<f32> }
    @fragment fn fs(i: F) -> @location(0) vec4<f32> {
        return vec4<f32>(i.a.x, i.linked.y, 0.0, 1.0);
    }
    ";
    let (t, v) = rgba8_target(&mut b, N);
    let vb = quad(&mut b);
    let p = program(&mut b, LINKED, "vs", "fs");
    let rs = raster(&mut b, CullMode::None);
    let vl = positions(&mut b);
    b.begin_pass(&color_pass::<B>(&v, LoadOp::Clear([0; 4])));
    let streams = [Some(VertexBinding {
        buffer: &vb,
        offset: 0,
    })];
    draw_into(
        &mut b,
        &p,
        &rs,
        &vl,
        [None; MAX_BINDING_SETS],
        &streams,
        Topology::TriangleStrip,
        once(4),
        (N, N),
    );
    b.end_pass();
    let got = read_texture(&mut b, region(&t, 0, 0, 0, 0), extent(N, N, 1), 4);
    // 0.25 and 0.75 of 255 round to 64 and 191; the skipped value would give 128.
    assert_close(
        &got,
        &[64, 191, 0, 255].repeat((N * N) as usize),
        1,
        4,
        N as usize,
    );
    ok(&mut b);
}

/// Vertices fetched from streams and pulled by a program from storage buffers by its vertex and
/// instance index give the same picture: each pulled input has its own binding, from its stream's
/// offset rounded down to the storage offset alignment, and reads element (instance index + bias) /
/// divisor of a per-instance stream, the instance index counting from the first instance (step rate
/// one: divisor 1, bias 0; step rate two from first instance 1: divisor 2, bias 1). The left half
/// is drawn by instance data element 1 in red 0.25, the right by element 2 in red 0.75; element 0
/// is never read. Runs where vertex programs read two storage buffers (`VERTEX_STORAGE_READ`).
pub fn vertices_pulled_from_storage_match_the_fetched_ones<B: Gpu>(mut b: B) {
    if !b.caps().features.contains(Features::VERTEX_STORAGE_READ)
        || b.caps().limits.storage_buffers_per_stage < 2
    {
        return;
    }
    const N: u32 = 8;
    const PULL: &str = "
    struct Pulled { offset: u32, stride: u32, divisor: u32, bias: u32 }
    @group(0) @binding(0) var<uniform> pulled: array<Pulled, 2>;
    @group(1) @binding(160) var<storage> input0: array<u32>;
    @group(1) @binding(161) var<storage> input1: array<u32>;
    struct Out { @builtin(position) p: vec4<f32>, @location(0) @interpolate(flat) v: f32 }
    fn word(h: Pulled, vertex: u32, instance: u32) -> u32 {
        var element = vertex;
        if h.divisor != 0u {
            element = (instance + h.bias) / h.divisor;
        }
        return (h.offset + element * h.stride) / 4u;
    }
    @vertex fn pull(@builtin(vertex_index) vi: u32, @builtin(instance_index) ii: u32) -> Out {
        let a = word(pulled[0], vi, ii);
        let b = word(pulled[1], vi, ii);
        let p = vec2<f32>(bitcast<f32>(input0[a]), bitcast<f32>(input0[a + 1u]));
        let d = vec2<f32>(bitcast<f32>(input1[b]), bitcast<f32>(input1[b + 1u]));
        return Out(vec4<f32>(p.x + d.x, p.y, 0.5, 1.0), d.y);
    }
    @vertex fn fetch(@location(0) p: vec2<f32>, @location(1) d: vec2<f32>) -> Out {
        return Out(vec4<f32>(p.x + d.x, p.y, 0.5, 1.0), d.y);
    }
    @fragment fn fs(i: Out) -> @location(0) vec4<f32> {
        return vec4<f32>(i.v, 0.0, 0.0, 1.0);
    }
    ";
    // Positions of the left half as a strip at 0; instance data of two floats (x offset, red) at
    // 260, past a storage offset alignment.
    const AT: u64 = 260;
    let data = buffer(
        &mut b,
        512,
        BufferUsage::VERTEX | BufferUsage::STORAGE | BufferUsage::COPY_DST,
    );
    b.write_buffer(
        &data,
        0,
        &floats(&[-1.0, -1.0, -1.0, 1.0, 0.0, -1.0, 0.0, 1.0]),
        WriteMode::Discard,
    );
    b.write_buffer(
        &data,
        AT,
        &floats(&[0.5, 1.0, 0.0, 0.25, 1.0, 0.75]),
        WriteMode::Ordered,
    );
    let align = u64::from(b.caps().limits.min_storage_offset_alignment);
    let from = AT / align * align;
    let rs = raster(&mut b, CullMode::None);
    let range = |instances| DrawRange::Vertices {
        first: 0,
        count: 4,
        first_instance: 1,
        instances,
    };
    let mut pictures = Vec::new();

    // Fetched by the vertex layout.
    let mut desc = VertexLayoutDesc {
        streams: [None; MAX_VERTEX_STREAMS],
        attributes: [None; MAX_VERTEX_STREAMS],
    };
    desc.streams[0] = Some(VertexStream {
        stride: 8,
        step: StepMode::Vertex,
    });
    desc.streams[1] = Some(VertexStream {
        stride: 8,
        step: StepMode::Instance(1),
    });
    for (i, a) in desc.attributes[..2].iter_mut().enumerate() {
        *a = Some(VertexAttribute {
            location: i as u32,
            stream: i as u8,
            offset: 0,
            format: VertexFormat::Float32x2,
        });
    }
    let fetching = b.create_vertex_layout(&desc).expect("create_vertex_layout");
    let p = program(&mut b, PULL, "fetch", "fs");
    let (t, v) = rgba8_target(&mut b, N);
    b.begin_pass(&color_pass::<B>(&v, LoadOp::Clear([0; 4])));
    let streams = [
        Some(VertexBinding {
            buffer: &data,
            offset: 0,
        }),
        Some(VertexBinding {
            buffer: &data,
            offset: AT,
        }),
    ];
    draw_into(
        &mut b,
        &p,
        &rs,
        &fetching,
        [None; MAX_BINDING_SETS],
        &streams,
        Topology::TriangleStrip,
        range(2),
        (N, N),
    );
    b.end_pass();
    pictures.push(read_texture(
        &mut b,
        region(&t, 0, 0, 0, 0),
        extent(N, N, 1),
        4,
    ));

    // Pulled, at step rates one and two.
    let empty = b
        .create_vertex_layout(&VertexLayoutDesc {
            streams: [None; MAX_VERTEX_STREAMS],
            attributes: [None; MAX_VERTEX_STREAMS],
        })
        .expect("create_vertex_layout");
    let p = program(&mut b, PULL, "pull", "fs");
    let uniforms = buffer(&mut b, 512, BufferUsage::UNIFORM | BufferUsage::COPY_DST);
    let storage = |offset, size| BindingResource::StorageBuffer {
        range: BufferRange {
            buffer: &data,
            offset,
            size,
        },
        writable: false,
    };
    let inputs = b
        .create_binding_set(&[
            BindingEntry {
                binding: 160,
                stages: StageSet::VERTEX,
                resource: storage(0, 32),
            },
            BindingEntry {
                binding: 161,
                stages: StageSet::VERTEX,
                resource: storage(from, 512 - from),
            },
        ])
        .expect("create_binding_set");
    let remainder = (AT - from) as u32;
    for (slot, (divisor, bias, instances)) in
        [(1u32, 0u32, 2u32), (2, 1, 4)].into_iter().enumerate()
    {
        let offset = slot as u64 * 256;
        let words = [0, 8, 0, 0, remainder, 8, divisor, bias];
        let bytes: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
        b.write_buffer(&uniforms, offset, &bytes, WriteMode::Ordered);
        let helpers = b
            .create_binding_set(&[BindingEntry {
                binding: 0,
                stages: StageSet::VERTEX,
                resource: BindingResource::UniformBuffer(BufferRange {
                    buffer: &uniforms,
                    offset,
                    size: 32,
                }),
            }])
            .expect("create_binding_set");
        let (t, v) = rgba8_target(&mut b, N);
        b.begin_pass(&color_pass::<B>(&v, LoadOp::Clear([0; 4])));
        draw_into(
            &mut b,
            &p,
            &rs,
            &empty,
            [Some(&helpers), Some(&inputs), None, None],
            &[],
            Topology::TriangleStrip,
            range(instances),
            (N, N),
        );
        b.end_pass();
        pictures.push(read_texture(
            &mut b,
            region(&t, 0, 0, 0, 0),
            extent(N, N, 1),
            4,
        ));
    }
    let mut expected = Vec::new();
    for _y in 0..N {
        for x in 0..N {
            expected.extend_from_slice(&[if x < N / 2 { 64 } else { 191 }, 0, 0, 255]);
        }
    }
    for got in &pictures {
        assert_close(got, &expected, 1, 4, N as usize);
    }
    ok(&mut b);
}

/// A constant buffer of 300 16-byte rows copied into an `rgba32uint` texture 256 texels wide, as
/// `CONSTANTS_TEXTURE_WIDTH` lays it out (two copies: a full texture row, then the rest), and read
/// by a program at texel (r % 256, r / 256): each read gives row r.
pub fn constants_read_through_a_texture_lie_256_rows_to_a_texture_row<B: Gpu>(mut b: B) {
    needs(
        &b,
        Format::Rgba32Uint,
        FormatUse::SAMPLE | FormatUse::RENDER | FormatUse::COPY_OUT,
    );
    const ROWS: u32 = 300;
    const READ: [u32; 5] = [0, 1, 255, 256, 299];
    const CONSTANTS: &str = "
    @group(0) @binding(32) var constants: texture_2d<u32>;
    @vertex fn vs(@location(0) p: vec2<f32>) -> @builtin(position) vec4<f32> {
        return vec4<f32>(p, 0.5, 1.0);
    }
    @fragment fn fs(@builtin(position) at: vec4<f32>) -> @location(0) vec4<u32> {
        var rows = array<u32, 5>(0u, 1u, 255u, 256u, 299u);
        let r = rows[u32(at.x)];
        return textureLoad(constants, vec2<u32>(r % 256u, r / 256u), 0);
    }
    ";
    let width = CONSTANTS_TEXTURE_WIDTH;
    let row = |r: u32| [r, r * 3 + 1, r ^ 0x55, 7];
    let words: Vec<u32> = (0..ROWS).flat_map(row).collect();
    let bytes: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
    let src = buffer(
        &mut b,
        bytes.len() as u64,
        BufferUsage::COPY_SRC | BufferUsage::COPY_DST,
    );
    b.write_buffer(&src, 0, &bytes, WriteMode::Discard);
    let tex = texture(
        &mut b,
        Format::Rgba32Uint,
        (width, ROWS.div_ceil(width)),
        1,
        1,
        TextureUsage::COPY_DST | TextureUsage::SAMPLE,
    );
    for (first, count) in [(0, width), (width, ROWS - width)] {
        b.copy_buffer_to_texture(
            &CopyBufferTexture {
                buffer: &src,
                offset: u64::from(first) * 16,
                row_pitch: width * 16,
                rows_per_layer: 1,
            },
            &region(&tex, 0, 0, 0, first / width),
            extent(count, 1, 1),
        );
    }
    let tv = view(&mut b, &tex, Format::Rgba32Uint);
    let set = b
        .create_binding_set(&[BindingEntry {
            binding: 32,
            stages: StageSet::FRAGMENT,
            resource: BindingResource::Texture(&tv),
        }])
        .expect("create_binding_set");
    let out = texture(
        &mut b,
        Format::Rgba32Uint,
        (READ.len() as u32, 1),
        1,
        1,
        TextureUsage::RENDER | TextureUsage::COPY_SRC,
    );
    let ov = view(&mut b, &out, Format::Rgba32Uint);
    let vb = quad(&mut b);
    let p = program(&mut b, CONSTANTS, "vs", "fs");
    let rs = raster(&mut b, CullMode::None);
    let vl = positions(&mut b);
    b.begin_pass(&color_pass::<B>(&ov, LoadOp::Clear([0; 4])));
    let streams = [Some(VertexBinding {
        buffer: &vb,
        offset: 0,
    })];
    draw_into(
        &mut b,
        &p,
        &rs,
        &vl,
        [Some(&set), None, None, None],
        &streams,
        Topology::TriangleStrip,
        once(4),
        (READ.len() as u32, 1),
    );
    b.end_pass();
    let got = read_texture(
        &mut b,
        region(&out, 0, 0, 0, 0),
        extent(READ.len() as u32, 1, 1),
        16,
    );
    let expected: Vec<u8> = READ
        .iter()
        .flat_map(|&r| row(r))
        .flat_map(u32::to_le_bytes)
        .collect();
    assert_eq!(got, expected);
    ok(&mut b);
}

/// A texel of 0.5 in every component a format holds, loaded by a program: the components
/// `Format::components` names read 0.5, the others their defaults, zero and one for alpha, as a
/// border colour applied in the program reads them. The packed, shared-exponent, BGR and alpha-only
/// formats where the back end samples them.
pub fn missing_components_read_their_defaults<B: Gpu>(mut b: B) {
    const LOAD: &str = "
    @group(0) @binding(32) var t: texture_2d<f32>;
    @vertex fn vs(@location(0) p: vec2<f32>) -> @builtin(position) vec4<f32> {
        return vec4<f32>(p, 0.5, 1.0);
    }
    @fragment fn fs() -> @location(0) vec4<f32> {
        return textureLoad(t, vec2<u32>(0u, 0u), 0);
    }
    ";
    let half = 0x3800u16.to_le_bytes();
    let packed = (0x380u32 | 0x380 << 11 | 0x1c0 << 22).to_le_bytes();
    // Each texel holds 0.5 in every channel (all ones in `b5g6r5unorm`, whose components then read
    // 255), the padding byte of `bgrx8unorm` too.
    let mut cases: Vec<(Format, Vec<u8>)> = vec![
        (Format::R8Unorm, vec![128]),
        (Format::Rg8Unorm, vec![128; 2]),
        (Format::Rgba8Unorm, vec![128; 4]),
        (Format::R16Float, half.to_vec()),
        (Format::Rg16Float, half.repeat(2)),
    ];
    for (f, _) in &cases {
        needs(&b, *f, FormatUse::SAMPLE);
    }
    let shared = (256u32 | 256 << 9 | 256 << 18 | 15 << 27).to_le_bytes();
    for (format, texel) in [
        (Format::Rg11b10Float, packed.to_vec()),
        (Format::Rgb9e5Float, shared.to_vec()),
        (Format::Bgra8Unorm, vec![128; 4]),
        (Format::Bgrx8Unorm, vec![128; 4]),
        (Format::A8Unorm, vec![128]),
        (Format::B5g6r5Unorm, vec![0xff; 2]),
    ] {
        if b.caps().formats.uses[format as usize].contains(FormatUse::SAMPLE) {
            cases.push((format, texel));
        }
    }
    let (t, v) = rgba8_target(&mut b, 1);
    let vb = quad(&mut b);
    let p = program(&mut b, LOAD, "vs", "fs");
    let rs = raster(&mut b, CullMode::None);
    let vl = positions(&mut b);
    for (format, texel) in cases {
        let tex = texture(
            &mut b,
            format,
            (1, 1),
            1,
            1,
            TextureUsage::COPY_DST | TextureUsage::SAMPLE,
        );
        b.write_texture(
            &region(&tex, 0, 0, 0, 0),
            extent(1, 1, 1),
            &texel,
            texel.len() as u32,
            1,
            WriteMode::Ordered,
        );
        let tv = view(&mut b, &tex, format);
        let set = b
            .create_binding_set(&[BindingEntry {
                binding: 32,
                stages: StageSet::FRAGMENT,
                resource: BindingResource::Texture(&tv),
            }])
            .expect("create_binding_set");
        b.begin_pass(&color_pass::<B>(&v, LoadOp::Clear([0; 4])));
        let streams = [Some(VertexBinding {
            buffer: &vb,
            offset: 0,
        })];
        draw_into(
            &mut b,
            &p,
            &rs,
            &vl,
            [Some(&set), None, None, None],
            &streams,
            Topology::TriangleStrip,
            once(4),
            (1, 1),
        );
        b.end_pass();
        let got = read_texture(&mut b, region(&t, 0, 0, 0, 0), extent(1, 1, 1), 4);
        let present = if format == Format::B5g6r5Unorm {
            255
        } else {
            128
        };
        let expected: Vec<u8> = (0..4)
            .map(|c| {
                match (
                    wcontainers_gpu::format::FORMAT_FACTS[format as usize].components >> c & 1,
                    c,
                ) {
                    (1, _) => present,
                    (_, 3) => 255,
                    _ => 0,
                }
            })
            .collect();
        assert_close(&got, &expected, 1, 4, 1);
        b.destroy(Object::BindingSet(set));
    }
    ok(&mut b);
}

/// Where the back end captures (`TRANSFORM_FEEDBACK`), a strip of two triangles captured outside a
/// pass writes its location outputs, packed 32-bit and in location order, as the lists it draws
/// (the odd triangle (1, 3, 2) with the first vertex provoking, (2, 1, 3) with the last):
/// interleaved into one target, and one output per target where it has two; a first target one
/// byte short of its own output is refused as invalid.
pub fn captures_write_location_outputs_packed_in_draw_order<B: Gpu>(mut b: B) {
    if !b.caps().features.contains(Features::TRANSFORM_FEEDBACK) {
        return;
    }
    const CAPTURED: &str = "
    struct V {
        @builtin(position) p: vec4<f32>,
        @location(0) at: vec2<f32>,
        @location(1) @interpolate(flat) i: u32,
    }
    @vertex fn vs(@location(0) p: vec2<f32>, @builtin(vertex_index) i: u32) -> V {
        return V(vec4<f32>(p, 0.5, 1.0), p, i);
    }
    ";
    const CORNERS: [f32; 8] = [-1.0, -1.0, 1.0, -1.0, -1.0, 1.0, 1.0, 1.0];
    let first = b.caps().features.contains(Features::PROVOKING_VERTEX_FIRST);
    let order: [u32; 6] = if first {
        [0, 1, 2, 1, 3, 2]
    } else {
        [0, 1, 2, 2, 1, 3]
    };
    let vb = buffer(&mut b, 32, BufferUsage::VERTEX | BufferUsage::COPY_DST);
    b.write_buffer(&vb, 0, &floats(&CORNERS), WriteMode::Discard);
    let v = shader(&mut b, CAPTURED, "vs", ShaderStage::Vertex);
    let p = b
        .create_program(&Program::Render {
            vertex: &v,
            fragment: None,
        })
        .expect("create_program");
    let rs = b
        .create_raster(&RasterDesc {
            fill: FillMode::Solid,
            cull: CullMode::None,
            front: FrontFace::CounterClockwise,
            depth_bias: 0,
            depth_bias_slope: 0,
            depth_bias_clamp: 0,
            depth_clip: true,
            scissor: false,
            line_width: 1.0f32.to_bits(),
            provoking: if first {
                ProvokingVertex::First
            } else {
                ProvokingVertex::Last
            },
            depth_minus_one: false,
            sample_mask: !0,
        })
        .expect("create_raster");
    let vl = positions(&mut b);
    let bl = blend(&mut b, opaque());
    let ds = depth_test(&mut b, None, false);
    let vp = viewport(2, 2);
    let streams = [Some(VertexBinding {
        buffer: &vb,
        offset: 0,
    })];
    let call = DrawCall {
        program: &p,
        blend: &bl,
        depth_stencil: &ds,
        raster: &rs,
        vertex_layout: &vl,
        bindings: [None; MAX_BINDING_SETS],
        vertex_buffers: &streams,
        index: None,
        topology: Topology::TriangleStrip,
        restart: false,
        viewports: &vp,
        scissors: &[],
        blend_constant: [0; 4],
        stencil_reference: [0; 2],
        immediates: &[],
        range: once(4),
    };
    let (mut both, mut at, mut index) = (Vec::new(), Vec::new(), Vec::new());
    for i in order {
        let corner = floats(&CORNERS[i as usize * 2..][..2]);
        both.extend(&corner);
        both.extend(i.to_le_bytes());
        at.extend(corner);
        index.extend(i.to_le_bytes());
    }
    let usage = BufferUsage::CAPTURE | BufferUsage::COPY_SRC;
    let one = buffer(&mut b, 72, usage);
    let range = |buffer, size| BufferRange {
        buffer,
        offset: 0,
        size,
    };
    b.capture_vertices(&call, &[range(&one, 72)], false)
        .expect("capture_vertices");
    assert_eq!(read_buffer(&mut b, &one, 0, 72), both);
    if b.caps().limits.capture_buffers >= 2 {
        let (ta, ti) = (buffer(&mut b, 48, usage), buffer(&mut b, 24, usage));
        b.capture_vertices(&call, &[range(&ta, 48), range(&ti, 24)], false)
            .expect("capture_vertices");
        assert_eq!(read_buffer(&mut b, &ta, 0, 48), at);
        assert_eq!(read_buffer(&mut b, &ti, 0, 24), index);
    }
    ok(&mut b);
    // Each target holds its own output: the first's 8-byte texels need 48 bytes, so a range of
    // 47 is too small for it, though the second's 4-byte ones fit their 24.
    if b.caps().limits.capture_buffers >= 2 {
        let (ta, ti) = (buffer(&mut b, 48, usage), buffer(&mut b, 24, usage));
        let short = [(&ta, 47), (&ti, 24)].map(|(buffer, size)| BufferRange {
            buffer,
            offset: 0,
            size,
        });
        assert!(
            matches!(
                b.capture_vertices(&call, &short, false),
                Err(GpuError::Invalid(_))
            ),
            "the first target one byte short"
        );
    }
}

/// Where the back end captures (`TRANSFORM_FEEDBACK`), a capture reads each vertex attribute as its
/// format says, one whose format the back end's API lacks too (`VertexFormatConverted`): two points
/// whose `bgra8unorm` attribute (bytes 10, 20, 30, 255 and 40, 50, 60, 0) the program writes out
/// whole capture it as (r, g, b, a), each within 2^-20. The same again after a capture by another
/// program, which writes its constant (1, 2, 3, 4) for each point.
pub fn a_capture_reads_each_attribute_as_its_format_says<B: Gpu>(mut b: B) {
    if !b.caps().features.contains(Features::TRANSFORM_FEEDBACK) {
        return;
    }
    const COLOURS: &str = "
    struct V { @builtin(position) p: vec4<f32>, @location(0) c: vec4<f32> }
    @vertex fn vs(@location(0) c: vec4<f32>) -> V { return V(vec4<f32>(0.0, 0.0, 0.5, 1.0), c); }
    ";
    let vb = buffer(&mut b, 8, BufferUsage::VERTEX | BufferUsage::COPY_DST);
    b.write_buffer(
        &vb,
        0,
        &[10, 20, 30, 255, 40, 50, 60, 0],
        WriteMode::Discard,
    );
    let v = shader(&mut b, COLOURS, "vs", ShaderStage::Vertex);
    let p = b
        .create_program(&Program::Render {
            vertex: &v,
            fragment: None,
        })
        .expect("create_program");
    let mut desc = VertexLayoutDesc {
        streams: [None; MAX_VERTEX_STREAMS],
        attributes: [None; MAX_VERTEX_STREAMS],
    };
    desc.streams[0] = Some(VertexStream {
        stride: 4,
        step: StepMode::Vertex,
    });
    desc.attributes[0] = Some(VertexAttribute {
        location: 0,
        stream: 0,
        offset: 0,
        format: VertexFormat::Bgra8Unorm,
    });
    let vl = b.create_vertex_layout(&desc).expect("create_vertex_layout");
    let rs = raster(&mut b, CullMode::None);
    let bl = blend(&mut b, opaque());
    let ds = depth_test(&mut b, None, false);
    let vp = viewport(1, 1);
    let streams = [Some(VertexBinding {
        buffer: &vb,
        offset: 0,
    })];
    let call = DrawCall {
        program: &p,
        blend: &bl,
        depth_stencil: &ds,
        raster: &rs,
        vertex_layout: &vl,
        bindings: [None; MAX_BINDING_SETS],
        vertex_buffers: &streams,
        index: None,
        topology: Topology::PointList,
        restart: false,
        viewports: &vp,
        scissors: &[],
        blend_constant: [0; 4],
        stencil_reference: [0; 2],
        immediates: &[],
        range: once(2),
    };
    let want = [30.0, 20.0, 10.0, 255.0, 60.0, 50.0, 40.0, 0.0].map(|v: f32| v / 255.0);
    let captured = |b: &mut B, call: &DrawCall<'_, B>, what: &str| -> Vec<f32> {
        let target = buffer(b, 32, BufferUsage::CAPTURE | BufferUsage::COPY_SRC);
        let range = BufferRange {
            buffer: &target,
            offset: 0,
            size: 32,
        };
        b.capture_vertices(call, &[range], false)
            .unwrap_or_else(|e| panic!("{what}: {e:?}"));
        read_buffer(b, &target, 0, 32)
            .as_chunks::<4>()
            .0
            .iter()
            .map(|c| f32::from_le_bytes(*c))
            .collect()
    };
    let near = |got: &[f32], want: &[f32]| {
        got.len() == want.len()
            && got
                .iter()
                .zip(want)
                .all(|(g, w)| (g - w).abs() <= 1.0 / 1_048_576.0)
    };
    let got = captured(&mut b, &call, "the first capture");
    assert!(near(&got, &want), "{got:?} {want:?}");
    // Another program captured in between, with no attributes: it writes (1, 2, 3, 4) for each
    // point; the first program's capture after it reads the attribute as its format says again.
    const CONSTANT: &str = "
    struct V { @builtin(position) p: vec4<f32>, @location(0) c: vec4<f32> }
    @vertex fn vs() -> V { return V(vec4<f32>(0.0, 0.0, 0.5, 1.0), vec4<f32>(1.0, 2.0, 3.0, 4.0)); }
    ";
    let other_v = shader(&mut b, CONSTANT, "vs", ShaderStage::Vertex);
    let other = b
        .create_program(&Program::Render {
            vertex: &other_v,
            fragment: None,
        })
        .expect("create_program");
    let none = b
        .create_vertex_layout(&VertexLayoutDesc {
            streams: [None; MAX_VERTEX_STREAMS],
            attributes: [None; MAX_VERTEX_STREAMS],
        })
        .expect("create_vertex_layout");
    let between = DrawCall {
        program: &other,
        vertex_layout: &none,
        vertex_buffers: &[],
        index: None,
        range: once(2),
        ..call
    };
    let got = captured(&mut b, &between, "the other program's capture");
    assert!(near(&got, &[1.0, 2.0, 3.0, 4.0].repeat(2)), "{got:?}");
    let got = captured(&mut b, &call, "the first program's capture again");
    assert!(near(&got, &want), "{got:?} {want:?}");
    ok(&mut b);
}

/// Where the back end captures, a capture that breaks one of its rules is refused as invalid
/// ([`GpuError::Invalid`]), each rule alone on a device of its own: no targets; more targets than
/// `capture_buffers` (a program with one more location output than that, one target each); more
/// targets than outputs; a program with no location output; rasterising outside a pass; not
/// rasterising inside one. The same capture keeping every rule writes each point's two outputs.
pub fn captures_that_break_a_rule_are_refused<B: Gpu>(make: impl Fn() -> B) {
    let mut b = make();
    if !b.caps().features.contains(Features::TRANSFORM_FEEDBACK) {
        return;
    }
    let max = b.caps().limits.capture_buffers;
    let refused = |r: Result<(), GpuError>| matches!(r, Err(GpuError::Invalid(_)));
    let cases = [
        ("no targets", 2, 0, false, false),
        (
            "more targets than capture_buffers",
            max + 1,
            max + 1,
            false,
            false,
        ),
        ("no location output", 0, 1, false, false),
        ("rasterising outside a pass", 2, 1, true, false),
        ("not rasterising inside a pass", 2, 1, false, true),
    ];
    for (rule, outputs, targets, rasterize, in_pass) in cases {
        let (r, _) = capture_case(&mut make(), outputs, targets, rasterize, in_pass);
        assert!(refused(r), "{rule}: {r:?}");
    }
    if max >= 3 {
        let (r, _) = capture_case(&mut make(), 2, 3, false, false);
        assert!(refused(r), "more targets than outputs: {r:?}");
    }
    let (r, written) = capture_case(&mut b, 2, 1, false, false);
    assert_eq!(r, Ok(()), "the rules kept");
    assert_eq!(written, floats(&[0.0f32, 1.0].repeat(4)));
    ok(&mut b);
}

/// One capture of [`captures_that_break_a_rule_are_refused`]: the quad's four corners as points, by a
/// program writing `outputs` one-float location outputs (output i writes i), into `targets` buffers
/// of 64 bytes, rasterising or not, inside a pass or not. The call names the first target's end as indices,
/// which a draw without indices ignores. Its answer, and the first 32 bytes of the first target after it.
fn capture_case<B: Gpu>(
    b: &mut B,
    outputs: u32,
    targets: u32,
    rasterize: bool,
    in_pass: bool,
) -> (Result<(), GpuError>, Vec<u8>) {
    let fields: String = (0..outputs)
        .map(|i| format!(", @location({i}) o{i}: f32"))
        .collect();
    let writes: String = (0..outputs).map(|i| format!("v.o{i} = {i}.0; ")).collect();
    let source = format!(
        "struct V {{ @builtin(position) p: vec4<f32>{fields} }}
        @vertex fn vs(@location(0) p: vec2<f32>) -> V {{
            var v: V; v.p = vec4<f32>(p, 0.5, 1.0); {writes}return v;
        }}"
    );
    let vb = buffer(b, 32, BufferUsage::VERTEX | BufferUsage::COPY_DST);
    b.write_buffer(&vb, 0, &floats(&QUAD), WriteMode::Discard);
    let usage = BufferUsage::CAPTURE | BufferUsage::COPY_SRC;
    let made: Vec<B::Buffer> = (0..targets.max(1)).map(|_| buffer(b, 64, usage)).collect();
    let ranges: Vec<BufferRange<&B::Buffer>> = made[..targets as usize]
        .iter()
        .map(|buffer| BufferRange {
            buffer,
            offset: 0,
            size: 64,
        })
        .collect();
    let v = shader(b, &source, "vs", ShaderStage::Vertex);
    let p = b
        .create_program(&Program::Render {
            vertex: &v,
            fragment: None,
        })
        .expect("create_program");
    let rs = raster(b, CullMode::None);
    let vl = positions(b);
    let bl = blend(b, opaque());
    let ds = depth_test(b, None, false);
    let vp = viewport(2, 2);
    let streams = [Some(VertexBinding {
        buffer: &vb,
        offset: 0,
    })];
    let call = DrawCall {
        program: &p,
        blend: &bl,
        depth_stencil: &ds,
        raster: &rs,
        vertex_layout: &vl,
        bindings: [None; MAX_BINDING_SETS],
        vertex_buffers: &streams,
        index: Some(IndexBinding {
            buffer: &made[0],
            offset: 64,
            format: IndexFormat::U32,
        }),
        topology: Topology::PointList,
        restart: false,
        viewports: &vp,
        scissors: &[],
        blend_constant: [0; 4],
        stencil_reference: [0; 2],
        immediates: &[],
        range: once(4),
    };
    let (_t, view) = rgba8_target(b, 2);
    if in_pass {
        b.begin_pass(&color_pass::<B>(&view, LoadOp::Clear([0; 4])));
    }
    let r = b.capture_vertices(&call, &ranges, rasterize);
    if in_pass {
        b.end_pass();
    }
    let written = match r {
        Ok(()) => read_buffer(b, &made[0], 0, 32),
        Err(_) => Vec::new(),
    };
    (r, written)
}

/// Copies between two subresources of one texture are not copies within one subresource: they
/// move their texels and take no `CopyWithinTexture` detour. A 4 by 4 `rgba8unorm` texture of three
/// layers and two levels: level 0's layer 0 into layers 2 and 1, layer 1 into layer 0 (2 by 2 regions,
/// each from (0, 0) to (2, 2)), and layer 0 of level 0 into level 1.
pub fn copies_between_subresources_of_one_texture_take_no_detour<B: Gpu>(mut b: B) {
    needs(&b, Format::Rgba8Unorm, FormatUse::COPY_OUT);
    let t = texture(
        &mut b,
        Format::Rgba8Unorm,
        (4, 4),
        3,
        2,
        TextureUsage::COPY_SRC | TextureUsage::COPY_DST,
    );
    let held = [pattern(64, 3), pattern(64, 101), pattern(64, 55)];
    for (layer, bytes) in held.iter().enumerate() {
        b.write_texture(
            &region(&t, 0, layer as u32, 0, 0),
            extent(4, 4, 1),
            bytes,
            16,
            4,
            WriteMode::Ordered,
        );
    }
    let before = b.slow_paths().counts[SlowPath::CopyWithinTexture as usize];
    // (source layer, destination layer, destination level, destination origin)
    for (from, to, mip, at) in [(0, 2, 0, 2), (0, 1, 0, 2), (1, 0, 0, 2), (0, 0, 1, 0)] {
        b.copy_texture(
            &region(&t, 0, from, 0, 0),
            &region(&t, mip, to, at, at),
            extent(2, 2, 1),
        );
    }
    assert_eq!(
        b.slow_paths().counts[SlowPath::CopyWithinTexture as usize],
        before,
        "a copy between subresources taken as one within a subresource"
    );
    // Texel (x, y) of a layer's level 0 is at 16 * y + 4 * x.
    let texel = |bytes: &[u8], x: usize, y: usize| bytes[16 * y + 4 * x..][..4].to_vec();
    // Layers 2 and 1 took layer 0's top left at (2, 2); then layer 0 took that layer 1's top left, which
    // the first copy left as it was.
    let mut layer1 = held[1].clone();
    let mut layer2 = held[2].clone();
    let mut layer0 = held[0].clone();
    for (x, y) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
        layer1[16 * (y + 2) + 4 * (x + 2)..][..4].copy_from_slice(&texel(&held[0], x, y));
        layer2[16 * (y + 2) + 4 * (x + 2)..][..4].copy_from_slice(&texel(&held[0], x, y));
        layer0[16 * (y + 2) + 4 * (x + 2)..][..4].copy_from_slice(&texel(&held[1], x, y));
    }
    let got = |b: &mut B, layer, mip, side| {
        read_texture(b, region(&t, mip, layer, 0, 0), extent(side, side, 1), 4)
    };
    assert_eq!(got(&mut b, 1, 0, 4), layer1, "layer 1");
    assert_eq!(got(&mut b, 2, 0, 4), layer2, "layer 2");
    assert_eq!(got(&mut b, 0, 0, 4), layer0, "layer 0");
    let level1: Vec<u8> = [(0, 0), (1, 0), (0, 1), (1, 1)]
        .iter()
        .flat_map(|&(x, y)| texel(&layer0, x, y))
        .collect();
    assert_eq!(got(&mut b, 0, 1, 2), level1, "level 1");
    ok(&mut b);
}

/// A copy between two regions of one subresource that do not overlap, as Vulkan and OpenGL allow
/// (a back end whose API refuses it copies through a buffer, `CopyWithinTexture`): the right half
/// of a 4 by 2 texture takes the left half's texels, which stay.
pub fn a_copy_within_one_subresource_moves_the_region<B: Gpu>(mut b: B) {
    needs(&b, Format::Rgba8Unorm, FormatUse::COPY_OUT);
    copy_within_one_subresource(&mut b, Format::Rgba8Unorm, 4, pattern(32, 9));
}

/// The same within one level of a 3D texture, whose one subresource holds every slice: the left
/// half of slice 0 of a 4 by 2 by 2 `rgba8unorm` texture onto the right half of slice 1 (the
/// source region naming layer 3, which a 3D texture ignores); and
/// within one level of each compressed format the back end samples and copies out, whole blocks
/// moved: the left column of blocks of a texture two blocks wide and high onto its right column.
pub fn a_copy_within_one_3d_or_compressed_subresource_moves_the_region<B: Gpu>(mut b: B) {
    needs(&b, Format::Rgba8Unorm, FormatUse::COPY_OUT);
    let t = b
        .create_texture(&TextureDesc {
            dimension: TextureDimension::D3,
            format: Format::Rgba8Unorm,
            width: 4,
            height: 2,
            depth_or_layers: 2,
            mip_levels: 1,
            samples: 1,
            usage: TextureUsage::COPY_SRC | TextureUsage::COPY_DST,
            cube: false,
            reinterpret: false,
        })
        .expect("create_texture");
    let bytes = pattern(64, 5);
    b.write_texture(
        &region(&t, 0, 0, 0, 0),
        extent(4, 2, 2),
        &bytes,
        16,
        2,
        WriteMode::Ordered,
    );
    let mut to = region(&t, 0, 0, 2, 0);
    to.origin.z = 1;
    // A region's layer is ignored for 3D: the source's 3 names no other subresource.
    b.copy_texture(&region(&t, 0, 3, 0, 0), &to, extent(2, 2, 1));
    let got = read_texture(&mut b, region(&t, 0, 0, 0, 0), extent(4, 2, 2), 4);
    let mut expected = bytes;
    for y in 0..2 {
        expected.copy_within(y * 16..y * 16 + 8, 32 + y * 16 + 8);
    }
    assert_eq!(got, expected, "3D");
    ok(&mut b);
    for format in [
        Format::Bc1RgbaUnorm,
        Format::Bc7RgbaUnorm,
        Format::Etc2Rgba8Unorm,
        Format::Astc4x4Unorm,
    ] {
        if !b.caps().formats.uses[format as usize].contains(FormatUse::SAMPLE | FormatUse::COPY_OUT)
        {
            continue;
        }
        let (w, h, size) = wcontainers_gpu::format::FORMAT_FACTS[format as usize].block;
        let t = texture(
            &mut b,
            format,
            (2 * w, 2 * h),
            1,
            1,
            TextureUsage::COPY_SRC | TextureUsage::COPY_DST,
        );
        let bytes = pattern(4 * size as usize, 11);
        b.write_texture(
            &region(&t, 0, 0, 0, 0),
            extent(2 * w, 2 * h, 1),
            &bytes,
            2 * size,
            2,
            WriteMode::Ordered,
        );
        b.copy_texture(
            &region(&t, 0, 0, 0, 0),
            &region(&t, 0, 0, w, 0),
            extent(w, 2 * h, 1),
        );
        let got = read(
            &mut b,
            &ReadSource::Texture {
                region: region(&t, 0, 0, 0, 0),
                extent: extent(2 * w, 2 * h, 1),
            },
            bytes.len(),
        );
        let (row, block) = (2 * size as usize, size as usize);
        let mut expected = bytes;
        for y in 0..2 {
            expected.copy_within(y * row..y * row + block, y * row + block);
        }
        assert_eq!(got, expected, "{format:?}");
        ok(&mut b);
    }
}

/// Reads and writes stencil regions that each differ from the whole level in one field, and states every texel.
pub fn stencil_copies_take_each_field_of_their_own_region<B: Gpu>(mut b: B) {
    // A 4 by 4 stencil of `stencil8`, and the stencil of `depth24plus-stencil8`, holds 16 distinct values;
    // each region (3 by 4 from x 0, 4 by 3 from y 0, 3 by 4 from x 1, 4 by 3 from y 1) reads back as its own
    // texels, then a buffer of other values copied into it changes those texels alone.
    const N: u32 = 4;
    let regions = [(0, 0, 3, 4), (0, 0, 4, 3), (1, 0, 3, 4), (0, 1, 4, 3)];
    let held: Vec<u8> = (0..N * N).map(|i| (i * 7 + 3) as u8).collect();
    for format in [Format::Stencil8, Format::Depth24PlusStencil8] {
        if !b.caps().formats.uses[format as usize].contains(FormatUse::COPY_OUT) {
            continue;
        }
        let t = texture(
            &mut b,
            format,
            (N, N),
            1,
            1,
            TextureUsage::COPY_SRC | TextureUsage::COPY_DST,
        );
        let at = |x, y| TextureRegion {
            stencil: true,
            ..region(&t, 0, 0, x, y)
        };
        for &(x, y, w, h) in &regions {
            b.write_texture(&at(0, 0), extent(N, N, 1), &held, N, N, WriteMode::Ordered);
            let got = read_texture(&mut b, at(x, y), extent(w, h, 1), 1);
            let want: Vec<u8> = (y..y + h)
                .flat_map(|row| (x..x + w).map(move |column| (row, column)))
                .map(|(row, column)| held[(row * N + column) as usize])
                .collect();
            assert_eq!(
                got, want,
                "{format:?} stencil read from ({x}, {y}), {w} by {h}"
            );
            let written: Vec<u8> = (0..w * h).map(|i| 200 + i as u8).collect();
            let src = buffer(
                &mut b,
                u64::from(w * h),
                BufferUsage::COPY_SRC | BufferUsage::COPY_DST,
            );
            b.write_buffer(&src, 0, &written, WriteMode::Ordered);
            b.copy_buffer_to_texture(
                &CopyBufferTexture {
                    buffer: &src,
                    offset: 0,
                    row_pitch: w,
                    rows_per_layer: h,
                },
                &at(x, y),
                extent(w, h, 1),
            );
            let got = read_texture(&mut b, at(0, 0), extent(N, N, 1), 1);
            let want: Vec<u8> = (0..N * N)
                .map(|i| {
                    let (row, column) = (i / N, i % N);
                    if (x..x + w).contains(&column) && (y..y + h).contains(&row) {
                        written[((row - y) * w + column - x) as usize]
                    } else {
                        held[i as usize]
                    }
                })
                .collect();
            assert_eq!(
                got, want,
                "{format:?} stencil written to ({x}, {y}), {w} by {h}"
            );
        }
    }
    ok(&mut b);
}

/// Stencil writes and reads land in the level and layer they name, and programs read them there:
/// a 4 by 4 texture of two levels and two layers, of `stencil8` and of `depth24plus-stencil8` where
/// the back end copies it out, each subresource's stencil written with bytes of its own; then a
/// buffer copied into both layers of level 1 in one copy. Each subresource's stencil reads back as
/// its last bytes, and where the format samples, a program loading the texel at (1, 1) of each
/// subresource through a stencil view of every level and layer reads it (as red over 255).
pub fn stencil_writes_land_in_the_level_and_layer_they_name<B: Gpu>(mut b: B) {
    const LOAD: &str = "
@group(0) @binding(37) var t: texture_2d_array<u32>;
@fragment fn fs(@builtin(position) at: vec4<f32>) -> @location(0) vec4<f32> {
    let k = min(i32(at.x), 3);
    return vec4<f32>(f32(textureLoad(t, vec2<i32>(1, 1), k % 2, k / 2).r) / 255.0, 0.0, 0.0, 1.0);
}
";
    for format in [Format::Stencil8, Format::Depth24PlusStencil8] {
        let uses = b.caps().formats.uses[format as usize];
        if !uses.contains(FormatUse::COPY_OUT) {
            continue;
        }
        let usage = TextureUsage::COPY_SRC | TextureUsage::COPY_DST | TextureUsage::SAMPLE;
        let t = texture(&mut b, format, (4, 4), 2, 2, usage);
        let side = |mip: u32| 4u32 >> mip;
        let at = |mip, layer| TextureRegion {
            stencil: true,
            ..region(&t, mip, layer, 0, 0)
        };
        let mut held = [[Vec::new(), Vec::new()], [Vec::new(), Vec::new()]];
        for mip in 0..2u32 {
            for layer in 0..2u32 {
                let n = side(mip) * side(mip);
                let bytes = pattern(n as usize, (16 * mip + 4 * layer + 1) as u8);
                b.write_texture(
                    &at(mip, layer),
                    extent(side(mip), side(mip), 1),
                    &bytes,
                    side(mip),
                    side(mip),
                    WriteMode::Ordered,
                );
                held[mip as usize][layer as usize] = bytes;
            }
        }
        let copied = pattern(8, 200);
        let src = buffer(&mut b, 8, BufferUsage::COPY_SRC | BufferUsage::COPY_DST);
        b.write_buffer(&src, 0, &copied, WriteMode::Ordered);
        b.copy_buffer_to_texture(
            &CopyBufferTexture {
                buffer: &src,
                offset: 0,
                row_pitch: 2,
                rows_per_layer: 2,
            },
            &at(1, 0),
            extent(2, 2, 2),
        );
        held[1] = [copied[..4].to_vec(), copied[4..].to_vec()];
        for mip in 0..2u32 {
            for layer in 0..2u32 {
                assert_eq!(
                    read_texture(&mut b, at(mip, layer), extent(side(mip), side(mip), 1), 1),
                    held[mip as usize][layer as usize],
                    "{format:?} level {mip}, layer {layer}"
                );
            }
        }
        if uses.contains(FormatUse::SAMPLE) {
            let v = b
                .create_view(
                    &t,
                    &TextureViewDesc {
                        format,
                        dimension: ViewDimension::D2Array,
                        base_mip: 0,
                        mip_count: 2,
                        base_layer: 0,
                        layer_count: 2,
                        stencil: true,
                    },
                )
                .expect("create_view");
            let got = drawn_row(&mut b, &format!("{ROW_VS}{LOAD}"), 37, &v, false);
            let want: Vec<u8> = (0..4usize)
                .flat_map(|k| {
                    let (mip, layer) = (k / 2, k % 2);
                    let texel = held[mip][layer][side(mip as u32) as usize + 1];
                    [texel, 0, 0, 255]
                })
                .collect();
            assert_eq!(got[..16], want, "{format:?} loaded through a stencil view");
        }
        ok(&mut b);
    }
}

/// The same for the depth and stencil formats a back end copies out, each written with values a
/// draw writes exactly (float depth in eighths, 16-bit depth and stencil any), 24-bit depth and the
/// formats with both, each aspect read back: a back end whose API copies these only between
/// subresources goes through a temporary texture of the same format, counted `CopyWithinTexture`.
pub fn a_copy_within_one_depth_or_stencil_subresource_moves_the_region<B: Gpu>(mut b: B) {
    let depth32 = (0..8u32)
        .flat_map(|i| (i as f32 / 8.0).to_le_bytes())
        .collect();
    let depth16 = (0..8u16)
        .flat_map(|i| (i * 9000 + 7).to_le_bytes())
        .collect();
    for (format, texel, bytes) in [
        (Format::Depth32Float, 4, depth32),
        (Format::Depth16Unorm, 2, depth16),
        (Format::Stencil8, 1, pattern(8, 3)),
    ] {
        if b.caps().formats.uses[format as usize].contains(FormatUse::COPY_OUT) {
            copy_within_one_subresource(&mut b, format, texel, bytes);
        }
    }
    for format in [
        Format::Depth24Plus,
        Format::Depth24PlusStencil8,
        Format::Depth32FloatStencil8,
    ] {
        if b.caps().formats.uses[format as usize].contains(FormatUse::COPY_OUT) {
            copy_within_one_depth_subresource(&mut b, format);
        }
    }
}

/// The 24-bit depth words [`copy_within_one_depth_subresource`] writes, the copied ones first in each row: words
/// whose value a read or copy taking the nearest word to a sampled float gets one off on a device that samples
/// stored c as c (2^-24 + 2^-47) rounded (llvmpipe, lavapipe), beside others spread between.
const DEPTH24_COPIED: [u32; 8] = [
    0x7f_ffff, 0xc0_0000, 0x12_3456, 0x55_5555, 0x80_0001, 0x7f_fffe, 0xab_cdef, 0x00_8001,
];

/// As [`copy_within_one_subresource`] for a format whose depth reads back as a value, not its
/// bytes, and whose one copy moves its stencil too where it has one: depth written and read in
/// eighths ([`DEPTH24_COPIED`]'s words for 24-bit depth), stencil any. 24-bit depth reads back as
/// the word written where the back end stores it as 24-bit unorm ([`Features::DEPTH24_UNORM`]),
/// otherwise within one step of 2^-24 (it is stored as a float). A failure names every texel that
/// came back otherwise.
fn copy_within_one_depth_subresource<B: Gpu>(b: &mut B, format: Format) {
    let has_stencil = format != Format::Depth24Plus;
    // Level 1 and layer 1 of an 8 by 4 texture of two levels and two layers: 4 by 2.
    let t = texture(
        b,
        format,
        (8, 4),
        2,
        2,
        TextureUsage::COPY_SRC | TextureUsage::COPY_DST,
    );
    let aspect = |stencil| TextureRegion {
        stencil,
        ..region(&t, 1, 1, 0, 0)
    };
    let eighth = |i: usize| i as f64 / 8.0;
    let unorm24 = matches!(format, Format::Depth24Plus | Format::Depth24PlusStencil8);
    let depth: Vec<u8> = (0..8)
        .flat_map(|i| {
            let mut texel = [0; 4];
            if unorm24 {
                texel[..3].copy_from_slice(&DEPTH24_COPIED[i].to_le_bytes()[..3]);
            } else {
                encode_depth(format, eighth(i), &mut texel);
            }
            texel
        })
        .collect();
    let stencil = pattern(8, 5);
    b.write_texture(
        &aspect(false),
        extent(4, 2, 1),
        &depth,
        16,
        2,
        WriteMode::Ordered,
    );
    if has_stencil {
        b.write_texture(
            &aspect(true),
            extent(4, 2, 1),
            &stencil,
            4,
            2,
            WriteMode::Ordered,
        );
    }
    b.copy_texture(
        &region(&t, 1, 1, 0, 0),
        &region(&t, 1, 1, 2, 0),
        extent(2, 2, 1),
    );
    // Texel i holds what texel `from(i)` held: the right half of each row takes its left half.
    let from = |i: usize| if i % 4 >= 2 { i - 2 } else { i };
    let got = read_texture(b, aspect(false), extent(4, 2, 1), 4);
    let stored_unorm24 = b.caps().features.contains(Features::DEPTH24_UNORM);
    let step = if unorm24 && !stored_unorm24 {
        1.0 / 16_777_215.0
    } else {
        0.0
    };
    let mut wrong = Vec::new();
    for i in 0..8 {
        let g = decode_depth(format, &got[i * 4..i * 4 + 4]);
        // The value written, as its format holds it.
        let e = decode_depth(format, &depth[from(i) * 4..from(i) * 4 + 4]);
        if (g - e).abs() > step {
            wrong.push(format!("texel {i}: {g}, not {e}"));
        }
    }
    assert!(wrong.is_empty(), "{format:?} depth: {wrong:?}");
    if has_stencil {
        let got = read_texture(b, aspect(true), extent(4, 2, 1), 1);
        let expected: Vec<u8> = (0..8).map(|i| stencil[from(i)]).collect();
        assert_eq!(got, expected, "{format:?} stencil");
    }
    ok(b);
}

/// Writes level 1 of layer 1 (4 by 2) of an 8 by 4 texture of `format` with two levels and two
/// layers, copies its left half onto its right half, and reads back the left half twice; layer 0
/// of that level, written with the same bytes, keeps them.
fn copy_within_one_subresource<B: Gpu>(b: &mut B, format: Format, texel: u32, bytes: Vec<u8>) {
    // Level 1 and layer 1 of an 8 by 4 texture of two levels and two layers: 4 by 2.
    let t = texture(
        b,
        format,
        (8, 4),
        2,
        2,
        TextureUsage::COPY_SRC | TextureUsage::COPY_DST,
    );
    for layer in [0, 1] {
        b.write_texture(
            &region(&t, 1, layer, 0, 0),
            extent(4, 2, 1),
            &bytes,
            4 * texel,
            2,
            WriteMode::Ordered,
        );
    }
    b.copy_texture(
        &region(&t, 1, 1, 0, 0),
        &region(&t, 1, 1, 2, 0),
        extent(2, 2, 1),
    );
    let kept = read_texture(b, region(&t, 1, 0, 0, 0), extent(4, 2, 1), texel as usize);
    assert_eq!(kept, bytes, "{format:?} level 1, layer 0 kept");
    let got = read_texture(b, region(&t, 1, 1, 0, 0), extent(4, 2, 1), texel as usize);
    let (row, half) = (4 * texel as usize, 2 * texel as usize);
    let mut expected = bytes;
    for y in 0..2 {
        expected.copy_within(y * row..y * row + half, y * row + half);
    }
    assert_eq!(got, expected, "{format:?}");
    ok(b);
}

/// A copy between two depth or stencil textures of a region as wide as the level but not as high,
/// or as high but not as wide, moves that region alone: rows 1 and 2 of a 4 by 4 source into rows
/// 2 and 3 of a destination, then columns 1 and 2 into columns 0 and 1. Every destination texel
/// outside the region keeps its own value, each aspect. Depth is written as in
/// `copy_within_one_depth_subresource` (24-bit words within one step of 2^-24 where the back end
/// stores them as floats); stencil and the other depth formats exactly.
pub fn copies_of_whole_rows_or_columns_of_depth_or_stencil_move_only_them<B: Gpu>(mut b: B) {
    for format in [
        Format::Depth32Float,
        Format::Depth16Unorm,
        Format::Stencil8,
        Format::Depth24Plus,
        Format::Depth24PlusStencil8,
        Format::Depth32FloatStencil8,
    ] {
        if !b.caps().formats.uses[format as usize].contains(FormatUse::COPY_OUT) {
            continue;
        }
        for (from, to, size) in [((0, 1), (0, 2), (4, 2)), ((1, 0), (0, 0), (2, 4))] {
            copy_part_between_depth_or_stencil_textures(&mut b, format, from, to, size);
        }
    }
}

/// One copy of [`copies_of_whole_rows_or_columns_of_depth_or_stencil_move_only_them`]: `size`
/// texels from `from` in the source to `to` in the destination, both 4 by 4 of `format`.
fn copy_part_between_depth_or_stencil_textures<B: Gpu>(
    b: &mut B,
    format: Format,
    from: (u32, u32),
    to: (u32, u32),
    size: (u32, u32),
) {
    const N: u32 = 4;
    let (has_depth, has_stencil) = (
        format != Format::Stencil8,
        matches!(
            format,
            Format::Stencil8 | Format::Depth24PlusStencil8 | Format::Depth32FloatStencil8
        ),
    );
    let usage = TextureUsage::COPY_SRC | TextureUsage::COPY_DST;
    let src = texture(b, format, (N, N), 1, 1, usage);
    let dst = texture(b, format, (N, N), 1, 1, usage);
    fn at<B: Gpu>(t: &B::Texture, (x, y): (u32, u32), stencil: bool) -> TextureRegion<'_, B> {
        TextureRegion {
            stencil,
            ..region(t, 0, 0, x, y)
        }
    }
    let depth_texel = if format == Format::Depth16Unorm { 2 } else { 4 };
    // The depth word of texel i of the source (seed 0) or the destination (seed 1).
    let word = |i: u32, seed: u32| match format {
        Format::Depth16Unorm => i * 4000 + 7 + seed * 1000,
        Format::Depth24Plus | Format::Depth24PlusStencil8 => {
            (i * 0x0f_1e2d + seed * 0x77_7777 + 0x12) & 0xff_ffff
        }
        _ => ((2 * i + seed) as f32 / 32.0).to_bits(),
    };
    let depth = |seed| -> Vec<u8> {
        (0..N * N)
            .flat_map(|i| word(i, seed).to_le_bytes()[..depth_texel].to_vec())
            .collect()
    };
    let stencil = |seed: u8| pattern((N * N) as usize, seed);
    for (t, seed) in [(&src, 0u8), (&dst, 1u8)] {
        if has_depth {
            b.write_texture(
                &at::<B>(t, (0, 0), false),
                extent(N, N, 1),
                &depth(u32::from(seed)),
                N * depth_texel as u32,
                N,
                WriteMode::Ordered,
            );
        }
        if has_stencil {
            b.write_texture(
                &at::<B>(t, (0, 0), true),
                extent(N, N, 1),
                &stencil(5 + 100 * seed),
                N,
                N,
                WriteMode::Ordered,
            );
        }
    }
    b.copy_texture(
        &region(&src, 0, 0, from.0, from.1),
        &region(&dst, 0, 0, to.0, to.1),
        extent(size.0, size.1, 1),
    );
    // Where destination texel i's value comes from: the source texel copied onto it, or itself.
    let origin = |i: u32| {
        let (x, y) = (i % N, i / N);
        let inside = (to.0..to.0 + size.0).contains(&x) && (to.1..to.1 + size.1).contains(&y);
        match inside {
            true => (0, (y - to.1 + from.1) * N + x - to.0 + from.0),
            false => (1, i),
        }
    };
    let what = format!("{format:?}, {size:?} from {from:?} to {to:?}");
    if has_depth {
        let got = read_texture(
            b,
            at::<B>(&dst, (0, 0), false),
            extent(N, N, 1),
            depth_texel,
        );
        let unorm24 = matches!(format, Format::Depth24Plus | Format::Depth24PlusStencil8);
        let step = if unorm24 && !b.caps().features.contains(Features::DEPTH24_UNORM) {
            1.0 / 16_777_215.0
        } else {
            0.0
        };
        let mut wrong = Vec::new();
        for i in 0..N * N {
            let (seed, texel) = origin(i);
            let at = i as usize * depth_texel;
            let g = decode_depth(format, &got[at..at + depth_texel]);
            let e = decode_depth(format, &word(texel, seed).to_le_bytes());
            if (g - e).abs() > step {
                wrong.push(format!("texel {i}: {g}, not {e}"));
            }
        }
        assert!(wrong.is_empty(), "{what} depth: {wrong:?}");
    }
    if has_stencil {
        let got = read_texture(b, at::<B>(&dst, (0, 0), true), extent(N, N, 1), 1);
        let held = [stencil(5), stencil(105)];
        let expected: Vec<u8> = (0..N * N)
            .map(|i| {
                let (seed, texel) = origin(i);
                held[seed as usize][texel as usize]
            })
            .collect();
        assert_eq!(got, expected, "{what} stencil");
    }
    ok(b);
}

/// A typed buffer read through a storage buffer (`TexelBufferRoute::Storage`): a read-only storage
/// buffer of words at its texture slot's binding, bound from an aligned offset, read by a fragment
/// program with the view's place in the bound range and its length from the fragment stage's
/// helper constants (`HelperValue::TexelBufferView`). An `rgba8unorm` view of three elements from
/// byte 8: pixels 0 to 2 read them, pixel 3 reads past the length, zero, though the bound range
/// holds a fourth element. Runs where fragment programs read storage buffers.
pub fn typed_buffers_through_storage_read_their_views_place_and_length<B: Gpu>(mut b: B) {
    if b.caps().limits.storage_buffers_per_stage == 0 {
        return;
    }
    const VIEW: &str = "
    @group(0) @binding(33) var<storage> texels: array<u32>;
    @group(3) @binding(12) var<uniform> view: vec4<u32>;
    @vertex fn vs(@location(0) p: vec2<f32>) -> @builtin(position) vec4<f32> {
        return vec4<f32>(p, 0.5, 1.0);
    }
    @fragment fn fs(@builtin(position) at: vec4<f32>) -> @location(0) vec4<f32> {
        let i = u32(at.x);
        if i >= view.y {
            return vec4<f32>(0.0);
        }
        let w = texels[view.x / 4u + i];
        return vec4<f32>(vec4<u32>(w, w >> 8u, w >> 16u, w >> 24u) & vec4<u32>(255u)) / 255.0;
    }
    ";
    let element = |i: u8| [16 * (i + 1), 255 - 16 * i, 7, 200];
    let from = u64::from(b.caps().limits.min_storage_offset_alignment);
    let data = buffer(
        &mut b,
        from + 64,
        BufferUsage::STORAGE | BufferUsage::COPY_DST,
    );
    let mut bytes = vec![0xee; 8];
    bytes.extend((0..4).flat_map(element));
    b.write_buffer(&data, from, &bytes, WriteMode::Discard);
    let uniforms = buffer(&mut b, 16, BufferUsage::UNIFORM | BufferUsage::COPY_DST);
    let words: Vec<u8> = [8u32, 3, 0, 0]
        .iter()
        .flat_map(|w| w.to_le_bytes())
        .collect();
    b.write_buffer(&uniforms, 0, &words, WriteMode::Discard);
    let set = b
        .create_binding_set(&[BindingEntry {
            binding: 33,
            stages: StageSet::FRAGMENT,
            resource: BindingResource::StorageBuffer {
                range: BufferRange {
                    buffer: &data,
                    offset: from,
                    size: 32,
                },
                writable: false,
            },
        }])
        .expect("create_binding_set");
    let helpers = b
        .create_binding_set(&[BindingEntry {
            binding: ShaderStage::Fragment.helper_binding(),
            stages: StageSet::FRAGMENT,
            resource: BindingResource::UniformBuffer(BufferRange {
                buffer: &uniforms,
                offset: 0,
                size: 16,
            }),
        }])
        .expect("create_binding_set");
    let out = texture(
        &mut b,
        Format::Rgba8Unorm,
        (4, 1),
        1,
        1,
        TextureUsage::RENDER | TextureUsage::COPY_SRC,
    );
    let ov = view(&mut b, &out, Format::Rgba8Unorm);
    let vb = quad(&mut b);
    let p = program(&mut b, VIEW, "vs", "fs");
    let rs = raster(&mut b, CullMode::None);
    let vl = positions(&mut b);
    b.begin_pass(&color_pass::<B>(&ov, LoadOp::Clear([0; 4])));
    let streams = [Some(VertexBinding {
        buffer: &vb,
        offset: 0,
    })];
    draw_into(
        &mut b,
        &p,
        &rs,
        &vl,
        [Some(&set), None, None, Some(&helpers)],
        &streams,
        Topology::TriangleStrip,
        once(4),
        (4, 1),
    );
    b.end_pass();
    let got = read_texture(&mut b, region(&out, 0, 0, 0, 0), extent(4, 1, 1), 4);
    let mut expected: Vec<u8> = (0..3).flat_map(element).collect();
    expected.extend([0; 4]);
    assert_close(&got, &expected, 1, 4, 4);
    ok(&mut b);
}

/// A typed buffer read through a texture (`TexelBufferRoute::Texture`): the buffer copied into a
/// 2D texture of the view's format `TEXEL_BUFFER_TEXTURE_WIDTH` texels wide, element e counted from
/// the buffer's start at texel (e % width, e / width), and the view's place from the fragment
/// helper constants. An `r32uint` buffer of 2100 elements, a view from byte 16, read at view
/// elements 0, 1, 2043, 2044 and 2095 (buffer elements 4, 5, 2047, 2048 and 2099).
pub fn typed_buffers_through_a_texture_lie_2048_elements_to_a_row<B: Gpu>(mut b: B) {
    needs(&b, Format::R32Uint, FormatUse::SAMPLE);
    needs(
        &b,
        Format::Rgba32Uint,
        FormatUse::RENDER | FormatUse::COPY_OUT,
    );
    const ELEMENTS: u32 = 2100;
    const READ: [u32; 5] = [0, 1, 2043, 2044, 2095];
    const TEXELS: &str = "
    @group(0) @binding(32) var texels: texture_2d<u32>;
    @group(3) @binding(12) var<uniform> view: vec4<u32>;
    @vertex fn vs(@location(0) p: vec2<f32>) -> @builtin(position) vec4<f32> {
        return vec4<f32>(p, 0.5, 1.0);
    }
    @fragment fn fs(@builtin(position) at: vec4<f32>) -> @location(0) vec4<u32> {
        var read = array<u32, 5>(0u, 1u, 2043u, 2044u, 2095u);
        let e = view.x / 4u + read[u32(at.x)];
        return vec4<u32>(textureLoad(texels, vec2<u32>(e % 2048u, e / 2048u), 0).x, e, 0u, 1u);
    }
    ";
    let width = TEXEL_BUFFER_TEXTURE_WIDTH;
    let element = |e: u32| e * 7 + 3;
    let bytes: Vec<u8> = (0..ELEMENTS)
        .flat_map(|e| element(e).to_le_bytes())
        .collect();
    let src = buffer(
        &mut b,
        bytes.len() as u64,
        BufferUsage::COPY_SRC | BufferUsage::COPY_DST,
    );
    b.write_buffer(&src, 0, &bytes, WriteMode::Discard);
    let tex = texture(
        &mut b,
        Format::R32Uint,
        (width, ELEMENTS.div_ceil(width)),
        1,
        1,
        TextureUsage::COPY_DST | TextureUsage::SAMPLE,
    );
    for (first, count) in [(0, width), (width, ELEMENTS - width)] {
        b.copy_buffer_to_texture(
            &CopyBufferTexture {
                buffer: &src,
                offset: u64::from(first) * 4,
                row_pitch: width * 4,
                rows_per_layer: 1,
            },
            &region(&tex, 0, 0, 0, first / width),
            extent(count, 1, 1),
        );
    }
    let uniforms = buffer(&mut b, 16, BufferUsage::UNIFORM | BufferUsage::COPY_DST);
    let words: Vec<u8> = [16u32, ELEMENTS - 4, 0, 0]
        .iter()
        .flat_map(|w| w.to_le_bytes())
        .collect();
    b.write_buffer(&uniforms, 0, &words, WriteMode::Discard);
    let tv = view(&mut b, &tex, Format::R32Uint);
    let set = b
        .create_binding_set(&[BindingEntry {
            binding: 32,
            stages: StageSet::FRAGMENT,
            resource: BindingResource::Texture(&tv),
        }])
        .expect("create_binding_set");
    let helpers = b
        .create_binding_set(&[BindingEntry {
            binding: ShaderStage::Fragment.helper_binding(),
            stages: StageSet::FRAGMENT,
            resource: BindingResource::UniformBuffer(BufferRange {
                buffer: &uniforms,
                offset: 0,
                size: 16,
            }),
        }])
        .expect("create_binding_set");
    let out = texture(
        &mut b,
        Format::Rgba32Uint,
        (READ.len() as u32, 1),
        1,
        1,
        TextureUsage::RENDER | TextureUsage::COPY_SRC,
    );
    let ov = view(&mut b, &out, Format::Rgba32Uint);
    let vb = quad(&mut b);
    let p = program(&mut b, TEXELS, "vs", "fs");
    let rs = raster(&mut b, CullMode::None);
    let vl = positions(&mut b);
    b.begin_pass(&color_pass::<B>(&ov, LoadOp::Clear([0; 4])));
    let streams = [Some(VertexBinding {
        buffer: &vb,
        offset: 0,
    })];
    draw_into(
        &mut b,
        &p,
        &rs,
        &vl,
        [Some(&set), None, None, Some(&helpers)],
        &streams,
        Topology::TriangleStrip,
        once(4),
        (READ.len() as u32, 1),
    );
    b.end_pass();
    let got = read_texture(
        &mut b,
        region(&out, 0, 0, 0, 0),
        extent(READ.len() as u32, 1, 1),
        16,
    );
    let expected: Vec<u8> = READ
        .iter()
        .flat_map(|&r| [element(r + 4), r + 4, 0, 1])
        .flat_map(u32::to_le_bytes)
        .collect();
    assert_eq!(got, expected);
    ok(&mut b);
}

/// Every vertex format is taken by every back end and reads its element (a back end whose API lacks
/// one converts it itself, `VertexFormatConverted`): one element, at attribute offset 12 of a stride
/// of 28 whose first bytes are filler, read as a `vec4` of the format's number type by a one-pixel
/// quad and written to an `rgba32` target of that type. Missing components read 0, 0 and 1 (the
/// integer 1 for integer formats). Normalised values are held within 2^-20, the others exactly, and
/// the packed floats' infinities and NaNs read as such.
pub fn every_vertex_format_reads_its_element<B: Gpu>(mut b: B) {
    use VertexFormat::*;
    const FORMATS: [VertexFormat; 53] = [
        Uint8x1,
        Uint8x2,
        Uint8x3,
        Uint8x4,
        Sint8x1,
        Sint8x2,
        Sint8x3,
        Sint8x4,
        Unorm8x1,
        Unorm8x2,
        Unorm8x3,
        Unorm8x4,
        Snorm8x1,
        Snorm8x2,
        Snorm8x3,
        Snorm8x4,
        Uint16x1,
        Uint16x2,
        Uint16x3,
        Uint16x4,
        Sint16x1,
        Sint16x2,
        Sint16x3,
        Sint16x4,
        Unorm16x1,
        Unorm16x2,
        Unorm16x3,
        Unorm16x4,
        Snorm16x1,
        Snorm16x2,
        Snorm16x3,
        Snorm16x4,
        Float16x1,
        Float16x2,
        Float16x3,
        Float16x4,
        Float32x1,
        Float32x2,
        Float32x3,
        Float32x4,
        Uint32x1,
        Uint32x2,
        Uint32x3,
        Uint32x4,
        Sint32x1,
        Sint32x2,
        Sint32x3,
        Sint32x4,
        Bgra8Unorm,
        Unorm10_10_10_2,
        Uint10_10_10_2,
        Float11_11_10,
        Bgrx8Unorm,
    ];
    let mut routes = Vec::new();
    for (kind, format) in [
        ("f32", Format::Rgba32Float),
        ("u32", Format::Rgba32Uint),
        ("i32", Format::Rgba32Sint),
    ] {
        needs(&b, format, FormatUse::RENDER | FormatUse::COPY_OUT);
        let source = format!(
            "struct Out {{ @builtin(position) pos: vec4<f32>, @location(0) @interpolate(flat) v: vec4<{kind}> }}
            @vertex fn vs(@location(0) p: vec2<f32>, @location(1) v: vec4<{kind}>) -> Out {{
                return Out(vec4<f32>(p, 0.5, 1.0), v);
            }}
            @fragment fn fs(i: Out) -> @location(0) vec4<{kind}> {{
                return i.v;
            }}"
        );
        let p = program(&mut b, &source, "vs", "fs");
        let t = texture(
            &mut b,
            format,
            (1, 1),
            1,
            1,
            TextureUsage::RENDER | TextureUsage::COPY_SRC,
        );
        let v = view(&mut b, &t, format);
        routes.push((p, t, v));
    }
    let rs = raster(&mut b, CullMode::None);
    let vb = quad(&mut b);
    const OFFSET: u32 = 12;
    let values = buffer(&mut b, 128, BufferUsage::VERTEX | BufferUsage::COPY_DST);
    for (format, (element, expected)) in FORMATS
        .into_iter()
        .flat_map(|f| vertex_elements(f).into_iter().map(move |e| (f, e)))
    {
        let bytes: Vec<u8> = (0..4)
            .flat_map(|_| [0xa5; OFFSET as usize].into_iter().chain(element))
            .collect();
        b.write_buffer(&values, 0, &bytes, WriteMode::Ordered);
        let mut desc = VertexLayoutDesc {
            streams: [None; MAX_VERTEX_STREAMS],
            attributes: [None; MAX_VERTEX_STREAMS],
        };
        for (s, stride) in [(0, 8), (1, 16 + OFFSET)] {
            desc.streams[s] = Some(VertexStream {
                stride,
                step: StepMode::Vertex,
            });
        }
        desc.attributes[0] = Some(VertexAttribute {
            location: 0,
            stream: 0,
            offset: 0,
            format: Float32x2,
        });
        desc.attributes[1] = Some(VertexAttribute {
            location: 1,
            stream: 1,
            offset: OFFSET,
            format,
        });
        let vl = b.create_vertex_layout(&desc).expect("create_vertex_layout");
        let (p, t, v) = &routes[usize::from(matches!(expected, Read::Uint(_)))
            + 2 * usize::from(matches!(expected, Read::Sint(_)))];
        let streams = [
            Some(VertexBinding {
                buffer: &vb,
                offset: 0,
            }),
            Some(VertexBinding {
                buffer: &values,
                offset: 0,
            }),
        ];
        b.begin_pass(&color_pass::<B>(v, LoadOp::Clear([0; 4])));
        draw_into(
            &mut b,
            p,
            &rs,
            &vl,
            [None; MAX_BINDING_SETS],
            &streams,
            Topology::TriangleStrip,
            once(4),
            (1, 1),
        );
        b.end_pass();
        b.destroy(Object::VertexLayout(vl));
        let got = read_texture(&mut b, region(t, 0, 0, 0, 0), extent(1, 1, 1), 16);
        let word = |c: usize| u32::from_le_bytes(got[c * 4..c * 4 + 4].try_into().unwrap());
        match expected {
            Read::Float(e, tolerance) => {
                for (c, e) in e.iter().enumerate() {
                    let g = f32::from_bits(word(c));
                    let close = match e.is_finite() {
                        true => (g - e).abs() <= tolerance,
                        false => g == *e || g.is_nan() && e.is_nan(),
                    };
                    assert!(close, "{format:?} component {c}: {g}, not {e}");
                }
            }
            Read::Uint(e) => assert_eq!([0, 1, 2, 3].map(word), e, "{format:?}"),
            Read::Sint(e) => assert_eq!([0, 1, 2, 3].map(|c| word(c) as i32), e, "{format:?}"),
        }
    }
    ok(&mut b);
}

/// What a vertex program reads from an element.
enum Read {
    Float([f32; 4], f32),
    Uint([u32; 4]),
    Sint([i32; 4]),
}

/// Elements of `format` (16 bytes, the format's own first) and what each reads.
fn vertex_elements(format: VertexFormat) -> Vec<([u8; 16], Read)> {
    use VertexFormat::*;
    let mut element = [0u8; 16];
    let values = [0.5f32, -2.0, 3.25, 100.0];
    let read = match format {
        Float32x1 | Float32x2 | Float32x3 | Float32x4 | Float16x1 | Float16x2 | Float16x3
        | Float16x4 => {
            let n = (format as usize - Float16x1 as usize) % 4 + 1;
            let half = (format as usize) < Float32x1 as usize;
            for (c, v) in values.iter().take(n).enumerate() {
                match half {
                    true => element[c * 2..c * 2 + 2]
                        .copy_from_slice(&half::f16::from_f32(*v).to_le_bytes()),
                    false => element[c * 4..c * 4 + 4].copy_from_slice(&v.to_le_bytes()),
                }
            }
            let mut e = [0.0, 0.0, 0.0, 1.0];
            e[..n].copy_from_slice(&values[..n]);
            Read::Float(e, 0.0)
        }
        Bgra8Unorm | Bgrx8Unorm => {
            // B8G8R8X8's fourth byte is not read: zero there still reads as alpha one.
            let fourth = if format == Bgrx8Unorm { 0 } else { 255 };
            element[..4].copy_from_slice(&[10, 20, 30, fourth]);
            Read::Float(
                [30.0 / 255.0, 20.0 / 255.0, 10.0 / 255.0, 1.0],
                1.0 / 1048576.0,
            )
        }
        Unorm10_10_10_2 | Uint10_10_10_2 => {
            // Red in bits 0 to 9, green 10 to 19, blue 20 to 29, alpha 30 and 31: all of red, the
            // top of green, the bottom of blue, alpha 2; then each colour's top and bottom bits
            // (513) with alpha 1, so every field's neighbouring bit is set in one of the two.
            return [(1023u32, 512, 3, 2), (513, 513, 513, 1)]
                .into_iter()
                .map(|(r, g, bl, a)| {
                    let mut e = [0u8; 16];
                    e[..4].copy_from_slice(&(r | g << 10 | bl << 20 | a << 30).to_le_bytes());
                    let read = match format {
                        Uint10_10_10_2 => Read::Uint([r, g, bl, a]),
                        _ => Read::Float(
                            [
                                r as f32 / 1023.0,
                                g as f32 / 1023.0,
                                bl as f32 / 1023.0,
                                a as f32 / 3.0,
                            ],
                            1.0 / 1048576.0,
                        ),
                    };
                    (e, read)
                })
                .collect();
        }
        Float11_11_10 => {
            // 5-bit exponents biased by 15: the least 11-bit denormal (2^-20), the greatest 11-bit
            // float, and 0.75 as a 10-bit float.
            // Then the all-ones exponent: infinity with a zero mantissa, NaN otherwise, in both
            // widths.
            let word = 1u32 | (30u32 << 6 | 63) << 11 | (14u32 << 5 | 16) << 22;
            let special = |r: u32, g: u32, b: u32| {
                let mut e = [0u8; 16];
                e[..4].copy_from_slice(
                    &(31 << 6 | r | (31 << 6 | g) << 11 | (31 << 5 | b) << 22).to_le_bytes(),
                );
                e
            };
            let (inf, nan) = (f32::INFINITY, f32::NAN);
            element[..4].copy_from_slice(&word.to_le_bytes());
            return vec![
                (
                    element,
                    Read::Float([2f32.powi(-20), 65024.0, 0.75, 1.0], 0.0),
                ),
                (special(0, 1, 0), Read::Float([inf, nan, inf, 1.0], 0.0)),
                (special(32, 0, 16), Read::Float([nan, inf, nan, 1.0], 0.0)),
            ];
        }
        _ => {
            // The 8, 16 and 32-bit integer and normalised formats: bytes of a fixed pattern, with
            // the most negative value in the first component of the signed ones.
            let i = format as usize;
            let n = i % 4 + 1;
            // The enum's order: uint, sint, unorm and snorm of 8 bits, then of 16, then two
            // float groups, then uint and sint of 32.
            let (size, kind) = match i {
                0..16 => (1, i / 4),
                16..32 => (2, (i - 16) / 4),
                _ => (4, (i - 40) / 4),
            };
            element.copy_from_slice(&pattern(16, 0x5b)[..]);
            element[size - 1] = 0x80;
            element[..size - 1].fill(0);
            let max = (1u64 << (size * 8)) - 1;
            let raw = |c: usize| {
                element[c * size..c * size + size]
                    .iter()
                    .rev()
                    .fold(0u64, |a, &x| (a << 8) | u64::from(x))
            };
            let signed = |c: usize| ((raw(c) << (64 - size * 8)) as i64) >> (64 - size * 8);
            match kind {
                0 => {
                    let mut e = [0, 0, 0, 1];
                    (0..n).for_each(|c| e[c] = raw(c) as u32);
                    Read::Uint(e)
                }
                1 => {
                    let mut e = [0, 0, 0, 1];
                    (0..n).for_each(|c| e[c] = signed(c) as i32);
                    Read::Sint(e)
                }
                2 => {
                    let mut e = [0.0, 0.0, 0.0, 1.0];
                    (0..n).for_each(|c| e[c] = (raw(c) as f64 / max as f64) as f32);
                    Read::Float(e, 1.0 / 1048576.0)
                }
                _ => {
                    let mut e = [0.0, 0.0, 0.0, 1.0];
                    let top = (max / 2) as f64;
                    (0..n).for_each(|c| e[c] = (signed(c) as f64 / top).max(-1.0) as f32);
                    Read::Float(e, 1.0 / 1048576.0)
                }
            }
        }
    };
    vec![(element, read)]
}

/// Slow paths are counted one by one, and the first use since the host took the warnings queues one.
pub fn slow_paths_are_counted_and_warned_once<B: Gpu>(mut b: B) {
    let path = SlowPath::ReinterpretCopy;
    let earlier = b.take_slow_path_warnings();
    assert!(
        earlier.len() <= SLOW_PATH_COUNT,
        "a warning per path at most"
    );
    let before = b.slow_paths().counts[path as usize];
    b.record_slow_path(path);
    b.record_slow_path(path);
    assert_eq!(b.slow_paths().counts[path as usize], before + 2);
    let warned = b.take_slow_path_warnings();
    let expected = usize::from(before == 0);
    assert_eq!(warned.iter().filter(|p| **p == path).count(), expected);
    assert!(b.take_slow_path_warnings().is_empty());
    ok(&mut b);
}

/// The defaults' state holds a ring for each [`RingKind`], and a ring write places its parts at
/// offsets that are multiples of the alignment asked for, each part apart from the others.
pub fn ring_writes_place_each_part_at_an_aligned_offset<B: Gpu>(mut b: B) {
    assert_eq!(
        b.helpers().rings.len(),
        2,
        "a ring for indices and one for data"
    );
    let parts = [pattern(16, 1), pattern(32, 2)];
    let mut offsets = [0; 2];
    let align = b.caps().limits.min_uniform_offset_alignment;
    let ring = b
        .write_buffer_ring(RingKind::Data, &[&parts[0], &parts[1]], align, &mut offsets)
        .expect("write_buffer_ring");
    for offset in offsets {
        assert_eq!(
            offset % u64::from(align),
            0,
            "offset {offset} is aligned to {align}"
        );
    }
    let [(a, la), (c, lc)] = [0, 1].map(|i| (offsets[i], parts[i].len() as u64));
    assert!(a + la <= c || c + lc <= a, "parts at {a} and {c} overlap");
    // The first part is a uniform block a binding set can name.
    b.create_binding_set(&[BindingEntry {
        binding: 0,
        stages: StageSet::FRAGMENT,
        resource: BindingResource::UniformBuffer(BufferRange {
            buffer: &ring,
            offset: a,
            size: la,
        }),
    }])
    .expect("a binding set of the ring's first part");
    ok(&mut b);
}

/// Binding sets of the same entries have the same layout key, which a state combination names.
pub fn binding_sets_of_one_layout_share_its_key<B: Gpu>(mut b: B) {
    let uniform = buffer(&mut b, 256, BufferUsage::UNIFORM | BufferUsage::COPY_DST);
    let entries = [BindingEntry {
        binding: 0,
        stages: StageSet::FRAGMENT,
        resource: BindingResource::UniformBuffer(BufferRange {
            buffer: &uniform,
            offset: 0,
            size: 16,
        }),
    }];
    let one = b.create_binding_set(&entries).expect("create_binding_set");
    let two = b.create_binding_set(&entries).expect("create_binding_set");
    assert_eq!(b.binding_layout_key(&one), b.binding_layout_key(&two));
    ok(&mut b);
}

/// A submit's fence is done once waited on, and a write submitted before it has landed.
pub fn fences_are_done_once_waited_on<B: Gpu>(mut b: B) {
    let data = pattern(32, 5);
    let dst = buffer(&mut b, 32, BufferUsage::COPY_DST | BufferUsage::COPY_SRC);
    b.write_buffer(&dst, 0, &data, WriteMode::Ordered);
    let fence = b.submit();
    b.wait_fence(&fence);
    assert!(b.fence_done(&fence), "a fence waited on is done");
    assert_eq!(read_buffer(&mut b, &dst, 0, 32), data);
    ok(&mut b);
}

/// A triangle fan covers what its triangles cover, after its combination was prepared ahead.
pub fn fans_cover_their_triangles<B: Gpu>(mut b: B) {
    const N: u32 = 4;
    let (t, v) = rgba8_target(&mut b, N);
    // Corners in fan order: the fan covers the whole target.
    let vb = vertex_buffer(&mut b, &[-1.0, -1.0, -1.0, 1.0, 1.0, 1.0, 1.0, -1.0]);
    let p = program(&mut b, CONSTANT, "vs", "fs");
    let bl = blend(&mut b, opaque());
    let ds = depth_test(&mut b, None, false);
    let provoking = any_provoking(&b);
    let rs = b
        .create_raster(&raster_desc(provoking))
        .expect("create_raster");
    let vl = positions(&mut b);
    let vp = viewport(N, N);
    let mut colors = [None; MAX_COLOR_TARGETS];
    colors[0] = Some(Format::Rgba8Unorm);
    b.prepare(&PrepareDesc {
        program: &p,
        blend: &bl,
        depth_stencil: &ds,
        raster: &rs,
        vertex_layout: &vl,
        targets: TargetLayout {
            colors,
            depth_stencil: None,
            samples: 1,
        },
        topology: Topology::TriangleList,
        layouts: [BindingLayoutKey::default(); MAX_BINDING_SETS],
    });
    let streams = [Some(VertexBinding {
        buffer: &vb,
        offset: 0,
    })];
    b.begin_pass(&color_pass::<B>(&v, LoadOp::Clear([0; 4])));
    let drawn = b.draw_fan_or_loop(
        &call(
            &p,
            &bl,
            &ds,
            &rs,
            &vl,
            &streams,
            &vp,
            Topology::TriangleFan,
            vertices(0, 4),
        ),
        FanOrLoop::TriangleFan,
        IndexSource::Sequential { first: 0, count: 4 },
        provoking,
        0,
        1,
    );
    b.end_pass();
    drawn.expect("draw_fan_or_loop");
    let got = read_texture(&mut b, region(&t, 0, 0, 0, 0), extent(N, N, 1), 4);
    assert_eq!(got, ROUNDED_BYTES.repeat((N * N) as usize));
    ok(&mut b);
}

/// A colour clear of a whole texture fills every texel of every level asked for.
pub fn clear_texture_fills_every_texel<B: Gpu>(mut b: B) {
    const N: u32 = 4;
    needs(
        &b,
        Format::Rgba8Unorm,
        FormatUse::RENDER | FormatUse::COPY_OUT,
    );
    let desc = TextureDesc {
        dimension: TextureDimension::D2,
        format: Format::Rgba8Unorm,
        width: N,
        height: N,
        depth_or_layers: 1,
        mip_levels: 1,
        samples: 1,
        usage: TextureUsage::RENDER | TextureUsage::COPY_SRC | TextureUsage::COPY_DST,
        cube: false,
        reinterpret: false,
    };
    let t = b.create_texture(&desc).expect("create_texture");
    let red = f32_bits([1.0, 0.0, 0.0, 1.0]);
    b.clear_texture(
        &t,
        &desc,
        Format::Rgba8Unorm,
        0..1,
        0..1,
        ClearValue::Color(red),
    )
    .expect("clear_texture");
    let got = read_texture(&mut b, region(&t, 0, 0, 0, 0), extent(N, N, 1), 4);
    assert_eq!(got, [255, 0, 0, 255].repeat((N * N) as usize));
    ok(&mut b);
}

/// Each present-or-absent ability answers [`GpuError::Absent`] exactly where the caps leave it out.
pub fn absent_abilities_answer_absent<B: Gpu>(mut b: B) {
    let features = b.caps().features;
    let table = b.create_resource_table(4);
    match table {
        Err(GpuError::Absent(f)) => {
            assert!(!features.contains(Features::RESOURCE_TABLES));
            assert_eq!(f, Features::RESOURCE_TABLES);
        }
        Ok(table) => {
            assert!(features.contains(Features::RESOURCE_TABLES));
            b.write_resource_table(&table, 0, &[])
                .expect("an empty write of a table");
        }
        Err(e) => panic!("create_resource_table: {e:?}"),
    }
    let disjoint = b.timestamps_disjoint();
    assert_eq!(
        matches!(disjoint, Err(GpuError::Absent(_))),
        !features.contains(Features::TIMESTAMPS),
        "timestamps_disjoint: {disjoint:?}"
    );
    if features.contains(Features::TIMESTAMPS) {
        let set = b
            .create_query_set(QueryKind::Timestamp, 2)
            .expect("create_query_set");
        b.write_timestamp(&set, 0).expect("write_timestamp");
        b.write_timestamp(&set, 1).expect("write_timestamp");
        let rb = b.read_queries(&set, 0, 2).expect("read_queries");
        b.submit();
        b.wait_read(&rb);
        let mut out = [0u8; 16];
        b.finish_read(rb, &mut out);
        let [first, second] =
            [&out[..8], &out[8..]].map(|w| u64::from_le_bytes(w.try_into().expect("eight bytes")));
        assert!(second >= first, "time runs forward: {first} then {second}");
    }
    if features.contains(Features::COMPUTE) {
        let s = shader(
            &mut b,
            "@compute @workgroup_size(1) fn main() {}",
            "main",
            ShaderStage::Compute,
        );
        let p = b
            .create_program(&Program::Compute(&s))
            .expect("create_program");
        b.dispatch(&DispatchCall {
            program: &p,
            bindings: [None; MAX_BINDING_SETS],
            immediates: &[],
            groups: DispatchGroups::Direct([1, 1, 1]),
        })
        .expect("dispatch");
    } else {
        let p = program(&mut b, CONSTANT, "vs", "fs");
        let answer = b.dispatch(&DispatchCall {
            program: &p,
            bindings: [None; MAX_BINDING_SETS],
            immediates: &[],
            groups: DispatchGroups::Direct([1, 1, 1]),
        });
        assert!(
            matches!(answer, Err(GpuError::Absent(f)) if f == Features::COMPUTE),
            "dispatch without COMPUTE: {answer:?}"
        );
    }
    ok(&mut b);
}

/// Bytes another party changes while the back end holds them: each byte goes up by one after every
/// time any of them are read, and before they are written over.
struct Drifting {
    bytes: core::cell::RefCell<Vec<u8>>,
    /// How many times they went up, up to the most a byte can count.
    drifts: core::cell::Cell<u8>,
    /// How many reads and writes asked for bytes past the end, which the interface's requirement
    /// rules out; such a call changes nothing.
    broken: core::cell::Cell<u32>,
}

impl Drifting {
    fn new(bytes: Vec<u8>) -> Self {
        Drifting {
            bytes: core::cell::RefCell::new(bytes),
            drifts: core::cell::Cell::new(0),
            broken: core::cell::Cell::new(0),
        }
    }

    fn drift(&self) {
        if let Ok(mut held) = self.bytes.try_borrow_mut() {
            for byte in held.iter_mut() {
                *byte = byte.wrapping_add(1);
            }
        }
        self.drifts.set(self.drifts.get().saturating_add(1));
    }

    /// Counts a call that asked for bytes past the end.
    fn broke(&self) {
        self.broken.set(self.broken.get().saturating_add(1));
    }

    /// The range of `length` bytes from `offset`, where every one of them is held.
    fn inside(&self, offset: u64, length: usize) -> Option<core::ops::Range<usize>> {
        let from = usize::try_from(offset).ok()?;
        let to = from.checked_add(length)?;
        let held = self.bytes.try_borrow().ok()?.len();
        (to <= held).then_some(from..to)
    }

    /// Checks that the back end asked for no byte past the end.
    fn kept_inside(&self) {
        assert_eq!(self.broken.get(), 0, "calls that asked past the end");
    }

    /// Checks that each byte of `got` is a value byte `i` of `first` held during the call: `first`'s
    /// or one it went up to; and that no call asked past the end.
    fn held(&self, first: &[u8], got: &[u8]) {
        self.kept_inside();
        assert_eq!(first.len(), got.len());
        let drifts = self.drifts.get();
        for (i, (f, g)) in first.iter().zip(got).enumerate() {
            assert!(
                g.wrapping_sub(*f) <= drifts,
                "byte {i}: {g}, which it never held ({f} up to {drifts} more)"
            );
        }
    }
}

/// Reads and writes exactly the bytes asked for, and never panics, as the interface's methods
/// promise; one asked past the end changes nothing and is counted, so a caller that breaks the
/// interface's requirement fails its test.
impl wcontainers_volatile_bytes::VolatileBytes for Drifting {
    type MemoryWriter = MemoryWriter;

    fn len(&self) -> u64 {
        self.bytes.try_borrow().map_or(0, |held| held.len() as u64)
    }

    fn read_array_at<const LENGTH: usize>(
        &self,
        memory_writer: &mut MemoryWriter,
        offset: u64,
    ) -> [u8; LENGTH] {
        let mut bytes = [0; LENGTH];
        self.read_at(memory_writer, offset, &mut bytes);
        bytes
    }

    fn read_at(&self, _memory_writer: &mut MemoryWriter, offset: u64, into: &mut [u8]) {
        let Some(range) = self.inside(offset, into.len()) else {
            return self.broke();
        };
        if let Ok(held) = self.bytes.try_borrow()
            && let Some(from) = held.get(range)
        {
            into.copy_from_slice(from);
        }
        self.drift();
    }
}

impl wcontainers_volatile_bytes::VolatileBytesMut for Drifting {
    fn write_array_at<const LENGTH: usize>(
        &mut self,
        memory_writer: &mut MemoryWriter,
        offset: u64,
        bytes: [u8; LENGTH],
    ) {
        self.write_at(memory_writer, offset, &bytes);
    }

    fn write_at(&mut self, _memory_writer: &mut MemoryWriter, offset: u64, bytes: &[u8]) {
        let Some(range) = self.inside(offset, bytes.len()) else {
            return self.broke();
        };
        self.drift();
        if let Some(to) = self.bytes.get_mut().get_mut(range) {
            to.copy_from_slice(bytes);
        }
    }

    /// Reads the source, which drifts it, then writes what was read, which drifts this first.
    fn copy_from(
        &mut self,
        memory_writer: &mut MemoryWriter,
        offset: u64,
        source: &Self,
        source_offset: u64,
        length: usize,
    ) {
        use wcontainers_volatile_bytes::VolatileBytes;
        // Both ends checked first, so the copy is no longer than bytes already held.
        if self.inside(offset, length).is_none() || source.inside(source_offset, length).is_none() {
            return self.broke();
        }
        let mut bytes = vec![0; length];
        source.read_at(memory_writer, source_offset, &mut bytes);
        self.write_at(memory_writer, offset, &bytes);
    }
}

/// A buffer written from bytes another party changes during the call holds, of each byte, a value
/// it held then. The bytes are three pages and a part, so a back end moving them a page or less at a
/// time moves several parts.
pub fn buffer_writes_from_changing_bytes_land_as_held<B: Gpu>(mut b: B) {
    const N: u64 = 3 * 4096 + 256;
    // Each page's bytes differ from the last page's at the same place by more than they drift.
    let first: Vec<u8> = pattern(N as usize, 11)
        .iter()
        .enumerate()
        .map(|(i, byte)| byte.wrapping_add((i / 4096) as u8 * 16))
        .collect();
    let guest = Drifting::new(first.clone());
    let dst = buffer(&mut b, N, BufferUsage::COPY_DST | BufferUsage::COPY_SRC);
    b.write_buffer_from(
        &dst,
        0,
        HeldBytes {
            bytes: &guest,
            memory_writer: &mut MemoryWriter::new(),
        },
        WriteMode::Ordered,
    );
    assert!(
        guest.drifts.get() > 0,
        "the bytes were read during the call"
    );
    assert_eq!(
        guest.bytes.borrow()[0],
        first[0].wrapping_add(guest.drifts.get()),
        "each read drifted every byte by one"
    );
    guest.held(&first, &read_buffer(&mut b, &dst, 0, N));
    ok(&mut b);
}

/// A texture written from texels another party changes during the call holds, of each byte, a value
/// it held then.
pub fn texture_writes_from_changing_bytes_land_as_held<B: Gpu>(mut b: B) {
    const N: u32 = 4;
    needs(
        &b,
        Format::Rgba8Unorm,
        FormatUse::SAMPLE | FormatUse::COPY_OUT,
    );
    let usage = TextureUsage::SAMPLE | TextureUsage::COPY_SRC | TextureUsage::COPY_DST;
    let t = texture(&mut b, Format::Rgba8Unorm, (N, N), 1, 1, usage);
    let first = pattern((N * N * 4) as usize, 23);
    let guest = Drifting::new(first.clone());
    b.write_texture_from(
        &region(&t, 0, 0, 0, 0),
        extent(N, N, 1),
        HeldBytes {
            bytes: &guest,
            memory_writer: &mut MemoryWriter::new(),
        },
        N * 4,
        N,
        WriteMode::Ordered,
    );
    assert!(
        guest.drifts.get() > 0,
        "the texels were read during the call"
    );
    assert_eq!(
        guest.bytes.borrow()[0],
        first[0].wrapping_add(guest.drifts.get()),
        "each read drifted every byte by one"
    );
    let got = read_texture(&mut b, region(&t, 0, 0, 0, 0), extent(N, N, 1), 4);
    guest.held(&first, &got);
    ok(&mut b);
}

/// A texture write lands in the level and layer its region names on every route a back end
/// takes: a 4 by 4 texture of two levels and two layers, of `rgba8unorm`, `rgba8snorm`,
/// `rgb32float` and `rgb9e5ufloat` where the back end copies each out (the last two kept on the
/// host by a back end that cannot read them back), each subresource first written with its own
/// texel; then, after a copy out of level 0's layer 0 that work recorded uses, level 1's layer 1
/// written over in order, and level 1's layer 0 from bytes another party changes. Level 0's two
/// layers keep their texels, level 1's take the new ones (the changing bytes each a value they
/// held). Every fourth byte is 0x3f, so each 32-bit float is finite.
pub fn texture_writes_land_in_the_level_and_layer_they_name<B: Gpu>(mut b: B) {
    for format in [
        Format::Rgba8Unorm,
        Format::Rgba8Snorm,
        Format::Rgb32Float,
        Format::Rgb9e5Float,
    ] {
        if !b.caps().formats.uses[format as usize].contains(FormatUse::COPY_OUT) {
            continue;
        }
        let texel = wcontainers_gpu::format::FORMAT_FACTS[format as usize]
            .block
            .2;
        let usage = TextureUsage::COPY_SRC | TextureUsage::COPY_DST;
        let t = texture(&mut b, format, (4, 4), 2, 2, usage);
        let other = texture(&mut b, format, (4, 4), 1, 1, usage);
        let side = |mip: u32| 4 >> mip;
        let texels = |mip: u32, layer: u32, round: u8| -> Vec<u8> {
            [
                10 + 50 * mip as u8 + 100 * round,
                20 + 50 * layer as u8,
                30 + 60 * round,
                0x3f,
            ]
            .repeat((side(mip) * side(mip) * texel / 4) as usize)
        };
        let write = |b: &mut B, mip: u32, layer: u32, bytes: &[u8]| {
            b.write_texture(
                &region(&t, mip, layer, 0, 0),
                extent(side(mip), side(mip), 1),
                bytes,
                texel * side(mip),
                side(mip),
                WriteMode::Ordered,
            );
        };
        for mip in 0..2 {
            for layer in 0..2 {
                write(&mut b, mip, layer, &texels(mip, layer, 0));
            }
        }
        b.copy_texture(
            &region(&t, 0, 0, 0, 0),
            &region(&other, 0, 0, 0, 0),
            extent(4, 4, 1),
        );
        write(&mut b, 1, 1, &texels(1, 1, 1));
        let first = texels(1, 0, 1);
        let guest = Drifting::new(first.clone());
        b.write_texture_from(
            &region(&t, 1, 0, 0, 0),
            extent(2, 2, 1),
            HeldBytes {
                bytes: &guest,
                memory_writer: &mut MemoryWriter::new(),
            },
            2 * texel,
            2,
            WriteMode::Ordered,
        );
        let got = |b: &mut B, mip, layer| {
            read_texture(
                b,
                region(&t, mip, layer, 0, 0),
                extent(side(mip), side(mip), 1),
                texel as usize,
            )
        };
        assert_eq!(
            got(&mut b, 0, 0),
            texels(0, 0, 0),
            "{format:?} level 0, layer 0"
        );
        assert_eq!(
            got(&mut b, 0, 1),
            texels(0, 1, 0),
            "{format:?} level 0, layer 1"
        );
        assert_eq!(
            got(&mut b, 1, 1),
            texels(1, 1, 1),
            "{format:?} level 1, layer 1"
        );
        guest.held(&first, &got(&mut b, 1, 0));
        ok(&mut b);
    }
}

/// Writes and copies between a buffer and a texture reach the 3D slices or the layers their
/// region names: a 2 by 2 by 3 3D texture and a 2 by 2 2D array of 3 layers, each of
/// `rgba8unorm`, and of `b5g6r5unorm`, `rgba8snorm` and `rgb9e5ufloat` (which a back end that
/// cannot read it back keeps on the host) where the back end copies them out, are written whole,
/// then
/// slice or layer 1 written from bytes and 2 copied from a buffer (rows packed tight). Slice or
/// layer 0 keeps its texels and 1 and 2 hold the new ones; 1 and 2 copied into a buffer give the
/// same bytes.
pub fn buffer_and_texture_copies_reach_the_3d_slices_they_name<B: Gpu>(mut b: B) {
    let cases = [TextureDimension::D3, TextureDimension::D2]
        .into_iter()
        .flat_map(|d| {
            [
                (d, Format::Rgba8Unorm, 4u32),
                (d, Format::B5g6r5Unorm, 2),
                (d, Format::Rgba8Snorm, 4),
                (d, Format::Rgb9e5Float, 4),
            ]
        });
    for (dimension, format, texel) in cases {
        if !b.caps().formats.uses[format as usize].contains(FormatUse::COPY_OUT) {
            continue;
        }
        let t = b
            .create_texture(&TextureDesc {
                dimension,
                format,
                width: 2,
                height: 2,
                depth_or_layers: 3,
                mip_levels: 1,
                samples: 1,
                usage: TextureUsage::COPY_SRC | TextureUsage::COPY_DST,
                cube: false,
                reinterpret: false,
            })
            .expect("create_texture");
        let slice = (4 * texel) as usize;
        let row = 2 * texel;
        // Signed normalised bytes never -128, which a draw would read as -127.
        let bytes = |len, seed| {
            let mut p = pattern(len, seed);
            if format == Format::Rgba8Snorm {
                p.iter_mut().filter(|v| **v == 0x80).for_each(|v| *v = 0x81);
            }
            p
        };
        let whole = bytes(3 * slice, 41);
        let at = |n| match dimension {
            TextureDimension::D3 => TextureRegion {
                origin: Origin { x: 0, y: 0, z: n },
                ..region(&t, 0, 0, 0, 0)
            },
            _ => region(&t, 0, n, 0, 0),
        };
        b.write_texture(&at(0), extent(2, 2, 3), &whole, row, 2, WriteMode::Ordered);
        let second = bytes(slice, 97);
        b.write_texture(&at(1), extent(2, 2, 1), &second, row, 2, WriteMode::Ordered);
        let third = bytes(slice, 173);
        let src = buffer(
            &mut b,
            slice as u64,
            BufferUsage::COPY_SRC | BufferUsage::COPY_DST,
        );
        b.write_buffer(&src, 0, &third, WriteMode::Ordered);
        b.copy_buffer_to_texture(
            &CopyBufferTexture {
                buffer: &src,
                offset: 0,
                row_pitch: row,
                rows_per_layer: 2,
            },
            &at(2),
            extent(2, 2, 1),
        );
        let mut want = whole[..slice].to_vec();
        want.extend(&second);
        want.extend(&third);
        let got = read_texture(&mut b, at(0), extent(2, 2, 3), texel as usize);
        assert_eq!(got, want, "{dimension:?} {format:?} slices");
        let dst = buffer(
            &mut b,
            2 * slice as u64,
            BufferUsage::COPY_SRC | BufferUsage::COPY_DST,
        );
        b.copy_texture_to_buffer(
            &at(1),
            &CopyBufferTexture {
                buffer: &dst,
                offset: 0,
                row_pitch: row,
                rows_per_layer: 2,
            },
            extent(2, 2, 2),
        );
        assert_eq!(
            read_buffer(&mut b, &dst, 0, 2 * slice as u64),
            want[slice..],
            "{dimension:?} {format:?} slices 1 and 2 copied out"
        );
        ok(&mut b);
    }
}

/// `n` texels of `format` that every back end writes, copies and reads back as they are, the
/// `seed`th set: depth and 32-bit floats in eighths, half floats with exponent 0 or 1 (finite,
/// normal), 16-bit depth any word, signed normalised bytes never -128, other bytes any.
fn exact_texels(format: Format, n: usize, seed: u8) -> Vec<u8> {
    let at = |i: usize| {
        (i as u8)
            .wrapping_mul(37)
            .wrapping_add(seed.wrapping_mul(11))
    };
    match format {
        Format::R32Float | Format::Depth32Float => (0..n)
            .flat_map(|i| (f32::from(at(i) % 8) / 8.0).to_le_bytes())
            .collect(),
        Format::Rgba32Float => (0..4 * n)
            .flat_map(|i| (f32::from(at(i) % 8) / 8.0).to_le_bytes())
            .collect(),
        Format::Rgba16Float => (0..4 * n)
            .flat_map(|i| (0x3c00u16 | u16::from(at(i)) & 0x7ff).to_le_bytes())
            .collect(),
        Format::Depth16Unorm => (0..n)
            .flat_map(|i| (u16::from(at(i)) * 251).to_le_bytes())
            .collect(),
        Format::Rgba8Snorm => (0..4 * n)
            .map(|i| if at(i) == 0x80 { 0x81 } else { at(i) })
            .collect(),
        _ => {
            let texel = wcontainers_gpu::format::FORMAT_FACTS[format as usize]
                .block
                .2 as usize;
            (0..texel * n).map(at).collect()
        }
    }
}

/// Copies between subresources of two textures, and between a buffer and a subresource, land in
/// the levels, layers and places they name, on every route a back end takes for the formats: the
/// same colour format (`rgba8unorm`, `rgba8snorm`, `r32float`, `rgba16float`, `rgba32float`, whose
/// texels `readPixels` reads as stored), two colour formats
/// of one typeless group (`rgba8unorm` into `rgba8uint`), a colour format and a depth format of
/// one group (`r32float` into `depth32float`), and the same depth or stencil format
/// (`depth32float`, `depth16unorm`, `stencil8`'s stencil), each where the back end copies both
/// out. Two 4 by 4 textures of two levels and two layers, each subresource written with texels
/// of its own (`exact_texels`): level 1 of layer 1 of the source copied whole into level 1 of
/// layer 0, then a 2 by 2 region at (1, 1) of level 0 of layer 1 into (2, 0) of level 0 of layer
/// 0. Every texel of the destination holds what was copied there or its own. Then level 1 of
/// layer 1 of the source copied into a buffer gives its texels, and a buffer copied into level 1
/// of layer 1 of the destination (colour formats and `depth16unorm`) gives the buffer's.
pub fn copies_land_in_the_level_layer_and_place_they_name<B: Gpu>(mut b: B) {
    let pairs = [
        (Format::Rgba8Unorm, Format::Rgba8Unorm),
        (Format::Rgba8Snorm, Format::Rgba8Snorm),
        (Format::R32Float, Format::R32Float),
        (Format::Rgba16Float, Format::Rgba16Float),
        (Format::Rgba32Float, Format::Rgba32Float),
        (Format::Rgba8Unorm, Format::Rgba8Uint),
        (Format::R32Float, Format::Depth32Float),
        (Format::Depth32Float, Format::Depth32Float),
        (Format::Depth16Unorm, Format::Depth16Unorm),
        (Format::Stencil8, Format::Stencil8),
    ];
    for (from, to) in pairs {
        let copies = |f: Format| b.caps().formats.uses[f as usize].contains(FormatUse::COPY_OUT);
        if !copies(from) || !copies(to) {
            continue;
        }
        let stencil = from == Format::Stencil8;
        let texel = if stencil {
            1
        } else {
            wcontainers_gpu::format::FORMAT_FACTS[from as usize].block.2
        };
        let usage = TextureUsage::COPY_SRC | TextureUsage::COPY_DST;
        let src = texture(&mut b, from, (4, 4), 2, 2, usage);
        let dst = texture(&mut b, to, (4, 4), 2, 2, usage);
        let side = |mip: u32| 4u32 >> mip;
        let at = |t, mip, layer, x, y| TextureRegion {
            stencil,
            ..region(t, mip, layer, x, y)
        };
        // Each subresource's own texels: seed 4 * level + 2 * layer, + 1 in the destination.
        let mut held = [[Vec::new(), Vec::new()], [Vec::new(), Vec::new()]];
        for (t, own) in [(&src, 0u8), (&dst, 1)] {
            for mip in 0..2 {
                for layer in 0..2 {
                    let n = side(mip) * side(mip);
                    let texels =
                        exact_texels(from, n as usize, 4 * mip as u8 + 2 * layer as u8 + own);
                    b.write_texture(
                        &at(t, mip, layer, 0, 0),
                        extent(side(mip), side(mip), 1),
                        &texels,
                        texel * side(mip),
                        side(mip),
                        WriteMode::Ordered,
                    );
                    if own == 0 {
                        held[mip as usize][layer as usize] = texels;
                    }
                }
            }
        }
        let mut want: Vec<Vec<Vec<u8>>> = (0..2u32)
            .map(|mip| {
                (0..2u32)
                    .map(|layer| {
                        let n = side(mip) * side(mip);
                        exact_texels(from, n as usize, 4 * mip as u8 + 2 * layer as u8 + 1)
                    })
                    .collect()
            })
            .collect();
        b.copy_texture(
            &at(&src, 1, 1, 0, 0),
            &at(&dst, 1, 0, 0, 0),
            extent(2, 2, 1),
        );
        want[1][0] = held[1][1].clone();
        b.copy_texture(
            &at(&src, 0, 1, 1, 1),
            &at(&dst, 0, 0, 2, 0),
            extent(2, 2, 1),
        );
        let t = texel as usize;
        for y in 0..2 {
            let from_row = &held[0][1][((1 + y) * 4 + 1) * t..][..2 * t];
            want[0][0][(y * 4 + 2) * t..][..2 * t].copy_from_slice(from_row);
        }
        for mip in 0..2u32 {
            for layer in 0..2u32 {
                let got = read_texture(
                    &mut b,
                    at(&dst, mip, layer, 0, 0),
                    extent(side(mip), side(mip), 1),
                    t,
                );
                assert_eq!(
                    got, want[mip as usize][layer as usize],
                    "{from:?} into {to:?}: level {mip}, layer {layer}"
                );
            }
        }
        // Level 1 of layer 1 into a buffer, rows 256 bytes apart, and a buffer into it.
        let buf = buffer(&mut b, 512, BufferUsage::COPY_SRC | BufferUsage::COPY_DST);
        let rows = CopyBufferTexture {
            buffer: &buf,
            offset: 0,
            row_pitch: 256,
            rows_per_layer: 2,
        };
        b.copy_texture_to_buffer(&at(&src, 1, 1, 0, 0), &rows, extent(2, 2, 1));
        let out = read_buffer(&mut b, &buf, 0, 512);
        for y in 0..2 {
            assert_eq!(
                out[256 * y..][..2 * t],
                held[1][1][2 * t * y..][..2 * t],
                "{from:?} level 1, layer 1 into a buffer, row {y}"
            );
        }
        let buffer_writes = !matches!(from, Format::Depth32Float | Format::Stencil8)
            && !matches!(to, Format::Depth32Float);
        if buffer_writes {
            let new = exact_texels(from, 4, 9);
            let mut bytes = vec![0; 512];
            for y in 0..2 {
                bytes[256 * y..][..2 * t].copy_from_slice(&new[2 * t * y..][..2 * t]);
            }
            b.write_buffer(&buf, 0, &bytes, WriteMode::Ordered);
            b.copy_buffer_to_texture(&rows, &at(&dst, 1, 1, 0, 0), extent(2, 2, 1));
            assert_eq!(
                read_texture(&mut b, at(&dst, 1, 1, 0, 0), extent(2, 2, 1), t),
                new,
                "{from:?} into {to:?}: a buffer into level 1, layer 1"
            );
            assert_eq!(
                read_texture(&mut b, at(&dst, 1, 0, 0, 0), extent(2, 2, 1), t),
                want[1][0],
                "{from:?} into {to:?}: level 1, layer 0 after the buffer copy"
            );
        }
        ok(&mut b);
    }
}

/// Copies land in the level and face they name in textures of one layer and in cube maps: two 4
/// by 4 `rgba8unorm` textures of two levels, of one layer and then cube maps of six faces, each
/// subresource written with texels of its own (`exact_texels`). Level 1 of the source's layer 0
/// (cube face 3) is copied whole into level 1 of the destination's layer 0 (face 4), then a 2 by 2
/// region at (1, 1) of level 0 of the source's layer 0 (face 5) into (2, 0) of level 0 of the
/// destination's layer 0 (face 2). Every texel of the destination holds what was copied there or
/// its own.
pub fn copies_land_in_the_level_and_face_of_one_layer_and_cube_textures<B: Gpu>(mut b: B) {
    let format = Format::Rgba8Unorm;
    needs(&b, format, FormatUse::COPY_OUT);
    for (layers, cube, faces) in [
        (1u32, false, [(0u32, 0u32), (0, 0)]),
        (6, true, [(3, 4), (5, 2)]),
    ] {
        let make = |b: &mut B| {
            b.create_texture(&TextureDesc {
                dimension: TextureDimension::D2,
                format,
                width: 4,
                height: 4,
                depth_or_layers: layers,
                mip_levels: 2,
                samples: 1,
                usage: TextureUsage::COPY_SRC | TextureUsage::COPY_DST,
                cube,
                reinterpret: false,
            })
            .expect("create_texture")
        };
        let (src, dst) = (make(&mut b), make(&mut b));
        let side = |mip: u32| 4u32 >> mip;
        let own = |mip: u32, layer: u32, which: u32| {
            exact_texels(
                format,
                (side(mip) * side(mip)) as usize,
                (16 * which + 6 * mip + layer) as u8,
            )
        };
        for (t, which) in [(&src, 0), (&dst, 1)] {
            for mip in 0..2 {
                for layer in 0..layers {
                    b.write_texture(
                        &region(t, mip, layer, 0, 0),
                        extent(side(mip), side(mip), 1),
                        &own(mip, layer, which),
                        4 * side(mip),
                        side(mip),
                        WriteMode::Ordered,
                    );
                }
            }
        }
        let [(a, a_to), (c, c_to)] = faces;
        b.copy_texture(
            &region(&src, 1, a, 0, 0),
            &region(&dst, 1, a_to, 0, 0),
            extent(2, 2, 1),
        );
        b.copy_texture(
            &region(&src, 0, c, 1, 1),
            &region(&dst, 0, c_to, 2, 0),
            extent(2, 2, 1),
        );
        for mip in 0..2 {
            for layer in 0..layers {
                let mut want = own(mip, layer, 1);
                if (mip, layer) == (1, a_to) {
                    want = own(1, a, 0);
                }
                if (mip, layer) == (0, c_to) {
                    let from = own(0, c, 0);
                    for y in 0..2 {
                        want[(y * 4 + 2) * 4..][..8]
                            .copy_from_slice(&from[((1 + y) * 4 + 1) * 4..][..8]);
                    }
                }
                let got = read_texture(
                    &mut b,
                    region(&dst, mip, layer, 0, 0),
                    extent(side(mip), side(mip), 1),
                    4,
                );
                assert_eq!(got, want, "{layers} layers: level {mip}, layer {layer}");
            }
        }
        ok(&mut b);
    }
}

/// Row 0 of a 16 by 16 `rgba8unorm` target that `source`'s `fs` fills with the texture view `v`
/// on `binding`, and where `sampled`, a nearest sampler on binding 16: the pixel at column x is
/// what `fs` returns there.
fn drawn_row<B: Gpu>(
    b: &mut B,
    source: &str,
    binding: u32,
    v: &B::TextureView,
    sampled: bool,
) -> Vec<u8> {
    const N: u32 = 16;
    let sampler = b
        .create_sampler(&SamplerDesc {
            min: Filter::Nearest,
            mag: Filter::Nearest,
            mip: Filter::Nearest,
            address: [AddressMode::Clamp; 3],
            lod_range: [0.0f32.to_bits(), 32.0f32.to_bits()],
            anisotropy: 1,
            compare: None,
            border: BorderColor::TransparentBlack,
        })
        .expect("create_sampler");
    let mut entries = vec![BindingEntry {
        binding,
        stages: StageSet::FRAGMENT,
        resource: BindingResource::Texture(v),
    }];
    if sampled {
        entries.push(BindingEntry {
            binding: 16,
            stages: StageSet::FRAGMENT,
            resource: BindingResource::Sampler(&sampler),
        });
    }
    let set = b.create_binding_set(&entries).expect("create_binding_set");
    let (target, tv) = rgba8_target(b, N);
    let quad = vertex_buffer(b, &QUAD);
    let bl = blend(b, opaque());
    let ds = depth_test(b, None, false);
    let rs = raster(b, CullMode::None);
    let vl = positions(b);
    let vp = viewport(N, N);
    let streams = [Some(VertexBinding {
        buffer: &quad,
        offset: 0,
    })];
    let p = program(b, source, "vs", "fs");
    pass_of(
        b,
        &color_pass::<B>(&tv, LoadOp::Clear([0; 4])),
        &[DrawCall {
            bindings: [Some(&set), None, None, None],
            ..call(
                &p,
                &bl,
                &ds,
                &rs,
                &vl,
                &streams,
                &vp,
                Topology::TriangleStrip,
                vertices(0, 4),
            )
        }],
    );
    read_texture(b, region(&target, 0, 0, 0, 0), extent(N, 1, 1), 4)
}

/// The full-screen quad's vertex stage of the programs [`drawn_row`] draws.
const ROW_VS: &str = "
@vertex fn vs(@location(0) p: vec2<f32>) -> @builtin(position) vec4<f32> {
    return vec4<f32>(p, 0.5, 1.0);
}
";

/// A `bc1-rgba-unorm` block every texel of which is the colour of `rgb` (5, 6 and 5 bits): colour 0
/// is that colour and colour 1 is 0, so colour 0 is the larger and the block has four colours, and
/// every index is 0, which picks colour 0.
fn bc1_solid(rgb: [u16; 3]) -> [u8; 8] {
    let c0 = (rgb[0] << 11 | rgb[1] << 5 | rgb[2]).to_le_bytes();
    [c0[0], c0[1], 0, 0, 0, 0, 0, 0]
}

/// Block-compressed writes land in the level, layer and face they name, as programs read them: 4
/// by 4 `bc1-rgba-unorm` textures of two levels (level 1 is 2 by 2 texels, written as its one 4 by
/// 4 block), of one layer, of two layers, and a cube. Subresource k (level-major: k = level *
/// layers + layer) is one block of colour (2 + 2k, 63 - 4k, 31 - 2k) in 5, 6 and 5 bits, which
/// decodes to each channel's value over its maximum, as 8-bit unorm within 1. A program reads every
/// subresource through a view of every level and layer (textureLoad, or for the cube a sample
/// towards the face's centre at the level), one a column.
pub fn block_compressed_writes_land_in_the_level_layer_and_face_they_name<B: Gpu>(mut b: B) {
    let format = Format::Bc1RgbaUnorm;
    if !b.caps().formats.uses[format as usize].contains(FormatUse::SAMPLE) {
        return;
    }
    const LAYERS_2D: &str = "
@group(0) @binding(32) var t: texture_2d<f32>;
@fragment fn fs(@builtin(position) at: vec4<f32>) -> @location(0) vec4<f32> {
    return textureLoad(t, vec2<i32>(0, 0), min(i32(at.x), 1));
}
";
    const LAYERS_ARRAY: &str = "
@group(0) @binding(35) var t: texture_2d_array<f32>;
@fragment fn fs(@builtin(position) at: vec4<f32>) -> @location(0) vec4<f32> {
    let k = min(i32(at.x), 3);
    return textureLoad(t, vec2<i32>(0, 0), k % 2, k / 2);
}
";
    const FACES: &str = "
@group(0) @binding(16) var s: sampler;
@group(0) @binding(36) var t: texture_cube<f32>;
@fragment fn fs(@builtin(position) at: vec4<f32>) -> @location(0) vec4<f32> {
    let k = min(i32(at.x), 11);
    var towards = array<vec3<f32>, 6>(
        vec3<f32>(1.0, 0.0, 0.0), vec3<f32>(-1.0, 0.0, 0.0), vec3<f32>(0.0, 1.0, 0.0),
        vec3<f32>(0.0, -1.0, 0.0), vec3<f32>(0.0, 0.0, 1.0), vec3<f32>(0.0, 0.0, -1.0));
    return textureSampleLevel(t, s, towards[k % 6], f32(k / 6));
}
";
    let unorm =
        |v: u16, bits: u32| ((f64::from(v) * 255.0 / f64::from((1u16 << bits) - 1)).round()) as u8;
    for (layers, cube, dimension, binding, source) in [
        (1u32, false, ViewDimension::D2, 32, LAYERS_2D),
        (2, false, ViewDimension::D2Array, 35, LAYERS_ARRAY),
        (6, true, ViewDimension::Cube, 36, FACES),
    ] {
        let t = b
            .create_texture(&TextureDesc {
                dimension: TextureDimension::D2,
                format,
                width: 4,
                height: 4,
                depth_or_layers: layers,
                mip_levels: 2,
                samples: 1,
                usage: TextureUsage::SAMPLE | TextureUsage::COPY_DST,
                cube,
                reinterpret: false,
            })
            .expect("create_texture");
        let colour = |k: u32| [2 + 2 * k as u16, 63 - 4 * k as u16, 31 - 2 * k as u16];
        for mip in 0..2 {
            for layer in 0..layers {
                b.write_texture(
                    &region(&t, mip, layer, 0, 0),
                    extent(4, 4, 1),
                    &bc1_solid(colour(mip * layers + layer)),
                    8,
                    1,
                    WriteMode::Ordered,
                );
            }
        }
        let v = b
            .create_view(
                &t,
                &TextureViewDesc {
                    format,
                    dimension,
                    base_mip: 0,
                    mip_count: 2,
                    base_layer: 0,
                    layer_count: layers,
                    stencil: false,
                },
            )
            .expect("create_view");
        let got = drawn_row(&mut b, &format!("{ROW_VS}{source}"), binding, &v, cube);
        let read = (2 * layers) as usize;
        let want: Vec<u8> = (0..read as u32)
            .flat_map(|k| {
                let [r, g, bl] = colour(k);
                [unorm(r, 5), unorm(g, 6), unorm(bl, 5), 255]
            })
            .collect();
        assert_close(&got[..4 * read], &want, 1, 4, read);
        ok(&mut b);
    }
}

/// A read back finished into bytes another party changes during the call leaves them holding what
/// was read back: the whole buffer, and a range starting and ending off a word.
pub fn read_backs_finish_into_changing_bytes<B: Gpu>(mut b: B) {
    let data = pattern(256, 31);
    let src = buffer(&mut b, 256, BufferUsage::COPY_DST | BufferUsage::COPY_SRC);
    b.write_buffer(&src, 0, &data, WriteMode::Ordered);
    for (offset, size) in [(0, 256), (5, 7)] {
        let rb = b
            .read_back(&ReadSource::Buffer {
                buffer: &src,
                offset,
                size,
            })
            .expect("read_back");
        b.submit();
        b.wait_read(&rb);
        let mut guest = Drifting::new(vec![0; size as usize]);
        b.finish_read_into(
            rb,
            HeldBytesMut {
                bytes: &mut guest,
                memory_writer: &mut MemoryWriter::new(),
            },
        );
        guest.kept_inside();
        let range = offset as usize..(offset + size) as usize;
        assert_eq!(
            *guest.bytes.borrow(),
            data[range],
            "{size} bytes from {offset}"
        );
    }
    ok(&mut b);
}

/// Writes from bytes another party changes during the call land as `write_buffer`'s do: off a word
/// at both ends or in whole words, into a small uniform buffer made after another, and after a copy
/// recorded before them, which still reads the bytes from before; each byte a value it held then.
pub fn buffer_writes_from_changing_bytes_land_in_order<B: Gpu>(mut b: B) {
    const N: u64 = 64;
    let usage = BufferUsage::UNIFORM | BufferUsage::COPY_SRC | BufferUsage::COPY_DST;
    let neighbour = buffer(&mut b, N, usage);
    let buf = buffer(&mut b, N, usage);
    b.write_buffer(&neighbour, 0, &pattern(N as usize, 3), WriteMode::Ordered);
    b.write_buffer(&buf, 0, &pattern(N as usize, 11), WriteMode::Ordered);
    let mut expected = pattern(N as usize, 11);
    for (offset, len, seed) in [(3u64, 13usize, 40u8), (16, 32, 80)] {
        let first = pattern(len, seed);
        let guest = Drifting::new(first.clone());
        b.write_buffer_from(
            &buf,
            offset,
            HeldBytes {
                bytes: &guest,
                memory_writer: &mut MemoryWriter::new(),
            },
            WriteMode::Ordered,
        );
        let got = read_buffer(&mut b, &buf, 0, N);
        let written = offset as usize..offset as usize + len;
        guest.held(&first, &got[written.clone()]);
        expected[written.clone()].copy_from_slice(&got[written]);
        assert_eq!(
            got, expected,
            "{len} bytes at {offset}: the bytes around them"
        );
    }
    let copy = buffer(&mut b, N, usage);
    b.copy_buffer(&buf, 0, &copy, 0, N);
    let first = pattern(N as usize, 120);
    let guest = Drifting::new(first.clone());
    b.write_buffer_from(
        &buf,
        0,
        HeldBytes {
            bytes: &guest,
            memory_writer: &mut MemoryWriter::new(),
        },
        WriteMode::Ordered,
    );
    assert_eq!(
        read_buffer(&mut b, &copy, 0, N),
        expected,
        "a copy recorded before the write"
    );
    guest.held(&first, &read_buffer(&mut b, &buf, 0, N));
    assert_eq!(
        read_buffer(&mut b, &neighbour, 0, N),
        pattern(N as usize, 3),
        "the buffer made before"
    );
    ok(&mut b);
}

/// A texture read back finished into bytes another party changes during the call leaves each byte
/// holding its texel's byte, tightly packed, or a value the other party changed it to since: rows of 12 bytes, which a back end may read padded, and 16-bit texels
/// of a format a back end may hold widened, where the device copies it out.
pub fn texture_read_backs_finish_into_changing_bytes<B: Gpu>(mut b: B) {
    const W: u32 = 3;
    const H: u32 = 4;
    let usage = TextureUsage::SAMPLE | TextureUsage::COPY_SRC | TextureUsage::COPY_DST;
    let mut formats = vec![Format::Rgba8Unorm];
    let copied = FormatUse::SAMPLE | FormatUse::COPY_OUT;
    if b.caps().formats.uses[Format::B5g6r5Unorm as usize].contains(copied) {
        formats.push(Format::B5g6r5Unorm);
    }
    for format in formats {
        let texel = wcontainers_gpu::format::FORMAT_FACTS[format as usize]
            .block
            .2 as usize;
        let t = texture(&mut b, format, (W, H), 1, 1, usage);
        let data = pattern(W as usize * H as usize * texel, 57);
        b.write_texture(
            &region(&t, 0, 0, 0, 0),
            extent(W, H, 1),
            &data,
            W * texel as u32,
            H,
            WriteMode::Ordered,
        );
        let rb = b
            .read_back(&ReadSource::Texture {
                region: region(&t, 0, 0, 0, 0),
                extent: extent(W, H, 1),
            })
            .expect("read_back");
        b.submit();
        b.wait_read(&rb);
        let mut guest = Drifting::new(vec![0; data.len()]);
        b.finish_read_into(
            rb,
            HeldBytesMut {
                bytes: &mut guest,
                memory_writer: &mut MemoryWriter::new(),
            },
        );
        // Each write of a run may find the bytes changed since the last; a byte written earlier
        // changes with them.
        let got = guest.bytes.borrow().clone();
        guest.held(&data, &got);
    }
    ok(&mut b);
}

/// Each instance draws the column of its index in a red of a quarter a column: a quad squeezed into
/// the column's quarter of clip space.
const COLUMNS: &str = "
struct Out { @builtin(position) pos: vec4<f32>, @location(0) @interpolate(flat) v: f32 }
@vertex fn vs(@location(0) p: vec2<f32>, @builtin(instance_index) i: u32) -> Out {
    let x = (p.x * 0.5 + 0.5 + f32(i)) * 0.5 - 1.0;
    return Out(vec4<f32>(x, p.y, 0.5, 1.0), f32(i + 1u) * 0.25);
}
@fragment fn fs(i: Out) -> @location(0) vec4<f32> {
    return vec4<f32>(i.v, 0.0, 0.0, 1.0);
}
";

/// Adds one to each word a thread of the dispatch reaches.
const ADD_ONE: &str = "
@group(0) @binding(160) var<storage, read_write> words: array<u32>;
@compute @workgroup_size(1) fn cs(@builtin(global_invocation_id) id: vec3<u32>) {
    words[id.x] = words[id.x] + 1u;
}
";

/// Returns the little-endian bytes of words.
fn words(values: &[u32]) -> Vec<u8> {
    values.iter().flat_map(|w| w.to_le_bytes()).collect()
}

/// Draws and dispatches read their arguments from a buffer when they run, written by the CPU or by a
/// copy recorded before them: an indirect draw of one instance, an indexed one of two whose arguments
/// a copy wrote, an indexed one whose indices reach past its index buffer, which draws nothing, and,
/// with `INDIRECT_FIRST_INSTANCE`, a draw from the fourth instance. Arguments written after the
/// draws change none of them. With `COMPUTE`, an indirect dispatch of three groups adds one to three of four words.
pub fn indirect_draws_and_dispatches_read_their_arguments_when_they_run<B: Gpu>(mut b: B) {
    let has = b.caps().features;
    if !has.contains(Features::INDIRECT) {
        return;
    }
    const N: u32 = 4;
    let (t, v) = rgba8_target(&mut b, N);
    let quad = vertex_buffer(&mut b, &QUAD);
    let indices = buffer(&mut b, 16, BufferUsage::INDEX | BufferUsage::COPY_DST);
    b.write_buffer(&indices, 0, &words(&[0, 1, 2, 3]), WriteMode::Discard);
    let arguments = |b: &mut B, values: &[u32]| {
        let args = buffer(
            b,
            values.len() as u64 * 4,
            BufferUsage::INDIRECT | BufferUsage::COPY_SRC | BufferUsage::COPY_DST,
        );
        b.write_buffer(&args, 0, &words(values), WriteMode::Discard);
        args
    };
    let one = arguments(&mut b, &[4, 1, 0, 0]);
    // Zero instances until the copy below writes two.
    let copied = arguments(&mut b, &[4, 0, 0, 0, 0]);
    let two = arguments(&mut b, &[4, 2, 0, 0, 0]);
    let past = arguments(&mut b, &[4, 4, 1, 0, 0]);
    let fourth = arguments(&mut b, &[4, 1, 0, 3]);
    let p = program(&mut b, COLUMNS, "vs", "fs");
    let bl = blend(&mut b, opaque());
    let ds = depth_test(&mut b, None, false);
    let rs = raster(&mut b, CullMode::None);
    let vl = positions(&mut b);
    let vp = viewport(N, N);
    let streams = [Some(VertexBinding {
        buffer: &quad,
        offset: 0,
    })];
    let index = IndexBinding {
        buffer: &indices,
        offset: 0,
        format: IndexFormat::U32,
    };
    b.copy_buffer(&two, 0, &copied, 0, 20);
    b.submit();
    b.begin_pass(&color_pass::<B>(&v, LoadOp::Clear([0; 4])));
    let draw = |range| {
        call(
            &p,
            &bl,
            &ds,
            &rs,
            &vl,
            &streams,
            &vp,
            Topology::TriangleStrip,
            range,
        )
    };
    b.draw(&draw(DrawRange::Indirect {
        args: &one,
        offset: 0,
    }));
    for args in [&copied, &past] {
        b.draw(&DrawCall {
            index: Some(IndexBinding { ..index }),
            ..draw(DrawRange::IndexedIndirect { args, offset: 0 })
        });
    }
    let first_instance = has.contains(Features::INDIRECT_FIRST_INSTANCE);
    if first_instance {
        b.draw(&draw(DrawRange::Indirect {
            args: &fourth,
            offset: 0,
        }));
    }
    b.end_pass();
    for args in [&one, &copied, &fourth] {
        b.write_buffer(args, 0, &[0; 16], WriteMode::Ordered);
    }
    let got = read_texture(&mut b, region(&t, 0, 0, 0, 0), extent(N, N, 1), 4);
    let reds = [64, 128, 0, if first_instance { 255 } else { 0 }];
    let expected: Vec<u8> = (0..N * N)
        .flat_map(|i| {
            let red = reds[(i % N) as usize];
            [red, 0, 0, if red == 0 { 0 } else { 255 }]
        })
        .collect();
    assert_close(&got, &expected, 1, 4, N as usize);
    if has.contains(Features::COMPUTE) {
        let out = buffer(
            &mut b,
            16,
            BufferUsage::STORAGE | BufferUsage::COPY_SRC | BufferUsage::COPY_DST,
        );
        b.write_buffer(&out, 0, &words(&[10, 20, 30, 40]), WriteMode::Discard);
        let groups = arguments(&mut b, &[3, 1, 1]);
        let cs = shader(&mut b, ADD_ONE, "cs", ShaderStage::Compute);
        let program = b
            .create_program(&Program::Compute(&cs))
            .expect("create_program");
        let set = b
            .create_binding_set(&[BindingEntry {
                binding: 160,
                stages: StageSet::COMPUTE,
                resource: BindingResource::StorageBuffer {
                    range: BufferRange {
                        buffer: &out,
                        offset: 0,
                        size: 16,
                    },
                    writable: true,
                },
            }])
            .expect("create_binding_set");
        b.dispatch(&DispatchCall {
            program: &program,
            bindings: [Some(&set), None, None, None],
            immediates: &[],
            groups: DispatchGroups::Indirect {
                args: &groups,
                offset: 0,
            },
        })
        .expect("dispatch");
        assert_eq!(read_buffer(&mut b, &out, 0, 16), words(&[11, 21, 31, 40]));
    }
    ok(&mut b);
}

/// Returns the `u64`s of little-endian bytes.
fn u64s(bytes: &[u8]) -> Vec<u64> {
    bytes
        .chunks(8)
        .map(|c| u64::from_le_bytes(c.try_into().expect("eight bytes")))
        .collect()
}

/// Timestamps written between passes and copies read back in the order they were written, through
/// `read_queries` and through `resolve_queries` alike, and a second read of the same queries gives
/// the same values; `timestamps_disjoint` answers. Where `TIMESTAMPS` is declared.
pub fn timestamps_between_passes_read_back_in_order<B: Gpu>(mut b: B) {
    if !b.caps().features.contains(Features::TIMESTAMPS) {
        return;
    }
    const N: u32 = 4;
    let set = b
        .create_query_set(QueryKind::Timestamp, 4)
        .expect("create_query_set");
    let (_t, v) = rgba8_target(&mut b, N);
    let scratch = buffer(&mut b, 64, BufferUsage::COPY_DST | BufferUsage::COPY_SRC);
    b.write_timestamp(&set, 0).expect("write_timestamp");
    b.begin_pass(&color_pass::<B>(&v, LoadOp::Clear([0; 4])));
    b.end_pass();
    b.write_timestamp(&set, 1).expect("write_timestamp");
    b.clear_buffer(&scratch, 0, 64, &[7]);
    b.write_timestamp(&set, 2).expect("write_timestamp");
    let rb = b.read_queries(&set, 0, 3).expect("read_queries");
    b.submit();
    b.wait_read(&rb);
    let mut bytes = vec![0; 24];
    b.finish_read(rb, &mut bytes);
    let read = u64s(&bytes);
    assert!(
        read[0] <= read[1] && read[1] <= read[2],
        "timestamps out of the order written: {read:?}"
    );
    let resolved = buffer(&mut b, 32, BufferUsage::COPY_DST | BufferUsage::COPY_SRC);
    b.resolve_queries(&set, 0, 3, &resolved, 8)
        .expect("resolve_queries");
    assert_eq!(u64s(&read_buffer(&mut b, &resolved, 8, 24)), read);
    let rb = b.read_queries(&set, 1, 2).expect("read_queries");
    b.submit();
    b.wait_read(&rb);
    let mut again = vec![0; 16];
    b.finish_read(rb, &mut again);
    assert_eq!(u64s(&again), read[1..]);
    b.timestamps_disjoint().expect("timestamps_disjoint");
    ok(&mut b);
}

/// Writes the level count of the texture at binding 32, as a count of 255ths of red.
const LEVEL_COUNT: &str = "
@group(0) @binding(32) var t: texture_2d<f32>;
@vertex fn vs(@location(0) p: vec2<f32>) -> @builtin(position) vec4<f32> {
    return vec4<f32>(p, 0.5, 1.0);
}
@fragment fn fs() -> @location(0) vec4<f32> {
    return vec4<f32>(f32(textureNumLevels(t)) / 255.0, 0.0, 0.0, 1.0);
}
";

/// Writes the sample count of the multisampled texture at binding 32, as a count of 255ths of red.
const SAMPLE_COUNT: &str = "
@group(0) @binding(32) var t: texture_multisampled_2d<f32>;
@vertex fn vs(@location(0) p: vec2<f32>) -> @builtin(position) vec4<f32> {
    return vec4<f32>(p, 0.5, 1.0);
}
@fragment fn fs() -> @location(0) vec4<f32> {
    return vec4<f32>(f32(textureNumSamples(t)) / 255.0, 0.0, 0.0, 1.0);
}
";

/// Draws one texel with `source` reading `view` at binding 32 and returns its red.
fn asked<B: Gpu>(b: &mut B, source: &str, view: &B::TextureView) -> u8 {
    let (t, v) = rgba8_target(b, 1);
    let quad = vertex_buffer(b, &QUAD);
    let p = program(b, source, "vs", "fs");
    let bl = blend(b, opaque());
    let ds = depth_test(b, None, false);
    let rs = raster(b, CullMode::None);
    let vl = positions(b);
    let vp = viewport(1, 1);
    let set = b
        .create_binding_set(&[BindingEntry {
            binding: 32,
            stages: StageSet::FRAGMENT,
            resource: BindingResource::Texture(view),
        }])
        .expect("create_binding_set");
    let streams = [Some(VertexBinding {
        buffer: &quad,
        offset: 0,
    })];
    b.begin_pass(&color_pass::<B>(&v, LoadOp::Clear([0; 4])));
    b.draw(&DrawCall {
        bindings: [Some(&set), None, None, None],
        ..call(
            &p,
            &bl,
            &ds,
            &rs,
            &vl,
            &streams,
            &vp,
            Topology::TriangleStrip,
            vertices(0, 4),
        )
    });
    b.end_pass();
    read_texture(b, region(&t, 0, 0, 0, 0), extent(1, 1, 1), 4)[0]
}

/// Programs ask a texture its level count, a view counting its own levels, and, where
/// `MULTISAMPLE_READ` is declared too, a four-sample texture its sample count. Where
/// `TEXTURE_LEVEL_QUERY` is declared.
pub fn programs_ask_a_texture_its_levels_and_samples<B: Gpu>(mut b: B) {
    let has = b.caps().features;
    if !has.contains(Features::TEXTURE_LEVEL_QUERY) {
        return;
    }
    let tex = texture(
        &mut b,
        Format::Rgba8Unorm,
        (4, 4),
        1,
        3,
        TextureUsage::SAMPLE | TextureUsage::COPY_DST,
    );
    for (base_mip, mip_count) in [(0, 3), (1, 2)] {
        let levels = b
            .create_view(
                &tex,
                &TextureViewDesc {
                    format: Format::Rgba8Unorm,
                    dimension: ViewDimension::D2,
                    base_mip,
                    mip_count,
                    base_layer: 0,
                    layer_count: 1,
                    stencil: false,
                },
            )
            .expect("create_view");
        assert_eq!(
            u32::from(asked(&mut b, LEVEL_COUNT, &levels)),
            mip_count,
            "the levels of a view from level {base_mip}"
        );
    }
    if has.contains(Features::MULTISAMPLE_READ)
        && let Some((_ms, view)) = four_sample_target(&mut b, 1)
    {
        assert_eq!(asked(&mut b, SAMPLE_COUNT, &view), 4);
    }
    ok(&mut b);
}

/// Draws, at each pixel of a row, the texel of the same column of row 0 of the texture at binding 32.
const LOADED_ROW: &str = "
@group(0) @binding(32) var t: texture_2d<f32>;
@vertex fn vs(@location(0) p: vec2<f32>) -> @builtin(position) vec4<f32> {
    return vec4<f32>(p, 0.5, 1.0);
}
@fragment fn fs(@builtin(position) at: vec4<f32>) -> @location(0) vec4<f32> {
    return textureLoad(t, vec2<i32>(i32(at.x), 0), 0);
}
";

/// The `Bgra4Unorm` texels [`bgra4_texels_sample_and_copy_in_direct3d_bit_order`] writes, as red, green, blue and alpha
/// of 0 to 15 each.
const BGRA4_TEXELS: [[u16; 4]; 4] = [[3, 2, 1, 4], [0, 0, 0, 15], [15, 0, 15, 0], [12, 5, 10, 8]];

/// The bits of a `Bgra4Unorm` texel: blue in the low four, then green, red and alpha (Direct3D's `B4G4R4A4_UNORM`).
fn bgra4(rgba: [u16; 4]) -> u16 {
    let [r, g, b, a] = rgba;
    (a << 12) | (r << 8) | (g << 4) | b
}

/// `Bgra4Unorm` texels sample with each channel from its Direct3D bits (blue in the low four, alpha in the high), and
/// copy between buffers and textures as their bytes, at a buffer offset of one texel and a row pitch past the row.
/// Where the format is sampled.
pub fn bgra4_texels_sample_and_copy_in_direct3d_bit_order<B: Gpu>(mut b: B) {
    let format = Format::Bgra4Unorm;
    if !b.caps().formats.uses[format as usize].contains(FormatUse::SAMPLE) {
        return;
    }
    const N: u32 = 4;
    let bytes: Vec<u8> = BGRA4_TEXELS
        .iter()
        .flat_map(|t| bgra4(*t).to_le_bytes())
        .collect();
    let copied = TextureUsage::SAMPLE | TextureUsage::COPY_SRC | TextureUsage::COPY_DST;
    let tex = texture(&mut b, format, (N, 1), 1, 1, copied);
    b.write_texture(
        &region(&tex, 0, 0, 0, 0),
        extent(N, 1, 1),
        &bytes,
        N * 2,
        1,
        WriteMode::Ordered,
    );
    let sampled = view(&mut b, &tex, format);
    let (t, v) = rgba8_target(&mut b, N);
    let quad = vertex_buffer(&mut b, &QUAD);
    let p = program(&mut b, LOADED_ROW, "vs", "fs");
    let bl = blend(&mut b, opaque());
    let ds = depth_test(&mut b, None, false);
    let rs = raster(&mut b, CullMode::None);
    let vl = positions(&mut b);
    let vp = viewport(N, N);
    let set = b
        .create_binding_set(&[BindingEntry {
            binding: 32,
            stages: StageSet::FRAGMENT,
            resource: BindingResource::Texture(&sampled),
        }])
        .expect("create_binding_set");
    let streams = [Some(VertexBinding {
        buffer: &quad,
        offset: 0,
    })];
    b.begin_pass(&color_pass::<B>(&v, LoadOp::Clear([0; 4])));
    b.draw(&DrawCall {
        bindings: [Some(&set), None, None, None],
        ..call(
            &p,
            &bl,
            &ds,
            &rs,
            &vl,
            &streams,
            &vp,
            Topology::TriangleStrip,
            vertices(0, 4),
        )
    });
    b.end_pass();
    let got = read_texture(&mut b, region(&t, 0, 0, 0, 0), extent(N, N, 1), 4);
    // A 4-bit channel n is n / 15, which an 8-bit target holds as n * 17.
    let row: Vec<u8> = BGRA4_TEXELS
        .iter()
        .flat_map(|t| t.map(|n| (n * 17) as u8))
        .collect();
    assert_close(&got, &row.repeat(N as usize), 1, 4, N as usize);
    // The bytes copy out at an offset of one texel and a pitch of six texels, and back into a second texture.
    let (offset, pitch) = (2u32, 12u32);
    let size = u64::from(offset + pitch);
    let out = buffer(&mut b, size, BufferUsage::COPY_SRC | BufferUsage::COPY_DST);
    let before = pattern(size as usize, 5);
    b.write_buffer(&out, 0, &before, WriteMode::Ordered);
    let side = CopyBufferTexture {
        buffer: &out,
        offset: u64::from(offset),
        row_pitch: pitch,
        rows_per_layer: 1,
    };
    b.copy_texture_to_buffer(&region(&tex, 0, 0, 0, 0), &side, extent(N, 1, 1));
    let mut expected = before;
    expected[offset as usize..offset as usize + bytes.len()].copy_from_slice(&bytes);
    assert_eq!(read_buffer(&mut b, &out, 0, size), expected, "copied out");
    let second = texture(&mut b, format, (N, 1), 1, 1, copied);
    b.copy_buffer_to_texture(&side, &region(&second, 0, 0, 0, 0), extent(N, 1, 1));
    assert_eq!(
        read_texture(&mut b, region(&second, 0, 0, 0, 0), extent(N, 1, 1), 2),
        bytes,
        "copied in"
    );
    ok(&mut b);
}

/// A depth that rises from 0 at the left edge to 1 at the right, and constant colours.
const BOUNDED: &str = "
@vertex fn ramp(@location(0) p: vec2<f32>) -> @builtin(position) vec4<f32> {
    return vec4<f32>(p, (p.x + 1.0) * 0.5, 1.0);
}
@vertex fn level(@location(0) p: vec2<f32>) -> @builtin(position) vec4<f32> {
    return vec4<f32>(p, 0.5, 1.0);
}
@fragment fn green() -> @location(0) vec4<f32> {
    return vec4<f32>(0.0, 1.0, 0.0, 1.0);
}
@fragment fn red() -> @location(0) vec4<f32> {
    return vec4<f32>(1.0, 0.0, 0.0, 1.0);
}
@fragment fn blue() -> @location(0) vec4<f32> {
    return vec4<f32>(0.0, 0.0, 1.0, 1.0);
}
";

/// The depth bounds test keeps the fragments whose stored depth lies within the bounds, whatever
/// their own depth: over a stored depth of 1/8, 3/8, 5/8 and 7/8 in the four columns, a draw
/// bounded to 1/4 to 3/4 colours the middle two columns, one bounded to 0 to 1/2 the left two, and
/// a draw of a block without bounds after them every column. Where `DEPTH_BOUNDS` is declared;
/// bounds outside zero to one, or the low above the high, are refused there.
pub fn depth_bounds_keep_fragments_whose_stored_depth_lies_within<B: Gpu>(mut b: B) {
    if !b.caps().features.contains(Features::DEPTH_BOUNDS) {
        return;
    }
    const N: u32 = 4;
    let (t, v) = rgba8_target(&mut b, N);
    let (_, d) = depth_target(&mut b, N);
    let quad = vertex_buffer(&mut b, &QUAD);
    let bl = blend(&mut b, opaque());
    let rs = raster(&mut b, CullMode::None);
    let vl = positions(&mut b);
    let vp = viewport(N, N);
    let streams = [Some(VertexBinding {
        buffer: &quad,
        offset: 0,
    })];
    let bounded = |b: &mut B, bounds: Option<[f32; 2]>| {
        b.create_depth_stencil(&DepthStencilDesc {
            depth_compare: Some(CompareFn::Always),
            depth_write: bounds.is_none(),
            stencil: None,
            stencil_read_mask: [0xff; 2],
            stencil_write_mask: [0xff; 2],
            depth_bounds: bounds.map(|pair| pair.map(f32::to_bits)),
        })
    };
    for refused in [[-0.25, 0.5], [0.5, 1.5], [0.75, 0.25], [f32::NAN, 1.0]] {
        assert!(
            bounded(&mut b, Some(refused)).is_err(),
            "bounds {refused:?} taken"
        );
    }
    let writes = bounded(&mut b, None).expect("create_depth_stencil");
    let middle = bounded(&mut b, Some([0.25, 0.75])).expect("create_depth_stencil");
    let left = bounded(&mut b, Some([0.0, 0.5])).expect("create_depth_stencil");
    let ramp_green = program(&mut b, BOUNDED, "ramp", "green");
    let red = program(&mut b, BOUNDED, "level", "red");
    let blue = program(&mut b, BOUNDED, "level", "blue");
    let pass = |load: bool| {
        let mut pass = color_pass::<B>(
            &v,
            if load {
                LoadOp::Load
            } else {
                LoadOp::Clear([0; 4])
            },
        );
        pass.depth = Some(DepthAttachment {
            view: &d,
            depth: Some(AspectOps {
                load: if load {
                    LoadOp::Load
                } else {
                    LoadOp::Clear(1.0f32.to_bits())
                },
                store: StoreOp::Store,
                read_only: false,
            }),
            stencil: None,
        });
        pass
    };
    let draw = |b: &mut B, p: &<B as Gpu>::Program, ds| {
        b.draw(&call(
            p,
            &bl,
            ds,
            &rs,
            &vl,
            &streams,
            &vp,
            Topology::TriangleStrip,
            vertices(0, 4),
        ));
    };
    let (g, r, bu) = ([0, 255, 0, 255], [255, 0, 0, 255], [0, 0, 255, 255]);
    let rows = |columns: [[u8; 4]; 4]| columns.concat().repeat(N as usize);
    b.begin_pass(&pass(false));
    draw(&mut b, &ramp_green, &writes);
    draw(&mut b, &red, &middle);
    b.end_pass();
    let got = read_texture(&mut b, region(&t, 0, 0, 0, 0), extent(N, N, 1), 4);
    assert_eq!(got, rows([g, r, r, g]), "bounded to 1/4 to 3/4");
    b.begin_pass(&pass(true));
    draw(&mut b, &blue, &left);
    b.end_pass();
    let got = read_texture(&mut b, region(&t, 0, 0, 0, 0), extent(N, N, 1), 4);
    assert_eq!(got, rows([bu, bu, r, g]), "bounded to 0 to 1/2");
    b.begin_pass(&pass(true));
    draw(&mut b, &blue, &left);
    draw(&mut b, &red, &writes);
    b.end_pass();
    let got = read_texture(&mut b, region(&t, 0, 0, 0, 0), extent(N, N, 1), 4);
    assert_eq!(got, rows([r, r, r, r]), "no bounds after bounds");
    ok(&mut b);
}

/// Makes one entry point of `source`, validated with `capabilities` beyond what [`shader()`] takes.
fn shader_with<B: Gpu>(
    b: &mut B,
    source: &str,
    entry: &str,
    stage: ShaderStage,
    capabilities: naga::valid::Capabilities,
) -> B::Shader {
    let module = naga::front::wgsl::parse_str(source).expect("test program parses");
    let info = naga::valid::Validator::new(naga::valid::ValidationFlags::all(), capabilities)
        .validate(&module)
        .expect("test program validates");
    let mut hasher = blake3::Hasher::new();
    hasher.update(source.as_bytes());
    hasher.update(entry.as_bytes());
    b.create_shader(&ShaderModule {
        module,
        info,
        entry_point: entry.into(),
        stage,
        key: *hasher.finalize().as_bytes(),
    })
    .expect("create_shader")
}

/// Makes a render program of two entry points of `source`, validated with `capabilities`.
fn program_with<B: Gpu>(
    b: &mut B,
    source: &str,
    vs: &str,
    fs: &str,
    capabilities: naga::valid::Capabilities,
) -> B::Program {
    let v = shader_with(b, source, vs, ShaderStage::Vertex, capabilities);
    let f = shader_with(b, source, fs, ShaderStage::Fragment, capabilities);
    b.create_program(&Program::Render {
        vertex: &v,
        fragment: Some(&f),
    })
    .expect("create_program")
}

/// The fixed states of these tests' draws into an `rgba8unorm` target: opaque or adding, no depth, no culling, and one
/// stream of positions.
struct Fixed<B: Gpu> {
    blend: B::Blend,
    depth: B::DepthStencil,
    raster: B::Raster,
    layout: B::VertexLayout,
}

fn fixed<B: Gpu>(b: &mut B, adding: bool) -> Fixed<B> {
    let target = if adding {
        let add = BlendComponent {
            src: BlendFactor::One,
            dst: BlendFactor::One,
            op: BlendOp::Add,
        };
        RenderTargetBlend {
            blend: Some((add, add)),
            writes: ColorWrites::all(),
        }
    } else {
        opaque()
    };
    Fixed {
        blend: blend(b, target),
        depth: depth_test(b, None, false),
        raster: raster(b, CullMode::None),
        layout: positions(b),
    }
}

/// Draws `range` of the positions `points` as `topology` with `program` into a new `n` by `n` target cleared to zero,
/// with `bindings` and `viewports`, and returns the target's texels.
#[allow(clippy::too_many_arguments)]
fn drawn<B: Gpu>(
    b: &mut B,
    n: u32,
    program: &B::Program,
    fixed: &Fixed<B>,
    points: &[f32],
    topology: Topology,
    range: DrawRange<'_, B>,
    bindings: Option<&B::BindingSet>,
    viewports: &[Viewport],
) -> Vec<u8> {
    let (t, v) = rgba8_target(b, n);
    let stream = vertex_buffer(b, points);
    let streams = [Some(VertexBinding {
        buffer: &stream,
        offset: 0,
    })];
    b.begin_pass(&color_pass::<B>(&v, LoadOp::Clear([0; 4])));
    b.draw(&DrawCall {
        bindings: [bindings, None, None, None],
        ..call(
            program,
            &fixed.blend,
            &fixed.depth,
            &fixed.raster,
            &fixed.layout,
            &streams,
            viewports,
            topology,
            range,
        )
    });
    b.end_pass();
    read_texture(b, region(&t, 0, 0, 0, 0), extent(n, n, 1), 4)
}

/// Returns `n` by `n` texels of which those `inside` hold `texel` and the others zero.
fn texels_where(n: u32, texel: [u8; 4], inside: impl Fn(u32, u32) -> bool) -> Vec<u8> {
    (0..n)
        .flat_map(|y| (0..n).map(move |x| (x, y)))
        .flat_map(|(x, y)| if inside(x, y) { texel } else { [0; 4] })
        .collect()
}

/// Three triangles that each cover the whole target, as a list.
const COVERING_THRICE: [f32; 18] = [
    -1.0, -1.0, 3.0, -1.0, -1.0, 3.0, -1.0, -1.0, 3.0, -1.0, -1.0, 3.0, -1.0, -1.0, 3.0, -1.0,
    -1.0, 3.0,
];

/// Writes the primitive's index plus one, in steps of 20/255 of red.
const PRIMITIVE_NUMBERED: &str = "
enable primitive_index;
@vertex fn vs(@location(0) p: vec2<f32>) -> @builtin(position) vec4<f32> {
    return vec4<f32>(p, 0.5, 1.0);
}
@fragment fn fs(@builtin(primitive_index) i: u32) -> @location(0) vec4<f32> {
    return vec4<f32>(f32(i + 1u) * 20.0 / 255.0, 0.0, 0.0, 1.0);
}
";

/// Fragment programs read the index of their primitive within the draw, counted from zero whatever the draw's first
/// vertex: of three triangles covering the target, the last drawn (index 2) is what an opaque draw leaves, the three
/// add up to 1 + 2 + 3 steps, and a draw of the last two from its fourth vertex leaves index 1. Where
/// `PRIMITIVE_INDEX` is declared.
pub fn fragments_read_the_index_of_their_primitive<B: Gpu>(mut b: B) {
    if !b.caps().features.contains(Features::PRIMITIVE_INDEX) {
        return;
    }
    const N: u32 = 4;
    let capabilities = naga::valid::Capabilities::PRIMITIVE_INDEX;
    let p = program_with(&mut b, PRIMITIVE_NUMBERED, "vs", "fs", capabilities);
    let vp = viewport(N, N);
    let red = |steps: u8| [steps * 20, 0, 0, 255];
    for (adding, first, count, wanted) in [
        (false, 0, 9, red(3)),
        (true, 0, 9, [120, 0, 0, 255]),
        (false, 3, 6, red(2)),
    ] {
        let states = fixed(&mut b, adding);
        let got = drawn(
            &mut b,
            N,
            &p,
            &states,
            &COVERING_THRICE,
            Topology::TriangleList,
            vertices(first, count),
            None,
            &vp,
        );
        // Adding three opaque alphas saturates alpha at one.
        assert_close(
            &got,
            &texels_where(N, wanted, |_, _| true),
            1,
            4,
            N as usize,
        );
    }
    ok(&mut b);
}

/// Each invocation reads one 32-bit integer and writes eleven words: its negation, its bitwise
/// complement as a signed and as an unsigned integer, its conversions to `u32`, to `bool`, to `f32`, the
/// `bool`'s conversions to `f32`, `u32` and `i32`; then the integer read again after those writes into
/// another buffer of its group, and a word of the buffer at its binding in group 1, read after it wrote
/// its own buffer at that binding in group 0.
const UNARY: &str = "
@group(0) @binding(161) var<storage, read_write> ints: array<i32>;
@group(0) @binding(162) var<storage, read_write> outs: array<u32>;
@group(1) @binding(161) var<storage, read_write> other: array<u32>;
@compute @workgroup_size(1) fn cs(@builtin(global_invocation_id) id: vec3<u32>) {
    let i = ints[id.x];
    let u = bitcast<u32>(i);
    let at = id.x * 11u;
    outs[at] = bitcast<u32>(-i);
    outs[at + 1u] = bitcast<u32>(~i);
    outs[at + 2u] = ~u;
    outs[at + 3u] = u32(i);
    outs[at + 4u] = select(0u, 1u, bool(i));
    outs[at + 5u] = bitcast<u32>(f32(i));
    outs[at + 6u] = bitcast<u32>(f32(bool(i)));
    outs[at + 7u] = u32(bool(i));
    outs[at + 8u] = bitcast<u32>(i32(bool(i)));
    outs[at + 9u] = bitcast<u32>(ints[id.x]);
    ints[id.x] = 99;
    outs[at + 10u] = other[id.x];
}
";

/// Programs negate, complement and convert integers and booleans as WGSL says (negation wraps, a
/// conversion between `i32` and `u32` keeps the bits, a `bool` is whether the integer is not zero and
/// converts to one or zero, an integer converts to the nearest `f32`), and an invocation's writes into
/// one buffer are not read from a buffer at another binding of its group, nor at the same binding of
/// another group. Where `COMPUTE` is declared.
pub fn programs_compute_integer_unary_operations_and_conversions<B: Gpu>(mut b: B) {
    if !b.caps().features.contains(Features::COMPUTE) {
        ok(&mut b);
        return;
    }
    let ints = [0i32, 1, -1, 5, -7, i32::MIN, i32::MAX, 123_456_789];
    let n = ints.len() as u64;
    let usage = BufferUsage::STORAGE | BufferUsage::COPY_SRC | BufferUsage::COPY_DST;
    let input = buffer(&mut b, n * 4, usage);
    let bytes: Vec<u8> = ints.iter().flat_map(|i| i.to_le_bytes()).collect();
    b.write_buffer(&input, 0, &bytes, WriteMode::Ordered);
    let outs = buffer(&mut b, n * 11 * 4, usage);
    let other = buffer(&mut b, n * 4, usage);
    let others: Vec<u32> = (0..n as u32).map(|k| 0xa5a5_0000 + k).collect();
    let bytes: Vec<u8> = others.iter().flat_map(|w| w.to_le_bytes()).collect();
    b.write_buffer(&other, 0, &bytes, WriteMode::Ordered);
    let cs = shader(&mut b, UNARY, "cs", ShaderStage::Compute);
    let program = b
        .create_program(&Program::Compute(&cs))
        .expect("create_program");
    fn storage<B: Gpu>(binding: u32, buffer: &B::Buffer, size: u64) -> BindingEntry<'_, B> {
        BindingEntry {
            binding,
            stages: StageSet::COMPUTE,
            resource: BindingResource::StorageBuffer {
                range: BufferRange {
                    buffer,
                    offset: 0,
                    size,
                },
                writable: true,
            },
        }
    }
    let first = b
        .create_binding_set(&[
            storage::<B>(161, &input, n * 4),
            storage::<B>(162, &outs, n * 44),
        ])
        .expect("create_binding_set");
    let second = b
        .create_binding_set(&[storage::<B>(161, &other, n * 4)])
        .expect("create_binding_set");
    b.dispatch(&DispatchCall {
        program: &program,
        bindings: [Some(&first), Some(&second), None, None],
        immediates: &[],
        groups: DispatchGroups::Direct([n as u32, 1, 1]),
    })
    .expect("dispatch");
    let got: Vec<u32> = read_buffer(&mut b, &outs, 0, n * 44)
        .as_chunks::<4>()
        .0
        .iter()
        .map(|w| u32::from_le_bytes(*w))
        .collect();
    for (k, &i) in ints.iter().enumerate() {
        let truth = u32::from(i != 0);
        let want = [
            i.wrapping_neg() as u32,
            !i as u32,
            !(i as u32),
            i as u32,
            truth,
            (i as f32).to_bits(),
            f32::from(u8::from(i != 0)).to_bits(),
            truth,
            truth,
            i as u32,
            others[k],
        ];
        assert_eq!(&got[k * 11..k * 11 + 11], &want, "the words of {i}");
    }
    ok(&mut b);
}

/// Converts each word's float to a 16-bit float and back, and adds 1 to 2048 in 16-bit floats.
const HALVES: &str = "
enable f16;
@group(0) @binding(160) var<storage, read_write> words: array<f32>;
@compute @workgroup_size(1) fn cs(@builtin(global_invocation_id) id: vec3<u32>) {
    let h = f16(words[id.x]);
    words[id.x] = f32(h);
    if id.x == 0u {
        let sum = f16(2048.0) + f16(words[4] * 0.0 + 1.0);
        words[5] = f32(sum);
    }
}
";

/// Programs compute in 16-bit floats: a third, 2049 and 65504 converted to 16 bits and back are one of the two
/// nearest 16-bit floats (and not the 32-bit value), the smallest 16-bit subnormal stays, and 2048 + 1 in 16 bits is
/// 2048 or 2050. Where `SHADER_F16` and `COMPUTE` are declared.
pub fn programs_compute_in_16_bit_floats<B: Gpu>(mut b: B) {
    let has = b.caps().features;
    if !has.contains(Features::SHADER_F16 | Features::COMPUTE) {
        return;
    }
    let third = 1.0f32 / 3.0;
    let smallest = 2.0f32.powi(-24);
    let inputs = [third, 2049.0, 65504.0, smallest, 0.0, 0.0];
    let size = (inputs.len() * 4) as u64;
    let words = buffer(
        &mut b,
        size,
        BufferUsage::STORAGE | BufferUsage::COPY_SRC | BufferUsage::COPY_DST,
    );
    b.write_buffer(&words, 0, &floats(&inputs), WriteMode::Ordered);
    let cs = shader_with(
        &mut b,
        HALVES,
        "cs",
        ShaderStage::Compute,
        naga::valid::Capabilities::SHADER_FLOAT16,
    );
    let program = b
        .create_program(&Program::Compute(&cs))
        .expect("create_program");
    let set = b
        .create_binding_set(&[BindingEntry {
            binding: 160,
            stages: StageSet::COMPUTE,
            resource: BindingResource::StorageBuffer {
                range: BufferRange {
                    buffer: &words,
                    offset: 0,
                    size,
                },
                writable: true,
            },
        }])
        .expect("create_binding_set");
    b.dispatch(&DispatchCall {
        program: &program,
        bindings: [Some(&set), None, None, None],
        immediates: &[],
        groups: DispatchGroups::Direct([4, 1, 1]),
    })
    .expect("dispatch");
    let got: Vec<f32> = read_buffer(&mut b, &words, 0, size)
        .as_chunks::<4>()
        .0
        .iter()
        .map(|w| f32::from_le_bytes(*w))
        .collect();
    // The 16-bit floats either side of a third: 0x3555 and 0x3556.
    let nearest_third = [0.333_251_95f32, 0.333_496_1];
    assert!(
        nearest_third.contains(&got[0]),
        "a third in 16 bits: {}",
        got[0]
    );
    assert!(
        [2048.0, 2050.0].contains(&got[1]),
        "2049 in 16 bits: {}",
        got[1]
    );
    assert_eq!(got[2], 65504.0, "the largest 16-bit float");
    assert_eq!(got[3], smallest, "the smallest 16-bit subnormal");
    assert!(
        [2048.0, 2050.0].contains(&got[5]),
        "2048 + 1 in 16 bits: {}",
        got[5]
    );
    ok(&mut b);
}

/// A vertex program that writes a word for each vertex it runs.
const VERTEX_WRITES: &str = "
@group(0) @binding(160) var<storage, read_write> words: array<u32>;
@vertex fn vs(@builtin(vertex_index) i: u32, @location(0) p: vec2<f32>) -> @builtin(position) vec4<f32> {
    words[i] = i * 10u + 7u;
    return vec4<f32>(p, 0.5, 1.0);
}
@fragment fn fs() -> @location(0) vec4<f32> {
    return vec4<f32>(0.0, 1.0, 0.0, 1.0);
}
";

/// Vertex programs write storage buffers: each of a strip's four vertices writes its word, from the draw's first
/// vertex on, leaving the words before it, and the strip still draws; bound to fewer words than the vertices write, no
/// write lands past the bound range. Where `VERTEX_STORAGE_WRITE` is declared.
pub fn vertex_programs_write_storage_buffers<B: Gpu>(mut b: B) {
    if !b.caps().features.contains(Features::VERTEX_STORAGE_WRITE) {
        return;
    }
    const N: u32 = 4;
    let size = 6 * 4;
    let words = buffer(
        &mut b,
        size,
        BufferUsage::STORAGE | BufferUsage::COPY_SRC | BufferUsage::COPY_DST,
    );
    b.write_buffer(&words, 0, &[0xee; 24], WriteMode::Ordered);
    let p = program_with(
        &mut b,
        VERTEX_WRITES,
        "vs",
        "fs",
        naga::valid::Capabilities::empty(),
    );
    let set = b
        .create_binding_set(&[BindingEntry {
            binding: 160,
            stages: StageSet::VERTEX,
            resource: BindingResource::StorageBuffer {
                range: BufferRange {
                    buffer: &words,
                    offset: 0,
                    size,
                },
                writable: true,
            },
        }])
        .expect("create_binding_set");
    let states = fixed(&mut b, false);
    let mut points = vec![0.0; 4];
    points.extend(QUAD);
    let got = drawn(
        &mut b,
        N,
        &p,
        &states,
        &points,
        Topology::TriangleStrip,
        vertices(2, 4),
        Some(&set),
        &viewport(N, N),
    );
    assert_eq!(got, texels_where(N, [0, 255, 0, 255], |_, _| true));
    let mut expected = vec![0xee; 8];
    for i in 2..6u32 {
        expected.extend((i * 10 + 7).to_le_bytes());
    }
    assert_eq!(read_buffer(&mut b, &words, 0, size), expected);
    // Bound to its first four words only, the writes of vertices 4 and 5 stay inside those four.
    b.write_buffer(&words, 0, &[0xee; 24], WriteMode::Ordered);
    let short = b
        .create_binding_set(&[BindingEntry {
            binding: 160,
            stages: StageSet::VERTEX,
            resource: BindingResource::StorageBuffer {
                range: BufferRange {
                    buffer: &words,
                    offset: 0,
                    size: 16,
                },
                writable: true,
            },
        }])
        .expect("create_binding_set");
    drawn(
        &mut b,
        N,
        &p,
        &states,
        &points,
        Topology::TriangleStrip,
        vertices(2, 4),
        Some(&short),
        &viewport(N, N),
    );
    let got = read_buffer(&mut b, &words, 0, size);
    assert_eq!(&got[..8], &[0xee; 8], "the words before the first vertex's");
    assert_eq!(&got[8..12], &27u32.to_le_bytes(), "the first vertex's word");
    assert_eq!(&got[16..], &[0xee; 8], "the words past the bound range");
    ok(&mut b);
}

/// Clips the quad by two distances: its x, and minus its y.
const CLIPPED: &str = "
enable clip_distances;
struct Out { @builtin(position) p: vec4<f32>, @builtin(clip_distances) d: array<f32, 2> }
@vertex fn vs(@location(0) p: vec2<f32>) -> Out {
    return Out(vec4<f32>(p, 0.5, 1.0), array<f32, 2>(p.x, -p.y));
}
@fragment fn fs() -> @location(0) vec4<f32> {
    return vec4<f32>(0.0, 1.0, 0.0, 1.0);
}
";

/// The last vertex stage's clip distances clip what they make negative: with distances x and -y over the full quad,
/// only the quarter of positive x and negative y (the right half's lower rows, y down) is drawn. Where
/// `CLIP_DISTANCE` is declared.
pub fn clip_distances_clip_where_they_are_negative<B: Gpu>(mut b: B) {
    if !b.caps().features.contains(Features::CLIP_DISTANCE) {
        return;
    }
    const N: u32 = 4;
    let p = program_with(
        &mut b,
        CLIPPED,
        "vs",
        "fs",
        naga::valid::Capabilities::CLIP_DISTANCES,
    );
    let states = fixed(&mut b, false);
    let got = drawn(
        &mut b,
        N,
        &p,
        &states,
        &QUAD,
        Topology::TriangleStrip,
        vertices(0, 4),
        None,
        &viewport(N, N),
    );
    assert_eq!(
        got,
        texels_where(N, [0, 255, 0, 255], |x, y| x >= N / 2 && y >= N / 2)
    );
    ok(&mut b);
}

/// Viewports at fractions of a pixel map positions to sub-pixel precision: the full quad through a viewport from
/// (0.75, 0.25), 1.5 wide and 2.5 high, covers the pixel centres within it, column 1 of rows 0 to 2; rounding the
/// viewport to whole pixels covers others. Where `FRACTIONAL_VIEWPORT` is declared.
pub fn fractional_viewports_cover_the_centres_within_them<B: Gpu>(mut b: B) {
    if !b.caps().features.contains(Features::FRACTIONAL_VIEWPORT) {
        return;
    }
    const N: u32 = 4;
    let p = program(&mut b, CONSTANT_GREEN, "vs", "fs");
    let states = fixed(&mut b, false);
    let viewports = [Viewport {
        x: 0.75f32.to_bits(),
        y: 0.25f32.to_bits(),
        width: 1.5f32.to_bits(),
        height: 2.5f32.to_bits(),
        min_depth: 0.0f32.to_bits(),
        max_depth: 1.0f32.to_bits(),
    }];
    let got = drawn(
        &mut b,
        N,
        &p,
        &states,
        &QUAD,
        Topology::TriangleStrip,
        vertices(0, 4),
        None,
        &viewports,
    );
    assert_eq!(
        got,
        texels_where(N, [0, 255, 0, 255], |x, y| x == 1 && y <= 2)
    );
    ok(&mut b);
}

/// The full quad in green.
const CONSTANT_GREEN: &str = "
@vertex fn vs(@location(0) p: vec2<f32>) -> @builtin(position) vec4<f32> {
    return vec4<f32>(p, 0.5, 1.0);
}
@fragment fn fs() -> @location(0) vec4<f32> {
    return vec4<f32>(0.0, 1.0, 0.0, 1.0);
}
";

/// Combinations prepared ahead of their draws draw as those built at the draw: two programs prepared, one of them
/// twice, and a third whose program is destroyed once prepared, before the others draw. Where `BACKGROUND_PREPARE` is
/// declared.
pub fn prepared_combinations_draw_as_those_built_at_the_draw<B: Gpu>(mut b: B) {
    if !b.caps().features.contains(Features::BACKGROUND_PREPARE) {
        return;
    }
    const N: u32 = 4;
    let constant = program(&mut b, CONSTANT, "vs", "fs");
    let green = program(&mut b, CONSTANT_GREEN, "vs", "fs");
    let dropped = program(&mut b, CONSTANT_GREEN, "vs", "fs");
    let states = fixed(&mut b, false);
    let mut colors = [None; MAX_COLOR_TARGETS];
    colors[0] = Some(Format::Rgba8Unorm);
    let targets = TargetLayout {
        colors,
        depth_stencil: None,
        samples: 1,
    };
    for program in [&constant, &green, &constant, &dropped] {
        b.prepare(&PrepareDesc {
            program,
            blend: &states.blend,
            depth_stencil: &states.depth,
            raster: &states.raster,
            vertex_layout: &states.layout,
            targets,
            topology: Topology::TriangleStrip,
            layouts: Default::default(),
        });
    }
    b.destroy(Object::Program(dropped));
    for (program, texel) in [(&constant, ROUNDED_BYTES), (&green, [0, 255, 0, 255])] {
        let got = drawn(
            &mut b,
            N,
            program,
            &states,
            &QUAD,
            Topology::TriangleStrip,
            vertices(0, 4),
            None,
            &viewport(N, N),
        );
        assert_eq!(got, texels_where(N, texel, |_, _| true));
    }
    ok(&mut b);
}

/// Per-instance streams of rates other than one advance once every that many instances from the draw's first instance,
/// and a rate of zero gives every instance the first instance's element: eight instances, each drawn into its own
/// column, take red, green and blue from streams of rates 0, 2 and 3. Where [`Features::INSTANCE_STEP_RATE`] is
/// declared; the first instance is 0 where [`Features::BASE_VERTEX_INSTANCE`] is not.
pub fn instances_step_through_their_streams_at_each_streams_rate<B: Gpu>(mut b: B) {
    if !b.caps().features.contains(Features::INSTANCE_STEP_RATE) {
        return;
    }
    const N: u32 = 8;
    let first = if b.caps().features.contains(Features::BASE_VERTEX_INSTANCE) {
        2
    } else {
        0
    };
    const STEPPED: &str = "
    struct Out { @builtin(position) pos: vec4<f32>, @location(0) @interpolate(flat) c: vec4<f32> }
    struct Params { first: f32 }
    @group(0) @binding(0) var<uniform> params: Params;
    @vertex fn vs(@location(0) p: vec2<f32>, @location(1) never: f32, @location(2) halves: f32,
                  @location(3) thirds: f32, @builtin(instance_index) i: u32) -> Out {
        let x = (p.x + 1.0 + 2.0 * (f32(i) - params.first)) / 8.0 - 1.0;
        return Out(vec4<f32>(x, p.y, 0.5, 1.0), vec4<f32>(never, halves, thirds, 1.0));
    }
    @fragment fn fs(i: Out) -> @location(0) vec4<f32> {
        return i.c;
    }
    ";
    let rates = [0u32, 2, 3];
    // Element `k` of stream `s` holds `(40 s + 10 (k + 1)) / 255`; each stream holds exactly the elements it reads.
    let value = |s: usize, k: u32| (40 * s as u32 + 10 * (k + 1)) as f32 / 255.0;
    let element = |rate: u32, column: u32| first + column.checked_div(rate).unwrap_or(0);
    let (t, v) = rgba8_target(&mut b, N);
    let quad = vertex_buffer(&mut b, &QUAD);
    let streams_of: Vec<_> = rates
        .iter()
        .enumerate()
        .map(|(s, &rate)| {
            let elements = element(rate, N - 1) + 1;
            let values: Vec<f32> = (0..elements).map(|k| value(s, k)).collect();
            vertex_buffer(&mut b, &values)
        })
        .collect();
    let uniforms = buffer(&mut b, 16, BufferUsage::UNIFORM | BufferUsage::COPY_DST);
    b.write_buffer(
        &uniforms,
        0,
        &floats(&[first as f32, 0.0, 0.0, 0.0]),
        WriteMode::Discard,
    );
    let set = b
        .create_binding_set(&[BindingEntry {
            binding: 0,
            stages: StageSet::VERTEX,
            resource: BindingResource::UniformBuffer(BufferRange {
                buffer: &uniforms,
                offset: 0,
                size: 16,
            }),
        }])
        .expect("create_binding_set");
    let p = program(&mut b, STEPPED, "vs", "fs");
    let bl = blend(&mut b, opaque());
    let ds = depth_test(&mut b, None, false);
    let rs = raster(&mut b, CullMode::None);
    let mut desc = VertexLayoutDesc {
        streams: [None; MAX_VERTEX_STREAMS],
        attributes: [None; MAX_VERTEX_STREAMS],
    };
    desc.streams[0] = Some(VertexStream {
        stride: 8,
        step: StepMode::Vertex,
    });
    desc.attributes[0] = Some(VertexAttribute {
        location: 0,
        stream: 0,
        offset: 0,
        format: VertexFormat::Float32x2,
    });
    for (s, &rate) in rates.iter().enumerate() {
        desc.streams[s + 1] = Some(VertexStream {
            stride: 4,
            step: StepMode::Instance(rate),
        });
        desc.attributes[s + 1] = Some(VertexAttribute {
            location: s as u32 + 1,
            stream: s as u8 + 1,
            offset: 0,
            format: VertexFormat::Float32x1,
        });
    }
    let vl = b.create_vertex_layout(&desc).expect("create_vertex_layout");
    let vp = viewport(N, N);
    let mut streams = vec![Some(VertexBinding {
        buffer: &quad,
        offset: 0,
    })];
    streams.extend(
        streams_of
            .iter()
            .map(|buffer| Some(VertexBinding { buffer, offset: 0 })),
    );
    b.begin_pass(&color_pass::<B>(&v, LoadOp::Clear([0; 4])));
    b.draw(&DrawCall {
        bindings: [Some(&set), None, None, None],
        ..call(
            &p,
            &bl,
            &ds,
            &rs,
            &vl,
            &streams,
            &vp,
            Topology::TriangleStrip,
            DrawRange::Vertices {
                first: 0,
                count: 4,
                first_instance: first,
                instances: N,
            },
        )
    });
    b.end_pass();
    let got = read_texture(&mut b, region(&t, 0, 0, 0, 0), extent(N, N, 1), 4);
    let mut expected = Vec::new();
    for _ in 0..N {
        for column in 0..N {
            for (s, &rate) in rates.iter().enumerate() {
                expected.push((value(s, element(rate, column)) * 255.0).round() as u8);
            }
            expected.push(255);
        }
    }
    assert_close(&got, &expected, 1, 4, N as usize);
    ok(&mut b);
}

/// A stream of a format some APIs lack (`unorm8x3`, which a back end may widen on the host before the draw), drawn
/// twice from one buffer: the left half of the target from vertices 0 to 3, then the right half from vertices 4 to 7,
/// the second draw in the first's pass. Each half takes its vertices' color.
pub fn a_stream_widened_on_the_host_drawn_again_in_one_pass_reads_its_elements<B: Gpu>(b: B) {
    stream_drawn_twice(b, false);
}

/// The same, the second draw in a pass after the first's, which is not yet submitted.
pub fn a_stream_widened_on_the_host_drawn_again_in_a_later_pass_reads_its_elements<B: Gpu>(b: B) {
    stream_drawn_twice(b, true);
}

/// Draws the left and the right half of a 2 by 2 target, each a strip of four vertices whose `unorm8x3` color the
/// fragments take flat, in one pass or (`later`) the second in a pass of its own.
fn stream_drawn_twice<B: Gpu>(mut b: B, later: bool) {
    const N: u32 = 2;
    const COLORED: &str = "
    struct Out { @builtin(position) pos: vec4<f32>, @location(0) @interpolate(flat) c: vec4<f32> }
    @vertex fn vs(@location(0) p: vec2<f32>, @location(1) c: vec3<f32>) -> Out {
        return Out(vec4<f32>(p, 0.5, 1.0), vec4<f32>(c, 1.0));
    }
    @fragment fn fs(i: Out) -> @location(0) vec4<f32> {
        return i.c;
    }
    ";
    const HALVES: [f32; 16] = [
        -1.0, -1.0, -1.0, 1.0, 0.0, -1.0, 0.0, 1.0, 0.0, -1.0, 0.0, 1.0, 1.0, -1.0, 1.0, 1.0,
    ];
    let colors: [[u8; 3]; 2] = [[200, 40, 120], [30, 220, 90]];
    // Four elements of each half's color, each three bytes and one of padding.
    let elements: Vec<u8> = colors
        .iter()
        .flat_map(|c| [c[0], c[1], c[2], 0].repeat(4))
        .collect();
    let (t, v) = rgba8_target(&mut b, N);
    let positions_buffer = vertex_buffer(&mut b, &HALVES);
    let colors_buffer = buffer(
        &mut b,
        elements.len() as u64,
        BufferUsage::VERTEX | BufferUsage::COPY_DST,
    );
    b.write_buffer(&colors_buffer, 0, &elements, WriteMode::Discard);
    let p = program(&mut b, COLORED, "vs", "fs");
    let bl = blend(&mut b, opaque());
    let ds = depth_test(&mut b, None, false);
    let rs = raster(&mut b, CullMode::None);
    let mut desc = VertexLayoutDesc {
        streams: [None; MAX_VERTEX_STREAMS],
        attributes: [None; MAX_VERTEX_STREAMS],
    };
    desc.streams[0] = Some(VertexStream {
        stride: 8,
        step: StepMode::Vertex,
    });
    desc.attributes[0] = Some(VertexAttribute {
        location: 0,
        stream: 0,
        offset: 0,
        format: VertexFormat::Float32x2,
    });
    desc.streams[1] = Some(VertexStream {
        stride: 4,
        step: StepMode::Vertex,
    });
    desc.attributes[1] = Some(VertexAttribute {
        location: 1,
        stream: 1,
        offset: 0,
        format: VertexFormat::Unorm8x3,
    });
    let vl = b.create_vertex_layout(&desc).expect("create_vertex_layout");
    let vp = viewport(N, N);
    let streams = [
        Some(VertexBinding {
            buffer: &positions_buffer,
            offset: 0,
        }),
        Some(VertexBinding {
            buffer: &colors_buffer,
            offset: 0,
        }),
    ];
    b.begin_pass(&color_pass::<B>(&v, LoadOp::Clear([0; 4])));
    for half in 0..2 {
        if later && half == 1 {
            b.end_pass();
            b.begin_pass(&color_pass::<B>(&v, LoadOp::Load));
        }
        b.draw(&call(
            &p,
            &bl,
            &ds,
            &rs,
            &vl,
            &streams,
            &vp,
            Topology::TriangleStrip,
            vertices(half * 4, 4),
        ));
    }
    b.end_pass();
    let got = read_texture(&mut b, region(&t, 0, 0, 0, 0), extent(N, N, 1), 4);
    let row: Vec<u8> = colors
        .iter()
        .flat_map(|c| [c[0], c[1], c[2], 255])
        .collect();
    assert_close(&got, &row.repeat(N as usize), 1, 4, N as usize);
    ok(&mut b);
}

/// Where the back end captures (`TRANSFORM_FEEDBACK`), a capture that also draws, inside a pass: an indexed strip of
/// 16-bit indices with a restart and a base vertex of one, two instances from the first instance (2 where
/// `BASE_VERTEX_INSTANCE` is declared, else 0), writes each whole triangle's vertex number, instance number and x in
/// draw order, instance after instance, and draws the triangles, which cover the target.
pub fn captures_while_drawing_write_indexed_instances_in_draw_order<B: Gpu>(mut b: B) {
    if !b.caps().features.contains(Features::TRANSFORM_FEEDBACK) {
        return;
    }
    const CAPTURED: &str = "
    struct V {
        @builtin(position) p: vec4<f32>,
        @location(0) @interpolate(flat) numbers: vec2<u32>,
        @location(1) x: f32,
    }
    @vertex fn vs(@location(0) p: vec2<f32>, @builtin(vertex_index) v: u32,
                  @builtin(instance_index) i: u32) -> V {
        return V(vec4<f32>(p, 0.5, 1.0), vec2<u32>(v, i), p.x);
    }
    @fragment fn fs() -> @location(0) vec4<f32> {
        return vec4<f32>(1.0, 0.0, 0.0, 1.0);
    }
    ";
    let first = if b.caps().features.contains(Features::BASE_VERTEX_INSTANCE) {
        2
    } else {
        0
    };
    // Vertex 0 is never drawn; 1 to 4 are the target's corners.
    const CORNERS: [f32; 10] = [9.0, 9.0, -1.0, -1.0, 1.0, -1.0, -1.0, 1.0, 1.0, 1.0];
    let vb = buffer(&mut b, 40, BufferUsage::VERTEX | BufferUsage::COPY_DST);
    b.write_buffer(&vb, 0, &floats(&CORNERS), WriteMode::Discard);
    // Two strips of one triangle each, (0, 1, 2) and (1, 2, 3) before the base vertex.
    let indices: [u16; 7] = [0, 1, 2, 0xffff, 1, 2, 3];
    let ib = buffer(&mut b, 16, BufferUsage::INDEX | BufferUsage::COPY_DST);
    let index_bytes: Vec<u8> = indices
        .iter()
        .flat_map(|i| i.to_le_bytes())
        .chain([0, 0])
        .collect();
    b.write_buffer(&ib, 0, &index_bytes, WriteMode::Discard);
    let v = shader(&mut b, CAPTURED, "vs", ShaderStage::Vertex);
    let f = shader(&mut b, CAPTURED, "fs", ShaderStage::Fragment);
    let p = b
        .create_program(&Program::Render {
            vertex: &v,
            fragment: Some(&f),
        })
        .expect("create_program");
    let rs = raster(&mut b, CullMode::None);
    let vl = positions(&mut b);
    let bl = blend(&mut b, opaque());
    let ds = depth_test(&mut b, None, false);
    let vp = viewport(2, 2);
    let streams = [Some(VertexBinding {
        buffer: &vb,
        offset: 0,
    })];
    let call = DrawCall {
        program: &p,
        blend: &bl,
        depth_stencil: &ds,
        raster: &rs,
        vertex_layout: &vl,
        bindings: [None; MAX_BINDING_SETS],
        vertex_buffers: &streams,
        index: Some(IndexBinding {
            buffer: &ib,
            offset: 0,
            format: IndexFormat::U16,
        }),
        topology: Topology::TriangleStrip,
        restart: true,
        viewports: &vp,
        scissors: &[],
        blend_constant: [0; 4],
        stencil_reference: [0; 2],
        immediates: &[],
        range: DrawRange::Indexed {
            first: 0,
            count: 7,
            base_vertex: 1,
            first_instance: first,
            instances: 2,
        },
    };
    let mut expected = Vec::new();
    for instance in first..first + 2 {
        for number in [1u32, 2, 3, 2, 3, 4] {
            expected.extend(number.to_le_bytes());
            expected.extend(instance.to_le_bytes());
            expected.extend(CORNERS[number as usize * 2].to_le_bytes());
        }
    }
    let size = expected.len() as u64;
    let target = buffer(
        &mut b,
        size + 8,
        BufferUsage::CAPTURE | BufferUsage::COPY_SRC | BufferUsage::COPY_DST,
    );
    b.write_buffer(
        &target,
        0,
        &pattern(size as usize + 8, 3),
        WriteMode::Ordered,
    );
    let (t, view) = rgba8_target(&mut b, 2);
    b.begin_pass(&color_pass::<B>(&view, LoadOp::Clear([0; 4])));
    b.capture_vertices(
        &call,
        &[BufferRange {
            buffer: &target,
            offset: 0,
            size,
        }],
        true,
    )
    .expect("capture_vertices");
    b.end_pass();
    let got = read_buffer(&mut b, &target, 0, size + 8);
    assert_eq!(
        &got[..size as usize],
        &expected[..],
        "the captured vertices"
    );
    assert_eq!(
        &got[size as usize..],
        &pattern(size as usize + 8, 3)[size as usize..],
        "the bytes after"
    );
    let drawn = read_texture(&mut b, region(&t, 0, 0, 0, 0), extent(2, 2, 1), 4);
    assert_eq!(drawn, [255, 0, 0, 255].repeat(4), "the drawn triangles");
    ok(&mut b);
}

/// Where the back end captures (`TRANSFORM_FEEDBACK`), a draw of the same stream inside the capture's pass, then a
/// capture that also draws: a list of one triangle from vertex 1, two instances.
pub fn a_capture_after_a_draw_of_its_stream_in_one_pass_writes_its_vertices<B: Gpu>(b: B) {
    capture_after_a_draw(b, false, false);
}

/// The same with an indexed strip, its restart and base vertex, the draw of the same stream and indices inside the
/// capture's pass.
pub fn a_capture_after_an_indexed_draw_of_its_buffers_in_one_pass_writes_its_vertices<B: Gpu>(
    b: B,
) {
    capture_after_a_draw(b, true, false);
}

/// The same list, the draw in a pass before the capture's that is not yet submitted.
pub fn a_capture_after_a_draw_of_its_stream_in_an_earlier_pass_writes_its_vertices<B: Gpu>(b: B) {
    capture_after_a_draw(b, false, true);
}

/// The same indexed strip, the draw in a pass before the capture's that is not yet submitted.
pub fn a_capture_after_an_indexed_draw_of_its_buffers_in_an_earlier_pass_writes_its_vertices<
    B: Gpu,
>(
    b: B,
) {
    capture_after_a_draw(b, true, true);
}

/// Draws a call, then captures the same call while drawing it, as a program that captures what it drew a moment ago
/// does: the draw in the capture's pass, or (`earlier`) in a pass before it, not yet submitted. The capture writes each
/// whole triangle's vertex number, instance number and x in draw order and nothing after them, the draws cover what
/// they cover, and the device stays. Indexed, the call is the indexed strip of
/// [`captures_while_drawing_write_indexed_instances_in_draw_order`]; else a list of one triangle from vertex 1.
fn capture_after_a_draw<B: Gpu>(mut b: B, indexed: bool, earlier: bool) {
    if !b.caps().features.contains(Features::TRANSFORM_FEEDBACK) {
        return;
    }
    const CAPTURED: &str = "
    struct V {
        @builtin(position) p: vec4<f32>,
        @location(0) @interpolate(flat) numbers: vec2<u32>,
        @location(1) x: f32,
    }
    @vertex fn vs(@location(0) p: vec2<f32>, @builtin(vertex_index) v: u32,
                  @builtin(instance_index) i: u32) -> V {
        return V(vec4<f32>(p, 0.5, 1.0), vec2<u32>(v, i), p.x);
    }
    @fragment fn fs() -> @location(0) vec4<f32> {
        return vec4<f32>(1.0, 0.0, 0.0, 1.0);
    }
    ";
    let first = if b.caps().features.contains(Features::BASE_VERTEX_INSTANCE) {
        2
    } else {
        0
    };
    // Vertex 0 is never drawn; 1 to 4 are the target's corners.
    const CORNERS: [f32; 10] = [9.0, 9.0, -1.0, -1.0, 1.0, -1.0, -1.0, 1.0, 1.0, 1.0];
    let vb = buffer(&mut b, 40, BufferUsage::VERTEX | BufferUsage::COPY_DST);
    b.write_buffer(&vb, 0, &floats(&CORNERS), WriteMode::Discard);
    let indices: [u16; 7] = [0, 1, 2, 0xffff, 1, 2, 3];
    let ib = buffer(&mut b, 16, BufferUsage::INDEX | BufferUsage::COPY_DST);
    let index_bytes: Vec<u8> = indices
        .iter()
        .flat_map(|i| i.to_le_bytes())
        .chain([0, 0])
        .collect();
    b.write_buffer(&ib, 0, &index_bytes, WriteMode::Discard);
    let p = program(&mut b, CAPTURED, "vs", "fs");
    let rs = raster(&mut b, CullMode::None);
    let vl = positions(&mut b);
    let bl = blend(&mut b, opaque());
    let ds = depth_test(&mut b, None, false);
    let vp = viewport(2, 2);
    let streams = [Some(VertexBinding {
        buffer: &vb,
        offset: 0,
    })];
    let (index, topology, restart, range, numbers): (_, _, _, _, &[u32]) = if indexed {
        (
            Some(IndexBinding {
                buffer: &ib,
                offset: 0,
                format: IndexFormat::U16,
            }),
            Topology::TriangleStrip,
            true,
            DrawRange::Indexed {
                first: 0,
                count: 7,
                base_vertex: 1,
                first_instance: first,
                instances: 2,
            },
            &[1, 2, 3, 2, 3, 4],
        )
    } else {
        (
            None,
            Topology::TriangleList,
            false,
            DrawRange::Vertices {
                first: 1,
                count: 3,
                first_instance: first,
                instances: 2,
            },
            &[1, 2, 3],
        )
    };
    let call = DrawCall {
        program: &p,
        blend: &bl,
        depth_stencil: &ds,
        raster: &rs,
        vertex_layout: &vl,
        bindings: [None; MAX_BINDING_SETS],
        vertex_buffers: &streams,
        index,
        topology,
        restart,
        viewports: &vp,
        scissors: &[],
        blend_constant: [0; 4],
        stencil_reference: [0; 2],
        immediates: &[],
        range,
    };
    let mut expected = Vec::new();
    for instance in first..first + 2 {
        for &number in numbers {
            expected.extend(number.to_le_bytes());
            expected.extend(instance.to_le_bytes());
            expected.extend(CORNERS[number as usize * 2].to_le_bytes());
        }
    }
    let size = expected.len() as u64;
    let target = buffer(
        &mut b,
        size + 8,
        BufferUsage::CAPTURE | BufferUsage::COPY_SRC | BufferUsage::COPY_DST,
    );
    b.write_buffer(
        &target,
        0,
        &pattern(size as usize + 8, 5),
        WriteMode::Ordered,
    );
    let (t, view) = rgba8_target(&mut b, 2);
    b.begin_pass(&color_pass::<B>(&view, LoadOp::Clear([0; 4])));
    b.draw(&call);
    if earlier {
        b.end_pass();
        b.begin_pass(&color_pass::<B>(&view, LoadOp::Load));
    }
    b.capture_vertices(
        &call,
        &[BufferRange {
            buffer: &target,
            offset: 0,
            size,
        }],
        true,
    )
    .expect("capture_vertices");
    b.end_pass();
    ok(&mut b);
    let got = read_buffer(&mut b, &target, 0, size + 8);
    assert_eq!(
        &got[..size as usize],
        &expected[..],
        "the captured vertices"
    );
    assert_eq!(
        &got[size as usize..],
        &pattern(size as usize + 8, 5)[size as usize..],
        "the bytes after"
    );
    if indexed {
        let drawn = read_texture(&mut b, region(&t, 0, 0, 0, 0), extent(2, 2, 1), 4);
        assert_eq!(drawn, [255, 0, 0, 255].repeat(4), "the drawn triangles");
    }
    ok(&mut b);
}

/// The 24-bit depth words [`depth_copies_through_buffers_keep_their_pitches_and_values`] copies: the ends, the steps
/// around one half, and others spread between.
const DEPTH24_WORDS: [u32; 18] = [
    0, 1, 2, 0x7f_fffe, 0x7f_ffff, 0x80_0000, 0x80_0001, 0xff_fffe, 0xff_ffff, 0x12_3456,
    0xab_cdef, 0x55_5555, 0xaa_aaaa, 0x00_ff00, 0x3f_ffff, 0xc0_0000, 0x01_0000, 0x00_8001,
];

/// Copies 24-bit depth words from a buffer into a region of a two-layer texture and back out into another buffer,
/// each at an offset and a row pitch past the region's rows, with rows between the layers: for `Depth24Plus` and for
/// the depth of `Depth24PlusStencil8`, every word comes back bit for bit where the back end stores 24-bit depth as
/// 24-bit unorm ([`Features::DEPTH24_UNORM`]) and otherwise within one step of 2^-24, the bytes between rows and
/// layers are kept, the texels around the region keep their depth, and the stencil keeps its bytes. Where the format
/// copies out. A back end reading depth by sampling it on a device that samples two stored words as one float
/// (llvmpipe and lavapipe sample 0xfffffe and 0xffffff both as 1.0) cannot tell them apart; a failure names every word
/// that came back otherwise.
pub fn depth_copies_through_buffers_keep_their_pitches_and_values<B: Gpu>(mut b: B) {
    for format in [Format::Depth24Plus, Format::Depth24PlusStencil8] {
        if b.caps().formats.uses[format as usize].contains(FormatUse::COPY_OUT) {
            depth_copies_through_buffers(&mut b, format);
        }
    }
}

/// [`depth_copies_through_buffers_keep_their_pitches_and_values`] for one format.
fn depth_copies_through_buffers<B: Gpu>(b: &mut B, format: Format) {
    let has_stencil = format == Format::Depth24PlusStencil8;
    // A 5 by 4 texture of two layers; the region is 3 by 3 from (1, 1) in both.
    let (width, height, layers) = (5u32, 4u32, 2u32);
    let (rx, ry, rw, rh) = (1u32, 1u32, 3u32, 3u32);
    let t = texture(
        b,
        format,
        (width, height),
        layers,
        1,
        TextureUsage::COPY_SRC | TextureUsage::COPY_DST,
    );
    let whole = |layer, stencil| TextureRegion {
        stencil,
        ..region(&t, 0, layer, 0, 0)
    };
    let texels = (width * height) as usize;
    // The background: depth one quarter everywhere, and a stencil pattern.
    let quarter = 0x40_0000u32;
    let background: Vec<u8> = (0..texels * layers as usize)
        .flat_map(|_| quarter.to_le_bytes())
        .collect();
    b.write_texture(
        &whole(0, false),
        extent(width, height, layers),
        &background,
        width * 4,
        height,
        WriteMode::Ordered,
    );
    let stencil = pattern(texels * layers as usize, 9);
    if has_stencil {
        b.write_texture(
            &whole(0, true),
            extent(width, height, layers),
            &stencil,
            width,
            height,
            WriteMode::Ordered,
        );
    }
    // The source: from byte 12, rows 20 bytes apart (12 of words, 8 between), layers 4 rows apart.
    let (in_offset, in_pitch, in_rows) = (12u32, 20u32, 4u32);
    let word_of = |layer: u32, y: u32, x: u32| {
        DEPTH24_WORDS[((layer * rh + y) * rw + x) as usize % DEPTH24_WORDS.len()]
    };
    let in_size = in_offset + layers * in_rows * in_pitch;
    let mut source = pattern(in_size as usize, 3);
    for layer in 0..layers {
        for y in 0..rh {
            for x in 0..rw {
                let at = (in_offset + (layer * in_rows + y) * in_pitch + x * 4) as usize;
                source[at..at + 4].copy_from_slice(&word_of(layer, y, x).to_le_bytes());
            }
        }
    }
    let src = buffer(
        b,
        u64::from(in_size),
        BufferUsage::COPY_SRC | BufferUsage::COPY_DST,
    );
    b.write_buffer(&src, 0, &source, WriteMode::Ordered);
    b.copy_buffer_to_texture(
        &CopyBufferTexture {
            buffer: &src,
            offset: u64::from(in_offset),
            row_pitch: in_pitch,
            rows_per_layer: in_rows,
        },
        &region(&t, 0, 0, rx, ry),
        extent(rw, rh, layers),
    );
    // The destination: from byte 8, rows 16 bytes apart (12 of words, 4 between), layers 3 rows apart.
    let (out_offset, out_pitch, out_rows) = (8u32, 16u32, 3u32);
    let out_size = out_offset + layers * out_rows * out_pitch + 4;
    let before = pattern(out_size as usize, 7);
    let dst = buffer(
        b,
        u64::from(out_size),
        BufferUsage::COPY_SRC | BufferUsage::COPY_DST,
    );
    b.write_buffer(&dst, 0, &before, WriteMode::Ordered);
    b.copy_texture_to_buffer(
        &region(&t, 0, 0, rx, ry),
        &CopyBufferTexture {
            buffer: &dst,
            offset: u64::from(out_offset),
            row_pitch: out_pitch,
            rows_per_layer: out_rows,
        },
        extent(rw, rh, layers),
    );
    let got = read_buffer(b, &dst, 0, u64::from(out_size));
    // Stored as 24-bit unorm, a word moves unchanged; stored as a float, it may come back one step off.
    let tolerance = u32::from(!b.caps().features.contains(Features::DEPTH24_UNORM));
    let near = |got: u32, expected: u32| (got & 0xff_ffff).abs_diff(expected) <= tolerance;
    let mut expected = before;
    // Every word that came back otherwise, so that a failure names them all.
    let mut wrong = Vec::new();
    for layer in 0..layers {
        for y in 0..rh {
            for x in 0..rw {
                let at = (out_offset + (layer * out_rows + y) * out_pitch + x * 4) as usize;
                let word = u32::from_le_bytes(got[at..at + 4].try_into().expect("a word"));
                let wanted = word_of(layer, y, x);
                if !near(word, wanted) {
                    wrong.push(format!(
                        "layer {layer} row {y} column {x}: {word:#x}, not {wanted:#x}"
                    ));
                }
                // The word's own bytes are checked above; every other byte is as it was.
                expected[at..at + 4].copy_from_slice(&got[at..at + 4]);
            }
        }
    }
    assert!(
        wrong.is_empty(),
        "{format:?} words in the buffer: {wrong:?}"
    );
    assert_eq!(got, expected, "{format:?}: bytes outside the words");
    // The texture: the region holds the words, the texels around it a quarter.
    let mut wrong = Vec::new();
    let depth = read_texture(b, whole(0, false), extent(width, height, layers), 4);
    for layer in 0..layers {
        for y in 0..height {
            for x in 0..width {
                let at = (((layer * height + y) * width + x) * 4) as usize;
                let word = u32::from_le_bytes(depth[at..at + 4].try_into().expect("a word"));
                let inside = (rx..rx + rw).contains(&x) && (ry..ry + rh).contains(&y);
                let wanted = if inside {
                    word_of(layer, y - ry, x - rx)
                } else {
                    quarter
                };
                if !near(word, wanted) {
                    wrong.push(format!(
                        "layer {layer} at ({x}, {y}): {word:#x}, not {wanted:#x}"
                    ));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{format:?} texels: {wrong:?}");
    if has_stencil {
        let got = read_texture(b, whole(0, true), extent(width, height, layers), 1);
        assert_eq!(got, stencil, "{format:?} stencil");
    }
    ok(b);
}

/// Every one of the 2^24 depth words, written into a `Depth24Plus` texture of four 2048 by 2048 layers
/// (the size every OpenGL ES 3 device takes; word i at texel i) and copied out to a buffer, comes back as written where the back end stores 24-bit depth as
/// 24-bit unorm (`DEPTH24_UNORM`, which promises it): on a device sampling two words to one float the
/// back end tells them apart some other way. Every word that came back otherwise is named.
pub fn every_24_bit_depth_word_copies_out_as_written<B: Gpu>(mut b: B) {
    let format = Format::Depth24Plus;
    if !b.caps().features.contains(Features::DEPTH24_UNORM)
        || !b.caps().formats.uses[format as usize].contains(FormatUse::COPY_OUT)
    {
        return;
    }
    let (side, layers) = (1u32 << 11, 4u32);
    let t = texture(
        &mut b,
        format,
        (side, side),
        layers,
        1,
        TextureUsage::COPY_SRC | TextureUsage::COPY_DST,
    );
    let words = side * side * layers;
    let written: Vec<u8> = (0..words).flat_map(u32::to_le_bytes).collect();
    b.write_texture(
        &region(&t, 0, 0, 0, 0),
        extent(side, side, layers),
        &written,
        side * 4,
        side,
        WriteMode::Ordered,
    );
    let size = u64::from(words) * 4;
    let out = buffer(&mut b, size, BufferUsage::COPY_SRC | BufferUsage::COPY_DST);
    b.copy_texture_to_buffer(
        &region(&t, 0, 0, 0, 0),
        &CopyBufferTexture {
            buffer: &out,
            offset: 0,
            row_pitch: side * 4,
            rows_per_layer: side,
        },
        extent(side, side, layers),
    );
    let got = read_buffer(&mut b, &out, 0, size);
    let wrong: Vec<String> = got
        .as_chunks::<4>()
        .0
        .iter()
        .zip(0u32..)
        .filter_map(|(bytes, word)| {
            let read = u32::from_le_bytes(*bytes) & 0xff_ffff;
            (read != word).then(|| format!("{word:#08x} read as {read:#08x}"))
        })
        .collect();
    assert!(wrong.is_empty(), "{} words: {wrong:?}", wrong.len());
}

/// The side of level 0 of each face of the cube tests.
const CUBE_SIDE: u32 = 8;
/// The faces of a cube.
const CUBE_FACES: u32 = 6;
/// The levels of the cubes of the cube tests.
const CUBE_LEVELS: u32 = 2;

/// A cube texture of `format`, each face [`CUBE_SIDE`] square at level 0, of [`CUBE_LEVELS`] levels.
fn cube<B: Gpu>(b: &mut B, format: Format, usage: TextureUsage) -> B::Texture {
    b.create_texture(&TextureDesc {
        dimension: TextureDimension::D2,
        format,
        width: CUBE_SIDE,
        height: CUBE_SIDE,
        depth_or_layers: CUBE_FACES,
        mip_levels: CUBE_LEVELS,
        samples: 1,
        usage,
        cube: true,
        reinterpret: false,
    })
    .expect("create_texture")
}

/// The word of texel (x, y) of `face` at level `mip` in the cube tests: a float of its own in 1 to 2
/// (no denormal, which a draw may flush), the level, the face, the row and the column each in their
/// own bits.
fn cube_word(mip: u32, face: u32, x: u32, y: u32) -> u32 {
    0x3f80_0000 | mip << 20 | face << 16 | y << 8 | x
}

/// The bytes of level `mip` of `face`, each texel `texel(mip, face, x, y)`.
fn cube_level(mip: u32, face: u32, texel: impl Fn(u32, u32, u32, u32) -> u32) -> Vec<u8> {
    let n = CUBE_SIDE >> mip;
    (0..n)
        .flat_map(|y| (0..n).map(move |x| (x, y)))
        .flat_map(|(x, y)| texel(mip, face, x, y).to_le_bytes())
        .collect()
}

/// Writes every level of every face of `cube` with [`cube_level`]'s texels.
fn fill_cube<B: Gpu>(
    b: &mut B,
    cube: &B::Texture,
    texel: impl Fn(u32, u32, u32, u32) -> u32 + Copy,
) {
    for mip in 0..CUBE_LEVELS {
        let n = CUBE_SIDE >> mip;
        for face in 0..CUBE_FACES {
            b.write_texture(
                &region(cube, mip, face, 0, 0),
                extent(n, n, 1),
                &cube_level(mip, face, texel),
                n * 4,
                n,
                WriteMode::Ordered,
            );
        }
    }
}

/// A cube of `r32uint` of two levels whose texels all differ (`cube_word`), each level of each face
/// copied into a 2D `r32float` texture of its typeless group and read back, holds every word at its
/// own level, face, row and column; and a `depth32float` cube of two levels whose texels all differ,
/// each level of each face read back, holds each depth where it was written. A back end drawing such
/// copies or reads samples the cube towards each texel's centre at the level asked, so every face's
/// direction and axes and every level are told apart.
pub fn every_face_of_a_cube_reads_and_copies_texel_for_texel<B: Gpu>(mut b: B) {
    let usage = TextureUsage::COPY_SRC | TextureUsage::COPY_DST | TextureUsage::SAMPLE;
    let words = cube(&mut b, Format::R32Uint, usage);
    fill_cube(&mut b, &words, cube_word);
    for mip in 0..CUBE_LEVELS {
        let n = CUBE_SIDE >> mip;
        for face in 0..CUBE_FACES {
            let want = cube_level(mip, face, cube_word);
            assert_eq!(
                read_texture(&mut b, region(&words, mip, face, 0, 0), extent(n, n, 1), 4),
                want,
                "level {mip}, face {face} of the r32uint cube read back"
            );
            let to = texture(&mut b, Format::R32Float, (n, n), 1, 1, usage);
            b.copy_texture(
                &region(&words, mip, face, 0, 0),
                &region(&to, 0, 0, 0, 0),
                extent(n, n, 1),
            );
            assert_eq!(
                read_texture(&mut b, region(&to, 0, 0, 0, 0), extent(n, n, 1), 4),
                want,
                "level {mip}, face {face} of the r32uint cube copied into r32float"
            );
        }
    }
    ok(&mut b);
    let depth = Format::Depth32Float;
    if !b.caps().formats.uses[depth as usize].contains(FormatUse::COPY_OUT) {
        return;
    }
    // Each depth k / 1024 for its own k, exact in 32 bits.
    let depth_of = |mip: u32, face: u32, x: u32, y: u32| {
        let n = CUBE_SIDE >> mip;
        ((mip * 512 + face * n * n + y * n + x + 1) as f32 / 1024.0).to_bits()
    };
    let depths = cube(&mut b, depth, usage);
    fill_cube(&mut b, &depths, depth_of);
    for mip in 0..CUBE_LEVELS {
        let n = CUBE_SIDE >> mip;
        for face in 0..CUBE_FACES {
            assert_eq!(
                read_texture(&mut b, region(&depths, mip, face, 0, 0), extent(n, n, 1), 4),
                cube_level(mip, face, depth_of),
                "level {mip}, face {face} of the depth32float cube read back"
            );
        }
    }
    ok(&mut b);
}

/// Half floats of every kind with their 32-bit floats: normal values of both signs (the largest,
/// the smallest, a fraction and an integer), denormals (the smallest, the largest exponent's, one
/// of a negative sign), both zeros and both infinities. A NaN is drawn too ([`DRAWN_NAN`]).
const DRAWN_HALVES: [(u32, u16); 16] = [
    (0x3f80_0000, 0x3c00), // 1
    (0xc020_0000, 0xc100), // -2.5
    (0x477f_e000, 0x7bff), // 65504, the largest
    (0x3880_0000, 0x0400), // 2^-14, the smallest normal
    (0x3eaa_a000, 0x3555), // 0.333251953125
    (0xc49a_4000, 0xe4d2), // -1234
    (0x3380_0000, 0x0001), // 2^-24, the smallest denormal
    (0x3800_0000, 0x0200), // 2^-15, of the largest denormal exponent
    (0x3640_0000, 0x0030), // 3 2^-20
    (0xb700_0000, 0x8080), // -2^-17
    (0x0000_0000, 0x0000), // 0
    (0x8000_0000, 0x8000), // -0
    (0x7f80_0000, 0x7c00), // infinity
    (0xff80_0000, 0xfc00), // -infinity
    (0x4080_0000, 0x4400), // 4
    (0xbf81_0000, 0xbc08), // -1.0078125, whose 32 bits have bit 16 set
];

/// The 32-bit NaN drawn beside the values of [`DRAWN_HALVES`] and [`SMALL_FLOATS`]: any NaN of the format
/// is right for it (a draw keeps no payload).
const DRAWN_NAN: u32 = 0x7fc0_0000;

/// Unsigned 11-bit and 10-bit floats (R11G11B10's) with their 32-bit floats, each exact in both
/// widths: normal values (the largest both hold, the smallest, fractions and integers), denormals
/// (the smallest of 10 bits, others of 11 and 10), zero and infinity.
const SMALL_FLOATS: [(u32, u16, u16); 11] = [
    (0x3f80_0000, 0x3c0, 0x1e0), // 1
    (0x3f40_0000, 0x3a0, 0x1d0), // 0.75
    (0x4040_0000, 0x420, 0x210), // 3
    (0x40a0_0000, 0x450, 0x228), // 5
    (0x3880_0000, 0x040, 0x020), // 2^-14, the smallest normal
    (0x3800_0000, 0x020, 0x010), // 2^-15, a denormal
    (0x36c0_0000, 0x006, 0x003), // 3 2^-19, a denormal
    (0x3600_0000, 0x002, 0x001), // 2^-19, the smallest 10-bit denormal
    (0x0000_0000, 0x000, 0x000), // 0
    (0x7f80_0000, 0x7c0, 0x3e0), // infinity
    (0x477c_0000, 0x7be, 0x3df), // 64512, the largest 10-bit float
];

/// Whether `got` is a NaN of a float whose exponent is `exponent` (all ones) and mantissa `mantissa`.
fn small_nan(got: u32, exponent: u32, mantissa: u32) -> bool {
    got & exponent == exponent && got & mantissa != 0
}

/// A program writing, at each texel of its target, the 32-bit floats whose bits the same texel of an
/// `rgba32uint` texture holds.
const DRAWN_BITS: &str = "
@group(0) @binding(32) var t: texture_2d<u32>;
@vertex fn vs(@location(0) p: vec2<f32>) -> @builtin(position) vec4<f32> {
    return vec4<f32>(p, 0.5, 1.0);
}
@fragment fn fs(@builtin(position) p: vec4<f32>) -> @location(0) vec4<f32> {
    return bitcast<vec4<f32>>(textureLoad(t, vec2<u32>(p.xy), 0));
}
";

/// Draws into a new `w` by `h` target of `format` the 32-bit floats whose bits `words` holds (four
/// a texel, row after row), and returns the target's texels as read back (`texel` bytes each).
fn drawn_floats<B: Gpu>(
    b: &mut B,
    format: Format,
    (w, h): (u32, u32),
    words: &[u32],
    texel: usize,
) -> Vec<u8> {
    let bits = texture(
        b,
        Format::Rgba32Uint,
        (w, h),
        1,
        1,
        TextureUsage::COPY_DST | TextureUsage::SAMPLE,
    );
    let bytes: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
    b.write_texture(
        &region(&bits, 0, 0, 0, 0),
        extent(w, h, 1),
        &bytes,
        w * 16,
        h,
        WriteMode::Ordered,
    );
    let bits_view = view(b, &bits, Format::Rgba32Uint);
    let set = b
        .create_binding_set(&[BindingEntry {
            binding: 32,
            stages: StageSet::FRAGMENT,
            resource: BindingResource::Texture(&bits_view),
        }])
        .expect("create_binding_set");
    let target = texture(
        b,
        format,
        (w, h),
        1,
        1,
        TextureUsage::RENDER | TextureUsage::COPY_SRC,
    );
    let target_view = view(b, &target, format);
    let p = program(b, DRAWN_BITS, "vs", "fs");
    let rs = raster(b, CullMode::None);
    let vl = positions(b);
    let vb = quad(b);
    b.begin_pass(&color_pass::<B>(&target_view, LoadOp::Clear([0; 4])));
    let streams = [Some(VertexBinding {
        buffer: &vb,
        offset: 0,
    })];
    draw_into(
        b,
        &p,
        &rs,
        &vl,
        [Some(&set), None, None, None],
        &streams,
        Topology::TriangleStrip,
        once(4),
        (w, h),
    );
    b.end_pass();
    let got = read_texture(b, region(&target, 0, 0, 0, 0), extent(w, h, 1), texel);
    b.destroy(Object::BindingSet(set));
    got
}

/// Half floats of every kind (`DRAWN_HALVES`, and a NaN) drawn into an `rgba16float` target, each in every
/// channel at some texel, read back as their exact bits (any NaN for the NaN); and unsigned 11-bit and
/// 10-bit floats of every kind (`SMALL_FLOATS`, and a NaN) drawn into an `rg11b10float` target, read
/// back as their exact packed word. A back end reading such targets by sampling them recovers each
/// value's bits from its float.
pub fn float_targets_drawn_with_every_kind_of_value_read_back_its_bits<B: Gpu>(mut b: B) {
    let uses = |b: &B, f: Format| {
        b.caps().formats.uses[f as usize].contains(FormatUse::RENDER | FormatUse::COPY_OUT)
    };
    let side = 4u32;
    let texels = (side * side) as usize;
    if uses(&b, Format::Rgba16Float) {
        // Value k of the seventeen (the sixteen and the NaN) in channel c at texel (k + 5c) mod 17;
        // the seventeenth texel is the first again.
        let count = DRAWN_HALVES.len() + 1;
        let value = |i: usize, c: usize| (i + 5 * count - 5 * c) % count;
        let words: Vec<u32> = (0..texels)
            .flat_map(|i| (0..4).map(move |c| value(i, c)))
            .map(|k| DRAWN_HALVES.get(k).map_or(DRAWN_NAN, |h| h.0))
            .collect();
        let got = drawn_floats(&mut b, Format::Rgba16Float, (side, side), &words, 8);
        let wrong: Vec<String> = got
            .as_chunks::<2>()
            .0
            .iter()
            .enumerate()
            .filter_map(|(at, bytes)| {
                let (got, k) = (u16::from_le_bytes(*bytes), value(at / 4, at % 4));
                let right = match DRAWN_HALVES.get(k) {
                    Some(&(_, half)) => got == half,
                    None => small_nan(got.into(), 0x7c00, 0x3ff),
                };
                (!right).then(|| {
                    format!(
                        "texel {} channel {}: {got:#06x} for value {k}",
                        at / 4,
                        at % 4
                    )
                })
            })
            .collect();
        assert!(wrong.is_empty(), "rgba16float: {wrong:?}");
    }
    if uses(&b, Format::Rg11b10Float) {
        let count = SMALL_FLOATS.len() + 1;
        // Value k of the twelve (the eleven and the NaN) in channel c at texel (k + 3c) mod 12.
        let value = |i: usize, c: usize| (i + 3 * count - 3 * c) % count;
        let (w, h) = (count as u32, 1);
        let words: Vec<u32> = (0..count)
            .flat_map(|i| (0..4).map(move |c| value(i, c)))
            .map(|k| SMALL_FLOATS.get(k).map_or(DRAWN_NAN, |s| s.0))
            .collect();
        let got = drawn_floats(&mut b, Format::Rg11b10Float, (w, h), &words, 4);
        let wrong: Vec<String> = got
            .as_chunks::<4>()
            .0
            .iter()
            .enumerate()
            .filter_map(|(i, bytes)| {
                let word = u32::from_le_bytes(*bytes);
                let parts = [(word & 0x7ff, 0), (word >> 11 & 0x7ff, 1), (word >> 22, 2)];
                let right = parts.iter().all(|&(got, c)| {
                    let (exponent, mantissa) = if c == 2 { (0x3e0, 0x1f) } else { (0x7c0, 0x3f) };
                    match SMALL_FLOATS.get(value(i, c)) {
                        Some(&(_, eleven, ten)) => {
                            got == u32::from(if c == 2 { ten } else { eleven })
                        }
                        None => small_nan(got, exponent, mantissa),
                    }
                });
                (!right).then(|| format!("texel {i}: {word:#010x}"))
            })
            .collect();
        assert!(wrong.is_empty(), "rg11b10float: {wrong:?}");
    }
    ok(&mut b);
}

/// Every half float word but the signalling NaNs (whose quiet bit a conversion may set), written into
/// an `rgba16float` texture that is also a render target, and 2048 R11G11B10 words (every 11-bit red,
/// greens and blues spread over their codes) written into an `rg11b10float` one, read back with every
/// bit: a back end reading such textures by sampling them recovers each value's bits from its float,
/// denormals, infinities and half NaN payloads too. An R11G11B10 NaN reads back as a NaN of its
/// channel (its payload may be made canonical), never as infinity.
pub fn float_texels_written_read_back_with_every_bit<B: Gpu>(mut b: B) {
    let usage = TextureUsage::COPY_SRC
        | TextureUsage::COPY_DST
        | TextureUsage::RENDER
        | TextureUsage::SAMPLE;
    let uses = |b: &B, f: Format| {
        b.caps().formats.uses[f as usize].contains(FormatUse::RENDER | FormatUse::COPY_OUT)
    };
    let round_trip = |b: &mut B, format: Format, (w, h): (u32, u32), bytes: &[u8], texel: u32| {
        let t = texture(b, format, (w, h), 1, 1, usage);
        b.write_texture(
            &region(&t, 0, 0, 0, 0),
            extent(w, h, 1),
            bytes,
            w * texel,
            h,
            WriteMode::Ordered,
        );
        read_texture(b, region(&t, 0, 0, 0, 0), extent(w, h, 1), texel as usize)
    };
    if uses(&b, Format::Rgba16Float) {
        let signalling = |h: u16| h & 0x7c00 == 0x7c00 && h & 0x3ff != 0 && h & 0x200 == 0;
        let words: Vec<u16> = (0..=u16::MAX)
            .map(|h| if signalling(h) { 0 } else { h })
            .collect();
        let bytes: Vec<u8> = words.iter().flat_map(|h| h.to_le_bytes()).collect();
        let got = round_trip(&mut b, Format::Rgba16Float, (128, 128), &bytes, 8);
        let wrong: Vec<String> = got
            .as_chunks::<2>()
            .0
            .iter()
            .zip(&words)
            .filter(|(g, w)| u16::from_le_bytes(**g) != **w)
            .take(16)
            .map(|(g, w)| format!("{w:#06x} read as {:#06x}", u16::from_le_bytes(*g)))
            .collect();
        assert!(wrong.is_empty(), "rgba16float: {wrong:?}");
    }
    if uses(&b, Format::Rg11b10Float) {
        let words: Vec<u32> = (0..2048u32)
            .map(|i| i | ((i * 7 + 3) % 2048) << 11 | ((i * 5 + 1) % 1024) << 22)
            .collect();
        // Each channel's code, its exponent's bits and its mantissa's.
        let channels = |w: u32| {
            [
                (w & 0x7ff, 0x7c0, 0x3f),
                (w >> 11 & 0x7ff, 0x7c0, 0x3f),
                (w >> 22, 0x3e0, 0x1f),
            ]
        };
        let nan =
            |c: u32, exponent: u32, mantissa: u32| c & exponent == exponent && c & mantissa != 0;
        let same = |got: u32, want: u32| {
            channels(got)
                .iter()
                .zip(channels(want))
                .all(|(&(g, e, m), (w, _, _))| if nan(w, e, m) { nan(g, e, m) } else { g == w })
        };
        let bytes: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
        let got = round_trip(&mut b, Format::Rg11b10Float, (64, 32), &bytes, 4);
        let wrong: Vec<String> = got
            .as_chunks::<4>()
            .0
            .iter()
            .zip(&words)
            .filter(|(g, w)| !same(u32::from_le_bytes(**g), **w))
            .take(16)
            .map(|(g, w)| format!("{w:#010x} read as {:#010x}", u32::from_le_bytes(*g)))
            .collect();
        assert!(wrong.is_empty(), "rg11b10float: {wrong:?}");
    }
    ok(&mut b);
}

/// Copies between formats of one typeless group whose texels hold every value of their components
/// arrive with every bit as stored: every ordered pair of two formats of each of Direct3D's typeless
/// groups of plain colour formats (`R8`, `R8G8`, `R8G8B8A8` with its sRGB format, `B8G8R8A8`, `R16`,
/// `R16G16`, `R16G16B16A16`, `R32`, `R32G32`, `R32G32B32A32`, `R10G10B10A2`), so the sign bits of each
/// width are kept and none spread past it, floats keep their NaN payloads and denormals, and every
/// 16-bit depth word goes into `r16uint` and `r16unorm`. A signed normalised source holds no smallest
/// value (-1 twice over, which a back end sampling it reads as the next); signed normalised
/// destinations are left out (a draw writes -127 for -1).
pub fn typeless_group_copies_keep_every_bit<B: Gpu>(mut b: B) {
    let usage = TextureUsage::COPY_SRC | TextureUsage::COPY_DST | TextureUsage::SAMPLE;
    // 256 texels, each byte of a texel a value of its own, every value in every byte at some texel.
    let side = 16u32;
    let texel_bytes = |bytes: u32| -> Vec<u8> {
        (0..side * side)
            .flat_map(|i| (0..bytes).map(move |k| (i + 67 * k) as u8))
            .collect()
    };
    let no_smallest = |mut v: Vec<u8>, width: usize| {
        for chunk in v.chunks_mut(width) {
            if chunk[width - 1] == 0x80 && chunk[..width - 1].iter().all(|&c| c == 0) {
                chunk[width - 1] = 0x81;
            }
        }
        v
    };
    use Format as F;
    let groups: [&[Format]; 11] = [
        &[F::R8Unorm, F::R8Snorm, F::R8Uint, F::R8Sint],
        &[F::Rg8Unorm, F::Rg8Snorm, F::Rg8Uint, F::Rg8Sint],
        &[
            F::Rgba8Unorm,
            F::Rgba8UnormSrgb,
            F::Rgba8Snorm,
            F::Rgba8Uint,
            F::Rgba8Sint,
        ],
        &[F::Bgra8Unorm, F::Bgra8UnormSrgb],
        &[
            F::R16Unorm,
            F::R16Snorm,
            F::R16Uint,
            F::R16Sint,
            F::R16Float,
        ],
        &[
            F::Rg16Unorm,
            F::Rg16Snorm,
            F::Rg16Uint,
            F::Rg16Sint,
            F::Rg16Float,
        ],
        &[
            F::Rgba16Unorm,
            F::Rgba16Snorm,
            F::Rgba16Uint,
            F::Rgba16Sint,
            F::Rgba16Float,
        ],
        &[F::R32Uint, F::R32Sint, F::R32Float],
        &[F::Rg32Uint, F::Rg32Sint, F::Rg32Float],
        &[F::Rgba32Uint, F::Rgba32Sint, F::Rgba32Float],
        &[F::Rgb10a2Unorm, F::Rgb10a2Uint],
    ];
    let snorm = |f: Format| {
        matches!(
            f,
            F::R8Snorm | F::Rg8Snorm | F::Rgba8Snorm | F::R16Snorm | F::Rg16Snorm | F::Rgba16Snorm
        )
    };
    let mut cases: Vec<(Format, Format, Vec<u8>)> = Vec::new();
    for group in groups {
        for &from in group {
            for &to in group.iter().filter(|&&to| to != from && !snorm(to)) {
                let facts = &wcontainers_gpu::format::FORMAT_FACTS[from as usize];
                let texel = facts.block.2;
                let bytes = texel_bytes(texel);
                let width = texel / facts.components.count_ones();
                let bytes = if snorm(from) {
                    no_smallest(bytes, width as usize)
                } else {
                    bytes
                };
                cases.push((from, to, bytes));
            }
        }
    }
    let has = |b: &B, f: Format, u: FormatUse| b.caps().formats.uses[f as usize].contains(u);
    for (from, to, bytes) in cases {
        if !has(&b, from, FormatUse::SAMPLE) || !has(&b, to, FormatUse::COPY_OUT) {
            continue;
        }
        let texel = bytes.len() as u32 / (side * side);
        let src = texture(&mut b, from, (side, side), 1, 1, usage);
        b.write_texture(
            &region(&src, 0, 0, 0, 0),
            extent(side, side, 1),
            &bytes,
            side * texel,
            side,
            WriteMode::Ordered,
        );
        let dst = texture(&mut b, to, (side, side), 1, 1, usage);
        b.copy_texture(
            &region(&src, 0, 0, 0, 0),
            &region(&dst, 0, 0, 0, 0),
            extent(side, side, 1),
        );
        let got = read_texture(
            &mut b,
            region(&dst, 0, 0, 0, 0),
            extent(side, side, 1),
            texel as usize,
        );
        let wrong: Vec<String> = got
            .iter()
            .zip(&bytes)
            .enumerate()
            .filter(|(_, (g, w))| g != w)
            .take(16)
            .map(|(i, (g, w))| format!("byte {i}: {w:#04x} became {g:#04x}"))
            .collect();
        assert!(wrong.is_empty(), "{from:?} into {to:?}: {wrong:?}");
    }
    ok(&mut b);
    let depth = Format::Depth16Unorm;
    if !has(&b, depth, FormatUse::COPY_OUT) {
        return;
    }
    let wide = 1u32 << 8;
    let words: Vec<u8> = (0..=u16::MAX).flat_map(u16::to_le_bytes).collect();
    let src = texture(&mut b, depth, (wide, wide), 1, 1, usage);
    b.write_texture(
        &region(&src, 0, 0, 0, 0),
        extent(wide, wide, 1),
        &words,
        wide * 2,
        wide,
        WriteMode::Ordered,
    );
    for to in [Format::R16Uint, Format::R16Unorm] {
        if !has(&b, to, FormatUse::COPY_OUT) {
            continue;
        }
        let dst = texture(&mut b, to, (wide, wide), 1, 1, usage);
        b.copy_texture(
            &region(&src, 0, 0, 0, 0),
            &region(&dst, 0, 0, 0, 0),
            extent(wide, wide, 1),
        );
        let got = read_texture(&mut b, region(&dst, 0, 0, 0, 0), extent(wide, wide, 1), 2);
        let wrong: Vec<String> = got
            .as_chunks::<2>()
            .0
            .iter()
            .zip(0..=u16::MAX)
            .filter(|(g, w)| u16::from_le_bytes(**g) != *w)
            .take(16)
            .map(|(g, w)| format!("{w:#06x} became {:#06x}", u16::from_le_bytes(*g)))
            .collect();
        assert!(
            wrong.is_empty(),
            "every depth16unorm word into {to:?}: {wrong:?}"
        );
    }
    ok(&mut b);
}

/// A write into a level drawn since keeps the bits it writes and the texels drawn. A 4 by 4
/// `rgba16float` target (layer 0 of one or two) is cleared to 0.5 (0x3800) by a pass, then one part is
/// written with signalling and quiet NaNs of both signs, infinities, denormals and -0; layer 0 reads
/// back 0x3800 outside the part and the written bits inside it, and a written layer 1 reads back as
/// written. Each part misses the level in one way alone, so a write is taken for the whole level only
/// when it is as wide, as high and as deep: texels (1, 1) to (2, 2); rows 1 and 2 whole (as wide, not
/// as high); columns 1 and 2 whole (as high, not as wide); all of layer 1 of two (as wide and high, not
/// as deep). Cleared again and written whole, the one-layer target reads back as written. A write
/// moves bits, so no NaN is made quiet (none of the interface's rules lets one go).
pub fn writes_into_a_drawn_16_bit_float_level_keep_their_bits<B: Gpu>(mut b: B) {
    let f = Format::Rgba16Float;
    if !b.caps().formats.uses[f as usize].contains(FormatUse::RENDER | FormatUse::COPY_OUT) {
        ok(&mut b);
        return;
    }
    let usage = TextureUsage::RENDER | TextureUsage::COPY_SRC | TextureUsage::COPY_DST;
    let specials = [
        0x7c01u16, 0x7dc4, 0xfe01, 0x7e00, 0x0001, 0x83ff, 0x8000, 0xfc00,
    ];
    let halves = |n: usize| -> Vec<u8> {
        (0..n)
            .flat_map(|i| (specials[i % 8] ^ ((i / 8 % 2) as u16) << 15).to_le_bytes())
            .collect()
    };
    let clear = |b: &mut B, v: &B::TextureView| {
        b.begin_pass(&color_pass::<B>(v, LoadOp::Clear([0.5f32.to_bits(); 4])));
        b.end_pass();
    };
    let drawn = 0x3800u16.to_le_bytes().repeat(4);
    // (layers, layer written, x, y, width, height) of each part.
    for (layers, layer, x0, y0, w, h) in [
        (1u32, 0u32, 1usize, 1usize, 2usize, 2usize),
        (1, 0, 0, 1, 4, 2),
        (1, 0, 1, 0, 2, 4),
        (2, 1, 0, 0, 4, 4),
    ] {
        let what = format!("{w} by {h} texels at ({x0}, {y0}) of layer {layer} of {layers}");
        let t = texture(&mut b, f, (4, 4), layers, 1, usage);
        let v = view(&mut b, &t, f);
        clear(&mut b, &v);
        let part = halves(w * h * 4);
        b.write_texture(
            &region(&t, 0, layer, x0 as u32, y0 as u32),
            extent(w as u32, h as u32, 1),
            &part,
            w as u32 * 8,
            h as u32,
            WriteMode::Ordered,
        );
        let got = read_texture(&mut b, region(&t, 0, 0, 0, 0), extent(4, 4, 1), 8);
        let want: Vec<u8> = (0..16usize)
            .flat_map(|i| {
                let (x, y) = (i % 4, i / 4);
                if layer == 0 && (x0..x0 + w).contains(&x) && (y0..y0 + h).contains(&y) {
                    let k = (y - y0) * w + (x - x0);
                    part[k * 8..k * 8 + 8].to_vec()
                } else {
                    drawn.clone()
                }
            })
            .collect();
        assert_eq!(got, want, "layer 0 after {what} written after a clear");
        if layer == 1 {
            let got = read_texture(&mut b, region(&t, 0, 1, 0, 0), extent(4, 4, 1), 8);
            assert_eq!(got, part, "layer 1 after {what} written after a clear");
        }
    }
    let t = texture(&mut b, f, (4, 4), 1, 1, usage);
    let v = view(&mut b, &t, f);
    clear(&mut b, &v);
    let whole = halves(64);
    b.write_texture(
        &region(&t, 0, 0, 0, 0),
        extent(4, 4, 1),
        &whole,
        32,
        4,
        WriteMode::Ordered,
    );
    let got = read_texture(&mut b, region(&t, 0, 0, 0, 0), extent(4, 4, 1), 8);
    assert_eq!(got, whole, "the whole level written after a clear");
    ok(&mut b);
}

/// Each state block that needs a feature is made exactly when the back end reports that feature, and
/// otherwise refused as [`GpuError::Absent`] of that feature alone (the interface's error for a
/// front that did not read the caps); blocks that need none are made. Each block below differs from
/// one every back end makes in one field: a raster filling lines (`POLYGON_MODE`) or points
/// (`POLYGON_MODE_POINT`), with the other provoking vertex or clip depth, clamping depth
/// (`DEPTH_CLAMP`), with a bias clamp (`DEPTH_BIAS_CLAMP`), a bias with a fraction
/// (`FRACTIONAL_DEPTH_BIAS`), a wide line (`WIDE_LINES`) or a sample mask (`SAMPLE_MASK`); a blend
/// whose targets differ, in any one field (`INDEPENDENT_BLEND`), reading the second source (`DUAL_SOURCE_BLEND`),
/// the constant alpha (`BLEND_CONSTANT_ALPHA`) or with a logic operation (`LOGIC_OP`); a depth and
/// stencil block whose faces' read or write masks differ (`STENCIL_PER_FACE`) or with depth bounds
/// (`DEPTH_BOUNDS`). A blend for every target alike is made whatever its other targets hold.
pub fn states_needing_a_feature_are_made_exactly_when_it_is_reported<B: Gpu>(mut b: B) {
    let has = b.caps().features;
    let judge = |what: &str, needs: Features, made: Result<(), GpuError>| {
        let want = if has.contains(needs) {
            Ok(())
        } else {
            Err(GpuError::Absent(needs))
        };
        assert_eq!(made, want, "{what}, which needs {needs:?}");
    };
    let (last, minus_one) = (
        has.contains(Features::PROVOKING_VERTEX_LAST),
        has.contains(Features::CLIP_DEPTH_MINUS_ONE),
    );
    let mut base = raster_desc(if last {
        ProvokingVertex::Last
    } else {
        ProvokingVertex::First
    });
    base.depth_minus_one = minus_one;
    let made = b.create_raster(&base).map(|_| ());
    assert_eq!(made, Ok(()), "a raster needing no feature");
    let other_provoking = if last {
        Features::PROVOKING_VERTEX_FIRST
    } else {
        Features::PROVOKING_VERTEX_LAST
    };
    let other_clip = if minus_one {
        Features::CLIP_DEPTH_ZERO_ONE
    } else {
        Features::CLIP_DEPTH_MINUS_ONE
    };
    let rasters: [(&str, Features, fn(&mut RasterDesc)); 9] = [
        ("lines filled", Features::POLYGON_MODE, |r| {
            r.fill = FillMode::Line
        }),
        ("points filled", Features::POLYGON_MODE_POINT, |r| {
            r.fill = FillMode::Point
        }),
        ("depth clamped", Features::DEPTH_CLAMP, |r| {
            r.depth_clip = false
        }),
        ("a bias clamp", Features::DEPTH_BIAS_CLAMP, |r| {
            r.depth_bias = 2.0f32.to_bits();
            r.depth_bias_clamp = 0.5f32.to_bits();
        }),
        (
            "a bias with a fraction",
            Features::FRACTIONAL_DEPTH_BIAS,
            |r| r.depth_bias = 1.5f32.to_bits(),
        ),
        ("a wide line", Features::WIDE_LINES, |r| {
            r.line_width = 2.0f32.to_bits()
        }),
        ("a sample mask", Features::SAMPLE_MASK, |r| {
            r.sample_mask = 1
        }),
        ("the other provoking vertex", other_provoking, |r| {
            r.provoking = match r.provoking {
                ProvokingVertex::Last => ProvokingVertex::First,
                ProvokingVertex::First => ProvokingVertex::Last,
            }
        }),
        ("the other clip depth", other_clip, |r| {
            r.depth_minus_one = !r.depth_minus_one
        }),
    ];
    for (what, needs, change) in rasters {
        let mut desc = base;
        change(&mut desc);
        let made = b.create_raster(&desc).map(|_| ());
        judge(&format!("a raster with {what}"), needs, made);
    }
    let add = |src, dst| BlendComponent {
        src,
        dst,
        op: BlendOp::Add,
    };
    let blending = |src, dst| RenderTargetBlend {
        blend: Some((add(src, dst), add(BlendFactor::One, BlendFactor::Zero))),
        writes: ColorWrites::all(),
    };
    let alike = BlendDesc {
        targets: [opaque(); MAX_COLOR_TARGETS],
        same_for_all: true,
        alpha_to_coverage: false,
        logic_op: None,
    };
    let mut others_differ = alike;
    others_differ.targets[1] = blending(BlendFactor::SrcAlpha, BlendFactor::OneMinusSrcAlpha);
    for (what, desc) in [
        ("a blend for every target alike", alike),
        (
            "a blend for every target alike whose other targets differ",
            others_differ,
        ),
    ] {
        let made = b.create_blend(&desc).map(|_| ());
        assert_eq!(made, Ok(()), "{what}, which needs no feature");
    }
    let mut per_target = others_differ;
    per_target.same_for_all = false;
    let mut second = alike;
    second.targets = [blending(BlendFactor::Src1, BlendFactor::OneMinusSrc1); MAX_COLOR_TARGETS];
    let mut constant_alpha = alike;
    constant_alpha.targets = [blending(
        BlendFactor::ConstantAlpha,
        BlendFactor::OneMinusConstantAlpha,
    ); MAX_COLOR_TARGETS];
    let mut logic = alike;
    logic.logic_op = Some(LogicOp::Xor);
    for (what, needs, desc) in [
        (
            "targets that differ",
            Features::INDEPENDENT_BLEND,
            per_target,
        ),
        ("the second source", Features::DUAL_SOURCE_BLEND, second),
        (
            "the constant alpha",
            Features::BLEND_CONSTANT_ALPHA,
            constant_alpha,
        ),
        ("a logic operation", Features::LOGIC_OP, logic),
    ] {
        let made = b.create_blend(&desc).map(|_| ());
        judge(&format!("a blend with {what}"), needs, made);
    }
    // Targets that differ in one field alone: blending on or off, each factor and operation of the
    // colour or the alpha, or the write mask.
    let t0 = blending(BlendFactor::SrcAlpha, BlendFactor::OneMinusSrcAlpha);
    let (c, a) = t0.blend.expect("blends");
    let one_field = [
        ("blending", RenderTargetBlend { blend: None, ..t0 }),
        (
            "colour source factor",
            RenderTargetBlend {
                blend: Some((
                    BlendComponent {
                        src: BlendFactor::One,
                        ..c
                    },
                    a,
                )),
                ..t0
            },
        ),
        (
            "colour destination factor",
            RenderTargetBlend {
                blend: Some((
                    BlendComponent {
                        dst: BlendFactor::One,
                        ..c
                    },
                    a,
                )),
                ..t0
            },
        ),
        (
            "colour operation",
            RenderTargetBlend {
                blend: Some((
                    BlendComponent {
                        op: BlendOp::Max,
                        ..c
                    },
                    a,
                )),
                ..t0
            },
        ),
        (
            "alpha source factor",
            RenderTargetBlend {
                blend: Some((
                    c,
                    BlendComponent {
                        src: BlendFactor::Zero,
                        ..a
                    },
                )),
                ..t0
            },
        ),
        (
            "alpha destination factor",
            RenderTargetBlend {
                blend: Some((
                    c,
                    BlendComponent {
                        dst: BlendFactor::One,
                        ..a
                    },
                )),
                ..t0
            },
        ),
        (
            "alpha operation",
            RenderTargetBlend {
                blend: Some((
                    c,
                    BlendComponent {
                        op: BlendOp::Max,
                        ..a
                    },
                )),
                ..t0
            },
        ),
        (
            "write mask",
            RenderTargetBlend {
                writes: ColorWrites::R,
                ..t0
            },
        ),
    ];
    for (what, t1) in one_field {
        let mut desc = alike;
        desc.same_for_all = false;
        desc.targets = [t0; MAX_COLOR_TARGETS];
        desc.targets[1] = t1;
        let made = b.create_blend(&desc).map(|_| ());
        judge(
            &format!("a blend whose targets differ in their {what} alone"),
            Features::INDEPENDENT_BLEND,
            made,
        );
    }
    let keep = StencilFace {
        compare: CompareFn::Always,
        fail: StencilOp::Keep,
        depth_fail: StencilOp::Keep,
        pass: StencilOp::Keep,
    };
    let plain = DepthStencilDesc {
        depth_compare: Some(CompareFn::Less),
        depth_write: true,
        stencil: Some((keep, keep)),
        stencil_read_mask: [0xff; 2],
        stencil_write_mask: [0xff; 2],
        depth_bounds: None,
    };
    let made = b.create_depth_stencil(&plain).map(|_| ());
    assert_eq!(made, Ok(()), "a depth and stencil block needing no feature");
    let mut reads = plain;
    reads.stencil_read_mask = [0xff, 0x0f];
    let mut writes = plain;
    writes.stencil_write_mask = [0x0f, 0xff];
    let mut bounds = plain;
    bounds.depth_bounds = Some([0, 1.0f32.to_bits()]);
    for (what, needs, desc) in [
        (
            "faces' read masks that differ",
            Features::STENCIL_PER_FACE,
            reads,
        ),
        (
            "faces' write masks that differ",
            Features::STENCIL_PER_FACE,
            writes,
        ),
        ("depth bounds", Features::DEPTH_BOUNDS, bounds),
    ] {
        let made = b.create_depth_stencil(&desc).map(|_| ());
        judge(
            &format!("a depth and stencil block with {what}"),
            needs,
            made,
        );
    }
    ok(&mut b);
}

/// Every byte value in every channel of an sRGB texture (`rgba8unorm_srgb` and `bgra8unorm_srgb`)
/// copied into its linear twin, and the linear texture's bytes copied into the sRGB format, arrive
/// as stored: a copy moves bits, so no channel is encoded, decoded or rounded on the way.
pub fn every_byte_of_an_srgb_texture_copies_into_its_linear_twin_as_stored<B: Gpu>(mut b: B) {
    let side = 16u32;
    let bytes: Vec<u8> = (0..=u8::MAX)
        .flat_map(|i| [i, u8::MAX - i, i.wrapping_mul(7).wrapping_add(3), i])
        .collect();
    let usage = TextureUsage::COPY_SRC | TextureUsage::COPY_DST | TextureUsage::SAMPLE;
    for (srgb, linear) in [
        (Format::Rgba8UnormSrgb, Format::Rgba8Unorm),
        (Format::Bgra8UnormSrgb, Format::Bgra8Unorm),
    ] {
        for (from, to) in [(srgb, linear), (linear, srgb)] {
            let src = texture(&mut b, from, (side, side), 1, 1, usage);
            b.write_texture(
                &region(&src, 0, 0, 0, 0),
                extent(side, side, 1),
                &bytes,
                side * 4,
                side,
                WriteMode::Ordered,
            );
            let dst = texture(&mut b, to, (side, side), 1, 1, usage);
            b.copy_texture(
                &region(&src, 0, 0, 0, 0),
                &region(&dst, 0, 0, 0, 0),
                extent(side, side, 1),
            );
            let got = read_texture(&mut b, region(&dst, 0, 0, 0, 0), extent(side, side, 1), 4);
            let wrong: Vec<String> = got
                .iter()
                .zip(&bytes)
                .enumerate()
                .filter(|(_, (g, w))| g != w)
                .map(|(i, (g, w))| format!("texel {} channel {}: {w} became {g}", i / 4, i % 4))
                .collect();
            assert!(
                wrong.is_empty(),
                "{from:?} into {to:?}: {} bytes: {wrong:?}",
                wrong.len()
            );
        }
    }
    ok(&mut b);
}

/// Every one of the 2^16 depth words, written into a 256 by 256 `Depth16Unorm` texture (word i at
/// texel i) and copied out to a buffer, comes back as written: a back end reading depth by sampling
/// it finds each word from its float. Every word that came back otherwise is named.
pub fn every_16_bit_depth_word_copies_out_as_written<B: Gpu>(mut b: B) {
    let format = Format::Depth16Unorm;
    if !b.caps().formats.uses[format as usize].contains(FormatUse::COPY_OUT) {
        return;
    }
    let side = 1u32 << 8;
    let t = texture(
        &mut b,
        format,
        (side, side),
        1,
        1,
        TextureUsage::COPY_SRC | TextureUsage::COPY_DST,
    );
    let written: Vec<u8> = (0..=u16::MAX).flat_map(u16::to_le_bytes).collect();
    b.write_texture(
        &region(&t, 0, 0, 0, 0),
        extent(side, side, 1),
        &written,
        side * 2,
        side,
        WriteMode::Ordered,
    );
    let size = u64::from(side * side) * 2;
    let out = buffer(&mut b, size, BufferUsage::COPY_SRC | BufferUsage::COPY_DST);
    b.copy_texture_to_buffer(
        &region(&t, 0, 0, 0, 0),
        &CopyBufferTexture {
            buffer: &out,
            offset: 0,
            row_pitch: side * 2,
            rows_per_layer: side,
        },
        extent(side, side, 1),
    );
    let got = read_buffer(&mut b, &out, 0, size);
    let wrong: Vec<String> = got
        .as_chunks::<2>()
        .0
        .iter()
        .zip(0..=u16::MAX)
        .filter_map(|(bytes, word)| {
            let read = u16::from_le_bytes(*bytes);
            (read != word).then(|| format!("{word:#06x} read as {read:#06x}"))
        })
        .collect();
    assert!(wrong.is_empty(), "{} words: {wrong:?}", wrong.len());
    ok(&mut b);
}

/// A depth texture copied into another of its format holds every value written: every one of the
/// 2^16 words of a 256 by 256 `Depth16Unorm` texture, and 4096 floats from 0 to 1 (each k / 4095,
/// none a denormal) of a 64 by 64 `Depth32Float` one, copied whole into a second texture and read
/// back from it as they were written (a copy moves bits).
pub fn depth_textures_copied_into_their_own_format_keep_every_value<B: Gpu>(mut b: B) {
    let usage = TextureUsage::COPY_SRC | TextureUsage::COPY_DST;
    let floats: Vec<u8> = (0..4096u32)
        .flat_map(|k| (k as f32 / 4095.0).to_le_bytes())
        .collect();
    let words: Vec<u8> = (0..=u16::MAX).flat_map(u16::to_le_bytes).collect();
    for (format, side, bytes) in [
        (Format::Depth16Unorm, 256u32, words),
        (Format::Depth32Float, 64, floats),
    ] {
        if !b.caps().formats.uses[format as usize].contains(FormatUse::COPY_OUT) {
            continue;
        }
        let texel = bytes.len() as u32 / (side * side);
        let src = texture(&mut b, format, (side, side), 1, 1, usage);
        let dst = texture(&mut b, format, (side, side), 1, 1, usage);
        b.write_texture(
            &region(&src, 0, 0, 0, 0),
            extent(side, side, 1),
            &bytes,
            side * texel,
            side,
            WriteMode::Ordered,
        );
        b.copy_texture(
            &region(&src, 0, 0, 0, 0),
            &region(&dst, 0, 0, 0, 0),
            extent(side, side, 1),
        );
        let got = read_texture(
            &mut b,
            region(&dst, 0, 0, 0, 0),
            extent(side, side, 1),
            texel as usize,
        );
        let wrong = got
            .chunks(texel as usize)
            .zip(bytes.chunks(texel as usize))
            .filter(|(g, w)| g != w)
            .count();
        assert_eq!(wrong, 0, "{format:?}: texels copied otherwise than written");
    }
    ok(&mut b);
}

/// Writes `words` into level `mip` of `t` (`width` texels wide at that level, as high as the words reach) and copies
/// the rectangle at `at` of `size` out of it: the words it reads, a row after another.
fn depth_words_out<B: Gpu>(
    b: &mut B,
    t: &B::Texture,
    mip: u32,
    width: u32,
    words: &[u32],
    at: (u32, u32),
    size: (u32, u32),
) -> Vec<u32> {
    let rows = words.len() as u32 / width;
    let written: Vec<u8> = words.iter().copied().flat_map(u32::to_le_bytes).collect();
    b.write_texture(
        &region(t, mip, 0, 0, 0),
        extent(width, rows, 1),
        &written,
        width * 4,
        rows,
        WriteMode::Ordered,
    );
    // A buffer row of 256 bytes, the pitch every back end copies at.
    let pitch = 256;
    let bytes = u64::from(pitch * size.1);
    let out = buffer(b, bytes, BufferUsage::COPY_SRC | BufferUsage::COPY_DST);
    b.copy_texture_to_buffer(
        &region(t, mip, 0, at.0, at.1),
        &CopyBufferTexture {
            buffer: &out,
            offset: 0,
            row_pitch: pitch,
            rows_per_layer: size.1,
        },
        extent(size.0, size.1, 1),
    );
    let got = read_buffer(b, &out, 0, bytes);
    (0..size.1)
        .flat_map(|y| (0..size.0).map(move |x| (y * pitch + x * 4) as usize))
        .map(|at| u32::from_le_bytes(got[at..at + 4].try_into().expect("a word")))
        .collect()
}

/// The 24-bit depth words a device may sample alike (2^24 - 2 and 2^24 - 1 both sample to 1.0 where
/// sampling multiplies by the reciprocal of 2^24 - 1 and rounds), written at level 1 of a
/// `Depth24Plus` texture, copy out as written: the whole level, and a one-texel rectangle off its
/// origin in x, in y (below a texel at the origin holding the other word that samples alike, each
/// way), and in both, each word in the low 24 bits (`DEPTH24_UNORM` promises the stored word). So do a level wider than
/// high and one higher than wide, whole and off their origins. Then
/// level 1 of a texture of three layers, each layer written with those words in another order (at (1, 1):
/// 2^24 - 2, 2^24 - 1, 2^24 - 2), copies the texel at (1, 1) of the three layers out in one copy,
/// each layer's own word.
pub fn a_24_bit_depth_level_and_a_texel_off_its_origin_copy_out_as_written<B: Gpu>(mut b: B) {
    let format = Format::Depth24Plus;
    if !b.caps().features.contains(Features::DEPTH24_UNORM)
        || !b.caps().formats.uses[format as usize].contains(FormatUse::COPY_OUT)
    {
        return;
    }
    let t = texture(
        &mut b,
        format,
        (4, 4),
        1,
        2,
        TextureUsage::COPY_SRC | TextureUsage::COPY_DST,
    );
    let words = [0xff_fffe, 0xff_ffff, 0x00_0001, 0xff_fffe];
    let low = |got: Vec<u32>| got.into_iter().map(|w| w & 0xff_ffff).collect::<Vec<_>>();
    let whole = depth_words_out(&mut b, &t, 1, 2, &words, (0, 0), (2, 2));
    assert_eq!(low(whole), words, "level 1, whole");
    let one = depth_words_out(&mut b, &t, 1, 2, &words, (1, 1), (1, 1));
    assert_eq!(low(one), [0xff_fffe], "level 1, the texel at (1, 1)");
    let one = depth_words_out(&mut b, &t, 1, 2, &words, (1, 0), (1, 1));
    assert_eq!(low(one), [0xff_ffff], "level 1, the texel at (1, 0)");
    // The texel at (0, 1) and the one at the origin hold the two words that sample alike, each way.
    for (origin, below) in [(0xff_fffe, 0xff_ffff), (0xff_ffff, 0xff_fffe)] {
        let moved = [origin, 0x00_0001, below, 0x00_0001];
        let one = depth_words_out(&mut b, &t, 1, 2, &moved, (0, 1), (1, 1));
        assert_eq!(
            low(one),
            [below],
            "level 1, the texel at (0, 1) below {origin:#x}"
        );
    }
    // Texels sampled alike in every row and column, so that none is copied as another holds.
    let long = [
        0xff_fffe, 0xff_ffff, 0xff_fffe, 0xff_ffff, 0x00_0001, 0xff_fffe, 0xff_ffff, 0xff_fffe,
    ];
    for (width, height) in [(4, 2), (2, 4)] {
        let t = texture(
            &mut b,
            format,
            (2 * width, 2 * height),
            1,
            2,
            TextureUsage::COPY_SRC | TextureUsage::COPY_DST,
        );
        let whole = depth_words_out(&mut b, &t, 1, width, &long, (0, 0), (width, height));
        assert_eq!(low(whole), long, "level 1 of {width} by {height}, whole");
        for at in [(1, 0), (0, 1)] {
            let size = (width - at.0, height - at.1);
            let part = depth_words_out(&mut b, &t, 1, width, &long, at, size);
            let held = |x, y| long[(y * width + x) as usize];
            let want: Vec<u32> = (at.1..height)
                .flat_map(|y| (at.0..width).map(move |x| held(x, y)))
                .collect();
            assert_eq!(
                low(part),
                want,
                "level 1 of {width} by {height} from {at:?}"
            );
        }
    }
    let layered = texture(
        &mut b,
        format,
        (4, 4),
        3,
        2,
        TextureUsage::COPY_SRC | TextureUsage::COPY_DST,
    );
    let layer_words = [
        words,
        [0x00_0001, 0xff_fffe, 0xff_fffe, 0xff_ffff],
        [0xff_ffff, 0x00_0001, 0xff_ffff, 0xff_fffe],
    ];
    let written: Vec<u8> = layer_words
        .iter()
        .flatten()
        .copied()
        .flat_map(u32::to_le_bytes)
        .collect();
    b.write_texture(
        &region(&layered, 1, 0, 0, 0),
        extent(2, 2, 3),
        &written,
        8,
        2,
        WriteMode::Ordered,
    );
    let out = buffer(&mut b, 768, BufferUsage::COPY_SRC | BufferUsage::COPY_DST);
    b.copy_texture_to_buffer(
        &region(&layered, 1, 0, 1, 1),
        &CopyBufferTexture {
            buffer: &out,
            offset: 0,
            row_pitch: 256,
            rows_per_layer: 1,
        },
        extent(1, 1, 3),
    );
    let got = read_buffer(&mut b, &out, 0, 768);
    let word = |at: usize| u32::from_le_bytes(got[at..at + 4].try_into().expect("a word"));
    assert_eq!(
        low(vec![word(0), word(256), word(512)]),
        layer_words.map(|w| w[3]),
        "level 1, the texel at (1, 1) of layers 0, 1 and 2"
    );
    ok(&mut b);
}

/// `Depth32Float` texels holding the floats a device stores 24-bit words as (the float just above
/// 2^24 - 2 over 2^24, 0x3f7f_ffff, and 1.0) copy out as the bits written: a float format's copy
/// is its bits, whatever words 24-bit depth samples alike.
pub fn depth32float_texels_at_the_floats_of_24_bit_words_copy_out_as_written<B: Gpu>(mut b: B) {
    let format = Format::Depth32Float;
    if !b.caps().formats.uses[format as usize].contains(FormatUse::COPY_OUT) {
        return;
    }
    let t = texture(
        &mut b,
        format,
        (2, 2),
        1,
        1,
        TextureUsage::COPY_SRC | TextureUsage::COPY_DST,
    );
    let words = [0x3f7f_ffff, 0x3f80_0000, 0x3f7f_fffe, 0x0000_0000];
    let got = depth_words_out(&mut b, &t, 0, 2, &words, (0, 0), (2, 2));
    assert_eq!(got, words, "the bits of each float");
    ok(&mut b);
}

/// A triangle list of 16-bit indices drawn without restart, one of its indices 0xffff (the value a
/// restart would take): with restart off every index is a vertex (`DrawCall::restart`), so vertex
/// 65535 is drawn and the two triangles cover the whole target in 0.2's red (51).
pub fn the_largest_16_bit_index_without_restart_is_a_vertex<B: Gpu>(mut b: B) {
    const N: u32 = 4;
    const LAST: usize = 0xffff;
    // Vertex 0 at (-1, -1), 1 at (-1, 1), 2 at (1, 1), the last at (1, -1); the rest unused.
    let mut verts = vec![9.0f32; (LAST + 1) * 3];
    for (vertex, (x, y)) in [
        (0, (-1.0, -1.0)),
        (1, (-1.0, 1.0)),
        (2, (1.0, 1.0)),
        (LAST, (1.0, -1.0)),
    ] {
        verts[vertex * 3..vertex * 3 + 3].copy_from_slice(&[x, y, 0.2]);
    }
    let vb = vertex_buffer(&mut b, &verts);
    let p = program(&mut b, VALUES, "flat", "red");
    let bl = blend(&mut b, opaque());
    let ds = depth_test(&mut b, None, false);
    let rs = raster(&mut b, CullMode::None);
    let vl = positions_and_values(&mut b);
    let vp = viewport(N, N);
    let streams = [Some(VertexBinding {
        buffer: &vb,
        offset: 0,
    })];
    let indices: Vec<u8> = [0u16, 1, 0xffff, 0xffff, 1, 2]
        .iter()
        .flat_map(|i| i.to_le_bytes())
        .collect();
    let ib = buffer(
        &mut b,
        indices.len() as u64,
        BufferUsage::INDEX | BufferUsage::COPY_DST,
    );
    b.write_buffer(&ib, 0, &indices, WriteMode::Discard);
    let (t, v) = rgba8_target(&mut b, N);
    b.begin_pass(&color_pass::<B>(&v, LoadOp::Clear([0; 4])));
    b.draw(&DrawCall {
        index: Some(IndexBinding {
            buffer: &ib,
            offset: 0,
            format: IndexFormat::U16,
        }),
        restart: false,
        ..call(
            &p,
            &bl,
            &ds,
            &rs,
            &vl,
            &streams,
            &vp,
            Topology::TriangleList,
            DrawRange::Indexed {
                first: 0,
                count: 6,
                base_vertex: 0,
                first_instance: 0,
                instances: 1,
            },
        )
    });
    b.end_pass();
    let got = read_texture(&mut b, region(&t, 0, 0, 0, 0), extent(N, N, 1), 4);
    let expected: Vec<u8> = (0..N * N).flat_map(|_| [51, 0, 0, 255]).collect();
    assert_close(&got, &expected, 0, 4, N as usize);
    ok(&mut b);
}

/// After draws narrowing the depth range at its near end, its far end or both, 24-bit words copy out as written.
///
/// The words a device may sample alike still copy out as written, whatever depth range the guest's
/// last draw left (`DEPTH24_UNORM` promises the stored word).
pub fn a_24_bit_depth_copy_after_a_narrow_depth_range_copies_out_as_written<B: Gpu>(mut b: B) {
    const N: u32 = 4;
    let format = Format::Depth24Plus;
    if !b.caps().features.contains(Features::DEPTH24_UNORM)
        || !b.caps().formats.uses[format as usize].contains(FormatUse::COPY_OUT)
    {
        return;
    }
    let vb = vertex_buffer(&mut b, &[-1.0, -1.0, 0.2, -1.0, 3.0, 0.2, 3.0, -1.0, 0.2]);
    let p = program(&mut b, VALUES, "flat", "red");
    let bl = blend(&mut b, opaque());
    let ds = depth_test(&mut b, None, false);
    let rs = raster(&mut b, CullMode::None);
    let vl = positions_and_values(&mut b);
    let streams = [Some(VertexBinding {
        buffer: &vb,
        offset: 0,
    })];
    let (_t, v) = rgba8_target(&mut b, N);
    let words = [0xff_fffe, 0xff_ffff, 0x80_0000, 0xff_fffe];
    for range in [[0.25f32, 0.75], [0.25, 1.0], [0.0, 0.75]] {
        let mut vp = viewport(N, N);
        vp[0].min_depth = range[0].to_bits();
        vp[0].max_depth = range[1].to_bits();
        b.begin_pass(&color_pass::<B>(&v, LoadOp::Clear([0; 4])));
        b.draw(&call(
            &p,
            &bl,
            &ds,
            &rs,
            &vl,
            &streams,
            &vp,
            Topology::TriangleList,
            DrawRange::Vertices {
                first: 0,
                count: 3,
                first_instance: 0,
                instances: 1,
            },
        ));
        b.end_pass();
        let t = texture(
            &mut b,
            format,
            (2, 2),
            1,
            1,
            TextureUsage::COPY_SRC | TextureUsage::COPY_DST,
        );
        let got: Vec<u32> = depth_words_out(&mut b, &t, 0, 2, &words, (0, 0), (2, 2))
            .into_iter()
            .map(|w| w & 0xff_ffff)
            .collect();
        assert_eq!(got, words, "after the range {range:?}");
    }
    ok(&mut b);
}

// Suite tests of the state each draw names, which a back end may hand its API only where it changed
// since the draw before: every test draws one value, then another, in one pass, states the picture,
// and states the picture of the next pass, which goes back to a value of the first.

/// Programs of these tests, each passing the vertex's value `v` on to its fragment.
///
/// The value (location 1, or 2 for `vs2`) is the depth for `vs` and `vs2`; `half` draws at depth 0.5. The
/// fragment writes `v` into red, green, every channel or red with alpha zero, or its window depth into red.
const VALUED: &str = "
struct Out { @builtin(position) pos: vec4<f32>, @location(0) @interpolate(flat) v: f32 }
@vertex fn vs(@location(0) p: vec2<f32>, @location(1) v: f32) -> Out {
    return Out(vec4<f32>(p, v, 1.0), v);
}
@vertex fn vs2(@location(0) p: vec2<f32>, @location(2) v: f32) -> Out {
    return Out(vec4<f32>(p, v, 1.0), v);
}
@vertex fn half(@location(0) p: vec2<f32>, @location(1) v: f32) -> Out {
    return Out(vec4<f32>(p, 0.5, 1.0), v);
}
@fragment fn red(i: Out) -> @location(0) vec4<f32> {
    return vec4<f32>(i.v, 0.0, 0.0, 1.0);
}
@fragment fn green(i: Out) -> @location(0) vec4<f32> {
    return vec4<f32>(0.0, i.v, 0.0, 1.0);
}
@fragment fn grey(i: Out) -> @location(0) vec4<f32> {
    return vec4<f32>(i.v);
}
@fragment fn transparent(i: Out) -> @location(0) vec4<f32> {
    return vec4<f32>(i.v, 0.0, 0.0, 0.0);
}
@fragment fn depth(i: Out) -> @location(0) vec4<f32> {
    return vec4<f32>(i.pos.z, 0.0, 0.0, 1.0);
}
";

/// Builds strip quads over whole columns of a target, each with one value for every vertex.
///
/// Each quad covers columns `from..to` of a target `n` pixels wide and its full height, in
/// `positions_and_values`' layout: clockwise as given (y up), or counter-clockwise where `ccw`.
fn column_quads(n: u32, quads: &[(u32, u32, f32, bool)]) -> Vec<f32> {
    let x = |column: u32| column as f32 * 2.0 / n as f32 - 1.0;
    quads
        .iter()
        .flat_map(|&(from, to, v, ccw)| {
            let (l, r) = (x(from), x(to));
            if ccw {
                [l, -1.0, v, r, -1.0, v, l, 1.0, v, r, 1.0, v]
            } else {
                [l, -1.0, v, l, 1.0, v, r, -1.0, v, r, 1.0, v]
            }
        })
        .collect()
}

/// What `v` stores in an 8-bit unorm channel.
fn unorm8(v: f32) -> u8 {
    (v * 255.0).round() as u8
}

/// The bytes of an `n` by `n` four-byte-texel picture, texel by texel from the top row.
fn picture(n: u32, texel: impl Fn(u32, u32) -> [u8; 4]) -> Vec<u8> {
    (0..n)
        .flat_map(|y| (0..n).map(move |x| (x, y)))
        .flat_map(|(x, y)| texel(x, y))
        .collect()
}

/// One pass drawing `draws` in order.
fn pass_of<B: Gpu>(b: &mut B, pass: &PassDesc<'_, B>, draws: &[DrawCall<'_, B>]) {
    b.begin_pass(pass);
    for d in draws {
        b.draw(d);
    }
    b.end_pass();
}

/// Describes a colour pass into `v` cleared to zero, with a depth and stencil view where given.
///
/// The view `ds` is cleared to `depth`, and its stencil to `stencil` where that is given.
fn pass_with<'a, B: Gpu>(
    v: &'a B::TextureView,
    ds: Option<(&'a B::TextureView, f32, Option<u8>)>,
) -> PassDesc<'a, B> {
    let mut pass = color_pass::<B>(v, LoadOp::Clear([0; 4]));
    pass.depth = ds.map(|(view, depth, stencil)| DepthAttachment {
        view,
        depth: Some(AspectOps {
            load: LoadOp::Clear(depth.to_bits()),
            store: StoreOp::Discard,
            read_only: false,
        }),
        stencil: stencil.map(|s| AspectOps {
            load: LoadOp::Clear(s),
            store: StoreOp::Discard,
            read_only: false,
        }),
    });
    pass
}

/// A depth and stencil target of `format`, `n` by `n`, and its view.
fn depth_stencil_target<B: Gpu>(b: &mut B, format: Format, n: u32) -> B::TextureView {
    needs(b, format, FormatUse::DEPTH_STENCIL);
    let t = texture(b, format, (n, n), 1, 1, TextureUsage::RENDER);
    view(b, &t, format)
}

/// Draws with two scissor rectangles in one pass, then with the scissor off, and states both pictures.
pub fn each_draw_takes_its_own_scissor<B: Gpu>(mut b: B) {
    // Each draw is bounded by its own scissor. In one pass, the full quad in red 0.4 with the scissor over
    // column 0, then over columns 2 and 3 of rows 1 and 2, covers both rectangles.

    // The next pass draws the first, then the left half in red 0.8 with the scissor switched off, then the
    // second: columns 0 and 1 are 0.8 and the second rectangle 0.4.
    let n: u32 = 4;
    let (t, v) = rgba8_target(&mut b, n);
    let quads = column_quads(n, &[(0, n, 0.4, false), (0, n / 2, 0.8, false)]);
    let vb = vertex_buffer(&mut b, &quads);
    let p = program(&mut b, VALUED, "vs", "red");
    let bl = blend(&mut b, opaque());
    let ds = depth_test(&mut b, None, false);
    let on = b
        .create_raster(&RasterDesc {
            scissor: true,
            ..raster_desc(any_provoking(&b))
        })
        .expect("create_raster");
    let off = raster(&mut b, CullMode::None);
    let vl = positions_and_values(&mut b);
    let vp = viewport(n, n);
    let streams = [Some(VertexBinding {
        buffer: &vb,
        offset: 0,
    })];
    let first = [ScissorRect {
        x: 0,
        y: 0,
        width: 1,
        height: n,
    }];
    let second = [ScissorRect {
        x: 2,
        y: 1,
        width: 2,
        height: 2,
    }];
    let full = || {
        call(
            &p,
            &bl,
            &ds,
            &on,
            &vl,
            &streams,
            &vp,
            Topology::TriangleStrip,
            vertices(0, 4),
        )
    };
    let left = DrawCall {
        raster: &off,
        scissors: &first,
        range: vertices(4, 4),
        ..full()
    };
    let in_first = |x: u32| x == 0;
    let in_second = |x: u32, y: u32| x >= 2 && (1..3).contains(&y);
    let red = |v: f32| [unorm8(v), 0, 0, 255];
    let pass = pass_with::<B>(&v, None);
    pass_of(
        &mut b,
        &pass,
        &[
            DrawCall {
                scissors: &first,
                ..full()
            },
            DrawCall {
                scissors: &second,
                ..full()
            },
        ],
    );
    let got = read_texture(&mut b, region(&t, 0, 0, 0, 0), extent(n, n, 1), 4);
    let want = picture(n, |x, y| {
        if in_first(x) || in_second(x, y) {
            red(0.4)
        } else {
            [0; 4]
        }
    });
    assert_close(&got, &want, 0, 4, n as usize);
    pass_of(
        &mut b,
        &pass,
        &[
            DrawCall {
                scissors: &first,
                ..full()
            },
            left,
            DrawCall {
                scissors: &second,
                ..full()
            },
        ],
    );
    let got = read_texture(&mut b, region(&t, 0, 0, 0, 0), extent(n, n, 1), 4);
    let want = picture(n, |x, y| {
        if in_second(x, y) {
            red(0.4)
        } else if x < n / 2 {
            red(0.8)
        } else {
            [0; 4]
        }
    });
    assert_close(&got, &want, 0, 4, n as usize);
    ok(&mut b);
}

/// Draws of one pass read one buffer from one place by layouts that take turns, each of a format of three bytes, which a device may
/// have to convert, at a place of its own in the element: each reads its own bytes.
pub fn layouts_that_take_turns_over_one_stream_read_each_its_own<B: Gpu>(mut b: B) {
    const TEXT: &str = "
struct V { @builtin(position) at: vec4<f32>, @location(0) c: vec3<f32> }
@vertex fn vs(@builtin(vertex_index) i: u32, @location(0) c: vec3<f32>) -> V {
    return V(vec4<f32>(f32(i & 1u) * 4.0 - 1.0, f32(i >> 1u) * 4.0 - 1.0, 0.5, 1.0), c);
}
@fragment fn fs(v: V) -> @location(0) vec4<f32> { return vec4<f32>(v.c, 1.0); }";
    let element = f32::from_le_bytes([255, 0, 51, 102]);
    let vb = vertex_buffer(&mut b, &[element; 4]);
    let layouts = [0u32, 1].map(|offset| {
        let mut desc = VertexLayoutDesc {
            streams: [None; MAX_VERTEX_STREAMS],
            attributes: [None; MAX_VERTEX_STREAMS],
        };
        desc.streams[0] = Some(VertexStream {
            stride: 4,
            step: StepMode::Vertex,
        });
        desc.attributes[0] = Some(VertexAttribute {
            location: 0,
            stream: 0,
            offset,
            format: VertexFormat::Unorm8x3,
        });
        b.create_vertex_layout(&desc).expect("create_vertex_layout")
    });
    let p = program(&mut b, TEXT, "vs", "fs");
    let bl = blend(&mut b, opaque());
    let ds = depth_test(&mut b, None, false);
    let rs = raster(&mut b, CullMode::None);
    let n = 4;
    let (t, v) = rgba8_target(&mut b, n);
    let streams = [Some(VertexBinding {
        buffer: &vb,
        offset: 0,
    })];
    let columns = [0.0f32, 1.0, 2.0, 3.0].map(|x| {
        [Viewport {
            x: x.to_bits(),
            width: 1.0f32.to_bits(),
            ..viewport(n, n)[0]
        }]
    });
    let draws = [0, 1, 2, 3].map(|column: usize| {
        call(
            &p,
            &bl,
            &ds,
            &rs,
            &layouts[column % 2],
            &streams,
            &columns[column],
            Topology::TriangleList,
            vertices(0, 3),
        )
    });
    pass_of(&mut b, &pass_with::<B>(&v, None), &draws);
    let got = read_texture(&mut b, region(&t, 0, 0, 0, 0), extent(n, n, 1), 4);
    let want = picture(n, |x, _| {
        [[255, 0, 51, 255], [0, 51, 102, 255]][x as usize % 2]
    });
    assert_close(&got, &want, 0, 4, n as usize);
    ok(&mut b);
}

/// Programs alike but for the binding of the sampler they read a texture through, which their text in another language may not tell, each
/// read through their own, drawn in turn.
pub fn programs_alike_but_for_a_sampler_read_each_through_its_own<B: Gpu>(b: B) {
    let text = |sampler: u32| {
        format!(
            "
@group(0) @binding({sampler}) var s: sampler;
@group(0) @binding(32) var t: texture_2d<f32>;
@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {{
    return vec4<f32>(f32(i & 1u) * 4.0 - 1.0, f32(i >> 1u) * 4.0 - 1.0, 0.5, 1.0);
}}
@fragment fn fs() -> @location(0) vec4<f32> {{
    return textureSampleLevel(t, s, vec2<f32>(1.25, 0.5), 0.0);
}}"
        )
    };
    let (repeated, held) = ([51, 0, 0, 0], [102, 0, 0, 0]);
    drawn_in_turn(b, &[(text(16), repeated), (text(17), held)], &[]);
}

/// Programs alike but for where the numbers of their immediates lie, which their text in another language may not tell, each read their
/// own, drawn in turn: a number after another, apart from it, and in a list of pairs apart.
pub fn programs_alike_but_for_their_immediates_places_read_each_its_own<B: Gpu>(b: B) {
    let immediates = [51u8, 0, 102, 0, 153, 0, 204, 0, 255].map(|v| f32::from(v) / 255.0);
    let bytes = floats(&immediates);
    if (b.caps().limits.immediate_bytes as usize) < bytes.len() {
        return;
    }
    let text = |apart: &str, first: &str, second: &str| {
        format!(
            "
struct Pair {{ {apart}x: f32, y: f32 }}
struct Given {{ {apart}first: f32, second: f32, pairs: array<Pair, 2> }}
var<immediate> given: Given;
@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {{
    return vec4<f32>(f32(i & 1u) * 4.0 - 1.0, f32(i >> 1u) * 4.0 - 1.0, 0.5, 1.0);
}}
@fragment fn fs() -> @location(0) vec4<f32> {{ return vec4<f32>({first}, {second}, 0.0, 1.0); }}"
        )
    };
    // Numbers 0, 1 and pairs of 2 and 3, 4 and 5; or, eight bytes apart, 0, 2 and pairs of 3 and 5, 6 and 8.
    let (near, apart) = ("", "@size(8) ");
    drawn_in_turn(
        b,
        &[
            (text(near, "given.first", "given.second"), [51, 0, 0, 255]),
            (
                text(apart, "given.first", "given.second"),
                [51, 102, 0, 255],
            ),
            (
                text(near, "given.pairs[0].x", "given.pairs[1].x"),
                [102, 153, 0, 255],
            ),
            (
                text(apart, "given.pairs[0].y", "given.pairs[1].x"),
                [0, 204, 0, 255],
            ),
            (
                text(apart, "given.pairs[1].y", "given.pairs[0].x"),
                [255, 0, 0, 255],
            ),
        ],
        &bytes,
    );
}

/// Draws by each program of `ways` in turn, the first between each two others, over a whole target, and holds the picture to the texel
/// beside its text. A program reads a texture of a fifth and two fifths of red at binding 32, a sampler that repeats at 16 and one that
/// keeps to the edge at 17, and `immediates`.
fn drawn_in_turn<B: Gpu>(mut b: B, ways: &[(String, [u8; 4])], immediates: &[u8]) {
    needs(
        &b,
        Format::Rgba8Unorm,
        FormatUse::RENDER | FormatUse::COPY_OUT,
    );
    let tex = texture(
        &mut b,
        Format::Rgba8Unorm,
        (2, 1),
        1,
        1,
        TextureUsage::SAMPLE | TextureUsage::COPY_DST,
    );
    // Texel 0 is of a fifth, which a place past the edge repeats, and texel 1, at the edge, of two.
    let texels = [51u8, 0, 0, 0, 102, 0, 0, 0];
    b.write_texture(
        &region(&tex, 0, 0, 0, 0),
        extent(2, 1, 1),
        &texels,
        8,
        1,
        WriteMode::Ordered,
    );
    let tv = view(&mut b, &tex, Format::Rgba8Unorm);
    let samplers = [AddressMode::Repeat, AddressMode::Clamp].map(|mode| {
        b.create_sampler(&SamplerDesc {
            min: Filter::Nearest,
            mag: Filter::Nearest,
            mip: Filter::Nearest,
            address: [mode; 3],
            lod_range: [0; 2],
            anisotropy: 1,
            compare: None,
            border: BorderColor::TransparentBlack,
        })
        .expect("create_sampler")
    });
    let entry = |binding, resource| BindingEntry {
        binding,
        stages: StageSet::FRAGMENT,
        resource,
    };
    let set = b
        .create_binding_set(&[
            entry(16, BindingResource::Sampler(&samplers[0])),
            entry(17, BindingResource::Sampler(&samplers[1])),
            entry(32, BindingResource::Texture(&tv)),
        ])
        .expect("create_binding_set");
    let layout = VertexLayoutDesc {
        streams: [None; MAX_VERTEX_STREAMS],
        attributes: [None; MAX_VERTEX_STREAMS],
    };
    let vl = b
        .create_vertex_layout(&layout)
        .expect("create_vertex_layout");
    let bl = blend(&mut b, opaque());
    let ds = depth_test(&mut b, None, false);
    let rs = raster(&mut b, CullMode::None);
    let n = 2;
    let (t, v) = rgba8_target(&mut b, n);
    let vp = viewport(n, n);
    // Every shader is there while the others are made, so that each is found again by what it is.
    let stages = [("vs", ShaderStage::Vertex), ("fs", ShaderStage::Fragment)];
    let shaders: Vec<_> = ways
        .iter()
        .map(|(text, _)| stages.map(|(entry, stage)| shader(&mut b, text, entry, stage)))
        .collect();
    let programs: Vec<_> = shaders
        .iter()
        .map(|[vertex, fragment]| {
            let fragment = Some(fragment);
            b.create_program(&Program::Render { vertex, fragment })
                .expect("create_program")
        })
        .collect();
    for shader in shaders.into_iter().flatten() {
        b.destroy(Object::Shader(shader));
    }
    let steps = (1..ways.len()).flat_map(|way| [way, 0]);
    for way in [0].into_iter().chain(steps) {
        let mut bindings = [None; MAX_BINDING_SETS];
        bindings[0] = Some(&set);
        let drawn = DrawCall {
            bindings,
            immediates,
            ..call(
                &programs[way],
                &bl,
                &ds,
                &rs,
                &vl,
                &[],
                &vp,
                Topology::TriangleList,
                vertices(0, 3),
            )
        };
        pass_of(&mut b, &pass_with::<B>(&v, None), &[drawn]);
        let got = read_texture(&mut b, region(&t, 0, 0, 0, 0), extent(n, n, 1), 4);
        assert_eq!(got, ways[way].1.repeat(4), "{}", ways[way].0);
    }
    ok(&mut b);
}

/// Passes alike but for one of as many colour targets as the device takes, whichever that is, go each into its own: the one beside keeps
/// what the pass before left it, and the pass alike to the first goes into the first's.
pub fn passes_alike_but_for_one_target_go_each_into_its_own<B: Gpu>(mut b: B) {
    let format = Format::R8Unorm;
    needs(&b, format, FormatUse::RENDER | FormatUse::COPY_OUT);
    // Each takes a byte a sample.
    let limits = &b.caps().limits;
    let most = limits.color_targets.min(limits.color_bytes_per_sample);
    let count = (most as usize).min(MAX_COLOR_TARGETS);
    assert!(count >= 4, "{count} colour targets");
    let mut made = || {
        let usage = TextureUsage::RENDER | TextureUsage::COPY_SRC;
        let t = texture(&mut b, format, (1, 1), 1, 1, usage);
        let v = view(&mut b, &t, format);
        (t, v)
    };
    let own: Vec<_> = (0..count).map(|_| made()).collect();
    let others: Vec<_> = (0..count).map(|_| made()).collect();
    // The target every pass has at a place, but for the one of the place `beside`; each is cleared to `value`.
    let pass = |b: &mut B, beside: Option<usize>, value: u8| {
        let mut colors: [_; MAX_COLOR_TARGETS] = Default::default();
        for (place, slot) in colors.iter_mut().enumerate().take(count) {
            let of = if beside == Some(place) { &others } else { &own };
            let load = LoadOp::Clear([(f32::from(value) / 255.0).to_bits(); 4]);
            *slot = color_pass::<B>(&of[place].1, load).colors[0].take();
        }
        pass_of(
            b,
            &PassDesc {
                colors,
                depth: None,
                empty: None,
                occlusion: None,
            },
            &[],
        );
    };
    let held = |b: &mut B, of: &[(B::Texture, B::TextureView)], place: usize| {
        read_texture(b, region(&of[place].0, 0, 0, 0, 0), extent(1, 1, 1), 1)[0]
    };
    pass(&mut b, None, 10);
    for beside in 0..count {
        let value = 20 + beside as u8;
        pass(&mut b, Some(beside), value);
        let left = if beside == 0 { 10 } else { 100 };
        assert_eq!(held(&mut b, &own, beside), left, "beside place {beside}");
        assert_eq!(held(&mut b, &others, beside), value, "place {beside}");
        pass(&mut b, None, 100);
        for place in 0..count {
            assert_eq!(held(&mut b, &own, place), 100, "place {place}");
        }
        assert_eq!(
            held(&mut b, &others, beside),
            value,
            "place {beside}, after"
        );
    }
    ok(&mut b);
}

/// The corners of a square of texels' middles: down its left side, over to the top of its right one, and down that.
const CORNERS: &str = "
@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
    let texel = vec2<f32>(1.5 + 5.0 * f32(i >> 1u), 1.5 + 5.0 * f32(i & 1u));
    return vec4<f32>(texel.x / 4.0 - 1.0, 1.0 - texel.y / 4.0, 0.5, 1.0);
}
@fragment fn fs() -> @location(0) vec4<f32> { return vec4<f32>(1.0); }";

/// Draws alike but for what their vertices make are each drawn as they say: four vertices as points, a triangle and a strip of two, each
/// after each other.
pub fn draws_alike_but_for_their_topology_are_each_drawn_as_theirs<B: Gpu>(b: B) {
    let lines = [Topology::LineList, Topology::LineStrip];
    drawn_as_their_topologies(b, |topology| !lines.contains(&topology));
}

/// The same with lines and a line strip among them, for a back end that draws lines, which the recorder does not.
pub fn draws_alike_but_for_their_topology_are_each_drawn_as_theirs_with_lines<B: Gpu>(b: B) {
    drawn_as_their_topologies(b, |_| true);
}

/// Draws four vertices as each topology that `drawn` takes after each other, and holds texels of the picture to what each makes of them.
fn drawn_as_their_topologies<B: Gpu>(mut b: B, takes: impl Fn(Topology) -> bool) {
    const N: u32 = 8;
    needs(
        &b,
        Format::Rgba8Unorm,
        FormatUse::RENDER | FormatUse::COPY_OUT,
    );
    // On both sides, on the line between them, in the first triangle and in the second.
    let (left, right, across) = ((1, 3), (6, 3), (3, 4));
    let (first, second) = ((2, 3), (5, 4));
    let ways: [(_, &[(u32, u32)], &[(u32, u32)]); 5] = [
        (
            Topology::PointList,
            &[(1, 1), (1, 6), (6, 1), (6, 6)],
            &[left, right, across, first, second],
        ),
        (Topology::LineList, &[left, right], &[across, first, second]),
        (
            Topology::LineStrip,
            &[left, right, across],
            &[first, second],
        ),
        (Topology::TriangleList, &[first], &[second]),
        (Topology::TriangleStrip, &[first, second], &[]),
    ];
    let p = program(&mut b, CORNERS, "vs", "fs");
    let none = VertexLayoutDesc {
        streams: [None; MAX_VERTEX_STREAMS],
        attributes: [None; MAX_VERTEX_STREAMS],
    };
    let vl = b.create_vertex_layout(&none).expect("create_vertex_layout");
    let bl = blend(&mut b, opaque());
    let ds = depth_test(&mut b, None, false);
    let rs = raster(&mut b, CullMode::None);
    let (t, v) = rgba8_target(&mut b, N);
    let vp = viewport(N, N);
    let ways: Vec<_> = ways.into_iter().filter(|way| takes(way.0)).collect();
    let turns = ways
        .iter()
        .flat_map(|a| ways.iter().flat_map(move |b| [*a, *b]));
    for (topology, drawn, clear) in turns {
        let call = call(&p, &bl, &ds, &rs, &vl, &[], &vp, topology, vertices(0, 4));
        pass_of(&mut b, &pass_with::<B>(&v, None), &[call]);
        let got = read_texture(&mut b, region(&t, 0, 0, 0, 0), extent(N, N, 1), 4);
        let red = |&(x, y): &(u32, u32)| got[((y * N + x) * 4) as usize];
        let seen = [drawn, clear].map(|texels| texels.iter().map(red).collect::<Vec<_>>());
        let want = [vec![255; drawn.len()], vec![0; clear.len()]];
        assert_eq!(seen, want, "{topology:?}: {drawn:?} drawn, {clear:?} not");
    }
    ok(&mut b);
}

/// Draws alike but for how their raster block fills a triangle, or for the one sample its mask leaves out, are each drawn by theirs,
/// after the block that fills and takes every sample and before it.
pub fn rasters_alike_but_for_their_fill_or_mask_draw_each_as_theirs<B: Gpu>(mut b: B) {
    const N: u32 = 8;
    needs(
        &b,
        Format::Rgba8Unorm,
        FormatUse::RENDER | FormatUse::COPY_OUT,
    );
    let solid = raster_desc(any_provoking(&b));
    // Each with the feature it needs, and whether a texel on a side and one inside are drawn.
    let ways = [
        (solid, Features::empty(), [255, 255]),
        (
            RasterDesc {
                fill: FillMode::Line,
                ..solid
            },
            Features::POLYGON_MODE,
            [255, 0],
        ),
        (
            RasterDesc {
                sample_mask: !1,
                ..solid
            },
            Features::SAMPLE_MASK,
            [0, 0],
        ),
    ];
    let p = program(&mut b, CORNERS, "vs", "fs");
    let vl = b
        .create_vertex_layout(&VertexLayoutDesc {
            streams: [None; MAX_VERTEX_STREAMS],
            attributes: [None; MAX_VERTEX_STREAMS],
        })
        .expect("create_vertex_layout");
    let bl = blend(&mut b, opaque());
    let ds = depth_test(&mut b, None, false);
    let (t, v) = rgba8_target(&mut b, N);
    let vp = viewport(N, N);
    let has = b.caps().features;
    let others = ways.iter().filter(|way| has.contains(way.1));
    for (desc, _, want) in others.flat_map(|way| [&ways[0], way, &ways[0]]) {
        let rs = b.create_raster(desc).expect("create_raster");
        let triangle = Topology::TriangleList;
        let call = call(&p, &bl, &ds, &rs, &vl, &[], &vp, triangle, vertices(0, 3));
        pass_of(&mut b, &pass_with::<B>(&v, None), &[call]);
        let got = read_texture(&mut b, region(&t, 0, 0, 0, 0), extent(N, N, 1), 4);
        let red = [(1, 3), (2, 3)].map(|(x, y)| got[((y * N + x) * 4) as usize]);
        assert_eq!(red, *want, "{desc:?}");
    }
    ok(&mut b);
}

/// Draws alike but for one field of their vertex layout read each what theirs says: another program input, stream, place, format,
/// distance between elements or step, after the layout they are alike to and before it.
pub fn layouts_alike_but_for_one_field_are_each_read_as_theirs<B: Gpu>(mut b: B) {
    const TEXT: &str = "
struct V { @builtin(position) at: vec4<f32>, @location(0) c: vec4<f32>, @location(1) d: vec4<f32> }
@vertex fn vs(@builtin(vertex_index) i: u32, @location(0) c: vec4<f32>, @location(1) d: vec4<f32>) -> V {
    let k = i % 3u;
    return V(vec4<f32>(f32(k & 1u) * 4.0 - 1.0, f32(k >> 1u) * 4.0 - 1.0, 0.5, 1.0), c, d);
}
@fragment fn fs(v: V) -> @location(0) vec4<f32> { return vec4<f32>(v.c.r, v.c.b, v.d.r, v.d.b); }";
    // Vertices 3 to 5 read elements 24, 32 and 40 bytes in; four bytes on, the ones beside; of half the stride, those 12, 16 and 20 bytes
    // in; and stepped by instance the first element.
    let stream = |first: u8| {
        let mut bytes = [0u8; 48];
        for (value, places) in [
            (0u8, &[24, 32, 40][..]),
            (1, &[28, 36, 44]),
            (2, &[12, 16, 20]),
            (3, &[0]),
        ] {
            for &at in places {
                bytes[at] = first + value * 10;
                bytes[at + 2] = first + value * 10 + 5;
            }
        }
        bytes
    };
    let buffers = [stream(10), stream(110)].map(|bytes| {
        let words: Vec<f32> = bytes
            .as_chunks::<4>()
            .0
            .iter()
            .map(|w| f32::from_le_bytes(*w))
            .collect();
        vertex_buffer(&mut b, &words)
    });
    let attribute = |location, stream| {
        Some(VertexAttribute {
            location,
            stream,
            offset: 0,
            format: VertexFormat::Unorm8x4,
        })
    };
    let mut alike = VertexLayoutDesc {
        streams: [None; MAX_VERTEX_STREAMS],
        attributes: [None; MAX_VERTEX_STREAMS],
    };
    let element = VertexStream {
        stride: 8,
        step: StepMode::Vertex,
    };
    alike.streams[0] = Some(element);
    alike.streams[1] = Some(element);
    alike.attributes[0] = attribute(0, 0);
    alike.attributes[1] = attribute(1, 1);
    let with = |change: fn(&mut VertexAttribute, &mut VertexStream)| {
        let mut desc = alike;
        let (Some(a), Some(s)) = (&mut desc.attributes[0], &mut desc.streams[0]) else {
            unreachable!("both are there")
        };
        change(a, s);
        desc
    };
    let mut turned = alike;
    turned.attributes[0] = attribute(1, 0);
    turned.attributes[1] = attribute(0, 1);
    // A stream nothing reads, and an attribute the program does not.
    let mut wider = alike;
    wider.streams[2] = Some(element);
    let mut longer = alike;
    longer.attributes[2] = attribute(2, 1);
    let own = [110, 115];
    let ways = [
        ("alike", alike, [10, 15], own),
        ("another stream", wider, [10, 15], own),
        ("another attribute", longer, [10, 15], own),
        ("input", turned, own, [10, 15]),
        ("stream", with(|a, _| a.stream = 1), own, own),
        ("place", with(|a, _| a.offset = 4), [20, 25], own),
        (
            "format",
            with(|a, _| a.format = VertexFormat::Bgra8Unorm),
            [15, 10],
            own,
        ),
        ("stride", with(|_, s| s.stride = 4), [30, 35], own),
        (
            "step",
            with(|_, s| s.step = StepMode::Instance(1)),
            [40, 45],
            own,
        ),
    ];
    let layouts = ways.map(|way| {
        b.create_vertex_layout(&way.1)
            .expect("create_vertex_layout")
    });
    let p = program(&mut b, TEXT, "vs", "fs");
    let bl = blend(&mut b, opaque());
    let ds = depth_test(&mut b, None, false);
    let rs = raster(&mut b, CullMode::None);
    let n = 2;
    let (t, v) = rgba8_target(&mut b, n);
    let vp = viewport(n, n);
    let streams = [0, 1].map(|at: usize| {
        Some(VertexBinding {
            buffer: &buffers[at],
            offset: 0,
        })
    });
    for way in (0..ways.len()).flat_map(|way| [0, way, 0]) {
        let list = Topology::TriangleList;
        let drawn = call(
            &p,
            &bl,
            &ds,
            &rs,
            &layouts[way],
            &streams,
            &vp,
            list,
            vertices(3, 3),
        );
        pass_of(&mut b, &pass_with::<B>(&v, None), &[drawn]);
        let got = read_texture(&mut b, region(&t, 0, 0, 0, 0), extent(n, n, 1), 4);
        let (what, _, c, d) = ways[way];
        assert_eq!(got, [c, d].concat().repeat(4), "{what}");
    }
    ok(&mut b);
}

/// Two streams bound to one buffer at one place are each read as theirs says, of a format of three bytes, which a device may have to
/// convert, at a place of its own in the element.
pub fn two_streams_from_one_place_are_each_read_as_theirs<B: Gpu>(mut b: B) {
    const TEXT: &str = "
struct V { @builtin(position) at: vec4<f32>, @location(0) c: vec4<f32> }
@vertex fn vs(@builtin(vertex_index) i: u32, @location(0) c: vec3<f32>, @location(1) d: vec3<f32>) -> V {
    return V(vec4<f32>(f32(i & 1u) * 4.0 - 1.0, f32(i >> 1u) * 4.0 - 1.0, 0.5, 1.0), vec4<f32>(c.xz, d.yz));
}
@fragment fn fs(v: V) -> @location(0) vec4<f32> { return v.c; }";
    let element = f32::from_le_bytes([255, 0, 51, 102]);
    let vb = vertex_buffer(&mut b, &[element; 3]);
    let mut desc = VertexLayoutDesc {
        streams: [None; MAX_VERTEX_STREAMS],
        attributes: [None; MAX_VERTEX_STREAMS],
    };
    for stream in 0..2u8 {
        desc.streams[usize::from(stream)] = Some(VertexStream {
            stride: 4,
            step: StepMode::Vertex,
        });
        desc.attributes[usize::from(stream)] = Some(VertexAttribute {
            location: stream.into(),
            stream,
            offset: stream.into(),
            format: VertexFormat::Unorm8x3,
        });
    }
    let vl = b.create_vertex_layout(&desc).expect("create_vertex_layout");
    let p = program(&mut b, TEXT, "vs", "fs");
    let bl = blend(&mut b, opaque());
    let ds = depth_test(&mut b, None, false);
    let rs = raster(&mut b, CullMode::None);
    let n = 2;
    let (t, v) = rgba8_target(&mut b, n);
    let vp = viewport(n, n);
    let streams = [(); 2].map(|()| {
        Some(VertexBinding {
            buffer: &vb,
            offset: 0,
        })
    });
    let list = Topology::TriangleList;
    let drawn = call(&p, &bl, &ds, &rs, &vl, &streams, &vp, list, vertices(0, 3));
    pass_of(&mut b, &pass_with::<B>(&v, None), &[drawn]);
    let got = read_texture(&mut b, region(&t, 0, 0, 0, 0), extent(n, n, 1), 4);
    assert_eq!(got, [255, 51, 51, 102].repeat(4));
    ok(&mut b);
}

/// Programs that read one set each in another stage read it, drawn in turn.
pub fn a_set_is_read_in_whichever_stage_a_program_reads_it<B: Gpu>(mut b: B) {
    let text = |given: &str, shown: &str| {
        format!(
            "
@group(0) @binding(0) var<uniform> held: vec4<f32>;
struct V {{ @builtin(position) at: vec4<f32>, @location(0) c: vec4<f32> }}
@vertex fn vs(@builtin(vertex_index) i: u32) -> V {{
    return V(vec4<f32>(f32(i & 1u) * 4.0 - 1.0, f32(i >> 1u) * 4.0 - 1.0, 0.5, 1.0), {given});
}}
@fragment fn fs(v: V) -> @location(0) vec4<f32> {{ return {shown}; }}"
        )
    };
    let vertex = text("held", "v.c");
    let fragment = text("vec4<f32>(0.0)", "held + v.c");
    let usage = BufferUsage::UNIFORM | BufferUsage::COPY_DST;
    let ub = buffer(&mut b, BLOCK, usage);
    let texel = [51u8, 102, 153, 204];
    b.write_buffer(
        &ub,
        0,
        &floats(&texel.map(|v| f32::from(v) / 255.0)),
        WriteMode::Discard,
    );
    let set = b
        .create_binding_set(&[BindingEntry {
            binding: 0,
            stages: StageSet::VERTEX.union(StageSet::FRAGMENT),
            resource: BindingResource::UniformBuffer(BufferRange {
                buffer: &ub,
                offset: 0,
                size: BLOCK,
            }),
        }])
        .expect("create_binding_set");
    let programs = [&vertex, &fragment].map(|text| program(&mut b, text, "vs", "fs"));
    let vl = b
        .create_vertex_layout(&VertexLayoutDesc {
            streams: [None; MAX_VERTEX_STREAMS],
            attributes: [None; MAX_VERTEX_STREAMS],
        })
        .expect("create_vertex_layout");
    let bl = blend(&mut b, opaque());
    let ds = depth_test(&mut b, None, false);
    let rs = raster(&mut b, CullMode::None);
    let n = 2;
    let (t, v) = rgba8_target(&mut b, n);
    let vp = viewport(n, n);
    for which in [0, 1, 0] {
        let mut bindings = [None; MAX_BINDING_SETS];
        bindings[0] = Some(&set);
        let list = Topology::TriangleList;
        let drawn = DrawCall {
            bindings,
            ..call(
                &programs[which],
                &bl,
                &ds,
                &rs,
                &vl,
                &[],
                &vp,
                list,
                vertices(0, 3),
            )
        };
        pass_of(&mut b, &pass_with::<B>(&v, None), &[drawn]);
        let got = read_texture(&mut b, region(&t, 0, 0, 0, 0), extent(n, n, 1), 4);
        assert_eq!(got, texel.repeat(4), "program {which}");
    }
    ok(&mut b);
}

/// A dispatch samples a colour and then a depth, which a device may bind each in its own way, by one program, and the colour again.
pub fn a_dispatch_samples_a_colour_and_a_depth_in_turn<B: Gpu>(mut b: B) {
    const TEXT: &str = "
@group(0) @binding(16) var s: sampler;
@group(0) @binding(32) var t: texture_2d<f32>;
@group(0) @binding(160) var<storage, read_write> told: array<f32>;
@compute @workgroup_size(1) fn main() { told[0] = textureSampleLevel(t, s, vec2<f32>(0.5), 0.0).x; }";
    let depth = Format::Depth32Float;
    if !b.caps().features.contains(Features::COMPUTE) {
        return;
    }
    needs(&b, depth, FormatUse::DEPTH_STENCIL | FormatUse::SAMPLE);
    let made = [Format::Rgba8Unorm, depth].map(|format| {
        let usage = TextureUsage::RENDER | TextureUsage::SAMPLE;
        let t = texture(&mut b, format, (1, 1), 1, 1, usage);
        view(&mut b, &t, format)
    });
    let one = LoadOp::Clear(f32_bits([1.0, 0.0, 0.0, 0.0]));
    pass_of(&mut b, &color_pass::<B>(&made[0], one), &[]);
    let stored = PassDesc {
        colors: Default::default(),
        depth: Some(DepthAttachment {
            view: &made[1],
            depth: Some(AspectOps {
                load: LoadOp::Clear(0.25f32.to_bits()),
                store: StoreOp::Store,
                read_only: false,
            }),
            stencil: None,
        }),
        empty: None,
        occlusion: None,
    };
    pass_of(&mut b, &stored, &[]);
    let sampler = b
        .create_sampler(&SamplerDesc {
            min: Filter::Nearest,
            mag: Filter::Nearest,
            mip: Filter::Nearest,
            address: [AddressMode::Clamp; 3],
            lod_range: [0; 2],
            anisotropy: 1,
            compare: None,
            border: BorderColor::TransparentBlack,
        })
        .expect("create_sampler");
    let told = buffer(
        &mut b,
        4,
        BufferUsage::STORAGE | BufferUsage::COPY_SRC | BufferUsage::COPY_DST,
    );
    let entry = |binding, resource| BindingEntry {
        binding,
        stages: StageSet::COMPUTE,
        resource,
    };
    let sets = made.each_ref().map(|view| {
        b.create_binding_set(&[
            entry(16, BindingResource::Sampler(&sampler)),
            entry(32, BindingResource::Texture(view)),
            entry(
                160,
                BindingResource::StorageBuffer {
                    range: BufferRange {
                        buffer: &told,
                        offset: 0,
                        size: 4,
                    },
                    writable: true,
                },
            ),
        ])
        .expect("create_binding_set")
    });
    let s = shader(&mut b, TEXT, "main", ShaderStage::Compute);
    let p = b
        .create_program(&Program::Compute(&s))
        .expect("create_program");
    for (which, want) in [(0, 1.0f32), (1, 0.25), (0, 1.0)] {
        let mut bindings = [None; MAX_BINDING_SETS];
        bindings[0] = Some(&sets[which]);
        b.dispatch(&DispatchCall {
            program: &p,
            bindings,
            immediates: &[],
            groups: DispatchGroups::Direct([1, 1, 1]),
        })
        .expect("dispatch");
        let got = read_buffer(&mut b, &told, 0, 4);
        assert_eq!(got, want.to_le_bytes(), "picture {which}");
    }
    ok(&mut b);
}

/// A pass without attachments is not one into a target of one channel alike in all else: what is drawn after it into such a target is
/// there, before another and after it.
pub fn a_pass_without_attachments_is_none_into_a_target_alike<B: Gpu>(mut b: B) {
    const N: u32 = 2;
    let format = Format::R8Unorm;
    needs(&b, format, FormatUse::RENDER | FormatUse::COPY_OUT);
    let vb = vertex_buffer(&mut b, &QUAD);
    let p = program(&mut b, CONSTANT, "vs", "fs");
    let bl = blend(&mut b, opaque());
    let ds = depth_test(&mut b, None, false);
    let rs = raster(&mut b, CullMode::None);
    let vl = positions(&mut b);
    let vp = viewport(N, N);
    let streams = [Some(VertexBinding {
        buffer: &vb,
        offset: 0,
    })];
    let strip = Topology::TriangleStrip;
    let drawn = || call(&p, &bl, &ds, &rs, &vl, &streams, &vp, strip, vertices(0, 4));
    let empty = PassDesc {
        colors: Default::default(),
        depth: None,
        empty: Some(EmptyPass {
            width: N,
            height: N,
            samples: 1,
        }),
        occlusion: None,
    };
    for _ in 0..2 {
        pass_of(&mut b, &empty, &[drawn()]);
        let usage = TextureUsage::RENDER | TextureUsage::COPY_SRC;
        let t = texture(&mut b, format, (N, N), 1, 1, usage);
        let v = view(&mut b, &t, format);
        let cleared = color_pass::<B>(&v, LoadOp::Clear([0; 4]));
        pass_of(&mut b, &cleared, &[drawn()]);
        let got = read_texture(&mut b, region(&t, 0, 0, 0, 0), extent(N, N, 1), 1);
        assert_eq!(got, [unorm8(0.25); (N * N) as usize]);
    }
    ok(&mut b);
}

/// A uniform block of no bytes is none: it is never what its buffer holds from there on, nor the block bound before it.
pub fn a_uniform_block_of_no_bytes_is_refused<B: Gpu>(b: B) {
    refuses_blocks(b, |_, _| [(0, 0)], false);
}

/// A uniform block that goes on past its buffer's end, or starts there or past it, is none: it is never what the block bound before it
/// holds.
pub fn a_uniform_block_past_its_buffers_end_is_refused<B: Gpu>(b: B) {
    let ranges = |align: u64, size| [(0, size + 16), (size, 16), (u64::MAX - align + 1, align)];
    refuses_blocks(b, ranges, false);
}

/// A uniform block at a place none is said to start at is what is there, where the device binds it all the same, or is refused: it is
/// never what the block bound before it holds.
pub fn a_uniform_block_at_no_place_for_one_is_itself_or_none<B: Gpu>(b: B) {
    let ranges = |align: u64, _| [(BLOCK.next_multiple_of(align) + align / 2, BLOCK)];
    refuses_blocks(b, ranges, true);
}

/// The bytes of the block [`refuses_blocks`] reads.
const BLOCK: u64 = 16;

/// A program that reads a uniform block reads the one bound, of a buffer whose first is of ones and whose others are of fifths; of each
/// of `ranges`, named by where blocks start and by the buffer's size, the set is refused, or the draw that reads it, by a device that is
/// then lost and asked no more. Where it `may` be bound it is of fifths.
fn refuses_blocks<B: Gpu, const N: usize>(
    mut b: B,
    ranges: impl Fn(u64, u64) -> [(u64, u64); N],
    may: bool,
) {
    const TEXT: &str = "
@group(0) @binding(0) var<uniform> held: vec4<f32>;
@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
    return vec4<f32>(f32(i & 1u) * 4.0 - 1.0, f32(i >> 1u) * 4.0 - 1.0, 0.5, 1.0);
}
@fragment fn fs() -> @location(0) vec4<f32> { return held; }";
    let align = u64::from(b.caps().limits.min_uniform_offset_alignment);
    let size = 4 * BLOCK.next_multiple_of(align);
    let desc = BufferDesc {
        size,
        usage: BufferUsage::UNIFORM | BufferUsage::COPY_DST,
        intent: MapIntent::Often,
    };
    let ub = b.create_buffer(&desc).expect("create_buffer");
    let words = size as usize / size_of::<f32>();
    let ones = BLOCK as usize / size_of::<f32>();
    let held: Vec<f32> = (0..words)
        .map(|n| if n < ones { 1.0 } else { 0.2 })
        .collect();
    b.write_buffer(&ub, 0, &floats(&held), WriteMode::Discard);
    let bound = |b: &mut B, (offset, size)| {
        b.create_binding_set(&[BindingEntry {
            binding: 0,
            stages: StageSet::FRAGMENT,
            resource: BindingResource::UniformBuffer(BufferRange {
                buffer: &ub,
                offset,
                size,
            }),
        }])
    };
    let layout = VertexLayoutDesc {
        streams: [None; MAX_VERTEX_STREAMS],
        attributes: [None; MAX_VERTEX_STREAMS],
    };
    let vl = b
        .create_vertex_layout(&layout)
        .expect("create_vertex_layout");
    let p = program(&mut b, TEXT, "vs", "fs");
    let bl = blend(&mut b, opaque());
    let ds = depth_test(&mut b, None, false);
    let rs = raster(&mut b, CullMode::None);
    let n = 2;
    let (t, v) = rgba8_target(&mut b, n);
    let vp = viewport(n, n);
    let draw = |b: &mut B, set: &B::BindingSet| {
        let mut bindings = [None; MAX_BINDING_SETS];
        bindings[0] = Some(set);
        let drawn = DrawCall {
            bindings,
            ..call(
                &p,
                &bl,
                &ds,
                &rs,
                &vl,
                &[],
                &vp,
                Topology::TriangleList,
                vertices(0, 3),
            )
        };
        pass_of(b, &pass_with::<B>(&v, None), &[drawn]);
    };
    let shown = |b: &mut B| read_texture(b, region(&t, 0, 0, 0, 0), extent(n, n, 1), 4);
    for (offset, texel) in [(BLOCK.next_multiple_of(align), 51), (0, 255)] {
        let whole = bound(&mut b, (offset, BLOCK)).expect("create_binding_set");
        draw(&mut b, &whole);
        assert_eq!(shown(&mut b), [texel; 16], "from {offset}");
    }
    ok(&mut b);
    for range in ranges(align, size) {
        match bound(&mut b, range) {
            Err(why) => assert!(matches!(why, GpuError::Invalid(_)), "{range:?}: {why:?}"),
            Ok(none) => {
                draw(&mut b, &none);
                // A device may see what it was asked only as the work is submitted, or tell of it later still.
                let done = b.submit();
                b.wait_fence(&done);
                match b.status() {
                    DeviceStatus::Ok if may => assert_eq!(shown(&mut b), [51; 16], "{range:?}"),
                    status => {
                        let lost = DeviceStatus::Lost(LossReason::Error);
                        return assert_eq!(status, lost, "{range:?}");
                    }
                }
            }
        }
    }
}

/// Draws through two viewports with two depth ranges in one pass, then through a third, and states both pictures.
pub fn each_draw_takes_its_own_viewport_and_depth_range<B: Gpu>(mut b: B) {
    // Each draw takes its own viewport and depth range: the full quad at depth 0.5, writing its window depth
    // into red, through the top left quarter with depths 0 to 0.4 writes 0.2 there, then through the bottom
    // right quarter with depths 0.6 to 1 writes 0.8 there, in one pass.

    // The next pass draws through the bottom right quarter with depths 0 to 0.4: 0.2 there alone. Window
    // depth is the range's minimum plus the depth times its width (WebGPU's viewport transform).
    let n: u32 = 4;
    let (t, v) = rgba8_target(&mut b, n);
    let vb = vertex_buffer(&mut b, &column_quads(n, &[(0, n, 0.5, false)]));
    let p = program(&mut b, VALUED, "vs", "depth");
    let bl = blend(&mut b, opaque());
    let ds = depth_test(&mut b, None, false);
    let rs = raster(&mut b, CullMode::None);
    let vl = positions_and_values(&mut b);
    let streams = [Some(VertexBinding {
        buffer: &vb,
        offset: 0,
    })];
    let quarter = |at: f32, depths: [f32; 2]| {
        [Viewport {
            x: at.to_bits(),
            y: at.to_bits(),
            width: 2.0f32.to_bits(),
            height: 2.0f32.to_bits(),
            min_depth: depths[0].to_bits(),
            max_depth: depths[1].to_bits(),
        }]
    };
    let (near, far) = ([0.0, 0.4], [0.6, 1.0]);
    let window = |depths: [f32; 2]| depths[0] + 0.5 * (depths[1] - depths[0]);
    let top_left = quarter(0.0, near);
    let bottom_right = quarter(2.0, far);
    let bottom_right_near = quarter(2.0, near);
    let draw = |vp| {
        call(
            &p,
            &bl,
            &ds,
            &rs,
            &vl,
            &streams,
            vp,
            Topology::TriangleStrip,
            vertices(0, 4),
        )
    };
    let red = |v: f32| [unorm8(v), 0, 0, 255];
    let pass = pass_with::<B>(&v, None);
    pass_of(&mut b, &pass, &[draw(&top_left), draw(&bottom_right)]);
    let got = read_texture(&mut b, region(&t, 0, 0, 0, 0), extent(n, n, 1), 4);
    let want = picture(n, |x, y| match (x < 2, y < 2) {
        (true, true) => red(window(near)),
        (false, false) => red(window(far)),
        _ => [0; 4],
    });
    assert_close(&got, &want, 1, 4, n as usize);
    pass_of(&mut b, &pass, &[draw(&bottom_right_near)]);
    let got = read_texture(&mut b, region(&t, 0, 0, 0, 0), extent(n, n, 1), 4);
    let want = picture(n, |x, y| {
        if x >= 2 && y >= 2 {
            red(window(near))
        } else {
            [0; 4]
        }
    });
    assert_close(&got, &want, 1, 4, n as usize);
    ok(&mut b);
}

/// Blends two draws of one pass with two blend constants, then one draw with the first, and states both pictures.
pub fn each_draw_blends_with_its_own_constant<B: Gpu>(mut b: B) {
    // Each draw blends with its own constant: white weighed by the constant (source factor the constant,
    // destination zero) is the constant, 0.2, 0.4, 0.6, 0.8 over the left half and 0.8, 0.6, 0.4, 0.2 over
    // the right, in one pass; the next pass draws the whole target with the first.
    let n: u32 = 4;
    let (t, v) = rgba8_target(&mut b, n);
    let quads = column_quads(
        n,
        &[
            (0, n / 2, 1.0, false),
            (n / 2, n, 1.0, false),
            (0, n, 1.0, false),
        ],
    );
    let vb = vertex_buffer(&mut b, &quads);
    let p = program(&mut b, VALUED, "half", "grey");
    let weighed = BlendComponent {
        src: BlendFactor::Constant,
        dst: BlendFactor::Zero,
        op: BlendOp::Add,
    };
    let bl = blend(
        &mut b,
        RenderTargetBlend {
            blend: Some((weighed, weighed)),
            writes: ColorWrites::all(),
        },
    );
    let ds = depth_test(&mut b, None, false);
    let rs = raster(&mut b, CullMode::None);
    let vl = positions_and_values(&mut b);
    let vp = viewport(n, n);
    let streams = [Some(VertexBinding {
        buffer: &vb,
        offset: 0,
    })];
    let (first, second) = ([0.2f32, 0.4, 0.6, 0.8], [0.8f32, 0.6, 0.4, 0.2]);
    let draw = |quad: u32, constant: [f32; 4]| DrawCall {
        blend_constant: f32_bits(constant),
        ..call(
            &p,
            &bl,
            &ds,
            &rs,
            &vl,
            &streams,
            &vp,
            Topology::TriangleStrip,
            vertices(4 * quad, 4),
        )
    };
    let bytes = |c: [f32; 4]| c.map(unorm8);
    let pass = pass_with::<B>(&v, None);
    pass_of(&mut b, &pass, &[draw(0, first), draw(1, second)]);
    let got = read_texture(&mut b, region(&t, 0, 0, 0, 0), extent(n, n, 1), 4);
    let want = picture(n, |x, _| bytes(if x < n / 2 { first } else { second }));
    assert_close(&got, &want, 1, 4, n as usize);
    pass_of(&mut b, &pass, &[draw(2, first)]);
    let got = read_texture(&mut b, region(&t, 0, 0, 0, 0), extent(n, n, 1), 4);
    assert_close(&got, &picture(n, |_, _| bytes(first)), 1, 4, n as usize);
    ok(&mut b);
}

/// Tests the stencil of two draws in one pass against two references, over two stencil values, and states both pictures.
pub fn each_draw_tests_the_stencil_against_its_own_reference<B: Gpu>(mut b: B) {
    // Each draw tests the stencil against its own reference. With the stencil cleared to 5 and a test for
    // equal, a draw over the left half with reference 5 lands and one over the right half with reference 6
    // does not, in one pass; with the stencil cleared to 6, the next pass's same two draws land on the right
    // half alone.
    let n: u32 = 4;
    let (t, v) = rgba8_target(&mut b, n);
    let sv = depth_stencil_target(&mut b, Format::Depth24PlusStencil8, n);
    let quads = column_quads(n, &[(0, n / 2, 0.4, false), (n / 2, n, 0.4, false)]);
    let vb = vertex_buffer(&mut b, &quads);
    let p = program(&mut b, VALUED, "half", "red");
    let bl = blend(&mut b, opaque());
    let equal = StencilFace {
        compare: CompareFn::Equal,
        fail: StencilOp::Keep,
        depth_fail: StencilOp::Keep,
        pass: StencilOp::Keep,
    };
    let ds = b
        .create_depth_stencil(&DepthStencilDesc {
            depth_compare: None,
            depth_write: false,
            stencil: Some((equal, equal)),
            stencil_read_mask: [0xff; 2],
            stencil_write_mask: [0xff; 2],
            depth_bounds: None,
        })
        .expect("create_depth_stencil");
    let rs = raster(&mut b, CullMode::None);
    let vl = positions_and_values(&mut b);
    let vp = viewport(n, n);
    let streams = [Some(VertexBinding {
        buffer: &vb,
        offset: 0,
    })];
    let draw = |quad: u32, reference: u8| DrawCall {
        stencil_reference: [reference; 2],
        ..call(
            &p,
            &bl,
            &ds,
            &rs,
            &vl,
            &streams,
            &vp,
            Topology::TriangleStrip,
            vertices(4 * quad, 4),
        )
    };
    let red = [unorm8(0.4), 0, 0, 255];
    for (cleared, lands_left) in [(5, true), (6, false)] {
        pass_of(
            &mut b,
            &pass_with::<B>(&v, Some((&sv, 1.0, Some(cleared)))),
            &[draw(0, 5), draw(1, 6)],
        );
        let got = read_texture(&mut b, region(&t, 0, 0, 0, 0), extent(n, n, 1), 4);
        let want = picture(n, |x, _| {
            if (x < n / 2) == lands_left {
                red
            } else {
                [0; 4]
            }
        });
        assert_close(&got, &want, 0, 4, n as usize);
    }
    ok(&mut b);
}

/// Eight rectangles, each differing from the one before in one of x, y, width and height, then back.
///
/// Each is (x, y, width, height) in texels of an 8 by 8 target from its top left.
fn one_field_rects() -> [[u32; 4]; 8] {
    [
        [1, 1, 4, 4],
        [2, 1, 4, 4],
        [2, 2, 4, 4],
        [2, 2, 3, 4],
        [2, 2, 3, 3],
        [2, 2, 3, 4],
        [2, 2, 4, 4],
        [2, 1, 4, 4],
    ]
}

/// The picture of eight draws adding red 1, 2, 4 and on to 128 (in 255ths), draw `i` over `rects[i]`.
///
/// A texel's red is the sum of the draws covering it, so it names each one; alpha is 255 where any
/// draw covers it and 0 elsewhere.
fn summed_rects(n: u32, rects: &[[u32; 4]; 8]) -> Vec<u8> {
    picture(n, |x, y| {
        let covered =
            |r: &[u32; 4]| (r[0]..r[0] + r[2]).contains(&x) && (r[1]..r[1] + r[3]).contains(&y);
        let red = rects
            .iter()
            .enumerate()
            .filter(|(_, r)| covered(r))
            .map(|(i, _)| 1u8 << i)
            .fold(0, |sum, bit| sum | bit);
        if red == 0 { [0; 4] } else { [red, 0, 0, 255] }
    })
}

/// Draws eight quads adding red, each through a scissor or viewport differing from the one before in one field.
///
/// `scissored` gives each draw its scissor from [`one_field_rects`] (with the full viewport), else
/// its viewport. The quad covers its whole viewport, so either way draw `i` covers rectangle `i`.
fn draws_through_one_field_rects<B: Gpu>(mut b: B, scissored: bool) {
    let n: u32 = 8;
    let (t, v) = rgba8_target(&mut b, n);
    let weights: Vec<_> = (0..8)
        .map(|i| (0, n, (1u32 << i) as f32 / 255.0, false))
        .collect();
    let vb = vertex_buffer(&mut b, &column_quads(n, &weights));
    let p = program(&mut b, VALUED, "half", "red");
    let add = BlendComponent {
        src: BlendFactor::One,
        dst: BlendFactor::One,
        op: BlendOp::Add,
    };
    let bl = blend(
        &mut b,
        RenderTargetBlend {
            blend: Some((add, add)),
            writes: ColorWrites::all(),
        },
    );
    let ds = depth_test(&mut b, None, false);
    let rs = b
        .create_raster(&RasterDesc {
            scissor: scissored,
            ..raster_desc(any_provoking(&b))
        })
        .expect("create_raster");
    let vl = positions_and_values(&mut b);
    let full = viewport(n, n);
    let streams = [Some(VertexBinding {
        buffer: &vb,
        offset: 0,
    })];
    let rects = one_field_rects();
    assert!(
        rects
            .windows(2)
            .all(|w| (0..4).filter(|&k| w[0][k] != w[1][k]).count() == 1),
        "each rectangle one field from the one before"
    );
    let scissors = rects.map(|r| {
        [ScissorRect {
            x: r[0],
            y: r[1],
            width: r[2],
            height: r[3],
        }]
    });
    let viewports = rects.map(|r| {
        [Viewport {
            x: (r[0] as f32).to_bits(),
            y: (r[1] as f32).to_bits(),
            width: (r[2] as f32).to_bits(),
            height: (r[3] as f32).to_bits(),
            min_depth: 0.0f32.to_bits(),
            max_depth: 1.0f32.to_bits(),
        }]
    });
    let calls: Vec<_> = (0..8)
        .map(|i| DrawCall {
            scissors: if scissored { &scissors[i][..] } else { &[] },
            ..call(
                &p,
                &bl,
                &ds,
                &rs,
                &vl,
                &streams,
                if scissored { &full } else { &viewports[i] },
                Topology::TriangleStrip,
                vertices(4 * i as u32, 4),
            )
        })
        .collect();
    pass_of(&mut b, &pass_with::<B>(&v, None), &calls);
    let got = read_texture(&mut b, region(&t, 0, 0, 0, 0), extent(n, n, 1), 4);
    assert_close(&got, &summed_rects(n, &rects), 0, 4, n as usize);
    ok(&mut b);
}

/// Draws through eight scissors that each change one field of the one before, and states the picture.
pub fn each_draw_takes_each_field_of_its_own_scissor<B: Gpu>(b: B) {
    // WebGPU's scissor bounds each draw to its own rectangle: eight draws of the whole target adding
    // red 1, 2, 4 and on, through scissors that change x, y, width and height in turn and then back,
    // leave in each texel the sum of the draws whose scissor holds it.
    draws_through_one_field_rects(b, true);
}

/// Draws through eight viewports that each change one field of the one before, and states the picture.
pub fn each_draw_takes_each_field_of_its_own_viewport<B: Gpu>(b: B) {
    // WebGPU's viewport maps the quad over the whole of clip space onto its own rectangle: eight draws
    // adding red 1, 2, 4 and on, through viewports that change x, y, width and height in turn and then
    // back, leave in each texel the sum of the draws whose viewport holds it.
    draws_through_one_field_rects(b, false);
}

/// Draws through depth ranges that each change near or far alone, and states the depth each wrote.
pub fn each_draw_takes_each_end_of_its_own_depth_range<B: Gpu>(mut b: B) {
    // Five draws of a quad at depth 0.5 over the whole target, each through the same rectangle of viewport
    // and the scissor of its own column, write their window depth into red: near plus 0.5 times far minus
    // near (WebGPU's viewport transform).

    // The ranges change near, then far, then near and far back: (0.2, 0.6), (0.4, 0.6), (0.4, 0.8),
    // (0.2, 0.8), (0.2, 0.6) write 0.4, 0.5, 0.6, 0.5 and 0.4.
    let n: u32 = 8;
    let ranges: [[f32; 2]; 5] = [[0.2, 0.6], [0.4, 0.6], [0.4, 0.8], [0.2, 0.8], [0.2, 0.6]];
    let (t, v) = rgba8_target(&mut b, n);
    let vb = vertex_buffer(&mut b, &column_quads(n, &[(0, n, 0.5, false)]));
    let p = program(&mut b, VALUED, "half", "depth");
    let bl = blend(&mut b, opaque());
    let ds = depth_test(&mut b, None, false);
    let rs = b
        .create_raster(&RasterDesc {
            scissor: true,
            ..raster_desc(any_provoking(&b))
        })
        .expect("create_raster");
    let vl = positions_and_values(&mut b);
    let streams = [Some(VertexBinding {
        buffer: &vb,
        offset: 0,
    })];
    let viewports = ranges.map(|r| {
        [Viewport {
            min_depth: r[0].to_bits(),
            max_depth: r[1].to_bits(),
            ..viewport(n, n)[0]
        }]
    });
    let scissors = core::array::from_fn::<_, 5, _>(|i| {
        [ScissorRect {
            x: i as u32,
            y: 0,
            width: 1,
            height: n,
        }]
    });
    let calls: Vec<_> = viewports
        .iter()
        .zip(&scissors)
        .map(|(vp, sc)| DrawCall {
            scissors: sc,
            ..call(
                &p,
                &bl,
                &ds,
                &rs,
                &vl,
                &streams,
                vp,
                Topology::TriangleStrip,
                vertices(0, 4),
            )
        })
        .collect();
    pass_of(&mut b, &pass_with::<B>(&v, None), &calls);
    let got = read_texture(&mut b, region(&t, 0, 0, 0, 0), extent(n, n, 1), 4);
    let want = picture(n, |x, _| match ranges.get(x as usize) {
        Some(r) => [unorm8(r[0] + 0.5 * (r[1] - r[0])), 0, 0, 255],
        None => [0; 4],
    });
    assert_close(&got, &want, 1, 4, n as usize);
    ok(&mut b);
}

/// Blends five draws with constants that each change one channel of the one before, and states the picture.
pub fn each_draw_blends_with_each_channel_of_its_own_constant<B: Gpu>(mut b: B) {
    // White weighed by the constant (source factor the constant, destination zero) is the constant. Five
    // draws, each over its own column, take constants that change red, green, blue and alpha in turn:
    // each column holds its draw's constant.
    let n: u32 = 8;
    let constants: [[f32; 4]; 5] = [
        [0.2, 0.4, 0.6, 0.8],
        [0.6, 0.4, 0.6, 0.8],
        [0.6, 0.2, 0.6, 0.8],
        [0.6, 0.2, 0.4, 0.8],
        [0.6, 0.2, 0.4, 0.2],
    ];
    let (t, v) = rgba8_target(&mut b, n);
    let quads: Vec<_> = (0..5).map(|i| (i, i + 1, 1.0, false)).collect();
    let vb = vertex_buffer(&mut b, &column_quads(n, &quads));
    let p = program(&mut b, VALUED, "half", "grey");
    let weighed = BlendComponent {
        src: BlendFactor::Constant,
        dst: BlendFactor::Zero,
        op: BlendOp::Add,
    };
    let bl = blend(
        &mut b,
        RenderTargetBlend {
            blend: Some((weighed, weighed)),
            writes: ColorWrites::all(),
        },
    );
    let ds = depth_test(&mut b, None, false);
    let rs = raster(&mut b, CullMode::None);
    let vl = positions_and_values(&mut b);
    let vp = viewport(n, n);
    let streams = [Some(VertexBinding {
        buffer: &vb,
        offset: 0,
    })];
    let calls: Vec<_> = constants
        .iter()
        .enumerate()
        .map(|(i, c)| DrawCall {
            blend_constant: f32_bits(*c),
            ..call(
                &p,
                &bl,
                &ds,
                &rs,
                &vl,
                &streams,
                &vp,
                Topology::TriangleStrip,
                vertices(4 * i as u32, 4),
            )
        })
        .collect();
    pass_of(&mut b, &pass_with::<B>(&v, None), &calls);
    let got = read_texture(&mut b, region(&t, 0, 0, 0, 0), extent(n, n, 1), 4);
    let want = picture(n, |x, _| match constants.get(x as usize) {
        Some(c) => c.map(unorm8),
        None => [0; 4],
    });
    assert_close(&got, &want, 1, 4, n as usize);
    ok(&mut b);
}

/// The stencil value WebGPU leaves after a fragment of `face` with `reference` meets `held`.
///
/// The read and write masks are 0xff; `depth_passes` says whether the depth test passed. It models the
/// compares and operations its test draws with alone.
fn stencil_after(face: &StencilFace, reference: u8, held: u8, depth_passes: bool) -> u8 {
    let passes = match face.compare {
        CompareFn::Never => false,
        CompareFn::Always => true,
        other => panic!("{other:?} is not modelled here"),
    };
    let op = match (passes, depth_passes) {
        (false, _) => face.fail,
        (true, false) => face.depth_fail,
        (true, true) => face.pass,
    };
    match op {
        StencilOp::Keep => held,
        StencilOp::Zero => 0,
        StencilOp::Replace => reference,
        StencilOp::IncrementClamp => held.saturating_add(1),
        StencilOp::Invert => !held,
        other => panic!("{other:?} is not modelled here"),
    }
}

/// Draws with stencil blocks that each change one field of one face, and states each column's stencil.
pub fn each_draw_takes_each_field_of_each_face_of_its_own_stencil_block<B: Gpu>(mut b: B) {
    // Eleven draws, each over its own column of a target whose stencil is cleared to 0x10 and depth to
    // 0.5, with reference 0x20 and a depth test of less that writes no depth.

    // Each block changes one field of one face of the block before: the back face's pass, compare, fail,
    // compare and depth-fail operations, drawn by quads showing their back, then the front's, drawn by
    // quads showing their front.

    // A quad at depth 0.25 passes the depth test, one at 0.75 fails it. The stencil each leaves follows
    // WebGPU's rules (`stencil_after`); draws testing for equality with it then write each column red.
    let n: u32 = 12;
    needs(&b, Format::Depth24PlusStencil8, FormatUse::DEPTH_STENCIL);
    use CompareFn::{Always, Equal, Never};
    use StencilOp::{IncrementClamp, Invert, Keep, Replace, Zero};
    let face = |compare, fail, depth_fail, pass| StencilFace {
        compare,
        fail,
        depth_fail,
        pass,
    };
    let f0 = face(Always, Keep, Keep, Replace);
    let f1 = face(Always, Keep, Keep, IncrementClamp);
    let f2 = face(Never, Keep, Keep, IncrementClamp);
    let f3 = face(Never, Zero, Keep, IncrementClamp);
    let f4 = face(Always, Zero, Keep, IncrementClamp);
    let f5 = face(Always, Zero, Invert, IncrementClamp);
    // (front, back, shows its front, depth passes)
    let steps = [
        (f0, f0, false, true),
        (f0, f1, false, true),
        (f0, f2, false, true),
        (f0, f3, false, true),
        (f0, f4, false, false),
        (f0, f5, false, false),
        (f1, f5, true, true),
        (f2, f5, true, true),
        (f3, f5, true, true),
        (f4, f5, true, false),
        (f5, f5, true, false),
    ];
    let reference: u8 = 0x20;
    let cleared: u8 = 0x10;
    let (t, v) = rgba8_target(&mut b, n);
    let sv = depth_stencil_target(&mut b, Format::Depth24PlusStencil8, n);
    let mut quads: Vec<_> = steps
        .iter()
        .enumerate()
        .map(|(i, &(_, _, shows_front, depth_passes))| {
            let i = i as u32;
            (
                i,
                i + 1,
                if depth_passes { 0.25 } else { 0.75 },
                shows_front,
            )
        })
        .collect();
    quads.extend((0..steps.len() as u32).map(|i| (i, i + 1, 1.0, true)));
    let vb = vertex_buffer(&mut b, &column_quads(n, &quads));
    let writer = program(&mut b, VALUED, "vs", "red");
    let probe = program(&mut b, VALUED, "half", "red");
    let unwritten = blend(
        &mut b,
        RenderTargetBlend {
            blend: None,
            writes: ColorWrites::empty(),
        },
    );
    let bl = blend(&mut b, opaque());
    let block = |b: &mut B, depth, front, back| {
        b.create_depth_stencil(&DepthStencilDesc {
            depth_compare: depth,
            depth_write: false,
            stencil: Some((front, back)),
            stencil_read_mask: [0xff; 2],
            stencil_write_mask: [0xff; 2],
            depth_bounds: None,
        })
        .expect("create_depth_stencil")
    };
    let blocks: Vec<_> = steps
        .iter()
        .map(|&(front, back, ..)| block(&mut b, Some(CompareFn::Less), front, back))
        .collect();
    let equal = face(Equal, Keep, Keep, Keep);
    let equal = block(&mut b, None, equal, equal);
    let rs = raster(&mut b, CullMode::None);
    let vl = positions_and_values(&mut b);
    let vp = viewport(n, n);
    let streams = [Some(VertexBinding {
        buffer: &vb,
        offset: 0,
    })];
    let held: Vec<u8> = steps
        .iter()
        .map(|&(front, back, shows_front, depth_passes)| {
            let f = if shows_front { front } else { back };
            stencil_after(&f, reference, cleared, depth_passes)
        })
        .collect();
    let mut calls = Vec::new();
    for (i, ds) in blocks.iter().enumerate() {
        calls.push(DrawCall {
            stencil_reference: [reference; 2],
            ..call(
                &writer,
                &unwritten,
                ds,
                &rs,
                &vl,
                &streams,
                &vp,
                Topology::TriangleStrip,
                vertices(4 * i as u32, 4),
            )
        });
    }
    for (i, value) in held.iter().enumerate() {
        calls.push(DrawCall {
            stencil_reference: [*value; 2],
            ..call(
                &probe,
                &bl,
                &equal,
                &rs,
                &vl,
                &streams,
                &vp,
                Topology::TriangleStrip,
                vertices(4 * (steps.len() + i) as u32, 4),
            )
        });
    }
    pass_of(
        &mut b,
        &pass_with::<B>(&v, Some((&sv, 0.5, Some(cleared)))),
        &calls,
    );
    let got = read_texture(&mut b, region(&t, 0, 0, 0, 0), extent(n, n, 1), 4);
    let want = picture(n, |x, _| {
        if (x as usize) < steps.len() {
            [255, 0, 0, 255]
        } else {
            [0; 4]
        }
    });
    assert_eq!(
        held,
        [
            0x20, 0x11, 0x10, 0x00, 0x10, 0xef, 0x11, 0x10, 0x00, 0x10, 0xef
        ],
        "the model's stencils"
    );
    assert_close(&got, &want, 0, 4, n as usize);
    ok(&mut b);
}

/// After a write of stencil texels, and after that write read back, a draw takes every field of its own
/// stencil state: whatever state the back end's own work for the write or the read left behind.
pub fn a_draw_after_stencil_texels_are_written_or_read_takes_its_own_stencil_state<B: Gpu>(
    mut b: B,
) {
    // Each case writes the stencil (0x00 or 0x81) of a 2 by 2 target, reads it back or not, then draws a
    // quad over it with one compare (always or equal), reference (0x00, 0x80 or 0xff) and read mask (0x80
    // or 0xff), replacing the stencil where the test passes, through write mask 0xff. So each case's draw
    // differs from others in one field. WebGPU's rule: the test passes where the reference and the
    // stencil agree through the read mask; then the pixel is red and the stencil the reference, else
    // the pixel stays clear and the stencil as written.
    let n: u32 = 2;
    let texels = (n * n) as usize;
    let wanted = FormatUse::DEPTH_STENCIL | FormatUse::COPY_OUT;
    let format = [Format::Stencil8, Format::Depth24PlusStencil8]
        .into_iter()
        .find(|f| b.caps().formats.uses[*f as usize].contains(wanted))
        .expect("a stencil format drawn into and copied out, which every back end has");
    let usage = TextureUsage::RENDER | TextureUsage::COPY_SRC | TextureUsage::COPY_DST;
    let st = texture(&mut b, format, (n, n), 1, 1, usage);
    let sv = view(&mut b, &st, format);
    let stencil = || TextureRegion {
        stencil: true,
        ..region(&st, 0, 0, 0, 0)
    };
    let (t, v) = rgba8_target(&mut b, n);
    let vb = vertex_buffer(&mut b, &column_quads(n, &[(0, n, 1.0, false)]));
    let p = program(&mut b, VALUED, "half", "red");
    let bl = blend(&mut b, opaque());
    let rs = raster(&mut b, CullMode::None);
    let vl = positions_and_values(&mut b);
    let vp = viewport(n, n);
    let streams = [Some(VertexBinding {
        buffer: &vb,
        offset: 0,
    })];
    let mut cases = 0;
    for read_first in [false, true] {
        for compare in [CompareFn::Always, CompareFn::Equal] {
            for reference in [0x00u8, 0x80, 0xff] {
                for read_mask in [0x80u8, 0xff] {
                    for held in [0x00u8, 0x81] {
                        let what = format!(
                            "{format:?} written {held:#x}, read first {read_first}: {compare:?}, \
                             reference {reference:#x}, read mask {read_mask:#x}"
                        );
                        b.write_texture(
                            &stencil(),
                            extent(n, n, 1),
                            &vec![held; texels],
                            n,
                            n,
                            WriteMode::Ordered,
                        );
                        if read_first {
                            assert_eq!(
                                read_texture(&mut b, stencil(), extent(n, n, 1), 1),
                                vec![held; texels],
                                "{what}: the stencil read back"
                            );
                        }
                        let face = StencilFace {
                            compare,
                            fail: StencilOp::Keep,
                            depth_fail: StencilOp::Keep,
                            pass: StencilOp::Replace,
                        };
                        let ds = b
                            .create_depth_stencil(&DepthStencilDesc {
                                depth_compare: None,
                                depth_write: false,
                                stencil: Some((face, face)),
                                stencil_read_mask: [read_mask; 2],
                                stencil_write_mask: [0xff; 2],
                                depth_bounds: None,
                            })
                            .expect("create_depth_stencil");
                        let mut pass = color_pass::<B>(&v, LoadOp::Clear([0; 4]));
                        pass.depth = Some(DepthAttachment {
                            view: &sv,
                            depth: (format == Format::Depth24PlusStencil8).then_some(AspectOps {
                                load: LoadOp::Clear(1.0f32.to_bits()),
                                store: StoreOp::Discard,
                                read_only: false,
                            }),
                            stencil: Some(AspectOps {
                                load: LoadOp::Load,
                                store: StoreOp::Store,
                                read_only: false,
                            }),
                        });
                        pass_of(
                            &mut b,
                            &pass,
                            &[DrawCall {
                                stencil_reference: [reference; 2],
                                ..call(
                                    &p,
                                    &bl,
                                    &ds,
                                    &rs,
                                    &vl,
                                    &streams,
                                    &vp,
                                    Topology::TriangleStrip,
                                    vertices(0, 4),
                                )
                            }],
                        );
                        let passes = match compare {
                            CompareFn::Always => true,
                            _ => reference & read_mask == held & read_mask,
                        };
                        let (colour, after) = if passes {
                            ([255, 0, 0, 255], reference)
                        } else {
                            ([0; 4], held)
                        };
                        assert_eq!(
                            read_texture(&mut b, region(&t, 0, 0, 0, 0), extent(n, n, 1), 4),
                            picture(n, |_, _| colour),
                            "{what}: the picture"
                        );
                        assert_eq!(
                            read_texture(&mut b, stencil(), extent(n, n, 1), 1),
                            vec![after; texels],
                            "{what}: the stencil drawn"
                        );
                        cases += 1;
                    }
                }
            }
        }
    }
    assert_eq!(cases, 48);
    ok(&mut b);
}

/// Draws with depth and stencil blocks that each change one value of the block before, and states the picture twice.
pub fn each_draw_takes_its_own_depth_and_stencil_block<B: Gpu>(mut b: B) {
    // Each draw takes its own depth and stencil block, each changing one value of the one before: depth
    // cleared to 0.5 and stencil to 15, each draw into its own column (or one again) at the depth of its red
    // value. Twice, in two passes: the second starts from the first's last block.

    // WebGPU's rules give each column: a test of greater, then less, then none; a depth written by always
    // (0.2) and then passed by greater (0.4); stencil 15 equal then incremented, not-equal failing, then the
    // test off; stencil replaced by 7 then found by equal; written through mask 0x0f (so 0x05) then found;

    // written through 0xff (0x35) then found; read through mask 0x0f, then 0xff.
    let n: u32 = 12;
    let (t, v) = rgba8_target(&mut b, n);
    let sv = depth_stencil_target(&mut b, Format::Depth24PlusStencil8, n);
    let p = program(&mut b, VALUED, "vs", "red");
    let bl = blend(&mut b, opaque());
    let rs = raster(&mut b, CullMode::None);
    let vl = positions_and_values(&mut b);
    let vp = viewport(n, n);
    use CompareFn::{Always, Equal, Greater, Less, NotEqual};
    use StencilOp::{IncrementClamp, Keep, Replace};
    // A depth block: (compare, write).
    let depth = |b: &mut B, compare, write| depth_test(b, compare, write);
    // A stencil block with no depth test: (compare, pass operation, read mask, write mask).
    let stencil = |b: &mut B, compare, pass, read: u8, write: u8| {
        let face = StencilFace {
            compare,
            fail: Keep,
            depth_fail: Keep,
            pass,
        };
        b.create_depth_stencil(&DepthStencilDesc {
            depth_compare: None,
            depth_write: false,
            stencil: Some((face, face)),
            stencil_read_mask: [read; 2],
            stencil_write_mask: [write; 2],
            depth_bounds: None,
        })
        .expect("create_depth_stencil")
    };
    let blocks = [
        depth(&mut b, Some(Greater), false),
        depth(&mut b, Some(Less), false),
        depth(&mut b, None, false),
        depth(&mut b, Some(Always), true),
        depth(&mut b, Some(Greater), false),
        stencil(&mut b, Equal, IncrementClamp, 0xff, 0xff),
        stencil(&mut b, NotEqual, Keep, 0xff, 0xff),
        stencil(&mut b, Always, Replace, 0xff, 0xff),
        stencil(&mut b, Equal, Keep, 0xff, 0xff),
        stencil(&mut b, Always, Replace, 0xff, 0x0f),
        stencil(&mut b, Equal, Keep, 0xff, 0x0f),
        stencil(&mut b, Equal, Keep, 0x0f, 0xff),
    ];
    // (block, reference, column, value)
    let draws: [(usize, u8, u32, f32); 16] = [
        (0, 0, 0, 0.8),
        (1, 0, 1, 0.8),
        (2, 0, 2, 0.8),
        (3, 0, 3, 0.2),
        (4, 0, 3, 0.4),
        (5, 15, 4, 0.2),
        (6, 15, 5, 0.2),
        (2, 0, 6, 0.2),
        (7, 7, 7, 0.2),
        (8, 7, 7, 0.6),
        (9, 0x35, 8, 0.2),
        (10, 5, 8, 0.6),
        (7, 0x35, 9, 0.2),
        (8, 0x35, 9, 0.6),
        (11, 0x1f, 10, 0.6),
        (8, 0x1f, 11, 0.6),
    ];
    let quads: Vec<_> = draws
        .iter()
        .map(|&(_, _, c, v)| (c, c + 1, v, false))
        .collect();
    let vb = vertex_buffer(&mut b, &column_quads(n, &quads));
    let streams = [Some(VertexBinding {
        buffer: &vb,
        offset: 0,
    })];
    let calls: Vec<_> = draws
        .iter()
        .enumerate()
        .map(|(i, &(block, reference, ..))| DrawCall {
            stencil_reference: [reference; 2],
            ..call(
                &p,
                &bl,
                &blocks[block],
                &rs,
                &vl,
                &streams,
                &vp,
                Topology::TriangleStrip,
                vertices(4 * i as u32, 4),
            )
        })
        .collect();
    let columns = [0.8, 0.0, 0.8, 0.4, 0.2, 0.0, 0.2, 0.6, 0.6, 0.6, 0.6, 0.0];
    let want = picture(n, |x, _| {
        let v = columns[x as usize];
        if v == 0.0 {
            [0; 4]
        } else {
            [unorm8(v), 0, 0, 255]
        }
    });
    for _ in 0..2 {
        pass_of(
            &mut b,
            &pass_with::<B>(&v, Some((&sv, 0.5, Some(15)))),
            &calls,
        );
        let got = read_texture(&mut b, region(&t, 0, 0, 0, 0), extent(n, n, 1), 4);
        assert_close(&got, &want, 1, 4, n as usize);
    }
    ok(&mut b);
}

/// Draws with blend blocks that each change one value of the block before, and states the picture twice.
pub fn each_draw_takes_its_own_blend_block<B: Gpu>(mut b: B) {
    // Each draw takes its own blend block, each changing one value of the one before, over a target cleared
    // to 0.6 in every channel, every channel of the draw 0.2 unless named (WebGPU's blend equations): add one
    // and one (0.8); reverse subtract (0.6 - 0.2 = 0.4); add one and zero (0.2);

    // add one and one, then blending off with 0.4 over it (0.4); writing red alone (0.2, 0.6, 0.6, 0.6); then
    // green and alpha alone (0.6, 0.2, 0.6, 0.2).

    // Twice, in two passes. Where the back end blends each target its own way, again into two targets, the
    // second written by none of the blocks, so it stays as cleared.
    let n: u32 = 6;
    const TWO: &str = "
struct Out { @builtin(position) pos: vec4<f32>, @location(0) @interpolate(flat) v: f32 }
struct Two { @location(0) a: vec4<f32>, @location(1) b: vec4<f32> }
@vertex fn half(@location(0) p: vec2<f32>, @location(1) v: f32) -> Out {
    return Out(vec4<f32>(p, 0.5, 1.0), v);
}
@fragment fn grey(i: Out) -> Two {
    return Two(vec4<f32>(i.v), vec4<f32>(i.v));
}
";
    let (t, v) = rgba8_target(&mut b, n);
    let (t1, v1) = rgba8_target(&mut b, n);
    let independent = b.caps().features.contains(Features::INDEPENDENT_BLEND);
    let one = program(&mut b, VALUED, "half", "grey");
    let two = program(&mut b, TWO, "half", "grey");
    let ds = depth_test(&mut b, None, false);
    let rs = raster(&mut b, CullMode::None);
    let vl = positions_and_values(&mut b);
    let vp = viewport(n, n);
    use BlendFactor::{One, Zero};
    // Target 0's blend; with `apart`, every other target writes nothing.
    let block = |b: &mut B, first: RenderTargetBlend, apart: bool| {
        let mut targets = [first; MAX_COLOR_TARGETS];
        if apart {
            targets[1..].fill(RenderTargetBlend {
                blend: None,
                writes: ColorWrites::empty(),
            });
        }
        b.create_blend(&BlendDesc {
            targets,
            same_for_all: !apart,
            alpha_to_coverage: false,
            logic_op: None,
        })
        .expect("create_blend")
    };
    let on = |op, src, dst| {
        let c = BlendComponent { src, dst, op };
        RenderTargetBlend {
            blend: Some((c, c)),
            writes: ColorWrites::all(),
        }
    };
    let writes = |writes| RenderTargetBlend {
        blend: None,
        writes,
    };
    let firsts = [
        on(BlendOp::Add, One, One),
        on(BlendOp::ReverseSubtract, One, One),
        on(BlendOp::Add, One, Zero),
        writes(ColorWrites::all()),
        writes(ColorWrites::R),
        writes(ColorWrites::G | ColorWrites::A),
    ];
    // (block, column, value)
    let draws: [(usize, u32, f32); 7] = [
        (0, 0, 0.2),
        (1, 1, 0.2),
        (2, 2, 0.2),
        (0, 3, 0.2),
        (3, 3, 0.4),
        (4, 4, 0.2),
        (5, 5, 0.2),
    ];
    let quads: Vec<_> = draws
        .iter()
        .map(|&(_, c, v)| (c, c + 1, v, false))
        .collect();
    let vb = vertex_buffer(&mut b, &column_quads(n, &quads));
    let streams = [Some(VertexBinding {
        buffer: &vb,
        offset: 0,
    })];
    let columns: [[f32; 4]; 6] = [
        [0.8; 4],
        [0.4; 4],
        [0.2; 4],
        [0.4; 4],
        [0.2, 0.6, 0.6, 0.6],
        [0.6, 0.2, 0.6, 0.2],
    ];
    let want = picture(n, |x, _| columns[x as usize].map(unorm8));
    let cleared = picture(n, |_, _| [unorm8(0.6); 4]);
    let clear = LoadOp::Clear(f32_bits([0.6; 4]));
    let mut forms = 0;
    for apart in [false, true] {
        if apart && !independent {
            continue;
        }
        forms += 1;
        let blocks: Vec<_> = firsts.iter().map(|f| block(&mut b, *f, apart)).collect();
        let calls: Vec<_> = draws
            .iter()
            .enumerate()
            .map(|(i, &(block, ..))| {
                call(
                    if apart { &two } else { &one },
                    &blocks[block],
                    &ds,
                    &rs,
                    &vl,
                    &streams,
                    &vp,
                    Topology::TriangleStrip,
                    vertices(4 * i as u32, 4),
                )
            })
            .collect();
        let mut pass = color_pass::<B>(&v, clear);
        if apart {
            pass.colors[1] = Some(ColorAttachment {
                view: &v1,
                depth_slice: 0,
                resolve: None,
                load: clear,
                store: StoreOp::Store,
            });
        }
        for _ in 0..2 {
            pass_of(&mut b, &pass, &calls);
            let got = read_texture(&mut b, region(&t, 0, 0, 0, 0), extent(n, n, 1), 4);
            assert_close(&got, &want, 1, 4, n as usize);
            if apart {
                let got = read_texture(&mut b, region(&t1, 0, 0, 0, 0), extent(n, n, 1), 4);
                assert_close(&got, &cleared, 1, 4, n as usize);
            }
        }
    }
    assert_eq!(forms, if independent { 2 } else { 1 }, "the forms drawn");
    ok(&mut b);
}

/// Every blend factor weighs a colour by what it names (WebGPU's, Direct3D's and GL's factors alike),
/// as the source's factor and as the destination's.
///
/// A 1 by 1 `rgba8unorm` target cleared to D = (0.2, 0.4, 0.6, 0.8), a fragment S = (0.5, 0.25,
/// 0.75, 0.6), the blend constant C = (0.3, 0.7, 0.1, 0.9). Each factor f weighs channel c by: zero
/// 0, one 1, `Src` S\[c\], `SrcAlpha` S\[3\], `Dst` D\[c\], `DstAlpha` D\[3\], `Constant` C\[c\],
/// `ConstantAlpha` C\[3\], each `OneMinus` form 1 less that, and `SrcAlphaSaturated` min(S\[3\],
/// 1 - D\[3\]) in colour and 1 in alpha. Blended as (f, zero, add) the target holds S\[c\] f\[c\]; as
/// (zero, f, add) it holds D\[c\] f\[c\], each to within one step of 255. The constant's alpha factors
/// are drawn where the back end has `BLEND_CONSTANT_ALPHA`; the second source's are not drawn here.
pub fn every_blend_factor_weighs_by_what_it_names<B: Gpu>(mut b: B) {
    use BlendFactor as F;
    const FRAGMENT: &str = "
@vertex fn vs(@location(0) p: vec2<f32>) -> @builtin(position) vec4<f32> {
    return vec4<f32>(p, 0.5, 1.0);
}
@fragment fn fs() -> @location(0) vec4<f32> {
    return vec4<f32>(0.5, 0.25, 0.75, 0.6);
}
";
    let s = [0.5f32, 0.25, 0.75, 0.6];
    let d = [0.2f32, 0.4, 0.6, 0.8];
    let c = [0.3f32, 0.7, 0.1, 0.9];
    let constant_alpha = b.caps().features.contains(Features::BLEND_CONSTANT_ALPHA);
    let weight = |f: F, i: usize| match f {
        F::Zero => 0.0,
        F::One => 1.0,
        F::Src => s[i],
        F::OneMinusSrc => 1.0 - s[i],
        F::SrcAlpha => s[3],
        F::OneMinusSrcAlpha => 1.0 - s[3],
        F::Dst => d[i],
        F::OneMinusDst => 1.0 - d[i],
        F::DstAlpha => d[3],
        F::OneMinusDstAlpha => 1.0 - d[3],
        F::SrcAlphaSaturated if i == 3 => 1.0,
        F::SrcAlphaSaturated => s[3].min(1.0 - d[3]),
        F::Constant => c[i],
        F::OneMinusConstant => 1.0 - c[i],
        F::ConstantAlpha => c[3],
        F::OneMinusConstantAlpha => 1.0 - c[3],
        other => panic!("{other:?} is not drawn here"),
    };
    let mut factors = vec![
        F::Zero,
        F::One,
        F::Src,
        F::OneMinusSrc,
        F::SrcAlpha,
        F::OneMinusSrcAlpha,
        F::Dst,
        F::OneMinusDst,
        F::DstAlpha,
        F::OneMinusDstAlpha,
        F::SrcAlphaSaturated,
        F::Constant,
        F::OneMinusConstant,
    ];
    if constant_alpha {
        factors.extend([F::ConstantAlpha, F::OneMinusConstantAlpha]);
    }
    let (t, v) = rgba8_target(&mut b, 1);
    let p = program(&mut b, FRAGMENT, "vs", "fs");
    let quad = vertex_buffer(&mut b, &QUAD);
    let ds = depth_test(&mut b, None, false);
    let rs = raster(&mut b, CullMode::None);
    let vl = positions(&mut b);
    let streams = [Some(VertexBinding {
        buffer: &quad,
        offset: 0,
    })];
    let one = viewport(1, 1);
    let pass = color_pass::<B>(&v, LoadOp::Clear(f32_bits(d)));
    for f in factors {
        for as_source in [true, false] {
            let component = BlendComponent {
                src: if as_source { f } else { F::Zero },
                dst: if as_source { F::Zero } else { f },
                op: BlendOp::Add,
            };
            let bl = blend(
                &mut b,
                RenderTargetBlend {
                    blend: Some((component, component)),
                    writes: ColorWrites::all(),
                },
            );
            let draw = DrawCall {
                blend_constant: f32_bits(c),
                ..call(
                    &p,
                    &bl,
                    &ds,
                    &rs,
                    &vl,
                    &streams,
                    &one,
                    Topology::TriangleStrip,
                    vertices(0, 4),
                )
            };
            pass_of(&mut b, &pass, &[draw]);
            let got = read_texture(&mut b, region(&t, 0, 0, 0, 0), extent(1, 1, 1), 4);
            let want: Vec<u8> = (0..4)
                .map(|i| unorm8(if as_source { s[i] } else { d[i] } * weight(f, i)))
                .collect();
            let close = got.iter().zip(&want).all(|(g, w)| g.abs_diff(*w) <= 1);
            assert!(
                close,
                "{f:?} as the source's factor {as_source}: {got:?}, stated {want:?}"
            );
            b.destroy(Object::Blend(bl));
        }
    }
    ok(&mut b);
}

/// What WebGPU's blend leaves in an 8-bit unorm channel: `src` and `dst` weighed and combined, clamped.
fn blended(c: &BlendComponent, src: f32, dst: f32, src_alpha: f32) -> f32 {
    let weight = |f: BlendFactor| match f {
        BlendFactor::Zero => 0.0,
        BlendFactor::One => 1.0,
        BlendFactor::SrcAlpha => src_alpha,
        other => panic!("{other:?} is not modelled here"),
    };
    let (s, d) = (src * weight(c.src), dst * weight(c.dst));
    let v = match c.op {
        BlendOp::Add => s + d,
        BlendOp::ReverseSubtract => d - s,
        other => panic!("{other:?} is not modelled here"),
    };
    v.clamp(0.0, 1.0)
}

/// Each colour target keeps its own write mask beside a target whose format lacks a channel.
/// Where the back end blends each target its own way and draws into `bgrx8unorm`: slot 0 a 1 by 1
/// `bgrx8unorm` target writing every channel, slot 1 a 1 by 1 `rgba8unorm` target cleared to zero
/// writing red only. A draw of (0.2, 0.4, 0.6, 0.8) into both leaves slot 1 holding 51, 0, 0, 0.
pub fn a_target_beside_one_lacking_a_channel_keeps_its_own_write_mask<B: Gpu>(mut b: B) {
    if !b.caps().features.contains(Features::INDEPENDENT_BLEND)
        || !b.caps().formats.uses[Format::Bgrx8Unorm as usize].contains(FormatUse::RENDER)
    {
        return;
    }
    const TWO: &str = "
@vertex fn vs(@location(0) p: vec2<f32>) -> @builtin(position) vec4<f32> {
    return vec4<f32>(p, 0.5, 1.0);
}
struct Two { @location(0) a: vec4<f32>, @location(1) b: vec4<f32> }
@fragment fn fs() -> Two {
    return Two(vec4<f32>(0.2, 0.4, 0.6, 0.8), vec4<f32>(0.2, 0.4, 0.6, 0.8));
}
";
    let x = texture(
        &mut b,
        Format::Bgrx8Unorm,
        (1, 1),
        1,
        1,
        TextureUsage::RENDER | TextureUsage::COPY_SRC,
    );
    let xv = view(&mut b, &x, Format::Bgrx8Unorm);
    let (target, tv) = rgba8_target(&mut b, 1);
    let mut targets = [opaque(); MAX_COLOR_TARGETS];
    targets[1].writes = ColorWrites::R;
    let bl = b
        .create_blend(&BlendDesc {
            targets,
            same_for_all: false,
            alpha_to_coverage: false,
            logic_op: None,
        })
        .expect("create_blend");
    let p = program(&mut b, TWO, "vs", "fs");
    let quad = vertex_buffer(&mut b, &QUAD);
    let ds = depth_test(&mut b, None, false);
    let rs = raster(&mut b, CullMode::None);
    let vl = positions(&mut b);
    let streams = [Some(VertexBinding {
        buffer: &quad,
        offset: 0,
    })];
    let one = viewport(1, 1);
    let mut pass = color_pass::<B>(&xv, LoadOp::Clear([0; 4]));
    pass.colors[1] = Some(ColorAttachment {
        view: &tv,
        depth_slice: 0,
        resolve: None,
        load: LoadOp::Clear([0; 4]),
        store: StoreOp::Store,
    });
    pass_of(
        &mut b,
        &pass,
        &[call(
            &p,
            &bl,
            &ds,
            &rs,
            &vl,
            &streams,
            &one,
            Topology::TriangleStrip,
            vertices(0, 4),
        )],
    );
    let got = read_texture(&mut b, region(&target, 0, 0, 0, 0), extent(1, 1, 1), 4);
    assert_eq!(got, [51, 0, 0, 0]);
    ok(&mut b);
}

/// A fragment's value is clamped to a normalised target's range before it is blended (WebGPU:
/// unorm and sRGB to 0 to 1, snorm to -1 to 1): a draw of -2 in every channel added (`One`, `One`)
/// to a target cleared to 0.6 adds 0 to a unorm or sRGB target, which keeps its stored bytes, and
/// -1 to a snorm one, whose stored integer `v` becomes `v - max` (127 or 32767). Every normalised
/// format the back end renders and blends into, each in a 2 by 2 target.
pub fn blends_into_normalised_targets_clamp_the_fragment_first<B: Gpu>(mut b: B) {
    const MINUS_TWO: &str = "
@vertex fn vs(@location(0) p: vec2<f32>) -> @builtin(position) vec4<f32> {
    return vec4<f32>(p, 0.5, 1.0);
}
@fragment fn fs() -> @location(0) vec4<f32> {
    return vec4<f32>(-2.0);
}
";
    // (format, bytes of one component, components, signed)
    let formats = [
        (Format::R8Unorm, 1, 1, false),
        (Format::Rgba8Unorm, 1, 4, false),
        (Format::Rgba8UnormSrgb, 1, 4, false),
        (Format::R8Snorm, 1, 1, true),
        (Format::Rg8Snorm, 1, 2, true),
        (Format::Rgba8Snorm, 1, 4, true),
        (Format::R16Snorm, 2, 1, true),
        (Format::Rg16Snorm, 2, 2, true),
        (Format::Rgba16Snorm, 2, 4, true),
    ];
    let p = program(&mut b, MINUS_TWO, "vs", "fs");
    let add = BlendComponent {
        src: BlendFactor::One,
        dst: BlendFactor::One,
        op: BlendOp::Add,
    };
    let bl = blend(
        &mut b,
        RenderTargetBlend {
            blend: Some((add, add)),
            writes: ColorWrites::all(),
        },
    );
    let ds = depth_test(&mut b, None, false);
    let rs = raster(&mut b, CullMode::None);
    let vl = positions(&mut b);
    let vb = quad(&mut b);
    let vp = viewport(2, 2);
    let mut drawn = 0;
    for (format, width, components, signed) in formats {
        let uses = FormatUse::RENDER | FormatUse::BLEND | FormatUse::COPY_OUT;
        if !b.caps().formats.uses[format as usize].contains(uses) {
            continue;
        }
        drawn += 1;
        let usage = TextureUsage::RENDER | TextureUsage::COPY_SRC;
        let t = texture(&mut b, format, (2, 2), 1, 1, usage);
        let v = view(&mut b, &t, format);
        let clear = LoadOp::Clear(f32_bits([0.6; 4]));
        b.begin_pass(&color_pass::<B>(&v, clear));
        b.end_pass();
        let texel = width * components;
        let cleared = read_texture(&mut b, region(&t, 0, 0, 0, 0), extent(2, 2, 1), texel);
        b.begin_pass(&color_pass::<B>(&v, LoadOp::Load));
        let streams = [Some(VertexBinding {
            buffer: &vb,
            offset: 0,
        })];
        b.draw(&DrawCall {
            program: &p,
            blend: &bl,
            depth_stencil: &ds,
            raster: &rs,
            vertex_layout: &vl,
            bindings: [None; MAX_BINDING_SETS],
            vertex_buffers: &streams,
            index: None,
            topology: Topology::TriangleStrip,
            restart: false,
            viewports: &vp,
            scissors: &[],
            blend_constant: [0; 4],
            stencil_reference: [0; 2],
            immediates: &[],
            range: vertices(0, 4),
        });
        b.end_pass();
        let got = read_texture(&mut b, region(&t, 0, 0, 0, 0), extent(2, 2, 1), texel);
        let want: Vec<u8> = if signed {
            cleared
                .chunks(width)
                .flat_map(|c| {
                    if width == 1 {
                        vec![(c[0] as i8 - i8::MAX) as u8]
                    } else {
                        let v = i16::from_le_bytes([c[0], c[1]]);
                        (v - i16::MAX).to_le_bytes().to_vec()
                    }
                })
                .collect()
        } else {
            cleared.clone()
        };
        assert!(
            cleared.iter().any(|&c| c != 0),
            "{format:?}: the clear stored 0.6"
        );
        assert_eq!(got, want, "{format:?}");
    }
    assert!(drawn > 0, "every back end blends into rgba8unorm");
    ok(&mut b);
}

/// A write of depth texels after a draw whose depth range is narrowed at either end lands as written,
/// whatever range the draw left: a quad drawn with the depth range 0.25 to 1, then 0 to 0.75, each
/// followed by a write of the 16-bit depth words 0, 0x4000, 0x8000 and 0xffff into a 2 by 2
/// `depth16unorm` texture, which reads back as those words.
pub fn a_depth_write_after_a_draw_in_a_narrowed_depth_range_lands_as_written<B: Gpu>(mut b: B) {
    let format = Format::Depth16Unorm;
    needs(&b, format, FormatUse::DEPTH_STENCIL | FormatUse::COPY_OUT);
    let n: u32 = 2;
    let words: Vec<u8> = [0u16, 0x4000, 0x8000, 0xffff]
        .iter()
        .flat_map(|w| w.to_le_bytes())
        .collect();
    let (_, v) = rgba8_target(&mut b, n);
    let p = program(&mut b, VALUED, "half", "red");
    let bl = blend(&mut b, opaque());
    let ds = depth_test(&mut b, None, false);
    let rs = raster(&mut b, CullMode::None);
    let vl = positions_and_values(&mut b);
    let vb = vertex_buffer(&mut b, &column_quads(n, &[(0, n, 1.0, false)]));
    let streams = [Some(VertexBinding {
        buffer: &vb,
        offset: 0,
    })];
    for (min, max) in [(0.25f32, 1.0f32), (0.0, 0.75)] {
        let vp = [Viewport {
            min_depth: min.to_bits(),
            max_depth: max.to_bits(),
            ..viewport(n, n)[0]
        }];
        pass_of(
            &mut b,
            &color_pass::<B>(&v, LoadOp::Clear([0; 4])),
            &[call(
                &p,
                &bl,
                &ds,
                &rs,
                &vl,
                &streams,
                &vp,
                Topology::TriangleStrip,
                vertices(0, 4),
            )],
        );
        let t = texture(
            &mut b,
            format,
            (n, n),
            1,
            1,
            TextureUsage::RENDER | TextureUsage::COPY_SRC | TextureUsage::COPY_DST,
        );
        b.write_texture(
            &region(&t, 0, 0, 0, 0),
            extent(n, n, 1),
            &words,
            2 * n,
            n,
            WriteMode::Ordered,
        );
        assert_eq!(
            read_texture(&mut b, region(&t, 0, 0, 0, 0), extent(n, n, 1), 2),
            words,
            "after a draw in the depth range {min} to {max}"
        );
        ok(&mut b);
    }
}

/// With `INDEPENDENT_BLEND`, each colour target takes each field of its own blend. Two targets of
/// one format, cleared to 128/255 in every channel, under a quad writing 64/255 to both. Target 0
/// adds source and destination (factors one, one) in colour and alpha and writes every channel:
/// 192/255. Target 1 differs from it in one field at a time: the colour or alpha operation
/// (reverse subtract: 64/255), a colour or alpha factor (source zero: 128/255; destination zero:
/// 64/255), or one channel left out of its write mask (that channel keeps 128/255). For
/// `rgba8unorm`, and where the device draws into and blends them, `bgrx8unorm` (no alpha stored,
/// read as one) and `a8unorm` (alpha alone); each target's texels follow WebGPU's blend rule
/// (`blended`).
pub fn each_target_takes_each_field_of_its_own_blend<B: Gpu>(mut b: B) {
    if !b.caps().features.contains(Features::INDEPENDENT_BLEND) {
        return;
    }
    const TWO: &str = "
    struct Out { @location(0) a: vec4<f32>, @location(1) b: vec4<f32> }
    @vertex fn vs(@location(0) p: vec2<f32>) -> @builtin(position) vec4<f32> {
        return vec4<f32>(p, 0.5, 1.0);
    }
    @fragment fn fs() -> Out {
        let v = vec4<f32>(64.0 / 255.0);
        return Out(v, v);
    }
    ";
    /// The bytes WebGPU's blend leaves where `t` blends a source of 64 over a destination of 128 in
    /// every channel, for factors one and zero and the operations add and reverse subtract.
    fn blended(t: &RenderTargetBlend) -> [u8; 4] {
        let (s, d) = (64i32, 128i32);
        let (c, a) = t.blend.expect("blended");
        let one = |component: BlendComponent| {
            let f = |factor| match factor {
                BlendFactor::One => 1,
                BlendFactor::Zero => 0,
                other => panic!("{other:?} is not modelled here"),
            };
            let (x, y) = (s * f(component.src), d * f(component.dst));
            let v = match component.op {
                BlendOp::Add => x + y,
                BlendOp::ReverseSubtract => y - x,
                other => panic!("{other:?} is not modelled here"),
            };
            v.clamp(0, 255) as u8
        };
        let rgba = [one(c), one(c), one(c), one(a)];
        let mask = [
            ColorWrites::R,
            ColorWrites::G,
            ColorWrites::B,
            ColorWrites::A,
        ];
        core::array::from_fn(|i| {
            if t.writes.contains(mask[i]) {
                rgba[i]
            } else {
                128
            }
        })
    }
    let add = BlendComponent {
        src: BlendFactor::One,
        dst: BlendFactor::One,
        op: BlendOp::Add,
    };
    let base = RenderTargetBlend {
        blend: Some((add, add)),
        writes: ColorWrites::all(),
    };
    let with = |c: BlendComponent, a: BlendComponent| RenderTargetBlend {
        blend: Some((c, a)),
        ..base
    };
    let reverse = BlendComponent {
        op: BlendOp::ReverseSubtract,
        ..add
    };
    let src_zero = BlendComponent {
        src: BlendFactor::Zero,
        ..add
    };
    let dst_zero = BlendComponent {
        dst: BlendFactor::Zero,
        ..add
    };
    let without = |w: ColorWrites| RenderTargetBlend {
        writes: ColorWrites::all() - w,
        ..base
    };
    let cases = [
        ("colour operation", with(reverse, add)),
        ("alpha operation", with(add, reverse)),
        ("colour source factor", with(src_zero, add)),
        ("colour destination factor", with(dst_zero, add)),
        ("alpha source factor", with(add, src_zero)),
        ("alpha destination factor", with(add, dst_zero)),
        ("red write", without(ColorWrites::R)),
        ("green write", without(ColorWrites::G)),
        ("blue write", without(ColorWrites::B)),
        ("alpha write", without(ColorWrites::A)),
    ];
    let p = program(&mut b, TWO, "vs", "fs");
    let vb = vertex_buffer(&mut b, &QUAD);
    let ds = depth_test(&mut b, None, false);
    let rs = raster(&mut b, CullMode::None);
    let vl = positions(&mut b);
    let streams = [Some(VertexBinding {
        buffer: &vb,
        offset: 0,
    })];
    let n = 2;
    let vp = viewport(n, n);
    let uses = FormatUse::RENDER | FormatUse::BLEND | FormatUse::COPY_OUT;
    needs(&b, Format::Rgba8Unorm, uses);
    for format in [Format::Rgba8Unorm, Format::Bgrx8Unorm, Format::A8Unorm] {
        if !b.caps().formats.uses[format as usize].contains(uses) {
            continue;
        }
        // The bytes a texel of `format` stores of RGBA bytes.
        let stored = |rgba: [u8; 4]| -> Vec<u8> {
            match format {
                Format::Bgrx8Unorm => vec![rgba[2], rgba[1], rgba[0], 255],
                Format::A8Unorm => vec![rgba[3]],
                _ => rgba.to_vec(),
            }
        };
        for (what, second) in &cases {
            let bl = b
                .create_blend(&BlendDesc {
                    targets: core::array::from_fn(|i| if i == 1 { *second } else { base }),
                    same_for_all: false,
                    alpha_to_coverage: false,
                    logic_op: None,
                })
                .expect("create_blend");
            let targets: Vec<_> = (0..2)
                .map(|_| {
                    let t = texture(
                        &mut b,
                        format,
                        (n, n),
                        1,
                        1,
                        TextureUsage::RENDER | TextureUsage::COPY_SRC,
                    );
                    let v = view(&mut b, &t, format);
                    (t, v)
                })
                .collect();
            let mut pass = PassDesc {
                colors: Default::default(),
                depth: None,
                empty: None,
                occlusion: None,
            };
            for (i, (_, v)) in targets.iter().enumerate() {
                pass.colors[i] = Some(ColorAttachment {
                    view: v,
                    depth_slice: 0,
                    resolve: None,
                    load: LoadOp::Clear(f32_bits([128.0 / 255.0; 4])),
                    store: StoreOp::Store,
                });
            }
            pass_of(
                &mut b,
                &pass,
                &[call(
                    &p,
                    &bl,
                    &ds,
                    &rs,
                    &vl,
                    &streams,
                    &vp,
                    Topology::TriangleStrip,
                    vertices(0, 4),
                )],
            );
            for (i, t) in [base, *second].iter().enumerate() {
                let want = stored(blended(t));
                let got = read_texture(
                    &mut b,
                    region(&targets[i].0, 0, 0, 0, 0),
                    extent(n, n, 1),
                    want.len(),
                );
                let want = want.repeat((n * n) as usize);
                let close = got.len() == want.len()
                    && got.iter().zip(&want).all(|(g, w)| g.abs_diff(*w) <= 1);
                assert!(
                    close,
                    "{format:?}, target 1 differing in its {what}: target {i} holds {got:?}, not \
                     within one of {want:?}"
                );
            }
            ok(&mut b);
        }
    }
}

/// Draws with blend blocks that each change one field of a target's blend, and states each column.
pub fn each_draw_takes_each_field_of_its_own_blend<B: Gpu>(mut b: B) {
    // Seventeen draws of the source (0.2, 0.3, 0.1, 0.4), each over its own column of a target cleared to
    // (0.6, 0.4, 0.8, 0.2), with blends that each change one field of the one before.

    // The fields in turn: the colour operation, the alpha operation, the colour source and destination
    // factors, the alpha source and destination factors, each channel of the write mask off and on again,
    // blending itself off and on. Each column holds WebGPU's blend of its draw (`blended`).

    // Where the back end blends each target its own way, again into two targets, the second taking each
    // draw the blend of the next step.
    const SOURCE: &str = "
struct Out { @builtin(position) pos: vec4<f32> }
@vertex fn vs(@location(0) p: vec2<f32>, @location(1) v: f32) -> Out {
    return Out(vec4<f32>(p, 0.5, 1.0));
}
struct Two { @location(0) a: vec4<f32>, @location(1) b: vec4<f32> }
@fragment fn one() -> @location(0) vec4<f32> {
    return vec4<f32>(0.2, 0.3, 0.1, 0.4);
}
@fragment fn two() -> Two {
    return Two(vec4<f32>(0.2, 0.3, 0.1, 0.4), vec4<f32>(0.2, 0.3, 0.1, 0.4));
}
";
    let n: u32 = 17;
    let src = [0.2f32, 0.3, 0.1, 0.4];
    let cleared = [0.6f32, 0.4, 0.8, 0.2];
    // The stored destination, as an 8-bit unorm holds it.
    let dst = cleared.map(|c| f32::from(unorm8(c)) / 255.0);
    use BlendFactor::{One, SrcAlpha, Zero};
    use BlendOp::{Add, ReverseSubtract};
    let component = |op, src, dst| BlendComponent { src, dst, op };
    let mut c = component(Add, One, One);
    let mut a = component(Add, One, One);
    let mut writes = ColorWrites::all();
    let mut on = true;
    let mut steps = Vec::new();
    let mut step = |c: BlendComponent, a: BlendComponent, writes, on: bool| {
        steps.push(RenderTargetBlend {
            blend: on.then_some((c, a)),
            writes,
        });
    };
    step(c, a, writes, on);
    c.op = ReverseSubtract;
    step(c, a, writes, on);
    a.op = ReverseSubtract;
    step(c, a, writes, on);
    c.src = SrcAlpha;
    step(c, a, writes, on);
    c.dst = SrcAlpha;
    step(c, a, writes, on);
    a.src = Zero;
    step(c, a, writes, on);
    a.dst = SrcAlpha;
    step(c, a, writes, on);
    for channel in [
        ColorWrites::R,
        ColorWrites::G,
        ColorWrites::B,
        ColorWrites::A,
    ] {
        writes = ColorWrites::all() - channel;
        step(c, a, writes, on);
        writes = ColorWrites::all();
        step(c, a, writes, on);
    }
    on = false;
    step(c, a, writes, on);
    on = true;
    step(c, a, writes, on);
    assert_eq!(steps.len(), n as usize);
    let model = |t: &RenderTargetBlend| -> [u8; 4] {
        let channels = [
            ColorWrites::R,
            ColorWrites::G,
            ColorWrites::B,
            ColorWrites::A,
        ];
        core::array::from_fn(|i| {
            let v = if !t.writes.contains(channels[i]) {
                dst[i]
            } else if let Some((c, a)) = &t.blend {
                blended(if i < 3 { c } else { a }, src[i], dst[i], src[3])
            } else {
                src[i]
            };
            unorm8(v)
        })
    };
    let (t0, v0) = rgba8_target(&mut b, n);
    let (t1, v1) = rgba8_target(&mut b, n);
    let independent = b.caps().features.contains(Features::INDEPENDENT_BLEND);
    let ds = depth_test(&mut b, None, false);
    let rs = raster(&mut b, CullMode::None);
    let vl = positions_and_values(&mut b);
    let vp = viewport(n, n);
    let quads: Vec<_> = (0..n).map(|i| (i, i + 1, 0.0, false)).collect();
    let vb = vertex_buffer(&mut b, &column_quads(n, &quads));
    let streams = [Some(VertexBinding {
        buffer: &vb,
        offset: 0,
    })];
    let clear = LoadOp::Clear(f32_bits(cleared));
    let mut forms = 0;
    for apart in [false, true] {
        if apart && !independent {
            continue;
        }
        forms += 1;
        let p = program(&mut b, SOURCE, "vs", if apart { "two" } else { "one" });
        let second = |i: usize| steps[(i + 1) % steps.len()];
        assert!(
            (0..steps.len()).all(|i| second(i) != steps[i]),
            "the second target's blend differs from the first's at every draw"
        );
        let blocks: Vec<_> = (0..steps.len())
            .map(|i| {
                let mut targets = [steps[i]; MAX_COLOR_TARGETS];
                if apart {
                    targets[1] = second(i);
                    targets[2..].fill(RenderTargetBlend {
                        blend: None,
                        writes: ColorWrites::empty(),
                    });
                }
                b.create_blend(&BlendDesc {
                    targets,
                    same_for_all: !apart,
                    alpha_to_coverage: false,
                    logic_op: None,
                })
                .expect("create_blend")
            })
            .collect();
        let calls: Vec<_> = blocks
            .iter()
            .enumerate()
            .map(|(i, bl)| {
                call(
                    &p,
                    bl,
                    &ds,
                    &rs,
                    &vl,
                    &streams,
                    &vp,
                    Topology::TriangleStrip,
                    vertices(4 * i as u32, 4),
                )
            })
            .collect();
        let mut pass = color_pass::<B>(&v0, clear);
        if apart {
            pass.colors[1] = Some(ColorAttachment {
                view: &v1,
                depth_slice: 0,
                resolve: None,
                load: clear,
                store: StoreOp::Store,
            });
        }
        pass_of(&mut b, &pass, &calls);
        let got = read_texture(&mut b, region(&t0, 0, 0, 0, 0), extent(n, n, 1), 4);
        let want = picture(n, |x, _| model(&steps[x as usize]));
        assert_close(&got, &want, 1, 4, n as usize);
        if apart {
            let got = read_texture(&mut b, region(&t1, 0, 0, 0, 0), extent(n, n, 1), 4);
            let want = picture(n, |x, _| model(&second(x as usize)));
            assert_close(&got, &want, 1, 4, n as usize);
        }
    }
    assert_eq!(forms, if independent { 2 } else { 1 }, "the forms drawn");
    ok(&mut b);
}

/// Draws sloped quads with depth offsets that each change one of slope, constant and clamp, and states which land.
pub fn each_draw_takes_each_field_of_its_own_depth_offset<B: Gpu>(mut b: B) {
    // Each column holds a quad whose depth rises from 0.5 at its left edge to 0.51 at its right, a slope of
    // 0.01 a pixel, so 0.505 at the pixel centre, against depth cleared to 0.5 with a test of less.

    // Its offset (WebGPU: slope times the slope scale plus the constant in steps of the format, then
    // clamped) changes one field a draw: slope scale -1 and constant 1 land (0.495), and so does slope
    // scale -1 with constant 0, the slope alone; slope scale 1 with constant 0 (the slope scale alone
    // changed) does not (0.515), nor does slope scale 1 with constant 1.

    // Constant -1000000 lands (at least 0.03 lower on a 32-bit float format, whose step at 0.5 is 2^-24 to
    // 2^-25); where the clamp is taken, a clamp of -0.001 does not land (0.514), then a clamp of 0 does, a
    // clamp of -0.01 does (0.495), and a clamp of 0.001 does, as a positive clamp bounds only a positive
    // offset.
    let features = b.caps().features;
    const FAR_BELOW: f32 = -1_000_000.0;
    // (slope scale, constant, clamp, lands)
    let mut steps = vec![
        (-1.0f32, 1.0f32, 0.0f32, true),
        (-1.0, 0.0, 0.0, true),
        (1.0, 0.0, 0.0, false),
        (1.0, 1.0, 0.0, false),
        (1.0, FAR_BELOW, 0.0, true),
    ];
    if features.contains(Features::DEPTH_BIAS_CLAMP) {
        steps.push((1.0, FAR_BELOW, -0.001, false));
        steps.push((1.0, FAR_BELOW, 0.0, true));
        steps.push((1.0, FAR_BELOW, -0.01, true));
        steps.push((1.0, FAR_BELOW, 0.001, true));
    }
    let n = steps.len() as u32;
    let (t, v) = rgba8_target(&mut b, n);
    let dv = depth_stencil_target(&mut b, Format::Depth32Float, n);
    let p = program(&mut b, VALUED, "vs", "red");
    let bl = blend(&mut b, opaque());
    let less = depth_test(&mut b, Some(CompareFn::Less), false);
    let vl = positions_and_values(&mut b);
    let vp = viewport(n, n);
    let x = |column: u32| column as f32 * 2.0 / n as f32 - 1.0;
    let sloped: Vec<f32> = (0..n)
        .flat_map(|c| {
            let (l, r) = (x(c), x(c + 1));
            [l, -1.0, 0.5, l, 1.0, 0.5, r, -1.0, 0.51, r, 1.0, 0.51]
        })
        .collect();
    let vb = vertex_buffer(&mut b, &sloped);
    let streams = [Some(VertexBinding {
        buffer: &vb,
        offset: 0,
    })];
    let provoking = any_provoking(&b);
    let rasters: Vec<_> = steps
        .iter()
        .map(|&(slope, constant, clamp, _)| {
            b.create_raster(&RasterDesc {
                depth_bias: constant.to_bits(),
                depth_bias_slope: slope.to_bits(),
                depth_bias_clamp: clamp.to_bits(),
                ..raster_desc(provoking)
            })
            .expect("create_raster")
        })
        .collect();
    let calls: Vec<_> = rasters
        .iter()
        .enumerate()
        .map(|(i, rs)| {
            call(
                &p,
                &bl,
                &less,
                rs,
                &vl,
                &streams,
                &vp,
                Topology::TriangleStrip,
                vertices(4 * i as u32, 4),
            )
        })
        .collect();
    let mut pass = color_pass::<B>(&v, LoadOp::Clear([0; 4]));
    pass.depth = Some(DepthAttachment {
        view: &dv,
        depth: Some(AspectOps {
            load: LoadOp::Clear(0.5f32.to_bits()),
            store: StoreOp::Discard,
            read_only: false,
        }),
        stencil: None,
    });
    pass_of(&mut b, &pass, &calls);
    let got = read_texture(&mut b, region(&t, 0, 0, 0, 0), extent(n, n, 1), 4);
    // The red of a quad that lands is the value of its provoking vertex, 0.5 or 0.51.
    let want = picture(n, |x, _| {
        if steps[x as usize].3 {
            [unorm8(0.505), 0, 0, 255]
        } else {
            [0; 4]
        }
    });
    assert_close(&got, &want, 2, 4, n as usize);
    ok(&mut b);
}

/// A constant depth offset into a 32-bit float depth format moves in steps of the primitive's own
/// binade (WebGPU, after Vulkan: 2^(e - 23) for the largest exponent e of its depths), not of a
/// unorm format's 2^-24: flat quads at depth 0.2 (whose step is 2^-26, one unit in the last
/// place) against depth cleared two places above, with a test of less. A constant of 1 lands; a
/// constant of 3 does not. In `depth32float` and, where held, `depth32float-stencil8`.
pub fn constant_depth_offsets_on_float_formats_step_by_the_depths_binade<B: Gpu>(mut b: B) {
    let z = 0.2f32;
    let cleared = f32::from_bits(z.to_bits() + 2);
    // (constant, lands)
    let steps = [(1.0f32, true), (3.0, false)];
    let n = steps.len() as u32;
    let p = program(&mut b, VALUED, "vs", "red");
    let bl = blend(&mut b, opaque());
    let less = depth_test(&mut b, Some(CompareFn::Less), false);
    let vl = positions_and_values(&mut b);
    let vp = viewport(n, n);
    let x = |column: u32| column as f32 * 2.0 / n as f32 - 1.0;
    let flat: Vec<f32> = (0..n)
        .flat_map(|c| {
            let (l, r) = (x(c), x(c + 1));
            [l, -1.0, z, l, 1.0, z, r, -1.0, z, r, 1.0, z]
        })
        .collect();
    let vb = vertex_buffer(&mut b, &flat);
    let streams = [Some(VertexBinding {
        buffer: &vb,
        offset: 0,
    })];
    let provoking = any_provoking(&b);
    let rasters: Vec<_> = steps
        .iter()
        .map(|&(constant, _)| {
            b.create_raster(&RasterDesc {
                depth_bias: constant.to_bits(),
                ..raster_desc(provoking)
            })
            .expect("create_raster")
        })
        .collect();
    let mut formats = vec![Format::Depth32Float];
    if b.caps().formats.uses[Format::Depth32FloatStencil8 as usize]
        .contains(FormatUse::DEPTH_STENCIL)
    {
        formats.push(Format::Depth32FloatStencil8);
    }
    for format in formats {
        let (t, v) = rgba8_target(&mut b, n);
        let dv = depth_stencil_target(&mut b, format, n);
        let calls: Vec<_> = rasters
            .iter()
            .enumerate()
            .map(|(i, rs)| {
                call(
                    &p,
                    &bl,
                    &less,
                    rs,
                    &vl,
                    &streams,
                    &vp,
                    Topology::TriangleStrip,
                    vertices(4 * i as u32, 4),
                )
            })
            .collect();
        let mut pass = color_pass::<B>(&v, LoadOp::Clear([0; 4]));
        pass.depth = Some(DepthAttachment {
            view: &dv,
            depth: Some(AspectOps {
                load: LoadOp::Clear(cleared.to_bits()),
                store: StoreOp::Discard,
                read_only: false,
            }),
            stencil: (format == Format::Depth32FloatStencil8).then_some(AspectOps {
                load: LoadOp::Clear(0),
                store: StoreOp::Discard,
                read_only: false,
            }),
        });
        pass_of(&mut b, &pass, &calls);
        let got = read_texture(&mut b, region(&t, 0, 0, 0, 0), extent(n, n, 1), 4);
        let want = picture(n, |x, _| {
            if steps[x as usize].1 {
                [unorm8(z), 0, 0, 255]
            } else {
                [0; 4]
            }
        });
        assert_close(&got, &want, 1, 4, n as usize);
    }
    ok(&mut b);
}

/// A depth test where the attachment has no depth (`stencil8`) passes every fragment, as with no
/// depth attachment at all (WebGPU, Vulkan and OpenGL alike): a white quad drawn with a test of
/// never over a 2 by 2 target cleared to black covers it.
pub fn a_depth_test_without_a_depth_aspect_passes<B: Gpu>(mut b: B) {
    if !b.caps().formats.uses[Format::Stencil8 as usize].contains(FormatUse::DEPTH_STENCIL) {
        return;
    }
    let (t, v) = rgba8_target(&mut b, 2);
    let sv = depth_stencil_target(&mut b, Format::Stencil8, 2);
    let p = program(&mut b, WHITE, "vs", "fs");
    let bl = blend(&mut b, opaque());
    let never = depth_test(&mut b, Some(CompareFn::Never), false);
    let rs = raster(&mut b, CullMode::None);
    let vl = positions(&mut b);
    let vb = quad(&mut b);
    let vp = viewport(2, 2);
    let streams = [Some(VertexBinding {
        buffer: &vb,
        offset: 0,
    })];
    let mut pass = color_pass::<B>(&v, LoadOp::Clear([0; 4]));
    pass.depth = Some(DepthAttachment {
        view: &sv,
        depth: None,
        stencil: Some(AspectOps {
            load: LoadOp::Clear(0),
            store: StoreOp::Discard,
            read_only: false,
        }),
    });
    let calls = [call(
        &p,
        &bl,
        &never,
        &rs,
        &vl,
        &streams,
        &vp,
        Topology::TriangleStrip,
        vertices(0, 4),
    )];
    pass_of(&mut b, &pass, &calls);
    let got = read_texture(&mut b, region(&t, 0, 0, 0, 0), extent(2, 2, 1), 4);
    assert_eq!(got, [255; 16]);
    ok(&mut b);
}

/// The min and max blend operations ignore their factors (in every API; WebGPU asks factors of one
/// with them): a source of (0.2, 0.2, 0.2, 0.2) over a target cleared to (0.6, 0.6, 0.6, 0.6) with
/// both factors zero gives 0.2 by min and 0.6 by max, one column each.
pub fn min_and_max_blends_ignore_their_factors<B: Gpu>(mut b: B) {
    const SOURCE: &str = "
@vertex fn vs(@location(0) p: vec2<f32>, @location(1) v: f32) -> @builtin(position) vec4<f32> {
    return vec4<f32>(p, 0.5, 1.0);
}
@fragment fn fs() -> @location(0) vec4<f32> {
    return vec4<f32>(0.2);
}
";
    let ops = [(BlendOp::Min, 0.2f32), (BlendOp::Max, 0.6)];
    let n = ops.len() as u32;
    let (t, v) = rgba8_target(&mut b, n);
    let p = program(&mut b, SOURCE, "vs", "fs");
    let ds = depth_test(&mut b, None, false);
    let rs = raster(&mut b, CullMode::None);
    let vl = positions_and_values(&mut b);
    let vp = viewport(n, n);
    let quads: Vec<_> = (0..n).map(|i| (i, i + 1, 0.0, false)).collect();
    let vb = vertex_buffer(&mut b, &column_quads(n, &quads));
    let streams = [Some(VertexBinding {
        buffer: &vb,
        offset: 0,
    })];
    let blocks: Vec<_> = ops
        .iter()
        .map(|&(op, _)| {
            let c = BlendComponent {
                src: BlendFactor::Zero,
                dst: BlendFactor::Zero,
                op,
            };
            blend(
                &mut b,
                RenderTargetBlend {
                    blend: Some((c, c)),
                    writes: ColorWrites::all(),
                },
            )
        })
        .collect();
    let calls: Vec<_> = blocks
        .iter()
        .enumerate()
        .map(|(i, bl)| {
            call(
                &p,
                bl,
                &ds,
                &rs,
                &vl,
                &streams,
                &vp,
                Topology::TriangleStrip,
                vertices(4 * i as u32, 4),
            )
        })
        .collect();
    let pass = color_pass::<B>(&v, LoadOp::Clear(f32_bits([0.6; 4])));
    pass_of(&mut b, &pass, &calls);
    let got = read_texture(&mut b, region(&t, 0, 0, 0, 0), extent(n, n, 1), 4);
    let want = picture(n, |x, _| [unorm8(ops[x as usize].1); 4]);
    assert_close(&got, &want, 1, 4, n as usize);
    ok(&mut b);
}

/// Copies into regions that each differ from the one before in one field, and states every destination.
pub fn copies_take_each_field_of_their_own_region<B: Gpu>(mut b: B) {
    // Eight `rgba8uint` sources, source i holding i + 1 in every byte, each copied whole from its origin into
    // its own `rgba8unorm` destination of 8 by 8 texels cleared to 0 (formats of one typeless group, whose
    // copies keep the bits).

    // The copies land at the rectangles of `one_field_rects`, which differ from the one before in x, y,
    // width or height alone. Destination i then holds i + 1 inside rectangle i and 0 elsewhere.
    let n: u32 = 8;
    let usage = TextureUsage::COPY_SRC | TextureUsage::COPY_DST | TextureUsage::RENDER;
    needs(&b, Format::Rgba8Uint, FormatUse::COPY_OUT);
    needs(&b, Format::Rgba8Unorm, FormatUse::COPY_OUT);
    let mut copied = Vec::new();
    let rects = one_field_rects();
    assert!(
        rects
            .windows(2)
            .all(|w| (0..4).filter(|&k| w[0][k] != w[1][k]).count() == 1),
        "each rectangle one field from the one before"
    );
    for (i, r) in rects.iter().enumerate() {
        let value = i as u8 + 1;
        let src = texture(&mut b, Format::Rgba8Uint, (r[2], r[3]), 1, 1, usage);
        b.write_texture(
            &region(&src, 0, 0, 0, 0),
            extent(r[2], r[3], 1),
            &vec![value; (4 * r[2] * r[3]) as usize],
            4 * r[2],
            r[3],
            WriteMode::Ordered,
        );
        let dst = texture(&mut b, Format::Rgba8Unorm, (n, n), 1, 1, usage);
        b.write_texture(
            &region(&dst, 0, 0, 0, 0),
            extent(n, n, 1),
            &vec![0; (4 * n * n) as usize],
            4 * n,
            n,
            WriteMode::Ordered,
        );
        copied.push((src, dst));
    }
    for ((src, dst), r) in copied.iter().zip(&rects) {
        b.copy_texture(
            &region(src, 0, 0, 0, 0),
            &region(dst, 0, 0, r[0], r[1]),
            extent(r[2], r[3], 1),
        );
    }
    for (i, ((_, dst), r)) in copied.iter().zip(&rects).enumerate() {
        let got = read_texture(&mut b, region(dst, 0, 0, 0, 0), extent(n, n, 1), 4);
        let want = picture(n, |x, y| {
            let inside = (r[0]..r[0] + r[2]).contains(&x) && (r[1]..r[1] + r[3]).contains(&y);
            [if inside { i as u8 + 1 } else { 0 }; 4]
        });
        assert_eq!(got, want, "destination {i}, rectangle {r:?}");
    }
    ok(&mut b);
}

/// Every write, copy and read of a region takes its corner, size and layers as they are named, in a 2D texture, a 2D
/// array, a cube map and a 3D texture, of formats a back end may keep apart: plain, signed and compressed.
///
/// Each region is wider than high or higher than wide, its corner's place across differs from its place down, and the
/// copies go from one layer into another. The bytes every texture holds after each step are kept beside it.
pub fn a_region_lands_at_the_corner_it_names_in_every_kind_of_texture<B: Gpu>(mut b: B) {
    /// The blocks across and down of every texture, and the bytes its layers hold.
    const N: usize = 4;
    struct Held(Vec<u8>, usize);
    impl Held {
        /// The bytes of the `w` by `h` blocks at `(x, y)` of layer `z` and the next of `layers`, row after row.
        fn part(&self, [x, y, z]: [usize; 3], [w, h, layers]: [usize; 3]) -> Vec<u8> {
            let size = self.1;
            (z..z + layers)
                .flat_map(|z| (y..y + h).map(move |y| ((z * N + y) * N + x) * size))
                .flat_map(|at| self.0[at..at + w * size].iter().copied())
                .collect()
        }
        fn put(&mut self, [x, y, z]: [usize; 3], [w, h, layers]: [usize; 3], bytes: &[u8]) {
            let size = self.1;
            let rows = (z..z + layers).flat_map(|z| (y..y + h).map(move |y| (z, y)));
            for ((z, y), row) in rows.zip(bytes.chunks_exact(w * size)) {
                let at = ((z * N + y) * N + x) * size;
                self.0[at..at + w * size].copy_from_slice(row);
            }
        }
    }
    /// The region of `t`, 3D where `deep`, whose corner is the block at `corner` of a format of `bw` by `bh` blocks.
    fn block<B: Gpu>(
        t: &B::Texture,
        deep: bool,
        (bw, bh, _): (u32, u32, u32),
        corner: [usize; 3],
    ) -> TextureRegion<'_, B> {
        let [x, y, z] = corner.map(|at| at as u32);
        // A 3D region's layer says nothing, whatever it is, and two of one texture may be far apart.
        let (layer, z) = if deep { (9 + 9 * x, z) } else { (z, 0) };
        TextureRegion {
            origin: Origin {
                x: x * bw,
                y: y * bh,
                z,
            },
            ..region(t, 0, layer, 0, 0)
        }
    }
    let kinds = [
        ("2D", TextureDimension::D2, 1, false),
        ("2D array", TextureDimension::D2, 4, false),
        ("cube", TextureDimension::D2, 6, true),
        ("3D", TextureDimension::D3, 4, false),
    ];
    needs(&b, Format::Rgba8Unorm, FormatUse::COPY_OUT);
    for format in [
        Format::Rgba8Unorm,
        Format::Rgba8Snorm,
        Format::Rgba16Float,
        Format::Bc1RgbaUnorm,
        Format::Bc3RgbaUnorm,
    ] {
        let copies = b.caps().formats.uses[format as usize].contains(FormatUse::COPY_OUT);
        let blocks @ (bw, bh, size) = FORMAT_FACTS[format as usize].block;
        for (kind, dimension, layers, cube) in kinds {
            // A 3D texture of a compressed format is an ability of its own.
            if !copies || (dimension == TextureDimension::D3 && bw > 1) {
                continue;
            }
            let what = format!("{format:?}, {kind}");
            let usage = TextureUsage::COPY_SRC | TextureUsage::COPY_DST;
            let made = [3u8, 90].map(|seed| {
                let t = b.create_texture(&TextureDesc {
                    dimension,
                    format,
                    width: N as u32 * bw,
                    height: N as u32 * bh,
                    depth_or_layers: layers as u32,
                    mip_levels: 1,
                    samples: 1,
                    usage,
                    cube,
                    reinterpret: false,
                });
                let count = N * N * layers;
                let texels = match bw {
                    1 => exact_texels(format, count, seed),
                    _ => pattern(count * size as usize, seed),
                };
                (t.expect("create_texture"), Held(texels, size as usize))
            });
            let deep = dimension == TextureDimension::D3;
            let of = |[w, h, n]: [usize; 3]| extent(w as u32 * bw, h as u32 * bh, n as u32);
            let whole = [N, N, layers];
            for (t, held) in &made {
                b.write_texture(
                    &block(t, deep, blocks, [0; 3]),
                    of(whole),
                    &held.0,
                    N as u32 * size,
                    N as u32,
                    WriteMode::Ordered,
                );
            }
            let [(src, from), (dst, mut held)] = made;
            let read_part = |b: &mut B, corner, part: [usize; 3]| {
                let source = ReadSource::Texture {
                    region: block(&dst, deep, blocks, corner),
                    extent: of(part),
                };
                read(b, &source, part.iter().product::<usize>() * size as usize)
            };
            let same = |b: &mut B, held: &Held, step: &str| {
                assert_eq!(read_part(b, [0; 3], whole), held.0, "{what}: {step}");
            };
            // Layers past the first, where there are some.
            let (one, two) = (layers.min(2) - 1, layers.min(2));

            let (corner, part) = ([1, 2, one], [3, 1, two]);
            let bytes = exact_texels(format, 3 * two, 200);
            let bytes = if bw == 1 {
                bytes
            } else {
                pattern(3 * two * size as usize, 200)
            };
            let row = 3 * size;
            b.write_texture(
                &block(&dst, deep, blocks, corner),
                of(part),
                &bytes,
                row,
                1,
                WriteMode::Ordered,
            );
            held.put(corner, part, &bytes);
            same(&mut b, &held, "written");

            let (a, corner, part) = ([2, 0, 0], [0, 1, one], [1, 3, two]);
            b.copy_texture(
                &block(&src, deep, blocks, a),
                &block(&dst, deep, blocks, corner),
                of(part),
            );
            held.put(corner, part, &from.part(a, part));
            same(&mut b, &held, "copied from a texture");

            let (a, corner, part) = ([0, 0, 0], [1, 2, 0], [3, 2, one + 1]);
            let bytes = held.part(a, part);
            b.copy_texture(
                &block(&dst, deep, blocks, a),
                &block(&dst, deep, blocks, corner),
                of(part),
            );
            held.put(corner, part, &bytes);
            same(&mut b, &held, "copied within the texture");

            // Rows 256 bytes apart, three rows to a layer.
            let part = [2, 3, two];
            let length = 256 * 3 * two;
            let usage = BufferUsage::COPY_SRC | BufferUsage::COPY_DST;
            let buf = buffer(&mut b, length as u64, usage);
            let rows = CopyBufferTexture {
                buffer: &buf,
                offset: 0,
                row_pitch: 256,
                rows_per_layer: 3,
            };
            b.copy_texture_to_buffer(&block(&src, deep, blocks, [1, 0, one]), &rows, of(part));
            let expected = from.part([1, 0, one], part);
            let out = read_buffer(&mut b, &buf, 0, length as u64);
            for (row, want) in out.chunks(256).zip(expected.chunks(2 * size as usize)) {
                assert_eq!(&row[..want.len()], want, "{what}: copied into a buffer");
            }
            b.copy_buffer_to_texture(&rows, &block(&dst, deep, blocks, [2, 1, 0]), of(part));
            held.put([2, 1, 0], part, &expected);
            same(&mut b, &held, "copied from a buffer");

            let (corner, part) = ([1, 2, one], [3, 2, two]);
            let got = read_part(&mut b, corner, part);
            assert_eq!(got, held.part(corner, part), "{what}: a part read");
            let mut now = vec![0; got.len()];
            let source = ReadSource::Texture {
                region: block(&dst, deep, blocks, corner),
                extent: of(part),
            };
            b.read_back_now(&source, &mut now).expect("read_back_now");
            assert_eq!(now, got, "{what}: a part read now");
        }
    }
    ok(&mut b);
}

/// What a texture was last given is there for whatever comes next, whichever of its two formats a pass drew it in: a
/// back end that keeps an sRGB view's texels apart brings them together before each operation.
///
/// A pass draws a texture whole through its sRGB view; then one operation reads it, or changes one texel or one level of
/// it, and the texture's bytes and what a draw samples through the sRGB view are the newest. The channels are 0 and 1,
/// which both formats store alike.
pub fn every_operation_finds_what_an_srgb_view_drew<B: Gpu>(mut b: B) {
    const DRAWN: [u8; 4] = [255, 0, 255, 255];
    const NEW: [u8; 4] = [0, 255, 0, 255];
    const SAMPLED: &str = "
@group(0) @binding(32) var t: texture_2d<f32>;
struct Out { @builtin(position) pos: vec4<f32> }
@vertex fn vs(@location(0) p: vec2<f32>) -> Out {
    return Out(vec4<f32>(p, 0.5, 1.0));
}
@fragment fn fs(@builtin(position) p: vec4<f32>) -> @location(0) vec4<f32> {
    let at = vec2<u32>(p.xy);
    if at.y < 2u {
        return textureLoad(t, at, 0);
    }
    return textureLoad(t, at / 2u - vec2<u32>(0u, 1u), 1);
}
";
    let format = Format::Rgba8Unorm;
    let uses = FormatUse::RENDER | FormatUse::SAMPLE | FormatUse::FILTER | FormatUse::COPY_OUT;
    needs(&b, format, uses);
    needs(&b, Format::Rgba8UnormSrgb, uses);
    // What the operation changes: nothing, the texel at (1, 0) of level 0, or all of level 1.
    #[derive(Clone, Copy, Debug, PartialEq)]
    enum Changes {
        Nothing,
        Texel,
        Level,
    }
    #[derive(Clone, Copy, Debug)]
    enum Step {
        Read,
        ReadNow,
        IntoTexture,
        IntoBuffer,
        Write,
        FromTexture,
        FromBuffer,
        Mips,
        Resolve,
        ResolveInPass,
    }
    let samples = b.caps().formats.takes_samples(format, 4)
        && b.caps().formats.uses[format as usize].contains(FormatUse::RESOLVE);
    let copies = BufferUsage::COPY_SRC | BufferUsage::COPY_DST;
    let texel = buffer(&mut b, 1024, copies);
    b.write_buffer(&texel, 0, &NEW, WriteMode::Ordered);
    let both = TextureUsage::COPY_SRC | TextureUsage::COPY_DST;
    let other = texture(&mut b, format, (2, 2), 1, 1, both);
    let all = |b: &mut B, t: &B::Texture, mip: u32, bytes: [u8; 4]| {
        let side = 2 >> mip;
        let texels = bytes.repeat((side * side) as usize);
        let whole = extent(side, side, 1);
        let at = region(t, mip, 0, 0, 0);
        b.write_texture(&at, whole, &texels, 4 * side, side, WriteMode::Ordered);
    };
    let vb = vertex_buffer(&mut b, &QUAD);
    let p = program(&mut b, SAMPLED, "vs", "fs");
    let bl = blend(&mut b, opaque());
    let ds = depth_test(&mut b, None, false);
    let rs = raster(&mut b, CullMode::None);
    let vl = positions(&mut b);
    let (seen, seen_view) = rgba8_target(&mut b, 4);
    for (step, changes) in [
        (Step::Read, Changes::Nothing),
        (Step::ReadNow, Changes::Nothing),
        (Step::IntoTexture, Changes::Nothing),
        (Step::IntoBuffer, Changes::Nothing),
        (Step::Write, Changes::Texel),
        (Step::FromTexture, Changes::Texel),
        (Step::FromBuffer, Changes::Texel),
        (Step::Mips, Changes::Level),
        (Step::Resolve, Changes::Level),
        (Step::ResolveInPass, Changes::Level),
    ] {
        if matches!(step, Step::Resolve | Step::ResolveInPass) && !samples {
            continue;
        }
        let desc = TextureDesc {
            dimension: TextureDimension::D2,
            format,
            width: 2,
            height: 2,
            depth_or_layers: 1,
            mip_levels: 2,
            samples: 1,
            usage: both | TextureUsage::RENDER | TextureUsage::SAMPLE,
            cube: false,
            reinterpret: true,
        };
        let t = b.create_texture(&desc).expect("create_texture");
        let level = |b: &mut B, format, base_mip, mip_count| {
            let desc = TextureViewDesc {
                format,
                dimension: ViewDimension::D2,
                base_mip,
                mip_count,
                base_layer: 0,
                layer_count: 1,
                stencil: false,
            };
            b.create_view(&t, &desc).expect("create_view")
        };
        let srgb = Format::Rgba8UnormSrgb;
        let views = [0, 1].map(|mip| level(&mut b, srgb, mip, 1));
        let stored = level(&mut b, format, 1, 1);
        let sampled = level(&mut b, srgb, 0, 2);
        let set = b
            .create_binding_set(&[BindingEntry {
                binding: 32,
                stages: StageSet::FRAGMENT,
                resource: BindingResource::Texture(&sampled),
            }])
            .expect("create_binding_set");
        // Twice, so that the second round finds the two formats' texels as the first left them.
        for round in 0..2 {
            let what = format!("{step:?}, round {round}");
            all(&mut b, &t, 0, [9; 4]);
            all(&mut b, &t, 1, [9; 4]);
            all(&mut b, &other, 0, NEW);
            for v in &views {
                let drawn = f32_bits([1.0, 0.0, 1.0, 1.0]);
                b.begin_pass(&color_pass::<B>(v, LoadOp::Clear(drawn)));
                b.end_pass();
            }
            let (whole, one) = (extent(2, 2, 1), extent(1, 1, 1));
            let at = region::<B>(&t, 0, 0, 1, 0);
            let rows = CopyBufferTexture {
                buffer: &texel,
                offset: 0,
                row_pitch: 256,
                rows_per_layer: 1,
            };
            match step {
                Step::Read => {
                    let got = read_texture(&mut b, region(&t, 0, 0, 0, 0), whole, 4);
                    assert_eq!(got, DRAWN.repeat(4), "{what}");
                }
                Step::ReadNow => {
                    let mut got = [0; 16];
                    let source = ReadSource::Texture {
                        region: region(&t, 0, 0, 0, 0),
                        extent: whole,
                    };
                    b.read_back_now(&source, &mut got).expect("read_back_now");
                    assert_eq!(got[..], DRAWN.repeat(4), "{what}");
                }
                Step::IntoTexture => {
                    b.copy_texture(&region(&t, 0, 0, 0, 0), &region(&other, 0, 0, 0, 0), whole);
                    let got = read_texture(&mut b, region(&other, 0, 0, 0, 0), whole, 4);
                    assert_eq!(got, DRAWN.repeat(4), "{what}");
                }
                Step::IntoBuffer => {
                    let out = CopyBufferTexture {
                        offset: 512,
                        ..rows
                    };
                    b.copy_texture_to_buffer(&at, &out, one);
                    let got = read_buffer(&mut b, &texel, 512, 4);
                    assert_eq!(got, DRAWN, "{what}");
                }
                Step::Write => b.write_texture(&at, one, &NEW, 4, 1, WriteMode::Ordered),
                Step::FromTexture => b.copy_texture(&region(&other, 0, 0, 0, 0), &at, one),
                Step::FromBuffer => b.copy_buffer_to_texture(&rows, &at, one),
                Step::Mips => {
                    // Level 1 as stored holds another colour, so that the averages of level 0 are seen to arrive.
                    all(&mut b, &t, 0, NEW);
                    b.begin_pass(&color_pass::<B>(
                        &views[0],
                        LoadOp::Clear(f32_bits([0.0, 1.0, 0.0, 1.0])),
                    ));
                    b.end_pass();
                    b.generate_mips(&t, &desc, format, 1..2, 0..1)
                        .expect("generate_mips");
                    b.begin_pass(&color_pass::<B>(
                        &views[0],
                        LoadOp::Clear(f32_bits([1.0, 0.0, 1.0, 1.0])),
                    ));
                    b.end_pass();
                }
                Step::Resolve | Step::ResolveInPass => {
                    let ms = b
                        .create_texture(&TextureDesc {
                            width: 1,
                            height: 1,
                            mip_levels: 1,
                            samples: 4,
                            usage: TextureUsage::RENDER | TextureUsage::COPY_SRC,
                            reinterpret: false,
                            ..desc
                        })
                        .expect("create_texture");
                    let mv = view(&mut b, &ms, format);
                    let new = LoadOp::Clear(f32_bits([0.0, 1.0, 0.0, 1.0]));
                    let mut pass = color_pass::<B>(&mv, new);
                    if let (Step::ResolveInPass, Some(c)) = (step, &mut pass.colors[0]) {
                        c.resolve = Some(&stored);
                    }
                    b.begin_pass(&pass);
                    b.end_pass();
                    if matches!(step, Step::Resolve) {
                        b.resolve(&region(&ms, 0, 0, 0, 0), &region(&t, 1, 0, 0, 0), format);
                    }
                }
            }
            let mut level0 = DRAWN.repeat(4);
            if changes == Changes::Texel {
                level0[4..8].copy_from_slice(&NEW);
            }
            let level1 = match changes {
                Changes::Level => NEW,
                _ => DRAWN,
            };
            // First as a draw samples both levels through the sRGB view, then the bytes.
            let streams = [Some(VertexBinding {
                buffer: &vb,
                offset: 0,
            })];
            let vp = viewport(4, 4);
            let strip = Topology::TriangleStrip;
            let fixed = call(&p, &bl, &ds, &rs, &vl, &streams, &vp, strip, vertices(0, 4));
            let drawn = DrawCall {
                bindings: [Some(&set), None, None, None],
                ..fixed
            };
            let pass = color_pass::<B>(&seen_view, LoadOp::Clear([0; 4]));
            pass_of(&mut b, &pass, &[drawn]);
            let got = read_texture(&mut b, region(&seen, 0, 0, 0, 0), extent(2, 2, 1), 4);
            assert_eq!(got, level0, "{what}: level 0 through the view");
            let got = read_texture(&mut b, region(&seen, 0, 0, 0, 2), extent(1, 1, 1), 4);
            assert_eq!(got, level1, "{what}: level 1 through the view");
            let got = read_texture(&mut b, region(&t, 0, 0, 0, 0), whole, 4);
            assert_eq!(got, level0, "{what}: level 0");
            let got = read_texture(&mut b, region(&t, 1, 0, 0, 0), one, 4);
            assert_eq!(got, level1, "{what}: level 1");
            ok(&mut b);
        }
    }
}

/// One buffer of positions, indices and a uniform colour is whole to each of its uses, whichever way each part got there:
/// written by the host, or copied from a buffer of indices alone, from a buffer of vertices alone, or from a texture, of
/// bytes read as fractions or as integers. A back end that keeps the indices apart brings the parts together before each use.
///
/// Every order of three such writes is drawn from (the draw reads all three parts and covers its target in the colour),
/// and the buffer is read back whole, itself and copied into a buffer of indices, one of vertices, and each texture. Then a
/// colour written each way is the first thing taken from its buffer: as the uniform block of a draw that reads nothing
/// else of it, or by a copy; and so are positions, as the stream of a draw.
pub fn a_buffer_of_every_use_is_whole_to_each_of_them<B: Gpu>(mut b: B) {
    const COLOURED: &str = "
@group(0) @binding(0) var<uniform> colour: vec4<f32>;
@vertex fn vs(@location(0) p: vec2<f32>) -> @builtin(position) vec4<f32> {
    return vec4<f32>(p, 0.5, 1.0);
}
@fragment fn fs() -> @location(0) vec4<f32> {
    return colour;
}
";
    /// Where the indices and the colour are; the positions are at 0. Every part is 64 bytes.
    const INDICES: u64 = 64;
    const COLOUR: u64 = 256;
    const SIZE: u64 = 320;
    #[derive(Clone, Copy, Debug, PartialEq)]
    enum By {
        Host,
        Indices,
        Vertices,
        Fractions,
        Integers,
    }
    use By::*;
    let copies = BufferUsage::COPY_SRC | BufferUsage::COPY_DST;
    let every = copies | BufferUsage::INDEX | BufferUsage::VERTEX | BufferUsage::UNIFORM;
    let of_indices = buffer(&mut b, SIZE, copies | BufferUsage::INDEX);
    let of_vertices = buffer(&mut b, SIZE, copies | BufferUsage::VERTEX);
    let formats = [Format::Rgba8Unorm, Format::Rgba8Uint];
    for format in formats {
        needs(&b, format, FormatUse::COPY_OUT);
    }
    let usage = TextureUsage::COPY_SRC | TextureUsage::COPY_DST;
    let [fractions, integers] = formats.map(|f| texture(&mut b, f, (16, 1), 1, 1, usage));
    let texels = |kind| {
        if kind == Fractions {
            &fractions
        } else {
            &integers
        }
    };
    let (target, tv) = rgba8_target(&mut b, 2);
    let p = program(&mut b, COLOURED, "vs", "fs");
    let bl = blend(&mut b, opaque());
    let ds = depth_test(&mut b, None, false);
    let rs = raster(&mut b, CullMode::None);
    let vl = positions(&mut b);
    let padded = |mut bytes: Vec<u8>, with: u8| {
        bytes.resize(64, with);
        bytes
    };
    let put = |b: &mut B, to: &B::Buffer, at: u64, bytes: &[u8], by: By| match by {
        Host => b.write_buffer(to, at, bytes, WriteMode::Ordered),
        Indices | Vertices => {
            let from = if by == Indices {
                &of_indices
            } else {
                &of_vertices
            };
            b.write_buffer(from, 0, bytes, WriteMode::Ordered);
            b.copy_buffer(from, 0, to, at, 64);
        }
        Fractions | Integers => {
            let line = extent(16, 1, 1);
            let whole = region(texels(by), 0, 0, 0, 0);
            b.write_texture(&whole, line, bytes, 64, 1, WriteMode::Ordered);
            let rows = CopyBufferTexture {
                buffer: to,
                offset: at,
                row_pitch: 256,
                rows_per_layer: 1,
            };
            b.copy_texture_to_buffer(&whole, &rows, line);
        }
    };
    let ways = [Host, Indices, Vertices, Fractions, Integers];
    for case in 0..125usize {
        let by = [ways[case % 5], ways[case / 5 % 5], ways[case / 25]];
        let what = format!("positions, indices and colour by {by:?}");
        let one = buffer(&mut b, SIZE, every);
        // Before them, positions far off the target, indices of the first vertex alone, and black.
        let far = [floats(&[9.0; 16]), vec![0; 192], floats(&[0.0; 16])].concat();
        b.write_buffer(&one, 0, &far, WriteMode::Ordered);
        // The order of the parts turns with the case.
        let parts = [
            (0, padded(floats(&QUAD), 0)),
            (
                INDICES,
                padded(vec![2, 0, 0, 0, 1, 0, 0, 0, 3, 0, 0, 0, 0], 0),
            ),
            (COLOUR, padded(floats(&[1.0, 0.0, 1.0, 1.0]), 7)),
        ];
        let mut want = far;
        for turn in 0..3 {
            let k = (turn + case) % 3;
            let (at, bytes) = &parts[k];
            put(&mut b, &one, *at, bytes, by[k]);
            want[*at as usize..][..64].copy_from_slice(bytes);
        }
        let set = b
            .create_binding_set(&[BindingEntry {
                binding: 0,
                stages: StageSet::FRAGMENT,
                resource: BindingResource::UniformBuffer(BufferRange {
                    buffer: &one,
                    offset: COLOUR,
                    size: 16,
                }),
            }])
            .expect("create_binding_set");
        let streams = [Some(VertexBinding {
            buffer: &one,
            offset: 0,
        })];
        let vp = viewport(2, 2);
        let range = DrawRange::Indexed {
            first: 0,
            count: 6,
            base_vertex: 0,
            first_instance: 0,
            instances: 1,
        };
        // Vertices 2, 1, 3 and 0, 0, 0: the lower right half, whose far corner is pixel (1, 1).
        let list = Topology::TriangleList;
        let fixed = call(&p, &bl, &ds, &rs, &vl, &streams, &vp, list, range);
        let drawn = DrawCall {
            bindings: [Some(&set), None, None, None],
            index: Some(IndexBinding {
                buffer: &one,
                offset: INDICES,
                format: IndexFormat::U32,
            }),
            ..fixed
        };
        pass_of(
            &mut b,
            &color_pass::<B>(&tv, LoadOp::Clear([0; 4])),
            &[drawn],
        );
        let got = read_texture(&mut b, region(&target, 0, 0, 1, 1), extent(1, 1, 1), 4);
        assert_eq!(got, [255, 0, 255, 255], "{what}: the draw");
        // One reader a case comes first, so that each finds the parts as the draw left them.
        for turn in 0..5 {
            let reader = ways[(turn + case / 5) % 5];
            let got = match reader {
                Host => read_buffer(&mut b, &one, 0, SIZE),
                Indices | Vertices => {
                    let into = if reader == Indices {
                        &of_indices
                    } else {
                        &of_vertices
                    };
                    b.copy_buffer(&one, 0, into, 0, SIZE);
                    read_buffer(&mut b, into, 0, SIZE)
                }
                Fractions | Integers => {
                    let line = extent(16, 1, 1);
                    let whole = region(texels(reader), 0, 0, 0, 0);
                    let mut got = Vec::new();
                    for part in 0..SIZE / 64 {
                        let rows = CopyBufferTexture {
                            buffer: &one,
                            offset: 64 * part,
                            row_pitch: 256,
                            rows_per_layer: 1,
                        };
                        b.copy_buffer_to_texture(&rows, &whole, line);
                        got.extend(read_texture(
                            &mut b,
                            region(texels(reader), 0, 0, 0, 0),
                            line,
                            4,
                        ));
                    }
                    got
                }
            };
            assert_eq!(got, want, "{what}: read by {reader:?}");
        }
        ok(&mut b);
    }
    let corners = vertex_buffer(&mut b, &QUAD);
    let colour = padded(floats(&[0.0, 1.0, 1.0, 1.0]), 7);
    for (by, reader) in ways
        .into_iter()
        .flat_map(|by| ways.map(|reader| (by, reader)))
    {
        let what = format!("a colour by {by:?}");
        let one = buffer(&mut b, SIZE, every);
        b.write_buffer(&one, 0, &[0; SIZE as usize], WriteMode::Ordered);
        put(&mut b, &one, 0, &colour, by);
        match reader {
            Host => {
                let set = b
                    .create_binding_set(&[BindingEntry {
                        binding: 0,
                        stages: StageSet::FRAGMENT,
                        resource: BindingResource::UniformBuffer(BufferRange {
                            buffer: &one,
                            offset: 0,
                            size: 16,
                        }),
                    }])
                    .expect("create_binding_set");
                let streams = [Some(VertexBinding {
                    buffer: &corners,
                    offset: 0,
                })];
                let vp = viewport(2, 2);
                let strip = Topology::TriangleStrip;
                let range = vertices(0, 4);
                let drawn = DrawCall {
                    bindings: [Some(&set), None, None, None],
                    ..call(&p, &bl, &ds, &rs, &vl, &streams, &vp, strip, range)
                };
                let pass = color_pass::<B>(&tv, LoadOp::Clear([0; 4]));
                pass_of(&mut b, &pass, &[drawn]);
                let got = read_texture(&mut b, region(&target, 0, 0, 0, 0), extent(2, 2, 1), 4);
                assert_eq!(got, [0, 255, 255, 255].repeat(4), "{what}: drawn");
            }
            Indices | Vertices => {
                let into = if reader == Indices {
                    &of_indices
                } else {
                    &of_vertices
                };
                b.copy_buffer(&one, 0, into, 0, 64);
                let got = read_buffer(&mut b, into, 0, 64);
                assert_eq!(got, colour, "{what}: copied into {reader:?}");
            }
            Fractions | Integers => {
                let line = extent(16, 1, 1);
                let rows = CopyBufferTexture {
                    buffer: &one,
                    offset: 0,
                    row_pitch: 256,
                    rows_per_layer: 1,
                };
                b.copy_buffer_to_texture(&rows, &region(texels(reader), 0, 0, 0, 0), line);
                let got = read_texture(&mut b, region(texels(reader), 0, 0, 0, 0), line, 4);
                assert_eq!(got, colour, "{what}: copied into {reader:?}");
            }
        }
        ok(&mut b);
    }
    let plain = buffer(&mut b, 256, BufferUsage::UNIFORM | BufferUsage::COPY_DST);
    b.write_buffer(&plain, 0, &colour, WriteMode::Ordered);
    let set = b
        .create_binding_set(&[BindingEntry {
            binding: 0,
            stages: StageSet::FRAGMENT,
            resource: BindingResource::UniformBuffer(BufferRange {
                buffer: &plain,
                offset: 0,
                size: 16,
            }),
        }])
        .expect("create_binding_set");
    for by in ways {
        let one = buffer(&mut b, SIZE, every);
        b.write_buffer(&one, 0, &[0; SIZE as usize], WriteMode::Ordered);
        put(&mut b, &one, 0, &padded(floats(&QUAD), 0), by);
        let streams = [Some(VertexBinding {
            buffer: &one,
            offset: 0,
        })];
        let vp = viewport(2, 2);
        let strip = Topology::TriangleStrip;
        let range = vertices(0, 4);
        let drawn = DrawCall {
            bindings: [Some(&set), None, None, None],
            ..call(&p, &bl, &ds, &rs, &vl, &streams, &vp, strip, range)
        };
        let pass = color_pass::<B>(&tv, LoadOp::Clear([0; 4]));
        pass_of(&mut b, &pass, &[drawn]);
        let got = read_texture(&mut b, region(&target, 0, 0, 0, 0), extent(2, 2, 1), 4);
        assert_eq!(got, [0, 255, 255, 255].repeat(4), "positions by {by:?}");
        ok(&mut b);
    }
}

/// A draw reads the size of a 3D texture of one texel, the first size it reads: (1, 1, 1).
pub fn a_draw_reads_the_size_of_a_one_texel_texture<B: Gpu>(mut b: B) {
    const SIZE: &str = "
@group(0) @binding(0) var t: texture_3d<f32>;
struct Out { @builtin(position) pos: vec4<f32> }
@vertex fn vs(@location(0) p: vec2<f32>, @location(1) v: f32) -> Out {
    return Out(vec4<f32>(p, 0.5, 1.0));
}
@fragment fn fs() -> @location(0) vec4<u32> {
    return vec4<u32>(textureDimensions(t, 0), 7u);
}
";
    needs(
        &b,
        Format::Rgba8Uint,
        FormatUse::RENDER | FormatUse::COPY_OUT,
    );
    let target = texture(
        &mut b,
        Format::Rgba8Uint,
        (1, 1),
        1,
        1,
        TextureUsage::RENDER | TextureUsage::COPY_SRC,
    );
    let tv = view(&mut b, &target, Format::Rgba8Uint);
    let t = b
        .create_texture(&TextureDesc {
            dimension: TextureDimension::D3,
            format: Format::Rgba8Unorm,
            width: 1,
            height: 1,
            depth_or_layers: 1,
            mip_levels: 1,
            samples: 1,
            usage: TextureUsage::SAMPLE,
            cube: false,
            reinterpret: false,
        })
        .expect("create_texture");
    let v = b
        .create_view(
            &t,
            &TextureViewDesc {
                format: Format::Rgba8Unorm,
                dimension: ViewDimension::D3,
                base_mip: 0,
                mip_count: 1,
                base_layer: 0,
                layer_count: 1,
                stencil: false,
            },
        )
        .expect("create_view");
    let set = b
        .create_binding_set(&[BindingEntry {
            binding: 0,
            stages: StageSet::FRAGMENT,
            resource: BindingResource::Texture(&v),
        }])
        .expect("create_binding_set");
    let p = program(&mut b, SIZE, "vs", "fs");
    let bl = blend(&mut b, opaque());
    let ds = depth_test(&mut b, None, false);
    let rs = raster(&mut b, CullMode::None);
    let vl = positions_and_values(&mut b);
    let vp = viewport(1, 1);
    let vb = vertex_buffer(&mut b, &column_quads(1, &[(0, 1, 0.0, false)]));
    let streams = [Some(VertexBinding {
        buffer: &vb,
        offset: 0,
    })];
    let draw = DrawCall {
        bindings: [Some(&set), None, None, None],
        ..call(
            &p,
            &bl,
            &ds,
            &rs,
            &vl,
            &streams,
            &vp,
            Topology::TriangleStrip,
            vertices(0, 4),
        )
    };
    pass_of(
        &mut b,
        &color_pass::<B>(&tv, LoadOp::Clear([0; 4])),
        &[draw],
    );
    let got = read_texture(&mut b, region(&target, 0, 0, 0, 0), extent(1, 1, 1), 4);
    assert_eq!(got, [1, 1, 1, 7]);
    ok(&mut b);
}

/// A draw reads the size and layer count of a 2D array of one texel and one layer as WebGPU defines
/// them (`textureDimensions` 1 by 1, `textureNumLayers` 1), the first draw of its program as any
/// other. Viewing a texture of one layer as an array takes `TEXTURE_VIEWS`; without it no such view
/// is made, and there is nothing to read.
pub fn a_draw_reads_the_layers_of_a_one_layer_array<B: Gpu>(mut b: B) {
    if !b.caps().features.contains(Features::TEXTURE_VIEWS) {
        return;
    }
    const SIZE: &str = "
@group(0) @binding(0) var t: texture_2d_array<f32>;
struct Out { @builtin(position) pos: vec4<f32> }
@vertex fn vs(@location(0) p: vec2<f32>, @location(1) v: f32) -> Out {
    return Out(vec4<f32>(p, 0.5, 1.0));
}
@fragment fn fs() -> @location(0) vec4<u32> {
    return vec4<u32>(textureDimensions(t, 0), textureNumLayers(t), 7u);
}
";
    needs(
        &b,
        Format::Rgba8Uint,
        FormatUse::RENDER | FormatUse::COPY_OUT,
    );
    let target = texture(
        &mut b,
        Format::Rgba8Uint,
        (1, 1),
        1,
        1,
        TextureUsage::RENDER | TextureUsage::COPY_SRC,
    );
    let tv = view(&mut b, &target, Format::Rgba8Uint);
    let t = b
        .create_texture(&TextureDesc {
            dimension: TextureDimension::D2,
            format: Format::Rgba8Unorm,
            width: 1,
            height: 1,
            depth_or_layers: 1,
            mip_levels: 1,
            samples: 1,
            usage: TextureUsage::SAMPLE,
            cube: false,
            reinterpret: false,
        })
        .expect("create_texture");
    let v = b
        .create_view(
            &t,
            &TextureViewDesc {
                format: Format::Rgba8Unorm,
                dimension: ViewDimension::D2Array,
                base_mip: 0,
                mip_count: 1,
                base_layer: 0,
                layer_count: 1,
                stencil: false,
            },
        )
        .expect("create_view");
    let set = b
        .create_binding_set(&[BindingEntry {
            binding: 0,
            stages: StageSet::FRAGMENT,
            resource: BindingResource::Texture(&v),
        }])
        .expect("create_binding_set");
    let p = program(&mut b, SIZE, "vs", "fs");
    let bl = blend(&mut b, opaque());
    let ds = depth_test(&mut b, None, false);
    let rs = raster(&mut b, CullMode::None);
    let vl = positions_and_values(&mut b);
    let vp = viewport(1, 1);
    let vb = vertex_buffer(&mut b, &column_quads(1, &[(0, 1, 0.0, false)]));
    let streams = [Some(VertexBinding {
        buffer: &vb,
        offset: 0,
    })];
    let draw = DrawCall {
        bindings: [Some(&set), None, None, None],
        ..call(
            &p,
            &bl,
            &ds,
            &rs,
            &vl,
            &streams,
            &vp,
            Topology::TriangleStrip,
            vertices(0, 4),
        )
    };
    pass_of(
        &mut b,
        &color_pass::<B>(&tv, LoadOp::Clear([0; 4])),
        &[draw],
    );
    let got = read_texture(&mut b, region(&target, 0, 0, 0, 0), extent(1, 1, 1), 4);
    assert_eq!(got, [1, 1, 1, 7]);
    ok(&mut b);
}

/// Draws reading the sizes of texture arrays that each differ from the one before in one dimension.
pub fn each_draw_reads_each_dimension_of_its_own_texture<B: Gpu>(mut b: B) {
    // Four `rgba8unorm` 2D arrays of (width, height, layers) (3, 2, 2), (4, 2, 2), (4, 3, 2) and (4, 3, 3), each
    // read by its own draw into its own column of an `rgba8uint` target: the draw writes the array's
    // `textureDimensions` and `textureNumLayers` (WebGPU: the view's first level and its layers), so each
    // column holds its array's three sizes and 1.
    const SIZES: &str = "
@group(0) @binding(0) var t: texture_2d_array<f32>;
struct Out { @builtin(position) pos: vec4<f32> }
@vertex fn vs(@location(0) p: vec2<f32>, @location(1) v: f32) -> Out {
    return Out(vec4<f32>(p, 0.5, 1.0));
}
@fragment fn fs() -> @location(0) vec4<u32> {
    return vec4<u32>(textureDimensions(t, 0), textureNumLayers(t), 1u);
}
";
    let sizes: [[u32; 3]; 4] = [[3, 2, 2], [4, 2, 2], [4, 3, 2], [4, 3, 3]];
    let n = sizes.len() as u32;
    needs(
        &b,
        Format::Rgba8Uint,
        FormatUse::RENDER | FormatUse::COPY_OUT,
    );
    let target = texture(
        &mut b,
        Format::Rgba8Uint,
        (n, n),
        1,
        1,
        TextureUsage::RENDER | TextureUsage::COPY_SRC,
    );
    let tv = view(&mut b, &target, Format::Rgba8Uint);
    let sets: Vec<_> = sizes
        .iter()
        .map(|s| {
            let t = texture(
                &mut b,
                Format::Rgba8Unorm,
                (s[0], s[1]),
                s[2],
                1,
                TextureUsage::SAMPLE,
            );
            let v = b
                .create_view(
                    &t,
                    &TextureViewDesc {
                        format: Format::Rgba8Unorm,
                        dimension: ViewDimension::D2Array,
                        base_mip: 0,
                        mip_count: 1,
                        base_layer: 0,
                        layer_count: s[2],
                        stencil: false,
                    },
                )
                .expect("create_view");
            b.create_binding_set(&[BindingEntry {
                binding: 0,
                stages: StageSet::FRAGMENT,
                resource: BindingResource::Texture(&v),
            }])
            .expect("create_binding_set")
        })
        .collect();
    let p = program(&mut b, SIZES, "vs", "fs");
    let bl = blend(&mut b, opaque());
    let ds = depth_test(&mut b, None, false);
    let rs = raster(&mut b, CullMode::None);
    let vl = positions_and_values(&mut b);
    let vp = viewport(n, n);
    let quads: Vec<_> = (0..n).map(|c| (c, c + 1, 0.0, false)).collect();
    let vb = vertex_buffer(&mut b, &column_quads(n, &quads));
    let streams = [Some(VertexBinding {
        buffer: &vb,
        offset: 0,
    })];
    let calls: Vec<_> = sets
        .iter()
        .enumerate()
        .map(|(i, set)| DrawCall {
            bindings: [Some(set), None, None, None],
            ..call(
                &p,
                &bl,
                &ds,
                &rs,
                &vl,
                &streams,
                &vp,
                Topology::TriangleStrip,
                vertices(4 * i as u32, 4),
            )
        })
        .collect();
    pass_of(&mut b, &color_pass::<B>(&tv, LoadOp::Clear([0; 4])), &calls);
    let got = read_texture(&mut b, region(&target, 0, 0, 0, 0), extent(n, n, 1), 4);
    let want = picture(n, |x, _| {
        let s = sizes[x as usize];
        [s[0] as u8, s[1] as u8, s[2] as u8, 1]
    });
    assert_eq!(got, want);
    ok(&mut b);
}

/// A view from level 1 reads its sizes from that level on: of a 3D texture, its depth halved with
/// its width and height; of a 2D array, its layers kept.
pub fn a_view_from_a_later_level_reads_that_levels_dimensions<B: Gpu>(mut b: B) {
    // A 3D `rgba8unorm` texture of 8 by 4 by 4 and a 2D array of 8 by 6 with 3 layers, each of three
    // levels, read through views of levels 1 and 2 (of every layer, which needs no
    // `TEXTURE_VIEWS`). WebGPU's `textureDimensions` at a view's level 0 is the texture's level 1:
    // (4, 2, 2) and (4, 3); at its level 1, the texture's level 2: width 2, height 1. The first draw
    // writes (4, 2, 2, 2), the second (4, 3, 3, 1): the array's sizes, its layers, then its height
    // at the view's level 1.
    const READ: &str = "
@group(0) @binding(0) var t3: texture_3d<f32>;
@group(0) @binding(1) var ta: texture_2d_array<f32>;
struct Out { @builtin(position) pos: vec4<f32> }
@vertex fn vs(@location(0) p: vec2<f32>, @location(1) v: f32) -> Out {
    return Out(vec4<f32>(p, 0.5, 1.0));
}
@fragment fn volume() -> @location(0) vec4<u32> {
    return vec4<u32>(textureDimensions(t3, 0), textureDimensions(t3, 1).x);
}
@fragment fn layers() -> @location(0) vec4<u32> {
    return vec4<u32>(textureDimensions(ta, 0), textureNumLayers(ta), textureDimensions(ta, 1).y);
}
";
    needs(
        &b,
        Format::Rgba8Uint,
        FormatUse::RENDER | FormatUse::COPY_OUT,
    );
    let target = texture(
        &mut b,
        Format::Rgba8Uint,
        (2, 1),
        1,
        1,
        TextureUsage::RENDER | TextureUsage::COPY_SRC,
    );
    let tv = view(&mut b, &target, Format::Rgba8Uint);
    let volume = b
        .create_texture(&TextureDesc {
            dimension: TextureDimension::D3,
            format: Format::Rgba8Unorm,
            width: 8,
            height: 4,
            depth_or_layers: 4,
            mip_levels: 3,
            samples: 1,
            usage: TextureUsage::SAMPLE,
            cube: false,
            reinterpret: false,
        })
        .expect("create_texture");
    let array = texture(
        &mut b,
        Format::Rgba8Unorm,
        (8, 6),
        3,
        3,
        TextureUsage::SAMPLE,
    );
    let later = |dimension, base_layer, layer_count| TextureViewDesc {
        format: Format::Rgba8Unorm,
        dimension,
        base_mip: 1,
        mip_count: 2,
        base_layer,
        layer_count,
        stencil: false,
    };
    let vv = b
        .create_view(&volume, &later(ViewDimension::D3, 0, 1))
        .expect("create_view");
    let va = b
        .create_view(&array, &later(ViewDimension::D2Array, 0, 3))
        .expect("create_view");
    let set = |b: &mut B, binding, v| {
        b.create_binding_set(&[BindingEntry {
            binding,
            stages: StageSet::FRAGMENT,
            resource: BindingResource::Texture(v),
        }])
        .expect("create_binding_set")
    };
    let sets = [set(&mut b, 0, &vv), set(&mut b, 1, &va)];
    let programs = [
        program(&mut b, READ, "vs", "volume"),
        program(&mut b, READ, "vs", "layers"),
    ];
    let bl = blend(&mut b, opaque());
    let ds = depth_test(&mut b, None, false);
    let rs = raster(&mut b, CullMode::None);
    let vl = positions_and_values(&mut b);
    let vp = viewport(2, 1);
    let vb = vertex_buffer(
        &mut b,
        &column_quads(2, &[(0, 1, 0.0, false), (1, 2, 0.0, false)]),
    );
    let streams = [Some(VertexBinding {
        buffer: &vb,
        offset: 0,
    })];
    let calls: Vec<_> = sets
        .iter()
        .zip(&programs)
        .enumerate()
        .map(|(i, (set, p))| DrawCall {
            bindings: [Some(set), None, None, None],
            ..call(
                p,
                &bl,
                &ds,
                &rs,
                &vl,
                &streams,
                &vp,
                Topology::TriangleStrip,
                vertices(4 * i as u32, 4),
            )
        })
        .collect();
    pass_of(&mut b, &color_pass::<B>(&tv, LoadOp::Clear([0; 4])), &calls);
    let got = read_texture(&mut b, region(&target, 0, 0, 0, 0), extent(2, 1, 1), 4);
    assert_eq!(got, [4, 2, 2, 2, 4, 3, 3, 1]);
    ok(&mut b);
}

/// A sample takes its sampler's levels of detail. A 2 by 2 `rgba8unorm` texture of two levels holds
/// red at level 0 and green at level 1; a draw samples it at level 0, which WebGPU clamps to the
/// sampler's range (`lodMinClamp`, `lodMaxClamp`): from 1, it reads level 1 (green); from 0 to 0,
/// level 0 (red).
pub fn a_sample_takes_its_samplers_levels_of_detail<B: Gpu>(mut b: B) {
    const SAMPLE: &str = "
@group(0) @binding(32) var t: texture_2d<f32>;
@group(0) @binding(16) var s: sampler;
struct Out { @builtin(position) pos: vec4<f32> }
@vertex fn vs(@location(0) p: vec2<f32>) -> Out {
    return Out(vec4<f32>(p, 0.5, 1.0));
}
@fragment fn fs() -> @location(0) vec4<f32> {
    return textureSampleLevel(t, s, vec2<f32>(0.25, 0.25), 0.0);
}
";
    let f = Format::Rgba8Unorm;
    needs(&b, f, FormatUse::SAMPLE);
    let t = texture(
        &mut b,
        f,
        (2, 2),
        1,
        2,
        TextureUsage::SAMPLE | TextureUsage::COPY_DST,
    );
    for (mip, texel) in [(0, [255, 0, 0, 255]), (1, [0, 255, 0, 255])] {
        let side = 2 >> mip;
        b.write_texture(
            &region(&t, mip, 0, 0, 0),
            extent(side, side, 1),
            &texel.repeat((side * side) as usize),
            4 * side,
            side,
            WriteMode::Ordered,
        );
    }
    let v = b
        .create_view(
            &t,
            &TextureViewDesc {
                format: f,
                dimension: ViewDimension::D2,
                base_mip: 0,
                mip_count: 2,
                base_layer: 0,
                layer_count: 1,
                stencil: false,
            },
        )
        .expect("create_view");
    let (target, tv) = rgba8_target(&mut b, 1);
    let quad = vertex_buffer(&mut b, &QUAD);
    let p = program(&mut b, SAMPLE, "vs", "fs");
    let bl = blend(&mut b, opaque());
    let ds = depth_test(&mut b, None, false);
    let rs = raster(&mut b, CullMode::None);
    let vl = positions(&mut b);
    let vp = viewport(1, 1);
    let streams = [Some(VertexBinding {
        buffer: &quad,
        offset: 0,
    })];
    for (lod, want) in [
        ([1.0f32, 32.0], [0, 255, 0, 255]),
        ([0.0, 0.0], [255, 0, 0, 255]),
    ] {
        let sampler = b
            .create_sampler(&SamplerDesc {
                min: Filter::Nearest,
                mag: Filter::Nearest,
                mip: Filter::Nearest,
                address: [AddressMode::Clamp; 3],
                lod_range: lod.map(f32::to_bits),
                anisotropy: 1,
                compare: None,
                border: BorderColor::TransparentBlack,
            })
            .expect("create_sampler");
        let set = b
            .create_binding_set(&[
                BindingEntry {
                    binding: 16,
                    stages: StageSet::FRAGMENT,
                    resource: BindingResource::Sampler(&sampler),
                },
                BindingEntry {
                    binding: 32,
                    stages: StageSet::FRAGMENT,
                    resource: BindingResource::Texture(&v),
                },
            ])
            .expect("create_binding_set");
        b.begin_pass(&color_pass::<B>(&tv, LoadOp::Clear([0; 4])));
        b.draw(&DrawCall {
            bindings: [Some(&set), None, None, None],
            ..call(
                &p,
                &bl,
                &ds,
                &rs,
                &vl,
                &streams,
                &vp,
                Topology::TriangleStrip,
                vertices(0, 4),
            )
        });
        b.end_pass();
        let got = read_texture(&mut b, region(&target, 0, 0, 0, 0), extent(1, 1, 1), 4);
        assert_eq!(got, want, "levels of detail {lod:?}");
    }
    ok(&mut b);
}

/// A view of level 1 loaded by one draw, then sampled by the next beside another texture, reads level 1 both times.
pub fn a_view_loaded_then_sampled_beside_another_texture_reads_its_own_level<B: Gpu>(mut b: B) {
    // Texture V holds red at level 0 and green at level 1; a view of its level 1 alone is read with
    // texture X by the first draw (V loaded, X sampled) and with Y by the second (V sampled, Y loaded).

    // X and Y hold blue 64 and 192. WebGPU reads a view's own levels whether it is loaded or sampled, so
    // the draws write (0, 255, 64, 255) and (0, 255, 192, 255) into their columns.
    const READ: &str = "
@group(0) @binding(32) var a: texture_2d<f32>;
@group(0) @binding(33) var v: texture_2d<f32>;
@group(0) @binding(16) var s: sampler;
struct Out { @builtin(position) pos: vec4<f32> }
@vertex fn vs(@location(0) p: vec2<f32>, @location(1) x: f32) -> Out {
    return Out(vec4<f32>(p, 0.5, 1.0));
}
@fragment fn loaded() -> @location(0) vec4<f32> {
    let c = textureLoad(v, vec2<i32>(0, 0), 0);
    return vec4<f32>(c.r, c.g, textureSampleLevel(a, s, vec2<f32>(0.5, 0.5), 0.0).b, 1.0);
}
@fragment fn sampled() -> @location(0) vec4<f32> {
    let c = textureSampleLevel(v, s, vec2<f32>(0.5, 0.5), 0.0);
    return vec4<f32>(c.r, c.g, textureLoad(a, vec2<i32>(0, 0), 0).b, 1.0);
}
";
    let n: u32 = 2;
    needs(&b, Format::Rgba8Unorm, FormatUse::SAMPLE);
    let usage = TextureUsage::SAMPLE | TextureUsage::COPY_DST;
    let filled = |b: &mut B, side: u32, mips: u32, levels: &[[u8; 4]]| {
        let t = texture(b, Format::Rgba8Unorm, (side, side), 1, mips, usage);
        for (mip, texel) in levels.iter().enumerate() {
            let w = side >> mip;
            b.write_texture(
                &region(&t, mip as u32, 0, 0, 0),
                extent(w, w, 1),
                &texel.repeat((w * w) as usize),
                4 * w,
                w,
                WriteMode::Ordered,
            );
        }
        t
    };
    let tv = filled(&mut b, 2, 2, &[[255, 0, 0, 255], [0, 255, 0, 255]]);
    let tx = filled(&mut b, 1, 1, &[[0, 0, 64, 255]]);
    let ty = filled(&mut b, 1, 1, &[[0, 0, 192, 255]]);
    let level_one = b
        .create_view(
            &tv,
            &TextureViewDesc {
                format: Format::Rgba8Unorm,
                dimension: ViewDimension::D2,
                base_mip: 1,
                mip_count: 1,
                base_layer: 0,
                layer_count: 1,
                stencil: false,
            },
        )
        .expect("create_view");
    let vx = view(&mut b, &tx, Format::Rgba8Unorm);
    let vy = view(&mut b, &ty, Format::Rgba8Unorm);
    let sampler = b
        .create_sampler(&SamplerDesc {
            min: Filter::Nearest,
            mag: Filter::Nearest,
            mip: Filter::Nearest,
            address: [AddressMode::Clamp; 3],
            lod_range: [0.0f32.to_bits(), 32.0f32.to_bits()],
            anisotropy: 1,
            compare: None,
            border: BorderColor::TransparentBlack,
        })
        .expect("create_sampler");
    let set = |b: &mut B, other: &B::TextureView| {
        b.create_binding_set(&[
            BindingEntry {
                binding: 16,
                stages: StageSet::FRAGMENT,
                resource: BindingResource::Sampler(&sampler),
            },
            BindingEntry {
                binding: 32,
                stages: StageSet::FRAGMENT,
                resource: BindingResource::Texture(other),
            },
            BindingEntry {
                binding: 33,
                stages: StageSet::FRAGMENT,
                resource: BindingResource::Texture(&level_one),
            },
        ])
        .expect("create_binding_set")
    };
    let sets = [set(&mut b, &vx), set(&mut b, &vy)];
    let programs = [
        program(&mut b, READ, "vs", "loaded"),
        program(&mut b, READ, "vs", "sampled"),
    ];
    let (t, v) = rgba8_target(&mut b, n);
    let bl = blend(&mut b, opaque());
    let ds = depth_test(&mut b, None, false);
    let rs = raster(&mut b, CullMode::None);
    let vl = positions_and_values(&mut b);
    let vp = viewport(n, n);
    let vb = vertex_buffer(
        &mut b,
        &column_quads(n, &[(0, 1, 0.0, false), (1, 2, 0.0, false)]),
    );
    let streams = [Some(VertexBinding {
        buffer: &vb,
        offset: 0,
    })];
    let calls: Vec<_> = (0..2)
        .map(|i| DrawCall {
            bindings: [Some(&sets[i]), None, None, None],
            ..call(
                &programs[i],
                &bl,
                &ds,
                &rs,
                &vl,
                &streams,
                &vp,
                Topology::TriangleStrip,
                vertices(4 * i as u32, 4),
            )
        })
        .collect();
    pass_of(&mut b, &pass_with::<B>(&v, None), &calls);
    let got = read_texture(&mut b, region(&t, 0, 0, 0, 0), extent(n, n, 1), 4);
    let want = picture(n, |x, _| [0, 255, if x == 0 { 64 } else { 192 }, 255]);
    assert_eq!(got, want);
    ok(&mut b);
}

/// The texel a test writes into every texel of level `mip` and layer (or slice) `layer`, each
/// subresource its own.
fn subresource_texel(mip: u32, layer: u32) -> [u8; 4] {
    [
        20 + 60 * mip as u8,
        30 + 70 * layer as u8,
        100 + 10 * mip as u8 + 20 * layer as u8,
        255,
    ]
}

/// Reads a view of a 2D array through its own levels and layers: pixel 0 loads level 1 of layer 1,
/// pixel 1 loads texel (1, 1) of level 0 of layer 0, pixel 2 samples level 1 of layer 1, pixel 3
/// samples level 0 of layer 0, and pixels 4 to 7 give the widths and heights of levels 0 and 1
/// over 255.
const VIEW_ARRAY: &str = "
@group(0) @binding(16) var s: sampler;
@group(0) @binding(35) var ta: texture_2d_array<f32>;
@vertex fn vs(@location(0) p: vec2<f32>) -> @builtin(position) vec4<f32> {
    return vec4<f32>(p, 0.5, 1.0);
}
@fragment fn fs(@builtin(position) at: vec4<f32>) -> @location(0) vec4<f32> {
    let x = i32(at.x);
    if x == 0 { return textureLoad(ta, vec2<i32>(0, 0), 1, 1); }
    if x == 1 { return textureLoad(ta, vec2<i32>(1, 1), 0, 0); }
    if x == 2 { return textureSampleLevel(ta, s, vec2<f32>(0.5), 1, 1.0); }
    if x == 3 { return textureSampleLevel(ta, s, vec2<f32>(0.25), 0, 0.0); }
    let d0 = textureDimensions(ta, 0);
    let d1 = textureDimensions(ta, 1);
    return vec4<f32>(f32(d0.x), f32(d1.x), f32(d0.y), f32(d1.y)) / 255.0;
}
";

/// Reads a 2D view through its own levels: pixel 0 loads level 1, pixel 1 samples level 0, the
/// others sample level 1.
const VIEW_LAYER: &str = "
@group(0) @binding(16) var s: sampler;
@group(0) @binding(32) var t: texture_2d<f32>;
@vertex fn vs(@location(0) p: vec2<f32>) -> @builtin(position) vec4<f32> {
    return vec4<f32>(p, 0.5, 1.0);
}
@fragment fn fs(@builtin(position) at: vec4<f32>) -> @location(0) vec4<f32> {
    let x = i32(at.x);
    if x == 0 { return textureLoad(t, vec2<i32>(0, 0), 1); }
    if x == 1 { return textureSampleLevel(t, s, vec2<f32>(0.25), 0.0); }
    return textureSampleLevel(t, s, vec2<f32>(0.5), 1.0);
}
";

/// Programs read a view from its own first level and layer. A 4 by 4 `rgba8unorm` 2D array of three
/// levels and three layers holds one texel value per level and layer. A 2D array view of levels 1
/// and 2 of every layer gives, through `VIEW_ARRAY`, level 2 of layer 1, level 1 of layer 0
/// (loaded and sampled alike) and the sizes 2 and 1 of its levels. With `TEXTURE_VIEWS`, a view
/// of levels 1 and 2 of layers 1 and 2 gives level 2 of layer 2 and level 1 of layer 1, and a 2D
/// view of levels 1 and 2 of layer 2 gives, through `VIEW_LAYER`, level 2 and level 1 of layer 2.
pub fn programs_read_a_view_from_its_own_first_level_and_layer<B: Gpu>(mut b: B) {
    const N: u32 = 8;
    let f = Format::Rgba8Unorm;
    needs(&b, f, FormatUse::SAMPLE);
    let t = texture(
        &mut b,
        f,
        (4, 4),
        3,
        3,
        TextureUsage::SAMPLE | TextureUsage::COPY_DST,
    );
    for mip in 0..3u32 {
        for layer in 0..3u32 {
            let side = 4 >> mip;
            b.write_texture(
                &region(&t, mip, layer, 0, 0),
                extent(side, side, 1),
                &subresource_texel(mip, layer).repeat((side * side) as usize),
                4 * side,
                side,
                WriteMode::Ordered,
            );
        }
    }
    let sampler = b
        .create_sampler(&SamplerDesc {
            min: Filter::Nearest,
            mag: Filter::Nearest,
            mip: Filter::Nearest,
            address: [AddressMode::Clamp; 3],
            lod_range: [0.0f32.to_bits(), 32.0f32.to_bits()],
            anisotropy: 1,
            compare: None,
            border: BorderColor::TransparentBlack,
        })
        .expect("create_sampler");
    let (target, tv) = rgba8_target(&mut b, N);
    let quad = vertex_buffer(&mut b, &QUAD);
    let bl = blend(&mut b, opaque());
    let ds = depth_test(&mut b, None, false);
    let rs = raster(&mut b, CullMode::None);
    let vl = positions(&mut b);
    let vp = viewport(N, N);
    let streams = [Some(VertexBinding {
        buffer: &quad,
        offset: 0,
    })];
    let views = b.caps().features.contains(Features::TEXTURE_VIEWS);
    // (dimension, first layer, layers, program, binding, the texel each of the first four pixels
    // reads as (level, layer))
    let mut cases = vec![(
        ViewDimension::D2Array,
        0,
        3,
        VIEW_ARRAY,
        35,
        [(2, 1), (1, 0), (2, 1), (1, 0)],
    )];
    if views {
        cases.push((
            ViewDimension::D2Array,
            1,
            2,
            VIEW_ARRAY,
            35,
            [(2, 2), (1, 1), (2, 2), (1, 1)],
        ));
        cases.push((
            ViewDimension::D2,
            2,
            1,
            VIEW_LAYER,
            32,
            [(2, 2), (1, 2), (2, 2), (2, 2)],
        ));
    }
    for (dimension, base_layer, layer_count, source, binding, reads) in cases {
        let v = b
            .create_view(
                &t,
                &TextureViewDesc {
                    format: f,
                    dimension,
                    base_mip: 1,
                    mip_count: 2,
                    base_layer,
                    layer_count,
                    stencil: false,
                },
            )
            .expect("create_view");
        let set = b
            .create_binding_set(&[
                BindingEntry {
                    binding: 16,
                    stages: StageSet::FRAGMENT,
                    resource: BindingResource::Sampler(&sampler),
                },
                BindingEntry {
                    binding,
                    stages: StageSet::FRAGMENT,
                    resource: BindingResource::Texture(&v),
                },
            ])
            .expect("create_binding_set");
        let p = program(&mut b, source, "vs", "fs");
        b.begin_pass(&color_pass::<B>(&tv, LoadOp::Clear([0; 4])));
        b.draw(&DrawCall {
            bindings: [Some(&set), None, None, None],
            ..call(
                &p,
                &bl,
                &ds,
                &rs,
                &vl,
                &streams,
                &vp,
                Topology::TriangleStrip,
                vertices(0, 4),
            )
        });
        b.end_pass();
        let got = read_texture(&mut b, region(&target, 0, 0, 0, 0), extent(N, N, 1), 4);
        let sizes = [2, 1, 2, 1];
        let want = picture(N, |x, _| match (x, source == VIEW_ARRAY) {
            (0..4, _) | (_, false) => {
                let (mip, layer) = reads[(x as usize).min(3)];
                subresource_texel(mip, layer)
            }
            _ => [sizes[0], sizes[1], sizes[2], sizes[3]],
        });
        assert_eq!(
            got,
            want,
            "{dimension:?} view of levels 1 and 2, layers {base_layer} to {}",
            base_layer + layer_count - 1
        );
        b.destroy(Object::BindingSet(set));
        b.destroy(Object::TextureView(v));
        b.destroy(Object::Program(p));
    }
    ok(&mut b);
}

/// Each sampler takes its own minifying filter and its own level filter. A 2 by 1 `rgba8unorm`
/// texture holds red 0 and 255 at level 0 and red 200 at level 1; four samplers, one for each pair of
/// (minifying, level) filters and all with a nearest magnifying filter (so GL ES's minification starts
/// at level of detail 0), sample it at u = 0.375, 3/4 of the way from texel 1's centre to texel 0's,
/// at level of detail 0.25. Nearest of nearest reads 0; linear of nearest 0.25 * 255 = 63.75; nearest
/// across levels 0.75 * 0 + 0.25 * 200 = 50; linear across levels 0.75 * 63.75 + 0.25 * 200 = 97.8.
pub fn each_sampler_takes_its_own_minifying_and_level_filters<B: Gpu>(mut b: B) {
    let f = Format::Rgba8Unorm;
    needs(&b, f, FormatUse::SAMPLE);
    // (minifying filter, level filter, red out of 255)
    let cases = [
        (Filter::Nearest, Filter::Nearest, 0.0f32),
        (Filter::Linear, Filter::Nearest, 63.75),
        (Filter::Nearest, Filter::Linear, 50.0),
        (Filter::Linear, Filter::Linear, 97.8125),
    ];
    let samplers: Vec<_> = cases
        .iter()
        .map(|&(min, mip, _)| {
            b.create_sampler(&SamplerDesc {
                min,
                mag: Filter::Nearest,
                mip,
                address: [AddressMode::Clamp; 3],
                lod_range: [0.0f32.to_bits(), 32.0f32.to_bits()],
                anisotropy: 1,
                compare: None,
                border: BorderColor::TransparentBlack,
            })
            .expect("create_sampler")
        })
        .collect();
    let t = b
        .create_texture(&TextureDesc {
            dimension: TextureDimension::D2,
            format: f,
            width: 2,
            height: 1,
            depth_or_layers: 1,
            mip_levels: 2,
            samples: 1,
            usage: TextureUsage::SAMPLE | TextureUsage::COPY_DST,
            cube: false,
            reinterpret: false,
        })
        .expect("create_texture");
    b.write_texture(
        &region(&t, 0, 0, 0, 0),
        extent(2, 1, 1),
        &[0, 0, 0, 255, 255, 0, 0, 255],
        8,
        1,
        WriteMode::Ordered,
    );
    b.write_texture(
        &region(&t, 1, 0, 0, 0),
        extent(1, 1, 1),
        &[200, 0, 0, 255],
        4,
        1,
        WriteMode::Ordered,
    );
    let v = b
        .create_view(
            &t,
            &TextureViewDesc {
                format: f,
                dimension: ViewDimension::D2,
                base_mip: 0,
                mip_count: 2,
                base_layer: 0,
                layer_count: 1,
                stencil: false,
            },
        )
        .expect("create_view");
    let mut entries: Vec<_> = samplers
        .iter()
        .enumerate()
        .map(|(i, s)| BindingEntry {
            binding: 16 + i as u32,
            stages: StageSet::FRAGMENT,
            resource: BindingResource::Sampler(s),
        })
        .collect();
    entries.push(BindingEntry {
        binding: 32,
        stages: StageSet::FRAGMENT,
        resource: BindingResource::Texture(&v),
    });
    let set = b.create_binding_set(&entries).expect("create_binding_set");
    let n = cases.len() as u32;
    let target = texture(
        &mut b,
        f,
        (n, 1),
        1,
        1,
        TextureUsage::RENDER | TextureUsage::COPY_SRC,
    );
    let tv = view(&mut b, &target, f);
    let p = program(
        &mut b,
        "
@group(0) @binding(16) var s0: sampler;
@group(0) @binding(17) var s1: sampler;
@group(0) @binding(18) var s2: sampler;
@group(0) @binding(19) var s3: sampler;
@group(0) @binding(32) var t: texture_2d<f32>;
@vertex fn vs(@location(0) p: vec2<f32>) -> @builtin(position) vec4<f32> {
    return vec4<f32>(p, 0.5, 1.0);
}
@fragment fn fs(@builtin(position) at: vec4<f32>) -> @location(0) vec4<f32> {
    let uv = vec2<f32>(0.375, 0.5);
    let c = u32(at.x);
    let v0 = textureSampleLevel(t, s0, uv, 0.25);
    let v1 = textureSampleLevel(t, s1, uv, 0.25);
    let v2 = textureSampleLevel(t, s2, uv, 0.25);
    let v3 = textureSampleLevel(t, s3, uv, 0.25);
    return select(select(select(v3, v2, c == 2u), v1, c == 1u), v0, c == 0u);
}
",
        "vs",
        "fs",
    );
    let quad = vertex_buffer(&mut b, &QUAD);
    let bl = blend(&mut b, opaque());
    let ds = depth_test(&mut b, None, false);
    let rs = raster(&mut b, CullMode::None);
    let vl = positions(&mut b);
    let vp = viewport(n, 1);
    let streams = [Some(VertexBinding {
        buffer: &quad,
        offset: 0,
    })];
    b.begin_pass(&color_pass::<B>(&tv, LoadOp::Clear([0; 4])));
    b.draw(&DrawCall {
        bindings: [Some(&set), None, None, None],
        ..call(
            &p,
            &bl,
            &ds,
            &rs,
            &vl,
            &streams,
            &vp,
            Topology::TriangleStrip,
            vertices(0, 4),
        )
    });
    b.end_pass();
    let got = read_texture(&mut b, region(&target, 0, 0, 0, 0), extent(n, 1, 1), 4);
    let want: Vec<u8> = cases
        .iter()
        .flat_map(|&(_, _, red)| [red.round() as u8, 0, 0, 255])
        .collect();
    assert_close(&got, &want, 3, 4, n as usize);
    ok(&mut b);
}

/// Loads every texel of each level of a 2D, a 2D array and a 3D texture whose sides are no powers
/// of two, through a view a program both loads and samples, with a sampler whose levels of detail
/// start at 1. A 10 by 6 `rgba8unorm` texture of two levels (and three layers, or three slices at level
/// 0) holds (25x, 40y, 120 level + 40 layer, 255) at texel (x, y) of each level and layer or slice. A
/// program loading texel (x, y) of one level (of layer 1, or slice 1 of level 0 and slice 0 of
/// level 1) at pixel (x, y) of a 10 by 6 target gives each texel of the level: a load reads the level it
/// names and the texel it names, whatever the sampler of the samples beside it (WGSL's `textureLoad`
/// takes no sampler).
pub fn loads_read_every_texel_of_every_level_beside_samples<B: Gpu>(mut b: B) {
    const W: u32 = 10;
    const H: u32 = 6;
    let f = Format::Rgba8Unorm;
    needs(&b, f, FormatUse::SAMPLE);
    let texel = |level: u32, layer: u32, x: u32, y: u32| -> [u8; 4] {
        [
            (25 * x) as u8,
            (40 * y) as u8,
            (120 * level + 40 * layer) as u8,
            255,
        ]
    };
    let sampler = b
        .create_sampler(&SamplerDesc {
            min: Filter::Linear,
            mag: Filter::Linear,
            mip: Filter::Linear,
            address: [AddressMode::Clamp; 3],
            lod_range: [1.0f32.to_bits(), 32.0f32.to_bits()],
            anisotropy: 1,
            compare: None,
            border: BorderColor::TransparentBlack,
        })
        .expect("create_sampler");
    let target = texture(
        &mut b,
        f,
        (W, H),
        1,
        1,
        TextureUsage::RENDER | TextureUsage::COPY_SRC,
    );
    let tv = view(&mut b, &target, f);
    let quad = vertex_buffer(&mut b, &QUAD);
    let bl = blend(&mut b, opaque());
    let ds = depth_test(&mut b, None, false);
    let rs = raster(&mut b, CullMode::None);
    let vl = positions(&mut b);
    let vp = viewport(W, H);
    let streams = [Some(VertexBinding {
        buffer: &quad,
        offset: 0,
    })];
    // (dimension, view dimension, WGSL type, load coordinates, sample coordinates, layers or
    // slices at level 0, the layer or slice loaded at each level)
    let cases = [
        (
            TextureDimension::D2,
            ViewDimension::D2,
            "texture_2d<f32>",
            "vec2<i32>(at.xy)",
            "uv",
            1,
            [0, 0],
        ),
        (
            TextureDimension::D2,
            ViewDimension::D2Array,
            "texture_2d_array<f32>",
            "vec2<i32>(at.xy), 1",
            "uv, 1",
            3,
            [1, 1],
        ),
        (
            TextureDimension::D3,
            ViewDimension::D3,
            "texture_3d<f32>",
            "vec3<i32>(vec2<i32>(at.xy), LAYER)",
            "vec3<f32>(uv, 0.5)",
            3,
            [1, 0],
        ),
    ];
    for (dimension, view_dimension, ty, at, uv, layers, loaded) in cases {
        let t = b
            .create_texture(&TextureDesc {
                dimension,
                format: f,
                width: W,
                height: H,
                depth_or_layers: layers,
                mip_levels: 2,
                samples: 1,
                usage: TextureUsage::SAMPLE | TextureUsage::COPY_DST,
                cube: false,
                reinterpret: false,
            })
            .expect("create_texture");
        for level in 0..2u32 {
            let (w, h) = (W >> level, H >> level);
            let slices = match dimension {
                TextureDimension::D3 => (layers >> level).max(1),
                _ => layers,
            };
            let bytes: Vec<u8> = (0..slices)
                .flat_map(|z| (0..w * h).flat_map(move |i| texel(level, z, i % w, i / w)))
                .collect();
            b.write_texture(
                &region(&t, level, 0, 0, 0),
                extent(w, h, slices),
                &bytes,
                4 * w,
                h,
                WriteMode::Ordered,
            );
        }
        let v = b
            .create_view(
                &t,
                &TextureViewDesc {
                    format: f,
                    dimension: view_dimension,
                    base_mip: 0,
                    mip_count: 2,
                    base_layer: 0,
                    layer_count: if view_dimension == ViewDimension::D2Array {
                        layers
                    } else {
                        1
                    },
                    stencil: false,
                },
            )
            .expect("create_view");
        let set = b
            .create_binding_set(&[
                BindingEntry {
                    binding: 16,
                    stages: StageSet::FRAGMENT,
                    resource: BindingResource::Sampler(&sampler),
                },
                BindingEntry {
                    binding: 32,
                    stages: StageSet::FRAGMENT,
                    resource: BindingResource::Texture(&v),
                },
            ])
            .expect("create_binding_set");
        for level in 0..2u32 {
            let layer = loaded[level as usize];
            let source = format!(
                "
@group(0) @binding(16) var s: sampler;
@group(0) @binding(32) var t: {ty};
@vertex fn vs(@location(0) p: vec2<f32>) -> @builtin(position) vec4<f32> {{
    return vec4<f32>(p, 0.5, 1.0);
}}
@fragment fn fs(@builtin(position) at: vec4<f32>) -> @location(0) vec4<f32> {{
    let uv = at.xy / vec2<f32>({W}.0, {H}.0);
    let loaded = textureLoad(t, {at}, {level});
    let sampled = textureSampleLevel(t, s, {uv}, 0.0);
    return select(loaded, sampled, at.x < 0.0);
}}
"
            )
            .replace("LAYER", &layer.to_string());
            let p = program(&mut b, &source, "vs", "fs");
            b.begin_pass(&color_pass::<B>(&tv, LoadOp::Clear([0; 4])));
            b.draw(&DrawCall {
                bindings: [Some(&set), None, None, None],
                ..call(
                    &p,
                    &bl,
                    &ds,
                    &rs,
                    &vl,
                    &streams,
                    &vp,
                    Topology::TriangleStrip,
                    vertices(0, 4),
                )
            });
            b.end_pass();
            let got = read_texture(&mut b, region(&target, 0, 0, 0, 0), extent(W, H, 1), 4);
            let (w, h) = (W >> level, H >> level);
            for y in 0..h {
                for x in 0..w {
                    let i = ((y * W + x) * 4) as usize;
                    assert_eq!(
                        got[i..i + 4],
                        texel(level, layer, x, y),
                        "{view_dimension:?}: texel ({x}, {y}) of level {level}, layer or slice {layer}"
                    );
                }
            }
            b.destroy(Object::Program(p));
        }
        b.destroy(Object::BindingSet(set));
        b.destroy(Object::TextureView(v));
        b.destroy(Object::Texture(t));
    }
    ok(&mut b);
}

/// A pass on one slice of a 3D texture changes that slice alone. A 2 by 2 by 3 `rgba8unorm` 3D
/// texture holds one texel value per slice. A pass on slice 1 cleared to (10, 20, 30, 40) out of 255
/// clears it; a pass on slice 2 drawing (0.2, 0.4, 0.6, 0.8) over it writes it; a pass on slice 1
/// that loads nothing and keeps nothing (`DontCare`, `Discard`) leaves slices 0 and 2; and a pass on
/// level 1's one slice cleared leaves level 0.
pub fn a_pass_on_a_3d_slice_changes_that_slice_alone<B: Gpu>(mut b: B) {
    const CONSTANT_FS: &str = "
    @vertex fn vs(@location(0) p: vec2<f32>) -> @builtin(position) vec4<f32> {
        return vec4<f32>(p, 0.5, 1.0);
    }
    @fragment fn fs() -> @location(0) vec4<f32> {
        return vec4<f32>(0.2, 0.4, 0.6, 0.8);
    }
    ";
    let f = Format::Rgba8Unorm;
    needs(&b, f, FormatUse::RENDER | FormatUse::COPY_OUT);
    let t = b
        .create_texture(&TextureDesc {
            dimension: TextureDimension::D3,
            format: f,
            width: 2,
            height: 2,
            depth_or_layers: 3,
            mip_levels: 2,
            samples: 1,
            usage: TextureUsage::RENDER | TextureUsage::COPY_SRC | TextureUsage::COPY_DST,
            cube: false,
            reinterpret: false,
        })
        .expect("create_texture");
    let mut slices: Vec<[u8; 4]> = (0..3).map(|z| subresource_texel(0, z)).collect();
    let bytes: Vec<u8> = slices.iter().flat_map(|s| s.repeat(4)).collect();
    b.write_texture(
        &region(&t, 0, 0, 0, 0),
        extent(2, 2, 3),
        &bytes,
        8,
        2,
        WriteMode::Ordered,
    );
    let level = |b: &mut B, mip| {
        b.create_view(
            &t,
            &TextureViewDesc {
                format: f,
                dimension: ViewDimension::D3,
                base_mip: mip,
                mip_count: 1,
                base_layer: 0,
                layer_count: 1,
                stencil: false,
            },
        )
        .expect("create_view")
    };
    let (v0, v1) = (level(&mut b, 0), level(&mut b, 1));
    let p = program(&mut b, CONSTANT_FS, "vs", "fs");
    let quad = vertex_buffer(&mut b, &QUAD);
    let bl = blend(&mut b, opaque());
    let ds = depth_test(&mut b, None, false);
    let rs = raster(&mut b, CullMode::None);
    let vl = positions(&mut b);
    let vp = viewport(2, 2);
    let streams = [Some(VertexBinding {
        buffer: &quad,
        offset: 0,
    })];
    let pass = |view, depth_slice, load, store| {
        let mut pass = color_pass::<B>(view, load);
        if let Some(c) = pass.colors[0].as_mut() {
            c.depth_slice = depth_slice;
            c.store = store;
        }
        pass
    };
    let check = |b: &mut B, slices: &[[u8; 4]], what: &str| {
        let got = read_texture(b, region(&t, 0, 0, 0, 0), extent(2, 2, 3), 4);
        let want: Vec<u8> = slices.iter().flat_map(|s| s.repeat(4)).collect();
        assert_eq!(got, want, "{what}");
    };
    let clear = [10u8, 20, 30, 40];
    b.begin_pass(&pass(
        &v0,
        1,
        LoadOp::Clear(clear.map(|c| (f32::from(c) / 255.0).to_bits())),
        StoreOp::Store,
    ));
    b.end_pass();
    slices[1] = clear;
    check(&mut b, &slices, "slice 1 cleared");
    b.begin_pass(&pass(&v0, 2, LoadOp::Load, StoreOp::Store));
    b.draw(&call(
        &p,
        &bl,
        &ds,
        &rs,
        &vl,
        &streams,
        &vp,
        Topology::TriangleStrip,
        vertices(0, 4),
    ));
    b.end_pass();
    slices[2] = [51, 102, 153, 204];
    check(&mut b, &slices, "slice 2 drawn");
    b.begin_pass(&pass(&v0, 1, LoadOp::DontCare, StoreOp::Discard));
    b.end_pass();
    let got = read_texture(&mut b, region(&t, 0, 0, 0, 0), extent(2, 2, 3), 4);
    for z in [0usize, 2] {
        assert_eq!(
            got[z * 16..(z + 1) * 16],
            slices[z].repeat(4)[..],
            "slice {z} after a pass on slice 1 that keeps nothing"
        );
    }
    b.begin_pass(&pass(
        &v1,
        0,
        LoadOp::Clear(clear.map(|c| (f32::from(c) / 255.0).to_bits())),
        StoreOp::Store,
    ));
    b.end_pass();
    assert_eq!(
        read_texture(&mut b, region(&t, 1, 0, 0, 0), extent(1, 1, 1), 4),
        clear,
        "level 1 cleared"
    );
    let got = read_texture(&mut b, region(&t, 0, 0, 0, 0), extent(2, 2, 3), 4);
    for z in [0usize, 2] {
        assert_eq!(
            got[z * 16..(z + 1) * 16],
            slices[z].repeat(4)[..],
            "slice {z} after level 1 cleared"
        );
    }
    ok(&mut b);
}

/// The pass tracker fits each colour or resolve target that differs from the depth target in width
/// alone or in height alone, through a temporary of the depth target's size, format and sample
/// count, which it pools and takes again only for its own size, format and sample count. One tracker
/// over eight passes, each a depth target and a colour target (with a resolve target where it has
/// four samples) cleared to zero, then a red quad over their common area: 4 by 8 and 8 by 4 colour
/// targets beside an 8 by 8 depth target; 4 by 4 ones beside 8 by 4 and 4 by 8 depth targets (a
/// free temporary of the 8 by 8 one differing in height alone, then in width alone); a 4 by 8 `r8unorm`
/// one (one differing in format alone); a four-sample 4 by 8 one resolving into a 4 by 8 target beside
/// a four-sample depth target (one differing in samples alone); and four-sample 8 by 8 ones resolving
/// into 8 by 4 and 4 by 8 targets. The target read (the resolve target where there is one) is the
/// common area in each, and every texel of it is red.
pub fn the_pass_tracker_fits_each_target_differing_in_one_dimension<B: Gpu>(mut b: B) {
    /// A 2D colour or depth target of one level and layer.
    fn target<B: Gpu>(
        b: &mut B,
        (width, height): (u32, u32),
        format: Format,
        samples: u32,
    ) -> Target<B> {
        let usage = TextureUsage::RENDER | TextureUsage::COPY_SRC | TextureUsage::COPY_DST;
        let texture = b
            .create_texture(&TextureDesc {
                dimension: TextureDimension::D2,
                format,
                width,
                height,
                depth_or_layers: 1,
                mip_levels: 1,
                samples,
                usage,
                cube: false,
                reinterpret: false,
            })
            .expect("create_texture");
        Target {
            view: view(b, &texture, format),
            texture,
            format,
            mip: 0,
            layer: 0,
            depth_slice: 0,
            width,
            height,
            samples,
        }
    }
    const RED: &str = "
    @vertex fn vs(@location(0) p: vec2<f32>) -> @builtin(position) vec4<f32> {
        return vec4<f32>(p, 0.5, 1.0);
    }
    @fragment fn fs() -> @location(0) vec4<f32> {
        return vec4<f32>(1.0, 0.0, 0.0, 1.0);
    }
    ";
    let depth = Format::Depth32Float;
    needs(&b, depth, FormatUse::DEPTH_STENCIL);
    let p = program(&mut b, RED, "vs", "fs");
    let vb = vertex_buffer(&mut b, &QUAD);
    let bl = blend(&mut b, opaque());
    let ds = depth_test(&mut b, None, false);
    let rs = raster(&mut b, CullMode::None);
    let vl = positions(&mut b);
    let streams = [Some(VertexBinding {
        buffer: &vb,
        offset: 0,
    })];
    let mut passes = PassTracker::default();
    let (rgba, r8) = (Format::Rgba8Unorm, Format::R8Unorm);
    // (depth width, height, samples; colour width, height, format; resolve width and height)
    let cases = [
        (8, 8, 1, 4, 8, rgba, None),
        (8, 8, 1, 8, 4, rgba, None),
        (8, 4, 1, 4, 4, rgba, None),
        (4, 8, 1, 4, 4, rgba, None),
        (8, 8, 1, 4, 8, r8, None),
        (8, 8, 4, 4, 8, rgba, Some((4, 8))),
        (8, 8, 4, 8, 8, rgba, Some((8, 4))),
        (8, 8, 4, 8, 8, rgba, Some((4, 8))),
    ];
    for (dw, dh, samples, cw, ch, format, resolve) in cases {
        needs(&b, format, FormatUse::RENDER | FormatUse::COPY_OUT);
        let colour = target(&mut b, (cw, ch), format, samples);
        let resolved = resolve.map(|size| target(&mut b, size, format, 1));
        let read_from = resolved.as_ref().unwrap_or(&colour);
        let (read_texture_of, rw, rh) =
            (read_from.texture.clone(), read_from.width, read_from.height);
        let common = (
            dw.min(cw).min(resolve.map_or(cw, |r| r.0)),
            dh.min(ch).min(resolve.map_or(ch, |r| r.1)),
        );
        let mut colors: [Option<ColorTarget<B>>; MAX_COLOR_TARGETS] = Default::default();
        colors[0] = Some(ColorTarget {
            target: colour,
            resolve: resolved,
        });
        let d = target(&mut b, (dw, dh), depth, samples);
        passes
            .set_targets(
                &mut b,
                PassTargets {
                    colors,
                    depth: Some(d),
                    empty: None,
                },
            )
            .expect("set_targets");
        passes.clear_color(&mut b, 0, [0; 4]).expect("clear_color");
        passes
            .clear_depth_stencil(&mut b, Some(1.0f32.to_bits()), None)
            .expect("clear_depth_stencil");
        let vp = viewport(common.0, common.1);
        passes.before_draw(&mut b, &[]).expect("before_draw");
        b.draw(&call(
            &p,
            &bl,
            &ds,
            &rs,
            &vl,
            &streams,
            &vp,
            Topology::TriangleStrip,
            vertices(0, 4),
        ));
        passes.close(&mut b).expect("close");
        let what = format!(
            "depth {dw} by {dh}, {samples} samples; colour {cw} by {ch} {format:?}; resolve {resolve:?}"
        );
        ok(&mut b);
        let texel: &[u8] = if format == r8 {
            &[255]
        } else {
            &[255, 0, 0, 255]
        };
        assert_eq!(
            read_texture(
                &mut b,
                region(&read_texture_of, 0, 0, 0, 0),
                extent(rw, rh, 1),
                texel.len()
            ),
            texel.repeat((rw * rh) as usize),
            "{what}"
        );
    }
    passes.pool.iter().for_each(|t| keys::made(&t.key));
    ok(&mut b);
}

/// With `STENCIL_PER_FACE`, each face takes its own stencil reference, read mask and write mask. On
/// a 4 by 4 target cleared to stencil 0, front faces (counter-clockwise) over the left half and back
/// faces over the right half replace the stencil with references 0x35 and 0x39 through write masks
/// 0xff and 0x0f: the left half holds 0x35 and the right 0x09. Then a draw passing where the stencil
/// equals the reference through read masks 0xf0 (reference 0x3a) and 0x0f (reference 0x29) writes
/// its colour over both halves.
pub fn stencil_references_and_masks_are_taken_per_face<B: Gpu>(mut b: B) {
    if !b.caps().features.contains(Features::STENCIL_PER_FACE) {
        return;
    }
    const N: u32 = 4;
    let f = Format::Depth24PlusStencil8;
    needs(&b, f, FormatUse::DEPTH_STENCIL | FormatUse::COPY_OUT);
    let (t, v) = rgba8_target(&mut b, N);
    let st = texture(
        &mut b,
        f,
        (N, N),
        1,
        1,
        TextureUsage::RENDER | TextureUsage::COPY_SRC,
    );
    let sv = view(&mut b, &st, f);
    // Counter-clockwise triangles over the left half, clockwise ones over the right.
    let vb = vertex_buffer(
        &mut b,
        &[
            -1.0, -1.0, 0.0, -1.0, -1.0, 1.0, 0.0, -1.0, 0.0, 1.0, -1.0, 1.0, // left
            0.0, -1.0, 0.0, 1.0, 1.0, -1.0, 0.0, 1.0, 1.0, 1.0, 1.0, -1.0, // right
        ],
    );
    let p = program(&mut b, CONSTANT, "vs", "fs");
    let rs = raster(&mut b, CullMode::None);
    let vl = positions(&mut b);
    let vp = viewport(N, N);
    let streams = [Some(VertexBinding {
        buffer: &vb,
        offset: 0,
    })];
    let block = |b: &mut B, compare, pass, read: [u8; 2], write: [u8; 2]| {
        let face = StencilFace {
            compare,
            fail: StencilOp::Keep,
            depth_fail: StencilOp::Keep,
            pass,
        };
        b.create_depth_stencil(&DepthStencilDesc {
            depth_compare: None,
            depth_write: false,
            stencil: Some((face, face)),
            stencil_read_mask: read,
            stencil_write_mask: write,
            depth_bounds: None,
        })
        .expect("create_depth_stencil")
    };
    let replace = block(
        &mut b,
        CompareFn::Always,
        StencilOp::Replace,
        [0xff; 2],
        [0xff, 0x0f],
    );
    let equal = block(
        &mut b,
        CompareFn::Equal,
        StencilOp::Keep,
        [0xf0, 0x0f],
        [0xff; 2],
    );
    let bl = blend(&mut b, opaque());
    let attach = |load| DepthAttachment::<B> {
        view: &sv,
        depth: Some(AspectOps {
            load: if load {
                LoadOp::Load
            } else {
                LoadOp::Clear(1.0f32.to_bits())
            },
            store: StoreOp::Store,
            read_only: false,
        }),
        stencil: Some(AspectOps {
            load: if load { LoadOp::Load } else { LoadOp::Clear(0) },
            store: StoreOp::Store,
            read_only: false,
        }),
    };
    let draw = |ds, reference| DrawCall {
        stencil_reference: reference,
        ..call(
            &p,
            &bl,
            ds,
            &rs,
            &vl,
            &streams,
            &vp,
            Topology::TriangleList,
            vertices(0, 12),
        )
    };
    let mut pass = color_pass::<B>(&v, LoadOp::Clear([0; 4]));
    pass.depth = Some(attach(false));
    pass_of(&mut b, &pass, &[draw(&replace, [0x35, 0x39])]);
    let stencil = read_texture(
        &mut b,
        TextureRegion {
            stencil: true,
            ..region(&st, 0, 0, 0, 0)
        },
        extent(N, N, 1),
        1,
    );
    let want: Vec<u8> = (0..N * N)
        .map(|i| if i % N < N / 2 { 0x35 } else { 0x09 })
        .collect();
    assert_eq!(stencil, want, "stencil after the replacing draw");
    let mut pass = color_pass::<B>(&v, LoadOp::Clear(f32_bits([0.0, 0.0, 0.0, 1.0])));
    pass.depth = Some(attach(true));
    pass_of(&mut b, &pass, &[draw(&equal, [0x3a, 0x29])]);
    let got = read_texture(&mut b, region(&t, 0, 0, 0, 0), extent(N, N, 1), 4);
    // CONSTANT's (0.25, 0.85, 0.55, 1) in 8 bits.
    assert_eq!(
        got,
        [64u8, 217, 140, 255].repeat((N * N) as usize),
        "the equal draw on both halves"
    );
    ok(&mut b);
}

/// The pass tracker draws into each target's own level, layer and slice, fitted or not. Two
/// `rgba8unorm` targets of 4 by 4: level 1 of layer 2 of an 8 by 8 2D array of two levels and three
/// layers, and slice 1 of a 4 by 4 by 2 3D texture; every texel of both written 9 first. A draw
/// writes (0.2, 0.4, 0.6, 0.8) into the first and (0.8, 0.6, 0.4, 0.2) into the second: those two
/// subresources hold the colours and every other keeps 9. Then the same with an 8 by 8 target
/// first, so both are fitted into temporaries and copied back.
pub fn the_pass_tracker_draws_into_each_targets_own_level_layer_and_slice<B: Gpu>(mut b: B) {
    const TWO: &str = "
    struct Out { @location(0) a: vec4<f32>, @location(1) b: vec4<f32>, @location(2) c: vec4<f32> }
    @vertex fn vs(@location(0) p: vec2<f32>) -> @builtin(position) vec4<f32> {
        return vec4<f32>(p, 0.5, 1.0);
    }
    @fragment fn fs() -> Out {
        return Out(vec4<f32>(0.2, 0.4, 0.6, 0.8), vec4<f32>(0.8, 0.6, 0.4, 0.2), vec4<f32>(1.0));
    }
    ";
    let f = Format::Rgba8Unorm;
    needs(&b, f, FormatUse::RENDER | FormatUse::COPY_OUT);
    if b.caps().limits.color_targets < 3 {
        return;
    }
    let usage = TextureUsage::RENDER | TextureUsage::COPY_SRC | TextureUsage::COPY_DST;
    let first = [51u8, 102, 153, 204];
    let second = [204u8, 153, 102, 51];
    let p = program(&mut b, TWO, "vs", "fs");
    let quad = vertex_buffer(&mut b, &QUAD);
    let bl = blend(&mut b, opaque());
    let ds = depth_test(&mut b, None, false);
    let rs = raster(&mut b, CullMode::None);
    let vl = positions(&mut b);
    let streams = [Some(VertexBinding {
        buffer: &quad,
        offset: 0,
    })];
    for fitted in [false, true] {
        let array = texture(&mut b, f, (8, 8), 3, 2, usage);
        let volume = b
            .create_texture(&TextureDesc {
                dimension: TextureDimension::D3,
                format: f,
                width: 4,
                height: 4,
                depth_or_layers: 2,
                mip_levels: 1,
                samples: 1,
                usage,
                cube: false,
                reinterpret: false,
            })
            .expect("create_texture");
        for (mip, layer) in [(0u32, 0u32), (0, 1), (0, 2), (1, 0), (1, 1), (1, 2)] {
            let side = 8 >> mip;
            b.write_texture(
                &region(&array, mip, layer, 0, 0),
                extent(side, side, 1),
                &vec![9; (4 * side * side) as usize],
                4 * side,
                side,
                WriteMode::Ordered,
            );
        }
        b.write_texture(
            &region(&volume, 0, 0, 0, 0),
            extent(4, 4, 2),
            &[9; 4 * 4 * 4 * 2],
            16,
            4,
            WriteMode::Ordered,
        );
        let target = |b: &mut B, texture: &B::Texture, three_d: bool| {
            let view = b
                .create_view(
                    texture,
                    &TextureViewDesc {
                        format: f,
                        dimension: if three_d {
                            ViewDimension::D3
                        } else {
                            ViewDimension::D2
                        },
                        base_mip: u32::from(!three_d),
                        mip_count: 1,
                        base_layer: 2 * u32::from(!three_d),
                        layer_count: 1,
                        stencil: false,
                    },
                )
                .expect("create_view");
            Target {
                view,
                texture: texture.clone(),
                format: f,
                mip: u32::from(!three_d),
                layer: 2 * u32::from(!three_d),
                depth_slice: u32::from(three_d),
                width: 4,
                height: 4,
                samples: 1,
            }
        };
        let mut colors: [Option<ColorTarget<B>>; MAX_COLOR_TARGETS] = Default::default();
        let mut slot = 0;
        if fitted {
            let wide = texture(&mut b, f, (8, 8), 1, 1, usage);
            let view = view(&mut b, &wide, f);
            colors[0] = Some(ColorTarget {
                target: Target {
                    view,
                    texture: wide,
                    format: f,
                    mip: 0,
                    layer: 0,
                    depth_slice: 0,
                    width: 8,
                    height: 8,
                    samples: 1,
                },
                resolve: None,
            });
            slot = 1;
        }
        colors[slot] = Some(ColorTarget {
            target: target(&mut b, &array, false),
            resolve: None,
        });
        colors[slot + 1] = Some(ColorTarget {
            target: target(&mut b, &volume, true),
            resolve: None,
        });
        let mut passes = PassTracker::default();
        passes
            .set_targets(
                &mut b,
                PassTargets {
                    colors,
                    depth: None,
                    empty: None,
                },
            )
            .expect("set_targets");
        let vp = viewport(4, 4);
        let c = call(
            &p,
            &bl,
            &ds,
            &rs,
            &vl,
            &streams,
            &vp,
            Topology::TriangleStrip,
            vertices(0, 4),
        );
        passes.before_draw(&mut b, &[]).expect("before_draw");
        b.draw(&c);
        passes.close(&mut b).expect("close");
        // The program writes `first` at location 0 and `second` at 1; with the wide target first,
        // the array takes location 1's and the volume location 2's (white).
        let (into_array, into_volume) = if fitted {
            (second, [255u8; 4])
        } else {
            (first, second)
        };
        for (mip, layer) in [(0u32, 0u32), (0, 1), (0, 2), (1, 0), (1, 1), (1, 2)] {
            let side = 8 >> mip;
            let want = if (mip, layer) == (1, 2) {
                into_array
            } else {
                [9; 4]
            };
            assert_eq!(
                read_texture(
                    &mut b,
                    region(&array, mip, layer, 0, 0),
                    extent(side, side, 1),
                    4
                ),
                want.repeat((side * side) as usize),
                "fitted {fitted}: array level {mip} layer {layer}"
            );
        }
        let got = read_texture(&mut b, region(&volume, 0, 0, 0, 0), extent(4, 4, 2), 4);
        assert_eq!(
            got,
            [[9u8; 4].repeat(16), into_volume.repeat(16)].concat(),
            "fitted {fitted}: volume slices 0 and 1"
        );
    }
    ok(&mut b);
}

/// Loads texel (0, 0) of level 1 of layer 1 of a 2D array at binding 32.
const LOAD_LEVEL_1_LAYER_1: &str = "
@group(0) @binding(32) var t: texture_2d_array<f32>;
@vertex fn vs(@location(0) p: vec2<f32>) -> @builtin(position) vec4<f32> {
    return vec4<f32>(p, 0.5, 1.0);
}
@fragment fn fs() -> @location(0) vec4<f32> {
    return textureLoad(t, vec2<i32>(0, 0), 1, 1);
}
";

/// Loads texel (0, 0) of slice 1 of level 0 of a 3D texture at binding 32.
const LOAD_SLICE_1: &str = "
@group(0) @binding(32) var t: texture_3d<f32>;
@vertex fn vs(@location(0) p: vec2<f32>) -> @builtin(position) vec4<f32> {
    return vec4<f32>(p, 0.5, 1.0);
}
@fragment fn fs() -> @location(0) vec4<f32> {
    return textureLoad(t, vec3<i32>(0, 0, 1), 0);
}
";

/// A resolve into a level and layer of a 16-bit packed format holds the format's bits there and
/// nowhere else. A 2 by 2 `b5g6r5unorm` target of 4 samples cleared to (0.3, 0.45, 0.8, 1)
/// resolves into level 1 of layer 2 of a 4 by 4 texture of two levels and three layers, written
/// whole with 0x1234 before: that subresource holds red 9 of 31, green 28 of 63 and blue 25 of 31
/// (0.3 * 31 = 9.3, 0.45 * 63 = 28.35, 0.8 * 31 = 24.8, rounded to nearest), read back and
/// loaded by a program alike (74, 113, 206 and 255 out of 255, within 1, as
/// [`a_draw_into_a_16_bit_packed_level_layer_or_slice_holds_its_bits`] gives them); level 1 of
/// the other layers keeps 0x1234.
pub fn a_resolve_into_a_packed_level_and_layer_holds_its_bits<B: Gpu>(mut b: B) {
    let format = Format::B5g6r5Unorm;
    let uses = FormatUse::RENDER | FormatUse::RESOLVE | FormatUse::COPY_OUT | FormatUse::SAMPLE;
    if !b.caps().formats.uses[format as usize].contains(uses)
        || !b.caps().formats.takes_samples(format, 4)
    {
        return;
    }
    let src = b
        .create_texture(&TextureDesc {
            dimension: TextureDimension::D2,
            format,
            width: 2,
            height: 2,
            depth_or_layers: 1,
            mip_levels: 1,
            samples: 4,
            usage: TextureUsage::RENDER,
            cube: false,
            reinterpret: false,
        })
        .expect("create_texture");
    let sv = view(&mut b, &src, format);
    pass_of(
        &mut b,
        &color_pass::<B>(&sv, LoadOp::Clear(f32_bits([0.3, 0.45, 0.8, 1.0]))),
        &[],
    );
    let dst = texture(
        &mut b,
        format,
        (4, 4),
        3,
        2,
        TextureUsage::RENDER
            | TextureUsage::COPY_SRC
            | TextureUsage::COPY_DST
            | TextureUsage::SAMPLE,
    );
    let before = 0x1234u16.to_le_bytes().repeat(16);
    for layer in 0..3 {
        b.write_texture(
            &region(&dst, 1, layer, 0, 0),
            extent(2, 2, 1),
            &before[..8],
            4,
            2,
            WriteMode::Ordered,
        );
    }
    b.resolve(&region(&src, 0, 0, 0, 0), &region(&dst, 1, 2, 0, 0), format);
    let bits = (9u16 << 11) | (28 << 5) | 25;
    let got = |b: &mut B, layer| read_texture(b, region(&dst, 1, layer, 0, 0), extent(2, 2, 1), 2);
    assert_eq!(
        got(&mut b, 2),
        bits.to_le_bytes().repeat(4),
        "level 1, layer 2"
    );
    for other in 0..2 {
        assert_eq!(got(&mut b, other), before[..8], "level 1, layer {other}");
    }
    let whole = b
        .create_view(
            &dst,
            &TextureViewDesc {
                format,
                dimension: ViewDimension::D2Array,
                base_mip: 0,
                mip_count: 2,
                base_layer: 0,
                layer_count: 3,
                stencil: false,
            },
        )
        .expect("create_view");
    let set = b
        .create_binding_set(&[BindingEntry {
            binding: 32,
            stages: StageSet::FRAGMENT,
            resource: BindingResource::Texture(&whole),
        }])
        .expect("create_binding_set");
    let load = program(
        &mut b,
        &LOAD_LEVEL_1_LAYER_1.replace("1, 1)", "2, 1)"),
        "vs",
        "fs",
    );
    let quad = vertex_buffer(&mut b, &QUAD);
    let bl = blend(&mut b, opaque());
    let ds = depth_test(&mut b, None, false);
    let rs = raster(&mut b, CullMode::None);
    let vl = positions(&mut b);
    let streams = [Some(VertexBinding {
        buffer: &quad,
        offset: 0,
    })];
    let (target, tv) = rgba8_target(&mut b, 1);
    let one = viewport(1, 1);
    pass_of(
        &mut b,
        &color_pass::<B>(&tv, LoadOp::Clear([0; 4])),
        &[DrawCall {
            bindings: [Some(&set), None, None, None],
            ..call(
                &load,
                &bl,
                &ds,
                &rs,
                &vl,
                &streams,
                &one,
                Topology::TriangleStrip,
                vertices(0, 4),
            )
        }],
    );
    let loaded = read_texture(&mut b, region(&target, 0, 0, 0, 0), extent(1, 1, 1), 4);
    let want = [74u8, 113, 206, 255];
    assert!(
        loaded.iter().zip(&want).all(|(g, w)| g.abs_diff(*w) <= 1),
        "loaded {loaded:?}, expected {want:?} within 1"
    );
    ok(&mut b);
}

/// A level of a signed normalised texture drawn into reads back as drawn, through every way out:
/// where the back end draws into `rgba8snorm`, level 1 of layer 1 of a 4 by 4 texture of two levels
/// and two layers, every subresource first written with its own texels, is cleared by a pass to
/// (32, -64, 127, -127) / 127. Level 1 of layer 1 then reads back, copies into a buffer and copies
/// into another such texture as 32, -64, 127 and -127; every other subresource keeps its texels.
pub fn a_signed_normalised_level_drawn_into_reads_back_as_drawn<B: Gpu>(mut b: B) {
    let format = Format::Rgba8Snorm;
    if !b.caps().formats.uses[format as usize].contains(FormatUse::RENDER | FormatUse::COPY_OUT) {
        return;
    }
    let usage = TextureUsage::RENDER | TextureUsage::COPY_SRC | TextureUsage::COPY_DST;
    let t = texture(&mut b, format, (4, 4), 2, 2, usage);
    let other = texture(&mut b, format, (4, 4), 2, 2, usage);
    let side = |mip: u32| 4u32 >> mip;
    let own = |mip: u32, layer: u32| {
        exact_texels(
            format,
            (side(mip) * side(mip)) as usize,
            (2 * mip + layer) as u8,
        )
    };
    for tex in [&t, &other] {
        for mip in 0..2 {
            for layer in 0..2 {
                b.write_texture(
                    &region(tex, mip, layer, 0, 0),
                    extent(side(mip), side(mip), 1),
                    &own(mip, layer),
                    4 * side(mip),
                    side(mip),
                    WriteMode::Ordered,
                );
            }
        }
    }
    let v = b
        .create_view(
            &t,
            &TextureViewDesc {
                format,
                dimension: ViewDimension::D2,
                base_mip: 1,
                mip_count: 1,
                base_layer: 1,
                layer_count: 1,
                stencil: false,
            },
        )
        .expect("create_view");
    let value = [32.0f32, -64.0, 127.0, -127.0].map(|c| c / 127.0);
    pass_of(
        &mut b,
        &color_pass::<B>(&v, LoadOp::Clear(f32_bits(value))),
        &[],
    );
    let drawn = [32u8, 0xc0, 0x7f, 0x81].repeat(4);
    let got = |b: &mut B, tex, mip, layer| {
        read_texture(
            b,
            region(tex, mip, layer, 0, 0),
            extent(side(mip), side(mip), 1),
            4,
        )
    };
    assert_eq!(got(&mut b, &t, 1, 1), drawn, "level 1, layer 1 read back");
    for (mip, layer) in [(0, 0), (0, 1), (1, 0)] {
        assert_eq!(
            got(&mut b, &t, mip, layer),
            own(mip, layer),
            "level {mip}, layer {layer}"
        );
    }
    let buf = buffer(&mut b, 512, BufferUsage::COPY_SRC | BufferUsage::COPY_DST);
    b.copy_texture_to_buffer(
        &region(&t, 1, 1, 0, 0),
        &CopyBufferTexture {
            buffer: &buf,
            offset: 0,
            row_pitch: 256,
            rows_per_layer: 2,
        },
        extent(2, 2, 1),
    );
    let out = read_buffer(&mut b, &buf, 0, 512);
    assert_eq!(out[..8], drawn[..8], "into a buffer, row 0");
    assert_eq!(out[256..264], drawn[8..], "into a buffer, row 1");
    b.copy_texture(
        &region(&t, 1, 1, 0, 0),
        &region(&other, 1, 0, 0, 0),
        extent(2, 2, 1),
    );
    assert_eq!(
        got(&mut b, &other, 1, 0),
        drawn,
        "copied into level 1, layer 0"
    );
    assert_eq!(
        got(&mut b, &other, 1, 1),
        own(1, 1),
        "level 1, layer 1 of the copy"
    );
    ok(&mut b);
}

/// A resolve into a level and layer of a 16-bit packed format rounds an average off the format's
/// steps onto them. Where the back end masks samples: a 2 by 2 `b5g6r5unorm` target of 4 samples
/// cleared to (0, 0, 0, 1), then drawn (13 / 31, 0, 0, 1) into samples 0 to 2 only, resolves into
/// level 1 of layer 1 of a 4 by 4 texture of two levels and two layers. Its red averages 3 * 13 /
/// 4 = 9.75 of 31, held as 10, which a program loads as 82 of 255 (within 1); the other channels
/// load 0, 0 and 255.
pub fn a_resolve_into_a_packed_level_rounds_its_average_to_the_formats_bits<B: Gpu>(mut b: B) {
    let format = Format::B5g6r5Unorm;
    let uses = FormatUse::RENDER | FormatUse::RESOLVE | FormatUse::SAMPLE;
    if !b.caps().formats.uses[format as usize].contains(uses)
        || !b.caps().formats.takes_samples(format, 4)
        || !b.caps().features.contains(Features::SAMPLE_MASK)
    {
        return;
    }
    const DRAWN: &str = "
@vertex fn vs(@location(0) p: vec2<f32>) -> @builtin(position) vec4<f32> {
    return vec4<f32>(p, 0.5, 1.0);
}
@fragment fn fs() -> @location(0) vec4<f32> {
    return vec4<f32>(13.0 / 31.0, 0.0, 0.0, 1.0);
}
";
    let src = b
        .create_texture(&TextureDesc {
            dimension: TextureDimension::D2,
            format,
            width: 2,
            height: 2,
            depth_or_layers: 1,
            mip_levels: 1,
            samples: 4,
            usage: TextureUsage::RENDER,
            cube: false,
            reinterpret: false,
        })
        .expect("create_texture");
    let sv = view(&mut b, &src, format);
    let drawn = program(&mut b, DRAWN, "vs", "fs");
    let quad = vertex_buffer(&mut b, &QUAD);
    let bl = blend(&mut b, opaque());
    let ds = depth_test(&mut b, None, false);
    let masked = b
        .create_raster(&RasterDesc {
            fill: FillMode::Solid,
            cull: CullMode::None,
            front: FrontFace::CounterClockwise,
            depth_bias: 0,
            depth_bias_slope: 0,
            depth_bias_clamp: 0,
            depth_clip: true,
            scissor: false,
            line_width: 1.0f32.to_bits(),
            provoking: any_provoking(&b),
            depth_minus_one: false,
            sample_mask: 0b0111,
        })
        .expect("create_raster");
    let vl = positions(&mut b);
    let streams = [Some(VertexBinding {
        buffer: &quad,
        offset: 0,
    })];
    let two = viewport(2, 2);
    pass_of(
        &mut b,
        &color_pass::<B>(&sv, LoadOp::Clear(f32_bits([0.0, 0.0, 0.0, 1.0]))),
        &[call(
            &drawn,
            &bl,
            &ds,
            &masked,
            &vl,
            &streams,
            &two,
            Topology::TriangleStrip,
            vertices(0, 4),
        )],
    );
    let dst = texture(
        &mut b,
        format,
        (4, 4),
        2,
        2,
        TextureUsage::RENDER | TextureUsage::SAMPLE,
    );
    b.resolve(&region(&src, 0, 0, 0, 0), &region(&dst, 1, 1, 0, 0), format);
    let whole = b
        .create_view(
            &dst,
            &TextureViewDesc {
                format,
                dimension: ViewDimension::D2Array,
                base_mip: 0,
                mip_count: 2,
                base_layer: 0,
                layer_count: 2,
                stencil: false,
            },
        )
        .expect("create_view");
    let set = b
        .create_binding_set(&[BindingEntry {
            binding: 32,
            stages: StageSet::FRAGMENT,
            resource: BindingResource::Texture(&whole),
        }])
        .expect("create_binding_set");
    let load = program(&mut b, LOAD_LEVEL_1_LAYER_1, "vs", "fs");
    let rs = raster(&mut b, CullMode::None);
    let (target, tv) = rgba8_target(&mut b, 1);
    let one = viewport(1, 1);
    pass_of(
        &mut b,
        &color_pass::<B>(&tv, LoadOp::Clear([0; 4])),
        &[DrawCall {
            bindings: [Some(&set), None, None, None],
            ..call(
                &load,
                &bl,
                &ds,
                &rs,
                &vl,
                &streams,
                &one,
                Topology::TriangleStrip,
                vertices(0, 4),
            )
        }],
    );
    let loaded = read_texture(&mut b, region(&target, 0, 0, 0, 0), extent(1, 1, 1), 4);
    let want = [82u8, 0, 0, 255];
    assert!(
        loaded.iter().zip(&want).all(|(g, w)| g.abs_diff(*w) <= 1),
        "loaded {loaded:?}, expected {want:?} within 1"
    );
    ok(&mut b);
}

/// A pass resolves into the level and layer its resolve view names, from the colour slot that
/// names it. Colour slot 1 is a 2 by 2 `rgba8unorm` attachment of 4 samples cleared to (0.2, 0.4,
/// 0.6, 0.8) that resolves into a view of level 1 of layer 1 of a 4 by 4 texture of two levels and
/// two layers, whose every texel held 9; slot 0 another such attachment cleared to (1, 0, 0, 1)
/// with no resolve target. That subresource holds 51, 102, 153 and 204, the others keep 9.
pub fn a_pass_resolves_into_the_level_and_layer_of_its_resolve_view<B: Gpu>(mut b: B) {
    let format = Format::Rgba8Unorm;
    needs(
        &b,
        format,
        FormatUse::RENDER | FormatUse::RESOLVE | FormatUse::COPY_OUT,
    );
    if !b.caps().formats.takes_samples(format, 4) {
        return;
    }
    let ms = b
        .create_texture(&TextureDesc {
            dimension: TextureDimension::D2,
            format,
            width: 2,
            height: 2,
            depth_or_layers: 1,
            mip_levels: 1,
            samples: 4,
            usage: TextureUsage::RENDER,
            cube: false,
            reinterpret: false,
        })
        .expect("create_texture");
    let mv = view(&mut b, &ms, format);
    let first = b
        .create_texture(&TextureDesc {
            dimension: TextureDimension::D2,
            format,
            width: 2,
            height: 2,
            depth_or_layers: 1,
            mip_levels: 1,
            samples: 4,
            usage: TextureUsage::RENDER,
            cube: false,
            reinterpret: false,
        })
        .expect("create_texture");
    let fv = view(&mut b, &first, format);
    let usage = TextureUsage::RENDER | TextureUsage::COPY_SRC | TextureUsage::COPY_DST;
    let t = texture(&mut b, format, (4, 4), 2, 2, usage);
    let side = |mip: u32| 4u32 >> mip;
    for mip in 0..2 {
        for layer in 0..2 {
            b.write_texture(
                &region(&t, mip, layer, 0, 0),
                extent(side(mip), side(mip), 1),
                &[9u8; 64][..(4 * side(mip) * side(mip)) as usize],
                4 * side(mip),
                side(mip),
                WriteMode::Ordered,
            );
        }
    }
    let rv = b
        .create_view(
            &t,
            &TextureViewDesc {
                format,
                dimension: ViewDimension::D2,
                base_mip: 1,
                mip_count: 1,
                base_layer: 1,
                layer_count: 1,
                stencil: false,
            },
        )
        .expect("create_view");
    let mut pass = color_pass::<B>(&fv, LoadOp::Clear(f32_bits([1.0, 0.0, 0.0, 1.0])));
    pass.colors[1] = Some(ColorAttachment {
        view: &mv,
        depth_slice: 0,
        resolve: Some(&rv),
        load: LoadOp::Clear(f32_bits([0.2, 0.4, 0.6, 0.8])),
        store: StoreOp::Store,
    });
    pass_of(&mut b, &pass, &[]);
    for mip in 0..2 {
        for layer in 0..2 {
            let got = read_texture(
                &mut b,
                region(&t, mip, layer, 0, 0),
                extent(side(mip), side(mip), 1),
                4,
            );
            let want = if (mip, layer) == (1, 1) {
                [51u8, 102, 153, 204].repeat(4)
            } else {
                vec![9; (4 * side(mip) * side(mip)) as usize]
            };
            assert_eq!(got, want, "level {mip}, layer {layer}");
        }
    }
    ok(&mut b);
}

/// A draw into a 16-bit packed format holds the format's own bits wherever it draws: level 1 of
/// layer 1 of a 2D array of two levels and two layers, and slice 1 of a 3D texture of two slices.
/// The draw writes (0.3, 0.45, 0.8, 1); `b5g6r5unorm` holds red 9 of 31, green 28 of 63 and blue
/// 25 of 31, `bgr5a1unorm` red 9, green 14 and blue 25 of 31 and alpha 1, which load as 74, 113 (115
/// for 5 bits), 206 and 255 out of 255, within 1. (Each channel rounds alike from the float and
/// from its 8-bit value cut to the format's bits, as Mesa's llvmpipe stores it.)
pub fn a_draw_into_a_16_bit_packed_level_layer_or_slice_holds_its_bits<B: Gpu>(mut b: B) {
    const DRAWN: &str = "
    @vertex fn vs(@location(0) p: vec2<f32>) -> @builtin(position) vec4<f32> {
        return vec4<f32>(p, 0.5, 1.0);
    }
    @fragment fn fs() -> @location(0) vec4<f32> {
        return vec4<f32>(0.3, 0.45, 0.8, 1.0);
    }
    ";
    let drawn = program(&mut b, DRAWN, "vs", "fs");
    let quad = vertex_buffer(&mut b, &QUAD);
    let bl = blend(&mut b, opaque());
    let ds = depth_test(&mut b, None, false);
    let rs = raster(&mut b, CullMode::None);
    let vl = positions(&mut b);
    let streams = [Some(VertexBinding {
        buffer: &quad,
        offset: 0,
    })];
    let (target, tv) = rgba8_target(&mut b, 1);
    for (format, want) in [
        (Format::B5g6r5Unorm, [74u8, 113, 206, 255]),
        (Format::Bgr5a1Unorm, [74, 115, 206, 255]),
    ] {
        if !b.caps().formats.uses[format as usize].contains(FormatUse::RENDER | FormatUse::SAMPLE) {
            continue;
        }
        for three_d in [false, true] {
            let t = b
                .create_texture(&TextureDesc {
                    dimension: if three_d {
                        TextureDimension::D3
                    } else {
                        TextureDimension::D2
                    },
                    format,
                    width: 4,
                    height: 4,
                    depth_or_layers: 2,
                    mip_levels: if three_d { 1 } else { 2 },
                    samples: 1,
                    usage: TextureUsage::RENDER | TextureUsage::SAMPLE,
                    cube: false,
                    reinterpret: false,
                })
                .expect("create_texture");
            let into = b
                .create_view(
                    &t,
                    &TextureViewDesc {
                        format,
                        dimension: if three_d {
                            ViewDimension::D3
                        } else {
                            ViewDimension::D2
                        },
                        base_mip: u32::from(!three_d),
                        mip_count: 1,
                        base_layer: u32::from(!three_d),
                        layer_count: 1,
                        stencil: false,
                    },
                )
                .expect("create_view");
            let side = if three_d { 4 } else { 2 };
            let mut pass = color_pass::<B>(&into, LoadOp::Clear([0; 4]));
            if let Some(c) = pass.colors[0].as_mut() {
                c.depth_slice = u32::from(three_d);
            }
            let vp = viewport(side, side);
            pass_of(
                &mut b,
                &pass,
                &[call(
                    &drawn,
                    &bl,
                    &ds,
                    &rs,
                    &vl,
                    &streams,
                    &vp,
                    Topology::TriangleStrip,
                    vertices(0, 4),
                )],
            );
            let whole = b
                .create_view(
                    &t,
                    &TextureViewDesc {
                        format,
                        dimension: if three_d {
                            ViewDimension::D3
                        } else {
                            ViewDimension::D2Array
                        },
                        base_mip: 0,
                        mip_count: if three_d { 1 } else { 2 },
                        base_layer: 0,
                        layer_count: if three_d { 1 } else { 2 },
                        stencil: false,
                    },
                )
                .expect("create_view");
            let set = b
                .create_binding_set(&[BindingEntry {
                    binding: 32,
                    stages: StageSet::FRAGMENT,
                    resource: BindingResource::Texture(&whole),
                }])
                .expect("create_binding_set");
            let source = if three_d {
                LOAD_SLICE_1
            } else {
                LOAD_LEVEL_1_LAYER_1
            };
            let load = program(&mut b, source, "vs", "fs");
            let one = viewport(1, 1);
            pass_of(
                &mut b,
                &color_pass::<B>(&tv, LoadOp::Clear([0; 4])),
                &[DrawCall {
                    bindings: [Some(&set), None, None, None],
                    ..call(
                        &load,
                        &bl,
                        &ds,
                        &rs,
                        &vl,
                        &streams,
                        &one,
                        Topology::TriangleStrip,
                        vertices(0, 4),
                    )
                }],
            );
            let got = read_texture(&mut b, region(&target, 0, 0, 0, 0), extent(1, 1, 1), 4);
            let what = if three_d {
                "slice 1 of a 3D texture"
            } else {
                "level 1 of layer 1"
            };
            if got.iter().zip(&want).any(|(g, w)| g.abs_diff(*w) > 1) {
                panic!("{format:?}, {what}: {got:?}, expected {want:?} within 1");
            }
            b.destroy(Object::BindingSet(set));
            b.destroy(Object::Program(load));
        }
    }
    ok(&mut b);
}

/// Generates mips twice over two level ranges of one texture and states both levels after each call.
pub fn generate_mips_fills_the_levels_each_call_names<B: Gpu>(mut b: B) {
    // `generate_mips` fills the levels each call names: a three-level 4 by 4 texture of grey 200 at level 0
    // and 0 below, levels 1 to 2 generated, then level 0 written with 100 and levels 1 to 3 generated.

    // A level of one colour averages to that colour, so level 1 is 200 and level 2 still 0 after the first,
    // and both are 100 after the second.
    needs(
        &b,
        Format::Rgba8Unorm,
        FormatUse::RENDER | FormatUse::SAMPLE | FormatUse::FILTER | FormatUse::COPY_OUT,
    );
    let desc = TextureDesc {
        dimension: TextureDimension::D2,
        format: Format::Rgba8Unorm,
        width: 4,
        height: 4,
        depth_or_layers: 1,
        mip_levels: 3,
        samples: 1,
        usage: TextureUsage::RENDER
            | TextureUsage::SAMPLE
            | TextureUsage::COPY_SRC
            | TextureUsage::COPY_DST,
        cube: false,
        reinterpret: false,
    };
    let t = b.create_texture(&desc).expect("create_texture");
    let fill = |b: &mut B, mip: u32, value: u8| {
        let side = 4 >> mip;
        b.write_texture(
            &region(&t, mip, 0, 0, 0),
            extent(side, side, 1),
            &vec![value; (4 * side * side) as usize],
            4 * side,
            side,
            WriteMode::Ordered,
        );
    };
    fill(&mut b, 0, 200);
    fill(&mut b, 1, 0);
    fill(&mut b, 2, 0);
    for (value, mips, levels) in [(200u8, 1..2, [200u8, 0]), (100, 1..3, [100, 100])] {
        fill(&mut b, 0, value);
        b.generate_mips(&t, &desc, Format::Rgba8Unorm, mips, 0..1)
            .expect("generate_mips");
        for (level, want) in [1u32, 2].into_iter().zip(levels) {
            let side = 4 >> level;
            let got = read_texture(&mut b, region(&t, level, 0, 0, 0), extent(side, side, 1), 4);
            let texels = (side * side) as usize;
            assert_close(&got, &vec![want; 4 * texels], 1, 4, side as usize);
        }
        ok(&mut b);
    }
}

/// Mip levels generated for some layers leave the others' levels as they were. A 4 by 4
/// `rgba8unorm` texture of two layers and three levels, level 0 of every layer one value (layer 0
/// 200, layer 1 100) and every lower level written 7 before each generation: levels 1 and 2
/// generated for layer 1 alone become 100, layer 0's stay 7; for layer 0 alone, they become 200
/// and layer 1's stay 7. Ranges reaching past the last level and layer name those there are: both layers' become their own.
pub fn mips_generated_for_some_layers_leave_the_others<B: Gpu>(mut b: B) {
    needs(
        &b,
        Format::Rgba8Unorm,
        FormatUse::RENDER | FormatUse::COPY_OUT,
    );
    let desc = TextureDesc {
        dimension: TextureDimension::D2,
        format: Format::Rgba8Unorm,
        width: 4,
        height: 4,
        depth_or_layers: 2,
        mip_levels: 3,
        samples: 1,
        usage: TextureUsage::RENDER
            | TextureUsage::SAMPLE
            | TextureUsage::COPY_SRC
            | TextureUsage::COPY_DST,
        cube: false,
        reinterpret: false,
    };
    let t = b.create_texture(&desc).expect("create_texture");
    let write = |b: &mut B| {
        for layer in 0..2u32 {
            for mip in 0..3u32 {
                let side = 4 >> mip;
                let value = match (mip, layer) {
                    (0, 0) => 200,
                    (0, _) => 100,
                    _ => 7,
                };
                b.write_texture(
                    &region(&t, mip, layer, 0, 0),
                    extent(side, side, 1),
                    &vec![value; (4 * side * side) as usize],
                    4 * side,
                    side,
                    WriteMode::Ordered,
                );
            }
        }
    };
    for (mips, layers, levels) in [
        (1..3, 1..2, [7u8, 100]),
        (1..3, 0..1, [200, 7]),
        (0..u32::MAX, 0..u32::MAX, [200, 100]),
        (1..u32::MAX, 1..u32::MAX, [7, 100]),
    ] {
        write(&mut b);
        b.generate_mips(&t, &desc, Format::Rgba8Unorm, mips, layers.clone())
            .expect("generate_mips");
        for (layer, want) in [0u32, 1].into_iter().zip(levels) {
            for level in [1u32, 2] {
                let side = 4 >> level;
                let got = read_texture(
                    &mut b,
                    region(&t, level, layer, 0, 0),
                    extent(side, side, 1),
                    4,
                );
                let texels = (side * side) as usize;
                assert_eq!(
                    got,
                    vec![want; 4 * texels],
                    "layer {layer} level {level} after layers {layers:?}"
                );
            }
        }
    }
    ok(&mut b);
}

/// The levels of a 2D texture, an array and a volume of one format, made in turn on one device and again: each texel of a level is the
/// average of the four above it in its own layer, and of a volume of the eight above it, so of two slices: one, two and four of them.
pub fn levels_of_an_array_and_a_volume_take_turns<B: Gpu>(mut b: B) {
    let format = Format::Rgba8Unorm;
    needs(&b, format, FormatUse::RENDER | FormatUse::COPY_OUT);
    let (d2, d3) = (TextureDimension::D2, TextureDimension::D3);
    // What each layer or slice of level 0 holds, and those of level 1.
    let kinds: [(_, &[u8], &[u8]); 5] = [
        (d2, &[100], &[100]),
        (d2, &[30, 90], &[30, 90]),
        (d3, &[40, 80, 120, 200], &[60, 160]),
        (d2, &[10, 50, 150, 250], &[10, 50, 150, 250]),
        (
            d3,
            &[20, 40, 50, 90, 100, 160, 200, 240],
            &[30, 70, 130, 220],
        ),
    ];
    let side = 4;
    let made = kinds.map(|(dimension, layers, _)| {
        let desc = TextureDesc {
            dimension,
            format,
            width: side,
            height: side,
            depth_or_layers: layers.len() as u32,
            mip_levels: 2,
            samples: 1,
            usage: TextureUsage::RENDER
                | TextureUsage::SAMPLE
                | TextureUsage::COPY_SRC
                | TextureUsage::COPY_DST,
            cube: false,
            reinterpret: false,
        };
        let texture = b.create_texture(&desc).expect("create_texture");
        (desc, texture)
    });
    for turn in 0..2 {
        for ((desc, texture), (dimension, first, second)) in made.iter().zip(&kinds) {
            let volume = *dimension == d3;
            // A volume's slices are the rows of images of its one layer.
            let at = |mip, n: usize| {
                let n = n as u32;
                let mut region = region(texture, mip, if volume { 0 } else { n }, 0, 0);
                region.origin.z = if volume { n } else { 0 };
                region
            };
            for (n, value) in first.iter().enumerate() {
                let bytes = [*value; 64];
                let whole = extent(side, side, 1);
                b.write_texture(&at(0, n), whole, &bytes, 4 * side, side, WriteMode::Ordered);
            }
            b.generate_mips(texture, desc, format, 1..2, 0..u32::MAX)
                .expect("generate_mips");
            for (n, value) in second.iter().enumerate() {
                let got = read_texture(&mut b, at(1, n), extent(side / 2, side / 2, 1), 4);
                let what = format!("{dimension:?} of {}, {n}, turn {turn}", first.len());
                assert_eq!(got, [*value; 16], "{what}");
            }
        }
    }
    ok(&mut b);
}

/// Each of as many targets as there may be, of colours, of whole numbers and of signed ones, is cleared to its own numbers as its own kind.
pub fn each_target_is_cleared_by_its_own_numbers<B: Gpu>(mut b: B) {
    let kinds = [Format::Rgba8Unorm, Format::Rgba8Uint, Format::Rgba8Sint];
    let count = b.caps().limits.color_targets as usize;
    let usage = TextureUsage::RENDER | TextureUsage::COPY_SRC;
    // Which kind comes first moves on, so that each is at each place.
    for first in 0..kinds.len() {
        let formats: Vec<_> = (0..count)
            .map(|n| kinds[(first + n) % kinds.len()])
            .collect();
        let values: Vec<_> = (0..count as u8)
            .map(|n| [0, 1, 2, 3].map(|c| 16 * n + 5 * c))
            .collect();
        let made: Vec<_> = formats
            .iter()
            .map(|&format| {
                let made = texture(&mut b, format, (1, 1), 1, 1, usage);
                let whole = view(&mut b, &made, format);
                (made, whole)
            })
            .collect();
        let mut colors: [_; MAX_COLOR_TARGETS] = Default::default();
        for (n, (slot, (_, view))) in colors.iter_mut().zip(&made).enumerate() {
            let of_kind = |v: u8| match formats[n] {
                Format::Rgba8Unorm => (f32::from(v) / 255.0).to_bits(),
                _ => u32::from(v),
            };
            let value = LoadOp::Clear(values[n].map(of_kind));
            *slot = color_pass::<B>(view, value).colors[0].take();
        }
        let cleared = PassDesc {
            colors,
            depth: None,
            empty: None,
            occlusion: None,
        };
        pass_of(&mut b, &cleared, &[]);
        for (n, (texture, _)) in made.iter().enumerate() {
            let got = read_texture(&mut b, region(texture, 0, 0, 0, 0), extent(1, 1, 1), 4);
            assert_eq!(got, values[n], "target {n} of {formats:?}");
        }
    }
    ok(&mut b);
}

/// Each target whose format holds no alpha is read as opaque after a draw gives it another, wherever it is among those that hold one.
pub fn a_target_without_alpha_stays_opaque_at_each_place<B: Gpu>(mut b: B) {
    const DRAWN: &str = "
struct Out {
    @location(0) a: vec4<f32>, @location(1) b: vec4<f32>, @location(2) c: vec4<f32>, @location(3) d: vec4<f32>,
}
@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
    return vec4<f32>(f32(i & 1u) * 4.0 - 1.0, f32(i >> 1u) * 4.0 - 1.0, 0.5, 1.0);
}
@fragment fn fs() -> Out {
    let given = vec4<f32>(0.2, 0.4, 0.6, 0.2);
    return Out(given, given, given, given);
}";
    const SEEN: &str = "
@group(0) @binding(32) var t: texture_2d<f32>;
@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
    return vec4<f32>(f32(i & 1u) * 4.0 - 1.0, f32(i >> 1u) * 4.0 - 1.0, 0.5, 1.0);
}
@fragment fn fs() -> @location(0) vec4<f32> { return textureLoad(t, vec2<i32>(0), 0); }";
    const TARGETS: usize = 4;
    let layout = VertexLayoutDesc {
        streams: [None; MAX_VERTEX_STREAMS],
        attributes: [None; MAX_VERTEX_STREAMS],
    };
    let vl = b
        .create_vertex_layout(&layout)
        .expect("create_vertex_layout");
    let p = program(&mut b, DRAWN, "vs", "fs");
    let seen = program(&mut b, SEEN, "vs", "fs");
    let bl = blend(&mut b, opaque());
    let ds = depth_test(&mut b, None, false);
    let rs = raster(&mut b, CullMode::None);
    let vp = viewport(1, 1);
    for format in [Format::Bgrx8Unorm, Format::B5g6r5Unorm] {
        if !b.caps().formats.uses[format as usize].contains(FormatUse::RENDER) {
            continue;
        }
        for without in [0b0001u32, 0b0010, 0b0100, 0b1000, 0b1111] {
            let usage = TextureUsage::RENDER | TextureUsage::SAMPLE;
            let made: [_; TARGETS] = core::array::from_fn(|n| {
                let lacks = without >> n & 1 == 1;
                let format = if lacks { format } else { Format::Rgba8Unorm };
                let texture = texture(&mut b, format, (1, 1), 1, 1, usage);
                (view(&mut b, &texture, format), lacks)
            });
            let mut colors: [_; MAX_COLOR_TARGETS] = Default::default();
            for (slot, (view, _)) in colors.iter_mut().zip(&made) {
                *slot = color_pass::<B>(view, LoadOp::Clear([0; 4])).colors[0].take();
            }
            let list = Topology::TriangleList;
            let whole = vertices(0, 3);
            let drawn = call(&p, &bl, &ds, &rs, &vl, &[], &vp, list, whole);
            let into = PassDesc {
                colors,
                depth: None,
                empty: None,
                occlusion: None,
            };
            pass_of(&mut b, &into, &[drawn]);
            for (n, (view, lacks)) in made.iter().enumerate() {
                let set = b.create_binding_set(&[loaded::<B>(32, view)]);
                let set = set.expect("create_binding_set");
                let (told, target) = rgba8_target(&mut b, 1);
                let shown = DrawCall {
                    bindings: [Some(&set), None, None, None],
                    ..call(&seen, &bl, &ds, &rs, &vl, &[], &vp, list, vertices(0, 3))
                };
                let into = color_pass::<B>(&target, LoadOp::Clear([0; 4]));
                pass_of(&mut b, &into, &[shown]);
                let got = read_texture(&mut b, region(&told, 0, 0, 0, 0), extent(1, 1, 1), 4);
                let want = if *lacks { 255 } else { 51 };
                assert_eq!(got[3], want, "{format:?} at {without:#06b}, target {n}");
            }
        }
    }
    ok(&mut b);
}

/// Draws with alpha to coverage on, then off, then on, into four samples, and states the resolved picture twice.
pub fn each_draw_takes_its_own_alpha_to_coverage<B: Gpu>(mut b: B) {
    // Each draw takes its own blend block's alpha to coverage, which covers no sample at alpha 0 and every
    // sample at alpha 1: on a four-sample target cleared to opaque black, red 0.8 of alpha 0 over the left
    // half with alpha to coverage covers nothing, then over column 2 without it writes all four samples, then
    // white over column 3 with it covers all four;

    // resolved, the left half is black, column 2 (204, 0, 0, 0) and column 3 white.

    // Twice, in two passes. Where the back end draws into four samples.
    let n: u32 = 4;
    let Some((_, msv)) = four_sample_target(&mut b, n) else {
        return;
    };
    let (t, v) = rgba8_target(&mut b, n);
    let quads = column_quads(
        n,
        &[(0, 2, 0.8, false), (2, 3, 0.8, false), (3, 4, 1.0, false)],
    );
    let vb = vertex_buffer(&mut b, &quads);
    let programs = [
        program(&mut b, VALUED, "half", "transparent"),
        program(&mut b, VALUED, "half", "grey"),
    ];
    let coverage = |b: &mut B, alpha_to_coverage| {
        b.create_blend(&BlendDesc {
            targets: [opaque(); MAX_COLOR_TARGETS],
            same_for_all: true,
            alpha_to_coverage,
            logic_op: None,
        })
        .expect("create_blend")
    };
    let blocks = [coverage(&mut b, true), coverage(&mut b, false)];
    // (block, program)
    let draws = [(0, 0), (1, 0), (0, 1)];
    let ds = depth_test(&mut b, None, false);
    let rs = raster(&mut b, CullMode::None);
    let vl = positions_and_values(&mut b);
    let vp = viewport(n, n);
    let streams = [Some(VertexBinding {
        buffer: &vb,
        offset: 0,
    })];
    let calls: Vec<_> = draws
        .iter()
        .enumerate()
        .map(|(i, &(block, program))| {
            call(
                &programs[program],
                &blocks[block],
                &ds,
                &rs,
                &vl,
                &streams,
                &vp,
                Topology::TriangleStrip,
                vertices(4 * i as u32, 4),
            )
        })
        .collect();
    let mut pass = color_pass::<B>(&msv, LoadOp::Clear(f32_bits([0.0, 0.0, 0.0, 1.0])));
    if let Some(c) = &mut pass.colors[0] {
        c.resolve = Some(&v);
    }
    let want = picture(n, |x, _| match x {
        0 | 1 => [0, 0, 0, 255],
        2 => [unorm8(0.8), 0, 0, 0],
        _ => [255; 4],
    });
    for _ in 0..2 {
        pass_of(&mut b, &pass, &calls);
        let got = read_texture(&mut b, region(&t, 0, 0, 0, 0), extent(n, n, 1), 4);
        assert_close(&got, &want, 1, 4, n as usize);
    }
    ok(&mut b);
}

/// A blend block the same for all targets gives each target the first one's blend and channels, whatever it says of the others, and
/// one alike but for that gives each its own: red over green, added or not, into two targets.
pub fn a_blend_the_same_for_all_is_the_first_targets<B: Gpu>(mut b: B) {
    const N: u32 = 2;
    const RED: &str = "
struct O { @location(0) a: vec4<f32>, @location(1) b: vec4<f32> }
@fragment fn fs() -> O { return O(vec4<f32>(1.0, 0.0, 0.0, 1.0), vec4<f32>(1.0, 0.0, 0.0, 1.0)); }";
    let covering = vertex_buffer(&mut b, &[-1.0, -1.0, 3.0, -1.0, -1.0, 3.0]);
    let vertex = shader(&mut b, CONSTANT, "vs", ShaderStage::Vertex);
    let fragment = shader(&mut b, RED, "fs", ShaderStage::Fragment);
    let p = Program::Render {
        vertex: &vertex,
        fragment: Some(&fragment),
    };
    let p = b.create_program(&p).expect("create_program");
    let one = BlendComponent {
        src: BlendFactor::One,
        dst: BlendFactor::One,
        op: BlendOp::Add,
    };
    let added = RenderTargetBlend {
        blend: Some((one, one)),
        writes: ColorWrites::all(),
    };
    let none = RenderTargetBlend {
        blend: None,
        writes: ColorWrites::empty(),
    };
    let ds = depth_test(&mut b, None, false);
    let rs = raster(&mut b, CullMode::None);
    let vl = positions(&mut b);
    let vp = viewport(N, N);
    let streams = [Some(VertexBinding {
        buffer: &covering,
        offset: 0,
    })];
    let (sum, over, left) = ([255, 255, 0, 255], [255, 0, 0, 255], [0, 255, 0, 0]);
    let independent = b.caps().features.contains(Features::INDEPENDENT_BLEND);
    let ways = [
        (added, none, sum, left),
        (opaque(), added, over, sum),
        (added, opaque(), sum, over),
    ];
    let same = ways.map(|way| (way, true));
    let apart = ways.map(|way| (way, false)).into_iter();
    for ((first, others, texel, other), same_for_all) in
        same.into_iter().chain(apart.filter(|_| independent))
    {
        let mut targets = [others; MAX_COLOR_TARGETS];
        targets[0] = first;
        let texels = [texel, if same_for_all { texel } else { other }];
        let bl = b
            .create_blend(&BlendDesc {
                targets,
                same_for_all,
                alpha_to_coverage: false,
                logic_op: None,
            })
            .expect("create_blend");
        let made = [(); 2].map(|()| rgba8_target(&mut b, N));
        let green = LoadOp::Clear(f32_bits([0.0, 1.0, 0.0, 0.0]));
        let mut pass = color_pass::<B>(&made[0].1, green);
        pass.colors[1] = color_pass::<B>(&made[1].1, green).colors[0].take();
        let topology = Topology::TriangleList;
        let drawn = call(
            &p,
            &bl,
            &ds,
            &rs,
            &vl,
            &streams,
            &vp,
            topology,
            vertices(0, 3),
        );
        pass_of(&mut b, &pass, &[drawn]);
        for (i, (t, _)) in made.iter().enumerate() {
            let got = read_texture(&mut b, region(t, 0, 0, 0, 0), extent(N, N, 1), 4);
            let want = texels[i].repeat((N * N) as usize);
            assert_eq!(
                got, want,
                "target {i} of {first:?} beside {others:?}, the same for all: {same_for_all}"
            );
        }
    }
    ok(&mut b);
}

/// A program reads the streams of the locations it names: a stream of the layout it reads nothing from needs no buffer, the
/// first or the second of two, or neither of them where it reads none.
pub fn a_stream_no_program_reads_may_go_unbound<B: Gpu>(mut b: B) {
    const READS: &str = "
    fn over(i: u32) -> vec2<f32> { return vec2<f32>(f32(i & 1u), f32(i >> 1u)) * 4.0 - 1.0; }
    @vertex fn first(@location(0) p: vec2<f32>) -> @builtin(position) vec4<f32> {
        return vec4<f32>(p, 0.0, 1.0);
    }
    @vertex fn second(@location(1) p: vec2<f32>) -> @builtin(position) vec4<f32> {
        return vec4<f32>(p, 0.0, 1.0);
    }
    @vertex fn neither(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
        return vec4<f32>(over(i), 0.0, 1.0);
    }
    ";
    let covering = vertex_buffer(&mut b, &[-1.0, -1.0, 3.0, -1.0, -1.0, 3.0]);
    let fragment = shader(&mut b, CONSTANT, "fs", ShaderStage::Fragment);
    let layout = two_streams(&mut b, StepMode::Vertex);
    let bl = blend(&mut b, opaque());
    let ds = depth_test(&mut b, None, false);
    let rs = raster(&mut b, CullMode::None);
    let vp = viewport(2, 2);
    let (t, v) = rgba8_target(&mut b, 2);
    for (entry, bound) in [
        ("first", [true, false]),
        ("second", [false, true]),
        ("neither", [false, false]),
        ("neither", [true, false]),
        ("first", [true, true]),
    ] {
        let vertex = shader(&mut b, READS, entry, ShaderStage::Vertex);
        let p = Program::Render {
            vertex: &vertex,
            fragment: Some(&fragment),
        };
        let p = b.create_program(&p).expect("create_program");
        let streams = bound.map(|bound| {
            bound.then_some(VertexBinding {
                buffer: &covering,
                offset: 0,
            })
        });
        let topology = Topology::TriangleList;
        let drawn = call(
            &p,
            &bl,
            &ds,
            &rs,
            &layout,
            &streams,
            &vp,
            topology,
            vertices(0, 3),
        );
        let cleared = color_pass::<B>(&v, LoadOp::Clear([0; 4]));
        pass_of(&mut b, &cleared, &[drawn]);
        let got = read_texture(&mut b, region(&t, 0, 0, 0, 0), extent(2, 2, 1), 4);
        assert_eq!(got, ROUNDED_BYTES.repeat(4), "{entry} of {bound:?}");
    }
    ok(&mut b);
}

/// A blend into a normalised target takes the colour drawn and the blend constant clamped to the target's range before it
/// scales them, and one into a float target takes both as they are (WebGPU and Direct3D): over 0.5, a colour of (2, -1, 0.5)
/// scaled by a constant of (0.25, 0.5, 2) and added.
pub fn a_blend_clamps_what_a_normalised_target_cannot_hold<B: Gpu>(mut b: B) {
    const FAR: &str = "
    struct Two { @location(0) a: vec4<f32>, @location(1) b: vec4<f32> }
    @fragment fn fs() -> Two { return Two(vec4<f32>(2.0, -1.0, 0.25, 4.0), vec4<f32>(2.0, -1.0, 0.25, 4.0)); }
    ";
    let covering = vertex_buffer(&mut b, &[-1.0, -1.0, 3.0, -1.0, -1.0, 3.0]);
    let vertex = shader(&mut b, CONSTANT, "vs", ShaderStage::Vertex);
    let fragment = shader(&mut b, FAR, "fs", ShaderStage::Fragment);
    let p = Program::Render {
        vertex: &vertex,
        fragment: Some(&fragment),
    };
    let p = b.create_program(&p).expect("create_program");
    let scaled = BlendComponent {
        src: BlendFactor::Constant,
        dst: BlendFactor::One,
        op: BlendOp::Add,
    };
    let kept = BlendComponent {
        src: BlendFactor::Zero,
        dst: BlendFactor::One,
        op: BlendOp::Add,
    };
    let scaled = RenderTargetBlend {
        blend: Some((scaled, kept)),
        writes: ColorWrites::all(),
    };
    let bl = blend(&mut b, scaled);
    let ds = depth_test(&mut b, None, false);
    let rs = raster(&mut b, CullMode::None);
    let vl = positions(&mut b);
    let vp = viewport(1, 1);
    let streams = [Some(VertexBinding {
        buffer: &covering,
        offset: 0,
    })];
    // 0.5 + 1 * 0.25, 0.5 + 0 * 0.5 and 0.5 + 0.25 * 1; and 0.5 + 2 * 0.25, 0.5 - 1 * 0.5 and 0.5 + 0.25 * 2.
    let half = half::f16::from_f32;
    let halves = [1.0, 0.0, 1.0, 1.0].map(|v| half(v).to_le_bytes()).concat();
    let uses = FormatUse::RENDER | FormatUse::BLEND | FormatUse::COPY_OUT;
    let held = [
        (Format::Rgba8Unorm, vec![191, 128, 191, 255]),
        (Format::Rgba16Float, halves),
    ];
    let held = held
        .iter()
        .filter(|(format, _)| b.caps().formats.uses[*format as usize].contains(uses));
    let held: Vec<_> = held.collect();
    // The two in one pass, in either order; where a device blends one of them alone, that one twice.
    for order in [[0, 1], [1, 0]] {
        let targets = order.map(|n| {
            let (format, want) = held[n % held.len()];
            let usage = TextureUsage::RENDER | TextureUsage::COPY_SRC;
            let t = texture(&mut b, *format, (1, 1), 1, 1, usage);
            let v = view(&mut b, &t, *format);
            (t, v, want)
        });
        let clear = LoadOp::Clear(f32_bits([0.5, 0.5, 0.5, 1.0]));
        let mut pass = color_pass::<B>(&targets[0].1, clear);
        pass.colors[1] = Some(ColorAttachment {
            view: &targets[1].1,
            depth_slice: 0,
            resolve: None,
            load: clear,
            store: StoreOp::Store,
        });
        let topology = Topology::TriangleList;
        let drawn = DrawCall {
            blend_constant: f32_bits([0.25, 0.5, 2.0, 1.0]),
            ..call(
                &p,
                &bl,
                &ds,
                &rs,
                &vl,
                &streams,
                &vp,
                topology,
                vertices(0, 3),
            )
        };
        pass_of(&mut b, &pass, &[drawn]);
        for (t, _, want) in &targets {
            let got = read_texture(&mut b, region(t, 0, 0, 0, 0), extent(1, 1, 1), want.len());
            assert_close(&got, want, 1, want.len(), 1);
        }
    }
    ok(&mut b);
}

/// A program that does not run per sample gives every sample of a pixel it covers one colour, that of the pixel's centre, and
/// alpha to coverage takes an alpha past its range as its nearest end: white where the program finds itself at a centre.
pub fn a_pixels_samples_take_the_colour_of_its_centre<B: Gpu>(mut b: B) {
    const CENTRES: &str = "
struct V { @builtin(position) p: vec4<f32>, @location(0) at: vec2<f32> }
@vertex fn vs(@location(0) p: vec2<f32>) -> V {
    return V(vec4<f32>(p, 0.5, 1.0), (p + 1.0) * 2.0);
}
fn white(v: V) -> f32 {
    let off = abs(fract(v.at) - 0.5);
    return select(0.0, 1.0, max(off.x, off.y) < 0.02);
}
@fragment fn all(v: V) -> @location(0) vec4<f32> { return vec4<f32>(vec3<f32>(white(v)), 1e10); }
@fragment fn none(v: V) -> @location(0) vec4<f32> { return vec4<f32>(vec3<f32>(white(v)), -2.0); }";
    let n: u32 = 4;
    let Some((_, msv)) = four_sample_target(&mut b, n) else {
        return;
    };
    let (t, v) = rgba8_target(&mut b, n);
    let covering = vertex_buffer(&mut b, &[-1.0, -1.0, 3.0, -1.0, -1.0, 3.0]);
    let programs = ["all", "none"].map(|entry| program(&mut b, CENTRES, "vs", entry));
    let blocks = [false, true].map(|alpha_to_coverage| {
        b.create_blend(&BlendDesc {
            targets: [opaque(); MAX_COLOR_TARGETS],
            same_for_all: true,
            alpha_to_coverage,
            logic_op: None,
        })
        .expect("create_blend")
    });
    let ds = depth_test(&mut b, None, false);
    let rs = raster(&mut b, CullMode::None);
    let vl = positions(&mut b);
    let vp = viewport(n, n);
    let streams = [Some(VertexBinding {
        buffer: &covering,
        offset: 0,
    })];
    for (p, block, red) in [(0, 0, 255), (0, 1, 255), (1, 0, 255), (1, 1, 51)] {
        let mut pass = color_pass::<B>(&msv, LoadOp::Clear(f32_bits([0.2, 0.2, 0.2, 1.0])));
        if let Some(c) = &mut pass.colors[0] {
            c.resolve = Some(&v);
        }
        let topology = Topology::TriangleList;
        let (p, bl) = (&programs[p], &blocks[block]);
        let drawn = call(
            p,
            bl,
            &ds,
            &rs,
            &vl,
            &streams,
            &vp,
            topology,
            vertices(0, 3),
        );
        pass_of(&mut b, &pass, &[drawn]);
        let got = read_texture(&mut b, region(&t, 0, 0, 0, 0), extent(n, n, 1), 4);
        let reds: Vec<u8> = got.iter().step_by(4).copied().collect();
        assert_eq!(reds, [red; 16], "red {red}, alpha to coverage {block}");
    }
    ok(&mut b);
}

/// Draws with raster blocks that each change one value of the block before, and states the picture twice.
pub fn each_draw_takes_its_own_raster_block<B: Gpu>(mut b: B) {
    // Each draw takes its own raster block, each changing one value of the one before, each draw into its own
    // column in red 0.8 (WebGPU's facing: counter-clockwise as given, y up, is front unless the block says
    // clockwise): a clockwise quad culled as a back face (column 0); one drawn with fronts culled (1);

    // a counter-clockwise one drawn with culling off (2); a clockwise one drawn as a front, culling backs
    // (3).

    // With depth cleared to 0.5 and a test of less, a quad at depth 0.5 offset by minus 1000 steps lands (4)
    // and one with no offset does not (5). Where depth clamps, a quad at depth 1.5 lands clamped (6), in red
    // 1, and one clipped does not (7).

    // Where polygons may be drawn as their edges, edges over columns 8 to 11 offset by minus 1000 steps, then
    // those columns filled, cover them; then the edges of a quad over columns 12 and 13 at depth 0.5 with no
    // offset do not pass the test.

    // Where the provoking vertex may be the first or the last, a triangle of red 0.2, 0.4 and 0.6 covering
    // column 16 takes 0.2 from its first vertex, then one covering column 17 takes 0.6 from its last. Twice,
    // in two passes.
    let n: u32 = 18;
    let (t, v) = rgba8_target(&mut b, n);
    let dv = depth_stencil_target(&mut b, Format::Depth32Float, n);
    let features = b.caps().features;
    let p = program(&mut b, VALUED, "vs", "red");
    let at_half = program(&mut b, VALUED, "half", "red");
    let bl = blend(&mut b, opaque());
    let untested = depth_test(&mut b, None, false);
    let less = depth_test(&mut b, Some(CompareFn::Less), false);
    let vl = positions_and_values(&mut b);
    let vp = viewport(n, n);
    let provoking = any_provoking(&b);
    use FrontFace::{Clockwise, CounterClockwise};
    let solid = RasterDesc {
        cull: CullMode::None,
        front: CounterClockwise,
        ..raster_desc(provoking)
    };
    let biased = RasterDesc {
        depth_bias: (-1000.0f32).to_bits(),
        ..solid
    };
    let mut descs = vec![
        RasterDesc {
            cull: CullMode::Back,
            ..solid
        },
        RasterDesc {
            cull: CullMode::Front,
            ..solid
        },
        solid,
        RasterDesc {
            cull: CullMode::Back,
            front: Clockwise,
            ..solid
        },
        biased,
    ];
    // (raster, program at depth 0.5, depth test of less, vertices, topology, the columns it covers
    // where it lands, red, lands)
    type Draw = (
        usize,
        bool,
        bool,
        Vec<f32>,
        Topology,
        core::ops::Range<u32>,
        f32,
        bool,
    );
    let quad = |c: u32, v: f32, ccw: bool| column_quads(n, &[(c, c + 1, v, ccw)]);
    let mut draws: Vec<Draw> = vec![
        (
            0,
            false,
            false,
            quad(0, 0.8, false),
            Topology::TriangleStrip,
            0..1,
            0.8,
            false,
        ),
        (
            1,
            false,
            false,
            quad(1, 0.8, false),
            Topology::TriangleStrip,
            1..2,
            0.8,
            true,
        ),
        (
            2,
            false,
            false,
            quad(2, 0.8, true),
            Topology::TriangleStrip,
            2..3,
            0.8,
            true,
        ),
        (
            3,
            false,
            false,
            quad(3, 0.8, false),
            Topology::TriangleStrip,
            3..4,
            0.8,
            true,
        ),
        (
            4,
            true,
            true,
            quad(4, 0.8, false),
            Topology::TriangleStrip,
            4..5,
            0.8,
            true,
        ),
        (
            2,
            true,
            true,
            quad(5, 0.8, false),
            Topology::TriangleStrip,
            5..6,
            0.8,
            false,
        ),
    ];
    if features.contains(Features::DEPTH_CLAMP) {
        descs.push(RasterDesc {
            depth_clip: false,
            ..solid
        });
        let clamped = descs.len() - 1;
        draws.push((
            clamped,
            false,
            false,
            quad(6, 1.5, false),
            Topology::TriangleStrip,
            6..7,
            1.5,
            true,
        ));
        draws.push((
            2,
            false,
            false,
            quad(7, 1.5, false),
            Topology::TriangleStrip,
            7..8,
            1.5,
            false,
        ));
    }
    if features.contains(Features::POLYGON_MODE) {
        // Edges through the centres of columns 8 and 11, so every pixel they light lies in 8 to 11.
        let x = |column: f32| column * 2.0 / n as f32 - 1.0;
        let (l, r) = (x(8.5), x(11.5));
        let edged = vec![l, -1.0, 0.8, l, 1.0, 0.8, r, -1.0, 0.8, r, 1.0, 0.8];
        let wide = column_quads(n, &[(8, 12, 0.8, false)]);
        descs.push(RasterDesc {
            fill: FillMode::Line,
            ..biased
        });
        descs.push(RasterDesc {
            fill: FillMode::Line,
            ..solid
        });
        let (edges_biased, edges) = (descs.len() - 2, descs.len() - 1);
        draws.push((
            edges_biased,
            true,
            true,
            edged,
            Topology::TriangleStrip,
            8..12,
            0.8,
            true,
        ));
        draws.push((
            2,
            true,
            false,
            wide,
            Topology::TriangleStrip,
            8..12,
            0.8,
            true,
        ));
        let far = column_quads(n, &[(12, 14, 0.8, false)]);
        draws.push((
            edges,
            true,
            true,
            far,
            Topology::TriangleStrip,
            12..14,
            0.8,
            false,
        ));
    }
    if features.contains(Features::PROVOKING_VERTEX_FIRST | Features::PROVOKING_VERTEX_LAST) {
        // A triangle whose right angle is column c's lower left corner, covering the column.
        let triangle = |c: u32| {
            let x = |column: u32| column as f32 * 2.0 / n as f32 - 1.0;
            let (l, r) = (x(c), x(c + 1));
            vec![l, -1.0, 0.2, l, 3.0, 0.4, 2.0 * r - l, -1.0, 0.6]
        };
        for (c, provoking, red) in [
            (16, ProvokingVertex::First, 0.2),
            (17, ProvokingVertex::Last, 0.6),
        ] {
            descs.push(raster_desc(provoking));
            let block = descs.len() - 1;
            draws.push((
                block,
                true,
                false,
                triangle(c),
                Topology::TriangleList,
                c..c + 1,
                red,
                true,
            ));
        }
    }
    let blocks: Vec<_> = descs
        .iter()
        .map(|d| b.create_raster(d).expect("create_raster"))
        .collect();
    let vb = vertex_buffer(
        &mut b,
        &draws.iter().flat_map(|d| d.3.clone()).collect::<Vec<_>>(),
    );
    let streams = [Some(VertexBinding {
        buffer: &vb,
        offset: 0,
    })];
    let mut first = 0;
    let calls: Vec<_> = draws
        .iter()
        .map(|(block, half, tested, vertices_of, topology, ..)| {
            let count = vertices_of.len() as u32 / 3;
            first += count;
            call(
                if *half { &at_half } else { &p },
                &bl,
                if *tested { &less } else { &untested },
                &blocks[*block],
                &vl,
                &streams,
                &vp,
                *topology,
                vertices(first - count, count),
            )
        })
        .collect();
    let want = picture(n, |x, _| {
        match draws.iter().rev().find(|d| d.5.contains(&x)) {
            Some(d) if d.7 => [unorm8(d.6.min(1.0)), 0, 0, 255],
            _ => [0; 4],
        }
    });
    for _ in 0..2 {
        pass_of(&mut b, &pass_with::<B>(&v, Some((&dv, 0.5, None))), &calls);
        let got = read_texture(&mut b, region(&t, 0, 0, 0, 0), extent(n, n, 1), 4);
        assert_close(&got, &want, 0, 4, n as usize);
    }
    ok(&mut b);
}

/// Draws with programs that change between draws of one pass and states the picture twice.
pub fn each_draw_runs_its_own_program<B: Gpu>(mut b: B) {
    // Each draw runs its own program: red 0.4 in column 0, green 0.4 in column 1, red 0.8 in column 2.

    // Where clip distances are declared, a program writing one distance (1, clipping nothing) draws green 0.4
    // over column 3, then one writing two (1, and a third minus x) draws red 0.8 over columns 3 to 5: it
    // lands left of x = 1/3, column 3 alone. Twice, in two passes.
    let n: u32 = 6;
    const CLIPPING: &str = "
enable clip_distances;
struct One { @builtin(position) pos: vec4<f32>, @builtin(clip_distances) d: array<f32, 1>, @location(0) @interpolate(flat) v: f32 }
struct Two { @builtin(position) pos: vec4<f32>, @builtin(clip_distances) d: array<f32, 2>, @location(0) @interpolate(flat) v: f32 }
@vertex fn one(@location(0) p: vec2<f32>, @location(1) v: f32) -> One {
    return One(vec4<f32>(p, 0.5, 1.0), array<f32, 1>(1.0), v);
}
@vertex fn two(@location(0) p: vec2<f32>, @location(1) v: f32) -> Two {
    return Two(vec4<f32>(p, 0.5, 1.0), array<f32, 2>(1.0, 1.0 / 3.0 - p.x), v);
}
@fragment fn red(@location(0) @interpolate(flat) v: f32) -> @location(0) vec4<f32> {
    return vec4<f32>(v, 0.0, 0.0, 1.0);
}
@fragment fn green(@location(0) @interpolate(flat) v: f32) -> @location(0) vec4<f32> {
    return vec4<f32>(0.0, v, 0.0, 1.0);
}
";
    let (t, v) = rgba8_target(&mut b, n);
    let clips = b.caps().features.contains(Features::CLIP_DISTANCE);
    let red = program(&mut b, VALUED, "half", "red");
    let green = program(&mut b, VALUED, "half", "green");
    let mut programs = vec![red, green];
    // (program, from column, to column, value)
    let mut draws = vec![(0, 0, 1, 0.4), (1, 1, 2, 0.4), (0, 2, 3, 0.8)];
    if clips {
        let caps = naga::valid::Capabilities::CLIP_DISTANCES;
        programs.push(program_with(&mut b, CLIPPING, "one", "green", caps));
        programs.push(program_with(&mut b, CLIPPING, "two", "red", caps));
        draws.push((2, 3, 4, 0.4));
        draws.push((3, 3, 6, 0.8));
    }
    let bl = blend(&mut b, opaque());
    let ds = depth_test(&mut b, None, false);
    let rs = raster(&mut b, CullMode::None);
    let vl = positions_and_values(&mut b);
    let vp = viewport(n, n);
    let quads: Vec<_> = draws.iter().map(|&(_, f, t, v)| (f, t, v, false)).collect();
    let vb = vertex_buffer(&mut b, &column_quads(n, &quads));
    let streams = [Some(VertexBinding {
        buffer: &vb,
        offset: 0,
    })];
    let calls: Vec<_> = draws
        .iter()
        .enumerate()
        .map(|(i, &(program, ..))| {
            call(
                &programs[program],
                &bl,
                &ds,
                &rs,
                &vl,
                &streams,
                &vp,
                Topology::TriangleStrip,
                vertices(4 * i as u32, 4),
            )
        })
        .collect();
    let (r4, r8) = ([unorm8(0.4), 0, 0, 255], [unorm8(0.8), 0, 0, 255]);
    let g4 = [0, unorm8(0.4), 0, 255];
    let want = picture(n, |x, _| match x {
        0 => r4,
        1 => g4,
        2 => r8,
        3 if clips => r8,
        _ => [0; 4],
    });
    for _ in 0..2 {
        pass_of(&mut b, &pass_with::<B>(&v, None), &calls);
        let got = read_texture(&mut b, region(&t, 0, 0, 0, 0), extent(n, n, 1), 4);
        assert_close(&got, &want, 0, 4, n as usize);
    }
    ok(&mut b);
}

/// Draws with binding sets that each change one binding of the set before, and states the picture twice.
pub fn each_draw_reads_its_own_bindings<B: Gpu>(mut b: B) {
    // Each draw reads its own binding set: a texel sampled nearest at u = 1.25 (repeat reads texel 0 of a
    // two-texel row, clamp texel 1, the last) times a uniform scale.

    // Set by set, each changing one binding of the one before, a column each: texture A repeated (A0),
    // texture B (B0), clamped (B1), the scale 0.5 of another buffer (B1 / 2), its range at the next aligned
    // offset holding 0.25 (B1 / 4), then the first set again (A0);

    // a four-texel texture C clamped through a view of level 1 (C's level 1 texel 1), then of level 0 (level
    // 0 texel 3).

    // Twice, in two passes.
    let n: u32 = 8;
    const SAMPLED: &str = "
struct Params { scale: vec4<f32> }
@group(0) @binding(0) var<uniform> params: Params;
@group(0) @binding(16) var samp: sampler;
@group(0) @binding(32) var tex: texture_2d<f32>;
struct Out { @builtin(position) pos: vec4<f32>, @location(0) @interpolate(flat) v: f32 }
@vertex fn vs(@location(0) p: vec2<f32>, @location(1) v: f32) -> Out {
    return Out(vec4<f32>(p, 0.5, 1.0), v);
}
@fragment fn fs(i: Out) -> @location(0) vec4<f32> {
    return textureSampleLevel(tex, samp, vec2<f32>(i.v, 0.5), 0.0) * params.scale;
}
";
    needs(&b, Format::Rgba8Unorm, FormatUse::SAMPLE);
    let (t, v) = rgba8_target(&mut b, n);
    let usage = TextureUsage::SAMPLE | TextureUsage::COPY_DST;
    let row = |b: &mut B, texels: &[[u8; 4]], mips: u32| {
        let w = texels.len() as u32;
        let tex = texture(b, Format::Rgba8Unorm, (w, 1), 1, mips, usage);
        b.write_texture(
            &region(&tex, 0, 0, 0, 0),
            extent(w, 1, 1),
            texels.as_flattened(),
            4 * w,
            1,
            WriteMode::Ordered,
        );
        tex
    };
    let a = [[200, 40, 0, 200], [0, 200, 40, 200]];
    let bt = [[40, 0, 200, 200], [120, 120, 120, 200]];
    let c0 = [
        [8, 16, 24, 32],
        [40, 48, 56, 64],
        [72, 80, 88, 96],
        [104, 112, 120, 128],
    ];
    let c1 = [[136, 144, 152, 160], [168, 176, 184, 192]];
    let ta = row(&mut b, &a, 1);
    let tb = row(&mut b, &bt, 1);
    let tc = row(&mut b, &c0, 2);
    b.write_texture(
        &region(&tc, 1, 0, 0, 0),
        extent(2, 1, 1),
        c1.as_flattened(),
        8,
        1,
        WriteMode::Ordered,
    );
    let level = |b: &mut B, tex: &B::Texture, base_mip| {
        b.create_view(
            tex,
            &TextureViewDesc {
                format: Format::Rgba8Unorm,
                dimension: ViewDimension::D2,
                base_mip,
                mip_count: 1,
                base_layer: 0,
                layer_count: 1,
                stencil: false,
            },
        )
        .expect("create_view")
    };
    let va = level(&mut b, &ta, 0);
    let vbt = level(&mut b, &tb, 0);
    let vc1 = level(&mut b, &tc, 1);
    let vc0 = level(&mut b, &tc, 0);
    let sampler = |b: &mut B, mode| {
        b.create_sampler(&SamplerDesc {
            min: Filter::Nearest,
            mag: Filter::Nearest,
            mip: Filter::Nearest,
            address: [mode, AddressMode::Clamp, AddressMode::Clamp],
            lod_range: [0.0f32.to_bits(), 32.0f32.to_bits()],
            anisotropy: 1,
            compare: None,
            border: BorderColor::TransparentBlack,
        })
        .expect("create_sampler")
    };
    let repeat = sampler(&mut b, AddressMode::Repeat);
    let clamp = sampler(&mut b, AddressMode::Clamp);
    let align = u64::from(b.caps().limits.min_uniform_offset_alignment).max(16);
    let scales = |b: &mut B, values: &[f32]| {
        let u = buffer(
            b,
            align * values.len() as u64,
            BufferUsage::UNIFORM | BufferUsage::COPY_DST,
        );
        for (i, s) in values.iter().enumerate() {
            b.write_buffer(&u, align * i as u64, &floats(&[*s; 4]), WriteMode::Ordered);
        }
        u
    };
    let one = scales(&mut b, &[1.0]);
    let halves = scales(&mut b, &[0.5, 0.25]);
    let set = |b: &mut B, u: &B::Buffer, at: u64, s: &B::Sampler, tv: &B::TextureView| {
        b.create_binding_set(&[
            BindingEntry {
                binding: 0,
                stages: StageSet::VERTEX | StageSet::FRAGMENT,
                resource: BindingResource::UniformBuffer(BufferRange {
                    buffer: u,
                    offset: at,
                    size: 16,
                }),
            },
            BindingEntry {
                binding: 16,
                stages: StageSet::FRAGMENT,
                resource: BindingResource::Sampler(s),
            },
            BindingEntry {
                binding: 32,
                stages: StageSet::FRAGMENT,
                resource: BindingResource::Texture(tv),
            },
        ])
        .expect("create_binding_set")
    };
    let sets = [
        set(&mut b, &one, 0, &repeat, &va),
        set(&mut b, &one, 0, &repeat, &vbt),
        set(&mut b, &one, 0, &clamp, &vbt),
        set(&mut b, &halves, 0, &clamp, &vbt),
        set(&mut b, &halves, align, &clamp, &vbt),
        set(&mut b, &one, 0, &clamp, &vc1),
        set(&mut b, &one, 0, &clamp, &vc0),
    ];
    // (set, column)
    let draws = [
        (0, 0),
        (1, 1),
        (2, 2),
        (3, 3),
        (4, 4),
        (0, 5),
        (5, 6),
        (6, 7),
    ];
    let quads: Vec<_> = draws
        .iter()
        .map(|&(_, c)| (c, c + 1, 1.25, false))
        .collect();
    let vbuf = vertex_buffer(&mut b, &column_quads(n, &quads));
    let p = program(&mut b, SAMPLED, "vs", "fs");
    let bl = blend(&mut b, opaque());
    let ds = depth_test(&mut b, None, false);
    let rs = raster(&mut b, CullMode::None);
    let vl = positions_and_values(&mut b);
    let vp = viewport(n, n);
    let streams = [Some(VertexBinding {
        buffer: &vbuf,
        offset: 0,
    })];
    let calls: Vec<_> = draws
        .iter()
        .enumerate()
        .map(|(i, &(s, _))| DrawCall {
            bindings: [Some(&sets[s]), None, None, None],
            ..call(
                &p,
                &bl,
                &ds,
                &rs,
                &vl,
                &streams,
                &vp,
                Topology::TriangleStrip,
                vertices(4 * i as u32, 4),
            )
        })
        .collect();
    let scaled = |t: [u8; 4], d: u8| t.map(|c| c / d);
    let columns = [
        a[0],
        bt[0],
        bt[1],
        scaled(bt[1], 2),
        scaled(bt[1], 4),
        a[0],
        c1[1],
        c0[3],
    ];
    let want = picture(n, |x, _| columns[x as usize]);
    for _ in 0..2 {
        pass_of(&mut b, &pass_with::<B>(&v, None), &calls);
        let got = read_texture(&mut b, region(&t, 0, 0, 0, 0), extent(n, n, 1), 4);
        assert_close(&got, &want, 1, 4, n as usize);
    }
    ok(&mut b);
}

/// Draws with streams and indices that each change one of the draw before, and states the picture twice.
pub fn each_draw_reads_its_own_streams_and_indices<B: Gpu>(mut b: B) {
    // Each draw reads its own streams and indices, each changing one of the draw before, a column each, the
    // red value its vertices hold: stream buffer A (0.2); buffer B (0.6); B from the offset of its third quad
    // (0.8); buffer C through a layout of 16-byte vertices (0.4);

    // C through a program reading the value at location 2 (0.6); listed through index buffer D's first six
    // indices (A's first quad again, moved to column 5 by its own quads: 0.2), index buffer E (0.6), and D
    // from the offset of its next six (0.8). Twice, in two passes.
    let n: u32 = 8;
    let (t, v) = rgba8_target(&mut b, n);
    let col = |c: u32, v: f32| (c, c + 1, v, false);
    let a = vertex_buffer(&mut b, &column_quads(n, &[col(0, 0.2)]));
    let bq = column_quads(n, &[col(7, 0.0), col(1, 0.6), col(2, 0.8)]);
    let bb = vertex_buffer(&mut b, &bq);
    // C: 16-byte vertices, the value at byte 12 (location 1) and at byte 8 (location 2).
    let wide = |c: u32, v: f32| {
        column_quads(n, &[col(c, v)])
            .chunks(3)
            .flat_map(|p| [p[0], p[1], p[2], p[2]])
            .collect::<Vec<_>>()
    };
    let cq: Vec<f32> = [wide(3, 0.4), wide(4, 0.6)].concat();
    let cb = vertex_buffer(&mut b, &cq);
    let indexed = vertex_buffer(
        &mut b,
        &column_quads(n, &[col(5, 0.2), col(6, 0.6), col(7, 0.8)]),
    );
    let index = |b: &mut B, values: &[u16]| {
        let bytes: Vec<u8> = values.iter().flat_map(|i| i.to_le_bytes()).collect();
        let ib = buffer(
            b,
            bytes.len() as u64,
            BufferUsage::INDEX | BufferUsage::COPY_DST,
        );
        b.write_buffer(&ib, 0, &bytes, WriteMode::Ordered);
        ib
    };
    // Each quad as a list of two triangles.
    let quad = |q: u16| [4 * q, 4 * q + 1, 4 * q + 2, 4 * q + 2, 4 * q + 1, 4 * q + 3];
    let d = index(&mut b, &[quad(0), quad(2)].concat());
    let e = index(&mut b, &quad(1));
    let p = program(&mut b, VALUED, "vs", "red");
    let p2 = program(&mut b, VALUED, "vs2", "red");
    let bl = blend(&mut b, opaque());
    let ds = depth_test(&mut b, None, false);
    let rs = raster(&mut b, CullMode::None);
    let vl = positions_and_values(&mut b);
    let layout = |b: &mut B, location: u32, offset: u32| {
        let mut desc = VertexLayoutDesc {
            streams: [None; MAX_VERTEX_STREAMS],
            attributes: [None; MAX_VERTEX_STREAMS],
        };
        desc.streams[0] = Some(VertexStream {
            stride: 16,
            step: StepMode::Vertex,
        });
        desc.attributes[0] = Some(VertexAttribute {
            location: 0,
            stream: 0,
            offset: 0,
            format: VertexFormat::Float32x2,
        });
        desc.attributes[1] = Some(VertexAttribute {
            location,
            stream: 0,
            offset,
            format: VertexFormat::Float32x1,
        });
        b.create_vertex_layout(&desc).expect("create_vertex_layout")
    };
    let wide1 = layout(&mut b, 1, 12);
    let wide2 = layout(&mut b, 2, 8);
    let vp = viewport(n, n);
    let stream = |buffer, offset| [Some(VertexBinding { buffer, offset })];
    let (sa, sb, sb2, sc, si) = (
        stream(&a, 0),
        stream(&bb, 0),
        stream(&bb, 48),
        stream(&cb, 0),
        stream(&indexed, 0),
    );
    let strip = |program, layout, streams, first| {
        call(
            program,
            &bl,
            &ds,
            &rs,
            layout,
            streams,
            &vp,
            Topology::TriangleStrip,
            vertices(first, 4),
        )
    };
    let listed = |ib, offset| DrawCall {
        index: Some(IndexBinding {
            buffer: ib,
            offset,
            format: IndexFormat::U16,
        }),
        ..call(
            &p,
            &bl,
            &ds,
            &rs,
            &vl,
            &si,
            &vp,
            Topology::TriangleList,
            DrawRange::Indexed {
                first: 0,
                count: 6,
                base_vertex: 0,
                first_instance: 0,
                instances: 1,
            },
        )
    };
    let calls = [
        strip(&p, &vl, &sa, 0),
        strip(&p, &vl, &sb, 4),
        strip(&p, &vl, &sb2, 4),
        strip(&p, &wide1, &sc, 0),
        strip(&p2, &wide2, &sc, 4),
        listed(&d, 0),
        listed(&e, 0),
        listed(&d, 12),
    ];
    let columns = [0.2, 0.6, 0.8, 0.4, 0.6, 0.2, 0.6, 0.8];
    let want = picture(n, |x, _| [unorm8(columns[x as usize]), 0, 0, 255]);
    for _ in 0..2 {
        pass_of(&mut b, &pass_with::<B>(&v, None), &calls);
        let got = read_texture(&mut b, region(&t, 0, 0, 0, 0), extent(n, n, 1), 4);
        assert_close(&got, &want, 1, 4, n as usize);
    }
    ok(&mut b);
}

/// Draws in a pass without attachments after a pass into a target and states that target before and after.
pub fn a_pass_without_attachments_writes_no_earlier_target<B: Gpu>(mut b: B) {
    // A pass without attachments writes into no target of an earlier pass: an empty 4 by 4 pass draws white
    // over itself, then a pass clears a 4 by 4 target to red 0.4 and draws red 0.8 over its left half, then
    // another empty pass of the same size draws white over itself, and one of four samples where a target has them.

    // The target holds the second pass's picture before the last pass and after it.
    let n: u32 = 4;
    let (t, v) = rgba8_target(&mut b, n);
    let vb = vertex_buffer(
        &mut b,
        &column_quads(n, &[(0, n, 1.0, false), (0, n / 2, 0.8, false)]),
    );
    let white = program(&mut b, VALUED, "half", "grey");
    let red = program(&mut b, VALUED, "half", "red");
    let bl = blend(&mut b, opaque());
    let ds = depth_test(&mut b, None, false);
    let rs = raster(&mut b, CullMode::None);
    let vl = positions_and_values(&mut b);
    let vp = viewport(n, n);
    let streams = [Some(VertexBinding {
        buffer: &vb,
        offset: 0,
    })];
    let empty = PassDesc {
        colors: Default::default(),
        depth: None,
        empty: Some(EmptyPass {
            width: n,
            height: n,
            samples: 1,
        }),
        occlusion: None,
    };
    let over = |program, first| {
        call(
            program,
            &bl,
            &ds,
            &rs,
            &vl,
            &streams,
            &vp,
            Topology::TriangleStrip,
            vertices(first, 4),
        )
    };
    pass_of(&mut b, &empty, &[over(&white, 0)]);
    pass_of(
        &mut b,
        &color_pass::<B>(&v, LoadOp::Clear(f32_bits([0.4, 0.0, 0.0, 1.0]))),
        &[over(&red, 4)],
    );
    let want = picture(n, |x, _| {
        [unorm8(if x < n / 2 { 0.8 } else { 0.4 }), 0, 0, 255]
    });
    let got = read_texture(&mut b, region(&t, 0, 0, 0, 0), extent(n, n, 1), 4);
    assert_close(&got, &want, 1, 4, n as usize);
    let several = PassDesc {
        colors: Default::default(),
        empty: empty.empty.map(|e| EmptyPass { samples: 4, ..e }),
        depth: None,
        occlusion: None,
    };
    let formats = &b.caps().formats;
    let several = formats.takes_samples(Format::R8Unorm, 4).then_some(several);
    for empty in core::iter::once(&empty).chain(&several) {
        pass_of(&mut b, empty, &[over(&white, 0)]);
        let got = read_texture(&mut b, region(&t, 0, 0, 0, 0), extent(n, n, 1), 4);
        assert_close(&got, &want, 1, 4, n as usize);
        ok(&mut b);
    }
}

/// A pass without attachments has the width, height and samples it names: a pixel drawn inside them passes, and one past
/// its width or its height is not drawn, in passes 3 by 2, 3 by 5 and 5 by 3, single-sampled and, where a target can be, of four
/// samples.
pub fn a_pass_without_attachments_has_the_size_it_names<B: Gpu>(mut b: B) {
    let several = b.caps().formats.takes_samples(Format::R8Unorm, 4);
    let vb = vertex_buffer(&mut b, &QUAD);
    let p = program(&mut b, CONSTANT, "vs", "fs");
    let bl = blend(&mut b, opaque());
    let ds = depth_test(&mut b, None, false);
    let rs = b
        .create_raster(&RasterDesc {
            scissor: true,
            ..raster_desc(any_provoking(&b))
        })
        .expect("create_raster");
    let vl = positions(&mut b);
    let streams = [Some(VertexBinding {
        buffer: &vb,
        offset: 0,
    })];
    let set = b
        .create_query_set(QueryKind::OcclusionAny, 4)
        .expect("create_query_set");
    let pixels = [(2, 2), (2, 4), (4, 2), (4, 4)];
    let sizes = [(3, 2), (3, 5), (5, 3)];
    for (width, height, samples) in [1, 4]
        .into_iter()
        .flat_map(|n| sizes.map(|(w, h)| (w, h, n)))
    {
        if samples > 1 && !several {
            continue;
        }
        b.begin_pass(&PassDesc {
            colors: Default::default(),
            depth: None,
            empty: Some(EmptyPass {
                width,
                height,
                samples,
            }),
            occlusion: Some(&set),
        });
        for (i, (x, y)) in pixels.into_iter().enumerate() {
            let vp = viewport(5, 5);
            let scissor = [ScissorRect {
                x,
                y,
                width: 1,
                height: 1,
            }];
            let strip = Topology::TriangleStrip;
            let fixed = call(&p, &bl, &ds, &rs, &vl, &streams, &vp, strip, vertices(0, 4));
            b.begin_query(i as u32);
            b.draw(&DrawCall {
                scissors: &scissor,
                ..fixed
            });
            b.end_query();
        }
        b.end_pass();
        let read = b.read_queries(&set, 0, 4).expect("read_queries");
        b.submit();
        b.wait_read(&read);
        let mut got = [0; 32];
        b.finish_read(read, &mut got);
        let passed: Vec<bool> = u64s(&got).into_iter().map(|n| n > 0).collect();
        let inside = pixels.map(|(x, y)| x < width && y < height);
        assert_eq!(passed, inside, "{width} by {height}, {samples} samples");
    }
    ok(&mut b);
}

/// Samples the stencil and the compared depth of one texture in draws of one pass, in two orders, and states both.
pub fn each_draw_samples_its_own_aspect<B: Gpu>(mut b: B) {
    // Each draw samples its own aspect of a depth and stencil texture: with depth 0.25 and stencil 7 stored,
    // a draw through the stencil view writes 7 into texel 0, and draws through the depth view with a
    // comparison sampler of greater write whether 0.3 and 0.2 are greater than the depth (1, then 0) into
    // texels 1 and 2, in one pass;

    // the next pass draws the depth first, then the stencil.
    const ASPECTS: &str = "
@group(0) @binding(32) var s: texture_2d<u32>;
@group(0) @binding(33) var d: texture_depth_2d;
@group(0) @binding(16) var greater: sampler_comparison;
@vertex fn vs(@location(0) p: vec2<f32>) -> @builtin(position) vec4<f32> {
    return vec4<f32>(p, 0.5, 1.0);
}
@fragment fn stencil() -> @location(0) vec4<u32> {
    return vec4<u32>(textureLoad(s, vec2<i32>(0, 0), 0).r, 0u, 0u, 0u);
}
fn compared(r: f32) -> vec4<u32> {
    return vec4<u32>(u32(textureSampleCompareLevel(d, greater, vec2<f32>(0.5), r)), 0u, 0u, 0u);
}
@fragment fn above() -> @location(0) vec4<u32> {
    return compared(0.3);
}
@fragment fn below() -> @location(0) vec4<u32> {
    return compared(0.2);
}
";
    let format = Format::Depth24PlusStencil8;
    needs(&b, format, FormatUse::DEPTH_STENCIL | FormatUse::SAMPLE);
    needs(&b, Format::R32Uint, FormatUse::RENDER | FormatUse::COPY_OUT);
    let ds_texture = texture(
        &mut b,
        format,
        (1, 1),
        1,
        1,
        TextureUsage::RENDER | TextureUsage::SAMPLE,
    );
    let aspect = |b: &mut B, stencil| {
        b.create_view(
            &ds_texture,
            &TextureViewDesc {
                format,
                dimension: ViewDimension::D2,
                base_mip: 0,
                mip_count: 1,
                base_layer: 0,
                layer_count: 1,
                stencil,
            },
        )
        .expect("create_view")
    };
    let whole = view(&mut b, &ds_texture, format);
    let stencil_view = aspect(&mut b, true);
    let depth_view = aspect(&mut b, false);
    b.begin_pass(&PassDesc {
        colors: Default::default(),
        depth: Some(DepthAttachment {
            view: &whole,
            depth: Some(AspectOps {
                load: LoadOp::Clear(0.25f32.to_bits()),
                store: StoreOp::Store,
                read_only: false,
            }),
            stencil: Some(AspectOps {
                load: LoadOp::Clear(7),
                store: StoreOp::Store,
                read_only: false,
            }),
        }),
        empty: None,
        occlusion: None,
    });
    b.end_pass();
    let out = texture(
        &mut b,
        Format::R32Uint,
        (3, 1),
        1,
        1,
        TextureUsage::RENDER | TextureUsage::COPY_SRC,
    );
    let out_view = view(&mut b, &out, Format::R32Uint);
    let greater = b
        .create_sampler(&SamplerDesc {
            min: Filter::Nearest,
            mag: Filter::Nearest,
            mip: Filter::Nearest,
            address: [AddressMode::Clamp; 3],
            lod_range: [0.0f32.to_bits(), 32.0f32.to_bits()],
            anisotropy: 1,
            compare: Some(CompareFn::Greater),
            border: BorderColor::TransparentBlack,
        })
        .expect("create_sampler");
    let stencil_set = b
        .create_binding_set(&[BindingEntry {
            binding: 32,
            stages: StageSet::FRAGMENT,
            resource: BindingResource::Texture(&stencil_view),
        }])
        .expect("create_binding_set");
    let depth_set = b
        .create_binding_set(&[
            BindingEntry {
                binding: 33,
                stages: StageSet::FRAGMENT,
                resource: BindingResource::Texture(&depth_view),
            },
            BindingEntry {
                binding: 16,
                stages: StageSet::FRAGMENT,
                resource: BindingResource::Sampler(&greater),
            },
        ])
        .expect("create_binding_set");
    let programs = [
        program(&mut b, ASPECTS, "vs", "stencil"),
        program(&mut b, ASPECTS, "vs", "above"),
        program(&mut b, ASPECTS, "vs", "below"),
    ];
    let vb = vertex_buffer(
        &mut b,
        &column_quads(
            3,
            &[(0, 1, 0.0, false), (1, 2, 0.0, false), (2, 3, 0.0, false)],
        )
        .chunks(3)
        .flat_map(|p| [p[0], p[1]])
        .collect::<Vec<_>>(),
    );
    let bl = blend(&mut b, opaque());
    let ds = depth_test(&mut b, None, false);
    let rs = raster(&mut b, CullMode::None);
    let vl = positions(&mut b);
    let vp = viewport(3, 1);
    let streams = [Some(VertexBinding {
        buffer: &vb,
        offset: 0,
    })];
    // Program and texel at once: 0 the stencil, 1 and 2 the depth compared.
    let draw = |texel: u32| DrawCall {
        bindings: [
            Some(if texel == 0 { &stencil_set } else { &depth_set }),
            None,
            None,
            None,
        ],
        ..call(
            &programs[texel as usize],
            &bl,
            &ds,
            &rs,
            &vl,
            &streams,
            &vp,
            Topology::TriangleStrip,
            vertices(4 * texel, 4),
        )
    };
    let pass = color_pass::<B>(&out_view, LoadOp::Clear([9; 4]));
    let want: Vec<u8> = [7u32, 1, 0].iter().flat_map(|w| w.to_le_bytes()).collect();
    for order in [[0, 1, 2], [1, 2, 0]] {
        pass_of(&mut b, &pass, &order.map(draw));
        let got = read_texture(&mut b, region(&out, 0, 0, 0, 0), extent(3, 1, 1), 4);
        assert_eq!(
            got, want,
            "the stencil, then the depth compared with 0.3 and 0.2, drawn {order:?}"
        );
    }
    ok(&mut b);
}

/// Reads the depth of a texture on a unit after another texture's, its stencil between, and states both.
pub fn each_draw_samples_its_own_aspect_on_a_later_unit<B: Gpu>(mut b: B) {
    // Each draw samples its own aspect on whichever unit it is bound: with depth 0.25 and stencil 7 stored,
    // a draw through the depth view writes its depth into texel 0, a draw through the stencil view writes
    // 7 into texel 1, and the first draw again writes the depth into texel 2, in one pass; each draw that
    // reads the depth also loads a cleared `r32uint` texture of another binding and adds its 0.

    // The depth is read compared with 0.3 by a sampler of greater (1, as 0.3 is greater than 0.25), or
    // loaded and written as a hundredth, rounded (25), each once with the other texture's binding below
    // the depth's and once above it.
    const ASPECTS: &str = "
@group(0) @binding(32) var s: texture_2d<u32>;
@group(0) @binding(33) var d: texture_depth_2d;
@group(0) @binding(16) var greater: sampler_comparison;
@group(0) @binding(30) var below: texture_2d<u32>;
@group(0) @binding(40) var above: texture_2d<u32>;
@vertex fn vs(@location(0) p: vec2<f32>) -> @builtin(position) vec4<f32> {
    return vec4<f32>(p, 0.5, 1.0);
}
@fragment fn stencil() -> @location(0) vec4<u32> {
    return vec4<u32>(textureLoad(s, vec2<i32>(0, 0), 0).r, 0u, 0u, 0u);
}
fn compared() -> u32 {
    return u32(textureSampleCompareLevel(d, greater, vec2<f32>(0.5), 0.3));
}
@fragment fn after_below() -> @location(0) vec4<u32> {
    return vec4<u32>(textureLoad(below, vec2<i32>(0, 0), 0).r + compared(), 0u, 0u, 0u);
}
@fragment fn before_above() -> @location(0) vec4<u32> {
    return vec4<u32>(compared() + textureLoad(above, vec2<i32>(0, 0), 0).r, 0u, 0u, 0u);
}
fn loaded() -> u32 {
    return u32(round(textureLoad(d, vec2<i32>(0, 0), 0) * 100.0));
}
@fragment fn loaded_after_below() -> @location(0) vec4<u32> {
    return vec4<u32>(textureLoad(below, vec2<i32>(0, 0), 0).r + loaded(), 0u, 0u, 0u);
}
@fragment fn loaded_before_above() -> @location(0) vec4<u32> {
    return vec4<u32>(loaded() + textureLoad(above, vec2<i32>(0, 0), 0).r, 0u, 0u, 0u);
}
";
    let format = Format::Depth24PlusStencil8;
    needs(&b, format, FormatUse::DEPTH_STENCIL | FormatUse::SAMPLE);
    needs(&b, Format::R32Uint, FormatUse::RENDER | FormatUse::COPY_OUT);
    let ds_texture = texture(
        &mut b,
        format,
        (1, 1),
        1,
        1,
        TextureUsage::RENDER | TextureUsage::SAMPLE,
    );
    let aspect = |b: &mut B, stencil| {
        b.create_view(
            &ds_texture,
            &TextureViewDesc {
                format,
                dimension: ViewDimension::D2,
                base_mip: 0,
                mip_count: 1,
                base_layer: 0,
                layer_count: 1,
                stencil,
            },
        )
        .expect("create_view")
    };
    let whole = view(&mut b, &ds_texture, format);
    let stencil_view = aspect(&mut b, true);
    let depth_view = aspect(&mut b, false);
    b.begin_pass(&PassDesc {
        colors: Default::default(),
        depth: Some(DepthAttachment {
            view: &whole,
            depth: Some(AspectOps {
                load: LoadOp::Clear(0.25f32.to_bits()),
                store: StoreOp::Store,
                read_only: false,
            }),
            stencil: Some(AspectOps {
                load: LoadOp::Clear(7),
                store: StoreOp::Store,
                read_only: false,
            }),
        }),
        empty: None,
        occlusion: None,
    });
    b.end_pass();
    let zero = texture(
        &mut b,
        Format::R32Uint,
        (1, 1),
        1,
        1,
        TextureUsage::RENDER | TextureUsage::SAMPLE,
    );
    let zero_view = view(&mut b, &zero, Format::R32Uint);
    pass_of(
        &mut b,
        &color_pass::<B>(&zero_view, LoadOp::Clear([0; 4])),
        &[],
    );
    let out = texture(
        &mut b,
        Format::R32Uint,
        (3, 1),
        1,
        1,
        TextureUsage::RENDER | TextureUsage::COPY_SRC,
    );
    let out_view = view(&mut b, &out, Format::R32Uint);
    let greater = b
        .create_sampler(&SamplerDesc {
            min: Filter::Nearest,
            mag: Filter::Nearest,
            mip: Filter::Nearest,
            address: [AddressMode::Clamp; 3],
            lod_range: [0.0f32.to_bits(), 32.0f32.to_bits()],
            anisotropy: 1,
            compare: Some(CompareFn::Greater),
            border: BorderColor::TransparentBlack,
        })
        .expect("create_sampler");
    let stencil_set = b
        .create_binding_set(&[BindingEntry {
            binding: 32,
            stages: StageSet::FRAGMENT,
            resource: BindingResource::Texture(&stencil_view),
        }])
        .expect("create_binding_set");
    let depth_set = |b: &mut B, other: u32, compared: bool| {
        let entries = [
            BindingEntry {
                binding: other,
                stages: StageSet::FRAGMENT,
                resource: BindingResource::Texture(&zero_view),
            },
            BindingEntry {
                binding: 33,
                stages: StageSet::FRAGMENT,
                resource: BindingResource::Texture(&depth_view),
            },
            BindingEntry {
                binding: 16,
                stages: StageSet::FRAGMENT,
                resource: BindingResource::Sampler(&greater),
            },
        ];
        b.create_binding_set(&entries[..if compared { 3 } else { 2 }])
            .expect("create_binding_set")
    };
    let stencil_program = program(&mut b, ASPECTS, "vs", "stencil");
    // The other texture's binding, the depth's set and program, and the value they write.
    let depth_reads = [
        (30, depth_set(&mut b, 30, true), "after_below", 1),
        (40, depth_set(&mut b, 40, true), "before_above", 1),
        (30, depth_set(&mut b, 30, false), "loaded_after_below", 25),
        (40, depth_set(&mut b, 40, false), "loaded_before_above", 25),
    ]
    .map(|(other, set, entry, value)| {
        (
            other,
            set,
            entry,
            program(&mut b, ASPECTS, "vs", entry),
            value,
        )
    });
    let vb = vertex_buffer(
        &mut b,
        &column_quads(
            3,
            &[(0, 1, 0.0, false), (1, 2, 0.0, false), (2, 3, 0.0, false)],
        )
        .chunks(3)
        .flat_map(|p| [p[0], p[1]])
        .collect::<Vec<_>>(),
    );
    let bl = blend(&mut b, opaque());
    let ds = depth_test(&mut b, None, false);
    let rs = raster(&mut b, CullMode::None);
    let vl = positions(&mut b);
    let vp = viewport(3, 1);
    let streams = [Some(VertexBinding {
        buffer: &vb,
        offset: 0,
    })];
    let pass = color_pass::<B>(&out_view, LoadOp::Clear([9; 4]));
    for (other, set, entry, depth_program, value) in &depth_reads {
        // Texel 1 takes the stencil, texels 0 and 2 the depth.
        let draw = |texel: u32| DrawCall {
            bindings: [
                Some(if texel == 1 { &stencil_set } else { set }),
                None,
                None,
                None,
            ],
            ..call(
                if texel == 1 {
                    &stencil_program
                } else {
                    depth_program
                },
                &bl,
                &ds,
                &rs,
                &vl,
                &streams,
                &vp,
                Topology::TriangleStrip,
                vertices(4 * texel, 4),
            )
        };
        pass_of(&mut b, &pass, &[0, 1, 2].map(draw));
        let got = read_texture(&mut b, region(&out, 0, 0, 0, 0), extent(3, 1, 1), 4);
        let want: Vec<u8> = [*value, 7, *value]
            .iter()
            .flat_map(|w: &u32| w.to_le_bytes())
            .collect();
        assert_eq!(
            got, want,
            "the depth read by {entry}, the stencil, the depth again, the other texture at binding {other}"
        );
    }
    ok(&mut b);
}

/// Depth is written only where a draw's depth test is on and both its tests pass.
pub fn depth_is_written_only_where_both_tests_pass<B: Gpu>(mut b: B) {
    // With depth cleared to 1 and stencil to 0, three columns are drawn at depth 0.5 writing no colour:
    // column 0 with depth always written but a stencil test that never passes, column 1 with depth
    // writes on and no depth test, column 2 with depth always written and a stencil test that always
    // passes.

    // Then a quad at 0.75 over all three, tested Less, writes red 0.75 (191) only where the depth is
    // still 1: columns 0 and 1, not column 2.
    let n: u32 = 3;
    needs(&b, Format::Depth24PlusStencil8, FormatUse::DEPTH_STENCIL);
    let (t, v) = rgba8_target(&mut b, n);
    let sv = depth_stencil_target(&mut b, Format::Depth24PlusStencil8, n);
    let quads = [
        (0, 1, 0.5, false),
        (1, 2, 0.5, false),
        (2, 3, 0.5, false),
        (0, 3, 0.75, false),
    ];
    let vb = vertex_buffer(&mut b, &column_quads(n, &quads));
    let p = program(&mut b, VALUED, "vs", "red");
    let unwritten = blend(
        &mut b,
        RenderTargetBlend {
            blend: None,
            writes: ColorWrites::empty(),
        },
    );
    let bl = blend(&mut b, opaque());
    let face = |compare| StencilFace {
        compare,
        fail: StencilOp::Keep,
        depth_fail: StencilOp::Keep,
        pass: StencilOp::Keep,
    };
    let block = |b: &mut B, depth, stencil: Option<CompareFn>| {
        b.create_depth_stencil(&DepthStencilDesc {
            depth_compare: depth,
            depth_write: true,
            stencil: stencil.map(|c| (face(c), face(c))),
            stencil_read_mask: [0xff; 2],
            stencil_write_mask: [0xff; 2],
            depth_bounds: None,
        })
        .expect("create_depth_stencil")
    };
    let blocks = [
        block(&mut b, Some(CompareFn::Always), Some(CompareFn::Never)),
        block(&mut b, None, None),
        block(&mut b, Some(CompareFn::Always), Some(CompareFn::Always)),
    ];
    let less = depth_test(&mut b, Some(CompareFn::Less), false);
    let rs = raster(&mut b, CullMode::None);
    let vl = positions_and_values(&mut b);
    let vp = viewport(n, n);
    let streams = [Some(VertexBinding {
        buffer: &vb,
        offset: 0,
    })];
    let mut calls: Vec<_> = blocks
        .iter()
        .enumerate()
        .map(|(i, ds)| {
            call(
                &p,
                &unwritten,
                ds,
                &rs,
                &vl,
                &streams,
                &vp,
                Topology::TriangleStrip,
                vertices(4 * i as u32, 4),
            )
        })
        .collect();
    calls.push(call(
        &p,
        &bl,
        &less,
        &rs,
        &vl,
        &streams,
        &vp,
        Topology::TriangleStrip,
        vertices(12, 4),
    ));
    pass_of(
        &mut b,
        &pass_with::<B>(&v, Some((&sv, 1.0, Some(0)))),
        &calls,
    );
    let got = read_texture(&mut b, region(&t, 0, 0, 0, 0), extent(n, n, 1), 4);
    let want = picture(n, |x, _| {
        if x < 2 {
            [191, 0, 0, 255]
        } else {
            [0, 0, 0, 0]
        }
    });
    assert_eq!(got, want);
    ok(&mut b);
}

/// Depth is tested and written in every depth format held: with depth cleared to 1, column 0 is
/// drawn at 0.25 writing depth and no colour, then a quad at 0.75 over both columns, tested Less,
/// writes red 0.75 (191) only in column 1, where the stored depth is still 1.
pub fn depth_tests_and_writes_in_every_depth_format<B: Gpu>(mut b: B) {
    let n: u32 = 2;
    let formats = [
        Format::Depth16Unorm,
        Format::Depth24Plus,
        Format::Depth24PlusStencil8,
        Format::Depth32Float,
        Format::Depth32FloatStencil8,
    ];
    needs(&b, Format::Depth24PlusStencil8, FormatUse::DEPTH_STENCIL);
    let quads = [(0, 1, 0.25, false), (0, 2, 0.75, false)];
    let vb = vertex_buffer(&mut b, &column_quads(n, &quads));
    let p = program(&mut b, VALUED, "vs", "red");
    let unwritten = blend(
        &mut b,
        RenderTargetBlend {
            blend: None,
            writes: ColorWrites::empty(),
        },
    );
    let bl = blend(&mut b, opaque());
    let written = depth_test(&mut b, Some(CompareFn::Always), true);
    let less = depth_test(&mut b, Some(CompareFn::Less), false);
    let rs = raster(&mut b, CullMode::None);
    let vl = positions_and_values(&mut b);
    let vp = viewport(n, n);
    let streams = [Some(VertexBinding {
        buffer: &vb,
        offset: 0,
    })];
    let draws = [
        call(
            &p,
            &unwritten,
            &written,
            &rs,
            &vl,
            &streams,
            &vp,
            Topology::TriangleStrip,
            vertices(0, 4),
        ),
        call(
            &p,
            &bl,
            &less,
            &rs,
            &vl,
            &streams,
            &vp,
            Topology::TriangleStrip,
            vertices(4, 4),
        ),
    ];
    let want = picture(n, |x, _| {
        if x < 1 {
            [0, 0, 0, 0]
        } else {
            [191, 0, 0, 255]
        }
    });
    for format in formats {
        if !b.caps().formats.uses[format as usize].contains(FormatUse::DEPTH_STENCIL) {
            continue;
        }
        let (t, v) = rgba8_target(&mut b, n);
        let sv = depth_stencil_target(&mut b, format, n);
        let combined = FORMAT_FACTS[format as usize].kind == FormatKind::DepthStencil;
        let stencil = combined.then_some(0);
        pass_of(
            &mut b,
            &pass_with::<B>(&v, Some((&sv, 1.0, stencil))),
            &draws,
        );
        let got = read_texture(&mut b, region(&t, 0, 0, 0, 0), extent(n, n, 1), 4);
        assert_eq!(got, want, "{format:?}");
    }
    ok(&mut b);
}

/// Two draws of one program that differ only in the set at index 1, 2 or 3 each read their own set.
pub fn each_draw_reads_its_own_set_above_the_first<B: Gpu>(mut b: B) {
    // Each draw reads its own binding sets: for each index k of 1, 2 and 3, one program reads red from a
    // texture of set 0 and green from a texture and blue from a uniform of set k; two draws in one pass
    // bind the same set 0 and each its own set k, and write into their own column.

    // Set 0's texture holds red 30. The first set k holds green 100 and a uniform of 0.2, the second green
    // 200 and 0.6, so the columns hold (30, 100, 51, 255) and (30, 200, 153, 255).
    let n: u32 = 2;
    needs(&b, Format::Rgba8Unorm, FormatUse::SAMPLE);
    let usage = TextureUsage::SAMPLE | TextureUsage::COPY_DST;
    let filled = |b: &mut B, texel: [u8; 4]| {
        let t = texture(b, Format::Rgba8Unorm, (1, 1), 1, 1, usage);
        b.write_texture(
            &region(&t, 0, 0, 0, 0),
            extent(1, 1, 1),
            &texel,
            4,
            1,
            WriteMode::Ordered,
        );
        let v = view(b, &t, Format::Rgba8Unorm);
        (t, v)
    };
    let (_t0, v0) = filled(&mut b, [30, 0, 0, 255]);
    let own = [
        filled(&mut b, [0, 100, 0, 255]),
        filled(&mut b, [0, 200, 0, 255]),
    ];
    let step = u64::from(b.caps().limits.min_uniform_offset_alignment.max(256));
    let uniforms = buffer(
        &mut b,
        step * 2,
        BufferUsage::UNIFORM | BufferUsage::COPY_DST,
    );
    for (i, value) in [0.2f32, 0.6].iter().enumerate() {
        b.write_buffer(
            &uniforms,
            step * i as u64,
            &floats(&[*value, 0.0, 0.0, 0.0]),
            WriteMode::Ordered,
        );
    }
    let first = b
        .create_binding_set(&[BindingEntry {
            binding: 32,
            stages: StageSet::FRAGMENT,
            resource: BindingResource::Texture(&v0),
        }])
        .expect("create_binding_set");
    let sets: Vec<_> = (0..2)
        .map(|i| {
            b.create_binding_set(&[
                BindingEntry {
                    binding: 0,
                    stages: StageSet::FRAGMENT,
                    resource: BindingResource::UniformBuffer(BufferRange {
                        buffer: &uniforms,
                        offset: step * i as u64,
                        size: 16,
                    }),
                },
                BindingEntry {
                    binding: 32,
                    stages: StageSet::FRAGMENT,
                    resource: BindingResource::Texture(&own[i].1),
                },
            ])
            .expect("create_binding_set")
        })
        .collect();
    let bl = blend(&mut b, opaque());
    let ds = depth_test(&mut b, None, false);
    let rs = raster(&mut b, CullMode::None);
    let vl = positions_and_values(&mut b);
    let vp = viewport(n, n);
    let vb = vertex_buffer(
        &mut b,
        &column_quads(n, &[(0, 1, 0.0, false), (1, 2, 0.0, false)]),
    );
    let streams = [Some(VertexBinding {
        buffer: &vb,
        offset: 0,
    })];
    for k in 1..MAX_BINDING_SETS {
        let source = format!(
            "
@group(0) @binding(32) var first: texture_2d<f32>;
@group({k}) @binding(32) var own: texture_2d<f32>;
@group({k}) @binding(0) var<uniform> u: vec4<f32>;
@vertex fn vs(@location(0) p: vec2<f32>, @location(1) x: f32) -> @builtin(position) vec4<f32> {{
    return vec4<f32>(p, 0.5, 1.0);
}}
@fragment fn fs() -> @location(0) vec4<f32> {{
    let r = textureLoad(first, vec2<i32>(0, 0), 0).r;
    return vec4<f32>(r, textureLoad(own, vec2<i32>(0, 0), 0).g, u.x, 1.0);
}}
"
        );
        let p = program(&mut b, &source, "vs", "fs");
        let (t, v) = rgba8_target(&mut b, n);
        let calls: Vec<_> = (0..2)
            .map(|i| {
                let mut bindings = [None; MAX_BINDING_SETS];
                bindings[0] = Some(&first);
                bindings[k] = Some(&sets[i]);
                DrawCall {
                    bindings,
                    ..call(
                        &p,
                        &bl,
                        &ds,
                        &rs,
                        &vl,
                        &streams,
                        &vp,
                        Topology::TriangleStrip,
                        vertices(4 * i as u32, 4),
                    )
                }
            })
            .collect();
        pass_of(&mut b, &pass_with::<B>(&v, None), &calls);
        let got = read_texture(&mut b, region(&t, 0, 0, 0, 0), extent(n, n, 1), 4);
        let want = picture(n, |x, _| {
            if x == 0 {
                [30, 100, 51, 255]
            } else {
                [30, 200, 153, 255]
            }
        });
        assert_eq!(got, want, "the second draw's set at index {k}");
    }
    ok(&mut b);
}

/// Uniform blocks at the same binding number of two sets are two blocks: a program reading red from
/// the block at set 0, binding 0 and green from the block at set 1, binding 0, whose buffers hold
/// (1, 0) and (0, 1), writes yellow.
pub fn blocks_at_one_binding_of_two_sets_are_read_apart<B: Gpu>(mut b: B) {
    const TWO_SETS: &str = "
    struct Value { v: vec4<f32> }
    @group(0) @binding(0) var<uniform> first: Value;
    @group(1) @binding(0) var<uniform> second: Value;
    @vertex fn vs(@location(0) p: vec2<f32>) -> @builtin(position) vec4<f32> {
        return vec4<f32>(p, 0.5, 1.0);
    }
    @fragment fn fs() -> @location(0) vec4<f32> {
        return vec4<f32>(first.v.x, second.v.y, 0.0, 1.0);
    }
    ";
    let (t, v) = rgba8_target(&mut b, 1);
    let quad = vertex_buffer(&mut b, &QUAD);
    let set = |b: &mut B, value: [f32; 4]| {
        let uniforms = buffer(b, 16, BufferUsage::UNIFORM | BufferUsage::COPY_DST);
        b.write_buffer(&uniforms, 0, &floats(&value), WriteMode::Discard);
        let set = b
            .create_binding_set(&[BindingEntry {
                binding: 0,
                stages: StageSet::FRAGMENT,
                resource: BindingResource::UniformBuffer(BufferRange {
                    buffer: &uniforms,
                    offset: 0,
                    size: 16,
                }),
            }])
            .expect("create_binding_set");
        (uniforms, set)
    };
    let (_first, first) = set(&mut b, [1.0, 0.0, 0.0, 0.0]);
    let (_second, second) = set(&mut b, [0.0, 1.0, 0.0, 0.0]);
    let p = program(&mut b, TWO_SETS, "vs", "fs");
    let bl = blend(&mut b, opaque());
    let ds = depth_test(&mut b, None, false);
    let rs = raster(&mut b, CullMode::None);
    let vl = positions(&mut b);
    let vp = viewport(1, 1);
    let streams = [Some(VertexBinding {
        buffer: &quad,
        offset: 0,
    })];
    b.begin_pass(&color_pass::<B>(&v, LoadOp::Clear([0; 4])));
    b.draw(&DrawCall {
        bindings: [Some(&first), Some(&second), None, None],
        ..call(
            &p,
            &bl,
            &ds,
            &rs,
            &vl,
            &streams,
            &vp,
            Topology::TriangleStrip,
            vertices(0, 4),
        )
    });
    b.end_pass();
    let got = read_texture(&mut b, region(&t, 0, 0, 0, 0), extent(1, 1, 1), 4);
    assert_eq!(got, [255, 255, 0, 255]);
    ok(&mut b);
}

/// A write recorded after an operation lands after it, whichever object of the operation it names: what was copied, cleared,
/// drawn or resolved is of the bytes held before the write, and the object written holds the write's.
pub fn a_write_after_each_operation_lands_after_it<B: Gpu>(mut b: B) {
    // Again in later submissions, where what the first one used is used anew.
    for _ in 0..3 {
        writes_after_operations(&mut b);
    }
    ok(&mut b);
}

/// The elements of a stream in a format WebGPU lacks, and the results of queries, are of what was held before a later write.
fn writes_after_draws<B: Gpu>(b: &mut B) {
    let (t, v) = rgba8_target(b, 1);
    let mut desc = VertexLayoutDesc {
        streams: [None; MAX_VERTEX_STREAMS],
        attributes: [None; MAX_VERTEX_STREAMS],
    };
    desc.streams[0] = Some(VertexStream {
        stride: 0,
        step: StepMode::Vertex,
    });
    desc.attributes[0] = Some(VertexAttribute {
        location: 0,
        stream: 0,
        offset: 0,
        format: VertexFormat::Unorm8x3,
    });
    let vl = b.create_vertex_layout(&desc).expect("create_vertex_layout");
    const GIVEN: &str = "
struct V { @builtin(position) at: vec4<f32>, @location(0) @interpolate(flat) c: vec4<f32> }
@vertex fn vs(@builtin(vertex_index) i: u32, @location(0) c: vec4<f32>) -> V {
    return V(vec4<f32>(f32(i & 1u) * 4.0 - 1.0, f32(i >> 1u) * 4.0 - 1.0, 0.5, 1.0), c);
}
@fragment fn fs(v: V) -> @location(0) vec4<f32> { return v.c; }";
    let p = program(b, GIVEN, "vs", "fs");
    let (bl, ds) = (blend(b, opaque()), depth_test(b, None, false));
    let rs = raster(b, CullMode::None);
    let usage = BufferUsage::VERTEX | BufferUsage::COPY_DST;
    let vb = buffer(b, 4, usage);
    b.write_buffer(&vb, 0, &[10, 20, 30, 0], WriteMode::Discard);
    let queries = b.create_query_set(QueryKind::OcclusionAny, 1);
    let queries = queries.expect("create_query_set");
    let usage = BufferUsage::COPY_SRC | BufferUsage::COPY_DST;
    let results = buffer(b, 8, usage);
    b.submit();
    let streams = [Some(VertexBinding {
        buffer: &vb,
        offset: 0,
    })];
    let vp = viewport(1, 1);
    let mut pass = color_pass::<B>(&v, LoadOp::Clear([0; 4]));
    pass.occlusion = Some(&queries);
    b.begin_pass(&pass);
    b.begin_query(0);
    let list = Topology::TriangleList;
    b.draw(&call(
        &p,
        &bl,
        &ds,
        &rs,
        &vl,
        &streams,
        &vp,
        list,
        vertices(0, 3),
    ));
    b.end_query();
    b.end_pass();
    b.write_buffer(&vb, 0, &[40, 50, 60, 0], WriteMode::Ordered);
    let taken = b.resolve_queries(&queries, 0, 1, &results, 0);
    taken.expect("resolve_queries");
    b.write_buffer(&results, 0, &[7; 8], WriteMode::Ordered);
    assert_eq!(
        read_buffer(b, &results, 0, 8),
        [7; 8],
        "the results of a query"
    );
    let got = read_texture(b, region(&t, 0, 0, 0, 0), extent(1, 1, 1), 4);
    assert_eq!(got, [10, 20, 30, 255], "a converted stream");
}

fn writes_after_operations<B: Gpu>(b: &mut B) {
    let [old, new, other] = [3, 90, 160].map(|seed| pattern(64, seed));
    let usage = BufferUsage::VERTEX | BufferUsage::COPY_SRC | BufferUsage::COPY_DST;
    let modes = [WriteMode::Ordered, WriteMode::Discard];
    // Every object holds its first bytes before the operation is recorded.
    let held = |b: &mut B, bytes: &[u8]| {
        let made = buffer(b, bytes.len() as u64, usage);
        b.write_buffer(&made, 0, bytes, WriteMode::Discard);
        made
    };
    for mode in modes {
        for source in [true, false] {
            let (src, dst) = (held(b, &old), held(b, &other));
            b.submit();
            b.copy_buffer(&src, 0, &dst, 0, 64);
            b.write_buffer(if source { &src } else { &dst }, 0, &new, mode);
            let want = if source { [&new, &old] } else { [&old, &new] };
            for (what, want) in [&src, &dst].into_iter().zip(want) {
                let got = read_buffer(b, what, 0, 64);
                assert_eq!(&got, want, "a buffer copy, {mode:?}, the source {source}");
            }
        }
    }
    let cleared = held(b, &old);
    b.submit();
    b.clear_buffer(&cleared, 0, 64, &[0; 4]);
    b.write_buffer(&cleared, 16, &new[..16], WriteMode::Ordered);
    let mut want = vec![0; 64];
    want[16..32].copy_from_slice(&new[..16]);
    assert_eq!(read_buffer(b, &cleared, 0, 64), want, "a clear");

    writes_after_draws(b);

    // Textures of 4 by 4 texels, of colours, of depth and of stencil, each texel of values the format holds exactly.
    let eighths = |seed: u32| -> Vec<u8> {
        let depth = |i: u32| ((i * 3 + seed) % 9) as f32 / 8.0;
        (0..16).flat_map(|i| depth(i).to_le_bytes()).collect()
    };
    let kinds = [
        (Format::Rgba8Unorm, false, 4, [old, new, other]),
        (
            Format::Bgr5a1Unorm,
            false,
            2,
            [7, 100, 201].map(|seed| pattern(32, seed)),
        ),
        (
            Format::Depth16Unorm,
            false,
            2,
            [9, 77, 150].map(|seed| pattern(32, seed)),
        ),
        (Format::Depth32Float, false, 4, [1, 2, 5].map(eighths)),
        (
            Format::Depth24PlusStencil8,
            true,
            1,
            [7, 100, 201].map(|seed| pattern(16, seed)),
        ),
    ];
    for (format, stencil, texel, [old, new, other]) in kinds {
        let uses = b.caps().formats.uses[format as usize];
        if !uses.contains(FormatUse::COPY_OUT) {
            continue;
        }
        let usage = TextureUsage::COPY_SRC | TextureUsage::COPY_DST;
        fn whole<B: Gpu>(texture: &B::Texture, stencil: bool) -> TextureRegion<'_, B> {
            TextureRegion {
                stencil,
                ..region(texture, 0, 0, 0, 0)
            }
        }
        let all = extent(4, 4, 1);
        let write = |b: &mut B, texture: &B::Texture, bytes: &[u8], mode| {
            b.write_texture(&whole(texture, stencil), all, bytes, 4 * texel, 4, mode);
        };
        let made = |b: &mut B, bytes: &[u8]| {
            let made = texture(b, format, (4, 4), 1, 1, usage);
            write(b, &made, bytes, WriteMode::Ordered);
            made
        };
        fn rows<B: Gpu>(buffer: &B::Buffer, texel: u32) -> CopyBufferTexture<'_, B> {
            CopyBufferTexture {
                buffer,
                offset: 0,
                row_pitch: 4 * texel,
                rows_per_layer: 4,
            }
        }
        let size = 16 * texel as usize;
        for source in [true, false] {
            let want = if source { [&new, &old] } else { [&old, &new] };
            let what = format!("{format:?}, stencil {stencil}, the source {source}");
            let (src, dst) = (made(b, &old), made(b, &other));
            b.submit();
            // A copy between textures names no aspect: it moves both.
            b.copy_texture(&whole(&src, false), &whole(&dst, false), all);
            write(
                b,
                if source { &src } else { &dst },
                &new,
                WriteMode::Ordered,
            );
            for (texture, want) in [&src, &dst].into_iter().zip(want) {
                let got = read_texture(b, whole(texture, stencil), all, texel as usize);
                assert_eq!(&got, want, "a texture copy of {what}");
            }

            let (src, dst) = (held(b, &old), made(b, &other));
            b.submit();
            b.copy_buffer_to_texture(&rows(&src, texel), &whole(&dst, stencil), all);
            match source {
                true => b.write_buffer(&src, 0, &new, WriteMode::Ordered),
                false => write(b, &dst, &new, WriteMode::Ordered),
            }
            let got = read_buffer(b, &src, 0, size as u64);
            assert_eq!(&got, want[0], "the buffer of a copy into {what}");
            let got = read_texture(b, whole(&dst, stencil), all, texel as usize);
            assert_eq!(&got, want[1], "a copy into {what}");

            let (src, dst) = (made(b, &old), held(b, &other));
            b.submit();
            b.copy_texture_to_buffer(&whole(&src, stencil), &rows(&dst, texel), all);
            match source {
                true => write(b, &src, &new, WriteMode::Ordered),
                false => b.write_buffer(&dst, 0, &new, WriteMode::Ordered),
            }
            let got = read_texture(b, whole(&src, stencil), all, texel as usize);
            assert_eq!(&got, want[0], "the texture of a copy out of {what}");
            let got = read_buffer(b, &dst, 0, size as u64);
            assert_eq!(&got, want[1], "a copy out of {what}");
        }
        // A copy of a part into a texture, or out of it, before the whole is written.
        fn part<B: Gpu>(texture: &B::Texture, stencil: bool) -> TextureRegion<'_, B> {
            TextureRegion {
                origin: Origin { x: 1, y: 2, z: 0 },
                stencil,
                ..region(texture, 0, 0, 0, 0)
            }
        }
        // Of a level of 16-bit depth a buffer fills the whole or nothing (WebGPU).
        if format != Format::Depth16Unorm {
            let (src, dst) = (held(b, &old), made(b, &other));
            b.submit();
            b.copy_buffer_to_texture(&rows(&src, texel), &part(&dst, stencil), extent(2, 1, 1));
            write(b, &dst, &new, WriteMode::Ordered);
            let got = read_texture(b, whole(&dst, stencil), all, texel as usize);
            assert_eq!(
                got, new,
                "a copy into a part of {format:?}, stencil {stencil}"
            );
        }
        let (src, dst) = (made(b, &old), held(b, &other));
        b.submit();
        b.copy_texture_to_buffer(&part(&src, stencil), &rows(&dst, texel), extent(2, 1, 1));
        write(b, &src, &new, WriteMode::Ordered);
        let row = 2 * texel as usize;
        let from = (2 * 4 + 1) * texel as usize;
        let got = read_buffer(b, &dst, 0, row as u64);
        assert_eq!(
            got,
            old[from..from + row],
            "a copy out of a part of {format:?}, stencil {stencil}"
        );
        // A read back holds what the texture held when it was recorded.
        let texture = made(b, &old);
        b.submit();
        let source = ReadSource::Texture {
            region: whole(&texture, stencil),
            extent: all,
        };
        let held = b.read_back(&source).expect("read_back");
        write(b, &texture, &new, WriteMode::Ordered);
        b.submit();
        b.wait_read(&held);
        let mut got = vec![0; size];
        b.finish_read(held, &mut got);
        assert_eq!(got, old, "a read back of {format:?}, stencil {stencil}");
    }

    // A pass's target, and a resolve's.
    let bytes = pattern(64, 45);
    let write = |b: &mut B, t: &B::Texture| {
        let at = region(t, 0, 0, 0, 0);
        b.write_texture(&at, extent(4, 4, 1), &bytes, 16, 4, WriteMode::Ordered);
    };
    let target = |b: &mut B| {
        let usage = TextureUsage::RENDER | TextureUsage::COPY_SRC | TextureUsage::COPY_DST;
        let made = texture(b, Format::Rgba8Unorm, (4, 4), 1, 1, usage);
        let seen = view(b, &made, Format::Rgba8Unorm);
        (made, seen)
    };
    let (t, v) = target(b);
    b.submit();
    b.begin_pass(&color_pass::<B>(&v, LoadOp::Clear(f32_bits([1.0; 4]))));
    b.end_pass();
    write(b, &t);
    let got = read_texture(b, region(&t, 0, 0, 0, 0), extent(4, 4, 1), 4);
    assert_eq!(got, bytes, "a pass's target");
    let depth = Format::Depth32Float;
    if b.caps().formats.uses[depth as usize].contains(FormatUse::COPY_OUT) {
        let usage = TextureUsage::RENDER | TextureUsage::COPY_SRC | TextureUsage::COPY_DST;
        let t = texture(b, depth, (4, 4), 1, 1, usage);
        let v = view(b, &t, depth);
        b.submit();
        b.begin_pass(&PassDesc {
            colors: Default::default(),
            depth: Some(DepthAttachment {
                view: &v,
                depth: Some(AspectOps {
                    load: LoadOp::Clear(1.0f32.to_bits()),
                    store: StoreOp::Store,
                    read_only: false,
                }),
                stencil: None,
            }),
            empty: None,
            occlusion: None,
        });
        b.end_pass();
        let bytes = eighths(4);
        let at = region(&t, 0, 0, 0, 0);
        b.write_texture(&at, extent(4, 4, 1), &bytes, 16, 4, WriteMode::Ordered);
        let got = read_texture(b, region(&t, 0, 0, 0, 0), extent(4, 4, 1), 4);
        assert_eq!(got, bytes, "a pass's depth target");
    }
    if let Some((ms, samples)) = four_sample_target(b, 4) {
        let (t, _) = target(b);
        b.begin_pass(&color_pass::<B>(
            &samples,
            LoadOp::Clear(f32_bits([1.0; 4])),
        ));
        b.end_pass();
        b.submit();
        let [from, to] = [&ms, &t].map(|t| region(t, 0, 0, 0, 0));
        b.resolve(&from, &to, Format::Rgba8Unorm);
        write(b, &t);
        let got = read_texture(b, region(&t, 0, 0, 0, 0), extent(4, 4, 1), 4);
        assert_eq!(got, bytes, "a resolve's target");
    }

    // The arguments and the words of a dispatch.
    if b.caps()
        .features
        .contains(Features::COMPUTE | Features::INDIRECT)
    {
        let made = |b: &mut B, usage, values: &[u32]| {
            let usage = usage | BufferUsage::COPY_SRC | BufferUsage::COPY_DST;
            let made = buffer(b, values.len() as u64 * 4, usage);
            b.write_buffer(&made, 0, &words(values), WriteMode::Discard);
            made
        };
        let cs = shader(b, ADD_ONE, "cs", ShaderStage::Compute);
        let program = b
            .create_program(&Program::Compute(&cs))
            .expect("create_program");
        for arguments in [true, false] {
            let out = made(b, BufferUsage::STORAGE, &[10, 20, 30, 40]);
            let args = made(b, BufferUsage::INDIRECT, &[3, 1, 1]);
            let range = BufferRange {
                buffer: &out,
                offset: 0,
                size: 16,
            };
            let set = b.create_binding_set(&[BindingEntry {
                binding: 160,
                stages: StageSet::COMPUTE,
                resource: BindingResource::StorageBuffer {
                    range,
                    writable: true,
                },
            }]);
            let set = set.expect("create_binding_set");
            b.submit();
            let groups = DispatchGroups::Indirect {
                args: &args,
                offset: 0,
            };
            b.dispatch(&DispatchCall {
                program: &program,
                bindings: [Some(&set), None, None, None],
                immediates: &[],
                groups,
            })
            .expect("dispatch");
            let want = match arguments {
                true => {
                    b.write_buffer(&args, 0, &words(&[1, 1, 1]), WriteMode::Ordered);
                    [11, 21, 31, 40]
                }
                false => {
                    b.write_buffer(&out, 0, &words(&[5, 6, 7, 8]), WriteMode::Ordered);
                    [5, 6, 7, 8]
                }
            };
            let got = read_buffer(b, &out, 0, 16);
            assert_eq!(got, words(&want), "a dispatch, its arguments {arguments}");
        }
    }
}

/// Copies over a target after draws with blending, a write mask, culling or edges, and states the picture each time.
pub fn a_copy_takes_none_of_the_state_of_the_draw_before<B: Gpu>(mut b: B) {
    // A copy takes none of the state of the draw before it: a 4 by 4 `rgba8unorm` target cleared to 0.6 is
    // drawn over with 0.2 adding one and one, red written alone, culling the face the quad does not show
    // (0.8, 0.6, 0.6, 0.6), then a pattern of `rgba8sint` texels is copied over it, which keeps every bit;

    // once culling fronts and once backs.

    // Where polygons may be drawn as their edges, the target is cleared to 0.6 again, a quad's edges are
    // drawn into another target, and the pattern copied over the target keeps every bit.
    let n: u32 = 4;
    let has = |b: &B, f: Format, u: FormatUse| b.caps().formats.uses[f as usize].contains(u);
    if !has(&b, Format::Rgba8Sint, FormatUse::SAMPLE)
        || !has(
            &b,
            Format::Rgba8Unorm,
            FormatUse::COPY_OUT | FormatUse::RENDER,
        )
    {
        return;
    }
    let usage = TextureUsage::RENDER
        | TextureUsage::COPY_SRC
        | TextureUsage::COPY_DST
        | TextureUsage::SAMPLE;
    let t = texture(&mut b, Format::Rgba8Unorm, (n, n), 1, 1, usage);
    let v = view(&mut b, &t, Format::Rgba8Unorm);
    let pattern: Vec<u8> = (0..4 * n * n).map(|i| (i * 67 + 13) as u8).collect();
    let src = texture(&mut b, Format::Rgba8Sint, (n, n), 1, 1, usage);
    b.write_texture(
        &region(&src, 0, 0, 0, 0),
        extent(n, n, 1),
        &pattern,
        4 * n,
        n,
        WriteMode::Ordered,
    );
    let p = program(&mut b, VALUED, "half", "grey");
    let add = BlendComponent {
        src: BlendFactor::One,
        dst: BlendFactor::One,
        op: BlendOp::Add,
    };
    let bl = blend(
        &mut b,
        RenderTargetBlend {
            blend: Some((add, add)),
            writes: ColorWrites::R,
        },
    );
    let ds = depth_test(&mut b, None, false);
    let vl = positions_and_values(&mut b);
    let vp = viewport(n, n);
    let drawn = picture(n, |_, _| [0.8, 0.6, 0.6, 0.6].map(unorm8));
    // (culled face, the quad's winding: counter-clockwise shows its front)
    for (cull, ccw) in [(CullMode::Front, false), (CullMode::Back, true)] {
        let rs = raster(&mut b, cull);
        let vb = vertex_buffer(&mut b, &column_quads(n, &[(0, n, 0.2, ccw)]));
        let streams = [Some(VertexBinding {
            buffer: &vb,
            offset: 0,
        })];
        pass_of(
            &mut b,
            &color_pass::<B>(&v, LoadOp::Clear(f32_bits([0.6; 4]))),
            &[call(
                &p,
                &bl,
                &ds,
                &rs,
                &vl,
                &streams,
                &vp,
                Topology::TriangleStrip,
                vertices(0, 4),
            )],
        );
        let got = read_texture(&mut b, region(&t, 0, 0, 0, 0), extent(n, n, 1), 4);
        assert_close(&got, &drawn, 1, 4, n as usize);
        b.copy_texture(
            &region(&src, 0, 0, 0, 0),
            &region(&t, 0, 0, 0, 0),
            extent(n, n, 1),
        );
        let got = read_texture(&mut b, region(&t, 0, 0, 0, 0), extent(n, n, 1), 4);
        assert_eq!(got, pattern, "the copy after a draw culling {cull:?}");
    }
    if b.caps().features.contains(Features::POLYGON_MODE) {
        let (_, other) = rgba8_target(&mut b, n);
        let rs = b
            .create_raster(&RasterDesc {
                fill: FillMode::Line,
                ..raster_desc(any_provoking(&b))
            })
            .expect("create_raster");
        let vb = vertex_buffer(&mut b, &column_quads(n, &[(0, n, 0.2, false)]));
        let streams = [Some(VertexBinding {
            buffer: &vb,
            offset: 0,
        })];
        let grey = LoadOp::Clear(f32_bits([0.6; 4]));
        pass_of(&mut b, &color_pass::<B>(&v, grey), &[]);
        let got = read_texture(&mut b, region(&t, 0, 0, 0, 0), extent(n, n, 1), 4);
        assert_close(&got, &picture(n, |_, _| [unorm8(0.6); 4]), 1, 4, n as usize);
        pass_of(
            &mut b,
            &color_pass::<B>(&other, LoadOp::Clear([0; 4])),
            &[call(
                &p,
                &bl,
                &ds,
                &rs,
                &vl,
                &streams,
                &vp,
                Topology::TriangleStrip,
                vertices(0, 4),
            )],
        );
        b.copy_texture(
            &region(&src, 0, 0, 0, 0),
            &region(&t, 0, 0, 0, 0),
            extent(n, n, 1),
        );
        let got = read_texture(&mut b, region(&t, 0, 0, 0, 0), extent(n, n, 1), 4);
        assert_eq!(got, pattern, "the copy after a draw of edges");
    }
    ok(&mut b);
}

/// Draws a 2 by 1 texture of black and grey stretched over a 3 by 3 `rgba8unorm` target by a linear sampler, runs
/// `between`, then makes the same draw call again over the target cleared to white: each draw writes black, their
/// average and grey across, whatever `between` did. A back end that carries out `between` by draws with programs,
/// textures and samplers of its own (WebGL 2's depth and stencil writes and read backs) still draws the second call with
/// the guest's.
fn the_same_draw_after<B: Gpu>(b: &mut B, between: impl FnOnce(&mut B)) {
    const STRETCHED: &str = "
@group(0) @binding(32) var t: texture_2d<f32>;
@group(0) @binding(16) var s: sampler;
struct Out { @builtin(position) pos: vec4<f32>, @location(0) uv: vec2<f32> }
@vertex fn vs(@location(0) p: vec2<f32>) -> Out {
    return Out(vec4<f32>(p, 0.5, 1.0), p * vec2<f32>(0.5, -0.5) + 0.5);
}
@fragment fn fs(@location(0) uv: vec2<f32>) -> @location(0) vec4<f32> {
    return textureSample(t, s, uv);
}
";
    const N: u32 = 3;
    let (t, v) = rgba8_target(b, N);
    let format = Format::Rgba8Unorm;
    let usage = TextureUsage::SAMPLE | TextureUsage::COPY_DST;
    let source = texture(b, format, (2, 1), 1, 1, usage);
    let texels = [0, 0, 0, 255, 200, 200, 200, 255];
    let at = region(&source, 0, 0, 0, 0);
    b.write_texture(&at, extent(2, 1, 1), &texels, 8, 1, WriteMode::Ordered);
    let sampled = view(b, &source, format);
    let linear = b
        .create_sampler(&SamplerDesc {
            min: Filter::Linear,
            mag: Filter::Linear,
            mip: Filter::Nearest,
            address: [AddressMode::Clamp; 3],
            lod_range: [0.0f32.to_bits(), 32.0f32.to_bits()],
            anisotropy: 1,
            compare: None,
            border: BorderColor::TransparentBlack,
        })
        .expect("create_sampler");
    let [texture, sampler] = [
        (32, BindingResource::Texture(&sampled)),
        (16, BindingResource::Sampler(&linear)),
    ]
    .map(|(binding, resource)| BindingEntry {
        binding,
        stages: StageSet::FRAGMENT,
        resource,
    });
    let set = b
        .create_binding_set(&[texture, sampler])
        .expect("create_binding_set");
    let quad = vertex_buffer(b, &QUAD);
    let p = program(b, STRETCHED, "vs", "fs");
    let bl = blend(b, opaque());
    let ds = depth_test(b, None, false);
    let rs = raster(b, CullMode::None);
    let vl = positions(b);
    let vp = viewport(N, N);
    let streams = [Some(VertexBinding {
        buffer: &quad,
        offset: 0,
    })];
    let want = picture(N, |x, _| {
        let grey = 100 * x as u8;
        [grey, grey, grey, 255]
    });
    let white = LoadOp::Clear(f32_bits([1.0; 4]));
    let mut between = Some(between);
    for _ in 0..2 {
        let strip = Topology::TriangleStrip;
        let fixed = call(&p, &bl, &ds, &rs, &vl, &streams, &vp, strip, vertices(0, 4));
        let drawn = DrawCall {
            bindings: [Some(&set), None, None, None],
            ..fixed
        };
        pass_of(b, &color_pass::<B>(&v, white), &[drawn]);
        let got = read_texture(b, region(&t, 0, 0, 0, 0), extent(N, N, 1), 4);
        assert_close(&got, &want, 1, 4, N as usize);
        if let Some(between) = between.take() {
            between(b);
        }
    }
    ok(b);
}

/// A 2 by 2 texture of the depth or stencil `format` that can be written and read back.
fn depth_or_stencil_texture<B: Gpu>(b: &mut B, format: Format) -> B::Texture {
    needs(b, format, FormatUse::DEPTH_STENCIL);
    texture(
        b,
        format,
        (2, 2),
        1,
        1,
        TextureUsage::RENDER | TextureUsage::COPY_SRC | TextureUsage::COPY_DST,
    )
}

/// The 2 by 2 `depth16unorm` words 0, 65535, 21845 and 43690 as bytes.
fn depth16_words() -> Vec<u8> {
    [0u16, 65535, 21845, 43690]
        .iter()
        .flat_map(|w| w.to_le_bytes())
        .collect()
}

/// A draw after a write of depth texels takes its own program: `the_same_draw_after` a write of
/// four `depth16unorm` words.
pub fn a_draw_after_a_depth_write_takes_its_own_program<B: Gpu>(mut b: B) {
    let d = depth_or_stencil_texture(&mut b, Format::Depth16Unorm);
    the_same_draw_after(&mut b, |b| {
        b.write_texture(
            &region(&d, 0, 0, 0, 0),
            extent(2, 2, 1),
            &depth16_words(),
            4,
            2,
            WriteMode::Ordered,
        );
    });
}

/// A draw after a write of stencil texels takes its own program: `the_same_draw_after` a write of
/// the stencil values 0, 255, 0x5a and 0xa5 into a `depth24plus-stencil8` texture.
pub fn a_draw_after_a_stencil_write_takes_its_own_program<B: Gpu>(mut b: B) {
    let s = depth_or_stencil_texture(&mut b, Format::Depth24PlusStencil8);
    the_same_draw_after(&mut b, |b| {
        b.write_texture(
            &TextureRegion {
                stencil: true,
                ..region(&s, 0, 0, 0, 0)
            },
            extent(2, 2, 1),
            &[0, 255, 0x5a, 0xa5],
            2,
            2,
            WriteMode::Ordered,
        );
    });
}

/// A draw after a read back of depth takes its own program: `the_same_draw_after` a write of four
/// `depth16unorm` words and their read back, which gives those words.
pub fn a_draw_after_a_depth_read_back_takes_its_own_program<B: Gpu>(mut b: B) {
    if !b.caps().formats.uses[Format::Depth16Unorm as usize].contains(FormatUse::COPY_OUT) {
        return;
    }
    let d = depth_or_stencil_texture(&mut b, Format::Depth16Unorm);
    the_same_draw_after(&mut b, |b| {
        let words = depth16_words();
        b.write_texture(
            &region(&d, 0, 0, 0, 0),
            extent(2, 2, 1),
            &words,
            4,
            2,
            WriteMode::Ordered,
        );
        let got = read_texture(b, region(&d, 0, 0, 0, 0), extent(2, 2, 1), 2);
        assert_eq!(got, words, "the depth read back");
    });
}

/// A draw after a read back of stencil takes its own program: `the_same_draw_after` a write of
/// the stencil values 0, 255, 0x5a and 0xa5 into a `depth24plus-stencil8` texture and their read
/// back, which gives those values.
pub fn a_draw_after_a_stencil_read_back_takes_its_own_program<B: Gpu>(mut b: B) {
    let format = Format::Depth24PlusStencil8;
    if !b.caps().formats.uses[format as usize].contains(FormatUse::COPY_OUT) {
        return;
    }
    let s = depth_or_stencil_texture(&mut b, format);
    the_same_draw_after(&mut b, |b| {
        let values = [0, 255, 0x5a, 0xa5];
        let at = TextureRegion {
            stencil: true,
            ..region(&s, 0, 0, 0, 0)
        };
        b.write_texture(&at, extent(2, 2, 1), &values, 2, 2, WriteMode::Ordered);
        let got = read_texture(b, at, extent(2, 2, 1), 1);
        assert_eq!(got, values, "the stencil read back");
    });
}

/// A draw after a read back of 24-bit depth takes its own program: `the_same_draw_after` a write
/// of the `depth24plus` words 0, 0xffffff, 0 and 0xffffff and their read back, which gives depths
/// 0, 1, 0 and 1 (each stored exactly, as unorm or as a float).
pub fn a_draw_after_a_24_bit_depth_read_back_takes_its_own_program<B: Gpu>(mut b: B) {
    let format = Format::Depth24Plus;
    if !b.caps().formats.uses[format as usize].contains(FormatUse::COPY_OUT) {
        return;
    }
    let d = depth_or_stencil_texture(&mut b, format);
    the_same_draw_after(&mut b, |b| {
        let words: Vec<u8> = [0u32, 0xff_ffff, 0, 0xff_ffff]
            .iter()
            .flat_map(|w| w.to_le_bytes())
            .collect();
        b.write_texture(
            &region(&d, 0, 0, 0, 0),
            extent(2, 2, 1),
            &words,
            8,
            2,
            WriteMode::Ordered,
        );
        let got = read_texture(b, region(&d, 0, 0, 0, 0), extent(2, 2, 1), 4);
        let depths: Vec<f64> = got.chunks(4).map(|t| decode_depth(format, t)).collect();
        assert_eq!(depths, [0.0, 1.0, 0.0, 1.0], "the 24-bit depth read back");
    });
}

/// Copies four-sample texels of alpha 0 after a draw with alpha to coverage, and states the copy.
pub fn a_copy_of_samples_takes_no_alpha_to_coverage_of_the_draw_before<B: Gpu>(mut b: B) {
    // A copy takes no alpha to coverage from the draw before it. Two 4 by 4 four-sample `rgba8unorm`
    // textures: the source cleared to (1, 0, 0, 0), the destination cleared to blue (0, 0, 1, 1) and
    // drawn over with alpha to coverage on by a quad of alpha 0, which covers no sample.

    // WebGPU's alpha 0 covers none, so it resolves to blue. The whole source is then copied over it; a
    // copy takes no draw state, so every sample is the source's and it resolves to (255, 0, 0, 0).
    let n: u32 = 4;
    assert!(
        b.caps().formats.takes_samples(Format::Rgba8Unorm, 4),
        "four samples of rgba8unorm, which WebGPU guarantees"
    );
    let samples = |b: &mut B| {
        b.create_texture(&TextureDesc {
            dimension: TextureDimension::D2,
            format: Format::Rgba8Unorm,
            width: n,
            height: n,
            depth_or_layers: 1,
            mip_levels: 1,
            samples: 4,
            usage: TextureUsage::RENDER | TextureUsage::COPY_SRC | TextureUsage::COPY_DST,
            cube: false,
            reinterpret: false,
        })
        .expect("create_texture")
    };
    let (src, dst) = (samples(&mut b), samples(&mut b));
    let sv = view(&mut b, &src, Format::Rgba8Unorm);
    let dv = view(&mut b, &dst, Format::Rgba8Unorm);
    let (t, _) = rgba8_target(&mut b, n);
    let vb = vertex_buffer(&mut b, &column_quads(n, &[(0, n, 0.8, false)]));
    let p = program(&mut b, VALUED, "half", "transparent");
    let coverage = b
        .create_blend(&BlendDesc {
            targets: [opaque(); MAX_COLOR_TARGETS],
            same_for_all: true,
            alpha_to_coverage: true,
            logic_op: None,
        })
        .expect("create_blend");
    let ds = depth_test(&mut b, None, false);
    let rs = raster(&mut b, CullMode::None);
    let vl = positions_and_values(&mut b);
    let vp = viewport(n, n);
    let streams = [Some(VertexBinding {
        buffer: &vb,
        offset: 0,
    })];
    let draw = call(
        &p,
        &coverage,
        &ds,
        &rs,
        &vl,
        &streams,
        &vp,
        Topology::TriangleStrip,
        vertices(0, 4),
    );
    pass_of(
        &mut b,
        &color_pass::<B>(&sv, LoadOp::Clear(f32_bits([1.0, 0.0, 0.0, 0.0]))),
        &[],
    );
    pass_of(
        &mut b,
        &color_pass::<B>(&dv, LoadOp::Clear(f32_bits([0.0, 0.0, 1.0, 1.0]))),
        &[draw],
    );
    let resolved = |b: &mut B| {
        b.resolve(
            &region(&dst, 0, 0, 0, 0),
            &region(&t, 0, 0, 0, 0),
            Format::Rgba8Unorm,
        );
        read_texture(b, region(&t, 0, 0, 0, 0), extent(n, n, 1), 4)
    };
    let got = resolved(&mut b);
    assert_eq!(got, picture(n, |_, _| [0, 0, 255, 255]), "the draw");
    b.copy_texture(
        &region(&src, 0, 0, 0, 0),
        &region(&dst, 0, 0, 0, 0),
        extent(n, n, 1),
    );
    let got = resolved(&mut b);
    assert_eq!(got, picture(n, |_, _| [255, 0, 0, 0]), "the copy");
    ok(&mut b);
}

/// Runs each suite function as its own test on a back end made anew for every test.
///
/// A back end is built alone through [`StandaloneGpu`], so every implementation says `StandaloneGpu: yes`.
#[macro_export]
macro_rules! tests {
    (@StandaloneGpu yes ($value:expr)) => {
        $crate::tests!(@StandaloneGpu yes ($value) ($value));
    };
    (@StandaloneGpu yes ($base:expr) ($value:expr)) => {
        mod standalone_gpu {}
    };
    (@StandaloneGpu no ($value:expr)) => {
        mod standalone_gpu {
            #[test]
            fn lacks_standalone_gpu() {
                struct Probe<T>(::core::marker::PhantomData<T>);
                impl<T> ::core::clone::Clone for Probe<T> {
                    fn clone(&self) -> Self {
                        Probe(::core::marker::PhantomData)
                    }
                }
                struct Implemented;
                #[allow(dead_code)]
                impl<T: ::wcontainers_gpu::StandaloneGpu> Probe<T> {
                    fn clone(&self) -> Implemented {
                        Implemented
                    }
                }
                fn probe_of<T>(_value: &T) -> Probe<T> {
                    Probe(::core::marker::PhantomData)
                }
                let _: Probe<_> = probe_of(&$value).clone();
            }
        }
    };
    ($value:expr; StandaloneGpu: $standalone_gpu:ident $(($standalone_gpu_value:expr))?) => {
        #[test]
        fn buffer_writes_land_in_order_and_read_back() {
            $crate::buffer_writes_land_in_order_and_read_back($value);
        }

        #[test]
        fn texture_writes_land_and_read_back() {
            $crate::texture_writes_land_and_read_back($value);
        }

        #[test]
        fn a_copy_of_nothing_changes_nothing() {
            $crate::a_copy_of_nothing_changes_nothing($value);
        }

        #[test]
        fn a_query_never_begun_counts_nothing() {
            $crate::a_query_never_begun_counts_nothing($value);
        }

        #[test]
        fn a_target_the_fragment_stage_has_no_output_for_keeps_its_colours() {
            $crate::a_target_the_fragment_stage_has_no_output_for_keeps_its_colours($value);
        }

        #[test]
        fn a_draw_without_a_fragment_stage_leaves_its_colours() {
            $crate::a_draw_without_a_fragment_stage_leaves_its_colours($value);
        }

        #[test]
        fn a_read_back_of_nothing_holds_nothing() {
            $crate::a_read_back_of_nothing_holds_nothing($value);
        }

        #[test]
        fn a_level_is_at_least_a_texel_each_way() {
            $crate::a_level_is_at_least_a_texel_each_way($value);
        }

        #[test]
        fn copies_move_bytes_exactly() {
            $crate::copies_move_bytes_exactly($value);
        }

        #[test]
        fn clears_fill_exactly() {
            $crate::clears_fill_exactly($value);
        }

        #[test]
        fn triangle_covers_the_pixels_whose_centres_it_holds() {
            $crate::triangle_covers_the_pixels_whose_centres_it_holds($value);
        }

        #[test]
        fn textured_draw_with_depth_and_blending() {
            $crate::textured_draw_with_depth_and_blending($value);
        }

        #[test]
        fn presents_cleared_frames() {
            $crate::presents_cleared_frames($value);
        }

        #[test]
        fn edges_through_pixel_centres_follow_the_top_left_rule() {
            $crate::edges_through_pixel_centres_follow_the_top_left_rule($value);
        }

        #[test]
        fn strips_take_flat_values_from_the_provoking_vertex() {
            $crate::strips_take_flat_values_from_the_provoking_vertex($value);
        }

        #[test]
        fn depth_writes_off_leave_the_depth() {
            $crate::depth_writes_off_leave_the_depth($value);
        }

        #[test]
        fn a_fragment_covering_no_sample_writes_nothing() {
            $crate::a_fragment_covering_no_sample_writes_nothing($value);
        }

        #[test]
        fn srgb_targets_convert_colour_but_not_alpha() {
            $crate::srgb_targets_convert_colour_but_not_alpha($value);
        }

        #[test]
        fn generate_mips_averages_in_the_values_format() {
            $crate::generate_mips_averages_in_the_values_format($value);
        }

        #[test]
        fn values_are_interpolated_with_perspective() {
            $crate::values_are_interpolated_with_perspective($value);
        }

        #[test]
        fn the_scissor_bounds_the_draw() {
            $crate::the_scissor_bounds_the_draw($value);
        }

        #[test]
        fn a_scissor_past_the_target_is_clipped_to_it() {
            $crate::a_scissor_past_the_target_is_clipped_to_it($value);
        }

        #[test]
        fn clear_rects_clear_each_rectangle_clipped_to_the_view() {
            $crate::clear_rects_clear_each_rectangle_clipped_to_the_view($value);
        }

        #[test]
        fn clear_rects_clear_each_field_of_their_own_rectangle() {
            $crate::clear_rects_clear_each_field_of_their_own_rectangle($value);
        }

        #[test]
        fn clear_rects_clear_each_kind_of_format_by_its_value() {
            $crate::clear_rects_clear_each_kind_of_format_by_its_value($value);
        }

        #[test]
        fn copies_between_depth_stencil_textures_move_both_aspects() {
            $crate::copies_between_depth_stencil_textures_move_both_aspects($value);
        }

        #[test]
        fn stencil_operations_and_tests() {
            $crate::stencil_operations_and_tests($value);
        }

        #[test]
        fn each_face_takes_its_own_stencil_operations() {
            $crate::each_face_takes_its_own_stencil_operations($value);
        }

        #[test]
        fn near_clipping_and_the_viewport_depth_range() {
            $crate::near_clipping_and_the_viewport_depth_range($value);
        }

        #[test]
        fn linear_filtering_and_address_modes() {
            $crate::linear_filtering_and_address_modes($value);
        }

        #[test]
        fn each_uniform_block_reads_its_own_binding() {
            $crate::each_uniform_block_reads_its_own_binding($value);
        }

        #[test]
        fn instances_start_at_the_first_instance() {
            $crate::instances_start_at_the_first_instance($value);
        }

        #[test]
        fn a_stream_of_stride_zero_reads_its_first_element() {
            $crate::a_stream_of_stride_zero_reads_its_first_element($value);
        }

        #[test]
        fn layouts_that_take_turns_over_one_stream_read_each_its_own() {
            $crate::layouts_that_take_turns_over_one_stream_read_each_its_own($value);
        }

        #[test]
        fn programs_alike_but_for_a_sampler_read_each_through_its_own() {
            $crate::programs_alike_but_for_a_sampler_read_each_through_its_own($value);
        }

        #[test]
        fn programs_alike_but_for_their_immediates_places_read_each_its_own() {
            $crate::programs_alike_but_for_their_immediates_places_read_each_its_own($value);
        }

        #[test]
        fn passes_alike_but_for_one_target_go_each_into_its_own() {
            $crate::passes_alike_but_for_one_target_go_each_into_its_own($value);
        }

        #[test]
        fn draws_alike_but_for_their_topology_are_each_drawn_as_theirs() {
            $crate::draws_alike_but_for_their_topology_are_each_drawn_as_theirs($value);
        }

        #[test]
        fn rasters_alike_but_for_their_fill_or_mask_draw_each_as_theirs() {
            $crate::rasters_alike_but_for_their_fill_or_mask_draw_each_as_theirs($value);
        }

        #[test]
        fn layouts_alike_but_for_one_field_are_each_read_as_theirs() {
            $crate::layouts_alike_but_for_one_field_are_each_read_as_theirs($value);
        }

        #[test]
        fn two_streams_from_one_place_are_each_read_as_theirs() {
            $crate::two_streams_from_one_place_are_each_read_as_theirs($value);
        }

        #[test]
        fn a_set_is_read_in_whichever_stage_a_program_reads_it() {
            $crate::a_set_is_read_in_whichever_stage_a_program_reads_it($value);
        }

        #[test]
        fn a_dispatch_samples_a_colour_and_a_depth_in_turn() {
            $crate::a_dispatch_samples_a_colour_and_a_depth_in_turn($value);
        }

        #[test]
        fn a_pass_without_attachments_is_none_into_a_target_alike() {
            $crate::a_pass_without_attachments_is_none_into_a_target_alike($value);
        }

        #[test]
        fn a_uniform_block_of_no_bytes_is_refused() {
            $crate::a_uniform_block_of_no_bytes_is_refused($value);
        }

        #[test]
        fn a_uniform_block_past_its_buffers_end_is_refused() {
            $crate::a_uniform_block_past_its_buffers_end_is_refused($value);
        }

        #[test]
        fn a_uniform_block_at_no_place_for_one_is_itself_or_none() {
            $crate::a_uniform_block_at_no_place_for_one_is_itself_or_none($value);
        }

        #[test]
        fn comparison_samplers_compare_with_the_stored_depth() {
            $crate::comparison_samplers_compare_with_the_stored_depth($value);
        }

        #[test]
        fn indexed_strips_restart_and_add_the_base_vertex() {
            $crate::indexed_strips_restart_and_add_the_base_vertex($value);
        }

        #[test]
        fn an_indexed_draw_past_a_streams_end_covers_only_what_its_stream_allows() {
            $crate::an_indexed_draw_past_a_streams_end_covers_only_what_its_stream_allows($value);
        }

        #[test]
        fn draws_over_buffers_bound_at_their_end_draw_nothing() {
            $crate::draws_over_buffers_bound_at_their_end_draw_nothing($value);
        }

        #[test]
        fn a_blend_the_same_for_all_is_the_first_targets() {
            $crate::a_blend_the_same_for_all_is_the_first_targets($value);
        }

        #[test]
        fn a_stream_no_program_reads_may_go_unbound() {
            $crate::a_stream_no_program_reads_may_go_unbound($value);
        }
        #[test]
        fn a_blend_clamps_what_a_normalised_target_cannot_hold() {
            $crate::a_blend_clamps_what_a_normalised_target_cannot_hold($value);
        }

        #[test]
        fn a_pixels_samples_take_the_colour_of_its_centre() {
            $crate::a_pixels_samples_take_the_colour_of_its_centre($value);
        }

        #[test]
        fn a_linear_value_crosses_the_screen_evenly() {
            $crate::a_linear_value_crosses_the_screen_evenly($value);
        }

        #[test]
        fn a_pass_that_only_reads_depth_lets_a_program_load_it() {
            $crate::a_pass_that_only_reads_depth_lets_a_program_load_it($value);
        }

        #[test]
        fn each_of_many_primitives_blends_over_the_bits_a_packed_target_holds() {
            $crate::each_of_many_primitives_blends_over_the_bits_a_packed_target_holds($value);
        }

        #[test]
        fn each_aspect_a_pass_only_reads_is_loaded_in_it() {
            $crate::each_aspect_a_pass_only_reads_is_loaded_in_it($value);
        }

        #[test]
        fn a_programs_depth_goes_nowhere_without_a_depth_target() {
            $crate::a_programs_depth_goes_nowhere_without_a_depth_target($value);
        }

        #[test]
        fn a_target_of_stencil_alone_takes_a_block_that_writes_depth() {
            $crate::a_target_of_stencil_alone_takes_a_block_that_writes_depth($value);
        }

        #[test]
        fn every_way_to_read_an_array_takes_its_layer() {
            $crate::every_way_to_read_an_array_takes_its_layer($value);
        }

        #[test]
        fn a_draw_without_indices_ignores_its_index_binding() {
            $crate::a_draw_without_indices_ignores_its_index_binding($value);
        }

        #[test]
        fn fragments_write_storage_buffers() {
            $crate::fragments_write_storage_buffers($value);
        }

        #[test]
        fn multisampled_targets_cover_their_samples_and_resolve() {
            $crate::multisampled_targets_cover_their_samples_and_resolve($value);
        }

        #[test]
        fn resolves_average_in_the_format_named() {
            $crate::resolves_average_in_the_format_named($value);
        }

        #[test]
        fn a_multisampled_half_float_copy_keeps_each_channel() {
            $crate::a_multisampled_half_float_copy_keeps_each_channel($value);
        }

        #[test]
        fn programs_run_per_sample_and_read_samples() {
            $crate::programs_run_per_sample_and_read_samples($value);
        }

        #[test]
        fn a_draw_writes_every_colour_target_up_to_the_limit() {
            $crate::a_draw_writes_every_colour_target_up_to_the_limit($value);
        }

        #[test]
        fn a_query_used_again_before_its_read_back_finishes_keeps_each_result() {
            $crate::a_query_used_again_before_its_read_back_finishes_keeps_each_result($value);
        }

        #[test]
        fn occlusion_queries_answer_whether_samples_passed() {
            $crate::occlusion_queries_answer_whether_samples_passed($value);
        }

        #[test]
        fn stencil_references_and_masks_are_taken_per_face() {
            $crate::stencil_references_and_masks_are_taken_per_face($value);
        }

        #[test]
        fn a_draw_into_a_16_bit_packed_level_layer_or_slice_holds_its_bits() {
            $crate::a_draw_into_a_16_bit_packed_level_layer_or_slice_holds_its_bits($value);
        }

        #[test]
        fn the_pass_tracker_fits_each_target_differing_in_one_dimension() {
            $crate::the_pass_tracker_fits_each_target_differing_in_one_dimension($value);
        }

        #[test]
        fn the_pass_tracker_draws_into_each_targets_own_level_layer_and_slice() {
            $crate::the_pass_tracker_draws_into_each_targets_own_level_layer_and_slice($value);
        }

        #[test]
        fn programs_read_a_view_from_its_own_first_level_and_layer() {
            $crate::programs_read_a_view_from_its_own_first_level_and_layer($value);
        }

        #[test]
        fn a_pass_on_a_3d_slice_changes_that_slice_alone() {
            $crate::a_pass_on_a_3d_slice_changes_that_slice_alone($value);
        }

        #[test]
        fn the_occlusion_counter_counts_every_sample_that_passes() {
            $crate::the_occlusion_counter_counts_every_sample_that_passes($value);
        }

        #[test]
        fn the_occlusion_counter_counts_depth_writing_draws_on_a_copy_of_each_depth_target() {
            $crate::the_occlusion_counter_counts_depth_writing_draws_on_a_copy_of_each_depth_target($value);
        }

        #[test]
        fn the_occlusion_counter_uses_a_target_of_each_size_and_coverage() {
            $crate::the_occlusion_counter_uses_a_target_of_each_size_and_coverage($value);
        }

        #[test]
        fn fill_modes_draw_edges_or_corners() {
            $crate::fill_modes_draw_edges_or_corners($value);
        }

        #[test]
        fn values_pass_between_programs_by_location() {
            $crate::values_pass_between_programs_by_location($value);
        }

        #[test]
        fn vertices_pulled_from_storage_match_the_fetched_ones() {
            $crate::vertices_pulled_from_storage_match_the_fetched_ones($value);
        }

        #[test]
        fn constants_read_through_a_texture_lie_256_rows_to_a_texture_row() {
            $crate::constants_read_through_a_texture_lie_256_rows_to_a_texture_row($value);
        }

        #[test]
        fn missing_components_read_their_defaults() {
            $crate::missing_components_read_their_defaults($value);
        }

        #[test]
        fn captures_write_location_outputs_packed_in_draw_order() {
            $crate::captures_write_location_outputs_packed_in_draw_order($value);
        }

        #[test]
        fn a_draw_reads_the_size_of_a_one_texel_texture() {
            $crate::a_draw_reads_the_size_of_a_one_texel_texture($value);
        }

        #[test]
        fn a_draw_reads_the_layers_of_a_one_layer_array() {
            $crate::a_draw_reads_the_layers_of_a_one_layer_array($value);
        }

        #[test]
        fn a_capture_reads_each_attribute_as_its_format_says() {
            $crate::a_capture_reads_each_attribute_as_its_format_says($value);
        }

        #[test]
        fn captures_that_break_a_rule_are_refused() {
            $crate::captures_that_break_a_rule_are_refused(|| $value);
        }

        #[test]
        fn a_copy_within_one_subresource_moves_the_region() {
            $crate::a_copy_within_one_subresource_moves_the_region($value);
        }

        #[test]
        fn copies_between_subresources_of_one_texture_take_no_detour() {
            $crate::copies_between_subresources_of_one_texture_take_no_detour($value);
        }

        #[test]
        fn mips_generated_for_some_layers_leave_the_others() {
            $crate::mips_generated_for_some_layers_leave_the_others($value);
        }

        #[test]
        fn each_target_is_cleared_by_its_own_numbers() {
            $crate::each_target_is_cleared_by_its_own_numbers($value);
        }

        #[test]
        fn a_target_without_alpha_stays_opaque_at_each_place() {
            $crate::a_target_without_alpha_stays_opaque_at_each_place($value);
        }

        #[test]
        fn levels_of_an_array_and_a_volume_take_turns() {
            $crate::levels_of_an_array_and_a_volume_take_turns($value);
        }

        #[test]
        fn each_of_many_streams_is_read_from_where_it_is_bound() {
            $crate::each_of_many_streams_is_read_from_where_it_is_bound($value);
        }

        #[test]
        fn each_attribute_of_a_stream_is_read_in_its_own_format() {
            $crate::each_attribute_of_a_stream_is_read_in_its_own_format($value);
        }

        #[test]
        fn each_of_many_targets_blends_by_its_own_rule() {
            $crate::each_of_many_targets_blends_by_its_own_rule($value);
        }

        #[test]
        fn each_set_of_a_draw_is_the_one_bound_there() {
            $crate::each_set_of_a_draw_is_the_one_bound_there($value);
        }

        #[test]
        fn each_binding_of_a_set_is_read_before_a_later_write() {
            $crate::each_binding_of_a_set_is_read_before_a_later_write($value);
        }

        #[test]
        fn indices_and_arguments_written_after_a_draw_are_a_later_ones() {
            $crate::indices_and_arguments_written_after_a_draw_are_a_later_ones($value);
        }

        #[test]
        fn each_level_and_layer_is_written_and_copied_as_its_own() {
            $crate::each_level_and_layer_is_written_and_copied_as_its_own($value);
        }

        #[test]
        fn a_triangle_cut_at_both_depths_keeps_its_values_between_them() {
            $crate::a_triangle_cut_at_both_depths_keeps_its_values_between_them($value);
        }

        #[test]
        fn each_number_of_an_operation_counts() {
            $crate::each_number_of_an_operation_counts($value);
        }

        #[test]
        fn each_level_is_loaded_by_its_own_size() {
            $crate::each_level_is_loaded_by_its_own_size($value);
        }

        #[test]
        fn a_sample_between_two_levels_is_of_those_two() {
            $crate::a_sample_between_two_levels_is_of_those_two($value);
        }

        #[test]
        fn each_stream_and_factor_that_a_device_lacks_is_refused() {
            $crate::each_stream_and_factor_that_a_device_lacks_is_refused($value);
        }

        #[test]
        fn each_target_is_cleared_to_numbers_no_float_holds() {
            $crate::each_target_is_cleared_to_numbers_no_float_holds($value);
        }

        #[test]
        fn a_target_destroyed_after_its_pass_is_resolved_whole() {
            $crate::a_target_destroyed_after_its_pass_is_resolved_whole($value);
        }

        #[test]
        fn blend_constants_that_take_turns_are_each_draws_own() {
            $crate::blend_constants_that_take_turns_are_each_draws_own($value);
        }

        #[test]
        fn a_depth_a_pass_only_reads_is_loaded_from_each_set() {
            $crate::a_depth_a_pass_only_reads_is_loaded_from_each_set($value);
        }

        #[test]
        fn long_rows_are_copied_at_any_pitch_and_place() {
            $crate::long_rows_are_copied_at_any_pitch_and_place($value);
        }

        #[test]
        fn a_programs_depth_among_many_outputs_goes_nowhere() {
            $crate::a_programs_depth_among_many_outputs_goes_nowhere($value);
        }

        #[test]
        fn each_of_four_entry_points_is_of_its_own_stage() {
            $crate::each_of_four_entry_points_is_of_its_own_stage($value);
        }

        #[test]
        fn a_copy_within_one_3d_or_compressed_subresource_moves_the_region() {
            $crate::a_copy_within_one_3d_or_compressed_subresource_moves_the_region($value);
        }

        #[test]
        fn a_copy_within_one_depth_or_stencil_subresource_moves_the_region() {
            $crate::a_copy_within_one_depth_or_stencil_subresource_moves_the_region($value);
        }

        #[test]
        fn copies_of_whole_rows_or_columns_of_depth_or_stencil_move_only_them() {
            $crate::copies_of_whole_rows_or_columns_of_depth_or_stencil_move_only_them($value);
        }

        #[test]
        fn typed_buffers_through_storage_read_their_views_place_and_length() {
            $crate::typed_buffers_through_storage_read_their_views_place_and_length($value);
        }

        #[test]
        fn typed_buffers_through_a_texture_lie_2048_elements_to_a_row() {
            $crate::typed_buffers_through_a_texture_lie_2048_elements_to_a_row($value);
        }

        #[test]
        fn every_vertex_format_reads_its_element() {
            $crate::every_vertex_format_reads_its_element($value);
        }

        #[test]
        fn slow_paths_are_counted_and_warned_once() {
            $crate::slow_paths_are_counted_and_warned_once($value);
        }

        #[test]
        fn ring_writes_place_each_part_at_an_aligned_offset() {
            $crate::ring_writes_place_each_part_at_an_aligned_offset($value);
        }

        #[test]
        fn binding_sets_of_one_layout_share_its_key() {
            $crate::binding_sets_of_one_layout_share_its_key($value);
        }

        #[test]
        fn fences_are_done_once_waited_on() {
            $crate::fences_are_done_once_waited_on($value);
        }

        #[test]
        fn fans_cover_their_triangles() {
            $crate::fans_cover_their_triangles($value);
        }

        #[test]
        fn clear_texture_fills_every_texel() {
            $crate::clear_texture_fills_every_texel($value);
        }

        #[test]
        fn absent_abilities_answer_absent() {
            $crate::absent_abilities_answer_absent($value);
        }

        #[test]
        fn buffer_writes_from_changing_bytes_land_as_held() {
            $crate::buffer_writes_from_changing_bytes_land_as_held($value);
        }

        #[test]
        fn texture_writes_land_in_the_level_and_layer_they_name() {
            $crate::texture_writes_land_in_the_level_and_layer_they_name($value);
        }

        #[test]
        fn buffer_and_texture_copies_reach_the_3d_slices_they_name() {
            $crate::buffer_and_texture_copies_reach_the_3d_slices_they_name($value);
        }

        #[test]
        fn a_resolve_into_a_packed_level_and_layer_holds_its_bits() {
            $crate::a_resolve_into_a_packed_level_and_layer_holds_its_bits($value);
        }

        #[test]
        fn copies_land_in_the_level_layer_and_place_they_name() {
            $crate::copies_land_in_the_level_layer_and_place_they_name($value);
        }

        #[test]
        fn a_pass_resolves_into_the_level_and_layer_of_its_resolve_view() {
            $crate::a_pass_resolves_into_the_level_and_layer_of_its_resolve_view($value);
        }

        #[test]
        fn a_target_beside_one_lacking_a_channel_keeps_its_own_write_mask() {
            $crate::a_target_beside_one_lacking_a_channel_keeps_its_own_write_mask($value);
        }

        #[test]
        fn a_signed_normalised_level_drawn_into_reads_back_as_drawn() {
            $crate::a_signed_normalised_level_drawn_into_reads_back_as_drawn($value);
        }

        #[test]
        fn a_resolve_into_a_packed_level_rounds_its_average_to_the_formats_bits() {
            $crate::a_resolve_into_a_packed_level_rounds_its_average_to_the_formats_bits($value);
        }

        #[test]
        fn copies_land_in_the_level_and_face_of_one_layer_and_cube_textures() {
            $crate::copies_land_in_the_level_and_face_of_one_layer_and_cube_textures($value);
        }

        #[test]
        fn block_compressed_writes_land_in_the_level_layer_and_face_they_name() {
            $crate::block_compressed_writes_land_in_the_level_layer_and_face_they_name($value);
        }

        #[test]
        fn stencil_writes_land_in_the_level_and_layer_they_name() {
            $crate::stencil_writes_land_in_the_level_and_layer_they_name($value);
        }

        #[test]
        fn texture_writes_from_changing_bytes_land_as_held() {
            $crate::texture_writes_from_changing_bytes_land_as_held($value);
        }

        #[test]
        fn read_backs_finish_into_changing_bytes() {
            $crate::read_backs_finish_into_changing_bytes($value);
        }

        #[test]
        fn buffer_writes_from_changing_bytes_land_in_order() {
            $crate::buffer_writes_from_changing_bytes_land_in_order($value);
        }

        #[test]
        fn texture_read_backs_finish_into_changing_bytes() {
            $crate::texture_read_backs_finish_into_changing_bytes($value);
        }

        #[test]
        fn indirect_draws_and_dispatches_read_their_arguments_when_they_run() {
            $crate::indirect_draws_and_dispatches_read_their_arguments_when_they_run($value);
        }

        #[test]
        fn timestamps_between_passes_read_back_in_order() {
            $crate::timestamps_between_passes_read_back_in_order($value);
        }

        #[test]
        fn programs_ask_a_texture_its_levels_and_samples() {
            $crate::programs_ask_a_texture_its_levels_and_samples($value);
        }

        #[test]
        fn bgra4_texels_sample_and_copy_in_direct3d_bit_order() {
            $crate::bgra4_texels_sample_and_copy_in_direct3d_bit_order($value);
        }

        #[test]
        fn depth_bounds_keep_fragments_whose_stored_depth_lies_within() {
            $crate::depth_bounds_keep_fragments_whose_stored_depth_lies_within($value);
        }

        #[test]
        fn fragments_read_the_index_of_their_primitive() {
            $crate::fragments_read_the_index_of_their_primitive($value);
        }

        #[test]
        fn programs_compute_in_16_bit_floats() {
            $crate::programs_compute_in_16_bit_floats($value);
        }

        #[test]
        fn vertex_programs_write_storage_buffers() {
            $crate::vertex_programs_write_storage_buffers($value);
        }

        #[test]
        fn clip_distances_clip_where_they_are_negative() {
            $crate::clip_distances_clip_where_they_are_negative($value);
        }

        #[test]
        fn fractional_viewports_cover_the_centres_within_them() {
            $crate::fractional_viewports_cover_the_centres_within_them($value);
        }

        #[test]
        fn prepared_combinations_draw_as_those_built_at_the_draw() {
            $crate::prepared_combinations_draw_as_those_built_at_the_draw($value);
        }

        #[test]
        fn instances_step_through_their_streams_at_each_streams_rate() {
            $crate::instances_step_through_their_streams_at_each_streams_rate($value);
        }

        #[test]
        fn a_stream_widened_on_the_host_drawn_again_in_one_pass_reads_its_elements() {
            $crate::a_stream_widened_on_the_host_drawn_again_in_one_pass_reads_its_elements($value);
        }

        #[test]
        fn a_stream_widened_on_the_host_drawn_again_in_a_later_pass_reads_its_elements() {
            $crate::a_stream_widened_on_the_host_drawn_again_in_a_later_pass_reads_its_elements($value);
        }

        #[test]
        fn captures_while_drawing_write_indexed_instances_in_draw_order() {
            $crate::captures_while_drawing_write_indexed_instances_in_draw_order($value);
        }

        #[test]
        fn a_capture_after_a_draw_of_its_stream_in_one_pass_writes_its_vertices() {
            $crate::a_capture_after_a_draw_of_its_stream_in_one_pass_writes_its_vertices($value);
        }

        #[test]
        fn a_capture_after_an_indexed_draw_of_its_buffers_in_one_pass_writes_its_vertices() {
            $crate::a_capture_after_an_indexed_draw_of_its_buffers_in_one_pass_writes_its_vertices($value);
        }

        #[test]
        fn a_capture_after_a_draw_of_its_stream_in_an_earlier_pass_writes_its_vertices() {
            $crate::a_capture_after_a_draw_of_its_stream_in_an_earlier_pass_writes_its_vertices($value);
        }

        #[test]
        fn a_capture_after_an_indexed_draw_of_its_buffers_in_an_earlier_pass_writes_its_vertices() {
            $crate::a_capture_after_an_indexed_draw_of_its_buffers_in_an_earlier_pass_writes_its_vertices($value);
        }

        #[test]
        fn depth_copies_through_buffers_keep_their_pitches_and_values() {
            $crate::depth_copies_through_buffers_keep_their_pitches_and_values($value);
        }

        #[test]
        fn every_24_bit_depth_word_copies_out_as_written() {
            $crate::every_24_bit_depth_word_copies_out_as_written($value);
        }

        #[test]
        fn a_24_bit_depth_level_and_a_texel_off_its_origin_copy_out_as_written() {
            $crate::a_24_bit_depth_level_and_a_texel_off_its_origin_copy_out_as_written($value);
        }

        #[test]
        fn depth32float_texels_at_the_floats_of_24_bit_words_copy_out_as_written() {
            $crate::depth32float_texels_at_the_floats_of_24_bit_words_copy_out_as_written($value);
        }

        #[test]
        fn the_largest_16_bit_index_without_restart_is_a_vertex() {
            $crate::the_largest_16_bit_index_without_restart_is_a_vertex($value);
        }

        #[test]
        fn a_24_bit_depth_copy_after_a_narrow_depth_range_copies_out_as_written() {
            $crate::a_24_bit_depth_copy_after_a_narrow_depth_range_copies_out_as_written($value);
        }

        #[test]
        fn every_16_bit_depth_word_copies_out_as_written() {
            $crate::every_16_bit_depth_word_copies_out_as_written($value);
        }

        #[test]
        fn every_face_of_a_cube_reads_and_copies_texel_for_texel() {
            $crate::every_face_of_a_cube_reads_and_copies_texel_for_texel($value);
        }

        #[test]
        fn float_targets_drawn_with_every_kind_of_value_read_back_its_bits() {
            $crate::float_targets_drawn_with_every_kind_of_value_read_back_its_bits($value);
        }

        #[test]
        fn float_texels_written_read_back_with_every_bit() {
            $crate::float_texels_written_read_back_with_every_bit($value);
        }

        #[test]
        fn typeless_group_copies_keep_every_bit() {
            $crate::typeless_group_copies_keep_every_bit($value);
        }

        #[test]
        fn programs_compute_integer_unary_operations_and_conversions() {
            $crate::programs_compute_integer_unary_operations_and_conversions($value);
        }

        #[test]
        fn states_needing_a_feature_are_made_exactly_when_it_is_reported() {
            $crate::states_needing_a_feature_are_made_exactly_when_it_is_reported($value);
        }

        #[test]
        fn loads_read_every_texel_of_every_level_beside_samples() {
            $crate::loads_read_every_texel_of_every_level_beside_samples($value);
        }

        #[test]
        fn each_sampler_takes_its_own_minifying_and_level_filters() {
            $crate::each_sampler_takes_its_own_minifying_and_level_filters($value);
        }

        #[test]
        fn depth_textures_copied_into_their_own_format_keep_every_value() {
            $crate::depth_textures_copied_into_their_own_format_keep_every_value($value);
        }

        #[test]
        fn writes_into_a_drawn_16_bit_float_level_keep_their_bits() {
            $crate::writes_into_a_drawn_16_bit_float_level_keep_their_bits($value);
        }

        #[test]
        fn every_byte_of_an_srgb_texture_copies_into_its_linear_twin_as_stored() {
            $crate::every_byte_of_an_srgb_texture_copies_into_its_linear_twin_as_stored($value);
        }

        #[test]
        fn each_draw_takes_its_own_scissor() {
            $crate::each_draw_takes_its_own_scissor($value);
        }

        #[test]
        fn each_draw_takes_its_own_viewport_and_depth_range() {
            $crate::each_draw_takes_its_own_viewport_and_depth_range($value);
        }

        #[test]
        fn each_draw_blends_with_its_own_constant() {
            $crate::each_draw_blends_with_its_own_constant($value);
        }

        #[test]
        fn each_draw_tests_the_stencil_against_its_own_reference() {
            $crate::each_draw_tests_the_stencil_against_its_own_reference($value);
        }

        #[test]
        fn each_draw_takes_each_field_of_its_own_scissor() {
            $crate::each_draw_takes_each_field_of_its_own_scissor($value);
        }

        #[test]
        fn each_draw_takes_each_field_of_its_own_viewport() {
            $crate::each_draw_takes_each_field_of_its_own_viewport($value);
        }

        #[test]
        fn each_draw_takes_each_end_of_its_own_depth_range() {
            $crate::each_draw_takes_each_end_of_its_own_depth_range($value);
        }

        #[test]
        fn each_draw_blends_with_each_channel_of_its_own_constant() {
            $crate::each_draw_blends_with_each_channel_of_its_own_constant($value);
        }

        #[test]
        fn each_draw_takes_each_field_of_each_face_of_its_own_stencil_block() {
            $crate::each_draw_takes_each_field_of_each_face_of_its_own_stencil_block($value);
        }

        #[test]
        fn constant_depth_offsets_on_float_formats_step_by_the_depths_binade() {
            $crate::constant_depth_offsets_on_float_formats_step_by_the_depths_binade($value);
        }

        #[test]
        fn a_depth_test_without_a_depth_aspect_passes() {
            $crate::a_depth_test_without_a_depth_aspect_passes($value);
        }

        #[test]
        fn a_long_buffer_clear_fills_exactly_its_range() {
            $crate::a_long_buffer_clear_fills_exactly_its_range($value);
        }

        #[test]
        fn every_blend_factor_weighs_by_what_it_names() {
            $crate::every_blend_factor_weighs_by_what_it_names($value);
        }

        #[test]
        fn min_and_max_blends_ignore_their_factors() {
            $crate::min_and_max_blends_ignore_their_factors($value);
        }

        #[test]
        fn blends_into_normalised_targets_clamp_the_fragment_first() {
            $crate::blends_into_normalised_targets_clamp_the_fragment_first($value);
        }

        #[test]
        fn a_depth_write_after_a_draw_in_a_narrowed_depth_range_lands_as_written() {
            $crate::a_depth_write_after_a_draw_in_a_narrowed_depth_range_lands_as_written($value);
        }

        #[test]
        fn each_target_takes_each_field_of_its_own_blend() {
            $crate::each_target_takes_each_field_of_its_own_blend($value);
        }

        #[test]
        fn each_draw_takes_each_field_of_its_own_blend() {
            $crate::each_draw_takes_each_field_of_its_own_blend($value);
        }

        #[test]
        fn a_draw_after_stencil_texels_are_written_or_read_takes_its_own_stencil_state() {
            $crate::a_draw_after_stencil_texels_are_written_or_read_takes_its_own_stencil_state($value);
        }

        #[test]
        fn each_draw_takes_each_field_of_its_own_depth_offset() {
            $crate::each_draw_takes_each_field_of_its_own_depth_offset($value);
        }

        #[test]
        fn copies_take_each_field_of_their_own_region() {
            $crate::copies_take_each_field_of_their_own_region($value);
        }

        #[test]
        fn each_draw_reads_each_dimension_of_its_own_texture() {
            $crate::each_draw_reads_each_dimension_of_its_own_texture($value);
        }

        #[test]
        fn a_view_from_a_later_level_reads_that_levels_dimensions() {
            $crate::a_view_from_a_later_level_reads_that_levels_dimensions($value);
        }

        #[test]
        fn a_sample_takes_its_samplers_levels_of_detail() {
            $crate::a_sample_takes_its_samplers_levels_of_detail($value);
        }

        #[test]
        fn a_view_loaded_then_sampled_beside_another_texture_reads_its_own_level() {
            $crate::a_view_loaded_then_sampled_beside_another_texture_reads_its_own_level($value);
        }

        #[test]
        fn each_draw_takes_its_own_depth_and_stencil_block() {
            $crate::each_draw_takes_its_own_depth_and_stencil_block($value);
        }

        #[test]
        fn each_draw_takes_its_own_blend_block() {
            $crate::each_draw_takes_its_own_blend_block($value);
        }

        #[test]
        fn each_draw_takes_its_own_alpha_to_coverage() {
            $crate::each_draw_takes_its_own_alpha_to_coverage($value);
        }

        #[test]
        fn each_draw_takes_its_own_raster_block() {
            $crate::each_draw_takes_its_own_raster_block($value);
        }

        #[test]
        fn each_draw_runs_its_own_program() {
            $crate::each_draw_runs_its_own_program($value);
        }

        #[test]
        fn each_draw_reads_its_own_bindings() {
            $crate::each_draw_reads_its_own_bindings($value);
        }

        #[test]
        fn each_draw_reads_its_own_streams_and_indices() {
            $crate::each_draw_reads_its_own_streams_and_indices($value);
        }

        #[test]
        fn a_pass_without_attachments_writes_no_earlier_target() {
            $crate::a_pass_without_attachments_writes_no_earlier_target($value);
        }

        #[test]
        fn each_draw_samples_its_own_aspect() {
            $crate::each_draw_samples_its_own_aspect($value);
        }

        #[test]
        fn each_draw_samples_its_own_aspect_on_a_later_unit() {
            $crate::each_draw_samples_its_own_aspect_on_a_later_unit($value);
        }

        #[test]
        fn depth_is_written_only_where_both_tests_pass() {
            $crate::depth_is_written_only_where_both_tests_pass($value);
        }

        #[test]
        fn depth_tests_and_writes_in_every_depth_format() {
            $crate::depth_tests_and_writes_in_every_depth_format($value);
        }

        #[test]
        fn each_draw_reads_its_own_set_above_the_first() {
            $crate::each_draw_reads_its_own_set_above_the_first($value);
        }

        #[test]
        fn blocks_at_one_binding_of_two_sets_are_read_apart() {
            $crate::blocks_at_one_binding_of_two_sets_are_read_apart($value);
        }

        #[test]
        fn programs_combine_and_convert_booleans_known_at_run_time() {
            $crate::programs_combine_and_convert_booleans_known_at_run_time($value);
        }

        #[test]
        fn a_region_lands_at_the_corner_it_names_in_every_kind_of_texture() {
            $crate::a_region_lands_at_the_corner_it_names_in_every_kind_of_texture($value);
        }

        #[test]
        fn every_operation_finds_what_an_srgb_view_drew() {
            $crate::every_operation_finds_what_an_srgb_view_drew($value);
        }

        #[test]
        fn a_pass_without_attachments_has_the_size_it_names() {
            $crate::a_pass_without_attachments_has_the_size_it_names($value);
        }

        #[test]
        fn a_buffer_of_every_use_is_whole_to_each_of_them() {
            $crate::a_buffer_of_every_use_is_whole_to_each_of_them($value);
        }

        #[test]
        fn stencil_copies_take_each_field_of_their_own_region() {
            $crate::stencil_copies_take_each_field_of_their_own_region($value);
        }

        #[test]
        fn generate_mips_fills_the_levels_each_call_names() {
            $crate::generate_mips_fills_the_levels_each_call_names($value);
        }

        #[test]
        fn a_write_after_each_operation_lands_after_it() {
            $crate::a_write_after_each_operation_lands_after_it($value);
        }

        #[test]
        fn a_copy_takes_none_of_the_state_of_the_draw_before() {
            $crate::a_copy_takes_none_of_the_state_of_the_draw_before($value);
        }

        #[test]
        fn a_copy_of_samples_takes_no_alpha_to_coverage_of_the_draw_before() {
            $crate::a_copy_of_samples_takes_no_alpha_to_coverage_of_the_draw_before($value);
        }

        #[test]
        fn a_draw_after_a_depth_write_takes_its_own_program() {
            $crate::a_draw_after_a_depth_write_takes_its_own_program($value);
        }

        #[test]
        fn a_draw_after_a_stencil_write_takes_its_own_program() {
            $crate::a_draw_after_a_stencil_write_takes_its_own_program($value);
        }

        #[test]
        fn a_draw_after_a_depth_read_back_takes_its_own_program() {
            $crate::a_draw_after_a_depth_read_back_takes_its_own_program($value);
        }

        #[test]
        fn a_draw_after_a_stencil_read_back_takes_its_own_program() {
            $crate::a_draw_after_a_stencil_read_back_takes_its_own_program($value);
        }

        #[test]
        fn a_draw_after_a_24_bit_depth_read_back_takes_its_own_program() {
            $crate::a_draw_after_a_24_bit_depth_read_back_takes_its_own_program($value);
        }

        $crate::tests!(@StandaloneGpu $standalone_gpu ($value) $(($standalone_gpu_value))?);
    };
}

#[cfg(test)]
mod drifting {
    use super::{Drifting, MemoryWriter};
    use wcontainers_memory_write_logs::memory_writer::MemoryWriter as _;
    use wcontainers_volatile_bytes::{VolatileBytes, VolatileBytesMut};

    /// A copy moves the bytes asked for from the source's offset to this view's; the source drifts
    /// once when read and this view once before it is written over.
    #[test]
    fn a_copy_moves_the_bytes_asked_for_and_drifts_each_once() {
        let source = Drifting::new((1..=8).collect());
        let mut into = Drifting::new(vec![0; 4]);
        into.copy_from(&mut MemoryWriter::new(), 1, &source, 6, 2);
        assert_eq!(*into.bytes.borrow(), [1, 7, 8, 1]);
        assert_eq!(*source.bytes.borrow(), (2..=9).collect::<Vec<u8>>());
        into.copy_from(&mut MemoryWriter::new(), 1, &source, 1, 2);
        assert_eq!(*into.bytes.borrow(), [2, 3, 4, 2]);
        into.copy_from(&mut MemoryWriter::new(), 0, &source, 4, 4);
        assert_eq!(*into.bytes.borrow(), [7, 8, 9, 10]);
        assert_eq!(source.len(), 8);
    }

    /// An array read gives the bytes from its offset and then drifts them; an array write drifts the
    /// bytes and then stores its own at its offset.
    #[test]
    fn array_reads_and_writes_move_the_bytes_asked_for() {
        let mut held = Drifting::new(vec![10, 20, 30, 40]);
        assert_eq!(
            held.read_array_at::<2>(&mut MemoryWriter::new(), 1),
            [20, 30]
        );
        assert_eq!(*held.bytes.borrow(), [11, 21, 31, 41]);
        held.write_array_at(&mut MemoryWriter::new(), 2, [7, 8]);
        assert_eq!(*held.bytes.borrow(), [12, 22, 7, 8]);
    }

    /// A read, a write or a copy asked past the end breaks the interface's requirement: it changes
    /// nothing, drifts nothing, and is counted; up to the end is inside.
    #[test]
    fn a_read_write_or_copy_past_the_end_changes_nothing_and_is_counted() {
        let held = Drifting::new(vec![1, 2, 3, 4]);
        let mut into = [7; 2];
        held.read_at(&mut MemoryWriter::new(), 3, &mut into);
        assert_eq!(into, [7, 7], "a read of bytes 3 and 4 of 4");
        held.read_at(&mut MemoryWriter::new(), u64::MAX, &mut into);
        assert_eq!(held.broken.get(), 2);
        assert_eq!(held.drifts.get(), 0);
        assert_eq!(*held.bytes.borrow(), [1, 2, 3, 4]);
        let mut held = Drifting::new(vec![0; 4]);
        held.write_at(&mut MemoryWriter::new(), 5, &[]);
        held.write_at(&mut MemoryWriter::new(), 3, &[9, 9]);
        assert_eq!(
            held.broken.get(),
            2,
            "a write at 5 of 4, and of bytes 3 and 4"
        );
        assert_eq!(*held.bytes.borrow(), [0; 4]);
        held.write_at(&mut MemoryWriter::new(), 4, &[]);
        held.write_at(&mut MemoryWriter::new(), 2, &[9, 9]);
        assert_eq!(held.broken.get(), 2);
        assert_eq!(*held.bytes.borrow(), [2, 2, 9, 9]);
        let source = Drifting::new(vec![5; 4]);
        held.copy_from(&mut MemoryWriter::new(), 0, &source, 3, 2);
        held.copy_from(&mut MemoryWriter::new(), 3, &source, 0, 2);
        held.copy_from(&mut MemoryWriter::new(), 0, &source, 0, usize::MAX);
        assert_eq!(
            held.broken.get(),
            5,
            "copies past the source's end, this one's, and both"
        );
        assert_eq!(source.drifts.get(), 0);
        assert_eq!(*held.bytes.borrow(), [2, 2, 9, 9]);
    }
}
