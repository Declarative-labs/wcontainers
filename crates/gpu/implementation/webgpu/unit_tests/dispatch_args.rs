//! A dispatch's limits, its arguments and every value it hands its program.
//!
//! Immediates, binding sets at their indexes, dynamic offsets, workgroup counts and indirect
//! arguments, each as the interface states it.
//!
//! Needs a GPU; `WEBGPU_API` as in unit_tests/scenes.rs.

use super::draw;
use super::writes::{self, device, finish, read_buffer_back, words};

use wcontainers_gpu::{
    Gpu, MAX_BINDING_SETS,
    draw::{DispatchCall, DispatchGroups},
    error::{DeviceStatus, GpuError},
    resource::{
        BindingEntry, BindingResource, BufferDesc, BufferRange, BufferUsage, MapIntent, WriteMode,
    },
    shader::{ShaderStage, StageSet},
};
use wcontainers_gpu_webgpu::WebGpu;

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

/// A compute program of one invocation that stores the four words of its immediates in order.
const IMMEDIATES_STORED: &str = "
var<immediate> value: vec4u;
@group(0) @binding(1) var<storage, read_write> out: array<u32>;
@compute @workgroup_size(1) fn go() {
    out[0] = value.x;
    out[1] = value.y;
    out[2] = value.z;
    out[3] = value.w;
}";

/// A storage buffer of `size` bytes a program writes and a read back reads.
///
/// Every test here writes each word it reads back.
fn output(b: &mut WebGpu, size: usize) -> <WebGpu as Gpu>::Buffer {
    writes::buffer(b, size as u64, BufferUsage::STORAGE, MapIntent::Rarely)
}

/// The binding of `buffer` whole as the writable storage at `binding`, for the compute stage.
fn written<'a>(
    binding: u32,
    buffer: &'a <WebGpu as Gpu>::Buffer,
    size: u64,
) -> BindingEntry<'a, WebGpu> {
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

/// The little-endian words of `bytes`.
fn words_of(bytes: &[u8]) -> Vec<u32> {
    bytes
        .chunks(4)
        .map(|w| u32::from_le_bytes(w.try_into().unwrap()))
        .collect()
}

/// A compute program reads the immediates its dispatch set, every word at its place.
///
/// The words 7, 11, 13 and 9 come back as 7, 11, 13 and 9.
#[test]
fn a_dispatch_hands_its_program_every_immediate_word() {
    let mut b = device();
    assert!(
        b.caps().limits.immediate_bytes >= 16,
        "lavapipe and every GPU wgpu runs on give at least 16 immediate bytes"
    );
    let module = naga::front::wgsl::parse_str(IMMEDIATES_STORED).unwrap();
    let info = naga::valid::Validator::new(
        naga::valid::ValidationFlags::all(),
        naga::valid::Capabilities::IMMEDIATES,
    )
    .validate(&module)
    .unwrap();
    let s = b
        .create_shader(&wcontainers_gpu::shader::ShaderModule {
            module,
            info,
            entry_point: "go".into(),
            stage: ShaderStage::Compute,
            key: [0; 32],
        })
        .unwrap();
    let p = b
        .create_program(&wcontainers_gpu::shader::Program::Compute(&s))
        .unwrap();
    let out = output(&mut b, 16);
    let set = b.create_binding_set(&[written(1, &out, 16)]).unwrap();
    let mut bindings = [None; MAX_BINDING_SETS];
    bindings[0] = Some(&set);
    let immediates: Vec<u8> = [7u32, 11, 13, 9]
        .iter()
        .flat_map(|w| w.to_le_bytes())
        .collect();
    b.dispatch(&DispatchCall {
        program: &p,
        bindings,
        immediates: &immediates,
        groups: DispatchGroups::Direct([1, 1, 1]),
    })
    .unwrap();
    let rb = read_buffer_back(&mut b, &out, 16);
    b.submit();
    assert_eq!(words_of(&finish(&mut b, rb, 16)), [7, 11, 13, 9]);
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// Every workgroup a direct dispatch names runs once.
///
/// 2 by 3 by 4 workgroups of one invocation each write their own word, the one at x + 2y + 6z, as
/// 1 + x + 10y + 100z (WebGPU's `global_invocation_id` spans the grid the dispatch names).
#[test]
fn a_dispatch_runs_each_workgroup_of_its_grid() {
    const GRID: &str = "
@group(0) @binding(1) var<storage, read_write> out: array<u32>;
@compute @workgroup_size(1) fn go(@builtin(global_invocation_id) g: vec3u) {
    out[g.x + 2u * g.y + 6u * g.z] = 1u + g.x + 10u * g.y + 100u * g.z;
}";
    let mut b = device();
    let s = draw::shader(&mut b, GRID, "go", ShaderStage::Compute).unwrap();
    let p = b
        .create_program(&wcontainers_gpu::shader::Program::Compute(&s))
        .unwrap();
    let out = output(&mut b, 24 * 4);
    let set = b.create_binding_set(&[written(1, &out, 24 * 4)]).unwrap();
    let mut bindings = [None; MAX_BINDING_SETS];
    bindings[0] = Some(&set);
    b.dispatch(&DispatchCall {
        program: &p,
        bindings,
        immediates: &[],
        groups: DispatchGroups::Direct([2, 3, 4]),
    })
    .unwrap();
    let rb = read_buffer_back(&mut b, &out, 24 * 4);
    b.submit();
    let want = [
        1, 2, 11, 12, 21, 22, 101, 102, 111, 112, 121, 122, 201, 202, 211, 212, 221, 222, 301, 302,
        311, 312, 321, 322,
    ];
    assert_eq!(words_of(&finish(&mut b, rb, 24 * 4)), want);
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// Each binding set a dispatch names is bound at its own index.
///
/// The program copies the words of sets 1 and 2 into set 0's buffer, 5 to 8 then 30 to 33, with set
/// 3 left empty.
#[test]
fn a_dispatch_binds_each_set_at_its_index() {
    const SETS: &str = "
@group(0) @binding(1) var<storage, read_write> out: array<u32>;
@group(1) @binding(2) var<storage, read> first: array<u32>;
@group(2) @binding(3) var<storage, read> second: array<u32>;
@compute @workgroup_size(1) fn go() {
    for (var i = 0u; i < 4u; i++) {
        out[i] = first[i];
        out[4u + i] = second[i];
    }
}";
    let mut b = device();
    let s = draw::shader(&mut b, SETS, "go", ShaderStage::Compute).unwrap();
    let p = b
        .create_program(&wcontainers_gpu::shader::Program::Compute(&s))
        .unwrap();
    let out = output(&mut b, 32);
    let read = |b: &mut WebGpu, binding, first| {
        let buffer = draw::buffer(b, &words(first), BufferUsage::STORAGE).unwrap();
        let set = b
            .create_binding_set(&[BindingEntry {
                binding,
                stages: StageSet::COMPUTE,
                resource: BindingResource::StorageBuffer {
                    range: BufferRange {
                        buffer: &buffer,
                        offset: 0,
                        size: 16,
                    },
                    writable: false,
                },
            }])
            .unwrap();
        (buffer, set)
    };
    let (_first, first) = read(&mut b, 2, 5);
    let (_second, second) = read(&mut b, 3, 30);
    let set = b.create_binding_set(&[written(1, &out, 32)]).unwrap();
    b.dispatch(&DispatchCall {
        program: &p,
        bindings: [Some(&set), Some(&first), Some(&second), None],
        immediates: &[],
        groups: DispatchGroups::Direct([1, 1, 1]),
    })
    .unwrap();
    let rb = read_buffer_back(&mut b, &out, 32);
    b.submit();
    assert_eq!(
        words_of(&finish(&mut b, rb, 32)),
        [5, 6, 7, 8, 30, 31, 32, 33]
    );
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// A uniform buffer of the arena is read at its own place there and at its binding's offset.
///
/// Two such buffers, each with words 1 to 4 (the first) or 21 to 24 (the second) at byte 0 and 5 to 8
/// or 25 to 28 at the uniform offset alignment, bound from that offset, give 5 to 8 and 25 to 28 to
/// two dispatches, each writing its own buffer.
#[test]
fn a_dispatch_reads_arena_constants_at_their_dynamic_offsets() {
    const COPIED: &str = "
struct C { v: vec4u }
@group(0) @binding(0) var<uniform> c: C;
@group(0) @binding(1) var<storage, read_write> out: array<u32>;
@compute @workgroup_size(1) fn go() {
    for (var i = 0u; i < 4u; i++) {
        out[i] = c.v[i];
    }
}";
    let mut b = device();
    let s = draw::shader(&mut b, COPIED, "go", ShaderStage::Compute).unwrap();
    let p = b
        .create_program(&wcontainers_gpu::shader::Program::Compute(&s))
        .unwrap();
    let align = u64::from(b.caps().limits.min_uniform_offset_alignment);
    let constants = |b: &mut WebGpu, first: u32| {
        // Uniform alone and written often: the arena's (crate::WebGpu::create_buffer).
        let c = b
            .create_buffer(&BufferDesc {
                size: align + 16,
                usage: BufferUsage::UNIFORM,
                intent: MapIntent::Often,
            })
            .unwrap();
        b.write_buffer(&c, 0, &words(first), WriteMode::Ordered);
        b.write_buffer(&c, align, &words(first + 4), WriteMode::Ordered);
        c
    };
    let (one, two) = (constants(&mut b, 1), constants(&mut b, 21));
    let outs = [output(&mut b, 16), output(&mut b, 16)];
    let sets: Vec<_> = [&one, &two]
        .iter()
        .zip(&outs)
        .map(|(c, out)| {
            b.create_binding_set(&[
                BindingEntry {
                    binding: 0,
                    stages: StageSet::COMPUTE,
                    resource: BindingResource::UniformBuffer(BufferRange {
                        buffer: *c,
                        offset: align,
                        size: 16,
                    }),
                },
                written(1, out, 16),
            ])
            .unwrap()
        })
        .collect();
    for set in &sets {
        let mut bindings = [None; MAX_BINDING_SETS];
        bindings[0] = Some(set);
        b.dispatch(&DispatchCall {
            program: &p,
            bindings,
            immediates: &[],
            groups: DispatchGroups::Direct([1, 1, 1]),
        })
        .unwrap();
    }
    let reads = [&outs[0], &outs[1]].map(|o| read_buffer_back(&mut b, o, 16));
    b.submit();
    let [got_one, got_two] = reads.map(|rb| words_of(&finish(&mut b, rb, 16)));
    assert_eq!(got_one, [5, 6, 7, 8], "the first buffer's");
    assert_eq!(got_two, [25, 26, 27, 28], "the second buffer's");
    assert_eq!(b.status(), DeviceStatus::Ok);
}
