//! The sets of slots a variant names are read over a kind's every slot: at the ends of each 32 and 64 of
//! them, the one named is changed and the ones beside it are not.

use super::*;

/// Texture slots at and beside the ends of 32, 64 and 128.
const TEXTURE_SLOTS: [u32; 9] = [0, 1, 31, 32, 63, 64, 90, 126, 127];
/// Slots of the two kinds of 16.
const NARROW_SLOTS: [u32; 6] = [0, 1, 7, 8, 14, 15];

fn binding(kind: SlotKind, slot: u32) -> u32 {
    SLOT_KINDS[kind as usize].first_binding + slot
}

/// The slots of `all` one of which is named at a time: each with the one before it and the one after.
fn neighbours(all: &[u32]) -> Vec<(u32, u32)> {
    (0..all.len())
        .map(|k| (all[k], all[(k + 1) % all.len()]))
        .collect()
}

/// A pixel program giving `value` of the textures `a` and `b` of the two slots given, and the sampler `s` of
/// slot [`S`].
fn of_two(value: &str, (named, other): (u32, u32)) -> Program {
    let [a, b] = [named, other].map(|slot| binding(SlotKind::Texture, slot));
    program(
        ShaderStage::Fragment,
        &[(named, S), (other, S)],
        &format!(
            "@group(1) @binding({a}) var a: texture_2d<f32>;
             @group(1) @binding({b}) var b: texture_2d<f32>;
             @group(1) @binding(18) var s: sampler;
             @fragment fn main() -> @location(0) vec4<f32> {{ return {value}; }}"
        ),
    )
}

/// The texture named in `filter_in_shader` is read by loads, and the one beside it sampled by the device.
#[test]
fn the_texture_named_is_filtered_and_the_one_beside_it_not() {
    let value = "textureSampleLevel(a, s, vec2<f32>(0.6, 0.7), 0.0)
                 + 10.0 * textureSampleLevel(b, s, vec2<f32>(0.6, 0.7), 0.0)";
    for (named, other) in neighbours(&TEXTURE_SLOTS) {
        let program = of_two(value, (named, other)).rewritten(&VariantKey {
            filter_in_shader: 1 << named,
            ..Default::default()
        });
        let [a, b] = [named, other].map(|slot| bound_texture(&program, slot));
        let state = Value::Parts(alloc::vec![
            parts(u, &[0, 0, 0, 2]),
            parts(u, &[2, 2, 1, 0]),
            parts(u, &[f32::to_bits(100.0), 0, 0, 0]),
        ]);
        let mut machine = program
            .machine(|value| match value {
                HelperValue::SamplerState { sampler: S } => state.clone(),
                HelperValue::BorderColor { sampler: S } => vec4([0.0; 4]),
                HelperValue::TextureComponents { texture } if texture == named => u(15),
                other => panic!("{other:?}"),
            })
            .textured(|t| match t {
                Texture::Size { .. } => parts(u, &[16, 8]),
                Texture::Levels(_) => u(1),
                Texture::Load { image, .. } if *image == a => vec4([1.0; 4]),
                Texture::Sample { image, .. } if *image == b => vec4([2.0; 4]),
                other => panic!("{other:?}"),
            });
        let end = machine.enter(Vec::new());
        let out = program.outputs(end);
        assert_eq!(located(&out, 0), &vec4([21.0; 4]), "{named} beside {other}");
        assert_eq!(program.reflection.sampled_pairs, [(other, S)]);
    }
}

/// The texture named in `min_lod_clamped` is sampled through its pair's merged sampler and loads zero below its
/// clamp; the one beside it is sampled through its own sampler and loads what it holds.
#[test]
fn the_texture_named_is_clamped_and_the_one_beside_it_not() {
    let sampled = "textureSampleLevel(a, s, vec2<f32>(0.5), 0.0)
                   + textureSampleLevel(b, s, vec2<f32>(0.5), 0.0)";
    let loaded = "textureLoad(a, vec2<i32>(1, 2), 0) + 10.0 * textureLoad(b, vec2<i32>(3, 4), 0)";
    for (named, other) in neighbours(&TEXTURE_SLOTS) {
        let key = VariantKey {
            min_lod_clamped: 1 << named,
            ..Default::default()
        };
        let helper = |value| match value {
            // Level 0 is below the clamp, of four levels.
            HelperValue::MinLod { texture } if texture == named => {
                parts(u, &[f32::to_bits(1.0), 4])
            }
            other => panic!("{other:?}"),
        };
        let program = of_two(sampled, (named, other)).rewritten(&key);
        let mut machine = program.machine(helper).textured(|_| vec4([1.0; 4]));
        machine.enter(Vec::new());
        let through: Vec<_> = machine
            .textures
            .iter()
            .map(|t| match t {
                Texture::Sample { image, sampler, .. } => {
                    let global = &program.module.global_variables[*sampler];
                    let at = global.binding.expect("a binding");
                    (*image, at.group, at.binding)
                }
                other => panic!("{other:?}"),
            })
            .collect();
        let [a, b] = [named, other].map(|slot| bound_texture(&program, slot));
        assert_eq!(
            through,
            [(a, HELPER_SET, CLAMPED_SAMPLER_BINDING), (b, 1, 16 + S)],
            "{named} beside {other}"
        );
        let program = of_two(loaded, (named, other)).rewritten(&key);
        let mut machine = program.machine(helper).textured(|_| vec4([1.0; 4]));
        let end = machine.enter(Vec::new());
        let out = program.outputs(end);
        assert_eq!(located(&out, 0), &vec4([10.0; 4]), "{named} beside {other}");
    }
}

/// The sampler named in `lod_bias`, `mirror_once_in_shader` or `border_in_shader` is the one whose samples
/// change, and the one beside it keeps its own.
#[test]
fn the_sampler_named_is_changed_and_the_one_beside_it_not() {
    for (named, other) in neighbours(&NARROW_SLOTS) {
        let [a, b] = [named, other].map(|slot| binding(SlotKind::Sampler, slot));
        let wgsl = format!(
            "@group(1) @binding(35) var t: texture_2d<f32>;
             @group(1) @binding({a}) var a: sampler;
             @group(1) @binding({b}) var b: sampler;
             @fragment fn main() -> @location(0) vec4<f32> {{
                 return textureSampleLevel(t, a, vec2<f32>(-0.25, 0.5), 0.0)
                     + textureSampleLevel(t, b, vec2<f32>(-0.25, 0.5), 0.0);
             }}"
        );
        let own = || program(ShaderStage::Fragment, &[(T, named), (T, other)], &wgsl);
        // A sampler with mirror-once addressing along x, and of a black border.
        let state = |mode: u32| {
            Value::Parts(alloc::vec![
                parts(u, &[0, 0, 0, mode]),
                parts(u, &[2, 2, 1, 0]),
                parts(u, &[f32::to_bits(100.0), 0, 0, 0]),
            ])
        };
        let samples = |program: &Program, mode: u32| {
            let mut machine = program
                .machine(|value| match value {
                    HelperValue::LodBias { sampler } if sampler == named => f(1.5),
                    HelperValue::SamplerState { sampler } if sampler == named => state(mode),
                    HelperValue::BorderColor { sampler } if sampler == named => vec4([0.0; 4]),
                    HelperValue::TextureComponents { texture: T } => u(15),
                    other => panic!("{other:?}"),
                })
                .textured(|t| match t {
                    Texture::Size { .. } => parts(u, &[16, 8]),
                    Texture::Levels(_) => u(1),
                    _ => vec4([1.0; 4]),
                });
            machine.enter(Vec::new());
            let done = machine.textures.iter().filter_map(|t| match t {
                Texture::Sample {
                    sampler,
                    coordinate,
                    level: Level::Exact(level),
                    ..
                } => {
                    let global = &program.module.global_variables[*sampler];
                    let at = global.binding.expect("a binding").binding;
                    Some((at, coordinate.floats()[0], level.floats()[0]))
                }
                _ => None,
            });
            done.collect::<Vec<_>>()
        };
        let set = 1u16 << named;
        let biased = own().rewritten(&VariantKey {
            lod_bias: set,
            ..Default::default()
        });
        assert_eq!(samples(&biased, 2), [(a, -0.25, 1.5), (b, -0.25, 0.0)]);
        let mirrored = own().rewritten(&VariantKey {
            mirror_once_in_shader: set,
            ..Default::default()
        });
        assert_eq!(samples(&mirrored, 4), [(a, 0.25, 0.0), (b, -0.25, 0.0)]);
        let bordered = own().rewritten(&VariantKey {
            border_in_shader: set,
            ..Default::default()
        });
        assert_eq!(samples(&bordered, 3), [(b, -0.25, 0.0)]);
    }
}

/// The constant buffer named in `constants_as_storage` or `constants_as_texture` is the one moved, and says its
/// own slot; the one beside it stays.
#[test]
fn the_constants_named_are_moved_and_the_ones_beside_them_not() {
    for (named, other) in neighbours(&NARROW_SLOTS) {
        let own = || {
            program(
                ShaderStage::Compute,
                &[],
                &format!(
                    "@group(0) @binding({named}) var<uniform> a: vec4<f32>;
                     @group(0) @binding({other}) var<uniform> b: vec4<f32>;
                     var<workgroup> o: vec4<f32>;
                     @compute @workgroup_size(1) fn main() {{ o = a + b; }}"
                ),
            )
        };
        let set = 1u16 << named;
        for (key, kind, added) in [
            (
                VariantKey {
                    constants_as_storage: set,
                    ..Default::default()
                },
                SlotKind::Storage,
                AddedBinding::ConstantsAsStorage(named),
            ),
            (
                VariantKey {
                    constants_as_texture: set,
                    ..Default::default()
                },
                SlotKind::Texture,
                AddedBinding::ConstantsAsTexture(named),
            ),
        ] {
            let program = own().rewritten(&key);
            let bindings = program.reflection.bindings.iter();
            let got: Vec<_> = bindings.map(|b| (b.kind, b.binding, b.added)).collect();
            let moved = (kind, binding(kind, 0), Some(added));
            assert_eq!(got, [moved, (SlotKind::Uniform, other, None)]);
        }
    }
}

/// The storage texture named in `texels_through_buffer` becomes a buffer of its texels on the route programs of
/// the common form take, and the one beside it stays a texture.
#[test]
fn the_storage_texture_named_goes_through_a_buffer() {
    for (named, other) in neighbours(&[0, 1, 31, 32, 62, 63]) {
        let [a, b] = [named, other].map(|slot| binding(SlotKind::Storage, slot));
        let mut program = program(
            ShaderStage::Compute,
            &[],
            &format!(
                "@group(0) @binding({a}) var a: texture_storage_2d<r32uint, write>;
                 @group(0) @binding({b}) var b: texture_storage_2d<r32uint, write>;
                 @compute @workgroup_size(1) fn main() {{
                     textureStore(a, vec2<u32>(2u, 1u), vec4<u32>(7u));
                     textureStore(b, vec2<u32>(3u, 2u), vec4<u32>(8u));
                 }}"
            ),
        );
        let key = VariantKey {
            texels_through_buffer: 1 << named,
            storage_formats: alloc::vec![(other, Format::Rgba8Uint), (named, Format::R32Uint)],
            ..Default::default()
        };
        let Program {
            module, reflection, ..
        } = &mut program;
        crate::common::storage_textures(module, &key, ShaderStage::Compute, reflection)
            .unwrap_or_else(|e| panic!("{e}"));
        valid(&program.module);
        let mut machine = program.machine(|value| match value {
            // Rows of four texels, a view of four by four.
            HelperValue::TexelLayout { slot } if slot == named => Value::Parts(alloc::vec![
                parts(u, &[4, 4, 4, 4]),
                parts(u, &[1, 0, 0, 0]),
            ]),
            other => panic!("{other:?}"),
        });
        let bound = |at: u32| {
            let mut globals = program.module.global_variables.iter();
            let found = globals.find(|(_, g)| {
                let own = g.binding.as_ref();
                own.is_some_and(|rb| rb.group == 0 && rb.binding == at)
            });
            found.expect("a variable").0
        };
        machine.globals.insert(bound(a), parts(u, &[0; 16]));
        machine.enter(Vec::new());
        let mut want = [0; 16];
        want[6] = 7;
        assert_eq!(machine.globals[&bound(a)].words(), want, "{named}");
        let stored = Texture::Store {
            image: bound(b),
            coordinate: parts(u, &[3, 2]),
            layer: None,
            value: parts(u, &[8; 4]),
        };
        assert_eq!(machine.textures, [stored], "{named} beside {other}");
    }
}

/// A storage texture named to go through a buffer without a format of its own is refused by name, whichever slot it has;
/// one the key does not name keeps its texture.
#[test]
fn a_storage_texture_named_without_its_format_is_refused() {
    for named in [0, 5, 31, 32, 40, 63] {
        for slot in [named, named ^ 1, (named + 32) % 64] {
            let at = binding(SlotKind::Storage, slot);
            let mut program = program(
                ShaderStage::Compute,
                &[],
                &format!(
                    "@group(0) @binding({at}) var a: texture_storage_2d<r32uint, write>;
                     @compute @workgroup_size(1) fn main() {{ textureStore(a, vec2<u32>(2u, 1u), vec4<u32>(7u)); }}"
                ),
            );
            let key = VariantKey {
                texels_through_buffer: 1 << named,
                ..Default::default()
            };
            let Program {
                module, reflection, ..
            } = &mut program;
            let done =
                crate::common::storage_textures(module, &key, ShaderStage::Compute, reflection);
            let want = match slot == named {
                true => Err(crate::ConvertError::Unsupported("StorageFormat")),
                false => Ok(()),
            };
            assert_eq!(done.map(|_| ()), want, "slot {slot} where {named} is named");
        }
    }
}

/// A storage texture declared in one format is of the bound view's where the key names its slot, whichever slot it is, and
/// of its own where the key names another.
#[test]
fn a_storage_texture_takes_the_format_named_for_its_slot() {
    use naga::StorageFormat as F;
    for (named, other) in neighbours(&[0, 1, 31, 32, 62, 63]) {
        let [a, b] = [named, other].map(|slot| binding(SlotKind::Storage, slot));
        let mut program = program(
            ShaderStage::Compute,
            &[],
            &format!(
                "@group(0) @binding({a}) var a: texture_storage_2d<rgba16uint, write>;
                 @group(0) @binding({b}) var b: texture_storage_2d<rgba16uint, write>;
                 @compute @workgroup_size(1) fn main() {{
                     textureStore(a, vec2<u32>(2u, 1u), vec4<u32>(7u));
                     textureStore(b, vec2<u32>(3u, 2u), vec4<u32>(8u));
                 }}"
            ),
        );
        let key = VariantKey {
            storage_formats: alloc::vec![(named, Format::Rgba8Uint)],
            ..Default::default()
        };
        let Program {
            module, reflection, ..
        } = &mut program;
        crate::common::storage_textures(module, &key, ShaderStage::Compute, reflection)
            .unwrap_or_else(|e| panic!("{e}"));
        valid(module);
        let format = |at: u32| {
            let mut globals = module.global_variables.iter();
            let at = |g: &naga::GlobalVariable| g.binding.is_some_and(|rb| rb.binding == at);
            let ty = globals.find(|(_, g)| at(g)).expect("a variable").1.ty;
            match module.types[ty].inner {
                TypeInner::Image {
                    class: ImageClass::Storage { format, .. },
                    ..
                } => format,
                ref other => panic!("{other:?}"),
            }
        };
        assert_eq!(
            (format(a), format(b)),
            (F::Rgba8Uint, F::Rgba16Uint),
            "{named}"
        );
    }
}

/// Each of several storage textures takes the format named for its own slot, wherever among the key's its slot is, and one
/// the key does not name keeps its own.
#[test]
fn each_storage_texture_takes_the_format_named_for_it() {
    use naga::StorageFormat as F;
    let slots = [5, 2, 9, 7];
    let declared: String = slots
        .iter()
        .map(|&slot| {
            let at = binding(SlotKind::Storage, slot);
            format!("@group(0) @binding({at}) var t{slot}: texture_storage_2d<rgba16uint, write>;")
        })
        .collect();
    let text = format!("{declared} @compute @workgroup_size(1) fn main() {{}}");
    let mut program = program(ShaderStage::Compute, &[], &text);
    let key = VariantKey {
        storage_formats: alloc::vec![
            (2, Format::Rgba8Uint),
            (5, Format::R32Uint),
            (9, Format::Rgba32Uint),
        ],
        ..Default::default()
    };
    let Program {
        module, reflection, ..
    } = &mut program;
    crate::common::storage_textures(module, &key, ShaderStage::Compute, reflection)
        .unwrap_or_else(|e| panic!("{e}"));
    let formats: Vec<_> = module
        .global_variables
        .iter()
        .map(|(_, g)| match module.types[g.ty].inner {
            TypeInner::Image {
                class: ImageClass::Storage { format, .. },
                ..
            } => format,
            ref other => panic!("{other:?}"),
        })
        .collect();
    assert_eq!(
        formats,
        [F::R32Uint, F::Rgba8Uint, F::Rgba32Uint, F::Rgba16Uint]
    );
}
