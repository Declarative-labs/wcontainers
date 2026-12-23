//! Constant buffers read through a texture of their rows, beside the bytes each value lies at by
//! WGSL's uniform layout, worked out here.

use super::*;

/// The words of a buffer: word n holds the float n + 1000, so every value names its place.
fn word(n: u32) -> u32 {
    (n as f32 + 1000.0).to_bits()
}

/// The texel (x, y) of the texture the front copies the buffer into, 256 rows of 16 bytes to a row of
/// texels.
fn row(t: &Texture) -> Value {
    let Texture::Load {
        coordinate, level, ..
    } = t
    else {
        panic!("{t:?}")
    };
    assert_eq!(level, &Some(u(0)));
    let [x, y] = coordinate.words()[..] else {
        panic!("{coordinate:?}")
    };
    assert!(x < 256, "past a row of the texture: {x}");
    let first = (y * 256 + x) * 4;
    parts(|k| u(word(first + k)), &[0, 1, 2, 3])
}

const LAYOUT: &str = "
    struct Inner { near: vec4<f32>, far: array<vec4<f32>, 3>, last: vec3<f32> }
    struct Block {
        a: vec3<f32>,
        b: f32,
        c: vec2<u32>,
        d: vec2<i32>,
        e: f32,
        f: i32,
        g: vec2<f32>,
        rows: array<vec4<f32>, 600>,
        inner: array<Inner, 4>,
        m: mat4x4<f32>,
    }
    @group(0) @binding(3) var<uniform> block: Block;
    @group(0) @binding(4) var<uniform> plain: vec4<f32>;
    var<workgroup> n: u32;
    var<workgroup> k: i32;
";

/// The place of `rows`, `inner` and `m` in bytes: 32 bytes of the first two rows and 16 of the third,
/// 600 rows, and 4 of 80 bytes.
const ROWS: u32 = 48;
const INNER: u32 = ROWS + 600 * 16;
const INNER_SIZE: u32 = 80;

/// Each value a program reads of a constant buffer, a scalar or a vector, at a fixed place or one
/// computed from indices, comes from its own bytes of the buffer's texture; another buffer stays as
/// it is.
#[test]
fn each_constant_is_read_from_its_own_bytes() {
    let (n, k) = (2u32, 1u32);
    for (value, kind, count, byte) in [
        ("block.a", "f32", 3, 0),
        ("block.a.y", "f32", 1, 4),
        ("block.a.z", "f32", 1, 8),
        ("block.b", "f32", 1, 12),
        ("block.c", "u32", 2, 16),
        ("block.c.y", "u32", 1, 20),
        ("block.d", "i32", 2, 24),
        ("block.e", "f32", 1, 32),
        ("block.f", "i32", 1, 36),
        ("block.g", "f32", 2, 40),
        ("block.g.x", "f32", 1, 40),
        ("block.g[k]", "f32", 1, 44),
        ("block.rows[0]", "f32", 4, ROWS),
        ("block.rows[3]", "f32", 4, ROWS + 48),
        ("block.rows[3].w", "f32", 1, ROWS + 60),
        ("block.rows[252]", "f32", 4, ROWS + 252 * 16),
        ("block.rows[253]", "f32", 4, ROWS + 253 * 16),
        ("block.rows[599].x", "f32", 1, ROWS + 599 * 16),
        ("block.rows[n]", "f32", 4, ROWS + 32),
        ("block.rows[k]", "f32", 4, ROWS + 16),
        ("block.rows[n * 290u]", "f32", 4, ROWS + 580 * 16),
        ("block.rows[n].z", "f32", 1, ROWS + 40),
        ("block.rows[n][k]", "f32", 1, ROWS + 36),
        ("block.inner[1].near", "f32", 4, INNER + INNER_SIZE),
        ("block.inner[1].last", "f32", 3, INNER + INNER_SIZE + 64),
        (
            "block.inner[n].near.y",
            "f32",
            1,
            INNER + 2 * INNER_SIZE + 4,
        ),
        (
            "block.inner[n].far[k].z",
            "f32",
            1,
            INNER + 2 * INNER_SIZE + 16 + 16 + 8,
        ),
        (
            "block.inner[k].far[n][n]",
            "f32",
            1,
            INNER + INNER_SIZE + 16 + 32 + 8,
        ),
    ] {
        let ty = match count {
            1 => String::from(kind),
            _ => format!("vec{count}<{kind}>"),
        };
        let program = program(
            ShaderStage::Compute,
            &[],
            &format!(
                "{LAYOUT} var<workgroup> o: {ty}; var<workgroup> p: vec4<f32>;
                 @compute @workgroup_size(1) fn main() {{ o = {value}; p = plain; }}"
            ),
        )
        .rewritten(&VariantKey {
            constants_as_texture: 1 << 3,
            ..Default::default()
        });
        assert_eq!(program.functions(), ["constants"], "{value}");
        let bound = program.module.global_variables.iter();
        let bound: Vec<_> = bound
            .filter_map(|(_, g)| g.binding)
            .map(|b| b.binding)
            .collect();
        assert_eq!(
            bound,
            [4, 32],
            "{value}: the buffer read through a texture is gone"
        );
        let mut machine = program.machine(|v| panic!("{v:?}")).textured(row);
        // The program keeps the variables it reads.
        for (name, held) in [("n", u(n)), ("k", i(k.cast_signed()))] {
            let mut variables = program.module.global_variables.iter();
            if variables.any(|(_, g)| g.name.as_deref() == Some(name)) {
                machine.set(name, held);
            }
        }
        machine.set("plain", vec4([1.0, 2.0, 3.0, 4.0]));
        machine.enter(Vec::new());
        let want: Vec<u32> = (0..count).map(|c| word(byte / 4 + c)).collect();
        assert_eq!(machine.global("o").words(), want, "{value}");
        assert_eq!(machine.global("p"), &vec4([1.0, 2.0, 3.0, 4.0]));
        let [Texture::Load { image, .. }] = &machine.textures[..] else {
            panic!("{:?}", machine.textures)
        };
        assert_eq!(*image, machine.named("constants_3"));
    }
}

/// A value the texture's rows do not give in one fetch is refused by name: a matrix, or a vector whose
/// place moves by an index of less, or more, than a row.
#[test]
fn a_value_not_in_one_known_row_is_refused() {
    let refused = |value: &str, ty: &str| {
        program(
            ShaderStage::Compute,
            &[],
            &format!(
                "{LAYOUT} var<workgroup> o: {ty};
                 @compute @workgroup_size(1) fn main() {{ o = {value}; }}"
            ),
        )
        .refused(&VariantKey {
            constants_as_texture: 1 << 3,
            ..Default::default()
        })
    };
    let layout = Some(ConvertError::Unsupported(
        crate::refusal::CONSTANTS_AS_TEXTURE_LAYOUT,
    ));
    assert_eq!(refused("block.m", "mat4x4<f32>"), layout);
    assert_eq!(refused("block.m[1]", "vec4<f32>"), layout);
    assert_eq!(refused("block.inner[n].near", "vec4<f32>"), layout);
    assert_eq!(refused("block.inner[2].near", "vec4<f32>"), None);
    let halves = program(
        ShaderStage::Compute,
        &[],
        "enable f16; @group(0) @binding(3) var<uniform> block: vec4<f16>; var<workgroup> o: vec4<f16>;
         @compute @workgroup_size(1) fn main() { o = block; }",
    );
    let refused = halves.refused(&VariantKey {
        constants_as_texture: 1 << 3,
        ..Default::default()
    });
    assert_eq!(refused, layout);
}

/// Each buffer read through a texture takes the texture binding past the highest the program uses, up
/// to the last of the kind's, and says which slot it was; past it, it is refused by name.
#[test]
fn constant_textures_take_the_texture_bindings_left() {
    let beside = |texture: Option<u32>| {
        let own = texture.map_or(String::new(), |at| {
            format!("@group(0) @binding({at}) var t: texture_2d<f32>;")
        });
        program(
            ShaderStage::Compute,
            &[],
            &format!(
                "{own} @group(0) @binding(2) var<uniform> a: vec4<f32>;
                 @group(0) @binding(5) var<uniform> b: vec4<f32>;
                 var<workgroup> o: vec4<f32>;
                 @compute @workgroup_size(1) fn main() {{ o = a + b; }}"
            ),
        )
    };
    let key = VariantKey {
        constants_as_texture: 1 << 2 | 1 << 5,
        ..Default::default()
    };
    let bound = |texture: Option<u32>| -> Vec<(SlotKind, u32, Option<AddedBinding>)> {
        let program = beside(texture).rewritten(&key);
        let bindings = program.reflection.bindings.iter();
        bindings.map(|b| (b.kind, b.binding, b.added)).collect()
    };
    let moved = |at: u32, slot: u32| {
        let added = Some(AddedBinding::ConstantsAsTexture(slot));
        (SlotKind::Texture, at, added)
    };
    assert_eq!(bound(None), [moved(32, 2), moved(33, 5)]);
    let own = |at: u32| (SlotKind::Texture, at, None);
    // A texture in the slot one of the buffers has among the constants stays as it is.
    assert_eq!(bound(Some(34)), [own(34), moved(35, 2), moved(36, 5)]);
    assert_eq!(bound(Some(40)), [own(40), moved(41, 2), moved(42, 5)]);
    assert_eq!(bound(Some(157)), [own(157), moved(158, 2), moved(159, 5)]);
    assert_eq!(
        beside(Some(158)).refused(&key),
        Some(ConvertError::Unsupported(
            crate::refusal::BINDINGS_BEYOND_LIMIT
        ))
    );
}

/// A pixel program's constants, in the second binding set, are read through a texture there.
#[test]
fn a_pixel_programs_constants_become_a_texture_of_its_own_set() {
    let program = program(
        ShaderStage::Fragment,
        &[],
        "@group(1) @binding(3) var<uniform> a: array<vec4<f32>, 2>;
         @fragment fn main() -> @location(0) vec4<f32> { return a[1]; }",
    )
    .rewritten(&VariantKey {
        constants_as_texture: 1 << 3,
        ..Default::default()
    });
    let bound: Vec<_> = program
        .module
        .global_variables
        .iter()
        .map(|(_, g)| g.binding)
        .collect();
    let binding = naga::ResourceBinding {
        group: 1,
        binding: 32,
    };
    assert_eq!(bound, [Some(binding)]);
    let mut machine = program.machine(|v| panic!("{v:?}")).textured(row);
    let out = program.outputs(machine.enter(Vec::new()));
    let want = parts(|k| f((k + 1004) as f32), &[0, 1, 2, 3]);
    assert_eq!(located(&out, 0), &want);
}
