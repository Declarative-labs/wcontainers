//! What a call leaves where the device refuses the objects it asks for, as one out of memory does: nothing but what its context
//! gives back when it goes, and a context that makes the same call as if it had never been refused.

use super::contexts::beside;
use super::primitives::layers_of;
use super::seen::{image, into, run};
use super::settings::{filled, over};
use super::stages::{PLAIN, plain_sampler, view_of};
use super::*;
use values::MesaPrim as P;
use values::MesaShaderStage as S;

/// Makes `call` in a context of its own with every object the device is asked for refused past the first, the second and so on,
/// until it asks for no more; `ready` makes what it uses. After each the same context makes the call again, unrefused: what
/// `seen` then reads is what it reads where nothing was ever refused. Then everything is given back. Each refusal but the last is
/// told to the program where `told`, as of every call but a frame's, which is not shown. Gives how many times the call was refused.
fn each_refused<B: StandaloneGpu, T>(
    device: Traced<B>,
    told: bool,
    ready: impl Fn(&Gl<Traced<B>>) -> T,
    call: impl Fn(&Gl<Traced<B>>, &T),
    seen: impl Fn(&Gl<Traced<B>>, &T) -> Vec<u8>,
) -> u32
where
    Traced<B>: HostWindows,
{
    let driver = Driver::new(device, CString::new("a device").expect("a name"));
    let context = driver.context_create(0, 0).expect("a context");
    let first = Gl::new((driver, context));
    let shared = &first.driver.shared;
    let guilty = values::ResetStatus(PIPE_GUILTY_CONTEXT_RESET);
    let before = shared.backend().held();
    let made = |refused: Option<u32>| {
        let gl = beside(&first);
        let used = ready(&gl);
        shared.backend().refuse_after(refused);
        call(&gl, &used);
        let unused = shared.backend().refuse_after(None);
        let guilty = gl.context.get_device_reset_status() == guilty;
        if refused.is_some() {
            call(&gl, &used);
        }
        let got = seen(&gl, &used);
        drop(used);
        gl.context.destroy();
        let left = shared.backend().held() - before;
        assert_eq!(left, 0, "{refused:?} objects given");
        assert_eq!(shared.backend().status(), DeviceStatus::Ok);
        (got, unused, guilty)
    };
    let (want, _, guilty) = made(None);
    assert!(!guilty, "refused though nothing was");
    let mut each = Vec::new();
    loop {
        let given = each.len() as u32;
        let (got, unused, guilty) = made(Some(given));
        assert_eq!(got, want, "after a call given {given} objects");
        if unused.is_some_and(|unused| unused > 0) {
            break;
        }
        each.push(guilty);
    }
    // The last was given as many as it asked for.
    let refused = each.len() - 1;
    let want = (0..=refused).map(|given| given < refused && told);
    assert!(each.iter().copied().eq(want), "{each:?}");
    first.context.destroy();
    refused as u32
}

/// A draw into a target seen in another format, from restarted indices rewritten on the host, of a program whose block is longer
/// than its range and whose texture is of another kind of value than it reads.
fn a_draw<B: StandaloneGpu>(device: Traced<B>) -> u32
where
    Traced<B>: HostWindows,
{
    let cut = 77u16;
    each_refused(
        device,
        true,
        |gl| {
            let target = gl.target();
            let indices: [u16; 9] = [0, 1, 2, 3, cut, 0, 1, 2, 3];
            let indices = gl.buffer(&indices.map(u16::to_le_bytes).concat());
            let words = gl.buffer(&[1u32, 2, 3, 4].map(u32::to_le_bytes).concat());
            let texture = gl.target();
            let own = (PIPE_TEXTURE_2D, PIPE_FORMAT_R8G8B8A8_UNORM);
            let view = view_of(gl, &texture, own, [0, 0], [0, 0], PLAIN);
            let sampler = gl.context.create_sampler_state(&plain_sampler());
            (target, indices, words, view, sampler.expect("a sampler"))
        },
        |gl, (target, indices, words, view, sampler)| {
            let fragment = S::MESA_SHADER_FRAGMENT;
            over(
                gl,
                "0.0",
                "#version 330
layout(std140) uniform Words { uvec4 words[2]; };
uniform usampler2D one;
layout(location = 0) out uvec4 colour;
void main() { colour = words[0] + words[1] + texelFetch(one, ivec2(0), 0); }",
            );
            for slot in [0, 1] {
                let range = ConstantBuffer {
                    buffer: Some(words),
                    buffer_offset: 0,
                    buffer_size: 16,
                    user_buffer: None,
                };
                gl.context.set_constant_buffer(fragment, slot, Some(&range));
            }
            gl.context
                .bind_sampler_states(fragment, 0, &[Some(sampler)]);
            gl.context
                .set_sampler_views(fragment, 0, 1, 0, Some(&[Some(view)]));
            into(gl, target, PIPE_FORMAT_R8G8B8A8_UINT);
            let info = DrawInfo {
                index_size: 2,
                primitive_restart: true,
                restart_index: cut.into(),
                index: DrawInfoIndex {
                    resource: Some(indices),
                    user: None,
                },
                ..drawn(P::MESA_PRIM_TRIANGLE_STRIP)
            };
            gl.draw(&info, &[(0, 9, 0)]);
        },
        |gl, (target, ..)| {
            let got = gl.texels(target, 0, 0, 4);
            assert_eq!(got, [1, 2, 3, 5].repeat(16));
            got
        },
    )
}

/// Blits of colour, scaled and into a target seen in another format, and of depth and stencil turned over.
fn blits<B: StandaloneGpu>(device: Traced<B>) -> u32
where
    Traced<B>: HostWindows,
{
    let both = PIPE_FORMAT_Z32_FLOAT_S8X24_UINT;
    each_refused(
        device,
        true,
        |gl| {
            let small = |format, texels: &[u8]| {
                let t = gl.texture(PIPE_TEXTURE_2D, format, [2, 2, 1], 1, 0);
                let row = texels.len() as u32 / 2;
                gl.write(&t, 0, [0, 0, 0, 2, 2, 1], texels, row);
                t
            };
            let colours: Vec<u8> = (1..17).collect();
            let deep = [0.1f32, 0.2, 0.3, 0.4].map(f32::to_bits);
            let deep = [
                [deep[0], 1],
                [deep[1], 0x80],
                [deep[2], 0xa5],
                [deep[3], 0x5a],
            ];
            let deep = deep.concat().into_iter().flat_map(u32::to_le_bytes);
            [
                small(PIPE_FORMAT_R8G8B8A8_UINT, &colours),
                gl.target(),
                small(both, &deep.collect::<Vec<_>>()),
                small(both, &[0; 32]),
            ]
        },
        |gl, [from, to, deep, turned]| {
            let whole = area(0, 0, 0, 2, 2, 1);
            let mut info = blit(
                (from, 0, whole),
                (to, 0, area(0, 0, 0, 4, 4, 1)),
                PIPE_MASK_RGBA,
            );
            info.dst.format = values::Format(PIPE_FORMAT_R8G8B8A8_UINT);
            gl.context.blit(&info);
            let over = area(0, 2, 0, 2, -2, 1);
            gl.context
                .blit(&blit((deep, 0, over), (turned, 0, whole), PIPE_MASK_ZS));
        },
        |gl, [_, to, _, turned]| {
            let texel = |n: u8| [4 * n + 1, 4 * n + 2, 4 * n + 3, 4 * n + 4];
            let row = |a, b| [texel(a), texel(a), texel(b), texel(b)].concat().repeat(2);
            let colours = gl.texels(to, 0, 0, 4);
            assert_eq!(colours, [row(0, 1), row(2, 3)].concat());
            let depths = gl.texels(turned, 0, 0, 4);
            assert_eq!(depths, floats(&[0.3, 0.4, 0.1, 0.2]));
            let stencils = gl.aspect(turned, 0, 0, 1, true);
            assert_eq!(stencils, [0xa5, 0x5a, 0x01, 0x80]);
            [colours, depths, stencils].concat()
        },
    )
}

/// A copy of texels between textures of two formats, or an upload of a part of a level of depth.
fn copies<B: StandaloneGpu>(device: Traced<B>, uploads: bool) -> u32
where
    Traced<B>: HostWindows,
{
    let copy = |gl: &Gl<Traced<B>>, [from, to, depth]: &[Held<Traced<B>>; 3], uploads: bool| {
        let whole = pipe_box([0, 0, 0, SIDE, SIDE, 1]);
        match uploads {
            false => gl
                .context
                .resource_copy_region(to, 0, 0, 0, 0, from, 0, &whole),
            true => gl.write(depth, 0, [1, 1, 0, 2, 2, 1], &floats(&[0.5; 4]), 8),
        }
    };
    each_refused(
        device,
        true,
        |gl| {
            let from = gl.target();
            filled(gl, &from, [1, 2, 3, 4]);
            let made = |format| {
                let made = gl.texture(PIPE_TEXTURE_2D, format, [SIDE, SIDE, 1], 1, 0);
                filled(gl, &made, [0; 4]);
                made
            };
            [
                from,
                made(PIPE_FORMAT_R32_UINT),
                made(PIPE_FORMAT_Z32_FLOAT),
            ]
        },
        |gl, held| copy(gl, held, uploads),
        |gl, held| {
            copy(gl, held, !uploads);
            let [_, to, depth] = held;
            let words = gl.texels(to, 0, 0, 4);
            assert_eq!(words, [1, 2, 3, 4].repeat(16));
            let depths = gl.texels(depth, 0, 0, 4);
            let row = [0.0f32, 0.5, 0.5, 0.0];
            assert_eq!(depths, floats(&[[0.0; 4], row, row, [0.0; 4]].concat()));
            [words, depths].concat()
        },
    )
}

/// Draws into `colour` and the larger `depth`, for which the device's pass takes a target of its own.
fn unlike<B: HostWindows>(gl: &Gl<B>, colour: &Held<B>, depth: &Held<B>) {
    gl.framebuffer(&[colour], Some(depth));
}

/// A clear that waits for its pass, which `call` opens and closes, of targets of unlike sizes.
fn a_clear_waiting<B: StandaloneGpu>(
    device: Traced<B>,
    call: fn(&Gl<Traced<B>>, &[Held<Traced<B>>; 3]),
) -> u32
where
    Traced<B>: HostWindows,
{
    each_refused(
        device,
        true,
        |gl| {
            let of = |format, side| gl.texture(PIPE_TEXTURE_2D, format, [side, side, 1], 1, 0);
            let other = gl.target();
            filled(gl, &other, [3; 4]);
            [gl.target(), of(PIPE_FORMAT_Z32_FLOAT, 2 * SIDE), other]
        },
        |gl, held| {
            unlike(gl, &held[0], &held[1]);
            let red = [1.0f32, 0.0, 0.0, 1.0].map(f32::to_bits);
            let all = PIPE_CLEAR_COLOR0 | PIPE_CLEAR_DEPTH;
            gl.context.clear(all, 0, 0, None, &red, 0.5, 0);
            call(gl, held);
        },
        |gl, [colour, depth, other]| {
            let red = gl.texels(colour, 0, 0, 4);
            assert_eq!(red, [255, 0, 0, 255].repeat(16));
            let depths = gl.texels(depth, 0, 0, 4);
            let own = |n: usize| if n % 8 < 4 && n / 8 < 4 { 0.5 } else { 0.0 };
            let own: Vec<f32> = (0..64).map(own).collect();
            // What lies past the smaller target OpenGL leaves open.
            let near = depths.as_chunks::<4>().0.iter().zip(&own);
            assert!(
                near.clone()
                    .all(|(got, want)| *want == 0.0 || *got == want.to_le_bytes())
            );
            [red, gl.texels(other, 0, 0, 4)].concat()
        },
    )
}

/// A clear of each layer attached, of colour and of depth and stencil, and one of a rectangle of a surface alone.
fn clears<B: StandaloneGpu>(device: Traced<B>) -> u32
where
    Traced<B>: HostWindows,
{
    each_refused(
        device,
        true,
        |gl| {
            let array = |format| gl.texture(PIPE_TEXTURE_2D_ARRAY, format, [SIDE, SIDE, 3], 1, 0);
            let made = [
                array(PIPE_FORMAT_R8G8B8A8_UNORM),
                array(PIPE_FORMAT_Z32_FLOAT_S8X24_UINT),
            ];
            layers_of(gl, &made[0], Some(&made[1]), [0, 2]);
            made
        },
        |gl, [colour, _]| {
            let red = [1.0f32, 0.0, 0.0, 1.0].map(f32::to_bits);
            let blue = [0.0f32, 0.0, 1.0, 1.0].map(f32::to_bits);
            let all = PIPE_CLEAR_COLOR0 | PIPE_CLEAR_DEPTH | PIPE_CLEAR_STENCIL;
            gl.context.clear(all, 0, 0, None, &red, 0.5, 7);
            let surface = Surface {
                reference: Reference { count: 0 },
                format: colour.template.format,
                nr_samples: 0,
                first_layer: 1,
                last_layer: 1,
                level: 0,
                texture: Some(colour),
            };
            gl.context
                .clear_render_target(&surface, &blue, 0, 0, 2, SIDE, false);
        },
        |gl, [colour, both]| {
            let mut all = Vec::new();
            for layer in 0..3 {
                let left = if layer == 1 {
                    [0, 0, 255, 255]
                } else {
                    [255, 0, 0, 255]
                };
                let row = [left.repeat(2), [255, 0, 0, 255].repeat(2)].concat();
                assert_eq!(gl.texels(colour, 0, layer, 4), row.repeat(4), "{layer}");
                let depths = gl.texels(both, 0, layer, 4);
                assert_eq!(depths, floats(&[0.5; 16]), "{layer}");
                let stencils = gl.aspect(both, 0, layer, 1, true);
                assert_eq!(stencils, [7; 16], "{layer}");
                all.extend([depths, stencils].concat());
            }
            all
        },
    )
}

/// A geometry program's draw into each layer it names, counted by a query of samples and one of primitives.
fn a_geometry_programs_draw() -> u32 {
    let queries = [
        values::QueryType::PIPE_QUERY_OCCLUSION_COUNTER,
        values::QueryType::PIPE_QUERY_PRIMITIVES_GENERATED,
    ];
    each_refused(
        webgpu(),
        true,
        |gl| {
            let layers = gl.texture(
                PIPE_TEXTURE_2D_ARRAY,
                PIPE_FORMAT_R8G8B8A8_UNORM,
                [SIDE, SIDE, 2],
                1,
                0,
            );
            layers_of(gl, &layers, None, [0, 1]);
            layers
        },
        |gl, _| {
            gl.program(&Sources {
                vertex: Some(
                    "#version 330
flat out int number;
void main() { number = gl_VertexID; gl_Position = vec4(0.0); }",
                ),
                geometry: Some(
                    "#version 330
layout(points) in;
layout(triangle_strip, max_vertices = 4) out;
flat in int number[];
void main() {
    for (int i = 0; i < 4; i++) {
        gl_Position = vec4(2.0 * float(i & 1) - 1.0, 2.0 * float(i >> 1) - 1.0, 0.0, 1.0);
        gl_Layer = number[0];
        EmitVertex();
    }
}",
                ),
                fragment: Some(WHITE),
                ..Sources::default()
            });
            gl.vertices(&[], &[]);
            // Neither query is had where the device gives it nothing.
            let begun = queries.map(|kind| {
                let query = gl.context.create_query(kind, 0)?;
                match gl.context.begin_query(query) {
                    Ok(begun) => Some(begun),
                    Err(query) => {
                        gl.context.destroy_query(query);
                        None
                    }
                }
            });
            gl.draw(&drawn(P::MESA_PRIM_POINTS), &[(0, 2, 0)]);
            for query in begun.into_iter().flatten() {
                match gl.context.end_query(query) {
                    Ok(query) => gl.context.destroy_query(query),
                    Err(query) => gl.context.destroy_query_active_query(query),
                }
            }
        },
        |gl, layers| {
            let both = [0, 1].map(|layer| gl.texels(layers, 0, layer, 4)).concat();
            assert_eq!(both, [255; 128]);
            both
        },
    )
}

/// A dispatch over an image seen in another format than its texture's, and one that changes a texel at once.
fn dispatches() -> u32 {
    each_refused(
        webgpu(),
        true,
        |gl| {
            [PIPE_FORMAT_R8G8B8A8_UNORM, PIPE_FORMAT_R32_UINT].map(|format| {
                let mut template = template_of(PIPE_TEXTURE_2D, [2, 1, 1], 1, format);
                template.bind = PIPE_BIND_SHADER_IMAGE | PIPE_BIND_SAMPLER_VIEW;
                let made = gl.driver.resource_create(&template).expect("a texture");
                Arc::new(made)
            })
        },
        |gl, [bytes, words]| {
            for texture in [bytes, words] {
                gl.write(texture, 0, [0, 0, 0, 2, 1, 1], &[1, 0, 0, 0, 2, 0, 0, 0], 8);
            }
            let program = |change: &str| {
                format!(
                    "#version 430
layout(local_size_x = 1) in;
layout(r32ui, binding = 0) uniform uimage2D held;
void main() {{ ivec2 at = ivec2(gl_GlobalInvocationID.x, 0); {change}; }}"
                )
            };
            let word = PIPE_FORMAT_R32_UINT;
            let stored = program("imageStore(held, at, imageLoad(held, at) + 256u)");
            run(gl, &stored, image(bytes, word, (0, 0), [0, 0]));
            let added = program("imageAtomicAdd(held, at, 512u)");
            run(gl, &added, image(words, word, (0, 0), [0, 0]));
        },
        |gl, [bytes, words]| {
            let got = [bytes, words].map(|texture| gl.texels(texture, 0, 0, 4));
            assert_eq!(got[0], [1, 1, 0, 0, 2, 1, 0, 0]);
            assert_eq!(got[1], [1, 2, 0, 0, 2, 2, 0, 0]);
            got.concat()
        },
    )
}

/// A frame painted into its device context, blue first, of which the device keeps nothing.
fn a_frame() -> u32 {
    each_refused(
        recorder(),
        false,
        |gl| gl.target(),
        |gl, picture| {
            let context = Some(&gl.context);
            gl.driver.flush_frontbuffer(context, picture, 0, 0, 7, &[]);
        },
        |gl, picture| {
            let host = &crate::driver::tests::HOST;
            let painted = host.with_borrow_mut(|host| host.painted.pop());
            let own = gl.texels(picture, 0, 0, 4);
            let texels = own.as_chunks::<4>().0.iter();
            let blue_first = texels.flat_map(|&[r, g, b, a]| [b, g, r, a]).collect();
            assert_eq!(painted, Some((7, SIDE, SIDE, blue_first)));
            painted.map(|(.., rows)| rows).unwrap_or_default()
        },
    )
}

/// Each call asks for at least so many objects one after another, and leaves none wherever it is refused.
#[test]
fn a_refused_draw_blit_or_clear_leaves_nothing_on_the_recorder() {
    assert!(a_draw(recorder()) > 8);
    assert!(blits(recorder()) > 20);
    assert!(clears(recorder()) > 4);
    assert!(a_frame() > 5);
    assert!(copies(recorder(), false) >= 1);
    assert!(copies(recorder(), true) >= 1);
}

/// A clear waits for the pass that makes it: one that is refused is told to the call that asked for the pass, whether a barrier, another
/// framebuffer or a draw.
#[test]
fn a_refused_clear_is_told_to_the_call_that_makes_it() {
    let barrier = |gl: &Gl<_>, _: &[_; 3]| gl.context.texture_barrier(0);
    let another = |gl: &Gl<_>, held: &[_; 3]| gl.framebuffer(&[&held[2]], None);
    assert!(a_clear_waiting(recorder(), barrier) >= 2);
    assert!(a_clear_waiting(recorder(), another) >= 2);
    let seen_otherwise = |gl: &Gl<_>, held: &[_; 3]| into(gl, &held[2], PIPE_FORMAT_R32_UINT);
    assert!(a_clear_waiting(webgpu(), seen_otherwise) >= 2);
}

#[test]
fn a_refused_draw_blit_or_clear_leaves_nothing_on_webgpu() {
    assert!(a_draw(webgpu()) > 8);
    assert!(blits(webgpu()) > 20);
    assert!(clears(webgpu()) > 4);
    assert!(copies(webgpu(), false) >= 1);
    assert!(copies(webgpu(), true) >= 1);
}

#[test]
fn a_refused_dispatch_leaves_nothing() {
    assert!(dispatches() > 8);
}

#[test]
fn a_refused_draw_of_a_geometry_program_leaves_nothing() {
    assert!(a_geometry_programs_draw() > 20);
}
