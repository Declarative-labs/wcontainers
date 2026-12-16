//! Border addressing in the program (`VariantKey::border_in_shader`), run as compute on a WebGPU
//! device (lavapipe on the build machines, decision D6 of the graphics brief):
//! `tests/own/filter_border.wgsl` samples a 3D texture through a sampler of border addressing on
//! every axis, and each sample past one face reads the border colour, by Direct3D's rule (a texel
//! outside the texture on any axis is the border), worked out here apart from the conversion.

#![cfg(not(target_arch = "wasm32"))]

mod forms;

use wcontainers_gpu::{
    Gpu, MAX_BINDING_SETS, StandaloneGpu, draw::DispatchCall, draw::DispatchGroups, format::Format,
    reflect::HELPER_SET, reflect::HelperValue, reflect::ReflectedBinding, reflect::SLOT_KINDS,
    reflect::SlotKind, reflect::SourceStage, reflect::VariantKey, resource::AddressMode,
    resource::BindingEntry, resource::BindingResource, resource::BorderColor, resource::BufferDesc,
    resource::BufferRange, resource::BufferUsage, resource::Extent, resource::Filter,
    resource::MapIntent, resource::Origin, resource::ReadSource, resource::SamplerDesc,
    resource::TextureDesc, resource::TextureDimension, resource::TextureRegion,
    resource::TextureUsage, resource::TextureViewDesc, resource::ViewDimension,
    resource::WriteMode, shader::Program, shader::ShaderStage, shader::StageSet,
};
use wcontainers_gpu_webgpu::{WebGpu, WebGpuConfig};

/// The border colour the program is given.
const BORDER: [f32; 4] = [1.0, 0.0, 0.5, 1.0];
/// Every texel of the 2 by 2 by 2 volume: green.
const TEXEL: [u8; 4] = [0, 255, 0, 255];
/// The samples the threads take, by `filter_border.wgsl`'s points: the centre, then past the far
/// face of w, of u, and the near face of v.
const POINTS: usize = 4;

/// The sampler state as `HelperValue::SamplerState` holds it: nearest filters, border addressing
/// on every axis, no anisotropy, the level range 0 to 0.
fn sampler_state() -> [u32; 9] {
    let border = AddressMode::Border as u32;
    let nearest = Filter::Nearest as u32;
    [nearest, nearest, nearest, border, border, border, 1, 0, 0]
}

#[test]
fn a_sample_past_any_face_of_a_volume_reads_the_border_in_the_program() {
    let (m, key) = forms::module("filter_border");
    let slot = |kind: SlotKind| ReflectedBinding {
        kind,
        space: 0,
        register: 0,
        count: 1,
        set: 0,
        binding: SLOT_KINDS[kind as usize].first_binding,
        added: None,
        stride: 0,
    };
    let reflection = forms::bare(
        SourceStage::Compute,
        vec![
            slot(SlotKind::Texture),
            slot(SlotKind::Sampler),
            slot(SlotKind::Storage),
        ],
    );
    let variant = VariantKey {
        border_in_shader: 1,
        ..Default::default()
    };
    let c =
        wcontainers_shaders::rewrite(m, reflection, &variant, &key).expect("the module rewrites");
    let mut b = <WebGpu as StandaloneGpu>::new(WebGpuConfig {
        backends: wgpu::Backends::PRIMARY,
        lavapipe: true,
        software: false,
        required: wgpu::Features::empty(),
        without: wgpu::Features::empty(),
    })
    .expect("a WebGPU device (lavapipe where VK_DRIVER_FILES names it)");
    let texture = b
        .create_texture(&TextureDesc {
            dimension: TextureDimension::D3,
            format: Format::Rgba8Unorm,
            width: 2,
            height: 2,
            depth_or_layers: 2,
            mip_levels: 1,
            samples: 1,
            usage: TextureUsage::SAMPLE | TextureUsage::COPY_DST,
            cube: false,
            reinterpret: false,
        })
        .expect("create_texture");
    let texels: Vec<u8> = TEXEL.repeat(8);
    b.write_texture(
        &TextureRegion {
            texture: &texture,
            mip: 0,
            layer: 0,
            origin: Origin::default(),
            stencil: false,
        },
        Extent {
            width: 2,
            height: 2,
            depth_or_layers: 2,
        },
        &texels,
        8,
        2,
        WriteMode::Ordered,
    );
    let view = b
        .create_view(
            &texture,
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
    // The device's own sampler only clamps: the program applies the border.
    let sampler = b
        .create_sampler(&SamplerDesc {
            min: Filter::Nearest,
            mag: Filter::Nearest,
            mip: Filter::Nearest,
            address: [AddressMode::Clamp; 3],
            lod_range: [0f32.to_bits(), 0f32.to_bits()],
            anisotropy: 1,
            compare: None,
            border: BorderColor::TransparentBlack,
        })
        .expect("create_sampler");
    let size = (POINTS * 16) as u64;
    let out = b
        .create_buffer(&BufferDesc {
            size,
            usage: BufferUsage::STORAGE | BufferUsage::COPY_SRC,
            intent: MapIntent::Rarely,
        })
        .expect("create_buffer");
    let mut helper_bytes = vec![0u8; c.reflection.helper_size as usize];
    for h in &c.reflection.helpers {
        let words: Vec<u32> = match h.value {
            HelperValue::SamplerState { sampler: 0 } => sampler_state().to_vec(),
            HelperValue::BorderColor { sampler: 0 } => BORDER.map(f32::to_bits).to_vec(),
            HelperValue::TextureComponents { texture: 0 } => vec![0b1111],
            HelperValue::TextureLevels { texture: 0 } => vec![1],
            HelperValue::MinLod { texture: 0 } => vec![0f32.to_bits(), 1],
            other => panic!("an unexpected helper value {other:?}"),
        };
        let at = h.offset as usize;
        for (i, w) in words.iter().enumerate() {
            helper_bytes[at + 4 * i..at + 4 * i + 4].copy_from_slice(&w.to_le_bytes());
        }
    }
    let helper = b
        .create_buffer(&BufferDesc {
            size: helper_bytes.len() as u64,
            usage: BufferUsage::UNIFORM | BufferUsage::COPY_DST,
            intent: MapIntent::Rarely,
        })
        .expect("create_buffer");
    b.write_buffer(&helper, 0, &helper_bytes, WriteMode::Ordered);
    let mut sets: Vec<(u32, Vec<BindingEntry<'_, WebGpu>>)> = Vec::new();
    for r in &c.reflection.bindings {
        let resource = match r.kind {
            SlotKind::Texture => BindingResource::Texture(&view),
            SlotKind::Sampler => BindingResource::Sampler(&sampler),
            SlotKind::Storage => BindingResource::StorageBuffer {
                range: BufferRange {
                    buffer: &out,
                    offset: 0,
                    size,
                },
                writable: true,
            },
            other => panic!("{other:?}: {:?}", c.reflection.bindings),
        };
        let entry = BindingEntry {
            binding: r.binding,
            stages: StageSet::COMPUTE,
            resource,
        };
        match sets.iter_mut().find(|(set, _)| *set == r.set) {
            Some((_, entries)) => entries.push(entry),
            None => sets.push((r.set, vec![entry])),
        }
    }
    assert!(
        !helper_bytes.is_empty(),
        "the border is read from the helpers"
    );
    sets.push((
        HELPER_SET,
        vec![BindingEntry {
            binding: ShaderStage::helper_binding(ShaderStage::Compute),
            stages: StageSet::COMPUTE,
            resource: BindingResource::UniformBuffer(BufferRange {
                buffer: &helper,
                offset: 0,
                size: helper_bytes.len() as u64,
            }),
        }],
    ));
    let made: Vec<_> = sets
        .iter()
        .map(|(set, entries)| {
            (
                *set,
                b.create_binding_set(entries).expect("create_binding_set"),
            )
        })
        .collect();
    let mut bindings = [None; MAX_BINDING_SETS];
    for (set, made) in &made {
        bindings[*set as usize] = Some(made);
    }
    let shader = b.create_shader(&c.modules[0]).expect("create_shader");
    let program = b
        .create_program(&Program::Compute(&shader))
        .expect("create_program");
    b.dispatch(&DispatchCall {
        program: &program,
        bindings,
        immediates: &[],
        groups: DispatchGroups::Direct([1, 1, 1]),
    })
    .expect("dispatch");
    let mut bytes = vec![0u8; size as usize];
    b.read_back_now(
        &ReadSource::Buffer {
            buffer: &out,
            offset: 0,
            size,
        },
        &mut bytes,
    )
    .expect("read_back_now");
    let got: Vec<[f32; 4]> = bytes
        .chunks(16)
        .map(|t| {
            core::array::from_fn(|k| f32::from_le_bytes(t[4 * k..4 * k + 4].try_into().unwrap()))
        })
        .collect();
    let green = TEXEL.map(|c| f32::from(c) / 255.0);
    assert_eq!(got, [green, BORDER, BORDER, BORDER]);
}
