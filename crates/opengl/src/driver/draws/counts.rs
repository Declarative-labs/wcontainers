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
    a_condition_is_known_before_the_draw_it_decides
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
    for ([width, height], samples, want) in [([3, 2], 0, 6), ([2, 3], 0, 6), ([1, 4], 4, 16)] {
        gl.context.set_framebuffer_state(&FramebufferState {
            width,
            height,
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
        // Of what the program sees only the pixels nearer than `width` to the left are there.
        over(gl, "0.0", WHITE);
        let got = counted(&|| square(gl));
        assert_eq!(got, want, "{width} by {height} of {samples} samples");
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
