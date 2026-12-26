//! Tests that state the right value of what a draw's variant does with each of its arguments: the bridge's own
//! documented behavior (bridge.h's comments on `struct wc_variant_settings`, `struct wc_nearest_sampler`,
//! `struct wc_texture_swizzle` and the squares; OpenGL's nearest sampling and level selection; the common form's
//! binding rule of wc_nir_to_common_form) worked by hand into numbers, and the program run by `reference`, an
//! evaluator that shares no code with Mesa or the bridge. No test here only says two results differ.

use std::ffi::{CStr, CString};
use std::fmt::Write as _;

use wcontainers_mesa_compiler::{Binding, Flat, FlatType, FlatVar, MesaCompiler, NearestSampler, PositionTransform, SlotRange, TextureSwizzle, VariantForm, VariantSettings, constants};

use crate::reference::{self, Given, Outputs, Texture, Words};

/// The stages of `glsl_to_nir`'s sources.
const STAGES: usize = constants::STAGES as usize;

/// A vertex program writing one position and point size, and sampling a float and an integer texture at a place and
/// level its uniform block gives: every argument of a draw's variant reaches it (the transform, the swizzles, the
/// nearest samplers, the set and ranges), and its point size gives squares.
const SAMPLING_VERTEX_SOURCE: &str = "#version 450
layout(binding = 0) uniform sampler2D picture;
layout(binding = 1) uniform isampler2D counts;
layout(std140, binding = 0) uniform Block { vec2 at; float lod; };
layout(location = 0) out vec4 swizzled;
layout(location = 1) flat out ivec3 counted;
void main() {
    gl_Position = vec4(0.25, 0.5, 0.75, 2.0);
    gl_PointSize = 6.0;
    swizzled = textureLod(picture, at, 0.0);
    counted = textureLod(counts, at, lod).xyz;
}
";

/// The fragment program after it (the program pair must link).
const PASSING_FRAGMENT_SOURCE: &str = "#version 450
layout(location = 0) in vec4 swizzled;
layout(location = 1) flat in ivec3 counted;
layout(location = 0) out vec4 colour;
void main() {
    colour = swizzled + vec4(counted, 0.0);
}
";

/// A geometry program taking points and making two points of the input's size, each at the input's position moved
/// by (copy, copy, 0, 0).
const TWO_POINTS_GEOMETRY_SOURCE: &str = "#version 450
layout(points) in;
layout(points, max_vertices = 2) out;
layout(location = 0) in vec4 passed[];
layout(location = 0) out vec4 shaded;
void main() {
    for (int copy = 0; copy < 2; copy++) {
        gl_Position = gl_in[0].gl_Position + vec4(float(copy), float(copy), 0.0, 0.0);
        gl_PointSize = gl_in[0].gl_PointSize;
        shaded = passed[0];
        EmitVertex();
    }
}
";

/// A vertex program of the points the geometry program takes.
const POINTS_VERTEX_SOURCE: &str = "#version 450
layout(location = 0) in vec4 at;
layout(location = 0) out vec4 passed;
void main() {
    gl_Position = at;
    gl_PointSize = at.w;
    passed = at;
}
";

const SHADED_FRAGMENT_SOURCE: &str = "#version 450
layout(location = 0) in vec4 shaded;
layout(location = 0) out vec4 colour;
void main() {
    colour = shaded;
}
";

/// The position the sampling program writes.
const POSITION: [f32; 4] = [0.25, 0.5, 0.75, 2.0];
/// Its point size.
const POINT_SIZE: f32 = 6.0;

/// The float texture's one colour.
const COLOUR: [f32; 4] = [0.125, 0.25, 0.375, 0.5];
/// The textures' first level: 8x8.
const FIRST_LEVEL: [u32; 3] = [8, 8, 1];

/// The textures' levels: the first, then each half the one before on every side (at least 1), down to 1x1.
pub(crate) fn levels() -> Vec<[u32; 3]> {
    let mut levels = vec![FIRST_LEVEL];
    while let Some(last) = levels.last().copied().filter(|last| *last != [1, 1, 1]) {
        levels.push(last.map(|side| (side / 2).max(1)));
    }
    levels
}
/// What an integer texture a nearest sampler does not reach answers (a sample left as the program wrote it).
const SAMPLED_AS_WRITTEN: Words = [9999, 9998, 9997, 9996];

pub(crate) fn compiled<M: MesaCompiler>(compiler: &M, sources: [Option<&str>; STAGES]) -> wcontainers_mesa_compiler::GlslProgram<M::ReceivedVertex, M::ReceivedFragment, M::ReceivedCompute, M::ReceivedGeometry, M::ReceivedTessControl, M::ReceivedTessEvaluation> {
    let owned: Vec<Option<CString>> = sources.iter().map(|source| source.map(|text| CString::new(text).expect("no zero byte"))).collect();
    let texts: [Option<&CStr>; STAGES] = std::array::from_fn(|at| owned[at].as_deref());
    compiler.glsl_to_nir(texts).unwrap_or_else(|log| panic!("the program compiles: {}", String::from_utf8_lossy(&log)))
}

fn no_transform() -> PositionTransform {
    PositionTransform { flip_y: false, half_z: false, reverse_z: false, fixed_point_size: false }
}

/// A plain draw's settings: no transform, set 0, every kind from slot 0 with room for 64.
pub(crate) fn settings() -> VariantSettings {
    VariantSettings {
        transform: no_transform(),
        key_transform: no_transform(),
        fetch_unit: 0,
        fetch_multisampled: false,
        single_sampled: false,
        samples: 4,
        set: 0,
        ranges: std::array::from_fn::<_, 4, _>(|_| SlotRange { first: 0, slots: 64 }),
    }
}

/// A variant's result, bindings, key and flat form (points_in 0: no tessellation here).
pub(crate) struct Made {
    pub(crate) result: u32,
    pub(crate) bindings: Vec<Binding>,
    pub(crate) key: Vec<u8>,
    pub(crate) flat: Option<Flat>,
}

pub(crate) fn made<M: MesaCompiler>(compiler: &M, form: VariantForm<M::Variant>) -> Made {
    let flat = form.shader.and_then(|variant| compiler.variant_flatten(variant, 0));
    Made { result: form.result, bindings: form.bindings, key: form.key, flat }
}

/// The new (set, binding) of the resource of `kind` the program declared at `binding`, by the variant's bindings.
fn placed(made: &Made, set: u32, kind: u32, binding: u32) -> (u32, u32) {
    let found = made.bindings.iter().find(|b| b.kind == kind && b.binding == binding).unwrap_or_else(|| panic!("a binding of kind {kind} at {binding} in {:?}", made.bindings));
    (set, found.new_binding)
}

/// The constant buffer of a program's uniform block at GLSL binding 0: Gallium's constant buffer 0 holds the default
/// uniform block, so st/mesa binds GLSL's block b at b + 1 (the driver's numbering, which the bridge's steps keep).
const BLOCK_BUFFER: u32 = 1;

/// What the sampling program is given: its block (at, lod) and its two textures, placed where the variant's bindings
/// put them.
fn sampling_given(made: &Made, set: u32, at: [f32; 2], lod: f32) -> Given {
    let mut given = Given::default();
    given.buffers.insert(placed(made, set, constants::SLOT_UNIFORM, BLOCK_BUFFER), vec![at[0].to_bits(), at[1].to_bits(), lod.to_bits(), 0]);
    given.textures.insert(placed(made, set, constants::SLOT_TEXTURE, 0), Texture { sizes: levels(), integer: false, colour: COLOUR.map(f32::to_bits) });
    given.textures.insert(placed(made, set, constants::SLOT_TEXTURE, 1), Texture { sizes: levels(), integer: true, colour: SAMPLED_AS_WRITTEN });
    given
}

/// The location of the sampling program's generic output of `components` components (`swizzled` has four,
/// `counted` three): Mesa's linker places the outputs of a program pair itself, so the place is read from the program.
fn generic_output(flat: &Flat, components: u32) -> u32 {
    let found: Vec<u32> = flat
        .vars
        .iter()
        .filter(|var| var.mode == constants::VAR_OUTPUT && var.builtin == constants::BUILTIN_NONE)
        .filter(|var| flat.types.get(usize::try_from(var.type_).unwrap_or(usize::MAX)).is_some_and(|ty| ty.kind == constants::TYPE_VECTOR && ty.components == components))
        .map(|var| var.location)
        .collect();
    assert_eq!(found.len(), 1, "one generic output of {components} components: {found:?}");
    found[0]
}

/// The integer output's three words.
fn three(words: Option<Words>) -> Option<[u32; 3]> {
    words.map(|words| [words[0], words[1], words[2]])
}

/// A program's stage variables and stage loads, for a failing test's message.
fn stage_values(flat: &Flat) -> String {
    let vars: Vec<String> = flat.vars.iter().enumerate().filter(|(_, var)| var.mode == constants::VAR_INPUT || var.mode == constants::VAR_OUTPUT).map(|(at, var)| format!("{at}: mode {} builtin {} location {} type {:?}", var.mode, var.builtin, var.location, flat.types.get(usize::try_from(var.type_).unwrap_or(usize::MAX)).map(|ty| (ty.kind, ty.components)))).collect();
    let loads: Vec<String> = flat.instrs.iter().filter(|i| i.kind == constants::FLAT_INTRINSIC && i.name.as_deref().is_some_and(|name| name.starts_with(b"load_") && name.ends_with(b"input"))).map(|i| format!("{} var {} component {} components {}", String::from_utf8_lossy(i.name.as_deref().unwrap_or_default()), i.value[0], i.component, i.components)).collect();
    format!("vars {vars:?}; loads {loads:?}")
}

fn run(flat: &Flat, given: &Given) -> (Outputs, Vec<Outputs>) {
    reference::run(flat, given).unwrap_or_else(|refusal| panic!("the reference runs the variant: {refusal}; the flat form: {flat:#?}"))
}

/// The position after a transform, by bridge.h's meaning of each field, in the order the bridge applies them: y
/// negated; depth from -w..w to 0..w, (z + w) / 2; then depth reversed, w - z.
fn transformed(transform: &PositionTransform) -> [f32; 4] {
    let [x, mut y, mut z, w] = POSITION;
    if transform.flip_y {
        y = -y;
    }
    if transform.half_z {
        z = (z + w) / 2.0;
    }
    if transform.reverse_z {
        z = w - z;
    }
    [x, y, z, w]
}

/// Every one of the 16 transforms.
fn transforms() -> Vec<PositionTransform> {
    let mut every = Vec::new();
    for flip_y in [false, true] {
        for half_z in [false, true] {
            for reverse_z in [false, true] {
                for fixed_point_size in [false, true] {
                    every.push(PositionTransform { flip_y, half_z, reverse_z, fixed_point_size });
                }
            }
        }
    }
    every
}

/// A stage's outputs after one transform: the position as `transformed` says, the point size written as the
/// program wrote it unless `fixed_point_size` removes it.
fn assert_transformed(method: &str, outputs: &Outputs, transform: &PositionTransform) {
    assert_transformed_sized(method, outputs, transform, POINT_SIZE);
}

/// `assert_transformed` for a program writing the point size `written`.
fn assert_transformed_sized(method: &str, outputs: &Outputs, transform: &PositionTransform, written: f32) {
    let position = outputs.floats(constants::BUILTIN_POSITION, 0).unwrap_or_else(|| panic!("{method}: a position written"));
    assert_eq!(position, transformed(transform), "{method}: the position under {transform:?}");
    let size = outputs.floats(constants::BUILTIN_POINT_SIZE, 0);
    if transform.fixed_point_size {
        assert_eq!(size, None, "{method}: the point size removed under {transform:?}");
    } else {
        assert_eq!(size.map(|size| size[0]), Some(written), "{method}: the point size kept under {transform:?}");
    }
}

/// The transform: every one of the 16 on the vertex program's variant, on its squares' copy (a `Made`) and on the
/// geometry and evaluation programs' variants, each position and point size the right one; and the key taken with
/// `key_transform` is the key of the program made with it (bridge.h: the key is of a copy with `key_transform`
/// applied after `transform`), while the program made has `transform` alone.
pub fn transforms_right<M: MesaCompiler>(compiler: M) {
    let compiler = &compiler;
    let program = compiled(compiler, [Some(SAMPLING_VERTEX_SOURCE), Some(PASSING_FRAGMENT_SOURCE), None, None, None, None]);
    let prepared = compiler.received_vertex_prepare(program.vertex.expect("a vertex stage")).shader.expect("prepared");
    let squares = compiler.prepared_vertex_points_as_squares(&prepared, 1, 64.0);
    let before = squares.before.expect("the program writes a point size: a copy drawn before the squares");
    for transform in transforms() {
        let mut changed = settings();
        changed.transform = transform.clone();
        changed.key_transform = transform.clone();
        for (method, variant) in [("prepared_vertex_variant", made(compiler, compiler.prepared_vertex_variant(&prepared, changed.clone(), &[], &[]))), ("made_variant", made(compiler, compiler.made_variant(&before, changed.clone(), &[], &[])))] {
            assert_eq!(variant.result, constants::VARIANT_MADE, "{method}: made under {transform:?}");
            let flat = variant.flat.as_ref().expect("a flat form");
            let (outputs, _) = run(flat, &sampling_given(&variant, 0, [0.5, 0.5], 0.0));
            assert_transformed(method, &outputs, &transform);
        }
        // The key's transform alone: the program made is the plain one, its key that of the transformed program.
        let mut keyed = settings();
        keyed.key_transform = transform.clone();
        let alone = made(compiler, compiler.prepared_vertex_variant(&prepared, keyed.clone(), &[], &[]));
        let (outputs, _) = run(alone.flat.as_ref().expect("a flat form"), &sampling_given(&alone, 0, [0.5, 0.5], 0.0));
        assert_transformed("prepared_vertex_variant (key transform alone)", &outputs, &no_transform());
        let whole = made(compiler, compiler.prepared_vertex_variant(&prepared, changed.clone(), &[], &[]));
        assert!(alone.key == whole.key, "the key under key_transform {transform:?} is the key of the program made with it");
        let made_alone = made(compiler, compiler.made_variant(&before, keyed, &[], &[]));
        let (outputs, _) = run(made_alone.flat.as_ref().expect("a flat form"), &sampling_given(&made_alone, 0, [0.5, 0.5], 0.0));
        assert_transformed("made_variant (key transform alone)", &outputs, &no_transform());
        let made_whole = made(compiler, compiler.made_variant(&before, changed, &[], &[]));
        assert!(made_alone.key == made_whole.key, "made_variant: the key under key_transform {transform:?} is the key of the program made with it");
    }
    // A geometry program's variant: each vertex it emits transformed.
    let geometry_program = compiled(compiler, [Some(POINTS_VERTEX_SOURCE), Some(SHADED_FRAGMENT_SOURCE), None, Some(TWO_POINTS_GEOMETRY_SOURCE), None, None]);
    let geometry = compiler.received_geometry_prepare(geometry_program.geometry.expect("a geometry stage")).shader.expect("prepared");
    for transform in transforms() {
        let mut changed = settings();
        changed.transform = transform.clone();
        changed.key_transform = transform.clone();
        let variant = made(compiler, compiler.prepared_geometry_variant(&geometry, changed, &[], &[]));
        let input = [POSITION[0] - 1.0, POSITION[1] - 1.0, POSITION[2], POSITION[3]];
        let (_, emitted) = run(variant.flat.as_ref().expect("a flat form"), &points_given(input));
        assert_eq!(emitted.len(), 2, "prepared_geometry_variant: two points emitted");
        // The second copy is at the input moved by (1, 1): the sampling program's position; its size the input's w.
        assert_transformed_sized("prepared_geometry_variant", &emitted[1], &transform, POSITION[3]);
    }
}

/// A geometry program's inputs for one point the points vertex program drew from its input `at`: the position `at`,
/// the point size `at.w` and `at` passed on. Mesa's linker may read any of them from another (the vertex program writes
/// them all from `at`), so each is given in every place it may be read: the built-ins, a generic input of four
/// components and one of one component.
fn points_given(at: [f32; 4]) -> Given {
    let mut given = Given::default();
    given.inputs.insert((constants::BUILTIN_POSITION, 0), vec![at.map(f32::to_bits)]);
    given.inputs.insert((constants::BUILTIN_POINT_SIZE, 0), vec![[at[3].to_bits(), 0, 0, 0]]);
    given.generic.insert(4, vec![at.map(f32::to_bits)]);
    given.generic.insert(1, vec![[at[3].to_bits(), 0, 0, 0]]);
    given
}

/// What the integer texture answers at `at`, by OpenGL's nearest rules as the sampler gives them: the level of detail
/// clamped to [min_lod, max_lod], the level none above one half and else the nearest (ceil(lod + 0.5) - 1, at most
/// the last), the texel floor(at * size) wrapped on each axis by its wrap, the border where an axis that wraps to the
/// border is left; a texture of a unit no sampler names answers as the program samples it.
fn nearest(sampler: Option<&NearestSampler>, at: [f32; 2], lod: f32) -> Words {
    let Some(sampler) = sampler else {
        return SAMPLED_AS_WRITTEN;
    };
    let level = if sampler.mipmapped {
        let clamped = lod.max(sampler.min_lod).min(sampler.max_lod);
        // ceil(lod + 0.5) - 1 is 0 or less for every lod up to one half, so it needs no case of its own there.
        let nearest = (clamped + 0.5).ceil() as i32 - 1;
        nearest.min(i32::try_from(levels().len()).unwrap_or(1) - 1)
    } else {
        0
    };
    let level = u32::try_from(level.max(0)).unwrap_or(0);
    let size = levels()[usize::try_from(level).unwrap_or(0)];
    let mut texel = [0_u32; 2];
    for axis in 0..2 {
        let side = i32::try_from(size[axis]).unwrap_or(1);
        let i = (at[axis] * side as f32).floor() as i32;
        let wrapped = match u32::from(sampler.wrap[axis]) {
            constants::WRAP_REPEAT => i.rem_euclid(side),
            constants::WRAP_MIRRORED_REPEAT => {
                let m = i.rem_euclid(2 * side);
                if m < side { m } else { 2 * side - 1 - m }
            }
            constants::WRAP_CLAMP_TO_BORDER if i < 0 || i >= side => return sampler.border,
            _ => i.clamp(0, side - 1),
        };
        texel[axis] = u32::try_from(wrapped).unwrap_or(0);
    }
    Texture::texel(level, texel[0], texel[1])
}

/// The cases the nearest samplers are run on: (sampler, place, level of detail).
fn sampler_cases() -> Vec<(NearestSampler, [f32; 2], f32)> {
    let clamp = u8::try_from(constants::WRAP_CLAMP_TO_EDGE).unwrap_or(0);
    let repeat = u8::try_from(constants::WRAP_REPEAT).unwrap_or(0);
    let mirrored = u8::try_from(constants::WRAP_MIRRORED_REPEAT).unwrap_or(0);
    let border = u8::try_from(constants::WRAP_CLAMP_TO_BORDER).unwrap_or(0);
    let base = NearestSampler { unit: 1, wrap: [clamp; 3], mipmapped: true, min_lod: 1.0, max_lod: 2.0, border: [11, 22, 33, 44] };
    let inside = [0.3, 0.6];
    let outside = [1.3, -0.4];
    vec![
        // The level: clamped up to min_lod, down to max_lod, within; none without mipmaps.
        (base.clone(), inside, 0.0),
        (base.clone(), inside, 5.0),
        (NearestSampler { min_lod: 0.0, max_lod: 4.0, ..base.clone() }, inside, 2.6),
        (NearestSampler { min_lod: 0.0, max_lod: 4.0, ..base.clone() }, inside, 0.4),
        // Each edge between two levels: exactly one half is level 0, exactly one and a half level 1.
        (NearestSampler { min_lod: 0.0, max_lod: 4.0, ..base.clone() }, inside, 0.5),
        (NearestSampler { min_lod: 0.0, max_lod: 4.0, ..base.clone() }, inside, 1.5),
        (NearestSampler { mipmapped: false, ..base.clone() }, inside, 5.0),
        // A level of detail below zero (level 0, none above one half) and past the last level (the last).
        (NearestSampler { min_lod: -1.0, max_lod: 4.0, ..base.clone() }, inside, -1.0),
        (NearestSampler { min_lod: 0.0, max_lod: 8.0, ..base.clone() }, inside, 6.0),
        // The wraps, one axis at a time and both, at level 1.
        (NearestSampler { wrap: [repeat, clamp, clamp], ..base.clone() }, outside, 1.0),
        (NearestSampler { wrap: [clamp, repeat, clamp], ..base.clone() }, outside, 1.0),
        (NearestSampler { wrap: [mirrored, mirrored, clamp], ..base.clone() }, outside, 1.0),
        (NearestSampler { wrap: [clamp, clamp, clamp], ..base.clone() }, outside, 1.0),
        // The border: each of its four words, where either axis leaves the texture, and not where neither does.
        (NearestSampler { wrap: [border, clamp, clamp], ..base.clone() }, [1.3, 0.6], 1.0),
        (NearestSampler { wrap: [clamp, border, clamp], ..base.clone() }, [0.3, -0.4], 1.0),
        (NearestSampler { wrap: [border, border, border], ..base.clone() }, inside, 1.0),
        // A sampler at another unit: the program's sample is left as written.
        (NearestSampler { unit: 6, ..base }, inside, 1.0),
    ]
}

/// The swizzles run: (swizzle, the swizzled colour by bridge.h's meaning: each component the one named, 0 or 1).
fn swizzle_cases() -> Vec<(TextureSwizzle, [f32; 4])> {
    let s = |value: u32| u8::try_from(value).unwrap_or(0);
    let [r, g, b, a] = COLOUR;
    vec![
        (TextureSwizzle { unit: 0, swizzle: [s(constants::SWIZZLE_Z), s(constants::SWIZZLE_Y), s(constants::SWIZZLE_X), s(constants::SWIZZLE_W)] }, [b, g, r, a]),
        (TextureSwizzle { unit: 0, swizzle: [s(constants::SWIZZLE_W), s(constants::SWIZZLE_ZERO), s(constants::SWIZZLE_ONE), s(constants::SWIZZLE_X)] }, [a, 0.0, 1.0, r]),
        (TextureSwizzle { unit: 0, swizzle: [s(constants::SWIZZLE_Y), s(constants::SWIZZLE_Y), s(constants::SWIZZLE_Y), s(constants::SWIZZLE_Z)] }, [g, g, g, b]),
        // A swizzle of another unit leaves this one as it is.
        (TextureSwizzle { unit: 7, swizzle: [s(constants::SWIZZLE_ZERO); 4] }, COLOUR),
    ]
}

/// The swizzles and the nearest samplers, on the vertex program's variant and on its squares' copy (made_variant):
/// each output the right one.
pub fn samplers_right<M: MesaCompiler>(compiler: M) {
    let compiler = &compiler;
    let program = compiled(compiler, [Some(SAMPLING_VERTEX_SOURCE), Some(PASSING_FRAGMENT_SOURCE), None, None, None, None]);
    let prepared = compiler.received_vertex_prepare(program.vertex.expect("a vertex stage")).shader.expect("prepared");
    let before = compiler.prepared_vertex_points_as_squares(&prepared, 1, 64.0).before.expect("the copy before the squares");
    type Variant<'a, M> = Box<dyn Fn(&[TextureSwizzle], &[NearestSampler]) -> VariantForm<<M as MesaCompiler>::Variant> + 'a>;
    let methods: [(&str, Variant<'_, M>); 2] = [
        ("prepared_vertex_variant", Box::new(|swizzles, samplers| compiler.prepared_vertex_variant(&prepared, settings(), swizzles, samplers))),
        ("made_variant", Box::new(|swizzles, samplers| compiler.made_variant(&before, settings(), swizzles, samplers))),
    ];
    crate::each_row_its_own(methods.iter().map(|(name, _)| *name), "the variant methods");
    for (method, variant) in &methods {
        for (sampler, at, lod) in sampler_cases() {
            let made = made(compiler, variant(&[], std::slice::from_ref(&sampler)));
            assert_eq!(made.result, constants::VARIANT_MADE, "{method}: made with {sampler:?}");
            let (outputs, _) = run(made.flat.as_ref().expect("a flat form"), &sampling_given(&made, 0, at, lod));
            let listed = (sampler.unit == 1).then_some(&sampler);
            let counted = generic_output(made.flat.as_ref().expect("a flat form"), 3);
            assert_eq!(three(outputs.values.get(&(constants::BUILTIN_NONE, counted)).copied()), three(Some(nearest(listed, at, lod))), "{method}: the integer texture with {sampler:?} at {at:?}, lod {lod}");
        }
        for (swizzle, expected) in swizzle_cases() {
            let made = made(compiler, variant(std::slice::from_ref(&swizzle), &[]));
            let (outputs, _) = run(made.flat.as_ref().expect("a flat form"), &sampling_given(&made, 0, [0.5, 0.5], 0.0));
            let swizzled = generic_output(made.flat.as_ref().expect("a flat form"), 4);
            assert_eq!(outputs.floats(constants::BUILTIN_NONE, swizzled), Some(expected), "{method}: the float texture swizzled by {swizzle:?}");
        }
    }
}

/// The common form's bindings by its rule (bridge.h, wc_nir_to_common_form): the program's resources ordered by set,
/// binding and kind (uniform, sampler, texture, storage), each kind numbered on from its range's first slot, all in
/// the settings' set; a kind past its range's slots refuses the variant. The sampling program has two constant buffers
/// (Gallium's 0, the default uniform block, and 1, its block) and two textures, each split into a texture and a
/// sampler (bindings 0 and 1).
pub fn bindings_right<M: MesaCompiler>(compiler: M) {
    let compiler = &compiler;
    let program = compiled(compiler, [Some(SAMPLING_VERTEX_SOURCE), Some(PASSING_FRAGMENT_SOURCE), None, None, None, None]);
    let prepared = compiler.received_vertex_prepare(program.vertex.expect("a vertex stage")).shader.expect("prepared");
    let before = compiler.prepared_vertex_points_as_squares(&prepared, 1, 64.0).before.expect("the copy before the squares");
    // What the program needs of each kind: two constant buffers, two samplers, two textures, no storage.
    let needed = [2_u32, 2, 2, 0];
    let firsts = [3_u32, 5, 7, 11];
    let set = 4;
    let expected = |firsts: [u32; 4]| -> Vec<(u32, u32, u32, u32, u32, u32)> {
        vec![
            (constants::SLOT_UNIFORM, 0, 0, 1, firsts[0], 0),
            (constants::SLOT_SAMPLER, 0, 0, 1, firsts[1], 0),
            (constants::SLOT_TEXTURE, 0, 0, 1, firsts[2], 0),
            (constants::SLOT_UNIFORM, 0, 1, 1, firsts[0] + 1, 0),
            (constants::SLOT_SAMPLER, 0, 1, 1, firsts[1] + 1, 0),
            (constants::SLOT_TEXTURE, 0, 1, 1, firsts[2] + 1, 0),
        ]
    };
    let rows = |made: &Made| -> Vec<(u32, u32, u32, u32, u32, u32)> { made.bindings.iter().map(|b| (b.kind, b.set, b.binding, b.count, b.new_binding, b.stride)).collect() };
    type Variant<'a, M> = Box<dyn Fn(VariantSettings) -> VariantForm<<M as MesaCompiler>::Variant> + 'a>;
    let methods: [(&str, Variant<'_, M>); 2] = [
        ("prepared_vertex_variant", Box::new(|settings| compiler.prepared_vertex_variant(&prepared, settings, &[], &[]))),
        ("made_variant", Box::new(|settings| compiler.made_variant(&before, settings, &[], &[]))),
    ];
    crate::each_row_its_own(methods.iter().map(|(name, _)| *name), "the variant methods");
    for (method, variant) in &methods {
        // Exactly the slots needed, from the firsts above, in set 4: made, numbered by the rule, and the program
        // reads its block and textures at those places.
        let mut exact = settings();
        exact.set = set;
        exact.ranges = std::array::from_fn(|kind| SlotRange { first: firsts[kind], slots: needed[kind] });
        let made_exact = made(compiler, variant(exact.clone()));
        assert_eq!(made_exact.result, constants::VARIANT_MADE, "{method}: made with exactly the slots it needs (with room for all: {:?})", rows(&made(compiler, variant(settings()))));
        assert_eq!(rows(&made_exact), expected(firsts), "{method}: the bindings by the common form's rule");
        let (outputs, _) = run(made_exact.flat.as_ref().expect("a flat form"), &sampling_given(&made_exact, set, [0.5, 0.5], 0.0));
        let swizzled = generic_output(made_exact.flat.as_ref().expect("a flat form"), 4);
        assert_eq!(outputs.floats(constants::BUILTIN_NONE, swizzled), Some(COLOUR), "{method}: the float texture read at its new place");
        // One slot fewer of each kind it uses: refused.
        for kind in 0..3 {
            let mut short = exact.clone();
            short.ranges[kind].slots -= 1;
            let refused = made(compiler, variant(short));
            assert_eq!(refused.result, constants::VARIANT_BEYOND_LIMIT, "{method}: one slot too few of kind {kind}");
            assert!(refused.flat.is_none(), "{method}: no program when refused");
        }
    }
}

/// A point's square by bridge.h's documented corners: a strip of four corners (-1, -1), (1, -1), (-1, 1), (1, 1), each
/// the position moved by size * step * w in x and y (step from the squares' block: words 1 and 2), the point
/// coordinate (0.5 + 0.5 * sx, 0.5 + 0.5 * sy * t) with t the block's word 3; the size the program's, clamped to
/// [1, largest].
fn corners(position: [f32; 4], size: f32, largest: f32, block: [f32; 4]) -> Vec<([f32; 4], [f32; 2])> {
    let size = size.clamp(1.0, largest);
    let step_x = size * block[1] * position[3];
    let step_y = size * block[2] * position[3];
    // Each corner's x, y and point coordinate for its sign -1 (first) and 1 (second) on each axis.
    let x = [position[0] - step_x, position[0] + step_x];
    let y = [position[1] - step_y, position[1] + step_y];
    let (s, t) = ([0.0, 1.0], [0.5 - 0.5 * block[3], 0.5 + 0.5 * block[3]]);
    [(0, 0), (1, 0), (0, 1), (1, 1)].into_iter().map(|(sx, sy)| ([x[sx], y[sy], position[2], position[3]], [s[sx], t[sy]])).collect()
}

/// The squares' block the suite gives: a size, the steps in x and y, and t's direction.
const BLOCK: [f32; 4] = [2.0, 0.125, -0.25, -1.0];

fn assert_corners(method: &str, emitted: &[Outputs], expected: &[([f32; 4], [f32; 2])], at: u32) {
    assert_eq!(emitted.len(), expected.len(), "{method}: the corners emitted");
    for (vertex, (position, coord)) in emitted.iter().zip(expected) {
        assert_eq!(vertex.floats(constants::BUILTIN_POSITION, 0), Some(*position), "{method}: a corner's position");
        let written = vertex.floats(constants::BUILTIN_NONE, at).unwrap_or_else(|| panic!("{method}: the point coordinate at location {at}"));
        assert_eq!([written[0], written[1]], *coord, "{method}: a corner's point coordinate at location {at}");
    }
}

/// Points as squares: the vertex program's squares and the geometry program's, each corner the right one for the
/// slot (`at`), the largest size and the block the size and steps are read from.
pub fn squares_right<M: MesaCompiler>(compiler: M) {
    let compiler = &compiler;
    let block_words = BLOCK.map(f32::to_bits).to_vec();
    // The vertex program's squares: the copy before them writes its point size also at `at`, which the squares read.
    let program = compiled(compiler, [Some(POINTS_VERTEX_SOURCE), Some(SHADED_FRAGMENT_SOURCE), None, None, None, None]);
    let prepared = compiler.received_vertex_prepare(program.vertex.expect("a vertex stage")).shader.expect("prepared");
    for (at, largest, size) in [(1_u32, 8.0_f32, 6.0_f32), (1, 8.0, 10.0), (2, 64.0, 0.5), (3, 4.0, 3.0)] {
        let squares = compiler.prepared_vertex_points_as_squares(&prepared, at, largest);
        assert_eq!(squares.kind, constants::SQUARES_MADE, "the vertex program's squares made");
        let geometry = squares.geometry.expect("the squares' geometry program");
        let variant = made(compiler, compiler.made_variant(&geometry, settings(), &[], &[]));
        let position = [0.25, 0.5, 0.75, size];
        let mut given = points_given(position);
        // The point size the copy before writes at `at`, and the squares' block: constant buffer 0 (bridge.h).
        given.inputs.insert((constants::BUILTIN_NONE, at), vec![[size.to_bits(), 0, 0, 0]]);
        given.buffers.insert(placed(&variant, 0, constants::SLOT_UNIFORM, 0), block_words.clone());
        let (_, emitted) = run(variant.flat.as_ref().expect("a flat form"), &given);
        assert_corners("prepared_vertex_points_as_squares", &emitted, &corners(position, size, largest, BLOCK), at);
    }
    // The geometry program's squares: each point it emits a square, the block at `block`.
    let geometry_program = compiled(compiler, [Some(POINTS_VERTEX_SOURCE), Some(SHADED_FRAGMENT_SOURCE), None, Some(TWO_POINTS_GEOMETRY_SOURCE), None, None]);
    let geometry = compiler.received_geometry_prepare(geometry_program.geometry.expect("a geometry stage")).shader.expect("prepared");
    // The block a free constant buffer (Gallium's 0 is the program's default uniform block, which every program has).
    for (at, largest, block, size) in [(1_u32, 8.0_f32, 2_u32, 6.0_f32), (1, 8.0, 3, 10.0), (2, 64.0, 5, 0.5), (3, 4.0, 1, 3.0)] {
        let squares = compiler.prepared_geometry_points_as_squares(&geometry, at, largest, block);
        assert_eq!(squares.kind, constants::SQUARES_MADE, "the geometry program's squares made");
        let made_geometry = squares.geometry.expect("the squares' geometry program");
        let variant = made(compiler, compiler.made_variant(&made_geometry, settings(), &[], &[]));
        assert_eq!(variant.bindings.iter().filter(|b| b.kind == constants::SLOT_UNIFORM).map(|b| b.binding).collect::<Vec<_>>(), vec![0, block], "the default uniform block, and the squares' block at the binding asked for");
        // The point's size is its w (the points vertex program's).
        let position = [0.25, 0.5, 0.75, size];
        let mut given = points_given(position);
        given.buffers.insert(placed(&variant, 0, constants::SLOT_UNIFORM, block), block_words.clone());
        let (_, emitted) = run(variant.flat.as_ref().expect("a flat form"), &given);
        let mut expected = corners(position, size, largest, BLOCK);
        expected.extend(corners([position[0] + 1.0, position[1] + 1.0, position[2], position[3]], size, largest, BLOCK));
        let described = stage_values(variant.flat.as_ref().expect("a flat form"));
        assert_corners(&format!("prepared_geometry_points_as_squares ({described})"), &emitted, &expected, at);
    }
}

/// A tessellation control program of three control points, before each evaluation program of `declarations_right`.
const TRIANGLE_CONTROL_SOURCE: &str = "#version 450
layout(vertices = 3) out;
layout(location = 0) in vec4 passed[];
layout(location = 0) out vec4 handed[];
void main() {
    handed[gl_InvocationID] = passed[gl_InvocationID];
    gl_out[gl_InvocationID].gl_Position = gl_in[gl_InvocationID].gl_Position;
    gl_TessLevelOuter[0] = 2.0;
    gl_TessLevelOuter[1] = 2.0;
    gl_TessLevelOuter[2] = 2.0;
    gl_TessLevelOuter[3] = 2.0;
    gl_TessLevelInner[0] = 2.0;
    gl_TessLevelInner[1] = 2.0;
}
";

/// The control points of `TRIANGLE_CONTROL_SOURCE`'s patch.
const TRIANGLE_CONTROL_POINTS: u32 = 3;
/// The draw's patch size the control program is flattened for (not its output's, so the two are told apart).
const DRAWN_PATCH: u32 = 4;

/// A geometry program declaring its input and output primitives, its invocations and its largest output.
const DECLARING_GEOMETRY_SOURCE: &str = "#version 450
layout(INPUT, invocations = INVOCATIONS) in;
layout(OUTPUT, max_vertices = MOST) out;
layout(location = 0) in vec4 passed[];
layout(location = 0) out vec4 shaded;
void main() {
    gl_Position = gl_in[0].gl_Position;
    shaded = passed[0];
    EmitVertex();
}
";

/// spirv/streams.geom as SPIR-V for Vulkan (glslang 16.4.0, `glslangValidator -V --target-env vulkan1.1`): points in,
/// three invocations, points out (at most 2), streams 0 and 1 written. The bridge's GLSL compiler allows one vertex
/// stream (WC_GL_VERTEX_STREAMS), so a second comes only through SPIR-V.
const STREAMS_SPIRV: &[u8] = include_bytes!("spirv/streams.spv");

/// An evaluation program declaring its domain, spacing, winding and point mode (`LAYOUT`).
const DECLARING_EVALUATION_SOURCE: &str = "#version 450
layout(LAYOUT) in;
layout(location = 0) in vec4 handed[];
layout(location = 0) out vec4 shaded;
void main() {
    gl_Position = gl_TessCoord.x * gl_in[0].gl_Position + gl_TessCoord.y * gl_in[1].gl_Position + gl_TessCoord.z * gl_in[2].gl_Position;
    shaded = handed[0];
}
";

/// Every declaration of a geometry and of an evaluation program the flat form carries (bridge/flat.c's geometry_of and
/// tessellation_of), each from a program declaring it: each input and output primitive, the input's vertices, the
/// largest output, the invocations (3 where declared, else 1), the streams (2 where stream 1 is written, through
/// SPIR-V, else 1); each domain, each spacing, both windings and the point mode, with the patch's control points in and
/// out.
pub fn declarations_right<M: MesaCompiler>(compiler: M) {
    let compiler = &compiler;
    let geometries = [
        // (input, its vertices, output, largest, invocations, the flat form's input and output)
        ("points", 1, "points", 1, 1, constants::GEOMETRY_IN_POINTS, constants::GEOMETRY_OUT_POINTS),
        ("lines", 2, "line_strip", 2, 3, constants::GEOMETRY_IN_LINES, constants::GEOMETRY_OUT_LINE_STRIP),
        ("lines_adjacency", 4, "triangle_strip", 3, 1, constants::GEOMETRY_IN_LINES_ADJACENCY, constants::GEOMETRY_OUT_TRIANGLE_STRIP),
        ("triangles", 3, "points", 4, 1, constants::GEOMETRY_IN_TRIANGLES, constants::GEOMETRY_OUT_POINTS),
        ("triangles_adjacency", 6, "line_strip", 5, 2, constants::GEOMETRY_IN_TRIANGLES_ADJACENCY, constants::GEOMETRY_OUT_LINE_STRIP),
    ];
    for (input, vertices_in, output, most, invocations, flat_input, flat_output) in geometries {
        let source = DECLARING_GEOMETRY_SOURCE.replace("INPUT", input).replace("INVOCATIONS", &invocations.to_string()).replace("OUTPUT", output).replace("MOST", &most.to_string());
        let program = compiled(compiler, [Some(POINTS_VERTEX_SOURCE), Some(SHADED_FRAGMENT_SOURCE), None, Some(&source), None, None]);
        let prepared = compiler.received_geometry_prepare(program.geometry.expect("a geometry stage")).shader.expect("prepared");
        let variant = made(compiler, compiler.prepared_geometry_variant(&prepared, settings(), &[], &[]));
        let flat = variant.flat.unwrap_or_else(|| panic!("{input} to {output}: a flat form (result {})", variant.result));
        let g = &flat.geometry;
        assert_eq!((g.input, g.vertices_in, g.output, g.max_vertices, g.invocations, g.streams), (flat_input, vertices_in, flat_output, most, invocations, 1), "{input} to {output}");
    }
    let words: Vec<u32> = STREAMS_SPIRV.as_chunks::<4>().0.iter().map(|word| u32::from_le_bytes(*word)).collect();
    let read = compiler.spirv_read(&words, constants::STAGE_GEOMETRY, c"main", false).expect("spirv/streams.spv read");
    let common = compiler.spirv_to_common_form(read, 0, &settings().ranges);
    let result = common.result;
    let flat = common.shader.and_then(|shader| compiler.spirv_common_flatten(shader)).unwrap_or_else(|| panic!("spirv/streams.spv: a flat form (result {result})"));
    let g = &flat.geometry;
    assert_eq!((g.input, g.vertices_in, g.output, g.max_vertices, g.invocations, g.streams), (constants::GEOMETRY_IN_POINTS, 1, constants::GEOMETRY_OUT_POINTS, 2, 3, 2), "spirv/streams.spv");
    let evaluations = [
        // (layout, domain, spacing, counter-clockwise, point mode: each domain with a spacing of another number, so a domain
        // read as the spacing, or the spacing as the domain, shows)
        ("triangles, fractional_odd_spacing, ccw", constants::TESS_TRIANGLES, constants::TESS_FRACTIONAL_ODD, 1, 0),
        ("quads, fractional_even_spacing, cw", constants::TESS_QUADS, constants::TESS_FRACTIONAL_EVEN, 0, 0),
        ("isolines, equal_spacing, ccw, point_mode", constants::TESS_ISOLINES, constants::TESS_EQUAL, 1, 1),
    ];
    for (layout, domain, spacing, counter_clockwise, point_mode) in evaluations {
        let source = DECLARING_EVALUATION_SOURCE.replace("LAYOUT", layout);
        let program = compiled(compiler, [Some(POINTS_VERTEX_SOURCE), Some(SHADED_FRAGMENT_SOURCE), None, None, Some(TRIANGLE_CONTROL_SOURCE), Some(&source)]);
        let prepared = compiler.received_tess_evaluation_prepare(program.tess_evaluation.expect("an evaluation stage")).shader.expect("prepared");
        let form = compiler.prepared_tess_evaluation_variant(&prepared, settings(), &[], &[]);
        let result = form.result;
        let flat = form.shader.and_then(|variant| compiler.variant_flatten(variant, TRIANGLE_CONTROL_POINTS)).unwrap_or_else(|| panic!("{layout}: a flat form (result {result})"));
        let t = &flat.tessellation;
        // An evaluation program's output control points are its control program's (0 here).
        assert_eq!((t.points_in, t.points_out, t.domain, t.spacing, t.counter_clockwise, t.point_mode), (TRIANGLE_CONTROL_POINTS, 0, domain, spacing, counter_clockwise, point_mode), "{layout}");
    }
    // The control program: the draw's patch size in, its declared output control points out.
    let source = DECLARING_EVALUATION_SOURCE.replace("LAYOUT", "triangles");
    let program = compiled(compiler, [Some(POINTS_VERTEX_SOURCE), Some(SHADED_FRAGMENT_SOURCE), None, None, Some(TRIANGLE_CONTROL_SOURCE), Some(&source)]);
    let prepared = compiler.received_tess_control_prepare(program.tess_control.expect("a control stage")).shader.expect("prepared");
    let form = compiler.prepared_tess_control_variant(&prepared, settings(), &[], &[]);
    let result = form.result;
    let flat = form.shader.and_then(|variant| compiler.variant_flatten(variant, DRAWN_PATCH)).unwrap_or_else(|| panic!("the control program: a flat form (result {result})"));
    assert_eq!((flat.tessellation.points_in, flat.tessellation.points_out), (DRAWN_PATCH, TRIANGLE_CONTROL_POINTS), "the control program");
}

/// A compute program of a workgroup whose three sizes differ.
const SIZED_COMPUTE_SOURCE: &str = "#version 450
layout(local_size_x = 2, local_size_y = 3, local_size_z = 5) in;
layout(std430, binding = 0) buffer Results { uint values[]; };
void main() {
    values[gl_LocalInvocationIndex] = gl_LocalInvocationIndex;
}
";
/// Its workgroup's sizes, x, y and z.
const SIZED_WORKGROUP: [u32; 3] = [2, 3, 5];

/// `SHADED_FRAGMENT_SOURCE` with its fragment tests asked for before it runs.
const EARLY_FRAGMENT_SOURCE: &str = "#version 450
layout(early_fragment_tests) in;
layout(location = 0) in vec4 shaded;
layout(location = 0) out vec4 colour;
void main() {
    colour = shaded;
}
";

/// A control program reading control point 2 of its input patch at a constant index.
const POINT_READING_CONTROL_SOURCE: &str = "#version 450
layout(vertices = 3) out;
layout(location = 0) out vec4 handed[];
void main() {
    gl_out[gl_InvocationID].gl_Position = gl_in[2].gl_Position;
    handed[gl_InvocationID] = vec4(1.0);
    gl_TessLevelOuter[0] = 2.0;
    gl_TessLevelOuter[1] = 2.0;
    gl_TessLevelOuter[2] = 2.0;
    gl_TessLevelOuter[3] = 2.0;
    gl_TessLevelInner[0] = 2.0;
    gl_TessLevelInner[1] = 2.0;
}
";

/// The flat form's facts of a compute and a fragment program, and the read of a missing control point: a compute
/// program's workgroup sizes, each from its own dimension (bridge/flat.c's `workgroup_size`); a fragment program's
/// early fragment tests, 1 where declared and 0 where not; a control program's read of control point 2 kept when the
/// patch has 3 or 4 points, and made a zero (no stage read left) when it has 2 (bridge/flat.c's
/// `missing_point_reads_zero`: only a point at or past the patch's own is missing).
pub fn program_facts_right<M: MesaCompiler>(compiler: M) {
    let compiler = &compiler;
    let program = compiled(compiler, [None, None, Some(SIZED_COMPUTE_SOURCE), None, None, None]);
    let prepared = compiler.received_compute_prepare(program.compute.expect("a compute stage")).shader.expect("prepared");
    let variant = made(compiler, compiler.prepared_compute_variant(&prepared, settings(), &[], &[]));
    let flat = variant.flat.unwrap_or_else(|| panic!("the compute program: a flat form (result {})", variant.result));
    assert_eq!((flat.workgroup_size, flat.early_fragment_tests), (SIZED_WORKGROUP, 0), "the compute program");
    for (source, early) in [(EARLY_FRAGMENT_SOURCE, 1), (SHADED_FRAGMENT_SOURCE, 0)] {
        let program = compiled(compiler, [Some(POINTS_VERTEX_SOURCE), Some(source), None, None, None, None]);
        let prepared = compiler.received_fragment_prepare(program.fragment.expect("a fragment stage")).shader.expect("prepared");
        let variant = made(compiler, compiler.prepared_fragment_variant(&prepared, settings(), &[], &[]));
        let flat = variant.flat.unwrap_or_else(|| panic!("the fragment program: a flat form (result {})", variant.result));
        assert_eq!(flat.early_fragment_tests, early, "the fragment program declaring early tests {early}");
    }
    let evaluation = DECLARING_EVALUATION_SOURCE.replace("LAYOUT", "triangles");
    let program = compiled(compiler, [Some(POINTS_VERTEX_SOURCE), Some(SHADED_FRAGMENT_SOURCE), None, None, Some(POINT_READING_CONTROL_SOURCE), Some(&evaluation)]);
    let prepared = compiler.received_tess_control_prepare(program.tess_control.expect("a control stage")).shader.expect("prepared");
    let stage_reads = |points_in: u32| {
        let form = compiler.prepared_tess_control_variant(&prepared, settings(), &[], &[]);
        let result = form.result;
        let flat = form.shader.and_then(|variant| compiler.variant_flatten(variant, points_in)).unwrap_or_else(|| panic!("the control program over {points_in} points: a flat form (result {result})"));
        // The instructions naming an input variable (a control program's every input is arrayed, one a control point):
        // the read's two, its stage read (bridge/flat.c's io_access) and the instruction naming its variable.
        flat.instrs.iter().filter(|instr| usize::try_from(instr.value[0]).ok().and_then(|at| flat.vars.get(at)).is_some_and(|var| var.mode == constants::VAR_INPUT)).count()
    };
    // The program's one read of control point 2: kept over 3 and 4 points, a zero over 2.
    let reads = [3, 4, 2].map(stage_reads);
    assert_eq!(reads, [2, 2, 0], "the control program's instructions reading control point 2 over 3, 4 and 2 points");
}

/// A compute program declaring a workgroup array of each scalar kind (signed, unsigned, float, flag; 16 four-byte values
/// in all), a storage block and a uniform block, each read and written.
const KINDS_COMPUTE_SOURCE: &str = "#version 450
layout(local_size_x = 4) in;
layout(std430, binding = 0) buffer Results { int signed_out[4]; uint unsigned_out[4]; float float_out[4]; uint flag_out[4]; };
layout(std140, binding = 0) uniform Given { int offset; bool upward; };
shared int workgroup_signed[4];
shared uint workgroup_unsigned[4];
shared float workgroup_float[4];
shared bool workgroup_flag[4];
void main() {
    uint at = gl_LocalInvocationIndex;
    workgroup_signed[at] = offset - int(at);
    workgroup_unsigned[at] = at * 3u + uint(offset);
    workgroup_float[at] = float(offset) * 0.5 + float(at);
    workgroup_flag[at] = upward == (int(at) > offset);
    barrier();
    uint other = 3u - at;
    signed_out[at] = workgroup_signed[other];
    unsigned_out[at] = workgroup_unsigned[other];
    float_out[at] = workgroup_float[other];
    flag_out[at] = workgroup_flag[other] ? 1u : 0u;
}
";

/// A compute program keeping a global array and a local array of flags, each read at a run-time index (so that neither
/// becomes plain values).
const LOCALS_COMPUTE_SOURCE: &str = "#version 450
layout(local_size_x = 4) in;
layout(std430, binding = 0) buffer Results { uint picked[4]; };
layout(std140, binding = 0) uniform Given { uint shift; };
float kept[4];
void main() {
    uint at = gl_LocalInvocationIndex;
    bool flags[4];
    for (uint i = 0u; i < 4u; i++) {
        flags[i] = ((i + shift) & 1u) == 1u;
        kept[i] = float(i + shift);
    }
    uint other = (at + shift) % 4u;
    picked[at] = flags[other] ? uint(kept[(other + 1u) % 4u]) : 7u;
}
";

/// Every storage format GLSL names, with its image type's prefix and the flat form's format (bridge/flat.c's
/// `format_of`), then an image of none (written only, so it may name none).
pub(crate) const IMAGE_FORMATS: [(&str, &str, u32); 40] = [
    ("rgba32f", "", constants::FORMAT_RGBA32_FLOAT),
    ("rgba16f", "", constants::FORMAT_RGBA16_FLOAT),
    ("rg32f", "", constants::FORMAT_RG32_FLOAT),
    ("rg16f", "", constants::FORMAT_RG16_FLOAT),
    ("r11f_g11f_b10f", "", constants::FORMAT_RG11B10_UFLOAT),
    ("r32f", "", constants::FORMAT_R32_FLOAT),
    ("r16f", "", constants::FORMAT_R16_FLOAT),
    ("rgba16", "", constants::FORMAT_RGBA16_UNORM),
    ("rgb10_a2", "", constants::FORMAT_RGB10A2_UNORM),
    ("rgba8", "", constants::FORMAT_RGBA8_UNORM),
    ("rg16", "", constants::FORMAT_RG16_UNORM),
    ("rg8", "", constants::FORMAT_RG8_UNORM),
    ("r16", "", constants::FORMAT_R16_UNORM),
    ("r8", "", constants::FORMAT_R8_UNORM),
    ("rgba16_snorm", "", constants::FORMAT_RGBA16_SNORM),
    ("rgba8_snorm", "", constants::FORMAT_RGBA8_SNORM),
    ("rg16_snorm", "", constants::FORMAT_RG16_SNORM),
    ("rg8_snorm", "", constants::FORMAT_RG8_SNORM),
    ("r16_snorm", "", constants::FORMAT_R16_SNORM),
    ("r8_snorm", "", constants::FORMAT_R8_SNORM),
    ("rgba32i", "i", constants::FORMAT_RGBA32_SINT),
    ("rgba16i", "i", constants::FORMAT_RGBA16_SINT),
    ("rgba8i", "i", constants::FORMAT_RGBA8_SINT),
    ("rg32i", "i", constants::FORMAT_RG32_SINT),
    ("rg16i", "i", constants::FORMAT_RG16_SINT),
    ("rg8i", "i", constants::FORMAT_RG8_SINT),
    ("r32i", "i", constants::FORMAT_R32_SINT),
    ("r16i", "i", constants::FORMAT_R16_SINT),
    ("r8i", "i", constants::FORMAT_R8_SINT),
    ("rgba32ui", "u", constants::FORMAT_RGBA32_UINT),
    ("rgba16ui", "u", constants::FORMAT_RGBA16_UINT),
    ("rgb10_a2ui", "u", constants::FORMAT_RGB10A2_UINT),
    ("rgba8ui", "u", constants::FORMAT_RGBA8_UINT),
    ("rg32ui", "u", constants::FORMAT_RG32_UINT),
    ("rg16ui", "u", constants::FORMAT_RG16_UINT),
    ("rg8ui", "u", constants::FORMAT_RG8_UINT),
    ("r32ui", "u", constants::FORMAT_R32_UINT),
    ("r16ui", "u", constants::FORMAT_R16_UINT),
    ("r8ui", "u", constants::FORMAT_R8_UINT),
    ("", "", constants::FORMAT_NONE),
];

/// The images one compute program declares: the bridge's GLSL limit of image units in a stage (glsl.cpp's
/// WC_GL_IMAGE_UNITS).
pub(crate) const IMAGES_A_PROGRAM: usize = 8;

/// A compute program declaring `formats`' images, each read and written (one of none only written).
fn images_source(formats: &[(&str, &str, u32)]) -> String {
    let mut declared = String::new();
    let mut body = String::new();
    for (at, (format, prefix, _)) in formats.iter().enumerate() {
        if format.is_empty() {
            let _ = writeln!(declared, "layout(binding = {at}) writeonly uniform image2D image_{at};");
            let _ = writeln!(body, "    imageStore(image_{at}, ivec2({at}, 1), vec4(0.5));");
        } else {
            let _ = writeln!(declared, "layout(binding = {at}, {format}) uniform {prefix}image2D image_{at};");
            let _ = writeln!(body, "    imageStore(image_{at}, ivec2({at}, 1), imageLoad(image_{at}, ivec2(1, {at})));");
        }
    }
    format!("#version 450\nlayout(local_size_x = 1) in;\n{declared}void main() {{\n{body}}}\n")
}

/// A compute program sampling a texture of each dimension the GLSL front end takes (a rectangle is two-dimensional, a
/// multisampled one too, marked), and an integer and an unsigned one.
const DIMENSIONS_COMPUTE_SOURCE: &str = "#version 450
layout(local_size_x = 1) in;
layout(binding = 0) uniform sampler1D line;
layout(binding = 1) uniform sampler2D plane;
layout(binding = 2) uniform sampler2DRect rectangle;
layout(binding = 3) uniform sampler3D volume;
layout(binding = 4) uniform samplerCube cube;
layout(binding = 5) uniform samplerBuffer texels;
layout(binding = 6) uniform sampler2DMS samples;
layout(binding = 7) uniform isampler2D signed_plane;
layout(binding = 8) uniform usampler2D unsigned_plane;
layout(std430, binding = 0) buffer Results { vec4 sum; };
void main() {
    sum = texelFetch(line, 1, 0) + textureLod(plane, vec2(0.5), 0.0) + texelFetch(rectangle, ivec2(1, 2))
        + textureLod(volume, vec3(0.5), 0.0) + textureLod(cube, vec3(1.0, 0.0, 0.0), 0.0) + texelFetch(texels, 3)
        + texelFetch(samples, ivec2(1, 1), 2) + vec4(texelFetch(signed_plane, ivec2(0), 0))
        + vec4(texelFetch(unsigned_plane, ivec2(0), 0));
}
";

/// A texture of each pairing of layers and comparison, and an image of layers (GLSL 4.50 §4.1.7: `Array` names a
/// texture of layers, `Shadow` one sampled with a depth comparison; an image is never compared).
const LAYERS_COMPUTE_SOURCE: &str = "#version 450
layout(local_size_x = 1) in;
layout(binding = 0) uniform sampler2D plane;
layout(binding = 1) uniform sampler2DShadow compared;
layout(binding = 2) uniform sampler2DArray layers;
layout(binding = 3) uniform sampler2DArrayShadow compared_layers;
layout(rgba8, binding = 0) uniform readonly image2DArray image_layers;
layout(std430, binding = 0) buffer Results { vec4 sum; };
void main() {
    sum = textureLod(plane, vec2(0.5), 0.0) + vec4(textureLod(compared, vec3(0.5, 0.5, 0.25), 0.0))
        + textureLod(layers, vec3(0.5, 0.5, 1.0), 0.0)
        + vec4(textureGrad(compared_layers, vec4(0.5, 0.5, 1.0, 0.75), vec2(0.0), vec2(0.0)))
        + imageLoad(image_layers, ivec3(1, 2, 3));
}
";

/// spirv/kinds.comp and spirv/subpass.frag, compiled.
const KINDS_SPIRV: &[u8] = include_bytes!("spirv/kinds.spv");
const SUBPASS_SPIRV: &[u8] = include_bytes!("spirv/subpass.spv");

/// The flat form of a SPIR-V program of `stage`, read and made the common form at set 0.
fn spirv_flat<M: MesaCompiler>(compiler: &M, bytes: &[u8], stage: u32, name: &str) -> Flat {
    let words: Vec<u32> = bytes.as_chunks::<4>().0.iter().map(|word| u32::from_le_bytes(*word)).collect();
    let read = compiler.spirv_read(&words, stage, c"main", false).unwrap_or_else(|| panic!("{name} read"));
    let common = compiler.spirv_to_common_form(read, 0, &settings().ranges);
    let result = common.result;
    common.shader.and_then(|shader| compiler.spirv_common_flatten(shader)).unwrap_or_else(|| panic!("{name}: a flat form (result {result})"))
}

/// The flat form of a compute program.
fn compute_flat<M: MesaCompiler>(compiler: &M, source: &str) -> Flat {
    let program = compiled(compiler, [None, None, Some(source), None, None, None]);
    let prepared = compiler.received_compute_prepare(program.compute.expect("a compute stage")).shader.expect("prepared");
    let variant = made(compiler, compiler.prepared_compute_variant(&prepared, settings(), &[], &[]));
    variant.flat.unwrap_or_else(|| panic!("a flat form (result {}) of {source}", variant.result))
}

/// The words of `KINDS_COMPUTE_SOURCE`'s workgroup memory: 4 arrays of 4 four-byte values.
const WORKGROUP_WORDS: u32 = 16;

/// The scalars of a struct's fields, in order.
fn field_scalars(flat: &Flat, ty: &FlatType) -> Vec<u32> {
    if ty.kind != constants::TYPE_STRUCT {
        return Vec::new();
    }
    let first = usize::try_from(ty.element).unwrap_or(usize::MAX);
    let fields = flat.fields.get(first..first.saturating_add(usize::try_from(ty.length).unwrap_or(0))).unwrap_or_default();
    fields.iter().map(|field| flat.types.get(usize::try_from(field.type_).unwrap_or(usize::MAX)).map_or(u32::MAX, |field_type| field_type.scalar)).collect()
}

/// The type of a variable.
pub(crate) fn type_of<'a>(flat: &'a Flat, var: &FlatVar) -> &'a FlatType {
    flat.types.get(usize::try_from(var.type_).unwrap_or(usize::MAX)).unwrap_or_else(|| panic!("the type of {var:?}"))
}

/// Every variable of a program, for a failing test's message: its mode, format and type's kind, scalar, dimension,
/// sampled scalar and whether multisampled.
pub(crate) fn declared(flat: &Flat) -> String {
    let vars: Vec<String> = flat
        .vars
        .iter()
        .map(|var| {
            let ty = type_of(flat, var);
            format!(
                "mode {} binding {} format {} kind {} length {} scalar {} fields {:?} dim {} sampled {} multisampled {} arrayed {} shadow {}",
                var.mode,
                var.binding,
                var.format,
                ty.kind,
                ty.length,
                ty.scalar,
                field_scalars(flat, ty),
                ty.dim,
                ty.sampled,
                ty.multisampled,
                ty.arrayed,
                ty.shadow
            )
        })
        .collect();
    format!("{vars:#?}")
}

/// What the flat form says of each variable's kind (bridge/flat.c's `mode_of`, `scalar_of`, `format_of`, `dim_of`):
/// a compute program's workgroup arrays are one workgroup variable of unsigned words, beside its uniform and storage
/// blocks (each its words); an image of each GLSL storage format is a handle of that format (and of
/// its kind's sampled scalar), an image naming none of none; a texture of each dimension is a handle of it (a rectangle
/// and a multisampled one two-dimensional, the second marked), its sampled scalar its prefix's.
pub fn declared_kinds_right<M: MesaCompiler>(compiler: M) {
    let compiler = &compiler;
    let flat = compute_flat(compiler, KINDS_COMPUTE_SOURCE);
    // The workgroup's arrays become one workgroup array of words (bridge.c's shared_words: shared memory as one array of
    // 32-bit words, as many as its bytes over 4: 16 here).
    let workgroup: Vec<(u32, u32, u32)> = flat.vars.iter().filter(|var| var.mode == constants::VAR_WORKGROUP).map(|var| type_of(&flat, var)).map(|ty| (ty.kind, ty.length, ty.scalar)).collect();
    assert_eq!(workgroup, [(constants::TYPE_ARRAY, WORKGROUP_WORDS, constants::SCALAR_UINT)], "the workgroup's words: {}", declared(&flat));
    // Each block a struct of no scalar kind with one field, its words, unsigned (bridge.c's block variables: a block is
    // read as its words): the default uniform block at 0 and the program's at 1 (`BLOCK_BUFFER`), and the storage
    // block.
    let mut blocks: Vec<(u32, u32, Vec<u32>)> = flat.vars.iter().filter(|var| type_of(&flat, var).kind == constants::TYPE_STRUCT).map(|var| (var.mode, type_of(&flat, var).scalar, field_scalars(&flat, type_of(&flat, var)))).collect();
    blocks.sort_unstable();
    let (signed, unsigned, float, other) = (constants::SCALAR_SINT, constants::SCALAR_UINT, constants::SCALAR_FLOAT, constants::SCALAR_OTHER);
    assert_eq!(blocks, [(constants::VAR_UNIFORM_BUFFER, other, vec![unsigned]), (constants::VAR_UNIFORM_BUFFER, other, vec![unsigned]), (constants::VAR_STORAGE_BUFFER, other, vec![unsigned])], "the blocks: {}", declared(&flat));
    let mut bindings: Vec<(u32, u32)> = flat.vars.iter().filter(|var| type_of(&flat, var).kind == constants::TYPE_STRUCT).map(|var| (var.mode, var.binding)).collect();
    bindings.sort_unstable();
    assert_eq!(bindings, [(constants::VAR_UNIFORM_BUFFER, 0), (constants::VAR_UNIFORM_BUFFER, BLOCK_BUFFER), (constants::VAR_STORAGE_BUFFER, 0)], "the blocks' bindings: {}", declared(&flat));
    // The arrays a program keeps of its own: a function's variables, of their scalars (the global array made the
    // function's, the program having one function).
    let flat = compute_flat(compiler, LOCALS_COMPUTE_SOURCE);
    let mut locals: Vec<(u32, u32, u32, u32)> = flat
        .vars
        .iter()
        .filter(|var| var.mode != constants::VAR_UNIFORM_BUFFER && var.mode != constants::VAR_STORAGE_BUFFER)
        .map(|var| (var.mode, type_of(&flat, var)))
        .map(|(mode, ty)| (mode, ty.kind, ty.length, ty.scalar))
        .collect();
    locals.sort_unstable();
    let own = |scalar: u32| (constants::VAR_FUNCTION, constants::TYPE_ARRAY, 4, scalar);
    assert_eq!(locals, [own(constants::SCALAR_FLOAT), own(constants::SCALAR_BOOL)], "the program's own arrays: {}", declared(&flat));
    let scalar_of_prefix = |prefix: &str| match prefix {
        "i" => constants::SCALAR_SINT,
        "u" => constants::SCALAR_UINT,
        _ => constants::SCALAR_FLOAT,
    };
    // Each image, by its binding, of its own GLSL qualifier's format and sampled scalar.
    for chunk in IMAGE_FORMATS.chunks(IMAGES_A_PROGRAM) {
        let flat = compute_flat(compiler, &images_source(chunk));
        let images: Vec<&FlatVar> = flat.vars.iter().filter(|var| type_of(&flat, var).kind == constants::TYPE_IMAGE).collect();
        assert!(images.iter().all(|var| var.mode == constants::VAR_HANDLE), "every image a handle: {}", declared(&flat));
        let mut found: Vec<(u32, u32, u32)> = images.iter().map(|var| (var.binding, var.format, type_of(&flat, var).sampled)).collect();
        found.sort_unstable();
        let expected: Vec<(u32, u32, u32)> = (0_u32..).zip(chunk).map(|(binding, (_, prefix, format))| (binding, *format, scalar_of_prefix(prefix))).collect();
        assert_eq!(found, expected, "each image's (binding, format, sampled scalar) of {:?}", chunk.iter().map(|(qualifier, _, _)| *qualifier).collect::<Vec<_>>());
    }
    // The limit itself: a program declaring one image more than IMAGES_A_PROGRAM is refused.
    let over = CString::new(images_source(&IMAGE_FORMATS[..=IMAGES_A_PROGRAM])).expect("no zero byte");
    assert!(compiler.glsl_to_nir([None, None, Some(over.as_c_str()), None, None, None]).is_err(), "a program of one image more than {IMAGES_A_PROGRAM} compiled");
    let flat = compute_flat(compiler, DIMENSIONS_COMPUTE_SOURCE);
    let mut textures: Vec<(u32, u32, u32)> = flat
        .vars
        .iter()
        .map(|var| (var, type_of(&flat, var)))
        .filter(|(_, ty)| ty.kind == constants::TYPE_TEXTURE)
        .map(|(var, ty)| {
            assert_eq!(var.mode, constants::VAR_HANDLE, "a texture is a handle: {}", declared(&flat));
            (ty.dim, ty.multisampled, ty.sampled)
        })
        .collect();
    textures.sort_unstable();
    // (A one-dimensional texture is sampled as a two-dimensional one of one row: steps.h's wc_nir_textures_1d_as_2d.)
    let mut expected_textures = vec![
        (constants::DIM_2D, 0, float),
        (constants::DIM_2D, 0, float),
        (constants::DIM_2D, 0, float),
        (constants::DIM_3D, 0, float),
        (constants::DIM_CUBE, 0, float),
        (constants::DIM_BUFFER, 0, float),
        (constants::DIM_2D, 1, float),
        (constants::DIM_2D, 0, signed),
        (constants::DIM_2D, 0, unsigned),
    ];
    expected_textures.sort_unstable();
    assert_eq!(textures, expected_textures, "the textures' (dimension, multisampled, sampled scalar): {}", declared(&flat));
    assert!(flat.types.iter().filter(|ty| ty.kind == constants::TYPE_TEXTURE).all(|ty| ty.arrayed == 0), "no texture of layers: {}", declared(&flat));
    assert!(flat.types.iter().filter(|ty| ty.kind == constants::TYPE_TEXTURE).all(|ty| ty.shadow == 0), "no texture compared: {}", declared(&flat));
    // Layers and comparison (steps.h's common form: each combined image sampler split into a texture and a sampler of
    // the same shape; bridge.c's split_combined_samplers: the texture keeps the dimension and the layers, the bare
    // sampler is a comparison sampler exactly when the combined one compared): each texture's layers as its GLSL type
    // names them and never compared, each sampler compared as its combined one was and of no layers, the image of
    // layers arrayed and never compared; every texture and the image two-dimensional.
    let flat = compute_flat(compiler, LAYERS_COMPUTE_SOURCE);
    let kinds_of = |wanted: &[u32]| {
        let mut found: Vec<(u32, u32, u32, u32)> = flat
            .vars
            .iter()
            .map(|var| type_of(&flat, var))
            .filter(|ty| wanted.contains(&ty.kind))
            .map(|ty| (ty.kind, if ty.kind == constants::TYPE_SAMPLER { 0 } else { ty.dim }, ty.arrayed, ty.shadow))
            .collect();
        found.sort_unstable();
        found
    };
    let (texture, image, sampler, plane) = (constants::TYPE_TEXTURE, constants::TYPE_IMAGE, constants::TYPE_SAMPLER, constants::DIM_2D);
    let mut expected_layered = vec![(texture, plane, 0, 0), (texture, plane, 0, 0), (texture, plane, 1, 0), (texture, plane, 1, 0), (image, plane, 1, 0)];
    expected_layered.sort_unstable();
    assert_eq!(kinds_of(&[texture, image]), expected_layered, "the textures' and the image's (kind, dimension, arrayed, shadow): {}", declared(&flat));
    assert_eq!(kinds_of(&[sampler]), [(sampler, 0, 0, 0), (sampler, 0, 0, 0), (sampler, 0, 0, 1), (sampler, 0, 0, 1)], "the samplers' (kind, arrayed, shadow): {}", declared(&flat));
    // What only SPIR-V brings: a one-dimensional texture and image kept so, push constants, input attachments.
    let resources = |flat: &Flat| {
        let mut found: Vec<(u32, u32, u32, u32, u32, u32)> = flat
            .vars
            .iter()
            .map(|var| (var, type_of(flat, var)))
            .filter(|(_, ty)| ty.kind == constants::TYPE_TEXTURE || ty.kind == constants::TYPE_IMAGE)
            .map(|(var, ty)| (var.mode, ty.kind, ty.dim, ty.multisampled, ty.sampled, var.format))
            .collect();
        found.sort_unstable();
        found
    };
    let flat = spirv_flat(compiler, KINDS_SPIRV, constants::STAGE_COMPUTE, "spirv/kinds.spv");
    let (handle, texture, image) = (constants::VAR_HANDLE, constants::TYPE_TEXTURE, constants::TYPE_IMAGE);
    assert_eq!(resources(&flat), [(handle, texture, constants::DIM_1D, 0, float, constants::FORMAT_NONE), (handle, image, constants::DIM_1D, 0, float, constants::FORMAT_R32_FLOAT)], "spirv/kinds.spv's texture and image: {}", declared(&flat));
    let immediate = flat.vars.iter().filter(|var| var.mode == constants::VAR_IMMEDIATE).count();
    assert_eq!(immediate, 1, "spirv/kinds.spv's push constants: {}", declared(&flat));
    let flat = spirv_flat(compiler, SUBPASS_SPIRV, constants::STAGE_FRAGMENT, "spirv/subpass.spv");
    assert_eq!(resources(&flat), [(handle, image, constants::DIM_SUBPASS, 0, float, constants::FORMAT_NONE); 2], "spirv/subpass.spv's input attachments: {}", declared(&flat));
}

/// The helpers that make the tests' inputs and right values, and judge their outputs, each for fixed inputs worked by
/// hand from the rules their docs state.
#[cfg(test)]
mod helpers_tests {
    use super::{Made, assert_corners, assert_transformed, assert_transformed_sized, corners, field_scalars, generic_output, images_source, nearest, placed, points_given, sampling_given, three, transformed, transforms, type_of};
    use crate::reference::build::{flat, ty, var};
    use crate::reference::{Outputs, Texture};
    use wcontainers_mesa_compiler::{Binding, FlatField, NearestSampler, PositionTransform, constants};

    fn transform(flip_y: bool, half_z: bool, reverse_z: bool, fixed_point_size: bool) -> PositionTransform {
        PositionTransform { flip_y, half_z, reverse_z, fixed_point_size }
    }

    /// The position (0.25, 0.5, 0.75, 2) transformed: y negated; z to (z + w) / 2 = 1.375; z reversed to w - z = 1.25,
    /// or after halving 0.625; the point size's flag moves nothing.
    #[test]
    fn positions_are_transformed_field_by_field() {
        assert_eq!(transformed(&transform(false, false, false, true)), [0.25, 0.5, 0.75, 2.0]);
        assert_eq!(transformed(&transform(true, false, false, false)), [0.25, -0.5, 0.75, 2.0]);
        assert_eq!(transformed(&transform(false, true, false, false)), [0.25, 0.5, 1.375, 2.0]);
        assert_eq!(transformed(&transform(false, false, true, false)), [0.25, 0.5, 1.25, 2.0]);
        assert_eq!(transformed(&transform(true, true, true, false)), [0.25, -0.5, 0.625, 2.0]);
    }

    /// The transforms are the 16 of the four flags, each once.
    #[test]
    fn the_transforms_are_every_one() {
        let every: std::collections::BTreeSet<(bool, bool, bool, bool)> = transforms().iter().map(|t| (t.flip_y, t.half_z, t.reverse_z, t.fixed_point_size)).collect();
        assert_eq!((transforms().len(), every.len()), (16, 16));
    }

    /// A sampler like the suite's base one: unit 1, every axis clamped to its edge, mipmapped, levels 1 to 2, border
    /// 11, 22, 33, 44.
    fn sampler(wrap: [u32; 2], mipmapped: bool, min_lod: f32, max_lod: f32) -> NearestSampler {
        let byte = |value: u32| u8::try_from(value).unwrap_or(u8::MAX);
        NearestSampler { unit: 1, wrap: [byte(wrap[0]), byte(wrap[1]), byte(constants::WRAP_CLAMP_TO_EDGE)], mipmapped, min_lod, max_lod, border: [11, 22, 33, 44] }
    }

    /// OpenGL's nearest rules worked by hand on the 8x8 texture's levels (8, 4, 2, 1): the level of detail clamped, its
    /// level ceil(lod + 0.5) - 1 (at least 0, at most 3), the texel floor(at * side) wrapped on each axis, the border where
    /// an axis that wraps to it is left, and a unit no sampler names as the program wrote it.
    #[test]
    fn nearest_samples_by_opengls_rules() {
        let clamp = constants::WRAP_CLAMP_TO_EDGE;
        let (inside, outside) = ([0.3, 0.6], [1.3, -0.4]);
        // The level: 0 clamped up to 1 (level 1, side 4: texel 1, 2); 5 down to 2 (level 2, side 2: 0, 1); none without
        // mipmaps (level 0, side 8: 2, 4); one half level 0, one and a half level 1; 6 past the last (level 3: 0, 0); -1
        // level 0.
        assert_eq!(nearest(Some(&sampler([clamp; 2], true, 1.0, 2.0)), inside, 0.0), Texture::texel(1, 1, 2));
        assert_eq!(nearest(Some(&sampler([clamp; 2], true, 1.0, 2.0)), inside, 5.0), Texture::texel(2, 0, 1));
        assert_eq!(nearest(Some(&sampler([clamp; 2], false, 1.0, 2.0)), inside, 5.0), Texture::texel(0, 2, 4));
        assert_eq!(nearest(Some(&sampler([clamp; 2], true, 0.0, 4.0)), inside, 0.5), Texture::texel(0, 2, 4));
        assert_eq!(nearest(Some(&sampler([clamp; 2], true, 0.0, 4.0)), inside, 1.5), Texture::texel(1, 1, 2));
        assert_eq!(nearest(Some(&sampler([clamp; 2], true, 0.0, 8.0)), inside, 6.0), Texture::texel(3, 0, 0));
        assert_eq!(nearest(Some(&sampler([clamp; 2], true, -1.0, 4.0)), inside, -1.0), Texture::texel(0, 2, 4));
        // The wraps at level 1 (side 4) of the place (5, -2): repeated 1 and 2, mirrored 2 and 1, clamped 3 and 0.
        let (repeat, mirrored, border) = (constants::WRAP_REPEAT, constants::WRAP_MIRRORED_REPEAT, constants::WRAP_CLAMP_TO_BORDER);
        assert_eq!(nearest(Some(&sampler([repeat, clamp], true, 1.0, 2.0)), outside, 1.0), Texture::texel(1, 1, 0));
        assert_eq!(nearest(Some(&sampler([clamp, repeat], true, 1.0, 2.0)), outside, 1.0), Texture::texel(1, 3, 2));
        assert_eq!(nearest(Some(&sampler([mirrored, mirrored], true, 1.0, 2.0)), outside, 1.0), Texture::texel(1, 2, 1));
        // Mirrored at (4, 2): the side itself turns back to 3; below it, as it is.
        assert_eq!(nearest(Some(&sampler([mirrored, mirrored], true, 1.0, 2.0)), [1.1, 0.6], 1.0), Texture::texel(1, 3, 2));
        assert_eq!(nearest(Some(&sampler([clamp, clamp], true, 1.0, 2.0)), outside, 1.0), Texture::texel(1, 3, 0));
        // The border where an axis that wraps to it is left, on either axis; inside, the texel.
        assert_eq!(nearest(Some(&sampler([border, clamp], true, 1.0, 2.0)), [1.3, 0.6], 1.0), [11, 22, 33, 44]);
        assert_eq!(nearest(Some(&sampler([clamp, border], true, 1.0, 2.0)), [0.3, -0.4], 1.0), [11, 22, 33, 44]);
        assert_eq!(nearest(Some(&sampler([border, border], true, 1.0, 2.0)), inside, 1.0), Texture::texel(1, 1, 2));
        // The first texel (0) is inside; the side itself (1.0: texel 4 of 4) is past the last, the border.
        assert_eq!(nearest(Some(&sampler([border, border], true, 1.0, 2.0)), [0.1, 0.6], 1.0), Texture::texel(1, 0, 2));
        assert_eq!(nearest(Some(&sampler([border, border], true, 1.0, 2.0)), [1.0, 0.6], 1.0), [11, 22, 33, 44]);
        assert_eq!(nearest(None, inside, 1.0), [9999, 9998, 9997, 9996]);
    }

    /// A square's corners worked by hand: the size 3 clamped to the largest, 2; the steps 2 * 0.125 * w (2) = 0.5 in x
    /// and 2 * -0.25 * 2 = -1 in y; the point coordinate's t turned by the block's -1. A size below 1 is 1.
    #[test]
    fn corners_by_the_documented_rule() {
        let block = [2.0, 0.125, -0.25, -1.0];
        let expected = [
            ([-0.5, 1.0, 0.5, 2.0], [0.0, 1.0]),
            ([0.5, 1.0, 0.5, 2.0], [1.0, 1.0]),
            ([-0.5, -1.0, 0.5, 2.0], [0.0, 0.0]),
            ([0.5, -1.0, 0.5, 2.0], [1.0, 0.0]),
        ];
        assert_eq!(corners([0.0, 0.0, 0.5, 2.0], 3.0, 2.0, block), expected);
        assert_eq!(corners([0.0, 0.0, 0.5, 2.0], 0.25, 8.0, block)[0].0, [-0.25, 0.5, 0.5, 2.0]);
        // t's direction a half: the coordinate's t from 0.25 to 0.75.
        let coordinates: Vec<[f32; 2]> = corners([0.0, 0.0, 0.5, 2.0], 1.0, 8.0, [2.0, 0.125, -0.25, 0.5]).into_iter().map(|(_, coordinate)| coordinate).collect();
        assert_eq!(coordinates, [[0.0, 0.25], [1.0, 0.25], [0.0, 0.75], [1.0, 0.75]]);
    }

    /// A variant of the given bindings (kind, binding, new binding).
    fn variant(bindings: &[(u32, u32, u32)]) -> Made {
        let bindings = bindings.iter().map(|&(kind, binding, new_binding)| Binding { kind, set: 0, binding, count: 1, new_binding, stride: 0 }).collect();
        Made { result: 0, bindings, key: Vec::new(), flat: None }
    }

    /// A resource is placed in the set asked at the new binding of its kind and binding; one the variant lacks is refused.
    #[test]
    fn a_resource_is_placed_by_its_kind_and_binding() {
        let made = variant(&[(constants::SLOT_UNIFORM, 1, 7), (constants::SLOT_TEXTURE, 1, 9), (constants::SLOT_TEXTURE, 0, 8)]);
        assert_eq!(placed(&made, 4, constants::SLOT_TEXTURE, 1), (4, 9));
        assert_eq!(placed(&made, 4, constants::SLOT_UNIFORM, 1), (4, 7));
        assert!(std::panic::catch_unwind(|| placed(&made, 4, constants::SLOT_SAMPLER, 1)).is_err(), "a sampler the variant lacks");
    }

    /// The sampling program's inputs: its block (at, lod) at the uniform's place, the float texture of COLOUR and the
    /// integer one at the textures' places, each of the 8x8 texture's levels.
    #[test]
    fn the_sampling_program_is_given_its_block_and_textures() {
        let made = variant(&[(constants::SLOT_UNIFORM, 1, 7), (constants::SLOT_TEXTURE, 0, 8), (constants::SLOT_TEXTURE, 1, 9)]);
        let given = sampling_given(&made, 3, [0.25, 0.75], 1.5);
        assert_eq!(given.buffers.get(&(3, 7)), Some(&vec![0.25_f32.to_bits(), 0.75_f32.to_bits(), 1.5_f32.to_bits(), 0]));
        let float = given.textures.get(&(3, 8)).expect("the float texture");
        assert_eq!((float.integer, float.colour, float.sizes.clone()), (false, [0.125_f32, 0.25, 0.375, 0.5].map(f32::to_bits), vec![[8, 8, 1], [4, 4, 1], [2, 2, 1], [1, 1, 1]]));
        let integer = given.textures.get(&(3, 9)).expect("the integer texture");
        assert_eq!((integer.integer, integer.colour), (true, [9999, 9998, 9997, 9996]));
        assert_eq!((given.buffers.len(), given.textures.len(), given.inputs.len()), (1, 2, 0));
    }

    /// A point's inputs: its position and size (its w) at the built-ins and at the generic inputs of four and one.
    #[test]
    fn a_point_is_given_in_every_place() {
        let given = points_given([1.0, 2.0, 3.0, 4.0]);
        let at = [1.0_f32, 2.0, 3.0, 4.0].map(f32::to_bits);
        let size = [4.0_f32.to_bits(), 0, 0, 0];
        assert_eq!(given.inputs.get(&(constants::BUILTIN_POSITION, 0)), Some(&vec![at]));
        assert_eq!(given.inputs.get(&(constants::BUILTIN_POINT_SIZE, 0)), Some(&vec![size]));
        assert_eq!(given.generic.get(&4), Some(&vec![at]));
        assert_eq!(given.generic.get(&1), Some(&vec![size]));
        assert_eq!((given.inputs.len(), given.generic.len()), (2, 2));
    }

    /// The three words of an integer output.
    #[test]
    fn three_words_of_four() {
        assert_eq!(three(Some([1, 2, 3, 4])), Some([1, 2, 3]));
        assert_eq!(three(None), None);
    }

    /// The location of the one generic output of a count of components: not a built-in's, not an input's.
    #[test]
    fn the_generic_output_of_a_count() {
        let types = vec![ty(constants::TYPE_VECTOR, constants::SCALAR_FLOAT, 4, 0, 0, 0), ty(constants::TYPE_VECTOR, constants::SCALAR_FLOAT, 3, 0, 0, 0)];
        let vars = vec![
            var(constants::VAR_OUTPUT, 0, constants::BUILTIN_POSITION, 0, 0, 0),
            var(constants::VAR_INPUT, 0, constants::BUILTIN_NONE, 1, 0, 0),
            var(constants::VAR_OUTPUT, 0, constants::BUILTIN_NONE, 2, 0, 0),
            var(constants::VAR_OUTPUT, 1, constants::BUILTIN_NONE, 5, 0, 0),
        ];
        let program = flat(types.clone(), vars, Vec::new());
        assert_eq!((generic_output(&program, 4), generic_output(&program, 3)), (2, 5));
        let two = flat(types, vec![var(constants::VAR_OUTPUT, 0, constants::BUILTIN_NONE, 2, 0, 0), var(constants::VAR_OUTPUT, 0, constants::BUILTIN_NONE, 6, 0, 0)], Vec::new());
        assert!(std::panic::catch_unwind(|| generic_output(&two, 4)).is_err(), "two of four components");
    }

    /// Outputs of a position and a point size.
    fn outputs(position: [f32; 4], size: Option<f32>) -> Outputs {
        let mut outputs = Outputs::default();
        outputs.values.insert((constants::BUILTIN_POSITION, 0), position.map(f32::to_bits));
        if let Some(size) = size {
            outputs.values.insert((constants::BUILTIN_POINT_SIZE, 0), [size.to_bits(), 0, 0, 0]);
        }
        outputs
    }

    /// The transform's judge: the position transformed and the size written hold; another position, another size, a size
    /// left under a fixed point size or one removed without it do not.
    #[test]
    fn a_transformed_output_is_judged() {
        let flipped = transform(true, false, false, false);
        let fixed = transform(true, false, false, true);
        let judged = |outputs: Outputs, transform: PositionTransform| std::panic::catch_unwind(move || assert_transformed_sized("m", &outputs, &transform, 6.0)).is_ok();
        assert!(judged(outputs([0.25, -0.5, 0.75, 2.0], Some(6.0)), flipped.clone()));
        assert!(judged(outputs([0.25, -0.5, 0.75, 2.0], None), fixed.clone()));
        assert!(!judged(outputs([0.25, 0.5, 0.75, 2.0], Some(6.0)), flipped.clone()));
        assert!(!judged(outputs([0.25, -0.5, 0.75, 2.0], Some(5.0)), flipped.clone()));
        assert!(!judged(outputs([0.25, -0.5, 0.75, 2.0], Some(6.0)), fixed));
        assert!(!judged(outputs([0.25, -0.5, 0.75, 2.0], None), flipped.clone()));
        // The sampling program's own point size, 6.
        let judged = |outputs: Outputs| std::panic::catch_unwind(|| assert_transformed("m", &outputs, &flipped)).is_ok();
        assert!(judged(outputs([0.25, -0.5, 0.75, 2.0], Some(6.0))));
        assert!(!judged(outputs([0.25, 0.5, 0.75, 2.0], Some(6.0))));
        assert!(!judged(outputs([0.25, -0.5, 0.75, 2.0], Some(5.0))));
    }

    /// The corners' judge: each vertex its corner's position and point coordinate (at its location) holds; another
    /// count, position or coordinate does not.
    #[test]
    fn corners_are_judged() {
        let corner = |position: [f32; 4], coord: [f32; 2]| {
            let mut vertex = outputs(position, None);
            vertex.values.insert((constants::BUILTIN_NONE, 3), [coord[0].to_bits(), coord[1].to_bits(), 0, 0]);
            vertex
        };
        let expected = [([1.0, 2.0, 3.0, 4.0], [0.0, 1.0]), ([5.0, 6.0, 7.0, 8.0], [1.0, 0.0])];
        let judged = |emitted: Vec<Outputs>| std::panic::catch_unwind(move || assert_corners("m", &emitted, &expected, 3)).is_ok();
        assert!(judged(vec![corner([1.0, 2.0, 3.0, 4.0], [0.0, 1.0]), corner([5.0, 6.0, 7.0, 8.0], [1.0, 0.0])]));
        assert!(!judged(vec![corner([1.0, 2.0, 3.0, 4.0], [0.0, 1.0])]));
        assert!(!judged(vec![corner([1.0, 2.0, 3.0, 4.0], [0.0, 1.0]), corner([5.0, 6.0, 7.0, 9.0], [1.0, 0.0])]));
        assert!(!judged(vec![corner([1.0, 2.0, 3.0, 4.0], [0.0, 1.0]), corner([5.0, 6.0, 7.0, 8.0], [1.0, 1.0])]));
    }

    /// A struct's fields' scalars, in order; nothing of a type not a struct. A variable's type is the one it names.
    #[test]
    fn a_structs_field_scalars_and_a_variables_type() {
        let types = vec![
            ty(constants::TYPE_SCALAR, constants::SCALAR_FLOAT, 1, 0, 0, 0),
            ty(constants::TYPE_SCALAR, constants::SCALAR_UINT, 1, 0, 0, 0),
            ty(constants::TYPE_STRUCT, 0, 0, 1, 2, 0),
        ];
        let mut program = flat(types, vec![var(constants::VAR_UNIFORM_BUFFER, 2, constants::BUILTIN_NONE, 0, 0, 0)], Vec::new());
        program.fields = vec![FlatField { type_: 0, offset: 0 }, FlatField { type_: 1, offset: 4 }, FlatField { type_: 0, offset: 8 }];
        let block = type_of(&program, &program.vars[0]).clone();
        assert_eq!(block.kind, constants::TYPE_STRUCT);
        assert_eq!(field_scalars(&program, &block), [constants::SCALAR_UINT, constants::SCALAR_FLOAT]);
        assert_eq!(field_scalars(&program, &program.types[0]), Vec::<u32>::new());
    }

    /// A program's stage values and stage loads, for a failing test's message: each input and output (not another
    /// mode) with its mode, built-in, location and type's kind and components; each load of an input with its variable
    /// and components.
    #[test]
    fn stage_values_told() {
        let types = vec![ty(constants::TYPE_VECTOR, constants::SCALAR_FLOAT, 4, 0, 0, 0)];
        let vars = vec![var(constants::VAR_OUTPUT, 0, constants::BUILTIN_NONE, 3, 0, 0), var(constants::VAR_UNIFORM_BUFFER, 0, constants::BUILTIN_NONE, 0, 0, 0), var(constants::VAR_INPUT, 0, constants::BUILTIN_POSITION, 0, 0, 0)];
        let mut load = crate::reference::build::intrinsic("load_per_vertex_input", 1, &[], [2, 0, 0, 0], 2);
        load.component = 1;
        let instrs = vec![load, crate::reference::build::intrinsic("load_input_vertex", 2, &[], [2, 0, 0, 0], 4), crate::reference::build::intrinsic("store_output", u32::MAX, &[1], [0, 0, 1, 0], 1)];
        let told = super::stage_values(&flat(types, vars, instrs));
        assert_eq!(told, r#"vars ["0: mode 1 builtin 0 location 3 type Some((1, 4))", "2: mode 0 builtin 1 location 0 type Some((1, 4))"]; loads ["load_per_vertex_input var 2 component 1 components 2"]"#);
    }

    /// Every variable of a program, for a failing test's message: its mode, binding, format and type's kind, length,
    /// scalar, fields' scalars, dimension, sampled scalar, multisampling, layers and comparison.
    #[test]
    fn variables_declared() {
        let types = vec![ty(constants::TYPE_SCALAR, constants::SCALAR_UINT, 1, 0, 0, 0), ty(constants::TYPE_STRUCT, 0, 0, 0, 1, 0)];
        let mut program = flat(types, vec![var(constants::VAR_STORAGE_BUFFER, 1, constants::BUILTIN_NONE, 0, 0, 5)], Vec::new());
        program.fields = vec![FlatField { type_: 0, offset: 0 }];
        let expected = format!("[\n    \"mode {} binding 5 format 0 kind {} length 1 scalar 0 fields [{}] dim 0 sampled 0 multisampled 0 arrayed 0 shadow 0\",\n]", constants::VAR_STORAGE_BUFFER, constants::TYPE_STRUCT, constants::SCALAR_UINT);
        assert_eq!(super::declared(&program), expected);
    }

    /// The squares' block turns them: its y step and t's direction negative, so that a sign dropped is told.
    #[test]
    fn the_squares_block_turns_them() {
        const { assert!(super::BLOCK[2] < 0.0 && super::BLOCK[3] < 0.0 && super::BLOCK[1] > 0.0) };
    }

    /// The nearest samplers' place outside the texture is outside on both axes, past one and below zero, so that each
    /// wrap is told on each axis.
    #[test]
    fn the_outside_place_is_outside_on_both_axes() {
        let outside: Vec<[f32; 2]> = super::sampler_cases().iter().filter(|(sampler, _, _)| sampler.wrap[0] != sampler.wrap[1] || sampler.wrap[0] == u8::try_from(constants::WRAP_MIRRORED_REPEAT).unwrap_or(0)).map(|(_, at, _)| *at).collect();
        assert!(outside.contains(&[1.3, -0.4]), "{outside:?}");
        assert!(outside.iter().any(|at| at[0] > 1.0) && outside.iter().any(|at| at[1] < 0.0), "{outside:?}");
    }

    /// The images' program: each image declared at its binding with its format and prefix, read and written; one of no
    /// format only written.
    #[test]
    fn the_images_program_declares_each_image() {
        let text = images_source(&[("rgba8ui", "u", 0), ("", "", 0)]);
        let expected = "#version 450\nlayout(local_size_x = 1) in;\nlayout(binding = 0, rgba8ui) uniform uimage2D image_0;\nlayout(binding = 1) writeonly uniform image2D image_1;\nvoid main() {\n    imageStore(image_0, ivec2(0, 1), imageLoad(image_0, ivec2(1, 0)));\n    imageStore(image_1, ivec2(1, 1), vec4(0.5));\n}\n";
        assert_eq!(text, expected);
    }
}
