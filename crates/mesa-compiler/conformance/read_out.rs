//! Tests that state the right value of each field the glue reads out of the bridge that the other tests leave unstated:
//! a stage value's qualifiers in the flat form, what a stage's preparation reads of it (bridge.h's `struct
//! wc_prepared_form`, steps.h's facts), the names of a GLSL program (bridge.h's `struct
//! wc_glsl_name`), a variant's bindings, and whether squares are sized. Each value is the program's meaning in GLSL or
//! the bridge's documentation of the field, worked by hand.

use wcontainers_mesa_compiler::{Flat, FlatVar, GlslName, MesaCompiler, SlotRange, VariantSettings, constants};

use crate::right::{compiled, declared, made, settings, type_of};

/// A program's sources by stage (enum wc_stage).
type Sources<'a> = [Option<&'a str>; crate::STAGES];

/// flat.h's WC_NONE: no initialiser.
const NO_INITIALISER: u32 = u32::MAX;

/// A vertex program writing each interpolation and qualifier a fragment program can read, its position and one
/// output invariant (GLSL 4.50 §4.6.1), the other outputs not; each written from its attribute (a constant would be
/// folded into the fragment program by Mesa's linker).
const QUALIFIED_VERTEX_SOURCE: &str = "#version 450
layout(location = 0) in vec4 at;
layout(location = 0) out vec4 plain;
layout(location = 1) centroid out vec3 at_centroid;
layout(location = 2) sample out vec2 at_sample;
layout(location = 3) noperspective out float linear;
layout(location = 4) flat out ivec4 whole;
layout(location = 5) flat invariant out uvec2 exact;
invariant gl_Position;
void main() {
    plain = at;
    at_centroid = at.xyz;
    at_sample = at.zw;
    linear = at.x;
    whole = ivec4(at);
    exact = uvec2(at.yx);
    gl_Position = at;
}
";

/// The fragment program reading them (GLSL 4.50 §4.5: perspective unless `noperspective` or `flat`; `centroid` and
/// `sample` where it is interpolated). (The bridge's GLSL front allows no second blend source: its
/// GL_MAX_DUAL_SOURCE_DRAW_BUFFERS is 0.)
const QUALIFIED_FRAGMENT_SOURCE: &str = "#version 450
layout(location = 0) in vec4 plain;
layout(location = 1) centroid in vec3 at_centroid;
layout(location = 2) sample in vec2 at_sample;
layout(location = 3) noperspective in float linear;
layout(location = 4) flat in ivec4 whole;
layout(location = 5) flat in uvec2 exact;
layout(location = 0) out vec4 first;
void main() {
    first = plain + vec4(at_centroid, 1.0) + vec4(at_sample, 0.0, 1.0) + vec4(linear) + vec4(whole) + vec4(exact, 0u, 0u);
}
";

/// A vertex program before a tessellation pair.
const PASSING_VERTEX_SOURCE: &str = "#version 450
layout(location = 0) in vec4 at;
layout(location = 0) out vec4 passed;
void main() {
    gl_Position = at;
    passed = at;
}
";

/// A control program of three control points with one value for the whole patch (GLSL 4.50 §4.3.6 `patch`).
const PATCH_CONTROL_SOURCE: &str = "#version 450
layout(vertices = 3) out;
layout(location = 0) in vec4 passed[];
layout(location = 0) out vec4 handed[];
layout(location = 1) patch out vec2 middle;
void main() {
    handed[gl_InvocationID] = passed[gl_InvocationID];
    gl_out[gl_InvocationID].gl_Position = gl_in[gl_InvocationID].gl_Position;
    middle = passed[0].xy;
    gl_TessLevelOuter[0] = 2.0;
    gl_TessLevelOuter[1] = 2.0;
    gl_TessLevelOuter[2] = 2.0;
    gl_TessLevelInner[0] = 2.0;
}
";

/// The evaluation program reading the patch's value and each point's.
const PATCH_EVALUATION_SOURCE: &str = "#version 450
layout(triangles) in;
layout(location = 0) in vec4 handed[];
layout(location = 1) patch in vec2 middle;
layout(location = 0) out vec4 shaded;
void main() {
    gl_Position = gl_TessCoord.x * gl_in[0].gl_Position + gl_TessCoord.y * gl_in[1].gl_Position + gl_TessCoord.z * gl_in[2].gl_Position;
    shaded = handed[0] + vec4(middle, 0.0, 0.0);
}
";

/// A fragment program after them.
const SHADED_FRAGMENT_SOURCE: &str = "#version 450
layout(location = 0) in vec4 shaded;
layout(location = 0) out vec4 colour;
void main() {
    colour = shaded;
}
";

/// The control points of `PATCH_CONTROL_SOURCE`'s patch, and the draw's patch size (told apart from it).
const CONTROL_POINTS: u32 = 3;
const DRAWN_PATCH: u32 = 4;

/// The flat form of a program's stage after its preparation and a plain draw's variant.
macro_rules! flat_of {
    ($compiler:expr, $program:expr, $stage:ident, $prepare:ident, $variant:ident, $points:expr) => {{
        let prepared = $compiler.$prepare($program.$stage.expect(stringify!($stage))).shader.expect("prepared");
        let form = $compiler.$variant(&prepared, settings(), &[], &[]);
        let result = form.result;
        form.shader.and_then(|variant| $compiler.variant_flatten(variant, $points)).unwrap_or_else(|| panic!("{}: a flat form (result {result})", stringify!($stage)))
    }};
}

/// A stage value's type: its scalar, its components (a scalar's 1), and whether it is an array (one a vertex or
/// control point).
fn shape(flat: &Flat, var: &FlatVar) -> (u32, u32, bool) {
    let ty = type_of(flat, var);
    if ty.kind == constants::TYPE_ARRAY {
        let element = flat.types.get(usize::try_from(ty.element).unwrap_or(usize::MAX)).unwrap_or_else(|| panic!("the element of {ty:?}"));
        return (element.scalar, element.components.max(1), true);
    }
    (ty.scalar, ty.components.max(1), false)
}

/// The program's generic stage values of `mode` (no built-in), each its shape and the fields `pick` takes, sorted.
fn generic<T: Ord>(flat: &Flat, mode: u32, pick: impl Fn(&FlatVar) -> T) -> Vec<((u32, u32, bool), T)> {
    let mut found: Vec<((u32, u32, bool), T)> = flat.vars.iter().filter(|var| var.mode == mode && var.builtin == constants::BUILTIN_NONE).map(|var| (shape(flat, var), pick(var))).collect();
    found.sort();
    found
}

/// Every stage value of the flat form is readable, writable, of no format and no initialiser (flat.c's add_slots: a
/// slot's variable is the stage's own).
fn assert_stage_values_plain(flat: &Flat, what: &str) {
    for var in flat.vars.iter().filter(|var| var.mode == constants::VAR_INPUT || var.mode == constants::VAR_OUTPUT) {
        assert_eq!((var.readable, var.writable, var.format, var.initialised), (1, 1, constants::FORMAT_NONE, NO_INITIALISER), "{what}: {var:?}");
    }
}

/// Each stage value's qualifiers: a fragment input's interpolation (perspective, linear for `noperspective`, flat for
/// `flat` and every integer), `centroid` and `sample` where it is so interpolated; the one output of the first blend
/// source (0); a generic output `invariant` and no other; a
/// control program's patch output and the evaluation program's patch input (patch 1, each point's value 0); and every
/// stage value readable, writable, of no format and no initialiser.
pub fn stage_values_right<M: MesaCompiler>(compiler: M) {
    let compiler = &compiler;
    let float = constants::SCALAR_FLOAT;
    let program = compiled(compiler, [Some(QUALIFIED_VERTEX_SOURCE), Some(QUALIFIED_FRAGMENT_SOURCE), None, None, None, None]);
    let fragment = flat_of!(compiler, program, fragment, received_fragment_prepare, prepared_fragment_variant, 0);
    // (Each by its components: Mesa's linker packs the integer inputs into slots of floats, their bits kept.)
    let mut inputs: Vec<(u32, (u32, u32, u32))> = generic(&fragment, constants::VAR_INPUT, |var| (var.interpolation, var.centroid, var.sample)).into_iter().map(|((_, components, _), qualifiers)| (components, qualifiers)).collect();
    inputs.sort_unstable();
    let (perspective, linear, flat) = (constants::INTERP_PERSPECTIVE, constants::INTERP_LINEAR, constants::INTERP_FLAT);
    let mut expected = vec![(4, (perspective, 0, 0)), (3, (perspective, 1, 0)), (2, (perspective, 0, 1)), (1, (linear, 0, 0)), (4, (flat, 0, 0)), (2, (flat, 0, 0))];
    expected.sort();
    assert_eq!(inputs, expected, "the fragment inputs' (components, (interpolation, centroid, sample)): {}", declared(&fragment));
    let sources: Vec<u32> = generic(&fragment, constants::VAR_OUTPUT, |var| var.blend_source).into_iter().map(|(_, source)| source).collect();
    assert_eq!(sources, [0], "the one output's blend source: {}", declared(&fragment));
    assert_stage_values_plain(&fragment, "the fragment program");
    let program = compiled(compiler, [Some(QUALIFIED_VERTEX_SOURCE), Some(QUALIFIED_FRAGMENT_SOURCE), None, None, None, None]);
    let vertex = flat_of!(compiler, program, vertex, received_vertex_prepare, prepared_vertex_variant, 0);
    let mut outputs: Vec<(u32, u32)> = generic(&vertex, constants::VAR_OUTPUT, |var| var.invariant).into_iter().map(|((_, components, _), invariant)| (components, invariant)).collect();
    outputs.sort_unstable();
    assert_eq!(outputs, [(1, 0), (2, 0), (2, 1), (3, 0), (4, 0), (4, 0)], "the vertex outputs' (components, invariant): {}", declared(&vertex));
    assert!(vertex.vars.iter().all(|var| var.patch == 0 && var.stream == 0 && var.blend_source == 0), "no patch value, stream or blend source: {}", declared(&vertex));
    assert_stage_values_plain(&vertex, "the vertex program");
    let sources: Sources<'_> = [Some(PASSING_VERTEX_SOURCE), Some(SHADED_FRAGMENT_SOURCE), None, None, Some(PATCH_CONTROL_SOURCE), Some(PATCH_EVALUATION_SOURCE)];
    let program = compiled(compiler, sources);
    let control = flat_of!(compiler, program, tess_control, received_tess_control_prepare, prepared_tess_control_variant, DRAWN_PATCH);
    assert_eq!(generic(&control, constants::VAR_OUTPUT, |var| var.patch), [((float, 2, false), 1), ((float, 4, true), 0)], "the control outputs' (shape, patch): {}", declared(&control));
    assert_stage_values_plain(&control, "the control program");
    let program = compiled(compiler, sources);
    let evaluation = flat_of!(compiler, program, tess_evaluation, received_tess_evaluation_prepare, prepared_tess_evaluation_variant, CONTROL_POINTS);
    assert_eq!(generic(&evaluation, constants::VAR_INPUT, |var| var.patch), [((float, 2, false), 1), ((float, 4, true), 0)], "the evaluation inputs' (shape, patch): {}", declared(&evaluation));
    println!("STAGE VALUES 5 checked");
}

/// A fragment program writing gl_SampleMask (GLSL 4.50 §7.1.5).
const MASKING_FRAGMENT_SOURCE: &str = "#version 450
layout(location = 0) out vec4 colour;
void main() {
    gl_SampleMask[0] = 5;
    colour = vec4(1.0);
}
";

/// A fragment program reading gl_SamplePosition.
const POSITIONED_FRAGMENT_SOURCE: &str = "#version 450
layout(location = 0) out vec4 colour;
void main() {
    colour = vec4(gl_SamplePosition, 0.0, 1.0);
}
";

/// A fragment program reading its target's texel (framebuffer fetch).
const FETCHING_FRAGMENT_SOURCE: &str = "#version 450
#extension GL_EXT_shader_framebuffer_fetch_non_coherent : require
layout(location = 0, noncoherent) inout vec4 colour;
void main() {
    colour = colour * 0.5;
}
";

/// A compute program with an image of a format (unit 0) and one without (unit 1, only stored to: GLSL 4.50 §4.10), and
/// textures sampled of floats (unit 0), signed (1) and unsigned integers (2), and one of signed integers only
/// fetched (3): each binding its declaration's place, so that a unit is the same whether counted by binding or by
/// order.
const UNITS_COMPUTE_SOURCE: &str = "#version 450
layout(local_size_x = 1) in;
layout(r32f, binding = 0) uniform image2D formatted;
layout(binding = 1) writeonly uniform image2D formatless;
layout(binding = 0) uniform sampler2D floats;
layout(binding = 1) uniform isampler2D signed_values;
layout(binding = 2) uniform usampler2D unsigned_values;
layout(binding = 3) uniform isampler2D fetched;
void main() {
    vec4 sum = imageLoad(formatted, ivec2(0)) + textureLod(floats, vec2(0.5), 0.0) + vec4(textureLod(signed_values, vec2(0.5), 0.0))
        + vec4(textureLod(unsigned_values, vec2(0.5), 0.0)) + vec4(texelFetch(fetched, ivec2(0), 0));
    imageStore(formatless, ivec2(1), sum);
}
";

/// A geometry program writing gl_Layer, with one generic output (location 0) and at most five vertices of points.
const LAYERED_GEOMETRY_SOURCE: &str = "#version 450
layout(points) in;
layout(OUTPUT, max_vertices = 5) out;
layout(location = 0) in vec4 passed[];
layout(location = 0) out vec4 shaded;
void main() {
    gl_Position = gl_in[0].gl_Position;
    LAYER
    shaded = passed[0];
    EmitVertex();
}
";

/// What a stage's preparation reads of it (bridge.h's `struct wc_prepared_form`, steps.h): a fragment program's sample
/// positions read, sample mask written and target fetched, each true for the program that does it and false for
/// another; the image units declared without a format and the texture units sampled of integers (not fetched), a bit
/// each; the layer a geometry program names, at the location after its one generic output (1), none for one naming no
/// layer; a geometry program's most vertices (5) and a control program's control points out (3), zero elsewhere;
/// points made by a geometry program of points out and an evaluation program in point mode, not by others; storage
/// passed through by no program using none; and the generic slots a fragment program reads ending after its two.
pub fn prepared_facts_right<M: MesaCompiler>(compiler: M) {
    let compiler = &compiler;
    let mut checked = 0;
    let fragment_facts = |source: &str| {
        let program = compiled(compiler, [Some(PASSING_VERTEX_SOURCE), Some(source), None, None, None, None]);
        let form = compiler.received_fragment_prepare(program.fragment.expect("a fragment stage"));
        (form.reads_sample_positions, form.writes_sample_mask, form.fetches_target)
    };
    assert_eq!(fragment_facts(POSITIONED_FRAGMENT_SOURCE), (true, false, false), "a fragment program reading gl_SamplePosition");
    assert_eq!(fragment_facts(MASKING_FRAGMENT_SOURCE), (false, true, false), "a fragment program writing gl_SampleMask");
    assert_eq!(fragment_facts(FETCHING_FRAGMENT_SOURCE), (false, false, true), "a fragment program fetching its target");
    checked += 3;
    let program = compiled(compiler, [None, None, Some(UNITS_COMPUTE_SOURCE), None, None, None]);
    let form = compiler.received_compute_prepare(program.compute.expect("a compute stage"));
    assert_eq!((form.formatless_images, form.integer_sampled_units), (1 << 1, (1 << 1) | (1 << 2)), "the formatless image units and the integer sampled units");
    assert_eq!((form.named_layer, form.generic_end, form.geometry_vertices_out, form.control_points_out, form.makes_points, form.passes_through), (u32::MAX, 0, 0, 0, false, false), "a compute program");
    checked += 1;
    for (output, layer, named, points) in [("points", "gl_Layer = 2;", 1, true), ("line_strip", "", u32::MAX, false)] {
        let source = LAYERED_GEOMETRY_SOURCE.replace("OUTPUT", output).replace("LAYER", layer);
        let program = compiled(compiler, [Some(PASSING_VERTEX_SOURCE), Some(SHADED_FRAGMENT_SOURCE), None, Some(&source), None, None]);
        let form = compiler.received_geometry_prepare(program.geometry.expect("a geometry stage"));
        assert_eq!((form.named_layer, form.geometry_vertices_out, form.control_points_out, form.makes_points), (named, 5, 0, points), "a geometry program of {output} out, {layer:?}");
        checked += 1;
    }
    let sources: Sources<'_> = [Some(PASSING_VERTEX_SOURCE), Some(SHADED_FRAGMENT_SOURCE), None, None, Some(PATCH_CONTROL_SOURCE), Some(PATCH_EVALUATION_SOURCE)];
    let program = compiled(compiler, sources);
    let form = compiler.received_tess_control_prepare(program.tess_control.expect("a control stage"));
    assert_eq!((form.geometry_vertices_out, form.control_points_out, form.makes_points), (0, CONTROL_POINTS, false), "the control program");
    checked += 1;
    for (layout, points) in [("triangles", false), ("triangles, point_mode", true)] {
        let evaluation = PATCH_EVALUATION_SOURCE.replace("layout(triangles) in;", &format!("layout({layout}) in;"));
        let program = compiled(compiler, [Some(PASSING_VERTEX_SOURCE), Some(SHADED_FRAGMENT_SOURCE), None, None, Some(PATCH_CONTROL_SOURCE), Some(&evaluation)]);
        let form = compiler.received_tess_evaluation_prepare(program.tess_evaluation.expect("an evaluation stage"));
        assert_eq!((form.makes_points, form.passes_through, form.control_points_out), (points, false, 0), "an evaluation program of {layout}");
        assert!(form.pass_through.iter().all(Option::is_none), "no pass-through program for one using no storage");
        checked += 1;
    }
    let program = compiled(compiler, [Some(QUALIFIED_VERTEX_SOURCE), Some(QUALIFIED_FRAGMENT_SOURCE), None, None, None, None]);
    let form = compiler.received_fragment_prepare(program.fragment.expect("a fragment stage"));
    assert_eq!((form.generic_end, form.makes_points, form.passes_through), (6, false, false), "the fragment program reading locations 0 to 5");
    checked += 1;
    println!("PREPARED FACTS {checked} checked");
}

/// A vertex program with a name of each kind: attributes (one read in full, a matrix of which only the second column is
/// read), outputs of each interpolation, a default-block vec4 and float, a uniform block, a storage block, a sampler,
/// an array of three samplers and an image.
const NAMING_VERTEX_SOURCE: &str = "#version 450
layout(location = 3) in vec4 position;
layout(location = 5) in mat2 turn;
layout(location = 0) out vec4 smoothly;
layout(location = 1) flat out ivec2 flatly;
layout(location = 2) noperspective out vec3 linearly;
layout(location = 3) smooth out vec2 said_smooth;
layout(location = 4) out vec4 pair[2];
uniform vec4 tint;
uniform float gain;
layout(std140, binding = 0) uniform Block { vec4 shift; };
layout(std430, binding = 0) buffer Store { uint counted[]; };
layout(binding = 2) uniform sampler2D picture;
layout(binding = 4) uniform sampler2D many[3];
layout(r32ui, binding = 3) uniform uimage2D marks;
void main() {
    gl_Position = position + vec4(turn[1], 0.0, 0.0) + tint * gain + shift;
    smoothly = textureLod(picture, vec2(0.5), 0.0) + textureLod(many[0], vec2(0.5), 0.0) + textureLod(many[2], vec2(0.5), 0.0);
    flatly = ivec2(imageLoad(marks, ivec2(0)).xy);
    linearly = vec3(float(counted[1]));
    said_smooth = vec2(1.0);
    pair[0] = vec4(2.0);
    pair[1] = vec4(3.0);
}
";

/// The fragment program reading them all.
const NAMED_FRAGMENT_SOURCE: &str = "#version 450
layout(location = 0) in vec4 smoothly;
layout(location = 1) flat in ivec2 flatly;
layout(location = 2) noperspective in vec3 linearly;
layout(location = 3) smooth in vec2 said_smooth;
layout(location = 4) in vec4 pair[2];
layout(location = 0) out vec4 colour;
void main() {
    colour = smoothly + vec4(flatly, 0, 0) + vec4(linearly, 1.0) + vec4(said_smooth, 0.0, 0.0) + pair[0] + pair[1];
}
";

/// One name as the test states it: kind, name, type, interpolation, at, count, element.
type Named = (u32, String, Option<String>, u32, u32, u32, u32);

fn named(name: &GlslName) -> Named {
    let text = |bytes: &Option<Vec<u8>>| bytes.as_deref().map(|bytes| String::from_utf8_lossy(bytes).to_string());
    (name.kind, text(&name.name).unwrap_or_default(), text(&name.type_), name.interpolation, name.at, name.count, name.element)
}

/// The names of a GLSL program's vertex stage (bridge.h's `struct wc_glsl_name`): each attribute at its vertex element
/// (its rank among the slots read: steps.h's wc_nir_number_vertex_elements) for the run of slots read, the matrix's
/// name its second column's (element 1); each output at its location, its locations counted, with its type and
/// interpolation qualifier; the default block's uniforms at their first word and words (the vec4 at 0, 4 words; the
/// float after it at 4, 1 word); the uniform block at 1 (Gallium's 0 the default block); the storage block after the
/// uniform blocks (2); each sampler and each image at its place among the program's own (Gallium's numbering: the unit
/// an OpenGL binding names is mapped to it at each draw), an array's places counted.
pub fn names_right<M: MesaCompiler>(compiler: M) {
    let compiler = &compiler;
    let program = compiled(compiler, [Some(NAMING_VERTEX_SOURCE), Some(NAMED_FRAGMENT_SOURCE), None, None, None, None]);
    let mut names: Vec<Named> = program.names[usize::try_from(constants::STAGE_VERTEX).unwrap_or(usize::MAX)].iter().map(named).collect();
    names.sort();
    let (unqualified, smooth, flat, noperspective) =
        (constants::GLSL_INTERPOLATION_UNQUALIFIED, constants::GLSL_INTERPOLATION_SMOOTH, constants::GLSL_INTERPOLATION_FLAT, constants::GLSL_INTERPOLATION_NOPERSPECTIVE);
    let of = |kind: u32, name: &str, ty: Option<&str>, interpolation: u32, at: u32, count: u32, element: u32| (kind, name.to_string(), ty.map(str::to_string), interpolation, at, count, element);
    let mut expected = vec![
        of(constants::GLSL_INPUT, "position", Some("vec4"), unqualified, 0, 1, 0),
        of(constants::GLSL_INPUT, "turn", Some("mat2"), unqualified, 1, 1, 1),
        of(constants::GLSL_OUTPUT, "smoothly", Some("vec4"), unqualified, 0, 1, 0),
        of(constants::GLSL_OUTPUT, "flatly", Some("ivec2"), flat, 1, 1, 0),
        of(constants::GLSL_OUTPUT, "linearly", Some("vec3"), noperspective, 2, 1, 0),
        of(constants::GLSL_OUTPUT, "said_smooth", Some("vec2"), smooth, 3, 1, 0),
        of(constants::GLSL_OUTPUT, "pair", Some("vec4[2]"), unqualified, 4, 2, 0),
        of(constants::GLSL_UNIFORM, "tint", None, unqualified, 0, 4, 0),
        of(constants::GLSL_UNIFORM, "gain", None, unqualified, 4, 1, 0),
        of(constants::GLSL_UNIFORM_BLOCK, "Block", None, unqualified, 1, 1, 0),
        of(constants::GLSL_STORAGE_BLOCK, "Store", None, unqualified, 2, 1, 0),
        of(constants::GLSL_SAMPLER, "picture", None, unqualified, 0, 1, 0),
        of(constants::GLSL_SAMPLER, "many", None, unqualified, 1, 3, 0),
        of(constants::GLSL_IMAGE, "marks", None, unqualified, 0, 1, 0),
    ];
    expected.sort();
    assert_eq!(names, expected, "the vertex stage's names: (kind, name, type, interpolation, at, count, element)");
    println!("NAMES {} checked", expected.len());
}

/// A compute program with a uniform block and a storage block.
const BLOCKS_COMPUTE_SOURCE: &str = "#version 450
layout(local_size_x = 1) in;
layout(std140, binding = 0) uniform Block { vec4 one; vec4 two; };
layout(std430, binding = 0) buffer Store { uint head; uvec2 tail[]; };
void main() {
    tail[1] = uvec2(one.xy + two.zw) + uvec2(head);
}
";

/// spirv/kinds.comp, compiled: a texture, an image and a storage block of one vec4 (16 bytes), each at set 0.
const KINDS_SPIRV: &[u8] = include_bytes!("spirv/kinds.spv");

/// SPIR-V's OpDecorate and its DescriptorSet decoration.
const OP_DECORATE: u32 = 71;
const DESCRIPTOR_SET: u32 = 34;

/// A SPIR-V module's words with every DescriptorSet decoration made `set`.
fn in_set(bytes: &[u8], set: u32) -> Vec<u32> {
    let mut words: Vec<u32> = bytes.as_chunks::<4>().0.iter().map(|word| u32::from_le_bytes(*word)).collect();
    // After the five words of the header, each instruction its word count (high half) and opcode (low half) first.
    let mut at = 5;
    while at < words.len() {
        let (count, opcode) = (usize::try_from(words[at] >> 16).unwrap_or(usize::MAX), words[at] & 0xFFFF);
        if opcode == OP_DECORATE && count == 4 && words.get(at + 2) == Some(&DESCRIPTOR_SET) {
            words[at + 3] = set;
        }
        at += count.max(1);
    }
    words
}

/// A binding carries the set and binding the program declared (bridge.h's `struct wc_binding`: one resource as the
/// program declared it): a GLSL program's every binding at set 0 (GLSL has none), a SPIR-V program's at the set it
/// declares (here 2); and a storage block's stride, its runtime-sized array's step or else its block's size: through
/// GLSL the block's words (the GLSL route reads a storage block as an array of 32-bit words: 4), through SPIR-V its one
/// vec4 (16); a uniform block's none.
pub fn binding_strides_right<M: MesaCompiler>(compiler: M) {
    let compiler = &compiler;
    let program = compiled(compiler, [None, None, Some(BLOCKS_COMPUTE_SOURCE), None, None, None]);
    let prepared = compiler.received_compute_prepare(program.compute.expect("a compute stage")).shader.expect("prepared");
    let set_three = VariantSettings { set: 3, ranges: [0, 1, 2, 3].map(|_| SlotRange { first: 0, slots: 64 }), ..settings() };
    let variant = made(compiler, compiler.prepared_compute_variant(&prepared, set_three, &[], &[]));
    let mut found: Vec<(u32, u32, u32)> = variant.bindings.iter().map(|binding| (binding.kind, binding.set, binding.stride)).collect();
    found.sort_unstable();
    assert!(found.iter().all(|(_, set, _)| *set == 0), "every binding at the program's set 0: {:?}", variant.bindings);
    let storage: Vec<u32> = found.iter().filter(|(kind, _, _)| *kind == constants::SLOT_STORAGE).map(|(_, _, stride)| *stride).collect();
    let uniform: Vec<u32> = found.iter().filter(|(kind, _, _)| *kind == constants::SLOT_UNIFORM).map(|(_, _, stride)| *stride).collect();
    assert_eq!((storage, uniform.iter().all(|stride| *stride == 0)), (vec![4], true), "the GLSL blocks' strides: {:?}", variant.bindings);
    let read = compiler.spirv_read(&in_set(KINDS_SPIRV, 2), constants::STAGE_COMPUTE, c"main", false).expect("spirv/kinds.spv read");
    let common = compiler.spirv_to_common_form(read, 0, &settings().ranges);
    assert!(!common.bindings.is_empty() && common.bindings.iter().all(|binding| binding.set == 2), "every binding at the set the program declares: {:?}", common.bindings);
    // (The image is of the storage kind too, at binding 1; the block at 2.)
    let storage: Vec<(u32, u32)> = common.bindings.iter().filter(|binding| binding.kind == constants::SLOT_STORAGE).map(|binding| (binding.binding, binding.stride)).collect();
    assert_eq!(storage, [(1, 0), (2, 16)], "spirv/kinds.spv's image (no stride) and storage block (its size): {:?}", common.bindings);
    println!("BINDING STRIDES 4 checked");
}

/// A vertex program writing no point size.
const UNSIZED_VERTEX_SOURCE: &str = "#version 450
layout(location = 0) in vec4 at;
layout(location = 0) out vec4 shaded;
void main() {
    gl_Position = at;
    shaded = at;
}
";

/// A vertex program writing a point size.
const SIZED_VERTEX_SOURCE: &str = "#version 450
layout(location = 0) in vec4 at;
layout(location = 0) out vec4 shaded;
void main() {
    gl_Position = at;
    gl_PointSize = at.w;
    shaded = at;
}
";

/// A geometry program after a vertex program writing no point size.
const AFTER_UNSIZED_GEOMETRY_SOURCE: &str = "#version 450
layout(points) in;
layout(points, max_vertices = 1) out;
layout(location = 0) in vec4 shaded[];
layout(location = 0) out vec4 passed_on;
void main() {
    gl_Position = gl_in[0].gl_Position;
    passed_on = shaded[0];
    EmitVertex();
}
";

/// Squares are sized exactly when the program writes a point size (bridge.h's `struct wc_squares`): a vertex program
/// writing one, and not a vertex program writing none before a geometry program.
pub fn squares_sized_right<M: MesaCompiler>(compiler: M) {
    let compiler = &compiler;
    let after = SHADED_FRAGMENT_SOURCE.replace("in vec4 shaded", "in vec4 passed_on").replace("colour = shaded", "colour = passed_on");
    for (sources, sized) in [([Some(SIZED_VERTEX_SOURCE), Some(SHADED_FRAGMENT_SOURCE), None, None, None, None], true), ([Some(UNSIZED_VERTEX_SOURCE), Some(after.as_str()), None, Some(AFTER_UNSIZED_GEOMETRY_SOURCE), None, None], false)] {
        let program = compiled(compiler, sources);
        let prepared = compiler.received_vertex_prepare(program.vertex.expect("a vertex stage")).shader.expect("prepared");
        let squares = compiler.prepared_vertex_points_as_squares(&prepared, 1, 8.0);
        assert_eq!(squares.sized, sized, "squares of a vertex program {}", if sized { "writing a point size" } else { "writing none, before a geometry program" });
    }
    println!("SQUARES SIZED 2 checked");
}
