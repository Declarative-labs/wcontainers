//! Level-of-detail queries (`CalculateLevelOfDetail` and its unclamped form) and samples with a
//! per-sample clamp. The reader reads `OpImageQueryLod` as a call of an `IMAGE_QUERY_LOD` function and
//! a sample's `MinLod` as gradients from a call of an `IMAGE_SAMPLE_CLAMP` function, one per
//! signature; each such function becomes the level-of-detail library's (in its place, before every
//! caller), and each call one of it as the DXBC route makes it (`variant::lod`).

use super::each_block;
use crate::ConvertError;
use crate::variant::lod::{self, Query};
use alloc::vec::Vec;
use naga::front::spv::{IMAGE_QUERY_LOD, IMAGE_SAMPLE_CLAMP};
use naga::{
    Block, Expression, Function, GlobalVariable, Handle, ImageDimension, Module, Statement,
    TypeInner, VectorSize,
};
use wcontainers_gpu::{reflect::Reflection, reflect::VariantKey, shader::ShaderStage};

type Result<T> = core::result::Result<T, ConvertError>;

/// What a malformed query names.
const COORDINATE: &str = "a query's coordinate";
const CALL: &str = "a call";
const IMAGE: &str = "an image";

/// A reader's stand-in: its function, its coordinate's size, and whether it is a sample's clamp.
#[derive(Clone, Copy)]
struct StandIn {
    function: Handle<Function>,
    coordinate_size: u8,
    clamp: bool,
}

/// Replaces every query and clamped sample of `module`, a program of `stage` whose resources' slots
/// are `slots`.
pub(super) fn queries(
    module: &mut Module,
    stage: ShaderStage,
    variant: &VariantKey,
    slots: &[(Handle<GlobalVariable>, u32)],
    reflection: &mut Reflection,
) -> Result<()> {
    let mut stand_ins = Vec::new();
    for (h, f) in module.functions.iter() {
        let clamp = match f.name.as_deref() {
            Some(IMAGE_QUERY_LOD) => false,
            Some(IMAGE_SAMPLE_CLAMP) => true,
            _ => continue,
        };
        let coordinate_size = match f.arguments.get(2).map(|a| &module.types[a.ty].inner) {
            Some(TypeInner::Scalar(_)) => 1,
            Some(&TypeInner::Vector { size, .. }) => size as u8,
            _ => return Err(malformed(COORDINATE)),
        };
        stand_ins.push(StandIn {
            function: h,
            coordinate_size,
            clamp,
        });
    }
    // Derivatives exist in pixel programs only.
    if let Some(s) = stand_ins.first()
        && stage != ShaderStage::Fragment
    {
        return Err(ConvertError::Unsupported(refusal(s.clamp)));
    }
    for s in &stand_ins {
        module.functions[s.function] = match s.clamp {
            false => lod::imported(module)?,
            true => lod::imported_gradients(module)?,
        };
    }
    let callers: Vec<_> = module
        .functions
        .iter()
        .map(|(h, _)| h)
        .filter(|h| !stand_ins.iter().any(|s| s.function == *h))
        .collect();
    for h in callers {
        let mut f = core::mem::take(&mut module.functions[h]);
        let done = replace(module, &mut f, &stand_ins, variant, slots, reflection);
        module.functions[h] = f;
        done?;
    }
    Ok(())
}

/// The name a stand-in's refusal gives.
fn refusal(clamp: bool) -> &'static str {
    match clamp {
        false => crate::refusal::CALCULATE_LEVEL_OF_DETAIL,
        true => crate::refusal::SAMPLE_CLAMP,
    }
}

fn malformed(what: &str) -> ConvertError {
    ConvertError::Malformed(alloc::format!(
        "{what} the level-of-detail query cannot take"
    ))
}

/// Replaces the calls of `stand_ins` in `f`, a function taken out of `module`.
fn replace(
    module: &mut Module,
    f: &mut Function,
    stand_ins: &[StandIn],
    variant: &VariantKey,
    slots: &[(Handle<GlobalVariable>, u32)],
    reflection: &mut Reflection,
) -> Result<()> {
    let mut body = core::mem::take(&mut f.body);
    let mut failed = None;
    each_block(&mut body, &mut |block: &mut Block| {
        for (statement, span) in core::mem::take(block).span_into_iter() {
            let Statement::Call {
                function,
                ref arguments,
                result,
            } = statement
            else {
                block.push(statement, span);
                continue;
            };
            let Some(&s) = stand_ins.iter().find(|s| s.function == function) else {
                block.push(statement, span);
                continue;
            };
            let mut made = Block::new();
            match query(module, f, arguments, s, slots).and_then(|(q, clamp)| match clamp {
                None => lod::call(
                    module,
                    reflection,
                    variant,
                    |_| Ok(function),
                    f,
                    &mut made,
                    &q,
                    result,
                ),
                Some((shift, clamp)) => lod::clamped(
                    module,
                    reflection,
                    |_| Ok(function),
                    f,
                    &mut made,
                    &q,
                    shift,
                    clamp,
                    result,
                ),
            }) {
                Ok(_) => block.append(&mut made),
                Err(e) => failed = failed.take().or(Some(e)),
            }
        }
    });
    f.body = body;
    failed.map_or(Ok(()), Err)
}

/// A clamped sample's bias, where it has one, and clamp.
type Clamp = Option<(Option<Handle<Expression>>, Handle<Expression>)>;

/// What a call's arguments (the image, the sampler, the coordinate; of a clamped sample then its bias
/// or two gradients if it has them, and the clamp) query, with a clamped sample's bias and clamp.
fn query(
    module: &Module,
    f: &Function,
    arguments: &[Handle<Expression>],
    s: StandIn,
    slots: &[(Handle<GlobalVariable>, u32)],
) -> Result<(Query, Clamp)> {
    let (image, sampler, coordinate, gradients, clamp) = match (s.clamp, arguments) {
        (false, &[i, s, at]) => (i, s, at, None, None),
        (true, &[i, s, at, clamp]) => (i, s, at, None, Some((None, clamp))),
        (true, &[i, s, at, bias, clamp]) => (i, s, at, None, Some((Some(bias), clamp))),
        (true, &[i, s, at, x, y, clamp]) => (i, s, at, Some([x, y]), Some((None, clamp))),
        _ => return Err(malformed(CALL)),
    };
    let slot = |e: Handle<Expression>, refusal: &'static str| {
        match f.expressions[e] {
            Expression::GlobalVariable(g) => {
                slots.iter().find(|(h, _)| *h == g).map(|&(_, s)| (g, s))
            }
            _ => None,
        }
        .ok_or(ConvertError::Unsupported(refusal))
    };
    let (g, texture) = slot(image, crate::refusal::TEXTURE_ARGUMENT)?;
    let (_, sampler) = slot(sampler, crate::refusal::SAMPLER_ARGUMENT)?;
    // A clamp on a depth texture is refused before: plainly sampled, as gradients a depth texture
    // does not take (`depth`); compared, by naga's reader.
    let dimensions = match module.types[module.global_variables[g].ty].inner {
        TypeInner::Image {
            dim: ImageDimension::D2,
            ..
        } => VectorSize::Bi as u8,
        TypeInner::Image {
            dim: ImageDimension::D3,
            ..
        } => VectorSize::Tri as u8,
        TypeInner::Image {
            dim: ImageDimension::Cube,
            ..
        } => {
            return Err(ConvertError::Unsupported(match s.clamp {
                false => crate::refusal::CALCULATE_LEVEL_OF_DETAIL_CUBE,
                true => crate::refusal::SAMPLE_CLAMP,
            }));
        }
        // Every 1D texture was made 2D before (`one_d`).
        _ => return Err(malformed(IMAGE)),
    };
    let q = Query {
        image,
        dimensions,
        texture,
        sampler,
        coordinate,
        coordinate_size: s.coordinate_size,
        gradients,
    };
    Ok((q, clamp))
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::borrow::ToOwned;
    use naga::{FunctionArgument, ImageClass, Scalar, Span, Type};
    use wcontainers_gpu::reflect::{SourceStage, StageExtras};

    /// A module holding one reader stand-in named `name`, taking an image, a sampler and a
    /// two-component coordinate, which nothing calls.
    fn with_stand_in(name: &str) -> Module {
        let mut module = Module::default();
        let mut ty = |inner| {
            module
                .types
                .insert(Type { name: None, inner }, Span::UNDEFINED)
        };
        let image = ty(TypeInner::Image {
            dim: ImageDimension::D2,
            arrayed: false,
            class: ImageClass::Sampled {
                kind: naga::ScalarKind::Float,
                multi: false,
            },
        });
        let sampler = ty(TypeInner::Sampler { comparison: false });
        let coordinate = ty(TypeInner::Vector {
            size: VectorSize::Bi,
            scalar: Scalar::F32,
        });
        let argument = |ty| FunctionArgument {
            name: None,
            ty,
            binding: None,
        };
        let f = Function {
            name: Some(name.into()),
            arguments: alloc::vec![argument(image), argument(sampler), argument(coordinate)],
            ..Default::default()
        };
        module.functions.append(f, Span::UNDEFINED);
        module
    }

    /// A program other than a pixel program has no derivatives, so a level query or a clamped
    /// sample in it is refused, each by its own name, whatever the other stage.
    #[test]
    fn a_query_outside_a_pixel_program_is_refused_by_its_own_name() {
        let cases = [
            (IMAGE_QUERY_LOD, crate::refusal::CALCULATE_LEVEL_OF_DETAIL),
            (IMAGE_SAMPLE_CLAMP, crate::refusal::SAMPLE_CLAMP),
        ];
        for stage in [ShaderStage::Vertex, ShaderStage::Compute] {
            for (name, refusal) in cases {
                let mut module = with_stand_in(name);
                let mut reflection = Reflection {
                    stage: SourceStage::Vertex,
                    inputs: Vec::new(),
                    outputs: Vec::new(),
                    bindings: Vec::new(),
                    helpers: Vec::new(),
                    helper_size: 0,
                    sampled_pairs: Vec::new(),
                    extras: StageExtras::None,
                    slow_paths: Vec::new(),
                };
                let done = queries(
                    &mut module,
                    stage,
                    &VariantKey::default(),
                    &[],
                    &mut reflection,
                );
                assert_eq!(done, Err(ConvertError::Unsupported(refusal)), "{name}");
            }
        }
    }

    /// What [`queries`] says of a pixel program of two textures and a sampler, at slots 0, 1 and 0, whose function `shader`
    /// calls the stand-in `name`, a function taking `takes`, with `given`; it takes a texture and a sampler itself.
    fn asked(picture: &str, name: &str, takes: &str, given: &str) -> Result<()> {
        let gives = match name {
            IMAGE_QUERY_LOD => "vec2f",
            _ => "vec4f",
        };
        let text = alloc::format!(
            "@group(0) @binding(0) var first: texture_2d<f32>;
             @group(0) @binding(1) var picture: {picture};
             @group(0) @binding(2) var filtering: sampler;
             @group(0) @binding(3) var unlisted: texture_2d<f32>;
             fn {name}({takes}) -> {gives} {{ return {gives}(); }}
             fn shader(t: texture_2d<f32>, s: sampler, at: vec2f, k: f32) -> {gives} {{
                 return {name}({given});
             }}
             @fragment fn main() -> @location(0) vec4f {{ return vec4f(); }}"
        );
        let mut m = naga::front::wgsl::parse_str(&text).unwrap_or_else(|e| panic!("{e}: {text}"));
        let globals: Vec<_> = m.global_variables.iter().map(|(h, _)| h).collect();
        let slots = [(globals[0], 0), (globals[1], 1), (globals[2], 0)];
        let mut reflection = Reflection {
            stage: SourceStage::Pixel,
            inputs: Vec::new(),
            outputs: Vec::new(),
            bindings: Vec::new(),
            helpers: Vec::new(),
            helper_size: 0,
            sampled_pairs: Vec::new(),
            extras: StageExtras::None,
            slow_paths: Vec::new(),
        };
        let variant = VariantKey::default();
        queries(
            &mut m,
            ShaderStage::Fragment,
            &variant,
            &slots,
            &mut reflection,
        )
    }

    /// The reader's stand-in takes an image, a sampler and a coordinate: one of another type is malformed, and so is a call
    /// with more than a query takes, or fewer or more than a clamped sample.
    #[test]
    fn a_stand_in_takes_what_the_reader_gives_it() {
        let flat = "texture_2d<f32>";
        let three = "t: texture_2d<f32>, s: sampler, c: vec2f";
        let query = |takes: &str, given: &str| asked(flat, IMAGE_QUERY_LOD, takes, given);
        assert_eq!(query(three, "picture, filtering, at"), Ok(()));
        let square = "t: texture_2d<f32>, s: sampler, c: mat2x2f";
        let refused = Err(malformed(COORDINATE));
        assert_eq!(
            query(square, "picture, filtering, mat2x2f(at, at)"),
            refused
        );
        let two = "t: texture_2d<f32>, s: sampler";
        assert_eq!(query(two, "picture, filtering"), refused);
        let four = alloc::format!("{three}, k: f32");
        let refused = Err(malformed(CALL));
        assert_eq!(query(&four, "picture, filtering, at, k"), refused);
        for more in [0, 1, 4] {
            let (mut takes, mut given) = (three.to_owned(), "picture, filtering, at".to_owned());
            for n in 0..more {
                takes.push_str(&alloc::format!(", k{n}: f32"));
                given.push_str(", k");
            }
            let got = asked(flat, IMAGE_SAMPLE_CLAMP, &takes, &given);
            let want = if more == 1 { Ok(()) } else { refused.clone() };
            assert_eq!(got, want, "{more} after the coordinate");
        }
    }

    /// A query names a texture and a sampler the program declares and lists: one passed to a function, or not listed, is
    /// refused by name, the texture's before the sampler's.
    #[test]
    fn a_query_of_a_texture_or_sampler_passed_on_is_refused() {
        let three = "t: texture_2d<f32>, s: sampler, c: vec2f";
        let query = |given: &str| asked("texture_2d<f32>", IMAGE_QUERY_LOD, three, given);
        let texture = Err(ConvertError::Unsupported(crate::refusal::TEXTURE_ARGUMENT));
        let sampler = Err(ConvertError::Unsupported(crate::refusal::SAMPLER_ARGUMENT));
        assert_eq!(query("first, filtering, at"), Ok(()));
        assert_eq!(query("t, filtering, at"), texture);
        assert_eq!(query("unlisted, filtering, at"), texture);
        assert_eq!(query("picture, s, at"), sampler);
        assert_eq!(query("t, s, at"), texture);
    }

    /// A query's texture has two axes or three: one of a single axis, which the route makes one of two before, is malformed.
    #[test]
    fn a_query_of_a_texture_of_one_axis_is_malformed() {
        let query = |kind: &str, c: &str, at: &str| {
            let takes = alloc::format!("t: {kind}, s: sampler, c: {c}");
            let given = alloc::format!("picture, filtering, {at}");
            asked(kind, IMAGE_QUERY_LOD, &takes, &given)
        };
        assert_eq!(query("texture_3d<f32>", "vec3f", "vec3f(at, k)"), Ok(()));
        let refused = Err(malformed(IMAGE));
        assert_eq!(query("texture_1d<f32>", "f32", "k"), refused);
    }

    /// Every function's queries and clamped samples become calls of the library's functions, which take what those take.
    #[test]
    fn every_functions_queries_are_the_librarys() {
        let mut m = naga::front::wgsl::parse_str(&alloc::format!(
            "@group(0) @binding(0) var picture: texture_2d<f32>;
             @group(0) @binding(1) var filtering: sampler;
             fn {IMAGE_QUERY_LOD}(t: texture_2d<f32>, s: sampler, at: vec2f) -> vec2f {{ return vec2f(); }}
             fn {IMAGE_SAMPLE_CLAMP}(t: texture_2d<f32>, s: sampler, at: vec2f, k: f32) -> vec4f {{
                 return vec4f();
             }}
             fn one(at: vec2f) -> vec2f {{ return {IMAGE_QUERY_LOD}(picture, filtering, at); }}
             fn two(at: vec2f) -> vec2f {{ return {IMAGE_QUERY_LOD}(picture, filtering, at * 2.0); }}
             fn three(at: vec2f) -> vec2f {{ return {IMAGE_QUERY_LOD}(picture, filtering, at * 3.0); }}
             @fragment fn main(@location(0) at: vec2f) -> @location(0) vec4f {{
                 return vec4f(one(at), two(at) + three(at));
             }}"
        ))
        .expect("parses");
        let globals: Vec<_> = m.global_variables.iter().map(|(h, _)| (h, 0)).collect();
        let mut reflection = Reflection {
            stage: SourceStage::Pixel,
            inputs: Vec::new(),
            outputs: Vec::new(),
            bindings: Vec::new(),
            helpers: Vec::new(),
            helper_size: 0,
            sampled_pairs: Vec::new(),
            extras: StageExtras::None,
            slow_paths: Vec::new(),
        };
        let variant = VariantKey::default();
        let done = queries(
            &mut m,
            ShaderStage::Fragment,
            &variant,
            &globals,
            &mut reflection,
        );
        assert_eq!(done, Ok(()));
        // A call left as it was would give the library's function what the reader's stand-in takes.
        crate::validate(&m).unwrap_or_else(|e| panic!("{e}"));
    }
}
