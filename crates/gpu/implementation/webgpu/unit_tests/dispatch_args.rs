//! A dispatch's limits and its indirect arguments as the interface states them.
//!
//! Needs a GPU; `WEBGPU_API` as in unit_tests/scenes.rs.

use super::draw;
use super::writes::{device, finish, read_buffer_back};

use wcontainers_gpu::{
    Gpu, MAX_BINDING_SETS,
    draw::{DispatchCall, DispatchGroups},
    error::{DeviceStatus, GpuError},
    resource::{BindingEntry, BindingResource, BufferRange, BufferUsage},
    shader::{ShaderStage, StageSet},
};

/// Each workgroup of one invocation adds one to the first word.
const COUNTING: &str = "
@group(0) @binding(160) var<storage, read_write> count: array<atomic<u32>>;
@compute @workgroup_size(1) fn go() {
    atomicAdd(&count[0], 1u);
}
";

/// A dispatch with as many immediate bytes as the device takes runs; one with 4 more is refused.
#[test]
fn a_dispatch_takes_immediates_up_to_the_limit() {
    let mut b = device();
    let limit = b.caps().limits.immediate_bytes as usize;
    let s = draw::shader(
        &mut b,
        "@compute @workgroup_size(1) fn go() {}",
        "go",
        ShaderStage::Compute,
    )
    .unwrap();
    let p = b
        .create_program(&wcontainers_gpu::shader::Program::Compute(&s))
        .unwrap();
    let call = |immediates| DispatchCall {
        program: &p,
        bindings: [None; MAX_BINDING_SETS],
        immediates,
        groups: DispatchGroups::Direct([1, 1, 1]),
    };
    let (at_limit, past) = (vec![0; limit], vec![0; limit + 4]);
    assert_eq!(b.dispatch(&call(&at_limit)), Ok(()), "at the limit");
    assert_eq!(
        b.dispatch(&call(&past)),
        Err(GpuError::Invalid("immediates past immediate_bytes")),
        "past it"
    );
    b.submit();
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// Indirect arguments are read at their offset in the buffer.
///
/// The words before the arguments ask for 5 by 1 by 1 workgroups, the arguments at byte 12 for
/// 2 by 3 by 1: 6 workgroups count, never 5.
#[test]
fn indirect_dispatch_arguments_are_read_at_their_offset() {
    let mut b = device();
    let s = draw::shader(&mut b, COUNTING, "go", ShaderStage::Compute).unwrap();
    let p = b
        .create_program(&wcontainers_gpu::shader::Program::Compute(&s))
        .unwrap();
    let words: Vec<u8> = [5u32, 1, 1, 2, 3, 1]
        .iter()
        .flat_map(|w| w.to_le_bytes())
        .collect();
    let args = draw::buffer(&mut b, &words, BufferUsage::INDIRECT).unwrap();
    let count = draw::buffer(
        &mut b,
        &[0; 16],
        BufferUsage::STORAGE | BufferUsage::COPY_SRC,
    )
    .unwrap();
    let set = b
        .create_binding_set(&[BindingEntry {
            binding: 160,
            stages: StageSet::COMPUTE,
            resource: BindingResource::StorageBuffer {
                range: BufferRange {
                    buffer: &count,
                    offset: 0,
                    size: 16,
                },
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
        groups: DispatchGroups::Indirect {
            args: &args,
            offset: 12,
        },
    })
    .unwrap();
    let rb = read_buffer_back(&mut b, &count, 4);
    b.submit();
    let got = finish(&mut b, rb, 4);
    assert_eq!(u32::from_le_bytes(got.try_into().unwrap()), 6);
    assert_eq!(b.status(), DeviceStatus::Ok);
}
