//! Program stages on the Gallium trait: each `create_*_state` hands over the stage st/mesa received,
//! typed by its stage (the Mesa compiler's `Received*` kinds), which the driver's steps at creation
//! prepare once ([`wcontainers_nir::mesa::Received::prepare`]); every draw's variant starts from it.

use std::collections::HashMap;
use std::rc::Rc;

use wcontainers_mesa_compiler::MesaCompiler;
use wcontainers_mesa_compiler_direct::Bridge;
use wcontainers_nir::ConvertError;
use wcontainers_nir::mesa::{
    Assembled, DrawSettings, Made, NearestSampler, Prepared, Received, ReceivedShader,
    StreamedOutputs, TextureSwizzle, Variant,
};
use wcontainers_shaders::stage::{STREAM_BUFFERS, StreamOutput};

use crate::guest::refuse;
use crate::stage::Stage;
use crate::stream;

/// A program as a map key: its content's key, so that programs of equal content share what was made
/// of them, also after one is deleted and another made.
pub type ShaderId = [u8; wcontainers_shaders::cache::KEY_BYTES];

/// What a program streams while stream output is bound: the stage helper's declaration, none, or why
/// it cannot.
type Streamed = Result<Option<StreamOutput>, &'static str>;

/// A program stage as the driver keeps it: prepared, with what it streams.
pub struct Shader {
    pub stage: Stage,
    pub prepared: Prepared<Bridge>,
    /// What a vertex, evaluation or geometry program streams.
    pub streamed: Streamed,
    /// For a vertex or evaluation program using storage, which WebGPU lets no vertex program write:
    /// the geometry programs passing each primitive's vertices on, by the primitive taken, which make
    /// the stage helper run it as compute work. An entry is none where it cannot be made.
    pub pass_through: Option<[Option<Rc<MadeShader>>; Assembled::ALL.len()]>,
}

/// A program the driver's steps made of one st/mesa handed over: a pass-through geometry program, a
/// copy that also writes its point size at a location, or a geometry program drawing points as
/// squares.
pub struct MadeShader {
    pub stage: Stage,
    /// Its content's key.
    pub id: ShaderId,
    made: Made<Bridge>,
    named_layer: Option<u32>,
    streamed: Streamed,
    /// A pass-through program's output is points.
    makes_points: bool,
}

impl MadeShader {
    /// `made`, of `stage`, which streams `streamed`.
    pub fn new(
        stage: Stage,
        made: Made<Bridge>,
        streamed: Streamed,
        makes_points: bool,
    ) -> Result<Rc<MadeShader>, ConvertError> {
        let named_layer = match stage {
            Stage::Geometry => made.named_layer_location(),
            _ => None,
        };
        Ok(Rc::new(MadeShader {
            stage,
            id: made.key()?,
            made,
            named_layer,
            streamed,
            makes_points,
        }))
    }
}

/// A program a draw runs.
#[derive(Clone)]
pub enum Drawn {
    Given(Rc<Shader>),
    Made(Rc<MadeShader>),
}

impl Drawn {
    pub fn stage(&self) -> Stage {
        match self {
            Drawn::Given(shader) => shader.stage,
            Drawn::Made(shader) => shader.stage,
        }
    }

    pub fn id(&self) -> ShaderId {
        match self {
            Drawn::Given(shader) => shader.prepared.key,
            Drawn::Made(shader) => shader.id,
        }
    }

    pub fn streamed(&self) -> &Streamed {
        match self {
            Drawn::Given(shader) => &shader.streamed,
            Drawn::Made(shader) => &shader.streamed,
        }
    }

    /// For a geometry program naming layers, the location after its generic outputs.
    pub fn named_layer(&self) -> Option<u32> {
        match self {
            Drawn::Given(shader) => shader.prepared.named_layer,
            Drawn::Made(shader) => shader.named_layer,
        }
    }

    /// Whether its output is points: an evaluation program in point mode, or a geometry program.
    pub fn makes_points(&self) -> bool {
        match self {
            Drawn::Given(shader) => shader.prepared.makes_points,
            Drawn::Made(shader) => shader.makes_points,
        }
    }

    /// Whether it reads its first target's texels.
    pub fn fetches_target(&self) -> bool {
        matches!(self, Drawn::Given(shader) if shader.prepared.fetches_target)
    }

    /// The driver's steps at a draw on a copy of the program.
    pub fn variant(
        &self,
        settings: &DrawSettings,
        swizzles: &[TextureSwizzle],
        samplers: &[NearestSampler],
    ) -> Result<Variant<Bridge>, ConvertError> {
        match self {
            Drawn::Given(shader) => shader.prepared.variant(settings, swizzles, samplers),
            Drawn::Made(shader) => {
                let stage = match shader.stage {
                    Stage::Vertex => wcontainers_nir::mesa::Stage::Vertex,
                    Stage::Fragment => wcontainers_nir::mesa::Stage::Fragment,
                    Stage::Compute => wcontainers_nir::mesa::Stage::Compute,
                    Stage::Geometry => wcontainers_nir::mesa::Stage::Geometry,
                    Stage::TessControl => wcontainers_nir::mesa::Stage::TessControl,
                    Stage::TessEvaluation => wcontainers_nir::mesa::Stage::TessEvaluation,
                };
                shader.made.variant(stage, settings, swizzles, samplers)
            }
        }
    }
}

/// What a program of `stage` streams of its `outputs`: only the last stage before the rasterizer streams any, and the compiler
/// gives none it could not place.
fn streamed(stage: Stage, outputs: Option<&StreamedOutputs>) -> Streamed {
    let last = matches!(
        stage,
        Stage::Vertex | Stage::Geometry | Stage::TessEvaluation
    );
    match outputs {
        _ if !last => Ok(None),
        Some(streamed) if streamed.outputs.is_empty() => Ok(None),
        Some(streamed) => Ok(Some(stream::declaration(streamed))),
        None => Err("a streamed value that is neither at a location nor the position"),
    }
}

/// The stage st/mesa handed over, prepared; refused by name where the compiler gives no program.
pub fn create(shader: ReceivedShader<Bridge>) -> Rc<Shader> {
    let prepared = Received::new(Bridge::new(), shader).prepare();
    given(prepared.unwrap_or_else(|e| {
        refuse(format_args!("a program the driver's steps refused: {e}"));
    }))
}

/// The program `prepared`, with the pass-through programs that stream what it streams.
fn given(mut prepared: Prepared<Bridge>) -> Rc<Shader> {
    let stage = match prepared.stage() {
        wcontainers_nir::mesa::Stage::Vertex => Stage::Vertex,
        wcontainers_nir::mesa::Stage::Fragment => Stage::Fragment,
        wcontainers_nir::mesa::Stage::Compute => Stage::Compute,
        wcontainers_nir::mesa::Stage::Geometry => Stage::Geometry,
        wcontainers_nir::mesa::Stage::TessControl => Stage::TessControl,
        wcontainers_nir::mesa::Stage::TessEvaluation => Stage::TessEvaluation,
    };
    let streamed = streamed(stage, prepared.streamed.as_ref());
    let pass_through = prepared.pass_through.take().map(|made| {
        let points = Assembled::Points as usize;
        let mut taken = 0;
        made.map(|made| {
            let of_points = taken == points || prepared.makes_points;
            taken += 1;
            let shader = MadeShader::new(Stage::Geometry, made?, streamed.clone(), of_points);
            Some(shader.unwrap_or_else(|e| {
                refuse(format_args!(
                    "a pass-through program whose content has no key: {e}"
                ))
            }))
        })
    });
    Rc::new(Shader {
        stage,
        prepared,
        streamed,
        pass_through,
    })
}

impl Shader {
    /// Its content's key and its pass-through programs', by which contexts keep what they made of
    /// them.
    pub fn ids(&self) -> impl Iterator<Item = ShaderId> {
        let made = self.pass_through.iter().flatten().flatten();
        std::iter::once(self.prepared.key).chain(made.map(|made| made.id))
    }
}

/// How many programs of each content are live on the screen.
#[derive(Default)]
pub struct Live(HashMap<ShaderId, usize>);

impl Live {
    /// Notes `shader` made.
    pub fn made(&mut self, shader: &Shader) {
        for id in shader.ids() {
            *self.0.entry(id).or_default() += 1;
        }
    }

    /// Notes `shader` deleted; the contents no live program has any more.
    pub fn deleted(&mut self, shader: &Shader) -> Vec<ShaderId> {
        let mut gone = Vec::new();
        for id in shader.ids() {
            let Some(count) = self.0.get_mut(&id) else {
                continue;
            };
            *count -= 1;
            if *count == 0 {
                self.0.remove(&id);
                gone.push(id);
            }
        }
        gone
    }

    pub fn has(&self, id: &ShaderId) -> bool {
        self.0.contains_key(id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use wcontainers_nir::mesa::StreamedOutput;

    /// The last stages before the rasterizer stream what is declared, or nothing where nothing is; one the compiler could not
    /// place says why, of those stages alone.
    #[test]
    fn only_a_last_stage_streams_and_only_what_is_declared() {
        let one = StreamedOutputs {
            outputs: vec![StreamedOutput {
                buffer: 1,
                offset: 4,
                location: 3,
                position: false,
                first_component: 0,
                components: 2,
            }],
            strides: [0, 12, 0, 0],
        };
        let none = StreamedOutputs {
            outputs: Vec::new(),
            ..one.clone()
        };
        for (stage, last) in [
            (Stage::Vertex, true),
            (Stage::TessEvaluation, true),
            (Stage::Geometry, true),
            (Stage::TessControl, false),
            (Stage::Fragment, false),
            (Stage::Compute, false),
        ] {
            let want = last.then(|| stream::declaration(&one));
            assert_eq!(streamed(stage, Some(&one)), Ok(want));
            assert_eq!(streamed(stage, Some(&none)), Ok(None));
            assert_eq!(streamed(stage, None).is_err(), last);
        }
    }

    /// Each program made streams what the compiler says it streams, and so does each pass-through program after it, one program after
    /// another.
    #[test]
    fn each_program_and_its_pass_throughs_stream_what_it_says() {
        let source = c"#version 450
layout(std430, binding = 0) buffer Held { uint held; };
void main() { atomicAdd(held, 1u); gl_Position = vec4(gl_VertexID); }";
        let output = |buffer, location, components| StreamedOutput {
            buffer,
            offset: 0,
            location,
            position: false,
            first_component: 0,
            components,
        };
        for (outputs, strides) in [
            (vec![output(0, 0, 4)], [16, 0, 0, 0]),
            (Vec::new(), [0; 4]),
            (vec![output(1, 2, 3), output(0, 5, 1)], [4, 12, 0, 0]),
            (vec![output(0, 0, 4)], [16, 0, 0, 0]),
        ] {
            let sources = [Some(source), None, None, None, None, None];
            let compiled = Bridge::new().glsl_to_nir(sources);
            let compiled = compiled.unwrap_or_else(|log| panic!("{}", log.escape_ascii()));
            let vertex =
                ReceivedShader::<Bridge>::Vertex(compiled.vertex.expect("its vertex stage"));
            let received = Received::new(Bridge::new(), vertex);
            let mut prepared = received.prepare().expect("it is prepared");
            let told = StreamedOutputs { outputs, strides };
            let want = (!told.outputs.is_empty()).then(|| stream::declaration(&told));
            prepared.streamed = Some(told);
            let made = given(prepared);
            assert_eq!(made.streamed, Ok(want.clone()));
            let after = made.pass_through.as_ref().expect("it uses storage");
            let after: Vec<_> = after.iter().flatten().collect();
            assert!(!after.is_empty());
            for made in after {
                assert_eq!(made.streamed, Ok(want.clone()));
            }
        }
    }
}
