//! Textures of every shape, wider than high, of layers or of depth, down to their level of one texel, seen as their own format
//! and as another: sampled, drawn into, and loaded and stored whole.

use super::seen::{image, run};
use super::settings::over;
use super::stages::{PLAIN, plain_sampler, view_of};
use super::*;

on_each_device! {
    ;
    every_part_of_a_texture_is_sampled_as_it_is_seen
    every_part_of_a_texture_is_drawn_into_as_it_is_seen
    every_part_of_a_texture_is_stored_into_as_it_is_seen
}

const HELD: u32 = PIPE_FORMAT_R32_UINT;
const SEEN: u32 = PIPE_FORMAT_R8G8B8A8_UINT;

/// The shapes: a texture's target and its size.
const SHAPES: [(u32, [u32; 3]); 3] = [
    (PIPE_TEXTURE_2D, [8, 2, 1]),
    (PIPE_TEXTURE_2D_ARRAY, [8, 2, 3]),
    (PIPE_TEXTURE_3D, [8, 2, 4]),
];
const LEVELS: u32 = 4;

/// Level `level`'s size, its layers or slices last.
fn level_of(target: u32, size: [u32; 3], level: u32) -> [u32; 3] {
    let less = |n: u32| (n >> level).max(1);
    let deep = if target == PIPE_TEXTURE_3D {
        less(size[2])
    } else {
        size[2]
    };
    [less(size[0]), less(size[1]), deep]
}

/// The four bytes of a texel, told apart from every other of its texture.
fn texel(level: u32, z: u32, x: u32, y: u32) -> [u8; 4] {
    [level + 1, 10 * z + 1, 20 * x + 1, 100 * y + 1].map(|v| v as u8)
}

/// A texture of `target` and `size` whose every texel is its own, and what each part of it holds.
fn made<B: HostWindows>(gl: &Gl<B>, target: u32, size: [u32; 3]) -> Held<B> {
    let mut template = template_of(target, size, LEVELS as u8, HELD);
    template.bind = PIPE_BIND_RENDER_TARGET | PIPE_BIND_SAMPLER_VIEW | PIPE_BIND_SHADER_IMAGE;
    let made = Arc::new(gl.driver.resource_create(&template).expect("a texture"));
    for level in 0..LEVELS {
        let [w, h, deep] = level_of(target, size, level);
        for z in 0..deep {
            gl.write(
                &made,
                level,
                [0, 0, z, w, h, 1],
                &part(level, z, w, h),
                4 * w,
            );
        }
    }
    made
}

fn part(level: u32, z: u32, w: u32, h: u32) -> Vec<u8> {
    (0..w * h)
        .flat_map(|n| texel(level, z, n % w, n / w))
        .collect()
}

/// Every part of the texture holds what it held first, but where `changed` says.
fn holds<B: HostWindows>(
    gl: &Gl<B>,
    (texture, target, size): (&Held<B>, u32, [u32; 3]),
    changed: impl Fn(u32, u32) -> Option<Vec<u8>>,
    what: &str,
) {
    for level in 0..LEVELS {
        let [w, h, deep] = level_of(target, size, level);
        for z in 0..deep {
            let want = changed(level, z).unwrap_or_else(|| part(level, z, w, h));
            let got = gl.texels(texture, level, z, 4);
            assert_eq!(got, want, "{what}: level {level}, {z}");
        }
    }
}

/// A view gives every texel of the levels and the layers or slices it names, seen as the texture's own format or as another.
fn every_part_of_a_texture_is_sampled_as_it_is_seen<B: HostWindows>(gl: &Gl<B>) {
    let picture = gl.texture(PIPE_TEXTURE_2D, SEEN, [SIDE, SIDE, 1], 1, 0);
    gl.framebuffer(&[&picture], None);
    let fragment = values::MesaShaderStage::MESA_SHADER_FRAGMENT;
    let sampler = gl
        .context
        .create_sampler_state(&plain_sampler())
        .expect("a sampler");
    gl.context
        .bind_sampler_states(fragment, 0, &[Some(&sampler)]);
    for (target, size) in SHAPES {
        let texture = made(gl, target, size);
        for format in [HELD, SEEN] {
            let (kind, place) = match target {
                PIPE_TEXTURE_2D => ("usampler2D", "ivec2(at)"),
                PIPE_TEXTURE_2D_ARRAY => ("usampler2DArray", "ivec3(at, Z)"),
                _ => ("usampler3D", "ivec3(at, Z)"),
            };
            for first in [0, 1, LEVELS - 1] {
                // The layers from the second on, or every slice.
                let layers = if target == PIPE_TEXTURE_2D_ARRAY {
                    [1, 2]
                } else {
                    [0, 0]
                };
                let view = view_of(
                    gl,
                    &texture,
                    (target, format),
                    [first, LEVELS - 1],
                    layers,
                    PLAIN,
                );
                gl.context
                    .set_sampler_views(fragment, 0, 1, 0, Some(&[Some(&view)]));
                for level in first..LEVELS {
                    let [w, h, deep] = level_of(target, size, level);
                    let deep = if target == PIPE_TEXTURE_2D_ARRAY {
                        2
                    } else {
                        deep
                    };
                    let level_of_it = level;
                    for z in 0..deep {
                        let level = level_of_it - first;
                        // Each pixel of the picture a texel of the part, the later ones again.
                        let source = format!(
                            "#version 400
in vec2 pixel;
uniform {kind} s;
layout(location = 0) out uvec4 colour;
void main() {{
    int n = (int(pixel.x) + 4 * int(pixel.y)) % {};
    ivec2 at = ivec2(n % {w}, n / {w});
    uvec4 v = texelFetch(s, {}, {level});
    colour = {};
    if (textureSize(s, {level}).xy != ivec2({w}, {h})) colour = uvec4(77u);
}}",
                            w * h,
                            place.replace('Z', &z.to_string()),
                            // Of a word, its bytes, lowest first.
                            if format == SEEN {
                                "v"
                            } else {
                                "(v.xxxx >> uvec4(0, 8, 16, 24)) & 255u"
                            },
                        );
                        over(gl, "0.0", &source);
                        super::settings::square(gl);
                        let want: Vec<u8> = (0..16)
                            .flat_map(|n| {
                                let n = n % (w * h);
                                texel(level_of_it, z + layers[0], n % w, n / w)
                            })
                            .collect();
                        let got = gl.texels(&picture, 0, 0, 4);
                        assert_eq!(
                            got, want,
                            "{format} of {target} {size:?}, level {level_of_it} from {first}, {z}"
                        );
                    }
                }
            }
        }
        holds(gl, (&texture, target, size), |_, _| None, "sampled");
    }
    gl.ok();
}

/// A draw into any part of a texture, as its own format or as another, changes what it covers of it and nothing else.
fn every_part_of_a_texture_is_drawn_into_as_it_is_seen<B: HostWindows>(gl: &Gl<B>) {
    let shown = |n: u32| {
        gl.context.set_viewport_states(
            0,
            &[ViewportState {
                scale: [n as f32 / 2.0, 0.5, 0.5],
                translate: [n as f32 / 2.0, 0.5, 0.5],
                swizzle_x: values::ViewportSwizzle(0),
                swizzle_y: values::ViewportSwizzle(2),
                swizzle_z: values::ViewportSwizzle(4),
                swizzle_w: values::ViewportSwizzle(6),
            }],
        );
    };
    for (target, size) in SHAPES {
        for format in [HELD, SEEN] {
            for (level, z) in [(0, 0), (0, size[2] - 1), (1, size[2] / 2), (3, 0)] {
                let [w, h, deep] = level_of(target, size, level);
                if z >= deep {
                    continue;
                }
                let texture = made(gl, target, size);
                let surface = |texture: Option<&'_ Held<B>>| Surface {
                    reference: Reference { count: 0 },
                    format: values::Format(texture.map_or(0, |_| format)),
                    nr_samples: 0,
                    first_layer: z,
                    last_layer: z,
                    level,
                    texture: None,
                };
                let mut cbufs: [Surface<'_, Resource<B>>; 8] =
                    std::array::from_fn(|_| surface(None));
                cbufs[0] = Surface {
                    texture: Some(&texture),
                    ..surface(Some(&texture))
                };
                gl.context.set_framebuffer_state(&FramebufferState {
                    width: w,
                    height: h,
                    layers: 0,
                    samples: 0,
                    nr_cbufs: 1,
                    pls_enabled: false,
                    downscale_cbufs: false,
                    _pad: 0,
                    viewmask: 0,
                    cbufs,
                    zsbuf: surface(None),
                    resolve: None,
                });
                let source = match format == SEEN {
                    true => {
                        "#version 330\nlayout(location = 0) out uvec4 c;\nvoid main() { c = uvec4(7, 8, 9, 10); }"
                    }
                    false => {
                        "#version 330\nlayout(location = 0) out uvec4 c;\nvoid main() { c = uvec4(0x0a090807u, 0, 0, 0); }"
                    }
                };
                over(gl, "0.0", source);
                // The first row of all but the last column, where there is more than one.
                let wide = (w - 1).max(1);
                shown(wide);
                super::settings::square(gl);
                gl.context.texture_barrier(0);
                let changed = |of: u32, at: u32| {
                    ((of, at) == (level, z)).then(|| {
                        let mut part = part(level, z, w, h);
                        for x in 0..wide as usize {
                            part[4 * x..4 * x + 4].copy_from_slice(&[7, 8, 9, 10]);
                        }
                        part
                    })
                };
                let what = format!("{format} of {target}, level {level}, {z}");
                holds(gl, (&texture, target, size), changed, &what);
            }
        }
    }
    gl.ok();
}

/// A program that loads and stores an image of any part of a texture, as its own format or as another, is given its texels and
/// changes those it names of it and nothing else: of one layer or slice, or of all of them.
fn every_part_of_a_texture_is_stored_into_as_it_is_seen<B: HostWindows>(gl: &Gl<B>) {
    for (target, size) in SHAPES {
        for format in [HELD, SEEN] {
            for (level, single) in [(0, true), (1, true), (3, true), (0, false), (1, false)] {
                let [w, h, deep] = level_of(target, size, level);
                let texture = made(gl, target, size);
                let last = deep - 1;
                let flat = single || target == PIPE_TEXTURE_2D;
                let kind = match (flat, target) {
                    (true, _) => "uimage2D",
                    (false, PIPE_TEXTURE_2D_ARRAY) => "uimage2DArray",
                    _ => "uimage3D",
                };
                // The last texel of the last layer is moved into the first, turned over.
                let place = |x: u32, y: u32| match flat {
                    true => format!("ivec2({x}, {y})"),
                    false => format!("ivec3({x}, {y}, {last})"),
                };
                let (layout, turned) = match format == SEEN {
                    true => ("rgba8ui", "v.wzyx"),
                    false => ("r32ui", "uvec4(bitfieldReverse(v.x))"),
                };
                let source = format!(
                    "#version 430
layout(local_size_x = 1) in;
layout({layout}, binding = 0) uniform {kind} p;
void main() {{
    if (gl_GlobalInvocationID.x != 0u) return;
    uvec4 v = imageLoad(p, {});
    imageStore(p, {}, {turned});
}}",
                    place(w - 1, h - 1),
                    place(0, 0),
                );
                let first = if single { last } else { 0 };
                let mut view = image(&texture, format, (first, level), [0, 0]);
                view.u.tex.last_layer = last;
                view.u.tex.single_layer_view = single;
                run(gl, &source, view);
                let changed = |of: u32, z: u32| {
                    ((of, z) == (level, last)).then(|| {
                        let mut part = part(level, z, w, h);
                        let moved = texel(level, z, w - 1, h - 1);
                        let word = u32::from_le_bytes(moved);
                        let bytes = match format == SEEN {
                            true => word.swap_bytes(),
                            false => word.reverse_bits(),
                        };
                        part[..4].copy_from_slice(&bytes.to_le_bytes());
                        part
                    })
                };
                let what = format!("{layout} {kind} of {target}, level {level}");
                holds(gl, (&texture, target, size), changed, &what);
            }
        }
    }
    gl.ok();
}
