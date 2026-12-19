//! Linux-built DXBC compute programs (linux/dxbc.hlsl) whose results Direct3D defines exactly, run on
//! a WebGPU device (lavapipe on the build machines, decision D6 of the graphics brief), against
//! Direct3D's rules (the Direct3D 11.3 functional specification's instructions and HLSL's structured
//! buffers), worked out here with Rust's own arithmetic: `cs_arithmetic`, `cs_atomic_ops` and
//! `cs_components`.

#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;
use wcontainers_gpu::{
    Gpu, MAX_BINDING_SETS, StandaloneGpu, draw::DispatchCall, draw::DispatchGroups, format::Format,
    reflect::HELPER_SET, reflect::HelperValue, reflect::SlotKind, reflect::VariantKey,
    resource::BindingEntry, resource::BindingResource, resource::BufferDesc, resource::BufferRange,
    resource::BufferUsage, resource::MapIntent, resource::ReadSource, resource::WriteMode,
    shader::Program, shader::StageSet, slow::SlowPath,
};
use wcontainers_gpu_webgpu::{WebGpu, WebGpuConfig};
use wcontainers_shaders::{Source, convert};

/// The words the Linux DXBC program `name` leaves in its storage buffers, each buffer `buffers[i]`
/// at first and bound at register `u{i}`, dispatched as one group.
fn run(name: &str, buffers: &[Vec<u32>]) -> Vec<Vec<u32>> {
    run_in_groups(name, buffers, [1, 1, 1])
}

/// [`run`], dispatched as `groups` groups.
fn run_in_groups(name: &str, buffers: &[Vec<u32>], groups: [u32; 3]) -> Vec<Vec<u32>> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("tests/linux/{name}.dxbc"));
    run_program(&path, buffers, &[], groups)
}

/// The words the DXBC program at `path` leaves in its storage buffers and its views' counters,
/// dispatched as `groups` groups: each buffer `buffers[i]` at first and bound at register `u{i}`,
/// and each counter of `counters` (its view's register, its value at first) after them, one word
/// each, in the order of `counters`.
fn run_program(
    path: &Path,
    buffers: &[Vec<u32>],
    counters: &[(u32, u32)],
    groups: [u32; 3],
) -> Vec<Vec<u32>> {
    let name = path.display();
    let bytes = std::fs::read(path).unwrap_or_else(|e| panic!("{name}: {e}"));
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
        .cloned()
        .chain(counters.iter().map(|&(_, n)| vec![n]))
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
        made.len(),
        "one binding a buffer and a counter"
    );
    let entries: Vec<BindingEntry<'_, WebGpu>> = c
        .reflection
        .bindings
        .iter()
        .map(|r| {
            let at = match r.kind {
                SlotKind::Storage => r.register as usize,
                SlotKind::Counter => {
                    let j = counters
                        .iter()
                        .position(|&(register, _)| register == r.register)
                        .unwrap_or_else(|| panic!("{name}: no counter at u{}", r.register));
                    buffers.len() + j
                }
                kind => panic!("{name}: a binding of kind {kind:?}"),
            };
            let (buffer, size) = &made[at];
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
        groups: DispatchGroups::Direct(groups),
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
            out.as_chunks::<4>()
                .0
                .iter()
                .map(|w| u32::from_le_bytes(*w))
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

/// Parts of structured buffer elements, as HLSL reads and writes them: with `parts` elements of a
/// float4, a uint2 and a float (seven words) and `quads` elements of a float4, and i = 1 read from
/// `parts[0].w.x`, the program copies `quads[i].yz` into `quads[2].yz`, `quads[0].xy` into
/// `quads[3].zw`, composes `quads[4]` of `parts[i].v.w`, `parts[i].s`, `parts[i].w.y`'s bits and
/// `quads[i].w`, copies `quads[i].xyz` into `parts[2].v.yzw`, writes i into `parts[2].w.y` and
/// `quads[0].z` into `parts[2].s`, and `quads[i].z` into `quads[i + 4].x`; every other word stays.
#[test]
fn structured_buffer_parts_are_read_and_written_in_place() {
    let f = f32::to_bits;
    let mut parts = vec![0u32; 21];
    parts[4] = 1;
    parts[7..14].copy_from_slice(&[f(10.0), f(11.0), f(12.0), f(13.0), 14, 0x4180_0000, f(15.0)]);
    let mut quads = vec![0u32; 24];
    for (w, v) in quads.iter_mut().take(8).zip(1u32..) {
        *w = f(v as f32);
    }
    let got = run("cs_components", &[parts.clone(), quads.clone()]);
    // The same writes on the words, element e's word k at e * stride + k.
    let (p, q) = (
        |e: usize, k: usize| e * 7 + k,
        |e: usize, k: usize| e * 4 + k,
    );
    let i = parts[p(0, 4)] as usize;
    quads[q(2, 1)] = quads[q(i, 1)];
    quads[q(2, 2)] = quads[q(i, 2)];
    quads[q(3, 2)] = quads[q(0, 0)];
    quads[q(3, 3)] = quads[q(0, 1)];
    let composed = [
        parts[p(i, 3)],
        parts[p(i, 6)],
        parts[p(i, 5)],
        quads[q(i, 3)],
    ];
    quads[q(4, 0)..q(5, 0)].copy_from_slice(&composed);
    for k in 0..3 {
        parts[p(2, 1 + k)] = quads[q(i, k)];
    }
    parts[p(2, 5)] = i as u32;
    parts[p(2, 6)] = quads[q(0, 2)];
    quads[q(i + 4, 0)] = quads[q(i, 2)];
    assert_eq!(got[0], parts, "parts");
    assert_eq!(got[1], quads, "quads");
    assert_eq!(
        (&got[1][q(2, 0)..q(6, 0)], &got[0][p(2, 0)..p(3, 0)]),
        (
            &[
                0,
                f(6.0),
                f(7.0),
                0,
                0,
                0,
                f(1.0),
                f(2.0),
                f(13.0),
                f(15.0),
                0x4180_0000,
                f(8.0),
                f(7.0),
                0,
                0,
                0
            ][..],
            &[0, f(5.0), f(6.0), f(7.0), 0, 1, f(3.0)][..]
        ),
        "worked out"
    );
}

/// Atomic operations on group shared words compare as their instruction says too: with
/// b = 0x80000000, `umin` of b into 1 keeps 1, `umax` of b into 4 gives b, and `imin` of b's bits as
/// a signed integer (the least) into 7 gives them; the words are copied out after a barrier.
#[test]
fn group_shared_atomic_operations_compare_as_their_instruction_says() {
    let b = 0x8000_0000u32;
    let got = run("cs_shared_atomics", &[vec![1, 4, 7, b, 0, 0, 0]]).remove(0);
    assert_eq!(got, [1, 4, 7, b, 1, b, i32::MIN.cast_unsigned()]);
}

/// Whether the conversion of the Linux DXBC program `name` makes an atomic compare-exchange loop, and
/// how many loops its functions hold.
fn loops(name: &str) -> (bool, usize) {
    fn count(block: &naga::Block) -> usize {
        block
            .iter()
            .map(|s| match s {
                naga::Statement::Loop {
                    body, continuing, ..
                } => 1 + count(body) + count(continuing),
                naga::Statement::If { accept, reject, .. } => count(accept) + count(reject),
                naga::Statement::Block(b) => count(b),
                naga::Statement::Switch { cases, .. } => cases.iter().map(|c| count(&c.body)).sum(),
                _ => 0,
            })
            .sum()
    }
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("tests/linux/{name}.dxbc"));
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let c = convert(Source::Dxbc(&bytes), &VariantKey::default(), None)
        .unwrap_or_else(|e| panic!("{name} converts: {e}"));
    let m = &c.modules[0].module;
    let n = m
        .functions
        .iter()
        .map(|(_, f)| count(&f.body))
        .chain(m.entry_points.iter().map(|e| count(&e.function.body)))
        .sum();
    (
        c.reflection
            .slow_paths
            .contains(&SlowPath::AtomicExchangeLoop),
        n,
    )
}

/// A buffer's words take the signedness of the minimums and maximums done on them, unsigned where
/// it takes both, so that only the signed ones on a buffer taking both need a compare-exchange loop:
/// `cs_extremes_apart`, with signed ones alone on one buffer and unsigned ones alone on another,
/// needs none and gives -5 for `imin` of -5 into 3 and `imax` into -9, 7 for `umin` of 0x80000000
/// into 7 and 0x80000000 for `umax`; `cs_atomic_ops`, whose signed buffer takes four signed ones and
/// one unsigned one, needs four, one for each signed one; `cs_shared_atomics`, whose group shared
/// words take two unsigned ones and one signed one, needs one.
#[test]
fn only_memory_taking_both_signednesses_loops() {
    let b = 0x8000_0000u32;
    let got = run(
        "cs_extremes_apart",
        &[
            [-5i32, 3, -9].map(i32::cast_unsigned).to_vec(),
            vec![b, 7, 7],
        ],
    );
    assert_eq!(
        got,
        [
            [-5i32, -5, -5].map(i32::cast_unsigned).to_vec(),
            vec![b, 7, b]
        ]
    );
    assert_eq!(
        ["cs_extremes_apart", "cs_atomic_ops", "cs_shared_atomics"].map(loops),
        [(false, 0), (true, 4), (true, 1)]
    );
}

/// The words of a 2D storage texture of 32-bit texels in `format` after the Linux DXBC program `name` reads and
/// writes it through a buffer of its texels (`VariantKey::texels_through_buffer`), the buffer holding
/// `texels` at first in `layout` (`HelperValue::TexelLayout`: row pitch, rows per layer, width,
/// height, layers).
fn run_through(name: &str, format: Format, texels: &[u32], layout: [u32; 5]) -> Vec<u32> {
    run_through_source(name, Source::Dxbc(&program(name)), format, texels, layout)
}

/// The bytes of the Linux DXBC program `name`.
fn program(name: &str) -> Vec<u8> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("tests/linux/{name}.dxbc"));
    std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// [`run_through`] of the program `source` (named `name` in messages), DXBC or DXIL.
fn run_through_source(
    name: &str,
    source: Source<'_>,
    format: Format,
    texels: &[u32],
    layout: [u32; 5],
) -> Vec<u32> {
    let key = VariantKey {
        texels_through_buffer: 1,
        storage_formats: vec![(0, format)],
        ..Default::default()
    };
    let c = convert(source, &key, None).unwrap_or_else(|e| panic!("{name} converts: {e}"));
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
    let make = |b: &mut WebGpu, words: &[u32], usage: BufferUsage| {
        let bytes: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
        let buffer = b
            .create_buffer(&BufferDesc {
                size: bytes.len() as u64,
                usage: usage | BufferUsage::COPY_SRC | BufferUsage::COPY_DST,
                intent: MapIntent::Rarely,
            })
            .expect("create_buffer");
        b.write_buffer(&buffer, 0, &bytes, WriteMode::Ordered);
        buffer
    };
    let texel_buffer = make(&mut b, texels, BufferUsage::STORAGE);
    let mut helpers = vec![0u32; c.reflection.helper_size as usize / 4];
    for h in &c.reflection.helpers {
        assert_eq!(h.value, HelperValue::TexelLayout { slot: 0 });
        let at = h.offset as usize / 4;
        helpers[at..at + 5].copy_from_slice(&layout);
    }
    let helper_buffer = make(&mut b, &helpers, BufferUsage::UNIFORM);
    let [r] = &c.reflection.bindings[..] else {
        panic!("one binding: {:?}", c.reflection.bindings);
    };
    let size = (texels.len() * 4) as u64;
    let set = b
        .create_binding_set(&[BindingEntry {
            binding: r.binding,
            stages: StageSet::COMPUTE,
            resource: BindingResource::StorageBuffer {
                range: BufferRange {
                    buffer: &texel_buffer,
                    offset: 0,
                    size,
                },
                writable: true,
            },
        }])
        .expect("create_binding_set");
    let helper_set = b
        .create_binding_set(&[BindingEntry {
            binding: wcontainers_gpu::shader::ShaderStage::Compute.helper_binding(),
            stages: StageSet::COMPUTE,
            resource: BindingResource::UniformBuffer(BufferRange {
                buffer: &helper_buffer,
                offset: 0,
                size: (helpers.len() * 4) as u64,
            }),
        }])
        .expect("create_binding_set");
    let mut bindings = [None; MAX_BINDING_SETS];
    bindings[r.set as usize] = Some(&set);
    bindings[HELPER_SET as usize] = Some(&helper_set);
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
            buffer: &texel_buffer,
            offset: 0,
            size,
        },
        &mut out,
    )
    .expect("read_back_now");
    out.as_chunks::<4>()
        .0
        .iter()
        .map(|w| u32::from_le_bytes(*w))
        .collect()
}

/// A storage texture read through a buffer of its texels takes texel (x, y) at x + y * pitch, reads
/// zero outside its view and takes no write there: in a 4 by 4 view laid out with a row pitch of 6 and
/// 5 rows, every word seeded 100 + its place, (2, 1) takes (1, 2)'s value plus one, (3, 3) takes the
/// value outside at (9, 0) plus 7, and the write of 99 to (5, 1), inside the buffer's padding but
/// outside the view, is dropped.
#[test]
fn a_storage_texture_through_its_buffer_reads_and_writes_its_own_texels() {
    let (pitch, rows) = (6u32, 5u32);
    let seeded: Vec<u32> = (0..pitch * rows).map(|i| 100 + i).collect();
    let got = run_through(
        "cs_through_2d",
        Format::R32Uint,
        &seeded,
        [pitch, rows, 4, 4, 1],
    );
    let at = |x: u32, y: u32| (x + y * pitch) as usize;
    let mut want = seeded.clone();
    want[at(2, 1)] = seeded[at(1, 2)] + 1;
    want[at(3, 3)] = 7;
    assert_eq!(got, want);
    assert_eq!((want[8], want[21], want[11]), (114, 7, 111), "worked out");
}

/// A storage texture of 16-bit texels through its buffer packs two texels to a word and writes each
/// texel alone: `cs_through_2d` as above, in a view of `R16Uint` texels laid out with a row pitch of 6
/// and 5 rows, every texel seeded 100 + its place; each word holds texel 2k in its low half and 2k + 1
/// in its high half, and a write keeps the other half.
#[test]
fn a_storage_texture_of_sixteen_bit_texels_through_its_buffer_keeps_their_neighbours() {
    let (pitch, rows) = (6u32, 5u32);
    let seeded: Vec<u32> = (0..pitch * rows).map(|i| 100 + i).collect();
    let pack = |texels: &[u32]| -> Vec<u32> {
        texels
            .chunks(2)
            .map(|pair| pair[0] | (pair[1] << 16))
            .collect()
    };
    let got = run_through(
        "cs_through_2d",
        Format::R16Uint,
        &pack(&seeded),
        [pitch, rows, 4, 4, 1],
    );
    let at = |x: u32, y: u32| (x + y * pitch) as usize;
    let mut want = seeded.clone();
    want[at(2, 1)] = seeded[at(1, 2)] + 1;
    want[at(3, 3)] = 7;
    assert_eq!((want[8], want[21]), (114, 7), "worked out");
    assert_eq!(got, pack(&want));
}

/// A float texel written through the buffer is the value's own bits: in a 2 by 2 view of 32-bit
/// floats laid out tightly, (1, 1) takes twice (0, 0)'s 1.5, 3.0, and the rest stay.
#[test]
fn a_float_storage_texture_through_its_buffer_takes_its_values_bits() {
    let seeded = [1.5f32, 5.0, 6.0, 7.0].map(f32::to_bits).to_vec();
    let got = run_through(
        "cs_through_float",
        Format::R32Float,
        &seeded,
        [2, 2, 2, 2, 1],
    );
    assert_eq!(got, [1.5f32, 5.0, 6.0, 3.0].map(f32::to_bits));
}

/// A storage texture taking atomic operations through its buffer stores a plain write as one too,
/// whole: in a 2 by 2 view of unsigned words seeded 10, 20, 30, 40, (0, 0) takes an atomic
/// addition of 5 and (1, 0) the store of 9; of signed words, -5 and -9; the rest stay.
#[test]
fn a_storage_texture_taking_atomics_through_its_buffer_keeps_its_stores() {
    let seeded = vec![10, 20, 30, 40];
    let unsigned = run_through(
        "cs_through_atomic",
        Format::R32Uint,
        &seeded,
        [2, 2, 2, 2, 1],
    );
    assert_eq!(unsigned, [15, 9, 30, 40]);
    let signed = run_through(
        "cs_through_signed",
        Format::R32Sint,
        &seeded,
        [2, 2, 2, 2, 1],
    );
    assert_eq!(signed, [5, (-9i32).cast_unsigned(), 30, 40]);
}

/// A vector constant holding infinities keeps them: (inf, -inf) added to (1.5, 2.5) is (inf, -inf).
#[test]
fn a_vector_constant_keeps_its_infinities() {
    let got = run(
        "cs_infinite_vector",
        &[[0.0f32, 0.0, 1.5, 2.5].map(f32::to_bits).to_vec()],
    );
    assert_eq!(
        got[0],
        [f32::INFINITY, f32::NEG_INFINITY, 1.5, 2.5].map(f32::to_bits)
    );
}

/// Branches one after another are not nested: 140 of them, more than the nesting limit of 128,
/// lower, and only the one word 0 chooses adds its number to word 1: 137 to 1000, and 0 to 5.
#[test]
fn branches_one_after_another_take_no_nesting() {
    assert_eq!(run("cs_many_branches", &[vec![137, 1000]]), [[137, 1137]]);
    assert_eq!(run("cs_many_branches", &[vec![0, 5]]), [[0, 5]]);
}

/// Group shared structures of members of several types take no atomic operation, which the common
/// form has only on a word of its own: `cs_struct_atomic`, adding to the word of a structure of a
/// word and a float, is refused by name.
#[test]
fn an_atomic_on_a_group_shared_structure_is_refused() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/linux/cs_struct_atomic.dxbc");
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    assert_eq!(
        convert(Source::Dxbc(&bytes), &VariantKey::default(), None).err(),
        Some(wcontainers_shaders::ConvertError::Unsupported(
            wcontainers_shaders::refusal::STRUCT_ATOMIC
        ))
    );
}

/// Group shared structures read and write each member, and each component of a vector member, as
/// HLSL names it: `cs_struct_vector`, with words 10, 3.0 and 5.0, stores word 0 and the float2
/// (3.0, 5.0) in structure 0, then 7.0 into the second component of structure 10 & 1 = 0, and
/// writes 10 + 3 + 7 * 100 = 713 to word 3.
#[test]
fn a_group_shared_structures_vector_member_takes_each_component() {
    let words = vec![10, 3.0f32.to_bits(), 5.0f32.to_bits(), 0];
    assert_eq!(
        run("cs_struct_vector", std::slice::from_ref(&words)),
        [[10, words[1], words[2], 713]]
    );
}

/// A compute program's invocations read each of Direct3D's four places as it defines them, and the
/// group's size is reflected in its order: `cs_thread_ids`, of 4 by 2 by 3 invocations dispatched as
/// 2 by 2 by 2 groups (every side of each above 1 and the group's three sides apart), writes two
/// words at twice its place in the dispatch ((z * 4 + y) * 8 + x): x | y << 4 | z << 8 of its place
/// in the group (`SV_GroupThreadID`), x << 12 | y << 16 | z << 20 of its group (`SV_GroupID`) and
/// its index in the group (`SV_GroupIndex`, (z * 2 + y) * 4 + x of its place in the group) << 24,
/// then x | y << 8 | z << 16 of its place in the dispatch (`SV_DispatchThreadID`, the group times
/// the group's size plus the place in the group).
#[test]
fn a_compute_programs_invocations_read_their_place_in_the_group() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/linux/cs_thread_ids.dxbc");
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let c = convert(Source::Dxbc(&bytes), &VariantKey::default(), None).expect("converts");
    let size = [4u32, 2, 3];
    let groups = [2u32, 2, 2];
    assert_eq!(
        c.reflection.extras,
        wcontainers_gpu::reflect::StageExtras::Compute {
            workgroup_size: size
        }
    );
    let mut want = vec![0u32; 2 * 8 * 4 * 6];
    for group in places_of_box(groups) {
        for local in places_of_box(size) {
            let global: Vec<u32> = (0..3).map(|i| group[i] * size[i] + local[i]).collect();
            let at = (((global[2] * 4 + global[1]) * 8 + global[0]) * 2) as usize;
            let index = (local[2] * size[1] + local[1]) * size[0] + local[0];
            want[at] = local[0]
                | local[1] << 4
                | local[2] << 8
                | group[0] << 12
                | group[1] << 16
                | group[2] << 20
                | index << 24;
            want[at + 1] = global[0] | global[1] << 8 | global[2] << 16;
        }
    }
    assert_eq!(
        run_in_groups("cs_thread_ids", &[vec![0xdead_beef; want.len()]], groups),
        [want]
    );
}

/// Every place `[x, y, z]` of a box of `sides`, x fastest.
fn places_of_box(sides: [u32; 3]) -> impl Iterator<Item = [u32; 3]> {
    (0..sides[2])
        .flat_map(move |z| (0..sides[1]).flat_map(move |y| (0..sides[0]).map(move |x| [x, y, z])))
}

/// A view's counter taken back (`imm_atomic_consume`, HLSL's `DecrementCounter`), which Direct3D
/// defines as the count after the decrement: `cs_decrement` (tests/own/compute.hlsl), 32 invocations
/// on a counter of 32, each adds 2 at the place it is given, so the places 31 down to 0 are each
/// given once, every word of the buffer gains 2 and the counter ends at 0.
#[test]
fn a_counter_taken_back_gives_each_place_below_it_once() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/own/cs_decrement.dxbc");
    let words: Vec<u32> = (0..32).map(|i| 100 + i).collect();
    let got = run_program(&path, std::slice::from_ref(&words), &[(0, 32)], [1, 1, 1]);
    let want: Vec<u32> = words.iter().map(|w| w + 2).collect();
    assert_eq!(got, [want, vec![0]]);
}

/// Views' counters taken, taken back and appended to, as Direct3D defines them: `cs_atomics`
/// (tests/own/compute.hlsl), one group of 64 invocations, each takes a place of `slots` (u2) from
/// its counter (`imm_atomic_alloc`, the count before the increment) and marks it, consumes one value
/// of u4 (`imm_atomic_consume`, the count after the decrement) and appends it times 3 plus 1 to u3.
/// From counters of 0, 0 and 64: the places 0 to 63 of `slots` are each marked, the counters end
/// at 64, 64 and 0, and u3 holds each of u4's 64 values, so changed, once, in some order.
#[test]
fn counters_taken_taken_back_and_appended_to_give_each_place_once() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/own/cs_atomics.dxbc");
    let consumed: Vec<u32> = (0..64).map(|i| 1000 + 7 * i).collect();
    let buffers = [
        vec![0; 1104],
        vec![0; 3],
        vec![0; 80],
        vec![0; 80],
        consumed.clone(),
    ];
    let got = run_program(&path, &buffers, &[(2, 0), (3, 0), (4, 64)], [1, 1, 1]);
    let mut slots = vec![0; 80];
    slots[..64].fill(1);
    assert_eq!(got[2], slots, "slots");
    assert_eq!(got[5..], [vec![64], vec![64], vec![0]], "counters");
    let mut appended = got[3][..64].to_vec();
    appended.sort_unstable();
    let want: Vec<u32> = consumed.iter().map(|c| c * 3 + 1).collect();
    assert_eq!(appended, want, "appended");
    assert_eq!(got[3][64..], [0; 16], "appended past the count");
}

/// A float unequal to itself, which only a NaN is (IEEE 754's comparison, Direct3D's `ne`), on eight
/// words read as floats: both quiet NaNs' signs, a signalling NaN, both infinities, a negative and a
/// positive number and the negative smallest subnormal. Only the NaNs give 1, whatever their sign.
#[test]
fn is_nan_is_true_of_nans_of_either_sign_only() {
    let inputs = [
        0x7fc0_0000u32,
        0xffc0_0000,
        0x7f80_0001,
        f32::INFINITY.to_bits(),
        f32::NEG_INFINITY.to_bits(),
        (-1.5f32).to_bits(),
        2.5f32.to_bits(),
        0x8000_0001,
    ];
    let want: Vec<u32> = inputs
        .iter()
        .map(|w| u32::from(f32::from_bits(*w).is_nan()))
        .collect();
    assert_eq!(want, [1, 1, 1, 0, 0, 0, 0, 0]);
    let got = run("cs_is_nan", &[inputs.to_vec(), vec![0xdead_beef; 8]]);
    assert_eq!(got[1], want);
}

/// Two floats unequal, as Direct3D's `ne` defines it (unordered: true where either is a NaN), on
/// eight pairs of words read as floats: a NaN beside a number on either side, two NaNs of the same
/// bits, two different numbers, two equal numbers, both zeros, two equal infinities and the two
/// infinities (IEEE 754's unordered `!=` gives the same). `cs_not_equal` writes the comparison
/// through a branch at the pair's place and through a logical and (with word 8 of the left side,
/// 8, so the other side is true) at eight past it; the operands are two different registers, so no
/// rewrite folds the comparison into a NaN test.
#[test]
fn not_equal_is_true_where_either_side_is_a_nan() {
    let nan = 0x7fc0_0000u32;
    let pairs = [
        (nan, 1.0f32.to_bits()),
        (2.0f32.to_bits(), 0xffc0_0001),
        (nan, nan),
        (1.0f32.to_bits(), 2.0f32.to_bits()),
        (3.5f32.to_bits(), 3.5f32.to_bits()),
        (0.0f32.to_bits(), (-0.0f32).to_bits()),
        (f32::INFINITY.to_bits(), f32::INFINITY.to_bits()),
        (f32::NEG_INFINITY.to_bits(), f32::INFINITY.to_bits()),
    ];
    let want = [1u32, 1, 1, 1, 0, 0, 0, 1];
    let ieee: Vec<u32> = pairs
        .iter()
        .map(|&(l, r)| u32::from(f32::from_bits(l) != f32::from_bits(r)))
        .collect();
    assert_eq!(ieee, want);
    let mut left: Vec<u32> = pairs.iter().map(|p| p.0).collect();
    left.push(8);
    let right: Vec<u32> = pairs.iter().map(|p| p.1).collect();
    let got = run("cs_not_equal", &[left, right, vec![0; 16]]);
    assert_eq!(got[2], [want, want].concat());
}

/// Each of Direct3D's six barriers becomes the common form's barrier of the same memory and the same
/// waiting, in order: `cs_barriers` calls `GroupMemoryBarrier` (group shared memory), then
/// `DeviceMemoryBarrier` (views: buffers and textures), `AllMemoryBarrier` (both), and each again
/// `WithGroupSync`, which also waits for every invocation of the group. The program's stores between
/// them land as written.
#[test]
fn each_barrier_orders_its_memory_and_waits_only_when_synchronised() {
    use naga::{Barrier, Block, Statement};
    fn barriers(block: &Block, out: &mut Vec<(bool, Barrier)>) {
        for s in block.iter() {
            match s {
                Statement::ControlBarrier(f) => out.push((true, *f)),
                Statement::MemoryBarrier(f) => out.push((false, *f)),
                Statement::Block(b) => barriers(b, out),
                Statement::If { accept, reject, .. } => {
                    barriers(accept, out);
                    barriers(reject, out);
                }
                Statement::Loop {
                    body, continuing, ..
                } => {
                    barriers(body, out);
                    barriers(continuing, out);
                }
                Statement::Switch { cases, .. } => {
                    for c in cases {
                        barriers(&c.body, out);
                    }
                }
                _ => {}
            }
        }
    }
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/linux/cs_barriers.dxbc");
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let c = convert(Source::Dxbc(&bytes), &VariantKey::default(), None).expect("converts");
    let module = &c.modules[0].module;
    let mut got = Vec::new();
    for (_, f) in module.functions.iter() {
        barriers(&f.body, &mut got);
    }
    for e in &module.entry_points {
        barriers(&e.function.body, &mut got);
    }
    let group = Barrier::WORK_GROUP;
    let views = Barrier::STORAGE | Barrier::TEXTURE;
    let all = group | views;
    assert_eq!(
        got,
        [
            (false, group),
            (false, views),
            (false, all),
            (true, group),
            (true, views),
            (true, all)
        ]
    );
    let mut want = vec![0u32; 24];
    want[..4].fill(1);
    want[4..8].fill(2);
    want[8..12].fill(3);
    want[12..16].fill(4);
    want[16..20].fill(5);
    for (i, w) in want[20..].iter_mut().enumerate() {
        *w = 3 - i as u32;
    }
    assert_eq!(run("cs_barriers", &[vec![0xdead_beef; 24]]), [want]);
}

/// Atomic operations that only read or only write give Direct3D's results: `cs_atomic_forms` adds 0
/// to word 0 and or-s 0 into word 1 (each giving the word as it was), ands 0 into word 2 (which
/// leaves 0) and exchanges 77 into word 3 with the old value unused, then adds 0 to a group shared
/// word copied from word 4. Words 0, 1 and 4 keep their values.
#[test]
fn atomics_that_only_read_or_only_write_keep_their_meaning() {
    let words = vec![10, 20, 30, 40, 50];
    let got = run("cs_atomic_forms", &[words, vec![0xdead_beef; 3]]);
    assert_eq!(got, [vec![10, 20, 0, 77, 50], vec![10, 20, 50]]);
}

/// Atomic operations that only read or only write a typed view taking atomics through a buffer of its
/// texels give Direct3D's results: in a 2 by 2 view of unsigned words seeded 10, 20, 30, 40,
/// `cs_through_forms` adds 0 to (0, 0) and stores the old value plus one at (0, 1), and exchanges 77
/// into (1, 0) with the old value unused; (0, 0) and (1, 1) keep their values. The same program with
/// its view's return type made SINT (bound as `R32Sint`) or FLOAT (as `R32Float`) moves the same
/// bits.
#[test]
fn typed_atomics_that_only_read_or_only_write_keep_their_meaning() {
    for (ret, format) in [
        (UINT, Format::R32Uint),
        (SINT, Format::R32Sint),
        (FLOAT, Format::R32Float),
    ] {
        let got = run_through_source(
            &format!("cs_through_forms as {format:?}"),
            Source::Dxbc(&with_view_return("cs_through_forms", ret)),
            format,
            &[10, 20, 30, 40],
            [2, 2, 2, 2, 1],
        );
        assert_eq!(got, [10, 77, 11, 40], "{format:?}");
    }
}

/// A typed view's atomic operations give the texel's value before them: in a 2 by 2 view seeded 10,
/// 20, 30, 40, `cs_through_old_values` adds 5 to (0, 0), which gives 10, stored plus one at (0, 1);
/// and compare-exchanges 99 into (1, 0) where 20 is expected and held, which gives 20, stored plus
/// two at (1, 1). The same program with its view's return type made FLOAT (0x5555), bound as
/// `R32Float`, exchanges the texels' bits as words, so its texels' bits are the same.
#[test]
fn typed_atomics_give_the_texels_old_value() {
    let seeded = [10, 20, 30, 40];
    let want = [10 + 5, 99, 10 + 1, 20 + 2];
    let got = run_through(
        "cs_through_old_values",
        Format::R32Uint,
        &seeded,
        [2, 2, 2, 2, 1],
    );
    assert_eq!(got, want);
    let got = run_through_source(
        "cs_through_old_values as float",
        Source::Dxbc(&with_view_return("cs_through_old_values", FLOAT)),
        Format::R32Float,
        &seeded,
        [2, 2, 2, 2, 1],
    );
    assert_eq!(got, want);
}

/// Direct3D takes typed atomics only on views of one 32-bit component, so every atomic form on a view
/// of another format is refused by name, the forms that only read or only write too: `cs_through_forms`
/// (an atomic read and an atomic write) and `cs_through_old_values` (an addition and a
/// compare-exchange), each through a buffer of its texels bound as `Rgba8Uint` and as `Rg16Uint`,
/// whose texels are 32 bits of four and of two components, and as `R16Uint` and `R8Uint`, whose
/// texels are one component of 16 and of 8 bits.
#[test]
fn typed_atomics_on_a_format_other_than_one_32_bit_component_are_refused_by_name() {
    use wcontainers_shaders::ConvertError::Unsupported;
    use wcontainers_shaders::refusal::TYPED_BUFFER_ATOMIC_FORMAT;
    for name in ["cs_through_forms", "cs_through_old_values"] {
        for format in [
            Format::Rgba8Uint,
            Format::Rg16Uint,
            Format::R16Uint,
            Format::R8Uint,
        ] {
            let key = VariantKey {
                texels_through_buffer: 1,
                storage_formats: vec![(0, format)],
                ..Default::default()
            };
            let got = convert(Source::Dxbc(&program(name)), &key, None).err();
            assert_eq!(
                got,
                Some(Unsupported(TYPED_BUFFER_ATOMIC_FORMAT)),
                "{name} as {format:?}"
            );
        }
    }
}

/// A typed view's atomic read takes the texel it names: in a 2 by 2 view seeded 10, 20, 30, 40,
/// `cs_through_read_elsewhere` adds 0 to (1, 1), which gives 40, and stores it at (0, 0).
#[test]
fn a_typed_atomic_reads_the_texel_it_names() {
    let got = run_through(
        "cs_through_read_elsewhere",
        Format::R32Uint,
        &[10, 20, 30, 40],
        [2, 2, 2, 2, 1],
    );
    assert_eq!(got, [40, 20, 30, 40]);
}

/// A storage texture of layers or depth slices read through a buffer of its texels takes texel
/// (x, y, z) at x + y * pitch + z * pitch * rows, and the whole of every layer is inside its view:
/// laid out 2 by 2 by 2 with a row pitch of 3 and 2 rows a layer, every word seeded 100 + its place,
/// `cs_through_layers` (a 2D array, built for DXBC and for DXIL) and `cs_through_volume` (3D, DXBC)
/// add 5 to (1, 0, 1), at 7, and store its old value plus (1, 1, 1), at 10, into (0, 1, 1), at 9.
#[test]
fn a_texel_past_the_first_layer_through_its_buffer_is_its_own() {
    let (pitch, rows) = (3u32, 2u32);
    let seeded: Vec<u32> = (0..pitch * rows * 2).map(|i| 100 + i).collect();
    let mut want = seeded.clone();
    want[7] = seeded[7] + 5;
    want[9] = seeded[7] + seeded[10];
    let dxil = |name: &str| {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("tests/linux/{name}.dxil"));
        std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
    };
    let (layers, layers_dxil, volume) = (
        program("cs_through_layers"),
        dxil("cs_through_layers"),
        program("cs_through_volume"),
    );
    for (name, source) in [
        ("cs_through_layers", Source::Dxbc(&layers)),
        ("cs_through_layers as DXIL", Source::Dxil(&layers_dxil)),
        ("cs_through_volume", Source::Dxbc(&volume)),
    ] {
        let got = run_through_source(
            name,
            source,
            Format::R32Uint,
            &seeded,
            [pitch, rows, 2, 2, 2],
        );
        assert_eq!(got, want, "{name}");
    }
}

/// A storage texture read through a buffer of its texels holds pitch * rows * layers texels, even where
/// its layout names a height past its rows: laid out with a row pitch of 3, 1 row a layer, 3 by 2 by 2,
/// over a buffer of 18 words each seeded 100 + its place, `cs_through_layers` (DXBC and DXIL) and
/// `cs_through_volume` add 5 to (1, 0, 1), at 4, inside the 6 texels; (1, 1, 1), at 7, reads zero and
/// (0, 1, 1), at 6, takes no write, both past them.
#[test]
fn a_texel_past_the_layers_rows_through_its_buffer_is_outside_its_view() {
    let seeded: Vec<u32> = (0..18).map(|i| 100 + i).collect();
    let mut want = seeded.clone();
    want[4] = seeded[4] + 5;
    let dxil = |name: &str| {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("tests/linux/{name}.dxil"));
        std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
    };
    let (layers, layers_dxil, volume) = (
        program("cs_through_layers"),
        dxil("cs_through_layers"),
        program("cs_through_volume"),
    );
    for (name, source) in [
        ("cs_through_layers", Source::Dxbc(&layers)),
        ("cs_through_layers as DXIL", Source::Dxil(&layers_dxil)),
        ("cs_through_volume", Source::Dxbc(&volume)),
    ] {
        let got = run_through_source(name, source, Format::R32Uint, &seeded, [3, 1, 3, 2, 2]);
        assert_eq!(got, want, "{name}");
    }
}

/// A storage image is writable only where the program writes it and readable only where it reads it:
/// `cs_image_access` only reads u0, only writes u1 and reads and writes u2, each bound as `R32Float`,
/// so the converted module's images take the access LOAD, STORE and LOAD and STORE.
#[test]
fn a_storage_image_takes_the_access_the_program_makes() {
    use naga::{ImageClass, StorageAccess, TypeInner};
    let key = VariantKey {
        storage_formats: (0..3).map(|r| (r, Format::R32Float)).collect(),
        ..Default::default()
    };
    let c = convert(Source::Dxbc(&program("cs_image_access")), &key, None).expect("converts");
    let m = &c.modules[0].module;
    let mut got: Vec<_> = c
        .reflection
        .bindings
        .iter()
        .map(|r| {
            let (_, g) = m
                .global_variables
                .iter()
                .find(|(_, g)| {
                    g.binding
                        .as_ref()
                        .is_some_and(|b| (b.group, b.binding) == (r.set, r.binding))
                })
                .unwrap_or_else(|| panic!("a variable bound as {r:?}"));
            let TypeInner::Image {
                class: ImageClass::Storage { access, .. },
                ..
            } = m.types[g.ty].inner
            else {
                panic!("{r:?} is {:?}", m.types[g.ty].inner);
            };
            (r.kind, r.register, access)
        })
        .collect();
    got.sort_by_key(|&(_, register, _)| register);
    assert_eq!(
        got,
        [
            (SlotKind::Storage, 0, StorageAccess::LOAD),
            (SlotKind::Storage, 1, StorageAccess::STORE),
            (
                SlotKind::Storage,
                2,
                StorageAccess::LOAD | StorageAccess::STORE
            ),
        ]
    );
}

/// A typed view's minimum and maximum compare as its texels' signedness says (Direct3D's
/// `atomic_imin`/`imax` on `int` texels, `atomic_umin`/`umax` on `uint` ones; vkd3d-compiler takes
/// the signedness from the view), each by texel (1, 1), in a 2 by 2 view: signed texels 5, 3, 0, -2
/// give min(5, -2) = -2 and max(3, -2) = 3; unsigned texels 5, 3, 0, 0xfffffffe give 5 and 0xfffffffe.
/// The other signedness would give the other answer in each of the four.
#[test]
fn typed_minimum_and_maximum_compare_as_the_views_texels() {
    let signed = [5i32, 3, 0, -2];
    let got = run_through(
        "cs_through_signed_extremes",
        Format::R32Sint,
        &signed.map(i32::cast_unsigned),
        [2, 2, 2, 2, 1],
    );
    assert_eq!(got, extremes(signed).map(i32::cast_unsigned));
    let unsigned = [5u32, 3, 0, 0xffff_fffe];
    let got = run_through(
        "cs_through_unsigned_extremes",
        Format::R32Uint,
        &unsigned,
        [2, 2, 2, 2, 1],
    );
    assert_eq!(got, extremes(unsigned));
}

/// The texels of a 2 by 2 view after (0, 0) takes the minimum and (1, 0) the maximum of itself and
/// (1, 1), compared as `T` compares.
fn extremes<T: Ord + Copy>(t: [T; 4]) -> [T; 4] {
    [t[0].min(t[3]), t[1].max(t[3]), t[2], t[3]]
}

/// `cs_typed_signed_min` (vkd3d-compiler's build: `atomic_umin` into a typed view of `uint`, return
/// type UINT, 0x4444) with its view's return type made `ret` (SINT is 0x3333) and its one operation
/// made `opcode`, its checksum made again, converted for a view bound in the matching format.
fn typed_extreme(ret: u32, opcode: u32) -> Result<(), wcontainers_shaders::ConvertError> {
    use wcontainers_gpu::reflect::TexelBufferRoute;
    const ATOMIC_UMIN: u32 = 177;
    let format = match ret {
        UINT => Format::R32Uint,
        SINT => Format::R32Sint,
        _ => panic!("return type {ret:#x}"),
    };
    let key = VariantKey {
        texel_buffers: TexelBufferRoute::Storage,
        storage_formats: vec![(0, format)],
        ..Default::default()
    };
    let mut bytes = program("cs_typed_signed_min");
    let code = code_start(&bytes);
    let found = instructions(&bytes);
    let ops: Vec<usize> = found
        .iter()
        .filter(|&&(_, op, _)| op == ATOMIC_UMIN)
        .map(|&(at, ..)| at)
        .collect();
    let decls = view_returns(&bytes);
    assert_eq!(
        (ops.len(), decls.len()),
        (1, 1),
        "one atomic_umin, one dcl_uav_typed"
    );
    assert_eq!(token(&bytes, code, decls[0]), UINT, "a view of uint");
    let op = token(&bytes, code, ops[0]) & !OPCODE | opcode;
    put_token(&mut bytes, code, ops[0], op);
    put_token(&mut bytes, code, decls[0], ret);
    seal(&mut bytes);
    convert(Source::Dxbc(&bytes), &key, None).map(|_| ())
}

/// The low bits of a DXBC instruction's first token that name its operation.
const OPCODE: u32 = 0x7ff;
/// `dcl_uav_typed`'s operation.
const DCL_UAV_TYPED: u32 = 156;

/// Where the instructions of the DXBC container `bytes` start: past its SHDR chunk's header.
fn code_start(bytes: &[u8]) -> usize {
    bytes
        .windows(4)
        .position(|w| w == b"SHDR")
        .expect("a SHDR chunk")
        + 8
}

/// The token `i` of the code starting at `code` in `bytes`.
fn token(bytes: &[u8], code: usize, i: usize) -> u32 {
    u32::from_le_bytes(bytes[code + 4 * i..][..4].try_into().unwrap())
}

/// Makes the token `i` of the code starting at `code` in `bytes` `v`.
fn put_token(bytes: &mut [u8], code: usize, i: usize, v: u32) {
    bytes[code + 4 * i..][..4].copy_from_slice(&v.to_le_bytes());
}

/// Each instruction of the DXBC container `bytes`: its first token's place, its operation and its
/// length in tokens.
fn instructions(bytes: &[u8]) -> Vec<(usize, u32, usize)> {
    let code = code_start(bytes);
    let mut found = Vec::new();
    let mut i = 2;
    while i < token(bytes, code, 1) as usize {
        let first = token(bytes, code, i);
        let len = ((first >> 24) & 0x7f).max(1) as usize;
        found.push((i, first & OPCODE, len));
        i += len;
    }
    found
}

/// The place of each `dcl_uav_typed`'s return type token (four components of four bits) in `bytes`.
fn view_returns(bytes: &[u8]) -> Vec<usize> {
    instructions(bytes)
        .into_iter()
        .filter(|&(_, op, _)| op == DCL_UAV_TYPED)
        .map(|(at, _, len)| at + len - 1)
        .collect()
}

/// A `dcl_uav_typed` return type of four components of `uint` (UINT).
const UINT: u32 = 0x4444;
/// A `dcl_uav_typed` return type of four components of `int` (SINT).
const SINT: u32 = 0x3333;
/// A `dcl_uav_typed` return type of four components of `float` (FLOAT).
const FLOAT: u32 = 0x5555;

/// The Linux DXBC program `name`, whose one typed view returns `uint`, with that view's return type
/// made `ret` and its checksum made again.
fn with_view_return(name: &str, ret: u32) -> Vec<u8> {
    let mut bytes = program(name);
    let code = code_start(&bytes);
    let [at] = view_returns(&bytes)[..] else {
        panic!("{name}: one dcl_uav_typed");
    };
    assert_eq!(token(&bytes, code, at), UINT, "{name}: a view of uint");
    put_token(&mut bytes, code, at, ret);
    seal(&mut bytes);
    bytes
}

/// Makes the checksum of the DXBC container `bytes` again.
fn seal(bytes: &mut [u8]) {
    let digest = wcontainers_shaders::container::checksum(bytes);
    bytes[4..4 + digest.len()].copy_from_slice(&digest);
}

/// A minimum or maximum of a typed view whose signedness is not its texels' has no common form, which
/// takes a texel's atomic in its format's signedness only, and is refused by name; one of the same
/// signedness converts. fxc takes the signedness from the value, so it writes either: Direct3D's
/// opcodes are 174 `atomic_imax`, 175 `atomic_imin`, 176 `atomic_umax` and 177 `atomic_umin`, each
/// tried on a view of `uint` (UINT, 0x4444, bound as `R32Uint`) and of `int` (SINT, 0x3333, as
/// `R32Sint`), read through storage words.
#[test]
fn a_typed_atomic_of_the_other_signedness_is_refused_by_name() {
    use wcontainers_shaders::ConvertError::Unsupported;
    use wcontainers_shaders::refusal::ATOMIC_SIGNEDNESS;
    let (uint, int) = (UINT, SINT);
    let (imax, imin, umax, umin) = (174, 175, 176, 177);
    let got = [
        (uint, umin),
        (uint, umax),
        (uint, imin),
        (uint, imax),
        (int, imin),
        (int, imax),
        (int, umin),
        (int, umax),
    ]
    .map(|(ret, op)| typed_extreme(ret, op).err());
    let refused = Some(Unsupported(ATOMIC_SIGNEDNESS));
    assert_eq!(
        got,
        [
            None,
            None,
            refused.clone(),
            refused.clone(),
            None,
            None,
            refused.clone(),
            refused
        ]
    );
}

/// A buffer's memory is writable only through a view that writes it: `cs_buffer_access` reads a raw
/// buffer through a shader resource view (t0, which Direct3D never lets a program write), writes
/// one through an unordered access view (u0) and only reads a structured one through another (u1),
/// so the converted module may load and store u0 and only load t0 and u1.
#[test]
fn a_buffer_is_writable_only_through_a_view_that_writes_it() {
    use naga::{AddressSpace, StorageAccess};
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/linux/cs_buffer_access.dxbc");
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let c = convert(Source::Dxbc(&bytes), &VariantKey::default(), None).expect("converts");
    let m = &c.modules[0].module;
    let mut got: Vec<_> = c
        .reflection
        .bindings
        .iter()
        .map(|r| {
            let (_, g) = m
                .global_variables
                .iter()
                .find(|(_, g)| {
                    g.binding
                        .as_ref()
                        .is_some_and(|b| (b.group, b.binding) == (r.set, r.binding))
                })
                .unwrap_or_else(|| panic!("a variable bound as {r:?}"));
            let AddressSpace::Storage { access } = g.space else {
                panic!("{r:?} in {:?}", g.space);
            };
            (r.kind, r.register, access)
        })
        .collect();
    got.sort_by_key(|&(kind, register, _)| (kind == SlotKind::Storage, register));
    assert_eq!(
        got,
        [
            (SlotKind::Texture, 0, StorageAccess::LOAD),
            (
                SlotKind::Storage,
                0,
                StorageAccess::LOAD | StorageAccess::STORE
            ),
            (SlotKind::Storage, 1, StorageAccess::LOAD),
        ]
    );
}
