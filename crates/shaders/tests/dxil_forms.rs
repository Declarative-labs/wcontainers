//! What the DXIL route takes in places where WGSL has no form of its own, for programs built on
//! Linux (tests/linux/dxil.hlsl): a constant buffer's component picked at run time
//! (`cs_constant_component`) is read through the buffer's rows of 16 bytes, an infinite constant
//! (`ps_infinity`) is made at run time, and clip distances are written by a vertex program with no
//! link asked (`vs_clip_two`), and read by a pixel program only from linked values (`ps_clip_read`);
//! a stage's samplers take its 16 sampler slots and no more (`ps_sixteen_samplers`,
//! `ps_seventeen_samplers`).

use naga::{AddressSpace, Expression, Literal, TypeInner};
use std::path::Path;
use wcontainers_gpu::reflect::{LinkedValues, SLOT_KINDS, SlotKind, VariantFlags, VariantKey};
use wcontainers_shaders::{ConvertError, Converted, Source, convert};

fn converted(name: &str) -> Result<Converted, ConvertError> {
    converted_for(name, &VariantKey::default())
}

fn converted_for(name: &str, key: &VariantKey) -> Result<Converted, ConvertError> {
    let bytes = std::fs::read(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/linux")
            .join(format!("{name}.dxil")),
    )
    .expect(name);
    convert(Source::Dxil(&bytes), key, None)
}

/// Every uniform array of the module steps by a multiple of 16 bytes, as WGSL's uniform arrays
/// do: the view of scalars 4 bytes apart dxil-spirv reads the component through is gone.
#[test]
fn a_constant_buffers_component_picked_at_run_time_is_read_through_its_rows() {
    let c = converted("cs_constant_component").unwrap_or_else(|e| panic!("{e}"));
    let m = &c.modules[0].module;
    let mut uniforms = 0;
    for (_, v) in m.global_variables.iter() {
        if v.space != AddressSpace::Uniform {
            continue;
        }
        uniforms += 1;
        let mut ty = v.ty;
        if let TypeInner::Struct { ref members, .. } = m.types[ty].inner {
            ty = members[0].ty;
        }
        if let TypeInner::Array { stride, .. } = m.types[ty].inner {
            assert_eq!(stride % 16, 0, "{v:?}");
        }
    }
    assert_eq!(uniforms, 1, "one view of the constant buffer");
}

/// No literal of the module is infinite or NaN, which WGSL cannot write.
#[test]
fn an_infinite_constant_is_made_at_run_time() {
    let c = converted("ps_infinity").unwrap_or_else(|e| panic!("{e}"));
    let m = &c.modules[0].module;
    let non_finite =
        |e: &Expression| matches!(*e, Expression::Literal(Literal::F32(x)) if !x.is_finite());
    let functions = m
        .entry_points
        .iter()
        .map(|ep| &ep.function)
        .chain(m.functions.iter().map(|(_, f)| f));
    assert!(!m.global_expressions.iter().any(|(_, e)| non_finite(e)));
    for f in functions {
        assert!(
            !f.expressions.iter().any(|(_, e)| non_finite(e)),
            "{:?}",
            f.name
        );
    }
}

/// A vertex program writing two clip distances converts with no link asked.
#[test]
fn a_vertex_program_writes_clip_distances_with_no_link() {
    let c = converted("vs_clip_two").unwrap_or_else(|e| panic!("vs_clip_two: {e}"));
    assert_eq!(c.modules.len(), 1);
}

/// A pixel program reads clip distances only from the values the vertex stage links to it: it is
/// refused by name unless the variant both asks for that link and names at least one distance (one
/// sample a pixel, the count the linked route needs).
#[test]
fn a_pixel_program_reads_clip_distances_only_when_they_are_linked() {
    let key = |flags, clip_distances| VariantKey {
        flags,
        linked: LinkedValues {
            location: 0,
            clip_distances,
        },
        samples: 1,
        ..Default::default()
    };
    let refused = |k: &VariantKey| {
        matches!(
            converted_for("ps_clip_read", k),
            Err(ConvertError::Unsupported(
                wcontainers_shaders::refusal::CLIP_DISTANCE
            ))
        )
    };
    assert!(refused(&key(VariantFlags::empty(), 0)), "no link");
    assert!(
        refused(&key(VariantFlags::CLIP_DISTANCE, 0)),
        "a link of none"
    );
    assert!(refused(&key(VariantFlags::empty(), 2)), "two not linked");
    let linked = converted_for("ps_clip_read", &key(VariantFlags::CLIP_DISTANCE, 2));
    assert!(linked.is_ok(), "{:?}", linked.err());
}

/// A stage has 16 sampler slots (`SLOT_KINDS`), taken by the samplers its resource list declares in
/// register order: `ps_sixteen_samplers` binds its samplers s0 to s15 at bindings 16 to 31, the
/// sampler range; `ps_seventeen_samplers`, which also uses s16, is refused by name.
#[test]
fn a_stages_samplers_take_its_sixteen_slots_and_no_more() {
    use wcontainers_gpu::reflect::{SLOT_KINDS, SlotKind};
    let c = converted("ps_sixteen_samplers").unwrap_or_else(|e| panic!("{e}"));
    let mut samplers: Vec<(u32, u32)> = c
        .reflection
        .bindings
        .iter()
        .filter(|b| b.kind == SlotKind::Sampler)
        .map(|b| (b.register, b.binding))
        .collect();
    samplers.sort_unstable();
    let first = SLOT_KINDS[SlotKind::Sampler as usize].first_binding;
    let want: Vec<(u32, u32)> = (0..16).map(|s| (s, first + s)).collect();
    assert_eq!(samplers, want, "s0 to s15 and their bindings");
    assert_eq!(
        converted("ps_seventeen_samplers").map(|_| ()),
        Err(ConvertError::Unsupported(
            wcontainers_shaders::refusal::BINDINGS_BEYOND_LIMIT
        ))
    );
}

/// Constant buffers read as storage (`constants_as_storage`) take the storage bindings past the
/// highest the program uses, in slot order, each named as added: in `cs_constants_beside_views` the
/// buffers at b0 and b1 move to the two bindings after its storage buffer's (u0, the storage range's
/// first), and that storage buffer and its texture (t0, the texture range's first) keep their kinds
/// and bindings.
#[test]
fn a_constant_buffer_read_as_storage_takes_the_next_storage_binding() {
    use wcontainers_gpu::reflect::{AddedBinding, SLOT_KINDS, SlotKind};
    let key = VariantKey {
        constants_as_storage: 0b11,
        ..Default::default()
    };
    let c = converted_for("cs_constants_beside_views", &key).unwrap_or_else(|e| panic!("{e}"));
    let mut got: Vec<_> = c
        .reflection
        .bindings
        .iter()
        .filter(|b| b.set != wcontainers_gpu::reflect::HELPER_SET)
        .map(|b| (b.kind, b.binding, b.added))
        .collect();
    got.sort_unstable_by_key(|g| g.1);
    let storage = SLOT_KINDS[SlotKind::Storage as usize].first_binding;
    let texture = SLOT_KINDS[SlotKind::Texture as usize].first_binding;
    let want = vec![
        (SlotKind::Texture, texture, None),
        (SlotKind::Storage, storage, None),
        (
            SlotKind::Storage,
            storage + 1,
            Some(AddedBinding::ConstantsAsStorage(0)),
        ),
        (
            SlotKind::Storage,
            storage + 2,
            Some(AddedBinding::ConstantsAsStorage(1)),
        ),
    ];
    assert_eq!(got, want);
}

/// A constant buffer read as storage past a program's 64 storage buffers, as many as a stage's
/// storage slots, has no binding left and is refused by name; read as a constant buffer, the program
/// converts.
#[test]
fn a_constant_buffer_read_as_storage_past_the_storage_slots_is_refused() {
    converted("cs_constants_past_storage").unwrap_or_else(|e| panic!("{e}"));
    let key = VariantKey {
        constants_as_storage: 1,
        ..Default::default()
    };
    assert_eq!(
        converted_for("cs_constants_past_storage", &key).map(|_| ()),
        Err(ConvertError::Unsupported(
            wcontainers_shaders::refusal::BINDINGS_BEYOND_LIMIT
        ))
    );
}

/// Every register a range declares takes a slot, read or not, as Direct3D 12 numbers a program's resources: of
/// t1 to t3 and t9, the program reads t3, the third, and t9, the fourth.
#[test]
fn a_ranges_unread_registers_take_their_slots() {
    let c = converted("cs_partly_read_range").unwrap_or_else(|e| panic!("{e}"));
    let mut slots: Vec<(u32, u32)> = c
        .reflection
        .bindings
        .iter()
        .filter(|b| b.kind == SlotKind::Texture)
        .map(|b| {
            let first = SLOT_KINDS[SlotKind::Texture as usize].first_binding;
            (b.register, b.binding - first)
        })
        .collect();
    slots.sort_unstable();
    assert_eq!(slots, [(3, 2), (9, 3)]);
}
