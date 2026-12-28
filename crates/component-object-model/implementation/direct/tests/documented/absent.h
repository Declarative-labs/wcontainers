/* What Direct3D 11 and DXGI declare and MinGW-w64's headers do not: each interface's entries and each structure's fields, written by hand in the
 * order Microsoft documents them (https://learn.microsoft.com/windows/win32/api, the pages of d3d11shadertracing.h, d3d11sdklayers.h, d3d11_4.h,
 * dxgi1_3.h, dxgi1_6.h and dxprogrammablecapture.h), and never read from what the generator writes.
 *
 * The pages list an interface's methods by their names alone, so that their order here is that of the metadata's own declaration, and give no
 * PixelPosition among the fields of D3D11_TRACE_STATS, which the metadata does. */
#ifndef ABSENT_H
#define ABSENT_H

#define ENTRY_OF(type, name, ...) type(STDMETHODCALLTYPE *name)(void *This, ##__VA_ARGS__)

HRESULT WINAPI DXGIDeclareAdapterRemovalSupport(void);
HRESULT WINAPI DXGIDisableVBlankVirtualization(void);

typedef struct IDXGraphicsAnalysisVtbl {
    IUnknownVtbl unknown;
    ENTRY_OF(void, BeginCapture);
    ENTRY_OF(void, EndCapture);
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
    INT Type;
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
    UINT PixelPosition[8];
    UINT64 PixelCoverageMask[4];
    UINT64 PixelDiscardedMask[4];
    UINT64 PixelCoverageMaskAfterShader[4];
    UINT64 PixelCoverageMaskAfterA2CSampleMask[4];
    UINT64 PixelCoverageMaskAfterA2CSampleMaskDepth[4];
    UINT64 PixelCoverageMaskAfterA2CSampleMaskDepthStencil[4];
    BOOL PSOutputsDepth;
    BOOL PSOutputsMask;
    INT GSInputPrimitive;
    BOOL GSInputsPrimitiveID;
    UINT8 HSOutputPatchConstantMask[32];
    UINT8 DSInputPatchConstantMask[32];
} D3D11_TRACE_STATS;
typedef struct D3D11_TRACE_VALUE {
    UINT Bits[4];
    UINT8 ValidMask;
} D3D11_TRACE_VALUE;
typedef struct D3D11_TRACE_REGISTER {
    INT RegType;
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

typedef struct ID3D11ShaderTraceVtbl {
    IUnknownVtbl unknown;
    ENTRY_OF(HRESULT, TraceReady, UINT64 *pTestCount);
    ENTRY_OF(void, ResetTrace);
    ENTRY_OF(HRESULT, GetTraceStats, D3D11_TRACE_STATS *pTraceStats);
    ENTRY_OF(HRESULT, PSSelectStamp, UINT stampIndex);
    ENTRY_OF(HRESULT, GetInitialRegisterContents, D3D11_TRACE_REGISTER *pRegister, D3D11_TRACE_VALUE *pValue);
    ENTRY_OF(HRESULT, GetStep, UINT stepIndex, D3D11_TRACE_STEP *pTraceStep);
    ENTRY_OF(HRESULT, GetWrittenRegister, UINT stepIndex, UINT writtenRegisterIndex, D3D11_TRACE_REGISTER *pRegister, D3D11_TRACE_VALUE *pValue);
    ENTRY_OF(HRESULT, GetReadRegister, UINT stepIndex, UINT readRegisterIndex, D3D11_TRACE_REGISTER *pRegister, D3D11_TRACE_VALUE *pValue);
} ID3D11ShaderTraceVtbl;
DEFINE_GUID(IID_ID3D11ShaderTrace, 0x36b013e6, 0x2811, 0x4845, 0xba, 0xa7, 0xd6, 0x23, 0xfe, 0x0d, 0xf1, 0x04);
typedef struct ID3D11ShaderTraceFactoryVtbl {
    IUnknownVtbl unknown;
    ENTRY_OF(HRESULT, CreateShaderTrace, IUnknown *pShader, D3D11_SHADER_TRACE_DESC *pTraceDesc, void **ppShaderTrace);
} ID3D11ShaderTraceFactoryVtbl;
DEFINE_GUID(IID_ID3D11ShaderTraceFactory, 0x1fbad429, 0x66ab, 0x41cc, 0x96, 0x17, 0x66, 0x7a, 0xc1, 0x0e, 0x44, 0x59);
typedef struct ID3D11RefTrackingOptionsVtbl {
    IUnknownVtbl unknown;
    ENTRY_OF(HRESULT, SetTrackingOptions, UINT uOptions);
} ID3D11RefTrackingOptionsVtbl;
DEFINE_GUID(IID_ID3D11RefTrackingOptions, 0x193dacdf, 0x0db2, 0x4c05, 0xa5, 0x5c, 0xef, 0x06, 0xca, 0xc5, 0x6f, 0xd9);
typedef struct ID3D11RefDefaultTrackingOptionsVtbl {
    IUnknownVtbl unknown;
    ENTRY_OF(HRESULT, SetTrackingOptions, UINT ResourceTypeFlags, UINT Options);
} ID3D11RefDefaultTrackingOptionsVtbl;
DEFINE_GUID(IID_ID3D11RefDefaultTrackingOptions, 0x03916615, 0xc644, 0x418c, 0x9b, 0xf4, 0x75, 0xdb, 0x5b, 0xe6, 0x3c, 0xa0);
typedef struct ID3D11TracingDeviceVtbl {
    IUnknownVtbl unknown;
    ENTRY_OF(HRESULT, SetShaderTrackingOptionsByType, UINT ResourceTypeFlags, UINT Options);
    ENTRY_OF(HRESULT, SetShaderTrackingOptions, IUnknown *pShader, UINT Options);
} ID3D11TracingDeviceVtbl;
DEFINE_GUID(IID_ID3D11TracingDevice, 0x1911c771, 0x1587, 0x413e, 0xa7, 0xe0, 0xfb, 0x26, 0xc3, 0xde, 0x02, 0x68);

typedef struct D3D11_VIDEO_DECODER_BUFFER_DESC2 {
    INT BufferType;
    UINT DataOffset;
    UINT DataSize;
    void *pIV;
    UINT IVSize;
    D3D11_VIDEO_DECODER_SUB_SAMPLE_MAPPING_BLOCK *pSubSampleMappingBlock;
    UINT SubSampleMappingCount;
    UINT cBlocksStripeEncrypted;
    UINT cBlocksStripeClear;
} D3D11_VIDEO_DECODER_BUFFER_DESC2;
typedef struct ID3D11VideoDevice2Vtbl {
    ID3D11VideoDevice1Vtbl video_device1;
    ENTRY_OF(HRESULT, CheckFeatureSupport, INT Feature, void *pFeatureSupportData, UINT FeatureSupportDataSize);
    ENTRY_OF(HRESULT, NegotiateCryptoSessionKeyExchangeMT, ID3D11CryptoSession *pCryptoSession, INT flags, UINT DataSize, void *pData);
} ID3D11VideoDevice2Vtbl;
DEFINE_GUID(IID_ID3D11VideoDevice2, 0x59c0cb01, 0x35f0, 0x4a70, 0x8f, 0x67, 0x87, 0x90, 0x5c, 0x90, 0x6a, 0x53);
typedef struct ID3D11VideoContext3Vtbl {
    ID3D11VideoContext2Vtbl video_context2;
    ENTRY_OF(HRESULT, DecoderBeginFrame1, ID3D11VideoDecoder *pDecoder, ID3D11VideoDecoderOutputView *pView, UINT ContentKeySize, const void *pContentKey, UINT NumComponentHistograms, const UINT *pHistogramOffsets, ID3D11Buffer *const *ppHistogramBuffers);
    ENTRY_OF(HRESULT, SubmitDecoderBuffers2, ID3D11VideoDecoder *pDecoder, UINT NumBuffers, const D3D11_VIDEO_DECODER_BUFFER_DESC2 *pBufferDesc);
} ID3D11VideoContext3Vtbl;
DEFINE_GUID(IID_ID3D11VideoContext3, 0xa9e2faa0, 0xcb39, 0x418f, 0xa0, 0xb7, 0xd8, 0xaa, 0xd4, 0xde, 0x67, 0x2e);

#endif
