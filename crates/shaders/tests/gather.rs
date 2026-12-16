//! Gathers at offsets given at run time (`gather4_po`), which the common form takes only as
//! constants: `cs_gather_offsets` (linux/dxil.hlsl through the DXIL route, linux/dxbc.hlsl through
//! the DXBC route, and `tests/own/gather_offsets.wgsl` with a run-time offset through `rewrite`, as
//! the NIR route hands it) run as compute on a WebGPU device (lavapipe on the build machines, decision D6
//! of the graphics brief), against the texels Direct3D's rule picks, worked out here apart from
//! the conversion: each offset component is its low six bits, signed. `cs_gather_offsets_of_element`
//! makes the same gathers from an element of a texture array, on the DXIL route.

#![cfg(not(target_arch = "wasm32"))]

mod forms;

use std::path::Path;
use wcontainers_gpu::{
    Gpu, MAX_BINDING_SETS, StandaloneGpu, draw::DispatchCall, draw::DispatchGroups, format::Format,
    reflect::ReflectedBinding, reflect::SLOT_KINDS, reflect::SlotKind, reflect::SourceStage,
    reflect::VariantKey, resource::AddressMode, resource::BindingEntry, resource::BindingResource,
    resource::BorderColor, resource::BufferDesc, resource::BufferRange, resource::BufferUsage,
    resource::Extent, resource::Filter, resource::MapIntent, resource::Origin,
    resource::ReadSource, resource::SamplerDesc, resource::TextureDesc, resource::TextureDimension,
    resource::TextureRegion, resource::TextureUsage, resource::TextureViewDesc,
    resource::ViewDimension, shader::Program, shader::StageSet,
};
use wcontainers_gpu_webgpu::{WebGpu, WebGpuConfig};
use wcontainers_shaders::{Converted, Source, convert};

/// The texture's width, wide enough that no move of six bits from its centre is clamped; texel i
/// holds 10 i.
const WIDTH: u32 = 64;

/// The offsets the threads give, in thread order, as `cs_gather_offsets` lists them.
const OFFSETS: [i32; 6] = [63, 1, -1, 66, 33, 18];

/// `n` (below 2048) as a half float's bits.
fn half(n: u16) -> u16 {
    if n == 0 {
        return 0;
    }
    let e = 15 - n.leading_zeros() as u16;
    ((e + 15) << 10) | ((n << (10 - e)) & 0x3ff)
}

/// What the converted `cs_gather_offsets` writes: one gather a thread.
fn run(c: &Converted) -> [[f32; 4]; OFFSETS.len()] {
    let mut b = <WebGpu as StandaloneGpu>::new(WebGpuConfig {
        backends: wgpu::Backends::PRIMARY,
        lavapipe: true,
        software: false,
        required: wgpu::Features::empty(),
        without: wgpu::Features::empty(),
    })
    .expect("a WebGPU device (lavapipe where VK_DRIVER_FILES names it)");
    let shader = b.create_shader(&c.modules[0]).expect("create_shader");
    let program = b
        .create_program(&Program::Compute(&shader))
        .expect("create_program");
    let texture = b
        .create_texture(&TextureDesc {
            dimension: TextureDimension::D2,
            format: Format::R16Float,
            width: WIDTH,
            height: 1,
            depth_or_layers: 1,
            mip_levels: 1,
            samples: 1,
            usage: TextureUsage::SAMPLE | TextureUsage::COPY_DST,
            cube: false,
            reinterpret: false,
        })
        .expect("create_texture");
    let texels: Vec<u8> = (0..WIDTH as u16)
        .flat_map(|i| half(10 * i).to_le_bytes())
        .collect();
    b.write_texture(
        &TextureRegion {
            texture: &texture,
            mip: 0,
            layer: 0,
            origin: Origin::default(),
            stencil: false,
        },
        Extent {
            width: WIDTH,
            height: 1,
            depth_or_layers: 1,
        },
        &texels,
        WIDTH * 2,
        1,
        wcontainers_gpu::resource::WriteMode::Ordered,
    );
    let view = b
        .create_view(
            &texture,
            &TextureViewDesc {
                format: Format::R16Float,
                dimension: ViewDimension::D2,
                base_mip: 0,
                mip_count: 1,
                base_layer: 0,
                layer_count: 1,
                stencil: false,
            },
        )
        .expect("create_view");
    let sampler = b
        .create_sampler(&SamplerDesc {
            min: Filter::Nearest,
            mag: Filter::Nearest,
            mip: Filter::Nearest,
            address: [AddressMode::Clamp; 3],
            lod_range: [0f32.to_bits(), f32::MAX.to_bits()],
            anisotropy: 1,
            compare: None,
            border: BorderColor::TransparentBlack,
        })
        .expect("create_sampler");
    let size = (OFFSETS.len() * 16) as u64;
    let out = b
        .create_buffer(&BufferDesc {
            size,
            usage: BufferUsage::STORAGE | BufferUsage::COPY_SRC,
            intent: MapIntent::Rarely,
        })
        .expect("create_buffer");
    assert!(
        c.reflection.helpers.is_empty(),
        "{:?}",
        c.reflection.helpers
    );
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
    core::array::from_fn(|t| {
        core::array::from_fn(|k| {
            let at = 16 * t + 4 * k;
            f32::from_le_bytes(bytes[at..at + 4].try_into().unwrap())
        })
    })
}

/// The red components each thread's gather returns, by Direct3D's rule: at the texture's centre
/// (texel space 32.0, so texels 31 and 32) moved across by the offset's low six bits, signed (63
/// and -1 move by -1, 1 by 1, 66 by 2, 33 by -31, 18 by 18); in the one row the four are (left,
/// right, right, left).
fn expected() -> [[f32; 4]; OFFSETS.len()] {
    OFFSETS.map(|o| {
        let moved = (o & 0x3f) - if o & 0x20 != 0 { 64 } else { 0 };
        let left = 10.0 * (31 + moved) as f32;
        let right = left + 10.0;
        [left, right, right, left]
    })
}

fn linux(name: &str) -> Vec<u8> {
    std::fs::read(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/linux")
            .join(name),
    )
    .expect(name)
}

#[test]
fn a_gather_at_a_run_time_offset_takes_its_low_six_bits_on_the_dxil_route() {
    let c = convert(
        Source::Dxil(&linux("cs_gather_offsets.dxil")),
        &VariantKey::default(),
        None,
    );
    let got = run(&c.expect("cs_gather_offsets converts"));
    assert_eq!(got, expected());
}

#[test]
fn a_gather_at_a_run_time_offset_takes_its_low_six_bits_on_the_dxbc_route() {
    let c = convert(
        Source::Dxbc(&linux("cs_gather_offsets.dxbc")),
        &VariantKey::default(),
        None,
    );
    let got = run(&c.expect("cs_gather_offsets converts"));
    assert_eq!(got, expected());
}

/// A gather from an element of a texture array picked by a constant takes the same rule: its image
/// is known once the array is split into its elements.
#[test]
fn a_gather_at_a_run_time_offset_from_an_array_element_takes_its_low_six_bits_on_the_dxil_route() {
    let c = convert(
        Source::Dxil(&linux("cs_gather_offsets_of_element.dxil")),
        &VariantKey::default(),
        None,
    );
    let got = run(&c.expect("cs_gather_offsets_of_element converts"));
    assert_eq!(got, expected());
}

/// The common form takes a gather's offset only as a constant; `rewrite` moves one known only at
/// run time (the NIR route's) into the coordinate, by the same rule.
#[test]
fn a_gather_at_a_run_time_offset_takes_its_low_six_bits_in_the_common_form() {
    let (mut m, key) = forms::module("gather_offsets");
    {
        let f = &mut m.entry_points[0].function;
        let o = f
            .named_expressions
            .iter()
            .find(|(_, name)| name.as_str() == "o")
            .map(|(&h, _)| h)
            .expect("the offset `o`");
        let mut samples = f.expressions.iter_mut().filter_map(|(_, e)| match e {
            naga::Expression::ImageSample {
                gather: Some(_),
                offset,
                ..
            } => Some(offset),
            _ => None,
        });
        *samples.next().expect("the gather") = Some(o);
        assert!(samples.next().is_none(), "one gather");
    }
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
    let c = wcontainers_shaders::rewrite(m, reflection, &VariantKey::default(), &key)
        .expect("the module rewrites");
    assert_eq!(run(&c), expected());
}
