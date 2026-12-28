//! The tests every implementation of wcontainers-mesa-compiler runs, written against the trait alone. The trait's
//! shaders are typed by their place in the bridge's chain and the OpenGL driver's by their stage, so a caller can write
//! only the orders the bridge's callers take, on the stages they take them on (the doctests below show the others do
//! not compile); the tests walk every one of those orders: programs
//! compiled from GLSL and SPIR-V and read back in every form the trait gives; a hostile caller taking every walk from
//! every program with edge arguments at every step (values past every enumeration, empty and long lists, units past
//! every limit); and a seeded fuzzer of the same, from SPIR-V whose words were changed and GLSL whose numbers were.
//!
//! The orders that do not compile:
//!
//! ```compile_fail,E0308
//! // The flat form of a program not in the common form.
//! fn order<M: wcontainers_mesa_compiler::MesaCompiler>(compiler: &M, read: M::SpirvShader) {
//!     let _ = compiler.spirv_common_flatten(read);
//! }
//! ```
//!
//! ```compile_fail,E0382
//! // The flat form twice of one program (it is taken by the first).
//! fn order<M: wcontainers_mesa_compiler::MesaCompiler>(compiler: &M, common: M::SpirvCommon) {
//!     let _ = compiler.spirv_common_flatten(common);
//!     let _ = compiler.spirv_common_flatten(common);
//! }
//! ```
//!
//! ```compile_fail,E0308
//! // The SPIR-V route's flat form of the OpenGL driver's variant.
//! fn order<M: wcontainers_mesa_compiler::MesaCompiler>(compiler: &M, variant: M::Variant) {
//!     let _ = compiler.spirv_common_flatten(variant);
//! }
//! ```
//!
//! ```compile_fail,E0308
//! // The driver's steps at a creation on a program read from SPIR-V.
//! fn order<M: wcontainers_mesa_compiler::MesaCompiler>(compiler: &M, read: M::SpirvShader) {
//!     let _ = compiler.received_vertex_prepare(read);
//! }
//! ```
//!
//! ```compile_fail,E0308
//! // A draw's variant of a stage the driver's creation steps have not taken.
//! fn order<M: wcontainers_mesa_compiler::MesaCompiler>(compiler: &M, received: &M::ReceivedVertex, settings: wcontainers_mesa_compiler::VariantSettings) {
//!     let _ = compiler.prepared_vertex_variant(received, settings, &[], &[]);
//! }
//! ```
//!
//! ```compile_fail,E0308
//! // Points as squares from a program the driver's steps made (a pass-through or a square).
//! fn order<M: wcontainers_mesa_compiler::MesaCompiler>(compiler: &M, made: &M::Made) {
//!     let _ = compiler.prepared_vertex_points_as_squares(made, 0, 1.0);
//! }
//! ```
//!
//! ```compile_fail,E0308
//! // A geometry stage taken through the creation steps of a vertex stage.
//! fn order<M: wcontainers_mesa_compiler::MesaCompiler>(compiler: &M, received: M::ReceivedGeometry) {
//!     let _ = compiler.received_vertex_prepare(received);
//! }
//! ```
//!
//! ```compile_fail,E0308
//! // A fragment program's points drawn as squares (only a vertex or evaluation program draws them so).
//! fn order<M: wcontainers_mesa_compiler::MesaCompiler>(compiler: &M, prepared: &M::PreparedFragment) {
//!     let _ = compiler.prepared_vertex_points_as_squares(prepared, 0, 1.0);
//! }
//! ```
//!
//! ```compile_fail,E0308
//! // A vertex program rewritten as a geometry program drawing squares.
//! fn order<M: wcontainers_mesa_compiler::MesaCompiler>(compiler: &M, prepared: &M::PreparedVertex) {
//!     let _ = compiler.prepared_geometry_points_as_squares(prepared, 0, 1.0, 0);
//! }
//! ```
//!
//! ```compile_fail,E0308
//! // A draw's variant of a tessellation control stage through the vertex stage's method.
//! fn order<M: wcontainers_mesa_compiler::MesaCompiler>(compiler: &M, prepared: &M::PreparedTessControl, settings: wcontainers_mesa_compiler::VariantSettings) {
//!     let _ = compiler.prepared_vertex_variant(prepared, settings, &[], &[]);
//! }
//! ```
//!
//! The orders the callers take compile:
//!
//! ```
//! fn candidate_b<M: wcontainers_mesa_compiler::MesaCompiler>(compiler: &M, words: &[u32], ranges: &[wcontainers_mesa_compiler::SlotRange; 4]) -> Option<wcontainers_mesa_compiler::Flat> {
//!     let read = compiler.spirv_read(words, 0, c"main", false)?;
//!     let _key = compiler.spirv_shader_key(&read)?;
//!     let common = compiler.spirv_to_common_form(read, 0, ranges).shader?;
//!     compiler.spirv_common_flatten(common)
//! }
//! fn draw<M: wcontainers_mesa_compiler::MesaCompiler>(compiler: &M, received: M::ReceivedVertex, settings: wcontainers_mesa_compiler::VariantSettings) -> Option<wcontainers_mesa_compiler::Flat> {
//!     let prepared = compiler.received_vertex_prepare(received).shader?;
//!     let _squares = compiler.prepared_vertex_points_as_squares(&prepared, 0, 64.0);
//!     let variant = compiler.prepared_vertex_variant(&prepared, settings, &[], &[]).shader?;
//!     compiler.variant_flatten(variant, 0)
//! }
//! ```

use std::ffi::{CStr, CString};

pub mod lies;
mod own_process;
mod read_out;
mod reference;
mod right;

pub use read_out::{binding_strides_right, flat_layout_right, invariance_right, names_right, prepared_facts_right, squares_sized_right, stage_values_right, stream_and_blend_limits_right};
pub use right::{bindings_right, declarations_right, declared_kinds_right, program_facts_right, samplers_right, squares_right, transforms_right};

use wcontainers_mesa_compiler::{MesaCompiler, NearestSampler, PositionTransform, PreparedForm, SlotRange, Squares, TextureSwizzle, VariantForm, VariantSettings, constants};

/// The bridge's stages (enum wc_stage).
const VERTEX: u32 = constants::STAGE_VERTEX;
const FRAGMENT: u32 = constants::STAGE_FRAGMENT;
const COMPUTE: u32 = constants::STAGE_COMPUTE;
const GEOMETRY: u32 = constants::STAGE_GEOMETRY;
const TESS_CONTROL: u32 = constants::STAGE_TESS_CONTROL;
const TESS_EVALUATION: u32 = constants::STAGE_TESS_EVALUATION;
/// The stages a GLSL program has a source for, by enum wc_stage.
const STAGES: usize = constants::STAGES as usize;
/// A program's sources by stage (none where it has no such stage).
type Sources<'a> = [Option<&'a str>; STAGES];
/// The entry point every program here names.
const MAIN: &CStr = c"main";

/// A vertex program with a uniform block, a point size, two inputs and an output.
const VERTEX_SOURCE: &str = "#version 450
layout(location = 0) in vec4 at;
layout(location = 1) in vec2 coordinate;
layout(location = 0) out vec2 passed;
layout(std140, binding = 0) uniform Block { mat4 transform; float size; };
void main() {
    gl_Position = transform * at;
    gl_PointSize = size;
    passed = coordinate;
}
";

/// A fragment program sampling a float, an integer, a 1D and a cube texture, reading sample positions,
/// interpolating at an offset and writing the sample mask.
const FRAGMENT_SOURCE: &str = "#version 450
layout(location = 0) in vec2 passed;
layout(location = 0) out vec4 colour;
layout(binding = 0) uniform sampler2D picture;
layout(binding = 1) uniform isampler2D counts;
layout(binding = 2) uniform sampler1D line;
layout(binding = 3) uniform samplerCube sky;
void main() {
    vec2 moved = interpolateAtOffset(passed, vec2(0.25));
    ivec4 count = texture(counts, passed);
    colour = texture(picture, moved) + vec4(count) + texture(line, passed.x) + texture(sky, vec3(passed, 1.0));
    colour.x += gl_SamplePosition.x;
    gl_SampleMask[0] = 1;
}
";

/// A compute program writing a storage block and an image.
const COMPUTE_SOURCE: &str = "#version 450
layout(local_size_x = 4) in;
layout(std430, binding = 0) buffer Results { uint values[]; };
layout(binding = 0, rgba8) uniform writeonly image2D written;
void main() {
    values[gl_LocalInvocationID.x] = gl_LocalInvocationID.x;
    imageStore(written, ivec2(gl_LocalInvocationID.xy), vec4(1.0));
}
";

/// An older program: the vertex built-ins and gl_FragColor (written to every draw buffer).
const OLD_VERTEX_SOURCE: &str = "#version 110
void main() { gl_Position = gl_Vertex; gl_PointSize = 4.0; }
";
const OLD_FRAGMENT_SOURCE: &str = "#version 110
void main() { gl_FragColor = vec4(1.0, 0.0, 0.0, 1.0); }
";

/// A vertex program writing a storage block (drawn before pass-through geometry programs) and a point size.
const STORING_VERTEX_SOURCE: &str = "#version 450
layout(std430, binding = 0) buffer Seen { uint seen[]; };
layout(location = 0) in vec4 at;
layout(location = 0) out vec4 passed;
void main() {
    seen[gl_VertexID] = 1u;
    gl_Position = at;
    gl_PointSize = 3.0;
    passed = at;
}
";

/// A fragment program sampling and gathering integer cube maps and an integer array.
const INTEGER_FRAGMENT_SOURCE: &str = "#version 450
layout(binding = 0) uniform isamplerCube cube;
layout(binding = 1) uniform isampler2DArray layers;
layout(binding = 2) uniform usamplerCubeArray cubes;
layout(location = 0) in vec3 at;
layout(location = 0) out ivec4 colour;
void main() {
    colour = texture(cube, at) + textureGather(cube, at) + texture(layers, at) + ivec4(texture(cubes, vec4(at, 1.0)));
}
";

/// A vertex program feeding the integer program's input.
const INTEGER_VERTEX_SOURCE: &str = "#version 450
layout(location = 0) in vec4 position;
layout(location = 0) out vec3 at;
void main() {
    gl_Position = position;
    at = position.xyz;
}
";

/// A vertex program drawing points of its own size, before a geometry or tessellation stage.
const POINT_VERTEX_SOURCE: &str = "#version 450
layout(location = 0) in vec4 at;
layout(location = 0) out vec4 passed;
void main() {
    gl_Position = at;
    gl_PointSize = at.w;
    passed = at;
}
";

/// A geometry program taking and making points, each with its point size and a layer it names.
const POINT_GEOMETRY_SOURCE: &str = "#version 450
layout(points) in;
layout(points, max_vertices = 2) out;
layout(location = 0) in vec4 passed[];
layout(location = 0) out vec4 shaded;
void main() {
    for (int copy = 0; copy < 2; copy++) {
        gl_Position = gl_in[0].gl_Position + vec4(float(copy));
        gl_PointSize = gl_in[0].gl_PointSize;
        gl_Layer = copy;
        shaded = passed[0];
        EmitVertex();
    }
}
";

/// A tessellation control program of three control points, passing each on.
const CONTROL_SOURCE: &str = "#version 450
layout(vertices = 3) out;
layout(location = 0) in vec4 passed[];
layout(location = 0) out vec4 handed[];
void main() {
    handed[gl_InvocationID] = passed[gl_InvocationID];
    gl_out[gl_InvocationID].gl_Position = gl_in[gl_InvocationID].gl_Position;
    gl_TessLevelOuter[0] = 2.0;
    gl_TessLevelOuter[1] = 2.0;
    gl_TessLevelOuter[2] = 2.0;
    gl_TessLevelInner[0] = 2.0;
}
";

/// A tessellation evaluation program making triangles from the control program's patch, with a point size.
const EVALUATION_SOURCE: &str = "#version 450
layout(triangles, equal_spacing, ccw) in;
layout(location = 0) in vec4 handed[];
layout(location = 0) out vec4 shaded;
void main() {
    gl_Position = gl_TessCoord.x * gl_in[0].gl_Position + gl_TessCoord.y * gl_in[1].gl_Position + gl_TessCoord.z * gl_in[2].gl_Position;
    gl_PointSize = 4.0;
    shaded = handed[0];
}
";

/// A fragment program after the geometry or evaluation program, reading the layer.
const SHADED_FRAGMENT_SOURCE: &str = "#version 450
layout(location = 0) in vec4 shaded;
layout(location = 0) out vec4 colour;
void main() {
    colour = shaded + vec4(float(gl_Layer));
}
";

/// The control points of the tessellation control program's patch, its evaluation program's input.
const CONTROL_POINTS: u32 = 3;
/// Another count of control points, for the flat form's `points_in` told apart.
const OTHER_CONTROL_POINTS: u32 = 4;

/// A source the compiler refuses.
const BROKEN_SOURCE: &CStr = c"#version 450
void main() { this is not GLSL }
";

/// The GLSL programs the walks start from, by enum wc_stage.
const PROGRAMS: [Sources<'static>; 7] = [
    [Some(VERTEX_SOURCE), Some(FRAGMENT_SOURCE), None, None, None, None],
    [None, None, Some(COMPUTE_SOURCE), None, None, None],
    [Some(OLD_VERTEX_SOURCE), Some(OLD_FRAGMENT_SOURCE), None, None, None, None],
    [Some(STORING_VERTEX_SOURCE), Some(OLD_FRAGMENT_SOURCE), None, None, None, None],
    [Some(INTEGER_VERTEX_SOURCE), Some(INTEGER_FRAGMENT_SOURCE), None, None, None, None],
    [Some(POINT_VERTEX_SOURCE), Some(SHADED_FRAGMENT_SOURCE), None, Some(POINT_GEOMETRY_SOURCE), None, None],
    [Some(POINT_VERTEX_SOURCE), Some(SHADED_FRAGMENT_SOURCE), None, None, Some(CONTROL_SOURCE), Some(EVALUATION_SOURCE)],
];

/// The three programs above as SPIR-V for Vulkan, written by glslang 16.4.0 (`glslangValidator -V --target-env
/// vulkan1.1`, the files beside each in spirv/).
const VERTEX_SPIRV: &[u8] = include_bytes!("spirv/vertex.spv");
const FRAGMENT_SPIRV: &[u8] = include_bytes!("spirv/fragment.spv");
const COMPUTE_SPIRV: &[u8] = include_bytes!("spirv/compute.spv");

/// A SPIR-V file's words (little-endian, as glslang writes them).
fn words(bytes: &[u8]) -> Vec<u32> {
    bytes.as_chunks::<4>().0.iter().map(|word| u32::from_le_bytes(*word)).collect()
}

/// The modules by stage.
fn modules() -> [(u32, Vec<u32>); 3] {
    [(VERTEX, words(VERTEX_SPIRV)), (FRAGMENT, words(FRAGMENT_SPIRV)), (COMPUTE, words(COMPUTE_SPIRV))]
}

/// The numbers the calls pick from.
const NUMBERS: [u32; 9] = [0, 1, 2, 4, 31, 32, 64, 1000, u32::MAX];
const SAMPLES: [u32; 8] = [0, 1, 2, 3, 4, 8, 16, u32::MAX];
const FLOATS: [f32; 7] = [0.0, 1.0, 64.0, -1.0, f32::MAX, f32::INFINITY, f32::NAN];
const BYTES: [u8; 7] = [0, 1, 3, 5, 6, 200, u8::MAX];
const LENGTHS: [usize; 5] = [0, 1, 4, 33, 300];
/// Ranges the common form takes every program here into, and the bridge's own refusals past them.
const SLOTS: [u32; 5] = [64, 16, 1, 0, u32::MAX];
/// A yes or a no.
const YES_OR_NO: [bool; 2] = [true, false];
/// The bits changed in a SPIR-V module: one to four.
const FLIPS: [usize; 4] = [1, 2, 3, 4];
/// The digits changed in a GLSL program: one to three.
const DIGIT_CHANGES: [usize; 3] = [1, 2, 3];
/// The digits a changed one becomes.
const DIGITS: [char; 10] = ['0', '1', '2', '3', '4', '5', '6', '7', '8', '9'];
/// Whether a common form is dropped before its flat form: one time in three.
const COMMON_FORM_DROPPED: [bool; 3] = [true, false, false];
/// Whether a variant made is flattened: three times in four.
const VARIANT_FLATTENED: [bool; 4] = [false, true, true, true];
/// The draws of a made program: one or two.
const MADE_DRAWS: [usize; 2] = [1, 2];
/// The draws of a prepared stage: one to three.
const STAGE_DRAWS: [usize; 3] = [1, 2, 3];

/// Every choice the walks make among fixed answers, by name, with its count of distinct values (of NUMBERS, FLOATS and
/// the other lists above, of the stages, the modules or the programs, or of the walks' kinds): a choice made among
/// another count of values is refused (`Picks::of`), and a fuzz run must give each every value (`Picks::unreached`),
/// so that a walk whose picks stopped varying, or a list whose values were made alike, is told.
const CHOICES: [(&str, usize); 47] = [
    ("alpha to one", 2),
    ("shader key", 2),
    ("common form unit", 9),
    ("common form dropped", 2),
    ("variant flattened", 2),
    ("flatten unit", 9),
    ("made draws", 2),
    ("squares at", 9),
    ("squares largest", 7),
    ("squares block", 9),
    ("stage draws", 3),
    ("squares drawn", 2),
    ("words changed", 4),
    ("changed bit", 32),
    ("digits changed", 3),
    ("changed stage", 6),
    ("changed digit", 10),
    ("walk", 4),
    ("module", 3),
    ("program", 7),
    ("transform none", 2),
    ("flip y", 2),
    ("half z", 2),
    ("reverse z", 2),
    ("fixed point size", 2),
    ("range first", 9),
    ("range first zero", 2),
    ("range slots", 5),
    ("key transform same", 2),
    ("fetch unit", 9),
    ("fetch multisampled", 2),
    ("single sampled", 2),
    ("samples", 8),
    ("set", 9),
    ("swizzles none", 2),
    ("swizzles length", 5),
    ("swizzle unit", 9),
    ("swizzle byte", 7),
    ("samplers none", 2),
    ("samplers length", 5),
    ("sampler unit", 9),
    ("sampler wrap", 7),
    ("sampler mipmapped", 2),
    ("sampler min lod", 7),
    ("sampler max lod", 7),
    ("sampler border", 9),
    ("spirv module", 3),
];

/// Numbers in a sequence of SplitMix64 (Vigna's splitmix64.c) from a seed.
struct SplitMix64(u64);

impl Iterator for SplitMix64 {
    type Item = u64;

    fn next(&mut self) -> Option<u64> {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        Some(z ^ (z >> 31))
    }
}

/// Arguments picked from a sequence of numbers: each pick among `count` answers takes the next number, the answer its
/// remainder by `count`. Every choice among fixed answers is made by name (CHOICES), and the values it gave are kept.
struct Picks {
    numbers: Box<dyn Iterator<Item = u64>>,
    /// Each choice made, with the values it gave (as `Debug` writes them).
    given: std::collections::BTreeMap<&'static str, std::collections::BTreeSet<String>>,
}

impl Picks {
    /// Picks from the SplitMix64 sequence of `seed`.
    fn new(seed: u64) -> Picks {
        Picks::from_numbers(SplitMix64(seed))
    }

    /// Picks from `numbers`; a pick past their end panics.
    fn from_numbers(numbers: impl Iterator<Item = u64> + 'static) -> Picks {
        Picks { numbers: Box::new(numbers), given: std::collections::BTreeMap::new() }
    }

    /// The choice `name` of CHOICES among the places below `count`.
    fn choose(&mut self, name: &'static str, count: usize) -> usize {
        let places: Vec<usize> = (0..count).collect();
        self.of(name, &places)
    }

    /// The choices of CHOICES not given every value, each with how many it was given.
    fn unreached(&self) -> Vec<String> {
        CHOICES
            .iter()
            .filter_map(|(name, count)| match self.given.get(name) {
                Some(given) if given.len() == *count => None,
                Some(given) => Some(format!("{name}: {} of {count} values", given.len())),
                None => Some(format!("{name}: never chosen")),
            })
            .collect()
    }

    /// The next number of the sequence.
    fn next(&mut self) -> u64 {
        self.numbers.next().expect("a number for every pick")
    }

    /// One below `count` (which is not zero): the next number's remainder by it.
    fn below(&mut self, count: usize) -> usize {
        let count = u64::try_from(count).expect("a count of 64 bits");
        usize::try_from(self.next() % count).expect("a remainder below a count of usize")
    }

    /// The choice `name` of CHOICES among `values`, whose count of distinct values CHOICES gives: the value at the
    /// place the next number picks, kept as given.
    fn of<T: Copy + std::fmt::Debug>(&mut self, name: &'static str, values: &[T]) -> T {
        let distinct: std::collections::BTreeSet<String> = values.iter().map(|value| format!("{value:?}")).collect();
        let listed = CHOICES.iter().find(|(listed, _)| *listed == name).map(|(_, listed)| *listed);
        assert_eq!(listed, Some(distinct.len()), "the choice {name} among {} values, against CHOICES", distinct.len());
        let value = values[self.below(values.len())];
        self.given.entry(name).or_default().insert(format!("{value:?}"));
        value
    }

    /// The choice `name` between yes and no.
    fn flag(&mut self, name: &'static str) -> bool {
        self.of(name, &YES_OR_NO)
    }

    fn transform(&mut self) -> PositionTransform {
        // None as often as any other, as most draws take none.
        if self.flag("transform none") {
            return PositionTransform { flip_y: false, half_z: false, reverse_z: false, fixed_point_size: false };
        }
        PositionTransform { flip_y: self.flag("flip y"), half_z: self.flag("half z"), reverse_z: self.flag("reverse z"), fixed_point_size: self.flag("fixed point size") }
    }

    fn ranges(&mut self) -> [SlotRange; 4] {
        let first = self.of("range first", &NUMBERS);
        std::array::from_fn::<_, 4, _>(|_| SlotRange { first: if self.flag("range first zero") { 0 } else { first }, slots: self.of("range slots", &SLOTS) })
    }

    fn settings(&mut self) -> VariantSettings {
        let transform = self.transform();
        VariantSettings {
            transform: transform.clone(),
            key_transform: if self.flag("key transform same") { transform } else { self.transform() },
            fetch_unit: self.of("fetch unit", &NUMBERS),
            fetch_multisampled: self.flag("fetch multisampled"),
            single_sampled: self.flag("single sampled"),
            samples: self.of("samples", &SAMPLES),
            set: self.of("set", &NUMBERS),
            ranges: self.ranges(),
        }
    }

    fn swizzles(&mut self) -> Vec<TextureSwizzle> {
        let length = if self.flag("swizzles none") { 0 } else { self.of("swizzles length", &LENGTHS) };
        (0..length).map(|_| TextureSwizzle { unit: self.of("swizzle unit", &NUMBERS), swizzle: std::array::from_fn::<_, 4, _>(|_| self.of("swizzle byte", &BYTES)) }).collect()
    }

    fn samplers(&mut self) -> Vec<NearestSampler> {
        let length = if self.flag("samplers none") { 0 } else { self.of("samplers length", &LENGTHS) };
        (0..length)
            .map(|_| NearestSampler {
                unit: self.of("sampler unit", &NUMBERS),
                wrap: std::array::from_fn::<_, 3, _>(|_| self.of("sampler wrap", &BYTES)),
                mipmapped: self.flag("sampler mipmapped"),
                min_lod: self.of("sampler min lod", &FLOATS),
                max_lod: self.of("sampler max lod", &FLOATS),
                border: std::array::from_fn::<_, 4, _>(|_| self.of("sampler border", &NUMBERS)),
            })
            .collect()
    }
}

/// The methods of the trait a walk saw make what they make (the walk then went on from it).
struct Calls(std::collections::BTreeSet<&'static str>);

impl Calls {
    fn new() -> Calls {
        Calls(std::collections::BTreeSet::new())
    }

    /// A call of `method` answered `made`: kept where it made what it makes; returns `made`.
    fn made<T>(&mut self, method: &'static str, made: Option<T>) -> Option<T> {
        if made.is_some() {
            self.0.insert(method);
        }
        made
    }
}

/// The SPIR-V route's walk (the corpus's, run.rs): a module read (alphaToOne made in a fragment program where the picks
/// say), its key, the common form, then the flat form (or nothing: the program dropped).
fn spirv_walk<M: MesaCompiler>(compiler: &M, stage: u32, words: &[u32], picks: &mut Picks, calls: &mut Calls) {
    let alpha_to_one = picks.flag("alpha to one");
    let Some(read) = calls.made("spirv_read", compiler.spirv_read(words, stage, MAIN, alpha_to_one)) else { return };
    if picks.flag("shader key") {
        let _ = calls.made("spirv_shader_key", compiler.spirv_shader_key(&read));
    }
    let form = compiler.spirv_to_common_form(read, picks.of("common form unit", &NUMBERS), &picks.ranges());
    let Some(common) = calls.made("spirv_to_common_form", form.shader) else { return };
    if picks.of("common form dropped", &COMMON_FORM_DROPPED) {
        drop(common);
        return;
    }
    let _ = calls.made("spirv_common_flatten", compiler.spirv_common_flatten(common));
}

/// A draw's walk on a prepared or made program: its variant, then the flat form (or nothing).
fn flatten_variant<M: MesaCompiler>(compiler: &M, form: wcontainers_mesa_compiler::VariantForm<M::Variant>, picks: &mut Picks, calls: &mut Calls) {
    if let Some(variant) = form.shader
        && picks.of("variant flattened", &VARIANT_FLATTENED)
    {
        let _ = calls.made("variant_flatten", compiler.variant_flatten(variant, picks.of("flatten unit", &NUMBERS)));
    }
}

/// A made program's walk: its key, its named layer, and draws of it.
fn made_walk<M: MesaCompiler>(compiler: &M, made: &M::Made, picks: &mut Picks, calls: &mut Calls) {
    let _ = calls.made("made_key", compiler.made_key(made));
    let _ = calls.made("made_named_layer_location", Some(compiler.made_named_layer_location(made)));
    for _ in 0..picks.of("made draws", &MADE_DRAWS) {
        let (settings, swizzles, samplers) = (picks.settings(), picks.swizzles(), picks.samplers());
        let form = compiler.made_variant(made, settings, &swizzles, &samplers);
        let _ = calls.made("made_variant", form.shader.as_ref());
        flatten_variant(compiler, form, picks, calls);
    }
}

/// One stage's methods (its creation steps, a draw's variant, its points drawn as squares where the stage draws them),
/// so that the walks are written once for every stage.
struct Stage<M: MesaCompiler, R, P> {
    /// The stage's number (enum wc_stage).
    number: u32,
    prepare: (&'static str, fn(&M, R) -> PreparedForm<P, M::Made>),
    variant: (&'static str, fn(&M, &P, VariantSettings, &[TextureSwizzle], &[NearestSampler]) -> VariantForm<M::Variant>),
    squares: Option<(&'static str, fn(&M, &P, &mut Picks) -> Squares<M::Made>)>,
}

fn vertex<M: MesaCompiler>() -> Stage<M, M::ReceivedVertex, M::PreparedVertex> {
    Stage {
        number: VERTEX,
        prepare: ("received_vertex_prepare", M::received_vertex_prepare),
        variant: ("prepared_vertex_variant", M::prepared_vertex_variant),
        squares: Some(("prepared_vertex_points_as_squares", |compiler, prepared, picks| compiler.prepared_vertex_points_as_squares(prepared, picks.of("squares at", &NUMBERS), picks.of("squares largest", &FLOATS)))),
    }
}

fn fragment<M: MesaCompiler>() -> Stage<M, M::ReceivedFragment, M::PreparedFragment> {
    Stage { number: FRAGMENT, prepare: ("received_fragment_prepare", M::received_fragment_prepare), variant: ("prepared_fragment_variant", M::prepared_fragment_variant), squares: None }
}

fn compute<M: MesaCompiler>() -> Stage<M, M::ReceivedCompute, M::PreparedCompute> {
    Stage { number: COMPUTE, prepare: ("received_compute_prepare", M::received_compute_prepare), variant: ("prepared_compute_variant", M::prepared_compute_variant), squares: None }
}

fn geometry<M: MesaCompiler>() -> Stage<M, M::ReceivedGeometry, M::PreparedGeometry> {
    Stage {
        number: GEOMETRY,
        prepare: ("received_geometry_prepare", M::received_geometry_prepare),
        variant: ("prepared_geometry_variant", M::prepared_geometry_variant),
        squares: Some(("prepared_geometry_points_as_squares", |compiler, prepared, picks| {
            compiler.prepared_geometry_points_as_squares(prepared, picks.of("squares at", &NUMBERS), picks.of("squares largest", &FLOATS), picks.of("squares block", &NUMBERS))
        })),
    }
}

fn tess_control<M: MesaCompiler>() -> Stage<M, M::ReceivedTessControl, M::PreparedTessControl> {
    Stage {
        number: TESS_CONTROL,
        prepare: ("received_tess_control_prepare", M::received_tess_control_prepare),
        variant: ("prepared_tess_control_variant", M::prepared_tess_control_variant),
        squares: None,
    }
}

fn tess_evaluation<M: MesaCompiler>() -> Stage<M, M::ReceivedTessEvaluation, M::PreparedTessEvaluation> {
    Stage {
        number: TESS_EVALUATION,
        prepare: ("received_tess_evaluation_prepare", M::received_tess_evaluation_prepare),
        variant: ("prepared_tess_evaluation_variant", M::prepared_tess_evaluation_variant),
        squares: Some(("prepared_tess_evaluation_points_as_squares", |compiler, prepared, picks| {
            compiler.prepared_tess_evaluation_points_as_squares(prepared, picks.of("squares at", &NUMBERS), picks.of("squares largest", &FLOATS))
        })),
    }
}

/// Every method of the trait, each of which every walk of `every_method_is_called` must see make what it makes (held to
/// the interface file's own text by `held::the_suites_methods_are_the_traits`).
const METHODS: [&str; 24] = [
    "spirv_read",
    "spirv_shader_key",
    "spirv_to_common_form",
    "spirv_common_flatten",
    "glsl_to_nir",
    "received_vertex_prepare",
    "received_fragment_prepare",
    "received_compute_prepare",
    "received_geometry_prepare",
    "received_tess_control_prepare",
    "received_tess_evaluation_prepare",
    "prepared_vertex_variant",
    "prepared_fragment_variant",
    "prepared_compute_variant",
    "prepared_geometry_variant",
    "prepared_tess_control_variant",
    "prepared_tess_evaluation_variant",
    "prepared_vertex_points_as_squares",
    "prepared_geometry_points_as_squares",
    "prepared_tess_evaluation_points_as_squares",
    "made_key",
    "made_named_layer_location",
    "made_variant",
    "variant_flatten",
];

/// The OpenGL driver's walk on one stage (state.rs, draw.rs): its creation steps, its pass-through programs, draws of
/// it, and its points drawn as squares where the stage draws them.
fn stage_walk<M: MesaCompiler, R, P>(compiler: &M, stage: &Stage<M, R, P>, received: R, picks: &mut Picks, calls: &mut Calls) {
    let form = (stage.prepare.1)(compiler, received);
    let _ = calls.made(stage.prepare.0, form.shader.as_ref());
    for made in form.pass_through.iter().flatten() {
        made_walk(compiler, made, picks, calls);
    }
    let Some(prepared) = form.shader else { return };
    for _ in 0..picks.of("stage draws", &STAGE_DRAWS) {
        let (settings, swizzles, samplers) = (picks.settings(), picks.swizzles(), picks.samplers());
        let variant = (stage.variant.1)(compiler, &prepared, settings, &swizzles, &samplers);
        let _ = calls.made(stage.variant.0, variant.shader.as_ref());
        flatten_variant(compiler, variant, picks, calls);
    }
    if let Some((method, squares)) = stage.squares
        && picks.flag("squares drawn")
    {
        let squares = squares(compiler, &prepared, picks);
        let _ = calls.made(method, squares.geometry.as_ref());
        for made in squares.before.iter().chain(&squares.geometry) {
            made_walk(compiler, made, picks, calls);
        }
    }
}

/// A GLSL program's walk: compiled, then the driver's walk on each stage.
fn glsl_walk<M: MesaCompiler>(compiler: &M, sources: Sources<'_>, picks: &mut Picks, calls: &mut Calls) {
    let owned: Vec<Option<CString>> = sources.iter().map(|source| source.and_then(|text| CString::new(text).ok())).collect();
    let texts: [Option<&CStr>; STAGES] = std::array::from_fn(|at| owned.get(at).and_then(|text| text.as_deref()));
    let Some(program) = calls.made("glsl_to_nir", compiler.glsl_to_nir(texts).ok()) else { return };
    if let Some(received) = program.vertex {
        stage_walk(compiler, &vertex(), received, picks, calls);
    }
    if let Some(received) = program.tess_control {
        stage_walk(compiler, &tess_control(), received, picks, calls);
    }
    if let Some(received) = program.tess_evaluation {
        stage_walk(compiler, &tess_evaluation(), received, picks, calls);
    }
    if let Some(received) = program.geometry {
        stage_walk(compiler, &geometry(), received, picks, calls);
    }
    if let Some(received) = program.fragment {
        stage_walk(compiler, &fragment(), received, picks, calls);
    }
    if let Some(received) = program.compute {
        stage_walk(compiler, &compute(), received, picks, calls);
    }
}

/// One stage of a compiled program through the driver's creation steps and a draw's to the flat form; the stage is
/// there exactly where the program has its source.
fn stage_reads_back<M: MesaCompiler, R, P>(compiler: &M, stage: &Stage<M, R, P>, received: Option<R>, sources: Sources<'_>, settings: &VariantSettings) {
    let at = usize::try_from(stage.number).unwrap_or(usize::MAX);
    assert_eq!(received.is_some(), sources[at].is_some(), "a stage made for each source");
    let Some(received) = received else { return };
    let form = (stage.prepare.1)(compiler, received);
    assert!(!form.key.is_empty(), "the prepared stage has a key");
    if sources[at] == Some(STORING_VERTEX_SOURCE) {
        assert!(form.passes_through && form.pass_through.iter().any(Option::is_some), "a vertex program using storage passes through");
    }
    let prepared = form.shader.expect("the stage is prepared");
    let variant = (stage.variant.1)(compiler, &prepared, settings.clone(), &[], &[]);
    assert_eq!(variant.result, constants::VARIANT_MADE, "the variant is made");
    assert!(!variant.key.is_empty(), "the variant has a key");
    // (The control points a tessellation program takes; every other stage's flat form has none to take.)
    let flat = compiler.variant_flatten(variant.shader.expect("made"), CONTROL_POINTS).unwrap_or_else(|| panic!("the variant of stage {at} flattens"));
    assert!(!flat.instrs.is_empty(), "the flat form has instructions");
}

/// Compiles a program of each stage, takes it through the driver's steps and a draw's to the flat form, and draws the
/// points of each stage that draws them as squares; reads each SPIR-V module and flattens it through the common form.
pub fn compiles_and_reads_back<M: MesaCompiler>(compiler: M) {
    let ranges = [SlotRange { first: 0, slots: 64 }, SlotRange { first: 0, slots: 16 }, SlotRange { first: 0, slots: 16 }, SlotRange { first: 0, slots: 16 }];
    let none = PositionTransform { flip_y: false, half_z: false, reverse_z: false, fixed_point_size: false };
    let settings = VariantSettings {
        transform: none.clone(),
        key_transform: none,
        fetch_unit: 0,
        fetch_multisampled: false,
        single_sampled: true,
        samples: 1,
        set: 0,
        ranges: ranges.clone(),
    };
    for sources in PROGRAMS {
        let owned: Vec<Option<CString>> = sources.iter().map(|source| source.map(|text| CString::new(text).expect("no zero byte"))).collect();
        let texts: [Option<&CStr>; STAGES] = std::array::from_fn(|at| owned[at].as_deref());
        let program = compiler.glsl_to_nir(texts).unwrap_or_else(|log| panic!("the program compiles: {}", String::from_utf8_lossy(&log)));
        stage_reads_back(&compiler, &vertex(), program.vertex, sources, &settings);
        stage_reads_back(&compiler, &fragment(), program.fragment, sources, &settings);
        stage_reads_back(&compiler, &compute(), program.compute, sources, &settings);
        stage_reads_back(&compiler, &geometry(), program.geometry, sources, &settings);
        stage_reads_back(&compiler, &tess_control(), program.tess_control, sources, &settings);
        stage_reads_back(&compiler, &tess_evaluation(), program.tess_evaluation, sources, &settings);
    }
    // A vertex program writing a point size, drawn as squares.
    let source = CString::new(VERTEX_SOURCE).expect("no zero byte");
    let program = compiler.glsl_to_nir([Some(&source), None, None, None, None, None]).expect("the program compiles");
    let received = program.vertex.expect("a vertex stage");
    let prepared = compiler.received_vertex_prepare(received).shader.expect("prepared");
    let squares = compiler.prepared_vertex_points_as_squares(&prepared, 1, 64.0);
    assert_eq!(squares.kind, constants::SQUARES_MADE, "points drawn as squares");
    let geometry = squares.geometry.expect("the squares' program");
    assert!(compiler.made_key(&geometry).is_some_and(|key| !key.is_empty()));
    // A geometry program making points, naming a layer, drawn as squares: the made program names the layer too.
    let owned = [POINT_VERTEX_SOURCE, SHADED_FRAGMENT_SOURCE, POINT_GEOMETRY_SOURCE].map(|text| CString::new(text).expect("no zero byte"));
    let program = compiler.glsl_to_nir([Some(&owned[0]), Some(&owned[1]), None, Some(&owned[2]), None, None]).expect("the program compiles");
    let received = program.geometry.expect("a geometry stage");
    let prepared = compiler.received_geometry_prepare(received).shader.expect("prepared");
    let squares = compiler.prepared_geometry_points_as_squares(&prepared, 1, 64.0, 0);
    assert_eq!(squares.kind, constants::SQUARES_MADE, "a geometry program's points drawn as squares");
    let geometry = squares.geometry.expect("the squares' program");
    assert!(compiler.made_key(&geometry).is_some_and(|key| !key.is_empty()));
    assert_ne!(compiler.made_named_layer_location(&geometry), u32::MAX, "the squares name the layer");
    // An evaluation program writing a point size, its points drawn as squares.
    let owned = [POINT_VERTEX_SOURCE, SHADED_FRAGMENT_SOURCE, CONTROL_SOURCE, EVALUATION_SOURCE].map(|text| CString::new(text).expect("no zero byte"));
    let program = compiler.glsl_to_nir([Some(&owned[0]), Some(&owned[1]), None, None, Some(&owned[2]), Some(&owned[3])]).expect("the program compiles");
    let received = program.tess_evaluation.expect("an evaluation stage");
    let prepared = compiler.received_tess_evaluation_prepare(received).shader.expect("prepared");
    let squares = compiler.prepared_tess_evaluation_points_as_squares(&prepared, 1, 64.0);
    assert_eq!(squares.kind, constants::SQUARES_MADE, "an evaluation program's points drawn as squares");
    assert!(squares.geometry.is_some(), "the squares' program");
    // SPIR-V for Vulkan read, its key taken, then the common form flattened.
    for (stage, words) in modules() {
        let read = compiler.spirv_read(&words, stage, MAIN, false).expect("the SPIR-V reads");
        assert!(compiler.spirv_shader_key(&read).is_some_and(|key| !key.is_empty()));
        let form = compiler.spirv_to_common_form(read, 0, &ranges);
        assert_eq!(form.result, constants::BIND_OK, "the common form binds");
        assert!(form.shader.is_some(), "in the common form");
        let read = compiler.spirv_read(&words, stage, MAIN, false).expect("the SPIR-V reads");
        let common = compiler.spirv_to_common_form(read, 0, &ranges).shader.expect("in the common form");
        let flat = compiler.spirv_common_flatten(common).expect("the program flattens");
        assert!(!flat.instrs.is_empty(), "the flat form has instructions");
    }
}

/// What the trait refuses: a stage past the bridge's, SPIR-V that is no module, an entry point it lacks, a
/// program that does not compile, a program of no stage.
pub fn refuses_what_is_not_a_program<M: MesaCompiler>(compiler: M) {
    let words = words(VERTEX_SPIRV);
    for stage in [GEOMETRY, constants::STAGES, u32::MAX] {
        assert!(compiler.spirv_read(&words, stage, MAIN, false).is_none(), "stage {stage} refused (the module has none of it)");
    }
    assert!(compiler.spirv_read(&words, VERTEX, c"absent", false).is_none(), "an entry point the module lacks");
    assert!(compiler.spirv_read(&[], VERTEX, MAIN, false).is_none(), "no words");
    assert!(compiler.spirv_read(&words[..words.len().min(5)], VERTEX, MAIN, false).is_none(), "a header alone");
    let mut changed = words.clone();
    // The first instruction's word count past the module's end.
    changed[5] = u32::MAX;
    assert!(compiler.spirv_read(&changed, VERTEX, MAIN, false).is_none(), "a module whose first instruction runs past its end");
    let log = compiler.glsl_to_nir([Some(BROKEN_SOURCE), None, None, None, None, None]).err().expect("a broken program is refused");
    assert!(!log.is_empty(), "with the compiler's message");
    let none = compiler.glsl_to_nir([None; STAGES]);
    assert!(
        none.is_err()
            || none.is_ok_and(|program| {
                program.vertex.is_none()
                    && program.fragment.is_none()
                    && program.compute.is_none()
                    && program.geometry.is_none()
                    && program.tess_control.is_none()
                    && program.tess_evaluation.is_none()
            }),
        "a program of no stage has none"
    );
}

/// A walk the hostile caller takes: from a SPIR-V module (its stage and words), or from a GLSL program.
enum Walk {
    Spirv(u32, Vec<u32>),
    Glsl(Sources<'static>),
}

/// The walks the hostile caller takes, one a case: every SPIR-V module, then every GLSL program.
fn hostile_walks() -> Vec<Walk> {
    modules().into_iter().map(|(stage, words)| Walk::Spirv(stage, words)).chain(PROGRAMS.into_iter().map(Walk::Glsl)).collect()
}

/// The odd multiplier that spreads a round's seed (Knuth's MMIX multiplier, as Vigna's xorshift64* takes it).
const ROUND_MULTIPLIER: u64 = 0x2545_F491_4F6C_DD1D;

/// The seed of case `case` of round `round`: the round times ROUND_MULTIPLIER (wrapping), plus the case.
fn case_seed(round: u64, case: usize) -> u64 {
    round.wrapping_mul(ROUND_MULTIPLIER).wrapping_add(u64::try_from(case).expect("a case of 64 bits"))
}

/// A hostile caller's walk, case `case` of `hostile_walks` in round `round`, with arguments picked by the case's seed
/// (`case_seed`): the methods that made what they make.
fn hostile_case<M: MesaCompiler>(compiler: &M, walk: &Walk, case: usize, round: u64) -> Calls {
    let mut calls = Calls::new();
    let mut picks = Picks::new(case_seed(round, case));
    match walk {
        Walk::Spirv(stage, words) => spirv_walk(compiler, *stage, words, &mut picks, &mut calls),
        Walk::Glsl(sources) => glsl_walk(compiler, *sources, &mut picks, &mut calls),
    }
    calls
}

/// The seeds the hostile caller picks every case's arguments by.
const ROUNDS: u64 = 16;

/// `rounds` rounds of the hostile caller: in each, every case of `hostile_walks` in order. Returns the methods that made
/// what they make in some walk.
fn hostile_rounds<M: MesaCompiler>(compiler: &M, rounds: u64) -> std::collections::BTreeSet<&'static str> {
    let mut made = std::collections::BTreeSet::new();
    let walks = hostile_walks();
    for round in 0..rounds {
        for (case, walk) in walks.iter().enumerate() {
            made.extend(hostile_case(compiler, walk, case, round).0);
        }
    }
    made
}

/// Every walk the trait allows, taken by a hostile caller from every program, with arguments picked by `ROUNDS`
/// seeds; nothing may end the process, and every method makes what it makes in some walk.
pub fn every_method_is_called<M: MesaCompiler>(compiler: M) {
    let made = hostile_rounds(&compiler, ROUNDS);
    let methods: std::collections::BTreeSet<&str> = METHODS.into_iter().collect();
    assert_eq!(made, methods, "the methods that made what they make in some walk, against every method");
}

/// SPIR-V words with one to four bits changed.
fn changed_words(words: &[u32], picks: &mut Picks) -> Vec<u32> {
    let mut changed = words.to_vec();
    for _ in 0..picks.of("words changed", &FLIPS) {
        let at = picks.below(changed.len());
        changed[at] ^= 1 << picks.choose("changed bit", 32);
    }
    changed
}

/// GLSL sources with one to three of their digits changed (locations, bindings, sizes, versions).
fn changed_sources(sources: Sources<'_>, picks: &mut Picks) -> [Option<String>; STAGES] {
    let mut changed = sources.map(|source| source.map(str::to_string));
    for _ in 0..picks.of("digits changed", &DIGIT_CHANGES) {
        let at = picks.choose("changed stage", STAGES);
        if let Some(text) = changed[at].as_mut() {
            let digits: Vec<usize> = text.char_indices().filter(|(_, c)| c.is_ascii_digit()).map(|(at, _)| at).collect();
            if !digits.is_empty() {
                let place = digits[picks.below(digits.len())];
                text.replace_range(place..=place, &picks.of("changed digit", &DIGITS).to_string());
            }
        }
    }
    changed
}

/// A walk the fuzzing takes: from SPIR-V whose words were changed, from a module as it is, from GLSL whose digits were
/// changed, or from a program as it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum FuzzWalk {
    ChangedSpirv,
    Spirv,
    ChangedGlsl,
    Glsl,
}

/// The walks the fuzzing picks among, each as likely as any other: half from changed SPIR-V, an eighth from a module
/// as it is, an eighth from changed GLSL and a quarter from a program as it is.
const FUZZ_WALK_KINDS: [FuzzWalk; 8] = [FuzzWalk::ChangedSpirv, FuzzWalk::ChangedSpirv, FuzzWalk::ChangedSpirv, FuzzWalk::ChangedSpirv, FuzzWalk::Spirv, FuzzWalk::ChangedGlsl, FuzzWalk::Glsl, FuzzWalk::Glsl];

/// `walks` walks of kinds picked by `picks` (FUZZ_WALK_KINDS), with arguments picked at every step: a changed SPIR-V
/// walk reads the module picked with its words changed, a changed GLSL walk compiles the program picked with its
/// digits changed. Returns the methods that made what they make.
fn fuzz<M: MesaCompiler>(compiler: &M, picks: &mut Picks, walks: u64) -> Calls {
    let modules = modules();
    let mut made = Calls::new();
    // Each walk named on the error stream before it is taken, where WCONTAINERS_FUZZ_TRACE is set.
    let trace = std::env::var_os("WCONTAINERS_FUZZ_TRACE").is_some();
    for walk in 0..walks {
        let kind = picks.of("walk", &FUZZ_WALK_KINDS);
        if trace {
            eprintln!("WALK {walk} {kind:?}");
        }
        match kind {
            FuzzWalk::ChangedSpirv => {
                let (stage, words) = &modules[picks.choose("spirv module", modules.len())];
                let changed = changed_words(words, picks);
                spirv_walk(compiler, *stage, &changed, picks, &mut made);
            }
            FuzzWalk::Spirv => {
                let (stage, words) = &modules[picks.choose("module", modules.len())];
                spirv_walk(compiler, *stage, words, picks, &mut made);
            }
            FuzzWalk::ChangedGlsl => {
                let changed = changed_sources(PROGRAMS[picks.choose("program", PROGRAMS.len())], picks);
                let sources: Sources<'_> = std::array::from_fn(|stage| changed[stage].as_deref());
                glsl_walk(compiler, sources, picks, &mut made);
            }
            FuzzWalk::Glsl => glsl_walk(compiler, PROGRAMS[picks.choose("program", PROGRAMS.len())], picks, &mut made),
        }
    }
    made
}

/// The number the environment names, else `default`: a run asked for by name takes its input from the environment,
/// and the suite's own run tests with the default (never nothing).
fn given(name: &str, default: u64) -> u64 {
    number_or(name, std::env::var(name).ok(), default)
}

/// The number `value` (of the variable `name`) names, else `default` where it is none.
///
/// # Panics
///
/// Where the value names no number.
fn number_or(name: &str, value: Option<String>, default: u64) -> u64 {
    value.map_or(default, |value| value.parse::<u64>().unwrap_or_else(|_| panic!("{name} names a number, not {value}")))
}

/// The seed and walks the suite's own run fuzzes with.
const FUZZ_SEED: u64 = 1;
const FUZZ_WALKS: u64 = 4_000;

/// Runs `fuzz` with picks from the SplitMix64 sequence of the seed WCONTAINERS_FUZZ_SEED gives, for the count of walks
/// WCONTAINERS_FUZZ_WALKS gives (`FUZZ_SEED` and `FUZZ_WALKS` where they give none); fails when a method made
/// nothing, or a choice of CHOICES (the walks' kinds among them) was not given every value.
pub fn fuzz_from_the_environment<M: MesaCompiler>(compiler: M) {
    let (seed, walks) = (given("WCONTAINERS_FUZZ_SEED", FUZZ_SEED), given("WCONTAINERS_FUZZ_WALKS", FUZZ_WALKS));
    let mut picks = Picks::new(seed);
    let made = fuzz(&compiler, &mut picks, walks);
    println!("FUZZ seed {seed} walks {walks}");
    let methods: std::collections::BTreeSet<&str> = METHODS.into_iter().collect();
    assert_eq!(made.0, methods, "the methods that made what they make in seed {seed}, against every method");
    let unreached = picks.unreached();
    assert!(unreached.is_empty(), "choices not given every value in seed {seed}: {unreached:?}");
}

/// A second fragment program of the oldest form (green), so that two fragment sources differ alone.
const GREEN_FRAGMENT_SOURCE: &str = "#version 110
void main() { gl_FragColor = vec4(0.0, 1.0, 0.0, 1.0); }
";

/// A second compute program, of a wider workgroup.
const WIDE_COMPUTE_SOURCE: &str = "#version 450
layout(local_size_x = 8) in;
layout(std430, binding = 0) buffer Results { uint values[]; };
void main() {
    values[gl_LocalInvocationID.x] = 2u * gl_LocalInvocationID.x;
}
";

/// The point geometry program making one copy, not two.
const ONE_POINT_GEOMETRY_SOURCE: &str = "#version 450
layout(points) in;
layout(points, max_vertices = 1) out;
layout(location = 0) in vec4 passed[];
layout(location = 0) out vec4 shaded;
void main() {
    gl_Position = gl_in[0].gl_Position;
    gl_PointSize = gl_in[0].gl_PointSize;
    gl_Layer = 0;
    shaded = passed[0];
    EmitVertex();
}
";

/// The control program with other levels.
const OTHER_CONTROL_SOURCE: &str = "#version 450
layout(vertices = 3) out;
layout(location = 0) in vec4 passed[];
layout(location = 0) out vec4 handed[];
void main() {
    handed[gl_InvocationID] = passed[gl_InvocationID];
    gl_out[gl_InvocationID].gl_Position = gl_in[gl_InvocationID].gl_Position;
    gl_TessLevelOuter[0] = 3.0;
    gl_TessLevelOuter[1] = 3.0;
    gl_TessLevelOuter[2] = 3.0;
    gl_TessLevelInner[0] = 3.0;
}
";

/// The evaluation program with another point size.
const OTHER_EVALUATION_SOURCE: &str = "#version 450
layout(triangles, equal_spacing, ccw) in;
layout(location = 0) in vec4 handed[];
layout(location = 0) out vec4 shaded;
void main() {
    gl_Position = gl_TessCoord.x * gl_in[0].gl_Position + gl_TessCoord.y * gl_in[1].gl_Position + gl_TessCoord.z * gl_in[2].gl_Position;
    gl_PointSize = 2.0;
    shaded = handed[1];
}
";

/// A fragment program reading its target's texel (framebuffer fetch), which a draw's variant reads from a texture.
const FETCHING_FRAGMENT_SOURCE: &str = "#version 450
#extension GL_EXT_shader_framebuffer_fetch_non_coherent : require
layout(location = 0, noncoherent) inout vec4 colour;
void main() {
    colour = colour * 0.5;
}
";

/// A fragment program interpolating at a sample, whose positions a draw's variant needs.
const SAMPLE_FRAGMENT_SOURCE: &str = "#version 450
layout(location = 0) in vec2 passed;
layout(location = 0) out vec4 colour;
void main() {
    colour = vec4(interpolateAtSample(passed, 1), 0.0, 1.0);
}
";

/// The settings of a plain draw: no transform, unit 0, one sample, set 0, wide ranges.
fn plain_settings() -> VariantSettings {
    let none = PositionTransform { flip_y: false, half_z: false, reverse_z: false, fixed_point_size: false };
    VariantSettings {
        transform: none.clone(),
        key_transform: none,
        fetch_unit: 0,
        fetch_multisampled: false,
        single_sampled: false,
        samples: 4,
        set: 0,
        ranges: std::array::from_fn::<_, 4, _>(|_| SlotRange { first: 0, slots: 64 }),
    }
}

/// What a variant is, as the trait shows it: its result, its key, its bindings, and its flat form.
type VariantView = (u32, Vec<u8>, Vec<wcontainers_mesa_compiler::Binding>, Option<wcontainers_mesa_compiler::Flat>);

fn variant_view<M: MesaCompiler>(compiler: &M, form: VariantForm<M::Variant>, points_in: u32) -> VariantView {
    let flat = form.shader.and_then(|variant| compiler.variant_flatten(variant, points_in));
    (form.result, form.key, form.bindings, flat)
}

/// Compiles the sources (each must compile).
fn compiled<M: MesaCompiler>(compiler: &M, sources: Sources<'_>) -> wcontainers_mesa_compiler::GlslProgram<M::ReceivedVertex, M::ReceivedFragment, M::ReceivedCompute, M::ReceivedGeometry, M::ReceivedTessControl, M::ReceivedTessEvaluation> {
    let owned: Vec<Option<CString>> = sources.iter().map(|source| source.map(|text| CString::new(text).expect("no zero byte"))).collect();
    let texts: [Option<&CStr>; STAGES] = std::array::from_fn(|at| owned[at].as_deref());
    compiler.glsl_to_nir(texts).unwrap_or_else(|log| panic!("the program compiles: {}", String::from_utf8_lossy(&log)))
}

/// What each argument changes, as the arguments-told-apart test found it: for each (method, argument), whether the
/// two values gave two results the test tells apart.
struct Told(Vec<(&'static str, &'static str, bool, String)>);

impl Told {
    /// Records one argument: told apart where the two results differ.
    fn apart<T: PartialEq + std::fmt::Debug>(&mut self, method: &'static str, argument: &'static str, first: &T, second: &T) {
        let apart = first != second;
        let detail = if apart { String::new() } else { format!("both {:?}", first).chars().take(200).collect() };
        self.0.push((method, argument, apart, detail));
    }
}

/// The key of the prepared form of the stage's program in the sources (the program compiles and has the stage).
fn prepared_key<M: MesaCompiler>(compiler: &M, sources: Sources<'_>, stage: u32) -> Vec<u8> {
    let owned: Vec<Option<CString>> = sources.iter().map(|source| source.map(|text| CString::new(text).expect("no zero byte"))).collect();
    let texts: [Option<&CStr>; STAGES] = std::array::from_fn(|at| owned[at].as_deref());
    // (Each program of a pair compiles and has the stage: two keys apart because one program failed state nothing.)
    let program = compiler.glsl_to_nir(texts).unwrap_or_else(|log| panic!("the program compiles: {}", String::from_utf8_lossy(&log)));
    let key = match stage {
        VERTEX => program.vertex.map(|received| compiler.received_vertex_prepare(received).key),
        FRAGMENT => program.fragment.map(|received| compiler.received_fragment_prepare(received).key),
        COMPUTE => program.compute.map(|received| compiler.received_compute_prepare(received).key),
        GEOMETRY => program.geometry.map(|received| compiler.received_geometry_prepare(received).key),
        TESS_CONTROL => program.tess_control.map(|received| compiler.received_tess_control_prepare(received).key),
        _ => program.tess_evaluation.map(|received| compiler.received_tess_evaluation_prepare(received).key),
    };
    key.unwrap_or_else(|| panic!("the program has stage {stage}"))
}

/// A draw's variant of a prepared program with each settings field, swizzle and sampler changed alone, for the method
/// `method` (`variant` calls it): every field the bridge reads for the program's stage told apart.
#[expect(clippy::too_many_arguments, reason = "the method, its call, the program and which fields its stage reads")]
fn settings_told<M: MesaCompiler, P>(
    compiler: &M,
    told: &mut Told,
    method: &'static str,
    prepared: &P,
    variant: fn(&M, &P, VariantSettings, &[TextureSwizzle], &[NearestSampler]) -> VariantForm<M::Variant>,
    positioned: bool,
    resources: bool,
    points_in: u32,
) {
    let view = |settings: VariantSettings| variant_view(compiler, variant(compiler, prepared, settings, &[], &[]), points_in);
    if positioned {
        // A transform field: the position the program writes changes, so its flat form (the key is compared apart: it
        // takes the key's own transform too).
        type Field = fn(&mut PositionTransform);
        let fields: [(&'static str, &'static str, Field); 4] = [
            ("settings.transform.flip_y", "settings.key_transform.flip_y", |t| t.flip_y = true),
            ("settings.transform.half_z", "settings.key_transform.half_z", |t| t.half_z = true),
            ("settings.transform.reverse_z", "settings.key_transform.reverse_z", |t| t.reverse_z = true),
            ("settings.transform.fixed_point_size", "settings.key_transform.fixed_point_size", |t| t.fixed_point_size = true),
        ];
        each_row_its_own(fields.iter().map(|(name, _, _)| *name), "the transform's fields");
        for (transform_name, key_name, set) in &fields {
            // Each row's setter sets the one field both its names end in, and no other.
            let mut set_alone = PositionTransform { flip_y: false, half_z: false, reverse_z: false, fixed_point_size: false };
            set(&mut set_alone);
            let field = transform_name.rsplit('.').next().unwrap_or_default();
            let text = format!("{set_alone:?}");
            assert!(key_name.ends_with(&format!(".{field}")) && text.matches("true").count() == 1 && text.contains(&format!(" {field}: true")), "{transform_name} sets {text}");
        }
        for (transform_name, key_name, set) in fields {
            let mut changed = plain_settings();
            set(&mut changed.transform);
            set(&mut changed.key_transform);
            told.apart(method, transform_name, &view(plain_settings()).3, &view(changed).3);
            // The key's transform alone: the key changes, the program does not.
            let mut keyed = plain_settings();
            set(&mut keyed.key_transform);
            told.apart(method, key_name, &view(plain_settings()).1, &view(keyed).1);
        }
    }
    if resources {
        let mut other_set = plain_settings();
        other_set.set = 5;
        told.apart(method, "settings.set", &view(plain_settings()), &view(other_set));
        let mut moved = plain_settings();
        moved.ranges = std::array::from_fn::<_, 4, _>(|_| SlotRange { first: 8, slots: 64 });
        told.apart(method, "settings.ranges[].first", &view(plain_settings()), &view(moved));
        let mut narrow = plain_settings();
        narrow.ranges = std::array::from_fn::<_, 4, _>(|_| SlotRange { first: 0, slots: 0 });
        told.apart(method, "settings.ranges[].slots", &view(plain_settings()).0, &view(narrow).0);
    }
}

/// For every argument of every method, two values that give two results the test tells apart (the check of f3af6417f
/// found three wrong arguments every test passed). Arguments that are a shader of the trait's own (a handle the glue
/// cannot replace) are told apart by two shaders. Every (method, argument) is printed; the test fails on any not told
/// apart.
pub fn every_argument_tells<M: MesaCompiler>(compiler: M) {
    let compiler = &compiler;
    let mut told = Told(Vec::new());
    let [(_, vertex_words), (_, fragment_words), (_, compute_words)] = modules();
    let key_of = |words: &[u32], stage: u32, alpha: bool| compiler.spirv_read(words, stage, MAIN, alpha).and_then(|read| compiler.spirv_shader_key(&read));
    // spirv_read.
    told.apart("spirv_read", "words", &key_of(&vertex_words, VERTEX, false), &key_of(&vertex_words[..0], VERTEX, false));
    told.apart("spirv_read", "stage", &key_of(&fragment_words, FRAGMENT, false).is_some(), &key_of(&fragment_words, VERTEX, false).is_some());
    let entry = |name: &CStr| compiler.spirv_read(&vertex_words, VERTEX, name, false).is_some();
    told.apart("spirv_read", "entry_point", &entry(MAIN), &entry(c"absent"));
    told.apart("spirv_read", "alpha_to_one", &key_of(&fragment_words, FRAGMENT, false), &key_of(&fragment_words, FRAGMENT, true));
    // spirv_shader_key: its shader, two shaders.
    told.apart("spirv_shader_key", "shader", &key_of(&vertex_words, VERTEX, false), &key_of(&compute_words, COMPUTE, false));
    // spirv_to_common_form and spirv_common_flatten.
    let wide = std::array::from_fn::<_, 4, _>(|_| SlotRange { first: 0, slots: 64 });
    let common = |words: &[u32], stage: u32, set: u32, ranges: &[SlotRange; 4]| {
        let read = compiler.spirv_read(words, stage, MAIN, false).expect("the SPIR-V reads");
        let form = compiler.spirv_to_common_form(read, set, ranges);
        let flat = form.shader.and_then(|common| compiler.spirv_common_flatten(common));
        (form.result, form.bindings, flat)
    };
    told.apart("spirv_to_common_form", "taken", &common(&vertex_words, VERTEX, 0, &wide), &common(&compute_words, COMPUTE, 0, &wide));
    told.apart("spirv_to_common_form", "set", &common(&vertex_words, VERTEX, 0, &wide), &common(&vertex_words, VERTEX, 5, &wide));
    let moved = std::array::from_fn::<_, 4, _>(|_| SlotRange { first: 8, slots: 64 });
    told.apart("spirv_to_common_form", "ranges[].first", &common(&vertex_words, VERTEX, 0, &wide).1, &common(&vertex_words, VERTEX, 0, &moved).1);
    let none = std::array::from_fn::<_, 4, _>(|_| SlotRange { first: 0, slots: 0 });
    told.apart("spirv_to_common_form", "ranges[].slots", &common(&vertex_words, VERTEX, 0, &wide).0, &common(&vertex_words, VERTEX, 0, &none).0);
    told.apart("spirv_common_flatten", "taken", &common(&vertex_words, VERTEX, 0, &wide).2, &common(&fragment_words, FRAGMENT, 0, &wide).2);
    // glsl_to_nir: each stage's source, two sources of that stage alone different; the received program's key told
    // apart (and so received_*_prepare's `taken`, two programs of its stage).
    let pairs: [(&'static str, &'static str, u32, Sources<'static>, Sources<'static>); 6] = [
        ("sources[vertex]", "received_vertex_prepare", VERTEX, [Some(OLD_VERTEX_SOURCE), Some(OLD_FRAGMENT_SOURCE), None, None, None, None], [Some(STORING_VERTEX_SOURCE), Some(OLD_FRAGMENT_SOURCE), None, None, None, None]),
        ("sources[fragment]", "received_fragment_prepare", FRAGMENT, [Some(OLD_VERTEX_SOURCE), Some(OLD_FRAGMENT_SOURCE), None, None, None, None], [Some(OLD_VERTEX_SOURCE), Some(GREEN_FRAGMENT_SOURCE), None, None, None, None]),
        ("sources[compute]", "received_compute_prepare", COMPUTE, [None, None, Some(COMPUTE_SOURCE), None, None, None], [None, None, Some(WIDE_COMPUTE_SOURCE), None, None, None]),
        ("sources[geometry]", "received_geometry_prepare", GEOMETRY, [Some(POINT_VERTEX_SOURCE), Some(SHADED_FRAGMENT_SOURCE), None, Some(POINT_GEOMETRY_SOURCE), None, None], [Some(POINT_VERTEX_SOURCE), Some(SHADED_FRAGMENT_SOURCE), None, Some(ONE_POINT_GEOMETRY_SOURCE), None, None]),
        ("sources[tess_control]", "received_tess_control_prepare", TESS_CONTROL, [Some(POINT_VERTEX_SOURCE), Some(SHADED_FRAGMENT_SOURCE), None, None, Some(CONTROL_SOURCE), Some(EVALUATION_SOURCE)], [Some(POINT_VERTEX_SOURCE), Some(SHADED_FRAGMENT_SOURCE), None, None, Some(OTHER_CONTROL_SOURCE), Some(EVALUATION_SOURCE)]),
        ("sources[tess_evaluation]", "received_tess_evaluation_prepare", TESS_EVALUATION, [Some(POINT_VERTEX_SOURCE), Some(SHADED_FRAGMENT_SOURCE), None, None, Some(CONTROL_SOURCE), Some(EVALUATION_SOURCE)], [Some(POINT_VERTEX_SOURCE), Some(SHADED_FRAGMENT_SOURCE), None, None, Some(CONTROL_SOURCE), Some(OTHER_EVALUATION_SOURCE)]),
    ];
    for (argument, prepare, stage, first, second) in pairs {
        let (one, two) = (prepared_key(compiler, first, stage), prepared_key(compiler, second, stage));
        told.apart("glsl_to_nir", argument, &one, &two);
        told.apart(prepare, "taken", &one, &two);
    }
    // A draw's variant on each stage: the shader (two programs), every settings field the bridge reads for the stage,
    // the swizzles and the samplers (fragment), and the flat form's points_in (tessellation).
    let program = compiled(compiler, [Some(VERTEX_SOURCE), Some(FRAGMENT_SOURCE), None, None, None, None]);
    let vertex_prepared = compiler.received_vertex_prepare(program.vertex.expect("a vertex stage")).shader.expect("prepared");
    let fragment_prepared = compiler.received_fragment_prepare(program.fragment.expect("a fragment stage")).shader.expect("prepared");
    let old = compiled(compiler, [Some(OLD_VERTEX_SOURCE), Some(OLD_FRAGMENT_SOURCE), None, None, None, None]);
    let old_vertex = compiler.received_vertex_prepare(old.vertex.expect("a vertex stage")).shader.expect("prepared");
    let old_fragment = compiler.received_fragment_prepare(old.fragment.expect("a fragment stage")).shader.expect("prepared");
    let plain = |form: VariantForm<M::Variant>| variant_view(compiler, form, 0);
    told.apart("prepared_vertex_variant", "shader", &plain(compiler.prepared_vertex_variant(&vertex_prepared, plain_settings(), &[], &[])), &plain(compiler.prepared_vertex_variant(&old_vertex, plain_settings(), &[], &[])));
    told.apart("prepared_fragment_variant", "shader", &plain(compiler.prepared_fragment_variant(&fragment_prepared, plain_settings(), &[], &[])), &plain(compiler.prepared_fragment_variant(&old_fragment, plain_settings(), &[], &[])));
    settings_told(compiler, &mut told, "prepared_vertex_variant", &vertex_prepared, M::prepared_vertex_variant, true, true, 0);
    settings_told(compiler, &mut told, "prepared_fragment_variant", &fragment_prepared, M::prepared_fragment_variant, false, true, 0);
    // The fragment program's own settings: one sample (its sample mask written or not), the sample count (positions
    // for interpolating at a sample), the fetched target's unit and form.
    let fragment_view = |prepared: &M::PreparedFragment, settings: VariantSettings, swizzles: &[TextureSwizzle], samplers: &[NearestSampler]| plain(compiler.prepared_fragment_variant(prepared, settings, swizzles, samplers));
    let mut single = plain_settings();
    single.single_sampled = true;
    told.apart("prepared_fragment_variant", "settings.single_sampled", &fragment_view(&fragment_prepared, plain_settings(), &[], &[]), &fragment_view(&fragment_prepared, single, &[], &[]));
    let sample_program = compiled(compiler, [Some(VERTEX_SOURCE), Some(SAMPLE_FRAGMENT_SOURCE), None, None, None, None]);
    let sampling = compiler.received_fragment_prepare(sample_program.fragment.expect("a fragment stage")).shader.expect("prepared");
    let mut eight = plain_settings();
    eight.samples = 8;
    told.apart("prepared_fragment_variant", "settings.samples", &fragment_view(&sampling, plain_settings(), &[], &[]), &fragment_view(&sampling, eight, &[], &[]));
    let fetch_program = compiled(compiler, [Some(OLD_VERTEX_SOURCE), Some(FETCHING_FRAGMENT_SOURCE), None, None, None, None]);
    let fetching = compiler.received_fragment_prepare(fetch_program.fragment.expect("a fragment stage")).shader.expect("prepared");
    let mut other_unit = plain_settings();
    other_unit.fetch_unit = 3;
    told.apart("prepared_fragment_variant", "settings.fetch_unit", &fragment_view(&fetching, plain_settings(), &[], &[]), &fragment_view(&fetching, other_unit, &[], &[]));
    let mut multisampled = plain_settings();
    multisampled.fetch_multisampled = true;
    told.apart("prepared_fragment_variant", "settings.fetch_multisampled", &fragment_view(&fetching, plain_settings(), &[], &[]), &fragment_view(&fetching, multisampled, &[], &[]));
    // The swizzles: the picture at unit 0, swizzled or not, at its unit or another.
    let turned = [constants::SWIZZLE_Z, constants::SWIZZLE_Y, constants::SWIZZLE_X, constants::SWIZZLE_W].map(|value| u8::try_from(value).unwrap_or(0));
    let same = [constants::SWIZZLE_X, constants::SWIZZLE_Y, constants::SWIZZLE_Z, constants::SWIZZLE_W].map(|value| u8::try_from(value).unwrap_or(0));
    let swizzled = |unit: u32, swizzle: [u8; 4]| fragment_view(&fragment_prepared, plain_settings(), &[TextureSwizzle { unit, swizzle }], &[]);
    told.apart("prepared_fragment_variant", "swizzles[].unit", &swizzled(0, turned), &swizzled(7, turned));
    told.apart("prepared_fragment_variant", "swizzles[].swizzle", &swizzled(0, same), &swizzled(0, turned));
    // The samplers: the integer texture `counts` at unit 1, sampled nearest.
    let clamp = u8::try_from(constants::WRAP_CLAMP_TO_EDGE).unwrap_or(0);
    let repeat = u8::try_from(constants::WRAP_REPEAT).unwrap_or(0);
    let sampler = NearestSampler { unit: 1, wrap: [clamp; 3], mipmapped: true, min_lod: 0.0, max_lod: 4.0, border: [0; 4] };
    let sampled = |sampler: NearestSampler| fragment_view(&fragment_prepared, plain_settings(), &[], &[sampler]);
    told.apart("prepared_fragment_variant", "samplers[].unit", &sampled(sampler.clone()), &sampled(NearestSampler { unit: 6, ..sampler.clone() }));
    told.apart("prepared_fragment_variant", "samplers[].wrap", &sampled(sampler.clone()), &sampled(NearestSampler { wrap: [repeat; 3], ..sampler.clone() }));
    told.apart("prepared_fragment_variant", "samplers[].mipmapped", &sampled(sampler.clone()), &sampled(NearestSampler { mipmapped: false, ..sampler.clone() }));
    told.apart("prepared_fragment_variant", "samplers[].min_lod", &sampled(sampler.clone()), &sampled(NearestSampler { min_lod: 2.0, ..sampler.clone() }));
    told.apart("prepared_fragment_variant", "samplers[].max_lod", &sampled(sampler.clone()), &sampled(NearestSampler { max_lod: 1.0, ..sampler.clone() }));
    told.apart("prepared_fragment_variant", "samplers[].border", &sampled(sampler.clone()), &sampled(NearestSampler { border: [1, 2, 3, 4], ..sampler.clone() }));
    // The other stages' variants.
    let compute_program = compiled(compiler, [None, None, Some(COMPUTE_SOURCE), None, None, None]);
    let compute_prepared = compiler.received_compute_prepare(compute_program.compute.expect("a compute stage")).shader.expect("prepared");
    let wide_program = compiled(compiler, [None, None, Some(WIDE_COMPUTE_SOURCE), None, None, None]);
    let wide_prepared = compiler.received_compute_prepare(wide_program.compute.expect("a compute stage")).shader.expect("prepared");
    told.apart("prepared_compute_variant", "shader", &plain(compiler.prepared_compute_variant(&compute_prepared, plain_settings(), &[], &[])), &plain(compiler.prepared_compute_variant(&wide_prepared, plain_settings(), &[], &[])));
    settings_told(compiler, &mut told, "prepared_compute_variant", &compute_prepared, M::prepared_compute_variant, false, true, 0);
    let geometry_program = compiled(compiler, [Some(POINT_VERTEX_SOURCE), Some(SHADED_FRAGMENT_SOURCE), None, Some(POINT_GEOMETRY_SOURCE), None, None]);
    let geometry_prepared = compiler.received_geometry_prepare(geometry_program.geometry.expect("a geometry stage")).shader.expect("prepared");
    let one_program = compiled(compiler, [Some(POINT_VERTEX_SOURCE), Some(SHADED_FRAGMENT_SOURCE), None, Some(ONE_POINT_GEOMETRY_SOURCE), None, None]);
    let one_prepared = compiler.received_geometry_prepare(one_program.geometry.expect("a geometry stage")).shader.expect("prepared");
    told.apart("prepared_geometry_variant", "shader", &plain(compiler.prepared_geometry_variant(&geometry_prepared, plain_settings(), &[], &[])), &plain(compiler.prepared_geometry_variant(&one_prepared, plain_settings(), &[], &[])));
    settings_told(compiler, &mut told, "prepared_geometry_variant", &geometry_prepared, M::prepared_geometry_variant, true, false, 0);
    let tess = |control: &'static str, evaluation: &'static str| compiled(compiler, [Some(POINT_VERTEX_SOURCE), Some(SHADED_FRAGMENT_SOURCE), None, None, Some(control), Some(evaluation)]);
    let (first, second) = (tess(CONTROL_SOURCE, EVALUATION_SOURCE), tess(OTHER_CONTROL_SOURCE, OTHER_EVALUATION_SOURCE));
    let control = compiler.received_tess_control_prepare(first.tess_control.expect("a control stage")).shader.expect("prepared");
    let other_control = compiler.received_tess_control_prepare(second.tess_control.expect("a control stage")).shader.expect("prepared");
    let evaluation = compiler.received_tess_evaluation_prepare(first.tess_evaluation.expect("an evaluation stage")).shader.expect("prepared");
    let other_evaluation = compiler.received_tess_evaluation_prepare(second.tess_evaluation.expect("an evaluation stage")).shader.expect("prepared");
    let tessellated = |form: VariantForm<M::Variant>| variant_view(compiler, form, CONTROL_POINTS);
    told.apart("prepared_tess_control_variant", "shader", &tessellated(compiler.prepared_tess_control_variant(&control, plain_settings(), &[], &[])), &tessellated(compiler.prepared_tess_control_variant(&other_control, plain_settings(), &[], &[])));
    told.apart("prepared_tess_evaluation_variant", "shader", &tessellated(compiler.prepared_tess_evaluation_variant(&evaluation, plain_settings(), &[], &[])), &tessellated(compiler.prepared_tess_evaluation_variant(&other_evaluation, plain_settings(), &[], &[])));
    settings_told(compiler, &mut told, "prepared_tess_evaluation_variant", &evaluation, M::prepared_tess_evaluation_variant, true, false, CONTROL_POINTS);
    // variant_flatten: its variant (two programs) and the control points a tessellation program takes.
    let flattened = |points_in: u32| compiler.prepared_tess_control_variant(&control, plain_settings(), &[], &[]).shader.and_then(|variant| compiler.variant_flatten(variant, points_in));
    told.apart("variant_flatten", "points_in", &flattened(CONTROL_POINTS), &flattened(OTHER_CONTROL_POINTS));
    told.apart("variant_flatten", "taken", &flattened(CONTROL_POINTS), &compiler.prepared_tess_control_variant(&other_control, plain_settings(), &[], &[]).shader.and_then(|variant| compiler.variant_flatten(variant, CONTROL_POINTS)));
    // Points as squares: the slot and the largest size, the block a geometry program's size is read from; the made
    // programs told apart by their keys.
    let square_keys = |squares: Squares<M::Made>| (squares.kind, squares.before.and_then(|made| compiler.made_key(&made)), squares.geometry.and_then(|made| compiler.made_key(&made)));
    told.apart("prepared_vertex_points_as_squares", "vs", &square_keys(compiler.prepared_vertex_points_as_squares(&vertex_prepared, 1, 64.0)), &square_keys(compiler.prepared_vertex_points_as_squares(&old_vertex, 1, 64.0)));
    told.apart("prepared_vertex_points_as_squares", "at", &square_keys(compiler.prepared_vertex_points_as_squares(&vertex_prepared, 1, 64.0)), &square_keys(compiler.prepared_vertex_points_as_squares(&vertex_prepared, 2, 64.0)));
    told.apart("prepared_vertex_points_as_squares", "largest", &square_keys(compiler.prepared_vertex_points_as_squares(&vertex_prepared, 1, 64.0)), &square_keys(compiler.prepared_vertex_points_as_squares(&vertex_prepared, 1, 8.0)));
    told.apart("prepared_tess_evaluation_points_as_squares", "vs", &square_keys(compiler.prepared_tess_evaluation_points_as_squares(&evaluation, 1, 64.0)), &square_keys(compiler.prepared_tess_evaluation_points_as_squares(&other_evaluation, 1, 64.0)));
    told.apart("prepared_tess_evaluation_points_as_squares", "at", &square_keys(compiler.prepared_tess_evaluation_points_as_squares(&evaluation, 1, 64.0)), &square_keys(compiler.prepared_tess_evaluation_points_as_squares(&evaluation, 2, 64.0)));
    told.apart("prepared_tess_evaluation_points_as_squares", "largest", &square_keys(compiler.prepared_tess_evaluation_points_as_squares(&evaluation, 1, 64.0)), &square_keys(compiler.prepared_tess_evaluation_points_as_squares(&evaluation, 1, 8.0)));
    told.apart("prepared_geometry_points_as_squares", "gs", &square_keys(compiler.prepared_geometry_points_as_squares(&geometry_prepared, 1, 64.0, 0)), &square_keys(compiler.prepared_geometry_points_as_squares(&one_prepared, 1, 64.0, 0)));
    told.apart("prepared_geometry_points_as_squares", "at", &square_keys(compiler.prepared_geometry_points_as_squares(&geometry_prepared, 1, 64.0, 0)), &square_keys(compiler.prepared_geometry_points_as_squares(&geometry_prepared, 2, 64.0, 0)));
    told.apart("prepared_geometry_points_as_squares", "largest", &square_keys(compiler.prepared_geometry_points_as_squares(&geometry_prepared, 1, 64.0, 0)), &square_keys(compiler.prepared_geometry_points_as_squares(&geometry_prepared, 1, 8.0, 0)));
    told.apart("prepared_geometry_points_as_squares", "block", &square_keys(compiler.prepared_geometry_points_as_squares(&geometry_prepared, 1, 64.0, 0)), &square_keys(compiler.prepared_geometry_points_as_squares(&geometry_prepared, 1, 64.0, 1)));
    // The made programs: the vertex program's squares and the geometry program's (which names a layer).
    let vertex_squares = compiler.prepared_vertex_points_as_squares(&vertex_prepared, 1, 64.0).geometry.expect("the vertex program's squares");
    let geometry_squares = compiler.prepared_geometry_points_as_squares(&geometry_prepared, 1, 64.0, 0).geometry.expect("the geometry program's squares");
    told.apart("made_key", "shader", &compiler.made_key(&vertex_squares), &compiler.made_key(&geometry_squares));
    told.apart("made_named_layer_location", "shader", &compiler.made_named_layer_location(&vertex_squares), &compiler.made_named_layer_location(&geometry_squares));
    told.apart("made_variant", "shader", &plain(compiler.made_variant(&vertex_squares, plain_settings(), &[], &[])), &plain(compiler.made_variant(&geometry_squares, plain_settings(), &[], &[])));
    settings_told(compiler, &mut told, "made_variant", &vertex_squares, M::made_variant, true, true, 0);
    let missed: Vec<String> = told.0.iter().filter(|(_, _, apart, _)| !apart).map(|(method, argument, _, detail)| format!("{method} {argument} ({detail})")).collect();
    assert!(missed.is_empty(), "arguments whose two values gave one result: {missed:?}");
}

/// Asserts that each row of a table (its `names`) is its own: no name twice, so that no row is a copy of another and no
/// method or field the table is for goes untried.
pub fn each_row_its_own<'a>(names: impl Iterator<Item = &'a str>, table: &str) {
    let names: Vec<&str> = names.collect();
    let distinct: std::collections::BTreeSet<&str> = names.iter().copied().collect();
    assert_eq!(distinct.len(), names.len(), "each row of {table} its own: {names:?}");
}

/// The name the test harness gives the test `name` of the module `module` (its path without the crate's name).
pub fn test_name(module: &str, name: &str) -> String {
    match module.split_once("::") {
        Some((_, inner)) => format!("{inner}::{name}"),
        None => name.to_string(),
    }
}

/// What a test's own process prints, with the test's name, once its body returned.
const HELD: &str = "OWN PROCESS HELD";

/// How long a test's own process may run where WCONTAINERS_TEST_SECONDS names no other time: far past the longest test's
/// time on the rented machine (the fuzzing's, under AddressSanitizer).
const TEST_SECONDS: u64 = 600;

/// The variable naming the seconds a test's own process may run.
const TEST_SECONDS_VARIABLE: &str = "WCONTAINERS_TEST_SECONDS";

/// The time limit of a test's own process: the seconds TEST_SECONDS_VARIABLE names, else TEST_SECONDS.
fn limit() -> std::time::Duration {
    std::time::Duration::from_secs(given(TEST_SECONDS_VARIABLE, TEST_SECONDS))
}

/// Runs the test `name` in a process of its own (the test binary again, told to run that test alone), ended with every
/// process it started at its time limit, whose failure of any kind (a panic, a process ended by the C side, memory left
/// when it ends under LeakSanitizer, no end within its time) fails the test of that name here, with what the process
/// wrote. In that process, `body` runs and HELD is printed after it.
///
/// # Panics
///
/// When the process cannot be started or does not end successfully having printed HELD (a name no test has runs
/// nothing and prints nothing).
pub fn in_own_process(name: &str, body: impl FnOnce()) {
    let mark = format!("{HELD} {name}");
    if own_process::started_for(name) {
        body();
        println!("{mark}");
        return;
    }
    own_process::held(name, &[], &mark, limit());
}

/// `refused_in_own_process`, where the panic of the suite's `file` must also say `message`: the lie refused by the one
/// statement it breaks, not by another after it.
pub fn refused_saying(name: &str, file: &str, message: &str, body: impl FnOnce()) {
    let mark = format!("{HELD} {name}");
    if own_process::started_for(name) {
        body();
        println!("{mark}");
        return;
    }
    match own_process::held_alone(name, &[], &mark, limit()) {
        Ok(_) => panic!("{name}: the lie was not refused"),
        Err(problem) => assert!(
            problem.contains(&format!("panicked at crates/mesa-compiler/conformance/{file}:")) && problem.contains(message),
            "{name}: refused by a panic of conformance/{file} saying {message:?}: {problem}"
        ),
    }
}

/// Runs the test `name` in a process of its own, which must end by a panic of the suite's own file `file` (the suite
/// function refusing a lie, not the process ending another way). In that process, `body` runs and HELD is printed after
/// it.
///
/// # Panics
///
/// When the process cannot be started, ends successfully having printed HELD, or ends other than by a panic in `file`.
pub fn refused_in_own_process(name: &str, file: &str, body: impl FnOnce()) {
    let mark = format!("{HELD} {name}");
    if own_process::started_for(name) {
        body();
        println!("{mark}");
        return;
    }
    match own_process::held_alone(name, &[], &mark, limit()) {
        Ok(_) => panic!("{name}: the lie was not refused"),
        Err(problem) => assert!(problem.contains(&format!("panicked at crates/mesa-compiler/conformance/{file}:")), "{name}: refused by a panic of conformance/{file}: {problem}"),
    }
}

#[macro_export]
macro_rules! tests {
    ($value:expr) => {
        #[test]
        fn compiles_and_reads_back() {
            $crate::in_own_process(&$crate::test_name(module_path!(), stringify!(compiles_and_reads_back)), || $crate::compiles_and_reads_back($value));
        }

        #[test]
        fn refuses_what_is_not_a_program() {
            $crate::in_own_process(&$crate::test_name(module_path!(), stringify!(refuses_what_is_not_a_program)), || $crate::refuses_what_is_not_a_program($value));
        }

        #[test]
        fn every_method_is_called() {
            $crate::in_own_process(&$crate::test_name(module_path!(), stringify!(every_method_is_called)), || $crate::every_method_is_called($value));
        }

        #[test]
        fn every_argument_tells() {
            $crate::in_own_process(&$crate::test_name(module_path!(), stringify!(every_argument_tells)), || $crate::every_argument_tells($value));
        }

        #[test]
        fn transforms_right() {
            $crate::in_own_process(&$crate::test_name(module_path!(), stringify!(transforms_right)), || $crate::transforms_right($value));
        }

        #[test]
        fn samplers_right() {
            $crate::in_own_process(&$crate::test_name(module_path!(), stringify!(samplers_right)), || $crate::samplers_right($value));
        }

        #[test]
        fn bindings_right() {
            $crate::in_own_process(&$crate::test_name(module_path!(), stringify!(bindings_right)), || $crate::bindings_right($value));
        }

        #[test]
        fn squares_right() {
            $crate::in_own_process(&$crate::test_name(module_path!(), stringify!(squares_right)), || $crate::squares_right($value));
        }

        #[test]
        fn declarations_right() {
            $crate::in_own_process(&$crate::test_name(module_path!(), stringify!(declarations_right)), || $crate::declarations_right($value));
        }

        #[test]
        fn program_facts_right() {
            $crate::in_own_process(&$crate::test_name(module_path!(), stringify!(program_facts_right)), || $crate::program_facts_right($value));
        }

        #[test]
        fn declared_kinds_right() {
            $crate::in_own_process(&$crate::test_name(module_path!(), stringify!(declared_kinds_right)), || $crate::declared_kinds_right($value));
        }

        #[test]
        fn stage_values_right() {
            $crate::in_own_process(&$crate::test_name(module_path!(), stringify!(stage_values_right)), || $crate::stage_values_right($value));
        }

        #[test]
        fn prepared_facts_right() {
            $crate::in_own_process(&$crate::test_name(module_path!(), stringify!(prepared_facts_right)), || $crate::prepared_facts_right($value));
        }

        #[test]
        fn flat_layout_right() {
            $crate::in_own_process(&$crate::test_name(module_path!(), stringify!(flat_layout_right)), || $crate::flat_layout_right($value));
        }

        #[test]
        fn names_right() {
            $crate::in_own_process(&$crate::test_name(module_path!(), stringify!(names_right)), || $crate::names_right($value));
        }

        #[test]
        fn invariance_right() {
            $crate::in_own_process(&$crate::test_name(module_path!(), stringify!(invariance_right)), || $crate::invariance_right($value));
        }

        #[test]
        fn stream_and_blend_limits_right() {
            $crate::in_own_process(&$crate::test_name(module_path!(), stringify!(stream_and_blend_limits_right)), || $crate::stream_and_blend_limits_right($value));
        }

        #[test]
        fn binding_strides_right() {
            $crate::in_own_process(&$crate::test_name(module_path!(), stringify!(binding_strides_right)), || $crate::binding_strides_right($value));
        }

        #[test]
        fn squares_sized_right() {
            $crate::in_own_process(&$crate::test_name(module_path!(), stringify!(squares_sized_right)), || $crate::squares_sized_right($value));
        }


        #[test]
        fn fuzz_from_the_environment() {
            $crate::in_own_process(&$crate::test_name(module_path!(), stringify!(fuzz_from_the_environment)), || $crate::fuzz_from_the_environment($value));
        }

        #[test]
        fn transforms_right_refuses_a_lie() {
            $crate::refused_in_own_process(&$crate::test_name(module_path!(), stringify!(transforms_right_refuses_a_lie)), "right.rs", || $crate::transforms_right($crate::lies::Lying::telling($value, $crate::lies::Lie::FlipIgnored)));
        }

        #[test]
        fn samplers_right_refuses_a_lie() {
            $crate::refused_in_own_process(&$crate::test_name(module_path!(), stringify!(samplers_right_refuses_a_lie)), "right.rs", || $crate::samplers_right($crate::lies::Lying::telling($value, $crate::lies::Lie::SamplersDropped)));
        }

        #[test]
        fn bindings_right_refuses_a_lie() {
            $crate::refused_in_own_process(&$crate::test_name(module_path!(), stringify!(bindings_right_refuses_a_lie)), "right.rs", || $crate::bindings_right($crate::lies::Lying::telling($value, $crate::lies::Lie::BindingsMoved)));
        }

        #[test]
        fn squares_right_refuses_a_lie() {
            $crate::refused_in_own_process(&$crate::test_name(module_path!(), stringify!(squares_right_refuses_a_lie)), "right.rs", || $crate::squares_right($crate::lies::Lying::telling($value, $crate::lies::Lie::SquaresSlotMoved)));
        }

        #[test]
        fn declarations_right_refuses_a_lie() {
            $crate::refused_in_own_process(&$crate::test_name(module_path!(), stringify!(declarations_right_refuses_a_lie)), "right.rs", || $crate::declarations_right($crate::lies::Lying::telling($value, $crate::lies::Lie::InvocationsOneMore)));
        }

        #[test]
        fn program_facts_right_refuses_a_lie() {
            $crate::refused_in_own_process(&$crate::test_name(module_path!(), stringify!(program_facts_right_refuses_a_lie)), "right.rs", || $crate::program_facts_right($crate::lies::Lying::telling($value, $crate::lies::Lie::WorkgroupTurned)));
        }

        #[test]
        fn declared_kinds_right_refuses_a_lie() {
            $crate::refused_in_own_process(&$crate::test_name(module_path!(), stringify!(declared_kinds_right_refuses_a_lie)), "right.rs", || $crate::declared_kinds_right($crate::lies::Lying::telling($value, $crate::lies::Lie::FloatFormatsSwapped)));
        }

        #[test]
        fn stage_values_right_refuses_a_lie() {
            $crate::refused_in_own_process(&$crate::test_name(module_path!(), stringify!(stage_values_right_refuses_a_lie)), "read_out.rs", || $crate::stage_values_right($crate::lies::Lying::telling($value, $crate::lies::Lie::StageValuesUnreadable)));
        }

        #[test]
        fn invariance_right_refuses_a_lie() {
            $crate::refused_in_own_process(&$crate::test_name(module_path!(), stringify!(invariance_right_refuses_a_lie)), "read_out.rs", || $crate::invariance_right($crate::lies::Lying::telling($value, $crate::lies::Lie::EveryOutputInvariant)));
        }

        #[test]
        fn stream_and_blend_limits_right_refuses_a_lie() {
            $crate::refused_in_own_process(&$crate::test_name(module_path!(), stringify!(stream_and_blend_limits_right_refuses_a_lie)), "read_out.rs", || $crate::stream_and_blend_limits_right($crate::lies::Lying::telling($value, $crate::lies::Lie::StrideGrown)));
        }

        #[test]
        fn prepared_facts_right_refuses_a_lie() {
            $crate::refused_in_own_process(&$crate::test_name(module_path!(), stringify!(prepared_facts_right_refuses_a_lie)), "read_out.rs", || $crate::prepared_facts_right($crate::lies::Lying::telling($value, $crate::lies::Lie::PointsTurned)));
        }

        #[test]
        fn names_right_refuses_a_lie() {
            $crate::refused_in_own_process(&$crate::test_name(module_path!(), stringify!(names_right_refuses_a_lie)), "read_out.rs", || $crate::names_right($crate::lies::Lying::telling($value, $crate::lies::Lie::NamesMoved)));
        }

        #[test]
        fn binding_strides_right_refuses_a_lie() {
            $crate::refused_in_own_process(&$crate::test_name(module_path!(), stringify!(binding_strides_right_refuses_a_lie)), "read_out.rs", || $crate::binding_strides_right($crate::lies::Lying::telling($value, $crate::lies::Lie::StridesGrown)));
        }

        #[test]
        fn squares_sized_right_refuses_a_lie() {
            $crate::refused_in_own_process(&$crate::test_name(module_path!(), stringify!(squares_sized_right_refuses_a_lie)), "read_out.rs", || $crate::squares_sized_right($crate::lies::Lying::telling($value, $crate::lies::Lie::SizedTurned)));
        }

        #[test]
        fn flat_layout_right_refuses_a_lie() {
            $crate::refused_in_own_process(&$crate::test_name(module_path!(), stringify!(flat_layout_right_refuses_a_lie)), "read_out.rs", || $crate::flat_layout_right($crate::lies::Lying::telling($value, $crate::lies::Lie::ImageAccessSwapped)));
        }
        #[test]
        fn compiles_and_reads_back_refuses_a_lie() {
            $crate::refused_in_own_process(&$crate::test_name(module_path!(), stringify!(compiles_and_reads_back_refuses_a_lie)), "suite.rs", || $crate::compiles_and_reads_back($crate::lies::Lying::telling($value, $crate::lies::Lie::VariantUnmade)));
        }
        #[test]
        fn refuses_what_is_not_a_program_refuses_a_lie() {
            $crate::refused_in_own_process(&$crate::test_name(module_path!(), stringify!(refuses_what_is_not_a_program_refuses_a_lie)), "suite.rs", || $crate::refuses_what_is_not_a_program($crate::lies::Lying::telling($value, $crate::lies::Lie::LogEmptied)));
        }
        #[test]
        fn every_method_is_called_refuses_a_lie() {
            $crate::refused_in_own_process(&$crate::test_name(module_path!(), stringify!(every_method_is_called_refuses_a_lie)), "suite.rs", || $crate::every_method_is_called($crate::lies::Lying::telling($value, $crate::lies::Lie::MadeKeyNone)));
        }
        #[test]
        fn every_argument_tells_refuses_a_lie() {
            $crate::refused_in_own_process(&$crate::test_name(module_path!(), stringify!(every_argument_tells_refuses_a_lie)), "suite.rs", || $crate::every_argument_tells($crate::lies::Lying::telling($value, $crate::lies::Lie::SetIgnored)));
        }
        #[test]
        fn samplers_right_refuses_swizzles_dropped() {
            $crate::refused_in_own_process(&$crate::test_name(module_path!(), stringify!(samplers_right_refuses_swizzles_dropped)), "right.rs", || $crate::samplers_right($crate::lies::Lying::telling($value, $crate::lies::Lie::SwizzlesDropped)));
        }
        #[test]
        fn binding_strides_right_refuses_bindings_at_the_draws_set() {
            $crate::refused_in_own_process(&$crate::test_name(module_path!(), stringify!(binding_strides_right_refuses_bindings_at_the_draws_set)), "read_out.rs", || $crate::binding_strides_right($crate::lies::Lying::telling($value, $crate::lies::Lie::BindingsAtDrawSet)));
        }
        #[test]
        fn flat_layout_right_refuses_a_value_past_values() {
            $crate::refused_in_own_process(&$crate::test_name(module_path!(), stringify!(flat_layout_right_refuses_a_value_past_values)), "read_out.rs", || $crate::flat_layout_right($crate::lies::Lying::telling($value, $crate::lies::Lie::DefPastValues)));
        }
        #[test]
        fn flat_layout_right_refuses_a_source_past_values() {
            $crate::refused_in_own_process(&$crate::test_name(module_path!(), stringify!(flat_layout_right_refuses_a_source_past_values)), "read_out.rs", || $crate::flat_layout_right($crate::lies::Lying::telling($value, $crate::lies::Lie::SourcePastValues)));
        }
        #[test]
        fn flat_layout_right_refuses_narrowed_types() {
            $crate::refused_saying(&$crate::test_name(module_path!(), stringify!(flat_layout_right_refuses_narrowed_types)), "read_out.rs", "a 32-bit vector or scalar's bits and columns", || $crate::flat_layout_right($crate::lies::Lying::telling($value, $crate::lies::Lie::TypesNarrowed)));
        }
        #[test]
        fn compiles_and_reads_back_refuses_pass_through_dropped() {
            $crate::refused_in_own_process(&$crate::test_name(module_path!(), stringify!(compiles_and_reads_back_refuses_pass_through_dropped)), "suite.rs", || $crate::compiles_and_reads_back($crate::lies::Lying::telling($value, $crate::lies::Lie::PassThroughDropped)));
        }
        #[test]
        fn declared_kinds_right_refuses_textures_layered() {
            $crate::refused_saying(&$crate::test_name(module_path!(), stringify!(declared_kinds_right_refuses_textures_layered)), "right.rs", "no texture of layers", || $crate::declared_kinds_right($crate::lies::Lying::telling($value, $crate::lies::Lie::TexturesLayered)));
        }
        #[test]
        fn declared_kinds_right_refuses_textures_compared() {
            $crate::refused_saying(&$crate::test_name(module_path!(), stringify!(declared_kinds_right_refuses_textures_compared)), "right.rs", "no texture compared", || $crate::declared_kinds_right($crate::lies::Lying::telling($value, $crate::lies::Lie::TexturesCompared)));
        }
        #[test]
        fn stage_values_right_refuses_variables_patched() {
            $crate::refused_saying(&$crate::test_name(module_path!(), stringify!(stage_values_right_refuses_variables_patched)), "read_out.rs", "no patch value", || $crate::stage_values_right($crate::lies::Lying::telling($value, $crate::lies::Lie::VariablesPatched)));
        }
        #[test]
        fn stage_values_right_refuses_variables_streamed() {
            $crate::refused_saying(&$crate::test_name(module_path!(), stringify!(stage_values_right_refuses_variables_streamed)), "read_out.rs", "no stream", || $crate::stage_values_right($crate::lies::Lying::telling($value, $crate::lies::Lie::VariablesStreamed)));
        }
        #[test]
        fn stage_values_right_refuses_variables_blend_sourced() {
            $crate::refused_saying(&$crate::test_name(module_path!(), stringify!(stage_values_right_refuses_variables_blend_sourced)), "read_out.rs", "no blend source", || $crate::stage_values_right($crate::lies::Lying::telling($value, $crate::lies::Lie::VariablesBlendSourced)));
        }
        #[test]
        fn binding_strides_right_refuses_common_set_moved() {
            $crate::refused_saying(&$crate::test_name(module_path!(), stringify!(binding_strides_right_refuses_common_set_moved)), "read_out.rs", "every binding at the set the program declares", || $crate::binding_strides_right($crate::lies::Lying::telling($value, $crate::lies::Lie::CommonSetMoved)));
        }
        #[test]
        fn flat_layout_right_refuses_operations_narrowed() {
            $crate::refused_saying(&$crate::test_name(module_path!(), stringify!(flat_layout_right_refuses_operations_narrowed)), "read_out.rs", "every operation's value of 32 bits", || $crate::flat_layout_right($crate::lies::Lying::telling($value, $crate::lies::Lie::OperationsNarrowed)));
        }
        #[test]
        fn flat_layout_right_refuses_operations_of_one_bit() {
            $crate::refused_saying(&$crate::test_name(module_path!(), stringify!(flat_layout_right_refuses_operations_of_one_bit)), "read_out.rs", "every operation's value of 32 bits", || $crate::flat_layout_right($crate::lies::Lying::telling($value, $crate::lies::Lie::OperationsOfOneBit)));
        }
        #[test]
        fn fuzz_from_the_environment_refuses_a_lie() {
            $crate::refused_in_own_process(&$crate::test_name(module_path!(), stringify!(fuzz_from_the_environment_refuses_a_lie)), "suite.rs", || $crate::fuzz_from_the_environment($crate::lies::Lying::telling($value, $crate::lies::Lie::MadeKeyNone)));
        }
    };
}

#[cfg(test)]
mod own_process_tests {
    /// In the test `name`'s own process, `run` runs as it is; here, `run` runs and what it panicked with is returned (empty
    /// where it did not panic).
    fn panicked_with(name: &str, run: impl FnOnce() + std::panic::UnwindSafe) -> Option<String> {
        if crate::own_process::started_for(name) {
            run();
            return None;
        }
        Some(match std::panic::catch_unwind(run) {
            Ok(()) => String::new(),
            Err(payload) => payload.downcast_ref::<String>().cloned().or_else(|| payload.downcast_ref::<&str>().map(|text| (*text).to_string())).unwrap_or_default(),
        })
    }

    /// A body that passes in its own process: the test of that name passes.
    #[test]
    fn a_passing_body_passes() {
        crate::in_own_process(&crate::test_name(module_path!(), "a_passing_body_passes"), || {});
    }

    /// A body that panics in its own process fails the test of that name.
    #[test]
    fn a_panicking_body_fails() {
        let name = crate::test_name(module_path!(), "a_panicking_body_fails");
        if let Some(panicked) = panicked_with(&name, || crate::in_own_process(&name, || panic!("the body panicked"))) {
            assert!(panicked.contains("its process failed") && panicked.contains("the body panicked"), "{panicked:?}");
        }
    }

    /// A name no test has (as a typo in `tests!`'s names would give): the process runs no test and ends successfully,
    /// which does not pass for the test of that name, nor for a refusal of that name.
    #[test]
    fn a_name_no_test_has_fails() {
        let name = crate::test_name(module_path!(), "a_test_of_no_such_name");
        let passed = panicked_with(&name, || crate::in_own_process(&name, || {}));
        assert!(passed.is_some_and(|panicked| panicked.contains("did not print")), "a passing body under a wrong name");
        let refused = panicked_with(&name, || crate::refused_in_own_process(&name, "suite.rs", || panic!("the body panicked")));
        assert!(refused.is_some_and(|panicked| panicked.contains("refused by a panic of conformance/suite.rs")), "a refusal under a wrong name");
    }

    /// A lie that is not refused (a body that passes) fails the refusal's test.
    #[test]
    fn a_lie_not_refused_fails() {
        let name = crate::test_name(module_path!(), "a_lie_not_refused_fails");
        if let Some(panicked) = panicked_with(&name, || crate::refused_in_own_process(&name, "suite.rs", || {})) {
            assert!(panicked.contains("the lie was not refused"), "{panicked:?}");
        }
    }

    /// A body that panics, but not in the file named, is not the refusal asked for.
    #[test]
    fn a_refusal_elsewhere_fails() {
        let name = crate::test_name(module_path!(), "a_refusal_elsewhere_fails");
        if let Some(panicked) = panicked_with(&name, || crate::refused_in_own_process(&name, "right.rs", || panic!("the body panicked"))) {
            assert!(panicked.contains("refused by a panic of conformance/right.rs"), "{panicked:?}");
        }
    }

    /// A body that panics in the file named is the refusal asked for.
    #[test]
    fn a_refusal_in_the_file_passes() {
        crate::refused_in_own_process(&crate::test_name(module_path!(), "a_refusal_in_the_file_passes"), "suite.rs", || panic!("the body panicked"));
    }

    /// A refusal in the file named, saying the message asked for, passes `refused_saying`.
    #[test]
    fn a_refusal_saying_its_message_passes() {
        crate::refused_saying(&crate::test_name(module_path!(), "a_refusal_saying_its_message_passes"), "suite.rs", "the one statement", || panic!("the one statement broken"));
    }

    /// A refusal in the file named by another statement (another message) fails `refused_saying`.
    #[test]
    fn a_refusal_saying_another_message_fails() {
        let name = crate::test_name(module_path!(), "a_refusal_saying_another_message_fails");
        if let Some(panicked) = panicked_with(&name, || crate::refused_saying(&name, "suite.rs", "the one statement", || panic!("another statement broken"))) {
            assert!(panicked.contains("saying \"the one statement\""), "{panicked:?}");
        }
    }

    /// A refusal saying the message asked for, but by a panic of another file than the one named, fails
    /// `refused_saying`.
    #[test]
    fn a_refusal_saying_its_message_elsewhere_fails() {
        let name = crate::test_name(module_path!(), "a_refusal_saying_its_message_elsewhere_fails");
        if let Some(panicked) = panicked_with(&name, || crate::refused_saying(&name, "right.rs", "the one statement", || panic!("the one statement broken"))) {
            assert!(panicked.contains("refused by a panic of conformance/right.rs saying \"the one statement\""), "{panicked:?}");
        }
    }

    /// A lie not refused fails `refused_saying`.
    #[test]
    fn a_lie_not_refused_by_its_statement_fails() {
        let name = crate::test_name(module_path!(), "a_lie_not_refused_by_its_statement_fails");
        if let Some(panicked) = panicked_with(&name, || crate::refused_saying(&name, "suite.rs", "the one statement", || {})) {
            assert!(panicked.contains("the lie was not refused"), "{panicked:?}");
        }
    }
}

#[cfg(test)]
mod picks_tests {
    use super::{CHOICES, Calls, FLOATS, FUZZ_WALK_KINDS, Picks, STAGES};
    use std::time::Duration;
    use wcontainers_mesa_compiler::{NearestSampler, PositionTransform, SlotRange, TextureSwizzle, VariantSettings};

    /// Picks from exactly `numbers`.
    fn picks<const N: usize>(numbers: [u64; N]) -> Picks {
        Picks::from_numbers(numbers.into_iter())
    }

    /// Whether every number `picks` was given has been taken.
    fn spent(picks: &mut Picks) -> bool {
        picks.numbers.next().is_none()
    }

    /// The picks' numbers are SplitMix64's: from the state 0, its first four outputs as Vigna's reference
    /// (splitmix64.c) gives them.
    #[test]
    fn the_numbers_are_splitmix64s() {
        let mut picks = Picks::new(0);
        let first: [u64; 4] = std::array::from_fn(|_| picks.next());
        assert_eq!(first, [0xE220_A839_7B1D_CDAF, 0x6E78_9E6A_A1B9_65F4, 0x06C4_5D18_8009_454F, 0xF88B_B8A8_724C_81EC]);
    }

    /// The floats the calls pick from hold one of each kind a float argument can be: zero, a negative number, the
    /// largest finite number, infinity and not a number.
    #[test]
    fn the_floats_hold_each_kind() {
        assert!(FLOATS.contains(&0.0), "zero");
        assert!(FLOATS.iter().any(|float| float.is_finite() && *float < 0.0), "a negative number");
        assert!(FLOATS.contains(&f32::MAX), "the largest finite number");
        assert!(FLOATS.contains(&f32::INFINITY), "infinity");
        assert!(FLOATS.iter().any(|float| float.is_nan()), "not a number");
    }

    /// Each pick takes one number, its answer that number's remainder by the count of answers: 13 among 8 is 5, 7 among
    /// four values the fourth, 0 a yes and 1 a no.
    #[test]
    fn each_answer_is_a_numbers_remainder() {
        let mut picks = picks([13, 7, 0, 1, 9]);
        assert_eq!(picks.choose("samples", 8), 5);
        assert_eq!(picks.of("words changed", &[1, 2, 3, 4]), 4);
        assert!(picks.flag("flip y"));
        assert!(!picks.flag("half z"));
        assert_eq!(picks.below(4), 1);
        assert!(spent(&mut picks), "one number a pick");
    }

    /// A choice CHOICES does not name is refused.
    #[test]
    #[should_panic(expected = "the choice no such choice among 2 values, against CHOICES")]
    fn a_choice_choices_lacks_is_refused() {
        picks([0]).choose("no such choice", 2);
    }

    /// A choice made among another count of values than CHOICES gives it is refused, and so is one among a list of
    /// that count with two values alike.
    #[test]
    fn a_choice_among_another_count_is_refused() {
        let refused = |run: fn()| {
            let payload = std::panic::catch_unwind(run).err();
            payload.and_then(|payload| payload.downcast_ref::<String>().cloned()).unwrap_or_default()
        };
        assert!(refused(|| {
            let _ = picks([0]).choose("walk", 6);
        })
        .starts_with("assertion `left == right` failed: the choice walk among 6 values, against CHOICES"));
        assert!(refused(|| {
            let _ = picks([0]).of("words changed", &[1, 2, 3, 3]);
        })
        .starts_with("assertion `left == right` failed: the choice words changed among 3 values, against CHOICES"));
    }

    /// A choice is kept with every value it gave; one given only some of its values, and one never made, are told.
    #[test]
    fn a_choice_not_given_every_value_is_told() {
        let mut picks = picks([0, 1, 2, 3, 4, 5, 6, 7, 1, 0, 8]);
        assert_eq!(picks.unreached().len(), 47, "every choice unmade at first");
        for _ in 0..8 {
            picks.of("walk", &FUZZ_WALK_KINDS);
        }
        assert_eq!(picks.unreached().len(), 46, "a choice given every value is not told");
        picks.choose("flip y", 2);
        picks.of("variant flattened", &super::VARIANT_FLATTENED);
        picks.of("variant flattened", &super::VARIANT_FLATTENED);
        let told = picks.unreached();
        assert!(told.contains(&"flip y: 1 of 2 values".to_string()), "{told:?}");
        assert!(told.contains(&"variant flattened: 1 of 2 values".to_string()), "two places of one value are one value: {told:?}");
        assert!(told.contains(&"half z: never chosen".to_string()), "{told:?}");
        assert!(!told.iter().any(|line| line.starts_with("walk")), "{told:?}");
        assert!(spent(&mut picks), "eleven numbers taken");
    }

    /// The values a choice among `values` gives for the numbers 0 to `values.len() - 1`, as `Debug` writes them.
    fn answers<T: Copy + std::fmt::Debug>(name: &'static str, values: &[T]) -> Vec<String> {
        let count = u64::try_from(values.len()).expect("a count of 64 bits");
        let mut picks = Picks::from_numbers(0..count);
        values.iter().map(|_| format!("{:?}", picks.of(name, values))).collect()
    }

    /// Every list a choice picks from, answer by answer as each list's doc gives it: the numbers, sample counts,
    /// floats, bytes, lengths and slot counts the calls take; yes then no; one to four bits changed, one to three
    /// digits, the ten digits; a common form dropped once in three, a variant flattened but the first time in four; one
    /// or two draws of a made program, one to three of a stage; and the walks: four of changed SPIR-V, one of a module
    /// as it is, one of changed GLSL and two of a program as it is.
    #[test]
    fn every_list_answers_as_written() {
        assert_eq!(answers("set", &super::NUMBERS), ["0", "1", "2", "4", "31", "32", "64", "1000", "4294967295"]);
        assert_eq!(answers("samples", &super::SAMPLES), ["0", "1", "2", "3", "4", "8", "16", "4294967295"]);
        assert_eq!(answers("squares largest", &FLOATS), ["0.0", "1.0", "64.0", "-1.0", "3.4028235e38", "inf", "NaN"]);
        assert_eq!(answers("swizzle byte", &super::BYTES), ["0", "1", "3", "5", "6", "200", "255"]);
        assert_eq!(answers("swizzles length", &super::LENGTHS), ["0", "1", "4", "33", "300"]);
        assert_eq!(answers("range slots", &super::SLOTS), ["64", "16", "1", "0", "4294967295"]);
        assert_eq!(answers("flip y", &super::YES_OR_NO), ["true", "false"]);
        assert_eq!(answers("words changed", &super::FLIPS), ["1", "2", "3", "4"]);
        assert_eq!(answers("digits changed", &super::DIGIT_CHANGES), ["1", "2", "3"]);
        assert_eq!(answers("changed digit", &super::DIGITS), ["'0'", "'1'", "'2'", "'3'", "'4'", "'5'", "'6'", "'7'", "'8'", "'9'"]);
        assert_eq!(answers("common form dropped", &super::COMMON_FORM_DROPPED), ["true", "false", "false"]);
        assert_eq!(answers("variant flattened", &super::VARIANT_FLATTENED), ["false", "true", "true", "true"]);
        assert_eq!(answers("made draws", &super::MADE_DRAWS), ["1", "2"]);
        assert_eq!(answers("stage draws", &super::STAGE_DRAWS), ["1", "2", "3"]);
        let walks = ["ChangedSpirv", "ChangedSpirv", "ChangedSpirv", "ChangedSpirv", "Spirv", "ChangedGlsl", "Glsl", "Glsl"];
        assert_eq!(answers("walk", &FUZZ_WALK_KINDS), walks);
    }

    /// A case's seed is its round times 0x2545F4914F6CDD1D, wrapping, plus the case (worked by a separate script).
    #[test]
    fn a_cases_seed_is_its_rounds_spread_plus_the_case() {
        assert_eq!(super::case_seed(0, 5), 5);
        assert_eq!(super::case_seed(1, 0), 0x2545_F491_4F6C_DD1D);
        assert_eq!(super::case_seed(3, 2), 0x6FD1_DDB3_EE46_9759);
        assert_eq!(super::case_seed(u64::MAX, 1), 0xDABA_0B6E_B093_22E4);
    }

    /// The time limit of a test's own process: in a process given WCONTAINERS_TEST_SECONDS=7, 7 s; where no such
    /// variable is given (the suite's own runs), 600 s.
    #[test]
    fn the_limit_is_the_variables_else_600_seconds() {
        let name = crate::test_name(module_path!(), "the_limit_is_the_variables_else_600_seconds");
        let mark = format!("LIMIT HELD {name}");
        if crate::own_process::started_for(&name) {
            assert_eq!(super::limit(), Duration::from_secs(7));
            println!("{mark}");
            return;
        }
        crate::own_process::held(&name, &[(super::TEST_SECONDS_VARIABLE, "7")], &mark, Duration::from_secs(60));
        if std::env::var_os(super::TEST_SECONDS_VARIABLE).is_none() {
            assert_eq!(super::limit(), Duration::from_secs(600));
        }
    }

    /// SPIR-V words changed: the count of flips the first number picks (2 picks three), each at the word the next picks
    /// (its remainder by the count of words) and the bit the one after picks: bit 0 of word 1 (set: cleared), bit 31 of
    /// word 2 (clear: set), bit 1 of the last word (clear: set).
    #[test]
    fn the_changed_words_are_the_picked_flips() {
        let mut picks = picks([2, 5, 0, 2, 31, 3, 1]);
        let changed = super::changed_words(&[0x5555_5555; 4], &mut picks);
        assert_eq!(changed, [0x5555_5555, 0x5555_5554, 0xD555_5555, 0x5555_5557]);
        assert!(spent(&mut picks), "seven numbers taken");
    }

    /// GLSL changed: the count of changes the first number picks (2 picks three), each in the stage the next picks; in
    /// a stage with digits, the digit at the place the next picks (2: the third) becomes the digit the one after picks
    /// (7); a stage with no digits, or no source, is left as it is and takes no more numbers. The last stage's source is
    /// changed as any other's.
    #[test]
    fn the_changed_sources_are_the_picked_digits() {
        let mut sources = [None; STAGES];
        sources[0] = Some("v1 x22");
        sources[2] = Some("no digits");
        sources[5] = Some("e5");
        let mut picks = picks([2, 0, 2, 7, 2, 5, 0, 9]);
        let changed = super::changed_sources(sources, &mut picks);
        let mut expected = [None, None, None, None, None, None].map(|text: Option<&str>| text.map(str::to_string));
        expected[0] = Some("v1 x27".to_string());
        expected[2] = Some("no digits".to_string());
        expected[5] = Some("e9".to_string());
        assert_eq!(changed, expected);
        assert!(spent(&mut picks), "eight numbers taken");
    }

    /// The programs the walks pick from, by stage (vertex, fragment, compute, geometry, control, evaluation), as their
    /// doc lists them: the reference the walks' tests hold the program picked to.
    pub(super) fn stated_programs() -> [super::Sources<'static>; 7] {
        use super::{
            COMPUTE_SOURCE, CONTROL_SOURCE, EVALUATION_SOURCE, FRAGMENT_SOURCE, INTEGER_FRAGMENT_SOURCE, INTEGER_VERTEX_SOURCE, OLD_FRAGMENT_SOURCE, OLD_VERTEX_SOURCE, POINT_GEOMETRY_SOURCE,
            POINT_VERTEX_SOURCE, SHADED_FRAGMENT_SOURCE, STORING_VERTEX_SOURCE, VERTEX_SOURCE,
        };
        [
            [Some(VERTEX_SOURCE), Some(FRAGMENT_SOURCE), None, None, None, None],
            [None, None, Some(COMPUTE_SOURCE), None, None, None],
            [Some(OLD_VERTEX_SOURCE), Some(OLD_FRAGMENT_SOURCE), None, None, None, None],
            [Some(STORING_VERTEX_SOURCE), Some(OLD_FRAGMENT_SOURCE), None, None, None, None],
            [Some(INTEGER_VERTEX_SOURCE), Some(INTEGER_FRAGMENT_SOURCE), None, None, None, None],
            [Some(POINT_VERTEX_SOURCE), Some(SHADED_FRAGMENT_SOURCE), None, Some(POINT_GEOMETRY_SOURCE), None, None],
            [Some(POINT_VERTEX_SOURCE), Some(SHADED_FRAGMENT_SOURCE), None, None, Some(CONTROL_SOURCE), Some(EVALUATION_SOURCE)],
        ]
    }

    #[test]
    fn the_programs_are_their_sources() {
        assert_eq!(super::PROGRAMS, stated_programs());
    }

    /// The numbers the calls take, as NUMBERS' doc gives them (the reference the pickers' tests hold each value to).
    const STATED_NUMBERS: [u32; 9] = [0, 1, 2, 4, 31, 32, 64, 1000, u32::MAX];
    /// The sample counts, floats (as `Debug` writes them), bytes, lengths and slot counts, as their docs give them.
    const STATED_SAMPLES: [u32; 8] = [0, 1, 2, 3, 4, 8, 16, u32::MAX];
    const STATED_FLOATS: [&str; 7] = ["0.0", "1.0", "64.0", "-1.0", "3.4028235e38", "inf", "NaN"];
    const STATED_BYTES: [u8; 7] = [0, 1, 3, 5, 6, 200, u8::MAX];
    const STATED_LENGTHS: [usize; 5] = [0, 1, 4, 33, 300];
    const STATED_SLOTS: [u32; 5] = [64, 16, 1, 0, u32::MAX];

    /// Picks of exactly `numbers`, then of 0 for ever.
    pub(super) fn then_zeros(numbers: Vec<u64>) -> Picks {
        Picks::from_numbers(numbers.into_iter().chain(std::iter::repeat(0)))
    }

    /// A place below 64 bits.
    fn at(place: usize) -> u64 {
        u64::try_from(place).expect("a place of 64 bits")
    }

    /// The number that picks `value` from a list whose values are `stated`: its place there.
    fn place_in<T: PartialEq + std::fmt::Debug>(stated: &[T], value: &T) -> u64 {
        at(stated.iter().position(|listed| listed == value).unwrap_or_else(|| panic!("{value:?} is not among {stated:?}")))
    }

    /// The number that picks the number `value` (STATED_NUMBERS).
    pub(super) fn place_of_number(value: u32) -> u64 {
        place_in(&STATED_NUMBERS, &value)
    }

    /// The number that picks the float `value` (STATED_FLOATS, as `Debug` writes it).
    fn place_of_float(value: f32) -> u64 {
        place_in(&STATED_FLOATS, &format!("{value:?}").as_str())
    }

    /// The number a flag takes: 0 picks yes, 1 no (YES_OR_NO's doc).
    fn flag_number(value: bool) -> u64 {
        if value { 0 } else { 1 }
    }

    /// The numbers that pick `transform` (the walks' order, `Picks::transform`): yes to "none" where every flag is
    /// no, else no, then each flag in the order of the fields.
    pub(super) fn transform_numbers(transform: &PositionTransform) -> Vec<u64> {
        let each = [transform.flip_y, transform.half_z, transform.reverse_z, transform.fixed_point_size];
        if each == [false; 4] { vec![0] } else { std::iter::once(1).chain(each.map(flag_number)).collect() }
    }

    /// The numbers that pick `ranges`: the one first slot of those not zero (every one of them the same), then each
    /// range's "first slot zero" flag and its slots.
    pub(super) fn ranges_numbers(ranges: &[SlotRange; 4]) -> Vec<u64> {
        let firsts: std::collections::BTreeSet<u32> = ranges.iter().map(|range| range.first).filter(|first| *first != 0).collect();
        assert!(firsts.len() <= 1, "ranges of two first slots not zero are not picked: {ranges:?}");
        let first = firsts.first().copied().unwrap_or(0);
        std::iter::once(place_of_number(first)).chain(ranges.iter().flat_map(|range| [flag_number(range.first == 0), place_in(&STATED_SLOTS, &range.slots)])).collect()
    }

    /// The numbers that pick `settings`: its transform, then yes to "key transform same" where the key transform is
    /// the transform (else no, then the key transform), the fetch unit, both flags, the samples, the set, the ranges.
    pub(super) fn settings_numbers(settings: &VariantSettings) -> Vec<u64> {
        let key = if settings.key_transform == settings.transform { vec![0] } else { [vec![1], transform_numbers(&settings.key_transform)].concat() };
        let scalars = [
            place_of_number(settings.fetch_unit),
            flag_number(settings.fetch_multisampled),
            flag_number(settings.single_sampled),
            place_in(&STATED_SAMPLES, &settings.samples),
            place_of_number(settings.set),
        ];
        [transform_numbers(&settings.transform), key, scalars.to_vec(), ranges_numbers(&settings.ranges)].concat()
    }

    /// The numbers that pick `swizzles`: yes to "none" where there are none, else no, the length's place, and each
    /// swizzle's unit and four bytes.
    pub(super) fn swizzles_numbers(swizzles: &[TextureSwizzle]) -> Vec<u64> {
        if swizzles.is_empty() {
            return vec![0];
        }
        let each = swizzles.iter().flat_map(|swizzle| std::iter::once(place_of_number(swizzle.unit)).chain(swizzle.swizzle.map(|byte| place_in(&STATED_BYTES, &byte))));
        [1, place_in(&STATED_LENGTHS, &swizzles.len())].into_iter().chain(each).collect()
    }

    /// The numbers that pick `samplers`: yes to "none" where there are none, else no, the length's place, and each
    /// sampler's unit, three wraps, mipmapped, least and greatest level and four border words.
    pub(super) fn samplers_numbers(samplers: &[NearestSampler]) -> Vec<u64> {
        if samplers.is_empty() {
            return vec![0];
        }
        let each = samplers.iter().flat_map(|sampler| {
            let wraps = sampler.wrap.map(|wrap| place_in(&STATED_BYTES, &wrap));
            let levels = [flag_number(sampler.mipmapped), place_of_float(sampler.min_lod), place_of_float(sampler.max_lod)];
            [vec![place_of_number(sampler.unit)], wraps.to_vec(), levels.to_vec(), sampler.border.map(place_of_number).to_vec()].concat()
        });
        [1, place_in(&STATED_LENGTHS, &samplers.len())].into_iter().chain(each).collect()
    }

    /// Every transform: none, and each of the sixteen combinations of the four flags (all no also by four noes).
    fn every_transform() -> Vec<PositionTransform> {
        (0..16_u8).map(|bits| PositionTransform { flip_y: bits & 1 != 0, half_z: bits & 2 != 0, reverse_z: bits & 4 != 0, fixed_point_size: bits & 8 != 0 }).collect()
    }

    /// The transform picker gives every combination of its four flags: each as its numbers pick it, taking them all;
    /// and every flag no picked by four noes is the transform of none.
    #[test]
    fn transforms_give_every_combination() {
        for transform in every_transform() {
            let numbers = transform_numbers(&transform);
            let mut picks = picks_of(numbers.clone());
            assert_eq!(picks.transform(), transform, "numbers {numbers:?}");
            assert!(spent(&mut picks), "numbers {numbers:?} all taken");
        }
        let mut picks = picks([1, 1, 1, 1, 1]);
        assert_eq!(picks.transform(), PositionTransform { flip_y: false, half_z: false, reverse_z: false, fixed_point_size: false });
        assert!(spent(&mut picks), "five numbers taken");
    }

    /// The ranges picker gives every combination of its parts: every first slot, every pattern of the four "first slot
    /// zero" flags and every count of slots in each of the four ranges (9 x 16 x 625 combinations).
    #[test]
    fn ranges_give_every_combination() {
        for first in STATED_NUMBERS.into_iter().filter(|first| *first != 0) {
            for zeros in 0..16_usize {
                for slots in 0..625_usize {
                    let each: [usize; 4] = [slots % 5, slots / 5 % 5, slots / 25 % 5, slots / 125];
                    let expected: [SlotRange; 4] = std::array::from_fn(|range| SlotRange { first: if zeros >> range & 1 == 1 { 0 } else { first }, slots: STATED_SLOTS[each[range]] });
                    let mut picks = picks_of(ranges_numbers(&expected));
                    assert_eq!(picks.ranges(), expected);
                    assert!(spent(&mut picks), "{expected:?}: every number taken");
                }
            }
        }
    }

    /// One value of each part of a draw's settings, by part: every transform for the transform; the same, or every
    /// transform, for the key transform; every fetch unit, both flags, every sample count, every set; every pattern of
    /// zero flags and every first slot and count of slots for the ranges (the ranges picker's own test holds every
    /// combination of those).
    fn settings_parts() -> Vec<Vec<SettingsPart>> {
        fn part(write: impl Fn(&mut VariantSettings) + 'static) -> SettingsPart {
            Box::new(write)
        }
        let mut keys = vec![part(|settings| settings.key_transform = settings.transform.clone())];
        keys.extend(every_transform().into_iter().map(|key| part(move |settings| settings.key_transform = key.clone())));
        let ranges = (0..16_usize * STATED_NUMBERS.len()).map(|at| {
            let (zeros, first) = (at % 16, STATED_NUMBERS[at / 16]);
            part(move |settings| settings.ranges = std::array::from_fn(|range| SlotRange { first: if zeros >> range & 1 == 1 { 0 } else { first }, slots: STATED_SLOTS[(at + range) % STATED_SLOTS.len()] }))
        });
        vec![
            every_transform().into_iter().map(|transform| part(move |settings| settings.transform = transform.clone())).collect(),
            keys,
            STATED_NUMBERS.into_iter().map(|unit| part(move |settings| settings.fetch_unit = unit)).collect(),
            [true, false].into_iter().map(|value| part(move |settings| settings.fetch_multisampled = value)).collect(),
            [true, false].into_iter().map(|value| part(move |settings| settings.single_sampled = value)).collect(),
            STATED_SAMPLES.into_iter().map(|samples| part(move |settings| settings.samples = samples)).collect(),
            STATED_NUMBERS.into_iter().map(|set| part(move |settings| settings.set = set)).collect(),
            ranges.collect(),
        ]
    }

    /// A value of one part of a draw's settings, written into them.
    type SettingsPart = Box<dyn Fn(&mut VariantSettings)>;

    /// The settings picker gives every combination of every two of its parts (each value of one part with each value
    /// of another, the rest at their first value): a picker whose part depended on another's value is told. (Every
    /// combination of all eight parts, about 40 million, is past a test's time; each part alone holds every value.)
    #[test]
    fn settings_give_every_two_parts_together() {
        let parts = settings_parts();
        let base = || {
            let none = PositionTransform { flip_y: false, half_z: false, reverse_z: false, fixed_point_size: false };
            let mut settings = VariantSettings { transform: none.clone(), key_transform: none, fetch_unit: 0, fetch_multisampled: true, single_sampled: true, samples: 0, set: 0, ranges: std::array::from_fn(|_| SlotRange { first: 0, slots: 64 }) };
            for part in &parts {
                part[0](&mut settings);
            }
            settings
        };
        let mut tried = 0_usize;
        for (one, first) in parts.iter().enumerate() {
            for second in &parts[one + 1..] {
                for set_first in first {
                    for set_second in second {
                        let mut expected = base();
                        set_first(&mut expected);
                        set_second(&mut expected);
                        let mut picks = picks_of(settings_numbers(&expected));
                        assert_eq!(picks.settings(), expected);
                        assert!(spent(&mut picks), "{expected:?}: every number taken");
                        tried += 1;
                    }
                }
            }
        }
        // Each pair of the eight parts' counts (16, 17, 9, 2, 2, 8, 9 and 144 values) multiplied, and summed.
        assert_eq!(tried, 16 * (17 + 9 + 2 + 2 + 8 + 9 + 144) + 17 * (9 + 2 + 2 + 8 + 9 + 144) + 9 * (2 + 2 + 8 + 9 + 144) + 2 * (2 + 8 + 9 + 144) + 2 * (8 + 9 + 144) + 8 * (9 + 144) + 9 * 144);
    }

    /// The swizzles picker gives every combination of one swizzle's parts (every unit with every byte in each of the
    /// four places, 9 x 7^4), and every length.
    #[test]
    fn swizzles_give_every_combination() {
        for at in 0..STATED_NUMBERS.len() * 2401 {
            let bytes: [u8; 4] = std::array::from_fn(|place| STATED_BYTES[at / 7_usize.pow(u32::try_from(place).expect("small")) % 7]);
            let expected = vec![TextureSwizzle { unit: STATED_NUMBERS[at / 2401], swizzle: bytes }];
            let mut picks = picks_of(swizzles_numbers(&expected));
            assert_eq!(picks.swizzles(), expected);
            assert!(spent(&mut picks), "{expected:?}: every number taken");
        }
        for length in STATED_LENGTHS {
            let expected: Vec<TextureSwizzle> = (0..length).map(|at| TextureSwizzle { unit: STATED_NUMBERS[at % 9], swizzle: [STATED_BYTES[at % 7]; 4] }).collect();
            let mut picks = picks_of(swizzles_numbers(&expected));
            assert_eq!(picks.swizzles(), expected, "length {length}");
            assert!(spent(&mut picks), "length {length}: every number taken");
        }
    }

    /// The samplers picker gives every combination of every two of one sampler's eleven parts (the unit, three wraps,
    /// mipmapped, two levels, four border words), each value of one with each value of another and the rest at their
    /// first value, and every length. (Every combination of all eleven, about 2 billion, is past a test's time.)
    #[test]
    fn samplers_give_every_two_parts_together() {
        // Each part's count of values, and the value at a place of it written into a sampler.
        let counts = [9, 7, 7, 7, 2, 7, 7, 9, 9, 9, 9];
        let write = |sampler: &mut NearestSampler, part: usize, value: usize| match part {
            0 => sampler.unit = STATED_NUMBERS[value],
            1..=3 => sampler.wrap[part - 1] = STATED_BYTES[value],
            4 => sampler.mipmapped = value == 0,
            5 => sampler.min_lod = STATED_FLOATS[value].parse().expect("a float"),
            6 => sampler.max_lod = STATED_FLOATS[value].parse().expect("a float"),
            _ => sampler.border[part - 7] = STATED_NUMBERS[value],
        };
        let mut tried = 0_usize;
        for one in 0..counts.len() {
            for other in one + 1..counts.len() {
                for first in 0..counts[one] {
                    for second in 0..counts[other] {
                        let mut sampler = NearestSampler { unit: 0, wrap: [0; 3], mipmapped: true, min_lod: 0.0, max_lod: 0.0, border: [0; 4] };
                        write(&mut sampler, one, first);
                        write(&mut sampler, other, second);
                        let expected = vec![sampler];
                        let mut picks = picks_of(samplers_numbers(&expected));
                        assert_eq!(format!("{:?}", picks.samplers()), format!("{expected:?}"));
                        assert!(spent(&mut picks), "{expected:?}: every number taken");
                        tried += 1;
                    }
                }
            }
        }
        let total: usize = counts.iter().sum();
        let squares: usize = counts.iter().map(|count| count * count).sum();
        assert_eq!(tried, (total * total - squares) / 2, "every two parts");
        for length in STATED_LENGTHS {
            let expected: Vec<NearestSampler> = (0..length).map(|at| NearestSampler { unit: STATED_NUMBERS[at % 9], wrap: [STATED_BYTES[at % 7]; 3], mipmapped: at % 2 == 0, min_lod: 1.0, max_lod: 64.0, border: [STATED_NUMBERS[at % 9]; 4] }).collect();
            let mut picks = picks_of(samplers_numbers(&expected));
            assert_eq!(picks.samplers(), expected, "length {length}");
            assert!(spent(&mut picks), "length {length}: every number taken");
        }
    }

    /// The ranges pass on every first slot picked (each range's own zero flag no) and every count of slots picked.
    #[test]
    fn ranges_pass_every_first_slot_and_count() {
        for (place, first) in STATED_NUMBERS.into_iter().enumerate() {
            let mut picks = picks([at(place), 1, 0, 1, 0, 1, 0, 1, 0]);
            assert_eq!(picks.ranges(), std::array::from_fn::<_, 4, _>(|_| SlotRange { first, slots: 64 }), "first slot {first}");
            assert!(spent(&mut picks), "nine numbers taken");
        }
        for (place, slots) in STATED_SLOTS.into_iter().enumerate() {
            let mut picks = picks([0, 0, at(place), 0, at(place), 0, at(place), 0, at(place)]);
            assert_eq!(picks.ranges(), std::array::from_fn::<_, 4, _>(|_| SlotRange { first: 0, slots }), "slots {slots}");
        }
    }

    /// A draw's settings pass on every fetch unit, sample count and set picked, and both answers of each flag.
    #[test]
    fn settings_pass_every_unit_count_and_set() {
        for (place, unit) in STATED_NUMBERS.into_iter().enumerate() {
            let (samples, set) = (place % STATED_SAMPLES.len(), (place + 4) % STATED_NUMBERS.len());
            let mut numbers = vec![0, 0, at(place), at(place % 2), at((place + 1) % 2), at(samples), at(set)];
            numbers.extend([0; 9]);
            let made = picks_of(numbers).settings();
            let flags = (made.fetch_multisampled, made.single_sampled);
            assert_eq!((made.fetch_unit, flags, made.samples, made.set), (unit, (place % 2 == 0, place % 2 == 1), STATED_SAMPLES[samples], STATED_NUMBERS[set]));
        }
    }

    /// Picks of exactly `numbers`.
    fn picks_of(numbers: Vec<u64>) -> Picks {
        Picks::from_numbers(numbers.into_iter())
    }

    /// Swizzles pass on every count picked, and every unit and byte picked.
    #[test]
    fn swizzles_pass_every_length_unit_and_byte() {
        for (place, length) in STATED_LENGTHS.into_iter().enumerate() {
            assert_eq!(then_zeros(vec![1, at(place)]).swizzles().len(), length);
        }
        for (place, unit) in STATED_NUMBERS.into_iter().enumerate() {
            let bytes: [usize; 4] = std::array::from_fn(|byte| (place + byte) % STATED_BYTES.len());
            let mut picks = picks_of([1, 1, at(place)].into_iter().chain(bytes.map(at)).collect());
            assert_eq!(picks.swizzles(), [TextureSwizzle { unit, swizzle: bytes.map(|byte| STATED_BYTES[byte]) }]);
            assert!(spent(&mut picks), "seven numbers taken");
        }
    }

    /// Samplers pass on every count picked, and every unit, wrap, level and border word picked, and both answers of
    /// mipmapped.
    #[test]
    fn samplers_pass_every_length_and_value() {
        for (place, length) in STATED_LENGTHS.into_iter().enumerate() {
            assert_eq!(then_zeros(vec![1, at(place)]).samplers().len(), length);
        }
        for (place, unit) in STATED_NUMBERS.into_iter().enumerate() {
            let wraps: [usize; 3] = std::array::from_fn(|wrap| (place + wrap) % STATED_BYTES.len());
            let (least, greatest) = (place % STATED_FLOATS.len(), (place + 3) % STATED_FLOATS.len());
            let border: [usize; 4] = std::array::from_fn(|word| (place + word * 2) % STATED_NUMBERS.len());
            let mut numbers = vec![1, 1, at(place)];
            numbers.extend(wraps.map(at));
            numbers.extend([at(place % 2), at(least), at(greatest)]);
            numbers.extend(border.map(at));
            let mut picks = picks_of(numbers);
            let made = picks.samplers();
            let stated = format!(
                "[NearestSampler {{ unit: {}, wrap: {:?}, mipmapped: {}, min_lod: {}, max_lod: {}, border: {:?} }}]",
                unit,
                wraps.map(|wrap| STATED_BYTES[wrap]),
                place % 2 == 0,
                STATED_FLOATS[least],
                STATED_FLOATS[greatest],
                border.map(|word| STATED_NUMBERS[word])
            );
            assert_eq!(format!("{made:?}"), stated);
            assert!(spent(&mut picks), "thirteen numbers taken");
        }
    }

    /// A changed word has the bit picked changed, for each of the 32 bits.
    #[test]
    fn every_bit_picked_is_changed() {
        for bit in 0..32_u32 {
            let mut picks = picks([0, 0, u64::from(bit)]);
            assert_eq!(super::changed_words(&[0], &mut picks), [1_u32 << bit], "bit {bit}");
            assert!(spent(&mut picks), "three numbers taken");
        }
    }

    /// A changed source has the digit picked written, for each of the ten digits, in the stage picked, for each of the
    /// six stages.
    #[test]
    fn every_digit_and_stage_picked_is_changed() {
        let digits = ["0", "1", "2", "3", "4", "5", "6", "7", "8", "9"];
        for (place, digit) in digits.into_iter().enumerate() {
            let mut sources = [None; STAGES];
            sources[0] = Some("x5");
            let changed = super::changed_sources(sources, &mut picks([0, 0, 0, at(place)]));
            assert_eq!(changed[0].as_deref(), Some(format!("x{digit}").as_str()));
        }
        // One, two and three changes, each of the next digit of "1111": as many 9s, and every number taken.
        for (place, nines) in ["9111", "9911", "9991"].into_iter().enumerate() {
            let mut numbers = vec![at(place)];
            for change in 0..=place {
                numbers.extend([0, at(change), 9]);
            }
            let mut sources = [None; STAGES];
            sources[0] = Some("1111");
            let mut picks = picks_of(numbers);
            assert_eq!(super::changed_sources(sources, &mut picks)[0].as_deref(), Some(nines));
            assert!(spent(&mut picks), "{} changes", place + 1);
        }
        for stage in 0..STAGES {
            let changed = super::changed_sources([Some("a1"); STAGES], &mut picks([0, at(stage), 0, 9]));
            let expected: Vec<&str> = (0..STAGES).map(|other| if other == stage { "a9" } else { "a1" }).collect();
            assert_eq!(changed.iter().map(|text| text.as_deref().unwrap_or_default()).collect::<Vec<_>>(), expected, "stage {stage}");
        }
    }

    /// No transform where the first pick says none; else each of the four flags picked in turn.
    #[test]
    fn transforms_are_picked_flag_by_flag() {
        let none = PositionTransform { flip_y: false, half_z: false, reverse_z: false, fixed_point_size: false };
        let mut picks = picks([0, 1, 0, 1, 0, 1, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0]);
        assert_eq!(picks.transform(), none);
        assert_eq!(picks.transform(), PositionTransform { flip_y: true, half_z: false, reverse_z: true, fixed_point_size: false });
        assert_eq!(picks.transform(), none, "each flag no");
        assert_eq!(picks.transform(), PositionTransform { flip_y: true, half_z: true, reverse_z: true, fixed_point_size: true }, "each flag yes");
        assert!(spent(&mut picks), "one number, then five, five and five");
    }

    /// The four ranges: one first slot picked for all (31), then each range's first slot zero or that one, and its
    /// slots.
    #[test]
    fn ranges_are_picked_range_by_range() {
        let mut picks = picks([4, 0, 0, 1, 1, 0, 4, 1, 3]);
        let expected = [(0, 64), (31, 16), (0, u32::MAX), (31, 0)].map(|(first, slots)| SlotRange { first, slots });
        assert_eq!(picks.ranges(), expected);
        assert!(spent(&mut picks), "nine numbers taken");
    }

    /// A draw's settings, field by field: a transform, a key transform of its own (none), the fetch unit (1000),
    /// multisampled fetch, not single sampled, 8 samples, set u32::MAX, and the four ranges.
    #[test]
    fn settings_are_picked_field_by_field() {
        let mut picks = picks([1, 0, 0, 1, 1, 1, 0, 7, 0, 1, 5, 8, 1, 1, 0, 1, 2, 0, 3, 1, 1]);
        let none = PositionTransform { flip_y: false, half_z: false, reverse_z: false, fixed_point_size: false };
        let expected = VariantSettings {
            transform: PositionTransform { flip_y: true, half_z: true, reverse_z: false, fixed_point_size: false },
            key_transform: none,
            fetch_unit: 1000,
            fetch_multisampled: true,
            single_sampled: false,
            samples: 8,
            set: u32::MAX,
            ranges: [(1, 64), (1, 1), (0, 0), (1, 16)].map(|(first, slots)| SlotRange { first, slots }),
        };
        assert_eq!(picks.settings(), expected);
        assert!(spent(&mut picks), "21 numbers taken");
    }

    /// The key transform is the draw's own (every flag) where the pick says so, taking no more numbers.
    #[test]
    fn a_key_transform_may_be_the_draws() {
        let mut numbers = vec![1, 0, 0, 0, 0, 0];
        numbers.extend([0; 14]);
        let mut picks = Picks::from_numbers(numbers.into_iter());
        let every = PositionTransform { flip_y: true, half_z: true, reverse_z: true, fixed_point_size: true };
        assert_eq!(picks.settings().key_transform, every);
        assert!(spent(&mut picks), "20 numbers taken");
    }

    /// No swizzles where the first pick says none; else as many as the length picked (1), each of a unit (2) and four
    /// bytes (0, 1, 200, 255).
    #[test]
    fn swizzles_are_picked_one_by_one() {
        let mut picks = picks([0, 1, 1, 2, 0, 1, 5, 6]);
        assert_eq!(picks.swizzles(), []);
        assert_eq!(picks.swizzles(), [TextureSwizzle { unit: 2, swizzle: [0, 1, 200, 255] }]);
        assert!(spent(&mut picks), "one number, then seven");
    }

    /// No samplers where the first pick says none; else as many as the length picked (1), each of a unit (4), three
    /// wraps (3, 5, 6), mipmapped, a least level (-1), a greatest (infinity) and four border words.
    #[test]
    fn samplers_are_picked_one_by_one() {
        let mut picks = picks([0, 1, 1, 3, 2, 3, 4, 0, 3, 5, 5, 6, 7, 8]);
        assert_eq!(picks.samplers(), []);
        let expected = NearestSampler { unit: 4, wrap: [3, 5, 6], mipmapped: true, min_lod: -1.0, max_lod: f32::INFINITY, border: [32, 64, 1000, u32::MAX] };
        assert_eq!(picks.samplers(), [expected]);
        assert!(spent(&mut picks), "one number, then thirteen");
    }

    /// A call is kept where it made something, and what it made is given back as it was.
    #[test]
    fn calls_keep_what_made_something() {
        let mut calls = Calls::new();
        assert_eq!(calls.made("made", Some(3)), Some(3));
        assert_eq!(calls.made("unmade", None::<u8>), None);
        assert_eq!(calls.0, ["made"].into_iter().collect());
    }

    /// The counts of answers CHOICES gives, against the walks' own lists: each choice once.
    #[test]
    fn each_choice_is_listed_once() {
        let names: std::collections::BTreeSet<&str> = CHOICES.iter().map(|(name, _)| *name).collect();
        assert_eq!(names.len(), CHOICES.len(), "a choice listed twice");
    }
}

#[cfg(test)]
mod walks_tests {
    use super::{Calls, Picks, STAGES, glsl_walk, spirv_walk};
    use std::cell::RefCell;
    use std::ffi::CStr;
    use wcontainers_mesa_compiler::{Flat, GlslProgram, MesaCompiler, NearestSampler, PositionTransform, PreparedForm, SlotRange, SpirvCommonForm, Squares, TextureSwizzle, VariantForm, VariantSettings};

    /// A compiler that makes every shader it is asked for (each the name of what made it) and an empty flat form, and
    /// logs each call with every argument it is given, whole: each plain argument as its derived `Debug` writes it,
    /// which names every field (a field added to a type is in the text with no change here), and each shader as the
    /// name of what made it.
    struct Logged(RefCell<Vec<String>>);

    impl Logged {
        fn log(&self, line: String) {
            self.0.borrow_mut().push(line);
        }

        fn prepared(&self, method: &str, taken: &str) -> PreparedForm<String, String> {
            self.log(format!("{method} {taken}"));
            PreparedForm {
                shader: Some(format!("prepared {taken}")),
                key: Vec::new(),
                streamed: Vec::new(),
                strides: [0; 4],
                streams_elsewhere: false,
                reads_sample_positions: false,
                writes_sample_mask: false,
                fetches_target: false,
                formatless_images: 0,
                integer_sampled_units: 0,
                named_layer: 0,
                passes_through: false,
                pass_through: [Some(format!("pass through {taken}")), None, None, None, None],
                generic_end: 0,
                geometry_vertices_out: 0,
                control_points_out: 0,
                makes_points: false,
            }
        }

        fn variant(&self, method: &str, shader: &str, settings: &VariantSettings, swizzles: &[TextureSwizzle], samplers: &[NearestSampler]) -> VariantForm<String> {
            self.log(variant_line(method, shader, settings, swizzles, samplers));
            VariantForm { shader: Some(format!("variant {shader}")), result: 0, key: Vec::new(), bindings: Vec::new() }
        }

        fn squares(&self, method: &str, shader: &str, at: u32, largest: f32) -> Squares<String> {
            self.log(format!("{method} {shader} at {at} largest {largest}"));
            Squares { kind: 0, sized: false, before: None, geometry: Some(format!("squares {shader}")) }
        }
    }

    impl MesaCompiler for Logged {
        type SpirvShader = String;
        type SpirvCommon = String;
        type ReceivedVertex = String;
        type ReceivedFragment = String;
        type ReceivedCompute = String;
        type ReceivedGeometry = String;
        type ReceivedTessControl = String;
        type ReceivedTessEvaluation = String;
        type PreparedVertex = String;
        type PreparedFragment = String;
        type PreparedCompute = String;
        type PreparedGeometry = String;
        type PreparedTessControl = String;
        type PreparedTessEvaluation = String;
        type Made = String;
        type Variant = String;

        fn new() -> Self {
            Logged(RefCell::new(Vec::new()))
        }

        fn spirv_read(&self, words: &[u32], stage: u32, entry_point: &CStr, alpha_to_one: bool) -> Option<String> {
            self.log(format!("spirv_read stage {stage} entry {entry_point:?} alpha {alpha_to_one} words {words:?}"));
            Some("read".to_string())
        }

        fn spirv_shader_key(&self, shader: &String) -> Option<Vec<u8>> {
            self.log(format!("spirv_shader_key {shader}"));
            Some(Vec::new())
        }

        fn spirv_to_common_form(&self, taken: String, set: u32, ranges: &[SlotRange; 4]) -> SpirvCommonForm<String> {
            self.log(common_form_line(&taken, set, ranges));
            SpirvCommonForm { shader: Some(format!("common {taken}")), bindings: Vec::new(), result: 0 }
        }

        fn spirv_common_flatten(&self, taken: String) -> Option<Flat> {
            self.log(format!("spirv_common_flatten {taken}"));
            Some(crate::reference::build::flat(Vec::new(), Vec::new(), Vec::new()))
        }

        fn glsl_to_nir(&self, sources: [Option<&CStr>; STAGES]) -> Result<GlslProgram<String, String, String, String, String, String>, Vec<u8>> {
            let given: Vec<String> = sources.iter().map(|source| source.map_or("none".to_string(), |text| text.to_string_lossy().to_string())).collect();
            self.log(format!("glsl_to_nir {}", given.join(" ")));
            let stage = |at: usize| sources[at].map(|_| format!("received {at}"));
            // (Each stage at its place in enum wc_stage.)
            Ok(GlslProgram { vertex: stage(0), fragment: stage(1), compute: stage(2), geometry: stage(3), tess_control: stage(4), tess_evaluation: stage(5), names: Default::default(), log: None })
        }

        fn received_vertex_prepare(&self, taken: String) -> PreparedForm<String, String> {
            self.prepared("received_vertex_prepare", &taken)
        }

        fn received_fragment_prepare(&self, taken: String) -> PreparedForm<String, String> {
            self.prepared("received_fragment_prepare", &taken)
        }

        fn received_compute_prepare(&self, taken: String) -> PreparedForm<String, String> {
            self.prepared("received_compute_prepare", &taken)
        }

        fn received_geometry_prepare(&self, taken: String) -> PreparedForm<String, String> {
            self.prepared("received_geometry_prepare", &taken)
        }

        fn received_tess_control_prepare(&self, taken: String) -> PreparedForm<String, String> {
            self.prepared("received_tess_control_prepare", &taken)
        }

        fn received_tess_evaluation_prepare(&self, taken: String) -> PreparedForm<String, String> {
            self.prepared("received_tess_evaluation_prepare", &taken)
        }

        fn prepared_vertex_variant(&self, shader: &String, settings: VariantSettings, swizzles: &[TextureSwizzle], samplers: &[NearestSampler]) -> VariantForm<String> {
            self.variant("prepared_vertex_variant", shader, &settings, swizzles, samplers)
        }

        fn prepared_fragment_variant(&self, shader: &String, settings: VariantSettings, swizzles: &[TextureSwizzle], samplers: &[NearestSampler]) -> VariantForm<String> {
            self.variant("prepared_fragment_variant", shader, &settings, swizzles, samplers)
        }

        fn prepared_compute_variant(&self, shader: &String, settings: VariantSettings, swizzles: &[TextureSwizzle], samplers: &[NearestSampler]) -> VariantForm<String> {
            self.variant("prepared_compute_variant", shader, &settings, swizzles, samplers)
        }

        fn prepared_geometry_variant(&self, shader: &String, settings: VariantSettings, swizzles: &[TextureSwizzle], samplers: &[NearestSampler]) -> VariantForm<String> {
            self.variant("prepared_geometry_variant", shader, &settings, swizzles, samplers)
        }

        fn prepared_tess_control_variant(&self, shader: &String, settings: VariantSettings, swizzles: &[TextureSwizzle], samplers: &[NearestSampler]) -> VariantForm<String> {
            self.variant("prepared_tess_control_variant", shader, &settings, swizzles, samplers)
        }

        fn prepared_tess_evaluation_variant(&self, shader: &String, settings: VariantSettings, swizzles: &[TextureSwizzle], samplers: &[NearestSampler]) -> VariantForm<String> {
            self.variant("prepared_tess_evaluation_variant", shader, &settings, swizzles, samplers)
        }

        fn prepared_vertex_points_as_squares(&self, vs: &String, at: u32, largest: f32) -> Squares<String> {
            self.squares("prepared_vertex_points_as_squares", vs, at, largest)
        }

        fn prepared_tess_evaluation_points_as_squares(&self, vs: &String, at: u32, largest: f32) -> Squares<String> {
            self.squares("prepared_tess_evaluation_points_as_squares", vs, at, largest)
        }

        fn prepared_geometry_points_as_squares(&self, gs: &String, at: u32, largest: f32, block: u32) -> Squares<String> {
            self.squares(&format!("prepared_geometry_points_as_squares block {block}"), gs, at, largest)
        }

        fn made_key(&self, shader: &String) -> Option<Vec<u8>> {
            self.log(format!("made_key {shader}"));
            Some(Vec::new())
        }

        fn made_named_layer_location(&self, shader: &String) -> u32 {
            self.log(format!("made_named_layer_location {shader}"));
            0
        }

        fn made_variant(&self, shader: &String, settings: VariantSettings, swizzles: &[TextureSwizzle], samplers: &[NearestSampler]) -> VariantForm<String> {
            self.variant("made_variant", shader, &settings, swizzles, samplers)
        }

        fn variant_flatten(&self, taken: String, points_in: u32) -> Option<Flat> {
            self.log(format!("variant_flatten {taken} points {points_in}"));
            Some(crate::reference::build::flat(Vec::new(), Vec::new(), Vec::new()))
        }
    }

    /// The line `Logged` writes for a draw's variant: the method, the shader, then each argument whole as its derived
    /// `Debug` writes it.
    fn variant_line(method: &str, shader: &str, settings: &VariantSettings, swizzles: &[TextureSwizzle], samplers: &[NearestSampler]) -> String {
        format!("{method} {shader} {settings:?} swizzles {swizzles:?} samplers {samplers:?}")
    }

    /// The line `Logged` writes for a common form: the shader, the set, and the four ranges whole.
    fn common_form_line(taken: &str, set: u32, ranges: &[SlotRange; 4]) -> String {
        format!("spirv_to_common_form {taken} set {set} ranges {ranges:?}")
    }

    /// A position transform of the flags `[flip_y, half_z, reverse_z, fixed_point_size]`.
    fn flags([flip_y, half_z, reverse_z, fixed_point_size]: [bool; 4]) -> PositionTransform {
        PositionTransform { flip_y, half_z, reverse_z, fixed_point_size }
    }

    /// Four ranges, each `(first, slots)`.
    fn ranges(each: [(u32, u32); 4]) -> [SlotRange; 4] {
        each.map(|(first, slots)| SlotRange { first, slots })
    }

    fn swizzle(unit: u32, swizzle: [u8; 4]) -> TextureSwizzle {
        TextureSwizzle { unit, swizzle }
    }

    fn sampler(unit: u32, wrap: [u8; 3], mipmapped: bool, min_lod: f32, max_lod: f32, border: [u32; 4]) -> NearestSampler {
        NearestSampler { unit, wrap, mipmapped, min_lod, max_lod, border }
    }

    /// A draw with no transform, no swizzle and no sampler: the fetch unit, flags, samples, set and ranges given.
    fn plain(fetch_unit: u32, multisampled: (bool, bool), samples: u32, set: u32, each: [(u32, u32); 4]) -> VariantSettings {
        let none = flags([false; 4]);
        VariantSettings { transform: none.clone(), key_transform: none, fetch_unit, fetch_multisampled: multisampled.0, single_sampled: multisampled.1, samples, set, ranges: ranges(each) }
    }

    /// Picks whose every answer is the `answer`th (0: every yes, and the first of every list; 1: every no, and the
    /// second).
    fn every(answer: u64) -> Picks {
        Picks::from_numbers(std::iter::repeat(answer))
    }

    /// The SPIR-V walk with every first answer: read with alpha to one, its key taken, the common form (set 0, each
    /// range of first slot 0 and 64 slots), then dropped before its flat form; with every second: no alpha to one, no
    /// key, set 1 and each range of first slot 1 and 16 slots, then flattened. The calls kept are those that made
    /// something.
    #[test]
    fn the_spirv_walk_is_the_picked_calls() {
        let compiler = Logged::new();
        let mut calls = Calls::new();
        spirv_walk(&compiler, 0, &[7, 8, 9], &mut every(0), &mut calls);
        spirv_walk(&compiler, 1, &[7], &mut every(1), &mut calls);
        assert_eq!(
            compiler.0.into_inner(),
            [
                "spirv_read stage 0 entry \"main\" alpha true words [7, 8, 9]".to_string(),
                "spirv_shader_key read".to_string(),
                common_form_line("read", 0, &ranges([(0, 64); 4])),
                "spirv_read stage 1 entry \"main\" alpha false words [7]".to_string(),
                common_form_line("read", 1, &ranges([(1, 16); 4])),
                "spirv_common_flatten common read".to_string(),
            ]
        );
        assert_eq!(calls.0, ["spirv_read", "spirv_shader_key", "spirv_to_common_form", "spirv_common_flatten"].into_iter().collect());
    }

    /// The GLSL walk of a program of a vertex stage, with every first answer: compiled, the stage prepared, its
    /// pass-through program walked (its key, its layer, one draw not flattened), one draw of the stage not flattened, and
    /// its points drawn as squares at 0, largest 0, whose program is walked as the pass-through was. Each draw of no
    /// transform, fetch unit 0 multisampled, single sampled, 0 samples, set 0, each range of first slot 0 and 64 slots,
    /// no swizzle and no sampler.
    #[test]
    fn the_glsl_walk_with_every_first_answer() {
        let compiler = Logged::new();
        let mut calls = Calls::new();
        let mut sources = [None; STAGES];
        sources[0] = Some("v");
        glsl_walk(&compiler, sources, &mut every(0), &mut calls);
        let settings = plain(0, (true, true), 0, 0, [(0, 64); 4]);
        assert_eq!(
            compiler.0.into_inner(),
            [
                "glsl_to_nir v none none none none none".to_string(),
                "received_vertex_prepare received 0".to_string(),
                "made_key pass through received 0".to_string(),
                "made_named_layer_location pass through received 0".to_string(),
                variant_line("made_variant", "pass through received 0", &settings, &[], &[]),
                variant_line("prepared_vertex_variant", "prepared received 0", &settings, &[], &[]),
                "prepared_vertex_points_as_squares prepared received 0 at 0 largest 0".to_string(),
                "made_key squares prepared received 0".to_string(),
                "made_named_layer_location squares prepared received 0".to_string(),
                variant_line("made_variant", "squares prepared received 0", &settings, &[], &[]),
            ]
        );
        let expected = ["glsl_to_nir", "received_vertex_prepare", "made_key", "made_named_layer_location", "made_variant", "prepared_vertex_variant", "prepared_vertex_points_as_squares"];
        assert_eq!(calls.0, expected.into_iter().collect());
    }

    /// The GLSL walk of a program of each stage, with every second answer: compiled, then each stage in the driver's
    /// order (vertex, control, evaluation, geometry, fragment, compute) prepared, its pass-through program walked (its
    /// key, its layer, two draws, each flattened with 1 point), two draws of the stage, each flattened, and no squares.
    /// Each draw of a transform of every flag no, a key transform of its own (every flag no), fetch unit 1 not
    /// multisampled, not single sampled, 1 sample, set 1, each range of first slot 1 and 16 slots, one swizzle (unit 1,
    /// every byte 1) and one sampler (unit 1, every wrap 1, not mipmapped, levels 1 to 1, every border word 1).
    #[test]
    fn the_glsl_walk_with_every_second_answer() {
        let compiler = Logged::new();
        let mut calls = Calls::new();
        glsl_walk(&compiler, [Some("v"), Some("f"), Some("k"), Some("g"), Some("c"), Some("e")], &mut every(1), &mut calls);
        let settings = plain(1, (false, false), 1, 1, [(1, 16); 4]);
        let (swizzles, samplers) = ([swizzle(1, [1; 4])], [sampler(1, [1; 3], false, 1.0, 1.0, [1; 4])]);
        let mut expected = vec!["glsl_to_nir v f k g c e".to_string()];
        for (at, stage) in [(0, "vertex"), (4, "tess_control"), (5, "tess_evaluation"), (3, "geometry"), (1, "fragment"), (2, "compute")] {
            expected.push(format!("received_{stage}_prepare received {at}"));
            let made = format!("pass through received {at}");
            expected.push(format!("made_key {made}"));
            expected.push(format!("made_named_layer_location {made}"));
            for _ in 0..2 {
                expected.push(variant_line("made_variant", &made, &settings, &swizzles, &samplers));
                expected.push(format!("variant_flatten variant {made} points 1"));
            }
            for _ in 0..2 {
                expected.push(variant_line(&format!("prepared_{stage}_variant"), &format!("prepared received {at}"), &settings, &swizzles, &samplers));
                expected.push(format!("variant_flatten variant prepared received {at} points 1"));
            }
        }
        assert_eq!(compiler.0.into_inner(), expected);
    }

    /// One draw's arguments.
    struct Draw {
        settings: VariantSettings,
        swizzles: Vec<TextureSwizzle>,
        samplers: Vec<NearestSampler>,
    }

    impl Draw {
        /// The numbers that pick this draw: its settings, swizzles and samplers, in the walks' order.
        fn numbers(&self) -> Vec<u64> {
            use super::picks_tests::{samplers_numbers, settings_numbers, swizzles_numbers};
            [settings_numbers(&self.settings), swizzles_numbers(&self.swizzles), samplers_numbers(&self.samplers)].concat()
        }

        /// The line of this draw's variant by `method` of `shader`.
        fn line(&self, method: &str, shader: &str) -> String {
            variant_line(method, shader, &self.settings, &self.swizzles, &self.samplers)
        }
    }

    /// Six draws in which every field differs, in some draw, from 0, 1 and its type's largest value (a flag: from yes
    /// and from no) and from every other field of its type in the first two places of each list; a transform differs
    /// from the key transform, and each range from each other, in some draw. So a walk that passed on a constant, or
    /// another value it picked, in any field's place changes some line. (Found by a seeded search,
    /// r53/design/draws6.py, and written here as found.)
    fn draws() -> [Draw; 6] {
        [
            Draw {
                settings: VariantSettings {
                    transform: flags([false, true, true, true]),
                    key_transform: flags([true, false, true, false]),
                    fetch_unit: 64,
                    fetch_multisampled: true,
                    single_sampled: false,
                    samples: 16,
                    set: 1,
                    ranges: ranges([(u32::MAX, 1), (0, 16), (0, 64), (u32::MAX, 64)]),
                },
                swizzles: vec![swizzle(32, [5, 5, 255, 1]), swizzle(1, [6, 200, 3, 5]), swizzle(31, [6, 5, 6, 1]), swizzle(1000, [0, 5, 6, 3])],
                samplers: vec![
                    sampler(0, [5, 255, 5], false, f32::INFINITY, f32::INFINITY, [1, 1, 4, 32]),
                    sampler(1, [5, 6, 5], false, f32::NAN, 0.0, [64, 1000, u32::MAX, 32]),
                    sampler(1, [3, 5, 0], true, 1.0, f32::MAX, [31, 64, 32, 4]),
                    sampler(0, [1, 255, 0], true, f32::MAX, 64.0, [1000, 0, 64, 0]),
                ],
            },
            Draw {
                settings: VariantSettings {
                    transform: flags([false, false, true, true]),
                    key_transform: flags([true, true, false, false]),
                    fetch_unit: 32,
                    fetch_multisampled: false,
                    single_sampled: false,
                    samples: 2,
                    set: 64,
                    ranges: ranges([(4, 16), (4, u32::MAX), (4, 16), (4, 64)]),
                },
                swizzles: vec![swizzle(31, [5, 255, 255, 6]), swizzle(1000, [5, 5, 6, 1]), swizzle(2, [6, 6, 200, 6]), swizzle(1000, [255, 6, 200, 1])],
                samplers: vec![
                    sampler(1000, [1, 5, 3], false, -1.0, 0.0, [31, 4, 2, 31]),
                    sampler(64, [1, 200, 200], true, f32::INFINITY, f32::MAX, [1000, 32, 1, 32]),
                    sampler(4, [255, 5, 1], false, f32::INFINITY, -1.0, [32, 31, 32, 1]),
                    sampler(2, [0, 0, 5], true, 0.0, f32::MAX, [2, 32, u32::MAX, 1]),
                ],
            },
            Draw {
                settings: VariantSettings {
                    transform: flags([false, false, true, true]),
                    key_transform: flags([false, false, true, false]),
                    fetch_unit: 1000,
                    fetch_multisampled: false,
                    single_sampled: true,
                    samples: 8,
                    set: u32::MAX,
                    ranges: ranges([(0, 0), (0, 0), (4, 64), (0, u32::MAX)]),
                },
                swizzles: vec![swizzle(u32::MAX, [3, 5, 6, 200]), swizzle(u32::MAX, [3, 5, 200, 255]), swizzle(31, [0, 3, 3, 6]), swizzle(1, [3, 1, 5, 5])],
                samplers: vec![
                    sampler(u32::MAX, [255, 5, 0], true, 64.0, f32::MAX, [1000, 32, 2, 1000]),
                    sampler(31, [6, 6, 200], true, 64.0, 1.0, [1, u32::MAX, 0, 64]),
                    sampler(31, [3, 1, 0], false, f32::MAX, f32::NAN, [32, u32::MAX, 1000, 4]),
                    sampler(1000, [0, 200, 5], true, -1.0, 0.0, [u32::MAX, 1, 2, 0]),
                ],
            },
            Draw {
                settings: VariantSettings {
                    transform: flags([true, false, true, false]),
                    key_transform: flags([false, false, false, false]),
                    fetch_unit: 32,
                    fetch_multisampled: true,
                    single_sampled: false,
                    samples: 4,
                    set: 64,
                    ranges: ranges([(1000, u32::MAX), (1000, 0), (1000, 1), (1000, 0)]),
                },
                swizzles: vec![swizzle(1, [6, 200, 5, 1]), swizzle(1000, [200, 255, 5, 5]), swizzle(2, [1, 6, 200, 3]), swizzle(1, [6, 255, 3, 0])],
                samplers: vec![
                    sampler(1, [3, 255, 3], true, 1.0, 64.0, [u32::MAX, 31, 1, u32::MAX]),
                    sampler(32, [1, 0, 255], true, f32::MAX, 0.0, [u32::MAX, 2, 64, 1]),
                    sampler(4, [255, 5, 5], true, 1.0, 0.0, [0, 1000, 1, 0]),
                    sampler(31, [6, 6, 200], false, 1.0, f32::INFINITY, [4, 1000, 4, 1]),
                ],
            },
            Draw {
                settings: VariantSettings {
                    transform: flags([true, true, false, true]),
                    key_transform: flags([true, false, false, true]),
                    fetch_unit: 1000,
                    fetch_multisampled: false,
                    single_sampled: true,
                    samples: 16,
                    set: u32::MAX,
                    ranges: ranges([(0, 1), (0, 64), (0, 64), (u32::MAX, 16)]),
                },
                swizzles: vec![swizzle(31, [5, 1, 3, 255]), swizzle(1000, [1, 0, 0, 1]), swizzle(u32::MAX, [3, 5, 0, 255]), swizzle(64, [6, 5, 3, 6])],
                samplers: vec![
                    sampler(u32::MAX, [3, 1, 3], false, -1.0, 1.0, [u32::MAX, 2, 31, u32::MAX]),
                    sampler(31, [1, 255, 5], true, f32::INFINITY, f32::NAN, [31, 1, u32::MAX, 32]),
                    sampler(u32::MAX, [200, 5, 255], true, 1.0, f32::MAX, [1, 2, 1000, 32]),
                    sampler(1, [0, 255, 3], true, 0.0, 0.0, [31, 64, u32::MAX, u32::MAX]),
                ],
            },
            Draw {
                settings: VariantSettings {
                    transform: flags([true, false, false, true]),
                    key_transform: flags([true, false, true, false]),
                    fetch_unit: 32,
                    fetch_multisampled: false,
                    single_sampled: true,
                    samples: 16,
                    set: 4,
                    ranges: ranges([(0, 0), (0, 1), (32, u32::MAX), (32, 16)]),
                },
                swizzles: vec![swizzle(1, [1, 5, 255, 5]), swizzle(u32::MAX, [0, 1, 6, 255]), swizzle(2, [1, 200, 3, 200]), swizzle(1000, [3, 0, 200, 1])],
                samplers: vec![
                    sampler(1000, [1, 200, 255], true, f32::MAX, 64.0, [1, 31, 64, 2]),
                    sampler(0, [5, 0, 200], true, 64.0, 64.0, [64, 2, 1000, 1]),
                    sampler(32, [0, 1, 6], false, -1.0, f32::NAN, [2, 1, u32::MAX, u32::MAX]),
                    sampler(31, [1, 200, 5], true, f32::INFINITY, -1.0, [64, 2, 64, 0]),
                ],
            },
        ]
    }

    /// The walks pass on every field of every draw they pick, at both places a draw is made: a program of a vertex and a
    /// fragment stage, each stage's pass-through program drawn twice (the first draw flattened with 31 points, the
    /// second not), each stage drawn three times (the first flattened with 1000 points), and the vertex stage's points
    /// drawn as squares (at 32, largest -1) whose program is drawn twice. The made programs' draws are the six draws in
    /// order (pass-through of the vertex stage, the squares, pass-through of the fragment stage), and so are the
    /// stages' (the vertex stage's three, then the fragment stage's).
    #[test]
    fn the_walks_pass_every_field_of_every_draw() {
        let draws = draws();
        // A draw, then a flat form (31 or 1000 points: "variant flattened" second, then the unit's place) or none.
        let drawn = |draw: &Draw, points: Option<u64>| [draw.numbers(), points.map_or(vec![0], |points| vec![1, points])].concat();
        let (thirty_one, thousand) = (Some(4), Some(7));
        let mut numbers = Vec::new();
        for (made, stage, squares) in [((0, 1), [0, 1, 2], Some((2, 3))), ((4, 5), [3, 4, 5], None)] {
            // The pass-through program's two draws, then the stage's three.
            numbers.extend([vec![1], drawn(&draws[made.0], thirty_one), drawn(&draws[made.1], None)].concat());
            numbers.extend([vec![2], drawn(&draws[stage[0]], thousand), drawn(&draws[stage[1]], None), drawn(&draws[stage[2]], None)].concat());
            if let Some((first, second)) = squares {
                // Squares drawn (yes), at 32, largest -1, then the squares' program drawn twice.
                numbers.extend([vec![0, 5, 3, 1], drawn(&draws[first], thirty_one), drawn(&draws[second], None)].concat());
            }
        }
        let compiler = Logged::new();
        let mut sources = [None; STAGES];
        (sources[0], sources[1]) = (Some("v"), Some("f"));
        let mut picks = Picks::from_numbers(numbers.into_iter());
        glsl_walk(&compiler, sources, &mut picks, &mut Calls::new());
        assert!(picks.numbers.next().is_none(), "every number taken");
        let mut expected = vec!["glsl_to_nir v f none none none none".to_string()];
        for (at, stage, made, drawn) in [(0, "vertex", (0, 1), [0, 1, 2]), (1, "fragment", (4, 5), [3, 4, 5])] {
            let (through, prepared) = (format!("pass through received {at}"), format!("prepared received {at}"));
            expected.push(format!("received_{stage}_prepare received {at}"));
            expected.extend([format!("made_key {through}"), format!("made_named_layer_location {through}")]);
            expected.extend([draws[made.0].line("made_variant", &through), format!("variant_flatten variant {through} points 31"), draws[made.1].line("made_variant", &through)]);
            let method = format!("prepared_{stage}_variant");
            expected.extend([draws[drawn[0]].line(&method, &prepared), format!("variant_flatten variant {prepared} points 1000")]);
            expected.extend([draws[drawn[1]].line(&method, &prepared), draws[drawn[2]].line(&method, &prepared)]);
            if at == 0 {
                let squares = format!("squares {prepared}");
                expected.extend([format!("prepared_vertex_points_as_squares {prepared} at 32 largest -1"), format!("made_key {squares}"), format!("made_named_layer_location {squares}")]);
                expected.extend([draws[2].line("made_variant", &squares), format!("variant_flatten variant {squares} points 31"), draws[3].line("made_variant", &squares)]);
            }
        }
        assert_eq!(compiler.0.into_inner(), expected);
    }

    /// The SPIR-V walk passes on every set and range it picks: six walks, each read (no alpha to one, no key) into the
    /// common form of the set and ranges of one of the six draws, then dropped.
    #[test]
    fn the_common_forms_take_every_set_and_range_picked() {
        use super::picks_tests::ranges_numbers;
        let draws = draws();
        let compiler = Logged::new();
        for draw in &draws {
            let set = super::picks_tests::place_of_number(draw.settings.set);
            let numbers = [vec![1, 1, set], ranges_numbers(&draw.settings.ranges), vec![0]].concat();
            let mut picks = Picks::from_numbers(numbers.into_iter());
            spirv_walk(&compiler, 0, &[7], &mut picks, &mut Calls::new());
            assert!(picks.numbers.next().is_none(), "every number taken");
        }
        let read = "spirv_read stage 0 entry \"main\" alpha false words [7]".to_string();
        let expected: Vec<String> = draws.iter().flat_map(|draw| [read.clone(), common_form_line("read", draw.settings.set, &draw.settings.ranges)]).collect();
        assert_eq!(compiler.0.into_inner(), expected);
    }

    /// A variant made: its result, key and bindings as given, and its flat form flattened with no control points.
    #[test]
    fn a_variant_is_made_with_its_flat_form() {
        let compiler = Logged::new();
        let form = VariantForm { shader: Some("v".to_string()), result: 7, key: vec![1, 2], bindings: Vec::new() };
        let made = crate::right::made(&compiler, form);
        assert_eq!((made.result, made.key, made.bindings.len(), made.flat.is_some()), (7, vec![1, 2], 0, true));
        assert_eq!(compiler.0.into_inner(), ["variant_flatten v points 0"]);
        let none = Logged::new();
        let _ = crate::right::made(&none, VariantForm::<String> { shader: None, result: 3, key: Vec::new(), bindings: Vec::new() });
        assert!(none.0.into_inner().is_empty(), "nothing flattened where nothing was made");
    }

    /// A program compiled from its sources, each stage's source in its place.
    #[test]
    fn a_program_is_compiled_from_its_sources() {
        let compiler = Logged::new();
        let program = crate::right::compiled(&compiler, [Some("v"), None, None, Some("g"), None, None]);
        assert_eq!((program.vertex, program.geometry, program.fragment), (Some("received 0".to_string()), Some("received 3".to_string()), None));
        assert_eq!(compiler.0.into_inner(), ["glsl_to_nir v none none g none none"]);
    }

    /// The hostile caller's walks: each module (vertex, fragment, compute) with its words, then each program.
    #[test]
    fn the_hostile_walks() {
        let walks = super::hostile_walks();
        let modules: Vec<(u32, Vec<u32>)> = walks.iter().filter_map(|walk| if let super::Walk::Spirv(stage, words) = walk { Some((*stage, words.clone())) } else { None }).collect();
        let expected = [(super::VERTEX, super::VERTEX_SPIRV), (super::FRAGMENT, super::FRAGMENT_SPIRV), (super::COMPUTE, super::COMPUTE_SPIRV)].map(|(stage, bytes)| (stage, super::words(bytes)));
        assert_eq!(modules, expected);
        assert_eq!(walks.len(), 3 + super::PROGRAMS.len());
        assert!(walks[3..].iter().zip(super::PROGRAMS).all(|(walk, program)| matches!(walk, super::Walk::Glsl(sources) if *sources == program)));
    }

    /// A log's SPIR-V calls (each read without its words) and compilations, in order.
    fn entries(log: Vec<String>) -> Vec<String> {
        log.into_iter().filter(|line| line.starts_with("spirv_") || line.starts_with("glsl_to_nir")).map(|line| line.split(" words ").next().unwrap_or_default().to_string()).collect()
    }

    /// A compilation's line, of the sources given (each stage's text or "none").
    fn compiled_line(sources: [Option<&str>; STAGES]) -> String {
        format!("glsl_to_nir {}", sources.map(|source| source.unwrap_or("none")).join(" "))
    }

    /// Two rounds of the hostile caller over a compiler that makes everything: in each, the three modules' walks with
    /// the arguments their cases' seeds pick (worked by a separate script of SplitMix64 and the walk's picks, sharing
    /// no code with the suite: case c of round r picks by r * 0x2545F4914F6CDD1D + c), then each program compiled.
    #[test]
    fn the_hostile_rounds_pick_by_each_cases_seed() {
        let compiler = Logged::new();
        let made = super::hostile_rounds(&compiler, 2);
        assert_eq!(made, super::METHODS.into_iter().collect(), "every method made something");
        let (key, flatten) = ("spirv_shader_key read".to_string(), "spirv_common_flatten common read".to_string());
        let read = |stage: u32, alpha: bool| format!("spirv_read stage {stage} entry \"main\" alpha {alpha}");
        let spirv: [Vec<String>; 6] = [
            vec![read(0, false), key.clone(), common_form_line("read", 1, &ranges([(1000, 64), (1000, 64), (1000, 64), (1000, 16)]))],
            vec![read(1, false), common_form_line("read", 4, &ranges([(2, 0), (2, 0), (0, 64), (2, 64)])), flatten.clone()],
            vec![read(2, true), key.clone(), common_form_line("read", 0, &ranges([(4, u32::MAX), (0, 64), (4, 1), (4, 64)])), flatten.clone()],
            vec![read(0, true), key, common_form_line("read", 4, &ranges([(0, u32::MAX), (64, 16), (0, 0), (0, 16)])), flatten],
            vec![read(1, true), common_form_line("read", 2, &ranges([(0, 16), (0, 1), (31, 64), (31, u32::MAX)]))],
            vec![read(2, false), common_form_line("read", 31, &ranges([(0, 1), (2, 1), (2, 16), (2, 0)]))],
        ];
        let mut expected = Vec::new();
        for round in spirv.chunks(3) {
            expected.extend(round.iter().flatten().cloned());
            expected.extend(super::PROGRAMS.map(compiled_line));
        }
        assert_eq!(entries(compiler.0.into_inner()), expected);
    }

    /// Picks of exactly `numbers`, then of 0 for ever.
    fn then_zeros<const N: usize>(numbers: [u64; N]) -> Picks {
        Picks::from_numbers(numbers.into_iter().chain(std::iter::repeat(0)))
    }

    /// The first line a fuzz of one walk over a compiler that makes everything logs, with the picks `picks`.
    fn first_of_one_walk(mut picks: Picks) -> String {
        let compiler = Logged::new();
        let _ = super::fuzz(&compiler, &mut picks, 1);
        compiler.0.into_inner().into_iter().next().unwrap_or_default()
    }

    /// The line of a module read of `stage`, its words `words`, with alpha to one (the first answer, as the picks after
    /// the walk's own are 0).
    fn read_line(stage: u32, words: &[u32]) -> String {
        format!("spirv_read stage {stage} entry \"main\" alpha true words {words:?}")
    }

    /// The fuzz's walks from changed SPIR-V (picks 0 to 3): the module picked (1 the fragment, 0 the vertex, 2 the
    /// compute), read with the bits picked changed: one flip (answer 0) of bit 3 of word 5; two of bit 31 of word 7
    /// and bit 0 of word 9; four of bits 4 to 7 of words 10 to 13; three, of which two flip one bit back.
    #[test]
    fn the_fuzz_reads_the_changed_words() {
        let module = |bytes| super::words(bytes);
        let mut fragment = module(super::FRAGMENT_SPIRV);
        fragment[5] ^= 0b1000;
        assert_eq!(first_of_one_walk(then_zeros([0, 1, 0, 5, 3])), read_line(super::FRAGMENT, &fragment));
        let mut vertex = module(super::VERTEX_SPIRV);
        vertex[7] ^= 0x8000_0000;
        vertex[9] ^= 1;
        assert_eq!(first_of_one_walk(then_zeros([1, 0, 1, 7, 31, 9, 0])), read_line(super::VERTEX, &vertex));
        let mut compute = module(super::COMPUTE_SPIRV);
        for (at, bit) in [(10, 4), (11, 5), (12, 6), (13, 7)] {
            compute[at] ^= 1 << bit;
        }
        assert_eq!(first_of_one_walk(then_zeros([2, 2, 3, 10, 4, 11, 5, 12, 6, 13, 7])), read_line(super::COMPUTE, &compute));
        let mut fragment = module(super::FRAGMENT_SPIRV);
        fragment[21] ^= 0b100;
        assert_eq!(first_of_one_walk(then_zeros([3, 1, 2, 20, 1, 20, 1, 21, 2])), read_line(super::FRAGMENT, &fragment));
    }

    /// The modules by place as `modules`' doc gives them: the vertex (stage 0), fragment (1) and compute (2) files' words,
    /// read here from the files themselves.
    fn stated_modules() -> [(u32, Vec<u32>); 3] {
        let words = |bytes: &[u8]| bytes.as_chunks::<4>().0.iter().map(|word| u32::from_le_bytes(*word)).collect::<Vec<u32>>();
        [(0, words(include_bytes!("spirv/vertex.spv"))), (1, words(include_bytes!("spirv/fragment.spv"))), (2, words(include_bytes!("spirv/compute.spv")))]
    }

    /// The fuzz's walk from a module as it is (pick 4) reads each module picked as it is; the walk from changed SPIR-V
    /// (each of picks 0 to 3) reads each module picked with the one bit picked (bit 0 of word 0) changed.
    #[test]
    fn the_fuzz_reads_every_module_picked() {
        for (module, (stage, words)) in stated_modules().into_iter().enumerate() {
            let module = u64::try_from(module).expect("a place of 64 bits");
            assert_eq!(first_of_one_walk(then_zeros([4, module])), read_line(stage, &words), "module {module} as it is");
            let mut changed = words.clone();
            changed[0] ^= 1;
            for walk in 0..4 {
                assert_eq!(first_of_one_walk(then_zeros([walk, module, 0, 0, 0])), read_line(stage, &changed), "module {module} changed, walk {walk}");
            }
        }
    }

    /// A source with its first digit made 7.
    fn first_digit_seven(text: &str) -> String {
        let at = text.find(|c: char| c.is_ascii_digit()).expect("a digit");
        format!("{}7{}", &text[..at], &text[at + 1..])
    }

    /// The fuzz's walks from a program as it is (picks 6 and 7) compile each program picked as it is; the walk from
    /// changed GLSL (pick 5) compiles each program picked with one digit changed: the first digit of its first stage's
    /// source made 7.
    #[test]
    fn the_fuzz_compiles_every_program_picked() {
        for (program, sources) in super::picks_tests::stated_programs().into_iter().enumerate() {
            let place = u64::try_from(program).expect("a place of 64 bits");
            for walk in [6, 7] {
                assert_eq!(first_of_one_walk(then_zeros([walk, place])), compiled_line(sources), "program {program}, walk {walk}");
            }
            let first = sources.iter().position(Option::is_some).expect("a stage");
            let changed = first_digit_seven(sources[first].unwrap_or_default());
            let mut expected: [Option<&str>; STAGES] = sources;
            expected[first] = Some(changed.as_str());
            let stage = u64::try_from(first).expect("a place of 64 bits");
            assert_eq!(first_of_one_walk(then_zeros([5, place, 0, stage, 0, 7])), compiled_line(expected), "program {program} changed");
        }
    }

    /// The common form takes every unit picked, a variant flattened every count of points picked, and each stage's
    /// squares every place, largest size and block picked.
    #[test]
    fn the_walks_pass_every_unit_and_size_picked() {
        use super::picks_tests::then_zeros as zeros_after;
        let numbers = ["0", "1", "2", "4", "31", "32", "64", "1000", "4294967295"];
        let floats = ["0", "1", "64", "-1", "340282350000000000000000000000000000000", "inf", "NaN"];
        for (place, number) in numbers.into_iter().enumerate() {
            let at = u64::try_from(place).expect("a place of 64 bits");
            let compiler = Logged::new();
            spirv_walk(&compiler, 0, &[7], &mut zeros_after(vec![1, 1, at, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1]), &mut Calls::new());
            let set: u32 = number.parse().expect("a number");
            assert!(compiler.0.borrow().contains(&common_form_line("read", set, &ranges([(0, 64); 4]))), "{:?}", compiler.0);
            let form = VariantForm { shader: Some("v".to_string()), result: 0, key: Vec::new(), bindings: Vec::new() };
            super::flatten_variant(&compiler, form, &mut zeros_after(vec![1, at]), &mut Calls::new());
            assert_eq!(compiler.0.borrow().last(), Some(&format!("variant_flatten v points {number}")));
            let (largest, block) = (place % floats.len(), (place + 4) % numbers.len());
            let picked = || zeros_after(vec![at, u64::try_from(largest).expect("small"), u64::try_from(block).expect("small")]);
            let prepared = "p".to_string();
            let _ = (super::vertex::<Logged>().squares.expect("squares").1)(&compiler, &prepared, &mut picked());
            let _ = (super::tess_evaluation::<Logged>().squares.expect("squares").1)(&compiler, &prepared, &mut picked());
            let _ = (super::geometry::<Logged>().squares.expect("squares").1)(&compiler, &prepared, &mut picked());
            let tail = format!("p at {number} largest {}", floats[largest]);
            let expected = [
                format!("prepared_vertex_points_as_squares {tail}"),
                format!("prepared_tess_evaluation_points_as_squares {tail}"),
                format!("prepared_geometry_points_as_squares block {} {tail}", numbers[block]),
            ];
            assert_eq!(compiler.0.borrow()[compiler.0.borrow().len() - 3..], expected);
        }
    }

    /// With every third answer, a stage is drawn three times and its pass-through program once.
    #[test]
    fn a_stage_is_drawn_the_count_picked() {
        let compiler = Logged::new();
        let mut sources = [None; STAGES];
        sources[0] = Some("v");
        glsl_walk(&compiler, sources, &mut every(2), &mut Calls::new());
        let log = compiler.0.into_inner();
        let count = |start: &str| log.iter().filter(|line| line.starts_with(start)).count();
        assert_eq!((count("prepared_vertex_variant"), count("made_variant pass through")), (3, 1), "{log:?}");
    }

    /// The fuzz's walk from changed GLSL (pick 5): the program picked compiled with the digits picked changed: in the
    /// first program, one change, in its vertex source, of its first digit (the 4 of "#version 450") to 7; in the
    /// second (a compute source alone), two: one in the vertex stage (which has no source: nothing), then the second
    /// digit of the compute source (the 5 of "#version 450") to 9.
    #[test]
    fn the_fuzz_compiles_the_changed_sources() {
        let vertex = super::VERTEX_SOURCE.replacen("#version 450", "#version 750", 1);
        let expected = compiled_line([Some(vertex.as_str()), Some(super::FRAGMENT_SOURCE), None, None, None, None]);
        assert_eq!(first_of_one_walk(then_zeros([5, 0, 0, 0, 0, 7])), expected);
        let compute = super::COMPUTE_SOURCE.replacen("#version 450", "#version 490", 1);
        let expected = compiled_line([None, None, Some(compute.as_str()), None, None, None]);
        assert_eq!(first_of_one_walk(then_zeros([5, 1, 1, 0, 2, 1, 9])), expected);
        let evaluation = super::EVALUATION_SOURCE.replacen("#version 450", "#version 451", 1);
        let last = super::PROGRAMS[6];
        let expected = compiled_line([last[0], last[1], None, None, last[4], Some(evaluation.as_str())]);
        assert_eq!(first_of_one_walk(then_zeros([5, 6, 0, 5, 2, 1])), expected);
    }

    /// The fuzz takes as many walks as asked: three walks of picks of 0 each read one changed module.
    #[test]
    fn the_fuzz_takes_the_walks_asked() {
        let compiler = Logged::new();
        let _ = super::fuzz(&compiler, &mut then_zeros([]), 3);
        let reads = compiler.0.into_inner().iter().filter(|line| line.starts_with("spirv_read")).count();
        assert_eq!(reads, 3);
    }

    /// A SPIR-V file's words, little-endian; the modules are of the vertex, fragment and compute stages, each a module (its
    /// first word SPIR-V's magic number).
    #[test]
    fn words_and_modules() {
        assert_eq!(super::words(&[1, 0, 0, 0, 0, 0, 0, 0x80, 9]), [1, 0x8000_0000]);
        let modules = super::modules();
        assert_eq!(modules.iter().map(|(stage, _)| *stage).collect::<Vec<_>>(), [super::VERTEX, super::FRAGMENT, super::COMPUTE]);
        assert!(modules.iter().all(|(_, words)| words.first() == Some(&0x0723_0203)));
    }

    /// The hostile caller's judge: a compiler that makes everything passes; one whose made programs have no key fails,
    /// naming the method.
    #[test]
    fn every_method_is_called_judges_what_was_made() {
        super::every_method_is_called(Logged::new());
        let refused = std::panic::catch_unwind(|| super::every_method_is_called(crate::lies::Lying::telling(Logged::new(), crate::lies::Lie::MadeKeyNone)));
        let message = refused.err().and_then(|payload| payload.downcast_ref::<String>().cloned()).unwrap_or_default();
        assert!(message.contains("against every method") && message.contains("\"made_key\""), "{message}");
    }

    /// The fuzzing over a compiler that makes everything: every method makes something and every choice is given every
    /// value in 4000 walks of seed 1, so its judge passes; over one whose made programs have no key, it fails.
    #[test]
    fn the_fuzzing_judges_what_was_made() {
        let mut picks = Picks::new(super::FUZZ_SEED);
        let made = super::fuzz(&Logged::new(), &mut picks, super::FUZZ_WALKS);
        assert_eq!(made.0, super::METHODS.into_iter().collect(), "every method made something");
        assert_eq!(picks.unreached(), Vec::<String>::new());
        let refused = std::panic::catch_unwind(|| super::fuzz_from_the_environment(crate::lies::Lying::telling(Logged::new(), crate::lies::Lie::MadeKeyNone)));
        assert!(refused.is_err(), "no made program's key fails the fuzzing");
    }

    /// The number a variable names, else the default; a value naming no number is refused. A variable no environment
    /// sets gives the default.
    #[test]
    fn a_number_is_named_or_the_default() {
        assert_eq!(super::given("WCONTAINERS_NAMED_BY_NO_ENVIRONMENT", 7), 7);
        assert_eq!(super::number_or("X", None, 7), 7);
        assert_eq!(super::number_or("X", Some("12".to_string()), 7), 12);
        let refused = std::panic::catch_unwind(|| super::number_or("X", Some("twelve".to_string()), 7));
        let message = refused.err().and_then(|payload| payload.downcast_ref::<String>().cloned()).unwrap_or_default();
        assert_eq!(message, "X names a number, not twelve");
    }

    /// Where a stage draws its points as squares, the squares' arguments are picked: the geometry stage's block too.
    #[test]
    fn the_squares_take_their_picked_arguments() {
        let compiler = Logged::new();
        let mut sources = [None; STAGES];
        sources[3] = Some("g");
        // Every answer the seventh of its list, wrapping around: every yes, the squares at 64 (NUMBERS), largest not a
        // number (FLOATS), the block 64.
        glsl_walk(&compiler, sources, &mut every(6), &mut Calls::new());
        let log = compiler.0.into_inner();
        assert!(log.contains(&"prepared_geometry_points_as_squares block 64 prepared received 3 at 64 largest NaN".to_string()), "{log:?}");
    }
}

#[cfg(test)]
mod held {
    use super::METHODS;

    /// Every suite function over a compiler (each `pub fn name<M: MesaCompiler>(compiler: M)` of the suite's files,
    /// read from their own text) has its lie: `tests!` runs it over a lying compiler and requires it to refuse. A suite
    /// function no wrong compiler fails states nothing.
    #[test]
    fn every_suite_function_refuses_a_lie() {
        let suite = include_str!("suite.rs");
        let functions: Vec<&str> = [suite, include_str!("right.rs"), include_str!("read_out.rs")]
            .iter()
            .flat_map(|text| text.lines())
            .filter_map(|line| line.strip_prefix("pub fn ")?.strip_suffix("<M: MesaCompiler>(compiler: M) {"))
            .collect();
        assert!(functions.contains(&"every_argument_tells") && functions.contains(&"transforms_right") && functions.contains(&"flat_layout_right"), "the functions are read from each file: {functions:?}");
        let without: Vec<&&str> = functions.iter().filter(|name| !suite.contains(&format!("        fn {name}_refuses_a_lie() {{"))).collect();
        assert!(without.is_empty(), "suite functions with no lie: {without:?}");
    }

    /// The names of the methods of `MesaCompiler` that take the compiler (`self` first), read from the interface file's
    /// own text (each `fn` line inside the `pub trait MesaCompiler` block): the reference METHODS is held to, sharing no
    /// code with this suite.
    fn trait_methods() -> Vec<String> {
        let mut names = Vec::new();
        let mut inside = false;
        for line in include_str!("../interface.rs").lines() {
            if line.starts_with("pub trait MesaCompiler") {
                inside = true;
            } else if line == "}" {
                inside = false;
            } else if inside && let Some(declared) = line.strip_prefix("    fn ") {
                let (name, rest) = declared.split_once('(').unwrap_or_default();
                if rest.starts_with("&self") || rest.starts_with("self") {
                    names.push(name.split('<').next().unwrap_or_default().to_string());
                }
            }
        }
        names
    }

    /// Each constant of the flat form's `enum wc_storage_format`, its name (`WC_FORMAT_` dropped) to its value, read
    /// from the constants file's own text.
    fn storage_format_names() -> std::collections::BTreeMap<String, u32> {
        let lines: Vec<&str> = include_str!("../constants.rs").lines().collect();
        lines
            .windows(2)
            .filter(|pair| pair[0].ends_with(" of `enum wc_storage_format`."))
            .filter_map(|pair| {
                let name = pair[0].split('`').nth(1)?.strip_prefix("WC_FORMAT_")?;
                Some((name.to_string(), pair[1].split(" = ").nth(1)?.strip_suffix(';')?.parse().ok()?))
            })
            .collect()
    }

    /// The flat form's name of a GLSL image format qualifier, by the GLSL 4.50 table of format qualifiers (§4.4.6.2):
    /// the qualifier's channels and bits, then its kind by its suffix (`f` float, `i` signed, `ui` unsigned, `_snorm`
    /// signed normalized, none unsigned normalized); `r11f_g11f_b10f` is the one packed float format, of unsigned
    /// floats; an image naming none is of none.
    fn flat_name_of(qualifier: &str) -> String {
        if qualifier.is_empty() {
            return "NONE".to_string();
        }
        if qualifier == "r11f_g11f_b10f" {
            return "RG11B10_UFLOAT".to_string();
        }
        let (channels, kind) = if let Some(channels) = qualifier.strip_suffix("_snorm") {
            (channels, "SNORM")
        } else if let Some(channels) = qualifier.strip_suffix("ui") {
            (channels, "UINT")
        } else if let Some(channels) = qualifier.strip_suffix('i') {
            (channels, "SINT")
        } else if let Some(channels) = qualifier.strip_suffix('f') {
            (channels, "FLOAT")
        } else {
            (qualifier, "UNORM")
        };
        format!("{}_{kind}", channels.replace('_', "").to_uppercase())
    }

    /// The image type prefix of a GLSL format qualifier's kind (GLSL 4.50 §4.4.6.2: an integer format names an `iimage`,
    /// an unsigned one a `uimage`, every other an `image`).
    fn prefix_of(qualifier: &str) -> &'static str {
        if qualifier.ends_with("ui") {
            "u"
        } else if qualifier.ends_with('i') {
            "i"
        } else {
            ""
        }
    }

    /// The rule above on qualifiers worked by hand: one of each kind and each packed format.
    #[test]
    fn the_qualifier_rule_names_each_kind() {
        let worked = [
            ("rgba32f", "RGBA32_FLOAT", ""),
            ("rg16", "RG16_UNORM", ""),
            ("r8_snorm", "R8_SNORM", ""),
            ("rgba16i", "RGBA16_SINT", "i"),
            ("rg8ui", "RG8_UINT", "u"),
            ("rgb10_a2", "RGB10A2_UNORM", ""),
            ("rgb10_a2ui", "RGB10A2_UINT", "u"),
            ("r11f_g11f_b10f", "RG11B10_UFLOAT", ""),
            ("", "NONE", ""),
        ];
        for (qualifier, name, prefix) in worked {
            assert_eq!((flat_name_of(qualifier), prefix_of(qualifier)), (name.to_string(), prefix), "{qualifier}");
        }
    }

    /// IMAGE_FORMATS, which `declared_kinds_right` declares an image of each of, pairs each GLSL qualifier with the
    /// flat form's format of that qualifier and its image type's prefix, and lists every storage format of the flat form
    /// (but WC_FORMAT_OTHER, the value for a format the flat form has none for, which no GLSL name gives) once.
    #[test]
    fn the_image_formats_are_the_flat_forms() {
        let names = storage_format_names();
        for (qualifier, prefix, format) in crate::right::IMAGE_FORMATS {
            let name = flat_name_of(qualifier);
            assert_eq!(names.get(&name), Some(&format), "IMAGE_FORMATS' format of {qualifier:?}: the flat form's {name}");
            assert_eq!(prefix, prefix_of(qualifier), "IMAGE_FORMATS' prefix of {qualifier:?}");
        }
        let formats: std::collections::BTreeSet<u32> = crate::right::IMAGE_FORMATS.iter().map(|(_, _, format)| *format).collect();
        let expected: std::collections::BTreeSet<u32> = names.iter().filter(|(name, _)| *name != "OTHER").map(|(_, value)| *value).collect();
        assert_eq!(formats, expected, "IMAGE_FORMATS against the flat form's storage formats");
        assert_eq!(formats.len(), crate::right::IMAGE_FORMATS.len(), "a format listed twice");
    }

    /// The textures' levels, worked by hand from 8x8: each half the one before, down to 1x1.
    #[test]
    fn the_levels_halve_down_to_one() {
        assert_eq!(crate::right::levels(), [[8, 8, 1], [4, 4, 1], [2, 2, 1], [1, 1, 1]]);
    }

    /// A table whose rows are each their own passes; one holding a row twice is refused, naming the table.
    #[test]
    fn a_table_holding_a_row_twice_is_refused() {
        super::each_row_its_own(["a", "b", "c"].into_iter(), "the rows");
        let refused = std::panic::catch_unwind(|| super::each_row_its_own(["a", "b", "a"].into_iter(), "the rows"));
        let message = refused.err().and_then(|payload| payload.downcast_ref::<String>().cloned()).unwrap_or_default();
        assert!(message.contains("each row of the rows its own: [\"a\", \"b\", \"a\"]"), "{message}");
    }

    /// METHODS, which `every_method_is_called` and the fuzzing hold reached, is every method of the trait, each once.
    #[test]
    fn the_suites_methods_are_the_traits() {
        let declared = trait_methods();
        let names: std::collections::BTreeSet<&str> = declared.iter().map(String::as_str).collect();
        let listed: std::collections::BTreeSet<&str> = METHODS.iter().copied().collect();
        assert_eq!(listed, names, "METHODS against the trait's own methods");
        assert_eq!(METHODS.len(), declared.len(), "a name listed twice in METHODS");
    }
}
