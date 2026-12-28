/* Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
 *
 * What stands between the glues for each method of direct3d-11: every argument and every field by its documented name (src/glue_between.rs). */
#ifndef CALLS_DIRECT3D_11
#define CALLS_DIRECT3D_11

static const void *exports_direct3d_11[2];

#ifndef READS_D3D11_BUFFER_DESC
#define READS_D3D11_BUFFER_DESC
static void read_D3D11_BUFFER_DESC(const D3D11_BUFFER_DESC *of) {
    VALUE("ByteWidth", note_unsigned(of->ByteWidth));
    VALUE("Usage", note_signed(of->Usage));
    VALUE("BindFlags", note_unsigned(of->BindFlags));
    VALUE("CPUAccessFlags", note_unsigned(of->CPUAccessFlags));
    VALUE("MiscFlags", note_unsigned(of->MiscFlags));
    VALUE("StructureByteStride", note_unsigned(of->StructureByteStride));
}
#endif

#ifndef READS_D3D11_SUBRESOURCE_DATA
#define READS_D3D11_SUBRESOURCE_DATA
static void read_D3D11_SUBRESOURCE_DATA(const D3D11_SUBRESOURCE_DATA *of) {
    VALUE("pSysMem", note_memory(of->pSysMem));
    VALUE("SysMemPitch", note_unsigned(of->SysMemPitch));
    VALUE("SysMemSlicePitch", note_unsigned(of->SysMemSlicePitch));
}
#endif

#ifndef READS_D3D11_TEXTURE1D_DESC
#define READS_D3D11_TEXTURE1D_DESC
static void read_D3D11_TEXTURE1D_DESC(const D3D11_TEXTURE1D_DESC *of) {
    VALUE("Width", note_unsigned(of->Width));
    VALUE("MipLevels", note_unsigned(of->MipLevels));
    VALUE("ArraySize", note_unsigned(of->ArraySize));
    VALUE("Format", note_signed(of->Format));
    VALUE("Usage", note_signed(of->Usage));
    VALUE("BindFlags", note_unsigned(of->BindFlags));
    VALUE("CPUAccessFlags", note_unsigned(of->CPUAccessFlags));
    VALUE("MiscFlags", note_unsigned(of->MiscFlags));
}
#endif

#ifndef READS_DXGI_SAMPLE_DESC
#define READS_DXGI_SAMPLE_DESC
static void read_DXGI_SAMPLE_DESC(const DXGI_SAMPLE_DESC *of) {
    VALUE("Count", note_unsigned(of->Count));
    VALUE("Quality", note_unsigned(of->Quality));
}
#endif

#ifndef READS_D3D11_TEXTURE2D_DESC
#define READS_D3D11_TEXTURE2D_DESC
static void read_D3D11_TEXTURE2D_DESC(const D3D11_TEXTURE2D_DESC *of) {
    VALUE("Width", note_unsigned(of->Width));
    VALUE("Height", note_unsigned(of->Height));
    VALUE("MipLevels", note_unsigned(of->MipLevels));
    VALUE("ArraySize", note_unsigned(of->ArraySize));
    VALUE("Format", note_signed(of->Format));
    VALUE("SampleDesc", read_DXGI_SAMPLE_DESC(&of->SampleDesc));
    VALUE("Usage", note_signed(of->Usage));
    VALUE("BindFlags", note_unsigned(of->BindFlags));
    VALUE("CPUAccessFlags", note_unsigned(of->CPUAccessFlags));
    VALUE("MiscFlags", note_unsigned(of->MiscFlags));
}
#endif

#ifndef READS_D3D11_TEXTURE3D_DESC
#define READS_D3D11_TEXTURE3D_DESC
static void read_D3D11_TEXTURE3D_DESC(const D3D11_TEXTURE3D_DESC *of) {
    VALUE("Width", note_unsigned(of->Width));
    VALUE("Height", note_unsigned(of->Height));
    VALUE("Depth", note_unsigned(of->Depth));
    VALUE("MipLevels", note_unsigned(of->MipLevels));
    VALUE("Format", note_signed(of->Format));
    VALUE("Usage", note_signed(of->Usage));
    VALUE("BindFlags", note_unsigned(of->BindFlags));
    VALUE("CPUAccessFlags", note_unsigned(of->CPUAccessFlags));
    VALUE("MiscFlags", note_unsigned(of->MiscFlags));
}
#endif

#ifndef READS_D3D11_BUFFER_SRV
#define READS_D3D11_BUFFER_SRV
static void read_D3D11_BUFFER_SRV(const D3D11_BUFFER_SRV *of) {
    VALUE("|FirstElement", note_unsigned(of->FirstElement));
    VALUE("|ElementOffset", note_unsigned(of->ElementOffset));
    VALUE("|NumElements", note_unsigned(of->NumElements));
    VALUE("|ElementWidth", note_unsigned(of->ElementWidth));
}
#endif

#ifndef READS_D3D11_TEX1D_SRV
#define READS_D3D11_TEX1D_SRV
static void read_D3D11_TEX1D_SRV(const D3D11_TEX1D_SRV *of) {
    VALUE("MostDetailedMip", note_unsigned(of->MostDetailedMip));
    VALUE("MipLevels", note_unsigned(of->MipLevels));
}
#endif

#ifndef READS_D3D11_TEX1D_ARRAY_SRV
#define READS_D3D11_TEX1D_ARRAY_SRV
static void read_D3D11_TEX1D_ARRAY_SRV(const D3D11_TEX1D_ARRAY_SRV *of) {
    VALUE("MostDetailedMip", note_unsigned(of->MostDetailedMip));
    VALUE("MipLevels", note_unsigned(of->MipLevels));
    VALUE("FirstArraySlice", note_unsigned(of->FirstArraySlice));
    VALUE("ArraySize", note_unsigned(of->ArraySize));
}
#endif

#ifndef READS_D3D11_TEX2D_SRV
#define READS_D3D11_TEX2D_SRV
static void read_D3D11_TEX2D_SRV(const D3D11_TEX2D_SRV *of) {
    VALUE("MostDetailedMip", note_unsigned(of->MostDetailedMip));
    VALUE("MipLevels", note_unsigned(of->MipLevels));
}
#endif

#ifndef READS_D3D11_TEX2D_ARRAY_SRV
#define READS_D3D11_TEX2D_ARRAY_SRV
static void read_D3D11_TEX2D_ARRAY_SRV(const D3D11_TEX2D_ARRAY_SRV *of) {
    VALUE("MostDetailedMip", note_unsigned(of->MostDetailedMip));
    VALUE("MipLevels", note_unsigned(of->MipLevels));
    VALUE("FirstArraySlice", note_unsigned(of->FirstArraySlice));
    VALUE("ArraySize", note_unsigned(of->ArraySize));
}
#endif

#ifndef READS_D3D11_TEX2DMS_SRV
#define READS_D3D11_TEX2DMS_SRV
static void read_D3D11_TEX2DMS_SRV(const D3D11_TEX2DMS_SRV *of) {
    VALUE("UnusedField_NothingToDefine", note_unsigned(of->UnusedField_NothingToDefine));
}
#endif

#ifndef READS_D3D11_TEX2DMS_ARRAY_SRV
#define READS_D3D11_TEX2DMS_ARRAY_SRV
static void read_D3D11_TEX2DMS_ARRAY_SRV(const D3D11_TEX2DMS_ARRAY_SRV *of) {
    VALUE("FirstArraySlice", note_unsigned(of->FirstArraySlice));
    VALUE("ArraySize", note_unsigned(of->ArraySize));
}
#endif

#ifndef READS_D3D11_TEX3D_SRV
#define READS_D3D11_TEX3D_SRV
static void read_D3D11_TEX3D_SRV(const D3D11_TEX3D_SRV *of) {
    VALUE("MostDetailedMip", note_unsigned(of->MostDetailedMip));
    VALUE("MipLevels", note_unsigned(of->MipLevels));
}
#endif

#ifndef READS_D3D11_TEXCUBE_SRV
#define READS_D3D11_TEXCUBE_SRV
static void read_D3D11_TEXCUBE_SRV(const D3D11_TEXCUBE_SRV *of) {
    VALUE("MostDetailedMip", note_unsigned(of->MostDetailedMip));
    VALUE("MipLevels", note_unsigned(of->MipLevels));
}
#endif

#ifndef READS_D3D11_TEXCUBE_ARRAY_SRV
#define READS_D3D11_TEXCUBE_ARRAY_SRV
static void read_D3D11_TEXCUBE_ARRAY_SRV(const D3D11_TEXCUBE_ARRAY_SRV *of) {
    VALUE("MostDetailedMip", note_unsigned(of->MostDetailedMip));
    VALUE("MipLevels", note_unsigned(of->MipLevels));
    VALUE("First2DArrayFace", note_unsigned(of->First2DArrayFace));
    VALUE("NumCubes", note_unsigned(of->NumCubes));
}
#endif

#ifndef READS_D3D11_BUFFEREX_SRV
#define READS_D3D11_BUFFEREX_SRV
static void read_D3D11_BUFFEREX_SRV(const D3D11_BUFFEREX_SRV *of) {
    VALUE("FirstElement", note_unsigned(of->FirstElement));
    VALUE("NumElements", note_unsigned(of->NumElements));
    VALUE("Flags", note_unsigned(of->Flags));
}
#endif

#ifndef READS_D3D11_SHADER_RESOURCE_VIEW_DESC
#define READS_D3D11_SHADER_RESOURCE_VIEW_DESC
static void read_D3D11_SHADER_RESOURCE_VIEW_DESC(const D3D11_SHADER_RESOURCE_VIEW_DESC *of) {
    VALUE("Format", note_signed(of->Format));
    VALUE("ViewDimension", note_signed(of->ViewDimension));
    VALUE("|Buffer", read_D3D11_BUFFER_SRV(&of->Buffer));
    VALUE("|Texture1D", read_D3D11_TEX1D_SRV(&of->Texture1D));
    VALUE("|Texture1DArray", read_D3D11_TEX1D_ARRAY_SRV(&of->Texture1DArray));
    VALUE("|Texture2D", read_D3D11_TEX2D_SRV(&of->Texture2D));
    VALUE("|Texture2DArray", read_D3D11_TEX2D_ARRAY_SRV(&of->Texture2DArray));
    VALUE("|Texture2DMS", read_D3D11_TEX2DMS_SRV(&of->Texture2DMS));
    VALUE("|Texture2DMSArray", read_D3D11_TEX2DMS_ARRAY_SRV(&of->Texture2DMSArray));
    VALUE("|Texture3D", read_D3D11_TEX3D_SRV(&of->Texture3D));
    VALUE("|TextureCube", read_D3D11_TEXCUBE_SRV(&of->TextureCube));
    VALUE("|TextureCubeArray", read_D3D11_TEXCUBE_ARRAY_SRV(&of->TextureCubeArray));
    VALUE("|BufferEx", read_D3D11_BUFFEREX_SRV(&of->BufferEx));
}
#endif

#ifndef READS_D3D11_BUFFER_UAV
#define READS_D3D11_BUFFER_UAV
static void read_D3D11_BUFFER_UAV(const D3D11_BUFFER_UAV *of) {
    VALUE("FirstElement", note_unsigned(of->FirstElement));
    VALUE("NumElements", note_unsigned(of->NumElements));
    VALUE("Flags", note_unsigned(of->Flags));
}
#endif

#ifndef READS_D3D11_TEX1D_UAV
#define READS_D3D11_TEX1D_UAV
static void read_D3D11_TEX1D_UAV(const D3D11_TEX1D_UAV *of) {
    VALUE("MipSlice", note_unsigned(of->MipSlice));
}
#endif

#ifndef READS_D3D11_TEX1D_ARRAY_UAV
#define READS_D3D11_TEX1D_ARRAY_UAV
static void read_D3D11_TEX1D_ARRAY_UAV(const D3D11_TEX1D_ARRAY_UAV *of) {
    VALUE("MipSlice", note_unsigned(of->MipSlice));
    VALUE("FirstArraySlice", note_unsigned(of->FirstArraySlice));
    VALUE("ArraySize", note_unsigned(of->ArraySize));
}
#endif

#ifndef READS_D3D11_TEX2D_UAV
#define READS_D3D11_TEX2D_UAV
static void read_D3D11_TEX2D_UAV(const D3D11_TEX2D_UAV *of) {
    VALUE("MipSlice", note_unsigned(of->MipSlice));
}
#endif

#ifndef READS_D3D11_TEX2D_ARRAY_UAV
#define READS_D3D11_TEX2D_ARRAY_UAV
static void read_D3D11_TEX2D_ARRAY_UAV(const D3D11_TEX2D_ARRAY_UAV *of) {
    VALUE("MipSlice", note_unsigned(of->MipSlice));
    VALUE("FirstArraySlice", note_unsigned(of->FirstArraySlice));
    VALUE("ArraySize", note_unsigned(of->ArraySize));
}
#endif

#ifndef READS_D3D11_TEX3D_UAV
#define READS_D3D11_TEX3D_UAV
static void read_D3D11_TEX3D_UAV(const D3D11_TEX3D_UAV *of) {
    VALUE("MipSlice", note_unsigned(of->MipSlice));
    VALUE("FirstWSlice", note_unsigned(of->FirstWSlice));
    VALUE("WSize", note_unsigned(of->WSize));
}
#endif

#ifndef READS_D3D11_UNORDERED_ACCESS_VIEW_DESC
#define READS_D3D11_UNORDERED_ACCESS_VIEW_DESC
static void read_D3D11_UNORDERED_ACCESS_VIEW_DESC(const D3D11_UNORDERED_ACCESS_VIEW_DESC *of) {
    VALUE("Format", note_signed(of->Format));
    VALUE("ViewDimension", note_signed(of->ViewDimension));
    VALUE("|Buffer", read_D3D11_BUFFER_UAV(&of->Buffer));
    VALUE("|Texture1D", read_D3D11_TEX1D_UAV(&of->Texture1D));
    VALUE("|Texture1DArray", read_D3D11_TEX1D_ARRAY_UAV(&of->Texture1DArray));
    VALUE("|Texture2D", read_D3D11_TEX2D_UAV(&of->Texture2D));
    VALUE("|Texture2DArray", read_D3D11_TEX2D_ARRAY_UAV(&of->Texture2DArray));
    VALUE("|Texture3D", read_D3D11_TEX3D_UAV(&of->Texture3D));
}
#endif

#ifndef READS_D3D11_BUFFER_RTV
#define READS_D3D11_BUFFER_RTV
static void read_D3D11_BUFFER_RTV(const D3D11_BUFFER_RTV *of) {
    VALUE("|FirstElement", note_unsigned(of->FirstElement));
    VALUE("|ElementOffset", note_unsigned(of->ElementOffset));
    VALUE("|NumElements", note_unsigned(of->NumElements));
    VALUE("|ElementWidth", note_unsigned(of->ElementWidth));
}
#endif

#ifndef READS_D3D11_TEX1D_RTV
#define READS_D3D11_TEX1D_RTV
static void read_D3D11_TEX1D_RTV(const D3D11_TEX1D_RTV *of) {
    VALUE("MipSlice", note_unsigned(of->MipSlice));
}
#endif

#ifndef READS_D3D11_TEX1D_ARRAY_RTV
#define READS_D3D11_TEX1D_ARRAY_RTV
static void read_D3D11_TEX1D_ARRAY_RTV(const D3D11_TEX1D_ARRAY_RTV *of) {
    VALUE("MipSlice", note_unsigned(of->MipSlice));
    VALUE("FirstArraySlice", note_unsigned(of->FirstArraySlice));
    VALUE("ArraySize", note_unsigned(of->ArraySize));
}
#endif

#ifndef READS_D3D11_TEX2D_RTV
#define READS_D3D11_TEX2D_RTV
static void read_D3D11_TEX2D_RTV(const D3D11_TEX2D_RTV *of) {
    VALUE("MipSlice", note_unsigned(of->MipSlice));
}
#endif

#ifndef READS_D3D11_TEX2D_ARRAY_RTV
#define READS_D3D11_TEX2D_ARRAY_RTV
static void read_D3D11_TEX2D_ARRAY_RTV(const D3D11_TEX2D_ARRAY_RTV *of) {
    VALUE("MipSlice", note_unsigned(of->MipSlice));
    VALUE("FirstArraySlice", note_unsigned(of->FirstArraySlice));
    VALUE("ArraySize", note_unsigned(of->ArraySize));
}
#endif

#ifndef READS_D3D11_TEX2DMS_RTV
#define READS_D3D11_TEX2DMS_RTV
static void read_D3D11_TEX2DMS_RTV(const D3D11_TEX2DMS_RTV *of) {
    VALUE("UnusedField_NothingToDefine", note_unsigned(of->UnusedField_NothingToDefine));
}
#endif

#ifndef READS_D3D11_TEX2DMS_ARRAY_RTV
#define READS_D3D11_TEX2DMS_ARRAY_RTV
static void read_D3D11_TEX2DMS_ARRAY_RTV(const D3D11_TEX2DMS_ARRAY_RTV *of) {
    VALUE("FirstArraySlice", note_unsigned(of->FirstArraySlice));
    VALUE("ArraySize", note_unsigned(of->ArraySize));
}
#endif

#ifndef READS_D3D11_TEX3D_RTV
#define READS_D3D11_TEX3D_RTV
static void read_D3D11_TEX3D_RTV(const D3D11_TEX3D_RTV *of) {
    VALUE("MipSlice", note_unsigned(of->MipSlice));
    VALUE("FirstWSlice", note_unsigned(of->FirstWSlice));
    VALUE("WSize", note_unsigned(of->WSize));
}
#endif

#ifndef READS_D3D11_RENDER_TARGET_VIEW_DESC
#define READS_D3D11_RENDER_TARGET_VIEW_DESC
static void read_D3D11_RENDER_TARGET_VIEW_DESC(const D3D11_RENDER_TARGET_VIEW_DESC *of) {
    VALUE("Format", note_signed(of->Format));
    VALUE("ViewDimension", note_signed(of->ViewDimension));
    VALUE("|Buffer", read_D3D11_BUFFER_RTV(&of->Buffer));
    VALUE("|Texture1D", read_D3D11_TEX1D_RTV(&of->Texture1D));
    VALUE("|Texture1DArray", read_D3D11_TEX1D_ARRAY_RTV(&of->Texture1DArray));
    VALUE("|Texture2D", read_D3D11_TEX2D_RTV(&of->Texture2D));
    VALUE("|Texture2DArray", read_D3D11_TEX2D_ARRAY_RTV(&of->Texture2DArray));
    VALUE("|Texture2DMS", read_D3D11_TEX2DMS_RTV(&of->Texture2DMS));
    VALUE("|Texture2DMSArray", read_D3D11_TEX2DMS_ARRAY_RTV(&of->Texture2DMSArray));
    VALUE("|Texture3D", read_D3D11_TEX3D_RTV(&of->Texture3D));
}
#endif

#ifndef READS_D3D11_TEX1D_DSV
#define READS_D3D11_TEX1D_DSV
static void read_D3D11_TEX1D_DSV(const D3D11_TEX1D_DSV *of) {
    VALUE("MipSlice", note_unsigned(of->MipSlice));
}
#endif

#ifndef READS_D3D11_TEX1D_ARRAY_DSV
#define READS_D3D11_TEX1D_ARRAY_DSV
static void read_D3D11_TEX1D_ARRAY_DSV(const D3D11_TEX1D_ARRAY_DSV *of) {
    VALUE("MipSlice", note_unsigned(of->MipSlice));
    VALUE("FirstArraySlice", note_unsigned(of->FirstArraySlice));
    VALUE("ArraySize", note_unsigned(of->ArraySize));
}
#endif

#ifndef READS_D3D11_TEX2D_DSV
#define READS_D3D11_TEX2D_DSV
static void read_D3D11_TEX2D_DSV(const D3D11_TEX2D_DSV *of) {
    VALUE("MipSlice", note_unsigned(of->MipSlice));
}
#endif

#ifndef READS_D3D11_TEX2D_ARRAY_DSV
#define READS_D3D11_TEX2D_ARRAY_DSV
static void read_D3D11_TEX2D_ARRAY_DSV(const D3D11_TEX2D_ARRAY_DSV *of) {
    VALUE("MipSlice", note_unsigned(of->MipSlice));
    VALUE("FirstArraySlice", note_unsigned(of->FirstArraySlice));
    VALUE("ArraySize", note_unsigned(of->ArraySize));
}
#endif

#ifndef READS_D3D11_TEX2DMS_DSV
#define READS_D3D11_TEX2DMS_DSV
static void read_D3D11_TEX2DMS_DSV(const D3D11_TEX2DMS_DSV *of) {
    VALUE("UnusedField_NothingToDefine", note_unsigned(of->UnusedField_NothingToDefine));
}
#endif

#ifndef READS_D3D11_TEX2DMS_ARRAY_DSV
#define READS_D3D11_TEX2DMS_ARRAY_DSV
static void read_D3D11_TEX2DMS_ARRAY_DSV(const D3D11_TEX2DMS_ARRAY_DSV *of) {
    VALUE("FirstArraySlice", note_unsigned(of->FirstArraySlice));
    VALUE("ArraySize", note_unsigned(of->ArraySize));
}
#endif

#ifndef READS_D3D11_DEPTH_STENCIL_VIEW_DESC
#define READS_D3D11_DEPTH_STENCIL_VIEW_DESC
static void read_D3D11_DEPTH_STENCIL_VIEW_DESC(const D3D11_DEPTH_STENCIL_VIEW_DESC *of) {
    VALUE("Format", note_signed(of->Format));
    VALUE("ViewDimension", note_signed(of->ViewDimension));
    VALUE("Flags", note_unsigned(of->Flags));
    VALUE("|Texture1D", read_D3D11_TEX1D_DSV(&of->Texture1D));
    VALUE("|Texture1DArray", read_D3D11_TEX1D_ARRAY_DSV(&of->Texture1DArray));
    VALUE("|Texture2D", read_D3D11_TEX2D_DSV(&of->Texture2D));
    VALUE("|Texture2DArray", read_D3D11_TEX2D_ARRAY_DSV(&of->Texture2DArray));
    VALUE("|Texture2DMS", read_D3D11_TEX2DMS_DSV(&of->Texture2DMS));
    VALUE("|Texture2DMSArray", read_D3D11_TEX2DMS_ARRAY_DSV(&of->Texture2DMSArray));
}
#endif

#ifndef READS_D3D11_INPUT_ELEMENT_DESC
#define READS_D3D11_INPUT_ELEMENT_DESC
static void read_D3D11_INPUT_ELEMENT_DESC(const D3D11_INPUT_ELEMENT_DESC *of) {
    VALUE("SemanticName", note_text(of->SemanticName));
    VALUE("SemanticIndex", note_unsigned(of->SemanticIndex));
    VALUE("Format", note_signed(of->Format));
    VALUE("InputSlot", note_unsigned(of->InputSlot));
    VALUE("AlignedByteOffset", note_unsigned(of->AlignedByteOffset));
    VALUE("InputSlotClass", note_signed(of->InputSlotClass));
    VALUE("InstanceDataStepRate", note_unsigned(of->InstanceDataStepRate));
}
#endif

#ifndef READS_D3D11_SO_DECLARATION_ENTRY
#define READS_D3D11_SO_DECLARATION_ENTRY
static void read_D3D11_SO_DECLARATION_ENTRY(const D3D11_SO_DECLARATION_ENTRY *of) {
    VALUE("Stream", note_unsigned(of->Stream));
    VALUE("SemanticName", note_text(of->SemanticName));
    VALUE("SemanticIndex", note_unsigned(of->SemanticIndex));
    VALUE("StartComponent", note_unsigned(of->StartComponent));
    VALUE("ComponentCount", note_unsigned(of->ComponentCount));
    VALUE("OutputSlot", note_unsigned(of->OutputSlot));
}
#endif

#ifndef READS_D3D11_RENDER_TARGET_BLEND_DESC
#define READS_D3D11_RENDER_TARGET_BLEND_DESC
static void read_D3D11_RENDER_TARGET_BLEND_DESC(const D3D11_RENDER_TARGET_BLEND_DESC *of) {
    VALUE("BlendEnable", note_signed(of->BlendEnable));
    VALUE("SrcBlend", note_signed(of->SrcBlend));
    VALUE("DestBlend", note_signed(of->DestBlend));
    VALUE("BlendOp", note_signed(of->BlendOp));
    VALUE("SrcBlendAlpha", note_signed(of->SrcBlendAlpha));
    VALUE("DestBlendAlpha", note_signed(of->DestBlendAlpha));
    VALUE("BlendOpAlpha", note_signed(of->BlendOpAlpha));
    VALUE("RenderTargetWriteMask", note_unsigned(of->RenderTargetWriteMask));
}
#endif

#ifndef READS_D3D11_BLEND_DESC
#define READS_D3D11_BLEND_DESC
static void read_D3D11_BLEND_DESC(const D3D11_BLEND_DESC *of) {
    VALUE("AlphaToCoverageEnable", note_signed(of->AlphaToCoverageEnable));
    VALUE("IndependentBlendEnable", note_signed(of->IndependentBlendEnable));
    EACH("RenderTarget", of->RenderTarget, 8, read_D3D11_RENDER_TARGET_BLEND_DESC(&of->RenderTarget[at]));
}
#endif

#ifndef READS_D3D11_DEPTH_STENCILOP_DESC
#define READS_D3D11_DEPTH_STENCILOP_DESC
static void read_D3D11_DEPTH_STENCILOP_DESC(const D3D11_DEPTH_STENCILOP_DESC *of) {
    VALUE("StencilFailOp", note_signed(of->StencilFailOp));
    VALUE("StencilDepthFailOp", note_signed(of->StencilDepthFailOp));
    VALUE("StencilPassOp", note_signed(of->StencilPassOp));
    VALUE("StencilFunc", note_signed(of->StencilFunc));
}
#endif

#ifndef READS_D3D11_DEPTH_STENCIL_DESC
#define READS_D3D11_DEPTH_STENCIL_DESC
static void read_D3D11_DEPTH_STENCIL_DESC(const D3D11_DEPTH_STENCIL_DESC *of) {
    VALUE("DepthEnable", note_signed(of->DepthEnable));
    VALUE("DepthWriteMask", note_signed(of->DepthWriteMask));
    VALUE("DepthFunc", note_signed(of->DepthFunc));
    VALUE("StencilEnable", note_signed(of->StencilEnable));
    VALUE("StencilReadMask", note_unsigned(of->StencilReadMask));
    VALUE("StencilWriteMask", note_unsigned(of->StencilWriteMask));
    VALUE("FrontFace", read_D3D11_DEPTH_STENCILOP_DESC(&of->FrontFace));
    VALUE("BackFace", read_D3D11_DEPTH_STENCILOP_DESC(&of->BackFace));
}
#endif

#ifndef READS_D3D11_RASTERIZER_DESC
#define READS_D3D11_RASTERIZER_DESC
static void read_D3D11_RASTERIZER_DESC(const D3D11_RASTERIZER_DESC *of) {
    VALUE("FillMode", note_signed(of->FillMode));
    VALUE("CullMode", note_signed(of->CullMode));
    VALUE("FrontCounterClockwise", note_signed(of->FrontCounterClockwise));
    VALUE("DepthBias", note_signed(of->DepthBias));
    VALUE("DepthBiasClamp", note_float(of->DepthBiasClamp));
    VALUE("SlopeScaledDepthBias", note_float(of->SlopeScaledDepthBias));
    VALUE("DepthClipEnable", note_signed(of->DepthClipEnable));
    VALUE("ScissorEnable", note_signed(of->ScissorEnable));
    VALUE("MultisampleEnable", note_signed(of->MultisampleEnable));
    VALUE("AntialiasedLineEnable", note_signed(of->AntialiasedLineEnable));
}
#endif

#ifndef READS_D3D11_SAMPLER_DESC
#define READS_D3D11_SAMPLER_DESC
static void read_D3D11_SAMPLER_DESC(const D3D11_SAMPLER_DESC *of) {
    VALUE("Filter", note_signed(of->Filter));
    VALUE("AddressU", note_signed(of->AddressU));
    VALUE("AddressV", note_signed(of->AddressV));
    VALUE("AddressW", note_signed(of->AddressW));
    VALUE("MipLODBias", note_float(of->MipLODBias));
    VALUE("MaxAnisotropy", note_unsigned(of->MaxAnisotropy));
    VALUE("ComparisonFunc", note_signed(of->ComparisonFunc));
    EACH("BorderColor", of->BorderColor, 4, note_float(of->BorderColor[at]));
    VALUE("MinLOD", note_float(of->MinLOD));
    VALUE("MaxLOD", note_float(of->MaxLOD));
}
#endif

#ifndef READS_D3D11_QUERY_DESC
#define READS_D3D11_QUERY_DESC
static void read_D3D11_QUERY_DESC(const D3D11_QUERY_DESC *of) {
    VALUE("Query", note_signed(of->Query));
    VALUE("MiscFlags", note_unsigned(of->MiscFlags));
}
#endif

#ifndef READS_D3D11_COUNTER_DESC
#define READS_D3D11_COUNTER_DESC
static void read_D3D11_COUNTER_DESC(const D3D11_COUNTER_DESC *of) {
    VALUE("Counter", note_signed(of->Counter));
    VALUE("MiscFlags", note_unsigned(of->MiscFlags));
}
#endif

#ifndef READS_D3D11_COUNTER_INFO
#define READS_D3D11_COUNTER_INFO
static void read_D3D11_COUNTER_INFO(const D3D11_COUNTER_INFO *of) {
    VALUE("LastDeviceDependentCounter", note_signed(of->LastDeviceDependentCounter));
    VALUE("NumSimultaneousCounters", note_unsigned(of->NumSimultaneousCounters));
    VALUE("NumDetectableParallelUnits", note_unsigned(of->NumDetectableParallelUnits));
}
#endif

#ifndef READS_D3D11_MESSAGE
#define READS_D3D11_MESSAGE
static void read_D3D11_MESSAGE(const D3D11_MESSAGE *of) {
    VALUE("Category", note_signed(of->Category));
    VALUE("Severity", note_signed(of->Severity));
    VALUE("ID", note_signed(of->ID));
    ONE("pDescription", of->pDescription, note_unsigned(((const uint8_t *)of->pDescription)[0]));
    VALUE("DescriptionByteLength", note_unsigned(of->DescriptionByteLength));
}
#endif

#ifndef READS_D3D11_INFO_QUEUE_FILTER_DESC
#define READS_D3D11_INFO_QUEUE_FILTER_DESC
static void read_D3D11_INFO_QUEUE_FILTER_DESC(const D3D11_INFO_QUEUE_FILTER_DESC *of) {
    VALUE("NumCategories", note_unsigned(of->NumCategories));
    ONE("pCategoryList", of->pCategoryList, note_signed(((const int32_t *)of->pCategoryList)[0]));
    VALUE("NumSeverities", note_unsigned(of->NumSeverities));
    ONE("pSeverityList", of->pSeverityList, note_signed(((const int32_t *)of->pSeverityList)[0]));
    VALUE("NumIDs", note_unsigned(of->NumIDs));
    ONE("pIDList", of->pIDList, note_signed(((const int32_t *)of->pIDList)[0]));
}
#endif

#ifndef READS_D3D11_INFO_QUEUE_FILTER
#define READS_D3D11_INFO_QUEUE_FILTER
static void read_D3D11_INFO_QUEUE_FILTER(const D3D11_INFO_QUEUE_FILTER *of) {
    VALUE("AllowList", read_D3D11_INFO_QUEUE_FILTER_DESC(&of->AllowList));
    VALUE("DenyList", read_D3D11_INFO_QUEUE_FILTER_DESC(&of->DenyList));
}
#endif

#ifndef READS_D3D11_VERTEX_SHADER_TRACE_DESC
#define READS_D3D11_VERTEX_SHADER_TRACE_DESC
static void read_D3D11_VERTEX_SHADER_TRACE_DESC(const D3D11_VERTEX_SHADER_TRACE_DESC *of) {
    VALUE("Invocation", note_unsigned(of->Invocation));
}
#endif

#ifndef READS_D3D11_HULL_SHADER_TRACE_DESC
#define READS_D3D11_HULL_SHADER_TRACE_DESC
static void read_D3D11_HULL_SHADER_TRACE_DESC(const D3D11_HULL_SHADER_TRACE_DESC *of) {
    VALUE("Invocation", note_unsigned(of->Invocation));
}
#endif

#ifndef READS_D3D11_DOMAIN_SHADER_TRACE_DESC
#define READS_D3D11_DOMAIN_SHADER_TRACE_DESC
static void read_D3D11_DOMAIN_SHADER_TRACE_DESC(const D3D11_DOMAIN_SHADER_TRACE_DESC *of) {
    VALUE("Invocation", note_unsigned(of->Invocation));
}
#endif

#ifndef READS_D3D11_GEOMETRY_SHADER_TRACE_DESC
#define READS_D3D11_GEOMETRY_SHADER_TRACE_DESC
static void read_D3D11_GEOMETRY_SHADER_TRACE_DESC(const D3D11_GEOMETRY_SHADER_TRACE_DESC *of) {
    VALUE("Invocation", note_unsigned(of->Invocation));
}
#endif

#ifndef READS_D3D11_PIXEL_SHADER_TRACE_DESC
#define READS_D3D11_PIXEL_SHADER_TRACE_DESC
static void read_D3D11_PIXEL_SHADER_TRACE_DESC(const D3D11_PIXEL_SHADER_TRACE_DESC *of) {
    VALUE("Invocation", note_unsigned(of->Invocation));
    VALUE("X", note_signed(of->X));
    VALUE("Y", note_signed(of->Y));
    VALUE("SampleMask", note_unsigned(of->SampleMask));
}
#endif

#ifndef READS_D3D11_COMPUTE_SHADER_TRACE_DESC
#define READS_D3D11_COMPUTE_SHADER_TRACE_DESC
static void read_D3D11_COMPUTE_SHADER_TRACE_DESC(const D3D11_COMPUTE_SHADER_TRACE_DESC *of) {
    VALUE("Invocation", note_unsigned(of->Invocation));
    EACH("ThreadIDInGroup", of->ThreadIDInGroup, 3, note_unsigned(of->ThreadIDInGroup[at]));
    EACH("ThreadGroupID", of->ThreadGroupID, 3, note_unsigned(of->ThreadGroupID[at]));
}
#endif

#ifndef READS_D3D11_SHADER_TRACE_DESC
#define READS_D3D11_SHADER_TRACE_DESC
static void read_D3D11_SHADER_TRACE_DESC(const D3D11_SHADER_TRACE_DESC *of) {
    VALUE("Type", note_signed(of->Type));
    VALUE("Flags", note_unsigned(of->Flags));
    VALUE("|VertexShaderTraceDesc", read_D3D11_VERTEX_SHADER_TRACE_DESC(&of->VertexShaderTraceDesc));
    VALUE("|HullShaderTraceDesc", read_D3D11_HULL_SHADER_TRACE_DESC(&of->HullShaderTraceDesc));
    VALUE("|DomainShaderTraceDesc", read_D3D11_DOMAIN_SHADER_TRACE_DESC(&of->DomainShaderTraceDesc));
    VALUE("|GeometryShaderTraceDesc", read_D3D11_GEOMETRY_SHADER_TRACE_DESC(&of->GeometryShaderTraceDesc));
    VALUE("|PixelShaderTraceDesc", read_D3D11_PIXEL_SHADER_TRACE_DESC(&of->PixelShaderTraceDesc));
    VALUE("|ComputeShaderTraceDesc", read_D3D11_COMPUTE_SHADER_TRACE_DESC(&of->ComputeShaderTraceDesc));
}
#endif

#ifndef READS_D3D11_TRACE_STATS
#define READS_D3D11_TRACE_STATS
static void read_D3D11_TRACE_STATS(const D3D11_TRACE_STATS *of) {
    VALUE("TraceDesc", read_D3D11_SHADER_TRACE_DESC(&of->TraceDesc));
    VALUE("NumInvocationsInStamp", note_unsigned(of->NumInvocationsInStamp));
    VALUE("TargetStampIndex", note_unsigned(of->TargetStampIndex));
    VALUE("NumTraceSteps", note_unsigned(of->NumTraceSteps));
    EACH("InputMask", of->InputMask, 32, note_unsigned(of->InputMask[at]));
    EACH("OutputMask", of->OutputMask, 32, note_unsigned(of->OutputMask[at]));
    VALUE("NumTemps", note_unsigned(of->NumTemps));
    VALUE("MaxIndexableTempIndex", note_unsigned(of->MaxIndexableTempIndex));
    EACH("IndexableTempSize", of->IndexableTempSize, 4096, note_unsigned(of->IndexableTempSize[at]));
    VALUE("ImmediateConstantBufferSize", note_unsigned(of->ImmediateConstantBufferSize));
    EACH("PixelPosition", of->PixelPosition, 8, note_unsigned(of->PixelPosition[at]));
    EACH("PixelCoverageMask", of->PixelCoverageMask, 4, note_unsigned(of->PixelCoverageMask[at]));
    EACH("PixelDiscardedMask", of->PixelDiscardedMask, 4, note_unsigned(of->PixelDiscardedMask[at]));
    EACH("PixelCoverageMaskAfterShader", of->PixelCoverageMaskAfterShader, 4, note_unsigned(of->PixelCoverageMaskAfterShader[at]));
    EACH("PixelCoverageMaskAfterA2CSampleMask", of->PixelCoverageMaskAfterA2CSampleMask, 4, note_unsigned(of->PixelCoverageMaskAfterA2CSampleMask[at]));
    EACH("PixelCoverageMaskAfterA2CSampleMaskDepth", of->PixelCoverageMaskAfterA2CSampleMaskDepth, 4, note_unsigned(of->PixelCoverageMaskAfterA2CSampleMaskDepth[at]));
    EACH("PixelCoverageMaskAfterA2CSampleMaskDepthStencil", of->PixelCoverageMaskAfterA2CSampleMaskDepthStencil, 4, note_unsigned(of->PixelCoverageMaskAfterA2CSampleMaskDepthStencil[at]));
    VALUE("PSOutputsDepth", note_signed(of->PSOutputsDepth));
    VALUE("PSOutputsMask", note_signed(of->PSOutputsMask));
    VALUE("GSInputPrimitive", note_signed(of->GSInputPrimitive));
    VALUE("GSInputsPrimitiveID", note_signed(of->GSInputsPrimitiveID));
    EACH("HSOutputPatchConstantMask", of->HSOutputPatchConstantMask, 32, note_unsigned(of->HSOutputPatchConstantMask[at]));
    EACH("DSInputPatchConstantMask", of->DSInputPatchConstantMask, 32, note_unsigned(of->DSInputPatchConstantMask[at]));
}
#endif

#ifndef READS_D3D11_TRACE_REGISTER
#define READS_D3D11_TRACE_REGISTER
static void read_D3D11_TRACE_REGISTER(const D3D11_TRACE_REGISTER *of) {
    VALUE("RegType", note_signed(of->RegType));
    VALUE("|Index1D", note_unsigned(of->Index1D));
    EACH("|Index2D", of->Index2D, 2, note_unsigned(of->Index2D[at]));
    VALUE("OperandIndex", note_unsigned(of->OperandIndex));
    VALUE("Flags", note_unsigned(of->Flags));
}
#endif

#ifndef READS_D3D11_TRACE_VALUE
#define READS_D3D11_TRACE_VALUE
static void read_D3D11_TRACE_VALUE(const D3D11_TRACE_VALUE *of) {
    EACH("Bits", of->Bits, 4, note_unsigned(of->Bits[at]));
    VALUE("ValidMask", note_unsigned(of->ValidMask));
}
#endif

#ifndef READS_D3D11_TRACE_STEP
#define READS_D3D11_TRACE_STEP
static void read_D3D11_TRACE_STEP(const D3D11_TRACE_STEP *of) {
    VALUE("ID", note_unsigned(of->ID));
    VALUE("InstructionActive", note_signed(of->InstructionActive));
    VALUE("NumRegistersWritten", note_unsigned(of->NumRegistersWritten));
    VALUE("NumRegistersRead", note_unsigned(of->NumRegistersRead));
    VALUE("MiscOperations", note_unsigned(of->MiscOperations));
    VALUE("OpcodeType", note_unsigned(of->OpcodeType));
    VALUE("CurrentGlobalCycle", note_unsigned(of->CurrentGlobalCycle));
}
#endif

#ifndef READS_D3D11_VIDEO_DECODER_DESC
#define READS_D3D11_VIDEO_DECODER_DESC
static void read_D3D11_VIDEO_DECODER_DESC(const D3D11_VIDEO_DECODER_DESC *of) {
    VALUE("Guid", note_id(&of->Guid));
    VALUE("SampleWidth", note_unsigned(of->SampleWidth));
    VALUE("SampleHeight", note_unsigned(of->SampleHeight));
    VALUE("OutputFormat", note_signed(of->OutputFormat));
}
#endif

#ifndef READS_D3D11_VIDEO_DECODER_CONFIG
#define READS_D3D11_VIDEO_DECODER_CONFIG
static void read_D3D11_VIDEO_DECODER_CONFIG(const D3D11_VIDEO_DECODER_CONFIG *of) {
    VALUE("guidConfigBitstreamEncryption", note_id(&of->guidConfigBitstreamEncryption));
    VALUE("guidConfigMBcontrolEncryption", note_id(&of->guidConfigMBcontrolEncryption));
    VALUE("guidConfigResidDiffEncryption", note_id(&of->guidConfigResidDiffEncryption));
    VALUE("ConfigBitstreamRaw", note_unsigned(of->ConfigBitstreamRaw));
    VALUE("ConfigMBcontrolRasterOrder", note_unsigned(of->ConfigMBcontrolRasterOrder));
    VALUE("ConfigResidDiffHost", note_unsigned(of->ConfigResidDiffHost));
    VALUE("ConfigSpatialResid8", note_unsigned(of->ConfigSpatialResid8));
    VALUE("ConfigResid8Subtraction", note_unsigned(of->ConfigResid8Subtraction));
    VALUE("ConfigSpatialHost8or9Clipping", note_unsigned(of->ConfigSpatialHost8or9Clipping));
    VALUE("ConfigSpatialResidInterleaved", note_unsigned(of->ConfigSpatialResidInterleaved));
    VALUE("ConfigIntraResidUnsigned", note_unsigned(of->ConfigIntraResidUnsigned));
    VALUE("ConfigResidDiffAccelerator", note_unsigned(of->ConfigResidDiffAccelerator));
    VALUE("ConfigHostInverseScan", note_unsigned(of->ConfigHostInverseScan));
    VALUE("ConfigSpecificIDCT", note_unsigned(of->ConfigSpecificIDCT));
    VALUE("Config4GroupedCoefs", note_unsigned(of->Config4GroupedCoefs));
    VALUE("ConfigMinRenderTargetBuffCount", note_unsigned(of->ConfigMinRenderTargetBuffCount));
    VALUE("ConfigDecoderSpecific", note_unsigned(of->ConfigDecoderSpecific));
}
#endif

#ifndef READS_D3D11_TEX2D_VDOV
#define READS_D3D11_TEX2D_VDOV
static void read_D3D11_TEX2D_VDOV(const D3D11_TEX2D_VDOV *of) {
    VALUE("ArraySlice", note_unsigned(of->ArraySlice));
}
#endif

#ifndef READS_D3D11_VIDEO_DECODER_OUTPUT_VIEW_DESC
#define READS_D3D11_VIDEO_DECODER_OUTPUT_VIEW_DESC
static void read_D3D11_VIDEO_DECODER_OUTPUT_VIEW_DESC(const D3D11_VIDEO_DECODER_OUTPUT_VIEW_DESC *of) {
    VALUE("DecodeProfile", note_id(&of->DecodeProfile));
    VALUE("ViewDimension", note_signed(of->ViewDimension));
    VALUE("|Texture2D", read_D3D11_TEX2D_VDOV(&of->Texture2D));
}
#endif

#ifndef READS_D3D11_TEX2D_VPIV
#define READS_D3D11_TEX2D_VPIV
static void read_D3D11_TEX2D_VPIV(const D3D11_TEX2D_VPIV *of) {
    VALUE("MipSlice", note_unsigned(of->MipSlice));
    VALUE("ArraySlice", note_unsigned(of->ArraySlice));
}
#endif

#ifndef READS_D3D11_VIDEO_PROCESSOR_INPUT_VIEW_DESC
#define READS_D3D11_VIDEO_PROCESSOR_INPUT_VIEW_DESC
static void read_D3D11_VIDEO_PROCESSOR_INPUT_VIEW_DESC(const D3D11_VIDEO_PROCESSOR_INPUT_VIEW_DESC *of) {
    VALUE("FourCC", note_unsigned(of->FourCC));
    VALUE("ViewDimension", note_signed(of->ViewDimension));
    VALUE("|Texture2D", read_D3D11_TEX2D_VPIV(&of->Texture2D));
}
#endif

#ifndef READS_D3D11_TEX2D_VPOV
#define READS_D3D11_TEX2D_VPOV
static void read_D3D11_TEX2D_VPOV(const D3D11_TEX2D_VPOV *of) {
    VALUE("MipSlice", note_unsigned(of->MipSlice));
}
#endif

#ifndef READS_D3D11_TEX2D_ARRAY_VPOV
#define READS_D3D11_TEX2D_ARRAY_VPOV
static void read_D3D11_TEX2D_ARRAY_VPOV(const D3D11_TEX2D_ARRAY_VPOV *of) {
    VALUE("MipSlice", note_unsigned(of->MipSlice));
    VALUE("FirstArraySlice", note_unsigned(of->FirstArraySlice));
    VALUE("ArraySize", note_unsigned(of->ArraySize));
}
#endif

#ifndef READS_D3D11_VIDEO_PROCESSOR_OUTPUT_VIEW_DESC
#define READS_D3D11_VIDEO_PROCESSOR_OUTPUT_VIEW_DESC
static void read_D3D11_VIDEO_PROCESSOR_OUTPUT_VIEW_DESC(const D3D11_VIDEO_PROCESSOR_OUTPUT_VIEW_DESC *of) {
    VALUE("ViewDimension", note_signed(of->ViewDimension));
    VALUE("|Texture2D", read_D3D11_TEX2D_VPOV(&of->Texture2D));
    VALUE("|Texture2DArray", read_D3D11_TEX2D_ARRAY_VPOV(&of->Texture2DArray));
}
#endif

#ifndef READS_DXGI_RATIONAL
#define READS_DXGI_RATIONAL
static void read_DXGI_RATIONAL(const DXGI_RATIONAL *of) {
    VALUE("Numerator", note_unsigned(of->Numerator));
    VALUE("Denominator", note_unsigned(of->Denominator));
}
#endif

#ifndef READS_D3D11_VIDEO_PROCESSOR_CONTENT_DESC
#define READS_D3D11_VIDEO_PROCESSOR_CONTENT_DESC
static void read_D3D11_VIDEO_PROCESSOR_CONTENT_DESC(const D3D11_VIDEO_PROCESSOR_CONTENT_DESC *of) {
    VALUE("InputFrameFormat", note_signed(of->InputFrameFormat));
    VALUE("InputFrameRate", read_DXGI_RATIONAL(&of->InputFrameRate));
    VALUE("InputWidth", note_unsigned(of->InputWidth));
    VALUE("InputHeight", note_unsigned(of->InputHeight));
    VALUE("OutputFrameRate", read_DXGI_RATIONAL(&of->OutputFrameRate));
    VALUE("OutputWidth", note_unsigned(of->OutputWidth));
    VALUE("OutputHeight", note_unsigned(of->OutputHeight));
    VALUE("Usage", note_signed(of->Usage));
}
#endif

#ifndef READS_D3D11_VIDEO_CONTENT_PROTECTION_CAPS
#define READS_D3D11_VIDEO_CONTENT_PROTECTION_CAPS
static void read_D3D11_VIDEO_CONTENT_PROTECTION_CAPS(const D3D11_VIDEO_CONTENT_PROTECTION_CAPS *of) {
    VALUE("Caps", note_unsigned(of->Caps));
    VALUE("KeyExchangeTypeCount", note_unsigned(of->KeyExchangeTypeCount));
    VALUE("BlockAlignmentSize", note_unsigned(of->BlockAlignmentSize));
    VALUE("ProtectedMemorySize", note_unsigned(of->ProtectedMemorySize));
}
#endif

#ifndef READS_D3D11_CLASS_INSTANCE_DESC
#define READS_D3D11_CLASS_INSTANCE_DESC
static void read_D3D11_CLASS_INSTANCE_DESC(const D3D11_CLASS_INSTANCE_DESC *of) {
    VALUE("InstanceId", note_unsigned(of->InstanceId));
    VALUE("InstanceIndex", note_unsigned(of->InstanceIndex));
    VALUE("TypeId", note_unsigned(of->TypeId));
    VALUE("ConstantBuffer", note_unsigned(of->ConstantBuffer));
    VALUE("BaseConstantBufferOffset", note_unsigned(of->BaseConstantBufferOffset));
    VALUE("BaseTexture", note_unsigned(of->BaseTexture));
    VALUE("BaseSampler", note_unsigned(of->BaseSampler));
    VALUE("Created", note_signed(of->Created));
}
#endif

#ifndef READS_D3D11_RENDER_TARGET_BLEND_DESC1
#define READS_D3D11_RENDER_TARGET_BLEND_DESC1
static void read_D3D11_RENDER_TARGET_BLEND_DESC1(const D3D11_RENDER_TARGET_BLEND_DESC1 *of) {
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

#ifndef READS_D3D11_BLEND_DESC1
#define READS_D3D11_BLEND_DESC1
static void read_D3D11_BLEND_DESC1(const D3D11_BLEND_DESC1 *of) {
    VALUE("AlphaToCoverageEnable", note_signed(of->AlphaToCoverageEnable));
    VALUE("IndependentBlendEnable", note_signed(of->IndependentBlendEnable));
    EACH("RenderTarget", of->RenderTarget, 8, read_D3D11_RENDER_TARGET_BLEND_DESC1(&of->RenderTarget[at]));
}
#endif

#ifndef READS_D3D11_RASTERIZER_DESC1
#define READS_D3D11_RASTERIZER_DESC1
static void read_D3D11_RASTERIZER_DESC1(const D3D11_RASTERIZER_DESC1 *of) {
    VALUE("FillMode", note_signed(of->FillMode));
    VALUE("CullMode", note_signed(of->CullMode));
    VALUE("FrontCounterClockwise", note_signed(of->FrontCounterClockwise));
    VALUE("DepthBias", note_signed(of->DepthBias));
    VALUE("DepthBiasClamp", note_float(of->DepthBiasClamp));
    VALUE("SlopeScaledDepthBias", note_float(of->SlopeScaledDepthBias));
    VALUE("DepthClipEnable", note_signed(of->DepthClipEnable));
    VALUE("ScissorEnable", note_signed(of->ScissorEnable));
    VALUE("MultisampleEnable", note_signed(of->MultisampleEnable));
    VALUE("AntialiasedLineEnable", note_signed(of->AntialiasedLineEnable));
    VALUE("ForcedSampleCount", note_unsigned(of->ForcedSampleCount));
}
#endif

#ifndef READS_D3D11_MAPPED_SUBRESOURCE
#define READS_D3D11_MAPPED_SUBRESOURCE
static void read_D3D11_MAPPED_SUBRESOURCE(const D3D11_MAPPED_SUBRESOURCE *of) {
    VALUE("pData", note_memory(of->pData));
    VALUE("RowPitch", note_unsigned(of->RowPitch));
    VALUE("DepthPitch", note_unsigned(of->DepthPitch));
}
#endif

#ifndef READS_D3D11_VIEWPORT
#define READS_D3D11_VIEWPORT
static void read_D3D11_VIEWPORT(const D3D11_VIEWPORT *of) {
    VALUE("TopLeftX", note_float(of->TopLeftX));
    VALUE("TopLeftY", note_float(of->TopLeftY));
    VALUE("Width", note_float(of->Width));
    VALUE("Height", note_float(of->Height));
    VALUE("MinDepth", note_float(of->MinDepth));
    VALUE("MaxDepth", note_float(of->MaxDepth));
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

#ifndef READS_D3D11_BOX
#define READS_D3D11_BOX
static void read_D3D11_BOX(const D3D11_BOX *of) {
    VALUE("left", note_unsigned(of->left));
    VALUE("top", note_unsigned(of->top));
    VALUE("front", note_unsigned(of->front));
    VALUE("right", note_unsigned(of->right));
    VALUE("bottom", note_unsigned(of->bottom));
    VALUE("back", note_unsigned(of->back));
}
#endif

#ifndef READS_SECURITY_ATTRIBUTES
#define READS_SECURITY_ATTRIBUTES
static void read_SECURITY_ATTRIBUTES(const SECURITY_ATTRIBUTES *of) {
    VALUE("nLength", note_unsigned(of->nLength));
    VALUE("lpSecurityDescriptor", note_memory(of->lpSecurityDescriptor));
    VALUE("bInheritHandle", note_signed(of->bInheritHandle));
}
#endif

#ifndef READS_D3D11_ENCRYPTED_BLOCK_INFO
#define READS_D3D11_ENCRYPTED_BLOCK_INFO
static void read_D3D11_ENCRYPTED_BLOCK_INFO(const D3D11_ENCRYPTED_BLOCK_INFO *of) {
    VALUE("NumEncryptedBytesAtBeginning", note_unsigned(of->NumEncryptedBytesAtBeginning));
    VALUE("NumBytesInSkipPattern", note_unsigned(of->NumBytesInSkipPattern));
    VALUE("NumBytesInEncryptPattern", note_unsigned(of->NumBytesInEncryptPattern));
}
#endif

#ifndef READS_D3D11_VIDEO_DECODER_BUFFER_DESC
#define READS_D3D11_VIDEO_DECODER_BUFFER_DESC
static void read_D3D11_VIDEO_DECODER_BUFFER_DESC(const D3D11_VIDEO_DECODER_BUFFER_DESC *of) {
    VALUE("BufferType", note_signed(of->BufferType));
    VALUE("BufferIndex", note_unsigned(of->BufferIndex));
    VALUE("DataOffset", note_unsigned(of->DataOffset));
    VALUE("DataSize", note_unsigned(of->DataSize));
    VALUE("FirstMBaddress", note_unsigned(of->FirstMBaddress));
    VALUE("NumMBsInBuffer", note_unsigned(of->NumMBsInBuffer));
    VALUE("Width", note_unsigned(of->Width));
    VALUE("Height", note_unsigned(of->Height));
    VALUE("Stride", note_unsigned(of->Stride));
    VALUE("ReservedBits", note_unsigned(of->ReservedBits));
    VALUE("pIV", note_memory(of->pIV));
    VALUE("IVSize", note_unsigned(of->IVSize));
    VALUE("PartialEncryption", note_signed(of->PartialEncryption));
    VALUE("EncryptedBlockInfo", read_D3D11_ENCRYPTED_BLOCK_INFO(&of->EncryptedBlockInfo));
}
#endif

#ifndef READS_D3D11_VIDEO_DECODER_EXTENSION
#define READS_D3D11_VIDEO_DECODER_EXTENSION
static void read_D3D11_VIDEO_DECODER_EXTENSION(const D3D11_VIDEO_DECODER_EXTENSION *of) {
    VALUE("Function", note_unsigned(of->Function));
    VALUE("pPrivateInputData", note_memory(of->pPrivateInputData));
    VALUE("PrivateInputDataSize", note_unsigned(of->PrivateInputDataSize));
    VALUE("pPrivateOutputData", note_memory(of->pPrivateOutputData));
    VALUE("PrivateOutputDataSize", note_unsigned(of->PrivateOutputDataSize));
    VALUE("ResourceCount", note_unsigned(of->ResourceCount));
    ONE("ppResourceList", of->ppResourceList, note_object(((void *const *)of->ppResourceList)[0]));
}
#endif

#ifndef READS_D3D11_VIDEO_COLOR_YCbCrA
#define READS_D3D11_VIDEO_COLOR_YCbCrA
static void read_D3D11_VIDEO_COLOR_YCbCrA(const D3D11_VIDEO_COLOR_YCbCrA *of) {
    VALUE("Y", note_float(of->Y));
    VALUE("Cb", note_float(of->Cb));
    VALUE("Cr", note_float(of->Cr));
    VALUE("A", note_float(of->A));
}
#endif

#ifndef READS_D3D11_VIDEO_COLOR_RGBA
#define READS_D3D11_VIDEO_COLOR_RGBA
static void read_D3D11_VIDEO_COLOR_RGBA(const D3D11_VIDEO_COLOR_RGBA *of) {
    VALUE("R", note_float(of->R));
    VALUE("G", note_float(of->G));
    VALUE("B", note_float(of->B));
    VALUE("A", note_float(of->A));
}
#endif

#ifndef READS_D3D11_VIDEO_COLOR
#define READS_D3D11_VIDEO_COLOR
static void read_D3D11_VIDEO_COLOR(const D3D11_VIDEO_COLOR *of) {
    VALUE("|YCbCr", read_D3D11_VIDEO_COLOR_YCbCrA(&of->YCbCr));
    VALUE("|RGBA", read_D3D11_VIDEO_COLOR_RGBA(&of->RGBA));
}
#endif

#ifndef READS_D3D11_VIDEO_PROCESSOR_COLOR_SPACE
#define READS_D3D11_VIDEO_PROCESSOR_COLOR_SPACE
static void read_D3D11_VIDEO_PROCESSOR_COLOR_SPACE(const D3D11_VIDEO_PROCESSOR_COLOR_SPACE *of) {
    VALUE("_bitfield", note_unsigned(((uint64_t)of->Usage << 0) | ((uint64_t)of->RGB_Range << 1) | ((uint64_t)of->YCbCr_Matrix << 2) | ((uint64_t)of->YCbCr_xvYCC << 3) | ((uint64_t)of->Nominal_Range << 4) | ((uint64_t)of->Reserved << 6)));
}
#endif

#ifndef READS_SIZE
#define READS_SIZE
static void read_SIZE(const SIZE *of) {
    VALUE("cx", note_signed(of->cx));
    VALUE("cy", note_signed(of->cy));
}
#endif

#ifndef READS_D3D11_VIDEO_PROCESSOR_STREAM
#define READS_D3D11_VIDEO_PROCESSOR_STREAM
static void read_D3D11_VIDEO_PROCESSOR_STREAM(const D3D11_VIDEO_PROCESSOR_STREAM *of) {
    VALUE("Enable", note_signed(of->Enable));
    VALUE("OutputIndex", note_unsigned(of->OutputIndex));
    VALUE("InputFrameOrField", note_unsigned(of->InputFrameOrField));
    VALUE("PastFrames", note_unsigned(of->PastFrames));
    VALUE("FutureFrames", note_unsigned(of->FutureFrames));
    ONE("ppPastSurfaces", of->ppPastSurfaces, note_object(((void *const *)of->ppPastSurfaces)[0]));
    VALUE("pInputSurface", note_object(of->pInputSurface));
    ONE("ppFutureSurfaces", of->ppFutureSurfaces, note_object(((void *const *)of->ppFutureSurfaces)[0]));
    ONE("ppPastSurfacesRight", of->ppPastSurfacesRight, note_object(((void *const *)of->ppPastSurfacesRight)[0]));
    VALUE("pInputSurfaceRight", note_object(of->pInputSurfaceRight));
    ONE("ppFutureSurfacesRight", of->ppFutureSurfacesRight, note_object(((void *const *)of->ppFutureSurfacesRight)[0]));
}
#endif

#ifndef READS_D3D11_OMAC
#define READS_D3D11_OMAC
static void read_D3D11_OMAC(const D3D11_OMAC *of) {
    EACH("Omac", of->Omac, 16, note_unsigned(of->Omac[at]));
}
#endif

#ifndef READS_D3D11_AUTHENTICATED_CONFIGURE_OUTPUT
#define READS_D3D11_AUTHENTICATED_CONFIGURE_OUTPUT
static void read_D3D11_AUTHENTICATED_CONFIGURE_OUTPUT(const D3D11_AUTHENTICATED_CONFIGURE_OUTPUT *of) {
    VALUE("omac", read_D3D11_OMAC(&of->omac));
    VALUE("ConfigureType", note_id(&of->ConfigureType));
    VALUE("hChannel", note_unsigned((uintptr_t)of->hChannel));
    VALUE("SequenceNumber", note_unsigned(of->SequenceNumber));
    VALUE("ReturnCode", note_signed(of->ReturnCode));
}
#endif

#ifndef READS_D3D11_VIDEO_SAMPLE_DESC
#define READS_D3D11_VIDEO_SAMPLE_DESC
static void read_D3D11_VIDEO_SAMPLE_DESC(const D3D11_VIDEO_SAMPLE_DESC *of) {
    VALUE("Width", note_unsigned(of->Width));
    VALUE("Height", note_unsigned(of->Height));
    VALUE("Format", note_signed(of->Format));
    VALUE("ColorSpace", note_signed(of->ColorSpace));
}
#endif

#ifndef READS_D3D11_VIDEO_PROCESSOR_RATE_CONVERSION_CAPS
#define READS_D3D11_VIDEO_PROCESSOR_RATE_CONVERSION_CAPS
static void read_D3D11_VIDEO_PROCESSOR_RATE_CONVERSION_CAPS(const D3D11_VIDEO_PROCESSOR_RATE_CONVERSION_CAPS *of) {
    VALUE("PastFrames", note_unsigned(of->PastFrames));
    VALUE("FutureFrames", note_unsigned(of->FutureFrames));
    VALUE("ProcessorCaps", note_unsigned(of->ProcessorCaps));
    VALUE("ITelecineCaps", note_unsigned(of->ITelecineCaps));
    VALUE("CustomRateCount", note_unsigned(of->CustomRateCount));
}
#endif

#ifndef READS_D3D11_VIDEO_PROCESSOR_CAPS
#define READS_D3D11_VIDEO_PROCESSOR_CAPS
static void read_D3D11_VIDEO_PROCESSOR_CAPS(const D3D11_VIDEO_PROCESSOR_CAPS *of) {
    VALUE("DeviceCaps", note_unsigned(of->DeviceCaps));
    VALUE("FeatureCaps", note_unsigned(of->FeatureCaps));
    VALUE("FilterCaps", note_unsigned(of->FilterCaps));
    VALUE("InputFormatCaps", note_unsigned(of->InputFormatCaps));
    VALUE("AutoStreamCaps", note_unsigned(of->AutoStreamCaps));
    VALUE("StereoCaps", note_unsigned(of->StereoCaps));
    VALUE("RateConversionCapsCount", note_unsigned(of->RateConversionCapsCount));
    VALUE("MaxInputStreams", note_unsigned(of->MaxInputStreams));
    VALUE("MaxStreamStates", note_unsigned(of->MaxStreamStates));
}
#endif

#ifndef READS_D3D11_VIDEO_PROCESSOR_CUSTOM_RATE
#define READS_D3D11_VIDEO_PROCESSOR_CUSTOM_RATE
static void read_D3D11_VIDEO_PROCESSOR_CUSTOM_RATE(const D3D11_VIDEO_PROCESSOR_CUSTOM_RATE *of) {
    VALUE("CustomRate", read_DXGI_RATIONAL(&of->CustomRate));
    VALUE("OutputFrames", note_unsigned(of->OutputFrames));
    VALUE("InputInterlaced", note_signed(of->InputInterlaced));
    VALUE("InputFramesOrFields", note_unsigned(of->InputFramesOrFields));
}
#endif

#ifndef READS_D3D11_VIDEO_PROCESSOR_FILTER_RANGE
#define READS_D3D11_VIDEO_PROCESSOR_FILTER_RANGE
static void read_D3D11_VIDEO_PROCESSOR_FILTER_RANGE(const D3D11_VIDEO_PROCESSOR_FILTER_RANGE *of) {
    VALUE("Minimum", note_signed(of->Minimum));
    VALUE("Maximum", note_signed(of->Maximum));
    VALUE("Default", note_signed(of->Default));
    VALUE("Multiplier", note_float(of->Multiplier));
}
#endif

#ifndef READS_D3D11_PACKED_MIP_DESC
#define READS_D3D11_PACKED_MIP_DESC
static void read_D3D11_PACKED_MIP_DESC(const D3D11_PACKED_MIP_DESC *of) {
    VALUE("NumStandardMips", note_unsigned(of->NumStandardMips));
    VALUE("NumPackedMips", note_unsigned(of->NumPackedMips));
    VALUE("NumTilesForPackedMips", note_unsigned(of->NumTilesForPackedMips));
    VALUE("StartTileIndexInOverallResource", note_unsigned(of->StartTileIndexInOverallResource));
}
#endif

#ifndef READS_D3D11_TILE_SHAPE
#define READS_D3D11_TILE_SHAPE
static void read_D3D11_TILE_SHAPE(const D3D11_TILE_SHAPE *of) {
    VALUE("WidthInTexels", note_unsigned(of->WidthInTexels));
    VALUE("HeightInTexels", note_unsigned(of->HeightInTexels));
    VALUE("DepthInTexels", note_unsigned(of->DepthInTexels));
}
#endif

#ifndef READS_D3D11_SUBRESOURCE_TILING
#define READS_D3D11_SUBRESOURCE_TILING
static void read_D3D11_SUBRESOURCE_TILING(const D3D11_SUBRESOURCE_TILING *of) {
    VALUE("WidthInTiles", note_unsigned(of->WidthInTiles));
    VALUE("HeightInTiles", note_unsigned(of->HeightInTiles));
    VALUE("DepthInTiles", note_unsigned(of->DepthInTiles));
    VALUE("StartTileIndexInOverallResource", note_unsigned(of->StartTileIndexInOverallResource));
}
#endif

#ifndef READS_D3D11_VIDEO_DECODER_SUB_SAMPLE_MAPPING_BLOCK
#define READS_D3D11_VIDEO_DECODER_SUB_SAMPLE_MAPPING_BLOCK
static void read_D3D11_VIDEO_DECODER_SUB_SAMPLE_MAPPING_BLOCK(const D3D11_VIDEO_DECODER_SUB_SAMPLE_MAPPING_BLOCK *of) {
    VALUE("ClearSize", note_unsigned(of->ClearSize));
    VALUE("EncryptedSize", note_unsigned(of->EncryptedSize));
}
#endif

#ifndef READS_D3D11_VIDEO_DECODER_BUFFER_DESC1
#define READS_D3D11_VIDEO_DECODER_BUFFER_DESC1
static void read_D3D11_VIDEO_DECODER_BUFFER_DESC1(const D3D11_VIDEO_DECODER_BUFFER_DESC1 *of) {
    VALUE("BufferType", note_signed(of->BufferType));
    VALUE("DataOffset", note_unsigned(of->DataOffset));
    VALUE("DataSize", note_unsigned(of->DataSize));
    VALUE("pIV", note_memory(of->pIV));
    VALUE("IVSize", note_unsigned(of->IVSize));
    ONE("pSubSampleMappingBlock", of->pSubSampleMappingBlock, read_D3D11_VIDEO_DECODER_SUB_SAMPLE_MAPPING_BLOCK(&((const D3D11_VIDEO_DECODER_SUB_SAMPLE_MAPPING_BLOCK *)of->pSubSampleMappingBlock)[0]));
    VALUE("SubSampleMappingCount", note_unsigned(of->SubSampleMappingCount));
}
#endif

#ifndef READS_D3D11_VIDEO_PROCESSOR_STREAM_BEHAVIOR_HINT
#define READS_D3D11_VIDEO_PROCESSOR_STREAM_BEHAVIOR_HINT
static void read_D3D11_VIDEO_PROCESSOR_STREAM_BEHAVIOR_HINT(const D3D11_VIDEO_PROCESSOR_STREAM_BEHAVIOR_HINT *of) {
    VALUE("Enable", note_signed(of->Enable));
    VALUE("Width", note_unsigned(of->Width));
    VALUE("Height", note_unsigned(of->Height));
    VALUE("Format", note_signed(of->Format));
}
#endif

#ifndef READS_D3D11_TEXTURE2D_DESC1
#define READS_D3D11_TEXTURE2D_DESC1
static void read_D3D11_TEXTURE2D_DESC1(const D3D11_TEXTURE2D_DESC1 *of) {
    VALUE("Width", note_unsigned(of->Width));
    VALUE("Height", note_unsigned(of->Height));
    VALUE("MipLevels", note_unsigned(of->MipLevels));
    VALUE("ArraySize", note_unsigned(of->ArraySize));
    VALUE("Format", note_signed(of->Format));
    VALUE("SampleDesc", read_DXGI_SAMPLE_DESC(&of->SampleDesc));
    VALUE("Usage", note_signed(of->Usage));
    VALUE("BindFlags", note_unsigned(of->BindFlags));
    VALUE("CPUAccessFlags", note_unsigned(of->CPUAccessFlags));
    VALUE("MiscFlags", note_unsigned(of->MiscFlags));
    VALUE("TextureLayout", note_signed(of->TextureLayout));
}
#endif

#ifndef READS_D3D11_TEXTURE3D_DESC1
#define READS_D3D11_TEXTURE3D_DESC1
static void read_D3D11_TEXTURE3D_DESC1(const D3D11_TEXTURE3D_DESC1 *of) {
    VALUE("Width", note_unsigned(of->Width));
    VALUE("Height", note_unsigned(of->Height));
    VALUE("Depth", note_unsigned(of->Depth));
    VALUE("MipLevels", note_unsigned(of->MipLevels));
    VALUE("Format", note_signed(of->Format));
    VALUE("Usage", note_signed(of->Usage));
    VALUE("BindFlags", note_unsigned(of->BindFlags));
    VALUE("CPUAccessFlags", note_unsigned(of->CPUAccessFlags));
    VALUE("MiscFlags", note_unsigned(of->MiscFlags));
    VALUE("TextureLayout", note_signed(of->TextureLayout));
}
#endif

#ifndef READS_D3D11_RASTERIZER_DESC2
#define READS_D3D11_RASTERIZER_DESC2
static void read_D3D11_RASTERIZER_DESC2(const D3D11_RASTERIZER_DESC2 *of) {
    VALUE("FillMode", note_signed(of->FillMode));
    VALUE("CullMode", note_signed(of->CullMode));
    VALUE("FrontCounterClockwise", note_signed(of->FrontCounterClockwise));
    VALUE("DepthBias", note_signed(of->DepthBias));
    VALUE("DepthBiasClamp", note_float(of->DepthBiasClamp));
    VALUE("SlopeScaledDepthBias", note_float(of->SlopeScaledDepthBias));
    VALUE("DepthClipEnable", note_signed(of->DepthClipEnable));
    VALUE("ScissorEnable", note_signed(of->ScissorEnable));
    VALUE("MultisampleEnable", note_signed(of->MultisampleEnable));
    VALUE("AntialiasedLineEnable", note_signed(of->AntialiasedLineEnable));
    VALUE("ForcedSampleCount", note_unsigned(of->ForcedSampleCount));
    VALUE("ConservativeRaster", note_signed(of->ConservativeRaster));
}
#endif

#ifndef READS_D3D11_TEX2D_SRV1
#define READS_D3D11_TEX2D_SRV1
static void read_D3D11_TEX2D_SRV1(const D3D11_TEX2D_SRV1 *of) {
    VALUE("MostDetailedMip", note_unsigned(of->MostDetailedMip));
    VALUE("MipLevels", note_unsigned(of->MipLevels));
    VALUE("PlaneSlice", note_unsigned(of->PlaneSlice));
}
#endif

#ifndef READS_D3D11_TEX2D_ARRAY_SRV1
#define READS_D3D11_TEX2D_ARRAY_SRV1
static void read_D3D11_TEX2D_ARRAY_SRV1(const D3D11_TEX2D_ARRAY_SRV1 *of) {
    VALUE("MostDetailedMip", note_unsigned(of->MostDetailedMip));
    VALUE("MipLevels", note_unsigned(of->MipLevels));
    VALUE("FirstArraySlice", note_unsigned(of->FirstArraySlice));
    VALUE("ArraySize", note_unsigned(of->ArraySize));
    VALUE("PlaneSlice", note_unsigned(of->PlaneSlice));
}
#endif

#ifndef READS_D3D11_SHADER_RESOURCE_VIEW_DESC1
#define READS_D3D11_SHADER_RESOURCE_VIEW_DESC1
static void read_D3D11_SHADER_RESOURCE_VIEW_DESC1(const D3D11_SHADER_RESOURCE_VIEW_DESC1 *of) {
    VALUE("Format", note_signed(of->Format));
    VALUE("ViewDimension", note_signed(of->ViewDimension));
    VALUE("|Buffer", read_D3D11_BUFFER_SRV(&of->Buffer));
    VALUE("|Texture1D", read_D3D11_TEX1D_SRV(&of->Texture1D));
    VALUE("|Texture1DArray", read_D3D11_TEX1D_ARRAY_SRV(&of->Texture1DArray));
    VALUE("|Texture2D", read_D3D11_TEX2D_SRV1(&of->Texture2D));
    VALUE("|Texture2DArray", read_D3D11_TEX2D_ARRAY_SRV1(&of->Texture2DArray));
    VALUE("|Texture2DMS", read_D3D11_TEX2DMS_SRV(&of->Texture2DMS));
    VALUE("|Texture2DMSArray", read_D3D11_TEX2DMS_ARRAY_SRV(&of->Texture2DMSArray));
    VALUE("|Texture3D", read_D3D11_TEX3D_SRV(&of->Texture3D));
    VALUE("|TextureCube", read_D3D11_TEXCUBE_SRV(&of->TextureCube));
    VALUE("|TextureCubeArray", read_D3D11_TEXCUBE_ARRAY_SRV(&of->TextureCubeArray));
    VALUE("|BufferEx", read_D3D11_BUFFEREX_SRV(&of->BufferEx));
}
#endif

#ifndef READS_D3D11_TEX2D_UAV1
#define READS_D3D11_TEX2D_UAV1
static void read_D3D11_TEX2D_UAV1(const D3D11_TEX2D_UAV1 *of) {
    VALUE("MipSlice", note_unsigned(of->MipSlice));
    VALUE("PlaneSlice", note_unsigned(of->PlaneSlice));
}
#endif

#ifndef READS_D3D11_TEX2D_ARRAY_UAV1
#define READS_D3D11_TEX2D_ARRAY_UAV1
static void read_D3D11_TEX2D_ARRAY_UAV1(const D3D11_TEX2D_ARRAY_UAV1 *of) {
    VALUE("MipSlice", note_unsigned(of->MipSlice));
    VALUE("FirstArraySlice", note_unsigned(of->FirstArraySlice));
    VALUE("ArraySize", note_unsigned(of->ArraySize));
    VALUE("PlaneSlice", note_unsigned(of->PlaneSlice));
}
#endif

#ifndef READS_D3D11_UNORDERED_ACCESS_VIEW_DESC1
#define READS_D3D11_UNORDERED_ACCESS_VIEW_DESC1
static void read_D3D11_UNORDERED_ACCESS_VIEW_DESC1(const D3D11_UNORDERED_ACCESS_VIEW_DESC1 *of) {
    VALUE("Format", note_signed(of->Format));
    VALUE("ViewDimension", note_signed(of->ViewDimension));
    VALUE("|Buffer", read_D3D11_BUFFER_UAV(&of->Buffer));
    VALUE("|Texture1D", read_D3D11_TEX1D_UAV(&of->Texture1D));
    VALUE("|Texture1DArray", read_D3D11_TEX1D_ARRAY_UAV(&of->Texture1DArray));
    VALUE("|Texture2D", read_D3D11_TEX2D_UAV1(&of->Texture2D));
    VALUE("|Texture2DArray", read_D3D11_TEX2D_ARRAY_UAV1(&of->Texture2DArray));
    VALUE("|Texture3D", read_D3D11_TEX3D_UAV(&of->Texture3D));
}
#endif

#ifndef READS_D3D11_TEX2D_RTV1
#define READS_D3D11_TEX2D_RTV1
static void read_D3D11_TEX2D_RTV1(const D3D11_TEX2D_RTV1 *of) {
    VALUE("MipSlice", note_unsigned(of->MipSlice));
    VALUE("PlaneSlice", note_unsigned(of->PlaneSlice));
}
#endif

#ifndef READS_D3D11_TEX2D_ARRAY_RTV1
#define READS_D3D11_TEX2D_ARRAY_RTV1
static void read_D3D11_TEX2D_ARRAY_RTV1(const D3D11_TEX2D_ARRAY_RTV1 *of) {
    VALUE("MipSlice", note_unsigned(of->MipSlice));
    VALUE("FirstArraySlice", note_unsigned(of->FirstArraySlice));
    VALUE("ArraySize", note_unsigned(of->ArraySize));
    VALUE("PlaneSlice", note_unsigned(of->PlaneSlice));
}
#endif

#ifndef READS_D3D11_RENDER_TARGET_VIEW_DESC1
#define READS_D3D11_RENDER_TARGET_VIEW_DESC1
static void read_D3D11_RENDER_TARGET_VIEW_DESC1(const D3D11_RENDER_TARGET_VIEW_DESC1 *of) {
    VALUE("Format", note_signed(of->Format));
    VALUE("ViewDimension", note_signed(of->ViewDimension));
    VALUE("|Buffer", read_D3D11_BUFFER_RTV(&of->Buffer));
    VALUE("|Texture1D", read_D3D11_TEX1D_RTV(&of->Texture1D));
    VALUE("|Texture1DArray", read_D3D11_TEX1D_ARRAY_RTV(&of->Texture1DArray));
    VALUE("|Texture2D", read_D3D11_TEX2D_RTV1(&of->Texture2D));
    VALUE("|Texture2DArray", read_D3D11_TEX2D_ARRAY_RTV1(&of->Texture2DArray));
    VALUE("|Texture2DMS", read_D3D11_TEX2DMS_RTV(&of->Texture2DMS));
    VALUE("|Texture2DMSArray", read_D3D11_TEX2DMS_ARRAY_RTV(&of->Texture2DMSArray));
    VALUE("|Texture3D", read_D3D11_TEX3D_RTV(&of->Texture3D));
}
#endif

#ifndef READS_D3D11_QUERY_DESC1
#define READS_D3D11_QUERY_DESC1
static void read_D3D11_QUERY_DESC1(const D3D11_QUERY_DESC1 *of) {
    VALUE("Query", note_signed(of->Query));
    VALUE("MiscFlags", note_unsigned(of->MiscFlags));
    VALUE("ContextType", note_signed(of->ContextType));
}
#endif

#ifndef READS_D3D11_TILED_RESOURCE_COORDINATE
#define READS_D3D11_TILED_RESOURCE_COORDINATE
static void read_D3D11_TILED_RESOURCE_COORDINATE(const D3D11_TILED_RESOURCE_COORDINATE *of) {
    VALUE("X", note_unsigned(of->X));
    VALUE("Y", note_unsigned(of->Y));
    VALUE("Z", note_unsigned(of->Z));
    VALUE("Subresource", note_unsigned(of->Subresource));
}
#endif

#ifndef READS_D3D11_TILE_REGION_SIZE
#define READS_D3D11_TILE_REGION_SIZE
static void read_D3D11_TILE_REGION_SIZE(const D3D11_TILE_REGION_SIZE *of) {
    VALUE("NumTiles", note_unsigned(of->NumTiles));
    VALUE("bUseBox", note_signed(of->bUseBox));
    VALUE("Width", note_unsigned(of->Width));
    VALUE("Height", note_unsigned(of->Height));
    VALUE("Depth", note_unsigned(of->Depth));
}
#endif

#ifndef READS_D3D11_VIDEO_DECODER_BUFFER_DESC2
#define READS_D3D11_VIDEO_DECODER_BUFFER_DESC2
static void read_D3D11_VIDEO_DECODER_BUFFER_DESC2(const D3D11_VIDEO_DECODER_BUFFER_DESC2 *of) {
    VALUE("BufferType", note_signed(of->BufferType));
    VALUE("DataOffset", note_unsigned(of->DataOffset));
    VALUE("DataSize", note_unsigned(of->DataSize));
    VALUE("pIV", note_memory(of->pIV));
    VALUE("IVSize", note_unsigned(of->IVSize));
    ONE("pSubSampleMappingBlock", of->pSubSampleMappingBlock, read_D3D11_VIDEO_DECODER_SUB_SAMPLE_MAPPING_BLOCK(&((const D3D11_VIDEO_DECODER_SUB_SAMPLE_MAPPING_BLOCK *)of->pSubSampleMappingBlock)[0]));
    VALUE("SubSampleMappingCount", note_unsigned(of->SubSampleMappingCount));
    VALUE("cBlocksStripeEncrypted", note_unsigned(of->cBlocksStripeEncrypted));
    VALUE("cBlocksStripeClear", note_unsigned(of->cBlocksStripeClear));
}
#endif

#ifndef READS_DXGI_MODE_DESC
#define READS_DXGI_MODE_DESC
static void read_DXGI_MODE_DESC(const DXGI_MODE_DESC *of) {
    VALUE("Width", note_unsigned(of->Width));
    VALUE("Height", note_unsigned(of->Height));
    VALUE("RefreshRate", read_DXGI_RATIONAL(&of->RefreshRate));
    VALUE("Format", note_signed(of->Format));
    VALUE("ScanlineOrdering", note_signed(of->ScanlineOrdering));
    VALUE("Scaling", note_signed(of->Scaling));
}
#endif

#ifndef READS_DXGI_SWAP_CHAIN_DESC
#define READS_DXGI_SWAP_CHAIN_DESC
static void read_DXGI_SWAP_CHAIN_DESC(const DXGI_SWAP_CHAIN_DESC *of) {
    VALUE("BufferDesc", read_DXGI_MODE_DESC(&of->BufferDesc));
    VALUE("SampleDesc", read_DXGI_SAMPLE_DESC(&of->SampleDesc));
    VALUE("BufferUsage", note_unsigned(of->BufferUsage));
    VALUE("BufferCount", note_unsigned(of->BufferCount));
    VALUE("OutputWindow", note_unsigned((uintptr_t)of->OutputWindow));
    VALUE("Windowed", note_signed(of->Windowed));
    VALUE("SwapEffect", note_signed(of->SwapEffect));
    VALUE("Flags", note_unsigned(of->Flags));
}
#endif

static int32_t STDMETHODCALLTYPE between_ID3D11Debug_SetFeatureMask(void *This, uint32_t Mask) {
    giving("ID3D11Debug::SetFeatureMask");
    VALUE("This", note_object(This));
    VALUE("Mask", note_unsigned(Mask));
    int32_t answer = ((const ID3D11DebugVtbl *)of_the_glue(This))->SetFeatureMask(This, Mask);
    handing_out("ID3D11Debug::SetFeatureMask");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static uint32_t STDMETHODCALLTYPE between_ID3D11Debug_GetFeatureMask(void *This) {
    giving("ID3D11Debug::GetFeatureMask");
    VALUE("This", note_object(This));
    uint32_t answer = ((const ID3D11DebugVtbl *)of_the_glue(This))->GetFeatureMask(This);
    handing_out("ID3D11Debug::GetFeatureMask");
    VALUE("return", note_unsigned(answer));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11Debug_SetPresentPerRenderOpDelay(void *This, uint32_t Milliseconds) {
    giving("ID3D11Debug::SetPresentPerRenderOpDelay");
    VALUE("This", note_object(This));
    VALUE("Milliseconds", note_unsigned(Milliseconds));
    int32_t answer = ((const ID3D11DebugVtbl *)of_the_glue(This))->SetPresentPerRenderOpDelay(This, Milliseconds);
    handing_out("ID3D11Debug::SetPresentPerRenderOpDelay");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static uint32_t STDMETHODCALLTYPE between_ID3D11Debug_GetPresentPerRenderOpDelay(void *This) {
    giving("ID3D11Debug::GetPresentPerRenderOpDelay");
    VALUE("This", note_object(This));
    uint32_t answer = ((const ID3D11DebugVtbl *)of_the_glue(This))->GetPresentPerRenderOpDelay(This);
    handing_out("ID3D11Debug::GetPresentPerRenderOpDelay");
    VALUE("return", note_unsigned(answer));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11Debug_SetSwapChain(void *This, void * pSwapChain) {
    giving("ID3D11Debug::SetSwapChain");
    VALUE("This", note_object(This));
    VALUE("pSwapChain", note_object(pSwapChain));
    int32_t answer = ((const ID3D11DebugVtbl *)of_the_glue(This))->SetSwapChain(This, pSwapChain);
    handing_out("ID3D11Debug::SetSwapChain");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11Debug_GetSwapChain(void *This, void * ppSwapChain) {
    giving("ID3D11Debug::GetSwapChain");
    VALUE("This", note_object(This));
    int32_t answer = ((const ID3D11DebugVtbl *)of_the_glue(This))->GetSwapChain(This, ppSwapChain);
    handing_out("ID3D11Debug::GetSwapChain");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("ppSwapChain", ppSwapChain, note_object(((void *const *)ppSwapChain)[0]));
    ADOPT(ppSwapChain, 1, &IID_IDXGISwapChain);
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11Debug_ValidateContext(void *This, void * pContext) {
    giving("ID3D11Debug::ValidateContext");
    VALUE("This", note_object(This));
    VALUE("pContext", note_object(pContext));
    int32_t answer = ((const ID3D11DebugVtbl *)of_the_glue(This))->ValidateContext(This, pContext);
    handing_out("ID3D11Debug::ValidateContext");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11Debug_ReportLiveDeviceObjects(void *This, int32_t Flags) {
    giving("ID3D11Debug::ReportLiveDeviceObjects");
    VALUE("This", note_object(This));
    VALUE("Flags", note_signed(Flags));
    int32_t answer = ((const ID3D11DebugVtbl *)of_the_glue(This))->ReportLiveDeviceObjects(This, Flags);
    handing_out("ID3D11Debug::ReportLiveDeviceObjects");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11Debug_ValidateContextForDispatch(void *This, void * pContext) {
    giving("ID3D11Debug::ValidateContextForDispatch");
    VALUE("This", note_object(This));
    VALUE("pContext", note_object(pContext));
    int32_t answer = ((const ID3D11DebugVtbl *)of_the_glue(This))->ValidateContextForDispatch(This, pContext);
    handing_out("ID3D11Debug::ValidateContextForDispatch");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11Device_CreateBuffer(void *This, void * pDesc, void * pInitialData, void * ppBuffer) {
    giving("ID3D11Device::CreateBuffer");
    VALUE("This", note_object(This));
    ONE("pDesc", pDesc, read_D3D11_BUFFER_DESC(&((const D3D11_BUFFER_DESC *)pDesc)[0]));
    ONE("pInitialData", pInitialData, read_D3D11_SUBRESOURCE_DATA(&((const D3D11_SUBRESOURCE_DATA *)pInitialData)[0]));
    int32_t answer = ((const ID3D11DeviceVtbl *)of_the_glue(This))->CreateBuffer(This, pDesc, pInitialData, ppBuffer);
    handing_out("ID3D11Device::CreateBuffer");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("ppBuffer", ppBuffer, note_object(((void *const *)ppBuffer)[0]));
    ADOPT(ppBuffer, 1, &IID_ID3D11Buffer);
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11Device_CreateTexture1D(void *This, void * pDesc, void * pInitialData, void * ppTexture1D) {
    giving("ID3D11Device::CreateTexture1D");
    VALUE("This", note_object(This));
    ONE("pDesc", pDesc, read_D3D11_TEXTURE1D_DESC(&((const D3D11_TEXTURE1D_DESC *)pDesc)[0]));
    EACH("pInitialData", pInitialData, ((const D3D11_TEXTURE1D_DESC *)pDesc)->MipLevels * ((const D3D11_TEXTURE1D_DESC *)pDesc)->ArraySize, read_D3D11_SUBRESOURCE_DATA(&((const D3D11_SUBRESOURCE_DATA *)pInitialData)[at]));
    int32_t answer = ((const ID3D11DeviceVtbl *)of_the_glue(This))->CreateTexture1D(This, pDesc, pInitialData, ppTexture1D);
    handing_out("ID3D11Device::CreateTexture1D");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("ppTexture1D", ppTexture1D, note_object(((void *const *)ppTexture1D)[0]));
    ADOPT(ppTexture1D, 1, &IID_ID3D11Texture1D);
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11Device_CreateTexture2D(void *This, void * pDesc, void * pInitialData, void * ppTexture2D) {
    giving("ID3D11Device::CreateTexture2D");
    VALUE("This", note_object(This));
    ONE("pDesc", pDesc, read_D3D11_TEXTURE2D_DESC(&((const D3D11_TEXTURE2D_DESC *)pDesc)[0]));
    EACH("pInitialData", pInitialData, ((const D3D11_TEXTURE2D_DESC *)pDesc)->MipLevels * ((const D3D11_TEXTURE2D_DESC *)pDesc)->ArraySize, read_D3D11_SUBRESOURCE_DATA(&((const D3D11_SUBRESOURCE_DATA *)pInitialData)[at]));
    int32_t answer = ((const ID3D11DeviceVtbl *)of_the_glue(This))->CreateTexture2D(This, pDesc, pInitialData, ppTexture2D);
    handing_out("ID3D11Device::CreateTexture2D");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("ppTexture2D", ppTexture2D, note_object(((void *const *)ppTexture2D)[0]));
    ADOPT(ppTexture2D, 1, &IID_ID3D11Texture2D);
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11Device_CreateTexture3D(void *This, void * pDesc, void * pInitialData, void * ppTexture3D) {
    giving("ID3D11Device::CreateTexture3D");
    VALUE("This", note_object(This));
    ONE("pDesc", pDesc, read_D3D11_TEXTURE3D_DESC(&((const D3D11_TEXTURE3D_DESC *)pDesc)[0]));
    EACH("pInitialData", pInitialData, ((const D3D11_TEXTURE3D_DESC *)pDesc)->MipLevels, read_D3D11_SUBRESOURCE_DATA(&((const D3D11_SUBRESOURCE_DATA *)pInitialData)[at]));
    int32_t answer = ((const ID3D11DeviceVtbl *)of_the_glue(This))->CreateTexture3D(This, pDesc, pInitialData, ppTexture3D);
    handing_out("ID3D11Device::CreateTexture3D");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("ppTexture3D", ppTexture3D, note_object(((void *const *)ppTexture3D)[0]));
    ADOPT(ppTexture3D, 1, &IID_ID3D11Texture3D);
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11Device_CreateShaderResourceView(void *This, void * pResource, void * pDesc, void * ppSRView) {
    giving("ID3D11Device::CreateShaderResourceView");
    VALUE("This", note_object(This));
    VALUE("pResource", note_object(pResource));
    ONE("pDesc", pDesc, read_D3D11_SHADER_RESOURCE_VIEW_DESC(&((const D3D11_SHADER_RESOURCE_VIEW_DESC *)pDesc)[0]));
    int32_t answer = ((const ID3D11DeviceVtbl *)of_the_glue(This))->CreateShaderResourceView(This, pResource, pDesc, ppSRView);
    handing_out("ID3D11Device::CreateShaderResourceView");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("ppSRView", ppSRView, note_object(((void *const *)ppSRView)[0]));
    ADOPT(ppSRView, 1, &IID_ID3D11ShaderResourceView);
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11Device_CreateUnorderedAccessView(void *This, void * pResource, void * pDesc, void * ppUAView) {
    giving("ID3D11Device::CreateUnorderedAccessView");
    VALUE("This", note_object(This));
    VALUE("pResource", note_object(pResource));
    ONE("pDesc", pDesc, read_D3D11_UNORDERED_ACCESS_VIEW_DESC(&((const D3D11_UNORDERED_ACCESS_VIEW_DESC *)pDesc)[0]));
    int32_t answer = ((const ID3D11DeviceVtbl *)of_the_glue(This))->CreateUnorderedAccessView(This, pResource, pDesc, ppUAView);
    handing_out("ID3D11Device::CreateUnorderedAccessView");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("ppUAView", ppUAView, note_object(((void *const *)ppUAView)[0]));
    ADOPT(ppUAView, 1, &IID_ID3D11UnorderedAccessView);
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11Device_CreateRenderTargetView(void *This, void * pResource, void * pDesc, void * ppRTView) {
    giving("ID3D11Device::CreateRenderTargetView");
    VALUE("This", note_object(This));
    VALUE("pResource", note_object(pResource));
    ONE("pDesc", pDesc, read_D3D11_RENDER_TARGET_VIEW_DESC(&((const D3D11_RENDER_TARGET_VIEW_DESC *)pDesc)[0]));
    int32_t answer = ((const ID3D11DeviceVtbl *)of_the_glue(This))->CreateRenderTargetView(This, pResource, pDesc, ppRTView);
    handing_out("ID3D11Device::CreateRenderTargetView");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("ppRTView", ppRTView, note_object(((void *const *)ppRTView)[0]));
    ADOPT(ppRTView, 1, &IID_ID3D11RenderTargetView);
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11Device_CreateDepthStencilView(void *This, void * pResource, void * pDesc, void * ppDepthStencilView) {
    giving("ID3D11Device::CreateDepthStencilView");
    VALUE("This", note_object(This));
    VALUE("pResource", note_object(pResource));
    ONE("pDesc", pDesc, read_D3D11_DEPTH_STENCIL_VIEW_DESC(&((const D3D11_DEPTH_STENCIL_VIEW_DESC *)pDesc)[0]));
    int32_t answer = ((const ID3D11DeviceVtbl *)of_the_glue(This))->CreateDepthStencilView(This, pResource, pDesc, ppDepthStencilView);
    handing_out("ID3D11Device::CreateDepthStencilView");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("ppDepthStencilView", ppDepthStencilView, note_object(((void *const *)ppDepthStencilView)[0]));
    ADOPT(ppDepthStencilView, 1, &IID_ID3D11DepthStencilView);
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11Device_CreateInputLayout(void *This, void * pInputElementDescs, uint32_t NumElements, void * pShaderBytecodeWithInputSignature, uintptr_t BytecodeLength, void * ppInputLayout) {
    giving("ID3D11Device::CreateInputLayout");
    VALUE("This", note_object(This));
    EACH("pInputElementDescs", pInputElementDescs, NumElements, read_D3D11_INPUT_ELEMENT_DESC(&((const D3D11_INPUT_ELEMENT_DESC *)pInputElementDescs)[at]));
    VALUE("NumElements", note_unsigned(NumElements));
    EACH("pShaderBytecodeWithInputSignature", pShaderBytecodeWithInputSignature, BytecodeLength, note_unsigned(((const uint8_t *)pShaderBytecodeWithInputSignature)[at]));
    VALUE("BytecodeLength", note_unsigned(BytecodeLength));
    int32_t answer = ((const ID3D11DeviceVtbl *)of_the_glue(This))->CreateInputLayout(This, pInputElementDescs, NumElements, pShaderBytecodeWithInputSignature, BytecodeLength, ppInputLayout);
    handing_out("ID3D11Device::CreateInputLayout");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("ppInputLayout", ppInputLayout, note_object(((void *const *)ppInputLayout)[0]));
    ADOPT(ppInputLayout, 1, &IID_ID3D11InputLayout);
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11Device_CreateVertexShader(void *This, void * pShaderBytecode, uintptr_t BytecodeLength, void * pClassLinkage, void * ppVertexShader) {
    giving("ID3D11Device::CreateVertexShader");
    VALUE("This", note_object(This));
    EACH("pShaderBytecode", pShaderBytecode, BytecodeLength, note_unsigned(((const uint8_t *)pShaderBytecode)[at]));
    VALUE("BytecodeLength", note_unsigned(BytecodeLength));
    VALUE("pClassLinkage", note_object(pClassLinkage));
    int32_t answer = ((const ID3D11DeviceVtbl *)of_the_glue(This))->CreateVertexShader(This, pShaderBytecode, BytecodeLength, pClassLinkage, ppVertexShader);
    handing_out("ID3D11Device::CreateVertexShader");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("ppVertexShader", ppVertexShader, note_object(((void *const *)ppVertexShader)[0]));
    ADOPT(ppVertexShader, 1, &IID_ID3D11VertexShader);
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11Device_CreateGeometryShader(void *This, void * pShaderBytecode, uintptr_t BytecodeLength, void * pClassLinkage, void * ppGeometryShader) {
    giving("ID3D11Device::CreateGeometryShader");
    VALUE("This", note_object(This));
    EACH("pShaderBytecode", pShaderBytecode, BytecodeLength, note_unsigned(((const uint8_t *)pShaderBytecode)[at]));
    VALUE("BytecodeLength", note_unsigned(BytecodeLength));
    VALUE("pClassLinkage", note_object(pClassLinkage));
    int32_t answer = ((const ID3D11DeviceVtbl *)of_the_glue(This))->CreateGeometryShader(This, pShaderBytecode, BytecodeLength, pClassLinkage, ppGeometryShader);
    handing_out("ID3D11Device::CreateGeometryShader");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("ppGeometryShader", ppGeometryShader, note_object(((void *const *)ppGeometryShader)[0]));
    ADOPT(ppGeometryShader, 1, &IID_ID3D11GeometryShader);
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11Device_CreateGeometryShaderWithStreamOutput(void *This, void * pShaderBytecode, uintptr_t BytecodeLength, void * pSODeclaration, uint32_t NumEntries, void * pBufferStrides, uint32_t NumStrides, uint32_t RasterizedStream, void * pClassLinkage, void * ppGeometryShader) {
    giving("ID3D11Device::CreateGeometryShaderWithStreamOutput");
    VALUE("This", note_object(This));
    EACH("pShaderBytecode", pShaderBytecode, BytecodeLength, note_unsigned(((const uint8_t *)pShaderBytecode)[at]));
    VALUE("BytecodeLength", note_unsigned(BytecodeLength));
    EACH("pSODeclaration", pSODeclaration, NumEntries, read_D3D11_SO_DECLARATION_ENTRY(&((const D3D11_SO_DECLARATION_ENTRY *)pSODeclaration)[at]));
    VALUE("NumEntries", note_unsigned(NumEntries));
    EACH("pBufferStrides", pBufferStrides, NumStrides, note_unsigned(((const uint32_t *)pBufferStrides)[at]));
    VALUE("NumStrides", note_unsigned(NumStrides));
    VALUE("RasterizedStream", note_unsigned(RasterizedStream));
    VALUE("pClassLinkage", note_object(pClassLinkage));
    int32_t answer = ((const ID3D11DeviceVtbl *)of_the_glue(This))->CreateGeometryShaderWithStreamOutput(This, pShaderBytecode, BytecodeLength, pSODeclaration, NumEntries, pBufferStrides, NumStrides, RasterizedStream, pClassLinkage, ppGeometryShader);
    handing_out("ID3D11Device::CreateGeometryShaderWithStreamOutput");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("ppGeometryShader", ppGeometryShader, note_object(((void *const *)ppGeometryShader)[0]));
    ADOPT(ppGeometryShader, 1, &IID_ID3D11GeometryShader);
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11Device_CreatePixelShader(void *This, void * pShaderBytecode, uintptr_t BytecodeLength, void * pClassLinkage, void * ppPixelShader) {
    giving("ID3D11Device::CreatePixelShader");
    VALUE("This", note_object(This));
    EACH("pShaderBytecode", pShaderBytecode, BytecodeLength, note_unsigned(((const uint8_t *)pShaderBytecode)[at]));
    VALUE("BytecodeLength", note_unsigned(BytecodeLength));
    VALUE("pClassLinkage", note_object(pClassLinkage));
    int32_t answer = ((const ID3D11DeviceVtbl *)of_the_glue(This))->CreatePixelShader(This, pShaderBytecode, BytecodeLength, pClassLinkage, ppPixelShader);
    handing_out("ID3D11Device::CreatePixelShader");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("ppPixelShader", ppPixelShader, note_object(((void *const *)ppPixelShader)[0]));
    ADOPT(ppPixelShader, 1, &IID_ID3D11PixelShader);
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11Device_CreateHullShader(void *This, void * pShaderBytecode, uintptr_t BytecodeLength, void * pClassLinkage, void * ppHullShader) {
    giving("ID3D11Device::CreateHullShader");
    VALUE("This", note_object(This));
    EACH("pShaderBytecode", pShaderBytecode, BytecodeLength, note_unsigned(((const uint8_t *)pShaderBytecode)[at]));
    VALUE("BytecodeLength", note_unsigned(BytecodeLength));
    VALUE("pClassLinkage", note_object(pClassLinkage));
    int32_t answer = ((const ID3D11DeviceVtbl *)of_the_glue(This))->CreateHullShader(This, pShaderBytecode, BytecodeLength, pClassLinkage, ppHullShader);
    handing_out("ID3D11Device::CreateHullShader");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("ppHullShader", ppHullShader, note_object(((void *const *)ppHullShader)[0]));
    ADOPT(ppHullShader, 1, &IID_ID3D11HullShader);
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11Device_CreateDomainShader(void *This, void * pShaderBytecode, uintptr_t BytecodeLength, void * pClassLinkage, void * ppDomainShader) {
    giving("ID3D11Device::CreateDomainShader");
    VALUE("This", note_object(This));
    EACH("pShaderBytecode", pShaderBytecode, BytecodeLength, note_unsigned(((const uint8_t *)pShaderBytecode)[at]));
    VALUE("BytecodeLength", note_unsigned(BytecodeLength));
    VALUE("pClassLinkage", note_object(pClassLinkage));
    int32_t answer = ((const ID3D11DeviceVtbl *)of_the_glue(This))->CreateDomainShader(This, pShaderBytecode, BytecodeLength, pClassLinkage, ppDomainShader);
    handing_out("ID3D11Device::CreateDomainShader");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("ppDomainShader", ppDomainShader, note_object(((void *const *)ppDomainShader)[0]));
    ADOPT(ppDomainShader, 1, &IID_ID3D11DomainShader);
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11Device_CreateComputeShader(void *This, void * pShaderBytecode, uintptr_t BytecodeLength, void * pClassLinkage, void * ppComputeShader) {
    giving("ID3D11Device::CreateComputeShader");
    VALUE("This", note_object(This));
    EACH("pShaderBytecode", pShaderBytecode, BytecodeLength, note_unsigned(((const uint8_t *)pShaderBytecode)[at]));
    VALUE("BytecodeLength", note_unsigned(BytecodeLength));
    VALUE("pClassLinkage", note_object(pClassLinkage));
    int32_t answer = ((const ID3D11DeviceVtbl *)of_the_glue(This))->CreateComputeShader(This, pShaderBytecode, BytecodeLength, pClassLinkage, ppComputeShader);
    handing_out("ID3D11Device::CreateComputeShader");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("ppComputeShader", ppComputeShader, note_object(((void *const *)ppComputeShader)[0]));
    ADOPT(ppComputeShader, 1, &IID_ID3D11ComputeShader);
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11Device_CreateClassLinkage(void *This, void * ppLinkage) {
    giving("ID3D11Device::CreateClassLinkage");
    VALUE("This", note_object(This));
    int32_t answer = ((const ID3D11DeviceVtbl *)of_the_glue(This))->CreateClassLinkage(This, ppLinkage);
    handing_out("ID3D11Device::CreateClassLinkage");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("ppLinkage", ppLinkage, note_object(((void *const *)ppLinkage)[0]));
    ADOPT(ppLinkage, 1, &IID_ID3D11ClassLinkage);
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11Device_CreateBlendState(void *This, void * pBlendStateDesc, void * ppBlendState) {
    giving("ID3D11Device::CreateBlendState");
    VALUE("This", note_object(This));
    ONE("pBlendStateDesc", pBlendStateDesc, read_D3D11_BLEND_DESC(&((const D3D11_BLEND_DESC *)pBlendStateDesc)[0]));
    int32_t answer = ((const ID3D11DeviceVtbl *)of_the_glue(This))->CreateBlendState(This, pBlendStateDesc, ppBlendState);
    handing_out("ID3D11Device::CreateBlendState");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("ppBlendState", ppBlendState, note_object(((void *const *)ppBlendState)[0]));
    ADOPT(ppBlendState, 1, &IID_ID3D11BlendState);
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11Device_CreateDepthStencilState(void *This, void * pDepthStencilDesc, void * ppDepthStencilState) {
    giving("ID3D11Device::CreateDepthStencilState");
    VALUE("This", note_object(This));
    ONE("pDepthStencilDesc", pDepthStencilDesc, read_D3D11_DEPTH_STENCIL_DESC(&((const D3D11_DEPTH_STENCIL_DESC *)pDepthStencilDesc)[0]));
    int32_t answer = ((const ID3D11DeviceVtbl *)of_the_glue(This))->CreateDepthStencilState(This, pDepthStencilDesc, ppDepthStencilState);
    handing_out("ID3D11Device::CreateDepthStencilState");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("ppDepthStencilState", ppDepthStencilState, note_object(((void *const *)ppDepthStencilState)[0]));
    ADOPT(ppDepthStencilState, 1, &IID_ID3D11DepthStencilState);
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11Device_CreateRasterizerState(void *This, void * pRasterizerDesc, void * ppRasterizerState) {
    giving("ID3D11Device::CreateRasterizerState");
    VALUE("This", note_object(This));
    ONE("pRasterizerDesc", pRasterizerDesc, read_D3D11_RASTERIZER_DESC(&((const D3D11_RASTERIZER_DESC *)pRasterizerDesc)[0]));
    int32_t answer = ((const ID3D11DeviceVtbl *)of_the_glue(This))->CreateRasterizerState(This, pRasterizerDesc, ppRasterizerState);
    handing_out("ID3D11Device::CreateRasterizerState");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("ppRasterizerState", ppRasterizerState, note_object(((void *const *)ppRasterizerState)[0]));
    ADOPT(ppRasterizerState, 1, &IID_ID3D11RasterizerState);
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11Device_CreateSamplerState(void *This, void * pSamplerDesc, void * ppSamplerState) {
    giving("ID3D11Device::CreateSamplerState");
    VALUE("This", note_object(This));
    ONE("pSamplerDesc", pSamplerDesc, read_D3D11_SAMPLER_DESC(&((const D3D11_SAMPLER_DESC *)pSamplerDesc)[0]));
    int32_t answer = ((const ID3D11DeviceVtbl *)of_the_glue(This))->CreateSamplerState(This, pSamplerDesc, ppSamplerState);
    handing_out("ID3D11Device::CreateSamplerState");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("ppSamplerState", ppSamplerState, note_object(((void *const *)ppSamplerState)[0]));
    ADOPT(ppSamplerState, 1, &IID_ID3D11SamplerState);
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11Device_CreateQuery(void *This, void * pQueryDesc, void * ppQuery) {
    giving("ID3D11Device::CreateQuery");
    VALUE("This", note_object(This));
    ONE("pQueryDesc", pQueryDesc, read_D3D11_QUERY_DESC(&((const D3D11_QUERY_DESC *)pQueryDesc)[0]));
    int32_t answer = ((const ID3D11DeviceVtbl *)of_the_glue(This))->CreateQuery(This, pQueryDesc, ppQuery);
    handing_out("ID3D11Device::CreateQuery");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("ppQuery", ppQuery, note_object(((void *const *)ppQuery)[0]));
    ADOPT(ppQuery, 1, &IID_ID3D11Query);
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11Device_CreatePredicate(void *This, void * pPredicateDesc, void * ppPredicate) {
    giving("ID3D11Device::CreatePredicate");
    VALUE("This", note_object(This));
    ONE("pPredicateDesc", pPredicateDesc, read_D3D11_QUERY_DESC(&((const D3D11_QUERY_DESC *)pPredicateDesc)[0]));
    int32_t answer = ((const ID3D11DeviceVtbl *)of_the_glue(This))->CreatePredicate(This, pPredicateDesc, ppPredicate);
    handing_out("ID3D11Device::CreatePredicate");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("ppPredicate", ppPredicate, note_object(((void *const *)ppPredicate)[0]));
    ADOPT(ppPredicate, 1, &IID_ID3D11Predicate);
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11Device_CreateCounter(void *This, void * pCounterDesc, void * ppCounter) {
    giving("ID3D11Device::CreateCounter");
    VALUE("This", note_object(This));
    ONE("pCounterDesc", pCounterDesc, read_D3D11_COUNTER_DESC(&((const D3D11_COUNTER_DESC *)pCounterDesc)[0]));
    int32_t answer = ((const ID3D11DeviceVtbl *)of_the_glue(This))->CreateCounter(This, pCounterDesc, ppCounter);
    handing_out("ID3D11Device::CreateCounter");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("ppCounter", ppCounter, note_object(((void *const *)ppCounter)[0]));
    ADOPT(ppCounter, 1, &IID_ID3D11Counter);
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11Device_CreateDeferredContext(void *This, uint32_t ContextFlags, void * ppDeferredContext) {
    giving("ID3D11Device::CreateDeferredContext");
    VALUE("This", note_object(This));
    VALUE("ContextFlags", note_unsigned(ContextFlags));
    int32_t answer = ((const ID3D11DeviceVtbl *)of_the_glue(This))->CreateDeferredContext(This, ContextFlags, ppDeferredContext);
    handing_out("ID3D11Device::CreateDeferredContext");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("ppDeferredContext", ppDeferredContext, note_object(((void *const *)ppDeferredContext)[0]));
    ADOPT(ppDeferredContext, 1, &IID_ID3D11DeviceContext);
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11Device_OpenSharedResource(void *This, void * hResource, void * ReturnedInterface, void * ppResource) {
    giving("ID3D11Device::OpenSharedResource");
    VALUE("This", note_object(This));
    VALUE("hResource", note_unsigned((uintptr_t)hResource));
    ONE("ReturnedInterface", ReturnedInterface, note_id(&((const GUID *)ReturnedInterface)[0]));
    int32_t answer = ((const ID3D11DeviceVtbl *)of_the_glue(This))->OpenSharedResource(This, hResource, ReturnedInterface, ppResource);
    handing_out("ID3D11Device::OpenSharedResource");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("ppResource", ppResource, note_object(((void *const *)ppResource)[0]));
    ADOPT(ppResource, 1, ReturnedInterface);
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11Device_CheckFormatSupport(void *This, int32_t Format, void * pFormatSupport) {
    giving("ID3D11Device::CheckFormatSupport");
    VALUE("This", note_object(This));
    VALUE("Format", note_signed(Format));
    int32_t answer = ((const ID3D11DeviceVtbl *)of_the_glue(This))->CheckFormatSupport(This, Format, pFormatSupport);
    handing_out("ID3D11Device::CheckFormatSupport");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("pFormatSupport", pFormatSupport, note_unsigned(((const uint32_t *)pFormatSupport)[0]));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11Device_CheckMultisampleQualityLevels(void *This, int32_t Format, uint32_t SampleCount, void * pNumQualityLevels) {
    giving("ID3D11Device::CheckMultisampleQualityLevels");
    VALUE("This", note_object(This));
    VALUE("Format", note_signed(Format));
    VALUE("SampleCount", note_unsigned(SampleCount));
    int32_t answer = ((const ID3D11DeviceVtbl *)of_the_glue(This))->CheckMultisampleQualityLevels(This, Format, SampleCount, pNumQualityLevels);
    handing_out("ID3D11Device::CheckMultisampleQualityLevels");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("pNumQualityLevels", pNumQualityLevels, note_unsigned(((const uint32_t *)pNumQualityLevels)[0]));
    return answer;
}

static void STDMETHODCALLTYPE between_ID3D11Device_CheckCounterInfo(void *This, void * pCounterInfo) {
    giving("ID3D11Device::CheckCounterInfo");
    VALUE("This", note_object(This));
    ((const ID3D11DeviceVtbl *)of_the_glue(This))->CheckCounterInfo(This, pCounterInfo);
    handing_out("ID3D11Device::CheckCounterInfo");
    ONE("pCounterInfo", pCounterInfo, read_D3D11_COUNTER_INFO(&((const D3D11_COUNTER_INFO *)pCounterInfo)[0]));
}

static int32_t STDMETHODCALLTYPE between_ID3D11Device_CheckCounter(void *This, void * pDesc, void * pType, void * pActiveCounters, void * szName, void * pNameLength, void * szUnits, void * pUnitsLength, void * szDescription, void * pDescriptionLength) {
    giving("ID3D11Device::CheckCounter");
    VALUE("This", note_object(This));
    ONE("pDesc", pDesc, read_D3D11_COUNTER_DESC(&((const D3D11_COUNTER_DESC *)pDesc)[0]));
    VALUE("szName", note_text(szName));
    ONE("pNameLength", pNameLength, note_unsigned(((const uint32_t *)pNameLength)[0]));
    VALUE("szUnits", note_text(szUnits));
    ONE("pUnitsLength", pUnitsLength, note_unsigned(((const uint32_t *)pUnitsLength)[0]));
    VALUE("szDescription", note_text(szDescription));
    ONE("pDescriptionLength", pDescriptionLength, note_unsigned(((const uint32_t *)pDescriptionLength)[0]));
    int32_t answer = ((const ID3D11DeviceVtbl *)of_the_glue(This))->CheckCounter(This, pDesc, pType, pActiveCounters, szName, pNameLength, szUnits, pUnitsLength, szDescription, pDescriptionLength);
    handing_out("ID3D11Device::CheckCounter");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("pType", pType, note_signed(((const int32_t *)pType)[0]));
    ONE("pActiveCounters", pActiveCounters, note_unsigned(((const uint32_t *)pActiveCounters)[0]));
    ONE("pNameLength", pNameLength, note_unsigned(((const uint32_t *)pNameLength)[0]));
    ONE("pUnitsLength", pUnitsLength, note_unsigned(((const uint32_t *)pUnitsLength)[0]));
    ONE("pDescriptionLength", pDescriptionLength, note_unsigned(((const uint32_t *)pDescriptionLength)[0]));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11Device_CheckFeatureSupport(void *This, int32_t Feature, void * pFeatureSupportData, uint32_t FeatureSupportDataSize) {
    giving("ID3D11Device::CheckFeatureSupport");
    VALUE("This", note_object(This));
    VALUE("Feature", note_signed(Feature));
    ROOM("pFeatureSupportData", pFeatureSupportData, FeatureSupportDataSize);
    VALUE("FeatureSupportDataSize", note_unsigned(FeatureSupportDataSize));
    int32_t answer = ((const ID3D11DeviceVtbl *)of_the_glue(This))->CheckFeatureSupport(This, Feature, pFeatureSupportData, FeatureSupportDataSize);
    handing_out("ID3D11Device::CheckFeatureSupport");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    EACH("pFeatureSupportData", pFeatureSupportData, FeatureSupportDataSize, note_unsigned(((const uint8_t *)pFeatureSupportData)[at]));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11Device_GetPrivateData(void *This, void * guid, void * pDataSize, void * pData) {
    giving("ID3D11Device::GetPrivateData");
    VALUE("This", note_object(This));
    ONE("guid", guid, note_id(&((const GUID *)guid)[0]));
    ONE("pDataSize", pDataSize, note_unsigned(((const uint32_t *)pDataSize)[0]));
    ROOM("pData", pData, COUNT_AT(pDataSize));
    int32_t answer = ((const ID3D11DeviceVtbl *)of_the_glue(This))->GetPrivateData(This, guid, pDataSize, pData);
    handing_out("ID3D11Device::GetPrivateData");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("pDataSize", pDataSize, note_unsigned(((const uint32_t *)pDataSize)[0]));
    EACH("pData", pData, COUNT_AT(pDataSize), note_unsigned(((const uint8_t *)pData)[at]));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11Device_SetPrivateData(void *This, void * guid, uint32_t DataSize, void * pData) {
    giving("ID3D11Device::SetPrivateData");
    VALUE("This", note_object(This));
    ONE("guid", guid, note_id(&((const GUID *)guid)[0]));
    VALUE("DataSize", note_unsigned(DataSize));
    EACH("pData", pData, DataSize, note_unsigned(((const uint8_t *)pData)[at]));
    int32_t answer = ((const ID3D11DeviceVtbl *)of_the_glue(This))->SetPrivateData(This, guid, DataSize, pData);
    handing_out("ID3D11Device::SetPrivateData");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11Device_SetPrivateDataInterface(void *This, void * guid, void * pData) {
    giving("ID3D11Device::SetPrivateDataInterface");
    VALUE("This", note_object(This));
    ONE("guid", guid, note_id(&((const GUID *)guid)[0]));
    VALUE("pData", note_object(pData));
    int32_t answer = ((const ID3D11DeviceVtbl *)of_the_glue(This))->SetPrivateDataInterface(This, guid, pData);
    handing_out("ID3D11Device::SetPrivateDataInterface");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11Device_GetFeatureLevel(void *This) {
    giving("ID3D11Device::GetFeatureLevel");
    VALUE("This", note_object(This));
    int32_t answer = ((const ID3D11DeviceVtbl *)of_the_glue(This))->GetFeatureLevel(This);
    handing_out("ID3D11Device::GetFeatureLevel");
    VALUE("return", note_signed(answer));
    return answer;
}

static uint32_t STDMETHODCALLTYPE between_ID3D11Device_GetCreationFlags(void *This) {
    giving("ID3D11Device::GetCreationFlags");
    VALUE("This", note_object(This));
    uint32_t answer = ((const ID3D11DeviceVtbl *)of_the_glue(This))->GetCreationFlags(This);
    handing_out("ID3D11Device::GetCreationFlags");
    VALUE("return", note_unsigned(answer));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11Device_GetDeviceRemovedReason(void *This) {
    giving("ID3D11Device::GetDeviceRemovedReason");
    VALUE("This", note_object(This));
    int32_t answer = ((const ID3D11DeviceVtbl *)of_the_glue(This))->GetDeviceRemovedReason(This);
    handing_out("ID3D11Device::GetDeviceRemovedReason");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static void STDMETHODCALLTYPE between_ID3D11Device_GetImmediateContext(void *This, void * ppImmediateContext) {
    giving("ID3D11Device::GetImmediateContext");
    VALUE("This", note_object(This));
    ((const ID3D11DeviceVtbl *)of_the_glue(This))->GetImmediateContext(This, ppImmediateContext);
    handing_out("ID3D11Device::GetImmediateContext");
    ONE("ppImmediateContext", ppImmediateContext, note_object(((void *const *)ppImmediateContext)[0]));
    ADOPT(ppImmediateContext, 1, &IID_ID3D11DeviceContext);
}

static int32_t STDMETHODCALLTYPE between_ID3D11Device_SetExceptionMode(void *This, uint32_t RaiseFlags) {
    giving("ID3D11Device::SetExceptionMode");
    VALUE("This", note_object(This));
    VALUE("RaiseFlags", note_unsigned(RaiseFlags));
    int32_t answer = ((const ID3D11DeviceVtbl *)of_the_glue(This))->SetExceptionMode(This, RaiseFlags);
    handing_out("ID3D11Device::SetExceptionMode");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static uint32_t STDMETHODCALLTYPE between_ID3D11Device_GetExceptionMode(void *This) {
    giving("ID3D11Device::GetExceptionMode");
    VALUE("This", note_object(This));
    uint32_t answer = ((const ID3D11DeviceVtbl *)of_the_glue(This))->GetExceptionMode(This);
    handing_out("ID3D11Device::GetExceptionMode");
    VALUE("return", note_unsigned(answer));
    return answer;
}

static void STDMETHODCALLTYPE between_ID3D11DeviceChild_GetDevice(void *This, void * ppDevice) {
    giving("ID3D11DeviceChild::GetDevice");
    VALUE("This", note_object(This));
    ((const ID3D11DeviceChildVtbl *)of_the_glue(This))->GetDevice(This, ppDevice);
    handing_out("ID3D11DeviceChild::GetDevice");
    ONE("ppDevice", ppDevice, note_object(((void *const *)ppDevice)[0]));
    ADOPT(ppDevice, 1, &IID_ID3D11Device);
}

static int32_t STDMETHODCALLTYPE between_ID3D11DeviceChild_GetPrivateData(void *This, void * guid, void * pDataSize, void * pData) {
    giving("ID3D11DeviceChild::GetPrivateData");
    VALUE("This", note_object(This));
    ONE("guid", guid, note_id(&((const GUID *)guid)[0]));
    ONE("pDataSize", pDataSize, note_unsigned(((const uint32_t *)pDataSize)[0]));
    ROOM("pData", pData, COUNT_AT(pDataSize));
    int32_t answer = ((const ID3D11DeviceChildVtbl *)of_the_glue(This))->GetPrivateData(This, guid, pDataSize, pData);
    handing_out("ID3D11DeviceChild::GetPrivateData");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("pDataSize", pDataSize, note_unsigned(((const uint32_t *)pDataSize)[0]));
    EACH("pData", pData, COUNT_AT(pDataSize), note_unsigned(((const uint8_t *)pData)[at]));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11DeviceChild_SetPrivateData(void *This, void * guid, uint32_t DataSize, void * pData) {
    giving("ID3D11DeviceChild::SetPrivateData");
    VALUE("This", note_object(This));
    ONE("guid", guid, note_id(&((const GUID *)guid)[0]));
    VALUE("DataSize", note_unsigned(DataSize));
    EACH("pData", pData, DataSize, note_unsigned(((const uint8_t *)pData)[at]));
    int32_t answer = ((const ID3D11DeviceChildVtbl *)of_the_glue(This))->SetPrivateData(This, guid, DataSize, pData);
    handing_out("ID3D11DeviceChild::SetPrivateData");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11DeviceChild_SetPrivateDataInterface(void *This, void * guid, void * pData) {
    giving("ID3D11DeviceChild::SetPrivateDataInterface");
    VALUE("This", note_object(This));
    ONE("guid", guid, note_id(&((const GUID *)guid)[0]));
    VALUE("pData", note_object(pData));
    int32_t answer = ((const ID3D11DeviceChildVtbl *)of_the_glue(This))->SetPrivateDataInterface(This, guid, pData);
    handing_out("ID3D11DeviceChild::SetPrivateDataInterface");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11InfoQueue_SetMessageCountLimit(void *This, uint64_t MessageCountLimit) {
    giving("ID3D11InfoQueue::SetMessageCountLimit");
    VALUE("This", note_object(This));
    VALUE("MessageCountLimit", note_unsigned(MessageCountLimit));
    int32_t answer = ((const ID3D11InfoQueueVtbl *)of_the_glue(This))->SetMessageCountLimit(This, MessageCountLimit);
    handing_out("ID3D11InfoQueue::SetMessageCountLimit");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static void STDMETHODCALLTYPE between_ID3D11InfoQueue_ClearStoredMessages(void *This) {
    giving("ID3D11InfoQueue::ClearStoredMessages");
    VALUE("This", note_object(This));
    ((const ID3D11InfoQueueVtbl *)of_the_glue(This))->ClearStoredMessages(This);
    handing_out("ID3D11InfoQueue::ClearStoredMessages");
}

static int32_t STDMETHODCALLTYPE between_ID3D11InfoQueue_GetMessage(void *This, uint64_t MessageIndex, void * pMessage, void * pMessageByteLength) {
    giving("ID3D11InfoQueue::GetMessage");
    VALUE("This", note_object(This));
    VALUE("MessageIndex", note_unsigned(MessageIndex));
    ROOM("pMessage", pMessage, COUNT_AT(pMessageByteLength));
    ONE("pMessageByteLength", pMessageByteLength, note_unsigned(((const uintptr_t *)pMessageByteLength)[0]));
    int32_t answer = ((const ID3D11InfoQueueVtbl *)of_the_glue(This))->GetMessage(This, MessageIndex, pMessage, pMessageByteLength);
    handing_out("ID3D11InfoQueue::GetMessage");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    EACH("pMessage", pMessage, COUNT_AT(pMessageByteLength), read_D3D11_MESSAGE(&((const D3D11_MESSAGE *)pMessage)[at]));
    ONE("pMessageByteLength", pMessageByteLength, note_unsigned(((const uintptr_t *)pMessageByteLength)[0]));
    return answer;
}

static uint64_t STDMETHODCALLTYPE between_ID3D11InfoQueue_GetNumMessagesAllowedByStorageFilter(void *This) {
    giving("ID3D11InfoQueue::GetNumMessagesAllowedByStorageFilter");
    VALUE("This", note_object(This));
    uint64_t answer = ((const ID3D11InfoQueueVtbl *)of_the_glue(This))->GetNumMessagesAllowedByStorageFilter(This);
    handing_out("ID3D11InfoQueue::GetNumMessagesAllowedByStorageFilter");
    VALUE("return", note_unsigned(answer));
    return answer;
}

static uint64_t STDMETHODCALLTYPE between_ID3D11InfoQueue_GetNumMessagesDeniedByStorageFilter(void *This) {
    giving("ID3D11InfoQueue::GetNumMessagesDeniedByStorageFilter");
    VALUE("This", note_object(This));
    uint64_t answer = ((const ID3D11InfoQueueVtbl *)of_the_glue(This))->GetNumMessagesDeniedByStorageFilter(This);
    handing_out("ID3D11InfoQueue::GetNumMessagesDeniedByStorageFilter");
    VALUE("return", note_unsigned(answer));
    return answer;
}

static uint64_t STDMETHODCALLTYPE between_ID3D11InfoQueue_GetNumStoredMessages(void *This) {
    giving("ID3D11InfoQueue::GetNumStoredMessages");
    VALUE("This", note_object(This));
    uint64_t answer = ((const ID3D11InfoQueueVtbl *)of_the_glue(This))->GetNumStoredMessages(This);
    handing_out("ID3D11InfoQueue::GetNumStoredMessages");
    VALUE("return", note_unsigned(answer));
    return answer;
}

static uint64_t STDMETHODCALLTYPE between_ID3D11InfoQueue_GetNumStoredMessagesAllowedByRetrievalFilter(void *This) {
    giving("ID3D11InfoQueue::GetNumStoredMessagesAllowedByRetrievalFilter");
    VALUE("This", note_object(This));
    uint64_t answer = ((const ID3D11InfoQueueVtbl *)of_the_glue(This))->GetNumStoredMessagesAllowedByRetrievalFilter(This);
    handing_out("ID3D11InfoQueue::GetNumStoredMessagesAllowedByRetrievalFilter");
    VALUE("return", note_unsigned(answer));
    return answer;
}

static uint64_t STDMETHODCALLTYPE between_ID3D11InfoQueue_GetNumMessagesDiscardedByMessageCountLimit(void *This) {
    giving("ID3D11InfoQueue::GetNumMessagesDiscardedByMessageCountLimit");
    VALUE("This", note_object(This));
    uint64_t answer = ((const ID3D11InfoQueueVtbl *)of_the_glue(This))->GetNumMessagesDiscardedByMessageCountLimit(This);
    handing_out("ID3D11InfoQueue::GetNumMessagesDiscardedByMessageCountLimit");
    VALUE("return", note_unsigned(answer));
    return answer;
}

static uint64_t STDMETHODCALLTYPE between_ID3D11InfoQueue_GetMessageCountLimit(void *This) {
    giving("ID3D11InfoQueue::GetMessageCountLimit");
    VALUE("This", note_object(This));
    uint64_t answer = ((const ID3D11InfoQueueVtbl *)of_the_glue(This))->GetMessageCountLimit(This);
    handing_out("ID3D11InfoQueue::GetMessageCountLimit");
    VALUE("return", note_unsigned(answer));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11InfoQueue_AddStorageFilterEntries(void *This, void * pFilter) {
    giving("ID3D11InfoQueue::AddStorageFilterEntries");
    VALUE("This", note_object(This));
    ONE("pFilter", pFilter, read_D3D11_INFO_QUEUE_FILTER(&((const D3D11_INFO_QUEUE_FILTER *)pFilter)[0]));
    int32_t answer = ((const ID3D11InfoQueueVtbl *)of_the_glue(This))->AddStorageFilterEntries(This, pFilter);
    handing_out("ID3D11InfoQueue::AddStorageFilterEntries");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11InfoQueue_GetStorageFilter(void *This, void * pFilter, void * pFilterByteLength) {
    giving("ID3D11InfoQueue::GetStorageFilter");
    VALUE("This", note_object(This));
    ROOM("pFilter", pFilter, COUNT_AT(pFilterByteLength));
    ONE("pFilterByteLength", pFilterByteLength, note_unsigned(((const uintptr_t *)pFilterByteLength)[0]));
    int32_t answer = ((const ID3D11InfoQueueVtbl *)of_the_glue(This))->GetStorageFilter(This, pFilter, pFilterByteLength);
    handing_out("ID3D11InfoQueue::GetStorageFilter");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    EACH("pFilter", pFilter, COUNT_AT(pFilterByteLength), read_D3D11_INFO_QUEUE_FILTER(&((const D3D11_INFO_QUEUE_FILTER *)pFilter)[at]));
    ONE("pFilterByteLength", pFilterByteLength, note_unsigned(((const uintptr_t *)pFilterByteLength)[0]));
    return answer;
}

static void STDMETHODCALLTYPE between_ID3D11InfoQueue_ClearStorageFilter(void *This) {
    giving("ID3D11InfoQueue::ClearStorageFilter");
    VALUE("This", note_object(This));
    ((const ID3D11InfoQueueVtbl *)of_the_glue(This))->ClearStorageFilter(This);
    handing_out("ID3D11InfoQueue::ClearStorageFilter");
}

static int32_t STDMETHODCALLTYPE between_ID3D11InfoQueue_PushEmptyStorageFilter(void *This) {
    giving("ID3D11InfoQueue::PushEmptyStorageFilter");
    VALUE("This", note_object(This));
    int32_t answer = ((const ID3D11InfoQueueVtbl *)of_the_glue(This))->PushEmptyStorageFilter(This);
    handing_out("ID3D11InfoQueue::PushEmptyStorageFilter");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11InfoQueue_PushCopyOfStorageFilter(void *This) {
    giving("ID3D11InfoQueue::PushCopyOfStorageFilter");
    VALUE("This", note_object(This));
    int32_t answer = ((const ID3D11InfoQueueVtbl *)of_the_glue(This))->PushCopyOfStorageFilter(This);
    handing_out("ID3D11InfoQueue::PushCopyOfStorageFilter");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11InfoQueue_PushStorageFilter(void *This, void * pFilter) {
    giving("ID3D11InfoQueue::PushStorageFilter");
    VALUE("This", note_object(This));
    ONE("pFilter", pFilter, read_D3D11_INFO_QUEUE_FILTER(&((const D3D11_INFO_QUEUE_FILTER *)pFilter)[0]));
    int32_t answer = ((const ID3D11InfoQueueVtbl *)of_the_glue(This))->PushStorageFilter(This, pFilter);
    handing_out("ID3D11InfoQueue::PushStorageFilter");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static void STDMETHODCALLTYPE between_ID3D11InfoQueue_PopStorageFilter(void *This) {
    giving("ID3D11InfoQueue::PopStorageFilter");
    VALUE("This", note_object(This));
    ((const ID3D11InfoQueueVtbl *)of_the_glue(This))->PopStorageFilter(This);
    handing_out("ID3D11InfoQueue::PopStorageFilter");
}

static uint32_t STDMETHODCALLTYPE between_ID3D11InfoQueue_GetStorageFilterStackSize(void *This) {
    giving("ID3D11InfoQueue::GetStorageFilterStackSize");
    VALUE("This", note_object(This));
    uint32_t answer = ((const ID3D11InfoQueueVtbl *)of_the_glue(This))->GetStorageFilterStackSize(This);
    handing_out("ID3D11InfoQueue::GetStorageFilterStackSize");
    VALUE("return", note_unsigned(answer));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11InfoQueue_AddRetrievalFilterEntries(void *This, void * pFilter) {
    giving("ID3D11InfoQueue::AddRetrievalFilterEntries");
    VALUE("This", note_object(This));
    ONE("pFilter", pFilter, read_D3D11_INFO_QUEUE_FILTER(&((const D3D11_INFO_QUEUE_FILTER *)pFilter)[0]));
    int32_t answer = ((const ID3D11InfoQueueVtbl *)of_the_glue(This))->AddRetrievalFilterEntries(This, pFilter);
    handing_out("ID3D11InfoQueue::AddRetrievalFilterEntries");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11InfoQueue_GetRetrievalFilter(void *This, void * pFilter, void * pFilterByteLength) {
    giving("ID3D11InfoQueue::GetRetrievalFilter");
    VALUE("This", note_object(This));
    ROOM("pFilter", pFilter, COUNT_AT(pFilterByteLength));
    ONE("pFilterByteLength", pFilterByteLength, note_unsigned(((const uintptr_t *)pFilterByteLength)[0]));
    int32_t answer = ((const ID3D11InfoQueueVtbl *)of_the_glue(This))->GetRetrievalFilter(This, pFilter, pFilterByteLength);
    handing_out("ID3D11InfoQueue::GetRetrievalFilter");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    EACH("pFilter", pFilter, COUNT_AT(pFilterByteLength), read_D3D11_INFO_QUEUE_FILTER(&((const D3D11_INFO_QUEUE_FILTER *)pFilter)[at]));
    ONE("pFilterByteLength", pFilterByteLength, note_unsigned(((const uintptr_t *)pFilterByteLength)[0]));
    return answer;
}

static void STDMETHODCALLTYPE between_ID3D11InfoQueue_ClearRetrievalFilter(void *This) {
    giving("ID3D11InfoQueue::ClearRetrievalFilter");
    VALUE("This", note_object(This));
    ((const ID3D11InfoQueueVtbl *)of_the_glue(This))->ClearRetrievalFilter(This);
    handing_out("ID3D11InfoQueue::ClearRetrievalFilter");
}

static int32_t STDMETHODCALLTYPE between_ID3D11InfoQueue_PushEmptyRetrievalFilter(void *This) {
    giving("ID3D11InfoQueue::PushEmptyRetrievalFilter");
    VALUE("This", note_object(This));
    int32_t answer = ((const ID3D11InfoQueueVtbl *)of_the_glue(This))->PushEmptyRetrievalFilter(This);
    handing_out("ID3D11InfoQueue::PushEmptyRetrievalFilter");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11InfoQueue_PushCopyOfRetrievalFilter(void *This) {
    giving("ID3D11InfoQueue::PushCopyOfRetrievalFilter");
    VALUE("This", note_object(This));
    int32_t answer = ((const ID3D11InfoQueueVtbl *)of_the_glue(This))->PushCopyOfRetrievalFilter(This);
    handing_out("ID3D11InfoQueue::PushCopyOfRetrievalFilter");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11InfoQueue_PushRetrievalFilter(void *This, void * pFilter) {
    giving("ID3D11InfoQueue::PushRetrievalFilter");
    VALUE("This", note_object(This));
    ONE("pFilter", pFilter, read_D3D11_INFO_QUEUE_FILTER(&((const D3D11_INFO_QUEUE_FILTER *)pFilter)[0]));
    int32_t answer = ((const ID3D11InfoQueueVtbl *)of_the_glue(This))->PushRetrievalFilter(This, pFilter);
    handing_out("ID3D11InfoQueue::PushRetrievalFilter");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static void STDMETHODCALLTYPE between_ID3D11InfoQueue_PopRetrievalFilter(void *This) {
    giving("ID3D11InfoQueue::PopRetrievalFilter");
    VALUE("This", note_object(This));
    ((const ID3D11InfoQueueVtbl *)of_the_glue(This))->PopRetrievalFilter(This);
    handing_out("ID3D11InfoQueue::PopRetrievalFilter");
}

static uint32_t STDMETHODCALLTYPE between_ID3D11InfoQueue_GetRetrievalFilterStackSize(void *This) {
    giving("ID3D11InfoQueue::GetRetrievalFilterStackSize");
    VALUE("This", note_object(This));
    uint32_t answer = ((const ID3D11InfoQueueVtbl *)of_the_glue(This))->GetRetrievalFilterStackSize(This);
    handing_out("ID3D11InfoQueue::GetRetrievalFilterStackSize");
    VALUE("return", note_unsigned(answer));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11InfoQueue_AddMessage(void *This, int32_t Category, int32_t Severity, int32_t ID, void * pDescription) {
    giving("ID3D11InfoQueue::AddMessage");
    VALUE("This", note_object(This));
    VALUE("Category", note_signed(Category));
    VALUE("Severity", note_signed(Severity));
    VALUE("ID", note_signed(ID));
    VALUE("pDescription", note_text(pDescription));
    int32_t answer = ((const ID3D11InfoQueueVtbl *)of_the_glue(This))->AddMessage(This, Category, Severity, ID, pDescription);
    handing_out("ID3D11InfoQueue::AddMessage");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11InfoQueue_AddApplicationMessage(void *This, int32_t Severity, void * pDescription) {
    giving("ID3D11InfoQueue::AddApplicationMessage");
    VALUE("This", note_object(This));
    VALUE("Severity", note_signed(Severity));
    VALUE("pDescription", note_text(pDescription));
    int32_t answer = ((const ID3D11InfoQueueVtbl *)of_the_glue(This))->AddApplicationMessage(This, Severity, pDescription);
    handing_out("ID3D11InfoQueue::AddApplicationMessage");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11InfoQueue_SetBreakOnCategory(void *This, int32_t Category, int32_t bEnable) {
    giving("ID3D11InfoQueue::SetBreakOnCategory");
    VALUE("This", note_object(This));
    VALUE("Category", note_signed(Category));
    VALUE("bEnable", note_signed(bEnable));
    int32_t answer = ((const ID3D11InfoQueueVtbl *)of_the_glue(This))->SetBreakOnCategory(This, Category, bEnable);
    handing_out("ID3D11InfoQueue::SetBreakOnCategory");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11InfoQueue_SetBreakOnSeverity(void *This, int32_t Severity, int32_t bEnable) {
    giving("ID3D11InfoQueue::SetBreakOnSeverity");
    VALUE("This", note_object(This));
    VALUE("Severity", note_signed(Severity));
    VALUE("bEnable", note_signed(bEnable));
    int32_t answer = ((const ID3D11InfoQueueVtbl *)of_the_glue(This))->SetBreakOnSeverity(This, Severity, bEnable);
    handing_out("ID3D11InfoQueue::SetBreakOnSeverity");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11InfoQueue_SetBreakOnID(void *This, int32_t ID, int32_t bEnable) {
    giving("ID3D11InfoQueue::SetBreakOnID");
    VALUE("This", note_object(This));
    VALUE("ID", note_signed(ID));
    VALUE("bEnable", note_signed(bEnable));
    int32_t answer = ((const ID3D11InfoQueueVtbl *)of_the_glue(This))->SetBreakOnID(This, ID, bEnable);
    handing_out("ID3D11InfoQueue::SetBreakOnID");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11InfoQueue_GetBreakOnCategory(void *This, int32_t Category) {
    giving("ID3D11InfoQueue::GetBreakOnCategory");
    VALUE("This", note_object(This));
    VALUE("Category", note_signed(Category));
    int32_t answer = ((const ID3D11InfoQueueVtbl *)of_the_glue(This))->GetBreakOnCategory(This, Category);
    handing_out("ID3D11InfoQueue::GetBreakOnCategory");
    VALUE("return", note_signed(answer));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11InfoQueue_GetBreakOnSeverity(void *This, int32_t Severity) {
    giving("ID3D11InfoQueue::GetBreakOnSeverity");
    VALUE("This", note_object(This));
    VALUE("Severity", note_signed(Severity));
    int32_t answer = ((const ID3D11InfoQueueVtbl *)of_the_glue(This))->GetBreakOnSeverity(This, Severity);
    handing_out("ID3D11InfoQueue::GetBreakOnSeverity");
    VALUE("return", note_signed(answer));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11InfoQueue_GetBreakOnID(void *This, int32_t ID) {
    giving("ID3D11InfoQueue::GetBreakOnID");
    VALUE("This", note_object(This));
    VALUE("ID", note_signed(ID));
    int32_t answer = ((const ID3D11InfoQueueVtbl *)of_the_glue(This))->GetBreakOnID(This, ID);
    handing_out("ID3D11InfoQueue::GetBreakOnID");
    VALUE("return", note_signed(answer));
    return answer;
}

static void STDMETHODCALLTYPE between_ID3D11InfoQueue_SetMuteDebugOutput(void *This, int32_t bMute) {
    giving("ID3D11InfoQueue::SetMuteDebugOutput");
    VALUE("This", note_object(This));
    VALUE("bMute", note_signed(bMute));
    ((const ID3D11InfoQueueVtbl *)of_the_glue(This))->SetMuteDebugOutput(This, bMute);
    handing_out("ID3D11InfoQueue::SetMuteDebugOutput");
}

static int32_t STDMETHODCALLTYPE between_ID3D11InfoQueue_GetMuteDebugOutput(void *This) {
    giving("ID3D11InfoQueue::GetMuteDebugOutput");
    VALUE("This", note_object(This));
    int32_t answer = ((const ID3D11InfoQueueVtbl *)of_the_glue(This))->GetMuteDebugOutput(This);
    handing_out("ID3D11InfoQueue::GetMuteDebugOutput");
    VALUE("return", note_signed(answer));
    return answer;
}

static void STDMETHODCALLTYPE between_ID3D11Multithread_Enter(void *This) {
    giving("ID3D11Multithread::Enter");
    VALUE("This", note_object(This));
    ((const ID3D11MultithreadVtbl *)of_the_glue(This))->Enter(This);
    handing_out("ID3D11Multithread::Enter");
}

static void STDMETHODCALLTYPE between_ID3D11Multithread_Leave(void *This) {
    giving("ID3D11Multithread::Leave");
    VALUE("This", note_object(This));
    ((const ID3D11MultithreadVtbl *)of_the_glue(This))->Leave(This);
    handing_out("ID3D11Multithread::Leave");
}

static int32_t STDMETHODCALLTYPE between_ID3D11Multithread_SetMultithreadProtected(void *This, int32_t bMTProtect) {
    giving("ID3D11Multithread::SetMultithreadProtected");
    VALUE("This", note_object(This));
    VALUE("bMTProtect", note_signed(bMTProtect));
    int32_t answer = ((const ID3D11MultithreadVtbl *)of_the_glue(This))->SetMultithreadProtected(This, bMTProtect);
    handing_out("ID3D11Multithread::SetMultithreadProtected");
    VALUE("return", note_signed(answer));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11Multithread_GetMultithreadProtected(void *This) {
    giving("ID3D11Multithread::GetMultithreadProtected");
    VALUE("This", note_object(This));
    int32_t answer = ((const ID3D11MultithreadVtbl *)of_the_glue(This))->GetMultithreadProtected(This);
    handing_out("ID3D11Multithread::GetMultithreadProtected");
    VALUE("return", note_signed(answer));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11RefDefaultTrackingOptions_SetTrackingOptions(void *This, uint32_t ResourceTypeFlags, uint32_t Options) {
    giving("ID3D11RefDefaultTrackingOptions::SetTrackingOptions");
    VALUE("This", note_object(This));
    VALUE("ResourceTypeFlags", note_unsigned(ResourceTypeFlags));
    VALUE("Options", note_unsigned(Options));
    int32_t answer = ((const ID3D11RefDefaultTrackingOptionsVtbl *)of_the_glue(This))->SetTrackingOptions(This, ResourceTypeFlags, Options);
    handing_out("ID3D11RefDefaultTrackingOptions::SetTrackingOptions");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11RefTrackingOptions_SetTrackingOptions(void *This, uint32_t uOptions) {
    giving("ID3D11RefTrackingOptions::SetTrackingOptions");
    VALUE("This", note_object(This));
    VALUE("uOptions", note_unsigned(uOptions));
    int32_t answer = ((const ID3D11RefTrackingOptionsVtbl *)of_the_glue(This))->SetTrackingOptions(This, uOptions);
    handing_out("ID3D11RefTrackingOptions::SetTrackingOptions");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11ShaderTrace_TraceReady(void *This, void * pTestCount) {
    giving("ID3D11ShaderTrace::TraceReady");
    VALUE("This", note_object(This));
    int32_t answer = ((const ID3D11ShaderTraceVtbl *)of_the_glue(This))->TraceReady(This, pTestCount);
    handing_out("ID3D11ShaderTrace::TraceReady");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("pTestCount", pTestCount, note_unsigned(((const uint64_t *)pTestCount)[0]));
    return answer;
}

static void STDMETHODCALLTYPE between_ID3D11ShaderTrace_ResetTrace(void *This) {
    giving("ID3D11ShaderTrace::ResetTrace");
    VALUE("This", note_object(This));
    ((const ID3D11ShaderTraceVtbl *)of_the_glue(This))->ResetTrace(This);
    handing_out("ID3D11ShaderTrace::ResetTrace");
}

static int32_t STDMETHODCALLTYPE between_ID3D11ShaderTrace_GetTraceStats(void *This, void * pTraceStats) {
    giving("ID3D11ShaderTrace::GetTraceStats");
    VALUE("This", note_object(This));
    int32_t answer = ((const ID3D11ShaderTraceVtbl *)of_the_glue(This))->GetTraceStats(This, pTraceStats);
    handing_out("ID3D11ShaderTrace::GetTraceStats");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("pTraceStats", pTraceStats, read_D3D11_TRACE_STATS(&((const D3D11_TRACE_STATS *)pTraceStats)[0]));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11ShaderTrace_PSSelectStamp(void *This, uint32_t stampIndex) {
    giving("ID3D11ShaderTrace::PSSelectStamp");
    VALUE("This", note_object(This));
    VALUE("stampIndex", note_unsigned(stampIndex));
    int32_t answer = ((const ID3D11ShaderTraceVtbl *)of_the_glue(This))->PSSelectStamp(This, stampIndex);
    handing_out("ID3D11ShaderTrace::PSSelectStamp");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11ShaderTrace_GetInitialRegisterContents(void *This, void * pRegister, void * pValue) {
    giving("ID3D11ShaderTrace::GetInitialRegisterContents");
    VALUE("This", note_object(This));
    ONE("pRegister", pRegister, read_D3D11_TRACE_REGISTER(&((const D3D11_TRACE_REGISTER *)pRegister)[0]));
    int32_t answer = ((const ID3D11ShaderTraceVtbl *)of_the_glue(This))->GetInitialRegisterContents(This, pRegister, pValue);
    handing_out("ID3D11ShaderTrace::GetInitialRegisterContents");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("pValue", pValue, read_D3D11_TRACE_VALUE(&((const D3D11_TRACE_VALUE *)pValue)[0]));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11ShaderTrace_GetStep(void *This, uint32_t stepIndex, void * pTraceStep) {
    giving("ID3D11ShaderTrace::GetStep");
    VALUE("This", note_object(This));
    VALUE("stepIndex", note_unsigned(stepIndex));
    int32_t answer = ((const ID3D11ShaderTraceVtbl *)of_the_glue(This))->GetStep(This, stepIndex, pTraceStep);
    handing_out("ID3D11ShaderTrace::GetStep");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("pTraceStep", pTraceStep, read_D3D11_TRACE_STEP(&((const D3D11_TRACE_STEP *)pTraceStep)[0]));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11ShaderTrace_GetWrittenRegister(void *This, uint32_t stepIndex, uint32_t writtenRegisterIndex, void * pRegister, void * pValue) {
    giving("ID3D11ShaderTrace::GetWrittenRegister");
    VALUE("This", note_object(This));
    VALUE("stepIndex", note_unsigned(stepIndex));
    VALUE("writtenRegisterIndex", note_unsigned(writtenRegisterIndex));
    int32_t answer = ((const ID3D11ShaderTraceVtbl *)of_the_glue(This))->GetWrittenRegister(This, stepIndex, writtenRegisterIndex, pRegister, pValue);
    handing_out("ID3D11ShaderTrace::GetWrittenRegister");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("pRegister", pRegister, read_D3D11_TRACE_REGISTER(&((const D3D11_TRACE_REGISTER *)pRegister)[0]));
    ONE("pValue", pValue, read_D3D11_TRACE_VALUE(&((const D3D11_TRACE_VALUE *)pValue)[0]));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11ShaderTrace_GetReadRegister(void *This, uint32_t stepIndex, uint32_t readRegisterIndex, void * pRegister, void * pValue) {
    giving("ID3D11ShaderTrace::GetReadRegister");
    VALUE("This", note_object(This));
    VALUE("stepIndex", note_unsigned(stepIndex));
    VALUE("readRegisterIndex", note_unsigned(readRegisterIndex));
    int32_t answer = ((const ID3D11ShaderTraceVtbl *)of_the_glue(This))->GetReadRegister(This, stepIndex, readRegisterIndex, pRegister, pValue);
    handing_out("ID3D11ShaderTrace::GetReadRegister");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("pRegister", pRegister, read_D3D11_TRACE_REGISTER(&((const D3D11_TRACE_REGISTER *)pRegister)[0]));
    ONE("pValue", pValue, read_D3D11_TRACE_VALUE(&((const D3D11_TRACE_VALUE *)pValue)[0]));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11ShaderTraceFactory_CreateShaderTrace(void *This, void * pShader, void * pTraceDesc, void * ppShaderTrace) {
    giving("ID3D11ShaderTraceFactory::CreateShaderTrace");
    VALUE("This", note_object(This));
    VALUE("pShader", note_object(pShader));
    ONE("pTraceDesc", pTraceDesc, read_D3D11_SHADER_TRACE_DESC(&((const D3D11_SHADER_TRACE_DESC *)pTraceDesc)[0]));
    int32_t answer = ((const ID3D11ShaderTraceFactoryVtbl *)of_the_glue(This))->CreateShaderTrace(This, pShader, pTraceDesc, ppShaderTrace);
    handing_out("ID3D11ShaderTraceFactory::CreateShaderTrace");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("ppShaderTrace", ppShaderTrace, note_object(((void *const *)ppShaderTrace)[0]));
    ADOPT(ppShaderTrace, 1, &IID_ID3D11ShaderTrace);
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11SwitchToRef_SetUseRef(void *This, int32_t UseRef) {
    giving("ID3D11SwitchToRef::SetUseRef");
    VALUE("This", note_object(This));
    VALUE("UseRef", note_signed(UseRef));
    int32_t answer = ((const ID3D11SwitchToRefVtbl *)of_the_glue(This))->SetUseRef(This, UseRef);
    handing_out("ID3D11SwitchToRef::SetUseRef");
    VALUE("return", note_signed(answer));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11SwitchToRef_GetUseRef(void *This) {
    giving("ID3D11SwitchToRef::GetUseRef");
    VALUE("This", note_object(This));
    int32_t answer = ((const ID3D11SwitchToRefVtbl *)of_the_glue(This))->GetUseRef(This);
    handing_out("ID3D11SwitchToRef::GetUseRef");
    VALUE("return", note_signed(answer));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11TracingDevice_SetShaderTrackingOptionsByType(void *This, uint32_t ResourceTypeFlags, uint32_t Options) {
    giving("ID3D11TracingDevice::SetShaderTrackingOptionsByType");
    VALUE("This", note_object(This));
    VALUE("ResourceTypeFlags", note_unsigned(ResourceTypeFlags));
    VALUE("Options", note_unsigned(Options));
    int32_t answer = ((const ID3D11TracingDeviceVtbl *)of_the_glue(This))->SetShaderTrackingOptionsByType(This, ResourceTypeFlags, Options);
    handing_out("ID3D11TracingDevice::SetShaderTrackingOptionsByType");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11TracingDevice_SetShaderTrackingOptions(void *This, void * pShader, uint32_t Options) {
    giving("ID3D11TracingDevice::SetShaderTrackingOptions");
    VALUE("This", note_object(This));
    VALUE("pShader", note_object(pShader));
    VALUE("Options", note_unsigned(Options));
    int32_t answer = ((const ID3D11TracingDeviceVtbl *)of_the_glue(This))->SetShaderTrackingOptions(This, pShader, Options);
    handing_out("ID3D11TracingDevice::SetShaderTrackingOptions");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11VideoDevice_CreateVideoDecoder(void *This, void * pVideoDesc, void * pConfig, void * ppDecoder) {
    giving("ID3D11VideoDevice::CreateVideoDecoder");
    VALUE("This", note_object(This));
    ONE("pVideoDesc", pVideoDesc, read_D3D11_VIDEO_DECODER_DESC(&((const D3D11_VIDEO_DECODER_DESC *)pVideoDesc)[0]));
    ONE("pConfig", pConfig, read_D3D11_VIDEO_DECODER_CONFIG(&((const D3D11_VIDEO_DECODER_CONFIG *)pConfig)[0]));
    int32_t answer = ((const ID3D11VideoDeviceVtbl *)of_the_glue(This))->CreateVideoDecoder(This, pVideoDesc, pConfig, ppDecoder);
    handing_out("ID3D11VideoDevice::CreateVideoDecoder");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("ppDecoder", ppDecoder, note_object(((void *const *)ppDecoder)[0]));
    ADOPT(ppDecoder, 1, &IID_ID3D11VideoDecoder);
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11VideoDevice_CreateVideoProcessor(void *This, void * pEnum, uint32_t RateConversionIndex, void * ppVideoProcessor) {
    giving("ID3D11VideoDevice::CreateVideoProcessor");
    VALUE("This", note_object(This));
    VALUE("pEnum", note_object(pEnum));
    VALUE("RateConversionIndex", note_unsigned(RateConversionIndex));
    int32_t answer = ((const ID3D11VideoDeviceVtbl *)of_the_glue(This))->CreateVideoProcessor(This, pEnum, RateConversionIndex, ppVideoProcessor);
    handing_out("ID3D11VideoDevice::CreateVideoProcessor");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("ppVideoProcessor", ppVideoProcessor, note_object(((void *const *)ppVideoProcessor)[0]));
    ADOPT(ppVideoProcessor, 1, &IID_ID3D11VideoProcessor);
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11VideoDevice_CreateAuthenticatedChannel(void *This, int32_t ChannelType, void * ppAuthenticatedChannel) {
    giving("ID3D11VideoDevice::CreateAuthenticatedChannel");
    VALUE("This", note_object(This));
    VALUE("ChannelType", note_signed(ChannelType));
    int32_t answer = ((const ID3D11VideoDeviceVtbl *)of_the_glue(This))->CreateAuthenticatedChannel(This, ChannelType, ppAuthenticatedChannel);
    handing_out("ID3D11VideoDevice::CreateAuthenticatedChannel");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("ppAuthenticatedChannel", ppAuthenticatedChannel, note_object(((void *const *)ppAuthenticatedChannel)[0]));
    ADOPT(ppAuthenticatedChannel, 1, &IID_ID3D11AuthenticatedChannel);
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11VideoDevice_CreateCryptoSession(void *This, void * pCryptoType, void * pDecoderProfile, void * pKeyExchangeType, void * ppCryptoSession) {
    giving("ID3D11VideoDevice::CreateCryptoSession");
    VALUE("This", note_object(This));
    ONE("pCryptoType", pCryptoType, note_id(&((const GUID *)pCryptoType)[0]));
    ONE("pDecoderProfile", pDecoderProfile, note_id(&((const GUID *)pDecoderProfile)[0]));
    ONE("pKeyExchangeType", pKeyExchangeType, note_id(&((const GUID *)pKeyExchangeType)[0]));
    int32_t answer = ((const ID3D11VideoDeviceVtbl *)of_the_glue(This))->CreateCryptoSession(This, pCryptoType, pDecoderProfile, pKeyExchangeType, ppCryptoSession);
    handing_out("ID3D11VideoDevice::CreateCryptoSession");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("ppCryptoSession", ppCryptoSession, note_object(((void *const *)ppCryptoSession)[0]));
    ADOPT(ppCryptoSession, 1, pCryptoType);
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11VideoDevice_CreateVideoDecoderOutputView(void *This, void * pResource, void * pDesc, void * ppVDOVView) {
    giving("ID3D11VideoDevice::CreateVideoDecoderOutputView");
    VALUE("This", note_object(This));
    VALUE("pResource", note_object(pResource));
    ONE("pDesc", pDesc, read_D3D11_VIDEO_DECODER_OUTPUT_VIEW_DESC(&((const D3D11_VIDEO_DECODER_OUTPUT_VIEW_DESC *)pDesc)[0]));
    int32_t answer = ((const ID3D11VideoDeviceVtbl *)of_the_glue(This))->CreateVideoDecoderOutputView(This, pResource, pDesc, ppVDOVView);
    handing_out("ID3D11VideoDevice::CreateVideoDecoderOutputView");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("ppVDOVView", ppVDOVView, note_object(((void *const *)ppVDOVView)[0]));
    ADOPT(ppVDOVView, 1, &IID_ID3D11VideoDecoderOutputView);
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11VideoDevice_CreateVideoProcessorInputView(void *This, void * pResource, void * pEnum, void * pDesc, void * ppVPIView) {
    giving("ID3D11VideoDevice::CreateVideoProcessorInputView");
    VALUE("This", note_object(This));
    VALUE("pResource", note_object(pResource));
    VALUE("pEnum", note_object(pEnum));
    ONE("pDesc", pDesc, read_D3D11_VIDEO_PROCESSOR_INPUT_VIEW_DESC(&((const D3D11_VIDEO_PROCESSOR_INPUT_VIEW_DESC *)pDesc)[0]));
    int32_t answer = ((const ID3D11VideoDeviceVtbl *)of_the_glue(This))->CreateVideoProcessorInputView(This, pResource, pEnum, pDesc, ppVPIView);
    handing_out("ID3D11VideoDevice::CreateVideoProcessorInputView");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("ppVPIView", ppVPIView, note_object(((void *const *)ppVPIView)[0]));
    ADOPT(ppVPIView, 1, &IID_ID3D11VideoProcessorInputView);
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11VideoDevice_CreateVideoProcessorOutputView(void *This, void * pResource, void * pEnum, void * pDesc, void * ppVPOView) {
    giving("ID3D11VideoDevice::CreateVideoProcessorOutputView");
    VALUE("This", note_object(This));
    VALUE("pResource", note_object(pResource));
    VALUE("pEnum", note_object(pEnum));
    ONE("pDesc", pDesc, read_D3D11_VIDEO_PROCESSOR_OUTPUT_VIEW_DESC(&((const D3D11_VIDEO_PROCESSOR_OUTPUT_VIEW_DESC *)pDesc)[0]));
    int32_t answer = ((const ID3D11VideoDeviceVtbl *)of_the_glue(This))->CreateVideoProcessorOutputView(This, pResource, pEnum, pDesc, ppVPOView);
    handing_out("ID3D11VideoDevice::CreateVideoProcessorOutputView");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("ppVPOView", ppVPOView, note_object(((void *const *)ppVPOView)[0]));
    ADOPT(ppVPOView, 1, &IID_ID3D11VideoProcessorOutputView);
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11VideoDevice_CreateVideoProcessorEnumerator(void *This, void * pDesc, void * ppEnum) {
    giving("ID3D11VideoDevice::CreateVideoProcessorEnumerator");
    VALUE("This", note_object(This));
    ONE("pDesc", pDesc, read_D3D11_VIDEO_PROCESSOR_CONTENT_DESC(&((const D3D11_VIDEO_PROCESSOR_CONTENT_DESC *)pDesc)[0]));
    int32_t answer = ((const ID3D11VideoDeviceVtbl *)of_the_glue(This))->CreateVideoProcessorEnumerator(This, pDesc, ppEnum);
    handing_out("ID3D11VideoDevice::CreateVideoProcessorEnumerator");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("ppEnum", ppEnum, note_object(((void *const *)ppEnum)[0]));
    ADOPT(ppEnum, 1, &IID_ID3D11VideoProcessorEnumerator);
    return answer;
}

static uint32_t STDMETHODCALLTYPE between_ID3D11VideoDevice_GetVideoDecoderProfileCount(void *This) {
    giving("ID3D11VideoDevice::GetVideoDecoderProfileCount");
    VALUE("This", note_object(This));
    uint32_t answer = ((const ID3D11VideoDeviceVtbl *)of_the_glue(This))->GetVideoDecoderProfileCount(This);
    handing_out("ID3D11VideoDevice::GetVideoDecoderProfileCount");
    VALUE("return", note_unsigned(answer));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11VideoDevice_GetVideoDecoderProfile(void *This, uint32_t Index, void * pDecoderProfile) {
    giving("ID3D11VideoDevice::GetVideoDecoderProfile");
    VALUE("This", note_object(This));
    VALUE("Index", note_unsigned(Index));
    int32_t answer = ((const ID3D11VideoDeviceVtbl *)of_the_glue(This))->GetVideoDecoderProfile(This, Index, pDecoderProfile);
    handing_out("ID3D11VideoDevice::GetVideoDecoderProfile");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("pDecoderProfile", pDecoderProfile, note_id(&((const GUID *)pDecoderProfile)[0]));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11VideoDevice_CheckVideoDecoderFormat(void *This, void * pDecoderProfile, int32_t Format, void * pSupported) {
    giving("ID3D11VideoDevice::CheckVideoDecoderFormat");
    VALUE("This", note_object(This));
    ONE("pDecoderProfile", pDecoderProfile, note_id(&((const GUID *)pDecoderProfile)[0]));
    VALUE("Format", note_signed(Format));
    int32_t answer = ((const ID3D11VideoDeviceVtbl *)of_the_glue(This))->CheckVideoDecoderFormat(This, pDecoderProfile, Format, pSupported);
    handing_out("ID3D11VideoDevice::CheckVideoDecoderFormat");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("pSupported", pSupported, note_signed(((const int32_t *)pSupported)[0]));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11VideoDevice_GetVideoDecoderConfigCount(void *This, void * pDesc, void * pCount) {
    giving("ID3D11VideoDevice::GetVideoDecoderConfigCount");
    VALUE("This", note_object(This));
    ONE("pDesc", pDesc, read_D3D11_VIDEO_DECODER_DESC(&((const D3D11_VIDEO_DECODER_DESC *)pDesc)[0]));
    int32_t answer = ((const ID3D11VideoDeviceVtbl *)of_the_glue(This))->GetVideoDecoderConfigCount(This, pDesc, pCount);
    handing_out("ID3D11VideoDevice::GetVideoDecoderConfigCount");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("pCount", pCount, note_unsigned(((const uint32_t *)pCount)[0]));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11VideoDevice_GetVideoDecoderConfig(void *This, void * pDesc, uint32_t Index, void * pConfig) {
    giving("ID3D11VideoDevice::GetVideoDecoderConfig");
    VALUE("This", note_object(This));
    ONE("pDesc", pDesc, read_D3D11_VIDEO_DECODER_DESC(&((const D3D11_VIDEO_DECODER_DESC *)pDesc)[0]));
    VALUE("Index", note_unsigned(Index));
    int32_t answer = ((const ID3D11VideoDeviceVtbl *)of_the_glue(This))->GetVideoDecoderConfig(This, pDesc, Index, pConfig);
    handing_out("ID3D11VideoDevice::GetVideoDecoderConfig");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("pConfig", pConfig, read_D3D11_VIDEO_DECODER_CONFIG(&((const D3D11_VIDEO_DECODER_CONFIG *)pConfig)[0]));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11VideoDevice_GetContentProtectionCaps(void *This, void * pCryptoType, void * pDecoderProfile, void * pCaps) {
    giving("ID3D11VideoDevice::GetContentProtectionCaps");
    VALUE("This", note_object(This));
    ONE("pCryptoType", pCryptoType, note_id(&((const GUID *)pCryptoType)[0]));
    ONE("pDecoderProfile", pDecoderProfile, note_id(&((const GUID *)pDecoderProfile)[0]));
    int32_t answer = ((const ID3D11VideoDeviceVtbl *)of_the_glue(This))->GetContentProtectionCaps(This, pCryptoType, pDecoderProfile, pCaps);
    handing_out("ID3D11VideoDevice::GetContentProtectionCaps");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("pCaps", pCaps, read_D3D11_VIDEO_CONTENT_PROTECTION_CAPS(&((const D3D11_VIDEO_CONTENT_PROTECTION_CAPS *)pCaps)[0]));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11VideoDevice_CheckCryptoKeyExchange(void *This, void * pCryptoType, void * pDecoderProfile, uint32_t Index, void * pKeyExchangeType) {
    giving("ID3D11VideoDevice::CheckCryptoKeyExchange");
    VALUE("This", note_object(This));
    ONE("pCryptoType", pCryptoType, note_id(&((const GUID *)pCryptoType)[0]));
    ONE("pDecoderProfile", pDecoderProfile, note_id(&((const GUID *)pDecoderProfile)[0]));
    VALUE("Index", note_unsigned(Index));
    int32_t answer = ((const ID3D11VideoDeviceVtbl *)of_the_glue(This))->CheckCryptoKeyExchange(This, pCryptoType, pDecoderProfile, Index, pKeyExchangeType);
    handing_out("ID3D11VideoDevice::CheckCryptoKeyExchange");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("pKeyExchangeType", pKeyExchangeType, note_id(&((const GUID *)pKeyExchangeType)[0]));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11VideoDevice_SetPrivateData(void *This, void * guid, uint32_t DataSize, void * pData) {
    giving("ID3D11VideoDevice::SetPrivateData");
    VALUE("This", note_object(This));
    ONE("guid", guid, note_id(&((const GUID *)guid)[0]));
    VALUE("DataSize", note_unsigned(DataSize));
    EACH("pData", pData, DataSize, note_unsigned(((const uint8_t *)pData)[at]));
    int32_t answer = ((const ID3D11VideoDeviceVtbl *)of_the_glue(This))->SetPrivateData(This, guid, DataSize, pData);
    handing_out("ID3D11VideoDevice::SetPrivateData");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11VideoDevice_SetPrivateDataInterface(void *This, void * guid, void * pData) {
    giving("ID3D11VideoDevice::SetPrivateDataInterface");
    VALUE("This", note_object(This));
    ONE("guid", guid, note_id(&((const GUID *)guid)[0]));
    VALUE("pData", note_object(pData));
    int32_t answer = ((const ID3D11VideoDeviceVtbl *)of_the_glue(This))->SetPrivateDataInterface(This, guid, pData);
    handing_out("ID3D11VideoDevice::SetPrivateDataInterface");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3DUserDefinedAnnotation_BeginEvent(void *This, void * Name) {
    giving("ID3DUserDefinedAnnotation::BeginEvent");
    VALUE("This", note_object(This));
    VALUE("Name", note_units(Name));
    int32_t answer = ((const ID3DUserDefinedAnnotationVtbl *)of_the_glue(This))->BeginEvent(This, Name);
    handing_out("ID3DUserDefinedAnnotation::BeginEvent");
    VALUE("return", note_signed(answer));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3DUserDefinedAnnotation_EndEvent(void *This) {
    giving("ID3DUserDefinedAnnotation::EndEvent");
    VALUE("This", note_object(This));
    int32_t answer = ((const ID3DUserDefinedAnnotationVtbl *)of_the_glue(This))->EndEvent(This);
    handing_out("ID3DUserDefinedAnnotation::EndEvent");
    VALUE("return", note_signed(answer));
    return answer;
}

static void STDMETHODCALLTYPE between_ID3DUserDefinedAnnotation_SetMarker(void *This, void * Name) {
    giving("ID3DUserDefinedAnnotation::SetMarker");
    VALUE("This", note_object(This));
    VALUE("Name", note_units(Name));
    ((const ID3DUserDefinedAnnotationVtbl *)of_the_glue(This))->SetMarker(This, Name);
    handing_out("ID3DUserDefinedAnnotation::SetMarker");
}

static int32_t STDMETHODCALLTYPE between_ID3DUserDefinedAnnotation_GetStatus(void *This) {
    giving("ID3DUserDefinedAnnotation::GetStatus");
    VALUE("This", note_object(This));
    int32_t answer = ((const ID3DUserDefinedAnnotationVtbl *)of_the_glue(This))->GetStatus(This);
    handing_out("ID3DUserDefinedAnnotation::GetStatus");
    VALUE("return", note_signed(answer));
    return answer;
}

static uint32_t STDMETHODCALLTYPE between_ID3D11Asynchronous_GetDataSize(void *This) {
    giving("ID3D11Asynchronous::GetDataSize");
    VALUE("This", note_object(This));
    uint32_t answer = ((const ID3D11AsynchronousVtbl *)of_the_glue(This))->GetDataSize(This);
    handing_out("ID3D11Asynchronous::GetDataSize");
    VALUE("return", note_unsigned(answer));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11AuthenticatedChannel_GetCertificateSize(void *This, void * pCertificateSize) {
    giving("ID3D11AuthenticatedChannel::GetCertificateSize");
    VALUE("This", note_object(This));
    int32_t answer = ((const ID3D11AuthenticatedChannelVtbl *)of_the_glue(This))->GetCertificateSize(This, pCertificateSize);
    handing_out("ID3D11AuthenticatedChannel::GetCertificateSize");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("pCertificateSize", pCertificateSize, note_unsigned(((const uint32_t *)pCertificateSize)[0]));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11AuthenticatedChannel_GetCertificate(void *This, uint32_t CertificateSize, void * pCertificate) {
    giving("ID3D11AuthenticatedChannel::GetCertificate");
    VALUE("This", note_object(This));
    VALUE("CertificateSize", note_unsigned(CertificateSize));
    ROOM("pCertificate", pCertificate, CertificateSize);
    int32_t answer = ((const ID3D11AuthenticatedChannelVtbl *)of_the_glue(This))->GetCertificate(This, CertificateSize, pCertificate);
    handing_out("ID3D11AuthenticatedChannel::GetCertificate");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    EACH("pCertificate", pCertificate, CertificateSize, note_unsigned(((const uint8_t *)pCertificate)[at]));
    return answer;
}

static void STDMETHODCALLTYPE between_ID3D11AuthenticatedChannel_GetChannelHandle(void *This, void * pChannelHandle) {
    giving("ID3D11AuthenticatedChannel::GetChannelHandle");
    VALUE("This", note_object(This));
    ((const ID3D11AuthenticatedChannelVtbl *)of_the_glue(This))->GetChannelHandle(This, pChannelHandle);
    handing_out("ID3D11AuthenticatedChannel::GetChannelHandle");
    ONE("pChannelHandle", pChannelHandle, note_unsigned((uintptr_t)((void *const *)pChannelHandle)[0]));
}

static void STDMETHODCALLTYPE between_ID3D11BlendState_GetDesc(void *This, void * pDesc) {
    giving("ID3D11BlendState::GetDesc");
    VALUE("This", note_object(This));
    ((const ID3D11BlendStateVtbl *)of_the_glue(This))->GetDesc(This, pDesc);
    handing_out("ID3D11BlendState::GetDesc");
    ONE("pDesc", pDesc, read_D3D11_BLEND_DESC(&((const D3D11_BLEND_DESC *)pDesc)[0]));
}

static void STDMETHODCALLTYPE between_ID3D11ClassInstance_GetClassLinkage(void *This, void * ppLinkage) {
    giving("ID3D11ClassInstance::GetClassLinkage");
    VALUE("This", note_object(This));
    ((const ID3D11ClassInstanceVtbl *)of_the_glue(This))->GetClassLinkage(This, ppLinkage);
    handing_out("ID3D11ClassInstance::GetClassLinkage");
    ONE("ppLinkage", ppLinkage, note_object(((void *const *)ppLinkage)[0]));
    ADOPT(ppLinkage, 1, &IID_ID3D11ClassLinkage);
}

static void STDMETHODCALLTYPE between_ID3D11ClassInstance_GetDesc(void *This, void * pDesc) {
    giving("ID3D11ClassInstance::GetDesc");
    VALUE("This", note_object(This));
    ((const ID3D11ClassInstanceVtbl *)of_the_glue(This))->GetDesc(This, pDesc);
    handing_out("ID3D11ClassInstance::GetDesc");
    ONE("pDesc", pDesc, read_D3D11_CLASS_INSTANCE_DESC(&((const D3D11_CLASS_INSTANCE_DESC *)pDesc)[0]));
}

static void STDMETHODCALLTYPE between_ID3D11ClassInstance_GetInstanceName(void *This, void * pInstanceName, void * pBufferLength) {
    giving("ID3D11ClassInstance::GetInstanceName");
    VALUE("This", note_object(This));
    VALUE("pInstanceName", note_text(pInstanceName));
    ONE("pBufferLength", pBufferLength, note_unsigned(((const uintptr_t *)pBufferLength)[0]));
    ((const ID3D11ClassInstanceVtbl *)of_the_glue(This))->GetInstanceName(This, pInstanceName, pBufferLength);
    handing_out("ID3D11ClassInstance::GetInstanceName");
    ONE("pBufferLength", pBufferLength, note_unsigned(((const uintptr_t *)pBufferLength)[0]));
}

static void STDMETHODCALLTYPE between_ID3D11ClassInstance_GetTypeName(void *This, void * pTypeName, void * pBufferLength) {
    giving("ID3D11ClassInstance::GetTypeName");
    VALUE("This", note_object(This));
    VALUE("pTypeName", note_text(pTypeName));
    ONE("pBufferLength", pBufferLength, note_unsigned(((const uintptr_t *)pBufferLength)[0]));
    ((const ID3D11ClassInstanceVtbl *)of_the_glue(This))->GetTypeName(This, pTypeName, pBufferLength);
    handing_out("ID3D11ClassInstance::GetTypeName");
    ONE("pBufferLength", pBufferLength, note_unsigned(((const uintptr_t *)pBufferLength)[0]));
}

static int32_t STDMETHODCALLTYPE between_ID3D11ClassLinkage_GetClassInstance(void *This, void * pClassInstanceName, uint32_t InstanceIndex, void * ppInstance) {
    giving("ID3D11ClassLinkage::GetClassInstance");
    VALUE("This", note_object(This));
    VALUE("pClassInstanceName", note_text(pClassInstanceName));
    VALUE("InstanceIndex", note_unsigned(InstanceIndex));
    int32_t answer = ((const ID3D11ClassLinkageVtbl *)of_the_glue(This))->GetClassInstance(This, pClassInstanceName, InstanceIndex, ppInstance);
    handing_out("ID3D11ClassLinkage::GetClassInstance");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("ppInstance", ppInstance, note_object(((void *const *)ppInstance)[0]));
    ADOPT(ppInstance, 1, &IID_ID3D11ClassInstance);
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11ClassLinkage_CreateClassInstance(void *This, void * pClassTypeName, uint32_t ConstantBufferOffset, uint32_t ConstantVectorOffset, uint32_t TextureOffset, uint32_t SamplerOffset, void * ppInstance) {
    giving("ID3D11ClassLinkage::CreateClassInstance");
    VALUE("This", note_object(This));
    VALUE("pClassTypeName", note_text(pClassTypeName));
    VALUE("ConstantBufferOffset", note_unsigned(ConstantBufferOffset));
    VALUE("ConstantVectorOffset", note_unsigned(ConstantVectorOffset));
    VALUE("TextureOffset", note_unsigned(TextureOffset));
    VALUE("SamplerOffset", note_unsigned(SamplerOffset));
    int32_t answer = ((const ID3D11ClassLinkageVtbl *)of_the_glue(This))->CreateClassInstance(This, pClassTypeName, ConstantBufferOffset, ConstantVectorOffset, TextureOffset, SamplerOffset, ppInstance);
    handing_out("ID3D11ClassLinkage::CreateClassInstance");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("ppInstance", ppInstance, note_object(((void *const *)ppInstance)[0]));
    ADOPT(ppInstance, 1, &IID_ID3D11ClassInstance);
    return answer;
}

static uint32_t STDMETHODCALLTYPE between_ID3D11CommandList_GetContextFlags(void *This) {
    giving("ID3D11CommandList::GetContextFlags");
    VALUE("This", note_object(This));
    uint32_t answer = ((const ID3D11CommandListVtbl *)of_the_glue(This))->GetContextFlags(This);
    handing_out("ID3D11CommandList::GetContextFlags");
    VALUE("return", note_unsigned(answer));
    return answer;
}

static void STDMETHODCALLTYPE between_ID3D11CryptoSession_GetCryptoType(void *This, void * pCryptoType) {
    giving("ID3D11CryptoSession::GetCryptoType");
    VALUE("This", note_object(This));
    ((const ID3D11CryptoSessionVtbl *)of_the_glue(This))->GetCryptoType(This, pCryptoType);
    handing_out("ID3D11CryptoSession::GetCryptoType");
    ONE("pCryptoType", pCryptoType, note_id(&((const GUID *)pCryptoType)[0]));
}

static void STDMETHODCALLTYPE between_ID3D11CryptoSession_GetDecoderProfile(void *This, void * pDecoderProfile) {
    giving("ID3D11CryptoSession::GetDecoderProfile");
    VALUE("This", note_object(This));
    ((const ID3D11CryptoSessionVtbl *)of_the_glue(This))->GetDecoderProfile(This, pDecoderProfile);
    handing_out("ID3D11CryptoSession::GetDecoderProfile");
    ONE("pDecoderProfile", pDecoderProfile, note_id(&((const GUID *)pDecoderProfile)[0]));
}

static int32_t STDMETHODCALLTYPE between_ID3D11CryptoSession_GetCertificateSize(void *This, void * pCertificateSize) {
    giving("ID3D11CryptoSession::GetCertificateSize");
    VALUE("This", note_object(This));
    int32_t answer = ((const ID3D11CryptoSessionVtbl *)of_the_glue(This))->GetCertificateSize(This, pCertificateSize);
    handing_out("ID3D11CryptoSession::GetCertificateSize");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("pCertificateSize", pCertificateSize, note_unsigned(((const uint32_t *)pCertificateSize)[0]));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11CryptoSession_GetCertificate(void *This, uint32_t CertificateSize, void * pCertificate) {
    giving("ID3D11CryptoSession::GetCertificate");
    VALUE("This", note_object(This));
    VALUE("CertificateSize", note_unsigned(CertificateSize));
    ROOM("pCertificate", pCertificate, CertificateSize);
    int32_t answer = ((const ID3D11CryptoSessionVtbl *)of_the_glue(This))->GetCertificate(This, CertificateSize, pCertificate);
    handing_out("ID3D11CryptoSession::GetCertificate");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    EACH("pCertificate", pCertificate, CertificateSize, note_unsigned(((const uint8_t *)pCertificate)[at]));
    return answer;
}

static void STDMETHODCALLTYPE between_ID3D11CryptoSession_GetCryptoSessionHandle(void *This, void * pCryptoSessionHandle) {
    giving("ID3D11CryptoSession::GetCryptoSessionHandle");
    VALUE("This", note_object(This));
    ((const ID3D11CryptoSessionVtbl *)of_the_glue(This))->GetCryptoSessionHandle(This, pCryptoSessionHandle);
    handing_out("ID3D11CryptoSession::GetCryptoSessionHandle");
    ONE("pCryptoSessionHandle", pCryptoSessionHandle, note_unsigned((uintptr_t)((void *const *)pCryptoSessionHandle)[0]));
}

static void STDMETHODCALLTYPE between_ID3D11DepthStencilState_GetDesc(void *This, void * pDesc) {
    giving("ID3D11DepthStencilState::GetDesc");
    VALUE("This", note_object(This));
    ((const ID3D11DepthStencilStateVtbl *)of_the_glue(This))->GetDesc(This, pDesc);
    handing_out("ID3D11DepthStencilState::GetDesc");
    ONE("pDesc", pDesc, read_D3D11_DEPTH_STENCIL_DESC(&((const D3D11_DEPTH_STENCIL_DESC *)pDesc)[0]));
}

static void STDMETHODCALLTYPE between_ID3D11Device1_GetImmediateContext1(void *This, void * ppImmediateContext) {
    giving("ID3D11Device1::GetImmediateContext1");
    VALUE("This", note_object(This));
    ((const ID3D11Device1Vtbl *)of_the_glue(This))->GetImmediateContext1(This, ppImmediateContext);
    handing_out("ID3D11Device1::GetImmediateContext1");
    ONE("ppImmediateContext", ppImmediateContext, note_object(((void *const *)ppImmediateContext)[0]));
    ADOPT(ppImmediateContext, 1, &IID_ID3D11DeviceContext1);
}

static int32_t STDMETHODCALLTYPE between_ID3D11Device1_CreateDeferredContext1(void *This, uint32_t ContextFlags, void * ppDeferredContext) {
    giving("ID3D11Device1::CreateDeferredContext1");
    VALUE("This", note_object(This));
    VALUE("ContextFlags", note_unsigned(ContextFlags));
    int32_t answer = ((const ID3D11Device1Vtbl *)of_the_glue(This))->CreateDeferredContext1(This, ContextFlags, ppDeferredContext);
    handing_out("ID3D11Device1::CreateDeferredContext1");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("ppDeferredContext", ppDeferredContext, note_object(((void *const *)ppDeferredContext)[0]));
    ADOPT(ppDeferredContext, 1, &IID_ID3D11DeviceContext1);
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11Device1_CreateBlendState1(void *This, void * pBlendStateDesc, void * ppBlendState) {
    giving("ID3D11Device1::CreateBlendState1");
    VALUE("This", note_object(This));
    ONE("pBlendStateDesc", pBlendStateDesc, read_D3D11_BLEND_DESC1(&((const D3D11_BLEND_DESC1 *)pBlendStateDesc)[0]));
    int32_t answer = ((const ID3D11Device1Vtbl *)of_the_glue(This))->CreateBlendState1(This, pBlendStateDesc, ppBlendState);
    handing_out("ID3D11Device1::CreateBlendState1");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("ppBlendState", ppBlendState, note_object(((void *const *)ppBlendState)[0]));
    ADOPT(ppBlendState, 1, &IID_ID3D11BlendState1);
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11Device1_CreateRasterizerState1(void *This, void * pRasterizerDesc, void * ppRasterizerState) {
    giving("ID3D11Device1::CreateRasterizerState1");
    VALUE("This", note_object(This));
    ONE("pRasterizerDesc", pRasterizerDesc, read_D3D11_RASTERIZER_DESC1(&((const D3D11_RASTERIZER_DESC1 *)pRasterizerDesc)[0]));
    int32_t answer = ((const ID3D11Device1Vtbl *)of_the_glue(This))->CreateRasterizerState1(This, pRasterizerDesc, ppRasterizerState);
    handing_out("ID3D11Device1::CreateRasterizerState1");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("ppRasterizerState", ppRasterizerState, note_object(((void *const *)ppRasterizerState)[0]));
    ADOPT(ppRasterizerState, 1, &IID_ID3D11RasterizerState1);
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11Device1_CreateDeviceContextState(void *This, uint32_t Flags, void * pFeatureLevels, uint32_t FeatureLevels, uint32_t SDKVersion, void * EmulatedInterface, void * pChosenFeatureLevel, void * ppContextState) {
    giving("ID3D11Device1::CreateDeviceContextState");
    VALUE("This", note_object(This));
    VALUE("Flags", note_unsigned(Flags));
    EACH("pFeatureLevels", pFeatureLevels, FeatureLevels, note_signed(((const int32_t *)pFeatureLevels)[at]));
    VALUE("FeatureLevels", note_unsigned(FeatureLevels));
    VALUE("SDKVersion", note_unsigned(SDKVersion));
    ONE("EmulatedInterface", EmulatedInterface, note_id(&((const GUID *)EmulatedInterface)[0]));
    int32_t answer = ((const ID3D11Device1Vtbl *)of_the_glue(This))->CreateDeviceContextState(This, Flags, pFeatureLevels, FeatureLevels, SDKVersion, EmulatedInterface, pChosenFeatureLevel, ppContextState);
    handing_out("ID3D11Device1::CreateDeviceContextState");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("pChosenFeatureLevel", pChosenFeatureLevel, note_signed(((const int32_t *)pChosenFeatureLevel)[0]));
    ONE("ppContextState", ppContextState, note_object(((void *const *)ppContextState)[0]));
    ADOPT(ppContextState, 1, &IID_ID3DDeviceContextState);
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11Device1_OpenSharedResource1(void *This, void * hResource, void * returnedInterface, void * ppResource) {
    giving("ID3D11Device1::OpenSharedResource1");
    VALUE("This", note_object(This));
    VALUE("hResource", note_unsigned((uintptr_t)hResource));
    ONE("returnedInterface", returnedInterface, note_id(&((const GUID *)returnedInterface)[0]));
    int32_t answer = ((const ID3D11Device1Vtbl *)of_the_glue(This))->OpenSharedResource1(This, hResource, returnedInterface, ppResource);
    handing_out("ID3D11Device1::OpenSharedResource1");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("ppResource", ppResource, note_object(((void *const *)ppResource)[0]));
    ADOPT(ppResource, 1, returnedInterface);
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11Device1_OpenSharedResourceByName(void *This, void * lpName, uint32_t dwDesiredAccess, void * returnedInterface, void * ppResource) {
    giving("ID3D11Device1::OpenSharedResourceByName");
    VALUE("This", note_object(This));
    VALUE("lpName", note_units(lpName));
    VALUE("dwDesiredAccess", note_unsigned(dwDesiredAccess));
    ONE("returnedInterface", returnedInterface, note_id(&((const GUID *)returnedInterface)[0]));
    int32_t answer = ((const ID3D11Device1Vtbl *)of_the_glue(This))->OpenSharedResourceByName(This, lpName, dwDesiredAccess, returnedInterface, ppResource);
    handing_out("ID3D11Device1::OpenSharedResourceByName");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("ppResource", ppResource, note_object(((void *const *)ppResource)[0]));
    ADOPT(ppResource, 1, returnedInterface);
    return answer;
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext_VSSetConstantBuffers(void *This, uint32_t StartSlot, uint32_t NumBuffers, void * ppConstantBuffers) {
    giving("ID3D11DeviceContext::VSSetConstantBuffers");
    VALUE("This", note_object(This));
    VALUE("StartSlot", note_unsigned(StartSlot));
    VALUE("NumBuffers", note_unsigned(NumBuffers));
    EACH("ppConstantBuffers", ppConstantBuffers, NumBuffers, note_object(((void *const *)ppConstantBuffers)[at]));
    ((const ID3D11DeviceContextVtbl *)of_the_glue(This))->VSSetConstantBuffers(This, StartSlot, NumBuffers, ppConstantBuffers);
    handing_out("ID3D11DeviceContext::VSSetConstantBuffers");
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext_PSSetShaderResources(void *This, uint32_t StartSlot, uint32_t NumViews, void * ppShaderResourceViews) {
    giving("ID3D11DeviceContext::PSSetShaderResources");
    VALUE("This", note_object(This));
    VALUE("StartSlot", note_unsigned(StartSlot));
    VALUE("NumViews", note_unsigned(NumViews));
    EACH("ppShaderResourceViews", ppShaderResourceViews, NumViews, note_object(((void *const *)ppShaderResourceViews)[at]));
    ((const ID3D11DeviceContextVtbl *)of_the_glue(This))->PSSetShaderResources(This, StartSlot, NumViews, ppShaderResourceViews);
    handing_out("ID3D11DeviceContext::PSSetShaderResources");
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext_PSSetShader(void *This, void * pPixelShader, void * ppClassInstances, uint32_t NumClassInstances) {
    giving("ID3D11DeviceContext::PSSetShader");
    VALUE("This", note_object(This));
    VALUE("pPixelShader", note_object(pPixelShader));
    EACH("ppClassInstances", ppClassInstances, NumClassInstances, note_object(((void *const *)ppClassInstances)[at]));
    VALUE("NumClassInstances", note_unsigned(NumClassInstances));
    ((const ID3D11DeviceContextVtbl *)of_the_glue(This))->PSSetShader(This, pPixelShader, ppClassInstances, NumClassInstances);
    handing_out("ID3D11DeviceContext::PSSetShader");
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext_PSSetSamplers(void *This, uint32_t StartSlot, uint32_t NumSamplers, void * ppSamplers) {
    giving("ID3D11DeviceContext::PSSetSamplers");
    VALUE("This", note_object(This));
    VALUE("StartSlot", note_unsigned(StartSlot));
    VALUE("NumSamplers", note_unsigned(NumSamplers));
    EACH("ppSamplers", ppSamplers, NumSamplers, note_object(((void *const *)ppSamplers)[at]));
    ((const ID3D11DeviceContextVtbl *)of_the_glue(This))->PSSetSamplers(This, StartSlot, NumSamplers, ppSamplers);
    handing_out("ID3D11DeviceContext::PSSetSamplers");
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext_VSSetShader(void *This, void * pVertexShader, void * ppClassInstances, uint32_t NumClassInstances) {
    giving("ID3D11DeviceContext::VSSetShader");
    VALUE("This", note_object(This));
    VALUE("pVertexShader", note_object(pVertexShader));
    EACH("ppClassInstances", ppClassInstances, NumClassInstances, note_object(((void *const *)ppClassInstances)[at]));
    VALUE("NumClassInstances", note_unsigned(NumClassInstances));
    ((const ID3D11DeviceContextVtbl *)of_the_glue(This))->VSSetShader(This, pVertexShader, ppClassInstances, NumClassInstances);
    handing_out("ID3D11DeviceContext::VSSetShader");
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext_DrawIndexed(void *This, uint32_t IndexCount, uint32_t StartIndexLocation, int32_t BaseVertexLocation) {
    giving("ID3D11DeviceContext::DrawIndexed");
    VALUE("This", note_object(This));
    VALUE("IndexCount", note_unsigned(IndexCount));
    VALUE("StartIndexLocation", note_unsigned(StartIndexLocation));
    VALUE("BaseVertexLocation", note_signed(BaseVertexLocation));
    ((const ID3D11DeviceContextVtbl *)of_the_glue(This))->DrawIndexed(This, IndexCount, StartIndexLocation, BaseVertexLocation);
    handing_out("ID3D11DeviceContext::DrawIndexed");
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext_Draw(void *This, uint32_t VertexCount, uint32_t StartVertexLocation) {
    giving("ID3D11DeviceContext::Draw");
    VALUE("This", note_object(This));
    VALUE("VertexCount", note_unsigned(VertexCount));
    VALUE("StartVertexLocation", note_unsigned(StartVertexLocation));
    ((const ID3D11DeviceContextVtbl *)of_the_glue(This))->Draw(This, VertexCount, StartVertexLocation);
    handing_out("ID3D11DeviceContext::Draw");
}

static int32_t STDMETHODCALLTYPE between_ID3D11DeviceContext_Map(void *This, void * pResource, uint32_t Subresource, int32_t MapType, uint32_t MapFlags, void * pMappedResource) {
    giving("ID3D11DeviceContext::Map");
    VALUE("This", note_object(This));
    VALUE("pResource", note_object(pResource));
    VALUE("Subresource", note_unsigned(Subresource));
    VALUE("MapType", note_signed(MapType));
    VALUE("MapFlags", note_unsigned(MapFlags));
    int32_t answer = ((const ID3D11DeviceContextVtbl *)of_the_glue(This))->Map(This, pResource, Subresource, MapType, MapFlags, pMappedResource);
    handing_out("ID3D11DeviceContext::Map");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("pMappedResource", pMappedResource, read_D3D11_MAPPED_SUBRESOURCE(&((const D3D11_MAPPED_SUBRESOURCE *)pMappedResource)[0]));
    return answer;
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext_Unmap(void *This, void * pResource, uint32_t Subresource) {
    giving("ID3D11DeviceContext::Unmap");
    VALUE("This", note_object(This));
    VALUE("pResource", note_object(pResource));
    VALUE("Subresource", note_unsigned(Subresource));
    ((const ID3D11DeviceContextVtbl *)of_the_glue(This))->Unmap(This, pResource, Subresource);
    handing_out("ID3D11DeviceContext::Unmap");
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext_PSSetConstantBuffers(void *This, uint32_t StartSlot, uint32_t NumBuffers, void * ppConstantBuffers) {
    giving("ID3D11DeviceContext::PSSetConstantBuffers");
    VALUE("This", note_object(This));
    VALUE("StartSlot", note_unsigned(StartSlot));
    VALUE("NumBuffers", note_unsigned(NumBuffers));
    EACH("ppConstantBuffers", ppConstantBuffers, NumBuffers, note_object(((void *const *)ppConstantBuffers)[at]));
    ((const ID3D11DeviceContextVtbl *)of_the_glue(This))->PSSetConstantBuffers(This, StartSlot, NumBuffers, ppConstantBuffers);
    handing_out("ID3D11DeviceContext::PSSetConstantBuffers");
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext_IASetInputLayout(void *This, void * pInputLayout) {
    giving("ID3D11DeviceContext::IASetInputLayout");
    VALUE("This", note_object(This));
    VALUE("pInputLayout", note_object(pInputLayout));
    ((const ID3D11DeviceContextVtbl *)of_the_glue(This))->IASetInputLayout(This, pInputLayout);
    handing_out("ID3D11DeviceContext::IASetInputLayout");
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext_IASetVertexBuffers(void *This, uint32_t StartSlot, uint32_t NumBuffers, void * ppVertexBuffers, void * pStrides, void * pOffsets) {
    giving("ID3D11DeviceContext::IASetVertexBuffers");
    VALUE("This", note_object(This));
    VALUE("StartSlot", note_unsigned(StartSlot));
    VALUE("NumBuffers", note_unsigned(NumBuffers));
    EACH("ppVertexBuffers", ppVertexBuffers, NumBuffers, note_object(((void *const *)ppVertexBuffers)[at]));
    EACH("pStrides", pStrides, NumBuffers, note_unsigned(((const uint32_t *)pStrides)[at]));
    EACH("pOffsets", pOffsets, NumBuffers, note_unsigned(((const uint32_t *)pOffsets)[at]));
    ((const ID3D11DeviceContextVtbl *)of_the_glue(This))->IASetVertexBuffers(This, StartSlot, NumBuffers, ppVertexBuffers, pStrides, pOffsets);
    handing_out("ID3D11DeviceContext::IASetVertexBuffers");
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext_IASetIndexBuffer(void *This, void * pIndexBuffer, int32_t Format, uint32_t Offset) {
    giving("ID3D11DeviceContext::IASetIndexBuffer");
    VALUE("This", note_object(This));
    VALUE("pIndexBuffer", note_object(pIndexBuffer));
    VALUE("Format", note_signed(Format));
    VALUE("Offset", note_unsigned(Offset));
    ((const ID3D11DeviceContextVtbl *)of_the_glue(This))->IASetIndexBuffer(This, pIndexBuffer, Format, Offset);
    handing_out("ID3D11DeviceContext::IASetIndexBuffer");
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext_DrawIndexedInstanced(void *This, uint32_t IndexCountPerInstance, uint32_t InstanceCount, uint32_t StartIndexLocation, int32_t BaseVertexLocation, uint32_t StartInstanceLocation) {
    giving("ID3D11DeviceContext::DrawIndexedInstanced");
    VALUE("This", note_object(This));
    VALUE("IndexCountPerInstance", note_unsigned(IndexCountPerInstance));
    VALUE("InstanceCount", note_unsigned(InstanceCount));
    VALUE("StartIndexLocation", note_unsigned(StartIndexLocation));
    VALUE("BaseVertexLocation", note_signed(BaseVertexLocation));
    VALUE("StartInstanceLocation", note_unsigned(StartInstanceLocation));
    ((const ID3D11DeviceContextVtbl *)of_the_glue(This))->DrawIndexedInstanced(This, IndexCountPerInstance, InstanceCount, StartIndexLocation, BaseVertexLocation, StartInstanceLocation);
    handing_out("ID3D11DeviceContext::DrawIndexedInstanced");
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext_DrawInstanced(void *This, uint32_t VertexCountPerInstance, uint32_t InstanceCount, uint32_t StartVertexLocation, uint32_t StartInstanceLocation) {
    giving("ID3D11DeviceContext::DrawInstanced");
    VALUE("This", note_object(This));
    VALUE("VertexCountPerInstance", note_unsigned(VertexCountPerInstance));
    VALUE("InstanceCount", note_unsigned(InstanceCount));
    VALUE("StartVertexLocation", note_unsigned(StartVertexLocation));
    VALUE("StartInstanceLocation", note_unsigned(StartInstanceLocation));
    ((const ID3D11DeviceContextVtbl *)of_the_glue(This))->DrawInstanced(This, VertexCountPerInstance, InstanceCount, StartVertexLocation, StartInstanceLocation);
    handing_out("ID3D11DeviceContext::DrawInstanced");
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext_GSSetConstantBuffers(void *This, uint32_t StartSlot, uint32_t NumBuffers, void * ppConstantBuffers) {
    giving("ID3D11DeviceContext::GSSetConstantBuffers");
    VALUE("This", note_object(This));
    VALUE("StartSlot", note_unsigned(StartSlot));
    VALUE("NumBuffers", note_unsigned(NumBuffers));
    EACH("ppConstantBuffers", ppConstantBuffers, NumBuffers, note_object(((void *const *)ppConstantBuffers)[at]));
    ((const ID3D11DeviceContextVtbl *)of_the_glue(This))->GSSetConstantBuffers(This, StartSlot, NumBuffers, ppConstantBuffers);
    handing_out("ID3D11DeviceContext::GSSetConstantBuffers");
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext_GSSetShader(void *This, void * pShader, void * ppClassInstances, uint32_t NumClassInstances) {
    giving("ID3D11DeviceContext::GSSetShader");
    VALUE("This", note_object(This));
    VALUE("pShader", note_object(pShader));
    EACH("ppClassInstances", ppClassInstances, NumClassInstances, note_object(((void *const *)ppClassInstances)[at]));
    VALUE("NumClassInstances", note_unsigned(NumClassInstances));
    ((const ID3D11DeviceContextVtbl *)of_the_glue(This))->GSSetShader(This, pShader, ppClassInstances, NumClassInstances);
    handing_out("ID3D11DeviceContext::GSSetShader");
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext_IASetPrimitiveTopology(void *This, int32_t Topology) {
    giving("ID3D11DeviceContext::IASetPrimitiveTopology");
    VALUE("This", note_object(This));
    VALUE("Topology", note_signed(Topology));
    ((const ID3D11DeviceContextVtbl *)of_the_glue(This))->IASetPrimitiveTopology(This, Topology);
    handing_out("ID3D11DeviceContext::IASetPrimitiveTopology");
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext_VSSetShaderResources(void *This, uint32_t StartSlot, uint32_t NumViews, void * ppShaderResourceViews) {
    giving("ID3D11DeviceContext::VSSetShaderResources");
    VALUE("This", note_object(This));
    VALUE("StartSlot", note_unsigned(StartSlot));
    VALUE("NumViews", note_unsigned(NumViews));
    EACH("ppShaderResourceViews", ppShaderResourceViews, NumViews, note_object(((void *const *)ppShaderResourceViews)[at]));
    ((const ID3D11DeviceContextVtbl *)of_the_glue(This))->VSSetShaderResources(This, StartSlot, NumViews, ppShaderResourceViews);
    handing_out("ID3D11DeviceContext::VSSetShaderResources");
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext_VSSetSamplers(void *This, uint32_t StartSlot, uint32_t NumSamplers, void * ppSamplers) {
    giving("ID3D11DeviceContext::VSSetSamplers");
    VALUE("This", note_object(This));
    VALUE("StartSlot", note_unsigned(StartSlot));
    VALUE("NumSamplers", note_unsigned(NumSamplers));
    EACH("ppSamplers", ppSamplers, NumSamplers, note_object(((void *const *)ppSamplers)[at]));
    ((const ID3D11DeviceContextVtbl *)of_the_glue(This))->VSSetSamplers(This, StartSlot, NumSamplers, ppSamplers);
    handing_out("ID3D11DeviceContext::VSSetSamplers");
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext_Begin(void *This, void * pAsync) {
    giving("ID3D11DeviceContext::Begin");
    VALUE("This", note_object(This));
    VALUE("pAsync", note_object(pAsync));
    ((const ID3D11DeviceContextVtbl *)of_the_glue(This))->Begin(This, pAsync);
    handing_out("ID3D11DeviceContext::Begin");
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext_End(void *This, void * pAsync) {
    giving("ID3D11DeviceContext::End");
    VALUE("This", note_object(This));
    VALUE("pAsync", note_object(pAsync));
    ((const ID3D11DeviceContextVtbl *)of_the_glue(This))->End(This, pAsync);
    handing_out("ID3D11DeviceContext::End");
}

static int32_t STDMETHODCALLTYPE between_ID3D11DeviceContext_GetData(void *This, void * pAsync, void * pData, uint32_t DataSize, uint32_t GetDataFlags) {
    giving("ID3D11DeviceContext::GetData");
    VALUE("This", note_object(This));
    VALUE("pAsync", note_object(pAsync));
    ROOM("pData", pData, DataSize);
    VALUE("DataSize", note_unsigned(DataSize));
    VALUE("GetDataFlags", note_unsigned(GetDataFlags));
    int32_t answer = ((const ID3D11DeviceContextVtbl *)of_the_glue(This))->GetData(This, pAsync, pData, DataSize, GetDataFlags);
    handing_out("ID3D11DeviceContext::GetData");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    EACH("pData", pData, DataSize, note_unsigned(((const uint8_t *)pData)[at]));
    return answer;
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext_SetPredication(void *This, void * pPredicate, int32_t PredicateValue) {
    giving("ID3D11DeviceContext::SetPredication");
    VALUE("This", note_object(This));
    VALUE("pPredicate", note_object(pPredicate));
    VALUE("PredicateValue", note_signed(PredicateValue));
    ((const ID3D11DeviceContextVtbl *)of_the_glue(This))->SetPredication(This, pPredicate, PredicateValue);
    handing_out("ID3D11DeviceContext::SetPredication");
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext_GSSetShaderResources(void *This, uint32_t StartSlot, uint32_t NumViews, void * ppShaderResourceViews) {
    giving("ID3D11DeviceContext::GSSetShaderResources");
    VALUE("This", note_object(This));
    VALUE("StartSlot", note_unsigned(StartSlot));
    VALUE("NumViews", note_unsigned(NumViews));
    EACH("ppShaderResourceViews", ppShaderResourceViews, NumViews, note_object(((void *const *)ppShaderResourceViews)[at]));
    ((const ID3D11DeviceContextVtbl *)of_the_glue(This))->GSSetShaderResources(This, StartSlot, NumViews, ppShaderResourceViews);
    handing_out("ID3D11DeviceContext::GSSetShaderResources");
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext_GSSetSamplers(void *This, uint32_t StartSlot, uint32_t NumSamplers, void * ppSamplers) {
    giving("ID3D11DeviceContext::GSSetSamplers");
    VALUE("This", note_object(This));
    VALUE("StartSlot", note_unsigned(StartSlot));
    VALUE("NumSamplers", note_unsigned(NumSamplers));
    EACH("ppSamplers", ppSamplers, NumSamplers, note_object(((void *const *)ppSamplers)[at]));
    ((const ID3D11DeviceContextVtbl *)of_the_glue(This))->GSSetSamplers(This, StartSlot, NumSamplers, ppSamplers);
    handing_out("ID3D11DeviceContext::GSSetSamplers");
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext_OMSetRenderTargets(void *This, uint32_t NumViews, void * ppRenderTargetViews, void * pDepthStencilView) {
    giving("ID3D11DeviceContext::OMSetRenderTargets");
    VALUE("This", note_object(This));
    VALUE("NumViews", note_unsigned(NumViews));
    EACH("ppRenderTargetViews", ppRenderTargetViews, NumViews, note_object(((void *const *)ppRenderTargetViews)[at]));
    VALUE("pDepthStencilView", note_object(pDepthStencilView));
    ((const ID3D11DeviceContextVtbl *)of_the_glue(This))->OMSetRenderTargets(This, NumViews, ppRenderTargetViews, pDepthStencilView);
    handing_out("ID3D11DeviceContext::OMSetRenderTargets");
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext_OMSetRenderTargetsAndUnorderedAccessViews(void *This, uint32_t NumRTVs, void * ppRenderTargetViews, void * pDepthStencilView, uint32_t UAVStartSlot, uint32_t NumUAVs, void * ppUnorderedAccessViews, void * pUAVInitialCounts) {
    giving("ID3D11DeviceContext::OMSetRenderTargetsAndUnorderedAccessViews");
    VALUE("This", note_object(This));
    VALUE("NumRTVs", note_unsigned(NumRTVs));
    EACH("ppRenderTargetViews", ppRenderTargetViews, NumRTVs, note_object(((void *const *)ppRenderTargetViews)[at]));
    VALUE("pDepthStencilView", note_object(pDepthStencilView));
    VALUE("UAVStartSlot", note_unsigned(UAVStartSlot));
    VALUE("NumUAVs", note_unsigned(NumUAVs));
    EACH("ppUnorderedAccessViews", ppUnorderedAccessViews, NumUAVs, note_object(((void *const *)ppUnorderedAccessViews)[at]));
    EACH("pUAVInitialCounts", pUAVInitialCounts, NumUAVs, note_unsigned(((const uint32_t *)pUAVInitialCounts)[at]));
    ((const ID3D11DeviceContextVtbl *)of_the_glue(This))->OMSetRenderTargetsAndUnorderedAccessViews(This, NumRTVs, ppRenderTargetViews, pDepthStencilView, UAVStartSlot, NumUAVs, ppUnorderedAccessViews, pUAVInitialCounts);
    handing_out("ID3D11DeviceContext::OMSetRenderTargetsAndUnorderedAccessViews");
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext_OMSetBlendState(void *This, void * pBlendState, void * BlendFactor, uint32_t SampleMask) {
    giving("ID3D11DeviceContext::OMSetBlendState");
    VALUE("This", note_object(This));
    VALUE("pBlendState", note_object(pBlendState));
    EACH("BlendFactor", BlendFactor, 4, note_float(((const float *)BlendFactor)[at]));
    VALUE("SampleMask", note_unsigned(SampleMask));
    ((const ID3D11DeviceContextVtbl *)of_the_glue(This))->OMSetBlendState(This, pBlendState, BlendFactor, SampleMask);
    handing_out("ID3D11DeviceContext::OMSetBlendState");
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext_OMSetDepthStencilState(void *This, void * pDepthStencilState, uint32_t StencilRef) {
    giving("ID3D11DeviceContext::OMSetDepthStencilState");
    VALUE("This", note_object(This));
    VALUE("pDepthStencilState", note_object(pDepthStencilState));
    VALUE("StencilRef", note_unsigned(StencilRef));
    ((const ID3D11DeviceContextVtbl *)of_the_glue(This))->OMSetDepthStencilState(This, pDepthStencilState, StencilRef);
    handing_out("ID3D11DeviceContext::OMSetDepthStencilState");
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext_SOSetTargets(void *This, uint32_t NumBuffers, void * ppSOTargets, void * pOffsets) {
    giving("ID3D11DeviceContext::SOSetTargets");
    VALUE("This", note_object(This));
    VALUE("NumBuffers", note_unsigned(NumBuffers));
    EACH("ppSOTargets", ppSOTargets, NumBuffers, note_object(((void *const *)ppSOTargets)[at]));
    EACH("pOffsets", pOffsets, NumBuffers, note_unsigned(((const uint32_t *)pOffsets)[at]));
    ((const ID3D11DeviceContextVtbl *)of_the_glue(This))->SOSetTargets(This, NumBuffers, ppSOTargets, pOffsets);
    handing_out("ID3D11DeviceContext::SOSetTargets");
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext_DrawAuto(void *This) {
    giving("ID3D11DeviceContext::DrawAuto");
    VALUE("This", note_object(This));
    ((const ID3D11DeviceContextVtbl *)of_the_glue(This))->DrawAuto(This);
    handing_out("ID3D11DeviceContext::DrawAuto");
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext_DrawIndexedInstancedIndirect(void *This, void * pBufferForArgs, uint32_t AlignedByteOffsetForArgs) {
    giving("ID3D11DeviceContext::DrawIndexedInstancedIndirect");
    VALUE("This", note_object(This));
    VALUE("pBufferForArgs", note_object(pBufferForArgs));
    VALUE("AlignedByteOffsetForArgs", note_unsigned(AlignedByteOffsetForArgs));
    ((const ID3D11DeviceContextVtbl *)of_the_glue(This))->DrawIndexedInstancedIndirect(This, pBufferForArgs, AlignedByteOffsetForArgs);
    handing_out("ID3D11DeviceContext::DrawIndexedInstancedIndirect");
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext_DrawInstancedIndirect(void *This, void * pBufferForArgs, uint32_t AlignedByteOffsetForArgs) {
    giving("ID3D11DeviceContext::DrawInstancedIndirect");
    VALUE("This", note_object(This));
    VALUE("pBufferForArgs", note_object(pBufferForArgs));
    VALUE("AlignedByteOffsetForArgs", note_unsigned(AlignedByteOffsetForArgs));
    ((const ID3D11DeviceContextVtbl *)of_the_glue(This))->DrawInstancedIndirect(This, pBufferForArgs, AlignedByteOffsetForArgs);
    handing_out("ID3D11DeviceContext::DrawInstancedIndirect");
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext_Dispatch(void *This, uint32_t ThreadGroupCountX, uint32_t ThreadGroupCountY, uint32_t ThreadGroupCountZ) {
    giving("ID3D11DeviceContext::Dispatch");
    VALUE("This", note_object(This));
    VALUE("ThreadGroupCountX", note_unsigned(ThreadGroupCountX));
    VALUE("ThreadGroupCountY", note_unsigned(ThreadGroupCountY));
    VALUE("ThreadGroupCountZ", note_unsigned(ThreadGroupCountZ));
    ((const ID3D11DeviceContextVtbl *)of_the_glue(This))->Dispatch(This, ThreadGroupCountX, ThreadGroupCountY, ThreadGroupCountZ);
    handing_out("ID3D11DeviceContext::Dispatch");
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext_DispatchIndirect(void *This, void * pBufferForArgs, uint32_t AlignedByteOffsetForArgs) {
    giving("ID3D11DeviceContext::DispatchIndirect");
    VALUE("This", note_object(This));
    VALUE("pBufferForArgs", note_object(pBufferForArgs));
    VALUE("AlignedByteOffsetForArgs", note_unsigned(AlignedByteOffsetForArgs));
    ((const ID3D11DeviceContextVtbl *)of_the_glue(This))->DispatchIndirect(This, pBufferForArgs, AlignedByteOffsetForArgs);
    handing_out("ID3D11DeviceContext::DispatchIndirect");
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext_RSSetState(void *This, void * pRasterizerState) {
    giving("ID3D11DeviceContext::RSSetState");
    VALUE("This", note_object(This));
    VALUE("pRasterizerState", note_object(pRasterizerState));
    ((const ID3D11DeviceContextVtbl *)of_the_glue(This))->RSSetState(This, pRasterizerState);
    handing_out("ID3D11DeviceContext::RSSetState");
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext_RSSetViewports(void *This, uint32_t NumViewports, void * pViewports) {
    giving("ID3D11DeviceContext::RSSetViewports");
    VALUE("This", note_object(This));
    VALUE("NumViewports", note_unsigned(NumViewports));
    EACH("pViewports", pViewports, NumViewports, read_D3D11_VIEWPORT(&((const D3D11_VIEWPORT *)pViewports)[at]));
    ((const ID3D11DeviceContextVtbl *)of_the_glue(This))->RSSetViewports(This, NumViewports, pViewports);
    handing_out("ID3D11DeviceContext::RSSetViewports");
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext_RSSetScissorRects(void *This, uint32_t NumRects, void * pRects) {
    giving("ID3D11DeviceContext::RSSetScissorRects");
    VALUE("This", note_object(This));
    VALUE("NumRects", note_unsigned(NumRects));
    EACH("pRects", pRects, NumRects, read_RECT(&((const RECT *)pRects)[at]));
    ((const ID3D11DeviceContextVtbl *)of_the_glue(This))->RSSetScissorRects(This, NumRects, pRects);
    handing_out("ID3D11DeviceContext::RSSetScissorRects");
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext_CopySubresourceRegion(void *This, void * pDstResource, uint32_t DstSubresource, uint32_t DstX, uint32_t DstY, uint32_t DstZ, void * pSrcResource, uint32_t SrcSubresource, void * pSrcBox) {
    giving("ID3D11DeviceContext::CopySubresourceRegion");
    VALUE("This", note_object(This));
    VALUE("pDstResource", note_object(pDstResource));
    VALUE("DstSubresource", note_unsigned(DstSubresource));
    VALUE("DstX", note_unsigned(DstX));
    VALUE("DstY", note_unsigned(DstY));
    VALUE("DstZ", note_unsigned(DstZ));
    VALUE("pSrcResource", note_object(pSrcResource));
    VALUE("SrcSubresource", note_unsigned(SrcSubresource));
    ONE("pSrcBox", pSrcBox, read_D3D11_BOX(&((const D3D11_BOX *)pSrcBox)[0]));
    ((const ID3D11DeviceContextVtbl *)of_the_glue(This))->CopySubresourceRegion(This, pDstResource, DstSubresource, DstX, DstY, DstZ, pSrcResource, SrcSubresource, pSrcBox);
    handing_out("ID3D11DeviceContext::CopySubresourceRegion");
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext_CopyResource(void *This, void * pDstResource, void * pSrcResource) {
    giving("ID3D11DeviceContext::CopyResource");
    VALUE("This", note_object(This));
    VALUE("pDstResource", note_object(pDstResource));
    VALUE("pSrcResource", note_object(pSrcResource));
    ((const ID3D11DeviceContextVtbl *)of_the_glue(This))->CopyResource(This, pDstResource, pSrcResource);
    handing_out("ID3D11DeviceContext::CopyResource");
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext_UpdateSubresource(void *This, void * pDstResource, uint32_t DstSubresource, void * pDstBox, void * pSrcData, uint32_t SrcRowPitch, uint32_t SrcDepthPitch) {
    giving("ID3D11DeviceContext::UpdateSubresource");
    VALUE("This", note_object(This));
    VALUE("pDstResource", note_object(pDstResource));
    VALUE("DstSubresource", note_unsigned(DstSubresource));
    ONE("pDstBox", pDstBox, read_D3D11_BOX(&((const D3D11_BOX *)pDstBox)[0]));
    VALUE("pSrcData", note_memory(pSrcData));
    VALUE("SrcRowPitch", note_unsigned(SrcRowPitch));
    VALUE("SrcDepthPitch", note_unsigned(SrcDepthPitch));
    ((const ID3D11DeviceContextVtbl *)of_the_glue(This))->UpdateSubresource(This, pDstResource, DstSubresource, pDstBox, pSrcData, SrcRowPitch, SrcDepthPitch);
    handing_out("ID3D11DeviceContext::UpdateSubresource");
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext_CopyStructureCount(void *This, void * pDstBuffer, uint32_t DstAlignedByteOffset, void * pSrcView) {
    giving("ID3D11DeviceContext::CopyStructureCount");
    VALUE("This", note_object(This));
    VALUE("pDstBuffer", note_object(pDstBuffer));
    VALUE("DstAlignedByteOffset", note_unsigned(DstAlignedByteOffset));
    VALUE("pSrcView", note_object(pSrcView));
    ((const ID3D11DeviceContextVtbl *)of_the_glue(This))->CopyStructureCount(This, pDstBuffer, DstAlignedByteOffset, pSrcView);
    handing_out("ID3D11DeviceContext::CopyStructureCount");
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext_ClearRenderTargetView(void *This, void * pRenderTargetView, void * ColorRGBA) {
    giving("ID3D11DeviceContext::ClearRenderTargetView");
    VALUE("This", note_object(This));
    VALUE("pRenderTargetView", note_object(pRenderTargetView));
    EACH("ColorRGBA", ColorRGBA, 4, note_float(((const float *)ColorRGBA)[at]));
    ((const ID3D11DeviceContextVtbl *)of_the_glue(This))->ClearRenderTargetView(This, pRenderTargetView, ColorRGBA);
    handing_out("ID3D11DeviceContext::ClearRenderTargetView");
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext_ClearUnorderedAccessViewUint(void *This, void * pUnorderedAccessView, void * Values) {
    giving("ID3D11DeviceContext::ClearUnorderedAccessViewUint");
    VALUE("This", note_object(This));
    VALUE("pUnorderedAccessView", note_object(pUnorderedAccessView));
    EACH("Values", Values, 4, note_unsigned(((const uint32_t *)Values)[at]));
    ((const ID3D11DeviceContextVtbl *)of_the_glue(This))->ClearUnorderedAccessViewUint(This, pUnorderedAccessView, Values);
    handing_out("ID3D11DeviceContext::ClearUnorderedAccessViewUint");
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext_ClearUnorderedAccessViewFloat(void *This, void * pUnorderedAccessView, void * Values) {
    giving("ID3D11DeviceContext::ClearUnorderedAccessViewFloat");
    VALUE("This", note_object(This));
    VALUE("pUnorderedAccessView", note_object(pUnorderedAccessView));
    EACH("Values", Values, 4, note_float(((const float *)Values)[at]));
    ((const ID3D11DeviceContextVtbl *)of_the_glue(This))->ClearUnorderedAccessViewFloat(This, pUnorderedAccessView, Values);
    handing_out("ID3D11DeviceContext::ClearUnorderedAccessViewFloat");
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext_ClearDepthStencilView(void *This, void * pDepthStencilView, uint32_t ClearFlags, float Depth, uint8_t Stencil) {
    giving("ID3D11DeviceContext::ClearDepthStencilView");
    VALUE("This", note_object(This));
    VALUE("pDepthStencilView", note_object(pDepthStencilView));
    VALUE("ClearFlags", note_unsigned(ClearFlags));
    VALUE("Depth", note_float(Depth));
    VALUE("Stencil", note_unsigned(Stencil));
    ((const ID3D11DeviceContextVtbl *)of_the_glue(This))->ClearDepthStencilView(This, pDepthStencilView, ClearFlags, Depth, Stencil);
    handing_out("ID3D11DeviceContext::ClearDepthStencilView");
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext_GenerateMips(void *This, void * pShaderResourceView) {
    giving("ID3D11DeviceContext::GenerateMips");
    VALUE("This", note_object(This));
    VALUE("pShaderResourceView", note_object(pShaderResourceView));
    ((const ID3D11DeviceContextVtbl *)of_the_glue(This))->GenerateMips(This, pShaderResourceView);
    handing_out("ID3D11DeviceContext::GenerateMips");
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext_SetResourceMinLOD(void *This, void * pResource, float MinLOD) {
    giving("ID3D11DeviceContext::SetResourceMinLOD");
    VALUE("This", note_object(This));
    VALUE("pResource", note_object(pResource));
    VALUE("MinLOD", note_float(MinLOD));
    ((const ID3D11DeviceContextVtbl *)of_the_glue(This))->SetResourceMinLOD(This, pResource, MinLOD);
    handing_out("ID3D11DeviceContext::SetResourceMinLOD");
}

static float STDMETHODCALLTYPE between_ID3D11DeviceContext_GetResourceMinLOD(void *This, void * pResource) {
    giving("ID3D11DeviceContext::GetResourceMinLOD");
    VALUE("This", note_object(This));
    VALUE("pResource", note_object(pResource));
    float answer = ((const ID3D11DeviceContextVtbl *)of_the_glue(This))->GetResourceMinLOD(This, pResource);
    handing_out("ID3D11DeviceContext::GetResourceMinLOD");
    VALUE("return", note_float(answer));
    return answer;
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext_ResolveSubresource(void *This, void * pDstResource, uint32_t DstSubresource, void * pSrcResource, uint32_t SrcSubresource, int32_t Format) {
    giving("ID3D11DeviceContext::ResolveSubresource");
    VALUE("This", note_object(This));
    VALUE("pDstResource", note_object(pDstResource));
    VALUE("DstSubresource", note_unsigned(DstSubresource));
    VALUE("pSrcResource", note_object(pSrcResource));
    VALUE("SrcSubresource", note_unsigned(SrcSubresource));
    VALUE("Format", note_signed(Format));
    ((const ID3D11DeviceContextVtbl *)of_the_glue(This))->ResolveSubresource(This, pDstResource, DstSubresource, pSrcResource, SrcSubresource, Format);
    handing_out("ID3D11DeviceContext::ResolveSubresource");
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext_ExecuteCommandList(void *This, void * pCommandList, int32_t RestoreContextState) {
    giving("ID3D11DeviceContext::ExecuteCommandList");
    VALUE("This", note_object(This));
    VALUE("pCommandList", note_object(pCommandList));
    VALUE("RestoreContextState", note_signed(RestoreContextState));
    ((const ID3D11DeviceContextVtbl *)of_the_glue(This))->ExecuteCommandList(This, pCommandList, RestoreContextState);
    handing_out("ID3D11DeviceContext::ExecuteCommandList");
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext_HSSetShaderResources(void *This, uint32_t StartSlot, uint32_t NumViews, void * ppShaderResourceViews) {
    giving("ID3D11DeviceContext::HSSetShaderResources");
    VALUE("This", note_object(This));
    VALUE("StartSlot", note_unsigned(StartSlot));
    VALUE("NumViews", note_unsigned(NumViews));
    EACH("ppShaderResourceViews", ppShaderResourceViews, NumViews, note_object(((void *const *)ppShaderResourceViews)[at]));
    ((const ID3D11DeviceContextVtbl *)of_the_glue(This))->HSSetShaderResources(This, StartSlot, NumViews, ppShaderResourceViews);
    handing_out("ID3D11DeviceContext::HSSetShaderResources");
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext_HSSetShader(void *This, void * pHullShader, void * ppClassInstances, uint32_t NumClassInstances) {
    giving("ID3D11DeviceContext::HSSetShader");
    VALUE("This", note_object(This));
    VALUE("pHullShader", note_object(pHullShader));
    EACH("ppClassInstances", ppClassInstances, NumClassInstances, note_object(((void *const *)ppClassInstances)[at]));
    VALUE("NumClassInstances", note_unsigned(NumClassInstances));
    ((const ID3D11DeviceContextVtbl *)of_the_glue(This))->HSSetShader(This, pHullShader, ppClassInstances, NumClassInstances);
    handing_out("ID3D11DeviceContext::HSSetShader");
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext_HSSetSamplers(void *This, uint32_t StartSlot, uint32_t NumSamplers, void * ppSamplers) {
    giving("ID3D11DeviceContext::HSSetSamplers");
    VALUE("This", note_object(This));
    VALUE("StartSlot", note_unsigned(StartSlot));
    VALUE("NumSamplers", note_unsigned(NumSamplers));
    EACH("ppSamplers", ppSamplers, NumSamplers, note_object(((void *const *)ppSamplers)[at]));
    ((const ID3D11DeviceContextVtbl *)of_the_glue(This))->HSSetSamplers(This, StartSlot, NumSamplers, ppSamplers);
    handing_out("ID3D11DeviceContext::HSSetSamplers");
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext_HSSetConstantBuffers(void *This, uint32_t StartSlot, uint32_t NumBuffers, void * ppConstantBuffers) {
    giving("ID3D11DeviceContext::HSSetConstantBuffers");
    VALUE("This", note_object(This));
    VALUE("StartSlot", note_unsigned(StartSlot));
    VALUE("NumBuffers", note_unsigned(NumBuffers));
    EACH("ppConstantBuffers", ppConstantBuffers, NumBuffers, note_object(((void *const *)ppConstantBuffers)[at]));
    ((const ID3D11DeviceContextVtbl *)of_the_glue(This))->HSSetConstantBuffers(This, StartSlot, NumBuffers, ppConstantBuffers);
    handing_out("ID3D11DeviceContext::HSSetConstantBuffers");
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext_DSSetShaderResources(void *This, uint32_t StartSlot, uint32_t NumViews, void * ppShaderResourceViews) {
    giving("ID3D11DeviceContext::DSSetShaderResources");
    VALUE("This", note_object(This));
    VALUE("StartSlot", note_unsigned(StartSlot));
    VALUE("NumViews", note_unsigned(NumViews));
    EACH("ppShaderResourceViews", ppShaderResourceViews, NumViews, note_object(((void *const *)ppShaderResourceViews)[at]));
    ((const ID3D11DeviceContextVtbl *)of_the_glue(This))->DSSetShaderResources(This, StartSlot, NumViews, ppShaderResourceViews);
    handing_out("ID3D11DeviceContext::DSSetShaderResources");
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext_DSSetShader(void *This, void * pDomainShader, void * ppClassInstances, uint32_t NumClassInstances) {
    giving("ID3D11DeviceContext::DSSetShader");
    VALUE("This", note_object(This));
    VALUE("pDomainShader", note_object(pDomainShader));
    EACH("ppClassInstances", ppClassInstances, NumClassInstances, note_object(((void *const *)ppClassInstances)[at]));
    VALUE("NumClassInstances", note_unsigned(NumClassInstances));
    ((const ID3D11DeviceContextVtbl *)of_the_glue(This))->DSSetShader(This, pDomainShader, ppClassInstances, NumClassInstances);
    handing_out("ID3D11DeviceContext::DSSetShader");
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext_DSSetSamplers(void *This, uint32_t StartSlot, uint32_t NumSamplers, void * ppSamplers) {
    giving("ID3D11DeviceContext::DSSetSamplers");
    VALUE("This", note_object(This));
    VALUE("StartSlot", note_unsigned(StartSlot));
    VALUE("NumSamplers", note_unsigned(NumSamplers));
    EACH("ppSamplers", ppSamplers, NumSamplers, note_object(((void *const *)ppSamplers)[at]));
    ((const ID3D11DeviceContextVtbl *)of_the_glue(This))->DSSetSamplers(This, StartSlot, NumSamplers, ppSamplers);
    handing_out("ID3D11DeviceContext::DSSetSamplers");
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext_DSSetConstantBuffers(void *This, uint32_t StartSlot, uint32_t NumBuffers, void * ppConstantBuffers) {
    giving("ID3D11DeviceContext::DSSetConstantBuffers");
    VALUE("This", note_object(This));
    VALUE("StartSlot", note_unsigned(StartSlot));
    VALUE("NumBuffers", note_unsigned(NumBuffers));
    EACH("ppConstantBuffers", ppConstantBuffers, NumBuffers, note_object(((void *const *)ppConstantBuffers)[at]));
    ((const ID3D11DeviceContextVtbl *)of_the_glue(This))->DSSetConstantBuffers(This, StartSlot, NumBuffers, ppConstantBuffers);
    handing_out("ID3D11DeviceContext::DSSetConstantBuffers");
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext_CSSetShaderResources(void *This, uint32_t StartSlot, uint32_t NumViews, void * ppShaderResourceViews) {
    giving("ID3D11DeviceContext::CSSetShaderResources");
    VALUE("This", note_object(This));
    VALUE("StartSlot", note_unsigned(StartSlot));
    VALUE("NumViews", note_unsigned(NumViews));
    EACH("ppShaderResourceViews", ppShaderResourceViews, NumViews, note_object(((void *const *)ppShaderResourceViews)[at]));
    ((const ID3D11DeviceContextVtbl *)of_the_glue(This))->CSSetShaderResources(This, StartSlot, NumViews, ppShaderResourceViews);
    handing_out("ID3D11DeviceContext::CSSetShaderResources");
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext_CSSetUnorderedAccessViews(void *This, uint32_t StartSlot, uint32_t NumUAVs, void * ppUnorderedAccessViews, void * pUAVInitialCounts) {
    giving("ID3D11DeviceContext::CSSetUnorderedAccessViews");
    VALUE("This", note_object(This));
    VALUE("StartSlot", note_unsigned(StartSlot));
    VALUE("NumUAVs", note_unsigned(NumUAVs));
    EACH("ppUnorderedAccessViews", ppUnorderedAccessViews, NumUAVs, note_object(((void *const *)ppUnorderedAccessViews)[at]));
    EACH("pUAVInitialCounts", pUAVInitialCounts, NumUAVs, note_unsigned(((const uint32_t *)pUAVInitialCounts)[at]));
    ((const ID3D11DeviceContextVtbl *)of_the_glue(This))->CSSetUnorderedAccessViews(This, StartSlot, NumUAVs, ppUnorderedAccessViews, pUAVInitialCounts);
    handing_out("ID3D11DeviceContext::CSSetUnorderedAccessViews");
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext_CSSetShader(void *This, void * pComputeShader, void * ppClassInstances, uint32_t NumClassInstances) {
    giving("ID3D11DeviceContext::CSSetShader");
    VALUE("This", note_object(This));
    VALUE("pComputeShader", note_object(pComputeShader));
    EACH("ppClassInstances", ppClassInstances, NumClassInstances, note_object(((void *const *)ppClassInstances)[at]));
    VALUE("NumClassInstances", note_unsigned(NumClassInstances));
    ((const ID3D11DeviceContextVtbl *)of_the_glue(This))->CSSetShader(This, pComputeShader, ppClassInstances, NumClassInstances);
    handing_out("ID3D11DeviceContext::CSSetShader");
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext_CSSetSamplers(void *This, uint32_t StartSlot, uint32_t NumSamplers, void * ppSamplers) {
    giving("ID3D11DeviceContext::CSSetSamplers");
    VALUE("This", note_object(This));
    VALUE("StartSlot", note_unsigned(StartSlot));
    VALUE("NumSamplers", note_unsigned(NumSamplers));
    EACH("ppSamplers", ppSamplers, NumSamplers, note_object(((void *const *)ppSamplers)[at]));
    ((const ID3D11DeviceContextVtbl *)of_the_glue(This))->CSSetSamplers(This, StartSlot, NumSamplers, ppSamplers);
    handing_out("ID3D11DeviceContext::CSSetSamplers");
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext_CSSetConstantBuffers(void *This, uint32_t StartSlot, uint32_t NumBuffers, void * ppConstantBuffers) {
    giving("ID3D11DeviceContext::CSSetConstantBuffers");
    VALUE("This", note_object(This));
    VALUE("StartSlot", note_unsigned(StartSlot));
    VALUE("NumBuffers", note_unsigned(NumBuffers));
    EACH("ppConstantBuffers", ppConstantBuffers, NumBuffers, note_object(((void *const *)ppConstantBuffers)[at]));
    ((const ID3D11DeviceContextVtbl *)of_the_glue(This))->CSSetConstantBuffers(This, StartSlot, NumBuffers, ppConstantBuffers);
    handing_out("ID3D11DeviceContext::CSSetConstantBuffers");
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext_VSGetConstantBuffers(void *This, uint32_t StartSlot, uint32_t NumBuffers, void * ppConstantBuffers) {
    giving("ID3D11DeviceContext::VSGetConstantBuffers");
    VALUE("This", note_object(This));
    VALUE("StartSlot", note_unsigned(StartSlot));
    VALUE("NumBuffers", note_unsigned(NumBuffers));
    ROOM("ppConstantBuffers", ppConstantBuffers, NumBuffers);
    ((const ID3D11DeviceContextVtbl *)of_the_glue(This))->VSGetConstantBuffers(This, StartSlot, NumBuffers, ppConstantBuffers);
    handing_out("ID3D11DeviceContext::VSGetConstantBuffers");
    EACH("ppConstantBuffers", ppConstantBuffers, NumBuffers, note_object(((void *const *)ppConstantBuffers)[at]));
    ADOPT(ppConstantBuffers, NumBuffers, &IID_ID3D11Buffer);
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext_PSGetShaderResources(void *This, uint32_t StartSlot, uint32_t NumViews, void * ppShaderResourceViews) {
    giving("ID3D11DeviceContext::PSGetShaderResources");
    VALUE("This", note_object(This));
    VALUE("StartSlot", note_unsigned(StartSlot));
    VALUE("NumViews", note_unsigned(NumViews));
    ROOM("ppShaderResourceViews", ppShaderResourceViews, NumViews);
    ((const ID3D11DeviceContextVtbl *)of_the_glue(This))->PSGetShaderResources(This, StartSlot, NumViews, ppShaderResourceViews);
    handing_out("ID3D11DeviceContext::PSGetShaderResources");
    EACH("ppShaderResourceViews", ppShaderResourceViews, NumViews, note_object(((void *const *)ppShaderResourceViews)[at]));
    ADOPT(ppShaderResourceViews, NumViews, &IID_ID3D11ShaderResourceView);
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext_PSGetShader(void *This, void * ppPixelShader, void * ppClassInstances, void * pNumClassInstances) {
    giving("ID3D11DeviceContext::PSGetShader");
    VALUE("This", note_object(This));
    ROOM("ppClassInstances", ppClassInstances, COUNT_AT(pNumClassInstances));
    ONE("pNumClassInstances", pNumClassInstances, note_unsigned(((const uint32_t *)pNumClassInstances)[0]));
    ((const ID3D11DeviceContextVtbl *)of_the_glue(This))->PSGetShader(This, ppPixelShader, ppClassInstances, pNumClassInstances);
    handing_out("ID3D11DeviceContext::PSGetShader");
    ONE("ppPixelShader", ppPixelShader, note_object(((void *const *)ppPixelShader)[0]));
    ADOPT(ppPixelShader, 1, &IID_ID3D11PixelShader);
    EACH("ppClassInstances", ppClassInstances, COUNT_AT(pNumClassInstances), note_object(((void *const *)ppClassInstances)[at]));
    ADOPT(ppClassInstances, COUNT_AT(pNumClassInstances), &IID_ID3D11ClassInstance);
    ONE("pNumClassInstances", pNumClassInstances, note_unsigned(((const uint32_t *)pNumClassInstances)[0]));
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext_PSGetSamplers(void *This, uint32_t StartSlot, uint32_t NumSamplers, void * ppSamplers) {
    giving("ID3D11DeviceContext::PSGetSamplers");
    VALUE("This", note_object(This));
    VALUE("StartSlot", note_unsigned(StartSlot));
    VALUE("NumSamplers", note_unsigned(NumSamplers));
    ROOM("ppSamplers", ppSamplers, NumSamplers);
    ((const ID3D11DeviceContextVtbl *)of_the_glue(This))->PSGetSamplers(This, StartSlot, NumSamplers, ppSamplers);
    handing_out("ID3D11DeviceContext::PSGetSamplers");
    EACH("ppSamplers", ppSamplers, NumSamplers, note_object(((void *const *)ppSamplers)[at]));
    ADOPT(ppSamplers, NumSamplers, &IID_ID3D11SamplerState);
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext_VSGetShader(void *This, void * ppVertexShader, void * ppClassInstances, void * pNumClassInstances) {
    giving("ID3D11DeviceContext::VSGetShader");
    VALUE("This", note_object(This));
    ROOM("ppClassInstances", ppClassInstances, COUNT_AT(pNumClassInstances));
    ONE("pNumClassInstances", pNumClassInstances, note_unsigned(((const uint32_t *)pNumClassInstances)[0]));
    ((const ID3D11DeviceContextVtbl *)of_the_glue(This))->VSGetShader(This, ppVertexShader, ppClassInstances, pNumClassInstances);
    handing_out("ID3D11DeviceContext::VSGetShader");
    ONE("ppVertexShader", ppVertexShader, note_object(((void *const *)ppVertexShader)[0]));
    ADOPT(ppVertexShader, 1, &IID_ID3D11VertexShader);
    EACH("ppClassInstances", ppClassInstances, COUNT_AT(pNumClassInstances), note_object(((void *const *)ppClassInstances)[at]));
    ADOPT(ppClassInstances, COUNT_AT(pNumClassInstances), &IID_ID3D11ClassInstance);
    ONE("pNumClassInstances", pNumClassInstances, note_unsigned(((const uint32_t *)pNumClassInstances)[0]));
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext_PSGetConstantBuffers(void *This, uint32_t StartSlot, uint32_t NumBuffers, void * ppConstantBuffers) {
    giving("ID3D11DeviceContext::PSGetConstantBuffers");
    VALUE("This", note_object(This));
    VALUE("StartSlot", note_unsigned(StartSlot));
    VALUE("NumBuffers", note_unsigned(NumBuffers));
    ROOM("ppConstantBuffers", ppConstantBuffers, NumBuffers);
    ((const ID3D11DeviceContextVtbl *)of_the_glue(This))->PSGetConstantBuffers(This, StartSlot, NumBuffers, ppConstantBuffers);
    handing_out("ID3D11DeviceContext::PSGetConstantBuffers");
    EACH("ppConstantBuffers", ppConstantBuffers, NumBuffers, note_object(((void *const *)ppConstantBuffers)[at]));
    ADOPT(ppConstantBuffers, NumBuffers, &IID_ID3D11Buffer);
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext_IAGetInputLayout(void *This, void * ppInputLayout) {
    giving("ID3D11DeviceContext::IAGetInputLayout");
    VALUE("This", note_object(This));
    ((const ID3D11DeviceContextVtbl *)of_the_glue(This))->IAGetInputLayout(This, ppInputLayout);
    handing_out("ID3D11DeviceContext::IAGetInputLayout");
    ONE("ppInputLayout", ppInputLayout, note_object(((void *const *)ppInputLayout)[0]));
    ADOPT(ppInputLayout, 1, &IID_ID3D11InputLayout);
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext_IAGetVertexBuffers(void *This, uint32_t StartSlot, uint32_t NumBuffers, void * ppVertexBuffers, void * pStrides, void * pOffsets) {
    giving("ID3D11DeviceContext::IAGetVertexBuffers");
    VALUE("This", note_object(This));
    VALUE("StartSlot", note_unsigned(StartSlot));
    VALUE("NumBuffers", note_unsigned(NumBuffers));
    ROOM("ppVertexBuffers", ppVertexBuffers, NumBuffers);
    ROOM("pStrides", pStrides, NumBuffers);
    ROOM("pOffsets", pOffsets, NumBuffers);
    ((const ID3D11DeviceContextVtbl *)of_the_glue(This))->IAGetVertexBuffers(This, StartSlot, NumBuffers, ppVertexBuffers, pStrides, pOffsets);
    handing_out("ID3D11DeviceContext::IAGetVertexBuffers");
    EACH("ppVertexBuffers", ppVertexBuffers, NumBuffers, note_object(((void *const *)ppVertexBuffers)[at]));
    ADOPT(ppVertexBuffers, NumBuffers, &IID_ID3D11Buffer);
    EACH("pStrides", pStrides, NumBuffers, note_unsigned(((const uint32_t *)pStrides)[at]));
    EACH("pOffsets", pOffsets, NumBuffers, note_unsigned(((const uint32_t *)pOffsets)[at]));
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext_IAGetIndexBuffer(void *This, void * pIndexBuffer, void * Format, void * Offset) {
    giving("ID3D11DeviceContext::IAGetIndexBuffer");
    VALUE("This", note_object(This));
    ((const ID3D11DeviceContextVtbl *)of_the_glue(This))->IAGetIndexBuffer(This, pIndexBuffer, Format, Offset);
    handing_out("ID3D11DeviceContext::IAGetIndexBuffer");
    ONE("pIndexBuffer", pIndexBuffer, note_object(((void *const *)pIndexBuffer)[0]));
    ADOPT(pIndexBuffer, 1, &IID_ID3D11Buffer);
    ONE("Format", Format, note_signed(((const int32_t *)Format)[0]));
    ONE("Offset", Offset, note_unsigned(((const uint32_t *)Offset)[0]));
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext_GSGetConstantBuffers(void *This, uint32_t StartSlot, uint32_t NumBuffers, void * ppConstantBuffers) {
    giving("ID3D11DeviceContext::GSGetConstantBuffers");
    VALUE("This", note_object(This));
    VALUE("StartSlot", note_unsigned(StartSlot));
    VALUE("NumBuffers", note_unsigned(NumBuffers));
    ROOM("ppConstantBuffers", ppConstantBuffers, NumBuffers);
    ((const ID3D11DeviceContextVtbl *)of_the_glue(This))->GSGetConstantBuffers(This, StartSlot, NumBuffers, ppConstantBuffers);
    handing_out("ID3D11DeviceContext::GSGetConstantBuffers");
    EACH("ppConstantBuffers", ppConstantBuffers, NumBuffers, note_object(((void *const *)ppConstantBuffers)[at]));
    ADOPT(ppConstantBuffers, NumBuffers, &IID_ID3D11Buffer);
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext_GSGetShader(void *This, void * ppGeometryShader, void * ppClassInstances, void * pNumClassInstances) {
    giving("ID3D11DeviceContext::GSGetShader");
    VALUE("This", note_object(This));
    ROOM("ppClassInstances", ppClassInstances, COUNT_AT(pNumClassInstances));
    ONE("pNumClassInstances", pNumClassInstances, note_unsigned(((const uint32_t *)pNumClassInstances)[0]));
    ((const ID3D11DeviceContextVtbl *)of_the_glue(This))->GSGetShader(This, ppGeometryShader, ppClassInstances, pNumClassInstances);
    handing_out("ID3D11DeviceContext::GSGetShader");
    ONE("ppGeometryShader", ppGeometryShader, note_object(((void *const *)ppGeometryShader)[0]));
    ADOPT(ppGeometryShader, 1, &IID_ID3D11GeometryShader);
    EACH("ppClassInstances", ppClassInstances, COUNT_AT(pNumClassInstances), note_object(((void *const *)ppClassInstances)[at]));
    ADOPT(ppClassInstances, COUNT_AT(pNumClassInstances), &IID_ID3D11ClassInstance);
    ONE("pNumClassInstances", pNumClassInstances, note_unsigned(((const uint32_t *)pNumClassInstances)[0]));
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext_IAGetPrimitiveTopology(void *This, void * pTopology) {
    giving("ID3D11DeviceContext::IAGetPrimitiveTopology");
    VALUE("This", note_object(This));
    ((const ID3D11DeviceContextVtbl *)of_the_glue(This))->IAGetPrimitiveTopology(This, pTopology);
    handing_out("ID3D11DeviceContext::IAGetPrimitiveTopology");
    ONE("pTopology", pTopology, note_signed(((const int32_t *)pTopology)[0]));
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext_VSGetShaderResources(void *This, uint32_t StartSlot, uint32_t NumViews, void * ppShaderResourceViews) {
    giving("ID3D11DeviceContext::VSGetShaderResources");
    VALUE("This", note_object(This));
    VALUE("StartSlot", note_unsigned(StartSlot));
    VALUE("NumViews", note_unsigned(NumViews));
    ROOM("ppShaderResourceViews", ppShaderResourceViews, NumViews);
    ((const ID3D11DeviceContextVtbl *)of_the_glue(This))->VSGetShaderResources(This, StartSlot, NumViews, ppShaderResourceViews);
    handing_out("ID3D11DeviceContext::VSGetShaderResources");
    EACH("ppShaderResourceViews", ppShaderResourceViews, NumViews, note_object(((void *const *)ppShaderResourceViews)[at]));
    ADOPT(ppShaderResourceViews, NumViews, &IID_ID3D11ShaderResourceView);
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext_VSGetSamplers(void *This, uint32_t StartSlot, uint32_t NumSamplers, void * ppSamplers) {
    giving("ID3D11DeviceContext::VSGetSamplers");
    VALUE("This", note_object(This));
    VALUE("StartSlot", note_unsigned(StartSlot));
    VALUE("NumSamplers", note_unsigned(NumSamplers));
    ROOM("ppSamplers", ppSamplers, NumSamplers);
    ((const ID3D11DeviceContextVtbl *)of_the_glue(This))->VSGetSamplers(This, StartSlot, NumSamplers, ppSamplers);
    handing_out("ID3D11DeviceContext::VSGetSamplers");
    EACH("ppSamplers", ppSamplers, NumSamplers, note_object(((void *const *)ppSamplers)[at]));
    ADOPT(ppSamplers, NumSamplers, &IID_ID3D11SamplerState);
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext_GetPredication(void *This, void * ppPredicate, void * pPredicateValue) {
    giving("ID3D11DeviceContext::GetPredication");
    VALUE("This", note_object(This));
    ((const ID3D11DeviceContextVtbl *)of_the_glue(This))->GetPredication(This, ppPredicate, pPredicateValue);
    handing_out("ID3D11DeviceContext::GetPredication");
    ONE("ppPredicate", ppPredicate, note_object(((void *const *)ppPredicate)[0]));
    ADOPT(ppPredicate, 1, &IID_ID3D11Predicate);
    ONE("pPredicateValue", pPredicateValue, note_signed(((const int32_t *)pPredicateValue)[0]));
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext_GSGetShaderResources(void *This, uint32_t StartSlot, uint32_t NumViews, void * ppShaderResourceViews) {
    giving("ID3D11DeviceContext::GSGetShaderResources");
    VALUE("This", note_object(This));
    VALUE("StartSlot", note_unsigned(StartSlot));
    VALUE("NumViews", note_unsigned(NumViews));
    ROOM("ppShaderResourceViews", ppShaderResourceViews, NumViews);
    ((const ID3D11DeviceContextVtbl *)of_the_glue(This))->GSGetShaderResources(This, StartSlot, NumViews, ppShaderResourceViews);
    handing_out("ID3D11DeviceContext::GSGetShaderResources");
    EACH("ppShaderResourceViews", ppShaderResourceViews, NumViews, note_object(((void *const *)ppShaderResourceViews)[at]));
    ADOPT(ppShaderResourceViews, NumViews, &IID_ID3D11ShaderResourceView);
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext_GSGetSamplers(void *This, uint32_t StartSlot, uint32_t NumSamplers, void * ppSamplers) {
    giving("ID3D11DeviceContext::GSGetSamplers");
    VALUE("This", note_object(This));
    VALUE("StartSlot", note_unsigned(StartSlot));
    VALUE("NumSamplers", note_unsigned(NumSamplers));
    ROOM("ppSamplers", ppSamplers, NumSamplers);
    ((const ID3D11DeviceContextVtbl *)of_the_glue(This))->GSGetSamplers(This, StartSlot, NumSamplers, ppSamplers);
    handing_out("ID3D11DeviceContext::GSGetSamplers");
    EACH("ppSamplers", ppSamplers, NumSamplers, note_object(((void *const *)ppSamplers)[at]));
    ADOPT(ppSamplers, NumSamplers, &IID_ID3D11SamplerState);
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext_OMGetRenderTargets(void *This, uint32_t NumViews, void * ppRenderTargetViews, void * ppDepthStencilView) {
    giving("ID3D11DeviceContext::OMGetRenderTargets");
    VALUE("This", note_object(This));
    VALUE("NumViews", note_unsigned(NumViews));
    ROOM("ppRenderTargetViews", ppRenderTargetViews, NumViews);
    ((const ID3D11DeviceContextVtbl *)of_the_glue(This))->OMGetRenderTargets(This, NumViews, ppRenderTargetViews, ppDepthStencilView);
    handing_out("ID3D11DeviceContext::OMGetRenderTargets");
    EACH("ppRenderTargetViews", ppRenderTargetViews, NumViews, note_object(((void *const *)ppRenderTargetViews)[at]));
    ADOPT(ppRenderTargetViews, NumViews, &IID_ID3D11RenderTargetView);
    ONE("ppDepthStencilView", ppDepthStencilView, note_object(((void *const *)ppDepthStencilView)[0]));
    ADOPT(ppDepthStencilView, 1, &IID_ID3D11DepthStencilView);
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext_OMGetRenderTargetsAndUnorderedAccessViews(void *This, uint32_t NumRTVs, void * ppRenderTargetViews, void * ppDepthStencilView, uint32_t UAVStartSlot, uint32_t NumUAVs, void * ppUnorderedAccessViews) {
    giving("ID3D11DeviceContext::OMGetRenderTargetsAndUnorderedAccessViews");
    VALUE("This", note_object(This));
    VALUE("NumRTVs", note_unsigned(NumRTVs));
    ROOM("ppRenderTargetViews", ppRenderTargetViews, NumRTVs);
    VALUE("UAVStartSlot", note_unsigned(UAVStartSlot));
    VALUE("NumUAVs", note_unsigned(NumUAVs));
    ROOM("ppUnorderedAccessViews", ppUnorderedAccessViews, NumUAVs);
    ((const ID3D11DeviceContextVtbl *)of_the_glue(This))->OMGetRenderTargetsAndUnorderedAccessViews(This, NumRTVs, ppRenderTargetViews, ppDepthStencilView, UAVStartSlot, NumUAVs, ppUnorderedAccessViews);
    handing_out("ID3D11DeviceContext::OMGetRenderTargetsAndUnorderedAccessViews");
    EACH("ppRenderTargetViews", ppRenderTargetViews, NumRTVs, note_object(((void *const *)ppRenderTargetViews)[at]));
    ADOPT(ppRenderTargetViews, NumRTVs, &IID_ID3D11RenderTargetView);
    ONE("ppDepthStencilView", ppDepthStencilView, note_object(((void *const *)ppDepthStencilView)[0]));
    ADOPT(ppDepthStencilView, 1, &IID_ID3D11DepthStencilView);
    EACH("ppUnorderedAccessViews", ppUnorderedAccessViews, NumUAVs, note_object(((void *const *)ppUnorderedAccessViews)[at]));
    ADOPT(ppUnorderedAccessViews, NumUAVs, &IID_ID3D11UnorderedAccessView);
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext_OMGetBlendState(void *This, void * ppBlendState, void * BlendFactor, void * pSampleMask) {
    giving("ID3D11DeviceContext::OMGetBlendState");
    VALUE("This", note_object(This));
    ROOM("BlendFactor", BlendFactor, 4);
    ((const ID3D11DeviceContextVtbl *)of_the_glue(This))->OMGetBlendState(This, ppBlendState, BlendFactor, pSampleMask);
    handing_out("ID3D11DeviceContext::OMGetBlendState");
    ONE("ppBlendState", ppBlendState, note_object(((void *const *)ppBlendState)[0]));
    ADOPT(ppBlendState, 1, &IID_ID3D11BlendState);
    EACH("BlendFactor", BlendFactor, 4, note_float(((const float *)BlendFactor)[at]));
    ONE("pSampleMask", pSampleMask, note_unsigned(((const uint32_t *)pSampleMask)[0]));
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext_OMGetDepthStencilState(void *This, void * ppDepthStencilState, void * pStencilRef) {
    giving("ID3D11DeviceContext::OMGetDepthStencilState");
    VALUE("This", note_object(This));
    ((const ID3D11DeviceContextVtbl *)of_the_glue(This))->OMGetDepthStencilState(This, ppDepthStencilState, pStencilRef);
    handing_out("ID3D11DeviceContext::OMGetDepthStencilState");
    ONE("ppDepthStencilState", ppDepthStencilState, note_object(((void *const *)ppDepthStencilState)[0]));
    ADOPT(ppDepthStencilState, 1, &IID_ID3D11DepthStencilState);
    ONE("pStencilRef", pStencilRef, note_unsigned(((const uint32_t *)pStencilRef)[0]));
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext_SOGetTargets(void *This, uint32_t NumBuffers, void * ppSOTargets) {
    giving("ID3D11DeviceContext::SOGetTargets");
    VALUE("This", note_object(This));
    VALUE("NumBuffers", note_unsigned(NumBuffers));
    ROOM("ppSOTargets", ppSOTargets, NumBuffers);
    ((const ID3D11DeviceContextVtbl *)of_the_glue(This))->SOGetTargets(This, NumBuffers, ppSOTargets);
    handing_out("ID3D11DeviceContext::SOGetTargets");
    EACH("ppSOTargets", ppSOTargets, NumBuffers, note_object(((void *const *)ppSOTargets)[at]));
    ADOPT(ppSOTargets, NumBuffers, &IID_ID3D11Buffer);
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext_RSGetState(void *This, void * ppRasterizerState) {
    giving("ID3D11DeviceContext::RSGetState");
    VALUE("This", note_object(This));
    ((const ID3D11DeviceContextVtbl *)of_the_glue(This))->RSGetState(This, ppRasterizerState);
    handing_out("ID3D11DeviceContext::RSGetState");
    ONE("ppRasterizerState", ppRasterizerState, note_object(((void *const *)ppRasterizerState)[0]));
    ADOPT(ppRasterizerState, 1, &IID_ID3D11RasterizerState);
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext_RSGetViewports(void *This, void * pNumViewports, void * pViewports) {
    giving("ID3D11DeviceContext::RSGetViewports");
    VALUE("This", note_object(This));
    ONE("pNumViewports", pNumViewports, note_unsigned(((const uint32_t *)pNumViewports)[0]));
    ROOM("pViewports", pViewports, COUNT_AT(pNumViewports));
    ((const ID3D11DeviceContextVtbl *)of_the_glue(This))->RSGetViewports(This, pNumViewports, pViewports);
    handing_out("ID3D11DeviceContext::RSGetViewports");
    ONE("pNumViewports", pNumViewports, note_unsigned(((const uint32_t *)pNumViewports)[0]));
    EACH("pViewports", pViewports, COUNT_AT(pNumViewports), read_D3D11_VIEWPORT(&((const D3D11_VIEWPORT *)pViewports)[at]));
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext_RSGetScissorRects(void *This, void * pNumRects, void * pRects) {
    giving("ID3D11DeviceContext::RSGetScissorRects");
    VALUE("This", note_object(This));
    ONE("pNumRects", pNumRects, note_unsigned(((const uint32_t *)pNumRects)[0]));
    ROOM("pRects", pRects, COUNT_AT(pNumRects));
    ((const ID3D11DeviceContextVtbl *)of_the_glue(This))->RSGetScissorRects(This, pNumRects, pRects);
    handing_out("ID3D11DeviceContext::RSGetScissorRects");
    ONE("pNumRects", pNumRects, note_unsigned(((const uint32_t *)pNumRects)[0]));
    EACH("pRects", pRects, COUNT_AT(pNumRects), read_RECT(&((const RECT *)pRects)[at]));
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext_HSGetShaderResources(void *This, uint32_t StartSlot, uint32_t NumViews, void * ppShaderResourceViews) {
    giving("ID3D11DeviceContext::HSGetShaderResources");
    VALUE("This", note_object(This));
    VALUE("StartSlot", note_unsigned(StartSlot));
    VALUE("NumViews", note_unsigned(NumViews));
    ROOM("ppShaderResourceViews", ppShaderResourceViews, NumViews);
    ((const ID3D11DeviceContextVtbl *)of_the_glue(This))->HSGetShaderResources(This, StartSlot, NumViews, ppShaderResourceViews);
    handing_out("ID3D11DeviceContext::HSGetShaderResources");
    EACH("ppShaderResourceViews", ppShaderResourceViews, NumViews, note_object(((void *const *)ppShaderResourceViews)[at]));
    ADOPT(ppShaderResourceViews, NumViews, &IID_ID3D11ShaderResourceView);
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext_HSGetShader(void *This, void * ppHullShader, void * ppClassInstances, void * pNumClassInstances) {
    giving("ID3D11DeviceContext::HSGetShader");
    VALUE("This", note_object(This));
    ROOM("ppClassInstances", ppClassInstances, COUNT_AT(pNumClassInstances));
    ONE("pNumClassInstances", pNumClassInstances, note_unsigned(((const uint32_t *)pNumClassInstances)[0]));
    ((const ID3D11DeviceContextVtbl *)of_the_glue(This))->HSGetShader(This, ppHullShader, ppClassInstances, pNumClassInstances);
    handing_out("ID3D11DeviceContext::HSGetShader");
    ONE("ppHullShader", ppHullShader, note_object(((void *const *)ppHullShader)[0]));
    ADOPT(ppHullShader, 1, &IID_ID3D11HullShader);
    EACH("ppClassInstances", ppClassInstances, COUNT_AT(pNumClassInstances), note_object(((void *const *)ppClassInstances)[at]));
    ADOPT(ppClassInstances, COUNT_AT(pNumClassInstances), &IID_ID3D11ClassInstance);
    ONE("pNumClassInstances", pNumClassInstances, note_unsigned(((const uint32_t *)pNumClassInstances)[0]));
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext_HSGetSamplers(void *This, uint32_t StartSlot, uint32_t NumSamplers, void * ppSamplers) {
    giving("ID3D11DeviceContext::HSGetSamplers");
    VALUE("This", note_object(This));
    VALUE("StartSlot", note_unsigned(StartSlot));
    VALUE("NumSamplers", note_unsigned(NumSamplers));
    ROOM("ppSamplers", ppSamplers, NumSamplers);
    ((const ID3D11DeviceContextVtbl *)of_the_glue(This))->HSGetSamplers(This, StartSlot, NumSamplers, ppSamplers);
    handing_out("ID3D11DeviceContext::HSGetSamplers");
    EACH("ppSamplers", ppSamplers, NumSamplers, note_object(((void *const *)ppSamplers)[at]));
    ADOPT(ppSamplers, NumSamplers, &IID_ID3D11SamplerState);
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext_HSGetConstantBuffers(void *This, uint32_t StartSlot, uint32_t NumBuffers, void * ppConstantBuffers) {
    giving("ID3D11DeviceContext::HSGetConstantBuffers");
    VALUE("This", note_object(This));
    VALUE("StartSlot", note_unsigned(StartSlot));
    VALUE("NumBuffers", note_unsigned(NumBuffers));
    ROOM("ppConstantBuffers", ppConstantBuffers, NumBuffers);
    ((const ID3D11DeviceContextVtbl *)of_the_glue(This))->HSGetConstantBuffers(This, StartSlot, NumBuffers, ppConstantBuffers);
    handing_out("ID3D11DeviceContext::HSGetConstantBuffers");
    EACH("ppConstantBuffers", ppConstantBuffers, NumBuffers, note_object(((void *const *)ppConstantBuffers)[at]));
    ADOPT(ppConstantBuffers, NumBuffers, &IID_ID3D11Buffer);
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext_DSGetShaderResources(void *This, uint32_t StartSlot, uint32_t NumViews, void * ppShaderResourceViews) {
    giving("ID3D11DeviceContext::DSGetShaderResources");
    VALUE("This", note_object(This));
    VALUE("StartSlot", note_unsigned(StartSlot));
    VALUE("NumViews", note_unsigned(NumViews));
    ROOM("ppShaderResourceViews", ppShaderResourceViews, NumViews);
    ((const ID3D11DeviceContextVtbl *)of_the_glue(This))->DSGetShaderResources(This, StartSlot, NumViews, ppShaderResourceViews);
    handing_out("ID3D11DeviceContext::DSGetShaderResources");
    EACH("ppShaderResourceViews", ppShaderResourceViews, NumViews, note_object(((void *const *)ppShaderResourceViews)[at]));
    ADOPT(ppShaderResourceViews, NumViews, &IID_ID3D11ShaderResourceView);
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext_DSGetShader(void *This, void * ppDomainShader, void * ppClassInstances, void * pNumClassInstances) {
    giving("ID3D11DeviceContext::DSGetShader");
    VALUE("This", note_object(This));
    ROOM("ppClassInstances", ppClassInstances, COUNT_AT(pNumClassInstances));
    ONE("pNumClassInstances", pNumClassInstances, note_unsigned(((const uint32_t *)pNumClassInstances)[0]));
    ((const ID3D11DeviceContextVtbl *)of_the_glue(This))->DSGetShader(This, ppDomainShader, ppClassInstances, pNumClassInstances);
    handing_out("ID3D11DeviceContext::DSGetShader");
    ONE("ppDomainShader", ppDomainShader, note_object(((void *const *)ppDomainShader)[0]));
    ADOPT(ppDomainShader, 1, &IID_ID3D11DomainShader);
    EACH("ppClassInstances", ppClassInstances, COUNT_AT(pNumClassInstances), note_object(((void *const *)ppClassInstances)[at]));
    ADOPT(ppClassInstances, COUNT_AT(pNumClassInstances), &IID_ID3D11ClassInstance);
    ONE("pNumClassInstances", pNumClassInstances, note_unsigned(((const uint32_t *)pNumClassInstances)[0]));
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext_DSGetSamplers(void *This, uint32_t StartSlot, uint32_t NumSamplers, void * ppSamplers) {
    giving("ID3D11DeviceContext::DSGetSamplers");
    VALUE("This", note_object(This));
    VALUE("StartSlot", note_unsigned(StartSlot));
    VALUE("NumSamplers", note_unsigned(NumSamplers));
    ROOM("ppSamplers", ppSamplers, NumSamplers);
    ((const ID3D11DeviceContextVtbl *)of_the_glue(This))->DSGetSamplers(This, StartSlot, NumSamplers, ppSamplers);
    handing_out("ID3D11DeviceContext::DSGetSamplers");
    EACH("ppSamplers", ppSamplers, NumSamplers, note_object(((void *const *)ppSamplers)[at]));
    ADOPT(ppSamplers, NumSamplers, &IID_ID3D11SamplerState);
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext_DSGetConstantBuffers(void *This, uint32_t StartSlot, uint32_t NumBuffers, void * ppConstantBuffers) {
    giving("ID3D11DeviceContext::DSGetConstantBuffers");
    VALUE("This", note_object(This));
    VALUE("StartSlot", note_unsigned(StartSlot));
    VALUE("NumBuffers", note_unsigned(NumBuffers));
    ROOM("ppConstantBuffers", ppConstantBuffers, NumBuffers);
    ((const ID3D11DeviceContextVtbl *)of_the_glue(This))->DSGetConstantBuffers(This, StartSlot, NumBuffers, ppConstantBuffers);
    handing_out("ID3D11DeviceContext::DSGetConstantBuffers");
    EACH("ppConstantBuffers", ppConstantBuffers, NumBuffers, note_object(((void *const *)ppConstantBuffers)[at]));
    ADOPT(ppConstantBuffers, NumBuffers, &IID_ID3D11Buffer);
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext_CSGetShaderResources(void *This, uint32_t StartSlot, uint32_t NumViews, void * ppShaderResourceViews) {
    giving("ID3D11DeviceContext::CSGetShaderResources");
    VALUE("This", note_object(This));
    VALUE("StartSlot", note_unsigned(StartSlot));
    VALUE("NumViews", note_unsigned(NumViews));
    ROOM("ppShaderResourceViews", ppShaderResourceViews, NumViews);
    ((const ID3D11DeviceContextVtbl *)of_the_glue(This))->CSGetShaderResources(This, StartSlot, NumViews, ppShaderResourceViews);
    handing_out("ID3D11DeviceContext::CSGetShaderResources");
    EACH("ppShaderResourceViews", ppShaderResourceViews, NumViews, note_object(((void *const *)ppShaderResourceViews)[at]));
    ADOPT(ppShaderResourceViews, NumViews, &IID_ID3D11ShaderResourceView);
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext_CSGetUnorderedAccessViews(void *This, uint32_t StartSlot, uint32_t NumUAVs, void * ppUnorderedAccessViews) {
    giving("ID3D11DeviceContext::CSGetUnorderedAccessViews");
    VALUE("This", note_object(This));
    VALUE("StartSlot", note_unsigned(StartSlot));
    VALUE("NumUAVs", note_unsigned(NumUAVs));
    ROOM("ppUnorderedAccessViews", ppUnorderedAccessViews, NumUAVs);
    ((const ID3D11DeviceContextVtbl *)of_the_glue(This))->CSGetUnorderedAccessViews(This, StartSlot, NumUAVs, ppUnorderedAccessViews);
    handing_out("ID3D11DeviceContext::CSGetUnorderedAccessViews");
    EACH("ppUnorderedAccessViews", ppUnorderedAccessViews, NumUAVs, note_object(((void *const *)ppUnorderedAccessViews)[at]));
    ADOPT(ppUnorderedAccessViews, NumUAVs, &IID_ID3D11UnorderedAccessView);
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext_CSGetShader(void *This, void * ppComputeShader, void * ppClassInstances, void * pNumClassInstances) {
    giving("ID3D11DeviceContext::CSGetShader");
    VALUE("This", note_object(This));
    ROOM("ppClassInstances", ppClassInstances, COUNT_AT(pNumClassInstances));
    ONE("pNumClassInstances", pNumClassInstances, note_unsigned(((const uint32_t *)pNumClassInstances)[0]));
    ((const ID3D11DeviceContextVtbl *)of_the_glue(This))->CSGetShader(This, ppComputeShader, ppClassInstances, pNumClassInstances);
    handing_out("ID3D11DeviceContext::CSGetShader");
    ONE("ppComputeShader", ppComputeShader, note_object(((void *const *)ppComputeShader)[0]));
    ADOPT(ppComputeShader, 1, &IID_ID3D11ComputeShader);
    EACH("ppClassInstances", ppClassInstances, COUNT_AT(pNumClassInstances), note_object(((void *const *)ppClassInstances)[at]));
    ADOPT(ppClassInstances, COUNT_AT(pNumClassInstances), &IID_ID3D11ClassInstance);
    ONE("pNumClassInstances", pNumClassInstances, note_unsigned(((const uint32_t *)pNumClassInstances)[0]));
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext_CSGetSamplers(void *This, uint32_t StartSlot, uint32_t NumSamplers, void * ppSamplers) {
    giving("ID3D11DeviceContext::CSGetSamplers");
    VALUE("This", note_object(This));
    VALUE("StartSlot", note_unsigned(StartSlot));
    VALUE("NumSamplers", note_unsigned(NumSamplers));
    ROOM("ppSamplers", ppSamplers, NumSamplers);
    ((const ID3D11DeviceContextVtbl *)of_the_glue(This))->CSGetSamplers(This, StartSlot, NumSamplers, ppSamplers);
    handing_out("ID3D11DeviceContext::CSGetSamplers");
    EACH("ppSamplers", ppSamplers, NumSamplers, note_object(((void *const *)ppSamplers)[at]));
    ADOPT(ppSamplers, NumSamplers, &IID_ID3D11SamplerState);
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext_CSGetConstantBuffers(void *This, uint32_t StartSlot, uint32_t NumBuffers, void * ppConstantBuffers) {
    giving("ID3D11DeviceContext::CSGetConstantBuffers");
    VALUE("This", note_object(This));
    VALUE("StartSlot", note_unsigned(StartSlot));
    VALUE("NumBuffers", note_unsigned(NumBuffers));
    ROOM("ppConstantBuffers", ppConstantBuffers, NumBuffers);
    ((const ID3D11DeviceContextVtbl *)of_the_glue(This))->CSGetConstantBuffers(This, StartSlot, NumBuffers, ppConstantBuffers);
    handing_out("ID3D11DeviceContext::CSGetConstantBuffers");
    EACH("ppConstantBuffers", ppConstantBuffers, NumBuffers, note_object(((void *const *)ppConstantBuffers)[at]));
    ADOPT(ppConstantBuffers, NumBuffers, &IID_ID3D11Buffer);
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext_ClearState(void *This) {
    giving("ID3D11DeviceContext::ClearState");
    VALUE("This", note_object(This));
    ((const ID3D11DeviceContextVtbl *)of_the_glue(This))->ClearState(This);
    handing_out("ID3D11DeviceContext::ClearState");
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext_Flush(void *This) {
    giving("ID3D11DeviceContext::Flush");
    VALUE("This", note_object(This));
    ((const ID3D11DeviceContextVtbl *)of_the_glue(This))->Flush(This);
    handing_out("ID3D11DeviceContext::Flush");
}

static int32_t STDMETHODCALLTYPE between_ID3D11DeviceContext_GetType(void *This) {
    giving("ID3D11DeviceContext::GetType");
    VALUE("This", note_object(This));
    int32_t answer = ((const ID3D11DeviceContextVtbl *)of_the_glue(This))->GetType(This);
    handing_out("ID3D11DeviceContext::GetType");
    VALUE("return", note_signed(answer));
    return answer;
}

static uint32_t STDMETHODCALLTYPE between_ID3D11DeviceContext_GetContextFlags(void *This) {
    giving("ID3D11DeviceContext::GetContextFlags");
    VALUE("This", note_object(This));
    uint32_t answer = ((const ID3D11DeviceContextVtbl *)of_the_glue(This))->GetContextFlags(This);
    handing_out("ID3D11DeviceContext::GetContextFlags");
    VALUE("return", note_unsigned(answer));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11DeviceContext_FinishCommandList(void *This, int32_t RestoreDeferredContextState, void * ppCommandList) {
    giving("ID3D11DeviceContext::FinishCommandList");
    VALUE("This", note_object(This));
    VALUE("RestoreDeferredContextState", note_signed(RestoreDeferredContextState));
    int32_t answer = ((const ID3D11DeviceContextVtbl *)of_the_glue(This))->FinishCommandList(This, RestoreDeferredContextState, ppCommandList);
    handing_out("ID3D11DeviceContext::FinishCommandList");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("ppCommandList", ppCommandList, note_object(((void *const *)ppCommandList)[0]));
    ADOPT(ppCommandList, 1, &IID_ID3D11CommandList);
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11Fence_CreateSharedHandle(void *This, void * pAttributes, uint32_t dwAccess, void * lpName, void * pHandle) {
    giving("ID3D11Fence::CreateSharedHandle");
    VALUE("This", note_object(This));
    ONE("pAttributes", pAttributes, read_SECURITY_ATTRIBUTES(&((const SECURITY_ATTRIBUTES *)pAttributes)[0]));
    VALUE("dwAccess", note_unsigned(dwAccess));
    VALUE("lpName", note_units(lpName));
    int32_t answer = ((const ID3D11FenceVtbl *)of_the_glue(This))->CreateSharedHandle(This, pAttributes, dwAccess, lpName, pHandle);
    handing_out("ID3D11Fence::CreateSharedHandle");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("pHandle", pHandle, note_unsigned((uintptr_t)((void *const *)pHandle)[0]));
    return answer;
}

static uint64_t STDMETHODCALLTYPE between_ID3D11Fence_GetCompletedValue(void *This) {
    giving("ID3D11Fence::GetCompletedValue");
    VALUE("This", note_object(This));
    uint64_t answer = ((const ID3D11FenceVtbl *)of_the_glue(This))->GetCompletedValue(This);
    handing_out("ID3D11Fence::GetCompletedValue");
    VALUE("return", note_unsigned(answer));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11Fence_SetEventOnCompletion(void *This, uint64_t Value, void * hEvent) {
    giving("ID3D11Fence::SetEventOnCompletion");
    VALUE("This", note_object(This));
    VALUE("Value", note_unsigned(Value));
    VALUE("hEvent", note_unsigned((uintptr_t)hEvent));
    int32_t answer = ((const ID3D11FenceVtbl *)of_the_glue(This))->SetEventOnCompletion(This, Value, hEvent);
    handing_out("ID3D11Fence::SetEventOnCompletion");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static void STDMETHODCALLTYPE between_ID3D11RasterizerState_GetDesc(void *This, void * pDesc) {
    giving("ID3D11RasterizerState::GetDesc");
    VALUE("This", note_object(This));
    ((const ID3D11RasterizerStateVtbl *)of_the_glue(This))->GetDesc(This, pDesc);
    handing_out("ID3D11RasterizerState::GetDesc");
    ONE("pDesc", pDesc, read_D3D11_RASTERIZER_DESC(&((const D3D11_RASTERIZER_DESC *)pDesc)[0]));
}

static void STDMETHODCALLTYPE between_ID3D11Resource_GetType(void *This, void * pResourceDimension) {
    giving("ID3D11Resource::GetType");
    VALUE("This", note_object(This));
    ((const ID3D11ResourceVtbl *)of_the_glue(This))->GetType(This, pResourceDimension);
    handing_out("ID3D11Resource::GetType");
    ONE("pResourceDimension", pResourceDimension, note_signed(((const int32_t *)pResourceDimension)[0]));
}

static void STDMETHODCALLTYPE between_ID3D11Resource_SetEvictionPriority(void *This, uint32_t EvictionPriority) {
    giving("ID3D11Resource::SetEvictionPriority");
    VALUE("This", note_object(This));
    VALUE("EvictionPriority", note_unsigned(EvictionPriority));
    ((const ID3D11ResourceVtbl *)of_the_glue(This))->SetEvictionPriority(This, EvictionPriority);
    handing_out("ID3D11Resource::SetEvictionPriority");
}

static uint32_t STDMETHODCALLTYPE between_ID3D11Resource_GetEvictionPriority(void *This) {
    giving("ID3D11Resource::GetEvictionPriority");
    VALUE("This", note_object(This));
    uint32_t answer = ((const ID3D11ResourceVtbl *)of_the_glue(This))->GetEvictionPriority(This);
    handing_out("ID3D11Resource::GetEvictionPriority");
    VALUE("return", note_unsigned(answer));
    return answer;
}

static void STDMETHODCALLTYPE between_ID3D11SamplerState_GetDesc(void *This, void * pDesc) {
    giving("ID3D11SamplerState::GetDesc");
    VALUE("This", note_object(This));
    ((const ID3D11SamplerStateVtbl *)of_the_glue(This))->GetDesc(This, pDesc);
    handing_out("ID3D11SamplerState::GetDesc");
    ONE("pDesc", pDesc, read_D3D11_SAMPLER_DESC(&((const D3D11_SAMPLER_DESC *)pDesc)[0]));
}

static int32_t STDMETHODCALLTYPE between_ID3D11VideoContext_GetDecoderBuffer(void *This, void * pDecoder, int32_t Type, void * pBufferSize, void * ppBuffer) {
    giving("ID3D11VideoContext::GetDecoderBuffer");
    VALUE("This", note_object(This));
    VALUE("pDecoder", note_object(pDecoder));
    VALUE("Type", note_signed(Type));
    int32_t answer = ((const ID3D11VideoContextVtbl *)of_the_glue(This))->GetDecoderBuffer(This, pDecoder, Type, pBufferSize, ppBuffer);
    handing_out("ID3D11VideoContext::GetDecoderBuffer");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("pBufferSize", pBufferSize, note_unsigned(((const uint32_t *)pBufferSize)[0]));
    ONE("ppBuffer", ppBuffer, note_object(((void *const *)ppBuffer)[0]));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11VideoContext_ReleaseDecoderBuffer(void *This, void * pDecoder, int32_t Type) {
    giving("ID3D11VideoContext::ReleaseDecoderBuffer");
    VALUE("This", note_object(This));
    VALUE("pDecoder", note_object(pDecoder));
    VALUE("Type", note_signed(Type));
    int32_t answer = ((const ID3D11VideoContextVtbl *)of_the_glue(This))->ReleaseDecoderBuffer(This, pDecoder, Type);
    handing_out("ID3D11VideoContext::ReleaseDecoderBuffer");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11VideoContext_DecoderBeginFrame(void *This, void * pDecoder, void * pView, uint32_t ContentKeySize, void * pContentKey) {
    giving("ID3D11VideoContext::DecoderBeginFrame");
    VALUE("This", note_object(This));
    VALUE("pDecoder", note_object(pDecoder));
    VALUE("pView", note_object(pView));
    VALUE("ContentKeySize", note_unsigned(ContentKeySize));
    EACH("pContentKey", pContentKey, ContentKeySize, note_unsigned(((const uint8_t *)pContentKey)[at]));
    int32_t answer = ((const ID3D11VideoContextVtbl *)of_the_glue(This))->DecoderBeginFrame(This, pDecoder, pView, ContentKeySize, pContentKey);
    handing_out("ID3D11VideoContext::DecoderBeginFrame");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11VideoContext_DecoderEndFrame(void *This, void * pDecoder) {
    giving("ID3D11VideoContext::DecoderEndFrame");
    VALUE("This", note_object(This));
    VALUE("pDecoder", note_object(pDecoder));
    int32_t answer = ((const ID3D11VideoContextVtbl *)of_the_glue(This))->DecoderEndFrame(This, pDecoder);
    handing_out("ID3D11VideoContext::DecoderEndFrame");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11VideoContext_SubmitDecoderBuffers(void *This, void * pDecoder, uint32_t NumBuffers, void * pBufferDesc) {
    giving("ID3D11VideoContext::SubmitDecoderBuffers");
    VALUE("This", note_object(This));
    VALUE("pDecoder", note_object(pDecoder));
    VALUE("NumBuffers", note_unsigned(NumBuffers));
    EACH("pBufferDesc", pBufferDesc, NumBuffers, read_D3D11_VIDEO_DECODER_BUFFER_DESC(&((const D3D11_VIDEO_DECODER_BUFFER_DESC *)pBufferDesc)[at]));
    int32_t answer = ((const ID3D11VideoContextVtbl *)of_the_glue(This))->SubmitDecoderBuffers(This, pDecoder, NumBuffers, pBufferDesc);
    handing_out("ID3D11VideoContext::SubmitDecoderBuffers");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11VideoContext_DecoderExtension(void *This, void * pDecoder, void * pExtensionData) {
    giving("ID3D11VideoContext::DecoderExtension");
    VALUE("This", note_object(This));
    VALUE("pDecoder", note_object(pDecoder));
    ONE("pExtensionData", pExtensionData, read_D3D11_VIDEO_DECODER_EXTENSION(&((const D3D11_VIDEO_DECODER_EXTENSION *)pExtensionData)[0]));
    int32_t answer = ((const ID3D11VideoContextVtbl *)of_the_glue(This))->DecoderExtension(This, pDecoder, pExtensionData);
    handing_out("ID3D11VideoContext::DecoderExtension");
    VALUE("return", note_signed(answer));
    return answer;
}

static void STDMETHODCALLTYPE between_ID3D11VideoContext_VideoProcessorSetOutputTargetRect(void *This, void * pVideoProcessor, int32_t Enable, void * pRect) {
    giving("ID3D11VideoContext::VideoProcessorSetOutputTargetRect");
    VALUE("This", note_object(This));
    VALUE("pVideoProcessor", note_object(pVideoProcessor));
    VALUE("Enable", note_signed(Enable));
    ONE("pRect", pRect, read_RECT(&((const RECT *)pRect)[0]));
    ((const ID3D11VideoContextVtbl *)of_the_glue(This))->VideoProcessorSetOutputTargetRect(This, pVideoProcessor, Enable, pRect);
    handing_out("ID3D11VideoContext::VideoProcessorSetOutputTargetRect");
}

static void STDMETHODCALLTYPE between_ID3D11VideoContext_VideoProcessorSetOutputBackgroundColor(void *This, void * pVideoProcessor, int32_t YCbCr, void * pColor) {
    giving("ID3D11VideoContext::VideoProcessorSetOutputBackgroundColor");
    VALUE("This", note_object(This));
    VALUE("pVideoProcessor", note_object(pVideoProcessor));
    VALUE("YCbCr", note_signed(YCbCr));
    ONE("pColor", pColor, read_D3D11_VIDEO_COLOR(&((const D3D11_VIDEO_COLOR *)pColor)[0]));
    ((const ID3D11VideoContextVtbl *)of_the_glue(This))->VideoProcessorSetOutputBackgroundColor(This, pVideoProcessor, YCbCr, pColor);
    handing_out("ID3D11VideoContext::VideoProcessorSetOutputBackgroundColor");
}

static void STDMETHODCALLTYPE between_ID3D11VideoContext_VideoProcessorSetOutputColorSpace(void *This, void * pVideoProcessor, void * pColorSpace) {
    giving("ID3D11VideoContext::VideoProcessorSetOutputColorSpace");
    VALUE("This", note_object(This));
    VALUE("pVideoProcessor", note_object(pVideoProcessor));
    ONE("pColorSpace", pColorSpace, read_D3D11_VIDEO_PROCESSOR_COLOR_SPACE(&((const D3D11_VIDEO_PROCESSOR_COLOR_SPACE *)pColorSpace)[0]));
    ((const ID3D11VideoContextVtbl *)of_the_glue(This))->VideoProcessorSetOutputColorSpace(This, pVideoProcessor, pColorSpace);
    handing_out("ID3D11VideoContext::VideoProcessorSetOutputColorSpace");
}

static void STDMETHODCALLTYPE between_ID3D11VideoContext_VideoProcessorSetOutputAlphaFillMode(void *This, void * pVideoProcessor, int32_t AlphaFillMode, uint32_t StreamIndex) {
    giving("ID3D11VideoContext::VideoProcessorSetOutputAlphaFillMode");
    VALUE("This", note_object(This));
    VALUE("pVideoProcessor", note_object(pVideoProcessor));
    VALUE("AlphaFillMode", note_signed(AlphaFillMode));
    VALUE("StreamIndex", note_unsigned(StreamIndex));
    ((const ID3D11VideoContextVtbl *)of_the_glue(This))->VideoProcessorSetOutputAlphaFillMode(This, pVideoProcessor, AlphaFillMode, StreamIndex);
    handing_out("ID3D11VideoContext::VideoProcessorSetOutputAlphaFillMode");
}

static void STDMETHODCALLTYPE between_ID3D11VideoContext_VideoProcessorSetOutputConstriction(void *This, void * pVideoProcessor, int32_t Enable, SIZE Size) {
    giving("ID3D11VideoContext::VideoProcessorSetOutputConstriction");
    VALUE("This", note_object(This));
    VALUE("pVideoProcessor", note_object(pVideoProcessor));
    VALUE("Enable", note_signed(Enable));
    VALUE("Size", read_SIZE(&Size));
    ((const ID3D11VideoContextVtbl *)of_the_glue(This))->VideoProcessorSetOutputConstriction(This, pVideoProcessor, Enable, Size);
    handing_out("ID3D11VideoContext::VideoProcessorSetOutputConstriction");
}

static void STDMETHODCALLTYPE between_ID3D11VideoContext_VideoProcessorSetOutputStereoMode(void *This, void * pVideoProcessor, int32_t Enable) {
    giving("ID3D11VideoContext::VideoProcessorSetOutputStereoMode");
    VALUE("This", note_object(This));
    VALUE("pVideoProcessor", note_object(pVideoProcessor));
    VALUE("Enable", note_signed(Enable));
    ((const ID3D11VideoContextVtbl *)of_the_glue(This))->VideoProcessorSetOutputStereoMode(This, pVideoProcessor, Enable);
    handing_out("ID3D11VideoContext::VideoProcessorSetOutputStereoMode");
}

static int32_t STDMETHODCALLTYPE between_ID3D11VideoContext_VideoProcessorSetOutputExtension(void *This, void * pVideoProcessor, void * pExtensionGuid, uint32_t DataSize, void * pData) {
    giving("ID3D11VideoContext::VideoProcessorSetOutputExtension");
    VALUE("This", note_object(This));
    VALUE("pVideoProcessor", note_object(pVideoProcessor));
    ONE("pExtensionGuid", pExtensionGuid, note_id(&((const GUID *)pExtensionGuid)[0]));
    VALUE("DataSize", note_unsigned(DataSize));
    VALUE("pData", note_memory(pData));
    int32_t answer = ((const ID3D11VideoContextVtbl *)of_the_glue(This))->VideoProcessorSetOutputExtension(This, pVideoProcessor, pExtensionGuid, DataSize, pData);
    handing_out("ID3D11VideoContext::VideoProcessorSetOutputExtension");
    VALUE("return", note_signed(answer));
    return answer;
}

static void STDMETHODCALLTYPE between_ID3D11VideoContext_VideoProcessorGetOutputTargetRect(void *This, void * pVideoProcessor, void * Enabled, void * pRect) {
    giving("ID3D11VideoContext::VideoProcessorGetOutputTargetRect");
    VALUE("This", note_object(This));
    VALUE("pVideoProcessor", note_object(pVideoProcessor));
    ((const ID3D11VideoContextVtbl *)of_the_glue(This))->VideoProcessorGetOutputTargetRect(This, pVideoProcessor, Enabled, pRect);
    handing_out("ID3D11VideoContext::VideoProcessorGetOutputTargetRect");
    ONE("Enabled", Enabled, note_signed(((const int32_t *)Enabled)[0]));
    ONE("pRect", pRect, read_RECT(&((const RECT *)pRect)[0]));
}

static void STDMETHODCALLTYPE between_ID3D11VideoContext_VideoProcessorGetOutputBackgroundColor(void *This, void * pVideoProcessor, void * pYCbCr, void * pColor) {
    giving("ID3D11VideoContext::VideoProcessorGetOutputBackgroundColor");
    VALUE("This", note_object(This));
    VALUE("pVideoProcessor", note_object(pVideoProcessor));
    ((const ID3D11VideoContextVtbl *)of_the_glue(This))->VideoProcessorGetOutputBackgroundColor(This, pVideoProcessor, pYCbCr, pColor);
    handing_out("ID3D11VideoContext::VideoProcessorGetOutputBackgroundColor");
    ONE("pYCbCr", pYCbCr, note_signed(((const int32_t *)pYCbCr)[0]));
    ONE("pColor", pColor, read_D3D11_VIDEO_COLOR(&((const D3D11_VIDEO_COLOR *)pColor)[0]));
}

static void STDMETHODCALLTYPE between_ID3D11VideoContext_VideoProcessorGetOutputColorSpace(void *This, void * pVideoProcessor, void * pColorSpace) {
    giving("ID3D11VideoContext::VideoProcessorGetOutputColorSpace");
    VALUE("This", note_object(This));
    VALUE("pVideoProcessor", note_object(pVideoProcessor));
    ((const ID3D11VideoContextVtbl *)of_the_glue(This))->VideoProcessorGetOutputColorSpace(This, pVideoProcessor, pColorSpace);
    handing_out("ID3D11VideoContext::VideoProcessorGetOutputColorSpace");
    ONE("pColorSpace", pColorSpace, read_D3D11_VIDEO_PROCESSOR_COLOR_SPACE(&((const D3D11_VIDEO_PROCESSOR_COLOR_SPACE *)pColorSpace)[0]));
}

static void STDMETHODCALLTYPE between_ID3D11VideoContext_VideoProcessorGetOutputAlphaFillMode(void *This, void * pVideoProcessor, void * pAlphaFillMode, void * pStreamIndex) {
    giving("ID3D11VideoContext::VideoProcessorGetOutputAlphaFillMode");
    VALUE("This", note_object(This));
    VALUE("pVideoProcessor", note_object(pVideoProcessor));
    ((const ID3D11VideoContextVtbl *)of_the_glue(This))->VideoProcessorGetOutputAlphaFillMode(This, pVideoProcessor, pAlphaFillMode, pStreamIndex);
    handing_out("ID3D11VideoContext::VideoProcessorGetOutputAlphaFillMode");
    ONE("pAlphaFillMode", pAlphaFillMode, note_signed(((const int32_t *)pAlphaFillMode)[0]));
    ONE("pStreamIndex", pStreamIndex, note_unsigned(((const uint32_t *)pStreamIndex)[0]));
}

static void STDMETHODCALLTYPE between_ID3D11VideoContext_VideoProcessorGetOutputConstriction(void *This, void * pVideoProcessor, void * pEnabled, void * pSize) {
    giving("ID3D11VideoContext::VideoProcessorGetOutputConstriction");
    VALUE("This", note_object(This));
    VALUE("pVideoProcessor", note_object(pVideoProcessor));
    ((const ID3D11VideoContextVtbl *)of_the_glue(This))->VideoProcessorGetOutputConstriction(This, pVideoProcessor, pEnabled, pSize);
    handing_out("ID3D11VideoContext::VideoProcessorGetOutputConstriction");
    ONE("pEnabled", pEnabled, note_signed(((const int32_t *)pEnabled)[0]));
    ONE("pSize", pSize, read_SIZE(&((const SIZE *)pSize)[0]));
}

static void STDMETHODCALLTYPE between_ID3D11VideoContext_VideoProcessorGetOutputStereoMode(void *This, void * pVideoProcessor, void * pEnabled) {
    giving("ID3D11VideoContext::VideoProcessorGetOutputStereoMode");
    VALUE("This", note_object(This));
    VALUE("pVideoProcessor", note_object(pVideoProcessor));
    ((const ID3D11VideoContextVtbl *)of_the_glue(This))->VideoProcessorGetOutputStereoMode(This, pVideoProcessor, pEnabled);
    handing_out("ID3D11VideoContext::VideoProcessorGetOutputStereoMode");
    ONE("pEnabled", pEnabled, note_signed(((const int32_t *)pEnabled)[0]));
}

static int32_t STDMETHODCALLTYPE between_ID3D11VideoContext_VideoProcessorGetOutputExtension(void *This, void * pVideoProcessor, void * pExtensionGuid, uint32_t DataSize, void * pData) {
    giving("ID3D11VideoContext::VideoProcessorGetOutputExtension");
    VALUE("This", note_object(This));
    VALUE("pVideoProcessor", note_object(pVideoProcessor));
    ONE("pExtensionGuid", pExtensionGuid, note_id(&((const GUID *)pExtensionGuid)[0]));
    VALUE("DataSize", note_unsigned(DataSize));
    ROOM("pData", pData, DataSize);
    int32_t answer = ((const ID3D11VideoContextVtbl *)of_the_glue(This))->VideoProcessorGetOutputExtension(This, pVideoProcessor, pExtensionGuid, DataSize, pData);
    handing_out("ID3D11VideoContext::VideoProcessorGetOutputExtension");
    VALUE("return", note_signed(answer));
    EACH("pData", pData, DataSize, note_unsigned(((const uint8_t *)pData)[at]));
    return answer;
}

static void STDMETHODCALLTYPE between_ID3D11VideoContext_VideoProcessorSetStreamFrameFormat(void *This, void * pVideoProcessor, uint32_t StreamIndex, int32_t FrameFormat) {
    giving("ID3D11VideoContext::VideoProcessorSetStreamFrameFormat");
    VALUE("This", note_object(This));
    VALUE("pVideoProcessor", note_object(pVideoProcessor));
    VALUE("StreamIndex", note_unsigned(StreamIndex));
    VALUE("FrameFormat", note_signed(FrameFormat));
    ((const ID3D11VideoContextVtbl *)of_the_glue(This))->VideoProcessorSetStreamFrameFormat(This, pVideoProcessor, StreamIndex, FrameFormat);
    handing_out("ID3D11VideoContext::VideoProcessorSetStreamFrameFormat");
}

static void STDMETHODCALLTYPE between_ID3D11VideoContext_VideoProcessorSetStreamColorSpace(void *This, void * pVideoProcessor, uint32_t StreamIndex, void * pColorSpace) {
    giving("ID3D11VideoContext::VideoProcessorSetStreamColorSpace");
    VALUE("This", note_object(This));
    VALUE("pVideoProcessor", note_object(pVideoProcessor));
    VALUE("StreamIndex", note_unsigned(StreamIndex));
    ONE("pColorSpace", pColorSpace, read_D3D11_VIDEO_PROCESSOR_COLOR_SPACE(&((const D3D11_VIDEO_PROCESSOR_COLOR_SPACE *)pColorSpace)[0]));
    ((const ID3D11VideoContextVtbl *)of_the_glue(This))->VideoProcessorSetStreamColorSpace(This, pVideoProcessor, StreamIndex, pColorSpace);
    handing_out("ID3D11VideoContext::VideoProcessorSetStreamColorSpace");
}

static void STDMETHODCALLTYPE between_ID3D11VideoContext_VideoProcessorSetStreamOutputRate(void *This, void * pVideoProcessor, uint32_t StreamIndex, int32_t OutputRate, int32_t RepeatFrame, void * pCustomRate) {
    giving("ID3D11VideoContext::VideoProcessorSetStreamOutputRate");
    VALUE("This", note_object(This));
    VALUE("pVideoProcessor", note_object(pVideoProcessor));
    VALUE("StreamIndex", note_unsigned(StreamIndex));
    VALUE("OutputRate", note_signed(OutputRate));
    VALUE("RepeatFrame", note_signed(RepeatFrame));
    ONE("pCustomRate", pCustomRate, read_DXGI_RATIONAL(&((const DXGI_RATIONAL *)pCustomRate)[0]));
    ((const ID3D11VideoContextVtbl *)of_the_glue(This))->VideoProcessorSetStreamOutputRate(This, pVideoProcessor, StreamIndex, OutputRate, RepeatFrame, pCustomRate);
    handing_out("ID3D11VideoContext::VideoProcessorSetStreamOutputRate");
}

static void STDMETHODCALLTYPE between_ID3D11VideoContext_VideoProcessorSetStreamSourceRect(void *This, void * pVideoProcessor, uint32_t StreamIndex, int32_t Enable, void * pRect) {
    giving("ID3D11VideoContext::VideoProcessorSetStreamSourceRect");
    VALUE("This", note_object(This));
    VALUE("pVideoProcessor", note_object(pVideoProcessor));
    VALUE("StreamIndex", note_unsigned(StreamIndex));
    VALUE("Enable", note_signed(Enable));
    ONE("pRect", pRect, read_RECT(&((const RECT *)pRect)[0]));
    ((const ID3D11VideoContextVtbl *)of_the_glue(This))->VideoProcessorSetStreamSourceRect(This, pVideoProcessor, StreamIndex, Enable, pRect);
    handing_out("ID3D11VideoContext::VideoProcessorSetStreamSourceRect");
}

static void STDMETHODCALLTYPE between_ID3D11VideoContext_VideoProcessorSetStreamDestRect(void *This, void * pVideoProcessor, uint32_t StreamIndex, int32_t Enable, void * pRect) {
    giving("ID3D11VideoContext::VideoProcessorSetStreamDestRect");
    VALUE("This", note_object(This));
    VALUE("pVideoProcessor", note_object(pVideoProcessor));
    VALUE("StreamIndex", note_unsigned(StreamIndex));
    VALUE("Enable", note_signed(Enable));
    ONE("pRect", pRect, read_RECT(&((const RECT *)pRect)[0]));
    ((const ID3D11VideoContextVtbl *)of_the_glue(This))->VideoProcessorSetStreamDestRect(This, pVideoProcessor, StreamIndex, Enable, pRect);
    handing_out("ID3D11VideoContext::VideoProcessorSetStreamDestRect");
}

static void STDMETHODCALLTYPE between_ID3D11VideoContext_VideoProcessorSetStreamAlpha(void *This, void * pVideoProcessor, uint32_t StreamIndex, int32_t Enable, float Alpha) {
    giving("ID3D11VideoContext::VideoProcessorSetStreamAlpha");
    VALUE("This", note_object(This));
    VALUE("pVideoProcessor", note_object(pVideoProcessor));
    VALUE("StreamIndex", note_unsigned(StreamIndex));
    VALUE("Enable", note_signed(Enable));
    VALUE("Alpha", note_float(Alpha));
    ((const ID3D11VideoContextVtbl *)of_the_glue(This))->VideoProcessorSetStreamAlpha(This, pVideoProcessor, StreamIndex, Enable, Alpha);
    handing_out("ID3D11VideoContext::VideoProcessorSetStreamAlpha");
}

static void STDMETHODCALLTYPE between_ID3D11VideoContext_VideoProcessorSetStreamPalette(void *This, void * pVideoProcessor, uint32_t StreamIndex, uint32_t Count, void * pEntries) {
    giving("ID3D11VideoContext::VideoProcessorSetStreamPalette");
    VALUE("This", note_object(This));
    VALUE("pVideoProcessor", note_object(pVideoProcessor));
    VALUE("StreamIndex", note_unsigned(StreamIndex));
    VALUE("Count", note_unsigned(Count));
    EACH("pEntries", pEntries, Count, note_unsigned(((const uint32_t *)pEntries)[at]));
    ((const ID3D11VideoContextVtbl *)of_the_glue(This))->VideoProcessorSetStreamPalette(This, pVideoProcessor, StreamIndex, Count, pEntries);
    handing_out("ID3D11VideoContext::VideoProcessorSetStreamPalette");
}

static void STDMETHODCALLTYPE between_ID3D11VideoContext_VideoProcessorSetStreamPixelAspectRatio(void *This, void * pVideoProcessor, uint32_t StreamIndex, int32_t Enable, void * pSourceAspectRatio, void * pDestinationAspectRatio) {
    giving("ID3D11VideoContext::VideoProcessorSetStreamPixelAspectRatio");
    VALUE("This", note_object(This));
    VALUE("pVideoProcessor", note_object(pVideoProcessor));
    VALUE("StreamIndex", note_unsigned(StreamIndex));
    VALUE("Enable", note_signed(Enable));
    ONE("pSourceAspectRatio", pSourceAspectRatio, read_DXGI_RATIONAL(&((const DXGI_RATIONAL *)pSourceAspectRatio)[0]));
    ONE("pDestinationAspectRatio", pDestinationAspectRatio, read_DXGI_RATIONAL(&((const DXGI_RATIONAL *)pDestinationAspectRatio)[0]));
    ((const ID3D11VideoContextVtbl *)of_the_glue(This))->VideoProcessorSetStreamPixelAspectRatio(This, pVideoProcessor, StreamIndex, Enable, pSourceAspectRatio, pDestinationAspectRatio);
    handing_out("ID3D11VideoContext::VideoProcessorSetStreamPixelAspectRatio");
}

static void STDMETHODCALLTYPE between_ID3D11VideoContext_VideoProcessorSetStreamLumaKey(void *This, void * pVideoProcessor, uint32_t StreamIndex, int32_t Enable, float Lower, float Upper) {
    giving("ID3D11VideoContext::VideoProcessorSetStreamLumaKey");
    VALUE("This", note_object(This));
    VALUE("pVideoProcessor", note_object(pVideoProcessor));
    VALUE("StreamIndex", note_unsigned(StreamIndex));
    VALUE("Enable", note_signed(Enable));
    VALUE("Lower", note_float(Lower));
    VALUE("Upper", note_float(Upper));
    ((const ID3D11VideoContextVtbl *)of_the_glue(This))->VideoProcessorSetStreamLumaKey(This, pVideoProcessor, StreamIndex, Enable, Lower, Upper);
    handing_out("ID3D11VideoContext::VideoProcessorSetStreamLumaKey");
}

static void STDMETHODCALLTYPE between_ID3D11VideoContext_VideoProcessorSetStreamStereoFormat(void *This, void * pVideoProcessor, uint32_t StreamIndex, int32_t Enable, int32_t Format, int32_t LeftViewFrame0, int32_t BaseViewFrame0, int32_t FlipMode, int32_t MonoOffset) {
    giving("ID3D11VideoContext::VideoProcessorSetStreamStereoFormat");
    VALUE("This", note_object(This));
    VALUE("pVideoProcessor", note_object(pVideoProcessor));
    VALUE("StreamIndex", note_unsigned(StreamIndex));
    VALUE("Enable", note_signed(Enable));
    VALUE("Format", note_signed(Format));
    VALUE("LeftViewFrame0", note_signed(LeftViewFrame0));
    VALUE("BaseViewFrame0", note_signed(BaseViewFrame0));
    VALUE("FlipMode", note_signed(FlipMode));
    VALUE("MonoOffset", note_signed(MonoOffset));
    ((const ID3D11VideoContextVtbl *)of_the_glue(This))->VideoProcessorSetStreamStereoFormat(This, pVideoProcessor, StreamIndex, Enable, Format, LeftViewFrame0, BaseViewFrame0, FlipMode, MonoOffset);
    handing_out("ID3D11VideoContext::VideoProcessorSetStreamStereoFormat");
}

static void STDMETHODCALLTYPE between_ID3D11VideoContext_VideoProcessorSetStreamAutoProcessingMode(void *This, void * pVideoProcessor, uint32_t StreamIndex, int32_t Enable) {
    giving("ID3D11VideoContext::VideoProcessorSetStreamAutoProcessingMode");
    VALUE("This", note_object(This));
    VALUE("pVideoProcessor", note_object(pVideoProcessor));
    VALUE("StreamIndex", note_unsigned(StreamIndex));
    VALUE("Enable", note_signed(Enable));
    ((const ID3D11VideoContextVtbl *)of_the_glue(This))->VideoProcessorSetStreamAutoProcessingMode(This, pVideoProcessor, StreamIndex, Enable);
    handing_out("ID3D11VideoContext::VideoProcessorSetStreamAutoProcessingMode");
}

static void STDMETHODCALLTYPE between_ID3D11VideoContext_VideoProcessorSetStreamFilter(void *This, void * pVideoProcessor, uint32_t StreamIndex, int32_t Filter, int32_t Enable, int32_t Level) {
    giving("ID3D11VideoContext::VideoProcessorSetStreamFilter");
    VALUE("This", note_object(This));
    VALUE("pVideoProcessor", note_object(pVideoProcessor));
    VALUE("StreamIndex", note_unsigned(StreamIndex));
    VALUE("Filter", note_signed(Filter));
    VALUE("Enable", note_signed(Enable));
    VALUE("Level", note_signed(Level));
    ((const ID3D11VideoContextVtbl *)of_the_glue(This))->VideoProcessorSetStreamFilter(This, pVideoProcessor, StreamIndex, Filter, Enable, Level);
    handing_out("ID3D11VideoContext::VideoProcessorSetStreamFilter");
}

static int32_t STDMETHODCALLTYPE between_ID3D11VideoContext_VideoProcessorSetStreamExtension(void *This, void * pVideoProcessor, uint32_t StreamIndex, void * pExtensionGuid, uint32_t DataSize, void * pData) {
    giving("ID3D11VideoContext::VideoProcessorSetStreamExtension");
    VALUE("This", note_object(This));
    VALUE("pVideoProcessor", note_object(pVideoProcessor));
    VALUE("StreamIndex", note_unsigned(StreamIndex));
    ONE("pExtensionGuid", pExtensionGuid, note_id(&((const GUID *)pExtensionGuid)[0]));
    VALUE("DataSize", note_unsigned(DataSize));
    VALUE("pData", note_memory(pData));
    int32_t answer = ((const ID3D11VideoContextVtbl *)of_the_glue(This))->VideoProcessorSetStreamExtension(This, pVideoProcessor, StreamIndex, pExtensionGuid, DataSize, pData);
    handing_out("ID3D11VideoContext::VideoProcessorSetStreamExtension");
    VALUE("return", note_signed(answer));
    return answer;
}

static void STDMETHODCALLTYPE between_ID3D11VideoContext_VideoProcessorGetStreamFrameFormat(void *This, void * pVideoProcessor, uint32_t StreamIndex, void * pFrameFormat) {
    giving("ID3D11VideoContext::VideoProcessorGetStreamFrameFormat");
    VALUE("This", note_object(This));
    VALUE("pVideoProcessor", note_object(pVideoProcessor));
    VALUE("StreamIndex", note_unsigned(StreamIndex));
    ((const ID3D11VideoContextVtbl *)of_the_glue(This))->VideoProcessorGetStreamFrameFormat(This, pVideoProcessor, StreamIndex, pFrameFormat);
    handing_out("ID3D11VideoContext::VideoProcessorGetStreamFrameFormat");
    ONE("pFrameFormat", pFrameFormat, note_signed(((const int32_t *)pFrameFormat)[0]));
}

static void STDMETHODCALLTYPE between_ID3D11VideoContext_VideoProcessorGetStreamColorSpace(void *This, void * pVideoProcessor, uint32_t StreamIndex, void * pColorSpace) {
    giving("ID3D11VideoContext::VideoProcessorGetStreamColorSpace");
    VALUE("This", note_object(This));
    VALUE("pVideoProcessor", note_object(pVideoProcessor));
    VALUE("StreamIndex", note_unsigned(StreamIndex));
    ((const ID3D11VideoContextVtbl *)of_the_glue(This))->VideoProcessorGetStreamColorSpace(This, pVideoProcessor, StreamIndex, pColorSpace);
    handing_out("ID3D11VideoContext::VideoProcessorGetStreamColorSpace");
    ONE("pColorSpace", pColorSpace, read_D3D11_VIDEO_PROCESSOR_COLOR_SPACE(&((const D3D11_VIDEO_PROCESSOR_COLOR_SPACE *)pColorSpace)[0]));
}

static void STDMETHODCALLTYPE between_ID3D11VideoContext_VideoProcessorGetStreamOutputRate(void *This, void * pVideoProcessor, uint32_t StreamIndex, void * pOutputRate, void * pRepeatFrame, void * pCustomRate) {
    giving("ID3D11VideoContext::VideoProcessorGetStreamOutputRate");
    VALUE("This", note_object(This));
    VALUE("pVideoProcessor", note_object(pVideoProcessor));
    VALUE("StreamIndex", note_unsigned(StreamIndex));
    ((const ID3D11VideoContextVtbl *)of_the_glue(This))->VideoProcessorGetStreamOutputRate(This, pVideoProcessor, StreamIndex, pOutputRate, pRepeatFrame, pCustomRate);
    handing_out("ID3D11VideoContext::VideoProcessorGetStreamOutputRate");
    ONE("pOutputRate", pOutputRate, note_signed(((const int32_t *)pOutputRate)[0]));
    ONE("pRepeatFrame", pRepeatFrame, note_signed(((const int32_t *)pRepeatFrame)[0]));
    ONE("pCustomRate", pCustomRate, read_DXGI_RATIONAL(&((const DXGI_RATIONAL *)pCustomRate)[0]));
}

static void STDMETHODCALLTYPE between_ID3D11VideoContext_VideoProcessorGetStreamSourceRect(void *This, void * pVideoProcessor, uint32_t StreamIndex, void * pEnabled, void * pRect) {
    giving("ID3D11VideoContext::VideoProcessorGetStreamSourceRect");
    VALUE("This", note_object(This));
    VALUE("pVideoProcessor", note_object(pVideoProcessor));
    VALUE("StreamIndex", note_unsigned(StreamIndex));
    ((const ID3D11VideoContextVtbl *)of_the_glue(This))->VideoProcessorGetStreamSourceRect(This, pVideoProcessor, StreamIndex, pEnabled, pRect);
    handing_out("ID3D11VideoContext::VideoProcessorGetStreamSourceRect");
    ONE("pEnabled", pEnabled, note_signed(((const int32_t *)pEnabled)[0]));
    ONE("pRect", pRect, read_RECT(&((const RECT *)pRect)[0]));
}

static void STDMETHODCALLTYPE between_ID3D11VideoContext_VideoProcessorGetStreamDestRect(void *This, void * pVideoProcessor, uint32_t StreamIndex, void * pEnabled, void * pRect) {
    giving("ID3D11VideoContext::VideoProcessorGetStreamDestRect");
    VALUE("This", note_object(This));
    VALUE("pVideoProcessor", note_object(pVideoProcessor));
    VALUE("StreamIndex", note_unsigned(StreamIndex));
    ((const ID3D11VideoContextVtbl *)of_the_glue(This))->VideoProcessorGetStreamDestRect(This, pVideoProcessor, StreamIndex, pEnabled, pRect);
    handing_out("ID3D11VideoContext::VideoProcessorGetStreamDestRect");
    ONE("pEnabled", pEnabled, note_signed(((const int32_t *)pEnabled)[0]));
    ONE("pRect", pRect, read_RECT(&((const RECT *)pRect)[0]));
}

static void STDMETHODCALLTYPE between_ID3D11VideoContext_VideoProcessorGetStreamAlpha(void *This, void * pVideoProcessor, uint32_t StreamIndex, void * pEnabled, void * pAlpha) {
    giving("ID3D11VideoContext::VideoProcessorGetStreamAlpha");
    VALUE("This", note_object(This));
    VALUE("pVideoProcessor", note_object(pVideoProcessor));
    VALUE("StreamIndex", note_unsigned(StreamIndex));
    ((const ID3D11VideoContextVtbl *)of_the_glue(This))->VideoProcessorGetStreamAlpha(This, pVideoProcessor, StreamIndex, pEnabled, pAlpha);
    handing_out("ID3D11VideoContext::VideoProcessorGetStreamAlpha");
    ONE("pEnabled", pEnabled, note_signed(((const int32_t *)pEnabled)[0]));
    ONE("pAlpha", pAlpha, note_float(((const float *)pAlpha)[0]));
}

static void STDMETHODCALLTYPE between_ID3D11VideoContext_VideoProcessorGetStreamPalette(void *This, void * pVideoProcessor, uint32_t StreamIndex, uint32_t Count, void * pEntries) {
    giving("ID3D11VideoContext::VideoProcessorGetStreamPalette");
    VALUE("This", note_object(This));
    VALUE("pVideoProcessor", note_object(pVideoProcessor));
    VALUE("StreamIndex", note_unsigned(StreamIndex));
    VALUE("Count", note_unsigned(Count));
    ROOM("pEntries", pEntries, Count);
    ((const ID3D11VideoContextVtbl *)of_the_glue(This))->VideoProcessorGetStreamPalette(This, pVideoProcessor, StreamIndex, Count, pEntries);
    handing_out("ID3D11VideoContext::VideoProcessorGetStreamPalette");
    EACH("pEntries", pEntries, Count, note_unsigned(((const uint32_t *)pEntries)[at]));
}

static void STDMETHODCALLTYPE between_ID3D11VideoContext_VideoProcessorGetStreamPixelAspectRatio(void *This, void * pVideoProcessor, uint32_t StreamIndex, void * pEnabled, void * pSourceAspectRatio, void * pDestinationAspectRatio) {
    giving("ID3D11VideoContext::VideoProcessorGetStreamPixelAspectRatio");
    VALUE("This", note_object(This));
    VALUE("pVideoProcessor", note_object(pVideoProcessor));
    VALUE("StreamIndex", note_unsigned(StreamIndex));
    ((const ID3D11VideoContextVtbl *)of_the_glue(This))->VideoProcessorGetStreamPixelAspectRatio(This, pVideoProcessor, StreamIndex, pEnabled, pSourceAspectRatio, pDestinationAspectRatio);
    handing_out("ID3D11VideoContext::VideoProcessorGetStreamPixelAspectRatio");
    ONE("pEnabled", pEnabled, note_signed(((const int32_t *)pEnabled)[0]));
    ONE("pSourceAspectRatio", pSourceAspectRatio, read_DXGI_RATIONAL(&((const DXGI_RATIONAL *)pSourceAspectRatio)[0]));
    ONE("pDestinationAspectRatio", pDestinationAspectRatio, read_DXGI_RATIONAL(&((const DXGI_RATIONAL *)pDestinationAspectRatio)[0]));
}

static void STDMETHODCALLTYPE between_ID3D11VideoContext_VideoProcessorGetStreamLumaKey(void *This, void * pVideoProcessor, uint32_t StreamIndex, void * pEnabled, void * pLower, void * pUpper) {
    giving("ID3D11VideoContext::VideoProcessorGetStreamLumaKey");
    VALUE("This", note_object(This));
    VALUE("pVideoProcessor", note_object(pVideoProcessor));
    VALUE("StreamIndex", note_unsigned(StreamIndex));
    ((const ID3D11VideoContextVtbl *)of_the_glue(This))->VideoProcessorGetStreamLumaKey(This, pVideoProcessor, StreamIndex, pEnabled, pLower, pUpper);
    handing_out("ID3D11VideoContext::VideoProcessorGetStreamLumaKey");
    ONE("pEnabled", pEnabled, note_signed(((const int32_t *)pEnabled)[0]));
    ONE("pLower", pLower, note_float(((const float *)pLower)[0]));
    ONE("pUpper", pUpper, note_float(((const float *)pUpper)[0]));
}

static void STDMETHODCALLTYPE between_ID3D11VideoContext_VideoProcessorGetStreamStereoFormat(void *This, void * pVideoProcessor, uint32_t StreamIndex, void * pEnable, void * pFormat, void * pLeftViewFrame0, void * pBaseViewFrame0, void * pFlipMode, void * MonoOffset) {
    giving("ID3D11VideoContext::VideoProcessorGetStreamStereoFormat");
    VALUE("This", note_object(This));
    VALUE("pVideoProcessor", note_object(pVideoProcessor));
    VALUE("StreamIndex", note_unsigned(StreamIndex));
    ((const ID3D11VideoContextVtbl *)of_the_glue(This))->VideoProcessorGetStreamStereoFormat(This, pVideoProcessor, StreamIndex, pEnable, pFormat, pLeftViewFrame0, pBaseViewFrame0, pFlipMode, MonoOffset);
    handing_out("ID3D11VideoContext::VideoProcessorGetStreamStereoFormat");
    ONE("pEnable", pEnable, note_signed(((const int32_t *)pEnable)[0]));
    ONE("pFormat", pFormat, note_signed(((const int32_t *)pFormat)[0]));
    ONE("pLeftViewFrame0", pLeftViewFrame0, note_signed(((const int32_t *)pLeftViewFrame0)[0]));
    ONE("pBaseViewFrame0", pBaseViewFrame0, note_signed(((const int32_t *)pBaseViewFrame0)[0]));
    ONE("pFlipMode", pFlipMode, note_signed(((const int32_t *)pFlipMode)[0]));
    ONE("MonoOffset", MonoOffset, note_signed(((const int32_t *)MonoOffset)[0]));
}

static void STDMETHODCALLTYPE between_ID3D11VideoContext_VideoProcessorGetStreamAutoProcessingMode(void *This, void * pVideoProcessor, uint32_t StreamIndex, void * pEnabled) {
    giving("ID3D11VideoContext::VideoProcessorGetStreamAutoProcessingMode");
    VALUE("This", note_object(This));
    VALUE("pVideoProcessor", note_object(pVideoProcessor));
    VALUE("StreamIndex", note_unsigned(StreamIndex));
    ((const ID3D11VideoContextVtbl *)of_the_glue(This))->VideoProcessorGetStreamAutoProcessingMode(This, pVideoProcessor, StreamIndex, pEnabled);
    handing_out("ID3D11VideoContext::VideoProcessorGetStreamAutoProcessingMode");
    ONE("pEnabled", pEnabled, note_signed(((const int32_t *)pEnabled)[0]));
}

static void STDMETHODCALLTYPE between_ID3D11VideoContext_VideoProcessorGetStreamFilter(void *This, void * pVideoProcessor, uint32_t StreamIndex, int32_t Filter, void * pEnabled, void * pLevel) {
    giving("ID3D11VideoContext::VideoProcessorGetStreamFilter");
    VALUE("This", note_object(This));
    VALUE("pVideoProcessor", note_object(pVideoProcessor));
    VALUE("StreamIndex", note_unsigned(StreamIndex));
    VALUE("Filter", note_signed(Filter));
    ((const ID3D11VideoContextVtbl *)of_the_glue(This))->VideoProcessorGetStreamFilter(This, pVideoProcessor, StreamIndex, Filter, pEnabled, pLevel);
    handing_out("ID3D11VideoContext::VideoProcessorGetStreamFilter");
    ONE("pEnabled", pEnabled, note_signed(((const int32_t *)pEnabled)[0]));
    ONE("pLevel", pLevel, note_signed(((const int32_t *)pLevel)[0]));
}

static int32_t STDMETHODCALLTYPE between_ID3D11VideoContext_VideoProcessorGetStreamExtension(void *This, void * pVideoProcessor, uint32_t StreamIndex, void * pExtensionGuid, uint32_t DataSize, void * pData) {
    giving("ID3D11VideoContext::VideoProcessorGetStreamExtension");
    VALUE("This", note_object(This));
    VALUE("pVideoProcessor", note_object(pVideoProcessor));
    VALUE("StreamIndex", note_unsigned(StreamIndex));
    ONE("pExtensionGuid", pExtensionGuid, note_id(&((const GUID *)pExtensionGuid)[0]));
    VALUE("DataSize", note_unsigned(DataSize));
    ROOM("pData", pData, DataSize);
    int32_t answer = ((const ID3D11VideoContextVtbl *)of_the_glue(This))->VideoProcessorGetStreamExtension(This, pVideoProcessor, StreamIndex, pExtensionGuid, DataSize, pData);
    handing_out("ID3D11VideoContext::VideoProcessorGetStreamExtension");
    VALUE("return", note_signed(answer));
    EACH("pData", pData, DataSize, note_unsigned(((const uint8_t *)pData)[at]));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11VideoContext_VideoProcessorBlt(void *This, void * pVideoProcessor, void * pView, uint32_t OutputFrame, uint32_t StreamCount, void * pStreams) {
    giving("ID3D11VideoContext::VideoProcessorBlt");
    VALUE("This", note_object(This));
    VALUE("pVideoProcessor", note_object(pVideoProcessor));
    VALUE("pView", note_object(pView));
    VALUE("OutputFrame", note_unsigned(OutputFrame));
    VALUE("StreamCount", note_unsigned(StreamCount));
    EACH("pStreams", pStreams, StreamCount, read_D3D11_VIDEO_PROCESSOR_STREAM(&((const D3D11_VIDEO_PROCESSOR_STREAM *)pStreams)[at]));
    int32_t answer = ((const ID3D11VideoContextVtbl *)of_the_glue(This))->VideoProcessorBlt(This, pVideoProcessor, pView, OutputFrame, StreamCount, pStreams);
    handing_out("ID3D11VideoContext::VideoProcessorBlt");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11VideoContext_NegotiateCryptoSessionKeyExchange(void *This, void * pCryptoSession, uint32_t DataSize, void * pData) {
    giving("ID3D11VideoContext::NegotiateCryptoSessionKeyExchange");
    VALUE("This", note_object(This));
    VALUE("pCryptoSession", note_object(pCryptoSession));
    VALUE("DataSize", note_unsigned(DataSize));
    EACH("pData", pData, DataSize, note_unsigned(((const uint8_t *)pData)[at]));
    int32_t answer = ((const ID3D11VideoContextVtbl *)of_the_glue(This))->NegotiateCryptoSessionKeyExchange(This, pCryptoSession, DataSize, pData);
    handing_out("ID3D11VideoContext::NegotiateCryptoSessionKeyExchange");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    EACH("pData", pData, DataSize, note_unsigned(((const uint8_t *)pData)[at]));
    return answer;
}

static void STDMETHODCALLTYPE between_ID3D11VideoContext_EncryptionBlt(void *This, void * pCryptoSession, void * pSrcSurface, void * pDstSurface, uint32_t IVSize, void * pIV) {
    giving("ID3D11VideoContext::EncryptionBlt");
    VALUE("This", note_object(This));
    VALUE("pCryptoSession", note_object(pCryptoSession));
    VALUE("pSrcSurface", note_object(pSrcSurface));
    VALUE("pDstSurface", note_object(pDstSurface));
    VALUE("IVSize", note_unsigned(IVSize));
    EACH("pIV", pIV, IVSize, note_unsigned(((const uint8_t *)pIV)[at]));
    ((const ID3D11VideoContextVtbl *)of_the_glue(This))->EncryptionBlt(This, pCryptoSession, pSrcSurface, pDstSurface, IVSize, pIV);
    handing_out("ID3D11VideoContext::EncryptionBlt");
    EACH("pIV", pIV, IVSize, note_unsigned(((const uint8_t *)pIV)[at]));
}

static void STDMETHODCALLTYPE between_ID3D11VideoContext_DecryptionBlt(void *This, void * pCryptoSession, void * pSrcSurface, void * pDstSurface, void * pEncryptedBlockInfo, uint32_t ContentKeySize, void * pContentKey, uint32_t IVSize, void * pIV) {
    giving("ID3D11VideoContext::DecryptionBlt");
    VALUE("This", note_object(This));
    VALUE("pCryptoSession", note_object(pCryptoSession));
    VALUE("pSrcSurface", note_object(pSrcSurface));
    VALUE("pDstSurface", note_object(pDstSurface));
    ONE("pEncryptedBlockInfo", pEncryptedBlockInfo, read_D3D11_ENCRYPTED_BLOCK_INFO(&((const D3D11_ENCRYPTED_BLOCK_INFO *)pEncryptedBlockInfo)[0]));
    VALUE("ContentKeySize", note_unsigned(ContentKeySize));
    EACH("pContentKey", pContentKey, ContentKeySize, note_unsigned(((const uint8_t *)pContentKey)[at]));
    VALUE("IVSize", note_unsigned(IVSize));
    EACH("pIV", pIV, IVSize, note_unsigned(((const uint8_t *)pIV)[at]));
    ((const ID3D11VideoContextVtbl *)of_the_glue(This))->DecryptionBlt(This, pCryptoSession, pSrcSurface, pDstSurface, pEncryptedBlockInfo, ContentKeySize, pContentKey, IVSize, pIV);
    handing_out("ID3D11VideoContext::DecryptionBlt");
    EACH("pIV", pIV, IVSize, note_unsigned(((const uint8_t *)pIV)[at]));
}

static void STDMETHODCALLTYPE between_ID3D11VideoContext_StartSessionKeyRefresh(void *This, void * pCryptoSession, uint32_t RandomNumberSize, void * pRandomNumber) {
    giving("ID3D11VideoContext::StartSessionKeyRefresh");
    VALUE("This", note_object(This));
    VALUE("pCryptoSession", note_object(pCryptoSession));
    VALUE("RandomNumberSize", note_unsigned(RandomNumberSize));
    ROOM("pRandomNumber", pRandomNumber, RandomNumberSize);
    ((const ID3D11VideoContextVtbl *)of_the_glue(This))->StartSessionKeyRefresh(This, pCryptoSession, RandomNumberSize, pRandomNumber);
    handing_out("ID3D11VideoContext::StartSessionKeyRefresh");
    EACH("pRandomNumber", pRandomNumber, RandomNumberSize, note_unsigned(((const uint8_t *)pRandomNumber)[at]));
}

static void STDMETHODCALLTYPE between_ID3D11VideoContext_FinishSessionKeyRefresh(void *This, void * pCryptoSession) {
    giving("ID3D11VideoContext::FinishSessionKeyRefresh");
    VALUE("This", note_object(This));
    VALUE("pCryptoSession", note_object(pCryptoSession));
    ((const ID3D11VideoContextVtbl *)of_the_glue(This))->FinishSessionKeyRefresh(This, pCryptoSession);
    handing_out("ID3D11VideoContext::FinishSessionKeyRefresh");
}

static int32_t STDMETHODCALLTYPE between_ID3D11VideoContext_GetEncryptionBltKey(void *This, void * pCryptoSession, uint32_t KeySize, void * pReadbackKey) {
    giving("ID3D11VideoContext::GetEncryptionBltKey");
    VALUE("This", note_object(This));
    VALUE("pCryptoSession", note_object(pCryptoSession));
    VALUE("KeySize", note_unsigned(KeySize));
    ROOM("pReadbackKey", pReadbackKey, KeySize);
    int32_t answer = ((const ID3D11VideoContextVtbl *)of_the_glue(This))->GetEncryptionBltKey(This, pCryptoSession, KeySize, pReadbackKey);
    handing_out("ID3D11VideoContext::GetEncryptionBltKey");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    EACH("pReadbackKey", pReadbackKey, KeySize, note_unsigned(((const uint8_t *)pReadbackKey)[at]));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11VideoContext_NegotiateAuthenticatedChannelKeyExchange(void *This, void * pChannel, uint32_t DataSize, void * pData) {
    giving("ID3D11VideoContext::NegotiateAuthenticatedChannelKeyExchange");
    VALUE("This", note_object(This));
    VALUE("pChannel", note_object(pChannel));
    VALUE("DataSize", note_unsigned(DataSize));
    EACH("pData", pData, DataSize, note_unsigned(((const uint8_t *)pData)[at]));
    int32_t answer = ((const ID3D11VideoContextVtbl *)of_the_glue(This))->NegotiateAuthenticatedChannelKeyExchange(This, pChannel, DataSize, pData);
    handing_out("ID3D11VideoContext::NegotiateAuthenticatedChannelKeyExchange");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    EACH("pData", pData, DataSize, note_unsigned(((const uint8_t *)pData)[at]));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11VideoContext_QueryAuthenticatedChannel(void *This, void * pChannel, uint32_t InputSize, void * pInput, uint32_t OutputSize, void * pOutput) {
    giving("ID3D11VideoContext::QueryAuthenticatedChannel");
    VALUE("This", note_object(This));
    VALUE("pChannel", note_object(pChannel));
    VALUE("InputSize", note_unsigned(InputSize));
    EACH("pInput", pInput, InputSize, note_unsigned(((const uint8_t *)pInput)[at]));
    VALUE("OutputSize", note_unsigned(OutputSize));
    ROOM("pOutput", pOutput, OutputSize);
    int32_t answer = ((const ID3D11VideoContextVtbl *)of_the_glue(This))->QueryAuthenticatedChannel(This, pChannel, InputSize, pInput, OutputSize, pOutput);
    handing_out("ID3D11VideoContext::QueryAuthenticatedChannel");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    EACH("pOutput", pOutput, OutputSize, note_unsigned(((const uint8_t *)pOutput)[at]));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11VideoContext_ConfigureAuthenticatedChannel(void *This, void * pChannel, uint32_t InputSize, void * pInput, void * pOutput) {
    giving("ID3D11VideoContext::ConfigureAuthenticatedChannel");
    VALUE("This", note_object(This));
    VALUE("pChannel", note_object(pChannel));
    VALUE("InputSize", note_unsigned(InputSize));
    EACH("pInput", pInput, InputSize, note_unsigned(((const uint8_t *)pInput)[at]));
    int32_t answer = ((const ID3D11VideoContextVtbl *)of_the_glue(This))->ConfigureAuthenticatedChannel(This, pChannel, InputSize, pInput, pOutput);
    handing_out("ID3D11VideoContext::ConfigureAuthenticatedChannel");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("pOutput", pOutput, read_D3D11_AUTHENTICATED_CONFIGURE_OUTPUT(&((const D3D11_AUTHENTICATED_CONFIGURE_OUTPUT *)pOutput)[0]));
    return answer;
}

static void STDMETHODCALLTYPE between_ID3D11VideoContext_VideoProcessorSetStreamRotation(void *This, void * pVideoProcessor, uint32_t StreamIndex, int32_t Enable, int32_t Rotation) {
    giving("ID3D11VideoContext::VideoProcessorSetStreamRotation");
    VALUE("This", note_object(This));
    VALUE("pVideoProcessor", note_object(pVideoProcessor));
    VALUE("StreamIndex", note_unsigned(StreamIndex));
    VALUE("Enable", note_signed(Enable));
    VALUE("Rotation", note_signed(Rotation));
    ((const ID3D11VideoContextVtbl *)of_the_glue(This))->VideoProcessorSetStreamRotation(This, pVideoProcessor, StreamIndex, Enable, Rotation);
    handing_out("ID3D11VideoContext::VideoProcessorSetStreamRotation");
}

static void STDMETHODCALLTYPE between_ID3D11VideoContext_VideoProcessorGetStreamRotation(void *This, void * pVideoProcessor, uint32_t StreamIndex, void * pEnable, void * pRotation) {
    giving("ID3D11VideoContext::VideoProcessorGetStreamRotation");
    VALUE("This", note_object(This));
    VALUE("pVideoProcessor", note_object(pVideoProcessor));
    VALUE("StreamIndex", note_unsigned(StreamIndex));
    ((const ID3D11VideoContextVtbl *)of_the_glue(This))->VideoProcessorGetStreamRotation(This, pVideoProcessor, StreamIndex, pEnable, pRotation);
    handing_out("ID3D11VideoContext::VideoProcessorGetStreamRotation");
    ONE("pEnable", pEnable, note_signed(((const int32_t *)pEnable)[0]));
    ONE("pRotation", pRotation, note_signed(((const int32_t *)pRotation)[0]));
}

static int32_t STDMETHODCALLTYPE between_ID3D11VideoDecoder_GetCreationParameters(void *This, void * pVideoDesc, void * pConfig) {
    giving("ID3D11VideoDecoder::GetCreationParameters");
    VALUE("This", note_object(This));
    int32_t answer = ((const ID3D11VideoDecoderVtbl *)of_the_glue(This))->GetCreationParameters(This, pVideoDesc, pConfig);
    handing_out("ID3D11VideoDecoder::GetCreationParameters");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("pVideoDesc", pVideoDesc, read_D3D11_VIDEO_DECODER_DESC(&((const D3D11_VIDEO_DECODER_DESC *)pVideoDesc)[0]));
    ONE("pConfig", pConfig, read_D3D11_VIDEO_DECODER_CONFIG(&((const D3D11_VIDEO_DECODER_CONFIG *)pConfig)[0]));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11VideoDecoder_GetDriverHandle(void *This, void * pDriverHandle) {
    giving("ID3D11VideoDecoder::GetDriverHandle");
    VALUE("This", note_object(This));
    int32_t answer = ((const ID3D11VideoDecoderVtbl *)of_the_glue(This))->GetDriverHandle(This, pDriverHandle);
    handing_out("ID3D11VideoDecoder::GetDriverHandle");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("pDriverHandle", pDriverHandle, note_unsigned((uintptr_t)((void *const *)pDriverHandle)[0]));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11VideoDevice1_GetCryptoSessionPrivateDataSize(void *This, void * pCryptoType, void * pDecoderProfile, void * pKeyExchangeType, void * pPrivateInputSize, void * pPrivateOutputSize) {
    giving("ID3D11VideoDevice1::GetCryptoSessionPrivateDataSize");
    VALUE("This", note_object(This));
    ONE("pCryptoType", pCryptoType, note_id(&((const GUID *)pCryptoType)[0]));
    ONE("pDecoderProfile", pDecoderProfile, note_id(&((const GUID *)pDecoderProfile)[0]));
    ONE("pKeyExchangeType", pKeyExchangeType, note_id(&((const GUID *)pKeyExchangeType)[0]));
    int32_t answer = ((const ID3D11VideoDevice1Vtbl *)of_the_glue(This))->GetCryptoSessionPrivateDataSize(This, pCryptoType, pDecoderProfile, pKeyExchangeType, pPrivateInputSize, pPrivateOutputSize);
    handing_out("ID3D11VideoDevice1::GetCryptoSessionPrivateDataSize");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("pPrivateInputSize", pPrivateInputSize, note_unsigned(((const uint32_t *)pPrivateInputSize)[0]));
    ONE("pPrivateOutputSize", pPrivateOutputSize, note_unsigned(((const uint32_t *)pPrivateOutputSize)[0]));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11VideoDevice1_GetVideoDecoderCaps(void *This, void * pDecoderProfile, uint32_t SampleWidth, uint32_t SampleHeight, void * pFrameRate, uint32_t BitRate, void * pCryptoType, void * pDecoderCaps) {
    giving("ID3D11VideoDevice1::GetVideoDecoderCaps");
    VALUE("This", note_object(This));
    ONE("pDecoderProfile", pDecoderProfile, note_id(&((const GUID *)pDecoderProfile)[0]));
    VALUE("SampleWidth", note_unsigned(SampleWidth));
    VALUE("SampleHeight", note_unsigned(SampleHeight));
    ONE("pFrameRate", pFrameRate, read_DXGI_RATIONAL(&((const DXGI_RATIONAL *)pFrameRate)[0]));
    VALUE("BitRate", note_unsigned(BitRate));
    ONE("pCryptoType", pCryptoType, note_id(&((const GUID *)pCryptoType)[0]));
    int32_t answer = ((const ID3D11VideoDevice1Vtbl *)of_the_glue(This))->GetVideoDecoderCaps(This, pDecoderProfile, SampleWidth, SampleHeight, pFrameRate, BitRate, pCryptoType, pDecoderCaps);
    handing_out("ID3D11VideoDevice1::GetVideoDecoderCaps");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("pDecoderCaps", pDecoderCaps, note_unsigned(((const uint32_t *)pDecoderCaps)[0]));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11VideoDevice1_CheckVideoDecoderDownsampling(void *This, void * pInputDesc, int32_t InputColorSpace, void * pInputConfig, void * pFrameRate, void * pOutputDesc, void * pSupported, void * pRealTimeHint) {
    giving("ID3D11VideoDevice1::CheckVideoDecoderDownsampling");
    VALUE("This", note_object(This));
    ONE("pInputDesc", pInputDesc, read_D3D11_VIDEO_DECODER_DESC(&((const D3D11_VIDEO_DECODER_DESC *)pInputDesc)[0]));
    VALUE("InputColorSpace", note_signed(InputColorSpace));
    ONE("pInputConfig", pInputConfig, read_D3D11_VIDEO_DECODER_CONFIG(&((const D3D11_VIDEO_DECODER_CONFIG *)pInputConfig)[0]));
    ONE("pFrameRate", pFrameRate, read_DXGI_RATIONAL(&((const DXGI_RATIONAL *)pFrameRate)[0]));
    ONE("pOutputDesc", pOutputDesc, read_D3D11_VIDEO_SAMPLE_DESC(&((const D3D11_VIDEO_SAMPLE_DESC *)pOutputDesc)[0]));
    int32_t answer = ((const ID3D11VideoDevice1Vtbl *)of_the_glue(This))->CheckVideoDecoderDownsampling(This, pInputDesc, InputColorSpace, pInputConfig, pFrameRate, pOutputDesc, pSupported, pRealTimeHint);
    handing_out("ID3D11VideoDevice1::CheckVideoDecoderDownsampling");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("pSupported", pSupported, note_signed(((const int32_t *)pSupported)[0]));
    ONE("pRealTimeHint", pRealTimeHint, note_signed(((const int32_t *)pRealTimeHint)[0]));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11VideoDevice1_RecommendVideoDecoderDownsampleParameters(void *This, void * pInputDesc, int32_t InputColorSpace, void * pInputConfig, void * pFrameRate, void * pRecommendedOutputDesc) {
    giving("ID3D11VideoDevice1::RecommendVideoDecoderDownsampleParameters");
    VALUE("This", note_object(This));
    ONE("pInputDesc", pInputDesc, read_D3D11_VIDEO_DECODER_DESC(&((const D3D11_VIDEO_DECODER_DESC *)pInputDesc)[0]));
    VALUE("InputColorSpace", note_signed(InputColorSpace));
    ONE("pInputConfig", pInputConfig, read_D3D11_VIDEO_DECODER_CONFIG(&((const D3D11_VIDEO_DECODER_CONFIG *)pInputConfig)[0]));
    ONE("pFrameRate", pFrameRate, read_DXGI_RATIONAL(&((const DXGI_RATIONAL *)pFrameRate)[0]));
    int32_t answer = ((const ID3D11VideoDevice1Vtbl *)of_the_glue(This))->RecommendVideoDecoderDownsampleParameters(This, pInputDesc, InputColorSpace, pInputConfig, pFrameRate, pRecommendedOutputDesc);
    handing_out("ID3D11VideoDevice1::RecommendVideoDecoderDownsampleParameters");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("pRecommendedOutputDesc", pRecommendedOutputDesc, read_D3D11_VIDEO_SAMPLE_DESC(&((const D3D11_VIDEO_SAMPLE_DESC *)pRecommendedOutputDesc)[0]));
    return answer;
}

static void STDMETHODCALLTYPE between_ID3D11VideoProcessor_GetContentDesc(void *This, void * pDesc) {
    giving("ID3D11VideoProcessor::GetContentDesc");
    VALUE("This", note_object(This));
    ((const ID3D11VideoProcessorVtbl *)of_the_glue(This))->GetContentDesc(This, pDesc);
    handing_out("ID3D11VideoProcessor::GetContentDesc");
    ONE("pDesc", pDesc, read_D3D11_VIDEO_PROCESSOR_CONTENT_DESC(&((const D3D11_VIDEO_PROCESSOR_CONTENT_DESC *)pDesc)[0]));
}

static void STDMETHODCALLTYPE between_ID3D11VideoProcessor_GetRateConversionCaps(void *This, void * pCaps) {
    giving("ID3D11VideoProcessor::GetRateConversionCaps");
    VALUE("This", note_object(This));
    ((const ID3D11VideoProcessorVtbl *)of_the_glue(This))->GetRateConversionCaps(This, pCaps);
    handing_out("ID3D11VideoProcessor::GetRateConversionCaps");
    ONE("pCaps", pCaps, read_D3D11_VIDEO_PROCESSOR_RATE_CONVERSION_CAPS(&((const D3D11_VIDEO_PROCESSOR_RATE_CONVERSION_CAPS *)pCaps)[0]));
}

static int32_t STDMETHODCALLTYPE between_ID3D11VideoProcessorEnumerator_GetVideoProcessorContentDesc(void *This, void * pContentDesc) {
    giving("ID3D11VideoProcessorEnumerator::GetVideoProcessorContentDesc");
    VALUE("This", note_object(This));
    int32_t answer = ((const ID3D11VideoProcessorEnumeratorVtbl *)of_the_glue(This))->GetVideoProcessorContentDesc(This, pContentDesc);
    handing_out("ID3D11VideoProcessorEnumerator::GetVideoProcessorContentDesc");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("pContentDesc", pContentDesc, read_D3D11_VIDEO_PROCESSOR_CONTENT_DESC(&((const D3D11_VIDEO_PROCESSOR_CONTENT_DESC *)pContentDesc)[0]));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11VideoProcessorEnumerator_CheckVideoProcessorFormat(void *This, int32_t Format, void * pFlags) {
    giving("ID3D11VideoProcessorEnumerator::CheckVideoProcessorFormat");
    VALUE("This", note_object(This));
    VALUE("Format", note_signed(Format));
    int32_t answer = ((const ID3D11VideoProcessorEnumeratorVtbl *)of_the_glue(This))->CheckVideoProcessorFormat(This, Format, pFlags);
    handing_out("ID3D11VideoProcessorEnumerator::CheckVideoProcessorFormat");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("pFlags", pFlags, note_unsigned(((const uint32_t *)pFlags)[0]));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11VideoProcessorEnumerator_GetVideoProcessorCaps(void *This, void * pCaps) {
    giving("ID3D11VideoProcessorEnumerator::GetVideoProcessorCaps");
    VALUE("This", note_object(This));
    int32_t answer = ((const ID3D11VideoProcessorEnumeratorVtbl *)of_the_glue(This))->GetVideoProcessorCaps(This, pCaps);
    handing_out("ID3D11VideoProcessorEnumerator::GetVideoProcessorCaps");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("pCaps", pCaps, read_D3D11_VIDEO_PROCESSOR_CAPS(&((const D3D11_VIDEO_PROCESSOR_CAPS *)pCaps)[0]));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11VideoProcessorEnumerator_GetVideoProcessorRateConversionCaps(void *This, uint32_t TypeIndex, void * pCaps) {
    giving("ID3D11VideoProcessorEnumerator::GetVideoProcessorRateConversionCaps");
    VALUE("This", note_object(This));
    VALUE("TypeIndex", note_unsigned(TypeIndex));
    int32_t answer = ((const ID3D11VideoProcessorEnumeratorVtbl *)of_the_glue(This))->GetVideoProcessorRateConversionCaps(This, TypeIndex, pCaps);
    handing_out("ID3D11VideoProcessorEnumerator::GetVideoProcessorRateConversionCaps");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("pCaps", pCaps, read_D3D11_VIDEO_PROCESSOR_RATE_CONVERSION_CAPS(&((const D3D11_VIDEO_PROCESSOR_RATE_CONVERSION_CAPS *)pCaps)[0]));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11VideoProcessorEnumerator_GetVideoProcessorCustomRate(void *This, uint32_t TypeIndex, uint32_t CustomRateIndex, void * pRate) {
    giving("ID3D11VideoProcessorEnumerator::GetVideoProcessorCustomRate");
    VALUE("This", note_object(This));
    VALUE("TypeIndex", note_unsigned(TypeIndex));
    VALUE("CustomRateIndex", note_unsigned(CustomRateIndex));
    int32_t answer = ((const ID3D11VideoProcessorEnumeratorVtbl *)of_the_glue(This))->GetVideoProcessorCustomRate(This, TypeIndex, CustomRateIndex, pRate);
    handing_out("ID3D11VideoProcessorEnumerator::GetVideoProcessorCustomRate");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("pRate", pRate, read_D3D11_VIDEO_PROCESSOR_CUSTOM_RATE(&((const D3D11_VIDEO_PROCESSOR_CUSTOM_RATE *)pRate)[0]));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11VideoProcessorEnumerator_GetVideoProcessorFilterRange(void *This, int32_t Filter, void * pRange) {
    giving("ID3D11VideoProcessorEnumerator::GetVideoProcessorFilterRange");
    VALUE("This", note_object(This));
    VALUE("Filter", note_signed(Filter));
    int32_t answer = ((const ID3D11VideoProcessorEnumeratorVtbl *)of_the_glue(This))->GetVideoProcessorFilterRange(This, Filter, pRange);
    handing_out("ID3D11VideoProcessorEnumerator::GetVideoProcessorFilterRange");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("pRange", pRange, read_D3D11_VIDEO_PROCESSOR_FILTER_RANGE(&((const D3D11_VIDEO_PROCESSOR_FILTER_RANGE *)pRange)[0]));
    return answer;
}

static void STDMETHODCALLTYPE between_ID3D11View_GetResource(void *This, void * ppResource) {
    giving("ID3D11View::GetResource");
    VALUE("This", note_object(This));
    ((const ID3D11ViewVtbl *)of_the_glue(This))->GetResource(This, ppResource);
    handing_out("ID3D11View::GetResource");
    ONE("ppResource", ppResource, note_object(((void *const *)ppResource)[0]));
    ADOPT(ppResource, 1, &IID_ID3D11Resource);
}

static void STDMETHODCALLTYPE between_ID3D11BlendState1_GetDesc1(void *This, void * pDesc) {
    giving("ID3D11BlendState1::GetDesc1");
    VALUE("This", note_object(This));
    ((const ID3D11BlendState1Vtbl *)of_the_glue(This))->GetDesc1(This, pDesc);
    handing_out("ID3D11BlendState1::GetDesc1");
    ONE("pDesc", pDesc, read_D3D11_BLEND_DESC1(&((const D3D11_BLEND_DESC1 *)pDesc)[0]));
}

static void STDMETHODCALLTYPE between_ID3D11Buffer_GetDesc(void *This, void * pDesc) {
    giving("ID3D11Buffer::GetDesc");
    VALUE("This", note_object(This));
    ((const ID3D11BufferVtbl *)of_the_glue(This))->GetDesc(This, pDesc);
    handing_out("ID3D11Buffer::GetDesc");
    ONE("pDesc", pDesc, read_D3D11_BUFFER_DESC(&((const D3D11_BUFFER_DESC *)pDesc)[0]));
}

static void STDMETHODCALLTYPE between_ID3D11Counter_GetDesc(void *This, void * pDesc) {
    giving("ID3D11Counter::GetDesc");
    VALUE("This", note_object(This));
    ((const ID3D11CounterVtbl *)of_the_glue(This))->GetDesc(This, pDesc);
    handing_out("ID3D11Counter::GetDesc");
    ONE("pDesc", pDesc, read_D3D11_COUNTER_DESC(&((const D3D11_COUNTER_DESC *)pDesc)[0]));
}

static void STDMETHODCALLTYPE between_ID3D11DepthStencilView_GetDesc(void *This, void * pDesc) {
    giving("ID3D11DepthStencilView::GetDesc");
    VALUE("This", note_object(This));
    ((const ID3D11DepthStencilViewVtbl *)of_the_glue(This))->GetDesc(This, pDesc);
    handing_out("ID3D11DepthStencilView::GetDesc");
    ONE("pDesc", pDesc, read_D3D11_DEPTH_STENCIL_VIEW_DESC(&((const D3D11_DEPTH_STENCIL_VIEW_DESC *)pDesc)[0]));
}

static void STDMETHODCALLTYPE between_ID3D11Device2_GetImmediateContext2(void *This, void * ppImmediateContext) {
    giving("ID3D11Device2::GetImmediateContext2");
    VALUE("This", note_object(This));
    ((const ID3D11Device2Vtbl *)of_the_glue(This))->GetImmediateContext2(This, ppImmediateContext);
    handing_out("ID3D11Device2::GetImmediateContext2");
    ONE("ppImmediateContext", ppImmediateContext, note_object(((void *const *)ppImmediateContext)[0]));
    ADOPT(ppImmediateContext, 1, &IID_ID3D11DeviceContext2);
}

static int32_t STDMETHODCALLTYPE between_ID3D11Device2_CreateDeferredContext2(void *This, uint32_t ContextFlags, void * ppDeferredContext) {
    giving("ID3D11Device2::CreateDeferredContext2");
    VALUE("This", note_object(This));
    VALUE("ContextFlags", note_unsigned(ContextFlags));
    int32_t answer = ((const ID3D11Device2Vtbl *)of_the_glue(This))->CreateDeferredContext2(This, ContextFlags, ppDeferredContext);
    handing_out("ID3D11Device2::CreateDeferredContext2");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("ppDeferredContext", ppDeferredContext, note_object(((void *const *)ppDeferredContext)[0]));
    ADOPT(ppDeferredContext, 1, &IID_ID3D11DeviceContext2);
    return answer;
}

static void STDMETHODCALLTYPE between_ID3D11Device2_GetResourceTiling(void *This, void * pTiledResource, void * pNumTilesForEntireResource, void * pPackedMipDesc, void * pStandardTileShapeForNonPackedMips, void * pNumSubresourceTilings, uint32_t FirstSubresourceTilingToGet, void * pSubresourceTilingsForNonPackedMips) {
    giving("ID3D11Device2::GetResourceTiling");
    VALUE("This", note_object(This));
    VALUE("pTiledResource", note_object(pTiledResource));
    ONE("pNumSubresourceTilings", pNumSubresourceTilings, note_unsigned(((const uint32_t *)pNumSubresourceTilings)[0]));
    VALUE("FirstSubresourceTilingToGet", note_unsigned(FirstSubresourceTilingToGet));
    ROOM("pSubresourceTilingsForNonPackedMips", pSubresourceTilingsForNonPackedMips, COUNT_AT(pNumSubresourceTilings));
    ((const ID3D11Device2Vtbl *)of_the_glue(This))->GetResourceTiling(This, pTiledResource, pNumTilesForEntireResource, pPackedMipDesc, pStandardTileShapeForNonPackedMips, pNumSubresourceTilings, FirstSubresourceTilingToGet, pSubresourceTilingsForNonPackedMips);
    handing_out("ID3D11Device2::GetResourceTiling");
    ONE("pNumTilesForEntireResource", pNumTilesForEntireResource, note_unsigned(((const uint32_t *)pNumTilesForEntireResource)[0]));
    ONE("pPackedMipDesc", pPackedMipDesc, read_D3D11_PACKED_MIP_DESC(&((const D3D11_PACKED_MIP_DESC *)pPackedMipDesc)[0]));
    ONE("pStandardTileShapeForNonPackedMips", pStandardTileShapeForNonPackedMips, read_D3D11_TILE_SHAPE(&((const D3D11_TILE_SHAPE *)pStandardTileShapeForNonPackedMips)[0]));
    ONE("pNumSubresourceTilings", pNumSubresourceTilings, note_unsigned(((const uint32_t *)pNumSubresourceTilings)[0]));
    EACH("pSubresourceTilingsForNonPackedMips", pSubresourceTilingsForNonPackedMips, COUNT_AT(pNumSubresourceTilings), read_D3D11_SUBRESOURCE_TILING(&((const D3D11_SUBRESOURCE_TILING *)pSubresourceTilingsForNonPackedMips)[at]));
}

static int32_t STDMETHODCALLTYPE between_ID3D11Device2_CheckMultisampleQualityLevels1(void *This, int32_t Format, uint32_t SampleCount, uint32_t Flags, void * pNumQualityLevels) {
    giving("ID3D11Device2::CheckMultisampleQualityLevels1");
    VALUE("This", note_object(This));
    VALUE("Format", note_signed(Format));
    VALUE("SampleCount", note_unsigned(SampleCount));
    VALUE("Flags", note_unsigned(Flags));
    int32_t answer = ((const ID3D11Device2Vtbl *)of_the_glue(This))->CheckMultisampleQualityLevels1(This, Format, SampleCount, Flags, pNumQualityLevels);
    handing_out("ID3D11Device2::CheckMultisampleQualityLevels1");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("pNumQualityLevels", pNumQualityLevels, note_unsigned(((const uint32_t *)pNumQualityLevels)[0]));
    return answer;
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext1_CopySubresourceRegion1(void *This, void * pDstResource, uint32_t DstSubresource, uint32_t DstX, uint32_t DstY, uint32_t DstZ, void * pSrcResource, uint32_t SrcSubresource, void * pSrcBox, uint32_t CopyFlags) {
    giving("ID3D11DeviceContext1::CopySubresourceRegion1");
    VALUE("This", note_object(This));
    VALUE("pDstResource", note_object(pDstResource));
    VALUE("DstSubresource", note_unsigned(DstSubresource));
    VALUE("DstX", note_unsigned(DstX));
    VALUE("DstY", note_unsigned(DstY));
    VALUE("DstZ", note_unsigned(DstZ));
    VALUE("pSrcResource", note_object(pSrcResource));
    VALUE("SrcSubresource", note_unsigned(SrcSubresource));
    ONE("pSrcBox", pSrcBox, read_D3D11_BOX(&((const D3D11_BOX *)pSrcBox)[0]));
    VALUE("CopyFlags", note_unsigned(CopyFlags));
    ((const ID3D11DeviceContext1Vtbl *)of_the_glue(This))->CopySubresourceRegion1(This, pDstResource, DstSubresource, DstX, DstY, DstZ, pSrcResource, SrcSubresource, pSrcBox, CopyFlags);
    handing_out("ID3D11DeviceContext1::CopySubresourceRegion1");
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext1_UpdateSubresource1(void *This, void * pDstResource, uint32_t DstSubresource, void * pDstBox, void * pSrcData, uint32_t SrcRowPitch, uint32_t SrcDepthPitch, uint32_t CopyFlags) {
    giving("ID3D11DeviceContext1::UpdateSubresource1");
    VALUE("This", note_object(This));
    VALUE("pDstResource", note_object(pDstResource));
    VALUE("DstSubresource", note_unsigned(DstSubresource));
    ONE("pDstBox", pDstBox, read_D3D11_BOX(&((const D3D11_BOX *)pDstBox)[0]));
    VALUE("pSrcData", note_memory(pSrcData));
    VALUE("SrcRowPitch", note_unsigned(SrcRowPitch));
    VALUE("SrcDepthPitch", note_unsigned(SrcDepthPitch));
    VALUE("CopyFlags", note_unsigned(CopyFlags));
    ((const ID3D11DeviceContext1Vtbl *)of_the_glue(This))->UpdateSubresource1(This, pDstResource, DstSubresource, pDstBox, pSrcData, SrcRowPitch, SrcDepthPitch, CopyFlags);
    handing_out("ID3D11DeviceContext1::UpdateSubresource1");
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext1_DiscardResource(void *This, void * pResource) {
    giving("ID3D11DeviceContext1::DiscardResource");
    VALUE("This", note_object(This));
    VALUE("pResource", note_object(pResource));
    ((const ID3D11DeviceContext1Vtbl *)of_the_glue(This))->DiscardResource(This, pResource);
    handing_out("ID3D11DeviceContext1::DiscardResource");
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext1_DiscardView(void *This, void * pResourceView) {
    giving("ID3D11DeviceContext1::DiscardView");
    VALUE("This", note_object(This));
    VALUE("pResourceView", note_object(pResourceView));
    ((const ID3D11DeviceContext1Vtbl *)of_the_glue(This))->DiscardView(This, pResourceView);
    handing_out("ID3D11DeviceContext1::DiscardView");
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext1_VSSetConstantBuffers1(void *This, uint32_t StartSlot, uint32_t NumBuffers, void * ppConstantBuffers, void * pFirstConstant, void * pNumConstants) {
    giving("ID3D11DeviceContext1::VSSetConstantBuffers1");
    VALUE("This", note_object(This));
    VALUE("StartSlot", note_unsigned(StartSlot));
    VALUE("NumBuffers", note_unsigned(NumBuffers));
    EACH("ppConstantBuffers", ppConstantBuffers, NumBuffers, note_object(((void *const *)ppConstantBuffers)[at]));
    EACH("pFirstConstant", pFirstConstant, NumBuffers, note_unsigned(((const uint32_t *)pFirstConstant)[at]));
    EACH("pNumConstants", pNumConstants, NumBuffers, note_unsigned(((const uint32_t *)pNumConstants)[at]));
    ((const ID3D11DeviceContext1Vtbl *)of_the_glue(This))->VSSetConstantBuffers1(This, StartSlot, NumBuffers, ppConstantBuffers, pFirstConstant, pNumConstants);
    handing_out("ID3D11DeviceContext1::VSSetConstantBuffers1");
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext1_HSSetConstantBuffers1(void *This, uint32_t StartSlot, uint32_t NumBuffers, void * ppConstantBuffers, void * pFirstConstant, void * pNumConstants) {
    giving("ID3D11DeviceContext1::HSSetConstantBuffers1");
    VALUE("This", note_object(This));
    VALUE("StartSlot", note_unsigned(StartSlot));
    VALUE("NumBuffers", note_unsigned(NumBuffers));
    EACH("ppConstantBuffers", ppConstantBuffers, NumBuffers, note_object(((void *const *)ppConstantBuffers)[at]));
    EACH("pFirstConstant", pFirstConstant, NumBuffers, note_unsigned(((const uint32_t *)pFirstConstant)[at]));
    EACH("pNumConstants", pNumConstants, NumBuffers, note_unsigned(((const uint32_t *)pNumConstants)[at]));
    ((const ID3D11DeviceContext1Vtbl *)of_the_glue(This))->HSSetConstantBuffers1(This, StartSlot, NumBuffers, ppConstantBuffers, pFirstConstant, pNumConstants);
    handing_out("ID3D11DeviceContext1::HSSetConstantBuffers1");
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext1_DSSetConstantBuffers1(void *This, uint32_t StartSlot, uint32_t NumBuffers, void * ppConstantBuffers, void * pFirstConstant, void * pNumConstants) {
    giving("ID3D11DeviceContext1::DSSetConstantBuffers1");
    VALUE("This", note_object(This));
    VALUE("StartSlot", note_unsigned(StartSlot));
    VALUE("NumBuffers", note_unsigned(NumBuffers));
    EACH("ppConstantBuffers", ppConstantBuffers, NumBuffers, note_object(((void *const *)ppConstantBuffers)[at]));
    EACH("pFirstConstant", pFirstConstant, NumBuffers, note_unsigned(((const uint32_t *)pFirstConstant)[at]));
    EACH("pNumConstants", pNumConstants, NumBuffers, note_unsigned(((const uint32_t *)pNumConstants)[at]));
    ((const ID3D11DeviceContext1Vtbl *)of_the_glue(This))->DSSetConstantBuffers1(This, StartSlot, NumBuffers, ppConstantBuffers, pFirstConstant, pNumConstants);
    handing_out("ID3D11DeviceContext1::DSSetConstantBuffers1");
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext1_GSSetConstantBuffers1(void *This, uint32_t StartSlot, uint32_t NumBuffers, void * ppConstantBuffers, void * pFirstConstant, void * pNumConstants) {
    giving("ID3D11DeviceContext1::GSSetConstantBuffers1");
    VALUE("This", note_object(This));
    VALUE("StartSlot", note_unsigned(StartSlot));
    VALUE("NumBuffers", note_unsigned(NumBuffers));
    EACH("ppConstantBuffers", ppConstantBuffers, NumBuffers, note_object(((void *const *)ppConstantBuffers)[at]));
    EACH("pFirstConstant", pFirstConstant, NumBuffers, note_unsigned(((const uint32_t *)pFirstConstant)[at]));
    EACH("pNumConstants", pNumConstants, NumBuffers, note_unsigned(((const uint32_t *)pNumConstants)[at]));
    ((const ID3D11DeviceContext1Vtbl *)of_the_glue(This))->GSSetConstantBuffers1(This, StartSlot, NumBuffers, ppConstantBuffers, pFirstConstant, pNumConstants);
    handing_out("ID3D11DeviceContext1::GSSetConstantBuffers1");
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext1_PSSetConstantBuffers1(void *This, uint32_t StartSlot, uint32_t NumBuffers, void * ppConstantBuffers, void * pFirstConstant, void * pNumConstants) {
    giving("ID3D11DeviceContext1::PSSetConstantBuffers1");
    VALUE("This", note_object(This));
    VALUE("StartSlot", note_unsigned(StartSlot));
    VALUE("NumBuffers", note_unsigned(NumBuffers));
    EACH("ppConstantBuffers", ppConstantBuffers, NumBuffers, note_object(((void *const *)ppConstantBuffers)[at]));
    EACH("pFirstConstant", pFirstConstant, NumBuffers, note_unsigned(((const uint32_t *)pFirstConstant)[at]));
    EACH("pNumConstants", pNumConstants, NumBuffers, note_unsigned(((const uint32_t *)pNumConstants)[at]));
    ((const ID3D11DeviceContext1Vtbl *)of_the_glue(This))->PSSetConstantBuffers1(This, StartSlot, NumBuffers, ppConstantBuffers, pFirstConstant, pNumConstants);
    handing_out("ID3D11DeviceContext1::PSSetConstantBuffers1");
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext1_CSSetConstantBuffers1(void *This, uint32_t StartSlot, uint32_t NumBuffers, void * ppConstantBuffers, void * pFirstConstant, void * pNumConstants) {
    giving("ID3D11DeviceContext1::CSSetConstantBuffers1");
    VALUE("This", note_object(This));
    VALUE("StartSlot", note_unsigned(StartSlot));
    VALUE("NumBuffers", note_unsigned(NumBuffers));
    EACH("ppConstantBuffers", ppConstantBuffers, NumBuffers, note_object(((void *const *)ppConstantBuffers)[at]));
    EACH("pFirstConstant", pFirstConstant, NumBuffers, note_unsigned(((const uint32_t *)pFirstConstant)[at]));
    EACH("pNumConstants", pNumConstants, NumBuffers, note_unsigned(((const uint32_t *)pNumConstants)[at]));
    ((const ID3D11DeviceContext1Vtbl *)of_the_glue(This))->CSSetConstantBuffers1(This, StartSlot, NumBuffers, ppConstantBuffers, pFirstConstant, pNumConstants);
    handing_out("ID3D11DeviceContext1::CSSetConstantBuffers1");
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext1_VSGetConstantBuffers1(void *This, uint32_t StartSlot, uint32_t NumBuffers, void * ppConstantBuffers, void * pFirstConstant, void * pNumConstants) {
    giving("ID3D11DeviceContext1::VSGetConstantBuffers1");
    VALUE("This", note_object(This));
    VALUE("StartSlot", note_unsigned(StartSlot));
    VALUE("NumBuffers", note_unsigned(NumBuffers));
    ROOM("ppConstantBuffers", ppConstantBuffers, NumBuffers);
    ROOM("pFirstConstant", pFirstConstant, NumBuffers);
    ROOM("pNumConstants", pNumConstants, NumBuffers);
    ((const ID3D11DeviceContext1Vtbl *)of_the_glue(This))->VSGetConstantBuffers1(This, StartSlot, NumBuffers, ppConstantBuffers, pFirstConstant, pNumConstants);
    handing_out("ID3D11DeviceContext1::VSGetConstantBuffers1");
    EACH("ppConstantBuffers", ppConstantBuffers, NumBuffers, note_object(((void *const *)ppConstantBuffers)[at]));
    ADOPT(ppConstantBuffers, NumBuffers, &IID_ID3D11Buffer);
    EACH("pFirstConstant", pFirstConstant, NumBuffers, note_unsigned(((const uint32_t *)pFirstConstant)[at]));
    EACH("pNumConstants", pNumConstants, NumBuffers, note_unsigned(((const uint32_t *)pNumConstants)[at]));
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext1_HSGetConstantBuffers1(void *This, uint32_t StartSlot, uint32_t NumBuffers, void * ppConstantBuffers, void * pFirstConstant, void * pNumConstants) {
    giving("ID3D11DeviceContext1::HSGetConstantBuffers1");
    VALUE("This", note_object(This));
    VALUE("StartSlot", note_unsigned(StartSlot));
    VALUE("NumBuffers", note_unsigned(NumBuffers));
    ROOM("ppConstantBuffers", ppConstantBuffers, NumBuffers);
    ROOM("pFirstConstant", pFirstConstant, NumBuffers);
    ROOM("pNumConstants", pNumConstants, NumBuffers);
    ((const ID3D11DeviceContext1Vtbl *)of_the_glue(This))->HSGetConstantBuffers1(This, StartSlot, NumBuffers, ppConstantBuffers, pFirstConstant, pNumConstants);
    handing_out("ID3D11DeviceContext1::HSGetConstantBuffers1");
    EACH("ppConstantBuffers", ppConstantBuffers, NumBuffers, note_object(((void *const *)ppConstantBuffers)[at]));
    ADOPT(ppConstantBuffers, NumBuffers, &IID_ID3D11Buffer);
    EACH("pFirstConstant", pFirstConstant, NumBuffers, note_unsigned(((const uint32_t *)pFirstConstant)[at]));
    EACH("pNumConstants", pNumConstants, NumBuffers, note_unsigned(((const uint32_t *)pNumConstants)[at]));
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext1_DSGetConstantBuffers1(void *This, uint32_t StartSlot, uint32_t NumBuffers, void * ppConstantBuffers, void * pFirstConstant, void * pNumConstants) {
    giving("ID3D11DeviceContext1::DSGetConstantBuffers1");
    VALUE("This", note_object(This));
    VALUE("StartSlot", note_unsigned(StartSlot));
    VALUE("NumBuffers", note_unsigned(NumBuffers));
    ROOM("ppConstantBuffers", ppConstantBuffers, NumBuffers);
    ROOM("pFirstConstant", pFirstConstant, NumBuffers);
    ROOM("pNumConstants", pNumConstants, NumBuffers);
    ((const ID3D11DeviceContext1Vtbl *)of_the_glue(This))->DSGetConstantBuffers1(This, StartSlot, NumBuffers, ppConstantBuffers, pFirstConstant, pNumConstants);
    handing_out("ID3D11DeviceContext1::DSGetConstantBuffers1");
    EACH("ppConstantBuffers", ppConstantBuffers, NumBuffers, note_object(((void *const *)ppConstantBuffers)[at]));
    ADOPT(ppConstantBuffers, NumBuffers, &IID_ID3D11Buffer);
    EACH("pFirstConstant", pFirstConstant, NumBuffers, note_unsigned(((const uint32_t *)pFirstConstant)[at]));
    EACH("pNumConstants", pNumConstants, NumBuffers, note_unsigned(((const uint32_t *)pNumConstants)[at]));
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext1_GSGetConstantBuffers1(void *This, uint32_t StartSlot, uint32_t NumBuffers, void * ppConstantBuffers, void * pFirstConstant, void * pNumConstants) {
    giving("ID3D11DeviceContext1::GSGetConstantBuffers1");
    VALUE("This", note_object(This));
    VALUE("StartSlot", note_unsigned(StartSlot));
    VALUE("NumBuffers", note_unsigned(NumBuffers));
    ROOM("ppConstantBuffers", ppConstantBuffers, NumBuffers);
    ROOM("pFirstConstant", pFirstConstant, NumBuffers);
    ROOM("pNumConstants", pNumConstants, NumBuffers);
    ((const ID3D11DeviceContext1Vtbl *)of_the_glue(This))->GSGetConstantBuffers1(This, StartSlot, NumBuffers, ppConstantBuffers, pFirstConstant, pNumConstants);
    handing_out("ID3D11DeviceContext1::GSGetConstantBuffers1");
    EACH("ppConstantBuffers", ppConstantBuffers, NumBuffers, note_object(((void *const *)ppConstantBuffers)[at]));
    ADOPT(ppConstantBuffers, NumBuffers, &IID_ID3D11Buffer);
    EACH("pFirstConstant", pFirstConstant, NumBuffers, note_unsigned(((const uint32_t *)pFirstConstant)[at]));
    EACH("pNumConstants", pNumConstants, NumBuffers, note_unsigned(((const uint32_t *)pNumConstants)[at]));
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext1_PSGetConstantBuffers1(void *This, uint32_t StartSlot, uint32_t NumBuffers, void * ppConstantBuffers, void * pFirstConstant, void * pNumConstants) {
    giving("ID3D11DeviceContext1::PSGetConstantBuffers1");
    VALUE("This", note_object(This));
    VALUE("StartSlot", note_unsigned(StartSlot));
    VALUE("NumBuffers", note_unsigned(NumBuffers));
    ROOM("ppConstantBuffers", ppConstantBuffers, NumBuffers);
    ROOM("pFirstConstant", pFirstConstant, NumBuffers);
    ROOM("pNumConstants", pNumConstants, NumBuffers);
    ((const ID3D11DeviceContext1Vtbl *)of_the_glue(This))->PSGetConstantBuffers1(This, StartSlot, NumBuffers, ppConstantBuffers, pFirstConstant, pNumConstants);
    handing_out("ID3D11DeviceContext1::PSGetConstantBuffers1");
    EACH("ppConstantBuffers", ppConstantBuffers, NumBuffers, note_object(((void *const *)ppConstantBuffers)[at]));
    ADOPT(ppConstantBuffers, NumBuffers, &IID_ID3D11Buffer);
    EACH("pFirstConstant", pFirstConstant, NumBuffers, note_unsigned(((const uint32_t *)pFirstConstant)[at]));
    EACH("pNumConstants", pNumConstants, NumBuffers, note_unsigned(((const uint32_t *)pNumConstants)[at]));
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext1_CSGetConstantBuffers1(void *This, uint32_t StartSlot, uint32_t NumBuffers, void * ppConstantBuffers, void * pFirstConstant, void * pNumConstants) {
    giving("ID3D11DeviceContext1::CSGetConstantBuffers1");
    VALUE("This", note_object(This));
    VALUE("StartSlot", note_unsigned(StartSlot));
    VALUE("NumBuffers", note_unsigned(NumBuffers));
    ROOM("ppConstantBuffers", ppConstantBuffers, NumBuffers);
    ROOM("pFirstConstant", pFirstConstant, NumBuffers);
    ROOM("pNumConstants", pNumConstants, NumBuffers);
    ((const ID3D11DeviceContext1Vtbl *)of_the_glue(This))->CSGetConstantBuffers1(This, StartSlot, NumBuffers, ppConstantBuffers, pFirstConstant, pNumConstants);
    handing_out("ID3D11DeviceContext1::CSGetConstantBuffers1");
    EACH("ppConstantBuffers", ppConstantBuffers, NumBuffers, note_object(((void *const *)ppConstantBuffers)[at]));
    ADOPT(ppConstantBuffers, NumBuffers, &IID_ID3D11Buffer);
    EACH("pFirstConstant", pFirstConstant, NumBuffers, note_unsigned(((const uint32_t *)pFirstConstant)[at]));
    EACH("pNumConstants", pNumConstants, NumBuffers, note_unsigned(((const uint32_t *)pNumConstants)[at]));
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext1_SwapDeviceContextState(void *This, void * pState, void * ppPreviousState) {
    giving("ID3D11DeviceContext1::SwapDeviceContextState");
    VALUE("This", note_object(This));
    VALUE("pState", note_object(pState));
    ((const ID3D11DeviceContext1Vtbl *)of_the_glue(This))->SwapDeviceContextState(This, pState, ppPreviousState);
    handing_out("ID3D11DeviceContext1::SwapDeviceContextState");
    ONE("ppPreviousState", ppPreviousState, note_object(((void *const *)ppPreviousState)[0]));
    ADOPT(ppPreviousState, 1, &IID_ID3DDeviceContextState);
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext1_ClearView(void *This, void * pView, void * Color, void * pRect, uint32_t NumRects) {
    giving("ID3D11DeviceContext1::ClearView");
    VALUE("This", note_object(This));
    VALUE("pView", note_object(pView));
    EACH("Color", Color, 4, note_float(((const float *)Color)[at]));
    EACH("pRect", pRect, NumRects, read_RECT(&((const RECT *)pRect)[at]));
    VALUE("NumRects", note_unsigned(NumRects));
    ((const ID3D11DeviceContext1Vtbl *)of_the_glue(This))->ClearView(This, pView, Color, pRect, NumRects);
    handing_out("ID3D11DeviceContext1::ClearView");
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext1_DiscardView1(void *This, void * pResourceView, void * pRects, uint32_t NumRects) {
    giving("ID3D11DeviceContext1::DiscardView1");
    VALUE("This", note_object(This));
    VALUE("pResourceView", note_object(pResourceView));
    EACH("pRects", pRects, NumRects, read_RECT(&((const RECT *)pRects)[at]));
    VALUE("NumRects", note_unsigned(NumRects));
    ((const ID3D11DeviceContext1Vtbl *)of_the_glue(This))->DiscardView1(This, pResourceView, pRects, NumRects);
    handing_out("ID3D11DeviceContext1::DiscardView1");
}

static void STDMETHODCALLTYPE between_ID3D11Query_GetDesc(void *This, void * pDesc) {
    giving("ID3D11Query::GetDesc");
    VALUE("This", note_object(This));
    ((const ID3D11QueryVtbl *)of_the_glue(This))->GetDesc(This, pDesc);
    handing_out("ID3D11Query::GetDesc");
    ONE("pDesc", pDesc, read_D3D11_QUERY_DESC(&((const D3D11_QUERY_DESC *)pDesc)[0]));
}

static void STDMETHODCALLTYPE between_ID3D11RasterizerState1_GetDesc1(void *This, void * pDesc) {
    giving("ID3D11RasterizerState1::GetDesc1");
    VALUE("This", note_object(This));
    ((const ID3D11RasterizerState1Vtbl *)of_the_glue(This))->GetDesc1(This, pDesc);
    handing_out("ID3D11RasterizerState1::GetDesc1");
    ONE("pDesc", pDesc, read_D3D11_RASTERIZER_DESC1(&((const D3D11_RASTERIZER_DESC1 *)pDesc)[0]));
}

static void STDMETHODCALLTYPE between_ID3D11RenderTargetView_GetDesc(void *This, void * pDesc) {
    giving("ID3D11RenderTargetView::GetDesc");
    VALUE("This", note_object(This));
    ((const ID3D11RenderTargetViewVtbl *)of_the_glue(This))->GetDesc(This, pDesc);
    handing_out("ID3D11RenderTargetView::GetDesc");
    ONE("pDesc", pDesc, read_D3D11_RENDER_TARGET_VIEW_DESC(&((const D3D11_RENDER_TARGET_VIEW_DESC *)pDesc)[0]));
}

static void STDMETHODCALLTYPE between_ID3D11ShaderResourceView_GetDesc(void *This, void * pDesc) {
    giving("ID3D11ShaderResourceView::GetDesc");
    VALUE("This", note_object(This));
    ((const ID3D11ShaderResourceViewVtbl *)of_the_glue(This))->GetDesc(This, pDesc);
    handing_out("ID3D11ShaderResourceView::GetDesc");
    ONE("pDesc", pDesc, read_D3D11_SHADER_RESOURCE_VIEW_DESC(&((const D3D11_SHADER_RESOURCE_VIEW_DESC *)pDesc)[0]));
}

static void STDMETHODCALLTYPE between_ID3D11Texture1D_GetDesc(void *This, void * pDesc) {
    giving("ID3D11Texture1D::GetDesc");
    VALUE("This", note_object(This));
    ((const ID3D11Texture1DVtbl *)of_the_glue(This))->GetDesc(This, pDesc);
    handing_out("ID3D11Texture1D::GetDesc");
    ONE("pDesc", pDesc, read_D3D11_TEXTURE1D_DESC(&((const D3D11_TEXTURE1D_DESC *)pDesc)[0]));
}

static void STDMETHODCALLTYPE between_ID3D11Texture2D_GetDesc(void *This, void * pDesc) {
    giving("ID3D11Texture2D::GetDesc");
    VALUE("This", note_object(This));
    ((const ID3D11Texture2DVtbl *)of_the_glue(This))->GetDesc(This, pDesc);
    handing_out("ID3D11Texture2D::GetDesc");
    ONE("pDesc", pDesc, read_D3D11_TEXTURE2D_DESC(&((const D3D11_TEXTURE2D_DESC *)pDesc)[0]));
}

static void STDMETHODCALLTYPE between_ID3D11Texture3D_GetDesc(void *This, void * pDesc) {
    giving("ID3D11Texture3D::GetDesc");
    VALUE("This", note_object(This));
    ((const ID3D11Texture3DVtbl *)of_the_glue(This))->GetDesc(This, pDesc);
    handing_out("ID3D11Texture3D::GetDesc");
    ONE("pDesc", pDesc, read_D3D11_TEXTURE3D_DESC(&((const D3D11_TEXTURE3D_DESC *)pDesc)[0]));
}

static void STDMETHODCALLTYPE between_ID3D11UnorderedAccessView_GetDesc(void *This, void * pDesc) {
    giving("ID3D11UnorderedAccessView::GetDesc");
    VALUE("This", note_object(This));
    ((const ID3D11UnorderedAccessViewVtbl *)of_the_glue(This))->GetDesc(This, pDesc);
    handing_out("ID3D11UnorderedAccessView::GetDesc");
    ONE("pDesc", pDesc, read_D3D11_UNORDERED_ACCESS_VIEW_DESC(&((const D3D11_UNORDERED_ACCESS_VIEW_DESC *)pDesc)[0]));
}

static int32_t STDMETHODCALLTYPE between_ID3D11VideoContext1_SubmitDecoderBuffers1(void *This, void * pDecoder, uint32_t NumBuffers, void * pBufferDesc) {
    giving("ID3D11VideoContext1::SubmitDecoderBuffers1");
    VALUE("This", note_object(This));
    VALUE("pDecoder", note_object(pDecoder));
    VALUE("NumBuffers", note_unsigned(NumBuffers));
    EACH("pBufferDesc", pBufferDesc, NumBuffers, read_D3D11_VIDEO_DECODER_BUFFER_DESC1(&((const D3D11_VIDEO_DECODER_BUFFER_DESC1 *)pBufferDesc)[at]));
    int32_t answer = ((const ID3D11VideoContext1Vtbl *)of_the_glue(This))->SubmitDecoderBuffers1(This, pDecoder, NumBuffers, pBufferDesc);
    handing_out("ID3D11VideoContext1::SubmitDecoderBuffers1");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11VideoContext1_GetDataForNewHardwareKey(void *This, void * pCryptoSession, uint32_t PrivateInputSize, void * pPrivatInputData, void * pPrivateOutputData) {
    giving("ID3D11VideoContext1::GetDataForNewHardwareKey");
    VALUE("This", note_object(This));
    VALUE("pCryptoSession", note_object(pCryptoSession));
    VALUE("PrivateInputSize", note_unsigned(PrivateInputSize));
    EACH("pPrivatInputData", pPrivatInputData, PrivateInputSize, note_unsigned(((const uint8_t *)pPrivatInputData)[at]));
    int32_t answer = ((const ID3D11VideoContext1Vtbl *)of_the_glue(This))->GetDataForNewHardwareKey(This, pCryptoSession, PrivateInputSize, pPrivatInputData, pPrivateOutputData);
    handing_out("ID3D11VideoContext1::GetDataForNewHardwareKey");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("pPrivateOutputData", pPrivateOutputData, note_unsigned(((const uint64_t *)pPrivateOutputData)[0]));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11VideoContext1_CheckCryptoSessionStatus(void *This, void * pCryptoSession, void * pStatus) {
    giving("ID3D11VideoContext1::CheckCryptoSessionStatus");
    VALUE("This", note_object(This));
    VALUE("pCryptoSession", note_object(pCryptoSession));
    int32_t answer = ((const ID3D11VideoContext1Vtbl *)of_the_glue(This))->CheckCryptoSessionStatus(This, pCryptoSession, pStatus);
    handing_out("ID3D11VideoContext1::CheckCryptoSessionStatus");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("pStatus", pStatus, note_signed(((const int32_t *)pStatus)[0]));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11VideoContext1_DecoderEnableDownsampling(void *This, void * pDecoder, int32_t InputColorSpace, void * pOutputDesc, uint32_t ReferenceFrameCount) {
    giving("ID3D11VideoContext1::DecoderEnableDownsampling");
    VALUE("This", note_object(This));
    VALUE("pDecoder", note_object(pDecoder));
    VALUE("InputColorSpace", note_signed(InputColorSpace));
    ONE("pOutputDesc", pOutputDesc, read_D3D11_VIDEO_SAMPLE_DESC(&((const D3D11_VIDEO_SAMPLE_DESC *)pOutputDesc)[0]));
    VALUE("ReferenceFrameCount", note_unsigned(ReferenceFrameCount));
    int32_t answer = ((const ID3D11VideoContext1Vtbl *)of_the_glue(This))->DecoderEnableDownsampling(This, pDecoder, InputColorSpace, pOutputDesc, ReferenceFrameCount);
    handing_out("ID3D11VideoContext1::DecoderEnableDownsampling");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11VideoContext1_DecoderUpdateDownsampling(void *This, void * pDecoder, void * pOutputDesc) {
    giving("ID3D11VideoContext1::DecoderUpdateDownsampling");
    VALUE("This", note_object(This));
    VALUE("pDecoder", note_object(pDecoder));
    ONE("pOutputDesc", pOutputDesc, read_D3D11_VIDEO_SAMPLE_DESC(&((const D3D11_VIDEO_SAMPLE_DESC *)pOutputDesc)[0]));
    int32_t answer = ((const ID3D11VideoContext1Vtbl *)of_the_glue(This))->DecoderUpdateDownsampling(This, pDecoder, pOutputDesc);
    handing_out("ID3D11VideoContext1::DecoderUpdateDownsampling");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static void STDMETHODCALLTYPE between_ID3D11VideoContext1_VideoProcessorSetOutputColorSpace1(void *This, void * pVideoProcessor, int32_t ColorSpace) {
    giving("ID3D11VideoContext1::VideoProcessorSetOutputColorSpace1");
    VALUE("This", note_object(This));
    VALUE("pVideoProcessor", note_object(pVideoProcessor));
    VALUE("ColorSpace", note_signed(ColorSpace));
    ((const ID3D11VideoContext1Vtbl *)of_the_glue(This))->VideoProcessorSetOutputColorSpace1(This, pVideoProcessor, ColorSpace);
    handing_out("ID3D11VideoContext1::VideoProcessorSetOutputColorSpace1");
}

static void STDMETHODCALLTYPE between_ID3D11VideoContext1_VideoProcessorSetOutputShaderUsage(void *This, void * pVideoProcessor, int32_t ShaderUsage) {
    giving("ID3D11VideoContext1::VideoProcessorSetOutputShaderUsage");
    VALUE("This", note_object(This));
    VALUE("pVideoProcessor", note_object(pVideoProcessor));
    VALUE("ShaderUsage", note_signed(ShaderUsage));
    ((const ID3D11VideoContext1Vtbl *)of_the_glue(This))->VideoProcessorSetOutputShaderUsage(This, pVideoProcessor, ShaderUsage);
    handing_out("ID3D11VideoContext1::VideoProcessorSetOutputShaderUsage");
}

static void STDMETHODCALLTYPE between_ID3D11VideoContext1_VideoProcessorGetOutputColorSpace1(void *This, void * pVideoProcessor, void * pColorSpace) {
    giving("ID3D11VideoContext1::VideoProcessorGetOutputColorSpace1");
    VALUE("This", note_object(This));
    VALUE("pVideoProcessor", note_object(pVideoProcessor));
    ((const ID3D11VideoContext1Vtbl *)of_the_glue(This))->VideoProcessorGetOutputColorSpace1(This, pVideoProcessor, pColorSpace);
    handing_out("ID3D11VideoContext1::VideoProcessorGetOutputColorSpace1");
    ONE("pColorSpace", pColorSpace, note_signed(((const int32_t *)pColorSpace)[0]));
}

static void STDMETHODCALLTYPE between_ID3D11VideoContext1_VideoProcessorGetOutputShaderUsage(void *This, void * pVideoProcessor, void * pShaderUsage) {
    giving("ID3D11VideoContext1::VideoProcessorGetOutputShaderUsage");
    VALUE("This", note_object(This));
    VALUE("pVideoProcessor", note_object(pVideoProcessor));
    ((const ID3D11VideoContext1Vtbl *)of_the_glue(This))->VideoProcessorGetOutputShaderUsage(This, pVideoProcessor, pShaderUsage);
    handing_out("ID3D11VideoContext1::VideoProcessorGetOutputShaderUsage");
    ONE("pShaderUsage", pShaderUsage, note_signed(((const int32_t *)pShaderUsage)[0]));
}

static void STDMETHODCALLTYPE between_ID3D11VideoContext1_VideoProcessorSetStreamColorSpace1(void *This, void * pVideoProcessor, uint32_t StreamIndex, int32_t ColorSpace) {
    giving("ID3D11VideoContext1::VideoProcessorSetStreamColorSpace1");
    VALUE("This", note_object(This));
    VALUE("pVideoProcessor", note_object(pVideoProcessor));
    VALUE("StreamIndex", note_unsigned(StreamIndex));
    VALUE("ColorSpace", note_signed(ColorSpace));
    ((const ID3D11VideoContext1Vtbl *)of_the_glue(This))->VideoProcessorSetStreamColorSpace1(This, pVideoProcessor, StreamIndex, ColorSpace);
    handing_out("ID3D11VideoContext1::VideoProcessorSetStreamColorSpace1");
}

static void STDMETHODCALLTYPE between_ID3D11VideoContext1_VideoProcessorSetStreamMirror(void *This, void * pVideoProcessor, uint32_t StreamIndex, int32_t Enable, int32_t FlipHorizontal, int32_t FlipVertical) {
    giving("ID3D11VideoContext1::VideoProcessorSetStreamMirror");
    VALUE("This", note_object(This));
    VALUE("pVideoProcessor", note_object(pVideoProcessor));
    VALUE("StreamIndex", note_unsigned(StreamIndex));
    VALUE("Enable", note_signed(Enable));
    VALUE("FlipHorizontal", note_signed(FlipHorizontal));
    VALUE("FlipVertical", note_signed(FlipVertical));
    ((const ID3D11VideoContext1Vtbl *)of_the_glue(This))->VideoProcessorSetStreamMirror(This, pVideoProcessor, StreamIndex, Enable, FlipHorizontal, FlipVertical);
    handing_out("ID3D11VideoContext1::VideoProcessorSetStreamMirror");
}

static void STDMETHODCALLTYPE between_ID3D11VideoContext1_VideoProcessorGetStreamColorSpace1(void *This, void * pVideoProcessor, uint32_t StreamIndex, void * pColorSpace) {
    giving("ID3D11VideoContext1::VideoProcessorGetStreamColorSpace1");
    VALUE("This", note_object(This));
    VALUE("pVideoProcessor", note_object(pVideoProcessor));
    VALUE("StreamIndex", note_unsigned(StreamIndex));
    ((const ID3D11VideoContext1Vtbl *)of_the_glue(This))->VideoProcessorGetStreamColorSpace1(This, pVideoProcessor, StreamIndex, pColorSpace);
    handing_out("ID3D11VideoContext1::VideoProcessorGetStreamColorSpace1");
    ONE("pColorSpace", pColorSpace, note_signed(((const int32_t *)pColorSpace)[0]));
}

static void STDMETHODCALLTYPE between_ID3D11VideoContext1_VideoProcessorGetStreamMirror(void *This, void * pVideoProcessor, uint32_t StreamIndex, void * pEnable, void * pFlipHorizontal, void * pFlipVertical) {
    giving("ID3D11VideoContext1::VideoProcessorGetStreamMirror");
    VALUE("This", note_object(This));
    VALUE("pVideoProcessor", note_object(pVideoProcessor));
    VALUE("StreamIndex", note_unsigned(StreamIndex));
    ((const ID3D11VideoContext1Vtbl *)of_the_glue(This))->VideoProcessorGetStreamMirror(This, pVideoProcessor, StreamIndex, pEnable, pFlipHorizontal, pFlipVertical);
    handing_out("ID3D11VideoContext1::VideoProcessorGetStreamMirror");
    ONE("pEnable", pEnable, note_signed(((const int32_t *)pEnable)[0]));
    ONE("pFlipHorizontal", pFlipHorizontal, note_signed(((const int32_t *)pFlipHorizontal)[0]));
    ONE("pFlipVertical", pFlipVertical, note_signed(((const int32_t *)pFlipVertical)[0]));
}

static int32_t STDMETHODCALLTYPE between_ID3D11VideoContext1_VideoProcessorGetBehaviorHints(void *This, void * pVideoProcessor, uint32_t OutputWidth, uint32_t OutputHeight, int32_t OutputFormat, uint32_t StreamCount, void * pStreams, void * pBehaviorHints) {
    giving("ID3D11VideoContext1::VideoProcessorGetBehaviorHints");
    VALUE("This", note_object(This));
    VALUE("pVideoProcessor", note_object(pVideoProcessor));
    VALUE("OutputWidth", note_unsigned(OutputWidth));
    VALUE("OutputHeight", note_unsigned(OutputHeight));
    VALUE("OutputFormat", note_signed(OutputFormat));
    VALUE("StreamCount", note_unsigned(StreamCount));
    EACH("pStreams", pStreams, StreamCount, read_D3D11_VIDEO_PROCESSOR_STREAM_BEHAVIOR_HINT(&((const D3D11_VIDEO_PROCESSOR_STREAM_BEHAVIOR_HINT *)pStreams)[at]));
    int32_t answer = ((const ID3D11VideoContext1Vtbl *)of_the_glue(This))->VideoProcessorGetBehaviorHints(This, pVideoProcessor, OutputWidth, OutputHeight, OutputFormat, StreamCount, pStreams, pBehaviorHints);
    handing_out("ID3D11VideoContext1::VideoProcessorGetBehaviorHints");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("pBehaviorHints", pBehaviorHints, note_unsigned(((const uint32_t *)pBehaviorHints)[0]));
    return answer;
}

static void STDMETHODCALLTYPE between_ID3D11VideoDecoderOutputView_GetDesc(void *This, void * pDesc) {
    giving("ID3D11VideoDecoderOutputView::GetDesc");
    VALUE("This", note_object(This));
    ((const ID3D11VideoDecoderOutputViewVtbl *)of_the_glue(This))->GetDesc(This, pDesc);
    handing_out("ID3D11VideoDecoderOutputView::GetDesc");
    ONE("pDesc", pDesc, read_D3D11_VIDEO_DECODER_OUTPUT_VIEW_DESC(&((const D3D11_VIDEO_DECODER_OUTPUT_VIEW_DESC *)pDesc)[0]));
}

static int32_t STDMETHODCALLTYPE between_ID3D11VideoDevice2_CheckFeatureSupport(void *This, int32_t Feature, void * pFeatureSupportData, uint32_t FeatureSupportDataSize) {
    giving("ID3D11VideoDevice2::CheckFeatureSupport");
    VALUE("This", note_object(This));
    VALUE("Feature", note_signed(Feature));
    ROOM("pFeatureSupportData", pFeatureSupportData, FeatureSupportDataSize);
    VALUE("FeatureSupportDataSize", note_unsigned(FeatureSupportDataSize));
    int32_t answer = ((const ID3D11VideoDevice2Vtbl *)of_the_glue(This))->CheckFeatureSupport(This, Feature, pFeatureSupportData, FeatureSupportDataSize);
    handing_out("ID3D11VideoDevice2::CheckFeatureSupport");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    EACH("pFeatureSupportData", pFeatureSupportData, FeatureSupportDataSize, note_unsigned(((const uint8_t *)pFeatureSupportData)[at]));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11VideoDevice2_NegotiateCryptoSessionKeyExchangeMT(void *This, void * pCryptoSession, int32_t flags, uint32_t DataSize, void * pData) {
    giving("ID3D11VideoDevice2::NegotiateCryptoSessionKeyExchangeMT");
    VALUE("This", note_object(This));
    VALUE("pCryptoSession", note_object(pCryptoSession));
    VALUE("flags", note_signed(flags));
    VALUE("DataSize", note_unsigned(DataSize));
    EACH("pData", pData, DataSize, note_unsigned(((const uint8_t *)pData)[at]));
    int32_t answer = ((const ID3D11VideoDevice2Vtbl *)of_the_glue(This))->NegotiateCryptoSessionKeyExchangeMT(This, pCryptoSession, flags, DataSize, pData);
    handing_out("ID3D11VideoDevice2::NegotiateCryptoSessionKeyExchangeMT");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    EACH("pData", pData, DataSize, note_unsigned(((const uint8_t *)pData)[at]));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11VideoProcessorEnumerator1_CheckVideoProcessorFormatConversion(void *This, int32_t InputFormat, int32_t InputColorSpace, int32_t OutputFormat, int32_t OutputColorSpace, void * pSupported) {
    giving("ID3D11VideoProcessorEnumerator1::CheckVideoProcessorFormatConversion");
    VALUE("This", note_object(This));
    VALUE("InputFormat", note_signed(InputFormat));
    VALUE("InputColorSpace", note_signed(InputColorSpace));
    VALUE("OutputFormat", note_signed(OutputFormat));
    VALUE("OutputColorSpace", note_signed(OutputColorSpace));
    int32_t answer = ((const ID3D11VideoProcessorEnumerator1Vtbl *)of_the_glue(This))->CheckVideoProcessorFormatConversion(This, InputFormat, InputColorSpace, OutputFormat, OutputColorSpace, pSupported);
    handing_out("ID3D11VideoProcessorEnumerator1::CheckVideoProcessorFormatConversion");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("pSupported", pSupported, note_signed(((const int32_t *)pSupported)[0]));
    return answer;
}

static void STDMETHODCALLTYPE between_ID3D11VideoProcessorInputView_GetDesc(void *This, void * pDesc) {
    giving("ID3D11VideoProcessorInputView::GetDesc");
    VALUE("This", note_object(This));
    ((const ID3D11VideoProcessorInputViewVtbl *)of_the_glue(This))->GetDesc(This, pDesc);
    handing_out("ID3D11VideoProcessorInputView::GetDesc");
    ONE("pDesc", pDesc, read_D3D11_VIDEO_PROCESSOR_INPUT_VIEW_DESC(&((const D3D11_VIDEO_PROCESSOR_INPUT_VIEW_DESC *)pDesc)[0]));
}

static void STDMETHODCALLTYPE between_ID3D11VideoProcessorOutputView_GetDesc(void *This, void * pDesc) {
    giving("ID3D11VideoProcessorOutputView::GetDesc");
    VALUE("This", note_object(This));
    ((const ID3D11VideoProcessorOutputViewVtbl *)of_the_glue(This))->GetDesc(This, pDesc);
    handing_out("ID3D11VideoProcessorOutputView::GetDesc");
    ONE("pDesc", pDesc, read_D3D11_VIDEO_PROCESSOR_OUTPUT_VIEW_DESC(&((const D3D11_VIDEO_PROCESSOR_OUTPUT_VIEW_DESC *)pDesc)[0]));
}

static int32_t STDMETHODCALLTYPE between_ID3D11Device3_CreateTexture2D1(void *This, void * pDesc1, void * pInitialData, void * ppTexture2D) {
    giving("ID3D11Device3::CreateTexture2D1");
    VALUE("This", note_object(This));
    ONE("pDesc1", pDesc1, read_D3D11_TEXTURE2D_DESC1(&((const D3D11_TEXTURE2D_DESC1 *)pDesc1)[0]));
    ONE("pInitialData", pInitialData, read_D3D11_SUBRESOURCE_DATA(&((const D3D11_SUBRESOURCE_DATA *)pInitialData)[0]));
    int32_t answer = ((const ID3D11Device3Vtbl *)of_the_glue(This))->CreateTexture2D1(This, pDesc1, pInitialData, ppTexture2D);
    handing_out("ID3D11Device3::CreateTexture2D1");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("ppTexture2D", ppTexture2D, note_object(((void *const *)ppTexture2D)[0]));
    ADOPT(ppTexture2D, 1, &IID_ID3D11Texture2D1);
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11Device3_CreateTexture3D1(void *This, void * pDesc1, void * pInitialData, void * ppTexture3D) {
    giving("ID3D11Device3::CreateTexture3D1");
    VALUE("This", note_object(This));
    ONE("pDesc1", pDesc1, read_D3D11_TEXTURE3D_DESC1(&((const D3D11_TEXTURE3D_DESC1 *)pDesc1)[0]));
    ONE("pInitialData", pInitialData, read_D3D11_SUBRESOURCE_DATA(&((const D3D11_SUBRESOURCE_DATA *)pInitialData)[0]));
    int32_t answer = ((const ID3D11Device3Vtbl *)of_the_glue(This))->CreateTexture3D1(This, pDesc1, pInitialData, ppTexture3D);
    handing_out("ID3D11Device3::CreateTexture3D1");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("ppTexture3D", ppTexture3D, note_object(((void *const *)ppTexture3D)[0]));
    ADOPT(ppTexture3D, 1, &IID_ID3D11Texture3D1);
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11Device3_CreateRasterizerState2(void *This, void * pRasterizerDesc, void * ppRasterizerState) {
    giving("ID3D11Device3::CreateRasterizerState2");
    VALUE("This", note_object(This));
    ONE("pRasterizerDesc", pRasterizerDesc, read_D3D11_RASTERIZER_DESC2(&((const D3D11_RASTERIZER_DESC2 *)pRasterizerDesc)[0]));
    int32_t answer = ((const ID3D11Device3Vtbl *)of_the_glue(This))->CreateRasterizerState2(This, pRasterizerDesc, ppRasterizerState);
    handing_out("ID3D11Device3::CreateRasterizerState2");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("ppRasterizerState", ppRasterizerState, note_object(((void *const *)ppRasterizerState)[0]));
    ADOPT(ppRasterizerState, 1, &IID_ID3D11RasterizerState2);
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11Device3_CreateShaderResourceView1(void *This, void * pResource, void * pDesc1, void * ppSRView1) {
    giving("ID3D11Device3::CreateShaderResourceView1");
    VALUE("This", note_object(This));
    VALUE("pResource", note_object(pResource));
    ONE("pDesc1", pDesc1, read_D3D11_SHADER_RESOURCE_VIEW_DESC1(&((const D3D11_SHADER_RESOURCE_VIEW_DESC1 *)pDesc1)[0]));
    int32_t answer = ((const ID3D11Device3Vtbl *)of_the_glue(This))->CreateShaderResourceView1(This, pResource, pDesc1, ppSRView1);
    handing_out("ID3D11Device3::CreateShaderResourceView1");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("ppSRView1", ppSRView1, note_object(((void *const *)ppSRView1)[0]));
    ADOPT(ppSRView1, 1, &IID_ID3D11ShaderResourceView1);
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11Device3_CreateUnorderedAccessView1(void *This, void * pResource, void * pDesc1, void * ppUAView1) {
    giving("ID3D11Device3::CreateUnorderedAccessView1");
    VALUE("This", note_object(This));
    VALUE("pResource", note_object(pResource));
    ONE("pDesc1", pDesc1, read_D3D11_UNORDERED_ACCESS_VIEW_DESC1(&((const D3D11_UNORDERED_ACCESS_VIEW_DESC1 *)pDesc1)[0]));
    int32_t answer = ((const ID3D11Device3Vtbl *)of_the_glue(This))->CreateUnorderedAccessView1(This, pResource, pDesc1, ppUAView1);
    handing_out("ID3D11Device3::CreateUnorderedAccessView1");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("ppUAView1", ppUAView1, note_object(((void *const *)ppUAView1)[0]));
    ADOPT(ppUAView1, 1, &IID_ID3D11UnorderedAccessView1);
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11Device3_CreateRenderTargetView1(void *This, void * pResource, void * pDesc1, void * ppRTView1) {
    giving("ID3D11Device3::CreateRenderTargetView1");
    VALUE("This", note_object(This));
    VALUE("pResource", note_object(pResource));
    ONE("pDesc1", pDesc1, read_D3D11_RENDER_TARGET_VIEW_DESC1(&((const D3D11_RENDER_TARGET_VIEW_DESC1 *)pDesc1)[0]));
    int32_t answer = ((const ID3D11Device3Vtbl *)of_the_glue(This))->CreateRenderTargetView1(This, pResource, pDesc1, ppRTView1);
    handing_out("ID3D11Device3::CreateRenderTargetView1");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("ppRTView1", ppRTView1, note_object(((void *const *)ppRTView1)[0]));
    ADOPT(ppRTView1, 1, &IID_ID3D11RenderTargetView1);
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11Device3_CreateQuery1(void *This, void * pQueryDesc1, void * ppQuery1) {
    giving("ID3D11Device3::CreateQuery1");
    VALUE("This", note_object(This));
    ONE("pQueryDesc1", pQueryDesc1, read_D3D11_QUERY_DESC1(&((const D3D11_QUERY_DESC1 *)pQueryDesc1)[0]));
    int32_t answer = ((const ID3D11Device3Vtbl *)of_the_glue(This))->CreateQuery1(This, pQueryDesc1, ppQuery1);
    handing_out("ID3D11Device3::CreateQuery1");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("ppQuery1", ppQuery1, note_object(((void *const *)ppQuery1)[0]));
    ADOPT(ppQuery1, 1, &IID_ID3D11Query1);
    return answer;
}

static void STDMETHODCALLTYPE between_ID3D11Device3_GetImmediateContext3(void *This, void * ppImmediateContext) {
    giving("ID3D11Device3::GetImmediateContext3");
    VALUE("This", note_object(This));
    ((const ID3D11Device3Vtbl *)of_the_glue(This))->GetImmediateContext3(This, ppImmediateContext);
    handing_out("ID3D11Device3::GetImmediateContext3");
    ONE("ppImmediateContext", ppImmediateContext, note_object(((void *const *)ppImmediateContext)[0]));
    ADOPT(ppImmediateContext, 1, &IID_ID3D11DeviceContext3);
}

static int32_t STDMETHODCALLTYPE between_ID3D11Device3_CreateDeferredContext3(void *This, uint32_t ContextFlags, void * ppDeferredContext) {
    giving("ID3D11Device3::CreateDeferredContext3");
    VALUE("This", note_object(This));
    VALUE("ContextFlags", note_unsigned(ContextFlags));
    int32_t answer = ((const ID3D11Device3Vtbl *)of_the_glue(This))->CreateDeferredContext3(This, ContextFlags, ppDeferredContext);
    handing_out("ID3D11Device3::CreateDeferredContext3");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("ppDeferredContext", ppDeferredContext, note_object(((void *const *)ppDeferredContext)[0]));
    ADOPT(ppDeferredContext, 1, &IID_ID3D11DeviceContext3);
    return answer;
}

static void STDMETHODCALLTYPE between_ID3D11Device3_WriteToSubresource(void *This, void * pDstResource, uint32_t DstSubresource, void * pDstBox, void * pSrcData, uint32_t SrcRowPitch, uint32_t SrcDepthPitch) {
    giving("ID3D11Device3::WriteToSubresource");
    VALUE("This", note_object(This));
    VALUE("pDstResource", note_object(pDstResource));
    VALUE("DstSubresource", note_unsigned(DstSubresource));
    ONE("pDstBox", pDstBox, read_D3D11_BOX(&((const D3D11_BOX *)pDstBox)[0]));
    VALUE("pSrcData", note_memory(pSrcData));
    VALUE("SrcRowPitch", note_unsigned(SrcRowPitch));
    VALUE("SrcDepthPitch", note_unsigned(SrcDepthPitch));
    ((const ID3D11Device3Vtbl *)of_the_glue(This))->WriteToSubresource(This, pDstResource, DstSubresource, pDstBox, pSrcData, SrcRowPitch, SrcDepthPitch);
    handing_out("ID3D11Device3::WriteToSubresource");
}

static void STDMETHODCALLTYPE between_ID3D11Device3_ReadFromSubresource(void *This, void * pDstData, uint32_t DstRowPitch, uint32_t DstDepthPitch, void * pSrcResource, uint32_t SrcSubresource, void * pSrcBox) {
    giving("ID3D11Device3::ReadFromSubresource");
    VALUE("This", note_object(This));
    VALUE("DstRowPitch", note_unsigned(DstRowPitch));
    VALUE("DstDepthPitch", note_unsigned(DstDepthPitch));
    VALUE("pSrcResource", note_object(pSrcResource));
    VALUE("SrcSubresource", note_unsigned(SrcSubresource));
    ONE("pSrcBox", pSrcBox, read_D3D11_BOX(&((const D3D11_BOX *)pSrcBox)[0]));
    ((const ID3D11Device3Vtbl *)of_the_glue(This))->ReadFromSubresource(This, pDstData, DstRowPitch, DstDepthPitch, pSrcResource, SrcSubresource, pSrcBox);
    handing_out("ID3D11Device3::ReadFromSubresource");
    VALUE("pDstData", note_memory(pDstData));
}

static int32_t STDMETHODCALLTYPE between_ID3D11DeviceContext2_UpdateTileMappings(void *This, void * pTiledResource, uint32_t NumTiledResourceRegions, void * pTiledResourceRegionStartCoordinates, void * pTiledResourceRegionSizes, void * pTilePool, uint32_t NumRanges, void * pRangeFlags, void * pTilePoolStartOffsets, void * pRangeTileCounts, uint32_t Flags) {
    giving("ID3D11DeviceContext2::UpdateTileMappings");
    VALUE("This", note_object(This));
    VALUE("pTiledResource", note_object(pTiledResource));
    VALUE("NumTiledResourceRegions", note_unsigned(NumTiledResourceRegions));
    EACH("pTiledResourceRegionStartCoordinates", pTiledResourceRegionStartCoordinates, NumTiledResourceRegions, read_D3D11_TILED_RESOURCE_COORDINATE(&((const D3D11_TILED_RESOURCE_COORDINATE *)pTiledResourceRegionStartCoordinates)[at]));
    EACH("pTiledResourceRegionSizes", pTiledResourceRegionSizes, NumTiledResourceRegions, read_D3D11_TILE_REGION_SIZE(&((const D3D11_TILE_REGION_SIZE *)pTiledResourceRegionSizes)[at]));
    VALUE("pTilePool", note_object(pTilePool));
    VALUE("NumRanges", note_unsigned(NumRanges));
    EACH("pRangeFlags", pRangeFlags, NumRanges, note_unsigned(((const uint32_t *)pRangeFlags)[at]));
    EACH("pTilePoolStartOffsets", pTilePoolStartOffsets, NumRanges, note_unsigned(((const uint32_t *)pTilePoolStartOffsets)[at]));
    EACH("pRangeTileCounts", pRangeTileCounts, NumRanges, note_unsigned(((const uint32_t *)pRangeTileCounts)[at]));
    VALUE("Flags", note_unsigned(Flags));
    int32_t answer = ((const ID3D11DeviceContext2Vtbl *)of_the_glue(This))->UpdateTileMappings(This, pTiledResource, NumTiledResourceRegions, pTiledResourceRegionStartCoordinates, pTiledResourceRegionSizes, pTilePool, NumRanges, pRangeFlags, pTilePoolStartOffsets, pRangeTileCounts, Flags);
    handing_out("ID3D11DeviceContext2::UpdateTileMappings");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11DeviceContext2_CopyTileMappings(void *This, void * pDestTiledResource, void * pDestRegionStartCoordinate, void * pSourceTiledResource, void * pSourceRegionStartCoordinate, void * pTileRegionSize, uint32_t Flags) {
    giving("ID3D11DeviceContext2::CopyTileMappings");
    VALUE("This", note_object(This));
    VALUE("pDestTiledResource", note_object(pDestTiledResource));
    ONE("pDestRegionStartCoordinate", pDestRegionStartCoordinate, read_D3D11_TILED_RESOURCE_COORDINATE(&((const D3D11_TILED_RESOURCE_COORDINATE *)pDestRegionStartCoordinate)[0]));
    VALUE("pSourceTiledResource", note_object(pSourceTiledResource));
    ONE("pSourceRegionStartCoordinate", pSourceRegionStartCoordinate, read_D3D11_TILED_RESOURCE_COORDINATE(&((const D3D11_TILED_RESOURCE_COORDINATE *)pSourceRegionStartCoordinate)[0]));
    ONE("pTileRegionSize", pTileRegionSize, read_D3D11_TILE_REGION_SIZE(&((const D3D11_TILE_REGION_SIZE *)pTileRegionSize)[0]));
    VALUE("Flags", note_unsigned(Flags));
    int32_t answer = ((const ID3D11DeviceContext2Vtbl *)of_the_glue(This))->CopyTileMappings(This, pDestTiledResource, pDestRegionStartCoordinate, pSourceTiledResource, pSourceRegionStartCoordinate, pTileRegionSize, Flags);
    handing_out("ID3D11DeviceContext2::CopyTileMappings");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext2_CopyTiles(void *This, void * pTiledResource, void * pTileRegionStartCoordinate, void * pTileRegionSize, void * pBuffer, uint64_t BufferStartOffsetInBytes, uint32_t Flags) {
    giving("ID3D11DeviceContext2::CopyTiles");
    VALUE("This", note_object(This));
    VALUE("pTiledResource", note_object(pTiledResource));
    ONE("pTileRegionStartCoordinate", pTileRegionStartCoordinate, read_D3D11_TILED_RESOURCE_COORDINATE(&((const D3D11_TILED_RESOURCE_COORDINATE *)pTileRegionStartCoordinate)[0]));
    ONE("pTileRegionSize", pTileRegionSize, read_D3D11_TILE_REGION_SIZE(&((const D3D11_TILE_REGION_SIZE *)pTileRegionSize)[0]));
    VALUE("pBuffer", note_object(pBuffer));
    VALUE("BufferStartOffsetInBytes", note_unsigned(BufferStartOffsetInBytes));
    VALUE("Flags", note_unsigned(Flags));
    ((const ID3D11DeviceContext2Vtbl *)of_the_glue(This))->CopyTiles(This, pTiledResource, pTileRegionStartCoordinate, pTileRegionSize, pBuffer, BufferStartOffsetInBytes, Flags);
    handing_out("ID3D11DeviceContext2::CopyTiles");
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext2_UpdateTiles(void *This, void * pDestTiledResource, void * pDestTileRegionStartCoordinate, void * pDestTileRegionSize, void * pSourceTileData, uint32_t Flags) {
    giving("ID3D11DeviceContext2::UpdateTiles");
    VALUE("This", note_object(This));
    VALUE("pDestTiledResource", note_object(pDestTiledResource));
    ONE("pDestTileRegionStartCoordinate", pDestTileRegionStartCoordinate, read_D3D11_TILED_RESOURCE_COORDINATE(&((const D3D11_TILED_RESOURCE_COORDINATE *)pDestTileRegionStartCoordinate)[0]));
    ONE("pDestTileRegionSize", pDestTileRegionSize, read_D3D11_TILE_REGION_SIZE(&((const D3D11_TILE_REGION_SIZE *)pDestTileRegionSize)[0]));
    VALUE("pSourceTileData", note_memory(pSourceTileData));
    VALUE("Flags", note_unsigned(Flags));
    ((const ID3D11DeviceContext2Vtbl *)of_the_glue(This))->UpdateTiles(This, pDestTiledResource, pDestTileRegionStartCoordinate, pDestTileRegionSize, pSourceTileData, Flags);
    handing_out("ID3D11DeviceContext2::UpdateTiles");
}

static int32_t STDMETHODCALLTYPE between_ID3D11DeviceContext2_ResizeTilePool(void *This, void * pTilePool, uint64_t NewSizeInBytes) {
    giving("ID3D11DeviceContext2::ResizeTilePool");
    VALUE("This", note_object(This));
    VALUE("pTilePool", note_object(pTilePool));
    VALUE("NewSizeInBytes", note_unsigned(NewSizeInBytes));
    int32_t answer = ((const ID3D11DeviceContext2Vtbl *)of_the_glue(This))->ResizeTilePool(This, pTilePool, NewSizeInBytes);
    handing_out("ID3D11DeviceContext2::ResizeTilePool");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext2_TiledResourceBarrier(void *This, void * pTiledResourceOrViewAccessBeforeBarrier, void * pTiledResourceOrViewAccessAfterBarrier) {
    giving("ID3D11DeviceContext2::TiledResourceBarrier");
    VALUE("This", note_object(This));
    VALUE("pTiledResourceOrViewAccessBeforeBarrier", note_object(pTiledResourceOrViewAccessBeforeBarrier));
    VALUE("pTiledResourceOrViewAccessAfterBarrier", note_object(pTiledResourceOrViewAccessAfterBarrier));
    ((const ID3D11DeviceContext2Vtbl *)of_the_glue(This))->TiledResourceBarrier(This, pTiledResourceOrViewAccessBeforeBarrier, pTiledResourceOrViewAccessAfterBarrier);
    handing_out("ID3D11DeviceContext2::TiledResourceBarrier");
}

static int32_t STDMETHODCALLTYPE between_ID3D11DeviceContext2_IsAnnotationEnabled(void *This) {
    giving("ID3D11DeviceContext2::IsAnnotationEnabled");
    VALUE("This", note_object(This));
    int32_t answer = ((const ID3D11DeviceContext2Vtbl *)of_the_glue(This))->IsAnnotationEnabled(This);
    handing_out("ID3D11DeviceContext2::IsAnnotationEnabled");
    VALUE("return", note_signed(answer));
    return answer;
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext2_SetMarkerInt(void *This, void * pLabel, int32_t Data) {
    giving("ID3D11DeviceContext2::SetMarkerInt");
    VALUE("This", note_object(This));
    VALUE("pLabel", note_units(pLabel));
    VALUE("Data", note_signed(Data));
    ((const ID3D11DeviceContext2Vtbl *)of_the_glue(This))->SetMarkerInt(This, pLabel, Data);
    handing_out("ID3D11DeviceContext2::SetMarkerInt");
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext2_BeginEventInt(void *This, void * pLabel, int32_t Data) {
    giving("ID3D11DeviceContext2::BeginEventInt");
    VALUE("This", note_object(This));
    VALUE("pLabel", note_units(pLabel));
    VALUE("Data", note_signed(Data));
    ((const ID3D11DeviceContext2Vtbl *)of_the_glue(This))->BeginEventInt(This, pLabel, Data);
    handing_out("ID3D11DeviceContext2::BeginEventInt");
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext2_EndEvent(void *This) {
    giving("ID3D11DeviceContext2::EndEvent");
    VALUE("This", note_object(This));
    ((const ID3D11DeviceContext2Vtbl *)of_the_glue(This))->EndEvent(This);
    handing_out("ID3D11DeviceContext2::EndEvent");
}

static void STDMETHODCALLTYPE between_ID3D11Query1_GetDesc1(void *This, void * pDesc1) {
    giving("ID3D11Query1::GetDesc1");
    VALUE("This", note_object(This));
    ((const ID3D11Query1Vtbl *)of_the_glue(This))->GetDesc1(This, pDesc1);
    handing_out("ID3D11Query1::GetDesc1");
    ONE("pDesc1", pDesc1, read_D3D11_QUERY_DESC1(&((const D3D11_QUERY_DESC1 *)pDesc1)[0]));
}

static void STDMETHODCALLTYPE between_ID3D11RasterizerState2_GetDesc2(void *This, void * pDesc) {
    giving("ID3D11RasterizerState2::GetDesc2");
    VALUE("This", note_object(This));
    ((const ID3D11RasterizerState2Vtbl *)of_the_glue(This))->GetDesc2(This, pDesc);
    handing_out("ID3D11RasterizerState2::GetDesc2");
    ONE("pDesc", pDesc, read_D3D11_RASTERIZER_DESC2(&((const D3D11_RASTERIZER_DESC2 *)pDesc)[0]));
}

static void STDMETHODCALLTYPE between_ID3D11RenderTargetView1_GetDesc1(void *This, void * pDesc1) {
    giving("ID3D11RenderTargetView1::GetDesc1");
    VALUE("This", note_object(This));
    ((const ID3D11RenderTargetView1Vtbl *)of_the_glue(This))->GetDesc1(This, pDesc1);
    handing_out("ID3D11RenderTargetView1::GetDesc1");
    ONE("pDesc1", pDesc1, read_D3D11_RENDER_TARGET_VIEW_DESC1(&((const D3D11_RENDER_TARGET_VIEW_DESC1 *)pDesc1)[0]));
}

static void STDMETHODCALLTYPE between_ID3D11ShaderResourceView1_GetDesc1(void *This, void * pDesc1) {
    giving("ID3D11ShaderResourceView1::GetDesc1");
    VALUE("This", note_object(This));
    ((const ID3D11ShaderResourceView1Vtbl *)of_the_glue(This))->GetDesc1(This, pDesc1);
    handing_out("ID3D11ShaderResourceView1::GetDesc1");
    ONE("pDesc1", pDesc1, read_D3D11_SHADER_RESOURCE_VIEW_DESC1(&((const D3D11_SHADER_RESOURCE_VIEW_DESC1 *)pDesc1)[0]));
}

static void STDMETHODCALLTYPE between_ID3D11Texture2D1_GetDesc1(void *This, void * pDesc) {
    giving("ID3D11Texture2D1::GetDesc1");
    VALUE("This", note_object(This));
    ((const ID3D11Texture2D1Vtbl *)of_the_glue(This))->GetDesc1(This, pDesc);
    handing_out("ID3D11Texture2D1::GetDesc1");
    ONE("pDesc", pDesc, read_D3D11_TEXTURE2D_DESC1(&((const D3D11_TEXTURE2D_DESC1 *)pDesc)[0]));
}

static void STDMETHODCALLTYPE between_ID3D11Texture3D1_GetDesc1(void *This, void * pDesc) {
    giving("ID3D11Texture3D1::GetDesc1");
    VALUE("This", note_object(This));
    ((const ID3D11Texture3D1Vtbl *)of_the_glue(This))->GetDesc1(This, pDesc);
    handing_out("ID3D11Texture3D1::GetDesc1");
    ONE("pDesc", pDesc, read_D3D11_TEXTURE3D_DESC1(&((const D3D11_TEXTURE3D_DESC1 *)pDesc)[0]));
}

static void STDMETHODCALLTYPE between_ID3D11UnorderedAccessView1_GetDesc1(void *This, void * pDesc1) {
    giving("ID3D11UnorderedAccessView1::GetDesc1");
    VALUE("This", note_object(This));
    ((const ID3D11UnorderedAccessView1Vtbl *)of_the_glue(This))->GetDesc1(This, pDesc1);
    handing_out("ID3D11UnorderedAccessView1::GetDesc1");
    ONE("pDesc1", pDesc1, read_D3D11_UNORDERED_ACCESS_VIEW_DESC1(&((const D3D11_UNORDERED_ACCESS_VIEW_DESC1 *)pDesc1)[0]));
}

static void STDMETHODCALLTYPE between_ID3D11VideoContext2_VideoProcessorSetOutputHDRMetaData(void *This, void * pVideoProcessor, int32_t Type, uint32_t Size, void * pHDRMetaData) {
    giving("ID3D11VideoContext2::VideoProcessorSetOutputHDRMetaData");
    VALUE("This", note_object(This));
    VALUE("pVideoProcessor", note_object(pVideoProcessor));
    VALUE("Type", note_signed(Type));
    VALUE("Size", note_unsigned(Size));
    EACH("pHDRMetaData", pHDRMetaData, Size, note_unsigned(((const uint8_t *)pHDRMetaData)[at]));
    ((const ID3D11VideoContext2Vtbl *)of_the_glue(This))->VideoProcessorSetOutputHDRMetaData(This, pVideoProcessor, Type, Size, pHDRMetaData);
    handing_out("ID3D11VideoContext2::VideoProcessorSetOutputHDRMetaData");
}

static void STDMETHODCALLTYPE between_ID3D11VideoContext2_VideoProcessorGetOutputHDRMetaData(void *This, void * pVideoProcessor, void * pType, uint32_t Size, void * pMetaData) {
    giving("ID3D11VideoContext2::VideoProcessorGetOutputHDRMetaData");
    VALUE("This", note_object(This));
    VALUE("pVideoProcessor", note_object(pVideoProcessor));
    VALUE("Size", note_unsigned(Size));
    ROOM("pMetaData", pMetaData, Size);
    ((const ID3D11VideoContext2Vtbl *)of_the_glue(This))->VideoProcessorGetOutputHDRMetaData(This, pVideoProcessor, pType, Size, pMetaData);
    handing_out("ID3D11VideoContext2::VideoProcessorGetOutputHDRMetaData");
    ONE("pType", pType, note_signed(((const int32_t *)pType)[0]));
    EACH("pMetaData", pMetaData, Size, note_unsigned(((const uint8_t *)pMetaData)[at]));
}

static void STDMETHODCALLTYPE between_ID3D11VideoContext2_VideoProcessorSetStreamHDRMetaData(void *This, void * pVideoProcessor, uint32_t StreamIndex, int32_t Type, uint32_t Size, void * pHDRMetaData) {
    giving("ID3D11VideoContext2::VideoProcessorSetStreamHDRMetaData");
    VALUE("This", note_object(This));
    VALUE("pVideoProcessor", note_object(pVideoProcessor));
    VALUE("StreamIndex", note_unsigned(StreamIndex));
    VALUE("Type", note_signed(Type));
    VALUE("Size", note_unsigned(Size));
    EACH("pHDRMetaData", pHDRMetaData, Size, note_unsigned(((const uint8_t *)pHDRMetaData)[at]));
    ((const ID3D11VideoContext2Vtbl *)of_the_glue(This))->VideoProcessorSetStreamHDRMetaData(This, pVideoProcessor, StreamIndex, Type, Size, pHDRMetaData);
    handing_out("ID3D11VideoContext2::VideoProcessorSetStreamHDRMetaData");
}

static void STDMETHODCALLTYPE between_ID3D11VideoContext2_VideoProcessorGetStreamHDRMetaData(void *This, void * pVideoProcessor, uint32_t StreamIndex, void * pType, uint32_t Size, void * pMetaData) {
    giving("ID3D11VideoContext2::VideoProcessorGetStreamHDRMetaData");
    VALUE("This", note_object(This));
    VALUE("pVideoProcessor", note_object(pVideoProcessor));
    VALUE("StreamIndex", note_unsigned(StreamIndex));
    VALUE("Size", note_unsigned(Size));
    ROOM("pMetaData", pMetaData, Size);
    ((const ID3D11VideoContext2Vtbl *)of_the_glue(This))->VideoProcessorGetStreamHDRMetaData(This, pVideoProcessor, StreamIndex, pType, Size, pMetaData);
    handing_out("ID3D11VideoContext2::VideoProcessorGetStreamHDRMetaData");
    ONE("pType", pType, note_signed(((const int32_t *)pType)[0]));
    EACH("pMetaData", pMetaData, Size, note_unsigned(((const uint8_t *)pMetaData)[at]));
}

static int32_t STDMETHODCALLTYPE between_ID3D11Device4_RegisterDeviceRemovedEvent(void *This, void * hEvent, void * pdwCookie) {
    giving("ID3D11Device4::RegisterDeviceRemovedEvent");
    VALUE("This", note_object(This));
    VALUE("hEvent", note_unsigned((uintptr_t)hEvent));
    int32_t answer = ((const ID3D11Device4Vtbl *)of_the_glue(This))->RegisterDeviceRemovedEvent(This, hEvent, pdwCookie);
    handing_out("ID3D11Device4::RegisterDeviceRemovedEvent");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("pdwCookie", pdwCookie, note_unsigned(((const uint32_t *)pdwCookie)[0]));
    return answer;
}

static void STDMETHODCALLTYPE between_ID3D11Device4_UnregisterDeviceRemoved(void *This, uint32_t dwCookie) {
    giving("ID3D11Device4::UnregisterDeviceRemoved");
    VALUE("This", note_object(This));
    VALUE("dwCookie", note_unsigned(dwCookie));
    ((const ID3D11Device4Vtbl *)of_the_glue(This))->UnregisterDeviceRemoved(This, dwCookie);
    handing_out("ID3D11Device4::UnregisterDeviceRemoved");
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext3_Flush1(void *This, int32_t ContextType, void * hEvent) {
    giving("ID3D11DeviceContext3::Flush1");
    VALUE("This", note_object(This));
    VALUE("ContextType", note_signed(ContextType));
    VALUE("hEvent", note_unsigned((uintptr_t)hEvent));
    ((const ID3D11DeviceContext3Vtbl *)of_the_glue(This))->Flush1(This, ContextType, hEvent);
    handing_out("ID3D11DeviceContext3::Flush1");
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext3_SetHardwareProtectionState(void *This, int32_t HwProtectionEnable) {
    giving("ID3D11DeviceContext3::SetHardwareProtectionState");
    VALUE("This", note_object(This));
    VALUE("HwProtectionEnable", note_signed(HwProtectionEnable));
    ((const ID3D11DeviceContext3Vtbl *)of_the_glue(This))->SetHardwareProtectionState(This, HwProtectionEnable);
    handing_out("ID3D11DeviceContext3::SetHardwareProtectionState");
}

static void STDMETHODCALLTYPE between_ID3D11DeviceContext3_GetHardwareProtectionState(void *This, void * pHwProtectionEnable) {
    giving("ID3D11DeviceContext3::GetHardwareProtectionState");
    VALUE("This", note_object(This));
    ((const ID3D11DeviceContext3Vtbl *)of_the_glue(This))->GetHardwareProtectionState(This, pHwProtectionEnable);
    handing_out("ID3D11DeviceContext3::GetHardwareProtectionState");
    ONE("pHwProtectionEnable", pHwProtectionEnable, note_signed(((const int32_t *)pHwProtectionEnable)[0]));
}

static int32_t STDMETHODCALLTYPE between_ID3D11VideoContext3_DecoderBeginFrame1(void *This, void * pDecoder, void * pView, uint32_t ContentKeySize, void * pContentKey, uint32_t NumComponentHistograms, void * pHistogramOffsets, void * ppHistogramBuffers) {
    giving("ID3D11VideoContext3::DecoderBeginFrame1");
    VALUE("This", note_object(This));
    VALUE("pDecoder", note_object(pDecoder));
    VALUE("pView", note_object(pView));
    VALUE("ContentKeySize", note_unsigned(ContentKeySize));
    EACH("pContentKey", pContentKey, ContentKeySize, note_unsigned(((const uint8_t *)pContentKey)[at]));
    VALUE("NumComponentHistograms", note_unsigned(NumComponentHistograms));
    EACH("pHistogramOffsets", pHistogramOffsets, NumComponentHistograms, note_unsigned(((const uint32_t *)pHistogramOffsets)[at]));
    EACH("ppHistogramBuffers", ppHistogramBuffers, NumComponentHistograms, note_object(((void *const *)ppHistogramBuffers)[at]));
    int32_t answer = ((const ID3D11VideoContext3Vtbl *)of_the_glue(This))->DecoderBeginFrame1(This, pDecoder, pView, ContentKeySize, pContentKey, NumComponentHistograms, pHistogramOffsets, ppHistogramBuffers);
    handing_out("ID3D11VideoContext3::DecoderBeginFrame1");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11VideoContext3_SubmitDecoderBuffers2(void *This, void * pDecoder, uint32_t NumBuffers, void * pBufferDesc) {
    giving("ID3D11VideoContext3::SubmitDecoderBuffers2");
    VALUE("This", note_object(This));
    VALUE("pDecoder", note_object(pDecoder));
    VALUE("NumBuffers", note_unsigned(NumBuffers));
    EACH("pBufferDesc", pBufferDesc, NumBuffers, read_D3D11_VIDEO_DECODER_BUFFER_DESC2(&((const D3D11_VIDEO_DECODER_BUFFER_DESC2 *)pBufferDesc)[at]));
    int32_t answer = ((const ID3D11VideoContext3Vtbl *)of_the_glue(This))->SubmitDecoderBuffers2(This, pDecoder, NumBuffers, pBufferDesc);
    handing_out("ID3D11VideoContext3::SubmitDecoderBuffers2");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11Device5_OpenSharedFence(void *This, void * hFence, void * ReturnedInterface, void * ppFence) {
    giving("ID3D11Device5::OpenSharedFence");
    VALUE("This", note_object(This));
    VALUE("hFence", note_unsigned((uintptr_t)hFence));
    ONE("ReturnedInterface", ReturnedInterface, note_id(&((const GUID *)ReturnedInterface)[0]));
    int32_t answer = ((const ID3D11Device5Vtbl *)of_the_glue(This))->OpenSharedFence(This, hFence, ReturnedInterface, ppFence);
    handing_out("ID3D11Device5::OpenSharedFence");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("ppFence", ppFence, note_object(((void *const *)ppFence)[0]));
    ADOPT(ppFence, 1, ReturnedInterface);
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11Device5_CreateFence(void *This, uint64_t InitialValue, int32_t Flags, void * ReturnedInterface, void * ppFence) {
    giving("ID3D11Device5::CreateFence");
    VALUE("This", note_object(This));
    VALUE("InitialValue", note_unsigned(InitialValue));
    VALUE("Flags", note_signed(Flags));
    ONE("ReturnedInterface", ReturnedInterface, note_id(&((const GUID *)ReturnedInterface)[0]));
    int32_t answer = ((const ID3D11Device5Vtbl *)of_the_glue(This))->CreateFence(This, InitialValue, Flags, ReturnedInterface, ppFence);
    handing_out("ID3D11Device5::CreateFence");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("ppFence", ppFence, note_object(((void *const *)ppFence)[0]));
    ADOPT(ppFence, 1, ReturnedInterface);
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11DeviceContext4_Signal(void *This, void * pFence, uint64_t Value) {
    giving("ID3D11DeviceContext4::Signal");
    VALUE("This", note_object(This));
    VALUE("pFence", note_object(pFence));
    VALUE("Value", note_unsigned(Value));
    int32_t answer = ((const ID3D11DeviceContext4Vtbl *)of_the_glue(This))->Signal(This, pFence, Value);
    handing_out("ID3D11DeviceContext4::Signal");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static int32_t STDMETHODCALLTYPE between_ID3D11DeviceContext4_Wait(void *This, void * pFence, uint64_t Value) {
    giving("ID3D11DeviceContext4::Wait");
    VALUE("This", note_object(This));
    VALUE("pFence", note_object(pFence));
    VALUE("Value", note_unsigned(Value));
    int32_t answer = ((const ID3D11DeviceContext4Vtbl *)of_the_glue(This))->Wait(This, pFence, Value);
    handing_out("ID3D11DeviceContext4::Wait");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

int32_t STDMETHODCALLTYPE between_D3D11CreateDevice(void * pAdapter, int32_t DriverType, void * Software, uint32_t Flags, void * pFeatureLevels, uint32_t FeatureLevels, uint32_t SDKVersion, void * ppDevice, void * pFeatureLevel, void * ppImmediateContext) {
    giving("D3D11CreateDevice");
    VALUE("pAdapter", note_object(pAdapter));
    VALUE("DriverType", note_signed(DriverType));
    VALUE("Software", note_unsigned((uintptr_t)Software));
    VALUE("Flags", note_unsigned(Flags));
    EACH("pFeatureLevels", pFeatureLevels, FeatureLevels, note_signed(((const int32_t *)pFeatureLevels)[at]));
    VALUE("FeatureLevels", note_unsigned(FeatureLevels));
    VALUE("SDKVersion", note_unsigned(SDKVersion));
    int32_t answer = ((__typeof__(&D3D11CreateDevice))exports_direct3d_11[0])(pAdapter, DriverType, Software, Flags, pFeatureLevels, FeatureLevels, SDKVersion, ppDevice, pFeatureLevel, ppImmediateContext);
    handing_out("D3D11CreateDevice");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("ppDevice", ppDevice, note_object(((void *const *)ppDevice)[0]));
    ADOPT(ppDevice, 1, &IID_ID3D11Device);
    ONE("pFeatureLevel", pFeatureLevel, note_signed(((const int32_t *)pFeatureLevel)[0]));
    ONE("ppImmediateContext", ppImmediateContext, note_object(((void *const *)ppImmediateContext)[0]));
    ADOPT(ppImmediateContext, 1, &IID_ID3D11DeviceContext);
    return answer;
}

int32_t STDMETHODCALLTYPE between_D3D11CreateDeviceAndSwapChain(void * pAdapter, int32_t DriverType, void * Software, uint32_t Flags, void * pFeatureLevels, uint32_t FeatureLevels, uint32_t SDKVersion, void * pSwapChainDesc, void * ppSwapChain, void * ppDevice, void * pFeatureLevel, void * ppImmediateContext) {
    giving("D3D11CreateDeviceAndSwapChain");
    VALUE("pAdapter", note_object(pAdapter));
    VALUE("DriverType", note_signed(DriverType));
    VALUE("Software", note_unsigned((uintptr_t)Software));
    VALUE("Flags", note_unsigned(Flags));
    EACH("pFeatureLevels", pFeatureLevels, FeatureLevels, note_signed(((const int32_t *)pFeatureLevels)[at]));
    VALUE("FeatureLevels", note_unsigned(FeatureLevels));
    VALUE("SDKVersion", note_unsigned(SDKVersion));
    ONE("pSwapChainDesc", pSwapChainDesc, read_DXGI_SWAP_CHAIN_DESC(&((const DXGI_SWAP_CHAIN_DESC *)pSwapChainDesc)[0]));
    int32_t answer = ((__typeof__(&D3D11CreateDeviceAndSwapChain))exports_direct3d_11[1])(pAdapter, DriverType, Software, Flags, pFeatureLevels, FeatureLevels, SDKVersion, pSwapChainDesc, ppSwapChain, ppDevice, pFeatureLevel, ppImmediateContext);
    handing_out("D3D11CreateDeviceAndSwapChain");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("ppSwapChain", ppSwapChain, note_object(((void *const *)ppSwapChain)[0]));
    ADOPT(ppSwapChain, 1, &IID_IDXGISwapChain);
    ONE("ppDevice", ppDevice, note_object(((void *const *)ppDevice)[0]));
    ADOPT(ppDevice, 1, &IID_ID3D11Device);
    ONE("pFeatureLevel", pFeatureLevel, note_signed(((const int32_t *)pFeatureLevel)[0]));
    ONE("ppImmediateContext", ppImmediateContext, note_object(((void *const *)ppImmediateContext)[0]));
    ADOPT(ppImmediateContext, 1, &IID_ID3D11DeviceContext);
    return answer;
}

static void fill_ID3D11Debug(void *table) {
    fill_IUnknown(table);
    ID3D11DebugVtbl *entries = table;
    (void)entries;
    ENTRY(entries, SetFeatureMask, between_ID3D11Debug_SetFeatureMask);
    ENTRY(entries, GetFeatureMask, between_ID3D11Debug_GetFeatureMask);
    ENTRY(entries, SetPresentPerRenderOpDelay, between_ID3D11Debug_SetPresentPerRenderOpDelay);
    ENTRY(entries, GetPresentPerRenderOpDelay, between_ID3D11Debug_GetPresentPerRenderOpDelay);
    ENTRY(entries, SetSwapChain, between_ID3D11Debug_SetSwapChain);
    ENTRY(entries, GetSwapChain, between_ID3D11Debug_GetSwapChain);
    ENTRY(entries, ValidateContext, between_ID3D11Debug_ValidateContext);
    ENTRY(entries, ReportLiveDeviceObjects, between_ID3D11Debug_ReportLiveDeviceObjects);
    ENTRY(entries, ValidateContextForDispatch, between_ID3D11Debug_ValidateContextForDispatch);
}

static void fill_ID3D11Device(void *table) {
    fill_IUnknown(table);
    ID3D11DeviceVtbl *entries = table;
    (void)entries;
    ENTRY(entries, CreateBuffer, between_ID3D11Device_CreateBuffer);
    ENTRY(entries, CreateTexture1D, between_ID3D11Device_CreateTexture1D);
    ENTRY(entries, CreateTexture2D, between_ID3D11Device_CreateTexture2D);
    ENTRY(entries, CreateTexture3D, between_ID3D11Device_CreateTexture3D);
    ENTRY(entries, CreateShaderResourceView, between_ID3D11Device_CreateShaderResourceView);
    ENTRY(entries, CreateUnorderedAccessView, between_ID3D11Device_CreateUnorderedAccessView);
    ENTRY(entries, CreateRenderTargetView, between_ID3D11Device_CreateRenderTargetView);
    ENTRY(entries, CreateDepthStencilView, between_ID3D11Device_CreateDepthStencilView);
    ENTRY(entries, CreateInputLayout, between_ID3D11Device_CreateInputLayout);
    ENTRY(entries, CreateVertexShader, between_ID3D11Device_CreateVertexShader);
    ENTRY(entries, CreateGeometryShader, between_ID3D11Device_CreateGeometryShader);
    ENTRY(entries, CreateGeometryShaderWithStreamOutput, between_ID3D11Device_CreateGeometryShaderWithStreamOutput);
    ENTRY(entries, CreatePixelShader, between_ID3D11Device_CreatePixelShader);
    ENTRY(entries, CreateHullShader, between_ID3D11Device_CreateHullShader);
    ENTRY(entries, CreateDomainShader, between_ID3D11Device_CreateDomainShader);
    ENTRY(entries, CreateComputeShader, between_ID3D11Device_CreateComputeShader);
    ENTRY(entries, CreateClassLinkage, between_ID3D11Device_CreateClassLinkage);
    ENTRY(entries, CreateBlendState, between_ID3D11Device_CreateBlendState);
    ENTRY(entries, CreateDepthStencilState, between_ID3D11Device_CreateDepthStencilState);
    ENTRY(entries, CreateRasterizerState, between_ID3D11Device_CreateRasterizerState);
    ENTRY(entries, CreateSamplerState, between_ID3D11Device_CreateSamplerState);
    ENTRY(entries, CreateQuery, between_ID3D11Device_CreateQuery);
    ENTRY(entries, CreatePredicate, between_ID3D11Device_CreatePredicate);
    ENTRY(entries, CreateCounter, between_ID3D11Device_CreateCounter);
    ENTRY(entries, CreateDeferredContext, between_ID3D11Device_CreateDeferredContext);
    ENTRY(entries, OpenSharedResource, between_ID3D11Device_OpenSharedResource);
    ENTRY(entries, CheckFormatSupport, between_ID3D11Device_CheckFormatSupport);
    ENTRY(entries, CheckMultisampleQualityLevels, between_ID3D11Device_CheckMultisampleQualityLevels);
    ENTRY(entries, CheckCounterInfo, between_ID3D11Device_CheckCounterInfo);
    ENTRY(entries, CheckCounter, between_ID3D11Device_CheckCounter);
    ENTRY(entries, CheckFeatureSupport, between_ID3D11Device_CheckFeatureSupport);
    ENTRY(entries, GetPrivateData, between_ID3D11Device_GetPrivateData);
    ENTRY(entries, SetPrivateData, between_ID3D11Device_SetPrivateData);
    ENTRY(entries, SetPrivateDataInterface, between_ID3D11Device_SetPrivateDataInterface);
    ENTRY(entries, GetFeatureLevel, between_ID3D11Device_GetFeatureLevel);
    ENTRY(entries, GetCreationFlags, between_ID3D11Device_GetCreationFlags);
    ENTRY(entries, GetDeviceRemovedReason, between_ID3D11Device_GetDeviceRemovedReason);
    ENTRY(entries, GetImmediateContext, between_ID3D11Device_GetImmediateContext);
    ENTRY(entries, SetExceptionMode, between_ID3D11Device_SetExceptionMode);
    ENTRY(entries, GetExceptionMode, between_ID3D11Device_GetExceptionMode);
}

static void fill_ID3D11DeviceChild(void *table) {
    fill_IUnknown(table);
    ID3D11DeviceChildVtbl *entries = table;
    (void)entries;
    ENTRY(entries, GetDevice, between_ID3D11DeviceChild_GetDevice);
    ENTRY(entries, GetPrivateData, between_ID3D11DeviceChild_GetPrivateData);
    ENTRY(entries, SetPrivateData, between_ID3D11DeviceChild_SetPrivateData);
    ENTRY(entries, SetPrivateDataInterface, between_ID3D11DeviceChild_SetPrivateDataInterface);
}

static void fill_ID3D11InfoQueue(void *table) {
    fill_IUnknown(table);
    ID3D11InfoQueueVtbl *entries = table;
    (void)entries;
    ENTRY(entries, SetMessageCountLimit, between_ID3D11InfoQueue_SetMessageCountLimit);
    ENTRY(entries, ClearStoredMessages, between_ID3D11InfoQueue_ClearStoredMessages);
    ENTRY(entries, GetMessage, between_ID3D11InfoQueue_GetMessage);
    ENTRY(entries, GetNumMessagesAllowedByStorageFilter, between_ID3D11InfoQueue_GetNumMessagesAllowedByStorageFilter);
    ENTRY(entries, GetNumMessagesDeniedByStorageFilter, between_ID3D11InfoQueue_GetNumMessagesDeniedByStorageFilter);
    ENTRY(entries, GetNumStoredMessages, between_ID3D11InfoQueue_GetNumStoredMessages);
    ENTRY(entries, GetNumStoredMessagesAllowedByRetrievalFilter, between_ID3D11InfoQueue_GetNumStoredMessagesAllowedByRetrievalFilter);
    ENTRY(entries, GetNumMessagesDiscardedByMessageCountLimit, between_ID3D11InfoQueue_GetNumMessagesDiscardedByMessageCountLimit);
    ENTRY(entries, GetMessageCountLimit, between_ID3D11InfoQueue_GetMessageCountLimit);
    ENTRY(entries, AddStorageFilterEntries, between_ID3D11InfoQueue_AddStorageFilterEntries);
    ENTRY(entries, GetStorageFilter, between_ID3D11InfoQueue_GetStorageFilter);
    ENTRY(entries, ClearStorageFilter, between_ID3D11InfoQueue_ClearStorageFilter);
    ENTRY(entries, PushEmptyStorageFilter, between_ID3D11InfoQueue_PushEmptyStorageFilter);
    ENTRY(entries, PushCopyOfStorageFilter, between_ID3D11InfoQueue_PushCopyOfStorageFilter);
    ENTRY(entries, PushStorageFilter, between_ID3D11InfoQueue_PushStorageFilter);
    ENTRY(entries, PopStorageFilter, between_ID3D11InfoQueue_PopStorageFilter);
    ENTRY(entries, GetStorageFilterStackSize, between_ID3D11InfoQueue_GetStorageFilterStackSize);
    ENTRY(entries, AddRetrievalFilterEntries, between_ID3D11InfoQueue_AddRetrievalFilterEntries);
    ENTRY(entries, GetRetrievalFilter, between_ID3D11InfoQueue_GetRetrievalFilter);
    ENTRY(entries, ClearRetrievalFilter, between_ID3D11InfoQueue_ClearRetrievalFilter);
    ENTRY(entries, PushEmptyRetrievalFilter, between_ID3D11InfoQueue_PushEmptyRetrievalFilter);
    ENTRY(entries, PushCopyOfRetrievalFilter, between_ID3D11InfoQueue_PushCopyOfRetrievalFilter);
    ENTRY(entries, PushRetrievalFilter, between_ID3D11InfoQueue_PushRetrievalFilter);
    ENTRY(entries, PopRetrievalFilter, between_ID3D11InfoQueue_PopRetrievalFilter);
    ENTRY(entries, GetRetrievalFilterStackSize, between_ID3D11InfoQueue_GetRetrievalFilterStackSize);
    ENTRY(entries, AddMessage, between_ID3D11InfoQueue_AddMessage);
    ENTRY(entries, AddApplicationMessage, between_ID3D11InfoQueue_AddApplicationMessage);
    ENTRY(entries, SetBreakOnCategory, between_ID3D11InfoQueue_SetBreakOnCategory);
    ENTRY(entries, SetBreakOnSeverity, between_ID3D11InfoQueue_SetBreakOnSeverity);
    ENTRY(entries, SetBreakOnID, between_ID3D11InfoQueue_SetBreakOnID);
    ENTRY(entries, GetBreakOnCategory, between_ID3D11InfoQueue_GetBreakOnCategory);
    ENTRY(entries, GetBreakOnSeverity, between_ID3D11InfoQueue_GetBreakOnSeverity);
    ENTRY(entries, GetBreakOnID, between_ID3D11InfoQueue_GetBreakOnID);
    ENTRY(entries, SetMuteDebugOutput, between_ID3D11InfoQueue_SetMuteDebugOutput);
    ENTRY(entries, GetMuteDebugOutput, between_ID3D11InfoQueue_GetMuteDebugOutput);
}

static void fill_ID3D11Multithread(void *table) {
    fill_IUnknown(table);
    ID3D11MultithreadVtbl *entries = table;
    (void)entries;
    ENTRY(entries, Enter, between_ID3D11Multithread_Enter);
    ENTRY(entries, Leave, between_ID3D11Multithread_Leave);
    ENTRY(entries, SetMultithreadProtected, between_ID3D11Multithread_SetMultithreadProtected);
    ENTRY(entries, GetMultithreadProtected, between_ID3D11Multithread_GetMultithreadProtected);
}

static void fill_ID3D11RefDefaultTrackingOptions(void *table) {
    fill_IUnknown(table);
    ID3D11RefDefaultTrackingOptionsVtbl *entries = table;
    (void)entries;
    ENTRY(entries, SetTrackingOptions, between_ID3D11RefDefaultTrackingOptions_SetTrackingOptions);
}

static void fill_ID3D11RefTrackingOptions(void *table) {
    fill_IUnknown(table);
    ID3D11RefTrackingOptionsVtbl *entries = table;
    (void)entries;
    ENTRY(entries, SetTrackingOptions, between_ID3D11RefTrackingOptions_SetTrackingOptions);
}

static void fill_ID3D11ShaderTrace(void *table) {
    fill_IUnknown(table);
    ID3D11ShaderTraceVtbl *entries = table;
    (void)entries;
    ENTRY(entries, TraceReady, between_ID3D11ShaderTrace_TraceReady);
    ENTRY(entries, ResetTrace, between_ID3D11ShaderTrace_ResetTrace);
    ENTRY(entries, GetTraceStats, between_ID3D11ShaderTrace_GetTraceStats);
    ENTRY(entries, PSSelectStamp, between_ID3D11ShaderTrace_PSSelectStamp);
    ENTRY(entries, GetInitialRegisterContents, between_ID3D11ShaderTrace_GetInitialRegisterContents);
    ENTRY(entries, GetStep, between_ID3D11ShaderTrace_GetStep);
    ENTRY(entries, GetWrittenRegister, between_ID3D11ShaderTrace_GetWrittenRegister);
    ENTRY(entries, GetReadRegister, between_ID3D11ShaderTrace_GetReadRegister);
}

static void fill_ID3D11ShaderTraceFactory(void *table) {
    fill_IUnknown(table);
    ID3D11ShaderTraceFactoryVtbl *entries = table;
    (void)entries;
    ENTRY(entries, CreateShaderTrace, between_ID3D11ShaderTraceFactory_CreateShaderTrace);
}

static void fill_ID3D11SwitchToRef(void *table) {
    fill_IUnknown(table);
    ID3D11SwitchToRefVtbl *entries = table;
    (void)entries;
    ENTRY(entries, SetUseRef, between_ID3D11SwitchToRef_SetUseRef);
    ENTRY(entries, GetUseRef, between_ID3D11SwitchToRef_GetUseRef);
}

static void fill_ID3D11TracingDevice(void *table) {
    fill_IUnknown(table);
    ID3D11TracingDeviceVtbl *entries = table;
    (void)entries;
    ENTRY(entries, SetShaderTrackingOptionsByType, between_ID3D11TracingDevice_SetShaderTrackingOptionsByType);
    ENTRY(entries, SetShaderTrackingOptions, between_ID3D11TracingDevice_SetShaderTrackingOptions);
}

static void fill_ID3D11VideoDevice(void *table) {
    fill_IUnknown(table);
    ID3D11VideoDeviceVtbl *entries = table;
    (void)entries;
    ENTRY(entries, CreateVideoDecoder, between_ID3D11VideoDevice_CreateVideoDecoder);
    ENTRY(entries, CreateVideoProcessor, between_ID3D11VideoDevice_CreateVideoProcessor);
    ENTRY(entries, CreateAuthenticatedChannel, between_ID3D11VideoDevice_CreateAuthenticatedChannel);
    ENTRY(entries, CreateCryptoSession, between_ID3D11VideoDevice_CreateCryptoSession);
    ENTRY(entries, CreateVideoDecoderOutputView, between_ID3D11VideoDevice_CreateVideoDecoderOutputView);
    ENTRY(entries, CreateVideoProcessorInputView, between_ID3D11VideoDevice_CreateVideoProcessorInputView);
    ENTRY(entries, CreateVideoProcessorOutputView, between_ID3D11VideoDevice_CreateVideoProcessorOutputView);
    ENTRY(entries, CreateVideoProcessorEnumerator, between_ID3D11VideoDevice_CreateVideoProcessorEnumerator);
    ENTRY(entries, GetVideoDecoderProfileCount, between_ID3D11VideoDevice_GetVideoDecoderProfileCount);
    ENTRY(entries, GetVideoDecoderProfile, between_ID3D11VideoDevice_GetVideoDecoderProfile);
    ENTRY(entries, CheckVideoDecoderFormat, between_ID3D11VideoDevice_CheckVideoDecoderFormat);
    ENTRY(entries, GetVideoDecoderConfigCount, between_ID3D11VideoDevice_GetVideoDecoderConfigCount);
    ENTRY(entries, GetVideoDecoderConfig, between_ID3D11VideoDevice_GetVideoDecoderConfig);
    ENTRY(entries, GetContentProtectionCaps, between_ID3D11VideoDevice_GetContentProtectionCaps);
    ENTRY(entries, CheckCryptoKeyExchange, between_ID3D11VideoDevice_CheckCryptoKeyExchange);
    ENTRY(entries, SetPrivateData, between_ID3D11VideoDevice_SetPrivateData);
    ENTRY(entries, SetPrivateDataInterface, between_ID3D11VideoDevice_SetPrivateDataInterface);
}

static void fill_ID3DUserDefinedAnnotation(void *table) {
    fill_IUnknown(table);
    ID3DUserDefinedAnnotationVtbl *entries = table;
    (void)entries;
    ENTRY(entries, BeginEvent, between_ID3DUserDefinedAnnotation_BeginEvent);
    ENTRY(entries, EndEvent, between_ID3DUserDefinedAnnotation_EndEvent);
    ENTRY(entries, SetMarker, between_ID3DUserDefinedAnnotation_SetMarker);
    ENTRY(entries, GetStatus, between_ID3DUserDefinedAnnotation_GetStatus);
}

static void fill_ID3D11Asynchronous(void *table) {
    fill_ID3D11DeviceChild(table);
    ID3D11AsynchronousVtbl *entries = table;
    (void)entries;
    ENTRY(entries, GetDataSize, between_ID3D11Asynchronous_GetDataSize);
}

static void fill_ID3D11AuthenticatedChannel(void *table) {
    fill_ID3D11DeviceChild(table);
    ID3D11AuthenticatedChannelVtbl *entries = table;
    (void)entries;
    ENTRY(entries, GetCertificateSize, between_ID3D11AuthenticatedChannel_GetCertificateSize);
    ENTRY(entries, GetCertificate, between_ID3D11AuthenticatedChannel_GetCertificate);
    ENTRY(entries, GetChannelHandle, between_ID3D11AuthenticatedChannel_GetChannelHandle);
}

static void fill_ID3D11BlendState(void *table) {
    fill_ID3D11DeviceChild(table);
    ID3D11BlendStateVtbl *entries = table;
    (void)entries;
    ENTRY(entries, GetDesc, between_ID3D11BlendState_GetDesc);
}

static void fill_ID3D11ClassInstance(void *table) {
    fill_ID3D11DeviceChild(table);
    ID3D11ClassInstanceVtbl *entries = table;
    (void)entries;
    ENTRY(entries, GetClassLinkage, between_ID3D11ClassInstance_GetClassLinkage);
    ENTRY(entries, GetDesc, between_ID3D11ClassInstance_GetDesc);
    ENTRY(entries, GetInstanceName, between_ID3D11ClassInstance_GetInstanceName);
    ENTRY(entries, GetTypeName, between_ID3D11ClassInstance_GetTypeName);
}

static void fill_ID3D11ClassLinkage(void *table) {
    fill_ID3D11DeviceChild(table);
    ID3D11ClassLinkageVtbl *entries = table;
    (void)entries;
    ENTRY(entries, GetClassInstance, between_ID3D11ClassLinkage_GetClassInstance);
    ENTRY(entries, CreateClassInstance, between_ID3D11ClassLinkage_CreateClassInstance);
}

static void fill_ID3D11CommandList(void *table) {
    fill_ID3D11DeviceChild(table);
    ID3D11CommandListVtbl *entries = table;
    (void)entries;
    ENTRY(entries, GetContextFlags, between_ID3D11CommandList_GetContextFlags);
}

static void fill_ID3D11ComputeShader(void *table) {
    fill_ID3D11DeviceChild(table);
    ID3D11ComputeShaderVtbl *entries = table;
    (void)entries;
}

static void fill_ID3D11CryptoSession(void *table) {
    fill_ID3D11DeviceChild(table);
    ID3D11CryptoSessionVtbl *entries = table;
    (void)entries;
    ENTRY(entries, GetCryptoType, between_ID3D11CryptoSession_GetCryptoType);
    ENTRY(entries, GetDecoderProfile, between_ID3D11CryptoSession_GetDecoderProfile);
    ENTRY(entries, GetCertificateSize, between_ID3D11CryptoSession_GetCertificateSize);
    ENTRY(entries, GetCertificate, between_ID3D11CryptoSession_GetCertificate);
    ENTRY(entries, GetCryptoSessionHandle, between_ID3D11CryptoSession_GetCryptoSessionHandle);
}

static void fill_ID3D11DepthStencilState(void *table) {
    fill_ID3D11DeviceChild(table);
    ID3D11DepthStencilStateVtbl *entries = table;
    (void)entries;
    ENTRY(entries, GetDesc, between_ID3D11DepthStencilState_GetDesc);
}

static void fill_ID3D11Device1(void *table) {
    fill_ID3D11Device(table);
    ID3D11Device1Vtbl *entries = table;
    (void)entries;
    ENTRY(entries, GetImmediateContext1, between_ID3D11Device1_GetImmediateContext1);
    ENTRY(entries, CreateDeferredContext1, between_ID3D11Device1_CreateDeferredContext1);
    ENTRY(entries, CreateBlendState1, between_ID3D11Device1_CreateBlendState1);
    ENTRY(entries, CreateRasterizerState1, between_ID3D11Device1_CreateRasterizerState1);
    ENTRY(entries, CreateDeviceContextState, between_ID3D11Device1_CreateDeviceContextState);
    ENTRY(entries, OpenSharedResource1, between_ID3D11Device1_OpenSharedResource1);
    ENTRY(entries, OpenSharedResourceByName, between_ID3D11Device1_OpenSharedResourceByName);
}

static void fill_ID3D11DeviceContext(void *table) {
    fill_ID3D11DeviceChild(table);
    ID3D11DeviceContextVtbl *entries = table;
    (void)entries;
    ENTRY(entries, VSSetConstantBuffers, between_ID3D11DeviceContext_VSSetConstantBuffers);
    ENTRY(entries, PSSetShaderResources, between_ID3D11DeviceContext_PSSetShaderResources);
    ENTRY(entries, PSSetShader, between_ID3D11DeviceContext_PSSetShader);
    ENTRY(entries, PSSetSamplers, between_ID3D11DeviceContext_PSSetSamplers);
    ENTRY(entries, VSSetShader, between_ID3D11DeviceContext_VSSetShader);
    ENTRY(entries, DrawIndexed, between_ID3D11DeviceContext_DrawIndexed);
    ENTRY(entries, Draw, between_ID3D11DeviceContext_Draw);
    ENTRY(entries, Map, between_ID3D11DeviceContext_Map);
    ENTRY(entries, Unmap, between_ID3D11DeviceContext_Unmap);
    ENTRY(entries, PSSetConstantBuffers, between_ID3D11DeviceContext_PSSetConstantBuffers);
    ENTRY(entries, IASetInputLayout, between_ID3D11DeviceContext_IASetInputLayout);
    ENTRY(entries, IASetVertexBuffers, between_ID3D11DeviceContext_IASetVertexBuffers);
    ENTRY(entries, IASetIndexBuffer, between_ID3D11DeviceContext_IASetIndexBuffer);
    ENTRY(entries, DrawIndexedInstanced, between_ID3D11DeviceContext_DrawIndexedInstanced);
    ENTRY(entries, DrawInstanced, between_ID3D11DeviceContext_DrawInstanced);
    ENTRY(entries, GSSetConstantBuffers, between_ID3D11DeviceContext_GSSetConstantBuffers);
    ENTRY(entries, GSSetShader, between_ID3D11DeviceContext_GSSetShader);
    ENTRY(entries, IASetPrimitiveTopology, between_ID3D11DeviceContext_IASetPrimitiveTopology);
    ENTRY(entries, VSSetShaderResources, between_ID3D11DeviceContext_VSSetShaderResources);
    ENTRY(entries, VSSetSamplers, between_ID3D11DeviceContext_VSSetSamplers);
    ENTRY(entries, Begin, between_ID3D11DeviceContext_Begin);
    ENTRY(entries, End, between_ID3D11DeviceContext_End);
    ENTRY(entries, GetData, between_ID3D11DeviceContext_GetData);
    ENTRY(entries, SetPredication, between_ID3D11DeviceContext_SetPredication);
    ENTRY(entries, GSSetShaderResources, between_ID3D11DeviceContext_GSSetShaderResources);
    ENTRY(entries, GSSetSamplers, between_ID3D11DeviceContext_GSSetSamplers);
    ENTRY(entries, OMSetRenderTargets, between_ID3D11DeviceContext_OMSetRenderTargets);
    ENTRY(entries, OMSetRenderTargetsAndUnorderedAccessViews, between_ID3D11DeviceContext_OMSetRenderTargetsAndUnorderedAccessViews);
    ENTRY(entries, OMSetBlendState, between_ID3D11DeviceContext_OMSetBlendState);
    ENTRY(entries, OMSetDepthStencilState, between_ID3D11DeviceContext_OMSetDepthStencilState);
    ENTRY(entries, SOSetTargets, between_ID3D11DeviceContext_SOSetTargets);
    ENTRY(entries, DrawAuto, between_ID3D11DeviceContext_DrawAuto);
    ENTRY(entries, DrawIndexedInstancedIndirect, between_ID3D11DeviceContext_DrawIndexedInstancedIndirect);
    ENTRY(entries, DrawInstancedIndirect, between_ID3D11DeviceContext_DrawInstancedIndirect);
    ENTRY(entries, Dispatch, between_ID3D11DeviceContext_Dispatch);
    ENTRY(entries, DispatchIndirect, between_ID3D11DeviceContext_DispatchIndirect);
    ENTRY(entries, RSSetState, between_ID3D11DeviceContext_RSSetState);
    ENTRY(entries, RSSetViewports, between_ID3D11DeviceContext_RSSetViewports);
    ENTRY(entries, RSSetScissorRects, between_ID3D11DeviceContext_RSSetScissorRects);
    ENTRY(entries, CopySubresourceRegion, between_ID3D11DeviceContext_CopySubresourceRegion);
    ENTRY(entries, CopyResource, between_ID3D11DeviceContext_CopyResource);
    ENTRY(entries, UpdateSubresource, between_ID3D11DeviceContext_UpdateSubresource);
    ENTRY(entries, CopyStructureCount, between_ID3D11DeviceContext_CopyStructureCount);
    ENTRY(entries, ClearRenderTargetView, between_ID3D11DeviceContext_ClearRenderTargetView);
    ENTRY(entries, ClearUnorderedAccessViewUint, between_ID3D11DeviceContext_ClearUnorderedAccessViewUint);
    ENTRY(entries, ClearUnorderedAccessViewFloat, between_ID3D11DeviceContext_ClearUnorderedAccessViewFloat);
    ENTRY(entries, ClearDepthStencilView, between_ID3D11DeviceContext_ClearDepthStencilView);
    ENTRY(entries, GenerateMips, between_ID3D11DeviceContext_GenerateMips);
    ENTRY(entries, SetResourceMinLOD, between_ID3D11DeviceContext_SetResourceMinLOD);
    ENTRY(entries, GetResourceMinLOD, between_ID3D11DeviceContext_GetResourceMinLOD);
    ENTRY(entries, ResolveSubresource, between_ID3D11DeviceContext_ResolveSubresource);
    ENTRY(entries, ExecuteCommandList, between_ID3D11DeviceContext_ExecuteCommandList);
    ENTRY(entries, HSSetShaderResources, between_ID3D11DeviceContext_HSSetShaderResources);
    ENTRY(entries, HSSetShader, between_ID3D11DeviceContext_HSSetShader);
    ENTRY(entries, HSSetSamplers, between_ID3D11DeviceContext_HSSetSamplers);
    ENTRY(entries, HSSetConstantBuffers, between_ID3D11DeviceContext_HSSetConstantBuffers);
    ENTRY(entries, DSSetShaderResources, between_ID3D11DeviceContext_DSSetShaderResources);
    ENTRY(entries, DSSetShader, between_ID3D11DeviceContext_DSSetShader);
    ENTRY(entries, DSSetSamplers, between_ID3D11DeviceContext_DSSetSamplers);
    ENTRY(entries, DSSetConstantBuffers, between_ID3D11DeviceContext_DSSetConstantBuffers);
    ENTRY(entries, CSSetShaderResources, between_ID3D11DeviceContext_CSSetShaderResources);
    ENTRY(entries, CSSetUnorderedAccessViews, between_ID3D11DeviceContext_CSSetUnorderedAccessViews);
    ENTRY(entries, CSSetShader, between_ID3D11DeviceContext_CSSetShader);
    ENTRY(entries, CSSetSamplers, between_ID3D11DeviceContext_CSSetSamplers);
    ENTRY(entries, CSSetConstantBuffers, between_ID3D11DeviceContext_CSSetConstantBuffers);
    ENTRY(entries, VSGetConstantBuffers, between_ID3D11DeviceContext_VSGetConstantBuffers);
    ENTRY(entries, PSGetShaderResources, between_ID3D11DeviceContext_PSGetShaderResources);
    ENTRY(entries, PSGetShader, between_ID3D11DeviceContext_PSGetShader);
    ENTRY(entries, PSGetSamplers, between_ID3D11DeviceContext_PSGetSamplers);
    ENTRY(entries, VSGetShader, between_ID3D11DeviceContext_VSGetShader);
    ENTRY(entries, PSGetConstantBuffers, between_ID3D11DeviceContext_PSGetConstantBuffers);
    ENTRY(entries, IAGetInputLayout, between_ID3D11DeviceContext_IAGetInputLayout);
    ENTRY(entries, IAGetVertexBuffers, between_ID3D11DeviceContext_IAGetVertexBuffers);
    ENTRY(entries, IAGetIndexBuffer, between_ID3D11DeviceContext_IAGetIndexBuffer);
    ENTRY(entries, GSGetConstantBuffers, between_ID3D11DeviceContext_GSGetConstantBuffers);
    ENTRY(entries, GSGetShader, between_ID3D11DeviceContext_GSGetShader);
    ENTRY(entries, IAGetPrimitiveTopology, between_ID3D11DeviceContext_IAGetPrimitiveTopology);
    ENTRY(entries, VSGetShaderResources, between_ID3D11DeviceContext_VSGetShaderResources);
    ENTRY(entries, VSGetSamplers, between_ID3D11DeviceContext_VSGetSamplers);
    ENTRY(entries, GetPredication, between_ID3D11DeviceContext_GetPredication);
    ENTRY(entries, GSGetShaderResources, between_ID3D11DeviceContext_GSGetShaderResources);
    ENTRY(entries, GSGetSamplers, between_ID3D11DeviceContext_GSGetSamplers);
    ENTRY(entries, OMGetRenderTargets, between_ID3D11DeviceContext_OMGetRenderTargets);
    ENTRY(entries, OMGetRenderTargetsAndUnorderedAccessViews, between_ID3D11DeviceContext_OMGetRenderTargetsAndUnorderedAccessViews);
    ENTRY(entries, OMGetBlendState, between_ID3D11DeviceContext_OMGetBlendState);
    ENTRY(entries, OMGetDepthStencilState, between_ID3D11DeviceContext_OMGetDepthStencilState);
    ENTRY(entries, SOGetTargets, between_ID3D11DeviceContext_SOGetTargets);
    ENTRY(entries, RSGetState, between_ID3D11DeviceContext_RSGetState);
    ENTRY(entries, RSGetViewports, between_ID3D11DeviceContext_RSGetViewports);
    ENTRY(entries, RSGetScissorRects, between_ID3D11DeviceContext_RSGetScissorRects);
    ENTRY(entries, HSGetShaderResources, between_ID3D11DeviceContext_HSGetShaderResources);
    ENTRY(entries, HSGetShader, between_ID3D11DeviceContext_HSGetShader);
    ENTRY(entries, HSGetSamplers, between_ID3D11DeviceContext_HSGetSamplers);
    ENTRY(entries, HSGetConstantBuffers, between_ID3D11DeviceContext_HSGetConstantBuffers);
    ENTRY(entries, DSGetShaderResources, between_ID3D11DeviceContext_DSGetShaderResources);
    ENTRY(entries, DSGetShader, between_ID3D11DeviceContext_DSGetShader);
    ENTRY(entries, DSGetSamplers, between_ID3D11DeviceContext_DSGetSamplers);
    ENTRY(entries, DSGetConstantBuffers, between_ID3D11DeviceContext_DSGetConstantBuffers);
    ENTRY(entries, CSGetShaderResources, between_ID3D11DeviceContext_CSGetShaderResources);
    ENTRY(entries, CSGetUnorderedAccessViews, between_ID3D11DeviceContext_CSGetUnorderedAccessViews);
    ENTRY(entries, CSGetShader, between_ID3D11DeviceContext_CSGetShader);
    ENTRY(entries, CSGetSamplers, between_ID3D11DeviceContext_CSGetSamplers);
    ENTRY(entries, CSGetConstantBuffers, between_ID3D11DeviceContext_CSGetConstantBuffers);
    ENTRY(entries, ClearState, between_ID3D11DeviceContext_ClearState);
    ENTRY(entries, Flush, between_ID3D11DeviceContext_Flush);
    ENTRY(entries, GetType, between_ID3D11DeviceContext_GetType);
    ENTRY(entries, GetContextFlags, between_ID3D11DeviceContext_GetContextFlags);
    ENTRY(entries, FinishCommandList, between_ID3D11DeviceContext_FinishCommandList);
}

static void fill_ID3D11DomainShader(void *table) {
    fill_ID3D11DeviceChild(table);
    ID3D11DomainShaderVtbl *entries = table;
    (void)entries;
}

static void fill_ID3D11Fence(void *table) {
    fill_ID3D11DeviceChild(table);
    ID3D11FenceVtbl *entries = table;
    (void)entries;
    ENTRY(entries, CreateSharedHandle, between_ID3D11Fence_CreateSharedHandle);
    ENTRY(entries, GetCompletedValue, between_ID3D11Fence_GetCompletedValue);
    ENTRY(entries, SetEventOnCompletion, between_ID3D11Fence_SetEventOnCompletion);
}

static void fill_ID3D11GeometryShader(void *table) {
    fill_ID3D11DeviceChild(table);
    ID3D11GeometryShaderVtbl *entries = table;
    (void)entries;
}

static void fill_ID3D11HullShader(void *table) {
    fill_ID3D11DeviceChild(table);
    ID3D11HullShaderVtbl *entries = table;
    (void)entries;
}

static void fill_ID3D11InputLayout(void *table) {
    fill_ID3D11DeviceChild(table);
    ID3D11InputLayoutVtbl *entries = table;
    (void)entries;
}

static void fill_ID3D11PixelShader(void *table) {
    fill_ID3D11DeviceChild(table);
    ID3D11PixelShaderVtbl *entries = table;
    (void)entries;
}

static void fill_ID3D11RasterizerState(void *table) {
    fill_ID3D11DeviceChild(table);
    ID3D11RasterizerStateVtbl *entries = table;
    (void)entries;
    ENTRY(entries, GetDesc, between_ID3D11RasterizerState_GetDesc);
}

static void fill_ID3D11Resource(void *table) {
    fill_ID3D11DeviceChild(table);
    ID3D11ResourceVtbl *entries = table;
    (void)entries;
    ENTRY(entries, GetType, between_ID3D11Resource_GetType);
    ENTRY(entries, SetEvictionPriority, between_ID3D11Resource_SetEvictionPriority);
    ENTRY(entries, GetEvictionPriority, between_ID3D11Resource_GetEvictionPriority);
}

static void fill_ID3D11SamplerState(void *table) {
    fill_ID3D11DeviceChild(table);
    ID3D11SamplerStateVtbl *entries = table;
    (void)entries;
    ENTRY(entries, GetDesc, between_ID3D11SamplerState_GetDesc);
}

static void fill_ID3D11VertexShader(void *table) {
    fill_ID3D11DeviceChild(table);
    ID3D11VertexShaderVtbl *entries = table;
    (void)entries;
}

static void fill_ID3D11VideoContext(void *table) {
    fill_ID3D11DeviceChild(table);
    ID3D11VideoContextVtbl *entries = table;
    (void)entries;
    ENTRY(entries, GetDecoderBuffer, between_ID3D11VideoContext_GetDecoderBuffer);
    ENTRY(entries, ReleaseDecoderBuffer, between_ID3D11VideoContext_ReleaseDecoderBuffer);
    ENTRY(entries, DecoderBeginFrame, between_ID3D11VideoContext_DecoderBeginFrame);
    ENTRY(entries, DecoderEndFrame, between_ID3D11VideoContext_DecoderEndFrame);
    ENTRY(entries, SubmitDecoderBuffers, between_ID3D11VideoContext_SubmitDecoderBuffers);
    ENTRY(entries, DecoderExtension, between_ID3D11VideoContext_DecoderExtension);
    ENTRY(entries, VideoProcessorSetOutputTargetRect, between_ID3D11VideoContext_VideoProcessorSetOutputTargetRect);
    ENTRY(entries, VideoProcessorSetOutputBackgroundColor, between_ID3D11VideoContext_VideoProcessorSetOutputBackgroundColor);
    ENTRY(entries, VideoProcessorSetOutputColorSpace, between_ID3D11VideoContext_VideoProcessorSetOutputColorSpace);
    ENTRY(entries, VideoProcessorSetOutputAlphaFillMode, between_ID3D11VideoContext_VideoProcessorSetOutputAlphaFillMode);
    ENTRY(entries, VideoProcessorSetOutputConstriction, between_ID3D11VideoContext_VideoProcessorSetOutputConstriction);
    ENTRY(entries, VideoProcessorSetOutputStereoMode, between_ID3D11VideoContext_VideoProcessorSetOutputStereoMode);
    ENTRY(entries, VideoProcessorSetOutputExtension, between_ID3D11VideoContext_VideoProcessorSetOutputExtension);
    ENTRY(entries, VideoProcessorGetOutputTargetRect, between_ID3D11VideoContext_VideoProcessorGetOutputTargetRect);
    ENTRY(entries, VideoProcessorGetOutputBackgroundColor, between_ID3D11VideoContext_VideoProcessorGetOutputBackgroundColor);
    ENTRY(entries, VideoProcessorGetOutputColorSpace, between_ID3D11VideoContext_VideoProcessorGetOutputColorSpace);
    ENTRY(entries, VideoProcessorGetOutputAlphaFillMode, between_ID3D11VideoContext_VideoProcessorGetOutputAlphaFillMode);
    ENTRY(entries, VideoProcessorGetOutputConstriction, between_ID3D11VideoContext_VideoProcessorGetOutputConstriction);
    ENTRY(entries, VideoProcessorGetOutputStereoMode, between_ID3D11VideoContext_VideoProcessorGetOutputStereoMode);
    ENTRY(entries, VideoProcessorGetOutputExtension, between_ID3D11VideoContext_VideoProcessorGetOutputExtension);
    ENTRY(entries, VideoProcessorSetStreamFrameFormat, between_ID3D11VideoContext_VideoProcessorSetStreamFrameFormat);
    ENTRY(entries, VideoProcessorSetStreamColorSpace, between_ID3D11VideoContext_VideoProcessorSetStreamColorSpace);
    ENTRY(entries, VideoProcessorSetStreamOutputRate, between_ID3D11VideoContext_VideoProcessorSetStreamOutputRate);
    ENTRY(entries, VideoProcessorSetStreamSourceRect, between_ID3D11VideoContext_VideoProcessorSetStreamSourceRect);
    ENTRY(entries, VideoProcessorSetStreamDestRect, between_ID3D11VideoContext_VideoProcessorSetStreamDestRect);
    ENTRY(entries, VideoProcessorSetStreamAlpha, between_ID3D11VideoContext_VideoProcessorSetStreamAlpha);
    ENTRY(entries, VideoProcessorSetStreamPalette, between_ID3D11VideoContext_VideoProcessorSetStreamPalette);
    ENTRY(entries, VideoProcessorSetStreamPixelAspectRatio, between_ID3D11VideoContext_VideoProcessorSetStreamPixelAspectRatio);
    ENTRY(entries, VideoProcessorSetStreamLumaKey, between_ID3D11VideoContext_VideoProcessorSetStreamLumaKey);
    ENTRY(entries, VideoProcessorSetStreamStereoFormat, between_ID3D11VideoContext_VideoProcessorSetStreamStereoFormat);
    ENTRY(entries, VideoProcessorSetStreamAutoProcessingMode, between_ID3D11VideoContext_VideoProcessorSetStreamAutoProcessingMode);
    ENTRY(entries, VideoProcessorSetStreamFilter, between_ID3D11VideoContext_VideoProcessorSetStreamFilter);
    ENTRY(entries, VideoProcessorSetStreamExtension, between_ID3D11VideoContext_VideoProcessorSetStreamExtension);
    ENTRY(entries, VideoProcessorGetStreamFrameFormat, between_ID3D11VideoContext_VideoProcessorGetStreamFrameFormat);
    ENTRY(entries, VideoProcessorGetStreamColorSpace, between_ID3D11VideoContext_VideoProcessorGetStreamColorSpace);
    ENTRY(entries, VideoProcessorGetStreamOutputRate, between_ID3D11VideoContext_VideoProcessorGetStreamOutputRate);
    ENTRY(entries, VideoProcessorGetStreamSourceRect, between_ID3D11VideoContext_VideoProcessorGetStreamSourceRect);
    ENTRY(entries, VideoProcessorGetStreamDestRect, between_ID3D11VideoContext_VideoProcessorGetStreamDestRect);
    ENTRY(entries, VideoProcessorGetStreamAlpha, between_ID3D11VideoContext_VideoProcessorGetStreamAlpha);
    ENTRY(entries, VideoProcessorGetStreamPalette, between_ID3D11VideoContext_VideoProcessorGetStreamPalette);
    ENTRY(entries, VideoProcessorGetStreamPixelAspectRatio, between_ID3D11VideoContext_VideoProcessorGetStreamPixelAspectRatio);
    ENTRY(entries, VideoProcessorGetStreamLumaKey, between_ID3D11VideoContext_VideoProcessorGetStreamLumaKey);
    ENTRY(entries, VideoProcessorGetStreamStereoFormat, between_ID3D11VideoContext_VideoProcessorGetStreamStereoFormat);
    ENTRY(entries, VideoProcessorGetStreamAutoProcessingMode, between_ID3D11VideoContext_VideoProcessorGetStreamAutoProcessingMode);
    ENTRY(entries, VideoProcessorGetStreamFilter, between_ID3D11VideoContext_VideoProcessorGetStreamFilter);
    ENTRY(entries, VideoProcessorGetStreamExtension, between_ID3D11VideoContext_VideoProcessorGetStreamExtension);
    ENTRY(entries, VideoProcessorBlt, between_ID3D11VideoContext_VideoProcessorBlt);
    ENTRY(entries, NegotiateCryptoSessionKeyExchange, between_ID3D11VideoContext_NegotiateCryptoSessionKeyExchange);
    ENTRY(entries, EncryptionBlt, between_ID3D11VideoContext_EncryptionBlt);
    ENTRY(entries, DecryptionBlt, between_ID3D11VideoContext_DecryptionBlt);
    ENTRY(entries, StartSessionKeyRefresh, between_ID3D11VideoContext_StartSessionKeyRefresh);
    ENTRY(entries, FinishSessionKeyRefresh, between_ID3D11VideoContext_FinishSessionKeyRefresh);
    ENTRY(entries, GetEncryptionBltKey, between_ID3D11VideoContext_GetEncryptionBltKey);
    ENTRY(entries, NegotiateAuthenticatedChannelKeyExchange, between_ID3D11VideoContext_NegotiateAuthenticatedChannelKeyExchange);
    ENTRY(entries, QueryAuthenticatedChannel, between_ID3D11VideoContext_QueryAuthenticatedChannel);
    ENTRY(entries, ConfigureAuthenticatedChannel, between_ID3D11VideoContext_ConfigureAuthenticatedChannel);
    ENTRY(entries, VideoProcessorSetStreamRotation, between_ID3D11VideoContext_VideoProcessorSetStreamRotation);
    ENTRY(entries, VideoProcessorGetStreamRotation, between_ID3D11VideoContext_VideoProcessorGetStreamRotation);
}

static void fill_ID3D11VideoDecoder(void *table) {
    fill_ID3D11DeviceChild(table);
    ID3D11VideoDecoderVtbl *entries = table;
    (void)entries;
    ENTRY(entries, GetCreationParameters, between_ID3D11VideoDecoder_GetCreationParameters);
    ENTRY(entries, GetDriverHandle, between_ID3D11VideoDecoder_GetDriverHandle);
}

static void fill_ID3D11VideoDevice1(void *table) {
    fill_ID3D11VideoDevice(table);
    ID3D11VideoDevice1Vtbl *entries = table;
    (void)entries;
    ENTRY(entries, GetCryptoSessionPrivateDataSize, between_ID3D11VideoDevice1_GetCryptoSessionPrivateDataSize);
    ENTRY(entries, GetVideoDecoderCaps, between_ID3D11VideoDevice1_GetVideoDecoderCaps);
    ENTRY(entries, CheckVideoDecoderDownsampling, between_ID3D11VideoDevice1_CheckVideoDecoderDownsampling);
    ENTRY(entries, RecommendVideoDecoderDownsampleParameters, between_ID3D11VideoDevice1_RecommendVideoDecoderDownsampleParameters);
}

static void fill_ID3D11VideoProcessor(void *table) {
    fill_ID3D11DeviceChild(table);
    ID3D11VideoProcessorVtbl *entries = table;
    (void)entries;
    ENTRY(entries, GetContentDesc, between_ID3D11VideoProcessor_GetContentDesc);
    ENTRY(entries, GetRateConversionCaps, between_ID3D11VideoProcessor_GetRateConversionCaps);
}

static void fill_ID3D11VideoProcessorEnumerator(void *table) {
    fill_ID3D11DeviceChild(table);
    ID3D11VideoProcessorEnumeratorVtbl *entries = table;
    (void)entries;
    ENTRY(entries, GetVideoProcessorContentDesc, between_ID3D11VideoProcessorEnumerator_GetVideoProcessorContentDesc);
    ENTRY(entries, CheckVideoProcessorFormat, between_ID3D11VideoProcessorEnumerator_CheckVideoProcessorFormat);
    ENTRY(entries, GetVideoProcessorCaps, between_ID3D11VideoProcessorEnumerator_GetVideoProcessorCaps);
    ENTRY(entries, GetVideoProcessorRateConversionCaps, between_ID3D11VideoProcessorEnumerator_GetVideoProcessorRateConversionCaps);
    ENTRY(entries, GetVideoProcessorCustomRate, between_ID3D11VideoProcessorEnumerator_GetVideoProcessorCustomRate);
    ENTRY(entries, GetVideoProcessorFilterRange, between_ID3D11VideoProcessorEnumerator_GetVideoProcessorFilterRange);
}

static void fill_ID3D11View(void *table) {
    fill_ID3D11DeviceChild(table);
    ID3D11ViewVtbl *entries = table;
    (void)entries;
    ENTRY(entries, GetResource, between_ID3D11View_GetResource);
}

static void fill_ID3DDeviceContextState(void *table) {
    fill_ID3D11DeviceChild(table);
    ID3DDeviceContextStateVtbl *entries = table;
    (void)entries;
}

static void fill_ID3D11BlendState1(void *table) {
    fill_ID3D11BlendState(table);
    ID3D11BlendState1Vtbl *entries = table;
    (void)entries;
    ENTRY(entries, GetDesc1, between_ID3D11BlendState1_GetDesc1);
}

static void fill_ID3D11Buffer(void *table) {
    fill_ID3D11Resource(table);
    ID3D11BufferVtbl *entries = table;
    (void)entries;
    ENTRY(entries, GetDesc, between_ID3D11Buffer_GetDesc);
}

static void fill_ID3D11Counter(void *table) {
    fill_ID3D11Asynchronous(table);
    ID3D11CounterVtbl *entries = table;
    (void)entries;
    ENTRY(entries, GetDesc, between_ID3D11Counter_GetDesc);
}

static void fill_ID3D11DepthStencilView(void *table) {
    fill_ID3D11View(table);
    ID3D11DepthStencilViewVtbl *entries = table;
    (void)entries;
    ENTRY(entries, GetDesc, between_ID3D11DepthStencilView_GetDesc);
}

static void fill_ID3D11Device2(void *table) {
    fill_ID3D11Device1(table);
    ID3D11Device2Vtbl *entries = table;
    (void)entries;
    ENTRY(entries, GetImmediateContext2, between_ID3D11Device2_GetImmediateContext2);
    ENTRY(entries, CreateDeferredContext2, between_ID3D11Device2_CreateDeferredContext2);
    ENTRY(entries, GetResourceTiling, between_ID3D11Device2_GetResourceTiling);
    ENTRY(entries, CheckMultisampleQualityLevels1, between_ID3D11Device2_CheckMultisampleQualityLevels1);
}

static void fill_ID3D11DeviceContext1(void *table) {
    fill_ID3D11DeviceContext(table);
    ID3D11DeviceContext1Vtbl *entries = table;
    (void)entries;
    ENTRY(entries, CopySubresourceRegion1, between_ID3D11DeviceContext1_CopySubresourceRegion1);
    ENTRY(entries, UpdateSubresource1, between_ID3D11DeviceContext1_UpdateSubresource1);
    ENTRY(entries, DiscardResource, between_ID3D11DeviceContext1_DiscardResource);
    ENTRY(entries, DiscardView, between_ID3D11DeviceContext1_DiscardView);
    ENTRY(entries, VSSetConstantBuffers1, between_ID3D11DeviceContext1_VSSetConstantBuffers1);
    ENTRY(entries, HSSetConstantBuffers1, between_ID3D11DeviceContext1_HSSetConstantBuffers1);
    ENTRY(entries, DSSetConstantBuffers1, between_ID3D11DeviceContext1_DSSetConstantBuffers1);
    ENTRY(entries, GSSetConstantBuffers1, between_ID3D11DeviceContext1_GSSetConstantBuffers1);
    ENTRY(entries, PSSetConstantBuffers1, between_ID3D11DeviceContext1_PSSetConstantBuffers1);
    ENTRY(entries, CSSetConstantBuffers1, between_ID3D11DeviceContext1_CSSetConstantBuffers1);
    ENTRY(entries, VSGetConstantBuffers1, between_ID3D11DeviceContext1_VSGetConstantBuffers1);
    ENTRY(entries, HSGetConstantBuffers1, between_ID3D11DeviceContext1_HSGetConstantBuffers1);
    ENTRY(entries, DSGetConstantBuffers1, between_ID3D11DeviceContext1_DSGetConstantBuffers1);
    ENTRY(entries, GSGetConstantBuffers1, between_ID3D11DeviceContext1_GSGetConstantBuffers1);
    ENTRY(entries, PSGetConstantBuffers1, between_ID3D11DeviceContext1_PSGetConstantBuffers1);
    ENTRY(entries, CSGetConstantBuffers1, between_ID3D11DeviceContext1_CSGetConstantBuffers1);
    ENTRY(entries, SwapDeviceContextState, between_ID3D11DeviceContext1_SwapDeviceContextState);
    ENTRY(entries, ClearView, between_ID3D11DeviceContext1_ClearView);
    ENTRY(entries, DiscardView1, between_ID3D11DeviceContext1_DiscardView1);
}

static void fill_ID3D11Query(void *table) {
    fill_ID3D11Asynchronous(table);
    ID3D11QueryVtbl *entries = table;
    (void)entries;
    ENTRY(entries, GetDesc, between_ID3D11Query_GetDesc);
}

static void fill_ID3D11RasterizerState1(void *table) {
    fill_ID3D11RasterizerState(table);
    ID3D11RasterizerState1Vtbl *entries = table;
    (void)entries;
    ENTRY(entries, GetDesc1, between_ID3D11RasterizerState1_GetDesc1);
}

static void fill_ID3D11RenderTargetView(void *table) {
    fill_ID3D11View(table);
    ID3D11RenderTargetViewVtbl *entries = table;
    (void)entries;
    ENTRY(entries, GetDesc, between_ID3D11RenderTargetView_GetDesc);
}

static void fill_ID3D11ShaderResourceView(void *table) {
    fill_ID3D11View(table);
    ID3D11ShaderResourceViewVtbl *entries = table;
    (void)entries;
    ENTRY(entries, GetDesc, between_ID3D11ShaderResourceView_GetDesc);
}

static void fill_ID3D11Texture1D(void *table) {
    fill_ID3D11Resource(table);
    ID3D11Texture1DVtbl *entries = table;
    (void)entries;
    ENTRY(entries, GetDesc, between_ID3D11Texture1D_GetDesc);
}

static void fill_ID3D11Texture2D(void *table) {
    fill_ID3D11Resource(table);
    ID3D11Texture2DVtbl *entries = table;
    (void)entries;
    ENTRY(entries, GetDesc, between_ID3D11Texture2D_GetDesc);
}

static void fill_ID3D11Texture3D(void *table) {
    fill_ID3D11Resource(table);
    ID3D11Texture3DVtbl *entries = table;
    (void)entries;
    ENTRY(entries, GetDesc, between_ID3D11Texture3D_GetDesc);
}

static void fill_ID3D11UnorderedAccessView(void *table) {
    fill_ID3D11View(table);
    ID3D11UnorderedAccessViewVtbl *entries = table;
    (void)entries;
    ENTRY(entries, GetDesc, between_ID3D11UnorderedAccessView_GetDesc);
}

static void fill_ID3D11VideoContext1(void *table) {
    fill_ID3D11VideoContext(table);
    ID3D11VideoContext1Vtbl *entries = table;
    (void)entries;
    ENTRY(entries, SubmitDecoderBuffers1, between_ID3D11VideoContext1_SubmitDecoderBuffers1);
    ENTRY(entries, GetDataForNewHardwareKey, between_ID3D11VideoContext1_GetDataForNewHardwareKey);
    ENTRY(entries, CheckCryptoSessionStatus, between_ID3D11VideoContext1_CheckCryptoSessionStatus);
    ENTRY(entries, DecoderEnableDownsampling, between_ID3D11VideoContext1_DecoderEnableDownsampling);
    ENTRY(entries, DecoderUpdateDownsampling, between_ID3D11VideoContext1_DecoderUpdateDownsampling);
    ENTRY(entries, VideoProcessorSetOutputColorSpace1, between_ID3D11VideoContext1_VideoProcessorSetOutputColorSpace1);
    ENTRY(entries, VideoProcessorSetOutputShaderUsage, between_ID3D11VideoContext1_VideoProcessorSetOutputShaderUsage);
    ENTRY(entries, VideoProcessorGetOutputColorSpace1, between_ID3D11VideoContext1_VideoProcessorGetOutputColorSpace1);
    ENTRY(entries, VideoProcessorGetOutputShaderUsage, between_ID3D11VideoContext1_VideoProcessorGetOutputShaderUsage);
    ENTRY(entries, VideoProcessorSetStreamColorSpace1, between_ID3D11VideoContext1_VideoProcessorSetStreamColorSpace1);
    ENTRY(entries, VideoProcessorSetStreamMirror, between_ID3D11VideoContext1_VideoProcessorSetStreamMirror);
    ENTRY(entries, VideoProcessorGetStreamColorSpace1, between_ID3D11VideoContext1_VideoProcessorGetStreamColorSpace1);
    ENTRY(entries, VideoProcessorGetStreamMirror, between_ID3D11VideoContext1_VideoProcessorGetStreamMirror);
    ENTRY(entries, VideoProcessorGetBehaviorHints, between_ID3D11VideoContext1_VideoProcessorGetBehaviorHints);
}

static void fill_ID3D11VideoDecoderOutputView(void *table) {
    fill_ID3D11View(table);
    ID3D11VideoDecoderOutputViewVtbl *entries = table;
    (void)entries;
    ENTRY(entries, GetDesc, between_ID3D11VideoDecoderOutputView_GetDesc);
}

static void fill_ID3D11VideoDevice2(void *table) {
    fill_ID3D11VideoDevice1(table);
    ID3D11VideoDevice2Vtbl *entries = table;
    (void)entries;
    ENTRY(entries, CheckFeatureSupport, between_ID3D11VideoDevice2_CheckFeatureSupport);
    ENTRY(entries, NegotiateCryptoSessionKeyExchangeMT, between_ID3D11VideoDevice2_NegotiateCryptoSessionKeyExchangeMT);
}

static void fill_ID3D11VideoProcessorEnumerator1(void *table) {
    fill_ID3D11VideoProcessorEnumerator(table);
    ID3D11VideoProcessorEnumerator1Vtbl *entries = table;
    (void)entries;
    ENTRY(entries, CheckVideoProcessorFormatConversion, between_ID3D11VideoProcessorEnumerator1_CheckVideoProcessorFormatConversion);
}

static void fill_ID3D11VideoProcessorInputView(void *table) {
    fill_ID3D11View(table);
    ID3D11VideoProcessorInputViewVtbl *entries = table;
    (void)entries;
    ENTRY(entries, GetDesc, between_ID3D11VideoProcessorInputView_GetDesc);
}

static void fill_ID3D11VideoProcessorOutputView(void *table) {
    fill_ID3D11View(table);
    ID3D11VideoProcessorOutputViewVtbl *entries = table;
    (void)entries;
    ENTRY(entries, GetDesc, between_ID3D11VideoProcessorOutputView_GetDesc);
}

static void fill_ID3D11Device3(void *table) {
    fill_ID3D11Device2(table);
    ID3D11Device3Vtbl *entries = table;
    (void)entries;
    ENTRY(entries, CreateTexture2D1, between_ID3D11Device3_CreateTexture2D1);
    ENTRY(entries, CreateTexture3D1, between_ID3D11Device3_CreateTexture3D1);
    ENTRY(entries, CreateRasterizerState2, between_ID3D11Device3_CreateRasterizerState2);
    ENTRY(entries, CreateShaderResourceView1, between_ID3D11Device3_CreateShaderResourceView1);
    ENTRY(entries, CreateUnorderedAccessView1, between_ID3D11Device3_CreateUnorderedAccessView1);
    ENTRY(entries, CreateRenderTargetView1, between_ID3D11Device3_CreateRenderTargetView1);
    ENTRY(entries, CreateQuery1, between_ID3D11Device3_CreateQuery1);
    ENTRY(entries, GetImmediateContext3, between_ID3D11Device3_GetImmediateContext3);
    ENTRY(entries, CreateDeferredContext3, between_ID3D11Device3_CreateDeferredContext3);
    ENTRY(entries, WriteToSubresource, between_ID3D11Device3_WriteToSubresource);
    ENTRY(entries, ReadFromSubresource, between_ID3D11Device3_ReadFromSubresource);
}

static void fill_ID3D11DeviceContext2(void *table) {
    fill_ID3D11DeviceContext1(table);
    ID3D11DeviceContext2Vtbl *entries = table;
    (void)entries;
    ENTRY(entries, UpdateTileMappings, between_ID3D11DeviceContext2_UpdateTileMappings);
    ENTRY(entries, CopyTileMappings, between_ID3D11DeviceContext2_CopyTileMappings);
    ENTRY(entries, CopyTiles, between_ID3D11DeviceContext2_CopyTiles);
    ENTRY(entries, UpdateTiles, between_ID3D11DeviceContext2_UpdateTiles);
    ENTRY(entries, ResizeTilePool, between_ID3D11DeviceContext2_ResizeTilePool);
    ENTRY(entries, TiledResourceBarrier, between_ID3D11DeviceContext2_TiledResourceBarrier);
    ENTRY(entries, IsAnnotationEnabled, between_ID3D11DeviceContext2_IsAnnotationEnabled);
    ENTRY(entries, SetMarkerInt, between_ID3D11DeviceContext2_SetMarkerInt);
    ENTRY(entries, BeginEventInt, between_ID3D11DeviceContext2_BeginEventInt);
    ENTRY(entries, EndEvent, between_ID3D11DeviceContext2_EndEvent);
}

static void fill_ID3D11Predicate(void *table) {
    fill_ID3D11Query(table);
    ID3D11PredicateVtbl *entries = table;
    (void)entries;
}

static void fill_ID3D11Query1(void *table) {
    fill_ID3D11Query(table);
    ID3D11Query1Vtbl *entries = table;
    (void)entries;
    ENTRY(entries, GetDesc1, between_ID3D11Query1_GetDesc1);
}

static void fill_ID3D11RasterizerState2(void *table) {
    fill_ID3D11RasterizerState1(table);
    ID3D11RasterizerState2Vtbl *entries = table;
    (void)entries;
    ENTRY(entries, GetDesc2, between_ID3D11RasterizerState2_GetDesc2);
}

static void fill_ID3D11RenderTargetView1(void *table) {
    fill_ID3D11RenderTargetView(table);
    ID3D11RenderTargetView1Vtbl *entries = table;
    (void)entries;
    ENTRY(entries, GetDesc1, between_ID3D11RenderTargetView1_GetDesc1);
}

static void fill_ID3D11ShaderResourceView1(void *table) {
    fill_ID3D11ShaderResourceView(table);
    ID3D11ShaderResourceView1Vtbl *entries = table;
    (void)entries;
    ENTRY(entries, GetDesc1, between_ID3D11ShaderResourceView1_GetDesc1);
}

static void fill_ID3D11Texture2D1(void *table) {
    fill_ID3D11Texture2D(table);
    ID3D11Texture2D1Vtbl *entries = table;
    (void)entries;
    ENTRY(entries, GetDesc1, between_ID3D11Texture2D1_GetDesc1);
}

static void fill_ID3D11Texture3D1(void *table) {
    fill_ID3D11Texture3D(table);
    ID3D11Texture3D1Vtbl *entries = table;
    (void)entries;
    ENTRY(entries, GetDesc1, between_ID3D11Texture3D1_GetDesc1);
}

static void fill_ID3D11UnorderedAccessView1(void *table) {
    fill_ID3D11UnorderedAccessView(table);
    ID3D11UnorderedAccessView1Vtbl *entries = table;
    (void)entries;
    ENTRY(entries, GetDesc1, between_ID3D11UnorderedAccessView1_GetDesc1);
}

static void fill_ID3D11VideoContext2(void *table) {
    fill_ID3D11VideoContext1(table);
    ID3D11VideoContext2Vtbl *entries = table;
    (void)entries;
    ENTRY(entries, VideoProcessorSetOutputHDRMetaData, between_ID3D11VideoContext2_VideoProcessorSetOutputHDRMetaData);
    ENTRY(entries, VideoProcessorGetOutputHDRMetaData, between_ID3D11VideoContext2_VideoProcessorGetOutputHDRMetaData);
    ENTRY(entries, VideoProcessorSetStreamHDRMetaData, between_ID3D11VideoContext2_VideoProcessorSetStreamHDRMetaData);
    ENTRY(entries, VideoProcessorGetStreamHDRMetaData, between_ID3D11VideoContext2_VideoProcessorGetStreamHDRMetaData);
}

static void fill_ID3D11Device4(void *table) {
    fill_ID3D11Device3(table);
    ID3D11Device4Vtbl *entries = table;
    (void)entries;
    ENTRY(entries, RegisterDeviceRemovedEvent, between_ID3D11Device4_RegisterDeviceRemovedEvent);
    ENTRY(entries, UnregisterDeviceRemoved, between_ID3D11Device4_UnregisterDeviceRemoved);
}

static void fill_ID3D11DeviceContext3(void *table) {
    fill_ID3D11DeviceContext2(table);
    ID3D11DeviceContext3Vtbl *entries = table;
    (void)entries;
    ENTRY(entries, Flush1, between_ID3D11DeviceContext3_Flush1);
    ENTRY(entries, SetHardwareProtectionState, between_ID3D11DeviceContext3_SetHardwareProtectionState);
    ENTRY(entries, GetHardwareProtectionState, between_ID3D11DeviceContext3_GetHardwareProtectionState);
}

static void fill_ID3D11VideoContext3(void *table) {
    fill_ID3D11VideoContext2(table);
    ID3D11VideoContext3Vtbl *entries = table;
    (void)entries;
    ENTRY(entries, DecoderBeginFrame1, between_ID3D11VideoContext3_DecoderBeginFrame1);
    ENTRY(entries, SubmitDecoderBuffers2, between_ID3D11VideoContext3_SubmitDecoderBuffers2);
}

static void fill_ID3D11Device5(void *table) {
    fill_ID3D11Device4(table);
    ID3D11Device5Vtbl *entries = table;
    (void)entries;
    ENTRY(entries, OpenSharedFence, between_ID3D11Device5_OpenSharedFence);
    ENTRY(entries, CreateFence, between_ID3D11Device5_CreateFence);
}

static void fill_ID3D11DeviceContext4(void *table) {
    fill_ID3D11DeviceContext3(table);
    ID3D11DeviceContext4Vtbl *entries = table;
    (void)entries;
    ENTRY(entries, Signal, between_ID3D11DeviceContext4_Signal);
    ENTRY(entries, Wait, between_ID3D11DeviceContext4_Wait);
}

#define KNOWN_CALLS_DIRECT3D_11 \
    {&IID_ID3D11Debug, fill_ID3D11Debug}, \
    {&IID_ID3D11Device, fill_ID3D11Device}, \
    {&IID_ID3D11DeviceChild, fill_ID3D11DeviceChild}, \
    {&IID_ID3D11InfoQueue, fill_ID3D11InfoQueue}, \
    {&IID_ID3D11Multithread, fill_ID3D11Multithread}, \
    {&IID_ID3D11RefDefaultTrackingOptions, fill_ID3D11RefDefaultTrackingOptions}, \
    {&IID_ID3D11RefTrackingOptions, fill_ID3D11RefTrackingOptions}, \
    {&IID_ID3D11ShaderTrace, fill_ID3D11ShaderTrace}, \
    {&IID_ID3D11ShaderTraceFactory, fill_ID3D11ShaderTraceFactory}, \
    {&IID_ID3D11SwitchToRef, fill_ID3D11SwitchToRef}, \
    {&IID_ID3D11TracingDevice, fill_ID3D11TracingDevice}, \
    {&IID_ID3D11VideoDevice, fill_ID3D11VideoDevice}, \
    {&IID_ID3DUserDefinedAnnotation, fill_ID3DUserDefinedAnnotation}, \
    {&IID_ID3D11Asynchronous, fill_ID3D11Asynchronous}, \
    {&IID_ID3D11AuthenticatedChannel, fill_ID3D11AuthenticatedChannel}, \
    {&IID_ID3D11BlendState, fill_ID3D11BlendState}, \
    {&IID_ID3D11ClassInstance, fill_ID3D11ClassInstance}, \
    {&IID_ID3D11ClassLinkage, fill_ID3D11ClassLinkage}, \
    {&IID_ID3D11CommandList, fill_ID3D11CommandList}, \
    {&IID_ID3D11ComputeShader, fill_ID3D11ComputeShader}, \
    {&IID_ID3D11CryptoSession, fill_ID3D11CryptoSession}, \
    {&IID_ID3D11DepthStencilState, fill_ID3D11DepthStencilState}, \
    {&IID_ID3D11Device1, fill_ID3D11Device1}, \
    {&IID_ID3D11DeviceContext, fill_ID3D11DeviceContext}, \
    {&IID_ID3D11DomainShader, fill_ID3D11DomainShader}, \
    {&IID_ID3D11Fence, fill_ID3D11Fence}, \
    {&IID_ID3D11GeometryShader, fill_ID3D11GeometryShader}, \
    {&IID_ID3D11HullShader, fill_ID3D11HullShader}, \
    {&IID_ID3D11InputLayout, fill_ID3D11InputLayout}, \
    {&IID_ID3D11PixelShader, fill_ID3D11PixelShader}, \
    {&IID_ID3D11RasterizerState, fill_ID3D11RasterizerState}, \
    {&IID_ID3D11Resource, fill_ID3D11Resource}, \
    {&IID_ID3D11SamplerState, fill_ID3D11SamplerState}, \
    {&IID_ID3D11VertexShader, fill_ID3D11VertexShader}, \
    {&IID_ID3D11VideoContext, fill_ID3D11VideoContext}, \
    {&IID_ID3D11VideoDecoder, fill_ID3D11VideoDecoder}, \
    {&IID_ID3D11VideoDevice1, fill_ID3D11VideoDevice1}, \
    {&IID_ID3D11VideoProcessor, fill_ID3D11VideoProcessor}, \
    {&IID_ID3D11VideoProcessorEnumerator, fill_ID3D11VideoProcessorEnumerator}, \
    {&IID_ID3D11View, fill_ID3D11View}, \
    {&IID_ID3DDeviceContextState, fill_ID3DDeviceContextState}, \
    {&IID_ID3D11BlendState1, fill_ID3D11BlendState1}, \
    {&IID_ID3D11Buffer, fill_ID3D11Buffer}, \
    {&IID_ID3D11Counter, fill_ID3D11Counter}, \
    {&IID_ID3D11DepthStencilView, fill_ID3D11DepthStencilView}, \
    {&IID_ID3D11Device2, fill_ID3D11Device2}, \
    {&IID_ID3D11DeviceContext1, fill_ID3D11DeviceContext1}, \
    {&IID_ID3D11Query, fill_ID3D11Query}, \
    {&IID_ID3D11RasterizerState1, fill_ID3D11RasterizerState1}, \
    {&IID_ID3D11RenderTargetView, fill_ID3D11RenderTargetView}, \
    {&IID_ID3D11ShaderResourceView, fill_ID3D11ShaderResourceView}, \
    {&IID_ID3D11Texture1D, fill_ID3D11Texture1D}, \
    {&IID_ID3D11Texture2D, fill_ID3D11Texture2D}, \
    {&IID_ID3D11Texture3D, fill_ID3D11Texture3D}, \
    {&IID_ID3D11UnorderedAccessView, fill_ID3D11UnorderedAccessView}, \
    {&IID_ID3D11VideoContext1, fill_ID3D11VideoContext1}, \
    {&IID_ID3D11VideoDecoderOutputView, fill_ID3D11VideoDecoderOutputView}, \
    {&IID_ID3D11VideoDevice2, fill_ID3D11VideoDevice2}, \
    {&IID_ID3D11VideoProcessorEnumerator1, fill_ID3D11VideoProcessorEnumerator1}, \
    {&IID_ID3D11VideoProcessorInputView, fill_ID3D11VideoProcessorInputView}, \
    {&IID_ID3D11VideoProcessorOutputView, fill_ID3D11VideoProcessorOutputView}, \
    {&IID_ID3D11Device3, fill_ID3D11Device3}, \
    {&IID_ID3D11DeviceContext2, fill_ID3D11DeviceContext2}, \
    {&IID_ID3D11Predicate, fill_ID3D11Predicate}, \
    {&IID_ID3D11Query1, fill_ID3D11Query1}, \
    {&IID_ID3D11RasterizerState2, fill_ID3D11RasterizerState2}, \
    {&IID_ID3D11RenderTargetView1, fill_ID3D11RenderTargetView1}, \
    {&IID_ID3D11ShaderResourceView1, fill_ID3D11ShaderResourceView1}, \
    {&IID_ID3D11Texture2D1, fill_ID3D11Texture2D1}, \
    {&IID_ID3D11Texture3D1, fill_ID3D11Texture3D1}, \
    {&IID_ID3D11UnorderedAccessView1, fill_ID3D11UnorderedAccessView1}, \
    {&IID_ID3D11VideoContext2, fill_ID3D11VideoContext2}, \
    {&IID_ID3D11Device4, fill_ID3D11Device4}, \
    {&IID_ID3D11DeviceContext3, fill_ID3D11DeviceContext3}, \
    {&IID_ID3D11VideoContext3, fill_ID3D11VideoContext3}, \
    {&IID_ID3D11Device5, fill_ID3D11Device5}, \
    {&IID_ID3D11DeviceContext4, fill_ID3D11DeviceContext4}, \

#define ENTRIES_CALLS_DIRECT3D_11 \
    {"ID3D11Debug::SetFeatureMask", offsetof(ID3D11DebugVtbl, SetFeatureMask)}, \
    {"ID3D11Debug::GetFeatureMask", offsetof(ID3D11DebugVtbl, GetFeatureMask)}, \
    {"ID3D11Debug::SetPresentPerRenderOpDelay", offsetof(ID3D11DebugVtbl, SetPresentPerRenderOpDelay)}, \
    {"ID3D11Debug::GetPresentPerRenderOpDelay", offsetof(ID3D11DebugVtbl, GetPresentPerRenderOpDelay)}, \
    {"ID3D11Debug::SetSwapChain", offsetof(ID3D11DebugVtbl, SetSwapChain)}, \
    {"ID3D11Debug::GetSwapChain", offsetof(ID3D11DebugVtbl, GetSwapChain)}, \
    {"ID3D11Debug::ValidateContext", offsetof(ID3D11DebugVtbl, ValidateContext)}, \
    {"ID3D11Debug::ReportLiveDeviceObjects", offsetof(ID3D11DebugVtbl, ReportLiveDeviceObjects)}, \
    {"ID3D11Debug::ValidateContextForDispatch", offsetof(ID3D11DebugVtbl, ValidateContextForDispatch)}, \
    {"ID3D11Device::CreateBuffer", offsetof(ID3D11DeviceVtbl, CreateBuffer)}, \
    {"ID3D11Device::CreateTexture1D", offsetof(ID3D11DeviceVtbl, CreateTexture1D)}, \
    {"ID3D11Device::CreateTexture2D", offsetof(ID3D11DeviceVtbl, CreateTexture2D)}, \
    {"ID3D11Device::CreateTexture3D", offsetof(ID3D11DeviceVtbl, CreateTexture3D)}, \
    {"ID3D11Device::CreateShaderResourceView", offsetof(ID3D11DeviceVtbl, CreateShaderResourceView)}, \
    {"ID3D11Device::CreateUnorderedAccessView", offsetof(ID3D11DeviceVtbl, CreateUnorderedAccessView)}, \
    {"ID3D11Device::CreateRenderTargetView", offsetof(ID3D11DeviceVtbl, CreateRenderTargetView)}, \
    {"ID3D11Device::CreateDepthStencilView", offsetof(ID3D11DeviceVtbl, CreateDepthStencilView)}, \
    {"ID3D11Device::CreateInputLayout", offsetof(ID3D11DeviceVtbl, CreateInputLayout)}, \
    {"ID3D11Device::CreateVertexShader", offsetof(ID3D11DeviceVtbl, CreateVertexShader)}, \
    {"ID3D11Device::CreateGeometryShader", offsetof(ID3D11DeviceVtbl, CreateGeometryShader)}, \
    {"ID3D11Device::CreateGeometryShaderWithStreamOutput", offsetof(ID3D11DeviceVtbl, CreateGeometryShaderWithStreamOutput)}, \
    {"ID3D11Device::CreatePixelShader", offsetof(ID3D11DeviceVtbl, CreatePixelShader)}, \
    {"ID3D11Device::CreateHullShader", offsetof(ID3D11DeviceVtbl, CreateHullShader)}, \
    {"ID3D11Device::CreateDomainShader", offsetof(ID3D11DeviceVtbl, CreateDomainShader)}, \
    {"ID3D11Device::CreateComputeShader", offsetof(ID3D11DeviceVtbl, CreateComputeShader)}, \
    {"ID3D11Device::CreateClassLinkage", offsetof(ID3D11DeviceVtbl, CreateClassLinkage)}, \
    {"ID3D11Device::CreateBlendState", offsetof(ID3D11DeviceVtbl, CreateBlendState)}, \
    {"ID3D11Device::CreateDepthStencilState", offsetof(ID3D11DeviceVtbl, CreateDepthStencilState)}, \
    {"ID3D11Device::CreateRasterizerState", offsetof(ID3D11DeviceVtbl, CreateRasterizerState)}, \
    {"ID3D11Device::CreateSamplerState", offsetof(ID3D11DeviceVtbl, CreateSamplerState)}, \
    {"ID3D11Device::CreateQuery", offsetof(ID3D11DeviceVtbl, CreateQuery)}, \
    {"ID3D11Device::CreatePredicate", offsetof(ID3D11DeviceVtbl, CreatePredicate)}, \
    {"ID3D11Device::CreateCounter", offsetof(ID3D11DeviceVtbl, CreateCounter)}, \
    {"ID3D11Device::CreateDeferredContext", offsetof(ID3D11DeviceVtbl, CreateDeferredContext)}, \
    {"ID3D11Device::OpenSharedResource", offsetof(ID3D11DeviceVtbl, OpenSharedResource)}, \
    {"ID3D11Device::CheckFormatSupport", offsetof(ID3D11DeviceVtbl, CheckFormatSupport)}, \
    {"ID3D11Device::CheckMultisampleQualityLevels", offsetof(ID3D11DeviceVtbl, CheckMultisampleQualityLevels)}, \
    {"ID3D11Device::CheckCounterInfo", offsetof(ID3D11DeviceVtbl, CheckCounterInfo)}, \
    {"ID3D11Device::CheckCounter", offsetof(ID3D11DeviceVtbl, CheckCounter)}, \
    {"ID3D11Device::CheckFeatureSupport", offsetof(ID3D11DeviceVtbl, CheckFeatureSupport)}, \
    {"ID3D11Device::GetPrivateData", offsetof(ID3D11DeviceVtbl, GetPrivateData)}, \
    {"ID3D11Device::SetPrivateData", offsetof(ID3D11DeviceVtbl, SetPrivateData)}, \
    {"ID3D11Device::SetPrivateDataInterface", offsetof(ID3D11DeviceVtbl, SetPrivateDataInterface)}, \
    {"ID3D11Device::GetFeatureLevel", offsetof(ID3D11DeviceVtbl, GetFeatureLevel)}, \
    {"ID3D11Device::GetCreationFlags", offsetof(ID3D11DeviceVtbl, GetCreationFlags)}, \
    {"ID3D11Device::GetDeviceRemovedReason", offsetof(ID3D11DeviceVtbl, GetDeviceRemovedReason)}, \
    {"ID3D11Device::GetImmediateContext", offsetof(ID3D11DeviceVtbl, GetImmediateContext)}, \
    {"ID3D11Device::SetExceptionMode", offsetof(ID3D11DeviceVtbl, SetExceptionMode)}, \
    {"ID3D11Device::GetExceptionMode", offsetof(ID3D11DeviceVtbl, GetExceptionMode)}, \
    {"ID3D11DeviceChild::GetDevice", offsetof(ID3D11DeviceChildVtbl, GetDevice)}, \
    {"ID3D11DeviceChild::GetPrivateData", offsetof(ID3D11DeviceChildVtbl, GetPrivateData)}, \
    {"ID3D11DeviceChild::SetPrivateData", offsetof(ID3D11DeviceChildVtbl, SetPrivateData)}, \
    {"ID3D11DeviceChild::SetPrivateDataInterface", offsetof(ID3D11DeviceChildVtbl, SetPrivateDataInterface)}, \
    {"ID3D11InfoQueue::SetMessageCountLimit", offsetof(ID3D11InfoQueueVtbl, SetMessageCountLimit)}, \
    {"ID3D11InfoQueue::ClearStoredMessages", offsetof(ID3D11InfoQueueVtbl, ClearStoredMessages)}, \
    {"ID3D11InfoQueue::GetMessage", offsetof(ID3D11InfoQueueVtbl, GetMessage)}, \
    {"ID3D11InfoQueue::GetNumMessagesAllowedByStorageFilter", offsetof(ID3D11InfoQueueVtbl, GetNumMessagesAllowedByStorageFilter)}, \
    {"ID3D11InfoQueue::GetNumMessagesDeniedByStorageFilter", offsetof(ID3D11InfoQueueVtbl, GetNumMessagesDeniedByStorageFilter)}, \
    {"ID3D11InfoQueue::GetNumStoredMessages", offsetof(ID3D11InfoQueueVtbl, GetNumStoredMessages)}, \
    {"ID3D11InfoQueue::GetNumStoredMessagesAllowedByRetrievalFilter", offsetof(ID3D11InfoQueueVtbl, GetNumStoredMessagesAllowedByRetrievalFilter)}, \
    {"ID3D11InfoQueue::GetNumMessagesDiscardedByMessageCountLimit", offsetof(ID3D11InfoQueueVtbl, GetNumMessagesDiscardedByMessageCountLimit)}, \
    {"ID3D11InfoQueue::GetMessageCountLimit", offsetof(ID3D11InfoQueueVtbl, GetMessageCountLimit)}, \
    {"ID3D11InfoQueue::AddStorageFilterEntries", offsetof(ID3D11InfoQueueVtbl, AddStorageFilterEntries)}, \
    {"ID3D11InfoQueue::GetStorageFilter", offsetof(ID3D11InfoQueueVtbl, GetStorageFilter)}, \
    {"ID3D11InfoQueue::ClearStorageFilter", offsetof(ID3D11InfoQueueVtbl, ClearStorageFilter)}, \
    {"ID3D11InfoQueue::PushEmptyStorageFilter", offsetof(ID3D11InfoQueueVtbl, PushEmptyStorageFilter)}, \
    {"ID3D11InfoQueue::PushCopyOfStorageFilter", offsetof(ID3D11InfoQueueVtbl, PushCopyOfStorageFilter)}, \
    {"ID3D11InfoQueue::PushStorageFilter", offsetof(ID3D11InfoQueueVtbl, PushStorageFilter)}, \
    {"ID3D11InfoQueue::PopStorageFilter", offsetof(ID3D11InfoQueueVtbl, PopStorageFilter)}, \
    {"ID3D11InfoQueue::GetStorageFilterStackSize", offsetof(ID3D11InfoQueueVtbl, GetStorageFilterStackSize)}, \
    {"ID3D11InfoQueue::AddRetrievalFilterEntries", offsetof(ID3D11InfoQueueVtbl, AddRetrievalFilterEntries)}, \
    {"ID3D11InfoQueue::GetRetrievalFilter", offsetof(ID3D11InfoQueueVtbl, GetRetrievalFilter)}, \
    {"ID3D11InfoQueue::ClearRetrievalFilter", offsetof(ID3D11InfoQueueVtbl, ClearRetrievalFilter)}, \
    {"ID3D11InfoQueue::PushEmptyRetrievalFilter", offsetof(ID3D11InfoQueueVtbl, PushEmptyRetrievalFilter)}, \
    {"ID3D11InfoQueue::PushCopyOfRetrievalFilter", offsetof(ID3D11InfoQueueVtbl, PushCopyOfRetrievalFilter)}, \
    {"ID3D11InfoQueue::PushRetrievalFilter", offsetof(ID3D11InfoQueueVtbl, PushRetrievalFilter)}, \
    {"ID3D11InfoQueue::PopRetrievalFilter", offsetof(ID3D11InfoQueueVtbl, PopRetrievalFilter)}, \
    {"ID3D11InfoQueue::GetRetrievalFilterStackSize", offsetof(ID3D11InfoQueueVtbl, GetRetrievalFilterStackSize)}, \
    {"ID3D11InfoQueue::AddMessage", offsetof(ID3D11InfoQueueVtbl, AddMessage)}, \
    {"ID3D11InfoQueue::AddApplicationMessage", offsetof(ID3D11InfoQueueVtbl, AddApplicationMessage)}, \
    {"ID3D11InfoQueue::SetBreakOnCategory", offsetof(ID3D11InfoQueueVtbl, SetBreakOnCategory)}, \
    {"ID3D11InfoQueue::SetBreakOnSeverity", offsetof(ID3D11InfoQueueVtbl, SetBreakOnSeverity)}, \
    {"ID3D11InfoQueue::SetBreakOnID", offsetof(ID3D11InfoQueueVtbl, SetBreakOnID)}, \
    {"ID3D11InfoQueue::GetBreakOnCategory", offsetof(ID3D11InfoQueueVtbl, GetBreakOnCategory)}, \
    {"ID3D11InfoQueue::GetBreakOnSeverity", offsetof(ID3D11InfoQueueVtbl, GetBreakOnSeverity)}, \
    {"ID3D11InfoQueue::GetBreakOnID", offsetof(ID3D11InfoQueueVtbl, GetBreakOnID)}, \
    {"ID3D11InfoQueue::SetMuteDebugOutput", offsetof(ID3D11InfoQueueVtbl, SetMuteDebugOutput)}, \
    {"ID3D11InfoQueue::GetMuteDebugOutput", offsetof(ID3D11InfoQueueVtbl, GetMuteDebugOutput)}, \
    {"ID3D11Multithread::Enter", offsetof(ID3D11MultithreadVtbl, Enter)}, \
    {"ID3D11Multithread::Leave", offsetof(ID3D11MultithreadVtbl, Leave)}, \
    {"ID3D11Multithread::SetMultithreadProtected", offsetof(ID3D11MultithreadVtbl, SetMultithreadProtected)}, \
    {"ID3D11Multithread::GetMultithreadProtected", offsetof(ID3D11MultithreadVtbl, GetMultithreadProtected)}, \
    {"ID3D11RefDefaultTrackingOptions::SetTrackingOptions", offsetof(ID3D11RefDefaultTrackingOptionsVtbl, SetTrackingOptions)}, \
    {"ID3D11RefTrackingOptions::SetTrackingOptions", offsetof(ID3D11RefTrackingOptionsVtbl, SetTrackingOptions)}, \
    {"ID3D11ShaderTrace::TraceReady", offsetof(ID3D11ShaderTraceVtbl, TraceReady)}, \
    {"ID3D11ShaderTrace::ResetTrace", offsetof(ID3D11ShaderTraceVtbl, ResetTrace)}, \
    {"ID3D11ShaderTrace::GetTraceStats", offsetof(ID3D11ShaderTraceVtbl, GetTraceStats)}, \
    {"ID3D11ShaderTrace::PSSelectStamp", offsetof(ID3D11ShaderTraceVtbl, PSSelectStamp)}, \
    {"ID3D11ShaderTrace::GetInitialRegisterContents", offsetof(ID3D11ShaderTraceVtbl, GetInitialRegisterContents)}, \
    {"ID3D11ShaderTrace::GetStep", offsetof(ID3D11ShaderTraceVtbl, GetStep)}, \
    {"ID3D11ShaderTrace::GetWrittenRegister", offsetof(ID3D11ShaderTraceVtbl, GetWrittenRegister)}, \
    {"ID3D11ShaderTrace::GetReadRegister", offsetof(ID3D11ShaderTraceVtbl, GetReadRegister)}, \
    {"ID3D11ShaderTraceFactory::CreateShaderTrace", offsetof(ID3D11ShaderTraceFactoryVtbl, CreateShaderTrace)}, \
    {"ID3D11SwitchToRef::SetUseRef", offsetof(ID3D11SwitchToRefVtbl, SetUseRef)}, \
    {"ID3D11SwitchToRef::GetUseRef", offsetof(ID3D11SwitchToRefVtbl, GetUseRef)}, \
    {"ID3D11TracingDevice::SetShaderTrackingOptionsByType", offsetof(ID3D11TracingDeviceVtbl, SetShaderTrackingOptionsByType)}, \
    {"ID3D11TracingDevice::SetShaderTrackingOptions", offsetof(ID3D11TracingDeviceVtbl, SetShaderTrackingOptions)}, \
    {"ID3D11VideoDevice::CreateVideoDecoder", offsetof(ID3D11VideoDeviceVtbl, CreateVideoDecoder)}, \
    {"ID3D11VideoDevice::CreateVideoProcessor", offsetof(ID3D11VideoDeviceVtbl, CreateVideoProcessor)}, \
    {"ID3D11VideoDevice::CreateAuthenticatedChannel", offsetof(ID3D11VideoDeviceVtbl, CreateAuthenticatedChannel)}, \
    {"ID3D11VideoDevice::CreateCryptoSession", offsetof(ID3D11VideoDeviceVtbl, CreateCryptoSession)}, \
    {"ID3D11VideoDevice::CreateVideoDecoderOutputView", offsetof(ID3D11VideoDeviceVtbl, CreateVideoDecoderOutputView)}, \
    {"ID3D11VideoDevice::CreateVideoProcessorInputView", offsetof(ID3D11VideoDeviceVtbl, CreateVideoProcessorInputView)}, \
    {"ID3D11VideoDevice::CreateVideoProcessorOutputView", offsetof(ID3D11VideoDeviceVtbl, CreateVideoProcessorOutputView)}, \
    {"ID3D11VideoDevice::CreateVideoProcessorEnumerator", offsetof(ID3D11VideoDeviceVtbl, CreateVideoProcessorEnumerator)}, \
    {"ID3D11VideoDevice::GetVideoDecoderProfileCount", offsetof(ID3D11VideoDeviceVtbl, GetVideoDecoderProfileCount)}, \
    {"ID3D11VideoDevice::GetVideoDecoderProfile", offsetof(ID3D11VideoDeviceVtbl, GetVideoDecoderProfile)}, \
    {"ID3D11VideoDevice::CheckVideoDecoderFormat", offsetof(ID3D11VideoDeviceVtbl, CheckVideoDecoderFormat)}, \
    {"ID3D11VideoDevice::GetVideoDecoderConfigCount", offsetof(ID3D11VideoDeviceVtbl, GetVideoDecoderConfigCount)}, \
    {"ID3D11VideoDevice::GetVideoDecoderConfig", offsetof(ID3D11VideoDeviceVtbl, GetVideoDecoderConfig)}, \
    {"ID3D11VideoDevice::GetContentProtectionCaps", offsetof(ID3D11VideoDeviceVtbl, GetContentProtectionCaps)}, \
    {"ID3D11VideoDevice::CheckCryptoKeyExchange", offsetof(ID3D11VideoDeviceVtbl, CheckCryptoKeyExchange)}, \
    {"ID3D11VideoDevice::SetPrivateData", offsetof(ID3D11VideoDeviceVtbl, SetPrivateData)}, \
    {"ID3D11VideoDevice::SetPrivateDataInterface", offsetof(ID3D11VideoDeviceVtbl, SetPrivateDataInterface)}, \
    {"ID3DUserDefinedAnnotation::BeginEvent", offsetof(ID3DUserDefinedAnnotationVtbl, BeginEvent)}, \
    {"ID3DUserDefinedAnnotation::EndEvent", offsetof(ID3DUserDefinedAnnotationVtbl, EndEvent)}, \
    {"ID3DUserDefinedAnnotation::SetMarker", offsetof(ID3DUserDefinedAnnotationVtbl, SetMarker)}, \
    {"ID3DUserDefinedAnnotation::GetStatus", offsetof(ID3DUserDefinedAnnotationVtbl, GetStatus)}, \
    {"ID3D11Asynchronous::GetDataSize", offsetof(ID3D11AsynchronousVtbl, GetDataSize)}, \
    {"ID3D11AuthenticatedChannel::GetCertificateSize", offsetof(ID3D11AuthenticatedChannelVtbl, GetCertificateSize)}, \
    {"ID3D11AuthenticatedChannel::GetCertificate", offsetof(ID3D11AuthenticatedChannelVtbl, GetCertificate)}, \
    {"ID3D11AuthenticatedChannel::GetChannelHandle", offsetof(ID3D11AuthenticatedChannelVtbl, GetChannelHandle)}, \
    {"ID3D11BlendState::GetDesc", offsetof(ID3D11BlendStateVtbl, GetDesc)}, \
    {"ID3D11ClassInstance::GetClassLinkage", offsetof(ID3D11ClassInstanceVtbl, GetClassLinkage)}, \
    {"ID3D11ClassInstance::GetDesc", offsetof(ID3D11ClassInstanceVtbl, GetDesc)}, \
    {"ID3D11ClassInstance::GetInstanceName", offsetof(ID3D11ClassInstanceVtbl, GetInstanceName)}, \
    {"ID3D11ClassInstance::GetTypeName", offsetof(ID3D11ClassInstanceVtbl, GetTypeName)}, \
    {"ID3D11ClassLinkage::GetClassInstance", offsetof(ID3D11ClassLinkageVtbl, GetClassInstance)}, \
    {"ID3D11ClassLinkage::CreateClassInstance", offsetof(ID3D11ClassLinkageVtbl, CreateClassInstance)}, \
    {"ID3D11CommandList::GetContextFlags", offsetof(ID3D11CommandListVtbl, GetContextFlags)}, \
    {"ID3D11CryptoSession::GetCryptoType", offsetof(ID3D11CryptoSessionVtbl, GetCryptoType)}, \
    {"ID3D11CryptoSession::GetDecoderProfile", offsetof(ID3D11CryptoSessionVtbl, GetDecoderProfile)}, \
    {"ID3D11CryptoSession::GetCertificateSize", offsetof(ID3D11CryptoSessionVtbl, GetCertificateSize)}, \
    {"ID3D11CryptoSession::GetCertificate", offsetof(ID3D11CryptoSessionVtbl, GetCertificate)}, \
    {"ID3D11CryptoSession::GetCryptoSessionHandle", offsetof(ID3D11CryptoSessionVtbl, GetCryptoSessionHandle)}, \
    {"ID3D11DepthStencilState::GetDesc", offsetof(ID3D11DepthStencilStateVtbl, GetDesc)}, \
    {"ID3D11Device1::GetImmediateContext1", offsetof(ID3D11Device1Vtbl, GetImmediateContext1)}, \
    {"ID3D11Device1::CreateDeferredContext1", offsetof(ID3D11Device1Vtbl, CreateDeferredContext1)}, \
    {"ID3D11Device1::CreateBlendState1", offsetof(ID3D11Device1Vtbl, CreateBlendState1)}, \
    {"ID3D11Device1::CreateRasterizerState1", offsetof(ID3D11Device1Vtbl, CreateRasterizerState1)}, \
    {"ID3D11Device1::CreateDeviceContextState", offsetof(ID3D11Device1Vtbl, CreateDeviceContextState)}, \
    {"ID3D11Device1::OpenSharedResource1", offsetof(ID3D11Device1Vtbl, OpenSharedResource1)}, \
    {"ID3D11Device1::OpenSharedResourceByName", offsetof(ID3D11Device1Vtbl, OpenSharedResourceByName)}, \
    {"ID3D11DeviceContext::VSSetConstantBuffers", offsetof(ID3D11DeviceContextVtbl, VSSetConstantBuffers)}, \
    {"ID3D11DeviceContext::PSSetShaderResources", offsetof(ID3D11DeviceContextVtbl, PSSetShaderResources)}, \
    {"ID3D11DeviceContext::PSSetShader", offsetof(ID3D11DeviceContextVtbl, PSSetShader)}, \
    {"ID3D11DeviceContext::PSSetSamplers", offsetof(ID3D11DeviceContextVtbl, PSSetSamplers)}, \
    {"ID3D11DeviceContext::VSSetShader", offsetof(ID3D11DeviceContextVtbl, VSSetShader)}, \
    {"ID3D11DeviceContext::DrawIndexed", offsetof(ID3D11DeviceContextVtbl, DrawIndexed)}, \
    {"ID3D11DeviceContext::Draw", offsetof(ID3D11DeviceContextVtbl, Draw)}, \
    {"ID3D11DeviceContext::Map", offsetof(ID3D11DeviceContextVtbl, Map)}, \
    {"ID3D11DeviceContext::Unmap", offsetof(ID3D11DeviceContextVtbl, Unmap)}, \
    {"ID3D11DeviceContext::PSSetConstantBuffers", offsetof(ID3D11DeviceContextVtbl, PSSetConstantBuffers)}, \
    {"ID3D11DeviceContext::IASetInputLayout", offsetof(ID3D11DeviceContextVtbl, IASetInputLayout)}, \
    {"ID3D11DeviceContext::IASetVertexBuffers", offsetof(ID3D11DeviceContextVtbl, IASetVertexBuffers)}, \
    {"ID3D11DeviceContext::IASetIndexBuffer", offsetof(ID3D11DeviceContextVtbl, IASetIndexBuffer)}, \
    {"ID3D11DeviceContext::DrawIndexedInstanced", offsetof(ID3D11DeviceContextVtbl, DrawIndexedInstanced)}, \
    {"ID3D11DeviceContext::DrawInstanced", offsetof(ID3D11DeviceContextVtbl, DrawInstanced)}, \
    {"ID3D11DeviceContext::GSSetConstantBuffers", offsetof(ID3D11DeviceContextVtbl, GSSetConstantBuffers)}, \
    {"ID3D11DeviceContext::GSSetShader", offsetof(ID3D11DeviceContextVtbl, GSSetShader)}, \
    {"ID3D11DeviceContext::IASetPrimitiveTopology", offsetof(ID3D11DeviceContextVtbl, IASetPrimitiveTopology)}, \
    {"ID3D11DeviceContext::VSSetShaderResources", offsetof(ID3D11DeviceContextVtbl, VSSetShaderResources)}, \
    {"ID3D11DeviceContext::VSSetSamplers", offsetof(ID3D11DeviceContextVtbl, VSSetSamplers)}, \
    {"ID3D11DeviceContext::Begin", offsetof(ID3D11DeviceContextVtbl, Begin)}, \
    {"ID3D11DeviceContext::End", offsetof(ID3D11DeviceContextVtbl, End)}, \
    {"ID3D11DeviceContext::GetData", offsetof(ID3D11DeviceContextVtbl, GetData)}, \
    {"ID3D11DeviceContext::SetPredication", offsetof(ID3D11DeviceContextVtbl, SetPredication)}, \
    {"ID3D11DeviceContext::GSSetShaderResources", offsetof(ID3D11DeviceContextVtbl, GSSetShaderResources)}, \
    {"ID3D11DeviceContext::GSSetSamplers", offsetof(ID3D11DeviceContextVtbl, GSSetSamplers)}, \
    {"ID3D11DeviceContext::OMSetRenderTargets", offsetof(ID3D11DeviceContextVtbl, OMSetRenderTargets)}, \
    {"ID3D11DeviceContext::OMSetRenderTargetsAndUnorderedAccessViews", offsetof(ID3D11DeviceContextVtbl, OMSetRenderTargetsAndUnorderedAccessViews)}, \
    {"ID3D11DeviceContext::OMSetBlendState", offsetof(ID3D11DeviceContextVtbl, OMSetBlendState)}, \
    {"ID3D11DeviceContext::OMSetDepthStencilState", offsetof(ID3D11DeviceContextVtbl, OMSetDepthStencilState)}, \
    {"ID3D11DeviceContext::SOSetTargets", offsetof(ID3D11DeviceContextVtbl, SOSetTargets)}, \
    {"ID3D11DeviceContext::DrawAuto", offsetof(ID3D11DeviceContextVtbl, DrawAuto)}, \
    {"ID3D11DeviceContext::DrawIndexedInstancedIndirect", offsetof(ID3D11DeviceContextVtbl, DrawIndexedInstancedIndirect)}, \
    {"ID3D11DeviceContext::DrawInstancedIndirect", offsetof(ID3D11DeviceContextVtbl, DrawInstancedIndirect)}, \
    {"ID3D11DeviceContext::Dispatch", offsetof(ID3D11DeviceContextVtbl, Dispatch)}, \
    {"ID3D11DeviceContext::DispatchIndirect", offsetof(ID3D11DeviceContextVtbl, DispatchIndirect)}, \
    {"ID3D11DeviceContext::RSSetState", offsetof(ID3D11DeviceContextVtbl, RSSetState)}, \
    {"ID3D11DeviceContext::RSSetViewports", offsetof(ID3D11DeviceContextVtbl, RSSetViewports)}, \
    {"ID3D11DeviceContext::RSSetScissorRects", offsetof(ID3D11DeviceContextVtbl, RSSetScissorRects)}, \
    {"ID3D11DeviceContext::CopySubresourceRegion", offsetof(ID3D11DeviceContextVtbl, CopySubresourceRegion)}, \
    {"ID3D11DeviceContext::CopyResource", offsetof(ID3D11DeviceContextVtbl, CopyResource)}, \
    {"ID3D11DeviceContext::UpdateSubresource", offsetof(ID3D11DeviceContextVtbl, UpdateSubresource)}, \
    {"ID3D11DeviceContext::CopyStructureCount", offsetof(ID3D11DeviceContextVtbl, CopyStructureCount)}, \
    {"ID3D11DeviceContext::ClearRenderTargetView", offsetof(ID3D11DeviceContextVtbl, ClearRenderTargetView)}, \
    {"ID3D11DeviceContext::ClearUnorderedAccessViewUint", offsetof(ID3D11DeviceContextVtbl, ClearUnorderedAccessViewUint)}, \
    {"ID3D11DeviceContext::ClearUnorderedAccessViewFloat", offsetof(ID3D11DeviceContextVtbl, ClearUnorderedAccessViewFloat)}, \
    {"ID3D11DeviceContext::ClearDepthStencilView", offsetof(ID3D11DeviceContextVtbl, ClearDepthStencilView)}, \
    {"ID3D11DeviceContext::GenerateMips", offsetof(ID3D11DeviceContextVtbl, GenerateMips)}, \
    {"ID3D11DeviceContext::SetResourceMinLOD", offsetof(ID3D11DeviceContextVtbl, SetResourceMinLOD)}, \
    {"ID3D11DeviceContext::GetResourceMinLOD", offsetof(ID3D11DeviceContextVtbl, GetResourceMinLOD)}, \
    {"ID3D11DeviceContext::ResolveSubresource", offsetof(ID3D11DeviceContextVtbl, ResolveSubresource)}, \
    {"ID3D11DeviceContext::ExecuteCommandList", offsetof(ID3D11DeviceContextVtbl, ExecuteCommandList)}, \
    {"ID3D11DeviceContext::HSSetShaderResources", offsetof(ID3D11DeviceContextVtbl, HSSetShaderResources)}, \
    {"ID3D11DeviceContext::HSSetShader", offsetof(ID3D11DeviceContextVtbl, HSSetShader)}, \
    {"ID3D11DeviceContext::HSSetSamplers", offsetof(ID3D11DeviceContextVtbl, HSSetSamplers)}, \
    {"ID3D11DeviceContext::HSSetConstantBuffers", offsetof(ID3D11DeviceContextVtbl, HSSetConstantBuffers)}, \
    {"ID3D11DeviceContext::DSSetShaderResources", offsetof(ID3D11DeviceContextVtbl, DSSetShaderResources)}, \
    {"ID3D11DeviceContext::DSSetShader", offsetof(ID3D11DeviceContextVtbl, DSSetShader)}, \
    {"ID3D11DeviceContext::DSSetSamplers", offsetof(ID3D11DeviceContextVtbl, DSSetSamplers)}, \
    {"ID3D11DeviceContext::DSSetConstantBuffers", offsetof(ID3D11DeviceContextVtbl, DSSetConstantBuffers)}, \
    {"ID3D11DeviceContext::CSSetShaderResources", offsetof(ID3D11DeviceContextVtbl, CSSetShaderResources)}, \
    {"ID3D11DeviceContext::CSSetUnorderedAccessViews", offsetof(ID3D11DeviceContextVtbl, CSSetUnorderedAccessViews)}, \
    {"ID3D11DeviceContext::CSSetShader", offsetof(ID3D11DeviceContextVtbl, CSSetShader)}, \
    {"ID3D11DeviceContext::CSSetSamplers", offsetof(ID3D11DeviceContextVtbl, CSSetSamplers)}, \
    {"ID3D11DeviceContext::CSSetConstantBuffers", offsetof(ID3D11DeviceContextVtbl, CSSetConstantBuffers)}, \
    {"ID3D11DeviceContext::VSGetConstantBuffers", offsetof(ID3D11DeviceContextVtbl, VSGetConstantBuffers)}, \
    {"ID3D11DeviceContext::PSGetShaderResources", offsetof(ID3D11DeviceContextVtbl, PSGetShaderResources)}, \
    {"ID3D11DeviceContext::PSGetShader", offsetof(ID3D11DeviceContextVtbl, PSGetShader)}, \
    {"ID3D11DeviceContext::PSGetSamplers", offsetof(ID3D11DeviceContextVtbl, PSGetSamplers)}, \
    {"ID3D11DeviceContext::VSGetShader", offsetof(ID3D11DeviceContextVtbl, VSGetShader)}, \
    {"ID3D11DeviceContext::PSGetConstantBuffers", offsetof(ID3D11DeviceContextVtbl, PSGetConstantBuffers)}, \
    {"ID3D11DeviceContext::IAGetInputLayout", offsetof(ID3D11DeviceContextVtbl, IAGetInputLayout)}, \
    {"ID3D11DeviceContext::IAGetVertexBuffers", offsetof(ID3D11DeviceContextVtbl, IAGetVertexBuffers)}, \
    {"ID3D11DeviceContext::IAGetIndexBuffer", offsetof(ID3D11DeviceContextVtbl, IAGetIndexBuffer)}, \
    {"ID3D11DeviceContext::GSGetConstantBuffers", offsetof(ID3D11DeviceContextVtbl, GSGetConstantBuffers)}, \
    {"ID3D11DeviceContext::GSGetShader", offsetof(ID3D11DeviceContextVtbl, GSGetShader)}, \
    {"ID3D11DeviceContext::IAGetPrimitiveTopology", offsetof(ID3D11DeviceContextVtbl, IAGetPrimitiveTopology)}, \
    {"ID3D11DeviceContext::VSGetShaderResources", offsetof(ID3D11DeviceContextVtbl, VSGetShaderResources)}, \
    {"ID3D11DeviceContext::VSGetSamplers", offsetof(ID3D11DeviceContextVtbl, VSGetSamplers)}, \
    {"ID3D11DeviceContext::GetPredication", offsetof(ID3D11DeviceContextVtbl, GetPredication)}, \
    {"ID3D11DeviceContext::GSGetShaderResources", offsetof(ID3D11DeviceContextVtbl, GSGetShaderResources)}, \
    {"ID3D11DeviceContext::GSGetSamplers", offsetof(ID3D11DeviceContextVtbl, GSGetSamplers)}, \
    {"ID3D11DeviceContext::OMGetRenderTargets", offsetof(ID3D11DeviceContextVtbl, OMGetRenderTargets)}, \
    {"ID3D11DeviceContext::OMGetRenderTargetsAndUnorderedAccessViews", offsetof(ID3D11DeviceContextVtbl, OMGetRenderTargetsAndUnorderedAccessViews)}, \
    {"ID3D11DeviceContext::OMGetBlendState", offsetof(ID3D11DeviceContextVtbl, OMGetBlendState)}, \
    {"ID3D11DeviceContext::OMGetDepthStencilState", offsetof(ID3D11DeviceContextVtbl, OMGetDepthStencilState)}, \
    {"ID3D11DeviceContext::SOGetTargets", offsetof(ID3D11DeviceContextVtbl, SOGetTargets)}, \
    {"ID3D11DeviceContext::RSGetState", offsetof(ID3D11DeviceContextVtbl, RSGetState)}, \
    {"ID3D11DeviceContext::RSGetViewports", offsetof(ID3D11DeviceContextVtbl, RSGetViewports)}, \
    {"ID3D11DeviceContext::RSGetScissorRects", offsetof(ID3D11DeviceContextVtbl, RSGetScissorRects)}, \
    {"ID3D11DeviceContext::HSGetShaderResources", offsetof(ID3D11DeviceContextVtbl, HSGetShaderResources)}, \
    {"ID3D11DeviceContext::HSGetShader", offsetof(ID3D11DeviceContextVtbl, HSGetShader)}, \
    {"ID3D11DeviceContext::HSGetSamplers", offsetof(ID3D11DeviceContextVtbl, HSGetSamplers)}, \
    {"ID3D11DeviceContext::HSGetConstantBuffers", offsetof(ID3D11DeviceContextVtbl, HSGetConstantBuffers)}, \
    {"ID3D11DeviceContext::DSGetShaderResources", offsetof(ID3D11DeviceContextVtbl, DSGetShaderResources)}, \
    {"ID3D11DeviceContext::DSGetShader", offsetof(ID3D11DeviceContextVtbl, DSGetShader)}, \
    {"ID3D11DeviceContext::DSGetSamplers", offsetof(ID3D11DeviceContextVtbl, DSGetSamplers)}, \
    {"ID3D11DeviceContext::DSGetConstantBuffers", offsetof(ID3D11DeviceContextVtbl, DSGetConstantBuffers)}, \
    {"ID3D11DeviceContext::CSGetShaderResources", offsetof(ID3D11DeviceContextVtbl, CSGetShaderResources)}, \
    {"ID3D11DeviceContext::CSGetUnorderedAccessViews", offsetof(ID3D11DeviceContextVtbl, CSGetUnorderedAccessViews)}, \
    {"ID3D11DeviceContext::CSGetShader", offsetof(ID3D11DeviceContextVtbl, CSGetShader)}, \
    {"ID3D11DeviceContext::CSGetSamplers", offsetof(ID3D11DeviceContextVtbl, CSGetSamplers)}, \
    {"ID3D11DeviceContext::CSGetConstantBuffers", offsetof(ID3D11DeviceContextVtbl, CSGetConstantBuffers)}, \
    {"ID3D11DeviceContext::ClearState", offsetof(ID3D11DeviceContextVtbl, ClearState)}, \
    {"ID3D11DeviceContext::Flush", offsetof(ID3D11DeviceContextVtbl, Flush)}, \
    {"ID3D11DeviceContext::GetType", offsetof(ID3D11DeviceContextVtbl, GetType)}, \
    {"ID3D11DeviceContext::GetContextFlags", offsetof(ID3D11DeviceContextVtbl, GetContextFlags)}, \
    {"ID3D11DeviceContext::FinishCommandList", offsetof(ID3D11DeviceContextVtbl, FinishCommandList)}, \
    {"ID3D11Fence::CreateSharedHandle", offsetof(ID3D11FenceVtbl, CreateSharedHandle)}, \
    {"ID3D11Fence::GetCompletedValue", offsetof(ID3D11FenceVtbl, GetCompletedValue)}, \
    {"ID3D11Fence::SetEventOnCompletion", offsetof(ID3D11FenceVtbl, SetEventOnCompletion)}, \
    {"ID3D11RasterizerState::GetDesc", offsetof(ID3D11RasterizerStateVtbl, GetDesc)}, \
    {"ID3D11Resource::GetType", offsetof(ID3D11ResourceVtbl, GetType)}, \
    {"ID3D11Resource::SetEvictionPriority", offsetof(ID3D11ResourceVtbl, SetEvictionPriority)}, \
    {"ID3D11Resource::GetEvictionPriority", offsetof(ID3D11ResourceVtbl, GetEvictionPriority)}, \
    {"ID3D11SamplerState::GetDesc", offsetof(ID3D11SamplerStateVtbl, GetDesc)}, \
    {"ID3D11VideoContext::GetDecoderBuffer", offsetof(ID3D11VideoContextVtbl, GetDecoderBuffer)}, \
    {"ID3D11VideoContext::ReleaseDecoderBuffer", offsetof(ID3D11VideoContextVtbl, ReleaseDecoderBuffer)}, \
    {"ID3D11VideoContext::DecoderBeginFrame", offsetof(ID3D11VideoContextVtbl, DecoderBeginFrame)}, \
    {"ID3D11VideoContext::DecoderEndFrame", offsetof(ID3D11VideoContextVtbl, DecoderEndFrame)}, \
    {"ID3D11VideoContext::SubmitDecoderBuffers", offsetof(ID3D11VideoContextVtbl, SubmitDecoderBuffers)}, \
    {"ID3D11VideoContext::DecoderExtension", offsetof(ID3D11VideoContextVtbl, DecoderExtension)}, \
    {"ID3D11VideoContext::VideoProcessorSetOutputTargetRect", offsetof(ID3D11VideoContextVtbl, VideoProcessorSetOutputTargetRect)}, \
    {"ID3D11VideoContext::VideoProcessorSetOutputBackgroundColor", offsetof(ID3D11VideoContextVtbl, VideoProcessorSetOutputBackgroundColor)}, \
    {"ID3D11VideoContext::VideoProcessorSetOutputColorSpace", offsetof(ID3D11VideoContextVtbl, VideoProcessorSetOutputColorSpace)}, \
    {"ID3D11VideoContext::VideoProcessorSetOutputAlphaFillMode", offsetof(ID3D11VideoContextVtbl, VideoProcessorSetOutputAlphaFillMode)}, \
    {"ID3D11VideoContext::VideoProcessorSetOutputConstriction", offsetof(ID3D11VideoContextVtbl, VideoProcessorSetOutputConstriction)}, \
    {"ID3D11VideoContext::VideoProcessorSetOutputStereoMode", offsetof(ID3D11VideoContextVtbl, VideoProcessorSetOutputStereoMode)}, \
    {"ID3D11VideoContext::VideoProcessorSetOutputExtension", offsetof(ID3D11VideoContextVtbl, VideoProcessorSetOutputExtension)}, \
    {"ID3D11VideoContext::VideoProcessorGetOutputTargetRect", offsetof(ID3D11VideoContextVtbl, VideoProcessorGetOutputTargetRect)}, \
    {"ID3D11VideoContext::VideoProcessorGetOutputBackgroundColor", offsetof(ID3D11VideoContextVtbl, VideoProcessorGetOutputBackgroundColor)}, \
    {"ID3D11VideoContext::VideoProcessorGetOutputColorSpace", offsetof(ID3D11VideoContextVtbl, VideoProcessorGetOutputColorSpace)}, \
    {"ID3D11VideoContext::VideoProcessorGetOutputAlphaFillMode", offsetof(ID3D11VideoContextVtbl, VideoProcessorGetOutputAlphaFillMode)}, \
    {"ID3D11VideoContext::VideoProcessorGetOutputConstriction", offsetof(ID3D11VideoContextVtbl, VideoProcessorGetOutputConstriction)}, \
    {"ID3D11VideoContext::VideoProcessorGetOutputStereoMode", offsetof(ID3D11VideoContextVtbl, VideoProcessorGetOutputStereoMode)}, \
    {"ID3D11VideoContext::VideoProcessorGetOutputExtension", offsetof(ID3D11VideoContextVtbl, VideoProcessorGetOutputExtension)}, \
    {"ID3D11VideoContext::VideoProcessorSetStreamFrameFormat", offsetof(ID3D11VideoContextVtbl, VideoProcessorSetStreamFrameFormat)}, \
    {"ID3D11VideoContext::VideoProcessorSetStreamColorSpace", offsetof(ID3D11VideoContextVtbl, VideoProcessorSetStreamColorSpace)}, \
    {"ID3D11VideoContext::VideoProcessorSetStreamOutputRate", offsetof(ID3D11VideoContextVtbl, VideoProcessorSetStreamOutputRate)}, \
    {"ID3D11VideoContext::VideoProcessorSetStreamSourceRect", offsetof(ID3D11VideoContextVtbl, VideoProcessorSetStreamSourceRect)}, \
    {"ID3D11VideoContext::VideoProcessorSetStreamDestRect", offsetof(ID3D11VideoContextVtbl, VideoProcessorSetStreamDestRect)}, \
    {"ID3D11VideoContext::VideoProcessorSetStreamAlpha", offsetof(ID3D11VideoContextVtbl, VideoProcessorSetStreamAlpha)}, \
    {"ID3D11VideoContext::VideoProcessorSetStreamPalette", offsetof(ID3D11VideoContextVtbl, VideoProcessorSetStreamPalette)}, \
    {"ID3D11VideoContext::VideoProcessorSetStreamPixelAspectRatio", offsetof(ID3D11VideoContextVtbl, VideoProcessorSetStreamPixelAspectRatio)}, \
    {"ID3D11VideoContext::VideoProcessorSetStreamLumaKey", offsetof(ID3D11VideoContextVtbl, VideoProcessorSetStreamLumaKey)}, \
    {"ID3D11VideoContext::VideoProcessorSetStreamStereoFormat", offsetof(ID3D11VideoContextVtbl, VideoProcessorSetStreamStereoFormat)}, \
    {"ID3D11VideoContext::VideoProcessorSetStreamAutoProcessingMode", offsetof(ID3D11VideoContextVtbl, VideoProcessorSetStreamAutoProcessingMode)}, \
    {"ID3D11VideoContext::VideoProcessorSetStreamFilter", offsetof(ID3D11VideoContextVtbl, VideoProcessorSetStreamFilter)}, \
    {"ID3D11VideoContext::VideoProcessorSetStreamExtension", offsetof(ID3D11VideoContextVtbl, VideoProcessorSetStreamExtension)}, \
    {"ID3D11VideoContext::VideoProcessorGetStreamFrameFormat", offsetof(ID3D11VideoContextVtbl, VideoProcessorGetStreamFrameFormat)}, \
    {"ID3D11VideoContext::VideoProcessorGetStreamColorSpace", offsetof(ID3D11VideoContextVtbl, VideoProcessorGetStreamColorSpace)}, \
    {"ID3D11VideoContext::VideoProcessorGetStreamOutputRate", offsetof(ID3D11VideoContextVtbl, VideoProcessorGetStreamOutputRate)}, \
    {"ID3D11VideoContext::VideoProcessorGetStreamSourceRect", offsetof(ID3D11VideoContextVtbl, VideoProcessorGetStreamSourceRect)}, \
    {"ID3D11VideoContext::VideoProcessorGetStreamDestRect", offsetof(ID3D11VideoContextVtbl, VideoProcessorGetStreamDestRect)}, \
    {"ID3D11VideoContext::VideoProcessorGetStreamAlpha", offsetof(ID3D11VideoContextVtbl, VideoProcessorGetStreamAlpha)}, \
    {"ID3D11VideoContext::VideoProcessorGetStreamPalette", offsetof(ID3D11VideoContextVtbl, VideoProcessorGetStreamPalette)}, \
    {"ID3D11VideoContext::VideoProcessorGetStreamPixelAspectRatio", offsetof(ID3D11VideoContextVtbl, VideoProcessorGetStreamPixelAspectRatio)}, \
    {"ID3D11VideoContext::VideoProcessorGetStreamLumaKey", offsetof(ID3D11VideoContextVtbl, VideoProcessorGetStreamLumaKey)}, \
    {"ID3D11VideoContext::VideoProcessorGetStreamStereoFormat", offsetof(ID3D11VideoContextVtbl, VideoProcessorGetStreamStereoFormat)}, \
    {"ID3D11VideoContext::VideoProcessorGetStreamAutoProcessingMode", offsetof(ID3D11VideoContextVtbl, VideoProcessorGetStreamAutoProcessingMode)}, \
    {"ID3D11VideoContext::VideoProcessorGetStreamFilter", offsetof(ID3D11VideoContextVtbl, VideoProcessorGetStreamFilter)}, \
    {"ID3D11VideoContext::VideoProcessorGetStreamExtension", offsetof(ID3D11VideoContextVtbl, VideoProcessorGetStreamExtension)}, \
    {"ID3D11VideoContext::VideoProcessorBlt", offsetof(ID3D11VideoContextVtbl, VideoProcessorBlt)}, \
    {"ID3D11VideoContext::NegotiateCryptoSessionKeyExchange", offsetof(ID3D11VideoContextVtbl, NegotiateCryptoSessionKeyExchange)}, \
    {"ID3D11VideoContext::EncryptionBlt", offsetof(ID3D11VideoContextVtbl, EncryptionBlt)}, \
    {"ID3D11VideoContext::DecryptionBlt", offsetof(ID3D11VideoContextVtbl, DecryptionBlt)}, \
    {"ID3D11VideoContext::StartSessionKeyRefresh", offsetof(ID3D11VideoContextVtbl, StartSessionKeyRefresh)}, \
    {"ID3D11VideoContext::FinishSessionKeyRefresh", offsetof(ID3D11VideoContextVtbl, FinishSessionKeyRefresh)}, \
    {"ID3D11VideoContext::GetEncryptionBltKey", offsetof(ID3D11VideoContextVtbl, GetEncryptionBltKey)}, \
    {"ID3D11VideoContext::NegotiateAuthenticatedChannelKeyExchange", offsetof(ID3D11VideoContextVtbl, NegotiateAuthenticatedChannelKeyExchange)}, \
    {"ID3D11VideoContext::QueryAuthenticatedChannel", offsetof(ID3D11VideoContextVtbl, QueryAuthenticatedChannel)}, \
    {"ID3D11VideoContext::ConfigureAuthenticatedChannel", offsetof(ID3D11VideoContextVtbl, ConfigureAuthenticatedChannel)}, \
    {"ID3D11VideoContext::VideoProcessorSetStreamRotation", offsetof(ID3D11VideoContextVtbl, VideoProcessorSetStreamRotation)}, \
    {"ID3D11VideoContext::VideoProcessorGetStreamRotation", offsetof(ID3D11VideoContextVtbl, VideoProcessorGetStreamRotation)}, \
    {"ID3D11VideoDecoder::GetCreationParameters", offsetof(ID3D11VideoDecoderVtbl, GetCreationParameters)}, \
    {"ID3D11VideoDecoder::GetDriverHandle", offsetof(ID3D11VideoDecoderVtbl, GetDriverHandle)}, \
    {"ID3D11VideoDevice1::GetCryptoSessionPrivateDataSize", offsetof(ID3D11VideoDevice1Vtbl, GetCryptoSessionPrivateDataSize)}, \
    {"ID3D11VideoDevice1::GetVideoDecoderCaps", offsetof(ID3D11VideoDevice1Vtbl, GetVideoDecoderCaps)}, \
    {"ID3D11VideoDevice1::CheckVideoDecoderDownsampling", offsetof(ID3D11VideoDevice1Vtbl, CheckVideoDecoderDownsampling)}, \
    {"ID3D11VideoDevice1::RecommendVideoDecoderDownsampleParameters", offsetof(ID3D11VideoDevice1Vtbl, RecommendVideoDecoderDownsampleParameters)}, \
    {"ID3D11VideoProcessor::GetContentDesc", offsetof(ID3D11VideoProcessorVtbl, GetContentDesc)}, \
    {"ID3D11VideoProcessor::GetRateConversionCaps", offsetof(ID3D11VideoProcessorVtbl, GetRateConversionCaps)}, \
    {"ID3D11VideoProcessorEnumerator::GetVideoProcessorContentDesc", offsetof(ID3D11VideoProcessorEnumeratorVtbl, GetVideoProcessorContentDesc)}, \
    {"ID3D11VideoProcessorEnumerator::CheckVideoProcessorFormat", offsetof(ID3D11VideoProcessorEnumeratorVtbl, CheckVideoProcessorFormat)}, \
    {"ID3D11VideoProcessorEnumerator::GetVideoProcessorCaps", offsetof(ID3D11VideoProcessorEnumeratorVtbl, GetVideoProcessorCaps)}, \
    {"ID3D11VideoProcessorEnumerator::GetVideoProcessorRateConversionCaps", offsetof(ID3D11VideoProcessorEnumeratorVtbl, GetVideoProcessorRateConversionCaps)}, \
    {"ID3D11VideoProcessorEnumerator::GetVideoProcessorCustomRate", offsetof(ID3D11VideoProcessorEnumeratorVtbl, GetVideoProcessorCustomRate)}, \
    {"ID3D11VideoProcessorEnumerator::GetVideoProcessorFilterRange", offsetof(ID3D11VideoProcessorEnumeratorVtbl, GetVideoProcessorFilterRange)}, \
    {"ID3D11View::GetResource", offsetof(ID3D11ViewVtbl, GetResource)}, \
    {"ID3D11BlendState1::GetDesc1", offsetof(ID3D11BlendState1Vtbl, GetDesc1)}, \
    {"ID3D11Buffer::GetDesc", offsetof(ID3D11BufferVtbl, GetDesc)}, \
    {"ID3D11Counter::GetDesc", offsetof(ID3D11CounterVtbl, GetDesc)}, \
    {"ID3D11DepthStencilView::GetDesc", offsetof(ID3D11DepthStencilViewVtbl, GetDesc)}, \
    {"ID3D11Device2::GetImmediateContext2", offsetof(ID3D11Device2Vtbl, GetImmediateContext2)}, \
    {"ID3D11Device2::CreateDeferredContext2", offsetof(ID3D11Device2Vtbl, CreateDeferredContext2)}, \
    {"ID3D11Device2::GetResourceTiling", offsetof(ID3D11Device2Vtbl, GetResourceTiling)}, \
    {"ID3D11Device2::CheckMultisampleQualityLevels1", offsetof(ID3D11Device2Vtbl, CheckMultisampleQualityLevels1)}, \
    {"ID3D11DeviceContext1::CopySubresourceRegion1", offsetof(ID3D11DeviceContext1Vtbl, CopySubresourceRegion1)}, \
    {"ID3D11DeviceContext1::UpdateSubresource1", offsetof(ID3D11DeviceContext1Vtbl, UpdateSubresource1)}, \
    {"ID3D11DeviceContext1::DiscardResource", offsetof(ID3D11DeviceContext1Vtbl, DiscardResource)}, \
    {"ID3D11DeviceContext1::DiscardView", offsetof(ID3D11DeviceContext1Vtbl, DiscardView)}, \
    {"ID3D11DeviceContext1::VSSetConstantBuffers1", offsetof(ID3D11DeviceContext1Vtbl, VSSetConstantBuffers1)}, \
    {"ID3D11DeviceContext1::HSSetConstantBuffers1", offsetof(ID3D11DeviceContext1Vtbl, HSSetConstantBuffers1)}, \
    {"ID3D11DeviceContext1::DSSetConstantBuffers1", offsetof(ID3D11DeviceContext1Vtbl, DSSetConstantBuffers1)}, \
    {"ID3D11DeviceContext1::GSSetConstantBuffers1", offsetof(ID3D11DeviceContext1Vtbl, GSSetConstantBuffers1)}, \
    {"ID3D11DeviceContext1::PSSetConstantBuffers1", offsetof(ID3D11DeviceContext1Vtbl, PSSetConstantBuffers1)}, \
    {"ID3D11DeviceContext1::CSSetConstantBuffers1", offsetof(ID3D11DeviceContext1Vtbl, CSSetConstantBuffers1)}, \
    {"ID3D11DeviceContext1::VSGetConstantBuffers1", offsetof(ID3D11DeviceContext1Vtbl, VSGetConstantBuffers1)}, \
    {"ID3D11DeviceContext1::HSGetConstantBuffers1", offsetof(ID3D11DeviceContext1Vtbl, HSGetConstantBuffers1)}, \
    {"ID3D11DeviceContext1::DSGetConstantBuffers1", offsetof(ID3D11DeviceContext1Vtbl, DSGetConstantBuffers1)}, \
    {"ID3D11DeviceContext1::GSGetConstantBuffers1", offsetof(ID3D11DeviceContext1Vtbl, GSGetConstantBuffers1)}, \
    {"ID3D11DeviceContext1::PSGetConstantBuffers1", offsetof(ID3D11DeviceContext1Vtbl, PSGetConstantBuffers1)}, \
    {"ID3D11DeviceContext1::CSGetConstantBuffers1", offsetof(ID3D11DeviceContext1Vtbl, CSGetConstantBuffers1)}, \
    {"ID3D11DeviceContext1::SwapDeviceContextState", offsetof(ID3D11DeviceContext1Vtbl, SwapDeviceContextState)}, \
    {"ID3D11DeviceContext1::ClearView", offsetof(ID3D11DeviceContext1Vtbl, ClearView)}, \
    {"ID3D11DeviceContext1::DiscardView1", offsetof(ID3D11DeviceContext1Vtbl, DiscardView1)}, \
    {"ID3D11Query::GetDesc", offsetof(ID3D11QueryVtbl, GetDesc)}, \
    {"ID3D11RasterizerState1::GetDesc1", offsetof(ID3D11RasterizerState1Vtbl, GetDesc1)}, \
    {"ID3D11RenderTargetView::GetDesc", offsetof(ID3D11RenderTargetViewVtbl, GetDesc)}, \
    {"ID3D11ShaderResourceView::GetDesc", offsetof(ID3D11ShaderResourceViewVtbl, GetDesc)}, \
    {"ID3D11Texture1D::GetDesc", offsetof(ID3D11Texture1DVtbl, GetDesc)}, \
    {"ID3D11Texture2D::GetDesc", offsetof(ID3D11Texture2DVtbl, GetDesc)}, \
    {"ID3D11Texture3D::GetDesc", offsetof(ID3D11Texture3DVtbl, GetDesc)}, \
    {"ID3D11UnorderedAccessView::GetDesc", offsetof(ID3D11UnorderedAccessViewVtbl, GetDesc)}, \
    {"ID3D11VideoContext1::SubmitDecoderBuffers1", offsetof(ID3D11VideoContext1Vtbl, SubmitDecoderBuffers1)}, \
    {"ID3D11VideoContext1::GetDataForNewHardwareKey", offsetof(ID3D11VideoContext1Vtbl, GetDataForNewHardwareKey)}, \
    {"ID3D11VideoContext1::CheckCryptoSessionStatus", offsetof(ID3D11VideoContext1Vtbl, CheckCryptoSessionStatus)}, \
    {"ID3D11VideoContext1::DecoderEnableDownsampling", offsetof(ID3D11VideoContext1Vtbl, DecoderEnableDownsampling)}, \
    {"ID3D11VideoContext1::DecoderUpdateDownsampling", offsetof(ID3D11VideoContext1Vtbl, DecoderUpdateDownsampling)}, \
    {"ID3D11VideoContext1::VideoProcessorSetOutputColorSpace1", offsetof(ID3D11VideoContext1Vtbl, VideoProcessorSetOutputColorSpace1)}, \
    {"ID3D11VideoContext1::VideoProcessorSetOutputShaderUsage", offsetof(ID3D11VideoContext1Vtbl, VideoProcessorSetOutputShaderUsage)}, \
    {"ID3D11VideoContext1::VideoProcessorGetOutputColorSpace1", offsetof(ID3D11VideoContext1Vtbl, VideoProcessorGetOutputColorSpace1)}, \
    {"ID3D11VideoContext1::VideoProcessorGetOutputShaderUsage", offsetof(ID3D11VideoContext1Vtbl, VideoProcessorGetOutputShaderUsage)}, \
    {"ID3D11VideoContext1::VideoProcessorSetStreamColorSpace1", offsetof(ID3D11VideoContext1Vtbl, VideoProcessorSetStreamColorSpace1)}, \
    {"ID3D11VideoContext1::VideoProcessorSetStreamMirror", offsetof(ID3D11VideoContext1Vtbl, VideoProcessorSetStreamMirror)}, \
    {"ID3D11VideoContext1::VideoProcessorGetStreamColorSpace1", offsetof(ID3D11VideoContext1Vtbl, VideoProcessorGetStreamColorSpace1)}, \
    {"ID3D11VideoContext1::VideoProcessorGetStreamMirror", offsetof(ID3D11VideoContext1Vtbl, VideoProcessorGetStreamMirror)}, \
    {"ID3D11VideoContext1::VideoProcessorGetBehaviorHints", offsetof(ID3D11VideoContext1Vtbl, VideoProcessorGetBehaviorHints)}, \
    {"ID3D11VideoDecoderOutputView::GetDesc", offsetof(ID3D11VideoDecoderOutputViewVtbl, GetDesc)}, \
    {"ID3D11VideoDevice2::CheckFeatureSupport", offsetof(ID3D11VideoDevice2Vtbl, CheckFeatureSupport)}, \
    {"ID3D11VideoDevice2::NegotiateCryptoSessionKeyExchangeMT", offsetof(ID3D11VideoDevice2Vtbl, NegotiateCryptoSessionKeyExchangeMT)}, \
    {"ID3D11VideoProcessorEnumerator1::CheckVideoProcessorFormatConversion", offsetof(ID3D11VideoProcessorEnumerator1Vtbl, CheckVideoProcessorFormatConversion)}, \
    {"ID3D11VideoProcessorInputView::GetDesc", offsetof(ID3D11VideoProcessorInputViewVtbl, GetDesc)}, \
    {"ID3D11VideoProcessorOutputView::GetDesc", offsetof(ID3D11VideoProcessorOutputViewVtbl, GetDesc)}, \
    {"ID3D11Device3::CreateTexture2D1", offsetof(ID3D11Device3Vtbl, CreateTexture2D1)}, \
    {"ID3D11Device3::CreateTexture3D1", offsetof(ID3D11Device3Vtbl, CreateTexture3D1)}, \
    {"ID3D11Device3::CreateRasterizerState2", offsetof(ID3D11Device3Vtbl, CreateRasterizerState2)}, \
    {"ID3D11Device3::CreateShaderResourceView1", offsetof(ID3D11Device3Vtbl, CreateShaderResourceView1)}, \
    {"ID3D11Device3::CreateUnorderedAccessView1", offsetof(ID3D11Device3Vtbl, CreateUnorderedAccessView1)}, \
    {"ID3D11Device3::CreateRenderTargetView1", offsetof(ID3D11Device3Vtbl, CreateRenderTargetView1)}, \
    {"ID3D11Device3::CreateQuery1", offsetof(ID3D11Device3Vtbl, CreateQuery1)}, \
    {"ID3D11Device3::GetImmediateContext3", offsetof(ID3D11Device3Vtbl, GetImmediateContext3)}, \
    {"ID3D11Device3::CreateDeferredContext3", offsetof(ID3D11Device3Vtbl, CreateDeferredContext3)}, \
    {"ID3D11Device3::WriteToSubresource", offsetof(ID3D11Device3Vtbl, WriteToSubresource)}, \
    {"ID3D11Device3::ReadFromSubresource", offsetof(ID3D11Device3Vtbl, ReadFromSubresource)}, \
    {"ID3D11DeviceContext2::UpdateTileMappings", offsetof(ID3D11DeviceContext2Vtbl, UpdateTileMappings)}, \
    {"ID3D11DeviceContext2::CopyTileMappings", offsetof(ID3D11DeviceContext2Vtbl, CopyTileMappings)}, \
    {"ID3D11DeviceContext2::CopyTiles", offsetof(ID3D11DeviceContext2Vtbl, CopyTiles)}, \
    {"ID3D11DeviceContext2::UpdateTiles", offsetof(ID3D11DeviceContext2Vtbl, UpdateTiles)}, \
    {"ID3D11DeviceContext2::ResizeTilePool", offsetof(ID3D11DeviceContext2Vtbl, ResizeTilePool)}, \
    {"ID3D11DeviceContext2::TiledResourceBarrier", offsetof(ID3D11DeviceContext2Vtbl, TiledResourceBarrier)}, \
    {"ID3D11DeviceContext2::IsAnnotationEnabled", offsetof(ID3D11DeviceContext2Vtbl, IsAnnotationEnabled)}, \
    {"ID3D11DeviceContext2::SetMarkerInt", offsetof(ID3D11DeviceContext2Vtbl, SetMarkerInt)}, \
    {"ID3D11DeviceContext2::BeginEventInt", offsetof(ID3D11DeviceContext2Vtbl, BeginEventInt)}, \
    {"ID3D11DeviceContext2::EndEvent", offsetof(ID3D11DeviceContext2Vtbl, EndEvent)}, \
    {"ID3D11Query1::GetDesc1", offsetof(ID3D11Query1Vtbl, GetDesc1)}, \
    {"ID3D11RasterizerState2::GetDesc2", offsetof(ID3D11RasterizerState2Vtbl, GetDesc2)}, \
    {"ID3D11RenderTargetView1::GetDesc1", offsetof(ID3D11RenderTargetView1Vtbl, GetDesc1)}, \
    {"ID3D11ShaderResourceView1::GetDesc1", offsetof(ID3D11ShaderResourceView1Vtbl, GetDesc1)}, \
    {"ID3D11Texture2D1::GetDesc1", offsetof(ID3D11Texture2D1Vtbl, GetDesc1)}, \
    {"ID3D11Texture3D1::GetDesc1", offsetof(ID3D11Texture3D1Vtbl, GetDesc1)}, \
    {"ID3D11UnorderedAccessView1::GetDesc1", offsetof(ID3D11UnorderedAccessView1Vtbl, GetDesc1)}, \
    {"ID3D11VideoContext2::VideoProcessorSetOutputHDRMetaData", offsetof(ID3D11VideoContext2Vtbl, VideoProcessorSetOutputHDRMetaData)}, \
    {"ID3D11VideoContext2::VideoProcessorGetOutputHDRMetaData", offsetof(ID3D11VideoContext2Vtbl, VideoProcessorGetOutputHDRMetaData)}, \
    {"ID3D11VideoContext2::VideoProcessorSetStreamHDRMetaData", offsetof(ID3D11VideoContext2Vtbl, VideoProcessorSetStreamHDRMetaData)}, \
    {"ID3D11VideoContext2::VideoProcessorGetStreamHDRMetaData", offsetof(ID3D11VideoContext2Vtbl, VideoProcessorGetStreamHDRMetaData)}, \
    {"ID3D11Device4::RegisterDeviceRemovedEvent", offsetof(ID3D11Device4Vtbl, RegisterDeviceRemovedEvent)}, \
    {"ID3D11Device4::UnregisterDeviceRemoved", offsetof(ID3D11Device4Vtbl, UnregisterDeviceRemoved)}, \
    {"ID3D11DeviceContext3::Flush1", offsetof(ID3D11DeviceContext3Vtbl, Flush1)}, \
    {"ID3D11DeviceContext3::SetHardwareProtectionState", offsetof(ID3D11DeviceContext3Vtbl, SetHardwareProtectionState)}, \
    {"ID3D11DeviceContext3::GetHardwareProtectionState", offsetof(ID3D11DeviceContext3Vtbl, GetHardwareProtectionState)}, \
    {"ID3D11VideoContext3::DecoderBeginFrame1", offsetof(ID3D11VideoContext3Vtbl, DecoderBeginFrame1)}, \
    {"ID3D11VideoContext3::SubmitDecoderBuffers2", offsetof(ID3D11VideoContext3Vtbl, SubmitDecoderBuffers2)}, \
    {"ID3D11Device5::OpenSharedFence", offsetof(ID3D11Device5Vtbl, OpenSharedFence)}, \
    {"ID3D11Device5::CreateFence", offsetof(ID3D11Device5Vtbl, CreateFence)}, \
    {"ID3D11DeviceContext4::Signal", offsetof(ID3D11DeviceContext4Vtbl, Signal)}, \
    {"ID3D11DeviceContext4::Wait", offsetof(ID3D11DeviceContext4Vtbl, Wait)}, \

#endif
