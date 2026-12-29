//! What GLSL lets a program say that few programs do: truths kept in memory, numbers that are none, images measured, distances to clip
//! by, a control program's points told of each other.

use super::operations::{computed, words};
use super::settings::{filled, over, square};
use super::*;
use values::MesaPrim as P;
use values::MesaShaderStage as S;

on_each_device! {
    ;
    truths_are_kept_in_memory_as_words
    numbers_that_are_none_are_told_from_the_others
    words_made_of_parts_are_taken_as_numbers
    a_value_is_exchanged_where_it_is_the_one_compared
    an_image_tells_its_size
    a_geometry_program_reads_the_distances_before_it
    lists_are_read_at_places_known_only_then
    a_triangle_of_a_patch_faces_as_its_program_says
}

/// What `source`, given `given` in its block of storage, leaves there.
fn left<B: HostWindows>(gl: &Gl<B>, source: &str, given: &[u32]) -> Vec<u32> {
    let bytes: Vec<u8> = given.iter().flat_map(|w| w.to_le_bytes()).collect();
    let block = gl.buffer(&bytes);
    computed(gl, source, &block, 1, 1);
    words(gl, &block)
}

/// A truth in a block or in a group's memory is a word there, nought or not, and lists of them are asked whether any or all hold.
fn truths_are_kept_in_memory_as_words<B: HostWindows>(gl: &Gl<B>) {
    let source = "#version 450
layout(local_size_x = 1) in;
shared bool held[2];
layout(std430, binding = 0) buffer Block { bool given[2]; bool told[2]; uint words[12]; };
void main() {
    told[0] = !given[0];
    told[1] = given[0] && !given[1];
    held[0] = words[0] > 3u;
    held[1] = words[1] > 3u;
    words[2] = held[0] ? 5u : 6u;
    words[3] = held[1] ? 5u : 6u;
    bvec2 both = bvec2(words[0] > 3u, words[1] > 3u);
    words[4] = uint(any(both)) + 2u * uint(all(both));
    uvec2 picked = mix(uvec2(10u, 20u), uvec2(30u, 40u), both);
    words[5] = picked.x;
    words[6] = picked.y;
    // Found while looking, or known from the start.
    bool found = false;
    for (uint n = 0u; n < words[7]; n++) {
        if (words[n] == 2u) { found = true; break; }
    }
    words[8] = found ? 1u : 0u;
    bvec2 known = bvec2(true, words[1] > 3u);
    words[9] = uint(known.x) + 2u * uint(known.y);
}";
    let given = [7, 0, 9, 9, 8, 2, 0, 0, 0, 0, 0, 2, 0, 0, 0, 0];
    let got = left(gl, source, &given);
    assert_eq!(got[..4], [7, 0, 0, 1], "truths in the block");
    assert_eq!(got[4..], [8, 2, 5, 6, 1, 30, 20, 2, 1, 1, 0, 0]);
    let mut given = given;
    (given[0], given[4], given[5]) = (0, 1, 6);
    let got = left(gl, source, &given);
    assert_eq!(got[..4], [0, 0, 1, 0], "truths in the block, the other way");
    assert_eq!(got[4..], [1, 6, 6, 5, 1, 10, 40, 2, 0, 3, 0, 0]);
    gl.ok();
}

/// A value that is no number is unlike every number, itself too, and one without end is past every other.
fn numbers_that_are_none_are_told_from_the_others<B: HostWindows>(gl: &Gl<B>) {
    let source = "#version 450
layout(local_size_x = 1) in;
layout(std430, binding = 0) buffer Block { vec4 given; uint words[8]; };
void main() {
    float endless = uintBitsToFloat(0x7f800000u), none = uintBitsToFloat(0x7fc00000u);
    words[0] = uint(isnan(given.x)) + 2u * uint(isnan(given.y)) + 4u * uint(isinf(given.z)) + 8u * uint(isinf(given.w));
    words[1] = given.x != given.x ? 1u : 2u;
    words[2] = given.x == given.x ? 1u : 2u;
    words[3] = given.y == given.w ? 1u : 2u;
    words[4] = given.y < endless ? 1u : 2u;
    words[5] = given.y < none ? 1u : 2u;
    words[6] = floatBitsToUint(max(given.w, -endless));
    bvec2 unlike = notEqual(given.xy, given.xy);
    words[7] = uint(unlike.x) + 2u * uint(unlike.y);
}";
    let numbers = [f32::NAN, 1.0, f32::INFINITY, 2.5].map(f32::to_bits);
    let given: Vec<u32> = numbers.into_iter().chain([0; 8]).collect();
    let got = left(gl, source, &given);
    let largest = 2.5f32.to_bits();
    assert_eq!(got[4..], [5, 1, 2, 2, 1, 2, largest, 1]);
    gl.ok();
}

/// A word packed of parts is a number where the program takes it as one, and the parts are those of any other word.
fn words_made_of_parts_are_taken_as_numbers<B: HostWindows>(gl: &Gl<B>) {
    let source = "#version 450
layout(local_size_x = 1) in;
layout(std430, binding = 0) buffer Block { vec4 given; float told[4]; uint words[4]; };
void main() {
    told[0] = uintBitsToFloat(packHalf2x16(given.xy)) * 2.0;
    told[1] = uintBitsToFloat(packUnorm4x8(given.zzww)) * 2.0;
    told[2] = uintBitsToFloat(packSnorm4x8(given.wzzz)) * 2.0;
    told[3] = uintBitsToFloat(packUnorm2x16(given.zw)) * 2.0;
    // Of numbers with a sign, and of ones past its reach.
    int low = floatBitsToInt(given.x) - 0x3f800007;
    words[0] = uint(low) / 3u;
    words[1] = uint(low / 3);
    words[2] = uint(low >> 1);
    words[3] = uint(low) >> 1;
}";
    let given = [1.0f32, 2.0, 0.5, 0.25].map(f32::to_bits);
    let given: Vec<u32> = given.into_iter().chain([0; 8]).collect();
    let got = left(gl, source, &given);
    // Halves of one and of two; bytes and shorts of a half and of a quarter.
    let parts = [0x4000_3c00u32, 0x4040_8080, 0x4040_4020, 0x4000_8000];
    let twice = parts.map(|word| (f32::from_bits(word) * 2.0).to_bits());
    assert_eq!(got[4..8], twice);
    let low = (-7i32).cast_unsigned();
    let signed = [-7 / 3, -7 >> 1].map(i32::cast_unsigned);
    assert_eq!(got[8..], [low / 3, signed[0], signed[1], low >> 1]);
    gl.ok();
}

/// A swap with a comparison stores the new value where the one compared is there, and gives what was there either way.
fn a_value_is_exchanged_where_it_is_the_one_compared<B: HostWindows>(gl: &Gl<B>) {
    let source = "#version 450
layout(local_size_x = 1) in;
shared uint held[2];
layout(std430, binding = 0) buffer Block { uint words[8]; };
void main() {
    held[0] = words[0];
    held[1] = words[1];
    words[4] = atomicCompSwap(words[0], 5u, 9u);
    words[5] = atomicCompSwap(words[1], 5u, 9u);
    words[6] = atomicCompSwap(held[0], 5u, 11u) + 100u * held[0];
    words[7] = atomicCompSwap(held[1], 5u, 11u) + 100u * held[1];
}";
    let got = left(gl, source, &[5, 6, 0, 0, 0, 0, 0, 0]);
    assert_eq!(got, [9, 6, 0, 0, 5, 6, 1105, 606]);
    gl.ok();
}

/// Every layer of `resource` as an image, read and written.
fn whole<B: HostWindows>(resource: &Held<B>, last: u32) -> ImageView<'_, Resource<B>> {
    let both = (PIPE_IMAGE_ACCESS_READ | PIPE_IMAGE_ACCESS_WRITE) as u16;
    ImageView {
        resource: Some(resource),
        format: resource.template.format,
        access: both,
        shader_access: both,
        u: ImageViewU {
            tex: ImageViewUTex {
                first_layer: 0,
                last_layer: last,
                level: 0,
                single_layer_view: false,
                is_2d_view_of_3d: false,
            },
            buf: ImageViewUBuf { offset: 0, size: 0 },
            tex2d_from_buf: Tex2dFromBuf {
                offset: 0,
                row_stride: 0,
                width: 0,
                height: 0,
            },
        },
    }
}

/// An image of each kind says how large it is, its layers after the rest, beside none changed at once and beside one that is.
fn an_image_tells_its_size<B: HostWindows>(gl: &Gl<B>) {
    let word = PIPE_FORMAT_R32_UINT;
    let target = gl.texture(
        PIPE_TEXTURE_2D,
        PIPE_FORMAT_R32G32B32A32_UINT,
        [SIDE, SIDE, 1],
        1,
        0,
    );
    gl.framebuffer(&[&target], None);
    let stage = S::MESA_SHADER_FRAGMENT;
    for (kind, of, size, layers, at, told, want) in [
        (
            "1D",
            PIPE_TEXTURE_1D,
            [5, 1, 1],
            1,
            "1",
            "uvec3(size, 0, 0)",
            [5, 0, 0],
        ),
        (
            "1DArray",
            PIPE_TEXTURE_1D_ARRAY,
            [5, 1, 3],
            3,
            "ivec2(1, 2)",
            "uvec3(size, 0)",
            [5, 3, 0],
        ),
        (
            "2D",
            PIPE_TEXTURE_2D,
            [5, 3, 1],
            1,
            "ivec2(1, 2)",
            "uvec3(size, 0)",
            [5, 3, 0],
        ),
        (
            "2DRect",
            PIPE_TEXTURE_RECT,
            [5, 3, 1],
            1,
            "ivec2(1, 2)",
            "uvec3(size, 0)",
            [5, 3, 0],
        ),
        (
            "2DArray",
            PIPE_TEXTURE_2D_ARRAY,
            [5, 3, 4],
            4,
            "ivec3(1, 2, 3)",
            "uvec3(size)",
            [5, 3, 4],
        ),
        (
            "3D",
            PIPE_TEXTURE_3D,
            [5, 3, 2],
            2,
            "ivec3(1, 2, 1)",
            "uvec3(size)",
            [5, 3, 2],
        ),
        (
            "Cube",
            PIPE_TEXTURE_CUBE,
            [4, 4, 6],
            6,
            "ivec3(1, 2, 3)",
            "uvec3(size, 0)",
            [4, 4, 0],
        ),
        (
            "CubeArray",
            PIPE_TEXTURE_CUBE_ARRAY,
            [4, 4, 12],
            12,
            "ivec3(1, 2, 9)",
            "uvec3(size)",
            [4, 4, 2],
        ),
    ] {
        let mut template = template_of(of, size, 1, word);
        template.bind = PIPE_BIND_SHADER_IMAGE;
        let image = Arc::new(gl.driver.resource_create(&template).expect("a texture"));
        // One store, or as many as there are pixels, each adding one.
        for (does, left) in [
            ("imageStore(one, AT, uvec4(20u))", 20),
            ("imageAtomicAdd(one, AT, 2u)", 32),
        ] {
            for layer in 0..layers {
                let row = 4 * size[0];
                let of_layer = [0, 0, layer, size[0], size[1], 1];
                gl.write(&image, 0, of_layer, &vec![0; (row * size[1]) as usize], row);
            }
            over(
                gl,
                "0.0",
                &format!(
                    "#version 450
layout(r32ui, binding = 0) uniform uimage{kind} one;
layout(location = 0) out uvec4 told;
void main() {{
    {};
    #define size imageSize(one)
    told = uvec4({told}, 7u);
}}",
                    does.replace("AT", at)
                ),
            );
            gl.context
                .set_shader_images(stage, 0, 1, 0, Some(&[whole(&image, layers - 1)]));
            gl.write(&target, 0, [0, 0, 0, SIDE, SIDE, 1], &[9; 256], 64);
            square(gl);
            let texel = [want[0], want[1], want[2], 7]
                .map(u32::to_le_bytes)
                .concat();
            assert_eq!(
                gl.texels(&target, 0, 0, 16),
                texel.repeat(16),
                "{kind}: {does}"
            );
            let mut all = 0;
            for layer in 0..layers {
                let held = gl.texels(&image, 0, layer, 4);
                all += held
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .map(|w| u32::from_le_bytes(*w))
                    .sum::<u32>();
            }
            assert_eq!(all, left, "{kind}: {does}");
        }
        gl.context.set_shader_images(stage, 0, 0, 1, None);
    }
    gl.ok();
}

/// A program reads the distances to clip by of the vertices before it, which clip nothing themselves, enabled or not.
fn a_geometry_program_reads_the_distances_before_it<B: HostWindows>(gl: &Gl<B>) {
    let target = gl.target();
    gl.framebuffer(&[&target], None);
    gl.vertices(&[], &[]);
    gl.program(&Sources {
        vertex: Some(
            "#version 450
out gl_PerVertex { vec4 gl_Position; float gl_ClipDistance[2]; };
void main() {
    vec2 at = vec2(gl_VertexID & 1, gl_VertexID >> 1) * 4.0 - 1.0;
    gl_Position = vec4(at, 0.0, 1.0);
    gl_ClipDistance[0] = -1.0 - at.x;
    gl_ClipDistance[1] = at.y;
}",
        ),
        geometry: Some(
            "#version 450
layout(triangles) in;
layout(triangle_strip, max_vertices = 3) out;
in gl_PerVertex { vec4 gl_Position; float gl_ClipDistance[2]; } gl_in[];
layout(location = 0) out vec2 told;
void main() {
    for (int i = 0; i < 3; i++) {
        gl_Position = gl_in[i].gl_Position;
        told = vec2(-gl_in[i].gl_ClipDistance[0], gl_in[i].gl_ClipDistance[1]);
        EmitVertex();
    }
}",
        ),
        fragment: Some(
            "#version 450
layout(location = 0) in vec2 told;
layout(location = 0) out vec4 o;
void main() { o = vec4(told.x / 4.0, told.y > 0.0 ? 1.0 : 0.0, 0.0, 1.0); }",
        ),
        ..Sources::default()
    });
    // From one at the left edge's outside to three at the right: a pixel's middle is 0.25, 0.75, 1.25 and 1.75 in.
    let row = |above: u8| [16u8, 48, 80, 112].map(|x| [x, above, 0, 255]).concat();
    let want = [row(0), row(0), row(255), row(255)].concat();
    for enabled in [0b11, 0b00, 0b10] {
        gl.raster_of(|state| state.clip_plane_enable = enabled);
        filled(gl, &target, [7; 4]);
        gl.draw(&drawn(P::MESA_PRIM_TRIANGLES), &[(0, 3, 0)]);
        let what = format!("the distances, {enabled:#b} enabled");
        super::settings::near(&gl.texels(&target, 0, 0, 4), &want, &what);
    }
    gl.ok();
}

/// A program's own lists, of numbers, of structures and of columns, are read and written at places it is told.
fn lists_are_read_at_places_known_only_then<B: HostWindows>(gl: &Gl<B>) {
    let source = "#version 450
layout(local_size_x = 1) in;
struct Held { float first; uvec3 more; int last; };
layout(std430, binding = 0) buffer Block { uint at[4]; float told[12]; };
void main() {
    mat3 turn = mat3(1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0);
    turn[at[0]][at[1]] = 20.0;
    vec3 column = turn[at[2]];
    told[0] = column.x;
    told[1] = column[at[1]];
    told[2] = turn[at[0]].y;
    Held all[3];
    for (int n = 0; n < 3; n++) all[n] = Held(float(n) + 0.5, uvec3(10 * n, 10 * n + 1, 10 * n + 2), -n);
    all[at[0]].more.y += 100u;
    told[3] = all[at[0]].first;
    told[4] = float(all[at[0]].more[at[1]]);
    told[5] = float(all[at[2]].more.y);
    told[6] = float(all[at[2]].last);
    mat3 all_turned[2];
    all_turned[0] = turn;
    all_turned[1] = transpose(turn);
    vec3 turned = all_turned[at[1]] * vec3(1.0, 0.0, 2.0);
    told[7] = turned.x;
    told[8] = turned.z;
}";
    let mut given = vec![2, 1, 0, 0];
    given.resize(16, 0);
    let got = left(gl, source, &given);
    // The third column's second number is twenty; the first column is one, two and three.
    let want = [
        1.0f32, 2.0, 20.0, 2.5, 121.0, 1.0, 0.0, 7.0, 25.0, 0.0, 0.0, 0.0,
    ];
    let want: Vec<u32> = want.into_iter().map(f32::to_bits).collect();
    assert_eq!(got[4..], want);
    gl.ok();
}

/// The triangles a patch is cut into turn the way its evaluation program says, by which their backs are left out.
fn a_triangle_of_a_patch_faces_as_its_program_says<B: HostWindows>(gl: &Gl<B>) {
    let target = gl.target();
    gl.framebuffer(&[&target], None);
    gl.vertices(&[], &[]);
    gl.context.set_patch_vertices(1);
    // As rows go down, which Gallium tells faces by, what goes against the clock as the picture's y goes up goes with it.
    for (turned, face, drawn_whole) in [
        ("ccw", PIPE_FACE_BACK, false),
        ("cw", PIPE_FACE_BACK, true),
        ("ccw", PIPE_FACE_FRONT, true),
        ("cw", PIPE_FACE_FRONT, false),
    ] {
        gl.raster_of(|state| state.cull_face = face);
        filled(gl, &target, [0; 4]);
        gl.program(&Sources {
            vertex: Some("#version 430\nvoid main() { gl_Position = vec4(0.0, 0.0, 0.0, 1.0); }"),
            control: Some(
                "#version 430
layout(vertices = 1) out;
void main() {
    gl_TessLevelInner[0] = gl_TessLevelInner[1] = 1.0;
    for (int i = 0; i < 4; i++) gl_TessLevelOuter[i] = 1.0;
}",
            ),
            evaluation: Some(&format!(
                "#version 430
layout(quads, equal_spacing, {turned}) in;
void main() {{ gl_Position = vec4(gl_TessCoord.xy * 2.0 - 1.0, 0.0, 1.0); }}"
            )),
            fragment: Some(WHITE),
            ..Sources::default()
        });
        gl.draw(&drawn(P::MESA_PRIM_PATCHES), &[(0, 1, 0)]);
        let want = if drawn_whole { 255 } else { 0 };
        assert_eq!(gl.texels(&target, 0, 0, 4), [want; 64], "{turned}, {face}");
    }
    gl.ok();
}
