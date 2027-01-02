//! What holds for one of a thing holds for each of several (blocks of a set, sets and streams of a draw, targets of a pass,
//! channels of a clear, words of depth, queries over pages), wherever among the others it is.
//!
//! Needs a GPU; `WEBGPU_API` as in unit_tests/scenes.rs.

use super::draw;
use super::writes::{buffer, device, finish, read_buffer_back};

use core::array::from_fn;
use vstd::prelude::Ghost;
use wcontainers_gpu::{
    Gpu, HeldBytes, MAX_BINDING_SETS, MAX_COLOR_TARGETS, PrepareDesc,
    caps::FormatUse,
    draw::{
        ColorAttachment, DispatchCall, DispatchGroups, DrawCall, DrawRange, IndexBinding, LoadOp,
        PassDesc, StoreOp, VertexBinding,
    },
    error::{DeviceStatus, GpuError, LossReason},
    format::Format,
    resource::{
        AddressMode, BindingEntry, BindingResource, BorderColor, BufferRange, BufferUsage, Extent,
        Filter, MapIntent, Origin, QueryKind, ReadSource, SamplerDesc, TextureRegion, TextureUsage,
        WriteMode,
    },
    shader::{Program, ShaderStage, StageSet},
    state::{
        BlendComponent, BlendFactor, BlendOp, IndexFormat, StepMode, TargetLayout, Topology,
        VertexAttribute, VertexFormat,
    },
};
use wcontainers_gpu_webgpu::WebGpu;
use wcontainers_memory_write_logs::memory_writer::MemoryWriter as _;
use wcontainers_memory_write_logs_atomic_invariant::MemoryWriter;
use wcontainers_volatile_bytes_exclusive_slice::ExclusiveSlice;

pub(super) type Buffer = <WebGpu as Gpu>::Buffer;
pub(super) type Texture = <WebGpu as Gpu>::Texture;
pub(super) type TextureView = <WebGpu as Gpu>::TextureView;
pub(super) type BindingSet = <WebGpu as Gpu>::BindingSet;

/// The side of every target here.
pub(super) const SIDE: u32 = 4;
pub(super) const COVER: &str = "
@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
    return vec4f(f32(i % 2) * 4.0 - 1.0, f32(i / 2) * 4.0 - 1.0, 0.5, 1.0);
}
";
const TARGET: TextureUsage = TextureUsage::RENDER
    .union(TextureUsage::COPY_SRC)
    .union(TextureUsage::COPY_DST)
    .union(TextureUsage::SAMPLE);

/// The blocks of a draw that tests nothing and blends nothing, its layout and its program.
pub(super) struct Kit {
    pub(super) program: <WebGpu as Gpu>::Program,
    pub(super) blend: <WebGpu as Gpu>::Blend,
    pub(super) depth_stencil: <WebGpu as Gpu>::DepthStencil,
    pub(super) raster: <WebGpu as Gpu>::Raster,
    pub(super) layout: <WebGpu as Gpu>::VertexLayout,
}

pub(super) fn kit(b: &mut WebGpu, source: &str) -> Kit {
    Kit {
        program: draw::program(b, source).unwrap(),
        blend: b.create_blend(&draw::opaque()).unwrap(),
        depth_stencil: b.create_depth_stencil(&draw::no_depth()).unwrap(),
        raster: b.create_raster(&draw::solid()).unwrap(),
        layout: b.create_vertex_layout(&draw::layout(&[], &[])).unwrap(),
    }
}

/// One triangle by a kit's program.
pub(super) fn triangle(k: &Kit) -> DrawCall<'_, WebGpu> {
    DrawCall {
        program: &k.program,
        blend: &k.blend,
        depth_stencil: &k.depth_stencil,
        raster: &k.raster,
        vertex_layout: &k.layout,
        bindings: [None; MAX_BINDING_SETS],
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
            count: 3,
            first_instance: 0,
            instances: 1,
        },
    }
}

/// A pass into `views`, each in the slot it is given with, cleared to nothing.
pub(super) fn pass<'a>(
    views: impl IntoIterator<Item = (usize, &'a TextureView)>,
) -> PassDesc<'a, WebGpu> {
    let mut pass = PassDesc {
        colors: Default::default(),
        depth: None,
        empty: None,
        occlusion: None,
    };
    for (slot, view) in views {
        pass.colors[slot] = Some(ColorAttachment {
            view,
            depth_slice: 0,
            resolve: None,
            load: LoadOp::Clear([0; 4]),
            store: StoreOp::Store,
        });
    }
    pass
}

pub(super) fn target(b: &mut WebGpu, format: Format) -> (Texture, TextureView) {
    draw::texture_2d(b, format, SIDE, SIDE, TARGET).unwrap()
}

pub(super) fn region(texture: &Texture) -> TextureRegion<'_, WebGpu> {
    TextureRegion {
        texture,
        mip: 0,
        layer: 0,
        origin: Origin::default(),
        stencil: false,
    }
}

pub(super) fn extent(width: u32, height: u32) -> Extent {
    Extent {
        width,
        height,
        depth_or_layers: 1,
    }
}

/// Every byte of a target of `texel` bytes a texel.
pub(super) fn texels(b: &mut WebGpu, texture: &Texture, texel: usize) -> Vec<u8> {
    let read = b
        .read_back(&ReadSource::Texture {
            region: region(texture),
            extent: extent(SIDE, SIDE),
        })
        .unwrap();
    b.submit();
    finish(b, read, texel * (SIDE * SIDE) as usize)
}

/// The set of `entries`, seen by both stages.
pub(super) fn set<'a>(
    b: &mut WebGpu,
    entries: impl IntoIterator<Item = (u32, BindingResource<'a, WebGpu>)>,
) -> Result<BindingSet, GpuError> {
    let entries: Vec<_> = entries
        .into_iter()
        .map(|(binding, resource)| BindingEntry {
            binding,
            stages: StageSet::VERTEX | StageSet::FRAGMENT,
            resource,
        })
        .collect();
    b.create_binding_set(&entries)
}

pub(super) fn uniform(buffer: &Buffer, offset: u64) -> BindingResource<'_, WebGpu> {
    BindingResource::UniformBuffer(BufferRange {
        buffer,
        offset,
        size: 16,
    })
}

/// A buffer of blocks 256 bytes apart, each of four floats, all `values[n]`.
pub(super) fn blocks_of(b: &mut WebGpu, values: &[f32]) -> Buffer {
    let size = 256 * values.len() as u64;
    let buffer = buffer(b, size, BufferUsage::UNIFORM, MapIntent::Rarely);
    for (n, v) in values.iter().enumerate() {
        let bytes: Vec<u8> = [*v; 4].iter().flat_map(|f| f.to_le_bytes()).collect();
        b.write_buffer(&buffer, 256 * n as u64, &bytes, WriteMode::Ordered);
    }
    buffer
}

/// Three blocks of one buffer, each at an offset of its own, are read apart by both stages, whatever the order the set
/// names them in; and no two entries of a set are at one binding.
#[test]
fn each_block_of_a_set_is_read_at_its_own_offset() {
    let source = "
@group(0) @binding(0) var<uniform> a: vec4f;
@group(0) @binding(1) var<uniform> b: vec4f;
@group(0) @binding(2) var<uniform> c: vec4f;
@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
    // 1.0 where each is its own.
    let one = (a.x * 5.0 + b.x * 2.5 + c.x / 0.6) / 3.0;
    return vec4f(f32(i % 2) * 4.0 - one, f32(i / 2) * 4.0 - one, 0.5, one);
}
@fragment fn ps() -> @location(0) vec4f { return vec4f(a.x, b.x, c.x, 1.0); }";
    let mut b = device();
    let k = kit(&mut b, source);
    let buffer = blocks_of(&mut b, &[0.6, 0.4, 0.2]);
    for order in [[0, 1, 2], [2, 0, 1], [1, 2, 0]] {
        let (t, view) = target(&mut b, Format::Rgba8Unorm);
        let entries = order.map(|n| (n, uniform(&buffer, 256 * u64::from(2 - n))));
        let set = set(&mut b, entries).unwrap();
        b.begin_pass(&pass([(0, &view)]));
        b.draw(&DrawCall {
            bindings: [Some(&set), None, None, None],
            ..triangle(&k)
        });
        b.end_pass();
        assert_eq!(
            texels(&mut b, &t, 4),
            [51, 102, 153, 255].repeat(16),
            "{order:?}"
        );
    }
    for j in 0..4u32 {
        for i in 0..j {
            let entries = (0..4).map(|n| (if n == j { i } else { n }, uniform(&buffer, 0)));
            let twice = GpuError::Invalid("two entries at one binding");
            assert_eq!(set(&mut b, entries).err(), Some(twice), "{i} {j}");
        }
    }
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// Sets over ranges of one buffer that differ in where they start alone, or in how long they are alone, all made before any is
/// used, each give their program their own.
#[test]
pub(super) fn each_range_of_a_buffer_is_a_set_of_its_own() {
    let mut b = device();
    let source = "
@group(0) @binding(160) var<storage, read> range: array<u32>;
@group(0) @binding(161) var<storage, read_write> told: array<u32>;
@compute @workgroup_size(1) fn go() { told[0] = range[0]; told[1] = arrayLength(&range); }";
    let shader = draw::shader(&mut b, source, "go", ShaderStage::Compute).unwrap();
    let program = b.create_program(&Program::Compute(&shader)).unwrap();
    let words: Vec<u8> = (0..256u32).flat_map(u32::to_le_bytes).collect();
    let held = draw::buffer(&mut b, &words, BufferUsage::STORAGE).unwrap();
    let told = draw::buffer(&mut b, &[0; 8], BufferUsage::STORAGE).unwrap();
    let range = |buffer, offset, size, writable| BindingResource::StorageBuffer {
        range: BufferRange {
            buffer,
            offset,
            size,
        },
        writable,
    };
    let ranges = [(256, 16), (512, 16), (512, 32), (256, 32), (0, 1024)];
    let sets = ranges.map(|(offset, size)| {
        let entry = |binding, resource| BindingEntry {
            binding,
            stages: StageSet::COMPUTE,
            resource,
        };
        let entries = [
            entry(160, range(&held, offset, size, false)),
            entry(161, range(&told, 0, 8, true)),
        ];
        b.create_binding_set(&entries).unwrap()
    });
    for ((offset, size), set) in ranges.into_iter().zip(&sets) {
        let mut bindings = [None; MAX_BINDING_SETS];
        bindings[0] = Some(set);
        b.dispatch(&DispatchCall {
            program: &program,
            bindings,
            immediates: &[],
            groups: DispatchGroups::Direct([1; 3]),
        })
        .unwrap();
        let want = [offset / 4, size / 4].map(|n| (n as u32).to_le_bytes());
        let mut got = [0; 8];
        let source = ReadSource::Buffer {
            buffer: &told,
            offset: 0,
            size: 8,
        };
        b.read_back_now(&source, &mut got).unwrap();
        assert_eq!(got[..], want.concat(), "{size} from {offset}");
    }
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// Each group index and each stream slot holds what it was given last, by itself: one set at two indices, two sets that
/// change places, one buffer in two slots, and two buffers that change places.
#[test]
fn each_group_and_slot_holds_its_own() {
    let source = "
@group(0) @binding(0) var<uniform> a: vec4f;
@group(1) @binding(0) var<uniform> b: vec4f;
struct Out { @builtin(position) p: vec4f, @location(0) @interpolate(flat) v: vec2f }
@vertex fn vs(@builtin(vertex_index) i: u32, @location(0) s: f32, @location(1) t: f32) -> Out {
    return Out(vec4f(f32(i % 2) * 4.0 - 1.0, f32(i / 2) * 4.0 - 1.0, 0.5, 1.0), vec2f(s, t));
}
@fragment fn ps(i: Out) -> @location(0) vec4f { return vec4f(a.x, b.x, i.v); }";
    let mut b = device();
    let mut k = kit(&mut b, source);
    let streams = [(4, StepMode::Vertex); 2];
    let attributes = [
        (0, 0, VertexFormat::Float32x1),
        (1, 0, VertexFormat::Float32x1),
    ];
    k.layout = b
        .create_vertex_layout(&draw::layout(&streams, &attributes))
        .unwrap();
    let blocks = blocks_of(&mut b, &[0.2, 0.4]);
    let sets = [0, 256].map(|at| set(&mut b, [(0, uniform(&blocks, at))]).unwrap());
    let held = [0.6f32, 0.8].map(|v| {
        let bytes = v.to_le_bytes().repeat(3);
        draw::buffer(&mut b, &bytes, BufferUsage::VERTEX).unwrap()
    });
    // Every pair of sets with every pair of buffers, each after each other in one pass.
    let kinds: Vec<[usize; 4]> = (0..16).map(|n| from_fn(|i| n >> i & 1)).collect();
    for before in &kinds {
        for now in &kinds {
            let (t, view) = target(&mut b, Format::Rgba8Unorm);
            b.begin_pass(&pass([(0, &view)]));
            for of in [before, now] {
                let bound = [2, 3].map(|i| {
                    Some(VertexBinding {
                        buffer: &held[of[i]],
                        offset: 0,
                    })
                });
                b.draw(&DrawCall {
                    bindings: [Some(&sets[of[0]]), Some(&sets[of[1]]), None, None],
                    vertex_buffers: &bound,
                    ..triangle(&k)
                });
            }
            b.end_pass();
            let want = [
                [51, 102][now[0]],
                [51, 102][now[1]],
                [153, 204][now[2]],
                [153, 204][now[3]],
            ];
            assert_eq!(texels(&mut b, &t, 4), want.repeat(16), "{before:?} {now:?}");
        }
    }
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// A clear value is one a clear would change where any channel the format has is a denormal or not a number.
#[test]
fn a_clear_changes_the_bits_of_any_channel() {
    use crate::draw::float_bits_changed;
    let formats = [
        (Format::R32Float, 1),
        (Format::Rg32Float, 2),
        (Format::Rgba32Float, 4),
        (Format::Rgba16Float, 0),
        (Format::Rgba32Uint, 0),
    ];
    for (format, channels) in formats {
        for special in [1, f32::NAN.to_bits(), 0x7f80_0001] {
            for at in 0..5 {
                let bits = from_fn(|c| if c == at { special } else { 1.5f32.to_bits() });
                assert_eq!(
                    float_bits_changed(format, bits),
                    at < channels,
                    "{format:?} {at}"
                );
            }
        }
    }
}

/// A program without a fragment stage is drawn into a pass of a colour target in any slot, which keeps its clear; and a
/// combination prepared for such targets builds nothing when drawn.
#[test]
fn a_target_in_any_slot_is_prepared_and_drawn_into() {
    let mut b = device();
    let vs = draw::shader(&mut b, COVER, "vs", ShaderStage::Vertex).unwrap();
    for slots in [&[0][..], &[1], &[2], &[7], &[0, 2], &[1, 3]] {
        let source = format!("{COVER}@fragment fn ps() {{}}");
        let mut k = kit(&mut b, &source);
        k.program = b
            .create_program(&Program::Render {
                vertex: &vs,
                fragment: None,
            })
            .unwrap();
        let targets: Vec<_> = slots
            .iter()
            .map(|_| target(&mut b, Format::Rgba8Unorm))
            .collect();
        let mut colors = [None; MAX_COLOR_TARGETS];
        for &slot in slots {
            colors[slot] = Some(Format::Rgba8Unorm);
        }
        b.prepare(&PrepareDesc {
            program: &k.program,
            blend: &k.blend,
            depth_stencil: &k.depth_stencil,
            raster: &k.raster,
            vertex_layout: &k.layout,
            targets: TargetLayout {
                colors,
                depth_stencil: None,
                samples: 1,
            },
            topology: Topology::TriangleList,
            layouts: Default::default(),
        });
        let before = b.counters().pipelines;
        let views = slots.iter().copied().zip(targets.iter().map(|t| &t.1));
        let mut desc = pass(views);
        for c in desc.colors.iter_mut().flatten() {
            c.load = LoadOp::Clear([0.2f32, 0.4, 0.6, 0.8].map(f32::to_bits));
        }
        b.begin_pass(&desc);
        b.draw(&triangle(&k));
        b.end_pass();
        assert_eq!(b.counters().pipelines, before, "{slots:?}");
        for (t, _) in &targets {
            assert_eq!(
                texels(&mut b, t, 4),
                [51, 102, 153, 204].repeat(16),
                "{slots:?}"
            );
        }
        assert_eq!(b.status(), DeviceStatus::Ok, "{slots:?}");
    }
}

/// Two packed targets of one pass are each rounded to their own bits between the primitives blended into them: three
/// primitives that add 0.7 of a step to each channel leave three steps in each, in either order of the two.
#[test]
fn each_packed_target_of_a_pass_is_rounded_between_blends() {
    let source = format!(
        "{COVER}
struct Out {{ @location(0) a: vec4f, @location(1) b: vec4f }}
@fragment fn ps() -> Out {{
    let step = vec4f(0.7 / 31.0, 0.0, 0.7 / 31.0, 1.0);
    return Out(step, step);
}}"
    );
    for formats in [
        [Format::B5g6r5Unorm, Format::Bgr5a1Unorm],
        [Format::Bgr5a1Unorm, Format::B5g6r5Unorm],
    ] {
        let mut b = device();
        let mut k = kit(&mut b, &source);
        let mut desc = draw::opaque();
        let add = BlendComponent {
            src: BlendFactor::One,
            dst: BlendFactor::One,
            op: BlendOp::Add,
        };
        desc.targets[0].blend = Some((add, add));
        k.blend = b.create_blend(&desc).unwrap();
        let targets = formats.map(|f| target(&mut b, f));
        b.begin_pass(&pass(targets.iter().map(|t| &t.1).enumerate()));
        b.draw(&DrawCall {
            range: DrawRange::Vertices {
                first: 0,
                count: 3,
                first_instance: 0,
                instances: 3,
            },
            ..triangle(&k)
        });
        b.end_pass();
        for (format, (t, _)) in formats.iter().zip(&targets) {
            // Red above blue, five bits each, three steps in both.
            let word: u16 = match format {
                Format::B5g6r5Unorm => 3 << 11 | 3,
                _ => 1 << 15 | 3 << 10 | 3,
            };
            assert_eq!(
                texels(&mut b, t, 2),
                word.to_le_bytes().repeat(16),
                "{format:?}"
            );
        }
        assert_eq!(b.status(), DeviceStatus::Ok);
    }
}

/// Targets of whole numbers and of signed ones take what is drawn whatever their blend, as every API has them do, beside one of colours
/// that is added to, wherever each is among the three.
#[test]
fn a_blend_leaves_whole_and_signed_numbers_alone() {
    let kinds = [
        (Format::Rgba8Uint, "vec4u(5u, 6u, 7u, 8u)", [5, 6, 7, 8]),
        (Format::Rgba8Sint, "vec4i(-5, 6, -7, 8)", [251, 6, 249, 8]),
        (
            Format::Rgba8Unorm,
            "vec4f(0.2, 0.4, 0.2, 0.4)",
            [102, 204, 102, 204],
        ),
    ];
    for first in 0..kinds.len() {
        let mut kinds = kinds;
        kinds.rotate_left(first);
        let mut b = device();
        let ty = |given: &str| given[..5].to_owned();
        let [x, y, z] = kinds.map(|(_, given, _)| given);
        let source = format!(
            "{COVER}
struct Out {{ @location(0) a: {}, @location(1) b: {}, @location(2) c: {} }}
@fragment fn ps() -> Out {{ return Out({x}, {y}, {z}); }}",
            ty(x),
            ty(y),
            ty(z)
        );
        let mut k = kit(&mut b, &source);
        let mut desc = draw::opaque();
        let add = BlendComponent {
            src: BlendFactor::One,
            dst: BlendFactor::One,
            op: BlendOp::Add,
        };
        desc.targets[0].blend = Some((add, add));
        k.blend = b.create_blend(&desc).unwrap();
        let targets = kinds.map(|(format, ..)| target(&mut b, format));
        b.begin_pass(&pass(targets.iter().map(|t| &t.1).enumerate()));
        b.draw(&triangle(&k));
        b.draw(&triangle(&k));
        b.end_pass();
        for ((format, _, want), (texture, _)) in kinds.iter().zip(&targets) {
            let got = texels(&mut b, texture, 4);
            assert_eq!(got, want.repeat(16), "{format:?}, {first} first");
        }
        assert_eq!(b.status(), DeviceStatus::Ok);
    }
}

/// Alpha to coverage changes nothing in a pass of one sample, as OpenGL has it and as WebGPU, which takes it only for more samples,
/// requires: a fragment of alpha nought is drawn whole there, as one of alpha one is.
#[test]
fn alpha_to_coverage_changes_nothing_in_a_pass_of_one_sample() {
    for (alpha, want) in [("0.0", [51, 102, 153, 0]), ("1.0", [51, 102, 153, 255])] {
        let mut b = device();
        let source = format!(
            "{COVER}
@fragment fn ps() -> @location(0) vec4f {{ return vec4f(0.2, 0.4, 0.6, {alpha}); }}"
        );
        let mut k = kit(&mut b, &source);
        let mut desc = draw::opaque();
        desc.alpha_to_coverage = true;
        k.blend = b.create_blend(&desc).unwrap();
        let (texture, view) = target(&mut b, Format::Rgba8Unorm);
        b.begin_pass(&pass([(0, &view)]));
        b.draw(&triangle(&k));
        b.end_pass();
        assert_eq!(
            texels(&mut b, &texture, 4),
            want.repeat(16),
            "alpha {alpha}"
        );
        assert_eq!(b.status(), DeviceStatus::Ok);
    }
}

/// Each word of 24-bit depth that the device samples as another's float is told apart, wherever it is among them.
#[test]
fn each_colliding_word_of_depth_is_told_apart() {
    let words = [0x12_3456u32, 0xff_fffe, 0xff_ffff, 0x00_0001];
    let bytes: Vec<u8> = (0..16).flat_map(|n| words[n % 4].to_le_bytes()).collect();
    let mut b = device();
    let collides = b.depth24_colliding.clone();
    let t = target(&mut b, Format::Depth24Plus).0;
    b.write_texture(
        &region(&t),
        extent(SIDE, SIDE),
        &bytes,
        16,
        SIDE,
        WriteMode::Ordered,
    );
    for at in 0..3 {
        // The device's own words among two it samples as themselves.
        let mut several = vec![0x12_3456, 0x65_4321];
        several.splice(at..at, collides.iter().copied());
        b.depth24_colliding = several.clone();
        let held = texels(&mut b, &t, 4);
        assert!(held == bytes, "{several:x?}: {held:x?}");
    }
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// A sampler takes no filter where any of the textures it samples cannot be filtered, whichever it is.
#[test]
fn a_sampler_filters_only_where_every_texture_it_samples_does() {
    let mut b = device();
    // As a device without `float32-filterable` has it.
    b.caps.formats.uses[Format::Rgba32Float as usize].remove(FormatUse::FILTER);
    for at in 0..4 {
        let source = format!(
            "{COVER}
@group(0) @binding(16) var s: sampler;
@group(0) @binding(32) var a: texture_2d<f32>;
@group(0) @binding(33) var b: texture_2d<f32>;
@group(0) @binding(34) var c: texture_2d<f32>;
@fragment fn ps() -> @location(0) vec4f {{
    let at = vec2f(0.5);
    return vec4f(textureSampleLevel(a, s, at, 0.0).x, textureSampleLevel(b, s, at, 0.0).x,
        textureSampleLevel(c, s, at, 0.0).x, 1.0);
}}"
        );
        let k = kit(&mut b, &source);
        let held: [(Texture, TextureView); 3] = from_fn(|n| {
            let format = if n == at {
                Format::Rgba32Float
            } else {
                Format::Rgba8Unorm
            };
            target(&mut b, format)
        });
        for (n, (t, _)) in held.iter().enumerate() {
            let value = (n + 1) as u8 * 51;
            let (bytes, pitch) = match n == at {
                true => ((f32::from(value) / 255.0).to_le_bytes().repeat(64), 64),
                false => (vec![value; 64], 16),
            };
            b.write_texture(
                &region(t),
                extent(SIDE, SIDE),
                &bytes,
                pitch,
                SIDE,
                WriteMode::Ordered,
            );
        }
        let sampler = b
            .create_sampler(&SamplerDesc {
                min: Filter::Nearest,
                mag: Filter::Nearest,
                mip: Filter::Nearest,
                address: [AddressMode::Clamp; 3],
                lod_range: [0, 0],
                anisotropy: 1,
                compare: None,
                border: BorderColor::TransparentBlack,
            })
            .unwrap();
        let textures = held
            .iter()
            .zip(32..)
            .map(|((_, v), n)| (n, BindingResource::Texture(v)));
        let entries = textures.chain([(16, BindingResource::Sampler(&sampler))]);
        let set = set(&mut b, entries).unwrap();
        let (t, view) = target(&mut b, Format::Rgba8Unorm);
        b.begin_pass(&pass([(0, &view)]));
        b.draw(&DrawCall {
            bindings: [Some(&set), None, None, None],
            ..triangle(&k)
        });
        b.end_pass();
        assert_eq!(
            texels(&mut b, &t, 4),
            [51, 102, 153, 255].repeat(16),
            "{at}"
        );
        assert_eq!(b.status(), DeviceStatus::Ok, "{at}");
    }
}

/// Rows of texels another party holds land whole at any length: one byte, and one past the 4 KiB moved at a time.
#[test]
fn rows_of_held_texels_land_to_their_last_byte() {
    let mut b = device();
    for width in [1, 2, 4095, 4096, 4097] {
        let usage = TextureUsage::COPY_SRC | TextureUsage::COPY_DST;
        let (t, _) = draw::texture_2d(&mut b, Format::R8Uint, width, 2, usage).unwrap();
        let pitch = width.next_multiple_of(8);
        let mut bytes = vec![0xee; 2 * pitch as usize];
        let mut want = Vec::new();
        for row in 0..2 {
            for x in 0..width {
                let v = ((row * 7 + x) % 233 + 1) as u8;
                bytes[(row * pitch + x) as usize] = v;
                want.push(v);
            }
        }
        let mut memory_writer = MemoryWriter::new();
        let guest = ExclusiveSlice::new(&mut bytes[..], Ghost::assume_new(), &mut memory_writer);
        b.write_texture_from(
            &region(&t),
            extent(width, 2),
            HeldBytes {
                bytes: &guest,
                memory_writer: &mut memory_writer,
            },
            pitch,
            2,
            WriteMode::Ordered,
        );
        let read = b
            .read_back(&ReadSource::Texture {
                region: region(&t),
                extent: extent(width, 2),
            })
            .unwrap();
        b.submit();
        let got = finish(&mut b, read, want.len());
        assert!(got == want, "{width} texels a row");
    }
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// A write that throws away what a target of the open pass held keeps the pass's own storage, whichever target it is: what
/// is drawn after the write lands over what was written.
#[test]
fn a_target_of_the_open_pass_keeps_its_storage_whichever_it_is() {
    let source = "
struct Out { @location(0) a: vec4f, @location(1) b: vec4f, @location(2) c: vec4f }
@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
    // The left half of the target.
    return vec4f(f32(i % 2) - 1.0, f32(i / 2) * 32.0 - 1.0, 0.5, 1.0);
}
@fragment fn ps() -> Out { let v = vec4f(1.0); return Out(v, v, v); }";
    let mut b = device();
    let k = kit(&mut b, source);
    for at in 0..3 {
        let targets: [(Texture, TextureView); 3] = from_fn(|_| target(&mut b, Format::Rgba8Unorm));
        b.begin_pass(&pass(targets.iter().map(|t| &t.1).enumerate()));
        b.draw(&triangle(&k));
        let renamed = b.counters().texture_renames;
        b.write_texture(
            &region(&targets[at].0),
            extent(SIDE, SIDE),
            &[7; 64],
            16,
            SIDE,
            WriteMode::Discard,
        );
        assert_eq!(b.counters().texture_renames, renamed, "{at}");
        b.draw(&triangle(&k));
        b.end_pass();
        for (n, (t, _)) in targets.iter().enumerate() {
            let right = if n == at { 7 } else { 0 };
            let row = [[255; 8], [right; 8]].concat();
            assert_eq!(
                texels(&mut b, t, 4),
                row.repeat(4),
                "target {n}, {at} written"
            );
        }
    }
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// A clear writes its whole pattern where any one byte of it is not zero.
#[test]
fn a_pattern_with_any_byte_set_is_written() {
    let mut b = device();
    for length in [1, 2, 4, 8, 16] {
        for at in 0..length {
            let mut pattern = vec![0; length];
            pattern[at] = 0x5a;
            let held = buffer(&mut b, 32, BufferUsage::empty(), MapIntent::Rarely);
            b.write_buffer(&held, 0, &[0xff; 32], WriteMode::Ordered);
            b.clear_buffer(&held, 0, 32, &pattern);
            let read = read_buffer_back(&mut b, &held, 32);
            b.submit();
            let got = finish(&mut b, read, 32);
            assert_eq!(got, pattern.repeat(32 / length), "{pattern:?}");
        }
    }
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// Queries on both sides of a page's end resolve into their own places of a buffer, and into no other.
#[test]
fn queries_of_two_pages_resolve_into_one_range() {
    let mut b = device();
    let k = kit(
        &mut b,
        &format!("{COVER}@fragment fn ps() -> @location(0) vec4f {{ return vec4f(1.0); }}"),
    );
    let (_t, view) = target(&mut b, Format::Rgba8Unorm);
    let set = b.create_query_set(QueryKind::OcclusionAny, 4100).unwrap();
    let mut desc = pass([(0, &view)]);
    desc.occlusion = Some(&set);
    b.begin_pass(&desc);
    for n in 4093..4099 {
        b.begin_query(n);
        if n % 2 == 1 {
            b.draw(&triangle(&k));
        }
        b.end_query();
    }
    b.end_pass();
    let into = buffer(&mut b, 64, BufferUsage::empty(), MapIntent::Rarely);
    b.write_buffer(&into, 0, &[0xee; 64], WriteMode::Ordered);
    b.resolve_queries(&set, 4093, 6, &into, 8).unwrap();
    let read = read_buffer_back(&mut b, &into, 64);
    b.submit();
    let got = finish(&mut b, read, 64);
    let kinds: Vec<Option<bool>> = got
        .as_chunks::<8>()
        .0
        .iter()
        .map(|w| (*w != [0xee; 8]).then_some(*w != [0; 8]))
        .collect();
    let drew = |n: u32| Some(n % 2 == 1);
    let want = [
        None,
        drew(4093),
        drew(4094),
        drew(4095),
        drew(4096),
        drew(4097),
        drew(4098),
        None,
    ];
    assert_eq!(kinds, want);
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// A page of spare query slots holds WebGPU's largest set of them, each once.
#[test]
fn a_page_of_spare_slots_gives_each_once() {
    let mut b = device();
    let most = wgpu::QUERY_SET_MAX_QUERIES;
    let set = b.create_query_set(QueryKind::OcclusionAny, most).unwrap();
    let set = b.objects.query_sets[&set.0].0.clone();
    let pages = set.pages.borrow().len();
    let page = set.page_with_room(&b.device);
    assert_eq!(page, pages);
    let mut taken: Vec<u32> = std::iter::from_fn(|| set.take(page)).collect();
    taken.sort_unstable();
    assert_eq!(taken, (0..most).collect::<Vec<_>>());
    // The next slot is of a page made after it.
    assert_eq!(set.page_with_room(&b.device), page + 1);
}

/// A stream converted for the device is refused where it holds no element the draw is sure to read, by how that stream
/// steps, whichever of three slots it is in: of an indexed draw, the instances' alone.
#[test]
fn a_converted_stream_too_short_is_judged_by_its_own_step() {
    let source = "
@vertex fn vs(@builtin(vertex_index) i: u32, @location(0) a: vec4u, @location(1) b: vec4u, @location(2) c: vec4u) -> @builtin(position) vec4f {
    return vec4f(f32(i % 2) * 4.0 - 1.0, f32(i / 2) * 4.0 - 1.0, 0.5, 1.0) + vec4f(a + b + c) * 0.0;
}
@fragment fn ps() -> @location(0) vec4f { return vec4f(1.0); }";
    for short in 0..3 {
        for steps in [
            [StepMode::Vertex, StepMode::Instance(1), StepMode::Vertex],
            [
                StepMode::Instance(1),
                StepMode::Vertex,
                StepMode::Instance(1),
            ],
        ] {
            let mut b = device();
            let mut k = kit(&mut b, source);
            let attributes = [0, 1, 2].map(|location| (location, 0, VertexFormat::Uint8x3));
            let streams = steps.map(|step| (4, step));
            k.layout = b
                .create_vertex_layout(&draw::layout(&streams, &attributes))
                .unwrap();
            let held: [Buffer; 3] =
                from_fn(|_| draw::buffer(&mut b, &[1; 16], BufferUsage::VERTEX).unwrap());
            let indices: Vec<u8> = [0u32, 1, 2].iter().flat_map(|i| i.to_le_bytes()).collect();
            let indices = draw::buffer(&mut b, &indices, BufferUsage::INDEX).unwrap();
            let (_t, view) = target(&mut b, Format::Rgba8Unorm);
            b.begin_pass(&pass([(0, &view)]));
            // The short stream begins where its buffer ends.
            let bound = [0, 1, 2].map(|n| {
                Some(VertexBinding {
                    buffer: &held[n],
                    offset: if n == short { 16 } else { 0 },
                })
            });
            b.draw(&DrawCall {
                vertex_buffers: &bound,
                index: Some(IndexBinding {
                    buffer: &indices,
                    offset: 0,
                    format: IndexFormat::U32,
                }),
                range: DrawRange::Indexed {
                    first: 0,
                    count: 3,
                    base_vertex: 0,
                    first_instance: 0,
                    instances: 1,
                },
                ..triangle(&k)
            });
            let refused = b.status() != DeviceStatus::Ok;
            let by_instance = matches!(steps[short], StepMode::Instance(_));
            assert_eq!(refused, by_instance, "slot {short} of {steps:?}");
        }
    }
}

/// A program reads each of its locations from a stream a buffer is bound to: a draw that gives it none for one of them, no
/// buffer or no attribute, loses the device, whichever of two it is.
#[test]
fn a_draw_without_a_stream_its_program_reads_is_refused() {
    const SUM: &str = "
@vertex fn vs(@location(0) p: vec2f, @location(1) by: vec2f) -> @builtin(position) vec4f {
    return vec4f(p + by, 0.0, 1.0);
}
@fragment fn ps() -> @location(0) vec4f { return vec4f(1.0); }
";
    let whole = [Some(0), Some(1)];
    for (locations, bound, made) in [
        (whole, [true, true], true),
        (whole, [false, true], false),
        (whole, [true, false], false),
        (whole, [false, false], false),
        ([Some(0), None], [true, true], false),
        ([None, Some(1)], [true, true], false),
    ] {
        let mut b = device();
        let (t, v) = target(&mut b, Format::Rgba8Unorm);
        let mut k = kit(&mut b, SUM);
        let mut desc = draw::layout(&[(8, StepMode::Vertex); 2], &[]);
        for (n, location) in locations.into_iter().enumerate() {
            desc.attributes[n] = location.map(|location| VertexAttribute {
                location,
                stream: n as u8,
                offset: 0,
                format: VertexFormat::Float32x2,
            });
        }
        k.layout = b.create_vertex_layout(&desc).unwrap();
        let half = [-0.5f32, -0.5, 1.5, -0.5, -0.5, 1.5].map(f32::to_le_bytes);
        let half = draw::buffer(&mut b, &half.concat(), BufferUsage::VERTEX).unwrap();
        let streams = bound.map(|bound| {
            bound.then_some(VertexBinding {
                buffer: &half,
                offset: 0,
            })
        });
        b.begin_pass(&pass([(0, &v)]));
        b.draw(&DrawCall {
            vertex_buffers: &streams,
            ..triangle(&k)
        });
        b.end_pass();
        if made {
            let texels = texels(&mut b, &t, 4);
            assert_eq!(texels, [255; 4 * (SIDE * SIDE) as usize], "{bound:?}");
        }
        b.submit();
        let refused = DeviceStatus::Lost(LossReason::Error);
        let want = if made { DeviceStatus::Ok } else { refused };
        assert_eq!(b.status(), want, "{locations:?} {bound:?}");
    }
}
