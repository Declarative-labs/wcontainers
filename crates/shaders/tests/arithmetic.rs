//! DXBC programs' arithmetic and atomic operations whose results Direct3D defines exactly:
//! `cs_arithmetic` and `cs_atomic_ops` (linux/dxbc.hlsl) run as compute on a WebGPU device (lavapipe on the build machines, decision D6 of
//! the graphics brief), its results against Direct3D's rules (the Direct3D 11.3 functional
//! specification's instructions), worked out here with Rust's own arithmetic.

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

/// The words the Linux DXBC program `name` leaves in its storage buffers, each buffer `buffers[i]`
/// at first and bound at register `u{i}`.
fn run(name: &str, buffers: &[Vec<u32>]) -> Vec<Vec<u32>> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("tests/linux/{name}.dxbc"));
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let c = convert(Source::Dxbc(&bytes), &VariantKey::default(), None)
        .unwrap_or_else(|e| panic!("{name} converts: {e}"));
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
    let made: Vec<_> = buffers
        .iter()
        .map(|words| {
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
            (buffer, size)
        })
        .collect();
    assert_eq!(
        c.reflection.bindings.len(),
        buffers.len(),
        "one binding a buffer"
    );
    let entries: Vec<BindingEntry<'_, WebGpu>> = c
        .reflection
        .bindings
        .iter()
        .map(|r| {
            assert_eq!(r.kind, SlotKind::Storage);
            let (buffer, size) = &made[r.register as usize];
            BindingEntry {
                binding: r.binding,
                stages: StageSet::COMPUTE,
                resource: BindingResource::StorageBuffer {
                    range: BufferRange {
                        buffer,
                        offset: 0,
                        size: *size,
                    },
                    writable: true,
                },
            }
        })
        .collect();
    let set = b.create_binding_set(&entries).expect("create_binding_set");
    let mut bindings = [None; MAX_BINDING_SETS];
    bindings[c.reflection.bindings[0].set as usize] = Some(&set);
    b.dispatch(&DispatchCall {
        program: &program,
        bindings,
        immediates: &[],
        groups: DispatchGroups::Direct([1, 1, 1]),
    })
    .expect("dispatch");
    made.iter()
        .map(|(buffer, size)| {
            let mut out = vec![0u8; *size as usize];
            b.read_back_now(
                &ReadSource::Buffer {
                    buffer,
                    offset: 0,
                    size: *size,
                },
                &mut out,
            )
            .expect("read_back_now");
            out.chunks_exact(4)
                .map(|w| u32::from_le_bytes(w.try_into().unwrap()))
                .collect()
        })
        .collect()
}

/// Each rounding of `round_z`, `round_ni`, `round_pi` and `round_ne` (HLSL's `trunc`, `floor`, `ceil`
/// and `round`) on -2.7, 1.3 and -2.3, where each differs from round-to-nearest in one of them; an
/// arithmetic right shift (`ishr`) of -8 and a logical one (`ushr`) of 0x80000010 by 4; the lowest
/// set bit (`firstbit_lo`) of 0x80000010, the highest bit unlike the sign (`firstbit_shi`) of -8 and
/// the highest set bit (`firstbit_hi`) of 0x80000010, each counted from bit 0 as HLSL returns them;
/// the negation (`ineg`) of 0x80000010; and `f32tof16` of 1e6, -1e6 and infinity, which Direct3D
/// rounds toward zero, so finite values past the half's range become its largest, 0x7bff and 0xfbff,
/// and only the infinity an infinity, 0x7c00.
#[test]
fn arithmetic_gives_direct3ds_exact_results() {
    let x = [-2.7f32, 1.3, -2.3];
    let n = -8i32;
    let u = 0x8000_0010u32;
    let s = 4u32;
    let mut words = vec![
        x[0].to_bits(),
        x[1].to_bits(),
        x[2].to_bits(),
        n.cast_unsigned(),
        u,
        s,
        1.0e6f32.to_bits(),
        f32::INFINITY.to_bits(),
    ];
    words.resize(29, 0);
    let got = run("cs_arithmetic", &[words]).remove(0);
    let mut want = Vec::new();
    for v in x {
        want.extend([v.trunc(), v.floor(), v.ceil(), v.round_ties_even()].map(|r| r.to_bits()));
    }
    want.extend([
        (n >> s).cast_unsigned(),
        u >> s,
        u.trailing_zeros(),
        31 - (!n).leading_zeros(),
        31 - u.leading_zeros(),
        u.wrapping_neg(),
        0x7bff,
        0xfbff,
        0x7c00,
    ]);
    assert_eq!(got[8..], want[..]);
    assert_eq!(
        want[..12]
            .iter()
            .map(|&w| f32::from_bits(w))
            .collect::<Vec<_>>(),
        [
            -2.0, -3.0, -2.0, -3.0, 1.0, 1.0, 2.0, 1.0, -2.0, -3.0, -2.0, -2.0
        ],
        "the roundings worked out"
    );
    assert_eq!(
        want[12..18],
        [0xffff_ffff, 0x0800_0001, 4, 2, 31, 0x7fff_fff0],
        "the integer results worked out"
    );
}

/// Each atomic operation on structured buffer words of signed and of unsigned integers, by the
/// instruction the compiler gives it (`imin`, `imax` compare as signed integers, `umin`, `umax` as
/// unsigned ones, whatever the buffer's element type): with a = -5 and b = 0x80000000, `imin` of 3
/// and of 7 and `imax` of -9 with a give -5, `umin` of 7 with b gives 7 and `umax` 0x80000000;
/// `imm_atomic_iadd` of b to 5 gives 0x80000005 and returns 5, `imm_atomic_exch` of b for 11 returns
/// 11, `imm_atomic_cmp_exch` of b where 9 is expected and held stores b and returns 9,
/// `imm_atomic_imin` of a into 7 returns 7; `umin` of a's bits into 4 keeps 4, `imax` of b's bits as
/// a signed integer (the least) into 1 keeps 1, `umin` of b into the signed buffer's 1 keeps 1 and
/// `umax` of a into the unsigned buffer's 4 gives a's bits.
#[test]
fn atomic_operations_compare_as_their_instruction_says() {
    let a = -5i32;
    let b = 0x8000_0000u32;
    let signed = [a, 3, -9, 7, 0, 1, 1].map(i32::cast_unsigned).to_vec();
    let unsigned = vec![b, 7, 7, 5, 0, 11, 0, 9, 0, 4, 4];
    let got = run("cs_atomic_ops", &[signed, unsigned]);
    let signed_want = [a, a, a, a, 7, 1, 1].map(i32::cast_unsigned);
    let unsigned_want = [
        b,
        7,
        b,
        b.wrapping_add(5),
        5,
        b,
        11,
        b,
        9,
        4,
        a.cast_unsigned(),
    ];
    assert_eq!(got[0], signed_want, "the signed buffer");
    assert_eq!(got[1], unsigned_want, "the unsigned buffer");
    assert_eq!(
        (signed_want[1], unsigned_want[2], unsigned_want[10]),
        (0xffff_fffb, 0x8000_0000, 0xffff_fffb),
        "worked out"
    );
}
