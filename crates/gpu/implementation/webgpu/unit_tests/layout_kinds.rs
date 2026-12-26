//! The bind group layout a program's reads make.
//!
//! The bind group layout a program's reads make: one kind a slot, write-only, read-only and read-write storage textures,
//! and samplers paired with unfilterable textures in any texture slot.
//!
//! Needs a GPU; `WEBGPU_API` as in unit_tests/scenes.rs.

use super::draw;

use wcontainers_gpu::{
    Gpu, MAX_BINDING_SETS,
    draw::{
        ColorAttachment, DispatchCall, DispatchGroups, DrawCall, DrawRange, LoadOp, PassDesc,
        StoreOp,
    },
    error::{DeviceStatus, LossReason},
    format::Format,
    resource::{
        AddressMode, BindingEntry, BindingResource, BorderColor, Extent, Filter, Origin,
        ReadSource, SamplerDesc, TextureRegion, TextureUsage, WriteMode,
    },
    shader::{Program, ShaderStage, StageSet},
    state::Topology,
};
use wcontainers_gpu_webgpu::WebGpu;

type B = WebGpu;

fn backends() -> wgpu::Backends {
    match std::env::var("WEBGPU_API").as_deref() {
        Ok("dx12") => wgpu::Backends::DX12,
        Ok("vulkan") => wgpu::Backends::VULKAN,
        Ok("metal") => wgpu::Backends::METAL,
        _ => wgpu::Backends::PRIMARY,
    }
}

fn device_without(without: wgpu::Features) -> B {
    pollster::block_on(draw::device_without(&draw::instance(backends()), without))
        .expect("a GPU adapter")
        .0
}

/// A draw with every block plain, its program `program`, into `view`, with set 0 `set`.
fn draw_once(
    b: &mut B,
    program: &<B as Gpu>::Program,
    view: &<B as Gpu>::TextureView,
    set: Option<&<B as Gpu>::BindingSet>,
) {
    let blend = b.create_blend(&draw::opaque()).unwrap();
    let depth_stencil = b.create_depth_stencil(&draw::no_depth()).unwrap();
    let raster = b.create_raster(&draw::solid()).unwrap();
    let layout = b.create_vertex_layout(&draw::layout(&[], &[])).unwrap();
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
    b.begin_pass(&pass);
    b.draw(&DrawCall {
        program,
        blend: &blend,
        depth_stencil: &depth_stencil,
        raster: &raster,
        vertex_layout: &layout,
        bindings: [set, None, None, None],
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
    });
    b.end_pass();
    b.submit();
}

/// The texels of a 2 by 2 texture, RGBA8 or R32 bytes, rows packed.
fn read(b: &mut B, texture: &<B as Gpu>::Texture, bytes: usize) -> Vec<u8> {
    let source = ReadSource::Texture {
        region: TextureRegion {
            texture,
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
    let rb = b.read_back(&source).unwrap();
    b.submit();
    b.wait_read(&rb);
    let mut out = vec![0; bytes];
    b.finish_read(rb, &mut out);
    out
}

/// One slot bound as two kinds by two stages fails the device.
///
/// The vertex stage reads slot 32 of set 0 as a texture. A fragment stage reading it as a
/// texture too draws; one reading it as a uniform buffer fails the device.
#[test]
fn two_stages_binding_one_slot_as_different_kinds_fail_the_device() {
    for (what, fragment_kind, taken) in [
        ("one kind", "var t2: texture_2d<f32>", true),
        ("two kinds", "var<uniform> t2: vec4f", false),
    ] {
        let mut b = device_without(wgpu::Features::empty());
        let vs_source = "
@group(0) @binding(32) var t: texture_2d<f32>;
@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
    let p = vec2f(f32((i << 1u) & 2u), f32(i & 2u));
    return vec4f(p * 4.0 - 1.0, textureLoad(t, vec2i(0, 0), 0).x * 0.0, 1.0);
}
";
        let use_it = if taken {
            "textureLoad(t2, vec2i(0, 0), 0)"
        } else {
            "t2"
        };
        let ps_source = format!(
            "@group(0) @binding(32) {fragment_kind};\n@fragment fn ps() -> @location(0) vec4f {{ return {use_it}; }}\n"
        );
        let vs = draw::shader(&mut b, vs_source, "vs", ShaderStage::Vertex).unwrap();
        let ps = draw::shader(&mut b, &ps_source, "ps", ShaderStage::Fragment).unwrap();
        let program = b
            .create_program(&Program::Render {
                vertex: &vs,
                fragment: Some(&ps),
            })
            .unwrap();
        let usage = TextureUsage::RENDER | TextureUsage::SAMPLE | TextureUsage::COPY_SRC;
        let (_, view) = draw::texture_2d(&mut b, Format::Rgba8Unorm, 2, 2, usage).unwrap();
        let (_, sampled) = draw::texture_2d(&mut b, Format::Rgba8Unorm, 1, 1, usage).unwrap();
        let set = b
            .create_binding_set(&[BindingEntry {
                binding: 32,
                stages: StageSet::VERTEX | StageSet::FRAGMENT,
                resource: BindingResource::Texture(&sampled),
            }])
            .unwrap();
        let made = b.counters().pipelines;
        draw_once(&mut b, &program, &view, Some(&set));
        let want = if taken {
            DeviceStatus::Ok
        } else {
            DeviceStatus::Lost(LossReason::Error)
        };
        assert_eq!(b.status(), want, "{what}");
        // Refused before a pipeline is made; taken, one is.
        assert_eq!(
            b.counters().pipelines - made,
            u64::from(taken),
            "{what}: pipelines"
        );
    }
}

/// A store-only storage texture is bound write-only.
///
/// A storage texture a program only stores into is bound write-only, so a format WebGPU does not
/// read and write in one program (`rgba8unorm`) takes it, on a device with only WebGPU's format
/// guarantees (no adapter-specific format features, which may allow it read-write).
///
/// A dispatch of 2 by 2 invocations stores (x + 1, y + 1, 7, 255) / 255 at each texel.
#[test]
fn a_store_only_storage_texture_is_bound_write_only() {
    let mut b = device_without(wgpu::Features::TEXTURE_ADAPTER_SPECIFIC_FORMAT_FEATURES);
    let usage = TextureUsage::STORAGE | TextureUsage::COPY_SRC;
    let (t, view) = draw::texture_2d(&mut b, Format::Rgba8Unorm, 2, 2, usage).unwrap();
    let source = "
@group(0) @binding(32) var t: texture_storage_2d<rgba8unorm, write>;
@compute @workgroup_size(2, 2) fn go(@builtin(local_invocation_id) id: vec3u) {
    textureStore(t, id.xy, vec4f(f32(id.x + 1u), f32(id.y + 1u), 7.0, 255.0) / 255.0);
}
";
    let s = draw::shader(&mut b, source, "go", ShaderStage::Compute).unwrap();
    let p = b.create_program(&Program::Compute(&s)).unwrap();
    let set = b
        .create_binding_set(&[BindingEntry {
            binding: 32,
            stages: StageSet::COMPUTE,
            resource: BindingResource::StorageTexture {
                view: &view,
                writable: true,
            },
        }])
        .unwrap();
    let mut bindings = [None; MAX_BINDING_SETS];
    bindings[0] = Some(&set);
    b.dispatch(&DispatchCall {
        program: &p,
        bindings,
        immediates: &[],
        groups: DispatchGroups::Direct([1, 1, 1]),
    })
    .unwrap();
    let got = read(&mut b, &t, 16);
    assert_eq!(
        got,
        [1, 1, 7, 255, 2, 1, 7, 255, 1, 2, 7, 255, 2, 2, 7, 255]
    );
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// A load-only storage texture is bound read-only.
///
/// A storage texture a program only loads from is bound read-only, as WGSL's `read` access
/// declares it, on a device with only WebGPU's format guarantees (`r32float` is read-only,
/// write-only and read-write storage there).
///
/// An `r32float` texture holding 1, 2, 3 and 4 is read through `texture_storage_2d<r32float,
/// read>`; a dispatch of 2 by 2 invocations stores twice each value into a second, write-only
/// texture: 2, 4, 6 and 8, and the device stays usable.
#[test]
fn a_load_only_storage_texture_is_bound_read_only() {
    let mut b = device_without(wgpu::Features::TEXTURE_ADAPTER_SPECIFIC_FORMAT_FEATURES);
    let usage = TextureUsage::STORAGE | TextureUsage::COPY_SRC | TextureUsage::COPY_DST;
    let (src, src_view) = draw::texture_2d(&mut b, Format::R32Float, 2, 2, usage).unwrap();
    let (dst, dst_view) = draw::texture_2d(&mut b, Format::R32Float, 2, 2, usage).unwrap();
    let data: Vec<u8> = [1.0f32, 2.0, 3.0, 4.0]
        .iter()
        .flat_map(|v| v.to_le_bytes())
        .collect();
    b.write_texture(
        &TextureRegion {
            texture: &src,
            mip: 0,
            layer: 0,
            origin: Origin::default(),
            stencil: false,
        },
        Extent {
            width: 2,
            height: 2,
            depth_or_layers: 1,
        },
        &data,
        8,
        2,
        WriteMode::Ordered,
    );
    let source = "
@group(0) @binding(32) var s: texture_storage_2d<r32float, read>;
@group(0) @binding(33) var d: texture_storage_2d<r32float, write>;
@compute @workgroup_size(2, 2) fn go(@builtin(local_invocation_id) id: vec3u) {
    textureStore(d, id.xy, textureLoad(s, id.xy) * 2.0);
}
";
    let s = draw::shader(&mut b, source, "go", ShaderStage::Compute).unwrap();
    let p = b.create_program(&Program::Compute(&s)).unwrap();
    let set = b
        .create_binding_set(&[
            BindingEntry {
                binding: 32,
                stages: StageSet::COMPUTE,
                resource: BindingResource::StorageTexture {
                    view: &src_view,
                    writable: false,
                },
            },
            BindingEntry {
                binding: 33,
                stages: StageSet::COMPUTE,
                resource: BindingResource::StorageTexture {
                    view: &dst_view,
                    writable: true,
                },
            },
        ])
        .unwrap();
    let mut bindings = [None; MAX_BINDING_SETS];
    bindings[0] = Some(&set);
    b.dispatch(&DispatchCall {
        program: &p,
        bindings,
        immediates: &[],
        groups: DispatchGroups::Direct([1, 1, 1]),
    })
    .unwrap();
    let got: Vec<f32> = read(&mut b, &dst, 16)
        .chunks(4)
        .map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]]))
        .collect();
    assert_eq!(got, [2.0, 4.0, 6.0, 8.0]);
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// A storage texture a program loads from and stores into is bound read-write.
///
/// An `r32float` texture (read-write storage in WebGPU's core) holding 1, 2, 3 and 4 is read and
/// written in place through `texture_storage_2d<r32float, read_write>`: a dispatch of 2 by 2
/// invocations stores each texel's value plus 10, so the texture holds 11, 12, 13 and 14, and the
/// device stays usable.
#[test]
fn a_loaded_and_stored_storage_texture_is_bound_read_write() {
    let mut b = device_without(wgpu::Features::empty());
    let usage = TextureUsage::STORAGE | TextureUsage::COPY_SRC | TextureUsage::COPY_DST;
    let (t, v) = draw::texture_2d(&mut b, Format::R32Float, 2, 2, usage).unwrap();
    let data: Vec<u8> = [1.0f32, 2.0, 3.0, 4.0]
        .iter()
        .flat_map(|v| v.to_le_bytes())
        .collect();
    b.write_texture(
        &TextureRegion {
            texture: &t,
            mip: 0,
            layer: 0,
            origin: Origin::default(),
            stencil: false,
        },
        Extent {
            width: 2,
            height: 2,
            depth_or_layers: 1,
        },
        &data,
        8,
        2,
        WriteMode::Ordered,
    );
    let source = "
@group(0) @binding(32) var s: texture_storage_2d<r32float, read_write>;
@compute @workgroup_size(2, 2) fn go(@builtin(local_invocation_id) id: vec3u) {
    textureStore(s, id.xy, textureLoad(s, id.xy) + 10.0);
}
";
    let shader = draw::shader(&mut b, source, "go", ShaderStage::Compute).unwrap();
    let p = b.create_program(&Program::Compute(&shader)).unwrap();
    let set = b
        .create_binding_set(&[BindingEntry {
            binding: 32,
            stages: StageSet::COMPUTE,
            resource: BindingResource::StorageTexture {
                view: &v,
                writable: true,
            },
        }])
        .unwrap();
    let mut bindings = [None; MAX_BINDING_SETS];
    bindings[0] = Some(&set);
    b.dispatch(&DispatchCall {
        program: &p,
        bindings,
        immediates: &[],
        groups: DispatchGroups::Direct([1, 1, 1]),
    })
    .unwrap();
    let got: Vec<f32> = read(&mut b, &t, 16)
        .chunks(4)
        .map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]]))
        .collect();
    assert_eq!(got, [11.0, 12.0, 13.0, 14.0]);
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// A sampler with an unfilterable texture in a later slot is non-filtering.
///
/// A sampler paired with an unfilterable texture in the second texture slot is bound
/// non-filtering, so the draw is taken and reads the texel.
///
/// On a device without float32 filtering: an `r32float` texture holding 0.75 at slot 33 (the
/// second texture slot), sampled at its texel through a nearest sampler at slot 16, drawn into an
/// `r32float` target: every texel 0.75. A filterable `rgba8unorm` texture sits at slot 32.
#[test]
fn a_sampler_with_an_unfilterable_texture_in_a_later_slot_is_non_filtering() {
    let mut b = device_without(wgpu::Features::FLOAT32_FILTERABLE);
    let source = "
@group(0) @binding(32) var a: texture_2d<f32>;
@group(0) @binding(33) var t: texture_2d<f32>;
@group(0) @binding(16) var s: sampler;
@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
    let p = vec2f(f32((i << 1u) & 2u), f32(i & 2u));
    return vec4f(p * 4.0 - 1.0, 0.0, 1.0);
}
@fragment fn ps() -> @location(0) vec4f {
    return vec4f(textureSampleLevel(t, s, vec2f(0.5), 0.0).x + textureLoad(a, vec2i(0), 0).x, 0.0, 0.0, 1.0);
}
";
    let program = draw::program(&mut b, source).unwrap();
    let usage = TextureUsage::SAMPLE | TextureUsage::COPY_DST;
    let (a, a_view) = draw::texture_2d(&mut b, Format::Rgba8Unorm, 1, 1, usage).unwrap();
    let (t, t_view) = draw::texture_2d(&mut b, Format::R32Float, 1, 1, usage).unwrap();
    let one = Extent {
        width: 1,
        height: 1,
        depth_or_layers: 1,
    };
    let at = |texture| TextureRegion {
        texture,
        mip: 0,
        layer: 0,
        origin: Origin::default(),
        stencil: false,
    };
    b.write_texture(&at(&a), one, &[0; 4], 4, 1, WriteMode::Ordered);
    b.write_texture(
        &at(&t),
        one,
        &0.75f32.to_le_bytes(),
        4,
        1,
        WriteMode::Ordered,
    );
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
    let set = b
        .create_binding_set(&[
            BindingEntry {
                binding: 32,
                stages: StageSet::FRAGMENT,
                resource: BindingResource::Texture(&a_view),
            },
            BindingEntry {
                binding: 33,
                stages: StageSet::FRAGMENT,
                resource: BindingResource::Texture(&t_view),
            },
            BindingEntry {
                binding: 16,
                stages: StageSet::FRAGMENT,
                resource: BindingResource::Sampler(&sampler),
            },
        ])
        .unwrap();
    let usage = TextureUsage::RENDER | TextureUsage::COPY_SRC;
    let (target, view) = draw::texture_2d(&mut b, Format::R32Float, 2, 2, usage).unwrap();
    draw_once(&mut b, &program, &view, Some(&set));
    let got = read(&mut b, &target, 16);
    assert_eq!(got, 0.75f32.to_le_bytes().repeat(4));
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// A sampler paired only with filterable textures is filtering, though another sampler of the
/// program pairs with an unfilterable one.
///
/// On a device without float32 filtering: sampler 16 samples an `r32float` texture (unfilterable,
/// so non-filtering), and sampler 17, a linear one, samples an `rgba8unorm` texture. Only the
/// sampler paired with the unfilterable texture is non-filtering, so the linear sampler is taken in
/// its slot and the draw reads both: 0.75 from the `r32float` texel plus 0 from the `rgba8unorm`
/// one, in every texel of an `r32float` target.
#[test]
fn a_sampler_paired_only_with_filterable_textures_is_filtering() {
    let mut b = device_without(wgpu::Features::FLOAT32_FILTERABLE);
    let source = "
@group(0) @binding(32) var a: texture_2d<f32>;
@group(0) @binding(33) var t: texture_2d<f32>;
@group(0) @binding(16) var s: sampler;
@group(0) @binding(17) var linear: sampler;
@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
    let p = vec2f(f32((i << 1u) & 2u), f32(i & 2u));
    return vec4f(p * 4.0 - 1.0, 0.0, 1.0);
}
@fragment fn ps() -> @location(0) vec4f {
    return vec4f(textureSampleLevel(t, s, vec2f(0.5), 0.0).x + textureSampleLevel(a, linear, vec2f(0.5), 0.0).x, 0.0, 0.0, 1.0);
}
";
    let program = draw::program(&mut b, source).unwrap();
    let usage = TextureUsage::SAMPLE | TextureUsage::COPY_DST;
    let (a, a_view) = draw::texture_2d(&mut b, Format::Rgba8Unorm, 1, 1, usage).unwrap();
    let (t, t_view) = draw::texture_2d(&mut b, Format::R32Float, 1, 1, usage).unwrap();
    let one = Extent {
        width: 1,
        height: 1,
        depth_or_layers: 1,
    };
    let at = |texture| TextureRegion {
        texture,
        mip: 0,
        layer: 0,
        origin: Origin::default(),
        stencil: false,
    };
    b.write_texture(&at(&a), one, &[0; 4], 4, 1, WriteMode::Ordered);
    b.write_texture(
        &at(&t),
        one,
        &0.75f32.to_le_bytes(),
        4,
        1,
        WriteMode::Ordered,
    );
    let sampler = |b: &mut B, filter| {
        b.create_sampler(&SamplerDesc {
            min: filter,
            mag: filter,
            mip: Filter::Nearest,
            address: [AddressMode::Clamp; 3],
            lod_range: [0, 0],
            anisotropy: 1,
            compare: None,
            border: BorderColor::TransparentBlack,
        })
        .unwrap()
    };
    let nearest = sampler(&mut b, Filter::Nearest);
    let linear = sampler(&mut b, Filter::Linear);
    let entry = |binding, resource| BindingEntry {
        binding,
        stages: StageSet::FRAGMENT,
        resource,
    };
    let set = b
        .create_binding_set(&[
            entry(32, BindingResource::Texture(&a_view)),
            entry(33, BindingResource::Texture(&t_view)),
            entry(16, BindingResource::Sampler(&nearest)),
            entry(17, BindingResource::Sampler(&linear)),
        ])
        .unwrap();
    let usage = TextureUsage::RENDER | TextureUsage::COPY_SRC;
    let (target, view) = draw::texture_2d(&mut b, Format::R32Float, 2, 2, usage).unwrap();
    draw_once(&mut b, &program, &view, Some(&set));
    let got = read(&mut b, &target, 16);
    assert_eq!(got, 0.75f32.to_le_bytes().repeat(4));
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// A layout key holds one bit for each texture binding from 32 to the last its
/// 128 bits reach: binding 32 is bit 0 and 159 bit 127; 31 and 160 have none.
#[test]
fn texture_bindings_32_to_159_have_a_layout_key_bit() {
    use crate::layout::texture_bit;
    assert_eq!(texture_bit(31), None);
    assert_eq!(texture_bit(32), Some(0));
    assert_eq!(texture_bit(159), Some(127));
    assert_eq!(texture_bit(160), None);
    assert_eq!(texture_bit(u32::MAX), None);
}

/// A program that binds a set past the fourth is refused where it is first used, by a dispatch, which leaves the device as it was.
#[test]
fn a_program_binding_a_fifth_set_is_refused() {
    use wcontainers_gpu::error::GpuError;
    let mut b = device_without(wgpu::Features::empty());
    let text = "@group(4) @binding(0) var<storage, read_write> out: array<u32>;
        @compute @workgroup_size(1) fn cs() { out[0] = 1u; }";
    let shader = draw::shader(&mut b, text, "cs", ShaderStage::Compute).unwrap();
    let program = b.create_program(&Program::Compute(&shader)).unwrap();
    let dispatched = b.dispatch(&DispatchCall {
        program: &program,
        bindings: [None; MAX_BINDING_SETS],
        immediates: &[],
        groups: DispatchGroups::Direct([1, 1, 1]),
    });
    let refused = GpuError::Invalid("a program binds a set past the fourth");
    assert_eq!(dispatched, Err(refused));
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// A program's storage buffers are bound where their set says, none by an offset given with the draw, of which WebGPU takes
/// fewer than of uniform buffers; a uniform buffer beside them is, while the layout may hold one more.
#[test]
fn a_storage_buffer_takes_no_dynamic_offset() {
    let mut b = device_without(wgpu::Features::empty());
    let text = "@group(0) @binding(0) var<uniform> a: vec4u;
@group(0) @binding(160) var<storage, read_write> b: array<u32>;
@group(0) @binding(161) var<storage, read> c: array<u32>;
@compute @workgroup_size(1) fn go() { b[0] = a.x + c[0]; }";
    let shader = draw::shader(&mut b, text, "go", ShaderStage::Compute).unwrap();
    let program = b.create_program(&Program::Compute(&shader)).unwrap();
    let program = crate::program_of(&b, &program).expect("a program");
    let stages: Vec<_> = program.stages().collect();
    for most in [0, 1] {
        let groups = crate::layout::derive(&stages, &Default::default(), most).unwrap();
        let dynamic: Vec<_> = groups[0]
            .iter()
            .map(|e| match e.ty {
                wgpu::BindingType::Buffer {
                    ty,
                    has_dynamic_offset,
                    ..
                } => (e.binding, ty, has_dynamic_offset),
                other => panic!("{other:?}"),
            })
            .collect();
        let storage = |read_only| wgpu::BufferBindingType::Storage { read_only };
        let want = [
            (0, wgpu::BufferBindingType::Uniform, most == 1),
            (160, storage(false), false),
            (161, storage(true), false),
        ];
        assert_eq!(dynamic, want, "{most} at most");
    }
}
