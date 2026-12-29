/* What Direct3D 11 and DXGI declare and MinGW-w64's headers do not: each interface's entries and each structure's fields, written by hand in the
 * order the Windows SDK's headers have them, as TerraFX.Interop.Windows transcribes those (absent_constants.h says which), and as Microsoft
 * documents them (https://learn.microsoft.com/windows/win32/api, the pages of d3d11shadertracing.h, d3d11sdklayers.h, d3d11_4.h, dxgi1_3.h,
 * dxgi1_6.h, dxprogrammablecapture.h, dxgicommon.h and d3d12.h); never read from what the generator writes. */
#ifndef ABSENT_H
#define ABSENT_H

#include "absent_constants.h"

/* The headers and the pages of the methods have UINT for each of these, a set of the constants named for it, which the metadata makes a type of. */
typedef UINT DXGI_CREATE_FACTORY_FLAGS, DXGI_ENUM_MODES, DXGI_MAP_FLAGS, DXGI_MWA_FLAGS, DXGI_PRESENT, DXGI_RESOURCE_PRIORITY;

/* An interface's own type, and an entry of its table. */
#define INTERFACE_TYPE(name) typedef struct name { const struct name##Vtbl *lpVtbl; } name
#define ENTRY_OF(of, type, name, ...) type(STDMETHODCALLTYPE *name)(of *This, ##__VA_ARGS__)

HRESULT WINAPI DXGIDeclareAdapterRemovalSupport(void);
HRESULT WINAPI DXGIDisableVBlankVirtualization(void);

INTERFACE_TYPE(IDXGraphicsAnalysis);
typedef struct IDXGraphicsAnalysisVtbl {
    IUnknownVtbl unknown;
    ENTRY_OF(IDXGraphicsAnalysis, void, BeginCapture);
    ENTRY_OF(IDXGraphicsAnalysis, void, EndCapture);
} IDXGraphicsAnalysisVtbl;
DEFINE_GUID(IID_IDXGraphicsAnalysis, 0x9f251514, 0x9d4d, 0x4902, 0x9d, 0x60, 0x18, 0x98, 0x8a, 0xb7, 0xd4, 0xb5);

typedef struct D3D11_VERTEX_SHADER_TRACE_DESC { UINT64 Invocation; } D3D11_VERTEX_SHADER_TRACE_DESC;
typedef struct D3D11_HULL_SHADER_TRACE_DESC { UINT64 Invocation; } D3D11_HULL_SHADER_TRACE_DESC;
typedef struct D3D11_DOMAIN_SHADER_TRACE_DESC { UINT64 Invocation; } D3D11_DOMAIN_SHADER_TRACE_DESC;
typedef struct D3D11_GEOMETRY_SHADER_TRACE_DESC { UINT64 Invocation; } D3D11_GEOMETRY_SHADER_TRACE_DESC;
typedef struct D3D11_PIXEL_SHADER_TRACE_DESC {
    UINT64 Invocation;
    INT X;
    INT Y;
    UINT64 SampleMask;
} D3D11_PIXEL_SHADER_TRACE_DESC;
typedef struct D3D11_COMPUTE_SHADER_TRACE_DESC {
    UINT64 Invocation;
    UINT ThreadIDInGroup[3];
    UINT ThreadGroupID[3];
} D3D11_COMPUTE_SHADER_TRACE_DESC;
typedef struct D3D11_SHADER_TRACE_DESC {
    D3D11_SHADER_TYPE Type;
    UINT Flags;
    union {
        D3D11_VERTEX_SHADER_TRACE_DESC VertexShaderTraceDesc;
        D3D11_HULL_SHADER_TRACE_DESC HullShaderTraceDesc;
        D3D11_DOMAIN_SHADER_TRACE_DESC DomainShaderTraceDesc;
        D3D11_GEOMETRY_SHADER_TRACE_DESC GeometryShaderTraceDesc;
        D3D11_PIXEL_SHADER_TRACE_DESC PixelShaderTraceDesc;
        D3D11_COMPUTE_SHADER_TRACE_DESC ComputeShaderTraceDesc;
    };
} D3D11_SHADER_TRACE_DESC;
typedef struct D3D11_TRACE_STATS {
    D3D11_SHADER_TRACE_DESC TraceDesc;
    UINT8 NumInvocationsInStamp;
    UINT8 TargetStampIndex;
    UINT NumTraceSteps;
    UINT8 InputMask[32];
    UINT8 OutputMask[32];
    UINT16 NumTemps;
    UINT16 MaxIndexableTempIndex;
    UINT16 IndexableTempSize[4096];
    UINT16 ImmediateConstantBufferSize;
    UINT PixelPosition[4][2];
    UINT64 PixelCoverageMask[4];
    UINT64 PixelDiscardedMask[4];
    UINT64 PixelCoverageMaskAfterShader[4];
    UINT64 PixelCoverageMaskAfterA2CSampleMask[4];
    UINT64 PixelCoverageMaskAfterA2CSampleMaskDepth[4];
    UINT64 PixelCoverageMaskAfterA2CSampleMaskDepthStencil[4];
    BOOL PSOutputsDepth;
    BOOL PSOutputsMask;
    D3D11_TRACE_GS_INPUT_PRIMITIVE GSInputPrimitive;
    BOOL GSInputsPrimitiveID;
    UINT8 HSOutputPatchConstantMask[32];
    UINT8 DSInputPatchConstantMask[32];
} D3D11_TRACE_STATS;
typedef struct D3D11_TRACE_VALUE {
    UINT Bits[4];
    UINT8 ValidMask;
} D3D11_TRACE_VALUE;
typedef struct D3D11_TRACE_REGISTER {
    D3D11_TRACE_REGISTER_TYPE RegType;
    union {
        UINT16 Index1D;
        UINT16 Index2D[2];
    };
    UINT8 OperandIndex;
    UINT8 Flags;
} D3D11_TRACE_REGISTER;
typedef struct D3D11_TRACE_STEP {
    UINT ID;
    BOOL InstructionActive;
    UINT8 NumRegistersWritten;
    UINT8 NumRegistersRead;
    UINT16 MiscOperations;
    UINT OpcodeType;
    UINT64 CurrentGlobalCycle;
} D3D11_TRACE_STEP;

INTERFACE_TYPE(ID3D11ShaderTrace);
typedef struct ID3D11ShaderTraceVtbl {
    IUnknownVtbl unknown;
    ENTRY_OF(ID3D11ShaderTrace, HRESULT, TraceReady, UINT64 *pTestCount);
    ENTRY_OF(ID3D11ShaderTrace, void, ResetTrace);
    ENTRY_OF(ID3D11ShaderTrace, HRESULT, GetTraceStats, D3D11_TRACE_STATS *pTraceStats);
    ENTRY_OF(ID3D11ShaderTrace, HRESULT, PSSelectStamp, UINT stampIndex);
    ENTRY_OF(ID3D11ShaderTrace, HRESULT, GetInitialRegisterContents, D3D11_TRACE_REGISTER *pRegister, D3D11_TRACE_VALUE *pValue);
    ENTRY_OF(ID3D11ShaderTrace, HRESULT, GetStep, UINT stepIndex, D3D11_TRACE_STEP *pTraceStep);
    ENTRY_OF(ID3D11ShaderTrace, HRESULT, GetWrittenRegister, UINT stepIndex, UINT writtenRegisterIndex, D3D11_TRACE_REGISTER *pRegister, D3D11_TRACE_VALUE *pValue);
    ENTRY_OF(ID3D11ShaderTrace, HRESULT, GetReadRegister, UINT stepIndex, UINT readRegisterIndex, D3D11_TRACE_REGISTER *pRegister, D3D11_TRACE_VALUE *pValue);
} ID3D11ShaderTraceVtbl;
DEFINE_GUID(IID_ID3D11ShaderTrace, 0x36b013e6, 0x2811, 0x4845, 0xba, 0xa7, 0xd6, 0x23, 0xfe, 0x0d, 0xf1, 0x04);
INTERFACE_TYPE(ID3D11ShaderTraceFactory);
typedef struct ID3D11ShaderTraceFactoryVtbl {
    IUnknownVtbl unknown;
    ENTRY_OF(ID3D11ShaderTraceFactory, HRESULT, CreateShaderTrace, IUnknown *pShader, D3D11_SHADER_TRACE_DESC *pTraceDesc, ID3D11ShaderTrace **ppShaderTrace);
} ID3D11ShaderTraceFactoryVtbl;
DEFINE_GUID(IID_ID3D11ShaderTraceFactory, 0x1fbad429, 0x66ab, 0x41cc, 0x96, 0x17, 0x66, 0x7a, 0xc1, 0x0e, 0x44, 0x59);
INTERFACE_TYPE(ID3D11RefTrackingOptions);
typedef struct ID3D11RefTrackingOptionsVtbl {
    IUnknownVtbl unknown;
    ENTRY_OF(ID3D11RefTrackingOptions, HRESULT, SetTrackingOptions, UINT uOptions);
} ID3D11RefTrackingOptionsVtbl;
DEFINE_GUID(IID_ID3D11RefTrackingOptions, 0x193dacdf, 0x0db2, 0x4c05, 0xa5, 0x5c, 0xef, 0x06, 0xca, 0xc5, 0x6f, 0xd9);
INTERFACE_TYPE(ID3D11RefDefaultTrackingOptions);
typedef struct ID3D11RefDefaultTrackingOptionsVtbl {
    IUnknownVtbl unknown;
    ENTRY_OF(ID3D11RefDefaultTrackingOptions, HRESULT, SetTrackingOptions, UINT ResourceTypeFlags, UINT Options);
} ID3D11RefDefaultTrackingOptionsVtbl;
DEFINE_GUID(IID_ID3D11RefDefaultTrackingOptions, 0x03916615, 0xc644, 0x418c, 0x9b, 0xf4, 0x75, 0xdb, 0x5b, 0xe6, 0x3c, 0xa0);
INTERFACE_TYPE(ID3D11TracingDevice);
typedef struct ID3D11TracingDeviceVtbl {
    IUnknownVtbl unknown;
    ENTRY_OF(ID3D11TracingDevice, HRESULT, SetShaderTrackingOptionsByType, UINT ResourceTypeFlags, UINT Options);
    ENTRY_OF(ID3D11TracingDevice, HRESULT, SetShaderTrackingOptions, IUnknown *pShader, UINT Options);
} ID3D11TracingDeviceVtbl;
DEFINE_GUID(IID_ID3D11TracingDevice, 0x1911c771, 0x1587, 0x413e, 0xa7, 0xe0, 0xfb, 0x26, 0xc3, 0xde, 0x02, 0x68);

typedef struct D3D11_VIDEO_DECODER_BUFFER_DESC2 {
    D3D11_VIDEO_DECODER_BUFFER_TYPE BufferType;
    UINT DataOffset;
    UINT DataSize;
    void *pIV;
    UINT IVSize;
    D3D11_VIDEO_DECODER_SUB_SAMPLE_MAPPING_BLOCK *pSubSampleMappingBlock;
    UINT SubSampleMappingCount;
    UINT cBlocksStripeEncrypted;
    UINT cBlocksStripeClear;
} D3D11_VIDEO_DECODER_BUFFER_DESC2;
INTERFACE_TYPE(ID3D11VideoDevice2);
typedef struct ID3D11VideoDevice2Vtbl {
    ID3D11VideoDevice1Vtbl video_device1;
    ENTRY_OF(ID3D11VideoDevice2, HRESULT, CheckFeatureSupport, D3D11_FEATURE_VIDEO Feature, void *pFeatureSupportData, UINT FeatureSupportDataSize);
    ENTRY_OF(ID3D11VideoDevice2, HRESULT, NegotiateCryptoSessionKeyExchangeMT, ID3D11CryptoSession *pCryptoSession, D3D11_CRYPTO_SESSION_KEY_EXCHANGE_FLAGS flags, UINT DataSize, void *pData);
} ID3D11VideoDevice2Vtbl;
DEFINE_GUID(IID_ID3D11VideoDevice2, 0x59c0cb01, 0x35f0, 0x4a70, 0x8f, 0x67, 0x87, 0x90, 0x5c, 0x90, 0x6a, 0x53);
INTERFACE_TYPE(ID3D11VideoContext3);
typedef struct ID3D11VideoContext3Vtbl {
    ID3D11VideoContext2Vtbl video_context2;
    ENTRY_OF(ID3D11VideoContext3, HRESULT, DecoderBeginFrame1, ID3D11VideoDecoder *pDecoder, ID3D11VideoDecoderOutputView *pView, UINT ContentKeySize, const void *pContentKey, UINT NumComponentHistograms, const UINT *pHistogramOffsets, ID3D11Buffer *const *ppHistogramBuffers);
    ENTRY_OF(ID3D11VideoContext3, HRESULT, SubmitDecoderBuffers2, ID3D11VideoDecoder *pDecoder, UINT NumBuffers, const D3D11_VIDEO_DECODER_BUFFER_DESC2 *pBufferDesc);
} ID3D11VideoContext3Vtbl;
DEFINE_GUID(IID_ID3D11VideoContext3, 0xa9e2faa0, 0xcb39, 0x418f, 0xa0, 0xb7, 0xd8, 0xaa, 0xd4, 0xde, 0x67, 0x2e);

/* The structures no method passes. */
typedef struct D3DVECTOR { FLOAT x, y, z; } D3DVECTOR;
typedef struct D3D11_AES_CTR_IV {
    UINT64 IV;
    UINT64 Count;
} D3D11_AES_CTR_IV;
typedef struct D3D11_FEATURE_DATA_DISPLAYABLE {
    BOOL DisplayableTexture;
    D3D11_SHARED_RESOURCE_TIER SharedResourceTier;
} D3D11_FEATURE_DATA_DISPLAYABLE;
typedef struct D3D11_FEATURE_DATA_VIDEO_DECODER_HISTOGRAM {
    D3D11_VIDEO_DECODER_DESC DecoderDesc;
    D3D11_VIDEO_DECODER_HISTOGRAM_COMPONENT_FLAGS Components;
    UINT BinCount;
    UINT CounterBitDepth;
} D3D11_FEATURE_DATA_VIDEO_DECODER_HISTOGRAM;
typedef struct D3D11_FUNCTION_DESC {
    UINT Version;
    LPCSTR Creator;
    UINT Flags;
    UINT ConstantBuffers;
    UINT BoundResources;
    UINT InstructionCount;
    UINT TempRegisterCount;
    UINT TempArrayCount;
    UINT DefCount;
    UINT DclCount;
    UINT TextureNormalInstructions;
    UINT TextureLoadInstructions;
    UINT TextureCompInstructions;
    UINT TextureBiasInstructions;
    UINT TextureGradientInstructions;
    UINT FloatInstructionCount;
    UINT IntInstructionCount;
    UINT UintInstructionCount;
    UINT StaticFlowControlCount;
    UINT DynamicFlowControlCount;
    UINT MacroInstructionCount;
    UINT ArrayInstructionCount;
    UINT MovInstructionCount;
    UINT MovcInstructionCount;
    UINT ConversionInstructionCount;
    UINT BitwiseInstructionCount;
    D3D_FEATURE_LEVEL MinFeatureLevel;
    UINT64 RequiredFeatureFlags;
    LPCSTR Name;
    INT FunctionParameterCount;
    BOOL HasReturn;
    BOOL Has10Level9VertexShader;
    BOOL Has10Level9PixelShader;
} D3D11_FUNCTION_DESC;
typedef struct D3D11_LIBRARY_DESC {
    LPCSTR Creator;
    UINT Flags;
    UINT FunctionCount;
} D3D11_LIBRARY_DESC;
typedef struct D3D11_PARAMETER_DESC {
    LPCSTR Name;
    LPCSTR SemanticName;
    D3D_SHADER_VARIABLE_TYPE Type;
    D3D_SHADER_VARIABLE_CLASS Class;
    UINT Rows;
    UINT Columns;
    D3D_INTERPOLATION_MODE InterpolationMode;
    D3D_PARAMETER_FLAGS Flags;
    UINT FirstInRegister;
    UINT FirstInComponent;
    UINT FirstOutRegister;
    UINT FirstOutComponent;
} D3D11_PARAMETER_DESC;
typedef struct _D3DMATRIX {
    union {
        struct { FLOAT _11, _12, _13, _14, _21, _22, _23, _24, _31, _32, _33, _34, _41, _42, _43, _44; };
        FLOAT m[4][4];
    };
} D3DMATRIX;
typedef struct DXGI_JPEG_DC_HUFFMAN_TABLE {
    BYTE CodeCounts[12];
    BYTE CodeValues[12];
} DXGI_JPEG_DC_HUFFMAN_TABLE;
typedef struct DXGI_JPEG_AC_HUFFMAN_TABLE {
    BYTE CodeCounts[16];
    BYTE CodeValues[162];
} DXGI_JPEG_AC_HUFFMAN_TABLE;
typedef struct DXGI_JPEG_QUANTIZATION_TABLE { BYTE Elements[64]; } DXGI_JPEG_QUANTIZATION_TABLE;
/* (Declared for C++ alone, without a typedef.) */
typedef struct D3D12_RT_FORMAT_ARRAY D3D12_RT_FORMAT_ARRAY;

#endif
