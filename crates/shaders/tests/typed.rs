//! Typed buffers of a program another route brought into the common form
//! (`wcontainers_shaders::typed`): `cs_texels` written as such a module (`tests/own/typed_texels.wgsl`)
//! takes the views `convert` gives fxc's build, on both routes that are not native, and is refused by
//! the DXBC route's names. Drawn against real Direct3D 11 in `tests/compute_draw.rs`.

mod forms;

use forms::{TYPED_TEXELS, typed_texels};
use naga::{AddressSpace, ImageClass, TypeInner};
use std::path::Path;
use wcontainers_gpu::{
    format::Format, reflect::HelperValue, reflect::TexelBufferRoute, reflect::VariantKey,
};
use wcontainers_shaders::typed::{self, TypedBuffer};
use wcontainers_shaders::{ConvertError, Converted, Source, convert, refusal};

fn key(route: TexelBufferRoute) -> VariantKey {
    VariantKey {
        texel_buffers: route,
        texel_formats: vec![
            (0, Format::Rgba8Unorm),
            (1, Format::Rgba16Uint),
            (2, Format::Rg8Sint),
            (3, Format::Rg32Float),
        ],
        storage_formats: vec![(0, Format::Rgba16Float), (1, Format::R32Uint)],
        ..Default::default()
    }
}

/// The (set, binding) of every view in the helper constants, in order.
fn views(c: &Converted) -> Vec<(u32, u32)> {
    let mut v: Vec<_> = c
        .reflection
        .helpers
        .iter()
        .filter_map(|h| match h.value {
            HelperValue::TexelBufferView { set, binding } => Some((set, binding)),
            _ => None,
        })
        .collect();
    v.sort();
    v
}

fn refused(r: Result<Converted, ConvertError>) -> &'static str {
    match r {
        Err(ConvertError::Unsupported(name)) => name,
        other => panic!("{:?}", other.map(|_| ())),
    }
}

#[test]
fn typed_buffers_of_a_module_take_the_views_convert_gives() {
    let k = key(TexelBufferRoute::Storage);
    let made = typed_texels(&k, &TYPED_TEXELS).unwrap();
    let bytes =
        std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/own/cs_texels.dxbc"))
            .unwrap();
    let fxc = convert(Source::Dxbc(&bytes), &k, None).unwrap();
    assert_eq!(views(&made), views(&fxc));
    assert_eq!(views(&made).len(), TYPED_TEXELS.len());
    let m = &made.modules[0].module;
    for name in TYPED_TEXELS {
        let g = m
            .global_variables
            .iter()
            .find(|(_, g)| g.name.as_deref() == Some(name));
        let (_, g) = g.unwrap();
        assert!(matches!(g.space, AddressSpace::Storage { .. }), "{name}");
    }

    // On the texture route the texture slots' buffers are 2D textures of their views' kinds.
    let k = key(TexelBufferRoute::Texture);
    let read_only = &TYPED_TEXELS[..4];
    let made = typed_texels(&k, read_only).unwrap();
    assert_eq!(views(&made), views(&fxc)[..4]);
    let m = &made.modules[0].module;
    for (name, kind) in read_only.iter().zip([
        naga::ScalarKind::Float,
        naga::ScalarKind::Uint,
        naga::ScalarKind::Sint,
        naga::ScalarKind::Float,
    ]) {
        let (_, g) = m
            .global_variables
            .iter()
            .find(|(_, g)| g.name.as_deref() == Some(*name))
            .unwrap();
        assert_eq!(g.space, AddressSpace::Handle, "{name}");
        assert!(
            matches!(
                m.types[g.ty].inner,
                TypeInner::Image { class: ImageClass::Sampled { kind: k, multi: false }, .. }
                    if k == kind
            ),
            "{name}"
        );
    }
}

#[test]
fn typed_buffers_of_a_module_are_refused_by_name() {
    let plain = key(TexelBufferRoute::Storage);
    assert_eq!(
        refused(typed_texels(
            &VariantKey {
                texel_buffers: TexelBufferRoute::Native,
                ..plain.clone()
            },
            &TYPED_TEXELS
        )),
        refusal::TYPED_BUFFER
    );
    let mut k = plain.clone();
    k.texel_formats.remove(0);
    assert_eq!(
        refused(typed_texels(&k, &TYPED_TEXELS)),
        refusal::TYPED_BUFFER_FORMAT
    );
    for format in [Format::Rg16Uint, Format::R16Uint, Format::R8Uint] {
        let mut k = plain.clone();
        k.storage_formats[1].1 = format;
        assert_eq!(
            refused(typed_texels(&k, &TYPED_TEXELS)),
            refusal::TYPED_BUFFER_ATOMIC_FORMAT,
            "{format:?}"
        );
    }
    let mut k = plain.clone();
    k.texel_buffers = TexelBufferRoute::Texture;
    assert_eq!(
        refused(typed_texels(&k, &TYPED_TEXELS)),
        refusal::TYPED_BUFFER_STORAGE_AS_TEXTURE
    );

    // A stand-in whose arguments or result are not the function's, and a store into a view bound
    // read only, are malformed.
    let malformed = |kind, store: Option<&str>| {
        let (mut m, _) = forms::module("typed_texels");
        let mut reflection = forms::typed_texels_reflection();
        let buffer = TypedBuffer {
            global: forms::variable(&m, "floats"),
            kind,
            load: Some(forms::function(&m, "floats_load")),
            store: store.map(|s| forms::function(&m, s)),
            length: None,
            atomics: Vec::new(),
        };
        typed::buffers(&mut m, &mut reflection, &plain, &[buffer])
    };
    assert!(malformed(naga::ScalarKind::Float, None).is_ok());
    for (kind, store) in [
        (naga::ScalarKind::Uint, None),
        (naga::ScalarKind::Float, Some("written_store")),
    ] {
        assert!(
            matches!(malformed(kind, store), Err(ConvertError::Malformed(_))),
            "{kind:?} {store:?}"
        );
    }
    // A load stand-in whose result is the function's but whose index is signed.
    let (mut m, _) = forms::module("typed_texels");
    let mut reflection = forms::typed_texels_reflection();
    let mut signed = m.functions[forms::function(&m, "floats_load")].clone();
    signed.arguments[0].ty = m.types.insert(
        naga::Type {
            name: None,
            inner: TypeInner::Scalar(naga::Scalar::I32),
        },
        naga::Span::UNDEFINED,
    );
    signed.name = Some("floats_load_signed".into());
    let signed = m.functions.append(signed, naga::Span::UNDEFINED);
    let buffer = TypedBuffer {
        global: forms::variable(&m, "floats"),
        kind: naga::ScalarKind::Float,
        load: Some(signed),
        store: None,
        length: None,
        atomics: Vec::new(),
    };
    assert!(
        matches!(
            typed::buffers(&mut m, &mut reflection, &plain, &[buffer]),
            Err(ConvertError::Malformed(_))
        ),
        "a load taking a signed index"
    );

    // The module's one entry point is named `ENTRY_POINT` and is a vertex, fragment or compute
    // stage: another name is malformed, a task stage refused by name.
    let staged = |change: &dyn Fn(&mut naga::EntryPoint)| {
        let (mut m, _) = forms::module("typed_texels");
        change(&mut m.entry_points[0]);
        let mut reflection = forms::typed_texels_reflection();
        let buffer = TypedBuffer {
            global: forms::variable(&m, "floats"),
            kind: naga::ScalarKind::Float,
            load: Some(forms::function(&m, "floats_load")),
            store: None,
            length: None,
            atomics: Vec::new(),
        };
        typed::buffers(&mut m, &mut reflection, &plain, &[buffer])
    };
    assert!(matches!(
        staged(&|ep| ep.name = "other".into()),
        Err(ConvertError::Malformed(_))
    ));
    for stage in [naga::ShaderStage::Vertex, naga::ShaderStage::Fragment] {
        assert!(staged(&|ep| ep.stage = stage).is_ok(), "{stage:?}");
    }
    assert!(matches!(
        staged(&|ep| ep.stage = naga::ShaderStage::Task),
        Err(ConvertError::Unsupported(refusal::STAGE))
    ));
}

/// Whether the made module's global `name` is an array of atomic words.
fn atomic_words(c: &Converted, name: &str) -> bool {
    let m = &c.modules[0].module;
    let (_, g) = m
        .global_variables
        .iter()
        .find(|(_, g)| g.name.as_deref() == Some(name))
        .unwrap_or_else(|| panic!("{name}"));
    match m.types[g.ty].inner {
        TypeInner::Array { base, .. } => matches!(m.types[base].inner, TypeInner::Atomic(_)),
        ref other => panic!("{name}: {other:?}"),
    }
}

/// A view written without atomics is a buffer of atomic words only where its elements are narrower
/// than a word (as the DXBC route makes it): `written` as `r8unorm` (1 byte) is, as `rgba16float`
/// (8 bytes) or `r16float` read only (`floats`, 2 bytes, never written) is not.
#[test]
fn only_written_views_of_narrow_elements_take_atomic_words() {
    let mut k = key(TexelBufferRoute::Storage);
    let wide = typed_texels(&k, &["written"]).unwrap();
    assert!(!atomic_words(&wide, "written"), "rgba16float written");
    k.storage_formats[0].1 = Format::R8Unorm;
    let narrow = typed_texels(&k, &["written"]).unwrap();
    assert!(atomic_words(&narrow, "written"), "r8unorm written");
    k.texel_formats[0].1 = Format::R16Float;
    let read = typed_texels(&k, &["floats"]).unwrap();
    assert!(!atomic_words(&read, "floats"), "r16float read only");
}

/// The same rule on the DXBC route (`cs_texels`, compiled by fxc): its storage view u0, written by
/// plain stores, takes atomic words as `r8unorm` (1 byte) and not as `rgba16float` (8 bytes), and its
/// view t0, only read, takes none as `r16float` (2 bytes).
#[test]
fn only_written_views_of_narrow_elements_take_atomic_words_on_the_dxbc_route() {
    use wcontainers_gpu::reflect::SlotKind;
    let bytes =
        std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/own/cs_texels.dxbc"))
            .unwrap();
    let words_atomic = |k: &VariantKey, kind: SlotKind| {
        let c = convert(Source::Dxbc(&bytes), k, None).unwrap();
        let r = c
            .reflection
            .bindings
            .iter()
            .find(|b| b.kind == kind && b.register == 0)
            .unwrap_or_else(|| panic!("{kind:?} 0: {:?}", c.reflection.bindings));
        let m = &c.modules[0].module;
        let (_, g) = m
            .global_variables
            .iter()
            .find(|(_, g)| {
                g.binding
                    .as_ref()
                    .is_some_and(|b| (b.group, b.binding) == (r.set, r.binding))
            })
            .unwrap_or_else(|| panic!("{kind:?} 0's variable"));
        match m.types[g.ty].inner {
            TypeInner::Array { base, .. } => matches!(m.types[base].inner, TypeInner::Atomic(_)),
            ref other => panic!("{kind:?} 0: {other:?}"),
        }
    };
    let mut k = key(TexelBufferRoute::Storage);
    assert!(!words_atomic(&k, SlotKind::Storage), "rgba16float written");
    k.storage_formats[0].1 = Format::R8Unorm;
    assert!(words_atomic(&k, SlotKind::Storage), "r8unorm written");
    k.texel_formats[0].1 = Format::R16Float;
    assert!(!words_atomic(&k, SlotKind::Texture), "r16float read only");
}

/// A store is taken only into a view at a storage slot bound to be written: `floats`, at a texture
/// slot, given a store is malformed even where its variable allows writes.
#[test]
fn a_store_into_a_texture_slots_view_is_malformed_whatever_its_access() {
    let (mut m, _) = forms::module("typed_texels");
    let floats = forms::variable(&m, "floats");
    m.global_variables.get_mut(floats).space = AddressSpace::Storage {
        access: naga::StorageAccess::LOAD | naga::StorageAccess::STORE,
    };
    let mut reflection = forms::typed_texels_reflection();
    let buffer = TypedBuffer {
        global: floats,
        kind: naga::ScalarKind::Float,
        load: Some(forms::function(&m, "floats_load")),
        store: Some(forms::function(&m, "written_store")),
        length: None,
        atomics: Vec::new(),
    };
    let made = typed::buffers(
        &mut m,
        &mut reflection,
        &key(TexelBufferRoute::Storage),
        &[buffer],
    );
    assert!(matches!(made, Err(ConvertError::Malformed(_))), "{made:?}");
}

/// An exchange stand-in `fn(index: u32, value: f32) -> f32` named `name`, added to `m`.
fn float_exchange(m: &mut naga::Module, name: &str) -> naga::Handle<naga::Function> {
    let f32_ty = m.types.insert(
        naga::Type {
            name: None,
            inner: TypeInner::Scalar(naga::Scalar::F32),
        },
        naga::Span::UNDEFINED,
    );
    let mut f = m.functions[forms::function(m, "counts_add")].clone();
    f.arguments[1].ty = f32_ty;
    if let Some(result) = &mut f.result {
        result.ty = f32_ty;
    }
    f.name = Some(name.into());
    m.functions.append(f, naga::Span::UNDEFINED)
}

/// A float view written only by an atomic exchange takes atomic u32 words, the float bits exchanged
/// as words (as the DXBC route makes it): `written` viewed as `r32float`.
#[test]
fn a_float_views_atomics_take_atomic_u32_words() {
    let (mut m, _) = forms::module("typed_texels");
    let exchange = float_exchange(&mut m, "written_exchange");
    let written = forms::variable(&m, "written");
    let mut reflection = forms::typed_texels_reflection();
    let mut k = key(TexelBufferRoute::Storage);
    k.storage_formats[0].1 = Format::R32Float;
    let buffer = TypedBuffer {
        global: written,
        kind: naga::ScalarKind::Float,
        load: None,
        store: None,
        length: None,
        atomics: vec![(typed::TypedAtomic::Exchange, exchange)],
    };
    typed::buffers(&mut m, &mut reflection, &k, &[buffer]).unwrap();
    let words = match m.types[m.global_variables[written].ty].inner {
        TypeInner::Array { base, .. } => m.types[base].inner.clone(),
        ref other => panic!("{other:?}"),
    };
    assert_eq!(words, TypeInner::Atomic(naga::Scalar::U32));
}

/// An atomic writes, so a view bound read only given atomics alone is malformed: `floats` at a
/// texture slot, and `counts` at a storage slot whose variable allows only loads, both viewed as
/// `r32float`.
#[test]
fn an_atomic_alone_into_a_read_only_view_is_malformed() {
    for name in ["floats", "counts"] {
        let (mut m, _) = forms::module("typed_texels");
        let exchange = float_exchange(&mut m, &format!("{name}_exchange"));
        let global = forms::variable(&m, name);
        m.global_variables.get_mut(global).space = AddressSpace::Storage {
            access: naga::StorageAccess::LOAD,
        };
        let mut reflection = forms::typed_texels_reflection();
        let mut k = key(TexelBufferRoute::Storage);
        k.texel_formats[0].1 = Format::R32Float;
        k.storage_formats[1].1 = Format::R32Float;
        let buffer = TypedBuffer {
            global,
            kind: naga::ScalarKind::Float,
            load: None,
            store: None,
            length: None,
            atomics: vec![(typed::TypedAtomic::Exchange, exchange)],
        };
        let made = typed::buffers(&mut m, &mut reflection, &k, &[buffer]);
        assert!(
            matches!(made, Err(ConvertError::Malformed(_))),
            "{name}: {made:?}"
        );
    }
}
