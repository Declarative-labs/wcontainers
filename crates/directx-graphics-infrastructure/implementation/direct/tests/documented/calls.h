/* Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
 *
 * What stands between the glues for each method of directx-graphics-infrastructure: every argument and every field by its documented name (src/glue_between.rs). */
#ifndef CALLS_DIRECTX_GRAPHICS_INFRASTRUCTURE
#define CALLS_DIRECTX_GRAPHICS_INFRASTRUCTURE

static const void *exports_directx_graphics_infrastructure[6];

#ifndef READS_RECT
#define READS_RECT
static void read_RECT(const RECT *of) {
    VALUE("left", note_signed(of->left));
    VALUE("top", note_signed(of->top));
    VALUE("right", note_signed(of->right));
    VALUE("bottom", note_signed(of->bottom));
}
#endif

#ifndef READS_DXGI_SAMPLE_DESC
#define READS_DXGI_SAMPLE_DESC
static void read_DXGI_SAMPLE_DESC(const DXGI_SAMPLE_DESC *of) {
    VALUE("Count", note_unsigned(of->Count));
    VALUE("Quality", note_unsigned(of->Quality));
}
#endif

#ifndef READS_DXGI_SWAP_CHAIN_DESC1
#define READS_DXGI_SWAP_CHAIN_DESC1
static void read_DXGI_SWAP_CHAIN_DESC1(const DXGI_SWAP_CHAIN_DESC1 *of) {
    VALUE("Width", note_unsigned(of->Width));
    VALUE("Height", note_unsigned(of->Height));
    VALUE("Format", note_signed(of->Format));
    VALUE("Stereo", note_signed(of->Stereo));
    VALUE("SampleDesc", read_DXGI_SAMPLE_DESC(&of->SampleDesc));
    VALUE("BufferUsage", note_unsigned(of->BufferUsage));
    VALUE("BufferCount", note_unsigned(of->BufferCount));
    VALUE("Scaling", note_signed(of->Scaling));
    VALUE("SwapEffect", note_signed(of->SwapEffect));
    VALUE("AlphaMode", note_signed(of->AlphaMode));
    VALUE("Flags", note_unsigned(of->Flags));
}
#endif

#ifndef READS_DXGI_DECODE_SWAP_CHAIN_DESC
#define READS_DXGI_DECODE_SWAP_CHAIN_DESC
static void read_DXGI_DECODE_SWAP_CHAIN_DESC(const DXGI_DECODE_SWAP_CHAIN_DESC *of) {
    VALUE("Flags", note_unsigned(of->Flags));
}
#endif

#ifndef READS_DXGI_INFO_QUEUE_MESSAGE
#define READS_DXGI_INFO_QUEUE_MESSAGE
static void read_DXGI_INFO_QUEUE_MESSAGE(const DXGI_INFO_QUEUE_MESSAGE *of) {
    VALUE("Producer", note_id(&of->Producer));
    VALUE("Category", note_signed(of->Category));
    VALUE("Severity", note_signed(of->Severity));
    VALUE("ID", note_signed(of->ID));
    ONE("pDescription", of->pDescription, note_unsigned(((const uint8_t *)of->pDescription)[0]));
    VALUE("DescriptionByteLength", note_unsigned(of->DescriptionByteLength));
}
#endif

#ifndef READS_DXGI_INFO_QUEUE_FILTER_DESC
#define READS_DXGI_INFO_QUEUE_FILTER_DESC
static void read_DXGI_INFO_QUEUE_FILTER_DESC(const DXGI_INFO_QUEUE_FILTER_DESC *of) {
    VALUE("NumCategories", note_unsigned(of->NumCategories));
    ONE("pCategoryList", of->pCategoryList, note_signed(((const int32_t *)of->pCategoryList)[0]));
    VALUE("NumSeverities", note_unsigned(of->NumSeverities));
    ONE("pSeverityList", of->pSeverityList, note_signed(((const int32_t *)of->pSeverityList)[0]));
    VALUE("NumIDs", note_unsigned(of->NumIDs));
    ONE("pIDList", of->pIDList, note_signed(((const int32_t *)of->pIDList)[0]));
}
#endif

#ifndef READS_DXGI_INFO_QUEUE_FILTER
#define READS_DXGI_INFO_QUEUE_FILTER
static void read_DXGI_INFO_QUEUE_FILTER(const DXGI_INFO_QUEUE_FILTER *of) {
    VALUE("AllowList", read_DXGI_INFO_QUEUE_FILTER_DESC(&of->AllowList));
    VALUE("DenyList", read_DXGI_INFO_QUEUE_FILTER_DESC(&of->DenyList));
}
#endif

#ifndef READS_DXGI_FRAME_STATISTICS_MEDIA
#define READS_DXGI_FRAME_STATISTICS_MEDIA
static void read_DXGI_FRAME_STATISTICS_MEDIA(const DXGI_FRAME_STATISTICS_MEDIA *of) {
    VALUE("PresentCount", note_unsigned(of->PresentCount));
    VALUE("PresentRefreshCount", note_unsigned(of->PresentRefreshCount));
    VALUE("SyncRefreshCount", note_unsigned(of->SyncRefreshCount));
    VALUE("SyncQPCTime", note_signed(of->SyncQPCTime));
    VALUE("SyncGPUTime", note_signed(of->SyncGPUTime));
    VALUE("CompositionMode", note_signed(of->CompositionMode));
    VALUE("ApprovedPresentDuration", note_unsigned(of->ApprovedPresentDuration));
}
#endif

#ifndef READS_LUID
#define READS_LUID
static void read_LUID(const LUID *of) {
    VALUE("LowPart", note_unsigned(of->LowPart));
    VALUE("HighPart", note_signed(of->HighPart));
}
#endif

#ifndef READS_DXGI_ADAPTER_DESC
#define READS_DXGI_ADAPTER_DESC
static void read_DXGI_ADAPTER_DESC(const DXGI_ADAPTER_DESC *of) {
    EACH("Description", of->Description, 128, note_unsigned(of->Description[at]));
    VALUE("VendorId", note_unsigned(of->VendorId));
    VALUE("DeviceId", note_unsigned(of->DeviceId));
    VALUE("SubSysId", note_unsigned(of->SubSysId));
    VALUE("Revision", note_unsigned(of->Revision));
    VALUE("DedicatedVideoMemory", note_unsigned(of->DedicatedVideoMemory));
    VALUE("DedicatedSystemMemory", note_unsigned(of->DedicatedSystemMemory));
    VALUE("SharedSystemMemory", note_unsigned(of->SharedSystemMemory));
    VALUE("AdapterLuid", read_LUID(&of->AdapterLuid));
}
#endif

#ifndef READS_DXGI_SURFACE_DESC
#define READS_DXGI_SURFACE_DESC
static void read_DXGI_SURFACE_DESC(const DXGI_SURFACE_DESC *of) {
    VALUE("Width", note_unsigned(of->Width));
    VALUE("Height", note_unsigned(of->Height));
    VALUE("Format", note_signed(of->Format));
    VALUE("SampleDesc", read_DXGI_SAMPLE_DESC(&of->SampleDesc));
}
#endif

#ifndef READS_DXGI_SHARED_RESOURCE
#define READS_DXGI_SHARED_RESOURCE
static void read_DXGI_SHARED_RESOURCE(const DXGI_SHARED_RESOURCE *of) {
    VALUE("Handle", note_unsigned((uintptr_t)of->Handle));
}
#endif

#ifndef READS_DXGI_RATIONAL
#define READS_DXGI_RATIONAL
static void read_DXGI_RATIONAL(const DXGI_RATIONAL *of) {
    VALUE("Numerator", note_unsigned(of->Numerator));
    VALUE("Denominator", note_unsigned(of->Denominator));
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

#ifndef READS_DXGI_OUTPUT_DESC
#define READS_DXGI_OUTPUT_DESC
static void read_DXGI_OUTPUT_DESC(const DXGI_OUTPUT_DESC *of) {
    EACH("DeviceName", of->DeviceName, 32, note_unsigned(of->DeviceName[at]));
    VALUE("DesktopCoordinates", read_RECT(&of->DesktopCoordinates));
    VALUE("AttachedToDesktop", note_signed(of->AttachedToDesktop));
    VALUE("Rotation", note_signed(of->Rotation));
    VALUE("Monitor", note_unsigned((uintptr_t)of->Monitor));
}
#endif

#ifndef READS_DXGI_GAMMA_CONTROL_CAPABILITIES
#define READS_DXGI_GAMMA_CONTROL_CAPABILITIES
static void read_DXGI_GAMMA_CONTROL_CAPABILITIES(const DXGI_GAMMA_CONTROL_CAPABILITIES *of) {
    VALUE("ScaleAndOffsetSupported", note_signed(of->ScaleAndOffsetSupported));
    VALUE("MaxConvertedValue", note_float(of->MaxConvertedValue));
    VALUE("MinConvertedValue", note_float(of->MinConvertedValue));
    VALUE("NumGammaControlPoints", note_unsigned(of->NumGammaControlPoints));
    EACH("ControlPointPositions", of->ControlPointPositions, 1025, note_float(of->ControlPointPositions[at]));
}
#endif

#ifndef READS_DXGI_RGB
#define READS_DXGI_RGB
static void read_DXGI_RGB(const DXGI_RGB *of) {
    VALUE("Red", note_float(of->Red));
    VALUE("Green", note_float(of->Green));
    VALUE("Blue", note_float(of->Blue));
}
#endif

#ifndef READS_DXGI_GAMMA_CONTROL
#define READS_DXGI_GAMMA_CONTROL
static void read_DXGI_GAMMA_CONTROL(const DXGI_GAMMA_CONTROL *of) {
    VALUE("Scale", read_DXGI_RGB(&of->Scale));
    VALUE("Offset", read_DXGI_RGB(&of->Offset));
    EACH("GammaCurve", of->GammaCurve, 1025, read_DXGI_RGB(&of->GammaCurve[at]));
}
#endif

#ifndef READS_DXGI_FRAME_STATISTICS
#define READS_DXGI_FRAME_STATISTICS
static void read_DXGI_FRAME_STATISTICS(const DXGI_FRAME_STATISTICS *of) {
    VALUE("PresentCount", note_unsigned(of->PresentCount));
    VALUE("PresentRefreshCount", note_unsigned(of->PresentRefreshCount));
    VALUE("SyncRefreshCount", note_unsigned(of->SyncRefreshCount));
    VALUE("SyncQPCTime", note_signed(of->SyncQPCTime));
    VALUE("SyncGPUTime", note_signed(of->SyncGPUTime));
}
#endif

#ifndef READS_DXGI_OUTDUPL_DESC
#define READS_DXGI_OUTDUPL_DESC
static void read_DXGI_OUTDUPL_DESC(const DXGI_OUTDUPL_DESC *of) {
    VALUE("ModeDesc", read_DXGI_MODE_DESC(&of->ModeDesc));
    VALUE("Rotation", note_signed(of->Rotation));
    VALUE("DesktopImageInSystemMemory", note_signed(of->DesktopImageInSystemMemory));
}
#endif

#ifndef READS_POINT
#define READS_POINT
static void read_POINT(const POINT *of) {
    VALUE("x", note_signed(of->x));
    VALUE("y", note_signed(of->y));
}
#endif

#ifndef READS_DXGI_OUTDUPL_POINTER_POSITION
#define READS_DXGI_OUTDUPL_POINTER_POSITION
static void read_DXGI_OUTDUPL_POINTER_POSITION(const DXGI_OUTDUPL_POINTER_POSITION *of) {
    VALUE("Position", read_POINT(&of->Position));
    VALUE("Visible", note_signed(of->Visible));
}
#endif

#ifndef READS_DXGI_OUTDUPL_FRAME_INFO
#define READS_DXGI_OUTDUPL_FRAME_INFO
static void read_DXGI_OUTDUPL_FRAME_INFO(const DXGI_OUTDUPL_FRAME_INFO *of) {
    VALUE("LastPresentTime", note_signed(of->LastPresentTime));
    VALUE("LastMouseUpdateTime", note_signed(of->LastMouseUpdateTime));
    VALUE("AccumulatedFrames", note_unsigned(of->AccumulatedFrames));
    VALUE("RectsCoalesced", note_signed(of->RectsCoalesced));
    VALUE("ProtectedContentMaskedOut", note_signed(of->ProtectedContentMaskedOut));
    VALUE("PointerPosition", read_DXGI_OUTDUPL_POINTER_POSITION(&of->PointerPosition));
    VALUE("TotalMetadataBufferSize", note_unsigned(of->TotalMetadataBufferSize));
    VALUE("PointerShapeBufferSize", note_unsigned(of->PointerShapeBufferSize));
}
#endif

#ifndef READS_DXGI_OUTDUPL_MOVE_RECT
#define READS_DXGI_OUTDUPL_MOVE_RECT
static void read_DXGI_OUTDUPL_MOVE_RECT(const DXGI_OUTDUPL_MOVE_RECT *of) {
    VALUE("SourcePoint", read_POINT(&of->SourcePoint));
    VALUE("DestinationRect", read_RECT(&of->DestinationRect));
}
#endif

#ifndef READS_DXGI_OUTDUPL_POINTER_SHAPE_INFO
#define READS_DXGI_OUTDUPL_POINTER_SHAPE_INFO
static void read_DXGI_OUTDUPL_POINTER_SHAPE_INFO(const DXGI_OUTDUPL_POINTER_SHAPE_INFO *of) {
    VALUE("Type", note_unsigned(of->Type));
    VALUE("Width", note_unsigned(of->Width));
    VALUE("Height", note_unsigned(of->Height));
    VALUE("Pitch", note_unsigned(of->Pitch));
    VALUE("HotSpot", read_POINT(&of->HotSpot));
}
#endif

#ifndef READS_DXGI_MAPPED_RECT
#define READS_DXGI_MAPPED_RECT
static void read_DXGI_MAPPED_RECT(const DXGI_MAPPED_RECT *of) {
    VALUE("Pitch", note_signed(of->Pitch));
    ONE("pBits", of->pBits, note_unsigned(((const uint8_t *)of->pBits)[0]));
}
#endif

#ifndef READS_DXGI_ADAPTER_DESC1
#define READS_DXGI_ADAPTER_DESC1
static void read_DXGI_ADAPTER_DESC1(const DXGI_ADAPTER_DESC1 *of) {
    EACH("Description", of->Description, 128, note_unsigned(of->Description[at]));
    VALUE("VendorId", note_unsigned(of->VendorId));
    VALUE("DeviceId", note_unsigned(of->DeviceId));
    VALUE("SubSysId", note_unsigned(of->SubSysId));
    VALUE("Revision", note_unsigned(of->Revision));
    VALUE("DedicatedVideoMemory", note_unsigned(of->DedicatedVideoMemory));
    VALUE("DedicatedSystemMemory", note_unsigned(of->DedicatedSystemMemory));
    VALUE("SharedSystemMemory", note_unsigned(of->SharedSystemMemory));
    VALUE("AdapterLuid", read_LUID(&of->AdapterLuid));
    VALUE("Flags", note_unsigned(of->Flags));
}
#endif

#ifndef READS_DXGI_MODE_DESC1
#define READS_DXGI_MODE_DESC1
static void read_DXGI_MODE_DESC1(const DXGI_MODE_DESC1 *of) {
    VALUE("Width", note_unsigned(of->Width));
    VALUE("Height", note_unsigned(of->Height));
    VALUE("RefreshRate", read_DXGI_RATIONAL(&of->RefreshRate));
    VALUE("Format", note_signed(of->Format));
    VALUE("ScanlineOrdering", note_signed(of->ScanlineOrdering));
    VALUE("Scaling", note_signed(of->Scaling));
    VALUE("Stereo", note_signed(of->Stereo));
}
#endif

#ifndef READS_DXGI_ADAPTER_DESC2
#define READS_DXGI_ADAPTER_DESC2
static void read_DXGI_ADAPTER_DESC2(const DXGI_ADAPTER_DESC2 *of) {
    EACH("Description", of->Description, 128, note_unsigned(of->Description[at]));
    VALUE("VendorId", note_unsigned(of->VendorId));
    VALUE("DeviceId", note_unsigned(of->DeviceId));
    VALUE("SubSysId", note_unsigned(of->SubSysId));
    VALUE("Revision", note_unsigned(of->Revision));
    VALUE("DedicatedVideoMemory", note_unsigned(of->DedicatedVideoMemory));
    VALUE("DedicatedSystemMemory", note_unsigned(of->DedicatedSystemMemory));
    VALUE("SharedSystemMemory", note_unsigned(of->SharedSystemMemory));
    VALUE("AdapterLuid", read_LUID(&of->AdapterLuid));
    VALUE("Flags", note_unsigned(of->Flags));
    VALUE("GraphicsPreemptionGranularity", note_signed(of->GraphicsPreemptionGranularity));
    VALUE("ComputePreemptionGranularity", note_signed(of->ComputePreemptionGranularity));
}
#endif

#ifndef READS_DXGI_SWAP_CHAIN_FULLSCREEN_DESC
#define READS_DXGI_SWAP_CHAIN_FULLSCREEN_DESC
static void read_DXGI_SWAP_CHAIN_FULLSCREEN_DESC(const DXGI_SWAP_CHAIN_FULLSCREEN_DESC *of) {
    VALUE("RefreshRate", read_DXGI_RATIONAL(&of->RefreshRate));
    VALUE("ScanlineOrdering", note_signed(of->ScanlineOrdering));
    VALUE("Scaling", note_signed(of->Scaling));
    VALUE("Windowed", note_signed(of->Windowed));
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

#ifndef READS_DXGI_PRESENT_PARAMETERS
#define READS_DXGI_PRESENT_PARAMETERS
static void read_DXGI_PRESENT_PARAMETERS(const DXGI_PRESENT_PARAMETERS *of) {
    VALUE("DirtyRectsCount", note_unsigned(of->DirtyRectsCount));
    ONE("pDirtyRects", of->pDirtyRects, read_RECT(&((const RECT *)of->pDirtyRects)[0]));
    ONE("pScrollRect", of->pScrollRect, read_RECT(&((const RECT *)of->pScrollRect)[0]));
    ONE("pScrollOffset", of->pScrollOffset, read_POINT(&((const POINT *)of->pScrollOffset)[0]));
}
#endif

#ifndef READS_DXGI_RGBA
#define READS_DXGI_RGBA
static void read_DXGI_RGBA(const DXGI_RGBA *of) {
    VALUE("r", note_float(of->r));
    VALUE("g", note_float(of->g));
    VALUE("b", note_float(of->b));
    VALUE("a", note_float(of->a));
}
#endif

#ifndef READS_DXGI_QUERY_VIDEO_MEMORY_INFO
#define READS_DXGI_QUERY_VIDEO_MEMORY_INFO
static void read_DXGI_QUERY_VIDEO_MEMORY_INFO(const DXGI_QUERY_VIDEO_MEMORY_INFO *of) {
    VALUE("Budget", note_unsigned(of->Budget));
    VALUE("CurrentUsage", note_unsigned(of->CurrentUsage));
    VALUE("AvailableForReservation", note_unsigned(of->AvailableForReservation));
    VALUE("CurrentReservation", note_unsigned(of->CurrentReservation));
}
#endif

#ifndef READS_DXGI_MATRIX_3X2_F
#define READS_DXGI_MATRIX_3X2_F
static void read_DXGI_MATRIX_3X2_F(const DXGI_MATRIX_3X2_F *of) {
    VALUE("_11", note_float(of->_11));
    VALUE("_12", note_float(of->_12));
    VALUE("_21", note_float(of->_21));
    VALUE("_22", note_float(of->_22));
    VALUE("_31", note_float(of->_31));
    VALUE("_32", note_float(of->_32));
}
#endif

#ifndef READS_DXGI_ADAPTER_DESC3
#define READS_DXGI_ADAPTER_DESC3
static void read_DXGI_ADAPTER_DESC3(const DXGI_ADAPTER_DESC3 *of) {
    EACH("Description", of->Description, 128, note_unsigned(of->Description[at]));
    VALUE("VendorId", note_unsigned(of->VendorId));
    VALUE("DeviceId", note_unsigned(of->DeviceId));
    VALUE("SubSysId", note_unsigned(of->SubSysId));
    VALUE("Revision", note_unsigned(of->Revision));
    VALUE("DedicatedVideoMemory", note_unsigned(of->DedicatedVideoMemory));
    VALUE("DedicatedSystemMemory", note_unsigned(of->DedicatedSystemMemory));
    VALUE("SharedSystemMemory", note_unsigned(of->SharedSystemMemory));
    VALUE("AdapterLuid", read_LUID(&of->AdapterLuid));
    VALUE("Flags", note_signed(of->Flags));
    VALUE("GraphicsPreemptionGranularity", note_signed(of->GraphicsPreemptionGranularity));
    VALUE("ComputePreemptionGranularity", note_signed(of->ComputePreemptionGranularity));
}
#endif

#ifndef READS_DXGI_OUTPUT_DESC1
#define READS_DXGI_OUTPUT_DESC1
static void read_DXGI_OUTPUT_DESC1(const DXGI_OUTPUT_DESC1 *of) {
    EACH("DeviceName", of->DeviceName, 32, note_unsigned(of->DeviceName[at]));
    VALUE("DesktopCoordinates", read_RECT(&of->DesktopCoordinates));
    VALUE("AttachedToDesktop", note_signed(of->AttachedToDesktop));
    VALUE("Rotation", note_signed(of->Rotation));
    VALUE("Monitor", note_unsigned((uintptr_t)of->Monitor));
    VALUE("BitsPerColor", note_unsigned(of->BitsPerColor));
    VALUE("ColorSpace", note_signed(of->ColorSpace));
    EACH("RedPrimary", of->RedPrimary, 2, note_float(of->RedPrimary[at]));
    EACH("GreenPrimary", of->GreenPrimary, 2, note_float(of->GreenPrimary[at]));
    EACH("BluePrimary", of->BluePrimary, 2, note_float(of->BluePrimary[at]));
    EACH("WhitePoint", of->WhitePoint, 2, note_float(of->WhitePoint[at]));
    VALUE("MinLuminance", note_float(of->MinLuminance));
    VALUE("MaxLuminance", note_float(of->MaxLuminance));
    VALUE("MaxFullFrameLuminance", note_float(of->MaxFullFrameLuminance));
}
#endif

static int32_t STDMETHODCALLTYPE between_IDXGIDebug_ReportLiveObjects(void *This, GUID apiid, int32_t flags) {
    giving("IDXGIDebug::ReportLiveObjects");
    VALUE("This", note_object(This));
    VALUE("apiid", note_id(&apiid));
    VALUE("flags", note_signed(flags));
    int32_t answer = ((const IDXGIDebugVtbl *)of_the_glue(This))->ReportLiveObjects(This, apiid, flags);
    handing_out("IDXGIDebug::ReportLiveObjects");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGIDecodeSwapChain_PresentBuffer(void *This, uint32_t BufferToPresent, uint32_t SyncInterval, uint32_t Flags) {
    giving("IDXGIDecodeSwapChain::PresentBuffer");
    VALUE("This", note_object(This));
    VALUE("BufferToPresent", note_unsigned(BufferToPresent));
    VALUE("SyncInterval", note_unsigned(SyncInterval));
    VALUE("Flags", note_unsigned(Flags));
    int32_t answer = ((const IDXGIDecodeSwapChainVtbl *)of_the_glue(This))->PresentBuffer(This, BufferToPresent, SyncInterval, Flags);
    handing_out("IDXGIDecodeSwapChain::PresentBuffer");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGIDecodeSwapChain_SetSourceRect(void *This, void * pRect) {
    giving("IDXGIDecodeSwapChain::SetSourceRect");
    VALUE("This", note_object(This));
    ONE("pRect", pRect, read_RECT(&((const RECT *)pRect)[0]));
    int32_t answer = ((const IDXGIDecodeSwapChainVtbl *)of_the_glue(This))->SetSourceRect(This, pRect);
    handing_out("IDXGIDecodeSwapChain::SetSourceRect");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGIDecodeSwapChain_SetTargetRect(void *This, void * pRect) {
    giving("IDXGIDecodeSwapChain::SetTargetRect");
    VALUE("This", note_object(This));
    ONE("pRect", pRect, read_RECT(&((const RECT *)pRect)[0]));
    int32_t answer = ((const IDXGIDecodeSwapChainVtbl *)of_the_glue(This))->SetTargetRect(This, pRect);
    handing_out("IDXGIDecodeSwapChain::SetTargetRect");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGIDecodeSwapChain_SetDestSize(void *This, uint32_t Width, uint32_t Height) {
    giving("IDXGIDecodeSwapChain::SetDestSize");
    VALUE("This", note_object(This));
    VALUE("Width", note_unsigned(Width));
    VALUE("Height", note_unsigned(Height));
    int32_t answer = ((const IDXGIDecodeSwapChainVtbl *)of_the_glue(This))->SetDestSize(This, Width, Height);
    handing_out("IDXGIDecodeSwapChain::SetDestSize");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGIDecodeSwapChain_GetSourceRect(void *This, void * pRect) {
    giving("IDXGIDecodeSwapChain::GetSourceRect");
    VALUE("This", note_object(This));
    int32_t answer = ((const IDXGIDecodeSwapChainVtbl *)of_the_glue(This))->GetSourceRect(This, pRect);
    handing_out("IDXGIDecodeSwapChain::GetSourceRect");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("pRect", pRect, read_RECT(&((const RECT *)pRect)[0]));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGIDecodeSwapChain_GetTargetRect(void *This, void * pRect) {
    giving("IDXGIDecodeSwapChain::GetTargetRect");
    VALUE("This", note_object(This));
    int32_t answer = ((const IDXGIDecodeSwapChainVtbl *)of_the_glue(This))->GetTargetRect(This, pRect);
    handing_out("IDXGIDecodeSwapChain::GetTargetRect");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("pRect", pRect, read_RECT(&((const RECT *)pRect)[0]));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGIDecodeSwapChain_GetDestSize(void *This, void * pWidth, void * pHeight) {
    giving("IDXGIDecodeSwapChain::GetDestSize");
    VALUE("This", note_object(This));
    int32_t answer = ((const IDXGIDecodeSwapChainVtbl *)of_the_glue(This))->GetDestSize(This, pWidth, pHeight);
    handing_out("IDXGIDecodeSwapChain::GetDestSize");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("pWidth", pWidth, note_unsigned(((const uint32_t *)pWidth)[0]));
    ONE("pHeight", pHeight, note_unsigned(((const uint32_t *)pHeight)[0]));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGIDecodeSwapChain_SetColorSpace(void *This, int32_t ColorSpace) {
    giving("IDXGIDecodeSwapChain::SetColorSpace");
    VALUE("This", note_object(This));
    VALUE("ColorSpace", note_signed(ColorSpace));
    int32_t answer = ((const IDXGIDecodeSwapChainVtbl *)of_the_glue(This))->SetColorSpace(This, ColorSpace);
    handing_out("IDXGIDecodeSwapChain::SetColorSpace");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGIDecodeSwapChain_GetColorSpace(void *This) {
    giving("IDXGIDecodeSwapChain::GetColorSpace");
    VALUE("This", note_object(This));
    int32_t answer = ((const IDXGIDecodeSwapChainVtbl *)of_the_glue(This))->GetColorSpace(This);
    handing_out("IDXGIDecodeSwapChain::GetColorSpace");
    VALUE("return", note_signed(answer));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGIDisplayControl_IsStereoEnabled(void *This) {
    giving("IDXGIDisplayControl::IsStereoEnabled");
    VALUE("This", note_object(This));
    int32_t answer = ((const IDXGIDisplayControlVtbl *)of_the_glue(This))->IsStereoEnabled(This);
    handing_out("IDXGIDisplayControl::IsStereoEnabled");
    VALUE("return", note_signed(answer));
    return answer;
}

static void STDMETHODCALLTYPE between_IDXGIDisplayControl_SetStereoEnabled(void *This, int32_t enabled) {
    giving("IDXGIDisplayControl::SetStereoEnabled");
    VALUE("This", note_object(This));
    VALUE("enabled", note_signed(enabled));
    ((const IDXGIDisplayControlVtbl *)of_the_glue(This))->SetStereoEnabled(This, enabled);
    handing_out("IDXGIDisplayControl::SetStereoEnabled");
}

static int32_t STDMETHODCALLTYPE between_IDXGIFactoryMedia_CreateSwapChainForCompositionSurfaceHandle(void *This, void * pDevice, void * hSurface, void * pDesc, void * pRestrictToOutput, void * ppSwapChain) {
    giving("IDXGIFactoryMedia::CreateSwapChainForCompositionSurfaceHandle");
    VALUE("This", note_object(This));
    VALUE("pDevice", note_object(pDevice));
    VALUE("hSurface", note_unsigned((uintptr_t)hSurface));
    ONE("pDesc", pDesc, read_DXGI_SWAP_CHAIN_DESC1(&((const DXGI_SWAP_CHAIN_DESC1 *)pDesc)[0]));
    VALUE("pRestrictToOutput", note_object(pRestrictToOutput));
    int32_t answer = ((const IDXGIFactoryMediaVtbl *)of_the_glue(This))->CreateSwapChainForCompositionSurfaceHandle(This, pDevice, hSurface, pDesc, pRestrictToOutput, ppSwapChain);
    handing_out("IDXGIFactoryMedia::CreateSwapChainForCompositionSurfaceHandle");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("ppSwapChain", ppSwapChain, note_object(((void *const *)ppSwapChain)[0]));
    ADOPT(ppSwapChain, 1, &IID_IDXGISwapChain1);
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGIFactoryMedia_CreateDecodeSwapChainForCompositionSurfaceHandle(void *This, void * pDevice, void * hSurface, void * pDesc, void * pYuvDecodeBuffers, void * pRestrictToOutput, void * ppSwapChain) {
    giving("IDXGIFactoryMedia::CreateDecodeSwapChainForCompositionSurfaceHandle");
    VALUE("This", note_object(This));
    VALUE("pDevice", note_object(pDevice));
    VALUE("hSurface", note_unsigned((uintptr_t)hSurface));
    ONE("pDesc", pDesc, read_DXGI_DECODE_SWAP_CHAIN_DESC(&((const DXGI_DECODE_SWAP_CHAIN_DESC *)pDesc)[0]));
    VALUE("pYuvDecodeBuffers", note_object(pYuvDecodeBuffers));
    VALUE("pRestrictToOutput", note_object(pRestrictToOutput));
    int32_t answer = ((const IDXGIFactoryMediaVtbl *)of_the_glue(This))->CreateDecodeSwapChainForCompositionSurfaceHandle(This, pDevice, hSurface, pDesc, pYuvDecodeBuffers, pRestrictToOutput, ppSwapChain);
    handing_out("IDXGIFactoryMedia::CreateDecodeSwapChainForCompositionSurfaceHandle");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("ppSwapChain", ppSwapChain, note_object(((void *const *)ppSwapChain)[0]));
    ADOPT(ppSwapChain, 1, &IID_IDXGIDecodeSwapChain);
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGIInfoQueue_SetMessageCountLimit(void *This, GUID Producer, uint64_t MessageCountLimit) {
    giving("IDXGIInfoQueue::SetMessageCountLimit");
    VALUE("This", note_object(This));
    VALUE("Producer", note_id(&Producer));
    VALUE("MessageCountLimit", note_unsigned(MessageCountLimit));
    int32_t answer = ((const IDXGIInfoQueueVtbl *)of_the_glue(This))->SetMessageCountLimit(This, Producer, MessageCountLimit);
    handing_out("IDXGIInfoQueue::SetMessageCountLimit");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static void STDMETHODCALLTYPE between_IDXGIInfoQueue_ClearStoredMessages(void *This, GUID Producer) {
    giving("IDXGIInfoQueue::ClearStoredMessages");
    VALUE("This", note_object(This));
    VALUE("Producer", note_id(&Producer));
    ((const IDXGIInfoQueueVtbl *)of_the_glue(This))->ClearStoredMessages(This, Producer);
    handing_out("IDXGIInfoQueue::ClearStoredMessages");
}

static int32_t STDMETHODCALLTYPE between_IDXGIInfoQueue_GetMessage(void *This, GUID Producer, uint64_t MessageIndex, void * pMessage, void * pMessageByteLength) {
    giving("IDXGIInfoQueue::GetMessage");
    VALUE("This", note_object(This));
    VALUE("Producer", note_id(&Producer));
    VALUE("MessageIndex", note_unsigned(MessageIndex));
    ROOM("pMessage", pMessage, COUNT_AT(pMessageByteLength));
    ONE("pMessageByteLength", pMessageByteLength, note_unsigned(((const uintptr_t *)pMessageByteLength)[0]));
    int32_t answer = ((const IDXGIInfoQueueVtbl *)of_the_glue(This))->GetMessage(This, Producer, MessageIndex, pMessage, pMessageByteLength);
    handing_out("IDXGIInfoQueue::GetMessage");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    EACH("pMessage", pMessage, COUNT_AT(pMessageByteLength), read_DXGI_INFO_QUEUE_MESSAGE(&((const DXGI_INFO_QUEUE_MESSAGE *)pMessage)[at]));
    ONE("pMessageByteLength", pMessageByteLength, note_unsigned(((const uintptr_t *)pMessageByteLength)[0]));
    return answer;
}

static uint64_t STDMETHODCALLTYPE between_IDXGIInfoQueue_GetNumStoredMessagesAllowedByRetrievalFilters(void *This, GUID Producer) {
    giving("IDXGIInfoQueue::GetNumStoredMessagesAllowedByRetrievalFilters");
    VALUE("This", note_object(This));
    VALUE("Producer", note_id(&Producer));
    uint64_t answer = ((const IDXGIInfoQueueVtbl *)of_the_glue(This))->GetNumStoredMessagesAllowedByRetrievalFilters(This, Producer);
    handing_out("IDXGIInfoQueue::GetNumStoredMessagesAllowedByRetrievalFilters");
    VALUE("return", note_unsigned(answer));
    return answer;
}

static uint64_t STDMETHODCALLTYPE between_IDXGIInfoQueue_GetNumStoredMessages(void *This, GUID Producer) {
    giving("IDXGIInfoQueue::GetNumStoredMessages");
    VALUE("This", note_object(This));
    VALUE("Producer", note_id(&Producer));
    uint64_t answer = ((const IDXGIInfoQueueVtbl *)of_the_glue(This))->GetNumStoredMessages(This, Producer);
    handing_out("IDXGIInfoQueue::GetNumStoredMessages");
    VALUE("return", note_unsigned(answer));
    return answer;
}

static uint64_t STDMETHODCALLTYPE between_IDXGIInfoQueue_GetNumMessagesDiscardedByMessageCountLimit(void *This, GUID Producer) {
    giving("IDXGIInfoQueue::GetNumMessagesDiscardedByMessageCountLimit");
    VALUE("This", note_object(This));
    VALUE("Producer", note_id(&Producer));
    uint64_t answer = ((const IDXGIInfoQueueVtbl *)of_the_glue(This))->GetNumMessagesDiscardedByMessageCountLimit(This, Producer);
    handing_out("IDXGIInfoQueue::GetNumMessagesDiscardedByMessageCountLimit");
    VALUE("return", note_unsigned(answer));
    return answer;
}

static uint64_t STDMETHODCALLTYPE between_IDXGIInfoQueue_GetMessageCountLimit(void *This, GUID Producer) {
    giving("IDXGIInfoQueue::GetMessageCountLimit");
    VALUE("This", note_object(This));
    VALUE("Producer", note_id(&Producer));
    uint64_t answer = ((const IDXGIInfoQueueVtbl *)of_the_glue(This))->GetMessageCountLimit(This, Producer);
    handing_out("IDXGIInfoQueue::GetMessageCountLimit");
    VALUE("return", note_unsigned(answer));
    return answer;
}

static uint64_t STDMETHODCALLTYPE between_IDXGIInfoQueue_GetNumMessagesAllowedByStorageFilter(void *This, GUID Producer) {
    giving("IDXGIInfoQueue::GetNumMessagesAllowedByStorageFilter");
    VALUE("This", note_object(This));
    VALUE("Producer", note_id(&Producer));
    uint64_t answer = ((const IDXGIInfoQueueVtbl *)of_the_glue(This))->GetNumMessagesAllowedByStorageFilter(This, Producer);
    handing_out("IDXGIInfoQueue::GetNumMessagesAllowedByStorageFilter");
    VALUE("return", note_unsigned(answer));
    return answer;
}

static uint64_t STDMETHODCALLTYPE between_IDXGIInfoQueue_GetNumMessagesDeniedByStorageFilter(void *This, GUID Producer) {
    giving("IDXGIInfoQueue::GetNumMessagesDeniedByStorageFilter");
    VALUE("This", note_object(This));
    VALUE("Producer", note_id(&Producer));
    uint64_t answer = ((const IDXGIInfoQueueVtbl *)of_the_glue(This))->GetNumMessagesDeniedByStorageFilter(This, Producer);
    handing_out("IDXGIInfoQueue::GetNumMessagesDeniedByStorageFilter");
    VALUE("return", note_unsigned(answer));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGIInfoQueue_AddStorageFilterEntries(void *This, GUID Producer, void * pFilter) {
    giving("IDXGIInfoQueue::AddStorageFilterEntries");
    VALUE("This", note_object(This));
    VALUE("Producer", note_id(&Producer));
    ONE("pFilter", pFilter, read_DXGI_INFO_QUEUE_FILTER(&((const DXGI_INFO_QUEUE_FILTER *)pFilter)[0]));
    int32_t answer = ((const IDXGIInfoQueueVtbl *)of_the_glue(This))->AddStorageFilterEntries(This, Producer, pFilter);
    handing_out("IDXGIInfoQueue::AddStorageFilterEntries");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGIInfoQueue_GetStorageFilter(void *This, GUID Producer, void * pFilter, void * pFilterByteLength) {
    giving("IDXGIInfoQueue::GetStorageFilter");
    VALUE("This", note_object(This));
    VALUE("Producer", note_id(&Producer));
    ROOM("pFilter", pFilter, COUNT_AT(pFilterByteLength));
    ONE("pFilterByteLength", pFilterByteLength, note_unsigned(((const uintptr_t *)pFilterByteLength)[0]));
    int32_t answer = ((const IDXGIInfoQueueVtbl *)of_the_glue(This))->GetStorageFilter(This, Producer, pFilter, pFilterByteLength);
    handing_out("IDXGIInfoQueue::GetStorageFilter");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    EACH("pFilter", pFilter, COUNT_AT(pFilterByteLength), read_DXGI_INFO_QUEUE_FILTER(&((const DXGI_INFO_QUEUE_FILTER *)pFilter)[at]));
    ONE("pFilterByteLength", pFilterByteLength, note_unsigned(((const uintptr_t *)pFilterByteLength)[0]));
    return answer;
}

static void STDMETHODCALLTYPE between_IDXGIInfoQueue_ClearStorageFilter(void *This, GUID Producer) {
    giving("IDXGIInfoQueue::ClearStorageFilter");
    VALUE("This", note_object(This));
    VALUE("Producer", note_id(&Producer));
    ((const IDXGIInfoQueueVtbl *)of_the_glue(This))->ClearStorageFilter(This, Producer);
    handing_out("IDXGIInfoQueue::ClearStorageFilter");
}

static int32_t STDMETHODCALLTYPE between_IDXGIInfoQueue_PushEmptyStorageFilter(void *This, GUID Producer) {
    giving("IDXGIInfoQueue::PushEmptyStorageFilter");
    VALUE("This", note_object(This));
    VALUE("Producer", note_id(&Producer));
    int32_t answer = ((const IDXGIInfoQueueVtbl *)of_the_glue(This))->PushEmptyStorageFilter(This, Producer);
    handing_out("IDXGIInfoQueue::PushEmptyStorageFilter");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGIInfoQueue_PushDenyAllStorageFilter(void *This, GUID Producer) {
    giving("IDXGIInfoQueue::PushDenyAllStorageFilter");
    VALUE("This", note_object(This));
    VALUE("Producer", note_id(&Producer));
    int32_t answer = ((const IDXGIInfoQueueVtbl *)of_the_glue(This))->PushDenyAllStorageFilter(This, Producer);
    handing_out("IDXGIInfoQueue::PushDenyAllStorageFilter");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGIInfoQueue_PushCopyOfStorageFilter(void *This, GUID Producer) {
    giving("IDXGIInfoQueue::PushCopyOfStorageFilter");
    VALUE("This", note_object(This));
    VALUE("Producer", note_id(&Producer));
    int32_t answer = ((const IDXGIInfoQueueVtbl *)of_the_glue(This))->PushCopyOfStorageFilter(This, Producer);
    handing_out("IDXGIInfoQueue::PushCopyOfStorageFilter");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGIInfoQueue_PushStorageFilter(void *This, GUID Producer, void * pFilter) {
    giving("IDXGIInfoQueue::PushStorageFilter");
    VALUE("This", note_object(This));
    VALUE("Producer", note_id(&Producer));
    ONE("pFilter", pFilter, read_DXGI_INFO_QUEUE_FILTER(&((const DXGI_INFO_QUEUE_FILTER *)pFilter)[0]));
    int32_t answer = ((const IDXGIInfoQueueVtbl *)of_the_glue(This))->PushStorageFilter(This, Producer, pFilter);
    handing_out("IDXGIInfoQueue::PushStorageFilter");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static void STDMETHODCALLTYPE between_IDXGIInfoQueue_PopStorageFilter(void *This, GUID Producer) {
    giving("IDXGIInfoQueue::PopStorageFilter");
    VALUE("This", note_object(This));
    VALUE("Producer", note_id(&Producer));
    ((const IDXGIInfoQueueVtbl *)of_the_glue(This))->PopStorageFilter(This, Producer);
    handing_out("IDXGIInfoQueue::PopStorageFilter");
}

static uint32_t STDMETHODCALLTYPE between_IDXGIInfoQueue_GetStorageFilterStackSize(void *This, GUID Producer) {
    giving("IDXGIInfoQueue::GetStorageFilterStackSize");
    VALUE("This", note_object(This));
    VALUE("Producer", note_id(&Producer));
    uint32_t answer = ((const IDXGIInfoQueueVtbl *)of_the_glue(This))->GetStorageFilterStackSize(This, Producer);
    handing_out("IDXGIInfoQueue::GetStorageFilterStackSize");
    VALUE("return", note_unsigned(answer));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGIInfoQueue_AddRetrievalFilterEntries(void *This, GUID Producer, void * pFilter) {
    giving("IDXGIInfoQueue::AddRetrievalFilterEntries");
    VALUE("This", note_object(This));
    VALUE("Producer", note_id(&Producer));
    ONE("pFilter", pFilter, read_DXGI_INFO_QUEUE_FILTER(&((const DXGI_INFO_QUEUE_FILTER *)pFilter)[0]));
    int32_t answer = ((const IDXGIInfoQueueVtbl *)of_the_glue(This))->AddRetrievalFilterEntries(This, Producer, pFilter);
    handing_out("IDXGIInfoQueue::AddRetrievalFilterEntries");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGIInfoQueue_GetRetrievalFilter(void *This, GUID Producer, void * pFilter, void * pFilterByteLength) {
    giving("IDXGIInfoQueue::GetRetrievalFilter");
    VALUE("This", note_object(This));
    VALUE("Producer", note_id(&Producer));
    ROOM("pFilter", pFilter, COUNT_AT(pFilterByteLength));
    ONE("pFilterByteLength", pFilterByteLength, note_unsigned(((const uintptr_t *)pFilterByteLength)[0]));
    int32_t answer = ((const IDXGIInfoQueueVtbl *)of_the_glue(This))->GetRetrievalFilter(This, Producer, pFilter, pFilterByteLength);
    handing_out("IDXGIInfoQueue::GetRetrievalFilter");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    EACH("pFilter", pFilter, COUNT_AT(pFilterByteLength), read_DXGI_INFO_QUEUE_FILTER(&((const DXGI_INFO_QUEUE_FILTER *)pFilter)[at]));
    ONE("pFilterByteLength", pFilterByteLength, note_unsigned(((const uintptr_t *)pFilterByteLength)[0]));
    return answer;
}

static void STDMETHODCALLTYPE between_IDXGIInfoQueue_ClearRetrievalFilter(void *This, GUID Producer) {
    giving("IDXGIInfoQueue::ClearRetrievalFilter");
    VALUE("This", note_object(This));
    VALUE("Producer", note_id(&Producer));
    ((const IDXGIInfoQueueVtbl *)of_the_glue(This))->ClearRetrievalFilter(This, Producer);
    handing_out("IDXGIInfoQueue::ClearRetrievalFilter");
}

static int32_t STDMETHODCALLTYPE between_IDXGIInfoQueue_PushEmptyRetrievalFilter(void *This, GUID Producer) {
    giving("IDXGIInfoQueue::PushEmptyRetrievalFilter");
    VALUE("This", note_object(This));
    VALUE("Producer", note_id(&Producer));
    int32_t answer = ((const IDXGIInfoQueueVtbl *)of_the_glue(This))->PushEmptyRetrievalFilter(This, Producer);
    handing_out("IDXGIInfoQueue::PushEmptyRetrievalFilter");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGIInfoQueue_PushDenyAllRetrievalFilter(void *This, GUID Producer) {
    giving("IDXGIInfoQueue::PushDenyAllRetrievalFilter");
    VALUE("This", note_object(This));
    VALUE("Producer", note_id(&Producer));
    int32_t answer = ((const IDXGIInfoQueueVtbl *)of_the_glue(This))->PushDenyAllRetrievalFilter(This, Producer);
    handing_out("IDXGIInfoQueue::PushDenyAllRetrievalFilter");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGIInfoQueue_PushCopyOfRetrievalFilter(void *This, GUID Producer) {
    giving("IDXGIInfoQueue::PushCopyOfRetrievalFilter");
    VALUE("This", note_object(This));
    VALUE("Producer", note_id(&Producer));
    int32_t answer = ((const IDXGIInfoQueueVtbl *)of_the_glue(This))->PushCopyOfRetrievalFilter(This, Producer);
    handing_out("IDXGIInfoQueue::PushCopyOfRetrievalFilter");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGIInfoQueue_PushRetrievalFilter(void *This, GUID Producer, void * pFilter) {
    giving("IDXGIInfoQueue::PushRetrievalFilter");
    VALUE("This", note_object(This));
    VALUE("Producer", note_id(&Producer));
    ONE("pFilter", pFilter, read_DXGI_INFO_QUEUE_FILTER(&((const DXGI_INFO_QUEUE_FILTER *)pFilter)[0]));
    int32_t answer = ((const IDXGIInfoQueueVtbl *)of_the_glue(This))->PushRetrievalFilter(This, Producer, pFilter);
    handing_out("IDXGIInfoQueue::PushRetrievalFilter");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static void STDMETHODCALLTYPE between_IDXGIInfoQueue_PopRetrievalFilter(void *This, GUID Producer) {
    giving("IDXGIInfoQueue::PopRetrievalFilter");
    VALUE("This", note_object(This));
    VALUE("Producer", note_id(&Producer));
    ((const IDXGIInfoQueueVtbl *)of_the_glue(This))->PopRetrievalFilter(This, Producer);
    handing_out("IDXGIInfoQueue::PopRetrievalFilter");
}

static uint32_t STDMETHODCALLTYPE between_IDXGIInfoQueue_GetRetrievalFilterStackSize(void *This, GUID Producer) {
    giving("IDXGIInfoQueue::GetRetrievalFilterStackSize");
    VALUE("This", note_object(This));
    VALUE("Producer", note_id(&Producer));
    uint32_t answer = ((const IDXGIInfoQueueVtbl *)of_the_glue(This))->GetRetrievalFilterStackSize(This, Producer);
    handing_out("IDXGIInfoQueue::GetRetrievalFilterStackSize");
    VALUE("return", note_unsigned(answer));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGIInfoQueue_AddMessage(void *This, GUID Producer, int32_t Category, int32_t Severity, int32_t ID, void * pDescription) {
    giving("IDXGIInfoQueue::AddMessage");
    VALUE("This", note_object(This));
    VALUE("Producer", note_id(&Producer));
    VALUE("Category", note_signed(Category));
    VALUE("Severity", note_signed(Severity));
    VALUE("ID", note_signed(ID));
    VALUE("pDescription", note_text(pDescription));
    int32_t answer = ((const IDXGIInfoQueueVtbl *)of_the_glue(This))->AddMessage(This, Producer, Category, Severity, ID, pDescription);
    handing_out("IDXGIInfoQueue::AddMessage");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGIInfoQueue_AddApplicationMessage(void *This, int32_t Severity, void * pDescription) {
    giving("IDXGIInfoQueue::AddApplicationMessage");
    VALUE("This", note_object(This));
    VALUE("Severity", note_signed(Severity));
    VALUE("pDescription", note_text(pDescription));
    int32_t answer = ((const IDXGIInfoQueueVtbl *)of_the_glue(This))->AddApplicationMessage(This, Severity, pDescription);
    handing_out("IDXGIInfoQueue::AddApplicationMessage");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGIInfoQueue_SetBreakOnCategory(void *This, GUID Producer, int32_t Category, int32_t bEnable) {
    giving("IDXGIInfoQueue::SetBreakOnCategory");
    VALUE("This", note_object(This));
    VALUE("Producer", note_id(&Producer));
    VALUE("Category", note_signed(Category));
    VALUE("bEnable", note_signed(bEnable));
    int32_t answer = ((const IDXGIInfoQueueVtbl *)of_the_glue(This))->SetBreakOnCategory(This, Producer, Category, bEnable);
    handing_out("IDXGIInfoQueue::SetBreakOnCategory");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGIInfoQueue_SetBreakOnSeverity(void *This, GUID Producer, int32_t Severity, int32_t bEnable) {
    giving("IDXGIInfoQueue::SetBreakOnSeverity");
    VALUE("This", note_object(This));
    VALUE("Producer", note_id(&Producer));
    VALUE("Severity", note_signed(Severity));
    VALUE("bEnable", note_signed(bEnable));
    int32_t answer = ((const IDXGIInfoQueueVtbl *)of_the_glue(This))->SetBreakOnSeverity(This, Producer, Severity, bEnable);
    handing_out("IDXGIInfoQueue::SetBreakOnSeverity");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGIInfoQueue_SetBreakOnID(void *This, GUID Producer, int32_t ID, int32_t bEnable) {
    giving("IDXGIInfoQueue::SetBreakOnID");
    VALUE("This", note_object(This));
    VALUE("Producer", note_id(&Producer));
    VALUE("ID", note_signed(ID));
    VALUE("bEnable", note_signed(bEnable));
    int32_t answer = ((const IDXGIInfoQueueVtbl *)of_the_glue(This))->SetBreakOnID(This, Producer, ID, bEnable);
    handing_out("IDXGIInfoQueue::SetBreakOnID");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGIInfoQueue_GetBreakOnCategory(void *This, GUID Producer, int32_t Category) {
    giving("IDXGIInfoQueue::GetBreakOnCategory");
    VALUE("This", note_object(This));
    VALUE("Producer", note_id(&Producer));
    VALUE("Category", note_signed(Category));
    int32_t answer = ((const IDXGIInfoQueueVtbl *)of_the_glue(This))->GetBreakOnCategory(This, Producer, Category);
    handing_out("IDXGIInfoQueue::GetBreakOnCategory");
    VALUE("return", note_signed(answer));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGIInfoQueue_GetBreakOnSeverity(void *This, GUID Producer, int32_t Severity) {
    giving("IDXGIInfoQueue::GetBreakOnSeverity");
    VALUE("This", note_object(This));
    VALUE("Producer", note_id(&Producer));
    VALUE("Severity", note_signed(Severity));
    int32_t answer = ((const IDXGIInfoQueueVtbl *)of_the_glue(This))->GetBreakOnSeverity(This, Producer, Severity);
    handing_out("IDXGIInfoQueue::GetBreakOnSeverity");
    VALUE("return", note_signed(answer));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGIInfoQueue_GetBreakOnID(void *This, GUID Producer, int32_t ID) {
    giving("IDXGIInfoQueue::GetBreakOnID");
    VALUE("This", note_object(This));
    VALUE("Producer", note_id(&Producer));
    VALUE("ID", note_signed(ID));
    int32_t answer = ((const IDXGIInfoQueueVtbl *)of_the_glue(This))->GetBreakOnID(This, Producer, ID);
    handing_out("IDXGIInfoQueue::GetBreakOnID");
    VALUE("return", note_signed(answer));
    return answer;
}

static void STDMETHODCALLTYPE between_IDXGIInfoQueue_SetMuteDebugOutput(void *This, GUID Producer, int32_t bMute) {
    giving("IDXGIInfoQueue::SetMuteDebugOutput");
    VALUE("This", note_object(This));
    VALUE("Producer", note_id(&Producer));
    VALUE("bMute", note_signed(bMute));
    ((const IDXGIInfoQueueVtbl *)of_the_glue(This))->SetMuteDebugOutput(This, Producer, bMute);
    handing_out("IDXGIInfoQueue::SetMuteDebugOutput");
}

static int32_t STDMETHODCALLTYPE between_IDXGIInfoQueue_GetMuteDebugOutput(void *This, GUID Producer) {
    giving("IDXGIInfoQueue::GetMuteDebugOutput");
    VALUE("This", note_object(This));
    VALUE("Producer", note_id(&Producer));
    int32_t answer = ((const IDXGIInfoQueueVtbl *)of_the_glue(This))->GetMuteDebugOutput(This, Producer);
    handing_out("IDXGIInfoQueue::GetMuteDebugOutput");
    VALUE("return", note_signed(answer));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGIObject_SetPrivateData(void *This, void * Name, uint32_t DataSize, void * pData) {
    giving("IDXGIObject::SetPrivateData");
    VALUE("This", note_object(This));
    ONE("Name", Name, note_id(&((const GUID *)Name)[0]));
    VALUE("DataSize", note_unsigned(DataSize));
    EACH("pData", pData, DataSize, note_unsigned(((const uint8_t *)pData)[at]));
    int32_t answer = ((const IDXGIObjectVtbl *)of_the_glue(This))->SetPrivateData(This, Name, DataSize, pData);
    handing_out("IDXGIObject::SetPrivateData");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGIObject_SetPrivateDataInterface(void *This, void * Name, void * pUnknown) {
    giving("IDXGIObject::SetPrivateDataInterface");
    VALUE("This", note_object(This));
    ONE("Name", Name, note_id(&((const GUID *)Name)[0]));
    VALUE("pUnknown", note_object(pUnknown));
    int32_t answer = ((const IDXGIObjectVtbl *)of_the_glue(This))->SetPrivateDataInterface(This, Name, pUnknown);
    handing_out("IDXGIObject::SetPrivateDataInterface");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGIObject_GetPrivateData(void *This, void * Name, void * pDataSize, void * pData) {
    giving("IDXGIObject::GetPrivateData");
    VALUE("This", note_object(This));
    ONE("Name", Name, note_id(&((const GUID *)Name)[0]));
    ONE("pDataSize", pDataSize, note_unsigned(((const uint32_t *)pDataSize)[0]));
    ROOM("pData", pData, COUNT_AT(pDataSize));
    int32_t answer = ((const IDXGIObjectVtbl *)of_the_glue(This))->GetPrivateData(This, Name, pDataSize, pData);
    handing_out("IDXGIObject::GetPrivateData");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("pDataSize", pDataSize, note_unsigned(((const uint32_t *)pDataSize)[0]));
    EACH("pData", pData, COUNT_AT(pDataSize), note_unsigned(((const uint8_t *)pData)[at]));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGIObject_GetParent(void *This, void * riid, void * ppParent) {
    giving("IDXGIObject::GetParent");
    VALUE("This", note_object(This));
    ONE("riid", riid, note_id(&((const GUID *)riid)[0]));
    int32_t answer = ((const IDXGIObjectVtbl *)of_the_glue(This))->GetParent(This, riid, ppParent);
    handing_out("IDXGIObject::GetParent");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("ppParent", ppParent, note_object(((void *const *)ppParent)[0]));
    ADOPT(ppParent, 1, riid);
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGISwapChainMedia_GetFrameStatisticsMedia(void *This, void * pStats) {
    giving("IDXGISwapChainMedia::GetFrameStatisticsMedia");
    VALUE("This", note_object(This));
    int32_t answer = ((const IDXGISwapChainMediaVtbl *)of_the_glue(This))->GetFrameStatisticsMedia(This, pStats);
    handing_out("IDXGISwapChainMedia::GetFrameStatisticsMedia");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("pStats", pStats, read_DXGI_FRAME_STATISTICS_MEDIA(&((const DXGI_FRAME_STATISTICS_MEDIA *)pStats)[0]));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGISwapChainMedia_SetPresentDuration(void *This, uint32_t Duration) {
    giving("IDXGISwapChainMedia::SetPresentDuration");
    VALUE("This", note_object(This));
    VALUE("Duration", note_unsigned(Duration));
    int32_t answer = ((const IDXGISwapChainMediaVtbl *)of_the_glue(This))->SetPresentDuration(This, Duration);
    handing_out("IDXGISwapChainMedia::SetPresentDuration");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGISwapChainMedia_CheckPresentDurationSupport(void *This, uint32_t DesiredPresentDuration, void * pClosestSmallerPresentDuration, void * pClosestLargerPresentDuration) {
    giving("IDXGISwapChainMedia::CheckPresentDurationSupport");
    VALUE("This", note_object(This));
    VALUE("DesiredPresentDuration", note_unsigned(DesiredPresentDuration));
    int32_t answer = ((const IDXGISwapChainMediaVtbl *)of_the_glue(This))->CheckPresentDurationSupport(This, DesiredPresentDuration, pClosestSmallerPresentDuration, pClosestLargerPresentDuration);
    handing_out("IDXGISwapChainMedia::CheckPresentDurationSupport");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("pClosestSmallerPresentDuration", pClosestSmallerPresentDuration, note_unsigned(((const uint32_t *)pClosestSmallerPresentDuration)[0]));
    ONE("pClosestLargerPresentDuration", pClosestLargerPresentDuration, note_unsigned(((const uint32_t *)pClosestLargerPresentDuration)[0]));
    return answer;
}

static void STDMETHODCALLTYPE between_IDXGraphicsAnalysis_BeginCapture(void *This) {
    giving("IDXGraphicsAnalysis::BeginCapture");
    VALUE("This", note_object(This));
    ((const IDXGraphicsAnalysisVtbl *)of_the_glue(This))->BeginCapture(This);
    handing_out("IDXGraphicsAnalysis::BeginCapture");
}

static void STDMETHODCALLTYPE between_IDXGraphicsAnalysis_EndCapture(void *This) {
    giving("IDXGraphicsAnalysis::EndCapture");
    VALUE("This", note_object(This));
    ((const IDXGraphicsAnalysisVtbl *)of_the_glue(This))->EndCapture(This);
    handing_out("IDXGraphicsAnalysis::EndCapture");
}

static int32_t STDMETHODCALLTYPE between_IDXGIAdapter_EnumOutputs(void *This, uint32_t Output, void * ppOutput) {
    giving("IDXGIAdapter::EnumOutputs");
    VALUE("This", note_object(This));
    VALUE("Output", note_unsigned(Output));
    int32_t answer = ((const IDXGIAdapterVtbl *)of_the_glue(This))->EnumOutputs(This, Output, ppOutput);
    handing_out("IDXGIAdapter::EnumOutputs");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("ppOutput", ppOutput, note_object(((void *const *)ppOutput)[0]));
    ADOPT(ppOutput, 1, &IID_IDXGIOutput);
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGIAdapter_GetDesc(void *This, void * pDesc) {
    giving("IDXGIAdapter::GetDesc");
    VALUE("This", note_object(This));
    int32_t answer = ((const IDXGIAdapterVtbl *)of_the_glue(This))->GetDesc(This, pDesc);
    handing_out("IDXGIAdapter::GetDesc");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("pDesc", pDesc, read_DXGI_ADAPTER_DESC(&((const DXGI_ADAPTER_DESC *)pDesc)[0]));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGIAdapter_CheckInterfaceSupport(void *This, void * InterfaceName, void * pUMDVersion) {
    giving("IDXGIAdapter::CheckInterfaceSupport");
    VALUE("This", note_object(This));
    ONE("InterfaceName", InterfaceName, note_id(&((const GUID *)InterfaceName)[0]));
    int32_t answer = ((const IDXGIAdapterVtbl *)of_the_glue(This))->CheckInterfaceSupport(This, InterfaceName, pUMDVersion);
    handing_out("IDXGIAdapter::CheckInterfaceSupport");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("pUMDVersion", pUMDVersion, note_signed(((const int64_t *)pUMDVersion)[0]));
    return answer;
}

static void STDMETHODCALLTYPE between_IDXGIDebug1_EnableLeakTrackingForThread(void *This) {
    giving("IDXGIDebug1::EnableLeakTrackingForThread");
    VALUE("This", note_object(This));
    ((const IDXGIDebug1Vtbl *)of_the_glue(This))->EnableLeakTrackingForThread(This);
    handing_out("IDXGIDebug1::EnableLeakTrackingForThread");
}

static void STDMETHODCALLTYPE between_IDXGIDebug1_DisableLeakTrackingForThread(void *This) {
    giving("IDXGIDebug1::DisableLeakTrackingForThread");
    VALUE("This", note_object(This));
    ((const IDXGIDebug1Vtbl *)of_the_glue(This))->DisableLeakTrackingForThread(This);
    handing_out("IDXGIDebug1::DisableLeakTrackingForThread");
}

static int32_t STDMETHODCALLTYPE between_IDXGIDebug1_IsLeakTrackingEnabledForThread(void *This) {
    giving("IDXGIDebug1::IsLeakTrackingEnabledForThread");
    VALUE("This", note_object(This));
    int32_t answer = ((const IDXGIDebug1Vtbl *)of_the_glue(This))->IsLeakTrackingEnabledForThread(This);
    handing_out("IDXGIDebug1::IsLeakTrackingEnabledForThread");
    VALUE("return", note_signed(answer));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGIDevice_GetAdapter(void *This, void * pAdapter) {
    giving("IDXGIDevice::GetAdapter");
    VALUE("This", note_object(This));
    int32_t answer = ((const IDXGIDeviceVtbl *)of_the_glue(This))->GetAdapter(This, pAdapter);
    handing_out("IDXGIDevice::GetAdapter");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("pAdapter", pAdapter, note_object(((void *const *)pAdapter)[0]));
    ADOPT(pAdapter, 1, &IID_IDXGIAdapter);
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGIDevice_CreateSurface(void *This, void * pDesc, uint32_t NumSurfaces, uint32_t Usage, void * pSharedResource, void * ppSurface) {
    giving("IDXGIDevice::CreateSurface");
    VALUE("This", note_object(This));
    ONE("pDesc", pDesc, read_DXGI_SURFACE_DESC(&((const DXGI_SURFACE_DESC *)pDesc)[0]));
    VALUE("NumSurfaces", note_unsigned(NumSurfaces));
    VALUE("Usage", note_unsigned(Usage));
    ONE("pSharedResource", pSharedResource, read_DXGI_SHARED_RESOURCE(&((const DXGI_SHARED_RESOURCE *)pSharedResource)[0]));
    ROOM("ppSurface", ppSurface, NumSurfaces);
    int32_t answer = ((const IDXGIDeviceVtbl *)of_the_glue(This))->CreateSurface(This, pDesc, NumSurfaces, Usage, pSharedResource, ppSurface);
    handing_out("IDXGIDevice::CreateSurface");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    EACH("ppSurface", ppSurface, NumSurfaces, note_object(((void *const *)ppSurface)[at]));
    ADOPT(ppSurface, NumSurfaces, &IID_IDXGISurface);
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGIDevice_QueryResourceResidency(void *This, void * ppResources, void * pResidencyStatus, uint32_t NumResources) {
    giving("IDXGIDevice::QueryResourceResidency");
    VALUE("This", note_object(This));
    EACH("ppResources", ppResources, NumResources, note_object(((void *const *)ppResources)[at]));
    ROOM("pResidencyStatus", pResidencyStatus, NumResources);
    VALUE("NumResources", note_unsigned(NumResources));
    int32_t answer = ((const IDXGIDeviceVtbl *)of_the_glue(This))->QueryResourceResidency(This, ppResources, pResidencyStatus, NumResources);
    handing_out("IDXGIDevice::QueryResourceResidency");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    EACH("pResidencyStatus", pResidencyStatus, NumResources, note_signed(((const int32_t *)pResidencyStatus)[at]));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGIDevice_SetGPUThreadPriority(void *This, int32_t Priority) {
    giving("IDXGIDevice::SetGPUThreadPriority");
    VALUE("This", note_object(This));
    VALUE("Priority", note_signed(Priority));
    int32_t answer = ((const IDXGIDeviceVtbl *)of_the_glue(This))->SetGPUThreadPriority(This, Priority);
    handing_out("IDXGIDevice::SetGPUThreadPriority");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGIDevice_GetGPUThreadPriority(void *This, void * pPriority) {
    giving("IDXGIDevice::GetGPUThreadPriority");
    VALUE("This", note_object(This));
    int32_t answer = ((const IDXGIDeviceVtbl *)of_the_glue(This))->GetGPUThreadPriority(This, pPriority);
    handing_out("IDXGIDevice::GetGPUThreadPriority");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("pPriority", pPriority, note_signed(((const int32_t *)pPriority)[0]));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGIDeviceSubObject_GetDevice(void *This, void * riid, void * ppDevice) {
    giving("IDXGIDeviceSubObject::GetDevice");
    VALUE("This", note_object(This));
    ONE("riid", riid, note_id(&((const GUID *)riid)[0]));
    int32_t answer = ((const IDXGIDeviceSubObjectVtbl *)of_the_glue(This))->GetDevice(This, riid, ppDevice);
    handing_out("IDXGIDeviceSubObject::GetDevice");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("ppDevice", ppDevice, note_object(((void *const *)ppDevice)[0]));
    ADOPT(ppDevice, 1, riid);
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGIFactory_EnumAdapters(void *This, uint32_t Adapter, void * ppAdapter) {
    giving("IDXGIFactory::EnumAdapters");
    VALUE("This", note_object(This));
    VALUE("Adapter", note_unsigned(Adapter));
    int32_t answer = ((const IDXGIFactoryVtbl *)of_the_glue(This))->EnumAdapters(This, Adapter, ppAdapter);
    handing_out("IDXGIFactory::EnumAdapters");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("ppAdapter", ppAdapter, note_object(((void *const *)ppAdapter)[0]));
    ADOPT(ppAdapter, 1, &IID_IDXGIAdapter);
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGIFactory_MakeWindowAssociation(void *This, void * WindowHandle, uint32_t Flags) {
    giving("IDXGIFactory::MakeWindowAssociation");
    VALUE("This", note_object(This));
    VALUE("WindowHandle", note_unsigned((uintptr_t)WindowHandle));
    VALUE("Flags", note_unsigned(Flags));
    int32_t answer = ((const IDXGIFactoryVtbl *)of_the_glue(This))->MakeWindowAssociation(This, WindowHandle, Flags);
    handing_out("IDXGIFactory::MakeWindowAssociation");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGIFactory_GetWindowAssociation(void *This, void * pWindowHandle) {
    giving("IDXGIFactory::GetWindowAssociation");
    VALUE("This", note_object(This));
    int32_t answer = ((const IDXGIFactoryVtbl *)of_the_glue(This))->GetWindowAssociation(This, pWindowHandle);
    handing_out("IDXGIFactory::GetWindowAssociation");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("pWindowHandle", pWindowHandle, note_unsigned((uintptr_t)((void *const *)pWindowHandle)[0]));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGIFactory_CreateSwapChain(void *This, void * pDevice, void * pDesc, void * ppSwapChain) {
    giving("IDXGIFactory::CreateSwapChain");
    VALUE("This", note_object(This));
    VALUE("pDevice", note_object(pDevice));
    ONE("pDesc", pDesc, read_DXGI_SWAP_CHAIN_DESC(&((const DXGI_SWAP_CHAIN_DESC *)pDesc)[0]));
    int32_t answer = ((const IDXGIFactoryVtbl *)of_the_glue(This))->CreateSwapChain(This, pDevice, pDesc, ppSwapChain);
    handing_out("IDXGIFactory::CreateSwapChain");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("ppSwapChain", ppSwapChain, note_object(((void *const *)ppSwapChain)[0]));
    ADOPT(ppSwapChain, 1, &IID_IDXGISwapChain);
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGIFactory_CreateSoftwareAdapter(void *This, void * Module, void * ppAdapter) {
    giving("IDXGIFactory::CreateSoftwareAdapter");
    VALUE("This", note_object(This));
    VALUE("Module", note_unsigned((uintptr_t)Module));
    int32_t answer = ((const IDXGIFactoryVtbl *)of_the_glue(This))->CreateSoftwareAdapter(This, Module, ppAdapter);
    handing_out("IDXGIFactory::CreateSoftwareAdapter");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("ppAdapter", ppAdapter, note_object(((void *const *)ppAdapter)[0]));
    ADOPT(ppAdapter, 1, &IID_IDXGIAdapter);
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGIOutput_GetDesc(void *This, void * pDesc) {
    giving("IDXGIOutput::GetDesc");
    VALUE("This", note_object(This));
    int32_t answer = ((const IDXGIOutputVtbl *)of_the_glue(This))->GetDesc(This, pDesc);
    handing_out("IDXGIOutput::GetDesc");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("pDesc", pDesc, read_DXGI_OUTPUT_DESC(&((const DXGI_OUTPUT_DESC *)pDesc)[0]));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGIOutput_GetDisplayModeList(void *This, int32_t EnumFormat, uint32_t Flags, void * pNumModes, void * pDesc) {
    giving("IDXGIOutput::GetDisplayModeList");
    VALUE("This", note_object(This));
    VALUE("EnumFormat", note_signed(EnumFormat));
    VALUE("Flags", note_unsigned(Flags));
    ONE("pNumModes", pNumModes, note_unsigned(((const uint32_t *)pNumModes)[0]));
    ROOM("pDesc", pDesc, COUNT_AT(pNumModes));
    int32_t answer = ((const IDXGIOutputVtbl *)of_the_glue(This))->GetDisplayModeList(This, EnumFormat, Flags, pNumModes, pDesc);
    handing_out("IDXGIOutput::GetDisplayModeList");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("pNumModes", pNumModes, note_unsigned(((const uint32_t *)pNumModes)[0]));
    EACH("pDesc", pDesc, COUNT_AT(pNumModes), read_DXGI_MODE_DESC(&((const DXGI_MODE_DESC *)pDesc)[at]));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGIOutput_FindClosestMatchingMode(void *This, void * pModeToMatch, void * pClosestMatch, void * pConcernedDevice) {
    giving("IDXGIOutput::FindClosestMatchingMode");
    VALUE("This", note_object(This));
    ONE("pModeToMatch", pModeToMatch, read_DXGI_MODE_DESC(&((const DXGI_MODE_DESC *)pModeToMatch)[0]));
    VALUE("pConcernedDevice", note_object(pConcernedDevice));
    int32_t answer = ((const IDXGIOutputVtbl *)of_the_glue(This))->FindClosestMatchingMode(This, pModeToMatch, pClosestMatch, pConcernedDevice);
    handing_out("IDXGIOutput::FindClosestMatchingMode");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("pClosestMatch", pClosestMatch, read_DXGI_MODE_DESC(&((const DXGI_MODE_DESC *)pClosestMatch)[0]));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGIOutput_WaitForVBlank(void *This) {
    giving("IDXGIOutput::WaitForVBlank");
    VALUE("This", note_object(This));
    int32_t answer = ((const IDXGIOutputVtbl *)of_the_glue(This))->WaitForVBlank(This);
    handing_out("IDXGIOutput::WaitForVBlank");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGIOutput_TakeOwnership(void *This, void * pDevice, int32_t Exclusive) {
    giving("IDXGIOutput::TakeOwnership");
    VALUE("This", note_object(This));
    VALUE("pDevice", note_object(pDevice));
    VALUE("Exclusive", note_signed(Exclusive));
    int32_t answer = ((const IDXGIOutputVtbl *)of_the_glue(This))->TakeOwnership(This, pDevice, Exclusive);
    handing_out("IDXGIOutput::TakeOwnership");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static void STDMETHODCALLTYPE between_IDXGIOutput_ReleaseOwnership(void *This) {
    giving("IDXGIOutput::ReleaseOwnership");
    VALUE("This", note_object(This));
    ((const IDXGIOutputVtbl *)of_the_glue(This))->ReleaseOwnership(This);
    handing_out("IDXGIOutput::ReleaseOwnership");
}

static int32_t STDMETHODCALLTYPE between_IDXGIOutput_GetGammaControlCapabilities(void *This, void * pGammaCaps) {
    giving("IDXGIOutput::GetGammaControlCapabilities");
    VALUE("This", note_object(This));
    int32_t answer = ((const IDXGIOutputVtbl *)of_the_glue(This))->GetGammaControlCapabilities(This, pGammaCaps);
    handing_out("IDXGIOutput::GetGammaControlCapabilities");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("pGammaCaps", pGammaCaps, read_DXGI_GAMMA_CONTROL_CAPABILITIES(&((const DXGI_GAMMA_CONTROL_CAPABILITIES *)pGammaCaps)[0]));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGIOutput_SetGammaControl(void *This, void * pArray) {
    giving("IDXGIOutput::SetGammaControl");
    VALUE("This", note_object(This));
    ONE("pArray", pArray, read_DXGI_GAMMA_CONTROL(&((const DXGI_GAMMA_CONTROL *)pArray)[0]));
    int32_t answer = ((const IDXGIOutputVtbl *)of_the_glue(This))->SetGammaControl(This, pArray);
    handing_out("IDXGIOutput::SetGammaControl");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGIOutput_GetGammaControl(void *This, void * pArray) {
    giving("IDXGIOutput::GetGammaControl");
    VALUE("This", note_object(This));
    int32_t answer = ((const IDXGIOutputVtbl *)of_the_glue(This))->GetGammaControl(This, pArray);
    handing_out("IDXGIOutput::GetGammaControl");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("pArray", pArray, read_DXGI_GAMMA_CONTROL(&((const DXGI_GAMMA_CONTROL *)pArray)[0]));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGIOutput_SetDisplaySurface(void *This, void * pScanoutSurface) {
    giving("IDXGIOutput::SetDisplaySurface");
    VALUE("This", note_object(This));
    VALUE("pScanoutSurface", note_object(pScanoutSurface));
    int32_t answer = ((const IDXGIOutputVtbl *)of_the_glue(This))->SetDisplaySurface(This, pScanoutSurface);
    handing_out("IDXGIOutput::SetDisplaySurface");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGIOutput_GetDisplaySurfaceData(void *This, void * pDestination) {
    giving("IDXGIOutput::GetDisplaySurfaceData");
    VALUE("This", note_object(This));
    VALUE("pDestination", note_object(pDestination));
    int32_t answer = ((const IDXGIOutputVtbl *)of_the_glue(This))->GetDisplaySurfaceData(This, pDestination);
    handing_out("IDXGIOutput::GetDisplaySurfaceData");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGIOutput_GetFrameStatistics(void *This, void * pStats) {
    giving("IDXGIOutput::GetFrameStatistics");
    VALUE("This", note_object(This));
    int32_t answer = ((const IDXGIOutputVtbl *)of_the_glue(This))->GetFrameStatistics(This, pStats);
    handing_out("IDXGIOutput::GetFrameStatistics");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("pStats", pStats, read_DXGI_FRAME_STATISTICS(&((const DXGI_FRAME_STATISTICS *)pStats)[0]));
    return answer;
}

static void STDMETHODCALLTYPE between_IDXGIOutputDuplication_GetDesc(void *This, void * pDesc) {
    giving("IDXGIOutputDuplication::GetDesc");
    VALUE("This", note_object(This));
    ((const IDXGIOutputDuplicationVtbl *)of_the_glue(This))->GetDesc(This, pDesc);
    handing_out("IDXGIOutputDuplication::GetDesc");
    ONE("pDesc", pDesc, read_DXGI_OUTDUPL_DESC(&((const DXGI_OUTDUPL_DESC *)pDesc)[0]));
}

static int32_t STDMETHODCALLTYPE between_IDXGIOutputDuplication_AcquireNextFrame(void *This, uint32_t TimeoutInMilliseconds, void * pFrameInfo, void * ppDesktopResource) {
    giving("IDXGIOutputDuplication::AcquireNextFrame");
    VALUE("This", note_object(This));
    VALUE("TimeoutInMilliseconds", note_unsigned(TimeoutInMilliseconds));
    int32_t answer = ((const IDXGIOutputDuplicationVtbl *)of_the_glue(This))->AcquireNextFrame(This, TimeoutInMilliseconds, pFrameInfo, ppDesktopResource);
    handing_out("IDXGIOutputDuplication::AcquireNextFrame");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("pFrameInfo", pFrameInfo, read_DXGI_OUTDUPL_FRAME_INFO(&((const DXGI_OUTDUPL_FRAME_INFO *)pFrameInfo)[0]));
    ONE("ppDesktopResource", ppDesktopResource, note_object(((void *const *)ppDesktopResource)[0]));
    ADOPT(ppDesktopResource, 1, &IID_IDXGIResource);
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGIOutputDuplication_GetFrameDirtyRects(void *This, uint32_t DirtyRectsBufferSize, void * pDirtyRectsBuffer, void * pDirtyRectsBufferSizeRequired) {
    giving("IDXGIOutputDuplication::GetFrameDirtyRects");
    VALUE("This", note_object(This));
    VALUE("DirtyRectsBufferSize", note_unsigned(DirtyRectsBufferSize));
    ROOM("pDirtyRectsBuffer", pDirtyRectsBuffer, DirtyRectsBufferSize);
    int32_t answer = ((const IDXGIOutputDuplicationVtbl *)of_the_glue(This))->GetFrameDirtyRects(This, DirtyRectsBufferSize, pDirtyRectsBuffer, pDirtyRectsBufferSizeRequired);
    handing_out("IDXGIOutputDuplication::GetFrameDirtyRects");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    EACH("pDirtyRectsBuffer", pDirtyRectsBuffer, DirtyRectsBufferSize, read_RECT(&((const RECT *)pDirtyRectsBuffer)[at]));
    ONE("pDirtyRectsBufferSizeRequired", pDirtyRectsBufferSizeRequired, note_unsigned(((const uint32_t *)pDirtyRectsBufferSizeRequired)[0]));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGIOutputDuplication_GetFrameMoveRects(void *This, uint32_t MoveRectsBufferSize, void * pMoveRectBuffer, void * pMoveRectsBufferSizeRequired) {
    giving("IDXGIOutputDuplication::GetFrameMoveRects");
    VALUE("This", note_object(This));
    VALUE("MoveRectsBufferSize", note_unsigned(MoveRectsBufferSize));
    ROOM("pMoveRectBuffer", pMoveRectBuffer, MoveRectsBufferSize);
    int32_t answer = ((const IDXGIOutputDuplicationVtbl *)of_the_glue(This))->GetFrameMoveRects(This, MoveRectsBufferSize, pMoveRectBuffer, pMoveRectsBufferSizeRequired);
    handing_out("IDXGIOutputDuplication::GetFrameMoveRects");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    EACH("pMoveRectBuffer", pMoveRectBuffer, MoveRectsBufferSize, read_DXGI_OUTDUPL_MOVE_RECT(&((const DXGI_OUTDUPL_MOVE_RECT *)pMoveRectBuffer)[at]));
    ONE("pMoveRectsBufferSizeRequired", pMoveRectsBufferSizeRequired, note_unsigned(((const uint32_t *)pMoveRectsBufferSizeRequired)[0]));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGIOutputDuplication_GetFramePointerShape(void *This, uint32_t PointerShapeBufferSize, void * pPointerShapeBuffer, void * pPointerShapeBufferSizeRequired, void * pPointerShapeInfo) {
    giving("IDXGIOutputDuplication::GetFramePointerShape");
    VALUE("This", note_object(This));
    VALUE("PointerShapeBufferSize", note_unsigned(PointerShapeBufferSize));
    ROOM("pPointerShapeBuffer", pPointerShapeBuffer, PointerShapeBufferSize);
    int32_t answer = ((const IDXGIOutputDuplicationVtbl *)of_the_glue(This))->GetFramePointerShape(This, PointerShapeBufferSize, pPointerShapeBuffer, pPointerShapeBufferSizeRequired, pPointerShapeInfo);
    handing_out("IDXGIOutputDuplication::GetFramePointerShape");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    EACH("pPointerShapeBuffer", pPointerShapeBuffer, PointerShapeBufferSize, note_unsigned(((const uint8_t *)pPointerShapeBuffer)[at]));
    ONE("pPointerShapeBufferSizeRequired", pPointerShapeBufferSizeRequired, note_unsigned(((const uint32_t *)pPointerShapeBufferSizeRequired)[0]));
    ONE("pPointerShapeInfo", pPointerShapeInfo, read_DXGI_OUTDUPL_POINTER_SHAPE_INFO(&((const DXGI_OUTDUPL_POINTER_SHAPE_INFO *)pPointerShapeInfo)[0]));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGIOutputDuplication_MapDesktopSurface(void *This, void * pLockedRect) {
    giving("IDXGIOutputDuplication::MapDesktopSurface");
    VALUE("This", note_object(This));
    int32_t answer = ((const IDXGIOutputDuplicationVtbl *)of_the_glue(This))->MapDesktopSurface(This, pLockedRect);
    handing_out("IDXGIOutputDuplication::MapDesktopSurface");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("pLockedRect", pLockedRect, read_DXGI_MAPPED_RECT(&((const DXGI_MAPPED_RECT *)pLockedRect)[0]));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGIOutputDuplication_UnMapDesktopSurface(void *This) {
    giving("IDXGIOutputDuplication::UnMapDesktopSurface");
    VALUE("This", note_object(This));
    int32_t answer = ((const IDXGIOutputDuplicationVtbl *)of_the_glue(This))->UnMapDesktopSurface(This);
    handing_out("IDXGIOutputDuplication::UnMapDesktopSurface");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGIOutputDuplication_ReleaseFrame(void *This) {
    giving("IDXGIOutputDuplication::ReleaseFrame");
    VALUE("This", note_object(This));
    int32_t answer = ((const IDXGIOutputDuplicationVtbl *)of_the_glue(This))->ReleaseFrame(This);
    handing_out("IDXGIOutputDuplication::ReleaseFrame");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGIAdapter1_GetDesc1(void *This, void * pDesc) {
    giving("IDXGIAdapter1::GetDesc1");
    VALUE("This", note_object(This));
    int32_t answer = ((const IDXGIAdapter1Vtbl *)of_the_glue(This))->GetDesc1(This, pDesc);
    handing_out("IDXGIAdapter1::GetDesc1");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("pDesc", pDesc, read_DXGI_ADAPTER_DESC1(&((const DXGI_ADAPTER_DESC1 *)pDesc)[0]));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGIDevice1_SetMaximumFrameLatency(void *This, uint32_t MaxLatency) {
    giving("IDXGIDevice1::SetMaximumFrameLatency");
    VALUE("This", note_object(This));
    VALUE("MaxLatency", note_unsigned(MaxLatency));
    int32_t answer = ((const IDXGIDevice1Vtbl *)of_the_glue(This))->SetMaximumFrameLatency(This, MaxLatency);
    handing_out("IDXGIDevice1::SetMaximumFrameLatency");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGIDevice1_GetMaximumFrameLatency(void *This, void * pMaxLatency) {
    giving("IDXGIDevice1::GetMaximumFrameLatency");
    VALUE("This", note_object(This));
    int32_t answer = ((const IDXGIDevice1Vtbl *)of_the_glue(This))->GetMaximumFrameLatency(This, pMaxLatency);
    handing_out("IDXGIDevice1::GetMaximumFrameLatency");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("pMaxLatency", pMaxLatency, note_unsigned(((const uint32_t *)pMaxLatency)[0]));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGIFactory1_EnumAdapters1(void *This, uint32_t Adapter, void * ppAdapter) {
    giving("IDXGIFactory1::EnumAdapters1");
    VALUE("This", note_object(This));
    VALUE("Adapter", note_unsigned(Adapter));
    int32_t answer = ((const IDXGIFactory1Vtbl *)of_the_glue(This))->EnumAdapters1(This, Adapter, ppAdapter);
    handing_out("IDXGIFactory1::EnumAdapters1");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("ppAdapter", ppAdapter, note_object(((void *const *)ppAdapter)[0]));
    ADOPT(ppAdapter, 1, &IID_IDXGIAdapter1);
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGIFactory1_IsCurrent(void *This) {
    giving("IDXGIFactory1::IsCurrent");
    VALUE("This", note_object(This));
    int32_t answer = ((const IDXGIFactory1Vtbl *)of_the_glue(This))->IsCurrent(This);
    handing_out("IDXGIFactory1::IsCurrent");
    VALUE("return", note_signed(answer));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGIKeyedMutex_AcquireSync(void *This, uint64_t Key, uint32_t dwMilliseconds) {
    giving("IDXGIKeyedMutex::AcquireSync");
    VALUE("This", note_object(This));
    VALUE("Key", note_unsigned(Key));
    VALUE("dwMilliseconds", note_unsigned(dwMilliseconds));
    int32_t answer = ((const IDXGIKeyedMutexVtbl *)of_the_glue(This))->AcquireSync(This, Key, dwMilliseconds);
    handing_out("IDXGIKeyedMutex::AcquireSync");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGIKeyedMutex_ReleaseSync(void *This, uint64_t Key) {
    giving("IDXGIKeyedMutex::ReleaseSync");
    VALUE("This", note_object(This));
    VALUE("Key", note_unsigned(Key));
    int32_t answer = ((const IDXGIKeyedMutexVtbl *)of_the_glue(This))->ReleaseSync(This, Key);
    handing_out("IDXGIKeyedMutex::ReleaseSync");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGIOutput1_GetDisplayModeList1(void *This, int32_t EnumFormat, uint32_t Flags, void * pNumModes, void * pDesc) {
    giving("IDXGIOutput1::GetDisplayModeList1");
    VALUE("This", note_object(This));
    VALUE("EnumFormat", note_signed(EnumFormat));
    VALUE("Flags", note_unsigned(Flags));
    ONE("pNumModes", pNumModes, note_unsigned(((const uint32_t *)pNumModes)[0]));
    ROOM("pDesc", pDesc, COUNT_AT(pNumModes));
    int32_t answer = ((const IDXGIOutput1Vtbl *)of_the_glue(This))->GetDisplayModeList1(This, EnumFormat, Flags, pNumModes, pDesc);
    handing_out("IDXGIOutput1::GetDisplayModeList1");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("pNumModes", pNumModes, note_unsigned(((const uint32_t *)pNumModes)[0]));
    EACH("pDesc", pDesc, COUNT_AT(pNumModes), read_DXGI_MODE_DESC1(&((const DXGI_MODE_DESC1 *)pDesc)[at]));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGIOutput1_FindClosestMatchingMode1(void *This, void * pModeToMatch, void * pClosestMatch, void * pConcernedDevice) {
    giving("IDXGIOutput1::FindClosestMatchingMode1");
    VALUE("This", note_object(This));
    ONE("pModeToMatch", pModeToMatch, read_DXGI_MODE_DESC1(&((const DXGI_MODE_DESC1 *)pModeToMatch)[0]));
    VALUE("pConcernedDevice", note_object(pConcernedDevice));
    int32_t answer = ((const IDXGIOutput1Vtbl *)of_the_glue(This))->FindClosestMatchingMode1(This, pModeToMatch, pClosestMatch, pConcernedDevice);
    handing_out("IDXGIOutput1::FindClosestMatchingMode1");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("pClosestMatch", pClosestMatch, read_DXGI_MODE_DESC1(&((const DXGI_MODE_DESC1 *)pClosestMatch)[0]));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGIOutput1_GetDisplaySurfaceData1(void *This, void * pDestination) {
    giving("IDXGIOutput1::GetDisplaySurfaceData1");
    VALUE("This", note_object(This));
    VALUE("pDestination", note_object(pDestination));
    int32_t answer = ((const IDXGIOutput1Vtbl *)of_the_glue(This))->GetDisplaySurfaceData1(This, pDestination);
    handing_out("IDXGIOutput1::GetDisplaySurfaceData1");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGIOutput1_DuplicateOutput(void *This, void * pDevice, void * ppOutputDuplication) {
    giving("IDXGIOutput1::DuplicateOutput");
    VALUE("This", note_object(This));
    VALUE("pDevice", note_object(pDevice));
    int32_t answer = ((const IDXGIOutput1Vtbl *)of_the_glue(This))->DuplicateOutput(This, pDevice, ppOutputDuplication);
    handing_out("IDXGIOutput1::DuplicateOutput");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("ppOutputDuplication", ppOutputDuplication, note_object(((void *const *)ppOutputDuplication)[0]));
    ADOPT(ppOutputDuplication, 1, &IID_IDXGIOutputDuplication);
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGIResource_GetSharedHandle(void *This, void * pSharedHandle) {
    giving("IDXGIResource::GetSharedHandle");
    VALUE("This", note_object(This));
    int32_t answer = ((const IDXGIResourceVtbl *)of_the_glue(This))->GetSharedHandle(This, pSharedHandle);
    handing_out("IDXGIResource::GetSharedHandle");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("pSharedHandle", pSharedHandle, note_unsigned((uintptr_t)((void *const *)pSharedHandle)[0]));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGIResource_GetUsage(void *This, void * pUsage) {
    giving("IDXGIResource::GetUsage");
    VALUE("This", note_object(This));
    int32_t answer = ((const IDXGIResourceVtbl *)of_the_glue(This))->GetUsage(This, pUsage);
    handing_out("IDXGIResource::GetUsage");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("pUsage", pUsage, note_unsigned(((const uint32_t *)pUsage)[0]));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGIResource_SetEvictionPriority(void *This, uint32_t EvictionPriority) {
    giving("IDXGIResource::SetEvictionPriority");
    VALUE("This", note_object(This));
    VALUE("EvictionPriority", note_unsigned(EvictionPriority));
    int32_t answer = ((const IDXGIResourceVtbl *)of_the_glue(This))->SetEvictionPriority(This, EvictionPriority);
    handing_out("IDXGIResource::SetEvictionPriority");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGIResource_GetEvictionPriority(void *This, void * pEvictionPriority) {
    giving("IDXGIResource::GetEvictionPriority");
    VALUE("This", note_object(This));
    int32_t answer = ((const IDXGIResourceVtbl *)of_the_glue(This))->GetEvictionPriority(This, pEvictionPriority);
    handing_out("IDXGIResource::GetEvictionPriority");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("pEvictionPriority", pEvictionPriority, note_unsigned(((const uint32_t *)pEvictionPriority)[0]));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGISurface_GetDesc(void *This, void * pDesc) {
    giving("IDXGISurface::GetDesc");
    VALUE("This", note_object(This));
    int32_t answer = ((const IDXGISurfaceVtbl *)of_the_glue(This))->GetDesc(This, pDesc);
    handing_out("IDXGISurface::GetDesc");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("pDesc", pDesc, read_DXGI_SURFACE_DESC(&((const DXGI_SURFACE_DESC *)pDesc)[0]));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGISurface_Map(void *This, void * pLockedRect, uint32_t MapFlags) {
    giving("IDXGISurface::Map");
    VALUE("This", note_object(This));
    VALUE("MapFlags", note_unsigned(MapFlags));
    int32_t answer = ((const IDXGISurfaceVtbl *)of_the_glue(This))->Map(This, pLockedRect, MapFlags);
    handing_out("IDXGISurface::Map");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("pLockedRect", pLockedRect, read_DXGI_MAPPED_RECT(&((const DXGI_MAPPED_RECT *)pLockedRect)[0]));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGISurface_Unmap(void *This) {
    giving("IDXGISurface::Unmap");
    VALUE("This", note_object(This));
    int32_t answer = ((const IDXGISurfaceVtbl *)of_the_glue(This))->Unmap(This);
    handing_out("IDXGISurface::Unmap");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGISwapChain_Present(void *This, uint32_t SyncInterval, uint32_t Flags) {
    giving("IDXGISwapChain::Present");
    VALUE("This", note_object(This));
    VALUE("SyncInterval", note_unsigned(SyncInterval));
    VALUE("Flags", note_unsigned(Flags));
    int32_t answer = ((const IDXGISwapChainVtbl *)of_the_glue(This))->Present(This, SyncInterval, Flags);
    handing_out("IDXGISwapChain::Present");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGISwapChain_GetBuffer(void *This, uint32_t Buffer, void * riid, void * ppSurface) {
    giving("IDXGISwapChain::GetBuffer");
    VALUE("This", note_object(This));
    VALUE("Buffer", note_unsigned(Buffer));
    ONE("riid", riid, note_id(&((const GUID *)riid)[0]));
    int32_t answer = ((const IDXGISwapChainVtbl *)of_the_glue(This))->GetBuffer(This, Buffer, riid, ppSurface);
    handing_out("IDXGISwapChain::GetBuffer");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("ppSurface", ppSurface, note_object(((void *const *)ppSurface)[0]));
    ADOPT(ppSurface, 1, riid);
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGISwapChain_SetFullscreenState(void *This, int32_t Fullscreen, void * pTarget) {
    giving("IDXGISwapChain::SetFullscreenState");
    VALUE("This", note_object(This));
    VALUE("Fullscreen", note_signed(Fullscreen));
    VALUE("pTarget", note_object(pTarget));
    int32_t answer = ((const IDXGISwapChainVtbl *)of_the_glue(This))->SetFullscreenState(This, Fullscreen, pTarget);
    handing_out("IDXGISwapChain::SetFullscreenState");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGISwapChain_GetFullscreenState(void *This, void * pFullscreen, void * ppTarget) {
    giving("IDXGISwapChain::GetFullscreenState");
    VALUE("This", note_object(This));
    int32_t answer = ((const IDXGISwapChainVtbl *)of_the_glue(This))->GetFullscreenState(This, pFullscreen, ppTarget);
    handing_out("IDXGISwapChain::GetFullscreenState");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("pFullscreen", pFullscreen, note_signed(((const int32_t *)pFullscreen)[0]));
    ONE("ppTarget", ppTarget, note_object(((void *const *)ppTarget)[0]));
    ADOPT(ppTarget, 1, &IID_IDXGIOutput);
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGISwapChain_GetDesc(void *This, void * pDesc) {
    giving("IDXGISwapChain::GetDesc");
    VALUE("This", note_object(This));
    int32_t answer = ((const IDXGISwapChainVtbl *)of_the_glue(This))->GetDesc(This, pDesc);
    handing_out("IDXGISwapChain::GetDesc");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("pDesc", pDesc, read_DXGI_SWAP_CHAIN_DESC(&((const DXGI_SWAP_CHAIN_DESC *)pDesc)[0]));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGISwapChain_ResizeBuffers(void *This, uint32_t BufferCount, uint32_t Width, uint32_t Height, int32_t NewFormat, uint32_t SwapChainFlags) {
    giving("IDXGISwapChain::ResizeBuffers");
    VALUE("This", note_object(This));
    VALUE("BufferCount", note_unsigned(BufferCount));
    VALUE("Width", note_unsigned(Width));
    VALUE("Height", note_unsigned(Height));
    VALUE("NewFormat", note_signed(NewFormat));
    VALUE("SwapChainFlags", note_unsigned(SwapChainFlags));
    int32_t answer = ((const IDXGISwapChainVtbl *)of_the_glue(This))->ResizeBuffers(This, BufferCount, Width, Height, NewFormat, SwapChainFlags);
    handing_out("IDXGISwapChain::ResizeBuffers");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGISwapChain_ResizeTarget(void *This, void * pNewTargetParameters) {
    giving("IDXGISwapChain::ResizeTarget");
    VALUE("This", note_object(This));
    ONE("pNewTargetParameters", pNewTargetParameters, read_DXGI_MODE_DESC(&((const DXGI_MODE_DESC *)pNewTargetParameters)[0]));
    int32_t answer = ((const IDXGISwapChainVtbl *)of_the_glue(This))->ResizeTarget(This, pNewTargetParameters);
    handing_out("IDXGISwapChain::ResizeTarget");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGISwapChain_GetContainingOutput(void *This, void * ppOutput) {
    giving("IDXGISwapChain::GetContainingOutput");
    VALUE("This", note_object(This));
    int32_t answer = ((const IDXGISwapChainVtbl *)of_the_glue(This))->GetContainingOutput(This, ppOutput);
    handing_out("IDXGISwapChain::GetContainingOutput");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("ppOutput", ppOutput, note_object(((void *const *)ppOutput)[0]));
    ADOPT(ppOutput, 1, &IID_IDXGIOutput);
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGISwapChain_GetFrameStatistics(void *This, void * pStats) {
    giving("IDXGISwapChain::GetFrameStatistics");
    VALUE("This", note_object(This));
    int32_t answer = ((const IDXGISwapChainVtbl *)of_the_glue(This))->GetFrameStatistics(This, pStats);
    handing_out("IDXGISwapChain::GetFrameStatistics");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("pStats", pStats, read_DXGI_FRAME_STATISTICS(&((const DXGI_FRAME_STATISTICS *)pStats)[0]));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGISwapChain_GetLastPresentCount(void *This, void * pLastPresentCount) {
    giving("IDXGISwapChain::GetLastPresentCount");
    VALUE("This", note_object(This));
    int32_t answer = ((const IDXGISwapChainVtbl *)of_the_glue(This))->GetLastPresentCount(This, pLastPresentCount);
    handing_out("IDXGISwapChain::GetLastPresentCount");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("pLastPresentCount", pLastPresentCount, note_unsigned(((const uint32_t *)pLastPresentCount)[0]));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGIAdapter2_GetDesc2(void *This, void * pDesc) {
    giving("IDXGIAdapter2::GetDesc2");
    VALUE("This", note_object(This));
    int32_t answer = ((const IDXGIAdapter2Vtbl *)of_the_glue(This))->GetDesc2(This, pDesc);
    handing_out("IDXGIAdapter2::GetDesc2");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("pDesc", pDesc, read_DXGI_ADAPTER_DESC2(&((const DXGI_ADAPTER_DESC2 *)pDesc)[0]));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGIDevice2_OfferResources(void *This, uint32_t NumResources, void * ppResources, int32_t Priority) {
    giving("IDXGIDevice2::OfferResources");
    VALUE("This", note_object(This));
    VALUE("NumResources", note_unsigned(NumResources));
    EACH("ppResources", ppResources, NumResources, note_object(((void *const *)ppResources)[at]));
    VALUE("Priority", note_signed(Priority));
    int32_t answer = ((const IDXGIDevice2Vtbl *)of_the_glue(This))->OfferResources(This, NumResources, ppResources, Priority);
    handing_out("IDXGIDevice2::OfferResources");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGIDevice2_ReclaimResources(void *This, uint32_t NumResources, void * ppResources, void * pDiscarded) {
    giving("IDXGIDevice2::ReclaimResources");
    VALUE("This", note_object(This));
    VALUE("NumResources", note_unsigned(NumResources));
    EACH("ppResources", ppResources, NumResources, note_object(((void *const *)ppResources)[at]));
    ROOM("pDiscarded", pDiscarded, NumResources);
    int32_t answer = ((const IDXGIDevice2Vtbl *)of_the_glue(This))->ReclaimResources(This, NumResources, ppResources, pDiscarded);
    handing_out("IDXGIDevice2::ReclaimResources");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    EACH("pDiscarded", pDiscarded, NumResources, note_signed(((const int32_t *)pDiscarded)[at]));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGIDevice2_EnqueueSetEvent(void *This, void * hEvent) {
    giving("IDXGIDevice2::EnqueueSetEvent");
    VALUE("This", note_object(This));
    VALUE("hEvent", note_unsigned((uintptr_t)hEvent));
    int32_t answer = ((const IDXGIDevice2Vtbl *)of_the_glue(This))->EnqueueSetEvent(This, hEvent);
    handing_out("IDXGIDevice2::EnqueueSetEvent");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGIFactory2_IsWindowedStereoEnabled(void *This) {
    giving("IDXGIFactory2::IsWindowedStereoEnabled");
    VALUE("This", note_object(This));
    int32_t answer = ((const IDXGIFactory2Vtbl *)of_the_glue(This))->IsWindowedStereoEnabled(This);
    handing_out("IDXGIFactory2::IsWindowedStereoEnabled");
    VALUE("return", note_signed(answer));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGIFactory2_CreateSwapChainForHwnd(void *This, void * pDevice, void * hWnd, void * pDesc, void * pFullscreenDesc, void * pRestrictToOutput, void * ppSwapChain) {
    giving("IDXGIFactory2::CreateSwapChainForHwnd");
    VALUE("This", note_object(This));
    VALUE("pDevice", note_object(pDevice));
    VALUE("hWnd", note_unsigned((uintptr_t)hWnd));
    ONE("pDesc", pDesc, read_DXGI_SWAP_CHAIN_DESC1(&((const DXGI_SWAP_CHAIN_DESC1 *)pDesc)[0]));
    ONE("pFullscreenDesc", pFullscreenDesc, read_DXGI_SWAP_CHAIN_FULLSCREEN_DESC(&((const DXGI_SWAP_CHAIN_FULLSCREEN_DESC *)pFullscreenDesc)[0]));
    VALUE("pRestrictToOutput", note_object(pRestrictToOutput));
    int32_t answer = ((const IDXGIFactory2Vtbl *)of_the_glue(This))->CreateSwapChainForHwnd(This, pDevice, hWnd, pDesc, pFullscreenDesc, pRestrictToOutput, ppSwapChain);
    handing_out("IDXGIFactory2::CreateSwapChainForHwnd");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("ppSwapChain", ppSwapChain, note_object(((void *const *)ppSwapChain)[0]));
    ADOPT(ppSwapChain, 1, &IID_IDXGISwapChain1);
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGIFactory2_CreateSwapChainForCoreWindow(void *This, void * pDevice, void * pWindow, void * pDesc, void * pRestrictToOutput, void * ppSwapChain) {
    giving("IDXGIFactory2::CreateSwapChainForCoreWindow");
    VALUE("This", note_object(This));
    VALUE("pDevice", note_object(pDevice));
    VALUE("pWindow", note_object(pWindow));
    ONE("pDesc", pDesc, read_DXGI_SWAP_CHAIN_DESC1(&((const DXGI_SWAP_CHAIN_DESC1 *)pDesc)[0]));
    VALUE("pRestrictToOutput", note_object(pRestrictToOutput));
    int32_t answer = ((const IDXGIFactory2Vtbl *)of_the_glue(This))->CreateSwapChainForCoreWindow(This, pDevice, pWindow, pDesc, pRestrictToOutput, ppSwapChain);
    handing_out("IDXGIFactory2::CreateSwapChainForCoreWindow");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("ppSwapChain", ppSwapChain, note_object(((void *const *)ppSwapChain)[0]));
    ADOPT(ppSwapChain, 1, &IID_IDXGISwapChain1);
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGIFactory2_GetSharedResourceAdapterLuid(void *This, void * hResource, void * pLuid) {
    giving("IDXGIFactory2::GetSharedResourceAdapterLuid");
    VALUE("This", note_object(This));
    VALUE("hResource", note_unsigned((uintptr_t)hResource));
    int32_t answer = ((const IDXGIFactory2Vtbl *)of_the_glue(This))->GetSharedResourceAdapterLuid(This, hResource, pLuid);
    handing_out("IDXGIFactory2::GetSharedResourceAdapterLuid");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("pLuid", pLuid, read_LUID(&((const LUID *)pLuid)[0]));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGIFactory2_RegisterStereoStatusWindow(void *This, void * WindowHandle, uint32_t wMsg, void * pdwCookie) {
    giving("IDXGIFactory2::RegisterStereoStatusWindow");
    VALUE("This", note_object(This));
    VALUE("WindowHandle", note_unsigned((uintptr_t)WindowHandle));
    VALUE("wMsg", note_unsigned(wMsg));
    int32_t answer = ((const IDXGIFactory2Vtbl *)of_the_glue(This))->RegisterStereoStatusWindow(This, WindowHandle, wMsg, pdwCookie);
    handing_out("IDXGIFactory2::RegisterStereoStatusWindow");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("pdwCookie", pdwCookie, note_unsigned(((const uint32_t *)pdwCookie)[0]));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGIFactory2_RegisterStereoStatusEvent(void *This, void * hEvent, void * pdwCookie) {
    giving("IDXGIFactory2::RegisterStereoStatusEvent");
    VALUE("This", note_object(This));
    VALUE("hEvent", note_unsigned((uintptr_t)hEvent));
    int32_t answer = ((const IDXGIFactory2Vtbl *)of_the_glue(This))->RegisterStereoStatusEvent(This, hEvent, pdwCookie);
    handing_out("IDXGIFactory2::RegisterStereoStatusEvent");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("pdwCookie", pdwCookie, note_unsigned(((const uint32_t *)pdwCookie)[0]));
    return answer;
}

static void STDMETHODCALLTYPE between_IDXGIFactory2_UnregisterStereoStatus(void *This, uint32_t dwCookie) {
    giving("IDXGIFactory2::UnregisterStereoStatus");
    VALUE("This", note_object(This));
    VALUE("dwCookie", note_unsigned(dwCookie));
    ((const IDXGIFactory2Vtbl *)of_the_glue(This))->UnregisterStereoStatus(This, dwCookie);
    handing_out("IDXGIFactory2::UnregisterStereoStatus");
}

static int32_t STDMETHODCALLTYPE between_IDXGIFactory2_RegisterOcclusionStatusWindow(void *This, void * WindowHandle, uint32_t wMsg, void * pdwCookie) {
    giving("IDXGIFactory2::RegisterOcclusionStatusWindow");
    VALUE("This", note_object(This));
    VALUE("WindowHandle", note_unsigned((uintptr_t)WindowHandle));
    VALUE("wMsg", note_unsigned(wMsg));
    int32_t answer = ((const IDXGIFactory2Vtbl *)of_the_glue(This))->RegisterOcclusionStatusWindow(This, WindowHandle, wMsg, pdwCookie);
    handing_out("IDXGIFactory2::RegisterOcclusionStatusWindow");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("pdwCookie", pdwCookie, note_unsigned(((const uint32_t *)pdwCookie)[0]));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGIFactory2_RegisterOcclusionStatusEvent(void *This, void * hEvent, void * pdwCookie) {
    giving("IDXGIFactory2::RegisterOcclusionStatusEvent");
    VALUE("This", note_object(This));
    VALUE("hEvent", note_unsigned((uintptr_t)hEvent));
    int32_t answer = ((const IDXGIFactory2Vtbl *)of_the_glue(This))->RegisterOcclusionStatusEvent(This, hEvent, pdwCookie);
    handing_out("IDXGIFactory2::RegisterOcclusionStatusEvent");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("pdwCookie", pdwCookie, note_unsigned(((const uint32_t *)pdwCookie)[0]));
    return answer;
}

static void STDMETHODCALLTYPE between_IDXGIFactory2_UnregisterOcclusionStatus(void *This, uint32_t dwCookie) {
    giving("IDXGIFactory2::UnregisterOcclusionStatus");
    VALUE("This", note_object(This));
    VALUE("dwCookie", note_unsigned(dwCookie));
    ((const IDXGIFactory2Vtbl *)of_the_glue(This))->UnregisterOcclusionStatus(This, dwCookie);
    handing_out("IDXGIFactory2::UnregisterOcclusionStatus");
}

static int32_t STDMETHODCALLTYPE between_IDXGIFactory2_CreateSwapChainForComposition(void *This, void * pDevice, void * pDesc, void * pRestrictToOutput, void * ppSwapChain) {
    giving("IDXGIFactory2::CreateSwapChainForComposition");
    VALUE("This", note_object(This));
    VALUE("pDevice", note_object(pDevice));
    ONE("pDesc", pDesc, read_DXGI_SWAP_CHAIN_DESC1(&((const DXGI_SWAP_CHAIN_DESC1 *)pDesc)[0]));
    VALUE("pRestrictToOutput", note_object(pRestrictToOutput));
    int32_t answer = ((const IDXGIFactory2Vtbl *)of_the_glue(This))->CreateSwapChainForComposition(This, pDevice, pDesc, pRestrictToOutput, ppSwapChain);
    handing_out("IDXGIFactory2::CreateSwapChainForComposition");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("ppSwapChain", ppSwapChain, note_object(((void *const *)ppSwapChain)[0]));
    ADOPT(ppSwapChain, 1, &IID_IDXGISwapChain1);
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGIOutput2_SupportsOverlays(void *This) {
    giving("IDXGIOutput2::SupportsOverlays");
    VALUE("This", note_object(This));
    int32_t answer = ((const IDXGIOutput2Vtbl *)of_the_glue(This))->SupportsOverlays(This);
    handing_out("IDXGIOutput2::SupportsOverlays");
    VALUE("return", note_signed(answer));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGIResource1_CreateSubresourceSurface(void *This, uint32_t index, void * ppSurface) {
    giving("IDXGIResource1::CreateSubresourceSurface");
    VALUE("This", note_object(This));
    VALUE("index", note_unsigned(index));
    int32_t answer = ((const IDXGIResource1Vtbl *)of_the_glue(This))->CreateSubresourceSurface(This, index, ppSurface);
    handing_out("IDXGIResource1::CreateSubresourceSurface");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("ppSurface", ppSurface, note_object(((void *const *)ppSurface)[0]));
    ADOPT(ppSurface, 1, &IID_IDXGISurface2);
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGIResource1_CreateSharedHandle(void *This, void * pAttributes, uint32_t dwAccess, void * lpName, void * pHandle) {
    giving("IDXGIResource1::CreateSharedHandle");
    VALUE("This", note_object(This));
    ONE("pAttributes", pAttributes, read_SECURITY_ATTRIBUTES(&((const SECURITY_ATTRIBUTES *)pAttributes)[0]));
    VALUE("dwAccess", note_unsigned(dwAccess));
    VALUE("lpName", note_units(lpName));
    int32_t answer = ((const IDXGIResource1Vtbl *)of_the_glue(This))->CreateSharedHandle(This, pAttributes, dwAccess, lpName, pHandle);
    handing_out("IDXGIResource1::CreateSharedHandle");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("pHandle", pHandle, note_unsigned((uintptr_t)((void *const *)pHandle)[0]));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGISurface1_GetDC(void *This, int32_t Discard, void * phdc) {
    giving("IDXGISurface1::GetDC");
    VALUE("This", note_object(This));
    VALUE("Discard", note_signed(Discard));
    int32_t answer = ((const IDXGISurface1Vtbl *)of_the_glue(This))->GetDC(This, Discard, phdc);
    handing_out("IDXGISurface1::GetDC");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("phdc", phdc, note_unsigned((uintptr_t)((void *const *)phdc)[0]));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGISurface1_ReleaseDC(void *This, void * pDirtyRect) {
    giving("IDXGISurface1::ReleaseDC");
    VALUE("This", note_object(This));
    ONE("pDirtyRect", pDirtyRect, read_RECT(&((const RECT *)pDirtyRect)[0]));
    int32_t answer = ((const IDXGISurface1Vtbl *)of_the_glue(This))->ReleaseDC(This, pDirtyRect);
    handing_out("IDXGISurface1::ReleaseDC");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGISwapChain1_GetDesc1(void *This, void * pDesc) {
    giving("IDXGISwapChain1::GetDesc1");
    VALUE("This", note_object(This));
    int32_t answer = ((const IDXGISwapChain1Vtbl *)of_the_glue(This))->GetDesc1(This, pDesc);
    handing_out("IDXGISwapChain1::GetDesc1");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("pDesc", pDesc, read_DXGI_SWAP_CHAIN_DESC1(&((const DXGI_SWAP_CHAIN_DESC1 *)pDesc)[0]));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGISwapChain1_GetFullscreenDesc(void *This, void * pDesc) {
    giving("IDXGISwapChain1::GetFullscreenDesc");
    VALUE("This", note_object(This));
    int32_t answer = ((const IDXGISwapChain1Vtbl *)of_the_glue(This))->GetFullscreenDesc(This, pDesc);
    handing_out("IDXGISwapChain1::GetFullscreenDesc");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("pDesc", pDesc, read_DXGI_SWAP_CHAIN_FULLSCREEN_DESC(&((const DXGI_SWAP_CHAIN_FULLSCREEN_DESC *)pDesc)[0]));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGISwapChain1_GetHwnd(void *This, void * pHwnd) {
    giving("IDXGISwapChain1::GetHwnd");
    VALUE("This", note_object(This));
    int32_t answer = ((const IDXGISwapChain1Vtbl *)of_the_glue(This))->GetHwnd(This, pHwnd);
    handing_out("IDXGISwapChain1::GetHwnd");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("pHwnd", pHwnd, note_unsigned((uintptr_t)((void *const *)pHwnd)[0]));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGISwapChain1_GetCoreWindow(void *This, void * refiid, void * ppUnk) {
    giving("IDXGISwapChain1::GetCoreWindow");
    VALUE("This", note_object(This));
    ONE("refiid", refiid, note_id(&((const GUID *)refiid)[0]));
    int32_t answer = ((const IDXGISwapChain1Vtbl *)of_the_glue(This))->GetCoreWindow(This, refiid, ppUnk);
    handing_out("IDXGISwapChain1::GetCoreWindow");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("ppUnk", ppUnk, note_object(((void *const *)ppUnk)[0]));
    ADOPT(ppUnk, 1, refiid);
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGISwapChain1_Present1(void *This, uint32_t SyncInterval, uint32_t PresentFlags, void * pPresentParameters) {
    giving("IDXGISwapChain1::Present1");
    VALUE("This", note_object(This));
    VALUE("SyncInterval", note_unsigned(SyncInterval));
    VALUE("PresentFlags", note_unsigned(PresentFlags));
    ONE("pPresentParameters", pPresentParameters, read_DXGI_PRESENT_PARAMETERS(&((const DXGI_PRESENT_PARAMETERS *)pPresentParameters)[0]));
    int32_t answer = ((const IDXGISwapChain1Vtbl *)of_the_glue(This))->Present1(This, SyncInterval, PresentFlags, pPresentParameters);
    handing_out("IDXGISwapChain1::Present1");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGISwapChain1_IsTemporaryMonoSupported(void *This) {
    giving("IDXGISwapChain1::IsTemporaryMonoSupported");
    VALUE("This", note_object(This));
    int32_t answer = ((const IDXGISwapChain1Vtbl *)of_the_glue(This))->IsTemporaryMonoSupported(This);
    handing_out("IDXGISwapChain1::IsTemporaryMonoSupported");
    VALUE("return", note_signed(answer));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGISwapChain1_GetRestrictToOutput(void *This, void * ppRestrictToOutput) {
    giving("IDXGISwapChain1::GetRestrictToOutput");
    VALUE("This", note_object(This));
    int32_t answer = ((const IDXGISwapChain1Vtbl *)of_the_glue(This))->GetRestrictToOutput(This, ppRestrictToOutput);
    handing_out("IDXGISwapChain1::GetRestrictToOutput");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("ppRestrictToOutput", ppRestrictToOutput, note_object(((void *const *)ppRestrictToOutput)[0]));
    ADOPT(ppRestrictToOutput, 1, &IID_IDXGIOutput);
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGISwapChain1_SetBackgroundColor(void *This, void * pColor) {
    giving("IDXGISwapChain1::SetBackgroundColor");
    VALUE("This", note_object(This));
    ONE("pColor", pColor, read_DXGI_RGBA(&((const DXGI_RGBA *)pColor)[0]));
    int32_t answer = ((const IDXGISwapChain1Vtbl *)of_the_glue(This))->SetBackgroundColor(This, pColor);
    handing_out("IDXGISwapChain1::SetBackgroundColor");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGISwapChain1_GetBackgroundColor(void *This, void * pColor) {
    giving("IDXGISwapChain1::GetBackgroundColor");
    VALUE("This", note_object(This));
    int32_t answer = ((const IDXGISwapChain1Vtbl *)of_the_glue(This))->GetBackgroundColor(This, pColor);
    handing_out("IDXGISwapChain1::GetBackgroundColor");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("pColor", pColor, read_DXGI_RGBA(&((const DXGI_RGBA *)pColor)[0]));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGISwapChain1_SetRotation(void *This, int32_t Rotation) {
    giving("IDXGISwapChain1::SetRotation");
    VALUE("This", note_object(This));
    VALUE("Rotation", note_signed(Rotation));
    int32_t answer = ((const IDXGISwapChain1Vtbl *)of_the_glue(This))->SetRotation(This, Rotation);
    handing_out("IDXGISwapChain1::SetRotation");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGISwapChain1_GetRotation(void *This, void * pRotation) {
    giving("IDXGISwapChain1::GetRotation");
    VALUE("This", note_object(This));
    int32_t answer = ((const IDXGISwapChain1Vtbl *)of_the_glue(This))->GetRotation(This, pRotation);
    handing_out("IDXGISwapChain1::GetRotation");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("pRotation", pRotation, note_signed(((const int32_t *)pRotation)[0]));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGIAdapter3_RegisterHardwareContentProtectionTeardownStatusEvent(void *This, void * hEvent, void * pdwCookie) {
    giving("IDXGIAdapter3::RegisterHardwareContentProtectionTeardownStatusEvent");
    VALUE("This", note_object(This));
    VALUE("hEvent", note_unsigned((uintptr_t)hEvent));
    int32_t answer = ((const IDXGIAdapter3Vtbl *)of_the_glue(This))->RegisterHardwareContentProtectionTeardownStatusEvent(This, hEvent, pdwCookie);
    handing_out("IDXGIAdapter3::RegisterHardwareContentProtectionTeardownStatusEvent");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("pdwCookie", pdwCookie, note_unsigned(((const uint32_t *)pdwCookie)[0]));
    return answer;
}

static void STDMETHODCALLTYPE between_IDXGIAdapter3_UnregisterHardwareContentProtectionTeardownStatus(void *This, uint32_t dwCookie) {
    giving("IDXGIAdapter3::UnregisterHardwareContentProtectionTeardownStatus");
    VALUE("This", note_object(This));
    VALUE("dwCookie", note_unsigned(dwCookie));
    ((const IDXGIAdapter3Vtbl *)of_the_glue(This))->UnregisterHardwareContentProtectionTeardownStatus(This, dwCookie);
    handing_out("IDXGIAdapter3::UnregisterHardwareContentProtectionTeardownStatus");
}

static int32_t STDMETHODCALLTYPE between_IDXGIAdapter3_QueryVideoMemoryInfo(void *This, uint32_t NodeIndex, int32_t MemorySegmentGroup, void * pVideoMemoryInfo) {
    giving("IDXGIAdapter3::QueryVideoMemoryInfo");
    VALUE("This", note_object(This));
    VALUE("NodeIndex", note_unsigned(NodeIndex));
    VALUE("MemorySegmentGroup", note_signed(MemorySegmentGroup));
    int32_t answer = ((const IDXGIAdapter3Vtbl *)of_the_glue(This))->QueryVideoMemoryInfo(This, NodeIndex, MemorySegmentGroup, pVideoMemoryInfo);
    handing_out("IDXGIAdapter3::QueryVideoMemoryInfo");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("pVideoMemoryInfo", pVideoMemoryInfo, read_DXGI_QUERY_VIDEO_MEMORY_INFO(&((const DXGI_QUERY_VIDEO_MEMORY_INFO *)pVideoMemoryInfo)[0]));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGIAdapter3_SetVideoMemoryReservation(void *This, uint32_t NodeIndex, int32_t MemorySegmentGroup, uint64_t Reservation) {
    giving("IDXGIAdapter3::SetVideoMemoryReservation");
    VALUE("This", note_object(This));
    VALUE("NodeIndex", note_unsigned(NodeIndex));
    VALUE("MemorySegmentGroup", note_signed(MemorySegmentGroup));
    VALUE("Reservation", note_unsigned(Reservation));
    int32_t answer = ((const IDXGIAdapter3Vtbl *)of_the_glue(This))->SetVideoMemoryReservation(This, NodeIndex, MemorySegmentGroup, Reservation);
    handing_out("IDXGIAdapter3::SetVideoMemoryReservation");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGIAdapter3_RegisterVideoMemoryBudgetChangeNotificationEvent(void *This, void * hEvent, void * pdwCookie) {
    giving("IDXGIAdapter3::RegisterVideoMemoryBudgetChangeNotificationEvent");
    VALUE("This", note_object(This));
    VALUE("hEvent", note_unsigned((uintptr_t)hEvent));
    int32_t answer = ((const IDXGIAdapter3Vtbl *)of_the_glue(This))->RegisterVideoMemoryBudgetChangeNotificationEvent(This, hEvent, pdwCookie);
    handing_out("IDXGIAdapter3::RegisterVideoMemoryBudgetChangeNotificationEvent");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("pdwCookie", pdwCookie, note_unsigned(((const uint32_t *)pdwCookie)[0]));
    return answer;
}

static void STDMETHODCALLTYPE between_IDXGIAdapter3_UnregisterVideoMemoryBudgetChangeNotification(void *This, uint32_t dwCookie) {
    giving("IDXGIAdapter3::UnregisterVideoMemoryBudgetChangeNotification");
    VALUE("This", note_object(This));
    VALUE("dwCookie", note_unsigned(dwCookie));
    ((const IDXGIAdapter3Vtbl *)of_the_glue(This))->UnregisterVideoMemoryBudgetChangeNotification(This, dwCookie);
    handing_out("IDXGIAdapter3::UnregisterVideoMemoryBudgetChangeNotification");
}

static void STDMETHODCALLTYPE between_IDXGIDevice3_Trim(void *This) {
    giving("IDXGIDevice3::Trim");
    VALUE("This", note_object(This));
    ((const IDXGIDevice3Vtbl *)of_the_glue(This))->Trim(This);
    handing_out("IDXGIDevice3::Trim");
}

static uint32_t STDMETHODCALLTYPE between_IDXGIFactory3_GetCreationFlags(void *This) {
    giving("IDXGIFactory3::GetCreationFlags");
    VALUE("This", note_object(This));
    uint32_t answer = ((const IDXGIFactory3Vtbl *)of_the_glue(This))->GetCreationFlags(This);
    handing_out("IDXGIFactory3::GetCreationFlags");
    VALUE("return", note_unsigned(answer));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGIOutput3_CheckOverlaySupport(void *This, int32_t EnumFormat, void * pConcernedDevice, void * pFlags) {
    giving("IDXGIOutput3::CheckOverlaySupport");
    VALUE("This", note_object(This));
    VALUE("EnumFormat", note_signed(EnumFormat));
    VALUE("pConcernedDevice", note_object(pConcernedDevice));
    int32_t answer = ((const IDXGIOutput3Vtbl *)of_the_glue(This))->CheckOverlaySupport(This, EnumFormat, pConcernedDevice, pFlags);
    handing_out("IDXGIOutput3::CheckOverlaySupport");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("pFlags", pFlags, note_unsigned(((const uint32_t *)pFlags)[0]));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGISurface2_GetResource(void *This, void * riid, void * ppParentResource, void * pSubresourceIndex) {
    giving("IDXGISurface2::GetResource");
    VALUE("This", note_object(This));
    ONE("riid", riid, note_id(&((const GUID *)riid)[0]));
    int32_t answer = ((const IDXGISurface2Vtbl *)of_the_glue(This))->GetResource(This, riid, ppParentResource, pSubresourceIndex);
    handing_out("IDXGISurface2::GetResource");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("ppParentResource", ppParentResource, note_object(((void *const *)ppParentResource)[0]));
    ADOPT(ppParentResource, 1, riid);
    ONE("pSubresourceIndex", pSubresourceIndex, note_unsigned(((const uint32_t *)pSubresourceIndex)[0]));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGISwapChain2_SetSourceSize(void *This, uint32_t Width, uint32_t Height) {
    giving("IDXGISwapChain2::SetSourceSize");
    VALUE("This", note_object(This));
    VALUE("Width", note_unsigned(Width));
    VALUE("Height", note_unsigned(Height));
    int32_t answer = ((const IDXGISwapChain2Vtbl *)of_the_glue(This))->SetSourceSize(This, Width, Height);
    handing_out("IDXGISwapChain2::SetSourceSize");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGISwapChain2_GetSourceSize(void *This, void * pWidth, void * pHeight) {
    giving("IDXGISwapChain2::GetSourceSize");
    VALUE("This", note_object(This));
    int32_t answer = ((const IDXGISwapChain2Vtbl *)of_the_glue(This))->GetSourceSize(This, pWidth, pHeight);
    handing_out("IDXGISwapChain2::GetSourceSize");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("pWidth", pWidth, note_unsigned(((const uint32_t *)pWidth)[0]));
    ONE("pHeight", pHeight, note_unsigned(((const uint32_t *)pHeight)[0]));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGISwapChain2_SetMaximumFrameLatency(void *This, uint32_t MaxLatency) {
    giving("IDXGISwapChain2::SetMaximumFrameLatency");
    VALUE("This", note_object(This));
    VALUE("MaxLatency", note_unsigned(MaxLatency));
    int32_t answer = ((const IDXGISwapChain2Vtbl *)of_the_glue(This))->SetMaximumFrameLatency(This, MaxLatency);
    handing_out("IDXGISwapChain2::SetMaximumFrameLatency");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGISwapChain2_GetMaximumFrameLatency(void *This, void * pMaxLatency) {
    giving("IDXGISwapChain2::GetMaximumFrameLatency");
    VALUE("This", note_object(This));
    int32_t answer = ((const IDXGISwapChain2Vtbl *)of_the_glue(This))->GetMaximumFrameLatency(This, pMaxLatency);
    handing_out("IDXGISwapChain2::GetMaximumFrameLatency");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("pMaxLatency", pMaxLatency, note_unsigned(((const uint32_t *)pMaxLatency)[0]));
    return answer;
}

static void * STDMETHODCALLTYPE between_IDXGISwapChain2_GetFrameLatencyWaitableObject(void *This) {
    giving("IDXGISwapChain2::GetFrameLatencyWaitableObject");
    VALUE("This", note_object(This));
    void * answer = ((const IDXGISwapChain2Vtbl *)of_the_glue(This))->GetFrameLatencyWaitableObject(This);
    handing_out("IDXGISwapChain2::GetFrameLatencyWaitableObject");
    VALUE("return", note_unsigned((uintptr_t)answer));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGISwapChain2_SetMatrixTransform(void *This, void * pMatrix) {
    giving("IDXGISwapChain2::SetMatrixTransform");
    VALUE("This", note_object(This));
    ONE("pMatrix", pMatrix, read_DXGI_MATRIX_3X2_F(&((const DXGI_MATRIX_3X2_F *)pMatrix)[0]));
    int32_t answer = ((const IDXGISwapChain2Vtbl *)of_the_glue(This))->SetMatrixTransform(This, pMatrix);
    handing_out("IDXGISwapChain2::SetMatrixTransform");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGISwapChain2_GetMatrixTransform(void *This, void * pMatrix) {
    giving("IDXGISwapChain2::GetMatrixTransform");
    VALUE("This", note_object(This));
    int32_t answer = ((const IDXGISwapChain2Vtbl *)of_the_glue(This))->GetMatrixTransform(This, pMatrix);
    handing_out("IDXGISwapChain2::GetMatrixTransform");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("pMatrix", pMatrix, read_DXGI_MATRIX_3X2_F(&((const DXGI_MATRIX_3X2_F *)pMatrix)[0]));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGIAdapter4_GetDesc3(void *This, void * pDesc) {
    giving("IDXGIAdapter4::GetDesc3");
    VALUE("This", note_object(This));
    int32_t answer = ((const IDXGIAdapter4Vtbl *)of_the_glue(This))->GetDesc3(This, pDesc);
    handing_out("IDXGIAdapter4::GetDesc3");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("pDesc", pDesc, read_DXGI_ADAPTER_DESC3(&((const DXGI_ADAPTER_DESC3 *)pDesc)[0]));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGIDevice4_OfferResources1(void *This, uint32_t NumResources, void * ppResources, int32_t Priority, uint32_t Flags) {
    giving("IDXGIDevice4::OfferResources1");
    VALUE("This", note_object(This));
    VALUE("NumResources", note_unsigned(NumResources));
    EACH("ppResources", ppResources, NumResources, note_object(((void *const *)ppResources)[at]));
    VALUE("Priority", note_signed(Priority));
    VALUE("Flags", note_unsigned(Flags));
    int32_t answer = ((const IDXGIDevice4Vtbl *)of_the_glue(This))->OfferResources1(This, NumResources, ppResources, Priority, Flags);
    handing_out("IDXGIDevice4::OfferResources1");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGIDevice4_ReclaimResources1(void *This, uint32_t NumResources, void * ppResources, void * pResults) {
    giving("IDXGIDevice4::ReclaimResources1");
    VALUE("This", note_object(This));
    VALUE("NumResources", note_unsigned(NumResources));
    EACH("ppResources", ppResources, NumResources, note_object(((void *const *)ppResources)[at]));
    ROOM("pResults", pResults, NumResources);
    int32_t answer = ((const IDXGIDevice4Vtbl *)of_the_glue(This))->ReclaimResources1(This, NumResources, ppResources, pResults);
    handing_out("IDXGIDevice4::ReclaimResources1");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    EACH("pResults", pResults, NumResources, note_signed(((const int32_t *)pResults)[at]));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGIFactory4_EnumAdapterByLuid(void *This, LUID AdapterLuid, void * riid, void * ppvAdapter) {
    giving("IDXGIFactory4::EnumAdapterByLuid");
    VALUE("This", note_object(This));
    VALUE("AdapterLuid", read_LUID(&AdapterLuid));
    ONE("riid", riid, note_id(&((const GUID *)riid)[0]));
    int32_t answer = ((const IDXGIFactory4Vtbl *)of_the_glue(This))->EnumAdapterByLuid(This, AdapterLuid, riid, ppvAdapter);
    handing_out("IDXGIFactory4::EnumAdapterByLuid");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("ppvAdapter", ppvAdapter, note_object(((void *const *)ppvAdapter)[0]));
    ADOPT(ppvAdapter, 1, riid);
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGIFactory4_EnumWarpAdapter(void *This, void * riid, void * ppvAdapter) {
    giving("IDXGIFactory4::EnumWarpAdapter");
    VALUE("This", note_object(This));
    ONE("riid", riid, note_id(&((const GUID *)riid)[0]));
    int32_t answer = ((const IDXGIFactory4Vtbl *)of_the_glue(This))->EnumWarpAdapter(This, riid, ppvAdapter);
    handing_out("IDXGIFactory4::EnumWarpAdapter");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("ppvAdapter", ppvAdapter, note_object(((void *const *)ppvAdapter)[0]));
    ADOPT(ppvAdapter, 1, riid);
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGIOutput4_CheckOverlayColorSpaceSupport(void *This, int32_t Format, int32_t ColorSpace, void * pConcernedDevice, void * pFlags) {
    giving("IDXGIOutput4::CheckOverlayColorSpaceSupport");
    VALUE("This", note_object(This));
    VALUE("Format", note_signed(Format));
    VALUE("ColorSpace", note_signed(ColorSpace));
    VALUE("pConcernedDevice", note_object(pConcernedDevice));
    int32_t answer = ((const IDXGIOutput4Vtbl *)of_the_glue(This))->CheckOverlayColorSpaceSupport(This, Format, ColorSpace, pConcernedDevice, pFlags);
    handing_out("IDXGIOutput4::CheckOverlayColorSpaceSupport");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("pFlags", pFlags, note_unsigned(((const uint32_t *)pFlags)[0]));
    return answer;
}

static uint32_t STDMETHODCALLTYPE between_IDXGISwapChain3_GetCurrentBackBufferIndex(void *This) {
    giving("IDXGISwapChain3::GetCurrentBackBufferIndex");
    VALUE("This", note_object(This));
    uint32_t answer = ((const IDXGISwapChain3Vtbl *)of_the_glue(This))->GetCurrentBackBufferIndex(This);
    handing_out("IDXGISwapChain3::GetCurrentBackBufferIndex");
    VALUE("return", note_unsigned(answer));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGISwapChain3_CheckColorSpaceSupport(void *This, int32_t ColorSpace, void * pColorSpaceSupport) {
    giving("IDXGISwapChain3::CheckColorSpaceSupport");
    VALUE("This", note_object(This));
    VALUE("ColorSpace", note_signed(ColorSpace));
    int32_t answer = ((const IDXGISwapChain3Vtbl *)of_the_glue(This))->CheckColorSpaceSupport(This, ColorSpace, pColorSpaceSupport);
    handing_out("IDXGISwapChain3::CheckColorSpaceSupport");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("pColorSpaceSupport", pColorSpaceSupport, note_unsigned(((const uint32_t *)pColorSpaceSupport)[0]));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGISwapChain3_SetColorSpace1(void *This, int32_t ColorSpace) {
    giving("IDXGISwapChain3::SetColorSpace1");
    VALUE("This", note_object(This));
    VALUE("ColorSpace", note_signed(ColorSpace));
    int32_t answer = ((const IDXGISwapChain3Vtbl *)of_the_glue(This))->SetColorSpace1(This, ColorSpace);
    handing_out("IDXGISwapChain3::SetColorSpace1");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGISwapChain3_ResizeBuffers1(void *This, uint32_t BufferCount, uint32_t Width, uint32_t Height, int32_t Format, uint32_t SwapChainFlags, void * pCreationNodeMask, void * ppPresentQueue) {
    giving("IDXGISwapChain3::ResizeBuffers1");
    VALUE("This", note_object(This));
    VALUE("BufferCount", note_unsigned(BufferCount));
    VALUE("Width", note_unsigned(Width));
    VALUE("Height", note_unsigned(Height));
    VALUE("Format", note_signed(Format));
    VALUE("SwapChainFlags", note_unsigned(SwapChainFlags));
    EACH("pCreationNodeMask", pCreationNodeMask, BufferCount, note_unsigned(((const uint32_t *)pCreationNodeMask)[at]));
    EACH("ppPresentQueue", ppPresentQueue, BufferCount, note_object(((void *const *)ppPresentQueue)[at]));
    int32_t answer = ((const IDXGISwapChain3Vtbl *)of_the_glue(This))->ResizeBuffers1(This, BufferCount, Width, Height, Format, SwapChainFlags, pCreationNodeMask, ppPresentQueue);
    handing_out("IDXGISwapChain3::ResizeBuffers1");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGIFactory5_CheckFeatureSupport(void *This, int32_t Feature, void * pFeatureSupportData, uint32_t FeatureSupportDataSize) {
    giving("IDXGIFactory5::CheckFeatureSupport");
    VALUE("This", note_object(This));
    VALUE("Feature", note_signed(Feature));
    EACH("pFeatureSupportData", pFeatureSupportData, FeatureSupportDataSize, note_unsigned(((const uint8_t *)pFeatureSupportData)[at]));
    VALUE("FeatureSupportDataSize", note_unsigned(FeatureSupportDataSize));
    int32_t answer = ((const IDXGIFactory5Vtbl *)of_the_glue(This))->CheckFeatureSupport(This, Feature, pFeatureSupportData, FeatureSupportDataSize);
    handing_out("IDXGIFactory5::CheckFeatureSupport");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    EACH("pFeatureSupportData", pFeatureSupportData, FeatureSupportDataSize, note_unsigned(((const uint8_t *)pFeatureSupportData)[at]));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGIOutput5_DuplicateOutput1(void *This, void * pDevice, uint32_t Flags, uint32_t SupportedFormatsCount, void * pSupportedFormats, void * ppOutputDuplication) {
    giving("IDXGIOutput5::DuplicateOutput1");
    VALUE("This", note_object(This));
    VALUE("pDevice", note_object(pDevice));
    VALUE("Flags", note_unsigned(Flags));
    VALUE("SupportedFormatsCount", note_unsigned(SupportedFormatsCount));
    EACH("pSupportedFormats", pSupportedFormats, SupportedFormatsCount, note_signed(((const int32_t *)pSupportedFormats)[at]));
    int32_t answer = ((const IDXGIOutput5Vtbl *)of_the_glue(This))->DuplicateOutput1(This, pDevice, Flags, SupportedFormatsCount, pSupportedFormats, ppOutputDuplication);
    handing_out("IDXGIOutput5::DuplicateOutput1");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("ppOutputDuplication", ppOutputDuplication, note_object(((void *const *)ppOutputDuplication)[0]));
    ADOPT(ppOutputDuplication, 1, &IID_IDXGIOutputDuplication);
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGISwapChain4_SetHDRMetaData(void *This, int32_t Type, uint32_t Size, void * pMetaData) {
    giving("IDXGISwapChain4::SetHDRMetaData");
    VALUE("This", note_object(This));
    VALUE("Type", note_signed(Type));
    VALUE("Size", note_unsigned(Size));
    EACH("pMetaData", pMetaData, Size, note_unsigned(((const uint8_t *)pMetaData)[at]));
    int32_t answer = ((const IDXGISwapChain4Vtbl *)of_the_glue(This))->SetHDRMetaData(This, Type, Size, pMetaData);
    handing_out("IDXGISwapChain4::SetHDRMetaData");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGIFactory6_EnumAdapterByGpuPreference(void *This, uint32_t Adapter, int32_t GpuPreference, void * riid, void * ppvAdapter) {
    giving("IDXGIFactory6::EnumAdapterByGpuPreference");
    VALUE("This", note_object(This));
    VALUE("Adapter", note_unsigned(Adapter));
    VALUE("GpuPreference", note_signed(GpuPreference));
    ONE("riid", riid, note_id(&((const GUID *)riid)[0]));
    int32_t answer = ((const IDXGIFactory6Vtbl *)of_the_glue(This))->EnumAdapterByGpuPreference(This, Adapter, GpuPreference, riid, ppvAdapter);
    handing_out("IDXGIFactory6::EnumAdapterByGpuPreference");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("ppvAdapter", ppvAdapter, note_object(((void *const *)ppvAdapter)[0]));
    ADOPT(ppvAdapter, 1, riid);
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGIOutput6_GetDesc1(void *This, void * pDesc) {
    giving("IDXGIOutput6::GetDesc1");
    VALUE("This", note_object(This));
    int32_t answer = ((const IDXGIOutput6Vtbl *)of_the_glue(This))->GetDesc1(This, pDesc);
    handing_out("IDXGIOutput6::GetDesc1");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("pDesc", pDesc, read_DXGI_OUTPUT_DESC1(&((const DXGI_OUTPUT_DESC1 *)pDesc)[0]));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGIOutput6_CheckHardwareCompositionSupport(void *This, void * pFlags) {
    giving("IDXGIOutput6::CheckHardwareCompositionSupport");
    VALUE("This", note_object(This));
    int32_t answer = ((const IDXGIOutput6Vtbl *)of_the_glue(This))->CheckHardwareCompositionSupport(This, pFlags);
    handing_out("IDXGIOutput6::CheckHardwareCompositionSupport");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("pFlags", pFlags, note_unsigned(((const uint32_t *)pFlags)[0]));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGIFactory7_RegisterAdaptersChangedEvent(void *This, void * hEvent, void * pdwCookie) {
    giving("IDXGIFactory7::RegisterAdaptersChangedEvent");
    VALUE("This", note_object(This));
    VALUE("hEvent", note_unsigned((uintptr_t)hEvent));
    int32_t answer = ((const IDXGIFactory7Vtbl *)of_the_glue(This))->RegisterAdaptersChangedEvent(This, hEvent, pdwCookie);
    handing_out("IDXGIFactory7::RegisterAdaptersChangedEvent");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("pdwCookie", pdwCookie, note_unsigned(((const uint32_t *)pdwCookie)[0]));
    return answer;
}

static int32_t STDMETHODCALLTYPE between_IDXGIFactory7_UnregisterAdaptersChangedEvent(void *This, uint32_t dwCookie) {
    giving("IDXGIFactory7::UnregisterAdaptersChangedEvent");
    VALUE("This", note_object(This));
    VALUE("dwCookie", note_unsigned(dwCookie));
    int32_t answer = ((const IDXGIFactory7Vtbl *)of_the_glue(This))->UnregisterAdaptersChangedEvent(This, dwCookie);
    handing_out("IDXGIFactory7::UnregisterAdaptersChangedEvent");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

int32_t STDMETHODCALLTYPE between_CreateDXGIFactory(void * riid, void * ppFactory) {
    giving("CreateDXGIFactory");
    ONE("riid", riid, note_id(&((const GUID *)riid)[0]));
    int32_t answer = ((__typeof__(&CreateDXGIFactory))exports_directx_graphics_infrastructure[0])(riid, ppFactory);
    handing_out("CreateDXGIFactory");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("ppFactory", ppFactory, note_object(((void *const *)ppFactory)[0]));
    ADOPT(ppFactory, 1, riid);
    return answer;
}

int32_t STDMETHODCALLTYPE between_CreateDXGIFactory1(void * riid, void * ppFactory) {
    giving("CreateDXGIFactory1");
    ONE("riid", riid, note_id(&((const GUID *)riid)[0]));
    int32_t answer = ((__typeof__(&CreateDXGIFactory1))exports_directx_graphics_infrastructure[1])(riid, ppFactory);
    handing_out("CreateDXGIFactory1");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("ppFactory", ppFactory, note_object(((void *const *)ppFactory)[0]));
    ADOPT(ppFactory, 1, riid);
    return answer;
}

int32_t STDMETHODCALLTYPE between_CreateDXGIFactory2(uint32_t Flags, void * riid, void * ppFactory) {
    giving("CreateDXGIFactory2");
    VALUE("Flags", note_unsigned(Flags));
    ONE("riid", riid, note_id(&((const GUID *)riid)[0]));
    int32_t answer = ((__typeof__(&CreateDXGIFactory2))exports_directx_graphics_infrastructure[2])(Flags, riid, ppFactory);
    handing_out("CreateDXGIFactory2");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("ppFactory", ppFactory, note_object(((void *const *)ppFactory)[0]));
    ADOPT(ppFactory, 1, riid);
    return answer;
}

int32_t STDMETHODCALLTYPE between_DXGIDeclareAdapterRemovalSupport(void) {
    giving("DXGIDeclareAdapterRemovalSupport");
    int32_t answer = ((__typeof__(&DXGIDeclareAdapterRemovalSupport))exports_directx_graphics_infrastructure[3])();
    handing_out("DXGIDeclareAdapterRemovalSupport");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

int32_t STDMETHODCALLTYPE between_DXGIDisableVBlankVirtualization(void) {
    giving("DXGIDisableVBlankVirtualization");
    int32_t answer = ((__typeof__(&DXGIDisableVBlankVirtualization))exports_directx_graphics_infrastructure[4])();
    handing_out("DXGIDisableVBlankVirtualization");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;
}

int32_t STDMETHODCALLTYPE between_DXGIGetDebugInterface1(uint32_t Flags, void * riid, void * pDebug) {
    giving("DXGIGetDebugInterface1");
    VALUE("Flags", note_unsigned(Flags));
    ONE("riid", riid, note_id(&((const GUID *)riid)[0]));
    int32_t answer = ((__typeof__(&DXGIGetDebugInterface1))exports_directx_graphics_infrastructure[5])(Flags, riid, pDebug);
    handing_out("DXGIGetDebugInterface1");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("pDebug", pDebug, note_object(((void *const *)pDebug)[0]));
    ADOPT(pDebug, 1, riid);
    return answer;
}

static void fill_IDXGIDebug(void *table) {
    fill_IUnknown(table);
    IDXGIDebugVtbl *entries = table;
    (void)entries;
    ENTRY(entries, ReportLiveObjects, between_IDXGIDebug_ReportLiveObjects);
}

static void fill_IDXGIDecodeSwapChain(void *table) {
    fill_IUnknown(table);
    IDXGIDecodeSwapChainVtbl *entries = table;
    (void)entries;
    ENTRY(entries, PresentBuffer, between_IDXGIDecodeSwapChain_PresentBuffer);
    ENTRY(entries, SetSourceRect, between_IDXGIDecodeSwapChain_SetSourceRect);
    ENTRY(entries, SetTargetRect, between_IDXGIDecodeSwapChain_SetTargetRect);
    ENTRY(entries, SetDestSize, between_IDXGIDecodeSwapChain_SetDestSize);
    ENTRY(entries, GetSourceRect, between_IDXGIDecodeSwapChain_GetSourceRect);
    ENTRY(entries, GetTargetRect, between_IDXGIDecodeSwapChain_GetTargetRect);
    ENTRY(entries, GetDestSize, between_IDXGIDecodeSwapChain_GetDestSize);
    ENTRY(entries, SetColorSpace, between_IDXGIDecodeSwapChain_SetColorSpace);
    ENTRY(entries, GetColorSpace, between_IDXGIDecodeSwapChain_GetColorSpace);
}

static void fill_IDXGIDisplayControl(void *table) {
    fill_IUnknown(table);
    IDXGIDisplayControlVtbl *entries = table;
    (void)entries;
    ENTRY(entries, IsStereoEnabled, between_IDXGIDisplayControl_IsStereoEnabled);
    ENTRY(entries, SetStereoEnabled, between_IDXGIDisplayControl_SetStereoEnabled);
}

static void fill_IDXGIFactoryMedia(void *table) {
    fill_IUnknown(table);
    IDXGIFactoryMediaVtbl *entries = table;
    (void)entries;
    ENTRY(entries, CreateSwapChainForCompositionSurfaceHandle, between_IDXGIFactoryMedia_CreateSwapChainForCompositionSurfaceHandle);
    ENTRY(entries, CreateDecodeSwapChainForCompositionSurfaceHandle, between_IDXGIFactoryMedia_CreateDecodeSwapChainForCompositionSurfaceHandle);
}

static void fill_IDXGIInfoQueue(void *table) {
    fill_IUnknown(table);
    IDXGIInfoQueueVtbl *entries = table;
    (void)entries;
    ENTRY(entries, SetMessageCountLimit, between_IDXGIInfoQueue_SetMessageCountLimit);
    ENTRY(entries, ClearStoredMessages, between_IDXGIInfoQueue_ClearStoredMessages);
    ENTRY(entries, GetMessage, between_IDXGIInfoQueue_GetMessage);
    ENTRY(entries, GetNumStoredMessagesAllowedByRetrievalFilters, between_IDXGIInfoQueue_GetNumStoredMessagesAllowedByRetrievalFilters);
    ENTRY(entries, GetNumStoredMessages, between_IDXGIInfoQueue_GetNumStoredMessages);
    ENTRY(entries, GetNumMessagesDiscardedByMessageCountLimit, between_IDXGIInfoQueue_GetNumMessagesDiscardedByMessageCountLimit);
    ENTRY(entries, GetMessageCountLimit, between_IDXGIInfoQueue_GetMessageCountLimit);
    ENTRY(entries, GetNumMessagesAllowedByStorageFilter, between_IDXGIInfoQueue_GetNumMessagesAllowedByStorageFilter);
    ENTRY(entries, GetNumMessagesDeniedByStorageFilter, between_IDXGIInfoQueue_GetNumMessagesDeniedByStorageFilter);
    ENTRY(entries, AddStorageFilterEntries, between_IDXGIInfoQueue_AddStorageFilterEntries);
    ENTRY(entries, GetStorageFilter, between_IDXGIInfoQueue_GetStorageFilter);
    ENTRY(entries, ClearStorageFilter, between_IDXGIInfoQueue_ClearStorageFilter);
    ENTRY(entries, PushEmptyStorageFilter, between_IDXGIInfoQueue_PushEmptyStorageFilter);
    ENTRY(entries, PushDenyAllStorageFilter, between_IDXGIInfoQueue_PushDenyAllStorageFilter);
    ENTRY(entries, PushCopyOfStorageFilter, between_IDXGIInfoQueue_PushCopyOfStorageFilter);
    ENTRY(entries, PushStorageFilter, between_IDXGIInfoQueue_PushStorageFilter);
    ENTRY(entries, PopStorageFilter, between_IDXGIInfoQueue_PopStorageFilter);
    ENTRY(entries, GetStorageFilterStackSize, between_IDXGIInfoQueue_GetStorageFilterStackSize);
    ENTRY(entries, AddRetrievalFilterEntries, between_IDXGIInfoQueue_AddRetrievalFilterEntries);
    ENTRY(entries, GetRetrievalFilter, between_IDXGIInfoQueue_GetRetrievalFilter);
    ENTRY(entries, ClearRetrievalFilter, between_IDXGIInfoQueue_ClearRetrievalFilter);
    ENTRY(entries, PushEmptyRetrievalFilter, between_IDXGIInfoQueue_PushEmptyRetrievalFilter);
    ENTRY(entries, PushDenyAllRetrievalFilter, between_IDXGIInfoQueue_PushDenyAllRetrievalFilter);
    ENTRY(entries, PushCopyOfRetrievalFilter, between_IDXGIInfoQueue_PushCopyOfRetrievalFilter);
    ENTRY(entries, PushRetrievalFilter, between_IDXGIInfoQueue_PushRetrievalFilter);
    ENTRY(entries, PopRetrievalFilter, between_IDXGIInfoQueue_PopRetrievalFilter);
    ENTRY(entries, GetRetrievalFilterStackSize, between_IDXGIInfoQueue_GetRetrievalFilterStackSize);
    ENTRY(entries, AddMessage, between_IDXGIInfoQueue_AddMessage);
    ENTRY(entries, AddApplicationMessage, between_IDXGIInfoQueue_AddApplicationMessage);
    ENTRY(entries, SetBreakOnCategory, between_IDXGIInfoQueue_SetBreakOnCategory);
    ENTRY(entries, SetBreakOnSeverity, between_IDXGIInfoQueue_SetBreakOnSeverity);
    ENTRY(entries, SetBreakOnID, between_IDXGIInfoQueue_SetBreakOnID);
    ENTRY(entries, GetBreakOnCategory, between_IDXGIInfoQueue_GetBreakOnCategory);
    ENTRY(entries, GetBreakOnSeverity, between_IDXGIInfoQueue_GetBreakOnSeverity);
    ENTRY(entries, GetBreakOnID, between_IDXGIInfoQueue_GetBreakOnID);
    ENTRY(entries, SetMuteDebugOutput, between_IDXGIInfoQueue_SetMuteDebugOutput);
    ENTRY(entries, GetMuteDebugOutput, between_IDXGIInfoQueue_GetMuteDebugOutput);
}

static void fill_IDXGIObject(void *table) {
    fill_IUnknown(table);
    IDXGIObjectVtbl *entries = table;
    (void)entries;
    ENTRY(entries, SetPrivateData, between_IDXGIObject_SetPrivateData);
    ENTRY(entries, SetPrivateDataInterface, between_IDXGIObject_SetPrivateDataInterface);
    ENTRY(entries, GetPrivateData, between_IDXGIObject_GetPrivateData);
    ENTRY(entries, GetParent, between_IDXGIObject_GetParent);
}

static void fill_IDXGISwapChainMedia(void *table) {
    fill_IUnknown(table);
    IDXGISwapChainMediaVtbl *entries = table;
    (void)entries;
    ENTRY(entries, GetFrameStatisticsMedia, between_IDXGISwapChainMedia_GetFrameStatisticsMedia);
    ENTRY(entries, SetPresentDuration, between_IDXGISwapChainMedia_SetPresentDuration);
    ENTRY(entries, CheckPresentDurationSupport, between_IDXGISwapChainMedia_CheckPresentDurationSupport);
}

static void fill_IDXGraphicsAnalysis(void *table) {
    fill_IUnknown(table);
    IDXGraphicsAnalysisVtbl *entries = table;
    (void)entries;
    ENTRY(entries, BeginCapture, between_IDXGraphicsAnalysis_BeginCapture);
    ENTRY(entries, EndCapture, between_IDXGraphicsAnalysis_EndCapture);
}

static void fill_IDXGIAdapter(void *table) {
    fill_IDXGIObject(table);
    IDXGIAdapterVtbl *entries = table;
    (void)entries;
    ENTRY(entries, EnumOutputs, between_IDXGIAdapter_EnumOutputs);
    ENTRY(entries, GetDesc, between_IDXGIAdapter_GetDesc);
    ENTRY(entries, CheckInterfaceSupport, between_IDXGIAdapter_CheckInterfaceSupport);
}

static void fill_IDXGIDebug1(void *table) {
    fill_IDXGIDebug(table);
    IDXGIDebug1Vtbl *entries = table;
    (void)entries;
    ENTRY(entries, EnableLeakTrackingForThread, between_IDXGIDebug1_EnableLeakTrackingForThread);
    ENTRY(entries, DisableLeakTrackingForThread, between_IDXGIDebug1_DisableLeakTrackingForThread);
    ENTRY(entries, IsLeakTrackingEnabledForThread, between_IDXGIDebug1_IsLeakTrackingEnabledForThread);
}

static void fill_IDXGIDevice(void *table) {
    fill_IDXGIObject(table);
    IDXGIDeviceVtbl *entries = table;
    (void)entries;
    ENTRY(entries, GetAdapter, between_IDXGIDevice_GetAdapter);
    ENTRY(entries, CreateSurface, between_IDXGIDevice_CreateSurface);
    ENTRY(entries, QueryResourceResidency, between_IDXGIDevice_QueryResourceResidency);
    ENTRY(entries, SetGPUThreadPriority, between_IDXGIDevice_SetGPUThreadPriority);
    ENTRY(entries, GetGPUThreadPriority, between_IDXGIDevice_GetGPUThreadPriority);
}

static void fill_IDXGIDeviceSubObject(void *table) {
    fill_IDXGIObject(table);
    IDXGIDeviceSubObjectVtbl *entries = table;
    (void)entries;
    ENTRY(entries, GetDevice, between_IDXGIDeviceSubObject_GetDevice);
}

static void fill_IDXGIFactory(void *table) {
    fill_IDXGIObject(table);
    IDXGIFactoryVtbl *entries = table;
    (void)entries;
    ENTRY(entries, EnumAdapters, between_IDXGIFactory_EnumAdapters);
    ENTRY(entries, MakeWindowAssociation, between_IDXGIFactory_MakeWindowAssociation);
    ENTRY(entries, GetWindowAssociation, between_IDXGIFactory_GetWindowAssociation);
    ENTRY(entries, CreateSwapChain, between_IDXGIFactory_CreateSwapChain);
    ENTRY(entries, CreateSoftwareAdapter, between_IDXGIFactory_CreateSoftwareAdapter);
}

static void fill_IDXGIOutput(void *table) {
    fill_IDXGIObject(table);
    IDXGIOutputVtbl *entries = table;
    (void)entries;
    ENTRY(entries, GetDesc, between_IDXGIOutput_GetDesc);
    ENTRY(entries, GetDisplayModeList, between_IDXGIOutput_GetDisplayModeList);
    ENTRY(entries, FindClosestMatchingMode, between_IDXGIOutput_FindClosestMatchingMode);
    ENTRY(entries, WaitForVBlank, between_IDXGIOutput_WaitForVBlank);
    ENTRY(entries, TakeOwnership, between_IDXGIOutput_TakeOwnership);
    ENTRY(entries, ReleaseOwnership, between_IDXGIOutput_ReleaseOwnership);
    ENTRY(entries, GetGammaControlCapabilities, between_IDXGIOutput_GetGammaControlCapabilities);
    ENTRY(entries, SetGammaControl, between_IDXGIOutput_SetGammaControl);
    ENTRY(entries, GetGammaControl, between_IDXGIOutput_GetGammaControl);
    ENTRY(entries, SetDisplaySurface, between_IDXGIOutput_SetDisplaySurface);
    ENTRY(entries, GetDisplaySurfaceData, between_IDXGIOutput_GetDisplaySurfaceData);
    ENTRY(entries, GetFrameStatistics, between_IDXGIOutput_GetFrameStatistics);
}

static void fill_IDXGIOutputDuplication(void *table) {
    fill_IDXGIObject(table);
    IDXGIOutputDuplicationVtbl *entries = table;
    (void)entries;
    ENTRY(entries, GetDesc, between_IDXGIOutputDuplication_GetDesc);
    ENTRY(entries, AcquireNextFrame, between_IDXGIOutputDuplication_AcquireNextFrame);
    ENTRY(entries, GetFrameDirtyRects, between_IDXGIOutputDuplication_GetFrameDirtyRects);
    ENTRY(entries, GetFrameMoveRects, between_IDXGIOutputDuplication_GetFrameMoveRects);
    ENTRY(entries, GetFramePointerShape, between_IDXGIOutputDuplication_GetFramePointerShape);
    ENTRY(entries, MapDesktopSurface, between_IDXGIOutputDuplication_MapDesktopSurface);
    ENTRY(entries, UnMapDesktopSurface, between_IDXGIOutputDuplication_UnMapDesktopSurface);
    ENTRY(entries, ReleaseFrame, between_IDXGIOutputDuplication_ReleaseFrame);
}

static void fill_IDXGIAdapter1(void *table) {
    fill_IDXGIAdapter(table);
    IDXGIAdapter1Vtbl *entries = table;
    (void)entries;
    ENTRY(entries, GetDesc1, between_IDXGIAdapter1_GetDesc1);
}

static void fill_IDXGIDevice1(void *table) {
    fill_IDXGIDevice(table);
    IDXGIDevice1Vtbl *entries = table;
    (void)entries;
    ENTRY(entries, SetMaximumFrameLatency, between_IDXGIDevice1_SetMaximumFrameLatency);
    ENTRY(entries, GetMaximumFrameLatency, between_IDXGIDevice1_GetMaximumFrameLatency);
}

static void fill_IDXGIFactory1(void *table) {
    fill_IDXGIFactory(table);
    IDXGIFactory1Vtbl *entries = table;
    (void)entries;
    ENTRY(entries, EnumAdapters1, between_IDXGIFactory1_EnumAdapters1);
    ENTRY(entries, IsCurrent, between_IDXGIFactory1_IsCurrent);
}

static void fill_IDXGIKeyedMutex(void *table) {
    fill_IDXGIDeviceSubObject(table);
    IDXGIKeyedMutexVtbl *entries = table;
    (void)entries;
    ENTRY(entries, AcquireSync, between_IDXGIKeyedMutex_AcquireSync);
    ENTRY(entries, ReleaseSync, between_IDXGIKeyedMutex_ReleaseSync);
}

static void fill_IDXGIOutput1(void *table) {
    fill_IDXGIOutput(table);
    IDXGIOutput1Vtbl *entries = table;
    (void)entries;
    ENTRY(entries, GetDisplayModeList1, between_IDXGIOutput1_GetDisplayModeList1);
    ENTRY(entries, FindClosestMatchingMode1, between_IDXGIOutput1_FindClosestMatchingMode1);
    ENTRY(entries, GetDisplaySurfaceData1, between_IDXGIOutput1_GetDisplaySurfaceData1);
    ENTRY(entries, DuplicateOutput, between_IDXGIOutput1_DuplicateOutput);
}

static void fill_IDXGIResource(void *table) {
    fill_IDXGIDeviceSubObject(table);
    IDXGIResourceVtbl *entries = table;
    (void)entries;
    ENTRY(entries, GetSharedHandle, between_IDXGIResource_GetSharedHandle);
    ENTRY(entries, GetUsage, between_IDXGIResource_GetUsage);
    ENTRY(entries, SetEvictionPriority, between_IDXGIResource_SetEvictionPriority);
    ENTRY(entries, GetEvictionPriority, between_IDXGIResource_GetEvictionPriority);
}

static void fill_IDXGISurface(void *table) {
    fill_IDXGIDeviceSubObject(table);
    IDXGISurfaceVtbl *entries = table;
    (void)entries;
    ENTRY(entries, GetDesc, between_IDXGISurface_GetDesc);
    ENTRY(entries, Map, between_IDXGISurface_Map);
    ENTRY(entries, Unmap, between_IDXGISurface_Unmap);
}

static void fill_IDXGISwapChain(void *table) {
    fill_IDXGIDeviceSubObject(table);
    IDXGISwapChainVtbl *entries = table;
    (void)entries;
    ENTRY(entries, Present, between_IDXGISwapChain_Present);
    ENTRY(entries, GetBuffer, between_IDXGISwapChain_GetBuffer);
    ENTRY(entries, SetFullscreenState, between_IDXGISwapChain_SetFullscreenState);
    ENTRY(entries, GetFullscreenState, between_IDXGISwapChain_GetFullscreenState);
    ENTRY(entries, GetDesc, between_IDXGISwapChain_GetDesc);
    ENTRY(entries, ResizeBuffers, between_IDXGISwapChain_ResizeBuffers);
    ENTRY(entries, ResizeTarget, between_IDXGISwapChain_ResizeTarget);
    ENTRY(entries, GetContainingOutput, between_IDXGISwapChain_GetContainingOutput);
    ENTRY(entries, GetFrameStatistics, between_IDXGISwapChain_GetFrameStatistics);
    ENTRY(entries, GetLastPresentCount, between_IDXGISwapChain_GetLastPresentCount);
}

static void fill_IDXGIAdapter2(void *table) {
    fill_IDXGIAdapter1(table);
    IDXGIAdapter2Vtbl *entries = table;
    (void)entries;
    ENTRY(entries, GetDesc2, between_IDXGIAdapter2_GetDesc2);
}

static void fill_IDXGIDevice2(void *table) {
    fill_IDXGIDevice1(table);
    IDXGIDevice2Vtbl *entries = table;
    (void)entries;
    ENTRY(entries, OfferResources, between_IDXGIDevice2_OfferResources);
    ENTRY(entries, ReclaimResources, between_IDXGIDevice2_ReclaimResources);
    ENTRY(entries, EnqueueSetEvent, between_IDXGIDevice2_EnqueueSetEvent);
}

static void fill_IDXGIFactory2(void *table) {
    fill_IDXGIFactory1(table);
    IDXGIFactory2Vtbl *entries = table;
    (void)entries;
    ENTRY(entries, IsWindowedStereoEnabled, between_IDXGIFactory2_IsWindowedStereoEnabled);
    ENTRY(entries, CreateSwapChainForHwnd, between_IDXGIFactory2_CreateSwapChainForHwnd);
    ENTRY(entries, CreateSwapChainForCoreWindow, between_IDXGIFactory2_CreateSwapChainForCoreWindow);
    ENTRY(entries, GetSharedResourceAdapterLuid, between_IDXGIFactory2_GetSharedResourceAdapterLuid);
    ENTRY(entries, RegisterStereoStatusWindow, between_IDXGIFactory2_RegisterStereoStatusWindow);
    ENTRY(entries, RegisterStereoStatusEvent, between_IDXGIFactory2_RegisterStereoStatusEvent);
    ENTRY(entries, UnregisterStereoStatus, between_IDXGIFactory2_UnregisterStereoStatus);
    ENTRY(entries, RegisterOcclusionStatusWindow, between_IDXGIFactory2_RegisterOcclusionStatusWindow);
    ENTRY(entries, RegisterOcclusionStatusEvent, between_IDXGIFactory2_RegisterOcclusionStatusEvent);
    ENTRY(entries, UnregisterOcclusionStatus, between_IDXGIFactory2_UnregisterOcclusionStatus);
    ENTRY(entries, CreateSwapChainForComposition, between_IDXGIFactory2_CreateSwapChainForComposition);
}

static void fill_IDXGIOutput2(void *table) {
    fill_IDXGIOutput1(table);
    IDXGIOutput2Vtbl *entries = table;
    (void)entries;
    ENTRY(entries, SupportsOverlays, between_IDXGIOutput2_SupportsOverlays);
}

static void fill_IDXGIResource1(void *table) {
    fill_IDXGIResource(table);
    IDXGIResource1Vtbl *entries = table;
    (void)entries;
    ENTRY(entries, CreateSubresourceSurface, between_IDXGIResource1_CreateSubresourceSurface);
    ENTRY(entries, CreateSharedHandle, between_IDXGIResource1_CreateSharedHandle);
}

static void fill_IDXGISurface1(void *table) {
    fill_IDXGISurface(table);
    IDXGISurface1Vtbl *entries = table;
    (void)entries;
    ENTRY(entries, GetDC, between_IDXGISurface1_GetDC);
    ENTRY(entries, ReleaseDC, between_IDXGISurface1_ReleaseDC);
}

static void fill_IDXGISwapChain1(void *table) {
    fill_IDXGISwapChain(table);
    IDXGISwapChain1Vtbl *entries = table;
    (void)entries;
    ENTRY(entries, GetDesc1, between_IDXGISwapChain1_GetDesc1);
    ENTRY(entries, GetFullscreenDesc, between_IDXGISwapChain1_GetFullscreenDesc);
    ENTRY(entries, GetHwnd, between_IDXGISwapChain1_GetHwnd);
    ENTRY(entries, GetCoreWindow, between_IDXGISwapChain1_GetCoreWindow);
    ENTRY(entries, Present1, between_IDXGISwapChain1_Present1);
    ENTRY(entries, IsTemporaryMonoSupported, between_IDXGISwapChain1_IsTemporaryMonoSupported);
    ENTRY(entries, GetRestrictToOutput, between_IDXGISwapChain1_GetRestrictToOutput);
    ENTRY(entries, SetBackgroundColor, between_IDXGISwapChain1_SetBackgroundColor);
    ENTRY(entries, GetBackgroundColor, between_IDXGISwapChain1_GetBackgroundColor);
    ENTRY(entries, SetRotation, between_IDXGISwapChain1_SetRotation);
    ENTRY(entries, GetRotation, between_IDXGISwapChain1_GetRotation);
}

static void fill_IDXGIAdapter3(void *table) {
    fill_IDXGIAdapter2(table);
    IDXGIAdapter3Vtbl *entries = table;
    (void)entries;
    ENTRY(entries, RegisterHardwareContentProtectionTeardownStatusEvent, between_IDXGIAdapter3_RegisterHardwareContentProtectionTeardownStatusEvent);
    ENTRY(entries, UnregisterHardwareContentProtectionTeardownStatus, between_IDXGIAdapter3_UnregisterHardwareContentProtectionTeardownStatus);
    ENTRY(entries, QueryVideoMemoryInfo, between_IDXGIAdapter3_QueryVideoMemoryInfo);
    ENTRY(entries, SetVideoMemoryReservation, between_IDXGIAdapter3_SetVideoMemoryReservation);
    ENTRY(entries, RegisterVideoMemoryBudgetChangeNotificationEvent, between_IDXGIAdapter3_RegisterVideoMemoryBudgetChangeNotificationEvent);
    ENTRY(entries, UnregisterVideoMemoryBudgetChangeNotification, between_IDXGIAdapter3_UnregisterVideoMemoryBudgetChangeNotification);
}

static void fill_IDXGIDevice3(void *table) {
    fill_IDXGIDevice2(table);
    IDXGIDevice3Vtbl *entries = table;
    (void)entries;
    ENTRY(entries, Trim, between_IDXGIDevice3_Trim);
}

static void fill_IDXGIFactory3(void *table) {
    fill_IDXGIFactory2(table);
    IDXGIFactory3Vtbl *entries = table;
    (void)entries;
    ENTRY(entries, GetCreationFlags, between_IDXGIFactory3_GetCreationFlags);
}

static void fill_IDXGIOutput3(void *table) {
    fill_IDXGIOutput2(table);
    IDXGIOutput3Vtbl *entries = table;
    (void)entries;
    ENTRY(entries, CheckOverlaySupport, between_IDXGIOutput3_CheckOverlaySupport);
}

static void fill_IDXGISurface2(void *table) {
    fill_IDXGISurface1(table);
    IDXGISurface2Vtbl *entries = table;
    (void)entries;
    ENTRY(entries, GetResource, between_IDXGISurface2_GetResource);
}

static void fill_IDXGISwapChain2(void *table) {
    fill_IDXGISwapChain1(table);
    IDXGISwapChain2Vtbl *entries = table;
    (void)entries;
    ENTRY(entries, SetSourceSize, between_IDXGISwapChain2_SetSourceSize);
    ENTRY(entries, GetSourceSize, between_IDXGISwapChain2_GetSourceSize);
    ENTRY(entries, SetMaximumFrameLatency, between_IDXGISwapChain2_SetMaximumFrameLatency);
    ENTRY(entries, GetMaximumFrameLatency, between_IDXGISwapChain2_GetMaximumFrameLatency);
    ENTRY(entries, GetFrameLatencyWaitableObject, between_IDXGISwapChain2_GetFrameLatencyWaitableObject);
    ENTRY(entries, SetMatrixTransform, between_IDXGISwapChain2_SetMatrixTransform);
    ENTRY(entries, GetMatrixTransform, between_IDXGISwapChain2_GetMatrixTransform);
}

static void fill_IDXGIAdapter4(void *table) {
    fill_IDXGIAdapter3(table);
    IDXGIAdapter4Vtbl *entries = table;
    (void)entries;
    ENTRY(entries, GetDesc3, between_IDXGIAdapter4_GetDesc3);
}

static void fill_IDXGIDevice4(void *table) {
    fill_IDXGIDevice3(table);
    IDXGIDevice4Vtbl *entries = table;
    (void)entries;
    ENTRY(entries, OfferResources1, between_IDXGIDevice4_OfferResources1);
    ENTRY(entries, ReclaimResources1, between_IDXGIDevice4_ReclaimResources1);
}

static void fill_IDXGIFactory4(void *table) {
    fill_IDXGIFactory3(table);
    IDXGIFactory4Vtbl *entries = table;
    (void)entries;
    ENTRY(entries, EnumAdapterByLuid, between_IDXGIFactory4_EnumAdapterByLuid);
    ENTRY(entries, EnumWarpAdapter, between_IDXGIFactory4_EnumWarpAdapter);
}

static void fill_IDXGIOutput4(void *table) {
    fill_IDXGIOutput3(table);
    IDXGIOutput4Vtbl *entries = table;
    (void)entries;
    ENTRY(entries, CheckOverlayColorSpaceSupport, between_IDXGIOutput4_CheckOverlayColorSpaceSupport);
}

static void fill_IDXGISwapChain3(void *table) {
    fill_IDXGISwapChain2(table);
    IDXGISwapChain3Vtbl *entries = table;
    (void)entries;
    ENTRY(entries, GetCurrentBackBufferIndex, between_IDXGISwapChain3_GetCurrentBackBufferIndex);
    ENTRY(entries, CheckColorSpaceSupport, between_IDXGISwapChain3_CheckColorSpaceSupport);
    ENTRY(entries, SetColorSpace1, between_IDXGISwapChain3_SetColorSpace1);
    ENTRY(entries, ResizeBuffers1, between_IDXGISwapChain3_ResizeBuffers1);
}

static void fill_IDXGIFactory5(void *table) {
    fill_IDXGIFactory4(table);
    IDXGIFactory5Vtbl *entries = table;
    (void)entries;
    ENTRY(entries, CheckFeatureSupport, between_IDXGIFactory5_CheckFeatureSupport);
}

static void fill_IDXGIOutput5(void *table) {
    fill_IDXGIOutput4(table);
    IDXGIOutput5Vtbl *entries = table;
    (void)entries;
    ENTRY(entries, DuplicateOutput1, between_IDXGIOutput5_DuplicateOutput1);
}

static void fill_IDXGISwapChain4(void *table) {
    fill_IDXGISwapChain3(table);
    IDXGISwapChain4Vtbl *entries = table;
    (void)entries;
    ENTRY(entries, SetHDRMetaData, between_IDXGISwapChain4_SetHDRMetaData);
}

static void fill_IDXGIFactory6(void *table) {
    fill_IDXGIFactory5(table);
    IDXGIFactory6Vtbl *entries = table;
    (void)entries;
    ENTRY(entries, EnumAdapterByGpuPreference, between_IDXGIFactory6_EnumAdapterByGpuPreference);
}

static void fill_IDXGIOutput6(void *table) {
    fill_IDXGIOutput5(table);
    IDXGIOutput6Vtbl *entries = table;
    (void)entries;
    ENTRY(entries, GetDesc1, between_IDXGIOutput6_GetDesc1);
    ENTRY(entries, CheckHardwareCompositionSupport, between_IDXGIOutput6_CheckHardwareCompositionSupport);
}

static void fill_IDXGIFactory7(void *table) {
    fill_IDXGIFactory6(table);
    IDXGIFactory7Vtbl *entries = table;
    (void)entries;
    ENTRY(entries, RegisterAdaptersChangedEvent, between_IDXGIFactory7_RegisterAdaptersChangedEvent);
    ENTRY(entries, UnregisterAdaptersChangedEvent, between_IDXGIFactory7_UnregisterAdaptersChangedEvent);
}

#define KNOWN_CALLS_DIRECTX_GRAPHICS_INFRASTRUCTURE \
    {&IID_IDXGIDebug, fill_IDXGIDebug}, \
    {&IID_IDXGIDecodeSwapChain, fill_IDXGIDecodeSwapChain}, \
    {&IID_IDXGIDisplayControl, fill_IDXGIDisplayControl}, \
    {&IID_IDXGIFactoryMedia, fill_IDXGIFactoryMedia}, \
    {&IID_IDXGIInfoQueue, fill_IDXGIInfoQueue}, \
    {&IID_IDXGIObject, fill_IDXGIObject}, \
    {&IID_IDXGISwapChainMedia, fill_IDXGISwapChainMedia}, \
    {&IID_IDXGraphicsAnalysis, fill_IDXGraphicsAnalysis}, \
    {&IID_IDXGIAdapter, fill_IDXGIAdapter}, \
    {&IID_IDXGIDebug1, fill_IDXGIDebug1}, \
    {&IID_IDXGIDevice, fill_IDXGIDevice}, \
    {&IID_IDXGIDeviceSubObject, fill_IDXGIDeviceSubObject}, \
    {&IID_IDXGIFactory, fill_IDXGIFactory}, \
    {&IID_IDXGIOutput, fill_IDXGIOutput}, \
    {&IID_IDXGIOutputDuplication, fill_IDXGIOutputDuplication}, \
    {&IID_IDXGIAdapter1, fill_IDXGIAdapter1}, \
    {&IID_IDXGIDevice1, fill_IDXGIDevice1}, \
    {&IID_IDXGIFactory1, fill_IDXGIFactory1}, \
    {&IID_IDXGIKeyedMutex, fill_IDXGIKeyedMutex}, \
    {&IID_IDXGIOutput1, fill_IDXGIOutput1}, \
    {&IID_IDXGIResource, fill_IDXGIResource}, \
    {&IID_IDXGISurface, fill_IDXGISurface}, \
    {&IID_IDXGISwapChain, fill_IDXGISwapChain}, \
    {&IID_IDXGIAdapter2, fill_IDXGIAdapter2}, \
    {&IID_IDXGIDevice2, fill_IDXGIDevice2}, \
    {&IID_IDXGIFactory2, fill_IDXGIFactory2}, \
    {&IID_IDXGIOutput2, fill_IDXGIOutput2}, \
    {&IID_IDXGIResource1, fill_IDXGIResource1}, \
    {&IID_IDXGISurface1, fill_IDXGISurface1}, \
    {&IID_IDXGISwapChain1, fill_IDXGISwapChain1}, \
    {&IID_IDXGIAdapter3, fill_IDXGIAdapter3}, \
    {&IID_IDXGIDevice3, fill_IDXGIDevice3}, \
    {&IID_IDXGIFactory3, fill_IDXGIFactory3}, \
    {&IID_IDXGIOutput3, fill_IDXGIOutput3}, \
    {&IID_IDXGISurface2, fill_IDXGISurface2}, \
    {&IID_IDXGISwapChain2, fill_IDXGISwapChain2}, \
    {&IID_IDXGIAdapter4, fill_IDXGIAdapter4}, \
    {&IID_IDXGIDevice4, fill_IDXGIDevice4}, \
    {&IID_IDXGIFactory4, fill_IDXGIFactory4}, \
    {&IID_IDXGIOutput4, fill_IDXGIOutput4}, \
    {&IID_IDXGISwapChain3, fill_IDXGISwapChain3}, \
    {&IID_IDXGIFactory5, fill_IDXGIFactory5}, \
    {&IID_IDXGIOutput5, fill_IDXGIOutput5}, \
    {&IID_IDXGISwapChain4, fill_IDXGISwapChain4}, \
    {&IID_IDXGIFactory6, fill_IDXGIFactory6}, \
    {&IID_IDXGIOutput6, fill_IDXGIOutput6}, \
    {&IID_IDXGIFactory7, fill_IDXGIFactory7}, \

#define ENTRIES_CALLS_DIRECTX_GRAPHICS_INFRASTRUCTURE \
    {"IDXGIDebug::ReportLiveObjects", offsetof(IDXGIDebugVtbl, ReportLiveObjects)}, \
    {"IDXGIDecodeSwapChain::PresentBuffer", offsetof(IDXGIDecodeSwapChainVtbl, PresentBuffer)}, \
    {"IDXGIDecodeSwapChain::SetSourceRect", offsetof(IDXGIDecodeSwapChainVtbl, SetSourceRect)}, \
    {"IDXGIDecodeSwapChain::SetTargetRect", offsetof(IDXGIDecodeSwapChainVtbl, SetTargetRect)}, \
    {"IDXGIDecodeSwapChain::SetDestSize", offsetof(IDXGIDecodeSwapChainVtbl, SetDestSize)}, \
    {"IDXGIDecodeSwapChain::GetSourceRect", offsetof(IDXGIDecodeSwapChainVtbl, GetSourceRect)}, \
    {"IDXGIDecodeSwapChain::GetTargetRect", offsetof(IDXGIDecodeSwapChainVtbl, GetTargetRect)}, \
    {"IDXGIDecodeSwapChain::GetDestSize", offsetof(IDXGIDecodeSwapChainVtbl, GetDestSize)}, \
    {"IDXGIDecodeSwapChain::SetColorSpace", offsetof(IDXGIDecodeSwapChainVtbl, SetColorSpace)}, \
    {"IDXGIDecodeSwapChain::GetColorSpace", offsetof(IDXGIDecodeSwapChainVtbl, GetColorSpace)}, \
    {"IDXGIDisplayControl::IsStereoEnabled", offsetof(IDXGIDisplayControlVtbl, IsStereoEnabled)}, \
    {"IDXGIDisplayControl::SetStereoEnabled", offsetof(IDXGIDisplayControlVtbl, SetStereoEnabled)}, \
    {"IDXGIFactoryMedia::CreateSwapChainForCompositionSurfaceHandle", offsetof(IDXGIFactoryMediaVtbl, CreateSwapChainForCompositionSurfaceHandle)}, \
    {"IDXGIFactoryMedia::CreateDecodeSwapChainForCompositionSurfaceHandle", offsetof(IDXGIFactoryMediaVtbl, CreateDecodeSwapChainForCompositionSurfaceHandle)}, \
    {"IDXGIInfoQueue::SetMessageCountLimit", offsetof(IDXGIInfoQueueVtbl, SetMessageCountLimit)}, \
    {"IDXGIInfoQueue::ClearStoredMessages", offsetof(IDXGIInfoQueueVtbl, ClearStoredMessages)}, \
    {"IDXGIInfoQueue::GetMessage", offsetof(IDXGIInfoQueueVtbl, GetMessage)}, \
    {"IDXGIInfoQueue::GetNumStoredMessagesAllowedByRetrievalFilters", offsetof(IDXGIInfoQueueVtbl, GetNumStoredMessagesAllowedByRetrievalFilters)}, \
    {"IDXGIInfoQueue::GetNumStoredMessages", offsetof(IDXGIInfoQueueVtbl, GetNumStoredMessages)}, \
    {"IDXGIInfoQueue::GetNumMessagesDiscardedByMessageCountLimit", offsetof(IDXGIInfoQueueVtbl, GetNumMessagesDiscardedByMessageCountLimit)}, \
    {"IDXGIInfoQueue::GetMessageCountLimit", offsetof(IDXGIInfoQueueVtbl, GetMessageCountLimit)}, \
    {"IDXGIInfoQueue::GetNumMessagesAllowedByStorageFilter", offsetof(IDXGIInfoQueueVtbl, GetNumMessagesAllowedByStorageFilter)}, \
    {"IDXGIInfoQueue::GetNumMessagesDeniedByStorageFilter", offsetof(IDXGIInfoQueueVtbl, GetNumMessagesDeniedByStorageFilter)}, \
    {"IDXGIInfoQueue::AddStorageFilterEntries", offsetof(IDXGIInfoQueueVtbl, AddStorageFilterEntries)}, \
    {"IDXGIInfoQueue::GetStorageFilter", offsetof(IDXGIInfoQueueVtbl, GetStorageFilter)}, \
    {"IDXGIInfoQueue::ClearStorageFilter", offsetof(IDXGIInfoQueueVtbl, ClearStorageFilter)}, \
    {"IDXGIInfoQueue::PushEmptyStorageFilter", offsetof(IDXGIInfoQueueVtbl, PushEmptyStorageFilter)}, \
    {"IDXGIInfoQueue::PushDenyAllStorageFilter", offsetof(IDXGIInfoQueueVtbl, PushDenyAllStorageFilter)}, \
    {"IDXGIInfoQueue::PushCopyOfStorageFilter", offsetof(IDXGIInfoQueueVtbl, PushCopyOfStorageFilter)}, \
    {"IDXGIInfoQueue::PushStorageFilter", offsetof(IDXGIInfoQueueVtbl, PushStorageFilter)}, \
    {"IDXGIInfoQueue::PopStorageFilter", offsetof(IDXGIInfoQueueVtbl, PopStorageFilter)}, \
    {"IDXGIInfoQueue::GetStorageFilterStackSize", offsetof(IDXGIInfoQueueVtbl, GetStorageFilterStackSize)}, \
    {"IDXGIInfoQueue::AddRetrievalFilterEntries", offsetof(IDXGIInfoQueueVtbl, AddRetrievalFilterEntries)}, \
    {"IDXGIInfoQueue::GetRetrievalFilter", offsetof(IDXGIInfoQueueVtbl, GetRetrievalFilter)}, \
    {"IDXGIInfoQueue::ClearRetrievalFilter", offsetof(IDXGIInfoQueueVtbl, ClearRetrievalFilter)}, \
    {"IDXGIInfoQueue::PushEmptyRetrievalFilter", offsetof(IDXGIInfoQueueVtbl, PushEmptyRetrievalFilter)}, \
    {"IDXGIInfoQueue::PushDenyAllRetrievalFilter", offsetof(IDXGIInfoQueueVtbl, PushDenyAllRetrievalFilter)}, \
    {"IDXGIInfoQueue::PushCopyOfRetrievalFilter", offsetof(IDXGIInfoQueueVtbl, PushCopyOfRetrievalFilter)}, \
    {"IDXGIInfoQueue::PushRetrievalFilter", offsetof(IDXGIInfoQueueVtbl, PushRetrievalFilter)}, \
    {"IDXGIInfoQueue::PopRetrievalFilter", offsetof(IDXGIInfoQueueVtbl, PopRetrievalFilter)}, \
    {"IDXGIInfoQueue::GetRetrievalFilterStackSize", offsetof(IDXGIInfoQueueVtbl, GetRetrievalFilterStackSize)}, \
    {"IDXGIInfoQueue::AddMessage", offsetof(IDXGIInfoQueueVtbl, AddMessage)}, \
    {"IDXGIInfoQueue::AddApplicationMessage", offsetof(IDXGIInfoQueueVtbl, AddApplicationMessage)}, \
    {"IDXGIInfoQueue::SetBreakOnCategory", offsetof(IDXGIInfoQueueVtbl, SetBreakOnCategory)}, \
    {"IDXGIInfoQueue::SetBreakOnSeverity", offsetof(IDXGIInfoQueueVtbl, SetBreakOnSeverity)}, \
    {"IDXGIInfoQueue::SetBreakOnID", offsetof(IDXGIInfoQueueVtbl, SetBreakOnID)}, \
    {"IDXGIInfoQueue::GetBreakOnCategory", offsetof(IDXGIInfoQueueVtbl, GetBreakOnCategory)}, \
    {"IDXGIInfoQueue::GetBreakOnSeverity", offsetof(IDXGIInfoQueueVtbl, GetBreakOnSeverity)}, \
    {"IDXGIInfoQueue::GetBreakOnID", offsetof(IDXGIInfoQueueVtbl, GetBreakOnID)}, \
    {"IDXGIInfoQueue::SetMuteDebugOutput", offsetof(IDXGIInfoQueueVtbl, SetMuteDebugOutput)}, \
    {"IDXGIInfoQueue::GetMuteDebugOutput", offsetof(IDXGIInfoQueueVtbl, GetMuteDebugOutput)}, \
    {"IDXGIObject::SetPrivateData", offsetof(IDXGIObjectVtbl, SetPrivateData)}, \
    {"IDXGIObject::SetPrivateDataInterface", offsetof(IDXGIObjectVtbl, SetPrivateDataInterface)}, \
    {"IDXGIObject::GetPrivateData", offsetof(IDXGIObjectVtbl, GetPrivateData)}, \
    {"IDXGIObject::GetParent", offsetof(IDXGIObjectVtbl, GetParent)}, \
    {"IDXGISwapChainMedia::GetFrameStatisticsMedia", offsetof(IDXGISwapChainMediaVtbl, GetFrameStatisticsMedia)}, \
    {"IDXGISwapChainMedia::SetPresentDuration", offsetof(IDXGISwapChainMediaVtbl, SetPresentDuration)}, \
    {"IDXGISwapChainMedia::CheckPresentDurationSupport", offsetof(IDXGISwapChainMediaVtbl, CheckPresentDurationSupport)}, \
    {"IDXGraphicsAnalysis::BeginCapture", offsetof(IDXGraphicsAnalysisVtbl, BeginCapture)}, \
    {"IDXGraphicsAnalysis::EndCapture", offsetof(IDXGraphicsAnalysisVtbl, EndCapture)}, \
    {"IDXGIAdapter::EnumOutputs", offsetof(IDXGIAdapterVtbl, EnumOutputs)}, \
    {"IDXGIAdapter::GetDesc", offsetof(IDXGIAdapterVtbl, GetDesc)}, \
    {"IDXGIAdapter::CheckInterfaceSupport", offsetof(IDXGIAdapterVtbl, CheckInterfaceSupport)}, \
    {"IDXGIDebug1::EnableLeakTrackingForThread", offsetof(IDXGIDebug1Vtbl, EnableLeakTrackingForThread)}, \
    {"IDXGIDebug1::DisableLeakTrackingForThread", offsetof(IDXGIDebug1Vtbl, DisableLeakTrackingForThread)}, \
    {"IDXGIDebug1::IsLeakTrackingEnabledForThread", offsetof(IDXGIDebug1Vtbl, IsLeakTrackingEnabledForThread)}, \
    {"IDXGIDevice::GetAdapter", offsetof(IDXGIDeviceVtbl, GetAdapter)}, \
    {"IDXGIDevice::CreateSurface", offsetof(IDXGIDeviceVtbl, CreateSurface)}, \
    {"IDXGIDevice::QueryResourceResidency", offsetof(IDXGIDeviceVtbl, QueryResourceResidency)}, \
    {"IDXGIDevice::SetGPUThreadPriority", offsetof(IDXGIDeviceVtbl, SetGPUThreadPriority)}, \
    {"IDXGIDevice::GetGPUThreadPriority", offsetof(IDXGIDeviceVtbl, GetGPUThreadPriority)}, \
    {"IDXGIDeviceSubObject::GetDevice", offsetof(IDXGIDeviceSubObjectVtbl, GetDevice)}, \
    {"IDXGIFactory::EnumAdapters", offsetof(IDXGIFactoryVtbl, EnumAdapters)}, \
    {"IDXGIFactory::MakeWindowAssociation", offsetof(IDXGIFactoryVtbl, MakeWindowAssociation)}, \
    {"IDXGIFactory::GetWindowAssociation", offsetof(IDXGIFactoryVtbl, GetWindowAssociation)}, \
    {"IDXGIFactory::CreateSwapChain", offsetof(IDXGIFactoryVtbl, CreateSwapChain)}, \
    {"IDXGIFactory::CreateSoftwareAdapter", offsetof(IDXGIFactoryVtbl, CreateSoftwareAdapter)}, \
    {"IDXGIOutput::GetDesc", offsetof(IDXGIOutputVtbl, GetDesc)}, \
    {"IDXGIOutput::GetDisplayModeList", offsetof(IDXGIOutputVtbl, GetDisplayModeList)}, \
    {"IDXGIOutput::FindClosestMatchingMode", offsetof(IDXGIOutputVtbl, FindClosestMatchingMode)}, \
    {"IDXGIOutput::WaitForVBlank", offsetof(IDXGIOutputVtbl, WaitForVBlank)}, \
    {"IDXGIOutput::TakeOwnership", offsetof(IDXGIOutputVtbl, TakeOwnership)}, \
    {"IDXGIOutput::ReleaseOwnership", offsetof(IDXGIOutputVtbl, ReleaseOwnership)}, \
    {"IDXGIOutput::GetGammaControlCapabilities", offsetof(IDXGIOutputVtbl, GetGammaControlCapabilities)}, \
    {"IDXGIOutput::SetGammaControl", offsetof(IDXGIOutputVtbl, SetGammaControl)}, \
    {"IDXGIOutput::GetGammaControl", offsetof(IDXGIOutputVtbl, GetGammaControl)}, \
    {"IDXGIOutput::SetDisplaySurface", offsetof(IDXGIOutputVtbl, SetDisplaySurface)}, \
    {"IDXGIOutput::GetDisplaySurfaceData", offsetof(IDXGIOutputVtbl, GetDisplaySurfaceData)}, \
    {"IDXGIOutput::GetFrameStatistics", offsetof(IDXGIOutputVtbl, GetFrameStatistics)}, \
    {"IDXGIOutputDuplication::GetDesc", offsetof(IDXGIOutputDuplicationVtbl, GetDesc)}, \
    {"IDXGIOutputDuplication::AcquireNextFrame", offsetof(IDXGIOutputDuplicationVtbl, AcquireNextFrame)}, \
    {"IDXGIOutputDuplication::GetFrameDirtyRects", offsetof(IDXGIOutputDuplicationVtbl, GetFrameDirtyRects)}, \
    {"IDXGIOutputDuplication::GetFrameMoveRects", offsetof(IDXGIOutputDuplicationVtbl, GetFrameMoveRects)}, \
    {"IDXGIOutputDuplication::GetFramePointerShape", offsetof(IDXGIOutputDuplicationVtbl, GetFramePointerShape)}, \
    {"IDXGIOutputDuplication::MapDesktopSurface", offsetof(IDXGIOutputDuplicationVtbl, MapDesktopSurface)}, \
    {"IDXGIOutputDuplication::UnMapDesktopSurface", offsetof(IDXGIOutputDuplicationVtbl, UnMapDesktopSurface)}, \
    {"IDXGIOutputDuplication::ReleaseFrame", offsetof(IDXGIOutputDuplicationVtbl, ReleaseFrame)}, \
    {"IDXGIAdapter1::GetDesc1", offsetof(IDXGIAdapter1Vtbl, GetDesc1)}, \
    {"IDXGIDevice1::SetMaximumFrameLatency", offsetof(IDXGIDevice1Vtbl, SetMaximumFrameLatency)}, \
    {"IDXGIDevice1::GetMaximumFrameLatency", offsetof(IDXGIDevice1Vtbl, GetMaximumFrameLatency)}, \
    {"IDXGIFactory1::EnumAdapters1", offsetof(IDXGIFactory1Vtbl, EnumAdapters1)}, \
    {"IDXGIFactory1::IsCurrent", offsetof(IDXGIFactory1Vtbl, IsCurrent)}, \
    {"IDXGIKeyedMutex::AcquireSync", offsetof(IDXGIKeyedMutexVtbl, AcquireSync)}, \
    {"IDXGIKeyedMutex::ReleaseSync", offsetof(IDXGIKeyedMutexVtbl, ReleaseSync)}, \
    {"IDXGIOutput1::GetDisplayModeList1", offsetof(IDXGIOutput1Vtbl, GetDisplayModeList1)}, \
    {"IDXGIOutput1::FindClosestMatchingMode1", offsetof(IDXGIOutput1Vtbl, FindClosestMatchingMode1)}, \
    {"IDXGIOutput1::GetDisplaySurfaceData1", offsetof(IDXGIOutput1Vtbl, GetDisplaySurfaceData1)}, \
    {"IDXGIOutput1::DuplicateOutput", offsetof(IDXGIOutput1Vtbl, DuplicateOutput)}, \
    {"IDXGIResource::GetSharedHandle", offsetof(IDXGIResourceVtbl, GetSharedHandle)}, \
    {"IDXGIResource::GetUsage", offsetof(IDXGIResourceVtbl, GetUsage)}, \
    {"IDXGIResource::SetEvictionPriority", offsetof(IDXGIResourceVtbl, SetEvictionPriority)}, \
    {"IDXGIResource::GetEvictionPriority", offsetof(IDXGIResourceVtbl, GetEvictionPriority)}, \
    {"IDXGISurface::GetDesc", offsetof(IDXGISurfaceVtbl, GetDesc)}, \
    {"IDXGISurface::Map", offsetof(IDXGISurfaceVtbl, Map)}, \
    {"IDXGISurface::Unmap", offsetof(IDXGISurfaceVtbl, Unmap)}, \
    {"IDXGISwapChain::Present", offsetof(IDXGISwapChainVtbl, Present)}, \
    {"IDXGISwapChain::GetBuffer", offsetof(IDXGISwapChainVtbl, GetBuffer)}, \
    {"IDXGISwapChain::SetFullscreenState", offsetof(IDXGISwapChainVtbl, SetFullscreenState)}, \
    {"IDXGISwapChain::GetFullscreenState", offsetof(IDXGISwapChainVtbl, GetFullscreenState)}, \
    {"IDXGISwapChain::GetDesc", offsetof(IDXGISwapChainVtbl, GetDesc)}, \
    {"IDXGISwapChain::ResizeBuffers", offsetof(IDXGISwapChainVtbl, ResizeBuffers)}, \
    {"IDXGISwapChain::ResizeTarget", offsetof(IDXGISwapChainVtbl, ResizeTarget)}, \
    {"IDXGISwapChain::GetContainingOutput", offsetof(IDXGISwapChainVtbl, GetContainingOutput)}, \
    {"IDXGISwapChain::GetFrameStatistics", offsetof(IDXGISwapChainVtbl, GetFrameStatistics)}, \
    {"IDXGISwapChain::GetLastPresentCount", offsetof(IDXGISwapChainVtbl, GetLastPresentCount)}, \
    {"IDXGIAdapter2::GetDesc2", offsetof(IDXGIAdapter2Vtbl, GetDesc2)}, \
    {"IDXGIDevice2::OfferResources", offsetof(IDXGIDevice2Vtbl, OfferResources)}, \
    {"IDXGIDevice2::ReclaimResources", offsetof(IDXGIDevice2Vtbl, ReclaimResources)}, \
    {"IDXGIDevice2::EnqueueSetEvent", offsetof(IDXGIDevice2Vtbl, EnqueueSetEvent)}, \
    {"IDXGIFactory2::IsWindowedStereoEnabled", offsetof(IDXGIFactory2Vtbl, IsWindowedStereoEnabled)}, \
    {"IDXGIFactory2::CreateSwapChainForHwnd", offsetof(IDXGIFactory2Vtbl, CreateSwapChainForHwnd)}, \
    {"IDXGIFactory2::CreateSwapChainForCoreWindow", offsetof(IDXGIFactory2Vtbl, CreateSwapChainForCoreWindow)}, \
    {"IDXGIFactory2::GetSharedResourceAdapterLuid", offsetof(IDXGIFactory2Vtbl, GetSharedResourceAdapterLuid)}, \
    {"IDXGIFactory2::RegisterStereoStatusWindow", offsetof(IDXGIFactory2Vtbl, RegisterStereoStatusWindow)}, \
    {"IDXGIFactory2::RegisterStereoStatusEvent", offsetof(IDXGIFactory2Vtbl, RegisterStereoStatusEvent)}, \
    {"IDXGIFactory2::UnregisterStereoStatus", offsetof(IDXGIFactory2Vtbl, UnregisterStereoStatus)}, \
    {"IDXGIFactory2::RegisterOcclusionStatusWindow", offsetof(IDXGIFactory2Vtbl, RegisterOcclusionStatusWindow)}, \
    {"IDXGIFactory2::RegisterOcclusionStatusEvent", offsetof(IDXGIFactory2Vtbl, RegisterOcclusionStatusEvent)}, \
    {"IDXGIFactory2::UnregisterOcclusionStatus", offsetof(IDXGIFactory2Vtbl, UnregisterOcclusionStatus)}, \
    {"IDXGIFactory2::CreateSwapChainForComposition", offsetof(IDXGIFactory2Vtbl, CreateSwapChainForComposition)}, \
    {"IDXGIOutput2::SupportsOverlays", offsetof(IDXGIOutput2Vtbl, SupportsOverlays)}, \
    {"IDXGIResource1::CreateSubresourceSurface", offsetof(IDXGIResource1Vtbl, CreateSubresourceSurface)}, \
    {"IDXGIResource1::CreateSharedHandle", offsetof(IDXGIResource1Vtbl, CreateSharedHandle)}, \
    {"IDXGISurface1::GetDC", offsetof(IDXGISurface1Vtbl, GetDC)}, \
    {"IDXGISurface1::ReleaseDC", offsetof(IDXGISurface1Vtbl, ReleaseDC)}, \
    {"IDXGISwapChain1::GetDesc1", offsetof(IDXGISwapChain1Vtbl, GetDesc1)}, \
    {"IDXGISwapChain1::GetFullscreenDesc", offsetof(IDXGISwapChain1Vtbl, GetFullscreenDesc)}, \
    {"IDXGISwapChain1::GetHwnd", offsetof(IDXGISwapChain1Vtbl, GetHwnd)}, \
    {"IDXGISwapChain1::GetCoreWindow", offsetof(IDXGISwapChain1Vtbl, GetCoreWindow)}, \
    {"IDXGISwapChain1::Present1", offsetof(IDXGISwapChain1Vtbl, Present1)}, \
    {"IDXGISwapChain1::IsTemporaryMonoSupported", offsetof(IDXGISwapChain1Vtbl, IsTemporaryMonoSupported)}, \
    {"IDXGISwapChain1::GetRestrictToOutput", offsetof(IDXGISwapChain1Vtbl, GetRestrictToOutput)}, \
    {"IDXGISwapChain1::SetBackgroundColor", offsetof(IDXGISwapChain1Vtbl, SetBackgroundColor)}, \
    {"IDXGISwapChain1::GetBackgroundColor", offsetof(IDXGISwapChain1Vtbl, GetBackgroundColor)}, \
    {"IDXGISwapChain1::SetRotation", offsetof(IDXGISwapChain1Vtbl, SetRotation)}, \
    {"IDXGISwapChain1::GetRotation", offsetof(IDXGISwapChain1Vtbl, GetRotation)}, \
    {"IDXGIAdapter3::RegisterHardwareContentProtectionTeardownStatusEvent", offsetof(IDXGIAdapter3Vtbl, RegisterHardwareContentProtectionTeardownStatusEvent)}, \
    {"IDXGIAdapter3::UnregisterHardwareContentProtectionTeardownStatus", offsetof(IDXGIAdapter3Vtbl, UnregisterHardwareContentProtectionTeardownStatus)}, \
    {"IDXGIAdapter3::QueryVideoMemoryInfo", offsetof(IDXGIAdapter3Vtbl, QueryVideoMemoryInfo)}, \
    {"IDXGIAdapter3::SetVideoMemoryReservation", offsetof(IDXGIAdapter3Vtbl, SetVideoMemoryReservation)}, \
    {"IDXGIAdapter3::RegisterVideoMemoryBudgetChangeNotificationEvent", offsetof(IDXGIAdapter3Vtbl, RegisterVideoMemoryBudgetChangeNotificationEvent)}, \
    {"IDXGIAdapter3::UnregisterVideoMemoryBudgetChangeNotification", offsetof(IDXGIAdapter3Vtbl, UnregisterVideoMemoryBudgetChangeNotification)}, \
    {"IDXGIDevice3::Trim", offsetof(IDXGIDevice3Vtbl, Trim)}, \
    {"IDXGIFactory3::GetCreationFlags", offsetof(IDXGIFactory3Vtbl, GetCreationFlags)}, \
    {"IDXGIOutput3::CheckOverlaySupport", offsetof(IDXGIOutput3Vtbl, CheckOverlaySupport)}, \
    {"IDXGISurface2::GetResource", offsetof(IDXGISurface2Vtbl, GetResource)}, \
    {"IDXGISwapChain2::SetSourceSize", offsetof(IDXGISwapChain2Vtbl, SetSourceSize)}, \
    {"IDXGISwapChain2::GetSourceSize", offsetof(IDXGISwapChain2Vtbl, GetSourceSize)}, \
    {"IDXGISwapChain2::SetMaximumFrameLatency", offsetof(IDXGISwapChain2Vtbl, SetMaximumFrameLatency)}, \
    {"IDXGISwapChain2::GetMaximumFrameLatency", offsetof(IDXGISwapChain2Vtbl, GetMaximumFrameLatency)}, \
    {"IDXGISwapChain2::GetFrameLatencyWaitableObject", offsetof(IDXGISwapChain2Vtbl, GetFrameLatencyWaitableObject)}, \
    {"IDXGISwapChain2::SetMatrixTransform", offsetof(IDXGISwapChain2Vtbl, SetMatrixTransform)}, \
    {"IDXGISwapChain2::GetMatrixTransform", offsetof(IDXGISwapChain2Vtbl, GetMatrixTransform)}, \
    {"IDXGIAdapter4::GetDesc3", offsetof(IDXGIAdapter4Vtbl, GetDesc3)}, \
    {"IDXGIDevice4::OfferResources1", offsetof(IDXGIDevice4Vtbl, OfferResources1)}, \
    {"IDXGIDevice4::ReclaimResources1", offsetof(IDXGIDevice4Vtbl, ReclaimResources1)}, \
    {"IDXGIFactory4::EnumAdapterByLuid", offsetof(IDXGIFactory4Vtbl, EnumAdapterByLuid)}, \
    {"IDXGIFactory4::EnumWarpAdapter", offsetof(IDXGIFactory4Vtbl, EnumWarpAdapter)}, \
    {"IDXGIOutput4::CheckOverlayColorSpaceSupport", offsetof(IDXGIOutput4Vtbl, CheckOverlayColorSpaceSupport)}, \
    {"IDXGISwapChain3::GetCurrentBackBufferIndex", offsetof(IDXGISwapChain3Vtbl, GetCurrentBackBufferIndex)}, \
    {"IDXGISwapChain3::CheckColorSpaceSupport", offsetof(IDXGISwapChain3Vtbl, CheckColorSpaceSupport)}, \
    {"IDXGISwapChain3::SetColorSpace1", offsetof(IDXGISwapChain3Vtbl, SetColorSpace1)}, \
    {"IDXGISwapChain3::ResizeBuffers1", offsetof(IDXGISwapChain3Vtbl, ResizeBuffers1)}, \
    {"IDXGIFactory5::CheckFeatureSupport", offsetof(IDXGIFactory5Vtbl, CheckFeatureSupport)}, \
    {"IDXGIOutput5::DuplicateOutput1", offsetof(IDXGIOutput5Vtbl, DuplicateOutput1)}, \
    {"IDXGISwapChain4::SetHDRMetaData", offsetof(IDXGISwapChain4Vtbl, SetHDRMetaData)}, \
    {"IDXGIFactory6::EnumAdapterByGpuPreference", offsetof(IDXGIFactory6Vtbl, EnumAdapterByGpuPreference)}, \
    {"IDXGIOutput6::GetDesc1", offsetof(IDXGIOutput6Vtbl, GetDesc1)}, \
    {"IDXGIOutput6::CheckHardwareCompositionSupport", offsetof(IDXGIOutput6Vtbl, CheckHardwareCompositionSupport)}, \
    {"IDXGIFactory7::RegisterAdaptersChangedEvent", offsetof(IDXGIFactory7Vtbl, RegisterAdaptersChangedEvent)}, \
    {"IDXGIFactory7::UnregisterAdaptersChangedEvent", offsetof(IDXGIFactory7Vtbl, UnregisterAdaptersChangedEvent)}, \

#endif
