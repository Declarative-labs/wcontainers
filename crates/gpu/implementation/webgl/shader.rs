//! Shaders written as GLSL ES 3.00 by naga, and programs linked once per pair of them.

use crate::platform;
use naga::back::glsl;
use std::rc::Rc;
use wcontainers_gpu::{caps::Features, error::GpuError, shader::ShaderModule, shader::ShaderStage};
use wcontainers_opengl_es::OpenGlEs;
use wcontainers_opengl_es::constants as gles;

/// A (set, binding) pair: where a program reads a resource.
pub(crate) type Slot = (u32, u32);

/// A part of the immediates a program reads as a plain uniform (WebGL 2 has no immediates): its
/// GLSL name, its offset in the immediates and its type.
pub(crate) type Immediate = (String, u32, glsl::GlslUniformType);

/// A compiled shader. Shaders of equal text share one, so their programs share one GL program.
#[derive(Debug)]
pub struct ShaderObj {
    pub id: u64,
    pub raw: u32,
    /// How many handles name it.
    pub handles: std::cell::Cell<u32>,
    pub text: Rc<ShaderText>,
}

impl core::ops::Deref for ShaderObj {
    type Target = ShaderText;

    fn deref(&self) -> &ShaderText {
        &self.text
    }
}

/// A shader's GLSL and what its program must bind.
#[derive(Clone, Debug)]
pub struct ShaderText {
    pub stage: ShaderStage,
    /// Combined samplers by GLSL name.
    pub textures: Vec<Combined>,
    /// Uniform blocks by GLSL name.
    pub blocks: Vec<(String, Slot)>,
    /// The GLSL, for the log of a program that fails to build and for capture programs.
    pub source: String,
    /// A vertex shader's location outputs in location order: GLSL name and bytes.
    pub outputs: Vec<(String, u32)>,
    /// The colour targets a fragment shader has an output for, a bit a slot.
    pub targets: u8,
    /// The locations a vertex shader reads its attributes from, a bit each.
    pub attributes: u32,
    pub immediates: Vec<Immediate>,
}

impl ShaderText {
    /// What makes it another shader: its GLSL, and what that does not say, the sampler each texture is read through and where each
    /// immediate lies. The rest follows from the GLSL.
    fn identity(&self) -> (&str, &[Combined], &[Immediate]) {
        (&self.source, &self.textures, &self.immediates)
    }
}

impl PartialEq for ShaderText {
    fn eq(&self, other: &ShaderText) -> bool {
        self.identity() == other.identity()
    }
}

impl Eq for ShaderText {}

impl core::hash::Hash for ShaderText {
    fn hash<H: core::hash::Hasher>(&self, state: &mut H) {
        self.identity().hash(state);
    }
}

/// A combined sampler of a shader: its GLSL name, the texture's slot and its sampler's, and
/// whether gathers read it, so its unit takes the sampler's twin whose minimum level of detail is
/// 0 (see [`gathers_at_level_zero`]).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Combined {
    pub name: String,
    pub texture: Slot,
    pub sampler: Option<Slot>,
    pub level_zero: bool,
}

/// A vertex shader and an optional fragment shader.
pub(crate) type Pair = (Rc<ShaderObj>, Option<Rc<ShaderObj>>);

/// What a program's variant is found by: the attributes it converts, a bit a location.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ConvertedKey {
    pub converted: u32,
}

/// A program and how its resources reach GL. Linking runs from creation; what the link decides is
/// read at the first draw, so links overlap other work.
#[derive(Debug)]
pub struct ProgramObj {
    pub id: u64,
    pub raw: u32,
    /// The shaders it links, until the link is read.
    pub shaders: std::cell::RefCell<Option<Pair>>,
    /// The shaders it was made from, whose sources capture programs compile again.
    pub stages: Pair,
    /// Its capture programs, made at the first capture of each kind (see [`Capture::slot`]).
    pub captures: [std::cell::OnceCell<Rc<ProgramObj>>; 4],
    pub linked: std::cell::OnceCell<Linked>,
    /// How many handles name it.
    pub handles: std::cell::Cell<u32>,
    /// How it captures, for a capture program.
    pub capture: Option<Capture>,
    /// Its variants for vertex layouts GL ES cannot read as stored, by [`GlLayout::converted`],
    /// made at the first draw with each.
    ///
    /// [`GlLayout::converted`]: crate::state::GlLayout::converted
    pub variants: std::cell::RefCell<Vec<(ConvertedKey, Rc<ProgramObj>)>>,
}

/// What a finished link decided.
#[derive(Debug)]
pub struct Linked {
    /// Texture unit n samples the texture in slot `.0` through the sampler in slot `.1`, or its
    /// twin whose minimum level of detail is 0 where `.2` is set.
    pub units: Vec<(Slot, Option<Slot>, bool)>,
    /// Unit n's hidden size uniform (see [`sizes_from_uniforms`]), with the value the back end last
    /// set it to (None before the first).
    pub sizes: Vec<Option<(i32, std::cell::Cell<Option<[i32; 3]>>)>>,
    /// Uniform block binding point n reads the uniform buffer in this slot.
    pub blocks: Vec<Slot>,
    /// naga's `naga_vs_first_instance` (added to `gl_InstanceID`) and `naga_vs_base_vertex` (added to
    /// `gl_VertexID`), each with the value it holds.
    pub first_instance: Option<(i32, std::cell::Cell<u32>)>,
    pub base_vertex: Option<(i32, std::cell::Cell<u32>)>,
    /// Each part of the immediates the program reads: its uniform, offset and type.
    pub immediates: Vec<(i32, u32, glsl::GlslUniformType)>,
    /// The immediates its uniforms hold.
    pub held: std::cell::RefCell<Vec<u8>>,
}

/// What the context's GLSL ES 3.00 takes beyond the core language, and how the picture is turned.
#[derive(Clone, Copy, Debug, Default)]
pub struct GlslSettings {
    /// Under GL's lower-left origin (no EXT_clip_control, or a rasterizer that keeps the bottom-left
    /// rule with the upper-left one) the last vertex stage negates y as its last step, so row 0 is the
    /// top of the picture on both origin routes.
    pub flip_y: bool,
    /// NV_shader_noperspective_interpolation's `noperspective`, which linear values take where the
    /// context has it; elsewhere they are carried times w (`linear_by_w`).
    pub noperspective: bool,
}

/// The directive of NV_shader_noperspective_interpolation.
pub(crate) const NOPERSPECTIVE_EXTENSION: &str = "GL_NV_shader_noperspective_interpolation";

/// The directive of OES_shader_multisample_interpolation, which gives the `sample` qualifier.
pub(crate) const SAMPLE_QUALIFIER_EXTENSION: &str = "GL_OES_shader_multisample_interpolation";

/// The gathers' own combined samplers, whose units take a sampler's level-zero twin, each with the name
/// whose slots it binds (see [`gathers_at_level_zero`]).
pub(crate) type LevelZero = Vec<(String, String)>;

/// Writes `module` as GLSL ES 3.00.
pub(crate) fn write_glsl(
    module: &ShaderModule,
    settings: GlslSettings,
) -> Result<(String, glsl::ReflectionInfo, LevelZero), String> {
    let stage = match module.stage {
        ShaderStage::Vertex => naga::ShaderStage::Vertex,
        ShaderStage::Fragment => naga::ShaderStage::Fragment,
        ShaderStage::Compute => return Err("compute shaders are absent on WebGL 2".into()),
    };
    let options = glsl::Options {
        version: glsl::Version::Embedded {
            version: 300,
            is_webgl: true,
        },
        // GLES leaves the size of points a vertex program does not write undefined.
        writer_flags: glsl::WriterFlags::FORCE_POINT_SIZE,
        binding_map: Default::default(),
        zero_initialize_workgroup_memory: false,
    };
    let pipeline = glsl::PipelineOptions {
        shader_stage: stage,
        entry_point: module.entry_point.clone(),
        multiview: None,
    };
    let qualified = qualified_values(module);
    let plain;
    let written = if qualified.is_empty() {
        &module.module
    } else {
        plain = qualifiers_removed(module)?;
        &plain
    };
    let mut out = String::new();
    let mut writer = glsl::Writer::new(
        &mut out,
        written,
        &module.info,
        &options,
        &pipeline,
        naga::proc::BoundsCheckPolicies::default(),
    )
    .map_err(|e| e.to_string())?;
    let reflection = writer.write().map_err(|e| e.to_string())?;
    if settings.flip_y {
        // naga writes each `gl_Position = ...;` on a line of its own, just before the entry returns;
        // only a vertex program writes one.
        let mut flipped = String::with_capacity(out.len() + 64);
        for line in out.lines() {
            flipped.push_str(line);
            flipped.push('\n');
            if line.trim_start().starts_with("gl_Position = ") {
                flipped.push_str("gl_Position.y = -gl_Position.y;\n");
            }
        }
        out = flipped;
    }
    let out = qualifiers_written(out, &qualified, settings.noperspective);
    let carried: Vec<Qualified> = if settings.noperspective {
        Vec::new()
    } else {
        qualified.into_iter().filter(|q| q.linear).collect()
    };
    let out = opaque_float_bits(linear_by_w(out, stage, &carried));
    let out = single_sample_masks(out);
    let (out, level_zero) = gathers_at_level_zero(gathers_by_samples(bit_functions(out)));
    Ok((out, reflection, level_zero))
}

/// How naga's GLSL writer starts the line writing the sample mask.
const SAMPLE_MASK_WRITE: &str = "gl_SampleMask[0] = ";

/// GL ignores the sample mask a program writes into a single-sample target, where Direct3D and
/// WebGPU drop a fragment whose mask clears sample 0: so after the mask is written, a fragment
/// drawn into one sample (`gl_NumSamples`, OES_sample_variables) whose mask clears it is discarded.
fn single_sample_masks(source: String) -> String {
    if !source.contains(SAMPLE_MASK_WRITE) {
        return source;
    }
    let mut out = String::with_capacity(source.len() + SAMPLE_MASK_WRITE.len());
    for line in source.lines() {
        out.push_str(line);
        out.push(LINE_END);
        if let Some(mask) = line
            .trim_start()
            .strip_prefix(SAMPLE_MASK_WRITE)
            .and_then(|m| m.strip_suffix(STATEMENT_END))
        {
            out.push_str(&format!(
                "if (gl_NumSamples == 1 && (({mask}) & 1) == 0) {{ discard; }}\n"
            ));
        }
    }
    out
}

/// What [`gathers_by_samples`] makes of each gather's first argument, before its name.
const GATHER_CALLS: &[&str] = &["_wc_gather(", "_wc_gather_offset("];

/// The name of the second sampler uniform of a texture both gathered and read otherwise, after the
/// first's.
const GATHERED: &str = "_wc_gathered";

/// Gathers sample level 0 of the view by `textureLod`, which GL clamps to the sampler's minimum
/// level of detail, while Direct3D and WebGPU gather from level 0 whatever it is. So the gathers of
/// each combined sampler read a second uniform of their own, sized by its own size uniform, bound with
/// the sampler's twin whose minimum is 0. Where only gathers read the texture, the first uniform is
/// then unused, so it takes no unit. Returns the gathers' names, each with the name whose slots it
/// binds.
fn gathers_at_level_zero(source: String) -> (String, LevelZero) {
    let mut names: Vec<String> = Vec::new();
    for call in GATHER_CALLS {
        for (at, _) in source.match_indices(call) {
            let rest = &source[at + call.len()..];
            let name = &rest[..rest.find(ARGUMENT_GAP).unwrap_or(0)];
            // The calls gathers_by_samples makes size their first argument right after it.
            if rest[name.len()..].starts_with(&format!(", textureSize({name}, 0)"))
                && !names.iter().any(|n| n == name)
            {
                names.push(name.to_string());
            }
        }
    }
    let mut out = source;
    let mut level_zero = Vec::new();
    for name in names {
        let declaration = |l: &str| l.ends_with(&format!(" {name};"));
        let alias = format!("{name}{GATHERED}");
        for call in GATHER_CALLS {
            out = out.replace(
                &format!("{call}{name}, textureSize({name}, 0)"),
                &format!("{call}{alias}, textureSize({alias}, 0)"),
            );
        }
        let mut declared = String::with_capacity(out.len() + alias.len());
        for line in out.lines() {
            declared.push_str(line);
            declared.push(LINE_END);
            if declaration(line) {
                declared.push_str(&line.replacen(&format!(" {name};"), &format!(" {alias};"), 1));
                declared.push(LINE_END);
            }
        }
        out = declared;
        level_zero.push((alias, name));
    }
    (out, level_zero)
}

/// The uniform [`opaque_float_bits`] reads its bits through: never set, so 0 as GL leaves every
/// uniform after a link.
const ZERO: &str = "_wc_zero";

/// Floats made from bits and negative zero literals, each given its bits through an exclusive or
/// with a uniform zero, outside global constants (whose initialisers must be constant). ANGLE folds
/// such constants and writes them as decimal literals into HLSL, where negative zero loses its
/// sign and, in mozangle's build, a vector of them can turn into infinities; values it cannot fold
/// keep their bits. Costs one integer operation per such call.
fn opaque_float_bits(source: String) -> String {
    const FROM_UINT: &str = "uintBitsToFloat(";
    const FROM_INT: &str = "intBitsToFloat(";
    const NEGATIVE_ZERO: &str = "-0.0";
    const OPAQUE_UINT: &str = "_wc_from_bits(";
    const OPAQUE_INT: &str = "_wc_from_int_bits(";
    let ident = |c: char| c.is_ascii_alphanumeric() || c == '_';
    let number = |c: char| c.is_ascii_digit() || matches!(c, '.' | 'e' | 'E');
    let mut out = String::with_capacity(source.len());
    let mut changed = false;
    for line in source.lines() {
        if line.starts_with("const ") {
            out.push_str(line);
            out.push('\n');
            continue;
        }
        let mut rest = line;
        while let Some(c) = rest.chars().next() {
            let free = !out.ends_with(ident);
            let swap = if !free {
                None
            } else if let Some(after) = rest.strip_prefix(FROM_UINT) {
                Some((OPAQUE_UINT.to_string(), after))
            } else if let Some(after) = rest.strip_prefix(FROM_INT) {
                Some((OPAQUE_INT.to_string(), after))
            } else if let Some(after) = rest.strip_prefix(NEGATIVE_ZERO)
                && !after.starts_with(number)
                && !out.ends_with(number)
            {
                Some((format!("{OPAQUE_UINT}{:#x}u)", (-0f32).to_bits()), after))
            } else {
                None
            };
            match swap {
                Some((with, after)) => {
                    out.push_str(&with);
                    rest = after;
                    changed = true;
                }
                None => {
                    out.push(c);
                    rest = &rest[c.len_utf8()..];
                }
            }
        }
        out.push('\n');
    }
    if !changed {
        return source;
    }
    let mut helpers = format!("uniform highp uint {ZERO};\n");
    for (float, uint, int) in [
        ("float", "uint", "int"),
        ("vec2", "uvec2", "ivec2"),
        ("vec3", "uvec3", "ivec3"),
        ("vec4", "uvec4", "ivec4"),
    ] {
        helpers.push_str(&format!(
            "{float} {OPAQUE_UINT}{uint} v) {{ return {FROM_UINT}v | {ZERO}); }}\n\
             {float} {OPAQUE_INT}{int} v) {{ return {FROM_INT}v | int({ZERO})); }}\n"
        ));
    }
    after_header(&out, &helpers)
}

/// The name naga's GLSL writer gives a value from the vertex to the fragment stage, before its
/// location.
const VARYING: &str = "_vs2fs_location";

/// The line naga's GLSL writer opens the entry point with.
const MAIN: &str = "void main() {";

/// How naga's GLSL writer ends each return from the entry point, on a line of its own.
const RETURN: &str = "return;";

/// The varying carrying a linear value at `location` perspective-correct (see [`linear_by_w`]).
const CARRIED: &str = "_wc_linear";

/// The varying carrying the vertex's w, before the qualifier it is sampled with, for linear values
/// sampled at the centroid or per sample.
const CARRIED_W: &str = "_wc_linear_w_";

/// GLSL's qualifiers of values between the stages.
const NOPERSPECTIVE: &str = "noperspective";
const IN: &str = "in";
const OUT: &str = "out";

/// GLSL's auxiliary qualifier of each place a value is sampled other than the centre.
const AUXILIARY: [(naga::Sampling, &str); 2] = [
    (naga::Sampling::Centroid, "centroid"),
    (naga::Sampling::Sample, "sample"),
];

/// What separates the words of a declaration naga writes.
const WORD_GAP: &str = " ";

/// What ends each line of GLSL.
const LINE_END: char = '\n';

/// What ends a GLSL statement.
const STATEMENT_END: char = ';';

/// What separates the arguments of a call.
const ARGUMENT_GAP: char = ',';

/// Why a module's entry point cannot be rewritten: it is not there.
const NO_ENTRY_POINT: &str = "no such entry point";

/// Why a module's linear or per-sample values cannot be made plain: their struct exists plainly
/// too, and naga's arena keeps one of each type.
const PLAIN_STRUCT_EXISTS: &str = "its struct of linear or per-sample values exists plainly too";

/// How a value goes between the stages. naga cannot qualify one in GLSL ES 3.00 as the module does where it is linear
/// (GLSL ES 3.00 has no `noperspective`), or sampled per sample (`sample` is GLSL ES 3.20's).
#[derive(Clone, Copy, Debug, PartialEq)]
struct Qualified {
    location: u32,
    linear: bool,
    sampling: Option<naga::Sampling>,
}

impl Qualified {
    /// The auxiliary qualifier it is sampled with.
    fn auxiliary(self) -> Option<&'static str> {
        AUXILIARY
            .iter()
            .find(|(s, _)| Some(*s) == self.sampling)
            .map(|(_, q)| *q)
    }

    fn per_sample(self) -> bool {
        self.sampling == Some(naga::Sampling::Sample)
    }
}

/// The values the stage writes (vertex) or reads (fragment), each with what naga cannot qualify of it.
fn qualified_values(module: &ShaderModule) -> Vec<Qualified> {
    let bindings: Vec<naga::Binding> = match module.stage {
        ShaderStage::Vertex => module.outputs().map(|(b, _)| b).collect(),
        _ => module.inputs().map(|(b, _)| b).collect(),
    };
    bindings
        .into_iter()
        .filter_map(|b| match b {
            naga::Binding::Location {
                location,
                interpolation,
                sampling,
                ..
            } => Some(Qualified {
                location,
                linear: interpolation == Some(naga::Interpolation::Linear),
                sampling,
            }),
            _ => None,
        })
        .collect()
}

/// `module` with its entry point's linear values made perspective-correct and its values sampled
/// per sample sampled at the centre, so naga writes them; [`qualifiers_written`] and
/// [`linear_by_w`] then qualify them in GLSL.
fn qualifiers_removed(module: &ShaderModule) -> Result<naga::Module, String> {
    let plain = |b: &mut Option<naga::Binding>| {
        if let Some(naga::Binding::Location {
            interpolation,
            sampling,
            ..
        }) = b
        {
            if *interpolation == Some(naga::Interpolation::Linear) {
                *interpolation = Some(naga::Interpolation::Perspective);
            }
            if *sampling == Some(naga::Sampling::Sample) {
                *sampling = Some(naga::Sampling::Center);
            }
        }
    };
    let mut out = module.module.clone();
    let Some(entry) = module.entry().map(|i| &mut out.entry_points[i]) else {
        return Err(NO_ENTRY_POINT.into());
    };
    let mut structs = Vec::new();
    let mut values: Vec<(&mut Option<naga::Binding>, naga::Handle<naga::Type>)> = entry
        .function
        .arguments
        .iter_mut()
        .map(|a| (&mut a.binding, a.ty))
        .collect();
    values.extend(
        entry
            .function
            .result
            .as_mut()
            .map(|r| (&mut r.binding, r.ty)),
    );
    for (binding, ty) in values {
        match binding {
            Some(_) => plain(binding),
            None => structs.push(ty),
        }
    }
    for ty in structs {
        let mut t = out.types[ty].clone();
        if let naga::TypeInner::Struct { members, .. } = &mut t.inner {
            for m in members {
                plain(&mut m.binding);
            }
        }
        if t != out.types[ty] {
            if out.types.get(&t).is_some() {
                return Err(PLAIN_STRUCT_EXISTS.into());
            }
            out.types.replace(ty, t);
        }
    }
    Ok(out)
}

/// The declarations of `qualified` values given back what [`qualifiers_removed`] took: `sample`
/// under OES_shader_multisample_interpolation, and with `noperspective` (where the context has
/// NV_shader_noperspective_interpolation) `noperspective` in place of `smooth`.
fn qualifiers_written(source: String, qualified: &[Qualified], noperspective: bool) -> String {
    let per_sample = qualified.iter().any(|q| q.per_sample());
    let linear = noperspective && qualified.iter().any(|q| q.linear);
    if !per_sample && !linear {
        return source;
    }
    let mut out = String::with_capacity(source.len() * 2);
    for (i, line) in source.lines().enumerate() {
        let declared = qualified
            .iter()
            .find(|q| line.ends_with(&format!(" {VARYING}{};", q.location)));
        match declared {
            Some(q) => {
                let mut words: Vec<&str> = line.split(WORD_GAP).collect();
                if let Some(at) = words.iter().position(|w| *w == IN || *w == OUT) {
                    if q.per_sample() {
                        words.extend(q.auxiliary());
                        words[at..].rotate_right(1);
                    }
                    // How it is interpolated is its declaration's first word.
                    if q.linear && noperspective {
                        words[0] = NOPERSPECTIVE;
                    }
                }
                out.push_str(&words.join(WORD_GAP));
            }
            None => out.push_str(line),
        }
        out.push(LINE_END);
        // The directives come right after the version.
        if i == 0 {
            for (wanted, extension) in [
                (per_sample, SAMPLE_QUALIFIER_EXTENSION),
                (linear, NOPERSPECTIVE_EXTENSION),
            ] {
                if wanted {
                    out.push_str(&format!("#extension {extension} : require\n"));
                }
            }
        }
    }
    out
}

/// Carries the linear values `linear` through GLSL ES 3.00 without `noperspective`: the vertex
/// stage writes each one times its w into a perspective-correct varying of its own (keeping the
/// value itself for transform feedback), and the fragment stage divides by the w interpolated at
/// the same place: `gl_FragCoord.w` (1 / w) at the centre, the vertex's w carried beside it at the
/// centroid or per sample. A perspective-correct a·w over w is Σbᵢaᵢ, the value interpolated in
/// window space, exactly; the same holds where clipping made the vertex.
fn linear_by_w(source: String, stage: naga::ShaderStage, linear: &[Qualified]) -> String {
    if linear.is_empty() {
        return source;
    }
    let vertex = stage == naga::ShaderStage::Vertex;
    let mut auxiliaries: Vec<&str> = linear.iter().filter_map(|q| q.auxiliary()).collect();
    auxiliaries.sort();
    auxiliaries.dedup();
    let names: Vec<(String, String, Option<&str>)> = linear
        .iter()
        .map(|q| {
            (
                format!("{VARYING}{}", q.location),
                format!("{CARRIED}{}", q.location),
                q.auxiliary(),
            )
        })
        .collect();
    let direction = if vertex { OUT } else { IN };
    let mut out = String::with_capacity(source.len() * 2);
    let mut in_main = false;
    let mut declared_w = false;
    for line in source.lines() {
        if !in_main {
            in_main = line == MAIN;
            out.push_str(line);
            out.push('\n');
            // Each declaration of a linear value is followed by its carrier's.
            if let Some((name, carried, _)) = names
                .iter()
                .find(|(n, _, _)| line.ends_with(&format!(" {n};")))
            {
                let carrier = line.replacen(name.as_str(), carried, 1);
                if vertex {
                    out.push_str(&carrier);
                    out.push('\n');
                } else {
                    // The fragment stage reads only the carrier.
                    out.truncate(out.len() - line.len() - 1);
                    out.push_str(&carrier);
                    out.push('\n');
                }
                if !declared_w {
                    for a in &auxiliaries {
                        out.push_str(&format!("{a} {direction} float {CARRIED_W}{a};\n"));
                    }
                    declared_w = true;
                }
            }
            continue;
        }
        if vertex {
            if line.trim_start() == RETURN {
                let indent = &line[..line.len() - RETURN.len()];
                for (name, carried, _) in &names {
                    out.push_str(&format!("{indent}{carried} = {name} * gl_Position.w;\n"));
                }
                for a in &auxiliaries {
                    out.push_str(&format!("{indent}{CARRIED_W}{a} = gl_Position.w;\n"));
                }
            }
            out.push_str(line);
        } else {
            let ident = |c: char| c.is_ascii_alphanumeric() || c == '_';
            let mut rest = line;
            'scan: while !rest.is_empty() {
                for (name, carried, auxiliary) in &names {
                    if let Some(after) = rest.strip_prefix(name.as_str())
                        && !after.starts_with(ident)
                        && !out.ends_with(ident)
                    {
                        out.push_str(&match auxiliary {
                            Some(a) => format!("({carried} / {CARRIED_W}{a})"),
                            None => format!("({carried} * gl_FragCoord.w)"),
                        });
                        rest = after;
                        continue 'scan;
                    }
                }
                let next = rest.chars().next().map_or(0, char::len_utf8);
                out.push_str(&rest[..next]);
                rest = &rest[next..];
            }
        }
        out.push('\n');
    }
    out
}

/// GLSL ES 3.10's bit functions as naga writes them, defined for GLSL ES 3.00, which lacks them
/// (and so leaves their names free): for `int` and `uint` and their vectors, with offsets and
/// counts already cut to the width. Added after the header where the source calls any of them.
fn bit_functions(source: String) -> String {
    const NAMES: [&str; 6] = [
        "bitfieldExtract(",
        "bitfieldInsert(",
        "bitCount(",
        "bitfieldReverse(",
        "findLSB(",
        "findMSB(",
    ];
    if !NAMES.iter().any(|n| source.contains(n)) {
        return source;
    }
    // `_wc_ones(n)` is the low n bits for n from 1 to 32; its callers answer a count of 0 themselves.
    let mut f = String::from(
        "highp uint _wc_ones(int n) { return 0xffffffffu >> uint(32 - n); }
         highp uint bitfieldExtract(highp uint v, int o, int n) { return n == 0 ? 0u : (v >> uint(o)) & _wc_ones(n); }
         highp int bitfieldExtract(highp int v, int o, int n) { return n == 0 ? 0 : (v << (32 - o - n)) >> (32 - n); }
         highp uint bitfieldInsert(highp uint b, highp uint i, int o, int n) { highp uint m = n == 0 ? 0u : _wc_ones(n) << uint(o); return (b & ~m) | ((i << uint(o)) & m); }
         highp int bitfieldInsert(highp int b, highp int i, int o, int n) { return int(bitfieldInsert(uint(b), uint(i), o, n)); }
         highp int bitCount(highp uint v) { v = v - ((v >> 1u) & 0x55555555u); v = (v & 0x33333333u) + ((v >> 2u) & 0x33333333u); return int((((v + (v >> 4u)) & 0x0f0f0f0fu) * 0x01010101u) >> 24u); }
         highp int bitCount(highp int v) { return bitCount(uint(v)); }
         highp uint bitfieldReverse(highp uint v) { v = ((v >> 1u) & 0x55555555u) | ((v & 0x55555555u) << 1u); v = ((v >> 2u) & 0x33333333u) | ((v & 0x33333333u) << 2u); v = ((v >> 4u) & 0x0f0f0f0fu) | ((v & 0x0f0f0f0fu) << 4u); v = ((v >> 8u) & 0x00ff00ffu) | ((v & 0x00ff00ffu) << 8u); return (v >> 16u) | (v << 16u); }
         highp int bitfieldReverse(highp int v) { return int(bitfieldReverse(uint(v))); }
         highp int findLSB(highp uint v) { return v == 0u ? -1 : bitCount((v & (0u - v)) - 1u); }
         highp int findLSB(highp int v) { return findLSB(uint(v)); }
         highp int findMSB(highp uint v) { v |= v >> 1u; v |= v >> 2u; v |= v >> 4u; v |= v >> 8u; v |= v >> 16u; return bitCount(v) - 1; }
         highp int findMSB(highp int v) { return findMSB(uint(v < 0 ? ~v : v)); }
",
    );
    // Vectors, component by component.
    for n in 2..=4 {
        let c = ["x", "y", "z", "w"][..n].to_vec();
        let each = |call: &dyn Fn(&str) -> String| {
            c.iter().map(|c| call(c)).collect::<Vec<_>>().join(", ")
        };
        for v in ["ivec", "uvec"] {
            let t = format!("{v}{n}");
            f.push_str(&format!(
                "highp {t} bitfieldExtract(highp {t} v, int o, int n) {{ return {t}({}); }}
",
                each(&|c| format!("bitfieldExtract(v.{c}, o, n)"))
            ));
            f.push_str(&format!(
                "highp {t} bitfieldInsert(highp {t} b, highp {t} i, int o, int n) {{ return {t}({}); }}
",
                each(&|c| format!("bitfieldInsert(b.{c}, i.{c}, o, n)"))
            ));
            f.push_str(&format!(
                "highp {t} bitfieldReverse(highp {t} v) {{ return {t}({}); }}
",
                each(&|c| format!("bitfieldReverse(v.{c})"))
            ));
            for name in ["bitCount", "findLSB", "findMSB"] {
                f.push_str(&format!(
                    "highp ivec{n} {name}(highp {t} v) {{ return ivec{n}({}); }}
",
                    each(&|c| format!("{name}(v.{c})"))
                ));
            }
        }
    }
    after_header(&source, &f)
}

/// `source` with `text` added after the version, extensions and default precisions, which come
/// first.
fn after_header(source: &str, text: &str) -> String {
    let mut out = String::with_capacity(source.len() + text.len());
    let mut added = false;
    for line in source.lines() {
        let header = line.starts_with('#') || line.starts_with("precision ") || line.is_empty();
        if !added && !header {
            out.push_str(text);
            added = true;
        }
        out.push_str(line);
        out.push('\n');
    }
    out
}

/// GLSL ES 3.10's `textureGather` and `textureGatherOffset`, which GLSL ES 3.00 lacks, as four
/// samples at the centres of the texels of the gather's footprint, in its order, at level 0: each
/// call is rewritten to a helper also given `textureSize(texture, 0)`, which the back end answers
/// from the bound view. At a texel's centre a sample through the bound sampler is that texel's
/// value (or comparison) whatever its filter, and its address mode places footprints past an edge
/// as gathers do; cube footprints are sampled by direction, so they cross faces as seamless
/// sampling does.
fn gathers_by_samples(source: String) -> String {
    const GATHER: &str = "textureGather";
    if !source.contains(GATHER) {
        return source;
    }
    let mut out = String::with_capacity(source.len() + 64);
    let mut rest = &source[..];
    while let Some(at) = rest.find(GATHER) {
        out.push_str(&rest[..at]);
        let after = &rest[at + GATHER.len()..];
        let (helper, args) = if let Some(a) = after.strip_prefix("Offset(") {
            ("_wc_gather_offset", a)
        } else if let Some(a) = after.strip_prefix('(') {
            ("_wc_gather", a)
        } else {
            out.push_str(GATHER);
            rest = after;
            continue;
        };
        // The first argument, up to its comma outside brackets.
        let mut depth = 0i32;
        let end = args
            .find(|c| {
                match c {
                    '(' | '[' => depth += 1,
                    ')' | ']' => depth -= 1,
                    _ => {}
                }
                c == ',' && depth == 0
            })
            .unwrap_or(0);
        let name = args[..end].trim();
        out.push_str(&format!("{helper}({name}, textureSize({name}, 0)"));
        rest = &args[end..];
    }
    out.push_str(rest);
    let mut f = String::new();
    for g in ["", "i", "u"] {
        f.push_str(&format!(
            "highp {g}vec4 _wc_gather_offset(highp {g}sampler2D s, ivec2 n, highp vec2 p, ivec2 o, int c) {{\n\
             highp vec2 size = vec2(n); highp vec2 b = floor(p * size - 0.5) + vec2(o);\n\
             highp vec2 l = (b + 0.5) / size; highp vec2 h = (b + 1.5) / size;\n\
             return {g}vec4(textureLod(s, vec2(l.x, h.y), 0.0)[c], textureLod(s, h, 0.0)[c], \
             textureLod(s, vec2(h.x, l.y), 0.0)[c], textureLod(s, l, 0.0)[c]); }}\n\
             highp {g}vec4 _wc_gather(highp {g}sampler2D s, ivec2 n, highp vec2 p, int c) {{ \
             return _wc_gather_offset(s, n, p, ivec2(0), c); }}\n\
             highp {g}vec4 _wc_gather_offset(highp {g}sampler2DArray s, ivec3 n, highp vec3 p, ivec2 o, int c) {{\n\
             highp vec2 size = vec2(n.xy); highp vec2 b = floor(p.xy * size - 0.5) + vec2(o);\n\
             highp vec2 l = (b + 0.5) / size; highp vec2 h = (b + 1.5) / size;\n\
             return {g}vec4(textureLod(s, vec3(l.x, h.y, p.z), 0.0)[c], textureLod(s, vec3(h, p.z), 0.0)[c], \
             textureLod(s, vec3(h.x, l.y, p.z), 0.0)[c], textureLod(s, vec3(l, p.z), 0.0)[c]); }}\n\
             highp {g}vec4 _wc_gather(highp {g}sampler2DArray s, ivec3 n, highp vec3 p, int c) {{ \
             return _wc_gather_offset(s, n, p, ivec2(0), c); }}\n\
             highp {g}vec4 _wc_gather(highp {g}samplerCube s, ivec2 n, highp vec3 d, int c) {{\n\
             highp vec3 m; highp vec3 u; highp vec3 v; _wc_face(d, m, u, v);\n\
             highp vec2 size = vec2(n); highp vec2 b = floor(_wc_face_st(d, m, u, v) * size - 0.5);\n\
             highp vec2 l = (b + 0.5) / size * 2.0 - 1.0; highp vec2 h = (b + 1.5) / size * 2.0 - 1.0;\n\
             return {g}vec4(textureLod(s, m + l.x * u + h.y * v, 0.0)[c], textureLod(s, m + h.x * u + h.y * v, 0.0)[c], \
             textureLod(s, m + h.x * u + l.y * v, 0.0)[c], textureLod(s, m + l.x * u + l.y * v, 0.0)[c]); }}\n"
        ));
    }
    // A cube direction's face. A tie of two components takes z's face before y's and y's before x's, as
    // llvmpipe and SwiftShader sample (MEASURED by checks::cube_gathers_at_ties_take_the_sampled_faces_footprint);
    // x's and z's tied footprints hold the same texels in the same order, so that tie is free. A tie of all
    // three takes z's face, which no device's samples need to match (SwiftShader samples +x's at (1, 1, 1)).
    let face = "void _wc_face(highp vec3 d, out highp vec3 m, out highp vec3 u, out highp vec3 v) {\n\
        highp vec3 a = abs(d);\n\
        if (a.z >= max(a.x, a.y)) { m = vec3(0.0, 0.0, sign(d.z)); u = vec3(sign(d.z), 0.0, 0.0); v = vec3(0.0, -1.0, 0.0); }\n\
        else if (a.y >= a.x) { m = vec3(0.0, sign(d.y), 0.0); u = vec3(1.0, 0.0, 0.0); v = vec3(0.0, 0.0, sign(d.y)); }\n\
        else { m = vec3(sign(d.x), 0.0, 0.0); u = vec3(0.0, 0.0, -sign(d.x)); v = vec3(0.0, -1.0, 0.0); } }\n\
        highp vec2 _wc_face_st(highp vec3 d, highp vec3 m, highp vec3 u, highp vec3 v) {\n\
        return (vec2(dot(d, u), dot(d, v)) / dot(d, m) + 1.0) * 0.5; }\n";
    // Comparisons; GLSL ES 3.00 has `textureLod` only for 2D shadow samplers.
    let shadow = "highp vec4 _wc_gather_offset(highp sampler2DShadow s, ivec2 n, highp vec2 p, highp float r, ivec2 o) {\n\
        highp vec2 size = vec2(n); highp vec2 b = floor(p * size - 0.5) + vec2(o);\n\
        highp vec2 l = (b + 0.5) / size; highp vec2 h = (b + 1.5) / size;\n\
        return vec4(textureLod(s, vec3(l.x, h.y, r), 0.0), textureLod(s, vec3(h, r), 0.0), \
        textureLod(s, vec3(h.x, l.y, r), 0.0), textureLod(s, vec3(l, r), 0.0)); }\n\
        highp vec4 _wc_gather(highp sampler2DShadow s, ivec2 n, highp vec2 p, highp float r) { \
        return _wc_gather_offset(s, n, p, r, ivec2(0)); }\n\
        highp vec4 _wc_gather_offset(highp sampler2DArrayShadow s, ivec3 n, highp vec3 p, highp float r, ivec2 o) {\n\
        highp vec2 size = vec2(n.xy); highp vec2 b = floor(p.xy * size - 0.5) + vec2(o);\n\
        highp vec2 l = (b + 0.5) / size; highp vec2 h = (b + 1.5) / size; highp vec2 z = vec2(0.0);\n\
        return vec4(textureGrad(s, vec4(l.x, h.y, p.z, r), z, z), textureGrad(s, vec4(h, p.z, r), z, z), \
        textureGrad(s, vec4(h.x, l.y, p.z, r), z, z), textureGrad(s, vec4(l, p.z, r), z, z)); }\n\
        highp vec4 _wc_gather(highp sampler2DArrayShadow s, ivec3 n, highp vec3 p, highp float r) { \
        return _wc_gather_offset(s, n, p, r, ivec2(0)); }\n\
        highp vec4 _wc_gather(highp samplerCubeShadow s, ivec2 n, highp vec3 d, highp float r) {\n\
        highp vec3 m; highp vec3 u; highp vec3 v; _wc_face(d, m, u, v); highp vec3 z = vec3(0.0);\n\
        highp vec2 size = vec2(n); highp vec2 b = floor(_wc_face_st(d, m, u, v) * size - 0.5);\n\
        highp vec2 l = (b + 0.5) / size * 2.0 - 1.0; highp vec2 h = (b + 1.5) / size * 2.0 - 1.0;\n\
        return vec4(textureGrad(s, vec4(m + l.x * u + h.y * v, r), z, z), textureGrad(s, vec4(m + h.x * u + h.y * v, r), z, z), \
        textureGrad(s, vec4(m + h.x * u + l.y * v, r), z, z), textureGrad(s, vec4(m + l.x * u + l.y * v, r), z, z)); }\n";
    after_header(&out, &format!("{face}{f}{shadow}"))
}

/// A module rewritten by [`split_samplers`], and each copy's slot with the slot it stands for.
type Split = (ShaderModule, Vec<(Slot, Slot)>);

/// The first binding number past every binding `m` declares, in any group, where the back end's own
/// copies of variables are bound, so a copy's slot is no variable's of the module. Err where a variable
/// is bound at the last number.
fn first_free_binding(m: &naga::Module) -> Result<u32, &'static str> {
    m.global_variables
        .iter()
        .filter_map(|(_, v)| v.binding.as_ref().map(|b| b.binding))
        .fold(0, u32::max)
        .checked_add(1)
        .ok_or("webgl: a variable bound at the last binding number, past which no copy fits")
}

/// GLSL combines each texture with one sampler, and naga's writer refuses a texture sampled through
/// two. Where a program does that, each sample of a texture through a further sampler becomes a call
/// of a function of its own that samples a copy of the texture's global variable, at a binding of its
/// own, so one expression of a texture may be sampled through any number of samplers; the copies and
/// the slots they stand for are returned with the rewritten module (None where no texture has two
/// samplers).
fn split_samplers(module: &ShaderModule) -> Result<Option<Split>, &'static str> {
    use naga::{Expression, GlobalVariable, Handle};
    use std::collections::{BTreeMap, BTreeSet};
    type Var = Handle<GlobalVariable>;
    let m = &module.module;
    // The sampler each texture keeps: its first by handle.
    let pairs: BTreeSet<(Var, Var)> = (0..m.entry_points.len())
        .flat_map(|i| &module.info.get_entry_point(i).sampling_set)
        .map(|s| (s.image, s.sampler))
        .collect();
    let kept: BTreeMap<Var, Var> = pairs.into_iter().rev().collect();
    // Functions by handle, then entry points by index: each sample through a sampler its texture
    // does not keep.
    let functions = m.functions.iter().map(|(h, f)| (Ok(h), f));
    let entries = m.entry_points.iter().enumerate();
    let mut moves = Vec::new();
    for (index, f) in functions.chain(entries.map(|(i, e)| (Err(i), &e.function))) {
        for (h, e) in f.expressions.iter() {
            let Expression::ImageSample { image, sampler, .. } = *e else {
                continue;
            };
            if let (Expression::GlobalVariable(t), Expression::GlobalVariable(s)) =
                (&f.expressions[image], &f.expressions[sampler])
                && kept.get(t) != Some(s)
            {
                moves.push((index, h, *t, *s));
            }
        }
    }
    if moves.is_empty() {
        return Ok(None);
    }
    let mut out = m.clone();
    let mut copies: BTreeMap<(Var, Var), Var> = BTreeMap::new();
    let mut own = Vec::new();
    let mut sites = Vec::new();
    for (index, h, t, s) in moves {
        let copy = match copies.get(&(t, s)) {
            Some(c) => *c,
            None => {
                let original = &out.global_variables[t];
                let Some(binding) = original.binding else {
                    return Err("webgl: a sampled texture without a binding");
                };
                let at = naga::ResourceBinding {
                    group: binding.group,
                    binding: first_free_binding(m)?
                        .checked_add(own.len() as u32)
                        .ok_or("webgl: no binding number left for a copy")?,
                };
                own.push(((at.group, at.binding), (binding.group, binding.binding)));
                let var = GlobalVariable {
                    binding: Some(at),
                    ..original.clone()
                };
                let c = out.global_variables.append(var, Default::default());
                copies.insert((t, s), c);
                c
            }
        };
        sites.push((index, h, copy));
    }
    let (out, info) = read_through_copies(module, out, &sites, false)?;
    Ok(Some((
        ShaderModule {
            module: out,
            info,
            entry_point: module.entry_point.clone(),
            stage: module.stage,
            key: module.key,
        },
        own,
    )))
}

/// GLSL declares a depth texture as a shadow sampler, which only compares: naga's writer refuses a
/// load from one and samples it only with a reference. Where a program also reads a depth texture
/// plainly (sampled without a reference, loaded or gathered), each such read becomes a call to a
/// function of its own that reads a copy of the texture's variable declared as a float texture, at a
/// binding of its own (a depth texture sampled with comparison off gives its depth in red). The copies
/// and the slots they stand for are returned with the rewritten module (None where nothing reads a
/// depth texture plainly).
fn plain_depth_reads(module: &ShaderModule) -> Result<Option<Split>, &'static str> {
    use naga::{Expression, GlobalVariable, Handle, ImageClass, Span, Type, TypeInner};
    use std::collections::BTreeMap;
    let m = &module.module;
    // The plain reads: the function (by handle, or entry point by index) and the expression.
    let functions = m.functions.iter().map(|(h, f)| (Ok(h), f));
    let entries = m.entry_points.iter().enumerate();
    let mut sites = Vec::new();
    for (index, f) in functions.chain(entries.map(|(i, e)| (Err(i), &e.function))) {
        for (h, e) in f.expressions.iter() {
            let image = match *e {
                Expression::ImageSample {
                    image,
                    depth_ref: None,
                    ..
                }
                | Expression::ImageLoad { image, .. } => image,
                _ => continue,
            };
            let info = match index {
                Ok(f) => &module.info[f],
                Err(i) => module.info.get_entry_point(i),
            };
            let TypeInner::Image {
                class: ImageClass::Depth { .. },
                ..
            } = *info[image].ty.inner_with(&m.types)
            else {
                continue;
            };
            match f.expressions[image] {
                Expression::GlobalVariable(var) => sites.push((index, h, var)),
                _ => {
                    return Err("webgl: a depth texture read plainly through a function \
                                argument (not built)");
                }
            }
        }
    }
    if sites.is_empty() {
        return Ok(None);
    }
    let mut out = m.clone();
    let mut copies: BTreeMap<Handle<GlobalVariable>, Handle<GlobalVariable>> = BTreeMap::new();
    let mut own = Vec::new();
    for &(_, _, var) in &sites {
        if copies.contains_key(&var) {
            continue;
        }
        let original = &m.global_variables[var];
        let (
            Some(binding),
            TypeInner::Image {
                dim,
                arrayed,
                class,
            },
        ) = (original.binding, &m.types[original.ty].inner)
        else {
            return Err("webgl: a depth texture without a binding");
        };
        let ImageClass::Depth { multi } = *class else {
            unreachable!("a depth texture's class")
        };
        let inner = TypeInner::Image {
            dim: *dim,
            arrayed: *arrayed,
            class: ImageClass::Sampled {
                kind: naga::ScalarKind::Float,
                multi,
            },
        };
        let ty = out
            .types
            .insert(Type { name: None, inner }, Span::UNDEFINED);
        let at = naga::ResourceBinding {
            group: binding.group,
            binding: first_free_binding(m)?
                .checked_add(own.len() as u32)
                .ok_or("webgl: no binding number left for a copy")?,
        };
        own.push(((at.group, at.binding), (binding.group, binding.binding)));
        let copy = GlobalVariable {
            binding: Some(at),
            ty,
            ..original.clone()
        };
        copies.insert(var, out.global_variables.append(copy, Span::UNDEFINED));
    }
    let sites: Vec<CopyRead> = sites
        .iter()
        .map(|&(index, h, var)| (index, h, copies[&var]))
        .collect();
    let (out, info) = read_through_copies(module, out, &sites, true)?;
    Ok(Some((
        ShaderModule {
            module: out,
            info,
            entry_point: module.entry_point.clone(),
            stage: module.stage,
            key: module.key,
        },
        own,
    )))
}

/// A read of a texture through a copy of its variable: the function holding it (by handle, or the
/// entry point by index), the read's expression, and the copy.
type CopyRead = (
    Result<naga::Handle<naga::Function>, usize>,
    naga::Handle<naga::Expression>,
    naga::Handle<naga::GlobalVariable>,
);

/// Makes each read of `sites` in `out` (a copy of `module`'s module with the copies declared) a call
/// of a function of its own, made first, that reads the read's copy with the read's operands, passed
/// as arguments (textures, samplers and constant offsets are read where they are). Where `plain`, the
/// copy is a float texture standing for a depth texture read plainly: it reads four components where
/// the depth texture read one, its red, and takes a float level. Gives the module validated.
fn read_through_copies(
    module: &ShaderModule,
    mut out: naga::Module,
    sites: &[CopyRead],
    plain: bool,
) -> Result<(naga::Module, naga::valid::ModuleInfo), &'static str> {
    use naga::{
        Arena, Expression, Function, FunctionArgument, FunctionResult, Handle, Range, SampleLevel,
        Scalar, Span, Statement, Type, TypeInner,
    };
    use std::collections::BTreeMap;
    let m = &module.module;
    // One function per read, made first, as a function calls only functions made before it.
    let mut helpers = Arena::new();
    let mut calls = Vec::new();
    for &(index, h, copy) in sites {
        let (f, info) = match index {
            Ok(f) => (&m.functions[f], &module.info[f]),
            Err(i) => (&m.entry_points[i].function, module.info.get_entry_point(i)),
        };
        let mut type_of = |e: Handle<Expression>| match &info[e].ty {
            naga::proc::TypeResolution::Handle(t) => *t,
            naga::proc::TypeResolution::Value(inner) => out.types.insert(
                Type {
                    name: None,
                    inner: inner.clone(),
                },
                Span::UNDEFINED,
            ),
        };
        let mut helper = Function {
            name: Some(match plain {
                true => format!("_wc_plain_depth_{}", calls.len()),
                false => format!("_wc_sampled_copy_{}", calls.len()),
            }),
            ..Function::default()
        };
        let mut arguments = Vec::new();
        // Each operand the read computes becomes an argument; textures, samplers and constant
        // offsets are read where they are.
        let mut operand = |e: Handle<Expression>, helper: &mut Function| -> Handle<Expression> {
            match f.expressions[e] {
                Expression::GlobalVariable(_)
                | Expression::Constant(_)
                | Expression::Literal(_)
                | Expression::ZeroValue(_) => {
                    return helper
                        .expressions
                        .append(f.expressions[e].clone(), Span::UNDEFINED);
                }
                _ => {}
            }
            helper.arguments.push(FunctionArgument {
                name: None,
                ty: type_of(e),
                binding: None,
            });
            arguments.push(e);
            let at = arguments.len() as u32 - 1;
            helper
                .expressions
                .append(Expression::FunctionArgument(at), Span::UNDEFINED)
        };
        let image = helper
            .expressions
            .append(Expression::GlobalVariable(copy), Span::UNDEFINED);
        // The first expression the helper emits: what precedes it is never emitted.
        let mut emitted = None;
        let read = match f.expressions[h].clone() {
            Expression::ImageSample {
                sampler,
                gather,
                coordinate,
                array_index,
                offset,
                level,
                depth_ref,
                clamp_to_edge,
                ..
            } => {
                let sampler = operand(sampler, &mut helper);
                let coordinate = operand(coordinate, &mut helper);
                let array_index = array_index.map(|a| operand(a, &mut helper));
                let level = match level {
                    SampleLevel::Exact(l) => SampleLevel::Exact(operand(l, &mut helper)),
                    SampleLevel::Bias(b) => SampleLevel::Bias(operand(b, &mut helper)),
                    SampleLevel::Gradient { x, y } => SampleLevel::Gradient {
                        x: operand(x, &mut helper),
                        y: operand(y, &mut helper),
                    },
                    l => l,
                };
                let offset = match offset {
                    None => None,
                    Some(o) => {
                        let (c, built) = constant(&f.expressions, o, &mut helper.expressions)?;
                        emitted = built.then_some(c);
                        Some(c)
                    }
                };
                // A depth texture's level may be an integer, a float texture's is a float. Only a
                // plain depth read has one: by the time samplers are split, every depth texture read
                // without a reference reads its float copy, and one read with a reference takes no
                // level of its own.
                let level = match level {
                    SampleLevel::Exact(l) => {
                        let float = helper.expressions.append(
                            Expression::As {
                                expr: l,
                                kind: naga::ScalarKind::Float,
                                convert: Some(Scalar::F32.width),
                            },
                            Span::UNDEFINED,
                        );
                        emitted = emitted.or(Some(float));
                        SampleLevel::Exact(float)
                    }
                    l => l,
                };
                Expression::ImageSample {
                    image,
                    sampler,
                    gather,
                    coordinate,
                    array_index,
                    offset,
                    level,
                    depth_ref: depth_ref.map(|d| operand(d, &mut helper)),
                    clamp_to_edge,
                }
            }
            Expression::ImageLoad {
                coordinate,
                array_index,
                level,
                ..
            } => Expression::ImageLoad {
                image,
                coordinate: operand(coordinate, &mut helper),
                array_index: array_index.map(|a| operand(a, &mut helper)),
                // GLSL ES 3.00 has no multisampled texture.
                sample: None,
                level: level.map(|l| operand(l, &mut helper)),
            },
            _ => unreachable!("a plain read"),
        };
        let gathers = matches!(
            read,
            Expression::ImageSample {
                gather: Some(_),
                ..
            }
        );
        let first = helper.expressions.append(read, Span::UNDEFINED);
        // A plain copy reads four components where the depth texture read one, its red.
        let red = plain && !gathers;
        let last = if !red {
            first
        } else {
            helper.expressions.append(
                Expression::AccessIndex {
                    base: first,
                    index: 0,
                },
                Span::UNDEFINED,
            )
        };
        helper.result = Some(FunctionResult {
            ty: type_of(h),
            binding: None,
        });
        helper.body.push(
            Statement::Emit(Range::new_from_bounds(emitted.unwrap_or(first), last)),
            Span::UNDEFINED,
        );
        helper
            .body
            .push(Statement::Return { value: Some(last) }, Span::UNDEFINED);
        calls.push((index, h, helpers.append(helper, Span::UNDEFINED), arguments));
    }
    // The program's own functions after the helpers, every call moved to the new handles.
    let mut moved = BTreeMap::new();
    let old = std::mem::replace(&mut out.functions, helpers);
    for (h, f) in old.iter() {
        moved.insert(h, out.functions.append(f.clone(), old.get_span(h)));
    }
    let renumber = |f: &mut Function| {
        for (_, e) in f.expressions.iter_mut() {
            if let Expression::CallResult(c) = e {
                *c = moved[c];
            }
        }
        each_statement(&mut f.body, &mut |s| {
            if let Statement::Call { function, .. } = s {
                *function = moved[function];
            }
        });
    };
    for (_, f) in out.functions.iter_mut().skip(calls.len()) {
        renumber(f);
    }
    for e in &mut out.entry_points {
        renumber(&mut e.function);
    }
    for (index, h, helper, arguments) in calls {
        let f = match index {
            Ok(f) => out.functions.get_mut(moved[&f]),
            Err(i) => &mut out.entry_points[i].function,
        };
        f.expressions[h] = Expression::CallResult(helper);
        let handles: Vec<_> = f.expressions.iter().map(|(e, _)| e).collect();
        let call = Statement::Call {
            function: helper,
            arguments,
            result: Some(h),
        };
        if !call_in_place(&mut f.body, h, &handles, call) {
            return Err("webgl: a texture read through a copy outside an emitted range");
        }
    }
    naga::valid::Validator::new(
        naga::valid::ValidationFlags::all(),
        naga::valid::Capabilities::all(),
    )
    .validate(&out)
    .map(|info| (out, info))
    .map_err(|_| "webgl: a texture's copy does not validate")
}

/// Copies the constant expression `e` of `from` into `to`, its leaves before what is built from them
/// (leaves are never emitted), for an offset, which must be constant. True where the copy is built
/// from leaves, and so must be emitted.
fn constant(
    from: &naga::Arena<naga::Expression>,
    e: naga::Handle<naga::Expression>,
    to: &mut naga::Arena<naga::Expression>,
) -> Result<(naga::Handle<naga::Expression>, bool), &'static str> {
    use naga::Expression;
    let leaf = |e: &Expression| {
        matches!(
            e,
            Expression::Literal(_) | Expression::Constant(_) | Expression::ZeroValue(_)
        )
    };
    match &from[e] {
        l if leaf(l) => Ok((to.append(l.clone(), naga::Span::UNDEFINED), false)),
        Expression::Compose { ty, components } => {
            let components = components
                .iter()
                .map(|&c| to.append(from[c].clone(), naga::Span::UNDEFINED))
                .collect();
            let ty = *ty;
            Ok((
                to.append(
                    Expression::Compose { ty, components },
                    naga::Span::UNDEFINED,
                ),
                true,
            ))
        }
        _ => Err("webgl: a plain depth read's offset is not a vector of constants"),
    }
}

/// Calls `f` on every statement of `block` and of the blocks inside it.
fn each_statement(block: &mut naga::Block, f: &mut impl FnMut(&mut naga::Statement)) {
    use naga::Statement;
    for (s, _) in block.span_iter_mut() {
        f(s);
        match s {
            Statement::Block(b) => each_statement(b, f),
            Statement::If { accept, reject, .. } => {
                each_statement(accept, f);
                each_statement(reject, f);
            }
            Statement::Switch { cases, .. } => {
                for c in cases {
                    each_statement(&mut c.body, f);
                }
            }
            Statement::Loop {
                body, continuing, ..
            } => {
                each_statement(body, f);
                each_statement(continuing, f);
            }
            _ => {}
        }
    }
}

/// Puts `call`, whose result is `at`, where `at` was emitted in `block` (or a block inside it): the
/// emitted range is split around it. `handles` are the function's expressions by index. False where
/// no range emits `at`.
fn call_in_place(
    block: &mut naga::Block,
    at: naga::Handle<naga::Expression>,
    handles: &[naga::Handle<naga::Expression>],
    call: naga::Statement,
) -> bool {
    use naga::{Block, Range, Span, Statement};
    let found = block.span_iter_mut().position(|(s, _)| match s {
        Statement::Emit(r) => r.index_range().contains(&(at.index() as u32)),
        _ => false,
    });
    if let Some(k) = found {
        let Some((Statement::Emit(r), span)) = block.span_iter_mut().nth(k) else {
            unreachable!("the emit found")
        };
        let span = span.copied().unwrap_or(Span::UNDEFINED);
        let range = r.index_range();
        let mut split = Vec::new();
        let range_of =
            |a: u32, b: u32| Range::new_from_bounds(handles[a as usize], handles[b as usize]);
        // What the range emits before `at`; empty where `at` is its first (never the arena's
        // first expression, which a read is built from).
        split.push(Statement::Emit(range_of(
            range.start,
            at.index() as u32 - 1,
        )));
        split.push(call);
        if at.index() as u32 + 1 < range.end {
            split.push(Statement::Emit(range_of(
                at.index() as u32 + 1,
                range.end - 1,
            )));
        }
        let mut replaced = Block::with_capacity(split.len());
        for s in split {
            replaced.push(s, span);
        }
        block.splice(k..=k, replaced);
        return true;
    }
    let mut call = Some(call);
    for (s, _) in block.span_iter_mut() {
        let inner: Vec<&mut Block> = match s {
            Statement::Block(b) => vec![b],
            Statement::If { accept, reject, .. } => vec![accept, reject],
            Statement::Switch { cases, .. } => cases.iter_mut().map(|c| &mut c.body).collect(),
            Statement::Loop {
                body, continuing, ..
            } => vec![body, continuing],
            _ => continue,
        };
        for b in inner {
            if contains_emit(b, at) {
                return call_in_place(b, at, handles, call.take().expect("one call"));
            }
        }
    }
    false
}

/// Whether `block` or a block inside it emits `at`.
fn contains_emit(block: &naga::Block, at: naga::Handle<naga::Expression>) -> bool {
    use naga::Statement;
    block.iter().any(|s| match s {
        Statement::Emit(r) => r.index_range().contains(&(at.index() as u32)),
        Statement::Block(b) => contains_emit(b, at),
        Statement::If { accept, reject, .. } => {
            contains_emit(accept, at) || contains_emit(reject, at)
        }
        Statement::Switch { cases, .. } => cases.iter().any(|c| contains_emit(&c.body, at)),
        Statement::Loop {
            body, continuing, ..
        } => contains_emit(body, at) || contains_emit(continuing, at),
        _ => false,
    })
}

/// The slot a global variable of `module` is bound at.
fn slot(module: &naga::Module, var: naga::Handle<naga::GlobalVariable>) -> Option<Slot> {
    module.global_variables[var]
        .binding
        .as_ref()
        .map(|b| (b.group, b.binding))
}

/// Why a shader has no GLSL: the refusal, and what naga says of it, if anything.
#[derive(Debug, PartialEq, Eq)]
pub struct Unwritten {
    pub why: &'static str,
    pub log: String,
}

impl From<&'static str> for Unwritten {
    fn from(why: &'static str) -> Self {
        let log = String::new();
        Unwritten { why, log }
    }
}

/// Writes a shader's GLSL and what its program must bind.
pub fn write(module: &ShaderModule, settings: GlslSettings) -> Result<ShaderText, Unwritten> {
    let plain = plain_depth_reads(module)?;
    let module = plain.as_ref().map_or(module, |p| &p.0);
    let split = split_samplers(module)?;
    // Every copy's slot with its texture's: a sampler's copy of a plain copy stands for the texture.
    let mut own: Vec<(Slot, Slot)> = plain.as_ref().map_or(Vec::new(), |p| p.1.clone());
    if let Some((_, copies)) = &split {
        for &(copy, of) in copies {
            let texture = own.iter().find(|(c, _)| *c == of).map_or(of, |o| o.1);
            own.push((copy, texture));
        }
    }
    let module = split.as_ref().map_or(module, |s| &s.0);
    let own = &own[..];
    // What the back end lacks is refused by `needs` before this, so a refusal here is the front's.
    let (source, reflection, level_zero) =
        write_glsl(module, settings).map_err(|log| Unwritten {
            why: "webgl: naga could not write the shader as GLSL ES 3.00",
            log,
        })?;
    // A copy's slot is its texture's.
    let slot = |m: &naga::Module, var| {
        let at = slot(m, var)?;
        Some(own.iter().find(|(copy, _)| *copy == at).map_or(at, |o| o.1))
    };
    // The gathers' own uniforms are sized as the others are.
    let names: Vec<&str> = reflection
        .texture_mapping
        .keys()
        .map(String::as_str)
        .chain(level_zero.iter().map(|(alias, _)| alias.as_str()))
        .collect();
    let (source, load_twins) = loads_through_twins(sizes_from_uniforms(source, &names), &names);
    let m = &module.module;
    let mut textures: Vec<Combined> = reflection
        .texture_mapping
        .iter()
        .filter_map(|(name, map)| {
            Some(Combined {
                name: name.clone(),
                texture: slot(m, map.texture)?,
                sampler: map.sampler.and_then(|s| slot(m, s)),
                level_zero: false,
            })
        })
        .collect();
    for (unit, of) in level_zero {
        let Some(c) = textures.iter().find(|c| c.name == of) else {
            continue;
        };
        let twin = Combined {
            name: unit,
            level_zero: true,
            ..c.clone()
        };
        textures.push(twin);
    }
    // A load twin stands beside a texture of the shader's own (never a gather's alias, which no
    // load names), so its level-zero mark is that texture's: none.
    for (unit, of) in load_twins {
        let Some(c) = textures.iter().find(|c| c.name == of) else {
            continue;
        };
        let twin = Combined {
            name: unit,
            sampler: None,
            ..c.clone()
        };
        textures.push(twin);
    }
    textures.sort();
    let mut blocks: Vec<_> = reflection
        .uniforms
        .iter()
        .filter_map(|(var, name)| Some((name.clone(), slot(m, *var)?)))
        .collect();
    blocks.sort();
    let outputs = match module.stage {
        ShaderStage::Vertex => outputs(module),
        _ => Vec::new(),
    };
    let immediates = reflection
        .immediates_items
        .iter()
        .map(|i| (i.access_path.clone(), i.offset, i.ty))
        .collect();
    Ok(ShaderText {
        stage: module.stage,
        textures,
        blocks,
        source,
        outputs,
        targets: module.color_targets(),
        attributes: module.attribute_locations(),
        immediates,
    })
}

/// How many uniform blocks the GLSL of `module`'s entry point declares: one per uniform buffer it
/// reads.
pub(crate) fn uniform_blocks(module: &ShaderModule) -> u32 {
    let m = &module.module;
    let Some(i) = module.entry() else {
        return 0;
    };
    let used = module.info.get_entry_point(i);
    m.global_variables
        .iter()
        .filter(|(h, v)| v.space == naga::AddressSpace::Uniform && !used[*h].is_empty())
        .count() as u32
}

/// The features a shader needs that a back end may lack, read from its inputs and outputs, the
/// globals its entry point uses, its types and its expressions. Storage that a fragment program only
/// reads is named by `FRAGMENT_STORAGE_WRITE`, as binding sets name it: the interface has no bit of
/// its own for it.
pub fn needs(module: &ShaderModule) -> Features {
    use naga::{
        AddressSpace, Binding, BuiltIn, Expression, ImageClass, ImageQuery, Sampling, ScalarKind,
        StorageAccess, TypeInner,
    };
    let m = &module.module;
    let vertex = module.stage == ShaderStage::Vertex;
    let storage = |access: StorageAccess| match (vertex, access.contains(StorageAccess::STORE)) {
        (true, false) => Features::VERTEX_STORAGE_READ,
        (true, true) => Features::VERTEX_STORAGE_WRITE,
        (false, _) => Features::FRAGMENT_STORAGE_WRITE,
    };
    let mut f = Features::empty();
    for (b, _) in module.outputs().chain(module.inputs()) {
        f |= match b {
            Binding::BuiltIn(BuiltIn::ClipDistances) => Features::CLIP_DISTANCE,
            Binding::BuiltIn(BuiltIn::CullDistance) => Features::CULL_DISTANCE,
            Binding::BuiltIn(BuiltIn::PointSize) => Features::POINT_SIZE,
            Binding::BuiltIn(BuiltIn::SampleIndex | BuiltIn::SampleMask) => {
                Features::SAMPLE_SHADING
            }
            Binding::BuiltIn(BuiltIn::PrimitiveIndex) => Features::PRIMITIVE_INDEX,
            Binding::BuiltIn(
                BuiltIn::NumSubgroups
                | BuiltIn::SubgroupId
                | BuiltIn::SubgroupSize
                | BuiltIn::SubgroupInvocationId,
            ) => Features::SUBGROUPS,
            Binding::Location {
                blend_src: Some(1), ..
            } => Features::DUAL_SOURCE_BLEND,
            Binding::Location {
                sampling: Some(Sampling::Sample),
                ..
            } => Features::SAMPLE_SHADING,
            _ => Features::empty(),
        };
    }
    if let Some(i) = module.entry() {
        let used = module.info.get_entry_point(i);
        for (h, var) in m.global_variables.iter() {
            if used[h].is_empty() {
                continue;
            }
            if let AddressSpace::Storage { access } = var.space {
                f |= storage(access);
            }
            f |= match &m.types[var.ty].inner {
                TypeInner::Image { class, .. } => match *class {
                    ImageClass::Sampled { multi: true, .. } | ImageClass::Depth { multi: true } => {
                        Features::MULTISAMPLE_READ
                    }
                    ImageClass::Storage { access, .. } => storage(access),
                    _ => Features::empty(),
                },
                TypeInner::BindingArray { .. } => Features::RESOURCE_TABLES,
                _ => Features::empty(),
            };
        }
    }
    // Scalar widths, from the declared types and from each expression's type (naga keeps the
    // types of most expressions out of the module's arena).
    let width = |inner: &TypeInner| match *inner {
        TypeInner::Scalar(s)
        | TypeInner::Vector { scalar: s, .. }
        | TypeInner::Matrix { scalar: s, .. }
        | TypeInner::Atomic(s) => match (s.kind, s.width) {
            (ScalarKind::Float, 2) => Features::SHADER_F16,
            (ScalarKind::Float, 8) => Features::SHADER_F64,
            (ScalarKind::Sint | ScalarKind::Uint, 8) => Features::SHADER_I64,
            _ => Features::empty(),
        },
        _ => Features::empty(),
    };
    for (_, t) in m.types.iter() {
        f |= width(&t.inner);
    }
    let functions = m.functions.iter().map(|(h, func)| (func, &module.info[h]));
    let entry = module
        .entry()
        .map(|i| (&m.entry_points[i].function, module.info.get_entry_point(i)));
    for (func, info) in functions.chain(entry) {
        for (h, e) in func.expressions.iter() {
            f |= width(info[h].ty.inner_with(&m.types));
            f |= match e {
                Expression::ImageQuery {
                    query: ImageQuery::NumLevels | ImageQuery::NumSamples,
                    ..
                } => Features::TEXTURE_LEVEL_QUERY,
                Expression::SubgroupBallotResult | Expression::SubgroupOperationResult { .. } => {
                    Features::SUBGROUPS
                }
                Expression::Derivative {
                    ctrl: naga::DerivativeControl::Fine,
                    ..
                } => Features::FINE_DERIVATIVES,
                _ => Features::empty(),
            };
        }
    }
    f
}

/// Whether `line` declares the uniform `name`.
fn declares(line: &str, name: &str) -> bool {
    line.starts_with("uniform ") && line.ends_with(&format!(" {name};"))
}

/// Turns each `textureSize(t, l)` into a shift of the hidden uniform `t_size`, the size of the bound
/// view's first level, which the back end sets with the view. ANGLE on Direct3D 11 answers
/// `textureSize` for the wrong level once a texture's base level has changed.
fn sizes_from_uniforms(source: String, names: &[&str]) -> String {
    if !source.contains("textureSize(") {
        return source;
    }
    const HELPERS: &str = "ivec2 _wc_size_2d(ivec3 s, int l) { return max(s.xy >> l, ivec2(1)); }\n\
        ivec3 _wc_size_array(ivec3 s, int l) { return ivec3(max(s.xy >> l, ivec2(1)), s.z); }\n\
        ivec3 _wc_size_3d(ivec3 s, int l) { return max(s >> l, ivec3(1)); }\n";
    let mut out = String::with_capacity(source.len() + 512);
    let mut helpers = false;
    for line in source.lines() {
        out.push_str(line);
        out.push('\n');
        // `names` are the program's samplers, each declared once as a uniform.
        let declared = names.iter().find(|n| declares(line, n));
        if let Some(name) = declared {
            out.push_str(&format!("uniform highp ivec3 {name}_size;\n"));
            if !helpers {
                out.push_str(HELPERS);
                helpers = true;
            }
        }
    }
    for name in names {
        let helper = match source.lines().find(|l| declares(l, name)) {
            Some(l) if l.contains("sampler3D") => "_wc_size_3d",
            Some(l) if l.contains("Array") => "_wc_size_array",
            _ => "_wc_size_2d",
        };
        out = out.replace(
            &format!("textureSize({name}, "),
            &format!("{helper}({name}_size, "),
        );
    }
    out
}

/// The loads' own combined samplers, each with the name whose slots it binds (see [`loads_through_twins`]).
pub(crate) type LoadTwins = Vec<(String, String)>;

/// Turns each `texelFetch(t, p, l)` into a nearest read at the centre of texel `p` of level `l` through
/// `t_load`, a twin of `t` (the same texture; no comparison sampler is loaded from, as
/// [`plain_depth_reads`] gives loads of a compared depth texture their own plain copy) whose unit
/// takes the point sampler.
/// So every unit binds its view's own levels and no texel fetch runs on a raised base level, which ANGLE
/// on Vulkan (SwiftShader) answers from another level (MEASURED: base 1, lod 0 reads level 2), while
/// GLES reads level `base + l` for both (OpenGL ES 3.0, section 3.8.10, "Texel Fetches" and "Mipmapping").
fn loads_through_twins(source: String, names: &[&str]) -> (String, LoadTwins) {
    let loaded: Vec<&str> = names
        .iter()
        .copied()
        .filter(|n| source.contains(&format!("texelFetch({n}, ")))
        .collect();
    if loaded.is_empty() {
        return (source, Vec::new());
    }
    let mut helpers = String::new();
    for g in ["", "i", "u"] {
        for (sampler, at, centre) in [
            ("2D", "ivec2", "(vec2(p) + 0.5) / vec2(textureSize(s, l))"),
            (
                "2DArray",
                "ivec3",
                "vec3((vec2(p.xy) + 0.5) / vec2(textureSize(s, l).xy), float(p.z))",
            ),
            ("3D", "ivec3", "(vec3(p) + 0.5) / vec3(textureSize(s, l))"),
        ] {
            helpers.push_str(&format!(
                "highp {g}vec4 _wc_load(highp {g}sampler{sampler} s, {at} p, int l) \
                 {{ return textureLod(s, {centre}, float(l)); }}\n"
            ));
        }
    }
    let mut out = String::with_capacity(source.len() + helpers.len() + 64);
    let mut declared = false;
    for line in source.lines() {
        out.push_str(line);
        out.push('\n');
        let name = loaded.iter().find(|n| declares(line, n));
        if let Some(name) = name {
            let declared_as = line.strip_suffix(&format!(" {name};")).unwrap_or(line);
            out.push_str(&format!("{declared_as} {name}_load;\n"));
            if !declared {
                out.push_str(&helpers);
                declared = true;
            }
        }
    }
    let mut twins = Vec::new();
    for name in loaded {
        out = out.replace(
            &format!("texelFetch({name}, "),
            &format!("_wc_load({name}_load, "),
        );
        twins.push((format!("{name}_load"), name.to_string()));
    }
    (out, twins)
}

/// Starts compiling GLSL of `stage`. The compile status is read when its program links, so compiles
/// can overlap.
pub(crate) fn start_compile(
    gl: &impl OpenGlEs,
    stage: ShaderStage,
    source: &str,
) -> Result<u32, GpuError> {
    let kind = match stage {
        ShaderStage::Vertex => gles::VERTEX_SHADER,
        _ => gles::FRAGMENT_SHADER,
    };
    let raw = gl.create_shader(kind);
    if raw == 0 {
        return Err(GpuError::OutOfMemory);
    }
    gl.shader_source(raw, &[source.as_bytes()]);
    gl.compile_shader(raw);
    Ok(raw)
}

/// The entry point's location outputs in location order, named as naga's GLSL writer names vertex
/// outputs, with their size in bytes (0 for types transform feedback cannot write).
fn outputs(module: &ShaderModule) -> Vec<(String, u32)> {
    let m = &module.module;
    let Some(entry) = module.entry().map(|i| &m.entry_points[i]) else {
        return Vec::new();
    };
    let Some(result) = &entry.function.result else {
        return Vec::new();
    };
    let size = |ty: naga::Handle<naga::Type>| match m.types[ty].inner {
        naga::TypeInner::Scalar(s) if s.width == 4 => 4,
        naga::TypeInner::Vector { size, scalar } if scalar.width == 4 => 4 * size as u32,
        _ => 0,
    };
    // A vertex program's result holds its position, so its locations are a struct's members.
    let mut found: Vec<(u32, u32)> = match &m.types[result.ty].inner {
        naga::TypeInner::Struct { members, .. } => members
            .iter()
            .filter_map(|member| match member.binding {
                Some(naga::Binding::Location { location, .. }) => Some((location, size(member.ty))),
                _ => None,
            })
            .collect(),
        _ => Vec::new(),
    };
    found.sort();
    found
        .into_iter()
        .map(|(location, bytes)| (format!("{VARYING}{location}"), bytes))
        .collect()
}

/// What a capture program writes: interleaved into one target or separate, and whether it draws.
#[derive(Clone, Copy, Debug)]
pub struct Capture {
    pub separate: bool,
    pub rasterize: bool,
}

impl Capture {
    /// Its place in [`ProgramObj::captures`].
    pub fn slot(self) -> usize {
        usize::from(self.separate) * 2 + usize::from(self.rasterize)
    }
}

/// Starts linking `program`'s shaders again from their sources, as a capture program whose
/// location outputs are transform feedback varyings (one that does not draw links the empty fragment
/// shader, so no fragment output meets the framebuffer), or for a vertex layout whose attributes in
/// `convert` GL ES cannot read as stored (see [`convert_inputs`]). The new program captures as
/// `program` does unless `capture` names how.
pub(crate) fn relink(
    gl: &impl OpenGlEs,
    id: u64,
    program: &ProgramObj,
    capture: Option<Capture>,
    convert: u32,
    empty_fragment: u32,
) -> Result<ProgramObj, GpuError> {
    let capture = capture.or(program.capture);
    let (vertex, fragment) = &program.stages;
    // The text stays the shader's own: a program made here is never made again from (a capture's
    // variant is made from the capture program, whose source is the shader's).
    let fresh = |s: &ShaderObj, source: String| -> Result<Rc<ShaderObj>, GpuError> {
        Ok(Rc::new(ShaderObj {
            id: s.id,
            raw: start_compile(gl, s.stage, &source)?,
            handles: std::cell::Cell::new(1),
            text: s.text.clone(),
        }))
    };
    // With no attribute to convert the source is kept as it is.
    let source = convert_inputs(&vertex.source, convert).ok_or(GpuError::Invalid(
        "webgl: a converted vertex attribute the program does not read as naga writes it",
    ))?;
    let v = fresh(vertex, source)?;
    let f = match fragment {
        Some(f) if capture.is_none_or(|c| c.rasterize) => Some(fresh(f, f.source.clone())?),
        _ => None,
    };
    let names: Vec<std::ffi::CString> = v
        .outputs
        .iter()
        .map(|(n, _)| std::ffi::CString::new(n.as_str()))
        .collect::<Result<_, _>>()
        .map_err(|_| GpuError::Invalid("webgl: an output name holding a zero byte"))?;
    let names: Vec<&core::ffi::CStr> = names.iter().map(|n| n.as_c_str()).collect();
    let raw = {
        let raw = gl.create_program();
        if raw == 0 {
            return Err(GpuError::OutOfMemory);
        }
        gl.attach_shader(raw, v.raw);
        gl.attach_shader(raw, f.as_ref().map_or(empty_fragment, |f| f.raw));
        if let Some(c) = capture {
            let mode = if c.separate {
                gles::SEPARATE_ATTRIBS
            } else {
                gles::INTERLEAVED_ATTRIBS
            };
            gl.transform_feedback_varyings(raw, &names, mode);
        }
        gl.link_program(raw);
        // Flagged only: GL deletes them with the program.
        gl.delete_shader(v.raw);
        if let Some(f) = &f {
            gl.delete_shader(f.raw);
        }
        raw
    };
    let mut p = started(id, raw, (v, f));
    p.capture = capture;
    Ok(p)
}

/// A program whose link has started.
fn started(id: u64, raw: u32, stages: Pair) -> ProgramObj {
    ProgramObj {
        id,
        raw,
        shaders: std::cell::RefCell::new(Some(stages.clone())),
        stages,
        captures: Default::default(),
        linked: std::cell::OnceCell::new(),
        handles: std::cell::Cell::new(1),
        capture: None,
        variants: Default::default(),
    }
}

/// Starts linking a vertex and an optional fragment shader. A fragment-less program gets an empty
/// fragment shader, since GLES links none without one.
pub(crate) fn link(
    gl: &impl OpenGlEs,
    id: u64,
    vertex: &Rc<ShaderObj>,
    fragment: Option<&Rc<ShaderObj>>,
    empty_fragment: u32,
) -> Result<ProgramObj, GpuError> {
    let raw = {
        let raw = gl.create_program();
        if raw == 0 {
            return Err(GpuError::OutOfMemory);
        }
        gl.attach_shader(raw, vertex.raw);
        gl.attach_shader(raw, fragment.map_or(empty_fragment, |f| f.raw));
        gl.link_program(raw);
        raw
    };
    Ok(started(id, raw, (vertex.clone(), fragment.cloned())))
}

/// Reads a started link, waiting for it, then points each combined sampler at a unit and each uniform
/// block at a binding point. Leaves the program in use. On failure the error carries GL's logs.
pub(crate) fn finish(gl: &impl OpenGlEs, program: &ProgramObj) -> Result<Linked, String> {
    let Some((vertex, fragment)) = program.shaders.borrow_mut().take() else {
        return Err("the link already failed".into());
    };
    let raw = program.raw;
    if !platform::linked(gl, raw) {
        // GL's logs of the program and of each shader, with each shader's source.
        let mut log = platform::program_log(gl, raw);
        for s in core::iter::once(&vertex).chain(&fragment) {
            log.push_str(&platform::shader_log(gl, s.raw));
            log.push_str(&s.source);
        }
        return Err(log);
    }
    gl.use_program(raw);
    let mut units = Vec::new();
    let mut sizes = Vec::new();
    let mut blocks: Vec<Slot> = Vec::new();
    let mut immediates = Vec::new();
    for s in core::iter::once(&vertex).chain(&fragment) {
        for (name, offset, ty) in &s.immediates {
            if let Some(location) = platform::location(gl, raw, name) {
                immediates.push((location, *offset, *ty));
            }
        }
        for Combined {
            name,
            texture,
            sampler,
            level_zero,
        } in &s.textures
        {
            let location = platform::location(gl, raw, name);
            let size = platform::location(gl, raw, &format!("{name}_size"))
                .map(|l| (l, std::cell::Cell::new(None)));
            // A texture only sized has no sampler uniform left, but still takes a unit so its
            // size uniform follows the bound view.
            if location.is_none() && size.is_none() {
                continue;
            }
            if let Some(location) = location {
                gl.uniform1i(location, units.len() as i32);
            }
            units.push((*texture, *sampler, *level_zero));
            sizes.push(size);
        }
        for (name, slot) in &s.blocks {
            if let Some(index) = platform::block_index(gl, raw, name) {
                let point = match blocks.iter().position(|b| b == slot) {
                    Some(p) => p,
                    None => {
                        blocks.push(*slot);
                        blocks.len() - 1
                    }
                };
                gl.uniform_block_binding(raw, index, point as u32);
            }
        }
    }
    let uniform = |name| platform::location(gl, raw, name).map(|l| (l, std::cell::Cell::new(0)));
    Ok(Linked {
        units,
        sizes,
        blocks,
        first_instance: uniform(glsl::FIRST_INSTANCE_BINDING),
        base_vertex: uniform(glsl::BASE_VERTEX_BINDING),
        immediates,
        held: Default::default(),
    })
}

/// Sets the uniforms standing for the program's immediates from `bytes`, unless they hold them
/// already. Bytes past the end of `bytes` read as zero, as GL's uniforms start. The program is in use.
pub(crate) fn set_immediates(gl: &impl OpenGlEs, linked: &Linked, bytes: &[u8]) {
    use glsl::{GlslScalarKind as Kind, GlslUniformType as Ty};
    let mut held = linked.held.borrow_mut();
    if *held == bytes {
        return;
    }
    held.clear();
    held.extend_from_slice(bytes);
    let word = |at: usize| {
        bytes
            .get(at..at + 4)
            .map_or([0; 4], |w| [w[0], w[1], w[2], w[3]])
    };
    for (location, offset, ty) in &linked.immediates {
        let at = *offset as usize;
        let l = *location;
        match *ty {
            Ty::Scalar(s) | Ty::Vector { scalar: s, .. } => {
                let n = match *ty {
                    Ty::Vector { size, .. } => size as usize,
                    _ => 1,
                };
                let words: [[u8; 4]; 4] = core::array::from_fn(|i| word(at + 4 * i));
                match s.kind {
                    Kind::Float => {
                        let v = words.map(f32::from_le_bytes);
                        let v = &v[..n];
                        match n {
                            1 => gl.uniform1fv(l, v),
                            2 => gl.uniform2fv(l, v),
                            3 => gl.uniform3fv(l, v),
                            _ => gl.uniform4fv(l, v),
                        }
                    }
                    Kind::Sint => {
                        let v = words.map(i32::from_le_bytes);
                        let v = &v[..n];
                        match n {
                            1 => gl.uniform1iv(l, v),
                            2 => gl.uniform2iv(l, v),
                            3 => gl.uniform3iv(l, v),
                            _ => gl.uniform4iv(l, v),
                        }
                    }
                    Kind::Uint => {
                        let v = words.map(u32::from_le_bytes);
                        let v = &v[..n];
                        match n {
                            1 => gl.uniform1uiv(l, v),
                            2 => gl.uniform2uiv(l, v),
                            3 => gl.uniform3uiv(l, v),
                            _ => gl.uniform4uiv(l, v),
                        }
                    }
                }
            }
            Ty::Matrix { columns, rows, .. } => {
                // Columns are vectors of `rows`, each aligned as such a vector; GL takes them packed.
                let (c, r) = (columns as usize, rows as usize);
                let stride = if r == 2 { 8 } else { 16 };
                let mut v = [0f32; 16];
                for col in 0..c {
                    for row in 0..r {
                        v[col * r + row] = f32::from_le_bytes(word(at + col * stride + 4 * row));
                    }
                }
                let v = &v[..c * r];
                match (c, r) {
                    (2, 2) => gl.uniform_matrix2fv(l, false, v),
                    (3, 3) => gl.uniform_matrix3fv(l, false, v),
                    (4, 4) => gl.uniform_matrix4fv(l, false, v),
                    (2, 3) => gl.uniform_matrix2x3fv(l, false, v),
                    (3, 2) => gl.uniform_matrix3x2fv(l, false, v),
                    (2, 4) => gl.uniform_matrix2x4fv(l, false, v),
                    (4, 2) => gl.uniform_matrix4x2fv(l, false, v),
                    (3, 4) => gl.uniform_matrix3x4fv(l, false, v),
                    _ => gl.uniform_matrix4x3fv(l, false, v),
                }
            }
        }
    }
}

/// Attributes GL ES cannot read as stored are read as something it can, and turned into what the
/// program reads at the start of `main`: per location, two bits of `convert` (see
/// [`crate::state::conversion`]). Attributes the program does not read stay as they are. None when
/// the source has no `main` as naga writes it, or declares a converted location otherwise than naga
/// does.
pub(crate) fn convert_inputs(source: &str, convert: u32) -> Option<String> {
    const SMALL_FLOAT: &str = "float _wc_small_float(uint b, uint m) {
    uint e = b >> m;
    uint f = b & ((1u << m) - 1u);
    float scale = float(1u << m);
    if (e == 0u) { return float(f) / scale * exp2(-14.0); }
    if (e == 31u) { return uintBitsToFloat(f == 0u ? 0x7f800000u : 0x7fc00000u); }
    return exp2(float(e) - 15.0) * (1.0 + float(f) / scale);
}
";
    let mut out = String::with_capacity(source.len() + 1024);
    let mut starts = String::new();
    for line in source.lines() {
        let declared = (0..crate::MOST_LOCATIONS).find(|l| {
            convert >> (2 * l) & 3 != 0 && line.starts_with(&format!("layout(location = {l}) in "))
        });
        let Some(l) = declared else {
            out.push_str(line);
            out.push('\n');
            if line == "void main() {" {
                out.push_str(&starts);
            }
            continue;
        };
        let ty = line
            .strip_prefix(&format!("layout(location = {l}) in "))?
            .strip_suffix(&format!(" _p2vs_location{l};"))?;
        let (raw, value) = match convert >> (2 * l) & 3 {
            1 => ("vec4", format!("_wc_raw{l}.zyxw")),
            2 => (
                "uint",
                format!(
                    "uvec4(_wc_raw{l} & 1023u, (_wc_raw{l} >> 10) & 1023u, \
                     (_wc_raw{l} >> 20) & 1023u, _wc_raw{l} >> 30)"
                ),
            ),
            _ => (
                "uint",
                format!(
                    "vec4(_wc_small_float(_wc_raw{l} & 2047u, 6u), \
                     _wc_small_float((_wc_raw{l} >> 11) & 2047u, 6u), \
                     _wc_small_float(_wc_raw{l} >> 22, 5u), 1.0)"
                ),
            ),
        };
        out.push_str(&format!(
            "layout(location = {l}) in {raw} _wc_raw{l};\n{ty} _p2vs_location{l};\n"
        ));
        if convert >> (2 * l) & 3 == 3 && !out.contains("_wc_small_float(uint") {
            out.push_str(SMALL_FLOAT);
        }
        starts.push_str(&format!("    _p2vs_location{l} = {ty}({value});\n"));
    }
    out.contains("void main() {").then_some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A module of `wgsl`, validated with every naga capability, with `entry` as its entry point.
    fn module_of(wgsl: &str, entry: &str, stage: ShaderStage) -> ShaderModule {
        let module = naga::front::wgsl::parse_str(wgsl)
            .unwrap_or_else(|e| panic!("{}", e.emit_to_string(wgsl)));
        let info = naga::valid::Validator::new(
            naga::valid::ValidationFlags::all(),
            naga::valid::Capabilities::all(),
        )
        .validate(&module)
        .expect("validates");
        ShaderModule {
            module,
            info,
            entry_point: entry.into(),
            stage,
            key: [0; 32],
        }
    }

    /// Each use names the feature the interface gives it (caps.rs): the sample index and the sample
    /// mask read per sample (`SAMPLE_SHADING`); each of the four subgroup built-ins, a ballot and
    /// a subgroup sum (`SUBGROUPS`); a multisampled depth texture (`MULTISAMPLE_READ`); 16-bit floats
    /// in a vector or a matrix (`SHADER_F16`), 64-bit integers of either sign and in an atomic
    /// (`SHADER_I64`), each declared alone; and the sample and level counts of a texture
    /// (`TEXTURE_LEVEL_QUERY`).
    #[test]
    fn needs_names_the_feature_of_each_use() {
        let fs = |body: &str, input: &str| {
            format!(
                "{body}
                @fragment fn fs({input}) -> @location(0) vec4<f32> {{ return vec4<f32>(0.0); }}"
            )
        };
        let cs = |head: &str, input: &str, body: &str| {
            format!("{head}\n@compute @workgroup_size(1) fn cs({input}) {{ {body} }}")
        };
        let cases: Vec<(String, &str, ShaderStage, Features)> = vec![
            (
                fs("", "@builtin(sample_index) i: u32"),
                "fs",
                ShaderStage::Fragment,
                Features::SAMPLE_SHADING,
            ),
            (
                fs("", "@builtin(sample_mask) m: u32"),
                "fs",
                ShaderStage::Fragment,
                Features::SAMPLE_SHADING,
            ),
            (
                cs("enable subgroups;", "@builtin(num_subgroups) n: u32", ""),
                "cs",
                ShaderStage::Compute,
                Features::SUBGROUPS,
            ),
            (
                cs("enable subgroups;", "@builtin(subgroup_id) n: u32", ""),
                "cs",
                ShaderStage::Compute,
                Features::SUBGROUPS,
            ),
            (
                cs("enable subgroups;", "@builtin(subgroup_size) n: u32", ""),
                "cs",
                ShaderStage::Compute,
                Features::SUBGROUPS,
            ),
            (
                cs(
                    "enable subgroups;",
                    "@builtin(subgroup_invocation_id) n: u32",
                    "",
                ),
                "cs",
                ShaderStage::Compute,
                Features::SUBGROUPS,
            ),
            (
                cs("enable subgroups;", "", "let b = subgroupBallot(true);"),
                "cs",
                ShaderStage::Compute,
                Features::SUBGROUPS,
            ),
            (
                cs("enable subgroups;", "", "let b = subgroupAdd(1u);"),
                "cs",
                ShaderStage::Compute,
                Features::SUBGROUPS,
            ),
            (
                cs(
                    "@group(0) @binding(0) var t: texture_depth_multisampled_2d;",
                    "",
                    "let d = textureLoad(t, vec2<i32>(0), 0);",
                ),
                "cs",
                ShaderStage::Compute,
                Features::MULTISAMPLE_READ,
            ),
            (
                cs("enable f16;\nvar<private> h: vec2<f16>;", "", ""),
                "cs",
                ShaderStage::Compute,
                Features::SHADER_F16,
            ),
            (
                cs("enable f16;\nvar<private> h: mat2x2<f16>;", "", ""),
                "cs",
                ShaderStage::Compute,
                Features::SHADER_F16,
            ),
            (
                cs("var<private> h: vec2<i64>;", "", ""),
                "cs",
                ShaderStage::Compute,
                Features::SHADER_I64,
            ),
            (
                cs("var<private> h: vec2<u64>;", "", ""),
                "cs",
                ShaderStage::Compute,
                Features::SHADER_I64,
            ),
            (
                cs("var<workgroup> a: atomic<u64>;", "", ""),
                "cs",
                ShaderStage::Compute,
                Features::SHADER_I64,
            ),
            (
                cs(
                    "@group(0) @binding(0) var t: texture_multisampled_2d<f32>;",
                    "",
                    "let n = textureNumSamples(t);",
                ),
                "cs",
                ShaderStage::Compute,
                Features::TEXTURE_LEVEL_QUERY,
            ),
            (
                cs(
                    "@group(0) @binding(0) var t: texture_2d<f32>;",
                    "",
                    "let n = textureNumLevels(t);",
                ),
                "cs",
                ShaderStage::Compute,
                Features::TEXTURE_LEVEL_QUERY,
            ),
        ];
        for (wgsl, entry, stage, want) in cases {
            let got = needs(&module_of(&wgsl, entry, stage));
            assert!(got.contains(want), "{wgsl}: {got:?} lacks {want:?}");
        }
    }

    /// The uses WGSL writes as the interface names them: two sources for blending
    /// (`DUAL_SOURCE_BLEND`), a value interpolated per sample (`SAMPLE_SHADING`) and an array of
    /// bindings (`RESOURCE_TABLES`); and those naga holds that WGSL cannot write, made by changing a
    /// module that WGSL writes: a cull distance (`CULL_DISTANCE`), a point size (`POINT_SIZE`) and a
    /// 64-bit float (`SHADER_F64`).
    #[test]
    fn needs_names_the_feature_of_each_use_beyond_wgsl() {
        let wgsl_cases = [
            (
                "enable dual_source_blending;
                struct O { @location(0) @blend_src(0) a: vec4<f32>, @location(0) @blend_src(1) b: vec4<f32> }
                @fragment fn fs() -> O { return O(vec4<f32>(0.0), vec4<f32>(1.0)); }",
                "fs",
                ShaderStage::Fragment,
                Features::DUAL_SOURCE_BLEND,
            ),
            (
                "@fragment fn fs(@location(0) @interpolate(perspective, sample) v: vec4<f32>) -> @location(0) vec4<f32> { return v; }",
                "fs",
                ShaderStage::Fragment,
                Features::SAMPLE_SHADING,
            ),
            (
                "enable wgpu_binding_array;
                @group(0) @binding(0) var ts: binding_array<texture_2d<f32>, 4>;
                @compute @workgroup_size(1) fn cs() { let t = textureLoad(ts[1], vec2<i32>(0), 0); }",
                "cs",
                ShaderStage::Compute,
                Features::RESOURCE_TABLES,
            ),
        ];
        for (wgsl, entry, stage, want) in wgsl_cases {
            let got = needs(&module_of(wgsl, entry, stage));
            assert!(got.contains(want), "{wgsl}: {got:?} lacks {want:?}");
        }
        let changed = |wgsl: &str, entry: &str, stage, change: &dyn Fn(&mut naga::Module)| {
            let mut module = naga::front::wgsl::parse_str(wgsl).expect("parses");
            change(&mut module);
            let info = naga::valid::Validator::new(
                naga::valid::ValidationFlags::all(),
                naga::valid::Capabilities::all(),
            )
            .validate(&module)
            .expect("validates");
            needs(&ShaderModule {
                module,
                info,
                entry_point: entry.into(),
                stage,
                key: [0; 32],
            })
        };
        // The second member of the vertex program's output struct made the built-in `to`.
        let member_made = |to: naga::BuiltIn| {
            move |m: &mut naga::Module| {
                let (h, mut t) = m
                    .types
                    .iter()
                    .find(|(_, t)| t.name.as_deref() == Some("Out"))
                    .map(|(h, t)| (h, t.clone()))
                    .expect("the output struct");
                if let naga::TypeInner::Struct { members, .. } = &mut t.inner {
                    members[1].binding = Some(naga::Binding::BuiltIn(to));
                }
                m.types.replace(h, t);
            }
        };
        let culled = "
            enable clip_distances;
            struct Out { @builtin(position) p: vec4<f32>, @builtin(clip_distances) d: array<f32, 2> }
            @vertex fn vs() -> Out { return Out(vec4<f32>(0.0), array<f32, 2>(1.0, 2.0)); }";
        let got = changed(
            culled,
            "vs",
            ShaderStage::Vertex,
            &member_made(naga::BuiltIn::CullDistance),
        );
        assert!(got.contains(Features::CULL_DISTANCE), "{got:?}");
        let sized = "
            struct Out { @builtin(position) p: vec4<f32>, @location(0) s: f32 }
            @vertex fn vs() -> Out { return Out(vec4<f32>(0.0), 2.0); }";
        let got = changed(
            sized,
            "vs",
            ShaderStage::Vertex,
            &member_made(naga::BuiltIn::PointSize),
        );
        assert!(got.contains(Features::POINT_SIZE), "{got:?}");
        let plain = "@compute @workgroup_size(1) fn cs() {}";
        let got = changed(
            plain,
            "cs",
            ShaderStage::Compute,
            &|m: &mut naga::Module| {
                m.types.insert(
                    naga::Type {
                        name: None,
                        inner: naga::TypeInner::Scalar(naga::Scalar::F64),
                    },
                    naga::Span::UNDEFINED,
                );
            },
        );
        assert!(got.contains(Features::SHADER_F64), "{got:?}");
    }

    /// A vertex program's clip distances are counted, and written as `gl_ClipDistance` under
    /// WEBGL_clip_cull_distance's directive.
    #[test]
    fn clip_distances_are_written_and_counted() {
        let wgsl = "
            enable clip_distances;
            struct Out {
                @builtin(position) p: vec4<f32>,
                @builtin(clip_distances) d: array<f32, 2>,
            }
            @vertex fn vs(@location(0) p: vec4<f32>) -> Out {
                return Out(p, array<f32, 2>(p.x, p.y));
            }";
        let module = naga::front::wgsl::parse_str(wgsl).expect("parses");
        let info = naga::valid::Validator::new(
            naga::valid::ValidationFlags::all(),
            naga::valid::Capabilities::all(),
        )
        .validate(&module)
        .expect("validates");
        let module = ShaderModule {
            module,
            info,
            entry_point: "vs".into(),
            stage: ShaderStage::Vertex,
            key: [0; 32],
        };
        assert_eq!(needs(&module), Features::CLIP_DISTANCE);
        let distances: Vec<_> = module
            .outputs()
            .filter(|(b, _)| *b == naga::Binding::BuiltIn(naga::BuiltIn::ClipDistances))
            .collect();
        assert_eq!(distances.len(), 1);
        assert_eq!(distances[0].1, 2);
        let (glsl, _, _) = write_glsl(&module, GlslSettings::default()).expect("writes");
        assert!(
            glsl.contains("#extension GL_ANGLE_clip_cull_distance"),
            "{glsl}"
        );
        assert!(glsl.contains("gl_ClipDistance = _tmp_return.d;"), "{glsl}");
    }

    /// A depth texture compared against and read plainly, in the entry point, a function and a
    /// loop, writes as GLSL ES 3.00: the plain reads go through a float copy at a binding of its own
    /// standing for the texture's, the comparison stays on the shadow sampler.
    #[test]
    fn plain_depth_reads_write_through_a_float_copy() {
        let wgsl = "
            @group(0) @binding(16) var s: sampler;
            @group(0) @binding(17) var c: sampler_comparison;
            @group(0) @binding(32) var t: texture_depth_2d;
            fn plain(uv: vec2<f32>) -> f32 { return textureSampleLevel(t, s, uv, 0); }
            @fragment fn fs(@builtin(position) p: vec4<f32>) -> @location(0) vec4<f32> {
                var sum = textureSampleCompare(t, c, p.xy, 0.5);
                for (var i = 0; i < 2; i++) {
                    sum += textureLoad(t, vec2<i32>(p.xy) + i, 0);
                }
                let g = textureGather(t, s, p.xy, vec2<i32>(1, -1));
                return vec4<f32>(sum, plain(p.xy), textureSample(t, s, p.zw), g.x);
            }";
        let module = ShaderModule::from_wgsl(wgsl, "fs", ShaderStage::Fragment).expect("validates");
        assert!(
            write_glsl(&module, GlslSettings::default()).is_err(),
            "naga writes it as it is"
        );
        let (plain, own) = plain_depth_reads(&module)
            .expect("rewrites")
            .expect("reads plainly");
        assert_eq!(own, [((0, 33), (0, 32))]);
        let (glsl, _, _) = write_glsl(&plain, GlslSettings::default()).expect("writes");
        assert!(glsl.contains("sampler2DShadow"), "{glsl}");
        assert!(glsl.contains("texelFetch("), "{glsl}");
        assert_eq!(glsl.matches("_wc_plain_depth_").count(), 8, "{glsl}");
    }

    /// A function of the module's own named like the back end's gather helper is no gather: its
    /// calls are not followed by the texture's size, so no texture is read at level zero through a
    /// second sampler for it.
    #[test]
    fn a_function_named_like_the_gather_helper_is_no_gather() {
        let wgsl = "
            fn _wc_gather(a: f32, b: f32) -> f32 { return a * b; }
            @fragment fn fs(@builtin(position) p: vec4<f32>) -> @location(0) vec4<f32> {
                return vec4<f32>(_wc_gather(p.x, p.y));
            }";
        let module = ShaderModule::from_wgsl(wgsl, "fs", ShaderStage::Fragment).expect("validates");
        let (glsl, _, level_zero) = write_glsl(&module, GlslSettings::default()).expect("writes");
        assert!(glsl.contains("_wc_gather("), "{glsl}");
        assert_eq!(level_zero, LevelZero::new());
        assert!(!glsl.contains(GATHERED), "{glsl}");
    }

    /// Plain depth reads nested two blocks deep, in each kind of block: a loop's body inside an
    /// `if`, an `if`'s two branches inside a loop, and a loop's continuing inside an `else`. Each is
    /// found and read through the float copy, so the GLSL writes.
    #[test]
    fn plain_depth_reads_nested_in_any_block_write_through_a_float_copy() {
        let wgsl = "
            @group(0) @binding(17) var c: sampler_comparison;
            @group(0) @binding(32) var t: texture_depth_2d;
            @fragment fn fs(@builtin(position) p: vec4<f32>) -> @location(0) vec4<f32> {
                var sum = textureSampleCompare(t, c, p.xy, 0.5);
                if (p.x > 1.0) {
                    for (var i = 0; i < 2; i++) {
                        sum += textureLoad(t, vec2<i32>(p.xy) + i, 0);
                    }
                } else {
                    loop {
                        if (sum > 3.0) {
                            sum += textureLoad(t, vec2<i32>(p.yx), 0);
                        } else {
                            sum += textureLoad(t, vec2<i32>(p.xx), 0);
                        }
                        continuing {
                            sum += textureLoad(t, vec2<i32>(p.yy), 0);
                            break if sum > 2.0;
                        }
                    }
                }
                return vec4<f32>(sum);
            }";
        let module = ShaderModule::from_wgsl(wgsl, "fs", ShaderStage::Fragment).expect("validates");
        let (plain, own) = plain_depth_reads(&module)
            .expect("rewrites")
            .expect("reads plainly");
        assert_eq!(own, [((0, 33), (0, 32))]);
        let (glsl, _, _) = write_glsl(&plain, GlslSettings::default()).expect("writes");
        assert_eq!(glsl.matches("_wc_plain_depth_").count(), 8, "{glsl}");
    }

    /// The back end's copies are bound past every binding the module declares, in any group: a
    /// texture sampled through two samplers beside a texture at binding 2^20, and a depth texture
    /// read plainly beside a texture at 2^21, take bindings 2^20 + 1 and 2^21 + 1, and a second copy
    /// the number after. A module binding a variable at the last number has no binding left for a
    /// copy, nor one whose first free number serves one copy of two, and is refused, on both routes.
    #[test]
    fn copies_are_bound_past_every_binding_of_the_module() {
        let split = |last: u32, twice: usize| {
            let declared: String = (0..twice)
                .map(|i| format!("@group(0) @binding({}) var t{i}: texture_2d<f32>;\n", 2 + i))
                .collect();
            let read: String = (0..twice)
                .map(|i| format!(" + textureSample(t{i}, a, p.xy) + textureSample(t{i}, b, p.xy)"))
                .collect();
            let wgsl = format!(
                "
                @group(0) @binding(0) var a: sampler;
                @group(0) @binding(1) var b: sampler;
                {declared}
                @group(1) @binding({last}) var u: texture_2d<f32>;
                @fragment fn fs(@builtin(position) p: vec4<f32>) -> @location(0) vec4<f32> {{
                    return textureSample(u, a, p.xy){read};
                }}"
            );
            let module =
                ShaderModule::from_wgsl(&wgsl, "fs", ShaderStage::Fragment).expect("validates");
            split_samplers(&module).map(|s| s.expect("splits").1)
        };
        assert_eq!(split(1_048_576, 1), Ok(vec![((0, 1_048_577), (0, 2))]));
        assert_eq!(
            split(1_048_576, 2),
            Ok(vec![((0, 1_048_577), (0, 2)), ((0, 1_048_578), (0, 3))])
        );
        assert_eq!(
            split(u32::MAX, 1),
            Err("webgl: a variable bound at the last binding number, past which no copy fits")
        );
        assert_eq!(
            split(u32::MAX - 1, 2),
            Err("webgl: no binding number left for a copy")
        );
        let plain = |last: u32, depths: usize| {
            let declared: String = (0..depths)
                .map(|i| {
                    format!(
                        "@group(0) @binding({}) var t{i}: texture_depth_2d;\n",
                        32 + i
                    )
                })
                .collect();
            let read: String = (0..depths)
                .map(|i| format!(" + textureSampleCompare(t{i}, c, p.xy, 0.5) + textureLoad(t{i}, vec2<i32>(p.xy), 0)"))
                .collect();
            let wgsl = format!(
                "
                @group(0) @binding(16) var s: sampler;
                @group(0) @binding(17) var c: sampler_comparison;
                {declared}
                @group(1) @binding({last}) var u: texture_2d<f32>;
                @fragment fn fs(@builtin(position) p: vec4<f32>) -> @location(0) vec4<f32> {{
                    return vec4<f32>(textureSample(u, s, p.xy).x{read});
                }}"
            );
            let module =
                ShaderModule::from_wgsl(&wgsl, "fs", ShaderStage::Fragment).expect("validates");
            plain_depth_reads(&module).map(|p| p.expect("reads plainly").1)
        };
        assert_eq!(plain(2_097_152, 1), Ok(vec![((0, 2_097_153), (0, 32))]));
        assert_eq!(
            plain(u32::MAX, 1),
            Err("webgl: a variable bound at the last binding number, past which no copy fits")
        );
        assert_eq!(
            plain(u32::MAX - 1, 2),
            Err("webgl: no binding number left for a copy")
        );
    }

    /// A depth texture read plainly through two samplers, beside another read plainly through one:
    /// the plain read's copy for the second sampler stands for its own texture, so every combined
    /// sampler with the second sampler names that texture's slot, whichever of the two it is.
    #[test]
    fn a_second_samplers_copy_of_a_plain_read_names_its_own_texture() {
        for twice in [32, 33] {
            let once = 65 - twice;
            let wgsl = format!(
                "
                @group(0) @binding(16) var s: sampler;
                @group(0) @binding(17) var r: sampler;
                @group(0) @binding(18) var c: sampler_comparison;
                @group(0) @binding({once}) var a: texture_depth_2d;
                @group(0) @binding({twice}) var b: texture_depth_2d;
                @fragment fn fs(@builtin(position) p: vec4<f32>) -> @location(0) vec4<f32> {{
                    let x = textureSampleCompare(a, c, p.xy, 0.5) + textureLoad(a, vec2<i32>(p.xy), 0);
                    let y = textureSampleCompare(b, c, p.xy, 0.5) + textureSampleLevel(b, s, p.xy, 0)
                        + textureSampleLevel(b, r, p.xy, 0);
                    return vec4<f32>(x, y, 0.0, 1.0);
                }}"
            );
            let module =
                ShaderModule::from_wgsl(&wgsl, "fs", ShaderStage::Fragment).expect("validates");
            let text = write(&module, GlslSettings::default()).expect("writes");
            let through_r: Vec<Slot> = text
                .textures
                .iter()
                .filter(|t| t.sampler == Some((0, 17)))
                .map(|t| t.texture)
                .collect();
            assert!(!through_r.is_empty(), "{:?}", text.textures);
            assert!(
                through_r.iter().all(|t| *t == (0, twice)),
                "read twice at {twice}: {:?}",
                text.textures
            );
        }
    }

    /// Comparison gathers of a depth 2D array and a depth cube write as `textureGather` with the
    /// reference and nothing after it: GLSL ES 3.10's gathers take no gradients, which naga's
    /// `textureGrad` stand-in for a level-0 sample of those shadow samplers would add.
    #[test]
    fn comparison_gathers_of_arrays_and_cubes_take_no_gradients() {
        let wgsl = "
            @group(0) @binding(18) var c: sampler_comparison;
            @group(0) @binding(36) var a: texture_depth_2d_array;
            @group(0) @binding(37) var k: texture_depth_cube;
            @fragment fn fs(@builtin(position) p: vec4<f32>) -> @location(0) vec4<f32> {
                return textureGatherCompare(a, c, p.xy, 1, 0.4)
                    + textureGatherCompare(a, c, p.xy, 1, 0.4, vec2<i32>(1, -1))
                    + textureGatherCompare(k, c, p.xyz, 0.4);
            }";
        let module = ShaderModule::from_wgsl(wgsl, "fs", ShaderStage::Fragment).expect("validates");
        let (glsl, _, _) = write_glsl(&module, GlslSettings::default()).expect("writes");
        let main = &glsl[glsl.find(MAIN).expect("a main")..];
        assert_eq!(main.matches("_wc_gather(").count(), 2, "{glsl}");
        assert_eq!(main.matches("_wc_gather_offset(").count(), 1, "{glsl}");
        assert_eq!(main.matches(", 0.4)").count(), 2, "{glsl}");
        assert_eq!(main.matches(", 0.4, ivec2(1, -1))").count(), 1, "{glsl}");
        assert!(!main.contains("(0.0)"), "{glsl}");
    }

    /// The attributes a layout converts are declared as GL reads them and turned into what the
    /// program reads at the start of `main`; others stay.
    #[test]
    fn converted_inputs_are_turned_into_their_values() {
        let wgsl = "
            @vertex fn vs(@location(0) p: vec4<f32>, @location(1) c: vec4<f32>,
                          @location(2) u: vec4<u32>, @location(3) f: vec3<f32>)
                -> @builtin(position) vec4<f32> {
                return p + c + vec4<f32>(u) + vec4<f32>(f, 0.0);
            }";
        let module = ShaderModule::from_wgsl(wgsl, "vs", ShaderStage::Vertex).expect("validates");
        let (glsl, _, _) = write_glsl(&module, GlslSettings::default()).expect("writes");
        let convert = 1 << 2 | 2 << 4 | 3 << 6;
        let out = convert_inputs(&glsl, convert).expect("converts");
        for line in [
            "layout(location = 0) in vec4 _p2vs_location0;",
            "layout(location = 1) in vec4 _wc_raw1;",
            "layout(location = 2) in uint _wc_raw2;",
            "layout(location = 3) in uint _wc_raw3;",
            "uvec4 _p2vs_location2;",
            "    _p2vs_location1 = vec4(_wc_raw1.zyxw);",
        ] {
            assert!(out.lines().any(|l| l == line), "{line} in\n{out}");
        }
        assert_eq!(out.matches("float _wc_small_float(").count(), 1);
        let main = out.find("void main() {").expect("main");
        assert!(out[main..].contains("_p2vs_location3 = vec3(vec4(_wc_small_float("));
        // Swizzled and 10-10-10-2 attributes alone need no small float function; two small float
        // attributes need it once.
        let out = convert_inputs(&glsl, 1 << 2 | 2 << 4).expect("converts");
        assert!(!out.contains("_wc_small_float"), "{out}");
        let out = convert_inputs(&glsl, 3 << 2 | 3 << 6).expect("converts");
        assert_eq!(out.matches("float _wc_small_float(").count(), 1, "{out}");
        assert!(
            out.contains("_p2vs_location1 = vec4(vec4(_wc_small_float("),
            "{out}"
        );
        // A small float attribute beside a swizzled one at the next location still needs it.
        let out = convert_inputs(&glsl, 3 << 2 | 1 << 4).expect("converts");
        assert_eq!(out.matches("float _wc_small_float(").count(), 1, "{out}");
        // Each field where its layout puts it: 10-10-10-2 as red, green and blue in 10 bits from
        // bits 0, 10 and 20 and alpha above bit 30; 11-11-10 as two 11-bit floats from bits 0
        // and 11 of 6 mantissa bits and a 10-bit float from bit 22 of 5.
        let out = convert_inputs(&glsl, 2 << 4 | 3 << 6).expect("converts");
        for value in [
            "uvec4(_wc_raw2 & 1023u, (_wc_raw2 >> 10) & 1023u, (_wc_raw2 >> 20) & 1023u, _wc_raw2 >> 30)",
            "vec4(_wc_small_float(_wc_raw3 & 2047u, 6u), _wc_small_float((_wc_raw3 >> 11) & 2047u, 6u), \
             _wc_small_float(_wc_raw3 >> 22, 5u), 1.0)",
        ] {
            assert!(out.contains(value), "{value} in\n{out}");
        }
    }

    /// The qualifiers given back declare each value as the module qualifies it and require only
    /// the extensions they use: `sample` alone requires OES_shader_multisample_interpolation, not
    /// NV_shader_noperspective_interpolation, even where the context has it; a linear value under
    /// it requires that one and is declared `noperspective`.
    #[test]
    fn given_back_qualifiers_require_only_the_extensions_they_use() {
        let source = format!(
            "#version 300 es\nsmooth in vec4 {VARYING}0;\nsmooth in vec4 {VARYING}1;\n{MAIN}\n}}\n"
        );
        let sampled = Qualified {
            location: 0,
            linear: false,
            sampling: Some(naga::Sampling::Sample),
        };
        let linear = Qualified {
            location: 1,
            linear: true,
            sampling: None,
        };
        assert_eq!(
            qualifiers_written(source.clone(), &[sampled], true),
            format!(
                "#version 300 es\n#extension {SAMPLE_QUALIFIER_EXTENSION} : require\n\
                 smooth sample in vec4 {VARYING}0;\nsmooth in vec4 {VARYING}1;\n{MAIN}\n}}\n"
            )
        );
        assert_eq!(
            qualifiers_written(source.clone(), &[linear], true),
            format!(
                "#version 300 es\n#extension {NOPERSPECTIVE_EXTENSION} : require\n\
                 smooth in vec4 {VARYING}0;\nnoperspective in vec4 {VARYING}1;\n{MAIN}\n}}\n"
            )
        );
        assert_eq!(qualifiers_written(source.clone(), &[linear], false), source);
    }

    /// How many uniform blocks the entry point's GLSL declares: one per uniform buffer it reads,
    /// not a storage buffer, nor a uniform buffer only another entry point reads.
    #[test]
    fn uniform_blocks_count_the_uniform_buffers_the_entry_point_reads() {
        let wgsl = "
            @group(0) @binding(0) var<uniform> a: vec4<f32>;
            @group(0) @binding(1) var<uniform> b: vec4<f32>;
            @group(0) @binding(2) var<storage, read> c: vec4<f32>;
            @fragment fn fs() -> @location(0) vec4<f32> { return a + c; }
            @fragment fn other() -> @location(0) vec4<f32> { return b; }";
        let module = ShaderModule::from_wgsl(wgsl, "fs", ShaderStage::Fragment).expect("validates");
        assert_eq!(uniform_blocks(&module), 1);
        let absent = ShaderModule {
            entry_point: "absent".into(),
            ..module
        };
        assert_eq!(uniform_blocks(&absent), 0);
    }

    /// Linear values are carried times w beside the values themselves and divided by the w at
    /// the same place; locations sharing a prefix stay apart.
    #[test]
    fn linear_values_are_carried_times_w() {
        let wgsl = "
            struct V {
                @builtin(position) p: vec4<f32>,
                @location(1) @interpolate(linear) a: vec2<f32>,
                @location(10) @interpolate(linear, centroid) b: f32,
                @location(2) c: f32,
            }
            @vertex fn vs(@location(0) p: vec4<f32>) -> V { return V(p, p.xy, p.z, p.w); }
            @fragment fn fs(v: V) -> @location(0) vec4<f32> { return vec4<f32>(v.a, v.b, v.c); }";
        let write = |entry: &str, stage| {
            let module = ShaderModule::from_wgsl(wgsl, entry, stage).expect("validates");
            write_glsl(&module, GlslSettings::default())
                .expect("writes")
                .0
        };
        let vs = write("vs", ShaderStage::Vertex);
        for line in [
            "smooth out vec2 _vs2fs_location1;",
            "smooth out vec2 _wc_linear1;",
            "smooth centroid out float _wc_linear10;",
            "centroid out float _wc_linear_w_centroid;",
            "    _wc_linear1 = _vs2fs_location1 * gl_Position.w;",
            "    _wc_linear10 = _vs2fs_location10 * gl_Position.w;",
            "    _wc_linear_w_centroid = gl_Position.w;",
        ] {
            assert!(vs.lines().any(|l| l == line), "{line} in\n{vs}");
        }
        assert!(!vs.contains("_wc_linear2"), "{vs}");
        let fs = write("fs", ShaderStage::Fragment);
        assert!(!fs.contains("_vs2fs_location1;"), "{fs}");
        assert!(!fs.contains("_vs2fs_location10"), "{fs}");
        for text in [
            "smooth in vec2 _wc_linear1;",
            "smooth centroid in float _wc_linear10;",
            "centroid in float _wc_linear_w_centroid;",
            "(_wc_linear1 * gl_FragCoord.w)",
            "(_wc_linear10 / _wc_linear_w_centroid)",
            "_vs2fs_location2",
        ] {
            assert!(fs.contains(text), "{text} in\n{fs}");
        }
    }

    /// Of four linear values, one at the pixel's centre, two at the covered part's and one at each sample, each is carried beside itself and
    /// divided by the w of its own place, which is carried once.
    #[test]
    fn four_linear_values_are_each_carried_with_the_w_of_their_place() {
        let wgsl = "
            struct V {
                @builtin(position) p: vec4<f32>,
                @location(0) @interpolate(linear) a: f32,
                @location(1) @interpolate(linear, centroid) b: f32,
                @location(2) @interpolate(linear, centroid) c: f32,
                @location(3) @interpolate(linear, sample) d: f32,
            }
            @vertex fn vs(@location(0) p: vec4<f32>) -> V { return V(p, p.x, p.y, p.z, p.w); }
            @fragment fn fs(v: V) -> @location(0) vec4<f32> { return vec4<f32>(v.a, v.b, v.c, v.d); }";
        let write = |entry: &str, stage| {
            let module = module_of(wgsl, entry, stage);
            write_glsl(&module, GlslSettings::default())
                .expect("writes")
                .0
        };
        let (vs, fs) = (
            write("vs", ShaderStage::Vertex),
            write("fs", ShaderStage::Fragment),
        );
        let lines = |text: &str, line: &str| text.lines().filter(|l| l.trim() == line).count();
        for (location, place) in [(0, ""), (1, "centroid"), (2, "centroid"), (3, "sample")] {
            let carried =
                format!("_wc_linear{location} = _vs2fs_location{location} * gl_Position.w;");
            assert_eq!(lines(&vs, &carried), 1, "{carried} in\n{vs}");
            let divided = match place {
                "" => format!("(_wc_linear{location} * gl_FragCoord.w)"),
                place => format!("(_wc_linear{location} / _wc_linear_w_{place})"),
            };
            assert_eq!(fs.matches(&divided).count(), 1, "{divided} in\n{fs}");
            assert!(!fs.contains(&format!("_vs2fs_location{location}")), "{fs}");
        }
        for place in ["centroid", "sample"] {
            let given = format!("_wc_linear_w_{place} = gl_Position.w;");
            assert_eq!(lines(&vs, &given), 1, "{given} in\n{vs}");
            for (text, way) in [(&vs, "out"), (&fs, "in")] {
                let declared = format!("{place} {way} float _wc_linear_w_{place};");
                assert_eq!(lines(text, &declared), 1, "{declared} in\n{text}");
            }
        }
    }

    /// Of three entry points in one module each is known by what it reads itself: its uniform buffers, the features it needs and the
    /// textures it samples through two samplers.
    #[test]
    fn each_of_three_entry_points_reads_its_own() {
        let wgsl = "
            @group(0) @binding(0) var<uniform> a: vec4<f32>;
            @group(0) @binding(1) var<uniform> b: vec4<f32>;
            @group(0) @binding(2) var<uniform> c: vec4<f32>;
            @group(0) @binding(16) var s: sampler;
            @group(0) @binding(17) var r: sampler;
            @group(0) @binding(32) var t: texture_2d<f32>;
            @group(0) @binding(33) var m: texture_multisampled_2d<f32>;
            @fragment fn none() -> @location(0) vec4<f32> { return vec4<f32>(1.0); }
            @fragment fn one() -> @location(0) vec4<f32> { return a + textureSampleLevel(t, s, a.xy, 0.0); }
            @fragment fn three() -> @location(0) vec4<f32> {
                return a + b + c + textureLoad(m, vec2<i32>(0), 0)
                    + textureSampleLevel(t, s, a.xy, 0.0) + textureSampleLevel(t, r, a.xy, 0.0);
            }";
        for (entry, blocks, needed, samplers) in [
            ("none", 0, Features::empty(), &[][..]),
            ("one", 1, Features::empty(), &[16]),
            ("three", 3, Features::MULTISAMPLE_READ, &[16, 17]),
        ] {
            let module = module_of(wgsl, entry, ShaderStage::Fragment);
            assert_eq!(uniform_blocks(&module), blocks, "{entry}");
            assert_eq!(needs(&module), needed, "{entry}");
            let text = write(&module, GlslSettings::default());
            let text = text.unwrap_or_else(|e| panic!("{entry}: {} {}", e.why, e.log));
            let of_t = text.textures.iter().filter(|c| c.texture == (0, 32));
            let mut through: Vec<u32> = of_t.filter_map(|c| c.sampler).map(|(_, s)| s).collect();
            through.sort_unstable();
            assert_eq!(through, samplers, "{entry}");
        }
    }

    /// A value of any place among a program's is known by its need: the third given as well as the first.
    #[test]
    fn each_of_three_values_tells_its_need() {
        for at in 0..3 {
            let values: String = (0..3)
                .map(|n| match n == at {
                    true => format!("@location({n}) @interpolate(perspective, sample) v{n}: f32, "),
                    false => format!("@location({n}) v{n}: f32, "),
                })
                .collect();
            let wgsl = format!(
                "@fragment fn fs({values}) -> @location(0) vec4<f32> {{ return vec4<f32>(v0, v1, v2, 1.0); }}"
            );
            let module = module_of(&wgsl, "fs", ShaderStage::Fragment);
            assert_eq!(needs(&module), Features::SAMPLE_SHADING, "value {at}");
        }
    }

    /// A copy of a texture read through a second sampler names its own texture where two others were copied before it.
    #[test]
    fn a_third_textures_second_sampler_names_its_own() {
        let names = ["a", "b", "c"];
        for twice in 0..3u32 {
            let declared: String = names
                .iter()
                .zip(32..)
                .map(|(name, at)| {
                    format!("@group(0) @binding({at}) var {name}: texture_depth_2d;\n")
                })
                .collect();
            let read: String = names
                .iter()
                .map(|n| format!(" + textureSampleCompare({n}, k, p.xy, 0.5) + textureSampleLevel({n}, s, p.xy, 0)"))
                .collect();
            let own = names[twice as usize];
            let wgsl = format!(
                "@group(0) @binding(16) var s: sampler;
                @group(0) @binding(17) var r: sampler;
                @group(0) @binding(18) var k: sampler_comparison;
                {declared}@fragment fn fs(@builtin(position) p: vec4<f32>) -> @location(0) vec4<f32> {{
                    return vec4<f32>(0.0{read} + textureSampleLevel({own}, r, p.xy, 0));
                }}"
            );
            let module = module_of(&wgsl, "fs", ShaderStage::Fragment);
            let text = write(&module, GlslSettings::default());
            let text = text.unwrap_or_else(|e| panic!("{own}: {} {}", e.why, e.log));
            let through_r: Vec<Slot> = text
                .textures
                .iter()
                .filter(|t| t.sampler == Some((0, 17)))
                .map(|t| t.texture)
                .collect();
            assert_eq!(through_r, [(0, 32 + twice)], "{own}: {:?}", text.textures);
        }
    }

    /// A module is written as it is alone, whatever modules were written before it: each through what is kept from none.
    #[test]
    fn each_module_is_written_as_if_alone() {
        let linear = |name: &str, how: &str| {
            format!(
                "struct V {{ @builtin(position) p: vec4<f32>, @location(0) @interpolate({how}) v: vec2<f32> }}
                @vertex fn {name}_v(@location(0) p: vec4<f32>) -> V {{ return V(p, p.xy); }}
                @fragment fn {name}_f(v: V) -> @location(0) vec4<f32> {{ return v.v.xyxy; }}"
            )
        };
        let depth = |kind: &str, at: u32, place: &str| {
            format!(
                "@group(0) @binding(16) var s: sampler;
                @group(0) @binding(17) var r: sampler;
                @group(0) @binding({at}) var t: {kind};
                @fragment fn reads(@builtin(position) p: vec4<f32>) -> @location(0) vec4<f32> {{
                    return vec4<f32>(textureSampleLevel(t, s, p.xy{place}, 0) + textureSampleLevel(t, r, p.yx{place}, 0));
                }}"
            )
        };
        let (flat, varied) = (linear("a", "linear"), linear("b", "linear, sample"));
        let (one, two) = (
            depth("texture_depth_2d", 32, ""),
            depth("texture_depth_2d_array", 37, ", i32(p.z)"),
        );
        let sampled = "@group(0) @binding(16) var s: sampler;
            @group(0) @binding(17) var r: sampler;
            @group(0) @binding(33) var t: texture_3d<f32>;
            fn turned(v: vec3<f32>) -> vec3<f32> { return v.zxy * 0.5 + sin(v); }
            @fragment fn volume(@builtin(position) p: vec4<f32>) -> @location(0) vec4<f32> {
                let at = turned(turned(p.xyz));
                return textureSampleLevel(t, s, at, 0.0) * textureSampleLevel(t, r, at.yxz, 1.0) + vec4<f32>(at, 1.0);
            }";
        let all: Vec<(String, &str, ShaderStage)> = vec![
            (flat.clone(), "a_f", ShaderStage::Fragment),
            (varied.clone(), "b_f", ShaderStage::Fragment),
            (flat, "a_v", ShaderStage::Vertex),
            (one, "reads", ShaderStage::Fragment),
            (varied, "b_v", ShaderStage::Vertex),
            (sampled.into(), "volume", ShaderStage::Fragment),
            (two, "reads", ShaderStage::Fragment),
        ];
        let written = |(wgsl, entry, stage): &(String, &str, ShaderStage)| {
            let module = module_of(wgsl, entry, *stage);
            let text = write(&module, GlslSettings::default());
            let text = text.unwrap_or_else(|e| panic!("{entry}: {} {}", e.why, e.log));
            (text.source.clone(), format!("{:?}", text.textures))
        };
        let alone: Vec<_> = std::thread::scope(|scope| {
            let each = all.iter().map(|one| scope.spawn(|| written(one)));
            let each: Vec<_> = each.collect();
            each.into_iter()
                .map(|made| made.join().expect("written"))
                .collect()
        });
        for (one, alone) in all.iter().zip(&alone).chain(all.iter().zip(&alone).rev()) {
            assert_eq!(&written(one), alone, "{}", one.1);
        }
    }

    /// What naga or the back end says of a module it cannot write is of that module, whatever was said of one before.
    #[test]
    fn each_module_that_cannot_be_written_says_why() {
        let named = |entry: &str| ShaderModule {
            entry_point: entry.into(),
            ..module_of(
                "@fragment fn fs() -> @location(0) vec4<f32> { return vec4<f32>(1.0); }",
                "fs",
                ShaderStage::Fragment,
            )
        };
        let mut twice = module_of(
            "struct V { @builtin(position) p: vec4<f32>, @location(0) @interpolate(linear) v: vec4<f32> }
            @fragment fn fs(v: V) -> @location(0) vec4<f32> { return v.v; }",
            "fs",
            ShaderStage::Fragment,
        );
        let structs = twice.module.types.iter().map(|(_, t)| t.clone());
        let structs = structs.filter(|t| matches!(t.inner, naga::TypeInner::Struct { .. }));
        let [mut plain] = structs.collect::<Vec<_>>().try_into().expect("one struct");
        if let naga::TypeInner::Struct { members, .. } = &mut plain.inner {
            for member in members {
                if let Some(naga::Binding::Location { interpolation, .. }) = &mut member.binding {
                    *interpolation = Some(naga::Interpolation::Perspective);
                }
            }
        }
        twice.module.types.insert(plain, naga::Span::UNDEFINED);
        let said =
            |module: &ShaderModule| write(module, GlslSettings::default()).err().map(|e| e.log);
        let unfound = "The requested entry point couldn't be found";
        for _ in 0..2 {
            assert_eq!(said(&named("absent")).as_deref(), Some(unfound));
            assert_eq!(said(&twice).as_deref(), Some(PLAIN_STRUCT_EXISTS));
        }
    }

    /// With `flip_y` a vertex program negates y right after each write of `gl_Position`, so row 0
    /// is the top of the picture under GL's lower-left origin; without it, and in a fragment
    /// program, nothing is added.
    #[test]
    fn vertex_programs_negate_y_where_asked() {
        let wgsl = "
            @vertex fn vs(@location(0) p: vec4<f32>) -> @builtin(position) vec4<f32> { return p; }
            @fragment fn fs(@builtin(position) p: vec4<f32>) -> @location(0) vec4<f32> { return p; }";
        let flip = "gl_Position.y = -gl_Position.y;";
        let write = |entry: &str, stage, flip_y| {
            let module = ShaderModule::from_wgsl(wgsl, entry, stage).expect("validates");
            let settings = GlslSettings {
                flip_y,
                noperspective: false,
            };
            write_glsl(&module, settings).expect("writes").0
        };
        let vs = write("vs", ShaderStage::Vertex, true);
        let at = vs
            .lines()
            .position(|l| l.trim_start().starts_with("gl_Position = "))
            .expect("a write of gl_Position");
        assert_eq!(
            vs.lines().nth(at + 1).map(str::trim_start),
            Some(flip),
            "{vs}"
        );
        assert!(!write("vs", ShaderStage::Vertex, false).contains(flip));
        assert!(!write("fs", ShaderStage::Fragment, true).contains(flip));
    }

    /// The size and the load twin of a sampler are declared beside its uniform declaration alone,
    /// and its sizes and loads follow the dimension declared there: a struct member of the same name
    /// and another sampler's declaration are left as they are.
    #[test]
    fn sizes_and_loads_follow_the_uniform_declaration() {
        let source = "struct S {\n    highp vec4 t;\n};\nuniform highp sampler3D other;\n\
                      uniform highp sampler2DArray t;\n\
                      void main() { ivec3 s = textureSize(t, 1); vec4 v = texelFetch(t, ivec3(0), 1); }\n";
        let (out, twins) = loads_through_twins(sizes_from_uniforms(source.into(), &["t"]), &["t"]);
        let lines: Vec<&str> = out.lines().collect();
        assert_eq!(
            lines[..5],
            source.lines().take(5).collect::<Vec<_>>()[..],
            "{out}"
        );
        assert_eq!(lines[5], "uniform highp sampler2DArray t_load;", "{out}");
        assert!(lines.contains(&"uniform highp ivec3 t_size;"), "{out}");
        assert_eq!(out.matches("t_size;").count(), 1, "{out}");
        assert_eq!(out.matches(" t_load;").count(), 1, "{out}");
        assert!(
            lines.contains(&"uniform highp sampler2DArray t_load;"),
            "{out}"
        );
        assert!(out.contains("_wc_size_array(t_size, 1)"), "{out}");
        assert!(out.contains("_wc_load(t_load, ivec3(0), 1)"), "{out}");
        assert_eq!(twins, [("t_load".to_string(), "t".to_string())]);
    }

    /// A fragment program reads a linear value only by its whole name (GLSL ES 3.00, section 3.7):
    /// a name holding it after or before an underscore is another name, left as it is.
    #[test]
    fn linear_values_are_read_only_by_their_whole_name() {
        let source = format!(
            "smooth in vec2 {VARYING}1;\n{MAIN}\n    a = {VARYING}1 + q_{VARYING}1 + {VARYING}1_q;\n}}\n"
        );
        let linear = [Qualified {
            location: 1,
            linear: true,
            sampling: None,
        }];
        let out = linear_by_w(source, naga::ShaderStage::Fragment, &linear);
        let body = out
            .lines()
            .find(|l| l.starts_with("    a = "))
            .expect("the read");
        assert_eq!(
            body,
            format!("    a = ({CARRIED}1 * gl_FragCoord.w) + q_{VARYING}1 + {VARYING}1_q;")
        );
    }

    /// Linear values interpolated at the centroid, and those at the sample, are each divided by one w beside them: it is
    /// declared once a place, whatever the order the values come in.
    #[test]
    fn linear_values_of_one_place_share_its_w() {
        let sampled = |location, sampling| Qualified {
            location,
            linear: true,
            sampling: Some(sampling),
        };
        use naga::Sampling::{Centroid, Sample};
        let linear = [
            sampled(1, Centroid),
            sampled(2, Sample),
            sampled(3, Centroid),
        ];
        for (stage, direction) in [
            (naga::ShaderStage::Vertex, OUT),
            (naga::ShaderStage::Fragment, IN),
        ] {
            let declared =
                |q: &Qualified| format!("smooth {direction} float {VARYING}{};\n", q.location);
            let source: String = linear.iter().map(declared).collect();
            let out = linear_by_w(format!("{source}{MAIN}\n}}\n"), stage, &linear);
            for place in ["centroid", "sample"] {
                let w = format!("{place} {direction} float {CARRIED_W}{place};");
                assert_eq!(out.matches(&w).count(), 1, "{w} in {out}");
            }
        }
    }

    /// With NV_shader_noperspective_interpolation linear values are declared `noperspective` and
    /// read as they are; values sampled per sample are declared `sample` on both sides, under
    /// their directives, carried times w beside a per-sample w where they are linear too.
    #[test]
    fn linear_and_per_sample_values_take_their_qualifiers() {
        let wgsl = "
            struct V {
                @builtin(position) p: vec4<f32>,
                @location(1) @interpolate(linear) a: vec2<f32>,
                @location(3) @interpolate(perspective, sample) b: f32,
                @location(4) @interpolate(linear, sample) c: f32,
            }
            @vertex fn vs(@location(0) p: vec4<f32>) -> V { return V(p, p.xy, p.z, p.w); }
            @fragment fn fs(v: V) -> @location(0) vec4<f32> { return vec4<f32>(v.a, v.b, v.c); }";
        let parsed = naga::front::wgsl::parse_str(wgsl).expect("parses");
        let info = naga::valid::Validator::new(
            naga::valid::ValidationFlags::all(),
            naga::valid::Capabilities::all(),
        )
        .validate(&parsed)
        .expect("validates");
        let write = |entry: &str, stage, noperspective| {
            let module = ShaderModule {
                module: parsed.clone(),
                info: info.clone(),
                entry_point: entry.into(),
                stage,
                key: [0; 32],
            };
            let settings = GlslSettings {
                flip_y: false,
                noperspective,
            };
            write_glsl(&module, settings).expect("writes").0
        };
        let sample = format!("#extension {SAMPLE_QUALIFIER_EXTENSION} : require");
        let linear = format!("#extension {NOPERSPECTIVE_EXTENSION} : require");
        let vs = write("vs", ShaderStage::Vertex, true);
        for line in [
            sample.as_str(),
            linear.as_str(),
            "noperspective out vec2 _vs2fs_location1;",
            "smooth sample out float _vs2fs_location3;",
            "noperspective sample out float _vs2fs_location4;",
        ] {
            assert!(vs.lines().any(|l| l == line), "{line} in\n{vs}");
        }
        assert!(!vs.contains(CARRIED), "{vs}");
        let fs = write("fs", ShaderStage::Fragment, true);
        for line in [
            "noperspective in vec2 _vs2fs_location1;",
            "smooth sample in float _vs2fs_location3;",
            "noperspective sample in float _vs2fs_location4;",
        ] {
            assert!(fs.lines().any(|l| l == line), "{line} in\n{fs}");
        }
        let fs = write("fs", ShaderStage::Fragment, false);
        assert!(!fs.contains(&linear), "{fs}");
        for text in [
            "smooth sample in float _wc_linear4;",
            "sample in float _wc_linear_w_sample;",
            "(_wc_linear4 / _wc_linear_w_sample)",
            "(_wc_linear1 * gl_FragCoord.w)",
        ] {
            assert!(fs.contains(text), "{text} in\n{fs}");
        }
    }

    /// Floats from bits and negative zero literals read their bits through the uniform zero;
    /// global constants and other numbers stay.
    #[test]
    fn float_bits_are_kept_from_folding() {
        let source = "#version 300 es\nprecision highp float;\nconst float k = -0.0;\n\
                      void main() { a = uintBitsToFloat(uvec4(1u)); b = intBitsToFloat(i); \
                      c = vec2(-0.0, -0.05); d = myuintBitsToFloat(x); e = 1e-0; }\n";
        let out = opaque_float_bits(source.into());
        let main = &out[out.find("void main").expect("main")..];
        assert_eq!(
            main,
            "void main() { a = _wc_from_bits(uvec4(1u)); b = _wc_from_int_bits(i); \
             c = vec2(_wc_from_bits(0x80000000u), -0.05); d = myuintBitsToFloat(x); e = 1e-0; }\n"
        );
        assert!(out.contains("const float k = -0.0;"), "{out}");
        assert!(out.contains("uniform highp uint _wc_zero;"), "{out}");
        assert!(
            out.contains("vec4 _wc_from_bits(uvec4 v) { return uintBitsToFloat(v | _wc_zero); }"),
            "{out}"
        );
        let plain = "#version 300 es\nvoid main() { a = 1.0 - 0.0; }\n";
        assert_eq!(opaque_float_bits(plain.into()), plain);
        // Only whole tokens (GLSL ES 3.00, section 3.6): `-0.0` with an exponent after it is
        // another literal, `2.-0.0` is 2.0 minus 0.0, and a name may hold `uintBitsToFloat`
        // after an underscore.
        for kept in [
            "void main() { a = -0.0e1; }\n",
            "void main() { a = -0.0E1; }\n",
            "void main() { a = 2.-0.0; }\n",
            "void main() { a = my_uintBitsToFloat(x); }\n",
            "void main() { a = my_intBitsToFloat(x); }\n",
        ] {
            assert_eq!(opaque_float_bits(kept.into()), kept);
        }
    }

    #[test]
    fn gathers_name_their_whole_first_argument() {
        let source = "#version 300 es\nvoid main() { v = textureGather(s[f(1, 2)], p, 0); \
                      w = textureGatherOffset(t, q, ivec2(1, 0), 2); }\n";
        let out = gathers_by_samples(source.into());
        assert!(
            out.contains("_wc_gather(s[f(1, 2)], textureSize(s[f(1, 2)], 0), p, 0)"),
            "{out}"
        );
        assert!(
            out.contains("_wc_gather_offset(t, textureSize(t, 0), q, ivec2(1, 0), 2)"),
            "{out}"
        );
        // A longer name that starts like the gather's is left as it is, the gather after it taken.
        let source =
            "#version 300 es\nvoid main() { textureGathers(1); v = textureGather(t, p, 0); }\n";
        let out = gathers_by_samples(source.into());
        let taken = "{ textureGathers(1); v = _wc_gather(t, textureSize(t, 0), p, 0); }";
        assert!(out.contains(taken), "{out}");
    }

    /// One expression of a texture sampled through two samplers, as naga's SPIR-V reader leaves a
    /// texture DXIL loads once (`ps_pairs` of the shaders crate's tests/linux), and a second texture
    /// through the first sampler: the program writes, and its combined samplers pair the texture
    /// with each of its samplers and the second texture with the first, each naming its own slots.
    #[test]
    fn one_texture_expression_is_sampled_through_two_samplers() {
        let wgsl = "
            @group(0) @binding(16) var a: sampler;
            @group(0) @binding(17) var b: sampler;
            @group(0) @binding(32) var t: texture_2d<f32>;
            @group(0) @binding(33) var u: texture_2d<f32>;
            @fragment fn fs(@builtin(position) p: vec4<f32>) -> @location(0) vec4<f32> {
                return textureSample(t, a, p.xy) + textureSample(u, a, p.xy) + textureSample(t, b, p.zw);
            }";
        let mut module =
            ShaderModule::from_wgsl(wgsl, "fs", ShaderStage::Fragment).expect("validates");
        // The samples of `t` take one expression of it: the first's.
        let t = module
            .module
            .global_variables
            .iter()
            .find(|(_, g)| g.name.as_deref() == Some("t"))
            .map(|(h, _)| h)
            .expect("t");
        let f = &mut module.module.entry_points[0].function;
        let ts: Vec<_> = f
            .expressions
            .iter()
            .filter(|(_, e)| matches!(e, naga::Expression::GlobalVariable(g) if *g == t))
            .map(|(h, _)| h)
            .collect();
        assert_eq!(ts.len(), 2, "the WGSL reader names t once a sample");
        for (_, e) in f.expressions.iter_mut() {
            if let naga::Expression::ImageSample { image, .. } = e
                && *image == ts[1]
            {
                *image = ts[0];
            }
        }
        module.info = naga::valid::Validator::new(
            naga::valid::ValidationFlags::all(),
            naga::valid::Capabilities::empty(),
        )
        .validate(&module.module)
        .expect("validates with one expression of t");
        let text = write(&module, GlslSettings::default()).expect("writes");
        let mut pairs: Vec<(Slot, Option<Slot>)> = text
            .textures
            .iter()
            .map(|c| (c.texture, c.sampler))
            .collect();
        pairs.sort();
        assert_eq!(
            pairs,
            [
                ((0, 32), Some((0, 16))),
                ((0, 32), Some((0, 17))),
                ((0, 33), Some((0, 16)))
            ],
            "{}",
            text.source
        );
    }

    /// A texture sampled three times through a sampler it does not keep (twice from one expression
    /// of it, once from another), and a second texture sampled twice so: each pair of a texture and
    /// a sampler takes one copy however many samples it has, so two copies at the first free
    /// bindings, and the program's combined samplers are the four pairs once each.
    #[test]
    fn one_copy_serves_every_sample_of_a_texture_through_a_sampler() {
        let wgsl = "
            @group(0) @binding(16) var a: sampler;
            @group(0) @binding(17) var b: sampler;
            @group(0) @binding(32) var t: texture_2d<f32>;
            @group(0) @binding(33) var u: texture_2d<f32>;
            @fragment fn fs(@builtin(position) p: vec4<f32>) -> @location(0) vec4<f32> {
                let x = textureSample(t, b, p.xy) + textureSample(t, b, p.zw);
                let y = textureSample(u, b, p.xy) + textureSample(u, b, p.yx);
                return textureSample(t, a, p.xy) + textureSample(u, a, p.xy) + x + y
                    + textureSample(t, b, p.wz);
            }";
        let mut module =
            ShaderModule::from_wgsl(wgsl, "fs", ShaderStage::Fragment).expect("validates");
        // The first two samples of `t` through `b` take one expression of it.
        let t = module
            .module
            .global_variables
            .iter()
            .find(|(_, g)| g.name.as_deref() == Some("t"))
            .map(|(h, _)| h)
            .expect("t");
        let f = &mut module.module.entry_points[0].function;
        let ts: Vec<_> = f
            .expressions
            .iter()
            .filter(|(_, e)| matches!(e, naga::Expression::GlobalVariable(g) if *g == t))
            .map(|(h, _)| h)
            .collect();
        assert_eq!(ts.len(), 4, "the WGSL reader names t once a sample");
        for (_, e) in f.expressions.iter_mut() {
            if let naga::Expression::ImageSample { image, .. } = e
                && *image == ts[1]
            {
                *image = ts[0];
            }
        }
        module.info = naga::valid::Validator::new(
            naga::valid::ValidationFlags::all(),
            naga::valid::Capabilities::empty(),
        )
        .validate(&module.module)
        .expect("validates with one expression of t for two samples");
        let copies = split_samplers(&module).map(|s| s.expect("splits").1);
        assert_eq!(copies, Ok(vec![((0, 34), (0, 32)), ((0, 35), (0, 33))]));
        let text = write(&module, GlslSettings::default()).expect("writes");
        let mut pairs: Vec<(Slot, Option<Slot>)> = text
            .textures
            .iter()
            .map(|c| (c.texture, c.sampler))
            .collect();
        pairs.sort();
        assert_eq!(
            pairs,
            [
                ((0, 32), Some((0, 16))),
                ((0, 32), Some((0, 17))),
                ((0, 33), Some((0, 16))),
                ((0, 33), Some((0, 17)))
            ],
            "{}",
            text.source
        );
    }

    /// The first free binding is one past the highest binding of any variable, whatever its kind
    /// and group: one past a lone variable at binding 0, and past a uniform buffer bound above every
    /// texture.
    #[test]
    fn the_first_free_binding_is_past_every_variable() {
        let lone = "@group(0) @binding(0) var t: texture_2d<f32>;\n\
                    @fragment fn main() -> @location(0) vec4<f32> { return textureLoad(t, vec2(0), 0); }";
        let m = module_of(lone, "main", ShaderStage::Fragment);
        assert_eq!(first_free_binding(&m.module), Ok(1));
        let above = "struct U { v: vec4<f32> }\n\
                     @group(1) @binding(40) var<uniform> u: U;\n\
                     @group(0) @binding(32) var t: texture_2d<f32>;\n\
                     @fragment fn main() -> @location(0) vec4<f32> { return textureLoad(t, vec2(0), 0) + u.v; }";
        let m = module_of(above, "main", ShaderStage::Fragment);
        assert_eq!(first_free_binding(&m.module), Ok(41));
        let last = "@group(0) @binding(4294967295) var t: texture_2d<f32>;\n\
                    @fragment fn main() -> @location(0) vec4<f32> { return textureLoad(t, vec2(0), 0); }";
        let m = module_of(last, "main", ShaderStage::Fragment);
        assert!(first_free_binding(&m.module).is_err());
    }

    /// A program's own functions follow the plain depth reads' helpers, and every call of them moves
    /// with them, in whatever block it is made: a call in one of those functions, in a block, in each arm of
    /// an if, in a switch's case and in a loop's body and continuing. A call left behind would name a helper, whose
    /// arguments it does not give, and the module would not validate.
    #[test]
    fn calls_in_every_kind_of_block_follow_the_functions_they_call() {
        let wgsl = "
            @group(0) @binding(1) var t: texture_depth_2d;
            fn quarter() -> f32 { return 0.25; }
            fn half() -> f32 { return quarter() * 2.0; }
            @fragment fn fs(@builtin(position) p: vec4<f32>) -> @location(0) vec4<f32> {
                var sum = textureLoad(t, vec2<i32>(p.xy), 0);
                {
                    sum += half();
                }
                if (p.x > 1.0) {
                    sum += half();
                } else {
                    sum -= half();
                }
                switch (i32(p.y)) {
                    case 0: { sum += half(); }
                    default: { sum -= half(); }
                }
                loop {
                    sum += half();
                    continuing {
                        sum -= half();
                        break if sum > 2.0;
                    }
                }
                return vec4<f32>(sum);
            }";
        let module = ShaderModule::from_wgsl(wgsl, "fs", ShaderStage::Fragment).expect("validates");
        let (plain, own) = plain_depth_reads(&module)
            .expect("rewrites into a module that validates")
            .expect("reads plainly");
        assert_eq!(own, [((0, 2), (0, 1))]);
        let calls: Vec<String> = plain
            .module
            .functions
            .iter()
            .map(|(_, f)| f.name.clone().unwrap_or_default())
            .collect();
        assert_eq!(calls.last().map(String::as_str), Some("half"), "{calls:?}");
    }

    /// A plain depth read's offset is copied into its helper whole where it is a constant or a zero
    /// value, and component by component where it is built of literals.
    #[test]
    fn a_plain_depth_reads_offset_of_any_constant_form_is_copied() {
        let wgsl = "
            const OFF = vec2<i32>(1, -1);
            @group(0) @binding(0) var s: sampler;
            @group(0) @binding(1) var t: texture_depth_2d;
            @fragment fn fs(@builtin(position) p: vec4<f32>) -> @location(0) vec4<f32> {
                let named = textureSampleLevel(t, s, p.xy, 0, OFF);
                let zero = textureSampleLevel(t, s, p.xy, 0, vec2<i32>());
                let built = textureSampleLevel(t, s, p.xy, 0, vec2<i32>(2, 3));
                return vec4<f32>(named, zero, built, 1.0);
            }";
        let module = ShaderModule::from_wgsl(wgsl, "fs", ShaderStage::Fragment).expect("validates");
        let (plain, own) = plain_depth_reads(&module)
            .expect("rewrites into a module that validates")
            .expect("reads plainly");
        assert_eq!(own, [((0, 2), (0, 1))]);
        assert_eq!(plain.module.functions.len(), 3);
        // Each offset built of numbers is emitted before the read that takes it, as naga asks of a value a program builds.
        let mut built = 0;
        for (_, f) in plain.module.functions.iter() {
            let emits = |at: naga::Handle<naga::Expression>| {
                let in_range = |s: &naga::Statement| match s {
                    naga::Statement::Emit(r) => r.index_range().contains(&(at.index() as u32)),
                    _ => false,
                };
                f.body.iter().any(in_range)
            };
            for (at, e) in f.expressions.iter() {
                if matches!(e, naga::Expression::Compose { .. }) {
                    assert!(emits(at), "{at:?}");
                    built += 1;
                }
            }
        }
        assert_eq!(built, 1);
    }

    /// Without `noperspective`, a fragment program reads each linear value through its carrier
    /// alone: the value's declaration becomes the carrier's, with the same qualifiers.
    #[test]
    fn a_linear_values_declaration_becomes_its_carriers() {
        let wgsl = "
            @fragment fn fs(@location(3) @interpolate(linear) v: vec4<f32>) -> @location(0) vec4<f32> {
                return v;
            }";
        let module = module_of(wgsl, "fs", ShaderStage::Fragment);
        let (glsl, _, _) = write_glsl(&module, GlslSettings::default()).expect("writes");
        let declarations: Vec<&str> = glsl
            .lines()
            .filter(|l| {
                l.ends_with(&format!(" {VARYING}3;")) || l.ends_with(&format!(" {CARRIED}3;"))
            })
            .collect();
        assert_eq!(
            declarations,
            [format!("smooth in vec4 {CARRIED}3;")],
            "{glsl}"
        );
    }

    /// A call is put where its result was emitted, and nowhere where nothing emits it.
    #[test]
    fn a_call_whose_result_nothing_emits_is_put_nowhere() {
        let mut values = naga::Arena::new();
        let value = naga::Expression::Literal(naga::Literal::U32(1));
        let handles = [(); 3].map(|()| values.append(value.clone(), naga::Span::UNDEFINED));
        let emit = |i: usize| {
            let range = naga::Range::new_from_bounds(handles[i], handles[i]);
            (naga::Statement::Emit(range), naga::Span::UNDEFINED)
        };
        let of = |statements| naga::Block::from_vec(statements);
        let inner = naga::Statement::Block(of(vec![emit(1).0]));
        let mut block = naga::Block::new();
        block.push(inner, naga::Span::UNDEFINED);
        for (at, put) in [(2, false), (1, true)] {
            let call = naga::Statement::Kill;
            assert_eq!(call_in_place(&mut block, handles[at], &handles, call), put);
        }
        let inner = match block.iter().next() {
            Some(naga::Statement::Block(inner)) => inner.iter().collect::<Vec<_>>(),
            other => panic!("{other:?}"),
        };
        assert!(inner.iter().any(|s| matches!(s, naga::Statement::Kill)));
    }

    /// A struct of linear values whose plain form the module holds as another type is refused by name, as naga holds each
    /// type once.
    #[test]
    fn a_struct_there_plainly_too_is_refused() {
        let wgsl = "
            struct V { @builtin(position) p: vec4<f32>, @location(0) @interpolate(linear) v: vec4<f32> }
            @fragment fn fs(v: V) -> @location(0) vec4<f32> { return v.v; }";
        let mut module = module_of(wgsl, "fs", ShaderStage::Fragment);
        assert!(qualifiers_removed(&module).is_ok());
        let structs = module.module.types.iter().map(|(_, t)| t.clone());
        let structs = structs.filter(|t| matches!(t.inner, naga::TypeInner::Struct { .. }));
        let [mut plain] = structs.collect::<Vec<_>>().try_into().expect("one struct");
        if let naga::TypeInner::Struct { members, .. } = &mut plain.inner {
            for member in members {
                if let Some(naga::Binding::Location { interpolation, .. }) = &mut member.binding {
                    *interpolation = Some(naga::Interpolation::Perspective);
                }
            }
        }
        module.module.types.insert(plain, naga::Span::UNDEFINED);
        let refused = qualifiers_removed(&module).err();
        assert_eq!(refused.as_deref(), Some(PLAIN_STRUCT_EXISTS));
    }

    /// A plain depth read in a switch's case is called there, where it was emitted, the switch inside
    /// an `if`.
    #[test]
    fn a_plain_depth_read_in_a_switch_case_is_called_in_it() {
        let wgsl = "
            @group(0) @binding(1) var t: texture_depth_2d;
            @fragment fn fs(@builtin(position) p: vec4<f32>) -> @location(0) vec4<f32> {
                var sum = 0.0;
                if (p.x > 1.0) {
                    switch (i32(p.y)) {
                        case 0: { sum += textureLoad(t, vec2<i32>(p.xy), 0); }
                        default: { sum -= 1.0; }
                    }
                }
                return vec4<f32>(sum);
            }";
        let module = ShaderModule::from_wgsl(wgsl, "fs", ShaderStage::Fragment).expect("validates");
        let (plain, own) = plain_depth_reads(&module)
            .expect("rewrites into a module that validates")
            .expect("reads plainly");
        assert_eq!(own, [((0, 2), (0, 1))]);
        let (glsl, _, _) = write_glsl(&plain, GlslSettings::default()).expect("writes");
        assert_eq!(glsl.matches("_wc_plain_depth_").count(), 2, "{glsl}");
    }

    /// The vertex outputs transform feedback writes, in location order, with their size in bytes:
    /// four a 32-bit component, and none for a 16-bit scalar or vector, which it cannot write.
    #[test]
    fn outputs_are_sized_by_what_transform_feedback_writes() {
        let wgsl = "
            enable f16;
            struct Out {
                @builtin(position) p: vec4<f32>,
                @location(2) wide: vec3<f32>,
                @location(0) @interpolate(flat) one: u32,
                @location(1) half: f16,
                @location(3) halves: vec2<f16>,
            }
            @vertex fn vs() -> Out { return Out(vec4<f32>(0.0), vec3<f32>(1.0), 2u, 1.0h, vec2<f16>(1.0h)); }";
        let module = module_of(wgsl, "vs", ShaderStage::Vertex);
        let named = |l: u32| format!("{VARYING}{l}");
        assert_eq!(
            outputs(&module),
            [(named(0), 4), (named(1), 0), (named(2), 12), (named(3), 0)]
        );
    }

    /// A converted vertex attribute declared otherwise than naga writes it is refused (`relink`): a
    /// vertex shader declaring location 0 under another name than naga's, relinked to read that
    /// location as `bgra8unorm` (conversion 1), is refused as Invalid with its reason, before GL is
    /// asked for anything.
    #[test]
    fn a_converted_attribute_not_declared_as_naga_writes_it_is_refused() {
        let b = crate::kept::recorded();
        let text = ShaderText {
            stage: ShaderStage::Vertex,
            textures: Vec::new(),
            blocks: Vec::new(),
            source: "#version 300 es\nlayout(location = 0) in vec4 colour;\nvoid main() {\n    \
                     gl_Position = colour;\n}\n"
                .into(),
            outputs: Vec::new(),
            targets: 0,
            attributes: 1,
            immediates: Vec::new(),
        };
        let vertex = Rc::new(ShaderObj {
            id: 1,
            raw: 0,
            handles: std::cell::Cell::new(1),
            text: Rc::new(text),
        });
        let program = ProgramObj {
            id: 2,
            raw: 0,
            shaders: std::cell::RefCell::new(None),
            stages: (vertex, None),
            captures: Default::default(),
            linked: std::cell::OnceCell::new(),
            handles: std::cell::Cell::new(1),
            capture: None,
            variants: std::cell::RefCell::new(Vec::new()),
        };
        *b.gl.log.borrow_mut() = Some(Vec::new());
        let made = relink(&b.gl, 3, &program, None, 1, b.empty_fragment);
        assert_eq!(
            made.err(),
            Some(GpuError::Invalid(
                "webgl: a converted vertex attribute the program does not read as naga writes it"
            ))
        );
        assert_eq!(b.gl.log.borrow_mut().take(), Some(Vec::new()));
    }

    /// Each texture gathered from has a sampler of level zero beside its own, whichever of the two gathers reads it, and in
    /// whichever order: `a` by both, `b` by the one without an offset, `c` by the other.
    #[test]
    fn each_texture_gathered_from_has_a_sampler_of_level_zero() {
        let source = "uniform highp sampler2D c;
uniform highp sampler2D a;
uniform highp sampler2D b;
void main() {
    x = _wc_gather(a, textureSize(a, 0), p, 1) + _wc_gather(b, textureSize(b, 0), p, 0);
    y = _wc_gather_offset(a, textureSize(a, 0), p, o, 0) + _wc_gather_offset(c, textureSize(c, 0), p, o, 1);
    y = _wc_gather_offset(b, textureSize(b, 0), p, o, 0) + _wc_gather_offset(c, textureSize(c, 0), p, o, 0);
    z = texture(a, p);
}
";
        let (out, level_zero) = gathers_at_level_zero(source.into());
        let want = "uniform highp sampler2D c;
uniform highp sampler2D c_wc_gathered;
uniform highp sampler2D a;
uniform highp sampler2D a_wc_gathered;
uniform highp sampler2D b;
uniform highp sampler2D b_wc_gathered;
void main() {
    x = _wc_gather(a_wc_gathered, textureSize(a_wc_gathered, 0), p, 1) + _wc_gather(b_wc_gathered, textureSize(b_wc_gathered, 0), p, 0);
    y = _wc_gather_offset(a_wc_gathered, textureSize(a_wc_gathered, 0), p, o, 0) + _wc_gather_offset(c_wc_gathered, textureSize(c_wc_gathered, 0), p, o, 1);
    y = _wc_gather_offset(b_wc_gathered, textureSize(b_wc_gathered, 0), p, o, 0) + _wc_gather_offset(c_wc_gathered, textureSize(c_wc_gathered, 0), p, o, 0);
    z = texture(a, p);
}
";
        assert_eq!(out, want);
        let named = ["a", "b", "c"].map(|n| (format!("{n}_wc_gathered"), n.to_string()));
        assert_eq!(level_zero, named);
    }

    /// Each texture's size comes from a uniform of its own by the rule of its dimension, and each one loaded from has a twin
    /// of its own; one only sampled has none.
    #[test]
    fn each_texture_has_its_own_size_and_twin() {
        let source = "uniform highp sampler2D a;
uniform highp isampler2DArray b;
uniform highp sampler3D c;
uniform highp usampler2D d;
uniform highp sampler3D e;
void main() {
    s = textureSize(a, 0); t = textureSize(b, 1); u = textureSize(c, 2);
    v = texelFetch(b, p, 0); w = texelFetch(d, q, 1); x = texture(a, r); y = texelFetch(e, r, 0);
}
";
        let names = ["a", "b", "c", "d", "e"];
        let sized = sizes_from_uniforms(source.into(), &names);
        let declared = |line: &str| line.starts_with("uniform ") || line.starts_with("    ");
        let kept = |text: &str| -> Vec<String> {
            text.lines()
                .filter(|l| declared(l))
                .map(String::from)
                .collect()
        };
        assert_eq!(
            kept(&sized),
            [
                "uniform highp sampler2D a;",
                "uniform highp ivec3 a_size;",
                "uniform highp isampler2DArray b;",
                "uniform highp ivec3 b_size;",
                "uniform highp sampler3D c;",
                "uniform highp ivec3 c_size;",
                "uniform highp usampler2D d;",
                "uniform highp ivec3 d_size;",
                "uniform highp sampler3D e;",
                "uniform highp ivec3 e_size;",
                "    s = _wc_size_2d(a_size, 0); t = _wc_size_array(b_size, 1); u = _wc_size_3d(c_size, 2);",
                "    v = texelFetch(b, p, 0); w = texelFetch(d, q, 1); x = texture(a, r); y = texelFetch(e, r, 0);",
            ]
        );
        let (out, twins) = loads_through_twins(source.into(), &names);
        assert_eq!(
            kept(&out),
            [
                "uniform highp sampler2D a;",
                "uniform highp isampler2DArray b;",
                "uniform highp isampler2DArray b_load;",
                "uniform highp sampler3D c;",
                "uniform highp usampler2D d;",
                "uniform highp usampler2D d_load;",
                "uniform highp sampler3D e;",
                "uniform highp sampler3D e_load;",
                "    s = textureSize(a, 0); t = textureSize(b, 1); u = textureSize(c, 2);",
                "    v = _wc_load(b_load, p, 0); w = _wc_load(d_load, q, 1); x = texture(a, r); y = _wc_load(e_load, r, 0);",
            ]
        );
        assert_eq!(
            twins,
            ["b", "d", "e"].map(|n| (format!("{n}_load"), n.to_string()))
        );
    }

    /// Of three values each is declared by its own qualifiers, whichever is linear and whichever is taken at each sample.
    #[test]
    fn each_value_is_declared_by_its_own_qualifiers() {
        let line = |location, how: &str| format!("{how} vec4 {VARYING}{location};\n");
        for linear in 0..4 {
            for sampled in 0..4 {
                let qualified = [0, 1, 2].map(|n| Qualified {
                    location: n,
                    linear: n == linear,
                    sampling: (n == sampled).then_some(naga::Sampling::Sample),
                });
                let plain: String = (0..3).map(|n| line(n, "smooth in")).collect();
                let source = format!("#version 300 es\n{plain}{MAIN}\n}}\n");
                let mut want = "#version 300 es\n".to_string();
                if sampled < 3 {
                    want += &format!("#extension {SAMPLE_QUALIFIER_EXTENSION} : require\n");
                }
                if linear < 3 {
                    want += &format!("#extension {NOPERSPECTIVE_EXTENSION} : require\n");
                }
                for n in 0..3 {
                    let how = match (n == linear, n == sampled) {
                        (false, false) => "smooth in",
                        (true, false) => "noperspective in",
                        (false, true) => "smooth sample in",
                        (true, true) => "noperspective sample in",
                    };
                    want += &line(n, how);
                }
                want += &format!("{MAIN}\n}}\n");
                assert_eq!(qualifiers_written(source, &qualified, true), want);
            }
        }
    }

    /// A vertex program carries the w of each place its linear values are taken at, at each of its ends.
    #[test]
    fn a_vertex_program_carries_the_w_of_each_place() {
        let of = |location, sampling| Qualified {
            location,
            linear: true,
            sampling: Some(sampling),
        };
        let linear = [
            of(1, naga::Sampling::Sample),
            of(2, naga::Sampling::Centroid),
        ];
        let source = format!(
            "smooth out float {VARYING}1;\nsmooth out float {VARYING}2;\n{MAIN}\n    {RETURN}\n}}\n"
        );
        let out = linear_by_w(source, naga::ShaderStage::Vertex, &linear);
        let want = format!(
            "smooth out float {VARYING}1;
smooth out float {CARRIED}1;
centroid out float {CARRIED_W}centroid;
sample out float {CARRIED_W}sample;
smooth out float {VARYING}2;
smooth out float {CARRIED}2;
{MAIN}
    {CARRIED}1 = {VARYING}1 * gl_Position.w;
    {CARRIED}2 = {VARYING}2 * gl_Position.w;
    {CARRIED_W}centroid = gl_Position.w;
    {CARRIED_W}sample = gl_Position.w;
    {RETURN}
}}
"
        );
        assert_eq!(out, want);
    }

    /// Linear values are found in each argument of a fragment program, one of their own or a structure of several.
    #[test]
    fn linear_values_are_found_in_each_argument() {
        for at in 0..3 {
            let how = |n| if n == at { " @interpolate(linear)" } else { "" };
            let alone = format!(
                "@fragment fn fs(@location(0){} a: f32, @location(1){} b: f32, @location(2){} c: f32)
                    -> @location(0) vec4<f32> {{ return vec4<f32>(a, b, c, 1.0); }}",
                how(0),
                how(1),
                how(2)
            );
            let structs = format!(
                "struct A {{ @location(0){} v: f32 }}
                struct B {{ @location(1){} v: f32 }}
                struct C {{ @location(2){} v: f32 }}
                @fragment fn fs(a: A, b: B, c: C) -> @location(0) vec4<f32> {{ return vec4<f32>(a.v, b.v, c.v, 1.0); }}",
                how(0),
                how(1),
                how(2)
            );
            for wgsl in [alone, structs] {
                let module = module_of(&wgsl, "fs", ShaderStage::Fragment);
                let settings = GlslSettings {
                    flip_y: false,
                    noperspective: true,
                };
                let (glsl, _, _) = write_glsl(&module, settings).expect("writes");
                for n in 0..3 {
                    let how = if n == at { "noperspective" } else { "smooth" };
                    let line = format!("{how} in float {VARYING}{n};");
                    assert!(glsl.lines().any(|l| l == line), "{line} in\n{glsl}");
                }
            }
        }
        // Two structures of linear values, and one plain between them.
        let wgsl = "
            struct A { @location(0) @interpolate(linear) v: f32 }
            struct B { @location(1) v: f32 }
            struct C { @location(2) @interpolate(linear) v: f32 }
            @fragment fn fs(a: A, b: B, c: C) -> @location(0) vec4<f32> { return vec4<f32>(a.v, b.v, c.v, 1.0); }";
        let module = module_of(wgsl, "fs", ShaderStage::Fragment);
        let (glsl, _, _) = write_glsl(&module, GlslSettings::default()).expect("writes");
        for text in [
            "(_wc_linear0 * gl_FragCoord.w)",
            "(_wc_linear2 * gl_FragCoord.w)",
        ] {
            assert!(glsl.contains(text), "{text} in\n{glsl}");
        }
        assert!(!glsl.contains("_wc_linear1"), "{glsl}");
    }

    /// A program needs what any of its variables, its types and its functions needs, wherever among them it is.
    #[test]
    fn needs_are_those_of_each_variable_type_and_function() {
        for at in 0..4 {
            let texture = |n| match n == at {
                true => "texture_multisampled_2d<f32>",
                false => "texture_2d<f32>",
            };
            let variables = format!(
                "@group(0) @binding(0) var a: {};
                @group(0) @binding(1) var b: {};
                @group(0) @binding(2) var c: {};
                @fragment fn fs() -> @location(0) vec4<f32> {{
                    let p = vec2<i32>(0);
                    return textureLoad(a, p, 0) + textureLoad(b, p, 0) + textureLoad(c, p, 0);
                }}",
                texture(0),
                texture(1),
                texture(2)
            );
            let of = |n| {
                if n == at {
                    "mat2x2<f16>"
                } else {
                    ["f32", "vec2<u32>", "vec3<i32>"][n]
                }
            };
            let types = format!(
                "enable f16;
                var<private> a: {};
                var<private> b: {};
                var<private> c: {};
                @fragment fn fs() -> @location(0) vec4<f32> {{ return vec4<f32>(0.0); }}",
                of(0),
                of(1),
                of(2)
            );
            let slope = |n| if n == at { "dpdxFine" } else { "dpdx" };
            let functions = format!(
                "fn a(v: f32) -> f32 {{ return {}(v); }}
                fn b(v: f32) -> f32 {{ return {}(v); }}
                @fragment fn fs(@location(0) v: f32) -> @location(0) vec4<f32> {{
                    return vec4<f32>(a(v), b(v), {}(v), 1.0);
                }}",
                slope(0),
                slope(1),
                slope(2)
            );
            for (wgsl, feature) in [
                (variables, Features::MULTISAMPLE_READ),
                (types, Features::SHADER_F16),
                (functions, Features::FINE_DERIVATIVES),
            ] {
                let module = module_of(&wgsl, "fs", ShaderStage::Fragment);
                let want = if at < 3 { feature } else { Features::empty() };
                assert_eq!(needs(&module), want, "{wgsl}");
            }
        }
    }

    /// A plain depth read in any case of a switch is called in that case.
    #[test]
    fn a_plain_depth_read_in_any_case_is_called_in_it() {
        for at in 0..4 {
            let body = |n| match n == at {
                true => "sum += textureLoad(t, vec2<i32>(p.xy), 0);",
                // By a function of the program's own, which is still the one called.
                false => "sum -= taken(1.0);",
            };
            let wgsl = format!(
                "@group(0) @binding(1) var t: texture_depth_2d;
                fn taken(v: f32) -> f32 {{ return v; }}
                @fragment fn fs(@builtin(position) p: vec4<f32>) -> @location(0) vec4<f32> {{
                    var sum = 0.0;
                    if (p.x > 1.0) {{
                        switch (i32(p.y)) {{
                            case 0: {{ {} }}
                            case 1: {{ {} }}
                            case 2: {{ {} }}
                            default: {{ {} }}
                        }}
                    }}
                    return vec4<f32>(sum);
                }}",
                body(0),
                body(1),
                body(2),
                body(3)
            );
            let module = module_of(&wgsl, "fs", ShaderStage::Fragment);
            let (plain, _) = plain_depth_reads(&module)
                .expect("rewrites into a module that validates")
                .expect("reads plainly");
            let (glsl, _, _) = write_glsl(&plain, GlslSettings::default()).expect("writes");
            let main = &glsl[glsl.find(MAIN).expect("a main")..];
            let call = main.find("_wc_plain_depth_0_(").expect("a call");
            // The three other cases call their own, before the call or after it.
            let before = main[..call].matches(" = taken(1.0)").count();
            assert_eq!(main.matches(" = taken(1.0)").count(), 3, "{glsl}");
            assert_eq!(before, at, "{glsl}");
        }
    }

    /// Every function of a program calls the ones it called once a helper is put before them.
    #[test]
    fn each_function_calls_its_own_after_a_helper_is_added() {
        let wgsl = "
            @group(0) @binding(1) var t: texture_depth_2d;
            fn one() -> f32 { return 1.5; }
            fn two() -> f32 { return one() * 2.5; }
            fn three() -> f32 { return two() * 3.5; }
            fn four() -> f32 { return 4.5; }
            @fragment fn fs(@builtin(position) p: vec4<f32>) -> @location(0) vec4<f32> {
                return vec4<f32>(textureLoad(t, vec2<i32>(p.xy), 0), three(), four(), one());
            }";
        let module = module_of(wgsl, "fs", ShaderStage::Fragment);
        let (plain, _) = plain_depth_reads(&module)
            .expect("rewrites into a module that validates")
            .expect("reads plainly");
        let functions = &plain.module.functions;
        let calls: Vec<(&str, Vec<&str>)> = functions
            .iter()
            .map(|(_, f)| {
                let called = f.body.iter().filter_map(|s| match s {
                    naga::Statement::Call { function, .. } => functions[*function].name.as_deref(),
                    _ => None,
                });
                (f.name.as_deref().unwrap_or_default(), called.collect())
            })
            .collect();
        let want: [(&str, &[&str]); 5] = [
            ("_wc_plain_depth_0", &[]),
            ("one", &[]),
            ("two", &["one"]),
            ("three", &["two"]),
            ("four", &[]),
        ];
        assert_eq!(calls, want.map(|(f, called)| (f, called.to_vec())));
    }

    /// Two depth textures, each compared and each read plainly through two samplers and gathered from: every unit of the
    /// program names the slots of its own texture and sampler, those of level zero and those only loaded from too, and the
    /// size of each comes from its uniform.
    #[test]
    fn each_unit_names_its_own_texture_and_sampler() {
        let wgsl = "
            @group(0) @binding(16) var s: sampler;
            @group(0) @binding(17) var r: sampler;
            @group(0) @binding(18) var c: sampler_comparison;
            @group(0) @binding(32) var a: texture_depth_2d;
            @group(0) @binding(33) var b: texture_depth_2d;
            @group(0) @binding(34) var g: texture_2d<f32>;
            @group(0) @binding(35) var h: texture_2d<f32>;
            @group(0) @binding(36) var i: texture_2d<f32>;
            @fragment fn fs(@builtin(position) p: vec4<f32>) -> @location(0) vec4<f32> {
                let compared = textureSampleCompare(a, c, p.xy, 0.5) + textureSampleCompare(b, c, p.xy, 0.5);
                let plain = textureSampleLevel(a, s, p.xy, 0) + textureSampleLevel(a, r, p.xy, 0)
                    + textureSampleLevel(b, s, p.xy, 0) + textureSampleLevel(b, r, p.xy, 0);
                let gathered = textureGather(0, g, s, p.xy) + textureGather(1, h, r, p.xy, vec2<i32>(1, 0))
                    + textureGather(2, i, s, p.xy);
                let loaded = textureLoad(g, vec2<i32>(p.xy), 0) + textureLoad(h, vec2<i32>(p.xy), 0);
                return gathered + loaded + vec4<f32>(compared, plain, f32(textureDimensions(i).x), 1.0);
            }";
        let module = module_of(wgsl, "fs", ShaderStage::Fragment);
        let text = write(&module, GlslSettings::default()).expect("writes");
        let mut units: Vec<(u32, Option<u32>, bool)> = text
            .textures
            .iter()
            .map(|t| (t.texture.1, t.sampler.map(|s| s.1), t.level_zero))
            .collect();
        units.sort();
        units.dedup();
        let sampled = |texture, sampler| (texture, Some(sampler), false);
        let zero = |texture, sampler| (texture, Some(sampler), true);
        let loaded = |texture| (texture, None, false);
        for unit in [
            sampled(32, 16),
            sampled(32, 17),
            sampled(32, 18),
            sampled(33, 16),
            sampled(33, 17),
            sampled(33, 18),
            zero(34, 16),
            zero(35, 17),
            zero(36, 16),
            loaded(34),
            loaded(35),
        ] {
            assert!(
                units.contains(&unit),
                "{unit:?} in {units:?}\n{}",
                text.source
            );
        }
        for t in &text.textures {
            let asked = format!("textureSize({}, ", t.name);
            assert!(!text.source.contains(&asked), "{asked} in\n{}", text.source);
        }
    }

    /// A program whose module has a vertex and a fragment stage of one name (as GLSL's `main`) is that of the stage asked.
    #[test]
    fn an_entry_point_is_found_by_its_stage_among_two_of_one_name() {
        let vertex = "struct Out { @builtin(position) p: vec4<f32>, @location(0) v: vec2<f32> }
            @group(0) @binding(0) var<uniform> a: vec4<f32>;
            @group(0) @binding(1) var<uniform> b: vec4<f32>;
            @vertex fn vs(@location(3) q: vec4<f32>) -> Out { return Out(q + a + b, q.xy); }";
        let fragment = "@group(0) @binding(2) var t: texture_multisampled_2d<f32>;
            @fragment fn fs(@location(0) v: vec2<f32>) -> @location(1) vec4<f32> {
                return textureLoad(t, vec2<i32>(v), 0) + a;
            }";
        for wgsl in [format!("{vertex}{fragment}"), format!("{fragment}{vertex}")] {
            let of = |stage| {
                let mut module = module_of(&wgsl, "main", stage);
                for e in &mut module.module.entry_points {
                    e.name = "main".into();
                }
                module
            };
            let (vs, fs) = (of(ShaderStage::Vertex), of(ShaderStage::Fragment));
            assert_eq!((uniform_blocks(&vs), uniform_blocks(&fs)), (2, 1));
            assert_eq!(needs(&vs), Features::empty());
            assert_eq!(needs(&fs), Features::MULTISAMPLE_READ);
            assert_eq!(outputs(&vs), [(format!("{VARYING}0"), 8)]);
            assert_eq!((vs.color_targets(), fs.color_targets()), (0, 0b10));
            let text = write(&vs, GlslSettings::default()).expect("writes");
            assert!(
                text.source.contains("layout(location = 3) in vec4"),
                "{}",
                text.source
            );
        }
    }
}
