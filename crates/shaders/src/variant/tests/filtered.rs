//! Filtering and addressing in the program (`filter_in_shader`, `border_in_shader`), beside
//! Direct3D's rules for the texels a sample reads (functional specification, 7.18), worked out here.

use super::*;
use wcontainers_gpu::resource::AddressMode;

/// The textures' size at level 0 (depth or layers last), and their levels.
const SIZE: [u32; 3] = [16, 8, 4];
const LEVELS: u32 = 5;

/// A sampler's state, border colour and bias, the view's components (a bit each from red) and its clamp: `linear` filters where a
/// sample is minified, `magnified_linear` where it is magnified.
#[derive(Clone, Copy, Debug)]
struct State {
    linear: bool,
    magnified_linear: bool,
    mip_linear: bool,
    anisotropy: u32,
    modes: [AddressMode; 3],
    range: [f32; 2],
    border: [f32; 4],
    components: u32,
    bias: f32,
    min_lod: f32,
    levels: u32,
}

const PLAIN: State = State {
    linear: false,
    magnified_linear: false,
    mip_linear: false,
    anisotropy: 1,
    modes: [AddressMode::Clamp; 3],
    range: [0.0, 100.0],
    border: [0.25, 0.5, 0.75, 0.125],
    components: 0b1111,
    bias: 0.0,
    min_lod: 0.0,
    levels: LEVELS,
};

/// The helper block's value for `value` of a program filtering the texture of slot `slot` through sampler
/// [`S`]; another slot's value fails the test.
fn helper_value(state: &State, slot: u32, value: HelperValue) -> Value {
    match value {
        HelperValue::SamplerState { sampler: S } => {
            let [least_filter, most_filter] = [state.linear, state.magnified_linear].map(u32::from);
            let [u_mode, v_mode, w_mode] = state.modes.map(|m| m as u32);
            let [least, most] = state.range.map(f32::to_bits);
            Value::Parts(alloc::vec![
                parts(
                    u,
                    &[
                        least_filter,
                        most_filter,
                        u32::from(state.mip_linear),
                        u_mode
                    ]
                ),
                parts(u, &[v_mode, w_mode, state.anisotropy, least]),
                parts(u, &[most, 77, 77, 77]),
            ])
        }
        HelperValue::BorderColor { sampler: S } => vec4(state.border),
        HelperValue::TextureComponents { texture } if texture == slot => u(state.components),
        HelperValue::LodBias { sampler: S } => f(state.bias),
        HelperValue::MinLod { texture } if texture == slot => {
            parts(u, &[state.min_lod.to_bits(), state.levels])
        }
        HelperValue::TextureLevels { texture } if texture == slot => u(state.levels),
        other => panic!("{other:?}"),
    }
}

/// What the texel at `at` (its layer or depth last) of `level` holds: a colour naming its place, or
/// one number of it.
fn texel([x, y, z]: [i32; 3], level: i32) -> [f32; 4] {
    [x as f32, y as f32, z as f32, level as f32]
}

fn depth_of([x, y, z, level]: [f32; 4]) -> f32 {
    x + y * 16.0 + z * 256.0 + level * 1024.0
}

/// The output of `value`, taken of the texture of slot `slot` through sampler [`S`] filtered in the
/// program, whose loads give [`texel`]; `deep` for a depth texture.
fn taken(value: &str, slot: u32, deep: bool, state: &State, extra: &VariantKey) -> [f32; 4] {
    ran(value, slot, deep, state, extra).0
}

/// The output of `value` as [`taken`] gives it, and the coordinate and level of each texel the program
/// loads, in order.
fn ran(
    value: &str,
    slot: u32,
    deep: bool,
    state: &State,
    extra: &VariantKey,
) -> ([f32; 4], Vec<([i32; 2], i32)>) {
    let program = sampling(value, true, &[(slot, S)]).rewritten(&VariantKey {
        filter_in_shader: 1 << slot,
        ..extra.clone()
    });
    assert!(program.functions().contains(&"filter_2"), "{value}");
    let mut machine = program
        .machine(|value| helper_value(state, slot, value))
        .textured(|t| match t {
            Texture::Load {
                coordinate,
                layer,
                level,
                sample: None,
                ..
            } => {
                let mut at: Vec<i32> = coordinate.words().iter().map(|w| w.cast_signed()).collect();
                at.extend(layer.as_ref().map(|l| l.bits().cast_signed()));
                at.resize(3, 0);
                let level = level.as_ref().expect("a level").bits().cast_signed();
                let sizes = SIZE.map(|n| (n >> level).max(1) as i32);
                for (k, (&at, n)) in at.iter().zip(sizes).enumerate() {
                    // Layers are not halved from level to level.
                    let n = if k == 2 && layer.is_some() {
                        SIZE[2] as i32
                    } else {
                        n
                    };
                    assert!((0..n).contains(&at), "{at} of {n} on axis {k}");
                }
                assert!((0..LEVELS as i32).contains(&level));
                let texel = texel([at[0], at[1], at[2]], level);
                if deep {
                    f(depth_of(texel))
                } else {
                    vec4(texel)
                }
            }
            Texture::Size { level, .. } => {
                assert_eq!(level, &Some(i(0)));
                let axes = if slot == VOLUME { 3 } else { 2 };
                parts(u, &SIZE[..axes])
            }
            Texture::Levels(_) => u(LEVELS),
            Texture::Layers(_) => u(SIZE[2]),
            other => panic!("{other:?}"),
        });
    let end = machine.enter(program.arguments(|_| coordinate()));
    let out = located(&program.outputs(end), 0).floats();
    let image = bound_texture(&program, slot);
    let mut loads = Vec::new();
    for t in &machine.textures {
        let of = match t {
            Texture::Load {
                image,
                coordinate,
                level,
                ..
            } => {
                let at = coordinate.words();
                let level = level.as_ref().expect("a level").bits().cast_signed();
                loads.push(([at[0], at[1]].map(u32::cast_signed), level));
                image
            }
            Texture::Size { image, .. } | Texture::Levels(image) | Texture::Layers(image) => image,
            other => panic!("{other:?}"),
        };
        assert_eq!(*of, image, "{t:?}");
    }
    ([out[0], out[1], out[2], out[3]], loads)
}

/// A nearest sample of each shape of texture, at a level it names, reads the one texel it falls in,
/// moved by its texel offset, on its layer (clamped to the layers, a signed index or not); a depth
/// texture gives the depth. A border on every axis, the third too where the texture has none, is no part
/// of a texel within.
#[test]
fn a_nearest_sample_reads_the_texel_it_falls_in() {
    // (0.6, 0.7, 0.8) falls in (9, 5, 3) of 16 by 8 by 4, and in (2, 1, 0) of 4 by 2 by 1.
    let xy = "vec2<f32>(0.6, 0.7)";
    let xyz = "vec3<f32>(0.6, 0.7, 0.8)";
    let moved = "vec2<i32>(3, -2)";
    let bordered = State {
        modes: [AddressMode::Border; 3],
        ..PLAIN
    };
    for (value, slot, want) in [
        (
            format!("textureSampleLevel(t, s, {xy}, 0.0)"),
            T,
            texel([9, 5, 0], 0),
        ),
        (
            format!("textureSampleLevel(t, s, {xy}, 2.0)"),
            T,
            texel([2, 1, 0], 2),
        ),
        (
            format!("textureSampleLevel(t, s, {xy}, 0.0, {moved})"),
            T,
            texel([12, 3, 0], 0),
        ),
        (
            format!("textureSampleLevel(layered, s, {xy}, 2, 0.0)"),
            LAYERED,
            texel([9, 5, 2], 0),
        ),
        (
            format!("textureSampleLevel(layered, s, {xy}, 3u, 1.0)"),
            LAYERED,
            texel([4, 2, 3], 1),
        ),
        (
            format!("textureSampleLevel(layered, s, {xy}, 4, 0.0)"),
            LAYERED,
            texel([9, 5, 3], 0),
        ),
        (
            format!("textureSampleLevel(layered, s, {xy}, -1, 0.0, {moved})"),
            LAYERED,
            texel([12, 3, 0], 0),
        ),
        (
            format!("textureSampleLevel(volume, s, {xyz}, 0.0)"),
            VOLUME,
            texel([9, 5, 3], 0),
        ),
        (
            format!("textureSampleLevel(volume, s, {xyz}, 0.0, vec3<i32>(1, 2, -1))"),
            VOLUME,
            texel([10, 7, 2], 0),
        ),
        (
            format!("textureSampleLevel(volume, s, {xyz}, 2.0)"),
            VOLUME,
            texel([2, 1, 0], 2),
        ),
    ] {
        for state in [PLAIN, bordered] {
            let got = taken(&value, slot, false, &state, &VariantKey::default());
            assert_eq!(got, want, "{value}, {:?}", state.modes);
        }
    }
    for (value, slot, [x, y, layer], level) in [
        (format!("depth, s, {xy}, 0"), DEPTH, [9, 5, 0], 0),
        (format!("depth, s, {xy}, 1"), DEPTH, [4, 2, 0], 1),
        (format!("depths, s, {xy}, 2, 1"), DEPTHS, [4, 2, 2], 1),
    ] {
        let value = format!("vec4<f32>(textureSampleLevel({value}))");
        let want = depth_of(texel([x, y, layer], level));
        for state in [PLAIN, bordered] {
            let got = taken(&value, slot, true, &state, &VariantKey::default());
            assert_eq!(got, [want; 4], "{value}, {:?}", state.modes);
        }
    }
}

/// Textures of two shapes in one program are each read through the library's function for their own, and a
/// texture stored as the integers of a normalised format through one that decodes them.
#[test]
fn each_texture_is_filtered_by_its_own_shapes_function() {
    let xy = "vec2<f32>(0.6, 0.7)";
    let value = format!(
        "textureSampleLevel(t, s, {xy}, 0.0) + textureSampleLevel(layered, s, {xy}, 2, 0.0)
         + textureSampleLevel(volume, s, vec3<f32>(0.6, 0.7, 0.8), 0.0)"
    );
    let program =
        sampling(&value, true, &[(T, S), (LAYERED, S), (VOLUME, S)]).rewritten(&VariantKey {
            filter_in_shader: 1 << LAYERED | 1 << VOLUME,
            decoded: alloc::vec![(T, wcontainers_gpu::format::Format::Rgba8Unorm)],
            ..Default::default()
        });
    assert!(program.functions().contains(&"decode_texel"));
    let [layered, volume] = ["layered", "volume"].map(|n| Machine::new(&program.module).named(n));
    let asked = core::cell::RefCell::new(Vec::new());
    let mut machine = program
        .machine(|value| {
            let slot = match value {
                HelperValue::TextureComponents { texture } => {
                    asked.borrow_mut().push(texture);
                    texture
                }
                _ => LAYERED,
            };
            helper_value(&PLAIN, slot, value)
        })
        .textured(move |t| match t {
            Texture::Load { image, layer, .. } => match (*image == layered, layer) {
                (true, Some(layer)) => {
                    assert_eq!(layer, &i(2));
                    vec4([1.0, 2.0, 3.0, 4.0])
                }
                (false, None) if *image == volume => vec4([10.0, 20.0, 30.0, 40.0]),
                _ => parts(u, &[51, 102, 153, 255]),
            },
            Texture::Size { image, .. } if *image == volume => parts(u, &SIZE),
            Texture::Size { .. } => parts(u, &SIZE[..2]),
            Texture::Levels(_) => u(LEVELS),
            Texture::Layers(_) => u(SIZE[2]),
            other => panic!("{other:?}"),
        });
    // Each filtered texture's components are its own slot's, the decoded one's among them.
    let mut slots = asked.into_inner();
    slots.sort_unstable();
    assert_eq!(slots, [T, LAYERED, VOLUME]);
    let end = machine.enter(program.arguments(|_| coordinate()));
    let got = located(&program.outputs(end), 0).floats();
    let want = [51.0f32, 102.0, 153.0, 255.0].map(|c| c / 255.0);
    let want: Vec<f32> = want
        .iter()
        .zip([[1.0, 10.0], [2.0, 20.0], [3.0, 30.0], [4.0, 40.0]])
        .map(|(c, [a, b])| c + a + b)
        .collect();
    assert_eq!(got, want);
}

/// A cube is not filtered in the program, whose faces meet at edges the library does not know, and is
/// refused by its own name.
#[test]
fn a_cube_is_refused_by_its_own_name() {
    let refused =
        sampling("textureSample(cube, s, v.xyz)", true, &[(CUBE, S)]).refused(&VariantKey {
            filter_in_shader: 1 << CUBE,
            ..Default::default()
        });
    let name = crate::refusal::FILTER_IN_SHADER_ON_CUBE;
    assert_eq!(refused, Some(ConvertError::Unsupported(name)));
}

/// The level a sample takes, by each way a program names it: from the coordinate's own slopes, those
/// moved by a bias, the longer of the two gradients it names, or the level itself; a sampler's bias
/// is added to each, and the sum is kept in the sampler's range, not below the resource's clamp, and
/// among the levels there are (the view's, or the helper block's under `TEXTURE_INFO`).
#[test]
fn a_filtered_samples_level_follows_each_way_to_name_it() {
    // The coordinate moves (1/4, 1/8) of 16 by 8 to the right, which is (4, 1) texels, and
    // (-1/8, 1/2) down, (-2, 4) texels: the longer is the square root of 20.
    let own = 0.5 * f32::log2(20.0);
    let nearest = |level: f32, most: u32| (level + 0.5).floor().clamp(0.0, most as f32 - 1.0);
    let grad =
        |x: &str, y: &str| format!("textureSampleGrad(t, s, v.xy, vec2<f32>({x}), vec2<f32>({y}))");
    for (value, level) in [
        (String::from("textureSample(t, s, v.xy)"), own),
        (
            String::from("textureSampleBias(t, s, v.xy, 1.0)"),
            own + 1.0,
        ),
        (
            String::from("textureSampleBias(t, s, v.xy, -1.5)"),
            own - 1.5,
        ),
        (grad("0.25, 0.0", "0.0, 0.125"), 2.0),
        (grad("0.0625, 0.0", "0.0, 1.0"), 3.0),
        (grad("0.0, 0.25", "0.0, 0.125"), 1.0),
        (String::from("textureSampleLevel(t, s, v.xy, 1.0)"), 1.0),
        (String::from("textureSampleLevel(t, s, v.xy, 3.75)"), 3.75),
    ] {
        for (state, taken_level) in [
            (PLAIN, level),
            (State { bias: 1.0, ..PLAIN }, level + 1.0),
            (
                State {
                    bias: -2.0,
                    ..PLAIN
                },
                level - 2.0,
            ),
            (
                State {
                    range: [2.0, 2.5],
                    ..PLAIN
                },
                level.clamp(2.0, 2.5),
            ),
            (
                State {
                    min_lod: 3.0,
                    ..PLAIN
                },
                level.max(3.0),
            ),
            (
                // The resource's clamp holds past the sampler's largest level.
                State {
                    range: [0.0, 1.0],
                    min_lod: 3.0,
                    ..PLAIN
                },
                3.0,
            ),
            (State { levels: 2, ..PLAIN }, level),
        ] {
            let key = VariantKey {
                lod_bias: if state.bias == 0.0 { 0 } else { 1 << S },
                min_lod_clamped: if state.min_lod == 0.0 { 0 } else { 1 << T },
                flags: match state.levels {
                    LEVELS => VariantFlags::empty(),
                    _ => VariantFlags::TEXTURE_INFO,
                },
                ..Default::default()
            };
            let got = taken(&value, T, false, &state, &key);
            assert_eq!(
                got[3],
                nearest(taken_level, state.levels),
                "{value}, {state:?}"
            );
        }
    }
}

/// Texel `i` of `n` under an address mode, or none for the border.
fn addressed(i: i32, n: i32, mode: AddressMode) -> Option<i32> {
    match mode {
        AddressMode::Repeat => Some(i.rem_euclid(n)),
        AddressMode::Mirror => {
            let i = i.rem_euclid(2 * n);
            Some(if i < n { i } else { 2 * n - 1 - i })
        }
        AddressMode::Clamp => Some(i.clamp(0, n - 1)),
        AddressMode::Border => (0..n).contains(&i).then_some(i),
        AddressMode::MirrorOnce => Some((if i < 0 { -i - 1 } else { i }).min(n - 1)),
    }
}

const MODES: [AddressMode; 5] = [
    AddressMode::Repeat,
    AddressMode::Mirror,
    AddressMode::Clamp,
    AddressMode::Border,
    AddressMode::MirrorOnce,
];

/// A linear sample weighs the texels around its place by their distance, each found by its axis's
/// address mode, the border's colour outside; the border reads as a texel of the view's format, zero
/// in a colour it lacks and one in an alpha. Places a quarter of a texel apart, which the filter's
/// eighth bit of precision holds exactly.
#[test]
fn a_linear_sample_weighs_the_texels_around_it() {
    for (across, down) in MODES.into_iter().zip(MODES.into_iter().cycle().skip(2)) {
        for components in [0b0001, 0b0011, 0b0111, 0b1000, 0b1111] {
            let state = State {
                magnified_linear: true,
                // A texture of two axes has none for the third mode.
                modes: [across, down, AddressMode::Border],
                components,
                ..PLAIN
            };
            let border: [f32; 4] = core::array::from_fn(|c| match c {
                c if components >> c & 1 != 0 => state.border[c],
                3 => 1.0,
                _ => 0.0,
            });
            for [x, y] in [
                [4.75, 3.25],
                [0.25, 7.75],
                [-0.25, 0.0],
                [-3.5, 9.25],
                [16.25, -1.75],
                [30.5, 17.0],
                // Far outside, between the last texel of one repeat and the first of the next.
                [304.25, -256.25],
            ] {
                // The place in texels, from the texture's corner.
                let (left, top) = (f32::floor(x - 0.5), f32::floor(y - 0.5));
                let (fx, fy) = (x - 0.5 - left, y - 0.5 - top);
                let mut want = [0.0f32; 4];
                for (dx, dy, weight) in [
                    (0, 0, (1.0 - fx) * (1.0 - fy)),
                    (1, 0, fx * (1.0 - fy)),
                    (0, 1, (1.0 - fx) * fy),
                    (1, 1, fx * fy),
                ] {
                    let column = addressed(left as i32 + dx, 16, across);
                    let line = addressed(top as i32 + dy, 8, down);
                    let colour = match (column, line) {
                        (Some(column), Some(line)) => texel([column, line, 0], 0),
                        _ => border,
                    };
                    for (sum, c) in want.iter_mut().zip(colour) {
                        *sum += weight * c;
                    }
                }
                let value = format!(
                    "textureSampleLevel(t, s, vec2<f32>({:?}, {:?}), 0.0)",
                    x / 16.0,
                    y / 8.0
                );
                let got = taken(&value, T, false, &state, &VariantKey::default());
                assert_eq!(got, want, "{x} {y} {across:?} {down:?} {components}");
            }
        }
    }
}

/// A linear mip filter blends the two levels beside the level taken, and a gather gives one component
/// of the four texels around its place at level 0, from the lower left round to the upper left
/// (Direct3D's order), moved by its offset.
#[test]
fn a_mip_filter_blends_two_levels_and_a_gather_gives_four_texels() {
    let state = State {
        mip_linear: true,
        ..PLAIN
    };
    // (0.6, 0.7) falls in (4, 2) of level 1 and (2, 1) of level 2.
    let value = "textureSampleLevel(t, s, vec2<f32>(0.6, 0.7), 1.25)";
    let got = taken(value, T, false, &state, &VariantKey::default());
    assert_eq!(got, [3.5, 1.75, 0.0, 1.25]);
    // At a level itself nothing of the next is read: a texel of it that is no number would be blended in.
    let whole = value.replace("1.25", "1.0");
    let (got, loads) = ran(&whole, T, false, &state, &VariantKey::default());
    assert_eq!((got, loads), ([4.0, 2.0, 0.0, 1.0], vec![([4, 2], 1)]));
    // (0.6, 0.7) is at (9.6, 5.6): the texels 9 and 10, 5 and 6.
    let gathered =
        |value: &str, slot, deep| taken(value, slot, deep, &PLAIN, &VariantKey::default());
    let xy = "vec2<f32>(0.6, 0.7)";
    assert_eq!(
        gathered(&format!("textureGather(0, t, s, {xy})"), T, false),
        [9.0, 10.0, 10.0, 9.0]
    );
    assert_eq!(
        gathered(
            &format!("textureGather(1, t, s, {xy}, vec2<i32>(2, -3))"),
            T,
            false
        ),
        [3.0, 3.0, 2.0, 2.0]
    );
    assert_eq!(
        gathered(
            &format!("textureGather(2, layered, s, {xy}, 2)"),
            LAYERED,
            false
        ),
        [2.0; 4]
    );
    let depths = [[9, 6], [10, 6], [10, 5], [9, 5]].map(|[x, y]| depth_of(texel([x, y, 0], 0)));
    assert_eq!(
        gathered(&format!("textureGather(depth, s, {xy})"), DEPTH, true),
        depths
    );
}

/// A sample at a level of detail of zero or below is magnified and filtered by the sampler's magnification
/// filter at level 0, one above by its minification filter (functional specification, 7.18.7).
#[test]
fn magnified_and_minified_samples_have_their_own_filters() {
    // (0.6, 0.7) of 16 by 8 is at (9.6, 5.6): in texel (9, 5), and a linear sample's is (9.1, 5.1), to an
    // eighth bit of precision 9 and 26/256.
    let nearest = [9.0, 5.0, 0.0, 0.0];
    let linear = [9.0 + 26.0 / 256.0, 5.0 + 26.0 / 256.0, 0.0, 0.0];
    for minified in [false, true] {
        for magnified in [false, true] {
            for mip_linear in [false, true] {
                let state = State {
                    linear: minified,
                    magnified_linear: magnified,
                    mip_linear,
                    ..PLAIN
                };
                for (level, by) in [("-1.5", magnified), ("0.0", magnified), ("0.001", minified)] {
                    let value = format!("textureSampleLevel(t, s, vec2<f32>(0.6, 0.7), {level})");
                    let got = taken(&value, T, false, &state, &VariantKey::default());
                    let want = if by { linear } else { nearest };
                    assert_eq!(got, want, "level {level}, {state:?}");
                }
            }
        }
    }
}

/// A linear filter weighs texels and levels by eight bits of fraction (functional specification, 7.18.8 and
/// 7.18.9: a coordinate and a level of detail are fixed-point numbers with eight fractional bits).
#[test]
fn weights_have_eight_fractional_bits() {
    let state = State {
        linear: true,
        magnified_linear: true,
        ..PLAIN
    };
    for (x, steps) in [
        (4.3f32, 77.0),
        (4.001, 0.0),
        (4.0025, 1.0),
        (4.998, 255.0),
        (4.999, 256.0),
    ] {
        let value = format!(
            "textureSampleLevel(t, s, vec2<f32>({:?}, 0.5), 0.0)",
            (x + 0.5) / 16.0
        );
        let got = taken(&value, T, false, &state, &VariantKey::default());
        assert_eq!(got[0], 4.0 + steps / 256.0, "{x}");
    }
    let state = State {
        mip_linear: true,
        ..PLAIN
    };
    for (level, steps) in [
        (1.3f32, 77.0),
        (1.001, 0.0),
        (1.0025, 1.0),
        (1.998, 255.0),
        (1.999, 256.0),
    ] {
        let value = format!("textureSampleLevel(t, s, vec2<f32>(0.5, 0.5), {level:?})");
        let got = taken(&value, T, false, &state, &VariantKey::default());
        assert_eq!(got[3], 1.0 + steps / 256.0, "{level}");
    }
}

/// An anisotropic sample takes as many taps as its footprint is longer than wide, at most as many as the
/// sampler allows, spread evenly along the longer gradient about its place, at the level of detail of the
/// footprint cut among them (functional specification, 7.18.11): the texels its taps fall in, worked out
/// here, are read in order and averaged.
#[test]
fn an_anisotropic_sample_spreads_its_taps_along_the_longer_gradient() {
    // The gradients in texels of 16 by 8, and the place (8.25, 4.25).
    let along = [8.0, 0.0];
    let across = [0.0, 2.0];
    for (dx, dy, most, taps, level) in [
        // Four times as long: four taps of a footprint of two texels.
        (along, across, 16, 4, 1),
        (across, along, 16, 4, 1),
        ([0.0, 8.0], [2.0, 0.0], 16, 4, 1),
        ([-8.0, 0.0], [0.0, 2.0], 4, 4, 1),
        // As many as the sampler allows, of a footprint of four.
        (along, across, 2, 2, 2),
        (across, along, 2, 2, 2),
        // A footprint that is no whole number of times as long as wide takes one tap more
        // (`EXT_texture_filter_anisotropic`: N = min(ceil(Pmax / Pmin), maxAniso), log2(Pmax / N)).
        ([6.0, 0.0], [0.0, 4.0], 16, 2, 2),
        ([12.0, 0.0], [0.0, 5.0], 16, 3, 2),
        // One narrower than a texel, magnified.
        ([4.0, 0.0], [0.0, 0.5], 8, 8, 0),
        ([18.0, 0.0], [0.0, 2.0], 9, 9, 1),
        // A sampler without anisotropy, and a footprint with no width: one tap of the longer.
        (along, across, 1, 1, 3),
        (along, [0.0, 0.0], 16, 1, 3),
        // As wide as long: one tap.
        ([4.0, 0.0], [0.0, 4.0], 16, 1, 2),
    ] {
        let state = State {
            anisotropy: most,
            // No tap leaves the texture downwards.
            modes: [AddressMode::Clamp, AddressMode::Repeat, AddressMode::Clamp],
            ..PLAIN
        };
        let [ddx, ddy] = [dx, dy].map(|[x, y]: [f32; 2]| [x / 16.0, y / 8.0]);
        let value = format!(
            "textureSampleGrad(t, s, vec2<f32>({:?}, {:?}), vec2<f32>({:?}, {:?}), vec2<f32>({:?}, {:?}))",
            8.25 / 16.0,
            4.25 / 8.0,
            ddx[0],
            ddx[1],
            ddy[0],
            ddy[1],
        );
        let longer = match dx[0].hypot(dx[1]) >= dy[0].hypot(dy[1]) {
            true => dx,
            false => dy,
        };
        let scale = 0.5f32.powi(level);
        let want: Vec<([i32; 2], i32)> = (0..taps)
            .map(|k| {
                let at = (2 * k + 1 - taps) as f32 / (2 * taps) as f32;
                let place = [8.25 + at * longer[0], 4.25 + at * longer[1]];
                let [column, line] = place.map(|v| (v * scale).floor() as i32);
                let size = [16 >> level, 8 >> level];
                (
                    [column.clamp(0, size[0] - 1), line.clamp(0, size[1] - 1)],
                    level,
                )
            })
            .collect();
        let (got, loads) = ran(&value, T, false, &state, &VariantKey::default());
        assert_eq!(loads, want, "{dx:?} {dy:?} of {most}");
        let mean = |of: fn(&([i32; 2], i32)) -> i32| {
            want.iter().map(of).sum::<i32>() as f32 / want.len() as f32
        };
        let means = [mean(|t| t.0[0]), mean(|t| t.0[1]), 0.0, level as f32];
        for (got, want) in got.into_iter().zip(means) {
            assert!(
                (got - want).abs() < 1e-5,
                "{got} of {want}: {dx:?} {dy:?} of {most}"
            );
        }
    }
}

/// A resource's clamp past the view's last level leaves a filtered sample no level: it reads zero, and so does a
/// gather, which reads level 0, under a clamp of one or more.
#[test]
fn a_filtered_sample_past_its_clamp_reads_zero() {
    let at = |value: &str, clamp: f32| {
        let state = State {
            min_lod: clamp,
            ..PLAIN
        };
        let key = VariantKey {
            min_lod_clamped: 1 << T,
            ..Default::default()
        };
        taken(value, T, false, &state, &key)
    };
    let sample = "textureSampleLevel(t, s, vec2<f32>(0.6, 0.7), 0.0)";
    let gather = "textureGather(0, t, s, vec2<f32>(0.6, 0.7))";
    let read = [9.0, 10.0, 10.0, 9.0];
    // Five levels: the last is level 4.
    assert_eq!(at(sample, 4.0)[3], 4.0);
    assert_eq!(at(sample, 4.25), [0.0; 4]);
    for (clamp, want) in [(0.0, read), (0.75, read), (1.0, [0.0; 4]), (4.25, [0.0; 4])] {
        assert_eq!(at(gather, clamp), want, "{clamp}");
    }
}

/// A sample that names level 0 without a value, as the DXBC route's are, is filtered at level 0, moved by the
/// sampler's bias.
#[test]
fn a_sample_of_level_zero_is_filtered_there() {
    for (bias, level) in [(0.0, 0.0), (2.0, 2.0)] {
        let mut program = sampling(
            "textureSampleLevel(t, s, vec2<f32>(0.6, 0.7), 3.0)",
            true,
            &[(T, S)],
        );
        each_function(&mut program.module, |f| {
            for (_, e) in f.expressions.iter_mut() {
                if let Expression::ImageSample { level, .. } = e {
                    *level = SampleLevel::Zero;
                }
            }
        });
        let program = program.rewritten(&VariantKey {
            filter_in_shader: 1 << T,
            lod_bias: 1 << S,
            ..Default::default()
        });
        let state = State { bias, ..PLAIN };
        let mut machine = program
            .machine(|value| helper_value(&state, T, value))
            .textured(|t| match t {
                Texture::Load { level, .. } => f_of(level.as_ref().expect("a level").bits()),
                Texture::Size { .. } => parts(u, &SIZE[..2]),
                Texture::Levels(_) => u(LEVELS),
                other => panic!("{other:?}"),
            });
        let out = program.outputs(machine.enter(program.arguments(|_| coordinate())));
        assert_eq!(located(&out, 0), &vec4([level; 4]));
    }
}

/// Four times a whole number, as a colour.
fn f_of(v: u32) -> Value {
    vec4([v as f32; 4])
}

/// Two samples of textures of one shape share the library's functions: the second adds its own callee alone.
#[test]
fn samples_of_one_shape_share_the_library() {
    let functions = |value: &str, pairs: &[(u32, u32)]| {
        let program = sampling(value, true, pairs).rewritten(&VariantKey {
            filter_in_shader: 1 << T,
            ..Default::default()
        });
        let names = program.functions().into_iter().map(String::from);
        names.collect::<Vec<String>>()
    };
    let one = "textureSampleLevel(t, s, v.xy, 0.0)";
    let two = "textureSampleLevel(t, s, v.xy, 0.0) + textureSampleLevel(t, other, v.xy, 0.0)";
    let mut alone = functions(one, &[(T, S)]);
    let mut both = functions(two, &[(T, S), (T, OTHER)]);
    alone.push(String::from("filter_9"));
    alone.sort_unstable();
    both.sort_unstable();
    assert_eq!(both, alone);
}

/// A comparison through a sampler whose border the program would apply is refused by name: a device alone
/// compares.
#[test]
fn a_comparison_has_no_border_in_the_program() {
    let value = "vec4<f32>(textureSampleCompare(depth, compared, v.xy, 0.5))";
    let refused = |key: &VariantKey| sampling(value, true, &[(DEPTH, 10)]).refused(key);
    assert_eq!(
        refused(&VariantKey {
            border_in_shader: 1 << 10,
            ..Default::default()
        }),
        Some(ConvertError::Unsupported("BorderInShaderOnComparison"))
    );
    assert_eq!(
        refused(&VariantKey {
            filter_in_shader: 1 << DEPTH,
            ..Default::default()
        }),
        None
    );
}

/// A linear sample of a volume weighs the eight texels around its place, and one of a layered texture the four of its
/// layer, each axis found by its own address mode, moved by the texel offset.
#[test]
fn a_linear_sample_of_a_volume_weighs_eight_texels() {
    let modes = [
        AddressMode::Repeat,
        AddressMode::Mirror,
        AddressMode::Border,
    ];
    let turned = [
        modes,
        [modes[1], modes[2], modes[0]],
        [modes[2], modes[0], modes[1]],
    ];
    for modes in turned {
        let state = State {
            linear: true,
            magnified_linear: true,
            modes,
            ..PLAIN
        };
        for (place, offset) in [
            ([4.75f32, 3.25, 2.5], [0, 0, 0]),
            ([0.25, 7.75, 3.75], [1, 2, -3]),
            ([15.75, -0.25, -0.5], [-2, 1, 3]),
            ([-3.5, 9.25, 6.25], [0, -4, 0]),
        ] {
            for (level, sizes) in [(0, [16, 8, 4]), (1, [8, 4, 2])] {
                // The place in texels of the level, half a texel in from the first centre.
                let at: [f32; 3] = core::array::from_fn(|k| place[k] - 0.5);
                let mut want = [0.0f32; 4];
                for corner in 0..8 {
                    let mut weight = 1.0;
                    let mut texel_at = [Some(0); 3];
                    for k in 0..3 {
                        let past = corner >> k & 1;
                        let part = at[k] - at[k].floor();
                        weight *= if past == 1 { part } else { 1.0 - part };
                        let i = at[k].floor() as i32 + past + offset[k];
                        texel_at[k] = addressed(i, sizes[k], modes[k]);
                    }
                    let colour = match texel_at {
                        [Some(x), Some(y), Some(z)] => texel([x, y, z], level),
                        _ => state.border,
                    };
                    for (sum, c) in want.iter_mut().zip(colour) {
                        *sum += weight * c;
                    }
                }
                let [x, y, z] = core::array::from_fn(|k| place[k] / sizes[k] as f32);
                let [i, j, k] = offset;
                let value = format!(
                    "textureSampleLevel(volume, s, vec3<f32>({x:?}, {y:?}, {z:?}), {level}.0, vec3<i32>({i}, {j}, {k}))"
                );
                let got = taken(&value, VOLUME, false, &state, &VariantKey::default());
                assert_eq!(got, want, "{place:?} {offset:?} {modes:?} at {level}");
            }
        }
        // A layer is no axis: it is neither halved from level to level nor addressed.
        let value =
            "textureSampleLevel(layered, s, vec2<f32>(0.28125, 0.4375), 3, 1.0, vec2<i32>(1, -1))";
        let got = taken(value, LAYERED, false, &state, &VariantKey::default());
        // At (2.25, 1.75) of 8 by 4: texels 1 and 2, 1 and 2, moved to 2 and 3, 0 and 1.
        assert_eq!(got, [2.75, 0.25, 3.0, 1.0], "{modes:?}");
    }
}

/// A gather finds each of its four texels by its axes' own address modes, the border's colour outside.
#[test]
fn a_gather_is_addressed_as_a_sample_is() {
    for (across, down) in MODES.into_iter().zip(MODES.into_iter().cycle().skip(2)) {
        let state = State {
            modes: [across, down, AddressMode::Border],
            ..PLAIN
        };
        for [x, y] in [[0.25, 7.75], [-3.5, 9.25], [16.25, -1.75], [300.25, 3.0]] {
            let (left, top) = (f32::floor(x - 0.5) as i32, f32::floor(y - 0.5) as i32);
            for component in 0..2 {
                let want = [[0, 1], [1, 1], [1, 0], [0, 0]].map(|[dx, dy]| {
                    match (
                        addressed(left + dx, 16, across),
                        addressed(top + dy, 8, down),
                    ) {
                        (Some(x), Some(y)) => [x, y][component] as f32,
                        _ => state.border[component],
                    }
                });
                let value = format!(
                    "textureGather({component}, t, s, vec2<f32>({:?}, {:?}))",
                    x / 16.0,
                    y / 8.0
                );
                let got = taken(&value, T, false, &state, &VariantKey::default());
                assert_eq!(got, want, "{x} {y} {across:?} {down:?}");
            }
        }
    }
}
