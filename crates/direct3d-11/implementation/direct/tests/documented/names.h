/* Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
 *
 * The documented names of what both glues of direct3d-11 take from the generator's table (src/glue_between.rs). */
#ifndef NAMES_DIRECT3D_11
#define NAMES_DIRECT3D_11

#define INTERFACES_DIRECT3D_11(row) \
    row(ID3D11Asynchronous) row(ID3D11AuthenticatedChannel) row(ID3D11BlendState) row(ID3D11BlendState1) row(ID3D11Buffer) row(ID3D11ClassInstance) \
    row(ID3D11ClassLinkage) row(ID3D11CommandList) row(ID3D11ComputeShader) row(ID3D11Counter) row(ID3D11CryptoSession) row(ID3D11Debug) \
    row(ID3D11DepthStencilState) row(ID3D11DepthStencilView) row(ID3D11Device) row(ID3D11Device1) row(ID3D11Device2) row(ID3D11Device3) \
    row(ID3D11Device4) row(ID3D11Device5) row(ID3D11DeviceChild) row(ID3D11DeviceContext) row(ID3D11DeviceContext1) row(ID3D11DeviceContext2) \
    row(ID3D11DeviceContext3) row(ID3D11DeviceContext4) row(ID3D11DomainShader) row(ID3D11Fence) row(ID3D11GeometryShader) row(ID3D11HullShader) \
    row(ID3D11InfoQueue) row(ID3D11InputLayout) row(ID3D11Multithread) row(ID3D11PixelShader) row(ID3D11Predicate) row(ID3D11Query) row(ID3D11Query1) \
    row(ID3D11RasterizerState) row(ID3D11RasterizerState1) row(ID3D11RasterizerState2) row(ID3D11RefDefaultTrackingOptions) \
    row(ID3D11RefTrackingOptions) row(ID3D11RenderTargetView) row(ID3D11RenderTargetView1) row(ID3D11Resource) row(ID3D11SamplerState) \
    row(ID3D11ShaderResourceView) row(ID3D11ShaderResourceView1) row(ID3D11ShaderTrace) row(ID3D11ShaderTraceFactory) row(ID3D11SwitchToRef) \
    row(ID3D11Texture1D) row(ID3D11Texture2D) row(ID3D11Texture2D1) row(ID3D11Texture3D) row(ID3D11Texture3D1) row(ID3D11TracingDevice) \
    row(ID3D11UnorderedAccessView) row(ID3D11UnorderedAccessView1) row(ID3D11VertexShader) row(ID3D11VideoContext) row(ID3D11VideoContext1) \
    row(ID3D11VideoContext2) row(ID3D11VideoContext3) row(ID3D11VideoDecoder) row(ID3D11VideoDecoderOutputView) row(ID3D11VideoDevice) \
    row(ID3D11VideoDevice1) row(ID3D11VideoDevice2) row(ID3D11VideoProcessor) row(ID3D11VideoProcessorEnumerator) row(ID3D11VideoProcessorEnumerator1) \
    row(ID3D11VideoProcessorInputView) row(ID3D11VideoProcessorOutputView) row(ID3D11View) row(ID3DDeviceContextState) row(ID3DUserDefinedAnnotation) \

#define METHODS_DIRECT3D_11(row) \
    row(ID3D11Asynchronous, GetDataSize, uint32_t) row(ID3D11AuthenticatedChannel, GetCertificateSize, HRESULT, uint32_t *) \
    row(ID3D11AuthenticatedChannel, GetCertificate, HRESULT, uint32_t, uint8_t *) row(ID3D11AuthenticatedChannel, GetChannelHandle, void, HANDLE *) \
    row(ID3D11BlendState, GetDesc, void, D3D11_BLEND_DESC *) row(ID3D11BlendState1, GetDesc1, void, D3D11_BLEND_DESC1 *) \
    row(ID3D11Buffer, GetDesc, void, D3D11_BUFFER_DESC *) row(ID3D11ClassInstance, GetClassLinkage, void, ID3D11ClassLinkage **) \
    row(ID3D11ClassInstance, GetDesc, void, D3D11_CLASS_INSTANCE_DESC *) row(ID3D11ClassInstance, GetInstanceName, void, PSTR, uintptr_t *) \
    row(ID3D11ClassInstance, GetTypeName, void, PSTR, uintptr_t *) \
    row(ID3D11ClassLinkage, GetClassInstance, HRESULT, PSTR, uint32_t, ID3D11ClassInstance **) \
    row(ID3D11ClassLinkage, CreateClassInstance, HRESULT, PSTR, uint32_t, uint32_t, uint32_t, uint32_t, ID3D11ClassInstance **) \
    row(ID3D11CommandList, GetContextFlags, uint32_t) row(ID3D11Counter, GetDesc, void, D3D11_COUNTER_DESC *) \
    row(ID3D11CryptoSession, GetCryptoType, void, GUID *) row(ID3D11CryptoSession, GetDecoderProfile, void, GUID *) \
    row(ID3D11CryptoSession, GetCertificateSize, HRESULT, uint32_t *) row(ID3D11CryptoSession, GetCertificate, HRESULT, uint32_t, uint8_t *) \
    row(ID3D11CryptoSession, GetCryptoSessionHandle, void, HANDLE *) row(ID3D11Debug, SetFeatureMask, HRESULT, uint32_t) \
    row(ID3D11Debug, GetFeatureMask, uint32_t) row(ID3D11Debug, SetPresentPerRenderOpDelay, HRESULT, uint32_t) \
    row(ID3D11Debug, GetPresentPerRenderOpDelay, uint32_t) row(ID3D11Debug, SetSwapChain, HRESULT, IDXGISwapChain *) \
    row(ID3D11Debug, GetSwapChain, HRESULT, IDXGISwapChain **) row(ID3D11Debug, ValidateContext, HRESULT, ID3D11DeviceContext *) \
    row(ID3D11Debug, ReportLiveDeviceObjects, HRESULT, D3D11_RLDO_FLAGS) row(ID3D11Debug, ValidateContextForDispatch, HRESULT, ID3D11DeviceContext *) \
    row(ID3D11DepthStencilState, GetDesc, void, D3D11_DEPTH_STENCIL_DESC *) \
    row(ID3D11DepthStencilView, GetDesc, void, D3D11_DEPTH_STENCIL_VIEW_DESC *) \
    row(ID3D11Device, CreateBuffer, HRESULT, D3D11_BUFFER_DESC *, D3D11_SUBRESOURCE_DATA *, ID3D11Buffer **) \
    row(ID3D11Device, CreateTexture1D, HRESULT, D3D11_TEXTURE1D_DESC *, D3D11_SUBRESOURCE_DATA *, ID3D11Texture1D **) \
    row(ID3D11Device, CreateTexture2D, HRESULT, D3D11_TEXTURE2D_DESC *, D3D11_SUBRESOURCE_DATA *, ID3D11Texture2D **) \
    row(ID3D11Device, CreateTexture3D, HRESULT, D3D11_TEXTURE3D_DESC *, D3D11_SUBRESOURCE_DATA *, ID3D11Texture3D **) \
    row(ID3D11Device, CreateShaderResourceView, HRESULT, ID3D11Resource *, D3D11_SHADER_RESOURCE_VIEW_DESC *, ID3D11ShaderResourceView **) \
    row(ID3D11Device, CreateUnorderedAccessView, HRESULT, ID3D11Resource *, D3D11_UNORDERED_ACCESS_VIEW_DESC *, ID3D11UnorderedAccessView **) \
    row(ID3D11Device, CreateRenderTargetView, HRESULT, ID3D11Resource *, D3D11_RENDER_TARGET_VIEW_DESC *, ID3D11RenderTargetView **) \
    row(ID3D11Device, CreateDepthStencilView, HRESULT, ID3D11Resource *, D3D11_DEPTH_STENCIL_VIEW_DESC *, ID3D11DepthStencilView **) \
    row(ID3D11Device, CreateInputLayout, HRESULT, D3D11_INPUT_ELEMENT_DESC *, uint32_t, void *, uintptr_t, ID3D11InputLayout **) \
    row(ID3D11Device, CreateVertexShader, HRESULT, void *, uintptr_t, ID3D11ClassLinkage *, ID3D11VertexShader **) \
    row(ID3D11Device, CreateGeometryShader, HRESULT, void *, uintptr_t, ID3D11ClassLinkage *, ID3D11GeometryShader **) \
    row(ID3D11Device, CreateGeometryShaderWithStreamOutput, HRESULT, void *, uintptr_t, D3D11_SO_DECLARATION_ENTRY *, uint32_t, uint32_t *, uint32_t, uint32_t, ID3D11ClassLinkage *, ID3D11GeometryShader **) \
    row(ID3D11Device, CreatePixelShader, HRESULT, void *, uintptr_t, ID3D11ClassLinkage *, ID3D11PixelShader **) \
    row(ID3D11Device, CreateHullShader, HRESULT, void *, uintptr_t, ID3D11ClassLinkage *, ID3D11HullShader **) \
    row(ID3D11Device, CreateDomainShader, HRESULT, void *, uintptr_t, ID3D11ClassLinkage *, ID3D11DomainShader **) \
    row(ID3D11Device, CreateComputeShader, HRESULT, void *, uintptr_t, ID3D11ClassLinkage *, ID3D11ComputeShader **) \
    row(ID3D11Device, CreateClassLinkage, HRESULT, ID3D11ClassLinkage **) \
    row(ID3D11Device, CreateBlendState, HRESULT, D3D11_BLEND_DESC *, ID3D11BlendState **) \
    row(ID3D11Device, CreateDepthStencilState, HRESULT, D3D11_DEPTH_STENCIL_DESC *, ID3D11DepthStencilState **) \
    row(ID3D11Device, CreateRasterizerState, HRESULT, D3D11_RASTERIZER_DESC *, ID3D11RasterizerState **) \
    row(ID3D11Device, CreateSamplerState, HRESULT, D3D11_SAMPLER_DESC *, ID3D11SamplerState **) \
    row(ID3D11Device, CreateQuery, HRESULT, D3D11_QUERY_DESC *, ID3D11Query **) \
    row(ID3D11Device, CreatePredicate, HRESULT, D3D11_QUERY_DESC *, ID3D11Predicate **) \
    row(ID3D11Device, CreateCounter, HRESULT, D3D11_COUNTER_DESC *, ID3D11Counter **) \
    row(ID3D11Device, CreateDeferredContext, HRESULT, uint32_t, ID3D11DeviceContext **) \
    row(ID3D11Device, OpenSharedResource, HRESULT, HANDLE, GUID *, void **) row(ID3D11Device, CheckFormatSupport, HRESULT, DXGI_FORMAT, uint32_t *) \
    row(ID3D11Device, CheckMultisampleQualityLevels, HRESULT, DXGI_FORMAT, uint32_t, uint32_t *) \
    row(ID3D11Device, CheckCounterInfo, void, D3D11_COUNTER_INFO *) \
    row(ID3D11Device, CheckCounter, HRESULT, D3D11_COUNTER_DESC *, D3D11_COUNTER_TYPE *, uint32_t *, PSTR, uint32_t *, PSTR, uint32_t *, PSTR, uint32_t *) \
    row(ID3D11Device, CheckFeatureSupport, HRESULT, D3D11_FEATURE, void *, uint32_t) \
    row(ID3D11Device, GetPrivateData, HRESULT, GUID *, uint32_t *, void *) row(ID3D11Device, SetPrivateData, HRESULT, GUID *, uint32_t, void *) \
    row(ID3D11Device, SetPrivateDataInterface, HRESULT, GUID *, IUnknown *) row(ID3D11Device, GetFeatureLevel, D3D_FEATURE_LEVEL) \
    row(ID3D11Device, GetCreationFlags, uint32_t) row(ID3D11Device, GetDeviceRemovedReason, HRESULT) \
    row(ID3D11Device, GetImmediateContext, void, ID3D11DeviceContext **) row(ID3D11Device, SetExceptionMode, HRESULT, uint32_t) \
    row(ID3D11Device, GetExceptionMode, uint32_t) row(ID3D11Device1, GetImmediateContext1, void, ID3D11DeviceContext1 **) \
    row(ID3D11Device1, CreateDeferredContext1, HRESULT, uint32_t, ID3D11DeviceContext1 **) \
    row(ID3D11Device1, CreateBlendState1, HRESULT, D3D11_BLEND_DESC1 *, ID3D11BlendState1 **) \
    row(ID3D11Device1, CreateRasterizerState1, HRESULT, D3D11_RASTERIZER_DESC1 *, ID3D11RasterizerState1 **) \
    row(ID3D11Device1, CreateDeviceContextState, HRESULT, uint32_t, D3D_FEATURE_LEVEL *, uint32_t, uint32_t, GUID *, D3D_FEATURE_LEVEL *, ID3DDeviceContextState **) \
    row(ID3D11Device1, OpenSharedResource1, HRESULT, HANDLE, GUID *, void **) \
    row(ID3D11Device1, OpenSharedResourceByName, HRESULT, PWSTR, uint32_t, GUID *, void **) \
    row(ID3D11Device2, GetImmediateContext2, void, ID3D11DeviceContext2 **) \
    row(ID3D11Device2, CreateDeferredContext2, HRESULT, uint32_t, ID3D11DeviceContext2 **) \
    row(ID3D11Device2, GetResourceTiling, void, ID3D11Resource *, uint32_t *, D3D11_PACKED_MIP_DESC *, D3D11_TILE_SHAPE *, uint32_t *, uint32_t, D3D11_SUBRESOURCE_TILING *) \
    row(ID3D11Device2, CheckMultisampleQualityLevels1, HRESULT, DXGI_FORMAT, uint32_t, uint32_t, uint32_t *) \
    row(ID3D11Device3, CreateTexture2D1, HRESULT, D3D11_TEXTURE2D_DESC1 *, D3D11_SUBRESOURCE_DATA *, ID3D11Texture2D1 **) \
    row(ID3D11Device3, CreateTexture3D1, HRESULT, D3D11_TEXTURE3D_DESC1 *, D3D11_SUBRESOURCE_DATA *, ID3D11Texture3D1 **) \
    row(ID3D11Device3, CreateRasterizerState2, HRESULT, D3D11_RASTERIZER_DESC2 *, ID3D11RasterizerState2 **) \
    row(ID3D11Device3, CreateShaderResourceView1, HRESULT, ID3D11Resource *, D3D11_SHADER_RESOURCE_VIEW_DESC1 *, ID3D11ShaderResourceView1 **) \
    row(ID3D11Device3, CreateUnorderedAccessView1, HRESULT, ID3D11Resource *, D3D11_UNORDERED_ACCESS_VIEW_DESC1 *, ID3D11UnorderedAccessView1 **) \
    row(ID3D11Device3, CreateRenderTargetView1, HRESULT, ID3D11Resource *, D3D11_RENDER_TARGET_VIEW_DESC1 *, ID3D11RenderTargetView1 **) \
    row(ID3D11Device3, CreateQuery1, HRESULT, D3D11_QUERY_DESC1 *, ID3D11Query1 **) \
    row(ID3D11Device3, GetImmediateContext3, void, ID3D11DeviceContext3 **) \
    row(ID3D11Device3, CreateDeferredContext3, HRESULT, uint32_t, ID3D11DeviceContext3 **) \
    row(ID3D11Device3, WriteToSubresource, void, ID3D11Resource *, uint32_t, D3D11_BOX *, void *, uint32_t, uint32_t) \
    row(ID3D11Device3, ReadFromSubresource, void, void *, uint32_t, uint32_t, ID3D11Resource *, uint32_t, D3D11_BOX *) \
    row(ID3D11Device4, RegisterDeviceRemovedEvent, HRESULT, HANDLE, uint32_t *) row(ID3D11Device4, UnregisterDeviceRemoved, void, uint32_t) \
    row(ID3D11Device5, OpenSharedFence, HRESULT, HANDLE, GUID *, void **) \
    row(ID3D11Device5, CreateFence, HRESULT, uint64_t, D3D11_FENCE_FLAG, GUID *, void **) row(ID3D11DeviceChild, GetDevice, void, ID3D11Device **) \
    row(ID3D11DeviceChild, GetPrivateData, HRESULT, GUID *, uint32_t *, void *) \
    row(ID3D11DeviceChild, SetPrivateData, HRESULT, GUID *, uint32_t, void *) \
    row(ID3D11DeviceChild, SetPrivateDataInterface, HRESULT, GUID *, IUnknown *) \
    row(ID3D11DeviceContext, VSSetConstantBuffers, void, uint32_t, uint32_t, ID3D11Buffer **) \
    row(ID3D11DeviceContext, PSSetShaderResources, void, uint32_t, uint32_t, ID3D11ShaderResourceView **) \
    row(ID3D11DeviceContext, PSSetShader, void, ID3D11PixelShader *, ID3D11ClassInstance **, uint32_t) \
    row(ID3D11DeviceContext, PSSetSamplers, void, uint32_t, uint32_t, ID3D11SamplerState **) \
    row(ID3D11DeviceContext, VSSetShader, void, ID3D11VertexShader *, ID3D11ClassInstance **, uint32_t) \
    row(ID3D11DeviceContext, DrawIndexed, void, uint32_t, uint32_t, int32_t) row(ID3D11DeviceContext, Draw, void, uint32_t, uint32_t) \
    row(ID3D11DeviceContext, Map, HRESULT, ID3D11Resource *, uint32_t, D3D11_MAP, uint32_t, D3D11_MAPPED_SUBRESOURCE *) \
    row(ID3D11DeviceContext, Unmap, void, ID3D11Resource *, uint32_t) \
    row(ID3D11DeviceContext, PSSetConstantBuffers, void, uint32_t, uint32_t, ID3D11Buffer **) \
    row(ID3D11DeviceContext, IASetInputLayout, void, ID3D11InputLayout *) \
    row(ID3D11DeviceContext, IASetVertexBuffers, void, uint32_t, uint32_t, ID3D11Buffer **, uint32_t *, uint32_t *) \
    row(ID3D11DeviceContext, IASetIndexBuffer, void, ID3D11Buffer *, DXGI_FORMAT, uint32_t) \
    row(ID3D11DeviceContext, DrawIndexedInstanced, void, uint32_t, uint32_t, uint32_t, int32_t, uint32_t) \
    row(ID3D11DeviceContext, DrawInstanced, void, uint32_t, uint32_t, uint32_t, uint32_t) \
    row(ID3D11DeviceContext, GSSetConstantBuffers, void, uint32_t, uint32_t, ID3D11Buffer **) \
    row(ID3D11DeviceContext, GSSetShader, void, ID3D11GeometryShader *, ID3D11ClassInstance **, uint32_t) \
    row(ID3D11DeviceContext, IASetPrimitiveTopology, void, D3D_PRIMITIVE_TOPOLOGY) \
    row(ID3D11DeviceContext, VSSetShaderResources, void, uint32_t, uint32_t, ID3D11ShaderResourceView **) \
    row(ID3D11DeviceContext, VSSetSamplers, void, uint32_t, uint32_t, ID3D11SamplerState **) \
    row(ID3D11DeviceContext, Begin, void, ID3D11Asynchronous *) row(ID3D11DeviceContext, End, void, ID3D11Asynchronous *) \
    row(ID3D11DeviceContext, GetData, HRESULT, ID3D11Asynchronous *, void *, uint32_t, uint32_t) \
    row(ID3D11DeviceContext, SetPredication, void, ID3D11Predicate *, BOOL) \
    row(ID3D11DeviceContext, GSSetShaderResources, void, uint32_t, uint32_t, ID3D11ShaderResourceView **) \
    row(ID3D11DeviceContext, GSSetSamplers, void, uint32_t, uint32_t, ID3D11SamplerState **) \
    row(ID3D11DeviceContext, OMSetRenderTargets, void, uint32_t, ID3D11RenderTargetView **, ID3D11DepthStencilView *) \
    row(ID3D11DeviceContext, OMSetRenderTargetsAndUnorderedAccessViews, void, uint32_t, ID3D11RenderTargetView **, ID3D11DepthStencilView *, uint32_t, uint32_t, ID3D11UnorderedAccessView **, uint32_t *) \
    row(ID3D11DeviceContext, OMSetBlendState, void, ID3D11BlendState *, float *, uint32_t) \
    row(ID3D11DeviceContext, OMSetDepthStencilState, void, ID3D11DepthStencilState *, uint32_t) \
    row(ID3D11DeviceContext, SOSetTargets, void, uint32_t, ID3D11Buffer **, uint32_t *) row(ID3D11DeviceContext, DrawAuto, void) \
    row(ID3D11DeviceContext, DrawIndexedInstancedIndirect, void, ID3D11Buffer *, uint32_t) \
    row(ID3D11DeviceContext, DrawInstancedIndirect, void, ID3D11Buffer *, uint32_t) \
    row(ID3D11DeviceContext, Dispatch, void, uint32_t, uint32_t, uint32_t) row(ID3D11DeviceContext, DispatchIndirect, void, ID3D11Buffer *, uint32_t) \
    row(ID3D11DeviceContext, RSSetState, void, ID3D11RasterizerState *) row(ID3D11DeviceContext, RSSetViewports, void, uint32_t, D3D11_VIEWPORT *) \
    row(ID3D11DeviceContext, RSSetScissorRects, void, uint32_t, RECT *) \
    row(ID3D11DeviceContext, CopySubresourceRegion, void, ID3D11Resource *, uint32_t, uint32_t, uint32_t, uint32_t, ID3D11Resource *, uint32_t, D3D11_BOX *) \
    row(ID3D11DeviceContext, CopyResource, void, ID3D11Resource *, ID3D11Resource *) \
    row(ID3D11DeviceContext, UpdateSubresource, void, ID3D11Resource *, uint32_t, D3D11_BOX *, void *, uint32_t, uint32_t) \
    row(ID3D11DeviceContext, CopyStructureCount, void, ID3D11Buffer *, uint32_t, ID3D11UnorderedAccessView *) \
    row(ID3D11DeviceContext, ClearRenderTargetView, void, ID3D11RenderTargetView *, float *) \
    row(ID3D11DeviceContext, ClearUnorderedAccessViewUint, void, ID3D11UnorderedAccessView *, uint32_t *) \
    row(ID3D11DeviceContext, ClearUnorderedAccessViewFloat, void, ID3D11UnorderedAccessView *, float *) \
    row(ID3D11DeviceContext, ClearDepthStencilView, void, ID3D11DepthStencilView *, uint32_t, float, uint8_t) \
    row(ID3D11DeviceContext, GenerateMips, void, ID3D11ShaderResourceView *) \
    row(ID3D11DeviceContext, SetResourceMinLOD, void, ID3D11Resource *, float) row(ID3D11DeviceContext, GetResourceMinLOD, float, ID3D11Resource *) \
    row(ID3D11DeviceContext, ResolveSubresource, void, ID3D11Resource *, uint32_t, ID3D11Resource *, uint32_t, DXGI_FORMAT) \
    row(ID3D11DeviceContext, ExecuteCommandList, void, ID3D11CommandList *, BOOL) \
    row(ID3D11DeviceContext, HSSetShaderResources, void, uint32_t, uint32_t, ID3D11ShaderResourceView **) \
    row(ID3D11DeviceContext, HSSetShader, void, ID3D11HullShader *, ID3D11ClassInstance **, uint32_t) \
    row(ID3D11DeviceContext, HSSetSamplers, void, uint32_t, uint32_t, ID3D11SamplerState **) \
    row(ID3D11DeviceContext, HSSetConstantBuffers, void, uint32_t, uint32_t, ID3D11Buffer **) \
    row(ID3D11DeviceContext, DSSetShaderResources, void, uint32_t, uint32_t, ID3D11ShaderResourceView **) \
    row(ID3D11DeviceContext, DSSetShader, void, ID3D11DomainShader *, ID3D11ClassInstance **, uint32_t) \
    row(ID3D11DeviceContext, DSSetSamplers, void, uint32_t, uint32_t, ID3D11SamplerState **) \
    row(ID3D11DeviceContext, DSSetConstantBuffers, void, uint32_t, uint32_t, ID3D11Buffer **) \
    row(ID3D11DeviceContext, CSSetShaderResources, void, uint32_t, uint32_t, ID3D11ShaderResourceView **) \
    row(ID3D11DeviceContext, CSSetUnorderedAccessViews, void, uint32_t, uint32_t, ID3D11UnorderedAccessView **, uint32_t *) \
    row(ID3D11DeviceContext, CSSetShader, void, ID3D11ComputeShader *, ID3D11ClassInstance **, uint32_t) \
    row(ID3D11DeviceContext, CSSetSamplers, void, uint32_t, uint32_t, ID3D11SamplerState **) \
    row(ID3D11DeviceContext, CSSetConstantBuffers, void, uint32_t, uint32_t, ID3D11Buffer **) \
    row(ID3D11DeviceContext, VSGetConstantBuffers, void, uint32_t, uint32_t, ID3D11Buffer **) \
    row(ID3D11DeviceContext, PSGetShaderResources, void, uint32_t, uint32_t, ID3D11ShaderResourceView **) \
    row(ID3D11DeviceContext, PSGetShader, void, ID3D11PixelShader **, ID3D11ClassInstance **, uint32_t *) \
    row(ID3D11DeviceContext, PSGetSamplers, void, uint32_t, uint32_t, ID3D11SamplerState **) \
    row(ID3D11DeviceContext, VSGetShader, void, ID3D11VertexShader **, ID3D11ClassInstance **, uint32_t *) \
    row(ID3D11DeviceContext, PSGetConstantBuffers, void, uint32_t, uint32_t, ID3D11Buffer **) \
    row(ID3D11DeviceContext, IAGetInputLayout, void, ID3D11InputLayout **) \
    row(ID3D11DeviceContext, IAGetVertexBuffers, void, uint32_t, uint32_t, ID3D11Buffer **, uint32_t *, uint32_t *) \
    row(ID3D11DeviceContext, IAGetIndexBuffer, void, ID3D11Buffer **, DXGI_FORMAT *, uint32_t *) \
    row(ID3D11DeviceContext, GSGetConstantBuffers, void, uint32_t, uint32_t, ID3D11Buffer **) \
    row(ID3D11DeviceContext, GSGetShader, void, ID3D11GeometryShader **, ID3D11ClassInstance **, uint32_t *) \
    row(ID3D11DeviceContext, IAGetPrimitiveTopology, void, D3D_PRIMITIVE_TOPOLOGY *) \
    row(ID3D11DeviceContext, VSGetShaderResources, void, uint32_t, uint32_t, ID3D11ShaderResourceView **) \
    row(ID3D11DeviceContext, VSGetSamplers, void, uint32_t, uint32_t, ID3D11SamplerState **) \
    row(ID3D11DeviceContext, GetPredication, void, ID3D11Predicate **, BOOL *) \
    row(ID3D11DeviceContext, GSGetShaderResources, void, uint32_t, uint32_t, ID3D11ShaderResourceView **) \
    row(ID3D11DeviceContext, GSGetSamplers, void, uint32_t, uint32_t, ID3D11SamplerState **) \
    row(ID3D11DeviceContext, OMGetRenderTargets, void, uint32_t, ID3D11RenderTargetView **, ID3D11DepthStencilView **) \
    row(ID3D11DeviceContext, OMGetRenderTargetsAndUnorderedAccessViews, void, uint32_t, ID3D11RenderTargetView **, ID3D11DepthStencilView **, uint32_t, uint32_t, ID3D11UnorderedAccessView **) \
    row(ID3D11DeviceContext, OMGetBlendState, void, ID3D11BlendState **, float *, uint32_t *) \
    row(ID3D11DeviceContext, OMGetDepthStencilState, void, ID3D11DepthStencilState **, uint32_t *) \
    row(ID3D11DeviceContext, SOGetTargets, void, uint32_t, ID3D11Buffer **) row(ID3D11DeviceContext, RSGetState, void, ID3D11RasterizerState **) \
    row(ID3D11DeviceContext, RSGetViewports, void, uint32_t *, D3D11_VIEWPORT *) row(ID3D11DeviceContext, RSGetScissorRects, void, uint32_t *, RECT *) \
    row(ID3D11DeviceContext, HSGetShaderResources, void, uint32_t, uint32_t, ID3D11ShaderResourceView **) \
    row(ID3D11DeviceContext, HSGetShader, void, ID3D11HullShader **, ID3D11ClassInstance **, uint32_t *) \
    row(ID3D11DeviceContext, HSGetSamplers, void, uint32_t, uint32_t, ID3D11SamplerState **) \
    row(ID3D11DeviceContext, HSGetConstantBuffers, void, uint32_t, uint32_t, ID3D11Buffer **) \
    row(ID3D11DeviceContext, DSGetShaderResources, void, uint32_t, uint32_t, ID3D11ShaderResourceView **) \
    row(ID3D11DeviceContext, DSGetShader, void, ID3D11DomainShader **, ID3D11ClassInstance **, uint32_t *) \
    row(ID3D11DeviceContext, DSGetSamplers, void, uint32_t, uint32_t, ID3D11SamplerState **) \
    row(ID3D11DeviceContext, DSGetConstantBuffers, void, uint32_t, uint32_t, ID3D11Buffer **) \
    row(ID3D11DeviceContext, CSGetShaderResources, void, uint32_t, uint32_t, ID3D11ShaderResourceView **) \
    row(ID3D11DeviceContext, CSGetUnorderedAccessViews, void, uint32_t, uint32_t, ID3D11UnorderedAccessView **) \
    row(ID3D11DeviceContext, CSGetShader, void, ID3D11ComputeShader **, ID3D11ClassInstance **, uint32_t *) \
    row(ID3D11DeviceContext, CSGetSamplers, void, uint32_t, uint32_t, ID3D11SamplerState **) \
    row(ID3D11DeviceContext, CSGetConstantBuffers, void, uint32_t, uint32_t, ID3D11Buffer **) row(ID3D11DeviceContext, ClearState, void) \
    row(ID3D11DeviceContext, Flush, void) row(ID3D11DeviceContext, GetType, D3D11_DEVICE_CONTEXT_TYPE) \
    row(ID3D11DeviceContext, GetContextFlags, uint32_t) row(ID3D11DeviceContext, FinishCommandList, HRESULT, BOOL, ID3D11CommandList **) \
    row(ID3D11DeviceContext1, CopySubresourceRegion1, void, ID3D11Resource *, uint32_t, uint32_t, uint32_t, uint32_t, ID3D11Resource *, uint32_t, D3D11_BOX *, uint32_t) \
    row(ID3D11DeviceContext1, UpdateSubresource1, void, ID3D11Resource *, uint32_t, D3D11_BOX *, void *, uint32_t, uint32_t, uint32_t) \
    row(ID3D11DeviceContext1, DiscardResource, void, ID3D11Resource *) row(ID3D11DeviceContext1, DiscardView, void, ID3D11View *) \
    row(ID3D11DeviceContext1, VSSetConstantBuffers1, void, uint32_t, uint32_t, ID3D11Buffer **, uint32_t *, uint32_t *) \
    row(ID3D11DeviceContext1, HSSetConstantBuffers1, void, uint32_t, uint32_t, ID3D11Buffer **, uint32_t *, uint32_t *) \
    row(ID3D11DeviceContext1, DSSetConstantBuffers1, void, uint32_t, uint32_t, ID3D11Buffer **, uint32_t *, uint32_t *) \
    row(ID3D11DeviceContext1, GSSetConstantBuffers1, void, uint32_t, uint32_t, ID3D11Buffer **, uint32_t *, uint32_t *) \
    row(ID3D11DeviceContext1, PSSetConstantBuffers1, void, uint32_t, uint32_t, ID3D11Buffer **, uint32_t *, uint32_t *) \
    row(ID3D11DeviceContext1, CSSetConstantBuffers1, void, uint32_t, uint32_t, ID3D11Buffer **, uint32_t *, uint32_t *) \
    row(ID3D11DeviceContext1, VSGetConstantBuffers1, void, uint32_t, uint32_t, ID3D11Buffer **, uint32_t *, uint32_t *) \
    row(ID3D11DeviceContext1, HSGetConstantBuffers1, void, uint32_t, uint32_t, ID3D11Buffer **, uint32_t *, uint32_t *) \
    row(ID3D11DeviceContext1, DSGetConstantBuffers1, void, uint32_t, uint32_t, ID3D11Buffer **, uint32_t *, uint32_t *) \
    row(ID3D11DeviceContext1, GSGetConstantBuffers1, void, uint32_t, uint32_t, ID3D11Buffer **, uint32_t *, uint32_t *) \
    row(ID3D11DeviceContext1, PSGetConstantBuffers1, void, uint32_t, uint32_t, ID3D11Buffer **, uint32_t *, uint32_t *) \
    row(ID3D11DeviceContext1, CSGetConstantBuffers1, void, uint32_t, uint32_t, ID3D11Buffer **, uint32_t *, uint32_t *) \
    row(ID3D11DeviceContext1, SwapDeviceContextState, void, ID3DDeviceContextState *, ID3DDeviceContextState **) \
    row(ID3D11DeviceContext1, ClearView, void, ID3D11View *, float *, RECT *, uint32_t) \
    row(ID3D11DeviceContext1, DiscardView1, void, ID3D11View *, RECT *, uint32_t) \
    row(ID3D11DeviceContext2, UpdateTileMappings, HRESULT, ID3D11Resource *, uint32_t, D3D11_TILED_RESOURCE_COORDINATE *, D3D11_TILE_REGION_SIZE *, ID3D11Buffer *, uint32_t, uint32_t *, uint32_t *, uint32_t *, uint32_t) \
    row(ID3D11DeviceContext2, CopyTileMappings, HRESULT, ID3D11Resource *, D3D11_TILED_RESOURCE_COORDINATE *, ID3D11Resource *, D3D11_TILED_RESOURCE_COORDINATE *, D3D11_TILE_REGION_SIZE *, uint32_t) \
    row(ID3D11DeviceContext2, CopyTiles, void, ID3D11Resource *, D3D11_TILED_RESOURCE_COORDINATE *, D3D11_TILE_REGION_SIZE *, ID3D11Buffer *, uint64_t, uint32_t) \
    row(ID3D11DeviceContext2, UpdateTiles, void, ID3D11Resource *, D3D11_TILED_RESOURCE_COORDINATE *, D3D11_TILE_REGION_SIZE *, void *, uint32_t) \
    row(ID3D11DeviceContext2, ResizeTilePool, HRESULT, ID3D11Buffer *, uint64_t) \
    row(ID3D11DeviceContext2, TiledResourceBarrier, void, ID3D11DeviceChild *, ID3D11DeviceChild *) \
    row(ID3D11DeviceContext2, IsAnnotationEnabled, BOOL) row(ID3D11DeviceContext2, SetMarkerInt, void, PWSTR, int32_t) \
    row(ID3D11DeviceContext2, BeginEventInt, void, PWSTR, int32_t) row(ID3D11DeviceContext2, EndEvent, void) \
    row(ID3D11DeviceContext3, Flush1, void, D3D11_CONTEXT_TYPE, HANDLE) row(ID3D11DeviceContext3, SetHardwareProtectionState, void, BOOL) \
    row(ID3D11DeviceContext3, GetHardwareProtectionState, void, BOOL *) row(ID3D11DeviceContext4, Signal, HRESULT, ID3D11Fence *, uint64_t) \
    row(ID3D11DeviceContext4, Wait, HRESULT, ID3D11Fence *, uint64_t) \
    row(ID3D11Fence, CreateSharedHandle, HRESULT, SECURITY_ATTRIBUTES *, uint32_t, PWSTR, HANDLE *) row(ID3D11Fence, GetCompletedValue, uint64_t) \
    row(ID3D11Fence, SetEventOnCompletion, HRESULT, uint64_t, HANDLE) row(ID3D11InfoQueue, SetMessageCountLimit, HRESULT, uint64_t) \
    row(ID3D11InfoQueue, ClearStoredMessages, void) row(ID3D11InfoQueue, GetMessage, HRESULT, uint64_t, D3D11_MESSAGE *, uintptr_t *) \
    row(ID3D11InfoQueue, GetNumMessagesAllowedByStorageFilter, uint64_t) row(ID3D11InfoQueue, GetNumMessagesDeniedByStorageFilter, uint64_t) \
    row(ID3D11InfoQueue, GetNumStoredMessages, uint64_t) row(ID3D11InfoQueue, GetNumStoredMessagesAllowedByRetrievalFilter, uint64_t) \
    row(ID3D11InfoQueue, GetNumMessagesDiscardedByMessageCountLimit, uint64_t) row(ID3D11InfoQueue, GetMessageCountLimit, uint64_t) \
    row(ID3D11InfoQueue, AddStorageFilterEntries, HRESULT, D3D11_INFO_QUEUE_FILTER *) \
    row(ID3D11InfoQueue, GetStorageFilter, HRESULT, D3D11_INFO_QUEUE_FILTER *, uintptr_t *) row(ID3D11InfoQueue, ClearStorageFilter, void) \
    row(ID3D11InfoQueue, PushEmptyStorageFilter, HRESULT) row(ID3D11InfoQueue, PushCopyOfStorageFilter, HRESULT) \
    row(ID3D11InfoQueue, PushStorageFilter, HRESULT, D3D11_INFO_QUEUE_FILTER *) row(ID3D11InfoQueue, PopStorageFilter, void) \
    row(ID3D11InfoQueue, GetStorageFilterStackSize, uint32_t) row(ID3D11InfoQueue, AddRetrievalFilterEntries, HRESULT, D3D11_INFO_QUEUE_FILTER *) \
    row(ID3D11InfoQueue, GetRetrievalFilter, HRESULT, D3D11_INFO_QUEUE_FILTER *, uintptr_t *) row(ID3D11InfoQueue, ClearRetrievalFilter, void) \
    row(ID3D11InfoQueue, PushEmptyRetrievalFilter, HRESULT) row(ID3D11InfoQueue, PushCopyOfRetrievalFilter, HRESULT) \
    row(ID3D11InfoQueue, PushRetrievalFilter, HRESULT, D3D11_INFO_QUEUE_FILTER *) row(ID3D11InfoQueue, PopRetrievalFilter, void) \
    row(ID3D11InfoQueue, GetRetrievalFilterStackSize, uint32_t) \
    row(ID3D11InfoQueue, AddMessage, HRESULT, D3D11_MESSAGE_CATEGORY, D3D11_MESSAGE_SEVERITY, D3D11_MESSAGE_ID, PSTR) \
    row(ID3D11InfoQueue, AddApplicationMessage, HRESULT, D3D11_MESSAGE_SEVERITY, PSTR) \
    row(ID3D11InfoQueue, SetBreakOnCategory, HRESULT, D3D11_MESSAGE_CATEGORY, BOOL) \
    row(ID3D11InfoQueue, SetBreakOnSeverity, HRESULT, D3D11_MESSAGE_SEVERITY, BOOL) \
    row(ID3D11InfoQueue, SetBreakOnID, HRESULT, D3D11_MESSAGE_ID, BOOL) row(ID3D11InfoQueue, GetBreakOnCategory, BOOL, D3D11_MESSAGE_CATEGORY) \
    row(ID3D11InfoQueue, GetBreakOnSeverity, BOOL, D3D11_MESSAGE_SEVERITY) row(ID3D11InfoQueue, GetBreakOnID, BOOL, D3D11_MESSAGE_ID) \
    row(ID3D11InfoQueue, SetMuteDebugOutput, void, BOOL) row(ID3D11InfoQueue, GetMuteDebugOutput, BOOL) row(ID3D11Multithread, Enter, void) \
    row(ID3D11Multithread, Leave, void) row(ID3D11Multithread, SetMultithreadProtected, BOOL, BOOL) \
    row(ID3D11Multithread, GetMultithreadProtected, BOOL) row(ID3D11Query, GetDesc, void, D3D11_QUERY_DESC *) \
    row(ID3D11Query1, GetDesc1, void, D3D11_QUERY_DESC1 *) row(ID3D11RasterizerState, GetDesc, void, D3D11_RASTERIZER_DESC *) \
    row(ID3D11RasterizerState1, GetDesc1, void, D3D11_RASTERIZER_DESC1 *) row(ID3D11RasterizerState2, GetDesc2, void, D3D11_RASTERIZER_DESC2 *) \
    row(ID3D11RefDefaultTrackingOptions, SetTrackingOptions, HRESULT, uint32_t, uint32_t) \
    row(ID3D11RefTrackingOptions, SetTrackingOptions, HRESULT, uint32_t) row(ID3D11RenderTargetView, GetDesc, void, D3D11_RENDER_TARGET_VIEW_DESC *) \
    row(ID3D11RenderTargetView1, GetDesc1, void, D3D11_RENDER_TARGET_VIEW_DESC1 *) row(ID3D11Resource, GetType, void, D3D11_RESOURCE_DIMENSION *) \
    row(ID3D11Resource, SetEvictionPriority, void, uint32_t) row(ID3D11Resource, GetEvictionPriority, uint32_t) \
    row(ID3D11SamplerState, GetDesc, void, D3D11_SAMPLER_DESC *) row(ID3D11ShaderResourceView, GetDesc, void, D3D11_SHADER_RESOURCE_VIEW_DESC *) \
    row(ID3D11ShaderResourceView1, GetDesc1, void, D3D11_SHADER_RESOURCE_VIEW_DESC1 *) row(ID3D11ShaderTrace, TraceReady, HRESULT, uint64_t *) \
    row(ID3D11ShaderTrace, ResetTrace, void) row(ID3D11ShaderTrace, GetTraceStats, HRESULT, D3D11_TRACE_STATS *) \
    row(ID3D11ShaderTrace, PSSelectStamp, HRESULT, uint32_t) \
    row(ID3D11ShaderTrace, GetInitialRegisterContents, HRESULT, D3D11_TRACE_REGISTER *, D3D11_TRACE_VALUE *) \
    row(ID3D11ShaderTrace, GetStep, HRESULT, uint32_t, D3D11_TRACE_STEP *) \
    row(ID3D11ShaderTrace, GetWrittenRegister, HRESULT, uint32_t, uint32_t, D3D11_TRACE_REGISTER *, D3D11_TRACE_VALUE *) \
    row(ID3D11ShaderTrace, GetReadRegister, HRESULT, uint32_t, uint32_t, D3D11_TRACE_REGISTER *, D3D11_TRACE_VALUE *) \
    row(ID3D11ShaderTraceFactory, CreateShaderTrace, HRESULT, IUnknown *, D3D11_SHADER_TRACE_DESC *, ID3D11ShaderTrace **) \
    row(ID3D11SwitchToRef, SetUseRef, BOOL, BOOL) row(ID3D11SwitchToRef, GetUseRef, BOOL) row(ID3D11Texture1D, GetDesc, void, D3D11_TEXTURE1D_DESC *) \
    row(ID3D11Texture2D, GetDesc, void, D3D11_TEXTURE2D_DESC *) row(ID3D11Texture2D1, GetDesc1, void, D3D11_TEXTURE2D_DESC1 *) \
    row(ID3D11Texture3D, GetDesc, void, D3D11_TEXTURE3D_DESC *) row(ID3D11Texture3D1, GetDesc1, void, D3D11_TEXTURE3D_DESC1 *) \
    row(ID3D11TracingDevice, SetShaderTrackingOptionsByType, HRESULT, uint32_t, uint32_t) \
    row(ID3D11TracingDevice, SetShaderTrackingOptions, HRESULT, IUnknown *, uint32_t) \
    row(ID3D11UnorderedAccessView, GetDesc, void, D3D11_UNORDERED_ACCESS_VIEW_DESC *) \
    row(ID3D11UnorderedAccessView1, GetDesc1, void, D3D11_UNORDERED_ACCESS_VIEW_DESC1 *) \
    row(ID3D11VideoContext, GetDecoderBuffer, HRESULT, ID3D11VideoDecoder *, D3D11_VIDEO_DECODER_BUFFER_TYPE, uint32_t *, void **) \
    row(ID3D11VideoContext, ReleaseDecoderBuffer, HRESULT, ID3D11VideoDecoder *, D3D11_VIDEO_DECODER_BUFFER_TYPE) \
    row(ID3D11VideoContext, DecoderBeginFrame, HRESULT, ID3D11VideoDecoder *, ID3D11VideoDecoderOutputView *, uint32_t, void *) \
    row(ID3D11VideoContext, DecoderEndFrame, HRESULT, ID3D11VideoDecoder *) \
    row(ID3D11VideoContext, SubmitDecoderBuffers, HRESULT, ID3D11VideoDecoder *, uint32_t, D3D11_VIDEO_DECODER_BUFFER_DESC *) \
    row(ID3D11VideoContext, DecoderExtension, int32_t, ID3D11VideoDecoder *, D3D11_VIDEO_DECODER_EXTENSION *) \
    row(ID3D11VideoContext, VideoProcessorSetOutputTargetRect, void, ID3D11VideoProcessor *, BOOL, RECT *) \
    row(ID3D11VideoContext, VideoProcessorSetOutputBackgroundColor, void, ID3D11VideoProcessor *, BOOL, D3D11_VIDEO_COLOR *) \
    row(ID3D11VideoContext, VideoProcessorSetOutputColorSpace, void, ID3D11VideoProcessor *, D3D11_VIDEO_PROCESSOR_COLOR_SPACE *) \
    row(ID3D11VideoContext, VideoProcessorSetOutputAlphaFillMode, void, ID3D11VideoProcessor *, D3D11_VIDEO_PROCESSOR_ALPHA_FILL_MODE, uint32_t) \
    row(ID3D11VideoContext, VideoProcessorSetOutputConstriction, void, ID3D11VideoProcessor *, BOOL, SIZE) \
    row(ID3D11VideoContext, VideoProcessorSetOutputStereoMode, void, ID3D11VideoProcessor *, BOOL) \
    row(ID3D11VideoContext, VideoProcessorSetOutputExtension, int32_t, ID3D11VideoProcessor *, GUID *, uint32_t, void *) \
    row(ID3D11VideoContext, VideoProcessorGetOutputTargetRect, void, ID3D11VideoProcessor *, BOOL *, RECT *) \
    row(ID3D11VideoContext, VideoProcessorGetOutputBackgroundColor, void, ID3D11VideoProcessor *, BOOL *, D3D11_VIDEO_COLOR *) \
    row(ID3D11VideoContext, VideoProcessorGetOutputColorSpace, void, ID3D11VideoProcessor *, D3D11_VIDEO_PROCESSOR_COLOR_SPACE *) \
    row(ID3D11VideoContext, VideoProcessorGetOutputAlphaFillMode, void, ID3D11VideoProcessor *, D3D11_VIDEO_PROCESSOR_ALPHA_FILL_MODE *, uint32_t *) \
    row(ID3D11VideoContext, VideoProcessorGetOutputConstriction, void, ID3D11VideoProcessor *, BOOL *, SIZE *) \
    row(ID3D11VideoContext, VideoProcessorGetOutputStereoMode, void, ID3D11VideoProcessor *, BOOL *) \
    row(ID3D11VideoContext, VideoProcessorGetOutputExtension, int32_t, ID3D11VideoProcessor *, GUID *, uint32_t, void *) \
    row(ID3D11VideoContext, VideoProcessorSetStreamFrameFormat, void, ID3D11VideoProcessor *, uint32_t, D3D11_VIDEO_FRAME_FORMAT) \
    row(ID3D11VideoContext, VideoProcessorSetStreamColorSpace, void, ID3D11VideoProcessor *, uint32_t, D3D11_VIDEO_PROCESSOR_COLOR_SPACE *) \
    row(ID3D11VideoContext, VideoProcessorSetStreamOutputRate, void, ID3D11VideoProcessor *, uint32_t, D3D11_VIDEO_PROCESSOR_OUTPUT_RATE, BOOL, DXGI_RATIONAL *) \
    row(ID3D11VideoContext, VideoProcessorSetStreamSourceRect, void, ID3D11VideoProcessor *, uint32_t, BOOL, RECT *) \
    row(ID3D11VideoContext, VideoProcessorSetStreamDestRect, void, ID3D11VideoProcessor *, uint32_t, BOOL, RECT *) \
    row(ID3D11VideoContext, VideoProcessorSetStreamAlpha, void, ID3D11VideoProcessor *, uint32_t, BOOL, float) \
    row(ID3D11VideoContext, VideoProcessorSetStreamPalette, void, ID3D11VideoProcessor *, uint32_t, uint32_t, uint32_t *) \
    row(ID3D11VideoContext, VideoProcessorSetStreamPixelAspectRatio, void, ID3D11VideoProcessor *, uint32_t, BOOL, DXGI_RATIONAL *, DXGI_RATIONAL *) \
    row(ID3D11VideoContext, VideoProcessorSetStreamLumaKey, void, ID3D11VideoProcessor *, uint32_t, BOOL, float, float) \
    row(ID3D11VideoContext, VideoProcessorSetStreamStereoFormat, void, ID3D11VideoProcessor *, uint32_t, BOOL, D3D11_VIDEO_PROCESSOR_STEREO_FORMAT, BOOL, BOOL, D3D11_VIDEO_PROCESSOR_STEREO_FLIP_MODE, int32_t) \
    row(ID3D11VideoContext, VideoProcessorSetStreamAutoProcessingMode, void, ID3D11VideoProcessor *, uint32_t, BOOL) \
    row(ID3D11VideoContext, VideoProcessorSetStreamFilter, void, ID3D11VideoProcessor *, uint32_t, D3D11_VIDEO_PROCESSOR_FILTER, BOOL, int32_t) \
    row(ID3D11VideoContext, VideoProcessorSetStreamExtension, int32_t, ID3D11VideoProcessor *, uint32_t, GUID *, uint32_t, void *) \
    row(ID3D11VideoContext, VideoProcessorGetStreamFrameFormat, void, ID3D11VideoProcessor *, uint32_t, D3D11_VIDEO_FRAME_FORMAT *) \
    row(ID3D11VideoContext, VideoProcessorGetStreamColorSpace, void, ID3D11VideoProcessor *, uint32_t, D3D11_VIDEO_PROCESSOR_COLOR_SPACE *) \
    row(ID3D11VideoContext, VideoProcessorGetStreamOutputRate, void, ID3D11VideoProcessor *, uint32_t, D3D11_VIDEO_PROCESSOR_OUTPUT_RATE *, BOOL *, DXGI_RATIONAL *) \
    row(ID3D11VideoContext, VideoProcessorGetStreamSourceRect, void, ID3D11VideoProcessor *, uint32_t, BOOL *, RECT *) \
    row(ID3D11VideoContext, VideoProcessorGetStreamDestRect, void, ID3D11VideoProcessor *, uint32_t, BOOL *, RECT *) \
    row(ID3D11VideoContext, VideoProcessorGetStreamAlpha, void, ID3D11VideoProcessor *, uint32_t, BOOL *, float *) \
    row(ID3D11VideoContext, VideoProcessorGetStreamPalette, void, ID3D11VideoProcessor *, uint32_t, uint32_t, uint32_t *) \
    row(ID3D11VideoContext, VideoProcessorGetStreamPixelAspectRatio, void, ID3D11VideoProcessor *, uint32_t, BOOL *, DXGI_RATIONAL *, DXGI_RATIONAL *) \
    row(ID3D11VideoContext, VideoProcessorGetStreamLumaKey, void, ID3D11VideoProcessor *, uint32_t, BOOL *, float *, float *) \
    row(ID3D11VideoContext, VideoProcessorGetStreamStereoFormat, void, ID3D11VideoProcessor *, uint32_t, BOOL *, D3D11_VIDEO_PROCESSOR_STEREO_FORMAT *, BOOL *, BOOL *, D3D11_VIDEO_PROCESSOR_STEREO_FLIP_MODE *, int32_t *) \
    row(ID3D11VideoContext, VideoProcessorGetStreamAutoProcessingMode, void, ID3D11VideoProcessor *, uint32_t, BOOL *) \
    row(ID3D11VideoContext, VideoProcessorGetStreamFilter, void, ID3D11VideoProcessor *, uint32_t, D3D11_VIDEO_PROCESSOR_FILTER, BOOL *, int32_t *) \
    row(ID3D11VideoContext, VideoProcessorGetStreamExtension, int32_t, ID3D11VideoProcessor *, uint32_t, GUID *, uint32_t, void *) \
    row(ID3D11VideoContext, VideoProcessorBlt, HRESULT, ID3D11VideoProcessor *, ID3D11VideoProcessorOutputView *, uint32_t, uint32_t, D3D11_VIDEO_PROCESSOR_STREAM *) \
    row(ID3D11VideoContext, NegotiateCryptoSessionKeyExchange, HRESULT, ID3D11CryptoSession *, uint32_t, void *) \
    row(ID3D11VideoContext, EncryptionBlt, void, ID3D11CryptoSession *, ID3D11Texture2D *, ID3D11Texture2D *, uint32_t, void *) \
    row(ID3D11VideoContext, DecryptionBlt, void, ID3D11CryptoSession *, ID3D11Texture2D *, ID3D11Texture2D *, D3D11_ENCRYPTED_BLOCK_INFO *, uint32_t, void *, uint32_t, void *) \
    row(ID3D11VideoContext, StartSessionKeyRefresh, void, ID3D11CryptoSession *, uint32_t, void *) \
    row(ID3D11VideoContext, FinishSessionKeyRefresh, void, ID3D11CryptoSession *) \
    row(ID3D11VideoContext, GetEncryptionBltKey, HRESULT, ID3D11CryptoSession *, uint32_t, void *) \
    row(ID3D11VideoContext, NegotiateAuthenticatedChannelKeyExchange, HRESULT, ID3D11AuthenticatedChannel *, uint32_t, void *) \
    row(ID3D11VideoContext, QueryAuthenticatedChannel, HRESULT, ID3D11AuthenticatedChannel *, uint32_t, void *, uint32_t, void *) \
    row(ID3D11VideoContext, ConfigureAuthenticatedChannel, HRESULT, ID3D11AuthenticatedChannel *, uint32_t, void *, D3D11_AUTHENTICATED_CONFIGURE_OUTPUT *) \
    row(ID3D11VideoContext, VideoProcessorSetStreamRotation, void, ID3D11VideoProcessor *, uint32_t, BOOL, D3D11_VIDEO_PROCESSOR_ROTATION) \
    row(ID3D11VideoContext, VideoProcessorGetStreamRotation, void, ID3D11VideoProcessor *, uint32_t, BOOL *, D3D11_VIDEO_PROCESSOR_ROTATION *) \
    row(ID3D11VideoContext1, SubmitDecoderBuffers1, HRESULT, ID3D11VideoDecoder *, uint32_t, D3D11_VIDEO_DECODER_BUFFER_DESC1 *) \
    row(ID3D11VideoContext1, GetDataForNewHardwareKey, HRESULT, ID3D11CryptoSession *, uint32_t, void *, uint64_t *) \
    row(ID3D11VideoContext1, CheckCryptoSessionStatus, HRESULT, ID3D11CryptoSession *, D3D11_CRYPTO_SESSION_STATUS *) \
    row(ID3D11VideoContext1, DecoderEnableDownsampling, HRESULT, ID3D11VideoDecoder *, DXGI_COLOR_SPACE_TYPE, D3D11_VIDEO_SAMPLE_DESC *, uint32_t) \
    row(ID3D11VideoContext1, DecoderUpdateDownsampling, HRESULT, ID3D11VideoDecoder *, D3D11_VIDEO_SAMPLE_DESC *) \
    row(ID3D11VideoContext1, VideoProcessorSetOutputColorSpace1, void, ID3D11VideoProcessor *, DXGI_COLOR_SPACE_TYPE) \
    row(ID3D11VideoContext1, VideoProcessorSetOutputShaderUsage, void, ID3D11VideoProcessor *, BOOL) \
    row(ID3D11VideoContext1, VideoProcessorGetOutputColorSpace1, void, ID3D11VideoProcessor *, DXGI_COLOR_SPACE_TYPE *) \
    row(ID3D11VideoContext1, VideoProcessorGetOutputShaderUsage, void, ID3D11VideoProcessor *, BOOL *) \
    row(ID3D11VideoContext1, VideoProcessorSetStreamColorSpace1, void, ID3D11VideoProcessor *, uint32_t, DXGI_COLOR_SPACE_TYPE) \
    row(ID3D11VideoContext1, VideoProcessorSetStreamMirror, void, ID3D11VideoProcessor *, uint32_t, BOOL, BOOL, BOOL) \
    row(ID3D11VideoContext1, VideoProcessorGetStreamColorSpace1, void, ID3D11VideoProcessor *, uint32_t, DXGI_COLOR_SPACE_TYPE *) \
    row(ID3D11VideoContext1, VideoProcessorGetStreamMirror, void, ID3D11VideoProcessor *, uint32_t, BOOL *, BOOL *, BOOL *) \
    row(ID3D11VideoContext1, VideoProcessorGetBehaviorHints, HRESULT, ID3D11VideoProcessor *, uint32_t, uint32_t, DXGI_FORMAT, uint32_t, D3D11_VIDEO_PROCESSOR_STREAM_BEHAVIOR_HINT *, uint32_t *) \
    row(ID3D11VideoContext2, VideoProcessorSetOutputHDRMetaData, void, ID3D11VideoProcessor *, DXGI_HDR_METADATA_TYPE, uint32_t, void *) \
    row(ID3D11VideoContext2, VideoProcessorGetOutputHDRMetaData, void, ID3D11VideoProcessor *, DXGI_HDR_METADATA_TYPE *, uint32_t, void *) \
    row(ID3D11VideoContext2, VideoProcessorSetStreamHDRMetaData, void, ID3D11VideoProcessor *, uint32_t, DXGI_HDR_METADATA_TYPE, uint32_t, void *) \
    row(ID3D11VideoContext2, VideoProcessorGetStreamHDRMetaData, void, ID3D11VideoProcessor *, uint32_t, DXGI_HDR_METADATA_TYPE *, uint32_t, void *) \
    row(ID3D11VideoContext3, DecoderBeginFrame1, HRESULT, ID3D11VideoDecoder *, ID3D11VideoDecoderOutputView *, uint32_t, void *, uint32_t, uint32_t *, ID3D11Buffer **) \
    row(ID3D11VideoContext3, SubmitDecoderBuffers2, HRESULT, ID3D11VideoDecoder *, uint32_t, D3D11_VIDEO_DECODER_BUFFER_DESC2 *) \
    row(ID3D11VideoDecoder, GetCreationParameters, HRESULT, D3D11_VIDEO_DECODER_DESC *, D3D11_VIDEO_DECODER_CONFIG *) \
    row(ID3D11VideoDecoder, GetDriverHandle, HRESULT, HANDLE *) \
    row(ID3D11VideoDecoderOutputView, GetDesc, void, D3D11_VIDEO_DECODER_OUTPUT_VIEW_DESC *) \
    row(ID3D11VideoDevice, CreateVideoDecoder, HRESULT, D3D11_VIDEO_DECODER_DESC *, D3D11_VIDEO_DECODER_CONFIG *, ID3D11VideoDecoder **) \
    row(ID3D11VideoDevice, CreateVideoProcessor, HRESULT, ID3D11VideoProcessorEnumerator *, uint32_t, ID3D11VideoProcessor **) \
    row(ID3D11VideoDevice, CreateAuthenticatedChannel, HRESULT, D3D11_AUTHENTICATED_CHANNEL_TYPE, ID3D11AuthenticatedChannel **) \
    row(ID3D11VideoDevice, CreateCryptoSession, HRESULT, GUID *, GUID *, GUID *, ID3D11CryptoSession **) \
    row(ID3D11VideoDevice, CreateVideoDecoderOutputView, HRESULT, ID3D11Resource *, D3D11_VIDEO_DECODER_OUTPUT_VIEW_DESC *, ID3D11VideoDecoderOutputView **) \
    row(ID3D11VideoDevice, CreateVideoProcessorInputView, HRESULT, ID3D11Resource *, ID3D11VideoProcessorEnumerator *, D3D11_VIDEO_PROCESSOR_INPUT_VIEW_DESC *, ID3D11VideoProcessorInputView **) \
    row(ID3D11VideoDevice, CreateVideoProcessorOutputView, HRESULT, ID3D11Resource *, ID3D11VideoProcessorEnumerator *, D3D11_VIDEO_PROCESSOR_OUTPUT_VIEW_DESC *, ID3D11VideoProcessorOutputView **) \
    row(ID3D11VideoDevice, CreateVideoProcessorEnumerator, HRESULT, D3D11_VIDEO_PROCESSOR_CONTENT_DESC *, ID3D11VideoProcessorEnumerator **) \
    row(ID3D11VideoDevice, GetVideoDecoderProfileCount, uint32_t) row(ID3D11VideoDevice, GetVideoDecoderProfile, HRESULT, uint32_t, GUID *) \
    row(ID3D11VideoDevice, CheckVideoDecoderFormat, HRESULT, GUID *, DXGI_FORMAT, BOOL *) \
    row(ID3D11VideoDevice, GetVideoDecoderConfigCount, HRESULT, D3D11_VIDEO_DECODER_DESC *, uint32_t *) \
    row(ID3D11VideoDevice, GetVideoDecoderConfig, HRESULT, D3D11_VIDEO_DECODER_DESC *, uint32_t, D3D11_VIDEO_DECODER_CONFIG *) \
    row(ID3D11VideoDevice, GetContentProtectionCaps, HRESULT, GUID *, GUID *, D3D11_VIDEO_CONTENT_PROTECTION_CAPS *) \
    row(ID3D11VideoDevice, CheckCryptoKeyExchange, HRESULT, GUID *, GUID *, uint32_t, GUID *) \
    row(ID3D11VideoDevice, SetPrivateData, HRESULT, GUID *, uint32_t, void *) \
    row(ID3D11VideoDevice, SetPrivateDataInterface, HRESULT, GUID *, IUnknown *) \
    row(ID3D11VideoDevice1, GetCryptoSessionPrivateDataSize, HRESULT, GUID *, GUID *, GUID *, uint32_t *, uint32_t *) \
    row(ID3D11VideoDevice1, GetVideoDecoderCaps, HRESULT, GUID *, uint32_t, uint32_t, DXGI_RATIONAL *, uint32_t, GUID *, uint32_t *) \
    row(ID3D11VideoDevice1, CheckVideoDecoderDownsampling, HRESULT, D3D11_VIDEO_DECODER_DESC *, DXGI_COLOR_SPACE_TYPE, D3D11_VIDEO_DECODER_CONFIG *, DXGI_RATIONAL *, D3D11_VIDEO_SAMPLE_DESC *, BOOL *, BOOL *) \
    row(ID3D11VideoDevice1, RecommendVideoDecoderDownsampleParameters, HRESULT, D3D11_VIDEO_DECODER_DESC *, DXGI_COLOR_SPACE_TYPE, D3D11_VIDEO_DECODER_CONFIG *, DXGI_RATIONAL *, D3D11_VIDEO_SAMPLE_DESC *) \
    row(ID3D11VideoDevice2, CheckFeatureSupport, HRESULT, D3D11_FEATURE_VIDEO, void *, uint32_t) \
    row(ID3D11VideoDevice2, NegotiateCryptoSessionKeyExchangeMT, HRESULT, ID3D11CryptoSession *, D3D11_CRYPTO_SESSION_KEY_EXCHANGE_FLAGS, uint32_t, void *) \
    row(ID3D11VideoProcessor, GetContentDesc, void, D3D11_VIDEO_PROCESSOR_CONTENT_DESC *) \
    row(ID3D11VideoProcessor, GetRateConversionCaps, void, D3D11_VIDEO_PROCESSOR_RATE_CONVERSION_CAPS *) \
    row(ID3D11VideoProcessorEnumerator, GetVideoProcessorContentDesc, HRESULT, D3D11_VIDEO_PROCESSOR_CONTENT_DESC *) \
    row(ID3D11VideoProcessorEnumerator, CheckVideoProcessorFormat, HRESULT, DXGI_FORMAT, uint32_t *) \
    row(ID3D11VideoProcessorEnumerator, GetVideoProcessorCaps, HRESULT, D3D11_VIDEO_PROCESSOR_CAPS *) \
    row(ID3D11VideoProcessorEnumerator, GetVideoProcessorRateConversionCaps, HRESULT, uint32_t, D3D11_VIDEO_PROCESSOR_RATE_CONVERSION_CAPS *) \
    row(ID3D11VideoProcessorEnumerator, GetVideoProcessorCustomRate, HRESULT, uint32_t, uint32_t, D3D11_VIDEO_PROCESSOR_CUSTOM_RATE *) \
    row(ID3D11VideoProcessorEnumerator, GetVideoProcessorFilterRange, HRESULT, D3D11_VIDEO_PROCESSOR_FILTER, D3D11_VIDEO_PROCESSOR_FILTER_RANGE *) \
    row(ID3D11VideoProcessorEnumerator1, CheckVideoProcessorFormatConversion, HRESULT, DXGI_FORMAT, DXGI_COLOR_SPACE_TYPE, DXGI_FORMAT, DXGI_COLOR_SPACE_TYPE, BOOL *) \
    row(ID3D11VideoProcessorInputView, GetDesc, void, D3D11_VIDEO_PROCESSOR_INPUT_VIEW_DESC *) \
    row(ID3D11VideoProcessorOutputView, GetDesc, void, D3D11_VIDEO_PROCESSOR_OUTPUT_VIEW_DESC *) row(ID3D11View, GetResource, void, ID3D11Resource **) \
    row(ID3DUserDefinedAnnotation, BeginEvent, int32_t, PWSTR) row(ID3DUserDefinedAnnotation, EndEvent, int32_t) \
    row(ID3DUserDefinedAnnotation, SetMarker, void, PWSTR) row(ID3DUserDefinedAnnotation, GetStatus, BOOL) \

#define EXPORTS_DIRECT3D_11(row) \
    row(D3D11CreateDevice, HRESULT, IDXGIAdapter *, D3D_DRIVER_TYPE, HMODULE, D3D11_CREATE_DEVICE_FLAG, D3D_FEATURE_LEVEL *, uint32_t, uint32_t, ID3D11Device **, D3D_FEATURE_LEVEL *, ID3D11DeviceContext **) \
    row(D3D11CreateDeviceAndSwapChain, HRESULT, IDXGIAdapter *, D3D_DRIVER_TYPE, HMODULE, D3D11_CREATE_DEVICE_FLAG, D3D_FEATURE_LEVEL *, uint32_t, uint32_t, DXGI_SWAP_CHAIN_DESC *, IDXGISwapChain **, ID3D11Device **, D3D_FEATURE_LEVEL *, ID3D11DeviceContext **) \

#define STRUCTURES_DIRECT3D_11(size, field) \
    size(D3D11_RENDER_TARGET_BLEND_DESC) field(D3D11_RENDER_TARGET_BLEND_DESC, BlendEnable) field(D3D11_RENDER_TARGET_BLEND_DESC, SrcBlend) \
    field(D3D11_RENDER_TARGET_BLEND_DESC, DestBlend) field(D3D11_RENDER_TARGET_BLEND_DESC, BlendOp) \
    field(D3D11_RENDER_TARGET_BLEND_DESC, SrcBlendAlpha) field(D3D11_RENDER_TARGET_BLEND_DESC, DestBlendAlpha) \
    field(D3D11_RENDER_TARGET_BLEND_DESC, BlendOpAlpha) field(D3D11_RENDER_TARGET_BLEND_DESC, RenderTargetWriteMask) size(D3D11_BLEND_DESC) \
    field(D3D11_BLEND_DESC, AlphaToCoverageEnable) field(D3D11_BLEND_DESC, IndependentBlendEnable) field(D3D11_BLEND_DESC, RenderTarget) \
    size(D3D11_RENDER_TARGET_BLEND_DESC1) field(D3D11_RENDER_TARGET_BLEND_DESC1, BlendEnable) field(D3D11_RENDER_TARGET_BLEND_DESC1, LogicOpEnable) \
    field(D3D11_RENDER_TARGET_BLEND_DESC1, SrcBlend) field(D3D11_RENDER_TARGET_BLEND_DESC1, DestBlend) field(D3D11_RENDER_TARGET_BLEND_DESC1, BlendOp) \
    field(D3D11_RENDER_TARGET_BLEND_DESC1, SrcBlendAlpha) field(D3D11_RENDER_TARGET_BLEND_DESC1, DestBlendAlpha) \
    field(D3D11_RENDER_TARGET_BLEND_DESC1, BlendOpAlpha) field(D3D11_RENDER_TARGET_BLEND_DESC1, LogicOp) \
    field(D3D11_RENDER_TARGET_BLEND_DESC1, RenderTargetWriteMask) size(D3D11_BLEND_DESC1) field(D3D11_BLEND_DESC1, AlphaToCoverageEnable) \
    field(D3D11_BLEND_DESC1, IndependentBlendEnable) field(D3D11_BLEND_DESC1, RenderTarget) size(D3D11_BUFFER_DESC) \
    field(D3D11_BUFFER_DESC, ByteWidth) field(D3D11_BUFFER_DESC, Usage) field(D3D11_BUFFER_DESC, BindFlags) field(D3D11_BUFFER_DESC, CPUAccessFlags) \
    field(D3D11_BUFFER_DESC, MiscFlags) field(D3D11_BUFFER_DESC, StructureByteStride) size(D3D11_CLASS_INSTANCE_DESC) \
    field(D3D11_CLASS_INSTANCE_DESC, InstanceId) field(D3D11_CLASS_INSTANCE_DESC, InstanceIndex) field(D3D11_CLASS_INSTANCE_DESC, TypeId) \
    field(D3D11_CLASS_INSTANCE_DESC, ConstantBuffer) field(D3D11_CLASS_INSTANCE_DESC, BaseConstantBufferOffset) \
    field(D3D11_CLASS_INSTANCE_DESC, BaseTexture) field(D3D11_CLASS_INSTANCE_DESC, BaseSampler) field(D3D11_CLASS_INSTANCE_DESC, Created) \
    size(D3D11_COUNTER_DESC) field(D3D11_COUNTER_DESC, Counter) field(D3D11_COUNTER_DESC, MiscFlags) size(D3D11_DEPTH_STENCILOP_DESC) \
    field(D3D11_DEPTH_STENCILOP_DESC, StencilFailOp) field(D3D11_DEPTH_STENCILOP_DESC, StencilDepthFailOp) \
    field(D3D11_DEPTH_STENCILOP_DESC, StencilPassOp) field(D3D11_DEPTH_STENCILOP_DESC, StencilFunc) size(D3D11_DEPTH_STENCIL_DESC) \
    field(D3D11_DEPTH_STENCIL_DESC, DepthEnable) field(D3D11_DEPTH_STENCIL_DESC, DepthWriteMask) field(D3D11_DEPTH_STENCIL_DESC, DepthFunc) \
    field(D3D11_DEPTH_STENCIL_DESC, StencilEnable) field(D3D11_DEPTH_STENCIL_DESC, StencilReadMask) field(D3D11_DEPTH_STENCIL_DESC, StencilWriteMask) \
    field(D3D11_DEPTH_STENCIL_DESC, FrontFace) field(D3D11_DEPTH_STENCIL_DESC, BackFace) size(D3D11_TEX1D_DSV) field(D3D11_TEX1D_DSV, MipSlice) \
    size(D3D11_TEX1D_ARRAY_DSV) field(D3D11_TEX1D_ARRAY_DSV, MipSlice) field(D3D11_TEX1D_ARRAY_DSV, FirstArraySlice) \
    field(D3D11_TEX1D_ARRAY_DSV, ArraySize) size(D3D11_TEX2D_DSV) field(D3D11_TEX2D_DSV, MipSlice) size(D3D11_TEX2D_ARRAY_DSV) \
    field(D3D11_TEX2D_ARRAY_DSV, MipSlice) field(D3D11_TEX2D_ARRAY_DSV, FirstArraySlice) field(D3D11_TEX2D_ARRAY_DSV, ArraySize) \
    size(D3D11_TEX2DMS_DSV) field(D3D11_TEX2DMS_DSV, UnusedField_NothingToDefine) size(D3D11_TEX2DMS_ARRAY_DSV) \
    field(D3D11_TEX2DMS_ARRAY_DSV, FirstArraySlice) field(D3D11_TEX2DMS_ARRAY_DSV, ArraySize) size(D3D11_DEPTH_STENCIL_VIEW_DESC) \
    field(D3D11_DEPTH_STENCIL_VIEW_DESC, Format) field(D3D11_DEPTH_STENCIL_VIEW_DESC, ViewDimension) field(D3D11_DEPTH_STENCIL_VIEW_DESC, Flags) \
    field(D3D11_DEPTH_STENCIL_VIEW_DESC, Texture1D) field(D3D11_DEPTH_STENCIL_VIEW_DESC, Texture1DArray) \
    field(D3D11_DEPTH_STENCIL_VIEW_DESC, Texture2D) field(D3D11_DEPTH_STENCIL_VIEW_DESC, Texture2DArray) \
    field(D3D11_DEPTH_STENCIL_VIEW_DESC, Texture2DMS) field(D3D11_DEPTH_STENCIL_VIEW_DESC, Texture2DMSArray) size(D3D11_SUBRESOURCE_DATA) \
    field(D3D11_SUBRESOURCE_DATA, pSysMem) field(D3D11_SUBRESOURCE_DATA, SysMemPitch) field(D3D11_SUBRESOURCE_DATA, SysMemSlicePitch) \
    size(D3D11_TEXTURE1D_DESC) field(D3D11_TEXTURE1D_DESC, Width) field(D3D11_TEXTURE1D_DESC, MipLevels) field(D3D11_TEXTURE1D_DESC, ArraySize) \
    field(D3D11_TEXTURE1D_DESC, Format) field(D3D11_TEXTURE1D_DESC, Usage) field(D3D11_TEXTURE1D_DESC, BindFlags) \
    field(D3D11_TEXTURE1D_DESC, CPUAccessFlags) field(D3D11_TEXTURE1D_DESC, MiscFlags) size(DXGI_SAMPLE_DESC) field(DXGI_SAMPLE_DESC, Count) \
    field(DXGI_SAMPLE_DESC, Quality) size(D3D11_TEXTURE2D_DESC) field(D3D11_TEXTURE2D_DESC, Width) field(D3D11_TEXTURE2D_DESC, Height) \
    field(D3D11_TEXTURE2D_DESC, MipLevels) field(D3D11_TEXTURE2D_DESC, ArraySize) field(D3D11_TEXTURE2D_DESC, Format) \
    field(D3D11_TEXTURE2D_DESC, SampleDesc) field(D3D11_TEXTURE2D_DESC, Usage) field(D3D11_TEXTURE2D_DESC, BindFlags) \
    field(D3D11_TEXTURE2D_DESC, CPUAccessFlags) field(D3D11_TEXTURE2D_DESC, MiscFlags) size(D3D11_TEXTURE3D_DESC) field(D3D11_TEXTURE3D_DESC, Width) \
    field(D3D11_TEXTURE3D_DESC, Height) field(D3D11_TEXTURE3D_DESC, Depth) field(D3D11_TEXTURE3D_DESC, MipLevels) field(D3D11_TEXTURE3D_DESC, Format) \
    field(D3D11_TEXTURE3D_DESC, Usage) field(D3D11_TEXTURE3D_DESC, BindFlags) field(D3D11_TEXTURE3D_DESC, CPUAccessFlags) \
    field(D3D11_TEXTURE3D_DESC, MiscFlags) size(D3D11_BUFFER_SRV) field(D3D11_BUFFER_SRV, FirstElement) field(D3D11_BUFFER_SRV, ElementOffset) \
    field(D3D11_BUFFER_SRV, NumElements) field(D3D11_BUFFER_SRV, ElementWidth) size(D3D11_TEX1D_SRV) field(D3D11_TEX1D_SRV, MostDetailedMip) \
    field(D3D11_TEX1D_SRV, MipLevels) size(D3D11_TEX1D_ARRAY_SRV) field(D3D11_TEX1D_ARRAY_SRV, MostDetailedMip) \
    field(D3D11_TEX1D_ARRAY_SRV, MipLevels) field(D3D11_TEX1D_ARRAY_SRV, FirstArraySlice) field(D3D11_TEX1D_ARRAY_SRV, ArraySize) \
    size(D3D11_TEX2D_SRV) field(D3D11_TEX2D_SRV, MostDetailedMip) field(D3D11_TEX2D_SRV, MipLevels) size(D3D11_TEX2D_ARRAY_SRV) \
    field(D3D11_TEX2D_ARRAY_SRV, MostDetailedMip) field(D3D11_TEX2D_ARRAY_SRV, MipLevels) field(D3D11_TEX2D_ARRAY_SRV, FirstArraySlice) \
    field(D3D11_TEX2D_ARRAY_SRV, ArraySize) size(D3D11_TEX2DMS_SRV) field(D3D11_TEX2DMS_SRV, UnusedField_NothingToDefine) \
    size(D3D11_TEX2DMS_ARRAY_SRV) field(D3D11_TEX2DMS_ARRAY_SRV, FirstArraySlice) field(D3D11_TEX2DMS_ARRAY_SRV, ArraySize) size(D3D11_TEX3D_SRV) \
    field(D3D11_TEX3D_SRV, MostDetailedMip) field(D3D11_TEX3D_SRV, MipLevels) size(D3D11_TEXCUBE_SRV) field(D3D11_TEXCUBE_SRV, MostDetailedMip) \
    field(D3D11_TEXCUBE_SRV, MipLevels) size(D3D11_TEXCUBE_ARRAY_SRV) field(D3D11_TEXCUBE_ARRAY_SRV, MostDetailedMip) \
    field(D3D11_TEXCUBE_ARRAY_SRV, MipLevels) field(D3D11_TEXCUBE_ARRAY_SRV, First2DArrayFace) field(D3D11_TEXCUBE_ARRAY_SRV, NumCubes) \
    size(D3D11_BUFFEREX_SRV) field(D3D11_BUFFEREX_SRV, FirstElement) field(D3D11_BUFFEREX_SRV, NumElements) field(D3D11_BUFFEREX_SRV, Flags) \
    size(D3D11_SHADER_RESOURCE_VIEW_DESC) field(D3D11_SHADER_RESOURCE_VIEW_DESC, Format) field(D3D11_SHADER_RESOURCE_VIEW_DESC, ViewDimension) \
    field(D3D11_SHADER_RESOURCE_VIEW_DESC, Buffer) field(D3D11_SHADER_RESOURCE_VIEW_DESC, Texture1D) \
    field(D3D11_SHADER_RESOURCE_VIEW_DESC, Texture1DArray) field(D3D11_SHADER_RESOURCE_VIEW_DESC, Texture2D) \
    field(D3D11_SHADER_RESOURCE_VIEW_DESC, Texture2DArray) field(D3D11_SHADER_RESOURCE_VIEW_DESC, Texture2DMS) \
    field(D3D11_SHADER_RESOURCE_VIEW_DESC, Texture2DMSArray) field(D3D11_SHADER_RESOURCE_VIEW_DESC, Texture3D) \
    field(D3D11_SHADER_RESOURCE_VIEW_DESC, TextureCube) field(D3D11_SHADER_RESOURCE_VIEW_DESC, TextureCubeArray) \
    field(D3D11_SHADER_RESOURCE_VIEW_DESC, BufferEx) size(D3D11_BUFFER_UAV) field(D3D11_BUFFER_UAV, FirstElement) field(D3D11_BUFFER_UAV, NumElements) \
    field(D3D11_BUFFER_UAV, Flags) size(D3D11_TEX1D_UAV) field(D3D11_TEX1D_UAV, MipSlice) size(D3D11_TEX1D_ARRAY_UAV) \
    field(D3D11_TEX1D_ARRAY_UAV, MipSlice) field(D3D11_TEX1D_ARRAY_UAV, FirstArraySlice) field(D3D11_TEX1D_ARRAY_UAV, ArraySize) size(D3D11_TEX2D_UAV) \
    field(D3D11_TEX2D_UAV, MipSlice) size(D3D11_TEX2D_ARRAY_UAV) field(D3D11_TEX2D_ARRAY_UAV, MipSlice) field(D3D11_TEX2D_ARRAY_UAV, FirstArraySlice) \
    field(D3D11_TEX2D_ARRAY_UAV, ArraySize) size(D3D11_TEX3D_UAV) field(D3D11_TEX3D_UAV, MipSlice) field(D3D11_TEX3D_UAV, FirstWSlice) \
    field(D3D11_TEX3D_UAV, WSize) size(D3D11_UNORDERED_ACCESS_VIEW_DESC) field(D3D11_UNORDERED_ACCESS_VIEW_DESC, Format) \
    field(D3D11_UNORDERED_ACCESS_VIEW_DESC, ViewDimension) field(D3D11_UNORDERED_ACCESS_VIEW_DESC, Buffer) \
    field(D3D11_UNORDERED_ACCESS_VIEW_DESC, Texture1D) field(D3D11_UNORDERED_ACCESS_VIEW_DESC, Texture1DArray) \
    field(D3D11_UNORDERED_ACCESS_VIEW_DESC, Texture2D) field(D3D11_UNORDERED_ACCESS_VIEW_DESC, Texture2DArray) \
    field(D3D11_UNORDERED_ACCESS_VIEW_DESC, Texture3D) size(D3D11_BUFFER_RTV) field(D3D11_BUFFER_RTV, FirstElement) \
    field(D3D11_BUFFER_RTV, ElementOffset) field(D3D11_BUFFER_RTV, NumElements) field(D3D11_BUFFER_RTV, ElementWidth) size(D3D11_TEX1D_RTV) \
    field(D3D11_TEX1D_RTV, MipSlice) size(D3D11_TEX1D_ARRAY_RTV) field(D3D11_TEX1D_ARRAY_RTV, MipSlice) field(D3D11_TEX1D_ARRAY_RTV, FirstArraySlice) \
    field(D3D11_TEX1D_ARRAY_RTV, ArraySize) size(D3D11_TEX2D_RTV) field(D3D11_TEX2D_RTV, MipSlice) size(D3D11_TEX2D_ARRAY_RTV) \
    field(D3D11_TEX2D_ARRAY_RTV, MipSlice) field(D3D11_TEX2D_ARRAY_RTV, FirstArraySlice) field(D3D11_TEX2D_ARRAY_RTV, ArraySize) \
    size(D3D11_TEX2DMS_RTV) field(D3D11_TEX2DMS_RTV, UnusedField_NothingToDefine) size(D3D11_TEX2DMS_ARRAY_RTV) \
    field(D3D11_TEX2DMS_ARRAY_RTV, FirstArraySlice) field(D3D11_TEX2DMS_ARRAY_RTV, ArraySize) size(D3D11_TEX3D_RTV) field(D3D11_TEX3D_RTV, MipSlice) \
    field(D3D11_TEX3D_RTV, FirstWSlice) field(D3D11_TEX3D_RTV, WSize) size(D3D11_RENDER_TARGET_VIEW_DESC) field(D3D11_RENDER_TARGET_VIEW_DESC, Format) \
    field(D3D11_RENDER_TARGET_VIEW_DESC, ViewDimension) field(D3D11_RENDER_TARGET_VIEW_DESC, Buffer) field(D3D11_RENDER_TARGET_VIEW_DESC, Texture1D) \
    field(D3D11_RENDER_TARGET_VIEW_DESC, Texture1DArray) field(D3D11_RENDER_TARGET_VIEW_DESC, Texture2D) \
    field(D3D11_RENDER_TARGET_VIEW_DESC, Texture2DArray) field(D3D11_RENDER_TARGET_VIEW_DESC, Texture2DMS) \
    field(D3D11_RENDER_TARGET_VIEW_DESC, Texture2DMSArray) field(D3D11_RENDER_TARGET_VIEW_DESC, Texture3D) size(D3D11_INPUT_ELEMENT_DESC) \
    field(D3D11_INPUT_ELEMENT_DESC, SemanticName) field(D3D11_INPUT_ELEMENT_DESC, SemanticIndex) field(D3D11_INPUT_ELEMENT_DESC, Format) \
    field(D3D11_INPUT_ELEMENT_DESC, InputSlot) field(D3D11_INPUT_ELEMENT_DESC, AlignedByteOffset) field(D3D11_INPUT_ELEMENT_DESC, InputSlotClass) \
    field(D3D11_INPUT_ELEMENT_DESC, InstanceDataStepRate) size(D3D11_SO_DECLARATION_ENTRY) field(D3D11_SO_DECLARATION_ENTRY, Stream) \
    field(D3D11_SO_DECLARATION_ENTRY, SemanticName) field(D3D11_SO_DECLARATION_ENTRY, SemanticIndex) field(D3D11_SO_DECLARATION_ENTRY, StartComponent) \
    field(D3D11_SO_DECLARATION_ENTRY, ComponentCount) field(D3D11_SO_DECLARATION_ENTRY, OutputSlot) size(D3D11_RASTERIZER_DESC) \
    field(D3D11_RASTERIZER_DESC, FillMode) field(D3D11_RASTERIZER_DESC, CullMode) field(D3D11_RASTERIZER_DESC, FrontCounterClockwise) \
    field(D3D11_RASTERIZER_DESC, DepthBias) field(D3D11_RASTERIZER_DESC, DepthBiasClamp) field(D3D11_RASTERIZER_DESC, SlopeScaledDepthBias) \
    field(D3D11_RASTERIZER_DESC, DepthClipEnable) field(D3D11_RASTERIZER_DESC, ScissorEnable) field(D3D11_RASTERIZER_DESC, MultisampleEnable) \
    field(D3D11_RASTERIZER_DESC, AntialiasedLineEnable) size(D3D11_SAMPLER_DESC) field(D3D11_SAMPLER_DESC, Filter) field(D3D11_SAMPLER_DESC, AddressU) \
    field(D3D11_SAMPLER_DESC, AddressV) field(D3D11_SAMPLER_DESC, AddressW) field(D3D11_SAMPLER_DESC, MipLODBias) \
    field(D3D11_SAMPLER_DESC, MaxAnisotropy) field(D3D11_SAMPLER_DESC, ComparisonFunc) field(D3D11_SAMPLER_DESC, BorderColor) \
    field(D3D11_SAMPLER_DESC, MinLOD) field(D3D11_SAMPLER_DESC, MaxLOD) size(D3D11_QUERY_DESC) field(D3D11_QUERY_DESC, Query) \
    field(D3D11_QUERY_DESC, MiscFlags) size(D3D11_COUNTER_INFO) field(D3D11_COUNTER_INFO, LastDeviceDependentCounter) \
    field(D3D11_COUNTER_INFO, NumSimultaneousCounters) field(D3D11_COUNTER_INFO, NumDetectableParallelUnits) size(D3D11_RASTERIZER_DESC1) \
    field(D3D11_RASTERIZER_DESC1, FillMode) field(D3D11_RASTERIZER_DESC1, CullMode) field(D3D11_RASTERIZER_DESC1, FrontCounterClockwise) \
    field(D3D11_RASTERIZER_DESC1, DepthBias) field(D3D11_RASTERIZER_DESC1, DepthBiasClamp) field(D3D11_RASTERIZER_DESC1, SlopeScaledDepthBias) \
    field(D3D11_RASTERIZER_DESC1, DepthClipEnable) field(D3D11_RASTERIZER_DESC1, ScissorEnable) field(D3D11_RASTERIZER_DESC1, MultisampleEnable) \
    field(D3D11_RASTERIZER_DESC1, AntialiasedLineEnable) field(D3D11_RASTERIZER_DESC1, ForcedSampleCount) size(D3D11_PACKED_MIP_DESC) \
    field(D3D11_PACKED_MIP_DESC, NumStandardMips) field(D3D11_PACKED_MIP_DESC, NumPackedMips) field(D3D11_PACKED_MIP_DESC, NumTilesForPackedMips) \
    field(D3D11_PACKED_MIP_DESC, StartTileIndexInOverallResource) size(D3D11_TILE_SHAPE) field(D3D11_TILE_SHAPE, WidthInTexels) \
    field(D3D11_TILE_SHAPE, HeightInTexels) field(D3D11_TILE_SHAPE, DepthInTexels) size(D3D11_SUBRESOURCE_TILING) \
    field(D3D11_SUBRESOURCE_TILING, WidthInTiles) field(D3D11_SUBRESOURCE_TILING, HeightInTiles) field(D3D11_SUBRESOURCE_TILING, DepthInTiles) \
    field(D3D11_SUBRESOURCE_TILING, StartTileIndexInOverallResource) size(D3D11_TEXTURE2D_DESC1) field(D3D11_TEXTURE2D_DESC1, Width) \
    field(D3D11_TEXTURE2D_DESC1, Height) field(D3D11_TEXTURE2D_DESC1, MipLevels) field(D3D11_TEXTURE2D_DESC1, ArraySize) \
    field(D3D11_TEXTURE2D_DESC1, Format) field(D3D11_TEXTURE2D_DESC1, SampleDesc) field(D3D11_TEXTURE2D_DESC1, Usage) \
    field(D3D11_TEXTURE2D_DESC1, BindFlags) field(D3D11_TEXTURE2D_DESC1, CPUAccessFlags) field(D3D11_TEXTURE2D_DESC1, MiscFlags) \
    field(D3D11_TEXTURE2D_DESC1, TextureLayout) size(D3D11_TEXTURE3D_DESC1) field(D3D11_TEXTURE3D_DESC1, Width) field(D3D11_TEXTURE3D_DESC1, Height) \
    field(D3D11_TEXTURE3D_DESC1, Depth) field(D3D11_TEXTURE3D_DESC1, MipLevels) field(D3D11_TEXTURE3D_DESC1, Format) \
    field(D3D11_TEXTURE3D_DESC1, Usage) field(D3D11_TEXTURE3D_DESC1, BindFlags) field(D3D11_TEXTURE3D_DESC1, CPUAccessFlags) \
    field(D3D11_TEXTURE3D_DESC1, MiscFlags) field(D3D11_TEXTURE3D_DESC1, TextureLayout) size(D3D11_RASTERIZER_DESC2) \
    field(D3D11_RASTERIZER_DESC2, FillMode) field(D3D11_RASTERIZER_DESC2, CullMode) field(D3D11_RASTERIZER_DESC2, FrontCounterClockwise) \
    field(D3D11_RASTERIZER_DESC2, DepthBias) field(D3D11_RASTERIZER_DESC2, DepthBiasClamp) field(D3D11_RASTERIZER_DESC2, SlopeScaledDepthBias) \
    field(D3D11_RASTERIZER_DESC2, DepthClipEnable) field(D3D11_RASTERIZER_DESC2, ScissorEnable) field(D3D11_RASTERIZER_DESC2, MultisampleEnable) \
    field(D3D11_RASTERIZER_DESC2, AntialiasedLineEnable) field(D3D11_RASTERIZER_DESC2, ForcedSampleCount) \
    field(D3D11_RASTERIZER_DESC2, ConservativeRaster) size(D3D11_TEX2D_SRV1) field(D3D11_TEX2D_SRV1, MostDetailedMip) \
    field(D3D11_TEX2D_SRV1, MipLevels) field(D3D11_TEX2D_SRV1, PlaneSlice) size(D3D11_TEX2D_ARRAY_SRV1) field(D3D11_TEX2D_ARRAY_SRV1, MostDetailedMip) \
    field(D3D11_TEX2D_ARRAY_SRV1, MipLevels) field(D3D11_TEX2D_ARRAY_SRV1, FirstArraySlice) field(D3D11_TEX2D_ARRAY_SRV1, ArraySize) \
    field(D3D11_TEX2D_ARRAY_SRV1, PlaneSlice) size(D3D11_SHADER_RESOURCE_VIEW_DESC1) field(D3D11_SHADER_RESOURCE_VIEW_DESC1, Format) \
    field(D3D11_SHADER_RESOURCE_VIEW_DESC1, ViewDimension) field(D3D11_SHADER_RESOURCE_VIEW_DESC1, Buffer) \
    field(D3D11_SHADER_RESOURCE_VIEW_DESC1, Texture1D) field(D3D11_SHADER_RESOURCE_VIEW_DESC1, Texture1DArray) \
    field(D3D11_SHADER_RESOURCE_VIEW_DESC1, Texture2D) field(D3D11_SHADER_RESOURCE_VIEW_DESC1, Texture2DArray) \
    field(D3D11_SHADER_RESOURCE_VIEW_DESC1, Texture2DMS) field(D3D11_SHADER_RESOURCE_VIEW_DESC1, Texture2DMSArray) \
    field(D3D11_SHADER_RESOURCE_VIEW_DESC1, Texture3D) field(D3D11_SHADER_RESOURCE_VIEW_DESC1, TextureCube) \
    field(D3D11_SHADER_RESOURCE_VIEW_DESC1, TextureCubeArray) field(D3D11_SHADER_RESOURCE_VIEW_DESC1, BufferEx) size(D3D11_TEX2D_UAV1) \
    field(D3D11_TEX2D_UAV1, MipSlice) field(D3D11_TEX2D_UAV1, PlaneSlice) size(D3D11_TEX2D_ARRAY_UAV1) field(D3D11_TEX2D_ARRAY_UAV1, MipSlice) \
    field(D3D11_TEX2D_ARRAY_UAV1, FirstArraySlice) field(D3D11_TEX2D_ARRAY_UAV1, ArraySize) field(D3D11_TEX2D_ARRAY_UAV1, PlaneSlice) \
    size(D3D11_UNORDERED_ACCESS_VIEW_DESC1) field(D3D11_UNORDERED_ACCESS_VIEW_DESC1, Format) field(D3D11_UNORDERED_ACCESS_VIEW_DESC1, ViewDimension) \
    field(D3D11_UNORDERED_ACCESS_VIEW_DESC1, Buffer) field(D3D11_UNORDERED_ACCESS_VIEW_DESC1, Texture1D) \
    field(D3D11_UNORDERED_ACCESS_VIEW_DESC1, Texture1DArray) field(D3D11_UNORDERED_ACCESS_VIEW_DESC1, Texture2D) \
    field(D3D11_UNORDERED_ACCESS_VIEW_DESC1, Texture2DArray) field(D3D11_UNORDERED_ACCESS_VIEW_DESC1, Texture3D) size(D3D11_TEX2D_RTV1) \
    field(D3D11_TEX2D_RTV1, MipSlice) field(D3D11_TEX2D_RTV1, PlaneSlice) size(D3D11_TEX2D_ARRAY_RTV1) field(D3D11_TEX2D_ARRAY_RTV1, MipSlice) \
    field(D3D11_TEX2D_ARRAY_RTV1, FirstArraySlice) field(D3D11_TEX2D_ARRAY_RTV1, ArraySize) field(D3D11_TEX2D_ARRAY_RTV1, PlaneSlice) \
    size(D3D11_RENDER_TARGET_VIEW_DESC1) field(D3D11_RENDER_TARGET_VIEW_DESC1, Format) field(D3D11_RENDER_TARGET_VIEW_DESC1, ViewDimension) \
    field(D3D11_RENDER_TARGET_VIEW_DESC1, Buffer) field(D3D11_RENDER_TARGET_VIEW_DESC1, Texture1D) \
    field(D3D11_RENDER_TARGET_VIEW_DESC1, Texture1DArray) field(D3D11_RENDER_TARGET_VIEW_DESC1, Texture2D) \
    field(D3D11_RENDER_TARGET_VIEW_DESC1, Texture2DArray) field(D3D11_RENDER_TARGET_VIEW_DESC1, Texture2DMS) \
    field(D3D11_RENDER_TARGET_VIEW_DESC1, Texture2DMSArray) field(D3D11_RENDER_TARGET_VIEW_DESC1, Texture3D) size(D3D11_QUERY_DESC1) \
    field(D3D11_QUERY_DESC1, Query) field(D3D11_QUERY_DESC1, MiscFlags) field(D3D11_QUERY_DESC1, ContextType) size(D3D11_BOX) field(D3D11_BOX, left) \
    field(D3D11_BOX, top) field(D3D11_BOX, front) field(D3D11_BOX, right) field(D3D11_BOX, bottom) field(D3D11_BOX, back) \
    size(D3D11_MAPPED_SUBRESOURCE) field(D3D11_MAPPED_SUBRESOURCE, pData) field(D3D11_MAPPED_SUBRESOURCE, RowPitch) \
    field(D3D11_MAPPED_SUBRESOURCE, DepthPitch) size(D3D11_VIEWPORT) field(D3D11_VIEWPORT, TopLeftX) field(D3D11_VIEWPORT, TopLeftY) \
    field(D3D11_VIEWPORT, Width) field(D3D11_VIEWPORT, Height) field(D3D11_VIEWPORT, MinDepth) field(D3D11_VIEWPORT, MaxDepth) size(RECT) \
    field(RECT, left) field(RECT, top) field(RECT, right) field(RECT, bottom) size(D3D11_TILED_RESOURCE_COORDINATE) \
    field(D3D11_TILED_RESOURCE_COORDINATE, X) field(D3D11_TILED_RESOURCE_COORDINATE, Y) field(D3D11_TILED_RESOURCE_COORDINATE, Z) \
    field(D3D11_TILED_RESOURCE_COORDINATE, Subresource) size(D3D11_TILE_REGION_SIZE) field(D3D11_TILE_REGION_SIZE, NumTiles) \
    field(D3D11_TILE_REGION_SIZE, bUseBox) field(D3D11_TILE_REGION_SIZE, Width) field(D3D11_TILE_REGION_SIZE, Height) \
    field(D3D11_TILE_REGION_SIZE, Depth) size(D3D11_VERTEX_SHADER_TRACE_DESC) field(D3D11_VERTEX_SHADER_TRACE_DESC, Invocation) \
    size(D3D11_HULL_SHADER_TRACE_DESC) field(D3D11_HULL_SHADER_TRACE_DESC, Invocation) size(D3D11_DOMAIN_SHADER_TRACE_DESC) \
    field(D3D11_DOMAIN_SHADER_TRACE_DESC, Invocation) size(D3D11_GEOMETRY_SHADER_TRACE_DESC) field(D3D11_GEOMETRY_SHADER_TRACE_DESC, Invocation) \
    size(D3D11_PIXEL_SHADER_TRACE_DESC) field(D3D11_PIXEL_SHADER_TRACE_DESC, Invocation) field(D3D11_PIXEL_SHADER_TRACE_DESC, X) \
    field(D3D11_PIXEL_SHADER_TRACE_DESC, Y) field(D3D11_PIXEL_SHADER_TRACE_DESC, SampleMask) size(D3D11_COMPUTE_SHADER_TRACE_DESC) \
    field(D3D11_COMPUTE_SHADER_TRACE_DESC, Invocation) field(D3D11_COMPUTE_SHADER_TRACE_DESC, ThreadIDInGroup) \
    field(D3D11_COMPUTE_SHADER_TRACE_DESC, ThreadGroupID) size(D3D11_SHADER_TRACE_DESC) field(D3D11_SHADER_TRACE_DESC, Type) \
    field(D3D11_SHADER_TRACE_DESC, Flags) field(D3D11_SHADER_TRACE_DESC, VertexShaderTraceDesc) field(D3D11_SHADER_TRACE_DESC, HullShaderTraceDesc) \
    field(D3D11_SHADER_TRACE_DESC, DomainShaderTraceDesc) field(D3D11_SHADER_TRACE_DESC, GeometryShaderTraceDesc) \
    field(D3D11_SHADER_TRACE_DESC, PixelShaderTraceDesc) field(D3D11_SHADER_TRACE_DESC, ComputeShaderTraceDesc) size(D3D11_TRACE_STATS) \
    field(D3D11_TRACE_STATS, TraceDesc) field(D3D11_TRACE_STATS, NumInvocationsInStamp) field(D3D11_TRACE_STATS, TargetStampIndex) \
    field(D3D11_TRACE_STATS, NumTraceSteps) field(D3D11_TRACE_STATS, InputMask) field(D3D11_TRACE_STATS, OutputMask) \
    field(D3D11_TRACE_STATS, NumTemps) field(D3D11_TRACE_STATS, MaxIndexableTempIndex) field(D3D11_TRACE_STATS, IndexableTempSize) \
    field(D3D11_TRACE_STATS, ImmediateConstantBufferSize) field(D3D11_TRACE_STATS, PixelPosition) field(D3D11_TRACE_STATS, PixelCoverageMask) \
    field(D3D11_TRACE_STATS, PixelDiscardedMask) field(D3D11_TRACE_STATS, PixelCoverageMaskAfterShader) \
    field(D3D11_TRACE_STATS, PixelCoverageMaskAfterA2CSampleMask) field(D3D11_TRACE_STATS, PixelCoverageMaskAfterA2CSampleMaskDepth) \
    field(D3D11_TRACE_STATS, PixelCoverageMaskAfterA2CSampleMaskDepthStencil) field(D3D11_TRACE_STATS, PSOutputsDepth) \
    field(D3D11_TRACE_STATS, PSOutputsMask) field(D3D11_TRACE_STATS, GSInputPrimitive) field(D3D11_TRACE_STATS, GSInputsPrimitiveID) \
    field(D3D11_TRACE_STATS, HSOutputPatchConstantMask) field(D3D11_TRACE_STATS, DSInputPatchConstantMask) size(D3D11_TRACE_REGISTER) \
    field(D3D11_TRACE_REGISTER, RegType) field(D3D11_TRACE_REGISTER, Index1D) field(D3D11_TRACE_REGISTER, Index2D) \
    field(D3D11_TRACE_REGISTER, OperandIndex) field(D3D11_TRACE_REGISTER, Flags) size(D3D11_TRACE_VALUE) field(D3D11_TRACE_VALUE, Bits) \
    field(D3D11_TRACE_VALUE, ValidMask) size(D3D11_TRACE_STEP) field(D3D11_TRACE_STEP, ID) field(D3D11_TRACE_STEP, InstructionActive) \
    field(D3D11_TRACE_STEP, NumRegistersWritten) field(D3D11_TRACE_STEP, NumRegistersRead) field(D3D11_TRACE_STEP, MiscOperations) \
    field(D3D11_TRACE_STEP, OpcodeType) field(D3D11_TRACE_STEP, CurrentGlobalCycle) size(D3D11_VIDEO_COLOR_YCbCrA) field(D3D11_VIDEO_COLOR_YCbCrA, Y) \
    field(D3D11_VIDEO_COLOR_YCbCrA, Cb) field(D3D11_VIDEO_COLOR_YCbCrA, Cr) field(D3D11_VIDEO_COLOR_YCbCrA, A) size(D3D11_VIDEO_COLOR_RGBA) \
    field(D3D11_VIDEO_COLOR_RGBA, R) field(D3D11_VIDEO_COLOR_RGBA, G) field(D3D11_VIDEO_COLOR_RGBA, B) field(D3D11_VIDEO_COLOR_RGBA, A) \
    size(D3D11_VIDEO_COLOR) field(D3D11_VIDEO_COLOR, YCbCr) field(D3D11_VIDEO_COLOR, RGBA) size(D3D11_VIDEO_PROCESSOR_COLOR_SPACE) size(SIZE) \
    field(SIZE, cx) field(SIZE, cy) size(DXGI_RATIONAL) field(DXGI_RATIONAL, Numerator) field(DXGI_RATIONAL, Denominator) \
    size(D3D11_ENCRYPTED_BLOCK_INFO) field(D3D11_ENCRYPTED_BLOCK_INFO, NumEncryptedBytesAtBeginning) \
    field(D3D11_ENCRYPTED_BLOCK_INFO, NumBytesInSkipPattern) field(D3D11_ENCRYPTED_BLOCK_INFO, NumBytesInEncryptPattern) size(D3D11_OMAC) \
    field(D3D11_OMAC, Omac) size(D3D11_AUTHENTICATED_CONFIGURE_OUTPUT) field(D3D11_AUTHENTICATED_CONFIGURE_OUTPUT, omac) \
    field(D3D11_AUTHENTICATED_CONFIGURE_OUTPUT, ConfigureType) field(D3D11_AUTHENTICATED_CONFIGURE_OUTPUT, hChannel) \
    field(D3D11_AUTHENTICATED_CONFIGURE_OUTPUT, SequenceNumber) field(D3D11_AUTHENTICATED_CONFIGURE_OUTPUT, ReturnCode) size(D3D11_VIDEO_SAMPLE_DESC) \
    field(D3D11_VIDEO_SAMPLE_DESC, Width) field(D3D11_VIDEO_SAMPLE_DESC, Height) field(D3D11_VIDEO_SAMPLE_DESC, Format) \
    field(D3D11_VIDEO_SAMPLE_DESC, ColorSpace) size(D3D11_VIDEO_PROCESSOR_STREAM_BEHAVIOR_HINT) \
    field(D3D11_VIDEO_PROCESSOR_STREAM_BEHAVIOR_HINT, Enable) field(D3D11_VIDEO_PROCESSOR_STREAM_BEHAVIOR_HINT, Width) \
    field(D3D11_VIDEO_PROCESSOR_STREAM_BEHAVIOR_HINT, Height) field(D3D11_VIDEO_PROCESSOR_STREAM_BEHAVIOR_HINT, Format) size(D3D11_VIDEO_DECODER_DESC) \
    field(D3D11_VIDEO_DECODER_DESC, Guid) field(D3D11_VIDEO_DECODER_DESC, SampleWidth) field(D3D11_VIDEO_DECODER_DESC, SampleHeight) \
    field(D3D11_VIDEO_DECODER_DESC, OutputFormat) size(D3D11_VIDEO_DECODER_CONFIG) field(D3D11_VIDEO_DECODER_CONFIG, guidConfigBitstreamEncryption) \
    field(D3D11_VIDEO_DECODER_CONFIG, guidConfigMBcontrolEncryption) field(D3D11_VIDEO_DECODER_CONFIG, guidConfigResidDiffEncryption) \
    field(D3D11_VIDEO_DECODER_CONFIG, ConfigBitstreamRaw) field(D3D11_VIDEO_DECODER_CONFIG, ConfigMBcontrolRasterOrder) \
    field(D3D11_VIDEO_DECODER_CONFIG, ConfigResidDiffHost) field(D3D11_VIDEO_DECODER_CONFIG, ConfigSpatialResid8) \
    field(D3D11_VIDEO_DECODER_CONFIG, ConfigResid8Subtraction) field(D3D11_VIDEO_DECODER_CONFIG, ConfigSpatialHost8or9Clipping) \
    field(D3D11_VIDEO_DECODER_CONFIG, ConfigSpatialResidInterleaved) field(D3D11_VIDEO_DECODER_CONFIG, ConfigIntraResidUnsigned) \
    field(D3D11_VIDEO_DECODER_CONFIG, ConfigResidDiffAccelerator) field(D3D11_VIDEO_DECODER_CONFIG, ConfigHostInverseScan) \
    field(D3D11_VIDEO_DECODER_CONFIG, ConfigSpecificIDCT) field(D3D11_VIDEO_DECODER_CONFIG, Config4GroupedCoefs) \
    field(D3D11_VIDEO_DECODER_CONFIG, ConfigMinRenderTargetBuffCount) field(D3D11_VIDEO_DECODER_CONFIG, ConfigDecoderSpecific) size(D3D11_TEX2D_VDOV) \
    field(D3D11_TEX2D_VDOV, ArraySlice) size(D3D11_VIDEO_DECODER_OUTPUT_VIEW_DESC) field(D3D11_VIDEO_DECODER_OUTPUT_VIEW_DESC, DecodeProfile) \
    field(D3D11_VIDEO_DECODER_OUTPUT_VIEW_DESC, ViewDimension) field(D3D11_VIDEO_DECODER_OUTPUT_VIEW_DESC, Texture2D) size(D3D11_TEX2D_VPIV) \
    field(D3D11_TEX2D_VPIV, MipSlice) field(D3D11_TEX2D_VPIV, ArraySlice) size(D3D11_VIDEO_PROCESSOR_INPUT_VIEW_DESC) \
    field(D3D11_VIDEO_PROCESSOR_INPUT_VIEW_DESC, FourCC) field(D3D11_VIDEO_PROCESSOR_INPUT_VIEW_DESC, ViewDimension) \
    field(D3D11_VIDEO_PROCESSOR_INPUT_VIEW_DESC, Texture2D) size(D3D11_TEX2D_VPOV) field(D3D11_TEX2D_VPOV, MipSlice) size(D3D11_TEX2D_ARRAY_VPOV) \
    field(D3D11_TEX2D_ARRAY_VPOV, MipSlice) field(D3D11_TEX2D_ARRAY_VPOV, FirstArraySlice) field(D3D11_TEX2D_ARRAY_VPOV, ArraySize) \
    size(D3D11_VIDEO_PROCESSOR_OUTPUT_VIEW_DESC) field(D3D11_VIDEO_PROCESSOR_OUTPUT_VIEW_DESC, ViewDimension) \
    field(D3D11_VIDEO_PROCESSOR_OUTPUT_VIEW_DESC, Texture2D) field(D3D11_VIDEO_PROCESSOR_OUTPUT_VIEW_DESC, Texture2DArray) \
    size(D3D11_VIDEO_PROCESSOR_CONTENT_DESC) field(D3D11_VIDEO_PROCESSOR_CONTENT_DESC, InputFrameFormat) \
    field(D3D11_VIDEO_PROCESSOR_CONTENT_DESC, InputFrameRate) field(D3D11_VIDEO_PROCESSOR_CONTENT_DESC, InputWidth) \
    field(D3D11_VIDEO_PROCESSOR_CONTENT_DESC, InputHeight) field(D3D11_VIDEO_PROCESSOR_CONTENT_DESC, OutputFrameRate) \
    field(D3D11_VIDEO_PROCESSOR_CONTENT_DESC, OutputWidth) field(D3D11_VIDEO_PROCESSOR_CONTENT_DESC, OutputHeight) \
    field(D3D11_VIDEO_PROCESSOR_CONTENT_DESC, Usage) size(D3D11_VIDEO_CONTENT_PROTECTION_CAPS) field(D3D11_VIDEO_CONTENT_PROTECTION_CAPS, Caps) \
    field(D3D11_VIDEO_CONTENT_PROTECTION_CAPS, KeyExchangeTypeCount) field(D3D11_VIDEO_CONTENT_PROTECTION_CAPS, BlockAlignmentSize) \
    field(D3D11_VIDEO_CONTENT_PROTECTION_CAPS, ProtectedMemorySize) size(D3D11_VIDEO_PROCESSOR_RATE_CONVERSION_CAPS) \
    field(D3D11_VIDEO_PROCESSOR_RATE_CONVERSION_CAPS, PastFrames) field(D3D11_VIDEO_PROCESSOR_RATE_CONVERSION_CAPS, FutureFrames) \
    field(D3D11_VIDEO_PROCESSOR_RATE_CONVERSION_CAPS, ProcessorCaps) field(D3D11_VIDEO_PROCESSOR_RATE_CONVERSION_CAPS, ITelecineCaps) \
    field(D3D11_VIDEO_PROCESSOR_RATE_CONVERSION_CAPS, CustomRateCount) size(D3D11_VIDEO_PROCESSOR_CAPS) field(D3D11_VIDEO_PROCESSOR_CAPS, DeviceCaps) \
    field(D3D11_VIDEO_PROCESSOR_CAPS, FeatureCaps) field(D3D11_VIDEO_PROCESSOR_CAPS, FilterCaps) field(D3D11_VIDEO_PROCESSOR_CAPS, InputFormatCaps) \
    field(D3D11_VIDEO_PROCESSOR_CAPS, AutoStreamCaps) field(D3D11_VIDEO_PROCESSOR_CAPS, StereoCaps) \
    field(D3D11_VIDEO_PROCESSOR_CAPS, RateConversionCapsCount) field(D3D11_VIDEO_PROCESSOR_CAPS, MaxInputStreams) \
    field(D3D11_VIDEO_PROCESSOR_CAPS, MaxStreamStates) size(D3D11_VIDEO_PROCESSOR_CUSTOM_RATE) field(D3D11_VIDEO_PROCESSOR_CUSTOM_RATE, CustomRate) \
    field(D3D11_VIDEO_PROCESSOR_CUSTOM_RATE, OutputFrames) field(D3D11_VIDEO_PROCESSOR_CUSTOM_RATE, InputInterlaced) \
    field(D3D11_VIDEO_PROCESSOR_CUSTOM_RATE, InputFramesOrFields) size(D3D11_VIDEO_PROCESSOR_FILTER_RANGE) \
    field(D3D11_VIDEO_PROCESSOR_FILTER_RANGE, Minimum) field(D3D11_VIDEO_PROCESSOR_FILTER_RANGE, Maximum) \
    field(D3D11_VIDEO_PROCESSOR_FILTER_RANGE, Default) field(D3D11_VIDEO_PROCESSOR_FILTER_RANGE, Multiplier) size(DXGI_MODE_DESC) \
    field(DXGI_MODE_DESC, Width) field(DXGI_MODE_DESC, Height) field(DXGI_MODE_DESC, RefreshRate) field(DXGI_MODE_DESC, Format) \
    field(DXGI_MODE_DESC, ScanlineOrdering) field(DXGI_MODE_DESC, Scaling) size(DXGI_SWAP_CHAIN_DESC) field(DXGI_SWAP_CHAIN_DESC, BufferDesc) \
    field(DXGI_SWAP_CHAIN_DESC, SampleDesc) field(DXGI_SWAP_CHAIN_DESC, BufferUsage) field(DXGI_SWAP_CHAIN_DESC, BufferCount) \
    field(DXGI_SWAP_CHAIN_DESC, OutputWindow) field(DXGI_SWAP_CHAIN_DESC, Windowed) field(DXGI_SWAP_CHAIN_DESC, SwapEffect) \
    field(DXGI_SWAP_CHAIN_DESC, Flags) size(DXGI_SURFACE_DESC) field(DXGI_SURFACE_DESC, Width) field(DXGI_SURFACE_DESC, Height) \
    field(DXGI_SURFACE_DESC, Format) field(DXGI_SURFACE_DESC, SampleDesc) size(DXGI_SHARED_RESOURCE) field(DXGI_SHARED_RESOURCE, Handle) \

#define FIELDS_DIRECT3D_11(row) \
    row(D3D11_AES_CTR_IV, IV, uint64_t) row(D3D11_AES_CTR_IV, Count, uint64_t) \
    row(D3D11_AUTHENTICATED_CONFIGURE_ACCESSIBLE_ENCRYPTION_INPUT, Parameters, D3D11_AUTHENTICATED_CONFIGURE_INPUT) \
    row(D3D11_AUTHENTICATED_CONFIGURE_ACCESSIBLE_ENCRYPTION_INPUT, EncryptionGuid, GUID) \
    row(D3D11_AUTHENTICATED_CONFIGURE_CRYPTO_SESSION_INPUT, Parameters, D3D11_AUTHENTICATED_CONFIGURE_INPUT) \
    row(D3D11_AUTHENTICATED_CONFIGURE_CRYPTO_SESSION_INPUT, DecoderHandle, HANDLE) \
    row(D3D11_AUTHENTICATED_CONFIGURE_CRYPTO_SESSION_INPUT, CryptoSessionHandle, HANDLE) \
    row(D3D11_AUTHENTICATED_CONFIGURE_CRYPTO_SESSION_INPUT, DeviceHandle, HANDLE) \
    row(D3D11_AUTHENTICATED_CONFIGURE_INITIALIZE_INPUT, Parameters, D3D11_AUTHENTICATED_CONFIGURE_INPUT) \
    row(D3D11_AUTHENTICATED_CONFIGURE_INITIALIZE_INPUT, StartSequenceQuery, uint32_t) \
    row(D3D11_AUTHENTICATED_CONFIGURE_INITIALIZE_INPUT, StartSequenceConfigure, uint32_t) row(D3D11_AUTHENTICATED_CONFIGURE_INPUT, omac, D3D11_OMAC) \
    row(D3D11_AUTHENTICATED_CONFIGURE_INPUT, ConfigureType, GUID) row(D3D11_AUTHENTICATED_CONFIGURE_INPUT, hChannel, HANDLE) \
    row(D3D11_AUTHENTICATED_CONFIGURE_INPUT, SequenceNumber, uint32_t) row(D3D11_AUTHENTICATED_CONFIGURE_OUTPUT, omac, D3D11_OMAC) \
    row(D3D11_AUTHENTICATED_CONFIGURE_OUTPUT, ConfigureType, GUID) row(D3D11_AUTHENTICATED_CONFIGURE_OUTPUT, hChannel, HANDLE) \
    row(D3D11_AUTHENTICATED_CONFIGURE_OUTPUT, SequenceNumber, uint32_t) row(D3D11_AUTHENTICATED_CONFIGURE_OUTPUT, ReturnCode, HRESULT) \
    row(D3D11_AUTHENTICATED_CONFIGURE_PROTECTION_INPUT, Parameters, D3D11_AUTHENTICATED_CONFIGURE_INPUT) \
    row(D3D11_AUTHENTICATED_CONFIGURE_PROTECTION_INPUT, Protections, D3D11_AUTHENTICATED_PROTECTION_FLAGS) \
    row(D3D11_AUTHENTICATED_CONFIGURE_SHARED_RESOURCE_INPUT, Parameters, D3D11_AUTHENTICATED_CONFIGURE_INPUT) \
    row(D3D11_AUTHENTICATED_CONFIGURE_SHARED_RESOURCE_INPUT, ProcessType, D3D11_AUTHENTICATED_PROCESS_IDENTIFIER_TYPE) \
    row(D3D11_AUTHENTICATED_CONFIGURE_SHARED_RESOURCE_INPUT, ProcessHandle, HANDLE) \
    row(D3D11_AUTHENTICATED_CONFIGURE_SHARED_RESOURCE_INPUT, AllowAccess, BOOL) row(D3D11_AUTHENTICATED_PROTECTION_FLAGS, Value, uint32_t) \
    row(D3D11_AUTHENTICATED_QUERY_ACCESSIBILITY_ENCRYPTION_GUID_COUNT_OUTPUT, Output, D3D11_AUTHENTICATED_QUERY_OUTPUT) \
    row(D3D11_AUTHENTICATED_QUERY_ACCESSIBILITY_ENCRYPTION_GUID_COUNT_OUTPUT, EncryptionGuidCount, uint32_t) \
    row(D3D11_AUTHENTICATED_QUERY_ACCESSIBILITY_ENCRYPTION_GUID_INPUT, Input, D3D11_AUTHENTICATED_QUERY_INPUT) \
    row(D3D11_AUTHENTICATED_QUERY_ACCESSIBILITY_ENCRYPTION_GUID_INPUT, EncryptionGuidIndex, uint32_t) \
    row(D3D11_AUTHENTICATED_QUERY_ACCESSIBILITY_ENCRYPTION_GUID_OUTPUT, Output, D3D11_AUTHENTICATED_QUERY_OUTPUT) \
    row(D3D11_AUTHENTICATED_QUERY_ACCESSIBILITY_ENCRYPTION_GUID_OUTPUT, EncryptionGuidIndex, uint32_t) \
    row(D3D11_AUTHENTICATED_QUERY_ACCESSIBILITY_ENCRYPTION_GUID_OUTPUT, EncryptionGuid, GUID) \
    row(D3D11_AUTHENTICATED_QUERY_ACCESSIBILITY_OUTPUT, Output, D3D11_AUTHENTICATED_QUERY_OUTPUT) \
    row(D3D11_AUTHENTICATED_QUERY_ACCESSIBILITY_OUTPUT, BusType, D3D11_BUS_TYPE) \
    row(D3D11_AUTHENTICATED_QUERY_ACCESSIBILITY_OUTPUT, AccessibleInContiguousBlocks, BOOL) \
    row(D3D11_AUTHENTICATED_QUERY_ACCESSIBILITY_OUTPUT, AccessibleInNonContiguousBlocks, BOOL) \
    row(D3D11_AUTHENTICATED_QUERY_CHANNEL_TYPE_OUTPUT, Output, D3D11_AUTHENTICATED_QUERY_OUTPUT) \
    row(D3D11_AUTHENTICATED_QUERY_CHANNEL_TYPE_OUTPUT, ChannelType, D3D11_AUTHENTICATED_CHANNEL_TYPE) \
    row(D3D11_AUTHENTICATED_QUERY_CRYPTO_SESSION_INPUT, Input, D3D11_AUTHENTICATED_QUERY_INPUT) \
    row(D3D11_AUTHENTICATED_QUERY_CRYPTO_SESSION_INPUT, DecoderHandle, HANDLE) \
    row(D3D11_AUTHENTICATED_QUERY_CRYPTO_SESSION_OUTPUT, Output, D3D11_AUTHENTICATED_QUERY_OUTPUT) \
    row(D3D11_AUTHENTICATED_QUERY_CRYPTO_SESSION_OUTPUT, DecoderHandle, HANDLE) \
    row(D3D11_AUTHENTICATED_QUERY_CRYPTO_SESSION_OUTPUT, CryptoSessionHandle, HANDLE) \
    row(D3D11_AUTHENTICATED_QUERY_CRYPTO_SESSION_OUTPUT, DeviceHandle, HANDLE) \
    row(D3D11_AUTHENTICATED_QUERY_CURRENT_ACCESSIBILITY_ENCRYPTION_OUTPUT, Output, D3D11_AUTHENTICATED_QUERY_OUTPUT) \
    row(D3D11_AUTHENTICATED_QUERY_CURRENT_ACCESSIBILITY_ENCRYPTION_OUTPUT, EncryptionGuid, GUID) \
    row(D3D11_AUTHENTICATED_QUERY_DEVICE_HANDLE_OUTPUT, Output, D3D11_AUTHENTICATED_QUERY_OUTPUT) \
    row(D3D11_AUTHENTICATED_QUERY_DEVICE_HANDLE_OUTPUT, DeviceHandle, HANDLE) row(D3D11_AUTHENTICATED_QUERY_INPUT, QueryType, GUID) \
    row(D3D11_AUTHENTICATED_QUERY_INPUT, hChannel, HANDLE) row(D3D11_AUTHENTICATED_QUERY_INPUT, SequenceNumber, uint32_t) \
    row(D3D11_AUTHENTICATED_QUERY_OUTPUT, omac, D3D11_OMAC) row(D3D11_AUTHENTICATED_QUERY_OUTPUT, QueryType, GUID) \
    row(D3D11_AUTHENTICATED_QUERY_OUTPUT, hChannel, HANDLE) row(D3D11_AUTHENTICATED_QUERY_OUTPUT, SequenceNumber, uint32_t) \
    row(D3D11_AUTHENTICATED_QUERY_OUTPUT, ReturnCode, HRESULT) \
    row(D3D11_AUTHENTICATED_QUERY_OUTPUT_ID_COUNT_INPUT, Input, D3D11_AUTHENTICATED_QUERY_INPUT) \
    row(D3D11_AUTHENTICATED_QUERY_OUTPUT_ID_COUNT_INPUT, DeviceHandle, HANDLE) \
    row(D3D11_AUTHENTICATED_QUERY_OUTPUT_ID_COUNT_INPUT, CryptoSessionHandle, HANDLE) \
    row(D3D11_AUTHENTICATED_QUERY_OUTPUT_ID_COUNT_OUTPUT, Output, D3D11_AUTHENTICATED_QUERY_OUTPUT) \
    row(D3D11_AUTHENTICATED_QUERY_OUTPUT_ID_COUNT_OUTPUT, DeviceHandle, HANDLE) \
    row(D3D11_AUTHENTICATED_QUERY_OUTPUT_ID_COUNT_OUTPUT, CryptoSessionHandle, HANDLE) \
    row(D3D11_AUTHENTICATED_QUERY_OUTPUT_ID_COUNT_OUTPUT, OutputIDCount, uint32_t) \
    row(D3D11_AUTHENTICATED_QUERY_OUTPUT_ID_INPUT, Input, D3D11_AUTHENTICATED_QUERY_INPUT) \
    row(D3D11_AUTHENTICATED_QUERY_OUTPUT_ID_INPUT, DeviceHandle, HANDLE) row(D3D11_AUTHENTICATED_QUERY_OUTPUT_ID_INPUT, CryptoSessionHandle, HANDLE) \
    row(D3D11_AUTHENTICATED_QUERY_OUTPUT_ID_INPUT, OutputIDIndex, uint32_t) \
    row(D3D11_AUTHENTICATED_QUERY_OUTPUT_ID_OUTPUT, Output, D3D11_AUTHENTICATED_QUERY_OUTPUT) \
    row(D3D11_AUTHENTICATED_QUERY_OUTPUT_ID_OUTPUT, DeviceHandle, HANDLE) row(D3D11_AUTHENTICATED_QUERY_OUTPUT_ID_OUTPUT, CryptoSessionHandle, HANDLE) \
    row(D3D11_AUTHENTICATED_QUERY_OUTPUT_ID_OUTPUT, OutputIDIndex, uint32_t) row(D3D11_AUTHENTICATED_QUERY_OUTPUT_ID_OUTPUT, OutputID, uint64_t) \
    row(D3D11_AUTHENTICATED_QUERY_PROTECTION_OUTPUT, Output, D3D11_AUTHENTICATED_QUERY_OUTPUT) \
    row(D3D11_AUTHENTICATED_QUERY_PROTECTION_OUTPUT, ProtectionFlags, D3D11_AUTHENTICATED_PROTECTION_FLAGS) \
    row(D3D11_AUTHENTICATED_QUERY_RESTRICTED_SHARED_RESOURCE_PROCESS_COUNT_OUTPUT, Output, D3D11_AUTHENTICATED_QUERY_OUTPUT) \
    row(D3D11_AUTHENTICATED_QUERY_RESTRICTED_SHARED_RESOURCE_PROCESS_COUNT_OUTPUT, RestrictedSharedResourceProcessCount, uint32_t) \
    row(D3D11_AUTHENTICATED_QUERY_RESTRICTED_SHARED_RESOURCE_PROCESS_INPUT, Input, D3D11_AUTHENTICATED_QUERY_INPUT) \
    row(D3D11_AUTHENTICATED_QUERY_RESTRICTED_SHARED_RESOURCE_PROCESS_INPUT, ProcessIndex, uint32_t) \
    row(D3D11_AUTHENTICATED_QUERY_RESTRICTED_SHARED_RESOURCE_PROCESS_OUTPUT, Output, D3D11_AUTHENTICATED_QUERY_OUTPUT) \
    row(D3D11_AUTHENTICATED_QUERY_RESTRICTED_SHARED_RESOURCE_PROCESS_OUTPUT, ProcessIndex, uint32_t) \
    row(D3D11_AUTHENTICATED_QUERY_RESTRICTED_SHARED_RESOURCE_PROCESS_OUTPUT, ProcessIdentifier, D3D11_AUTHENTICATED_PROCESS_IDENTIFIER_TYPE) \
    row(D3D11_AUTHENTICATED_QUERY_RESTRICTED_SHARED_RESOURCE_PROCESS_OUTPUT, ProcessHandle, HANDLE) \
    row(D3D11_AUTHENTICATED_QUERY_UNRESTRICTED_PROTECTED_SHARED_RESOURCE_COUNT_OUTPUT, Output, D3D11_AUTHENTICATED_QUERY_OUTPUT) \
    row(D3D11_AUTHENTICATED_QUERY_UNRESTRICTED_PROTECTED_SHARED_RESOURCE_COUNT_OUTPUT, UnrestrictedProtectedSharedResourceCount, uint32_t) \
    row(D3D11_BLEND_DESC, AlphaToCoverageEnable, BOOL) row(D3D11_BLEND_DESC, IndependentBlendEnable, BOOL) \
    row(D3D11_BLEND_DESC, RenderTarget, D3D11_RENDER_TARGET_BLEND_DESC [8]) row(D3D11_BLEND_DESC1, AlphaToCoverageEnable, BOOL) \
    row(D3D11_BLEND_DESC1, IndependentBlendEnable, BOOL) row(D3D11_BLEND_DESC1, RenderTarget, D3D11_RENDER_TARGET_BLEND_DESC1 [8]) \
    row(D3D11_BOX, left, uint32_t) row(D3D11_BOX, top, uint32_t) row(D3D11_BOX, front, uint32_t) row(D3D11_BOX, right, uint32_t) \
    row(D3D11_BOX, bottom, uint32_t) row(D3D11_BOX, back, uint32_t) row(D3D11_BUFFEREX_SRV, FirstElement, uint32_t) \
    row(D3D11_BUFFEREX_SRV, NumElements, uint32_t) row(D3D11_BUFFEREX_SRV, Flags, uint32_t) row(D3D11_BUFFER_DESC, ByteWidth, uint32_t) \
    row(D3D11_BUFFER_DESC, Usage, D3D11_USAGE) row(D3D11_BUFFER_DESC, BindFlags, uint32_t) row(D3D11_BUFFER_DESC, CPUAccessFlags, uint32_t) \
    row(D3D11_BUFFER_DESC, MiscFlags, uint32_t) row(D3D11_BUFFER_DESC, StructureByteStride, uint32_t) row(D3D11_BUFFER_RTV, FirstElement, uint32_t) \
    row(D3D11_BUFFER_RTV, ElementOffset, uint32_t) row(D3D11_BUFFER_RTV, NumElements, uint32_t) row(D3D11_BUFFER_RTV, ElementWidth, uint32_t) \
    row(D3D11_BUFFER_SRV, FirstElement, uint32_t) row(D3D11_BUFFER_SRV, ElementOffset, uint32_t) row(D3D11_BUFFER_SRV, NumElements, uint32_t) \
    row(D3D11_BUFFER_SRV, ElementWidth, uint32_t) row(D3D11_BUFFER_UAV, FirstElement, uint32_t) row(D3D11_BUFFER_UAV, NumElements, uint32_t) \
    row(D3D11_BUFFER_UAV, Flags, uint32_t) row(D3D11_CLASS_INSTANCE_DESC, InstanceId, uint32_t) \
    row(D3D11_CLASS_INSTANCE_DESC, InstanceIndex, uint32_t) row(D3D11_CLASS_INSTANCE_DESC, TypeId, uint32_t) \
    row(D3D11_CLASS_INSTANCE_DESC, ConstantBuffer, uint32_t) row(D3D11_CLASS_INSTANCE_DESC, BaseConstantBufferOffset, uint32_t) \
    row(D3D11_CLASS_INSTANCE_DESC, BaseTexture, uint32_t) row(D3D11_CLASS_INSTANCE_DESC, BaseSampler, uint32_t) \
    row(D3D11_CLASS_INSTANCE_DESC, Created, BOOL) row(D3D11_COMPUTE_SHADER_TRACE_DESC, Invocation, uint64_t) \
    row(D3D11_COMPUTE_SHADER_TRACE_DESC, ThreadIDInGroup, uint32_t [3]) row(D3D11_COMPUTE_SHADER_TRACE_DESC, ThreadGroupID, uint32_t [3]) \
    row(D3D11_COUNTER_DESC, Counter, D3D11_COUNTER) row(D3D11_COUNTER_DESC, MiscFlags, uint32_t) \
    row(D3D11_COUNTER_INFO, LastDeviceDependentCounter, D3D11_COUNTER) row(D3D11_COUNTER_INFO, NumSimultaneousCounters, uint32_t) \
    row(D3D11_COUNTER_INFO, NumDetectableParallelUnits, uint8_t) row(D3D11_DEPTH_STENCILOP_DESC, StencilFailOp, D3D11_STENCIL_OP) \
    row(D3D11_DEPTH_STENCILOP_DESC, StencilDepthFailOp, D3D11_STENCIL_OP) row(D3D11_DEPTH_STENCILOP_DESC, StencilPassOp, D3D11_STENCIL_OP) \
    row(D3D11_DEPTH_STENCILOP_DESC, StencilFunc, D3D11_COMPARISON_FUNC) row(D3D11_DEPTH_STENCIL_DESC, DepthEnable, BOOL) \
    row(D3D11_DEPTH_STENCIL_DESC, DepthWriteMask, D3D11_DEPTH_WRITE_MASK) row(D3D11_DEPTH_STENCIL_DESC, DepthFunc, D3D11_COMPARISON_FUNC) \
    row(D3D11_DEPTH_STENCIL_DESC, StencilEnable, BOOL) row(D3D11_DEPTH_STENCIL_DESC, StencilReadMask, uint8_t) \
    row(D3D11_DEPTH_STENCIL_DESC, StencilWriteMask, uint8_t) row(D3D11_DEPTH_STENCIL_DESC, FrontFace, D3D11_DEPTH_STENCILOP_DESC) \
    row(D3D11_DEPTH_STENCIL_DESC, BackFace, D3D11_DEPTH_STENCILOP_DESC) row(D3D11_DEPTH_STENCIL_VIEW_DESC, Format, DXGI_FORMAT) \
    row(D3D11_DEPTH_STENCIL_VIEW_DESC, ViewDimension, D3D11_DSV_DIMENSION) row(D3D11_DEPTH_STENCIL_VIEW_DESC, Flags, uint32_t) \
    row(D3D11_DEPTH_STENCIL_VIEW_DESC, Texture1D, D3D11_TEX1D_DSV) row(D3D11_DEPTH_STENCIL_VIEW_DESC, Texture1DArray, D3D11_TEX1D_ARRAY_DSV) \
    row(D3D11_DEPTH_STENCIL_VIEW_DESC, Texture2D, D3D11_TEX2D_DSV) row(D3D11_DEPTH_STENCIL_VIEW_DESC, Texture2DArray, D3D11_TEX2D_ARRAY_DSV) \
    row(D3D11_DEPTH_STENCIL_VIEW_DESC, Texture2DMS, D3D11_TEX2DMS_DSV) row(D3D11_DEPTH_STENCIL_VIEW_DESC, Texture2DMSArray, D3D11_TEX2DMS_ARRAY_DSV) \
    row(D3D11_DOMAIN_SHADER_TRACE_DESC, Invocation, uint64_t) row(D3D11_DRAW_INDEXED_INSTANCED_INDIRECT_ARGS, IndexCountPerInstance, uint32_t) \
    row(D3D11_DRAW_INDEXED_INSTANCED_INDIRECT_ARGS, InstanceCount, uint32_t) \
    row(D3D11_DRAW_INDEXED_INSTANCED_INDIRECT_ARGS, StartIndexLocation, uint32_t) \
    row(D3D11_DRAW_INDEXED_INSTANCED_INDIRECT_ARGS, BaseVertexLocation, int32_t) \
    row(D3D11_DRAW_INDEXED_INSTANCED_INDIRECT_ARGS, StartInstanceLocation, uint32_t) \
    row(D3D11_DRAW_INSTANCED_INDIRECT_ARGS, VertexCountPerInstance, uint32_t) row(D3D11_DRAW_INSTANCED_INDIRECT_ARGS, InstanceCount, uint32_t) \
    row(D3D11_DRAW_INSTANCED_INDIRECT_ARGS, StartVertexLocation, uint32_t) row(D3D11_DRAW_INSTANCED_INDIRECT_ARGS, StartInstanceLocation, uint32_t) \
    row(D3D11_ENCRYPTED_BLOCK_INFO, NumEncryptedBytesAtBeginning, uint32_t) row(D3D11_ENCRYPTED_BLOCK_INFO, NumBytesInSkipPattern, uint32_t) \
    row(D3D11_ENCRYPTED_BLOCK_INFO, NumBytesInEncryptPattern, uint32_t) row(D3D11_FEATURE_DATA_ARCHITECTURE_INFO, TileBasedDeferredRenderer, BOOL) \
    row(D3D11_FEATURE_DATA_D3D10_X_HARDWARE_OPTIONS, ComputeShaders_Plus_RawAndStructuredBuffers_Via_Shader_4_x, BOOL) \
    row(D3D11_FEATURE_DATA_D3D11_OPTIONS, OutputMergerLogicOp, BOOL) row(D3D11_FEATURE_DATA_D3D11_OPTIONS, UAVOnlyRenderingForcedSampleCount, BOOL) \
    row(D3D11_FEATURE_DATA_D3D11_OPTIONS, DiscardAPIsSeenByDriver, BOOL) \
    row(D3D11_FEATURE_DATA_D3D11_OPTIONS, FlagsForUpdateAndCopySeenByDriver, BOOL) row(D3D11_FEATURE_DATA_D3D11_OPTIONS, ClearView, BOOL) \
    row(D3D11_FEATURE_DATA_D3D11_OPTIONS, CopyWithOverlap, BOOL) row(D3D11_FEATURE_DATA_D3D11_OPTIONS, ConstantBufferPartialUpdate, BOOL) \
    row(D3D11_FEATURE_DATA_D3D11_OPTIONS, ConstantBufferOffsetting, BOOL) \
    row(D3D11_FEATURE_DATA_D3D11_OPTIONS, MapNoOverwriteOnDynamicConstantBuffer, BOOL) \
    row(D3D11_FEATURE_DATA_D3D11_OPTIONS, MapNoOverwriteOnDynamicBufferSRV, BOOL) \
    row(D3D11_FEATURE_DATA_D3D11_OPTIONS, MultisampleRTVWithForcedSampleCountOne, BOOL) \
    row(D3D11_FEATURE_DATA_D3D11_OPTIONS, SAD4ShaderInstructions, BOOL) row(D3D11_FEATURE_DATA_D3D11_OPTIONS, ExtendedDoublesShaderInstructions, BOOL) \
    row(D3D11_FEATURE_DATA_D3D11_OPTIONS, ExtendedResourceSharing, BOOL) \
    row(D3D11_FEATURE_DATA_D3D11_OPTIONS1, TiledResourcesTier, D3D11_TILED_RESOURCES_TIER) \
    row(D3D11_FEATURE_DATA_D3D11_OPTIONS1, MinMaxFiltering, BOOL) row(D3D11_FEATURE_DATA_D3D11_OPTIONS1, ClearViewAlsoSupportsDepthOnlyFormats, BOOL) \
    row(D3D11_FEATURE_DATA_D3D11_OPTIONS1, MapOnDefaultBuffers, BOOL) row(D3D11_FEATURE_DATA_D3D11_OPTIONS2, PSSpecifiedStencilRefSupported, BOOL) \
    row(D3D11_FEATURE_DATA_D3D11_OPTIONS2, TypedUAVLoadAdditionalFormats, BOOL) row(D3D11_FEATURE_DATA_D3D11_OPTIONS2, ROVsSupported, BOOL) \
    row(D3D11_FEATURE_DATA_D3D11_OPTIONS2, ConservativeRasterizationTier, D3D11_CONSERVATIVE_RASTERIZATION_TIER) \
    row(D3D11_FEATURE_DATA_D3D11_OPTIONS2, TiledResourcesTier, D3D11_TILED_RESOURCES_TIER) \
    row(D3D11_FEATURE_DATA_D3D11_OPTIONS2, MapOnDefaultTextures, BOOL) row(D3D11_FEATURE_DATA_D3D11_OPTIONS2, StandardSwizzle, BOOL) \
    row(D3D11_FEATURE_DATA_D3D11_OPTIONS2, UnifiedMemoryArchitecture, BOOL) \
    row(D3D11_FEATURE_DATA_D3D11_OPTIONS3, VPAndRTArrayIndexFromAnyShaderFeedingRasterizer, BOOL) \
    row(D3D11_FEATURE_DATA_D3D11_OPTIONS4, ExtendedNV12SharedTextureSupported, BOOL) \
    row(D3D11_FEATURE_DATA_D3D11_OPTIONS5, SharedResourceTier, D3D11_SHARED_RESOURCE_TIER) \
    row(D3D11_FEATURE_DATA_D3D9_OPTIONS, FullNonPow2TextureSupport, BOOL) row(D3D11_FEATURE_DATA_D3D9_OPTIONS1, FullNonPow2TextureSupported, BOOL) \
    row(D3D11_FEATURE_DATA_D3D9_OPTIONS1, DepthAsTextureWithLessEqualComparisonFilterSupported, BOOL) \
    row(D3D11_FEATURE_DATA_D3D9_OPTIONS1, SimpleInstancingSupported, BOOL) \
    row(D3D11_FEATURE_DATA_D3D9_OPTIONS1, TextureCubeFaceRenderTargetWithNonCubeDepthStencilSupported, BOOL) \
    row(D3D11_FEATURE_DATA_D3D9_SHADOW_SUPPORT, SupportsDepthAsTextureWithLessEqualComparisonFilter, BOOL) \
    row(D3D11_FEATURE_DATA_D3D9_SIMPLE_INSTANCING_SUPPORT, SimpleInstancingSupported, BOOL) \
    row(D3D11_FEATURE_DATA_DISPLAYABLE, DisplayableTexture, BOOL) row(D3D11_FEATURE_DATA_DISPLAYABLE, SharedResourceTier, D3D11_SHARED_RESOURCE_TIER) \
    row(D3D11_FEATURE_DATA_DOUBLES, DoublePrecisionFloatShaderOps, BOOL) row(D3D11_FEATURE_DATA_FORMAT_SUPPORT, InFormat, DXGI_FORMAT) \
    row(D3D11_FEATURE_DATA_FORMAT_SUPPORT, OutFormatSupport, uint32_t) row(D3D11_FEATURE_DATA_FORMAT_SUPPORT2, InFormat, DXGI_FORMAT) \
    row(D3D11_FEATURE_DATA_FORMAT_SUPPORT2, OutFormatSupport2, uint32_t) \
    row(D3D11_FEATURE_DATA_GPU_VIRTUAL_ADDRESS_SUPPORT, MaxGPUVirtualAddressBitsPerResource, uint32_t) \
    row(D3D11_FEATURE_DATA_GPU_VIRTUAL_ADDRESS_SUPPORT, MaxGPUVirtualAddressBitsPerProcess, uint32_t) \
    row(D3D11_FEATURE_DATA_MARKER_SUPPORT, Profile, BOOL) row(D3D11_FEATURE_DATA_SHADER_CACHE, SupportFlags, uint32_t) \
    row(D3D11_FEATURE_DATA_SHADER_MIN_PRECISION_SUPPORT, PixelShaderMinPrecision, uint32_t) \
    row(D3D11_FEATURE_DATA_SHADER_MIN_PRECISION_SUPPORT, AllOtherShaderStagesMinPrecision, uint32_t) \
    row(D3D11_FEATURE_DATA_THREADING, DriverConcurrentCreates, BOOL) row(D3D11_FEATURE_DATA_THREADING, DriverCommandLists, BOOL) \
    row(D3D11_FEATURE_DATA_VIDEO_DECODER_HISTOGRAM, DecoderDesc, D3D11_VIDEO_DECODER_DESC) \
    row(D3D11_FEATURE_DATA_VIDEO_DECODER_HISTOGRAM, Components, D3D11_VIDEO_DECODER_HISTOGRAM_COMPONENT_FLAGS) \
    row(D3D11_FEATURE_DATA_VIDEO_DECODER_HISTOGRAM, BinCount, uint32_t) row(D3D11_FEATURE_DATA_VIDEO_DECODER_HISTOGRAM, CounterBitDepth, uint32_t) \
    row(D3D11_FUNCTION_DESC, Version, uint32_t) row(D3D11_FUNCTION_DESC, Creator, PSTR) row(D3D11_FUNCTION_DESC, Flags, uint32_t) \
    row(D3D11_FUNCTION_DESC, ConstantBuffers, uint32_t) row(D3D11_FUNCTION_DESC, BoundResources, uint32_t) \
    row(D3D11_FUNCTION_DESC, InstructionCount, uint32_t) row(D3D11_FUNCTION_DESC, TempRegisterCount, uint32_t) \
    row(D3D11_FUNCTION_DESC, TempArrayCount, uint32_t) row(D3D11_FUNCTION_DESC, DefCount, uint32_t) row(D3D11_FUNCTION_DESC, DclCount, uint32_t) \
    row(D3D11_FUNCTION_DESC, TextureNormalInstructions, uint32_t) row(D3D11_FUNCTION_DESC, TextureLoadInstructions, uint32_t) \
    row(D3D11_FUNCTION_DESC, TextureCompInstructions, uint32_t) row(D3D11_FUNCTION_DESC, TextureBiasInstructions, uint32_t) \
    row(D3D11_FUNCTION_DESC, TextureGradientInstructions, uint32_t) row(D3D11_FUNCTION_DESC, FloatInstructionCount, uint32_t) \
    row(D3D11_FUNCTION_DESC, IntInstructionCount, uint32_t) row(D3D11_FUNCTION_DESC, UintInstructionCount, uint32_t) \
    row(D3D11_FUNCTION_DESC, StaticFlowControlCount, uint32_t) row(D3D11_FUNCTION_DESC, DynamicFlowControlCount, uint32_t) \
    row(D3D11_FUNCTION_DESC, MacroInstructionCount, uint32_t) row(D3D11_FUNCTION_DESC, ArrayInstructionCount, uint32_t) \
    row(D3D11_FUNCTION_DESC, MovInstructionCount, uint32_t) row(D3D11_FUNCTION_DESC, MovcInstructionCount, uint32_t) \
    row(D3D11_FUNCTION_DESC, ConversionInstructionCount, uint32_t) row(D3D11_FUNCTION_DESC, BitwiseInstructionCount, uint32_t) \
    row(D3D11_FUNCTION_DESC, MinFeatureLevel, D3D_FEATURE_LEVEL) row(D3D11_FUNCTION_DESC, RequiredFeatureFlags, uint64_t) \
    row(D3D11_FUNCTION_DESC, Name, PSTR) row(D3D11_FUNCTION_DESC, FunctionParameterCount, int32_t) row(D3D11_FUNCTION_DESC, HasReturn, BOOL) \
    row(D3D11_FUNCTION_DESC, Has10Level9VertexShader, BOOL) row(D3D11_FUNCTION_DESC, Has10Level9PixelShader, BOOL) \
    row(D3D11_GEOMETRY_SHADER_TRACE_DESC, Invocation, uint64_t) row(D3D11_HULL_SHADER_TRACE_DESC, Invocation, uint64_t) \
    row(D3D11_INFO_QUEUE_FILTER, AllowList, D3D11_INFO_QUEUE_FILTER_DESC) row(D3D11_INFO_QUEUE_FILTER, DenyList, D3D11_INFO_QUEUE_FILTER_DESC) \
    row(D3D11_INFO_QUEUE_FILTER_DESC, NumCategories, uint32_t) row(D3D11_INFO_QUEUE_FILTER_DESC, pCategoryList, D3D11_MESSAGE_CATEGORY *) \
    row(D3D11_INFO_QUEUE_FILTER_DESC, NumSeverities, uint32_t) row(D3D11_INFO_QUEUE_FILTER_DESC, pSeverityList, D3D11_MESSAGE_SEVERITY *) \
    row(D3D11_INFO_QUEUE_FILTER_DESC, NumIDs, uint32_t) row(D3D11_INFO_QUEUE_FILTER_DESC, pIDList, D3D11_MESSAGE_ID *) \
    row(D3D11_INPUT_ELEMENT_DESC, SemanticName, PSTR) row(D3D11_INPUT_ELEMENT_DESC, SemanticIndex, uint32_t) \
    row(D3D11_INPUT_ELEMENT_DESC, Format, DXGI_FORMAT) row(D3D11_INPUT_ELEMENT_DESC, InputSlot, uint32_t) \
    row(D3D11_INPUT_ELEMENT_DESC, AlignedByteOffset, uint32_t) row(D3D11_INPUT_ELEMENT_DESC, InputSlotClass, D3D11_INPUT_CLASSIFICATION) \
    row(D3D11_INPUT_ELEMENT_DESC, InstanceDataStepRate, uint32_t) row(D3D11_KEY_EXCHANGE_HW_PROTECTION_DATA, HWProtectionFunctionID, uint32_t) \
    row(D3D11_KEY_EXCHANGE_HW_PROTECTION_DATA, pInputData, D3D11_KEY_EXCHANGE_HW_PROTECTION_INPUT_DATA *) \
    row(D3D11_KEY_EXCHANGE_HW_PROTECTION_DATA, pOutputData, D3D11_KEY_EXCHANGE_HW_PROTECTION_OUTPUT_DATA *) \
    row(D3D11_KEY_EXCHANGE_HW_PROTECTION_DATA, Status, HRESULT) row(D3D11_KEY_EXCHANGE_HW_PROTECTION_INPUT_DATA, PrivateDataSize, uint32_t) \
    row(D3D11_KEY_EXCHANGE_HW_PROTECTION_INPUT_DATA, HWProtectionDataSize, uint32_t) \
    row(D3D11_KEY_EXCHANGE_HW_PROTECTION_INPUT_DATA, pbInput, uint8_t [4]) \
    row(D3D11_KEY_EXCHANGE_HW_PROTECTION_OUTPUT_DATA, PrivateDataSize, uint32_t) \
    row(D3D11_KEY_EXCHANGE_HW_PROTECTION_OUTPUT_DATA, MaxHWProtectionDataSize, uint32_t) \
    row(D3D11_KEY_EXCHANGE_HW_PROTECTION_OUTPUT_DATA, HWProtectionDataSize, uint32_t) \
    row(D3D11_KEY_EXCHANGE_HW_PROTECTION_OUTPUT_DATA, TransportTime, uint64_t) \
    row(D3D11_KEY_EXCHANGE_HW_PROTECTION_OUTPUT_DATA, ExecutionTime, uint64_t) \
    row(D3D11_KEY_EXCHANGE_HW_PROTECTION_OUTPUT_DATA, pbOutput, uint8_t [4]) row(D3D11_LIBRARY_DESC, Creator, PSTR) \
    row(D3D11_LIBRARY_DESC, Flags, uint32_t) row(D3D11_LIBRARY_DESC, FunctionCount, uint32_t) row(D3D11_MAPPED_SUBRESOURCE, pData, void *) \
    row(D3D11_MAPPED_SUBRESOURCE, RowPitch, uint32_t) row(D3D11_MAPPED_SUBRESOURCE, DepthPitch, uint32_t) \
    row(D3D11_MESSAGE, Category, D3D11_MESSAGE_CATEGORY) row(D3D11_MESSAGE, Severity, D3D11_MESSAGE_SEVERITY) row(D3D11_MESSAGE, ID, D3D11_MESSAGE_ID) \
    row(D3D11_MESSAGE, pDescription, uint8_t *) row(D3D11_MESSAGE, DescriptionByteLength, uintptr_t) row(D3D11_OMAC, Omac, uint8_t [16]) \
    row(D3D11_PACKED_MIP_DESC, NumStandardMips, uint8_t) row(D3D11_PACKED_MIP_DESC, NumPackedMips, uint8_t) \
    row(D3D11_PACKED_MIP_DESC, NumTilesForPackedMips, uint32_t) row(D3D11_PACKED_MIP_DESC, StartTileIndexInOverallResource, uint32_t) \
    row(D3D11_PARAMETER_DESC, Name, PSTR) row(D3D11_PARAMETER_DESC, SemanticName, PSTR) row(D3D11_PARAMETER_DESC, Type, D3D_SHADER_VARIABLE_TYPE) \
    row(D3D11_PARAMETER_DESC, Class, D3D_SHADER_VARIABLE_CLASS) row(D3D11_PARAMETER_DESC, Rows, uint32_t) row(D3D11_PARAMETER_DESC, Columns, uint32_t) \
    row(D3D11_PARAMETER_DESC, InterpolationMode, D3D_INTERPOLATION_MODE) row(D3D11_PARAMETER_DESC, Flags, D3D_PARAMETER_FLAGS) \
    row(D3D11_PARAMETER_DESC, FirstInRegister, uint32_t) row(D3D11_PARAMETER_DESC, FirstInComponent, uint32_t) \
    row(D3D11_PARAMETER_DESC, FirstOutRegister, uint32_t) row(D3D11_PARAMETER_DESC, FirstOutComponent, uint32_t) \
    row(D3D11_PIXEL_SHADER_TRACE_DESC, Invocation, uint64_t) row(D3D11_PIXEL_SHADER_TRACE_DESC, X, int32_t) \
    row(D3D11_PIXEL_SHADER_TRACE_DESC, Y, int32_t) row(D3D11_PIXEL_SHADER_TRACE_DESC, SampleMask, uint64_t) \
    row(D3D11_QUERY_DATA_PIPELINE_STATISTICS, IAVertices, uint64_t) row(D3D11_QUERY_DATA_PIPELINE_STATISTICS, IAPrimitives, uint64_t) \
    row(D3D11_QUERY_DATA_PIPELINE_STATISTICS, VSInvocations, uint64_t) row(D3D11_QUERY_DATA_PIPELINE_STATISTICS, GSInvocations, uint64_t) \
    row(D3D11_QUERY_DATA_PIPELINE_STATISTICS, GSPrimitives, uint64_t) row(D3D11_QUERY_DATA_PIPELINE_STATISTICS, CInvocations, uint64_t) \
    row(D3D11_QUERY_DATA_PIPELINE_STATISTICS, CPrimitives, uint64_t) row(D3D11_QUERY_DATA_PIPELINE_STATISTICS, PSInvocations, uint64_t) \
    row(D3D11_QUERY_DATA_PIPELINE_STATISTICS, HSInvocations, uint64_t) row(D3D11_QUERY_DATA_PIPELINE_STATISTICS, DSInvocations, uint64_t) \
    row(D3D11_QUERY_DATA_PIPELINE_STATISTICS, CSInvocations, uint64_t) row(D3D11_QUERY_DATA_SO_STATISTICS, NumPrimitivesWritten, uint64_t) \
    row(D3D11_QUERY_DATA_SO_STATISTICS, PrimitivesStorageNeeded, uint64_t) row(D3D11_QUERY_DATA_TIMESTAMP_DISJOINT, Frequency, uint64_t) \
    row(D3D11_QUERY_DATA_TIMESTAMP_DISJOINT, Disjoint, BOOL) row(D3D11_QUERY_DESC, Query, D3D11_QUERY) row(D3D11_QUERY_DESC, MiscFlags, uint32_t) \
    row(D3D11_QUERY_DESC1, Query, D3D11_QUERY) row(D3D11_QUERY_DESC1, MiscFlags, uint32_t) row(D3D11_QUERY_DESC1, ContextType, D3D11_CONTEXT_TYPE) \
    row(D3D11_RASTERIZER_DESC, FillMode, D3D11_FILL_MODE) row(D3D11_RASTERIZER_DESC, CullMode, D3D11_CULL_MODE) \
    row(D3D11_RASTERIZER_DESC, FrontCounterClockwise, BOOL) row(D3D11_RASTERIZER_DESC, DepthBias, int32_t) \
    row(D3D11_RASTERIZER_DESC, DepthBiasClamp, float) row(D3D11_RASTERIZER_DESC, SlopeScaledDepthBias, float) \
    row(D3D11_RASTERIZER_DESC, DepthClipEnable, BOOL) row(D3D11_RASTERIZER_DESC, ScissorEnable, BOOL) \
    row(D3D11_RASTERIZER_DESC, MultisampleEnable, BOOL) row(D3D11_RASTERIZER_DESC, AntialiasedLineEnable, BOOL) \
    row(D3D11_RASTERIZER_DESC1, FillMode, D3D11_FILL_MODE) row(D3D11_RASTERIZER_DESC1, CullMode, D3D11_CULL_MODE) \
    row(D3D11_RASTERIZER_DESC1, FrontCounterClockwise, BOOL) row(D3D11_RASTERIZER_DESC1, DepthBias, int32_t) \
    row(D3D11_RASTERIZER_DESC1, DepthBiasClamp, float) row(D3D11_RASTERIZER_DESC1, SlopeScaledDepthBias, float) \
    row(D3D11_RASTERIZER_DESC1, DepthClipEnable, BOOL) row(D3D11_RASTERIZER_DESC1, ScissorEnable, BOOL) \
    row(D3D11_RASTERIZER_DESC1, MultisampleEnable, BOOL) row(D3D11_RASTERIZER_DESC1, AntialiasedLineEnable, BOOL) \
    row(D3D11_RASTERIZER_DESC1, ForcedSampleCount, uint32_t) row(D3D11_RASTERIZER_DESC2, FillMode, D3D11_FILL_MODE) \
    row(D3D11_RASTERIZER_DESC2, CullMode, D3D11_CULL_MODE) row(D3D11_RASTERIZER_DESC2, FrontCounterClockwise, BOOL) \
    row(D3D11_RASTERIZER_DESC2, DepthBias, int32_t) row(D3D11_RASTERIZER_DESC2, DepthBiasClamp, float) \
    row(D3D11_RASTERIZER_DESC2, SlopeScaledDepthBias, float) row(D3D11_RASTERIZER_DESC2, DepthClipEnable, BOOL) \
    row(D3D11_RASTERIZER_DESC2, ScissorEnable, BOOL) row(D3D11_RASTERIZER_DESC2, MultisampleEnable, BOOL) \
    row(D3D11_RASTERIZER_DESC2, AntialiasedLineEnable, BOOL) row(D3D11_RASTERIZER_DESC2, ForcedSampleCount, uint32_t) \
    row(D3D11_RASTERIZER_DESC2, ConservativeRaster, D3D11_CONSERVATIVE_RASTERIZATION_MODE) row(D3D11_RENDER_TARGET_BLEND_DESC, BlendEnable, BOOL) \
    row(D3D11_RENDER_TARGET_BLEND_DESC, SrcBlend, D3D11_BLEND) row(D3D11_RENDER_TARGET_BLEND_DESC, DestBlend, D3D11_BLEND) \
    row(D3D11_RENDER_TARGET_BLEND_DESC, BlendOp, D3D11_BLEND_OP) row(D3D11_RENDER_TARGET_BLEND_DESC, SrcBlendAlpha, D3D11_BLEND) \
    row(D3D11_RENDER_TARGET_BLEND_DESC, DestBlendAlpha, D3D11_BLEND) row(D3D11_RENDER_TARGET_BLEND_DESC, BlendOpAlpha, D3D11_BLEND_OP) \
    row(D3D11_RENDER_TARGET_BLEND_DESC, RenderTargetWriteMask, uint8_t) row(D3D11_RENDER_TARGET_BLEND_DESC1, BlendEnable, BOOL) \
    row(D3D11_RENDER_TARGET_BLEND_DESC1, LogicOpEnable, BOOL) row(D3D11_RENDER_TARGET_BLEND_DESC1, SrcBlend, D3D11_BLEND) \
    row(D3D11_RENDER_TARGET_BLEND_DESC1, DestBlend, D3D11_BLEND) row(D3D11_RENDER_TARGET_BLEND_DESC1, BlendOp, D3D11_BLEND_OP) \
    row(D3D11_RENDER_TARGET_BLEND_DESC1, SrcBlendAlpha, D3D11_BLEND) row(D3D11_RENDER_TARGET_BLEND_DESC1, DestBlendAlpha, D3D11_BLEND) \
    row(D3D11_RENDER_TARGET_BLEND_DESC1, BlendOpAlpha, D3D11_BLEND_OP) row(D3D11_RENDER_TARGET_BLEND_DESC1, LogicOp, D3D11_LOGIC_OP) \
    row(D3D11_RENDER_TARGET_BLEND_DESC1, RenderTargetWriteMask, uint8_t) row(D3D11_RENDER_TARGET_VIEW_DESC, Format, DXGI_FORMAT) \
    row(D3D11_RENDER_TARGET_VIEW_DESC, ViewDimension, D3D11_RTV_DIMENSION) row(D3D11_RENDER_TARGET_VIEW_DESC, Buffer, D3D11_BUFFER_RTV) \
    row(D3D11_RENDER_TARGET_VIEW_DESC, Texture1D, D3D11_TEX1D_RTV) row(D3D11_RENDER_TARGET_VIEW_DESC, Texture1DArray, D3D11_TEX1D_ARRAY_RTV) \
    row(D3D11_RENDER_TARGET_VIEW_DESC, Texture2D, D3D11_TEX2D_RTV) row(D3D11_RENDER_TARGET_VIEW_DESC, Texture2DArray, D3D11_TEX2D_ARRAY_RTV) \
    row(D3D11_RENDER_TARGET_VIEW_DESC, Texture2DMS, D3D11_TEX2DMS_RTV) row(D3D11_RENDER_TARGET_VIEW_DESC, Texture2DMSArray, D3D11_TEX2DMS_ARRAY_RTV) \
    row(D3D11_RENDER_TARGET_VIEW_DESC, Texture3D, D3D11_TEX3D_RTV) row(D3D11_RENDER_TARGET_VIEW_DESC1, Format, DXGI_FORMAT) \
    row(D3D11_RENDER_TARGET_VIEW_DESC1, ViewDimension, D3D11_RTV_DIMENSION) row(D3D11_RENDER_TARGET_VIEW_DESC1, Buffer, D3D11_BUFFER_RTV) \
    row(D3D11_RENDER_TARGET_VIEW_DESC1, Texture1D, D3D11_TEX1D_RTV) row(D3D11_RENDER_TARGET_VIEW_DESC1, Texture1DArray, D3D11_TEX1D_ARRAY_RTV) \
    row(D3D11_RENDER_TARGET_VIEW_DESC1, Texture2D, D3D11_TEX2D_RTV1) row(D3D11_RENDER_TARGET_VIEW_DESC1, Texture2DArray, D3D11_TEX2D_ARRAY_RTV1) \
    row(D3D11_RENDER_TARGET_VIEW_DESC1, Texture2DMS, D3D11_TEX2DMS_RTV) row(D3D11_RENDER_TARGET_VIEW_DESC1, Texture2DMSArray, D3D11_TEX2DMS_ARRAY_RTV) \
    row(D3D11_RENDER_TARGET_VIEW_DESC1, Texture3D, D3D11_TEX3D_RTV) row(D3D11_SAMPLER_DESC, Filter, D3D11_FILTER) \
    row(D3D11_SAMPLER_DESC, AddressU, D3D11_TEXTURE_ADDRESS_MODE) row(D3D11_SAMPLER_DESC, AddressV, D3D11_TEXTURE_ADDRESS_MODE) \
    row(D3D11_SAMPLER_DESC, AddressW, D3D11_TEXTURE_ADDRESS_MODE) row(D3D11_SAMPLER_DESC, MipLODBias, float) \
    row(D3D11_SAMPLER_DESC, MaxAnisotropy, uint32_t) row(D3D11_SAMPLER_DESC, ComparisonFunc, D3D11_COMPARISON_FUNC) \
    row(D3D11_SAMPLER_DESC, BorderColor, float [4]) row(D3D11_SAMPLER_DESC, MinLOD, float) row(D3D11_SAMPLER_DESC, MaxLOD, float) \
    row(D3D11_SHADER_BUFFER_DESC, Name, PSTR) row(D3D11_SHADER_BUFFER_DESC, Type, D3D_CBUFFER_TYPE) row(D3D11_SHADER_BUFFER_DESC, Variables, uint32_t) \
    row(D3D11_SHADER_BUFFER_DESC, Size, uint32_t) row(D3D11_SHADER_BUFFER_DESC, uFlags, uint32_t) row(D3D11_SHADER_DESC, Version, uint32_t) \
    row(D3D11_SHADER_DESC, Creator, PSTR) row(D3D11_SHADER_DESC, Flags, uint32_t) row(D3D11_SHADER_DESC, ConstantBuffers, uint32_t) \
    row(D3D11_SHADER_DESC, BoundResources, uint32_t) row(D3D11_SHADER_DESC, InputParameters, uint32_t) \
    row(D3D11_SHADER_DESC, OutputParameters, uint32_t) row(D3D11_SHADER_DESC, InstructionCount, uint32_t) \
    row(D3D11_SHADER_DESC, TempRegisterCount, uint32_t) row(D3D11_SHADER_DESC, TempArrayCount, uint32_t) row(D3D11_SHADER_DESC, DefCount, uint32_t) \
    row(D3D11_SHADER_DESC, DclCount, uint32_t) row(D3D11_SHADER_DESC, TextureNormalInstructions, uint32_t) \
    row(D3D11_SHADER_DESC, TextureLoadInstructions, uint32_t) row(D3D11_SHADER_DESC, TextureCompInstructions, uint32_t) \
    row(D3D11_SHADER_DESC, TextureBiasInstructions, uint32_t) row(D3D11_SHADER_DESC, TextureGradientInstructions, uint32_t) \
    row(D3D11_SHADER_DESC, FloatInstructionCount, uint32_t) row(D3D11_SHADER_DESC, IntInstructionCount, uint32_t) \
    row(D3D11_SHADER_DESC, UintInstructionCount, uint32_t) row(D3D11_SHADER_DESC, StaticFlowControlCount, uint32_t) \
    row(D3D11_SHADER_DESC, DynamicFlowControlCount, uint32_t) row(D3D11_SHADER_DESC, MacroInstructionCount, uint32_t) \
    row(D3D11_SHADER_DESC, ArrayInstructionCount, uint32_t) row(D3D11_SHADER_DESC, CutInstructionCount, uint32_t) \
    row(D3D11_SHADER_DESC, EmitInstructionCount, uint32_t) row(D3D11_SHADER_DESC, GSOutputTopology, D3D_PRIMITIVE_TOPOLOGY) \
    row(D3D11_SHADER_DESC, GSMaxOutputVertexCount, uint32_t) row(D3D11_SHADER_DESC, InputPrimitive, D3D_PRIMITIVE) \
    row(D3D11_SHADER_DESC, PatchConstantParameters, uint32_t) row(D3D11_SHADER_DESC, cGSInstanceCount, uint32_t) \
    row(D3D11_SHADER_DESC, cControlPoints, uint32_t) row(D3D11_SHADER_DESC, HSOutputPrimitive, D3D_TESSELLATOR_OUTPUT_PRIMITIVE) \
    row(D3D11_SHADER_DESC, HSPartitioning, D3D_TESSELLATOR_PARTITIONING) row(D3D11_SHADER_DESC, TessellatorDomain, D3D_TESSELLATOR_DOMAIN) \
    row(D3D11_SHADER_DESC, cBarrierInstructions, uint32_t) row(D3D11_SHADER_DESC, cInterlockedInstructions, uint32_t) \
    row(D3D11_SHADER_DESC, cTextureStoreInstructions, uint32_t) row(D3D11_SHADER_INPUT_BIND_DESC, Name, PSTR) \
    row(D3D11_SHADER_INPUT_BIND_DESC, Type, D3D_SHADER_INPUT_TYPE) row(D3D11_SHADER_INPUT_BIND_DESC, BindPoint, uint32_t) \
    row(D3D11_SHADER_INPUT_BIND_DESC, BindCount, uint32_t) row(D3D11_SHADER_INPUT_BIND_DESC, uFlags, uint32_t) \
    row(D3D11_SHADER_INPUT_BIND_DESC, ReturnType, D3D_RESOURCE_RETURN_TYPE) row(D3D11_SHADER_INPUT_BIND_DESC, Dimension, D3D_SRV_DIMENSION) \
    row(D3D11_SHADER_INPUT_BIND_DESC, NumSamples, uint32_t) row(D3D11_SHADER_RESOURCE_VIEW_DESC, Format, DXGI_FORMAT) \
    row(D3D11_SHADER_RESOURCE_VIEW_DESC, ViewDimension, D3D_SRV_DIMENSION) row(D3D11_SHADER_RESOURCE_VIEW_DESC, Buffer, D3D11_BUFFER_SRV) \
    row(D3D11_SHADER_RESOURCE_VIEW_DESC, Texture1D, D3D11_TEX1D_SRV) row(D3D11_SHADER_RESOURCE_VIEW_DESC, Texture1DArray, D3D11_TEX1D_ARRAY_SRV) \
    row(D3D11_SHADER_RESOURCE_VIEW_DESC, Texture2D, D3D11_TEX2D_SRV) row(D3D11_SHADER_RESOURCE_VIEW_DESC, Texture2DArray, D3D11_TEX2D_ARRAY_SRV) \
    row(D3D11_SHADER_RESOURCE_VIEW_DESC, Texture2DMS, D3D11_TEX2DMS_SRV) \
    row(D3D11_SHADER_RESOURCE_VIEW_DESC, Texture2DMSArray, D3D11_TEX2DMS_ARRAY_SRV) row(D3D11_SHADER_RESOURCE_VIEW_DESC, Texture3D, D3D11_TEX3D_SRV) \
    row(D3D11_SHADER_RESOURCE_VIEW_DESC, TextureCube, D3D11_TEXCUBE_SRV) \
    row(D3D11_SHADER_RESOURCE_VIEW_DESC, TextureCubeArray, D3D11_TEXCUBE_ARRAY_SRV) row(D3D11_SHADER_RESOURCE_VIEW_DESC, BufferEx, D3D11_BUFFEREX_SRV) \
    row(D3D11_SHADER_RESOURCE_VIEW_DESC1, Format, DXGI_FORMAT) row(D3D11_SHADER_RESOURCE_VIEW_DESC1, ViewDimension, D3D_SRV_DIMENSION) \
    row(D3D11_SHADER_RESOURCE_VIEW_DESC1, Buffer, D3D11_BUFFER_SRV) row(D3D11_SHADER_RESOURCE_VIEW_DESC1, Texture1D, D3D11_TEX1D_SRV) \
    row(D3D11_SHADER_RESOURCE_VIEW_DESC1, Texture1DArray, D3D11_TEX1D_ARRAY_SRV) row(D3D11_SHADER_RESOURCE_VIEW_DESC1, Texture2D, D3D11_TEX2D_SRV1) \
    row(D3D11_SHADER_RESOURCE_VIEW_DESC1, Texture2DArray, D3D11_TEX2D_ARRAY_SRV1) \
    row(D3D11_SHADER_RESOURCE_VIEW_DESC1, Texture2DMS, D3D11_TEX2DMS_SRV) \
    row(D3D11_SHADER_RESOURCE_VIEW_DESC1, Texture2DMSArray, D3D11_TEX2DMS_ARRAY_SRV) row(D3D11_SHADER_RESOURCE_VIEW_DESC1, Texture3D, D3D11_TEX3D_SRV) \
    row(D3D11_SHADER_RESOURCE_VIEW_DESC1, TextureCube, D3D11_TEXCUBE_SRV) \
    row(D3D11_SHADER_RESOURCE_VIEW_DESC1, TextureCubeArray, D3D11_TEXCUBE_ARRAY_SRV) \
    row(D3D11_SHADER_RESOURCE_VIEW_DESC1, BufferEx, D3D11_BUFFEREX_SRV) row(D3D11_SHADER_TRACE_DESC, Type, D3D11_SHADER_TYPE) \
    row(D3D11_SHADER_TRACE_DESC, Flags, uint32_t) row(D3D11_SHADER_TRACE_DESC, VertexShaderTraceDesc, D3D11_VERTEX_SHADER_TRACE_DESC) \
    row(D3D11_SHADER_TRACE_DESC, HullShaderTraceDesc, D3D11_HULL_SHADER_TRACE_DESC) \
    row(D3D11_SHADER_TRACE_DESC, DomainShaderTraceDesc, D3D11_DOMAIN_SHADER_TRACE_DESC) \
    row(D3D11_SHADER_TRACE_DESC, GeometryShaderTraceDesc, D3D11_GEOMETRY_SHADER_TRACE_DESC) \
    row(D3D11_SHADER_TRACE_DESC, PixelShaderTraceDesc, D3D11_PIXEL_SHADER_TRACE_DESC) \
    row(D3D11_SHADER_TRACE_DESC, ComputeShaderTraceDesc, D3D11_COMPUTE_SHADER_TRACE_DESC) \
    row(D3D11_SHADER_TYPE_DESC, Class, D3D_SHADER_VARIABLE_CLASS) row(D3D11_SHADER_TYPE_DESC, Type, D3D_SHADER_VARIABLE_TYPE) \
    row(D3D11_SHADER_TYPE_DESC, Rows, uint32_t) row(D3D11_SHADER_TYPE_DESC, Columns, uint32_t) row(D3D11_SHADER_TYPE_DESC, Elements, uint32_t) \
    row(D3D11_SHADER_TYPE_DESC, Members, uint32_t) row(D3D11_SHADER_TYPE_DESC, Offset, uint32_t) row(D3D11_SHADER_TYPE_DESC, Name, PSTR) \
    row(D3D11_SHADER_VARIABLE_DESC, Name, PSTR) row(D3D11_SHADER_VARIABLE_DESC, StartOffset, uint32_t) row(D3D11_SHADER_VARIABLE_DESC, Size, uint32_t) \
    row(D3D11_SHADER_VARIABLE_DESC, uFlags, uint32_t) row(D3D11_SHADER_VARIABLE_DESC, DefaultValue, void *) \
    row(D3D11_SHADER_VARIABLE_DESC, StartTexture, uint32_t) row(D3D11_SHADER_VARIABLE_DESC, TextureSize, uint32_t) \
    row(D3D11_SHADER_VARIABLE_DESC, StartSampler, uint32_t) row(D3D11_SHADER_VARIABLE_DESC, SamplerSize, uint32_t) \
    row(D3D11_SIGNATURE_PARAMETER_DESC, SemanticName, PSTR) row(D3D11_SIGNATURE_PARAMETER_DESC, SemanticIndex, uint32_t) \
    row(D3D11_SIGNATURE_PARAMETER_DESC, Register, uint32_t) row(D3D11_SIGNATURE_PARAMETER_DESC, SystemValueType, D3D_NAME) \
    row(D3D11_SIGNATURE_PARAMETER_DESC, ComponentType, D3D_REGISTER_COMPONENT_TYPE) row(D3D11_SIGNATURE_PARAMETER_DESC, Mask, uint8_t) \
    row(D3D11_SIGNATURE_PARAMETER_DESC, ReadWriteMask, uint8_t) row(D3D11_SIGNATURE_PARAMETER_DESC, Stream, uint32_t) \
    row(D3D11_SIGNATURE_PARAMETER_DESC, MinPrecision, D3D_MIN_PRECISION) row(D3D11_SO_DECLARATION_ENTRY, Stream, uint32_t) \
    row(D3D11_SO_DECLARATION_ENTRY, SemanticName, PSTR) row(D3D11_SO_DECLARATION_ENTRY, SemanticIndex, uint32_t) \
    row(D3D11_SO_DECLARATION_ENTRY, StartComponent, uint8_t) row(D3D11_SO_DECLARATION_ENTRY, ComponentCount, uint8_t) \
    row(D3D11_SO_DECLARATION_ENTRY, OutputSlot, uint8_t) row(D3D11_SUBRESOURCE_DATA, pSysMem, void *) \
    row(D3D11_SUBRESOURCE_DATA, SysMemPitch, uint32_t) row(D3D11_SUBRESOURCE_DATA, SysMemSlicePitch, uint32_t) \
    row(D3D11_SUBRESOURCE_TILING, WidthInTiles, uint32_t) row(D3D11_SUBRESOURCE_TILING, HeightInTiles, uint16_t) \
    row(D3D11_SUBRESOURCE_TILING, DepthInTiles, uint16_t) row(D3D11_SUBRESOURCE_TILING, StartTileIndexInOverallResource, uint32_t) \
    row(D3D11_TEX1D_ARRAY_DSV, MipSlice, uint32_t) row(D3D11_TEX1D_ARRAY_DSV, FirstArraySlice, uint32_t) \
    row(D3D11_TEX1D_ARRAY_DSV, ArraySize, uint32_t) row(D3D11_TEX1D_ARRAY_RTV, MipSlice, uint32_t) \
    row(D3D11_TEX1D_ARRAY_RTV, FirstArraySlice, uint32_t) row(D3D11_TEX1D_ARRAY_RTV, ArraySize, uint32_t) \
    row(D3D11_TEX1D_ARRAY_SRV, MostDetailedMip, uint32_t) row(D3D11_TEX1D_ARRAY_SRV, MipLevels, uint32_t) \
    row(D3D11_TEX1D_ARRAY_SRV, FirstArraySlice, uint32_t) row(D3D11_TEX1D_ARRAY_SRV, ArraySize, uint32_t) \
    row(D3D11_TEX1D_ARRAY_UAV, MipSlice, uint32_t) row(D3D11_TEX1D_ARRAY_UAV, FirstArraySlice, uint32_t) \
    row(D3D11_TEX1D_ARRAY_UAV, ArraySize, uint32_t) row(D3D11_TEX1D_DSV, MipSlice, uint32_t) row(D3D11_TEX1D_RTV, MipSlice, uint32_t) \
    row(D3D11_TEX1D_SRV, MostDetailedMip, uint32_t) row(D3D11_TEX1D_SRV, MipLevels, uint32_t) row(D3D11_TEX1D_UAV, MipSlice, uint32_t) \
    row(D3D11_TEX2DMS_ARRAY_DSV, FirstArraySlice, uint32_t) row(D3D11_TEX2DMS_ARRAY_DSV, ArraySize, uint32_t) \
    row(D3D11_TEX2DMS_ARRAY_RTV, FirstArraySlice, uint32_t) row(D3D11_TEX2DMS_ARRAY_RTV, ArraySize, uint32_t) \
    row(D3D11_TEX2DMS_ARRAY_SRV, FirstArraySlice, uint32_t) row(D3D11_TEX2DMS_ARRAY_SRV, ArraySize, uint32_t) \
    row(D3D11_TEX2DMS_DSV, UnusedField_NothingToDefine, uint32_t) row(D3D11_TEX2DMS_RTV, UnusedField_NothingToDefine, uint32_t) \
    row(D3D11_TEX2DMS_SRV, UnusedField_NothingToDefine, uint32_t) row(D3D11_TEX2D_ARRAY_DSV, MipSlice, uint32_t) \
    row(D3D11_TEX2D_ARRAY_DSV, FirstArraySlice, uint32_t) row(D3D11_TEX2D_ARRAY_DSV, ArraySize, uint32_t) \
    row(D3D11_TEX2D_ARRAY_RTV, MipSlice, uint32_t) row(D3D11_TEX2D_ARRAY_RTV, FirstArraySlice, uint32_t) \
    row(D3D11_TEX2D_ARRAY_RTV, ArraySize, uint32_t) row(D3D11_TEX2D_ARRAY_RTV1, MipSlice, uint32_t) \
    row(D3D11_TEX2D_ARRAY_RTV1, FirstArraySlice, uint32_t) row(D3D11_TEX2D_ARRAY_RTV1, ArraySize, uint32_t) \
    row(D3D11_TEX2D_ARRAY_RTV1, PlaneSlice, uint32_t) row(D3D11_TEX2D_ARRAY_SRV, MostDetailedMip, uint32_t) \
    row(D3D11_TEX2D_ARRAY_SRV, MipLevels, uint32_t) row(D3D11_TEX2D_ARRAY_SRV, FirstArraySlice, uint32_t) \
    row(D3D11_TEX2D_ARRAY_SRV, ArraySize, uint32_t) row(D3D11_TEX2D_ARRAY_SRV1, MostDetailedMip, uint32_t) \
    row(D3D11_TEX2D_ARRAY_SRV1, MipLevels, uint32_t) row(D3D11_TEX2D_ARRAY_SRV1, FirstArraySlice, uint32_t) \
    row(D3D11_TEX2D_ARRAY_SRV1, ArraySize, uint32_t) row(D3D11_TEX2D_ARRAY_SRV1, PlaneSlice, uint32_t) row(D3D11_TEX2D_ARRAY_UAV, MipSlice, uint32_t) \
    row(D3D11_TEX2D_ARRAY_UAV, FirstArraySlice, uint32_t) row(D3D11_TEX2D_ARRAY_UAV, ArraySize, uint32_t) \
    row(D3D11_TEX2D_ARRAY_UAV1, MipSlice, uint32_t) row(D3D11_TEX2D_ARRAY_UAV1, FirstArraySlice, uint32_t) \
    row(D3D11_TEX2D_ARRAY_UAV1, ArraySize, uint32_t) row(D3D11_TEX2D_ARRAY_UAV1, PlaneSlice, uint32_t) row(D3D11_TEX2D_ARRAY_VPOV, MipSlice, uint32_t) \
    row(D3D11_TEX2D_ARRAY_VPOV, FirstArraySlice, uint32_t) row(D3D11_TEX2D_ARRAY_VPOV, ArraySize, uint32_t) row(D3D11_TEX2D_DSV, MipSlice, uint32_t) \
    row(D3D11_TEX2D_RTV, MipSlice, uint32_t) row(D3D11_TEX2D_RTV1, MipSlice, uint32_t) row(D3D11_TEX2D_RTV1, PlaneSlice, uint32_t) \
    row(D3D11_TEX2D_SRV, MostDetailedMip, uint32_t) row(D3D11_TEX2D_SRV, MipLevels, uint32_t) row(D3D11_TEX2D_SRV1, MostDetailedMip, uint32_t) \
    row(D3D11_TEX2D_SRV1, MipLevels, uint32_t) row(D3D11_TEX2D_SRV1, PlaneSlice, uint32_t) row(D3D11_TEX2D_UAV, MipSlice, uint32_t) \
    row(D3D11_TEX2D_UAV1, MipSlice, uint32_t) row(D3D11_TEX2D_UAV1, PlaneSlice, uint32_t) row(D3D11_TEX2D_VDOV, ArraySlice, uint32_t) \
    row(D3D11_TEX2D_VPIV, MipSlice, uint32_t) row(D3D11_TEX2D_VPIV, ArraySlice, uint32_t) row(D3D11_TEX2D_VPOV, MipSlice, uint32_t) \
    row(D3D11_TEX3D_RTV, MipSlice, uint32_t) row(D3D11_TEX3D_RTV, FirstWSlice, uint32_t) row(D3D11_TEX3D_RTV, WSize, uint32_t) \
    row(D3D11_TEX3D_SRV, MostDetailedMip, uint32_t) row(D3D11_TEX3D_SRV, MipLevels, uint32_t) row(D3D11_TEX3D_UAV, MipSlice, uint32_t) \
    row(D3D11_TEX3D_UAV, FirstWSlice, uint32_t) row(D3D11_TEX3D_UAV, WSize, uint32_t) row(D3D11_TEXCUBE_ARRAY_SRV, MostDetailedMip, uint32_t) \
    row(D3D11_TEXCUBE_ARRAY_SRV, MipLevels, uint32_t) row(D3D11_TEXCUBE_ARRAY_SRV, First2DArrayFace, uint32_t) \
    row(D3D11_TEXCUBE_ARRAY_SRV, NumCubes, uint32_t) row(D3D11_TEXCUBE_SRV, MostDetailedMip, uint32_t) row(D3D11_TEXCUBE_SRV, MipLevels, uint32_t) \
    row(D3D11_TEXTURE1D_DESC, Width, uint32_t) row(D3D11_TEXTURE1D_DESC, MipLevels, uint32_t) row(D3D11_TEXTURE1D_DESC, ArraySize, uint32_t) \
    row(D3D11_TEXTURE1D_DESC, Format, DXGI_FORMAT) row(D3D11_TEXTURE1D_DESC, Usage, D3D11_USAGE) row(D3D11_TEXTURE1D_DESC, BindFlags, uint32_t) \
    row(D3D11_TEXTURE1D_DESC, CPUAccessFlags, uint32_t) row(D3D11_TEXTURE1D_DESC, MiscFlags, uint32_t) row(D3D11_TEXTURE2D_DESC, Width, uint32_t) \
    row(D3D11_TEXTURE2D_DESC, Height, uint32_t) row(D3D11_TEXTURE2D_DESC, MipLevels, uint32_t) row(D3D11_TEXTURE2D_DESC, ArraySize, uint32_t) \
    row(D3D11_TEXTURE2D_DESC, Format, DXGI_FORMAT) row(D3D11_TEXTURE2D_DESC, SampleDesc, DXGI_SAMPLE_DESC) \
    row(D3D11_TEXTURE2D_DESC, Usage, D3D11_USAGE) row(D3D11_TEXTURE2D_DESC, BindFlags, uint32_t) row(D3D11_TEXTURE2D_DESC, CPUAccessFlags, uint32_t) \
    row(D3D11_TEXTURE2D_DESC, MiscFlags, uint32_t) row(D3D11_TEXTURE2D_DESC1, Width, uint32_t) row(D3D11_TEXTURE2D_DESC1, Height, uint32_t) \
    row(D3D11_TEXTURE2D_DESC1, MipLevels, uint32_t) row(D3D11_TEXTURE2D_DESC1, ArraySize, uint32_t) row(D3D11_TEXTURE2D_DESC1, Format, DXGI_FORMAT) \
    row(D3D11_TEXTURE2D_DESC1, SampleDesc, DXGI_SAMPLE_DESC) row(D3D11_TEXTURE2D_DESC1, Usage, D3D11_USAGE) \
    row(D3D11_TEXTURE2D_DESC1, BindFlags, uint32_t) row(D3D11_TEXTURE2D_DESC1, CPUAccessFlags, uint32_t) \
    row(D3D11_TEXTURE2D_DESC1, MiscFlags, uint32_t) row(D3D11_TEXTURE2D_DESC1, TextureLayout, D3D11_TEXTURE_LAYOUT) \
    row(D3D11_TEXTURE3D_DESC, Width, uint32_t) row(D3D11_TEXTURE3D_DESC, Height, uint32_t) row(D3D11_TEXTURE3D_DESC, Depth, uint32_t) \
    row(D3D11_TEXTURE3D_DESC, MipLevels, uint32_t) row(D3D11_TEXTURE3D_DESC, Format, DXGI_FORMAT) row(D3D11_TEXTURE3D_DESC, Usage, D3D11_USAGE) \
    row(D3D11_TEXTURE3D_DESC, BindFlags, uint32_t) row(D3D11_TEXTURE3D_DESC, CPUAccessFlags, uint32_t) row(D3D11_TEXTURE3D_DESC, MiscFlags, uint32_t) \
    row(D3D11_TEXTURE3D_DESC1, Width, uint32_t) row(D3D11_TEXTURE3D_DESC1, Height, uint32_t) row(D3D11_TEXTURE3D_DESC1, Depth, uint32_t) \
    row(D3D11_TEXTURE3D_DESC1, MipLevels, uint32_t) row(D3D11_TEXTURE3D_DESC1, Format, DXGI_FORMAT) row(D3D11_TEXTURE3D_DESC1, Usage, D3D11_USAGE) \
    row(D3D11_TEXTURE3D_DESC1, BindFlags, uint32_t) row(D3D11_TEXTURE3D_DESC1, CPUAccessFlags, uint32_t) \
    row(D3D11_TEXTURE3D_DESC1, MiscFlags, uint32_t) row(D3D11_TEXTURE3D_DESC1, TextureLayout, D3D11_TEXTURE_LAYOUT) \
    row(D3D11_TILED_RESOURCE_COORDINATE, X, uint32_t) row(D3D11_TILED_RESOURCE_COORDINATE, Y, uint32_t) \
    row(D3D11_TILED_RESOURCE_COORDINATE, Z, uint32_t) row(D3D11_TILED_RESOURCE_COORDINATE, Subresource, uint32_t) \
    row(D3D11_TILE_REGION_SIZE, NumTiles, uint32_t) row(D3D11_TILE_REGION_SIZE, bUseBox, BOOL) row(D3D11_TILE_REGION_SIZE, Width, uint32_t) \
    row(D3D11_TILE_REGION_SIZE, Height, uint16_t) row(D3D11_TILE_REGION_SIZE, Depth, uint16_t) row(D3D11_TILE_SHAPE, WidthInTexels, uint32_t) \
    row(D3D11_TILE_SHAPE, HeightInTexels, uint32_t) row(D3D11_TILE_SHAPE, DepthInTexels, uint32_t) \
    row(D3D11_TRACE_REGISTER, RegType, D3D11_TRACE_REGISTER_TYPE) row(D3D11_TRACE_REGISTER, Index1D, uint16_t) \
    row(D3D11_TRACE_REGISTER, Index2D, uint16_t [2]) row(D3D11_TRACE_REGISTER, OperandIndex, uint8_t) row(D3D11_TRACE_REGISTER, Flags, uint8_t) \
    row(D3D11_TRACE_STATS, TraceDesc, D3D11_SHADER_TRACE_DESC) row(D3D11_TRACE_STATS, NumInvocationsInStamp, uint8_t) \
    row(D3D11_TRACE_STATS, TargetStampIndex, uint8_t) row(D3D11_TRACE_STATS, NumTraceSteps, uint32_t) row(D3D11_TRACE_STATS, InputMask, uint8_t [32]) \
    row(D3D11_TRACE_STATS, OutputMask, uint8_t [32]) row(D3D11_TRACE_STATS, NumTemps, uint16_t) \
    row(D3D11_TRACE_STATS, MaxIndexableTempIndex, uint16_t) row(D3D11_TRACE_STATS, IndexableTempSize, uint16_t [4096]) \
    row(D3D11_TRACE_STATS, ImmediateConstantBufferSize, uint16_t) row(D3D11_TRACE_STATS, PixelPosition, uint32_t [8]) \
    row(D3D11_TRACE_STATS, PixelCoverageMask, uint64_t [4]) row(D3D11_TRACE_STATS, PixelDiscardedMask, uint64_t [4]) \
    row(D3D11_TRACE_STATS, PixelCoverageMaskAfterShader, uint64_t [4]) row(D3D11_TRACE_STATS, PixelCoverageMaskAfterA2CSampleMask, uint64_t [4]) \
    row(D3D11_TRACE_STATS, PixelCoverageMaskAfterA2CSampleMaskDepth, uint64_t [4]) \
    row(D3D11_TRACE_STATS, PixelCoverageMaskAfterA2CSampleMaskDepthStencil, uint64_t [4]) row(D3D11_TRACE_STATS, PSOutputsDepth, BOOL) \
    row(D3D11_TRACE_STATS, PSOutputsMask, BOOL) row(D3D11_TRACE_STATS, GSInputPrimitive, D3D11_TRACE_GS_INPUT_PRIMITIVE) \
    row(D3D11_TRACE_STATS, GSInputsPrimitiveID, BOOL) row(D3D11_TRACE_STATS, HSOutputPatchConstantMask, uint8_t [32]) \
    row(D3D11_TRACE_STATS, DSInputPatchConstantMask, uint8_t [32]) row(D3D11_TRACE_STEP, ID, uint32_t) row(D3D11_TRACE_STEP, InstructionActive, BOOL) \
    row(D3D11_TRACE_STEP, NumRegistersWritten, uint8_t) row(D3D11_TRACE_STEP, NumRegistersRead, uint8_t) \
    row(D3D11_TRACE_STEP, MiscOperations, uint16_t) row(D3D11_TRACE_STEP, OpcodeType, uint32_t) row(D3D11_TRACE_STEP, CurrentGlobalCycle, uint64_t) \
    row(D3D11_TRACE_VALUE, Bits, uint32_t [4]) row(D3D11_TRACE_VALUE, ValidMask, uint8_t) row(D3D11_UNORDERED_ACCESS_VIEW_DESC, Format, DXGI_FORMAT) \
    row(D3D11_UNORDERED_ACCESS_VIEW_DESC, ViewDimension, D3D11_UAV_DIMENSION) row(D3D11_UNORDERED_ACCESS_VIEW_DESC, Buffer, D3D11_BUFFER_UAV) \
    row(D3D11_UNORDERED_ACCESS_VIEW_DESC, Texture1D, D3D11_TEX1D_UAV) row(D3D11_UNORDERED_ACCESS_VIEW_DESC, Texture1DArray, D3D11_TEX1D_ARRAY_UAV) \
    row(D3D11_UNORDERED_ACCESS_VIEW_DESC, Texture2D, D3D11_TEX2D_UAV) row(D3D11_UNORDERED_ACCESS_VIEW_DESC, Texture2DArray, D3D11_TEX2D_ARRAY_UAV) \
    row(D3D11_UNORDERED_ACCESS_VIEW_DESC, Texture3D, D3D11_TEX3D_UAV) row(D3D11_UNORDERED_ACCESS_VIEW_DESC1, Format, DXGI_FORMAT) \
    row(D3D11_UNORDERED_ACCESS_VIEW_DESC1, ViewDimension, D3D11_UAV_DIMENSION) row(D3D11_UNORDERED_ACCESS_VIEW_DESC1, Buffer, D3D11_BUFFER_UAV) \
    row(D3D11_UNORDERED_ACCESS_VIEW_DESC1, Texture1D, D3D11_TEX1D_UAV) row(D3D11_UNORDERED_ACCESS_VIEW_DESC1, Texture1DArray, D3D11_TEX1D_ARRAY_UAV) \
    row(D3D11_UNORDERED_ACCESS_VIEW_DESC1, Texture2D, D3D11_TEX2D_UAV1) row(D3D11_UNORDERED_ACCESS_VIEW_DESC1, Texture2DArray, D3D11_TEX2D_ARRAY_UAV1) \
    row(D3D11_UNORDERED_ACCESS_VIEW_DESC1, Texture3D, D3D11_TEX3D_UAV) row(D3D11_VERTEX_SHADER_TRACE_DESC, Invocation, uint64_t) \
    row(D3D11_VIDEO_COLOR, YCbCr, D3D11_VIDEO_COLOR_YCbCrA) row(D3D11_VIDEO_COLOR, RGBA, D3D11_VIDEO_COLOR_RGBA) row(D3D11_VIDEO_COLOR_RGBA, R, float) \
    row(D3D11_VIDEO_COLOR_RGBA, G, float) row(D3D11_VIDEO_COLOR_RGBA, B, float) row(D3D11_VIDEO_COLOR_RGBA, A, float) \
    row(D3D11_VIDEO_COLOR_YCbCrA, Y, float) row(D3D11_VIDEO_COLOR_YCbCrA, Cb, float) row(D3D11_VIDEO_COLOR_YCbCrA, Cr, float) \
    row(D3D11_VIDEO_COLOR_YCbCrA, A, float) row(D3D11_VIDEO_CONTENT_PROTECTION_CAPS, Caps, uint32_t) \
    row(D3D11_VIDEO_CONTENT_PROTECTION_CAPS, KeyExchangeTypeCount, uint32_t) row(D3D11_VIDEO_CONTENT_PROTECTION_CAPS, BlockAlignmentSize, uint32_t) \
    row(D3D11_VIDEO_CONTENT_PROTECTION_CAPS, ProtectedMemorySize, uint64_t) \
    row(D3D11_VIDEO_DECODER_BEGIN_FRAME_CRYPTO_SESSION, pCryptoSession, ID3D11CryptoSession *) \
    row(D3D11_VIDEO_DECODER_BEGIN_FRAME_CRYPTO_SESSION, BlobSize, uint32_t) row(D3D11_VIDEO_DECODER_BEGIN_FRAME_CRYPTO_SESSION, pBlob, void *) \
    row(D3D11_VIDEO_DECODER_BEGIN_FRAME_CRYPTO_SESSION, pKeyInfoId, GUID *) \
    row(D3D11_VIDEO_DECODER_BEGIN_FRAME_CRYPTO_SESSION, PrivateDataSize, uint32_t) \
    row(D3D11_VIDEO_DECODER_BEGIN_FRAME_CRYPTO_SESSION, pPrivateData, void *) \
    row(D3D11_VIDEO_DECODER_BUFFER_DESC, BufferType, D3D11_VIDEO_DECODER_BUFFER_TYPE) row(D3D11_VIDEO_DECODER_BUFFER_DESC, BufferIndex, uint32_t) \
    row(D3D11_VIDEO_DECODER_BUFFER_DESC, DataOffset, uint32_t) row(D3D11_VIDEO_DECODER_BUFFER_DESC, DataSize, uint32_t) \
    row(D3D11_VIDEO_DECODER_BUFFER_DESC, FirstMBaddress, uint32_t) row(D3D11_VIDEO_DECODER_BUFFER_DESC, NumMBsInBuffer, uint32_t) \
    row(D3D11_VIDEO_DECODER_BUFFER_DESC, Width, uint32_t) row(D3D11_VIDEO_DECODER_BUFFER_DESC, Height, uint32_t) \
    row(D3D11_VIDEO_DECODER_BUFFER_DESC, Stride, uint32_t) row(D3D11_VIDEO_DECODER_BUFFER_DESC, ReservedBits, uint32_t) \
    row(D3D11_VIDEO_DECODER_BUFFER_DESC, pIV, void *) row(D3D11_VIDEO_DECODER_BUFFER_DESC, IVSize, uint32_t) \
    row(D3D11_VIDEO_DECODER_BUFFER_DESC, PartialEncryption, BOOL) row(D3D11_VIDEO_DECODER_BUFFER_DESC, EncryptedBlockInfo, D3D11_ENCRYPTED_BLOCK_INFO) \
    row(D3D11_VIDEO_DECODER_BUFFER_DESC1, BufferType, D3D11_VIDEO_DECODER_BUFFER_TYPE) row(D3D11_VIDEO_DECODER_BUFFER_DESC1, DataOffset, uint32_t) \
    row(D3D11_VIDEO_DECODER_BUFFER_DESC1, DataSize, uint32_t) row(D3D11_VIDEO_DECODER_BUFFER_DESC1, pIV, void *) \
    row(D3D11_VIDEO_DECODER_BUFFER_DESC1, IVSize, uint32_t) \
    row(D3D11_VIDEO_DECODER_BUFFER_DESC1, pSubSampleMappingBlock, D3D11_VIDEO_DECODER_SUB_SAMPLE_MAPPING_BLOCK *) \
    row(D3D11_VIDEO_DECODER_BUFFER_DESC1, SubSampleMappingCount, uint32_t) \
    row(D3D11_VIDEO_DECODER_BUFFER_DESC2, BufferType, D3D11_VIDEO_DECODER_BUFFER_TYPE) row(D3D11_VIDEO_DECODER_BUFFER_DESC2, DataOffset, uint32_t) \
    row(D3D11_VIDEO_DECODER_BUFFER_DESC2, DataSize, uint32_t) row(D3D11_VIDEO_DECODER_BUFFER_DESC2, pIV, void *) \
    row(D3D11_VIDEO_DECODER_BUFFER_DESC2, IVSize, uint32_t) \
    row(D3D11_VIDEO_DECODER_BUFFER_DESC2, pSubSampleMappingBlock, D3D11_VIDEO_DECODER_SUB_SAMPLE_MAPPING_BLOCK *) \
    row(D3D11_VIDEO_DECODER_BUFFER_DESC2, SubSampleMappingCount, uint32_t) row(D3D11_VIDEO_DECODER_BUFFER_DESC2, cBlocksStripeEncrypted, uint32_t) \
    row(D3D11_VIDEO_DECODER_BUFFER_DESC2, cBlocksStripeClear, uint32_t) row(D3D11_VIDEO_DECODER_CONFIG, guidConfigBitstreamEncryption, GUID) \
    row(D3D11_VIDEO_DECODER_CONFIG, guidConfigMBcontrolEncryption, GUID) row(D3D11_VIDEO_DECODER_CONFIG, guidConfigResidDiffEncryption, GUID) \
    row(D3D11_VIDEO_DECODER_CONFIG, ConfigBitstreamRaw, uint32_t) row(D3D11_VIDEO_DECODER_CONFIG, ConfigMBcontrolRasterOrder, uint32_t) \
    row(D3D11_VIDEO_DECODER_CONFIG, ConfigResidDiffHost, uint32_t) row(D3D11_VIDEO_DECODER_CONFIG, ConfigSpatialResid8, uint32_t) \
    row(D3D11_VIDEO_DECODER_CONFIG, ConfigResid8Subtraction, uint32_t) row(D3D11_VIDEO_DECODER_CONFIG, ConfigSpatialHost8or9Clipping, uint32_t) \
    row(D3D11_VIDEO_DECODER_CONFIG, ConfigSpatialResidInterleaved, uint32_t) row(D3D11_VIDEO_DECODER_CONFIG, ConfigIntraResidUnsigned, uint32_t) \
    row(D3D11_VIDEO_DECODER_CONFIG, ConfigResidDiffAccelerator, uint32_t) row(D3D11_VIDEO_DECODER_CONFIG, ConfigHostInverseScan, uint32_t) \
    row(D3D11_VIDEO_DECODER_CONFIG, ConfigSpecificIDCT, uint32_t) row(D3D11_VIDEO_DECODER_CONFIG, Config4GroupedCoefs, uint32_t) \
    row(D3D11_VIDEO_DECODER_CONFIG, ConfigMinRenderTargetBuffCount, uint16_t) row(D3D11_VIDEO_DECODER_CONFIG, ConfigDecoderSpecific, uint16_t) \
    row(D3D11_VIDEO_DECODER_DESC, Guid, GUID) row(D3D11_VIDEO_DECODER_DESC, SampleWidth, uint32_t) \
    row(D3D11_VIDEO_DECODER_DESC, SampleHeight, uint32_t) row(D3D11_VIDEO_DECODER_DESC, OutputFormat, DXGI_FORMAT) \
    row(D3D11_VIDEO_DECODER_EXTENSION, Function, uint32_t) row(D3D11_VIDEO_DECODER_EXTENSION, pPrivateInputData, void *) \
    row(D3D11_VIDEO_DECODER_EXTENSION, PrivateInputDataSize, uint32_t) row(D3D11_VIDEO_DECODER_EXTENSION, pPrivateOutputData, void *) \
    row(D3D11_VIDEO_DECODER_EXTENSION, PrivateOutputDataSize, uint32_t) row(D3D11_VIDEO_DECODER_EXTENSION, ResourceCount, uint32_t) \
    row(D3D11_VIDEO_DECODER_EXTENSION, ppResourceList, ID3D11Resource **) row(D3D11_VIDEO_DECODER_OUTPUT_VIEW_DESC, DecodeProfile, GUID) \
    row(D3D11_VIDEO_DECODER_OUTPUT_VIEW_DESC, ViewDimension, D3D11_VDOV_DIMENSION) \
    row(D3D11_VIDEO_DECODER_OUTPUT_VIEW_DESC, Texture2D, D3D11_TEX2D_VDOV) row(D3D11_VIDEO_DECODER_SUB_SAMPLE_MAPPING_BLOCK, ClearSize, uint32_t) \
    row(D3D11_VIDEO_DECODER_SUB_SAMPLE_MAPPING_BLOCK, EncryptedSize, uint32_t) row(D3D11_VIDEO_PROCESSOR_CAPS, DeviceCaps, uint32_t) \
    row(D3D11_VIDEO_PROCESSOR_CAPS, FeatureCaps, uint32_t) row(D3D11_VIDEO_PROCESSOR_CAPS, FilterCaps, uint32_t) \
    row(D3D11_VIDEO_PROCESSOR_CAPS, InputFormatCaps, uint32_t) row(D3D11_VIDEO_PROCESSOR_CAPS, AutoStreamCaps, uint32_t) \
    row(D3D11_VIDEO_PROCESSOR_CAPS, StereoCaps, uint32_t) row(D3D11_VIDEO_PROCESSOR_CAPS, RateConversionCapsCount, uint32_t) \
    row(D3D11_VIDEO_PROCESSOR_CAPS, MaxInputStreams, uint32_t) row(D3D11_VIDEO_PROCESSOR_CAPS, MaxStreamStates, uint32_t) \
    row(D3D11_VIDEO_PROCESSOR_CONTENT_DESC, InputFrameFormat, D3D11_VIDEO_FRAME_FORMAT) \
    row(D3D11_VIDEO_PROCESSOR_CONTENT_DESC, InputFrameRate, DXGI_RATIONAL) row(D3D11_VIDEO_PROCESSOR_CONTENT_DESC, InputWidth, uint32_t) \
    row(D3D11_VIDEO_PROCESSOR_CONTENT_DESC, InputHeight, uint32_t) row(D3D11_VIDEO_PROCESSOR_CONTENT_DESC, OutputFrameRate, DXGI_RATIONAL) \
    row(D3D11_VIDEO_PROCESSOR_CONTENT_DESC, OutputWidth, uint32_t) row(D3D11_VIDEO_PROCESSOR_CONTENT_DESC, OutputHeight, uint32_t) \
    row(D3D11_VIDEO_PROCESSOR_CONTENT_DESC, Usage, D3D11_VIDEO_USAGE) row(D3D11_VIDEO_PROCESSOR_CUSTOM_RATE, CustomRate, DXGI_RATIONAL) \
    row(D3D11_VIDEO_PROCESSOR_CUSTOM_RATE, OutputFrames, uint32_t) row(D3D11_VIDEO_PROCESSOR_CUSTOM_RATE, InputInterlaced, BOOL) \
    row(D3D11_VIDEO_PROCESSOR_CUSTOM_RATE, InputFramesOrFields, uint32_t) row(D3D11_VIDEO_PROCESSOR_FILTER_RANGE, Minimum, int32_t) \
    row(D3D11_VIDEO_PROCESSOR_FILTER_RANGE, Maximum, int32_t) row(D3D11_VIDEO_PROCESSOR_FILTER_RANGE, Default, int32_t) \
    row(D3D11_VIDEO_PROCESSOR_FILTER_RANGE, Multiplier, float) row(D3D11_VIDEO_PROCESSOR_INPUT_VIEW_DESC, FourCC, uint32_t) \
    row(D3D11_VIDEO_PROCESSOR_INPUT_VIEW_DESC, ViewDimension, D3D11_VPIV_DIMENSION) \
    row(D3D11_VIDEO_PROCESSOR_INPUT_VIEW_DESC, Texture2D, D3D11_TEX2D_VPIV) \
    row(D3D11_VIDEO_PROCESSOR_OUTPUT_VIEW_DESC, ViewDimension, D3D11_VPOV_DIMENSION) \
    row(D3D11_VIDEO_PROCESSOR_OUTPUT_VIEW_DESC, Texture2D, D3D11_TEX2D_VPOV) \
    row(D3D11_VIDEO_PROCESSOR_OUTPUT_VIEW_DESC, Texture2DArray, D3D11_TEX2D_ARRAY_VPOV) \
    row(D3D11_VIDEO_PROCESSOR_RATE_CONVERSION_CAPS, PastFrames, uint32_t) row(D3D11_VIDEO_PROCESSOR_RATE_CONVERSION_CAPS, FutureFrames, uint32_t) \
    row(D3D11_VIDEO_PROCESSOR_RATE_CONVERSION_CAPS, ProcessorCaps, uint32_t) row(D3D11_VIDEO_PROCESSOR_RATE_CONVERSION_CAPS, ITelecineCaps, uint32_t) \
    row(D3D11_VIDEO_PROCESSOR_RATE_CONVERSION_CAPS, CustomRateCount, uint32_t) row(D3D11_VIDEO_PROCESSOR_STREAM, Enable, BOOL) \
    row(D3D11_VIDEO_PROCESSOR_STREAM, OutputIndex, uint32_t) row(D3D11_VIDEO_PROCESSOR_STREAM, InputFrameOrField, uint32_t) \
    row(D3D11_VIDEO_PROCESSOR_STREAM, PastFrames, uint32_t) row(D3D11_VIDEO_PROCESSOR_STREAM, FutureFrames, uint32_t) \
    row(D3D11_VIDEO_PROCESSOR_STREAM, ppPastSurfaces, ID3D11VideoProcessorInputView **) \
    row(D3D11_VIDEO_PROCESSOR_STREAM, pInputSurface, ID3D11VideoProcessorInputView *) \
    row(D3D11_VIDEO_PROCESSOR_STREAM, ppFutureSurfaces, ID3D11VideoProcessorInputView **) \
    row(D3D11_VIDEO_PROCESSOR_STREAM, ppPastSurfacesRight, ID3D11VideoProcessorInputView **) \
    row(D3D11_VIDEO_PROCESSOR_STREAM, pInputSurfaceRight, ID3D11VideoProcessorInputView *) \
    row(D3D11_VIDEO_PROCESSOR_STREAM, ppFutureSurfacesRight, ID3D11VideoProcessorInputView **) \
    row(D3D11_VIDEO_PROCESSOR_STREAM_BEHAVIOR_HINT, Enable, BOOL) row(D3D11_VIDEO_PROCESSOR_STREAM_BEHAVIOR_HINT, Width, uint32_t) \
    row(D3D11_VIDEO_PROCESSOR_STREAM_BEHAVIOR_HINT, Height, uint32_t) row(D3D11_VIDEO_PROCESSOR_STREAM_BEHAVIOR_HINT, Format, DXGI_FORMAT) \
    row(D3D11_VIDEO_SAMPLE_DESC, Width, uint32_t) row(D3D11_VIDEO_SAMPLE_DESC, Height, uint32_t) row(D3D11_VIDEO_SAMPLE_DESC, Format, DXGI_FORMAT) \
    row(D3D11_VIDEO_SAMPLE_DESC, ColorSpace, DXGI_COLOR_SPACE_TYPE) row(D3D11_VIEWPORT, TopLeftX, float) row(D3D11_VIEWPORT, TopLeftY, float) \
    row(D3D11_VIEWPORT, Width, float) row(D3D11_VIEWPORT, Height, float) row(D3D11_VIEWPORT, MinDepth, float) row(D3D11_VIEWPORT, MaxDepth, float) \

#define LENGTHS_DIRECT3D_11(row) \
    row("D3D11_BLEND_DESC1::RenderTarget", D3D11_BLEND_DESC1, RenderTarget, D3D11_RENDER_TARGET_BLEND_DESC1) \
    row("D3D11_BLEND_DESC::RenderTarget", D3D11_BLEND_DESC, RenderTarget, D3D11_RENDER_TARGET_BLEND_DESC) \
    row("D3D11_COMPUTE_SHADER_TRACE_DESC::ThreadGroupID", D3D11_COMPUTE_SHADER_TRACE_DESC, ThreadGroupID, uint32_t) \
    row("D3D11_COMPUTE_SHADER_TRACE_DESC::ThreadIDInGroup", D3D11_COMPUTE_SHADER_TRACE_DESC, ThreadIDInGroup, uint32_t) \
    row("D3D11_KEY_EXCHANGE_HW_PROTECTION_INPUT_DATA::pbInput", D3D11_KEY_EXCHANGE_HW_PROTECTION_INPUT_DATA, pbInput, uint8_t) \
    row("D3D11_KEY_EXCHANGE_HW_PROTECTION_OUTPUT_DATA::pbOutput", D3D11_KEY_EXCHANGE_HW_PROTECTION_OUTPUT_DATA, pbOutput, uint8_t) \
    row("D3D11_OMAC::Omac", D3D11_OMAC, Omac, uint8_t) row("D3D11_SAMPLER_DESC::BorderColor", D3D11_SAMPLER_DESC, BorderColor, float) \
    row("D3D11_TRACE_REGISTER::_Anonymous_e__Union::Index2D", D3D11_TRACE_REGISTER, Index2D, uint16_t) \
    row("D3D11_TRACE_STATS::DSInputPatchConstantMask", D3D11_TRACE_STATS, DSInputPatchConstantMask, uint8_t) \
    row("D3D11_TRACE_STATS::HSOutputPatchConstantMask", D3D11_TRACE_STATS, HSOutputPatchConstantMask, uint8_t) \
    row("D3D11_TRACE_STATS::IndexableTempSize", D3D11_TRACE_STATS, IndexableTempSize, uint16_t) \
    row("D3D11_TRACE_STATS::InputMask", D3D11_TRACE_STATS, InputMask, uint8_t) \
    row("D3D11_TRACE_STATS::OutputMask", D3D11_TRACE_STATS, OutputMask, uint8_t) \
    row("D3D11_TRACE_STATS::PixelCoverageMaskAfterA2CSampleMaskDepthStencil", D3D11_TRACE_STATS, PixelCoverageMaskAfterA2CSampleMaskDepthStencil, uint64_t) \
    row("D3D11_TRACE_STATS::PixelCoverageMaskAfterA2CSampleMaskDepth", D3D11_TRACE_STATS, PixelCoverageMaskAfterA2CSampleMaskDepth, uint64_t) \
    row("D3D11_TRACE_STATS::PixelCoverageMaskAfterA2CSampleMask", D3D11_TRACE_STATS, PixelCoverageMaskAfterA2CSampleMask, uint64_t) \
    row("D3D11_TRACE_STATS::PixelCoverageMaskAfterShader", D3D11_TRACE_STATS, PixelCoverageMaskAfterShader, uint64_t) \
    row("D3D11_TRACE_STATS::PixelCoverageMask", D3D11_TRACE_STATS, PixelCoverageMask, uint64_t) \
    row("D3D11_TRACE_STATS::PixelDiscardedMask", D3D11_TRACE_STATS, PixelDiscardedMask, uint64_t) \
    row("D3D11_TRACE_STATS::PixelPosition", D3D11_TRACE_STATS, PixelPosition, uint32_t) \
    row("D3D11_TRACE_VALUE::Bits", D3D11_TRACE_VALUE, Bits, uint32_t) \

#define IDS_DIRECT3D_11(row) \
    row(D3D11_AUTHENTICATED_CONFIGURE_CRYPTO_SESSION) row(D3D11_AUTHENTICATED_CONFIGURE_ENCRYPTION_WHEN_ACCESSIBLE) \
    row(D3D11_AUTHENTICATED_CONFIGURE_INITIALIZE) row(D3D11_AUTHENTICATED_CONFIGURE_PROTECTION) row(D3D11_AUTHENTICATED_CONFIGURE_SHARED_RESOURCE) \
    row(D3D11_AUTHENTICATED_QUERY_ACCESSIBILITY_ATTRIBUTES) row(D3D11_AUTHENTICATED_QUERY_CHANNEL_TYPE) row(D3D11_AUTHENTICATED_QUERY_CRYPTO_SESSION) \
    row(D3D11_AUTHENTICATED_QUERY_CURRENT_ENCRYPTION_WHEN_ACCESSIBLE) row(D3D11_AUTHENTICATED_QUERY_DEVICE_HANDLE) \
    row(D3D11_AUTHENTICATED_QUERY_ENCRYPTION_WHEN_ACCESSIBLE_GUID) row(D3D11_AUTHENTICATED_QUERY_ENCRYPTION_WHEN_ACCESSIBLE_GUID_COUNT) \
    row(D3D11_AUTHENTICATED_QUERY_OUTPUT_ID) row(D3D11_AUTHENTICATED_QUERY_OUTPUT_ID_COUNT) row(D3D11_AUTHENTICATED_QUERY_PROTECTION) \
    row(D3D11_AUTHENTICATED_QUERY_RESTRICTED_SHARED_RESOURCE_PROCESS) row(D3D11_AUTHENTICATED_QUERY_RESTRICTED_SHARED_RESOURCE_PROCESS_COUNT) \
    row(D3D11_AUTHENTICATED_QUERY_UNRESTRICTED_PROTECTED_SHARED_RESOURCE_COUNT) row(D3D11_CRYPTO_TYPE_AES128_CTR) \
    row(D3D11_DECODER_BITSTREAM_ENCRYPTION_TYPE_CBCS) row(D3D11_DECODER_BITSTREAM_ENCRYPTION_TYPE_CENC) row(D3D11_DECODER_ENCRYPTION_HW_CENC) \
    row(D3D11_DECODER_PROFILE_AV1_VLD_12BIT_PROFILE2) row(D3D11_DECODER_PROFILE_AV1_VLD_12BIT_PROFILE2_420) \
    row(D3D11_DECODER_PROFILE_AV1_VLD_PROFILE0) row(D3D11_DECODER_PROFILE_AV1_VLD_PROFILE1) row(D3D11_DECODER_PROFILE_AV1_VLD_PROFILE2) \
    row(D3D11_DECODER_PROFILE_H264_IDCT_FGT) row(D3D11_DECODER_PROFILE_H264_IDCT_NOFGT) row(D3D11_DECODER_PROFILE_H264_MOCOMP_FGT) \
    row(D3D11_DECODER_PROFILE_H264_MOCOMP_NOFGT) row(D3D11_DECODER_PROFILE_H264_VLD_FGT) row(D3D11_DECODER_PROFILE_H264_VLD_MULTIVIEW_NOFGT) \
    row(D3D11_DECODER_PROFILE_H264_VLD_NOFGT) row(D3D11_DECODER_PROFILE_H264_VLD_STEREO_NOFGT) \
    row(D3D11_DECODER_PROFILE_H264_VLD_STEREO_PROGRESSIVE_NOFGT) row(D3D11_DECODER_PROFILE_H264_VLD_WITHFMOASO_NOFGT) \
    row(D3D11_DECODER_PROFILE_HEVC_VLD_MAIN) row(D3D11_DECODER_PROFILE_HEVC_VLD_MAIN10) row(D3D11_DECODER_PROFILE_MPEG1_VLD) \
    row(D3D11_DECODER_PROFILE_MPEG2_IDCT) row(D3D11_DECODER_PROFILE_MPEG2_MOCOMP) row(D3D11_DECODER_PROFILE_MPEG2_VLD) \
    row(D3D11_DECODER_PROFILE_MPEG2and1_VLD) row(D3D11_DECODER_PROFILE_MPEG4PT2_VLD_ADVSIMPLE_GMC) \
    row(D3D11_DECODER_PROFILE_MPEG4PT2_VLD_ADVSIMPLE_NOGMC) row(D3D11_DECODER_PROFILE_MPEG4PT2_VLD_SIMPLE) row(D3D11_DECODER_PROFILE_VC1_D2010) \
    row(D3D11_DECODER_PROFILE_VC1_IDCT) row(D3D11_DECODER_PROFILE_VC1_MOCOMP) row(D3D11_DECODER_PROFILE_VC1_POSTPROC) \
    row(D3D11_DECODER_PROFILE_VC1_VLD) row(D3D11_DECODER_PROFILE_VP8_VLD) row(D3D11_DECODER_PROFILE_VP9_VLD_10BIT_PROFILE2) \
    row(D3D11_DECODER_PROFILE_VP9_VLD_PROFILE0) row(D3D11_DECODER_PROFILE_WMV8_MOCOMP) row(D3D11_DECODER_PROFILE_WMV8_POSTPROC) \
    row(D3D11_DECODER_PROFILE_WMV9_IDCT) row(D3D11_DECODER_PROFILE_WMV9_MOCOMP) row(D3D11_DECODER_PROFILE_WMV9_POSTPROC) \
    row(D3D11_KEY_EXCHANGE_HW_PROTECTION) row(D3D11_KEY_EXCHANGE_RSAES_OAEP) row(DXGI_DEBUG_D3D11) row(IID_ID3D11Asynchronous) \
    row(IID_ID3D11AuthenticatedChannel) row(IID_ID3D11BlendState) row(IID_ID3D11BlendState1) row(IID_ID3D11Buffer) row(IID_ID3D11ClassInstance) \
    row(IID_ID3D11ClassLinkage) row(IID_ID3D11CommandList) row(IID_ID3D11ComputeShader) row(IID_ID3D11Counter) row(IID_ID3D11CryptoSession) \
    row(IID_ID3D11Debug) row(IID_ID3D11DepthStencilState) row(IID_ID3D11DepthStencilView) row(IID_ID3D11Device) row(IID_ID3D11Device1) \
    row(IID_ID3D11Device2) row(IID_ID3D11Device3) row(IID_ID3D11Device4) row(IID_ID3D11Device5) row(IID_ID3D11DeviceChild) \
    row(IID_ID3D11DeviceContext) row(IID_ID3D11DeviceContext1) row(IID_ID3D11DeviceContext2) row(IID_ID3D11DeviceContext3) \
    row(IID_ID3D11DeviceContext4) row(IID_ID3D11DomainShader) row(IID_ID3D11Fence) row(IID_ID3D11GeometryShader) row(IID_ID3D11HullShader) \
    row(IID_ID3D11InfoQueue) row(IID_ID3D11InputLayout) row(IID_ID3D11Multithread) row(IID_ID3D11PixelShader) row(IID_ID3D11Predicate) \
    row(IID_ID3D11Query) row(IID_ID3D11Query1) row(IID_ID3D11RasterizerState) row(IID_ID3D11RasterizerState1) row(IID_ID3D11RasterizerState2) \
    row(IID_ID3D11RefDefaultTrackingOptions) row(IID_ID3D11RefTrackingOptions) row(IID_ID3D11RenderTargetView) row(IID_ID3D11RenderTargetView1) \
    row(IID_ID3D11Resource) row(IID_ID3D11SamplerState) row(IID_ID3D11ShaderResourceView) row(IID_ID3D11ShaderResourceView1) \
    row(IID_ID3D11ShaderTrace) row(IID_ID3D11ShaderTraceFactory) row(IID_ID3D11SwitchToRef) row(IID_ID3D11Texture1D) row(IID_ID3D11Texture2D) \
    row(IID_ID3D11Texture2D1) row(IID_ID3D11Texture3D) row(IID_ID3D11Texture3D1) row(IID_ID3D11TracingDevice) row(IID_ID3D11UnorderedAccessView) \
    row(IID_ID3D11UnorderedAccessView1) row(IID_ID3D11VertexShader) row(IID_ID3D11VideoContext) row(IID_ID3D11VideoContext1) \
    row(IID_ID3D11VideoContext2) row(IID_ID3D11VideoContext3) row(IID_ID3D11VideoDecoder) row(IID_ID3D11VideoDecoderOutputView) \
    row(IID_ID3D11VideoDevice) row(IID_ID3D11VideoDevice1) row(IID_ID3D11VideoDevice2) row(IID_ID3D11VideoProcessor) \
    row(IID_ID3D11VideoProcessorEnumerator) row(IID_ID3D11VideoProcessorEnumerator1) row(IID_ID3D11VideoProcessorInputView) \
    row(IID_ID3D11VideoProcessorOutputView) row(IID_ID3D11View) row(IID_ID3DDeviceContextState) row(IID_ID3DUserDefinedAnnotation) \

#define CONSTANTS_DIRECT3D_11(row) \
    row(D3D11_1_CREATE_DEVICE_CONTEXT_STATE_SINGLETHREADED) row(D3D11_ASYNC_GETDATA_DONOTFLUSH) row(D3D11_AUTHENTICATED_CHANNEL_D3D11) \
    row(D3D11_AUTHENTICATED_CHANNEL_DRIVER_SOFTWARE) row(D3D11_AUTHENTICATED_CHANNEL_DRIVER_HARDWARE) row(D3D11_PROCESSIDTYPE_UNKNOWN) \
    row(D3D11_PROCESSIDTYPE_DWM) row(D3D11_PROCESSIDTYPE_HANDLE) row(D3D11_BIND_VERTEX_BUFFER) row(D3D11_BIND_INDEX_BUFFER) \
    row(D3D11_BIND_CONSTANT_BUFFER) row(D3D11_BIND_SHADER_RESOURCE) row(D3D11_BIND_STREAM_OUTPUT) row(D3D11_BIND_RENDER_TARGET) \
    row(D3D11_BIND_DEPTH_STENCIL) row(D3D11_BIND_UNORDERED_ACCESS) row(D3D11_BIND_DECODER) row(D3D11_BIND_VIDEO_ENCODER) row(D3D11_BLEND_ZERO) \
    row(D3D11_BLEND_ONE) row(D3D11_BLEND_SRC_COLOR) row(D3D11_BLEND_INV_SRC_COLOR) row(D3D11_BLEND_SRC_ALPHA) row(D3D11_BLEND_INV_SRC_ALPHA) \
    row(D3D11_BLEND_DEST_ALPHA) row(D3D11_BLEND_INV_DEST_ALPHA) row(D3D11_BLEND_DEST_COLOR) row(D3D11_BLEND_INV_DEST_COLOR) \
    row(D3D11_BLEND_SRC_ALPHA_SAT) row(D3D11_BLEND_BLEND_FACTOR) row(D3D11_BLEND_INV_BLEND_FACTOR) row(D3D11_BLEND_SRC1_COLOR) \
    row(D3D11_BLEND_INV_SRC1_COLOR) row(D3D11_BLEND_SRC1_ALPHA) row(D3D11_BLEND_INV_SRC1_ALPHA) row(D3D11_BLEND_OP_ADD) row(D3D11_BLEND_OP_SUBTRACT) \
    row(D3D11_BLEND_OP_REV_SUBTRACT) row(D3D11_BLEND_OP_MIN) row(D3D11_BLEND_OP_MAX) row(D3D11_BUFFEREX_SRV_FLAG_RAW) row(D3D11_BUFFER_UAV_FLAG_RAW) \
    row(D3D11_BUFFER_UAV_FLAG_APPEND) row(D3D11_BUFFER_UAV_FLAG_COUNTER) row(D3D11_BUS_TYPE_OTHER) row(D3D11_BUS_TYPE_PCI) row(D3D11_BUS_TYPE_PCIX) \
    row(D3D11_BUS_TYPE_PCIEXPRESS) row(D3D11_BUS_TYPE_AGP) row(D3D11_BUS_IMPL_MODIFIER_INSIDE_OF_CHIPSET) \
    row(D3D11_BUS_IMPL_MODIFIER_TRACKS_ON_MOTHER_BOARD_TO_CHIP) row(D3D11_BUS_IMPL_MODIFIER_TRACKS_ON_MOTHER_BOARD_TO_SOCKET) \
    row(D3D11_BUS_IMPL_MODIFIER_DAUGHTER_BOARD_CONNECTOR) row(D3D11_BUS_IMPL_MODIFIER_DAUGHTER_BOARD_CONNECTOR_INSIDE_OF_NUAE) \
    row(D3D11_BUS_IMPL_MODIFIER_NON_STANDARD) row(D3D11_CHECK_MULTISAMPLE_QUALITY_LEVELS_TILED_RESOURCE) row(D3D11_CLEAR_DEPTH) \
    row(D3D11_CLEAR_STENCIL) row(D3D11_COLOR_WRITE_ENABLE_RED) row(D3D11_COLOR_WRITE_ENABLE_GREEN) row(D3D11_COLOR_WRITE_ENABLE_BLUE) \
    row(D3D11_COLOR_WRITE_ENABLE_ALPHA) row(D3D11_COLOR_WRITE_ENABLE_ALL) row(D3D11_COMPARISON_NEVER) row(D3D11_COMPARISON_LESS) \
    row(D3D11_COMPARISON_EQUAL) row(D3D11_COMPARISON_LESS_EQUAL) row(D3D11_COMPARISON_GREATER) row(D3D11_COMPARISON_NOT_EQUAL) \
    row(D3D11_COMPARISON_GREATER_EQUAL) row(D3D11_COMPARISON_ALWAYS) row(D3D11_CONSERVATIVE_RASTERIZATION_MODE_OFF) \
    row(D3D11_CONSERVATIVE_RASTERIZATION_MODE_ON) row(D3D11_CONSERVATIVE_RASTERIZATION_NOT_SUPPORTED) row(D3D11_CONSERVATIVE_RASTERIZATION_TIER_1) \
    row(D3D11_CONSERVATIVE_RASTERIZATION_TIER_2) row(D3D11_CONSERVATIVE_RASTERIZATION_TIER_3) row(D3D11_CONTENT_PROTECTION_CAPS_SOFTWARE) \
    row(D3D11_CONTENT_PROTECTION_CAPS_HARDWARE) row(D3D11_CONTENT_PROTECTION_CAPS_PROTECTION_ALWAYS_ON) \
    row(D3D11_CONTENT_PROTECTION_CAPS_PARTIAL_DECRYPTION) row(D3D11_CONTENT_PROTECTION_CAPS_CONTENT_KEY) \
    row(D3D11_CONTENT_PROTECTION_CAPS_FRESHEN_SESSION_KEY) row(D3D11_CONTENT_PROTECTION_CAPS_ENCRYPTED_READ_BACK) \
    row(D3D11_CONTENT_PROTECTION_CAPS_ENCRYPTED_READ_BACK_KEY) row(D3D11_CONTENT_PROTECTION_CAPS_SEQUENTIAL_CTR_IV) \
    row(D3D11_CONTENT_PROTECTION_CAPS_ENCRYPT_SLICEDATA_ONLY) row(D3D11_CONTENT_PROTECTION_CAPS_DECRYPTION_BLT) \
    row(D3D11_CONTENT_PROTECTION_CAPS_HARDWARE_PROTECT_UNCOMPRESSED) row(D3D11_CONTENT_PROTECTION_CAPS_HARDWARE_PROTECTED_MEMORY_PAGEABLE) \
    row(D3D11_CONTENT_PROTECTION_CAPS_HARDWARE_TEARDOWN) row(D3D11_CONTENT_PROTECTION_CAPS_HARDWARE_DRM_COMMUNICATION) \
    row(D3D11_CONTENT_PROTECTION_CAPS_HARDWARE_DRM_COMMUNICATION_MULTI_THREADED) row(D3D11_CONTEXT_TYPE_ALL) row(D3D11_CONTEXT_TYPE_3D) \
    row(D3D11_CONTEXT_TYPE_COMPUTE) row(D3D11_CONTEXT_TYPE_COPY) row(D3D11_CONTEXT_TYPE_VIDEO) row(D3D11_COPY_NO_OVERWRITE) row(D3D11_COPY_DISCARD) \
    row(D3D11_COUNTER_DEVICE_DEPENDENT_0) row(D3D11_COUNTER_TYPE_FLOAT32) row(D3D11_COUNTER_TYPE_UINT16) row(D3D11_COUNTER_TYPE_UINT32) \
    row(D3D11_COUNTER_TYPE_UINT64) row(D3D11_CPU_ACCESS_WRITE) row(D3D11_CPU_ACCESS_READ) row(D3D11_CREATE_DEVICE_SINGLETHREADED) \
    row(D3D11_CREATE_DEVICE_DEBUG) row(D3D11_CREATE_DEVICE_SWITCH_TO_REF) row(D3D11_CREATE_DEVICE_PREVENT_INTERNAL_THREADING_OPTIMIZATIONS) \
    row(D3D11_CREATE_DEVICE_BGRA_SUPPORT) row(D3D11_CREATE_DEVICE_DEBUGGABLE) row(D3D11_CREATE_DEVICE_PREVENT_ALTERING_LAYER_SETTINGS_FROM_REGISTRY) \
    row(D3D11_CREATE_DEVICE_DISABLE_GPU_TIMEOUT) row(D3D11_CREATE_DEVICE_VIDEO_SUPPORT) row(D3D11_CRYPTO_SESSION_KEY_EXCHANGE_FLAG_NONE) \
    row(D3D11_CRYPTO_SESSION_STATUS_OK) row(D3D11_CRYPTO_SESSION_STATUS_KEY_LOST) row(D3D11_CRYPTO_SESSION_STATUS_KEY_AND_CONTENT_LOST) \
    row(D3D11_CULL_NONE) row(D3D11_CULL_FRONT) row(D3D11_CULL_BACK) row(D3D11_DEPTH_WRITE_MASK_ZERO) row(D3D11_DEPTH_WRITE_MASK_ALL) \
    row(D3D11_DEVICE_CONTEXT_IMMEDIATE) row(D3D11_DEVICE_CONTEXT_DEFERRED) row(D3D11_DSV_DIMENSION_UNKNOWN) row(D3D11_DSV_DIMENSION_TEXTURE1D) \
    row(D3D11_DSV_DIMENSION_TEXTURE1DARRAY) row(D3D11_DSV_DIMENSION_TEXTURE2D) row(D3D11_DSV_DIMENSION_TEXTURE2DARRAY) \
    row(D3D11_DSV_DIMENSION_TEXTURE2DMS) row(D3D11_DSV_DIMENSION_TEXTURE2DMSARRAY) row(D3D11_DSV_READ_ONLY_DEPTH) row(D3D11_DSV_READ_ONLY_STENCIL) \
    row(D3D11_FEATURE_THREADING) row(D3D11_FEATURE_DOUBLES) row(D3D11_FEATURE_FORMAT_SUPPORT) row(D3D11_FEATURE_FORMAT_SUPPORT2) \
    row(D3D11_FEATURE_D3D10_X_HARDWARE_OPTIONS) row(D3D11_FEATURE_D3D11_OPTIONS) row(D3D11_FEATURE_ARCHITECTURE_INFO) row(D3D11_FEATURE_D3D9_OPTIONS) \
    row(D3D11_FEATURE_SHADER_MIN_PRECISION_SUPPORT) row(D3D11_FEATURE_D3D9_SHADOW_SUPPORT) row(D3D11_FEATURE_D3D11_OPTIONS1) \
    row(D3D11_FEATURE_D3D9_SIMPLE_INSTANCING_SUPPORT) row(D3D11_FEATURE_MARKER_SUPPORT) row(D3D11_FEATURE_D3D9_OPTIONS1) \
    row(D3D11_FEATURE_D3D11_OPTIONS2) row(D3D11_FEATURE_D3D11_OPTIONS3) row(D3D11_FEATURE_GPU_VIRTUAL_ADDRESS_SUPPORT) \
    row(D3D11_FEATURE_D3D11_OPTIONS4) row(D3D11_FEATURE_SHADER_CACHE) row(D3D11_FEATURE_D3D11_OPTIONS5) row(D3D11_FEATURE_DISPLAYABLE) \
    row(D3D11_FEATURE_VIDEO_DECODER_HISTOGRAM) row(D3D11_FENCE_FLAG_NONE) row(D3D11_FENCE_FLAG_SHARED) row(D3D11_FENCE_FLAG_SHARED_CROSS_ADAPTER) \
    row(D3D11_FENCE_FLAG_NON_MONITORED) row(D3D11_FILL_WIREFRAME) row(D3D11_FILL_SOLID) row(D3D11_FILTER_MIN_MAG_MIP_POINT) \
    row(D3D11_FILTER_MIN_MAG_POINT_MIP_LINEAR) row(D3D11_FILTER_MIN_POINT_MAG_LINEAR_MIP_POINT) row(D3D11_FILTER_MIN_POINT_MAG_MIP_LINEAR) \
    row(D3D11_FILTER_MIN_LINEAR_MAG_MIP_POINT) row(D3D11_FILTER_MIN_LINEAR_MAG_POINT_MIP_LINEAR) row(D3D11_FILTER_MIN_MAG_LINEAR_MIP_POINT) \
    row(D3D11_FILTER_MIN_MAG_MIP_LINEAR) row(D3D11_FILTER_ANISOTROPIC) row(D3D11_FILTER_COMPARISON_MIN_MAG_MIP_POINT) \
    row(D3D11_FILTER_COMPARISON_MIN_MAG_POINT_MIP_LINEAR) row(D3D11_FILTER_COMPARISON_MIN_POINT_MAG_LINEAR_MIP_POINT) \
    row(D3D11_FILTER_COMPARISON_MIN_POINT_MAG_MIP_LINEAR) row(D3D11_FILTER_COMPARISON_MIN_LINEAR_MAG_MIP_POINT) \
    row(D3D11_FILTER_COMPARISON_MIN_LINEAR_MAG_POINT_MIP_LINEAR) row(D3D11_FILTER_COMPARISON_MIN_MAG_LINEAR_MIP_POINT) \
    row(D3D11_FILTER_COMPARISON_MIN_MAG_MIP_LINEAR) row(D3D11_FILTER_COMPARISON_ANISOTROPIC) row(D3D11_FILTER_MINIMUM_MIN_MAG_MIP_POINT) \
    row(D3D11_FILTER_MINIMUM_MIN_MAG_POINT_MIP_LINEAR) row(D3D11_FILTER_MINIMUM_MIN_POINT_MAG_LINEAR_MIP_POINT) \
    row(D3D11_FILTER_MINIMUM_MIN_POINT_MAG_MIP_LINEAR) row(D3D11_FILTER_MINIMUM_MIN_LINEAR_MAG_MIP_POINT) \
    row(D3D11_FILTER_MINIMUM_MIN_LINEAR_MAG_POINT_MIP_LINEAR) row(D3D11_FILTER_MINIMUM_MIN_MAG_LINEAR_MIP_POINT) \
    row(D3D11_FILTER_MINIMUM_MIN_MAG_MIP_LINEAR) row(D3D11_FILTER_MINIMUM_ANISOTROPIC) row(D3D11_FILTER_MAXIMUM_MIN_MAG_MIP_POINT) \
    row(D3D11_FILTER_MAXIMUM_MIN_MAG_POINT_MIP_LINEAR) row(D3D11_FILTER_MAXIMUM_MIN_POINT_MAG_LINEAR_MIP_POINT) \
    row(D3D11_FILTER_MAXIMUM_MIN_POINT_MAG_MIP_LINEAR) row(D3D11_FILTER_MAXIMUM_MIN_LINEAR_MAG_MIP_POINT) \
    row(D3D11_FILTER_MAXIMUM_MIN_LINEAR_MAG_POINT_MIP_LINEAR) row(D3D11_FILTER_MAXIMUM_MIN_MAG_LINEAR_MIP_POINT) \
    row(D3D11_FILTER_MAXIMUM_MIN_MAG_MIP_LINEAR) row(D3D11_FILTER_MAXIMUM_ANISOTROPIC) row(D3D11_FILTER_REDUCTION_TYPE_STANDARD) \
    row(D3D11_FILTER_REDUCTION_TYPE_COMPARISON) row(D3D11_FILTER_REDUCTION_TYPE_MINIMUM) row(D3D11_FILTER_REDUCTION_TYPE_MAXIMUM) \
    row(D3D11_FILTER_TYPE_POINT) row(D3D11_FILTER_TYPE_LINEAR) row(D3D11_FORMAT_SUPPORT_BUFFER) row(D3D11_FORMAT_SUPPORT_IA_VERTEX_BUFFER) \
    row(D3D11_FORMAT_SUPPORT_IA_INDEX_BUFFER) row(D3D11_FORMAT_SUPPORT_SO_BUFFER) row(D3D11_FORMAT_SUPPORT_TEXTURE1D) \
    row(D3D11_FORMAT_SUPPORT_TEXTURE2D) row(D3D11_FORMAT_SUPPORT_TEXTURE3D) row(D3D11_FORMAT_SUPPORT_TEXTURECUBE) \
    row(D3D11_FORMAT_SUPPORT_SHADER_LOAD) row(D3D11_FORMAT_SUPPORT_SHADER_SAMPLE) row(D3D11_FORMAT_SUPPORT_SHADER_SAMPLE_COMPARISON) \
    row(D3D11_FORMAT_SUPPORT_SHADER_SAMPLE_MONO_TEXT) row(D3D11_FORMAT_SUPPORT_MIP) row(D3D11_FORMAT_SUPPORT_MIP_AUTOGEN) \
    row(D3D11_FORMAT_SUPPORT_RENDER_TARGET) row(D3D11_FORMAT_SUPPORT_BLENDABLE) row(D3D11_FORMAT_SUPPORT_DEPTH_STENCIL) \
    row(D3D11_FORMAT_SUPPORT_CPU_LOCKABLE) row(D3D11_FORMAT_SUPPORT_MULTISAMPLE_RESOLVE) row(D3D11_FORMAT_SUPPORT_DISPLAY) \
    row(D3D11_FORMAT_SUPPORT_CAST_WITHIN_BIT_LAYOUT) row(D3D11_FORMAT_SUPPORT_MULTISAMPLE_RENDERTARGET) row(D3D11_FORMAT_SUPPORT_MULTISAMPLE_LOAD) \
    row(D3D11_FORMAT_SUPPORT_SHADER_GATHER) row(D3D11_FORMAT_SUPPORT_BACK_BUFFER_CAST) row(D3D11_FORMAT_SUPPORT_TYPED_UNORDERED_ACCESS_VIEW) \
    row(D3D11_FORMAT_SUPPORT_SHADER_GATHER_COMPARISON) row(D3D11_FORMAT_SUPPORT_DECODER_OUTPUT) row(D3D11_FORMAT_SUPPORT_VIDEO_PROCESSOR_OUTPUT) \
    row(D3D11_FORMAT_SUPPORT_VIDEO_PROCESSOR_INPUT) row(D3D11_FORMAT_SUPPORT_VIDEO_ENCODER) row(D3D11_FORMAT_SUPPORT2_UAV_ATOMIC_ADD) \
    row(D3D11_FORMAT_SUPPORT2_UAV_ATOMIC_BITWISE_OPS) row(D3D11_FORMAT_SUPPORT2_UAV_ATOMIC_COMPARE_STORE_OR_COMPARE_EXCHANGE) \
    row(D3D11_FORMAT_SUPPORT2_UAV_ATOMIC_EXCHANGE) row(D3D11_FORMAT_SUPPORT2_UAV_ATOMIC_SIGNED_MIN_OR_MAX) \
    row(D3D11_FORMAT_SUPPORT2_UAV_ATOMIC_UNSIGNED_MIN_OR_MAX) row(D3D11_FORMAT_SUPPORT2_UAV_TYPED_LOAD) row(D3D11_FORMAT_SUPPORT2_UAV_TYPED_STORE) \
    row(D3D11_FORMAT_SUPPORT2_OUTPUT_MERGER_LOGIC_OP) row(D3D11_FORMAT_SUPPORT2_TILED) row(D3D11_FORMAT_SUPPORT2_SHAREABLE) \
    row(D3D11_FORMAT_SUPPORT2_MULTIPLANE_OVERLAY) row(D3D11_FORMAT_SUPPORT2_DISPLAYABLE) row(D3D11_INPUT_PER_VERTEX_DATA) \
    row(D3D11_INPUT_PER_INSTANCE_DATA) row(D3D11_LOGIC_OP_CLEAR) row(D3D11_LOGIC_OP_SET) row(D3D11_LOGIC_OP_COPY) row(D3D11_LOGIC_OP_COPY_INVERTED) \
    row(D3D11_LOGIC_OP_NOOP) row(D3D11_LOGIC_OP_INVERT) row(D3D11_LOGIC_OP_AND) row(D3D11_LOGIC_OP_NAND) row(D3D11_LOGIC_OP_OR) \
    row(D3D11_LOGIC_OP_NOR) row(D3D11_LOGIC_OP_XOR) row(D3D11_LOGIC_OP_EQUIV) row(D3D11_LOGIC_OP_AND_REVERSE) row(D3D11_LOGIC_OP_AND_INVERTED) \
    row(D3D11_LOGIC_OP_OR_REVERSE) row(D3D11_LOGIC_OP_OR_INVERTED) row(D3D11_MAP_READ) row(D3D11_MAP_WRITE) row(D3D11_MAP_READ_WRITE) \
    row(D3D11_MAP_WRITE_DISCARD) row(D3D11_MAP_WRITE_NO_OVERWRITE) row(D3D11_MAP_FLAG_DO_NOT_WAIT) row(D3D11_MESSAGE_CATEGORY_APPLICATION_DEFINED) \
    row(D3D11_MESSAGE_CATEGORY_MISCELLANEOUS) row(D3D11_MESSAGE_CATEGORY_INITIALIZATION) row(D3D11_MESSAGE_CATEGORY_CLEANUP) \
    row(D3D11_MESSAGE_CATEGORY_COMPILATION) row(D3D11_MESSAGE_CATEGORY_STATE_CREATION) row(D3D11_MESSAGE_CATEGORY_STATE_SETTING) \
    row(D3D11_MESSAGE_CATEGORY_STATE_GETTING) row(D3D11_MESSAGE_CATEGORY_RESOURCE_MANIPULATION) row(D3D11_MESSAGE_CATEGORY_EXECUTION) \
    row(D3D11_MESSAGE_CATEGORY_SHADER) row(D3D11_MESSAGE_ID_UNKNOWN) row(D3D11_MESSAGE_ID_DEVICE_IASETVERTEXBUFFERS_HAZARD) \
    row(D3D11_MESSAGE_ID_DEVICE_IASETINDEXBUFFER_HAZARD) row(D3D11_MESSAGE_ID_DEVICE_VSSETSHADERRESOURCES_HAZARD) \
    row(D3D11_MESSAGE_ID_DEVICE_VSSETCONSTANTBUFFERS_HAZARD) row(D3D11_MESSAGE_ID_DEVICE_GSSETSHADERRESOURCES_HAZARD) \
    row(D3D11_MESSAGE_ID_DEVICE_GSSETCONSTANTBUFFERS_HAZARD) row(D3D11_MESSAGE_ID_DEVICE_PSSETSHADERRESOURCES_HAZARD) \
    row(D3D11_MESSAGE_ID_DEVICE_PSSETCONSTANTBUFFERS_HAZARD) row(D3D11_MESSAGE_ID_DEVICE_OMSETRENDERTARGETS_HAZARD) \
    row(D3D11_MESSAGE_ID_DEVICE_SOSETTARGETS_HAZARD) row(D3D11_MESSAGE_ID_STRING_FROM_APPLICATION) row(D3D11_MESSAGE_ID_CORRUPTED_THIS) \
    row(D3D11_MESSAGE_ID_CORRUPTED_PARAMETER1) row(D3D11_MESSAGE_ID_CORRUPTED_PARAMETER2) row(D3D11_MESSAGE_ID_CORRUPTED_PARAMETER3) \
    row(D3D11_MESSAGE_ID_CORRUPTED_PARAMETER4) row(D3D11_MESSAGE_ID_CORRUPTED_PARAMETER5) row(D3D11_MESSAGE_ID_CORRUPTED_PARAMETER6) \
    row(D3D11_MESSAGE_ID_CORRUPTED_PARAMETER7) row(D3D11_MESSAGE_ID_CORRUPTED_PARAMETER8) row(D3D11_MESSAGE_ID_CORRUPTED_PARAMETER9) \
    row(D3D11_MESSAGE_ID_CORRUPTED_PARAMETER10) row(D3D11_MESSAGE_ID_CORRUPTED_PARAMETER11) row(D3D11_MESSAGE_ID_CORRUPTED_PARAMETER12) \
    row(D3D11_MESSAGE_ID_CORRUPTED_PARAMETER13) row(D3D11_MESSAGE_ID_CORRUPTED_PARAMETER14) row(D3D11_MESSAGE_ID_CORRUPTED_PARAMETER15) \
    row(D3D11_MESSAGE_ID_CORRUPTED_MULTITHREADING) row(D3D11_MESSAGE_ID_MESSAGE_REPORTING_OUTOFMEMORY) \
    row(D3D11_MESSAGE_ID_IASETINPUTLAYOUT_UNBINDDELETINGOBJECT) row(D3D11_MESSAGE_ID_IASETVERTEXBUFFERS_UNBINDDELETINGOBJECT) \
    row(D3D11_MESSAGE_ID_IASETINDEXBUFFER_UNBINDDELETINGOBJECT) row(D3D11_MESSAGE_ID_VSSETSHADER_UNBINDDELETINGOBJECT) \
    row(D3D11_MESSAGE_ID_VSSETSHADERRESOURCES_UNBINDDELETINGOBJECT) row(D3D11_MESSAGE_ID_VSSETCONSTANTBUFFERS_UNBINDDELETINGOBJECT) \
    row(D3D11_MESSAGE_ID_VSSETSAMPLERS_UNBINDDELETINGOBJECT) row(D3D11_MESSAGE_ID_GSSETSHADER_UNBINDDELETINGOBJECT) \
    row(D3D11_MESSAGE_ID_GSSETSHADERRESOURCES_UNBINDDELETINGOBJECT) row(D3D11_MESSAGE_ID_GSSETCONSTANTBUFFERS_UNBINDDELETINGOBJECT) \
    row(D3D11_MESSAGE_ID_GSSETSAMPLERS_UNBINDDELETINGOBJECT) row(D3D11_MESSAGE_ID_SOSETTARGETS_UNBINDDELETINGOBJECT) \
    row(D3D11_MESSAGE_ID_PSSETSHADER_UNBINDDELETINGOBJECT) row(D3D11_MESSAGE_ID_PSSETSHADERRESOURCES_UNBINDDELETINGOBJECT) \
    row(D3D11_MESSAGE_ID_PSSETCONSTANTBUFFERS_UNBINDDELETINGOBJECT) row(D3D11_MESSAGE_ID_PSSETSAMPLERS_UNBINDDELETINGOBJECT) \
    row(D3D11_MESSAGE_ID_RSSETSTATE_UNBINDDELETINGOBJECT) row(D3D11_MESSAGE_ID_OMSETBLENDSTATE_UNBINDDELETINGOBJECT) \
    row(D3D11_MESSAGE_ID_OMSETDEPTHSTENCILSTATE_UNBINDDELETINGOBJECT) row(D3D11_MESSAGE_ID_OMSETRENDERTARGETS_UNBINDDELETINGOBJECT) \
    row(D3D11_MESSAGE_ID_SETPREDICATION_UNBINDDELETINGOBJECT) row(D3D11_MESSAGE_ID_GETPRIVATEDATA_MOREDATA) \
    row(D3D11_MESSAGE_ID_SETPRIVATEDATA_INVALIDFREEDATA) row(D3D11_MESSAGE_ID_SETPRIVATEDATA_INVALIDIUNKNOWN) \
    row(D3D11_MESSAGE_ID_SETPRIVATEDATA_INVALIDFLAGS) row(D3D11_MESSAGE_ID_SETPRIVATEDATA_CHANGINGPARAMS) \
    row(D3D11_MESSAGE_ID_SETPRIVATEDATA_OUTOFMEMORY) row(D3D11_MESSAGE_ID_CREATEBUFFER_UNRECOGNIZEDFORMAT) \
    row(D3D11_MESSAGE_ID_CREATEBUFFER_INVALIDSAMPLES) row(D3D11_MESSAGE_ID_CREATEBUFFER_UNRECOGNIZEDUSAGE) \
    row(D3D11_MESSAGE_ID_CREATEBUFFER_UNRECOGNIZEDBINDFLAGS) row(D3D11_MESSAGE_ID_CREATEBUFFER_UNRECOGNIZEDCPUACCESSFLAGS) \
    row(D3D11_MESSAGE_ID_CREATEBUFFER_UNRECOGNIZEDMISCFLAGS) row(D3D11_MESSAGE_ID_CREATEBUFFER_INVALIDCPUACCESSFLAGS) \
    row(D3D11_MESSAGE_ID_CREATEBUFFER_INVALIDBINDFLAGS) row(D3D11_MESSAGE_ID_CREATEBUFFER_INVALIDINITIALDATA) \
    row(D3D11_MESSAGE_ID_CREATEBUFFER_INVALIDDIMENSIONS) row(D3D11_MESSAGE_ID_CREATEBUFFER_INVALIDMIPLEVELS) \
    row(D3D11_MESSAGE_ID_CREATEBUFFER_INVALIDMISCFLAGS) row(D3D11_MESSAGE_ID_CREATEBUFFER_INVALIDARG_RETURN) \
    row(D3D11_MESSAGE_ID_CREATEBUFFER_OUTOFMEMORY_RETURN) row(D3D11_MESSAGE_ID_CREATEBUFFER_NULLDESC) \
    row(D3D11_MESSAGE_ID_CREATEBUFFER_INVALIDCONSTANTBUFFERBINDINGS) row(D3D11_MESSAGE_ID_CREATEBUFFER_LARGEALLOCATION) \
    row(D3D11_MESSAGE_ID_CREATETEXTURE1D_UNRECOGNIZEDFORMAT) row(D3D11_MESSAGE_ID_CREATETEXTURE1D_UNSUPPORTEDFORMAT) \
    row(D3D11_MESSAGE_ID_CREATETEXTURE1D_INVALIDSAMPLES) row(D3D11_MESSAGE_ID_CREATETEXTURE1D_UNRECOGNIZEDUSAGE) \
    row(D3D11_MESSAGE_ID_CREATETEXTURE1D_UNRECOGNIZEDBINDFLAGS) row(D3D11_MESSAGE_ID_CREATETEXTURE1D_UNRECOGNIZEDCPUACCESSFLAGS) \
    row(D3D11_MESSAGE_ID_CREATETEXTURE1D_UNRECOGNIZEDMISCFLAGS) row(D3D11_MESSAGE_ID_CREATETEXTURE1D_INVALIDCPUACCESSFLAGS) \
    row(D3D11_MESSAGE_ID_CREATETEXTURE1D_INVALIDBINDFLAGS) row(D3D11_MESSAGE_ID_CREATETEXTURE1D_INVALIDINITIALDATA) \
    row(D3D11_MESSAGE_ID_CREATETEXTURE1D_INVALIDDIMENSIONS) row(D3D11_MESSAGE_ID_CREATETEXTURE1D_INVALIDMIPLEVELS) \
    row(D3D11_MESSAGE_ID_CREATETEXTURE1D_INVALIDMISCFLAGS) row(D3D11_MESSAGE_ID_CREATETEXTURE1D_INVALIDARG_RETURN) \
    row(D3D11_MESSAGE_ID_CREATETEXTURE1D_OUTOFMEMORY_RETURN) row(D3D11_MESSAGE_ID_CREATETEXTURE1D_NULLDESC) \
    row(D3D11_MESSAGE_ID_CREATETEXTURE1D_LARGEALLOCATION) row(D3D11_MESSAGE_ID_CREATETEXTURE2D_UNRECOGNIZEDFORMAT) \
    row(D3D11_MESSAGE_ID_CREATETEXTURE2D_UNSUPPORTEDFORMAT) row(D3D11_MESSAGE_ID_CREATETEXTURE2D_INVALIDSAMPLES) \
    row(D3D11_MESSAGE_ID_CREATETEXTURE2D_UNRECOGNIZEDUSAGE) row(D3D11_MESSAGE_ID_CREATETEXTURE2D_UNRECOGNIZEDBINDFLAGS) \
    row(D3D11_MESSAGE_ID_CREATETEXTURE2D_UNRECOGNIZEDCPUACCESSFLAGS) row(D3D11_MESSAGE_ID_CREATETEXTURE2D_UNRECOGNIZEDMISCFLAGS) \
    row(D3D11_MESSAGE_ID_CREATETEXTURE2D_INVALIDCPUACCESSFLAGS) row(D3D11_MESSAGE_ID_CREATETEXTURE2D_INVALIDBINDFLAGS) \
    row(D3D11_MESSAGE_ID_CREATETEXTURE2D_INVALIDINITIALDATA) row(D3D11_MESSAGE_ID_CREATETEXTURE2D_INVALIDDIMENSIONS) \
    row(D3D11_MESSAGE_ID_CREATETEXTURE2D_INVALIDMIPLEVELS) row(D3D11_MESSAGE_ID_CREATETEXTURE2D_INVALIDMISCFLAGS) \
    row(D3D11_MESSAGE_ID_CREATETEXTURE2D_INVALIDARG_RETURN) row(D3D11_MESSAGE_ID_CREATETEXTURE2D_OUTOFMEMORY_RETURN) \
    row(D3D11_MESSAGE_ID_CREATETEXTURE2D_NULLDESC) row(D3D11_MESSAGE_ID_CREATETEXTURE2D_LARGEALLOCATION) \
    row(D3D11_MESSAGE_ID_CREATETEXTURE3D_UNRECOGNIZEDFORMAT) row(D3D11_MESSAGE_ID_CREATETEXTURE3D_UNSUPPORTEDFORMAT) \
    row(D3D11_MESSAGE_ID_CREATETEXTURE3D_INVALIDSAMPLES) row(D3D11_MESSAGE_ID_CREATETEXTURE3D_UNRECOGNIZEDUSAGE) \
    row(D3D11_MESSAGE_ID_CREATETEXTURE3D_UNRECOGNIZEDBINDFLAGS) row(D3D11_MESSAGE_ID_CREATETEXTURE3D_UNRECOGNIZEDCPUACCESSFLAGS) \
    row(D3D11_MESSAGE_ID_CREATETEXTURE3D_UNRECOGNIZEDMISCFLAGS) row(D3D11_MESSAGE_ID_CREATETEXTURE3D_INVALIDCPUACCESSFLAGS) \
    row(D3D11_MESSAGE_ID_CREATETEXTURE3D_INVALIDBINDFLAGS) row(D3D11_MESSAGE_ID_CREATETEXTURE3D_INVALIDINITIALDATA) \
    row(D3D11_MESSAGE_ID_CREATETEXTURE3D_INVALIDDIMENSIONS) row(D3D11_MESSAGE_ID_CREATETEXTURE3D_INVALIDMIPLEVELS) \
    row(D3D11_MESSAGE_ID_CREATETEXTURE3D_INVALIDMISCFLAGS) row(D3D11_MESSAGE_ID_CREATETEXTURE3D_INVALIDARG_RETURN) \
    row(D3D11_MESSAGE_ID_CREATETEXTURE3D_OUTOFMEMORY_RETURN) row(D3D11_MESSAGE_ID_CREATETEXTURE3D_NULLDESC) \
    row(D3D11_MESSAGE_ID_CREATETEXTURE3D_LARGEALLOCATION) row(D3D11_MESSAGE_ID_CREATESHADERRESOURCEVIEW_UNRECOGNIZEDFORMAT) \
    row(D3D11_MESSAGE_ID_CREATESHADERRESOURCEVIEW_INVALIDDESC) row(D3D11_MESSAGE_ID_CREATESHADERRESOURCEVIEW_INVALIDFORMAT) \
    row(D3D11_MESSAGE_ID_CREATESHADERRESOURCEVIEW_INVALIDDIMENSIONS) row(D3D11_MESSAGE_ID_CREATESHADERRESOURCEVIEW_INVALIDRESOURCE) \
    row(D3D11_MESSAGE_ID_CREATESHADERRESOURCEVIEW_TOOMANYOBJECTS) row(D3D11_MESSAGE_ID_CREATESHADERRESOURCEVIEW_INVALIDARG_RETURN) \
    row(D3D11_MESSAGE_ID_CREATESHADERRESOURCEVIEW_OUTOFMEMORY_RETURN) row(D3D11_MESSAGE_ID_CREATERENDERTARGETVIEW_UNRECOGNIZEDFORMAT) \
    row(D3D11_MESSAGE_ID_CREATERENDERTARGETVIEW_UNSUPPORTEDFORMAT) row(D3D11_MESSAGE_ID_CREATERENDERTARGETVIEW_INVALIDDESC) \
    row(D3D11_MESSAGE_ID_CREATERENDERTARGETVIEW_INVALIDFORMAT) row(D3D11_MESSAGE_ID_CREATERENDERTARGETVIEW_INVALIDDIMENSIONS) \
    row(D3D11_MESSAGE_ID_CREATERENDERTARGETVIEW_INVALIDRESOURCE) row(D3D11_MESSAGE_ID_CREATERENDERTARGETVIEW_TOOMANYOBJECTS) \
    row(D3D11_MESSAGE_ID_CREATERENDERTARGETVIEW_INVALIDARG_RETURN) row(D3D11_MESSAGE_ID_CREATERENDERTARGETVIEW_OUTOFMEMORY_RETURN) \
    row(D3D11_MESSAGE_ID_CREATEDEPTHSTENCILVIEW_UNRECOGNIZEDFORMAT) row(D3D11_MESSAGE_ID_CREATEDEPTHSTENCILVIEW_INVALIDDESC) \
    row(D3D11_MESSAGE_ID_CREATEDEPTHSTENCILVIEW_INVALIDFORMAT) row(D3D11_MESSAGE_ID_CREATEDEPTHSTENCILVIEW_INVALIDDIMENSIONS) \
    row(D3D11_MESSAGE_ID_CREATEDEPTHSTENCILVIEW_INVALIDRESOURCE) row(D3D11_MESSAGE_ID_CREATEDEPTHSTENCILVIEW_TOOMANYOBJECTS) \
    row(D3D11_MESSAGE_ID_CREATEDEPTHSTENCILVIEW_INVALIDARG_RETURN) row(D3D11_MESSAGE_ID_CREATEDEPTHSTENCILVIEW_OUTOFMEMORY_RETURN) \
    row(D3D11_MESSAGE_ID_CREATEINPUTLAYOUT_OUTOFMEMORY) row(D3D11_MESSAGE_ID_CREATEINPUTLAYOUT_TOOMANYELEMENTS) \
    row(D3D11_MESSAGE_ID_CREATEINPUTLAYOUT_INVALIDFORMAT) row(D3D11_MESSAGE_ID_CREATEINPUTLAYOUT_INCOMPATIBLEFORMAT) \
    row(D3D11_MESSAGE_ID_CREATEINPUTLAYOUT_INVALIDSLOT) row(D3D11_MESSAGE_ID_CREATEINPUTLAYOUT_INVALIDINPUTSLOTCLASS) \
    row(D3D11_MESSAGE_ID_CREATEINPUTLAYOUT_STEPRATESLOTCLASSMISMATCH) row(D3D11_MESSAGE_ID_CREATEINPUTLAYOUT_INVALIDSLOTCLASSCHANGE) \
    row(D3D11_MESSAGE_ID_CREATEINPUTLAYOUT_INVALIDSTEPRATECHANGE) row(D3D11_MESSAGE_ID_CREATEINPUTLAYOUT_INVALIDALIGNMENT) \
    row(D3D11_MESSAGE_ID_CREATEINPUTLAYOUT_DUPLICATESEMANTIC) row(D3D11_MESSAGE_ID_CREATEINPUTLAYOUT_UNPARSEABLEINPUTSIGNATURE) \
    row(D3D11_MESSAGE_ID_CREATEINPUTLAYOUT_NULLSEMANTIC) row(D3D11_MESSAGE_ID_CREATEINPUTLAYOUT_MISSINGELEMENT) \
    row(D3D11_MESSAGE_ID_CREATEINPUTLAYOUT_NULLDESC) row(D3D11_MESSAGE_ID_CREATEVERTEXSHADER_OUTOFMEMORY) \
    row(D3D11_MESSAGE_ID_CREATEVERTEXSHADER_INVALIDSHADERBYTECODE) row(D3D11_MESSAGE_ID_CREATEVERTEXSHADER_INVALIDSHADERTYPE) \
    row(D3D11_MESSAGE_ID_CREATEGEOMETRYSHADER_OUTOFMEMORY) row(D3D11_MESSAGE_ID_CREATEGEOMETRYSHADER_INVALIDSHADERBYTECODE) \
    row(D3D11_MESSAGE_ID_CREATEGEOMETRYSHADER_INVALIDSHADERTYPE) row(D3D11_MESSAGE_ID_CREATEGEOMETRYSHADERWITHSTREAMOUTPUT_OUTOFMEMORY) \
    row(D3D11_MESSAGE_ID_CREATEGEOMETRYSHADERWITHSTREAMOUTPUT_INVALIDSHADERBYTECODE) \
    row(D3D11_MESSAGE_ID_CREATEGEOMETRYSHADERWITHSTREAMOUTPUT_INVALIDSHADERTYPE) \
    row(D3D11_MESSAGE_ID_CREATEGEOMETRYSHADERWITHSTREAMOUTPUT_INVALIDNUMENTRIES) \
    row(D3D11_MESSAGE_ID_CREATEGEOMETRYSHADERWITHSTREAMOUTPUT_OUTPUTSTREAMSTRIDEUNUSED) \
    row(D3D11_MESSAGE_ID_CREATEGEOMETRYSHADERWITHSTREAMOUTPUT_UNEXPECTEDDECL) row(D3D11_MESSAGE_ID_CREATEGEOMETRYSHADERWITHSTREAMOUTPUT_EXPECTEDDECL) \
    row(D3D11_MESSAGE_ID_CREATEGEOMETRYSHADERWITHSTREAMOUTPUT_OUTPUTSLOT0EXPECTED) \
    row(D3D11_MESSAGE_ID_CREATEGEOMETRYSHADERWITHSTREAMOUTPUT_INVALIDOUTPUTSLOT) \
    row(D3D11_MESSAGE_ID_CREATEGEOMETRYSHADERWITHSTREAMOUTPUT_ONLYONEELEMENTPERSLOT) \
    row(D3D11_MESSAGE_ID_CREATEGEOMETRYSHADERWITHSTREAMOUTPUT_INVALIDCOMPONENTCOUNT) \
    row(D3D11_MESSAGE_ID_CREATEGEOMETRYSHADERWITHSTREAMOUTPUT_INVALIDSTARTCOMPONENTANDCOMPONENTCOUNT) \
    row(D3D11_MESSAGE_ID_CREATEGEOMETRYSHADERWITHSTREAMOUTPUT_INVALIDGAPDEFINITION) \
    row(D3D11_MESSAGE_ID_CREATEGEOMETRYSHADERWITHSTREAMOUTPUT_REPEATEDOUTPUT) \
    row(D3D11_MESSAGE_ID_CREATEGEOMETRYSHADERWITHSTREAMOUTPUT_INVALIDOUTPUTSTREAMSTRIDE) \
    row(D3D11_MESSAGE_ID_CREATEGEOMETRYSHADERWITHSTREAMOUTPUT_MISSINGSEMANTIC) row(D3D11_MESSAGE_ID_CREATEGEOMETRYSHADERWITHSTREAMOUTPUT_MASKMISMATCH) \
    row(D3D11_MESSAGE_ID_CREATEGEOMETRYSHADERWITHSTREAMOUTPUT_CANTHAVEONLYGAPS) \
    row(D3D11_MESSAGE_ID_CREATEGEOMETRYSHADERWITHSTREAMOUTPUT_DECLTOOCOMPLEX) \
    row(D3D11_MESSAGE_ID_CREATEGEOMETRYSHADERWITHSTREAMOUTPUT_MISSINGOUTPUTSIGNATURE) row(D3D11_MESSAGE_ID_CREATEPIXELSHADER_OUTOFMEMORY) \
    row(D3D11_MESSAGE_ID_CREATEPIXELSHADER_INVALIDSHADERBYTECODE) row(D3D11_MESSAGE_ID_CREATEPIXELSHADER_INVALIDSHADERTYPE) \
    row(D3D11_MESSAGE_ID_CREATERASTERIZERSTATE_INVALIDFILLMODE) row(D3D11_MESSAGE_ID_CREATERASTERIZERSTATE_INVALIDCULLMODE) \
    row(D3D11_MESSAGE_ID_CREATERASTERIZERSTATE_INVALIDDEPTHBIASCLAMP) row(D3D11_MESSAGE_ID_CREATERASTERIZERSTATE_INVALIDSLOPESCALEDDEPTHBIAS) \
    row(D3D11_MESSAGE_ID_CREATERASTERIZERSTATE_TOOMANYOBJECTS) row(D3D11_MESSAGE_ID_CREATERASTERIZERSTATE_NULLDESC) \
    row(D3D11_MESSAGE_ID_CREATEDEPTHSTENCILSTATE_INVALIDDEPTHWRITEMASK) row(D3D11_MESSAGE_ID_CREATEDEPTHSTENCILSTATE_INVALIDDEPTHFUNC) \
    row(D3D11_MESSAGE_ID_CREATEDEPTHSTENCILSTATE_INVALIDFRONTFACESTENCILFAILOP) \
    row(D3D11_MESSAGE_ID_CREATEDEPTHSTENCILSTATE_INVALIDFRONTFACESTENCILZFAILOP) \
    row(D3D11_MESSAGE_ID_CREATEDEPTHSTENCILSTATE_INVALIDFRONTFACESTENCILPASSOP) \
    row(D3D11_MESSAGE_ID_CREATEDEPTHSTENCILSTATE_INVALIDFRONTFACESTENCILFUNC) \
    row(D3D11_MESSAGE_ID_CREATEDEPTHSTENCILSTATE_INVALIDBACKFACESTENCILFAILOP) \
    row(D3D11_MESSAGE_ID_CREATEDEPTHSTENCILSTATE_INVALIDBACKFACESTENCILZFAILOP) \
    row(D3D11_MESSAGE_ID_CREATEDEPTHSTENCILSTATE_INVALIDBACKFACESTENCILPASSOP) \
    row(D3D11_MESSAGE_ID_CREATEDEPTHSTENCILSTATE_INVALIDBACKFACESTENCILFUNC) row(D3D11_MESSAGE_ID_CREATEDEPTHSTENCILSTATE_TOOMANYOBJECTS) \
    row(D3D11_MESSAGE_ID_CREATEDEPTHSTENCILSTATE_NULLDESC) row(D3D11_MESSAGE_ID_CREATEBLENDSTATE_INVALIDSRCBLEND) \
    row(D3D11_MESSAGE_ID_CREATEBLENDSTATE_INVALIDDESTBLEND) row(D3D11_MESSAGE_ID_CREATEBLENDSTATE_INVALIDBLENDOP) \
    row(D3D11_MESSAGE_ID_CREATEBLENDSTATE_INVALIDSRCBLENDALPHA) row(D3D11_MESSAGE_ID_CREATEBLENDSTATE_INVALIDDESTBLENDALPHA) \
    row(D3D11_MESSAGE_ID_CREATEBLENDSTATE_INVALIDBLENDOPALPHA) row(D3D11_MESSAGE_ID_CREATEBLENDSTATE_INVALIDRENDERTARGETWRITEMASK) \
    row(D3D11_MESSAGE_ID_CREATEBLENDSTATE_TOOMANYOBJECTS) row(D3D11_MESSAGE_ID_CREATEBLENDSTATE_NULLDESC) \
    row(D3D11_MESSAGE_ID_CREATESAMPLERSTATE_INVALIDFILTER) row(D3D11_MESSAGE_ID_CREATESAMPLERSTATE_INVALIDADDRESSU) \
    row(D3D11_MESSAGE_ID_CREATESAMPLERSTATE_INVALIDADDRESSV) row(D3D11_MESSAGE_ID_CREATESAMPLERSTATE_INVALIDADDRESSW) \
    row(D3D11_MESSAGE_ID_CREATESAMPLERSTATE_INVALIDMIPLODBIAS) row(D3D11_MESSAGE_ID_CREATESAMPLERSTATE_INVALIDMAXANISOTROPY) \
    row(D3D11_MESSAGE_ID_CREATESAMPLERSTATE_INVALIDCOMPARISONFUNC) row(D3D11_MESSAGE_ID_CREATESAMPLERSTATE_INVALIDMINLOD) \
    row(D3D11_MESSAGE_ID_CREATESAMPLERSTATE_INVALIDMAXLOD) row(D3D11_MESSAGE_ID_CREATESAMPLERSTATE_TOOMANYOBJECTS) \
    row(D3D11_MESSAGE_ID_CREATESAMPLERSTATE_NULLDESC) row(D3D11_MESSAGE_ID_CREATEQUERYORPREDICATE_INVALIDQUERY) \
    row(D3D11_MESSAGE_ID_CREATEQUERYORPREDICATE_INVALIDMISCFLAGS) row(D3D11_MESSAGE_ID_CREATEQUERYORPREDICATE_UNEXPECTEDMISCFLAG) \
    row(D3D11_MESSAGE_ID_CREATEQUERYORPREDICATE_NULLDESC) row(D3D11_MESSAGE_ID_DEVICE_IASETPRIMITIVETOPOLOGY_TOPOLOGY_UNRECOGNIZED) \
    row(D3D11_MESSAGE_ID_DEVICE_IASETPRIMITIVETOPOLOGY_TOPOLOGY_UNDEFINED) row(D3D11_MESSAGE_ID_IASETVERTEXBUFFERS_INVALIDBUFFER) \
    row(D3D11_MESSAGE_ID_DEVICE_IASETVERTEXBUFFERS_OFFSET_TOO_LARGE) row(D3D11_MESSAGE_ID_DEVICE_IASETVERTEXBUFFERS_BUFFERS_EMPTY) \
    row(D3D11_MESSAGE_ID_IASETINDEXBUFFER_INVALIDBUFFER) row(D3D11_MESSAGE_ID_DEVICE_IASETINDEXBUFFER_FORMAT_INVALID) \
    row(D3D11_MESSAGE_ID_DEVICE_IASETINDEXBUFFER_OFFSET_TOO_LARGE) row(D3D11_MESSAGE_ID_DEVICE_IASETINDEXBUFFER_OFFSET_UNALIGNED) \
    row(D3D11_MESSAGE_ID_DEVICE_VSSETSHADERRESOURCES_VIEWS_EMPTY) row(D3D11_MESSAGE_ID_VSSETCONSTANTBUFFERS_INVALIDBUFFER) \
    row(D3D11_MESSAGE_ID_DEVICE_VSSETCONSTANTBUFFERS_BUFFERS_EMPTY) row(D3D11_MESSAGE_ID_DEVICE_VSSETSAMPLERS_SAMPLERS_EMPTY) \
    row(D3D11_MESSAGE_ID_DEVICE_GSSETSHADERRESOURCES_VIEWS_EMPTY) row(D3D11_MESSAGE_ID_GSSETCONSTANTBUFFERS_INVALIDBUFFER) \
    row(D3D11_MESSAGE_ID_DEVICE_GSSETCONSTANTBUFFERS_BUFFERS_EMPTY) row(D3D11_MESSAGE_ID_DEVICE_GSSETSAMPLERS_SAMPLERS_EMPTY) \
    row(D3D11_MESSAGE_ID_SOSETTARGETS_INVALIDBUFFER) row(D3D11_MESSAGE_ID_DEVICE_SOSETTARGETS_OFFSET_UNALIGNED) \
    row(D3D11_MESSAGE_ID_DEVICE_PSSETSHADERRESOURCES_VIEWS_EMPTY) row(D3D11_MESSAGE_ID_PSSETCONSTANTBUFFERS_INVALIDBUFFER) \
    row(D3D11_MESSAGE_ID_DEVICE_PSSETCONSTANTBUFFERS_BUFFERS_EMPTY) row(D3D11_MESSAGE_ID_DEVICE_PSSETSAMPLERS_SAMPLERS_EMPTY) \
    row(D3D11_MESSAGE_ID_DEVICE_RSSETVIEWPORTS_INVALIDVIEWPORT) row(D3D11_MESSAGE_ID_DEVICE_RSSETSCISSORRECTS_INVALIDSCISSOR) \
    row(D3D11_MESSAGE_ID_CLEARRENDERTARGETVIEW_DENORMFLUSH) row(D3D11_MESSAGE_ID_CLEARDEPTHSTENCILVIEW_DENORMFLUSH) \
    row(D3D11_MESSAGE_ID_CLEARDEPTHSTENCILVIEW_INVALID) row(D3D11_MESSAGE_ID_DEVICE_IAGETVERTEXBUFFERS_BUFFERS_EMPTY) \
    row(D3D11_MESSAGE_ID_DEVICE_VSGETSHADERRESOURCES_VIEWS_EMPTY) row(D3D11_MESSAGE_ID_DEVICE_VSGETCONSTANTBUFFERS_BUFFERS_EMPTY) \
    row(D3D11_MESSAGE_ID_DEVICE_VSGETSAMPLERS_SAMPLERS_EMPTY) row(D3D11_MESSAGE_ID_DEVICE_GSGETSHADERRESOURCES_VIEWS_EMPTY) \
    row(D3D11_MESSAGE_ID_DEVICE_GSGETCONSTANTBUFFERS_BUFFERS_EMPTY) row(D3D11_MESSAGE_ID_DEVICE_GSGETSAMPLERS_SAMPLERS_EMPTY) \
    row(D3D11_MESSAGE_ID_DEVICE_SOGETTARGETS_BUFFERS_EMPTY) row(D3D11_MESSAGE_ID_DEVICE_PSGETSHADERRESOURCES_VIEWS_EMPTY) \
    row(D3D11_MESSAGE_ID_DEVICE_PSGETCONSTANTBUFFERS_BUFFERS_EMPTY) row(D3D11_MESSAGE_ID_DEVICE_PSGETSAMPLERS_SAMPLERS_EMPTY) \
    row(D3D11_MESSAGE_ID_DEVICE_RSGETVIEWPORTS_VIEWPORTS_EMPTY) row(D3D11_MESSAGE_ID_DEVICE_RSGETSCISSORRECTS_RECTS_EMPTY) \
    row(D3D11_MESSAGE_ID_DEVICE_GENERATEMIPS_RESOURCE_INVALID) row(D3D11_MESSAGE_ID_COPYSUBRESOURCEREGION_INVALIDDESTINATIONSUBRESOURCE) \
    row(D3D11_MESSAGE_ID_COPYSUBRESOURCEREGION_INVALIDSOURCESUBRESOURCE) row(D3D11_MESSAGE_ID_COPYSUBRESOURCEREGION_INVALIDSOURCEBOX) \
    row(D3D11_MESSAGE_ID_COPYSUBRESOURCEREGION_INVALIDSOURCE) row(D3D11_MESSAGE_ID_COPYSUBRESOURCEREGION_INVALIDDESTINATIONSTATE) \
    row(D3D11_MESSAGE_ID_COPYSUBRESOURCEREGION_INVALIDSOURCESTATE) row(D3D11_MESSAGE_ID_COPYRESOURCE_INVALIDSOURCE) \
    row(D3D11_MESSAGE_ID_COPYRESOURCE_INVALIDDESTINATIONSTATE) row(D3D11_MESSAGE_ID_COPYRESOURCE_INVALIDSOURCESTATE) \
    row(D3D11_MESSAGE_ID_UPDATESUBRESOURCE_INVALIDDESTINATIONSUBRESOURCE) row(D3D11_MESSAGE_ID_UPDATESUBRESOURCE_INVALIDDESTINATIONBOX) \
    row(D3D11_MESSAGE_ID_UPDATESUBRESOURCE_INVALIDDESTINATIONSTATE) row(D3D11_MESSAGE_ID_DEVICE_RESOLVESUBRESOURCE_DESTINATION_INVALID) \
    row(D3D11_MESSAGE_ID_DEVICE_RESOLVESUBRESOURCE_DESTINATION_SUBRESOURCE_INVALID) row(D3D11_MESSAGE_ID_DEVICE_RESOLVESUBRESOURCE_SOURCE_INVALID) \
    row(D3D11_MESSAGE_ID_DEVICE_RESOLVESUBRESOURCE_SOURCE_SUBRESOURCE_INVALID) row(D3D11_MESSAGE_ID_DEVICE_RESOLVESUBRESOURCE_FORMAT_INVALID) \
    row(D3D11_MESSAGE_ID_BUFFER_MAP_INVALIDMAPTYPE) row(D3D11_MESSAGE_ID_BUFFER_MAP_INVALIDFLAGS) row(D3D11_MESSAGE_ID_BUFFER_MAP_ALREADYMAPPED) \
    row(D3D11_MESSAGE_ID_BUFFER_MAP_DEVICEREMOVED_RETURN) row(D3D11_MESSAGE_ID_BUFFER_UNMAP_NOTMAPPED) \
    row(D3D11_MESSAGE_ID_TEXTURE1D_MAP_INVALIDMAPTYPE) row(D3D11_MESSAGE_ID_TEXTURE1D_MAP_INVALIDSUBRESOURCE) \
    row(D3D11_MESSAGE_ID_TEXTURE1D_MAP_INVALIDFLAGS) row(D3D11_MESSAGE_ID_TEXTURE1D_MAP_ALREADYMAPPED) \
    row(D3D11_MESSAGE_ID_TEXTURE1D_MAP_DEVICEREMOVED_RETURN) row(D3D11_MESSAGE_ID_TEXTURE1D_UNMAP_INVALIDSUBRESOURCE) \
    row(D3D11_MESSAGE_ID_TEXTURE1D_UNMAP_NOTMAPPED) row(D3D11_MESSAGE_ID_TEXTURE2D_MAP_INVALIDMAPTYPE) \
    row(D3D11_MESSAGE_ID_TEXTURE2D_MAP_INVALIDSUBRESOURCE) row(D3D11_MESSAGE_ID_TEXTURE2D_MAP_INVALIDFLAGS) \
    row(D3D11_MESSAGE_ID_TEXTURE2D_MAP_ALREADYMAPPED) row(D3D11_MESSAGE_ID_TEXTURE2D_MAP_DEVICEREMOVED_RETURN) \
    row(D3D11_MESSAGE_ID_TEXTURE2D_UNMAP_INVALIDSUBRESOURCE) row(D3D11_MESSAGE_ID_TEXTURE2D_UNMAP_NOTMAPPED) \
    row(D3D11_MESSAGE_ID_TEXTURE3D_MAP_INVALIDMAPTYPE) row(D3D11_MESSAGE_ID_TEXTURE3D_MAP_INVALIDSUBRESOURCE) \
    row(D3D11_MESSAGE_ID_TEXTURE3D_MAP_INVALIDFLAGS) row(D3D11_MESSAGE_ID_TEXTURE3D_MAP_ALREADYMAPPED) \
    row(D3D11_MESSAGE_ID_TEXTURE3D_MAP_DEVICEREMOVED_RETURN) row(D3D11_MESSAGE_ID_TEXTURE3D_UNMAP_INVALIDSUBRESOURCE) \
    row(D3D11_MESSAGE_ID_TEXTURE3D_UNMAP_NOTMAPPED) row(D3D11_MESSAGE_ID_CHECKFORMATSUPPORT_FORMAT_DEPRECATED) \
    row(D3D11_MESSAGE_ID_CHECKMULTISAMPLEQUALITYLEVELS_FORMAT_DEPRECATED) row(D3D11_MESSAGE_ID_SETEXCEPTIONMODE_UNRECOGNIZEDFLAGS) \
    row(D3D11_MESSAGE_ID_SETEXCEPTIONMODE_INVALIDARG_RETURN) row(D3D11_MESSAGE_ID_SETEXCEPTIONMODE_DEVICEREMOVED_RETURN) \
    row(D3D11_MESSAGE_ID_REF_SIMULATING_INFINITELY_FAST_HARDWARE) row(D3D11_MESSAGE_ID_REF_THREADING_MODE) \
    row(D3D11_MESSAGE_ID_REF_UMDRIVER_EXCEPTION) row(D3D11_MESSAGE_ID_REF_KMDRIVER_EXCEPTION) row(D3D11_MESSAGE_ID_REF_HARDWARE_EXCEPTION) \
    row(D3D11_MESSAGE_ID_REF_ACCESSING_INDEXABLE_TEMP_OUT_OF_RANGE) row(D3D11_MESSAGE_ID_REF_PROBLEM_PARSING_SHADER) \
    row(D3D11_MESSAGE_ID_REF_OUT_OF_MEMORY) row(D3D11_MESSAGE_ID_REF_INFO) row(D3D11_MESSAGE_ID_DEVICE_DRAW_VERTEXPOS_OVERFLOW) \
    row(D3D11_MESSAGE_ID_DEVICE_DRAWINDEXED_INDEXPOS_OVERFLOW) row(D3D11_MESSAGE_ID_DEVICE_DRAWINSTANCED_VERTEXPOS_OVERFLOW) \
    row(D3D11_MESSAGE_ID_DEVICE_DRAWINSTANCED_INSTANCEPOS_OVERFLOW) row(D3D11_MESSAGE_ID_DEVICE_DRAWINDEXEDINSTANCED_INSTANCEPOS_OVERFLOW) \
    row(D3D11_MESSAGE_ID_DEVICE_DRAWINDEXEDINSTANCED_INDEXPOS_OVERFLOW) row(D3D11_MESSAGE_ID_DEVICE_DRAW_VERTEX_SHADER_NOT_SET) \
    row(D3D11_MESSAGE_ID_DEVICE_SHADER_LINKAGE_SEMANTICNAME_NOT_FOUND) row(D3D11_MESSAGE_ID_DEVICE_SHADER_LINKAGE_REGISTERINDEX) \
    row(D3D11_MESSAGE_ID_DEVICE_SHADER_LINKAGE_COMPONENTTYPE) row(D3D11_MESSAGE_ID_DEVICE_SHADER_LINKAGE_REGISTERMASK) \
    row(D3D11_MESSAGE_ID_DEVICE_SHADER_LINKAGE_SYSTEMVALUE) row(D3D11_MESSAGE_ID_DEVICE_SHADER_LINKAGE_NEVERWRITTEN_ALWAYSREADS) \
    row(D3D11_MESSAGE_ID_DEVICE_DRAW_VERTEX_BUFFER_NOT_SET) row(D3D11_MESSAGE_ID_DEVICE_DRAW_INPUTLAYOUT_NOT_SET) \
    row(D3D11_MESSAGE_ID_DEVICE_DRAW_CONSTANT_BUFFER_NOT_SET) row(D3D11_MESSAGE_ID_DEVICE_DRAW_CONSTANT_BUFFER_TOO_SMALL) \
    row(D3D11_MESSAGE_ID_DEVICE_DRAW_SAMPLER_NOT_SET) row(D3D11_MESSAGE_ID_DEVICE_DRAW_SHADERRESOURCEVIEW_NOT_SET) \
    row(D3D11_MESSAGE_ID_DEVICE_DRAW_VIEW_DIMENSION_MISMATCH) row(D3D11_MESSAGE_ID_DEVICE_DRAW_VERTEX_BUFFER_STRIDE_TOO_SMALL) \
    row(D3D11_MESSAGE_ID_DEVICE_DRAW_VERTEX_BUFFER_TOO_SMALL) row(D3D11_MESSAGE_ID_DEVICE_DRAW_INDEX_BUFFER_NOT_SET) \
    row(D3D11_MESSAGE_ID_DEVICE_DRAW_INDEX_BUFFER_FORMAT_INVALID) row(D3D11_MESSAGE_ID_DEVICE_DRAW_INDEX_BUFFER_TOO_SMALL) \
    row(D3D11_MESSAGE_ID_DEVICE_DRAW_GS_INPUT_PRIMITIVE_MISMATCH) row(D3D11_MESSAGE_ID_DEVICE_DRAW_RESOURCE_RETURN_TYPE_MISMATCH) \
    row(D3D11_MESSAGE_ID_DEVICE_DRAW_POSITION_NOT_PRESENT) row(D3D11_MESSAGE_ID_DEVICE_DRAW_OUTPUT_STREAM_NOT_SET) \
    row(D3D11_MESSAGE_ID_DEVICE_DRAW_BOUND_RESOURCE_MAPPED) row(D3D11_MESSAGE_ID_DEVICE_DRAW_INVALID_PRIMITIVETOPOLOGY) \
    row(D3D11_MESSAGE_ID_DEVICE_DRAW_VERTEX_OFFSET_UNALIGNED) row(D3D11_MESSAGE_ID_DEVICE_DRAW_VERTEX_STRIDE_UNALIGNED) \
    row(D3D11_MESSAGE_ID_DEVICE_DRAW_INDEX_OFFSET_UNALIGNED) row(D3D11_MESSAGE_ID_DEVICE_DRAW_OUTPUT_STREAM_OFFSET_UNALIGNED) \
    row(D3D11_MESSAGE_ID_DEVICE_DRAW_RESOURCE_FORMAT_LD_UNSUPPORTED) row(D3D11_MESSAGE_ID_DEVICE_DRAW_RESOURCE_FORMAT_SAMPLE_UNSUPPORTED) \
    row(D3D11_MESSAGE_ID_DEVICE_DRAW_RESOURCE_FORMAT_SAMPLE_C_UNSUPPORTED) row(D3D11_MESSAGE_ID_DEVICE_DRAW_RESOURCE_MULTISAMPLE_UNSUPPORTED) \
    row(D3D11_MESSAGE_ID_DEVICE_DRAW_SO_TARGETS_BOUND_WITHOUT_SOURCE) row(D3D11_MESSAGE_ID_DEVICE_DRAW_SO_STRIDE_LARGER_THAN_BUFFER) \
    row(D3D11_MESSAGE_ID_DEVICE_DRAW_OM_RENDER_TARGET_DOES_NOT_SUPPORT_BLENDING) \
    row(D3D11_MESSAGE_ID_DEVICE_DRAW_OM_DUAL_SOURCE_BLENDING_CAN_ONLY_HAVE_RENDER_TARGET_0) row(D3D11_MESSAGE_ID_DEVICE_REMOVAL_PROCESS_AT_FAULT) \
    row(D3D11_MESSAGE_ID_DEVICE_REMOVAL_PROCESS_POSSIBLY_AT_FAULT) row(D3D11_MESSAGE_ID_DEVICE_REMOVAL_PROCESS_NOT_AT_FAULT) \
    row(D3D11_MESSAGE_ID_DEVICE_OPEN_SHARED_RESOURCE_INVALIDARG_RETURN) row(D3D11_MESSAGE_ID_DEVICE_OPEN_SHARED_RESOURCE_OUTOFMEMORY_RETURN) \
    row(D3D11_MESSAGE_ID_DEVICE_OPEN_SHARED_RESOURCE_BADINTERFACE_RETURN) row(D3D11_MESSAGE_ID_DEVICE_DRAW_VIEWPORT_NOT_SET) \
    row(D3D11_MESSAGE_ID_CREATEINPUTLAYOUT_TRAILING_DIGIT_IN_SEMANTIC) \
    row(D3D11_MESSAGE_ID_CREATEGEOMETRYSHADERWITHSTREAMOUTPUT_TRAILING_DIGIT_IN_SEMANTIC) row(D3D11_MESSAGE_ID_DEVICE_RSSETVIEWPORTS_DENORMFLUSH) \
    row(D3D11_MESSAGE_ID_OMSETRENDERTARGETS_INVALIDVIEW) row(D3D11_MESSAGE_ID_DEVICE_SETTEXTFILTERSIZE_INVALIDDIMENSIONS) \
    row(D3D11_MESSAGE_ID_DEVICE_DRAW_SAMPLER_MISMATCH) row(D3D11_MESSAGE_ID_CREATEINPUTLAYOUT_TYPE_MISMATCH) \
    row(D3D11_MESSAGE_ID_BLENDSTATE_GETDESC_LEGACY) row(D3D11_MESSAGE_ID_SHADERRESOURCEVIEW_GETDESC_LEGACY) \
    row(D3D11_MESSAGE_ID_CREATEQUERY_OUTOFMEMORY_RETURN) row(D3D11_MESSAGE_ID_CREATEPREDICATE_OUTOFMEMORY_RETURN) \
    row(D3D11_MESSAGE_ID_CREATECOUNTER_OUTOFRANGE_COUNTER) row(D3D11_MESSAGE_ID_CREATECOUNTER_SIMULTANEOUS_ACTIVE_COUNTERS_EXHAUSTED) \
    row(D3D11_MESSAGE_ID_CREATECOUNTER_UNSUPPORTED_WELLKNOWN_COUNTER) row(D3D11_MESSAGE_ID_CREATECOUNTER_OUTOFMEMORY_RETURN) \
    row(D3D11_MESSAGE_ID_CREATECOUNTER_NONEXCLUSIVE_RETURN) row(D3D11_MESSAGE_ID_CREATECOUNTER_NULLDESC) \
    row(D3D11_MESSAGE_ID_CHECKCOUNTER_OUTOFRANGE_COUNTER) row(D3D11_MESSAGE_ID_CHECKCOUNTER_UNSUPPORTED_WELLKNOWN_COUNTER) \
    row(D3D11_MESSAGE_ID_SETPREDICATION_INVALID_PREDICATE_STATE) row(D3D11_MESSAGE_ID_QUERY_BEGIN_UNSUPPORTED) \
    row(D3D11_MESSAGE_ID_PREDICATE_BEGIN_DURING_PREDICATION) row(D3D11_MESSAGE_ID_QUERY_BEGIN_DUPLICATE) \
    row(D3D11_MESSAGE_ID_QUERY_BEGIN_ABANDONING_PREVIOUS_RESULTS) row(D3D11_MESSAGE_ID_PREDICATE_END_DURING_PREDICATION) \
    row(D3D11_MESSAGE_ID_QUERY_END_ABANDONING_PREVIOUS_RESULTS) row(D3D11_MESSAGE_ID_QUERY_END_WITHOUT_BEGIN) \
    row(D3D11_MESSAGE_ID_QUERY_GETDATA_INVALID_DATASIZE) row(D3D11_MESSAGE_ID_QUERY_GETDATA_INVALID_FLAGS) \
    row(D3D11_MESSAGE_ID_QUERY_GETDATA_INVALID_CALL) row(D3D11_MESSAGE_ID_DEVICE_DRAW_PS_OUTPUT_TYPE_MISMATCH) \
    row(D3D11_MESSAGE_ID_DEVICE_DRAW_RESOURCE_FORMAT_GATHER_UNSUPPORTED) row(D3D11_MESSAGE_ID_DEVICE_DRAW_INVALID_USE_OF_CENTER_MULTISAMPLE_PATTERN) \
    row(D3D11_MESSAGE_ID_DEVICE_IASETVERTEXBUFFERS_STRIDE_TOO_LARGE) row(D3D11_MESSAGE_ID_DEVICE_IASETVERTEXBUFFERS_INVALIDRANGE) \
    row(D3D11_MESSAGE_ID_CREATEINPUTLAYOUT_EMPTY_LAYOUT) row(D3D11_MESSAGE_ID_DEVICE_DRAW_RESOURCE_SAMPLE_COUNT_MISMATCH) \
    row(D3D11_MESSAGE_ID_LIVE_OBJECT_SUMMARY) row(D3D11_MESSAGE_ID_LIVE_BUFFER) row(D3D11_MESSAGE_ID_LIVE_TEXTURE1D) \
    row(D3D11_MESSAGE_ID_LIVE_TEXTURE2D) row(D3D11_MESSAGE_ID_LIVE_TEXTURE3D) row(D3D11_MESSAGE_ID_LIVE_SHADERRESOURCEVIEW) \
    row(D3D11_MESSAGE_ID_LIVE_RENDERTARGETVIEW) row(D3D11_MESSAGE_ID_LIVE_DEPTHSTENCILVIEW) row(D3D11_MESSAGE_ID_LIVE_VERTEXSHADER) \
    row(D3D11_MESSAGE_ID_LIVE_GEOMETRYSHADER) row(D3D11_MESSAGE_ID_LIVE_PIXELSHADER) row(D3D11_MESSAGE_ID_LIVE_INPUTLAYOUT) \
    row(D3D11_MESSAGE_ID_LIVE_SAMPLER) row(D3D11_MESSAGE_ID_LIVE_BLENDSTATE) row(D3D11_MESSAGE_ID_LIVE_DEPTHSTENCILSTATE) \
    row(D3D11_MESSAGE_ID_LIVE_RASTERIZERSTATE) row(D3D11_MESSAGE_ID_LIVE_QUERY) row(D3D11_MESSAGE_ID_LIVE_PREDICATE) \
    row(D3D11_MESSAGE_ID_LIVE_COUNTER) row(D3D11_MESSAGE_ID_LIVE_DEVICE) row(D3D11_MESSAGE_ID_LIVE_SWAPCHAIN) row(D3D11_MESSAGE_ID_D3D10_MESSAGES_END) \
    row(D3D11_MESSAGE_ID_D3D10L9_MESSAGES_START) row(D3D11_MESSAGE_ID_CREATEDEPTHSTENCILSTATE_STENCIL_NO_TWO_SIDED) \
    row(D3D11_MESSAGE_ID_CREATERASTERIZERSTATE_DepthBiasClamp_NOT_SUPPORTED) row(D3D11_MESSAGE_ID_CREATESAMPLERSTATE_NO_COMPARISON_SUPPORT) \
    row(D3D11_MESSAGE_ID_CREATESAMPLERSTATE_EXCESSIVE_ANISOTROPY) row(D3D11_MESSAGE_ID_CREATESAMPLERSTATE_BORDER_OUT_OF_RANGE) \
    row(D3D11_MESSAGE_ID_VSSETSAMPLERS_NOT_SUPPORTED) row(D3D11_MESSAGE_ID_VSSETSAMPLERS_TOO_MANY_SAMPLERS) \
    row(D3D11_MESSAGE_ID_PSSETSAMPLERS_TOO_MANY_SAMPLERS) row(D3D11_MESSAGE_ID_CREATERESOURCE_NO_ARRAYS) \
    row(D3D11_MESSAGE_ID_CREATERESOURCE_NO_VB_AND_IB_BIND) row(D3D11_MESSAGE_ID_CREATERESOURCE_NO_TEXTURE_1D) \
    row(D3D11_MESSAGE_ID_CREATERESOURCE_DIMENSION_OUT_OF_RANGE) row(D3D11_MESSAGE_ID_CREATERESOURCE_NOT_BINDABLE_AS_SHADER_RESOURCE) \
    row(D3D11_MESSAGE_ID_OMSETRENDERTARGETS_TOO_MANY_RENDER_TARGETS) row(D3D11_MESSAGE_ID_OMSETRENDERTARGETS_NO_DIFFERING_BIT_DEPTHS) \
    row(D3D11_MESSAGE_ID_IASETVERTEXBUFFERS_BAD_BUFFER_INDEX) row(D3D11_MESSAGE_ID_DEVICE_RSSETVIEWPORTS_TOO_MANY_VIEWPORTS) \
    row(D3D11_MESSAGE_ID_DEVICE_IASETPRIMITIVETOPOLOGY_ADJACENCY_UNSUPPORTED) row(D3D11_MESSAGE_ID_DEVICE_RSSETSCISSORRECTS_TOO_MANY_SCISSORS) \
    row(D3D11_MESSAGE_ID_COPYRESOURCE_ONLY_TEXTURE_2D_WITHIN_GPU_MEMORY) row(D3D11_MESSAGE_ID_COPYRESOURCE_NO_TEXTURE_3D_READBACK) \
    row(D3D11_MESSAGE_ID_COPYRESOURCE_NO_TEXTURE_ONLY_READBACK) row(D3D11_MESSAGE_ID_CREATEINPUTLAYOUT_UNSUPPORTED_FORMAT) \
    row(D3D11_MESSAGE_ID_CREATEBLENDSTATE_NO_ALPHA_TO_COVERAGE) row(D3D11_MESSAGE_ID_CREATERASTERIZERSTATE_DepthClipEnable_MUST_BE_TRUE) \
    row(D3D11_MESSAGE_ID_DRAWINDEXED_STARTINDEXLOCATION_MUST_BE_POSITIVE) row(D3D11_MESSAGE_ID_CREATESHADERRESOURCEVIEW_MUST_USE_LOWEST_LOD) \
    row(D3D11_MESSAGE_ID_CREATESAMPLERSTATE_MINLOD_MUST_NOT_BE_FRACTIONAL) row(D3D11_MESSAGE_ID_CREATESAMPLERSTATE_MAXLOD_MUST_BE_FLT_MAX) \
    row(D3D11_MESSAGE_ID_CREATESHADERRESOURCEVIEW_FIRSTARRAYSLICE_MUST_BE_ZERO) row(D3D11_MESSAGE_ID_CREATESHADERRESOURCEVIEW_CUBES_MUST_HAVE_6_SIDES) \
    row(D3D11_MESSAGE_ID_CREATERESOURCE_NOT_BINDABLE_AS_RENDER_TARGET) row(D3D11_MESSAGE_ID_CREATERESOURCE_NO_DWORD_INDEX_BUFFER) \
    row(D3D11_MESSAGE_ID_CREATERESOURCE_MSAA_PRECLUDES_SHADER_RESOURCE) row(D3D11_MESSAGE_ID_CREATERESOURCE_PRESENTATION_PRECLUDES_SHADER_RESOURCE) \
    row(D3D11_MESSAGE_ID_CREATEBLENDSTATE_NO_INDEPENDENT_BLEND_ENABLE) row(D3D11_MESSAGE_ID_CREATEBLENDSTATE_NO_INDEPENDENT_WRITE_MASKS) \
    row(D3D11_MESSAGE_ID_CREATERESOURCE_NO_STREAM_OUT) row(D3D11_MESSAGE_ID_CREATERESOURCE_ONLY_VB_IB_FOR_BUFFERS) \
    row(D3D11_MESSAGE_ID_CREATERESOURCE_NO_AUTOGEN_FOR_VOLUMES) row(D3D11_MESSAGE_ID_CREATERESOURCE_DXGI_FORMAT_R8G8B8A8_CANNOT_BE_SHARED) \
    row(D3D11_MESSAGE_ID_VSSHADERRESOURCES_NOT_SUPPORTED) row(D3D11_MESSAGE_ID_GEOMETRY_SHADER_NOT_SUPPORTED) \
    row(D3D11_MESSAGE_ID_STREAM_OUT_NOT_SUPPORTED) row(D3D11_MESSAGE_ID_TEXT_FILTER_NOT_SUPPORTED) \
    row(D3D11_MESSAGE_ID_CREATEBLENDSTATE_NO_SEPARATE_ALPHA_BLEND) row(D3D11_MESSAGE_ID_CREATEBLENDSTATE_NO_MRT_BLEND) \
    row(D3D11_MESSAGE_ID_CREATEBLENDSTATE_OPERATION_NOT_SUPPORTED) row(D3D11_MESSAGE_ID_CREATESAMPLERSTATE_NO_MIRRORONCE) \
    row(D3D11_MESSAGE_ID_DRAWINSTANCED_NOT_SUPPORTED) row(D3D11_MESSAGE_ID_DRAWINDEXEDINSTANCED_NOT_SUPPORTED_BELOW_9_3) \
    row(D3D11_MESSAGE_ID_DRAWINDEXED_POINTLIST_UNSUPPORTED) row(D3D11_MESSAGE_ID_SETBLENDSTATE_SAMPLE_MASK_CANNOT_BE_ZERO) \
    row(D3D11_MESSAGE_ID_CREATERESOURCE_DIMENSION_EXCEEDS_FEATURE_LEVEL_DEFINITION) \
    row(D3D11_MESSAGE_ID_CREATERESOURCE_ONLY_SINGLE_MIP_LEVEL_DEPTH_STENCIL_SUPPORTED) row(D3D11_MESSAGE_ID_DEVICE_RSSETSCISSORRECTS_NEGATIVESCISSOR) \
    row(D3D11_MESSAGE_ID_SLOT_ZERO_MUST_BE_D3D10_INPUT_PER_VERTEX_DATA) row(D3D11_MESSAGE_ID_CREATERESOURCE_NON_POW_2_MIPMAP) \
    row(D3D11_MESSAGE_ID_CREATESAMPLERSTATE_BORDER_NOT_SUPPORTED) row(D3D11_MESSAGE_ID_OMSETRENDERTARGETS_NO_SRGB_MRT) \
    row(D3D11_MESSAGE_ID_COPYRESOURCE_NO_3D_MISMATCHED_UPDATES) row(D3D11_MESSAGE_ID_D3D10L9_MESSAGES_END) row(D3D11_MESSAGE_ID_D3D11_MESSAGES_START) \
    row(D3D11_MESSAGE_ID_CREATEDEPTHSTENCILVIEW_INVALIDFLAGS) row(D3D11_MESSAGE_ID_CREATEVERTEXSHADER_INVALIDCLASSLINKAGE) \
    row(D3D11_MESSAGE_ID_CREATEGEOMETRYSHADER_INVALIDCLASSLINKAGE) row(D3D11_MESSAGE_ID_CREATEGEOMETRYSHADERWITHSTREAMOUTPUT_INVALIDNUMSTREAMS) \
    row(D3D11_MESSAGE_ID_CREATEGEOMETRYSHADERWITHSTREAMOUTPUT_INVALIDSTREAMTORASTERIZER) \
    row(D3D11_MESSAGE_ID_CREATEGEOMETRYSHADERWITHSTREAMOUTPUT_UNEXPECTEDSTREAMS) \
    row(D3D11_MESSAGE_ID_CREATEGEOMETRYSHADERWITHSTREAMOUTPUT_INVALIDCLASSLINKAGE) row(D3D11_MESSAGE_ID_CREATEPIXELSHADER_INVALIDCLASSLINKAGE) \
    row(D3D11_MESSAGE_ID_CREATEDEFERREDCONTEXT_INVALID_COMMANDLISTFLAGS) row(D3D11_MESSAGE_ID_CREATEDEFERREDCONTEXT_SINGLETHREADED) \
    row(D3D11_MESSAGE_ID_CREATEDEFERREDCONTEXT_INVALIDARG_RETURN) row(D3D11_MESSAGE_ID_CREATEDEFERREDCONTEXT_INVALID_CALL_RETURN) \
    row(D3D11_MESSAGE_ID_CREATEDEFERREDCONTEXT_OUTOFMEMORY_RETURN) row(D3D11_MESSAGE_ID_FINISHDISPLAYLIST_ONIMMEDIATECONTEXT) \
    row(D3D11_MESSAGE_ID_FINISHDISPLAYLIST_OUTOFMEMORY_RETURN) row(D3D11_MESSAGE_ID_FINISHDISPLAYLIST_INVALID_CALL_RETURN) \
    row(D3D11_MESSAGE_ID_CREATEGEOMETRYSHADERWITHSTREAMOUTPUT_INVALIDSTREAM) \
    row(D3D11_MESSAGE_ID_CREATEGEOMETRYSHADERWITHSTREAMOUTPUT_UNEXPECTEDENTRIES) \
    row(D3D11_MESSAGE_ID_CREATEGEOMETRYSHADERWITHSTREAMOUTPUT_UNEXPECTEDSTRIDES) \
    row(D3D11_MESSAGE_ID_CREATEGEOMETRYSHADERWITHSTREAMOUTPUT_INVALIDNUMSTRIDES) row(D3D11_MESSAGE_ID_DEVICE_HSSETSHADERRESOURCES_HAZARD) \
    row(D3D11_MESSAGE_ID_DEVICE_HSSETCONSTANTBUFFERS_HAZARD) row(D3D11_MESSAGE_ID_HSSETSHADERRESOURCES_UNBINDDELETINGOBJECT) \
    row(D3D11_MESSAGE_ID_HSSETCONSTANTBUFFERS_UNBINDDELETINGOBJECT) row(D3D11_MESSAGE_ID_CREATEHULLSHADER_INVALIDCALL) \
    row(D3D11_MESSAGE_ID_CREATEHULLSHADER_OUTOFMEMORY) row(D3D11_MESSAGE_ID_CREATEHULLSHADER_INVALIDSHADERBYTECODE) \
    row(D3D11_MESSAGE_ID_CREATEHULLSHADER_INVALIDSHADERTYPE) row(D3D11_MESSAGE_ID_CREATEHULLSHADER_INVALIDCLASSLINKAGE) \
    row(D3D11_MESSAGE_ID_DEVICE_HSSETSHADERRESOURCES_VIEWS_EMPTY) row(D3D11_MESSAGE_ID_HSSETCONSTANTBUFFERS_INVALIDBUFFER) \
    row(D3D11_MESSAGE_ID_DEVICE_HSSETCONSTANTBUFFERS_BUFFERS_EMPTY) row(D3D11_MESSAGE_ID_DEVICE_HSSETSAMPLERS_SAMPLERS_EMPTY) \
    row(D3D11_MESSAGE_ID_DEVICE_HSGETSHADERRESOURCES_VIEWS_EMPTY) row(D3D11_MESSAGE_ID_DEVICE_HSGETCONSTANTBUFFERS_BUFFERS_EMPTY) \
    row(D3D11_MESSAGE_ID_DEVICE_HSGETSAMPLERS_SAMPLERS_EMPTY) row(D3D11_MESSAGE_ID_DEVICE_DSSETSHADERRESOURCES_HAZARD) \
    row(D3D11_MESSAGE_ID_DEVICE_DSSETCONSTANTBUFFERS_HAZARD) row(D3D11_MESSAGE_ID_DSSETSHADERRESOURCES_UNBINDDELETINGOBJECT) \
    row(D3D11_MESSAGE_ID_DSSETCONSTANTBUFFERS_UNBINDDELETINGOBJECT) row(D3D11_MESSAGE_ID_CREATEDOMAINSHADER_INVALIDCALL) \
    row(D3D11_MESSAGE_ID_CREATEDOMAINSHADER_OUTOFMEMORY) row(D3D11_MESSAGE_ID_CREATEDOMAINSHADER_INVALIDSHADERBYTECODE) \
    row(D3D11_MESSAGE_ID_CREATEDOMAINSHADER_INVALIDSHADERTYPE) row(D3D11_MESSAGE_ID_CREATEDOMAINSHADER_INVALIDCLASSLINKAGE) \
    row(D3D11_MESSAGE_ID_DEVICE_DSSETSHADERRESOURCES_VIEWS_EMPTY) row(D3D11_MESSAGE_ID_DSSETCONSTANTBUFFERS_INVALIDBUFFER) \
    row(D3D11_MESSAGE_ID_DEVICE_DSSETCONSTANTBUFFERS_BUFFERS_EMPTY) row(D3D11_MESSAGE_ID_DEVICE_DSSETSAMPLERS_SAMPLERS_EMPTY) \
    row(D3D11_MESSAGE_ID_DEVICE_DSGETSHADERRESOURCES_VIEWS_EMPTY) row(D3D11_MESSAGE_ID_DEVICE_DSGETCONSTANTBUFFERS_BUFFERS_EMPTY) \
    row(D3D11_MESSAGE_ID_DEVICE_DSGETSAMPLERS_SAMPLERS_EMPTY) row(D3D11_MESSAGE_ID_DEVICE_DRAW_HS_XOR_DS_MISMATCH) \
    row(D3D11_MESSAGE_ID_DEFERRED_CONTEXT_REMOVAL_PROCESS_AT_FAULT) row(D3D11_MESSAGE_ID_DEVICE_DRAWINDIRECT_INVALID_ARG_BUFFER) \
    row(D3D11_MESSAGE_ID_DEVICE_DRAWINDIRECT_OFFSET_UNALIGNED) row(D3D11_MESSAGE_ID_DEVICE_DRAWINDIRECT_OFFSET_OVERFLOW) \
    row(D3D11_MESSAGE_ID_RESOURCE_MAP_INVALIDMAPTYPE) row(D3D11_MESSAGE_ID_RESOURCE_MAP_INVALIDSUBRESOURCE) \
    row(D3D11_MESSAGE_ID_RESOURCE_MAP_INVALIDFLAGS) row(D3D11_MESSAGE_ID_RESOURCE_MAP_ALREADYMAPPED) \
    row(D3D11_MESSAGE_ID_RESOURCE_MAP_DEVICEREMOVED_RETURN) row(D3D11_MESSAGE_ID_RESOURCE_MAP_OUTOFMEMORY_RETURN) \
    row(D3D11_MESSAGE_ID_RESOURCE_MAP_WITHOUT_INITIAL_DISCARD) row(D3D11_MESSAGE_ID_RESOURCE_UNMAP_INVALIDSUBRESOURCE) \
    row(D3D11_MESSAGE_ID_RESOURCE_UNMAP_NOTMAPPED) row(D3D11_MESSAGE_ID_DEVICE_DRAW_RASTERIZING_CONTROL_POINTS) \
    row(D3D11_MESSAGE_ID_DEVICE_IASETPRIMITIVETOPOLOGY_TOPOLOGY_UNSUPPORTED) row(D3D11_MESSAGE_ID_DEVICE_DRAW_HS_DS_SIGNATURE_MISMATCH) \
    row(D3D11_MESSAGE_ID_DEVICE_DRAW_HULL_SHADER_INPUT_TOPOLOGY_MISMATCH) row(D3D11_MESSAGE_ID_DEVICE_DRAW_HS_DS_CONTROL_POINT_COUNT_MISMATCH) \
    row(D3D11_MESSAGE_ID_DEVICE_DRAW_HS_DS_TESSELLATOR_DOMAIN_MISMATCH) row(D3D11_MESSAGE_ID_CREATE_CONTEXT) row(D3D11_MESSAGE_ID_LIVE_CONTEXT) \
    row(D3D11_MESSAGE_ID_DESTROY_CONTEXT) row(D3D11_MESSAGE_ID_CREATE_BUFFER) row(D3D11_MESSAGE_ID_LIVE_BUFFER_WIN7) \
    row(D3D11_MESSAGE_ID_DESTROY_BUFFER) row(D3D11_MESSAGE_ID_CREATE_TEXTURE1D) row(D3D11_MESSAGE_ID_LIVE_TEXTURE1D_WIN7) \
    row(D3D11_MESSAGE_ID_DESTROY_TEXTURE1D) row(D3D11_MESSAGE_ID_CREATE_TEXTURE2D) row(D3D11_MESSAGE_ID_LIVE_TEXTURE2D_WIN7) \
    row(D3D11_MESSAGE_ID_DESTROY_TEXTURE2D) row(D3D11_MESSAGE_ID_CREATE_TEXTURE3D) row(D3D11_MESSAGE_ID_LIVE_TEXTURE3D_WIN7) \
    row(D3D11_MESSAGE_ID_DESTROY_TEXTURE3D) row(D3D11_MESSAGE_ID_CREATE_SHADERRESOURCEVIEW) row(D3D11_MESSAGE_ID_LIVE_SHADERRESOURCEVIEW_WIN7) \
    row(D3D11_MESSAGE_ID_DESTROY_SHADERRESOURCEVIEW) row(D3D11_MESSAGE_ID_CREATE_RENDERTARGETVIEW) row(D3D11_MESSAGE_ID_LIVE_RENDERTARGETVIEW_WIN7) \
    row(D3D11_MESSAGE_ID_DESTROY_RENDERTARGETVIEW) row(D3D11_MESSAGE_ID_CREATE_DEPTHSTENCILVIEW) row(D3D11_MESSAGE_ID_LIVE_DEPTHSTENCILVIEW_WIN7) \
    row(D3D11_MESSAGE_ID_DESTROY_DEPTHSTENCILVIEW) row(D3D11_MESSAGE_ID_CREATE_VERTEXSHADER) row(D3D11_MESSAGE_ID_LIVE_VERTEXSHADER_WIN7) \
    row(D3D11_MESSAGE_ID_DESTROY_VERTEXSHADER) row(D3D11_MESSAGE_ID_CREATE_HULLSHADER) row(D3D11_MESSAGE_ID_LIVE_HULLSHADER) \
    row(D3D11_MESSAGE_ID_DESTROY_HULLSHADER) row(D3D11_MESSAGE_ID_CREATE_DOMAINSHADER) row(D3D11_MESSAGE_ID_LIVE_DOMAINSHADER) \
    row(D3D11_MESSAGE_ID_DESTROY_DOMAINSHADER) row(D3D11_MESSAGE_ID_CREATE_GEOMETRYSHADER) row(D3D11_MESSAGE_ID_LIVE_GEOMETRYSHADER_WIN7) \
    row(D3D11_MESSAGE_ID_DESTROY_GEOMETRYSHADER) row(D3D11_MESSAGE_ID_CREATE_PIXELSHADER) row(D3D11_MESSAGE_ID_LIVE_PIXELSHADER_WIN7) \
    row(D3D11_MESSAGE_ID_DESTROY_PIXELSHADER) row(D3D11_MESSAGE_ID_CREATE_INPUTLAYOUT) row(D3D11_MESSAGE_ID_LIVE_INPUTLAYOUT_WIN7) \
    row(D3D11_MESSAGE_ID_DESTROY_INPUTLAYOUT) row(D3D11_MESSAGE_ID_CREATE_SAMPLER) row(D3D11_MESSAGE_ID_LIVE_SAMPLER_WIN7) \
    row(D3D11_MESSAGE_ID_DESTROY_SAMPLER) row(D3D11_MESSAGE_ID_CREATE_BLENDSTATE) row(D3D11_MESSAGE_ID_LIVE_BLENDSTATE_WIN7) \
    row(D3D11_MESSAGE_ID_DESTROY_BLENDSTATE) row(D3D11_MESSAGE_ID_CREATE_DEPTHSTENCILSTATE) row(D3D11_MESSAGE_ID_LIVE_DEPTHSTENCILSTATE_WIN7) \
    row(D3D11_MESSAGE_ID_DESTROY_DEPTHSTENCILSTATE) row(D3D11_MESSAGE_ID_CREATE_RASTERIZERSTATE) row(D3D11_MESSAGE_ID_LIVE_RASTERIZERSTATE_WIN7) \
    row(D3D11_MESSAGE_ID_DESTROY_RASTERIZERSTATE) row(D3D11_MESSAGE_ID_CREATE_QUERY) row(D3D11_MESSAGE_ID_LIVE_QUERY_WIN7) \
    row(D3D11_MESSAGE_ID_DESTROY_QUERY) row(D3D11_MESSAGE_ID_CREATE_PREDICATE) row(D3D11_MESSAGE_ID_LIVE_PREDICATE_WIN7) \
    row(D3D11_MESSAGE_ID_DESTROY_PREDICATE) row(D3D11_MESSAGE_ID_CREATE_COUNTER) row(D3D11_MESSAGE_ID_DESTROY_COUNTER) \
    row(D3D11_MESSAGE_ID_CREATE_COMMANDLIST) row(D3D11_MESSAGE_ID_LIVE_COMMANDLIST) row(D3D11_MESSAGE_ID_DESTROY_COMMANDLIST) \
    row(D3D11_MESSAGE_ID_CREATE_CLASSINSTANCE) row(D3D11_MESSAGE_ID_LIVE_CLASSINSTANCE) row(D3D11_MESSAGE_ID_DESTROY_CLASSINSTANCE) \
    row(D3D11_MESSAGE_ID_CREATE_CLASSLINKAGE) row(D3D11_MESSAGE_ID_LIVE_CLASSLINKAGE) row(D3D11_MESSAGE_ID_DESTROY_CLASSLINKAGE) \
    row(D3D11_MESSAGE_ID_LIVE_DEVICE_WIN7) row(D3D11_MESSAGE_ID_LIVE_OBJECT_SUMMARY_WIN7) row(D3D11_MESSAGE_ID_CREATE_COMPUTESHADER) \
    row(D3D11_MESSAGE_ID_LIVE_COMPUTESHADER) row(D3D11_MESSAGE_ID_DESTROY_COMPUTESHADER) row(D3D11_MESSAGE_ID_CREATE_UNORDEREDACCESSVIEW) \
    row(D3D11_MESSAGE_ID_LIVE_UNORDEREDACCESSVIEW) row(D3D11_MESSAGE_ID_DESTROY_UNORDEREDACCESSVIEW) \
    row(D3D11_MESSAGE_ID_DEVICE_SETSHADER_INTERFACES_FEATURELEVEL) row(D3D11_MESSAGE_ID_DEVICE_SETSHADER_INTERFACE_COUNT_MISMATCH) \
    row(D3D11_MESSAGE_ID_DEVICE_SETSHADER_INVALID_INSTANCE) row(D3D11_MESSAGE_ID_DEVICE_SETSHADER_INVALID_INSTANCE_INDEX) \
    row(D3D11_MESSAGE_ID_DEVICE_SETSHADER_INVALID_INSTANCE_TYPE) row(D3D11_MESSAGE_ID_DEVICE_SETSHADER_INVALID_INSTANCE_DATA) \
    row(D3D11_MESSAGE_ID_DEVICE_SETSHADER_UNBOUND_INSTANCE_DATA) row(D3D11_MESSAGE_ID_DEVICE_SETSHADER_INSTANCE_DATA_BINDINGS) \
    row(D3D11_MESSAGE_ID_DEVICE_CREATESHADER_CLASSLINKAGE_FULL) row(D3D11_MESSAGE_ID_DEVICE_CHECKFEATURESUPPORT_UNRECOGNIZED_FEATURE) \
    row(D3D11_MESSAGE_ID_DEVICE_CHECKFEATURESUPPORT_MISMATCHED_DATA_SIZE) row(D3D11_MESSAGE_ID_DEVICE_CHECKFEATURESUPPORT_INVALIDARG_RETURN) \
    row(D3D11_MESSAGE_ID_DEVICE_CSSETSHADERRESOURCES_HAZARD) row(D3D11_MESSAGE_ID_DEVICE_CSSETCONSTANTBUFFERS_HAZARD) \
    row(D3D11_MESSAGE_ID_CSSETSHADERRESOURCES_UNBINDDELETINGOBJECT) row(D3D11_MESSAGE_ID_CSSETCONSTANTBUFFERS_UNBINDDELETINGOBJECT) \
    row(D3D11_MESSAGE_ID_CREATECOMPUTESHADER_INVALIDCALL) row(D3D11_MESSAGE_ID_CREATECOMPUTESHADER_OUTOFMEMORY) \
    row(D3D11_MESSAGE_ID_CREATECOMPUTESHADER_INVALIDSHADERBYTECODE) row(D3D11_MESSAGE_ID_CREATECOMPUTESHADER_INVALIDSHADERTYPE) \
    row(D3D11_MESSAGE_ID_CREATECOMPUTESHADER_INVALIDCLASSLINKAGE) row(D3D11_MESSAGE_ID_DEVICE_CSSETSHADERRESOURCES_VIEWS_EMPTY) \
    row(D3D11_MESSAGE_ID_CSSETCONSTANTBUFFERS_INVALIDBUFFER) row(D3D11_MESSAGE_ID_DEVICE_CSSETCONSTANTBUFFERS_BUFFERS_EMPTY) \
    row(D3D11_MESSAGE_ID_DEVICE_CSSETSAMPLERS_SAMPLERS_EMPTY) row(D3D11_MESSAGE_ID_DEVICE_CSGETSHADERRESOURCES_VIEWS_EMPTY) \
    row(D3D11_MESSAGE_ID_DEVICE_CSGETCONSTANTBUFFERS_BUFFERS_EMPTY) row(D3D11_MESSAGE_ID_DEVICE_CSGETSAMPLERS_SAMPLERS_EMPTY) \
    row(D3D11_MESSAGE_ID_DEVICE_CREATEVERTEXSHADER_DOUBLEFLOATOPSNOTSUPPORTED) \
    row(D3D11_MESSAGE_ID_DEVICE_CREATEHULLSHADER_DOUBLEFLOATOPSNOTSUPPORTED) \
    row(D3D11_MESSAGE_ID_DEVICE_CREATEDOMAINSHADER_DOUBLEFLOATOPSNOTSUPPORTED) \
    row(D3D11_MESSAGE_ID_DEVICE_CREATEGEOMETRYSHADER_DOUBLEFLOATOPSNOTSUPPORTED) \
    row(D3D11_MESSAGE_ID_DEVICE_CREATEGEOMETRYSHADERWITHSTREAMOUTPUT_DOUBLEFLOATOPSNOTSUPPORTED) \
    row(D3D11_MESSAGE_ID_DEVICE_CREATEPIXELSHADER_DOUBLEFLOATOPSNOTSUPPORTED) \
    row(D3D11_MESSAGE_ID_DEVICE_CREATECOMPUTESHADER_DOUBLEFLOATOPSNOTSUPPORTED) row(D3D11_MESSAGE_ID_CREATEBUFFER_INVALIDSTRUCTURESTRIDE) \
    row(D3D11_MESSAGE_ID_CREATESHADERRESOURCEVIEW_INVALIDFLAGS) row(D3D11_MESSAGE_ID_CREATEUNORDEREDACCESSVIEW_INVALIDRESOURCE) \
    row(D3D11_MESSAGE_ID_CREATEUNORDEREDACCESSVIEW_INVALIDDESC) row(D3D11_MESSAGE_ID_CREATEUNORDEREDACCESSVIEW_INVALIDFORMAT) \
    row(D3D11_MESSAGE_ID_CREATEUNORDEREDACCESSVIEW_INVALIDDIMENSIONS) row(D3D11_MESSAGE_ID_CREATEUNORDEREDACCESSVIEW_UNRECOGNIZEDFORMAT) \
    row(D3D11_MESSAGE_ID_DEVICE_OMSETRENDERTARGETSANDUNORDEREDACCESSVIEWS_HAZARD) \
    row(D3D11_MESSAGE_ID_DEVICE_OMSETRENDERTARGETSANDUNORDEREDACCESSVIEWS_OVERLAPPING_OLD_SLOTS) \
    row(D3D11_MESSAGE_ID_DEVICE_OMSETRENDERTARGETSANDUNORDEREDACCESSVIEWS_NO_OP) row(D3D11_MESSAGE_ID_CSSETUNORDEREDACCESSVIEWS_UNBINDDELETINGOBJECT) \
    row(D3D11_MESSAGE_ID_PSSETUNORDEREDACCESSVIEWS_UNBINDDELETINGOBJECT) row(D3D11_MESSAGE_ID_CREATEUNORDEREDACCESSVIEW_INVALIDARG_RETURN) \
    row(D3D11_MESSAGE_ID_CREATEUNORDEREDACCESSVIEW_OUTOFMEMORY_RETURN) row(D3D11_MESSAGE_ID_CREATEUNORDEREDACCESSVIEW_TOOMANYOBJECTS) \
    row(D3D11_MESSAGE_ID_DEVICE_CSSETUNORDEREDACCESSVIEWS_HAZARD) row(D3D11_MESSAGE_ID_CLEARUNORDEREDACCESSVIEW_DENORMFLUSH) \
    row(D3D11_MESSAGE_ID_DEVICE_CSSETUNORDEREDACCESSS_VIEWS_EMPTY) row(D3D11_MESSAGE_ID_DEVICE_CSGETUNORDEREDACCESSS_VIEWS_EMPTY) \
    row(D3D11_MESSAGE_ID_CREATEUNORDEREDACCESSVIEW_INVALIDFLAGS) row(D3D11_MESSAGE_ID_CREATESHADERRESESOURCEVIEW_TOOMANYOBJECTS) \
    row(D3D11_MESSAGE_ID_DEVICE_DISPATCHINDIRECT_INVALID_ARG_BUFFER) row(D3D11_MESSAGE_ID_DEVICE_DISPATCHINDIRECT_OFFSET_UNALIGNED) \
    row(D3D11_MESSAGE_ID_DEVICE_DISPATCHINDIRECT_OFFSET_OVERFLOW) row(D3D11_MESSAGE_ID_DEVICE_SETRESOURCEMINLOD_INVALIDCONTEXT) \
    row(D3D11_MESSAGE_ID_DEVICE_SETRESOURCEMINLOD_INVALIDRESOURCE) row(D3D11_MESSAGE_ID_DEVICE_SETRESOURCEMINLOD_INVALIDMINLOD) \
    row(D3D11_MESSAGE_ID_DEVICE_GETRESOURCEMINLOD_INVALIDCONTEXT) row(D3D11_MESSAGE_ID_DEVICE_GETRESOURCEMINLOD_INVALIDRESOURCE) \
    row(D3D11_MESSAGE_ID_OMSETDEPTHSTENCIL_UNBINDDELETINGOBJECT) row(D3D11_MESSAGE_ID_CLEARDEPTHSTENCILVIEW_DEPTH_READONLY) \
    row(D3D11_MESSAGE_ID_CLEARDEPTHSTENCILVIEW_STENCIL_READONLY) row(D3D11_MESSAGE_ID_CHECKFEATURESUPPORT_FORMAT_DEPRECATED) \
    row(D3D11_MESSAGE_ID_DEVICE_UNORDEREDACCESSVIEW_RETURN_TYPE_MISMATCH) row(D3D11_MESSAGE_ID_DEVICE_UNORDEREDACCESSVIEW_NOT_SET) \
    row(D3D11_MESSAGE_ID_DEVICE_DRAW_UNORDEREDACCESSVIEW_RENDERTARGETVIEW_OVERLAP) row(D3D11_MESSAGE_ID_DEVICE_UNORDEREDACCESSVIEW_DIMENSION_MISMATCH) \
    row(D3D11_MESSAGE_ID_DEVICE_UNORDEREDACCESSVIEW_APPEND_UNSUPPORTED) row(D3D11_MESSAGE_ID_DEVICE_UNORDEREDACCESSVIEW_ATOMICS_UNSUPPORTED) \
    row(D3D11_MESSAGE_ID_DEVICE_UNORDEREDACCESSVIEW_STRUCTURE_STRIDE_MISMATCH) row(D3D11_MESSAGE_ID_DEVICE_UNORDEREDACCESSVIEW_BUFFER_TYPE_MISMATCH) \
    row(D3D11_MESSAGE_ID_DEVICE_UNORDEREDACCESSVIEW_RAW_UNSUPPORTED) row(D3D11_MESSAGE_ID_DEVICE_UNORDEREDACCESSVIEW_FORMAT_LD_UNSUPPORTED) \
    row(D3D11_MESSAGE_ID_DEVICE_UNORDEREDACCESSVIEW_FORMAT_STORE_UNSUPPORTED) row(D3D11_MESSAGE_ID_DEVICE_UNORDEREDACCESSVIEW_ATOMIC_ADD_UNSUPPORTED) \
    row(D3D11_MESSAGE_ID_DEVICE_UNORDEREDACCESSVIEW_ATOMIC_BITWISE_OPS_UNSUPPORTED) \
    row(D3D11_MESSAGE_ID_DEVICE_UNORDEREDACCESSVIEW_ATOMIC_CMPSTORE_CMPEXCHANGE_UNSUPPORTED) \
    row(D3D11_MESSAGE_ID_DEVICE_UNORDEREDACCESSVIEW_ATOMIC_EXCHANGE_UNSUPPORTED) \
    row(D3D11_MESSAGE_ID_DEVICE_UNORDEREDACCESSVIEW_ATOMIC_SIGNED_MINMAX_UNSUPPORTED) \
    row(D3D11_MESSAGE_ID_DEVICE_UNORDEREDACCESSVIEW_ATOMIC_UNSIGNED_MINMAX_UNSUPPORTED) row(D3D11_MESSAGE_ID_DEVICE_DISPATCH_BOUND_RESOURCE_MAPPED) \
    row(D3D11_MESSAGE_ID_DEVICE_DISPATCH_THREADGROUPCOUNT_OVERFLOW) row(D3D11_MESSAGE_ID_DEVICE_DISPATCH_THREADGROUPCOUNT_ZERO) \
    row(D3D11_MESSAGE_ID_DEVICE_SHADERRESOURCEVIEW_STRUCTURE_STRIDE_MISMATCH) row(D3D11_MESSAGE_ID_DEVICE_SHADERRESOURCEVIEW_BUFFER_TYPE_MISMATCH) \
    row(D3D11_MESSAGE_ID_DEVICE_SHADERRESOURCEVIEW_RAW_UNSUPPORTED) row(D3D11_MESSAGE_ID_DEVICE_DISPATCH_UNSUPPORTED) \
    row(D3D11_MESSAGE_ID_DEVICE_DISPATCHINDIRECT_UNSUPPORTED) row(D3D11_MESSAGE_ID_COPYSTRUCTURECOUNT_INVALIDOFFSET) \
    row(D3D11_MESSAGE_ID_COPYSTRUCTURECOUNT_LARGEOFFSET) row(D3D11_MESSAGE_ID_COPYSTRUCTURECOUNT_INVALIDDESTINATIONSTATE) \
    row(D3D11_MESSAGE_ID_COPYSTRUCTURECOUNT_INVALIDSOURCESTATE) row(D3D11_MESSAGE_ID_CHECKFORMATSUPPORT_FORMAT_NOT_SUPPORTED) \
    row(D3D11_MESSAGE_ID_DEVICE_CSSETUNORDEREDACCESSVIEWS_INVALIDVIEW) row(D3D11_MESSAGE_ID_DEVICE_CSSETUNORDEREDACCESSVIEWS_INVALIDOFFSET) \
    row(D3D11_MESSAGE_ID_DEVICE_CSSETUNORDEREDACCESSVIEWS_TOOMANYVIEWS) row(D3D11_MESSAGE_ID_CLEARUNORDEREDACCESSVIEWFLOAT_INVALIDFORMAT) \
    row(D3D11_MESSAGE_ID_DEVICE_UNORDEREDACCESSVIEW_COUNTER_UNSUPPORTED) row(D3D11_MESSAGE_ID_REF_WARNING) \
    row(D3D11_MESSAGE_ID_DEVICE_DRAW_PIXEL_SHADER_WITHOUT_RTV_OR_DSV) row(D3D11_MESSAGE_ID_SHADER_ABORT) row(D3D11_MESSAGE_ID_SHADER_MESSAGE) \
    row(D3D11_MESSAGE_ID_SHADER_ERROR) row(D3D11_MESSAGE_ID_OFFERRESOURCES_INVALIDRESOURCE) row(D3D11_MESSAGE_ID_HSSETSAMPLERS_UNBINDDELETINGOBJECT) \
    row(D3D11_MESSAGE_ID_DSSETSAMPLERS_UNBINDDELETINGOBJECT) row(D3D11_MESSAGE_ID_CSSETSAMPLERS_UNBINDDELETINGOBJECT) \
    row(D3D11_MESSAGE_ID_HSSETSHADER_UNBINDDELETINGOBJECT) row(D3D11_MESSAGE_ID_DSSETSHADER_UNBINDDELETINGOBJECT) \
    row(D3D11_MESSAGE_ID_CSSETSHADER_UNBINDDELETINGOBJECT) row(D3D11_MESSAGE_ID_ENQUEUESETEVENT_INVALIDARG_RETURN) \
    row(D3D11_MESSAGE_ID_ENQUEUESETEVENT_OUTOFMEMORY_RETURN) row(D3D11_MESSAGE_ID_ENQUEUESETEVENT_ACCESSDENIED_RETURN) \
    row(D3D11_MESSAGE_ID_DEVICE_OMSETRENDERTARGETSANDUNORDEREDACCESSVIEWS_NUMUAVS_INVALIDRANGE) row(D3D11_MESSAGE_ID_USE_OF_ZERO_REFCOUNT_OBJECT) \
    row(D3D11_MESSAGE_ID_D3D11_MESSAGES_END) row(D3D11_MESSAGE_ID_D3D11_1_MESSAGES_START) row(D3D11_MESSAGE_ID_CREATE_VIDEODECODER) \
    row(D3D11_MESSAGE_ID_CREATE_VIDEOPROCESSORENUM) row(D3D11_MESSAGE_ID_CREATE_VIDEOPROCESSOR) row(D3D11_MESSAGE_ID_CREATE_DECODEROUTPUTVIEW) \
    row(D3D11_MESSAGE_ID_CREATE_PROCESSORINPUTVIEW) row(D3D11_MESSAGE_ID_CREATE_PROCESSOROUTPUTVIEW) row(D3D11_MESSAGE_ID_CREATE_DEVICECONTEXTSTATE) \
    row(D3D11_MESSAGE_ID_LIVE_VIDEODECODER) row(D3D11_MESSAGE_ID_LIVE_VIDEOPROCESSORENUM) row(D3D11_MESSAGE_ID_LIVE_VIDEOPROCESSOR) \
    row(D3D11_MESSAGE_ID_LIVE_DECODEROUTPUTVIEW) row(D3D11_MESSAGE_ID_LIVE_PROCESSORINPUTVIEW) row(D3D11_MESSAGE_ID_LIVE_PROCESSOROUTPUTVIEW) \
    row(D3D11_MESSAGE_ID_LIVE_DEVICECONTEXTSTATE) row(D3D11_MESSAGE_ID_DESTROY_VIDEODECODER) row(D3D11_MESSAGE_ID_DESTROY_VIDEOPROCESSORENUM) \
    row(D3D11_MESSAGE_ID_DESTROY_VIDEOPROCESSOR) row(D3D11_MESSAGE_ID_DESTROY_DECODEROUTPUTVIEW) row(D3D11_MESSAGE_ID_DESTROY_PROCESSORINPUTVIEW) \
    row(D3D11_MESSAGE_ID_DESTROY_PROCESSOROUTPUTVIEW) row(D3D11_MESSAGE_ID_DESTROY_DEVICECONTEXTSTATE) \
    row(D3D11_MESSAGE_ID_CREATEDEVICECONTEXTSTATE_INVALIDFLAGS) row(D3D11_MESSAGE_ID_CREATEDEVICECONTEXTSTATE_INVALIDFEATURELEVEL) \
    row(D3D11_MESSAGE_ID_CREATEDEVICECONTEXTSTATE_FEATURELEVELS_NOT_SUPPORTED) row(D3D11_MESSAGE_ID_CREATEDEVICECONTEXTSTATE_INVALIDREFIID) \
    row(D3D11_MESSAGE_ID_DEVICE_DISCARDVIEW_INVALIDVIEW) row(D3D11_MESSAGE_ID_COPYSUBRESOURCEREGION1_INVALIDCOPYFLAGS) \
    row(D3D11_MESSAGE_ID_UPDATESUBRESOURCE1_INVALIDCOPYFLAGS) row(D3D11_MESSAGE_ID_CREATERASTERIZERSTATE_INVALIDFORCEDSAMPLECOUNT) \
    row(D3D11_MESSAGE_ID_CREATEVIDEODECODER_OUTOFMEMORY_RETURN) row(D3D11_MESSAGE_ID_CREATEVIDEODECODER_NULLPARAM) \
    row(D3D11_MESSAGE_ID_CREATEVIDEODECODER_INVALIDFORMAT) row(D3D11_MESSAGE_ID_CREATEVIDEODECODER_ZEROWIDTHHEIGHT) \
    row(D3D11_MESSAGE_ID_CREATEVIDEODECODER_DRIVER_INVALIDBUFFERSIZE) row(D3D11_MESSAGE_ID_CREATEVIDEODECODER_DRIVER_INVALIDBUFFERUSAGE) \
    row(D3D11_MESSAGE_ID_GETVIDEODECODERPROFILECOUNT_OUTOFMEMORY) row(D3D11_MESSAGE_ID_GETVIDEODECODERPROFILE_NULLPARAM) \
    row(D3D11_MESSAGE_ID_GETVIDEODECODERPROFILE_INVALIDINDEX) row(D3D11_MESSAGE_ID_GETVIDEODECODERPROFILE_OUTOFMEMORY_RETURN) \
    row(D3D11_MESSAGE_ID_CHECKVIDEODECODERFORMAT_NULLPARAM) row(D3D11_MESSAGE_ID_CHECKVIDEODECODERFORMAT_OUTOFMEMORY_RETURN) \
    row(D3D11_MESSAGE_ID_GETVIDEODECODERCONFIGCOUNT_NULLPARAM) row(D3D11_MESSAGE_ID_GETVIDEODECODERCONFIGCOUNT_OUTOFMEMORY_RETURN) \
    row(D3D11_MESSAGE_ID_GETVIDEODECODERCONFIG_NULLPARAM) row(D3D11_MESSAGE_ID_GETVIDEODECODERCONFIG_INVALIDINDEX) \
    row(D3D11_MESSAGE_ID_GETVIDEODECODERCONFIG_OUTOFMEMORY_RETURN) row(D3D11_MESSAGE_ID_GETDECODERCREATIONPARAMS_NULLPARAM) \
    row(D3D11_MESSAGE_ID_GETDECODERDRIVERHANDLE_NULLPARAM) row(D3D11_MESSAGE_ID_GETDECODERBUFFER_NULLPARAM) \
    row(D3D11_MESSAGE_ID_GETDECODERBUFFER_INVALIDBUFFER) row(D3D11_MESSAGE_ID_GETDECODERBUFFER_INVALIDTYPE) \
    row(D3D11_MESSAGE_ID_GETDECODERBUFFER_LOCKED) row(D3D11_MESSAGE_ID_RELEASEDECODERBUFFER_NULLPARAM) \
    row(D3D11_MESSAGE_ID_RELEASEDECODERBUFFER_INVALIDTYPE) row(D3D11_MESSAGE_ID_RELEASEDECODERBUFFER_NOTLOCKED) \
    row(D3D11_MESSAGE_ID_DECODERBEGINFRAME_NULLPARAM) row(D3D11_MESSAGE_ID_DECODERBEGINFRAME_HAZARD) row(D3D11_MESSAGE_ID_DECODERENDFRAME_NULLPARAM) \
    row(D3D11_MESSAGE_ID_SUBMITDECODERBUFFERS_NULLPARAM) row(D3D11_MESSAGE_ID_SUBMITDECODERBUFFERS_INVALIDTYPE) \
    row(D3D11_MESSAGE_ID_DECODEREXTENSION_NULLPARAM) row(D3D11_MESSAGE_ID_DECODEREXTENSION_INVALIDRESOURCE) \
    row(D3D11_MESSAGE_ID_CREATEVIDEOPROCESSORENUMERATOR_OUTOFMEMORY_RETURN) row(D3D11_MESSAGE_ID_CREATEVIDEOPROCESSORENUMERATOR_NULLPARAM) \
    row(D3D11_MESSAGE_ID_CREATEVIDEOPROCESSORENUMERATOR_INVALIDFRAMEFORMAT) row(D3D11_MESSAGE_ID_CREATEVIDEOPROCESSORENUMERATOR_INVALIDUSAGE) \
    row(D3D11_MESSAGE_ID_CREATEVIDEOPROCESSORENUMERATOR_INVALIDINPUTFRAMERATE) \
    row(D3D11_MESSAGE_ID_CREATEVIDEOPROCESSORENUMERATOR_INVALIDOUTPUTFRAMERATE) \
    row(D3D11_MESSAGE_ID_CREATEVIDEOPROCESSORENUMERATOR_INVALIDWIDTHHEIGHT) row(D3D11_MESSAGE_ID_GETVIDEOPROCESSORCONTENTDESC_NULLPARAM) \
    row(D3D11_MESSAGE_ID_CHECKVIDEOPROCESSORFORMAT_NULLPARAM) row(D3D11_MESSAGE_ID_GETVIDEOPROCESSORCAPS_NULLPARAM) \
    row(D3D11_MESSAGE_ID_GETVIDEOPROCESSORRATECONVERSIONCAPS_NULLPARAM) row(D3D11_MESSAGE_ID_GETVIDEOPROCESSORRATECONVERSIONCAPS_INVALIDINDEX) \
    row(D3D11_MESSAGE_ID_GETVIDEOPROCESSORCUSTOMRATE_NULLPARAM) row(D3D11_MESSAGE_ID_GETVIDEOPROCESSORCUSTOMRATE_INVALIDINDEX) \
    row(D3D11_MESSAGE_ID_GETVIDEOPROCESSORFILTERRANGE_NULLPARAM) row(D3D11_MESSAGE_ID_GETVIDEOPROCESSORFILTERRANGE_UNSUPPORTED) \
    row(D3D11_MESSAGE_ID_CREATEVIDEOPROCESSOR_OUTOFMEMORY_RETURN) row(D3D11_MESSAGE_ID_CREATEVIDEOPROCESSOR_NULLPARAM) \
    row(D3D11_MESSAGE_ID_VIDEOPROCESSORSETOUTPUTTARGETRECT_NULLPARAM) row(D3D11_MESSAGE_ID_VIDEOPROCESSORSETOUTPUTBACKGROUNDCOLOR_NULLPARAM) \
    row(D3D11_MESSAGE_ID_VIDEOPROCESSORSETOUTPUTBACKGROUNDCOLOR_INVALIDALPHA) row(D3D11_MESSAGE_ID_VIDEOPROCESSORSETOUTPUTCOLORSPACE_NULLPARAM) \
    row(D3D11_MESSAGE_ID_VIDEOPROCESSORSETOUTPUTALPHAFILLMODE_NULLPARAM) row(D3D11_MESSAGE_ID_VIDEOPROCESSORSETOUTPUTALPHAFILLMODE_UNSUPPORTED) \
    row(D3D11_MESSAGE_ID_VIDEOPROCESSORSETOUTPUTALPHAFILLMODE_INVALIDSTREAM) \
    row(D3D11_MESSAGE_ID_VIDEOPROCESSORSETOUTPUTALPHAFILLMODE_INVALIDFILLMODE) row(D3D11_MESSAGE_ID_VIDEOPROCESSORSETOUTPUTCONSTRICTION_NULLPARAM) \
    row(D3D11_MESSAGE_ID_VIDEOPROCESSORSETOUTPUTSTEREOMODE_NULLPARAM) row(D3D11_MESSAGE_ID_VIDEOPROCESSORSETOUTPUTSTEREOMODE_UNSUPPORTED) \
    row(D3D11_MESSAGE_ID_VIDEOPROCESSORSETOUTPUTEXTENSION_NULLPARAM) row(D3D11_MESSAGE_ID_VIDEOPROCESSORGETOUTPUTTARGETRECT_NULLPARAM) \
    row(D3D11_MESSAGE_ID_VIDEOPROCESSORGETOUTPUTBACKGROUNDCOLOR_NULLPARAM) row(D3D11_MESSAGE_ID_VIDEOPROCESSORGETOUTPUTCOLORSPACE_NULLPARAM) \
    row(D3D11_MESSAGE_ID_VIDEOPROCESSORGETOUTPUTALPHAFILLMODE_NULLPARAM) row(D3D11_MESSAGE_ID_VIDEOPROCESSORGETOUTPUTCONSTRICTION_NULLPARAM) \
    row(D3D11_MESSAGE_ID_VIDEOPROCESSORSETOUTPUTCONSTRICTION_UNSUPPORTED) row(D3D11_MESSAGE_ID_VIDEOPROCESSORSETOUTPUTCONSTRICTION_INVALIDSIZE) \
    row(D3D11_MESSAGE_ID_VIDEOPROCESSORGETOUTPUTSTEREOMODE_NULLPARAM) row(D3D11_MESSAGE_ID_VIDEOPROCESSORGETOUTPUTEXTENSION_NULLPARAM) \
    row(D3D11_MESSAGE_ID_VIDEOPROCESSORSETSTREAMFRAMEFORMAT_NULLPARAM) row(D3D11_MESSAGE_ID_VIDEOPROCESSORSETSTREAMFRAMEFORMAT_INVALIDFORMAT) \
    row(D3D11_MESSAGE_ID_VIDEOPROCESSORSETSTREAMFRAMEFORMAT_INVALIDSTREAM) row(D3D11_MESSAGE_ID_VIDEOPROCESSORSETSTREAMCOLORSPACE_NULLPARAM) \
    row(D3D11_MESSAGE_ID_VIDEOPROCESSORSETSTREAMCOLORSPACE_INVALIDSTREAM) row(D3D11_MESSAGE_ID_VIDEOPROCESSORSETSTREAMOUTPUTRATE_NULLPARAM) \
    row(D3D11_MESSAGE_ID_VIDEOPROCESSORSETSTREAMOUTPUTRATE_INVALIDRATE) row(D3D11_MESSAGE_ID_VIDEOPROCESSORSETSTREAMOUTPUTRATE_INVALIDFLAG) \
    row(D3D11_MESSAGE_ID_VIDEOPROCESSORSETSTREAMOUTPUTRATE_INVALIDSTREAM) row(D3D11_MESSAGE_ID_VIDEOPROCESSORSETSTREAMSOURCERECT_NULLPARAM) \
    row(D3D11_MESSAGE_ID_VIDEOPROCESSORSETSTREAMSOURCERECT_INVALIDSTREAM) row(D3D11_MESSAGE_ID_VIDEOPROCESSORSETSTREAMSOURCERECT_INVALIDRECT) \
    row(D3D11_MESSAGE_ID_VIDEOPROCESSORSETSTREAMDESTRECT_NULLPARAM) row(D3D11_MESSAGE_ID_VIDEOPROCESSORSETSTREAMDESTRECT_INVALIDSTREAM) \
    row(D3D11_MESSAGE_ID_VIDEOPROCESSORSETSTREAMDESTRECT_INVALIDRECT) row(D3D11_MESSAGE_ID_VIDEOPROCESSORSETSTREAMALPHA_NULLPARAM) \
    row(D3D11_MESSAGE_ID_VIDEOPROCESSORSETSTREAMALPHA_INVALIDSTREAM) row(D3D11_MESSAGE_ID_VIDEOPROCESSORSETSTREAMALPHA_INVALIDALPHA) \
    row(D3D11_MESSAGE_ID_VIDEOPROCESSORSETSTREAMPALETTE_NULLPARAM) row(D3D11_MESSAGE_ID_VIDEOPROCESSORSETSTREAMPALETTE_INVALIDSTREAM) \
    row(D3D11_MESSAGE_ID_VIDEOPROCESSORSETSTREAMPALETTE_INVALIDCOUNT) row(D3D11_MESSAGE_ID_VIDEOPROCESSORSETSTREAMPALETTE_INVALIDALPHA) \
    row(D3D11_MESSAGE_ID_VIDEOPROCESSORSETSTREAMPIXELASPECTRATIO_NULLPARAM) \
    row(D3D11_MESSAGE_ID_VIDEOPROCESSORSETSTREAMPIXELASPECTRATIO_INVALIDSTREAM) \
    row(D3D11_MESSAGE_ID_VIDEOPROCESSORSETSTREAMPIXELASPECTRATIO_INVALIDRATIO) row(D3D11_MESSAGE_ID_VIDEOPROCESSORSETSTREAMLUMAKEY_NULLPARAM) \
    row(D3D11_MESSAGE_ID_VIDEOPROCESSORSETSTREAMLUMAKEY_INVALIDSTREAM) row(D3D11_MESSAGE_ID_VIDEOPROCESSORSETSTREAMLUMAKEY_INVALIDRANGE) \
    row(D3D11_MESSAGE_ID_VIDEOPROCESSORSETSTREAMLUMAKEY_UNSUPPORTED) row(D3D11_MESSAGE_ID_VIDEOPROCESSORSETSTREAMSTEREOFORMAT_NULLPARAM) \
    row(D3D11_MESSAGE_ID_VIDEOPROCESSORSETSTREAMSTEREOFORMAT_INVALIDSTREAM) row(D3D11_MESSAGE_ID_VIDEOPROCESSORSETSTREAMSTEREOFORMAT_UNSUPPORTED) \
    row(D3D11_MESSAGE_ID_VIDEOPROCESSORSETSTREAMSTEREOFORMAT_FLIPUNSUPPORTED) \
    row(D3D11_MESSAGE_ID_VIDEOPROCESSORSETSTREAMSTEREOFORMAT_MONOOFFSETUNSUPPORTED) \
    row(D3D11_MESSAGE_ID_VIDEOPROCESSORSETSTREAMSTEREOFORMAT_FORMATUNSUPPORTED) \
    row(D3D11_MESSAGE_ID_VIDEOPROCESSORSETSTREAMSTEREOFORMAT_INVALIDFORMAT) row(D3D11_MESSAGE_ID_VIDEOPROCESSORSETSTREAMAUTOPROCESSINGMODE_NULLPARAM) \
    row(D3D11_MESSAGE_ID_VIDEOPROCESSORSETSTREAMAUTOPROCESSINGMODE_INVALIDSTREAM) row(D3D11_MESSAGE_ID_VIDEOPROCESSORSETSTREAMFILTER_NULLPARAM) \
    row(D3D11_MESSAGE_ID_VIDEOPROCESSORSETSTREAMFILTER_INVALIDSTREAM) row(D3D11_MESSAGE_ID_VIDEOPROCESSORSETSTREAMFILTER_INVALIDFILTER) \
    row(D3D11_MESSAGE_ID_VIDEOPROCESSORSETSTREAMFILTER_UNSUPPORTED) row(D3D11_MESSAGE_ID_VIDEOPROCESSORSETSTREAMFILTER_INVALIDLEVEL) \
    row(D3D11_MESSAGE_ID_VIDEOPROCESSORSETSTREAMEXTENSION_NULLPARAM) row(D3D11_MESSAGE_ID_VIDEOPROCESSORSETSTREAMEXTENSION_INVALIDSTREAM) \
    row(D3D11_MESSAGE_ID_VIDEOPROCESSORGETSTREAMFRAMEFORMAT_NULLPARAM) row(D3D11_MESSAGE_ID_VIDEOPROCESSORGETSTREAMCOLORSPACE_NULLPARAM) \
    row(D3D11_MESSAGE_ID_VIDEOPROCESSORGETSTREAMOUTPUTRATE_NULLPARAM) row(D3D11_MESSAGE_ID_VIDEOPROCESSORGETSTREAMSOURCERECT_NULLPARAM) \
    row(D3D11_MESSAGE_ID_VIDEOPROCESSORGETSTREAMDESTRECT_NULLPARAM) row(D3D11_MESSAGE_ID_VIDEOPROCESSORGETSTREAMALPHA_NULLPARAM) \
    row(D3D11_MESSAGE_ID_VIDEOPROCESSORGETSTREAMPALETTE_NULLPARAM) row(D3D11_MESSAGE_ID_VIDEOPROCESSORGETSTREAMPIXELASPECTRATIO_NULLPARAM) \
    row(D3D11_MESSAGE_ID_VIDEOPROCESSORGETSTREAMLUMAKEY_NULLPARAM) row(D3D11_MESSAGE_ID_VIDEOPROCESSORGETSTREAMSTEREOFORMAT_NULLPARAM) \
    row(D3D11_MESSAGE_ID_VIDEOPROCESSORGETSTREAMAUTOPROCESSINGMODE_NULLPARAM) row(D3D11_MESSAGE_ID_VIDEOPROCESSORGETSTREAMFILTER_NULLPARAM) \
    row(D3D11_MESSAGE_ID_VIDEOPROCESSORGETSTREAMEXTENSION_NULLPARAM) row(D3D11_MESSAGE_ID_VIDEOPROCESSORGETSTREAMEXTENSION_INVALIDSTREAM) \
    row(D3D11_MESSAGE_ID_VIDEOPROCESSORBLT_NULLPARAM) row(D3D11_MESSAGE_ID_VIDEOPROCESSORBLT_INVALIDSTREAMCOUNT) \
    row(D3D11_MESSAGE_ID_VIDEOPROCESSORBLT_TARGETRECT) row(D3D11_MESSAGE_ID_VIDEOPROCESSORBLT_INVALIDOUTPUT) \
    row(D3D11_MESSAGE_ID_VIDEOPROCESSORBLT_INVALIDPASTFRAMES) row(D3D11_MESSAGE_ID_VIDEOPROCESSORBLT_INVALIDFUTUREFRAMES) \
    row(D3D11_MESSAGE_ID_VIDEOPROCESSORBLT_INVALIDSOURCERECT) row(D3D11_MESSAGE_ID_VIDEOPROCESSORBLT_INVALIDDESTRECT) \
    row(D3D11_MESSAGE_ID_VIDEOPROCESSORBLT_INVALIDINPUTRESOURCE) row(D3D11_MESSAGE_ID_VIDEOPROCESSORBLT_INVALIDARRAYSIZE) \
    row(D3D11_MESSAGE_ID_VIDEOPROCESSORBLT_INVALIDARRAY) row(D3D11_MESSAGE_ID_VIDEOPROCESSORBLT_RIGHTEXPECTED) \
    row(D3D11_MESSAGE_ID_VIDEOPROCESSORBLT_RIGHTNOTEXPECTED) row(D3D11_MESSAGE_ID_VIDEOPROCESSORBLT_STEREONOTENABLED) \
    row(D3D11_MESSAGE_ID_VIDEOPROCESSORBLT_INVALIDRIGHTRESOURCE) row(D3D11_MESSAGE_ID_VIDEOPROCESSORBLT_NOSTEREOSTREAMS) \
    row(D3D11_MESSAGE_ID_VIDEOPROCESSORBLT_INPUTHAZARD) row(D3D11_MESSAGE_ID_VIDEOPROCESSORBLT_OUTPUTHAZARD) \
    row(D3D11_MESSAGE_ID_CREATEVIDEODECODEROUTPUTVIEW_OUTOFMEMORY_RETURN) row(D3D11_MESSAGE_ID_CREATEVIDEODECODEROUTPUTVIEW_NULLPARAM) \
    row(D3D11_MESSAGE_ID_CREATEVIDEODECODEROUTPUTVIEW_INVALIDTYPE) row(D3D11_MESSAGE_ID_CREATEVIDEODECODEROUTPUTVIEW_INVALIDBIND) \
    row(D3D11_MESSAGE_ID_CREATEVIDEODECODEROUTPUTVIEW_UNSUPPORTEDFORMAT) row(D3D11_MESSAGE_ID_CREATEVIDEODECODEROUTPUTVIEW_INVALIDMIP) \
    row(D3D11_MESSAGE_ID_CREATEVIDEODECODEROUTPUTVIEW_UNSUPPORTEMIP) row(D3D11_MESSAGE_ID_CREATEVIDEODECODEROUTPUTVIEW_INVALIDARRAYSIZE) \
    row(D3D11_MESSAGE_ID_CREATEVIDEODECODEROUTPUTVIEW_INVALIDARRAY) row(D3D11_MESSAGE_ID_CREATEVIDEODECODEROUTPUTVIEW_INVALIDDIMENSION) \
    row(D3D11_MESSAGE_ID_CREATEVIDEOPROCESSORINPUTVIEW_OUTOFMEMORY_RETURN) row(D3D11_MESSAGE_ID_CREATEVIDEOPROCESSORINPUTVIEW_NULLPARAM) \
    row(D3D11_MESSAGE_ID_CREATEVIDEOPROCESSORINPUTVIEW_INVALIDTYPE) row(D3D11_MESSAGE_ID_CREATEVIDEOPROCESSORINPUTVIEW_INVALIDBIND) \
    row(D3D11_MESSAGE_ID_CREATEVIDEOPROCESSORINPUTVIEW_INVALIDMISC) row(D3D11_MESSAGE_ID_CREATEVIDEOPROCESSORINPUTVIEW_INVALIDUSAGE) \
    row(D3D11_MESSAGE_ID_CREATEVIDEOPROCESSORINPUTVIEW_INVALIDFORMAT) row(D3D11_MESSAGE_ID_CREATEVIDEOPROCESSORINPUTVIEW_INVALIDFOURCC) \
    row(D3D11_MESSAGE_ID_CREATEVIDEOPROCESSORINPUTVIEW_INVALIDMIP) row(D3D11_MESSAGE_ID_CREATEVIDEOPROCESSORINPUTVIEW_UNSUPPORTEDMIP) \
    row(D3D11_MESSAGE_ID_CREATEVIDEOPROCESSORINPUTVIEW_INVALIDARRAYSIZE) row(D3D11_MESSAGE_ID_CREATEVIDEOPROCESSORINPUTVIEW_INVALIDARRAY) \
    row(D3D11_MESSAGE_ID_CREATEVIDEOPROCESSORINPUTVIEW_INVALIDDIMENSION) row(D3D11_MESSAGE_ID_CREATEVIDEOPROCESSOROUTPUTVIEW_OUTOFMEMORY_RETURN) \
    row(D3D11_MESSAGE_ID_CREATEVIDEOPROCESSOROUTPUTVIEW_NULLPARAM) row(D3D11_MESSAGE_ID_CREATEVIDEOPROCESSOROUTPUTVIEW_INVALIDTYPE) \
    row(D3D11_MESSAGE_ID_CREATEVIDEOPROCESSOROUTPUTVIEW_INVALIDBIND) row(D3D11_MESSAGE_ID_CREATEVIDEOPROCESSOROUTPUTVIEW_INVALIDFORMAT) \
    row(D3D11_MESSAGE_ID_CREATEVIDEOPROCESSOROUTPUTVIEW_INVALIDMIP) row(D3D11_MESSAGE_ID_CREATEVIDEOPROCESSOROUTPUTVIEW_UNSUPPORTEDMIP) \
    row(D3D11_MESSAGE_ID_CREATEVIDEOPROCESSOROUTPUTVIEW_UNSUPPORTEDARRAY) row(D3D11_MESSAGE_ID_CREATEVIDEOPROCESSOROUTPUTVIEW_INVALIDARRAY) \
    row(D3D11_MESSAGE_ID_CREATEVIDEOPROCESSOROUTPUTVIEW_INVALIDDIMENSION) row(D3D11_MESSAGE_ID_DEVICE_DRAW_INVALID_USE_OF_FORCED_SAMPLE_COUNT) \
    row(D3D11_MESSAGE_ID_CREATEBLENDSTATE_INVALIDLOGICOPS) row(D3D11_MESSAGE_ID_CREATESHADERRESOURCEVIEW_INVALIDDARRAYWITHDECODER) \
    row(D3D11_MESSAGE_ID_CREATEUNORDEREDACCESSVIEW_INVALIDDARRAYWITHDECODER) row(D3D11_MESSAGE_ID_CREATERENDERTARGETVIEW_INVALIDDARRAYWITHDECODER) \
    row(D3D11_MESSAGE_ID_DEVICE_LOCKEDOUT_INTERFACE) row(D3D11_MESSAGE_ID_REF_WARNING_ATOMIC_INCONSISTENT) \
    row(D3D11_MESSAGE_ID_REF_WARNING_READING_UNINITIALIZED_RESOURCE) row(D3D11_MESSAGE_ID_REF_WARNING_RAW_HAZARD) \
    row(D3D11_MESSAGE_ID_REF_WARNING_WAR_HAZARD) row(D3D11_MESSAGE_ID_REF_WARNING_WAW_HAZARD) row(D3D11_MESSAGE_ID_CREATECRYPTOSESSION_NULLPARAM) \
    row(D3D11_MESSAGE_ID_CREATECRYPTOSESSION_OUTOFMEMORY_RETURN) row(D3D11_MESSAGE_ID_GETCRYPTOTYPE_NULLPARAM) \
    row(D3D11_MESSAGE_ID_GETDECODERPROFILE_NULLPARAM) row(D3D11_MESSAGE_ID_GETCRYPTOSESSIONCERTIFICATESIZE_NULLPARAM) \
    row(D3D11_MESSAGE_ID_GETCRYPTOSESSIONCERTIFICATE_NULLPARAM) row(D3D11_MESSAGE_ID_GETCRYPTOSESSIONCERTIFICATE_WRONGSIZE) \
    row(D3D11_MESSAGE_ID_GETCRYPTOSESSIONHANDLE_WRONGSIZE) row(D3D11_MESSAGE_ID_NEGOTIATECRPYTOSESSIONKEYEXCHANGE_NULLPARAM) \
    row(D3D11_MESSAGE_ID_ENCRYPTIONBLT_UNSUPPORTED) row(D3D11_MESSAGE_ID_ENCRYPTIONBLT_NULLPARAM) row(D3D11_MESSAGE_ID_ENCRYPTIONBLT_SRC_WRONGDEVICE) \
    row(D3D11_MESSAGE_ID_ENCRYPTIONBLT_DST_WRONGDEVICE) row(D3D11_MESSAGE_ID_ENCRYPTIONBLT_FORMAT_MISMATCH) \
    row(D3D11_MESSAGE_ID_ENCRYPTIONBLT_SIZE_MISMATCH) row(D3D11_MESSAGE_ID_ENCRYPTIONBLT_SRC_MULTISAMPLED) \
    row(D3D11_MESSAGE_ID_ENCRYPTIONBLT_DST_NOT_STAGING) row(D3D11_MESSAGE_ID_ENCRYPTIONBLT_SRC_MAPPED) row(D3D11_MESSAGE_ID_ENCRYPTIONBLT_DST_MAPPED) \
    row(D3D11_MESSAGE_ID_ENCRYPTIONBLT_SRC_OFFERED) row(D3D11_MESSAGE_ID_ENCRYPTIONBLT_DST_OFFERED) \
    row(D3D11_MESSAGE_ID_ENCRYPTIONBLT_SRC_CONTENT_UNDEFINED) row(D3D11_MESSAGE_ID_DECRYPTIONBLT_UNSUPPORTED) \
    row(D3D11_MESSAGE_ID_DECRYPTIONBLT_NULLPARAM) row(D3D11_MESSAGE_ID_DECRYPTIONBLT_SRC_WRONGDEVICE) \
    row(D3D11_MESSAGE_ID_DECRYPTIONBLT_DST_WRONGDEVICE) row(D3D11_MESSAGE_ID_DECRYPTIONBLT_FORMAT_MISMATCH) \
    row(D3D11_MESSAGE_ID_DECRYPTIONBLT_SIZE_MISMATCH) row(D3D11_MESSAGE_ID_DECRYPTIONBLT_DST_MULTISAMPLED) \
    row(D3D11_MESSAGE_ID_DECRYPTIONBLT_SRC_NOT_STAGING) row(D3D11_MESSAGE_ID_DECRYPTIONBLT_DST_NOT_RENDER_TARGET) \
    row(D3D11_MESSAGE_ID_DECRYPTIONBLT_SRC_MAPPED) row(D3D11_MESSAGE_ID_DECRYPTIONBLT_DST_MAPPED) row(D3D11_MESSAGE_ID_DECRYPTIONBLT_SRC_OFFERED) \
    row(D3D11_MESSAGE_ID_DECRYPTIONBLT_DST_OFFERED) row(D3D11_MESSAGE_ID_DECRYPTIONBLT_SRC_CONTENT_UNDEFINED) \
    row(D3D11_MESSAGE_ID_STARTSESSIONKEYREFRESH_NULLPARAM) row(D3D11_MESSAGE_ID_STARTSESSIONKEYREFRESH_INVALIDSIZE) \
    row(D3D11_MESSAGE_ID_FINISHSESSIONKEYREFRESH_NULLPARAM) row(D3D11_MESSAGE_ID_GETENCRYPTIONBLTKEY_NULLPARAM) \
    row(D3D11_MESSAGE_ID_GETENCRYPTIONBLTKEY_INVALIDSIZE) row(D3D11_MESSAGE_ID_GETCONTENTPROTECTIONCAPS_NULLPARAM) \
    row(D3D11_MESSAGE_ID_CHECKCRYPTOKEYEXCHANGE_NULLPARAM) row(D3D11_MESSAGE_ID_CHECKCRYPTOKEYEXCHANGE_INVALIDINDEX) \
    row(D3D11_MESSAGE_ID_CREATEAUTHENTICATEDCHANNEL_NULLPARAM) row(D3D11_MESSAGE_ID_CREATEAUTHENTICATEDCHANNEL_UNSUPPORTED) \
    row(D3D11_MESSAGE_ID_CREATEAUTHENTICATEDCHANNEL_INVALIDTYPE) row(D3D11_MESSAGE_ID_CREATEAUTHENTICATEDCHANNEL_OUTOFMEMORY_RETURN) \
    row(D3D11_MESSAGE_ID_GETAUTHENTICATEDCHANNELCERTIFICATESIZE_INVALIDCHANNEL) row(D3D11_MESSAGE_ID_GETAUTHENTICATEDCHANNELCERTIFICATESIZE_NULLPARAM) \
    row(D3D11_MESSAGE_ID_GETAUTHENTICATEDCHANNELCERTIFICATE_INVALIDCHANNEL) row(D3D11_MESSAGE_ID_GETAUTHENTICATEDCHANNELCERTIFICATE_NULLPARAM) \
    row(D3D11_MESSAGE_ID_GETAUTHENTICATEDCHANNELCERTIFICATE_WRONGSIZE) row(D3D11_MESSAGE_ID_NEGOTIATEAUTHENTICATEDCHANNELKEYEXCHANGE_INVALIDCHANNEL) \
    row(D3D11_MESSAGE_ID_NEGOTIATEAUTHENTICATEDCHANNELKEYEXCHANGE_NULLPARAM) row(D3D11_MESSAGE_ID_QUERYAUTHENTICATEDCHANNEL_NULLPARAM) \
    row(D3D11_MESSAGE_ID_QUERYAUTHENTICATEDCHANNEL_WRONGCHANNEL) row(D3D11_MESSAGE_ID_QUERYAUTHENTICATEDCHANNEL_UNSUPPORTEDQUERY) \
    row(D3D11_MESSAGE_ID_QUERYAUTHENTICATEDCHANNEL_WRONGSIZE) row(D3D11_MESSAGE_ID_QUERYAUTHENTICATEDCHANNEL_INVALIDPROCESSINDEX) \
    row(D3D11_MESSAGE_ID_CONFIGUREAUTHENTICATEDCHANNEL_NULLPARAM) row(D3D11_MESSAGE_ID_CONFIGUREAUTHENTICATEDCHANNEL_WRONGCHANNEL) \
    row(D3D11_MESSAGE_ID_CONFIGUREAUTHENTICATEDCHANNEL_UNSUPPORTEDCONFIGURE) row(D3D11_MESSAGE_ID_CONFIGUREAUTHENTICATEDCHANNEL_WRONGSIZE) \
    row(D3D11_MESSAGE_ID_CONFIGUREAUTHENTICATEDCHANNEL_INVALIDPROCESSIDTYPE) row(D3D11_MESSAGE_ID_VSSETCONSTANTBUFFERS_INVALIDBUFFEROFFSETORCOUNT) \
    row(D3D11_MESSAGE_ID_DSSETCONSTANTBUFFERS_INVALIDBUFFEROFFSETORCOUNT) row(D3D11_MESSAGE_ID_HSSETCONSTANTBUFFERS_INVALIDBUFFEROFFSETORCOUNT) \
    row(D3D11_MESSAGE_ID_GSSETCONSTANTBUFFERS_INVALIDBUFFEROFFSETORCOUNT) row(D3D11_MESSAGE_ID_PSSETCONSTANTBUFFERS_INVALIDBUFFEROFFSETORCOUNT) \
    row(D3D11_MESSAGE_ID_CSSETCONSTANTBUFFERS_INVALIDBUFFEROFFSETORCOUNT) row(D3D11_MESSAGE_ID_NEGOTIATECRPYTOSESSIONKEYEXCHANGE_INVALIDSIZE) \
    row(D3D11_MESSAGE_ID_NEGOTIATEAUTHENTICATEDCHANNELKEYEXCHANGE_INVALIDSIZE) row(D3D11_MESSAGE_ID_OFFERRESOURCES_INVALIDPRIORITY) \
    row(D3D11_MESSAGE_ID_GETCRYPTOSESSIONHANDLE_OUTOFMEMORY) row(D3D11_MESSAGE_ID_ACQUIREHANDLEFORCAPTURE_NULLPARAM) \
    row(D3D11_MESSAGE_ID_ACQUIREHANDLEFORCAPTURE_INVALIDTYPE) row(D3D11_MESSAGE_ID_ACQUIREHANDLEFORCAPTURE_INVALIDBIND) \
    row(D3D11_MESSAGE_ID_ACQUIREHANDLEFORCAPTURE_INVALIDARRAY) row(D3D11_MESSAGE_ID_VIDEOPROCESSORSETSTREAMROTATION_NULLPARAM) \
    row(D3D11_MESSAGE_ID_VIDEOPROCESSORSETSTREAMROTATION_INVALIDSTREAM) row(D3D11_MESSAGE_ID_VIDEOPROCESSORSETSTREAMROTATION_INVALID) \
    row(D3D11_MESSAGE_ID_VIDEOPROCESSORSETSTREAMROTATION_UNSUPPORTED) row(D3D11_MESSAGE_ID_VIDEOPROCESSORGETSTREAMROTATION_NULLPARAM) \
    row(D3D11_MESSAGE_ID_DEVICE_CLEARVIEW_INVALIDVIEW) row(D3D11_MESSAGE_ID_DEVICE_CREATEVERTEXSHADER_DOUBLEEXTENSIONSNOTSUPPORTED) \
    row(D3D11_MESSAGE_ID_DEVICE_CREATEVERTEXSHADER_SHADEREXTENSIONSNOTSUPPORTED) \
    row(D3D11_MESSAGE_ID_DEVICE_CREATEHULLSHADER_DOUBLEEXTENSIONSNOTSUPPORTED) \
    row(D3D11_MESSAGE_ID_DEVICE_CREATEHULLSHADER_SHADEREXTENSIONSNOTSUPPORTED) \
    row(D3D11_MESSAGE_ID_DEVICE_CREATEDOMAINSHADER_DOUBLEEXTENSIONSNOTSUPPORTED) \
    row(D3D11_MESSAGE_ID_DEVICE_CREATEDOMAINSHADER_SHADEREXTENSIONSNOTSUPPORTED) \
    row(D3D11_MESSAGE_ID_DEVICE_CREATEGEOMETRYSHADER_DOUBLEEXTENSIONSNOTSUPPORTED) \
    row(D3D11_MESSAGE_ID_DEVICE_CREATEGEOMETRYSHADER_SHADEREXTENSIONSNOTSUPPORTED) \
    row(D3D11_MESSAGE_ID_DEVICE_CREATEGEOMETRYSHADERWITHSTREAMOUTPUT_DOUBLEEXTENSIONSNOTSUPPORTED) \
    row(D3D11_MESSAGE_ID_DEVICE_CREATEGEOMETRYSHADERWITHSTREAMOUTPUT_SHADEREXTENSIONSNOTSUPPORTED) \
    row(D3D11_MESSAGE_ID_DEVICE_CREATEPIXELSHADER_DOUBLEEXTENSIONSNOTSUPPORTED) \
    row(D3D11_MESSAGE_ID_DEVICE_CREATEPIXELSHADER_SHADEREXTENSIONSNOTSUPPORTED) \
    row(D3D11_MESSAGE_ID_DEVICE_CREATECOMPUTESHADER_DOUBLEEXTENSIONSNOTSUPPORTED) \
    row(D3D11_MESSAGE_ID_DEVICE_CREATECOMPUTESHADER_SHADEREXTENSIONSNOTSUPPORTED) row(D3D11_MESSAGE_ID_DEVICE_SHADER_LINKAGE_MINPRECISION) \
    row(D3D11_MESSAGE_ID_VIDEOPROCESSORSETSTREAMALPHA_UNSUPPORTED) row(D3D11_MESSAGE_ID_VIDEOPROCESSORSETSTREAMPIXELASPECTRATIO_UNSUPPORTED) \
    row(D3D11_MESSAGE_ID_DEVICE_CREATEVERTEXSHADER_UAVSNOTSUPPORTED) row(D3D11_MESSAGE_ID_DEVICE_CREATEHULLSHADER_UAVSNOTSUPPORTED) \
    row(D3D11_MESSAGE_ID_DEVICE_CREATEDOMAINSHADER_UAVSNOTSUPPORTED) row(D3D11_MESSAGE_ID_DEVICE_CREATEGEOMETRYSHADER_UAVSNOTSUPPORTED) \
    row(D3D11_MESSAGE_ID_DEVICE_CREATEGEOMETRYSHADERWITHSTREAMOUTPUT_UAVSNOTSUPPORTED) row(D3D11_MESSAGE_ID_DEVICE_CREATEPIXELSHADER_UAVSNOTSUPPORTED) \
    row(D3D11_MESSAGE_ID_DEVICE_CREATECOMPUTESHADER_UAVSNOTSUPPORTED) \
    row(D3D11_MESSAGE_ID_DEVICE_OMSETRENDERTARGETSANDUNORDEREDACCESSVIEWS_INVALIDOFFSET) \
    row(D3D11_MESSAGE_ID_DEVICE_OMSETRENDERTARGETSANDUNORDEREDACCESSVIEWS_TOOMANYVIEWS) row(D3D11_MESSAGE_ID_DEVICE_CLEARVIEW_NOTSUPPORTED) \
    row(D3D11_MESSAGE_ID_SWAPDEVICECONTEXTSTATE_NOTSUPPORTED) row(D3D11_MESSAGE_ID_UPDATESUBRESOURCE_PREFERUPDATESUBRESOURCE1) \
    row(D3D11_MESSAGE_ID_GETDC_INACCESSIBLE) row(D3D11_MESSAGE_ID_DEVICE_CLEARVIEW_INVALIDRECT) \
    row(D3D11_MESSAGE_ID_DEVICE_DRAW_SAMPLE_MASK_IGNORED_ON_FL9) row(D3D11_MESSAGE_ID_DEVICE_OPEN_SHARED_RESOURCE1_NOT_SUPPORTED) \
    row(D3D11_MESSAGE_ID_DEVICE_OPEN_SHARED_RESOURCE_BY_NAME_NOT_SUPPORTED) row(D3D11_MESSAGE_ID_ENQUEUESETEVENT_NOT_SUPPORTED) \
    row(D3D11_MESSAGE_ID_OFFERRELEASE_NOT_SUPPORTED) row(D3D11_MESSAGE_ID_OFFERRESOURCES_INACCESSIBLE) \
    row(D3D11_MESSAGE_ID_CREATEVIDEOPROCESSORINPUTVIEW_INVALIDMSAA) row(D3D11_MESSAGE_ID_CREATEVIDEOPROCESSOROUTPUTVIEW_INVALIDMSAA) \
    row(D3D11_MESSAGE_ID_DEVICE_CLEARVIEW_INVALIDSOURCERECT) row(D3D11_MESSAGE_ID_DEVICE_CLEARVIEW_EMPTYRECT) \
    row(D3D11_MESSAGE_ID_UPDATESUBRESOURCE_EMPTYDESTBOX) row(D3D11_MESSAGE_ID_COPYSUBRESOURCEREGION_EMPTYSOURCEBOX) \
    row(D3D11_MESSAGE_ID_DEVICE_DRAW_OM_RENDER_TARGET_DOES_NOT_SUPPORT_LOGIC_OPS) row(D3D11_MESSAGE_ID_DEVICE_DRAW_DEPTHSTENCILVIEW_NOT_SET) \
    row(D3D11_MESSAGE_ID_DEVICE_DRAW_RENDERTARGETVIEW_NOT_SET) row(D3D11_MESSAGE_ID_DEVICE_DRAW_RENDERTARGETVIEW_NOT_SET_DUE_TO_FLIP_PRESENT) \
    row(D3D11_MESSAGE_ID_DEVICE_UNORDEREDACCESSVIEW_NOT_SET_DUE_TO_FLIP_PRESENT) row(D3D11_MESSAGE_ID_GETDATAFORNEWHARDWAREKEY_NULLPARAM) \
    row(D3D11_MESSAGE_ID_CHECKCRYPTOSESSIONSTATUS_NULLPARAM) row(D3D11_MESSAGE_ID_GETCRYPTOSESSIONPRIVATEDATASIZE_NULLPARAM) \
    row(D3D11_MESSAGE_ID_GETVIDEODECODERCAPS_NULLPARAM) row(D3D11_MESSAGE_ID_GETVIDEODECODERCAPS_ZEROWIDTHHEIGHT) \
    row(D3D11_MESSAGE_ID_CHECKVIDEODECODERDOWNSAMPLING_NULLPARAM) row(D3D11_MESSAGE_ID_CHECKVIDEODECODERDOWNSAMPLING_INVALIDCOLORSPACE) \
    row(D3D11_MESSAGE_ID_CHECKVIDEODECODERDOWNSAMPLING_ZEROWIDTHHEIGHT) row(D3D11_MESSAGE_ID_VIDEODECODERENABLEDOWNSAMPLING_NULLPARAM) \
    row(D3D11_MESSAGE_ID_VIDEODECODERENABLEDOWNSAMPLING_UNSUPPORTED) row(D3D11_MESSAGE_ID_VIDEODECODERUPDATEDOWNSAMPLING_NULLPARAM) \
    row(D3D11_MESSAGE_ID_VIDEODECODERUPDATEDOWNSAMPLING_UNSUPPORTED) row(D3D11_MESSAGE_ID_CHECKVIDEOPROCESSORFORMATCONVERSION_NULLPARAM) \
    row(D3D11_MESSAGE_ID_VIDEOPROCESSORSETOUTPUTCOLORSPACE1_NULLPARAM) row(D3D11_MESSAGE_ID_VIDEOPROCESSORGETOUTPUTCOLORSPACE1_NULLPARAM) \
    row(D3D11_MESSAGE_ID_VIDEOPROCESSORSETSTREAMCOLORSPACE1_NULLPARAM) row(D3D11_MESSAGE_ID_VIDEOPROCESSORSETSTREAMCOLORSPACE1_INVALIDSTREAM) \
    row(D3D11_MESSAGE_ID_VIDEOPROCESSORSETSTREAMMIRROR_NULLPARAM) row(D3D11_MESSAGE_ID_VIDEOPROCESSORSETSTREAMMIRROR_INVALIDSTREAM) \
    row(D3D11_MESSAGE_ID_VIDEOPROCESSORSETSTREAMMIRROR_UNSUPPORTED) row(D3D11_MESSAGE_ID_VIDEOPROCESSORGETSTREAMCOLORSPACE1_NULLPARAM) \
    row(D3D11_MESSAGE_ID_VIDEOPROCESSORGETSTREAMMIRROR_NULLPARAM) row(D3D11_MESSAGE_ID_RECOMMENDVIDEODECODERDOWNSAMPLING_NULLPARAM) \
    row(D3D11_MESSAGE_ID_RECOMMENDVIDEODECODERDOWNSAMPLING_INVALIDCOLORSPACE) row(D3D11_MESSAGE_ID_RECOMMENDVIDEODECODERDOWNSAMPLING_ZEROWIDTHHEIGHT) \
    row(D3D11_MESSAGE_ID_VIDEOPROCESSORSETOUTPUTSHADERUSAGE_NULLPARAM) row(D3D11_MESSAGE_ID_VIDEOPROCESSORGETOUTPUTSHADERUSAGE_NULLPARAM) \
    row(D3D11_MESSAGE_ID_VIDEOPROCESSORGETBEHAVIORHINTS_NULLPARAM) row(D3D11_MESSAGE_ID_VIDEOPROCESSORGETBEHAVIORHINTS_INVALIDSTREAMCOUNT) \
    row(D3D11_MESSAGE_ID_VIDEOPROCESSORGETBEHAVIORHINTS_TARGETRECT) row(D3D11_MESSAGE_ID_VIDEOPROCESSORGETBEHAVIORHINTS_INVALIDSOURCERECT) \
    row(D3D11_MESSAGE_ID_VIDEOPROCESSORGETBEHAVIORHINTS_INVALIDDESTRECT) \
    row(D3D11_MESSAGE_ID_GETCRYPTOSESSIONPRIVATEDATASIZE_INVALID_KEY_EXCHANGE_TYPE) row(D3D11_MESSAGE_ID_DEVICE_OPEN_SHARED_RESOURCE1_ACCESS_DENIED) \
    row(D3D11_MESSAGE_ID_D3D11_1_MESSAGES_END) row(D3D11_MESSAGE_ID_D3D11_2_MESSAGES_START) row(D3D11_MESSAGE_ID_CREATEBUFFER_INVALIDUSAGE) \
    row(D3D11_MESSAGE_ID_CREATETEXTURE1D_INVALIDUSAGE) row(D3D11_MESSAGE_ID_CREATETEXTURE2D_INVALIDUSAGE) \
    row(D3D11_MESSAGE_ID_CREATEINPUTLAYOUT_LEVEL9_STEPRATE_NOT_1) row(D3D11_MESSAGE_ID_CREATEINPUTLAYOUT_LEVEL9_INSTANCING_NOT_SUPPORTED) \
    row(D3D11_MESSAGE_ID_UPDATETILEMAPPINGS_INVALID_PARAMETER) row(D3D11_MESSAGE_ID_COPYTILEMAPPINGS_INVALID_PARAMETER) \
    row(D3D11_MESSAGE_ID_COPYTILES_INVALID_PARAMETER) row(D3D11_MESSAGE_ID_UPDATETILES_INVALID_PARAMETER) \
    row(D3D11_MESSAGE_ID_RESIZETILEPOOL_INVALID_PARAMETER) row(D3D11_MESSAGE_ID_TILEDRESOURCEBARRIER_INVALID_PARAMETER) \
    row(D3D11_MESSAGE_ID_NULL_TILE_MAPPING_ACCESS_WARNING) row(D3D11_MESSAGE_ID_NULL_TILE_MAPPING_ACCESS_ERROR) \
    row(D3D11_MESSAGE_ID_DIRTY_TILE_MAPPING_ACCESS) row(D3D11_MESSAGE_ID_DUPLICATE_TILE_MAPPINGS_IN_COVERED_AREA) \
    row(D3D11_MESSAGE_ID_TILE_MAPPINGS_IN_COVERED_AREA_DUPLICATED_OUTSIDE) row(D3D11_MESSAGE_ID_TILE_MAPPINGS_SHARED_BETWEEN_INCOMPATIBLE_RESOURCES) \
    row(D3D11_MESSAGE_ID_TILE_MAPPINGS_SHARED_BETWEEN_INPUT_AND_OUTPUT) row(D3D11_MESSAGE_ID_CHECKMULTISAMPLEQUALITYLEVELS_INVALIDFLAGS) \
    row(D3D11_MESSAGE_ID_GETRESOURCETILING_NONTILED_RESOURCE) row(D3D11_MESSAGE_ID_RESIZETILEPOOL_SHRINK_WITH_MAPPINGS_STILL_DEFINED_PAST_END) \
    row(D3D11_MESSAGE_ID_NEED_TO_CALL_TILEDRESOURCEBARRIER) row(D3D11_MESSAGE_ID_CREATEDEVICE_INVALIDARGS) row(D3D11_MESSAGE_ID_CREATEDEVICE_WARNING) \
    row(D3D11_MESSAGE_ID_CLEARUNORDEREDACCESSVIEWUINT_HAZARD) row(D3D11_MESSAGE_ID_CLEARUNORDEREDACCESSVIEWFLOAT_HAZARD) \
    row(D3D11_MESSAGE_ID_TILED_RESOURCE_TIER_1_BUFFER_TEXTURE_MISMATCH) row(D3D11_MESSAGE_ID_CREATE_CRYPTOSESSION) \
    row(D3D11_MESSAGE_ID_CREATE_AUTHENTICATEDCHANNEL) row(D3D11_MESSAGE_ID_LIVE_CRYPTOSESSION) row(D3D11_MESSAGE_ID_LIVE_AUTHENTICATEDCHANNEL) \
    row(D3D11_MESSAGE_ID_DESTROY_CRYPTOSESSION) row(D3D11_MESSAGE_ID_DESTROY_AUTHENTICATEDCHANNEL) row(D3D11_MESSAGE_ID_D3D11_2_MESSAGES_END) \
    row(D3D11_MESSAGE_ID_D3D11_3_MESSAGES_START) row(D3D11_MESSAGE_ID_CREATERASTERIZERSTATE_INVALID_CONSERVATIVERASTERMODE) \
    row(D3D11_MESSAGE_ID_DEVICE_DRAW_INVALID_SYSTEMVALUE) row(D3D11_MESSAGE_ID_CREATEQUERYORPREDICATE_INVALIDCONTEXTTYPE) \
    row(D3D11_MESSAGE_ID_CREATEQUERYORPREDICATE_DECODENOTSUPPORTED) row(D3D11_MESSAGE_ID_CREATEQUERYORPREDICATE_ENCODENOTSUPPORTED) \
    row(D3D11_MESSAGE_ID_CREATESHADERRESOURCEVIEW_INVALIDPLANEINDEX) row(D3D11_MESSAGE_ID_CREATESHADERRESOURCEVIEW_INVALIDVIDEOPLANEINDEX) \
    row(D3D11_MESSAGE_ID_CREATESHADERRESOURCEVIEW_AMBIGUOUSVIDEOPLANEINDEX) row(D3D11_MESSAGE_ID_CREATERENDERTARGETVIEW_INVALIDPLANEINDEX) \
    row(D3D11_MESSAGE_ID_CREATERENDERTARGETVIEW_INVALIDVIDEOPLANEINDEX) row(D3D11_MESSAGE_ID_CREATERENDERTARGETVIEW_AMBIGUOUSVIDEOPLANEINDEX) \
    row(D3D11_MESSAGE_ID_CREATEUNORDEREDACCESSVIEW_INVALIDPLANEINDEX) row(D3D11_MESSAGE_ID_CREATEUNORDEREDACCESSVIEW_INVALIDVIDEOPLANEINDEX) \
    row(D3D11_MESSAGE_ID_CREATEUNORDEREDACCESSVIEW_AMBIGUOUSVIDEOPLANEINDEX) row(D3D11_MESSAGE_ID_JPEGDECODE_INVALIDSCANDATAOFFSET) \
    row(D3D11_MESSAGE_ID_JPEGDECODE_NOTSUPPORTED) row(D3D11_MESSAGE_ID_JPEGDECODE_DIMENSIONSTOOLARGE) \
    row(D3D11_MESSAGE_ID_JPEGDECODE_INVALIDCOMPONENTS) row(D3D11_MESSAGE_ID_JPEGDECODE_DESTINATIONNOT2D) \
    row(D3D11_MESSAGE_ID_JPEGDECODE_TILEDRESOURCESUNSUPPORTED) row(D3D11_MESSAGE_ID_JPEGDECODE_GUARDRECTSUNSUPPORTED) \
    row(D3D11_MESSAGE_ID_JPEGDECODE_FORMATUNSUPPORTED) row(D3D11_MESSAGE_ID_JPEGDECODE_INVALIDSUBRESOURCE) \
    row(D3D11_MESSAGE_ID_JPEGDECODE_INVALIDMIPLEVEL) row(D3D11_MESSAGE_ID_JPEGDECODE_EMPTYDESTBOX) row(D3D11_MESSAGE_ID_JPEGDECODE_DESTBOXNOT2D) \
    row(D3D11_MESSAGE_ID_JPEGDECODE_DESTBOXNOTSUB) row(D3D11_MESSAGE_ID_JPEGDECODE_DESTBOXESINTERSECT) \
    row(D3D11_MESSAGE_ID_JPEGDECODE_XSUBSAMPLEMISMATCH) row(D3D11_MESSAGE_ID_JPEGDECODE_YSUBSAMPLEMISMATCH) \
    row(D3D11_MESSAGE_ID_JPEGDECODE_XSUBSAMPLEODD) row(D3D11_MESSAGE_ID_JPEGDECODE_YSUBSAMPLEODD) \
    row(D3D11_MESSAGE_ID_JPEGDECODE_OUTPUTDIMENSIONSTOOLARGE) row(D3D11_MESSAGE_ID_JPEGDECODE_NONPOW2SCALEUNSUPPORTED) \
    row(D3D11_MESSAGE_ID_JPEGDECODE_FRACTIONALDOWNSCALETOLARGE) row(D3D11_MESSAGE_ID_JPEGDECODE_CHROMASIZEMISMATCH) \
    row(D3D11_MESSAGE_ID_JPEGDECODE_LUMACHROMASIZEMISMATCH) row(D3D11_MESSAGE_ID_JPEGDECODE_INVALIDNUMDESTINATIONS) \
    row(D3D11_MESSAGE_ID_JPEGDECODE_SUBBOXUNSUPPORTED) row(D3D11_MESSAGE_ID_JPEGDECODE_1DESTUNSUPPORTEDFORMAT) \
    row(D3D11_MESSAGE_ID_JPEGDECODE_3DESTUNSUPPORTEDFORMAT) row(D3D11_MESSAGE_ID_JPEGDECODE_SCALEUNSUPPORTED) \
    row(D3D11_MESSAGE_ID_JPEGDECODE_INVALIDSOURCESIZE) row(D3D11_MESSAGE_ID_JPEGDECODE_INVALIDCOPYFLAGS) row(D3D11_MESSAGE_ID_JPEGDECODE_HAZARD) \
    row(D3D11_MESSAGE_ID_JPEGDECODE_UNSUPPORTEDSRCBUFFERUSAGE) row(D3D11_MESSAGE_ID_JPEGDECODE_UNSUPPORTEDSRCBUFFERMISCFLAGS) \
    row(D3D11_MESSAGE_ID_JPEGDECODE_UNSUPPORTEDDSTTEXTUREUSAGE) row(D3D11_MESSAGE_ID_JPEGDECODE_BACKBUFFERNOTSUPPORTED) \
    row(D3D11_MESSAGE_ID_JPEGDECODE_UNSUPPRTEDCOPYFLAGS) row(D3D11_MESSAGE_ID_JPEGENCODE_NOTSUPPORTED) \
    row(D3D11_MESSAGE_ID_JPEGENCODE_INVALIDSCANDATAOFFSET) row(D3D11_MESSAGE_ID_JPEGENCODE_INVALIDCOMPONENTS) \
    row(D3D11_MESSAGE_ID_JPEGENCODE_SOURCENOT2D) row(D3D11_MESSAGE_ID_JPEGENCODE_TILEDRESOURCESUNSUPPORTED) \
    row(D3D11_MESSAGE_ID_JPEGENCODE_GUARDRECTSUNSUPPORTED) row(D3D11_MESSAGE_ID_JPEGENCODE_XSUBSAMPLEMISMATCH) \
    row(D3D11_MESSAGE_ID_JPEGENCODE_YSUBSAMPLEMISMATCH) row(D3D11_MESSAGE_ID_JPEGENCODE_FORMATUNSUPPORTED) \
    row(D3D11_MESSAGE_ID_JPEGENCODE_INVALIDSUBRESOURCE) row(D3D11_MESSAGE_ID_JPEGENCODE_INVALIDMIPLEVEL) \
    row(D3D11_MESSAGE_ID_JPEGENCODE_DIMENSIONSTOOLARGE) row(D3D11_MESSAGE_ID_JPEGENCODE_HAZARD) \
    row(D3D11_MESSAGE_ID_JPEGENCODE_UNSUPPORTEDDSTBUFFERUSAGE) row(D3D11_MESSAGE_ID_JPEGENCODE_UNSUPPORTEDDSTBUFFERMISCFLAGS) \
    row(D3D11_MESSAGE_ID_JPEGENCODE_UNSUPPORTEDSRCTEXTUREUSAGE) row(D3D11_MESSAGE_ID_JPEGENCODE_BACKBUFFERNOTSUPPORTED) \
    row(D3D11_MESSAGE_ID_CREATEQUERYORPREDICATE_UNSUPPORTEDCONTEXTTTYPEFORQUERY) row(D3D11_MESSAGE_ID_FLUSH1_INVALIDCONTEXTTYPE) \
    row(D3D11_MESSAGE_ID_DEVICE_SETHARDWAREPROTECTION_INVALIDCONTEXT) row(D3D11_MESSAGE_ID_VIDEOPROCESSORSETOUTPUTHDRMETADATA_NULLPARAM) \
    row(D3D11_MESSAGE_ID_VIDEOPROCESSORSETOUTPUTHDRMETADATA_INVALIDSIZE) row(D3D11_MESSAGE_ID_VIDEOPROCESSORGETOUTPUTHDRMETADATA_NULLPARAM) \
    row(D3D11_MESSAGE_ID_VIDEOPROCESSORGETOUTPUTHDRMETADATA_INVALIDSIZE) row(D3D11_MESSAGE_ID_VIDEOPROCESSORSETSTREAMHDRMETADATA_NULLPARAM) \
    row(D3D11_MESSAGE_ID_VIDEOPROCESSORSETSTREAMHDRMETADATA_INVALIDSTREAM) row(D3D11_MESSAGE_ID_VIDEOPROCESSORSETSTREAMHDRMETADATA_INVALIDSIZE) \
    row(D3D11_MESSAGE_ID_VIDEOPROCESSORGETSTREAMHDRMETADATA_NULLPARAM) row(D3D11_MESSAGE_ID_VIDEOPROCESSORGETSTREAMHDRMETADATA_INVALIDSTREAM) \
    row(D3D11_MESSAGE_ID_VIDEOPROCESSORGETSTREAMHDRMETADATA_INVALIDSIZE) row(D3D11_MESSAGE_ID_VIDEOPROCESSORGETSTREAMFRAMEFORMAT_INVALIDSTREAM) \
    row(D3D11_MESSAGE_ID_VIDEOPROCESSORGETSTREAMCOLORSPACE_INVALIDSTREAM) row(D3D11_MESSAGE_ID_VIDEOPROCESSORGETSTREAMOUTPUTRATE_INVALIDSTREAM) \
    row(D3D11_MESSAGE_ID_VIDEOPROCESSORGETSTREAMSOURCERECT_INVALIDSTREAM) row(D3D11_MESSAGE_ID_VIDEOPROCESSORGETSTREAMDESTRECT_INVALIDSTREAM) \
    row(D3D11_MESSAGE_ID_VIDEOPROCESSORGETSTREAMALPHA_INVALIDSTREAM) row(D3D11_MESSAGE_ID_VIDEOPROCESSORGETSTREAMPALETTE_INVALIDSTREAM) \
    row(D3D11_MESSAGE_ID_VIDEOPROCESSORGETSTREAMPIXELASPECTRATIO_INVALIDSTREAM) row(D3D11_MESSAGE_ID_VIDEOPROCESSORGETSTREAMLUMAKEY_INVALIDSTREAM) \
    row(D3D11_MESSAGE_ID_VIDEOPROCESSORGETSTREAMSTEREOFORMAT_INVALIDSTREAM) \
    row(D3D11_MESSAGE_ID_VIDEOPROCESSORGETSTREAMAUTOPROCESSINGMODE_INVALIDSTREAM) row(D3D11_MESSAGE_ID_VIDEOPROCESSORGETSTREAMFILTER_INVALIDSTREAM) \
    row(D3D11_MESSAGE_ID_VIDEOPROCESSORGETSTREAMROTATION_INVALIDSTREAM) row(D3D11_MESSAGE_ID_VIDEOPROCESSORGETSTREAMCOLORSPACE1_INVALIDSTREAM) \
    row(D3D11_MESSAGE_ID_VIDEOPROCESSORGETSTREAMMIRROR_INVALIDSTREAM) row(D3D11_MESSAGE_ID_CREATE_FENCE) row(D3D11_MESSAGE_ID_LIVE_FENCE) \
    row(D3D11_MESSAGE_ID_DESTROY_FENCE) row(D3D11_MESSAGE_ID_CREATE_SYNCHRONIZEDCHANNEL) row(D3D11_MESSAGE_ID_LIVE_SYNCHRONIZEDCHANNEL) \
    row(D3D11_MESSAGE_ID_DESTROY_SYNCHRONIZEDCHANNEL) row(D3D11_MESSAGE_ID_CREATEFENCE_INVALIDFLAGS) row(D3D11_MESSAGE_ID_D3D11_3_MESSAGES_END) \
    row(D3D11_MESSAGE_ID_D3D11_5_MESSAGES_START) row(D3D11_MESSAGE_ID_NEGOTIATECRYPTOSESSIONKEYEXCHANGEMT_INVALIDKEYEXCHANGETYPE) \
    row(D3D11_MESSAGE_ID_NEGOTIATECRYPTOSESSIONKEYEXCHANGEMT_NOT_SUPPORTED) row(D3D11_MESSAGE_ID_DECODERBEGINFRAME_INVALID_HISTOGRAM_COMPONENT_COUNT) \
    row(D3D11_MESSAGE_ID_DECODERBEGINFRAME_INVALID_HISTOGRAM_COMPONENT) row(D3D11_MESSAGE_ID_DECODERBEGINFRAME_INVALID_HISTOGRAM_BUFFER_SIZE) \
    row(D3D11_MESSAGE_ID_DECODERBEGINFRAME_INVALID_HISTOGRAM_BUFFER_USAGE) row(D3D11_MESSAGE_ID_DECODERBEGINFRAME_INVALID_HISTOGRAM_BUFFER_MISC_FLAGS) \
    row(D3D11_MESSAGE_ID_DECODERBEGINFRAME_INVALID_HISTOGRAM_BUFFER_OFFSET) row(D3D11_MESSAGE_ID_CREATE_TRACKEDWORKLOAD) \
    row(D3D11_MESSAGE_ID_LIVE_TRACKEDWORKLOAD) row(D3D11_MESSAGE_ID_DESTROY_TRACKEDWORKLOAD) row(D3D11_MESSAGE_ID_CREATE_TRACKED_WORKLOAD_NULLPARAM) \
    row(D3D11_MESSAGE_ID_CREATE_TRACKED_WORKLOAD_INVALID_MAX_INSTANCES) row(D3D11_MESSAGE_ID_CREATE_TRACKED_WORKLOAD_INVALID_DEADLINE_TYPE) \
    row(D3D11_MESSAGE_ID_CREATE_TRACKED_WORKLOAD_INVALID_ENGINE_TYPE) row(D3D11_MESSAGE_ID_MULTIPLE_TRACKED_WORKLOADS) \
    row(D3D11_MESSAGE_ID_MULTIPLE_TRACKED_WORKLOAD_PAIRS) row(D3D11_MESSAGE_ID_INCOMPLETE_TRACKED_WORKLOAD_PAIR) \
    row(D3D11_MESSAGE_ID_OUT_OF_ORDER_TRACKED_WORKLOAD_PAIR) row(D3D11_MESSAGE_ID_CANNOT_ADD_TRACKED_WORKLOAD) \
    row(D3D11_MESSAGE_ID_TRACKED_WORKLOAD_NOT_SUPPORTED) row(D3D11_MESSAGE_ID_TRACKED_WORKLOAD_ENGINE_TYPE_NOT_FOUND) \
    row(D3D11_MESSAGE_ID_NO_TRACKED_WORKLOAD_SLOT_AVAILABLE) row(D3D11_MESSAGE_ID_END_TRACKED_WORKLOAD_INVALID_ARG) \
    row(D3D11_MESSAGE_ID_TRACKED_WORKLOAD_DISJOINT_FAILURE) row(D3D11_MESSAGE_ID_D3D11_5_MESSAGES_END) row(D3D11_MESSAGE_SEVERITY_CORRUPTION) \
    row(D3D11_MESSAGE_SEVERITY_ERROR) row(D3D11_MESSAGE_SEVERITY_WARNING) row(D3D11_MESSAGE_SEVERITY_INFO) row(D3D11_MESSAGE_SEVERITY_MESSAGE) \
    row(D3D11_QUERY_EVENT) row(D3D11_QUERY_OCCLUSION) row(D3D11_QUERY_TIMESTAMP) row(D3D11_QUERY_TIMESTAMP_DISJOINT) \
    row(D3D11_QUERY_PIPELINE_STATISTICS) row(D3D11_QUERY_OCCLUSION_PREDICATE) row(D3D11_QUERY_SO_STATISTICS) row(D3D11_QUERY_SO_OVERFLOW_PREDICATE) \
    row(D3D11_QUERY_SO_STATISTICS_STREAM0) row(D3D11_QUERY_SO_OVERFLOW_PREDICATE_STREAM0) row(D3D11_QUERY_SO_STATISTICS_STREAM1) \
    row(D3D11_QUERY_SO_OVERFLOW_PREDICATE_STREAM1) row(D3D11_QUERY_SO_STATISTICS_STREAM2) row(D3D11_QUERY_SO_OVERFLOW_PREDICATE_STREAM2) \
    row(D3D11_QUERY_SO_STATISTICS_STREAM3) row(D3D11_QUERY_SO_OVERFLOW_PREDICATE_STREAM3) row(D3D11_QUERY_MISC_PREDICATEHINT) \
    row(D3D11_RAISE_FLAG_DRIVER_INTERNAL_ERROR) row(D3D11_RESOURCE_DIMENSION_UNKNOWN) row(D3D11_RESOURCE_DIMENSION_BUFFER) \
    row(D3D11_RESOURCE_DIMENSION_TEXTURE1D) row(D3D11_RESOURCE_DIMENSION_TEXTURE2D) row(D3D11_RESOURCE_DIMENSION_TEXTURE3D) \
    row(D3D11_RESOURCE_MISC_GENERATE_MIPS) row(D3D11_RESOURCE_MISC_SHARED) row(D3D11_RESOURCE_MISC_TEXTURECUBE) \
    row(D3D11_RESOURCE_MISC_DRAWINDIRECT_ARGS) row(D3D11_RESOURCE_MISC_BUFFER_ALLOW_RAW_VIEWS) row(D3D11_RESOURCE_MISC_BUFFER_STRUCTURED) \
    row(D3D11_RESOURCE_MISC_RESOURCE_CLAMP) row(D3D11_RESOURCE_MISC_SHARED_KEYEDMUTEX) row(D3D11_RESOURCE_MISC_GDI_COMPATIBLE) \
    row(D3D11_RESOURCE_MISC_SHARED_NTHANDLE) row(D3D11_RESOURCE_MISC_RESTRICTED_CONTENT) row(D3D11_RESOURCE_MISC_RESTRICT_SHARED_RESOURCE) \
    row(D3D11_RESOURCE_MISC_RESTRICT_SHARED_RESOURCE_DRIVER) row(D3D11_RESOURCE_MISC_GUARDED) row(D3D11_RESOURCE_MISC_TILE_POOL) \
    row(D3D11_RESOURCE_MISC_TILED) row(D3D11_RESOURCE_MISC_HW_PROTECTED) row(D3D11_RESOURCE_MISC_SHARED_DISPLAYABLE) \
    row(D3D11_RESOURCE_MISC_SHARED_EXCLUSIVE_WRITER) row(D3D11_RLDO_SUMMARY) row(D3D11_RLDO_DETAIL) row(D3D11_RLDO_IGNORE_INTERNAL) \
    row(D3D11_RTV_DIMENSION_UNKNOWN) row(D3D11_RTV_DIMENSION_BUFFER) row(D3D11_RTV_DIMENSION_TEXTURE1D) row(D3D11_RTV_DIMENSION_TEXTURE1DARRAY) \
    row(D3D11_RTV_DIMENSION_TEXTURE2D) row(D3D11_RTV_DIMENSION_TEXTURE2DARRAY) row(D3D11_RTV_DIMENSION_TEXTURE2DMS) \
    row(D3D11_RTV_DIMENSION_TEXTURE2DMSARRAY) row(D3D11_RTV_DIMENSION_TEXTURE3D) row(D3D11_SHADER_CACHE_SUPPORT_NONE) \
    row(D3D11_SHADER_CACHE_SUPPORT_AUTOMATIC_INPROC_CACHE) row(D3D11_SHADER_CACHE_SUPPORT_AUTOMATIC_DISK_CACHE) row(D3D11_SHADER_MIN_PRECISION_10_BIT) \
    row(D3D11_SHADER_MIN_PRECISION_16_BIT) row(D3D11_SHADER_TRACKING_OPTION_IGNORE) row(D3D11_SHADER_TRACKING_OPTION_TRACK_UNINITIALIZED) \
    row(D3D11_SHADER_TRACKING_OPTION_TRACK_RAW) row(D3D11_SHADER_TRACKING_OPTION_TRACK_WAR) row(D3D11_SHADER_TRACKING_OPTION_TRACK_WAW) \
    row(D3D11_SHADER_TRACKING_OPTION_ALLOW_SAME) row(D3D11_SHADER_TRACKING_OPTION_TRACK_ATOMIC_CONSISTENCY) \
    row(D3D11_SHADER_TRACKING_OPTION_TRACK_RAW_ACROSS_THREADGROUPS) row(D3D11_SHADER_TRACKING_OPTION_TRACK_WAR_ACROSS_THREADGROUPS) \
    row(D3D11_SHADER_TRACKING_OPTION_TRACK_WAW_ACROSS_THREADGROUPS) row(D3D11_SHADER_TRACKING_OPTION_TRACK_ATOMIC_CONSISTENCY_ACROSS_THREADGROUPS) \
    row(D3D11_SHADER_TRACKING_OPTION_UAV_SPECIFIC_FLAGS) row(D3D11_SHADER_TRACKING_OPTION_ALL_HAZARDS) \
    row(D3D11_SHADER_TRACKING_OPTION_ALL_HAZARDS_ALLOWING_SAME) row(D3D11_SHADER_TRACKING_OPTION_ALL_OPTIONS) \
    row(D3D11_SHADER_TRACKING_RESOURCE_TYPE_NONE) row(D3D11_SHADER_TRACKING_RESOURCE_TYPE_UAV_DEVICEMEMORY) \
    row(D3D11_SHADER_TRACKING_RESOURCE_TYPE_NON_UAV_DEVICEMEMORY) row(D3D11_SHADER_TRACKING_RESOURCE_TYPE_ALL_DEVICEMEMORY) \
    row(D3D11_SHADER_TRACKING_RESOURCE_TYPE_GROUPSHARED_MEMORY) row(D3D11_SHADER_TRACKING_RESOURCE_TYPE_ALL_SHARED_MEMORY) \
    row(D3D11_SHADER_TRACKING_RESOURCE_TYPE_GROUPSHARED_NON_UAV) row(D3D11_SHADER_TRACKING_RESOURCE_TYPE_ALL) row(D3D11_VERTEX_SHADER) \
    row(D3D11_HULL_SHADER) row(D3D11_DOMAIN_SHADER) row(D3D11_GEOMETRY_SHADER) row(D3D11_PIXEL_SHADER) row(D3D11_COMPUTE_SHADER) \
    row(D3D11_SHVER_PIXEL_SHADER) row(D3D11_SHVER_VERTEX_SHADER) row(D3D11_SHVER_GEOMETRY_SHADER) row(D3D11_SHVER_HULL_SHADER) \
    row(D3D11_SHVER_DOMAIN_SHADER) row(D3D11_SHVER_COMPUTE_SHADER) row(D3D11_SHVER_RESERVED0) row(D3D11_SHARED_RESOURCE_TIER_0) \
    row(D3D11_SHARED_RESOURCE_TIER_1) row(D3D11_SHARED_RESOURCE_TIER_2) row(D3D11_SHARED_RESOURCE_TIER_3) row(D3D11_STANDARD_MULTISAMPLE_PATTERN) \
    row(D3D11_CENTER_MULTISAMPLE_PATTERN) row(D3D11_STENCIL_OP_KEEP) row(D3D11_STENCIL_OP_ZERO) row(D3D11_STENCIL_OP_REPLACE) \
    row(D3D11_STENCIL_OP_INCR_SAT) row(D3D11_STENCIL_OP_DECR_SAT) row(D3D11_STENCIL_OP_INVERT) row(D3D11_STENCIL_OP_INCR) row(D3D11_STENCIL_OP_DECR) \
    row(D3D11_TEXTURECUBE_FACE_POSITIVE_X) row(D3D11_TEXTURECUBE_FACE_NEGATIVE_X) row(D3D11_TEXTURECUBE_FACE_POSITIVE_Y) \
    row(D3D11_TEXTURECUBE_FACE_NEGATIVE_Y) row(D3D11_TEXTURECUBE_FACE_POSITIVE_Z) row(D3D11_TEXTURECUBE_FACE_NEGATIVE_Z) \
    row(D3D11_TEXTURE_ADDRESS_WRAP) row(D3D11_TEXTURE_ADDRESS_MIRROR) row(D3D11_TEXTURE_ADDRESS_CLAMP) row(D3D11_TEXTURE_ADDRESS_BORDER) \
    row(D3D11_TEXTURE_ADDRESS_MIRROR_ONCE) row(D3D11_TEXTURE_LAYOUT_UNDEFINED) row(D3D11_TEXTURE_LAYOUT_ROW_MAJOR) \
    row(D3D11_TEXTURE_LAYOUT_64K_STANDARD_SWIZZLE) row(D3D11_TILED_RESOURCES_NOT_SUPPORTED) row(D3D11_TILED_RESOURCES_TIER_1) \
    row(D3D11_TILED_RESOURCES_TIER_2) row(D3D11_TILED_RESOURCES_TIER_3) row(D3D11_TILE_COPY_NO_OVERWRITE) \
    row(D3D11_TILE_COPY_LINEAR_BUFFER_TO_SWIZZLED_TILED_RESOURCE) row(D3D11_TILE_COPY_SWIZZLED_TILED_RESOURCE_TO_LINEAR_BUFFER) \
    row(D3D11_TILE_MAPPING_NO_OVERWRITE) row(D3D11_TILE_RANGE_NULL) row(D3D11_TILE_RANGE_SKIP) row(D3D11_TILE_RANGE_REUSE_SINGLE_TILE) \
    row(D3D11_TRACE_GS_INPUT_PRIMITIVE_UNDEFINED) row(D3D11_TRACE_GS_INPUT_PRIMITIVE_POINT) row(D3D11_TRACE_GS_INPUT_PRIMITIVE_LINE) \
    row(D3D11_TRACE_GS_INPUT_PRIMITIVE_TRIANGLE) row(D3D11_TRACE_GS_INPUT_PRIMITIVE_LINE_ADJ) row(D3D11_TRACE_GS_INPUT_PRIMITIVE_TRIANGLE_ADJ) \
    row(D3D11_TRACE_OUTPUT_NULL_REGISTER) row(D3D11_TRACE_INPUT_REGISTER) row(D3D11_TRACE_INPUT_PRIMITIVE_ID_REGISTER) \
    row(D3D11_TRACE_IMMEDIATE_CONSTANT_BUFFER) row(D3D11_TRACE_TEMP_REGISTER) row(D3D11_TRACE_INDEXABLE_TEMP_REGISTER) \
    row(D3D11_TRACE_OUTPUT_REGISTER) row(D3D11_TRACE_OUTPUT_DEPTH_REGISTER) row(D3D11_TRACE_CONSTANT_BUFFER) row(D3D11_TRACE_IMMEDIATE32) \
    row(D3D11_TRACE_SAMPLER) row(D3D11_TRACE_RESOURCE) row(D3D11_TRACE_RASTERIZER) row(D3D11_TRACE_OUTPUT_COVERAGE_MASK) row(D3D11_TRACE_STREAM) \
    row(D3D11_TRACE_THIS_POINTER) row(D3D11_TRACE_OUTPUT_CONTROL_POINT_ID_REGISTER) row(D3D11_TRACE_INPUT_FORK_INSTANCE_ID_REGISTER) \
    row(D3D11_TRACE_INPUT_JOIN_INSTANCE_ID_REGISTER) row(D3D11_TRACE_INPUT_CONTROL_POINT_REGISTER) row(D3D11_TRACE_OUTPUT_CONTROL_POINT_REGISTER) \
    row(D3D11_TRACE_INPUT_PATCH_CONSTANT_REGISTER) row(D3D11_TRACE_INPUT_DOMAIN_POINT_REGISTER) row(D3D11_TRACE_UNORDERED_ACCESS_VIEW) \
    row(D3D11_TRACE_THREAD_GROUP_SHARED_MEMORY) row(D3D11_TRACE_INPUT_THREAD_ID_REGISTER) row(D3D11_TRACE_INPUT_THREAD_GROUP_ID_REGISTER) \
    row(D3D11_TRACE_INPUT_THREAD_ID_IN_GROUP_REGISTER) row(D3D11_TRACE_INPUT_COVERAGE_MASK_REGISTER) \
    row(D3D11_TRACE_INPUT_THREAD_ID_IN_GROUP_FLATTENED_REGISTER) row(D3D11_TRACE_INPUT_GS_INSTANCE_ID_REGISTER) \
    row(D3D11_TRACE_OUTPUT_DEPTH_GREATER_EQUAL_REGISTER) row(D3D11_TRACE_OUTPUT_DEPTH_LESS_EQUAL_REGISTER) row(D3D11_TRACE_IMMEDIATE64) \
    row(D3D11_TRACE_INPUT_CYCLE_COUNTER_REGISTER) row(D3D11_TRACE_INTERFACE_POINTER) row(D3D11_UAV_DIMENSION_UNKNOWN) row(D3D11_UAV_DIMENSION_BUFFER) \
    row(D3D11_UAV_DIMENSION_TEXTURE1D) row(D3D11_UAV_DIMENSION_TEXTURE1DARRAY) row(D3D11_UAV_DIMENSION_TEXTURE2D) \
    row(D3D11_UAV_DIMENSION_TEXTURE2DARRAY) row(D3D11_UAV_DIMENSION_TEXTURE3D) row(D3D11_USAGE_DEFAULT) row(D3D11_USAGE_IMMUTABLE) \
    row(D3D11_USAGE_DYNAMIC) row(D3D11_USAGE_STAGING) row(D3D11_VDOV_DIMENSION_UNKNOWN) row(D3D11_VDOV_DIMENSION_TEXTURE2D) \
    row(D3D11_VIDEO_DECODER_BUFFER_PICTURE_PARAMETERS) row(D3D11_VIDEO_DECODER_BUFFER_MACROBLOCK_CONTROL) \
    row(D3D11_VIDEO_DECODER_BUFFER_RESIDUAL_DIFFERENCE) row(D3D11_VIDEO_DECODER_BUFFER_DEBLOCKING_CONTROL) \
    row(D3D11_VIDEO_DECODER_BUFFER_INVERSE_QUANTIZATION_MATRIX) row(D3D11_VIDEO_DECODER_BUFFER_SLICE_CONTROL) \
    row(D3D11_VIDEO_DECODER_BUFFER_BITSTREAM) row(D3D11_VIDEO_DECODER_BUFFER_MOTION_VECTOR) row(D3D11_VIDEO_DECODER_BUFFER_FILM_GRAIN) \
    row(D3D11_VIDEO_DECODER_CAPS_DOWNSAMPLE) row(D3D11_VIDEO_DECODER_CAPS_NON_REAL_TIME) row(D3D11_VIDEO_DECODER_CAPS_DOWNSAMPLE_DYNAMIC) \
    row(D3D11_VIDEO_DECODER_CAPS_DOWNSAMPLE_REQUIRED) row(D3D11_VIDEO_DECODER_CAPS_UNSUPPORTED) row(D3D11_VIDEO_DECODER_HISTOGRAM_COMPONENT_Y) \
    row(D3D11_VIDEO_DECODER_HISTOGRAM_COMPONENT_U) row(D3D11_VIDEO_DECODER_HISTOGRAM_COMPONENT_V) row(D3D11_VIDEO_DECODER_HISTOGRAM_COMPONENT_R) \
    row(D3D11_VIDEO_DECODER_HISTOGRAM_COMPONENT_G) row(D3D11_VIDEO_DECODER_HISTOGRAM_COMPONENT_B) row(D3D11_VIDEO_DECODER_HISTOGRAM_COMPONENT_A) \
    row(D3D11_VIDEO_DECODER_HISTOGRAM_COMPONENT_FLAG_NONE) row(D3D11_VIDEO_DECODER_HISTOGRAM_COMPONENT_FLAG_Y) \
    row(D3D11_VIDEO_DECODER_HISTOGRAM_COMPONENT_FLAG_U) row(D3D11_VIDEO_DECODER_HISTOGRAM_COMPONENT_FLAG_V) \
    row(D3D11_VIDEO_DECODER_HISTOGRAM_COMPONENT_FLAG_R) row(D3D11_VIDEO_DECODER_HISTOGRAM_COMPONENT_FLAG_G) \
    row(D3D11_VIDEO_DECODER_HISTOGRAM_COMPONENT_FLAG_B) row(D3D11_VIDEO_DECODER_HISTOGRAM_COMPONENT_FLAG_A) row(D3D11_VIDEO_FRAME_FORMAT_PROGRESSIVE) \
    row(D3D11_VIDEO_FRAME_FORMAT_INTERLACED_TOP_FIELD_FIRST) row(D3D11_VIDEO_FRAME_FORMAT_INTERLACED_BOTTOM_FIELD_FIRST) \
    row(D3D11_VIDEO_PROCESSOR_ALPHA_FILL_MODE_OPAQUE) row(D3D11_VIDEO_PROCESSOR_ALPHA_FILL_MODE_BACKGROUND) \
    row(D3D11_VIDEO_PROCESSOR_ALPHA_FILL_MODE_DESTINATION) row(D3D11_VIDEO_PROCESSOR_ALPHA_FILL_MODE_SOURCE_STREAM) \
    row(D3D11_VIDEO_PROCESSOR_AUTO_STREAM_CAPS_DENOISE) row(D3D11_VIDEO_PROCESSOR_AUTO_STREAM_CAPS_DERINGING) \
    row(D3D11_VIDEO_PROCESSOR_AUTO_STREAM_CAPS_EDGE_ENHANCEMENT) row(D3D11_VIDEO_PROCESSOR_AUTO_STREAM_CAPS_COLOR_CORRECTION) \
    row(D3D11_VIDEO_PROCESSOR_AUTO_STREAM_CAPS_FLESH_TONE_MAPPING) row(D3D11_VIDEO_PROCESSOR_AUTO_STREAM_CAPS_IMAGE_STABILIZATION) \
    row(D3D11_VIDEO_PROCESSOR_AUTO_STREAM_CAPS_SUPER_RESOLUTION) row(D3D11_VIDEO_PROCESSOR_AUTO_STREAM_CAPS_ANAMORPHIC_SCALING) \
    row(D3D11_VIDEO_PROCESSOR_BEHAVIOR_HINT_MULTIPLANE_OVERLAY_ROTATION) row(D3D11_VIDEO_PROCESSOR_BEHAVIOR_HINT_MULTIPLANE_OVERLAY_RESIZE) \
    row(D3D11_VIDEO_PROCESSOR_BEHAVIOR_HINT_MULTIPLANE_OVERLAY_COLOR_SPACE_CONVERSION) row(D3D11_VIDEO_PROCESSOR_BEHAVIOR_HINT_TRIPLE_BUFFER_OUTPUT) \
    row(D3D11_VIDEO_PROCESSOR_DEVICE_CAPS_LINEAR_SPACE) row(D3D11_VIDEO_PROCESSOR_DEVICE_CAPS_xvYCC) \
    row(D3D11_VIDEO_PROCESSOR_DEVICE_CAPS_RGB_RANGE_CONVERSION) row(D3D11_VIDEO_PROCESSOR_DEVICE_CAPS_YCbCr_MATRIX_CONVERSION) \
    row(D3D11_VIDEO_PROCESSOR_DEVICE_CAPS_NOMINAL_RANGE) row(D3D11_VIDEO_PROCESSOR_FEATURE_CAPS_ALPHA_FILL) \
    row(D3D11_VIDEO_PROCESSOR_FEATURE_CAPS_CONSTRICTION) row(D3D11_VIDEO_PROCESSOR_FEATURE_CAPS_LUMA_KEY) \
    row(D3D11_VIDEO_PROCESSOR_FEATURE_CAPS_ALPHA_PALETTE) row(D3D11_VIDEO_PROCESSOR_FEATURE_CAPS_LEGACY) \
    row(D3D11_VIDEO_PROCESSOR_FEATURE_CAPS_STEREO) row(D3D11_VIDEO_PROCESSOR_FEATURE_CAPS_ROTATION) \
    row(D3D11_VIDEO_PROCESSOR_FEATURE_CAPS_ALPHA_STREAM) row(D3D11_VIDEO_PROCESSOR_FEATURE_CAPS_PIXEL_ASPECT_RATIO) \
    row(D3D11_VIDEO_PROCESSOR_FEATURE_CAPS_MIRROR) row(D3D11_VIDEO_PROCESSOR_FEATURE_CAPS_SHADER_USAGE) \
    row(D3D11_VIDEO_PROCESSOR_FEATURE_CAPS_METADATA_HDR10) row(D3D11_VIDEO_PROCESSOR_FILTER_BRIGHTNESS) row(D3D11_VIDEO_PROCESSOR_FILTER_CONTRAST) \
    row(D3D11_VIDEO_PROCESSOR_FILTER_HUE) row(D3D11_VIDEO_PROCESSOR_FILTER_SATURATION) row(D3D11_VIDEO_PROCESSOR_FILTER_NOISE_REDUCTION) \
    row(D3D11_VIDEO_PROCESSOR_FILTER_EDGE_ENHANCEMENT) row(D3D11_VIDEO_PROCESSOR_FILTER_ANAMORPHIC_SCALING) \
    row(D3D11_VIDEO_PROCESSOR_FILTER_STEREO_ADJUSTMENT) row(D3D11_VIDEO_PROCESSOR_FILTER_CAPS_BRIGHTNESS) \
    row(D3D11_VIDEO_PROCESSOR_FILTER_CAPS_CONTRAST) row(D3D11_VIDEO_PROCESSOR_FILTER_CAPS_HUE) row(D3D11_VIDEO_PROCESSOR_FILTER_CAPS_SATURATION) \
    row(D3D11_VIDEO_PROCESSOR_FILTER_CAPS_NOISE_REDUCTION) row(D3D11_VIDEO_PROCESSOR_FILTER_CAPS_EDGE_ENHANCEMENT) \
    row(D3D11_VIDEO_PROCESSOR_FILTER_CAPS_ANAMORPHIC_SCALING) row(D3D11_VIDEO_PROCESSOR_FILTER_CAPS_STEREO_ADJUSTMENT) \
    row(D3D11_VIDEO_PROCESSOR_FORMAT_CAPS_RGB_INTERLACED) row(D3D11_VIDEO_PROCESSOR_FORMAT_CAPS_RGB_PROCAMP) \
    row(D3D11_VIDEO_PROCESSOR_FORMAT_CAPS_RGB_LUMA_KEY) row(D3D11_VIDEO_PROCESSOR_FORMAT_CAPS_PALETTE_INTERLACED) \
    row(D3D11_VIDEO_PROCESSOR_FORMAT_SUPPORT_INPUT) row(D3D11_VIDEO_PROCESSOR_FORMAT_SUPPORT_OUTPUT) row(D3D11_VIDEO_PROCESSOR_ITELECINE_CAPS_32) \
    row(D3D11_VIDEO_PROCESSOR_ITELECINE_CAPS_22) row(D3D11_VIDEO_PROCESSOR_ITELECINE_CAPS_2224) row(D3D11_VIDEO_PROCESSOR_ITELECINE_CAPS_2332) \
    row(D3D11_VIDEO_PROCESSOR_ITELECINE_CAPS_32322) row(D3D11_VIDEO_PROCESSOR_ITELECINE_CAPS_55) row(D3D11_VIDEO_PROCESSOR_ITELECINE_CAPS_64) \
    row(D3D11_VIDEO_PROCESSOR_ITELECINE_CAPS_87) row(D3D11_VIDEO_PROCESSOR_ITELECINE_CAPS_222222222223) \
    row(D3D11_VIDEO_PROCESSOR_ITELECINE_CAPS_OTHER) row(D3D11_VIDEO_PROCESSOR_NOMINAL_RANGE_UNDEFINED) row(D3D11_VIDEO_PROCESSOR_NOMINAL_RANGE_16_235) \
    row(D3D11_VIDEO_PROCESSOR_NOMINAL_RANGE_0_255) row(D3D11_VIDEO_PROCESSOR_OUTPUT_RATE_NORMAL) row(D3D11_VIDEO_PROCESSOR_OUTPUT_RATE_HALF) \
    row(D3D11_VIDEO_PROCESSOR_OUTPUT_RATE_CUSTOM) row(D3D11_VIDEO_PROCESSOR_PROCESSOR_CAPS_DEINTERLACE_BLEND) \
    row(D3D11_VIDEO_PROCESSOR_PROCESSOR_CAPS_DEINTERLACE_BOB) row(D3D11_VIDEO_PROCESSOR_PROCESSOR_CAPS_DEINTERLACE_ADAPTIVE) \
    row(D3D11_VIDEO_PROCESSOR_PROCESSOR_CAPS_DEINTERLACE_MOTION_COMPENSATION) row(D3D11_VIDEO_PROCESSOR_PROCESSOR_CAPS_INVERSE_TELECINE) \
    row(D3D11_VIDEO_PROCESSOR_PROCESSOR_CAPS_FRAME_RATE_CONVERSION) row(D3D11_VIDEO_PROCESSOR_ROTATION_IDENTITY) \
    row(D3D11_VIDEO_PROCESSOR_ROTATION_90) row(D3D11_VIDEO_PROCESSOR_ROTATION_180) row(D3D11_VIDEO_PROCESSOR_ROTATION_270) \
    row(D3D11_VIDEO_PROCESSOR_STEREO_CAPS_MONO_OFFSET) row(D3D11_VIDEO_PROCESSOR_STEREO_CAPS_ROW_INTERLEAVED) \
    row(D3D11_VIDEO_PROCESSOR_STEREO_CAPS_COLUMN_INTERLEAVED) row(D3D11_VIDEO_PROCESSOR_STEREO_CAPS_CHECKERBOARD) \
    row(D3D11_VIDEO_PROCESSOR_STEREO_CAPS_FLIP_MODE) row(D3D11_VIDEO_PROCESSOR_STEREO_FLIP_NONE) row(D3D11_VIDEO_PROCESSOR_STEREO_FLIP_FRAME0) \
    row(D3D11_VIDEO_PROCESSOR_STEREO_FLIP_FRAME1) row(D3D11_VIDEO_PROCESSOR_STEREO_FORMAT_MONO) row(D3D11_VIDEO_PROCESSOR_STEREO_FORMAT_HORIZONTAL) \
    row(D3D11_VIDEO_PROCESSOR_STEREO_FORMAT_VERTICAL) row(D3D11_VIDEO_PROCESSOR_STEREO_FORMAT_SEPARATE) \
    row(D3D11_VIDEO_PROCESSOR_STEREO_FORMAT_MONO_OFFSET) row(D3D11_VIDEO_PROCESSOR_STEREO_FORMAT_ROW_INTERLEAVED) \
    row(D3D11_VIDEO_PROCESSOR_STEREO_FORMAT_COLUMN_INTERLEAVED) row(D3D11_VIDEO_PROCESSOR_STEREO_FORMAT_CHECKERBOARD) \
    row(D3D11_VIDEO_USAGE_PLAYBACK_NORMAL) row(D3D11_VIDEO_USAGE_OPTIMAL_SPEED) row(D3D11_VIDEO_USAGE_OPTIMAL_QUALITY) \
    row(D3D11_VPIV_DIMENSION_UNKNOWN) row(D3D11_VPIV_DIMENSION_TEXTURE2D) row(D3D11_VPOV_DIMENSION_UNKNOWN) row(D3D11_VPOV_DIMENSION_TEXTURE2D) \
    row(D3D11_VPOV_DIMENSION_TEXTURE2DARRAY) row(D3D11_16BIT_INDEX_STRIP_CUT_VALUE) row(D3D11_1_UAV_SLOT_COUNT) \
    row(D3D11_2_TILED_RESOURCE_TILE_SIZE_IN_BYTES) row(D3D11_32BIT_INDEX_STRIP_CUT_VALUE) row(D3D11_4_VIDEO_DECODER_HISTOGRAM_OFFSET_ALIGNMENT) \
    row(D3D11_4_VIDEO_DECODER_MAX_HISTOGRAM_COMPONENTS) row(D3D11_8BIT_INDEX_STRIP_CUT_VALUE) row(D3D11_ANISOTROPIC_FILTERING_BIT) \
    row(D3D11_APPEND_ALIGNED_ELEMENT) row(D3D11_APPNAME_STRING) row(D3D11_APPSIZE_STRING) row(D3D11_ARRAY_AXIS_ADDRESS_RANGE_BIT_COUNT) \
    row(D3D11_BREAKON_CATEGORY) row(D3D11_BREAKON_ID_DECIMAL) row(D3D11_BREAKON_ID_STRING) row(D3D11_BREAKON_SEVERITY) \
    row(D3D11_CLIP_OR_CULL_DISTANCE_COUNT) row(D3D11_CLIP_OR_CULL_DISTANCE_ELEMENT_COUNT) row(D3D11_COMMONSHADER_CONSTANT_BUFFER_API_SLOT_COUNT) \
    row(D3D11_COMMONSHADER_CONSTANT_BUFFER_COMPONENTS) row(D3D11_COMMONSHADER_CONSTANT_BUFFER_COMPONENT_BIT_COUNT) \
    row(D3D11_COMMONSHADER_CONSTANT_BUFFER_HW_SLOT_COUNT) row(D3D11_COMMONSHADER_CONSTANT_BUFFER_PARTIAL_UPDATE_EXTENTS_BYTE_ALIGNMENT) \
    row(D3D11_COMMONSHADER_CONSTANT_BUFFER_REGISTER_COMPONENTS) row(D3D11_COMMONSHADER_CONSTANT_BUFFER_REGISTER_COUNT) \
    row(D3D11_COMMONSHADER_CONSTANT_BUFFER_REGISTER_READS_PER_INST) row(D3D11_COMMONSHADER_CONSTANT_BUFFER_REGISTER_READ_PORTS) \
    row(D3D11_COMMONSHADER_FLOWCONTROL_NESTING_LIMIT) row(D3D11_COMMONSHADER_IMMEDIATE_CONSTANT_BUFFER_REGISTER_COMPONENTS) \
    row(D3D11_COMMONSHADER_IMMEDIATE_CONSTANT_BUFFER_REGISTER_COUNT) row(D3D11_COMMONSHADER_IMMEDIATE_CONSTANT_BUFFER_REGISTER_READS_PER_INST) \
    row(D3D11_COMMONSHADER_IMMEDIATE_CONSTANT_BUFFER_REGISTER_READ_PORTS) row(D3D11_COMMONSHADER_IMMEDIATE_VALUE_COMPONENT_BIT_COUNT) \
    row(D3D11_COMMONSHADER_INPUT_RESOURCE_REGISTER_COMPONENTS) row(D3D11_COMMONSHADER_INPUT_RESOURCE_REGISTER_COUNT) \
    row(D3D11_COMMONSHADER_INPUT_RESOURCE_REGISTER_READS_PER_INST) row(D3D11_COMMONSHADER_INPUT_RESOURCE_REGISTER_READ_PORTS) \
    row(D3D11_COMMONSHADER_INPUT_RESOURCE_SLOT_COUNT) row(D3D11_COMMONSHADER_SAMPLER_REGISTER_COMPONENTS) \
    row(D3D11_COMMONSHADER_SAMPLER_REGISTER_COUNT) row(D3D11_COMMONSHADER_SAMPLER_REGISTER_READS_PER_INST) \
    row(D3D11_COMMONSHADER_SAMPLER_REGISTER_READ_PORTS) row(D3D11_COMMONSHADER_SAMPLER_SLOT_COUNT) row(D3D11_COMMONSHADER_SUBROUTINE_NESTING_LIMIT) \
    row(D3D11_COMMONSHADER_TEMP_REGISTER_COMPONENTS) row(D3D11_COMMONSHADER_TEMP_REGISTER_COMPONENT_BIT_COUNT) \
    row(D3D11_COMMONSHADER_TEMP_REGISTER_COUNT) row(D3D11_COMMONSHADER_TEMP_REGISTER_READS_PER_INST) row(D3D11_COMMONSHADER_TEMP_REGISTER_READ_PORTS) \
    row(D3D11_COMMONSHADER_TEXCOORD_RANGE_REDUCTION_MAX) row(D3D11_COMMONSHADER_TEXCOORD_RANGE_REDUCTION_MIN) \
    row(D3D11_COMMONSHADER_TEXEL_OFFSET_MAX_NEGATIVE) row(D3D11_COMMONSHADER_TEXEL_OFFSET_MAX_POSITIVE) row(D3D11_COMPARISON_FILTERING_BIT) \
    row(D3D11_CS_4_X_BUCKET00_MAX_BYTES_TGSM_WRITABLE_PER_THREAD) row(D3D11_CS_4_X_BUCKET00_MAX_NUM_THREADS_PER_GROUP) \
    row(D3D11_CS_4_X_BUCKET01_MAX_BYTES_TGSM_WRITABLE_PER_THREAD) row(D3D11_CS_4_X_BUCKET01_MAX_NUM_THREADS_PER_GROUP) \
    row(D3D11_CS_4_X_BUCKET02_MAX_BYTES_TGSM_WRITABLE_PER_THREAD) row(D3D11_CS_4_X_BUCKET02_MAX_NUM_THREADS_PER_GROUP) \
    row(D3D11_CS_4_X_BUCKET03_MAX_BYTES_TGSM_WRITABLE_PER_THREAD) row(D3D11_CS_4_X_BUCKET03_MAX_NUM_THREADS_PER_GROUP) \
    row(D3D11_CS_4_X_BUCKET04_MAX_BYTES_TGSM_WRITABLE_PER_THREAD) row(D3D11_CS_4_X_BUCKET04_MAX_NUM_THREADS_PER_GROUP) \
    row(D3D11_CS_4_X_BUCKET05_MAX_BYTES_TGSM_WRITABLE_PER_THREAD) row(D3D11_CS_4_X_BUCKET05_MAX_NUM_THREADS_PER_GROUP) \
    row(D3D11_CS_4_X_BUCKET06_MAX_BYTES_TGSM_WRITABLE_PER_THREAD) row(D3D11_CS_4_X_BUCKET06_MAX_NUM_THREADS_PER_GROUP) \
    row(D3D11_CS_4_X_BUCKET07_MAX_BYTES_TGSM_WRITABLE_PER_THREAD) row(D3D11_CS_4_X_BUCKET07_MAX_NUM_THREADS_PER_GROUP) \
    row(D3D11_CS_4_X_BUCKET08_MAX_BYTES_TGSM_WRITABLE_PER_THREAD) row(D3D11_CS_4_X_BUCKET08_MAX_NUM_THREADS_PER_GROUP) \
    row(D3D11_CS_4_X_BUCKET09_MAX_BYTES_TGSM_WRITABLE_PER_THREAD) row(D3D11_CS_4_X_BUCKET09_MAX_NUM_THREADS_PER_GROUP) \
    row(D3D11_CS_4_X_BUCKET10_MAX_BYTES_TGSM_WRITABLE_PER_THREAD) row(D3D11_CS_4_X_BUCKET10_MAX_NUM_THREADS_PER_GROUP) \
    row(D3D11_CS_4_X_BUCKET11_MAX_BYTES_TGSM_WRITABLE_PER_THREAD) row(D3D11_CS_4_X_BUCKET11_MAX_NUM_THREADS_PER_GROUP) \
    row(D3D11_CS_4_X_BUCKET12_MAX_BYTES_TGSM_WRITABLE_PER_THREAD) row(D3D11_CS_4_X_BUCKET12_MAX_NUM_THREADS_PER_GROUP) \
    row(D3D11_CS_4_X_BUCKET13_MAX_BYTES_TGSM_WRITABLE_PER_THREAD) row(D3D11_CS_4_X_BUCKET13_MAX_NUM_THREADS_PER_GROUP) \
    row(D3D11_CS_4_X_BUCKET14_MAX_BYTES_TGSM_WRITABLE_PER_THREAD) row(D3D11_CS_4_X_BUCKET14_MAX_NUM_THREADS_PER_GROUP) \
    row(D3D11_CS_4_X_BUCKET15_MAX_BYTES_TGSM_WRITABLE_PER_THREAD) row(D3D11_CS_4_X_BUCKET15_MAX_NUM_THREADS_PER_GROUP) \
    row(D3D11_CS_4_X_DISPATCH_MAX_THREAD_GROUPS_IN_Z_DIMENSION) row(D3D11_CS_4_X_RAW_UAV_BYTE_ALIGNMENT) \
    row(D3D11_CS_4_X_THREAD_GROUP_MAX_THREADS_PER_GROUP) row(D3D11_CS_4_X_THREAD_GROUP_MAX_X) row(D3D11_CS_4_X_THREAD_GROUP_MAX_Y) \
    row(D3D11_CS_4_X_UAV_REGISTER_COUNT) row(D3D11_CS_DISPATCH_MAX_THREAD_GROUPS_PER_DIMENSION) row(D3D11_CS_TGSM_REGISTER_COUNT) \
    row(D3D11_CS_TGSM_REGISTER_READS_PER_INST) row(D3D11_CS_TGSM_RESOURCE_REGISTER_COMPONENTS) row(D3D11_CS_TGSM_RESOURCE_REGISTER_READ_PORTS) \
    row(D3D11_CS_THREADGROUPID_REGISTER_COMPONENTS) row(D3D11_CS_THREADGROUPID_REGISTER_COUNT) \
    row(D3D11_CS_THREADIDINGROUPFLATTENED_REGISTER_COMPONENTS) row(D3D11_CS_THREADIDINGROUPFLATTENED_REGISTER_COUNT) \
    row(D3D11_CS_THREADIDINGROUP_REGISTER_COMPONENTS) row(D3D11_CS_THREADIDINGROUP_REGISTER_COUNT) row(D3D11_CS_THREADID_REGISTER_COMPONENTS) \
    row(D3D11_CS_THREADID_REGISTER_COUNT) row(D3D11_CS_THREAD_GROUP_MAX_THREADS_PER_GROUP) row(D3D11_CS_THREAD_GROUP_MAX_X) \
    row(D3D11_CS_THREAD_GROUP_MAX_Y) row(D3D11_CS_THREAD_GROUP_MAX_Z) row(D3D11_CS_THREAD_GROUP_MIN_X) row(D3D11_CS_THREAD_GROUP_MIN_Y) \
    row(D3D11_CS_THREAD_GROUP_MIN_Z) row(D3D11_CS_THREAD_LOCAL_TEMP_REGISTER_POOL) row(D3D11_DEBUG_FEATURE_ALWAYS_DISCARD_OFFERED_RESOURCE) \
    row(D3D11_DEBUG_FEATURE_AVOID_BEHAVIOR_CHANGING_DEBUG_AIDS) row(D3D11_DEBUG_FEATURE_DISABLE_TILED_RESOURCE_MAPPING_TRACKING_AND_VALIDATION) \
    row(D3D11_DEBUG_FEATURE_FINISH_PER_RENDER_OP) row(D3D11_DEBUG_FEATURE_FLUSH_PER_RENDER_OP) row(D3D11_DEBUG_FEATURE_NEVER_DISCARD_OFFERED_RESOURCE) \
    row(D3D11_DEBUG_FEATURE_PRESENT_PER_RENDER_OP) row(D3D11_DEFAULT_BLEND_FACTOR_ALPHA) row(D3D11_DEFAULT_BLEND_FACTOR_BLUE) \
    row(D3D11_DEFAULT_BLEND_FACTOR_GREEN) row(D3D11_DEFAULT_BLEND_FACTOR_RED) row(D3D11_DEFAULT_BORDER_COLOR_COMPONENT) row(D3D11_DEFAULT_DEPTH_BIAS) \
    row(D3D11_DEFAULT_DEPTH_BIAS_CLAMP) row(D3D11_DEFAULT_MAX_ANISOTROPY) row(D3D11_DEFAULT_MIP_LOD_BIAS) row(D3D11_DEFAULT_RENDER_TARGET_ARRAY_INDEX) \
    row(D3D11_DEFAULT_SAMPLE_MASK) row(D3D11_DEFAULT_SCISSOR_ENDX) row(D3D11_DEFAULT_SCISSOR_ENDY) row(D3D11_DEFAULT_SCISSOR_STARTX) \
    row(D3D11_DEFAULT_SCISSOR_STARTY) row(D3D11_DEFAULT_SLOPE_SCALED_DEPTH_BIAS) row(D3D11_DEFAULT_STENCIL_READ_MASK) \
    row(D3D11_DEFAULT_STENCIL_REFERENCE) row(D3D11_DEFAULT_STENCIL_WRITE_MASK) row(D3D11_DEFAULT_VIEWPORT_AND_SCISSORRECT_INDEX) \
    row(D3D11_DEFAULT_VIEWPORT_HEIGHT) row(D3D11_DEFAULT_VIEWPORT_MAX_DEPTH) row(D3D11_DEFAULT_VIEWPORT_MIN_DEPTH) \
    row(D3D11_DEFAULT_VIEWPORT_TOPLEFTX) row(D3D11_DEFAULT_VIEWPORT_TOPLEFTY) row(D3D11_DEFAULT_VIEWPORT_WIDTH) \
    row(D3D11_DS_INPUT_CONTROL_POINTS_MAX_TOTAL_SCALARS) row(D3D11_DS_INPUT_CONTROL_POINT_REGISTER_COMPONENTS) \
    row(D3D11_DS_INPUT_CONTROL_POINT_REGISTER_COMPONENT_BIT_COUNT) row(D3D11_DS_INPUT_CONTROL_POINT_REGISTER_COUNT) \
    row(D3D11_DS_INPUT_CONTROL_POINT_REGISTER_READS_PER_INST) row(D3D11_DS_INPUT_CONTROL_POINT_REGISTER_READ_PORTS) \
    row(D3D11_DS_INPUT_DOMAIN_POINT_REGISTER_COMPONENTS) row(D3D11_DS_INPUT_DOMAIN_POINT_REGISTER_COMPONENT_BIT_COUNT) \
    row(D3D11_DS_INPUT_DOMAIN_POINT_REGISTER_COUNT) row(D3D11_DS_INPUT_DOMAIN_POINT_REGISTER_READS_PER_INST) \
    row(D3D11_DS_INPUT_DOMAIN_POINT_REGISTER_READ_PORTS) row(D3D11_DS_INPUT_PATCH_CONSTANT_REGISTER_COMPONENTS) \
    row(D3D11_DS_INPUT_PATCH_CONSTANT_REGISTER_COMPONENT_BIT_COUNT) row(D3D11_DS_INPUT_PATCH_CONSTANT_REGISTER_COUNT) \
    row(D3D11_DS_INPUT_PATCH_CONSTANT_REGISTER_READS_PER_INST) row(D3D11_DS_INPUT_PATCH_CONSTANT_REGISTER_READ_PORTS) \
    row(D3D11_DS_INPUT_PRIMITIVE_ID_REGISTER_COMPONENTS) row(D3D11_DS_INPUT_PRIMITIVE_ID_REGISTER_COMPONENT_BIT_COUNT) \
    row(D3D11_DS_INPUT_PRIMITIVE_ID_REGISTER_COUNT) row(D3D11_DS_INPUT_PRIMITIVE_ID_REGISTER_READS_PER_INST) \
    row(D3D11_DS_INPUT_PRIMITIVE_ID_REGISTER_READ_PORTS) row(D3D11_DS_OUTPUT_REGISTER_COMPONENTS) row(D3D11_DS_OUTPUT_REGISTER_COMPONENT_BIT_COUNT) \
    row(D3D11_DS_OUTPUT_REGISTER_COUNT) row(D3D11_ENABLE_BREAK_ON_MESSAGE) row(D3D11_FILTER_REDUCTION_TYPE_MASK) \
    row(D3D11_FILTER_REDUCTION_TYPE_SHIFT) row(D3D11_FILTER_TYPE_MASK) row(D3D11_FLOAT16_FUSED_TOLERANCE_IN_ULP) row(D3D11_FLOAT32_MAX) \
    row(D3D11_FLOAT32_TO_INTEGER_TOLERANCE_IN_ULP) row(D3D11_FLOAT_TO_SRGB_EXPONENT_DENOMINATOR) row(D3D11_FLOAT_TO_SRGB_EXPONENT_NUMERATOR) \
    row(D3D11_FLOAT_TO_SRGB_OFFSET) row(D3D11_FLOAT_TO_SRGB_SCALE_1) row(D3D11_FLOAT_TO_SRGB_SCALE_2) row(D3D11_FLOAT_TO_SRGB_THRESHOLD) \
    row(D3D11_FORCE_DEBUGGABLE) row(D3D11_FORCE_SHADER_SKIP_OPTIMIZATION) row(D3D11_FTOI_INSTRUCTION_MAX_INPUT) row(D3D11_FTOI_INSTRUCTION_MIN_INPUT) \
    row(D3D11_FTOU_INSTRUCTION_MAX_INPUT) row(D3D11_FTOU_INSTRUCTION_MIN_INPUT) row(D3D11_GS_INPUT_INSTANCE_ID_READS_PER_INST) \
    row(D3D11_GS_INPUT_INSTANCE_ID_READ_PORTS) row(D3D11_GS_INPUT_INSTANCE_ID_REGISTER_COMPONENTS) \
    row(D3D11_GS_INPUT_INSTANCE_ID_REGISTER_COMPONENT_BIT_COUNT) row(D3D11_GS_INPUT_INSTANCE_ID_REGISTER_COUNT) \
    row(D3D11_GS_INPUT_PRIM_CONST_REGISTER_COMPONENTS) row(D3D11_GS_INPUT_PRIM_CONST_REGISTER_COMPONENT_BIT_COUNT) \
    row(D3D11_GS_INPUT_PRIM_CONST_REGISTER_COUNT) row(D3D11_GS_INPUT_PRIM_CONST_REGISTER_READS_PER_INST) \
    row(D3D11_GS_INPUT_PRIM_CONST_REGISTER_READ_PORTS) row(D3D11_GS_INPUT_REGISTER_COMPONENTS) row(D3D11_GS_INPUT_REGISTER_COMPONENT_BIT_COUNT) \
    row(D3D11_GS_INPUT_REGISTER_COUNT) row(D3D11_GS_INPUT_REGISTER_READS_PER_INST) row(D3D11_GS_INPUT_REGISTER_READ_PORTS) \
    row(D3D11_GS_INPUT_REGISTER_VERTICES) row(D3D11_GS_MAX_INSTANCE_COUNT) row(D3D11_GS_MAX_OUTPUT_VERTEX_COUNT_ACROSS_INSTANCES) \
    row(D3D11_GS_OUTPUT_ELEMENTS) row(D3D11_GS_OUTPUT_REGISTER_COMPONENTS) row(D3D11_GS_OUTPUT_REGISTER_COMPONENT_BIT_COUNT) \
    row(D3D11_GS_OUTPUT_REGISTER_COUNT) row(D3D11_HS_CONTROL_POINT_PHASE_INPUT_REGISTER_COUNT) row(D3D11_HS_CONTROL_POINT_PHASE_OUTPUT_REGISTER_COUNT) \
    row(D3D11_HS_CONTROL_POINT_REGISTER_COMPONENTS) row(D3D11_HS_CONTROL_POINT_REGISTER_COMPONENT_BIT_COUNT) \
    row(D3D11_HS_CONTROL_POINT_REGISTER_READS_PER_INST) row(D3D11_HS_CONTROL_POINT_REGISTER_READ_PORTS) \
    row(D3D11_HS_FORK_PHASE_INSTANCE_COUNT_UPPER_BOUND) row(D3D11_HS_INPUT_FORK_INSTANCE_ID_REGISTER_COMPONENTS) \
    row(D3D11_HS_INPUT_FORK_INSTANCE_ID_REGISTER_COMPONENT_BIT_COUNT) row(D3D11_HS_INPUT_FORK_INSTANCE_ID_REGISTER_COUNT) \
    row(D3D11_HS_INPUT_FORK_INSTANCE_ID_REGISTER_READS_PER_INST) row(D3D11_HS_INPUT_FORK_INSTANCE_ID_REGISTER_READ_PORTS) \
    row(D3D11_HS_INPUT_JOIN_INSTANCE_ID_REGISTER_COMPONENTS) row(D3D11_HS_INPUT_JOIN_INSTANCE_ID_REGISTER_COMPONENT_BIT_COUNT) \
    row(D3D11_HS_INPUT_JOIN_INSTANCE_ID_REGISTER_COUNT) row(D3D11_HS_INPUT_JOIN_INSTANCE_ID_REGISTER_READS_PER_INST) \
    row(D3D11_HS_INPUT_JOIN_INSTANCE_ID_REGISTER_READ_PORTS) row(D3D11_HS_INPUT_PRIMITIVE_ID_REGISTER_COMPONENTS) \
    row(D3D11_HS_INPUT_PRIMITIVE_ID_REGISTER_COMPONENT_BIT_COUNT) row(D3D11_HS_INPUT_PRIMITIVE_ID_REGISTER_COUNT) \
    row(D3D11_HS_INPUT_PRIMITIVE_ID_REGISTER_READS_PER_INST) row(D3D11_HS_INPUT_PRIMITIVE_ID_REGISTER_READ_PORTS) \
    row(D3D11_HS_JOIN_PHASE_INSTANCE_COUNT_UPPER_BOUND) row(D3D11_HS_MAXTESSFACTOR_LOWER_BOUND) row(D3D11_HS_MAXTESSFACTOR_UPPER_BOUND) \
    row(D3D11_HS_OUTPUT_CONTROL_POINTS_MAX_TOTAL_SCALARS) row(D3D11_HS_OUTPUT_CONTROL_POINT_ID_REGISTER_COMPONENTS) \
    row(D3D11_HS_OUTPUT_CONTROL_POINT_ID_REGISTER_COMPONENT_BIT_COUNT) row(D3D11_HS_OUTPUT_CONTROL_POINT_ID_REGISTER_COUNT) \
    row(D3D11_HS_OUTPUT_CONTROL_POINT_ID_REGISTER_READS_PER_INST) row(D3D11_HS_OUTPUT_CONTROL_POINT_ID_REGISTER_READ_PORTS) \
    row(D3D11_HS_OUTPUT_PATCH_CONSTANT_REGISTER_COMPONENTS) row(D3D11_HS_OUTPUT_PATCH_CONSTANT_REGISTER_COMPONENT_BIT_COUNT) \
    row(D3D11_HS_OUTPUT_PATCH_CONSTANT_REGISTER_COUNT) row(D3D11_HS_OUTPUT_PATCH_CONSTANT_REGISTER_READS_PER_INST) \
    row(D3D11_HS_OUTPUT_PATCH_CONSTANT_REGISTER_READ_PORTS) row(D3D11_HS_OUTPUT_PATCH_CONSTANT_REGISTER_SCALAR_COMPONENTS) \
    row(D3D11_IA_DEFAULT_INDEX_BUFFER_OFFSET_IN_BYTES) row(D3D11_IA_DEFAULT_PRIMITIVE_TOPOLOGY) row(D3D11_IA_DEFAULT_VERTEX_BUFFER_OFFSET_IN_BYTES) \
    row(D3D11_IA_INDEX_INPUT_RESOURCE_SLOT_COUNT) row(D3D11_IA_INSTANCE_ID_BIT_COUNT) row(D3D11_IA_INTEGER_ARITHMETIC_BIT_COUNT) \
    row(D3D11_IA_PATCH_MAX_CONTROL_POINT_COUNT) row(D3D11_IA_PRIMITIVE_ID_BIT_COUNT) row(D3D11_IA_VERTEX_ID_BIT_COUNT) \
    row(D3D11_IA_VERTEX_INPUT_RESOURCE_SLOT_COUNT) row(D3D11_IA_VERTEX_INPUT_STRUCTURE_ELEMENTS_COMPONENTS) \
    row(D3D11_IA_VERTEX_INPUT_STRUCTURE_ELEMENT_COUNT) row(D3D11_INFOQUEUE_STORAGE_FILTER_OVERRIDE) row(D3D11_INFO_QUEUE_DEFAULT_MESSAGE_COUNT_LIMIT) \
    row(D3D11_INTEGER_DIVIDE_BY_ZERO_QUOTIENT) row(D3D11_INTEGER_DIVIDE_BY_ZERO_REMAINDER) row(D3D11_KEEP_RENDER_TARGETS_AND_DEPTH_STENCIL) \
    row(D3D11_KEEP_UNORDERED_ACCESS_VIEWS) row(D3D11_LINEAR_GAMMA) row(D3D11_MAG_FILTER_SHIFT) row(D3D11_MAJOR_VERSION) \
    row(D3D11_MAX_BORDER_COLOR_COMPONENT) row(D3D11_MAX_DEPTH) row(D3D11_MAX_MAXANISOTROPY) row(D3D11_MAX_MULTISAMPLE_SAMPLE_COUNT) \
    row(D3D11_MAX_POSITION_VALUE) row(D3D11_MAX_TEXTURE_DIMENSION_2_TO_EXP) row(D3D11_MINOR_VERSION) row(D3D11_MIN_BORDER_COLOR_COMPONENT) \
    row(D3D11_MIN_DEPTH) row(D3D11_MIN_FILTER_SHIFT) row(D3D11_MIN_MAXANISOTROPY) row(D3D11_MIP_FILTER_SHIFT) row(D3D11_MIP_LOD_BIAS_MAX) \
    row(D3D11_MIP_LOD_BIAS_MIN) row(D3D11_MIP_LOD_FRACTIONAL_BIT_COUNT) row(D3D11_MIP_LOD_RANGE_BIT_COUNT) row(D3D11_MULTISAMPLE_ANTIALIAS_LINE_WIDTH) \
    row(D3D11_MUTE_CATEGORY) row(D3D11_MUTE_DEBUG_OUTPUT) row(D3D11_MUTE_ID_DECIMAL) row(D3D11_MUTE_ID_STRING) row(D3D11_MUTE_SEVERITY) \
    row(D3D11_NONSAMPLE_FETCH_OUT_OF_RANGE_ACCESS_RESULT) row(D3D11_PACKED_TILE) row(D3D11_PIXEL_ADDRESS_RANGE_BIT_COUNT) \
    row(D3D11_PRE_SCISSOR_PIXEL_ADDRESS_RANGE_BIT_COUNT) row(D3D11_PS_CS_UAV_REGISTER_COMPONENTS) row(D3D11_PS_CS_UAV_REGISTER_COUNT) \
    row(D3D11_PS_CS_UAV_REGISTER_READS_PER_INST) row(D3D11_PS_CS_UAV_REGISTER_READ_PORTS) row(D3D11_PS_FRONTFACING_DEFAULT_VALUE) \
    row(D3D11_PS_FRONTFACING_FALSE_VALUE) row(D3D11_PS_FRONTFACING_TRUE_VALUE) row(D3D11_PS_INPUT_REGISTER_COMPONENTS) \
    row(D3D11_PS_INPUT_REGISTER_COMPONENT_BIT_COUNT) row(D3D11_PS_INPUT_REGISTER_COUNT) row(D3D11_PS_INPUT_REGISTER_READS_PER_INST) \
    row(D3D11_PS_INPUT_REGISTER_READ_PORTS) row(D3D11_PS_LEGACY_PIXEL_CENTER_FRACTIONAL_COMPONENT) row(D3D11_PS_OUTPUT_DEPTH_REGISTER_COMPONENTS) \
    row(D3D11_PS_OUTPUT_DEPTH_REGISTER_COMPONENT_BIT_COUNT) row(D3D11_PS_OUTPUT_DEPTH_REGISTER_COUNT) row(D3D11_PS_OUTPUT_MASK_REGISTER_COMPONENTS) \
    row(D3D11_PS_OUTPUT_MASK_REGISTER_COMPONENT_BIT_COUNT) row(D3D11_PS_OUTPUT_MASK_REGISTER_COUNT) row(D3D11_PS_OUTPUT_REGISTER_COMPONENTS) \
    row(D3D11_PS_OUTPUT_REGISTER_COMPONENT_BIT_COUNT) row(D3D11_PS_OUTPUT_REGISTER_COUNT) row(D3D11_PS_PIXEL_CENTER_FRACTIONAL_COMPONENT) \
    row(D3D11_RAW_UAV_SRV_BYTE_ALIGNMENT) row(D3D11_REGKEY_PATH) row(D3D11_REQ_BLEND_OBJECT_COUNT_PER_DEVICE) \
    row(D3D11_REQ_BUFFER_RESOURCE_TEXEL_COUNT_2_TO_EXP) row(D3D11_REQ_CONSTANT_BUFFER_ELEMENT_COUNT) \
    row(D3D11_REQ_DEPTH_STENCIL_OBJECT_COUNT_PER_DEVICE) row(D3D11_REQ_DRAWINDEXED_INDEX_COUNT_2_TO_EXP) row(D3D11_REQ_DRAW_VERTEX_COUNT_2_TO_EXP) \
    row(D3D11_REQ_FILTERING_HW_ADDRESSABLE_RESOURCE_DIMENSION) row(D3D11_REQ_GS_INVOCATION_32BIT_OUTPUT_COMPONENT_LIMIT) \
    row(D3D11_REQ_IMMEDIATE_CONSTANT_BUFFER_ELEMENT_COUNT) row(D3D11_REQ_MAXANISOTROPY) row(D3D11_REQ_MIP_LEVELS) \
    row(D3D11_REQ_MULTI_ELEMENT_STRUCTURE_SIZE_IN_BYTES) row(D3D11_REQ_RASTERIZER_OBJECT_COUNT_PER_DEVICE) \
    row(D3D11_REQ_RENDER_TO_BUFFER_WINDOW_WIDTH) row(D3D11_REQ_RESOURCE_SIZE_IN_MEGABYTES_EXPRESSION_A_TERM) \
    row(D3D11_REQ_RESOURCE_SIZE_IN_MEGABYTES_EXPRESSION_B_TERM) row(D3D11_REQ_RESOURCE_SIZE_IN_MEGABYTES_EXPRESSION_C_TERM) \
    row(D3D11_REQ_RESOURCE_VIEW_COUNT_PER_DEVICE_2_TO_EXP) row(D3D11_REQ_SAMPLER_OBJECT_COUNT_PER_DEVICE) \
    row(D3D11_REQ_TEXTURE1D_ARRAY_AXIS_DIMENSION) row(D3D11_REQ_TEXTURE1D_U_DIMENSION) row(D3D11_REQ_TEXTURE2D_ARRAY_AXIS_DIMENSION) \
    row(D3D11_REQ_TEXTURE2D_U_OR_V_DIMENSION) row(D3D11_REQ_TEXTURE3D_U_V_OR_W_DIMENSION) row(D3D11_REQ_TEXTURECUBE_DIMENSION) \
    row(D3D11_RESINFO_INSTRUCTION_MISSING_COMPONENT_RETVAL) row(D3D11_SDK_LAYERS_VERSION) row(D3D11_SDK_VERSION) row(D3D11_SHADER_MAJOR_VERSION) \
    row(D3D11_SHADER_MAX_INSTANCES) row(D3D11_SHADER_MAX_INTERFACES) row(D3D11_SHADER_MAX_INTERFACE_CALL_SITES) row(D3D11_SHADER_MAX_TYPES) \
    row(D3D11_SHADER_MINOR_VERSION) row(D3D11_SHADER_TRACE_FLAG_RECORD_REGISTER_READS) row(D3D11_SHADER_TRACE_FLAG_RECORD_REGISTER_WRITES) \
    row(D3D11_SHIFT_INSTRUCTION_PAD_VALUE) row(D3D11_SHIFT_INSTRUCTION_SHIFT_VALUE_BIT_COUNT) row(D3D11_SIMULTANEOUS_RENDER_TARGET_COUNT) \
    row(D3D11_SO_BUFFER_MAX_STRIDE_IN_BYTES) row(D3D11_SO_BUFFER_MAX_WRITE_WINDOW_IN_BYTES) row(D3D11_SO_BUFFER_SLOT_COUNT) \
    row(D3D11_SO_DDI_REGISTER_INDEX_DENOTING_GAP) row(D3D11_SO_NO_RASTERIZED_STREAM) row(D3D11_SO_OUTPUT_COMPONENT_COUNT) row(D3D11_SO_STREAM_COUNT) \
    row(D3D11_SPEC_DATE_DAY) row(D3D11_SPEC_DATE_MONTH) row(D3D11_SPEC_DATE_YEAR) row(D3D11_SPEC_VERSION) row(D3D11_SRGB_GAMMA) \
    row(D3D11_SRGB_TO_FLOAT_DENOMINATOR_1) row(D3D11_SRGB_TO_FLOAT_DENOMINATOR_2) row(D3D11_SRGB_TO_FLOAT_EXPONENT) row(D3D11_SRGB_TO_FLOAT_OFFSET) \
    row(D3D11_SRGB_TO_FLOAT_THRESHOLD) row(D3D11_SRGB_TO_FLOAT_TOLERANCE_IN_ULP) row(D3D11_STANDARD_COMPONENT_BIT_COUNT) \
    row(D3D11_STANDARD_COMPONENT_BIT_COUNT_DOUBLED) row(D3D11_STANDARD_MAXIMUM_ELEMENT_ALIGNMENT_BYTE_MULTIPLE) \
    row(D3D11_STANDARD_PIXEL_COMPONENT_COUNT) row(D3D11_STANDARD_PIXEL_ELEMENT_COUNT) row(D3D11_STANDARD_VECTOR_SIZE) \
    row(D3D11_STANDARD_VERTEX_ELEMENT_COUNT) row(D3D11_STANDARD_VERTEX_TOTAL_COMPONENT_COUNT) row(D3D11_SUBPIXEL_FRACTIONAL_BIT_COUNT) \
    row(D3D11_SUBTEXEL_FRACTIONAL_BIT_COUNT) row(D3D11_TESSELLATOR_MAX_EVEN_TESSELLATION_FACTOR) \
    row(D3D11_TESSELLATOR_MAX_ISOLINE_DENSITY_TESSELLATION_FACTOR) row(D3D11_TESSELLATOR_MAX_ODD_TESSELLATION_FACTOR) \
    row(D3D11_TESSELLATOR_MAX_TESSELLATION_FACTOR) row(D3D11_TESSELLATOR_MIN_EVEN_TESSELLATION_FACTOR) \
    row(D3D11_TESSELLATOR_MIN_ISOLINE_DENSITY_TESSELLATION_FACTOR) row(D3D11_TESSELLATOR_MIN_ODD_TESSELLATION_FACTOR) \
    row(D3D11_TEXEL_ADDRESS_RANGE_BIT_COUNT) row(D3D11_TRACE_COMPONENT_W) row(D3D11_TRACE_COMPONENT_X) row(D3D11_TRACE_COMPONENT_Y) \
    row(D3D11_TRACE_COMPONENT_Z) row(D3D11_TRACE_MISC_GS_CUT) row(D3D11_TRACE_MISC_GS_CUT_STREAM) row(D3D11_TRACE_MISC_GS_EMIT) \
    row(D3D11_TRACE_MISC_GS_EMIT_STREAM) row(D3D11_TRACE_MISC_HALT) row(D3D11_TRACE_MISC_MESSAGE) row(D3D11_TRACE_MISC_PS_DISCARD) \
    row(D3D11_TRACE_REGISTER_FLAGS_RELATIVE_INDEXING) row(D3D11_UNBOUND_MEMORY_ACCESS_RESULT) row(D3D11_UNMUTE_SEVERITY_INFO) \
    row(D3D11_VIEWPORT_AND_SCISSORRECT_MAX_INDEX) row(D3D11_VIEWPORT_AND_SCISSORRECT_OBJECT_COUNT_PER_PIPELINE) row(D3D11_VIEWPORT_BOUNDS_MAX) \
    row(D3D11_VIEWPORT_BOUNDS_MIN) row(D3D11_VS_INPUT_REGISTER_COMPONENTS) row(D3D11_VS_INPUT_REGISTER_COMPONENT_BIT_COUNT) \
    row(D3D11_VS_INPUT_REGISTER_COUNT) row(D3D11_VS_INPUT_REGISTER_READS_PER_INST) row(D3D11_VS_INPUT_REGISTER_READ_PORTS) \
    row(D3D11_VS_OUTPUT_REGISTER_COMPONENTS) row(D3D11_VS_OUTPUT_REGISTER_COMPONENT_BIT_COUNT) row(D3D11_VS_OUTPUT_REGISTER_COUNT) \
    row(D3D11_WHQL_CONTEXT_COUNT_FOR_RESOURCE_LIMIT) row(D3D11_WHQL_DRAWINDEXED_INDEX_COUNT_2_TO_EXP) row(D3D11_WHQL_DRAW_VERTEX_COUNT_2_TO_EXP) \
    row(D3D_RETURN_PARAMETER_INDEX) row(D3D_SHADER_REQUIRES_11_1_DOUBLE_EXTENSIONS) row(D3D_SHADER_REQUIRES_11_1_SHADER_EXTENSIONS) \
    row(D3D_SHADER_REQUIRES_64_UAVS) row(D3D_SHADER_REQUIRES_DOUBLES) row(D3D_SHADER_REQUIRES_EARLY_DEPTH_STENCIL) \
    row(D3D_SHADER_REQUIRES_LEVEL_9_COMPARISON_FILTERING) row(D3D_SHADER_REQUIRES_MINIMUM_PRECISION) row(D3D_SHADER_REQUIRES_TILED_RESOURCES) \
    row(D3D_SHADER_REQUIRES_UAVS_AT_EVERY_STAGE) row(_FACD3D11) \

#endif
