//! Runs a compute program of route B on the WebGPU back end, over buffers of the test's own.

use wcontainers_gpu::{
    Gpu, MAX_BINDING_SETS, StandaloneGpu,
    draw::{DispatchCall, DispatchGroups},
    error::DeviceStatus,
    resource::{
        BindingEntry, BindingResource, BufferDesc, BufferRange, BufferUsage, MapIntent, ReadSource,
        WriteMode,
    },
    shader::{Program, ShaderModule, ShaderStage, StageSet},
};
use wcontainers_gpu_webgpu::{WebGpu, WebGpuConfig};

/// A buffer the program reads or writes: the set and the binding it is at, whether it is a block of storage, and its bytes.
pub struct Bound {
    pub set: u32,
    pub binding: u32,
    pub storage: bool,
    pub bytes: Vec<u8>,
}

/// What each buffer holds once `groups` groups of `module` have run.
pub fn computed(module: naga::Module, buffers: &[Bound], groups: u32) -> Vec<Vec<u8>> {
    let mut gpu = <WebGpu as StandaloneGpu>::new(WebGpuConfig {
        backends: wgpu::Backends::PRIMARY,
        lavapipe: true,
        software: false,
        required: wgpu::Features::empty(),
        without: wgpu::Features::empty(),
    })
    .expect("a WebGPU adapter");
    let info = wcontainers_nir::valid::validate(&module).expect("a module of the common form");
    let entry_point = module.entry_points[0].name.clone();
    let shader = gpu
        .create_shader(&ShaderModule {
            module,
            info,
            entry_point,
            stage: ShaderStage::Compute,
            key: [0; 32],
        })
        .expect("a shader");
    let program = gpu.create_program(&Program::Compute(&shader));
    let program = program.expect("a program");
    let made: Vec<_> = buffers
        .iter()
        .map(|bound| {
            let kind = match bound.storage {
                true => BufferUsage::STORAGE,
                false => BufferUsage::UNIFORM,
            };
            let desc = BufferDesc {
                size: bound.bytes.len() as u64,
                usage: kind | BufferUsage::COPY_DST | BufferUsage::COPY_SRC,
                intent: MapIntent::Rarely,
            };
            let buffer = gpu.create_buffer(&desc).expect("a buffer");
            gpu.write_buffer(&buffer, 0, &bound.bytes, WriteMode::Discard);
            buffer
        })
        .collect();
    let sets: Vec<_> = (0..MAX_BINDING_SETS as u32)
        .map(|set| {
            let own = buffers.iter().zip(&made).filter(|(b, _)| b.set == set);
            let entries: Vec<_> = own
                .map(|(bound, buffer)| {
                    let range = BufferRange {
                        buffer,
                        offset: 0,
                        size: bound.bytes.len() as u64,
                    };
                    BindingEntry {
                        binding: bound.binding,
                        stages: StageSet::COMPUTE,
                        resource: match bound.storage {
                            true => BindingResource::StorageBuffer {
                                range,
                                writable: true,
                            },
                            false => BindingResource::UniformBuffer(range),
                        },
                    }
                })
                .collect();
            let made = (!entries.is_empty()).then(|| gpu.create_binding_set(&entries));
            made.map(|set| set.expect("a binding set"))
        })
        .collect();
    let dispatched = gpu.dispatch(&DispatchCall {
        program: &program,
        bindings: std::array::from_fn(|set| sets[set].as_ref()),
        immediates: &[],
        groups: DispatchGroups::Direct([groups, 1, 1]),
    });
    dispatched.expect("a dispatch");
    let held = made.iter().zip(buffers).map(|(buffer, bound)| {
        let size = bound.bytes.len() as u64;
        let source = ReadSource::Buffer {
            buffer,
            offset: 0,
            size,
        };
        let read = gpu.read_back(&source).expect("a read back");
        gpu.submit();
        gpu.wait_read(&read);
        let mut bytes = vec![0; bound.bytes.len()];
        gpu.finish_read(read, &mut bytes);
        bytes
    });
    let held = held.collect();
    assert_eq!(gpu.status(), DeviceStatus::Ok);
    held
}
