// Programs whose DXBC is built on Linux (compile.sh beside this file), each reaching one rule of the
// DXBC route that the programs of tests/own, built on Windows, leave undecided (tests/variants.rs,
// tests/geometry.rs, tests/flow.rs).

struct Plain { float4 pos : SV_Position; float2 uv : TEXCOORD; };

// The one texture, at register 3: built for shader model 4.1, whose registers are its slots.
Texture2D lone : register(t3);
SamplerState point_sampler : register(s0);
float4 ps_lone_texture(Plain i) : SV_Target { return lone.Sample(point_sampler, i.uv); }

// The position and clip distances read by a pixel program.
float4 ps_position_and_clip(float4 p : SV_Position, float2 clip : SV_ClipDistance0) : SV_Target {
    return p + clip.xyxy;
}

// The position read at the centroid, after another system value.
float4 ps_front_then_centroid(bool front : SV_IsFrontFace, centroid float4 p : SV_Position) : SV_Target {
    return front ? p : -p;
}

// A geometry program writing two streams, the second with a clip distance and the layer.
struct Drawn { float4 pos : SV_Position; };
struct Second { float4 pos : SV_Position; float clip : SV_ClipDistance0; uint layer : SV_RenderTargetArrayIndex; };
[maxvertexcount(2)]
void gs_two_streams(point Drawn p[1], inout PointStream<Drawn> s0, inout PointStream<Second> s1) {
    Drawn d; d.pos = p[0].pos; s0.Append(d);
    Second e; e.pos = p[0].pos; e.clip = 1; e.layer = 1; s1.Append(e);
}

// Loops left by a break and a continue, a switch and an if inside a loop, and a loop left only by
// its break; the count comes from the buffer, so the compiler keeps every loop.
RWStructuredBuffer<uint> flow : register(u0);
[numthreads(1, 1, 1)]
void cs_flow(uint3 id : SV_DispatchThreadID) {
    uint n = flow[0];
    uint sum = 0;
    uint cases = 0;
    uint evens = 0;
    for (uint i = 0; i < n; i++) {
        if (i == 7) {
            break;
        }
        if ((i & 1) == 0) {
            evens += 1;
            continue;
        }
        switch (i % 3) {
        case 0:
            cases += 1;
            break;
        case 1:
            cases += 10;
            break;
        default:
            cases += 100;
            break;
        }
        sum += i;
    }
    uint j = 0;
    while (true) {
        j += 2;
        if (j >= n) {
            break;
        }
    }
    flow[1] = sum;
    flow[2] = cases;
    flow[3] = evens;
    flow[4] = j;
}

// A geometry program writing the layer before the position.
struct LayerFirst { uint layer : SV_RenderTargetArrayIndex; float4 pos : SV_Position; };
[maxvertexcount(1)]
void gs_layer_first(point Drawn p[1], inout PointStream<LayerFirst> s) {
    LayerFirst o; o.layer = 2; o.pos = p[0].pos * 2; s.Append(o);
}

// Unsigned division and remainder by a divisor the buffer gives: Direct3D gives 0xffffffff for both
// by zero.
RWStructuredBuffer<uint> divided : register(u1);
[numthreads(1, 1, 1)]
void cs_udiv(uint3 id : SV_DispatchThreadID) {
    uint n = divided[0];
    uint d = divided[1];
    divided[2] = n / d;
    divided[3] = n % d;
}

// Gathers at offsets given per thread (gather4_po). Direct3D takes each offset's low six bits,
// signed: 63 and -1 move by -1, 1 by 1, 66 by 2, 33 by -31 and 18 by 18 (33 and 18 move otherwise
// under five bits or seven).
Texture2D<float> gathered : register(t0);
SamplerState gather_point : register(s0);
RWStructuredBuffer<float4> gathered_out : register(u0);
static const int gather_x[6] = { 63, 1, -1, 66, 33, 18 };
[numthreads(6, 1, 1)]
void cs_gather_offsets(uint3 id : SV_DispatchThreadID) {
    gathered_out[id.x] = gathered.GatherRed(gather_point, float2(0.5, 0.5), int2(gather_x[id.x], 0));
}

// Arithmetic whose result Direct3D defines exactly, each on values read from the buffer so that no
// compiler folds it: words 0 to 7 are the inputs, words 8 on the results.
RWStructuredBuffer<uint> worked : register(u0);
[numthreads(1, 1, 1)]
void cs_arithmetic(uint3 id : SV_DispatchThreadID) {
    float3 x = asfloat(uint3(worked[0], worked[1], worked[2]));
    int n = asint(worked[3]);
    uint u = worked[4];
    uint s = worked[5];
    float big = asfloat(worked[6]);
    float inf = asfloat(worked[7]);
    worked[8] = asuint(trunc(x.x)); worked[9] = asuint(floor(x.x));
    worked[10] = asuint(ceil(x.x)); worked[11] = asuint(round(x.x));
    worked[12] = asuint(trunc(x.y)); worked[13] = asuint(floor(x.y));
    worked[14] = asuint(ceil(x.y)); worked[15] = asuint(round(x.y));
    worked[16] = asuint(trunc(x.z)); worked[17] = asuint(floor(x.z));
    worked[18] = asuint(ceil(x.z)); worked[19] = asuint(round(x.z));
    worked[20] = asuint(n >> s);
    worked[21] = u >> s;
    worked[22] = firstbitlow(u);
    worked[23] = asuint(firstbithigh(n));
    worked[24] = firstbithigh(u);
    worked[25] = -u;
    worked[26] = f32tof16(big);
    worked[27] = f32tof16(-big);
    worked[28] = f32tof16(inf);
}

// Atomic operations on signed and unsigned words, values read from the buffers: word 0 of each is
// the operand, the others start as the test sets them and end as the operations leave them.
RWStructuredBuffer<int> signed_atomics : register(u0);
RWStructuredBuffer<uint> unsigned_atomics : register(u1);
[numthreads(1, 1, 1)]
void cs_atomic_ops(uint3 id : SV_DispatchThreadID) {
    int a = signed_atomics[0];
    uint b = unsigned_atomics[0];
    uint old;
    int signed_old;
    InterlockedMin(signed_atomics[1], a);
    InterlockedMax(signed_atomics[2], a);
    InterlockedMin(unsigned_atomics[1], b);
    InterlockedMax(unsigned_atomics[2], b);
    InterlockedAdd(unsigned_atomics[3], b, old);
    unsigned_atomics[4] = old;
    InterlockedExchange(unsigned_atomics[5], b, old);
    unsigned_atomics[6] = old;
    InterlockedCompareExchange(unsigned_atomics[7], 9u, b, old);
    unsigned_atomics[8] = old;
    InterlockedMin(signed_atomics[3], a, signed_old);
    signed_atomics[4] = signed_old;
    InterlockedMin(unsigned_atomics[9], asuint(a));
    InterlockedMax(signed_atomics[5], asint(b));
    InterlockedMin(signed_atomics[6], b);
    InterlockedMax(unsigned_atomics[10], a);
}

// Parts of structured buffer elements read and written: vectors' components from the first and from
// within, a struct's members, at constant elements and at one read from the buffer.
struct Parts { float4 v; uint2 w; float s; };
RWStructuredBuffer<Parts> parts : register(u0);
RWStructuredBuffer<float4> quads : register(u1);
[numthreads(1, 1, 1)]
void cs_components(uint3 id : SV_DispatchThreadID) {
    uint i = parts[0].w.x;
    float2 a = quads[i].yz;
    float2 c = quads[0].xy;
    quads[2].yz = a;
    quads[3].zw = c;
    quads[4] = float4(parts[i].v.w, parts[i].s, asfloat(parts[i].w.y), quads[i].w);
    parts[2].v.yzw = quads[i].xyz;
    parts[2].w.y = i;
    parts[2].s = quads[0].z;
    quads[i + 4].x = a.y;
}

// Atomic operations on group shared signed words, in both signednesses, copied out to the buffer:
// words 0 to 3 are the shared words' first values and the operands, words 4 to 6 the results.
groupshared int shared_words[3];
RWStructuredBuffer<int> shared_out : register(u0);
[numthreads(1, 1, 1)]
void cs_shared_atomics(uint3 id : SV_DispatchThreadID) {
    shared_words[0] = shared_out[0];
    shared_words[1] = shared_out[1];
    shared_words[2] = shared_out[2];
    uint b = asuint(shared_out[3]);
    GroupMemoryBarrierWithGroupSync();
    InterlockedMin(shared_words[0], b);
    InterlockedMax(shared_words[1], b);
    InterlockedMin(shared_words[2], asint(b));
    GroupMemoryBarrierWithGroupSync();
    shared_out[4] = shared_words[0];
    shared_out[5] = shared_words[1];
    shared_out[6] = shared_words[2];
}

// Signed extremes alone on one buffer and unsigned ones alone on another, operands in word 0.
RWStructuredBuffer<int> signed_extremes : register(u0);
RWStructuredBuffer<uint> unsigned_extremes : register(u1);
[numthreads(1, 1, 1)]
void cs_extremes_apart(uint3 id : SV_DispatchThreadID) {
    int a = signed_extremes[0];
    uint b = unsigned_extremes[0];
    InterlockedMin(signed_extremes[1], a);
    InterlockedMax(signed_extremes[2], a);
    InterlockedMin(unsigned_extremes[1], b);
    InterlockedMax(unsigned_extremes[2], b);
}

// A pixel program reading a typed buffer, and one reading a storage texture.
Buffer<float4> pixel_texels : register(t0);
float4 ps_texel_read(float4 p : SV_Position) : SV_Target { return pixel_texels.Load(uint(p.x)); }
RWTexture2D<float4> pixel_image : register(u1);
float4 ps_texel_image(float4 p : SV_Position) : SV_Target { return pixel_image[uint2(p.xy)]; }

// A 2D storage texture read and written in place, inside its view and outside it.
RWTexture2D<uint> through : register(u0);
[numthreads(1, 1, 1)]
void cs_through_2d(uint3 id : SV_DispatchThreadID) {
    through[uint2(2, 1)] = through[uint2(1, 2)] + 1;
    through[uint2(3, 3)] = through[uint2(9, 0)] + 7;
    through[uint2(5, 1)] = 99;
}

// A 2D storage texture of floats read and written in place.
RWTexture2D<float> through_float : register(u0);
[numthreads(1, 1, 1)]
void cs_through_float(uint3 id : SV_DispatchThreadID) {
    through_float[uint2(1, 1)] = through_float[uint2(0, 0)] * 2.0;
}

// 2D storage textures of unsigned and of signed words taking an atomic addition and a plain store.
RWTexture2D<uint> through_atomic : register(u0);
[numthreads(1, 1, 1)]
void cs_through_atomic(uint3 id : SV_DispatchThreadID) {
    InterlockedAdd(through_atomic[uint2(0, 0)], 5);
    through_atomic[uint2(1, 0)] = 9;
}
RWTexture2D<int> through_signed : register(u0);
[numthreads(1, 1, 1)]
void cs_through_signed(uint3 id : SV_DispatchThreadID) {
    InterlockedAdd(through_signed[uint2(0, 0)], -5);
    through_signed[uint2(1, 0)] = -9;
}

// A vector constant holding infinities, added to a vector read from the buffer.
RWStructuredBuffer<float2> pairs : register(u0);
[numthreads(1, 1, 1)]
void cs_infinite_vector(uint3 id : SV_DispatchThreadID) {
    pairs[0] = float2(1.0 / 0.0, -1.0 / 0.0) + pairs[1];
}

// More branches one after another than the lowering's nesting limit (128), word 0 choosing which
// adds its number to word 1.
RWStructuredBuffer<uint> chosen : register(u0);
[numthreads(1, 1, 1)]
void cs_many_branches(uint3 id : SV_DispatchThreadID) {
    uint n = chosen[0];
    [unroll] for (uint i = 0; i < 140; i++) {
        [branch] if (n == i) {
            chosen[1] += i;
        }
    }
}

// Group shared structures of a word and a float, the word taking an atomic addition.
struct SharedPair { uint a; float b; };
groupshared SharedPair shared_pairs[4];
RWStructuredBuffer<uint> pair_out : register(u0);
[numthreads(1, 1, 1)]
void cs_struct_atomic(uint3 id : SV_DispatchThreadID) {
    shared_pairs[id.x].a = pair_out[0];
    shared_pairs[id.x].b = asfloat(pair_out[1]);
    GroupMemoryBarrierWithGroupSync();
    InterlockedAdd(shared_pairs[0].a, 3);
    GroupMemoryBarrierWithGroupSync();
    pair_out[2] = shared_pairs[0].a + uint(shared_pairs[0].b);
}

// Each invocation of a 4 by 2 by 3 group, dispatched as 2 by 2 by 2 groups, writes two words at
// twice its place in the dispatch ((z * 4 + y) * 8 + x): its place in the group, its group and its
// index in the group in the first, its place in the dispatch in the second.
RWStructuredBuffer<uint> thread_ids : register(u0);
[numthreads(4, 2, 3)]
void cs_thread_ids(uint3 local : SV_GroupThreadID, uint3 group : SV_GroupID, uint index : SV_GroupIndex,
                   uint3 global : SV_DispatchThreadID) {
    uint at = ((global.z * 4 + global.y) * 8 + global.x) * 2;
    thread_ids[at] = local.x | (local.y << 4) | (local.z << 8) | (group.x << 12) | (group.y << 16)
        | (group.z << 20) | (index << 24);
    thread_ids[at + 1] = global.x | (global.y << 8) | (global.z << 16);
}

// Each of eight invocations writes 1 where its input word, read as a float, is unequal to itself
// (a NaN), else 0 (vkd3d-compiler 2.1 has no isnan).
RWStructuredBuffer<uint> nan_in : register(u0);
RWStructuredBuffer<uint> nan_out : register(u1);
[numthreads(8, 1, 1)]
void cs_is_nan(uint3 id : SV_DispatchThreadID) {
    float x = asfloat(nan_in[id.x]);
    nan_out[id.x] = x != x ? 1 : 0;
}

// Each of eight invocations compares its two input words, read as floats, with `ne` (true where
// either is a NaN) twice: a branch on it stores 1 at its place (left 0 where false), and the
// comparison and its place being below 8 store 1 or 0 at eight past it. dxbc-spirv turns a
// comparison only selects use into the inverse equality, so neither form is a select alone.
RWStructuredBuffer<uint> ne_left : register(u0);
RWStructuredBuffer<uint> ne_right : register(u1);
RWStructuredBuffer<uint> ne_out : register(u2);
[numthreads(8, 1, 1)]
void cs_not_equal(uint3 id : SV_DispatchThreadID) {
    bool unequal = asfloat(ne_left[id.x]) != asfloat(ne_right[id.x]);
    [branch] if (unequal) {
        ne_out[id.x] = 1;
    }
    ne_out[id.x + 8] = (unequal && id.x < ne_left[8]) ? 1 : 0;
}

// Each of Direct3D's six barriers once, in the order of the test (group shared memory, views, both;
// then each with the group's invocations synchronised), between stores of four invocations.
RWStructuredBuffer<uint> barrier_out : register(u0);
groupshared uint barrier_shared[4];
[numthreads(4, 1, 1)]
void cs_barriers(uint3 id : SV_GroupThreadID) {
    barrier_shared[id.x] = id.x;
    GroupMemoryBarrier();
    barrier_out[id.x] = 1;
    DeviceMemoryBarrier();
    barrier_out[id.x + 4] = 2;
    AllMemoryBarrier();
    barrier_out[id.x + 8] = 3;
    GroupMemoryBarrierWithGroupSync();
    barrier_out[id.x + 12] = 4;
    DeviceMemoryBarrierWithGroupSync();
    barrier_out[id.x + 16] = 5;
    AllMemoryBarrierWithGroupSync();
    barrier_out[id.x + 20] = barrier_shared[3 - id.x];
}

// Atomic operations that only read or only write, which dxbc-spirv's synchronisation pass makes
// plain atomic loads and stores: adding 0 and or-ing 0 with the result kept (on a view and on group
// shared memory), and-ing 0 and exchanging with the result unused.
RWStructuredBuffer<uint> forms_words : register(u0);
RWStructuredBuffer<uint> forms_out : register(u1);
groupshared uint forms_shared;
[numthreads(1, 1, 1)]
void cs_atomic_forms() {
    uint added, ored, shared_added, unused;
    forms_shared = forms_words[4];
    GroupMemoryBarrierWithGroupSync();
    InterlockedAdd(forms_words[0], 0, added);
    InterlockedOr(forms_words[1], 0, ored);
    InterlockedAnd(forms_words[2], 0);
    InterlockedExchange(forms_words[3], 77, unused);
    InterlockedAdd(forms_shared, 0, shared_added);
    forms_out[0] = added;
    forms_out[1] = ored;
    forms_out[2] = shared_added;
}

// A minimum of a typed view of unsigned words: vkd3d-compiler takes its signedness from the memory
// (`atomic_umin`), fxc from the value (`atomic_imin`); the test makes the program fxc's.
RWBuffer<uint> typed_words : register(u0);
[numthreads(1, 1, 1)]
void cs_typed_signed_min(uint3 id : SV_DispatchThreadID) {
    InterlockedMin(typed_words[id.x], asint(typed_words[1]));
}

// Atomic operations that only read or only write a typed view taking atomics through a buffer of its
// texels: an addition of 0 whose old value is used and an exchange whose old value is not.
RWTexture2D<uint> through_forms : register(u0);
[numthreads(1, 1, 1)]
void cs_through_forms(uint3 id : SV_DispatchThreadID) {
    uint added, unused;
    InterlockedAdd(through_forms[uint2(0, 0)], 0, added);
    InterlockedExchange(through_forms[uint2(1, 0)], 77, unused);
    through_forms[uint2(0, 1)] = added + 1;
}

// The minimum and maximum of a typed view of signed texels and of one of unsigned texels, each by
// texel (1, 1): vkd3d-compiler takes each operation's signedness from the view.
RWTexture2D<int> through_signed_extremes : register(u0);
[numthreads(1, 1, 1)]
void cs_through_signed_extremes(uint3 id : SV_DispatchThreadID) {
    int v = through_signed_extremes[uint2(1, 1)];
    InterlockedMin(through_signed_extremes[uint2(0, 0)], v);
    InterlockedMax(through_signed_extremes[uint2(1, 0)], v);
}
RWTexture2D<uint> through_unsigned_extremes : register(u0);
[numthreads(1, 1, 1)]
void cs_through_unsigned_extremes(uint3 id : SV_DispatchThreadID) {
    uint v = through_unsigned_extremes[uint2(1, 1)];
    InterlockedMin(through_unsigned_extremes[uint2(0, 0)], v);
    InterlockedMax(through_unsigned_extremes[uint2(1, 0)], v);
}

// A raw buffer read through a shader resource view, one written through an unordered access view and a
// structured one only read through another.
ByteAddressBuffer access_read : register(t0);
RWByteAddressBuffer access_written : register(u0);
RWStructuredBuffer<uint> access_only_read : register(u1);
[numthreads(1, 1, 1)]
void cs_buffer_access(uint3 id : SV_DispatchThreadID) {
    access_written.Store(0, access_read.Load(0) + access_only_read[0]);
}

// Atomic operations on a typed view taking atomics through a buffer of its texels whose old values are
// used: an addition and a compare-exchange, each old value stored to another texel.
RWTexture2D<uint> through_old_values : register(u0);
[numthreads(1, 1, 1)]
void cs_through_old_values(uint3 id : SV_DispatchThreadID) {
    uint added, exchanged;
    InterlockedAdd(through_old_values[uint2(0, 0)], 5, added);
    through_old_values[uint2(0, 1)] = added + 1;
    InterlockedCompareExchange(through_old_values[uint2(1, 0)], 20, 99, exchanged);
    through_old_values[uint2(1, 1)] = exchanged + 2;
}

// An atomic read (an addition of 0 whose old value is used) of a typed view's texel other than its first,
// stored to the first.
RWTexture2D<uint> through_read_elsewhere : register(u0);
[numthreads(1, 1, 1)]
void cs_through_read_elsewhere(uint3 id : SV_DispatchThreadID) {
    uint read;
    InterlockedAdd(through_read_elsewhere[uint2(1, 1)], 0, read);
    through_read_elsewhere[uint2(0, 0)] = read;
}

// Storage images only read, only written, and read and written.
RWTexture2D<float> image_read : register(u0);
RWTexture2D<float> image_written : register(u1);
RWTexture2D<float> image_both : register(u2);
[numthreads(1, 1, 1)]
void cs_image_access(uint3 id : SV_DispatchThreadID) {
    image_written[uint2(0, 0)] = image_read[uint2(0, 0)] + image_both[uint2(0, 0)];
    image_both[uint2(1, 1)] = 1.0;
}

// Stores into a typed view, eight invocations each into its own element, which a view of 16-bit
// elements packs two to a word.
RWBuffer<uint> narrow_words : register(u0);
[numthreads(8, 1, 1)]
void cs_narrow_stores(uint3 id : SV_DispatchThreadID) {
    narrow_words[id.x] = id.x + 100;
}

// A typed storage view only read (u0), copied out through a structured one (u1).
RWBuffer<uint> read_narrow : register(u0);
RWStructuredBuffer<uint> read_out : register(u1);
[numthreads(4, 1, 1)]
void cs_read_narrow(uint3 id : SV_DispatchThreadID) {
    read_out[id.x] = read_narrow[id.x];
}

// An atomic addition, a read and a store on layer 1 of a 2D array storage texture read through a buffer of its
// texels: the addition's old value plus the read texel is stored to a third texel.
RWTexture2DArray<uint> through_layers : register(u0);
[numthreads(1, 1, 1)]
void cs_through_layers(uint3 id : SV_DispatchThreadID) {
    uint old;
    InterlockedAdd(through_layers[uint3(1, 0, 1)], 5, old);
    through_layers[uint3(0, 1, 1)] = old + through_layers[uint3(1, 1, 1)];
}

// The same on depth slice 1 of a 3D storage texture.
RWTexture3D<uint> through_volume : register(u0);
[numthreads(1, 1, 1)]
void cs_through_volume(uint3 id : SV_DispatchThreadID) {
    uint old;
    InterlockedAdd(through_volume[uint3(1, 0, 1)], 5, old);
    through_volume[uint3(0, 1, 1)] = old + through_volume[uint3(1, 1, 1)];
}

// Group shared structures of a word and a float2, the float2 written whole and one component of it written
// and read alone.
struct SharedVector { uint a; float2 b; };
groupshared SharedVector shared_vectors[2];
RWStructuredBuffer<uint> vector_out : register(u0);
[numthreads(1, 1, 1)]
void cs_struct_vector(uint3 id : SV_DispatchThreadID) {
    shared_vectors[id.x].a = vector_out[0];
    shared_vectors[id.x].b = float2(asfloat(vector_out[1]), asfloat(vector_out[2]));
    GroupMemoryBarrierWithGroupSync();
    shared_vectors[vector_out[0] & 1].b.y = 7.0;
    GroupMemoryBarrierWithGroupSync();
    vector_out[3] = shared_vectors[0].a + uint(shared_vectors[0].b.x) + uint(shared_vectors[0].b.y) * 100;
}

// A texture compared against, so read as a depth texture, also sampled plainly with a bias, with gradients, at a
// level between two whole ones, at whole levels and at a negative one.
Texture2D<float> shadow : register(t0);
SamplerState shadow_plain : register(s0);
SamplerComparisonState shadow_compare : register(s1);
float4 ps_depth_bias(float4 p : SV_Position) : SV_Target {
    return shadow.SampleCmp(shadow_compare, p.xy, 0.5) + shadow.SampleBias(shadow_plain, p.xy, 1.0);
}
float4 ps_depth_gradient(float4 p : SV_Position) : SV_Target {
    return shadow.SampleCmp(shadow_compare, p.xy, 0.5) + shadow.SampleGrad(shadow_plain, p.xy, float2(1, 0), float2(0, 1));
}
float4 ps_depth_half_level(float4 p : SV_Position) : SV_Target {
    return shadow.SampleCmp(shadow_compare, p.xy, 0.5) + shadow.SampleLevel(shadow_plain, p.xy, 0.5);
}
float4 ps_depth_whole_level(float4 p : SV_Position) : SV_Target {
    return shadow.SampleCmp(shadow_compare, p.xy, 0.5) + shadow.SampleLevel(shadow_plain, p.xy, 1.0);
}
float4 ps_depth_zero_level(float4 p : SV_Position) : SV_Target {
    return shadow.SampleCmp(shadow_compare, p.xy, 0.5) + shadow.SampleLevel(shadow_plain, p.xy, 0.0);
}
float4 ps_depth_negative_level(float4 p : SV_Position) : SV_Target {
    return shadow.SampleCmp(shadow_compare, p.xy, 0.5) + shadow.SampleLevel(shadow_plain, p.xy, -1.0);
}

// Four words of a raw buffer read at once, and the first of them read again apart; and one of four rows of a
// constant buffer chosen by comparing an index with each of theirs.
ByteAddressBuffer overlapped : register(t0);
cbuffer Rows : register(b0) { float4 row0; float4 row1; float4 row2; float4 row3; };
RWStructuredBuffer<uint4> overlapped_out : register(u0);
[numthreads(1, 1, 1)]
void cs_overlapping_loads(uint3 id : SV_DispatchThreadID) {
    overlapped_out[0] = overlapped.Load4(id.x * 16);
    overlapped_out[1] = uint4(overlapped.Load(id.x * 16), 0, 0, 1);
}
[numthreads(1, 1, 1)]
void cs_chosen_rows(uint3 id : SV_DispatchThreadID) {
    float4 v = row0;
    if (id.x == 1) { v = row1; }
    if (id.x == 2) { v = row2; }
    if (id.x == 3) { v = row3; }
    overlapped_out[0] = asuint(v);
}
