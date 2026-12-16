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
