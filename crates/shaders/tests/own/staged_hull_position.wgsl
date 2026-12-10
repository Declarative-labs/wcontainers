// A hull shader as another route hands it to `staged::hull`, its tessellation factors listed before
// its control points' position: three control points in and out, each position passed on doubled,
// fixed factors, and a patch constant at location 0 after them.

var<private> position_in: array<vec4<f32>, 3>;
var<private> position_out: array<vec4<f32>, 3>;
var<private> point: u32;
var<private> outer: array<f32, 4>;
var<private> inner: array<f32, 2>;
var<private> edge_sum: f32;

fn control_point() {
    position_out[point] = position_in[point] * 2.0;
}

fn tri_factors() {
    outer[0] = 2.0;
    outer[1] = 3.0;
    outer[2] = 4.0;
    inner[0] = 2.0;
    edge_sum = 9.0;
}
