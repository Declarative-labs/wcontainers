//! A lying implementation: any implementation wrapped so that one of its answers is wrong in one way, which the suite
//! function that states that answer must refuse (the suite's `tests!` runs each such function over its lie and requires
//! it to fail with that function's own message). A suite function no wrong implementation fails states nothing.

use wcontainers_mesa_compiler::{Flat, GlslProgram, MesaCompiler, NearestSampler, PreparedForm, SlotRange, SpirvCommonForm, Squares, TextureSwizzle, VariantForm, VariantSettings, constants};

/// A generic slot none of the suite's programs writes or reads (theirs are 0 to 5).
const UNUSED_GENERIC_SLOT: u32 = 31;

/// One wrong answer, named for the suite function that must refuse it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lie {
    /// `transforms_right`: a draw's variant made with the position not negated where `flip_y` asks it.
    FlipIgnored,
    /// `samplers_right`: a draw's variant made without the nearest samplers asked for.
    SamplersDropped,
    /// `bindings_right`: every binding of a draw's variant at a place past every slot.
    BindingsMoved,
    /// `squares_right`: points as squares reading the point size at a slot no program uses, whatever slot is asked for.
    SquaresSlotMoved,
    /// `declarations_right`: a geometry program's flat form telling more invocations than any program has.
    InvocationsOneMore,
    /// `program_facts_right`: a flat form's workgroup sizes x and y swapped.
    WorkgroupTurned,
    /// `declared_kinds_right`: a flat form's rgba32f and rgba16f images each of the other's format.
    FloatFormatsSwapped,
    /// `stage_values_right`: every variable of a flat form unreadable.
    StageValuesUnreadable,
    /// `invariance_right`: every output of a flat form invariant.
    EveryOutputInvariant,
    /// `stream_and_blend_limits_right`: a prepared program's stream buffers' strides in the reverse order.
    StrideGrown,
    /// `prepared_facts_right`: a prepared program making points exactly where it does not.
    PointsTurned,
    /// `names_right`: every GLSL name at a place past every place.
    NamesMoved,
    /// `binding_strides_right`: every binding's stride past every size.
    StridesGrown,
    /// `squares_sized_right`: squares sized exactly where they are not.
    SizedTurned,
    /// `flat_layout_right`: every image of a flat form readable where writable and writable where readable.
    ImageAccessSwapped,
    /// `compiles_and_reads_back`: every draw's variant answered as not made, though made.
    VariantUnmade,
    /// `refuses_what_is_not_a_program`: a program refused without the compiler's message.
    LogEmptied,
    /// `every_method_is_called` and `fuzz_from_the_environment`: no made program's key.
    MadeKeyNone,
    /// `every_argument_tells`: a draw's variant made for set 0, whatever set is asked for.
    SetIgnored,
    /// `samplers_right`: a draw's variant made without the swizzles asked for.
    SwizzlesDropped,
    /// `binding_strides_right`: every binding of a draw's variant at the draw's set, not the program's.
    BindingsAtDrawSet,
    /// `flat_layout_right`: a flat form's first instruction making the count of values (one past every value), every
    /// value it read and every reading of what it made as they were.
    DefPastValues,
    /// `flat_layout_right`: a flat form's first instruction reading a value reading the count of values (one past every
    /// value).
    SourcePastValues,
    /// `flat_layout_right`: every type of a flat form of 16 bits.
    TypesNarrowed,
    /// `compiles_and_reads_back`: a prepared program telling it passes through, with none of its pass-through programs.
    PassThroughDropped,
    /// `declared_kinds_right`: every texture type of a flat form of layers.
    TexturesLayered,
    /// `declared_kinds_right`: every texture type of a flat form compared.
    TexturesCompared,
    /// `stage_values_right`: every variable of a flat form a patch value.
    VariablesPatched,
    /// `stage_values_right`: every variable of a flat form on stream 1.
    VariablesStreamed,
    /// `stage_values_right`: every variable of a vertex program's flat form the second blend source.
    VariablesBlendSourced,
    /// `binding_strides_right`: every binding of a common form one set past the program's.
    CommonSetMoved,
    /// `flat_layout_right`: every operation's value of a flat form of 16 bits.
    OperationsNarrowed,
    /// `flat_layout_right`: every operation's value of a flat form of 1 bit (a boolean's width in NIR).
    OperationsOfOneBit,
}

/// `inner`, with every answer `lie` names changed.
pub struct Lying<M> {
    inner: M,
    lie: Option<Lie>,
}

impl<M: MesaCompiler> Lying<M> {
    /// `inner`, telling `lie`.
    pub const fn telling(inner: M, lie: Lie) -> Self {
        Self { inner, lie: Some(lie) }
    }

    fn is(&self, lie: Lie) -> bool {
        self.lie == Some(lie)
    }

    fn settings(&self, mut settings: VariantSettings) -> VariantSettings {
        if self.is(Lie::FlipIgnored) {
            settings.transform.flip_y = false;
            settings.key_transform.flip_y = false;
        }
        if self.is(Lie::SetIgnored) {
            settings.set = 0;
        }
        settings
    }

    fn samplers<'a>(&self, samplers: &'a [NearestSampler]) -> &'a [NearestSampler] {
        if self.is(Lie::SamplersDropped) { &[] } else { samplers }
    }

    fn swizzles<'a>(&self, swizzles: &'a [TextureSwizzle]) -> &'a [TextureSwizzle] {
        if self.is(Lie::SwizzlesDropped) { &[] } else { swizzles }
    }

    /// A draw's variant form, the draw asking for `set`.
    fn form<V>(&self, mut form: VariantForm<V>, set: u32) -> VariantForm<V> {
        if self.is(Lie::VariantUnmade) {
            form.result = u32::MAX;
        }
        for binding in &mut form.bindings {
            if self.is(Lie::BindingsAtDrawSet) {
                binding.set = set;
            }
            if self.is(Lie::BindingsMoved) {
                binding.new_binding = u32::MAX;
            }
            if self.is(Lie::StridesGrown) {
                binding.stride = u32::MAX;
            }
        }
        form
    }

    fn common<S>(&self, mut form: SpirvCommonForm<S>) -> SpirvCommonForm<S> {
        for binding in &mut form.bindings {
            if self.is(Lie::StridesGrown) {
                binding.stride = u32::MAX;
            }
            if self.is(Lie::CommonSetMoved) {
                binding.set = binding.set.wrapping_add(1);
            }
        }
        form
    }

    fn flat(&self, flat: Option<Flat>) -> Option<Flat> {
        let mut flat = flat?;
        if self.is(Lie::InvocationsOneMore) && flat.stage == constants::FLAT_GEOMETRY {
            flat.geometry.invocations = u32::MAX;
        }
        if self.is(Lie::WorkgroupTurned) {
            flat.workgroup_size.swap(0, 1);
        }
        if self.is(Lie::DefPastValues)
            && let Some(instr) = flat.instrs.first_mut()
        {
            instr.def = flat.values;
        }
        if self.is(Lie::SourcePastValues)
            && let Some(instr) = flat.instrs.iter_mut().find(|instr| instr.sources > 0)
        {
            instr.src[0].def = flat.values;
        }
        for ty in &mut flat.types {
            if self.is(Lie::TypesNarrowed) {
                ty.bits = 16;
            }
            if self.is(Lie::TexturesLayered) && ty.kind == constants::TYPE_TEXTURE {
                ty.arrayed = 1;
            }
            if self.is(Lie::TexturesCompared) && ty.kind == constants::TYPE_TEXTURE {
                ty.shadow = 1;
            }
        }
        for instr in &mut flat.instrs {
            if self.is(Lie::OperationsNarrowed) && instr.kind == constants::FLAT_ALU {
                instr.bits = 16;
            }
            if self.is(Lie::OperationsOfOneBit) && instr.kind == constants::FLAT_ALU {
                instr.bits = 1;
            }
        }
        let images: Vec<bool> = flat.vars.iter().map(|var| usize::try_from(var.type_).ok().and_then(|ty| flat.types.get(ty)).is_some_and(|ty| ty.kind == constants::TYPE_IMAGE)).collect();
        let vertex = flat.stage == constants::FLAT_VERTEX;
        for (var, is_image) in flat.vars.iter_mut().zip(images) {
            if self.is(Lie::FloatFormatsSwapped) {
                var.format = match var.format {
                    constants::FORMAT_RGBA32_FLOAT => constants::FORMAT_RGBA16_FLOAT,
                    constants::FORMAT_RGBA16_FLOAT => constants::FORMAT_RGBA32_FLOAT,
                    other => other,
                };
            }
            if self.is(Lie::StageValuesUnreadable) {
                var.readable = 0;
            }
            if self.is(Lie::VariablesPatched) {
                var.patch = 1;
            }
            if self.is(Lie::VariablesStreamed) {
                var.stream = 1;
            }
            if self.is(Lie::VariablesBlendSourced) && vertex {
                var.blend_source = 1;
            }
            if self.is(Lie::EveryOutputInvariant) && var.mode == constants::VAR_OUTPUT {
                var.invariant = 1;
            }
            if self.is(Lie::ImageAccessSwapped) && is_image {
                std::mem::swap(&mut var.readable, &mut var.writable);
            }
        }
        Some(flat)
    }

    fn prepared<P, D>(&self, mut form: PreparedForm<P, D>) -> PreparedForm<P, D> {
        if self.is(Lie::StrideGrown) {
            form.strides.reverse();
        }
        if self.is(Lie::PointsTurned) {
            form.makes_points = !form.makes_points;
        }
        if self.is(Lie::PassThroughDropped) {
            form.pass_through = form.pass_through.map(|_| None);
        }
        form
    }

    fn at(&self, at: u32) -> u32 {
        if self.is(Lie::SquaresSlotMoved) { UNUSED_GENERIC_SLOT } else { at }
    }

    fn squares<D>(&self, mut squares: Squares<D>) -> Squares<D> {
        if self.is(Lie::SizedTurned) {
            squares.sized = !squares.sized;
        }
        squares
    }
}

impl<M: MesaCompiler> MesaCompiler for Lying<M> {
    type SpirvShader = M::SpirvShader;
    type SpirvCommon = M::SpirvCommon;
    type ReceivedVertex = M::ReceivedVertex;
    type ReceivedFragment = M::ReceivedFragment;
    type ReceivedCompute = M::ReceivedCompute;
    type ReceivedGeometry = M::ReceivedGeometry;
    type ReceivedTessControl = M::ReceivedTessControl;
    type ReceivedTessEvaluation = M::ReceivedTessEvaluation;
    type PreparedVertex = M::PreparedVertex;
    type PreparedFragment = M::PreparedFragment;
    type PreparedCompute = M::PreparedCompute;
    type PreparedGeometry = M::PreparedGeometry;
    type PreparedTessControl = M::PreparedTessControl;
    type PreparedTessEvaluation = M::PreparedTessEvaluation;
    type Made = M::Made;
    type Variant = M::Variant;

    /// The inner compiler, telling no lie.
    fn new() -> Self {
        Self { inner: M::new(), lie: None }
    }

    fn spirv_read(&self, words: &[u32], stage: u32, entry_point: &core::ffi::CStr, alpha_to_one: bool) -> Option<Self::SpirvShader> {
        self.inner.spirv_read(words, stage, entry_point, alpha_to_one)
    }

    fn spirv_shader_key(&self, shader: &Self::SpirvShader) -> Option<Vec<u8>> {
        self.inner.spirv_shader_key(shader)
    }

    fn spirv_to_common_form(&self, taken: Self::SpirvShader, set: u32, ranges: &[SlotRange; 4]) -> SpirvCommonForm<Self::SpirvCommon> {
        self.common(self.inner.spirv_to_common_form(taken, set, ranges))
    }

    fn spirv_common_flatten(&self, taken: Self::SpirvCommon) -> Option<Flat> {
        self.flat(self.inner.spirv_common_flatten(taken))
    }

    fn glsl_to_nir(&self, sources: [Option<&core::ffi::CStr>; 6]) -> Result<GlslProgram<Self::ReceivedVertex, Self::ReceivedFragment, Self::ReceivedCompute, Self::ReceivedGeometry, Self::ReceivedTessControl, Self::ReceivedTessEvaluation>, Vec<u8>> {
        let mut program = self.inner.glsl_to_nir(sources).map_err(|log| if self.is(Lie::LogEmptied) { Vec::new() } else { log })?;
        if self.is(Lie::NamesMoved) {
            program.names.iter_mut().flatten().for_each(|name| name.at = u32::MAX);
        }
        Ok(program)
    }

    fn received_vertex_prepare(&self, taken: Self::ReceivedVertex) -> PreparedForm<Self::PreparedVertex, Self::Made> {
        self.prepared(self.inner.received_vertex_prepare(taken))
    }

    fn received_fragment_prepare(&self, taken: Self::ReceivedFragment) -> PreparedForm<Self::PreparedFragment, Self::Made> {
        self.prepared(self.inner.received_fragment_prepare(taken))
    }

    fn received_compute_prepare(&self, taken: Self::ReceivedCompute) -> PreparedForm<Self::PreparedCompute, Self::Made> {
        self.prepared(self.inner.received_compute_prepare(taken))
    }

    fn received_geometry_prepare(&self, taken: Self::ReceivedGeometry) -> PreparedForm<Self::PreparedGeometry, Self::Made> {
        self.prepared(self.inner.received_geometry_prepare(taken))
    }

    fn received_tess_control_prepare(&self, taken: Self::ReceivedTessControl) -> PreparedForm<Self::PreparedTessControl, Self::Made> {
        self.prepared(self.inner.received_tess_control_prepare(taken))
    }

    fn received_tess_evaluation_prepare(&self, taken: Self::ReceivedTessEvaluation) -> PreparedForm<Self::PreparedTessEvaluation, Self::Made> {
        self.prepared(self.inner.received_tess_evaluation_prepare(taken))
    }

    fn prepared_vertex_variant(&self, shader: &Self::PreparedVertex, settings: VariantSettings, swizzles: &[TextureSwizzle], samplers: &[NearestSampler]) -> VariantForm<Self::Variant> {
        let set = settings.set;
        self.form(self.inner.prepared_vertex_variant(shader, self.settings(settings), self.swizzles(swizzles), self.samplers(samplers)), set)
    }

    fn prepared_fragment_variant(&self, shader: &Self::PreparedFragment, settings: VariantSettings, swizzles: &[TextureSwizzle], samplers: &[NearestSampler]) -> VariantForm<Self::Variant> {
        let set = settings.set;
        self.form(self.inner.prepared_fragment_variant(shader, self.settings(settings), self.swizzles(swizzles), self.samplers(samplers)), set)
    }

    fn prepared_compute_variant(&self, shader: &Self::PreparedCompute, settings: VariantSettings, swizzles: &[TextureSwizzle], samplers: &[NearestSampler]) -> VariantForm<Self::Variant> {
        let set = settings.set;
        self.form(self.inner.prepared_compute_variant(shader, self.settings(settings), self.swizzles(swizzles), self.samplers(samplers)), set)
    }

    fn prepared_geometry_variant(&self, shader: &Self::PreparedGeometry, settings: VariantSettings, swizzles: &[TextureSwizzle], samplers: &[NearestSampler]) -> VariantForm<Self::Variant> {
        let set = settings.set;
        self.form(self.inner.prepared_geometry_variant(shader, self.settings(settings), self.swizzles(swizzles), self.samplers(samplers)), set)
    }

    fn prepared_tess_control_variant(&self, shader: &Self::PreparedTessControl, settings: VariantSettings, swizzles: &[TextureSwizzle], samplers: &[NearestSampler]) -> VariantForm<Self::Variant> {
        let set = settings.set;
        self.form(self.inner.prepared_tess_control_variant(shader, self.settings(settings), self.swizzles(swizzles), self.samplers(samplers)), set)
    }

    fn prepared_tess_evaluation_variant(&self, shader: &Self::PreparedTessEvaluation, settings: VariantSettings, swizzles: &[TextureSwizzle], samplers: &[NearestSampler]) -> VariantForm<Self::Variant> {
        let set = settings.set;
        self.form(self.inner.prepared_tess_evaluation_variant(shader, self.settings(settings), self.swizzles(swizzles), self.samplers(samplers)), set)
    }

    fn prepared_vertex_points_as_squares(&self, vs: &Self::PreparedVertex, at: u32, largest: f32) -> Squares<Self::Made> {
        self.squares(self.inner.prepared_vertex_points_as_squares(vs, self.at(at), largest))
    }

    fn prepared_tess_evaluation_points_as_squares(&self, vs: &Self::PreparedTessEvaluation, at: u32, largest: f32) -> Squares<Self::Made> {
        self.squares(self.inner.prepared_tess_evaluation_points_as_squares(vs, self.at(at), largest))
    }

    fn prepared_geometry_points_as_squares(&self, gs: &Self::PreparedGeometry, at: u32, largest: f32, block: u32) -> Squares<Self::Made> {
        self.squares(self.inner.prepared_geometry_points_as_squares(gs, self.at(at), largest, block))
    }

    fn made_key(&self, shader: &Self::Made) -> Option<Vec<u8>> {
        self.inner.made_key(shader).filter(|_| !self.is(Lie::MadeKeyNone))
    }

    fn made_named_layer_location(&self, shader: &Self::Made) -> u32 {
        self.inner.made_named_layer_location(shader)
    }

    fn made_variant(&self, shader: &Self::Made, settings: VariantSettings, swizzles: &[TextureSwizzle], samplers: &[NearestSampler]) -> VariantForm<Self::Variant> {
        let set = settings.set;
        self.form(self.inner.made_variant(shader, self.settings(settings), self.swizzles(swizzles), self.samplers(samplers)), set)
    }

    fn variant_flatten(&self, taken: Self::Variant, points_in: u32) -> Option<Flat> {
        self.flat(self.inner.variant_flatten(taken, points_in))
    }
}
