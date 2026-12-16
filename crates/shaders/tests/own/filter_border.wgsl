// A 3D texture sampled through a border sampler, as another route hands it to wcontainers_shaders::rewrite:
// thread i samples the centre of the volume moved past one face, (u, v, w) as `points` lists them.

@group(0) @binding(32) var volume: texture_3d<f32>;
@group(0) @binding(16) var bordered: sampler;
@group(0) @binding(160) var<storage, read_write> sampled: array<vec4<f32>>;
var<private> points: array<vec3<f32>, 4> = array<vec3<f32>, 4>(
    vec3<f32>(0.5, 0.5, 0.5),
    vec3<f32>(0.5, 0.5, 1.5),
    vec3<f32>(1.5, 0.5, 0.5),
    vec3<f32>(0.5, -0.5, 0.5),
);

@compute @workgroup_size(4, 1, 1)
fn main(@builtin(global_invocation_id) id: vec3<u32>) {
    sampled[id.x] = textureSampleLevel(volume, bordered, points[id.x], 0.0);
}
