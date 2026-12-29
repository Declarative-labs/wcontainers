/* The descriptor and GPU address lines across both glues, for tests/descriptors (compiled with AddressSanitizer in its
   sanitizer run).

   Two parts, each a C program as Microsoft's d3d12.h lays it out (its tables, called through their slots):

   - A caller of the serving glue's exports: it makes devices, descriptor heaps, a command allocator and a list, asks each
     heap's start and each heap type's increment, and passes descriptors of its own choosing, valid and hostile.
   - A stand-in d3d12.dll for the calling glue: devices, descriptor heaps whose descriptors are a heap block of exactly the
     heap's count times its type's increment, command allocators and lists. Each descriptor it is passed it writes (a view
     made into it) or reads (a clear, a binding) for its type's increment, so that a descriptor past its heap is an
     AddressSanitizer report; and it keeps every descriptor it was passed, for the test to read.

   Slots (d3d12.h, after IUnknown's three): ID3D12Device CreateCommandAllocator 9, CreateCommandList 12, CreateDescriptorHeap
   14, GetDescriptorHandleIncrementSize 15, CreateShaderResourceView 18, CreateRenderTargetView 20; ID3D12DescriptorHeap
   GetCPUDescriptorHandleForHeapStart 9 and GetGPUDescriptorHandleForHeapStart 10 (each handle returned through the pointer
   passed after `this`, which it returns); ID3D12GraphicsCommandList SetGraphicsRootDescriptorTable 32 (a GPU handle by
   value), OMSetRenderTargets 46, ClearRenderTargetView 48. Interface ids come from the test.

   The GPU address line's slots (d3d12.h): ID3D12Device CreateCommittedResource 27; ID3D12Resource GetGPUVirtualAddress 11
   (after ID3D12Object's four, ID3D12DeviceChild's GetDevice, Map 8, Unmap 9 and GetDesc 10); ID3D12GraphicsCommandList
   SetComputeRootConstantBufferView 37, SetGraphicsRootConstantBufferView 38, SetComputeRootUnorderedAccessView 41,
   IASetIndexBuffer 43, IASetVertexBuffers 44, SOSetTargets 45. The stand-in's buffers are heap blocks of exactly their
   width, at the address the stand-in answers, and it reads every byte the system reads from each address it is passed: an
   address past its buffer is an AddressSanitizer report.

   The pipeline state descriptions (d3d12.h): ID3D12Device CreateGraphicsPipelineState 10, CreateComputePipelineState 11,
   CreateRootSignature 16; ID3D12GraphicsCommandList CopyTextureRegion 16. The caller lays each description out with this
   file's own declarations of d3d12.h's structures; the stand-in reads every byte each of their pointers names (exactly the
   count or length the description states: a byte past it is an AddressSanitizer report) and writes all it was passed as
   one text, for the test to compare: a list of more than `SHORT` elements as its count and the sum `list_sum` gives, and a
   null semantic name of a stream output entry (a gap, d3d12.h's D3D12_SO_DECLARATION_ENTRY) as `<gap>`.

   The device line's plain object arguments (d3d12.h): ID3D12Device CreateCommandQueue 8, CreateFence 36;
   CreateQueryHeap 39; ID3D12CommandQueue ExecuteCommandLists 10 and Signal 14 (after ID3D12Object's four, GetDevice 7,
   UpdateTileMappings 8 and CopyTileMappings 9); ID3D12GraphicsCommandList Reset 10, CopyBufferRegion 15, SetPipelineState
   25, SetDescriptorHeaps 28, SetComputeRootSignature 29, SetGraphicsRootSignature 30, BeginQuery 52, EndQuery 53 and
   ResolveQueryData 54. The stand-in keeps every object it is passed by these and by CreateCommandList, in order, with the
   descriptors (and the numbers beside them), and counts the calls, with the views' too. */

#include <stdarg.h>
#include <stdatomic.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

typedef int32_t HRESULT;
typedef void *Entry;

#define S_OK 0
#define E_INVALIDARG ((HRESULT)0x80070057u)

/* The serving glue's documented limits on a description's lists (as its tests state them, not taken from the glue): 1 << 16
   elements, and 1 << 24 bytes of a shader or a cached state. */
#define MOST_ELEMENTS (1u << 16)
#define MOST_BYTES (1u << 24)

/* The entry at `index` of an object's table. */
#define SLOT(object, index, type) ((type)((*(Entry **)(object))[index]))

/* D3D12_DESCRIPTOR_HEAP_DESC. */
typedef struct {
    int32_t type;
    uint32_t count;
    int32_t flags;
    uint32_t node_mask;
} HEAP_DESC;

/* D3D12_HEAP_PROPERTIES, D3D12_RESOURCE_DESC (DXGI_SAMPLE_DESC inside), and the three views of the GPU address line. */
typedef struct {
    int32_t type;
    int32_t cpu_page_property;
    int32_t memory_pool_preference;
    uint32_t creation_node_mask;
    uint32_t visible_node_mask;
} HEAP_PROPERTIES;
typedef struct {
    int32_t dimension;
    uint64_t alignment;
    uint64_t width;
    uint32_t height;
    uint16_t depth_or_array_size;
    uint16_t mip_levels;
    int32_t format;
    uint32_t sample_count;
    uint32_t sample_quality;
    int32_t layout;
    int32_t flags;
} RESOURCE_DESC;
typedef struct {
    uint64_t location;
    uint32_t size;
    uint32_t stride;
} VERTEX_BUFFER_VIEW;
typedef struct {
    uint64_t location;
    uint32_t size;
    int32_t format;
} INDEX_BUFFER_VIEW;
typedef struct {
    uint64_t location;
    uint64_t size;
    uint64_t filled;
} STREAM_OUTPUT_BUFFER_VIEW;

/* D3D12_SHADER_BYTECODE, D3D12_SO_DECLARATION_ENTRY, D3D12_STREAM_OUTPUT_DESC, D3D12_RENDER_TARGET_BLEND_DESC,
   D3D12_BLEND_DESC, D3D12_RASTERIZER_DESC, D3D12_DEPTH_STENCILOP_DESC, D3D12_DEPTH_STENCIL_DESC, D3D12_INPUT_ELEMENT_DESC,
   D3D12_INPUT_LAYOUT_DESC, D3D12_CACHED_PIPELINE_STATE, D3D12_GRAPHICS_PIPELINE_STATE_DESC and
   D3D12_COMPUTE_PIPELINE_STATE_DESC, field by field as d3d12.h declares them. */
typedef struct {
    const void *code;
    size_t length;
} SHADER_BYTECODE;
typedef struct {
    uint32_t stream;
    const char *name;
    uint32_t index;
    uint8_t start;
    uint8_t count;
    uint8_t slot;
} SO_ENTRY;
typedef struct {
    const SO_ENTRY *entries;
    uint32_t entry_count;
    const uint32_t *strides;
    uint32_t stride_count;
    uint32_t rasterized;
} STREAM_OUTPUT_DESC;
typedef struct {
    int32_t blend_enable, logic_op_enable, src, dest, op, src_alpha, dest_alpha, op_alpha, logic_op;
    uint8_t write_mask;
} RT_BLEND;
typedef struct {
    int32_t alpha_to_coverage, independent;
    RT_BLEND targets[8];
} BLEND_DESC;
typedef struct {
    int32_t fill, cull, front_ccw, depth_bias;
    float clamp, slope;
    int32_t clip, multisample, antialiased;
    uint32_t forced;
    int32_t conservative;
} RASTERIZER_DESC;
typedef struct {
    int32_t fail, depth_fail, pass, func;
} STENCIL_OP;
typedef struct {
    int32_t enable, write_mask, func, stencil_enable;
    uint8_t read_mask, stencil_write_mask;
    STENCIL_OP front, back;
} DEPTH_STENCIL_DESC;
typedef struct {
    const char *name;
    uint32_t index;
    int32_t format;
    uint32_t slot, offset;
    int32_t classification;
    uint32_t rate;
} INPUT_ELEMENT;
typedef struct {
    const INPUT_ELEMENT *elements;
    uint32_t count;
} INPUT_LAYOUT;
typedef struct {
    const void *blob;
    size_t length;
} CACHED_PSO;
typedef struct {
    void *root;
    SHADER_BYTECODE vs, ps, ds, hs, gs;
    STREAM_OUTPUT_DESC so;
    BLEND_DESC blend;
    uint32_t sample_mask;
    RASTERIZER_DESC raster;
    DEPTH_STENCIL_DESC depth;
    INPUT_LAYOUT layout;
    int32_t strip_cut, topology;
    uint32_t rt_count;
    int32_t rtv[8];
    int32_t dsv;
    uint32_t sample_count, sample_quality;
    uint32_t node_mask;
    CACHED_PSO cached;
    int32_t flags;
} GRAPHICS_PSO_DESC;
typedef struct {
    void *root;
    SHADER_BYTECODE cs;
    uint32_t node_mask;
    CACHED_PSO cached;
    int32_t flags;
} COMPUTE_PSO_DESC;
/* D3D12_TEXTURE_COPY_LOCATION: the resource, the type, and the union of a placed footprint (an offset and
   D3D12_SUBRESOURCE_FOOTPRINT) or a subresource index. */
typedef struct {
    void *resource;
    int32_t type;
    union {
        struct {
            uint64_t offset;
            int32_t format;
            uint32_t width, height, depth, row_pitch;
        } footprint;
        uint32_t subresource;
    } at;
} COPY_LOCATION;

/* ---- The caller of the serving glue. ---- */

HRESULT desc_create_device(uintptr_t create, const uint8_t *riid, void **out) {
    /* No adapter, D3D_FEATURE_LEVEL_11_0. */
    return ((HRESULT(*)(void *, int32_t, const uint8_t *, void **))create)(NULL, 0xb000, riid, out);
}

/* A heap of `count` descriptors of `type`, with `flags` (D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE 1), node mask 1. */
HRESULT desc_create_heap_flagged(void *device, int32_t type, uint32_t count, int32_t flags, const uint8_t *riid, void **out) {
    HEAP_DESC desc = {type, count, flags, 1};
    return SLOT(device, 14, HRESULT(*)(void *, const HEAP_DESC *, const uint8_t *, void **))(device, &desc, riid, out);
}

/* The same, not shader visible. */
HRESULT desc_create_heap(void *device, int32_t type, uint32_t count, const uint8_t *riid, void **out) {
    return desc_create_heap_flagged(device, type, count, 0, riid, out);
}

/* The heap's start as the serving glue answers it; 1 (no start: every start is a whole span past 2^44) when the entry
   answers another pointer than the one passed. */
uint64_t desc_start(void *heap) {
    uint64_t handle = 0x5a5a5a5a5a5a5a5aull;
    void *returned = SLOT(heap, 9, void *(*)(void *, uint64_t *))(heap, &handle);
    return returned == (void *)&handle ? handle : 1;
}

/* The heap's GPU start as the serving glue answers it; 1 when the entry answers another pointer than the one passed. */
uint64_t desc_gpu_start(void *heap) {
    uint64_t handle = 0x5a5a5a5a5a5a5a5aull;
    void *returned = SLOT(heap, 10, void *(*)(void *, uint64_t *))(heap, &handle);
    return returned == (void *)&handle ? handle : 1;
}

/* The GPU start entry of `heap`'s table, called with `this` another object. */
uint64_t desc_gpu_start_as(void *heap, void *this) {
    uint64_t handle = 0x5a5a5a5a5a5a5a5aull;
    (void)SLOT(heap, 10, void *(*)(void *, uint64_t *))(this, &handle);
    return handle;
}

/* SetGraphicsRootDescriptorTable: root parameter `index`, the GPU handle by value. */
void desc_set_table(void *list, uint32_t index, uint64_t handle) {
    SLOT(list, 32, void (*)(void *, uint32_t, uint64_t))(list, index, handle);
}

uint32_t desc_increment(void *device, int32_t type) {
    return SLOT(device, 15, uint32_t(*)(void *, int32_t))(device, type);
}

/* The start entry of `heap`'s table, called with `this` another object (a device, a released heap): what it answers. */
uint64_t desc_start_as(void *heap, void *this) {
    uint64_t handle = 0x5a5a5a5a5a5a5a5aull;
    (void)SLOT(heap, 9, void *(*)(void *, uint64_t *))(this, &handle);
    return handle;
}

/* The increment entry of `device`'s table, called with `this` another object (a heap, a released device). */
uint32_t desc_increment_as(void *device, void *this, int32_t type) {
    return SLOT(device, 15, uint32_t(*)(void *, int32_t))(this, type);
}

void desc_create_rtv(void *device, uint64_t handle) {
    SLOT(device, 20, void (*)(void *, void *, const void *, uint64_t))(device, NULL, NULL, handle);
}

/* A view described as d3d12.h lays a D3D12_SHADER_RESOURCE_VIEW_DESC out: its format, dimension and mapping, then 24 bytes of the member the dimension
 * picks, the first eight an acceleration structure's address. */
void desc_create_srv_described(void *device, int32_t dimension, uint64_t location, uint64_t handle) {
    struct { int32_t format, dimension; uint32_t mapping; uint64_t member[3]; } desc = {0, dimension, 5768, {location}};
    SLOT(device, 18, void (*)(void *, void *, const void *, uint64_t))(device, NULL, &desc, handle);
}

void desc_create_srv(void *device, uint64_t handle) {
    SLOT(device, 18, void (*)(void *, void *, const void *, uint64_t))(device, NULL, NULL, handle);
}

/* A direct command allocator, by `allocator_riid`, and a direct list with it, by `list_riid`. */
HRESULT desc_create_list(void *device, const uint8_t *allocator_riid, const uint8_t *list_riid, void **allocator, void **list) {
    HRESULT status = SLOT(device, 9, HRESULT(*)(void *, int32_t, const uint8_t *, void **))(device, 0, allocator_riid, allocator);
    if (status < 0) return status;
    return SLOT(device, 12, HRESULT(*)(void *, uint32_t, int32_t, void *, void *, const uint8_t *, void **))(device, 0, 0, *allocator, NULL,
                                                                                                         list_riid, list);
}

/* A direct list with `allocator`, by `list_riid`. */
HRESULT desc_create_list_with(void *device, void *allocator, const uint8_t *list_riid, void **list) {
    return SLOT(device, 12, HRESULT(*)(void *, uint32_t, int32_t, void *, void *, const uint8_t *, void **))(device, 0, 0, allocator, NULL, list_riid,
                                                                                                         list);
}

/* An object asked for by CreateCommandAllocator with `riid` (the recorder answers the kind the id names). */
HRESULT desc_create_by_allocator(void *device, const uint8_t *riid, void **out) {
    return SLOT(device, 9, HRESULT(*)(void *, int32_t, const uint8_t *, void **))(device, 0, riid, out);
}

void desc_clear(void *list, uint64_t handle) {
    float color[4] = {0.25f, 0.5f, 0.75f, 1.0f};
    SLOT(list, 48, void (*)(void *, uint64_t, const float *, uint32_t, const void *))(list, handle, color, 0, NULL);
}

/* OMSetRenderTargets with `count`, the `given` handles in a heap block of exactly that many (null for none), the range
   flag, and the depth stencil view's handle in a block of its own (none when `has_depth` is 0). */
void desc_om_set(void *list, uint32_t count, const uint64_t *handles, uint32_t given, int32_t range, int has_depth, uint64_t depth) {
    uint64_t *block = given ? malloc((size_t)given * sizeof(uint64_t)) : NULL;
    if (block) memcpy(block, handles, (size_t)given * sizeof(uint64_t));
    uint64_t *depth_block = has_depth ? malloc(sizeof(uint64_t)) : NULL;
    if (depth_block) *depth_block = depth;
    SLOT(list, 46, void (*)(void *, uint32_t, const uint64_t *, int32_t, const uint64_t *))(list, count, block, range, depth_block);
    free(block);
    free(depth_block);
}

uint32_t desc_release(void *object) {
    return SLOT(object, 2, uint32_t(*)(void *))(object);
}

/* A committed resource of `dimension` (D3D12_RESOURCE_DIMENSION: 1 a buffer, 3 a 2D texture) `width` bytes wide, in an
   upload heap (D3D12_HEAP_TYPE_UPLOAD 2), readable (D3D12_RESOURCE_STATE_GENERIC_READ 0xac3), no clear value. */
HRESULT addr_create_resource(void *device, int32_t dimension, uint64_t width, const uint8_t *riid, void **out) {
    HEAP_PROPERTIES properties = {2, 0, 0, 1, 1};
    RESOURCE_DESC desc = {dimension, 0, width, 1, 1, 1, 0, 1, 0, dimension == 1 ? 1 : 0, 0};
    return SLOT(device, 27, HRESULT(*)(void *, const HEAP_PROPERTIES *, int32_t, const RESOURCE_DESC *, int32_t, const void *, const uint8_t *,
                                       void **))(device, &properties, 0, &desc, 0xac3, NULL, riid, out);
}

/* GetGPUVirtualAddress of `resource`, called with `this` (the resource itself, or another object). */
uint64_t addr_address_as(void *resource, void *this) {
    return SLOT(resource, 11, uint64_t(*)(void *))(this);
}

/* A root view (`slot`: 37 SetComputeRootConstantBufferView, 38 SetGraphicsRootConstantBufferView, 41
   SetComputeRootUnorderedAccessView) at root parameter `index`. */
void addr_root_view(void *list, uint32_t slot, uint32_t index, uint64_t address) {
    SLOT(list, slot, void (*)(void *, uint32_t, uint64_t))(list, index, address);
}

/* IASetVertexBuffers from `start` with `count` views, each `size` bytes from its address, 8 apart, in a heap block of
   exactly that many (null for none). */
void addr_vertex_buffers(void *list, uint32_t start, uint32_t count, const uint64_t *addresses, const uint32_t *sizes) {
    VERTEX_BUFFER_VIEW *views = count ? malloc((size_t)count * sizeof *views) : NULL;
    for (uint32_t at = 0; at < count; at++) views[at] = (VERTEX_BUFFER_VIEW){addresses[at], sizes[at], 8};
    SLOT(list, 44, void (*)(void *, uint32_t, uint32_t, const VERTEX_BUFFER_VIEW *))(list, start, count, views);
    free(views);
}

/* IASetIndexBuffer of one view (DXGI_FORMAT_R16_UINT, 57) in a block of its own, or none when `given` is 0. */
void addr_index_buffer(void *list, int given, uint64_t address, uint32_t size) {
    INDEX_BUFFER_VIEW *view = given ? malloc(sizeof *view) : NULL;
    if (view) *view = (INDEX_BUFFER_VIEW){address, size, 57};
    SLOT(list, 43, void (*)(void *, const INDEX_BUFFER_VIEW *))(list, view);
    free(view);
}

/* SOSetTargets from `start` with one view: its buffer, its size and its filled size's address. */
void addr_stream_output(void *list, uint32_t start, uint64_t address, uint64_t size, uint64_t filled) {
    STREAM_OUTPUT_BUFFER_VIEW *view = malloc(sizeof *view);
    *view = (STREAM_OUTPUT_BUFFER_VIEW){address, size, filled};
    SLOT(list, 45, void (*)(void *, uint32_t, uint32_t, const STREAM_OUTPUT_BUFFER_VIEW *))(list, start, 1, view);
    free(view);
}

/* CreateRootSignature (node 1) of four bytes. */
HRESULT pso_create_root_signature(void *device, const uint8_t *riid, void **out) {
    static const uint8_t BLOB[4] = {1, 2, 3, 4};
    return SLOT(device, 16, HRESULT(*)(void *, uint32_t, const void *, size_t, const uint8_t *, void **))(device, 1, BLOB, sizeof BLOB, riid, out);
}

/* The limit of graphics list k (in the order VS, PS, DS, HS, GS, stream output entries, strides, input elements, cached
   state): bytes for a shader and the cached state, elements for the rest. */
static uint64_t graphics_limit(int list) { return list < 5 || list == 8 ? MOST_BYTES : MOST_ELEMENTS; }

/* A block of exactly `count` elements of graphics list k, each element of its own (descriptors.rs `graphics_at_limit`
   states the same): byte `at` of a shader or the cached state (at * 7 + k) mod 256; entry `at` (at mod 4, "A", at, at mod
   3, 1, at mod 4); stride `at` at; element `at` ("A", at, 6, 0, 4 * at, 0, 0). */
static void *list_block(int list, uint64_t count) {
    if (list == 5) {
        SO_ENTRY *entries = malloc(count * sizeof *entries);
        for (uint64_t at = 0; at < count; at++) entries[at] = (SO_ENTRY){(uint32_t)(at % 4), "A", (uint32_t)at, (uint8_t)(at % 3), 1, (uint8_t)(at % 4)};
        return entries;
    }
    if (list == 6) {
        uint32_t *strides = malloc(count * sizeof *strides);
        for (uint64_t at = 0; at < count; at++) strides[at] = (uint32_t)at;
        return strides;
    }
    if (list == 7) {
        INPUT_ELEMENT *elements = malloc(count * sizeof *elements);
        for (uint64_t at = 0; at < count; at++) elements[at] = (INPUT_ELEMENT){"A", (uint32_t)at, 6, 0, (uint32_t)(4 * at), 0, 0};
        return elements;
    }
    uint8_t *bytes = malloc(count);
    for (uint64_t at = 0; at < count; at++) bytes[at] = (uint8_t)(at * 7 + (uint64_t)list);
    return bytes;
}

/* The semantic name `pso_create_graphics`'s variant 8 gives stream output entry 1 (`NAMED_WHICH` 0) or input element 1
   (1); `pso_name_next` sets both. */
static int NAMED_WHICH;
static const char *NAMED_NAME;
void pso_name_next(int which, const char *name) {
    NAMED_WHICH = which;
    NAMED_NAME = name;
}

/* The test's graphics pipeline state description (descriptors.rs `graphics_desc` states the same values), its root
   signature `root`; `variant` breaks one part: 1 the strides' count past the glue's limit, 2 two input elements at null, 3
   no strides at an address nothing may read, 4 an element's semantic name null, 5 three bytes of vertex shader at null; 6
   every list empty at null, 7 every list empty at an address nothing may read; 8 the semantic name `pso_name_next` named;
   100 + k list k one past its limit (`graphics_limit`), in a block of exactly that size (`list_block`), which a glue that
   took it would pass on whole; 200 + k list k one long, at null; 300 + k list k exactly at its limit, in a block of exactly
   that size; 400 + k list k one past its limit at an address nothing may read, which a glue that read it would crash on. */
static void pso_list(GRAPHICS_PSO_DESC *desc, int list, const void *at, uint64_t count) {
    switch (list) {
    case 0: desc->vs = (SHADER_BYTECODE){at, (size_t)count}; break;
    case 1: desc->ps = (SHADER_BYTECODE){at, (size_t)count}; break;
    case 2: desc->ds = (SHADER_BYTECODE){at, (size_t)count}; break;
    case 3: desc->hs = (SHADER_BYTECODE){at, (size_t)count}; break;
    case 4: desc->gs = (SHADER_BYTECODE){at, (size_t)count}; break;
    case 5: desc->so.entries = at; desc->so.entry_count = (uint32_t)count; break;
    case 6: desc->so.strides = at; desc->so.stride_count = (uint32_t)count; break;
    case 7: desc->layout.elements = at; desc->layout.count = (uint32_t)count; break;
    default: desc->cached = (CACHED_PSO){at, (size_t)count}; break;
    }
}

HRESULT pso_create_graphics(void *device, void *root, int variant, const uint8_t *riid, void **out) {
    static const uint8_t VS[3] = {0x11, 0x12, 0x13}, PS[2] = {0x21, 0x22}, HS[1] = {0x41}, CACHED[4] = {0x77, 0x88, 0x99, 0xaa};
    SO_ENTRY entries[2] = {{1, "SV_Position", 2, 0, 4, 0}, {0, "TEXCOORD", 1, 1, 2, 1}};
    uint32_t strides[2] = {16, 20};
    INPUT_ELEMENT elements[2] = {{"POSITION", 0, 6, 0, 0, 0, 0}, {"COLOR", 1, 28, 1, 12, 1, 2}};
    GRAPHICS_PSO_DESC desc;
    memset(&desc, 0, sizeof desc);
    desc.root = root;
    desc.vs = (SHADER_BYTECODE){VS, sizeof VS};
    desc.ps = (SHADER_BYTECODE){PS, sizeof PS};
    desc.hs = (SHADER_BYTECODE){HS, sizeof HS};
    desc.so = (STREAM_OUTPUT_DESC){entries, 2, strides, 2, 3};
    desc.blend.alpha_to_coverage = 1;
    desc.blend.independent = 1;
    for (int32_t at = 0; at < 8; at++)
        desc.blend.targets[at] = (RT_BLEND){at % 2, 0, 1 + at, 2 + at, 1 + at % 5, 3 + at, 4 + at, 1 + (at + 1) % 5, at, (uint8_t)(1u << at)};
    desc.sample_mask = 0xfffffff0u;
    desc.raster = (RASTERIZER_DESC){3, 2, 1, -5, 0.5f, 1.25f, 1, 0, 1, 4, 1};
    desc.depth = (DEPTH_STENCIL_DESC){1, 1, 4, 1, 0xf0, 0x0f, {2, 3, 4, 5}, {6, 7, 8, 1}};
    desc.layout = (INPUT_LAYOUT){elements, 2};
    desc.strip_cut = 1;
    desc.topology = 3;
    desc.rt_count = 2;
    desc.rtv[0] = 28;
    desc.rtv[1] = 87;
    desc.dsv = 40;
    desc.sample_count = 1;
    desc.node_mask = 1;
    desc.cached = (CACHED_PSO){CACHED, sizeof CACHED};
    if (variant == 1) desc.so.stride_count = (1u << 16) + 1;
    if (variant == 2) desc.layout.elements = NULL;
    if (variant == 3) desc.so = (STREAM_OUTPUT_DESC){entries, 2, (const uint32_t *)(uintptr_t)16, 0, 3};
    if (variant == 4) elements[1].name = NULL;
    if (variant == 5) desc.vs.code = NULL;
    const void *unreadable = (const void *)(uintptr_t)16;
    if (variant == 6 || variant == 7)
        for (int list = 0; list < 9; list++) pso_list(&desc, list, variant == 6 ? NULL : unreadable, 0);
    if (variant == 8) {
        if (NAMED_WHICH == 0) entries[1].name = NAMED_NAME;
        else elements[1].name = NAMED_NAME;
    }
    if (variant >= 400 && variant < 409) pso_list(&desc, variant - 400, unreadable, graphics_limit(variant - 400) + 1);
    if (variant >= 200 && variant < 209) pso_list(&desc, variant - 200, NULL, 1);
    int list = variant % 100;
    uint64_t count = variant >= 100 && variant < 109 ? graphics_limit(list) + 1 : variant >= 300 && variant < 309 ? graphics_limit(list) : 0;
    void *block = count ? list_block(list, count) : NULL;
    if (block) pso_list(&desc, list, block, count);
    HRESULT status = SLOT(device, 10, HRESULT(*)(void *, const GRAPHICS_PSO_DESC *, const uint8_t *, void **))(device, &desc, riid, out);
    free(block);
    return status;
}

/* The test's compute pipeline state description (descriptors.rs `compute_desc`), its root signature `root`; `variant`
   breaks one part: 1 both lists empty at null, 100 + k list k (the shader, the cached state) one past the glue's limit
   (MOST_BYTES) in a block of exactly that size, 200 + k list k one long at null, 300 + k list k exactly at the limit, in a
   block of exactly that size, byte `at` (at * 7 + k) mod 256; 400 + k list k one past the limit at an address nothing may
   read. */
HRESULT pso_create_compute(void *device, void *root, int variant, const uint8_t *riid, void **out) {
    static const uint8_t CS[2] = {0x51, 0x52}, CACHED[1] = {0x66};
    COMPUTE_PSO_DESC desc = {root, {CS, sizeof CS}, 1, {CACHED, sizeof CACHED}, 0};
    const void *unreadable = (const void *)(uintptr_t)16;
    if (variant == 1) {
        desc.cs = (SHADER_BYTECODE){NULL, 0};
        desc.cached = (CACHED_PSO){NULL, 0};
    }
    if (variant == 400) desc.cs = (SHADER_BYTECODE){unreadable, (size_t)MOST_BYTES + 1};
    if (variant == 401) desc.cached = (CACHED_PSO){unreadable, (size_t)MOST_BYTES + 1};
    if (variant == 200) desc.cs = (SHADER_BYTECODE){NULL, 1};
    if (variant == 201) desc.cached = (CACHED_PSO){NULL, 1};
    uint8_t *block = NULL;
    if (variant == 100 || variant == 101 || variant == 300 || variant == 301) {
        size_t length = variant < 300 ? (size_t)MOST_BYTES + 1 : MOST_BYTES;
        block = malloc(length);
        for (size_t at = 0; at < length; at++) block[at] = (uint8_t)(at * 7 + (uint64_t)(variant % 100));
        if (variant % 100 == 0) desc.cs = (SHADER_BYTECODE){block, length};
        else desc.cached = (CACHED_PSO){block, length};
    }
    HRESULT status = SLOT(device, 11, HRESULT(*)(void *, const COMPUTE_PSO_DESC *, const uint8_t *, void **))(device, &desc, riid, out);
    free(block);
    return status;
}

/* CopyTextureRegion from subresource 2 of `source` to the placed footprint of `destination` (offset 256, R8G8B8A8_UNORM
   28, 4 x 2 x 1, rows 256 apart), at (1, 2, 0), the whole subresource. */
void pso_copy_texture_region(void *list, void *destination, void *source) {
    COPY_LOCATION dst, src;
    memset(&dst, 0, sizeof dst);
    memset(&src, 0, sizeof src);
    dst.resource = destination;
    dst.type = 1;
    dst.at.footprint.offset = 256;
    dst.at.footprint.format = 28;
    dst.at.footprint.width = 4;
    dst.at.footprint.height = 2;
    dst.at.footprint.depth = 1;
    dst.at.footprint.row_pitch = 256;
    src.resource = source;
    src.type = 0;
    src.at.subresource = 2;
    SLOT(list, 16, void (*)(void *, const COPY_LOCATION *, uint32_t, uint32_t, uint32_t, const COPY_LOCATION *, const void *))(list, &dst, 1, 2, 0, &src, NULL);
}

/* D3D12_RESOURCE_BARRIER: the type, the flags, and the union of a transition (a resource, a subresource, the states before
   and after), an aliasing (the resources before and after) or a UAV barrier (a resource). 32 bytes, as d3d12.h lays it out. */
typedef struct {
    int32_t type;
    int32_t flags;
    union {
        struct {
            void *resource;
            uint32_t subresource;
            int32_t before, after;
        } transition;
        struct {
            void *before, *after;
        } aliasing;
        struct {
            void *resource;
        } uav;
    } at;
} BARRIER;

/* ResourceBarrier with `count` barriers, each the type, flags and the three resource slots given (a transition's resource
   and an aliasing's before are the first, an aliasing's after the second; a transition's subresource 5, states 4 to 64;
   flags `flags[i]`): the caller lays each out as d3d12.h does. */
void bar_resource_barrier(void *list, uint32_t count, const int32_t *types, const int32_t *flags, void *const *first, void *const *second) {
    BARRIER *barriers = count ? calloc(count, sizeof(BARRIER)) : NULL;
    for (uint32_t at = 0; at < count; at++) {
        barriers[at].type = types[at];
        barriers[at].flags = flags[at];
        if (types[at] == 0) {
            barriers[at].at.transition.resource = first[at];
            barriers[at].at.transition.subresource = 5;
            barriers[at].at.transition.before = 4;
            barriers[at].at.transition.after = 64;
        } else if (types[at] == 1) {
            barriers[at].at.aliasing.before = first[at];
            barriers[at].at.aliasing.after = second[at];
        } else {
            barriers[at].at.uav.resource = first[at];
        }
    }
    SLOT(list, 26, void (*)(void *, uint32_t, const BARRIER *))(list, count, barriers);
    free(barriers);
}

/* ---- The caller of the serving glue: the device line's plain object arguments. ---- */

/* D3D12_COMMAND_QUEUE_DESC. */
typedef struct {
    int32_t type;
    int32_t priority;
    int32_t flags;
    uint32_t node_mask;
} QUEUE_DESC;

/* A direct queue (CreateCommandQueue, node mask 1). */
HRESULT obj_create_queue(void *device, const uint8_t *riid, void **out) {
    QUEUE_DESC desc = {0, 0, 0, 1};
    return SLOT(device, 8, HRESULT (*)(void *, const QUEUE_DESC *, const uint8_t *, void **))(device, &desc, riid, out);
}

/* A fence of initial value 0 and no flags (CreateFence). */
HRESULT obj_create_fence(void *device, const uint8_t *riid, void **out) {
    return SLOT(device, 36, HRESULT (*)(void *, uint64_t, int32_t, const uint8_t *, void **))(device, 0, 0, riid, out);
}

/* ExecuteCommandLists of `count` lists, passed in a heap block of exactly that many (null for none). */
void obj_execute(void *queue, uint32_t count, void *const *lists) {
    void **block = count ? malloc(count * sizeof(void *)) : NULL;
    if (block) memcpy(block, lists, count * sizeof(void *));
    SLOT(queue, 10, void (*)(void *, uint32_t, void *const *))(queue, count, block);
    free(block);
}

HRESULT obj_signal(void *queue, void *fence, uint64_t value) {
    return SLOT(queue, 14, HRESULT (*)(void *, void *, uint64_t))(queue, fence, value);
}

void obj_set_pipeline_state(void *list, void *state) { SLOT(list, 25, void (*)(void *, void *))(list, state); }

/* A query heap of two occlusion queries (CreateQueryHeap: D3D12_QUERY_HEAP_DESC type 0, count 2, node mask 1). */
HRESULT obj_create_query_heap(void *device, const uint8_t *riid, void **out) {
    struct { int32_t type; uint32_t count; uint32_t node_mask; } desc = {0, 2, 1};
    return SLOT(device, 39, HRESULT (*)(void *, const void *, const uint8_t *, void **))(device, &desc, riid, out);
}

/* One call of `this`'s slot `slot` passing the objects `a` and `b` as its form (`shape`) takes them, with the numbers
   d3d12.h's documentation allows: 0 f(a); 1 SetDescriptorHeaps(1, {a}); 2 BeginQuery or EndQuery(a, OCCLUSION 0, index 1);
   3 ResolveQueryData(a, OCCLUSION, start 0, count 1, b, offset 8); 4 Reset(a, b); 5 a view of resource `a` at `handle`
   (no description); 6 CreateCommandList(node 0, DIRECT 0, a, b, `riid`), the list made released. Its status (0 for a
   call of no result). */
HRESULT obj_call(void *this, int slot, int shape, void *a, void *b, uint64_t handle, const uint8_t *riid) {
    switch (shape) {
    case 0: SLOT(this, slot, void (*)(void *, void *))(this, a); return S_OK;
    case 1: {
        void **heaps = malloc(sizeof(void *));
        heaps[0] = a;
        SLOT(this, slot, void (*)(void *, uint32_t, void *const *))(this, 1, heaps);
        free(heaps);
        return S_OK;
    }
    case 2: SLOT(this, slot, void (*)(void *, void *, int32_t, uint32_t))(this, a, 0, 1); return S_OK;
    case 3: SLOT(this, slot, void (*)(void *, void *, int32_t, uint32_t, uint32_t, void *, uint64_t))(this, a, 0, 0, 1, b, 8); return S_OK;
    case 4: return SLOT(this, slot, HRESULT (*)(void *, void *, void *))(this, a, b);
    case 5: SLOT(this, slot, void (*)(void *, void *, const void *, uint64_t))(this, a, NULL, handle); return S_OK;
    default: {
        void *made = NULL;
        HRESULT status = SLOT(this, slot, HRESULT (*)(void *, uint32_t, int32_t, void *, void *, const uint8_t *, void **))(this, 0, 0, a, b, riid, &made);
        if (made) SLOT(made, 2, uint32_t (*)(void *))(made);
        return status;
    }
    }
}

/* CopyBufferRegion of 16 bytes from offset 8 of `source` to offset 4 of `destination`. */
void obj_copy_buffer_region(void *list, void *destination, void *source) {
    SLOT(list, 15, void (*)(void *, void *, uint64_t, void *, uint64_t, uint64_t))(list, destination, 4, source, 8, 16);
}

/* ---- The stand-in d3d12.dll. ---- */

/* The kinds of the stand-in's objects. */
enum { DEVICE, HEAP, LIST, ALLOCATOR, RESOURCE, ROOT, PIPELINE, QUEUE, FENCE, QUERY_HEAP };

/* Each heap type's increment (D3D12_DESCRIPTOR_HEAP_TYPE: CBV_SRV_UAV, SAMPLER, RTV, DSV): none the serving glue's 32, and
   each its own, so that a glue using another type's increment or its own is seen. */
static const uint32_t INCREMENTS[4] = {64, 24, 48, 40};

static uint32_t increment_of(int32_t type) {
    return type >= 0 && type < 4 ? INCREMENTS[type] : 0;
}

typedef struct StandIn {
    Entry *table;
    atomic_long references;
    int kind;
    /* A heap's type, count, flags and memory (`count` times its type's increment), and the start it answers. */
    int32_t type;
    uint32_t count;
    int32_t flags;
    uint8_t *memory;
    uint64_t start;
    /* A resource's width (its memory's bytes); its GPU address is `start`, its memory's address. */
    uint64_t width;
    /* A resource's Maps that no Unmap has ended (d3d12.h: nested Maps are counted). */
    long maps;
} StandIn;

/* Where a shader-visible heap's GPU descriptors are: its memory's address plus this (never an address of the process's),
   which the stand-in takes off again to read a descriptor it is passed. */
#define GPU_BIAS 0x1000000000000000ull

/* What the stand-in was passed: each descriptor, in order, and OMSetRenderTargets' count, range flag and depth stencil
   view's handle (zero for none). */
static uint64_t RECEIVED[64];
static uint32_t RECEIVED_COUNT;
static uint32_t TABLE_INDEX;
static uint32_t OM_COUNT;
static int32_t OM_RANGE;
static uint64_t OM_DEPTH;
static int OM_HANDLES_NULL;
/* What the last pipeline state creation or texture copy was passed, as one text, and how many such calls came. */
static char PIPELINE_TEXT[4096];
static uint32_t PIPELINE_CALLS;
/* The kind the next object a creation makes is (negative: the creation's own), and whether the next heap answers a start
   of zero. */
static int NEXT_KIND = -1;
static int ZERO_START;
static atomic_long LIVE;
/* How many calls passing plain objects (the device line's) came. */
static uint32_t OBJECT_CALLS;

static void received(uint64_t handle) {
    if (RECEIVED_COUNT < 64) RECEIVED[RECEIVED_COUNT++] = handle;
}

/* A descriptor of `type` written as the system writes a view into it: each of its increment's bytes. */
static void write_descriptor(uint64_t handle, int32_t type) {
    volatile uint8_t *bytes = (volatile uint8_t *)(uintptr_t)handle;
    for (uint32_t at = 0; at < increment_of(type); at++) bytes[at] = (uint8_t)(at + 1);
}

/* A descriptor of `type` read as the system reads one it binds or clears: each of its increment's bytes. */
static uint32_t read_descriptor(uint64_t handle, int32_t type) {
    volatile const uint8_t *bytes = (volatile const uint8_t *)(uintptr_t)handle;
    uint32_t sum = 0;
    for (uint32_t at = 0; at < increment_of(type); at++) sum += bytes[at];
    return sum;
}

static void trap(void) { abort(); }

static HRESULT query(void *self, const uint8_t *riid, void **out) {
    (void)riid;
    atomic_fetch_add(&((StandIn *)self)->references, 1);
    *out = self;
    return S_OK;
}

static uint32_t add_ref(void *self) { return (uint32_t)atomic_fetch_add(&((StandIn *)self)->references, 1) + 1; }

static uint32_t release(void *self) {
    StandIn *object = self;
    long left = atomic_fetch_sub(&object->references, 1) - 1;
    if (left == 0) {
        free(object->memory);
        free(object);
        atomic_fetch_sub(&LIVE, 1);
    }
    return (uint32_t)left;
}

static Entry DEVICE_TABLE[44];
static Entry HEAP_TABLE[11];
static Entry LIST_TABLE[60];
static Entry ALLOCATOR_TABLE[9];
static Entry RESOURCE_TABLE[12];
static Entry QUEUE_TABLE[19];

static StandIn *made(int kind) {
    if (NEXT_KIND >= 0) {
        kind = NEXT_KIND;
        NEXT_KIND = -1;
    }
    StandIn *object = calloc(1, sizeof *object);
    object->table = kind == DEVICE      ? DEVICE_TABLE
                    : kind == HEAP      ? HEAP_TABLE
                    : kind == LIST      ? LIST_TABLE
                    : kind == RESOURCE  ? RESOURCE_TABLE
                    : kind == QUEUE     ? QUEUE_TABLE
                                        : ALLOCATOR_TABLE;
    object->references = 1;
    object->kind = kind;
    atomic_fetch_add(&LIVE, 1);
    return object;
}

static HRESULT create_heap(void *self, const HEAP_DESC *desc, const uint8_t *riid, void **out) {
    (void)self;
    (void)riid;
    StandIn *heap = made(HEAP);
    heap->type = desc->type;
    heap->count = desc->count;
    heap->flags = desc->flags;
    size_t length = (size_t)desc->count * increment_of(desc->type);
    heap->memory = malloc(length ? length : 1);
    heap->start = ZERO_START ? 0 : (uint64_t)(uintptr_t)heap->memory;
    ZERO_START = 0;
    *out = heap;
    return S_OK;
}

static uint32_t increment(void *self, int32_t type) {
    (void)self;
    return increment_of(type);
}

static void create_srv(void *self, void *resource, const void *desc, uint64_t handle) {
    (void)self, (void)resource, (void)desc;
    OBJECT_CALLS++;
    received(handle);
    write_descriptor(handle, 0);
}

static void create_rtv(void *self, void *resource, const void *desc, uint64_t handle) {
    (void)self, (void)resource, (void)desc;
    OBJECT_CALLS++;
    received(handle);
    write_descriptor(handle, 2);
}

static HRESULT create_allocator(void *self, int32_t type, const uint8_t *riid, void **out) {
    (void)self, (void)type, (void)riid;
    StandIn *object = made(ALLOCATOR);
    if (object->kind == HEAP) {
        /* A heap made by another method than CreateDescriptorHeap: four RTV descriptors. */
        object->type = 2;
        object->count = 4;
        object->memory = malloc(4 * INCREMENTS[2]);
        object->start = (uint64_t)(uintptr_t)object->memory;
    }
    *out = object;
    return S_OK;
}

static HRESULT create_list(void *self, uint32_t node, int32_t type, void *allocator, void *initial, const uint8_t *riid, void **out) {
    (void)self, (void)node, (void)type, (void)riid;
    OBJECT_CALLS++;
    received((uint64_t)(uintptr_t)allocator);
    received((uint64_t)(uintptr_t)initial);
    *out = made(LIST);
    return S_OK;
}

static HRESULT create_queue(void *self, const QUEUE_DESC *desc, const uint8_t *riid, void **out) {
    (void)self, (void)desc, (void)riid;
    *out = made(QUEUE);
    return S_OK;
}

static HRESULT create_fence(void *self, uint64_t value, int32_t flags, const uint8_t *riid, void **out) {
    (void)self, (void)value, (void)flags, (void)riid;
    *out = made(FENCE);
    return S_OK;
}

/* Each list it is passed, read as the system reads the array: exactly `count` pointers. */
static void execute(void *self, uint32_t count, void *const *lists) {
    (void)self;
    OBJECT_CALLS++;
    for (uint32_t at = 0; at < count; at++) received((uint64_t)(uintptr_t)lists[at]);
}

static HRESULT signal_fence(void *self, void *fence, uint64_t value) {
    (void)self;
    OBJECT_CALLS++;
    received((uint64_t)(uintptr_t)fence);
    received(value);
    return S_OK;
}

static void set_pipeline_state(void *self, void *state) {
    (void)self;
    OBJECT_CALLS++;
    received((uint64_t)(uintptr_t)state);
}

static HRESULT create_query_heap(void *self, const void *desc, const uint8_t *riid, void **out) {
    (void)self, (void)desc, (void)riid;
    *out = made(QUERY_HEAP);
    return S_OK;
}

/* The list's methods passing plain objects: each object, then each number beside it. */
static HRESULT reset(void *self, void *allocator, void *initial) {
    (void)self;
    OBJECT_CALLS++;
    received((uint64_t)(uintptr_t)allocator);
    received((uint64_t)(uintptr_t)initial);
    return S_OK;
}

static void one_object(void *self, void *object) {
    (void)self;
    OBJECT_CALLS++;
    received((uint64_t)(uintptr_t)object);
}

static void set_heaps(void *self, uint32_t count, void *const *heaps) {
    (void)self;
    OBJECT_CALLS++;
    for (uint32_t at = 0; at < count; at++) received((uint64_t)(uintptr_t)heaps[at]);
}

static void query_at(void *self, void *heap, int32_t type, uint32_t index) {
    (void)self;
    OBJECT_CALLS++;
    received((uint64_t)(uintptr_t)heap);
    received((uint64_t)type);
    received(index);
}

static void resolve(void *self, void *heap, int32_t type, uint32_t start, uint32_t count, void *destination, uint64_t offset) {
    (void)self;
    OBJECT_CALLS++;
    received((uint64_t)(uintptr_t)heap);
    received((uint64_t)type);
    received(start);
    received(count);
    received((uint64_t)(uintptr_t)destination);
    received(offset);
}

static void copy_buffer_region(void *self, void *destination, uint64_t to, void *source, uint64_t from, uint64_t bytes) {
    (void)self;
    OBJECT_CALLS++;
    received((uint64_t)(uintptr_t)destination);
    received(to);
    received((uint64_t)(uintptr_t)source);
    received(from);
    received(bytes);
}

static uint64_t *heap_start(void *self, uint64_t *out) {
    *out = ((StandIn *)self)->start;
    return out;
}

/* A heap's GPU start, its memory plus GPU_BIAS, answered for a heap not shader visible too (d3d12.h promises nothing for
   one): only the calling glue's own reading of the description keeps such a heap's GPU descriptors from passing. */
static uint64_t *heap_gpu_start(void *self, uint64_t *out) {
    StandIn *heap = self;
    *out = heap->start ? heap->start + GPU_BIAS : 0;
    return out;
}

/* A table's base descriptor, read as the GPU reads the table's first: the sampler's 24 bytes, the fewest of the two
   shader-visible types', at its memory. */
static void set_table(void *self, uint32_t index, uint64_t handle) {
    (void)self;
    TABLE_INDEX = index;
    received(handle);
    (void)read_descriptor(handle - GPU_BIAS, 1);
}

static void clear(void *self, uint64_t handle, const float *color, uint32_t count, const void *rects) {
    (void)self, (void)color, (void)count, (void)rects;
    received(handle);
    (void)read_descriptor(handle, 2);
}

static void om_set(void *self, uint32_t count, const uint64_t *handles, int32_t range, const uint64_t *depth) {
    (void)self;
    OM_COUNT = count;
    OM_RANGE = range;
    OM_HANDLES_NULL = handles == NULL;
    for (uint32_t at = 0; at < count; at++) {
        uint64_t handle = range ? handles[0] + (uint64_t)at * INCREMENTS[2] : handles[at];
        if (!range || at == 0) received(range ? handles[0] : handle);
        (void)read_descriptor(handle, 2);
    }
    OM_DEPTH = depth ? *depth : 0;
    if (depth) (void)read_descriptor(*depth, 3);
}

/* GPU memory read as the GPU reads it: each of `bytes` bytes from `address`. */
static void read_memory(uint64_t address, uint64_t bytes) {
    volatile const uint8_t *memory = (volatile const uint8_t *)(uintptr_t)address;
    uint32_t sum = 0;
    for (uint64_t at = 0; at < bytes; at++) sum += memory[at];
    (void)sum;
}

/* CreateCommittedResource: a resource of the description's width (one byte for none), its memory's address its GPU
   address; a texture answers one too (d3d12.h answers zero), so that only the calling glue's own reading of the
   description keeps a texture's addresses from passing. */
static HRESULT create_resource(void *self, const HEAP_PROPERTIES *properties, int32_t flags, const RESOURCE_DESC *desc, int32_t state,
                               const void *clear, const uint8_t *riid, void **out) {
    (void)self, (void)properties, (void)flags, (void)state, (void)clear, (void)riid;
    StandIn *resource = made(RESOURCE);
    resource->width = desc->width;
    resource->memory = malloc(desc->width ? (size_t)desc->width : 1);
    resource->start = ZERO_START ? 0 : (uint64_t)(uintptr_t)resource->memory;
    ZERO_START = 0;
    *out = resource;
    return S_OK;
}

static uint64_t gpu_address(void *self) { return ((StandIn *)self)->start; }

/* ---- Map and Unmap (the Mapped line): a resource's memory (exactly its width) lent, its Maps counted. ---- */

#define E_FAIL ((HRESULT)0x80004005u)

typedef struct {
    size_t begin, end;
} RANGE;

/* What the next Map does: 0 lends the resource's memory, 1 fails (E_FAIL, null written), 2 succeeds writing null, 3 lends
   another address (one byte on); and what Map and Unmap were last passed, and how many came. */
static int MAP_LIE;
static uint32_t MAP_CALLS, UNMAP_CALLS;
static char MAP_TEXT[128], UNMAP_TEXT[128];

static void range_text(char *into, size_t room, const char *what, uint32_t subresource, const RANGE *range, int data) {
    if (range)
        snprintf(into, room, "%s %u range=%zu,%zu%s", what, subresource, range->begin, range->end, data ? " data" : "");
    else
        snprintf(into, room, "%s %u range=null%s", what, subresource, data ? " data" : "");
}

static HRESULT map_resource(void *self, uint32_t subresource, const RANGE *read, void **data) {
    StandIn *resource = self;
    int lie = MAP_LIE;
    MAP_LIE = 0;
    MAP_CALLS++;
    range_text(MAP_TEXT, sizeof MAP_TEXT, "map", subresource, read, data != NULL);
    if (lie == 1) {
        if (data) *data = NULL;
        return E_FAIL;
    }
    resource->maps++;
    if (data) *data = lie == 2 ? NULL : lie == 3 ? resource->memory + 1 : resource->memory;
    return S_OK;
}

static void unmap_resource(void *self, uint32_t subresource, const RANGE *written) {
    StandIn *resource = self;
    UNMAP_CALLS++;
    resource->maps--;
    range_text(UNMAP_TEXT, sizeof UNMAP_TEXT, "unmap", subresource, written, 0);
}

void standin_map_lie(int lie) { MAP_LIE = lie; }
uint32_t standin_map_calls(void) { return MAP_CALLS; }
uint32_t standin_unmap_calls(void) { return UNMAP_CALLS; }
const char *standin_map_text(void) { return MAP_TEXT; }
const char *standin_unmap_text(void) { return UNMAP_TEXT; }
long standin_resource_maps(void *resource) { return ((StandIn *)resource)->maps; }
/* A byte of a resource's memory, read and written as the GPU would, within exactly its width. */
uint8_t standin_resource_byte(void *resource, uint64_t at) { return ((StandIn *)resource)->memory[at]; }
void standin_resource_set(void *resource, uint64_t at, uint8_t value) { ((StandIn *)resource)->memory[at] = value; }

/* Map of the serving glue's resource, subresource 0, reading bytes 1 to 9, through `data` (null: none asked); the address
   it wrote is left in `*written` (where `data` is not null, set first to a mark, 1). */
HRESULT obj_map(void *resource, int ask, void **written) {
    RANGE read = {1, 9};
    *written = (void *)(uintptr_t)1;
    return SLOT(resource, 8, HRESULT (*)(void *, uint32_t, const RANGE *, void **))(resource, 0, &read, ask ? written : NULL);
}

/* Unmap of the serving glue's resource, subresource 0, having written bytes 2 to 4. */
void obj_unmap(void *resource) {
    RANGE written = {2, 4};
    SLOT(resource, 9, void (*)(void *, uint32_t, const RANGE *))(resource, 0, &written);
}

/* The root views: one byte read at the address (the least a view reads). Each view below is received field by field: its
   address, its size, and its stride, format or filled size's address. */
static void root_view(uint32_t index, uint64_t address) {
    TABLE_INDEX = index;
    received(address);
    read_memory(address, 1);
}
static void compute_cbv(void *self, uint32_t index, uint64_t address) { (void)self, root_view(index, address); }
static void graphics_cbv(void *self, uint32_t index, uint64_t address) { (void)self, root_view(index, address); }
static void compute_uav(void *self, uint32_t index, uint64_t address) { (void)self, root_view(index, address); }

static void vertex_buffers(void *self, uint32_t start, uint32_t count, const VERTEX_BUFFER_VIEW *views) {
    (void)self;
    TABLE_INDEX = start;
    OM_COUNT = count;
    OM_HANDLES_NULL = views == NULL;
    for (uint32_t at = 0; at < count; at++) {
        received(views[at].location);
        received(views[at].size);
        received(views[at].stride);
        read_memory(views[at].location, views[at].size);
    }
}

static void index_buffer(void *self, const INDEX_BUFFER_VIEW *view) {
    (void)self;
    OM_HANDLES_NULL = view == NULL;
    if (!view) return;
    received(view->location);
    received(view->size);
    received((uint64_t)(uint32_t)view->format);
    read_memory(view->location, view->size);
}

/* Each view's buffer and filled size (4 bytes, "a 32-bit quantity"), read only when its size is not zero. */
static void stream_output(void *self, uint32_t start, uint32_t count, const STREAM_OUTPUT_BUFFER_VIEW *views) {
    (void)self;
    TABLE_INDEX = start;
    OM_COUNT = count;
    for (uint32_t at = 0; at < count; at++) {
        received(views[at].location);
        received(views[at].size);
        received(views[at].filled);
        if (views[at].size) {
            read_memory(views[at].location, views[at].size);
            read_memory(views[at].filled, 4);
        }
    }
}

/* Appends to the pipeline text. */
static void say(const char *format, ...) {
    size_t used = strlen(PIPELINE_TEXT);
    va_list arguments;
    va_start(arguments, format);
    vsnprintf(PIPELINE_TEXT + used, sizeof PIPELINE_TEXT - used, format, arguments);
    va_end(arguments);
}

/* A list longer than this is written as its count and its sum. */
#define SHORT 16

/* `length` bytes from `bytes`, each read, as `[a,b,...]` (past `SHORT`, `length:sum`); `null` for a null pointer. */
static void say_bytes(const char *name, const void *bytes, size_t length) {
    if (!bytes) {
        say(" %s=null/%zu", name, length);
        return;
    }
    if (length > SHORT) {
        unsigned long long sum = 0;
        for (size_t at = 0; at < length; at++) sum += ((const volatile uint8_t *)bytes)[at];
        say(" %s=%zu:%llu", name, length, sum);
        return;
    }
    say(" %s=[", name);
    for (size_t at = 0; at < length; at++) say(at ? ",%u" : "%u", ((const volatile uint8_t *)bytes)[at]);
    say("]");
}

static HRESULT create_root(void *self, uint32_t node, const void *blob, size_t length, const uint8_t *riid, void **out) {
    (void)self, (void)node, (void)blob, (void)length, (void)riid;
    *out = made(ROOT);
    return S_OK;
}

static HRESULT create_graphics(void *self, const GRAPHICS_PSO_DESC *desc, const uint8_t *riid, void **out) {
    (void)self, (void)riid;
    PIPELINE_CALLS++;
    PIPELINE_TEXT[0] = 0;
    say("root=%llx", (unsigned long long)(uintptr_t)desc->root);
    say_bytes("vs", desc->vs.code, desc->vs.length);
    say_bytes("ps", desc->ps.code, desc->ps.length);
    say_bytes("ds", desc->ds.code, desc->ds.length);
    say_bytes("hs", desc->hs.code, desc->hs.length);
    say_bytes("gs", desc->gs.code, desc->gs.length);
    say(" so=%s", desc->so.entries ? "" : "null");
    unsigned long long sum = 0;
    for (uint32_t at = 0; at < desc->so.entry_count; at++) {
        const SO_ENTRY *entry = &desc->so.entries[at];
        if (desc->so.entry_count > SHORT)
            sum += entry->stream + entry->index + entry->start + entry->count + entry->slot + (entry->name ? strlen(entry->name) : 0);
        else
            say("(%u %s %u %u %u %u)", entry->stream, entry->name ? entry->name : "<gap>", entry->index, entry->start, entry->count, entry->slot);
    }
    if (desc->so.entry_count > SHORT) say("%u:%llu", desc->so.entry_count, sum);
    say(" strides=%s", desc->so.strides ? "" : "null");
    sum = 0;
    for (uint32_t at = 0; at < desc->so.stride_count; at++) {
        if (desc->so.stride_count > SHORT) sum += desc->so.strides[at];
        else say("%u,", desc->so.strides[at]);
    }
    if (desc->so.stride_count > SHORT) say("%u:%llu", desc->so.stride_count, sum);
    say(" rasterized=%u blend=%d,%d", desc->so.rasterized, desc->blend.alpha_to_coverage, desc->blend.independent);
    for (int at = 0; at < 8; at++) {
        const RT_BLEND *target = &desc->blend.targets[at];
        say("(%d %d %d %d %d %d %d %d %d %u)", target->blend_enable, target->logic_op_enable, target->src, target->dest, target->op, target->src_alpha,
            target->dest_alpha, target->op_alpha, target->logic_op, target->write_mask);
    }
    const RASTERIZER_DESC *r = &desc->raster;
    say(" mask=%x raster=%d,%d,%d,%d,%g,%g,%d,%d,%d,%u,%d", desc->sample_mask, r->fill, r->cull, r->front_ccw, r->depth_bias, (double)r->clamp,
        (double)r->slope, r->clip, r->multisample, r->antialiased, r->forced, r->conservative);
    const DEPTH_STENCIL_DESC *d = &desc->depth;
    say(" depth=%d,%d,%d,%d,%u,%u,(%d %d %d %d),(%d %d %d %d)", d->enable, d->write_mask, d->func, d->stencil_enable, d->read_mask, d->stencil_write_mask,
        d->front.fail, d->front.depth_fail, d->front.pass, d->front.func, d->back.fail, d->back.depth_fail, d->back.pass, d->back.func);
    say(" layout=%s", desc->layout.elements ? "" : "null");
    sum = 0;
    for (uint32_t at = 0; at < desc->layout.count; at++) {
        const INPUT_ELEMENT *element = &desc->layout.elements[at];
        if (desc->layout.count > SHORT)
            sum += element->index + (uint32_t)element->format + element->slot + element->offset + (uint32_t)element->classification + element->rate +
                   strlen(element->name);
        else
            say("(%s %u %d %u %u %d %u)", element->name, element->index, element->format, element->slot, element->offset, element->classification,
                element->rate);
    }
    if (desc->layout.count > SHORT) say("%u:%llu", desc->layout.count, sum);
    say(" cut=%d topology=%d targets=%u rtv=", desc->strip_cut, desc->topology, desc->rt_count);
    for (int at = 0; at < 8; at++) say("%d,", desc->rtv[at]);
    say(" dsv=%d sample=%u,%u node=%u", desc->dsv, desc->sample_count, desc->sample_quality, desc->node_mask);
    say_bytes("cached", desc->cached.blob, desc->cached.length);
    say(" flags=%d", desc->flags);
    *out = made(PIPELINE);
    return S_OK;
}

static HRESULT create_compute(void *self, const COMPUTE_PSO_DESC *desc, const uint8_t *riid, void **out) {
    (void)self, (void)riid;
    PIPELINE_CALLS++;
    PIPELINE_TEXT[0] = 0;
    say("root=%llx", (unsigned long long)(uintptr_t)desc->root);
    say_bytes("cs", desc->cs.code, desc->cs.length);
    say(" node=%u", desc->node_mask);
    say_bytes("cached", desc->cached.blob, desc->cached.length);
    say(" flags=%d", desc->flags);
    *out = made(PIPELINE);
    return S_OK;
}

static void say_location(const char *name, const COPY_LOCATION *location) {
    say(" %s=%llx,%d,", name, (unsigned long long)(uintptr_t)location->resource, location->type);
    if (location->type == 1)
        say("%llu,%d,%u,%u,%u,%u", (unsigned long long)location->at.footprint.offset, location->at.footprint.format, location->at.footprint.width,
            location->at.footprint.height, location->at.footprint.depth, location->at.footprint.row_pitch);
    else
        say("%u", location->at.subresource);
}

static void copy_texture_region(void *self, const COPY_LOCATION *dst, uint32_t x, uint32_t y, uint32_t z, const COPY_LOCATION *src, const void *box) {
    (void)self;
    PIPELINE_CALLS++;
    PIPELINE_TEXT[0] = 0;
    say("at=%u,%u,%u box=%s", x, y, z, box ? "given" : "null");
    say_location("dst", dst);
    say_location("src", src);
}

/* ResourceBarrier of the stand-in: each barrier as its type picks the member, every field and resource. */
static void resource_barrier(void *self, uint32_t count, const BARRIER *barriers) {
    (void)self;
    PIPELINE_CALLS++;
    PIPELINE_TEXT[0] = 0;
    say("n=%u", count);
    for (uint32_t at = 0; at < count; at++) {
        const BARRIER *barrier = &barriers[at];
        say(" (%d,%d,", barrier->type, barrier->flags);
        if (barrier->type == 0)
            say("%llx,%u,%d,%d)", (unsigned long long)(uintptr_t)barrier->at.transition.resource, barrier->at.transition.subresource,
                barrier->at.transition.before, barrier->at.transition.after);
        else if (barrier->type == 1)
            say("%llx,%llx)", (unsigned long long)(uintptr_t)barrier->at.aliasing.before, (unsigned long long)(uintptr_t)barrier->at.aliasing.after);
        else
            say("%llx)", (unsigned long long)(uintptr_t)barrier->at.uav.resource);
    }
}

static void tables(void) {
    static int done;
    if (done) return;
    done = 1;
    Entry *all[6] = {DEVICE_TABLE, HEAP_TABLE, LIST_TABLE, ALLOCATOR_TABLE, RESOURCE_TABLE, QUEUE_TABLE};
    size_t lengths[6] = {44, 11, 60, 9, 12, 19};
    for (int table = 0; table < 6; table++) {
        for (size_t at = 0; at < lengths[table]; at++) all[table][at] = (Entry)trap;
        all[table][0] = (Entry)query;
        all[table][1] = (Entry)add_ref;
        all[table][2] = (Entry)release;
    }
    DEVICE_TABLE[9] = (Entry)create_allocator;
    DEVICE_TABLE[12] = (Entry)create_list;
    DEVICE_TABLE[14] = (Entry)create_heap;
    DEVICE_TABLE[15] = (Entry)increment;
    DEVICE_TABLE[18] = (Entry)create_srv;
    DEVICE_TABLE[20] = (Entry)create_rtv;
    HEAP_TABLE[9] = (Entry)heap_start;
    HEAP_TABLE[10] = (Entry)heap_gpu_start;
    LIST_TABLE[32] = (Entry)set_table;
    LIST_TABLE[46] = (Entry)om_set;
    LIST_TABLE[48] = (Entry)clear;
    DEVICE_TABLE[27] = (Entry)create_resource;
    RESOURCE_TABLE[11] = (Entry)gpu_address;
    RESOURCE_TABLE[8] = (Entry)map_resource;
    RESOURCE_TABLE[9] = (Entry)unmap_resource;
    LIST_TABLE[37] = (Entry)compute_cbv;
    LIST_TABLE[38] = (Entry)graphics_cbv;
    LIST_TABLE[41] = (Entry)compute_uav;
    LIST_TABLE[43] = (Entry)index_buffer;
    LIST_TABLE[44] = (Entry)vertex_buffers;
    LIST_TABLE[45] = (Entry)stream_output;
    DEVICE_TABLE[10] = (Entry)create_graphics;
    DEVICE_TABLE[11] = (Entry)create_compute;
    DEVICE_TABLE[16] = (Entry)create_root;
    LIST_TABLE[16] = (Entry)copy_texture_region;
    LIST_TABLE[26] = (Entry)resource_barrier;
    DEVICE_TABLE[8] = (Entry)create_queue;
    DEVICE_TABLE[36] = (Entry)create_fence;
    QUEUE_TABLE[10] = (Entry)execute;
    QUEUE_TABLE[14] = (Entry)signal_fence;
    LIST_TABLE[15] = (Entry)copy_buffer_region;
    LIST_TABLE[25] = (Entry)set_pipeline_state;
    DEVICE_TABLE[39] = (Entry)create_query_heap;
    LIST_TABLE[10] = (Entry)reset;
    LIST_TABLE[28] = (Entry)set_heaps;
    LIST_TABLE[29] = (Entry)one_object;
    LIST_TABLE[30] = (Entry)one_object;
    LIST_TABLE[52] = (Entry)query_at;
    LIST_TABLE[53] = (Entry)query_at;
    LIST_TABLE[54] = (Entry)resolve;
}

/* D3D12CreateDevice of the stand-in: a device (or the kind `standin_answer_next` named). */
HRESULT standin_create_device(void *adapter, int32_t level, const uint8_t *riid, void **out) {
    (void)adapter, (void)level, (void)riid;
    tables();
    *out = made(DEVICE);
    return S_OK;
}

/* What the last pipeline state creation or texture copy was passed, as one text, and how many such calls came. */
const char *standin_pipeline_text(void) { return PIPELINE_TEXT; }
uint32_t standin_pipeline_calls(void) { return PIPELINE_CALLS; }

/* The next object a creation makes is of `kind` (DEVICE 0, HEAP 1, LIST 2, ALLOCATOR 3, RESOURCE 4, ROOT 5, PIPELINE 6). */
void standin_answer_next(int kind) { NEXT_KIND = kind; }

/* The GPU address a resource of the stand-in's answers, its memory's address. */
uint64_t standin_resource_address(void *resource) { return ((StandIn *)resource)->start; }

/* The next heap or resource made answers a start (a GPU address) of zero. */
void standin_zero_start_next(void) { ZERO_START = 1; }

/* The start of a heap of the stand-in's, its memory's address. */
uint64_t standin_heap_start(void *heap) { return ((StandIn *)heap)->start; }

/* The GPU start a shader-visible heap of the stand-in's answers. */
uint64_t standin_heap_gpu_start(void *heap) { return ((StandIn *)heap)->start + GPU_BIAS; }

/* The root parameter index SetGraphicsRootDescriptorTable was last passed. */
uint32_t standin_table_index(void) { return TABLE_INDEX; }

/* Forgets what the stand-in was passed. */
void standin_forget(void) {
    RECEIVED_COUNT = 0;
    OM_COUNT = 0;
    OM_RANGE = -1;
    OM_DEPTH = 0;
    OM_HANDLES_NULL = -1;
}

uint32_t standin_received_count(void) { return RECEIVED_COUNT; }
uint64_t standin_received(uint32_t at) { return at < RECEIVED_COUNT ? RECEIVED[at] : 0; }
uint32_t standin_om_count(void) { return OM_COUNT; }
int32_t standin_om_range(void) { return OM_RANGE; }
uint64_t standin_om_depth(void) { return OM_DEPTH; }
int standin_om_handles_null(void) { return OM_HANDLES_NULL; }
long standin_live(void) { return atomic_load(&LIVE); }
uint32_t standin_object_calls(void) { return OBJECT_CALLS; }
