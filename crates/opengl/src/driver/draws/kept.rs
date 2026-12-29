//! What a context made for one call is found again for the next by everything it was made from. Each test here uses one context
//! several times, one use unlike an earlier one in one input of its key alone, and each use gives what is bound then.

use super::primitives::layers_of;
use super::seen::image;
use super::settings::{filled, near};
use super::stages::{PLAIN, plain_sampler, view_of};
use super::streamed::{Streams, bind as stream_into, numbers, streaming, target, value};
use super::*;
use crate::draw::Variant;
use crate::draw::tests::Own;
use std::collections::BTreeSet;
use values::MesaPrim as P;
use values::MesaShaderStage as S;
use values::QueryType as Q;
use wcontainers_gpu_conformance::keys::Apart;

/// An input of a program's key: the stage of the program and the field.
type Input = (Stage, &'static str);

/// Names each test with the inputs its uses tell apart, one alone each time, which the test holds itself to ([`Uses::told`]).
macro_rules! inputs_told_apart {
    ($($name:ident: $($field:literal of $($stage:ident)*),*;)*) => {
        on_each_device! { ; $($name)* }
        const TOLD: &[(&str, &[Input])] = &[$((stringify!($name), &[$($((Stage::$stage, $field)),*),*])),*];
    };
}

inputs_told_apart! {
    channels_are_those_of_the_view_bound_then:
        "swizzles" of Vertex TessControl TessEvaluation Geometry Fragment Compute;
    layers_are_those_of_the_view_bound_then:
        "texture_layers" of Vertex TessControl TessEvaluation Geometry Fragment Compute;
    a_border_is_that_of_the_sampler_bound_then: "border" of Vertex TessEvaluation Fragment Compute;
    a_bias_is_that_of_the_sampler_bound_then: "lod_bias" of Vertex TessEvaluation Fragment Compute;
    integers_are_taken_as_the_sampler_bound_then_says:
        "nearest.wrap" of Vertex TessControl TessEvaluation Geometry Fragment Compute,
        "nearest.mipmapped" of Vertex TessControl TessEvaluation Geometry Fragment Compute,
        "nearest.min_lod" of Vertex TessControl TessEvaluation Geometry Fragment Compute,
        "nearest.max_lod" of Vertex TessControl TessEvaluation Geometry Fragment Compute,
        "nearest.border" of Vertex TessControl TessEvaluation Geometry Fragment Compute;
    a_picture_is_read_beside_one_of_integers:
        "nearest" of Vertex TessControl TessEvaluation Geometry Fragment Compute,
        "nearest.unit" of Vertex TessControl TessEvaluation Geometry Fragment Compute;
    an_image_is_written_in_the_format_bound_then:
        "image_formats" of Vertex TessControl TessEvaluation Geometry Fragment Compute;
    a_picture_is_read_while_one_is_bound:
        "unbound_images" of Vertex TessControl TessEvaluation Geometry Fragment Compute;
    a_picture_lies_as_the_viewport_set_then_says:
        "transform.flip_y" of Vertex TessEvaluation Geometry,
        "transform.half_z" of Vertex TessEvaluation Geometry,
        "transform.reverse_z" of Vertex TessEvaluation Geometry;
    a_primitive_is_clipped_by_the_distances_enabled_then: "unclipped" of Vertex TessEvaluation Geometry;
    a_value_goes_to_the_fragments_as_they_take_it: "interpolation" of Vertex TessEvaluation Geometry;
    an_attribute_is_read_from_where_it_lies_then: "pulled" of Vertex;
    an_attribute_is_unpacked_as_its_format_says_then: "packed" of Vertex;
    a_vertex_program_is_run_for_a_buffer_and_for_none: "streamed" of Vertex;
    an_output_meets_the_targets_set_then: "targets" of Fragment;
    a_blend_weighs_by_the_constant_set_then: "second_source" of Fragment;
    a_program_knows_the_samples_of_the_target_set_then: "samples" of Fragment;
    a_program_is_told_the_layer_the_stage_before_names: "named_layer" of Fragment;
    a_program_is_told_the_place_in_the_point_drawn_then: "point_coord" of Fragment;
    an_input_is_nought_where_the_stage_before_writes_none: "unwritten" of Fragment;
    a_program_is_drawn_alike_counted_and_uncounted: "counting" of Fragment;
    a_patch_is_of_the_points_set_then: "points_in" of TessControl TessEvaluation;
    a_patch_is_cut_as_the_evaluation_program_bound_then_says: "tessellator" of TessControl;
}

/// What no draw changes in a stage's variants: what the stage's programs have none of, and what a program itself
/// says, the layer it names.
fn never(stage: Stage) -> &'static [&'static str] {
    match stage {
        Stage::Vertex => &[
            "targets",
            "second_source",
            "points_in",
            "tessellator",
            "samples",
            "named_layer",
            "point_coord",
            "unwritten",
            "counting",
        ],
        Stage::TessControl => &[
            "unclipped",
            "transform.flip_y",
            "transform.half_z",
            "transform.reverse_z",
            "interpolation",
            "pulled",
            "streamed",
            "targets",
            "border",
            "lod_bias",
            "second_source",
            "packed",
            "samples",
            "named_layer",
            "point_coord",
            "unwritten",
            "counting",
        ],
        Stage::TessEvaluation => &[
            "pulled",
            "streamed",
            "targets",
            "second_source",
            "packed",
            "tessellator",
            "samples",
            "named_layer",
            "point_coord",
            "unwritten",
            "counting",
        ],
        Stage::Geometry => &[
            "pulled",
            "streamed",
            "targets",
            "border",
            "lod_bias",
            "second_source",
            "packed",
            "points_in",
            "tessellator",
            "samples",
            "named_layer",
            "point_coord",
            "unwritten",
            "counting",
        ],
        Stage::Fragment => &[
            "unclipped",
            "transform.flip_y",
            "transform.half_z",
            "transform.reverse_z",
            "interpolation",
            "pulled",
            "streamed",
            "packed",
            "points_in",
            "tessellator",
        ],
        Stage::Compute => &[
            "unclipped",
            "transform.flip_y",
            "transform.half_z",
            "transform.reverse_z",
            "interpolation",
            "pulled",
            "streamed",
            "targets",
            "second_source",
            "packed",
            "points_in",
            "tessellator",
            "samples",
            "named_layer",
            "point_coord",
            "unwritten",
            "counting",
        ],
    }
}

/// Each input of a program's key, of each stage, is told apart by a test here or is one no draw changes, and none is both: a field
/// added to a key without a test is missing here, and one taken away is one too many.
#[test]
fn each_input_of_a_programs_key_has_its_test() {
    let every = <Variant as Apart<Own>>::parts();
    let all = Stage::ALL.map(|stage| every.iter().map(move |f| (stage as usize, f.as_str())));
    let all: BTreeSet<_> = all.into_iter().flatten().collect();
    let told = TOLD.iter().flat_map(|(_, inputs)| inputs.iter());
    let told: BTreeSet<_> = told
        .map(|&(stage, field)| (stage as usize, field))
        .collect();
    let never = Stage::ALL.map(|stage| never(stage).iter().map(move |&f| (stage as usize, f)));
    let never: BTreeSet<_> = never.into_iter().flatten().collect();
    assert_eq!(told.intersection(&never).count(), 0);
    assert_eq!(told.union(&never).copied().collect::<BTreeSet<_>>(), all);
}

/// The uses a test makes of one context, and which inputs of the programs' keys each new one changed, one alone, from an earlier.
struct Uses<'g, B: HostWindows> {
    gl: &'g Gl<B>,
    made: Vec<(crate::shaders::ShaderId, Variant)>,
    stages: std::collections::HashMap<crate::shaders::ShaderId, Stage>,
    told: BTreeSet<(usize, String)>,
}

impl<'g, B: HostWindows> Uses<'g, B> {
    fn of(gl: &'g Gl<B>) -> Self {
        Uses {
            gl,
            made: Vec::new(),
            stages: Default::default(),
            told: BTreeSet::new(),
        }
    }

    /// Notes what the last use made: a variant unlike an earlier one of its program in one input alone.
    fn note(&mut self) {
        let set = self.gl.context.set.borrow();
        for shader in set.shaders.iter().flatten() {
            self.stages.insert(shader.prepared.key, shader.stage);
        }
        let all = set.programs.variants();
        let new: Vec<_> = all.into_iter().filter(|v| !self.made.contains(v)).collect();
        for (id, variant) in &new {
            let Some(&stage) = self.stages.get(id) else {
                continue;
            };
            // What is never changed is what it is by default, but for what the device or the program itself says.
            let set = Apart::<Own>::apart(variant, &Variant::default());
            let says = |f: &str| f == "named_layer" || f.starts_with("nearest");
            let of_none = |f: &&str| set.contains(*f) && !says(f);
            let changed: Vec<_> = never(stage).iter().copied().filter(of_none).collect();
            assert_eq!(changed, [""; 0], "{stage:?}");
            for (_, other) in self.made.iter().chain(&new).filter(|(of, _)| of == id) {
                let apart = Apart::<Own>::apart(variant, other);
                if apart.len() == 1 {
                    let one = apart.into_iter().map(|part| (stage as usize, part));
                    self.told.extend(one);
                }
            }
        }
        self.made.extend(new);
    }

    /// The uses told apart the inputs `name` is listed with.
    fn told(&self, name: &str) {
        let (_, listed) = TOLD
            .iter()
            .find(|(of, _)| *of == name)
            .expect("a test listed");
        for &(stage, field) in *listed {
            let seen = self.told.contains(&(stage as usize, field.into()));
            assert!(
                seen,
                "{field} of {stage:?} never changed alone: {:?}",
                self.told
            );
        }
    }
}

/// Gallium's name of a stage.
pub(super) fn named(stage: Stage) -> S {
    match stage {
        Stage::Vertex => S::MESA_SHADER_VERTEX,
        Stage::Fragment => S::MESA_SHADER_FRAGMENT,
        Stage::Compute => S::MESA_SHADER_COMPUTE,
        Stage::Geometry => S::MESA_SHADER_GEOMETRY,
        Stage::TessControl => S::MESA_SHADER_TESS_CTRL,
        Stage::TessEvaluation => S::MESA_SHADER_TESS_EVAL,
    }
}

/// Which stages a draw has beside the vertex and the fragment stage: tessellation, a geometry stage.
pub(super) type Chain = (bool, bool);
const CHAINS: [Chain; 4] = [(false, false), (true, false), (false, true), (true, true)];

/// The chains in which a program of each stage is found by a key of its own: drawn, or run for the stages after it.
pub(super) const EVERY: [(Stage, &[Chain]); 6] = [
    (
        Stage::Vertex,
        &[(false, false), (false, true), (true, false)],
    ),
    (Stage::TessControl, &[(true, false)]),
    (Stage::TessEvaluation, &[(true, false), (true, true)]),
    (Stage::Geometry, &[(false, true), (true, true)]),
    (Stage::Fragment, &[(false, false), (true, true)]),
    (Stage::Compute, &[]),
];

/// One chain a stage.
const ONE_EACH: [(Stage, &[Chain]); 6] = [
    (Stage::Vertex, &[(false, false)]),
    (Stage::TessControl, &[(true, false)]),
    (Stage::TessEvaluation, &[(true, false)]),
    (Stage::Geometry, &[(false, true)]),
    (Stage::Fragment, &[(false, false)]),
    (Stage::Compute, &[]),
];

/// The same of the stages whose programs may read helper constants: an evaluation program only before a geometry program.
const WITH_CONSTANTS: [(Stage, &[Chain]); 4] = [
    (Stage::Vertex, &[(false, false), (false, true)]),
    (Stage::TessEvaluation, &[(true, true)]),
    (Stage::Fragment, &[(false, false)]),
    (Stage::Compute, &[]),
];

/// Binds programs through `chain` that fill the picture, of which the one of `stage` gives the two values `values` it declares
/// what it needs for by `declared`; each value goes through the later stages to a target of its own.
pub(super) fn giving<B: HostWindows>(
    gl: &Gl<B>,
    chain: Chain,
    stage: Stage,
    declared: &str,
    values: [&str; 2],
) {
    let of = |at: Stage| {
        let [a, b] = if at == stage {
            values
        } else {
            ["vec4(0.0)"; 2]
        };
        let declared = if at == stage { declared } else { "" };
        (declared.to_owned(), format!("vec4 a = {a}; vec4 b = {b};"))
    };
    let (declared, own) = of(Stage::Vertex);
    let vertex = format!(
        "#version 430
{declared}
layout(location = 0) flat out vec4 va; layout(location = 1) flat out vec4 vb;
void main() {{
    gl_Position = vec4(vec2(gl_VertexID & 1, gl_VertexID >> 1) * 4.0 - 1.0, 0.0, 1.0);
    {own} va = a; vb = b;
}}"
    );
    let (declared, own) = of(Stage::TessControl);
    let control = format!(
        "#version 430
layout(vertices = 3) out;
{declared}
layout(location = 0) flat in vec4 va[]; layout(location = 1) flat in vec4 vb[];
layout(location = 0) out vec4 ca[]; layout(location = 1) out vec4 cb[];
void main() {{
    gl_out[gl_InvocationID].gl_Position = gl_in[gl_InvocationID].gl_Position;
    gl_TessLevelInner[0] = gl_TessLevelOuter[0] = gl_TessLevelOuter[1] = gl_TessLevelOuter[2] = 1.0;
    {own} ca[gl_InvocationID] = a + va[gl_InvocationID]; cb[gl_InvocationID] = b + vb[gl_InvocationID];
}}"
    );
    let (declared, own) = of(Stage::TessEvaluation);
    let evaluation = format!(
        "#version 430
layout(triangles) in;
{declared}
layout(location = 0) in vec4 ca[]; layout(location = 1) in vec4 cb[];
layout(location = 0) flat out vec4 va; layout(location = 1) flat out vec4 vb;
void main() {{
    vec3 c = gl_TessCoord;
    gl_Position = c.x * gl_in[0].gl_Position + c.y * gl_in[1].gl_Position + c.z * gl_in[2].gl_Position;
    {own} va = a + ca[0]; vb = b + cb[0];
}}"
    );
    let (declared, own) = of(Stage::Geometry);
    let geometry = format!(
        "#version 430
layout(triangles) in; layout(triangle_strip, max_vertices = 3) out;
{declared}
layout(location = 0) flat in vec4 va[]; layout(location = 1) flat in vec4 vb[];
layout(location = 0) flat out vec4 ga; layout(location = 1) flat out vec4 gb;
void main() {{
    {own}
    for (int i = 0; i < 3; i++) {{
        gl_Position = gl_in[i].gl_Position; ga = a + va[i]; gb = b + vb[i]; EmitVertex();
    }}
}}"
    );
    let (declared, own) = of(Stage::Fragment);
    let fragment = format!(
        "#version 430
{declared}
layout(location = 0) flat in vec4 va; layout(location = 1) flat in vec4 vb;
layout(location = 0) out vec4 first; layout(location = 1) out vec4 second;
void main() {{ {own} first = a + va; second = b + vb; }}"
    );
    gl.program(&Sources {
        vertex: Some(&vertex),
        control: chain.0.then_some(control.as_str()),
        evaluation: chain.0.then_some(evaluation.as_str()),
        geometry: chain.1.then_some(geometry.as_str()),
        fragment: Some(&fragment),
        ..Sources::default()
    });
    gl.vertices(&[], &[]);
    gl.context.set_patch_vertices(3);
}

/// Draws such programs into `targets`, and gives a pixel of each.
pub(super) fn given<B: HostWindows>(
    gl: &Gl<B>,
    chain: Chain,
    targets: &[Held<B>; 2],
) -> [[u8; 4]; 2] {
    for target in targets {
        filled(gl, target, [7; 4]);
    }
    let mode = if chain.0 {
        P::MESA_PRIM_PATCHES
    } else {
        P::MESA_PRIM_TRIANGLES
    };
    gl.draw(&drawn(mode), &[(0, 3, 0)]);
    targets.each_ref().map(|target| {
        let got = gl.texels(target, 0, 0, 4);
        std::array::from_fn(|n| got[n])
    })
}

/// The compute program that gives two such values, each to a texel of the image at `slot`, after those `declared` has.
fn computing<B: HostWindows>(gl: &Gl<B>, declared: &str, [a, b]: [&str; 2], slot: u32) {
    gl.program(&Sources {
        compute: Some(&format!(
            "#version 430
layout(local_size_x = 1) in;
{declared}
layout(rgba8, binding = {slot}) writeonly uniform image2D told;
void main() {{ imageStore(told, ivec2(0), {a}); imageStore(told, ivec2(1, 0), {b}); }}"
        )),
        ..Sources::default()
    });
}

/// Dispatches one group of the compute program bound.
pub(super) fn dispatched<B: HostWindows>(gl: &Gl<B>) {
    gl.context.launch_grid(&GridInfo {
        variable_shared_mem: 0,
        work_dim: 1,
        block: [1; 3],
        last_block: [0; 3],
        grid: [1; 3],
        grid_base: [0; 3],
        indirect: None,
        indirect_offset: 0,
        indirect_stride: 0,
        draw_count: 0,
        indirect_draw_count_offset: 0,
        indirect_draw_count: None,
    });
    gl.context.memory_barrier(0);
}

/// A texture an image program writes, of zeros.
fn stored<B: HostWindows>(gl: &Gl<B>, format: u32, width: u32) -> Held<B> {
    let mut template = template_of(PIPE_TEXTURE_2D, [width, 1, 1], 1, format);
    template.bind = PIPE_BIND_SHADER_IMAGE;
    let made = Arc::new(gl.driver.resource_create(&template).expect("a texture"));
    let row = 4 * width;
    gl.write(
        &made,
        0,
        [0, 0, 0, width, 1, 1],
        &vec![0; row as usize],
        row,
    );
    made
}

type View<B> = Arc<<Driver<B> as Gallium>::SamplerView>;
type Sampling<B> = <Driver<B> as Gallium>::Sampler;

/// A picture a program reads: its view, its sampler, and the texel the read then gives.
type Seen<B> = (View<B>, Sampling<B>, [u8; 4]);

pub(super) fn sampler<B: HostWindows>(
    gl: &Gl<B>,
    change: impl FnOnce(&mut SamplerState),
) -> Sampling<B> {
    let mut state = plain_sampler();
    change(&mut state);
    gl.context.create_sampler_state(&state).expect("a sampler")
}

/// Has programs of every stage of `at`, each through the chains named, read two pictures as `kind` by `read` (`@` the
/// name of one), each in turn every one of `seen`, one changed at a time.
fn each_seen_in_turn<B: HostWindows>(
    gl: &Gl<B>,
    uses: &mut Uses<'_, B>,
    at: &[(Stage, &[Chain])],
    (kind, read): (&str, &str),
    seen: &[Seen<B>],
) {
    let targets = [gl.target(), gl.target()];
    gl.framebuffer(&[&targets[0], &targets[1]], None);
    let declared = format!("uniform {kind} s0;\nuniform {kind} s1;");
    let values = [read.replace('@', "s0"), read.replace('@', "s1")];
    let values = values.each_ref().map(String::as_str);
    // Each pair of the two differs from the one before in one of them, and the first comes again at the end.
    let steps = (0..seen.len()).map(|n| [n, 0]);
    let steps: Vec<_> = steps.chain([[0, 0], [0, 1], [0, 0]]).collect();
    for &(stage, chains) in at {
        let slot = named(stage);
        let bind = |[a, b]: [usize; 2]| {
            let two = [&seen[a], &seen[b]];
            gl.context
                .bind_sampler_states(slot, 0, &two.map(|s| Some(&s.1)));
            gl.context
                .set_sampler_views(slot, 0, 2, 0, Some(&two.map(|s| Some(&s.0))));
        };
        if stage == Stage::Compute {
            let told = stored(gl, PIPE_FORMAT_R8G8B8A8_UNORM, 2);
            let picture = image(&told, PIPE_FORMAT_R8G8B8A8_UNORM, (0, 0), [0, 0]);
            gl.context
                .set_shader_images(slot, 0, 1, 0, Some(&[picture]));
            computing(gl, &declared, values, 0);
            for &[a, b] in &steps {
                bind([a, b]);
                dispatched(gl);
                uses.note();
                let want = [seen[a].2, seen[b].2].concat();
                assert_eq!(gl.texels(&told, 0, 0, 4), want, "{stage:?}, {a} and {b}");
            }
            gl.context.set_shader_images(slot, 0, 0, 1, None);
        }
        for &chain in chains {
            giving(gl, chain, stage, &declared, values);
            for &[a, b] in &steps {
                bind([a, b]);
                let got = given(gl, chain, &targets);
                uses.note();
                let want = [seen[a].2, seen[b].2];
                assert_eq!(got, want, "{stage:?} through {chain:?}, {a} and {b}");
            }
        }
        gl.context.set_sampler_views(slot, 0, 0, 2, None);
    }
    gl.ok();
}

/// A texture of one texel, a fifth more of each channel than of the one before.
fn fifths<B: HostWindows>(gl: &Gl<B>, format: u32) -> Held<B> {
    let one = gl.texture(PIPE_TEXTURE_2D, format, [1, 1, 1], 1, 0);
    gl.write(&one, 0, [0, 0, 0, 1, 1, 1], &[51, 102, 153, 204], 4);
    one
}

/// A program drawn again reads the channels of the view bound then in the order that view gives them.
pub(super) fn channels_are_those_of_the_view_bound_then<B: HostWindows>(gl: &Gl<B>) {
    let format = PIPE_FORMAT_R8G8B8A8_UNORM;
    let one = fifths(gl, format);
    let edge = sampler(gl, |_| {});
    let seen = [
        (PLAIN, [51, 102, 153, 204]),
        ([2, 1, 0, PIPE_SWIZZLE_1], [153, 102, 51, 255]),
        ([1, 0, 3, 2], [102, 51, 204, 153]),
    ]
    .map(|(channels, texel)| {
        let of = (PIPE_TEXTURE_2D, format);
        let view = view_of(gl, &one, of, [0, 0], [0, 0], channels);
        (view, edge.clone(), texel)
    });
    let read = ("sampler2D", "textureLod(@, vec2(0.5), 0.0)");
    let mut uses = Uses::of(gl);
    each_seen_in_turn(gl, &mut uses, &EVERY, read, &seen);
    uses.told("channels_are_those_of_the_view_bound_then");
}

/// A program drawn again reads the last layer of the array of samples bound then, however many that has.
fn layers_are_those_of_the_view_bound_then<B: HostWindows>(gl: &Gl<B>) {
    let format = PIPE_FORMAT_R8G8B8A8_UNORM;
    let edge = sampler(gl, |_| {});
    let seen = [2u32, 3, 5].map(|layers| {
        let array = gl.texture(PIPE_TEXTURE_2D_ARRAY, format, [SIDE, SIDE, layers], 1, 4);
        let texel = |layer: u32| [(40 * layers + 5 * layer) as u8, 102, 0, 255];
        for layer in 0..layers {
            layers_of(gl, &array, None, [layer as u16; 2]);
            let colour = texel(layer).map(|v| (f32::from(v) / 255.0).to_bits());
            gl.context
                .clear(PIPE_CLEAR_COLOR0, 0, 0, None, &colour, 0.0, 0);
        }
        let of = (PIPE_TEXTURE_2D_ARRAY, format);
        let view = view_of(gl, &array, of, [0, 0], [0, layers - 1], PLAIN);
        (view, edge.clone(), texel(layers - 1))
    });
    let read = (
        "sampler2DMSArray",
        "texelFetch(@, ivec3(1, 2, textureSize(@).z - 1), 1)",
    );
    let mut uses = Uses::of(gl);
    each_seen_in_turn(gl, &mut uses, &ONE_EACH, read, &seen);
    uses.told("layers_are_those_of_the_view_bound_then");
}

/// A program drawn again gives a texel past the edge the border's colour where the sampler bound then has a border.
fn a_border_is_that_of_the_sampler_bound_then<B: HostWindows>(gl: &Gl<B>) {
    let format = PIPE_FORMAT_R8G8B8A8_UNORM;
    let one = fifths(gl, format);
    let view = view_of(gl, &one, (PIPE_TEXTURE_2D, format), [0, 0], [0, 0], PLAIN);
    let edge = sampler(gl, |_| {});
    let colour = [255u8, 0, 51, 204];
    let border = sampler(gl, |state| {
        state.wrap_s = values::TexWrap(PIPE_TEX_WRAP_CLAMP_TO_BORDER);
        state.border_color = colour.map(|v| (f32::from(v) / 255.0).to_bits());
    });
    let seen = [
        (view.clone(), edge, [51, 102, 153, 204]),
        (view, border, colour),
    ];
    let read = ("sampler2D", "textureLod(@, vec2(1.5, 0.5), 0.0)");
    let mut uses = Uses::of(gl);
    each_seen_in_turn(gl, &mut uses, &WITH_CONSTANTS, read, &seen);
    uses.told("a_border_is_that_of_the_sampler_bound_then");
}

/// A program drawn again reads the level the bias of the sampler bound then moves it to.
pub(super) fn a_bias_is_that_of_the_sampler_bound_then<B: HostWindows>(gl: &Gl<B>) {
    let format = PIPE_FORMAT_R8G8B8A8_UNORM;
    let two = gl.texture(PIPE_TEXTURE_2D, format, [2, 2, 1], 2, 0);
    let texels = [[51u8, 102, 153, 204], [10, 20, 30, 40]];
    gl.write(&two, 0, [0, 0, 0, 2, 2, 1], &texels[0].repeat(4), 8);
    gl.write(&two, 1, [0, 0, 0, 1, 1, 1], &texels[1], 4);
    let view = view_of(gl, &two, (PIPE_TEXTURE_2D, format), [0, 1], [0, 0], PLAIN);
    let seen = [0.0, 1.0].map(|bias| {
        let sampler = sampler(gl, |state| state.lod_bias = bias);
        (view.clone(), sampler, texels[bias as usize])
    });
    let read = ("sampler2D", "textureLod(@, vec2(0.5), 0.0)");
    let mut uses = Uses::of(gl);
    each_seen_in_turn(gl, &mut uses, &WITH_CONSTANTS, read, &seen);
    uses.told("a_bias_is_that_of_the_sampler_bound_then");
}

/// A program drawn again takes integers as the sampler bound then says: the wrap of each axis, whether there are levels and which,
/// and the border.
fn integers_are_taken_as_the_sampler_bound_then_says<B: HostWindows>(gl: &Gl<B>) {
    let format = PIPE_FORMAT_R8G8B8A8_UINT;
    let texture = gl.texture(PIPE_TEXTURE_2D, format, [4, 4, 1], 3, 0);
    let texel = |level: u32, x: u32, y: u32| [10 * x as u8, 10 * y as u8, level as u8, 200];
    for level in 0..3 {
        let side = 4 >> level;
        let texels = (0..side * side).flat_map(|n| texel(level, n % side, n / side));
        let texels: Vec<u8> = texels.collect();
        gl.write(&texture, level, [0, 0, 0, side, side, 1], &texels, 4 * side);
    }
    let view = view_of(
        gl,
        &texture,
        (PIPE_TEXTURE_2D, format),
        [0, 2],
        [0, 0],
        PLAIN,
    );
    // Of level 1, two texels a side, the read names the place 1.375 of each axis: past the edge, texel 0 repeated and 1 mirrored.
    let wrap = |s: u32, t: u32| {
        move |state: &mut SamplerState| {
            (state.wrap_s, state.wrap_t) = (values::TexWrap(s), values::TexWrap(t));
        }
    };
    let (edge, repeat) = (PIPE_TEX_WRAP_CLAMP_TO_EDGE, PIPE_TEX_WRAP_REPEAT);
    let bordered = |colour: [u32; 4]| {
        sampler(gl, |state| {
            wrap(PIPE_TEX_WRAP_CLAMP_TO_BORDER, edge)(state);
            (state.border_color, state.border_color_is_integer) = (colour, 1);
        })
    };
    let levels = |mips: u32, least: f32, most: f32| {
        sampler(gl, |state| {
            state.min_mip_filter = values::TexMipfilter(mips);
            (state.min_lod, state.max_lod) = (least, most);
        })
    };
    let nearest = PIPE_TEX_MIPFILTER_NEAREST;
    let seen = [
        (sampler(gl, wrap(edge, edge)), texel(1, 1, 1)),
        (sampler(gl, wrap(repeat, edge)), texel(1, 0, 1)),
        (sampler(gl, wrap(repeat, repeat)), texel(1, 0, 0)),
        (sampler(gl, wrap(edge, edge)), texel(1, 1, 1)),
        (levels(PIPE_TEX_MIPFILTER_NONE, 0.0, 1000.0), texel(0, 3, 3)),
        (levels(nearest, 0.0, 1000.0), texel(1, 1, 1)),
        (levels(nearest, 2.0, 1000.0), texel(2, 0, 0)),
        (levels(nearest, 0.0, 1000.0), texel(1, 1, 1)),
        (levels(nearest, 0.0, 0.0), texel(0, 3, 3)),
        (bordered([77, 78, 79, 80]), [77, 78, 79, 80]),
        (bordered([87, 88, 89, 90]), [87, 88, 89, 90]),
    ]
    .map(|(sampler, texel)| (view.clone(), sampler, texel));
    let read = (
        "usampler2D",
        "vec4(textureLod(@, vec2(1.375), 1.0)) / 255.0",
    );
    let mut uses = Uses::of(gl);
    each_seen_in_turn(gl, &mut uses, &ONE_EACH, read, &seen);
    uses.told("integers_are_taken_as_the_sampler_bound_then_says");
}

/// A program of two pictures reads the one of its own kind, whichever unit holds one of integers beside it, whose texel OpenGL leaves
/// open, and both where neither does.
fn a_picture_is_read_beside_one_of_integers<B: HostWindows>(gl: &Gl<B>) {
    let texel = [40u8, 80, 120, 160];
    let [own, other] = [PIPE_FORMAT_R8G8B8A8_UNORM, PIPE_FORMAT_R8G8B8A8_UINT].map(|format| {
        let texture = gl.texture(PIPE_TEXTURE_2D, format, [1, 1, 1], 1, 0);
        gl.write(&texture, 0, [0, 0, 0, 1, 1, 1], &texel, 4);
        view_of(
            gl,
            &texture,
            (PIPE_TEXTURE_2D, format),
            [0, 0],
            [0, 0],
            PLAIN,
        )
    });
    let sampler = sampler(gl, |_| {});
    let targets = [gl.target(), gl.target()];
    gl.framebuffer(&[&targets[0], &targets[1]], None);
    let declared = "uniform sampler2D s0;\nuniform sampler2D s1;";
    let values = [
        "textureLod(s0, vec2(0.5), 0.0)",
        "textureLod(s1, vec2(0.5), 0.0)",
    ];
    let mut uses = Uses::of(gl);
    for &(stage, chains) in &ONE_EACH {
        let slot = named(stage);
        // Unit 2 names neither: both are the program's own.
        let is_own = |at: usize, unit: usize| unit == 2 || at == unit;
        let bind = |unit: usize| {
            let views = [0, 1].map(|at| Some(if is_own(at, unit) { &own } else { &other }));
            gl.context
                .bind_sampler_states(slot, 0, &[Some(&sampler), Some(&sampler)]);
            gl.context.set_sampler_views(slot, 0, 2, 0, Some(&views));
        };
        if stage == Stage::Compute {
            let told = stored(gl, PIPE_FORMAT_R8G8B8A8_UNORM, 2);
            let picture = image(&told, PIPE_FORMAT_R8G8B8A8_UNORM, (0, 0), [0, 0]);
            gl.context
                .set_shader_images(slot, 0, 1, 0, Some(&[picture]));
            computing(gl, declared, values, 0);
            for unit in [0, 1, 0, 2] {
                bind(unit);
                dispatched(gl);
                uses.note();
                let got = gl.texels(&told, 0, 0, 4);
                for at in (0..2).filter(|at| is_own(*at, unit)) {
                    assert_eq!(got[4 * at..][..4], texel, "{stage:?}, {unit}: {at}");
                }
            }
            gl.context.set_shader_images(slot, 0, 0, 1, None);
        }
        for &chain in chains {
            giving(gl, chain, stage, declared, values);
            for unit in [0, 1, 0, 2] {
                bind(unit);
                let got = given(gl, chain, &targets);
                uses.note();
                for at in (0..2).filter(|at| is_own(*at, unit)) {
                    let what = format!("{stage:?} through {chain:?}, {unit}: {at}");
                    assert_eq!(got[at], texel, "{what}");
                }
            }
        }
        gl.context.set_sampler_views(slot, 0, 0, 2, None);
    }
    uses.told("a_picture_is_read_beside_one_of_integers");
    gl.ok();
}

/// A program that names no format of an image writes each in the format bound then.
pub(super) fn an_image_is_written_in_the_format_bound_then<B: HostWindows>(gl: &Gl<B>) {
    let targets = [gl.target(), gl.target()];
    gl.framebuffer(&[&targets[0], &targets[1]], None);
    let declared = "layout(binding = 0) writeonly uniform image2D p0;
layout(binding = 1) writeonly uniform image2D p1;
vec4 kept0() { imageStore(p0, ivec2(0), vec4(1.0, 0.0, 0.2, 1.0)); return vec4(1.0); }
vec4 kept1() { imageStore(p1, ivec2(0), vec4(0.5, 1.0, 0.2, 1.0)); return vec4(1.0); }";
    let colours = PIPE_FORMAT_R8G8B8A8_UNORM;
    let number = PIPE_FORMAT_R32_FLOAT;
    let mut uses = Uses::of(gl);
    for (stage, chains) in ONE_EACH {
        let slot = named(stage);
        let chains: Vec<_> = match stage {
            Stage::Compute => vec![None],
            _ => chains.iter().copied().map(Some).collect(),
        };
        for chain in chains {
            let told = match chain {
                Some(chain) => {
                    giving(gl, chain, stage, declared, ["kept0()", "kept1()"]);
                    None
                }
                None => {
                    computing(gl, declared, ["kept0()", "kept1()"], 2);
                    Some(stored(gl, colours, 2))
                }
            };
            for formats in [
                [colours, colours],
                [number, colours],
                [number, number],
                [colours, number],
                [colours, colours],
            ] {
                let pictures = formats.map(|format| stored(gl, format, 1));
                let views = [0, 1].map(|n: usize| image(&pictures[n], formats[n], (0, 0), [0, 0]));
                gl.context.set_shader_images(slot, 0, 2, 0, Some(&views));
                match (chain, &told) {
                    (Some(chain), _) => {
                        assert_eq!(given(gl, chain, &targets), [[255; 4]; 2]);
                    }
                    (None, Some(told)) => {
                        let own = image(told, colours, (0, 0), [0, 0]);
                        gl.context.set_shader_images(slot, 2, 1, 0, Some(&[own]));
                        dispatched(gl);
                    }
                    (None, None) => unreachable!("a dispatch without its image"),
                }
                uses.note();
                let want = [([255, 0, 51, 255], 1.0f32), ([128, 255, 51, 255], 0.5)];
                for ((picture, format), (texel, red)) in pictures.iter().zip(formats).zip(want) {
                    let got = gl.texels(picture, 0, 0, 4);
                    let want = if format == number {
                        floats(&[red])
                    } else {
                        texel.to_vec()
                    };
                    assert_eq!(got, want, "{stage:?} through {chain:?}, {formats:?}");
                }
            }
        }
        gl.context.set_shader_images(slot, 0, 0, 3, None);
    }
    uses.told("an_image_is_written_in_the_format_bound_then");
    gl.ok();
}

/// A program loads and measures each image bound then, and writes beside what it loads; a unit with none bound then gives zeros,
/// and what is written there goes nowhere.
fn a_picture_is_read_while_one_is_bound<B: HostWindows>(gl: &Gl<B>) {
    let targets = [gl.target(), gl.target()];
    gl.framebuffer(&[&targets[0], &targets[1]], None);
    let declared = "layout(r32f, binding = 0) uniform image2D p0;
layout(r32f, binding = 1) uniform image2D p1;
vec4 seen0() {
    imageStore(p0, ivec2(1, 0), vec4(0.5));
    return vec4(imageLoad(p0, ivec2(0)).x, vec2(imageSize(p0)) * 0.2, 1.0);
}
vec4 seen1() {
    imageStore(p1, ivec2(1, 0), vec4(0.5));
    return vec4(imageLoad(p1, ivec2(0)).x, vec2(imageSize(p1)) * 0.2, 1.0);
}";
    let values = ["seen0()", "seen1()"];
    let number = PIPE_FORMAT_R32_FLOAT;
    let mut uses = Uses::of(gl);
    for (stage, chains) in EVERY {
        let slot = named(stage);
        let chains: Vec<_> = match stage {
            Stage::Compute => vec![None],
            _ => chains.iter().copied().map(Some).collect(),
        };
        for chain in chains {
            let told = stored(gl, PIPE_FORMAT_R8G8B8A8_UNORM, 2);
            match chain {
                Some(chain) => giving(gl, chain, stage, declared, values),
                None => computing(gl, declared, values, 2),
            }
            for bound in [
                [true; 2],
                [false, true],
                [false; 2],
                [true, false],
                [true; 2],
            ] {
                let what = format!("{stage:?} through {chain:?}, {bound:?}");
                let pictures = [0.4f32, 0.6].map(|red| {
                    let picture = stored(gl, number, 2);
                    gl.write(&picture, 0, [0, 0, 0, 2, 1, 1], &floats(&[red, 0.0]), 8);
                    picture
                });
                let views = [0, 1].map(|n: usize| {
                    let view = image(&pictures[n], number, (0, 0), [0, 0]);
                    let resource = view.resource.filter(|_| bound[n]);
                    ImageView { resource, ..view }
                });
                gl.context.set_shader_images(slot, 0, 2, 0, Some(&views));
                let want = [0, 1].map(|n: usize| match (bound[n], n) {
                    (false, _) => [0, 0, 0, 255],
                    (true, 0) => [102, 102, 51, 255],
                    (true, _) => [153, 102, 51, 255],
                });
                let got = match chain {
                    Some(chain) => given(gl, chain, &targets),
                    None => {
                        let own = image(&told, PIPE_FORMAT_R8G8B8A8_UNORM, (0, 0), [0, 0]);
                        gl.context.set_shader_images(slot, 2, 1, 0, Some(&[own]));
                        dispatched(gl);
                        let texels = gl.texels(&told, 0, 0, 4);
                        [0, 4].map(|at| std::array::from_fn(|n| texels[at + n]))
                    }
                };
                assert_eq!(got, want, "{what}");
                uses.note();
                for (picture, (bound, red)) in
                    pictures.iter().zip(bound.into_iter().zip([0.4, 0.6]))
                {
                    let beside = if bound { 0.5 } else { 0.0 };
                    let texels = gl.texels(picture, 0, 0, 4);
                    assert_eq!(texels, floats(&[red, beside]), "{what}");
                }
            }
        }
        gl.context.set_shader_images(slot, 0, 0, 3, None);
    }
    uses.told("a_picture_is_read_while_one_is_bound");
    gl.ok();
}

/// A viewport of the whole picture, `up` or upside down, its depths from `near` to `far` (OpenGL 4.6, 13.8.1).
pub(super) fn viewport_of<B: HostWindows>(
    gl: &Gl<B>,
    up: bool,
    (near, far): (f32, f32),
    from_zero: bool,
) {
    let half = SIDE as f32 / 2.0;
    let depth = match from_zero {
        true => [far - near, near],
        false => [(far - near) / 2.0, (near + far) / 2.0],
    };
    gl.context.set_viewport_states(
        0,
        &[ViewportState {
            scale: [half, if up { half } else { -half }, depth[0]],
            translate: [half, half, depth[1]],
            swizzle_x: values::ViewportSwizzle(0),
            swizzle_y: values::ViewportSwizzle(2),
            swizzle_z: values::ViewportSwizzle(4),
            swizzle_w: values::ViewportSwizzle(6),
        }],
    );
}

/// The last program before the rasterizer, whichever stage it is of, places what it draws and its depths by the viewport and the
/// depths of clip space set then.
fn a_picture_lies_as_the_viewport_set_then_says<B: HostWindows>(gl: &Gl<B>) {
    let target = gl.target();
    let format = PIPE_FORMAT_Z32_FLOAT;
    let deep = gl.texture(PIPE_TEXTURE_2D, format, [SIDE, SIDE, 1], 1, 0);
    gl.framebuffer(&[&target], Some(&deep));
    gl.depth_stencil(Some(PIPE_FUNC_ALWAYS), None);
    gl.vertices(&[], &[]);
    gl.context.set_patch_vertices(1);
    // The lower half of clip space, at the depth 0.5 there.
    let vertex = "#version 430
void main() { gl_Position = vec4(vec2(gl_VertexID & 1, (gl_VertexID >> 1) * 0.5) * 2.0 - 1.0, 0.5, 1.0); }";
    let geometry = "#version 430
layout(triangles) in; layout(triangle_strip, max_vertices = 3) out;
void main() { for (int i = 0; i < 3; i++) { gl_Position = gl_in[i].gl_Position; EmitVertex(); } }";
    let control = "#version 430
layout(vertices = 1) out;
void main() {
    gl_TessLevelInner[0] = gl_TessLevelInner[1] = 1.0;
    for (int i = 0; i < 4; i++) gl_TessLevelOuter[i] = 1.0;
}";
    let evaluation = "#version 430
layout(quads) in;
void main() { gl_Position = vec4(vec2(gl_TessCoord.x, gl_TessCoord.y * 0.5) * 2.0 - 1.0, 0.5, 1.0); }";
    let mut uses = Uses::of(gl);
    for (tessellated, geometric) in CHAINS {
        gl.program(&Sources {
            vertex: Some(vertex),
            geometry: geometric.then_some(geometry),
            control: tessellated.then_some(control),
            evaluation: tessellated.then_some(evaluation),
            fragment: Some(WHITE),
            ..Sources::default()
        });
        let (mode, count) = match tessellated {
            true => (P::MESA_PRIM_PATCHES, 1),
            false => (P::MESA_PRIM_TRIANGLE_STRIP, 4),
        };
        // From -1 to 1 the depth is three quarters of the way from the near to the far one, and from 0 to 1 half of it.
        for (up, range, from_zero, depth) in [
            (true, (0.0, 1.0), false, 0.75f32),
            (false, (0.0, 1.0), false, 0.75),
            (true, (0.0, 1.0), true, 0.5),
            (true, (0.75, 0.25), true, 0.5),
            (true, (1.0, 0.5), true, 0.75),
            (true, (1.0, 0.0), false, 0.25),
            (false, (1.0, 0.0), false, 0.25),
            (true, (0.0, 1.0), false, 0.75),
        ] {
            gl.raster_of(|state| state.clip_halfz = from_zero.into());
            viewport_of(gl, up, range, from_zero);
            let both = PIPE_CLEAR_COLOR0 | PIPE_CLEAR_DEPTH;
            gl.context.clear(both, 0, 0, None, &[0; 4], 1.0, 0);
            gl.draw(&drawn(mode), &[(0, count, 0)]);
            uses.note();
            let (rows, held) = match up {
                true => (["####", "####", "....", "...."], [depth, 1.0]),
                false => (["....", "....", "####", "####"], [1.0, depth]),
            };
            let what = format!("({tessellated}, {geometric}), up {up}, {range:?}, {from_zero}");
            let got = gl.texels(&target, 0, 0, 4);
            assert_eq!(got, picture(rows, [255; 4]), "{what}");
            let depths = held.map(|d| floats(&[d; 8])).concat();
            assert_eq!(gl.texels(&deep, 0, 0, 4), depths, "{what}");
        }
    }
    uses.told("a_picture_lies_as_the_viewport_set_then_says");
    gl.ok();
}

/// Of the distances the last program before the rasterizer writes, those enabled then clip, and no others, whichever stage it is, and
/// whether or not its vertices are streamed too.
fn a_primitive_is_clipped_by_the_distances_enabled_then<B: HostWindows>(gl: &Gl<B>) {
    let target = gl.target();
    gl.framebuffer(&[&target], None);
    gl.vertices(&[], &[]);
    gl.context.set_patch_vertices(1);
    // Distances to the middle from the left and from below, of a square over the whole picture.
    let last = |own: &str| {
        format!(
            "out float gl_ClipDistance[2];
void placed(vec2 at) {{
    gl_Position = vec4(at, 0.0, 1.0);
    gl_ClipDistance[0] = at.x;
    gl_ClipDistance[1] = -at.y;
}}
{own}"
        )
    };
    let corner = "vec2(gl_VertexID & 1, gl_VertexID >> 1) * 2.0 - 1.0";
    let vertex = last(&format!("void main() {{ placed({corner}); }}"));
    let evaluation = last("void main() { placed(gl_TessCoord.xy * 2.0 - 1.0); }");
    let geometry = last(
        "void main() { for (int i = 0; i < 3; i++) { placed(gl_in[i].gl_Position.xy); EmitVertex(); } }",
    );
    let control = "#version 430
layout(vertices = 1) out;
void main() {
    gl_TessLevelInner[0] = gl_TessLevelInner[1] = 1.0;
    for (int i = 0; i < 4; i++) gl_TessLevelOuter[i] = 1.0;
}";
    let held = gl.buffer(&[0; 4096]);
    let into = super::streamed::target(gl, &held, 0, 4096);
    let mut uses = Uses::of(gl);
    for ((tessellated, geometric), streams) in CHAINS
        .into_iter()
        .flat_map(|chain| [false, true].map(|streams| (chain, streams)))
    {
        let vertex = match tessellated || geometric {
            true => format!("void main() {{ gl_Position = vec4({corner}, 0.0, 1.0); }}"),
            false => vertex.clone(),
        };
        let evaluation = match geometric {
            true => "void main() { gl_Position = vec4(gl_TessCoord.xy * 2.0 - 1.0, 0.0, 1.0); }",
            false => &evaluation,
        };
        let (vertex, evaluation, geometry) = (
            format!("#version 430\n{vertex}"),
            format!("#version 430\nlayout(quads) in;\n{evaluation}"),
            format!(
                "#version 430\nlayout(triangles) in;\nlayout(triangle_strip, max_vertices = 3) out;\n{geometry}"
            ),
        );
        let sources = Sources {
            vertex: Some(&vertex),
            control: tessellated.then_some(control),
            evaluation: tessellated.then_some(&evaluation),
            geometry: geometric.then_some(&geometry),
            fragment: Some(WHITE),
            ..Sources::default()
        };
        if streams {
            let last = match (tessellated, geometric) {
                (_, true) => Streams::Geometry,
                (true, false) => Streams::Evaluation,
                (false, false) => Streams::Vertex,
            };
            streaming(
                gl,
                &sources,
                last,
                &[value(0, 0, None, 0, 4)],
                [16, 0, 0, 0],
            );
            stream_into(gl, &[Some(&into)], Some(0));
        } else {
            gl.program(&sources);
            stream_into(gl, &[], None);
        }
        let (mode, count) = match tessellated {
            true => (P::MESA_PRIM_PATCHES, 1),
            false => (P::MESA_PRIM_TRIANGLE_STRIP, 4),
        };
        let (all, right, none) = ("####", "..##", "....");
        for (enabled, rows) in [
            (0b00, [all; 4]),
            (0b01, [right; 4]),
            (0b10, [all, all, none, none]),
            (0b11, [right, right, none, none]),
            (0b00, [all; 4]),
        ] {
            gl.raster_of(|state| state.clip_plane_enable = enabled);
            filled(gl, &target, [0; 4]);
            gl.draw(&drawn(mode), &[(0, count, 0)]);
            uses.note();
            let got = gl.texels(&target, 0, 0, 4);
            let what = format!("({tessellated}, {geometric}), {streams}, {enabled:#b}");
            assert_eq!(got, picture(rows, [255; 4]), "{what}");
        }
    }
    stream_into(gl, &[], None);
    uses.told("a_primitive_is_clipped_by_the_distances_enabled_then");
    gl.ok();
}

/// The programs bound, for others to be bound beside them.
pub(super) fn bound_now<B: HostWindows>(gl: &Gl<B>) -> crate::stage::Shaders {
    gl.context.set.borrow().shaders.clone()
}

/// Binds the program of `stage` that `shaders` has.
pub(super) fn bind<B: HostWindows>(gl: &Gl<B>, shaders: &crate::stage::Shaders, stage: Stage) {
    let (c, shader) = (&gl.context, shaders[stage as usize].as_ref());
    match stage {
        Stage::Vertex => c.bind_vs_state(shader),
        Stage::Fragment => c.bind_fs_state(shader),
        Stage::Compute => c.bind_compute_state(shader),
        Stage::Geometry => c.bind_gs_state(shader),
        Stage::TessControl => c.bind_tcs_state(shader),
        Stage::TessEvaluation => c.bind_tes_state(shader),
    }
}

/// The fragment program of `text` compiled by itself, as a program of separate stages is.
fn fragment_apart<B: HostWindows>(gl: &Gl<B>, text: &str) -> crate::stage::Shaders {
    gl.program(&Sources {
        fragment: Some(text),
        ..Sources::default()
    });
    bound_now(gl)
}

/// The value the last stage before the rasterizer gives goes to the fragments as the fragment program bound then takes it: of the
/// first vertex or of the last, or in between.
fn a_value_goes_to_the_fragments_as_they_take_it<B: HostWindows>(gl: &Gl<B>) {
    let target = gl.target();
    gl.framebuffer(&[&target], None);
    gl.vertices(&[], &[]);
    gl.context.set_patch_vertices(1);
    let value = "layout(location = 0) out vec4 told;\n";
    // From nought at the left edge to one at the right.
    let vertex = format!(
        "#version 430
{value}void main() {{
    vec2 at = vec2(gl_VertexID & 1, gl_VertexID >> 1);
    gl_Position = vec4(at * 2.0 - 1.0, 0.0, 1.0); told = vec4(at.x);
}}"
    );
    let geometry = format!(
        "#version 430
layout(points) in; layout(triangle_strip, max_vertices = 4) out;
{value}void main() {{
    for (int i = 0; i < 4; i++) {{
        vec2 at = vec2(i & 1, i >> 1);
        gl_Position = vec4(at * 2.0 - 1.0, 0.0, 1.0); told = vec4(at.x); EmitVertex();
    }}
}}"
    );
    let control = "#version 430
layout(vertices = 1) out;
void main() {
    gl_TessLevelInner[0] = gl_TessLevelInner[1] = 1.0;
    for (int i = 0; i < 4; i++) gl_TessLevelOuter[i] = 1.0;
}";
    let evaluation = format!(
        "#version 430
layout(quads) in;
{value}void main() {{ gl_Position = vec4(gl_TessCoord.xy * 2.0 - 1.0, 0.0, 1.0); told = vec4(gl_TessCoord.x); }}"
    );
    let taking = |how: &str| {
        fragment_apart(
            gl,
            &format!(
                "#version 430
layout(location = 0) {how} in vec4 told;
layout(location = 0) out vec4 colour;
void main() {{ colour = told; }}"
            ),
        )
    };
    let (between, flat) = (taking("smooth"), taking("flat"));
    let mut uses = Uses::of(gl);
    for (stage, mode, count) in [
        (Stage::Vertex, P::MESA_PRIM_TRIANGLE_STRIP, 4),
        (Stage::Geometry, P::MESA_PRIM_POINTS, 1),
        (Stage::TessEvaluation, P::MESA_PRIM_PATCHES, 1),
    ] {
        let of = |at: Stage, text| (stage == at).then_some(text);
        gl.program(&Sources {
            vertex: Some(&vertex),
            geometry: of(Stage::Geometry, geometry.as_str()),
            control: of(Stage::TessEvaluation, control),
            evaluation: of(Stage::TessEvaluation, evaluation.as_str()),
            ..Sources::default()
        });
        for (fragments, is_flat) in [(&between, false), (&flat, true), (&between, false)] {
            bind(gl, fragments, Stage::Fragment);
            filled(gl, &target, [7; 4]);
            gl.draw(&drawn(mode), &[(0, count, 0)]);
            uses.note();
            let got = gl.texels(&target, 0, 0, 4);
            let what = format!("of {stage:?}, flat {is_flat}");
            if is_flat {
                // Each triangle is of one colour, nought or one.
                let (texels, _) = got.as_chunks::<4>();
                assert!(
                    texels.iter().all(|t| [[0; 4], [255; 4]].contains(t)),
                    "{what}: {got:?}"
                );
            } else {
                let row = [32u8, 96, 159, 223].map(|v| [v; 4]).concat();
                near(&got, &row.repeat(4), &what);
            }
        }
    }
    uses.told("a_value_goes_to_the_fragments_as_they_take_it");
    gl.ok();
}

/// A vertex program that gives the pixel `n` of row 0 as a point, and `told` to its fragment.
fn of_points(told: &str) -> [String; 2] {
    [
        format!(
            "#version 430
layout(location = 0) in vec4 first; layout(location = 1) in vec4 second;
layout(location = 0) flat out vec4 told;
void main() {{ gl_Position = vec4((float(gl_VertexID) + 0.5) / 2.0 - 1.0, -0.75, 0.0, 1.0); told = {told}; }}"
        ),
        "#version 430
layout(location = 0) flat in vec4 told;
layout(location = 0) out vec4 colour;
void main() { colour = told; }"
            .into(),
    ]
}

/// A vertex program drawn again reads each attribute from where it lies then: where the device reads it, or at an odd byte, where
/// the program does, as its format says.
fn an_attribute_is_read_from_where_it_lies_then<B: HostWindows>(gl: &Gl<B>) {
    let target = gl.target();
    gl.framebuffer(&[&target], None);
    let [vertex, fragment] = of_points("vec4(first.xy, second.xy)");
    gl.program(&Sources {
        vertex: Some(&vertex),
        fragment: Some(&fragment),
        ..Sources::default()
    });
    // Two fifths and a fifth as bytes, and as numbers.
    let bytes = |lead: usize, one: &[u8]| {
        let mut held = vec![0; lead];
        (0..5).for_each(|_| held.extend(one));
        held.resize(held.len().next_multiple_of(4), 0);
        gl.buffer(&held)
    };
    let (small, large) = ([102u8, 51, 0, 0], floats(&[0.4, 0.2]));
    let (of_bytes, of_numbers) = (PIPE_FORMAT_R8G8B8A8_UNORM, PIPE_FORMAT_R32G32_FLOAT);
    let mut uses = Uses::of(gl);
    for [first, second] in [
        [(0u32, of_bytes), (0, of_bytes)],
        [(1, of_bytes), (0, of_bytes)],
        [(1, of_numbers), (0, of_bytes)],
        [(0, of_numbers), (1, of_bytes)],
        [(1, of_numbers), (1, of_bytes)],
        [(1, of_numbers), (1, of_numbers)],
        [(0, of_bytes), (0, of_bytes)],
    ] {
        let held = [first, second].map(|(lead, format)| {
            let one = if format == of_bytes {
                &small[..]
            } else {
                &large
            };
            (bytes(lead as usize, one), lead, one.len() as u32)
        });
        let [a, b] = held
            .each_ref()
            .map(|(buffer, lead, size)| (buffer, *lead, *size));
        gl.vertices(&[a, b], &[(0, 0, first.1, 0), (1, 0, second.1, 0)]);
        filled(gl, &target, [7; 4]);
        gl.draw(&drawn(P::MESA_PRIM_POINTS), &[(0, 4, 0)]);
        uses.note();
        let got = &gl.texels(&target, 0, 0, 4)[..16];
        near(
            got,
            &[102, 51, 102, 51].repeat(4),
            &format!("{first:?} and {second:?}"),
        );
    }
    uses.told("an_attribute_is_read_from_where_it_lies_then");
    gl.ok();
}

/// A vertex program drawn again unpacks each attribute as the format it has then packs it: its red first or its blue, as parts of
/// one or as whole numbers, with a sign or without.
fn an_attribute_is_unpacked_as_its_format_says_then<B: HostWindows>(gl: &Gl<B>) {
    let target = gl.texture(
        PIPE_TEXTURE_2D,
        PIPE_FORMAT_R32G32B32A32_FLOAT,
        [SIDE, SIDE, 1],
        1,
        0,
    );
    gl.framebuffer(&[&target], None);
    let [vertex, fragment] = of_points("vec4(first.xz, second.xz)");
    gl.program(&Sources {
        vertex: Some(&vertex),
        fragment: Some(&fragment),
        ..Sources::default()
    });
    // The lowest ten bits hold 1, the highest color's -1 where it has a sign.
    let word = 1u32 | 0x3ff << 20;
    let held = gl.buffer(&[word; 4].map(u32::to_le_bytes).concat());
    let formats = [
        (PIPE_FORMAT_R10G10B10A2_USCALED, [1.0f32, 1023.0]),
        (PIPE_FORMAT_R10G10B10A2_SSCALED, [1.0, -1.0]),
        (PIPE_FORMAT_R10G10B10A2_SNORM, [1.0 / 511.0, -1.0 / 511.0]),
        (PIPE_FORMAT_B10G10R10A2_SNORM, [-1.0 / 511.0, 1.0 / 511.0]),
        (PIPE_FORMAT_B10G10R10A2_UNORM, [1.0, 1.0 / 1023.0]),
        (PIPE_FORMAT_B10G10R10A2_USCALED, [1023.0, 1.0]),
    ];
    let mut uses = Uses::of(gl);
    let steps = (1..formats.len()).flat_map(|n| [[n, n - 1], [n, n]]);
    for [a, b] in [[0, 0]].into_iter().chain(steps).chain([[0, 0]]) {
        gl.vertices(
            &[(&held, 0, 4)],
            &[(0, 0, formats[a].0, 0), (0, 0, formats[b].0, 0)],
        );
        gl.draw(&drawn(P::MESA_PRIM_POINTS), &[(0, 4, 0)]);
        uses.note();
        let got = &gl.texels(&target, 0, 0, 16)[..16];
        let got = got
            .as_chunks::<4>()
            .0
            .iter()
            .map(|w| f32::from_le_bytes(*w));
        let want = [formats[a].1, formats[b].1].concat();
        for (got, want) in got.zip(&want) {
            assert!(
                (got - want).abs() < 1e-6 * want.abs().max(1.0),
                "{got}, not {want}, {a} and {b}"
            );
        }
    }
    uses.told("an_attribute_is_unpacked_as_its_format_says_then");
    gl.ok();
}

/// A vertex program draws as it did after draws whose vertices were streamed too, and streams them again after draws whose were not.
fn a_vertex_program_is_run_for_a_buffer_and_for_none<B: HostWindows>(gl: &Gl<B>) {
    let shown = gl.target();
    gl.framebuffer(&[&shown], None);
    gl.vertices(&[], &[]);
    // What is drawn is then the position as written, as what is streamed is: turned over by nothing, and from depth nought.
    gl.raster_of(|state| state.clip_halfz = 1);
    viewport_of(gl, false, (0.0, 1.0), true);
    streaming(
        gl,
        &Sources {
            vertex: Some(
                "#version 430
layout(location = 0) out float told;
void main() {
    gl_Position = vec4((float(gl_VertexID) + 0.5) / 2.0 - 1.0, 0.75, 0.0, 1.0);
    told = float(gl_VertexID) / 5.0;
}",
            ),
            fragment: Some(
                "#version 430
layout(location = 0) in float told;
layout(location = 0) out vec4 colour;
void main() { colour = vec4(told, 0.0, 0.0, 1.0); }",
            ),
            ..Sources::default()
        },
        Streams::Vertex,
        &[value(0, 0, Some(0), 0, 1)],
        [4, 0, 0, 0],
    );
    let buffer = gl.buffer(&floats(&[-9.0; 8]));
    let into = target(gl, &buffer, 0, 32);
    let mut held = vec![-9.0f32; 8];
    let mut uses = Uses::of(gl);
    for (streams, first) in [(false, 1u32), (true, 2), (false, 0), (true, 1)] {
        match streams {
            true => stream_into(gl, &[Some(&into)], Some(0)),
            false => stream_into(gl, &[], None),
        }
        filled(gl, &shown, [0; 4]);
        gl.draw(&drawn(P::MESA_PRIM_POINTS), &[(first, 2, 0)]);
        uses.note();
        let mut row = vec![0u8; 64];
        for n in first..first + 2 {
            row[4 * n as usize..][..4].copy_from_slice(&[51 * n as u8, 0, 0, 255]);
        }
        near(&gl.texels(&shown, 0, 0, 4), &row, "drawn");
        if streams {
            held[..2].copy_from_slice(&[first as f32 / 5.0, (first + 1) as f32 / 5.0]);
        }
        assert_eq!(
            numbers(gl, &buffer),
            held,
            "from {first}, streaming {streams}"
        );
    }
    stream_into(gl, &[], None);
    uses.told("a_vertex_program_is_run_for_a_buffer_and_for_none");
    gl.ok();
}

/// A program drawn again gives each target set then what it takes: colours, or the bits of the numbers.
fn an_output_meets_the_targets_set_then<B: HostWindows>(gl: &Gl<B>) {
    let made =
        |format| [(); 2].map(|()| gl.texture(PIPE_TEXTURE_2D, format, [SIDE, SIDE, 1], 1, 0));
    let formats = [
        PIPE_FORMAT_R32G32B32A32_FLOAT,
        PIPE_FORMAT_R32G32B32A32_UINT,
        PIPE_FORMAT_R32G32B32A32_SINT,
    ];
    let targets = formats.map(made);
    super::settings::over(
        gl,
        "0.0",
        "#version 430
layout(location = 0) out vec4 first; layout(location = 1) out vec4 second;
void main() { first = vec4(0.5, 1.0, 2.0, 3.0); second = vec4(4.0, 5.0, 6.0, 7.0); }",
    );
    let mut uses = Uses::of(gl);
    for [a, b] in [[0, 0], [1, 0], [1, 1], [0, 1], [2, 1], [2, 2], [0, 0]] {
        let two = [&targets[a][0], &targets[b][1]];
        gl.framebuffer(&two, None);
        for target in two {
            gl.write(target, 0, [0, 0, 0, SIDE, SIDE, 1], &[7; 256], 16 * SIDE);
        }
        super::settings::square(gl);
        uses.note();
        // The bits are the same whatever the target takes them for.
        for (target, value) in two
            .into_iter()
            .zip([[0.5f32, 1.0, 2.0, 3.0], [4.0, 5.0, 6.0, 7.0]])
        {
            let want = floats(&value).repeat(16);
            assert_eq!(gl.texels(target, 0, 0, 16), want, "{a} and {b}");
        }
    }
    uses.told("an_output_meets_the_targets_set_then");
    gl.ok();
}

/// Draws of one state and program under constants of one colour and unlike alphas are each weighed by their own (OpenGL 4.6,
/// 17.3.6.1).
pub(super) fn a_blend_weighs_by_the_constant_set_then<B: HostWindows>(gl: &Gl<B>) {
    let target = gl.target();
    gl.framebuffer(&[&target], None);
    super::settings::over(
        gl,
        "0.0",
        "#version 430
layout(location = 0) out vec4 first;
void main() { first = vec4(0.5, 0.5, 0.5, 0.25); }",
    );
    let [colour, alpha, one] = [
        PIPE_BLENDFACTOR_CONST_COLOR,
        PIPE_BLENDFACTOR_CONST_ALPHA,
        PIPE_BLENDFACTOR_ONE,
    ]
    .map(values::Blendfactor);
    gl.blend_of(|state| {
        for rt in &mut state.rt {
            rt.blend_enable = 1;
            (rt.rgb_src_factor, rt.rgb_dst_factor) = (colour, alpha);
            (rt.alpha_src_factor, rt.alpha_dst_factor) = (one, one);
        }
    });
    let mut uses = Uses::of(gl);
    let coloured = [0.2f32, 0.4, 0.6];
    // One constant is of one number alone, which the device's own constant gives both the colour and the alpha of.
    for (colour, weight) in [
        (coloured, 0.5f32),
        (coloured, 0.25),
        ([0.4; 3], 0.4),
        (coloured, 1.0),
        (coloured, 0.5),
    ] {
        filled(gl, &target, [50, 50, 50, 100]);
        let [r, g, b] = colour;
        gl.context.set_blend_color(&BlendColor {
            color: [r, g, b, weight],
        });
        super::settings::square(gl);
        uses.note();
        let [r, g, b] = colour.map(|c| (0.5 * c * 255.0 + 50.0 * weight).round() as u8);
        let what = format!("{colour:?}, alpha {weight}");
        near(
            &gl.texels(&target, 0, 0, 4),
            &[r, g, b, 164].repeat(16),
            &what,
        );
    }
    uses.told("a_blend_weighs_by_the_constant_set_then");
    gl.ok();
}

/// A program that asks where its samples are is told those of the target set then.
fn a_program_knows_the_samples_of_the_target_set_then<B: HostWindows>(gl: &Gl<B>) {
    let format = PIPE_FORMAT_R8G8B8A8_UNORM;
    let of = |samples| gl.texture(PIPE_TEXTURE_2D, format, [SIDE, SIDE, 1], 1, samples);
    let (one, four) = (of(0), of(4));
    super::settings::over(
        gl,
        "0.0",
        "#version 430
layout(location = 0) out vec4 colour;
void main() { colour = vec4(gl_SamplePosition.x, 0.0, 0.0, 1.0) * float(gl_SampleID == 0); }",
    );
    gl.raster_of(|state| state.multisample = 1);
    let whole = area(0, 0, 0, 4, 4, 1);
    let mut uses = Uses::of(gl);
    // The middle of the one, and of the four's first the place every API gives it, with the three others' noughts.
    for (target, want) in [
        (&one, [128u8, 0, 0, 255]),
        (&four, [24, 0, 0, 64]),
        (&one, [128, 0, 0, 255]),
    ] {
        gl.framebuffer(&[target], None);
        super::settings::square(gl);
        uses.note();
        let single = gl.target();
        gl.context.blit(&blit(
            (target, 0, whole),
            (&single, 0, whole),
            PIPE_MASK_RGBA,
        ));
        near(&gl.texels(&single, 0, 0, 4), &want.repeat(16), "samples");
    }
    uses.told("a_program_knows_the_samples_of_the_target_set_then");
    gl.ok();
}

/// A fragment program is told the layer the geometry program bound then names, whichever location that passes it at, and nought
/// where there is none.
fn a_program_is_told_the_layer_the_stage_before_names<B: HostWindows>(gl: &Gl<B>) {
    let format = PIPE_FORMAT_R8G8B8A8_UNORM;
    let array = gl.texture(PIPE_TEXTURE_2D_ARRAY, format, [SIDE, SIDE, 3], 1, 0);
    gl.vertices(&[], &[]);
    // A picture of one layer, or three of them: the one with a value more passes the layer after it.
    let naming = |more: bool| {
        let (declared, given) = match more {
            true => ("layout(location = 0) out vec4 more;", "more = vec4(i);"),
            false => ("", ""),
        };
        let geometry = format!(
            "#version 430
layout(points) in; layout(triangle_strip, max_vertices = 4) out;
{declared}
void main() {{
    for (int i = 0; i < 4; i++) {{
        gl_Layer = 2; {given}
        gl_Position = vec4(vec2(i & 1, i >> 1) * 2.0 - 1.0, 0.0, 1.0); EmitVertex();
    }}
}}"
        );
        gl.program(&Sources {
            vertex: Some("#version 430\nvoid main() { gl_Position = vec4(0.0, 0.0, 0.0, 1.0); }"),
            geometry: Some(&geometry),
            ..Sources::default()
        });
        bound_now(gl)
    };
    let (two, three) = (naming(false), naming(true));
    let fragments = fragment_apart(
        gl,
        "#version 430
layout(location = 0) out vec4 colour;
void main() { colour = vec4(float(gl_Layer) / 5.0 + 0.2, 0.0, 0.0, 1.0); }",
    );
    let flat = "#version 430
void main() { gl_Position = vec4(vec2(gl_VertexID & 1, gl_VertexID >> 1) * 2.0 - 1.0, 0.0, 1.0); }";
    gl.program(&Sources {
        vertex: Some(flat),
        ..Sources::default()
    });
    let plain = bound_now(gl);
    let mut uses = Uses::of(gl);
    for (stages, red) in [
        (&two, 153),
        (&plain, 51),
        (&three, 153),
        (&two, 153),
        (&plain, 51),
    ] {
        bind(gl, stages, Stage::Vertex);
        bind(gl, stages, Stage::Geometry);
        bind(gl, &fragments, Stage::Fragment);
        layers_of(gl, &array, None, [0, 2]);
        gl.context
            .clear(PIPE_CLEAR_COLOR0, 0, 0, None, &[0; 4], 0.0, 0);
        let named = stages[Stage::Geometry as usize].is_some();
        let (mode, count) = match named {
            true => (P::MESA_PRIM_POINTS, 1),
            false => (P::MESA_PRIM_TRIANGLE_STRIP, 4),
        };
        gl.draw(&drawn(mode), &[(0, count, 0)]);
        uses.note();
        for layer in 0..3 {
            let drawn_into = layer == if named { 2 } else { 0 };
            let want = if drawn_into { [red, 0, 0, 255] } else { [0; 4] };
            let got = gl.texels(&array, 0, layer, 4);
            assert_eq!(got, want.repeat(16), "layer {layer}, named {named}");
        }
    }
    uses.told("a_program_is_told_the_layer_the_stage_before_names");
    gl.ok();
}

/// A fragment program is told the place in the point it is drawn for, wherever the program before passes that, and the middle
/// where the point is one pixel.
pub(super) fn a_program_is_told_the_place_in_the_point_drawn_then<B: HostWindows>(gl: &Gl<B>) {
    let target = gl.target();
    gl.framebuffer(&[&target], None);
    gl.vertices(&[], &[]);
    gl.raster_of(|state| state.point_size_per_vertex = 1);
    let of = |size: f32, values: usize| {
        let each = |line: &dyn Fn(usize) -> String| (0..values).map(line).collect::<String>();
        gl.program(&Sources {
            vertex: Some(&format!(
                "#version 430
{}void main() {{
    gl_Position = vec4({}, 0.0, 1.0); gl_PointSize = {size:?};
    {}
}}",
                each(&|k| format!("layout(location = {k}) out vec4 v{k};\n")),
                if size == 1.0 {
                    "-0.75, -0.75"
                } else {
                    "0.0, 0.0"
                },
                each(&|k| format!("v{k} = vec4({k});")),
            )),
            ..Sources::default()
        });
        bound_now(gl)
    };
    let (small, wide, wider) = (of(1.0, 0), of(4.0, 0), of(4.0, 3));
    let fragments = fragment_apart(
        gl,
        "#version 430
layout(location = 0) out vec4 colour;
void main() { colour = vec4(gl_PointCoord.x > 0.5, gl_PointCoord.x == 0.5, 0.0, 1.0); }",
    );
    bind(gl, &fragments, Stage::Fragment);
    let mut uses = Uses::of(gl);
    let across = [
        [0u8, 0, 0, 255],
        [0, 0, 0, 255],
        [255, 0, 0, 255],
        [255, 0, 0, 255],
    ]
    .concat();
    for (stages, one) in [
        (&small, true),
        (&wide, false),
        (&wider, false),
        (&small, true),
    ] {
        bind(gl, stages, Stage::Vertex);
        filled(gl, &target, [7; 4]);
        gl.draw(&drawn(P::MESA_PRIM_POINTS), &[(0, 1, 0)]);
        uses.note();
        let mut want = across.repeat(4);
        if one {
            want = vec![7; 64];
            want[..4].copy_from_slice(&[0, 255, 0, 255]);
        }
        assert_eq!(gl.texels(&target, 0, 0, 4), want, "one pixel {one}");
    }
    uses.told("a_program_is_told_the_place_in_the_point_drawn_then");
    gl.ok();
}

/// An input is what the program before gives it, and nought where the one bound then gives none.
fn an_input_is_nought_where_the_stage_before_writes_none<B: HostWindows>(gl: &Gl<B>) {
    let target = gl.target();
    gl.framebuffer(&[&target], None);
    gl.vertices(&[], &[]);
    let of = |first: bool, second: bool| {
        let value = |k: u32, is: bool| match is {
            true => (
                format!("layout(location = {k}) out vec4 v{k};\n"),
                format!("v{k} = vec4(0.{}); ", 2 * (k + 1)),
            ),
            false => Default::default(),
        };
        let [(a, gives_a), (b, gives_b)] = [value(0, first), value(1, second)];
        gl.program(&Sources {
            vertex: Some(&format!(
                "#version 430
{a}{b}void main() {{
    {gives_a}{gives_b}
    gl_Position = vec4(vec2(gl_VertexID & 1, gl_VertexID >> 1) * 2.0 - 1.0, 0.0, 1.0);
}}"
            )),
            ..Sources::default()
        });
        bound_now(gl)
    };
    let all = [(true, true), (true, false), (false, true), (false, false)];
    let made = all.map(|(a, b)| of(a, b));
    let fragments = fragment_apart(
        gl,
        "#version 430
layout(location = 0) in vec4 v0; layout(location = 1) in vec4 v1;
layout(location = 0) out vec4 colour;
void main() { colour = vec4(v0.x, v1.x, 0.0, 1.0); }",
    );
    bind(gl, &fragments, Stage::Fragment);
    let mut uses = Uses::of(gl);
    for n in [0, 1, 2, 3, 0] {
        bind(gl, &made[n], Stage::Vertex);
        super::settings::square(gl);
        uses.note();
        let (first, second) = all[n];
        let want = [
            if first { 51 } else { 0 },
            if second { 102 } else { 0 },
            0,
            255,
        ];
        near(
            &gl.texels(&target, 0, 0, 4),
            &want.repeat(16),
            &format!("{first} and {second}"),
        );
    }
    uses.told("an_input_is_nought_where_the_stage_before_writes_none");
    gl.ok();
}

/// A program is drawn as before while its samples are counted, and counted as before after a draw that was not.
fn a_program_is_drawn_alike_counted_and_uncounted<B: HostWindows>(gl: &Gl<B>) {
    let target = gl.target();
    gl.framebuffer(&[&target], None);
    super::settings::over(
        gl,
        "0.0",
        "#version 430
in vec2 pixel;
layout(location = 0) out vec4 colour;
void main() { if (pixel.x < 1.0) discard; colour = vec4(1.0); }",
    );
    let mut uses = Uses::of(gl);
    for counted in [false, true, false, true] {
        filled(gl, &target, [0; 4]);
        if counted {
            let count = gl.counted(Q::PIPE_QUERY_OCCLUSION_COUNTER, || {
                super::settings::square(gl)
            });
            assert_eq!(count, 12);
        } else {
            super::settings::square(gl);
        }
        uses.note();
        let want = picture([".###"; 4], [255; 4]);
        assert_eq!(gl.texels(&target, 0, 0, 4), want, "counted {counted}");
    }
    uses.told("a_program_is_drawn_alike_counted_and_uncounted");
    gl.ok();
}

/// A control program is told the points of the patches set then, and an evaluation program finds the values of a patch and of its
/// points where the control program bound then puts them, however many points that makes, and is told how many where no control program
/// was linked with it.
pub(super) fn a_patch_is_of_the_points_set_then<B: HostWindows>(gl: &Gl<B>) {
    let target = gl.target();
    gl.framebuffer(&[&target], None);
    gl.vertices(&[], &[]);
    let vertex = "#version 430\nvoid main() { gl_Position = vec4(0.0, 0.0, 0.0, 1.0); }";
    let evaluation = "#version 430
layout(quads) in;
layout(location = 0) in vec4 each[];
layout(location = 1) patch in vec4 given;
layout(location = 0) flat out vec4 told;
void main() {
    gl_Position = vec4(gl_TessCoord.xy * 2.0 - 1.0, 0.0, 1.0);
    told = vec4(given.x, each[0].x, float(gl_PatchVerticesIn) / 5.0, 1.0);
}";
    let fragment = "#version 430
layout(location = 0) flat in vec4 told;
layout(location = 0) out vec4 colour;
void main() { colour = told; }";
    let linked = |points: u32| {
        let control = format!(
            "#version 430
layout(vertices = {points}) out;
layout(location = 0) out vec4 each[];
layout(location = 1) patch out vec4 given;
void main() {{
    each[gl_InvocationID] = vec4(float({points} + gl_InvocationID) / 5.0);
    given = vec4(float(gl_PatchVerticesIn) / 5.0);
    gl_TessLevelInner[0] = gl_TessLevelInner[1] = 1.0;
    for (int i = 0; i < 4; i++) gl_TessLevelOuter[i] = 1.0;
}}"
        );
        gl.program(&Sources {
            vertex: Some(vertex),
            control: Some(&control),
            evaluation: Some(evaluation),
            fragment: Some(fragment),
            ..Sources::default()
        });
        bound_now(gl)
    };
    let (one, three) = (linked(1), linked(3));
    // One that no control program is linked with, whose number of points the compiler does not know. Of the control program it takes that
    // number alone: what else one gives lies where its own linking put it.
    let apart = "#version 430
layout(quads) in;
layout(location = 0) flat out vec4 told;
void main() {
    gl_Position = vec4(gl_TessCoord.xy * 2.0 - 1.0, 0.0, 1.0);
    told = vec4(0.0, 0.0, float(gl_PatchVerticesIn) / 5.0, 1.0);
}";
    gl.program(&Sources {
        vertex: Some(vertex),
        evaluation: Some(apart),
        fragment: Some(fragment),
        ..Sources::default()
    });
    let apart = bound_now(gl);
    bind(gl, &one, Stage::Vertex);
    let mut uses = Uses::of(gl);
    for (points, controls, makes, evaluations) in [
        (2u8, &one, 1u8, &one),
        (4, &one, 1, &one),
        (4, &three, 3, &one),
        (4, &three, 3, &apart),
        (2, &one, 1, &apart),
        (2, &one, 1, &one),
    ] {
        bind(gl, controls, Stage::TessControl);
        // With the fragment program it was linked with, which takes what it was found to give.
        bind(gl, evaluations, Stage::TessEvaluation);
        bind(gl, evaluations, Stage::Fragment);
        gl.context.set_patch_vertices(points);
        filled(gl, &target, [7; 4]);
        gl.draw(&drawn(P::MESA_PRIM_PATCHES), &[(0, points.into(), 0)]);
        uses.note();
        let linked = std::ptr::eq(evaluations, &one);
        // The one linked with a control program of one point was told so as it was linked.
        let want = match linked {
            true => [points, makes, 1],
            false => [0, 0, makes],
        };
        let want = [want.map(|n| 51 * n).as_slice(), &[255]]
            .concat()
            .repeat(16);
        let what = format!("of {points}, into {makes}, linked {linked}");
        near(&gl.texels(&target, 0, 0, 4), &want, &what);
    }
    uses.told("a_patch_is_of_the_points_set_then");
    gl.ok();
}

/// One control program's patches are cut as the evaluation program bound then declares: into which shape, by which spacing.
fn a_patch_is_cut_as_the_evaluation_program_bound_then_says<B: HostWindows>(gl: &Gl<B>) {
    let target = gl.target();
    gl.framebuffer(&[&target], None);
    gl.vertices(&[], &[]);
    gl.context.set_patch_vertices(1);
    let linked = |declared: &str| {
        gl.program(&Sources {
            vertex: Some("#version 430\nvoid main() { gl_Position = vec4(0.0, 0.0, 0.0, 1.0); }"),
            control: Some(
                "#version 430
layout(vertices = 1) out;
void main() {
    gl_TessLevelInner[0] = gl_TessLevelInner[1] = 3.0;
    for (int i = 0; i < 4; i++) gl_TessLevelOuter[i] = 3.0;
}",
            ),
            evaluation: Some(&format!(
                "#version 430
layout({declared}) in;
void main() {{ gl_Position = vec4(gl_TessCoord.xy * 2.0 - 1.0, 0.0, 1.0); }}"
            )),
            fragment: Some(WHITE),
            ..Sources::default()
        });
        bound_now(gl)
    };
    // Of levels of three: a square of three rows of three pairs; a triangle of one within and a ring of twelve about it; a point
    // at each corner of the square's grid; and of the next even level, the square of four rows of four pairs.
    let ways = [
        ("quads, equal_spacing, ccw", 18),
        ("triangles, equal_spacing, ccw", 13),
        ("quads, equal_spacing, ccw, point_mode", 16),
        ("quads, equal_spacing, ccw", 18),
        ("quads, fractional_even_spacing, ccw", 32),
        ("quads, equal_spacing, ccw", 18),
    ];
    let made = ways.map(|(declared, _)| linked(declared));
    for stage in [Stage::Vertex, Stage::TessControl, Stage::Fragment] {
        bind(gl, &made[0], stage);
    }
    let mut uses = Uses::of(gl);
    for ((declared, primitives), evaluations) in ways.iter().zip(&made) {
        bind(gl, evaluations, Stage::TessEvaluation);
        let count = gl.counted(Q::PIPE_QUERY_PRIMITIVES_GENERATED, || {
            gl.draw(&drawn(P::MESA_PRIM_PATCHES), &[(0, 1, 0)]);
        });
        uses.note();
        assert_eq!(count, *primitives, "{declared}");
    }
    uses.told("a_patch_is_cut_as_the_evaluation_program_bound_then_says");
    gl.ok();
}
