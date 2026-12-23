//! The tests every implementation of wcontainers-shader-converters runs, written against its traits alone.
//!
//! Each converts once with each function, on shaders of the shaders crate's own tests (`crates/shaders/tests/own`).

use wcontainers_shader_converters::{BYTE, Failure, Function, NO_FLAGS, ShaderConverters, WORD};

/// The DXBC fxc makes of `compute.hlsl`'s `cs_images`, which declares no constant buffer.
const DXBC_IMAGES: &[u8] = include_bytes!("shaders/cs_images.dxbc");

/// The DXBC fxc makes of `arrays.hlsl`'s `cs_buffer_array` (shader model 5.1): it indexes its
/// constant buffer range `picks[2]` (from b0 in space 0, one vector each) at run time.
const DXBC_BUFFER_ARRAY: &[u8] = include_bytes!("shaders/cs_buffer_array.dxbc");

/// The DXBC fxc makes of `precision.hlsl`'s `cs_min16` (shader model 5.0): it indexes its constant
/// buffer `Rows` (b1, nine vectors: `fa[4]`, `ia[4]` and `pick`) at run time, `Packed` (b0) only by
/// constants.
const DXBC_MIN16: &[u8] = include_bytes!("shaders/cs_min16.dxbc");

/// The DXIL dxc makes of `texels.hlsl`'s `cs_texels`.
///
/// It declares `Buffer<float4>` t0, `Buffer<uint4>` t1, `Buffer<int4>` t2, `Buffer<float2>` t3,
/// `RWBuffer<float4>` u0, `RWBuffer<uint>` u1 and `RWStructuredBuffer<uint4>` u2, all in space 0.
const DXIL_TEXELS: &[u8] = include_bytes!("shaders/cs_texels.dxil");

/// The DXIL dxc makes of `arrays.hlsl`'s `cs_buffer_array`: `ConstantBuffer<Pick> picks[2]` at b0
/// (16 bytes each), `Buffer<uint> sources[3]` at t0, `Buffer<uint> rest[]` from t3,
/// `RWBuffer<uint> targets[2]` at u0 and `RWBuffer<uint> more[]` from u2, all in space 0.
const DXIL_BUFFER_ARRAY: &[u8] = include_bytes!("shaders/cs_buffer_array.dxil");

/// The DXIL dxc makes of `views.hlsl`'s `cs_view_kinds`: `Texture2D<float4>` t0, `Texture2D<uint4>`
/// t1, `Texture2D<int4>` t2 and `RWTexture2D<uint4>` u0, all in space 0.
const DXIL_VIEW_KINDS: &[u8] = include_bytes!("shaders/cs_view_kinds.dxil");

/// The DXIL dxc makes of `msarray.hlsl`'s `ps_msarray`: `Texture2DMSArray<float4>` t0.
const DXIL_MULTISAMPLED_ARRAY: &[u8] = include_bytes!("shaders/ps_msarray.dxil");

/// The DXIL dxc makes of `one_d.hlsl`'s `cs_one_d`: `Texture1D<float>` t0, `Texture1DArray<float>`
/// t1, `RWTexture1D<float>` u0 and `RWTexture1DArray<uint>` u1.
const DXIL_ONE_D: &[u8] = include_bytes!("shaders/cs_one_d.dxil");

/// The DXIL dxc makes of `kinds.hlsl`'s `cs_texture_kinds` (crates/shaders/tests/linux):
/// `TextureCube<float4>` t0, `TextureCubeArray<float4>` t1, `Texture3D<float4>` t2,
/// `Texture2DArray<float4>` t3, a sampler at s0 and `RWTexture2D<float4>` u0.
const DXIL_TEXTURE_KINDS: &[u8] = include_bytes!("shaders/cs_texture_kinds.dxil");

/// The DXIL dxc makes of `kinds.hlsl`'s `ps_no_resources`, which declares no resource.
const DXIL_NO_RESOURCES: &[u8] = include_bytes!("shaders/ps_no_resources.dxil");

/// The DXIL dxc makes of `shadow.hlsl`'s `ps_shadow_compared_green`, which gathers the green channel
/// compared and declares no constant buffer.
const DXIL_COMPARED_GREEN: &[u8] = include_bytes!("shaders/ps_shadow_compared_green.dxil");

/// The DXIL of `resource_lists.ll`, beside it: a resource list holding views no compiler writes.
const DXIL_RESOURCE_LISTS: &[u8] = include_bytes!("shaders/resource_lists.dxil");

/// The DXIL of `ps_shadow_compared_channel.ll`, beside it, which gathers the green channel compared and
/// one computed as the program runs.
const DXIL_COMPARED_CHANNEL: &[u8] = include_bytes!("shaders/ps_shadow_compared_channel.dxil");

/// The DXIL of `level_then_unknown.ll`, beside it, of which dxil-spirv gives a warning, then an error.
const DXIL_LEVEL_THEN_UNKNOWN: &[u8] = include_bytes!("shaders/level_then_unknown.dxil");

/// The DXIL dxc makes of `tessellation_values.hlsl`'s `ds_values`, whose patch constants beside the
/// factors are `extra[2]` (registers 0 and 1) and `sum` (register 4).
const DXIL_DOMAIN_VALUES: &[u8] = include_bytes!("shaders/ds_values.dxil");

/// The channel listed for a gather whose channel is no constant.
const NO_CONSTANT: u32 = u32::MAX;

/// The most registers listed for one range (`MOST_COVERED` in `cpp/dxil.cpp`).
const MOST_COVERED: u32 = 256;

/// The channel `DXIL_COMPARED_GREEN` gathers: green, the second.
const GREEN: u32 = 1;

/// A resource's class in the converters' lists (`ResourceClass` in `cpp/boundary.h`).
const CONSTANTS: u32 = 0;
const VIEW: u32 = 1;
const STORAGE: u32 = 2;
const SAMPLER: u32 = 3;

/// A view's shape and the kind of value it holds (`ViewShape` and `ViewValue` in `cpp/boundary.h`).
const TEXTURE: u32 = 0;
const MULTISAMPLED_ARRAY: u32 = 1;
const TYPED_BUFFER: u32 = 2;
const OTHER: u32 = 3;
const NO_VALUE: u32 = 0;
const FLOAT: u32 = 1;
const SINT: u32 = 2;
const UINT: u32 = 3;

/// The range size of a view of no bound (`ViewRange::eUnbounded`).
const UNBOUNDED: u32 = u32::MAX;

/// SPIR-V's magic number, its first word (<https://registry.khronos.org/SPIR-V/specs/unified1/SPIRV.html#Magic>).
const SPIRV_MAGIC: u32 = 0x0723_0203;

/// Bytes that are no shader.
const NOT_A_SHADER: &[u8] = b"not a shader";

/// The reason the converters refuse a container whose checksum does not match its bytes.
const CHECKSUM_REFUSAL: &str = "the container's checksum does not match its bytes";

/// The reason DXIL's functions refuse a container holding DXBC rather than DXIL.
const NOT_DXIL_REFUSAL: &str = "not a DXIL container";

/// The reason dxbc-spirv's container reader logs for bytes too short to hold a container's header.
const NO_HEADER_REFUSAL: &str = "Failed to read DXBC header.";

/// Returns the little-endian words of `bytes`.
fn words(bytes: &[u8]) -> Vec<u32> {
    bytes
        .as_chunks::<WORD>()
        .0
        .iter()
        .map(|word| u32::from_le_bytes(*word))
        .collect()
}

/// Returns the words of `bytes` as sorted triples.
fn triples(bytes: &[u8]) -> Vec<[u32; 3]> {
    let words = words(bytes);
    let (triples, rest) = words.as_chunks::<3>();
    assert!(rest.is_empty(), "{words:?}");
    let mut triples = triples.to_vec();
    triples.sort_unstable();
    triples
}

/// The (class, space, register) of every resource `DXIL_TEXELS` declares, sorted.
fn texels_resources() -> Vec<[u32; 3]> {
    let mut stated = vec![
        [VIEW, 0, 0],
        [VIEW, 0, 1],
        [VIEW, 0, 2],
        [VIEW, 0, 3],
        [STORAGE, 0, 0],
        [STORAGE, 0, 1],
        [STORAGE, 0, 2],
    ];
    stated.sort_unstable();
    stated
}

/// Checks that DXBC becomes IR, with the space, first register and size in vectors of each constant
/// buffer it indexes at run time: none for `cs_images`, `picks` for `cs_buffer_array` (shader model
/// 5.1) and `Rows` for `cs_min16` (shader model 5.0, whose buffers are all in space 0).
pub fn converts_dxbc_to_ir<T: ShaderConverters>(subject: T) {
    let [ir, declared] = subject
        .call(Function::DxbcToIr, DXBC_IMAGES, NO_FLAGS)
        .unwrap();
    assert!(ir.len() > BYTE);
    assert!(declared.is_empty());
    let [ir, declared] = subject
        .call(Function::DxbcToIr, DXBC_BUFFER_ARRAY, NO_FLAGS)
        .unwrap();
    assert!(ir.len() > BYTE);
    assert_eq!(words(&declared), [0, 0, 1]);
    let [ir, declared] = subject
        .call(Function::DxbcToIr, DXBC_MIN16, NO_FLAGS)
        .unwrap();
    assert!(ir.len() > BYTE);
    assert_eq!(words(&declared), [0, 1, 9]);
}

/// Checks that DXIL becomes SPIR-V, with the class, space and register of each resource its
/// bindings index.
pub fn converts_dxil_to_spirv<T: ShaderConverters>(subject: T) {
    let [spirv, resources] = subject
        .call(Function::DxilToSpirv, DXIL_TEXELS, NO_FLAGS)
        .unwrap();
    assert_eq!(words(&spirv).first(), Some(&SPIRV_MAGIC));
    assert_eq!(triples(&resources), texels_resources());
}

/// Checks that a domain program's patch constants keep the registers the signature gives them as their
/// locations, apart from the control points' by their `Patch` decoration, so that a hull and a domain
/// program converted apart agree on them whatever their control points hold.
pub fn patch_constants_keep_their_registers<T: ShaderConverters>(subject: T) {
    // SPIR-V's `OpDecorate` and its decorations `Patch` and `Location` (its specification, 3.20 and 3.49.3).
    const DECORATE: u32 = 71;
    const PATCH: u32 = 15;
    const LOCATION: u32 = 30;
    let [spirv, _] = subject
        .call(Function::DxilToSpirv, DXIL_DOMAIN_VALUES, NO_FLAGS)
        .unwrap();
    let words = words(&spirv);
    // The instructions follow a header of five words; each starts with its length and operation.
    let (mut patch, mut located, mut at) = (Vec::new(), Vec::new(), 5);
    while at < words.len() {
        let length = (words[at] >> 16) as usize;
        assert!(length > 0, "an instruction of no words at word {at}");
        match words[at..at + length] {
            [first, target, PATCH] if first as u16 as u32 == DECORATE => patch.push(target),
            [first, target, LOCATION, location] if first as u16 as u32 == DECORATE => {
                located.push((target, location));
            }
            _ => {}
        }
        at += length;
    }
    let mut constants: Vec<u32> = located
        .into_iter()
        .filter(|(target, _)| patch.contains(target))
        .map(|(_, location)| location)
        .collect();
    constants.sort_unstable();
    assert_eq!(constants, [0, 4]);
}

/// Checks that the space, register and size in bytes of each constant buffer DXIL declares are
/// listed: none for `ps_shadow_compared_green`, `picks` for `cs_buffer_array`.
pub fn lists_dxil_constant_sizes<T: ShaderConverters>(subject: T) {
    let [sizes, none] = subject
        .call(Function::DxilConstantSizes, DXIL_COMPARED_GREEN, NO_FLAGS)
        .unwrap();
    assert!(sizes.is_empty());
    assert!(none.is_empty());
    let [sizes, none] = subject
        .call(Function::DxilConstantSizes, DXIL_BUFFER_ARRAY, NO_FLAGS)
        .unwrap();
    assert_eq!(words(&sizes), [0, 0, 16]);
    assert!(none.is_empty());
}

/// Checks that the channel of a compared gather is the one the shader gathers, and that one which is no
/// constant is told from every channel.
pub fn lists_dxil_compared_gather_channels<T: ShaderConverters>(subject: T) {
    let [channels, none] = subject
        .call(
            Function::DxilComparedGatherChannels,
            DXIL_COMPARED_GREEN,
            NO_FLAGS,
        )
        .unwrap();
    assert_eq!(words(&channels), [GREEN]);
    assert!(none.is_empty());
    let [channels, _] = subject
        .call(
            Function::DxilComparedGatherChannels,
            DXIL_COMPARED_CHANNEL,
            NO_FLAGS,
        )
        .unwrap();
    assert_eq!(words(&channels), [GREEN, NO_CONSTANT]);
}

/// Checks that every register a range of the DXIL's resource list covers is listed with its class,
/// an unbounded range by its first register, one of no registers likewise, one of more than any kind
/// of binding has slots by its first `MOST_COVERED`, and one whose size cannot be read not at all;
/// registers and sizes are taken in 32 bits.
pub fn lists_dxil_declared_registers<T: ShaderConverters>(subject: T) {
    let [registers, none] = subject
        .call(Function::DxilDeclaredRegisters, DXIL_TEXELS, NO_FLAGS)
        .unwrap();
    assert_eq!(triples(&registers), texels_resources());
    assert!(none.is_empty());
    let [registers, none] = subject
        .call(Function::DxilDeclaredRegisters, DXIL_BUFFER_ARRAY, NO_FLAGS)
        .unwrap();
    let mut stated = vec![
        [CONSTANTS, 0, 0],
        [CONSTANTS, 0, 1],
        [VIEW, 0, 0],
        [VIEW, 0, 1],
        [VIEW, 0, 2],
        [VIEW, 0, 3],
        [STORAGE, 0, 0],
        [STORAGE, 0, 1],
        [STORAGE, 0, 2],
    ];
    stated.sort_unstable();
    assert_eq!(triples(&registers), stated);
    assert!(none.is_empty());
    // The compared gather reads `shadow` (t0) with the comparison sampler `less` (s1).
    let [registers, none] = subject
        .call(
            Function::DxilDeclaredRegisters,
            DXIL_COMPARED_GREEN,
            NO_FLAGS,
        )
        .unwrap();
    assert_eq!(triples(&registers), [[VIEW, 0, 0], [SAMPLER, 0, 1]]);
    assert!(none.is_empty());
    let [registers, _] = subject
        .call(
            Function::DxilDeclaredRegisters,
            DXIL_RESOURCE_LISTS,
            NO_FLAGS,
        )
        .unwrap();
    let mut stated: Vec<[u32; 3]> = [
        (0, 5, 3),
        (1, 20, 1),
        (2, 0u32.wrapping_sub(5), 1),
        (3, 9, 1),
        (4, 40, MOST_COVERED),
        (5, 50, 3),
        (8, 80, MOST_COVERED),
    ]
    .into_iter()
    .flat_map(|(space, first, count)| (0..count).map(move |r| [VIEW, space, first + r]))
    .collect();
    stated.extend([[STORAGE, 0, 1], [STORAGE, 1, 2]]);
    stated.sort_unstable();
    assert_eq!(triples(&registers), stated);
}

/// Checks that the views of the DXIL's resource list are listed: the number of view lists, then for
/// each view its list, whether it was read, its shape, space, first register, range size and the
/// kind of value its elements hold.
pub fn lists_dxil_views<T: ShaderConverters>(subject: T) {
    let [views, none] = subject
        .call(Function::DxilViews, DXIL_TEXELS, NO_FLAGS)
        .unwrap();
    let stated: Vec<u32> = [
        vec![2],
        vec![0, 1, TYPED_BUFFER, 0, 0, 1, FLOAT],
        vec![0, 1, TYPED_BUFFER, 0, 1, 1, UINT],
        vec![0, 1, TYPED_BUFFER, 0, 2, 1, SINT],
        vec![0, 1, TYPED_BUFFER, 0, 3, 1, FLOAT],
        vec![1, 1, TYPED_BUFFER, 0, 0, 1, FLOAT],
        vec![1, 1, TYPED_BUFFER, 0, 1, 1, UINT],
        vec![1, 1, OTHER, 0, 2, 1, NO_VALUE],
    ]
    .concat();
    assert_eq!(words(&views), stated);
    assert!(none.is_empty());
    let [views, none] = subject
        .call(Function::DxilViews, DXIL_BUFFER_ARRAY, NO_FLAGS)
        .unwrap();
    let stated: Vec<u32> = [
        vec![2],
        vec![0, 1, TYPED_BUFFER, 0, 0, 3, UINT],
        vec![0, 1, TYPED_BUFFER, 0, 3, UNBOUNDED, UINT],
        vec![1, 1, TYPED_BUFFER, 0, 0, 2, UINT],
        vec![1, 1, TYPED_BUFFER, 0, 2, UNBOUNDED, UINT],
    ]
    .concat();
    assert_eq!(words(&views), stated);
    assert!(none.is_empty());
    // Textures: 2D of each kind of value, a multisampled array, 1D, the cube, cube array, 3D and
    // 2D array kinds; and a program of no resource list, which holds both lists, empty.
    for (dxil, stated) in [
        (
            DXIL_TEXTURE_KINDS,
            [
                vec![2],
                vec![0, 1, TEXTURE, 0, 0, 1, FLOAT],
                vec![0, 1, TEXTURE, 0, 1, 1, FLOAT],
                vec![0, 1, TEXTURE, 0, 2, 1, FLOAT],
                vec![0, 1, TEXTURE, 0, 3, 1, FLOAT],
                vec![1, 1, TEXTURE, 0, 0, 1, FLOAT],
            ]
            .concat(),
        ),
        (DXIL_NO_RESOURCES, vec![2]),
        (
            DXIL_VIEW_KINDS,
            [
                vec![2],
                vec![0, 1, TEXTURE, 0, 0, 1, FLOAT],
                vec![0, 1, TEXTURE, 0, 1, 1, UINT],
                vec![0, 1, TEXTURE, 0, 2, 1, SINT],
                vec![1, 1, TEXTURE, 0, 0, 1, UINT],
            ]
            .concat(),
        ),
        (
            DXIL_MULTISAMPLED_ARRAY,
            [vec![2], vec![0, 1, MULTISAMPLED_ARRAY, 0, 0, 1, FLOAT]].concat(),
        ),
        (
            DXIL_ONE_D,
            [
                vec![2],
                vec![0, 1, TEXTURE, 0, 0, 1, FLOAT],
                vec![0, 1, TEXTURE, 0, 1, 1, FLOAT],
                vec![1, 1, TEXTURE, 0, 0, 1, FLOAT],
                vec![1, 1, TEXTURE, 0, 1, 1, UINT],
            ]
            .concat(),
        ),
    ] {
        let [views, _] = subject.call(Function::DxilViews, dxil, NO_FLAGS).unwrap();
        assert_eq!(words(&views), stated);
    }
    // Views no compiler writes: a register or space that is no 32-bit unsigned value, a size that is no
    // integer and a node without one make a view unread, whatever its elements hold; a size below zero or
    // past 32 bits is no bound. A view's properties are pairs of a tag and its value, in any order: the last
    // view's stride, of zero, comes before its elements' type.
    let [views, _] = subject
        .call(Function::DxilViews, DXIL_RESOURCE_LISTS, NO_FLAGS)
        .unwrap();
    let views = words(&views);
    let (views, rest) = views[1..].as_chunks::<7>();
    assert!(rest.is_empty(), "{rest:?}");
    let read: Vec<[u32; 7]> = views.iter().copied().filter(|v| v[1] == 1).collect();
    assert_eq!(
        read,
        [
            [0, 1, TEXTURE, 0, 5, 3, FLOAT],
            [0, 1, TEXTURE, 1, 20, 0, FLOAT],
            [0, 1, TEXTURE, 4, 40, UNBOUNDED, FLOAT],
            [0, 1, TEXTURE, 5, 50, UNBOUNDED, FLOAT],
            [0, 1, TEXTURE, 8, 80, 2_000_000_000, NO_VALUE],
            [1, 1, TEXTURE, 0, 1, 1, FLOAT],
            [1, 1, TEXTURE, 1, 2, 1, UINT],
        ]
    );
    let unread = views.iter().filter(|v| v[1] == 0);
    let unread: Vec<(u32, u32)> = unread.map(|v| (v[0], v[6])).collect();
    assert_eq!(unread, [(0, NO_VALUE); 4]);
}

/// Checks that bytes that are no shader are refused: by dxbc-spirv as a container whose checksum
/// does not match, by dxil-spirv with the reason dxbc-spirv's container reader logs; and that a
/// DXIL container whose bytes changed after it was signed is refused as one whose checksum does
/// not match.
pub fn refuses_what_is_no_shader<T: ShaderConverters>(subject: T) {
    let refused = |function, bytes| subject.call(function, bytes, NO_FLAGS);
    assert_eq!(
        refused(Function::DxbcToIr, NOT_A_SHADER),
        Err(Failure::Refused(CHECKSUM_REFUSAL.into()))
    );
    for function in [Function::DxilToSpirv, Function::DxilViews] {
        assert_eq!(
            refused(function, NOT_A_SHADER),
            Err(Failure::Refused(NO_HEADER_REFUSAL.into())),
            "{function:?}"
        );
    }
    let mut changed = DXIL_TEXELS.to_vec();
    let last = changed.len() - 1;
    changed[last] = !changed[last];
    for function in [Function::DxilToSpirv, Function::DxilViews] {
        assert_eq!(
            refused(function, &changed),
            Err(Failure::Refused(CHECKSUM_REFUSAL.into())),
            "{function:?}"
        );
    }
}

/// Checks that DXIL's functions take DXIL alone: each refuses a DXBC program as no DXIL container.
pub fn takes_dxil_alone<T: ShaderConverters>(subject: T) {
    for function in [
        Function::DxilToSpirv,
        Function::DxilConstantSizes,
        Function::DxilComparedGatherChannels,
        Function::DxilDeclaredRegisters,
        Function::DxilViews,
    ] {
        assert_eq!(
            subject.call(function, DXBC_IMAGES, NO_FLAGS),
            Err(Failure::Refused(NOT_DXIL_REFUSAL.into())),
            "{function:?}"
        );
    }
}

/// `DXIL_TEXELS` with byte `at` changed by `change`, marked unsigned so that the converters read it.
fn texels_changed(at: usize, change: impl Fn(u8) -> u8) -> Vec<u8> {
    let mut changed = DXIL_TEXELS.to_vec();
    changed[at] = change(changed[at]);
    changed[CHECKSUM_AT..CHECKSUM_AT + CHECKSUM_BYTES].fill(UNSIGNED);
    changed
}

/// Checks that a container a converter cannot read is refused with the first error its converter
/// logs, word for word: dxbc-spirv's container reader for the container itself
/// (`dxbc/dxbc_container.cpp`, its file size and its chunks), and dxil-spirv's bitcode reader and
/// converter for the module (`bc/module.cpp`'s proxies, blocks and types, `dxil_converter.cpp`'s
/// functions). Each container is `DXIL_TEXELS` with one byte changed.
pub fn gives_the_first_reason_its_converter_logs<T: ShaderConverters>(subject: T) {
    let set = |v: u8| move |_| v;
    let flip = |bit: u8| move |b: u8| b ^ bit;
    let cases: [(&str, Vec<u8>, &[Function], &str); 8] = [
        (
            "a warning, then an unknown operation",
            DXIL_LEVEL_THEN_UNKNOWN.to_vec(),
            &[Function::DxilToSpirv],
            "DXIL opcode 60000 is out of range.\n",
        ),
        (
            "the file size one more",
            texels_changed(24, flip(1)),
            &[Function::DxilToSpirv, Function::DxilViews],
            "DXBC file size invalid: Got 5477, expected 5476.",
        ),
        (
            "the chunk count zeroed",
            texels_changed(32, set(0)),
            &[Function::DxilToSpirv],
            "Chunk at offset 0, size 16843009 out of range.",
        ),
        (
            "a value of the bitcode past the values",
            texels_changed(4768, set(0xff)),
            &[
                Function::DxilToSpirv,
                Function::DxilViews,
                Function::DxilDeclaredRegisters,
                Function::DxilConstantSizes,
                Function::DxilComparedGatherChannels,
            ],
            "Value proxy is out of range.\n",
        ),
        (
            "a branch to a block past the blocks",
            texels_changed(4642, flip(1)),
            &[Function::DxilToSpirv],
            "Basic block index is out of bounds!\n",
        ),
        (
            "a type of the bitcode changed",
            texels_changed(2881, set(0)),
            &[Function::DxilToSpirv, Function::DxilViews],
            "Type mismatch.\n",
        ),
        (
            "the entry point's name changed",
            texels_changed(2708, flip(0x80)),
            &[Function::DxilToSpirv],
            "Function '' is declared but has no definition.\n",
        ),
        (
            "an intrinsic's name changed",
            texels_changed(4513, flip(0x80)),
            &[Function::DxilToSpirv],
            "Function 'Jx.op.bufferLoad.f32' is declared but has no definition.\n",
        ),
    ];
    for (what, bytes, functions, reason) in cases {
        for &function in functions {
            assert_eq!(
                subject.call(function, &bytes, NO_FLAGS),
                Err(Failure::Refused(reason.into())),
                "{what}, {function:?}"
            );
        }
    }
}

/// Checks that calls on two shaders, one after the other on one value, each give their own shader's
/// lists.
pub fn calls_on_two_shaders_each_read_their_own<T: ShaderConverters>(subject: T) {
    let [texels, _] = subject
        .call(Function::DxilDeclaredRegisters, DXIL_TEXELS, NO_FLAGS)
        .unwrap();
    let [array, _] = subject
        .call(Function::DxilDeclaredRegisters, DXIL_BUFFER_ARRAY, NO_FLAGS)
        .unwrap();
    let [again, _] = subject
        .call(Function::DxilDeclaredRegisters, DXIL_TEXELS, NO_FLAGS)
        .unwrap();
    assert_eq!(triples(&texels), texels_resources());
    assert_eq!(triples(&array).len(), 9);
    assert_eq!(again, texels);
}

/// LLVM's bitcode magic, `BC` 0xC0DE, which every DXIL module starts with.
const BITCODE_MAGIC: &[u8] = b"BC\xc0\xde";

/// Where a container's header holds its checksum, and its length.
const CHECKSUM_AT: usize = 4;
const CHECKSUM_BYTES: usize = 16;

/// The checksum byte of a container dxc did not sign, which Direct3D 12 takes in place of a checksum.
const UNSIGNED: u8 = 1;

/// The assertion of dxil-spirv's bitcode reader that a module starts with LLVM's magic.
pub const MAGIC_ASSERTION: &str =
    "assertion `magic == uint32_t(MAKE_FOURCC('B', 'C', 0xC0, 0xDE))`";

/// `DXIL_TEXELS` with each of its modules' bitcode magic changed, and marked unsigned so that the
/// converters read it.
pub fn texels_without_bitcode_magic() -> Vec<u8> {
    let mut changed = DXIL_TEXELS.to_vec();
    let at: Vec<usize> = changed
        .windows(BITCODE_MAGIC.len())
        .enumerate()
        .filter(|(_, w)| *w == BITCODE_MAGIC)
        .map(|(i, _)| i)
        .collect();
    assert!(!at.is_empty());
    for i in at {
        changed[i] = !changed[i];
    }
    changed[CHECKSUM_AT..CHECKSUM_AT + CHECKSUM_BYTES].fill(UNSIGNED);
    changed
}

/// Checks that a module whose bitcode lacks its magic fails the converter's assertion, which gives
/// the failure's reason, and gives nothing.
pub fn a_failed_assertion_gives_its_reason<T: ShaderConverters>(subject: T) {
    let failed = subject.call(
        Function::DxilToSpirv,
        &texels_without_bitcode_magic(),
        NO_FLAGS,
    );
    let (Err(Failure::Refused(reason)) | Err(Failure::Ended(reason))) = failed else {
        panic!("{failed:?}");
    };
    assert!(reason.contains(MAGIC_ASSERTION), "{reason}");
}

/// Runs each suite function above as its own test on a value made anew for every test, and each group's where the value
/// has it.
#[macro_export]
macro_rules! tests {
    (@StandaloneShaderConverters yes ($value:expr)) => {
        $crate::tests!(@StandaloneShaderConverters yes ($value) ($value));
    };
    (@StandaloneShaderConverters yes ($base:expr) ($value:expr)) => {
        mod standalone_shader_converters {}
    };
    (@StandaloneShaderConverters no ($value:expr)) => {
        mod standalone_shader_converters {
            #[test]
            fn lacks_standalone_shader_converters() {
                struct Probe<T>(::core::marker::PhantomData<T>);
                impl<T> ::core::clone::Clone for Probe<T> {
                    fn clone(&self) -> Self {
                        Probe(::core::marker::PhantomData)
                    }
                }
                struct Implemented;
                #[allow(dead_code)]
                impl<T: ::wcontainers_shader_converters::StandaloneShaderConverters> Probe<T> {
                    fn clone(&self) -> Implemented {
                        Implemented
                    }
                }
                fn probe_of<T>(_value: &T) -> Probe<T> {
                    Probe(::core::marker::PhantomData)
                }
                let _: Probe<_> = probe_of(&$value).clone();
            }
        }
    };
    ($value:expr; StandaloneShaderConverters: $standalone_shader_converters:ident $(($standalone_shader_converters_value:expr))?) => {
        #[test]
        fn converts_dxbc_to_ir() {
            $crate::converts_dxbc_to_ir($value);
        }

        #[test]
        fn converts_dxil_to_spirv() {
            $crate::converts_dxil_to_spirv($value);
        }

        #[test]
        fn lists_dxil_constant_sizes() {
            $crate::lists_dxil_constant_sizes($value);
        }

        #[test]
        fn lists_dxil_compared_gather_channels() {
            $crate::lists_dxil_compared_gather_channels($value);
        }

        #[test]
        fn lists_dxil_declared_registers() {
            $crate::lists_dxil_declared_registers($value);
        }

        #[test]
        fn lists_dxil_views() {
            $crate::lists_dxil_views($value);
        }

        #[test]
        fn refuses_what_is_no_shader() {
            $crate::refuses_what_is_no_shader($value);
        }

        #[test]
        fn a_failed_assertion_gives_its_reason() {
            $crate::a_failed_assertion_gives_its_reason($value);
        }

        #[test]
        fn patch_constants_keep_their_registers() {
            $crate::patch_constants_keep_their_registers($value);
        }

        #[test]
        fn takes_dxil_alone() {
            $crate::takes_dxil_alone($value);
        }

        #[test]
        fn gives_the_first_reason_its_converter_logs() {
            $crate::gives_the_first_reason_its_converter_logs($value);
        }

        #[test]
        fn calls_on_two_shaders_each_read_their_own() {
            $crate::calls_on_two_shaders_each_read_their_own($value);
        }
        $crate::tests!(@StandaloneShaderConverters $standalone_shader_converters ($value) $(($standalone_shader_converters_value))?);
    };
}
