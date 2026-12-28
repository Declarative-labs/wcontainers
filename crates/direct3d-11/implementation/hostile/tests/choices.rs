//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! A fuzz of Direct3D 11's hostile driver makes every random choice its methods' arguments have, through both glues.

use std::collections::BTreeSet;

use wcontainers_component_object_model_conformance::arguments::{CALLED_BY_THE_GLUE, LEFT_OUT};
use wcontainers_direct3d_11::enumerations::Usage;
use wcontainers_direct3d_11::names::{
    ID3D11_CLASS_LINKAGE_GET_CLASS_INSTANCE, ID3D11_DEVICE_CONTEXT_CLEAR_RENDER_TARGET_VIEW,
    ID3D11_DEVICE_CONTEXT_GET_DATA, ID3D11_DEVICE_CONTEXT_OM_SET_BLEND_STATE,
    ID3D11_DEVICE_CONTEXT_OM_SET_RENDER_TARGETS, ID3D11_DEVICE_CONTEXT_SET_PREDICATION,
    ID3D11_DEVICE_CONTEXT_UPDATE_SUBRESOURCE, ID3D11_DEVICE_CREATE_BLEND_STATE,
    ID3D11_DEVICE_CREATE_BUFFER, ID3D11_DEVICE_CREATE_INPUT_LAYOUT,
    ID3D11_DEVICE_CREATE_RASTERIZER_STATE, ID3D11_DEVICE_CREATE_SHADER_RESOURCE_VIEW,
    ID3D11_DEVICE_CREATE_TEXTURE_2D, ID3D11_DEVICE_SET_PRIVATE_DATA,
    ID3D11_DEVICE4_REGISTER_DEVICE_REMOVED_EVENT,
};
use wcontainers_direct3d_11::structures::{
    BufferDesc, Texture1DDesc, Texture2DDesc, Texture3DDesc,
};
use wcontainers_direct3d_11::{ClassLinkage as _, Device as _, DeviceContext as _};
use wcontainers_direct3d_11_hostile::{
    NEVER_CROSSING, Objects, Rng, choices_listed, choices_reached, fuzz_of, make_all, note_choices,
};
use wcontainers_directx_graphics_infrastructure::enumerations::Format;
use wcontainers_directx_graphics_infrastructure::structures::SampleDesc;

/// The calls between two looks at what the fuzz chose, and the most looks: a choice never made in all of them is not one
/// the fuzz makes.
///
/// The test is its process's only one, so its fuzz makes the same calls on every run.
const CHOICE_CALLS: u64 = 100_000;
const CHOICE_LOOKS: usize = 20;
/// The looks' worth of calls of the methods that refuse a choice (`NEVER_CROSSING`).
const REFUSED_LOOKS: u64 = 5;

/// Choices the headers' annotations and types allow, one of each form an argument takes: `CHOICES` lists each, so that a
/// form left out of the list is seen.
const ALLOWED: [(&str, &str, &str); 21] = [
    (
        ID3D11_DEVICE_CREATE_BUFFER,
        "initial_data.sys_mem.len()",
        "more",
    ),
    (ID3D11_DEVICE_CONTEXT_GET_DATA, "data", "none"),
    (
        ID3D11_DEVICE_CONTEXT_GET_DATA,
        "async_",
        "direct3d_11::Query",
    ),
    (
        ID3D11_DEVICE_CONTEXT_OM_SET_RENDER_TARGETS,
        "render_target_views.len()",
        "more",
    ),
    (
        ID3D11_DEVICE_CONTEXT_OM_SET_RENDER_TARGETS,
        "render_target_views[]",
        "none",
    ),
    (
        ID3D11_DEVICE_CONTEXT_OM_SET_RENDER_TARGETS,
        "depth_stencil_view",
        "given",
    ),
    (
        ID3D11_DEVICE_CREATE_INPUT_LAYOUT,
        "input_element_descs[].semantic_name",
        "text",
    ),
    (
        ID3D11_DEVICE_CREATE_RASTERIZER_STATE,
        "rasterizer_desc.scissor_enable",
        "false",
    ),
    (
        ID3D11_DEVICE_CREATE_TEXTURE_2D,
        "initial_data[].sys_mem.len()",
        "more",
    ),
    (
        ID3D11_DEVICE_CONTEXT_UPDATE_SUBRESOURCE,
        "dst_resource",
        "direct3d_11::Texture3D",
    ),
    (
        ID3D11_DEVICE_CREATE_BLEND_STATE,
        "blend_state_desc.render_target[]",
        "unlike the first",
    ),
    (
        ID3D11_DEVICE_CREATE_BLEND_STATE,
        "blend_state_desc.render_target[].src_blend",
        "other",
    ),
    (
        ID3D11_DEVICE_CREATE_RASTERIZER_STATE,
        "rasterizer_desc.fill_mode",
        "other",
    ),
    (
        ID3D11_DEVICE_CREATE_RASTERIZER_STATE,
        "rasterizer_desc.depth_bias_clamp",
        "other",
    ),
    (
        ID3D11_DEVICE_CREATE_SHADER_RESOURCE_VIEW,
        "desc.anonymous.texture_2d.mip_levels",
        "0",
    ),
    (
        ID3D11_DEVICE_CONTEXT_OM_SET_BLEND_STATE,
        "blend_factor[]",
        "unlike the first",
    ),
    (
        ID3D11_DEVICE_CONTEXT_CLEAR_RENDER_TARGET_VIEW,
        "color_rgba[]",
        "other",
    ),
    (ID3D11_DEVICE_CONTEXT_GET_DATA, "data.len()", "other"),
    (
        ID3D11_DEVICE_SET_PRIVATE_DATA,
        "guid.data4[]",
        "unlike the first",
    ),
    (
        ID3D11_CLASS_LINKAGE_GET_CLASS_INSTANCE,
        "class_instance_name",
        "empty",
    ),
    (
        ID3D11_DEVICE4_REGISTER_DEVICE_REMOVED_EVENT,
        "h_event",
        "other",
    ),
];

/// Gives a buffer and a texture of each dimension that the device made of a valid description, in place of any held: of two
/// slices or levels, or (`smallest`) of one byte. (A texture another method hands out has no description the glue knows.)
fn describe_resources(objects: &mut Objects, smallest: bool) {
    let (side, slices, levels, format) = if smallest {
        (1, 1, 1, Format(61))
    } else {
        (4, 2, 2, Format(28))
    };
    let sample_desc = SampleDesc {
        count: 1,
        quality: 0,
    };
    let made = objects.device().map(|device| {
        (
            device
                .create_buffer(
                    &BufferDesc {
                        byte_width: side,
                        usage: Usage(0),
                        bind_flags: 1,
                        cpu_access_flags: 0,
                        misc_flags: 0,
                        structure_byte_stride: 0,
                    },
                    None,
                )
                .ok(),
            device
                .create_texture_1d(
                    &Texture1DDesc {
                        width: side,
                        mip_levels: 1,
                        array_size: slices,
                        format,
                        usage: Usage(0),
                        bind_flags: 8,
                        cpu_access_flags: 0,
                        misc_flags: 0,
                    },
                    &[],
                )
                .ok(),
            device
                .create_texture_2d(
                    &Texture2DDesc {
                        width: side,
                        height: side,
                        mip_levels: 1,
                        array_size: slices,
                        format,
                        sample_desc,
                        usage: Usage(0),
                        bind_flags: 0x28,
                        cpu_access_flags: 0,
                        misc_flags: 0,
                    },
                    &[],
                )
                .ok(),
            device
                .create_texture_3d(
                    &Texture3DDesc {
                        width: side,
                        height: side,
                        depth: side,
                        mip_levels: levels,
                        format,
                        usage: Usage(0),
                        bind_flags: 8,
                        cpu_access_flags: 0,
                        misc_flags: 0,
                    },
                    &[],
                )
                .ok(),
        )
    });
    if let Some((Some(buffer), Some(one), Some(two), Some(three))) = made {
        objects.put_buffer(buffer);
        objects.put_texture_1d(one);
        objects.put_texture_2d(two);
        objects.put_texture_3d(three);
    }
}

/// Checks that each argument of known calls through both glues is noted as what it is, before any other call is noted.
fn known_arguments_are_noted_as_they_are(objects: &Objects) {
    let noted = |place: &str, part: &str| {
        choices_reached()
            .into_iter()
            .filter(|(at, of, _)| *at == place && *of == part)
            .map(|(.., choice)| choice)
            .collect::<Vec<&str>>()
    };
    let context = objects.device_context().expect("a context");
    let of_blend = |part: &str| noted(ID3D11_DEVICE_CONTEXT_OM_SET_BLEND_STATE, part);
    context.om_set_blend_state(None, None, 0);
    assert_eq!(
        [
            of_blend("blend_state"),
            of_blend("blend_factor"),
            of_blend("sample_mask")
        ],
        [["none"], ["none"], ["0"]]
    );
    context.om_set_blend_state(None, Some(&[0.0; 4]), 1);
    assert_eq!(
        [
            of_blend("blend_factor"),
            of_blend("blend_factor[]"),
            of_blend("sample_mask")
        ],
        [vec!["given", "none"], vec!["0"], vec!["0", "other"]]
    );
    context.om_set_blend_state(None, Some(&[0.0, 0.0, 0.0, 0.5]), 1);
    assert_eq!(
        of_blend("blend_factor[]"),
        ["0", "other", "unlike the first"]
    );
    context.set_predication(None, false);
    assert_eq!(
        noted(ID3D11_DEVICE_CONTEXT_SET_PREDICATION, "predicate_value"),
        ["false"]
    );
    // (Its answer is not asked: the name alone is noted.)
    let _ = objects
        .class_linkage()
        .expect("a class linkage")
        .get_class_instance(c"", 0);
    assert_eq!(
        noted(
            ID3D11_CLASS_LINKAGE_GET_CLASS_INSTANCE,
            "class_instance_name"
        ),
        ["empty"]
    );
    context.om_set_render_targets(&[], None);
    context.om_set_render_targets(&[None], None);
    assert_eq!(
        noted(
            ID3D11_DEVICE_CONTEXT_OM_SET_RENDER_TARGETS,
            "render_target_views.len()"
        ),
        ["0", "1"]
    );
    context.om_set_render_targets(&[None, None], None);
    assert_eq!(
        noted(
            ID3D11_DEVICE_CONTEXT_OM_SET_RENDER_TARGETS,
            "render_target_views.len()"
        ),
        ["0", "1", "more"]
    );
    assert_eq!(
        noted(
            ID3D11_DEVICE_CONTEXT_OM_SET_RENDER_TARGETS,
            "render_target_views[]"
        ),
        ["none"]
    );
}

/// Checks that a fuzz of the methods wanted calls those alone: too few calls for the objects to be made again.
fn a_fuzz_of_one_method_calls_no_other(objects: &mut Objects) {
    let before = choices_reached();
    fuzz_of(objects, &mut Rng::new(1), 1_000, &|_| {}, &|place| {
        place == ID3D11_DEVICE_CONTEXT_SET_PREDICATION
    });
    let added: Vec<_> = choices_reached()
        .into_iter()
        .filter(|choice| !before.contains(choice))
        .collect();
    let predication = |part, choice| (ID3D11_DEVICE_CONTEXT_SET_PREDICATION, part, choice);
    assert_eq!(
        added,
        [
            predication("predicate", "given"),
            predication("predicate_value", "true")
        ]
    );
}

/// Every choice of every part of an argument that the hostile crate's `CHOICES` list reaches the implementation through
/// both glues, and no other: an optional value given and none, a list of no, one and more elements, a reference naming
/// each kind, a union holding each member, each text and each Boolean.
#[test]
fn a_fuzz_makes_every_choice_of_every_argument() {
    let mut objects = Objects::new();
    make_all(&mut objects);
    let listed = choices_listed();
    for (place, part, choice) in ALLOWED {
        assert!(
            listed.contains(&(place, part, choice)),
            "{place}: {part} may be {choice}, which CHOICES leaves out"
        );
    }
    note_choices();
    known_arguments_are_noted_as_they_are(&objects);
    a_fuzz_of_one_method_calls_no_other(&mut objects);
    let mut rng = Rng::new(1);
    let smallest = std::cell::Cell::new(false);
    let reseed =
        |objects: &mut Objects| describe_resources(objects, smallest.replace(!smallest.get()));
    let looks = (1..=CHOICE_LOOKS).find(|_| {
        // The methods of a choice not made yet, then every method of their interfaces: one may need another called before it.
        let reached = choices_reached();
        let left: BTreeSet<&str> = listed
            .iter()
            .filter(|choice| !reached.contains(choice))
            .map(|(place, ..)| *place)
            .collect();
        let interface = |place: &str| place.split("::").next().unwrap_or(place).to_string();
        let interfaces: BTreeSet<String> = left.iter().map(|place| interface(place)).collect();
        fuzz_of(&mut objects, &mut rng, CHOICE_CALLS, &reseed, &|place| {
            left.contains(place)
        });
        fuzz_of(&mut objects, &mut rng, CHOICE_CALLS, &reseed, &|place| {
            interfaces.contains(&interface(place))
        });
        choices_reached() == listed
    });
    let refused: BTreeSet<&str> = NEVER_CROSSING.iter().map(|(place, ..)| *place).collect();
    fuzz_of(
        &mut objects,
        &mut rng,
        CHOICE_CALLS * REFUSED_LOOKS,
        &reseed,
        &|place| refused.contains(place),
    );
    let reached = choices_reached();
    println!(
        "FUZZ CHOICES: listed {}, reached {}, after {looks:?} times {CHOICE_CALLS} calls",
        listed.len(),
        reached.len()
    );
    for choice in listed.iter().filter(|choice| !reached.contains(choice)) {
        println!("NEVER CHOSEN: {choice:?}");
    }
    for choice in choices_reached()
        .iter()
        .filter(|choice| !listed.contains(choice))
    {
        println!("NOT LISTED: {choice:?}");
    }
    assert_eq!(
        reached, listed,
        "the choices that reached the implementation are not those CHOICES lists"
    );
    // Nor does a call of a method left out by name reach it.
    let left_out: Vec<&str> = LEFT_OUT
        .iter()
        .map(|(place, _)| *place)
        .filter(|place| *place != CALLED_BY_THE_GLUE)
        .collect();
    let calls = fuzz_of(&mut objects, &mut rng, CHOICE_CALLS, &reseed, &|place| {
        left_out.contains(&place)
    });
    assert!(calls.driven.called > 0, "no method left out was called");
    assert_eq!(
        left_out
            .into_iter()
            .filter(|place| wcontainers_direct3d_11_hostile::reached(place) > 0)
            .collect::<Vec<&str>>(),
        Vec::<&str>::new(),
        "a method left out reached the implementation"
    );
}
