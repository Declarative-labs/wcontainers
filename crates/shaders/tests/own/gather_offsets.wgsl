// cs_gather_offsets (linux/dxil.hlsl) as another route hands it to wcontainers_shaders::rewrite: the
// test replaces the gather's offset with `o`, known only at run time, as the NIR route makes it.

@group(0) @binding(32) var gathered: texture_2d<f32>;
@group(0) @binding(16) var gather_point: sampler;
@group(0) @binding(160) var<storage, read_write> gathered_out: array<vec4<f32>>;
var<private> gather_x: array<i32, 6> = array<i32, 6>(63, 1, -1, 66, 33, 18);

@compute @workgroup_size(6, 1, 1)
fn main(@builtin(global_invocation_id) id: vec3<u32>) {
    let o = vec2<i32>(gather_x[id.x], 0);
    gathered_out[id.x] = textureGather(0, gathered, gather_point, vec2<f32>(0.5, 0.5), vec2<i32>(0, 0));
}
