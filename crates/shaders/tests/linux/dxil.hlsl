// Programs whose DXIL is built on Linux (compile.sh beside this file): each reaches one rule of the
// conversion that the programs of tests/own, built on Windows, leave undecided (tests/variants.rs,
// tests/geometry.rs). Kept apart from tests/own, whose corpus test also writes each as GLSL ES:
// ps_pairs samples one texture through two samplers, which the WebGL 2 back end does not build.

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
