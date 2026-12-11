// The texture kinds the views' reader lists as textures beside 1D, 2D and multisampled arrays: a cube,
// a cube array, a 3D texture and a 2D array (cs_texture_kinds); and a program that declares no
// resource at all (ps_no_resources).
TextureCube<float4> cube : register(t0);
TextureCubeArray<float4> cubes : register(t1);
Texture3D<float4> volume : register(t2);
Texture2DArray<float4> layers : register(t3);
SamplerState linear_sampler : register(s0);
RWTexture2D<float4> kinds_out : register(u0);
[numthreads(1, 1, 1)]
void cs_texture_kinds(uint3 id : SV_DispatchThreadID) {
    kinds_out[id.xy] = cube.SampleLevel(linear_sampler, float3(1, 0, 0), 0)
        + cubes.SampleLevel(linear_sampler, float4(1, 0, 0, 0), 0)
        + volume.Load(int4(id, 0)) + layers.Load(int4(id, 0));
}

float4 ps_no_resources() : SV_Target {
    return float4(1, 0, 0, 1);
}
