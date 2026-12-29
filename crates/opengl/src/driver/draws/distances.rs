//! Clip distances: a program is clipped by each one the application enables and by no other, whatever else it passes on, and hands them
//! to the programs after it as it wrote them.

use super::settings::{filled, near};
use super::*;
use values::MesaPrim as P;

on_each_device! {
    ;
    each_of_eight_distances_clips_where_it_is_enabled
    a_value_after_distances_that_clip_nothing_is_given
    a_control_program_reads_the_distances_before_it
    a_value_beside_distances_goes_through_each_last_program
}

/// A device that knows no distances draws a program that writes some and enables none.
#[test]
fn a_device_without_distances_draws_what_enables_none() {
    let mut caps = recorder().caps().clone();
    caps.features = caps
        .features
        .difference(wcontainers_gpu::caps::Features::CLIP_DISTANCE);
    given_back(
        traced::<Recorder>(RecorderConfig { caps: Some(caps) }),
        |gl| {
            let target = gl.target();
            gl.framebuffer(&[&target], None);
            gl.vertices(&[], &[]);
            gl.program(&Sources {
                vertex: Some(
                    "#version 430
out float gl_ClipDistance[2];
void main() {
    gl_Position = vec4(vec2(gl_VertexID & 1, gl_VertexID >> 1) * 2.0 - 1.0, 0.0, 1.0);
    gl_ClipDistance[0] = -1.0;
    gl_ClipDistance[1] = -1.0;
}",
                ),
                fragment: Some(WHITE),
                ..Sources::default()
            });
            filled(gl, &target, [0; 4]);
            gl.draw(&drawn(P::MESA_PRIM_TRIANGLE_STRIP), &[(0, 4, 0)]);
            assert_eq!(gl.texels(&target, 0, 0, 4), [255; 64]);
            gl.ok();
        },
    );
}

/// Values beside distances reach the fragments from an evaluation and a geometry program too, whichever distances are enabled.
fn a_value_beside_distances_goes_through_each_last_program<B: HostWindows>(gl: &Gl<B>) {
    let target = gl.target();
    gl.framebuffer(&[&target], None);
    gl.vertices(&[], &[]);
    gl.context.set_patch_vertices(1);
    let given = "out float gl_ClipDistance[2];
layout(location = 0) out vec4 first;
layout(location = 1) out vec4 second;
void placed(vec2 at) {
    gl_Position = vec4(at, 0.0, 1.0);
    gl_ClipDistance[0] = at.x; gl_ClipDistance[1] = -at.x;
    first = vec4(0.2, 0.4, 0.0, 0.0); second = vec4(0.0, 0.0, 0.6, 0.8);
}";
    let plain = "#version 430
void main() { gl_Position = vec4(vec2(gl_VertexID & 1, gl_VertexID >> 1) * 2.0 - 1.0, 0.0, 1.0); }";
    let geometry = format!(
        "#version 430
layout(triangles) in; layout(triangle_strip, max_vertices = 3) out;
{given}
void main() {{ for (int i = 0; i < 3; i++) {{ placed(gl_in[i].gl_Position.xy); EmitVertex(); }} }}"
    );
    let evaluation = format!(
        "#version 430
layout(quads) in;
{given}
void main() {{ placed(gl_TessCoord.xy * 2.0 - 1.0); }}"
    );
    let control = "#version 430
layout(vertices = 1) out;
void main() {
    gl_TessLevelInner[0] = gl_TessLevelInner[1] = 1.0;
    for (int i = 0; i < 4; i++) gl_TessLevelOuter[i] = 1.0;
}";
    let fragment = "#version 430
layout(location = 0) in vec4 first; layout(location = 1) in vec4 second;
layout(location = 0) out vec4 o;
void main() { o = first + second; }";
    for tessellated in [false, true] {
        gl.program(&Sources {
            vertex: Some(plain),
            control: tessellated.then_some(control),
            evaluation: tessellated.then_some(evaluation.as_str()),
            geometry: (!tessellated).then_some(geometry.as_str()),
            fragment: Some(fragment),
            ..Sources::default()
        });
        let (mode, count) = if tessellated {
            (P::MESA_PRIM_PATCHES, 1)
        } else {
            (P::MESA_PRIM_TRIANGLE_STRIP, 4)
        };
        for (enabled, row) in [
            (0b00, "####"),
            (0b01, "..##"),
            (0b10, "##.."),
            (0b00, "####"),
        ] {
            gl.raster_of(|state| state.clip_plane_enable = enabled);
            filled(gl, &target, [0; 4]);
            gl.draw(&drawn(mode), &[(0, count, 0)]);
            near(
                &gl.texels(&target, 0, 0, 4),
                &picture([row; 4], [51, 102, 153, 204]),
                &format!("{tessellated}, {enabled:#b}"),
            );
        }
    }
    gl.ok();
}

/// Eight distances, as many as a program may clip by, each of which leaves a part of its own: each alone is clipped by, and no other.
fn each_of_eight_distances_clips_where_it_is_enabled<B: HostWindows>(gl: &Gl<B>) {
    let target = gl.target();
    gl.framebuffer(&[&target], None);
    gl.vertices(&[], &[]);
    gl.program(&Sources {
        vertex: Some(
            "#version 430
out float gl_ClipDistance[8];
void main() {
    vec2 at = vec2(gl_VertexID & 1, gl_VertexID >> 1) * 2.0 - 1.0;
    gl_Position = vec4(at, 0.0, 1.0);
    gl_ClipDistance[0] = at.x + 0.5;
    gl_ClipDistance[1] = at.x;
    gl_ClipDistance[2] = at.x - 0.5;
    gl_ClipDistance[3] = 0.5 - at.x;
    gl_ClipDistance[4] = -at.x;
    gl_ClipDistance[5] = -0.5 - at.x;
    gl_ClipDistance[6] = at.y;
    gl_ClipDistance[7] = -at.y;
}",
        ),
        fragment: Some(WHITE),
        ..Sources::default()
    });
    let columns = [".###", "..##", "...#", "###.", "##..", "#..."].map(|row| [row; 4]);
    let (none, all) = ("....", "####");
    let halves = [[none, none, all, all], [all, all, none, none]];
    for (n, rows) in columns.into_iter().chain(halves).enumerate() {
        gl.raster_of(|state| state.clip_plane_enable = 1 << n);
        filled(gl, &target, [0; 4]);
        gl.draw(&drawn(P::MESA_PRIM_TRIANGLE_STRIP), &[(0, 4, 0)]);
        let got = gl.texels(&target, 0, 0, 4);
        assert_eq!(got, picture(rows, [255; 4]), "distance {n} alone");
    }
    gl.ok();
}

/// A value the fragments take beside distances none of which is enabled, and beside one that is.
fn a_value_after_distances_that_clip_nothing_is_given<B: HostWindows>(gl: &Gl<B>) {
    let target = gl.target();
    gl.framebuffer(&[&target], None);
    gl.vertices(&[], &[]);
    gl.program(&Sources {
        vertex: Some(
            "#version 430
out float gl_ClipDistance[2];
layout(location = 0) out vec4 first;
layout(location = 1) out vec4 second;
void main() {
    vec2 at = vec2(gl_VertexID & 1, gl_VertexID >> 1) * 2.0 - 1.0;
    gl_Position = vec4(at, 0.0, 1.0);
    first = vec4(0.2, 0.4, 0.0, 0.0);
    second = vec4(0.0, 0.0, 0.6, 0.8);
    gl_ClipDistance[0] = at.x;
    gl_ClipDistance[1] = -at.x;
}",
        ),
        fragment: Some(
            "#version 430
layout(location = 0) in vec4 first;
layout(location = 1) in vec4 second;
layout(location = 0) out vec4 o;
void main() { o = first + second; }",
        ),
        ..Sources::default()
    });
    for (enabled, row) in [
        (0b00, "####"),
        (0b01, "..##"),
        (0b10, "##.."),
        (0b00, "####"),
    ] {
        gl.raster_of(|state| state.clip_plane_enable = enabled);
        filled(gl, &target, [0; 4]);
        gl.draw(&drawn(P::MESA_PRIM_TRIANGLE_STRIP), &[(0, 4, 0)]);
        near(
            &gl.texels(&target, 0, 0, 4),
            &picture([row; 4], [51, 102, 153, 204]),
            &format!("{enabled:#b}"),
        );
    }
    gl.ok();
}

/// A control program reads the distances its vertices were given, whichever are enabled.
fn a_control_program_reads_the_distances_before_it<B: HostWindows>(gl: &Gl<B>) {
    let target = gl.target();
    gl.framebuffer(&[&target], None);
    gl.vertices(&[], &[]);
    gl.context.set_patch_vertices(1);
    gl.program(&Sources {
        vertex: Some(
            "#version 450
out gl_PerVertex { vec4 gl_Position; float gl_ClipDistance[2]; };
void main() { gl_Position = vec4(0.0, 0.0, 0.0, 1.0); gl_ClipDistance[0] = 0.2; gl_ClipDistance[1] = 0.6; }",
        ),
        control: Some(
            "#version 450
layout(vertices = 1) out;
in gl_PerVertex { vec4 gl_Position; float gl_ClipDistance[2]; } gl_in[gl_MaxPatchVertices];
layout(location = 0) patch out vec2 told;
void main() {
    told = vec2(gl_in[0].gl_ClipDistance[0], gl_in[0].gl_ClipDistance[1]);
    gl_TessLevelInner[0] = gl_TessLevelInner[1] = 1.0;
    for (int i = 0; i < 4; i++) gl_TessLevelOuter[i] = 1.0;
}",
        ),
        evaluation: Some(
            "#version 450
layout(quads) in;
layout(location = 0) patch in vec2 told;
layout(location = 0) out vec2 on;
void main() { gl_Position = vec4(gl_TessCoord.xy * 2.0 - 1.0, 0.0, 1.0); on = told; }",
        ),
        fragment: Some(
            "#version 450
layout(location = 0) in vec2 on;
layout(location = 0) out vec4 o;
void main() { o = vec4(on, 0.0, 1.0); }",
        ),
        ..Sources::default()
    });
    for enabled in [0b11, 0b00, 0b01] {
        gl.raster_of(|state| state.clip_plane_enable = enabled);
        filled(gl, &target, [7; 4]);
        gl.draw(&drawn(P::MESA_PRIM_PATCHES), &[(0, 1, 0)]);
        near(
            &gl.texels(&target, 0, 0, 4),
            &[51, 153, 0, 255].repeat(16),
            &format!("{enabled:#b} enabled"),
        );
    }
    gl.ok();
}
