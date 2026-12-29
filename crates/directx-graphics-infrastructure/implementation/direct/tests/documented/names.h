/* Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
 *
 * The documented names of what both glues of directx-graphics-infrastructure take from the generator's table (src/glue_between.rs). */
#ifndef NAMES_DIRECTX_GRAPHICS_INFRASTRUCTURE
#define NAMES_DIRECTX_GRAPHICS_INFRASTRUCTURE

#define INTERFACES_DIRECTX_GRAPHICS_INFRASTRUCTURE(row) \
    row(IDXGIAdapter) row(IDXGIAdapter1) row(IDXGIAdapter2) row(IDXGIAdapter3) row(IDXGIAdapter4) row(IDXGIDebug) row(IDXGIDebug1) \
    row(IDXGIDecodeSwapChain) row(IDXGIDevice) row(IDXGIDevice1) row(IDXGIDevice2) row(IDXGIDevice3) row(IDXGIDevice4) row(IDXGIDeviceSubObject) \
    row(IDXGIDisplayControl) row(IDXGIFactory) row(IDXGIFactory1) row(IDXGIFactory2) row(IDXGIFactory3) row(IDXGIFactory4) row(IDXGIFactory5) \
    row(IDXGIFactory6) row(IDXGIFactory7) row(IDXGIFactoryMedia) row(IDXGIInfoQueue) row(IDXGIKeyedMutex) row(IDXGIObject) row(IDXGIOutput) \
    row(IDXGIOutput1) row(IDXGIOutput2) row(IDXGIOutput3) row(IDXGIOutput4) row(IDXGIOutput5) row(IDXGIOutput6) row(IDXGIOutputDuplication) \
    row(IDXGIResource) row(IDXGIResource1) row(IDXGISurface) row(IDXGISurface1) row(IDXGISurface2) row(IDXGISwapChain) row(IDXGISwapChain1) \
    row(IDXGISwapChain2) row(IDXGISwapChain3) row(IDXGISwapChain4) row(IDXGISwapChainMedia) row(IDXGraphicsAnalysis) \

#define METHODS_DIRECTX_GRAPHICS_INFRASTRUCTURE(row) \
    row(IDXGIAdapter, EnumOutputs, HRESULT, uint32_t, IDXGIOutput **) row(IDXGIAdapter, GetDesc, HRESULT, DXGI_ADAPTER_DESC *) \
    row(IDXGIAdapter, CheckInterfaceSupport, HRESULT, GUID *, int64_t *) row(IDXGIAdapter1, GetDesc1, HRESULT, DXGI_ADAPTER_DESC1 *) \
    row(IDXGIAdapter2, GetDesc2, HRESULT, DXGI_ADAPTER_DESC2 *) \
    row(IDXGIAdapter3, RegisterHardwareContentProtectionTeardownStatusEvent, HRESULT, HANDLE, uint32_t *) \
    row(IDXGIAdapter3, UnregisterHardwareContentProtectionTeardownStatus, void, uint32_t) \
    row(IDXGIAdapter3, QueryVideoMemoryInfo, HRESULT, uint32_t, DXGI_MEMORY_SEGMENT_GROUP, DXGI_QUERY_VIDEO_MEMORY_INFO *) \
    row(IDXGIAdapter3, SetVideoMemoryReservation, HRESULT, uint32_t, DXGI_MEMORY_SEGMENT_GROUP, uint64_t) \
    row(IDXGIAdapter3, RegisterVideoMemoryBudgetChangeNotificationEvent, HRESULT, HANDLE, uint32_t *) \
    row(IDXGIAdapter3, UnregisterVideoMemoryBudgetChangeNotification, void, uint32_t) row(IDXGIAdapter4, GetDesc3, HRESULT, DXGI_ADAPTER_DESC3 *) \
    row(IDXGIDebug, ReportLiveObjects, HRESULT, GUID, DXGI_DEBUG_RLO_FLAGS) row(IDXGIDebug1, EnableLeakTrackingForThread, void) \
    row(IDXGIDebug1, DisableLeakTrackingForThread, void) row(IDXGIDebug1, IsLeakTrackingEnabledForThread, BOOL) \
    row(IDXGIDecodeSwapChain, PresentBuffer, HRESULT, uint32_t, uint32_t, DXGI_PRESENT) row(IDXGIDecodeSwapChain, SetSourceRect, HRESULT, RECT *) \
    row(IDXGIDecodeSwapChain, SetTargetRect, HRESULT, RECT *) row(IDXGIDecodeSwapChain, SetDestSize, HRESULT, uint32_t, uint32_t) \
    row(IDXGIDecodeSwapChain, GetSourceRect, HRESULT, RECT *) row(IDXGIDecodeSwapChain, GetTargetRect, HRESULT, RECT *) \
    row(IDXGIDecodeSwapChain, GetDestSize, HRESULT, uint32_t *, uint32_t *) \
    row(IDXGIDecodeSwapChain, SetColorSpace, HRESULT, DXGI_MULTIPLANE_OVERLAY_YCbCr_FLAGS) \
    row(IDXGIDecodeSwapChain, GetColorSpace, DXGI_MULTIPLANE_OVERLAY_YCbCr_FLAGS) row(IDXGIDevice, GetAdapter, HRESULT, IDXGIAdapter **) \
    row(IDXGIDevice, CreateSurface, HRESULT, DXGI_SURFACE_DESC *, uint32_t, DXGI_USAGE, DXGI_SHARED_RESOURCE *, IDXGISurface **) \
    row(IDXGIDevice, QueryResourceResidency, HRESULT, IUnknown **, DXGI_RESIDENCY *, uint32_t) \
    row(IDXGIDevice, SetGPUThreadPriority, HRESULT, int32_t) row(IDXGIDevice, GetGPUThreadPriority, HRESULT, int32_t *) \
    row(IDXGIDevice1, SetMaximumFrameLatency, HRESULT, uint32_t) row(IDXGIDevice1, GetMaximumFrameLatency, HRESULT, uint32_t *) \
    row(IDXGIDevice2, OfferResources, HRESULT, uint32_t, IDXGIResource **, DXGI_OFFER_RESOURCE_PRIORITY) \
    row(IDXGIDevice2, ReclaimResources, HRESULT, uint32_t, IDXGIResource **, BOOL *) row(IDXGIDevice2, EnqueueSetEvent, HRESULT, HANDLE) \
    row(IDXGIDevice3, Trim, void) row(IDXGIDevice4, OfferResources1, HRESULT, uint32_t, IDXGIResource **, DXGI_OFFER_RESOURCE_PRIORITY, uint32_t) \
    row(IDXGIDevice4, ReclaimResources1, HRESULT, uint32_t, IDXGIResource **, DXGI_RECLAIM_RESOURCE_RESULTS *) \
    row(IDXGIDeviceSubObject, GetDevice, HRESULT, GUID *, void **) row(IDXGIDisplayControl, IsStereoEnabled, BOOL) \
    row(IDXGIDisplayControl, SetStereoEnabled, void, BOOL) row(IDXGIFactory, EnumAdapters, HRESULT, uint32_t, IDXGIAdapter **) \
    row(IDXGIFactory, MakeWindowAssociation, HRESULT, HWND, DXGI_MWA_FLAGS) row(IDXGIFactory, GetWindowAssociation, HRESULT, HWND *) \
    row(IDXGIFactory, CreateSwapChain, HRESULT, IUnknown *, DXGI_SWAP_CHAIN_DESC *, IDXGISwapChain **) \
    row(IDXGIFactory, CreateSoftwareAdapter, HRESULT, HMODULE, IDXGIAdapter **) row(IDXGIFactory1, EnumAdapters1, HRESULT, uint32_t, IDXGIAdapter1 **) \
    row(IDXGIFactory1, IsCurrent, BOOL) row(IDXGIFactory2, IsWindowedStereoEnabled, BOOL) \
    row(IDXGIFactory2, CreateSwapChainForHwnd, HRESULT, IUnknown *, HWND, DXGI_SWAP_CHAIN_DESC1 *, DXGI_SWAP_CHAIN_FULLSCREEN_DESC *, IDXGIOutput *, IDXGISwapChain1 **) \
    row(IDXGIFactory2, CreateSwapChainForCoreWindow, HRESULT, IUnknown *, IUnknown *, DXGI_SWAP_CHAIN_DESC1 *, IDXGIOutput *, IDXGISwapChain1 **) \
    row(IDXGIFactory2, GetSharedResourceAdapterLuid, HRESULT, HANDLE, LUID *) \
    row(IDXGIFactory2, RegisterStereoStatusWindow, HRESULT, HWND, uint32_t, uint32_t *) \
    row(IDXGIFactory2, RegisterStereoStatusEvent, HRESULT, HANDLE, uint32_t *) row(IDXGIFactory2, UnregisterStereoStatus, void, uint32_t) \
    row(IDXGIFactory2, RegisterOcclusionStatusWindow, HRESULT, HWND, uint32_t, uint32_t *) \
    row(IDXGIFactory2, RegisterOcclusionStatusEvent, HRESULT, HANDLE, uint32_t *) row(IDXGIFactory2, UnregisterOcclusionStatus, void, uint32_t) \
    row(IDXGIFactory2, CreateSwapChainForComposition, HRESULT, IUnknown *, DXGI_SWAP_CHAIN_DESC1 *, IDXGIOutput *, IDXGISwapChain1 **) \
    row(IDXGIFactory3, GetCreationFlags, DXGI_CREATE_FACTORY_FLAGS) row(IDXGIFactory4, EnumAdapterByLuid, HRESULT, LUID, GUID *, void **) \
    row(IDXGIFactory4, EnumWarpAdapter, HRESULT, GUID *, void **) row(IDXGIFactory5, CheckFeatureSupport, HRESULT, DXGI_FEATURE, void *, uint32_t) \
    row(IDXGIFactory6, EnumAdapterByGpuPreference, HRESULT, uint32_t, DXGI_GPU_PREFERENCE, GUID *, void **) \
    row(IDXGIFactory7, RegisterAdaptersChangedEvent, HRESULT, HANDLE, uint32_t *) \
    row(IDXGIFactory7, UnregisterAdaptersChangedEvent, HRESULT, uint32_t) \
    row(IDXGIFactoryMedia, CreateSwapChainForCompositionSurfaceHandle, HRESULT, IUnknown *, HANDLE, DXGI_SWAP_CHAIN_DESC1 *, IDXGIOutput *, IDXGISwapChain1 **) \
    row(IDXGIFactoryMedia, CreateDecodeSwapChainForCompositionSurfaceHandle, HRESULT, IUnknown *, HANDLE, DXGI_DECODE_SWAP_CHAIN_DESC *, IDXGIResource *, IDXGIOutput *, IDXGIDecodeSwapChain **) \
    row(IDXGIInfoQueue, SetMessageCountLimit, HRESULT, GUID, uint64_t) row(IDXGIInfoQueue, ClearStoredMessages, void, GUID) \
    row(IDXGIInfoQueue, GetMessage, HRESULT, GUID, uint64_t, DXGI_INFO_QUEUE_MESSAGE *, uintptr_t *) \
    row(IDXGIInfoQueue, GetNumStoredMessagesAllowedByRetrievalFilters, uint64_t, GUID) row(IDXGIInfoQueue, GetNumStoredMessages, uint64_t, GUID) \
    row(IDXGIInfoQueue, GetNumMessagesDiscardedByMessageCountLimit, uint64_t, GUID) row(IDXGIInfoQueue, GetMessageCountLimit, uint64_t, GUID) \
    row(IDXGIInfoQueue, GetNumMessagesAllowedByStorageFilter, uint64_t, GUID) row(IDXGIInfoQueue, GetNumMessagesDeniedByStorageFilter, uint64_t, GUID) \
    row(IDXGIInfoQueue, AddStorageFilterEntries, HRESULT, GUID, DXGI_INFO_QUEUE_FILTER *) \
    row(IDXGIInfoQueue, GetStorageFilter, HRESULT, GUID, DXGI_INFO_QUEUE_FILTER *, uintptr_t *) row(IDXGIInfoQueue, ClearStorageFilter, void, GUID) \
    row(IDXGIInfoQueue, PushEmptyStorageFilter, HRESULT, GUID) row(IDXGIInfoQueue, PushDenyAllStorageFilter, HRESULT, GUID) \
    row(IDXGIInfoQueue, PushCopyOfStorageFilter, HRESULT, GUID) row(IDXGIInfoQueue, PushStorageFilter, HRESULT, GUID, DXGI_INFO_QUEUE_FILTER *) \
    row(IDXGIInfoQueue, PopStorageFilter, void, GUID) row(IDXGIInfoQueue, GetStorageFilterStackSize, uint32_t, GUID) \
    row(IDXGIInfoQueue, AddRetrievalFilterEntries, HRESULT, GUID, DXGI_INFO_QUEUE_FILTER *) \
    row(IDXGIInfoQueue, GetRetrievalFilter, HRESULT, GUID, DXGI_INFO_QUEUE_FILTER *, uintptr_t *) \
    row(IDXGIInfoQueue, ClearRetrievalFilter, void, GUID) row(IDXGIInfoQueue, PushEmptyRetrievalFilter, HRESULT, GUID) \
    row(IDXGIInfoQueue, PushDenyAllRetrievalFilter, HRESULT, GUID) row(IDXGIInfoQueue, PushCopyOfRetrievalFilter, HRESULT, GUID) \
    row(IDXGIInfoQueue, PushRetrievalFilter, HRESULT, GUID, DXGI_INFO_QUEUE_FILTER *) row(IDXGIInfoQueue, PopRetrievalFilter, void, GUID) \
    row(IDXGIInfoQueue, GetRetrievalFilterStackSize, uint32_t, GUID) \
    row(IDXGIInfoQueue, AddMessage, HRESULT, GUID, DXGI_INFO_QUEUE_MESSAGE_CATEGORY, DXGI_INFO_QUEUE_MESSAGE_SEVERITY, int32_t, PSTR) \
    row(IDXGIInfoQueue, AddApplicationMessage, HRESULT, DXGI_INFO_QUEUE_MESSAGE_SEVERITY, PSTR) \
    row(IDXGIInfoQueue, SetBreakOnCategory, HRESULT, GUID, DXGI_INFO_QUEUE_MESSAGE_CATEGORY, BOOL) \
    row(IDXGIInfoQueue, SetBreakOnSeverity, HRESULT, GUID, DXGI_INFO_QUEUE_MESSAGE_SEVERITY, BOOL) \
    row(IDXGIInfoQueue, SetBreakOnID, HRESULT, GUID, int32_t, BOOL) \
    row(IDXGIInfoQueue, GetBreakOnCategory, BOOL, GUID, DXGI_INFO_QUEUE_MESSAGE_CATEGORY) \
    row(IDXGIInfoQueue, GetBreakOnSeverity, BOOL, GUID, DXGI_INFO_QUEUE_MESSAGE_SEVERITY) row(IDXGIInfoQueue, GetBreakOnID, BOOL, GUID, int32_t) \
    row(IDXGIInfoQueue, SetMuteDebugOutput, void, GUID, BOOL) row(IDXGIInfoQueue, GetMuteDebugOutput, BOOL, GUID) \
    row(IDXGIKeyedMutex, AcquireSync, HRESULT, uint64_t, uint32_t) row(IDXGIKeyedMutex, ReleaseSync, HRESULT, uint64_t) \
    row(IDXGIObject, SetPrivateData, HRESULT, GUID *, uint32_t, void *) row(IDXGIObject, SetPrivateDataInterface, HRESULT, GUID *, IUnknown *) \
    row(IDXGIObject, GetPrivateData, HRESULT, GUID *, uint32_t *, void *) row(IDXGIObject, GetParent, HRESULT, GUID *, void **) \
    row(IDXGIOutput, GetDesc, HRESULT, DXGI_OUTPUT_DESC *) \
    row(IDXGIOutput, GetDisplayModeList, HRESULT, DXGI_FORMAT, DXGI_ENUM_MODES, uint32_t *, DXGI_MODE_DESC *) \
    row(IDXGIOutput, FindClosestMatchingMode, HRESULT, DXGI_MODE_DESC *, DXGI_MODE_DESC *, IUnknown *) row(IDXGIOutput, WaitForVBlank, HRESULT) \
    row(IDXGIOutput, TakeOwnership, HRESULT, IUnknown *, BOOL) row(IDXGIOutput, ReleaseOwnership, void) \
    row(IDXGIOutput, GetGammaControlCapabilities, HRESULT, DXGI_GAMMA_CONTROL_CAPABILITIES *) \
    row(IDXGIOutput, SetGammaControl, HRESULT, DXGI_GAMMA_CONTROL *) row(IDXGIOutput, GetGammaControl, HRESULT, DXGI_GAMMA_CONTROL *) \
    row(IDXGIOutput, SetDisplaySurface, HRESULT, IDXGISurface *) row(IDXGIOutput, GetDisplaySurfaceData, HRESULT, IDXGISurface *) \
    row(IDXGIOutput, GetFrameStatistics, HRESULT, DXGI_FRAME_STATISTICS *) \
    row(IDXGIOutput1, GetDisplayModeList1, HRESULT, DXGI_FORMAT, DXGI_ENUM_MODES, uint32_t *, DXGI_MODE_DESC1 *) \
    row(IDXGIOutput1, FindClosestMatchingMode1, HRESULT, DXGI_MODE_DESC1 *, DXGI_MODE_DESC1 *, IUnknown *) \
    row(IDXGIOutput1, GetDisplaySurfaceData1, HRESULT, IDXGIResource *) \
    row(IDXGIOutput1, DuplicateOutput, HRESULT, IUnknown *, IDXGIOutputDuplication **) row(IDXGIOutput2, SupportsOverlays, BOOL) \
    row(IDXGIOutput3, CheckOverlaySupport, HRESULT, DXGI_FORMAT, IUnknown *, uint32_t *) \
    row(IDXGIOutput4, CheckOverlayColorSpaceSupport, HRESULT, DXGI_FORMAT, DXGI_COLOR_SPACE_TYPE, IUnknown *, uint32_t *) \
    row(IDXGIOutput5, DuplicateOutput1, HRESULT, IUnknown *, uint32_t, uint32_t, DXGI_FORMAT *, IDXGIOutputDuplication **) \
    row(IDXGIOutput6, GetDesc1, HRESULT, DXGI_OUTPUT_DESC1 *) row(IDXGIOutput6, CheckHardwareCompositionSupport, HRESULT, uint32_t *) \
    row(IDXGIOutputDuplication, GetDesc, void, DXGI_OUTDUPL_DESC *) \
    row(IDXGIOutputDuplication, AcquireNextFrame, HRESULT, uint32_t, DXGI_OUTDUPL_FRAME_INFO *, IDXGIResource **) \
    row(IDXGIOutputDuplication, GetFrameDirtyRects, HRESULT, uint32_t, RECT *, uint32_t *) \
    row(IDXGIOutputDuplication, GetFrameMoveRects, HRESULT, uint32_t, DXGI_OUTDUPL_MOVE_RECT *, uint32_t *) \
    row(IDXGIOutputDuplication, GetFramePointerShape, HRESULT, uint32_t, void *, uint32_t *, DXGI_OUTDUPL_POINTER_SHAPE_INFO *) \
    row(IDXGIOutputDuplication, MapDesktopSurface, HRESULT, DXGI_MAPPED_RECT *) row(IDXGIOutputDuplication, UnMapDesktopSurface, HRESULT) \
    row(IDXGIOutputDuplication, ReleaseFrame, HRESULT) row(IDXGIResource, GetSharedHandle, HRESULT, HANDLE *) \
    row(IDXGIResource, GetUsage, HRESULT, DXGI_USAGE *) row(IDXGIResource, SetEvictionPriority, HRESULT, DXGI_RESOURCE_PRIORITY) \
    row(IDXGIResource, GetEvictionPriority, HRESULT, DXGI_RESOURCE_PRIORITY *) \
    row(IDXGIResource1, CreateSubresourceSurface, HRESULT, uint32_t, IDXGISurface2 **) \
    row(IDXGIResource1, CreateSharedHandle, HRESULT, SECURITY_ATTRIBUTES *, uint32_t, PWSTR, HANDLE *) \
    row(IDXGISurface, GetDesc, HRESULT, DXGI_SURFACE_DESC *) row(IDXGISurface, Map, HRESULT, DXGI_MAPPED_RECT *, DXGI_MAP_FLAGS) \
    row(IDXGISurface, Unmap, HRESULT) row(IDXGISurface1, GetDC, HRESULT, BOOL, HDC *) row(IDXGISurface1, ReleaseDC, HRESULT, RECT *) \
    row(IDXGISurface2, GetResource, HRESULT, GUID *, void **, uint32_t *) row(IDXGISwapChain, Present, HRESULT, uint32_t, DXGI_PRESENT) \
    row(IDXGISwapChain, GetBuffer, HRESULT, uint32_t, GUID *, void **) row(IDXGISwapChain, SetFullscreenState, HRESULT, BOOL, IDXGIOutput *) \
    row(IDXGISwapChain, GetFullscreenState, HRESULT, BOOL *, IDXGIOutput **) row(IDXGISwapChain, GetDesc, HRESULT, DXGI_SWAP_CHAIN_DESC *) \
    row(IDXGISwapChain, ResizeBuffers, HRESULT, uint32_t, uint32_t, uint32_t, DXGI_FORMAT, uint32_t) \
    row(IDXGISwapChain, ResizeTarget, HRESULT, DXGI_MODE_DESC *) row(IDXGISwapChain, GetContainingOutput, HRESULT, IDXGIOutput **) \
    row(IDXGISwapChain, GetFrameStatistics, HRESULT, DXGI_FRAME_STATISTICS *) row(IDXGISwapChain, GetLastPresentCount, HRESULT, uint32_t *) \
    row(IDXGISwapChain1, GetDesc1, HRESULT, DXGI_SWAP_CHAIN_DESC1 *) \
    row(IDXGISwapChain1, GetFullscreenDesc, HRESULT, DXGI_SWAP_CHAIN_FULLSCREEN_DESC *) row(IDXGISwapChain1, GetHwnd, HRESULT, HWND *) \
    row(IDXGISwapChain1, GetCoreWindow, HRESULT, GUID *, void **) \
    row(IDXGISwapChain1, Present1, HRESULT, uint32_t, DXGI_PRESENT, DXGI_PRESENT_PARAMETERS *) row(IDXGISwapChain1, IsTemporaryMonoSupported, BOOL) \
    row(IDXGISwapChain1, GetRestrictToOutput, HRESULT, IDXGIOutput **) row(IDXGISwapChain1, SetBackgroundColor, HRESULT, DXGI_RGBA *) \
    row(IDXGISwapChain1, GetBackgroundColor, HRESULT, DXGI_RGBA *) row(IDXGISwapChain1, SetRotation, HRESULT, DXGI_MODE_ROTATION) \
    row(IDXGISwapChain1, GetRotation, HRESULT, DXGI_MODE_ROTATION *) row(IDXGISwapChain2, SetSourceSize, HRESULT, uint32_t, uint32_t) \
    row(IDXGISwapChain2, GetSourceSize, HRESULT, uint32_t *, uint32_t *) row(IDXGISwapChain2, SetMaximumFrameLatency, HRESULT, uint32_t) \
    row(IDXGISwapChain2, GetMaximumFrameLatency, HRESULT, uint32_t *) row(IDXGISwapChain2, GetFrameLatencyWaitableObject, HANDLE) \
    row(IDXGISwapChain2, SetMatrixTransform, HRESULT, DXGI_MATRIX_3X2_F *) row(IDXGISwapChain2, GetMatrixTransform, HRESULT, DXGI_MATRIX_3X2_F *) \
    row(IDXGISwapChain3, GetCurrentBackBufferIndex, uint32_t) row(IDXGISwapChain3, CheckColorSpaceSupport, HRESULT, DXGI_COLOR_SPACE_TYPE, uint32_t *) \
    row(IDXGISwapChain3, SetColorSpace1, HRESULT, DXGI_COLOR_SPACE_TYPE) \
    row(IDXGISwapChain3, ResizeBuffers1, HRESULT, uint32_t, uint32_t, uint32_t, DXGI_FORMAT, uint32_t, uint32_t *, IUnknown **) \
    row(IDXGISwapChain4, SetHDRMetaData, HRESULT, DXGI_HDR_METADATA_TYPE, uint32_t, void *) \
    row(IDXGISwapChainMedia, GetFrameStatisticsMedia, HRESULT, DXGI_FRAME_STATISTICS_MEDIA *) \
    row(IDXGISwapChainMedia, SetPresentDuration, HRESULT, uint32_t) \
    row(IDXGISwapChainMedia, CheckPresentDurationSupport, HRESULT, uint32_t, uint32_t *, uint32_t *) row(IDXGraphicsAnalysis, BeginCapture, void) \
    row(IDXGraphicsAnalysis, EndCapture, void) \

#define EXPORTS_DIRECTX_GRAPHICS_INFRASTRUCTURE(row) \
    row(CreateDXGIFactory, HRESULT, GUID *, void **) row(CreateDXGIFactory1, HRESULT, GUID *, void **) \
    row(CreateDXGIFactory2, HRESULT, DXGI_CREATE_FACTORY_FLAGS, GUID *, void **) row(DXGIDeclareAdapterRemovalSupport, HRESULT, void) \
    row(DXGIDisableVBlankVirtualization, HRESULT, void) row(DXGIGetDebugInterface1, HRESULT, uint32_t, GUID *, void **) \

#define STRUCTURES_DIRECTX_GRAPHICS_INFRASTRUCTURE(size, field) \
    size(LUID) field(LUID, LowPart) field(LUID, HighPart) size(DXGI_ADAPTER_DESC) field(DXGI_ADAPTER_DESC, Description) \
    field(DXGI_ADAPTER_DESC, VendorId) field(DXGI_ADAPTER_DESC, DeviceId) field(DXGI_ADAPTER_DESC, SubSysId) field(DXGI_ADAPTER_DESC, Revision) \
    field(DXGI_ADAPTER_DESC, DedicatedVideoMemory) field(DXGI_ADAPTER_DESC, DedicatedSystemMemory) field(DXGI_ADAPTER_DESC, SharedSystemMemory) \
    field(DXGI_ADAPTER_DESC, AdapterLuid) size(DXGI_ADAPTER_DESC1) field(DXGI_ADAPTER_DESC1, Description) field(DXGI_ADAPTER_DESC1, VendorId) \
    field(DXGI_ADAPTER_DESC1, DeviceId) field(DXGI_ADAPTER_DESC1, SubSysId) field(DXGI_ADAPTER_DESC1, Revision) \
    field(DXGI_ADAPTER_DESC1, DedicatedVideoMemory) field(DXGI_ADAPTER_DESC1, DedicatedSystemMemory) field(DXGI_ADAPTER_DESC1, SharedSystemMemory) \
    field(DXGI_ADAPTER_DESC1, AdapterLuid) field(DXGI_ADAPTER_DESC1, Flags) size(DXGI_ADAPTER_DESC2) field(DXGI_ADAPTER_DESC2, Description) \
    field(DXGI_ADAPTER_DESC2, VendorId) field(DXGI_ADAPTER_DESC2, DeviceId) field(DXGI_ADAPTER_DESC2, SubSysId) field(DXGI_ADAPTER_DESC2, Revision) \
    field(DXGI_ADAPTER_DESC2, DedicatedVideoMemory) field(DXGI_ADAPTER_DESC2, DedicatedSystemMemory) field(DXGI_ADAPTER_DESC2, SharedSystemMemory) \
    field(DXGI_ADAPTER_DESC2, AdapterLuid) field(DXGI_ADAPTER_DESC2, Flags) field(DXGI_ADAPTER_DESC2, GraphicsPreemptionGranularity) \
    field(DXGI_ADAPTER_DESC2, ComputePreemptionGranularity) size(DXGI_QUERY_VIDEO_MEMORY_INFO) field(DXGI_QUERY_VIDEO_MEMORY_INFO, Budget) \
    field(DXGI_QUERY_VIDEO_MEMORY_INFO, CurrentUsage) field(DXGI_QUERY_VIDEO_MEMORY_INFO, AvailableForReservation) \
    field(DXGI_QUERY_VIDEO_MEMORY_INFO, CurrentReservation) size(DXGI_ADAPTER_DESC3) field(DXGI_ADAPTER_DESC3, Description) \
    field(DXGI_ADAPTER_DESC3, VendorId) field(DXGI_ADAPTER_DESC3, DeviceId) field(DXGI_ADAPTER_DESC3, SubSysId) field(DXGI_ADAPTER_DESC3, Revision) \
    field(DXGI_ADAPTER_DESC3, DedicatedVideoMemory) field(DXGI_ADAPTER_DESC3, DedicatedSystemMemory) field(DXGI_ADAPTER_DESC3, SharedSystemMemory) \
    field(DXGI_ADAPTER_DESC3, AdapterLuid) field(DXGI_ADAPTER_DESC3, Flags) field(DXGI_ADAPTER_DESC3, GraphicsPreemptionGranularity) \
    field(DXGI_ADAPTER_DESC3, ComputePreemptionGranularity) size(RECT) field(RECT, left) field(RECT, top) field(RECT, right) field(RECT, bottom) \
    size(DXGI_SAMPLE_DESC) field(DXGI_SAMPLE_DESC, Count) field(DXGI_SAMPLE_DESC, Quality) size(DXGI_SURFACE_DESC) field(DXGI_SURFACE_DESC, Width) \
    field(DXGI_SURFACE_DESC, Height) field(DXGI_SURFACE_DESC, Format) field(DXGI_SURFACE_DESC, SampleDesc) size(DXGI_SHARED_RESOURCE) \
    field(DXGI_SHARED_RESOURCE, Handle) size(DXGI_RATIONAL) field(DXGI_RATIONAL, Numerator) field(DXGI_RATIONAL, Denominator) size(DXGI_MODE_DESC) \
    field(DXGI_MODE_DESC, Width) field(DXGI_MODE_DESC, Height) field(DXGI_MODE_DESC, RefreshRate) field(DXGI_MODE_DESC, Format) \
    field(DXGI_MODE_DESC, ScanlineOrdering) field(DXGI_MODE_DESC, Scaling) size(DXGI_SWAP_CHAIN_DESC) field(DXGI_SWAP_CHAIN_DESC, BufferDesc) \
    field(DXGI_SWAP_CHAIN_DESC, SampleDesc) field(DXGI_SWAP_CHAIN_DESC, BufferUsage) field(DXGI_SWAP_CHAIN_DESC, BufferCount) \
    field(DXGI_SWAP_CHAIN_DESC, OutputWindow) field(DXGI_SWAP_CHAIN_DESC, Windowed) field(DXGI_SWAP_CHAIN_DESC, SwapEffect) \
    field(DXGI_SWAP_CHAIN_DESC, Flags) size(DXGI_SWAP_CHAIN_DESC1) field(DXGI_SWAP_CHAIN_DESC1, Width) field(DXGI_SWAP_CHAIN_DESC1, Height) \
    field(DXGI_SWAP_CHAIN_DESC1, Format) field(DXGI_SWAP_CHAIN_DESC1, Stereo) field(DXGI_SWAP_CHAIN_DESC1, SampleDesc) \
    field(DXGI_SWAP_CHAIN_DESC1, BufferUsage) field(DXGI_SWAP_CHAIN_DESC1, BufferCount) field(DXGI_SWAP_CHAIN_DESC1, Scaling) \
    field(DXGI_SWAP_CHAIN_DESC1, SwapEffect) field(DXGI_SWAP_CHAIN_DESC1, AlphaMode) field(DXGI_SWAP_CHAIN_DESC1, Flags) \
    size(DXGI_SWAP_CHAIN_FULLSCREEN_DESC) field(DXGI_SWAP_CHAIN_FULLSCREEN_DESC, RefreshRate) field(DXGI_SWAP_CHAIN_FULLSCREEN_DESC, ScanlineOrdering) \
    field(DXGI_SWAP_CHAIN_FULLSCREEN_DESC, Scaling) field(DXGI_SWAP_CHAIN_FULLSCREEN_DESC, Windowed) size(DXGI_DECODE_SWAP_CHAIN_DESC) \
    field(DXGI_DECODE_SWAP_CHAIN_DESC, Flags) size(DXGI_OUTPUT_DESC) field(DXGI_OUTPUT_DESC, DeviceName) field(DXGI_OUTPUT_DESC, DesktopCoordinates) \
    field(DXGI_OUTPUT_DESC, AttachedToDesktop) field(DXGI_OUTPUT_DESC, Rotation) field(DXGI_OUTPUT_DESC, Monitor) \
    size(DXGI_GAMMA_CONTROL_CAPABILITIES) field(DXGI_GAMMA_CONTROL_CAPABILITIES, ScaleAndOffsetSupported) \
    field(DXGI_GAMMA_CONTROL_CAPABILITIES, MaxConvertedValue) field(DXGI_GAMMA_CONTROL_CAPABILITIES, MinConvertedValue) \
    field(DXGI_GAMMA_CONTROL_CAPABILITIES, NumGammaControlPoints) field(DXGI_GAMMA_CONTROL_CAPABILITIES, ControlPointPositions) size(DXGI_RGB) \
    field(DXGI_RGB, Red) field(DXGI_RGB, Green) field(DXGI_RGB, Blue) size(DXGI_GAMMA_CONTROL) field(DXGI_GAMMA_CONTROL, Scale) \
    field(DXGI_GAMMA_CONTROL, Offset) field(DXGI_GAMMA_CONTROL, GammaCurve) size(DXGI_FRAME_STATISTICS) field(DXGI_FRAME_STATISTICS, PresentCount) \
    field(DXGI_FRAME_STATISTICS, PresentRefreshCount) field(DXGI_FRAME_STATISTICS, SyncRefreshCount) field(DXGI_FRAME_STATISTICS, SyncQPCTime) \
    field(DXGI_FRAME_STATISTICS, SyncGPUTime) size(DXGI_MODE_DESC1) field(DXGI_MODE_DESC1, Width) field(DXGI_MODE_DESC1, Height) \
    field(DXGI_MODE_DESC1, RefreshRate) field(DXGI_MODE_DESC1, Format) field(DXGI_MODE_DESC1, ScanlineOrdering) field(DXGI_MODE_DESC1, Scaling) \
    field(DXGI_MODE_DESC1, Stereo) size(DXGI_OUTPUT_DESC1) field(DXGI_OUTPUT_DESC1, DeviceName) field(DXGI_OUTPUT_DESC1, DesktopCoordinates) \
    field(DXGI_OUTPUT_DESC1, AttachedToDesktop) field(DXGI_OUTPUT_DESC1, Rotation) field(DXGI_OUTPUT_DESC1, Monitor) \
    field(DXGI_OUTPUT_DESC1, BitsPerColor) field(DXGI_OUTPUT_DESC1, ColorSpace) field(DXGI_OUTPUT_DESC1, RedPrimary) \
    field(DXGI_OUTPUT_DESC1, GreenPrimary) field(DXGI_OUTPUT_DESC1, BluePrimary) field(DXGI_OUTPUT_DESC1, WhitePoint) \
    field(DXGI_OUTPUT_DESC1, MinLuminance) field(DXGI_OUTPUT_DESC1, MaxLuminance) field(DXGI_OUTPUT_DESC1, MaxFullFrameLuminance) \
    size(DXGI_OUTDUPL_DESC) field(DXGI_OUTDUPL_DESC, ModeDesc) field(DXGI_OUTDUPL_DESC, Rotation) field(DXGI_OUTDUPL_DESC, DesktopImageInSystemMemory) \
    size(POINT) field(POINT, x) field(POINT, y) size(DXGI_OUTDUPL_POINTER_POSITION) field(DXGI_OUTDUPL_POINTER_POSITION, Position) \
    field(DXGI_OUTDUPL_POINTER_POSITION, Visible) size(DXGI_OUTDUPL_FRAME_INFO) field(DXGI_OUTDUPL_FRAME_INFO, LastPresentTime) \
    field(DXGI_OUTDUPL_FRAME_INFO, LastMouseUpdateTime) field(DXGI_OUTDUPL_FRAME_INFO, AccumulatedFrames) \
    field(DXGI_OUTDUPL_FRAME_INFO, RectsCoalesced) field(DXGI_OUTDUPL_FRAME_INFO, ProtectedContentMaskedOut) \
    field(DXGI_OUTDUPL_FRAME_INFO, PointerPosition) field(DXGI_OUTDUPL_FRAME_INFO, TotalMetadataBufferSize) \
    field(DXGI_OUTDUPL_FRAME_INFO, PointerShapeBufferSize) size(DXGI_OUTDUPL_MOVE_RECT) field(DXGI_OUTDUPL_MOVE_RECT, SourcePoint) \
    field(DXGI_OUTDUPL_MOVE_RECT, DestinationRect) size(DXGI_OUTDUPL_POINTER_SHAPE_INFO) field(DXGI_OUTDUPL_POINTER_SHAPE_INFO, Type) \
    field(DXGI_OUTDUPL_POINTER_SHAPE_INFO, Width) field(DXGI_OUTDUPL_POINTER_SHAPE_INFO, Height) field(DXGI_OUTDUPL_POINTER_SHAPE_INFO, Pitch) \
    field(DXGI_OUTDUPL_POINTER_SHAPE_INFO, HotSpot) size(DXGI_RGBA) field(DXGI_RGBA, r) field(DXGI_RGBA, g) field(DXGI_RGBA, b) field(DXGI_RGBA, a) \
    size(DXGI_MATRIX_3X2_F) field(DXGI_MATRIX_3X2_F, _11) field(DXGI_MATRIX_3X2_F, _12) field(DXGI_MATRIX_3X2_F, _21) field(DXGI_MATRIX_3X2_F, _22) \
    field(DXGI_MATRIX_3X2_F, _31) field(DXGI_MATRIX_3X2_F, _32) size(DXGI_FRAME_STATISTICS_MEDIA) field(DXGI_FRAME_STATISTICS_MEDIA, PresentCount) \
    field(DXGI_FRAME_STATISTICS_MEDIA, PresentRefreshCount) field(DXGI_FRAME_STATISTICS_MEDIA, SyncRefreshCount) \
    field(DXGI_FRAME_STATISTICS_MEDIA, SyncQPCTime) field(DXGI_FRAME_STATISTICS_MEDIA, SyncGPUTime) \
    field(DXGI_FRAME_STATISTICS_MEDIA, CompositionMode) field(DXGI_FRAME_STATISTICS_MEDIA, ApprovedPresentDuration) \

#define FIELDS_DIRECTX_GRAPHICS_INFRASTRUCTURE(row) \
    row(DXGI_ADAPTER_DESC, Description, uint16_t [128]) row(DXGI_ADAPTER_DESC, VendorId, uint32_t) row(DXGI_ADAPTER_DESC, DeviceId, uint32_t) \
    row(DXGI_ADAPTER_DESC, SubSysId, uint32_t) row(DXGI_ADAPTER_DESC, Revision, uint32_t) row(DXGI_ADAPTER_DESC, DedicatedVideoMemory, uintptr_t) \
    row(DXGI_ADAPTER_DESC, DedicatedSystemMemory, uintptr_t) row(DXGI_ADAPTER_DESC, SharedSystemMemory, uintptr_t) \
    row(DXGI_ADAPTER_DESC, AdapterLuid, LUID) row(DXGI_ADAPTER_DESC1, Description, uint16_t [128]) row(DXGI_ADAPTER_DESC1, VendorId, uint32_t) \
    row(DXGI_ADAPTER_DESC1, DeviceId, uint32_t) row(DXGI_ADAPTER_DESC1, SubSysId, uint32_t) row(DXGI_ADAPTER_DESC1, Revision, uint32_t) \
    row(DXGI_ADAPTER_DESC1, DedicatedVideoMemory, uintptr_t) row(DXGI_ADAPTER_DESC1, DedicatedSystemMemory, uintptr_t) \
    row(DXGI_ADAPTER_DESC1, SharedSystemMemory, uintptr_t) row(DXGI_ADAPTER_DESC1, AdapterLuid, LUID) row(DXGI_ADAPTER_DESC1, Flags, uint32_t) \
    row(DXGI_ADAPTER_DESC2, Description, uint16_t [128]) row(DXGI_ADAPTER_DESC2, VendorId, uint32_t) row(DXGI_ADAPTER_DESC2, DeviceId, uint32_t) \
    row(DXGI_ADAPTER_DESC2, SubSysId, uint32_t) row(DXGI_ADAPTER_DESC2, Revision, uint32_t) row(DXGI_ADAPTER_DESC2, DedicatedVideoMemory, uintptr_t) \
    row(DXGI_ADAPTER_DESC2, DedicatedSystemMemory, uintptr_t) row(DXGI_ADAPTER_DESC2, SharedSystemMemory, uintptr_t) \
    row(DXGI_ADAPTER_DESC2, AdapterLuid, LUID) row(DXGI_ADAPTER_DESC2, Flags, uint32_t) \
    row(DXGI_ADAPTER_DESC2, GraphicsPreemptionGranularity, DXGI_GRAPHICS_PREEMPTION_GRANULARITY) \
    row(DXGI_ADAPTER_DESC2, ComputePreemptionGranularity, DXGI_COMPUTE_PREEMPTION_GRANULARITY) row(DXGI_ADAPTER_DESC3, Description, uint16_t [128]) \
    row(DXGI_ADAPTER_DESC3, VendorId, uint32_t) row(DXGI_ADAPTER_DESC3, DeviceId, uint32_t) row(DXGI_ADAPTER_DESC3, SubSysId, uint32_t) \
    row(DXGI_ADAPTER_DESC3, Revision, uint32_t) row(DXGI_ADAPTER_DESC3, DedicatedVideoMemory, uintptr_t) \
    row(DXGI_ADAPTER_DESC3, DedicatedSystemMemory, uintptr_t) row(DXGI_ADAPTER_DESC3, SharedSystemMemory, uintptr_t) \
    row(DXGI_ADAPTER_DESC3, AdapterLuid, LUID) row(DXGI_ADAPTER_DESC3, Flags, DXGI_ADAPTER_FLAG3) \
    row(DXGI_ADAPTER_DESC3, GraphicsPreemptionGranularity, DXGI_GRAPHICS_PREEMPTION_GRANULARITY) \
    row(DXGI_ADAPTER_DESC3, ComputePreemptionGranularity, DXGI_COMPUTE_PREEMPTION_GRANULARITY) row(DXGI_DECODE_SWAP_CHAIN_DESC, Flags, uint32_t) \
    row(DXGI_DISPLAY_COLOR_SPACE, PrimaryCoordinates, float [16]) row(DXGI_DISPLAY_COLOR_SPACE, WhitePoints, float [32]) \
    row(DXGI_FRAME_STATISTICS, PresentCount, uint32_t) row(DXGI_FRAME_STATISTICS, PresentRefreshCount, uint32_t) \
    row(DXGI_FRAME_STATISTICS, SyncRefreshCount, uint32_t) row(DXGI_FRAME_STATISTICS, SyncQPCTime, int64_t) \
    row(DXGI_FRAME_STATISTICS, SyncGPUTime, int64_t) row(DXGI_FRAME_STATISTICS_MEDIA, PresentCount, uint32_t) \
    row(DXGI_FRAME_STATISTICS_MEDIA, PresentRefreshCount, uint32_t) row(DXGI_FRAME_STATISTICS_MEDIA, SyncRefreshCount, uint32_t) \
    row(DXGI_FRAME_STATISTICS_MEDIA, SyncQPCTime, int64_t) row(DXGI_FRAME_STATISTICS_MEDIA, SyncGPUTime, int64_t) \
    row(DXGI_FRAME_STATISTICS_MEDIA, CompositionMode, DXGI_FRAME_PRESENTATION_MODE) \
    row(DXGI_FRAME_STATISTICS_MEDIA, ApprovedPresentDuration, uint32_t) row(DXGI_HDR_METADATA_HDR10, RedPrimary, uint16_t [2]) \
    row(DXGI_HDR_METADATA_HDR10, GreenPrimary, uint16_t [2]) row(DXGI_HDR_METADATA_HDR10, BluePrimary, uint16_t [2]) \
    row(DXGI_HDR_METADATA_HDR10, WhitePoint, uint16_t [2]) row(DXGI_HDR_METADATA_HDR10, MaxMasteringLuminance, uint32_t) \
    row(DXGI_HDR_METADATA_HDR10, MinMasteringLuminance, uint32_t) row(DXGI_HDR_METADATA_HDR10, MaxContentLightLevel, uint16_t) \
    row(DXGI_HDR_METADATA_HDR10, MaxFrameAverageLightLevel, uint16_t) row(DXGI_HDR_METADATA_HDR10PLUS, Data, uint8_t [72]) \
    row(DXGI_INFO_QUEUE_FILTER, AllowList, DXGI_INFO_QUEUE_FILTER_DESC) row(DXGI_INFO_QUEUE_FILTER, DenyList, DXGI_INFO_QUEUE_FILTER_DESC) \
    row(DXGI_INFO_QUEUE_FILTER_DESC, NumCategories, uint32_t) row(DXGI_INFO_QUEUE_FILTER_DESC, pCategoryList, DXGI_INFO_QUEUE_MESSAGE_CATEGORY *) \
    row(DXGI_INFO_QUEUE_FILTER_DESC, NumSeverities, uint32_t) row(DXGI_INFO_QUEUE_FILTER_DESC, pSeverityList, DXGI_INFO_QUEUE_MESSAGE_SEVERITY *) \
    row(DXGI_INFO_QUEUE_FILTER_DESC, NumIDs, uint32_t) row(DXGI_INFO_QUEUE_FILTER_DESC, pIDList, int32_t *) \
    row(DXGI_INFO_QUEUE_MESSAGE, Producer, GUID) row(DXGI_INFO_QUEUE_MESSAGE, Category, DXGI_INFO_QUEUE_MESSAGE_CATEGORY) \
    row(DXGI_INFO_QUEUE_MESSAGE, Severity, DXGI_INFO_QUEUE_MESSAGE_SEVERITY) row(DXGI_INFO_QUEUE_MESSAGE, ID, int32_t) \
    row(DXGI_INFO_QUEUE_MESSAGE, pDescription, uint8_t *) row(DXGI_INFO_QUEUE_MESSAGE, DescriptionByteLength, uintptr_t) \
    row(DXGI_MAPPED_RECT, Pitch, int32_t) row(DXGI_MAPPED_RECT, pBits, uint8_t *) row(DXGI_MATRIX_3X2_F, _11, float) \
    row(DXGI_MATRIX_3X2_F, _12, float) row(DXGI_MATRIX_3X2_F, _21, float) row(DXGI_MATRIX_3X2_F, _22, float) row(DXGI_MATRIX_3X2_F, _31, float) \
    row(DXGI_MATRIX_3X2_F, _32, float) row(DXGI_MODE_DESC1, Width, uint32_t) row(DXGI_MODE_DESC1, Height, uint32_t) \
    row(DXGI_MODE_DESC1, RefreshRate, DXGI_RATIONAL) row(DXGI_MODE_DESC1, Format, DXGI_FORMAT) \
    row(DXGI_MODE_DESC1, ScanlineOrdering, DXGI_MODE_SCANLINE_ORDER) row(DXGI_MODE_DESC1, Scaling, DXGI_MODE_SCALING) \
    row(DXGI_MODE_DESC1, Stereo, BOOL) row(DXGI_OUTDUPL_DESC, ModeDesc, DXGI_MODE_DESC) row(DXGI_OUTDUPL_DESC, Rotation, DXGI_MODE_ROTATION) \
    row(DXGI_OUTDUPL_DESC, DesktopImageInSystemMemory, BOOL) row(DXGI_OUTDUPL_FRAME_INFO, LastPresentTime, int64_t) \
    row(DXGI_OUTDUPL_FRAME_INFO, LastMouseUpdateTime, int64_t) row(DXGI_OUTDUPL_FRAME_INFO, AccumulatedFrames, uint32_t) \
    row(DXGI_OUTDUPL_FRAME_INFO, RectsCoalesced, BOOL) row(DXGI_OUTDUPL_FRAME_INFO, ProtectedContentMaskedOut, BOOL) \
    row(DXGI_OUTDUPL_FRAME_INFO, PointerPosition, DXGI_OUTDUPL_POINTER_POSITION) row(DXGI_OUTDUPL_FRAME_INFO, TotalMetadataBufferSize, uint32_t) \
    row(DXGI_OUTDUPL_FRAME_INFO, PointerShapeBufferSize, uint32_t) row(DXGI_OUTDUPL_MOVE_RECT, SourcePoint, POINT) \
    row(DXGI_OUTDUPL_MOVE_RECT, DestinationRect, RECT) row(DXGI_OUTDUPL_POINTER_POSITION, Position, POINT) \
    row(DXGI_OUTDUPL_POINTER_POSITION, Visible, BOOL) row(DXGI_OUTDUPL_POINTER_SHAPE_INFO, Type, uint32_t) \
    row(DXGI_OUTDUPL_POINTER_SHAPE_INFO, Width, uint32_t) row(DXGI_OUTDUPL_POINTER_SHAPE_INFO, Height, uint32_t) \
    row(DXGI_OUTDUPL_POINTER_SHAPE_INFO, Pitch, uint32_t) row(DXGI_OUTDUPL_POINTER_SHAPE_INFO, HotSpot, POINT) \
    row(DXGI_OUTPUT_DESC, DeviceName, uint16_t [32]) row(DXGI_OUTPUT_DESC, DesktopCoordinates, RECT) row(DXGI_OUTPUT_DESC, AttachedToDesktop, BOOL) \
    row(DXGI_OUTPUT_DESC, Rotation, DXGI_MODE_ROTATION) row(DXGI_OUTPUT_DESC, Monitor, HMONITOR) row(DXGI_OUTPUT_DESC1, DeviceName, uint16_t [32]) \
    row(DXGI_OUTPUT_DESC1, DesktopCoordinates, RECT) row(DXGI_OUTPUT_DESC1, AttachedToDesktop, BOOL) \
    row(DXGI_OUTPUT_DESC1, Rotation, DXGI_MODE_ROTATION) row(DXGI_OUTPUT_DESC1, Monitor, HMONITOR) row(DXGI_OUTPUT_DESC1, BitsPerColor, uint32_t) \
    row(DXGI_OUTPUT_DESC1, ColorSpace, DXGI_COLOR_SPACE_TYPE) row(DXGI_OUTPUT_DESC1, RedPrimary, float [2]) \
    row(DXGI_OUTPUT_DESC1, GreenPrimary, float [2]) row(DXGI_OUTPUT_DESC1, BluePrimary, float [2]) row(DXGI_OUTPUT_DESC1, WhitePoint, float [2]) \
    row(DXGI_OUTPUT_DESC1, MinLuminance, float) row(DXGI_OUTPUT_DESC1, MaxLuminance, float) row(DXGI_OUTPUT_DESC1, MaxFullFrameLuminance, float) \
    row(DXGI_PRESENT_PARAMETERS, DirtyRectsCount, uint32_t) row(DXGI_PRESENT_PARAMETERS, pDirtyRects, RECT *) \
    row(DXGI_PRESENT_PARAMETERS, pScrollRect, RECT *) row(DXGI_PRESENT_PARAMETERS, pScrollOffset, POINT *) \
    row(DXGI_QUERY_VIDEO_MEMORY_INFO, Budget, uint64_t) row(DXGI_QUERY_VIDEO_MEMORY_INFO, CurrentUsage, uint64_t) \
    row(DXGI_QUERY_VIDEO_MEMORY_INFO, AvailableForReservation, uint64_t) row(DXGI_QUERY_VIDEO_MEMORY_INFO, CurrentReservation, uint64_t) \
    row(DXGI_RGBA, r, float) row(DXGI_RGBA, g, float) row(DXGI_RGBA, b, float) row(DXGI_RGBA, a, float) row(DXGI_SHARED_RESOURCE, Handle, HANDLE) \
    row(DXGI_SURFACE_DESC, Width, uint32_t) row(DXGI_SURFACE_DESC, Height, uint32_t) row(DXGI_SURFACE_DESC, Format, DXGI_FORMAT) \
    row(DXGI_SURFACE_DESC, SampleDesc, DXGI_SAMPLE_DESC) row(DXGI_SWAP_CHAIN_DESC, BufferDesc, DXGI_MODE_DESC) \
    row(DXGI_SWAP_CHAIN_DESC, SampleDesc, DXGI_SAMPLE_DESC) row(DXGI_SWAP_CHAIN_DESC, BufferUsage, DXGI_USAGE) \
    row(DXGI_SWAP_CHAIN_DESC, BufferCount, uint32_t) row(DXGI_SWAP_CHAIN_DESC, OutputWindow, HWND) row(DXGI_SWAP_CHAIN_DESC, Windowed, BOOL) \
    row(DXGI_SWAP_CHAIN_DESC, SwapEffect, DXGI_SWAP_EFFECT) row(DXGI_SWAP_CHAIN_DESC, Flags, uint32_t) row(DXGI_SWAP_CHAIN_DESC1, Width, uint32_t) \
    row(DXGI_SWAP_CHAIN_DESC1, Height, uint32_t) row(DXGI_SWAP_CHAIN_DESC1, Format, DXGI_FORMAT) row(DXGI_SWAP_CHAIN_DESC1, Stereo, BOOL) \
    row(DXGI_SWAP_CHAIN_DESC1, SampleDesc, DXGI_SAMPLE_DESC) row(DXGI_SWAP_CHAIN_DESC1, BufferUsage, DXGI_USAGE) \
    row(DXGI_SWAP_CHAIN_DESC1, BufferCount, uint32_t) row(DXGI_SWAP_CHAIN_DESC1, Scaling, DXGI_SCALING) \
    row(DXGI_SWAP_CHAIN_DESC1, SwapEffect, DXGI_SWAP_EFFECT) row(DXGI_SWAP_CHAIN_DESC1, AlphaMode, DXGI_ALPHA_MODE) \
    row(DXGI_SWAP_CHAIN_DESC1, Flags, uint32_t) row(DXGI_SWAP_CHAIN_FULLSCREEN_DESC, RefreshRate, DXGI_RATIONAL) \
    row(DXGI_SWAP_CHAIN_FULLSCREEN_DESC, ScanlineOrdering, DXGI_MODE_SCANLINE_ORDER) row(DXGI_SWAP_CHAIN_FULLSCREEN_DESC, Scaling, DXGI_MODE_SCALING) \
    row(DXGI_SWAP_CHAIN_FULLSCREEN_DESC, Windowed, BOOL) row(DXGI_GAMMA_CONTROL, Scale, DXGI_RGB) row(DXGI_GAMMA_CONTROL, Offset, DXGI_RGB) \
    row(DXGI_GAMMA_CONTROL, GammaCurve, DXGI_RGB [1025]) row(DXGI_GAMMA_CONTROL_CAPABILITIES, ScaleAndOffsetSupported, BOOL) \
    row(DXGI_GAMMA_CONTROL_CAPABILITIES, MaxConvertedValue, float) row(DXGI_GAMMA_CONTROL_CAPABILITIES, MinConvertedValue, float) \
    row(DXGI_GAMMA_CONTROL_CAPABILITIES, NumGammaControlPoints, uint32_t) row(DXGI_GAMMA_CONTROL_CAPABILITIES, ControlPointPositions, float [1025]) \
    row(DXGI_JPEG_AC_HUFFMAN_TABLE, CodeCounts, uint8_t [16]) row(DXGI_JPEG_AC_HUFFMAN_TABLE, CodeValues, uint8_t [162]) \
    row(DXGI_JPEG_DC_HUFFMAN_TABLE, CodeCounts, uint8_t [12]) row(DXGI_JPEG_DC_HUFFMAN_TABLE, CodeValues, uint8_t [12]) \
    row(DXGI_JPEG_QUANTIZATION_TABLE, Elements, uint8_t [64]) row(DXGI_MODE_DESC, Width, uint32_t) row(DXGI_MODE_DESC, Height, uint32_t) \
    row(DXGI_MODE_DESC, RefreshRate, DXGI_RATIONAL) row(DXGI_MODE_DESC, Format, DXGI_FORMAT) \
    row(DXGI_MODE_DESC, ScanlineOrdering, DXGI_MODE_SCANLINE_ORDER) row(DXGI_MODE_DESC, Scaling, DXGI_MODE_SCALING) \
    row(DXGI_RATIONAL, Numerator, uint32_t) row(DXGI_RATIONAL, Denominator, uint32_t) row(DXGI_RGB, Red, float) row(DXGI_RGB, Green, float) \
    row(DXGI_RGB, Blue, float) row(DXGI_SAMPLE_DESC, Count, uint32_t) row(DXGI_SAMPLE_DESC, Quality, uint32_t) \

#define LENGTHS_DIRECTX_GRAPHICS_INFRASTRUCTURE(row) \
    row("DXGI_ADAPTER_DESC1::Description", DXGI_ADAPTER_DESC1, Description, uint16_t) \
    row("DXGI_ADAPTER_DESC2::Description", DXGI_ADAPTER_DESC2, Description, uint16_t) \
    row("DXGI_ADAPTER_DESC3::Description", DXGI_ADAPTER_DESC3, Description, uint16_t) \
    row("DXGI_ADAPTER_DESC::Description", DXGI_ADAPTER_DESC, Description, uint16_t) \
    row("DXGI_DISPLAY_COLOR_SPACE::PrimaryCoordinates", DXGI_DISPLAY_COLOR_SPACE, PrimaryCoordinates, float) \
    row("DXGI_DISPLAY_COLOR_SPACE::WhitePoints", DXGI_DISPLAY_COLOR_SPACE, WhitePoints, float) \
    row("DXGI_GAMMA_CONTROL_CAPABILITIES::ControlPointPositions", DXGI_GAMMA_CONTROL_CAPABILITIES, ControlPointPositions, float) \
    row("DXGI_GAMMA_CONTROL::GammaCurve", DXGI_GAMMA_CONTROL, GammaCurve, DXGI_RGB) \
    row("DXGI_HDR_METADATA_HDR10PLUS::Data", DXGI_HDR_METADATA_HDR10PLUS, Data, uint8_t) \
    row("DXGI_HDR_METADATA_HDR10::BluePrimary", DXGI_HDR_METADATA_HDR10, BluePrimary, uint16_t) \
    row("DXGI_HDR_METADATA_HDR10::GreenPrimary", DXGI_HDR_METADATA_HDR10, GreenPrimary, uint16_t) \
    row("DXGI_HDR_METADATA_HDR10::RedPrimary", DXGI_HDR_METADATA_HDR10, RedPrimary, uint16_t) \
    row("DXGI_HDR_METADATA_HDR10::WhitePoint", DXGI_HDR_METADATA_HDR10, WhitePoint, uint16_t) \
    row("DXGI_JPEG_AC_HUFFMAN_TABLE::CodeCounts", DXGI_JPEG_AC_HUFFMAN_TABLE, CodeCounts, uint8_t) \
    row("DXGI_JPEG_AC_HUFFMAN_TABLE::CodeValues", DXGI_JPEG_AC_HUFFMAN_TABLE, CodeValues, uint8_t) \
    row("DXGI_JPEG_DC_HUFFMAN_TABLE::CodeCounts", DXGI_JPEG_DC_HUFFMAN_TABLE, CodeCounts, uint8_t) \
    row("DXGI_JPEG_DC_HUFFMAN_TABLE::CodeValues", DXGI_JPEG_DC_HUFFMAN_TABLE, CodeValues, uint8_t) \
    row("DXGI_JPEG_QUANTIZATION_TABLE::Elements", DXGI_JPEG_QUANTIZATION_TABLE, Elements, uint8_t) \
    row("DXGI_OUTPUT_DESC1::BluePrimary", DXGI_OUTPUT_DESC1, BluePrimary, float) \
    row("DXGI_OUTPUT_DESC1::DeviceName", DXGI_OUTPUT_DESC1, DeviceName, uint16_t) \
    row("DXGI_OUTPUT_DESC1::GreenPrimary", DXGI_OUTPUT_DESC1, GreenPrimary, float) \
    row("DXGI_OUTPUT_DESC1::RedPrimary", DXGI_OUTPUT_DESC1, RedPrimary, float) \
    row("DXGI_OUTPUT_DESC1::WhitePoint", DXGI_OUTPUT_DESC1, WhitePoint, float) \
    row("DXGI_OUTPUT_DESC::DeviceName", DXGI_OUTPUT_DESC, DeviceName, uint16_t) \

#define IDS_DIRECTX_GRAPHICS_INFRASTRUCTURE(row) \
    row(DXGI_DEBUG_ALL) row(DXGI_DEBUG_APP) row(DXGI_DEBUG_DX) row(DXGI_DEBUG_DXGI) row(IID_IDXGIAdapter) row(IID_IDXGIAdapter1) \
    row(IID_IDXGIAdapter2) row(IID_IDXGIAdapter3) row(IID_IDXGIAdapter4) row(IID_IDXGIDebug) row(IID_IDXGIDebug1) row(IID_IDXGIDecodeSwapChain) \
    row(IID_IDXGIDevice) row(IID_IDXGIDevice1) row(IID_IDXGIDevice2) row(IID_IDXGIDevice3) row(IID_IDXGIDevice4) row(IID_IDXGIDeviceSubObject) \
    row(IID_IDXGIDisplayControl) row(IID_IDXGIFactory) row(IID_IDXGIFactory1) row(IID_IDXGIFactory2) row(IID_IDXGIFactory3) row(IID_IDXGIFactory4) \
    row(IID_IDXGIFactory5) row(IID_IDXGIFactory6) row(IID_IDXGIFactory7) row(IID_IDXGIFactoryMedia) row(IID_IDXGIInfoQueue) row(IID_IDXGIKeyedMutex) \
    row(IID_IDXGIObject) row(IID_IDXGIOutput) row(IID_IDXGIOutput1) row(IID_IDXGIOutput2) row(IID_IDXGIOutput3) row(IID_IDXGIOutput4) \
    row(IID_IDXGIOutput5) row(IID_IDXGIOutput6) row(IID_IDXGIOutputDuplication) row(IID_IDXGIResource) row(IID_IDXGIResource1) row(IID_IDXGISurface) \
    row(IID_IDXGISurface1) row(IID_IDXGISurface2) row(IID_IDXGISwapChain) row(IID_IDXGISwapChain1) row(IID_IDXGISwapChain2) row(IID_IDXGISwapChain3) \
    row(IID_IDXGISwapChain4) row(IID_IDXGISwapChainMedia) row(IID_IDXGraphicsAnalysis) \

#define CONSTANTS_DIRECTX_GRAPHICS_INFRASTRUCTURE(row) \
    row(DXGI_ADAPTER_FLAG_NONE) row(DXGI_ADAPTER_FLAG_REMOTE) row(DXGI_ADAPTER_FLAG_SOFTWARE) row(DXGI_ADAPTER_FLAG3_NONE) \
    row(DXGI_ADAPTER_FLAG3_REMOTE) row(DXGI_ADAPTER_FLAG3_SOFTWARE) row(DXGI_ADAPTER_FLAG3_ACG_COMPATIBLE) \
    row(DXGI_ADAPTER_FLAG3_SUPPORT_MONITORED_FENCES) row(DXGI_ADAPTER_FLAG3_SUPPORT_NON_MONITORED_FENCES) \
    row(DXGI_ADAPTER_FLAG3_KEYED_MUTEX_CONFORMANCE) row(DXGI_COMPUTE_PREEMPTION_DMA_BUFFER_BOUNDARY) row(DXGI_COMPUTE_PREEMPTION_DISPATCH_BOUNDARY) \
    row(DXGI_COMPUTE_PREEMPTION_THREAD_GROUP_BOUNDARY) row(DXGI_COMPUTE_PREEMPTION_THREAD_BOUNDARY) row(DXGI_COMPUTE_PREEMPTION_INSTRUCTION_BOUNDARY) \
    row(DXGI_CREATE_FACTORY_DEBUG) row(DXGI_DEBUG_RLO_SUMMARY) row(DXGI_DEBUG_RLO_DETAIL) row(DXGI_DEBUG_RLO_IGNORE_INTERNAL) row(DXGI_DEBUG_RLO_ALL) \
    row(DXGI_ENUM_MODES_INTERLACED) row(DXGI_ENUM_MODES_SCALING) row(DXGI_ENUM_MODES_STEREO) row(DXGI_ENUM_MODES_DISABLED_STEREO) \
    row(DXGI_FEATURE_PRESENT_ALLOW_TEARING) row(DXGI_FRAME_PRESENTATION_MODE_COMPOSED) row(DXGI_FRAME_PRESENTATION_MODE_OVERLAY) \
    row(DXGI_FRAME_PRESENTATION_MODE_NONE) row(DXGI_FRAME_PRESENTATION_MODE_COMPOSITION_FAILURE) row(DXGI_GPU_PREFERENCE_UNSPECIFIED) \
    row(DXGI_GPU_PREFERENCE_MINIMUM_POWER) row(DXGI_GPU_PREFERENCE_HIGH_PERFORMANCE) row(DXGI_GRAPHICS_PREEMPTION_DMA_BUFFER_BOUNDARY) \
    row(DXGI_GRAPHICS_PREEMPTION_PRIMITIVE_BOUNDARY) row(DXGI_GRAPHICS_PREEMPTION_TRIANGLE_BOUNDARY) row(DXGI_GRAPHICS_PREEMPTION_PIXEL_BOUNDARY) \
    row(DXGI_GRAPHICS_PREEMPTION_INSTRUCTION_BOUNDARY) row(DXGI_HARDWARE_COMPOSITION_SUPPORT_FLAG_FULLSCREEN) \
    row(DXGI_HARDWARE_COMPOSITION_SUPPORT_FLAG_WINDOWED) row(DXGI_HARDWARE_COMPOSITION_SUPPORT_FLAG_CURSOR_STRETCHED) row(DXGI_HDR_METADATA_TYPE_NONE) \
    row(DXGI_HDR_METADATA_TYPE_HDR10) row(DXGI_HDR_METADATA_TYPE_HDR10PLUS) row(DXGI_INFO_QUEUE_MESSAGE_CATEGORY_UNKNOWN) \
    row(DXGI_INFO_QUEUE_MESSAGE_CATEGORY_MISCELLANEOUS) row(DXGI_INFO_QUEUE_MESSAGE_CATEGORY_INITIALIZATION) \
    row(DXGI_INFO_QUEUE_MESSAGE_CATEGORY_CLEANUP) row(DXGI_INFO_QUEUE_MESSAGE_CATEGORY_COMPILATION) \
    row(DXGI_INFO_QUEUE_MESSAGE_CATEGORY_STATE_CREATION) row(DXGI_INFO_QUEUE_MESSAGE_CATEGORY_STATE_SETTING) \
    row(DXGI_INFO_QUEUE_MESSAGE_CATEGORY_STATE_GETTING) row(DXGI_INFO_QUEUE_MESSAGE_CATEGORY_RESOURCE_MANIPULATION) \
    row(DXGI_INFO_QUEUE_MESSAGE_CATEGORY_EXECUTION) row(DXGI_INFO_QUEUE_MESSAGE_CATEGORY_SHADER) row(DXGI_INFO_QUEUE_MESSAGE_SEVERITY_CORRUPTION) \
    row(DXGI_INFO_QUEUE_MESSAGE_SEVERITY_ERROR) row(DXGI_INFO_QUEUE_MESSAGE_SEVERITY_WARNING) row(DXGI_INFO_QUEUE_MESSAGE_SEVERITY_INFO) \
    row(DXGI_INFO_QUEUE_MESSAGE_SEVERITY_MESSAGE) row(DXGI_MAP_READ) row(DXGI_MAP_WRITE) row(DXGI_MAP_DISCARD) row(DXGI_MEMORY_SEGMENT_GROUP_LOCAL) \
    row(DXGI_MEMORY_SEGMENT_GROUP_NON_LOCAL) row(DXGI_MULTIPLANE_OVERLAY_YCbCr_FLAG_NOMINAL_RANGE) row(DXGI_MULTIPLANE_OVERLAY_YCbCr_FLAG_BT709) \
    row(DXGI_MULTIPLANE_OVERLAY_YCbCr_FLAG_xvYCC) row(DXGI_MWA_NO_WINDOW_CHANGES) row(DXGI_MWA_NO_ALT_ENTER) row(DXGI_MWA_NO_PRINT_SCREEN) \
    row(DXGI_MWA_VALID) row(DXGI_MSG_IDXGISwapChain_CreationOrResizeBuffers_InvalidOutputWindow) \
    row(DXGI_MSG_IDXGISwapChain_CreationOrResizeBuffers_BufferWidthInferred) row(DXGI_MSG_IDXGISwapChain_CreationOrResizeBuffers_BufferHeightInferred) \
    row(DXGI_MSG_IDXGISwapChain_CreationOrResizeBuffers_NoScanoutFlagChanged) row(DXGI_MSG_IDXGISwapChain_Creation_MaxBufferCountExceeded) \
    row(DXGI_MSG_IDXGISwapChain_Creation_TooFewBuffers) row(DXGI_MSG_IDXGISwapChain_Creation_NoOutputWindow) \
    row(DXGI_MSG_IDXGISwapChain_Destruction_OtherMethodsCalled) row(DXGI_MSG_IDXGISwapChain_GetDesc_pDescIsNULL) \
    row(DXGI_MSG_IDXGISwapChain_GetBuffer_ppSurfaceIsNULL) row(DXGI_MSG_IDXGISwapChain_GetBuffer_NoAllocatedBuffers) \
    row(DXGI_MSG_IDXGISwapChain_GetBuffer_iBufferMustBeZero) row(DXGI_MSG_IDXGISwapChain_GetBuffer_iBufferOOB) \
    row(DXGI_MSG_IDXGISwapChain_GetContainingOutput_ppOutputIsNULL) row(DXGI_MSG_IDXGISwapChain_Present_SyncIntervalOOB) \
    row(DXGI_MSG_IDXGISwapChain_Present_InvalidNonPreRotatedFlag) row(DXGI_MSG_IDXGISwapChain_Present_NoAllocatedBuffers) \
    row(DXGI_MSG_IDXGISwapChain_Present_GetDXGIAdapterFailed) row(DXGI_MSG_IDXGISwapChain_ResizeBuffers_BufferCountOOB) \
    row(DXGI_MSG_IDXGISwapChain_ResizeBuffers_UnreleasedReferences) row(DXGI_MSG_IDXGISwapChain_ResizeBuffers_InvalidSwapChainFlag) \
    row(DXGI_MSG_IDXGISwapChain_ResizeBuffers_InvalidNonPreRotatedFlag) row(DXGI_MSG_IDXGISwapChain_ResizeTarget_RefreshRateDivideByZero) \
    row(DXGI_MSG_IDXGISwapChain_SetFullscreenState_InvalidTarget) row(DXGI_MSG_IDXGISwapChain_GetFrameStatistics_pStatsIsNULL) \
    row(DXGI_MSG_IDXGISwapChain_GetLastPresentCount_pLastPresentCountIsNULL) row(DXGI_MSG_IDXGISwapChain_SetFullscreenState_RemoteNotSupported) \
    row(DXGI_MSG_IDXGIOutput_TakeOwnership_FailedToAcquireFullscreenMutex) row(DXGI_MSG_IDXGIFactory_CreateSoftwareAdapter_ppAdapterInterfaceIsNULL) \
    row(DXGI_MSG_IDXGIFactory_EnumAdapters_ppAdapterInterfaceIsNULL) row(DXGI_MSG_IDXGIFactory_CreateSwapChain_ppSwapChainIsNULL) \
    row(DXGI_MSG_IDXGIFactory_CreateSwapChain_pDescIsNULL) row(DXGI_MSG_IDXGIFactory_CreateSwapChain_UnknownSwapEffect) \
    row(DXGI_MSG_IDXGIFactory_CreateSwapChain_InvalidFlags) row(DXGI_MSG_IDXGIFactory_CreateSwapChain_NonPreRotatedFlagAndWindowed) \
    row(DXGI_MSG_IDXGIFactory_CreateSwapChain_NullDeviceInterface) row(DXGI_MSG_IDXGIFactory_GetWindowAssociation_phWndIsNULL) \
    row(DXGI_MSG_IDXGIFactory_MakeWindowAssociation_InvalidFlags) row(DXGI_MSG_IDXGISurface_Map_InvalidSurface) \
    row(DXGI_MSG_IDXGISurface_Map_FlagsSetToZero) row(DXGI_MSG_IDXGISurface_Map_DiscardAndReadFlagSet) \
    row(DXGI_MSG_IDXGISurface_Map_DiscardButNotWriteFlagSet) row(DXGI_MSG_IDXGISurface_Map_NoCPUAccess) \
    row(DXGI_MSG_IDXGISurface_Map_ReadFlagSetButCPUAccessIsDynamic) row(DXGI_MSG_IDXGISurface_Map_DiscardFlagSetButCPUAccessIsNotDynamic) \
    row(DXGI_MSG_IDXGIOutput_GetDisplayModeList_pNumModesIsNULL) row(DXGI_MSG_IDXGIOutput_FindClosestMatchingMode_ModeHasInvalidWidthOrHeight) \
    row(DXGI_MSG_IDXGIOutput_GetCammaControlCapabilities_NoOwnerDevice) row(DXGI_MSG_IDXGIOutput_TakeOwnership_pDeviceIsNULL) \
    row(DXGI_MSG_IDXGIOutput_GetDisplaySurfaceData_NoOwnerDevice) row(DXGI_MSG_IDXGIOutput_GetDisplaySurfaceData_pDestinationIsNULL) \
    row(DXGI_MSG_IDXGIOutput_GetDisplaySurfaceData_MapOfDestinationFailed) row(DXGI_MSG_IDXGIOutput_GetFrameStatistics_NoOwnerDevice) \
    row(DXGI_MSG_IDXGIOutput_GetFrameStatistics_pStatsIsNULL) row(DXGI_MSG_IDXGIOutput_SetGammaControl_NoOwnerDevice) \
    row(DXGI_MSG_IDXGIOutput_GetGammaControl_NoOwnerDevice) row(DXGI_MSG_IDXGIOutput_GetGammaControl_NoGammaControls) \
    row(DXGI_MSG_IDXGIOutput_SetDisplaySurface_IDXGIResourceNotSupportedBypPrimary) row(DXGI_MSG_IDXGIOutput_SetDisplaySurface_pPrimaryIsInvalid) \
    row(DXGI_MSG_IDXGIOutput_SetDisplaySurface_NoOwnerDevice) row(DXGI_MSG_IDXGIOutput_TakeOwnership_RemoteDeviceNotSupported) \
    row(DXGI_MSG_IDXGIOutput_GetDisplayModeList_RemoteDeviceNotSupported) row(DXGI_MSG_IDXGIOutput_FindClosestMatchingMode_RemoteDeviceNotSupported) \
    row(DXGI_MSG_IDXGIDevice_CreateSurface_InvalidParametersWithpSharedResource) row(DXGI_MSG_IDXGIObject_GetPrivateData_puiDataSizeIsNULL) \
    row(DXGI_MSG_IDXGISwapChain_Creation_InvalidOutputWindow) row(DXGI_MSG_IDXGISwapChain_Release_SwapChainIsFullscreen) \
    row(DXGI_MSG_IDXGIOutput_GetDisplaySurfaceData_InvalidTargetSurfaceFormat) row(DXGI_MSG_IDXGIFactory_CreateSoftwareAdapter_ModuleIsNULL) \
    row(DXGI_MSG_IDXGIOutput_FindClosestMatchingMode_IDXGIDeviceNotSupportedBypConcernedDevice) \
    row(DXGI_MSG_IDXGIOutput_FindClosestMatchingMode_pModeToMatchOrpClosestMatchIsNULL) \
    row(DXGI_MSG_IDXGIOutput_FindClosestMatchingMode_ModeHasRefreshRateDenominatorZero) \
    row(DXGI_MSG_IDXGIOutput_FindClosestMatchingMode_UnknownFormatIsInvalidForConfiguration) \
    row(DXGI_MSG_IDXGIOutput_FindClosestMatchingMode_InvalidDisplayModeScanlineOrdering) \
    row(DXGI_MSG_IDXGIOutput_FindClosestMatchingMode_InvalidDisplayModeScaling) \
    row(DXGI_MSG_IDXGIOutput_FindClosestMatchingMode_InvalidDisplayModeFormatAndDeviceCombination) \
    row(DXGI_MSG_IDXGIFactory_Creation_CalledFromDllMain) row(DXGI_MSG_IDXGISwapChain_SetFullscreenState_OutputNotOwnedBySwapChainDevice) \
    row(DXGI_MSG_IDXGISwapChain_Creation_InvalidWindowStyle) row(DXGI_MSG_IDXGISwapChain_GetFrameStatistics_UnsupportedStatistics) \
    row(DXGI_MSG_IDXGISwapChain_GetContainingOutput_SwapchainAdapterDoesNotControlOutput) row(DXGI_MSG_IDXGIOutput_SetOrGetGammaControl_pArrayIsNULL) \
    row(DXGI_MSG_IDXGISwapChain_SetFullscreenState_FullscreenInvalidForChildWindows) row(DXGI_MSG_IDXGIFactory_Release_CalledFromDllMain) \
    row(DXGI_MSG_IDXGISwapChain_Present_UnreleasedHDC) row(DXGI_MSG_IDXGISwapChain_ResizeBuffers_NonPreRotatedAndGDICompatibleFlags) \
    row(DXGI_MSG_IDXGIFactory_CreateSwapChain_NonPreRotatedAndGDICompatibleFlags) row(DXGI_MSG_IDXGISurface1_GetDC_pHdcIsNULL) \
    row(DXGI_MSG_IDXGISurface1_GetDC_SurfaceNotTexture2D) row(DXGI_MSG_IDXGISurface1_GetDC_GDICompatibleFlagNotSet) \
    row(DXGI_MSG_IDXGISurface1_GetDC_UnreleasedHDC) row(DXGI_MSG_IDXGISurface_Map_NoCPUAccess2) row(DXGI_MSG_IDXGISurface1_ReleaseDC_GetDCNotCalled) \
    row(DXGI_MSG_IDXGISurface1_ReleaseDC_InvalidRectangleDimensions) row(DXGI_MSG_IDXGIOutput_TakeOwnership_RemoteOutputNotSupported) \
    row(DXGI_MSG_IDXGIOutput_FindClosestMatchingMode_RemoteOutputNotSupported) row(DXGI_MSG_IDXGIOutput_GetDisplayModeList_RemoteOutputNotSupported) \
    row(DXGI_MSG_IDXGIFactory_CreateSwapChain_pDeviceHasMismatchedDXGIFactory) row(DXGI_MSG_IDXGISwapChain_Present_NonOptimalFSConfiguration) \
    row(DXGI_MSG_IDXGIFactory_CreateSwapChain_FlipSequentialNotSupportedOnD3D10) \
    row(DXGI_MSG_IDXGIFactory_CreateSwapChain_BufferCountOOBForFlipSequential) \
    row(DXGI_MSG_IDXGIFactory_CreateSwapChain_InvalidFormatForFlipSequential) \
    row(DXGI_MSG_IDXGIFactory_CreateSwapChain_MultiSamplingNotSupportedForFlipSequential) \
    row(DXGI_MSG_IDXGISwapChain_ResizeBuffers_BufferCountOOBForFlipSequential) \
    row(DXGI_MSG_IDXGISwapChain_ResizeBuffers_InvalidFormatForFlipSequential) \
    row(DXGI_MSG_IDXGISwapChain_Present_PartialPresentationBeforeStandardPresentation) \
    row(DXGI_MSG_IDXGISwapChain_Present_FullscreenPartialPresentIsInvalid) row(DXGI_MSG_IDXGISwapChain_Present_InvalidPresentTestOrDoNotSequenceFlag) \
    row(DXGI_MSG_IDXGISwapChain_Present_ScrollInfoWithNoDirtyRectsSpecified) row(DXGI_MSG_IDXGISwapChain_Present_EmptyScrollRect) \
    row(DXGI_MSG_IDXGISwapChain_Present_ScrollRectOutOfBackbufferBounds) \
    row(DXGI_MSG_IDXGISwapChain_Present_ScrollRectOutOfBackbufferBoundsWithOffset) row(DXGI_MSG_IDXGISwapChain_Present_EmptyDirtyRect) \
    row(DXGI_MSG_IDXGISwapChain_Present_DirtyRectOutOfBackbufferBounds) row(DXGI_MSG_IDXGIFactory_CreateSwapChain_UnsupportedBufferUsageFlags) \
    row(DXGI_MSG_IDXGISwapChain_Present_DoNotSequenceFlagSetButPreviousBufferIsUndefined) row(DXGI_MSG_IDXGISwapChain_Present_UnsupportedFlags) \
    row(DXGI_MSG_IDXGISwapChain_Present_FlipModelChainMustResizeOrCreateOnFSTransition) \
    row(DXGI_MSG_IDXGIFactory_CreateSwapChain_pRestrictToOutputFromOtherIDXGIFactory) \
    row(DXGI_MSG_IDXGIFactory_CreateSwapChain_RestrictOutputNotSupportedOnAdapter) \
    row(DXGI_MSG_IDXGISwapChain_Present_RestrictToOutputFlagSetButInvalidpRestrictToOutput) \
    row(DXGI_MSG_IDXGISwapChain_Present_RestrictToOutputFlagdWithFullscreen) row(DXGI_MSG_IDXGISwapChain_Present_RestrictOutputFlagWithStaleSwapChain) \
    row(DXGI_MSG_IDXGISwapChain_Present_OtherFlagsCausingInvalidPresentTestFlag) row(DXGI_MSG_IDXGIFactory_CreateSwapChain_UnavailableInSession0) \
    row(DXGI_MSG_IDXGIFactory_MakeWindowAssociation_UnavailableInSession0) row(DXGI_MSG_IDXGIFactory_GetWindowAssociation_UnavailableInSession0) \
    row(DXGI_MSG_IDXGIAdapter_EnumOutputs_UnavailableInSession0) row(DXGI_MSG_IDXGISwapChain_CreationOrSetFullscreenState_StereoDisabled) \
    row(DXGI_MSG_IDXGIFactory2_UnregisterStatus_CookieNotFound) row(DXGI_MSG_IDXGISwapChain_Present_ProtectedContentInWindowedModeWithoutFSOrOverlay) \
    row(DXGI_MSG_IDXGISwapChain_Present_ProtectedContentInWindowedModeWithoutFlipSequential) \
    row(DXGI_MSG_IDXGISwapChain_Present_ProtectedContentWithRDPDriver) \
    row(DXGI_MSG_IDXGISwapChain_Present_ProtectedContentInWindowedModeWithDWMOffOrInvalidDisplayAffinity) \
    row(DXGI_MSG_IDXGIFactory_CreateSwapChainForComposition_WidthOrHeightIsZero) \
    row(DXGI_MSG_IDXGIFactory_CreateSwapChainForComposition_OnlyFlipSequentialSupported) \
    row(DXGI_MSG_IDXGIFactory_CreateSwapChainForComposition_UnsupportedOnAdapter) \
    row(DXGI_MSG_IDXGIFactory_CreateSwapChainForComposition_UnsupportedOnWindows7) \
    row(DXGI_MSG_IDXGISwapChain_SetFullscreenState_FSTransitionWithCompositionSwapChain) \
    row(DXGI_MSG_IDXGISwapChain_ResizeTarget_InvalidWithCompositionSwapChain) row(DXGI_MSG_IDXGISwapChain_ResizeBuffers_WidthOrHeightIsZero) \
    row(DXGI_MSG_IDXGIFactory_CreateSwapChain_ScalingNoneIsFlipModelOnly) row(DXGI_MSG_IDXGIFactory_CreateSwapChain_ScalingUnrecognized) \
    row(DXGI_MSG_IDXGIFactory_CreateSwapChain_DisplayOnlyFullscreenUnsupported) row(DXGI_MSG_IDXGIFactory_CreateSwapChain_DisplayOnlyUnsupported) \
    row(DXGI_MSG_IDXGISwapChain_Present_RestartIsFullscreenOnly) \
    row(DXGI_MSG_IDXGISwapChain_Present_ProtectedWindowlessPresentationRequiresDisplayOnly) \
    row(DXGI_MSG_IDXGISwapChain_SetFullscreenState_DisplayOnlyUnsupported) row(DXGI_MSG_IDXGISwapChain1_SetBackgroundColor_OutOfRange) \
    row(DXGI_MSG_IDXGISwapChain_ResizeBuffers_DisplayOnlyFullscreenUnsupported) row(DXGI_MSG_IDXGISwapChain_ResizeBuffers_DisplayOnlyUnsupported) \
    row(DXGI_MSG_IDXGISwapchain_Present_ScrollUnsupported) row(DXGI_MSG_IDXGISwapChain1_SetRotation_UnsupportedOS) \
    row(DXGI_MSG_IDXGISwapChain1_GetRotation_UnsupportedOS) row(DXGI_MSG_IDXGISwapchain_Present_FullscreenRotation) \
    row(DXGI_MSG_IDXGISwapChain_Present_PartialPresentationWithMSAABuffers) row(DXGI_MSG_IDXGISwapChain1_SetRotation_FlipSequentialRequired) \
    row(DXGI_MSG_IDXGISwapChain1_SetRotation_InvalidRotation) row(DXGI_MSG_IDXGISwapChain1_GetRotation_FlipSequentialRequired) \
    row(DXGI_MSG_IDXGISwapChain_GetHwnd_WrongType) row(DXGI_MSG_IDXGISwapChain_GetCompositionSurface_WrongType) \
    row(DXGI_MSG_IDXGISwapChain_GetCoreWindow_WrongType) row(DXGI_MSG_IDXGISwapChain_GetFullscreenDesc_NonHwnd) \
    row(DXGI_MSG_IDXGISwapChain_SetFullscreenState_CoreWindow) row(DXGI_MSG_IDXGIFactory2_CreateSwapChainForCoreWindow_UnsupportedOnWindows7) \
    row(DXGI_MSG_IDXGIFactory2_CreateSwapChainForCoreWindow_pWindowIsNULL) row(DXGI_MSG_IDXGIFactory_CreateSwapChain_FSUnsupportedForModernApps) \
    row(DXGI_MSG_IDXGIFactory_MakeWindowAssociation_ModernApp) row(DXGI_MSG_IDXGISwapChain_ResizeTarget_ModernApp) \
    row(DXGI_MSG_IDXGISwapChain_ResizeTarget_pNewTargetParametersIsNULL) row(DXGI_MSG_IDXGIOutput_SetDisplaySurface_ModernApp) \
    row(DXGI_MSG_IDXGIOutput_TakeOwnership_ModernApp) row(DXGI_MSG_IDXGIFactory2_CreateSwapChainForCoreWindow_pWindowIsInvalid) \
    row(DXGI_MSG_IDXGIFactory2_CreateSwapChainForCompositionSurface_InvalidHandle) row(DXGI_MSG_IDXGISurface1_GetDC_ModernApp) \
    row(DXGI_MSG_IDXGIFactory_CreateSwapChain_ScalingNoneRequiresWindows8OrNewer) row(DXGI_MSG_IDXGISwapChain_Present_TemporaryMonoAndPreferRight) \
    row(DXGI_MSG_IDXGISwapChain_Present_TemporaryMonoOrPreferRightWithDoNotSequence) \
    row(DXGI_MSG_IDXGISwapChain_Present_TemporaryMonoOrPreferRightWithoutStereo) row(DXGI_MSG_IDXGISwapChain_Present_TemporaryMonoUnsupported) \
    row(DXGI_MSG_IDXGIOutput_GetDisplaySurfaceData_ArraySizeMismatch) row(DXGI_MSG_IDXGISwapChain_Present_PartialPresentationWithSwapEffectDiscard) \
    row(DXGI_MSG_IDXGIFactory_CreateSwapChain_AlphaUnrecognized) row(DXGI_MSG_IDXGIFactory_CreateSwapChain_AlphaIsWindowlessOnly) \
    row(DXGI_MSG_IDXGIFactory_CreateSwapChain_AlphaIsFlipModelOnly) row(DXGI_MSG_IDXGIFactory_CreateSwapChain_RestrictToOutputAdapterMismatch) \
    row(DXGI_MSG_IDXGIFactory_CreateSwapChain_DisplayOnlyOnLegacy) row(DXGI_MSG_IDXGISwapChain_ResizeBuffers_DisplayOnlyOnLegacy) \
    row(DXGI_MSG_IDXGIResource1_CreateSubresourceSurface_InvalidIndex) row(DXGI_MSG_IDXGIFactory_CreateSwapChainForComposition_InvalidScaling) \
    row(DXGI_MSG_IDXGIFactory_CreateSwapChainForCoreWindow_InvalidSwapEffect) row(DXGI_MSG_IDXGIResource1_CreateSharedHandle_UnsupportedOS) \
    row(DXGI_MSG_IDXGIFactory2_RegisterOcclusionStatusWindow_UnsupportedOS) row(DXGI_MSG_IDXGIFactory2_RegisterOcclusionStatusEvent_UnsupportedOS) \
    row(DXGI_MSG_IDXGIOutput1_DuplicateOutput_UnsupportedOS) row(DXGI_MSG_IDXGIDisplayControl_IsStereoEnabled_UnsupportedOS) \
    row(DXGI_MSG_IDXGIFactory_CreateSwapChainForComposition_InvalidAlphaMode) row(DXGI_MSG_IDXGIFactory_GetSharedResourceAdapterLuid_InvalidResource) \
    row(DXGI_MSG_IDXGIFactory_GetSharedResourceAdapterLuid_InvalidLUID) row(DXGI_MSG_IDXGIFactory_GetSharedResourceAdapterLuid_UnsupportedOS) \
    row(DXGI_MSG_IDXGIOutput1_GetDisplaySurfaceData1_2DOnly) row(DXGI_MSG_IDXGIOutput1_GetDisplaySurfaceData1_StagingOnly) \
    row(DXGI_MSG_IDXGIOutput1_GetDisplaySurfaceData1_NeedCPUAccessWrite) row(DXGI_MSG_IDXGIOutput1_GetDisplaySurfaceData1_NoShared) \
    row(DXGI_MSG_IDXGIOutput1_GetDisplaySurfaceData1_OnlyMipLevels1) row(DXGI_MSG_IDXGIOutput1_GetDisplaySurfaceData1_MappedOrOfferedResource) \
    row(DXGI_MSG_IDXGISwapChain_SetFullscreenState_FSUnsupportedForModernApps) row(DXGI_MSG_IDXGIFactory_CreateSwapChain_FailedToGoFSButNonPreRotated) \
    row(DXGI_MSG_IDXGIFactory_CreateSwapChainOrRegisterOcclusionStatus_BlitModelUsedWhileRegisteredForOcclusionStatusEvents) \
    row(DXGI_MSG_IDXGISwapChain_Present_BlitModelUsedWhileRegisteredForOcclusionStatusEvents) \
    row(DXGI_MSG_IDXGIFactory_CreateSwapChain_WaitableSwapChainsAreFlipModelOnly) \
    row(DXGI_MSG_IDXGIFactory_CreateSwapChain_WaitableSwapChainsAreNotFullscreen) row(DXGI_MSG_IDXGISwapChain_SetFullscreenState_Waitable) \
    row(DXGI_MSG_IDXGISwapChain_ResizeBuffers_CannotAddOrRemoveWaitableFlag) row(DXGI_MSG_IDXGISwapChain_GetFrameLatencyWaitableObject_OnlyWaitable) \
    row(DXGI_MSG_IDXGISwapChain_GetMaximumFrameLatency_OnlyWaitable) row(DXGI_MSG_IDXGISwapChain_GetMaximumFrameLatency_pMaxLatencyIsNULL) \
    row(DXGI_MSG_IDXGISwapChain_SetMaximumFrameLatency_OnlyWaitable) row(DXGI_MSG_IDXGISwapChain_SetMaximumFrameLatency_MaxLatencyIsOutOfBounds) \
    row(DXGI_MSG_IDXGIFactory_CreateSwapChain_ForegroundIsCoreWindowOnly) \
    row(DXGI_MSG_IDXGIFactory2_CreateSwapChainForCoreWindow_ForegroundUnsupportedOnAdapter) \
    row(DXGI_MSG_IDXGIFactory2_CreateSwapChainForCoreWindow_InvalidScaling) row(DXGI_MSG_IDXGIFactory2_CreateSwapChainForCoreWindow_InvalidAlphaMode) \
    row(DXGI_MSG_IDXGISwapChain_ResizeBuffers_CannotAddOrRemoveForegroundFlag) \
    row(DXGI_MSG_IDXGISwapChain_SetMatrixTransform_MatrixPointerCannotBeNull) \
    row(DXGI_MSG_IDXGISwapChain_SetMatrixTransform_RequiresCompositionSwapChain) row(DXGI_MSG_IDXGISwapChain_SetMatrixTransform_MatrixMustBeFinite) \
    row(DXGI_MSG_IDXGISwapChain_SetMatrixTransform_MatrixMustBeTranslateAndOrScale) \
    row(DXGI_MSG_IDXGISwapChain_GetMatrixTransform_MatrixPointerCannotBeNull) \
    row(DXGI_MSG_IDXGISwapChain_GetMatrixTransform_RequiresCompositionSwapChain) row(DXGI_MSG_DXGIGetDebugInterface1_NULL_ppDebug) \
    row(DXGI_MSG_DXGIGetDebugInterface1_InvalidFlags) row(DXGI_MSG_IDXGISwapChain_Present_Decode) row(DXGI_MSG_IDXGISwapChain_ResizeBuffers_Decode) \
    row(DXGI_MSG_IDXGISwapChain_SetSourceSize_FlipModel) row(DXGI_MSG_IDXGISwapChain_SetSourceSize_Decode) \
    row(DXGI_MSG_IDXGISwapChain_SetSourceSize_WidthHeight) row(DXGI_MSG_IDXGISwapChain_GetSourceSize_NullPointers) \
    row(DXGI_MSG_IDXGISwapChain_GetSourceSize_Decode) row(DXGI_MSG_IDXGIDecodeSwapChain_SetColorSpace_InvalidFlags) \
    row(DXGI_MSG_IDXGIDecodeSwapChain_SetSourceRect_InvalidRect) row(DXGI_MSG_IDXGIDecodeSwapChain_SetTargetRect_InvalidRect) \
    row(DXGI_MSG_IDXGIDecodeSwapChain_SetDestSize_InvalidSize) row(DXGI_MSG_IDXGIDecodeSwapChain_GetSourceRect_InvalidPointer) \
    row(DXGI_MSG_IDXGIDecodeSwapChain_GetTargetRect_InvalidPointer) row(DXGI_MSG_IDXGIDecodeSwapChain_GetDestSize_InvalidPointer) \
    row(DXGI_MSG_IDXGISwapChain_PresentBuffer_YUV) row(DXGI_MSG_IDXGISwapChain_SetSourceSize_YUV) row(DXGI_MSG_IDXGISwapChain_GetSourceSize_YUV) \
    row(DXGI_MSG_IDXGISwapChain_SetMatrixTransform_YUV) row(DXGI_MSG_IDXGISwapChain_GetMatrixTransform_YUV) \
    row(DXGI_MSG_IDXGISwapChain_Present_PartialPresentation_YUV) row(DXGI_MSG_IDXGISwapChain_ResizeBuffers_CannotAddOrRemoveFlag_YUV) \
    row(DXGI_MSG_IDXGISwapChain_ResizeBuffers_Alignment_YUV) row(DXGI_MSG_IDXGIFactory_CreateSwapChain_ShaderInputUnsupported_YUV) \
    row(DXGI_MSG_IDXGIOutput3_CheckOverlaySupport_NullPointers) \
    row(DXGI_MSG_IDXGIOutput3_CheckOverlaySupport_IDXGIDeviceNotSupportedBypConcernedDevice) \
    row(DXGI_MSG_IDXGIAdapter_EnumOutputs2_InvalidEnumOutputs2Flag) \
    row(DXGI_MSG_IDXGISwapChain_CreationOrSetFullscreenState_FSUnsupportedForFlipDiscard) \
    row(DXGI_MSG_IDXGIOutput4_CheckOverlayColorSpaceSupport_NullPointers) \
    row(DXGI_MSG_IDXGIOutput4_CheckOverlayColorSpaceSupport_IDXGIDeviceNotSupportedBypConcernedDevice) \
    row(DXGI_MSG_IDXGISwapChain3_CheckColorSpaceSupport_NullPointers) row(DXGI_MSG_IDXGISwapChain3_SetColorSpace1_InvalidColorSpace) \
    row(DXGI_MSG_IDXGIFactory_CreateSwapChain_InvalidHwProtect) row(DXGI_MSG_IDXGIFactory_CreateSwapChain_HwProtectUnsupported) \
    row(DXGI_MSG_IDXGISwapChain_ResizeBuffers_InvalidHwProtect) row(DXGI_MSG_IDXGISwapChain_ResizeBuffers_HwProtectUnsupported) \
    row(DXGI_MSG_IDXGISwapChain_ResizeBuffers1_D3D12Only) row(DXGI_MSG_IDXGISwapChain_ResizeBuffers1_FlipModel) \
    row(DXGI_MSG_IDXGISwapChain_ResizeBuffers1_NodeMaskAndQueueRequired) row(DXGI_MSG_IDXGISwapChain_CreateSwapChain_InvalidHwProtectGdiFlag) \
    row(DXGI_MSG_IDXGISwapChain_ResizeBuffers_InvalidHwProtectGdiFlag) row(DXGI_MSG_IDXGIFactory_CreateSwapChain_10BitFormatNotSupported) \
    row(DXGI_MSG_IDXGIFactory_CreateSwapChain_FlipSwapEffectRequired) row(DXGI_MSG_IDXGIFactory_CreateSwapChain_InvalidDevice) \
    row(DXGI_MSG_IDXGIOutput_TakeOwnership_Unsupported) row(DXGI_MSG_IDXGIFactory_CreateSwapChain_InvalidQueue) \
    row(DXGI_MSG_IDXGISwapChain3_ResizeBuffers1_InvalidQueue) row(DXGI_MSG_IDXGIFactory_CreateSwapChainForHwnd_InvalidScaling) \
    row(DXGI_MSG_IDXGISwapChain3_SetHDRMetaData_InvalidSize) row(DXGI_MSG_IDXGISwapChain3_SetHDRMetaData_InvalidPointer) \
    row(DXGI_MSG_IDXGISwapChain3_SetHDRMetaData_InvalidType) row(DXGI_MSG_IDXGISwapChain_Present_FullscreenAllowTearingIsInvalid) \
    row(DXGI_MSG_IDXGISwapChain_Present_AllowTearingRequiresPresentIntervalZero) row(DXGI_MSG_IDXGISwapChain_Present_AllowTearingRequiresCreationFlag) \
    row(DXGI_MSG_IDXGISwapChain_ResizeBuffers_CannotAddOrRemoveAllowTearingFlag) \
    row(DXGI_MSG_IDXGIFactory_CreateSwapChain_AllowTearingFlagIsFlipModelOnly) row(DXGI_MSG_IDXGIFactory_CheckFeatureSupport_InvalidFeature) \
    row(DXGI_MSG_IDXGIFactory_CheckFeatureSupport_InvalidSize) row(DXGI_MSG_IDXGIOutput6_CheckHardwareCompositionSupport_NullPointer) \
    row(DXGI_MSG_IDXGISwapChain_SetFullscreenState_PerMonitorDpiShimApplied) row(DXGI_MSG_IDXGIOutput_DuplicateOutput_PerMonitorDpiShimApplied) \
    row(DXGI_MSG_IDXGIOutput_DuplicateOutput1_PerMonitorDpiRequired) row(DXGI_MSG_IDXGIFactory7_UnregisterAdaptersChangedEvent_CookieNotFound) \
    row(DXGI_MSG_IDXGIFactory_CreateSwapChain_LegacyBltModelSwapEffect) row(DXGI_MSG_IDXGISwapChain4_SetHDRMetaData_MetadataUnchanged) \
    row(DXGI_MSG_IDXGISwapChain_Present_11On12_Released_Resource) row(DXGI_MSG_IDXGIFactory_CreateSwapChain_MultipleSwapchainRefToSurface_DeferredDtr) \
    row(DXGI_MSG_IDXGIFactory_MakeWindowAssociation_NoOpBehavior) row(DXGI_MSG_Phone_IDXGIFactory_CreateSwapChain_NotForegroundWindow) \
    row(DXGI_MSG_Phone_IDXGIFactory_CreateSwapChain_DISCARD_BufferCount) row(DXGI_MSG_Phone_IDXGISwapChain_SetFullscreenState_NotAvailable) \
    row(DXGI_MSG_Phone_IDXGISwapChain_ResizeBuffers_NotAvailable) row(DXGI_MSG_Phone_IDXGISwapChain_ResizeTarget_NotAvailable) \
    row(DXGI_MSG_Phone_IDXGISwapChain_Present_InvalidLayerIndex) row(DXGI_MSG_Phone_IDXGISwapChain_Present_MultipleLayerIndex) \
    row(DXGI_MSG_Phone_IDXGISwapChain_Present_InvalidLayerFlag) row(DXGI_MSG_Phone_IDXGISwapChain_Present_InvalidRotation) \
    row(DXGI_MSG_Phone_IDXGISwapChain_Present_InvalidBlend) row(DXGI_MSG_Phone_IDXGISwapChain_Present_InvalidResource) \
    row(DXGI_MSG_Phone_IDXGISwapChain_Present_InvalidMultiPlaneOverlayResource) row(DXGI_MSG_Phone_IDXGISwapChain_Present_InvalidIndexForPrimary) \
    row(DXGI_MSG_Phone_IDXGISwapChain_Present_InvalidIndexForOverlay) row(DXGI_MSG_Phone_IDXGISwapChain_Present_InvalidSubResourceIndex) \
    row(DXGI_MSG_Phone_IDXGISwapChain_Present_InvalidSourceRect) row(DXGI_MSG_Phone_IDXGISwapChain_Present_InvalidDestinationRect) \
    row(DXGI_MSG_Phone_IDXGISwapChain_Present_MultipleResource) row(DXGI_MSG_Phone_IDXGISwapChain_Present_NotSharedResource) \
    row(DXGI_MSG_Phone_IDXGISwapChain_Present_InvalidFlag) row(DXGI_MSG_Phone_IDXGISwapChain_Present_InvalidInterval) \
    row(DXGI_MSG_Phone_IDXGIFactory_CreateSwapChain_MSAA_NotSupported) \
    row(DXGI_MSG_Phone_IDXGIFactory_CreateSwapChain_ScalingAspectRatioStretch_Supported_ModernApp) \
    row(DXGI_MSG_Phone_IDXGISwapChain_GetFrameStatistics_NotAvailable_ModernApp) row(DXGI_MSG_Phone_IDXGISwapChain_Present_ReplaceInterval0With1) \
    row(DXGI_MSG_Phone_IDXGIFactory_CreateSwapChain_FailedRegisterWithCompositor) \
    row(DXGI_MSG_Phone_IDXGIFactory_CreateSwapChain_NotForegroundWindow_AtRendering) \
    row(DXGI_MSG_Phone_IDXGIFactory_CreateSwapChain_FLIP_SEQUENTIAL_BufferCount) \
    row(DXGI_MSG_Phone_IDXGIFactory_CreateSwapChain_FLIP_Modern_CoreWindow_Only) row(DXGI_MSG_Phone_IDXGISwapChain_Present1_RequiresOverlays) \
    row(DXGI_MSG_Phone_IDXGISwapChain_SetBackgroundColor_FlipSequentialRequired) \
    row(DXGI_MSG_Phone_IDXGISwapChain_GetBackgroundColor_FlipSequentialRequired) row(DXGI_OFFER_RESOURCE_FLAG_ALLOW_DECOMMIT) \
    row(DXGI_OFFER_RESOURCE_PRIORITY_LOW) row(DXGI_OFFER_RESOURCE_PRIORITY_NORMAL) row(DXGI_OFFER_RESOURCE_PRIORITY_HIGH) \
    row(DXGI_OUTDUPL_COMPOSITED_UI_CAPTURE_ONLY) row(DXGI_OUTDUPL_POINTER_SHAPE_TYPE_MONOCHROME) row(DXGI_OUTDUPL_POINTER_SHAPE_TYPE_COLOR) \
    row(DXGI_OUTDUPL_POINTER_SHAPE_TYPE_MASKED_COLOR) row(DXGI_OVERLAY_COLOR_SPACE_SUPPORT_FLAG_PRESENT) row(DXGI_OVERLAY_SUPPORT_FLAG_DIRECT) \
    row(DXGI_OVERLAY_SUPPORT_FLAG_SCALING) row(DXGI_PRESENT_TEST) row(DXGI_PRESENT_DO_NOT_SEQUENCE) row(DXGI_PRESENT_RESTART) \
    row(DXGI_PRESENT_DO_NOT_WAIT) row(DXGI_PRESENT_STEREO_PREFER_RIGHT) row(DXGI_PRESENT_STEREO_TEMPORARY_MONO) row(DXGI_PRESENT_RESTRICT_TO_OUTPUT) \
    row(DXGI_PRESENT_USE_DURATION) row(DXGI_PRESENT_ALLOW_TEARING) row(DXGI_RECLAIM_RESOURCE_RESULT_OK) row(DXGI_RECLAIM_RESOURCE_RESULT_DISCARDED) \
    row(DXGI_RECLAIM_RESOURCE_RESULT_NOT_COMMITTED) row(DXGI_RESIDENCY_FULLY_RESIDENT) row(DXGI_RESIDENCY_RESIDENT_IN_SHARED_MEMORY) \
    row(DXGI_RESIDENCY_EVICTED_TO_DISK) row(DXGI_RESOURCE_PRIORITY_MINIMUM) row(DXGI_RESOURCE_PRIORITY_LOW) row(DXGI_RESOURCE_PRIORITY_NORMAL) \
    row(DXGI_RESOURCE_PRIORITY_HIGH) row(DXGI_RESOURCE_PRIORITY_MAXIMUM) row(DXGI_SCALING_STRETCH) row(DXGI_SCALING_NONE) \
    row(DXGI_SCALING_ASPECT_RATIO_STRETCH) row(DXGI_SHARED_RESOURCE_READ) row(DXGI_SHARED_RESOURCE_WRITE) \
    row(DXGI_SWAP_CHAIN_COLOR_SPACE_SUPPORT_FLAG_PRESENT) row(DXGI_SWAP_CHAIN_COLOR_SPACE_SUPPORT_FLAG_OVERLAY_PRESENT) \
    row(DXGI_SWAP_CHAIN_FLAG_NONPREROTATED) row(DXGI_SWAP_CHAIN_FLAG_ALLOW_MODE_SWITCH) row(DXGI_SWAP_CHAIN_FLAG_GDI_COMPATIBLE) \
    row(DXGI_SWAP_CHAIN_FLAG_RESTRICTED_CONTENT) row(DXGI_SWAP_CHAIN_FLAG_RESTRICT_SHARED_RESOURCE_DRIVER) row(DXGI_SWAP_CHAIN_FLAG_DISPLAY_ONLY) \
    row(DXGI_SWAP_CHAIN_FLAG_FRAME_LATENCY_WAITABLE_OBJECT) row(DXGI_SWAP_CHAIN_FLAG_FOREGROUND_LAYER) row(DXGI_SWAP_CHAIN_FLAG_FULLSCREEN_VIDEO) \
    row(DXGI_SWAP_CHAIN_FLAG_YUV_VIDEO) row(DXGI_SWAP_CHAIN_FLAG_HW_PROTECTED) row(DXGI_SWAP_CHAIN_FLAG_ALLOW_TEARING) \
    row(DXGI_SWAP_CHAIN_FLAG_RESTRICTED_TO_ALL_HOLOGRAPHIC_DISPLAYS) row(DXGI_SWAP_EFFECT_DISCARD) row(DXGI_SWAP_EFFECT_SEQUENTIAL) \
    row(DXGI_SWAP_EFFECT_FLIP_SEQUENTIAL) row(DXGI_SWAP_EFFECT_FLIP_DISCARD) row(DXGI_USAGE_SHADER_INPUT) row(DXGI_USAGE_RENDER_TARGET_OUTPUT) \
    row(DXGI_USAGE_BACK_BUFFER) row(DXGI_USAGE_SHARED) row(DXGI_USAGE_READ_ONLY) row(DXGI_USAGE_DISCARD_ON_PRESENT) row(DXGI_USAGE_UNORDERED_ACCESS) \
    row(DXGI_ALPHA_MODE_UNSPECIFIED) row(DXGI_ALPHA_MODE_PREMULTIPLIED) row(DXGI_ALPHA_MODE_STRAIGHT) row(DXGI_ALPHA_MODE_IGNORE) \
    row(DXGI_COLOR_SPACE_RGB_FULL_G22_NONE_P709) row(DXGI_COLOR_SPACE_RGB_FULL_G10_NONE_P709) row(DXGI_COLOR_SPACE_RGB_STUDIO_G22_NONE_P709) \
    row(DXGI_COLOR_SPACE_RGB_STUDIO_G22_NONE_P2020) row(DXGI_COLOR_SPACE_RESERVED) row(DXGI_COLOR_SPACE_YCBCR_FULL_G22_NONE_P709_X601) \
    row(DXGI_COLOR_SPACE_YCBCR_STUDIO_G22_LEFT_P601) row(DXGI_COLOR_SPACE_YCBCR_FULL_G22_LEFT_P601) row(DXGI_COLOR_SPACE_YCBCR_STUDIO_G22_LEFT_P709) \
    row(DXGI_COLOR_SPACE_YCBCR_FULL_G22_LEFT_P709) row(DXGI_COLOR_SPACE_YCBCR_STUDIO_G22_LEFT_P2020) row(DXGI_COLOR_SPACE_YCBCR_FULL_G22_LEFT_P2020) \
    row(DXGI_COLOR_SPACE_RGB_FULL_G2084_NONE_P2020) row(DXGI_COLOR_SPACE_YCBCR_STUDIO_G2084_LEFT_P2020) \
    row(DXGI_COLOR_SPACE_RGB_STUDIO_G2084_NONE_P2020) row(DXGI_COLOR_SPACE_YCBCR_STUDIO_G22_TOPLEFT_P2020) \
    row(DXGI_COLOR_SPACE_YCBCR_STUDIO_G2084_TOPLEFT_P2020) row(DXGI_COLOR_SPACE_RGB_FULL_G22_NONE_P2020) \
    row(DXGI_COLOR_SPACE_YCBCR_STUDIO_GHLG_TOPLEFT_P2020) row(DXGI_COLOR_SPACE_YCBCR_FULL_GHLG_TOPLEFT_P2020) \
    row(DXGI_COLOR_SPACE_RGB_STUDIO_G24_NONE_P709) row(DXGI_COLOR_SPACE_RGB_STUDIO_G24_NONE_P2020) row(DXGI_COLOR_SPACE_YCBCR_STUDIO_G24_LEFT_P709) \
    row(DXGI_COLOR_SPACE_YCBCR_STUDIO_G24_LEFT_P2020) row(DXGI_COLOR_SPACE_YCBCR_STUDIO_G24_TOPLEFT_P2020) row(DXGI_COLOR_SPACE_CUSTOM) \
    row(DXGI_FORMAT_UNKNOWN) row(DXGI_FORMAT_R32G32B32A32_TYPELESS) row(DXGI_FORMAT_R32G32B32A32_FLOAT) row(DXGI_FORMAT_R32G32B32A32_UINT) \
    row(DXGI_FORMAT_R32G32B32A32_SINT) row(DXGI_FORMAT_R32G32B32_TYPELESS) row(DXGI_FORMAT_R32G32B32_FLOAT) row(DXGI_FORMAT_R32G32B32_UINT) \
    row(DXGI_FORMAT_R32G32B32_SINT) row(DXGI_FORMAT_R16G16B16A16_TYPELESS) row(DXGI_FORMAT_R16G16B16A16_FLOAT) row(DXGI_FORMAT_R16G16B16A16_UNORM) \
    row(DXGI_FORMAT_R16G16B16A16_UINT) row(DXGI_FORMAT_R16G16B16A16_SNORM) row(DXGI_FORMAT_R16G16B16A16_SINT) row(DXGI_FORMAT_R32G32_TYPELESS) \
    row(DXGI_FORMAT_R32G32_FLOAT) row(DXGI_FORMAT_R32G32_UINT) row(DXGI_FORMAT_R32G32_SINT) row(DXGI_FORMAT_R32G8X24_TYPELESS) \
    row(DXGI_FORMAT_D32_FLOAT_S8X24_UINT) row(DXGI_FORMAT_R32_FLOAT_X8X24_TYPELESS) row(DXGI_FORMAT_X32_TYPELESS_G8X24_UINT) \
    row(DXGI_FORMAT_R10G10B10A2_TYPELESS) row(DXGI_FORMAT_R10G10B10A2_UNORM) row(DXGI_FORMAT_R10G10B10A2_UINT) row(DXGI_FORMAT_R11G11B10_FLOAT) \
    row(DXGI_FORMAT_R8G8B8A8_TYPELESS) row(DXGI_FORMAT_R8G8B8A8_UNORM) row(DXGI_FORMAT_R8G8B8A8_UNORM_SRGB) row(DXGI_FORMAT_R8G8B8A8_UINT) \
    row(DXGI_FORMAT_R8G8B8A8_SNORM) row(DXGI_FORMAT_R8G8B8A8_SINT) row(DXGI_FORMAT_R16G16_TYPELESS) row(DXGI_FORMAT_R16G16_FLOAT) \
    row(DXGI_FORMAT_R16G16_UNORM) row(DXGI_FORMAT_R16G16_UINT) row(DXGI_FORMAT_R16G16_SNORM) row(DXGI_FORMAT_R16G16_SINT) \
    row(DXGI_FORMAT_R32_TYPELESS) row(DXGI_FORMAT_D32_FLOAT) row(DXGI_FORMAT_R32_FLOAT) row(DXGI_FORMAT_R32_UINT) row(DXGI_FORMAT_R32_SINT) \
    row(DXGI_FORMAT_R24G8_TYPELESS) row(DXGI_FORMAT_D24_UNORM_S8_UINT) row(DXGI_FORMAT_R24_UNORM_X8_TYPELESS) row(DXGI_FORMAT_X24_TYPELESS_G8_UINT) \
    row(DXGI_FORMAT_R8G8_TYPELESS) row(DXGI_FORMAT_R8G8_UNORM) row(DXGI_FORMAT_R8G8_UINT) row(DXGI_FORMAT_R8G8_SNORM) row(DXGI_FORMAT_R8G8_SINT) \
    row(DXGI_FORMAT_R16_TYPELESS) row(DXGI_FORMAT_R16_FLOAT) row(DXGI_FORMAT_D16_UNORM) row(DXGI_FORMAT_R16_UNORM) row(DXGI_FORMAT_R16_UINT) \
    row(DXGI_FORMAT_R16_SNORM) row(DXGI_FORMAT_R16_SINT) row(DXGI_FORMAT_R8_TYPELESS) row(DXGI_FORMAT_R8_UNORM) row(DXGI_FORMAT_R8_UINT) \
    row(DXGI_FORMAT_R8_SNORM) row(DXGI_FORMAT_R8_SINT) row(DXGI_FORMAT_A8_UNORM) row(DXGI_FORMAT_R1_UNORM) row(DXGI_FORMAT_R9G9B9E5_SHAREDEXP) \
    row(DXGI_FORMAT_R8G8_B8G8_UNORM) row(DXGI_FORMAT_G8R8_G8B8_UNORM) row(DXGI_FORMAT_BC1_TYPELESS) row(DXGI_FORMAT_BC1_UNORM) \
    row(DXGI_FORMAT_BC1_UNORM_SRGB) row(DXGI_FORMAT_BC2_TYPELESS) row(DXGI_FORMAT_BC2_UNORM) row(DXGI_FORMAT_BC2_UNORM_SRGB) \
    row(DXGI_FORMAT_BC3_TYPELESS) row(DXGI_FORMAT_BC3_UNORM) row(DXGI_FORMAT_BC3_UNORM_SRGB) row(DXGI_FORMAT_BC4_TYPELESS) row(DXGI_FORMAT_BC4_UNORM) \
    row(DXGI_FORMAT_BC4_SNORM) row(DXGI_FORMAT_BC5_TYPELESS) row(DXGI_FORMAT_BC5_UNORM) row(DXGI_FORMAT_BC5_SNORM) row(DXGI_FORMAT_B5G6R5_UNORM) \
    row(DXGI_FORMAT_B5G5R5A1_UNORM) row(DXGI_FORMAT_B8G8R8A8_UNORM) row(DXGI_FORMAT_B8G8R8X8_UNORM) row(DXGI_FORMAT_R10G10B10_XR_BIAS_A2_UNORM) \
    row(DXGI_FORMAT_B8G8R8A8_TYPELESS) row(DXGI_FORMAT_B8G8R8A8_UNORM_SRGB) row(DXGI_FORMAT_B8G8R8X8_TYPELESS) row(DXGI_FORMAT_B8G8R8X8_UNORM_SRGB) \
    row(DXGI_FORMAT_BC6H_TYPELESS) row(DXGI_FORMAT_BC6H_UF16) row(DXGI_FORMAT_BC6H_SF16) row(DXGI_FORMAT_BC7_TYPELESS) row(DXGI_FORMAT_BC7_UNORM) \
    row(DXGI_FORMAT_BC7_UNORM_SRGB) row(DXGI_FORMAT_AYUV) row(DXGI_FORMAT_Y410) row(DXGI_FORMAT_Y416) row(DXGI_FORMAT_NV12) row(DXGI_FORMAT_P010) \
    row(DXGI_FORMAT_P016) row(DXGI_FORMAT_420_OPAQUE) row(DXGI_FORMAT_YUY2) row(DXGI_FORMAT_Y210) row(DXGI_FORMAT_Y216) row(DXGI_FORMAT_NV11) \
    row(DXGI_FORMAT_AI44) row(DXGI_FORMAT_IA44) row(DXGI_FORMAT_P8) row(DXGI_FORMAT_A8P8) row(DXGI_FORMAT_B4G4R4A4_UNORM) row(DXGI_FORMAT_P208) \
    row(DXGI_FORMAT_V208) row(DXGI_FORMAT_V408) row(DXGI_FORMAT_SAMPLER_FEEDBACK_MIN_MIP_OPAQUE) \
    row(DXGI_FORMAT_SAMPLER_FEEDBACK_MIP_REGION_USED_OPAQUE) row(DXGI_FORMAT_A4B4G4R4_UNORM) row(DXGI_MODE_ROTATION_UNSPECIFIED) \
    row(DXGI_MODE_ROTATION_IDENTITY) row(DXGI_MODE_ROTATION_ROTATE90) row(DXGI_MODE_ROTATION_ROTATE180) row(DXGI_MODE_ROTATION_ROTATE270) \
    row(DXGI_MODE_SCALING_UNSPECIFIED) row(DXGI_MODE_SCALING_CENTERED) row(DXGI_MODE_SCALING_STRETCHED) row(DXGI_MODE_SCANLINE_ORDER_UNSPECIFIED) \
    row(DXGI_MODE_SCANLINE_ORDER_PROGRESSIVE) row(DXGI_MODE_SCANLINE_ORDER_UPPER_FIELD_FIRST) row(DXGI_MODE_SCANLINE_ORDER_LOWER_FIELD_FIRST) \
    row(DXGI_DEBUG_BINARY_VERSION) row(DXGI_ERROR_ACCESS_DENIED) row(DXGI_ERROR_ACCESS_LOST) row(DXGI_ERROR_ALREADY_EXISTS) \
    row(DXGI_ERROR_CACHE_CORRUPT) row(DXGI_ERROR_CACHE_FULL) row(DXGI_ERROR_CACHE_HASH_COLLISION) row(DXGI_ERROR_CANNOT_PROTECT_CONTENT) \
    row(DXGI_ERROR_DEVICE_HUNG) row(DXGI_ERROR_DEVICE_REMOVED) row(DXGI_ERROR_DEVICE_RESET) row(DXGI_ERROR_DRIVER_INTERNAL_ERROR) \
    row(DXGI_ERROR_DYNAMIC_CODE_POLICY_VIOLATION) row(DXGI_ERROR_FRAME_STATISTICS_DISJOINT) row(DXGI_ERROR_GRAPHICS_VIDPN_SOURCE_IN_USE) \
    row(DXGI_ERROR_HW_PROTECTION_OUTOFMEMORY) row(DXGI_ERROR_INVALID_CALL) row(DXGI_ERROR_MODE_CHANGE_IN_PROGRESS) row(DXGI_ERROR_MORE_DATA) \
    row(DXGI_ERROR_MPO_UNPINNED) row(DXGI_ERROR_NAME_ALREADY_EXISTS) row(DXGI_ERROR_NONEXCLUSIVE) row(DXGI_ERROR_NON_COMPOSITED_UI) \
    row(DXGI_ERROR_NOT_CURRENT) row(DXGI_ERROR_NOT_CURRENTLY_AVAILABLE) row(DXGI_ERROR_NOT_FOUND) row(DXGI_ERROR_REMOTE_CLIENT_DISCONNECTED) \
    row(DXGI_ERROR_REMOTE_OUTOFMEMORY) row(DXGI_ERROR_RESTRICT_TO_OUTPUT_STALE) row(DXGI_ERROR_SDK_COMPONENT_MISSING) \
    row(DXGI_ERROR_SESSION_DISCONNECTED) row(DXGI_ERROR_UNSUPPORTED) row(DXGI_ERROR_WAIT_TIMEOUT) row(DXGI_ERROR_WAS_STILL_DRAWING) \
    row(DXGI_INFO_QUEUE_DEFAULT_MESSAGE_COUNT_LIMIT) row(DXGI_INFO_QUEUE_MESSAGE_ID_STRING_FROM_APPLICATION) row(DXGI_MAX_SWAP_CHAIN_BUFFERS) \
    row(DXGI_CENTER_MULTISAMPLE_QUALITY_PATTERN) row(DXGI_CPU_ACCESS_DYNAMIC) row(DXGI_CPU_ACCESS_FIELD) row(DXGI_CPU_ACCESS_NONE) \
    row(DXGI_CPU_ACCESS_READ_WRITE) row(DXGI_CPU_ACCESS_SCRATCH) row(DXGI_FORMAT_DEFINED) row(DXGI_STANDARD_MULTISAMPLE_QUALITY_PATTERN) row(_FACDXGI) \

#endif
