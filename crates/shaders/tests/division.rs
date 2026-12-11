//! A DXBC program's unsigned division and remainder: `cs_udiv` (linux/dxbc.hlsl) run as compute on a
//! WebGPU device (lavapipe on the build machines, decision D6 of the graphics brief), its results
//! against Direct3D's rule for `udiv`: the quotient and remainder of the operands, and 0xffffffff for
//! both where the divisor is zero (the Direct3D 11.3 functional specification's `udiv` instruction).

#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;
use wcontainers_gpu::{
    Gpu, MAX_BINDING_SETS, StandaloneGpu, draw::DispatchCall, draw::DispatchGroups,
    reflect::SlotKind, reflect::VariantKey, resource::BindingEntry, resource::BindingResource,
    resource::BufferDesc, resource::BufferRange, resource::BufferUsage, resource::MapIntent,
    resource::ReadSource, resource::WriteMode, shader::Program, shader::StageSet,
};
use wcontainers_gpu_webgpu::{WebGpu, WebGpuConfig};
use wcontainers_shaders::{Source, convert};

/// The words `cs_udiv` leaves in its buffer, which holds the dividend and the divisor first.
fn run_udiv(dividend: u32, divisor: u32) -> [u32; 4] {
    let bytes =
        std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/linux/cs_udiv.dxbc"))
            .expect("cs_udiv.dxbc");
    let c = convert(Source::Dxbc(&bytes), &VariantKey::default(), None).expect("cs_udiv converts");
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
    let words = [dividend, divisor, 0, 0];
    let size = (words.len() * 4) as u64;
    let buffer = b
        .create_buffer(&BufferDesc {
            size,
            usage: BufferUsage::STORAGE | BufferUsage::COPY_SRC | BufferUsage::COPY_DST,
            intent: MapIntent::Rarely,
        })
        .expect("create_buffer");
    let initial: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
    b.write_buffer(&buffer, 0, &initial, WriteMode::Ordered);
    let [r] = &c.reflection.bindings[..] else {
        panic!("one binding: {:?}", c.reflection.bindings);
    };
    assert_eq!(r.kind, SlotKind::Storage);
    let set = b
        .create_binding_set(&[BindingEntry {
            binding: r.binding,
            stages: StageSet::COMPUTE,
            resource: BindingResource::StorageBuffer {
                range: BufferRange {
                    buffer: &buffer,
                    offset: 0,
                    size,
                },
                writable: true,
            },
        }])
        .expect("create_binding_set");
    let mut bindings = [None; MAX_BINDING_SETS];
    bindings[r.set as usize] = Some(&set);
    b.dispatch(&DispatchCall {
        program: &program,
        bindings,
        immediates: &[],
        groups: DispatchGroups::Direct([1, 1, 1]),
    })
    .expect("dispatch");
    let mut out = vec![0u8; size as usize];
    b.read_back_now(
        &ReadSource::Buffer {
            buffer: &buffer,
            offset: 0,
            size,
        },
        &mut out,
    )
    .expect("read_back_now");
    core::array::from_fn(|i| u32::from_le_bytes(out[i * 4..i * 4 + 4].try_into().unwrap()))
}

#[test]
fn unsigned_division_by_zero_gives_all_ones_as_direct3d_does() {
    assert_eq!(run_udiv(7, 2), [7, 2, 3, 1]);
    assert_eq!(run_udiv(u32::MAX, 16), [u32::MAX, 16, 0x0fff_ffff, 15]);
    assert_eq!(run_udiv(7, 0), [7, 0, u32::MAX, u32::MAX]);
    assert_eq!(run_udiv(0, 0), [0, 0, u32::MAX, u32::MAX]);
}
