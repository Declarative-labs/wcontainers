//! Query sets past WebGPU's 4096 queries a set, and query results taken from one ring
//! (tests/scenes/queries.rs; the same runs in Chrome through web/check).
//!
//! Needs a GPU; `WEBGPU_API` as in unit_tests/scenes.rs.

use super::{draw, queries};

use wcontainers_gpu_webgpu::WebGpu;

fn device() -> WebGpu {
    let backends = match std::env::var("WEBGPU_API").as_deref() {
        Ok("dx12") => wgpu::Backends::DX12,
        Ok("vulkan") => wgpu::Backends::VULKAN,
        Ok("metal") => wgpu::Backends::METAL,
        _ => wgpu::Backends::PRIMARY,
    };
    let (b, adapter) = pollster::block_on(draw::device(backends)).expect("a GPU adapter");
    eprintln!("adapter: {adapter}");
    b
}

#[test]
fn query_sets_past_4096_are_paged() {
    let mut b = device();
    let line = queries::paged_sets(&mut b).unwrap();
    eprintln!("{line}");
}

#[test]
fn query_results_are_taken_from_one_ring() {
    let mut b = device();
    let line = queries::results_ring(&mut b, 20).unwrap();
    eprintln!("{line}");
}

/// The program adding carried query slots into resolved results (memory.rs `query_sum_wgsl`), run
/// alone on chosen words: each pair adds its spare slot's 64-bit count into its place's, with the
/// carry out of the low word, or replaces the place's count where the slot has `REPLACE` (slot 0
/// itself too); two pairs of one place add in order; a sum past 64 bits wraps.
#[test]
fn carried_query_counts_add_with_their_carry_or_replace() {
    use crate::memory::{REPLACE, query_sum_wgsl};
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};
    use wgpu::util::DeviceExt;
    let b = device();
    let sums: [u64; 4] = [0x5_ffff_fff0, 0x1_0000_0007, 0xc8_0000_0064, 0x9_0000_0009];
    let spare: [u64; 3] = [0x2_0000_0020, 3, u64::MAX];
    // Place 0 carries out of its low word; place 1 is replaced by slot 0 (the slot word is
    // `REPLACE` exactly); place 2 adds two slots in order; place 3 is replaced, then wraps.
    let pairs: [(u32, u32); 6] = [
        (0, 0),
        (1, REPLACE),
        (2, 1),
        (2, 0),
        (3, 2 | REPLACE),
        (3, 2),
    ];
    let mut want = sums;
    for &(place, slot) in &pairs {
        let count = spare[(slot & !REPLACE) as usize];
        let at = &mut want[place as usize];
        *at = if slot >= REPLACE {
            count
        } else {
            at.wrapping_add(count)
        };
    }
    assert_eq!(
        want,
        [0x8_0000_0010, 0x2_0000_0020, 0xca_0000_0087, u64::MAX - 1]
    );
    let words = |v: &[u64]| -> Vec<u8> {
        v.iter()
            .flat_map(|w| [*w as u32, (*w >> 32) as u32])
            .flat_map(u32::to_le_bytes)
            .collect()
    };
    let buffer = |bytes: &[u8], usage| {
        b.device
            .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: None,
                contents: bytes,
                usage,
            })
    };
    let storage = wgpu::BufferUsages::STORAGE;
    let sums_buffer = buffer(&words(&sums), storage | wgpu::BufferUsages::COPY_SRC);
    let spare_buffer = buffer(&words(&spare), storage);
    let pair_bytes: Vec<u8> = pairs
        .iter()
        .flat_map(|&(a, s)| [a, s])
        .flat_map(u32::to_le_bytes)
        .collect();
    let pairs_buffer = buffer(&pair_bytes, storage);
    let module = b.device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: None,
        source: wgpu::ShaderSource::Wgsl(query_sum_wgsl().into()),
    });
    let pipeline = b
        .device
        .create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: None,
            layout: None,
            module: &module,
            entry_point: None,
            compilation_options: Default::default(),
            cache: None,
        });
    let group = b.device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: None,
        layout: &pipeline.get_bind_group_layout(0),
        entries: &[&sums_buffer, &spare_buffer, &pairs_buffer]
            .iter()
            .enumerate()
            .map(|(i, buffer)| wgpu::BindGroupEntry {
                binding: i as u32,
                resource: buffer.as_entire_binding(),
            })
            .collect::<Vec<_>>(),
    });
    let read = b.device.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size: 32,
        usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    let mut encoder = b.device.create_command_encoder(&Default::default());
    {
        let mut pass = encoder.begin_compute_pass(&Default::default());
        pass.set_pipeline(&pipeline);
        pass.set_bind_group(0, &group, &[]);
        pass.dispatch_workgroups(1, 1, 1);
    }
    encoder.copy_buffer_to_buffer(&sums_buffer, 0, &read, 0, 32);
    let index = b.queue.submit([encoder.finish()]);
    let mapped = Arc::new(AtomicBool::new(false));
    let flag = mapped.clone();
    read.slice(..).map_async(wgpu::MapMode::Read, move |_| {
        flag.store(true, Ordering::Release);
    });
    crate::wait::until(&b.device, Some(index), || mapped.load(Ordering::Acquire));
    let got = read
        .slice(..)
        .get_mapped_range()
        .expect("the read buffer maps")
        .to_vec();
    assert_eq!(got, words(&want));
}
