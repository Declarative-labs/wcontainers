//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! Every kind's answers to QueryInterface (serve.rs `*_interfaces`) on the recorder's types: each interface a branch
//! of the kind lists, and IUnknown, answers a table; every other interface of the set, and one nobody declares, answers
//! none, so that an object never hands out a table of an interface it is not.

use wcontainers_component_object_model::structures::Guid;
use wcontainers_component_object_model_direct::{IID_IUNKNOWN, Table};
use wcontainers_direct3d_11 as direct3d_11;
use wcontainers_direct3d_12 as direct3d_12;
use wcontainers_direct3d_common as direct3d_common;
use wcontainers_directx_graphics_infrastructure as directx_graphics_infrastructure;

/// An interface id no interface declares.
const UNDECLARED: Guid = Guid {
    data1: 0x5afe_5afe,
    data2: 0x5afe,
    data3: 0x5afe,
    data4: [0xa5; 8],
};

/// Every interface of the set, which each kind is asked for.
const EVERY: &[Guid] = &[
    direct3d_11::constants::IID_ID3D11_ASYNCHRONOUS,
    direct3d_11::constants::IID_ID3D11_AUTHENTICATED_CHANNEL,
    direct3d_11::constants::IID_ID3D11_BLEND_STATE,
    direct3d_11::constants::IID_ID3D11_BLEND_STATE1,
    direct3d_11::constants::IID_ID3D11_BUFFER,
    direct3d_11::constants::IID_ID3D11_CLASS_INSTANCE,
    direct3d_11::constants::IID_ID3D11_CLASS_LINKAGE,
    direct3d_11::constants::IID_ID3D11_COMMAND_LIST,
    direct3d_11::constants::IID_ID3D11_COMPUTE_SHADER,
    direct3d_11::constants::IID_ID3D11_COUNTER,
    direct3d_11::constants::IID_ID3D11_CRYPTO_SESSION,
    direct3d_11::constants::IID_ID3D11_DEBUG,
    direct3d_11::constants::IID_ID3D11_DEPTH_STENCIL_STATE,
    direct3d_11::constants::IID_ID3D11_DEPTH_STENCIL_VIEW,
    direct3d_11::constants::IID_ID3D11_DEVICE,
    direct3d_11::constants::IID_ID3D11_DEVICE1,
    direct3d_11::constants::IID_ID3D11_DEVICE2,
    direct3d_11::constants::IID_ID3D11_DEVICE3,
    direct3d_11::constants::IID_ID3D11_DEVICE4,
    direct3d_11::constants::IID_ID3D11_DEVICE5,
    direct3d_11::constants::IID_ID3D11_DEVICE_CHILD,
    direct3d_11::constants::IID_ID3D11_DEVICE_CONTEXT,
    direct3d_11::constants::IID_ID3D11_DEVICE_CONTEXT1,
    direct3d_11::constants::IID_ID3D11_DEVICE_CONTEXT2,
    direct3d_11::constants::IID_ID3D11_DEVICE_CONTEXT3,
    direct3d_11::constants::IID_ID3D11_DEVICE_CONTEXT4,
    direct3d_11::constants::IID_ID3D11_DOMAIN_SHADER,
    direct3d_11::constants::IID_ID3D11_FENCE,
    direct3d_11::constants::IID_ID3D11_GEOMETRY_SHADER,
    direct3d_11::constants::IID_ID3D11_HULL_SHADER,
    direct3d_11::constants::IID_ID3D11_INFO_QUEUE,
    direct3d_11::constants::IID_ID3D11_INPUT_LAYOUT,
    direct3d_11::constants::IID_ID3D11_MULTITHREAD,
    direct3d_11::constants::IID_ID3D11_PIXEL_SHADER,
    direct3d_11::constants::IID_ID3D11_PREDICATE,
    direct3d_11::constants::IID_ID3D11_QUERY,
    direct3d_11::constants::IID_ID3D11_QUERY1,
    direct3d_11::constants::IID_ID3D11_RASTERIZER_STATE,
    direct3d_11::constants::IID_ID3D11_RASTERIZER_STATE1,
    direct3d_11::constants::IID_ID3D11_RASTERIZER_STATE2,
    direct3d_11::constants::IID_ID3D11_REF_DEFAULT_TRACKING_OPTIONS,
    direct3d_11::constants::IID_ID3D11_REF_TRACKING_OPTIONS,
    direct3d_11::constants::IID_ID3D11_RENDER_TARGET_VIEW,
    direct3d_11::constants::IID_ID3D11_RENDER_TARGET_VIEW1,
    direct3d_11::constants::IID_ID3D11_RESOURCE,
    direct3d_11::constants::IID_ID3D11_SAMPLER_STATE,
    direct3d_11::constants::IID_ID3D11_SHADER_RESOURCE_VIEW,
    direct3d_11::constants::IID_ID3D11_SHADER_RESOURCE_VIEW1,
    direct3d_11::constants::IID_ID3D11_SHADER_TRACE,
    direct3d_11::constants::IID_ID3D11_SHADER_TRACE_FACTORY,
    direct3d_11::constants::IID_ID3D11_SWITCH_TO_REF,
    direct3d_11::constants::IID_ID3D11_TEXTURE_1D,
    direct3d_11::constants::IID_ID3D11_TEXTURE_2D,
    direct3d_11::constants::IID_ID3D11_TEXTURE_2D1,
    direct3d_11::constants::IID_ID3D11_TEXTURE_3D,
    direct3d_11::constants::IID_ID3D11_TEXTURE_3D1,
    direct3d_11::constants::IID_ID3D11_TRACING_DEVICE,
    direct3d_11::constants::IID_ID3D11_UNORDERED_ACCESS_VIEW,
    direct3d_11::constants::IID_ID3D11_UNORDERED_ACCESS_VIEW1,
    direct3d_11::constants::IID_ID3D11_VERTEX_SHADER,
    direct3d_11::constants::IID_ID3D11_VIDEO_CONTEXT,
    direct3d_11::constants::IID_ID3D11_VIDEO_CONTEXT1,
    direct3d_11::constants::IID_ID3D11_VIDEO_CONTEXT2,
    direct3d_11::constants::IID_ID3D11_VIDEO_CONTEXT3,
    direct3d_11::constants::IID_ID3D11_VIDEO_DECODER,
    direct3d_11::constants::IID_ID3D11_VIDEO_DECODER_OUTPUT_VIEW,
    direct3d_11::constants::IID_ID3D11_VIDEO_DEVICE,
    direct3d_11::constants::IID_ID3D11_VIDEO_DEVICE1,
    direct3d_11::constants::IID_ID3D11_VIDEO_DEVICE2,
    direct3d_11::constants::IID_ID3D11_VIDEO_PROCESSOR,
    direct3d_11::constants::IID_ID3D11_VIDEO_PROCESSOR_ENUMERATOR,
    direct3d_11::constants::IID_ID3D11_VIDEO_PROCESSOR_ENUMERATOR1,
    direct3d_11::constants::IID_ID3D11_VIDEO_PROCESSOR_INPUT_VIEW,
    direct3d_11::constants::IID_ID3D11_VIDEO_PROCESSOR_OUTPUT_VIEW,
    direct3d_11::constants::IID_ID3D11_VIEW,
    direct3d_11::constants::IID_ID3D_DEVICE_CONTEXT_STATE,
    direct3d_11::constants::IID_ID3D_USER_DEFINED_ANNOTATION,
    direct3d_12::constants::IID_ID3D12_COMMAND_ALLOCATOR,
    direct3d_12::constants::IID_ID3D12_COMMAND_LIST,
    direct3d_12::constants::IID_ID3D12_COMMAND_QUEUE,
    direct3d_12::constants::IID_ID3D12_DESCRIPTOR_HEAP,
    direct3d_12::constants::IID_ID3D12_DEVICE,
    direct3d_12::constants::IID_ID3D12_DEVICE_CHILD,
    direct3d_12::constants::IID_ID3D12_FENCE,
    direct3d_12::constants::IID_ID3D12_GRAPHICS_COMMAND_LIST,
    direct3d_12::constants::IID_ID3D12_OBJECT,
    direct3d_12::constants::IID_ID3D12_PAGEABLE,
    direct3d_12::constants::IID_ID3D12_PIPELINE_STATE,
    direct3d_12::constants::IID_ID3D12_QUERY_HEAP,
    direct3d_12::constants::IID_ID3D12_RESOURCE,
    direct3d_12::constants::IID_ID3D12_ROOT_SIGNATURE,
    direct3d_common::constants::IID_ID3D_BLOB,
    direct3d_common::constants::IID_ID3D_DESTRUCTION_NOTIFIER,
    directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER,
    directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER1,
    directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER2,
    directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER3,
    directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER4,
    directx_graphics_infrastructure::constants::IID_IDXGI_DEBUG,
    directx_graphics_infrastructure::constants::IID_IDXGI_DEBUG1,
    directx_graphics_infrastructure::constants::IID_IDXGI_DECODE_SWAP_CHAIN,
    directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE,
    directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE1,
    directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE2,
    directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE3,
    directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE4,
    directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE_SUB_OBJECT,
    directx_graphics_infrastructure::constants::IID_IDXGI_DISPLAY_CONTROL,
    directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY,
    directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY1,
    directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY2,
    directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY3,
    directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY4,
    directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY5,
    directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY6,
    directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY7,
    directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY_MEDIA,
    directx_graphics_infrastructure::constants::IID_IDXGI_INFO_QUEUE,
    directx_graphics_infrastructure::constants::IID_IDXGI_KEYED_MUTEX,
    directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
    directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT,
    directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT1,
    directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT2,
    directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT3,
    directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT4,
    directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT5,
    directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT6,
    directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT_DUPLICATION,
    directx_graphics_infrastructure::constants::IID_IDXGI_RESOURCE,
    directx_graphics_infrastructure::constants::IID_IDXGI_RESOURCE1,
    directx_graphics_infrastructure::constants::IID_IDXGI_SURFACE,
    directx_graphics_infrastructure::constants::IID_IDXGI_SURFACE1,
    directx_graphics_infrastructure::constants::IID_IDXGI_SURFACE2,
    directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN,
    directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN1,
    directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN2,
    directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN3,
    directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN4,
    directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN_MEDIA,
    directx_graphics_infrastructure::constants::IID_IDX_GRAPHICS_ANALYSIS,
];

/// Asks `answers` for IUnknown, each interface `listed`, every other interface of the set and one nobody declares.
fn answers_as_listed(kind: &str, answers: fn(&Guid) -> Option<Table>, listed: &[Guid]) {
    assert!(
        answers(&IID_IUNKNOWN).is_some(),
        "{kind}: IUnknown answers none"
    );
    for interface in listed {
        assert!(
            answers(interface).is_some(),
            "{kind}: {interface:?}, which it lists, answers none"
        );
    }
    for interface in EVERY.iter().chain([&UNDECLARED]) {
        if !listed.contains(interface) {
            assert!(
                answers(interface).is_none(),
                "{kind}: {interface:?}, which it does not list, answers"
            );
        }
    }
}

#[test]
fn every_kind_answers_the_interfaces_it_lists_and_no_other() {
    answers_as_listed("AuthenticatedChannel", wcontainers_direct3d_11_direct::authenticated_channel_interfaces::<<wcontainers_direct3d_11_recorder::Recorder as direct3d_11::Direct3D11>::AuthenticatedChannel>, &[direct3d_11::constants::IID_ID3D11_AUTHENTICATED_CHANNEL, direct3d_11::constants::IID_ID3D11_DEVICE_CHILD, direct3d_common::constants::IID_ID3D_DESTRUCTION_NOTIFIER]);
    answers_as_listed(
        "BlendState",
        wcontainers_direct3d_11_direct::blend_state_interfaces::<
            <wcontainers_direct3d_11_recorder::Recorder as direct3d_11::Direct3D11>::BlendState,
        >,
        &[
            direct3d_11::constants::IID_ID3D11_BLEND_STATE,
            direct3d_11::constants::IID_ID3D11_BLEND_STATE1,
            direct3d_11::constants::IID_ID3D11_DEVICE_CHILD,
            direct3d_common::constants::IID_ID3D_DESTRUCTION_NOTIFIER,
        ],
    );
    answers_as_listed(
        "Buffer",
        wcontainers_direct3d_11_direct::buffer_interfaces::<
            <wcontainers_direct3d_11_recorder::Recorder as direct3d_11::Direct3D11>::Buffer,
        >,
        &[
            direct3d_11::constants::IID_ID3D11_BUFFER,
            direct3d_11::constants::IID_ID3D11_DEVICE_CHILD,
            direct3d_11::constants::IID_ID3D11_RESOURCE,
            direct3d_common::constants::IID_ID3D_DESTRUCTION_NOTIFIER,
            directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE_SUB_OBJECT,
            directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
            directx_graphics_infrastructure::constants::IID_IDXGI_RESOURCE,
            directx_graphics_infrastructure::constants::IID_IDXGI_RESOURCE1,
        ],
    );
    answers_as_listed(
        "ClassInstance",
        wcontainers_direct3d_11_direct::class_instance_interfaces::<
            <wcontainers_direct3d_11_recorder::Recorder as direct3d_11::Direct3D11>::ClassInstance,
        >,
        &[
            direct3d_11::constants::IID_ID3D11_CLASS_INSTANCE,
            direct3d_11::constants::IID_ID3D11_DEVICE_CHILD,
            direct3d_common::constants::IID_ID3D_DESTRUCTION_NOTIFIER,
        ],
    );
    answers_as_listed(
        "ClassLinkage",
        wcontainers_direct3d_11_direct::class_linkage_interfaces::<
            <wcontainers_direct3d_11_recorder::Recorder as direct3d_11::Direct3D11>::ClassLinkage,
        >,
        &[
            direct3d_11::constants::IID_ID3D11_CLASS_LINKAGE,
            direct3d_11::constants::IID_ID3D11_DEVICE_CHILD,
            direct3d_common::constants::IID_ID3D_DESTRUCTION_NOTIFIER,
        ],
    );
    answers_as_listed(
        "CommandList",
        wcontainers_direct3d_11_direct::command_list_interfaces::<
            <wcontainers_direct3d_11_recorder::Recorder as direct3d_11::Direct3D11>::CommandList,
        >,
        &[
            direct3d_11::constants::IID_ID3D11_COMMAND_LIST,
            direct3d_11::constants::IID_ID3D11_DEVICE_CHILD,
            direct3d_common::constants::IID_ID3D_DESTRUCTION_NOTIFIER,
        ],
    );
    answers_as_listed(
        "ComputeShader",
        wcontainers_direct3d_11_direct::compute_shader_interfaces::<
            <wcontainers_direct3d_11_recorder::Recorder as direct3d_11::Direct3D11>::ComputeShader,
        >,
        &[
            direct3d_11::constants::IID_ID3D11_COMPUTE_SHADER,
            direct3d_11::constants::IID_ID3D11_DEVICE_CHILD,
            direct3d_common::constants::IID_ID3D_DESTRUCTION_NOTIFIER,
        ],
    );
    answers_as_listed(
        "Counter",
        wcontainers_direct3d_11_direct::counter_interfaces::<
            <wcontainers_direct3d_11_recorder::Recorder as direct3d_11::Direct3D11>::Counter,
        >,
        &[
            direct3d_11::constants::IID_ID3D11_ASYNCHRONOUS,
            direct3d_11::constants::IID_ID3D11_COUNTER,
            direct3d_11::constants::IID_ID3D11_DEVICE_CHILD,
            direct3d_common::constants::IID_ID3D_DESTRUCTION_NOTIFIER,
        ],
    );
    answers_as_listed(
        "CryptoSession",
        wcontainers_direct3d_11_direct::crypto_session_interfaces::<
            <wcontainers_direct3d_11_recorder::Recorder as direct3d_11::Direct3D11>::CryptoSession,
        >,
        &[
            direct3d_11::constants::IID_ID3D11_CRYPTO_SESSION,
            direct3d_11::constants::IID_ID3D11_DEVICE_CHILD,
            direct3d_common::constants::IID_ID3D_DESTRUCTION_NOTIFIER,
        ],
    );
    answers_as_listed(
        "Debug",
        wcontainers_direct3d_11_direct::debug_interfaces::<
            <wcontainers_direct3d_11_recorder::Recorder as direct3d_11::Direct3D11>::Debug,
        >,
        &[
            direct3d_11::constants::IID_ID3D11_DEBUG,
            direct3d_common::constants::IID_ID3D_DESTRUCTION_NOTIFIER,
        ],
    );
    answers_as_listed("DepthStencilState", wcontainers_direct3d_11_direct::depth_stencil_state_interfaces::<<wcontainers_direct3d_11_recorder::Recorder as direct3d_11::Direct3D11>::DepthStencilState>, &[direct3d_11::constants::IID_ID3D11_DEPTH_STENCIL_STATE, direct3d_11::constants::IID_ID3D11_DEVICE_CHILD, direct3d_common::constants::IID_ID3D_DESTRUCTION_NOTIFIER]);
    answers_as_listed("DepthStencilView", wcontainers_direct3d_11_direct::depth_stencil_view_interfaces::<<wcontainers_direct3d_11_recorder::Recorder as direct3d_11::Direct3D11>::DepthStencilView>, &[direct3d_11::constants::IID_ID3D11_DEPTH_STENCIL_VIEW, direct3d_11::constants::IID_ID3D11_DEVICE_CHILD, direct3d_11::constants::IID_ID3D11_VIEW, direct3d_common::constants::IID_ID3D_DESTRUCTION_NOTIFIER]);
    answers_as_listed(
        "Device",
        wcontainers_direct3d_11_direct::device_interfaces::<
            <wcontainers_direct3d_11_recorder::Recorder as direct3d_11::Direct3D11>::Device,
        >,
        &[
            direct3d_11::constants::IID_ID3D11_DEVICE,
            direct3d_11::constants::IID_ID3D11_DEVICE1,
            direct3d_11::constants::IID_ID3D11_DEVICE2,
            direct3d_11::constants::IID_ID3D11_DEVICE3,
            direct3d_11::constants::IID_ID3D11_DEVICE4,
            direct3d_11::constants::IID_ID3D11_DEVICE5,
            direct3d_11::constants::IID_ID3D11_MULTITHREAD,
            direct3d_common::constants::IID_ID3D_DESTRUCTION_NOTIFIER,
            directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE,
            directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE1,
            directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE2,
            directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE3,
            directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE4,
            directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
        ],
    );
    answers_as_listed(
        "DeviceContext",
        wcontainers_direct3d_11_direct::device_context_interfaces::<
            <wcontainers_direct3d_11_recorder::Recorder as direct3d_11::Direct3D11>::DeviceContext,
        >,
        &[
            direct3d_11::constants::IID_ID3D11_DEVICE_CHILD,
            direct3d_11::constants::IID_ID3D11_DEVICE_CONTEXT,
            direct3d_11::constants::IID_ID3D11_DEVICE_CONTEXT1,
            direct3d_11::constants::IID_ID3D11_DEVICE_CONTEXT2,
            direct3d_11::constants::IID_ID3D11_DEVICE_CONTEXT3,
            direct3d_11::constants::IID_ID3D11_DEVICE_CONTEXT4,
            direct3d_11::constants::IID_ID3D11_MULTITHREAD,
            direct3d_11::constants::IID_ID3D_USER_DEFINED_ANNOTATION,
            direct3d_common::constants::IID_ID3D_DESTRUCTION_NOTIFIER,
        ],
    );
    answers_as_listed(
        "DomainShader",
        wcontainers_direct3d_11_direct::domain_shader_interfaces::<
            <wcontainers_direct3d_11_recorder::Recorder as direct3d_11::Direct3D11>::DomainShader,
        >,
        &[
            direct3d_11::constants::IID_ID3D11_DEVICE_CHILD,
            direct3d_11::constants::IID_ID3D11_DOMAIN_SHADER,
            direct3d_common::constants::IID_ID3D_DESTRUCTION_NOTIFIER,
        ],
    );
    answers_as_listed(
        "Fence",
        wcontainers_direct3d_11_direct::fence_interfaces::<
            <wcontainers_direct3d_11_recorder::Recorder as direct3d_11::Direct3D11>::Fence,
        >,
        &[
            direct3d_11::constants::IID_ID3D11_DEVICE_CHILD,
            direct3d_11::constants::IID_ID3D11_FENCE,
            direct3d_common::constants::IID_ID3D_DESTRUCTION_NOTIFIER,
        ],
    );
    answers_as_listed(
        "GeometryShader",
        wcontainers_direct3d_11_direct::geometry_shader_interfaces::<
            <wcontainers_direct3d_11_recorder::Recorder as direct3d_11::Direct3D11>::GeometryShader,
        >,
        &[
            direct3d_11::constants::IID_ID3D11_DEVICE_CHILD,
            direct3d_11::constants::IID_ID3D11_GEOMETRY_SHADER,
            direct3d_common::constants::IID_ID3D_DESTRUCTION_NOTIFIER,
        ],
    );
    answers_as_listed(
        "HullShader",
        wcontainers_direct3d_11_direct::hull_shader_interfaces::<
            <wcontainers_direct3d_11_recorder::Recorder as direct3d_11::Direct3D11>::HullShader,
        >,
        &[
            direct3d_11::constants::IID_ID3D11_DEVICE_CHILD,
            direct3d_11::constants::IID_ID3D11_HULL_SHADER,
            direct3d_common::constants::IID_ID3D_DESTRUCTION_NOTIFIER,
        ],
    );
    answers_as_listed(
        "InfoQueue",
        wcontainers_direct3d_11_direct::info_queue_interfaces::<
            <wcontainers_direct3d_11_recorder::Recorder as direct3d_11::Direct3D11>::InfoQueue,
        >,
        &[
            direct3d_11::constants::IID_ID3D11_INFO_QUEUE,
            direct3d_common::constants::IID_ID3D_DESTRUCTION_NOTIFIER,
        ],
    );
    answers_as_listed(
        "InputLayout",
        wcontainers_direct3d_11_direct::input_layout_interfaces::<
            <wcontainers_direct3d_11_recorder::Recorder as direct3d_11::Direct3D11>::InputLayout,
        >,
        &[
            direct3d_11::constants::IID_ID3D11_DEVICE_CHILD,
            direct3d_11::constants::IID_ID3D11_INPUT_LAYOUT,
            direct3d_common::constants::IID_ID3D_DESTRUCTION_NOTIFIER,
        ],
    );
    answers_as_listed(
        "Multithread",
        wcontainers_direct3d_11_direct::multithread_interfaces::<
            <wcontainers_direct3d_11_recorder::Recorder as direct3d_11::Direct3D11>::Multithread,
        >,
        &[
            direct3d_11::constants::IID_ID3D11_MULTITHREAD,
            direct3d_common::constants::IID_ID3D_DESTRUCTION_NOTIFIER,
        ],
    );
    answers_as_listed(
        "PixelShader",
        wcontainers_direct3d_11_direct::pixel_shader_interfaces::<
            <wcontainers_direct3d_11_recorder::Recorder as direct3d_11::Direct3D11>::PixelShader,
        >,
        &[
            direct3d_11::constants::IID_ID3D11_DEVICE_CHILD,
            direct3d_11::constants::IID_ID3D11_PIXEL_SHADER,
            direct3d_common::constants::IID_ID3D_DESTRUCTION_NOTIFIER,
        ],
    );
    answers_as_listed(
        "Predicate",
        wcontainers_direct3d_11_direct::predicate_interfaces::<
            <wcontainers_direct3d_11_recorder::Recorder as direct3d_11::Direct3D11>::Predicate,
        >,
        &[
            direct3d_11::constants::IID_ID3D11_ASYNCHRONOUS,
            direct3d_11::constants::IID_ID3D11_DEVICE_CHILD,
            direct3d_11::constants::IID_ID3D11_PREDICATE,
            direct3d_11::constants::IID_ID3D11_QUERY,
            direct3d_common::constants::IID_ID3D_DESTRUCTION_NOTIFIER,
        ],
    );
    answers_as_listed(
        "Query",
        wcontainers_direct3d_11_direct::query_interfaces::<
            <wcontainers_direct3d_11_recorder::Recorder as direct3d_11::Direct3D11>::Query,
        >,
        &[
            direct3d_11::constants::IID_ID3D11_ASYNCHRONOUS,
            direct3d_11::constants::IID_ID3D11_DEVICE_CHILD,
            direct3d_11::constants::IID_ID3D11_QUERY,
            direct3d_11::constants::IID_ID3D11_QUERY1,
            direct3d_common::constants::IID_ID3D_DESTRUCTION_NOTIFIER,
        ],
    );
    answers_as_listed("RasterizerState", wcontainers_direct3d_11_direct::rasterizer_state_interfaces::<<wcontainers_direct3d_11_recorder::Recorder as direct3d_11::Direct3D11>::RasterizerState>, &[direct3d_11::constants::IID_ID3D11_DEVICE_CHILD, direct3d_11::constants::IID_ID3D11_RASTERIZER_STATE, direct3d_11::constants::IID_ID3D11_RASTERIZER_STATE1, direct3d_11::constants::IID_ID3D11_RASTERIZER_STATE2, direct3d_common::constants::IID_ID3D_DESTRUCTION_NOTIFIER]);
    answers_as_listed("RefDefaultTrackingOptions", wcontainers_direct3d_11_direct::ref_default_tracking_options_interfaces::<<wcontainers_direct3d_11_recorder::Recorder as direct3d_11::Direct3D11>::RefDefaultTrackingOptions>, &[direct3d_11::constants::IID_ID3D11_REF_DEFAULT_TRACKING_OPTIONS, direct3d_common::constants::IID_ID3D_DESTRUCTION_NOTIFIER]);
    answers_as_listed("RefTrackingOptions", wcontainers_direct3d_11_direct::ref_tracking_options_interfaces::<<wcontainers_direct3d_11_recorder::Recorder as direct3d_11::Direct3D11>::RefTrackingOptions>, &[direct3d_11::constants::IID_ID3D11_REF_TRACKING_OPTIONS, direct3d_common::constants::IID_ID3D_DESTRUCTION_NOTIFIER]);
    answers_as_listed("RenderTargetView", wcontainers_direct3d_11_direct::render_target_view_interfaces::<<wcontainers_direct3d_11_recorder::Recorder as direct3d_11::Direct3D11>::RenderTargetView>, &[direct3d_11::constants::IID_ID3D11_DEVICE_CHILD, direct3d_11::constants::IID_ID3D11_RENDER_TARGET_VIEW, direct3d_11::constants::IID_ID3D11_RENDER_TARGET_VIEW1, direct3d_11::constants::IID_ID3D11_VIEW, direct3d_common::constants::IID_ID3D_DESTRUCTION_NOTIFIER]);
    answers_as_listed(
        "SamplerState",
        wcontainers_direct3d_11_direct::sampler_state_interfaces::<
            <wcontainers_direct3d_11_recorder::Recorder as direct3d_11::Direct3D11>::SamplerState,
        >,
        &[
            direct3d_11::constants::IID_ID3D11_DEVICE_CHILD,
            direct3d_11::constants::IID_ID3D11_SAMPLER_STATE,
            direct3d_common::constants::IID_ID3D_DESTRUCTION_NOTIFIER,
        ],
    );
    answers_as_listed("ShaderResourceView", wcontainers_direct3d_11_direct::shader_resource_view_interfaces::<<wcontainers_direct3d_11_recorder::Recorder as direct3d_11::Direct3D11>::ShaderResourceView>, &[direct3d_11::constants::IID_ID3D11_DEVICE_CHILD, direct3d_11::constants::IID_ID3D11_SHADER_RESOURCE_VIEW, direct3d_11::constants::IID_ID3D11_SHADER_RESOURCE_VIEW1, direct3d_11::constants::IID_ID3D11_VIEW, direct3d_common::constants::IID_ID3D_DESTRUCTION_NOTIFIER]);
    answers_as_listed(
        "ShaderTrace",
        wcontainers_direct3d_11_direct::shader_trace_interfaces::<
            <wcontainers_direct3d_11_recorder::Recorder as direct3d_11::Direct3D11>::ShaderTrace,
        >,
        &[
            direct3d_11::constants::IID_ID3D11_SHADER_TRACE,
            direct3d_common::constants::IID_ID3D_DESTRUCTION_NOTIFIER,
        ],
    );
    answers_as_listed("ShaderTraceFactory", wcontainers_direct3d_11_direct::shader_trace_factory_interfaces::<<wcontainers_direct3d_11_recorder::Recorder as direct3d_11::Direct3D11>::ShaderTraceFactory>, &[direct3d_11::constants::IID_ID3D11_SHADER_TRACE_FACTORY, direct3d_common::constants::IID_ID3D_DESTRUCTION_NOTIFIER]);
    answers_as_listed(
        "SwitchToRef",
        wcontainers_direct3d_11_direct::switch_to_ref_interfaces::<
            <wcontainers_direct3d_11_recorder::Recorder as direct3d_11::Direct3D11>::SwitchToRef,
        >,
        &[
            direct3d_11::constants::IID_ID3D11_SWITCH_TO_REF,
            direct3d_common::constants::IID_ID3D_DESTRUCTION_NOTIFIER,
        ],
    );
    answers_as_listed(
        "Texture1D",
        wcontainers_direct3d_11_direct::texture_1d_interfaces::<
            <wcontainers_direct3d_11_recorder::Recorder as direct3d_11::Direct3D11>::Texture1D,
        >,
        &[
            direct3d_11::constants::IID_ID3D11_DEVICE_CHILD,
            direct3d_11::constants::IID_ID3D11_RESOURCE,
            direct3d_11::constants::IID_ID3D11_TEXTURE_1D,
            direct3d_common::constants::IID_ID3D_DESTRUCTION_NOTIFIER,
            directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE_SUB_OBJECT,
            directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
            directx_graphics_infrastructure::constants::IID_IDXGI_RESOURCE,
            directx_graphics_infrastructure::constants::IID_IDXGI_RESOURCE1,
        ],
    );
    answers_as_listed(
        "Texture2D",
        wcontainers_direct3d_11_direct::texture_2d_interfaces::<
            <wcontainers_direct3d_11_recorder::Recorder as direct3d_11::Direct3D11>::Texture2D,
        >,
        &[
            direct3d_11::constants::IID_ID3D11_DEVICE_CHILD,
            direct3d_11::constants::IID_ID3D11_RESOURCE,
            direct3d_11::constants::IID_ID3D11_TEXTURE_2D,
            direct3d_11::constants::IID_ID3D11_TEXTURE_2D1,
            direct3d_common::constants::IID_ID3D_DESTRUCTION_NOTIFIER,
            directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE_SUB_OBJECT,
            directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
            directx_graphics_infrastructure::constants::IID_IDXGI_RESOURCE,
            directx_graphics_infrastructure::constants::IID_IDXGI_RESOURCE1,
            directx_graphics_infrastructure::constants::IID_IDXGI_SURFACE,
            directx_graphics_infrastructure::constants::IID_IDXGI_SURFACE1,
            directx_graphics_infrastructure::constants::IID_IDXGI_SURFACE2,
        ],
    );
    answers_as_listed(
        "Texture3D",
        wcontainers_direct3d_11_direct::texture_3d_interfaces::<
            <wcontainers_direct3d_11_recorder::Recorder as direct3d_11::Direct3D11>::Texture3D,
        >,
        &[
            direct3d_11::constants::IID_ID3D11_DEVICE_CHILD,
            direct3d_11::constants::IID_ID3D11_RESOURCE,
            direct3d_11::constants::IID_ID3D11_TEXTURE_3D,
            direct3d_11::constants::IID_ID3D11_TEXTURE_3D1,
            direct3d_common::constants::IID_ID3D_DESTRUCTION_NOTIFIER,
            directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE_SUB_OBJECT,
            directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT,
            directx_graphics_infrastructure::constants::IID_IDXGI_RESOURCE,
            directx_graphics_infrastructure::constants::IID_IDXGI_RESOURCE1,
        ],
    );
    answers_as_listed(
        "TracingDevice",
        wcontainers_direct3d_11_direct::tracing_device_interfaces::<
            <wcontainers_direct3d_11_recorder::Recorder as direct3d_11::Direct3D11>::TracingDevice,
        >,
        &[
            direct3d_11::constants::IID_ID3D11_TRACING_DEVICE,
            direct3d_common::constants::IID_ID3D_DESTRUCTION_NOTIFIER,
        ],
    );
    answers_as_listed("UnorderedAccessView", wcontainers_direct3d_11_direct::unordered_access_view_interfaces::<<wcontainers_direct3d_11_recorder::Recorder as direct3d_11::Direct3D11>::UnorderedAccessView>, &[direct3d_11::constants::IID_ID3D11_DEVICE_CHILD, direct3d_11::constants::IID_ID3D11_UNORDERED_ACCESS_VIEW, direct3d_11::constants::IID_ID3D11_UNORDERED_ACCESS_VIEW1, direct3d_11::constants::IID_ID3D11_VIEW, direct3d_common::constants::IID_ID3D_DESTRUCTION_NOTIFIER]);
    answers_as_listed(
        "VertexShader",
        wcontainers_direct3d_11_direct::vertex_shader_interfaces::<
            <wcontainers_direct3d_11_recorder::Recorder as direct3d_11::Direct3D11>::VertexShader,
        >,
        &[
            direct3d_11::constants::IID_ID3D11_DEVICE_CHILD,
            direct3d_11::constants::IID_ID3D11_VERTEX_SHADER,
            direct3d_common::constants::IID_ID3D_DESTRUCTION_NOTIFIER,
        ],
    );
    answers_as_listed(
        "VideoContext",
        wcontainers_direct3d_11_direct::video_context_interfaces::<
            <wcontainers_direct3d_11_recorder::Recorder as direct3d_11::Direct3D11>::VideoContext,
        >,
        &[
            direct3d_11::constants::IID_ID3D11_DEVICE_CHILD,
            direct3d_11::constants::IID_ID3D11_VIDEO_CONTEXT,
            direct3d_11::constants::IID_ID3D11_VIDEO_CONTEXT1,
            direct3d_11::constants::IID_ID3D11_VIDEO_CONTEXT2,
            direct3d_11::constants::IID_ID3D11_VIDEO_CONTEXT3,
            direct3d_common::constants::IID_ID3D_DESTRUCTION_NOTIFIER,
        ],
    );
    answers_as_listed(
        "VideoDecoder",
        wcontainers_direct3d_11_direct::video_decoder_interfaces::<
            <wcontainers_direct3d_11_recorder::Recorder as direct3d_11::Direct3D11>::VideoDecoder,
        >,
        &[
            direct3d_11::constants::IID_ID3D11_DEVICE_CHILD,
            direct3d_11::constants::IID_ID3D11_VIDEO_DECODER,
            direct3d_common::constants::IID_ID3D_DESTRUCTION_NOTIFIER,
        ],
    );
    answers_as_listed("VideoDecoderOutputView", wcontainers_direct3d_11_direct::video_decoder_output_view_interfaces::<<wcontainers_direct3d_11_recorder::Recorder as direct3d_11::Direct3D11>::VideoDecoderOutputView>, &[direct3d_11::constants::IID_ID3D11_DEVICE_CHILD, direct3d_11::constants::IID_ID3D11_VIDEO_DECODER_OUTPUT_VIEW, direct3d_11::constants::IID_ID3D11_VIEW, direct3d_common::constants::IID_ID3D_DESTRUCTION_NOTIFIER]);
    answers_as_listed(
        "VideoDevice",
        wcontainers_direct3d_11_direct::video_device_interfaces::<
            <wcontainers_direct3d_11_recorder::Recorder as direct3d_11::Direct3D11>::VideoDevice,
        >,
        &[
            direct3d_11::constants::IID_ID3D11_VIDEO_DEVICE,
            direct3d_11::constants::IID_ID3D11_VIDEO_DEVICE1,
            direct3d_11::constants::IID_ID3D11_VIDEO_DEVICE2,
            direct3d_common::constants::IID_ID3D_DESTRUCTION_NOTIFIER,
        ],
    );
    answers_as_listed(
        "VideoProcessor",
        wcontainers_direct3d_11_direct::video_processor_interfaces::<
            <wcontainers_direct3d_11_recorder::Recorder as direct3d_11::Direct3D11>::VideoProcessor,
        >,
        &[
            direct3d_11::constants::IID_ID3D11_DEVICE_CHILD,
            direct3d_11::constants::IID_ID3D11_VIDEO_PROCESSOR,
            direct3d_common::constants::IID_ID3D_DESTRUCTION_NOTIFIER,
        ],
    );
    answers_as_listed("VideoProcessorEnumerator", wcontainers_direct3d_11_direct::video_processor_enumerator_interfaces::<<wcontainers_direct3d_11_recorder::Recorder as direct3d_11::Direct3D11>::VideoProcessorEnumerator>, &[direct3d_11::constants::IID_ID3D11_DEVICE_CHILD, direct3d_11::constants::IID_ID3D11_VIDEO_PROCESSOR_ENUMERATOR, direct3d_11::constants::IID_ID3D11_VIDEO_PROCESSOR_ENUMERATOR1, direct3d_common::constants::IID_ID3D_DESTRUCTION_NOTIFIER]);
    answers_as_listed("VideoProcessorInputView", wcontainers_direct3d_11_direct::video_processor_input_view_interfaces::<<wcontainers_direct3d_11_recorder::Recorder as direct3d_11::Direct3D11>::VideoProcessorInputView>, &[direct3d_11::constants::IID_ID3D11_DEVICE_CHILD, direct3d_11::constants::IID_ID3D11_VIDEO_PROCESSOR_INPUT_VIEW, direct3d_11::constants::IID_ID3D11_VIEW, direct3d_common::constants::IID_ID3D_DESTRUCTION_NOTIFIER]);
    answers_as_listed("VideoProcessorOutputView", wcontainers_direct3d_11_direct::video_processor_output_view_interfaces::<<wcontainers_direct3d_11_recorder::Recorder as direct3d_11::Direct3D11>::VideoProcessorOutputView>, &[direct3d_11::constants::IID_ID3D11_DEVICE_CHILD, direct3d_11::constants::IID_ID3D11_VIDEO_PROCESSOR_OUTPUT_VIEW, direct3d_11::constants::IID_ID3D11_VIEW, direct3d_common::constants::IID_ID3D_DESTRUCTION_NOTIFIER]);
    answers_as_listed("DeviceContextState", wcontainers_direct3d_11_direct::device_context_state_interfaces::<<wcontainers_direct3d_11_recorder::Recorder as direct3d_11::Direct3D11>::DeviceContextState>, &[direct3d_11::constants::IID_ID3D11_DEVICE_CHILD, direct3d_11::constants::IID_ID3D_DEVICE_CONTEXT_STATE, direct3d_common::constants::IID_ID3D_DESTRUCTION_NOTIFIER]);
    answers_as_listed("UserDefinedAnnotation", wcontainers_direct3d_11_direct::user_defined_annotation_interfaces::<<wcontainers_direct3d_11_recorder::Recorder as direct3d_11::Direct3D11>::UserDefinedAnnotation>, &[direct3d_11::constants::IID_ID3D_USER_DEFINED_ANNOTATION, direct3d_common::constants::IID_ID3D_DESTRUCTION_NOTIFIER]);
}
