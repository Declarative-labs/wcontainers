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
    answers_as_listed("Adapter", wcontainers_directx_graphics_infrastructure_direct::adapter_interfaces::<<wcontainers_directx_graphics_infrastructure_recorder::Recorder as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::Adapter>, &[directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER, directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER1, directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER2, directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER3, directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER4, directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT]);
    answers_as_listed("Debug", wcontainers_directx_graphics_infrastructure_direct::debug_interfaces::<<wcontainers_directx_graphics_infrastructure_recorder::Recorder as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::Debug>, &[directx_graphics_infrastructure::constants::IID_IDXGI_DEBUG, directx_graphics_infrastructure::constants::IID_IDXGI_DEBUG1]);
    answers_as_listed("DecodeSwapChain", wcontainers_directx_graphics_infrastructure_direct::decode_swap_chain_interfaces::<<wcontainers_directx_graphics_infrastructure_recorder::Recorder as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::DecodeSwapChain>, &[directx_graphics_infrastructure::constants::IID_IDXGI_DECODE_SWAP_CHAIN]);
    answers_as_listed("Device", wcontainers_directx_graphics_infrastructure_direct::device_interfaces::<<wcontainers_directx_graphics_infrastructure_recorder::Recorder as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::Device>, &[directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE, directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE1, directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE2, directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE3, directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE4, directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT]);
    answers_as_listed("DisplayControl", wcontainers_directx_graphics_infrastructure_direct::display_control_interfaces::<<wcontainers_directx_graphics_infrastructure_recorder::Recorder as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::DisplayControl>, &[directx_graphics_infrastructure::constants::IID_IDXGI_DISPLAY_CONTROL]);
    answers_as_listed("Factory", wcontainers_directx_graphics_infrastructure_direct::factory_interfaces::<<wcontainers_directx_graphics_infrastructure_recorder::Recorder as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::Factory>, &[directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY, directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY1, directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY2, directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY3, directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY4, directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY5, directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY6, directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY7, directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT]);
    answers_as_listed("FactoryMedia", wcontainers_directx_graphics_infrastructure_direct::factory_media_interfaces::<<wcontainers_directx_graphics_infrastructure_recorder::Recorder as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::FactoryMedia>, &[directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY_MEDIA]);
    answers_as_listed("InfoQueue", wcontainers_directx_graphics_infrastructure_direct::info_queue_interfaces::<<wcontainers_directx_graphics_infrastructure_recorder::Recorder as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::InfoQueue>, &[directx_graphics_infrastructure::constants::IID_IDXGI_INFO_QUEUE]);
    answers_as_listed("KeyedMutex", wcontainers_directx_graphics_infrastructure_direct::keyed_mutex_interfaces::<<wcontainers_directx_graphics_infrastructure_recorder::Recorder as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::KeyedMutex>, &[directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE_SUB_OBJECT, directx_graphics_infrastructure::constants::IID_IDXGI_KEYED_MUTEX, directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT]);
    answers_as_listed("Output", wcontainers_directx_graphics_infrastructure_direct::output_interfaces::<<wcontainers_directx_graphics_infrastructure_recorder::Recorder as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::Output>, &[directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT, directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT, directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT1, directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT2, directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT3, directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT4, directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT5, directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT6]);
    answers_as_listed("OutputDuplication", wcontainers_directx_graphics_infrastructure_direct::output_duplication_interfaces::<<wcontainers_directx_graphics_infrastructure_recorder::Recorder as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::OutputDuplication>, &[directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT, directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT_DUPLICATION]);
    answers_as_listed("Resource", wcontainers_directx_graphics_infrastructure_direct::resource_interfaces::<<wcontainers_directx_graphics_infrastructure_recorder::Recorder as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::Resource>, &[directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE_SUB_OBJECT, directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT, directx_graphics_infrastructure::constants::IID_IDXGI_RESOURCE, directx_graphics_infrastructure::constants::IID_IDXGI_RESOURCE1]);
    answers_as_listed("Surface", wcontainers_directx_graphics_infrastructure_direct::surface_interfaces::<<wcontainers_directx_graphics_infrastructure_recorder::Recorder as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::Surface>, &[directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE_SUB_OBJECT, directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT, directx_graphics_infrastructure::constants::IID_IDXGI_SURFACE, directx_graphics_infrastructure::constants::IID_IDXGI_SURFACE1, directx_graphics_infrastructure::constants::IID_IDXGI_SURFACE2]);
    answers_as_listed("SwapChain", wcontainers_directx_graphics_infrastructure_direct::swap_chain_interfaces::<<wcontainers_directx_graphics_infrastructure_recorder::Recorder as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::SwapChain>, &[directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE_SUB_OBJECT, directx_graphics_infrastructure::constants::IID_IDXGI_OBJECT, directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN, directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN1, directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN2, directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN3, directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN4]);
    answers_as_listed("SwapChainMedia", wcontainers_directx_graphics_infrastructure_direct::swap_chain_media_interfaces::<<wcontainers_directx_graphics_infrastructure_recorder::Recorder as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::SwapChainMedia>, &[directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN_MEDIA]);
    answers_as_listed("GraphicsAnalysis", wcontainers_directx_graphics_infrastructure_direct::graphics_analysis_interfaces::<<wcontainers_directx_graphics_infrastructure_recorder::Recorder as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::GraphicsAnalysis>, &[directx_graphics_infrastructure::constants::IID_IDX_GRAPHICS_ANALYSIS]);
}
