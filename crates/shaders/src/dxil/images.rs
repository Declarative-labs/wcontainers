//! Typed buffers and storage images without a format from dxil-spirv's SPIR-V. naga's reader takes
//! neither, so their image types are rewritten before reading into ones it takes (buffers as 1D
//! images, a missing format as a 32-bit one of the texel's kind), and the module it gives is then
//! brought to the DXBC route's forms: storage images of the bound view's format, typed buffers read
//! and written by the routes of `variant::texel`.

use super::{Placed, each_block, functions_first, place_calls};
use crate::ConvertError;
use crate::build::{Builder, Expr};
use crate::lower::{storage_form, storage_kind};
use crate::variant::texel::{TexelBuffer, TexelPlace};
use alloc::collections::BTreeMap;
use alloc::vec;
use alloc::vec::Vec;
use naga::{
    AddressSpace, AtomicFunction, Expression, Function, GlobalVariable, Handle, ImageClass,
    ImageDimension, ImageQuery, Literal, Module, Range, Scalar, ScalarKind, Span, Statement, Type,
    TypeInner, VectorSize,
};
use spirv::{Decoration, Dim, ImageFormat, Op};
use wcontainers_gpu::{
    reflect::Reflection, reflect::SLOT_KINDS, reflect::TexelBufferRoute, reflect::VariantKey,
    shader::ShaderStage,
};

type Result<T> = core::result::Result<T, ConvertError>;

/// A typed buffer or a storage image, as dxil-spirv declared it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Declared {
    /// Its descriptor set and binding in dxil-spirv's SPIR-V (its class and index, `cpp/dxil.cpp`).
    set: u32,
    binding: u32,
    /// A view a program writes (`RWBuffer`, `RWTexture*`), not a read-only one.
    storage: bool,
    /// A typed buffer, not a storage image.
    buffer: bool,
}

impl Declared {
    /// A storage image at `binding`, declared by a route other than dxil-spirv's.
    pub(crate) fn storage_image(binding: naga::ResourceBinding) -> Declared {
        Declared {
            set: binding.group,
            binding: binding.binding,
            storage: true,
            buffer: false,
        }
    }

    /// A typed buffer, not a storage image.
    pub(super) fn buffer(&self) -> bool {
        self.buffer
    }

    /// Its slot once numbered (`bindings`): the binding's place in its kind's range.
    fn slot(&self, module: &Module, var: Handle<GlobalVariable>) -> u32 {
        let kind = match self.storage {
            true => wcontainers_gpu::reflect::SlotKind::Storage,
            false => wcontainers_gpu::reflect::SlotKind::Texture,
        };
        let binding = module.global_variables[var]
            .binding
            .map_or(0, |b| b.binding);
        binding.wrapping_sub(SLOT_KINDS[kind as usize].first_binding)
    }
}

/// How many pointer and array levels are looked through from a variable to its image type.
const ELEMENT_LEVELS: usize = 4;

/// `Sampled` of an `OpTypeImage` used without a sampler: a storage image.
const STORAGE: u32 = 2;

/// Finds the typed buffers and storage images the SPIR-V declares, and rewrites the image types of
/// typed buffers and formatless storage images in place into ones naga's reader takes.
pub(super) fn prepare(spirv: &mut rspirv::dr::Module) -> Vec<Declared> {
    use super::staged::{
        DECORATION_LITERAL, DECORATION_TARGET, POINTEE, SIGNEDNESS, decorates, id, literal,
    };
    use rspirv::dr::{Instruction, Operand};
    /// `OpTypeImage`'s operands (3.32.6) used here.
    const SAMPLED_TYPE: usize = 0;
    const DIM: usize = 1;
    const SAMPLED: usize = 5;
    const FORMAT: usize = 6;
    let decorated = |d: Decoration| -> BTreeMap<u32, u32> {
        spirv
            .annotations
            .iter()
            .filter(|i| decorates(i, d))
            .filter_map(|i| Some((id(i, DECORATION_TARGET)?, literal(i, DECORATION_LITERAL)?)))
            .collect()
    };
    let (sets, bindings) = (
        decorated(Decoration::DescriptorSet),
        decorated(Decoration::Binding),
    );
    let mut kinds = BTreeMap::new();
    let mut images = BTreeMap::new();
    // A pointer's or array's element type.
    let mut elements = BTreeMap::new();
    let mut variables = Vec::new();
    for (at, i) in spirv.types_global_values.iter().enumerate() {
        let Some(result) = i.result_id else {
            continue;
        };
        match i.class.opcode {
            Op::TypeInt => {
                let kind = match literal(i, SIGNEDNESS) {
                    Some(0) => ScalarKind::Uint,
                    _ => ScalarKind::Sint,
                };
                kinds.insert(result, kind);
            }
            Op::TypeFloat => {
                kinds.insert(result, ScalarKind::Float);
            }
            Op::TypeImage => {
                images.insert(result, at);
            }
            Op::TypePointer => {
                elements.extend(id(i, POINTEE).map(|e| (result, e)));
            }
            Op::TypeArray | Op::TypeRuntimeArray => {
                elements.extend(id(i, 0).map(|e| (result, e)));
            }
            // An image's variable is in UniformConstant, as SPIR-V for Vulkan requires; the
            // variables of other classes hold no image and are passed over below.
            Op::Variable => {
                variables.extend(i.result_type.map(|t| (t, result)));
            }
            _ => {}
        }
    }
    let buffer = |i: &Instruction| i.operands.get(DIM) == Some(&Operand::Dim(Dim::DimBuffer));
    let storage = |i: &Instruction| literal(i, SAMPLED) == Some(STORAGE);
    // dxil-spirv names a storage image's format only where it reads it without the format
    // (dxil_converter.cpp, `get_uav_image_format`): R32ui, R32i or R32f, its kind's placeholder below,
    // so every storage image takes the placeholder.
    let formatless = storage;
    let globals = &mut spirv.types_global_values;
    let mut declared = Vec::new();
    for (ty, id) in variables {
        let mut element = ty;
        for _ in 0..ELEMENT_LEVELS {
            match elements.get(&element) {
                Some(&e) => element = e,
                None => break,
            }
        }
        let (Some(&i), Some(&binding)) = (images.get(&element), bindings.get(&id)) else {
            continue;
        };
        let image = &globals[i];
        if buffer(image) || storage(image) {
            declared.push(Declared {
                set: sets.get(&id).copied().unwrap_or(0),
                binding,
                storage: storage(image),
                buffer: buffer(image),
            });
        }
    }
    for &i in images.values() {
        let image = &mut globals[i];
        if formatless(image) {
            let placeholder = match id(image, SAMPLED_TYPE).and_then(|t| kinds.get(&t)) {
                Some(ScalarKind::Float) => ImageFormat::R32f,
                Some(ScalarKind::Sint) => ImageFormat::R32i,
                Some(ScalarKind::Uint) => ImageFormat::R32ui,
                _ => continue,
            };
            image.operands[FORMAT] = Operand::ImageFormat(placeholder);
        }
        if buffer(image) {
            image.operands[DIM] = Operand::Dim(Dim::Dim1D);
        }
    }
    declared
}

/// Declares the elements an array split into (`arrays::split`), at `elements`, as the array at
/// `array` was declared. dxil-spirv's bindings are indices into one table of every class's
/// resources (`cpp/dxil.cpp`, `Resources`), so a binding names one declared image: only a counter
/// shares its view's index, and only structured buffers, which declare no image, have counters.
pub(super) fn declare_elements(
    declared: &mut Vec<Declared>,
    array: naga::ResourceBinding,
    elements: core::ops::Range<u32>,
) {
    let Some(&d) = declared.iter().find(|d| d.binding == array.binding) else {
        return;
    };
    declared.extend(elements.map(|binding| Declared { binding, ..d }));
}

/// Whether the resource at `binding` is a typed buffer, which the reader takes as a 1D image (a
/// binding names one declared image: [`declare_elements`]).
pub(super) fn typed_buffer_at(declared: &[Declared], binding: naga::ResourceBinding) -> bool {
    declared
        .iter()
        .any(|d| d.buffer && d.binding == binding.binding)
}

/// Each declared image's global variable, matched by binding while the bindings are still
/// dxil-spirv's (a binding names one declared image: [`declare_elements`]).
pub(super) fn globals(
    module: &Module,
    declared: &[Declared],
) -> Vec<(Handle<GlobalVariable>, Declared)> {
    let mut found = Vec::new();
    for (h, v) in module.global_variables.iter() {
        let (Some(b), TypeInner::Image { .. }) = (v.binding, &module.types[v.ty].inner) else {
            continue;
        };
        if let Some(d) = declared.iter().find(|d| d.binding == b.binding) {
            found.push((h, *d));
        }
    }
    found
}

/// An atomic operation on a typed buffer's element or a storage image's texel. naga's reader leaves
/// it on the image indexed by its whole coordinate (the IR has no image atomic with a result);
/// [`texel_atomics`] makes it a call of a function of its own, whose body [`finish`] writes once the
/// image's route is known.
pub(crate) struct TexelAtomic {
    function: Handle<Function>,
    image: Handle<GlobalVariable>,
    fun: AtomicFunction,
}

/// The image global a texel pointer from the reader indexes and its coordinate, if `e` is one.
fn texel_pointer(
    module: &Module,
    f: &Function,
    e: Handle<Expression>,
) -> Option<(Handle<GlobalVariable>, Handle<Expression>)> {
    let Expression::Access { base, index } = f.expressions[e] else {
        return None;
    };
    match f.expressions[base] {
        Expression::GlobalVariable(g)
            if matches!(
                module.types[module.global_variables[g].ty].inner,
                TypeInner::Image { .. }
            ) =>
        {
            Some((g, index))
        }
        _ => None,
    }
}

/// The atomic operations on texel pointers in one function: (the operation's pointer, the image,
/// the coordinate, the operation, the value, the result).
type Found = (
    Handle<Expression>,
    Handle<GlobalVariable>,
    Handle<Expression>,
    AtomicFunction,
    Handle<Expression>,
    Option<Handle<Expression>>,
);

fn found_in(module: &Module, f: &Function) -> Result<Vec<Found>> {
    let pointers = f
        .expressions
        .iter()
        .filter(|&(h, _)| texel_pointer(module, f, h).is_some())
        .count();
    let mut found = Vec::new();
    let mut stack = vec![&f.body];
    while let Some(block) = stack.pop() {
        for s in block.iter() {
            match *s {
                Statement::Atomic {
                    pointer,
                    fun,
                    value,
                    result,
                } => {
                    if let Some((g, index)) = texel_pointer(module, f, pointer) {
                        found.push((pointer, g, index, fun, value, result));
                    }
                }
                Statement::Block(ref b) => stack.push(b),
                Statement::If {
                    ref accept,
                    ref reject,
                    ..
                } => stack.extend([accept, reject]),
                Statement::Loop {
                    ref body,
                    ref continuing,
                    ..
                } => stack.extend([body, continuing]),
                Statement::Switch { ref cases, .. } => stack.extend(cases.iter().map(|c| &c.body)),
                _ => {}
            }
        }
    }
    // Each texel pointer serves one atomic operation; atomic loads and stores read as plain loads
    // and stores of it.
    let mut used: Vec<_> = found.iter().map(|a| a.0).collect();
    used.sort();
    used.dedup();
    if used.len() != pointers || used.len() != found.len() {
        return Err(ConvertError::Unsupported(crate::refusal::TEXEL_POINTER_USE));
    }
    Ok(found)
}

/// Makes each atomic operation on a texel pointer a call of a function taking the coordinate, the
/// value and any comparand and giving what the operation gives, so the module can be typed until
/// [`finish`] writes those functions. Any other use of a texel pointer is refused.
pub(super) fn texel_atomics(module: &mut Module) -> Result<Vec<TexelAtomic>> {
    let handles: Vec<Handle<Function>> = module.functions.iter().map(|(h, _)| h).collect();
    let n = handles.len();
    let count = n + module.entry_points.len();
    let mut found = Vec::new();
    for i in 0..count {
        let f = match handles.get(i) {
            Some(&h) => &module.functions[h],
            None => &module.entry_points[i - n].function,
        };
        found.push(found_in(module, f)?);
    }
    if found.iter().all(|f| f.is_empty()) {
        return Ok(Vec::new());
    }
    // Each texel pointer becomes its image, so the module can be typed; then each operation's
    // stand-in, one per image and operation. dxil-spirv gives a texel pointer an unsigned coordinate
    // of the image's dimensions and the image's texel type (READ dxil_buffer.cpp,
    // `emit_atomic_binop_instruction` and `emit_atomic_access_chain`), and an atomic operation of
    // SPIR-V always gives a result, of the value's type or the compare-exchange's: so the operand and
    // result types are the image's and the operation's, taken from its first use.
    // (image, operation, compared)
    type Shape = (
        Handle<GlobalVariable>,
        core::mem::Discriminant<AtomicFunction>,
        bool,
    );
    // Each shape with its operation and its (coordinate, value, result) types.
    type Types = (Handle<Type>, Handle<Type>, Option<Handle<Type>>);
    let mut shapes: Vec<(Shape, AtomicFunction, Types)> = Vec::new();
    // Per function, each operation's shape.
    let mut of: Vec<Vec<usize>> = Vec::new();
    for (i, atomics) in found.iter().enumerate() {
        let f = match handles.get(i) {
            Some(&h) => &mut module.functions[h],
            None => &mut module.entry_points[i - n].function,
        };
        for &(pointer, g, ..) in atomics {
            *f.expressions.get_mut(pointer) = Expression::GlobalVariable(g);
        }
        let f = match handles.get(i) {
            Some(&h) => &module.functions[h],
            None => &module.entry_points[i - n].function,
        };
        let mut typifier = naga::front::Typifier::new();
        let ctx = naga::proc::ResolveContext::with_locals(module, &f.local_variables, &f.arguments);
        let mut inners = Vec::new();
        for &(_, _, coordinate, _, value, result) in atomics {
            let mut inner = |e: Handle<Expression>| -> Result<TypeInner> {
                typifier
                    .grow(e, &f.expressions, &ctx)
                    .map_err(|e| ConvertError::Malformed(alloc::format!("{e}")))?;
                Ok(typifier.get(e, &module.types).clone())
            };
            let c = inner(coordinate)?;
            let v = inner(value)?;
            let r = match result.map(|r| &f.expressions[r]) {
                None => None,
                Some(&Expression::AtomicResult { ty, .. }) => Some(ty),
                Some(_) => return Err(ConvertError::Malformed("an atomic's result".into())),
            };
            inners.push((c, v, r));
        }
        let mut each = Vec::new();
        for (&(_, g, _, fun, ..), (c, v, r)) in atomics.iter().zip(inners) {
            let insert = |module: &mut Module, inner| {
                module
                    .types
                    .insert(Type { name: None, inner }, Span::UNDEFINED)
            };
            let c = insert(module, c);
            let v = insert(module, v);
            let r = r.map(|r| spelled(module, r));
            let compared = matches!(fun, AtomicFunction::Exchange { compare: Some(_) });
            let shape = (g, core::mem::discriminant(&fun), compared);
            let k = match shapes.iter().position(|(s, ..)| *s == shape) {
                Some(k) => k,
                None => {
                    shapes.push((shape, fun, (c, v, r)));
                    shapes.len() - 1
                }
            };
            each.push(k);
        }
        of.push(each);
    }
    let (made, moved) = functions_first(module, |module| {
        shapes
            .iter()
            .enumerate()
            .map(|(k, &((image, _, compared), fun, (c, v, r)))| {
                let mut b = Builder::new(&alloc::format!("texel_atomic_{k}"));
                let mut arguments = vec![("coordinate", c), ("value", v)];
                if compared {
                    arguments.push(("compare", v));
                }
                for (name, ty) in arguments {
                    b.f.arguments.push(naga::FunctionArgument {
                        name: Some(name.into()),
                        ty,
                        binding: None,
                    });
                }
                b.f.result = r.map(|ty| naga::FunctionResult { ty, binding: None });
                let zero = r.map(|ty| b.expr(Expression::ZeroValue(ty)));
                b.ret(zero);
                let function = module.functions.append(b.finish(), Span::UNDEFINED);
                TexelAtomic {
                    function,
                    image,
                    fun,
                }
            })
            .collect::<Vec<_>>()
    });
    for (i, (atomics, shapes)) in found.iter().zip(of).enumerate() {
        let f = match moved.get(i) {
            Some(&h) => &mut module.functions[h],
            None => &mut module.entry_points[i - n].function,
        };
        let Function {
            body, expressions, ..
        } = f;
        each_block(body, &mut |block| {
            for s in block.iter_mut() {
                let Statement::Atomic { pointer, fun, .. } = *s else {
                    continue;
                };
                let Some(at) = atomics.iter().position(|a| a.0 == pointer) else {
                    continue;
                };
                let (_, _, coordinate, _, value, result) = atomics[at];
                let function = made[shapes[at]].function;
                let mut arguments = vec![coordinate, value];
                if let AtomicFunction::Exchange { compare: Some(c) } = fun {
                    arguments.push(c);
                }
                *s = Statement::Call {
                    function,
                    arguments,
                    result,
                };
                if let Some(r) = result {
                    *expressions.get_mut(r) = Expression::CallResult(function);
                }
            }
        });
    }
    Ok(made)
}

/// How a function uses one image.
#[derive(Clone, Copy, Default)]
struct Uses {
    load: bool,
    store: bool,
    /// Size and layer count queries.
    size: bool,
    /// Atomic operations on its elements or texels.
    atomic: bool,
    /// Any other use: other queries, samples, passing it to a function.
    other: bool,
}

/// The image global `e` names in `f`, if it is one of `globals`.
fn image_of(
    f: &Function,
    e: Handle<Expression>,
    globals: &[(Handle<GlobalVariable>, Declared)],
) -> Option<usize> {
    match f.expressions[e] {
        Expression::GlobalVariable(g) => globals.iter().position(|(h, _)| *h == g),
        _ => None,
    }
}

/// How the program uses each of `globals`.
fn uses(
    module: &Module,
    globals: &[(Handle<GlobalVariable>, Declared)],
    atomics: &[TexelAtomic],
) -> Vec<Uses> {
    let mut uses = vec![Uses::default(); globals.len()];
    for a in atomics {
        if let Some(i) = globals.iter().position(|(h, _)| *h == a.image) {
            uses[i].atomic = true;
        }
    }
    let functions = module
        .functions
        .iter()
        .map(|(_, f)| f)
        .chain(module.entry_points.iter().map(|ep| &ep.function));
    for f in functions {
        for (_, e) in f.expressions.iter() {
            let (image, used) = match *e {
                Expression::ImageLoad { image, .. } => (image, 0),
                Expression::ImageQuery {
                    image,
                    query: ImageQuery::Size { .. } | ImageQuery::NumLayers,
                } => (image, 1),
                Expression::ImageQuery { image, .. } | Expression::ImageSample { image, .. } => {
                    (image, 2)
                }
                _ => continue,
            };
            if let Some(i) = image_of(f, image, globals) {
                match used {
                    0 => uses[i].load = true,
                    1 => uses[i].size = true,
                    _ => uses[i].other = true,
                }
            }
        }
        let mut stack = vec![&f.body];
        while let Some(block) = stack.pop() {
            for s in block.iter() {
                match s {
                    Statement::ImageStore { image, .. } => {
                        if let Some(i) = image_of(f, *image, globals) {
                            uses[i].store = true;
                        }
                    }
                    Statement::ImageAtomic { image, .. } => {
                        if let Some(i) = image_of(f, *image, globals) {
                            uses[i].other = true;
                        }
                    }
                    Statement::Call { arguments, .. } => {
                        for &a in arguments {
                            if let Some(i) = image_of(f, a, globals) {
                                uses[i].other = true;
                            }
                        }
                    }
                    Statement::Block(b) => stack.push(b),
                    Statement::If { accept, reject, .. } => stack.extend([accept, reject]),
                    Statement::Loop {
                        body, continuing, ..
                    } => stack.extend([body, continuing]),
                    Statement::Switch { cases, .. } => stack.extend(cases.iter().map(|c| &c.body)),
                    _ => {}
                }
            }
        }
    }
    uses
}

/// The texel's scalar kind of an image type as the reader gave it.
fn texel_kind(inner: &TypeInner) -> Option<ScalarKind> {
    match *inner {
        TypeInner::Image {
            class: ImageClass::Sampled { kind, .. },
            ..
        } => Some(kind),
        TypeInner::Image {
            class: ImageClass::Storage { format, .. },
            ..
        } => Some(storage_kind(format)),
        _ => None,
    }
}

/// A storage image of the bound view's format (`VariantKey::storage_formats`), with the access the
/// program's uses need. Read-write access exists in WebGPU for 32-bit single-channel formats only.
fn storage_image(
    module: &mut Module,
    variant: &VariantKey,
    var: Handle<GlobalVariable>,
    d: &Declared,
    uses: Uses,
) -> Result<()> {
    let TypeInner::Image { dim, arrayed, .. } = module.types[module.global_variables[var].ty].inner
    else {
        return Err(ConvertError::Malformed("a storage image's type".into()));
    };
    let slot = d.slot(module, var);
    let format = variant
        .storage_formats
        .iter()
        .find(|(s, _)| *s == slot)
        .ok_or(ConvertError::Unsupported(crate::refusal::STORAGE_FORMAT))?
        .1;
    let format = storage_form(format).ok_or(ConvertError::Unsupported(
        crate::refusal::STORAGE_FORMAT_ABSENT,
    ))?;
    let access = match (uses.load, uses.store) {
        (true, false) => naga::StorageAccess::LOAD,
        (false, _) => naga::StorageAccess::STORE,
        (true, true) => {
            use naga::StorageFormat as S;
            if !matches!(format, S::R32Float | S::R32Uint | S::R32Sint) {
                return Err(ConvertError::Unsupported(
                    crate::refusal::READ_WRITE_STORAGE_FORMAT,
                ));
            }
            crate::lower::READ_WRITE
        }
    };
    let ty = module.types.insert(
        Type {
            name: None,
            inner: TypeInner::Image {
                dim,
                arrayed,
                class: ImageClass::Storage { format, access },
            },
        },
        Span::UNDEFINED,
    );
    module.global_variables[var].ty = ty;
    Ok(())
}

/// One typed buffer or storage image read through a buffer, retyped for its route, with the
/// functions its uses need.
struct Texels {
    var: Handle<GlobalVariable>,
    buffer: TexelBuffer,
    /// `vec4` of the texel's scalar, which stores take.
    vec4: Handle<Type>,
    /// A storage image's dimension (2D or 3D: [`super::one_d`] makes 1D ones 2D first) and whether
    /// it is an array; `None` for a typed buffer.
    image: Option<(ImageDimension, bool)>,
    /// Typed buffers: (index) -> vec4. Images: (coordinate, layer if an array) -> vec4.
    load: Option<Handle<Function>>,
    /// As `load`, with the value last.
    store: Option<Handle<Function>>,
    /// Typed buffers: the length. Images: the size query's value.
    length: Option<Handle<Function>>,
    /// Images that are arrays: the layer count.
    layers: Option<Handle<Function>>,
}

/// The scalar of a typed view's words where they are atomic: where an atomic operation uses them
/// (a float view's bits as u32), or where elements narrower than a word are written.
fn word_scalar(uses: Uses, declared: ScalarKind, size: u32) -> Option<Scalar> {
    match (uses.atomic, declared) {
        (true, ScalarKind::Sint) => Some(Scalar::I32),
        (true, _) => Some(Scalar::U32),
        (false, _) => (uses.store && TexelBuffer::narrow(size)).then_some(Scalar::U32),
    }
}

/// Retypes `var` as a storage buffer of words (`atomic` as [`TexelBuffer::words`]) the program
/// reads, and writes where it stores or runs atomics.
fn as_words(module: &mut Module, var: Handle<GlobalVariable>, uses: Uses, atomic: Option<Scalar>) {
    let access = if uses.store || uses.atomic {
        crate::lower::READ_WRITE
    } else {
        naga::StorageAccess::LOAD
    };
    let words = TexelBuffer::words(module, atomic);
    let global = &mut module.global_variables[var];
    global.ty = words;
    global.space = AddressSpace::Storage { access };
}

/// `vec4` of `scalar`.
fn vec4(module: &mut Module, scalar: Scalar) -> Handle<Type> {
    module.types.insert(
        Type {
            name: None,
            inner: TypeInner::Vector {
                size: VectorSize::Quad,
                scalar,
            },
        },
        Span::UNDEFINED,
    )
}

/// Retypes a typed buffer for the variant's route, as the DXBC route declares it.
fn typed_buffer(
    module: &mut Module,
    variant: &VariantKey,
    var: Handle<GlobalVariable>,
    d: &Declared,
    uses: Uses,
    stage: ShaderStage,
) -> Result<(TexelBuffer, Handle<Type>)> {
    let texture = match variant.texel_buffers {
        TexelBufferRoute::Native => {
            return Err(ConvertError::Unsupported(crate::refusal::TYPED_BUFFER));
        }
        TexelBufferRoute::Storage => false,
        TexelBufferRoute::Texture if !d.storage => true,
        TexelBufferRoute::Texture => {
            return Err(ConvertError::Unsupported(
                crate::refusal::TYPED_BUFFER_STORAGE_AS_TEXTURE,
            ));
        }
    };
    if uses.other {
        return Err(ConvertError::Unsupported(crate::refusal::TYPED_BUFFER_USE));
    }
    let formats = if d.storage {
        &variant.storage_formats
    } else {
        &variant.texel_formats
    };
    let slot = d.slot(module, var);
    let format = formats
        .iter()
        .find(|(s, _)| *s == slot)
        .ok_or(ConvertError::Unsupported(
            crate::refusal::TYPED_BUFFER_FORMAT,
        ))?
        .1;
    let declared = texel_kind(&module.types[module.global_variables[var].ty].inner)
        .ok_or_else(|| ConvertError::Malformed("a typed buffer's type".into()))?;
    let layout = TexelBuffer::layout(format)?;
    let atomic = word_scalar(uses, declared, layout.2);
    let place = if texture {
        let ty = module.types.insert(
            Type {
                name: None,
                inner: TypeInner::Image {
                    dim: ImageDimension::D2,
                    arrayed: false,
                    class: ImageClass::Sampled {
                        kind: TexelBuffer::view_kind(&layout),
                        multi: false,
                    },
                },
            },
            Span::UNDEFINED,
        );
        // naga's reader gave it an image's space already.
        module.global_variables[var].ty = ty;
        TexelPlace::Texture
    } else {
        as_words(module, var, uses, atomic);
        TexelPlace::Words
    };
    let binding = module.global_variables[var]
        .binding
        .ok_or_else(|| ConvertError::Malformed("a typed buffer without a binding".into()))?;
    let buffer = TexelBuffer::declared(
        var,
        layout,
        declared,
        atomic,
        place,
        stage,
        binding.group,
        binding.binding,
    );
    let vec4 = vec4(module, buffer.scalar());
    Ok((buffer, vec4))
}

/// Retypes a storage image read and written through a buffer of its texels
/// (`VariantKey::texels_through_buffer`), its format the bound view's, laid out as
/// `HelperValue::TexelLayout` says; as the DXBC route declares it.
fn through_image(
    module: &mut Module,
    variant: &VariantKey,
    var: Handle<GlobalVariable>,
    d: &Declared,
    uses: Uses,
    stage: ShaderStage,
) -> Result<(TexelBuffer, Handle<Type>, (ImageDimension, bool))> {
    let inner = &module.types[module.global_variables[var].ty].inner;
    let TypeInner::Image {
        dim,
        arrayed,
        class,
    } = *inner
    else {
        return Err(ConvertError::Malformed("a storage image's type".into()));
    };
    if class.is_multisampled() {
        return Err(ConvertError::Unsupported(
            crate::refusal::MULTISAMPLED_STORAGE,
        ));
    }
    if dim == ImageDimension::Cube {
        return Err(ConvertError::Malformed("a cube storage image".into()));
    }
    if uses.other {
        return Err(ConvertError::Unsupported(
            crate::refusal::TEXELS_THROUGH_BUFFER_USE,
        ));
    }
    let declared = texel_kind(inner)
        .ok_or_else(|| ConvertError::Malformed("a storage image's type".into()))?;
    let slot = d.slot(module, var);
    let format = variant
        .storage_formats
        .iter()
        .find(|(s, _)| *s == slot)
        .ok_or(ConvertError::Unsupported(crate::refusal::STORAGE_FORMAT))?
        .1;
    let layout = TexelBuffer::layout(format).map_err(|e| match e {
        ConvertError::Unsupported(crate::refusal::TYPED_BUFFER_FORMAT_ABSENT) => {
            ConvertError::Unsupported(crate::refusal::STORAGE_FORMAT_ABSENT)
        }
        e => e,
    })?;
    let atomic = word_scalar(uses, declared, layout.2);
    as_words(module, var, uses, atomic);
    let binding = module.global_variables[var]
        .binding
        .ok_or_else(|| ConvertError::Malformed("a storage image without a binding".into()))?;
    let place = TexelPlace::Image(slot);
    let buffer = TexelBuffer::declared(
        var,
        layout,
        declared,
        atomic,
        place,
        stage,
        binding.group,
        binding.binding,
    );
    let vec4 = vec4(module, buffer.scalar());
    Ok((buffer, vec4, (dim, arrayed)))
}

/// The program's and the bound view's scalar kinds of a storage image read and written natively,
/// where they differ.
fn other_kind(
    module: &Module,
    variant: &VariantKey,
    var: Handle<GlobalVariable>,
    d: &Declared,
) -> Option<(ScalarKind, ScalarKind)> {
    let declared = texel_kind(&module.types[module.global_variables[var].ty].inner)?;
    let slot = d.slot(module, var);
    let &(_, format) = variant.storage_formats.iter().find(|(s, _)| *s == slot)?;
    let view = storage_kind(storage_form(format)?);
    (declared != view).then_some((declared, view))
}

/// Reads and writes of the storage images in `casts` (each with the program's and the view's scalar
/// kinds) by their bits, as Direct3D gives a view of another kind than the declaration's: each load
/// becomes a call of a function loading the view's texel and giving its bits as the program's kind,
/// and each store's value is cast to the view's kind.
fn cast_kinds(
    module: &mut Module,
    casts: &[(Handle<GlobalVariable>, (ScalarKind, ScalarKind))],
    atomics: &mut [TexelAtomic],
) -> Result<()> {
    if casts.is_empty() {
        return Ok(());
    }
    let cast_of = |f: &Function, e: Handle<Expression>| match f.expressions[e] {
        Expression::GlobalVariable(g) => casts.iter().find(|(v, _)| *v == g).copied(),
        _ => None,
    };
    let count = module.functions.len();
    let owners: Vec<Function> = module
        .functions
        .iter()
        .map(|(_, f)| f.clone())
        .chain(module.entry_points.iter().map(|ep| ep.function.clone()))
        .collect();
    // Each load: its owner, the expression, and the function made for it.
    let mut callees: Vec<(String, Function)> = Vec::new();
    let mut sites = Vec::new();
    for (owner, f) in owners.iter().enumerate() {
        for (h, e) in f.expressions.iter() {
            let Expression::ImageLoad {
                image,
                coordinate,
                array_index,
                ..
            } = *e
            else {
                continue;
            };
            let Some((var, (declared, _))) = cast_of(f, image) else {
                continue;
            };
            let operands: Vec<_> = core::iter::once(coordinate).chain(array_index).collect();
            let types = crate::variant::types_of(module, f, &operands)?;
            let out = crate::build::vec4(
                module,
                Scalar {
                    kind: declared,
                    ..Scalar::U32
                },
            );
            let mut b = Builder::new(&alloc::format!("{CAST_LOAD_FUNCTION}{}", var.index()));
            for &ty in &types {
                b.f.arguments.push(naga::FunctionArgument {
                    name: None,
                    ty,
                    binding: None,
                });
            }
            b.f.result = Some(naga::FunctionResult {
                ty: out,
                binding: None,
            });
            let image = b.global(var);
            let coordinate = b.argument(0);
            let array_index = array_index.map(|_| b.argument(1));
            let texel = b.expr(Expression::ImageLoad {
                image,
                coordinate,
                array_index,
                sample: None,
                level: None,
            });
            let value = b.bitcast(texel, declared);
            b.ret(Some(value));
            let callee = b.finish();
            let key = alloc::format!("{callee:?}");
            let at = callees
                .iter()
                .position(|(k, _)| *k == key)
                .unwrap_or_else(|| {
                    callees.push((key, callee));
                    callees.len() - 1
                });
            sites.push((owner, h, at, operands));
        }
    }
    let (made, moved) = functions_first(module, |module| {
        callees
            .into_iter()
            .map(|(_, f)| module.functions.append(f, Span::UNDEFINED))
            .collect::<Vec<_>>()
    });
    remap(atomics, &moved);
    for (owner, _) in owners.iter().enumerate() {
        let f = match owner < count {
            true => &mut module.functions[moved[owner]],
            false => &mut module.entry_points[owner - count].function,
        };
        let calls: Vec<Placed> = sites
            .iter()
            .filter(|s| s.0 == owner)
            .map(|(_, h, at, operands)| Placed {
                result: *h,
                function: made[*at],
                arguments: operands.clone(),
                pre: None,
            })
            .collect();
        place_calls(f, &calls);
        let Function {
            body, expressions, ..
        } = f;
        each_block(body, &mut |block| {
            let cast = |expressions: &naga::Arena<Expression>, s: &Statement| match s {
                Statement::ImageStore { image, .. } => match expressions[*image] {
                    Expression::GlobalVariable(g) => casts
                        .iter()
                        .find(|(v, _)| *v == g)
                        .map(|&(_, (_, view))| view),
                    _ => None,
                },
                _ => None,
            };
            if !block.iter().any(|s| cast(expressions, s).is_some()) {
                return;
            }
            for (mut s, span) in core::mem::take(block).span_into_iter() {
                if let Some(view) = cast(expressions, &s)
                    && let Statement::ImageStore { value, .. } = &mut s
                {
                    let bits = expressions.append(
                        Expression::As {
                            expr: *value,
                            kind: view,
                            convert: None,
                        },
                        Span::UNDEFINED,
                    );
                    block.push(Statement::Emit(Range::new_from_bounds(bits, bits)), span);
                    *value = bits;
                }
                block.push(s, span);
            }
        });
    }
    Ok(())
}

/// The name of a function loading a storage image's texel as another kind, before its variable's
/// index.
const CAST_LOAD_FUNCTION: &str = "storage_load_bits_";

/// The number of coordinate components of a storage image of `dim`.
fn components(dim: ImageDimension) -> u32 {
    match dim {
        ImageDimension::D1 => 1,
        ImageDimension::D2 => 2,
        _ => 3,
    }
}

/// `u32` or a vector of `n` of them.
fn uints(module: &mut Module, n: u32) -> Handle<Type> {
    let inner = match n {
        1 => TypeInner::Scalar(Scalar::U32),
        n => TypeInner::Vector {
            size: match n {
                2 => VectorSize::Bi,
                3 => VectorSize::Tri,
                _ => VectorSize::Quad,
            },
            scalar: Scalar::U32,
        },
    };
    module
        .types
        .insert(Type { name: None, inner }, Span::UNDEFINED)
}

/// A texel's index in the buffer, from its coordinate's `n` u32 components and a layer: as the
/// layout has them, (x, y, layer or depth), a 1D array's layer third.
fn texel_index(
    b: &mut Builder,
    at: Handle<Function>,
    coordinate: Expr,
    n: u32,
    layer: Option<Expr>,
) -> Expr {
    let mut xyz: Vec<Expr> = match n {
        1 => vec![coordinate],
        n => (0..n).map(|i| b.field(coordinate, i)).collect(),
    };
    if let Some(l) = layer {
        while xyz.len() < 2 {
            xyz.push(b.u32(0));
        }
        xyz.push(l);
    }
    while xyz.len() < 3 {
        xyz.push(b.u32(0));
    }
    b.call(at, xyz, true).expect("returns")
}

impl Texels {
    /// Makes the functions a storage image's uses need, over its texel buffer's.
    fn image_functions(&mut self, module: &mut Module, reflection: &mut Reflection, uses: Uses) {
        let (dim, arrayed) = self.image.expect("a storage image");
        let n = components(dim);
        let coordinate_ty = uints(module, n);
        let u32_ty = uints(module, 1);
        let name = alloc::format!("texels_{}", self.var.index());
        let arguments = |b: &mut Builder| {
            let mut names = vec![("coordinate", coordinate_ty)];
            if arrayed {
                names.push(("layer", u32_ty));
            }
            for (name, ty) in names {
                b.f.arguments.push(naga::FunctionArgument {
                    name: Some(name.into()),
                    ty,
                    binding: None,
                });
            }
            let c = b.argument(0);
            let layer = arrayed.then(|| b.argument(1));
            (c, layer)
        };
        if uses.load {
            let at = self.buffer.at(module, reflection);
            let load = self.buffer.load(module, reflection);
            let mut b = Builder::new(&alloc::format!("{name}_load"));
            let (c, layer) = arguments(&mut b);
            b.f.result = Some(naga::FunctionResult {
                ty: self.vec4,
                binding: None,
            });
            let i = texel_index(&mut b, at, c, n, layer);
            let v = b.call(load, vec![i], true);
            b.ret(v);
            self.load = Some(module.functions.append(b.finish(), Span::UNDEFINED));
        }
        if uses.store {
            let at = self.buffer.at(module, reflection);
            let store = self.buffer.store(module, reflection);
            let mut b = Builder::new(&alloc::format!("{name}_store"));
            let (c, layer) = arguments(&mut b);
            b.f.arguments.push(naga::FunctionArgument {
                name: Some("value".into()),
                ty: self.vec4,
                binding: None,
            });
            let value = b.argument(b.f.arguments.len() as u32 - 1);
            let i = texel_index(&mut b, at, c, n, layer);
            b.call(store, vec![i, value], false);
            self.store = Some(module.functions.append(b.finish(), Span::UNDEFINED));
        }
        if uses.size {
            let size = self.buffer.size(module, reflection);
            let shaped = uints(module, n);
            let mut b = Builder::new(&alloc::format!("{name}_size"));
            b.f.result = Some(naga::FunctionResult {
                ty: shaped,
                binding: None,
            });
            let s = b.call(size, Vec::new(), true).expect("returns");
            let v = match n {
                2 => {
                    let x = b.field(s, 0);
                    let y = b.field(s, 1);
                    b.compose(shaped, vec![x, y])
                }
                _ => s,
            };
            b.ret(Some(v));
            self.length = Some(module.functions.append(b.finish(), Span::UNDEFINED));
            if arrayed {
                let mut b = Builder::new(&alloc::format!("{name}_layers"));
                b.f.result = Some(naga::FunctionResult {
                    ty: u32_ty,
                    binding: None,
                });
                let s = b.call(size, Vec::new(), true).expect("returns");
                let v = b.field(s, 2);
                b.ret(Some(v));
                self.layers = Some(module.functions.append(b.finish(), Span::UNDEFINED));
            }
        }
    }

    /// Writes the body of the stand-in `a.function` (taking the texel pointer's coordinate, the value
    /// and any comparand): the operation on the element or texel, by the buffer's atomic function.
    fn atomic(
        &mut self,
        module: &mut Module,
        reflection: &mut Reflection,
        a: &TexelAtomic,
    ) -> Result<()> {
        let fun = self.buffer.atomic(module, reflection, a.fun)?;
        let at = self.image.map(|_| self.buffer.at(module, reflection));
        let stand_in = &module.functions[a.function];
        let (name, arguments, result) = (
            stand_in.name.clone(),
            stand_in.arguments.clone(),
            stand_in.result.clone(),
        );
        let kind = |module: &Module, ty: Handle<Type>| match module.types[ty].inner {
            TypeInner::Scalar(s) | TypeInner::Vector { scalar: s, .. } => Some(s.kind),
            _ => None,
        };
        let coordinate_kind = kind(module, arguments[0].ty)
            .ok_or_else(|| ConvertError::Malformed("a texel pointer's coordinate".into()))?;
        let mut b = Builder::new("");
        b.f.name = name;
        b.f.arguments = arguments.clone();
        b.f.result = result.clone();
        let mut c = b.argument(0);
        if coordinate_kind != ScalarKind::Uint {
            c = b.bitcast(c, ScalarKind::Uint);
        }
        let index = match (self.image, at) {
            (Some((dim, arrayed)), Some(at)) => {
                let n = components(dim);
                let (xyz, layer) = match arrayed {
                    false => (c, None),
                    true => {
                        let ty = uints(module, n);
                        let parts = (0..n).map(|i| b.field(c, i)).collect();
                        let xy = b.compose(ty, parts);
                        let l = b.field(c, n);
                        (xy, Some(l))
                    }
                };
                texel_index(&mut b, at, xyz, n, layer)
            }
            _ => c,
        };
        // dxil-spirv types an atomic's value, comparand and result as the view's texels
        // (`emit_atomic_access_chain`), the scalar the view's words take, so they pass as they are.
        let value = b.argument(1);
        let mut call = vec![index, value];
        let compare = (arguments.len() > 2).then(|| b.argument(2));
        if let Some(c) = compare {
            call.push(c);
        }
        let old = b.call(fun, call, true).expect("returns");
        let r = match (result, compare) {
            (None, _) => None,
            (Some(_), None) => Some(old),
            (Some(r), Some(c)) => {
                let exchanged = b.binary(naga::BinaryOperator::Equal, old, c);
                Some(b.compose(r.ty, vec![old, exchanged]))
            }
        };
        b.ret(r);
        module.functions[a.function] = b.finish();
        Ok(())
    }
}

/// What one function does with typed views, read while they still have their image types.
#[derive(Default)]
struct Plan {
    /// (load, the view, its coordinate, its layer)
    loads: Vec<(Handle<Expression>, usize, Operand, Option<Operand>)>,
    /// (query, the view, whether it is the layer count)
    sizes: Vec<(Handle<Expression>, usize, bool)>,
    stores: Vec<Store>,
}

/// An operand of a texel function and whether it is signed.
type Operand = (Handle<Expression>, bool);

/// A store into a typed view.
struct Store {
    view: usize,
    coordinate: Operand,
    layer: Option<Operand>,
    value: Handle<Expression>,
    /// The value's components.
    components: u32,
}

fn plan(
    module: &Module,
    f: &Function,
    globals: &[(Handle<GlobalVariable>, Declared)],
    typed: &[Option<usize>],
) -> Result<Plan> {
    let view = |e| image_of(f, e, globals).and_then(|i| typed[i]);
    let mut typifier = naga::front::Typifier::new();
    let ctx = naga::proc::ResolveContext::with_locals(module, &f.local_variables, &f.arguments);
    let mut kind = |e: Handle<Expression>| -> Result<(bool, u32)> {
        typifier
            .grow(e, &f.expressions, &ctx)
            .map_err(|e| ConvertError::Malformed(alloc::format!("{e}")))?;
        Ok(match *typifier.get(e, &module.types) {
            TypeInner::Scalar(s) => (s.kind == ScalarKind::Sint, 1),
            TypeInner::Vector { size, scalar } => (scalar.kind == ScalarKind::Sint, size as u32),
            _ => return Err(ConvertError::Malformed("a typed view's operand".into())),
        })
    };
    let mut plan = Plan::default();
    for (h, e) in f.expressions.iter() {
        match *e {
            Expression::ImageLoad {
                image,
                coordinate,
                array_index,
                ..
            } => {
                if let Some(t) = view(image) {
                    let c = (coordinate, kind(coordinate)?.0);
                    let layer = match array_index {
                        Some(l) => Some((l, kind(l)?.0)),
                        None => None,
                    };
                    plan.loads.push((h, t, c, layer));
                }
            }
            Expression::ImageQuery { image, query } => {
                if let Some(t) = view(image) {
                    plan.sizes.push((h, t, query == ImageQuery::NumLayers));
                }
            }
            _ => {}
        }
    }
    // The stores in the order `each_block` meets them, which [`rewrite`] meets them in too.
    let mut stores = Vec::new();
    let mut body = f.body.clone();
    each_block(&mut body, &mut |block| {
        for s in block.iter() {
            if let Statement::ImageStore {
                image,
                coordinate,
                array_index,
                value,
            } = *s
                && let Some(t) = view(image)
            {
                stores.push((t, coordinate, array_index, value));
            }
        }
    });
    for (t, coordinate, layer, value) in stores {
        let coordinate = (coordinate, kind(coordinate)?.0);
        let layer = match layer {
            Some(l) => Some((l, kind(l)?.0)),
            None => None,
        };
        let components = kind(value)?.1;
        plan.stores.push(Store {
            view: t,
            coordinate,
            layer,
            value,
            components,
        });
    }
    Ok(plan)
}

/// Appends `e` to `f`'s expressions.
fn append(f: &mut Function, e: Expression) -> Handle<Expression> {
    f.expressions.append(e, Span::UNDEFINED)
}

/// The operands as the texel functions' u32 values, appended where signed, with the range of what
/// was appended.
fn unsigned(
    f: &mut Function,
    operands: &[Operand],
) -> (Vec<Handle<Expression>>, Option<Range<Expression>>) {
    let start = f.expressions.len();
    let values = operands
        .iter()
        .map(|&(e, signed)| match signed {
            false => e,
            true => append(
                f,
                Expression::As {
                    expr: e,
                    kind: ScalarKind::Uint,
                    convert: None,
                },
            ),
        })
        .collect();
    let end = f.expressions.len();
    let range =
        (end > start).then(|| Range::from_index_range(start as u32..end as u32, &f.expressions));
    (values, range)
}

/// Rewrites the typed views' loads, size queries and stores in `f` as calls of their functions.
fn rewrite(f: &mut Function, plan: &Plan, typed: &[Texels]) {
    let mut calls = Vec::new();
    for &(h, t, coordinate, layer) in &plan.loads {
        let operands: Vec<Operand> = core::iter::once(coordinate).chain(layer).collect();
        let (arguments, pre) = unsigned(f, &operands);
        calls.push(Placed {
            result: h,
            function: typed[t].load.expect("made for its loads"),
            arguments,
            pre,
        });
    }
    for &(h, t, layers) in &plan.sizes {
        let function = match layers {
            true => typed[t].layers,
            false => typed[t].length,
        };
        calls.push(Placed {
            result: h,
            function: function.expect("made for its queries"),
            arguments: Vec::new(),
            pre: None,
        });
    }
    place_calls(f, &calls);
    // Each store's operands and value, appended now and emitted just before its call: the zero
    // literal (never emitted) first, then the emitted expressions in one range.
    let mut stores = Vec::new();
    for s in &plan.stores {
        let t = s.view;
        let zero = (s.components != 4).then(|| {
            append(
                f,
                Expression::Literal(match typed[t].buffer.scalar().kind {
                    ScalarKind::Float => Literal::F32(0.0),
                    ScalarKind::Sint => Literal::I32(0),
                    _ => Literal::U32(0),
                }),
            )
        });
        let start = f.expressions.len();
        let operands: Vec<Operand> = core::iter::once(s.coordinate).chain(s.layer).collect();
        let (mut arguments, _) = unsigned(f, &operands);
        let padded = match zero {
            None => s.value,
            Some(zero) => {
                let parts = (0..4)
                    .map(|c| match (c < s.components, s.components) {
                        (true, 1) => s.value,
                        (true, _) => append(
                            f,
                            Expression::AccessIndex {
                                base: s.value,
                                index: c,
                            },
                        ),
                        (false, _) => zero,
                    })
                    .collect();
                append(
                    f,
                    Expression::Compose {
                        ty: typed[t].vec4,
                        components: parts,
                    },
                )
            }
        };
        arguments.push(padded);
        let end = f.expressions.len();
        let range = (end > start)
            .then(|| Range::from_index_range(start as u32..end as u32, &f.expressions));
        stores.push((s, arguments, range));
    }
    let Function {
        body, expressions, ..
    } = f;
    // The n-th store into a typed view met here is the plan's n-th ([`plan`] meets them in this order).
    let typed_store = |s: &Statement| {
        matches!(*s, Statement::ImageStore { image, .. }
            if matches!(expressions[image], Expression::GlobalVariable(g) if typed.iter().any(|t| t.var == g)))
    };
    let mut next = 0;
    each_block(body, &mut |block| {
        if !block.iter().any(typed_store) {
            return;
        }
        for (s, span) in core::mem::take(block).span_into_iter() {
            if !typed_store(&s) {
                block.push(s, span);
                continue;
            }
            let (st, arguments, range) = &stores[next];
            next += 1;
            if let Some(r) = range {
                block.push(Statement::Emit(r.clone()), span);
            }
            block.push(
                Statement::Call {
                    function: typed[st.view].store.expect("made for its stores"),
                    arguments: arguments.clone(),
                    result: None,
                },
                span,
            );
        }
    });
}

/// An unordered access view's counter, which dxil-spirv declares as a typed buffer: the interface's
/// counter, one atomic word at the counter binding of the view's slot, which only atomic operations
/// use.
fn counter(module: &mut Module, var: Handle<GlobalVariable>, uses: Uses) -> Result<()> {
    if uses.load || uses.store || uses.size || uses.other {
        return Err(ConvertError::Unsupported(crate::refusal::COUNTER_USE));
    }
    let ty = module.types.insert(
        Type {
            name: None,
            inner: TypeInner::Atomic(Scalar::U32),
        },
        Span::UNDEFINED,
    );
    let global = &mut module.global_variables[var];
    global.ty = ty;
    global.space = AddressSpace::Storage {
        access: crate::lower::READ_WRITE,
    };
    Ok(())
}

/// Writes the body of the stand-in `a.function` on counter `var`: the operation on its word.
fn counter_atomic(module: &mut Module, var: Handle<GlobalVariable>, a: &TexelAtomic) -> Result<()> {
    if matches!(a.fun, AtomicFunction::Exchange { compare: Some(_) }) {
        return Err(ConvertError::Malformed("a counter compared".into()));
    }
    let stand_in = &module.functions[a.function];
    let (name, arguments, result) = (
        stand_in.name.clone(),
        stand_in.arguments.clone(),
        stand_in.result.clone(),
    );
    let signed = matches!(
        module.types[arguments[1].ty].inner,
        TypeInner::Scalar(Scalar {
            kind: ScalarKind::Sint,
            ..
        })
    );
    let u32_ty = uints(module, 1);
    let mut b = Builder::new("");
    b.f.name = name;
    b.f.arguments = arguments;
    b.f.result = result.clone();
    let p = b.global(var);
    let mut value = b.argument(1);
    if signed {
        value = b.bitcast(value, ScalarKind::Uint);
    }
    let old = b.expr(Expression::AtomicResult {
        ty: u32_ty,
        comparison: false,
    });
    b.stmt(Statement::Atomic {
        pointer: p,
        fun: a.fun,
        value,
        result: Some(old),
    });
    let old = match signed {
        true => b.bitcast(old, ScalarKind::Sint),
        false => old,
    };
    b.ret(result.map(|_| old));
    module.functions[a.function] = b.finish();
    Ok(())
}

/// Moves each stand-in of `atomics` where `moved` (a [`functions_first`] result) put it.
pub(super) fn remap(atomics: &mut [TexelAtomic], moved: &[Handle<Function>]) {
    for a in atomics {
        a.function = moved[a.function.index()];
    }
}

/// Whether a storage image (never a typed buffer, `buffer`) at `slot` is read through a buffer of
/// its texels: its bit of `through` is set. A slot past the mask's 64 never is.
fn through_buffer(buffer: bool, slot: u32, through: u64) -> bool {
    !buffer && crate::variant::in_set(through.into(), slot)
}

/// Brings the reader's typed buffers and storage images to their final forms: typed buffers by the
/// variant's route, storage images read through buffers where the variant says, other storage
/// images of the bound views' formats, and the stand-ins of `atomics` written. Atomic operations on a
/// storage image are refused unless it is read through a buffer. Runs after the bindings are
/// numbered and the helper block for the draw's bases is made.
pub(crate) fn finish(
    module: &mut Module,
    variant: &VariantKey,
    globals: &[(Handle<GlobalVariable>, Declared)],
    atomics: &mut [TexelAtomic],
    stage: ShaderStage,
    reflection: &mut Reflection,
) -> Result<()> {
    if globals.is_empty() {
        return Ok(());
    }
    let through = |module: &Module, i: usize| {
        let (var, d) = &globals[i];
        through_buffer(
            d.buffer,
            d.slot(module, *var),
            variant.texels_through_buffer,
        )
    };
    let casts: Vec<_> = globals
        .iter()
        .enumerate()
        .filter(|&(i, (_, d))| d.set != super::COUNTER && !d.buffer && !through(module, i))
        .filter_map(|(_, &(var, ref d))| other_kind(module, variant, var, d).map(|k| (var, k)))
        .collect();
    cast_kinds(module, &casts, atomics)?;
    let uses = uses(module, globals, atomics);
    // Plans are read while the views still have their image types.
    let mut typed_at = vec![None; globals.len()];
    let mut n = 0;
    for (i, (_, d)) in globals.iter().enumerate() {
        if d.set != super::COUNTER && (d.buffer || through(module, i)) {
            typed_at[i] = Some(n);
            n += 1;
        }
    }
    let functions: Vec<Plan> = module
        .functions
        .iter()
        .map(|(_, f)| plan(module, f, globals, &typed_at))
        .collect::<Result<_>>()?;
    let entry_points: Vec<Plan> = module
        .entry_points
        .iter()
        .map(|ep| plan(module, &ep.function, globals, &typed_at))
        .collect::<Result<_>>()?;
    let mut views = Vec::new();
    let mut counters = Vec::new();
    for (i, (var, d)) in globals.iter().enumerate() {
        if d.set == super::COUNTER {
            counter(module, *var, uses[i])?;
            counters.push(*var);
        } else if d.buffer {
            let (buffer, vec4) = typed_buffer(module, variant, *var, d, uses[i], stage)?;
            views.push((i, buffer, vec4, None));
        } else if through(module, i) {
            let (buffer, vec4, image) = through_image(module, variant, *var, d, uses[i], stage)?;
            views.push((i, buffer, vec4, Some(image)));
        } else if uses[i].atomic {
            // WebGPU has no atomics on storage textures.
            return Err(ConvertError::Unsupported(
                crate::refusal::STORAGE_IMAGE_ATOMICS,
            ));
        } else {
            // dxil-spirv's own format (R32 where the program reads) is not the view's.
            storage_image(module, variant, *var, d, uses[i])?;
        }
    }
    if views.is_empty() && atomics.is_empty() {
        return Ok(());
    }
    let (typed, moved) = functions_first(module, |module| {
        views
            .into_iter()
            .map(|(i, buffer, vec4, image)| -> Result<Texels> {
                let u = uses[i];
                let mut t = Texels {
                    var: globals[i].0,
                    buffer,
                    vec4,
                    image,
                    load: None,
                    store: None,
                    length: None,
                    layers: None,
                };
                match image {
                    Some(_) => t.image_functions(module, reflection, u),
                    None => {
                        t.load = u.load.then(|| t.buffer.load(module, reflection));
                        t.store = u.store.then(|| t.buffer.store(module, reflection));
                        t.length = u.size.then(|| t.buffer.length(module, reflection));
                    }
                }
                // The functions the stand-ins call, made here so they precede them.
                for a in atomics.iter().filter(|a| a.image == t.var) {
                    t.buffer.atomic(module, reflection, a.fun)?;
                    if image.is_some() {
                        t.buffer.at(module, reflection);
                    }
                }
                Ok(t)
            })
            .collect::<Result<Vec<_>>>()
    });
    let mut typed = typed?;
    remap(atomics, &moved);
    for a in atomics.iter() {
        if counters.contains(&a.image) {
            counter_atomic(module, a.image, a)?;
            continue;
        }
        let t = typed
            .iter_mut()
            .find(|t| t.var == a.image)
            .ok_or(ConvertError::Unsupported(crate::refusal::TEXEL_POINTER_USE))?;
        t.atomic(module, reflection, a)?;
    }
    for (plan, h) in functions.iter().zip(moved) {
        rewrite(&mut module.functions[h], plan, &typed);
    }
    for (plan, ep) in entry_points.iter().zip(module.entry_points.iter_mut()) {
        rewrite(&mut ep.function, plan, &typed);
    }
    Ok(())
}

/// A structure WGSL can name in place of a predeclared one (an atomic compare-exchange's result,
/// which WGSL spells only as the built-in's return): the same members under a declared name.
fn spelled(module: &mut Module, ty: Handle<Type>) -> Handle<Type> {
    if !module
        .special_types
        .predeclared_types
        .values()
        .any(|&t| t == ty)
    {
        return ty;
    }
    let inner = module.types[ty].inner.clone();
    module.types.insert(
        Type {
            name: Some(COMPARE_EXCHANGE_RESULT.into()),
            inner,
        },
        Span::UNDEFINED,
    )
}

/// The declared name of a compare-exchange's result returned from a function.
const COMPARE_EXCHANGE_RESULT: &str = "CompareExchangeResult";

#[cfg(test)]
mod tests {
    use super::STORAGE;
    use crate::ConvertError;
    use alloc::vec::Vec;
    use naga::{
        AddressSpace, Block, Expression, Function, GlobalVariable, Handle, ImageDimension, Literal,
        Module, Scalar, ScalarKind, Span, Statement, Type, TypeInner,
    };

    /// A module of the WGSL `text` and its first global.
    fn parsed(text: &str) -> (Module, Handle<GlobalVariable>) {
        let m = naga::front::wgsl::parse_str(text).expect("parses");
        let g = m.global_variables.iter().next().expect("a global").0;
        (m, g)
    }

    /// A storage image at binding 0, read and written.
    const IMAGE: &str = "@group(0) @binding(0) var image: texture_storage_2d<r32uint, read_write>;";

    /// An atomic addition on a texel pointer into `g`, inside a block made by `wrap` (given the
    /// block and a u32 literal), is found wherever it stands: in a block, either arm of an `if`, a
    /// loop's body or its continuing, or a switch case.
    #[test]
    fn a_texel_atomic_in_any_nested_block_is_found() {
        use super::found_in;
        use naga::{SwitchCase, SwitchValue};
        let (m, g) = parsed(IMAGE);
        let wraps: [fn(Block, Handle<Expression>) -> Statement; 6] = [
            |b, _| Statement::Block(b),
            |b, c| Statement::If {
                condition: c,
                accept: b,
                reject: Block::new(),
            },
            |b, c| Statement::If {
                condition: c,
                accept: Block::new(),
                reject: b,
            },
            |b, _| Statement::Loop {
                body: b,
                continuing: Block::new(),
                break_if: None,
            },
            |b, _| Statement::Loop {
                body: Block::new(),
                continuing: b,
                break_if: None,
            },
            |b, c| Statement::Switch {
                selector: c,
                cases: alloc::vec![SwitchCase {
                    value: SwitchValue::Default,
                    body: b,
                    fall_through: false,
                }],
            },
        ];
        for (k, wrap) in wraps.into_iter().enumerate() {
            let mut f = Function::default();
            let image = f
                .expressions
                .append(Expression::GlobalVariable(g), Span::UNDEFINED);
            let one = f
                .expressions
                .append(Expression::Literal(Literal::U32(1)), Span::UNDEFINED);
            let pointer = f.expressions.append(
                Expression::Access {
                    base: image,
                    index: one,
                },
                Span::UNDEFINED,
            );
            let mut inner = Block::new();
            inner.push(
                Statement::Atomic {
                    pointer,
                    fun: naga::AtomicFunction::Add,
                    value: one,
                    result: None,
                },
                Span::UNDEFINED,
            );
            f.body.push(wrap(inner, one), Span::UNDEFINED);
            assert_eq!(found_in(&m, &f).map(|found| found.len()), Ok(1), "{k}");
        }
    }

    /// Texel atomics are looked for in every function and every entry point: with no function, the
    /// one entry point's; with two functions, still the entry point's.
    #[test]
    fn texel_atomics_are_found_in_entry_points_after_any_number_of_functions() {
        use super::texel_atomics;
        for functions in ["", "fn a() {} fn b() {}"] {
            let (mut m, g) = parsed(&alloc::format!(
                "{IMAGE} {functions} @compute @workgroup_size(1) fn main() {{}}"
            ));
            let f = &mut m.entry_points[0].function;
            let image = f
                .expressions
                .append(Expression::GlobalVariable(g), Span::UNDEFINED);
            let one = f
                .expressions
                .append(Expression::Literal(Literal::U32(1)), Span::UNDEFINED);
            let pointer = f.expressions.append(
                Expression::Access {
                    base: image,
                    index: one,
                },
                Span::UNDEFINED,
            );
            f.body.push(
                Statement::Atomic {
                    pointer,
                    fun: naga::AtomicFunction::Add,
                    value: one,
                    result: None,
                },
                Span::UNDEFINED,
            );
            let found: Vec<_> = texel_atomics(&mut m)
                .expect("converted")
                .iter()
                .map(|a| (a.image, a.fun))
                .collect();
            assert_eq!(found, [(g, naga::AtomicFunction::Add)], "{functions}");
        }
    }

    /// Each use of an image counts as what it is, in any nested block too (a block, either arm of an
    /// `if`, a loop's body or its continuing, a switch case): a size query as a size, a
    /// level count, a sample, an atomic operation or passing it to a function as another use, a
    /// store as a store. The order is (load, store, size, atomic, other) for the storage image, the
    /// sampled one and the written one.
    #[test]
    fn every_use_of_an_image_is_counted_wherever_it_stands() {
        use super::{Declared, uses};
        let flags = |body: &str| {
            let (m, _) = parsed(&alloc::format!(
                "@group(0) @binding(0) var image: texture_storage_2d<r32uint, atomic>;
                 @group(0) @binding(1) var sampled: texture_2d<f32>;
                 @group(0) @binding(2) var written: texture_storage_2d<r32uint, write>;
                 @group(0) @binding(3) var s: sampler;
                 fn take(t: texture_2d<f32>) {{ _ = textureNumLevels(t); }}
                 @compute @workgroup_size(1) fn main() {{ {body} }}"
            ));
            let globals: Vec<_> = m
                .global_variables
                .iter()
                .filter(|(_, v)| !matches!(m.types[v.ty].inner, TypeInner::Sampler { .. }))
                .map(|(h, v)| (h, Declared::storage_image(v.binding.expect("bound"))))
                .collect();
            uses(&m, &globals, &[])
                .iter()
                .map(|u| (u.load, u.store, u.size, u.atomic, u.other))
                .collect::<Vec<_>>()
        };
        let none = (false, false, false, false, false);
        let other = (false, false, false, false, true);
        assert_eq!(
            flags("_ = textureDimensions(sampled);"),
            [none, (false, false, true, false, false), none]
        );
        assert_eq!(flags("_ = textureNumLevels(sampled);"), [none, other, none]);
        assert_eq!(
            flags("_ = textureSampleLevel(sampled, s, vec2f(), 0.0);"),
            [none, other, none]
        );
        assert_eq!(flags("take(sampled);"), [none, other, none]);
        assert_eq!(
            flags("textureAtomicAdd(image, vec2i(), 1u);"),
            [other, none, none]
        );
        let store = "textureStore(written, vec2i(), vec4u());";
        for body in [
            alloc::format!("{{ {store} }}"),
            alloc::format!("if true {{ {store} }}"),
            alloc::format!("if false {{ }} else {{ {store} }}"),
            alloc::format!("loop {{ {store} break; }}"),
            alloc::format!("loop {{ continuing {{ {store} break if true; }} }}"),
            alloc::format!("switch 1 {{ default {{ {store} }} }}"),
        ] {
            assert_eq!(
                flags(body.as_str()),
                [none, none, (false, true, false, false, false)],
                "{body}"
            );
        }
    }

    /// A typed view's words are atomic where atomic operations use them (signed for a signed view,
    /// else unsigned), or where elements narrower than a word are stored; never for a store of
    /// whole words, or for narrow elements only read.
    #[test]
    fn a_typed_views_words_are_atomic_where_operations_or_narrow_stores_need_it() {
        use super::{Uses, word_scalar};
        let stored = Uses {
            store: true,
            ..Uses::default()
        };
        let atomic = Uses {
            atomic: true,
            ..Uses::default()
        };
        assert_eq!(word_scalar(stored, ScalarKind::Float, 4), None);
        assert_eq!(word_scalar(stored, ScalarKind::Float, 2), Some(Scalar::U32));
        assert_eq!(word_scalar(Uses::default(), ScalarKind::Float, 2), None);
        assert_eq!(word_scalar(atomic, ScalarKind::Sint, 4), Some(Scalar::I32));
        assert_eq!(word_scalar(atomic, ScalarKind::Float, 4), Some(Scalar::U32));
    }

    /// The texture route takes only read-only typed buffers: a written one is refused by name, and
    /// a read-only one goes on to look for its format (which this variant lacks).
    #[test]
    fn the_texture_route_refuses_a_written_typed_buffer() {
        use super::{Declared, Uses, typed_buffer};
        use wcontainers_gpu::reflect::{TexelBufferRoute, VariantKey};
        use wcontainers_gpu::shader::ShaderStage;
        let (m, g) = parsed(IMAGE);
        let variant = VariantKey {
            texel_buffers: TexelBufferRoute::Texture,
            ..VariantKey::default()
        };
        let buffer = |storage| Declared {
            set: 0,
            binding: 0,
            storage,
            buffer: true,
        };
        let refusal = |storage| {
            typed_buffer(
                &mut m.clone(),
                &variant,
                g,
                &buffer(storage),
                Uses::default(),
                ShaderStage::Compute,
            )
            .map(|_| ())
        };
        assert_eq!(
            refusal(true),
            Err(ConvertError::Unsupported(
                crate::refusal::TYPED_BUFFER_STORAGE_AS_TEXTURE
            ))
        );
        assert_eq!(
            refusal(false),
            Err(ConvertError::Unsupported(
                crate::refusal::TYPED_BUFFER_FORMAT
            ))
        );
    }

    /// A storage image's coordinate has one component in 1D, two in 2D and three in 3D.
    #[test]
    fn a_storage_images_coordinate_has_a_component_per_dimension() {
        use super::components;
        assert_eq!(
            [ImageDimension::D1, ImageDimension::D2, ImageDimension::D3].map(components),
            [1, 2, 3]
        );
    }

    /// A texel's index is asked for with (x, y, layer or depth): a 1D array's layer third after a
    /// zero, a 2D array's third, a 2D image's third a zero.
    #[test]
    fn a_texels_index_takes_the_layer_third() {
        use super::texel_index;
        use crate::build::Builder;
        let mut m = Module::default();
        let at = m.functions.append(Function::default(), Span::UNDEFINED);
        // (coordinate components, with a layer) -> the arguments: the coordinate's own (`c`, or its
        // field i as `F(i)`), the layer (`L`) or a zero (`Z`).
        #[derive(Debug, PartialEq)]
        enum A {
            C,
            F(u32),
            L,
            Z,
        }
        for (n, layer, expected) in [
            (1, true, alloc::vec![A::C, A::Z, A::L]),
            (1, false, alloc::vec![A::C, A::Z, A::Z]),
            (2, true, alloc::vec![A::F(0), A::F(1), A::L]),
            (2, false, alloc::vec![A::F(0), A::F(1), A::Z]),
        ] {
            let mut b = Builder::new("index");
            let c = b.argument(0);
            let l = b.argument(1);
            texel_index(&mut b, at, c, n, layer.then_some(l));
            let f = b.finish();
            let arguments = f
                .body
                .iter()
                .find_map(|s| match s {
                    Statement::Call { arguments, .. } => Some(arguments.clone()),
                    _ => None,
                })
                .expect("a call");
            let read: Vec<A> = arguments
                .iter()
                .map(|&e| match f.expressions[e] {
                    _ if e == c => A::C,
                    _ if e == l => A::L,
                    Expression::AccessIndex { base, index } if base == c => A::F(index),
                    Expression::Literal(Literal::U32(0)) => A::Z,
                    ref other => panic!("{other:?}"),
                })
                .collect();
            assert_eq!(read, expected, "{n} {layer}");
        }
    }

    /// A view's counter takes atomic operations only: a load, store, size query or other use is
    /// refused, each alone; atomic operations make it one atomic word, read and written.
    #[test]
    fn a_counter_takes_atomic_operations_only() {
        use super::{Uses, counter};
        let (m, g) = parsed(IMAGE);
        let refused = Err(ConvertError::Unsupported(crate::refusal::COUNTER_USE));
        let none = Uses::default();
        for (k, uses) in [
            Uses { load: true, ..none },
            Uses {
                store: true,
                ..none
            },
            Uses { size: true, ..none },
            Uses {
                other: true,
                ..none
            },
        ]
        .into_iter()
        .enumerate()
        {
            assert_eq!(counter(&mut m.clone(), g, uses), refused, "{k}");
        }
        let mut m = m;
        assert_eq!(
            counter(
                &mut m,
                g,
                Uses {
                    atomic: true,
                    ..none
                }
            ),
            Ok(())
        );
        let v = &m.global_variables[g];
        assert_eq!(m.types[v.ty].inner, TypeInner::Atomic(Scalar::U32));
        assert_eq!(
            v.space,
            AddressSpace::Storage {
                access: crate::lower::READ_WRITE
            }
        );
    }

    /// A compare-exchange's predeclared result gets a declared name with the same members; any
    /// other type is kept as it is.
    #[test]
    fn only_a_predeclared_result_is_spelled_by_a_declared_name() {
        use super::{COMPARE_EXCHANGE_RESULT, spelled};
        let mut m = Module::default();
        let plain = m.types.insert(
            Type {
                name: None,
                inner: TypeInner::Scalar(Scalar::U32),
            },
            Span::UNDEFINED,
        );
        assert_eq!(spelled(&mut m, plain), plain);
        let result = m.generate_predeclared_type(
            naga::PredeclaredType::AtomicCompareExchangeWeakResult(Scalar::U32),
        );
        let named = spelled(&mut m, result);
        assert_eq!(
            m.types[named].name.as_deref(),
            Some(COMPARE_EXCHANGE_RESULT)
        );
        assert_eq!(m.types[named].inner, m.types[result].inner);
    }

    /// The elements of an array of views take the array's own declaration, wherever it stands in
    /// the list: a typed buffer array at binding 2 listed after a storage image at binding 5 gives
    /// its elements 7 and 8 its own kind and set, never the image's.
    #[test]
    fn an_arrays_elements_take_its_own_declaration() {
        use super::{Declared, declare_elements};
        let image = Declared {
            set: 1,
            binding: 5,
            storage: true,
            buffer: false,
        };
        let buffers = Declared {
            set: 3,
            binding: 2,
            storage: false,
            buffer: true,
        };
        let mut declared = alloc::vec![image, buffers];
        let array = naga::ResourceBinding {
            group: 3,
            binding: 2,
        };
        declare_elements(&mut declared, array, 7..9);
        let kinds: alloc::vec::Vec<_> = declared
            .iter()
            .map(|d| (d.set, d.binding, d.storage, d.buffer))
            .collect();
        assert_eq!(
            kinds,
            [
                (1, 5, true, false),
                (3, 2, false, true),
                (3, 7, false, true),
                (3, 8, false, true)
            ]
        );
        // An array no declaration names declares nothing.
        let none = naga::ResourceBinding {
            group: 0,
            binding: 4,
        };
        declare_elements(&mut declared, none, 9..10);
        assert_eq!(declared.len(), 4);
    }

    /// A fragment program sampling a texture through a storage texture in the sampler's place, as
    /// damaged DXIL once made dxil-spirv write: the carried SPIR-V reader refuses it with an error
    /// instead of panicking (which ends a WebAssembly instance).
    #[test]
    fn a_sample_through_no_sampler_is_an_error_of_the_reader() -> Result<(), rspirv::dr::Error> {
        use rspirv::binary::Assemble;
        use rspirv::dr::Operand;
        use spirv::{
            AddressingModel, Capability, Decoration, Dim, ExecutionMode, ExecutionModel,
            FunctionControl, ImageFormat, MemoryModel, StorageClass,
        };
        /// `Sampled` of an image used with a sampler.
        const WITH_SAMPLER: u32 = 1;
        let mut b = rspirv::dr::Builder::new();
        b.capability(Capability::Shader);
        b.memory_model(AddressingModel::Logical, MemoryModel::GLSL450);
        let void = b.type_void();
        let function_type = b.type_function(void, []);
        let float = b.type_float(32, None);
        let vec2 = b.type_vector(float, 2);
        let vec4 = b.type_vector(float, 4);
        let mut image =
            |sampled, format| b.type_image(float, Dim::Dim2D, 0, 0, 0, sampled, format, None);
        let texture_type = image(WITH_SAMPLER, ImageFormat::Unknown);
        let storage_type = image(STORAGE, ImageFormat::R32f);
        let sampled_type = b.type_sampled_image(texture_type);
        let uniform = StorageClass::UniformConstant;
        let texture_pointer = b.type_pointer(None, uniform, texture_type);
        let storage_pointer = b.type_pointer(None, uniform, storage_type);
        let output_pointer = b.type_pointer(None, StorageClass::Output, vec4);
        let texture = b.variable(texture_pointer, None, uniform, None);
        let storage = b.variable(storage_pointer, None, uniform, None);
        let output = b.variable(output_pointer, None, StorageClass::Output, None);
        b.decorate(output, Decoration::Location, [Operand::LiteralBit32(0)]);
        for (binding, variable) in [texture, storage].into_iter().enumerate() {
            let binding = u32::try_from(binding).unwrap();
            b.decorate(
                variable,
                Decoration::DescriptorSet,
                [Operand::LiteralBit32(0)],
            );
            b.decorate(
                variable,
                Decoration::Binding,
                [Operand::LiteralBit32(binding)],
            );
        }
        let zero = b.constant_bit32(float, 0);
        let coordinate = b.constant_composite(vec2, [zero, zero]);
        let main = b.begin_function(void, None, FunctionControl::NONE, function_type)?;
        b.begin_block(None)?;
        let texture_value = b.load(texture_type, None, texture, None, [])?;
        let storage_value = b.load(storage_type, None, storage, None, [])?;
        let sampled = b.sampled_image(sampled_type, None, texture_value, storage_value)?;
        let colour = b.image_sample_implicit_lod(vec4, None, sampled, coordinate, None, [])?;
        b.store(output, colour, None, [])?;
        b.ret()?;
        b.end_function()?;
        b.entry_point(ExecutionModel::Fragment, main, crate::ENTRY_POINT, [output]);
        b.execution_mode(main, ExecutionMode::OriginUpperLeft, []);
        let words = b.module().assemble();

        let bytes: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
        let options = naga::front::spv::Options::default();
        let read = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            naga::front::spv::parse_u8_slice(&bytes, &options)
        }));
        assert!(
            matches!(
                read,
                Ok(Err(naga::front::spv::Error::InvalidImageExpression(_)))
            ),
            "{read:?}"
        );
        Ok(())
    }

    /// Each texel pointer serves exactly one atomic operation: one pointer per operation is found,
    /// in each; a pointer loaded instead of operated on, or one serving two operations, is refused.
    #[test]
    fn each_texel_pointer_serves_one_atomic_operation() {
        use super::{found_in, texel_pointer};
        use naga::{Expression, Function, Span, Statement};
        let m = naga::front::wgsl::parse_str(
            "@group(0) @binding(0) var image: texture_storage_2d<r32uint, read_write>;",
        )
        .expect("parses");
        let g = m.global_variables.iter().next().expect("image").0;
        // `operations[k]` is how many atomic operations use pointer k; `loaded` adds a plain load of
        // pointer 0.
        let function = |operations: &[usize], loaded: bool| {
            let mut f = Function::default();
            let image = f
                .expressions
                .append(Expression::GlobalVariable(g), Span::UNDEFINED);
            let one = f
                .expressions
                .append(Expression::Literal(naga::Literal::U32(1)), Span::UNDEFINED);
            let pointers: alloc::vec::Vec<_> = operations
                .iter()
                .map(|_| {
                    f.expressions.append(
                        Expression::Access {
                            base: image,
                            index: one,
                        },
                        Span::UNDEFINED,
                    )
                })
                .collect();
            for (&pointer, &n) in pointers.iter().zip(operations) {
                for _ in 0..n {
                    f.body.push(
                        Statement::Atomic {
                            pointer,
                            fun: naga::AtomicFunction::Add,
                            value: one,
                            result: None,
                        },
                        Span::UNDEFINED,
                    );
                }
            }
            if loaded {
                f.expressions.append(
                    Expression::Load {
                        pointer: pointers[0],
                    },
                    Span::UNDEFINED,
                );
            }
            assert!(
                pointers
                    .iter()
                    .all(|&p| texel_pointer(&m, &f, p) == Some((g, one)))
            );
            f
        };
        let found = |operations: &[usize], loaded| {
            found_in(&m, &function(operations, loaded)).map(|found| found.len())
        };
        let refused = Err(crate::ConvertError::Unsupported(
            crate::refusal::TEXEL_POINTER_USE,
        ));
        assert_eq!(found(&[1], false), Ok(1));
        assert_eq!(found(&[1, 1], false), Ok(2));
        assert_eq!(found(&[1, 0], false), refused);
        assert_eq!(found(&[2], false), refused);
        assert_eq!(found(&[0], true), refused);
        // One pointer serving two operations beside one serving none: as many pointers as
        // operations, yet refused.
        assert_eq!(found(&[2, 0], false), refused);
        assert_eq!(found(&[0, 2], false), refused);
        assert_eq!(found(&[1, 2], false), refused);
        // The two operations of one pointer with another's between them.
        let mut apart = function(&[1, 1, 0], false);
        let first = apart.body[0].clone();
        apart.body.push(first, Span::UNDEFINED);
        assert_eq!(found_in(&m, &apart).map(|found| found.len()), refused);
    }

    /// A typed buffer or a storage image used in a way its texels in a buffer cannot serve is refused by name, as is a
    /// multisampled image; a cube is no storage image.
    #[test]
    fn a_view_whose_texels_a_buffer_cannot_serve_is_refused() {
        use super::{Declared, Uses, through_image, typed_buffer};
        use wcontainers_gpu::reflect::{TexelBufferRoute, VariantKey};
        use wcontainers_gpu::shader::ShaderStage;
        let variant = VariantKey {
            texel_buffers: TexelBufferRoute::Storage,
            ..VariantKey::default()
        };
        let view = |buffer| Declared {
            set: 0,
            binding: 0,
            storage: true,
            buffer,
        };
        let otherwise = Uses {
            other: true,
            ..Uses::default()
        };
        let unsupported = |name| Err(ConvertError::Unsupported(name));
        let (m, g) = parsed(IMAGE);
        let typed = typed_buffer(
            &mut m.clone(),
            &variant,
            g,
            &view(true),
            otherwise,
            ShaderStage::Compute,
        );
        assert_eq!(
            typed.map(|_| ()),
            unsupported(crate::refusal::TYPED_BUFFER_USE)
        );
        let image = |source: &str, uses| {
            let (mut m, g) = parsed(source);
            through_image(
                &mut m,
                &variant,
                g,
                &view(false),
                uses,
                ShaderStage::Compute,
            )
            .map(|_| ())
        };
        assert_eq!(
            image(IMAGE, otherwise),
            unsupported(crate::refusal::TEXELS_THROUGH_BUFFER_USE)
        );
        assert_eq!(
            image(IMAGE, Uses::default()),
            unsupported(crate::refusal::STORAGE_FORMAT)
        );
        assert_eq!(
            image(
                "@group(0) @binding(0) var image: texture_multisampled_2d<f32>;",
                Uses::default()
            ),
            unsupported(crate::refusal::MULTISAMPLED_STORAGE)
        );
        assert_eq!(
            image(
                "@group(0) @binding(0) var image: texture_cube<f32>;",
                Uses::default()
            ),
            Err(ConvertError::Malformed("a cube storage image".into()))
        );
    }

    /// A storage image is read through a buffer exactly where its slot's bit of the variant's mask is
    /// set; a typed buffer never is, and a slot past the mask's 64 never is.
    #[test]
    fn a_storage_image_goes_through_a_buffer_where_its_bit_says() {
        use super::through_buffer;
        assert!(through_buffer(false, 3, 1 << 3));
        assert!(through_buffer(false, 63, 1 << 63));
        assert!(through_buffer(false, 0, u64::MAX));
        assert!(!through_buffer(true, 3, 1 << 3));
        assert!(!through_buffer(false, 3, 1 << 4));
        assert!(!through_buffer(false, 3, !(1 << 3)));
        assert!(!through_buffer(false, 64, u64::MAX));
        assert!(!through_buffer(false, u32::MAX, u64::MAX));
    }

    /// A storage image loaded as another kind is loaded through a function of its own: one per
    /// image however often it is loaded, each loading its own image, and each load calls its
    /// image's.
    #[test]
    fn each_cast_image_is_loaded_by_a_function_of_its_own() {
        use super::{CAST_LOAD_FUNCTION, cast_kinds};
        let mut m = naga::front::wgsl::parse_str(
            "@group(0) @binding(0) var a: texture_storage_2d<r32uint, read_write>;
             @group(0) @binding(1) var b: texture_storage_2d<r32uint, read_write>;
             @compute @workgroup_size(1) fn main() {
                 let x = textureLoad(a, vec2<u32>(0u, 0u));
                 let y = textureLoad(a, vec2<u32>(1u, 0u));
                 let z = textureLoad(b, vec2<u32>(0u, 1u));
             }",
        )
        .expect("parses");
        let globals: Vec<_> = m.global_variables.iter().map(|(g, _)| g).collect();
        let casts: Vec<_> = globals
            .iter()
            .map(|&g| (g, (ScalarKind::Sint, ScalarKind::Uint)))
            .collect();
        cast_kinds(&mut m, &casts, &mut []).expect("converted");
        let name = |g: Handle<GlobalVariable>| alloc::format!("{CAST_LOAD_FUNCTION}{}", g.index());
        let mut made = Vec::new();
        for (_, f) in m.functions.iter() {
            let loaded: Vec<_> = f
                .expressions
                .iter()
                .filter_map(|(_, e)| match *e {
                    Expression::ImageLoad { image, .. } => Some(f.expressions[image].clone()),
                    _ => None,
                })
                .collect();
            let [Expression::GlobalVariable(g)] = loaded[..] else {
                panic!("{loaded:?}");
            };
            assert_eq!(f.name.as_deref(), Some(name(g).as_str()));
            made.push(g);
        }
        assert_eq!(made, globals);
        let called: Vec<_> = m.entry_points[0]
            .function
            .body
            .iter()
            .filter_map(|s| match *s {
                Statement::Call { function, .. } => m.functions[function].name.clone(),
                _ => None,
            })
            .collect();
        assert_eq!(
            called,
            [name(globals[0]), name(globals[0]), name(globals[1])]
        );
    }

    /// A load of a layer as another kind loads that layer, and a texel atomic's function is still named by its handle
    /// after the loads' functions are put before it.
    #[test]
    fn a_cast_load_takes_its_layer_and_moves_no_atomics_function() {
        use super::{TexelAtomic, cast_kinds};
        use crate::evaluator::{End, Machine, Texture, i, parts, u};
        let mut m = naga::front::wgsl::parse_str(
            "@group(0) @binding(0) var image: texture_storage_2d_array<r32uint, read_write>;
             fn before() -> u32 { return 1u; }
             fn add() -> u32 { return 2u; }
             @compute @workgroup_size(1) fn main() {
                 let x = textureLoad(image, vec2<i32>(3, 4), 5);
             }",
        )
        .expect("parses");
        let image = m.global_variables.iter().next().expect("a global").0;
        let function = m.functions.iter().nth(1).expect("the operation's").0;
        let mut atomics = [TexelAtomic {
            function,
            image,
            fun: naga::AtomicFunction::Add,
        }];
        let casts = [(image, (ScalarKind::Sint, ScalarKind::Uint))];
        cast_kinds(&mut m, &casts, &mut atomics).expect("converted");
        let of = &m.functions[atomics[0].function];
        assert_eq!(of.name.as_deref(), Some("add"));
        let mut machine = Machine::new(&m).textured(move |t| {
            let want = Texture::Load {
                image,
                coordinate: parts(i, &[3, 4]),
                layer: Some(i(5)),
                sample: None,
                level: None,
            };
            assert_eq!(t, &want);
            parts(u, &[9, 0, 0, 1])
        });
        assert_eq!(machine.enter(alloc::vec::Vec::new()), End::Returned(None));
    }

    /// A storage image takes the access its program needs of it; one neither read nor written is only written, which
    /// every format can be.
    #[test]
    fn a_storage_image_has_the_access_its_uses_need() {
        use super::{Declared, Uses, storage_image};
        use naga::StorageAccess as A;
        use wcontainers_gpu::{format::Format, reflect::VariantKey};
        let variant = VariantKey {
            storage_formats: alloc::vec![(0, Format::R32Uint)],
            ..VariantKey::default()
        };
        for (load, store, want) in [
            (true, false, A::LOAD),
            (false, true, A::STORE),
            (true, true, A::LOAD | A::STORE),
            (false, false, A::STORE),
        ] {
            let (mut m, g) = parsed(&IMAGE.replace("binding(0)", "binding(160)"));
            let binding = m.global_variables[g].binding.expect("bound");
            let uses = Uses {
                load,
                store,
                ..Uses::default()
            };
            let declared = Declared::storage_image(binding);
            storage_image(&mut m, &variant, g, &declared, uses).expect("retyped");
            let TypeInner::Image {
                class: naga::ImageClass::Storage { format, access },
                ..
            } = m.types[m.global_variables[g].ty].inner
            else {
                panic!("no storage image");
            };
            assert_eq!(format, naga::StorageFormat::R32Uint);
            assert_eq!(access, want, "load {load} store {store}");
        }
    }

    /// The words of a typed view a program stores into are atomic for elements narrower than a word alone.
    #[test]
    fn a_stored_views_words_are_atomic_for_narrow_elements_alone() {
        use super::{Declared, Uses, typed_buffer};
        use wcontainers_gpu::reflect::{TexelBufferRoute, VariantKey};
        use wcontainers_gpu::{format::Format, shader::ShaderStage};
        for (format, atomic) in [
            (Format::R16Uint, true),
            (Format::R32Uint, false),
            (Format::Rgba32Uint, false),
        ] {
            let (mut m, g) = parsed(&IMAGE.replace("binding(0)", "binding(160)"));
            let variant = VariantKey {
                texel_buffers: TexelBufferRoute::Storage,
                storage_formats: alloc::vec![(0, format)],
                ..VariantKey::default()
            };
            let binding = m.global_variables[g].binding.expect("bound");
            let declared = Declared {
                buffer: true,
                ..Declared::storage_image(binding)
            };
            let uses = Uses {
                store: true,
                ..Uses::default()
            };
            let compute = ShaderStage::Compute;
            typed_buffer(&mut m, &variant, g, &declared, uses, compute).expect("retyped");
            let TypeInner::Array { base, .. } = m.types[m.global_variables[g].ty].inner else {
                panic!("no words");
            };
            let held = matches!(m.types[base].inner, TypeInner::Atomic(_));
            assert_eq!(held, atomic, "{format:?}");
        }
    }

    /// The entry point `body` beside an image of the declared `texel` at storage slot 0, changed by
    /// `edit`, finished with that slot read and written through a buffer of the view `format`.
    fn through_a_buffer(
        texel: &str,
        format: wcontainers_gpu::format::Format,
        body: &str,
        edit: impl FnOnce(&mut Module, Handle<GlobalVariable>),
    ) -> Module {
        through_a_buffer_as("2d", texel, format, body, edit)
    }

    /// As [`through_a_buffer`], the image of the WGSL `shape` (`2d`, `2d_array`).
    fn through_a_buffer_as(
        shape: &str,
        texel: &str,
        format: wcontainers_gpu::format::Format,
        body: &str,
        edit: impl FnOnce(&mut Module, Handle<GlobalVariable>),
    ) -> Module {
        use super::{Declared, finish, texel_atomics};
        use wcontainers_gpu::reflect::{Reflection, SourceStage, StageExtras, VariantKey};
        use wcontainers_gpu::shader::ShaderStage;
        let (mut m, g) = parsed(&alloc::format!(
            "@group(0) @binding(160) var image: texture_storage_{shape}<{texel}, read_write>;
             @compute @workgroup_size(1) fn main() {{ {body} }}"
        ));
        edit(&mut m, g);
        let mut atomics = texel_atomics(&mut m).expect("found");
        let binding = m.global_variables[g].binding.expect("bound");
        let variant = VariantKey {
            texels_through_buffer: 1,
            storage_formats: alloc::vec![(0, format)],
            ..VariantKey::default()
        };
        let mut reflection = Reflection {
            stage: SourceStage::Compute,
            inputs: Vec::new(),
            outputs: Vec::new(),
            bindings: Vec::new(),
            helpers: Vec::new(),
            helper_size: 0,
            sampled_pairs: Vec::new(),
            extras: StageExtras::None,
            slow_paths: Vec::new(),
        };
        finish(
            &mut m,
            &variant,
            &[(g, Declared::storage_image(binding))],
            &mut atomics,
            ShaderStage::Compute,
            &mut reflection,
        )
        .expect("finished");
        m
    }

    /// The arguments of each call in `f`'s body, in order, with whether an empty emit stands just
    /// before it.
    fn calls(f: &Function) -> Vec<(Vec<Handle<Expression>>, bool)> {
        let mut found = Vec::new();
        let mut empty_before = false;
        for s in f.body.iter() {
            if let Statement::Call { ref arguments, .. } = *s {
                found.push((arguments.clone(), empty_before));
            }
            empty_before = matches!(*s, Statement::Emit(ref r) if r.clone().next().is_none());
        }
        found
    }

    /// A load or a store through a buffer passes its coordinate as unsigned: a signed one (a vector
    /// of i32) through a bitcast to u32, an unsigned one as it is with no emit before the call.
    #[test]
    fn a_signed_coordinate_reaches_the_texel_functions_as_unsigned() {
        use wcontainers_gpu::format::Format;
        for (signed, coordinate) in [(true, "vec2i(1, 2)"), (false, "vec2u(1u, 2u)")] {
            for body in [
                alloc::format!("_ = textureLoad(image, {coordinate});"),
                alloc::format!("textureStore(image, {coordinate}, vec4u(1u, 2u, 3u, 4u));"),
            ] {
                let m = through_a_buffer("r32uint", Format::Rgba32Uint, &body, |_, _| {});
                let f = &m.entry_points[0].function;
                let found = calls(f);
                assert_eq!(found.len(), 1, "{body}");
                let (ref arguments, empty_before) = found[0];
                assert!(!empty_before, "{body}");
                let first = arguments[0];
                match (signed, &f.expressions[first]) {
                    (
                        true,
                        &Expression::As {
                            expr,
                            kind: ScalarKind::Uint,
                            convert: None,
                        },
                    ) => assert!(matches!(f.expressions[expr], Expression::Compose { .. })),
                    (false, &Expression::Compose { .. }) => {}
                    (_, other) => panic!("{body}: {other:?}"),
                }
            }
        }
    }

    /// A store through a buffer passes four components: a narrower value's own (a scalar as it is,
    /// a vector's by index), then zeros of the view's kind; four as they are, with no emit before
    /// the call where nothing was appended.
    #[test]
    fn a_narrow_store_is_padded_with_zeros_of_the_views_kind() {
        use naga::VectorSize;
        use wcontainers_gpu::format::Format;
        for (texel, format, scalar, one, zero) in [
            (
                "r32float",
                Format::Rgba32Float,
                Scalar::F32,
                Literal::F32(1.0),
                Literal::F32(0.0),
            ),
            (
                "r32sint",
                Format::Rgba32Sint,
                Scalar::I32,
                Literal::I32(1),
                Literal::I32(0),
            ),
            (
                "r32uint",
                Format::Rgba32Uint,
                Scalar::U32,
                Literal::U32(1),
                Literal::U32(0),
            ),
        ] {
            let vec4 = match scalar.kind {
                ScalarKind::Float => "vec4f(1.0, 2.0, 3.0, 4.0)",
                ScalarKind::Sint => "vec4i(1, 2, 3, 4)",
                _ => "vec4u(1u, 2u, 3u, 4u)",
            };
            let body = alloc::format!("textureStore(image, vec2u(1u, 2u), {vec4});");
            for n in 1..=4u32 {
                let mut value = None;
                let m = through_a_buffer(texel, format, &body, |m, _| {
                    let f = &mut m.entry_points[0].function;
                    let v = match n {
                        4 => None,
                        _ => {
                            let lit = f
                                .expressions
                                .append(Expression::Literal(one), Span::UNDEFINED);
                            let size = match n {
                                2 => Some(VectorSize::Bi),
                                3 => Some(VectorSize::Tri),
                                _ => None,
                            };
                            Some(match size {
                                None => lit,
                                Some(size) => f.expressions.append(
                                    Expression::Splat { size, value: lit },
                                    Span::UNDEFINED,
                                ),
                            })
                        }
                    };
                    for s in f.body.iter_mut() {
                        if let Statement::ImageStore {
                            value: ref mut stored,
                            ..
                        } = *s
                        {
                            value = Some(v.unwrap_or(*stored));
                            *stored = value.expect("set");
                        }
                    }
                });
                let value = value.expect("a store");
                let f = &m.entry_points[0].function;
                let found = calls(f);
                assert_eq!(found.len(), 1, "{texel} {n}");
                let (ref arguments, empty_before) = found[0];
                let last = *arguments.last().expect("a value");
                if n == 4 {
                    assert_eq!(last, value, "{texel}");
                    assert!(!empty_before, "{texel}");
                    continue;
                }
                let Expression::Compose { ref components, .. } = f.expressions[last] else {
                    panic!("{texel} {n}: {:?}", f.expressions[last]);
                };
                assert_eq!(components.len(), 4, "{texel} {n}");
                for (c, &part) in (0..4u32).zip(components) {
                    match &f.expressions[part] {
                        _ if c < n && n == 1 => assert_eq!(part, value, "{texel} {n} {c}"),
                        &Expression::AccessIndex { base, index } if c < n => {
                            assert_eq!((base, index), (value, c), "{texel} {n}")
                        }
                        &Expression::Literal(l) if c >= n => assert_eq!(l, zero, "{texel} {n} {c}"),
                        other => panic!("{texel} {n} {c}: {other:?}"),
                    }
                }
            }
        }
    }

    /// A texel atomic's stand-in takes its coordinate as unsigned: a signed coordinate through a
    /// bitcast to u32, an unsigned one as it is.
    #[test]
    fn a_texel_atomics_signed_coordinate_is_taken_as_unsigned() {
        use naga::VectorSize;
        use wcontainers_gpu::format::Format;
        for (signed, element) in [(true, Literal::I32(1)), (false, Literal::U32(1))] {
            let m = through_a_buffer("r32uint", Format::R32Uint, "", |m, g| {
                let f = &mut m.entry_points[0].function;
                let image = f
                    .expressions
                    .append(Expression::GlobalVariable(g), Span::UNDEFINED);
                let one = f
                    .expressions
                    .append(Expression::Literal(element), Span::UNDEFINED);
                let coordinate = f.expressions.append(
                    Expression::Splat {
                        size: VectorSize::Bi,
                        value: one,
                    },
                    Span::UNDEFINED,
                );
                let value = f
                    .expressions
                    .append(Expression::Literal(Literal::U32(1)), Span::UNDEFINED);
                let pointer = f.expressions.append(
                    Expression::Access {
                        base: image,
                        index: coordinate,
                    },
                    Span::UNDEFINED,
                );
                f.body.push(
                    Statement::Atomic {
                        pointer,
                        fun: naga::AtomicFunction::Add,
                        value,
                        result: None,
                    },
                    Span::UNDEFINED,
                );
            });
            let stand_in = m
                .functions
                .iter()
                .map(|(_, f)| f)
                .find(|f| f.name.as_deref() == Some("texel_atomic_0"))
                .expect("the stand-in");
            let bitcasts = stand_in
                .expressions
                .iter()
                .filter(|&(_, e)| {
                    matches!(*e, Expression::As { expr, kind: ScalarKind::Uint, convert: None }
                        if matches!(stand_in.expressions[expr], Expression::FunctionArgument(0)))
                })
                .count();
            assert_eq!(bitcasts, usize::from(signed), "{signed}");
        }
    }

    /// The function of `m` named `name`.
    fn named<'a>(m: &'a Module, name: &str) -> &'a Function {
        m.functions
            .iter()
            .map(|(_, f)| f)
            .find(|f| f.name.as_deref() == Some(name))
            .unwrap_or_else(|| panic!("no {name}"))
    }

    /// The index of `e` into the result of the function's one call, if it is one.
    fn field_of_call(f: &Function, e: Handle<Expression>) -> Option<u32> {
        match f.expressions[e] {
            Expression::AccessIndex { base, index }
                if matches!(f.expressions[base], Expression::CallResult(_)) =>
            {
                Some(index)
            }
            _ => None,
        }
    }

    /// The size of a 2D image read through a buffer is the buffer's size's width and height (its
    /// fields 0 and 1); an array's layer count is its field 2.
    #[test]
    fn a_size_through_a_buffer_takes_width_height_and_layers_in_order() {
        use wcontainers_gpu::format::Format;
        let m = through_a_buffer(
            "r32uint",
            Format::R32Uint,
            "_ = textureDimensions(image);",
            |_, _| {},
        );
        let g = m.global_variables.iter().next().expect("the image").0;
        let size = named(&m, &alloc::format!("texels_{}_size", g.index()));
        let returned = size
            .body
            .iter()
            .find_map(|s| match *s {
                Statement::Return { value } => value,
                _ => None,
            })
            .expect("a value");
        let Expression::Compose { ref components, .. } = size.expressions[returned] else {
            panic!("{:?}", size.expressions[returned]);
        };
        let fields: Vec<_> = components.iter().map(|&c| field_of_call(size, c)).collect();
        assert_eq!(fields, [Some(0), Some(1)]);
        let m = through_a_buffer_as(
            "2d_array",
            "r32uint",
            Format::R32Uint,
            "_ = textureNumLayers(image);",
            |_, _| {},
        );
        let g = m.global_variables.iter().next().expect("the image").0;
        let layers = named(&m, &alloc::format!("texels_{}_layers", g.index()));
        let returned = layers
            .body
            .iter()
            .find_map(|s| match *s {
                Statement::Return { value } => value,
                _ => None,
            })
            .expect("a value");
        assert_eq!(field_of_call(layers, returned), Some(2));
    }

    /// A texel atomic on an array image takes its layer from the coordinate's third component
    /// (after x and y) and passes it third to the texel's index.
    #[test]
    fn an_arrayed_texel_atomics_layer_is_its_third_component() {
        use naga::VectorSize;
        use wcontainers_gpu::format::Format;
        let m = through_a_buffer_as("2d_array", "r32uint", Format::R32Uint, "", |m, g| {
            let f = &mut m.entry_points[0].function;
            let image = f
                .expressions
                .append(Expression::GlobalVariable(g), Span::UNDEFINED);
            let one = f
                .expressions
                .append(Expression::Literal(Literal::U32(1)), Span::UNDEFINED);
            let coordinate = f.expressions.append(
                Expression::Splat {
                    size: VectorSize::Tri,
                    value: one,
                },
                Span::UNDEFINED,
            );
            let pointer = f.expressions.append(
                Expression::Access {
                    base: image,
                    index: coordinate,
                },
                Span::UNDEFINED,
            );
            f.body.push(
                Statement::Atomic {
                    pointer,
                    fun: naga::AtomicFunction::Add,
                    value: one,
                    result: None,
                },
                Span::UNDEFINED,
            );
        });
        let stand_in = named(&m, "texel_atomic_0");
        let index_call = stand_in
            .body
            .iter()
            .find_map(|s| match *s {
                Statement::Call { ref arguments, .. } if arguments.len() == 3 => {
                    Some(arguments.clone())
                }
                _ => None,
            })
            .expect("the texel's index");
        let from_coordinate = |e: Handle<Expression>| match stand_in.expressions[e] {
            Expression::AccessIndex { base, index }
                if matches!(stand_in.expressions[base], Expression::FunctionArgument(0)) =>
            {
                Some(index)
            }
            _ => None,
        };
        assert_eq!(from_coordinate(index_call[2]), Some(2));
    }

    /// A counter's atomic operation is done on its one word whatever texel is named, and gives the value
    /// before, signed where the program's is; a compared exchange is malformed.
    #[test]
    fn a_counters_operation_is_done_on_its_word() {
        use super::{TexelAtomic, counter_atomic};
        use crate::evaluator::{Machine, Value, i, u};
        for (kind, by, before) in [("u32", u(3), u(5)), ("i32", i(-2), i(5))] {
            let (mut m, g) = parsed(&alloc::format!(
                "@group(0) @binding(0) var<storage, read_write> n: atomic<u32>;
                 fn add(at: u32, by: {kind}) -> {kind} {{ return {kind}(9); }}"
            ));
            let function = m.functions.iter().next().expect("the stand-in").0;
            let operation = |fun| TexelAtomic {
                function,
                image: g,
                fun,
            };
            let mut compared = m.clone();
            let mark = compared.functions[function].expressions.iter().next();
            let exchange = naga::AtomicFunction::Exchange {
                compare: Some(mark.expect("an expression").0),
            };
            assert_eq!(
                counter_atomic(&mut compared, g, &operation(exchange)),
                Err(ConvertError::Malformed("a counter compared".into()))
            );
            counter_atomic(&mut m, g, &operation(naga::AtomicFunction::Add)).expect("written");
            crate::validate(&m).unwrap_or_else(|e| panic!("{e}"));
            let mut machine = Machine::new(&m);
            machine.set("n", u(5));
            let given: Vec<Value> = alloc::vec![u(77), by.clone()];
            assert_eq!(machine.run("add", given), Some(before));
            let after = 5u32.wrapping_add(by.bits());
            assert_eq!(machine.global("n"), &u(after));
        }
    }

    /// Every place's loads, stores and atomic operations of several images are of its own images: of two read through buffers,
    /// of two viewed as another kind, of one as it is declared, and of a counter.
    #[test]
    fn every_places_images_are_its_own() {
        use super::{CAST_LOAD_FUNCTION, Declared, finish, texel_atomics};
        use crate::dxil::several::{PLACES, program, run};
        use crate::evaluator::{Texture, Value, f, i, parts, u};
        use naga::AtomicFunction as A;
        use wcontainers_gpu::reflect::{
            HelperValue, Reflection, SourceStage, StageExtras, VariantKey,
        };
        use wcontainers_gpu::{format::Format, shader::ShaderStage};
        let counters = crate::dxil::COUNTER;
        let mut m = program(
            &alloc::format!(
                "@group(0) @binding(160) var a: texture_storage_2d<r32uint, read_write>;
                 @group(0) @binding(161) var b: texture_storage_2d<r32sint, read_write>;
                 @group(0) @binding(162) var c: texture_storage_2d<r32uint, read_write>;
                 @group(0) @binding(163) var e: texture_storage_2d<r32uint, read_write>;
                 @group(0) @binding(164) var g: texture_storage_2d<r32uint, read_write>;
                 @group(0) @binding(165) var h: texture_storage_2d<r32uint, read_write>;
                 @group({counters}) @binding(224) var counted: texture_storage_1d<r32uint, read_write>;
                 fn add_a(at: vec2<u32>, by: u32) -> u32 {{ return 0u; }}
                 fn most_b(at: vec2<u32>, by: i32) -> i32 {{ return 0; }}
                 fn count(at: u32, by: u32) -> u32 {{ return 0u; }}"
            ),
            |n| {
                alloc::format!(
                    "let x = textureLoad(a, vec2<i32>(i32(i), {n})).x;
                     textureStore(b, vec2<i32>({n}, i32(i)), vec4<i32>(i32(x) + 1));
                     let y = textureLoad(c, vec2<i32>(i32(i), {n})).x + textureLoad(c, vec2<i32>({n}, 3)).x;
                     let z = textureLoad(e, vec2<i32>({n}, 4)).x + textureLoad(g, vec2<i32>({n}, 5)).x
                         + textureLoad(h, vec2<i32>({n}, 2)).x;
                     textureStore(c, vec2<i32>({n}, 6), vec4<u32>(y));
                     textureStore(g, vec2<i32>({n}, 7), vec4<u32>(z));
                     let w = add_a(vec2<u32>(i, {n}u), 5u);
                     let v = most_b(vec2<u32>({n}u, i), 1000);
                     let k = count(0u, {n}u + 1u);
                     o[{n}] = vec4<f32>(f32(x) + 0.5 * f32(k), f32(y), f32(z), f32(w) + 1000.0 * f32(v));"
                )
            },
        );
        // As the reader leaves them: an atomic operation is on the image indexed by its place, and a store is of as many
        // components as the program gives.
        let all: Vec<_> = m
            .global_variables
            .iter()
            .filter(|(_, v)| v.binding.is_some())
            .map(|(g, v)| (g, v.binding.expect("filtered")))
            .collect();
        let marks: Vec<_> = m
            .functions
            .iter()
            .zip([(all[0].0, A::Add), (all[1].0, A::Max), (all[6].0, A::Add)])
            .map(|((h, mark), of)| (h, mark.result.as_ref().expect("a result").ty, of))
            .collect();
        let left_by_reader = |f: &mut Function| {
            for s in f.body.iter_mut() {
                match *s {
                    Statement::Call {
                        function,
                        ref arguments,
                        result: Some(result),
                    } => {
                        let Some(&(_, ty, (image, fun))) = marks.iter().find(|m| m.0 == function)
                        else {
                            continue;
                        };
                        let (index, value) = (arguments[0], arguments[1]);
                        let mut put = |e| f.expressions.append(e, Span::UNDEFINED);
                        let base = put(Expression::GlobalVariable(image));
                        let pointer = put(Expression::Access { base, index });
                        f.expressions[result] = Expression::AtomicResult {
                            ty,
                            comparison: false,
                        };
                        *s = Statement::Atomic {
                            pointer,
                            fun,
                            value,
                            result: Some(result),
                        };
                    }
                    Statement::ImageStore {
                        image,
                        ref mut value,
                        ..
                    } if f.expressions[image] == Expression::GlobalVariable(all[1].0) => {
                        let Expression::Splat { value: one, .. } = f.expressions[*value] else {
                            panic!("{:?}", f.expressions[*value]);
                        };
                        *value = one;
                    }
                    _ => {}
                }
            }
        };
        for (_, f) in m.functions.iter_mut() {
            left_by_reader(f);
        }
        for ep in m.entry_points.iter_mut() {
            left_by_reader(&mut ep.function);
        }
        let mut atomics = texel_atomics(&mut m).expect("found");
        assert_eq!(atomics.len(), 3, "a function an image and operation");
        let globals: Vec<_> = all
            .iter()
            .map(|&(g, binding)| {
                let image = Declared::storage_image(binding);
                let buffer = binding.group == counters;
                (g, Declared { buffer, ..image })
            })
            .collect();
        let variant = VariantKey {
            texels_through_buffer: 0b10_0011,
            storage_formats: (0..)
                .zip([
                    Format::R32Uint,
                    Format::R32Sint,
                    Format::R32Sint,
                    Format::R32Uint,
                    Format::R32Float,
                    Format::R32Uint,
                ])
                .collect(),
            ..VariantKey::default()
        };
        let mut reflection = Reflection {
            stage: SourceStage::Compute,
            inputs: Vec::new(),
            outputs: Vec::new(),
            bindings: Vec::new(),
            helpers: Vec::new(),
            helper_size: 0,
            sampled_pairs: Vec::new(),
            extras: StageExtras::None,
            slow_paths: Vec::new(),
        };
        finish(
            &mut m,
            &variant,
            &globals,
            &mut atomics,
            ShaderStage::Compute,
            &mut reflection,
        )
        .expect("finished");
        let casts = m.functions.iter().filter(|(_, f)| {
            let name = f.name.as_deref();
            name.is_some_and(|name| name.starts_with(CAST_LOAD_FUNCTION))
        });
        assert_eq!(
            casts.count(),
            2,
            "a function an image viewed as another kind"
        );
        let mut slots: Vec<_> = reflection.helpers.iter().map(|h| h.value).collect();
        slots.sort_by_key(|v| alloc::format!("{v:?}"));
        let layouts = [0, 1, 5].map(|slot| HelperValue::TexelLayout { slot });
        assert_eq!(slots, layouts);
        // The words no operation is on, and nothing is stored in, are plain and only read.
        let words = |g: Handle<GlobalVariable>| {
            let v = &m.global_variables[g];
            let TypeInner::Array { base, .. } = m.types[v.ty].inner else {
                panic!("no words")
            };
            (matches!(m.types[base].inner, TypeInner::Atomic(_)), v.space)
        };
        let space = |access| AddressSpace::Storage { access };
        let (read, both) = (naga::StorageAccess::LOAD, crate::lower::READ_WRITE);
        assert_eq!(words(all[0].0), (true, space(both)));
        assert_eq!(words(all[1].0), (true, space(both)));
        assert_eq!(words(all[5].0), (false, space(read)));
        // Each image holds a hundred of its own and more a texel, eight to a row.
        let held = |from: u32| core::array::from_fn::<u32, 64, _>(|k| from + k as u32);
        let texel = |t: &Texture| match t {
            Texture::Load { coordinate, .. } | Texture::Store { coordinate, .. } => {
                let [x, y] = coordinate.words()[..] else {
                    panic!("{coordinate:?}")
                };
                8 * y + x
            }
            other => panic!("{other:?}"),
        };
        let float = |bits: u32| f(f32::from_bits(bits));
        let name = |image: Handle<GlobalVariable>| m.global_variables[image].name.clone();
        let x = |n: usize| 101 + 8 * n as u32;
        let y = |n: usize| 625 + 9 * n as u32;
        let z = |n: usize| 1588 + 3 * n as u32;
        run(
            &m,
            |machine| {
                machine.set("a", parts(u, &held(100)));
                machine.set("b", parts(i, &held(200).map(u32::cast_signed)));
                machine.set("h", parts(u, &held(600)));
                machine.set("counted", u(7));
                let layout = Value::Parts(alloc::vec![
                    parts(u, &[8, 8, 8, 8]),
                    parts(u, &[1, 77, 77, 77]),
                ]);
                machine.set(crate::build::HELPERS, Value::Parts(alloc::vec![layout; 3]));
            },
            |_, t| {
                let Texture::Load { image, .. } = t else {
                    return Value::Parts(Vec::new());
                };
                let at = texel(t);
                match name(*image).as_deref() {
                    Some("c") => parts(i, &[300 + at.cast_signed(), 0, 0, 1]),
                    Some("e") => parts(u, &[400 + at, 0, 0, 1]),
                    Some("g") => parts(float, &[500 + at, 0, 0, 1]),
                    other => panic!("{other:?}"),
                }
            },
            |n| {
                // What the places before it in its run counted.
                let counted = [7, 8, 7, 10, 10][n];
                let x = x(n) as f32;
                let both = x + 1000.0 * (x + 1.0);
                [x + 0.5 * counted as f32, y(n) as f32, z(n) as f32, both]
            },
            |places, machine| {
                let stored = machine.textures.iter().filter_map(|t| match t {
                    Texture::Store { image, value, .. } => {
                        Some((name(*image), texel(t), value.clone()))
                    }
                    _ => None,
                });
                let want = places.iter().flat_map(|&n| {
                    let place = n as u32;
                    [
                        (
                            Some("c".into()),
                            48 + place,
                            parts(i, &[y(n).cast_signed(); 4]),
                        ),
                        (Some("g".into()), 56 + place, parts(float, &[z(n); 4])),
                    ]
                });
                assert_eq!(stored.collect::<Vec<_>>(), want.collect::<Vec<_>>());
                let (mut a, mut b) = (held(100), held(200));
                for &n in places {
                    a[8 * n + 1] += 5;
                    b[8 + n] = 1000;
                }
                assert_eq!(machine.global("a").words(), a, "of {PLACES}");
                assert_eq!(machine.global("b").words(), b, "of {PLACES}");
            },
        );
    }

    /// An image counts as used wherever among a call's arguments it is passed, and whichever of the images an atomic
    /// operation is on.
    #[test]
    fn any_image_and_any_argument_counts_as_used() {
        use super::{Declared, uses};
        let used = |body: &str| {
            let (m, _) = parsed(&alloc::format!(
                "@group(0) @binding(0) var first: texture_2d<f32>;
                 @group(0) @binding(1) var second: texture_2d<f32>;
                 @group(0) @binding(2) var third: texture_storage_2d<r32uint, atomic>;
                 fn take(a: u32, t: texture_2d<f32>, b: u32) {{}}
                 fn take_two(t: texture_2d<f32>, a: u32, w: texture_2d<f32>) {{}}
                 @compute @workgroup_size(1) fn main() {{ {body} }}"
            ));
            let globals: Vec<_> = m
                .global_variables
                .iter()
                .map(|(h, v)| (h, Declared::storage_image(v.binding.expect("bound"))))
                .collect();
            let other = uses(&m, &globals, &[])
                .iter()
                .map(|u| u.other)
                .collect::<Vec<_>>();
            [other[0], other[1], other[2]]
        };
        assert_eq!(used("take(1u, second, 2u);"), [false, true, false]);
        assert_eq!(used("take_two(first, 1u, second);"), [true, true, false]);
        assert_eq!(
            used("textureAtomicAdd(third, vec2i(), 1u);"),
            [false, false, true]
        );
    }

    /// Each of several predeclared results is spelled by the declared name.
    #[test]
    fn each_predeclared_result_is_spelled_by_the_declared_name() {
        use super::{COMPARE_EXCHANGE_RESULT, spelled};
        let mut m = Module::default();
        let results = [Scalar::U32, Scalar::I32].map(|scalar| {
            m.generate_predeclared_type(naga::PredeclaredType::AtomicCompareExchangeWeakResult(
                scalar,
            ))
        });
        for result in results {
            let named = spelled(&mut m, result);
            let name = m.types[named].name.as_deref();
            assert_eq!(name, Some(COMPARE_EXCHANGE_RESULT));
            assert_eq!(m.types[named].inner, m.types[result].inner);
        }
    }
}
