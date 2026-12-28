//! Tests that state the right value of each field the glue reads out of the bridge that the other tests leave unstated:
//! a stage value's qualifiers in the flat form, what a stage's preparation reads of it (bridge.h's `struct
//! wc_prepared_form`, steps.h's facts), the names of a GLSL program (bridge.h's `struct
//! wc_glsl_name`), a variant's bindings, and whether squares are sized. Each value is the program's meaning in GLSL or
//! the bridge's documentation of the field, worked by hand.

use wcontainers_mesa_compiler::{Flat, FlatVar, GlslName, MesaCompiler, VariantSettings, constants};

use crate::right::{compiled, declared, made, settings, type_of};

/// A program's sources by stage (enum wc_stage).
type Sources<'a> = [Option<&'a str>; crate::STAGES];

/// flat.h's WC_NONE: no initialiser.
const NO_INITIALISER: u32 = u32::MAX;

/// A vertex program writing each interpolation and qualifier a fragment program can read, its position and one
/// output invariant (GLSL 4.50 §4.6.1), the other outputs not; each written from its attribute (a constant would be
/// folded into the fragment program by Mesa's linker): the position as it is, the invariant output converted, the
/// others by arithmetic the compiler may reorder.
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
    plain = at * 2.0;
    at_centroid = at.xyz * 3.0;
    at_sample = at.zw * 4.0;
    linear = at.x * 5.0;
    whole = ivec4(at);
    exact = uvec2(at.yx);
    gl_Position = at;
}
";

/// The fragment program reading them (GLSL 4.50 §4.5: perspective unless `noperspective` or `flat`; `centroid` and
/// `sample` where it is interpolated).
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

/// The fragment program reading only the interpolated values of `QUALIFIED_VERTEX_SOURCE` (each of components of its
/// own, so that each is told apart by its components alone: Mesa's linker places a program pair's values itself).
const INTERPOLATED_FRAGMENT_SOURCE: &str = "#version 450
layout(location = 0) in vec4 plain;
layout(location = 1) centroid in vec3 at_centroid;
layout(location = 2) sample in vec2 at_sample;
layout(location = 3) noperspective in float linear;
layout(location = 0) out vec4 first;
void main() {
    first = plain + vec4(at_centroid, 1.0) + vec4(at_sample, 0.0, 1.0) + vec4(linear);
}
";

/// The fragment program reading only the values of `QUALIFIED_VERTEX_SOURCE` that are not interpolated.
const UNINTERPOLATED_FRAGMENT_SOURCE: &str = "#version 450
layout(location = 4) flat in ivec4 whole;
layout(location = 5) flat in uvec2 exact;
layout(location = 0) out vec4 first;
void main() {
    first = vec4(whole) + vec4(exact, 0u, 0u);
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

/// The invariant of a program's position output, or None when it has none.
fn position_invariant(flat: &Flat) -> Option<u32> {
    flat.vars.iter().find(|var| var.mode == constants::VAR_OUTPUT && var.builtin == constants::BUILTIN_POSITION).map(|var| var.invariant)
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
    // (Each by its components: Mesa's linker packs the integer inputs into slots of floats, their bits kept; so the
    // values interpolated, each of components of its own, are read apart from the others.)
    let (perspective, linear, flat) = (constants::INTERP_PERSPECTIVE, constants::INTERP_LINEAR, constants::INTERP_FLAT);
    let qualifiers = |fragment_source: &str, expected: &[(u32, (u32, u32, u32))]| {
        let program = compiled(compiler, [Some(QUALIFIED_VERTEX_SOURCE), Some(fragment_source), None, None, None, None]);
        let fragment = flat_of!(compiler, program, fragment, received_fragment_prepare, prepared_fragment_variant, 0);
        let mut inputs: Vec<(u32, (u32, u32, u32))> = generic(&fragment, constants::VAR_INPUT, |var| (var.interpolation, var.centroid, var.sample)).into_iter().map(|((_, components, _), qualifiers)| (components, qualifiers)).collect();
        inputs.sort_unstable();
        assert_eq!(inputs, expected, "the fragment inputs' (components, (interpolation, centroid, sample)): {}", declared(&fragment));
    };
    qualifiers(INTERPOLATED_FRAGMENT_SOURCE, &[(1, (linear, 0, 0)), (2, (perspective, 0, 1)), (3, (perspective, 1, 0)), (4, (perspective, 0, 0))]);
    qualifiers(UNINTERPOLATED_FRAGMENT_SOURCE, &[(2, (flat, 0, 0)), (4, (flat, 0, 0))]);
    let sources: Vec<u32> = generic(&fragment, constants::VAR_OUTPUT, |var| var.blend_source).into_iter().map(|(_, source)| source).collect();
    assert_eq!(sources, [0], "the one output's blend source: {}", declared(&fragment));
    assert_stage_values_plain(&fragment, "the fragment program");
    let program = compiled(compiler, [Some(QUALIFIED_VERTEX_SOURCE), Some(QUALIFIED_FRAGMENT_SOURCE), None, None, None, None]);
    let vertex = flat_of!(compiler, program, vertex, received_vertex_prepare, prepared_vertex_variant, 0);
    let mut outputs: Vec<(u32, u32)> = generic(&vertex, constants::VAR_OUTPUT, |var| var.invariant).into_iter().map(|((_, components, _), invariant)| (components, invariant)).collect();
    outputs.sort_unstable();
    assert_eq!(outputs, [(1, 0), (2, 0), (2, 1), (3, 0), (4, 0), (4, 0)], "the vertex outputs' (components, invariant): {}", declared(&vertex));
    assert!(vertex.vars.iter().all(|var| var.patch == 0), "no patch value: {}", declared(&vertex));
    assert!(vertex.vars.iter().all(|var| var.stream == 0), "no stream: {}", declared(&vertex));
    assert!(vertex.vars.iter().all(|var| var.blend_source == 0), "no blend source: {}", declared(&vertex));
    assert_stage_values_plain(&vertex, "the vertex program");
    assert_eq!(position_invariant(&vertex), Some(1), "`invariant gl_Position`: the position is invariant: {}", declared(&vertex));
    let sources: Sources<'_> = [Some(PASSING_VERTEX_SOURCE), Some(SHADED_FRAGMENT_SOURCE), None, None, Some(PATCH_CONTROL_SOURCE), Some(PATCH_EVALUATION_SOURCE)];
    let program = compiled(compiler, sources);
    let control = flat_of!(compiler, program, tess_control, received_tess_control_prepare, prepared_tess_control_variant, DRAWN_PATCH);
    assert_eq!(generic(&control, constants::VAR_OUTPUT, |var| var.patch), [((float, 2, false), 1), ((float, 4, true), 0)], "the control outputs' (shape, patch): {}", declared(&control));
    assert_stage_values_plain(&control, "the control program");
    let program = compiled(compiler, sources);
    let evaluation = flat_of!(compiler, program, tess_evaluation, received_tess_evaluation_prepare, prepared_tess_evaluation_variant, CONTROL_POINTS);
    assert_eq!(generic(&evaluation, constants::VAR_INPUT, |var| var.patch), [((float, 2, false), 1), ((float, 4, true), 0)], "the evaluation inputs' (shape, patch): {}", declared(&evaluation));
    assert_eq!(position_invariant(&evaluation), Some(0), "a position not declared invariant: {}", declared(&evaluation));
}

/// A vertex program of outputs declared invariant or not (GLSL 4.50 §4.8.1), each made with no arithmetic the compiler
/// may reorder or by arithmetic it may: one not declared made in a loop (a register once the flattening leaves SSA),
/// one not declared a plain copy of an attribute, one not declared chosen in a branch holding a loop; one declared a
/// plain copy of another attribute, one declared made in a loop; the position not declared.
const INVARIANCE_VERTEX_SOURCE: &str = "#version 450
layout(location = 0) in vec4 at;
layout(location = 1) in vec4 by;
layout(location = 2) in int count;
layout(location = 0) out vec4 looped;
layout(location = 1) out vec4 copied;
layout(location = 2) out vec4 chosen;
layout(location = 3) invariant out vec4 declared_copy;
layout(location = 4) invariant out vec4 declared_loop;
void main() {
    vec4 sum = at;
    for (int i = 0; i < count; i++) { sum = sum * by + at; }
    looped = sum;
    copied = at;
    vec4 pick = at;
    if (count > 3) { pick = at * by; for (int j = 0; j < count; j++) { pick = pick + by; } }
    chosen = pick;
    declared_copy = by;
    vec4 product = by;
    for (int k = 0; k < count; k++) { product = product * at; }
    declared_loop = product;
    gl_Position = at * by;
}
";

/// The fragment program reading them.
const INVARIANCE_FRAGMENT_SOURCE: &str = "#version 450
layout(location = 0) in vec4 looped;
layout(location = 1) in vec4 copied;
layout(location = 2) in vec4 chosen;
layout(location = 3) in vec4 declared_copy;
layout(location = 4) in vec4 declared_loop;
layout(location = 0) out vec4 colour;
void main() {
    colour = looped + copied + chosen + declared_copy + declared_loop;
}
";

/// An output is invariant exactly when the program declares it so (flat.h's `invariant`), whatever its value is made
/// from: of `INVARIANCE_VERTEX_SOURCE`'s outputs, at locations 0 to 4, only the two declared (3 and 4); the position,
/// not declared, not.
pub fn invariance_right<M: MesaCompiler>(compiler: M) {
    let compiler = &compiler;
    let program = compiled(compiler, [Some(INVARIANCE_VERTEX_SOURCE), Some(INVARIANCE_FRAGMENT_SOURCE), None, None, None, None]);
    let vertex = flat_of!(compiler, program, vertex, received_vertex_prepare, prepared_vertex_variant, 0);
    let mut outputs: Vec<(u32, u32)> = vertex.vars.iter().filter(|var| var.mode == constants::VAR_OUTPUT && var.builtin == constants::BUILTIN_NONE).map(|var| (var.location, var.invariant)).collect();
    outputs.sort_unstable();
    assert_eq!(outputs, [(0, 0), (1, 0), (2, 0), (3, 1), (4, 1)], "the vertex outputs' (location, invariant): {}", declared(&vertex));
    assert_eq!(position_invariant(&vertex), Some(0), "a position not declared invariant: {}", declared(&vertex));
}

/// A vertex program streaming to two buffers (GLSL 4.50 §4.4.2.1): a float at component 1 of location 2 at byte 4 of
/// buffer 0, a vec4 of location 4 at byte 16 of buffer 0, and a vec2 of location 3 at byte 8 of buffer 1.
const STREAMING_VERTEX_SOURCE: &str = "#version 450
layout(location = 0) in vec4 at;
layout(location = 2, component = 1, xfb_buffer = 0, xfb_offset = 4) out float first;
layout(location = 3, xfb_buffer = 1, xfb_offset = 8) out vec2 second;
layout(location = 4, xfb_buffer = 0, xfb_offset = 16) out vec4 third;
void main() {
    first = at.x;
    second = at.yz;
    third = at;
    gl_Position = at;
}
";

/// A vertex program streaming 64 components to buffer 0 from byte 0, and in `EXTRA` one more after them.
const STREAMING_MANY_SOURCE: &str = "#version 450
layout(location = 0) in vec4 at;
layout(location = 0, xfb_buffer = 0, xfb_offset = 0) out vec4 many[16];
EXTRA
void main() {
    for (int i = 0; i < 16; i++)
        many[i] = at * float(i);
    MORE
    gl_Position = at;
}
";

/// A fragment program writing both sources of dual-source blending to draw buffer 0 (GLSL 4.50 §4.4.2: `index`), and,
/// in `SECOND` and `THIRD`, a second source to draw buffer 1 too.
const BLENDING_FRAGMENT_SOURCE: &str = "#version 450
layout(location = 0, index = 0) out vec4 first;
layout(location = 0, index = 1) out vec4 second;
SECOND
void main() {
    first = vec4(0.25);
    second = vec4(0.5);
    THIRD
}
";

/// The GLSL front's limits of streaming and blending (each streaming program alone, its outputs read by no stage), OpenGL 4.6's minimums (table 23.71) as a program sees them: a
/// buffer holds MAX_TRANSFORM_FEEDBACK_INTERLEAVED_COMPONENTS (64) components and a program streaming one more is
/// refused; dual-source blending has MAX_DUAL_SOURCE_DRAW_BUFFERS (1) draw buffer: a second source of draw buffer 0
/// reaches the flat form as blend source 1, one of draw buffer 1 is refused. And what the preparation reads of a
/// streaming program (bridge.h's `struct wc_stream_output`): each output streamed, its buffer, byte offset, generic
/// location, first component and components, none of them the position (Mesa's GLSL front takes no xfb_offset of
/// gl_PerVertex's members); each buffer's bytes a vertex.
pub fn stream_and_blend_limits_right<M: MesaCompiler>(compiler: M) {
    let compiler = &compiler;
    let program = compiled(compiler, [Some(STREAMING_VERTEX_SOURCE), None, None, None, None, None]);
    let form = compiler.received_vertex_prepare(program.vertex.expect("a vertex stage"));
    let mut streamed: Vec<(u32, u32, u32, u8, u8)> = form.streamed.iter().map(|output| (output.buffer, output.offset, output.location, output.first_component, output.components)).collect();
    streamed.sort_unstable();
    assert_eq!(streamed, [(0, 4, 2, 1, 1), (0, 16, 4, 0, 4), (1, 8, 3, 0, 2)], "the outputs streamed (buffer, offset, location, first component, components)");
    assert!(!form.streams_elsewhere && form.streamed.iter().all(|output| !output.position), "each is streamed at its location");
    assert_eq!(form.strides, [32, 16, 0, 0], "each buffer's bytes a vertex");
    let refused = |sources: [Option<&str>; crate::STAGES]| {
        let owned: Vec<Option<std::ffi::CString>> = sources.iter().map(|source| source.map(|text| std::ffi::CString::new(text).expect("no zero byte"))).collect();
        let texts: [Option<&std::ffi::CStr>; crate::STAGES] = std::array::from_fn(|at| owned[at].as_deref());
        compiler.glsl_to_nir(texts).is_err()
    };
    let most = STREAMING_MANY_SOURCE.replace("EXTRA", "").replace("MORE", "");
    assert!(!refused([Some(&most), None, None, None, None, None]), "64 components streamed to one buffer are taken");
    let more = STREAMING_MANY_SOURCE.replace("EXTRA", "layout(location = 16, xfb_buffer = 0, xfb_offset = 256) out float extra;").replace("MORE", "extra = at.x;");
    assert!(refused([Some(&more), None, None, None, None, None]), "65 components streamed to one buffer are refused");
    let blending = BLENDING_FRAGMENT_SOURCE.replace("SECOND", "").replace("THIRD", "");
    let program = compiled(compiler, [Some(PASSING_VERTEX_SOURCE), Some(&blending), None, None, None, None]);
    let fragment = flat_of!(compiler, program, fragment, received_fragment_prepare, prepared_fragment_variant, 0);
    let sources: Vec<(u32, u32)> = generic(&fragment, constants::VAR_OUTPUT, |var| (var.location, var.blend_source)).into_iter().map(|(_, source)| source).collect();
    assert_eq!(sources, [(0, 0), (0, 1)], "the outputs' (location, blend source): {}", declared(&fragment));
    let past = BLENDING_FRAGMENT_SOURCE.replace("SECOND", "layout(location = 1, index = 1) out vec4 third;").replace("THIRD", "third = vec4(0.75);");
    assert!(refused([Some(PASSING_VERTEX_SOURCE), Some(&past), None, None, None, None]), "a second source of draw buffer 1 is refused");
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
    let fragment_facts = |source: &str| {
        let program = compiled(compiler, [Some(PASSING_VERTEX_SOURCE), Some(source), None, None, None, None]);
        let form = compiler.received_fragment_prepare(program.fragment.expect("a fragment stage"));
        (form.reads_sample_positions, form.writes_sample_mask, form.fetches_target)
    };
    assert_eq!(fragment_facts(POSITIONED_FRAGMENT_SOURCE), (true, false, false), "a fragment program reading gl_SamplePosition");
    assert_eq!(fragment_facts(MASKING_FRAGMENT_SOURCE), (false, true, false), "a fragment program writing gl_SampleMask");
    assert_eq!(fragment_facts(FETCHING_FRAGMENT_SOURCE), (false, false, true), "a fragment program fetching its target");
    let program = compiled(compiler, [None, None, Some(UNITS_COMPUTE_SOURCE), None, None, None]);
    let form = compiler.received_compute_prepare(program.compute.expect("a compute stage"));
    assert_eq!((form.formatless_images, form.integer_sampled_units), (1 << 1, (1 << 1) | (1 << 2)), "the formatless image units and the integer sampled units");
    assert_eq!((form.named_layer, form.generic_end, form.geometry_vertices_out, form.control_points_out, form.makes_points, form.passes_through), (u32::MAX, 0, 0, 0, false, false), "a compute program");
    for (output, layer, named, points) in [("points", "gl_Layer = 2;", 1, true), ("line_strip", "", u32::MAX, false)] {
        let source = LAYERED_GEOMETRY_SOURCE.replace("OUTPUT", output).replace("LAYER", layer);
        let program = compiled(compiler, [Some(PASSING_VERTEX_SOURCE), Some(SHADED_FRAGMENT_SOURCE), None, Some(&source), None, None]);
        let form = compiler.received_geometry_prepare(program.geometry.expect("a geometry stage"));
        assert_eq!((form.named_layer, form.geometry_vertices_out, form.control_points_out, form.makes_points), (named, 5, 0, points), "a geometry program of {output} out, {layer:?}");
    }
    let sources: Sources<'_> = [Some(PASSING_VERTEX_SOURCE), Some(SHADED_FRAGMENT_SOURCE), None, None, Some(PATCH_CONTROL_SOURCE), Some(PATCH_EVALUATION_SOURCE)];
    let program = compiled(compiler, sources);
    let form = compiler.received_tess_control_prepare(program.tess_control.expect("a control stage"));
    assert_eq!((form.geometry_vertices_out, form.control_points_out, form.makes_points), (0, CONTROL_POINTS, false), "the control program");
    for (layout, points) in [("triangles", false), ("triangles, point_mode", true)] {
        let evaluation = PATCH_EVALUATION_SOURCE.replace("layout(triangles) in;", &format!("layout({layout}) in;"));
        let program = compiled(compiler, [Some(PASSING_VERTEX_SOURCE), Some(SHADED_FRAGMENT_SOURCE), None, None, Some(PATCH_CONTROL_SOURCE), Some(&evaluation)]);
        let form = compiler.received_tess_evaluation_prepare(program.tess_evaluation.expect("an evaluation stage"));
        assert_eq!((form.makes_points, form.passes_through, form.control_points_out), (points, false, 0), "an evaluation program of {layout}");
        assert!(form.pass_through.iter().all(Option::is_none), "no pass-through program for one using no storage");
    }
    let program = compiled(compiler, [Some(QUALIFIED_VERTEX_SOURCE), Some(QUALIFIED_FRAGMENT_SOURCE), None, None, None, None]);
    let form = compiler.received_fragment_prepare(program.fragment.expect("a fragment stage"));
    assert_eq!((form.generic_end, form.makes_points, form.passes_through), (6, false, false), "the fragment program reading locations 0 to 5");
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
    let set_three = VariantSettings { set: 3, ..settings() };
    let variant = made(compiler, compiler.prepared_compute_variant(&prepared, set_three, &[], &[]));
    let mut found: Vec<(u32, u32, u32)> = variant.bindings.iter().map(|binding| (binding.kind, binding.set, binding.stride)).collect();
    found.sort_unstable();
    assert!(found.iter().all(|(_, set, _)| *set == 0), "every binding at the program's set 0: {:?}", variant.bindings);
    let storage: Vec<u32> = found.iter().filter(|(kind, _, _)| *kind == constants::SLOT_STORAGE).map(|(_, _, stride)| *stride).collect();
    let uniform: Vec<u32> = found.iter().filter(|(kind, _, _)| *kind == constants::SLOT_UNIFORM).map(|(_, _, stride)| *stride).collect();
    assert_eq!((storage, uniform.iter().all(|stride| *stride == 0)), (vec![4], true), "the GLSL blocks' strides: {:?}", variant.bindings);
    let read = compiler.spirv_read(&in_set(KINDS_SPIRV, 2), constants::STAGE_COMPUTE, c"main", false).expect("spirv/kinds.spv read");
    let common = compiler.spirv_to_common_form(read, 0, &settings().ranges);
    // (That there are bindings is the storage line's below.)
    assert!(common.bindings.iter().all(|binding| binding.set == 2), "every binding at the set the program declares: {:?}", common.bindings);
    // (The image is of the storage kind too, at binding 1; the block at 2.)
    let storage: Vec<(u32, u32)> = common.bindings.iter().filter(|binding| binding.kind == constants::SLOT_STORAGE).map(|binding| (binding.binding, binding.stride)).collect();
    assert_eq!(storage, [(1, 0), (2, 16)], "spirv/kinds.spv's image (no stride) and storage block (its size): {:?}", common.bindings);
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
    for (sources, sized) in [([Some(SIZED_VERTEX_SOURCE), None, None, None, None, None], true), ([Some(UNSIZED_VERTEX_SOURCE), Some(after.as_str()), None, Some(AFTER_UNSIZED_GEOMETRY_SOURCE), None, None], false)] {
        let program = compiled(compiler, sources);
        let prepared = compiler.received_vertex_prepare(program.vertex.expect("a vertex stage")).shader.expect("prepared");
        let squares = compiler.prepared_vertex_points_as_squares(&prepared, 1, 8.0);
        assert_eq!(squares.sized, sized, "squares of a vertex program {}", if sized { "writing a point size" } else { "writing none, before a geometry program" });
    }
}

/// spirv/streams.geom, compiled: two outputs, location 0 on stream 0 and location 1 on stream 1.
const STREAMS_SPIRV: &[u8] = include_bytes!("spirv/streams.spv");

/// A compute program with an image of each access (GLSL 4.50 §4.10: `readonly`, `writeonly`, neither), and textures of
/// each pairing of layers and comparison sampled.
const ACCESS_COMPUTE_SOURCE: &str = "#version 450
layout(local_size_x = 1) in;
layout(r32f, binding = 0) readonly uniform image2D read_only;
layout(binding = 1) writeonly uniform image2D write_only;
layout(r32f, binding = 2) uniform image2D both;
layout(binding = 0) uniform sampler2D plane;
layout(binding = 1) uniform sampler2DShadow compared;
layout(binding = 2) uniform sampler2DArray layers;
layout(binding = 3) uniform sampler2DArrayShadow compared_layers;
void main() {
    vec4 sum = imageLoad(read_only, ivec2(0)) + imageLoad(both, ivec2(1)) + textureLod(plane, vec2(0.5), 0.0)
        + vec4(textureLod(compared, vec3(0.5, 0.5, 0.25), 0.0)) + textureLod(layers, vec3(0.5, 0.5, 1.0), 0.0)
        + vec4(textureGrad(compared_layers, vec4(0.5, 0.5, 1.0, 0.75), vec2(0.0), vec2(0.0)));
    imageStore(write_only, ivec2(2), sum);
    imageStore(both, ivec2(3), sum);
}
";

/// What the flat form says of its own layout (flat.h): the stage of each program (compute, fragment, vertex, geometry,
/// control, evaluation); every value an instruction makes or reads numbered below `values`; each texture
/// instruction's dimension, layers and comparison as the texture it samples has them, and its 32-bit result; each
/// value's 32 bits; a vector or scalar type's 32 bits, one column; a block's one field its words (a uniform block's in
/// vectors of four, 16 bytes each; a storage block's one at a time, 4 bytes each); each image variable readable unless `writeonly` and writable unless `readonly`; and a
/// geometry program's outputs on the streams it writes them to.
pub fn flat_layout_right<M: MesaCompiler>(compiler: M) {
    let compiler = &compiler;
    let program = compiled(compiler, [None, None, Some(ACCESS_COMPUTE_SOURCE), None, None, None]);
    let flat = flat_of!(compiler, program, compute, received_compute_prepare, prepared_compute_variant, 0);
    assert_eq!(flat.stage, constants::FLAT_COMPUTE, "a compute program's stage");
    let numbered = |flat: &Flat| flat.instrs.iter().all(|i| (i.def == u32::MAX || i.def < flat.values) && i.src.iter().take(usize::try_from(i.sources).unwrap_or(0)).all(|source| source.def < flat.values));
    // (That there are values is the texture instructions' below, each making one.)
    assert!(numbered(&flat), "every value numbered below {}", flat.values);
    let mut sampled: Vec<(u32, u32, u32, u32)> = flat.instrs.iter().filter(|i| i.kind == constants::FLAT_TEX).map(|i| (i.dim, i.arrayed, i.shadow, i.bits)).collect();
    sampled.sort_unstable();
    let plane = constants::DIM_2D;
    assert_eq!(sampled, [(plane, 0, 0, 32), (plane, 0, 1, 32), (plane, 1, 0, 32), (plane, 1, 1, 32)], "the texture instructions' (dimension, arrayed, shadow, bits)");
    assert!(flat.instrs.iter().filter(|i| i.kind == constants::FLAT_ALU).all(|i| i.bits == 32), "every operation's value of 32 bits");
    // (Each program's vector and scalar types but a boolean's: this one's and, below, the stage programs', which hold
    // float ones.)
    let thirty_two = |flat: &Flat| {
        for ty in flat.types.iter().filter(|ty| (ty.kind == constants::TYPE_VECTOR || ty.kind == constants::TYPE_SCALAR) && ty.scalar != constants::SCALAR_BOOL) {
            assert_eq!((ty.bits, ty.columns), (32, 1), "a 32-bit vector or scalar's bits and columns: {ty:?}");
        }
    };
    thirty_two(&flat);
    // Each image by its binding: `read_only` at 0, `write_only` at 1, `both` at 2.
    let mut images: Vec<(u32, u32, u32)> = flat.vars.iter().filter(|var| type_of(&flat, var).kind == constants::TYPE_IMAGE).map(|var| (var.binding, var.readable, var.writable)).collect();
    images.sort_unstable();
    assert_eq!(images, [(0, 1, 0), (1, 0, 1), (2, 1, 1)], "the images' (binding, readable, writable)");
    // A block: a struct of one field at offset 0, its words: a uniform block's read as vectors of four 32-bit words, 16
    // bytes each (bridge.c's WC_UNIFORM_VECTOR_WORDS, the step of a uniform array), a storage block's one word at a
    // time, 4 bytes each.
    let program = compiled(compiler, [None, None, Some(BLOCKS_COMPUTE_SOURCE), None, None, None]);
    let flat = flat_of!(compiler, program, compute, received_compute_prepare, prepared_compute_variant, 0);
    let mut blocks: Vec<(u32, (i32, u32, u32, u32, u32, u32, u32))> = flat
        .vars
        .iter()
        .filter(|var| type_of(&flat, var).kind == constants::TYPE_STRUCT)
        .map(|var| {
            let block = type_of(&flat, var);
            let field = flat.fields.get(usize::try_from(block.element).unwrap_or(usize::MAX)).expect("the block's field");
            let words = flat.types.get(usize::try_from(field.type_).unwrap_or(usize::MAX)).expect("the field's type");
            let word = flat.types.get(usize::try_from(words.element).unwrap_or(usize::MAX)).expect("a word's type");
            (var.mode, (field.offset, words.kind, words.stride, word.kind, word.scalar, word.bits, word.components.max(1)))
        })
        .collect();
    blocks.sort_unstable();
    let (array, scalar, vector, unsigned) = (constants::TYPE_ARRAY, constants::TYPE_SCALAR, constants::TYPE_VECTOR, constants::SCALAR_UINT);
    assert_eq!(
        blocks,
        // (Two uniform blocks: Gallium's default block 0, which every program has, and the program's.)
        [(constants::VAR_UNIFORM_BUFFER, (0, array, 16, vector, unsigned, 32, 4)), (constants::VAR_UNIFORM_BUFFER, (0, array, 16, vector, unsigned, 32, 4)), (constants::VAR_STORAGE_BUFFER, (0, array, 4, scalar, unsigned, 32, 1))],
        "the blocks' (mode, (field offset, kind, stride, word's kind, scalar, bits, components)): {}",
        declared(&flat)
    );
    // Each stage's own.
    let program = compiled(compiler, [Some(QUALIFIED_VERTEX_SOURCE), Some(QUALIFIED_FRAGMENT_SOURCE), None, None, None, None]);
    let vertex = flat_of!(compiler, program, vertex, received_vertex_prepare, prepared_vertex_variant, 0);
    let program = compiled(compiler, [Some(QUALIFIED_VERTEX_SOURCE), Some(QUALIFIED_FRAGMENT_SOURCE), None, None, None, None]);
    let fragment = flat_of!(compiler, program, fragment, received_fragment_prepare, prepared_fragment_variant, 0);
    let sources: Sources<'_> = [Some(PASSING_VERTEX_SOURCE), Some(SHADED_FRAGMENT_SOURCE), None, None, Some(PATCH_CONTROL_SOURCE), Some(PATCH_EVALUATION_SOURCE)];
    let program = compiled(compiler, sources);
    let control = flat_of!(compiler, program, tess_control, received_tess_control_prepare, prepared_tess_control_variant, DRAWN_PATCH);
    let program = compiled(compiler, sources);
    let evaluation = flat_of!(compiler, program, tess_evaluation, received_tess_evaluation_prepare, prepared_tess_evaluation_variant, CONTROL_POINTS);
    let words: Vec<u32> = STREAMS_SPIRV.as_chunks::<4>().0.iter().map(|word| u32::from_le_bytes(*word)).collect();
    let read = compiler.spirv_read(&words, constants::STAGE_GEOMETRY, c"main", false).expect("spirv/streams.spv read");
    let geometry = compiler.spirv_to_common_form(read, 0, &settings().ranges).shader.and_then(|shader| compiler.spirv_common_flatten(shader)).expect("spirv/streams.spv flattened");
    let stages: Vec<u32> = [&vertex, &fragment, &geometry, &control, &evaluation].iter().map(|flat| flat.stage).collect();
    assert_eq!(stages, [constants::FLAT_VERTEX, constants::FLAT_FRAGMENT, constants::FLAT_GEOMETRY, constants::FLAT_TESS_CONTROL, constants::FLAT_TESS_EVALUATION], "each program's stage");
    assert!([&vertex, &fragment, &geometry, &control, &evaluation].iter().all(|flat| numbered(flat)), "every value numbered below the program's values");
    for flat in [&vertex, &fragment, &geometry, &control, &evaluation] {
        thirty_two(flat);
    }
    let mut streams: Vec<(u32, u32)> = geometry.vars.iter().filter(|var| var.mode == constants::VAR_OUTPUT && var.builtin == constants::BUILTIN_NONE).map(|var| (var.location, var.stream)).collect();
    streams.sort_unstable();
    assert_eq!(streams, [(0, 0), (1, 1)], "spirv/streams.spv's outputs' (location, stream): {}", declared(&geometry));
}

/// The helpers that read the flat form out and judge it, and the SPIR-V changer, each for fixed inputs worked by hand.
#[cfg(test)]
mod helpers_tests {
    use super::{assert_stage_values_plain, generic, in_set, named, position_invariant, shape};
    use crate::reference::build::{flat, ty, var};
    use wcontainers_mesa_compiler::{GlslName, constants};

    /// A program of a float vec3, a uint scalar, and an array of float vec2s; an output of each, a built-in output of the
    /// vec3, and an input of the scalar.
    fn program() -> wcontainers_mesa_compiler::Flat {
        let (float, uint) = (constants::SCALAR_FLOAT, constants::SCALAR_UINT);
        let types = vec![ty(constants::TYPE_VECTOR, float, 3, 0, 0, 0), ty(constants::TYPE_SCALAR, uint, 0, 0, 0, 0), ty(constants::TYPE_VECTOR, float, 2, 0, 0, 0), ty(constants::TYPE_ARRAY, 0, 0, 2, 3, 0)];
        let vars = vec![
            var(constants::VAR_OUTPUT, 3, constants::BUILTIN_NONE, 4, 0, 0),
            var(constants::VAR_OUTPUT, 0, constants::BUILTIN_NONE, 2, 0, 0),
            var(constants::VAR_OUTPUT, 1, constants::BUILTIN_NONE, 1, 0, 0),
            var(constants::VAR_OUTPUT, 0, constants::BUILTIN_POSITION, 0, 0, 0),
            var(constants::VAR_INPUT, 1, constants::BUILTIN_NONE, 0, 0, 0),
        ];
        flat(types, vars, Vec::new())
    }

    /// A value's shape: its scalar and components (a scalar's 1), and an array's its element's, marked an array.
    #[test]
    fn a_values_shape() {
        let program = program();
        let shapes: Vec<(u32, u32, bool)> = program.vars.iter().map(|var| shape(&program, var)).collect();
        let (float, uint) = (constants::SCALAR_FLOAT, constants::SCALAR_UINT);
        assert_eq!(shapes, [(float, 2, true), (float, 3, false), (uint, 1, false), (float, 3, false), (uint, 1, false)]);
    }

    /// The generic values of a mode (no built-in, no other mode), each its shape and what is picked, in order.
    #[test]
    fn the_generic_values_of_a_mode() {
        let program = program();
        let (float, uint) = (constants::SCALAR_FLOAT, constants::SCALAR_UINT);
        assert_eq!(generic(&program, constants::VAR_OUTPUT, |var| var.location), [((float, 2, true), 4), ((float, 3, false), 2), ((uint, 1, false), 1)]);
        assert_eq!(generic(&program, constants::VAR_INPUT, |var| var.location), [((uint, 1, false), 0)]);
    }

    /// Plain stage values hold; one not writable, one of a format, one initialised do not; a value of another mode is
    /// not judged.
    #[test]
    fn stage_values_are_judged_plain() {
        let judged = |change: fn(&mut wcontainers_mesa_compiler::FlatVar), mode: u32| {
            let mut program = program();
            program.vars[0].mode = mode;
            change(&mut program.vars[0]);
            std::panic::catch_unwind(move || assert_stage_values_plain(&program, "m")).is_ok()
        };
        assert!(judged(|_| {}, constants::VAR_OUTPUT));
        assert!(!judged(|var| var.writable = 0, constants::VAR_OUTPUT));
        assert!(!judged(|var| var.readable = 0, constants::VAR_INPUT));
        assert!(!judged(|var| var.format = constants::FORMAT_NONE + 1, constants::VAR_OUTPUT));
        assert!(!judged(|var| var.initialised = 0, constants::VAR_OUTPUT));
        assert!(judged(|var| var.writable = 0, constants::VAR_UNIFORM_BUFFER));
    }

    /// The position output's invariant; none without a position output (a position input is not one).
    #[test]
    fn the_positions_invariant() {
        let mut program = program();
        program.vars[3].invariant = 1;
        assert_eq!(position_invariant(&program), Some(1));
        program.vars[3].mode = constants::VAR_INPUT;
        assert_eq!(position_invariant(&program), None);
    }

    /// A name as the tests state it, each field in its place; a name or type of none is empty or none.
    #[test]
    fn a_name_as_stated() {
        let name = GlslName { kind: 1, name: Some(b"pair".to_vec()), type_: Some(b"vec4[2]".to_vec()), interpolation: 2, at: 4, count: 2, element: 3 };
        assert_eq!(named(&name), (1, "pair".to_string(), Some("vec4[2]".to_string()), 2, 4, 2, 3));
        let bare = GlslName { kind: 0, name: None, type_: None, interpolation: 0, at: 0, count: 0, element: 0 };
        assert_eq!(named(&bare), (0, String::new(), None, 0, 0, 0, 0));
    }

    /// Every DescriptorSet decoration made the set (OpDecorate %id DescriptorSet n: four words, its last the set), and
    /// nothing else: another instruction holding 34, and a Binding decoration, as they were; the header's five words
    /// skipped, and each instruction by its word count.
    #[test]
    fn descriptor_sets_are_moved() {
        let decorate = (4 << 16) | 71;
        let words: [u32; 15] = [0x0723_0203, 0x0001_0000, 0, 9, 0, (2 << 16) | 17, 34, decorate, 5, 34, 0, decorate, 5, 33, 1];
        let bytes: Vec<u8> = words.iter().flat_map(|word| word.to_le_bytes()).collect();
        let mut expected = words.to_vec();
        expected[10] = 6;
        assert_eq!(in_set(&bytes, 6), expected);
    }
}
