//! Root signatures at replay: each binding a program's stages read is found in the bound root
//! signature (root constants, a root descriptor, a descriptor table's range, or a static sampler),
//! its descriptor is read as the heap holds it when the list is replayed, and the draw's binding
//! sets are made from them (plan 4.5 and 5.2).

use wcontainers_gpu::{
    MAX_BINDING_SETS, format::FORMAT_FACTS, reflect::ReflectedBinding, reflect::SLOT_KINDS,
    reflect::SlotKind, reflect::ViewComponent, resource::BindingEntry, resource::BindingResource,
    resource::BufferRange,
};

use super::*;
use crate::list::{
    ResourceView, RootArgument, SRV_DIMENSION_TEXTURE1D, SRV_DIMENSION_TEXTURE1DARRAY,
    SRV_DIMENSION_TEXTURE2D, SRV_DIMENSION_TEXTURE2DARRAY, SRV_DIMENSION_TEXTURE2DMS,
    SRV_DIMENSION_TEXTURE2DMSARRAY, SRV_DIMENSION_TEXTURE3D, SRV_DIMENSION_TEXTURECUBE,
    SRV_DIMENSION_TEXTURECUBEARRAY, UAV_DIMENSION_BUFFER, UAV_DIMENSION_TEXTURE1D,
    UAV_DIMENSION_TEXTURE1DARRAY, UAV_DIMENSION_TEXTURE2D, UAV_DIMENSION_TEXTURE2DARRAY,
    UAV_DIMENSION_TEXTURE3D,
};
use crate::root::{RootParameterKind, RootSignatureDesc};

/// The refusal of an unordered access view whose dimension the program does not declare, which
/// Direct3D 12 leaves undefined.
pub(super) const OTHER_UAV_DIMENSION: &str =
    "an unordered access view of another dimension than the program declares";

/// One binding of one stage's program.
#[derive(Clone, Debug)]
pub(super) struct StageBinding {
    /// The back end's stages that run the program.
    stages: StageSet,
    /// The API stage: the `D3D12_SHADER_VISIBILITY` naming it, 0 for compute.
    pub(super) visibility: u32,
    pub(super) binding: ReflectedBinding,
    /// Uniform blocks: the size the program declares.
    declared: u64,
    /// How the program reads the resource.
    form: Form,
    /// Textures: the shape a null view of it takes.
    shape: Option<null::Shape>,
    /// Textures read by comparison, which the back end samples only in depth formats.
    compared: bool,
    /// A typed buffer read through a storage buffer (`HelperValue::TexelBufferView` names it).
    texel: bool,
    /// A storage texture the program reads through a buffer of its texels
    /// (`HelperValue::TexelLayout` names it).
    through: bool,
}

/// The null texture shapes `bindings` may read, and whether each is written.
pub(super) fn null_shapes(bindings: &[StageBinding]) -> Vec<(null::Shape, bool)> {
    bindings
        .iter()
        .filter_map(|b| {
            let writable = matches!(b.form, Form::Image { writable: true, .. });
            b.shape.map(|s| (s, writable))
        })
        .collect()
}

/// The dimension a view of `dimension` and `layer_count` layers is bound as for `b`: an array
/// view of one layer where the program declares one 2D texture holds the same texels as a 2D
/// view of that layer.
fn declared_dimension(
    dimension: ViewDimension,
    layer_count: u32,
    b: &StageBinding,
) -> ViewDimension {
    match (dimension, b.shape.map(|s| s.dimension)) {
        (ViewDimension::D2Array, Some(ViewDimension::D2)) if layer_count == 1 => ViewDimension::D2,
        (d, _) => d,
    }
}

/// The form of a resource binding in the converted program.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Form {
    /// A uniform block, sampler or sampled texture.
    Plain,
    /// A buffer of the storage address space (raw and structured views); writable or not.
    Buffer { writable: bool },
    /// A storage texture; read, written or both.
    Image { read: bool, writable: bool },
}

/// `D3D12_SHADER_VISIBILITY` of every stage (compute's), and of graphics stages.
pub(super) const ALL: u32 = 0;
pub(super) const VERTEX: u32 = 1;
pub(super) const GEOMETRY: u32 = 4;
pub(super) const PIXEL: u32 = 5;
/// The bytes of one constant register, the step of a constant buffer's size.
pub(super) const CONSTANT_REGISTER: u64 = size_of::<[u32; 4]>() as u64;

/// Whether the program of binding `b`'s stage is converted again for what is bound to it:
/// compute and pixel stages, and vertex stages drawn directly (run by the back end's vertex
/// stage alone, not before a geometry or domain stage).
fn reconverted(b: &StageBinding) -> bool {
    match b.visibility {
        0 | PIXEL => true,
        VERTEX => b.stages == StageSet::VERTEX,
        _ => false,
    }
}

/// The bindings of a converted stage of the API's `visibility` (0 for compute), run by the back
/// end's `stages`, with the sizes its uniform blocks declare. Bindings the conversion added for
/// pulled vertex streams are left out: the draw binds them.
pub(super) fn stage_bindings(
    c: &Converted,
    visibility: u32,
    stages: StageSet,
) -> Vec<StageBinding> {
    let module = &c.modules[0].module;
    c.reflection
        .bindings
        .iter()
        .filter(|b| {
            !matches!(
                b.added,
                Some(wcontainers_gpu::reflect::AddedBinding::PulledStream(_))
            )
        })
        .map(|b| {
            let global = module.global_variables.iter().find(|(_, v)| {
                v.binding
                    .as_ref()
                    .is_some_and(|r| (r.group, r.binding) == (b.set, b.binding))
            });
            let (mut declared, mut form, mut shape) = (0, Form::Plain, None);
            let mut compared = false;
            if let Some((_, v)) = global {
                shape = null::shape(&module.types[v.ty].inner);
                compared = matches!(
                    module.types[v.ty].inner,
                    naga::TypeInner::Image {
                        class: naga::ImageClass::Depth { .. },
                        ..
                    }
                );
                match (v.space, &module.types[v.ty].inner) {
                    (naga::AddressSpace::Uniform, ty) => {
                        declared = u64::from(ty.size(module.to_ctx()));
                    }
                    (naga::AddressSpace::Storage { access }, _) => {
                        form = Form::Buffer {
                            writable: access.contains(naga::StorageAccess::STORE),
                        };
                    }
                    (
                        _,
                        naga::TypeInner::Image {
                            class: naga::ImageClass::Storage { access, .. },
                            ..
                        },
                    ) => {
                        form = Form::Image {
                            read: access.contains(naga::StorageAccess::LOAD),
                            writable: access.contains(naga::StorageAccess::STORE),
                        };
                    }
                    _ => {}
                }
            }
            let texel = c.reflection.helpers.iter().any(|h| {
                h.value
                    == HelperValue::TexelBufferView {
                        set: b.set,
                        binding: b.binding,
                    }
            });
            let through = b.kind == SlotKind::Storage
                && c.reflection.helpers.iter().any(|h| {
                    h.value
                        == HelperValue::TexelLayout {
                            slot: b.binding - SLOT_KINDS[b.kind as usize].first_binding,
                        }
                });
            StageBinding {
                stages,
                visibility,
                binding: b.clone(),
                declared,
                form,
                shape,
                compared,
                texel,
                through,
            }
        })
        .collect()
}

/// Where a binding's resource comes from in a root signature.
#[derive(Clone, Copy, Debug)]
enum Source {
    Constants(usize),
    Descriptor(usize),
    /// A table's parameter and the descriptor's index from the table's start.
    Table(usize, u32),
    Static(usize),
}

/// The helper value giving a typed buffer binding's place and length.
fn texel_value(b: &StageBinding) -> HelperValue {
    HelperValue::TexelBufferView {
        set: b.binding.set,
        binding: b.binding.binding,
    }
}

/// A root parameter's `D3D12_SHADER_VISIBILITY` covers the binding's stage.
fn visible(visibility: u32, b: &StageBinding) -> bool {
    visibility == 0 || visibility == b.visibility
}

/// The root signature's place for binding `b`.
fn locate(root: &RootSignatureDesc, b: &StageBinding) -> Option<Source> {
    let r = &b.binding;
    let range_kind = match r.kind {
        SlotKind::Texture => 0,
        SlotKind::Storage => 1,
        SlotKind::Uniform => 2,
        SlotKind::Sampler => 3,
        // A counter is found where its view is.
        SlotKind::Counter => 1,
    };
    for (i, p) in root.parameters.iter().enumerate() {
        if !visible(p.visibility, b) {
            continue;
        }
        match &p.kind {
            RootParameterKind::Constants {
                register, space, ..
            } if range_kind == 2 && (*register, *space) == (r.register, r.space) => {
                return Some(Source::Constants(i));
            }
            RootParameterKind::Descriptor {
                kind,
                register,
                space,
                ..
            } if *kind == [3, 4, 2, u32::MAX][range_kind as usize]
                && (*register, *space) == (r.register, r.space) =>
            {
                return Some(Source::Descriptor(i));
            }
            RootParameterKind::Table(ranges) => {
                let mut next = 0u32;
                for range in ranges {
                    let start = if range.offset == u32::MAX {
                        next
                    } else {
                        range.offset
                    };
                    if range.kind == range_kind
                        && range.space == r.space
                        && r.register >= range.register
                        && (range.count == u32::MAX || r.register - range.register < range.count)
                    {
                        return Some(Source::Table(i, start + (r.register - range.register)));
                    }
                    next = start.saturating_add(range.count);
                }
            }
            _ => {}
        }
    }
    if range_kind == 3 {
        return root
            .samplers
            .iter()
            .position(|s| (s.register(), s.space()) == (r.register, r.space) && visible(s.0[12], b))
            .map(Source::Static);
    }
    None
}

/// Checks at pipeline creation that the root signature holds every binding the stages read, and
/// refuses what the front does not bind yet.
pub(super) fn check(root: &RootSignatureDesc, bindings: &[StageBinding]) -> Result<(), Error> {
    for b in bindings {
        if b.binding.added.is_some() || b.binding.count != 1 {
            return Err(Error::NotImplemented("arrays of resources in a shader"));
        }
        if locate(root, b).is_none() {
            return Err(Error::Invalid(
                "the root signature lacks a binding a shader reads",
            ));
        }
    }
    Ok(())
}

/// The arguments set for one bind point (graphics or compute) of a command list.
#[derive(Clone, Debug, Default)]
pub(super) struct RootState {
    pub(crate) root: Option<RootSignature>,
    pub(crate) arguments: Vec<Option<RootArgument>>,
    pub(crate) constants: Vec<Vec<u32>>,
}

impl RootState {
    /// `Set*RootSignature`: every argument is unset again, unless the same root signature is
    /// already set, whose bindings stay.
    pub(crate) fn set_root(&mut self, root: Option<RootSignature>) {
        let same = match (&self.root, &root) {
            (Some(a), Some(b)) => RootSignature::ptr_eq(a, b),
            _ => false,
        };
        if same {
            return;
        }
        let n = root.as_ref().map_or(0, |s| s.parameters.len());
        self.arguments.clear();
        self.arguments.resize(n, None);
        self.constants.clear();
        self.constants.resize(n, Vec::new());
        if let Some(s) = &root {
            for (c, p) in self.constants.iter_mut().zip(&s.parameters) {
                if let RootParameterKind::Constants { count, .. } = p.kind {
                    c.resize(count as usize, 0);
                }
            }
        }
        self.root = root;
    }
}

/// A draw's or dispatch's binding sets, with the program made for what they bind where it is
/// not the pipeline's own.
pub(super) type BoundSets<B> = (
    [Option<<B as Gpu>::BindingSet>; MAX_BINDING_SETS],
    Option<super::formats::BoundProgram<B>>,
);

/// A resource of a binding set, held while the set is made.
pub(super) enum Held<B: Gpu> {
    Uniform(B::Buffer, u64, u64),
    Texture(B::TextureView),
    Sampler(B::Sampler),
    Storage {
        buffer: B::Buffer,
        offset: u64,
        size: u64,
        writable: bool,
    },
    StorageTexture(B::TextureView, bool),
}

impl<B: Gpu> Device<B> {
    /// The binding sets of a draw or dispatch with pipeline `pid` and root arguments `state`:
    /// of the API stages `only` (`D3D12_SHADER_VISIBILITY`s), or of every stage where it is
    /// empty. `extra` are
    /// read-only storage buffers (binding, buffer, offset, size) of the pulled vertex streams,
    /// added to set 0 for the back end's stages `extra_stages`. With `program` (the vertex
    /// program the draw starts from, `VertexKind::Own` for a dispatch), also the program for what
    /// they bind (`bound_program`), whose added bindings they hold.
    pub(super) fn binding_sets(
        &mut self,
        state: &RootState,
        pid: PipelineId,
        only: &[u32],
        extra: &[(u32, &B::Buffer, u64, u64)],
        extra_stages: StageSet,
        program: Option<super::formats::VertexKind>,
    ) -> Result<BoundSets<B>, Error> {
        let mut sets: [Option<B::BindingSet>; MAX_BINDING_SETS] = Default::default();
        let mut bindings = std::mem::take(&mut self.pipelines[pid.0 as usize].bindings);
        let mut others = Vec::new();
        if !only.is_empty() {
            (bindings, others) = bindings
                .into_iter()
                .partition(|b| only.contains(&b.visibility));
        }
        let restore = |d: &mut Self, mut bindings: Vec<StageBinding>, others: Vec<StageBinding>| {
            bindings.extend(others);
            d.pipelines[pid.0 as usize].bindings = bindings;
        };
        if bindings.is_empty() && extra.is_empty() {
            restore(self, bindings, others);
            self.clear_bound();
            return match program {
                Some(v) => Ok((sets, self.bound_program(pid, v)?)),
                None => Ok((sets, None)),
            };
        }
        let result = self.resolve(state, &bindings);
        let held = match result {
            Ok(held) => held,
            Err(e) => {
                restore(self, bindings, others);
                return Err(e);
            }
        };
        let bound = match program.map(|v| self.bound_program(pid, v)) {
            Some(Ok(b)) => b,
            Some(Err(e)) => {
                restore(self, bindings, others);
                return Err(e);
            }
            None => None,
        };
        // The layers after the first of the multisampled arrays the program reads.
        let mut layers = Vec::new();
        for &(set, binding, slot, layer) in bound.as_ref().map_or(&[][..], |b| &b.1.layers) {
            let found = self
                .bound_layers
                .iter()
                .find(|l| l.1 == slot)
                .and_then(|l| {
                    l.3.get(layer as usize - 1)
                        .map(|view| (set, binding, l.2, view))
                });
            match found {
                Some(f) => layers.push(f),
                None => {
                    restore(self, bindings, others);
                    return Err(Error::Invalid(
                        "a multisampled array's layer the draw lacks",
                    ));
                }
            }
        }
        for (set, slot) in sets.iter_mut().enumerate() {
            let entries: Vec<BindingEntry<'_, B>> =
                held.iter()
                    .map(|(i, h)| (&bindings[*i], h))
                    .filter(|(b, _)| b.binding.set as usize == set)
                    .map(|(b, h)| BindingEntry {
                        binding: b.binding.binding,
                        stages: b.stages,
                        resource: match h {
                            Held::Uniform(buffer, offset, size) => {
                                BindingResource::UniformBuffer(BufferRange {
                                    buffer,
                                    offset: *offset,
                                    size: *size,
                                })
                            }
                            Held::Texture(view) => BindingResource::Texture(view),
                            Held::Sampler(sampler) => BindingResource::Sampler(sampler),
                            Held::Storage {
                                buffer,
                                offset,
                                size,
                                writable,
                            } => BindingResource::StorageBuffer {
                                range: BufferRange {
                                    buffer,
                                    offset: *offset,
                                    size: *size,
                                },
                                writable: *writable,
                            },
                            Held::StorageTexture(view, writable) => {
                                BindingResource::StorageTexture {
                                    view,
                                    writable: *writable,
                                }
                            }
                        },
                    })
                    .chain(layers.iter().filter(|l| l.0 as usize == set).map(
                        |&(_, binding, stages, view)| BindingEntry {
                            binding,
                            stages,
                            resource: BindingResource::Texture(view),
                        },
                    ))
                    .chain(extra.iter().filter(|_| set == 0).map(
                        |&(binding, buffer, offset, size)| BindingEntry {
                            binding,
                            stages: extra_stages,
                            resource: BindingResource::StorageBuffer {
                                range: BufferRange {
                                    buffer,
                                    offset,
                                    size,
                                },
                                writable: false,
                            },
                        },
                    ))
                    .collect();
            if !entries.is_empty() {
                match self.backend.create_binding_set(&entries) {
                    Ok(s) => *slot = Some(s),
                    Err(e) => {
                        drop(entries);
                        restore(self, bindings, others);
                        return Err(e.into());
                    }
                }
            }
        }
        restore(self, bindings, others);
        Ok((sets, bound))
    }

    /// Whether the root arguments the bindings of pipeline `pid` read are all set. Direct3D 12
    /// leaves a draw or dispatch reading one not set since its root signature was set undefined;
    /// the replay skips it, with a warning.
    pub(super) fn arguments_set(&mut self, state: &RootState, pid: PipelineId) -> bool {
        let Some(root) = &state.root else {
            return true;
        };
        let set = self.pipelines[pid.0 as usize]
            .bindings
            .iter()
            .all(|b| match locate(root, b) {
                Some(Source::Descriptor(i) | Source::Table(i, _)) => state.arguments[i].is_some(),
                _ => true,
            });
        if !set {
            self.messages.push(
                "warning: a draw or dispatch reading a root argument unset since its root \
                 signature was set was skipped"
                    .into(),
            );
        }
        set
    }

    /// Forgets what the last binding sets bound.
    fn clear_bound(&mut self) {
        self.bound_formats.clear();
        self.bound_helpers.clear();
        self.bound_sampling.clear();
        self.bound_through.clear();
        self.bound_clamps.clear();
        self.bound_samplers.clear();
        self.bound_unfiltered.clear();
        self.bound_swizzles.clear();
        self.bound_layers.clear();
        self.bound_offsets.clear();
        // Views read through buffers before a binding failed.
        self.through.clear();
    }

    /// Each binding's resource, by its index in `bindings`.
    fn resolve(
        &mut self,
        state: &RootState,
        bindings: &[StageBinding],
    ) -> Result<Vec<(usize, Held<B>)>, Error> {
        let root = state
            .root
            .clone()
            .ok_or(Error::Invalid("drawing with no root signature"))?;
        let mut held = Vec::with_capacity(bindings.len());
        self.clear_bound();
        for (index, b) in bindings.iter().enumerate() {
            let source = locate(&root, b).ok_or(Error::Invalid(
                "the bound root signature lacks a binding a shader reads",
            ))?;
            let argument = |i: usize| {
                state.arguments[i].ok_or(Error::Invalid("a root argument the draw reads is unset"))
            };
            let h = match (b.binding.kind, source) {
                (SlotKind::Uniform, Source::Constants(i)) => {
                    let mut bytes: Vec<u8> = state.constants[i]
                        .iter()
                        .flat_map(|v| v.to_le_bytes())
                        .collect();
                    bytes.resize(
                        bytes
                            .len()
                            .max(b.declared as usize)
                            .next_multiple_of(CONSTANT_REGISTER as usize),
                        0,
                    );
                    self.backend.record_slow_path(SlowPath::ImmediatesSpilled);
                    let align = self.backend.caps().limits.min_uniform_offset_alignment;
                    let mut offset = [0];
                    let buffer = self.backend.write_buffer_ring(
                        wcontainers_gpu::RingKind::Data,
                        &[&bytes],
                        align,
                        &mut offset,
                    )?;
                    Held::Uniform(buffer, offset[0], bytes.len() as u64)
                }
                (kind, Source::Descriptor(i)) => {
                    let RootArgument::Descriptor(address) = argument(i)? else {
                        return Err(Error::Invalid("a table set for a root descriptor"));
                    };
                    match (kind, b.form) {
                        (SlotKind::Counter, _) => {
                            return Err(Error::Invalid(
                                "a counter of a root unordered access view",
                            ));
                        }
                        (SlotKind::Uniform, _) => {
                            self.constant_buffer(address, None, b.declared)?
                        }
                        (_, Form::Buffer { writable }) => self.root_buffer(address, b, writable)?,
                        _ => {
                            return Err(Error::Invalid("a root descriptor for a shader's texture"));
                        }
                    }
                }
                (kind, Source::Table(i, index)) => {
                    let RootArgument::Table(start) = argument(i)? else {
                        return Err(Error::Invalid("a root descriptor set for a table"));
                    };
                    let handle = start + u64::from(index) * crate::address::DESCRIPTOR_SIZE;
                    match (kind, self.descriptor_at(handle)?) {
                        (SlotKind::Uniform, Descriptor::ConstantBuffer { address, size }) => {
                            self.constant_buffer(address, Some(u64::from(size)), b.declared)?
                        }
                        (SlotKind::Texture, Descriptor::ShaderResource(v)) if b.texel => {
                            self.texel_view(&v, b, false)?
                        }
                        (SlotKind::Texture, Descriptor::ShaderResource(v))
                            if b.form != Form::Plain =>
                        {
                            self.buffer_view(&v, b, false)?
                        }
                        (SlotKind::Texture, Descriptor::ShaderResource(v)) => {
                            let view = self.shader_resource(&v, b)?;
                            self.note_clamp(&v, b)?;
                            self.note_filtering(Some(&v), b)?;
                            let components = FORMAT_FACTS[dxgi(v.format)? as usize].components;
                            self.bound_helpers.push((
                                b.visibility,
                                HelperValue::TextureComponents {
                                    texture: b.binding.binding
                                        - SLOT_KINDS[b.binding.kind as usize].first_binding,
                                },
                                pull::words(&[components]),
                            ));
                            Held::Texture(view)
                        }
                        (SlotKind::Counter, Descriptor::UnorderedAccess(v)) => {
                            self.view_counter(&v)?
                        }
                        (SlotKind::Storage, Descriptor::UnorderedAccess(v)) => match b.form {
                            Form::Buffer { writable } if b.texel => {
                                self.texel_view(&v, b, writable)?
                            }
                            Form::Buffer { writable } if b.through => self.texels_through(
                                &v,
                                b,
                                writable,
                                SlowPath::AtomicsThroughBuffer,
                            )?,
                            Form::Image { read, writable }
                                if !self.stores(v.format, read, writable) =>
                            {
                                self.texels_through(
                                    &v,
                                    b,
                                    writable,
                                    SlowPath::StorageFormatThroughBuffer,
                                )?
                            }
                            Form::Buffer { writable } => self.buffer_view(&v, b, writable)?,
                            Form::Image { writable, .. } => {
                                self.note(v.resource, writable);
                                let view = self.storage_texture(&v, b)?;
                                self.bound_formats.push((
                                    b.visibility,
                                    (
                                        true,
                                        b.binding.binding
                                            - SLOT_KINDS[b.binding.kind as usize].first_binding,
                                    ),
                                    dxgi(v.format)?,
                                ));
                                Held::StorageTexture(view, writable)
                            }
                            Form::Plain => return Err(Error::Invalid("a storage binding")),
                        },
                        (SlotKind::Sampler, Descriptor::Sampler(v)) => {
                            Held::Sampler(self.sampler(&v, b)?)
                        }
                        (SlotKind::Sampler, Descriptor::Empty) => {
                            return Err(Error::Invalid("an empty sampler descriptor"));
                        }
                        (kind, Descriptor::Empty) => {
                            if kind == SlotKind::Texture {
                                self.note_filtering(None, b)?;
                            }
                            self.null(kind, b)?
                        }
                        _ => return Err(Error::Invalid("a descriptor of another kind")),
                    }
                }
                (SlotKind::Sampler, Source::Static(i)) => {
                    let v = crate::state::static_sampler(&root.samplers[i]);
                    Held::Sampler(self.sampler(&v, b)?)
                }
                _ => return Err(Error::NotImplemented("this kind of root binding")),
            };
            held.push((index, h));
        }
        Ok(held)
    }

    /// The zeros a null descriptor binds for `b`.
    fn null(&mut self, kind: SlotKind, b: &StageBinding) -> Result<Held<B>, Error> {
        Ok(match (kind, b.form) {
            (SlotKind::Uniform, _) => Held::Uniform(
                self.null_buffer(false)?,
                0,
                b.declared
                    .clamp(CONSTANT_REGISTER, null::NULL_BYTES)
                    .next_multiple_of(CONSTANT_REGISTER),
            ),
            (_, Form::Buffer { writable }) => {
                if b.through {
                    // A null view holds no texel.
                    self.bound_helpers.push((
                        b.visibility,
                        HelperValue::TexelLayout {
                            slot: b.binding.binding
                                - SLOT_KINDS[b.binding.kind as usize].first_binding,
                        },
                        pull::words(&[0; 5]),
                    ));
                }
                if b.texel {
                    // A null typed buffer holds no element; its format stays the program's.
                    self.bound_helpers
                        .push((b.visibility, texel_value(b), pull::words(&[0, 0])));
                }
                Held::Storage {
                    buffer: self.null_buffer(writable)?,
                    offset: 0,
                    size: null::NULL_BYTES,
                    writable,
                }
            }
            (_, Form::Image { writable, .. }) => {
                let shape = b
                    .shape
                    .ok_or(Error::NotImplemented("null views of this storage texture"))?;
                // A null view's format is the program's own: its reads are zeros and its
                // writes are dropped in any format.
                self.bound_formats.push((
                    b.visibility,
                    (
                        true,
                        b.binding.binding - SLOT_KINDS[b.binding.kind as usize].first_binding,
                    ),
                    shape.format,
                ));
                Held::StorageTexture(self.null_view(shape, writable)?, writable)
            }
            (_, Form::Plain) => {
                let shape = b.shape.ok_or(Error::NotImplemented(
                    "null views of one-dimensional textures",
                ))?;
                // Every component of a null view reads zero.
                self.bound_helpers.push((
                    b.visibility,
                    HelperValue::TextureComponents {
                        texture: b.binding.binding
                            - SLOT_KINDS[b.binding.kind as usize].first_binding,
                    },
                    pull::words(&[0b1111]),
                ));
                Held::Texture(self.null_view(shape, false)?)
            }
        })
    }

    /// A uniform binding of the program's `declared` block at a GPU virtual address, through a
    /// view of `view` bytes (a root descriptor has none). Direct3D reads a view past its end, and
    /// a view past its buffer's end, as zeros: such a block is read from a copy of the bytes there
    /// with a zero tail (`ConstantBufferGrown`).
    fn constant_buffer(
        &mut self,
        address: u64,
        view: Option<u64>,
        declared: u64,
    ) -> Result<Held<B>, Error> {
        let (id, offset) = self
            .addresses
            .find(address)
            .ok_or(Error::Invalid("a constant buffer view of no buffer"))?;
        let size = declared.max(CONSTANT_REGISTER);
        let r = &self.resources[id.0 as usize];
        let (width, heap) = (r.desc.width, r.heap);
        let stored = super::stored_size(width, self.backend.caps().limits.max_buffer_size);
        let end = view.map_or(stored, |v| stored.min(offset.saturating_add(v)));
        if offset + size <= end {
            self.upload(id)?;
            self.note(id, false);
            return Ok(Held::Uniform(self.buffer(id)?.0.clone(), offset, size));
        }
        // Only an upload buffer's bytes are all the program's own; the GPU writes the others.
        if heap != HeapType::Upload {
            return Err(Error::NotImplemented(
                "a constant buffer view shorter than the program's block, or past its buffer's \
                 end, of a buffer not in an upload heap",
            ));
        }
        let Some(Resource {
            storage: Storage::Buffer {
                host: Some(host), ..
            },
            ..
        }) = self.resources.get(id.0 as usize)
        else {
            return Err(Error::Invalid("an upload buffer without its memory"));
        };
        self.backend.record_slow_path(SlowPath::ConstantBufferGrown);
        let held = host.cells();
        let (start, end) = (
            offset as usize,
            (end.min(width) as usize).max(offset as usize),
        );
        let mut bytes: Vec<u8> = held
            .get(start..end.min(held.len()))
            .unwrap_or_default()
            .iter()
            .map(Cell::get)
            .collect();
        bytes.resize(size.next_multiple_of(CONSTANT_REGISTER) as usize, 0);
        let align = self.backend.caps().limits.min_uniform_offset_alignment;
        let mut at = [0];
        let buffer = self.backend.write_buffer_ring(
            wcontainers_gpu::RingKind::Data,
            &[&bytes],
            align,
            &mut at,
        )?;
        Ok(Held::Uniform(buffer, at[0], bytes.len() as u64))
    }

    /// The counter of an unordered access view, as a writable storage word; zeros whose writes
    /// are dropped for a view made without one (Direct3D 12 leaves that undefined).
    fn view_counter(&mut self, v: &ResourceView) -> Result<Held<B>, Error> {
        if v.counter() == 0 {
            return Ok(Held::Storage {
                buffer: self.null_buffer(true)?,
                offset: 0,
                size: 4,
                writable: true,
            });
        }
        let (id, offset) = self
            .addresses
            .find(v.counter())
            .ok_or(Error::Invalid("a view counter in no buffer"))?;
        self.storage_range(id, offset, 4, true)
    }

    /// A root shader resource or unordered access view: the buffer from `address` to its end.
    fn root_buffer(
        &mut self,
        address: u64,
        b: &StageBinding,
        writable: bool,
    ) -> Result<Held<B>, Error> {
        let (id, offset) = self
            .addresses
            .find(address)
            .ok_or(Error::Invalid("a root buffer view of no buffer"))?;
        let size = self.resources[id.0 as usize].desc.width - offset;
        self.own_storage(b, id, offset, size, writable)
    }

    /// A storage buffer of the program's own slot `b`: bytes `offset..offset + size` of buffer
    /// `id`; where the back end cannot bind it at `offset`, bound from the largest offset below
    /// it that is a multiple of both its storage alignment and the program's element, with the
    /// rest in the program's
    /// helper constants (`HelperValue::StorageOffset`), which a program made with
    /// `VariantFlags::STORAGE_OFFSET` adds to its addresses.
    fn own_storage(
        &mut self,
        b: &StageBinding,
        id: ResourceId,
        offset: u64,
        size: u64,
        writable: bool,
    ) -> Result<Held<B>, Error> {
        let align = u64::from(self.backend.caps().limits.min_storage_offset_alignment);
        let stride = u64::from(b.binding.stride).max(1);
        let step = (1..=stride)
            .map(|k| align * k)
            .find(|s| s.is_multiple_of(stride))
            .unwrap_or(align * stride);
        // A view the back end binds where it starts needs no rest.
        let start = match offset.is_multiple_of(align) {
            true => offset,
            false => offset - offset % step,
        };
        let rest = offset - start;
        if !rest.is_multiple_of(stride) {
            return Err(Error::NotImplemented(
                "a buffer view starting inside one of the program's elements",
            ));
        }
        let value = HelperValue::StorageOffset {
            set: b.binding.set,
            binding: b.binding.binding,
        };
        self.bound_helpers
            .push((b.visibility, value, pull::words(&[rest as u32])));
        if rest != 0 {
            self.backend
                .record_slow_path(SlowPath::StorageOffsetInShader);
            self.bound_offsets.push(b.visibility);
        }
        self.storage_range(id, start, rest + size, writable)
    }

    /// A raw or structured buffer view, read or written as a storage buffer. A typed view the
    /// program declares raw or structured is its elements' bytes, as the hardware addresses them.
    fn buffer_view(
        &mut self,
        v: &ResourceView,
        b: &StageBinding,
        writable: bool,
    ) -> Result<Held<B>, Error> {
        let raw = v.flags & 1 != 0;
        let element = match (raw, v.stride) {
            (true, _) => 4,
            (false, 0) => u64::from(FORMAT_FACTS[dxgi(v.format)? as usize].block.2),
            (false, stride) => u64::from(stride),
        };
        if !matches!(
            self.resources.get(v.resource.0 as usize),
            Some(Resource {
                storage: Storage::Buffer { .. },
                ..
            })
        ) {
            return Err(Error::Invalid("a buffer view of a texture"));
        }
        let offset = v.first_element * element;
        let size = u64::from(v.count) * element;
        self.own_storage(b, v.resource, offset, size, writable)
    }

    /// A typed buffer view read through a storage buffer of its words: bound from its first
    /// element rounded down to the storage alignment, its place in the bound range and its
    /// element count in the program's helper block, its format noted for the program's variant.
    fn texel_view(
        &mut self,
        v: &ResourceView,
        b: &StageBinding,
        writable: bool,
    ) -> Result<Held<B>, Error> {
        if v.flags & 1 != 0 || v.stride != 0 {
            return Err(Error::NotImplemented(
                "a raw or structured view where the program declares a typed buffer",
            ));
        }
        let width = match self.resources.get(v.resource.0 as usize) {
            Some(Resource {
                storage: Storage::Buffer { .. },
                desc,
                ..
            }) => desc.width,
            _ => return Err(Error::Invalid("a buffer view of a texture")),
        };
        let format = dxgi(v.format)?;
        let element = u64::from(FORMAT_FACTS[format as usize].block.2);
        let offset = v.first_element * element;
        let size = u64::from(v.count) * element;
        if offset + size > width {
            return Err(Error::Invalid("a buffer view past its buffer's end"));
        }
        let align = u64::from(self.backend.caps().limits.min_storage_offset_alignment);
        let start = offset - offset % align;
        let rest = offset - start;
        let bound = (rest + size)
            .max(STORAGE_WORD)
            .min(width.next_multiple_of(STORAGE_WORD) - start);
        self.backend
            .record_slow_path(SlowPath::TexelBufferAsStorage);
        self.bound_formats.push((
            b.visibility,
            (
                b.binding.kind != SlotKind::Texture,
                b.binding.binding - SLOT_KINDS[b.binding.kind as usize].first_binding,
            ),
            format,
        ));
        self.bound_helpers.push((
            b.visibility,
            texel_value(b),
            pull::words(&[rest as u32, v.count]),
        ));
        self.storage_range(v.resource, start, bound, writable)
    }

    /// A storage binding of bytes `offset..offset + size` of buffer `id`.
    fn storage_range(
        &mut self,
        id: ResourceId,
        offset: u64,
        size: u64,
        writable: bool,
    ) -> Result<Held<B>, Error> {
        let align = u64::from(self.backend.caps().limits.min_storage_offset_alignment);
        if !offset.is_multiple_of(align) {
            return Err(Error::Invalid(
                "a storage range at an offset the back end cannot bind",
            ));
        }
        if offset + size
            > self.resources[id.0 as usize]
                .desc
                .width
                .next_multiple_of(STORAGE_WORD)
        {
            return Err(Error::Invalid("a buffer view past its buffer's end"));
        }
        if writable && self.resources[id.0 as usize].heap == HeapType::Shared {
            return Err(Error::NotImplemented(
                "unordered access buffers in a custom heap the CPU sees",
            ));
        }
        self.upload(id)?;
        self.note(id, writable);
        Ok(Held::Storage {
            buffer: self.buffer(id)?.0.clone(),
            offset,
            size: size.next_multiple_of(STORAGE_WORD),
            writable,
        })
    }

    /// Notes a shader resource view's minimum level-of-detail clamp (`ResourceMinLODClamp`, in
    /// the resource's levels) for the program's variant, with its `HelperValue::MinLod`: the
    /// clamp in the view's levels and the view's level count.
    fn note_clamp(&mut self, v: &ResourceView, b: &StageBinding) -> Result<(), Error> {
        let clamp = f32::from_bits(v.min_lod) - v.mip as f32;
        if clamp <= 0.0 {
            return Ok(());
        }
        let texture = b.binding.binding - SLOT_KINDS[b.binding.kind as usize].first_binding;
        if !matches!(b.visibility, 0 | PIXEL) || texture >= 128 {
            return Err(Error::NotImplemented(
                "a minimum level-of-detail clamp in a vertex or geometry shader or past \
                 texture slot 127",
            ));
        }
        let levels = match self.resources.get(v.resource.0 as usize) {
            Some(Resource {
                storage: Storage::Texture { desc, .. },
                ..
            }) if v.count == u32::MAX => desc.mip_levels.saturating_sub(v.mip),
            _ => v.count,
        };
        self.bound_clamps.push((b.visibility, texture, clamp));
        self.bound_helpers.push((
            b.visibility,
            HelperValue::MinLod { texture },
            pull::words(&[clamp.to_bits(), levels]),
        ));
        Ok(())
    }

    /// Notes a texture the back end cannot filter: one the program declares as depth (the back
    /// end's depth textures take no filtering sampler), or one null (`None`) or not in a format the
    /// back end filters (a depth texture read as its depth, or a float format without filtering).
    /// The program then filters it where a filtering sampler samples it (`formats.rs`).
    fn note_filtering(&mut self, v: Option<&ResourceView>, b: &StageBinding) -> Result<(), Error> {
        if !reconverted(b) {
            return Ok(());
        }
        if b.compared {
            self.bound_unfiltered.push((
                b.visibility,
                b.binding.binding - SLOT_KINDS[b.binding.kind as usize].first_binding,
            ));
            return Ok(());
        }
        let Some(v) = v else {
            return Ok(());
        };
        let stored = match self.resources.get(v.resource.0 as usize) {
            Some(Resource {
                storage: Storage::Texture { desc, .. },
                ..
            }) => desc.format,
            _ => return Ok(()),
        };
        let format = dxgi(v.format)?;
        let filters =
            |f: Format| self.backend.caps().formats.uses[f as usize].contains(FormatUse::FILTER);
        // A view reading a depth texture's depth reads a texture of the depth format.
        let read = if FORMAT_FACTS[stored as usize].depth_stencil {
            stored
        } else {
            format
        };
        if !filters(read) {
            self.bound_unfiltered.push((
                b.visibility,
                b.binding.binding - SLOT_KINDS[b.binding.kind as usize].first_binding,
            ));
        }
        Ok(())
    }

    /// The back end's sampler for `v` with its minimum level raised to `clamp`, for a merged
    /// sampler of a clamped program.
    pub(super) fn clamped_sampler(
        &mut self,
        v: &crate::list::SamplerView,
        clamp: f32,
    ) -> Result<B::Sampler, Error> {
        let mut desc = crate::state::sampler(v, self.backend.caps())?;
        desc.lod_range[0] = f32::from_bits(desc.lod_range[0]).max(clamp).to_bits();
        if let Some(s) = self.samplers.get(&desc) {
            return Ok(s.clone());
        }
        let s = self.backend.create_sampler(&desc)?;
        self.samplers.insert(desc, s.clone());
        Ok(s)
    }

    /// A storage texture of DXGI format `value` that the program reads, writes or both binds
    /// as one on the back end. Read and written ones take only the 32-bit single-channel formats,
    /// WGSL's `read_write` formats, as the converter does.
    fn stores(&self, value: u32, read: bool, writable: bool) -> bool {
        dxgi(value).is_ok_and(|f| {
            let uses = self.backend.caps().formats.uses[f as usize];
            match (read, writable) {
                (true, true) => {
                    matches!(f, Format::R32Float | Format::R32Uint | Format::R32Sint)
                        && uses.contains(FormatUse::STORAGE_READ | FormatUse::STORAGE_WRITE)
                }
                (true, false) => uses.contains(FormatUse::STORAGE_READ),
                _ => uses.contains(FormatUse::STORAGE_WRITE),
            }
        })
    }

    /// The texture view an unordered access view of a texture names.
    fn storage_texture(
        &mut self,
        v: &ResourceView,
        b: &StageBinding,
    ) -> Result<B::TextureView, Error> {
        // One-dimensional textures are stored as 2D ones of one row.
        let dimension = match v.dimension {
            UAV_DIMENSION_TEXTURE1D | UAV_DIMENSION_TEXTURE2D => ViewDimension::D2,
            UAV_DIMENSION_TEXTURE1DARRAY | UAV_DIMENSION_TEXTURE2DARRAY => ViewDimension::D2Array,
            UAV_DIMENSION_TEXTURE3D => ViewDimension::D3,
            UAV_DIMENSION_BUFFER => return Err(Error::NotImplemented(OTHER_UAV_DIMENSION)),
            _ => return Err(Error::Invalid("an unordered access view's dimension")),
        };
        // Array sizes past the texture's layers (such as -1) take the layers left, as for
        // shader resource views.
        let layers = match self.resources.get(v.resource.0 as usize) {
            Some(Resource {
                storage: Storage::Texture { desc, .. },
                ..
            }) => desc.depth_or_layers,
            _ => return Err(Error::Invalid("a texture view of no texture")),
        };
        let layer_count = match dimension {
            ViewDimension::D2Array => v.layers.min(layers.saturating_sub(v.first_layer)),
            _ => 1,
        };
        if dimension == ViewDimension::D3 && v.first_layer != 0 {
            return Err(Error::NotImplemented(
                "storage views of part of a 3D texture",
            ));
        }
        let dimension = declared_dimension(dimension, layer_count, b);
        if let Some(shape) = b.shape.filter(|s| s.dimension != dimension) {
            self.messages.push(format!(
                "an unordered access view of D3D12_UAV_DIMENSION {} bound at slot {:?} of a \
                 program declaring {:?}",
                v.dimension, b.binding, shape.dimension
            ));
            return Err(Error::NotImplemented(OTHER_UAV_DIMENSION));
        }
        self.texture_view(
            v.resource,
            TextureViewDesc {
                format: dxgi(v.format)?,
                dimension,
                base_mip: v.mip,
                mip_count: 1,
                base_layer: v.first_layer,
                layer_count,
                stencil: false,
            },
        )
    }

    /// The texture view a shader resource view bound for `b` names. A component mapping other
    /// than what the format reads, and a multisampled array's layer count, are noted for the
    /// program's variant (`formats.rs`); the layer count for pixel and compute programs only.
    fn shader_resource(
        &mut self,
        v: &ResourceView,
        b: &StageBinding,
    ) -> Result<B::TextureView, Error> {
        // Direct3D's stencil views read the stencil in green, the interface's in the first
        // component.
        let stencil = matches!(v.format, 22 | 47);
        let components = dxgi(v.format).map_or(0b1111, |f| FORMAT_FACTS[f as usize].components);
        let swizzle = match stencil || !reads_as_identity(v.mapping, components) {
            true => Some(
                view_mapping(v.mapping, stencil)
                    .ok_or(Error::Invalid("a shader resource view's component mapping"))?,
            ),
            false => None,
        };
        let (texture_desc, mips) = match self.resources.get(v.resource.0 as usize) {
            Some(Resource {
                storage: Storage::Texture { desc, .. },
                ..
            }) => (*desc, desc.mip_levels),
            _ => return Err(Error::NotImplemented("buffers read through views")),
        };
        if let Some(map) = swizzle {
            if !reconverted(b) {
                return Err(Error::NotImplemented(
                    "a component mapping or stencil view read in a geometry, hull or domain \
                     shader or a vertex shader before one",
                ));
            }
            self.backend.record_slow_path(SlowPath::SwizzleInShader);
            self.bound_swizzles.push((
                b.visibility,
                b.binding.binding - SLOT_KINDS[b.binding.kind as usize].first_binding,
                map,
            ));
        }
        // Comparison sampling reads a texture not stored in a depth format through its depth twin.
        let (resource, depth) =
            if b.compared && !FORMAT_FACTS[texture_desc.format as usize].depth_stencil {
                let (twin, format) = self.depth_twin(v.resource)?;
                (twin, Some(format))
            } else {
                (v.resource, None)
            };
        // One-dimensional textures are stored as 2D ones of one row.
        let (dimension, arrayed) = match v.dimension {
            SRV_DIMENSION_TEXTURE1D | SRV_DIMENSION_TEXTURE2D | SRV_DIMENSION_TEXTURE2DMS => {
                (ViewDimension::D2, false)
            }
            SRV_DIMENSION_TEXTURE1DARRAY | SRV_DIMENSION_TEXTURE2DARRAY => {
                (ViewDimension::D2Array, true)
            }
            // A multisampled array is read as a texture per layer (`VariantKey::texture_layers`).
            SRV_DIMENSION_TEXTURE2DMSARRAY => (ViewDimension::D2, true),
            SRV_DIMENSION_TEXTURE3D => (ViewDimension::D3, false),
            SRV_DIMENSION_TEXTURECUBE => (ViewDimension::Cube, false),
            SRV_DIMENSION_TEXTURECUBEARRAY => (ViewDimension::CubeArray, true),
            _ => return Err(Error::Invalid("a shader resource view's dimension")),
        };
        let mip_count = if v.count == u32::MAX {
            mips.saturating_sub(v.mip)
        } else {
            v.count
        };
        // Array sizes past the texture's layers (such as -1) take the layers left.
        let left = texture_desc.depth_or_layers.saturating_sub(v.first_layer);
        let layer_count = match dimension {
            ViewDimension::D3 => 1,
            ViewDimension::Cube => 6,
            ViewDimension::CubeArray => v.layers.min(left / 6) * 6,
            _ if arrayed => v.layers.min(left),
            _ => 1,
        };
        self.note(resource, false);
        let format = match depth {
            Some(f) => f,
            None => dxgi(v.format)?,
        };
        // Direct3D returns what the view's format gives and the shader takes those bits as the
        // type it declares; the back ends read a view only as its own type, so the program is
        // converted again reading the view's values by their bits (`VariantKey::texel_formats`).
        let read_as = |f: Format| match FORMAT_FACTS[f as usize].kind {
            FormatKind::Uint | FormatKind::Stencil => FormatKind::Uint,
            FormatKind::Sint => FormatKind::Sint,
            _ => FormatKind::Float,
        };
        if let Some(shape) = b.shape.filter(|s| !s.storage)
            && read_as(shape.format)
                != if stencil {
                    FormatKind::Uint
                } else {
                    read_as(format)
                }
        {
            if stencil || !reconverted(b) {
                return Err(Error::NotImplemented(
                    "a texture read as another type than its view's format, of a stencil view or \
                     in a geometry, hull or domain shader or a vertex shader before one",
                ));
            }
            self.bound_formats.push((
                b.visibility,
                (
                    false,
                    b.binding.binding - SLOT_KINDS[b.binding.kind as usize].first_binding,
                ),
                format,
            ));
        }
        let dimension = declared_dimension(dimension, layer_count, b);
        // Direct3D leaves a view of another dimension than the declaration undefined, and the
        // back end refuses the binding, also of a single-sampled view where the program declares a
        // multisampled texture or the reverse; a multisampled array is read as a texture per layer.
        let multisampled = v.dimension == SRV_DIMENSION_TEXTURE2DMS;
        if v.dimension != SRV_DIMENSION_TEXTURE2DMSARRAY
            && let Some(shape) = b
                .shape
                .filter(|s| s.dimension != dimension || (s.samples > 1) != multisampled)
        {
            self.messages.push(format!(
                "a shader resource view of D3D12_SRV_DIMENSION {} bound at slot {:?} of a \
                 program declaring {:?}",
                v.dimension, b.binding, shape.dimension
            ));
            return Err(Error::NotImplemented(
                "a shader resource view of another dimension than the program declares",
            ));
        }
        let desc = TextureViewDesc {
            format,
            dimension,
            base_mip: v.mip,
            mip_count,
            base_layer: v.first_layer,
            layer_count,
            stencil,
        };
        if v.dimension != SRV_DIMENSION_TEXTURE2DMSARRAY {
            return self.texture_view(resource, desc);
        }
        if layer_count != 1 && !matches!(b.visibility, 0 | PIXEL) {
            return Err(Error::NotImplemented(
                "a multisampled array of several layers read in a vertex, geometry, hull or \
                 domain shader",
            ));
        }
        if layer_count == 0 {
            return Err(Error::Invalid("a multisampled array view of no layer"));
        }
        let one = |layer| TextureViewDesc {
            base_layer: layer,
            layer_count: 1,
            ..desc
        };
        let first = self.texture_view(resource, one(v.first_layer))?;
        let mut rest = Vec::with_capacity(layer_count as usize - 1);
        for layer in v.first_layer + 1..v.first_layer + layer_count {
            rest.push(self.texture_view(resource, one(layer))?);
        }
        if layer_count > 1 {
            self.bound_layers.push((
                b.visibility,
                b.binding.binding - SLOT_KINDS[b.binding.kind as usize].first_binding,
                b.stages,
                rest,
            ));
        }
        Ok(first)
    }

    /// The back end's sampler for a sampler descriptor bound for `b`, made once per description;
    /// what the program applies itself is noted for its variant, with its helper values.
    fn sampler(
        &mut self,
        v: &crate::list::SamplerView,
        b: &StageBinding,
    ) -> Result<B::Sampler, Error> {
        let caps = self.backend.caps();
        let desc = crate::state::sampler(v, caps)?;
        self.bound_samplers.push((
            b.visibility,
            b.binding.binding - SLOT_KINDS[b.binding.kind as usize].first_binding,
            *v,
        ));
        let (bias, border) = crate::state::in_program(v, caps);
        if bias || border {
            if !reconverted(b) {
                return Err(Error::NotImplemented(
                    "level-of-detail bias, border or mirror-once sampling in a geometry, hull or \
                     domain shader or a vertex shader before one",
                ));
            }
            let sampler = b.binding.binding - SLOT_KINDS[b.binding.kind as usize].first_binding;
            if sampler >= 16 {
                return Err(Error::NotImplemented(
                    "sampling in the program through a sampler slot past 15",
                ));
            }
            self.bound_sampling
                .push((b.visibility, sampler, bias, border));
            let state = crate::state::sampler_state(v, &desc);
            self.bound_helpers.extend([
                (
                    b.visibility,
                    HelperValue::LodBias { sampler },
                    pull::words(&[v.lod_bias]),
                ),
                (
                    b.visibility,
                    HelperValue::BorderColor { sampler },
                    pull::words(&v.border),
                ),
                (b.visibility, HelperValue::SamplerState { sampler }, state),
            ]);
        }
        if let Some(s) = self.samplers.get(&desc) {
            return Ok(s.clone());
        }
        let s = self.backend.create_sampler(&desc)?;
        self.samplers.insert(desc, s.clone());
        Ok(s)
    }

    /// Writes an upload or shared buffer's memory to the GPU, once per `ExecuteCommandLists`. Of a
    /// shared buffer, the bytes GPU work wrote and the program has not got yet are left out (the
    /// GPU's copy is newer); those another buffer over the same memory got are waited for first.
    pub(super) fn upload(&mut self, id: ResourceId) -> Result<(), Error> {
        let Some(Resource {
            heap,
            storage: Storage::Buffer {
                host: Some(host), ..
            },
            ..
        }) = self.resources.get(id.0 as usize)
        else {
            return Ok(());
        };
        if !heap.uploads() || self.uploaded.contains(&id) {
            return Ok(());
        }
        let mut skip = Vec::new();
        if *heap == HeapType::Shared {
            let (memory, at, len) = (host.memory.clone(), host.offset, host.len);
            let mut wait = Vec::new();
            for (i, r) in self.reads.iter().enumerate() {
                let Some(Resource {
                    storage: Storage::Buffer { host: Some(h), .. },
                    ..
                }) = self.resources.get(r.resource.0 as usize)
                else {
                    continue;
                };
                let start = h.offset + r.offset;
                let (start, end) = (start.max(at), (start + r.size).min(at + len));
                if !Rc::ptr_eq(&h.memory, &memory) || start >= end {
                    continue;
                }
                if r.resource == id {
                    skip.push((start - at, end - at));
                } else if r.submission.is_some() {
                    wait.push(i);
                } else {
                    return Err(Error::NotImplemented(
                        "a shared buffer read after an overlapping one was written in the same submission",
                    ));
                }
            }
            if !wait.is_empty() {
                self.backend.record_slow_path(SlowPath::ReadBackWait);
            }
            for (k, i) in wait.into_iter().enumerate() {
                self.finish_read(i - k);
            }
            skip.sort_unstable();
        }
        let Some(Resource {
            storage:
                Storage::Buffer {
                    buffer,
                    host: Some(host),
                },
            ..
        }) = self.resources.get(id.0 as usize)
        else {
            return Ok(());
        };
        self.backend.record_slow_path(SlowPath::MappedUploadWhole);
        let cells = host.cells();
        let mut from = 0;
        for (start, end) in skip.into_iter().chain([(cells.len(), cells.len())]) {
            if start > from {
                self.staging.clear();
                self.staging
                    .extend(cells[from..start].iter().map(Cell::get));
                self.backend.write_buffer(
                    buffer,
                    from as u64,
                    &self.staging,
                    WriteMode::NoOverwrite,
                );
            }
            from = from.max(end);
        }
        self.uploaded.push(id);
        Ok(())
    }
}

/// Whether `mapping` (`D3D12_SHADER_COMPONENT_MAPPING`, three bits a component) reads what the
/// identity does from a view whose format has `components` (a bit each from red): a component
/// the format lacks reads zero, one for alpha, so naming it or forcing that value is the same.
fn reads_as_identity(mapping: u32, components: u32) -> bool {
    #[derive(PartialEq)]
    enum Read {
        Texel(u32),
        Zero,
        One,
    }
    let read = |source: u32| match source {
        0..=3 if components & (1 << source) != 0 => Some(Read::Texel(source)),
        3 | 5 => Some(Read::One),
        0..=2 | 4 => Some(Read::Zero),
        _ => None,
    };
    (0..4).all(|i| {
        let source = (mapping >> (3 * i)) & 7;
        read(source).is_some_and(|r| Some(r) == read(i))
    })
}

/// The components a shader resource view of `mapping` reads, as the program applies them to
/// the interface's view; `stencil` for Direct3D's stencil views, whose texels hold the stencil in
/// green and the interface's in the first component (the others read zero, alpha one). `None`
/// for a mapping naming no component or value.
fn view_mapping(mapping: u32, stencil: bool) -> Option<[ViewComponent; 4]> {
    use ViewComponent as C;
    let mut out = [C::Zero; 4];
    for (i, c) in out.iter_mut().enumerate() {
        *c = match ((mapping >> (3 * i)) & 7, stencil) {
            (0, false) => C::R,
            (1, false) => C::G,
            (2, false) => C::B,
            (3, false) => C::A,
            (1, true) => C::R,
            (0 | 2, true) | (4, _) => C::Zero,
            (3, true) | (5, _) => C::One,
            _ => return None,
        };
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::{RootState, reads_as_identity, view_mapping};
    use crate::list::RootArgument;
    use crate::root::{RootParameter, RootParameterKind, RootSignature, RootSignatureDesc};
    use wcontainers_gpu::reflect::ViewComponent as C;

    #[test]
    fn setting_the_same_root_signature_again_keeps_its_bindings() {
        let count = 4;
        let signature = || {
            RootSignature::new(RootSignatureDesc {
                version: 1,
                parameters: vec![
                    RootParameter {
                        kind: RootParameterKind::Constants {
                            register: 0,
                            space: 0,
                            count,
                        },
                        visibility: 0,
                    },
                    RootParameter {
                        kind: RootParameterKind::Table(Vec::new()),
                        visibility: 0,
                    },
                ],
                samplers: Vec::new(),
                flags: 0,
            })
        };
        let (first, equal_but_another) = (signature(), signature());
        let constants = vec![7; count as usize];
        let table = Some(RootArgument::Table(64));
        let mut state = RootState::default();
        state.set_root(Some(first.clone()));
        state.constants[0].clone_from(&constants);
        state.arguments[1] = table;
        state.set_root(Some(first));
        assert_eq!(
            (&state.constants[0], state.arguments[1]),
            (&constants, table)
        );
        state.set_root(Some(equal_but_another));
        assert_eq!(
            (&state.constants[0], state.arguments[1]),
            (&vec![0; count as usize], None)
        );
    }

    #[test]
    fn stencil_views_read_the_stencil_where_their_mapping_names_green() {
        let map = |c: [u32; 4]| c[0] | c[1] << 3 | c[2] << 6 | c[3] << 9 | 1 << 12;
        assert_eq!(
            view_mapping(0x1688, true),
            Some([C::Zero, C::R, C::Zero, C::One])
        );
        assert_eq!(view_mapping(map([1, 1, 1, 1]), true), Some([C::R; 4]));
        assert_eq!(
            view_mapping(map([2, 1, 0, 5]), false),
            Some([C::B, C::G, C::R, C::One])
        );
        assert_eq!(view_mapping(map([0, 1, 2, 6]), false), None);
    }

    #[test]
    fn mappings_read_as_identity_only_where_each_component_reads_the_same() {
        let map = |c: [u32; 4]| c[0] | c[1] << 3 | c[2] << 6 | c[3] << 9 | 1 << 12;
        assert!(reads_as_identity(0x1688, 0b1111));
        assert!(reads_as_identity(map([0, 1, 2, 3]), 0b0001));
        // Red only: green and blue forced to zero and alpha to one read as the identity does.
        assert!(reads_as_identity(map([0, 4, 4, 5]), 0b0001));
        assert!(reads_as_identity(map([0, 2, 1, 3]), 0b0001));
        assert!(!reads_as_identity(map([0, 0, 0, 0]), 0b0001));
        assert!(!reads_as_identity(map([0, 4, 4, 5]), 0b1111));
        assert!(!reads_as_identity(map([2, 1, 0, 3]), 0b1111));
        assert!(
            !reads_as_identity(map([0, 1, 2, 4]), 0b0111)
                && reads_as_identity(map([0, 1, 2, 5]), 0b0111)
        );
        assert!(!reads_as_identity(map([0, 1, 2, 7]), 0b0111));
    }
}
