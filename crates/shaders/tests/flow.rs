//! A DXBC program's control flow, as the DXBC route lowers dxbc-spirv's structured form: `cs_flow`
//! (linux/dxbc.hlsl: loops left by a break and a continue, a switch and an if inside a loop, a
//! loop left only by its break) run as compute on a WebGPU device (lavapipe on the build machines,
//! decision D6 of the graphics brief), its results against the values HLSL's rules give, worked out
//! here apart from the conversion.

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

/// The words `cs_flow` leaves in its buffer, which holds the loop count first.
fn run_flow(count: u32) -> [u32; 5] {
    let bytes =
        std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/linux/cs_flow.dxbc"))
            .expect("cs_flow.dxbc");
    let c = convert(Source::Dxbc(&bytes), &VariantKey::default(), None).expect("cs_flow converts");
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
    let words = [count, 0, 0, 0, 0];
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

/// `cs_flow`'s results for a count, by HLSL's rules: the first loop runs i from 0 while i < count
/// and leaves at i = 7; an even i counts and continues; an odd i adds 1, 10 or 100 by i % 3 and adds
/// i to the sum; the second loop adds 2 to j until j reaches the count, at least once.
fn expected(count: u32) -> [u32; 5] {
    let (mut sum, mut cases, mut evens) = (0, 0, 0);
    for i in (0..count).take_while(|&i| i != 7) {
        if i % 2 == 0 {
            evens += 1;
            continue;
        }
        cases += [1, 10, 100][(i % 3) as usize];
        sum += i;
    }
    let mut j = 2;
    while j < count {
        j += 2;
    }
    [count, sum, cases, evens, j]
}

#[test]
fn loops_switches_and_ifs_run_as_their_hlsl_says() {
    for count in [0, 1, 5, 10] {
        assert_eq!(run_flow(count), expected(count), "count {count}");
    }
}
