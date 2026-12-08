//! Objects a method hands out, through both glues. A getter of state that changes (a context's bound rasterizer state
//! or input layout) and a call that changes it (SwapDeviceContextState, which hands back the state it swapped out) ask
//! the implementation at every call: the serving glue keeps no earlier answer of theirs. Only the getters whose object
//! stays the same for the object's life (src/api.rs `Exception::Kept`: GetDevice, GetImmediateContext and
//! GetClassLinkage) are answered again from what the serving glue holds.
//!
//! An object the implementation answers is handed out as the object the caller holds for it, as COM's identity has it
//! (real Direct3D 11 answers RSGetState with the pointer RSSetState set): the serving glue serves an answer equal to an
//! object it already served as that object. The recorder answers the object a test names (`recorder::answer_next`) where
//! the system would answer the one that was set.

#![forbid(unsafe_code)]

use wcontainers_component_object_model::structures::{Guid, Hmodule};
use wcontainers_direct3d_11::enumerations::{CreateDeviceFlag, CullMode, FillMode};
use wcontainers_direct3d_11::names::{
    ID3D11_CLASS_INSTANCE_GET_CLASS_LINKAGE, ID3D11_DEVICE_CHILD_GET_DEVICE,
    ID3D11_DEVICE_CONTEXT_IA_GET_INPUT_LAYOUT, ID3D11_DEVICE_CONTEXT_RS_GET_STATE,
    ID3D11_DEVICE_CONTEXT1_SWAP_DEVICE_CONTEXT_STATE, ID3D11_DEVICE_GET_IMMEDIATE_CONTEXT,
    ID3D11_DEVICE1_GET_IMMEDIATE_CONTEXT1, ID3D11_DEVICE2_GET_IMMEDIATE_CONTEXT2,
    ID3D11_DEVICE3_GET_IMMEDIATE_CONTEXT3,
};
use wcontainers_direct3d_11::structures::RasterizerDesc;
use wcontainers_direct3d_11::{
    ClassInstance as _, ClassLinkage as _, Device as _, Device1 as _, Device2 as _, Device3 as _,
    DeviceChild as _, DeviceContext as _, DeviceContext1 as _, Direct3D11 as _,
};
use wcontainers_direct3d_11_direct::{SystemDevice, SystemDeviceContext, SystemDirect3D11, served};
use wcontainers_direct3d_11_recorder::{
    self as recorder, RecordedDeviceContextState, RecordedRasterizerState, Recorder,
};
use wcontainers_direct3d_common::enumerations::{DriverType, FeatureLevel};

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

/// D3D11_SDK_VERSION.
const SDK_VERSION: u32 = 7;
/// D3D_FEATURE_LEVEL_11_0.
const LEVEL_11_0: FeatureLevel = FeatureLevel(0xb000);
/// IID_ID3D11Device, {db6f6ddb-ac77-4e88-8253-819df9bbf140} (d3d11.h): the interface a context state emulates.
const IID_DEVICE: Guid = Guid {
    data1: 0xdb6f_6ddb,
    data2: 0xac77,
    data3: 0x4e88,
    data4: [0x82, 0x53, 0x81, 0x9d, 0xf9, 0xbb, 0xf1, 0x40],
};

fn device() -> (
    SystemDevice<SystemDirect3D11>,
    SystemDeviceContext<SystemDirect3D11>,
) {
    let (device, _, context) = served(Recorder)
        .create_device(
            None,
            DriverType(1),
            Hmodule(0),
            CreateDeviceFlag(0),
            &[LEVEL_11_0],
            SDK_VERSION,
        )
        .expect("a device");
    (device, context)
}

/// How many calls of `place` reached the implementation while `calls` ran.
fn reached(place: &str, calls: impl FnOnce()) -> usize {
    let before = recorder::calls(place).len();
    calls();
    recorder::calls(place).len() - before
}

#[test]
fn every_swap_of_the_context_state_reaches_the_implementation() {
    let _serial = serial();
    let (device, context) = device();
    let state = || {
        device
            .create_device_context_state(0, &[LEVEL_11_0], SDK_VERSION, &IID_DEVICE)
            .expect("a context state")
            .1
            .expect("a state made")
    };
    let (one, two) = (state(), state());
    let swaps = reached(ID3D11_DEVICE_CONTEXT1_SWAP_DEVICE_CONTEXT_STATE, || {
        // Each swap hands back the state it swapped out: every one is the implementation's answer to that swap.
        let answers = [
            context.swap_device_context_state(&one),
            context.swap_device_context_state(&two),
            context.swap_device_context_state(&one),
        ];
        assert_eq!(
            answers.iter().filter(|answer| answer.is_some()).count(),
            3,
            "every swap hands back a state"
        );
    });
    assert_eq!(swaps, 3, "three swaps, three calls of the implementation");
}

#[test]
fn every_get_of_the_rasterizer_state_reaches_the_implementation() {
    let _serial = serial();
    let (device, context) = device();
    let desc = |cull: i32| RasterizerDesc {
        fill_mode: FillMode(3),
        cull_mode: CullMode(cull),
        front_counter_clockwise: false,
        depth_bias: 0,
        depth_bias_clamp: 0.0,
        slope_scaled_depth_bias: 0.0,
        depth_clip_enable: true,
        scissor_enable: false,
        multisample_enable: false,
        antialiased_line_enable: false,
    };
    let one = device.create_rasterizer_state(&desc(1)).expect("state one");
    let two = device.create_rasterizer_state(&desc(3)).expect("state two");
    let gets = reached(ID3D11_DEVICE_CONTEXT_RS_GET_STATE, || {
        // The state bound changes between the gets: each must be asked of the implementation.
        context.rs_set_state(Some(&one));
        let first = context.rs_get_state();
        context.rs_set_state(Some(&two));
        let second = context.rs_get_state();
        context.rs_set_state(None);
        let third = context.rs_get_state();
        assert_eq!(
            [first.is_some(), second.is_some(), third.is_some()],
            [true; 3],
            "the implementation answered a state each time"
        );
    });
    assert_eq!(gets, 3, "three gets, three calls of the implementation");
}

#[test]
fn every_get_of_the_input_layout_reaches_the_implementation() {
    let _serial = serial();
    let (_device, context) = device();
    let gets = reached(ID3D11_DEVICE_CONTEXT_IA_GET_INPUT_LAYOUT, || {
        for _ in 0..3 {
            assert!(
                context.ia_get_input_layout().is_some(),
                "the implementation answered a layout"
            );
        }
    });
    assert_eq!(gets, 3, "three gets, three calls of the implementation");
}

/// The getters of an object that stays the same are answered from what the serving glue holds: the device that made a
/// state is the device it was made by, without asking the implementation.
#[test]
fn the_device_that_made_an_object_is_answered_without_asking_the_implementation() {
    let _serial = serial();
    let (device, _context) = device();
    let state = device
        .create_rasterizer_state(&RasterizerDesc {
            fill_mode: FillMode(3),
            cull_mode: CullMode(1),
            front_counter_clockwise: false,
            depth_bias: 0,
            depth_bias_clamp: 0.0,
            slope_scaled_depth_bias: 0.0,
            depth_clip_enable: true,
            scissor_enable: false,
            multisample_enable: false,
            antialiased_line_enable: false,
        })
        .expect("a state");
    let gets = reached(ID3D11_DEVICE_CHILD_GET_DEVICE, || {
        for _ in 0..3 {
            assert!(
                state.get_device() == Some(device.clone()),
                "the device that made the state"
            );
        }
    });
    assert_eq!(gets, 0, "GetDevice never asks the implementation");
}

/// A class instance's class linkage is the one that made it, answered without asking the implementation.
#[test]
fn the_class_linkage_that_made_an_instance_is_answered_without_asking_the_implementation() {
    let _serial = serial();
    let (device, _context) = device();
    let linkage = device.create_class_linkage().expect("a class linkage");
    let instance = linkage
        .create_class_instance(c"Light", 0, 0, 0, 0)
        .expect("a class instance");
    let gets = reached(ID3D11_CLASS_INSTANCE_GET_CLASS_LINKAGE, || {
        for _ in 0..3 {
            assert!(
                instance.get_class_linkage() == Some(linkage.clone()),
                "the class linkage that made the instance"
            );
        }
    });
    assert_eq!(gets, 0, "GetClassLinkage never asks the implementation");
}

/// Each version of GetImmediateContext answers the immediate context the device was made with, without asking the
/// implementation.
#[test]
fn every_get_immediate_context_answers_the_devices_context_without_asking_the_implementation() {
    let _serial = serial();
    let (device, context) = device();
    for (place, get) in [
        (
            ID3D11_DEVICE_GET_IMMEDIATE_CONTEXT,
            (|device: &SystemDevice<SystemDirect3D11>| device.get_immediate_context())
                as fn(
                    &SystemDevice<SystemDirect3D11>,
                ) -> Option<SystemDeviceContext<SystemDirect3D11>>,
        ),
        (ID3D11_DEVICE1_GET_IMMEDIATE_CONTEXT1, |device| {
            device.get_immediate_context1()
        }),
        (ID3D11_DEVICE2_GET_IMMEDIATE_CONTEXT2, |device| {
            device.get_immediate_context2()
        }),
        (ID3D11_DEVICE3_GET_IMMEDIATE_CONTEXT3, |device| {
            device.get_immediate_context3()
        }),
    ] {
        let gets = reached(place, || {
            for _ in 0..3 {
                assert!(
                    get(&device) == Some(context.clone()),
                    "{place}: the device's immediate context"
                );
            }
        });
        assert_eq!(gets, 0, "{place} never asks the implementation");
    }
}

/// A rasterizer state of cull mode `cull`.
fn rasterizer(cull: i32) -> RasterizerDesc {
    RasterizerDesc {
        fill_mode: FillMode(3),
        cull_mode: CullMode(cull),
        front_counter_clockwise: false,
        depth_bias: 0,
        depth_bias_clamp: 0.0,
        slope_scaled_depth_bias: 0.0,
        depth_clip_enable: true,
        scissor_enable: false,
        multisample_enable: false,
        antialiased_line_enable: false,
    }
}

/// RSGetState answers the very object RSSetState set, as real Direct3D 11 does: the implementation answers its own
/// object that was set, and the caller gets the pointer it set (its `==` compares pointers), not a new one. An answer
/// the glue never served before is a new object, the same one at each later answer of it.
#[test]
fn a_get_of_the_rasterizer_state_answers_the_object_set() {
    let _serial = serial();
    let alive = recorder::live();
    let (device, context) = device();
    let made = RecordedRasterizerState::<Recorder>::new();
    recorder::answer_next(made.identity());
    let one = device
        .create_rasterizer_state(&rasterizer(1))
        .expect("state one");
    let two = device
        .create_rasterizer_state(&rasterizer(3))
        .expect("state two");
    context.rs_set_state(Some(&one));
    recorder::answer_next(made.identity());
    assert!(
        context.rs_get_state() == Some(one.clone()),
        "RSGetState answers the state set"
    );
    recorder::answer_next(made.identity());
    assert!(context.rs_get_state() == Some(one.clone()), "and again");
    let unseen = RecordedRasterizerState::<Recorder>::new();
    recorder::answer_next(unseen.identity());
    let served = wcontainers_component_object_model_direct::alive();
    let first = context
        .rs_get_state()
        .expect("an answer never served before");
    assert_eq!(
        wcontainers_component_object_model_direct::alive(),
        served + 1,
        "is served as a new object"
    );
    recorder::answer_next(unseen.identity());
    assert!(
        context.rs_get_state() == Some(first.clone()),
        "the same object at its next answer"
    );
    assert_eq!(
        wcontainers_component_object_model_direct::alive(),
        served + 1,
        "served once"
    );
    drop((first, one, two, made, unseen, context, device));
    assert_eq!(
        recorder::live(),
        alive,
        "every object the recorder answered, named or new, died"
    );
}

/// SwapDeviceContextState hands back the state it swapped out as the object the caller holds for it.
#[test]
fn a_swap_hands_back_the_state_swapped_out() {
    let _serial = serial();
    let (device, context) = device();
    let made = RecordedDeviceContextState::<Recorder>::new();
    recorder::answer_next(made.identity());
    let (_, one) = device
        .create_device_context_state(0, &[LEVEL_11_0], SDK_VERSION, &IID_DEVICE)
        .expect("a context state");
    let one = one.expect("state one made");
    let (_, two) = device
        .create_device_context_state(0, &[LEVEL_11_0], SDK_VERSION, &IID_DEVICE)
        .expect("a context state");
    let two = two.expect("state two made");
    recorder::answer_next(made.identity());
    assert!(
        context.swap_device_context_state(&two) == Some(one),
        "the state swapped out is state one"
    );
}
