//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! Fuzzing every method of Direct3D 12's calling glue through both glues over the hostile implementation, with random
//! arguments: values with edges, structures of random bytes, slices of one length per call, objects held or none, and
//! descriptors of any heap held (of each type the methods take, and the one the makers made) at random indices, which
//! each glue judges against its record of the heap, and GPU addresses of the buffer held or the resource the makers made at
//! random offsets, which each glue judges against its record of the buffer, and descriptions pointing at a few random elements
//! of their own, their objects held or none; some objects and heaps dropped and made again every 4096 calls.
//! FUZZ_SEED and FUZZ_CALLS choose the long run, which the gate runs under AddressSanitizer.

use std::collections::BTreeSet;

use wcontainers_component_object_model_conformance::arguments::{CALLED_BY_THE_GLUE, LEFT_OUT};
use wcontainers_direct3d_12::names::{
    ID3D12_COMMAND_QUEUE_EXECUTE_COMMAND_LISTS, ID3D12_DEVICE_CREATE_COMPUTE_PIPELINE_STATE,
    ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE, ID3D12_DEVICE_CREATE_RENDER_TARGET_VIEW,
    ID3D12_DEVICE_CREATE_SHADER_RESOURCE_VIEW,
    ID3D12_GRAPHICS_COMMAND_LIST_CLEAR_RENDER_TARGET_VIEW,
    ID3D12_GRAPHICS_COMMAND_LIST_COPY_TEXTURE_REGION,
    ID3D12_GRAPHICS_COMMAND_LIST_IA_SET_INDEX_BUFFER,
    ID3D12_GRAPHICS_COMMAND_LIST_IA_SET_VERTEX_BUFFERS,
    ID3D12_GRAPHICS_COMMAND_LIST_OM_SET_RENDER_TARGETS,
    ID3D12_GRAPHICS_COMMAND_LIST_RESOURCE_BARRIER,
    ID3D12_GRAPHICS_COMMAND_LIST_SET_COMPUTE_ROOT_CONSTANT_BUFFER_VIEW,
    ID3D12_GRAPHICS_COMMAND_LIST_SET_COMPUTE_ROOT_UNORDERED_ACCESS_VIEW,
    ID3D12_GRAPHICS_COMMAND_LIST_SET_DESCRIPTOR_HEAPS,
    ID3D12_GRAPHICS_COMMAND_LIST_SET_GRAPHICS_ROOT_CONSTANT_BUFFER_VIEW,
    ID3D12_GRAPHICS_COMMAND_LIST_SET_GRAPHICS_ROOT_DESCRIPTOR_TABLE,
    ID3D12_GRAPHICS_COMMAND_LIST_SO_SET_TARGETS,
};
use wcontainers_direct3d_12_hostile::{
    NEVER_CROSSING, OBJECT_PATHS, Objects, Rng, choices_listed, choices_reached, fuzz, fuzz_of,
    live, make_all, note_choices, object_paths_reached, objects_reached, objects_reached_at,
    reached,
};

/// The one test running: held by each test for its whole run (the generator opens every test with it, src/glue_write.rs
/// `serialized`), so that the tests run one at a time on any number of test threads: the lies planned, the objects alive
/// and the calls counted are the whole program's.
static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// Waits until no other test of this file runs, and holds that until the guard drops. A test that failed while holding it
/// leaves it to the next (the lock is taken back, not refused).
fn serial() -> std::sync::MutexGuard<'static, ()> {
    SERIAL
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// The methods that take descriptors (src/api.rs `DescriptorOf`), which the fuzz must reach with a descriptor both glues pass.
const TAKING_DESCRIPTORS: [&str; 5] = [
    ID3D12_DEVICE_CREATE_SHADER_RESOURCE_VIEW,
    ID3D12_DEVICE_CREATE_RENDER_TARGET_VIEW,
    ID3D12_GRAPHICS_COMMAND_LIST_CLEAR_RENDER_TARGET_VIEW,
    ID3D12_GRAPHICS_COMMAND_LIST_OM_SET_RENDER_TARGETS,
    ID3D12_GRAPHICS_COMMAND_LIST_SET_GRAPHICS_ROOT_DESCRIPTOR_TABLE,
];

/// The methods that take GPU addresses (src/api.rs `AddressOf`), which the fuzz must reach with addresses both glues pass.
const TAKING_ADDRESSES: [&str; 6] = [
    ID3D12_GRAPHICS_COMMAND_LIST_SET_GRAPHICS_ROOT_CONSTANT_BUFFER_VIEW,
    ID3D12_GRAPHICS_COMMAND_LIST_SET_COMPUTE_ROOT_CONSTANT_BUFFER_VIEW,
    ID3D12_GRAPHICS_COMMAND_LIST_SET_COMPUTE_ROOT_UNORDERED_ACCESS_VIEW,
    ID3D12_GRAPHICS_COMMAND_LIST_IA_SET_VERTEX_BUFFERS,
    ID3D12_GRAPHICS_COMMAND_LIST_IA_SET_INDEX_BUFFER,
    ID3D12_GRAPHICS_COMMAND_LIST_SO_SET_TARGETS,
];

/// The methods that take a description pointing at memory of its own or holding an object (src/glue.rs `Indirect`), which
/// the fuzz must reach with a description both glues pass.
const TAKING_DESCRIPTIONS: [&str; 3] = [
    ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
    ID3D12_DEVICE_CREATE_COMPUTE_PIPELINE_STATE,
    ID3D12_GRAPHICS_COMMAND_LIST_COPY_TEXTURE_REGION,
];

/// The methods that take a list of objects, or of descriptions holding objects (src/api.rs `Selected`), which the fuzz must
/// reach with objects in them both glues pass: the calling glue's path for each object, not only for an empty list or a
/// list whose every object is left out.
const TAKING_OBJECT_LISTS: [&str; 3] = [
    ID3D12_COMMAND_QUEUE_EXECUTE_COMMAND_LISTS,
    ID3D12_GRAPHICS_COMMAND_LIST_RESOURCE_BARRIER,
    ID3D12_GRAPHICS_COMMAND_LIST_SET_DESCRIPTOR_HEAPS,
];

fn number(name: &str, default: u64) -> u64 {
    std::env::var(name)
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(default)
}

/// Fuzzes `calls` calls from `seed`; every object of either side is given back at the end, and no call reaches an entry
/// the serving glue refuses by its form (the calling glue refuses each such call first).
fn run(seed: u64, calls: u64) {
    let hostile_before = live();
    let served_before = wcontainers_component_object_model_direct::alive();
    {
        let mut objects = Objects::new();
        let kinds = make_all(&mut objects);
        let fuzzed = fuzz(&mut objects, &mut Rng::new(seed), calls, &|_| {});
        println!(
            "FUZZ direct3d-12 seed {seed}: calls {calls}; kinds made {kinds}; called {}, skipped {}, panicked back {}; objects made again {} times",
            fuzzed.driven.called, fuzzed.driven.skipped, fuzzed.driven.panicked, fuzzed.remade
        );
        assert!(fuzzed.driven.called > 0, "no call was made");
        let passed: Vec<(&str, u64)> = TAKING_DESCRIPTORS
            .iter()
            .map(|place| (*place, reached(place)))
            .collect();
        println!(
            "FUZZ direct3d-12 seed {seed}: calls that took descriptors and reached the implementation {passed:?}"
        );
        assert!(
            passed.iter().all(|(_, count)| *count > 0),
            "a method taking descriptors was never reached: {passed:?}"
        );
        let passed: Vec<(&str, u64)> = TAKING_ADDRESSES
            .iter()
            .map(|place| (*place, reached(place)))
            .collect();
        println!(
            "FUZZ direct3d-12 seed {seed}: calls that took GPU addresses and reached the implementation {passed:?}"
        );
        assert!(
            passed.iter().all(|(_, count)| *count > 0),
            "a method taking GPU addresses was never reached: {passed:?}"
        );
        let passed: Vec<(&str, u64)> = TAKING_DESCRIPTIONS
            .iter()
            .map(|place| (*place, reached(place)))
            .collect();
        println!(
            "FUZZ direct3d-12 seed {seed}: calls that took descriptions pointing at memory and reached the implementation {passed:?}"
        );
        assert!(
            passed.iter().all(|(_, count)| *count > 0),
            "a method taking a description pointing at memory was never reached: {passed:?}"
        );
        let passed: Vec<(&str, u64)> = TAKING_OBJECT_LISTS
            .iter()
            .map(|place| (*place, objects_reached(place)))
            .collect();
        println!(
            "FUZZ direct3d-12 seed {seed}: objects (none left out) in lists of objects or of descriptions holding them that reached the implementation {passed:?}"
        );
        assert!(
            passed.iter().all(|(_, count)| *count > 0),
            "a method taking a list of objects never received an object in it: {passed:?}"
        );
        let held: Vec<(&str, &str, u64)> = OBJECT_PATHS
            .iter()
            .map(|(place, path)| (*place, *path, objects_reached_at(place, path)))
            .collect();
        println!(
            "FUZZ direct3d-12 seed {seed}: objects that reached the implementation in lists, by place and by the field or union member holding each {held:?}"
        );
        assert!(!held.is_empty(), "no list of objects was listed");
        assert!(
            held.iter().all(|(_, _, count)| *count > 0),
            "a field or union member of a list never held an object that reached the implementation: {held:?}"
        );
        let mut listed: Vec<(String, String)> = OBJECT_PATHS
            .iter()
            .map(|(place, path)| (place.to_string(), path.to_string()))
            .collect();
        listed.sort();
        assert_eq!(
            object_paths_reached(),
            listed,
            "the places and paths objects in lists reached are not those OBJECT_PATHS lists"
        );
        assert_eq!(
            wcontainers_direct3d_12_direct::refusals_reached(),
            0,
            "a call reached an entry the serving glue refuses by its form"
        );
    }
    assert_eq!(
        live(),
        hostile_before,
        "an object of the hostile implementation outlived the run"
    );
    assert_eq!(
        wcontainers_component_object_model_direct::alive(),
        served_before,
        "an object the serving glue served outlived the run"
    );
}

#[test]
fn a_short_fuzz_calls_methods_and_gives_every_object_back() {
    let _serial = serial();
    run(1, 20_000);
}

/// The calls between two looks at what the fuzz chose, and the most looks: a choice never made in all of them is not one
/// the fuzz makes.
const CHOICE_CALLS: u64 = 100_000;
const CHOICE_LOOKS: usize = 20;
/// The looks' worth of calls of the methods that refuse a choice (`NEVER_CROSSING`).
const REFUSED_LOOKS: u64 = 5;

/// Choices the headers' annotations and types allow, one of each form an argument takes: `CHOICES` lists each, so that a
/// form left out of the list is seen.
const ALLOWED: [(&str, &str, &str); 17] = [
    (
        ID3D12_DEVICE_CREATE_SHADER_RESOURCE_VIEW,
        "dest_descriptor.index",
        "other",
    ),
    (
        ID3D12_GRAPHICS_COMMAND_LIST_SET_GRAPHICS_ROOT_CONSTANT_BUFFER_VIEW,
        "buffer_location.offset",
        "other",
    ),
    (
        ID3D12_GRAPHICS_COMMAND_LIST_IA_SET_VERTEX_BUFFERS,
        "views[].buffer_location.offset",
        "0",
    ),
    (
        ID3D12_GRAPHICS_COMMAND_LIST_RESOURCE_BARRIER,
        "barriers[].anonymous",
        "Transition",
    ),
    (
        ID3D12_GRAPHICS_COMMAND_LIST_RESOURCE_BARRIER,
        "barriers[].anonymous",
        "Aliasing",
    ),
    (
        ID3D12_GRAPHICS_COMMAND_LIST_RESOURCE_BARRIER,
        "barriers[].anonymous",
        "Uav",
    ),
    (
        ID3D12_GRAPHICS_COMMAND_LIST_IA_SET_INDEX_BUFFER,
        "view",
        "none",
    ),
    (
        ID3D12_GRAPHICS_COMMAND_LIST_IA_SET_VERTEX_BUFFERS,
        "views.len()",
        "more",
    ),
    (
        ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
        "desc.vs.shader_bytecode.len()",
        "0",
    ),
    (
        ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
        "desc.stream_output.so_declaration[].semantic_name",
        "none",
    ),
    (
        ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
        "desc.rasterizer_state.depth_clip_enable",
        "false",
    ),
    (
        ID3D12_DEVICE_CREATE_COMPUTE_PIPELINE_STATE,
        "desc.root_signature",
        "given",
    ),
    (
        ID3D12_GRAPHICS_COMMAND_LIST_IA_SET_VERTEX_BUFFERS,
        "views[].buffer_location.resource",
        "unlike the last",
    ),
    (
        ID3D12_GRAPHICS_COMMAND_LIST_CLEAR_RENDER_TARGET_VIEW,
        "color_rgba[]",
        "unlike the first",
    ),
    (
        ID3D12_DEVICE_CREATE_RENDER_TARGET_VIEW,
        "desc.anonymous.texture_2d_array.plane_slice",
        "other",
    ),
    (
        ID3D12_DEVICE_CREATE_SHADER_RESOURCE_VIEW,
        "desc.anonymous.texture_2d_array.resource_min_lod_clamp",
        "other",
    ),
    (
        ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
        "desc.rasterizer_state.fill_mode",
        "other",
    ),
];

/// Every choice of every part of an argument that `CHOICES` lists reaches the implementation through both glues, and no
/// other: an optional value given and none, a list of no, one and more elements, a reference naming each kind, a
/// union holding each member, each text and each Boolean.
#[test]
fn a_fuzz_makes_every_choice_of_every_argument() {
    let _serial = serial();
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
    let mut rng = Rng::new(1);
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
        fuzz_of(&mut objects, &mut rng, CHOICE_CALLS, &|_| {}, &|place| {
            left.contains(place)
        });
        fuzz_of(&mut objects, &mut rng, CHOICE_CALLS, &|_| {}, &|place| {
            interfaces.contains(&interface(place))
        });
        choices_reached() == listed
    });
    let refused: BTreeSet<&str> = NEVER_CROSSING.iter().map(|(place, ..)| *place).collect();
    fuzz_of(
        &mut objects,
        &mut rng,
        CHOICE_CALLS * REFUSED_LOOKS,
        &|_| {},
        &|place| refused.contains(place),
    );
    println!(
        "FUZZ CHOICES: listed {}, reached {}, after {looks:?} times {CHOICE_CALLS} calls",
        listed.len(),
        choices_reached().len()
    );
    for choice in listed
        .iter()
        .filter(|choice| !choices_reached().contains(choice))
    {
        println!("NEVER CHOSEN: {choice:?}");
    }
    for choice in choices_reached()
        .iter()
        .filter(|choice| !listed.contains(choice))
    {
        println!("NOT LISTED: {choice:?}");
    }
    assert_eq!(
        choices_reached(),
        listed,
        "the choices that reached the implementation are not those CHOICES lists"
    );
    // Nor does a call of a method left out by name reach it.
    let left_out: Vec<&str> = LEFT_OUT
        .iter()
        .map(|(place, _)| *place)
        .filter(|place| *place != CALLED_BY_THE_GLUE)
        .collect();
    let calls = fuzz_of(&mut objects, &mut rng, CHOICE_CALLS, &|_| {}, &|place| {
        left_out.contains(&place)
    });
    assert!(calls.driven.called > 0, "no method left out was called");
    assert_eq!(
        left_out
            .into_iter()
            .filter(|place| reached(place) > 0)
            .collect::<Vec<&str>>(),
        Vec::<&str>::new(),
        "a method left out reached the implementation"
    );
}

#[test]
#[ignore = "a long run: FUZZ_SEED and FUZZ_CALLS"]
fn fuzz_every_method() {
    let _serial = serial();
    run(number("FUZZ_SEED", 1), number("FUZZ_CALLS", 100_000));
}
