//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! The conformance suite of directx-graphics-infrastructure, run on this implementation through both glues (`served`), every answer and every
//! argument the implementation received compared with the same call made on the implementation directly.

#[test]
fn every_answer_and_argument_through_both_glues_is_the_implementations() {
    let design = wcontainers_directx_graphics_infrastructure_conformance::drives::Design {
        refused: &[
            wcontainers_direct3d_11::names::ID3D11_DEVICE_GET_IMMEDIATE_CONTEXT,
            wcontainers_direct3d_11::names::ID3D11_DEVICE1_GET_IMMEDIATE_CONTEXT1,
            wcontainers_direct3d_11::names::ID3D11_DEVICE2_GET_IMMEDIATE_CONTEXT2,
            wcontainers_direct3d_11::names::ID3D11_DEVICE3_GET_IMMEDIATE_CONTEXT3,
            wcontainers_direct3d_11::names::ID3D11_DEVICE_CHILD_GET_DEVICE,
            wcontainers_direct3d_11::names::ID3D11_CLASS_INSTANCE_GET_CLASS_LINKAGE,
        ],
        extra: &[
            (
                wcontainers_direct3d_11::names::D3D11_CREATE_DEVICE,
                "ID3D11Multithread::SetMultithreadProtected(b_mt_protect=true)",
            ),
            (
                wcontainers_direct3d_11::names::D3D11_CREATE_DEVICE_AND_SWAP_CHAIN,
                "ID3D11Multithread::SetMultithreadProtected(b_mt_protect=true)",
            ),
        ],
        others: &[
            (
                "each method failing",
                wcontainers_directx_graphics_infrastructure_recorder::answer_failures,
                wcontainers_directx_graphics_infrastructure_recorder::answer_failures,
                &[
                    wcontainers_direct3d_11::names::ID3D11_DEVICE_GET_IMMEDIATE_CONTEXT,
                    wcontainers_direct3d_11::names::ID3D11_DEVICE1_GET_IMMEDIATE_CONTEXT1,
                    wcontainers_direct3d_11::names::ID3D11_DEVICE2_GET_IMMEDIATE_CONTEXT2,
                    wcontainers_direct3d_11::names::ID3D11_DEVICE3_GET_IMMEDIATE_CONTEXT3,
                    wcontainers_direct3d_11::names::ID3D11_DEVICE_CHILD_GET_DEVICE,
                    wcontainers_direct3d_11::names::ID3D11_CLASS_INSTANCE_GET_CLASS_LINKAGE,
                    wcontainers_direct3d_11::names::ID3D11_DEVICE_CONTEXT_UNMAP,
                ],
            ),
            (
                "each method answering nothing",
                wcontainers_directx_graphics_infrastructure_recorder::answer_none,
                wcontainers_directx_graphics_infrastructure_recorder::answer_none,
                &[
                    wcontainers_direct3d_11::names::ID3D11_DEVICE_GET_IMMEDIATE_CONTEXT,
                    wcontainers_direct3d_11::names::ID3D11_DEVICE1_GET_IMMEDIATE_CONTEXT1,
                    wcontainers_direct3d_11::names::ID3D11_DEVICE2_GET_IMMEDIATE_CONTEXT2,
                    wcontainers_direct3d_11::names::ID3D11_DEVICE3_GET_IMMEDIATE_CONTEXT3,
                    wcontainers_direct3d_11::names::ID3D11_DEVICE_CHILD_GET_DEVICE,
                    wcontainers_direct3d_11::names::ID3D11_CLASS_INSTANCE_GET_CLASS_LINKAGE,
                ],
            ),
            (
                "each list of objects one short",
                wcontainers_directx_graphics_infrastructure_recorder::answer_one_short,
                wcontainers_directx_graphics_infrastructure_recorder::answer_last_none,
                &[
                    wcontainers_direct3d_11::names::ID3D11_DEVICE_GET_IMMEDIATE_CONTEXT,
                    wcontainers_direct3d_11::names::ID3D11_DEVICE1_GET_IMMEDIATE_CONTEXT1,
                    wcontainers_direct3d_11::names::ID3D11_DEVICE2_GET_IMMEDIATE_CONTEXT2,
                    wcontainers_direct3d_11::names::ID3D11_DEVICE3_GET_IMMEDIATE_CONTEXT3,
                    wcontainers_direct3d_11::names::ID3D11_DEVICE_CHILD_GET_DEVICE,
                    wcontainers_direct3d_11::names::ID3D11_CLASS_INSTANCE_GET_CLASS_LINKAGE,
                ],
            ),
        ],
    };
    assert_eq!(wcontainers_directx_graphics_infrastructure_conformance::drives::differences_through_both_glues(&wcontainers_directx_graphics_infrastructure_conformance::suite(), || wcontainers_directx_graphics_infrastructure_direct::served(wcontainers_directx_graphics_infrastructure_recorder::Recorder), &wcontainers_directx_graphics_infrastructure_conformance::suite(), || wcontainers_directx_graphics_infrastructure_recorder::Recorder, LOGS, &design), Vec::<String>::new());
}

/// The recorder's logs, which the drives read.
const LOGS: wcontainers_component_object_model_conformance::answers::Logs =
    wcontainers_component_object_model_conformance::answers::Logs {
        logged: wcontainers_directx_graphics_infrastructure_recorder::arguments_logged,
        since: wcontainers_directx_graphics_infrastructure_recorder::received_since,
        calls: wcontainers_directx_graphics_infrastructure_recorder::calls,
        lists: wcontainers_directx_graphics_infrastructure_recorder::answer_lists_of,
    };
