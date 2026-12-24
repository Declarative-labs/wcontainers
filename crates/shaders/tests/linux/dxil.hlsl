// Programs whose DXIL is built on Linux (compile.sh beside this file): each reaches one rule of the
// conversion that the programs of tests/own, built on Windows, leave undecided (tests/variants.rs,
// tests/geometry.rs, tests/typed_compute.rs). Kept apart from tests/own, whose corpus test also
// writes each as GLSL ES and records the verdict: these programs' outcomes are stated in their tests.

struct Plain { float4 pos : SV_Position; float2 uv : TEXCOORD; };

// The position read at its sample: no centroid to move it to, whatever the targets' sample count.
float4 ps_sample_position(sample float4 p : SV_Position) : SV_Target { return p; }

// A 16-bit float converted to an integer, which the conversion refuses by name.
#ifdef SIXTEEN
int4 ps_half_to_int(float4 p : SV_Position, half h : HALF) : SV_Target { return int4((int)h, (int)p.x, 0, 0); }
#endif

// A load with its residency status, which naga's reader does not take.
Texture2D tiled : register(t0);
float4 ps_sparse_load(float4 p : SV_Position) : SV_Target {
    uint status;
    float4 v = tiled.Load(int3(p.xy, 0), int2(0, 0), status);
    return CheckAccessFullyMapped(status) ? v : float4(0, 0, 0, 0);
}

// Two constant buffers, a component of the second's vector picked at run time, which dxc reads
// through a view of that buffer as scalars.
cbuffer First : register(b0) { float4 first; };
cbuffer Second : register(b1) { float4 second; };
float4 ps_component_of_second(float4 p : SV_Position) : SV_Target { return first + second[uint(p.x) & 3]; }

// Two textures through one sampler and one texture through two; textures of three shapes.
Texture2D ta : register(t0);
Texture2D tb : register(t1);
Texture3D tc : register(t2);
Texture2DArray td : register(t4);
SamplerState sa : register(s0);
SamplerState sb : register(s1);
float4 ps_pairs(Plain i) : SV_Target {
    return ta.Sample(sa, i.uv) + tb.Sample(sa, i.uv) + ta.Sample(sb, i.uv);
}
float4 ps_shapes(Plain i) : SV_Target {
    return ta.Sample(sa, i.uv) + tc.Sample(sa, i.uv.xyx) + td.Sample(sa, i.uv.xyx) + tb.Sample(sa, i.uv);
}

// Target 0 a float and target 1 an unsigned integer; target 0 and the depth.
struct FloatAndUint { float4 colour : SV_Target0; uint4 code : SV_Target1; };
FloatAndUint ps_float_and_uint(Plain i) {
    FloatAndUint o;
    o.colour = float4(i.uv, 0.0, 1.0);
    o.code = uint4(i.pos.xy, 1, 2);
    return o;
}
struct ColourAndDepth { float4 colour : SV_Target0; float depth : SV_Depth; };
ColourAndDepth ps_colour_and_depth(Plain i) {
    ColourAndDepth o;
    o.colour = float4(i.uv, 0.0, 1.0);
    o.depth = i.uv.x;
    return o;
}

// Vertex programs writing clip or cull distances alone (two, or one), and geometry programs reading
// two of either alone.
struct Drawn { float4 pos : SV_Position; };
struct ClipTwo { float4 pos : SV_Position; float2 clip : SV_ClipDistance0; };
struct CullTwo { float4 pos : SV_Position; float2 cull : SV_CullDistance0; };
struct ClipOne { float4 pos : SV_Position; float clip : SV_ClipDistance0; };
struct CullOne { float4 pos : SV_Position; float cull : SV_CullDistance0; };
ClipTwo vs_clip_two(uint v : SV_VertexID) { ClipTwo o; o.pos = float4(v, 0, 0, 1); o.clip = float2(v, 1); return o; }
CullTwo vs_cull_two(uint v : SV_VertexID) { CullTwo o; o.pos = float4(v, 0, 0, 1); o.cull = float2(v, 1); return o; }
ClipOne vs_clip_one(uint v : SV_VertexID) { ClipOne o; o.pos = float4(v, 0, 0, 1); o.clip = v; return o; }
CullOne vs_cull_one(uint v : SV_VertexID) { CullOne o; o.pos = float4(v, 0, 0, 1); o.cull = v; return o; }
[maxvertexcount(3)]
void gs_clip_two(triangle ClipTwo t[3], inout TriangleStream<Drawn> s) {
    for (uint i = 0; i < 3; i++) { Drawn d; d.pos = t[i].pos + t[i].clip.xyxy; s.Append(d); }
}
[maxvertexcount(3)]
void gs_cull_two(triangle CullTwo t[3], inout TriangleStream<Drawn> s) {
    for (uint i = 0; i < 3; i++) { Drawn d; d.pos = t[i].pos + t[i].cull.xyxy; s.Append(d); }
}

// A geometry program writing two streams, the second with a clip distance and the layer.
struct Second { float4 pos : SV_Position; float clip : SV_ClipDistance0; uint layer : SV_RenderTargetArrayIndex; };
[maxvertexcount(2)]
void gs_two_streams(point Drawn p[1], inout PointStream<Drawn> s0, inout PointStream<Second> s1) {
    Drawn d; d.pos = p[0].pos; s0.Append(d);
    Second e; e.pos = p[0].pos; e.clip = 1; e.layer = 1; s1.Append(e);
}

// A geometry program writing two streams, each its own position, the second also a clip and a cull
// distance, the layer and the viewport, which only the drawn stream's (the first's) reach the
// rasteriser.
struct Apart {
    float4 pos : SV_Position; float clip : SV_ClipDistance0; float cull : SV_CullDistance0;
    uint layer : SV_RenderTargetArrayIndex; uint viewport : SV_ViewportArrayIndex;
};
[maxvertexcount(2)]
void gs_streams_apart(point Drawn p[1], inout PointStream<Drawn> s0, inout PointStream<Apart> s1) {
    Drawn d; d.pos = p[0].pos; s0.Append(d);
    Apart e; e.pos = p[0].pos * 2; e.clip = 1; e.cull = 1; e.layer = 1; e.viewport = 1; s1.Append(e);
}

// A geometry program writing every built-in a stream may hold on both of its streams, and a value of
// its own, each stream its own values: the position, a clip and a cull distance, the layer, the
// viewport, the primitive's number and texture coordinates.
struct Every {
    float4 pos : SV_Position; float clip : SV_ClipDistance0; float cull : SV_CullDistance0;
    uint layer : SV_RenderTargetArrayIndex; uint viewport : SV_ViewportArrayIndex; uint prim : SV_PrimitiveID;
    float4 uv : TEXCOORD0;
};
[maxvertexcount(2)]
void gs_both_streams(point Drawn p[1], uint id : SV_PrimitiveID, inout PointStream<Every> s0,
    inout PointStream<Every> s1) {
    Every a; a.pos = p[0].pos; a.clip = 1; a.cull = 2; a.layer = 3; a.viewport = 4; a.prim = id;
    a.uv = float4(11, 12, 13, 14); s0.Append(a);
    Every b; b.pos = p[0].pos * 2; b.clip = 5; b.cull = 6; b.layer = 7; b.viewport = 8; b.prim = id + 10;
    b.uv = float4(21, 22, 23, 24); s1.Append(b);
}

// A geometry program writing the viewport and no layer: the vertex's position and viewport 5.
struct ViewportOnly { float4 pos : SV_Position; uint viewport : SV_ViewportArrayIndex; };
[maxvertexcount(1)]
void gs_viewport_only(point Drawn p[1], inout PointStream<ViewportOnly> s) {
    ViewportOnly o; o.pos = p[0].pos; o.viewport = 5; s.Append(o);
}

// A geometry program writing a clip distance on its first stream, and a cull distance and the
// primitive's number on its second.
struct Clipped { float4 pos : SV_Position; float clip : SV_ClipDistance0; };
struct Culled { float4 pos : SV_Position; float cull : SV_CullDistance0; uint prim : SV_PrimitiveID; };
[maxvertexcount(2)]
void gs_clip_cull_apart(point Drawn p[1], uint id : SV_PrimitiveID, inout PointStream<Clipped> s0,
    inout PointStream<Culled> s1) {
    Clipped a; a.pos = p[0].pos; a.clip = 1; s0.Append(a);
    Culled b; b.pos = p[0].pos * 2; b.cull = 2; b.prim = id + 10; s1.Append(b);
}

// The position read at the centroid after another system value; the position read plainly beside
// texture coordinates read at the centroid.
float4 ps_front_then_centroid(bool front : SV_IsFrontFace, centroid float4 p : SV_Position) : SV_Target {
    return front ? p : -p;
}
float4 ps_centroid_uv(float4 p : SV_Position, centroid float2 uv : TEXCOORD) : SV_Target {
    return p + uv.xyxy;
}

// A vertex program choosing the viewport, which WebGPU lacks.
struct ViewportOut { float4 pos : SV_Position; uint viewport : SV_ViewportArrayIndex; };
ViewportOut vs_viewport(uint v : SV_VertexID) { ViewportOut o; o.pos = float4(v, 0, 0, 1); o.viewport = v & 1; return o; }

// A signed image's maximum.
RWTexture2D<int> signed_counts : register(u0);
[numthreads(1, 1, 1)]
void cs_signed_texel_max(uint3 id : SV_DispatchThreadID) {
    InterlockedMax(signed_counts[id.xy], -1);
}

// Atomic operations on typed buffers: on two unsigned buffers and a signed one, adds with and
// without their result, an exchange, a compare-exchange, a maximum, a minimum and an or, each
// invocation on its own elements; the values returned are kept.
RWBuffer<uint> words : register(u0);
RWBuffer<uint> others : register(u1);
RWBuffer<int> signs : register(u2);
RWStructuredBuffer<uint4> returned : register(u3);
[numthreads(16, 1, 1)]
void cs_buffer_atomics(uint3 id : SV_DispatchThreadID) {
    uint i = id.x, a, b, c, d;
    int s;
    InterlockedAdd(words[i], 1);
    InterlockedAdd(words[i + 16], 2, a);
    InterlockedExchange(words[i + 32], i + 5, b);
    InterlockedCompareExchange(words[i + 48], (i & 1) ? (i + 48) * 7 : 0, i + 9, c);
    InterlockedAdd(others[i], 3);
    InterlockedMax(words[i + 64], 460);
    InterlockedAdd(signs[i], -2, s);
    InterlockedMin(signs[i + 16], 4);
    InterlockedMax(others[i + 16], i);
    InterlockedOr(words[i + 80], 1u << i, d);
    returned[i] = uint4(a, b, c, uint(s) + d);
}

// Stores into a typed buffer in either branch of an if: at two places of one value, and of two
// values at one place.
RWBuffer<uint> stored : register(u0);
[numthreads(16, 1, 1)]
void cs_branch_stores(uint3 id : SV_DispatchThreadID) {
    uint i = id.x, v = i * 3 + 1, w = i * 5 + 2;
    [branch] if (i & 1) {
        stored[i] = v;
    } else {
        stored[i + 16] = v;
    }
    [branch] if (i & 2) {
        stored[i + 32] = v;
    } else {
        stored[i + 32] = w;
    }
}

// A typed buffer beside an array of storage textures, at one register of two spaces and at two
// registers of one space.
RWBuffer<float4> texels : register(u0);
RWTexture2D<float4> images[2] : register(u1);
RWTexture2D<float4> spaced[2] : register(u0, space1);
[numthreads(1, 1, 1)]
void cs_texels_and_images(uint3 id : SV_DispatchThreadID) {
    texels[id.x] = images[id.z & 1][id.xy] + spaced[id.y & 1][id.xy];
    images[(id.z + 1) & 1][id.xy] = texels[id.y];
    spaced[(id.y + 1) & 1][id.xy] = texels[id.z];
}

// Atomic operations on storage textures (read through their texel buffers), and a structured buffer
// beside them.
RWTexture2D<uint> marks : register(u0);
RWTexture2D<uint> other_marks : register(u1);
RWTexture2D<int> signed_marks : register(u2);
RWStructuredBuffer<uint4> seen : register(u3);
[numthreads(4, 4, 1)]
void cs_texture_atomics(uint3 id : SV_DispatchThreadID) {
    uint a, b, c;
    int s;
    InterlockedAdd(marks[id.xy], 1);
    InterlockedAdd(marks[id.yx], 2, a);
    InterlockedExchange(marks[id.xy + 4], 5, b);
    InterlockedCompareExchange(marks[id.xy + 8], 0, 7, c);
    InterlockedAdd(other_marks[id.xy], 3);
    InterlockedMax(marks[id.xy], 9);
    InterlockedAdd(signed_marks[id.xy], 1, s);
    seen[id.x + 4 * id.y] = uint4(a, b, c, uint(s));
}

// A domain program of a patch of none reading its tessellation factors.
struct NoneFactors { float edges[3] : SV_TessFactor; float inside : SV_InsideTessFactor; };
[domain("tri")]
float4 ds_factors_none(NoneFactors f, float3 uvw : SV_DomainLocation) : SV_Position {
    return float4(uvw * f.edges[1], f.inside);
}

// A domain program writing one cull distance, and a vertex program writing two clip distances and
// one cull distance.
struct DomainCullOne { float4 pos : SV_Position; float cull : SV_CullDistance0; };
[domain("tri")]
DomainCullOne ds_cull_one(NoneFactors f, float3 uvw : SV_DomainLocation) {
    DomainCullOne o; o.pos = float4(uvw, 1); o.cull = uvw.x - 0.5; return o;
}
struct ClipTwoCullOne { float4 pos : SV_Position; float2 clip : SV_ClipDistance0; float cull : SV_CullDistance0; };
ClipTwoCullOne vs_clip_two_cull_one(uint v : SV_VertexID) {
    ClipTwoCullOne o; o.pos = float4(v, 0, 0, 1); o.clip = float2(v, 2); o.cull = 3; return o;
}

// An array of 1D storage textures beside a typed buffer, which the reader also takes as a 1D image.
RWBuffer<float4> line_texels : register(u0);
RWTexture1D<float4> lines[2] : register(u1);
[numthreads(1, 1, 1)]
void cs_line_arrays(uint3 id : SV_DispatchThreadID) {
    line_texels[id.x] = lines[id.y & 1][id.x];
}

// A 1D storage texture and a 2D one stored by one program, the 1D one at a value dxc folds to an
// infinity, which takes a function of its own.
RWTexture1D<float4> line_out : register(u0);
RWTexture2D<float4> plane_out : register(u1);
[numthreads(1, 1, 1)]
void cs_line_store(uint3 id : SV_DispatchThreadID) {
    line_out[id.x] = asfloat(0x7f800000u);
    plane_out[id.xy] = float4(id.x, id.y, 0, 1);
}

// Structured buffers dxil-spirv declares in two views each (words, and vectors of four words), read
// and written whole and by one component.
RWStructuredBuffer<float4> doubled : register(u0);
RWStructuredBuffer<float4> halves : register(u1);
[numthreads(4, 1, 1)]
void cs_vector_views(uint3 id : SV_DispatchThreadID) {
    uint i = id.x;
    doubled[i] = halves[i] * 2;
    doubled[i + 4].z = halves[i + 1].w;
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

// The same gathers from an element of a texture array picked by a constant: the route knows the
// gather's image only once the array is split into its elements.
Texture2D<float> gathered_pair[2] : register(t1);
[numthreads(6, 1, 1)]
void cs_gather_offsets_of_element(uint3 id : SV_DispatchThreadID) {
    gathered_out[id.x] = gathered_pair[1].GatherRed(gather_point, float2(0.5, 0.5), int2(gather_x[id.x], 0));
}

// Pixel programs whose one side effect or discard lies in one kind of control flow: what the DXIL
// route reports a pixel program asks of the pipeline beyond its code (StageExtras::Pixel).
RWStructuredBuffer<uint> pixel_marks : register(u0);
RWTexture2D<float4> pixel_image : register(u0);
RWByteAddressBuffer pixel_counter : register(u0);
float4 ps_plain(float4 pos : SV_Position) : SV_Target {
    return pos;
}
float4 ps_store_in_branch(float4 pos : SV_Position) : SV_Target {
    [branch] if (pos.x > 2.0) {
        pixel_marks[uint(pos.y)] = 1;
    }
    return float4(1, 0, 0, 1);
}
float4 ps_discard_in_loop(float4 pos : SV_Position, nointerpolation uint n : COUNT) : SV_Target {
    [loop] for (uint i = 0; i < n; i++) {
        [branch] if (pos.x < float(i)) {
            discard;
        }
    }
    return float4(1, 0, 0, 1);
}
float4 ps_image_in_switch(float4 pos : SV_Position) : SV_Target {
    [forcecase] switch (uint(pos.x)) {
        case 1:
            pixel_image[uint2(0, 0)] = float4(1, 0, 0, 1);
            break;
        case 2:
            pixel_image[uint2(1, 0)] = float4(0, 1, 0, 1);
            break;
        default:
            break;
    }
    return float4(1, 0, 0, 1);
}
float4 ps_atomic(float4 pos : SV_Position) : SV_Target {
    pixel_counter.InterlockedAdd(0, 1);
    return float4(1, 0, 0, 1);
}
RWTexture2D<uint> pixel_texel_marks : register(u0);
float4 ps_texel_atomic(float4 pos : SV_Position) : SV_Target {
    InterlockedAdd(pixel_texel_marks[uint2(pos.xy)], 1);
    return float4(1, 0, 0, 1);
}

// Pixel programs run once per sample: one reads the sample's number, one an input at each sample.
float4 ps_sample_index(float4 pos : SV_Position, uint s : SV_SampleIndex) : SV_Target {
    return pos + s;
}
float4 ps_sample_input(float4 pos : SV_Position, sample float2 uv : TEXCOORD) : SV_Target {
    return pos + uv.xyxy;
}

// What the DXIL route refuses by name: a constant buffer's component picked at run time, and a
// constant that is not finite.
cbuffer picked : register(b0) {
    float4 picked_values[2];
};
RWStructuredBuffer<float> picked_out : register(u0);
[numthreads(8, 1, 1)]
void cs_constant_component(uint3 id : SV_DispatchThreadID) {
    picked_out[id.x] = picked_values[id.x / 4][id.x % 4];
}
float4 ps_infinity(float4 pos : SV_Position) : SV_Target {
    return float4(pos.x > 1.0 ? asfloat(0x7f800000u) : 0.0, 0, 0, 1);
}

// Float to integer conversions, by Direct3D's rule (NaN 0, the integer's limits at and past them),
// of values read at run time; and a comparison with an infinite constant, which the route makes at
// run time in a function of its own, so the conversions lie in an entry point after a function.
RWStructuredBuffer<int> ftoi_out : register(u0);
RWStructuredBuffer<uint> ftou_out : register(u1);
RWStructuredBuffer<float> ftoi_in : register(u2);
RWStructuredBuffer<uint> finite_out : register(u3);
[numthreads(10, 1, 1)]
void cs_float_to_int(uint3 id : SV_DispatchThreadID) {
    float x = ftoi_in[id.x];
    ftoi_out[id.x] = int(x);
    ftou_out[id.x] = uint(x);
    finite_out[id.x] = abs(x) < asfloat(0x7f800000u) ? 1 : 0;
}

// Stage values of every interpolation mode and of the built-ins a pixel program reads, and a vertex
// program's outputs in a struct beside the instance it reads: what the DXIL route reflects of each.
float4 ps_modes(float4 pos : SV_Position, nointerpolation float4 flat_value : FLAT,
                noperspective centroid float4 lc : LC, noperspective sample float4 ls : LS,
                noperspective float4 l : L, centroid float4 pc : PC, sample float4 ps : PS,
                float4 p : P, nointerpolation int4 si : SI, nointerpolation uint4 ui : UI,
                uint prim : SV_PrimitiveID, bool front : SV_IsFrontFace,
                uint coverage : SV_Coverage) : SV_Target {
    return pos + flat_value + lc + ls + l + pc + ps + p + float4(si) + float4(ui) + prim
        + (front ? 1.0 : 0.0) + coverage;
}
struct Modes { float4 pos : SV_Position; noperspective float2 uv : TEXCOORD; float extra : EXTRA; nointerpolation uint id : ID; };
Modes vs_modes(float4 p : POSITION, uint instance : SV_InstanceID) {
    Modes o;
    o.pos = p;
    o.uv = p.xy;
    o.extra = p.z;
    o.id = instance;
    return o;
}

// A pixel program reading the clip distances, which come only from the linked values.
float4 ps_clip_read(float4 pos : SV_Position, float2 clip : SV_ClipDistance0) : SV_Target {
    return pos + clip.xyxy;
}

// Sixteen samplers, as many as a stage's sampler slots, then seventeen: each is used, so dxc keeps it.
Texture2D<float4> sampled : register(t0);
SamplerState sm0 : register(s0); SamplerState sm1 : register(s1); SamplerState sm2 : register(s2);
SamplerState sm3 : register(s3); SamplerState sm4 : register(s4); SamplerState sm5 : register(s5);
SamplerState sm6 : register(s6); SamplerState sm7 : register(s7); SamplerState sm8 : register(s8);
SamplerState sm9 : register(s9); SamplerState sm10 : register(s10); SamplerState sm11 : register(s11);
SamplerState sm12 : register(s12); SamplerState sm13 : register(s13); SamplerState sm14 : register(s14);
SamplerState sm15 : register(s15); SamplerState sm16 : register(s16);
float4 sixteen(float2 uv) {
    return sampled.Sample(sm0, uv) + sampled.Sample(sm1, uv) + sampled.Sample(sm2, uv)
        + sampled.Sample(sm3, uv) + sampled.Sample(sm4, uv) + sampled.Sample(sm5, uv)
        + sampled.Sample(sm6, uv) + sampled.Sample(sm7, uv) + sampled.Sample(sm8, uv)
        + sampled.Sample(sm9, uv) + sampled.Sample(sm10, uv) + sampled.Sample(sm11, uv)
        + sampled.Sample(sm12, uv) + sampled.Sample(sm13, uv) + sampled.Sample(sm14, uv)
        + sampled.Sample(sm15, uv);
}
float4 ps_sixteen_samplers(float4 p : SV_Position) : SV_Target { return sixteen(p.xy); }
float4 ps_seventeen_samplers(float4 p : SV_Position) : SV_Target {
    return sixteen(p.xy) + sampled.Sample(sm16, p.xy);
}

// Constant buffers read as storage: two beside a storage buffer and a texture, and one past 64 storage
// buffers, as many as a stage's storage slots.
cbuffer Moved : register(b0) { float4 moved_value; };
cbuffer AlsoMoved : register(b1) { float4 also_moved_value; };
RWByteAddressBuffer moved_into : register(u0);
Texture2D<float4> beside : register(t0);
[numthreads(1, 1, 1)]
void cs_constants_beside_views(uint3 id : SV_DispatchThreadID) {
    moved_into.Store4(0, asuint(moved_value + also_moved_value + beside.Load(int3(id.xy, 0))));
}
RWByteAddressBuffer full0 : register(u0); RWByteAddressBuffer full1 : register(u1);
RWByteAddressBuffer full2 : register(u2); RWByteAddressBuffer full3 : register(u3);
RWByteAddressBuffer full4 : register(u4); RWByteAddressBuffer full5 : register(u5);
RWByteAddressBuffer full6 : register(u6); RWByteAddressBuffer full7 : register(u7);
RWByteAddressBuffer full8 : register(u8); RWByteAddressBuffer full9 : register(u9);
RWByteAddressBuffer full10 : register(u10); RWByteAddressBuffer full11 : register(u11);
RWByteAddressBuffer full12 : register(u12); RWByteAddressBuffer full13 : register(u13);
RWByteAddressBuffer full14 : register(u14); RWByteAddressBuffer full15 : register(u15);
RWByteAddressBuffer full16 : register(u16); RWByteAddressBuffer full17 : register(u17);
RWByteAddressBuffer full18 : register(u18); RWByteAddressBuffer full19 : register(u19);
RWByteAddressBuffer full20 : register(u20); RWByteAddressBuffer full21 : register(u21);
RWByteAddressBuffer full22 : register(u22); RWByteAddressBuffer full23 : register(u23);
RWByteAddressBuffer full24 : register(u24); RWByteAddressBuffer full25 : register(u25);
RWByteAddressBuffer full26 : register(u26); RWByteAddressBuffer full27 : register(u27);
RWByteAddressBuffer full28 : register(u28); RWByteAddressBuffer full29 : register(u29);
RWByteAddressBuffer full30 : register(u30); RWByteAddressBuffer full31 : register(u31);
RWByteAddressBuffer full32 : register(u32); RWByteAddressBuffer full33 : register(u33);
RWByteAddressBuffer full34 : register(u34); RWByteAddressBuffer full35 : register(u35);
RWByteAddressBuffer full36 : register(u36); RWByteAddressBuffer full37 : register(u37);
RWByteAddressBuffer full38 : register(u38); RWByteAddressBuffer full39 : register(u39);
RWByteAddressBuffer full40 : register(u40); RWByteAddressBuffer full41 : register(u41);
RWByteAddressBuffer full42 : register(u42); RWByteAddressBuffer full43 : register(u43);
RWByteAddressBuffer full44 : register(u44); RWByteAddressBuffer full45 : register(u45);
RWByteAddressBuffer full46 : register(u46); RWByteAddressBuffer full47 : register(u47);
RWByteAddressBuffer full48 : register(u48); RWByteAddressBuffer full49 : register(u49);
RWByteAddressBuffer full50 : register(u50); RWByteAddressBuffer full51 : register(u51);
RWByteAddressBuffer full52 : register(u52); RWByteAddressBuffer full53 : register(u53);
RWByteAddressBuffer full54 : register(u54); RWByteAddressBuffer full55 : register(u55);
RWByteAddressBuffer full56 : register(u56); RWByteAddressBuffer full57 : register(u57);
RWByteAddressBuffer full58 : register(u58); RWByteAddressBuffer full59 : register(u59);
RWByteAddressBuffer full60 : register(u60); RWByteAddressBuffer full61 : register(u61);
RWByteAddressBuffer full62 : register(u62); RWByteAddressBuffer full63 : register(u63);
cbuffer Past : register(b0) { uint past_value; };
[numthreads(1, 1, 1)]
void cs_constants_past_storage(uint3 id : SV_DispatchThreadID) {
    full0.Store(0, past_value + 0); full1.Store(0, past_value + 1); full2.Store(0, past_value + 2); full3.Store(0, past_value + 3);
    full4.Store(0, past_value + 4); full5.Store(0, past_value + 5); full6.Store(0, past_value + 6); full7.Store(0, past_value + 7);
    full8.Store(0, past_value + 8); full9.Store(0, past_value + 9); full10.Store(0, past_value + 10); full11.Store(0, past_value + 11);
    full12.Store(0, past_value + 12); full13.Store(0, past_value + 13); full14.Store(0, past_value + 14); full15.Store(0, past_value + 15);
    full16.Store(0, past_value + 16); full17.Store(0, past_value + 17); full18.Store(0, past_value + 18); full19.Store(0, past_value + 19);
    full20.Store(0, past_value + 20); full21.Store(0, past_value + 21); full22.Store(0, past_value + 22); full23.Store(0, past_value + 23);
    full24.Store(0, past_value + 24); full25.Store(0, past_value + 25); full26.Store(0, past_value + 26); full27.Store(0, past_value + 27);
    full28.Store(0, past_value + 28); full29.Store(0, past_value + 29); full30.Store(0, past_value + 30); full31.Store(0, past_value + 31);
    full32.Store(0, past_value + 32); full33.Store(0, past_value + 33); full34.Store(0, past_value + 34); full35.Store(0, past_value + 35);
    full36.Store(0, past_value + 36); full37.Store(0, past_value + 37); full38.Store(0, past_value + 38); full39.Store(0, past_value + 39);
    full40.Store(0, past_value + 40); full41.Store(0, past_value + 41); full42.Store(0, past_value + 42); full43.Store(0, past_value + 43);
    full44.Store(0, past_value + 44); full45.Store(0, past_value + 45); full46.Store(0, past_value + 46); full47.Store(0, past_value + 47);
    full48.Store(0, past_value + 48); full49.Store(0, past_value + 49); full50.Store(0, past_value + 50); full51.Store(0, past_value + 51);
    full52.Store(0, past_value + 52); full53.Store(0, past_value + 53); full54.Store(0, past_value + 54); full55.Store(0, past_value + 55);
    full56.Store(0, past_value + 56); full57.Store(0, past_value + 57); full58.Store(0, past_value + 58); full59.Store(0, past_value + 59);
    full60.Store(0, past_value + 60); full61.Store(0, past_value + 61); full62.Store(0, past_value + 62); full63.Store(0, past_value + 63);
}

// A typed buffer only read and one only written, eight invocations each on its own element.
RWBuffer<uint> placed_read : register(u0);
RWBuffer<uint> placed_written : register(u1);
[numthreads(8, 1, 1)]
void cs_placed_views(uint3 id : SV_DispatchThreadID) {
    placed_written[id.x] = placed_read[id.x] + 100;
}

// A typed buffer read through a shader resource view, eight invocations each on its own element.
Buffer<uint> placed_texels : register(t0);
RWStructuredBuffer<uint> placed_out : register(u1);
[numthreads(8, 1, 1)]
void cs_placed_texels(uint3 id : SV_DispatchThreadID) {
    placed_out[id.x] = placed_texels[id.x] + 100;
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

// A texture compared against, so read as a depth texture, also sampled plainly with a bias, with gradients, at a
// level between two whole ones, at whole levels and at a negative one; and a 1D texture's level of detail.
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
Texture1D<float4> line_texture : register(t0);
SamplerState line_sampler : register(s0);
float4 ps_line_lod(float4 p : SV_Position) : SV_Target {
    return line_texture.CalculateLevelOfDetail(line_sampler, p.x);
}

// A level of detail asked of a texture at a slot other than the first sampled texture's and the sampler's; a
// texture compared against (a depth texture) asked its level of detail, and one sampled with a clamp.
Texture2D<float4> lod_first : register(t0);
Texture2D<float4> lod_second : register(t2);
SamplerState lod_sampler : register(s0);
float4 ps_lod_second_slot(float4 p : SV_Position) : SV_Target {
    return lod_first.Sample(lod_sampler, p.xy) + lod_second.CalculateLevelOfDetail(lod_sampler, p.xy);
}
float4 ps_depth_lod(float4 p : SV_Position) : SV_Target {
    return shadow.SampleCmp(shadow_compare, p.xy, 0.5) + shadow.CalculateLevelOfDetail(shadow_plain, p.xy);
}
float4 ps_depth_clamp(float4 p : SV_Position) : SV_Target {
    return shadow.SampleCmp(shadow_compare, p.xy, 0.5) + shadow.Sample(shadow_plain, p.xy, int2(0, 0), 1.0);
}

// A level of detail asked of a 3D texture and of a cube.
Texture3D<float4> lod_volume : register(t0);
TextureCube<float4> lod_cube : register(t0);
float4 ps_volume_lod(float4 p : SV_Position) : SV_Target {
    return lod_volume.CalculateLevelOfDetail(lod_sampler, p.xyz);
}
float4 ps_cube_lod(float4 p : SV_Position) : SV_Target {
    return lod_cube.CalculateLevelOfDetail(lod_sampler, p.xyz);
}

// Samples with a clamp and constant operands: none but the clamp, a bias, two gradients that differ; a
// cube; a texture compared against, with a clamp on the comparison and on each other kind of sample.
float4 ps_clamp_plain(float4 p : SV_Position) : SV_Target {
    return lod_first.Sample(lod_sampler, p.xy, int2(0, 0), 1.5);
}
float4 ps_cube_clamp(float4 p : SV_Position) : SV_Target {
    return lod_cube.Sample(lod_sampler, p.xyz, 1.5);
}
float4 ps_clamp_bias(float4 p : SV_Position) : SV_Target {
    return lod_first.SampleBias(lod_sampler, p.xy, 0.75, int2(0, 0), 2.0);
}
float4 ps_clamp_gradients(float4 p : SV_Position) : SV_Target {
    return lod_first.SampleGrad(lod_sampler, p.xy, float2(0.25, 0.125), float2(0.0, 0.5), int2(0, 0), 3.0);
}
float4 ps_depth_compare_clamp(float4 p : SV_Position) : SV_Target {
    return shadow.SampleCmp(shadow_compare, p.xy, 0.5, int2(0, 0), 1.0);
}
float4 ps_depth_bias_clamp(float4 p : SV_Position) : SV_Target {
    return shadow.SampleCmp(shadow_compare, p.xy, 0.5) + shadow.SampleBias(shadow_plain, p.xy, 0.5, int2(0, 0), 1.0);
}
float4 ps_depth_gradient_clamp(float4 p : SV_Position) : SV_Target {
    return shadow.SampleCmp(shadow_compare, p.xy, 0.5)
        + shadow.SampleGrad(shadow_plain, p.xy, float2(0.25, 0.0), float2(0.0, 0.25), int2(0, 0), 1.0);
}

// A range of three textures of which one is read, and a texture past it: the two unread still take their slots.
Texture2D<float4> ranged[3] : register(t1);
Texture2D<float4> past_range : register(t9);
RWStructuredBuffer<float4> ranged_out : register(u0);
[numthreads(1, 1, 1)]
void cs_partly_read_range() {
    ranged_out[0] = ranged[2].Load(int3(0, 0, 0)) + past_range.Load(int3(1, 0, 0));
}

// Isolines moved by the domain program's own constants, and a geometry program run twice a line that moves them by its
// own and numbers each run.
cbuffer Moves : register(b0) { float4 moves; };
struct LinePoint { uint id : INDEX; };
struct LineFactors { float edges[2] : SV_TessFactor; };
struct MovedPoint { float4 pos : SV_Position; float3 location : DOMAIN; uint primitive : PRIMITIVE; };
[domain("isoline")]
MovedPoint ds_line_moved(LineFactors f, float2 uv : SV_DomainLocation, uint p : SV_PrimitiveID,
                         const OutputPatch<LinePoint, 1> c) {
    MovedPoint o; o.pos = float4(uv, 0, 1); o.location = float3(uv, 0) + moves.xyz; o.primitive = p; return o;
}
[instance(2)]
[maxvertexcount(2)]
void gs_line_moved(line MovedPoint l[2], uint run : SV_GSInstanceID, inout LineStream<MovedPoint> stream) {
    for (uint i = 0; i < 2; i++) {
        MovedPoint o = l[i]; o.location += moves.xyz; o.primitive = 2 * o.primitive + run; stream.Append(o);
    }
}

// Isoline points with two clip distances and a cull distance, and a geometry program that passes on, as the location,
// the distances it reads of the last line of segments of patch 1 (of a detail of 64) alone.
struct MeasuredPoint {
    float4 pos : SV_Position; float3 location : DOMAIN; uint primitive : PRIMITIVE;
    float2 clip : SV_ClipDistance0; float cull : SV_CullDistance0;
};
[domain("isoline")]
MeasuredPoint ds_line_measured(LineFactors f, float2 uv : SV_DomainLocation, uint p : SV_PrimitiveID,
                               const OutputPatch<LinePoint, 1> c) {
    MeasuredPoint o; o.pos = float4(uv, 0, 1); o.location = float3(uv, 0); o.primitive = p;
    o.clip = uv + float2(3, 5); o.cull = uv.x * 2 - 9; return o;
}
[maxvertexcount(2)]
void gs_line_measured(line MeasuredPoint l[2], inout LineStream<MovedPoint> stream) {
    if (l[0].primitive != 1 || l[0].location.y < 63.0 / 64.0) return;
    for (uint i = 0; i < 2; i++) {
        MovedPoint o; o.pos = l[i].pos; o.location = float3(l[i].clip, l[i].cull); o.primitive = l[i].primitive;
        stream.Append(o);
    }
}
