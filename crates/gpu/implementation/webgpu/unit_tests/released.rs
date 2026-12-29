//! What the back end still holds once a front destroyed what it made, and while a front changes sizes and offsets.
//!
//! Needs a GPU; `WEBGPU_API` as in unit_tests/scenes.rs.

use super::draw;
use super::writes::device;

use wcontainers_gpu::{
    Gpu, Object,
    caps::FormatUse,
    draw::{
        ColorAttachment, DrawCall, DrawRange, EmptyPass, LoadOp, PassDesc, StoreOp, VertexBinding,
    },
    error::DeviceStatus,
    format::{FORMAT_FACTS, Format},
    resource::{
        AddressMode, BindingEntry, BindingResource, BorderColor, BufferDesc, BufferRange,
        BufferUsage, CopyBufferTexture, Extent, Filter, MapIntent, Origin, QueryKind, ReadSource,
        SamplerDesc, TextureDesc, TextureDimension, TextureRegion, TextureUsage, WriteMode,
    },
    shader::{Program, ShaderModule, ShaderStage, StageSet},
    state::{StepMode, Topology, VertexFormat},
};
use wcontainers_gpu_webgpu::WebGpu;

const DRAWN: &str = "
struct O { @builtin(position) p: vec4f, @location(0) @interpolate(flat) v: vec4u }
@group(0) @binding(0) var<uniform> moved: vec4f;
@vertex fn vs(@builtin(vertex_index) i: u32, @location(0) v: vec4u) -> O {
    return O(vec4f(f32(i) * 0.5 - 0.75, 0.0, 0.0, 1.0) + moved, v);
}
@fragment fn ps(i: O) -> @location(0) vec4u { return i.v; }
";

/// How many of each kind of object the back end holds, the blocks and what it made with them.
fn held(b: &WebGpu) -> Vec<(&'static str, usize)> {
    let o = &b.objects;
    let [blends, depth_stencils, rasters, layouts] = b.blocks.held();
    let (pipelines, program_layouts) = b.caches.held();
    let (plans, shadows) = b.vertices.held();
    vec![
        ("buffers", o.buffers.len()),
        ("textures", o.textures.len()),
        ("views", o.views.len()),
        ("samplers", o.samplers.len()),
        ("shaders", o.shaders.len()),
        ("programs", o.programs.len()),
        ("blends", o.blends.len() + blends),
        ("depth-stencils", o.depth_stencils.len() + depth_stencils),
        ("rasters", o.rasters.len() + rasters),
        ("vertex layouts", o.vertex_layouts.len() + layouts),
        ("sets", o.sets.len()),
        ("query sets", o.query_sets.len()),
        ("read backs", o.readbacks.len()),
        ("pipelines", pipelines),
        ("program layouts", program_layouts),
        ("vertex plans", plans),
        ("shadows", shadows),
    ]
}

/// What a draw of two points of `DRAWN` names, and the objects it is made of.
struct Drawn {
    objects: Vec<Object<WebGpu>>,
    program: <WebGpu as Gpu>::Program,
    blend: <WebGpu as Gpu>::Blend,
    depth_stencil: <WebGpu as Gpu>::DepthStencil,
    raster: <WebGpu as Gpu>::Raster,
    layout: <WebGpu as Gpu>::VertexLayout,
    set: <WebGpu as Gpu>::BindingSet,
    vertices: <WebGpu as Gpu>::Buffer,
}

impl Drawn {
    /// `n` makes its blocks and shaders its own.
    fn new(b: &mut WebGpu, n: u32) -> Drawn {
        let text = format!("{DRAWN}// {n}");
        let [vertex, fragment] =
            [("vs", ShaderStage::Vertex), ("ps", ShaderStage::Fragment)].map(|(entry, stage)| {
                let module = ShaderModule::from_wgsl(&text, entry, stage).unwrap();
                b.create_shader(&module).unwrap()
            });
        let program = b.create_program(&Program::Render {
            vertex: &vertex,
            fragment: Some(&fragment),
        });
        let program = program.unwrap();
        let mut blend = draw::opaque();
        blend.alpha_to_coverage = false;
        let blend = b.create_blend(&blend).unwrap();
        let depth_stencil = b.create_depth_stencil(&draw::no_depth()).unwrap();
        let raster = b.create_raster(&draw::solid()).unwrap();
        let layout = b.create_vertex_layout(&draw::layout(
            &[(4, StepMode::Vertex)],
            &[(0, 0, VertexFormat::Uint8x3)],
        ));
        let layout = layout.unwrap();
        let vertices = draw::buffer(b, &[7; 2048], BufferUsage::VERTEX).unwrap();
        let uniforms = b.create_buffer(&BufferDesc {
            size: 256,
            usage: BufferUsage::UNIFORM | BufferUsage::COPY_DST,
            intent: MapIntent::Often,
        });
        let uniforms = uniforms.unwrap();
        b.write_buffer(&uniforms, 0, &[0; 16], WriteMode::Discard);
        let range = BufferRange {
            buffer: &uniforms,
            offset: 0,
            size: 16,
        };
        let set = b.create_binding_set(&[BindingEntry {
            binding: 0,
            stages: StageSet::VERTEX,
            resource: BindingResource::UniformBuffer(range),
        }]);
        let set = set.unwrap();
        Drawn {
            objects: vec![
                Object::Shader(vertex),
                Object::Shader(fragment),
                Object::Program(program.clone()),
                Object::Blend(blend.clone()),
                Object::DepthStencil(depth_stencil.clone()),
                Object::Raster(raster.clone()),
                Object::VertexLayout(layout.clone()),
                Object::Buffer(vertices.clone()),
                Object::Buffer(uniforms.clone()),
                Object::BindingSet(set.clone()),
            ],
            program,
            blend,
            depth_stencil,
            raster,
            layout,
            set,
            vertices,
        }
    }

    fn draw(&self, b: &mut WebGpu, offset: u64) {
        b.draw(&DrawCall {
            program: &self.program,
            blend: &self.blend,
            depth_stencil: &self.depth_stencil,
            raster: &self.raster,
            vertex_layout: &self.layout,
            bindings: [Some(&self.set), None, None, None],
            vertex_buffers: &[Some(VertexBinding {
                buffer: &self.vertices,
                offset,
            })],
            index: None,
            topology: Topology::PointList,
            restart: false,
            viewports: &[],
            scissors: &[],
            blend_constant: [0; 4],
            stencil_reference: [0; 2],
            immediates: &[],
            range: DrawRange::Vertices {
                first: 0,
                count: 2,
                first_instance: 0,
                instances: 1,
            },
        });
    }
}

fn cleared<'a>(view: &'a <WebGpu as Gpu>::TextureView) -> PassDesc<'a, WebGpu> {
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
        load: LoadOp::Clear([0; 4]),
        store: StoreOp::Store,
    });
    pass
}

/// Every object made, drawn with and destroyed leaves nothing of itself, nor what the back end made with it; one block
/// made twice is held until its second is destroyed.
#[test]
fn what_is_destroyed_is_held_no_more() {
    let mut b = device();
    let before = held(&b);
    for n in 0..3 {
        let drawn = Drawn::new(&mut b, n);
        let usage = TextureUsage::RENDER | TextureUsage::SAMPLE;
        let (texture, view) = draw::texture_2d(&mut b, Format::Rgba8Uint, 4, 1, usage).unwrap();
        let sampler = b.create_sampler(&SamplerDesc {
            min: Filter::Linear,
            mag: Filter::Linear,
            mip: Filter::Nearest,
            address: [AddressMode::Clamp; 3],
            lod_range: [0, 1.0f32.to_bits()],
            anisotropy: 1,
            compare: None,
            border: BorderColor::TransparentBlack,
        });
        let queries = b.create_query_set(QueryKind::OcclusionAny, 1).unwrap();
        let twice = [
            Object::Blend(b.create_blend(&draw::opaque()).unwrap()),
            Object::DepthStencil(b.create_depth_stencil(&draw::no_depth()).unwrap()),
            Object::Raster(b.create_raster(&draw::solid()).unwrap()),
        ];
        let pass = PassDesc {
            occlusion: Some(&queries),
            ..cleared(&view)
        };
        b.begin_pass(&pass);
        b.begin_query(0);
        drawn.draw(&mut b, 4);
        b.end_query();
        b.end_pass();
        let read = b.read_queries(&queries, 0, 1).unwrap();
        b.wait_read(&read);
        b.finish_read(read, &mut [0; 8]);
        for object in twice {
            b.destroy(object);
        }
        let now = held(&b);
        assert!(
            now.iter()
                .zip(&before)
                .all(|(a, z)| a.1 > z.1 || a.0 == "read backs"),
            "{now:?}"
        );
        for object in drawn.objects.into_iter().chain([
            Object::Texture(texture),
            Object::TextureView(view),
            Object::Sampler(sampler.unwrap()),
            Object::QuerySet(queries),
        ]) {
            b.destroy(object);
        }
        b.submit();
        assert_eq!(held(&b), before, "time {n}");
    }
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// The pipelines made with a program, a block or a vertex layout go with it, whichever of them is destroyed first.
#[test]
fn each_object_takes_the_pipelines_made_with_it() {
    let mut b = device();
    let (_, view) =
        draw::texture_2d(&mut b, Format::Rgba8Uint, 4, 1, TextureUsage::RENDER).unwrap();
    let before = b.caches.held().0;
    let own = |o: &Object<WebGpu>| {
        matches!(
            o,
            Object::Program(_)
                | Object::Blend(_)
                | Object::DepthStencil(_)
                | Object::Raster(_)
                | Object::VertexLayout(_)
        )
    };
    for n in 0..5 {
        let mut drawn = Drawn::new(&mut b, n);
        b.begin_pass(&cleared(&view));
        drawn.draw(&mut b, 4);
        b.end_pass();
        b.submit();
        assert!(b.caches.held().0 > before, "{n}");
        let first = drawn.objects.iter().enumerate().filter(|(_, o)| own(o));
        let (at, _) = first.collect::<Vec<_>>()[n as usize];
        let first = drawn.objects.remove(at);
        b.destroy(first);
        assert_eq!(b.caches.held().0, before, "object {at}");
        for object in drawn.objects {
            b.destroy(object);
        }
    }
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// Passes without attachments, targets of a packed format and converted vertex streams of ever other sizes and offsets
/// each hold no more textures or shadows than their table keeps, and draw as before.
#[test]
pub(super) fn ever_other_sizes_and_offsets_hold_a_few() {
    let mut b = device();
    let most = crate::draw::MOST_SIZES;
    for n in 0..3 * most {
        // Two sizes of each width, and each size twice, the second time from the table.
        let (width, height) = (1 + n as u32 / 2, 1 + n as u32 % 2);
        for _ in 0..2 {
            b.begin_pass(&PassDesc {
                colors: Default::default(),
                depth: None,
                empty: Some(EmptyPass {
                    width,
                    height,
                    samples: 1,
                }),
                occlusion: None,
            });
            b.end_pass();
            assert_eq!(b.caches.own_targets_held(), 1 + n % most, "empty pass {n}");
            let packed = Format::B5g6r5Unorm;
            let target = draw::texture_2d(&mut b, packed, width, height, TextureUsage::RENDER);
            b.begin_pass(&cleared(&target.unwrap().1));
            b.end_pass();
            assert_eq!(
                b.fills.quantise_copies_held(),
                1 + n % most,
                "packed target {n}"
            );
        }
    }
    let drawn = Drawn::new(&mut b, 0);
    let (_, view) =
        draw::texture_2d(&mut b, Format::Rgba8Uint, 4, 1, TextureUsage::RENDER).unwrap();
    let most = crate::vertex::MOST_SHADOWS;
    b.begin_pass(&cleared(&view));
    for n in 0..most + 10 {
        drawn.draw(&mut b, 4 * n as u64);
        assert_eq!(b.vertices.held().1, 1 + n % most, "offset {n}");
    }
    // One kept is drawn from again.
    drawn.draw(&mut b, 4 * most as u64);
    assert_eq!(b.vertices.held().1, 10);
    b.end_pass();
    b.submit();
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// Every write, copy and read of a texture gives back the textures and buffers it goes through, on each route a format's
/// copies take: as they are, through depth and stencil draws, through texels converted for the device, into and out of
/// integers of the same bits, and through pairs of pixels.
#[test]
fn copies_and_reads_hold_nothing_they_went_through() {
    let mut b = device();
    let whole = Extent {
        width: 4,
        height: 4,
        depth_or_layers: 1,
    };
    let half = Extent { width: 2, ..whole };
    let rows = b.create_buffer(&BufferDesc {
        size: 4096,
        usage: BufferUsage::COPY_SRC | BufferUsage::COPY_DST,
        intent: MapIntent::Rarely,
    });
    let rows = rows.unwrap();
    for (format, stencil) in [
        (Format::Rgba8Unorm, false),
        (Format::Bgra4Unorm, false),
        (Format::B5g6r5Unorm, false),
        (Format::Rgbg8Unorm, false),
        (Format::Bc1RgbaUnorm, false),
        (Format::Rgb32Float, false),
        (Format::Depth16Unorm, false),
        (Format::Depth24Plus, false),
        (Format::Depth32Float, false),
        (Format::Depth24PlusStencil8, false),
        (Format::Depth24PlusStencil8, true),
        (Format::Stencil8, true),
    ] {
        if !b.caps().formats.uses[format as usize].contains(FormatUse::COPY_OUT) {
            continue;
        }
        let what = format!("{format:?}, stencil {stencil}");
        let (bw, bh, size) = FORMAT_FACTS[format as usize].block;
        let size = if stencil { 1 } else { size };
        let desc = TextureDesc {
            dimension: TextureDimension::D2,
            format,
            width: 4,
            height: 4,
            depth_or_layers: 1,
            mip_levels: 1,
            samples: 1,
            usage: TextureUsage::COPY_SRC | TextureUsage::COPY_DST | TextureUsage::SAMPLE,
            cube: false,
            reinterpret: false,
        };
        let [from, to] = [(); 2].map(|()| b.create_texture(&desc).unwrap());
        // A 16-bit packed format is held converted; the integers of its bits are not.
        let bits = matches!(format, Format::Bgra4Unorm | Format::B5g6r5Unorm).then(|| {
            let bits = TextureDesc {
                format: Format::R16Uint,
                ..desc
            };
            b.create_texture(&bits).unwrap()
        });
        fn at(
            texture: &<WebGpu as Gpu>::Texture,
            x: u32,
            stencil: bool,
        ) -> TextureRegion<'_, WebGpu> {
            TextureRegion {
                texture,
                mip: 0,
                layer: 0,
                origin: Origin { x, y: 0, z: 0 },
                stencil,
            }
        }
        let bytes = vec![0; (4 / bw * (4 / bh) * size) as usize];
        let packed = CopyBufferTexture {
            buffer: &rows,
            offset: 0,
            row_pitch: 256,
            rows_per_layer: 4 / bh,
        };
        // The first round makes what the back end keeps for the next ones.
        let mut kept = None;
        for round in 0..3 {
            b.write_texture(
                &at(&from, 0, stencil),
                whole,
                &bytes,
                4 / bw * size,
                4 / bh,
                WriteMode::Ordered,
            );
            b.copy_texture(&at(&from, 0, stencil), &at(&to, 0, stencil), whole);
            if bw < 4 {
                b.copy_texture(&at(&to, 0, stencil), &at(&to, 2, stencil), half);
            }
            if let Some(bits) = &bits {
                b.copy_texture(&at(&from, 0, stencil), &at(bits, 0, stencil), whole);
                b.copy_texture(&at(bits, 0, stencil), &at(&to, 0, stencil), whole);
            }
            b.copy_texture_to_buffer(&at(&from, 0, stencil), &packed, whole);
            if !stencil && !matches!(format, Format::Depth32Float) {
                b.copy_buffer_to_texture(&packed, &at(&to, 0, stencil), whole);
            }
            let mut got = vec![0; bytes.len()];
            let source = ReadSource::Texture {
                region: at(&to, 0, stencil),
                extent: whole,
            };
            b.read_back_now(&source, &mut got).unwrap();
            b.submit();
            assert_eq!(b.status(), DeviceStatus::Ok, "{what}");
            let now = held(&b);
            assert_eq!(
                kept.get_or_insert(now.clone()),
                &now,
                "{what}, round {round}"
            );
        }
        for t in [from, to].into_iter().chain(bits) {
            b.destroy(Object::Texture(t));
        }
    }
}
