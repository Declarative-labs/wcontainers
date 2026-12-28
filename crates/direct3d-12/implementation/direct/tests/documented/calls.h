/* Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
 *
 * What stands between the glues for each method of direct3d-12: every argument and every field by its documented name (src/glue_between.rs). */
#ifndef CALLS_DIRECT3D_12
#define CALLS_DIRECT3D_12

static const void *exports_direct3d_12[1];

#ifndef READS_D3D12_COMMAND_QUEUE_DESC
#define READS_D3D12_COMMAND_QUEUE_DESC
static void read_D3D12_COMMAND_QUEUE_DESC(const D3D12_COMMAND_QUEUE_DESC *of) {
    VALUE("Type", note_signed(of->Type));
    VALUE("Priority", note_signed(of->Priority));
    VALUE("Flags", note_signed(of->Flags));
    VALUE("NodeMask", note_unsigned(of->NodeMask));
}
#endif

#ifndef READS_D3D12_SHADER_BYTECODE
#define READS_D3D12_SHADER_BYTECODE
static void read_D3D12_SHADER_BYTECODE(const D3D12_SHADER_BYTECODE *of) {
    VALUE("pShaderBytecode", note_memory(of->pShaderBytecode));
    VALUE("BytecodeLength", note_unsigned(of->BytecodeLength));
}
#endif

#ifndef READS_D3D12_SO_DECLARATION_ENTRY
#define READS_D3D12_SO_DECLARATION_ENTRY
static void read_D3D12_SO_DECLARATION_ENTRY(const D3D12_SO_DECLARATION_ENTRY *of) {
    VALUE("Stream", note_unsigned(of->Stream));
    VALUE("SemanticName", note_text(of->SemanticName));
    VALUE("SemanticIndex", note_unsigned(of->SemanticIndex));
    VALUE("StartComponent", note_unsigned(of->StartComponent));
    VALUE("ComponentCount", note_unsigned(of->ComponentCount));
    VALUE("OutputSlot", note_unsigned(of->OutputSlot));
}
#endif

#ifndef READS_D3D12_STREAM_OUTPUT_DESC
#define READS_D3D12_STREAM_OUTPUT_DESC
static void read_D3D12_STREAM_OUTPUT_DESC(const D3D12_STREAM_OUTPUT_DESC *of) {
    EACH("pSODeclaration", of->pSODeclaration, of->NumEntries, read_D3D12_SO_DECLARATION_ENTRY(&((const D3D12_SO_DECLARATION_ENTRY *)of->pSODeclaration)[at]));
    VALUE("NumEntries", note_unsigned(of->NumEntries));
    EACH("pBufferStrides", of->pBufferStrides, of->NumStrides, note_unsigned(((const uint32_t *)of->pBufferStrides)[at]));
    VALUE("NumStrides", note_unsigned(of->NumStrides));
    VALUE("RasterizedStream", note_unsigned(of->RasterizedStream));
}
#endif

#ifndef READS_D3D12_RENDER_TARGET_BLEND_DESC
#define READS_D3D12_RENDER_TARGET_BLEND_DESC
static void read_D3D12_RENDER_TARGET_BLEND_DESC(const D3D12_RENDER_TARGET_BLEND_DESC *of) {
    VALUE("BlendEnable", note_signed(of->BlendEnable));
    VALUE("LogicOpEnable", note_signed(of->LogicOpEnable));
    VALUE("SrcBlend", note_signed(of->SrcBlend));
    VALUE("DestBlend", note_signed(of->DestBlend));
    VALUE("BlendOp", note_signed(of->BlendOp));
    VALUE("SrcBlendAlpha", note_signed(of->SrcBlendAlpha));
    VALUE("DestBlendAlpha", note_signed(of->DestBlendAlpha));
    VALUE("BlendOpAlpha", note_signed(of->BlendOpAlpha));
    VALUE("LogicOp", note_signed(of->LogicOp));
    VALUE("RenderTargetWriteMask", note_unsigned(of->RenderTargetWriteMask));
}
#endif

#ifndef READS_D3D12_BLEND_DESC
#define READS_D3D12_BLEND_DESC
static void read_D3D12_BLEND_DESC(const D3D12_BLEND_DESC *of) {
    VALUE("AlphaToCoverageEnable", note_signed(of->AlphaToCoverageEnable));
    VALUE("IndependentBlendEnable", note_signed(of->IndependentBlendEnable));
    EACH("RenderTarget", of->RenderTarget, 8, read_D3D12_RENDER_TARGET_BLEND_DESC(&of->RenderTarget[at]));
}
#endif

#ifndef READS_D3D12_RASTERIZER_DESC
#define READS_D3D12_RASTERIZER_DESC
static void read_D3D12_RASTERIZER_DESC(const D3D12_RASTERIZER_DESC *of) {
    VALUE("FillMode", note_signed(of->FillMode));
    VALUE("CullMode", note_signed(of->CullMode));
    VALUE("FrontCounterClockwise", note_signed(of->FrontCounterClockwise));
    VALUE("DepthBias", note_signed(of->DepthBias));
    VALUE("DepthBiasClamp", note_float(of->DepthBiasClamp));
    VALUE("SlopeScaledDepthBias", note_float(of->SlopeScaledDepthBias));
    VALUE("DepthClipEnable", note_signed(of->DepthClipEnable));
    VALUE("MultisampleEnable", note_signed(of->MultisampleEnable));
    VALUE("AntialiasedLineEnable", note_signed(of->AntialiasedLineEnable));
    VALUE("ForcedSampleCount", note_unsigned(of->ForcedSampleCount));
    VALUE("ConservativeRaster", note_signed(of->ConservativeRaster));
}
#endif

#ifndef READS_D3D12_DEPTH_STENCILOP_DESC
#define READS_D3D12_DEPTH_STENCILOP_DESC
static void read_D3D12_DEPTH_STENCILOP_DESC(const D3D12_DEPTH_STENCILOP_DESC *of) {
    VALUE("StencilFailOp", note_signed(of->StencilFailOp));
    VALUE("StencilDepthFailOp", note_signed(of->StencilDepthFailOp));
    VALUE("StencilPassOp", note_signed(of->StencilPassOp));
    VALUE("StencilFunc", note_signed(of->StencilFunc));
}
#endif

#ifndef READS_D3D12_DEPTH_STENCIL_DESC
#define READS_D3D12_DEPTH_STENCIL_DESC
static void read_D3D12_DEPTH_STENCIL_DESC(const D3D12_DEPTH_STENCIL_DESC *of) {
    VALUE("DepthEnable", note_signed(of->DepthEnable));
    VALUE("DepthWriteMask", note_signed(of->DepthWriteMask));
    VALUE("DepthFunc", note_signed(of->DepthFunc));
    VALUE("StencilEnable", note_signed(of->StencilEnable));
    VALUE("StencilReadMask", note_unsigned(of->StencilReadMask));
    VALUE("StencilWriteMask", note_unsigned(of->StencilWriteMask));
    VALUE("FrontFace", read_D3D12_DEPTH_STENCILOP_DESC(&of->FrontFace));
    VALUE("BackFace", read_D3D12_DEPTH_STENCILOP_DESC(&of->BackFace));
}
#endif

#ifndef READS_D3D12_INPUT_ELEMENT_DESC
#define READS_D3D12_INPUT_ELEMENT_DESC
static void read_D3D12_INPUT_ELEMENT_DESC(const D3D12_INPUT_ELEMENT_DESC *of) {
    VALUE("SemanticName", note_text(of->SemanticName));
    VALUE("SemanticIndex", note_unsigned(of->SemanticIndex));
    VALUE("Format", note_signed(of->Format));
    VALUE("InputSlot", note_unsigned(of->InputSlot));
    VALUE("AlignedByteOffset", note_unsigned(of->AlignedByteOffset));
    VALUE("InputSlotClass", note_signed(of->InputSlotClass));
    VALUE("InstanceDataStepRate", note_unsigned(of->InstanceDataStepRate));
}
#endif

#ifndef READS_D3D12_INPUT_LAYOUT_DESC
#define READS_D3D12_INPUT_LAYOUT_DESC
static void read_D3D12_INPUT_LAYOUT_DESC(const D3D12_INPUT_LAYOUT_DESC *of) {
    EACH("pInputElementDescs", of->pInputElementDescs, of->NumElements, read_D3D12_INPUT_ELEMENT_DESC(&((const D3D12_INPUT_ELEMENT_DESC *)of->pInputElementDescs)[at]));
    VALUE("NumElements", note_unsigned(of->NumElements));
}
#endif

#ifndef READS_DXGI_SAMPLE_DESC
#define READS_DXGI_SAMPLE_DESC
static void read_DXGI_SAMPLE_DESC(const DXGI_SAMPLE_DESC *of) {
    VALUE("Count", note_unsigned(of->Count));
    VALUE("Quality", note_unsigned(of->Quality));
}
#endif

#ifndef READS_D3D12_CACHED_PIPELINE_STATE
#define READS_D3D12_CACHED_PIPELINE_STATE
static void read_D3D12_CACHED_PIPELINE_STATE(const D3D12_CACHED_PIPELINE_STATE *of) {
    VALUE("pCachedBlob", note_memory(of->pCachedBlob));
    VALUE("CachedBlobSizeInBytes", note_unsigned(of->CachedBlobSizeInBytes));
}
#endif

#ifndef READS_D3D12_GRAPHICS_PIPELINE_STATE_DESC
#define READS_D3D12_GRAPHICS_PIPELINE_STATE_DESC
static void read_D3D12_GRAPHICS_PIPELINE_STATE_DESC(const D3D12_GRAPHICS_PIPELINE_STATE_DESC *of) {
    VALUE("pRootSignature", note_object(of->pRootSignature));
    VALUE("VS", read_D3D12_SHADER_BYTECODE(&of->VS));
    VALUE("PS", read_D3D12_SHADER_BYTECODE(&of->PS));
    VALUE("DS", read_D3D12_SHADER_BYTECODE(&of->DS));
    VALUE("HS", read_D3D12_SHADER_BYTECODE(&of->HS));
    VALUE("GS", read_D3D12_SHADER_BYTECODE(&of->GS));
    VALUE("StreamOutput", read_D3D12_STREAM_OUTPUT_DESC(&of->StreamOutput));
    VALUE("BlendState", read_D3D12_BLEND_DESC(&of->BlendState));
    VALUE("SampleMask", note_unsigned(of->SampleMask));
    VALUE("RasterizerState", read_D3D12_RASTERIZER_DESC(&of->RasterizerState));
    VALUE("DepthStencilState", read_D3D12_DEPTH_STENCIL_DESC(&of->DepthStencilState));
    VALUE("InputLayout", read_D3D12_INPUT_LAYOUT_DESC(&of->InputLayout));
    VALUE("IBStripCutValue", note_signed(of->IBStripCutValue));
    VALUE("PrimitiveTopologyType", note_signed(of->PrimitiveTopologyType));
    VALUE("NumRenderTargets", note_unsigned(of->NumRenderTargets));
    EACH("RTVFormats", of->RTVFormats, 8, note_signed(of->RTVFormats[at]));
    VALUE("DSVFormat", note_signed(of->DSVFormat));
    VALUE("SampleDesc", read_DXGI_SAMPLE_DESC(&of->SampleDesc));
    VALUE("NodeMask", note_unsigned(of->NodeMask));
    VALUE("CachedPSO", read_D3D12_CACHED_PIPELINE_STATE(&of->CachedPSO));
    VALUE("Flags", note_signed(of->Flags));
}
#endif

#ifndef READS_D3D12_COMPUTE_PIPELINE_STATE_DESC
#define READS_D3D12_COMPUTE_PIPELINE_STATE_DESC
static void read_D3D12_COMPUTE_PIPELINE_STATE_DESC(const D3D12_COMPUTE_PIPELINE_STATE_DESC *of) {
    VALUE("pRootSignature", note_object(of->pRootSignature));
    VALUE("CS", read_D3D12_SHADER_BYTECODE(&of->CS));
    VALUE("NodeMask", note_unsigned(of->NodeMask));
    VALUE("CachedPSO", read_D3D12_CACHED_PIPELINE_STATE(&of->CachedPSO));
    VALUE("Flags", note_signed(of->Flags));
}
#endif

#ifndef READS_D3D12_DESCRIPTOR_HEAP_DESC
#define READS_D3D12_DESCRIPTOR_HEAP_DESC
static void read_D3D12_DESCRIPTOR_HEAP_DESC(const D3D12_DESCRIPTOR_HEAP_DESC *of) {
    VALUE("Type", note_signed(of->Type));
    VALUE("NumDescriptors", note_unsigned(of->NumDescriptors));
    VALUE("Flags", note_signed(of->Flags));
    VALUE("NodeMask", note_unsigned(of->NodeMask));
}
#endif

#ifndef READS_D3D12_BUFFER_SRV
#define READS_D3D12_BUFFER_SRV
static void read_D3D12_BUFFER_SRV(const D3D12_BUFFER_SRV *of) {
    VALUE("FirstElement", note_unsigned(of->FirstElement));
    VALUE("NumElements", note_unsigned(of->NumElements));
    VALUE("StructureByteStride", note_unsigned(of->StructureByteStride));
    VALUE("Flags", note_signed(of->Flags));
}
#endif

#ifndef READS_D3D12_TEX1D_SRV
#define READS_D3D12_TEX1D_SRV
static void read_D3D12_TEX1D_SRV(const D3D12_TEX1D_SRV *of) {
    VALUE("MostDetailedMip", note_unsigned(of->MostDetailedMip));
    VALUE("MipLevels", note_unsigned(of->MipLevels));
    VALUE("ResourceMinLODClamp", note_float(of->ResourceMinLODClamp));
}
#endif

#ifndef READS_D3D12_TEX1D_ARRAY_SRV
#define READS_D3D12_TEX1D_ARRAY_SRV
static void read_D3D12_TEX1D_ARRAY_SRV(const D3D12_TEX1D_ARRAY_SRV *of) {
    VALUE("MostDetailedMip", note_unsigned(of->MostDetailedMip));
    VALUE("MipLevels", note_unsigned(of->MipLevels));
    VALUE("FirstArraySlice", note_unsigned(of->FirstArraySlice));
    VALUE("ArraySize", note_unsigned(of->ArraySize));
    VALUE("ResourceMinLODClamp", note_float(of->ResourceMinLODClamp));
}
#endif

#ifndef READS_D3D12_TEX2D_SRV
#define READS_D3D12_TEX2D_SRV
static void read_D3D12_TEX2D_SRV(const D3D12_TEX2D_SRV *of) {
    VALUE("MostDetailedMip", note_unsigned(of->MostDetailedMip));
    VALUE("MipLevels", note_unsigned(of->MipLevels));
    VALUE("PlaneSlice", note_unsigned(of->PlaneSlice));
    VALUE("ResourceMinLODClamp", note_float(of->ResourceMinLODClamp));
}
#endif

#ifndef READS_D3D12_TEX2D_ARRAY_SRV
#define READS_D3D12_TEX2D_ARRAY_SRV
static void read_D3D12_TEX2D_ARRAY_SRV(const D3D12_TEX2D_ARRAY_SRV *of) {
    VALUE("MostDetailedMip", note_unsigned(of->MostDetailedMip));
    VALUE("MipLevels", note_unsigned(of->MipLevels));
    VALUE("FirstArraySlice", note_unsigned(of->FirstArraySlice));
    VALUE("ArraySize", note_unsigned(of->ArraySize));
    VALUE("PlaneSlice", note_unsigned(of->PlaneSlice));
    VALUE("ResourceMinLODClamp", note_float(of->ResourceMinLODClamp));
}
#endif

#ifndef READS_D3D12_TEX2DMS_SRV
#define READS_D3D12_TEX2DMS_SRV
static void read_D3D12_TEX2DMS_SRV(const D3D12_TEX2DMS_SRV *of) {
    VALUE("UnusedField_NothingToDefine", note_unsigned(of->UnusedField_NothingToDefine));
}
#endif

#ifndef READS_D3D12_TEX2DMS_ARRAY_SRV
#define READS_D3D12_TEX2DMS_ARRAY_SRV
static void read_D3D12_TEX2DMS_ARRAY_SRV(const D3D12_TEX2DMS_ARRAY_SRV *of) {
    VALUE("FirstArraySlice", note_unsigned(of->FirstArraySlice));
    VALUE("ArraySize", note_unsigned(of->ArraySize));
}
#endif

#ifndef READS_D3D12_TEX3D_SRV
#define READS_D3D12_TEX3D_SRV
static void read_D3D12_TEX3D_SRV(const D3D12_TEX3D_SRV *of) {
    VALUE("MostDetailedMip", note_unsigned(of->MostDetailedMip));
    VALUE("MipLevels", note_unsigned(of->MipLevels));
    VALUE("ResourceMinLODClamp", note_float(of->ResourceMinLODClamp));
}
#endif

#ifndef READS_D3D12_TEXCUBE_SRV
#define READS_D3D12_TEXCUBE_SRV
static void read_D3D12_TEXCUBE_SRV(const D3D12_TEXCUBE_SRV *of) {
    VALUE("MostDetailedMip", note_unsigned(of->MostDetailedMip));
    VALUE("MipLevels", note_unsigned(of->MipLevels));
    VALUE("ResourceMinLODClamp", note_float(of->ResourceMinLODClamp));
}
#endif

#ifndef READS_D3D12_TEXCUBE_ARRAY_SRV
#define READS_D3D12_TEXCUBE_ARRAY_SRV
static void read_D3D12_TEXCUBE_ARRAY_SRV(const D3D12_TEXCUBE_ARRAY_SRV *of) {
    VALUE("MostDetailedMip", note_unsigned(of->MostDetailedMip));
    VALUE("MipLevels", note_unsigned(of->MipLevels));
    VALUE("First2DArrayFace", note_unsigned(of->First2DArrayFace));
    VALUE("NumCubes", note_unsigned(of->NumCubes));
    VALUE("ResourceMinLODClamp", note_float(of->ResourceMinLODClamp));
}
#endif

#ifndef READS_D3D12_RAYTRACING_ACCELERATION_STRUCTURE_SRV
#define READS_D3D12_RAYTRACING_ACCELERATION_STRUCTURE_SRV
static void read_D3D12_RAYTRACING_ACCELERATION_STRUCTURE_SRV(const D3D12_RAYTRACING_ACCELERATION_STRUCTURE_SRV *of) {
    VALUE("Location", note_unsigned(of->Location));
}
#endif

#ifndef READS_D3D12_SHADER_RESOURCE_VIEW_DESC
#define READS_D3D12_SHADER_RESOURCE_VIEW_DESC
static void read_D3D12_SHADER_RESOURCE_VIEW_DESC(const D3D12_SHADER_RESOURCE_VIEW_DESC *of) {
    VALUE("Format", note_signed(of->Format));
    VALUE("ViewDimension", note_signed(of->ViewDimension));
    VALUE("Shader4ComponentMapping", note_unsigned(of->Shader4ComponentMapping));
    VALUE("|Buffer", read_D3D12_BUFFER_SRV(&of->Buffer));
    VALUE("|Texture1D", read_D3D12_TEX1D_SRV(&of->Texture1D));
    VALUE("|Texture1DArray", read_D3D12_TEX1D_ARRAY_SRV(&of->Texture1DArray));
    VALUE("|Texture2D", read_D3D12_TEX2D_SRV(&of->Texture2D));
    VALUE("|Texture2DArray", read_D3D12_TEX2D_ARRAY_SRV(&of->Texture2DArray));
    VALUE("|Texture2DMS", read_D3D12_TEX2DMS_SRV(&of->Texture2DMS));
    VALUE("|Texture2DMSArray", read_D3D12_TEX2DMS_ARRAY_SRV(&of->Texture2DMSArray));
    VALUE("|Texture3D", read_D3D12_TEX3D_SRV(&of->Texture3D));
    VALUE("|TextureCube", read_D3D12_TEXCUBE_SRV(&of->TextureCube));
    VALUE("|TextureCubeArray", read_D3D12_TEXCUBE_ARRAY_SRV(&of->TextureCubeArray));
    VALUE("|RaytracingAccelerationStructure", read_D3D12_RAYTRACING_ACCELERATION_STRUCTURE_SRV(&of->RaytracingAccelerationStructure));
}
#endif

#ifndef READS_D3D12_CPU_DESCRIPTOR_HANDLE
#define READS_D3D12_CPU_DESCRIPTOR_HANDLE
static void read_D3D12_CPU_DESCRIPTOR_HANDLE(const D3D12_CPU_DESCRIPTOR_HANDLE *of) {
    VALUE("ptr", note_unsigned(of->ptr));
}
#endif

#ifndef READS_D3D12_BUFFER_RTV
#define READS_D3D12_BUFFER_RTV
static void read_D3D12_BUFFER_RTV(const D3D12_BUFFER_RTV *of) {
    VALUE("FirstElement", note_unsigned(of->FirstElement));
    VALUE("NumElements", note_unsigned(of->NumElements));
}
#endif

#ifndef READS_D3D12_TEX1D_RTV
#define READS_D3D12_TEX1D_RTV
static void read_D3D12_TEX1D_RTV(const D3D12_TEX1D_RTV *of) {
    VALUE("MipSlice", note_unsigned(of->MipSlice));
}
#endif

#ifndef READS_D3D12_TEX1D_ARRAY_RTV
#define READS_D3D12_TEX1D_ARRAY_RTV
static void read_D3D12_TEX1D_ARRAY_RTV(const D3D12_TEX1D_ARRAY_RTV *of) {
    VALUE("MipSlice", note_unsigned(of->MipSlice));
    VALUE("FirstArraySlice", note_unsigned(of->FirstArraySlice));
    VALUE("ArraySize", note_unsigned(of->ArraySize));
}
#endif

#ifndef READS_D3D12_TEX2D_RTV
#define READS_D3D12_TEX2D_RTV
static void read_D3D12_TEX2D_RTV(const D3D12_TEX2D_RTV *of) {
    VALUE("MipSlice", note_unsigned(of->MipSlice));
    VALUE("PlaneSlice", note_unsigned(of->PlaneSlice));
}
#endif

#ifndef READS_D3D12_TEX2D_ARRAY_RTV
#define READS_D3D12_TEX2D_ARRAY_RTV
static void read_D3D12_TEX2D_ARRAY_RTV(const D3D12_TEX2D_ARRAY_RTV *of) {
    VALUE("MipSlice", note_unsigned(of->MipSlice));
    VALUE("FirstArraySlice", note_unsigned(of->FirstArraySlice));
    VALUE("ArraySize", note_unsigned(of->ArraySize));
    VALUE("PlaneSlice", note_unsigned(of->PlaneSlice));
}
#endif

#ifndef READS_D3D12_TEX2DMS_RTV
#define READS_D3D12_TEX2DMS_RTV
static void read_D3D12_TEX2DMS_RTV(const D3D12_TEX2DMS_RTV *of) {
    VALUE("UnusedField_NothingToDefine", note_unsigned(of->UnusedField_NothingToDefine));
}
#endif

#ifndef READS_D3D12_TEX2DMS_ARRAY_RTV
#define READS_D3D12_TEX2DMS_ARRAY_RTV
static void read_D3D12_TEX2DMS_ARRAY_RTV(const D3D12_TEX2DMS_ARRAY_RTV *of) {
    VALUE("FirstArraySlice", note_unsigned(of->FirstArraySlice));
    VALUE("ArraySize", note_unsigned(of->ArraySize));
}
#endif

#ifndef READS_D3D12_TEX3D_RTV
#define READS_D3D12_TEX3D_RTV
static void read_D3D12_TEX3D_RTV(const D3D12_TEX3D_RTV *of) {
    VALUE("MipSlice", note_unsigned(of->MipSlice));
    VALUE("FirstWSlice", note_unsigned(of->FirstWSlice));
    VALUE("WSize", note_unsigned(of->WSize));
}
#endif

#ifndef READS_D3D12_RENDER_TARGET_VIEW_DESC
#define READS_D3D12_RENDER_TARGET_VIEW_DESC
static void read_D3D12_RENDER_TARGET_VIEW_DESC(const D3D12_RENDER_TARGET_VIEW_DESC *of) {
    VALUE("Format", note_signed(of->Format));
    VALUE("ViewDimension", note_signed(of->ViewDimension));
    VALUE("|Buffer", read_D3D12_BUFFER_RTV(&of->Buffer));
    VALUE("|Texture1D", read_D3D12_TEX1D_RTV(&of->Texture1D));
    VALUE("|Texture1DArray", read_D3D12_TEX1D_ARRAY_RTV(&of->Texture1DArray));
    VALUE("|Texture2D", read_D3D12_TEX2D_RTV(&of->Texture2D));
    VALUE("|Texture2DArray", read_D3D12_TEX2D_ARRAY_RTV(&of->Texture2DArray));
    VALUE("|Texture2DMS", read_D3D12_TEX2DMS_RTV(&of->Texture2DMS));
    VALUE("|Texture2DMSArray", read_D3D12_TEX2DMS_ARRAY_RTV(&of->Texture2DMSArray));
    VALUE("|Texture3D", read_D3D12_TEX3D_RTV(&of->Texture3D));
}
#endif

#ifndef READS_D3D12_HEAP_PROPERTIES
#define READS_D3D12_HEAP_PROPERTIES
static void read_D3D12_HEAP_PROPERTIES(const D3D12_HEAP_PROPERTIES *of) {
    VALUE("Type", note_signed(of->Type));
    VALUE("CPUPageProperty", note_signed(of->CPUPageProperty));
    VALUE("MemoryPoolPreference", note_signed(of->MemoryPoolPreference));
    VALUE("CreationNodeMask", note_unsigned(of->CreationNodeMask));
    VALUE("VisibleNodeMask", note_unsigned(of->VisibleNodeMask));
}
#endif

#ifndef READS_D3D12_RESOURCE_DESC
#define READS_D3D12_RESOURCE_DESC
static void read_D3D12_RESOURCE_DESC(const D3D12_RESOURCE_DESC *of) {
    VALUE("Dimension", note_signed(of->Dimension));
    VALUE("Alignment", note_unsigned(of->Alignment));
    VALUE("Width", note_unsigned(of->Width));
    VALUE("Height", note_unsigned(of->Height));
    VALUE("DepthOrArraySize", note_unsigned(of->DepthOrArraySize));
    VALUE("MipLevels", note_unsigned(of->MipLevels));
    VALUE("Format", note_signed(of->Format));
    VALUE("SampleDesc", read_DXGI_SAMPLE_DESC(&of->SampleDesc));
    VALUE("Layout", note_signed(of->Layout));
    VALUE("Flags", note_signed(of->Flags));
}
#endif

#ifndef READS_D3D12_DEPTH_STENCIL_VALUE
#define READS_D3D12_DEPTH_STENCIL_VALUE
static void read_D3D12_DEPTH_STENCIL_VALUE(const D3D12_DEPTH_STENCIL_VALUE *of) {
    VALUE("Depth", note_float(of->Depth));
    VALUE("Stencil", note_unsigned(of->Stencil));
}
#endif

#ifndef READS_D3D12_CLEAR_VALUE
#define READS_D3D12_CLEAR_VALUE
static void read_D3D12_CLEAR_VALUE(const D3D12_CLEAR_VALUE *of) {
    VALUE("Format", note_signed(of->Format));
    EACH("|Color", of->Color, 4, note_float(of->Color[at]));
    VALUE("|DepthStencil", read_D3D12_DEPTH_STENCIL_VALUE(&of->DepthStencil));
}
#endif

#ifndef READS_D3D12_SUBRESOURCE_FOOTPRINT
#define READS_D3D12_SUBRESOURCE_FOOTPRINT
static void read_D3D12_SUBRESOURCE_FOOTPRINT(const D3D12_SUBRESOURCE_FOOTPRINT *of) {
    VALUE("Format", note_signed(of->Format));
    VALUE("Width", note_unsigned(of->Width));
    VALUE("Height", note_unsigned(of->Height));
    VALUE("Depth", note_unsigned(of->Depth));
    VALUE("RowPitch", note_unsigned(of->RowPitch));
}
#endif

#ifndef READS_D3D12_PLACED_SUBRESOURCE_FOOTPRINT
#define READS_D3D12_PLACED_SUBRESOURCE_FOOTPRINT
static void read_D3D12_PLACED_SUBRESOURCE_FOOTPRINT(const D3D12_PLACED_SUBRESOURCE_FOOTPRINT *of) {
    VALUE("Offset", note_unsigned(of->Offset));
    VALUE("Footprint", read_D3D12_SUBRESOURCE_FOOTPRINT(&of->Footprint));
}
#endif

#ifndef READS_D3D12_QUERY_HEAP_DESC
#define READS_D3D12_QUERY_HEAP_DESC
static void read_D3D12_QUERY_HEAP_DESC(const D3D12_QUERY_HEAP_DESC *of) {
    VALUE("Type", note_signed(of->Type));
    VALUE("Count", note_unsigned(of->Count));
    VALUE("NodeMask", note_unsigned(of->NodeMask));
}
#endif

#ifndef READS_D3D12_TEXTURE_COPY_LOCATION
#define READS_D3D12_TEXTURE_COPY_LOCATION
static void read_D3D12_TEXTURE_COPY_LOCATION(const D3D12_TEXTURE_COPY_LOCATION *of) {
    VALUE("pResource", note_object(of->pResource));
    VALUE("Type", note_signed(of->Type));
    VALUE("|PlacedFootprint", read_D3D12_PLACED_SUBRESOURCE_FOOTPRINT(&of->PlacedFootprint));
    VALUE("|SubresourceIndex", note_unsigned(of->SubresourceIndex));
}
#endif

#ifndef READS_D3D12_BOX
#define READS_D3D12_BOX
static void read_D3D12_BOX(const D3D12_BOX *of) {
    VALUE("left", note_unsigned(of->left));
    VALUE("top", note_unsigned(of->top));
    VALUE("front", note_unsigned(of->front));
    VALUE("right", note_unsigned(of->right));
    VALUE("bottom", note_unsigned(of->bottom));
    VALUE("back", note_unsigned(of->back));
}
#endif

#ifndef READS_D3D12_RESOURCE_TRANSITION_BARRIER
#define READS_D3D12_RESOURCE_TRANSITION_BARRIER
static void read_D3D12_RESOURCE_TRANSITION_BARRIER(const D3D12_RESOURCE_TRANSITION_BARRIER *of) {
    VALUE("pResource", note_object(of->pResource));
    VALUE("Subresource", note_unsigned(of->Subresource));
    VALUE("StateBefore", note_signed(of->StateBefore));
    VALUE("StateAfter", note_signed(of->StateAfter));
}
#endif

#ifndef READS_D3D12_RESOURCE_ALIASING_BARRIER
#define READS_D3D12_RESOURCE_ALIASING_BARRIER
static void read_D3D12_RESOURCE_ALIASING_BARRIER(const D3D12_RESOURCE_ALIASING_BARRIER *of) {
    VALUE("pResourceBefore", note_object(of->pResourceBefore));
    VALUE("pResourceAfter", note_object(of->pResourceAfter));
}
#endif

#ifndef READS_D3D12_RESOURCE_UAV_BARRIER
#define READS_D3D12_RESOURCE_UAV_BARRIER
static void read_D3D12_RESOURCE_UAV_BARRIER(const D3D12_RESOURCE_UAV_BARRIER *of) {
    VALUE("pResource", note_object(of->pResource));
}
#endif

#ifndef READS_D3D12_RESOURCE_BARRIER
#define READS_D3D12_RESOURCE_BARRIER
static void read_D3D12_RESOURCE_BARRIER(const D3D12_RESOURCE_BARRIER *of) {
    VALUE("Type", note_signed(of->Type));
    VALUE("Flags", note_signed(of->Flags));
    VALUE("|Transition", read_D3D12_RESOURCE_TRANSITION_BARRIER(&of->Transition));
    VALUE("|Aliasing", read_D3D12_RESOURCE_ALIASING_BARRIER(&of->Aliasing));
    VALUE("|UAV", read_D3D12_RESOURCE_UAV_BARRIER(&of->UAV));
}
#endif

#ifndef READS_D3D12_GPU_DESCRIPTOR_HANDLE
#define READS_D3D12_GPU_DESCRIPTOR_HANDLE
static void read_D3D12_GPU_DESCRIPTOR_HANDLE(const D3D12_GPU_DESCRIPTOR_HANDLE *of) {
    VALUE("ptr", note_unsigned(of->ptr));
}
#endif

#ifndef READS_D3D12_INDEX_BUFFER_VIEW
#define READS_D3D12_INDEX_BUFFER_VIEW
static void read_D3D12_INDEX_BUFFER_VIEW(const D3D12_INDEX_BUFFER_VIEW *of) {
    VALUE("BufferLocation", note_unsigned(of->BufferLocation));
    VALUE("SizeInBytes", note_unsigned(of->SizeInBytes));
    VALUE("Format", note_signed(of->Format));
}
#endif

#ifndef READS_D3D12_VERTEX_BUFFER_VIEW
#define READS_D3D12_VERTEX_BUFFER_VIEW
static void read_D3D12_VERTEX_BUFFER_VIEW(const D3D12_VERTEX_BUFFER_VIEW *of) {
    VALUE("BufferLocation", note_unsigned(of->BufferLocation));
    VALUE("SizeInBytes", note_unsigned(of->SizeInBytes));
    VALUE("StrideInBytes", note_unsigned(of->StrideInBytes));
}
#endif

#ifndef READS_D3D12_STREAM_OUTPUT_BUFFER_VIEW
#define READS_D3D12_STREAM_OUTPUT_BUFFER_VIEW
static void read_D3D12_STREAM_OUTPUT_BUFFER_VIEW(const D3D12_STREAM_OUTPUT_BUFFER_VIEW *of) {
    VALUE("BufferLocation", note_unsigned(of->BufferLocation));
    VALUE("SizeInBytes", note_unsigned(of->SizeInBytes));
    VALUE("BufferFilledSizeLocation", note_unsigned(of->BufferFilledSizeLocation));
}
#endif

#ifndef READS_RECT
#define READS_RECT
static void read_RECT(const RECT *of) {
    VALUE("left", note_signed(of->left));
    VALUE("top", note_signed(of->top));
    VALUE("right", note_signed(of->right));
    VALUE("bottom", note_signed(of->bottom));
}
#endif

#ifndef READS_D3D12_RANGE
#define READS_D3D12_RANGE
static void read_D3D12_RANGE(const D3D12_RANGE *of) {
    VALUE("Begin", note_unsigned(of->Begin));
    VALUE("End", note_unsigned(of->End));
}
#endif

static int32_t STDMETHODCALLTYPE between_ID3D12Object_GetPrivateData(void *This, void * guid, void * pDataSize, void * pData) {
    giving("ID3D12Object::GetPrivateData");
    VALUE("This", note_object(This));
    int32_t answer = ((const ID3D12ObjectVtbl *)of_the_glue(This))->GetPrivateData(This, guid, pDataSize, pData);
    handing_out("ID3D12Object::GetPrivateData");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D12Object_SetPrivateData(void *This, void * guid, uint32_t DataSize, void * pData) {
    giving("ID3D12Object::SetPrivateData");
    VALUE("This", note_object(This));
    int32_t answer = ((const ID3D12ObjectVtbl *)of_the_glue(This))->SetPrivateData(This, guid, DataSize, pData);
    handing_out("ID3D12Object::SetPrivateData");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D12Object_SetPrivateDataInterface(void *This, void * guid, void * pData) {
    giving("ID3D12Object::SetPrivateDataInterface");
    VALUE("This", note_object(This));
    int32_t answer = ((const ID3D12ObjectVtbl *)of_the_glue(This))->SetPrivateDataInterface(This, guid, pData);
    handing_out("ID3D12Object::SetPrivateDataInterface");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D12Object_SetName(void *This, void * Name) {
    giving("ID3D12Object::SetName");
    VALUE("This", note_object(This));
    int32_t answer = ((const ID3D12ObjectVtbl *)of_the_glue(This))->SetName(This, Name);
    handing_out("ID3D12Object::SetName");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static uint32_t STDMETHODCALLTYPE between_ID3D12Device_GetNodeCount(void *This) {
    giving("ID3D12Device::GetNodeCount");
    VALUE("This", note_object(This));
    uint32_t answer = ((const ID3D12DeviceVtbl *)of_the_glue(This))->GetNodeCount(This);
    handing_out("ID3D12Device::GetNodeCount");
    VALUE("return", note_unsigned(answer));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D12Device_CreateCommandQueue(void *This, void * pDesc, void * riid, void * ppCommandQueue) {
    giving("ID3D12Device::CreateCommandQueue");
    VALUE("This", note_object(This));
    ONE("pDesc", pDesc, read_D3D12_COMMAND_QUEUE_DESC(&((const D3D12_COMMAND_QUEUE_DESC *)pDesc)[0]));
    ONE("riid", riid, note_id(&((const GUID *)riid)[0]));
    int32_t answer = ((const ID3D12DeviceVtbl *)of_the_glue(This))->CreateCommandQueue(This, pDesc, riid, ppCommandQueue);
    handing_out("ID3D12Device::CreateCommandQueue");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("ppCommandQueue", ppCommandQueue, note_object(((void *const *)ppCommandQueue)[0]));
    ADOPT(ppCommandQueue, 1, riid);
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D12Device_CreateCommandAllocator(void *This, int32_t type, void * riid, void * ppCommandAllocator) {
    giving("ID3D12Device::CreateCommandAllocator");
    VALUE("This", note_object(This));
    VALUE("type", note_signed(type));
    ONE("riid", riid, note_id(&((const GUID *)riid)[0]));
    int32_t answer = ((const ID3D12DeviceVtbl *)of_the_glue(This))->CreateCommandAllocator(This, type, riid, ppCommandAllocator);
    handing_out("ID3D12Device::CreateCommandAllocator");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("ppCommandAllocator", ppCommandAllocator, note_object(((void *const *)ppCommandAllocator)[0]));
    ADOPT(ppCommandAllocator, 1, riid);
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D12Device_CreateGraphicsPipelineState(void *This, void * pDesc, void * riid, void * ppPipelineState) {
    giving("ID3D12Device::CreateGraphicsPipelineState");
    VALUE("This", note_object(This));
    ONE("pDesc", pDesc, read_D3D12_GRAPHICS_PIPELINE_STATE_DESC(&((const D3D12_GRAPHICS_PIPELINE_STATE_DESC *)pDesc)[0]));
    ONE("riid", riid, note_id(&((const GUID *)riid)[0]));
    int32_t answer = ((const ID3D12DeviceVtbl *)of_the_glue(This))->CreateGraphicsPipelineState(This, pDesc, riid, ppPipelineState);
    handing_out("ID3D12Device::CreateGraphicsPipelineState");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("ppPipelineState", ppPipelineState, note_object(((void *const *)ppPipelineState)[0]));
    ADOPT(ppPipelineState, 1, riid);
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D12Device_CreateComputePipelineState(void *This, void * pDesc, void * riid, void * ppPipelineState) {
    giving("ID3D12Device::CreateComputePipelineState");
    VALUE("This", note_object(This));
    ONE("pDesc", pDesc, read_D3D12_COMPUTE_PIPELINE_STATE_DESC(&((const D3D12_COMPUTE_PIPELINE_STATE_DESC *)pDesc)[0]));
    ONE("riid", riid, note_id(&((const GUID *)riid)[0]));
    int32_t answer = ((const ID3D12DeviceVtbl *)of_the_glue(This))->CreateComputePipelineState(This, pDesc, riid, ppPipelineState);
    handing_out("ID3D12Device::CreateComputePipelineState");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("ppPipelineState", ppPipelineState, note_object(((void *const *)ppPipelineState)[0]));
    ADOPT(ppPipelineState, 1, riid);
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D12Device_CreateCommandList(void *This, uint32_t nodeMask, int32_t type, void * pCommandAllocator, void * pInitialState, void * riid, void * ppCommandList) {
    giving("ID3D12Device::CreateCommandList");
    VALUE("This", note_object(This));
    VALUE("nodeMask", note_unsigned(nodeMask));
    VALUE("type", note_signed(type));
    VALUE("pCommandAllocator", note_object(pCommandAllocator));
    VALUE("pInitialState", note_object(pInitialState));
    ONE("riid", riid, note_id(&((const GUID *)riid)[0]));
    int32_t answer = ((const ID3D12DeviceVtbl *)of_the_glue(This))->CreateCommandList(This, nodeMask, type, pCommandAllocator, pInitialState, riid, ppCommandList);
    handing_out("ID3D12Device::CreateCommandList");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("ppCommandList", ppCommandList, note_object(((void *const *)ppCommandList)[0]));
    ADOPT(ppCommandList, 1, riid);
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D12Device_CheckFeatureSupport(void *This, int32_t Feature, void * pFeatureSupportData, uint32_t FeatureSupportDataSize) {
    giving("ID3D12Device::CheckFeatureSupport");
    VALUE("This", note_object(This));
    int32_t answer = ((const ID3D12DeviceVtbl *)of_the_glue(This))->CheckFeatureSupport(This, Feature, pFeatureSupportData, FeatureSupportDataSize);
    handing_out("ID3D12Device::CheckFeatureSupport");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D12Device_CreateDescriptorHeap(void *This, void * pDescriptorHeapDesc, void * riid, void * ppvHeap) {
    giving("ID3D12Device::CreateDescriptorHeap");
    VALUE("This", note_object(This));
    ONE("pDescriptorHeapDesc", pDescriptorHeapDesc, read_D3D12_DESCRIPTOR_HEAP_DESC(&((const D3D12_DESCRIPTOR_HEAP_DESC *)pDescriptorHeapDesc)[0]));
    ONE("riid", riid, note_id(&((const GUID *)riid)[0]));
    int32_t answer = ((const ID3D12DeviceVtbl *)of_the_glue(This))->CreateDescriptorHeap(This, pDescriptorHeapDesc, riid, ppvHeap);
    handing_out("ID3D12Device::CreateDescriptorHeap");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("ppvHeap", ppvHeap, note_object(((void *const *)ppvHeap)[0]));
    ADOPT(ppvHeap, 1, riid);
    return answer;
}

static uint32_t STDMETHODCALLTYPE between_ID3D12Device_GetDescriptorHandleIncrementSize(void *This, int32_t DescriptorHeapType) {
    giving("ID3D12Device::GetDescriptorHandleIncrementSize");
    VALUE("This", note_object(This));
    uint32_t answer = ((const ID3D12DeviceVtbl *)of_the_glue(This))->GetDescriptorHandleIncrementSize(This, DescriptorHeapType);
    handing_out("ID3D12Device::GetDescriptorHandleIncrementSize");
    VALUE("return", note_unsigned(answer));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D12Device_CreateRootSignature(void *This, uint32_t nodeMask, void * pBlobWithRootSignature, uintptr_t blobLengthInBytes, void * riid, void * ppvRootSignature) {
    giving("ID3D12Device::CreateRootSignature");
    VALUE("This", note_object(This));
    VALUE("nodeMask", note_unsigned(nodeMask));
    EACH("pBlobWithRootSignature", pBlobWithRootSignature, blobLengthInBytes, note_unsigned(((const uint8_t *)pBlobWithRootSignature)[at]));
    VALUE("blobLengthInBytes", note_unsigned(blobLengthInBytes));
    ONE("riid", riid, note_id(&((const GUID *)riid)[0]));
    int32_t answer = ((const ID3D12DeviceVtbl *)of_the_glue(This))->CreateRootSignature(This, nodeMask, pBlobWithRootSignature, blobLengthInBytes, riid, ppvRootSignature);
    handing_out("ID3D12Device::CreateRootSignature");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("ppvRootSignature", ppvRootSignature, note_object(((void *const *)ppvRootSignature)[0]));
    ADOPT(ppvRootSignature, 1, riid);
    return answer;
}

static void STDMETHODCALLTYPE between_ID3D12Device_CreateConstantBufferView(void *This, void * pDesc, D3D12_CPU_DESCRIPTOR_HANDLE DestDescriptor) {
    giving("ID3D12Device::CreateConstantBufferView");
    VALUE("This", note_object(This));
    ((const ID3D12DeviceVtbl *)of_the_glue(This))->CreateConstantBufferView(This, pDesc, DestDescriptor);
    handing_out("ID3D12Device::CreateConstantBufferView");
}

static void STDMETHODCALLTYPE between_ID3D12Device_CreateShaderResourceView(void *This, void * pResource, void * pDesc, D3D12_CPU_DESCRIPTOR_HANDLE DestDescriptor) {
    giving("ID3D12Device::CreateShaderResourceView");
    VALUE("This", note_object(This));
    VALUE("pResource", note_object(pResource));
    ONE("pDesc", pDesc, read_D3D12_SHADER_RESOURCE_VIEW_DESC(&((const D3D12_SHADER_RESOURCE_VIEW_DESC *)pDesc)[0]));
    VALUE("DestDescriptor", read_D3D12_CPU_DESCRIPTOR_HANDLE(&DestDescriptor));
    ((const ID3D12DeviceVtbl *)of_the_glue(This))->CreateShaderResourceView(This, pResource, pDesc, DestDescriptor);
    handing_out("ID3D12Device::CreateShaderResourceView");
}

static void STDMETHODCALLTYPE between_ID3D12Device_CreateUnorderedAccessView(void *This, void * pResource, void * pCounterResource, void * pDesc, D3D12_CPU_DESCRIPTOR_HANDLE DestDescriptor) {
    giving("ID3D12Device::CreateUnorderedAccessView");
    VALUE("This", note_object(This));
    ((const ID3D12DeviceVtbl *)of_the_glue(This))->CreateUnorderedAccessView(This, pResource, pCounterResource, pDesc, DestDescriptor);
    handing_out("ID3D12Device::CreateUnorderedAccessView");
}

static void STDMETHODCALLTYPE between_ID3D12Device_CreateRenderTargetView(void *This, void * pResource, void * pDesc, D3D12_CPU_DESCRIPTOR_HANDLE DestDescriptor) {
    giving("ID3D12Device::CreateRenderTargetView");
    VALUE("This", note_object(This));
    VALUE("pResource", note_object(pResource));
    ONE("pDesc", pDesc, read_D3D12_RENDER_TARGET_VIEW_DESC(&((const D3D12_RENDER_TARGET_VIEW_DESC *)pDesc)[0]));
    VALUE("DestDescriptor", read_D3D12_CPU_DESCRIPTOR_HANDLE(&DestDescriptor));
    ((const ID3D12DeviceVtbl *)of_the_glue(This))->CreateRenderTargetView(This, pResource, pDesc, DestDescriptor);
    handing_out("ID3D12Device::CreateRenderTargetView");
}

static void STDMETHODCALLTYPE between_ID3D12Device_CreateDepthStencilView(void *This, void * pResource, void * pDesc, D3D12_CPU_DESCRIPTOR_HANDLE DestDescriptor) {
    giving("ID3D12Device::CreateDepthStencilView");
    VALUE("This", note_object(This));
    ((const ID3D12DeviceVtbl *)of_the_glue(This))->CreateDepthStencilView(This, pResource, pDesc, DestDescriptor);
    handing_out("ID3D12Device::CreateDepthStencilView");
}

static void STDMETHODCALLTYPE between_ID3D12Device_CreateSampler(void *This, void * pDesc, D3D12_CPU_DESCRIPTOR_HANDLE DestDescriptor) {
    giving("ID3D12Device::CreateSampler");
    VALUE("This", note_object(This));
    ((const ID3D12DeviceVtbl *)of_the_glue(This))->CreateSampler(This, pDesc, DestDescriptor);
    handing_out("ID3D12Device::CreateSampler");
}

static void STDMETHODCALLTYPE between_ID3D12Device_CopyDescriptors(void *This, uint32_t NumDestDescriptorRanges, void * pDestDescriptorRangeStarts, void * pDestDescriptorRangeSizes, uint32_t NumSrcDescriptorRanges, void * pSrcDescriptorRangeStarts, void * pSrcDescriptorRangeSizes, int32_t DescriptorHeapsType) {
    giving("ID3D12Device::CopyDescriptors");
    VALUE("This", note_object(This));
    ((const ID3D12DeviceVtbl *)of_the_glue(This))->CopyDescriptors(This, NumDestDescriptorRanges, pDestDescriptorRangeStarts, pDestDescriptorRangeSizes, NumSrcDescriptorRanges, pSrcDescriptorRangeStarts, pSrcDescriptorRangeSizes, DescriptorHeapsType);
    handing_out("ID3D12Device::CopyDescriptors");
}

static void STDMETHODCALLTYPE between_ID3D12Device_CopyDescriptorsSimple(void *This, uint32_t NumDescriptors, D3D12_CPU_DESCRIPTOR_HANDLE DestDescriptorRangeStart, D3D12_CPU_DESCRIPTOR_HANDLE SrcDescriptorRangeStart, int32_t DescriptorHeapsType) {
    giving("ID3D12Device::CopyDescriptorsSimple");
    VALUE("This", note_object(This));
    ((const ID3D12DeviceVtbl *)of_the_glue(This))->CopyDescriptorsSimple(This, NumDescriptors, DestDescriptorRangeStart, SrcDescriptorRangeStart, DescriptorHeapsType);
    handing_out("ID3D12Device::CopyDescriptorsSimple");
}

static void STDMETHODCALLTYPE between_ID3D12Device_GetResourceAllocationInfo(void *This, void * RetVal, uint32_t visibleMask, uint32_t numResourceDescs, void * pResourceDescs) {
    giving("ID3D12Device::GetResourceAllocationInfo");
    VALUE("This", note_object(This));
    ((const ID3D12DeviceVtbl *)of_the_glue(This))->GetResourceAllocationInfo(This, RetVal, visibleMask, numResourceDescs, pResourceDescs);
    handing_out("ID3D12Device::GetResourceAllocationInfo");
}

static void STDMETHODCALLTYPE between_ID3D12Device_GetCustomHeapProperties(void *This, void * RetVal, uint32_t nodeMask, int32_t heapType) {
    giving("ID3D12Device::GetCustomHeapProperties");
    VALUE("This", note_object(This));
    ((const ID3D12DeviceVtbl *)of_the_glue(This))->GetCustomHeapProperties(This, RetVal, nodeMask, heapType);
    handing_out("ID3D12Device::GetCustomHeapProperties");
}

static int32_t STDMETHODCALLTYPE between_ID3D12Device_CreateCommittedResource(void *This, void * pHeapProperties, int32_t HeapFlags, void * pDesc, int32_t InitialResourceState, void * pOptimizedClearValue, void * riidResource, void * ppvResource) {
    giving("ID3D12Device::CreateCommittedResource");
    VALUE("This", note_object(This));
    ONE("pHeapProperties", pHeapProperties, read_D3D12_HEAP_PROPERTIES(&((const D3D12_HEAP_PROPERTIES *)pHeapProperties)[0]));
    VALUE("HeapFlags", note_signed(HeapFlags));
    ONE("pDesc", pDesc, read_D3D12_RESOURCE_DESC(&((const D3D12_RESOURCE_DESC *)pDesc)[0]));
    VALUE("InitialResourceState", note_signed(InitialResourceState));
    ONE("pOptimizedClearValue", pOptimizedClearValue, read_D3D12_CLEAR_VALUE(&((const D3D12_CLEAR_VALUE *)pOptimizedClearValue)[0]));
    ONE("riidResource", riidResource, note_id(&((const GUID *)riidResource)[0]));
    int32_t answer = ((const ID3D12DeviceVtbl *)of_the_glue(This))->CreateCommittedResource(This, pHeapProperties, HeapFlags, pDesc, InitialResourceState, pOptimizedClearValue, riidResource, ppvResource);
    handing_out("ID3D12Device::CreateCommittedResource");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("ppvResource", ppvResource, note_object(((void *const *)ppvResource)[0]));
    ADOPT(ppvResource, 1, riidResource);
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D12Device_CreateHeap(void *This, void * pDesc, void * riid, void * ppvHeap) {
    giving("ID3D12Device::CreateHeap");
    VALUE("This", note_object(This));
    int32_t answer = ((const ID3D12DeviceVtbl *)of_the_glue(This))->CreateHeap(This, pDesc, riid, ppvHeap);
    handing_out("ID3D12Device::CreateHeap");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D12Device_CreatePlacedResource(void *This, void * pHeap, uint64_t HeapOffset, void * pDesc, int32_t InitialState, void * pOptimizedClearValue, void * riid, void * ppvResource) {
    giving("ID3D12Device::CreatePlacedResource");
    VALUE("This", note_object(This));
    int32_t answer = ((const ID3D12DeviceVtbl *)of_the_glue(This))->CreatePlacedResource(This, pHeap, HeapOffset, pDesc, InitialState, pOptimizedClearValue, riid, ppvResource);
    handing_out("ID3D12Device::CreatePlacedResource");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D12Device_CreateReservedResource(void *This, void * pDesc, int32_t InitialState, void * pOptimizedClearValue, void * riid, void * ppvResource) {
    giving("ID3D12Device::CreateReservedResource");
    VALUE("This", note_object(This));
    int32_t answer = ((const ID3D12DeviceVtbl *)of_the_glue(This))->CreateReservedResource(This, pDesc, InitialState, pOptimizedClearValue, riid, ppvResource);
    handing_out("ID3D12Device::CreateReservedResource");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D12Device_CreateSharedHandle(void *This, void * pObject, void * pAttributes, uint32_t Access, void * Name, void * pHandle) {
    giving("ID3D12Device::CreateSharedHandle");
    VALUE("This", note_object(This));
    int32_t answer = ((const ID3D12DeviceVtbl *)of_the_glue(This))->CreateSharedHandle(This, pObject, pAttributes, Access, Name, pHandle);
    handing_out("ID3D12Device::CreateSharedHandle");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D12Device_OpenSharedHandle(void *This, void * NTHandle, void * riid, void * ppvObj) {
    giving("ID3D12Device::OpenSharedHandle");
    VALUE("This", note_object(This));
    int32_t answer = ((const ID3D12DeviceVtbl *)of_the_glue(This))->OpenSharedHandle(This, NTHandle, riid, ppvObj);
    handing_out("ID3D12Device::OpenSharedHandle");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D12Device_OpenSharedHandleByName(void *This, void * Name, uint32_t Access, void * pNTHandle) {
    giving("ID3D12Device::OpenSharedHandleByName");
    VALUE("This", note_object(This));
    int32_t answer = ((const ID3D12DeviceVtbl *)of_the_glue(This))->OpenSharedHandleByName(This, Name, Access, pNTHandle);
    handing_out("ID3D12Device::OpenSharedHandleByName");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D12Device_MakeResident(void *This, uint32_t NumObjects, void * ppObjects) {
    giving("ID3D12Device::MakeResident");
    VALUE("This", note_object(This));
    int32_t answer = ((const ID3D12DeviceVtbl *)of_the_glue(This))->MakeResident(This, NumObjects, ppObjects);
    handing_out("ID3D12Device::MakeResident");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D12Device_Evict(void *This, uint32_t NumObjects, void * ppObjects) {
    giving("ID3D12Device::Evict");
    VALUE("This", note_object(This));
    int32_t answer = ((const ID3D12DeviceVtbl *)of_the_glue(This))->Evict(This, NumObjects, ppObjects);
    handing_out("ID3D12Device::Evict");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D12Device_CreateFence(void *This, uint64_t InitialValue, int32_t Flags, void * riid, void * ppFence) {
    giving("ID3D12Device::CreateFence");
    VALUE("This", note_object(This));
    VALUE("InitialValue", note_unsigned(InitialValue));
    VALUE("Flags", note_signed(Flags));
    ONE("riid", riid, note_id(&((const GUID *)riid)[0]));
    int32_t answer = ((const ID3D12DeviceVtbl *)of_the_glue(This))->CreateFence(This, InitialValue, Flags, riid, ppFence);
    handing_out("ID3D12Device::CreateFence");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("ppFence", ppFence, note_object(((void *const *)ppFence)[0]));
    ADOPT(ppFence, 1, riid);
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D12Device_GetDeviceRemovedReason(void *This) {
    giving("ID3D12Device::GetDeviceRemovedReason");
    VALUE("This", note_object(This));
    int32_t answer = ((const ID3D12DeviceVtbl *)of_the_glue(This))->GetDeviceRemovedReason(This);
    handing_out("ID3D12Device::GetDeviceRemovedReason");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static void STDMETHODCALLTYPE between_ID3D12Device_GetCopyableFootprints(void *This, void * pResourceDesc, uint32_t FirstSubresource, uint32_t NumSubresources, uint64_t BaseOffset, void * pLayouts, void * pNumRows, void * pRowSizeInBytes, void * pTotalBytes) {
    giving("ID3D12Device::GetCopyableFootprints");
    VALUE("This", note_object(This));
    ONE("pResourceDesc", pResourceDesc, read_D3D12_RESOURCE_DESC(&((const D3D12_RESOURCE_DESC *)pResourceDesc)[0]));
    VALUE("FirstSubresource", note_unsigned(FirstSubresource));
    VALUE("NumSubresources", note_unsigned(NumSubresources));
    VALUE("BaseOffset", note_unsigned(BaseOffset));
    ROOM("pLayouts", pLayouts, NumSubresources);
    ROOM("pNumRows", pNumRows, NumSubresources);
    ROOM("pRowSizeInBytes", pRowSizeInBytes, NumSubresources);
    ((const ID3D12DeviceVtbl *)of_the_glue(This))->GetCopyableFootprints(This, pResourceDesc, FirstSubresource, NumSubresources, BaseOffset, pLayouts, pNumRows, pRowSizeInBytes, pTotalBytes);
    handing_out("ID3D12Device::GetCopyableFootprints");
    EACH("pLayouts", pLayouts, NumSubresources, read_D3D12_PLACED_SUBRESOURCE_FOOTPRINT(&((const D3D12_PLACED_SUBRESOURCE_FOOTPRINT *)pLayouts)[at]));
    EACH("pNumRows", pNumRows, NumSubresources, note_unsigned(((const uint32_t *)pNumRows)[at]));
    EACH("pRowSizeInBytes", pRowSizeInBytes, NumSubresources, note_unsigned(((const uint64_t *)pRowSizeInBytes)[at]));
    ONE("pTotalBytes", pTotalBytes, note_unsigned(((const uint64_t *)pTotalBytes)[0]));
}

static int32_t STDMETHODCALLTYPE between_ID3D12Device_CreateQueryHeap(void *This, void * pDesc, void * riid, void * ppvHeap) {
    giving("ID3D12Device::CreateQueryHeap");
    VALUE("This", note_object(This));
    ONE("pDesc", pDesc, read_D3D12_QUERY_HEAP_DESC(&((const D3D12_QUERY_HEAP_DESC *)pDesc)[0]));
    ONE("riid", riid, note_id(&((const GUID *)riid)[0]));
    int32_t answer = ((const ID3D12DeviceVtbl *)of_the_glue(This))->CreateQueryHeap(This, pDesc, riid, ppvHeap);
    handing_out("ID3D12Device::CreateQueryHeap");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("ppvHeap", ppvHeap, note_object(((void *const *)ppvHeap)[0]));
    ADOPT(ppvHeap, 1, riid);
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D12Device_SetStablePowerState(void *This, int32_t Enable) {
    giving("ID3D12Device::SetStablePowerState");
    VALUE("This", note_object(This));
    int32_t answer = ((const ID3D12DeviceVtbl *)of_the_glue(This))->SetStablePowerState(This, Enable);
    handing_out("ID3D12Device::SetStablePowerState");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D12Device_CreateCommandSignature(void *This, void * pDesc, void * pRootSignature, void * riid, void * ppvCommandSignature) {
    giving("ID3D12Device::CreateCommandSignature");
    VALUE("This", note_object(This));
    int32_t answer = ((const ID3D12DeviceVtbl *)of_the_glue(This))->CreateCommandSignature(This, pDesc, pRootSignature, riid, ppvCommandSignature);
    handing_out("ID3D12Device::CreateCommandSignature");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static void STDMETHODCALLTYPE between_ID3D12Device_GetResourceTiling(void *This, void * pTiledResource, void * pNumTilesForEntireResource, void * pPackedMipDesc, void * pStandardTileShapeForNonPackedMips, void * pNumSubresourceTilings, uint32_t FirstSubresourceTilingToGet, void * pSubresourceTilingsForNonPackedMips) {
    giving("ID3D12Device::GetResourceTiling");
    VALUE("This", note_object(This));
    ((const ID3D12DeviceVtbl *)of_the_glue(This))->GetResourceTiling(This, pTiledResource, pNumTilesForEntireResource, pPackedMipDesc, pStandardTileShapeForNonPackedMips, pNumSubresourceTilings, FirstSubresourceTilingToGet, pSubresourceTilingsForNonPackedMips);
    handing_out("ID3D12Device::GetResourceTiling");
}

static void STDMETHODCALLTYPE between_ID3D12Device_GetAdapterLuid(void *This, void * RetVal) {
    giving("ID3D12Device::GetAdapterLuid");
    VALUE("This", note_object(This));
    ((const ID3D12DeviceVtbl *)of_the_glue(This))->GetAdapterLuid(This, RetVal);
    handing_out("ID3D12Device::GetAdapterLuid");
}

static int32_t STDMETHODCALLTYPE between_ID3D12DeviceChild_GetDevice(void *This, void * riid, void * ppvDevice) {
    giving("ID3D12DeviceChild::GetDevice");
    VALUE("This", note_object(This));
    int32_t answer = ((const ID3D12DeviceChildVtbl *)of_the_glue(This))->GetDevice(This, riid, ppvDevice);
    handing_out("ID3D12DeviceChild::GetDevice");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D12CommandList_GetType(void *This) {
    giving("ID3D12CommandList::GetType");
    VALUE("This", note_object(This));
    int32_t answer = ((const ID3D12CommandListVtbl *)of_the_glue(This))->GetType(This);
    handing_out("ID3D12CommandList::GetType");
    VALUE("return", note_signed(answer));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D12CommandAllocator_Reset(void *This) {
    giving("ID3D12CommandAllocator::Reset");
    VALUE("This", note_object(This));
    int32_t answer = ((const ID3D12CommandAllocatorVtbl *)of_the_glue(This))->Reset(This);
    handing_out("ID3D12CommandAllocator::Reset");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static void STDMETHODCALLTYPE between_ID3D12CommandQueue_UpdateTileMappings(void *This, void * pResource, uint32_t NumResourceRegions, void * pResourceRegionStartCoordinates, void * pResourceRegionSizes, void * pHeap, uint32_t NumRanges, void * pRangeFlags, void * pHeapRangeStartOffsets, void * pRangeTileCounts, int32_t Flags) {
    giving("ID3D12CommandQueue::UpdateTileMappings");
    VALUE("This", note_object(This));
    ((const ID3D12CommandQueueVtbl *)of_the_glue(This))->UpdateTileMappings(This, pResource, NumResourceRegions, pResourceRegionStartCoordinates, pResourceRegionSizes, pHeap, NumRanges, pRangeFlags, pHeapRangeStartOffsets, pRangeTileCounts, Flags);
    handing_out("ID3D12CommandQueue::UpdateTileMappings");
}

static void STDMETHODCALLTYPE between_ID3D12CommandQueue_CopyTileMappings(void *This, void * pDstResource, void * pDstRegionStartCoordinate, void * pSrcResource, void * pSrcRegionStartCoordinate, void * pRegionSize, int32_t Flags) {
    giving("ID3D12CommandQueue::CopyTileMappings");
    VALUE("This", note_object(This));
    ((const ID3D12CommandQueueVtbl *)of_the_glue(This))->CopyTileMappings(This, pDstResource, pDstRegionStartCoordinate, pSrcResource, pSrcRegionStartCoordinate, pRegionSize, Flags);
    handing_out("ID3D12CommandQueue::CopyTileMappings");
}

static void STDMETHODCALLTYPE between_ID3D12CommandQueue_ExecuteCommandLists(void *This, uint32_t NumCommandLists, void * ppCommandLists) {
    giving("ID3D12CommandQueue::ExecuteCommandLists");
    VALUE("This", note_object(This));
    VALUE("NumCommandLists", note_unsigned(NumCommandLists));
    EACH("ppCommandLists", ppCommandLists, NumCommandLists, note_object(((void *const *)ppCommandLists)[at]));
    ((const ID3D12CommandQueueVtbl *)of_the_glue(This))->ExecuteCommandLists(This, NumCommandLists, ppCommandLists);
    handing_out("ID3D12CommandQueue::ExecuteCommandLists");
}

static void STDMETHODCALLTYPE between_ID3D12CommandQueue_SetMarker(void *This, uint32_t Metadata, void * pData, uint32_t Size) {
    giving("ID3D12CommandQueue::SetMarker");
    VALUE("This", note_object(This));
    ((const ID3D12CommandQueueVtbl *)of_the_glue(This))->SetMarker(This, Metadata, pData, Size);
    handing_out("ID3D12CommandQueue::SetMarker");
}

static void STDMETHODCALLTYPE between_ID3D12CommandQueue_BeginEvent(void *This, uint32_t Metadata, void * pData, uint32_t Size) {
    giving("ID3D12CommandQueue::BeginEvent");
    VALUE("This", note_object(This));
    ((const ID3D12CommandQueueVtbl *)of_the_glue(This))->BeginEvent(This, Metadata, pData, Size);
    handing_out("ID3D12CommandQueue::BeginEvent");
}

static void STDMETHODCALLTYPE between_ID3D12CommandQueue_EndEvent(void *This) {
    giving("ID3D12CommandQueue::EndEvent");
    VALUE("This", note_object(This));
    ((const ID3D12CommandQueueVtbl *)of_the_glue(This))->EndEvent(This);
    handing_out("ID3D12CommandQueue::EndEvent");
}

static int32_t STDMETHODCALLTYPE between_ID3D12CommandQueue_Signal(void *This, void * pFence, uint64_t Value) {
    giving("ID3D12CommandQueue::Signal");
    VALUE("This", note_object(This));
    VALUE("pFence", note_object(pFence));
    VALUE("Value", note_unsigned(Value));
    int32_t answer = ((const ID3D12CommandQueueVtbl *)of_the_glue(This))->Signal(This, pFence, Value);
    handing_out("ID3D12CommandQueue::Signal");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D12CommandQueue_Wait(void *This, void * pFence, uint64_t Value) {
    giving("ID3D12CommandQueue::Wait");
    VALUE("This", note_object(This));
    int32_t answer = ((const ID3D12CommandQueueVtbl *)of_the_glue(This))->Wait(This, pFence, Value);
    handing_out("ID3D12CommandQueue::Wait");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D12CommandQueue_GetTimestampFrequency(void *This, void * pFrequency) {
    giving("ID3D12CommandQueue::GetTimestampFrequency");
    VALUE("This", note_object(This));
    int32_t answer = ((const ID3D12CommandQueueVtbl *)of_the_glue(This))->GetTimestampFrequency(This, pFrequency);
    handing_out("ID3D12CommandQueue::GetTimestampFrequency");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D12CommandQueue_GetClockCalibration(void *This, void * pGpuTimestamp, void * pCpuTimestamp) {
    giving("ID3D12CommandQueue::GetClockCalibration");
    VALUE("This", note_object(This));
    int32_t answer = ((const ID3D12CommandQueueVtbl *)of_the_glue(This))->GetClockCalibration(This, pGpuTimestamp, pCpuTimestamp);
    handing_out("ID3D12CommandQueue::GetClockCalibration");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static void STDMETHODCALLTYPE between_ID3D12CommandQueue_GetDesc(void *This, void * RetVal) {
    giving("ID3D12CommandQueue::GetDesc");
    VALUE("This", note_object(This));
    ((const ID3D12CommandQueueVtbl *)of_the_glue(This))->GetDesc(This, RetVal);
    handing_out("ID3D12CommandQueue::GetDesc");
}

static void STDMETHODCALLTYPE between_ID3D12DescriptorHeap_GetDesc(void *This, void * RetVal) {
    giving("ID3D12DescriptorHeap::GetDesc");
    VALUE("This", note_object(This));
    ((const ID3D12DescriptorHeapVtbl *)of_the_glue(This))->GetDesc(This, RetVal);
    handing_out("ID3D12DescriptorHeap::GetDesc");
    ONE("RetVal", RetVal, read_D3D12_DESCRIPTOR_HEAP_DESC(&((const D3D12_DESCRIPTOR_HEAP_DESC *)RetVal)[0]));
}

static void STDMETHODCALLTYPE between_ID3D12DescriptorHeap_GetCPUDescriptorHandleForHeapStart(void *This, void * RetVal) {
    giving("ID3D12DescriptorHeap::GetCPUDescriptorHandleForHeapStart");
    VALUE("This", note_object(This));
    ((const ID3D12DescriptorHeapVtbl *)of_the_glue(This))->GetCPUDescriptorHandleForHeapStart(This, RetVal);
    handing_out("ID3D12DescriptorHeap::GetCPUDescriptorHandleForHeapStart");
}

static void STDMETHODCALLTYPE between_ID3D12DescriptorHeap_GetGPUDescriptorHandleForHeapStart(void *This, void * RetVal) {
    giving("ID3D12DescriptorHeap::GetGPUDescriptorHandleForHeapStart");
    VALUE("This", note_object(This));
    ((const ID3D12DescriptorHeapVtbl *)of_the_glue(This))->GetGPUDescriptorHandleForHeapStart(This, RetVal);
    handing_out("ID3D12DescriptorHeap::GetGPUDescriptorHandleForHeapStart");
}

static uint64_t STDMETHODCALLTYPE between_ID3D12Fence_GetCompletedValue(void *This) {
    giving("ID3D12Fence::GetCompletedValue");
    VALUE("This", note_object(This));
    uint64_t answer = ((const ID3D12FenceVtbl *)of_the_glue(This))->GetCompletedValue(This);
    handing_out("ID3D12Fence::GetCompletedValue");
    VALUE("return", note_unsigned(answer));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D12Fence_SetEventOnCompletion(void *This, uint64_t Value, void * hEvent) {
    giving("ID3D12Fence::SetEventOnCompletion");
    VALUE("This", note_object(This));
    VALUE("Value", note_unsigned(Value));
    VALUE("hEvent", note_unsigned((uintptr_t)hEvent));
    int32_t answer = ((const ID3D12FenceVtbl *)of_the_glue(This))->SetEventOnCompletion(This, Value, hEvent);
    handing_out("ID3D12Fence::SetEventOnCompletion");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D12Fence_Signal(void *This, uint64_t Value) {
    giving("ID3D12Fence::Signal");
    VALUE("This", note_object(This));
    int32_t answer = ((const ID3D12FenceVtbl *)of_the_glue(This))->Signal(This, Value);
    handing_out("ID3D12Fence::Signal");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D12GraphicsCommandList_Close(void *This) {
    giving("ID3D12GraphicsCommandList::Close");
    VALUE("This", note_object(This));
    int32_t answer = ((const ID3D12GraphicsCommandListVtbl *)of_the_glue(This))->Close(This);
    handing_out("ID3D12GraphicsCommandList::Close");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D12GraphicsCommandList_Reset(void *This, void * pAllocator, void * pInitialState) {
    giving("ID3D12GraphicsCommandList::Reset");
    VALUE("This", note_object(This));
    VALUE("pAllocator", note_object(pAllocator));
    VALUE("pInitialState", note_object(pInitialState));
    int32_t answer = ((const ID3D12GraphicsCommandListVtbl *)of_the_glue(This))->Reset(This, pAllocator, pInitialState);
    handing_out("ID3D12GraphicsCommandList::Reset");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static void STDMETHODCALLTYPE between_ID3D12GraphicsCommandList_ClearState(void *This, void * pPipelineState) {
    giving("ID3D12GraphicsCommandList::ClearState");
    VALUE("This", note_object(This));
    ((const ID3D12GraphicsCommandListVtbl *)of_the_glue(This))->ClearState(This, pPipelineState);
    handing_out("ID3D12GraphicsCommandList::ClearState");
}

static void STDMETHODCALLTYPE between_ID3D12GraphicsCommandList_DrawInstanced(void *This, uint32_t VertexCountPerInstance, uint32_t InstanceCount, uint32_t StartVertexLocation, uint32_t StartInstanceLocation) {
    giving("ID3D12GraphicsCommandList::DrawInstanced");
    VALUE("This", note_object(This));
    VALUE("VertexCountPerInstance", note_unsigned(VertexCountPerInstance));
    VALUE("InstanceCount", note_unsigned(InstanceCount));
    VALUE("StartVertexLocation", note_unsigned(StartVertexLocation));
    VALUE("StartInstanceLocation", note_unsigned(StartInstanceLocation));
    ((const ID3D12GraphicsCommandListVtbl *)of_the_glue(This))->DrawInstanced(This, VertexCountPerInstance, InstanceCount, StartVertexLocation, StartInstanceLocation);
    handing_out("ID3D12GraphicsCommandList::DrawInstanced");
}

static void STDMETHODCALLTYPE between_ID3D12GraphicsCommandList_DrawIndexedInstanced(void *This, uint32_t IndexCountPerInstance, uint32_t InstanceCount, uint32_t StartIndexLocation, int32_t BaseVertexLocation, uint32_t StartInstanceLocation) {
    giving("ID3D12GraphicsCommandList::DrawIndexedInstanced");
    VALUE("This", note_object(This));
    VALUE("IndexCountPerInstance", note_unsigned(IndexCountPerInstance));
    VALUE("InstanceCount", note_unsigned(InstanceCount));
    VALUE("StartIndexLocation", note_unsigned(StartIndexLocation));
    VALUE("BaseVertexLocation", note_signed(BaseVertexLocation));
    VALUE("StartInstanceLocation", note_unsigned(StartInstanceLocation));
    ((const ID3D12GraphicsCommandListVtbl *)of_the_glue(This))->DrawIndexedInstanced(This, IndexCountPerInstance, InstanceCount, StartIndexLocation, BaseVertexLocation, StartInstanceLocation);
    handing_out("ID3D12GraphicsCommandList::DrawIndexedInstanced");
}

static void STDMETHODCALLTYPE between_ID3D12GraphicsCommandList_Dispatch(void *This, uint32_t ThreadGroupCountX, uint32_t ThreadGroupCountY, uint32_t ThreadGroupCountZ) {
    giving("ID3D12GraphicsCommandList::Dispatch");
    VALUE("This", note_object(This));
    VALUE("ThreadGroupCountX", note_unsigned(ThreadGroupCountX));
    VALUE("ThreadGroupCountY", note_unsigned(ThreadGroupCountY));
    VALUE("ThreadGroupCountZ", note_unsigned(ThreadGroupCountZ));
    ((const ID3D12GraphicsCommandListVtbl *)of_the_glue(This))->Dispatch(This, ThreadGroupCountX, ThreadGroupCountY, ThreadGroupCountZ);
    handing_out("ID3D12GraphicsCommandList::Dispatch");
}

static void STDMETHODCALLTYPE between_ID3D12GraphicsCommandList_CopyBufferRegion(void *This, void * pDstBuffer, uint64_t DstOffset, void * pSrcBuffer, uint64_t SrcOffset, uint64_t NumBytes) {
    giving("ID3D12GraphicsCommandList::CopyBufferRegion");
    VALUE("This", note_object(This));
    VALUE("pDstBuffer", note_object(pDstBuffer));
    VALUE("DstOffset", note_unsigned(DstOffset));
    VALUE("pSrcBuffer", note_object(pSrcBuffer));
    VALUE("SrcOffset", note_unsigned(SrcOffset));
    VALUE("NumBytes", note_unsigned(NumBytes));
    ((const ID3D12GraphicsCommandListVtbl *)of_the_glue(This))->CopyBufferRegion(This, pDstBuffer, DstOffset, pSrcBuffer, SrcOffset, NumBytes);
    handing_out("ID3D12GraphicsCommandList::CopyBufferRegion");
}

static void STDMETHODCALLTYPE between_ID3D12GraphicsCommandList_CopyTextureRegion(void *This, void * pDst, uint32_t DstX, uint32_t DstY, uint32_t DstZ, void * pSrc, void * pSrcBox) {
    giving("ID3D12GraphicsCommandList::CopyTextureRegion");
    VALUE("This", note_object(This));
    ONE("pDst", pDst, read_D3D12_TEXTURE_COPY_LOCATION(&((const D3D12_TEXTURE_COPY_LOCATION *)pDst)[0]));
    VALUE("DstX", note_unsigned(DstX));
    VALUE("DstY", note_unsigned(DstY));
    VALUE("DstZ", note_unsigned(DstZ));
    ONE("pSrc", pSrc, read_D3D12_TEXTURE_COPY_LOCATION(&((const D3D12_TEXTURE_COPY_LOCATION *)pSrc)[0]));
    ONE("pSrcBox", pSrcBox, read_D3D12_BOX(&((const D3D12_BOX *)pSrcBox)[0]));
    ((const ID3D12GraphicsCommandListVtbl *)of_the_glue(This))->CopyTextureRegion(This, pDst, DstX, DstY, DstZ, pSrc, pSrcBox);
    handing_out("ID3D12GraphicsCommandList::CopyTextureRegion");
}

static void STDMETHODCALLTYPE between_ID3D12GraphicsCommandList_CopyResource(void *This, void * pDstResource, void * pSrcResource) {
    giving("ID3D12GraphicsCommandList::CopyResource");
    VALUE("This", note_object(This));
    ((const ID3D12GraphicsCommandListVtbl *)of_the_glue(This))->CopyResource(This, pDstResource, pSrcResource);
    handing_out("ID3D12GraphicsCommandList::CopyResource");
}

static void STDMETHODCALLTYPE between_ID3D12GraphicsCommandList_CopyTiles(void *This, void * pTiledResource, void * pTileRegionStartCoordinate, void * pTileRegionSize, void * pBuffer, uint64_t BufferStartOffsetInBytes, int32_t Flags) {
    giving("ID3D12GraphicsCommandList::CopyTiles");
    VALUE("This", note_object(This));
    ((const ID3D12GraphicsCommandListVtbl *)of_the_glue(This))->CopyTiles(This, pTiledResource, pTileRegionStartCoordinate, pTileRegionSize, pBuffer, BufferStartOffsetInBytes, Flags);
    handing_out("ID3D12GraphicsCommandList::CopyTiles");
}

static void STDMETHODCALLTYPE between_ID3D12GraphicsCommandList_ResolveSubresource(void *This, void * pDstResource, uint32_t DstSubresource, void * pSrcResource, uint32_t SrcSubresource, int32_t Format) {
    giving("ID3D12GraphicsCommandList::ResolveSubresource");
    VALUE("This", note_object(This));
    ((const ID3D12GraphicsCommandListVtbl *)of_the_glue(This))->ResolveSubresource(This, pDstResource, DstSubresource, pSrcResource, SrcSubresource, Format);
    handing_out("ID3D12GraphicsCommandList::ResolveSubresource");
}

static void STDMETHODCALLTYPE between_ID3D12GraphicsCommandList_IASetPrimitiveTopology(void *This, int32_t PrimitiveTopology) {
    giving("ID3D12GraphicsCommandList::IASetPrimitiveTopology");
    VALUE("This", note_object(This));
    VALUE("PrimitiveTopology", note_signed(PrimitiveTopology));
    ((const ID3D12GraphicsCommandListVtbl *)of_the_glue(This))->IASetPrimitiveTopology(This, PrimitiveTopology);
    handing_out("ID3D12GraphicsCommandList::IASetPrimitiveTopology");
}

static void STDMETHODCALLTYPE between_ID3D12GraphicsCommandList_RSSetViewports(void *This, uint32_t NumViewports, void * pViewports) {
    giving("ID3D12GraphicsCommandList::RSSetViewports");
    VALUE("This", note_object(This));
    ((const ID3D12GraphicsCommandListVtbl *)of_the_glue(This))->RSSetViewports(This, NumViewports, pViewports);
    handing_out("ID3D12GraphicsCommandList::RSSetViewports");
}

static void STDMETHODCALLTYPE between_ID3D12GraphicsCommandList_RSSetScissorRects(void *This, uint32_t NumRects, void * pRects) {
    giving("ID3D12GraphicsCommandList::RSSetScissorRects");
    VALUE("This", note_object(This));
    ((const ID3D12GraphicsCommandListVtbl *)of_the_glue(This))->RSSetScissorRects(This, NumRects, pRects);
    handing_out("ID3D12GraphicsCommandList::RSSetScissorRects");
}

static void STDMETHODCALLTYPE between_ID3D12GraphicsCommandList_OMSetBlendFactor(void *This, void * BlendFactor) {
    giving("ID3D12GraphicsCommandList::OMSetBlendFactor");
    VALUE("This", note_object(This));
    ((const ID3D12GraphicsCommandListVtbl *)of_the_glue(This))->OMSetBlendFactor(This, BlendFactor);
    handing_out("ID3D12GraphicsCommandList::OMSetBlendFactor");
}

static void STDMETHODCALLTYPE between_ID3D12GraphicsCommandList_OMSetStencilRef(void *This, uint32_t StencilRef) {
    giving("ID3D12GraphicsCommandList::OMSetStencilRef");
    VALUE("This", note_object(This));
    ((const ID3D12GraphicsCommandListVtbl *)of_the_glue(This))->OMSetStencilRef(This, StencilRef);
    handing_out("ID3D12GraphicsCommandList::OMSetStencilRef");
}

static void STDMETHODCALLTYPE between_ID3D12GraphicsCommandList_SetPipelineState(void *This, void * pPipelineState) {
    giving("ID3D12GraphicsCommandList::SetPipelineState");
    VALUE("This", note_object(This));
    VALUE("pPipelineState", note_object(pPipelineState));
    ((const ID3D12GraphicsCommandListVtbl *)of_the_glue(This))->SetPipelineState(This, pPipelineState);
    handing_out("ID3D12GraphicsCommandList::SetPipelineState");
}

static void STDMETHODCALLTYPE between_ID3D12GraphicsCommandList_ResourceBarrier(void *This, uint32_t NumBarriers, void * pBarriers) {
    giving("ID3D12GraphicsCommandList::ResourceBarrier");
    VALUE("This", note_object(This));
    VALUE("NumBarriers", note_unsigned(NumBarriers));
    EACH("pBarriers", pBarriers, NumBarriers, read_D3D12_RESOURCE_BARRIER(&((const D3D12_RESOURCE_BARRIER *)pBarriers)[at]));
    ((const ID3D12GraphicsCommandListVtbl *)of_the_glue(This))->ResourceBarrier(This, NumBarriers, pBarriers);
    handing_out("ID3D12GraphicsCommandList::ResourceBarrier");
}

static void STDMETHODCALLTYPE between_ID3D12GraphicsCommandList_ExecuteBundle(void *This, void * pCommandList) {
    giving("ID3D12GraphicsCommandList::ExecuteBundle");
    VALUE("This", note_object(This));
    ((const ID3D12GraphicsCommandListVtbl *)of_the_glue(This))->ExecuteBundle(This, pCommandList);
    handing_out("ID3D12GraphicsCommandList::ExecuteBundle");
}

static void STDMETHODCALLTYPE between_ID3D12GraphicsCommandList_SetDescriptorHeaps(void *This, uint32_t NumDescriptorHeaps, void * ppDescriptorHeaps) {
    giving("ID3D12GraphicsCommandList::SetDescriptorHeaps");
    VALUE("This", note_object(This));
    VALUE("NumDescriptorHeaps", note_unsigned(NumDescriptorHeaps));
    EACH("ppDescriptorHeaps", ppDescriptorHeaps, NumDescriptorHeaps, note_object(((void *const *)ppDescriptorHeaps)[at]));
    ((const ID3D12GraphicsCommandListVtbl *)of_the_glue(This))->SetDescriptorHeaps(This, NumDescriptorHeaps, ppDescriptorHeaps);
    handing_out("ID3D12GraphicsCommandList::SetDescriptorHeaps");
}

static void STDMETHODCALLTYPE between_ID3D12GraphicsCommandList_SetComputeRootSignature(void *This, void * pRootSignature) {
    giving("ID3D12GraphicsCommandList::SetComputeRootSignature");
    VALUE("This", note_object(This));
    VALUE("pRootSignature", note_object(pRootSignature));
    ((const ID3D12GraphicsCommandListVtbl *)of_the_glue(This))->SetComputeRootSignature(This, pRootSignature);
    handing_out("ID3D12GraphicsCommandList::SetComputeRootSignature");
}

static void STDMETHODCALLTYPE between_ID3D12GraphicsCommandList_SetGraphicsRootSignature(void *This, void * pRootSignature) {
    giving("ID3D12GraphicsCommandList::SetGraphicsRootSignature");
    VALUE("This", note_object(This));
    VALUE("pRootSignature", note_object(pRootSignature));
    ((const ID3D12GraphicsCommandListVtbl *)of_the_glue(This))->SetGraphicsRootSignature(This, pRootSignature);
    handing_out("ID3D12GraphicsCommandList::SetGraphicsRootSignature");
}

static void STDMETHODCALLTYPE between_ID3D12GraphicsCommandList_SetComputeRootDescriptorTable(void *This, uint32_t RootParameterIndex, D3D12_GPU_DESCRIPTOR_HANDLE BaseDescriptor) {
    giving("ID3D12GraphicsCommandList::SetComputeRootDescriptorTable");
    VALUE("This", note_object(This));
    ((const ID3D12GraphicsCommandListVtbl *)of_the_glue(This))->SetComputeRootDescriptorTable(This, RootParameterIndex, BaseDescriptor);
    handing_out("ID3D12GraphicsCommandList::SetComputeRootDescriptorTable");
}

static void STDMETHODCALLTYPE between_ID3D12GraphicsCommandList_SetGraphicsRootDescriptorTable(void *This, uint32_t RootParameterIndex, D3D12_GPU_DESCRIPTOR_HANDLE BaseDescriptor) {
    giving("ID3D12GraphicsCommandList::SetGraphicsRootDescriptorTable");
    VALUE("This", note_object(This));
    VALUE("RootParameterIndex", note_unsigned(RootParameterIndex));
    VALUE("BaseDescriptor", read_D3D12_GPU_DESCRIPTOR_HANDLE(&BaseDescriptor));
    ((const ID3D12GraphicsCommandListVtbl *)of_the_glue(This))->SetGraphicsRootDescriptorTable(This, RootParameterIndex, BaseDescriptor);
    handing_out("ID3D12GraphicsCommandList::SetGraphicsRootDescriptorTable");
}

static void STDMETHODCALLTYPE between_ID3D12GraphicsCommandList_SetComputeRoot32BitConstant(void *This, uint32_t RootParameterIndex, uint32_t SrcData, uint32_t DestOffsetIn32BitValues) {
    giving("ID3D12GraphicsCommandList::SetComputeRoot32BitConstant");
    VALUE("This", note_object(This));
    ((const ID3D12GraphicsCommandListVtbl *)of_the_glue(This))->SetComputeRoot32BitConstant(This, RootParameterIndex, SrcData, DestOffsetIn32BitValues);
    handing_out("ID3D12GraphicsCommandList::SetComputeRoot32BitConstant");
}

static void STDMETHODCALLTYPE between_ID3D12GraphicsCommandList_SetGraphicsRoot32BitConstant(void *This, uint32_t RootParameterIndex, uint32_t SrcData, uint32_t DestOffsetIn32BitValues) {
    giving("ID3D12GraphicsCommandList::SetGraphicsRoot32BitConstant");
    VALUE("This", note_object(This));
    ((const ID3D12GraphicsCommandListVtbl *)of_the_glue(This))->SetGraphicsRoot32BitConstant(This, RootParameterIndex, SrcData, DestOffsetIn32BitValues);
    handing_out("ID3D12GraphicsCommandList::SetGraphicsRoot32BitConstant");
}

static void STDMETHODCALLTYPE between_ID3D12GraphicsCommandList_SetComputeRoot32BitConstants(void *This, uint32_t RootParameterIndex, uint32_t Num32BitValuesToSet, void * pSrcData, uint32_t DestOffsetIn32BitValues) {
    giving("ID3D12GraphicsCommandList::SetComputeRoot32BitConstants");
    VALUE("This", note_object(This));
    ((const ID3D12GraphicsCommandListVtbl *)of_the_glue(This))->SetComputeRoot32BitConstants(This, RootParameterIndex, Num32BitValuesToSet, pSrcData, DestOffsetIn32BitValues);
    handing_out("ID3D12GraphicsCommandList::SetComputeRoot32BitConstants");
}

static void STDMETHODCALLTYPE between_ID3D12GraphicsCommandList_SetGraphicsRoot32BitConstants(void *This, uint32_t RootParameterIndex, uint32_t Num32BitValuesToSet, void * pSrcData, uint32_t DestOffsetIn32BitValues) {
    giving("ID3D12GraphicsCommandList::SetGraphicsRoot32BitConstants");
    VALUE("This", note_object(This));
    ((const ID3D12GraphicsCommandListVtbl *)of_the_glue(This))->SetGraphicsRoot32BitConstants(This, RootParameterIndex, Num32BitValuesToSet, pSrcData, DestOffsetIn32BitValues);
    handing_out("ID3D12GraphicsCommandList::SetGraphicsRoot32BitConstants");
}

static void STDMETHODCALLTYPE between_ID3D12GraphicsCommandList_SetComputeRootConstantBufferView(void *This, uint32_t RootParameterIndex, uint64_t BufferLocation) {
    giving("ID3D12GraphicsCommandList::SetComputeRootConstantBufferView");
    VALUE("This", note_object(This));
    VALUE("RootParameterIndex", note_unsigned(RootParameterIndex));
    VALUE("BufferLocation", note_unsigned(BufferLocation));
    ((const ID3D12GraphicsCommandListVtbl *)of_the_glue(This))->SetComputeRootConstantBufferView(This, RootParameterIndex, BufferLocation);
    handing_out("ID3D12GraphicsCommandList::SetComputeRootConstantBufferView");
}

static void STDMETHODCALLTYPE between_ID3D12GraphicsCommandList_SetGraphicsRootConstantBufferView(void *This, uint32_t RootParameterIndex, uint64_t BufferLocation) {
    giving("ID3D12GraphicsCommandList::SetGraphicsRootConstantBufferView");
    VALUE("This", note_object(This));
    VALUE("RootParameterIndex", note_unsigned(RootParameterIndex));
    VALUE("BufferLocation", note_unsigned(BufferLocation));
    ((const ID3D12GraphicsCommandListVtbl *)of_the_glue(This))->SetGraphicsRootConstantBufferView(This, RootParameterIndex, BufferLocation);
    handing_out("ID3D12GraphicsCommandList::SetGraphicsRootConstantBufferView");
}

static void STDMETHODCALLTYPE between_ID3D12GraphicsCommandList_SetComputeRootShaderResourceView(void *This, uint32_t RootParameterIndex, uint64_t BufferLocation) {
    giving("ID3D12GraphicsCommandList::SetComputeRootShaderResourceView");
    VALUE("This", note_object(This));
    ((const ID3D12GraphicsCommandListVtbl *)of_the_glue(This))->SetComputeRootShaderResourceView(This, RootParameterIndex, BufferLocation);
    handing_out("ID3D12GraphicsCommandList::SetComputeRootShaderResourceView");
}

static void STDMETHODCALLTYPE between_ID3D12GraphicsCommandList_SetGraphicsRootShaderResourceView(void *This, uint32_t RootParameterIndex, uint64_t BufferLocation) {
    giving("ID3D12GraphicsCommandList::SetGraphicsRootShaderResourceView");
    VALUE("This", note_object(This));
    ((const ID3D12GraphicsCommandListVtbl *)of_the_glue(This))->SetGraphicsRootShaderResourceView(This, RootParameterIndex, BufferLocation);
    handing_out("ID3D12GraphicsCommandList::SetGraphicsRootShaderResourceView");
}

static void STDMETHODCALLTYPE between_ID3D12GraphicsCommandList_SetComputeRootUnorderedAccessView(void *This, uint32_t RootParameterIndex, uint64_t BufferLocation) {
    giving("ID3D12GraphicsCommandList::SetComputeRootUnorderedAccessView");
    VALUE("This", note_object(This));
    VALUE("RootParameterIndex", note_unsigned(RootParameterIndex));
    VALUE("BufferLocation", note_unsigned(BufferLocation));
    ((const ID3D12GraphicsCommandListVtbl *)of_the_glue(This))->SetComputeRootUnorderedAccessView(This, RootParameterIndex, BufferLocation);
    handing_out("ID3D12GraphicsCommandList::SetComputeRootUnorderedAccessView");
}

static void STDMETHODCALLTYPE between_ID3D12GraphicsCommandList_SetGraphicsRootUnorderedAccessView(void *This, uint32_t RootParameterIndex, uint64_t BufferLocation) {
    giving("ID3D12GraphicsCommandList::SetGraphicsRootUnorderedAccessView");
    VALUE("This", note_object(This));
    ((const ID3D12GraphicsCommandListVtbl *)of_the_glue(This))->SetGraphicsRootUnorderedAccessView(This, RootParameterIndex, BufferLocation);
    handing_out("ID3D12GraphicsCommandList::SetGraphicsRootUnorderedAccessView");
}

static void STDMETHODCALLTYPE between_ID3D12GraphicsCommandList_IASetIndexBuffer(void *This, void * pView) {
    giving("ID3D12GraphicsCommandList::IASetIndexBuffer");
    VALUE("This", note_object(This));
    ONE("pView", pView, read_D3D12_INDEX_BUFFER_VIEW(&((const D3D12_INDEX_BUFFER_VIEW *)pView)[0]));
    ((const ID3D12GraphicsCommandListVtbl *)of_the_glue(This))->IASetIndexBuffer(This, pView);
    handing_out("ID3D12GraphicsCommandList::IASetIndexBuffer");
}

static void STDMETHODCALLTYPE between_ID3D12GraphicsCommandList_IASetVertexBuffers(void *This, uint32_t StartSlot, uint32_t NumViews, void * pViews) {
    giving("ID3D12GraphicsCommandList::IASetVertexBuffers");
    VALUE("This", note_object(This));
    VALUE("StartSlot", note_unsigned(StartSlot));
    VALUE("NumViews", note_unsigned(NumViews));
    EACH("pViews", pViews, NumViews, read_D3D12_VERTEX_BUFFER_VIEW(&((const D3D12_VERTEX_BUFFER_VIEW *)pViews)[at]));
    ((const ID3D12GraphicsCommandListVtbl *)of_the_glue(This))->IASetVertexBuffers(This, StartSlot, NumViews, pViews);
    handing_out("ID3D12GraphicsCommandList::IASetVertexBuffers");
}

static void STDMETHODCALLTYPE between_ID3D12GraphicsCommandList_SOSetTargets(void *This, uint32_t StartSlot, uint32_t NumViews, void * pViews) {
    giving("ID3D12GraphicsCommandList::SOSetTargets");
    VALUE("This", note_object(This));
    VALUE("StartSlot", note_unsigned(StartSlot));
    VALUE("NumViews", note_unsigned(NumViews));
    EACH("pViews", pViews, NumViews, read_D3D12_STREAM_OUTPUT_BUFFER_VIEW(&((const D3D12_STREAM_OUTPUT_BUFFER_VIEW *)pViews)[at]));
    ((const ID3D12GraphicsCommandListVtbl *)of_the_glue(This))->SOSetTargets(This, StartSlot, NumViews, pViews);
    handing_out("ID3D12GraphicsCommandList::SOSetTargets");
}

static void STDMETHODCALLTYPE between_ID3D12GraphicsCommandList_OMSetRenderTargets(void *This, uint32_t NumRenderTargetDescriptors, void * pRenderTargetDescriptors, int32_t RTsSingleHandleToDescriptorRange, void * pDepthStencilDescriptor) {
    giving("ID3D12GraphicsCommandList::OMSetRenderTargets");
    VALUE("This", note_object(This));
    VALUE("NumRenderTargetDescriptors", note_unsigned(NumRenderTargetDescriptors));
    EACH("pRenderTargetDescriptors", pRenderTargetDescriptors, NumRenderTargetDescriptors, read_D3D12_CPU_DESCRIPTOR_HANDLE(&((const D3D12_CPU_DESCRIPTOR_HANDLE *)pRenderTargetDescriptors)[at]));
    VALUE("RTsSingleHandleToDescriptorRange", note_signed(RTsSingleHandleToDescriptorRange));
    ONE("pDepthStencilDescriptor", pDepthStencilDescriptor, read_D3D12_CPU_DESCRIPTOR_HANDLE(&((const D3D12_CPU_DESCRIPTOR_HANDLE *)pDepthStencilDescriptor)[0]));
    ((const ID3D12GraphicsCommandListVtbl *)of_the_glue(This))->OMSetRenderTargets(This, NumRenderTargetDescriptors, pRenderTargetDescriptors, RTsSingleHandleToDescriptorRange, pDepthStencilDescriptor);
    handing_out("ID3D12GraphicsCommandList::OMSetRenderTargets");
}

static void STDMETHODCALLTYPE between_ID3D12GraphicsCommandList_ClearDepthStencilView(void *This, D3D12_CPU_DESCRIPTOR_HANDLE DepthStencilView, int32_t ClearFlags, float Depth, uint8_t Stencil, uint32_t NumRects, void * pRects) {
    giving("ID3D12GraphicsCommandList::ClearDepthStencilView");
    VALUE("This", note_object(This));
    ((const ID3D12GraphicsCommandListVtbl *)of_the_glue(This))->ClearDepthStencilView(This, DepthStencilView, ClearFlags, Depth, Stencil, NumRects, pRects);
    handing_out("ID3D12GraphicsCommandList::ClearDepthStencilView");
}

static void STDMETHODCALLTYPE between_ID3D12GraphicsCommandList_ClearRenderTargetView(void *This, D3D12_CPU_DESCRIPTOR_HANDLE RenderTargetView, void * ColorRGBA, uint32_t NumRects, void * pRects) {
    giving("ID3D12GraphicsCommandList::ClearRenderTargetView");
    VALUE("This", note_object(This));
    VALUE("RenderTargetView", read_D3D12_CPU_DESCRIPTOR_HANDLE(&RenderTargetView));
    EACH("ColorRGBA", ColorRGBA, 4, note_float(((const float *)ColorRGBA)[at]));
    VALUE("NumRects", note_unsigned(NumRects));
    EACH("pRects", pRects, NumRects, read_RECT(&((const RECT *)pRects)[at]));
    ((const ID3D12GraphicsCommandListVtbl *)of_the_glue(This))->ClearRenderTargetView(This, RenderTargetView, ColorRGBA, NumRects, pRects);
    handing_out("ID3D12GraphicsCommandList::ClearRenderTargetView");
}

static void STDMETHODCALLTYPE between_ID3D12GraphicsCommandList_ClearUnorderedAccessViewUint(void *This, D3D12_GPU_DESCRIPTOR_HANDLE ViewGPUHandleInCurrentHeap, D3D12_CPU_DESCRIPTOR_HANDLE ViewCPUHandle, void * pResource, void * Values, uint32_t NumRects, void * pRects) {
    giving("ID3D12GraphicsCommandList::ClearUnorderedAccessViewUint");
    VALUE("This", note_object(This));
    ((const ID3D12GraphicsCommandListVtbl *)of_the_glue(This))->ClearUnorderedAccessViewUint(This, ViewGPUHandleInCurrentHeap, ViewCPUHandle, pResource, Values, NumRects, pRects);
    handing_out("ID3D12GraphicsCommandList::ClearUnorderedAccessViewUint");
}

static void STDMETHODCALLTYPE between_ID3D12GraphicsCommandList_ClearUnorderedAccessViewFloat(void *This, D3D12_GPU_DESCRIPTOR_HANDLE ViewGPUHandleInCurrentHeap, D3D12_CPU_DESCRIPTOR_HANDLE ViewCPUHandle, void * pResource, void * Values, uint32_t NumRects, void * pRects) {
    giving("ID3D12GraphicsCommandList::ClearUnorderedAccessViewFloat");
    VALUE("This", note_object(This));
    ((const ID3D12GraphicsCommandListVtbl *)of_the_glue(This))->ClearUnorderedAccessViewFloat(This, ViewGPUHandleInCurrentHeap, ViewCPUHandle, pResource, Values, NumRects, pRects);
    handing_out("ID3D12GraphicsCommandList::ClearUnorderedAccessViewFloat");
}

static void STDMETHODCALLTYPE between_ID3D12GraphicsCommandList_DiscardResource(void *This, void * pResource, void * pRegion) {
    giving("ID3D12GraphicsCommandList::DiscardResource");
    VALUE("This", note_object(This));
    ((const ID3D12GraphicsCommandListVtbl *)of_the_glue(This))->DiscardResource(This, pResource, pRegion);
    handing_out("ID3D12GraphicsCommandList::DiscardResource");
}

static void STDMETHODCALLTYPE between_ID3D12GraphicsCommandList_BeginQuery(void *This, void * pQueryHeap, int32_t Type, uint32_t Index) {
    giving("ID3D12GraphicsCommandList::BeginQuery");
    VALUE("This", note_object(This));
    VALUE("pQueryHeap", note_object(pQueryHeap));
    VALUE("Type", note_signed(Type));
    VALUE("Index", note_unsigned(Index));
    ((const ID3D12GraphicsCommandListVtbl *)of_the_glue(This))->BeginQuery(This, pQueryHeap, Type, Index);
    handing_out("ID3D12GraphicsCommandList::BeginQuery");
}

static void STDMETHODCALLTYPE between_ID3D12GraphicsCommandList_EndQuery(void *This, void * pQueryHeap, int32_t Type, uint32_t Index) {
    giving("ID3D12GraphicsCommandList::EndQuery");
    VALUE("This", note_object(This));
    VALUE("pQueryHeap", note_object(pQueryHeap));
    VALUE("Type", note_signed(Type));
    VALUE("Index", note_unsigned(Index));
    ((const ID3D12GraphicsCommandListVtbl *)of_the_glue(This))->EndQuery(This, pQueryHeap, Type, Index);
    handing_out("ID3D12GraphicsCommandList::EndQuery");
}

static void STDMETHODCALLTYPE between_ID3D12GraphicsCommandList_ResolveQueryData(void *This, void * pQueryHeap, int32_t Type, uint32_t StartIndex, uint32_t NumQueries, void * pDestinationBuffer, uint64_t AlignedDestinationBufferOffset) {
    giving("ID3D12GraphicsCommandList::ResolveQueryData");
    VALUE("This", note_object(This));
    VALUE("pQueryHeap", note_object(pQueryHeap));
    VALUE("Type", note_signed(Type));
    VALUE("StartIndex", note_unsigned(StartIndex));
    VALUE("NumQueries", note_unsigned(NumQueries));
    VALUE("pDestinationBuffer", note_object(pDestinationBuffer));
    VALUE("AlignedDestinationBufferOffset", note_unsigned(AlignedDestinationBufferOffset));
    ((const ID3D12GraphicsCommandListVtbl *)of_the_glue(This))->ResolveQueryData(This, pQueryHeap, Type, StartIndex, NumQueries, pDestinationBuffer, AlignedDestinationBufferOffset);
    handing_out("ID3D12GraphicsCommandList::ResolveQueryData");
}

static void STDMETHODCALLTYPE between_ID3D12GraphicsCommandList_SetPredication(void *This, void * pBuffer, uint64_t AlignedBufferOffset, int32_t Operation) {
    giving("ID3D12GraphicsCommandList::SetPredication");
    VALUE("This", note_object(This));
    ((const ID3D12GraphicsCommandListVtbl *)of_the_glue(This))->SetPredication(This, pBuffer, AlignedBufferOffset, Operation);
    handing_out("ID3D12GraphicsCommandList::SetPredication");
}

static void STDMETHODCALLTYPE between_ID3D12GraphicsCommandList_SetMarker(void *This, uint32_t Metadata, void * pData, uint32_t Size) {
    giving("ID3D12GraphicsCommandList::SetMarker");
    VALUE("This", note_object(This));
    ((const ID3D12GraphicsCommandListVtbl *)of_the_glue(This))->SetMarker(This, Metadata, pData, Size);
    handing_out("ID3D12GraphicsCommandList::SetMarker");
}

static void STDMETHODCALLTYPE between_ID3D12GraphicsCommandList_BeginEvent(void *This, uint32_t Metadata, void * pData, uint32_t Size) {
    giving("ID3D12GraphicsCommandList::BeginEvent");
    VALUE("This", note_object(This));
    ((const ID3D12GraphicsCommandListVtbl *)of_the_glue(This))->BeginEvent(This, Metadata, pData, Size);
    handing_out("ID3D12GraphicsCommandList::BeginEvent");
}

static void STDMETHODCALLTYPE between_ID3D12GraphicsCommandList_EndEvent(void *This) {
    giving("ID3D12GraphicsCommandList::EndEvent");
    VALUE("This", note_object(This));
    ((const ID3D12GraphicsCommandListVtbl *)of_the_glue(This))->EndEvent(This);
    handing_out("ID3D12GraphicsCommandList::EndEvent");
}

static void STDMETHODCALLTYPE between_ID3D12GraphicsCommandList_ExecuteIndirect(void *This, void * pCommandSignature, uint32_t MaxCommandCount, void * pArgumentBuffer, uint64_t ArgumentBufferOffset, void * pCountBuffer, uint64_t CountBufferOffset) {
    giving("ID3D12GraphicsCommandList::ExecuteIndirect");
    VALUE("This", note_object(This));
    ((const ID3D12GraphicsCommandListVtbl *)of_the_glue(This))->ExecuteIndirect(This, pCommandSignature, MaxCommandCount, pArgumentBuffer, ArgumentBufferOffset, pCountBuffer, CountBufferOffset);
    handing_out("ID3D12GraphicsCommandList::ExecuteIndirect");
}

static int32_t STDMETHODCALLTYPE between_ID3D12PipelineState_GetCachedBlob(void *This, void * ppBlob) {
    giving("ID3D12PipelineState::GetCachedBlob");
    VALUE("This", note_object(This));
    int32_t answer = ((const ID3D12PipelineStateVtbl *)of_the_glue(This))->GetCachedBlob(This, ppBlob);
    handing_out("ID3D12PipelineState::GetCachedBlob");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D12Resource_Map(void *This, uint32_t Subresource, void * pReadRange, void * ppData) {
    giving("ID3D12Resource::Map");
    VALUE("This", note_object(This));
    VALUE("Subresource", note_unsigned(Subresource));
    ONE("pReadRange", pReadRange, read_D3D12_RANGE(&((const D3D12_RANGE *)pReadRange)[0]));
    int32_t answer = ((const ID3D12ResourceVtbl *)of_the_glue(This))->Map(This, Subresource, pReadRange, ppData);
    handing_out("ID3D12Resource::Map");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("ppData", ppData, note_object(((void *const *)ppData)[0]));
    return answer;
}

static void STDMETHODCALLTYPE between_ID3D12Resource_Unmap(void *This, uint32_t Subresource, void * pWrittenRange) {
    giving("ID3D12Resource::Unmap");
    VALUE("This", note_object(This));
    VALUE("Subresource", note_unsigned(Subresource));
    ONE("pWrittenRange", pWrittenRange, read_D3D12_RANGE(&((const D3D12_RANGE *)pWrittenRange)[0]));
    ((const ID3D12ResourceVtbl *)of_the_glue(This))->Unmap(This, Subresource, pWrittenRange);
    handing_out("ID3D12Resource::Unmap");
}

static void STDMETHODCALLTYPE between_ID3D12Resource_GetDesc(void *This, void * RetVal) {
    giving("ID3D12Resource::GetDesc");
    VALUE("This", note_object(This));
    ((const ID3D12ResourceVtbl *)of_the_glue(This))->GetDesc(This, RetVal);
    handing_out("ID3D12Resource::GetDesc");
    ONE("RetVal", RetVal, read_D3D12_RESOURCE_DESC(&((const D3D12_RESOURCE_DESC *)RetVal)[0]));
}

static uint64_t STDMETHODCALLTYPE between_ID3D12Resource_GetGPUVirtualAddress(void *This) {
    giving("ID3D12Resource::GetGPUVirtualAddress");
    VALUE("This", note_object(This));
    uint64_t answer = ((const ID3D12ResourceVtbl *)of_the_glue(This))->GetGPUVirtualAddress(This);
    handing_out("ID3D12Resource::GetGPUVirtualAddress");
    VALUE("return", note_unsigned(answer));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D12Resource_WriteToSubresource(void *This, uint32_t DstSubresource, void * pDstBox, void * pSrcData, uint32_t SrcRowPitch, uint32_t SrcDepthPitch) {
    giving("ID3D12Resource::WriteToSubresource");
    VALUE("This", note_object(This));
    int32_t answer = ((const ID3D12ResourceVtbl *)of_the_glue(This))->WriteToSubresource(This, DstSubresource, pDstBox, pSrcData, SrcRowPitch, SrcDepthPitch);
    handing_out("ID3D12Resource::WriteToSubresource");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D12Resource_ReadFromSubresource(void *This, void * pDstData, uint32_t DstRowPitch, uint32_t DstDepthPitch, uint32_t SrcSubresource, void * pSrcBox) {
    giving("ID3D12Resource::ReadFromSubresource");
    VALUE("This", note_object(This));
    int32_t answer = ((const ID3D12ResourceVtbl *)of_the_glue(This))->ReadFromSubresource(This, pDstData, DstRowPitch, DstDepthPitch, SrcSubresource, pSrcBox);
    handing_out("ID3D12Resource::ReadFromSubresource");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D12Resource_GetHeapProperties(void *This, void * pHeapProperties, void * pHeapFlags) {
    giving("ID3D12Resource::GetHeapProperties");
    VALUE("This", note_object(This));
    int32_t answer = ((const ID3D12ResourceVtbl *)of_the_glue(This))->GetHeapProperties(This, pHeapProperties, pHeapFlags);
    handing_out("ID3D12Resource::GetHeapProperties");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

int32_t STDMETHODCALLTYPE between_D3D12CreateDevice(void * pAdapter, int32_t MinimumFeatureLevel, void * riid, void * ppDevice) {
    giving("D3D12CreateDevice");
    VALUE("pAdapter", note_object(pAdapter));
    VALUE("MinimumFeatureLevel", note_signed(MinimumFeatureLevel));
    ONE("riid", riid, note_id(&((const GUID *)riid)[0]));
    int32_t answer = ((__typeof__(&D3D12CreateDevice))exports_direct3d_12[0])(pAdapter, MinimumFeatureLevel, riid, ppDevice);
    handing_out("D3D12CreateDevice");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("ppDevice", ppDevice, note_object(((void *const *)ppDevice)[0]));
    ADOPT(ppDevice, 1, riid);
    return answer;
}

static void fill_ID3D12Object(void *table) {
    fill_IUnknown(table);
    ID3D12ObjectVtbl *entries = table;
    (void)entries;
    ENTRY(entries, GetPrivateData, between_ID3D12Object_GetPrivateData);
    ENTRY(entries, SetPrivateData, between_ID3D12Object_SetPrivateData);
    ENTRY(entries, SetPrivateDataInterface, between_ID3D12Object_SetPrivateDataInterface);
    ENTRY(entries, SetName, between_ID3D12Object_SetName);
}

static void fill_ID3D12Device(void *table) {
    fill_ID3D12Object(table);
    ID3D12DeviceVtbl *entries = table;
    (void)entries;
    ENTRY(entries, GetNodeCount, between_ID3D12Device_GetNodeCount);
    ENTRY(entries, CreateCommandQueue, between_ID3D12Device_CreateCommandQueue);
    ENTRY(entries, CreateCommandAllocator, between_ID3D12Device_CreateCommandAllocator);
    ENTRY(entries, CreateGraphicsPipelineState, between_ID3D12Device_CreateGraphicsPipelineState);
    ENTRY(entries, CreateComputePipelineState, between_ID3D12Device_CreateComputePipelineState);
    ENTRY(entries, CreateCommandList, between_ID3D12Device_CreateCommandList);
    ENTRY(entries, CheckFeatureSupport, between_ID3D12Device_CheckFeatureSupport);
    ENTRY(entries, CreateDescriptorHeap, between_ID3D12Device_CreateDescriptorHeap);
    ENTRY(entries, GetDescriptorHandleIncrementSize, between_ID3D12Device_GetDescriptorHandleIncrementSize);
    ENTRY(entries, CreateRootSignature, between_ID3D12Device_CreateRootSignature);
    ENTRY(entries, CreateConstantBufferView, between_ID3D12Device_CreateConstantBufferView);
    ENTRY(entries, CreateShaderResourceView, between_ID3D12Device_CreateShaderResourceView);
    ENTRY(entries, CreateUnorderedAccessView, between_ID3D12Device_CreateUnorderedAccessView);
    ENTRY(entries, CreateRenderTargetView, between_ID3D12Device_CreateRenderTargetView);
    ENTRY(entries, CreateDepthStencilView, between_ID3D12Device_CreateDepthStencilView);
    ENTRY(entries, CreateSampler, between_ID3D12Device_CreateSampler);
    ENTRY(entries, CopyDescriptors, between_ID3D12Device_CopyDescriptors);
    ENTRY(entries, CopyDescriptorsSimple, between_ID3D12Device_CopyDescriptorsSimple);
    ENTRY(entries, GetResourceAllocationInfo, between_ID3D12Device_GetResourceAllocationInfo);
    ENTRY(entries, GetCustomHeapProperties, between_ID3D12Device_GetCustomHeapProperties);
    ENTRY(entries, CreateCommittedResource, between_ID3D12Device_CreateCommittedResource);
    ENTRY(entries, CreateHeap, between_ID3D12Device_CreateHeap);
    ENTRY(entries, CreatePlacedResource, between_ID3D12Device_CreatePlacedResource);
    ENTRY(entries, CreateReservedResource, between_ID3D12Device_CreateReservedResource);
    ENTRY(entries, CreateSharedHandle, between_ID3D12Device_CreateSharedHandle);
    ENTRY(entries, OpenSharedHandle, between_ID3D12Device_OpenSharedHandle);
    ENTRY(entries, OpenSharedHandleByName, between_ID3D12Device_OpenSharedHandleByName);
    ENTRY(entries, MakeResident, between_ID3D12Device_MakeResident);
    ENTRY(entries, Evict, between_ID3D12Device_Evict);
    ENTRY(entries, CreateFence, between_ID3D12Device_CreateFence);
    ENTRY(entries, GetDeviceRemovedReason, between_ID3D12Device_GetDeviceRemovedReason);
    ENTRY(entries, GetCopyableFootprints, between_ID3D12Device_GetCopyableFootprints);
    ENTRY(entries, CreateQueryHeap, between_ID3D12Device_CreateQueryHeap);
    ENTRY(entries, SetStablePowerState, between_ID3D12Device_SetStablePowerState);
    ENTRY(entries, CreateCommandSignature, between_ID3D12Device_CreateCommandSignature);
    ENTRY(entries, GetResourceTiling, between_ID3D12Device_GetResourceTiling);
    ENTRY(entries, GetAdapterLuid, between_ID3D12Device_GetAdapterLuid);
}

static void fill_ID3D12DeviceChild(void *table) {
    fill_ID3D12Object(table);
    ID3D12DeviceChildVtbl *entries = table;
    (void)entries;
    ENTRY(entries, GetDevice, between_ID3D12DeviceChild_GetDevice);
}

static void fill_ID3D12CommandList(void *table) {
    fill_ID3D12DeviceChild(table);
    ID3D12CommandListVtbl *entries = table;
    (void)entries;
    ENTRY(entries, GetType, between_ID3D12CommandList_GetType);
}

static void fill_ID3D12Pageable(void *table) {
    fill_ID3D12DeviceChild(table);
    ID3D12PageableVtbl *entries = table;
    (void)entries;
}

static void fill_ID3D12RootSignature(void *table) {
    fill_ID3D12DeviceChild(table);
    ID3D12RootSignatureVtbl *entries = table;
    (void)entries;
}

static void fill_ID3D12CommandAllocator(void *table) {
    fill_ID3D12Pageable(table);
    ID3D12CommandAllocatorVtbl *entries = table;
    (void)entries;
    ENTRY(entries, Reset, between_ID3D12CommandAllocator_Reset);
}

static void fill_ID3D12CommandQueue(void *table) {
    fill_ID3D12Pageable(table);
    ID3D12CommandQueueVtbl *entries = table;
    (void)entries;
    ENTRY(entries, UpdateTileMappings, between_ID3D12CommandQueue_UpdateTileMappings);
    ENTRY(entries, CopyTileMappings, between_ID3D12CommandQueue_CopyTileMappings);
    ENTRY(entries, ExecuteCommandLists, between_ID3D12CommandQueue_ExecuteCommandLists);
    ENTRY(entries, SetMarker, between_ID3D12CommandQueue_SetMarker);
    ENTRY(entries, BeginEvent, between_ID3D12CommandQueue_BeginEvent);
    ENTRY(entries, EndEvent, between_ID3D12CommandQueue_EndEvent);
    ENTRY(entries, Signal, between_ID3D12CommandQueue_Signal);
    ENTRY(entries, Wait, between_ID3D12CommandQueue_Wait);
    ENTRY(entries, GetTimestampFrequency, between_ID3D12CommandQueue_GetTimestampFrequency);
    ENTRY(entries, GetClockCalibration, between_ID3D12CommandQueue_GetClockCalibration);
    ENTRY(entries, GetDesc, between_ID3D12CommandQueue_GetDesc);
}

static void fill_ID3D12DescriptorHeap(void *table) {
    fill_ID3D12Pageable(table);
    ID3D12DescriptorHeapVtbl *entries = table;
    (void)entries;
    ENTRY(entries, GetDesc, between_ID3D12DescriptorHeap_GetDesc);
    ENTRY(entries, GetCPUDescriptorHandleForHeapStart, between_ID3D12DescriptorHeap_GetCPUDescriptorHandleForHeapStart);
    ENTRY(entries, GetGPUDescriptorHandleForHeapStart, between_ID3D12DescriptorHeap_GetGPUDescriptorHandleForHeapStart);
}

static void fill_ID3D12Fence(void *table) {
    fill_ID3D12Pageable(table);
    ID3D12FenceVtbl *entries = table;
    (void)entries;
    ENTRY(entries, GetCompletedValue, between_ID3D12Fence_GetCompletedValue);
    ENTRY(entries, SetEventOnCompletion, between_ID3D12Fence_SetEventOnCompletion);
    ENTRY(entries, Signal, between_ID3D12Fence_Signal);
}

static void fill_ID3D12GraphicsCommandList(void *table) {
    fill_ID3D12CommandList(table);
    ID3D12GraphicsCommandListVtbl *entries = table;
    (void)entries;
    ENTRY(entries, Close, between_ID3D12GraphicsCommandList_Close);
    ENTRY(entries, Reset, between_ID3D12GraphicsCommandList_Reset);
    ENTRY(entries, ClearState, between_ID3D12GraphicsCommandList_ClearState);
    ENTRY(entries, DrawInstanced, between_ID3D12GraphicsCommandList_DrawInstanced);
    ENTRY(entries, DrawIndexedInstanced, between_ID3D12GraphicsCommandList_DrawIndexedInstanced);
    ENTRY(entries, Dispatch, between_ID3D12GraphicsCommandList_Dispatch);
    ENTRY(entries, CopyBufferRegion, between_ID3D12GraphicsCommandList_CopyBufferRegion);
    ENTRY(entries, CopyTextureRegion, between_ID3D12GraphicsCommandList_CopyTextureRegion);
    ENTRY(entries, CopyResource, between_ID3D12GraphicsCommandList_CopyResource);
    ENTRY(entries, CopyTiles, between_ID3D12GraphicsCommandList_CopyTiles);
    ENTRY(entries, ResolveSubresource, between_ID3D12GraphicsCommandList_ResolveSubresource);
    ENTRY(entries, IASetPrimitiveTopology, between_ID3D12GraphicsCommandList_IASetPrimitiveTopology);
    ENTRY(entries, RSSetViewports, between_ID3D12GraphicsCommandList_RSSetViewports);
    ENTRY(entries, RSSetScissorRects, between_ID3D12GraphicsCommandList_RSSetScissorRects);
    ENTRY(entries, OMSetBlendFactor, between_ID3D12GraphicsCommandList_OMSetBlendFactor);
    ENTRY(entries, OMSetStencilRef, between_ID3D12GraphicsCommandList_OMSetStencilRef);
    ENTRY(entries, SetPipelineState, between_ID3D12GraphicsCommandList_SetPipelineState);
    ENTRY(entries, ResourceBarrier, between_ID3D12GraphicsCommandList_ResourceBarrier);
    ENTRY(entries, ExecuteBundle, between_ID3D12GraphicsCommandList_ExecuteBundle);
    ENTRY(entries, SetDescriptorHeaps, between_ID3D12GraphicsCommandList_SetDescriptorHeaps);
    ENTRY(entries, SetComputeRootSignature, between_ID3D12GraphicsCommandList_SetComputeRootSignature);
    ENTRY(entries, SetGraphicsRootSignature, between_ID3D12GraphicsCommandList_SetGraphicsRootSignature);
    ENTRY(entries, SetComputeRootDescriptorTable, between_ID3D12GraphicsCommandList_SetComputeRootDescriptorTable);
    ENTRY(entries, SetGraphicsRootDescriptorTable, between_ID3D12GraphicsCommandList_SetGraphicsRootDescriptorTable);
    ENTRY(entries, SetComputeRoot32BitConstant, between_ID3D12GraphicsCommandList_SetComputeRoot32BitConstant);
    ENTRY(entries, SetGraphicsRoot32BitConstant, between_ID3D12GraphicsCommandList_SetGraphicsRoot32BitConstant);
    ENTRY(entries, SetComputeRoot32BitConstants, between_ID3D12GraphicsCommandList_SetComputeRoot32BitConstants);
    ENTRY(entries, SetGraphicsRoot32BitConstants, between_ID3D12GraphicsCommandList_SetGraphicsRoot32BitConstants);
    ENTRY(entries, SetComputeRootConstantBufferView, between_ID3D12GraphicsCommandList_SetComputeRootConstantBufferView);
    ENTRY(entries, SetGraphicsRootConstantBufferView, between_ID3D12GraphicsCommandList_SetGraphicsRootConstantBufferView);
    ENTRY(entries, SetComputeRootShaderResourceView, between_ID3D12GraphicsCommandList_SetComputeRootShaderResourceView);
    ENTRY(entries, SetGraphicsRootShaderResourceView, between_ID3D12GraphicsCommandList_SetGraphicsRootShaderResourceView);
    ENTRY(entries, SetComputeRootUnorderedAccessView, between_ID3D12GraphicsCommandList_SetComputeRootUnorderedAccessView);
    ENTRY(entries, SetGraphicsRootUnorderedAccessView, between_ID3D12GraphicsCommandList_SetGraphicsRootUnorderedAccessView);
    ENTRY(entries, IASetIndexBuffer, between_ID3D12GraphicsCommandList_IASetIndexBuffer);
    ENTRY(entries, IASetVertexBuffers, between_ID3D12GraphicsCommandList_IASetVertexBuffers);
    ENTRY(entries, SOSetTargets, between_ID3D12GraphicsCommandList_SOSetTargets);
    ENTRY(entries, OMSetRenderTargets, between_ID3D12GraphicsCommandList_OMSetRenderTargets);
    ENTRY(entries, ClearDepthStencilView, between_ID3D12GraphicsCommandList_ClearDepthStencilView);
    ENTRY(entries, ClearRenderTargetView, between_ID3D12GraphicsCommandList_ClearRenderTargetView);
    ENTRY(entries, ClearUnorderedAccessViewUint, between_ID3D12GraphicsCommandList_ClearUnorderedAccessViewUint);
    ENTRY(entries, ClearUnorderedAccessViewFloat, between_ID3D12GraphicsCommandList_ClearUnorderedAccessViewFloat);
    ENTRY(entries, DiscardResource, between_ID3D12GraphicsCommandList_DiscardResource);
    ENTRY(entries, BeginQuery, between_ID3D12GraphicsCommandList_BeginQuery);
    ENTRY(entries, EndQuery, between_ID3D12GraphicsCommandList_EndQuery);
    ENTRY(entries, ResolveQueryData, between_ID3D12GraphicsCommandList_ResolveQueryData);
    ENTRY(entries, SetPredication, between_ID3D12GraphicsCommandList_SetPredication);
    ENTRY(entries, SetMarker, between_ID3D12GraphicsCommandList_SetMarker);
    ENTRY(entries, BeginEvent, between_ID3D12GraphicsCommandList_BeginEvent);
    ENTRY(entries, EndEvent, between_ID3D12GraphicsCommandList_EndEvent);
    ENTRY(entries, ExecuteIndirect, between_ID3D12GraphicsCommandList_ExecuteIndirect);
}

static void fill_ID3D12PipelineState(void *table) {
    fill_ID3D12Pageable(table);
    ID3D12PipelineStateVtbl *entries = table;
    (void)entries;
    ENTRY(entries, GetCachedBlob, between_ID3D12PipelineState_GetCachedBlob);
}

static void fill_ID3D12QueryHeap(void *table) {
    fill_ID3D12Pageable(table);
    ID3D12QueryHeapVtbl *entries = table;
    (void)entries;
}

static void fill_ID3D12Resource(void *table) {
    fill_ID3D12Pageable(table);
    ID3D12ResourceVtbl *entries = table;
    (void)entries;
    ENTRY(entries, Map, between_ID3D12Resource_Map);
    ENTRY(entries, Unmap, between_ID3D12Resource_Unmap);
    ENTRY(entries, GetDesc, between_ID3D12Resource_GetDesc);
    ENTRY(entries, GetGPUVirtualAddress, between_ID3D12Resource_GetGPUVirtualAddress);
    ENTRY(entries, WriteToSubresource, between_ID3D12Resource_WriteToSubresource);
    ENTRY(entries, ReadFromSubresource, between_ID3D12Resource_ReadFromSubresource);
    ENTRY(entries, GetHeapProperties, between_ID3D12Resource_GetHeapProperties);
}

#define KNOWN_CALLS_DIRECT3D_12 \
    {&IID_ID3D12Object, fill_ID3D12Object}, \
    {&IID_ID3D12Device, fill_ID3D12Device}, \
    {&IID_ID3D12DeviceChild, fill_ID3D12DeviceChild}, \
    {&IID_ID3D12CommandList, fill_ID3D12CommandList}, \
    {&IID_ID3D12Pageable, fill_ID3D12Pageable}, \
    {&IID_ID3D12RootSignature, fill_ID3D12RootSignature}, \
    {&IID_ID3D12CommandAllocator, fill_ID3D12CommandAllocator}, \
    {&IID_ID3D12CommandQueue, fill_ID3D12CommandQueue}, \
    {&IID_ID3D12DescriptorHeap, fill_ID3D12DescriptorHeap}, \
    {&IID_ID3D12Fence, fill_ID3D12Fence}, \
    {&IID_ID3D12GraphicsCommandList, fill_ID3D12GraphicsCommandList}, \
    {&IID_ID3D12PipelineState, fill_ID3D12PipelineState}, \
    {&IID_ID3D12QueryHeap, fill_ID3D12QueryHeap}, \
    {&IID_ID3D12Resource, fill_ID3D12Resource}, \

#define ENTRIES_CALLS_DIRECT3D_12 \
    {"ID3D12Object::GetPrivateData", offsetof(ID3D12ObjectVtbl, GetPrivateData)}, \
    {"ID3D12Object::SetPrivateData", offsetof(ID3D12ObjectVtbl, SetPrivateData)}, \
    {"ID3D12Object::SetPrivateDataInterface", offsetof(ID3D12ObjectVtbl, SetPrivateDataInterface)}, \
    {"ID3D12Object::SetName", offsetof(ID3D12ObjectVtbl, SetName)}, \
    {"ID3D12Device::GetNodeCount", offsetof(ID3D12DeviceVtbl, GetNodeCount)}, \
    {"ID3D12Device::CreateCommandQueue", offsetof(ID3D12DeviceVtbl, CreateCommandQueue)}, \
    {"ID3D12Device::CreateCommandAllocator", offsetof(ID3D12DeviceVtbl, CreateCommandAllocator)}, \
    {"ID3D12Device::CreateGraphicsPipelineState", offsetof(ID3D12DeviceVtbl, CreateGraphicsPipelineState)}, \
    {"ID3D12Device::CreateComputePipelineState", offsetof(ID3D12DeviceVtbl, CreateComputePipelineState)}, \
    {"ID3D12Device::CreateCommandList", offsetof(ID3D12DeviceVtbl, CreateCommandList)}, \
    {"ID3D12Device::CheckFeatureSupport", offsetof(ID3D12DeviceVtbl, CheckFeatureSupport)}, \
    {"ID3D12Device::CreateDescriptorHeap", offsetof(ID3D12DeviceVtbl, CreateDescriptorHeap)}, \
    {"ID3D12Device::GetDescriptorHandleIncrementSize", offsetof(ID3D12DeviceVtbl, GetDescriptorHandleIncrementSize)}, \
    {"ID3D12Device::CreateRootSignature", offsetof(ID3D12DeviceVtbl, CreateRootSignature)}, \
    {"ID3D12Device::CreateConstantBufferView", offsetof(ID3D12DeviceVtbl, CreateConstantBufferView)}, \
    {"ID3D12Device::CreateShaderResourceView", offsetof(ID3D12DeviceVtbl, CreateShaderResourceView)}, \
    {"ID3D12Device::CreateUnorderedAccessView", offsetof(ID3D12DeviceVtbl, CreateUnorderedAccessView)}, \
    {"ID3D12Device::CreateRenderTargetView", offsetof(ID3D12DeviceVtbl, CreateRenderTargetView)}, \
    {"ID3D12Device::CreateDepthStencilView", offsetof(ID3D12DeviceVtbl, CreateDepthStencilView)}, \
    {"ID3D12Device::CreateSampler", offsetof(ID3D12DeviceVtbl, CreateSampler)}, \
    {"ID3D12Device::CopyDescriptors", offsetof(ID3D12DeviceVtbl, CopyDescriptors)}, \
    {"ID3D12Device::CopyDescriptorsSimple", offsetof(ID3D12DeviceVtbl, CopyDescriptorsSimple)}, \
    {"ID3D12Device::GetResourceAllocationInfo", offsetof(ID3D12DeviceVtbl, GetResourceAllocationInfo)}, \
    {"ID3D12Device::GetCustomHeapProperties", offsetof(ID3D12DeviceVtbl, GetCustomHeapProperties)}, \
    {"ID3D12Device::CreateCommittedResource", offsetof(ID3D12DeviceVtbl, CreateCommittedResource)}, \
    {"ID3D12Device::CreateHeap", offsetof(ID3D12DeviceVtbl, CreateHeap)}, \
    {"ID3D12Device::CreatePlacedResource", offsetof(ID3D12DeviceVtbl, CreatePlacedResource)}, \
    {"ID3D12Device::CreateReservedResource", offsetof(ID3D12DeviceVtbl, CreateReservedResource)}, \
    {"ID3D12Device::CreateSharedHandle", offsetof(ID3D12DeviceVtbl, CreateSharedHandle)}, \
    {"ID3D12Device::OpenSharedHandle", offsetof(ID3D12DeviceVtbl, OpenSharedHandle)}, \
    {"ID3D12Device::OpenSharedHandleByName", offsetof(ID3D12DeviceVtbl, OpenSharedHandleByName)}, \
    {"ID3D12Device::MakeResident", offsetof(ID3D12DeviceVtbl, MakeResident)}, \
    {"ID3D12Device::Evict", offsetof(ID3D12DeviceVtbl, Evict)}, \
    {"ID3D12Device::CreateFence", offsetof(ID3D12DeviceVtbl, CreateFence)}, \
    {"ID3D12Device::GetDeviceRemovedReason", offsetof(ID3D12DeviceVtbl, GetDeviceRemovedReason)}, \
    {"ID3D12Device::GetCopyableFootprints", offsetof(ID3D12DeviceVtbl, GetCopyableFootprints)}, \
    {"ID3D12Device::CreateQueryHeap", offsetof(ID3D12DeviceVtbl, CreateQueryHeap)}, \
    {"ID3D12Device::SetStablePowerState", offsetof(ID3D12DeviceVtbl, SetStablePowerState)}, \
    {"ID3D12Device::CreateCommandSignature", offsetof(ID3D12DeviceVtbl, CreateCommandSignature)}, \
    {"ID3D12Device::GetResourceTiling", offsetof(ID3D12DeviceVtbl, GetResourceTiling)}, \
    {"ID3D12Device::GetAdapterLuid", offsetof(ID3D12DeviceVtbl, GetAdapterLuid)}, \
    {"ID3D12DeviceChild::GetDevice", offsetof(ID3D12DeviceChildVtbl, GetDevice)}, \
    {"ID3D12CommandList::GetType", offsetof(ID3D12CommandListVtbl, GetType)}, \
    {"ID3D12CommandAllocator::Reset", offsetof(ID3D12CommandAllocatorVtbl, Reset)}, \
    {"ID3D12CommandQueue::UpdateTileMappings", offsetof(ID3D12CommandQueueVtbl, UpdateTileMappings)}, \
    {"ID3D12CommandQueue::CopyTileMappings", offsetof(ID3D12CommandQueueVtbl, CopyTileMappings)}, \
    {"ID3D12CommandQueue::ExecuteCommandLists", offsetof(ID3D12CommandQueueVtbl, ExecuteCommandLists)}, \
    {"ID3D12CommandQueue::SetMarker", offsetof(ID3D12CommandQueueVtbl, SetMarker)}, \
    {"ID3D12CommandQueue::BeginEvent", offsetof(ID3D12CommandQueueVtbl, BeginEvent)}, \
    {"ID3D12CommandQueue::EndEvent", offsetof(ID3D12CommandQueueVtbl, EndEvent)}, \
    {"ID3D12CommandQueue::Signal", offsetof(ID3D12CommandQueueVtbl, Signal)}, \
    {"ID3D12CommandQueue::Wait", offsetof(ID3D12CommandQueueVtbl, Wait)}, \
    {"ID3D12CommandQueue::GetTimestampFrequency", offsetof(ID3D12CommandQueueVtbl, GetTimestampFrequency)}, \
    {"ID3D12CommandQueue::GetClockCalibration", offsetof(ID3D12CommandQueueVtbl, GetClockCalibration)}, \
    {"ID3D12CommandQueue::GetDesc", offsetof(ID3D12CommandQueueVtbl, GetDesc)}, \
    {"ID3D12DescriptorHeap::GetDesc", offsetof(ID3D12DescriptorHeapVtbl, GetDesc)}, \
    {"ID3D12DescriptorHeap::GetCPUDescriptorHandleForHeapStart", offsetof(ID3D12DescriptorHeapVtbl, GetCPUDescriptorHandleForHeapStart)}, \
    {"ID3D12DescriptorHeap::GetGPUDescriptorHandleForHeapStart", offsetof(ID3D12DescriptorHeapVtbl, GetGPUDescriptorHandleForHeapStart)}, \
    {"ID3D12Fence::GetCompletedValue", offsetof(ID3D12FenceVtbl, GetCompletedValue)}, \
    {"ID3D12Fence::SetEventOnCompletion", offsetof(ID3D12FenceVtbl, SetEventOnCompletion)}, \
    {"ID3D12Fence::Signal", offsetof(ID3D12FenceVtbl, Signal)}, \
    {"ID3D12GraphicsCommandList::Close", offsetof(ID3D12GraphicsCommandListVtbl, Close)}, \
    {"ID3D12GraphicsCommandList::Reset", offsetof(ID3D12GraphicsCommandListVtbl, Reset)}, \
    {"ID3D12GraphicsCommandList::ClearState", offsetof(ID3D12GraphicsCommandListVtbl, ClearState)}, \
    {"ID3D12GraphicsCommandList::DrawInstanced", offsetof(ID3D12GraphicsCommandListVtbl, DrawInstanced)}, \
    {"ID3D12GraphicsCommandList::DrawIndexedInstanced", offsetof(ID3D12GraphicsCommandListVtbl, DrawIndexedInstanced)}, \
    {"ID3D12GraphicsCommandList::Dispatch", offsetof(ID3D12GraphicsCommandListVtbl, Dispatch)}, \
    {"ID3D12GraphicsCommandList::CopyBufferRegion", offsetof(ID3D12GraphicsCommandListVtbl, CopyBufferRegion)}, \
    {"ID3D12GraphicsCommandList::CopyTextureRegion", offsetof(ID3D12GraphicsCommandListVtbl, CopyTextureRegion)}, \
    {"ID3D12GraphicsCommandList::CopyResource", offsetof(ID3D12GraphicsCommandListVtbl, CopyResource)}, \
    {"ID3D12GraphicsCommandList::CopyTiles", offsetof(ID3D12GraphicsCommandListVtbl, CopyTiles)}, \
    {"ID3D12GraphicsCommandList::ResolveSubresource", offsetof(ID3D12GraphicsCommandListVtbl, ResolveSubresource)}, \
    {"ID3D12GraphicsCommandList::IASetPrimitiveTopology", offsetof(ID3D12GraphicsCommandListVtbl, IASetPrimitiveTopology)}, \
    {"ID3D12GraphicsCommandList::RSSetViewports", offsetof(ID3D12GraphicsCommandListVtbl, RSSetViewports)}, \
    {"ID3D12GraphicsCommandList::RSSetScissorRects", offsetof(ID3D12GraphicsCommandListVtbl, RSSetScissorRects)}, \
    {"ID3D12GraphicsCommandList::OMSetBlendFactor", offsetof(ID3D12GraphicsCommandListVtbl, OMSetBlendFactor)}, \
    {"ID3D12GraphicsCommandList::OMSetStencilRef", offsetof(ID3D12GraphicsCommandListVtbl, OMSetStencilRef)}, \
    {"ID3D12GraphicsCommandList::SetPipelineState", offsetof(ID3D12GraphicsCommandListVtbl, SetPipelineState)}, \
    {"ID3D12GraphicsCommandList::ResourceBarrier", offsetof(ID3D12GraphicsCommandListVtbl, ResourceBarrier)}, \
    {"ID3D12GraphicsCommandList::ExecuteBundle", offsetof(ID3D12GraphicsCommandListVtbl, ExecuteBundle)}, \
    {"ID3D12GraphicsCommandList::SetDescriptorHeaps", offsetof(ID3D12GraphicsCommandListVtbl, SetDescriptorHeaps)}, \
    {"ID3D12GraphicsCommandList::SetComputeRootSignature", offsetof(ID3D12GraphicsCommandListVtbl, SetComputeRootSignature)}, \
    {"ID3D12GraphicsCommandList::SetGraphicsRootSignature", offsetof(ID3D12GraphicsCommandListVtbl, SetGraphicsRootSignature)}, \
    {"ID3D12GraphicsCommandList::SetComputeRootDescriptorTable", offsetof(ID3D12GraphicsCommandListVtbl, SetComputeRootDescriptorTable)}, \
    {"ID3D12GraphicsCommandList::SetGraphicsRootDescriptorTable", offsetof(ID3D12GraphicsCommandListVtbl, SetGraphicsRootDescriptorTable)}, \
    {"ID3D12GraphicsCommandList::SetComputeRoot32BitConstant", offsetof(ID3D12GraphicsCommandListVtbl, SetComputeRoot32BitConstant)}, \
    {"ID3D12GraphicsCommandList::SetGraphicsRoot32BitConstant", offsetof(ID3D12GraphicsCommandListVtbl, SetGraphicsRoot32BitConstant)}, \
    {"ID3D12GraphicsCommandList::SetComputeRoot32BitConstants", offsetof(ID3D12GraphicsCommandListVtbl, SetComputeRoot32BitConstants)}, \
    {"ID3D12GraphicsCommandList::SetGraphicsRoot32BitConstants", offsetof(ID3D12GraphicsCommandListVtbl, SetGraphicsRoot32BitConstants)}, \
    {"ID3D12GraphicsCommandList::SetComputeRootConstantBufferView", offsetof(ID3D12GraphicsCommandListVtbl, SetComputeRootConstantBufferView)}, \
    {"ID3D12GraphicsCommandList::SetGraphicsRootConstantBufferView", offsetof(ID3D12GraphicsCommandListVtbl, SetGraphicsRootConstantBufferView)}, \
    {"ID3D12GraphicsCommandList::SetComputeRootShaderResourceView", offsetof(ID3D12GraphicsCommandListVtbl, SetComputeRootShaderResourceView)}, \
    {"ID3D12GraphicsCommandList::SetGraphicsRootShaderResourceView", offsetof(ID3D12GraphicsCommandListVtbl, SetGraphicsRootShaderResourceView)}, \
    {"ID3D12GraphicsCommandList::SetComputeRootUnorderedAccessView", offsetof(ID3D12GraphicsCommandListVtbl, SetComputeRootUnorderedAccessView)}, \
    {"ID3D12GraphicsCommandList::SetGraphicsRootUnorderedAccessView", offsetof(ID3D12GraphicsCommandListVtbl, SetGraphicsRootUnorderedAccessView)}, \
    {"ID3D12GraphicsCommandList::IASetIndexBuffer", offsetof(ID3D12GraphicsCommandListVtbl, IASetIndexBuffer)}, \
    {"ID3D12GraphicsCommandList::IASetVertexBuffers", offsetof(ID3D12GraphicsCommandListVtbl, IASetVertexBuffers)}, \
    {"ID3D12GraphicsCommandList::SOSetTargets", offsetof(ID3D12GraphicsCommandListVtbl, SOSetTargets)}, \
    {"ID3D12GraphicsCommandList::OMSetRenderTargets", offsetof(ID3D12GraphicsCommandListVtbl, OMSetRenderTargets)}, \
    {"ID3D12GraphicsCommandList::ClearDepthStencilView", offsetof(ID3D12GraphicsCommandListVtbl, ClearDepthStencilView)}, \
    {"ID3D12GraphicsCommandList::ClearRenderTargetView", offsetof(ID3D12GraphicsCommandListVtbl, ClearRenderTargetView)}, \
    {"ID3D12GraphicsCommandList::ClearUnorderedAccessViewUint", offsetof(ID3D12GraphicsCommandListVtbl, ClearUnorderedAccessViewUint)}, \
    {"ID3D12GraphicsCommandList::ClearUnorderedAccessViewFloat", offsetof(ID3D12GraphicsCommandListVtbl, ClearUnorderedAccessViewFloat)}, \
    {"ID3D12GraphicsCommandList::DiscardResource", offsetof(ID3D12GraphicsCommandListVtbl, DiscardResource)}, \
    {"ID3D12GraphicsCommandList::BeginQuery", offsetof(ID3D12GraphicsCommandListVtbl, BeginQuery)}, \
    {"ID3D12GraphicsCommandList::EndQuery", offsetof(ID3D12GraphicsCommandListVtbl, EndQuery)}, \
    {"ID3D12GraphicsCommandList::ResolveQueryData", offsetof(ID3D12GraphicsCommandListVtbl, ResolveQueryData)}, \
    {"ID3D12GraphicsCommandList::SetPredication", offsetof(ID3D12GraphicsCommandListVtbl, SetPredication)}, \
    {"ID3D12GraphicsCommandList::SetMarker", offsetof(ID3D12GraphicsCommandListVtbl, SetMarker)}, \
    {"ID3D12GraphicsCommandList::BeginEvent", offsetof(ID3D12GraphicsCommandListVtbl, BeginEvent)}, \
    {"ID3D12GraphicsCommandList::EndEvent", offsetof(ID3D12GraphicsCommandListVtbl, EndEvent)}, \
    {"ID3D12GraphicsCommandList::ExecuteIndirect", offsetof(ID3D12GraphicsCommandListVtbl, ExecuteIndirect)}, \
    {"ID3D12PipelineState::GetCachedBlob", offsetof(ID3D12PipelineStateVtbl, GetCachedBlob)}, \
    {"ID3D12Resource::Map", offsetof(ID3D12ResourceVtbl, Map)}, \
    {"ID3D12Resource::Unmap", offsetof(ID3D12ResourceVtbl, Unmap)}, \
    {"ID3D12Resource::GetDesc", offsetof(ID3D12ResourceVtbl, GetDesc)}, \
    {"ID3D12Resource::GetGPUVirtualAddress", offsetof(ID3D12ResourceVtbl, GetGPUVirtualAddress)}, \
    {"ID3D12Resource::WriteToSubresource", offsetof(ID3D12ResourceVtbl, WriteToSubresource)}, \
    {"ID3D12Resource::ReadFromSubresource", offsetof(ID3D12ResourceVtbl, ReadFromSubresource)}, \
    {"ID3D12Resource::GetHeapProperties", offsetof(ID3D12ResourceVtbl, GetHeapProperties)}, \

#endif
