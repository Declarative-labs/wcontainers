/* Exactly sized bytes across both glues, for tests/exact (compiled with AddressSanitizer in its sanitizer run).

   Two parts, each a C program as Microsoft's headers lay it out (d3d11.h's tables, called through their slots):

   - A caller of the serving glue's exports: it hands over initial data and uploads in heap blocks of exactly the
     length the test names (the reference's), and touches exactly the bytes the test names of the memory Map lends,
     so that the serving glue reading one byte past an upload, or lending one byte too few, is an AddressSanitizer
     report.
   - A stand-in system for the calling glue: d3d11.dll's device, immediate context, buffers and 1D, 2D and 3D textures,
     which read exactly the length the test names of every initial subresource and upload, and lend from Map a heap
     block of exactly the length the test names, so that the calling glue passing fewer bytes than the documentation
     makes the system read, or viewing more than it lends, is an AddressSanitizer report.

   Slots (d3d11.h, the order of each interface's methods after IUnknown's three): ID3D11Device CreateBuffer 3,
   CreateTexture1D 4, CreateTexture2D 5, CreateTexture3D 6, GetImmediateContext 40; ID3D11DeviceContext Map 14, Unmap 15,
   UpdateSubresource 48, CreateQuery 24; ID3D11DeviceChild GetDevice 3; ID3D11Asynchronous GetDataSize 7, ID3D11Query
   GetDesc 8, ID3D11Query1 GetDesc1 9; ID3D11Resource GetType 7; GetDesc 10 of each resource;
   ID3D11Multithread Enter 3, Leave 4, SetMultithreadProtected 5, GetMultithreadProtected 6. */

#include <stdatomic.h>
#include <stdint.h>
#include <stdlib.h>
#include <string.h>

typedef int32_t HRESULT;
typedef void *Entry;

#define S_OK 0
#define S_FALSE 1
#define E_NOTIMPL ((HRESULT)0x80004001u)
#define E_NOINTERFACE ((HRESULT)0x80004002u)
#define E_POINTER ((HRESULT)0x80004003u)
#define E_INVALIDARG ((HRESULT)0x80070057u)

typedef struct {
    const void *pSysMem;
    uint32_t SysMemPitch, SysMemSlicePitch;
} SUBRESOURCE_DATA;

typedef struct {
    void *pData;
    uint32_t RowPitch, DepthPitch;
} MAPPED_SUBRESOURCE;

/* The entry at `index` of an object's table. */
#define SLOT(object, index, type) ((type)((*(Entry **)(object))[index]))

typedef HRESULT (*CreateDeviceFunction)(void *, int32_t, void *, uint32_t, const int32_t *, uint32_t, uint32_t, void **,
                                        int32_t *, void **);
typedef HRESULT (*CreateResourceFunction)(void *, const void *, const SUBRESOURCE_DATA *, void **);
typedef HRESULT (*MapFunction)(void *, void *, uint32_t, int32_t, uint32_t, MAPPED_SUBRESOURCE *);
typedef void (*UnmapFunction)(void *, void *, uint32_t);
typedef void (*UpdateFunction)(void *, void *, uint32_t, const uint32_t *, const void *, uint32_t, uint32_t);
typedef uint32_t (*CountFunction)(void *);

/* A heap block of exactly `length` bytes (malloc(0) for none, which AddressSanitizer reports any access to), filled. */
static uint8_t *exact_block(uint64_t length, uint32_t seed) {
    uint8_t *bytes = malloc((size_t)length);
    for (uint64_t at = 0; at < length; at++) bytes[at] = (uint8_t)(at * 31u + seed);
    return bytes;
}

/* ---- The caller of the serving glue. ---- */

HRESULT exact_create_device(uintptr_t create, void **device, void **context) {
    int32_t level = 0xb000, made = 0;
    /* D3D_DRIVER_TYPE_HARDWARE, no flags, D3D11_SDK_VERSION. */
    return ((CreateDeviceFunction)create)(NULL, 1, NULL, 0, &level, 1, 7, device, &made, context);
}

/* Creates a resource of `kind` (0 buffer, 1, 2 or 3 the texture's dimensions) from `desc`'s bytes, with `count`
   subresources of initial data, each a block of exactly `lengths[at]` bytes at its pitches (none for `count` 0). */
HRESULT exact_create(void *device, uint32_t kind, const void *desc, uint32_t count, const uint64_t *lengths,
                     const uint32_t *pitches, const uint32_t *slice_pitches, void **out) {
    SUBRESOURCE_DATA *initial = count ? calloc(count, sizeof *initial) : NULL;
    for (uint32_t at = 0; at < count; at++) {
        initial[at].pSysMem = exact_block(lengths[at], at);
        initial[at].SysMemPitch = pitches[at];
        initial[at].SysMemSlicePitch = slice_pitches[at];
    }
    HRESULT status = SLOT(device, 3 + kind, CreateResourceFunction)(device, desc, initial, out);
    for (uint32_t at = 0; at < count; at++) free((void *)initial[at].pSysMem);
    free(initial);
    return status;
}

/* UpdateSubresource from a block of exactly `length` bytes; `region` is the box's six words, or null. */
void exact_update(void *context, void *resource, uint32_t subresource, const uint32_t *region, uint64_t length,
                  uint32_t row_pitch, uint32_t depth_pitch) {
    uint8_t *bytes = exact_block(length, subresource);
    SLOT(context, 48, UpdateFunction)(context, resource, subresource, region, bytes, row_pitch, depth_pitch);
    free(bytes);
}

/* Maps, reads and writes back each of the first `touch(row pitch, depth pitch)` bytes Map lent, and unmaps; writes how
   many bytes it touched. */
HRESULT exact_map(void *context, void *resource, uint32_t subresource, int32_t map_type,
                  uint64_t (*touch)(uint32_t, uint32_t), uint64_t *touched) {
    MAPPED_SUBRESOURCE mapped = {0};
    HRESULT status = SLOT(context, 14, MapFunction)(context, resource, subresource, map_type, 0, &mapped);
    if (status < 0) return status;
    uint64_t length = touch(mapped.RowPitch, mapped.DepthPitch);
    volatile uint8_t *bytes = mapped.pData;
    for (uint64_t at = 0; at < length; at++) bytes[at] = (uint8_t)(bytes[at] ^ 0x5a);
    *touched = length;
    SLOT(context, 15, UnmapFunction)(context, resource, subresource);
    return S_OK;
}

/* Maps through the serving glue as `map_type`, copies the bytes lent (the length `touch` gives from the pitches, at most
   `room`) into `into`, and unmaps: what a C program reads of the memory lent. */
HRESULT exact_map_read(void *context, void *resource, uint32_t subresource, int32_t map_type,
                       uint64_t (*touch)(uint32_t, uint32_t), uint8_t *into, uint64_t room, uint64_t *read) {
    MAPPED_SUBRESOURCE mapped = {0};
    HRESULT status = SLOT(context, 14, MapFunction)(context, resource, subresource, map_type, 0, &mapped);
    if (status < 0) return status;
    uint64_t length = touch(mapped.RowPitch, mapped.DepthPitch);
    if (length > room) length = room;
    volatile uint8_t *bytes = mapped.pData;
    for (uint64_t at = 0; at < length; at++) into[at] = bytes[at];
    *read = length;
    SLOT(context, 15, UnmapFunction)(context, resource, subresource);
    return S_OK;
}

uint32_t exact_release(void *object) { return SLOT(object, 2, CountFunction)(object); }

/* Maps through the serving glue as `map_type` and leaves the subresource mapped: writes `fill` over the first `count`
   bytes lent, writes where Map lent (what Map wrote: null when refused), and returns Map's status. */
HRESULT exact_map_held(void *context, void *resource, uint32_t subresource, int32_t map_type, uint8_t fill,
                       uint64_t count, void **data) {
    MAPPED_SUBRESOURCE mapped = {(void *)1, 1, 1};
    HRESULT status = SLOT(context, 14, MapFunction)(context, resource, subresource, map_type, 0, &mapped);
    *data = mapped.pData;
    if (status < 0) return status;
    volatile uint8_t *bytes = mapped.pData;
    for (uint64_t at = 0; at < count; at++) bytes[at] = fill;
    return status;
}

/* Unmaps through the serving glue. */
void exact_unmap(void *context, void *resource, uint32_t subresource) {
    SLOT(context, 15, UnmapFunction)(context, resource, subresource);
}

/* The values the calling glue's pins never pass, handed to the serving glue directly: it passes them on (the pins are
   the calling glue's, for the system). Slots: ID3D11Device SetExceptionMode 41; ID3D11InfoQueue SetBreakOnCategory 30,
   SetBreakOnSeverity 31, SetBreakOnID 32; ID3D11Device OpenSharedResource 28. */
typedef HRESULT (*SetExceptionModeFunction)(void *, uint32_t);
typedef HRESULT (*SetBreakFunction)(void *, int32_t, int32_t);

HRESULT exact_set_exception_mode(void *device, uint32_t flags) {
    return SLOT(device, 41, SetExceptionModeFunction)(device, flags);
}

/* ID3D11Device::OpenSharedResource (slot 28) of the handle `handle`, for the interface whose 16 bytes `iid` holds. */
typedef HRESULT (*OpenSharedFunction)(void *, uintptr_t, const void *, void **);
HRESULT exact_open_shared(void *device, uintptr_t handle, const void *iid, void **out) {
    return SLOT(device, 28, OpenSharedFunction)(device, handle, iid, out);
}

HRESULT exact_set_break(void *queue, uint32_t slot, int32_t value, int32_t enable) {
    return SLOT(queue, slot, SetBreakFunction)(queue, value, enable);
}

/* ID3D11Device1 CreateDeviceContextState 47 (d3d11_1.h): a context state of feature level 11_0 and SDK version 7,
   emulating the interface whose 16 bytes `emulated` holds. ID3D11DeviceContext1 SwapDeviceContextState 131: swaps in
   `state`, writing the state swapped out through `previous` (which may be null: d3d11_1.h's _Outptr_opt_). */
typedef HRESULT (*CreateStateFunction)(void *, uint32_t, const int32_t *, uint32_t, uint32_t, const void *, int32_t *, void **);
typedef void (*SwapStateFunction)(void *, void *, void **);
HRESULT exact_create_context_state(void *device1, const void *emulated, void **out) {
    int32_t level = 0xb000, chosen = 0;
    return SLOT(device1, 47, CreateStateFunction)(device1, 0, &level, 1, 7, emulated, &chosen, out);
}
void exact_swap_state(void *context1, void *state, void **previous) {
    SLOT(context1, 131, SwapStateFunction)(context1, state, previous);
}

/* QueryInterface (slot 0) of `object` for the interface whose 16 bytes `iid` holds. */
typedef HRESULT (*QueryFunction)(void *, const void *, void **);
HRESULT exact_query(void *object, const void *iid, void **out) { return SLOT(object, 0, QueryFunction)(object, iid, out); }

/* A getter of one interface pointer that returns nothing, called at `slot` of `object`'s table (d3d11.h's order:
   ID3D11Device::GetImmediateContext 40, ID3D11Device1::GetImmediateContext1 43, ID3D11Device2::GetImmediateContext2 50
   (after ID3D11Device1's seven), ID3D11Device3::GetImmediateContext3 61, ID3D11DeviceChild::GetDevice 3, ID3D11ClassInstance::GetClassLinkage 7), its
   out holding 0xa5 bytes first: what it wrote there. */
typedef void (*GetterFunction)(void *, void **);
void *exact_get(void *object, uint32_t slot) {
    void *out;
    memset(&out, 0xa5, sizeof out);
    SLOT(object, slot, GetterFunction)(object, &out);
    return out;
}

/* ID3D11Device::CreateClassLinkage (slot 19), then ID3D11ClassLinkage::CreateClassInstance (slot 8) of a class named
   "known", every offset 0: the linkage and the instance, and the status of the last call made. */
typedef HRESULT (*CreateLinkageFunction)(void *, void **);
typedef HRESULT (*CreateInstanceFunction)(void *, const char *, uint32_t, uint32_t, uint32_t, uint32_t, void **);
HRESULT exact_class_instance(void *device, void **linkage, void **instance) {
    HRESULT status = SLOT(device, 19, CreateLinkageFunction)(device, linkage);
    if (status < 0) return status;
    return SLOT(*linkage, 8, CreateInstanceFunction)(*linkage, "known", 0, 0, 0, 0, instance);
}

/* ID3D11DeviceContext::OMSetRenderTargetsAndUnorderedAccessViews (slot 34, d3d11.h's order) of `context`, as given. */
typedef void (*SetTargetsAndViewsFunction)(void *, uint32_t, void *const *, void *, uint32_t, uint32_t, void *const *,
                                           const uint32_t *);
void exact_set_targets_and_views(void *context, uint32_t targets, void *const *target_views, void *depth_view,
                                 uint32_t start, uint32_t views, void *const *access_views, const uint32_t *counts) {
    SLOT(context, 34, SetTargetsAndViewsFunction)(context, targets, target_views, depth_view, start, views, access_views,
                                                  counts);
}

/* ID3D11DeviceContext::OMSetBlendState (slot 35) of `context`, as given. */
typedef void (*SetBlendFunction)(void *, void *, const float *, uint32_t);
void exact_set_blend(void *context, void *state, const float *factor, uint32_t mask) {
    SLOT(context, 35, SetBlendFunction)(context, state, factor, mask);
}

/* A getter of `count` objects from `start` (ID3D11DeviceContext::VSGetConstantBuffers, slot 72, and its like), `out` as
   given. */
typedef void (*GetObjectsFunction)(void *, uint32_t, uint32_t, void **);
void exact_get_objects(void *context, uint32_t slot, uint32_t start, uint32_t count, void **out) {
    SLOT(context, slot, GetObjectsFunction)(context, start, count, out);
}

/* A setter of `count` objects from `start` (ID3D11DeviceContext::VSSetConstantBuffers, slot 7, and its like), `objects`
   as given. */
typedef void (*SetObjectsFunction)(void *, uint32_t, uint32_t, void *const *);
void exact_set_objects(void *context, uint32_t slot, uint32_t start, uint32_t count, void *const *objects) {
    SLOT(context, slot, SetObjectsFunction)(context, start, count, objects);
}

/* ID3D11Device::GetPrivateData (slot 34) of `device`: the data of `guid`, `*size` bytes at `data`, the status. */
typedef HRESULT (*GetPrivateDataFunction)(void *, const void *, uint32_t *, void *);
HRESULT exact_get_private_data(void *device, const void *guid, uint32_t *size, void *data) {
    return SLOT(device, 34, GetPrivateDataFunction)(device, guid, size, data);
}

/* ID3D11Device::CheckCounter (slot 32) of `device`: the counter of `desc` (two words), its type and active counters
   written through `type` and `active`, no names asked; the status. */
typedef HRESULT (*CheckCounterFunction)(void *, const void *, uint32_t *, uint32_t *, char *, uint32_t *, char *,
                                        uint32_t *, char *, uint32_t *);
HRESULT exact_check_counter(void *device, const uint32_t *desc, uint32_t *type, uint32_t *active) {
    return SLOT(device, 32, CheckCounterFunction)(device, desc, type, active, NULL, NULL, NULL, NULL, NULL, NULL);
}

/* ID3D11DeviceContext::IASetVertexBuffers (slot 18) of `context`: `count` buffers from slot `start`, with their strides
   and offsets, as given. */
typedef void (*SetVertexBuffersFunction)(void *, uint32_t, uint32_t, void *const *, const uint32_t *, const uint32_t *);
void exact_set_vertex_buffers(void *context, uint32_t start, uint32_t count, void *const *buffers, const uint32_t *strides,
                              const uint32_t *offsets) {
    SLOT(context, 18, SetVertexBuffersFunction)(context, start, count, buffers, strides, offsets);
}

/* IDXGISwapChain::GetBuffer (slot 9, dxgi.h) of `swap_chain`: buffer `index` asked for as `riid` (as given), the status;
   `*out` held 0xa5 bytes before. */
typedef HRESULT (*GetBufferFunction)(void *, uint32_t, const void *, void **);
HRESULT exact_get_buffer(void *swap_chain, uint32_t index, const void *riid, void **out) {
    memset(out, 0xa5, sizeof *out);
    return SLOT(swap_chain, 9, GetBufferFunction)(swap_chain, index, riid, out);
}

/* ID3D11DeviceContext::RSSetViewports (slot 44) of `context`: `count` viewports at `viewports`, as given. */
typedef void (*SetCountedFunction)(void *, uint32_t, const void *);
void exact_set_viewports(void *context, uint32_t count, const void *viewports) {
    SLOT(context, 44, SetCountedFunction)(context, count, viewports);
}

/* ID3D11DeviceContext::RSGetViewports (slot 95): `*count` in, the number answered out; `viewports` as given. */
typedef void (*GetCountedFunction)(void *, uint32_t *, void *);
void exact_get_viewports(void *context, uint32_t *count, void *viewports) {
    SLOT(context, 95, GetCountedFunction)(context, count, viewports);
}

/* The entries of `object`'s own table called with `this` in its place (a C program's wrong pointer): IUnknown's
   QueryInterface, AddRef and Release, and, for a context's table, Map of `resource` (writing where Map lent). */
HRESULT exact_query_as(void *object, void *this, const void *iid, void **out) {
    return SLOT(object, 0, QueryFunction)(this, iid, out);
}
uint32_t exact_add_ref_as(void *object, void *this) { return SLOT(object, 1, CountFunction)(this); }
uint32_t exact_release_as(void *object, void *this) { return SLOT(object, 2, CountFunction)(this); }
HRESULT exact_map_as(void *context, void *this, void *resource, uint32_t subresource, int32_t map_type, void **data) {
    MAPPED_SUBRESOURCE mapped = {(void *)1, 1, 1};
    HRESULT status = SLOT(context, 14, MapFunction)(this, resource, subresource, map_type, 0, &mapped);
    *data = mapped.pData;
    return status;
}

/* DXGI's calls whose values the calling glue never passes (pinned: never called, or a module), handed to the serving
   glue directly: IDXGIDevice2 OfferResources 14 and ReclaimResources 15, IDXGIDevice4 OfferResources1 18 and
   ReclaimResources1 19 (dxgi1_2.h, dxgi1_5.h), each of the one resource `resource`; IDXGIFactory CreateSoftwareAdapter 11
   (dxgi.h). */
typedef HRESULT (*OfferFunction)(void *, uint32_t, void *const *, int32_t);
typedef HRESULT (*Offer1Function)(void *, uint32_t, void *const *, int32_t, uint32_t);
typedef HRESULT (*ReclaimFunction)(void *, uint32_t, void *const *, int32_t *);
typedef HRESULT (*SoftwareAdapterFunction)(void *, uintptr_t, void **);
HRESULT exact_offer(void *device, void *resource, int32_t priority) {
    return SLOT(device, 14, OfferFunction)(device, 1, &resource, priority);
}
HRESULT exact_reclaim(void *device, void *resource, int32_t *discarded) {
    return SLOT(device, 15, ReclaimFunction)(device, 1, &resource, discarded);
}
HRESULT exact_offer1(void *device, void *resource, int32_t priority, uint32_t flags) {
    return SLOT(device, 18, Offer1Function)(device, 1, &resource, priority, flags);
}
HRESULT exact_reclaim1(void *device, void *resource, int32_t *results) {
    return SLOT(device, 19, ReclaimFunction)(device, 1, &resource, results);
}
HRESULT exact_software_adapter(void *factory, uintptr_t module, void **adapter) {
    return SLOT(factory, 11, SoftwareAdapterFunction)(factory, module, adapter);
}

/* CreateDeferredContext of each device version (ID3D11Device 27, ID3D11Device1 44, ID3D11Device2 51, ID3D11Device3 62:
   d3d11.h, d3d11_1.h, d3d11_2.h, d3d11_3.h), which the calling glue never calls, with the flags `flags`. */
typedef HRESULT (*DeferredFunction)(void *, uint32_t, void **);
HRESULT exact_deferred(void *device, uint32_t slot, uint32_t flags, void **out) {
    return SLOT(device, slot, DeferredFunction)(device, flags, out);
}

/* IDXGIInfoQueue's breaks (dxgidebug.h: SetBreakOnCategory 32, SetBreakOnSeverity 33, SetBreakOnID 34), each taking the
   producer's DXGI_DEBUG_ID (a GUID) by value, turned on for `value`. */
typedef struct {
    uint32_t data1;
    uint16_t data2, data3;
    uint8_t data4[8];
} ExactGuid;
typedef HRESULT (*DxgiBreakFunction)(void *, ExactGuid, int32_t, int32_t);
HRESULT exact_dxgi_break(void *queue, uint32_t slot, int32_t value, int32_t enable) {
    ExactGuid producer = {0x25cddaa4, 0xb1c6, 0x47e1, {0xac, 0x3e, 0x98, 0x87, 0x5b, 0x5a, 0x2e, 0x2a}};
    return SLOT(queue, slot, DxgiBreakFunction)(queue, producer, value, enable);
}

/* D3D11CreateDevice with the software rasterizer module `module` (D3D_DRIVER_TYPE_SOFTWARE, 4). */
HRESULT exact_create_device_with_module(uintptr_t create, uintptr_t module, void **device, void **context) {
    int32_t level = 0xb000, made = 0;
    return ((CreateDeviceFunction)create)(NULL, 4, (void *)module, 0, &level, 1, 7, device, &made, context);
}

/* D3D11CreateDevice (d3d11.h) with the first `count` levels of a list of 17 (11_0 each; none: null): the level it
   answers is written to `level`. */
HRESULT exact_create_device_levels(uintptr_t create, uint32_t count, int32_t *level, void **device, void **context) {
    int32_t levels[17];
    for (uint32_t at = 0; at < 17; at++) levels[at] = 0xb000;
    return ((CreateDeviceFunction)create)(NULL, 1, NULL, 0, count ? levels : NULL, count, 7, device, level, context);
}

/* D3D11CreateDeviceAndSwapChain (d3d11.h) with no levels and no swap chain description: the level it answers is
   written to `level`. */
typedef HRESULT (*CreateDeviceAndSwapChainFunction)(void *, int32_t, void *, uint32_t, const int32_t *, uint32_t, uint32_t,
                                                    const void *, void **, void **, int32_t *, void **);
HRESULT exact_create_device_and_swap_chain(uintptr_t create, int32_t *level, void **swap_chain, void **device,
                                           void **context) {
    return ((CreateDeviceAndSwapChainFunction)create)(NULL, 1, NULL, 0, NULL, 0, 7, NULL, swap_chain, device, level,
                                                      context);
}

/* IUnknown::AddRef (slot 1) of `object`: the count it answers. */
uint32_t exact_add_ref(void *object) { return SLOT(object, 1, CountFunction)(object); }

/* The serving glue's calls the calling glue never makes of the system, each made here as a program would:
   ID3D11DeviceContext ClearRenderTargetView 50 (d3d11.h) and ID3D11DeviceContext1 DiscardView 118 (d3d11_1.h) of a view,
   ID3D11SwitchToRef SetUseRef 3 (d3d11sdklayers.h), ID3D11VideoContext ReleaseDecoderBuffer 8 (d3d11.h), IDXGISurface1
   GetDC 11 and ReleaseDC 12 (dxgi.h; a RECT is four LONGs). */
typedef void (*ClearViewFunction)(void *, void *, const float *);
typedef void (*DiscardViewFunction)(void *, void *);
typedef int32_t (*SetUseRefFunction)(void *, int32_t);
typedef HRESULT (*ReleaseDecoderBufferFunction)(void *, void *, int32_t);
typedef HRESULT (*GetDcFunction)(void *, int32_t, uintptr_t *);
typedef HRESULT (*ReleaseDcFunction)(void *, const int32_t *);
void exact_clear_render_target_view(void *context, void *view) {
    static const float color[4] = {0.25f, 0.5f, 0.75f, 1.0f};
    SLOT(context, 50, ClearViewFunction)(context, view, color);
}
void exact_discard_view(void *context, void *view) { SLOT(context, 118, DiscardViewFunction)(context, view); }
int32_t exact_set_use_ref(void *switch_to_ref, int32_t use_ref) {
    return SLOT(switch_to_ref, 3, SetUseRefFunction)(switch_to_ref, use_ref);
}
HRESULT exact_release_decoder_buffer(void *video, void *decoder, int32_t type) {
    return SLOT(video, 8, ReleaseDecoderBufferFunction)(video, decoder, type);
}
/* More of them: ID3D11DeviceContext CopyResource 47 (to name a resource), ID3D11DeviceContext1 CopySubresourceRegion1
   115, DiscardResource 117 and DiscardView1 133 (d3d11_1.h), ID3D11Multithread SetMultithreadProtected 5 (d3d11_4.h),
   ID3D11Device1 CreateDeviceContextState 47 (d3d11_1.h; one level, 11_0). */
typedef void (*CopyResourceFunction)(void *, void *, void *);
typedef void (*CopyRegion1Function)(void *, void *, uint32_t, uint32_t, uint32_t, uint32_t, void *, uint32_t, const void *,
                                    uint32_t);
typedef void (*DiscardResourceFunction)(void *, void *);
typedef void (*DiscardView1Function)(void *, void *, const int32_t *, uint32_t);
typedef int32_t (*SetProtectedFunction)(void *, int32_t);
typedef HRESULT (*ContextStateFunction)(void *, uint32_t, const int32_t *, uint32_t, uint32_t, const void *, int32_t *,
                                        void **);
/* D3D11_INPUT_ELEMENT_DESC and D3D11_SO_DECLARATION_ENTRY, field by field as d3d11.h declares them. */
typedef struct {
    const char *name;
    uint32_t index;
    int32_t format;
    uint32_t slot, offset;
    int32_t classification;
    uint32_t rate;
} INPUT_ELEMENT;
typedef struct {
    uint32_t stream;
    const char *name;
    uint32_t index;
    uint8_t start, count, slot;
} SO_ENTRY;

/* ID3D11Device::CreateInputLayout (slot 11): two elements (exact.rs `named_elements` states the same), the second's
   semantic name `name`, over one byte of shader. */
HRESULT exact_input_layout(void *device, const char *name, void **out) {
    static const uint8_t CODE[1] = {0x44};
    INPUT_ELEMENT elements[2] = {{"POSITION", 0, 6, 0, 0, 0, 0}, {name, 1, 28, 1, 12, 1, 2}};
    return SLOT(device, 11, HRESULT(*)(void *, const INPUT_ELEMENT *, uint32_t, const void *, size_t, void **))(device, elements, 2, CODE, sizeof CODE, out);
}

/* ID3D11Device::CreateGeometryShaderWithStreamOutput (slot 14): one byte of shader, two entries (exact.rs `named_entries`
   states the same), the second's semantic name `name` (null: a gap), one stride of 48, stream 0 rasterized, no class
   linkage. */
HRESULT exact_stream_output(void *device, const char *name, void **out) {
    static const uint8_t CODE[1] = {0x55};
    SO_ENTRY entries[2] = {{0, "SV_Position", 0, 0, 4, 0}, {0, name, 1, 0, 8, 0}};
    uint32_t strides[1] = {48};
    return SLOT(device, 14, HRESULT(*)(void *, const void *, size_t, const SO_ENTRY *, uint32_t, const uint32_t *, uint32_t, uint32_t, void *, void **))(
        device, CODE, sizeof CODE, entries, 2, strides, 1, 0, NULL, out);
}

void exact_copy_resource(void *context, void *destination, void *source) {
    SLOT(context, 47, CopyResourceFunction)(context, destination, source);
}
void exact_copy_region1(void *context, void *destination, void *source, uint32_t flags) {
    SLOT(context, 115, CopyRegion1Function)(context, destination, 0, 0, 0, 0, source, 0, NULL, flags);
}
void exact_discard_resource(void *context, void *resource) { SLOT(context, 117, DiscardResourceFunction)(context, resource); }
void exact_discard_view1(void *context, void *view, const int32_t *rects, uint32_t count) {
    SLOT(context, 133, DiscardView1Function)(context, view, rects, count);
}
int32_t exact_set_protected(void *multithread, int32_t protect) {
    return SLOT(multithread, 5, SetProtectedFunction)(multithread, protect);
}
HRESULT exact_context_state(void *device, uint32_t flags, const void *iid, void **state) {
    int32_t level = 0xb000, chosen = 0;
    return SLOT(device, 47, ContextStateFunction)(device, flags, &level, 1, 7, iid, &chosen, state);
}
HRESULT exact_get_dc(void *surface, int32_t discard, uintptr_t *dc) { return SLOT(surface, 11, GetDcFunction)(surface, discard, dc); }
HRESULT exact_release_dc(void *surface, const int32_t *dirty) { return SLOT(surface, 12, ReleaseDcFunction)(surface, dirty); }

/* ---- The stand-in system. ---- */

enum {
    KIND_DEVICE,
    KIND_CONTEXT,
    KIND_MULTITHREAD,
    KIND_BUFFER,
    KIND_TEXTURE_1D,
    KIND_TEXTURE_2D,
    KIND_TEXTURE_3D,
    KIND_QUERY,
    KIND_PREDICATE,
    KINDS
};

/* Each kind's description size: D3D11_BUFFER_DESC 24, D3D11_TEXTURE1D_DESC 32, D3D11_TEXTURE2D_DESC 44,
   D3D11_TEXTURE3D_DESC 36, D3D11_QUERY_DESC 8. */
static const size_t DESC_SIZE[KINDS] = {0, 0, 0, 24, 32, 44, 36, 8, 8};
/* D3D11_RESOURCE_DIMENSION of each resource kind. */
static const int32_t DIMENSION[KINDS] = {0, 0, 0, 1, 2, 3, 4, 0, 0};

typedef struct Object {
    Entry *table;
    atomic_uint references;
    int kind;
    uint8_t desc[48];
} Object;

/* The interface ids each kind answers, as the test gives them (16 bytes each). */
static uint8_t answered[KINDS][16][16];
static size_t answered_count[KINDS];

/* What the test expects the system to read or lend next. */
static uint64_t expected[4096];
static size_t expected_count;
static uint32_t map_row_pitch, map_depth_pitch;
static uint64_t map_length;
static void *mapped_block;

/* A sum of every byte the system read, so that no read is optimized away. */
static volatile uint64_t read_sum;

/* Reads each of `length` bytes at `bytes`, one by one, as the system would. */
static void read_exactly(const void *bytes, uint64_t length) {
    const volatile uint8_t *at = bytes;
    uint64_t sum = 0;
    for (uint64_t index = 0; index < length; index++) sum += at[index];
    read_sum += sum;
}

/* What the system saw: creations, uploads, maps, unmaps, calls of a slot it does not serve, unmaps of another resource
   or subresource than the one mapped, and devices made. */
static atomic_ullong seen[7];
/* The resource and subresource the one Map lent. */
static void *mapped_resource;
static uint32_t mapped_subresource;

static Entry device_table[96], context_table[160], multithread_table[7], resource_table[16], query_table[16];
static Object device = {device_table, 1, KIND_DEVICE, {0}};
static Object context = {context_table, 1, KIND_CONTEXT, {0}};
static Object multithread = {multithread_table, 1, KIND_MULTITHREAD, {0}};

void exact_system_answer(uint32_t kind, const uint8_t *iids, size_t count) {
    if (kind >= KINDS || count > 16) return;
    memcpy(answered[kind], iids, count * 16);
    answered_count[kind] = count;
}

void exact_system_expect(const uint64_t *lengths, size_t count) {
    if (count > sizeof expected / sizeof *expected) count = 0;
    memcpy(expected, lengths, count * sizeof *lengths);
    expected_count = count;
}

void exact_system_map_with(uint32_t row_pitch, uint32_t depth_pitch, uint64_t length) {
    map_row_pitch = row_pitch;
    map_depth_pitch = depth_pitch;
    map_length = length;
}

/* While `null` is set, Map answers S_OK and lends nothing: a null pData. */
static int map_null;
void exact_system_map_null(int null) { map_null = null; }

void exact_system_seen(uint64_t *out) {
    for (int at = 0; at < 7; at++) out[at] = atomic_load(&seen[at]);
}

static intptr_t not_served(void) {
    atomic_fetch_add(&seen[4], 1);
    return E_NOTIMPL;
}

static uint32_t add_ref(void *this) { return atomic_fetch_add(&((Object *)this)->references, 1) + 1; }

static uint32_t release(void *this) {
    Object *object = this;
    uint32_t left = atomic_fetch_sub(&object->references, 1) - 1;
    if (left == 0 && object->kind >= KIND_BUFFER) free(object);
    return left;
}

/* IDXGIDevice's face of the stand-in device, asked by the interface id the test names (dxgi.h's table: CreateSurface at
   slot 8): CreateSurface counts its calls and keeps the count of surfaces asked, and makes none (E_NOTIMPL). */
static Entry dxgi_device_table[16];
static Object dxgi_device = {dxgi_device_table, 1, KIND_DEVICE, {0}};
static uint8_t dxgi_device_iid[16];
static int dxgi_device_answered;
static atomic_ullong surfaces_asked, surfaces_count;

void exact_system_answer_dxgi_device(const uint8_t *iid) {
    memcpy(dxgi_device_iid, iid, 16);
    dxgi_device_answered = 1;
}

/* The calls of CreateSurface the stand-in saw, and the count of surfaces the last one asked. */
void exact_system_surfaces(uint64_t *out) {
    out[0] = atomic_load(&surfaces_asked);
    out[1] = atomic_load(&surfaces_count);
}

static HRESULT create_surface(void *this, const void *desc, uint32_t count, uint32_t usage, const void *shared, void **out) {
    (void)this, (void)desc, (void)usage, (void)shared, (void)out;
    atomic_fetch_add(&surfaces_asked, 1);
    atomic_store(&surfaces_count, count);
    return E_NOTIMPL;
}

/* The lists the stand-in answers how many of first (the context's RSGetViewports and RSGetScissorRects, slots 95 and 96;
   IDXGIOutput's GetDisplayModeList and IDXGIOutput1's GetDisplayModeList1, slots 8 and 19): asked with no array, each
   answers the count the test set; asked with an array, it keeps the room it was given and answers no element. */
static atomic_uint rooms_answer;
static atomic_ullong rooms_asked, rooms_given, rooms_last;
static Entry output_table[32];

void exact_system_rooms(uint32_t answer) { atomic_store(&rooms_answer, answer); }

/* The calls of those lists the stand-in saw, those given an array, and the room the last of these was given. */
void exact_system_rooms_seen(uint64_t *out) {
    out[0] = atomic_load(&rooms_asked);
    out[1] = atomic_load(&rooms_given);
    out[2] = atomic_load(&rooms_last);
}

static void room(uint32_t *count, const void *array) {
    atomic_fetch_add(&rooms_asked, 1);
    if (!count) return;
    if (!array) {
        *count = atomic_load(&rooms_answer);
        return;
    }
    atomic_fetch_add(&rooms_given, 1);
    atomic_store(&rooms_last, *count);
    *count = 0;
}

/* ID3D11DeviceContext::GetData of the stand-in (slot 29): while the test has not set the data ready, S_FALSE (the
   page's "not yet available") and nothing written; once set, S_OK and DataSize bytes of DATA_BYTE at pData. */
#define DATA_BYTE 0x3c
static atomic_int data_ready;
void exact_system_data_ready(int ready) { atomic_store(&data_ready, ready); }
/* Whether the last GetData the stand-in saw was given a null pData. */
static atomic_int data_null;
int exact_system_data_null(void) { return atomic_load(&data_null); }
static HRESULT get_data(void *this, void *asynchronous, void *data, uint32_t size, uint32_t flags) {
    (void)this, (void)asynchronous, (void)flags;
    atomic_store(&data_null, data == NULL);
    if (!atomic_load(&data_ready)) return S_FALSE;
    if (data) memset(data, DATA_BYTE, size);
    return S_OK;
}

static void rs_get_viewports(void *this, uint32_t *count, void *viewports) { (void)this, room(count, viewports); }
static void rs_get_scissor_rects(void *this, uint32_t *count, void *rects) { (void)this, room(count, rects); }
static HRESULT get_display_mode_list(void *this, int32_t format, uint32_t flags, uint32_t *count, void *modes) {
    (void)this, (void)format, (void)flags;
    room(count, modes);
    return S_OK;
}

static HRESULT query_interface(void *this, const uint8_t *iid, void **out) {
    if (!out) return E_POINTER;
    Object *object = this;
    *out = NULL;
    if (object == &device && dxgi_device_answered && memcmp(iid, dxgi_device_iid, 16) == 0) {
        add_ref(&dxgi_device);
        *out = &dxgi_device;
        return S_OK;
    }
    if (object->kind == KIND_CONTEXT) {
        for (size_t at = 0; at < answered_count[KIND_MULTITHREAD]; at++)
            if (memcmp(iid, answered[KIND_MULTITHREAD][at], 16) == 0) {
                add_ref(&multithread);
                *out = &multithread;
                return S_OK;
            }
    }
    for (size_t at = 0; at < answered_count[object->kind]; at++)
        if (memcmp(iid, answered[object->kind][at], 16) == 0) {
            add_ref(object);
            *out = object;
            return S_OK;
        }
    return E_NOINTERFACE;
}

/* Reads exactly the expected length of each initial subresource the test named. */
static HRESULT create(int kind, const void *desc, const SUBRESOURCE_DATA *initial, void **out) {
    if (!desc || !out) return E_INVALIDARG;
    for (size_t at = 0; initial && at < expected_count; at++) read_exactly(initial[at].pSysMem, expected[at]);
    Object *object = calloc(1, sizeof *object);
    object->table = resource_table;
    object->references = 1;
    object->kind = kind;
    memcpy(object->desc, desc, DESC_SIZE[kind]);
    atomic_fetch_add(&seen[0], 1);
    *out = object;
    return S_OK;
}

/* CreateQuery: an object of the predicate kind for a predicate's description (D3D11_QUERY_OCCLUSION_PREDICATE,
   D3D11_QUERY_SO_OVERFLOW_PREDICATE and its four streams), of the query kind for any other; each answers the interface
   ids the test gave its kind. */
static HRESULT create_query(void *this, const int32_t *desc, void **out) {
    (void)this;
    if (!desc || !out) return E_INVALIDARG;
    int predicate = desc[0] == 5 || desc[0] == 7 || (desc[0] >= 12 && desc[0] <= 15);
    HRESULT status = create(predicate ? KIND_PREDICATE : KIND_QUERY, desc, NULL, out);
    if (status == S_OK) ((Object *)*out)->table = query_table;
    return status;
}

static uint32_t get_data_size(void *this) {
    (void)this;
    return 8;
}

static HRESULT create_buffer(void *this, const void *desc, const SUBRESOURCE_DATA *initial, void **out) {
    (void)this;
    return create(KIND_BUFFER, desc, initial, out);
}
static HRESULT create_texture_1d(void *this, const void *desc, const SUBRESOURCE_DATA *initial, void **out) {
    (void)this;
    return create(KIND_TEXTURE_1D, desc, initial, out);
}
static HRESULT create_texture_2d(void *this, const void *desc, const SUBRESOURCE_DATA *initial, void **out) {
    (void)this;
    return create(KIND_TEXTURE_2D, desc, initial, out);
}
static HRESULT create_texture_3d(void *this, const void *desc, const SUBRESOURCE_DATA *initial, void **out) {
    (void)this;
    return create(KIND_TEXTURE_3D, desc, initial, out);
}

static void get_immediate_context(void *this, void **out) {
    (void)this;
    add_ref(&context);
    *out = &context;
}

static void get_device(void *this, void **out) {
    (void)this;
    add_ref(&device);
    *out = &device;
}

static void get_type(void *this, int32_t *out) { *out = DIMENSION[((Object *)this)->kind]; }

static void get_desc(void *this, void *out) {
    Object *object = this;
    memcpy(out, object->desc, DESC_SIZE[object->kind]);
}

/* Lends a heap block of exactly the length the test named, at the pitches it named. Mapped again before its Unmap, it
   lends a new block and frees the first, as a system may: memory a view of the first still covers dies under it. */
static HRESULT map(void *this, void *resource, uint32_t subresource, int32_t type, uint32_t flags,
                   MAPPED_SUBRESOURCE *out) {
    (void)this, (void)type, (void)flags;
    if (!out) return E_INVALIDARG;
    free(mapped_block);
    mapped_block = map_null ? NULL : exact_block(map_length, 3);
    mapped_resource = resource;
    mapped_subresource = subresource;
    out->pData = mapped_block;
    out->RowPitch = map_row_pitch;
    out->DepthPitch = map_depth_pitch;
    atomic_fetch_add(&seen[2], 1);
    return S_OK;
}

static void unmap(void *this, void *resource, uint32_t subresource) {
    (void)this;
    if (resource != mapped_resource || subresource != mapped_subresource) atomic_fetch_add(&seen[5], 1);
    free(mapped_block);
    mapped_block = NULL;
    atomic_fetch_add(&seen[3], 1);
}

/* Reads exactly the expected length (the first the test named) of the upload. */
static void update_subresource(void *this, void *resource, uint32_t subresource, const uint32_t *region,
                               const void *bytes, uint32_t row_pitch, uint32_t depth_pitch) {
    (void)this, (void)resource, (void)subresource, (void)region, (void)row_pitch, (void)depth_pitch;
    read_exactly(bytes, expected_count ? expected[0] : 0);
    atomic_fetch_add(&seen[1], 1);
}

static void multithread_enter(void *this) { (void)this; }
static void multithread_leave(void *this) { (void)this; }
static int32_t multithread_set(void *this, int32_t on) {
    (void)this, (void)on;
    return 1;
}
static int32_t multithread_get(void *this) {
    (void)this;
    return 1;
}

static void fill(Entry *table, size_t count) {
    for (size_t at = 0; at < count; at++) table[at] = (Entry)not_served;
    table[0] = (Entry)query_interface;
    table[1] = (Entry)add_ref;
    table[2] = (Entry)release;
}

static void tables(void) {
    fill(device_table, sizeof device_table / sizeof *device_table);
    device_table[3] = (Entry)create_buffer;
    device_table[4] = (Entry)create_texture_1d;
    device_table[5] = (Entry)create_texture_2d;
    device_table[6] = (Entry)create_texture_3d;
    device_table[40] = (Entry)get_immediate_context;
    fill(context_table, sizeof context_table / sizeof *context_table);
    context_table[3] = (Entry)get_device;
    context_table[14] = (Entry)map;
    context_table[15] = (Entry)unmap;
    context_table[48] = (Entry)update_subresource;
    fill(multithread_table, 7);
    multithread_table[3] = (Entry)multithread_enter;
    multithread_table[4] = (Entry)multithread_leave;
    multithread_table[5] = (Entry)multithread_set;
    multithread_table[6] = (Entry)multithread_get;
    device_table[24] = (Entry)create_query;
    fill(query_table, sizeof query_table / sizeof *query_table);
    query_table[3] = (Entry)get_device;
    query_table[7] = (Entry)get_data_size;
    query_table[8] = (Entry)get_desc;
    query_table[9] = (Entry)get_desc;
    fill(resource_table, sizeof resource_table / sizeof *resource_table);
    resource_table[3] = (Entry)get_device;
    resource_table[7] = (Entry)get_type;
    resource_table[10] = (Entry)get_desc;
    fill(dxgi_device_table, sizeof dxgi_device_table / sizeof *dxgi_device_table);
    dxgi_device_table[8] = (Entry)create_surface;
    context_table[29] = (Entry)get_data;
    context_table[95] = (Entry)rs_get_viewports;
    context_table[96] = (Entry)rs_get_scissor_rects;
    fill(output_table, sizeof output_table / sizeof *output_table);
    output_table[8] = (Entry)get_display_mode_list;
    output_table[19] = (Entry)get_display_mode_list;
}

/* An output of the stand-in (IDXGIOutput6's table, its lists answered as above), one reference handed out. */
static Object output = {output_table, 1, KIND_DEVICE, {0}};
void *exact_system_output(void) {
    if (!device_table[0]) tables();
    add_ref(&output);
    return &output;
}

/* D3D11CreateDevice of the stand-in: the one device and its immediate context, at the first level asked for. */
HRESULT exact_system_create_device(void *adapter, int32_t driver_type, void *software, uint32_t flags,
                                   const int32_t *levels, uint32_t level_count, uint32_t sdk_version, void **out_device,
                                   int32_t *level, void **out_context) {
    (void)adapter, (void)driver_type, (void)software, (void)flags, (void)sdk_version;
    if (!device_table[0]) tables();
    atomic_fetch_add(&seen[6], 1);
    if (out_device) {
        add_ref(&device);
        *out_device = &device;
    }
    if (level) *level = level_count && levels ? levels[0] : 0xb000;
    if (out_context) {
        add_ref(&context);
        *out_context = &context;
    }
    return S_OK;
}

/* D3D11CreateDeviceAndSwapChain of the stand-in: counted with the devices asked (seen[6]), not served. */
HRESULT exact_system_create_device_and_swap_chain(void *adapter, int32_t driver_type, void *software, uint32_t flags,
                                                  const int32_t *levels, uint32_t level_count, uint32_t sdk_version,
                                                  const void *desc, void **swap_chain, void **out_device,
                                                  int32_t *level, void **out_context) {
    (void)adapter, (void)driver_type, (void)software, (void)flags, (void)levels, (void)level_count, (void)sdk_version,
        (void)desc, (void)level, (void)out_context;
    atomic_fetch_add(&seen[6], 1);
    if (swap_chain) *swap_chain = NULL;
    if (out_device) *out_device = NULL;
    return E_NOTIMPL;
}
