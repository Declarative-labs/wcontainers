//! Byte-granular buffer copies in command order (plan section 4.2): WebGPU copies, writes and clears
//! buffers in whole 4-byte words, so the words a range only partly covers are merged by a small
//! compute program (slow path `UnalignedBufferEdge`).

use wcontainers_gpu::slow::SlowPath;
use wcontainers_gpu::{Gpu, STORAGE_WORD};

use crate::{GROUP, Stream, WebGpu, with_group, with_group_of};

/// Copies bytes of `src` over bytes of `dst` in the words it touches, keeping the rest of each word:
/// invocation n takes the word `first_word + n`; each dispatch has exactly one invocation a word.
const EDGE_WGSL: &str = r#"
struct P { src_byte: u32, dst_byte: u32, size: u32, first_word: u32, p0: u32, p1: u32, p2: u32, p3: u32 }
@group(0) @binding(0) var<storage, read_write> dst: array<u32>;
@group(0) @binding(1) var<storage, read> src: array<u32>;
@group(0) @binding(2) var<uniform> p: P;

fn src_byte(a: u32) -> u32 {
    return (src[a >> 2u] >> ((a & 3u) * 8u)) & 0xffu;
}

@compute @workgroup_size(GROUP)
fn main(@builtin(global_invocation_id) id: vec3u) {
    let w = p.first_word + id.x;
    var v = dst[w];
    for (var j = 0u; j < 4u; j++) {
        let a = w * 4u + j;
        if a >= p.dst_byte && a - p.dst_byte < p.size {
            let shift = j * 8u;
            v = (v & ~(0xffu << shift)) | (src_byte(a - p.dst_byte + p.src_byte) << shift);
        }
    }
    dst[w] = v;
}
"#;

/// Where and how much a native buffer copy may move.
const ALIGN: u64 = wgpu::COPY_BUFFER_ALIGNMENT;

/// The program, made at its first use: in workgroups of [`GROUP`] invocations, and of one for the
/// words past the last whole workgroup.
pub(crate) struct EdgeProgram {
    pipeline: wgpu::ComputePipeline,
    single: wgpu::ComputePipeline,
    layout: wgpu::BindGroupLayout,
}

/// Copies `size` bytes from `src` at `src_at` to `dst` at `dst_at`, two different GPU buffers,
/// in `stream` outside a pass: natively where both ends and the size are whole words; where the
/// two offsets agree in their word, the middle natively and the edge words by the program;
/// otherwise every word by the program.
pub(crate) fn copy_bytes(
    gpu: &mut WebGpu,
    stream: Stream,
    src: &wgpu::Buffer,
    src_at: u64,
    dst: &wgpu::Buffer,
    dst_at: u64,
    size: u64,
) {
    if size == 0 {
        return;
    }
    if [src_at, dst_at, size]
        .iter()
        .all(|v| v.is_multiple_of(ALIGN))
    {
        gpu.stream(stream)
            .copy_buffer_to_buffer(src, src_at, dst, dst_at, size);
        return;
    }
    gpu.record_slow_path(SlowPath::UnalignedBufferEdge);
    if src_at % ALIGN != dst_at % ALIGN {
        merge(gpu, stream, src, src_at, dst, dst_at, size);
        return;
    }
    let head = ((ALIGN - dst_at % ALIGN) % ALIGN).min(size);
    let middle = (size - head) & !(ALIGN - 1);
    let tail = size - head - middle;
    merge(gpu, stream, src, src_at, dst, dst_at, head);
    if middle > 0 {
        gpu.stream(stream)
            .copy_buffer_to_buffer(src, src_at + head, dst, dst_at + head, middle);
    }
    merge(
        gpu,
        stream,
        src,
        src_at + head + middle,
        dst,
        dst_at + head + middle,
        tail,
    );
}

/// Runs the program over the words of `dst` the range touches, in pieces whose workgroups and
/// bound windows stay inside the device's limits.
fn merge(
    gpu: &mut WebGpu,
    stream: Stream,
    src: &wgpu::Buffer,
    src_at: u64,
    dst: &wgpu::Buffer,
    dst_at: u64,
    size: u64,
) {
    let limits = gpu.device.limits();
    let align = u64::from(limits.min_storage_buffer_offset_alignment);
    // A piece's window adds up to `align` bytes before it and a word after it, and one more
    // word may need one more workgroup.
    let piece =
        ((u64::from(limits.max_compute_workgroups_per_dimension) - 1) * GROUP * STORAGE_WORD)
            .min(limits.max_storage_buffer_binding_size - align - STORAGE_WORD)
            & !(STORAGE_WORD - 1);
    gpu.counters.edge_bytes += size;
    for (done, n) in crate::memory::pieces(size, piece) {
        gpu.counters.edge_pieces += 1;
        merge_piece(gpu, stream, src, src_at + done, dst, dst_at + done, n);
    }
}

fn merge_piece(
    gpu: &mut WebGpu,
    stream: Stream,
    src: &wgpu::Buffer,
    src_at: u64,
    dst: &wgpu::Buffer,
    dst_at: u64,
    size: u64,
) {
    if gpu.edge.is_none() {
        gpu.edge = Some(edge_program(gpu));
    }
    let align = u64::from(gpu.caps.limits.min_storage_offset_alignment);
    // Each buffer is bound from the aligned offset below the range to the word after it.
    let window = |at: u64| {
        let start = at & !(align.max(STORAGE_WORD) - 1);
        (start, (at + size).next_multiple_of(STORAGE_WORD) - start)
    };
    let (dst_start, dst_len) = window(dst_at);
    let (src_start, src_len) = window(src_at);
    let first_word = ((dst_at & !(STORAGE_WORD - 1)) - dst_start) / STORAGE_WORD;
    let words = (dst_len - first_word * STORAGE_WORD) / STORAGE_WORD;
    gpu.counters.edge_words += words;
    // Whole workgroups, then one workgroup a word for the rest: every invocation has its word.
    let whole = words / GROUP;
    let edge = gpu.edge.as_ref().expect("made above");
    let runs = [
        (edge.pipeline.clone(), first_word, whole),
        (
            edge.single.clone(),
            first_word + whole * GROUP,
            words % GROUP,
        ),
    ];
    let layout = edge.layout.clone();
    for (pipeline, first, groups) in runs {
        if groups == 0 {
            continue;
        }
        let params: Vec<u8> = [
            src_at - src_start,
            dst_at - dst_start,
            size,
            first,
            0,
            0,
            0,
            0,
        ]
        .iter()
        .flat_map(|v| (*v as u32).to_le_bytes())
        .collect();
        let uniform = gpu.device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: params.len() as u64,
            usage: wgpu::BufferUsages::UNIFORM,
            mapped_at_creation: true,
        });
        uniform
            .slice(..)
            .get_mapped_range_mut()
            .expect("a buffer mapped at creation")
            .copy_from_slice(&params);
        uniform.unmap();
        let binding = |buffer, offset, len| {
            wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                buffer,
                offset,
                size: wgpu::BufferSize::new(len),
            })
        };
        let group = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: binding(dst, dst_start, dst_len),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: binding(src, src_start, src_len),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: uniform.as_entire_binding(),
                },
            ],
        });
        let mut pass = gpu
            .stream(stream)
            .begin_compute_pass(&wgpu::ComputePassDescriptor::default());
        pass.set_pipeline(&pipeline);
        pass.set_bind_group(0, &group, &[]);
        pass.dispatch_workgroups(groups as u32, 1, 1);
    }
}

fn edge_program(gpu: &WebGpu) -> EdgeProgram {
    let module = gpu
        .device
        .create_shader_module(wgpu::ShaderModuleDescriptor {
            label: None,
            source: wgpu::ShaderSource::Wgsl(with_group(EDGE_WGSL).into()),
        });
    let single_module = gpu
        .device
        .create_shader_module(wgpu::ShaderModuleDescriptor {
            label: None,
            source: wgpu::ShaderSource::Wgsl(with_group_of(1, EDGE_WGSL).into()),
        });
    let storage = |binding, read_only| wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::COMPUTE,
        ty: wgpu::BindingType::Buffer {
            ty: wgpu::BufferBindingType::Storage { read_only },
            has_dynamic_offset: false,
            min_binding_size: None,
        },
        count: None,
    };
    let layout = gpu
        .device
        .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: None,
            entries: &[
                storage(0, false),
                storage(1, true),
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::COMPUTE,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
            ],
        });
    let pipeline_layout = gpu
        .device
        .create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: None,
            bind_group_layouts: &[Some(&layout)],
            immediate_size: 0,
        });
    let pipeline = |module| {
        gpu.device
            .create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
                label: None,
                layout: Some(&pipeline_layout),
                module,
                entry_point: None,
                compilation_options: Default::default(),
                cache: None,
            })
    };
    EdgeProgram {
        pipeline: pipeline(&module),
        single: pipeline(&single_module),
        layout,
    }
}
