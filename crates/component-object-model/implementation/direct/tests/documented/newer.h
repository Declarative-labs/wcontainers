/* The structures of Direct3D 12 that MinGW-w64's headers do not declare, or declare without a member a newer SDK gave them (headers.h sets those
 * aside).
 *
 * They are Microsoft's own, of the version the metadata names (D3D12_SDK_VERSION 614): include/directx/d3d12.h of DirectX-Headers 1.614.1
 * (https://github.com/microsoft/DirectX-Headers, Copyright (c) Microsoft Corporation, under the MIT License), less its annotations; never read from what
 * the generator writes. The last is of d3d12sdklayers.h beside it. */
#ifndef NEWER_H
#define NEWER_H

#undef D3D12_UNORDERED_ACCESS_VIEW_DESC
#undef D3D12_INDIRECT_ARGUMENT_DESC
#undef D3D12_COMMAND_SIGNATURE_DESC
#undef D3D12_RENDER_PASS_BEGINNING_ACCESS
#undef D3D12_RENDER_PASS_ENDING_ACCESS
#undef D3D12_RENDER_PASS_RENDER_TARGET_DESC
#undef D3D12_RENDER_PASS_DEPTH_STENCIL_DESC
#undef D3D12_VERSIONED_ROOT_SIGNATURE_DESC

typedef struct D3D12_BROADCASTING_LAUNCH_OVERRIDES D3D12_BROADCASTING_LAUNCH_OVERRIDES;
typedef struct D3D12_COALESCING_LAUNCH_OVERRIDES D3D12_COALESCING_LAUNCH_OVERRIDES;
typedef struct D3D12_COMMON_COMPUTE_NODE_OVERRIDES D3D12_COMMON_COMPUTE_NODE_OVERRIDES;
typedef struct D3D12_THREAD_LAUNCH_OVERRIDES D3D12_THREAD_LAUNCH_OVERRIDES;
typedef struct D3D12_NODE_ID D3D12_NODE_ID;
typedef struct D3D12_NODE_OUTPUT_OVERRIDES D3D12_NODE_OUTPUT_OVERRIDES;
typedef struct D3D12_NODE D3D12_NODE;
typedef struct D3D12_NODE_CPU_INPUT D3D12_NODE_CPU_INPUT;
typedef struct D3D12_STATIC_SAMPLER_DESC1 D3D12_STATIC_SAMPLER_DESC1;
typedef struct D3D12_INDIRECT_ARGUMENT_DESC D3D12_INDIRECT_ARGUMENT_DESC;
typedef struct D3D12_BROADCASTING_LAUNCH_OVERRIDES {
    const UINT *pLocalRootArgumentsTableIndex;
    const BOOL *pProgramEntry;
    const D3D12_NODE_ID *pNewName;
    const D3D12_NODE_ID *pShareInputOf;
    const UINT *pDispatchGrid;
    const UINT *pMaxDispatchGrid;
    UINT NumOutputOverrides;
    const D3D12_NODE_OUTPUT_OVERRIDES *pOutputOverrides;
} D3D12_BROADCASTING_LAUNCH_OVERRIDES;
typedef struct D3D12_COALESCING_LAUNCH_OVERRIDES {
    const UINT *pLocalRootArgumentsTableIndex;
    const BOOL *pProgramEntry;
    const D3D12_NODE_ID *pNewName;
    const D3D12_NODE_ID *pShareInputOf;
    UINT NumOutputOverrides;
    const D3D12_NODE_OUTPUT_OVERRIDES *pOutputOverrides;
} D3D12_COALESCING_LAUNCH_OVERRIDES;
typedef struct D3D12_COMMON_COMPUTE_NODE_OVERRIDES {
    const UINT *pLocalRootArgumentsTableIndex;
    const BOOL *pProgramEntry;
    const D3D12_NODE_ID *pNewName;
    const D3D12_NODE_ID *pShareInputOf;
    UINT NumOutputOverrides;
    const D3D12_NODE_OUTPUT_OVERRIDES *pOutputOverrides;
} D3D12_COMMON_COMPUTE_NODE_OVERRIDES;
typedef struct D3D12_THREAD_LAUNCH_OVERRIDES {
    const UINT *pLocalRootArgumentsTableIndex;
    const BOOL *pProgramEntry;
    const D3D12_NODE_ID *pNewName;
    const D3D12_NODE_ID *pShareInputOf;
    UINT NumOutputOverrides;
    const D3D12_NODE_OUTPUT_OVERRIDES *pOutputOverrides;
} D3D12_THREAD_LAUNCH_OVERRIDES;
typedef struct D3D12_NODE_ID {
    LPCWSTR Name;
    UINT ArrayIndex;
} D3D12_NODE_ID;
typedef struct D3D12_NODE_OUTPUT_OVERRIDES {
    UINT OutputIndex;
    const D3D12_NODE_ID *pNewName;
    const BOOL *pAllowSparseNodes;
    const UINT *pMaxRecords;
    const UINT *pMaxRecordsSharedWithOutputIndex;
} D3D12_NODE_OUTPUT_OVERRIDES;
typedef struct D3D12_SHADER_NODE {
    LPCWSTR Shader;
    D3D12_NODE_OVERRIDES_TYPE OverridesType;
    union {
        const D3D12_BROADCASTING_LAUNCH_OVERRIDES *pBroadcastingLaunchOverrides;
        const D3D12_COALESCING_LAUNCH_OVERRIDES *pCoalescingLaunchOverrides;
        const D3D12_THREAD_LAUNCH_OVERRIDES *pThreadLaunchOverrides;
        const D3D12_COMMON_COMPUTE_NODE_OVERRIDES *pCommonComputeNodeOverrides;
    };
} D3D12_SHADER_NODE;
typedef struct D3D12_NODE {
    D3D12_NODE_TYPE NodeType;
    union {
        D3D12_SHADER_NODE Shader;
    };
} D3D12_NODE;
typedef struct D3D12_WORK_GRAPH_DESC {
    LPCWSTR ProgramName;
    D3D12_WORK_GRAPH_FLAGS Flags;
    UINT NumEntrypoints;
    const D3D12_NODE_ID *pEntrypoints;
    UINT NumExplicitlyDefinedNodes;
    const D3D12_NODE *pExplicitlyDefinedNodes;
} D3D12_WORK_GRAPH_DESC;
typedef struct D3D12_DEPTH_STENCILOP_DESC1 {
    D3D12_STENCIL_OP StencilFailOp;
    D3D12_STENCIL_OP StencilDepthFailOp;
    D3D12_STENCIL_OP StencilPassOp;
    D3D12_COMPARISON_FUNC StencilFunc;
    UINT8 StencilReadMask;
    UINT8 StencilWriteMask;
} D3D12_DEPTH_STENCILOP_DESC1;
typedef struct D3D12_DEPTH_STENCIL_DESC2 {
    BOOL DepthEnable;
    D3D12_DEPTH_WRITE_MASK DepthWriteMask;
    D3D12_COMPARISON_FUNC DepthFunc;
    BOOL StencilEnable;
    D3D12_DEPTH_STENCILOP_DESC1 FrontFace;
    D3D12_DEPTH_STENCILOP_DESC1 BackFace;
    BOOL DepthBoundsTestEnable;
} D3D12_DEPTH_STENCIL_DESC2;
typedef struct D3D12_DEPTH_STENCIL_FORMAT { DXGI_FORMAT DepthStencilFormat; } D3D12_DEPTH_STENCIL_FORMAT;
typedef struct D3D12_DEVICE_CONFIGURATION_DESC {
    D3D12_DEVICE_FLAGS Flags;
    UINT GpuBasedValidationFlags;
    UINT SDKVersion;
    UINT NumEnabledExperimentalFeatures;
} D3D12_DEVICE_CONFIGURATION_DESC;
typedef struct D3D12_NODE_CPU_INPUT {
    UINT EntrypointIndex;
    UINT NumRecords;
    const void *pRecords;
    UINT64 RecordStrideInBytes;
} D3D12_NODE_CPU_INPUT;
typedef struct D3D12_NODE_GPU_INPUT {
    UINT EntrypointIndex;
    UINT NumRecords;
    D3D12_GPU_VIRTUAL_ADDRESS_AND_STRIDE Records;
} D3D12_NODE_GPU_INPUT;
typedef struct D3D12_MULTI_NODE_CPU_INPUT {
    UINT NumNodeInputs;
    const D3D12_NODE_CPU_INPUT *pNodeInputs;
    UINT64 NodeInputStrideInBytes;
} D3D12_MULTI_NODE_CPU_INPUT;
typedef struct D3D12_MULTI_NODE_GPU_INPUT {
    UINT NumNodeInputs;
    D3D12_GPU_VIRTUAL_ADDRESS_AND_STRIDE NodeInputs;
} D3D12_MULTI_NODE_GPU_INPUT;
typedef struct D3D12_DISPATCH_GRAPH_DESC {
    D3D12_DISPATCH_MODE Mode;
    union {
        D3D12_NODE_CPU_INPUT NodeCPUInput;
        D3D12_GPU_VIRTUAL_ADDRESS NodeGPUInput;
        D3D12_MULTI_NODE_CPU_INPUT MultiNodeCPUInput;
        D3D12_GPU_VIRTUAL_ADDRESS MultiNodeGPUInput;
    };
} D3D12_DISPATCH_GRAPH_DESC;
typedef struct D3D12_FEATURE_DATA_D3D12_OPTIONS19 {
    BOOL MismatchingOutputDimensionsSupported;
    UINT SupportedSampleCountsWithNoOutputs;
    BOOL PointSamplingAddressesNeverRoundUp;
    BOOL RasterizerDesc2Supported;
    BOOL NarrowQuadrilateralLinesSupported;
    BOOL AnisoFilterWithPointMipSupported;
    UINT MaxSamplerDescriptorHeapSize;
    UINT MaxSamplerDescriptorHeapSizeWithStaticSamplers;
    UINT MaxViewDescriptorHeapSize;
    BOOL ComputeOnlyCustomHeapSupported;
} D3D12_FEATURE_DATA_D3D12_OPTIONS19;
typedef struct D3D12_FEATURE_DATA_D3D12_OPTIONS20 {
    BOOL ComputeOnlyWriteWatchSupported;
    D3D12_RECREATE_AT_TIER RecreateAtTier;
} D3D12_FEATURE_DATA_D3D12_OPTIONS20;
typedef struct D3D12_FEATURE_DATA_D3D12_OPTIONS21 {
    D3D12_WORK_GRAPHS_TIER WorkGraphsTier;
    D3D12_EXECUTE_INDIRECT_TIER ExecuteIndirectTier;
    BOOL SampleCmpGradientAndBiasSupported;
    BOOL ExtendedCommandInfoSupported;
} D3D12_FEATURE_DATA_D3D12_OPTIONS21;
typedef struct D3D12_FEATURE_DATA_HARDWARE_COPY { BOOL Supported; } D3D12_FEATURE_DATA_HARDWARE_COPY;
typedef struct D3D12_FEATURE_DATA_PLACED_RESOURCE_SUPPORT_INFO {
    DXGI_FORMAT Format;
    D3D12_RESOURCE_DIMENSION Dimension;
    D3D12_HEAP_PROPERTIES DestHeapProperties;
    BOOL Supported;
} D3D12_FEATURE_DATA_PLACED_RESOURCE_SUPPORT_INFO;
typedef struct D3D12_FEATURE_DATA_PREDICATION { BOOL Supported; } D3D12_FEATURE_DATA_PREDICATION;
typedef struct D3D12_GENERIC_PROGRAM_DESC {
    LPCWSTR ProgramName;
    UINT NumExports;
    LPCWSTR *pExports;
    UINT NumSubobjects;
    const D3D12_STATE_SUBOBJECT *const *ppSubobjects;
} D3D12_GENERIC_PROGRAM_DESC;
typedef struct D3D12_IB_STRIP_CUT_VALUE { D3D12_INDEX_BUFFER_STRIP_CUT_VALUE IndexBufferStripCutValue; } D3D12_IB_STRIP_CUT_VALUE;
typedef struct D3D12_PRIMITIVE_TOPOLOGY_DESC { D3D12_PRIMITIVE_TOPOLOGY_TYPE PrimitiveTopology; } D3D12_PRIMITIVE_TOPOLOGY_DESC;
typedef struct D3D12_RASTERIZER_DESC1 {
    D3D12_FILL_MODE FillMode;
    D3D12_CULL_MODE CullMode;
    BOOL FrontCounterClockwise;
    FLOAT DepthBias;
    FLOAT DepthBiasClamp;
    FLOAT SlopeScaledDepthBias;
    BOOL DepthClipEnable;
    BOOL MultisampleEnable;
    BOOL AntialiasedLineEnable;
    UINT ForcedSampleCount;
    D3D12_CONSERVATIVE_RASTERIZATION_MODE ConservativeRaster;
} D3D12_RASTERIZER_DESC1;
typedef struct D3D12_RASTERIZER_DESC2 {
    D3D12_FILL_MODE FillMode;
    D3D12_CULL_MODE CullMode;
    BOOL FrontCounterClockwise;
    FLOAT DepthBias;
    FLOAT DepthBiasClamp;
    FLOAT SlopeScaledDepthBias;
    BOOL DepthClipEnable;
    D3D12_LINE_RASTERIZATION_MODE LineRasterizationMode;
    UINT ForcedSampleCount;
    D3D12_CONSERVATIVE_RASTERIZATION_MODE ConservativeRaster;
} D3D12_RASTERIZER_DESC2;
typedef struct D3D12_STATIC_SAMPLER_DESC1 {
    D3D12_FILTER Filter;
    D3D12_TEXTURE_ADDRESS_MODE AddressU;
    D3D12_TEXTURE_ADDRESS_MODE AddressV;
    D3D12_TEXTURE_ADDRESS_MODE AddressW;
    FLOAT MipLODBias;
    UINT MaxAnisotropy;
    D3D12_COMPARISON_FUNC ComparisonFunc;
    D3D12_STATIC_BORDER_COLOR BorderColor;
    FLOAT MinLOD;
    FLOAT MaxLOD;
    UINT ShaderRegister;
    UINT RegisterSpace;
    D3D12_SHADER_VISIBILITY ShaderVisibility;
    D3D12_SAMPLER_FLAGS Flags;
} D3D12_STATIC_SAMPLER_DESC1;
typedef struct D3D12_ROOT_SIGNATURE_DESC2 {
    UINT NumParameters;
    const D3D12_ROOT_PARAMETER1 *pParameters;
    UINT NumStaticSamplers;
    const D3D12_STATIC_SAMPLER_DESC1 *pStaticSamplers;
    D3D12_ROOT_SIGNATURE_FLAGS Flags;
} D3D12_ROOT_SIGNATURE_DESC2;
typedef struct D3D12_SAMPLE_MASK { UINT SampleMask; } D3D12_SAMPLE_MASK;
typedef struct D3D12_PROGRAM_IDENTIFIER { UINT64 OpaqueData[4]; } D3D12_PROGRAM_IDENTIFIER;
typedef struct D3D12_SET_GENERIC_PIPELINE_DESC { D3D12_PROGRAM_IDENTIFIER ProgramIdentifier; } D3D12_SET_GENERIC_PIPELINE_DESC;
typedef struct D3D12_SET_RAYTRACING_PIPELINE_DESC { D3D12_PROGRAM_IDENTIFIER ProgramIdentifier; } D3D12_SET_RAYTRACING_PIPELINE_DESC;
typedef struct D3D12_SET_WORK_GRAPH_DESC {
    D3D12_PROGRAM_IDENTIFIER ProgramIdentifier;
    D3D12_SET_WORK_GRAPH_FLAGS Flags;
    D3D12_GPU_VIRTUAL_ADDRESS_RANGE BackingMemory;
    D3D12_GPU_VIRTUAL_ADDRESS_RANGE_AND_STRIDE NodeLocalRootArgumentsTable;
} D3D12_SET_WORK_GRAPH_DESC;
typedef struct D3D12_SET_PROGRAM_DESC {
    D3D12_PROGRAM_TYPE Type;
    union {
        D3D12_SET_GENERIC_PIPELINE_DESC GenericPipeline;
        D3D12_SET_RAYTRACING_PIPELINE_DESC RaytracingPipeline;
        D3D12_SET_WORK_GRAPH_DESC WorkGraph;
    };
} D3D12_SET_PROGRAM_DESC;
typedef struct D3D12_WORK_GRAPH_MEMORY_REQUIREMENTS {
    UINT64 MinSizeInBytes;
    UINT64 MaxSizeInBytes;
    UINT SizeGranularityInBytes;
} D3D12_WORK_GRAPH_MEMORY_REQUIREMENTS;
typedef struct D3D12_SAMPLER_DESC2 {
    D3D12_FILTER Filter;
    D3D12_TEXTURE_ADDRESS_MODE AddressU;
    D3D12_TEXTURE_ADDRESS_MODE AddressV;
    D3D12_TEXTURE_ADDRESS_MODE AddressW;
    FLOAT MipLODBias;
    UINT MaxAnisotropy;
    D3D12_COMPARISON_FUNC ComparisonFunc;
    union {
        FLOAT FloatBorderColor[4];
        UINT UintBorderColor[4];
    };
    FLOAT MinLOD;
    FLOAT MaxLOD;
    D3D12_SAMPLER_FLAGS Flags;
} D3D12_SAMPLER_DESC2;
typedef struct D3D12_TEX2DMS_UAV { UINT UnusedField_NothingToDefine; } D3D12_TEX2DMS_UAV;
typedef struct D3D12_TEX2DMS_ARRAY_UAV {
    UINT FirstArraySlice;
    UINT ArraySize;
} D3D12_TEX2DMS_ARRAY_UAV;
typedef struct D3D12_RENDER_PASS_BEGINNING_ACCESS_PRESERVE_LOCAL_PARAMETERS {
    UINT AdditionalWidth;
    UINT AdditionalHeight;
} D3D12_RENDER_PASS_BEGINNING_ACCESS_PRESERVE_LOCAL_PARAMETERS;
typedef struct D3D12_RENDER_PASS_ENDING_ACCESS_PRESERVE_LOCAL_PARAMETERS {
    UINT AdditionalWidth;
    UINT AdditionalHeight;
} D3D12_RENDER_PASS_ENDING_ACCESS_PRESERVE_LOCAL_PARAMETERS;
typedef struct D3D12_UNORDERED_ACCESS_VIEW_DESC {
    DXGI_FORMAT Format;
    D3D12_UAV_DIMENSION ViewDimension;
    union {
        D3D12_BUFFER_UAV Buffer;
        D3D12_TEX1D_UAV Texture1D;
        D3D12_TEX1D_ARRAY_UAV Texture1DArray;
        D3D12_TEX2D_UAV Texture2D;
        D3D12_TEX2D_ARRAY_UAV Texture2DArray;
        D3D12_TEX2DMS_UAV Texture2DMS;
        D3D12_TEX2DMS_ARRAY_UAV Texture2DMSArray;
        D3D12_TEX3D_UAV Texture3D;
    };
} D3D12_UNORDERED_ACCESS_VIEW_DESC;
typedef struct D3D12_INDIRECT_ARGUMENT_DESC {
    D3D12_INDIRECT_ARGUMENT_TYPE Type;
    union {
        struct {
            UINT Slot;
        } VertexBuffer;
        struct {
            UINT RootParameterIndex;
            UINT DestOffsetIn32BitValues;
            UINT Num32BitValuesToSet;
        } Constant;
        struct {
            UINT RootParameterIndex;
        } ConstantBufferView;
        struct {
            UINT RootParameterIndex;
        } ShaderResourceView;
        struct {
            UINT RootParameterIndex;
        } UnorderedAccessView;
        struct {
            UINT RootParameterIndex;
            UINT DestOffsetIn32BitValues;
        } IncrementingConstant;
    };
} D3D12_INDIRECT_ARGUMENT_DESC;
typedef struct D3D12_COMMAND_SIGNATURE_DESC {
    UINT ByteStride;
    UINT NumArgumentDescs;
    const D3D12_INDIRECT_ARGUMENT_DESC *pArgumentDescs;
    UINT NodeMask;
} D3D12_COMMAND_SIGNATURE_DESC;
typedef struct D3D12_RENDER_PASS_BEGINNING_ACCESS {
    D3D12_RENDER_PASS_BEGINNING_ACCESS_TYPE Type;
    union {
        D3D12_RENDER_PASS_BEGINNING_ACCESS_CLEAR_PARAMETERS Clear;
        D3D12_RENDER_PASS_BEGINNING_ACCESS_PRESERVE_LOCAL_PARAMETERS PreserveLocal;
    };
} D3D12_RENDER_PASS_BEGINNING_ACCESS;
typedef struct D3D12_RENDER_PASS_ENDING_ACCESS {
    D3D12_RENDER_PASS_ENDING_ACCESS_TYPE Type;
    union {
        D3D12_RENDER_PASS_ENDING_ACCESS_RESOLVE_PARAMETERS Resolve;
        D3D12_RENDER_PASS_ENDING_ACCESS_PRESERVE_LOCAL_PARAMETERS PreserveLocal;
    };
} D3D12_RENDER_PASS_ENDING_ACCESS;
typedef struct D3D12_RENDER_PASS_RENDER_TARGET_DESC {
    D3D12_CPU_DESCRIPTOR_HANDLE cpuDescriptor;
    D3D12_RENDER_PASS_BEGINNING_ACCESS BeginningAccess;
    D3D12_RENDER_PASS_ENDING_ACCESS EndingAccess;
} D3D12_RENDER_PASS_RENDER_TARGET_DESC;
typedef struct D3D12_RENDER_PASS_DEPTH_STENCIL_DESC {
    D3D12_CPU_DESCRIPTOR_HANDLE cpuDescriptor;
    D3D12_RENDER_PASS_BEGINNING_ACCESS DepthBeginningAccess;
    D3D12_RENDER_PASS_BEGINNING_ACCESS StencilBeginningAccess;
    D3D12_RENDER_PASS_ENDING_ACCESS DepthEndingAccess;
    D3D12_RENDER_PASS_ENDING_ACCESS StencilEndingAccess;
} D3D12_RENDER_PASS_DEPTH_STENCIL_DESC;
typedef struct D3D12_VERSIONED_ROOT_SIGNATURE_DESC {
    D3D_ROOT_SIGNATURE_VERSION Version;
    union {
        D3D12_ROOT_SIGNATURE_DESC Desc_1_0;
        D3D12_ROOT_SIGNATURE_DESC1 Desc_1_1;
        D3D12_ROOT_SIGNATURE_DESC2 Desc_1_2;
    };
} D3D12_VERSIONED_ROOT_SIGNATURE_DESC;
typedef struct D3D12_DEBUG_COMMAND_LIST_GPU_BASED_VALIDATION_SETTINGS {
    D3D12_GPU_BASED_VALIDATION_SHADER_PATCH_MODE ShaderPatchMode;
} D3D12_DEBUG_COMMAND_LIST_GPU_BASED_VALIDATION_SETTINGS;

#endif
