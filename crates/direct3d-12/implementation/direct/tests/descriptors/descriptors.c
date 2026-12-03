/* The descriptor line across both glues, for tests/descriptors (compiled with AddressSanitizer in its sanitizer run).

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
   value), OMSetRenderTargets 46, ClearRenderTargetView 48. Interface ids come from the test. */

#include <stdatomic.h>
#include <stdint.h>
#include <stdlib.h>
#include <string.h>

typedef int32_t HRESULT;
typedef void *Entry;

#define S_OK 0
#define E_INVALIDARG ((HRESULT)0x80070057u)

/* The entry at `index` of an object's table. */
#define SLOT(object, index, type) ((type)((*(Entry **)(object))[index]))

/* D3D12_DESCRIPTOR_HEAP_DESC. */
typedef struct {
    int32_t type;
    uint32_t count;
    int32_t flags;
    uint32_t node_mask;
} HEAP_DESC;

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

/* ---- The stand-in d3d12.dll. ---- */

/* The kinds of the stand-in's objects. */
enum { DEVICE, HEAP, LIST, ALLOCATOR };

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
/* The kind the next object a creation makes is (negative: the creation's own), and whether the next heap answers a start
   of zero. */
static int NEXT_KIND = -1;
static int ZERO_START;
static atomic_long LIVE;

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

static StandIn *made(int kind) {
    if (NEXT_KIND >= 0) {
        kind = NEXT_KIND;
        NEXT_KIND = -1;
    }
    StandIn *object = calloc(1, sizeof *object);
    object->table = kind == DEVICE ? DEVICE_TABLE : kind == HEAP ? HEAP_TABLE : kind == LIST ? LIST_TABLE : ALLOCATOR_TABLE;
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
    received(handle);
    write_descriptor(handle, 0);
}

static void create_rtv(void *self, void *resource, const void *desc, uint64_t handle) {
    (void)self, (void)resource, (void)desc;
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
    (void)self, (void)node, (void)type, (void)allocator, (void)initial, (void)riid;
    *out = made(LIST);
    return S_OK;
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

static void tables(void) {
    static int done;
    if (done) return;
    done = 1;
    Entry *all[4] = {DEVICE_TABLE, HEAP_TABLE, LIST_TABLE, ALLOCATOR_TABLE};
    size_t lengths[4] = {44, 11, 60, 9};
    for (int table = 0; table < 4; table++) {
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
}

/* D3D12CreateDevice of the stand-in: a device (or the kind `standin_answer_next` named). */
HRESULT standin_create_device(void *adapter, int32_t level, const uint8_t *riid, void **out) {
    (void)adapter, (void)level, (void)riid;
    tables();
    *out = made(DEVICE);
    return S_OK;
}

/* The next object a creation makes is of `kind` (DEVICE 0, HEAP 1, LIST 2, ALLOCATOR 3). */
void standin_answer_next(int kind) { NEXT_KIND = kind; }

/* The next heap made answers a start of zero. */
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
