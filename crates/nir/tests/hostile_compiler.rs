//! A compiler giving numbers outside the bridge's enumerations: every one is refused by name
//! (`ConvertError::Unknown`), never read as a variant it is not. The compiler is a stand-in
//! implementation of the Mesa compiler trait, so no Mesa is reached.
#![cfg(all(mesa, feature = "standalone"))]

use std::cell::RefCell;
use wcontainers_mesa_compiler::{
    Binding, Flat, FlatGeometry, FlatTessellation, FlatType, GlslName, GlslProgram, MesaCompiler,
    NearestSampler, PreparedForm, SlotRange, SpirvCommonForm, Squares, StreamOutput,
    TextureSwizzle, VariantForm, VariantSettings, constants,
};
use wcontainers_nir::ConvertError;
use wcontainers_nir::mesa::{
    DrawSettings, GLSL_NAME_KIND, GlslStage, SLOT_KIND, SQUARES_KIND, Stage, VARIANT_RESULT,
};

/// The stages a GLSL program has a source for (`enum wc_stage`).
const STAGES: usize = constants::STAGES as usize;

/// What the stand-in gives back.
#[derive(Clone)]
struct Given {
    flat: Option<Flat>,
    bindings: Vec<Binding>,
    glsl_names: Vec<GlslName>,
    variant_result: u32,
    squares_kind: u32,
    streamed: Vec<StreamOutput>,
    strides: [u32; 4],
    streams_elsewhere: bool,
}

impl Default for Given {
    /// Every step made, nothing in it.
    fn default() -> Given {
        Given {
            flat: None,
            bindings: Vec::new(),
            glsl_names: Vec::new(),
            variant_result: constants::VARIANT_MADE,
            squares_kind: constants::SQUARES_ONE_PIXEL,
            streamed: Vec::new(),
            strides: [0; 4],
            streams_elsewhere: false,
        }
    }
}

thread_local! {
    static GIVEN: RefCell<Given> = RefCell::new(Given::default());
}

/// What the test set.
fn given() -> Given {
    GIVEN.with(|g| g.borrow().clone())
}

/// A compiler whose answers the test sets.
#[derive(Clone)]
struct Hostile;

impl MesaCompiler for Hostile {
    type SpirvShader = ();
    type SpirvCommon = ();
    type ReceivedVertex = ();
    type ReceivedFragment = ();
    type ReceivedCompute = ();
    type ReceivedGeometry = ();
    type ReceivedTessControl = ();
    type ReceivedTessEvaluation = ();
    type PreparedVertex = ();
    type PreparedFragment = ();
    type PreparedCompute = ();
    type PreparedGeometry = ();
    type PreparedTessControl = ();
    type PreparedTessEvaluation = ();
    type Made = ();
    type Variant = ();

    fn new() -> Hostile {
        Hostile
    }
    fn spirv_read(&self, _: &[u32], _: u32, _: &core::ffi::CStr, _: bool) -> Option<()> {
        Some(())
    }
    fn spirv_shader_key(&self, _: &()) -> Option<Vec<u8>> {
        Some(Vec::new())
    }
    fn spirv_to_common_form(&self, _: (), _: u32, _: &[SlotRange; 4]) -> SpirvCommonForm<()> {
        SpirvCommonForm {
            shader: None,
            bindings: Vec::new(),
            result: constants::BIND_OK,
        }
    }
    fn spirv_common_flatten(&self, _: ()) -> Option<Flat> {
        given().flat
    }
    fn glsl_to_nir(
        &self,
        _: [Option<&core::ffi::CStr>; STAGES],
    ) -> Result<GlslProgram<(), (), (), (), (), ()>, Vec<u8>> {
        // A vertex stage only, whatever the sources.
        Ok(GlslProgram {
            vertex: Some(()),
            fragment: None,
            compute: None,
            geometry: None,
            tess_control: None,
            tess_evaluation: None,
            names: std::array::from_fn(|at| {
                if at == 0 {
                    given().glsl_names
                } else {
                    Vec::new()
                }
            }),
            log: None,
        })
    }
    fn received_vertex_prepare(&self, _: ()) -> PreparedForm<(), ()> {
        PreparedForm {
            shader: Some(()),
            key: Vec::new(),
            streamed: given().streamed,
            strides: given().strides,
            streams_elsewhere: given().streams_elsewhere,
            reads_sample_positions: false,
            writes_sample_mask: false,
            fetches_target: false,
            formatless_images: 0,
            integer_sampled_units: 0,
            named_layer: u32::MAX,
            passes_through: false,
            pass_through: [None, None, None, None, None],
            generic_end: 0,
            geometry_vertices_out: 0,
            control_points_out: 0,
            makes_points: false,
        }
    }
    fn prepared_vertex_variant(
        &self,
        _: &(),
        _: VariantSettings,
        _: &[TextureSwizzle],
        _: &[NearestSampler],
    ) -> VariantForm<()> {
        VariantForm {
            shader: Some(()),
            result: given().variant_result,
            key: Vec::new(),
            bindings: given().bindings,
        }
    }
    fn prepared_vertex_points_as_squares(&self, _: &(), _: u32, _: f32) -> Squares<()> {
        Squares {
            kind: given().squares_kind,
            sized: false,
            before: None,
            geometry: None,
        }
    }
    fn prepared_tess_evaluation_points_as_squares(
        &self,
        tes: &(),
        at: u32,
        largest: f32,
    ) -> Squares<()> {
        self.prepared_vertex_points_as_squares(tes, at, largest)
    }
    fn prepared_geometry_points_as_squares(
        &self,
        gs: &(),
        at: u32,
        largest: f32,
        _: u32,
    ) -> Squares<()> {
        self.prepared_vertex_points_as_squares(gs, at, largest)
    }
    fn received_fragment_prepare(&self, shader: ()) -> PreparedForm<(), ()> {
        self.received_vertex_prepare(shader)
    }
    fn received_compute_prepare(&self, shader: ()) -> PreparedForm<(), ()> {
        self.received_vertex_prepare(shader)
    }
    fn received_geometry_prepare(&self, shader: ()) -> PreparedForm<(), ()> {
        self.received_vertex_prepare(shader)
    }
    fn received_tess_control_prepare(&self, shader: ()) -> PreparedForm<(), ()> {
        self.received_vertex_prepare(shader)
    }
    fn received_tess_evaluation_prepare(&self, shader: ()) -> PreparedForm<(), ()> {
        self.received_vertex_prepare(shader)
    }
    fn prepared_fragment_variant(
        &self,
        shader: &(),
        settings: VariantSettings,
        swizzles: &[TextureSwizzle],
        samplers: &[NearestSampler],
    ) -> VariantForm<()> {
        self.prepared_vertex_variant(shader, settings, swizzles, samplers)
    }
    fn prepared_compute_variant(
        &self,
        shader: &(),
        settings: VariantSettings,
        swizzles: &[TextureSwizzle],
        samplers: &[NearestSampler],
    ) -> VariantForm<()> {
        self.prepared_vertex_variant(shader, settings, swizzles, samplers)
    }
    fn prepared_geometry_variant(
        &self,
        shader: &(),
        settings: VariantSettings,
        swizzles: &[TextureSwizzle],
        samplers: &[NearestSampler],
    ) -> VariantForm<()> {
        self.prepared_vertex_variant(shader, settings, swizzles, samplers)
    }
    fn prepared_tess_control_variant(
        &self,
        shader: &(),
        settings: VariantSettings,
        swizzles: &[TextureSwizzle],
        samplers: &[NearestSampler],
    ) -> VariantForm<()> {
        self.prepared_vertex_variant(shader, settings, swizzles, samplers)
    }
    fn prepared_tess_evaluation_variant(
        &self,
        shader: &(),
        settings: VariantSettings,
        swizzles: &[TextureSwizzle],
        samplers: &[NearestSampler],
    ) -> VariantForm<()> {
        self.prepared_vertex_variant(shader, settings, swizzles, samplers)
    }
    fn made_key(&self, _: &()) -> Option<Vec<u8>> {
        Some(Vec::new())
    }
    fn made_named_layer_location(&self, _: &()) -> u32 {
        u32::MAX
    }
    fn made_variant(
        &self,
        shader: &(),
        settings: VariantSettings,
        swizzles: &[TextureSwizzle],
        samplers: &[NearestSampler],
    ) -> VariantForm<()> {
        self.prepared_vertex_variant(shader, settings, swizzles, samplers)
    }
    fn variant_flatten(&self, _: (), _: u32) -> Option<Flat> {
        given().flat
    }
}

/// The stand-in's GLSL program, prepared.
fn prepared() -> wcontainers_nir::mesa::Prepared<Hostile> {
    GlslStage::<Hostile>::compile(&[(Stage::Compute, "void main() {}")])
        .expect("the stand-in compiles it")
        .pop()
        .expect("one stage")
        .received
        .prepare()
        .expect("the stand-in prepares it")
}

/// A compute program with nothing in it, which route B takes.
fn empty() -> Flat {
    Flat {
        stage: wcontainers_mesa_compiler::constants::FLAT_COMPUTE,
        workgroup_size: [1, 1, 1],
        early_fragment_tests: 0,
        values: 0,
        types: Vec::new(),
        fields: Vec::new(),
        vars: Vec::new(),
        initialisers: Vec::new(),
        instrs: Vec::new(),
        geometry: FlatGeometry {
            input: 0,
            output: 0,
            vertices_in: 0,
            max_vertices: 0,
            invocations: 0,
            streams: 0,
        },
        tessellation: FlatTessellation {
            points_in: 0,
            points_out: 0,
            domain: 0,
            spacing: 0,
            counter_clockwise: 0,
            point_mode: 0,
        },
    }
}

/// Route B's answer for the flat form `flat`.
fn routed(flat: Flat) -> Result<(), ConvertError> {
    wcontainers_nir::direct::route(flat).map(|_| ())
}

/// Far past any enumeration's last value.
const BEYOND: u32 = 0x8000_0001;

/// What a program streams is what the compiler says of it, each value and each buffer's stride, one program after another; of one that streams
/// what has no place in the module nothing is said.
#[test]
fn what_a_program_streams_is_what_the_compiler_says() {
    let output = |n: u32| StreamOutput {
        buffer: n % 4,
        offset: 4 * n + 8,
        location: 30 - n,
        position: n == 2,
        first_component: (n % 3) as u8,
        components: (4 - n % 4) as u8,
    };
    for (first, count, strides) in [
        (0, 4, [16, 32, 48, 64]),
        (5, 3, [12, 0, 20, 4]),
        (9, 0, [0; 4]),
    ] {
        let streamed: Vec<_> = (first..first + count).map(output).collect();
        let told = |streams_elsewhere| {
            GIVEN.with(|g| {
                *g.borrow_mut() = Given {
                    streamed: streamed.clone(),
                    strides,
                    streams_elsewhere,
                    ..Given::default()
                }
            });
            prepared().streamed
        };
        let own = told(false).expect("what it streams");
        assert_eq!(own.strides, strides);
        assert_eq!(own.outputs.len(), streamed.len());
        for (own, given) in own.outputs.iter().zip(&streamed) {
            let parts = (own.first_component, own.components);
            assert_eq!(
                (own.buffer, own.offset, own.location),
                (given.buffer, given.offset, given.location)
            );
            assert_eq!(
                (own.position, parts),
                (given.position, (given.first_component, given.components))
            );
        }
        assert_eq!(told(true), None);
    }
}

#[test]
fn the_empty_program_is_taken() {
    assert!(routed(empty()).is_ok());
}

#[test]
fn a_stage_outside_its_enumeration_is_refused_by_name() {
    let mut flat = empty();
    flat.stage = BEYOND;
    assert_eq!(
        routed(flat),
        Err(ConvertError::Unknown("enum wc_stage_kind", BEYOND))
    );
}

#[test]
fn a_type_kind_outside_its_enumeration_is_refused_by_name() {
    let mut flat = empty();
    flat.types.push(FlatType {
        kind: BEYOND,
        scalar: 0,
        bits: 32,
        components: 1,
        columns: 1,
        length: 0,
        element: 0,
        stride: 0,
        row_major: 0,
        dim: 0,
        arrayed: 0,
        shadow: 0,
        multisampled: 0,
        sampled: 0,
    });
    assert_eq!(
        routed(flat),
        Err(ConvertError::Unknown("enum wc_type_kind", BEYOND))
    );
}

#[test]
fn a_geometry_input_outside_its_enumeration_is_refused_by_name() {
    let mut flat = empty();
    flat.geometry.input = BEYOND;
    assert_eq!(
        routed(flat),
        Err(ConvertError::Unknown("enum wc_geometry_input", BEYOND))
    );
}

#[test]
fn a_binding_kind_outside_its_enumeration_is_refused_by_name() {
    let binding = Binding {
        kind: BEYOND,
        set: 0,
        binding: 0,
        count: 1,
        new_binding: 0,
        stride: 0,
    };
    GIVEN.with(|g| g.borrow_mut().bindings = vec![binding]);
    let refused = prepared()
        .variant(&DrawSettings::default(), &[], &[])
        .map(|_| ());
    assert_eq!(refused, Err(ConvertError::Unknown(SLOT_KIND, BEYOND)));
}

#[test]
fn a_glsl_name_kind_outside_its_enumeration_is_refused_by_name() {
    let name = GlslName {
        kind: BEYOND,
        name: Some(b"x".to_vec()),
        type_: None,
        interpolation: 0,
        at: 0,
        count: 1,
        element: 0,
    };
    GIVEN.with(|g| g.borrow_mut().glsl_names = vec![name]);
    let refused = GlslStage::<Hostile>::compile(&[(Stage::Compute, "void main() {}")]).map(|_| ());
    assert_eq!(refused, Err(ConvertError::Unknown(GLSL_NAME_KIND, BEYOND)));
}

#[test]
fn a_variant_result_outside_its_enumeration_is_refused_by_name() {
    GIVEN.with(|g| g.borrow_mut().variant_result = BEYOND);
    let refused = prepared()
        .variant(&DrawSettings::default(), &[], &[])
        .map(|_| ());
    assert_eq!(refused, Err(ConvertError::Unknown(VARIANT_RESULT, BEYOND)));
}

#[test]
fn a_squares_kind_outside_its_enumeration_is_refused_by_name() {
    GIVEN.with(|g| g.borrow_mut().squares_kind = BEYOND);
    let refused = prepared().points_as_squares(0, 1.0).map(|_| ());
    assert_eq!(refused, Err(ConvertError::Unknown(SQUARES_KIND, BEYOND)));
}

#[test]
fn squares_made_without_their_program_are_refused_by_name() {
    GIVEN.with(|g| g.borrow_mut().squares_kind = constants::SQUARES_MADE);
    let refused = prepared().points_as_squares(0, 1.0).map(|_| ());
    assert_eq!(
        refused,
        Err(ConvertError::Unknown(SQUARES_KIND, constants::SQUARES_MADE))
    );
}
