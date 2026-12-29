//! What queries answer beyond one draw: counts of samples that a program, a test or a mask decides, answers asked for without
//! waiting, the draws they condition, and more queries and more draws than are held at once.

use super::settings::{filled, over, square};
use super::*;
use values::MesaPrim as P;
use values::QueryType as Q;
use wcontainers_gpu::slow::SlowPath;

on_each_device! {
    more_queries_than_a_set_holds_answer_each_its_own
    a_query_counts_what_its_draws_leave;
    a_count_takes_the_samples_a_draw_keeps
    more_draws_than_are_held_are_counted
    a_fan_or_a_loop_is_counted_as_it_is_drawn
    a_condition_is_known_before_the_draw_it_decides
    a_dispatch_keeps_to_the_condition
    a_count_keeps_to_the_level_and_layer_drawn_into
    an_answer_not_yet_there_holds_up_nothing
    a_count_takes_every_instance_over_one_pixel
    an_answer_not_waited_for_comes_in_time
}

/// Draws the pixels of row 0 by points from `first`, `count` of them.
fn dots<B: HostWindows>(gl: &Gl<B>, first: u32, count: u32) {
    gl.draw(&drawn(P::MESA_PRIM_POINTS), &[(first, count, 0)]);
}

fn dotted<B: HostWindows>(gl: &Gl<B>) -> Held<B> {
    let target = gl.target();
    gl.framebuffer(&[&target], None);
    gl.vertices(&[], &[]);
    gl.program(&Sources {
        vertex: Some(
            "#version 330
void main() { gl_Position = vec4((float(gl_VertexID % 4) + 0.5) / 2.0 - 1.0, -0.75, 0.0, 1.0); }",
        ),
        fragment: Some(WHITE),
        ..Sources::default()
    });
    target
}

/// Of thousands of queries begun and ended, more than one set of the device's holds, each answers for its own draws.
fn more_queries_than_a_set_holds_answer_each_its_own<B: HostWindows>(gl: &Gl<B>) {
    let target = dotted(gl);
    let mut kept = Vec::new();
    for n in 0..4300u32 {
        let query = gl.begun(Q::PIPE_QUERY_OCCLUSION_PREDICATE);
        // A few of them, on both sides of where a set ends, see something.
        let sees = [1, 2047, 2049, 4095, 4097, 4298].contains(&n);
        if sees {
            dots(gl, 0, 1);
        }
        let query = gl.ended(query);
        match sees || n % 64 == 0 {
            true => kept.push((n, sees, query)),
            false => gl.context.destroy_query(query),
        }
    }
    for (n, sees, query) in kept {
        assert_eq!(gl.result(&query), u64::from(sees), "query {n}");
        gl.context.destroy_query(query);
    }
    assert_eq!(
        gl.texels(&target, 0, 0, 4)[..8],
        [255, 255, 255, 255, 0, 0, 0, 0]
    );
    gl.ok();
}

/// A predicate asks the device alone; one paused as it ends counts again when it is begun again; pausing one twice, or going on
/// with one that runs, changes nothing; a query that is only ended is a timestamp and no other.
fn a_query_counts_what_its_draws_leave<B: HostWindows>(gl: &Gl<B>) {
    let _target = dotted(gl);
    let replays = || {
        let counts = gl.driver.shared.backend().slow_paths().counts;
        counts[SlowPath::OcclusionCountReplay as usize]
    };
    let c = &gl.context;
    let before = replays();
    let query = gl.begun(Q::PIPE_QUERY_OCCLUSION_PREDICATE);
    c.set_active_query_state(true);
    dots(gl, 0, 2);
    c.set_active_query_state(false);
    c.set_active_query_state(false);
    let query = gl.ended(query);
    assert_eq!(gl.result(&query), 1);
    assert_eq!(replays(), before, "no draw is drawn again for a predicate");
    // Begun again, though it was paused.
    let query = c.begin_query(query).unwrap_or_else(|_| panic!("begun"));
    dots(gl, 0, 2);
    let query = gl.ended(query);
    assert_eq!(gl.result(&query), 1);
    let query = c.begin_query(query).unwrap_or_else(|_| panic!("begun"));
    let query = gl.ended(query);
    assert_eq!(gl.result(&query), 0);
    // Two counts of what is made at once each take every draw.
    let made = [(); 2].map(|()| gl.begun(Q::PIPE_QUERY_PRIMITIVES_GENERATED));
    dots(gl, 0, 3);
    dots(gl, 0, 2);
    for query in made {
        let query = gl.ended(query);
        assert_eq!(gl.result(&query), 5);
        c.destroy_query(query);
    }
    // Of two parts, about a time that counts for none, the second alone sees something; and then the first.
    let mut query = query;
    let nowhere = "#version 330
layout(location = 0) out vec4 colour;
void main() { discard; }";
    for parts in [[nowhere, WHITE], [WHITE, nowhere], [nowhere, nowhere]] {
        let begun = c.begin_query(query).unwrap_or_else(|_| panic!("begun"));
        for (at, part) in parts.into_iter().enumerate() {
            c.set_active_query_state(true);
            over(gl, "0.0", part);
            square(gl);
            c.set_active_query_state(false);
            over(gl, "0.0", if at == 0 { WHITE } else { nowhere });
            square(gl);
        }
        query = gl.ended(begun);
        c.set_active_query_state(true);
        let sees = parts.contains(&WHITE);
        assert_eq!(gl.result(&query), u64::from(sees), "{parts:?}");
    }
    // As many samples as a byte counts to and one more, whose lowest byte is nought.
    let wide = gl.texture(
        PIPE_TEXTURE_2D,
        PIPE_FORMAT_R8G8B8A8_UNORM,
        [16, 16, 1],
        1,
        0,
    );
    gl.framebuffer(&[&wide], None);
    over(gl, "0.0", WHITE);
    let query = c.begin_query(query).unwrap_or_else(|_| panic!("begun"));
    square(gl);
    let query = gl.ended(query);
    assert_eq!(gl.result(&query), 1);
    c.destroy_query(query);
    for kind in [
        Q::PIPE_QUERY_OCCLUSION_PREDICATE,
        Q::PIPE_QUERY_TIME_ELAPSED,
        Q::PIPE_QUERY_PRIMITIVES_GENERATED,
    ] {
        assert!(c.create_query_end_only_query(kind, 0).is_none(), "{kind:?}");
    }
    assert!(c.create_query(Q::PIPE_QUERY_GPU_FINISHED, 0).is_none());
    gl.ok();
}

/// A count of samples takes those a draw leaves in its target: by its alpha where that is their coverage, by its depth and stencil
/// as they were before the draw though the draw changes them, and by a program's own discards; over a framebuffer of nothing, of
/// its size and samples.
fn a_count_takes_the_samples_a_draw_keeps<B: HostWindows>(gl: &Gl<B>) {
    let counted = |draw: &dyn Fn()| gl.counted(Q::PIPE_QUERY_OCCLUSION_COUNTER, draw);
    let of = |format, samples| gl.texture(PIPE_TEXTURE_2D, format, [SIDE, SIDE, 1], 1, samples);
    let many = of(PIPE_FORMAT_R8G8B8A8_UNORM, 4);
    gl.framebuffer(&[&many], None);
    gl.raster_of(|state| state.multisample = 1);
    let half = "#version 330
layout(location = 0) out vec4 colour;
void main() { colour = vec4(1.0, 1.0, 1.0, 0.5); }";
    for (covers, want) in [(0, 64), (1, 32)] {
        gl.blend_of(|state| state.alpha_to_coverage = covers);
        over(gl, "0.0", half);
        assert_eq!(counted(&|| square(gl)), want, "alpha to coverage {covers}");
    }
    gl.blend(0xf, false);
    let (target, deep) = (gl.target(), of(PIPE_FORMAT_Z32_FLOAT_S8X24_UINT, 0));
    gl.framebuffer(&[&target], Some(&deep));
    let cleared = || {
        let both = PIPE_CLEAR_DEPTH | PIPE_CLEAR_STENCIL;
        gl.context.clear(both, 0, 0, None, &[0; 4], 1.0, 0);
    };
    // Each draw writes what makes a second like it fail.
    for (what, depth, stencil) in [
        ("nearer", Some(PIPE_FUNC_LESS), None),
        ("not yet marked", None, Some(PIPE_FUNC_NOTEQUAL)),
        ("both", Some(PIPE_FUNC_LESS), Some(PIPE_FUNC_NOTEQUAL)),
    ] {
        gl.depth_stencil(depth, stencil);
        gl.context.set_stencil_ref(StencilRef { ref_value: [1, 1] });
        cleared();
        over(gl, "0.0", WHITE);
        assert_eq!(counted(&|| square(gl)), 16, "{what}, first");
        assert_eq!(counted(&|| square(gl)), 0, "{what}, second");
        cleared();
        let both = counted(&|| {
            square(gl);
            square(gl);
        });
        assert_eq!(both, 16, "{what}, both at once");
    }
    gl.depth_stencil(None, None);
    over(
        gl,
        "0.0",
        "#version 330
in vec2 pixel;
layout(location = 0) out vec4 colour;
void main() { if (pixel.x < 1.0) discard; colour = vec4(1.0); }",
    );
    assert_eq!(counted(&|| square(gl)), 12, "a column discarded");
    // A framebuffer of nothing, whose size is its own.
    let surface = || Surface {
        reference: Reference { count: 0 },
        format: values::Format(PIPE_FORMAT_NONE),
        nr_samples: 0,
        first_layer: 0,
        last_layer: 0,
        level: 0,
        texture: None,
    };
    for ([width, height], samples, want) in [
        ([3u16, 2], 0, 6),
        ([2, 3], 0, 6),
        ([2, 4], 4, 32),
        ([1, 3], 0, 3),
        ([3, 1], 0, 3),
    ] {
        gl.context.set_framebuffer_state(&FramebufferState {
            width: width.into(),
            height: height.into(),
            layers: 0,
            samples,
            nr_cbufs: 0,
            pls_enabled: false,
            downscale_cbufs: false,
            _pad: 0,
            viewmask: 0,
            cbufs: std::array::from_fn(|_| surface()),
            zsbuf: surface(),
            resolve: None,
        });
        over(gl, "0.0", WHITE);
        let got = counted(&|| square(gl));
        assert_eq!(got, want, "{width} by {height} of {samples} samples");
        // The first column alone.
        gl.raster(true);
        let column = ScissorState {
            minx: 0,
            miny: 0,
            maxx: 1,
            maxy: 9,
        };
        gl.context.set_scissor_states(0, &[column]);
        let got = counted(&|| square(gl));
        assert_eq!(
            got,
            want / u64::from(width),
            "a column of {width} by {height}"
        );
        gl.raster(false);
    }
    gl.ok();
}

/// A fan and a loop are drawn, and counted while they are, by vertices and by indices of each width, once an instance; a loop
/// draws the line back to its first vertex. (Which line has a corner's pixel, if any, is the device's to say.)
pub(super) fn a_fan_or_a_loop_is_counted_as_it_is_drawn<B: HostWindows>(gl: &Gl<B>) {
    let target = gl.target();
    gl.framebuffer(&[&target], None);
    // Vertex 1 on goes round the picture's middle or its pixels' outer ones, a row further up each instance.
    let vertex = |by: &str| {
        format!(
            "#version 330
out float each;
void main() {{
    int n = gl_VertexID - 1;
    vec2 corner = vec2(n == 1 || n == 2, n > 1);
    gl_Position = vec4({by}, 0.0, 1.0);
    each = float(gl_InstanceID);
}}"
        )
    };
    let fragment = "#version 330
in float each;
layout(location = 0) out vec4 colour;
void main() { colour = vec4(51.0 * (each + 1.0), 0.0, 0.0, 255.0) / 255.0; }";
    let (fan, line) = (P::MESA_PRIM_TRIANGLE_FAN, P::MESA_PRIM_LINE_LOOP);
    let ring = "(corner * 3.0 + 0.5) / 2.0 - 1.0";
    let half = "corner * vec2(2.0, 1.0) - 1.0 + vec2(0.0, gl_InstanceID)";
    for (mode, places, instances, passed, rows) in [
        (fan, half, 2u32, 16u64, [51u8, 51, 102, 102].map(|r| [r; 4])),
        (
            line,
            ring,
            1,
            0,
            [[51; 4], [51, 0, 0, 51], [51, 0, 0, 51], [51; 4]],
        ),
    ] {
        gl.program(&Sources {
            vertex: Some(&vertex(places)),
            fragment: Some(fragment),
            ..Sources::default()
        });
        gl.vertices(&[], &[]);
        for size in [0u16, 1, 2, 4] {
            for user in [false, true] {
                let bytes: Vec<u8> = [9u32, 1, 2, 3, 4]
                    .iter()
                    .flat_map(|i| i.to_le_bytes().into_iter().take(size.into()))
                    .collect();
                let held = gl.buffer(&[bytes.as_slice(), &[0; 4]].concat());
                let info = DrawInfo {
                    index_size: size,
                    has_user_indices: user && size != 0,
                    instance_count: instances,
                    index: DrawInfoIndex {
                        resource: (size != 0 && !user).then_some(&held),
                        user: (size != 0 && user).then_some(&bytes),
                    },
                    ..drawn(mode)
                };
                for counts in [false, true] {
                    filled(gl, &target, [0; 4]);
                    let draw = || gl.draw(&info, &[(1, 4, 0)]);
                    let what = format!("{mode:?} by {size} bytes, in memory {user}, {counts}");
                    let got = match counts {
                        true => Some(gl.counted(Q::PIPE_QUERY_OCCLUSION_COUNTER, draw)),
                        false => {
                            draw();
                            None
                        }
                    };
                    let picture = gl.texels(&target, 0, 0, 4);
                    let mut reds: Vec<u8> = picture.chunks(4).map(|t| t[0]).collect();
                    let lit = reds.iter().filter(|r| **r != 0).count() as u64;
                    if mode == line {
                        for corner in [0, 3, 12, 15] {
                            reds[corner] = 51;
                        }
                    }
                    assert_eq!(reds, rows.concat(), "{what}");
                    // As many samples as pixels, but the corners' that two lines may both have.
                    let most = if mode == fan { passed } else { lit + 4 };
                    let got = got.unwrap_or(lit);
                    assert!((lit..=most).contains(&got), "{what}: {got} of {lit}");
                }
            }
        }
    }
    gl.ok();
}

/// The primitives of more draws than have a slot at once are counted, beside others counted at the same time, and a count begun
/// again starts at nought.
fn more_draws_than_are_held_are_counted<B: HostWindows>(gl: &Gl<B>) {
    let _target = dotted(gl);
    let way = super::ways::bound(gl, "by a geometry program");
    let ranges = vec![(3, 2, 0); 1030];
    let generated = gl.begun(Q::PIPE_QUERY_PRIMITIVES_GENERATED);
    let mut other = gl.begun(Q::PIPE_QUERY_PRIMITIVES_GENERATED);
    gl.draw(&drawn(way.mode), &ranges);
    for want in [2060, 6, 2] {
        let ended = gl.ended(other);
        assert_eq!(gl.result(&ended), want);
        assert_eq!(gl.result(&ended), want, "asked again");
        let begun = gl.context.begin_query(ended);
        other = begun.unwrap_or_else(|_| panic!("a query not begun again"));
        gl.draw(
            &drawn(way.mode),
            &ranges[..if want == 2060 { 3 } else { 1 }],
        );
    }
    // Two vertices are no triangle: nothing is made of them.
    let whole = super::ways::bound(gl, "by a geometry program of triangles");
    gl.draw(&drawn(whole.mode), &[(3, 2, 0)]);
    let ended = gl.ended(other);
    assert_eq!(gl.result(&ended), 2);
    let generated = gl.ended(generated);
    assert_eq!(gl.result(&generated), 2060 + 6 + 2 + 2);
    for query in [ended, generated] {
        gl.context.destroy_query(query);
    }
    gl.ok();
}

/// A draw on a condition waits for its answer, not yet asked for; the condition stays when another query goes, and goes with its
/// own.
fn a_condition_is_known_before_the_draw_it_decides<B: HostWindows>(gl: &Gl<B>) {
    let target = dotted(gl);
    let mode = values::RenderCondFlag(PIPE_RENDER_COND_WAIT);
    for kind in [
        Q::PIPE_QUERY_OCCLUSION_PREDICATE,
        Q::PIPE_QUERY_OCCLUSION_COUNTER,
    ] {
        for sees in [false, true] {
            for condition in [false, true] {
                filled(gl, &target, [0; 4]);
                let query = gl.begun(kind);
                if sees {
                    dots(gl, 0, 1);
                }
                let (query, other) = (gl.ended(query), gl.ended(gl.begun(kind)));
                gl.context.render_condition(Some(&query), condition, mode);
                gl.context.destroy_query(other);
                dots(gl, 2, 1);
                gl.context.destroy_query(query);
                dots(gl, 3, 1);
                let drawn = |yes: bool| if yes { [255u8; 4] } else { [0; 4] };
                let want = [drawn(sees), [0; 4], drawn(sees != condition), [255; 4]];
                let got = gl.texels(&target, 0, 0, 4);
                assert_eq!(got[..16], want.concat(), "{kind:?}, {sees}, {condition}");
            }
        }
    }
    gl.ok();
}

/// A dispatch is discarded while the condition discards, as every rendering command is (OpenGL 4.6, 2.4 and 10.9), and runs where
/// the condition is the other way round and once there is none.
fn a_dispatch_keeps_to_the_condition<B: HostWindows>(gl: &Gl<B>) {
    let _target = dotted(gl);
    let query = gl.ended(gl.begun(Q::PIPE_QUERY_OCCLUSION_PREDICATE));
    gl.program(&Sources {
        compute: Some(
            "#version 430
layout(local_size_x = 1) in;
layout(r32ui, binding = 0) uniform uimage2D told;
void main() { imageAtomicAdd(told, ivec2(0), 7u); }",
        ),
        ..Sources::default()
    });
    let word = PIPE_FORMAT_R32_UINT;
    let mut template = template_of(PIPE_TEXTURE_2D, [1, 1, 1], 1, word);
    template.bind = PIPE_BIND_SHADER_IMAGE;
    let told = Arc::new(gl.driver.resource_create(&template).expect("a texture"));
    gl.write(&told, 0, [0, 0, 0, 1, 1, 1], &[0; 4], 4);
    let image = super::seen::image(&told, word, (0, 0), [0, 0]);
    let stage = values::MesaShaderStage::MESA_SHADER_COMPUTE;
    gl.context.set_shader_images(stage, 0, 1, 0, Some(&[image]));
    let mode = values::RenderCondFlag(PIPE_RENDER_COND_WAIT);
    // The query saw nothing: it discards where an answer of nothing does.
    for (query, inverted, held) in [
        (Some(&query), false, 0u32),
        (Some(&query), true, 7),
        (Some(&query), false, 7),
        (None, false, 14),
    ] {
        gl.context.render_condition(query, inverted, mode);
        super::kept::dispatched(gl);
        let got = gl.texels(&told, 0, 0, 4);
        assert_eq!(got, held.to_le_bytes(), "inverted {inverted}");
    }
    gl.context.destroy_query(query);
    gl.ok();
}

/// A count of a draw that changes its depth takes the depths of the level and layer drawn into as they were before it, one side of
/// a stencil test as well as two, and leaves the rest of the texture.
fn a_count_keeps_to_the_level_and_layer_drawn_into<B: HostWindows>(gl: &Gl<B>) {
    let both = PIPE_FORMAT_Z32_FLOAT_S8X24_UINT;
    let deep = gl.texture(PIPE_TEXTURE_2D_ARRAY, both, [16, 8, 4], 3, 0);
    // Level 1 of layer 3 is of eight texels by four, the first two columns of each four nearer than the draw.
    let texels = |first: f32, marks: u32, count: u32| -> Vec<u8> {
        let depth = |n: u32| if n % 4 < 2 { first } else { 0.75 };
        (0..count)
            .flat_map(|n| [depth(n).to_bits(), marks].map(u32::to_le_bytes).concat())
            .collect()
    };
    for (level, layer) in (0..3u32).flat_map(|level| (0..4).map(move |layer| (level, layer))) {
        let [w, h] = [16u32 >> level, 8 >> level];
        let first = if (level, layer) == (1, 3) { 0.25 } else { 0.75 };
        let held = texels(first, 9, w * h);
        gl.write(&deep, level, [0, 0, layer, w, h, 1], &held, 8 * w);
    }
    let surface = |texture: Option<&'_ Held<B>>| Surface {
        reference: Reference { count: 0 },
        format: values::Format(if texture.is_some() { both } else { 0 }),
        nr_samples: 0,
        first_layer: 3,
        last_layer: 3,
        level: 1,
        texture: None,
    };
    gl.context.set_framebuffer_state(&FramebufferState {
        width: 8,
        height: 4,
        layers: 0,
        samples: 0,
        nr_cbufs: 0,
        pls_enabled: false,
        downscale_cbufs: false,
        _pad: 0,
        viewmask: 0,
        cbufs: std::array::from_fn(|_| surface(None)),
        zsbuf: Surface {
            texture: Some(&deep),
            ..surface(Some(&deep))
        },
        resolve: None,
    });
    over(gl, "0.0", "#version 330\nvoid main() {}");
    // The viewport's four columns by four rows, two columns of them farther than the draw at 0.5.
    let counted = || gl.counted(Q::PIPE_QUERY_OCCLUSION_COUNTER, || square(gl));
    gl.depth_stencil(Some(PIPE_FUNC_LESS), None);
    assert_eq!([counted(), counted()], [8, 0], "by depth");
    // A mark a draw changes, tested on both faces alike by the state of the front alone.
    gl.context.set_stencil_ref(StencilRef { ref_value: [9, 9] });
    gl.depth_stencil_of(None, Some(PIPE_FUNC_EQUAL), |state| {
        state.stencil[0].zpass_op = values::StencilOp(PIPE_STENCIL_OP_INCR);
        state.stencil[1].enabled = 0;
    });
    assert_eq!(
        [counted(), counted()],
        [16, 0],
        "by one side of the stencil"
    );
    for (level, layer) in (0..3u32).flat_map(|level| (0..4).map(move |layer| (level, layer))) {
        let [w, h] = [16u32 >> level, 8 >> level];
        let own = (level, layer) == (1, 3);
        let want: Vec<f32> = (0..w * h)
            .map(|n| match (own, n % 8) {
                (true, 0 | 1 | 4 | 5) => 0.25,
                (true, 2 | 3) => 0.5,
                _ => 0.75,
            })
            .collect();
        let what = format!("level {level}, layer {layer}");
        assert_eq!(gl.texels(&deep, level, layer, 4), floats(&want), "{what}");
        let marks = gl.aspect(&deep, level, layer, 1, true);
        let drawn = |n: usize| own && n % 8 < 4;
        let want: Vec<u8> = (0..marks.len()).map(|n| 9 + u8::from(drawn(n))).collect();
        assert_eq!(marks, want, "{what}");
    }
    gl.ok();
}

/// An answer the device has not come to yet is told to be none, at once, whichever kind it is, and comes later.
fn an_answer_not_yet_there_holds_up_nothing<B: Counted>(gl: &Gl<B>) {
    let _target = dotted(gl);
    // Long enough to be told from no time.
    let long = "#version 330
layout(location = 0) out vec4 colour;
void main() {
    float held = gl_FragCoord.x;
    for (int i = 0; i < 1000000 + int(gl_FragCoord.y); i++) held = fract(held * 1.7 + 0.3);
    colour = vec4(held);
}";
    for kind in [
        Q::PIPE_QUERY_OCCLUSION_COUNTER,
        Q::PIPE_QUERY_OCCLUSION_PREDICATE,
        Q::PIPE_QUERY_TIME_ELAPSED,
    ] {
        let query = gl.begun(kind);
        over(gl, "0.0", long);
        square(gl);
        let query = gl.ended(query);
        let mut bytes = [0; 8];
        // A time that is only ended comes no sooner.
        let stamp = Q::PIPE_QUERY_TIMESTAMP;
        let stamp = gl.context.create_query_end_only_query(stamp, 0);
        let stamp = stamp.expect("a timestamp");
        assert!(gl.context.end_query_end_only_query(&stamp));
        let ask = |wait| {
            let c = &gl.context;
            c.get_query_result_end_only_query(&stamp, wait, &mut [0; 8])
        };
        let withhold = |withheld| gl.driver.shared.backend().withhold(withheld);
        withhold(true);
        assert!(!ask(false), "a time known at once");
        let known = gl.context.get_query_result(&query, false, &mut bytes);
        assert!(!known, "{kind:?} known at once");
        let known = gl.context.get_query_result(&query, false, &mut bytes);
        assert!(!known, "{kind:?} known when asked again");
        withhold(false);
        let answer = gl.result(&query);
        let right = match kind {
            Q::PIPE_QUERY_OCCLUSION_COUNTER => answer == 16,
            Q::PIPE_QUERY_OCCLUSION_PREDICATE => answer == 1,
            _ => answer > 10_000,
        };
        assert!(right, "{kind:?}: {answer}");
        assert!(ask(true));
        gl.context.destroy_query_end_only_query(stamp);
        gl.context.destroy_query(query);
    }
    gl.ok();
}

/// A count of one triangle drawn thousands of times over takes every sample of every instance, more than some devices add up in
/// one place at once, each instance with its own number and its own element of a stream.
pub(super) fn a_count_takes_every_instance_over_one_pixel<B: HostWindows>(gl: &Gl<B>) {
    let target = gl.target();
    gl.framebuffer(&[&target], None);
    let instances = 5000u32;
    gl.program(&Sources {
        vertex: Some(
            "#version 330
layout(location = 0) in float number;
void main() {
    // An instance whose number is not its element's is nowhere.
    float far = number == float(gl_InstanceID) ? 0.0 : 9.0;
    gl_Position = vec4(gl_VertexID == 1 ? 3.0 : -1.0, gl_VertexID == 2 ? 3.0 : -1.0, far, 1.0);
}",
        ),
        fragment: Some(WHITE),
        ..Sources::default()
    });
    let numbers: Vec<f32> = (0..instances).map(|n| n as f32).collect();
    let held = gl.buffer(&floats(&numbers));
    gl.vertices(&[(&held, 0, 4)], &[(0, 0, PIPE_FORMAT_R32_FLOAT, 1)]);
    let info = DrawInfo {
        instance_count: instances,
        ..drawn(P::MESA_PRIM_TRIANGLES)
    };
    let counted = gl.counted(Q::PIPE_QUERY_OCCLUSION_COUNTER, || {
        gl.draw(&info, &[(0, 3, 0)]);
    });
    assert_eq!(counted, 16 * u64::from(instances));
    gl.ok();
}

/// A time that is asked for again and again, never waited for, becomes known, and is the time between.
fn an_answer_not_waited_for_comes_in_time<B: HostWindows>(gl: &Gl<B>) {
    let _target = dotted(gl);
    let start = std::time::Instant::now();
    let query = gl.begun(Q::PIPE_QUERY_TIME_ELAPSED);
    dots(gl, 0, 4);
    let query = gl.ended(query);
    let mut bytes = [0; 8];
    while !gl.context.get_query_result(&query, false, &mut bytes) {
        assert!(start.elapsed().as_secs() < 60, "never known");
        std::thread::yield_now();
    }
    let took = std::time::Duration::from_nanos(u64::from_le_bytes(bytes));
    assert!(took <= start.elapsed(), "{took:?} of {:?}", start.elapsed());
    assert_eq!(gl.result(&query), u64::from_le_bytes(bytes), "asked again");
    gl.context.destroy_query(query);
    gl.ok();
}
