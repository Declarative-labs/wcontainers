//! What lasts beyond one draw: queries beside and inside each other, clears of every layer, conditions on both, programs deleted
//! and made again, fences, and levels made from the one above.

use super::primitives::layers_of;
use super::settings::{filled, over, square};
use super::*;
use values::QueryType as Q;
use wcontainers_gpu::slow::SlowPath;

on_each_device! {
    a_condition_skips_draws_and_clears_by_its_querys_answer
    a_clear_reaches_every_layer_attached
    a_fence_is_done_when_its_work_is
    a_query_asked_again_answers_for_its_last_run
    more_queries_than_a_set_holds_answer_each_for_itself
    levels_are_made_from_the_one_above;
    queries_run_beside_each_other_or_are_refused
    a_count_of_primitives_adds_up_more_draws_than_it_has_places
    a_deleted_program_is_kept_for_one_of_its_text
}

/// A query of samples and one of primitives count the same draws; a second query of samples while one runs is refused and
/// handed back, to run later; one destroyed while it runs makes room for the next; an answer asked for before the end, or into
/// fewer bytes than it has, is none; and one asked for without waiting comes in time.
fn queries_run_beside_each_other_or_are_refused<B: HostWindows>(gl: &Gl<B>) {
    let target = gl.target();
    gl.framebuffer(&[&target], None);
    over(gl, "0.0", WHITE);
    let made = |kind| gl.context.create_query(kind, 0).expect("a query");
    let begun = |query| {
        let begun = gl.context.begin_query(query);
        begun.unwrap_or_else(|_| panic!("a query not begun"))
    };
    let ended = |query| gl.ended(query);
    let predicate = begun(made(Q::PIPE_QUERY_OCCLUSION_PREDICATE));
    let [generated, emitted] = [
        Q::PIPE_QUERY_PRIMITIVES_GENERATED,
        Q::PIPE_QUERY_PRIMITIVES_EMITTED,
    ]
    .map(|k| begun(made(k)));
    let Err(second) = gl
        .context
        .begin_query(made(Q::PIPE_QUERY_OCCLUSION_COUNTER))
    else {
        panic!("a query of samples begun inside another");
    };
    square(gl);
    let generated = ended(generated);
    square(gl);
    let (predicate, emitted) = (ended(predicate), ended(emitted));
    assert_eq!(gl.result(&generated), 2);
    assert_eq!(gl.result(&emitted), 0);
    assert_eq!(gl.result(&predicate), 1);
    let mut short = [7; 7];
    assert!(!gl.context.get_query_result(&generated, true, &mut short));
    assert_eq!(short, [7; 7]);
    // The one refused runs now, and what runs is destroyed.
    let second = begun(second);
    gl.context.destroy_query_active_query(second);
    // Each kind asked for without waiting, though nothing sends its work, within a minute.
    let mut bytes = [0; 8];
    let limit = std::time::Instant::now() + std::time::Duration::from_secs(60);
    let mut asked = |ask: &dyn Fn(&mut [u8]) -> bool| -> u64 {
        while !ask(&mut bytes) {
            assert!(std::time::Instant::now() < limit, "never known");
            std::thread::yield_now();
        }
        u64::from_le_bytes(bytes)
    };
    let mut counted = Vec::new();
    for (kind, want) in [
        (Q::PIPE_QUERY_OCCLUSION_COUNTER, Some(16)),
        (Q::PIPE_QUERY_OCCLUSION_PREDICATE, Some(1)),
        (Q::PIPE_QUERY_TIME_ELAPSED, None),
    ] {
        let query = begun(made(kind));
        square(gl);
        let query = ended(query);
        let got = asked(&|bytes| gl.context.get_query_result(&query, false, bytes));
        assert!(want.is_none_or(|want| want == got), "{kind:?}: {got}");
        counted.push(query);
    }
    let stamp = gl
        .context
        .create_query_end_only_query(Q::PIPE_QUERY_TIMESTAMP, 0);
    let stamp = stamp.expect("a timestamp");
    assert!(gl.context.end_query_end_only_query(&stamp));
    let known = |bytes: &mut [u8]| {
        gl.context
            .get_query_result_end_only_query(&stamp, false, bytes)
    };
    assert!(asked(&known) > 0);
    // Across two framebuffers, in the first of which nothing passes; and begun again, over nothing.
    let other = gl.target();
    let across = begun(predicate);
    gl.framebuffer(&[&other], None);
    square(gl);
    gl.framebuffer(&[&target], None);
    let across = ended(across);
    assert_eq!(gl.result(&across), 1);
    let nothing = ended(begun(across));
    assert_eq!(gl.result(&nothing), 0);
    // Counts begun again start from nothing, as do times.
    for (kind, first, second) in [
        (Q::PIPE_QUERY_OCCLUSION_COUNTER, 32, 16),
        (Q::PIPE_QUERY_PRIMITIVES_GENERATED, 4, 2),
    ] {
        let query = begun(made(kind));
        square(gl);
        square(gl);
        let query = ended(query);
        assert_eq!(gl.result(&query), first, "{kind:?}");
        let query = begun(query);
        square(gl);
        let query = ended(query);
        assert_eq!(gl.result(&query), second, "{kind:?}, again");
        gl.context.destroy_query(query);
    }
    let first = gl.context.get_timestamp();
    let elapsed = ended(begun(made(Q::PIPE_QUERY_TIME_ELAPSED)));
    let _ = gl.result(&elapsed);
    let begins = begun(elapsed);
    square(gl);
    assert!(gl.context.end_query_end_only_query(&stamp));
    let elapsed = ended(begins);
    let times = |bytes: &mut [u8]| {
        gl.context
            .get_query_result_end_only_query(&stamp, true, bytes)
    };
    let stamped = asked(&times);
    assert!(stamped > first, "stamped again: {stamped} after {first}");
    let took = gl.result(&elapsed);
    let last = gl.context.get_timestamp();
    assert!(
        took > 0 && took < last - first,
        "{took} of {}",
        last - first
    );
    gl.context.destroy_query(elapsed);
    gl.ok();
    let never = made(Q::PIPE_QUERY_OCCLUSION_PREDICATE);
    assert!(!gl.context.get_query_result(&never, true, &mut bytes));
    for query in [generated, emitted, nothing, never]
        .into_iter()
        .chain(counted)
    {
        gl.context.destroy_query(query);
    }
    gl.context.destroy_query_end_only_query(stamp);
}

/// A count of the primitives a geometry program makes takes every draw's, though it has places for fewer of them than are drawn
/// before it is asked for, and another begun while it runs its own part.
fn a_count_of_primitives_adds_up_more_draws_than_it_has_places<B: HostWindows>(gl: &Gl<B>) {
    let target = gl.target();
    gl.framebuffer(&[&target], None);
    // Two points of each point.
    gl.program(&Sources {
        vertex: Some("#version 330\nvoid main() { gl_Position = vec4(0.1, 0.1, 0.0, 1.0); }"),
        geometry: Some(
            "#version 330
layout(points) in;
layout(points, max_vertices = 2) out;
void main() {
    for (int i = 0; i < 2; i++) { gl_Position = gl_in[0].gl_Position; EmitVertex(); EndPrimitive(); }
}",
        ),
        fragment: Some(WHITE),
        ..Sources::default()
    });
    gl.vertices(&[], &[]);
    let kind = Q::PIPE_QUERY_PRIMITIVES_GENERATED;
    let points = drawn(values::MesaPrim::MESA_PRIM_POINTS);
    let places = crate::queries::EMITTED_SLOTS;
    let whole = gl.begun(kind);
    for n in 0..places + 2 {
        if n == places {
            let part = gl.counted(kind, || gl.draw(&points, &[(0, 3, 0)]));
            assert_eq!(part, 6);
        } else {
            gl.draw(&points, &[(0, 1, 0)]);
        }
    }
    let whole = gl.ended(whole);
    assert_eq!(gl.result(&whole), 2 * (places + 1) + 6);
    gl.context.destroy_query(whole);
    gl.ok();
}

/// A query begun again answers for its last run alone, whether or not it was asked before, and one that ends while queries are
/// off for what ran before that.
fn a_query_asked_again_answers_for_its_last_run<B: HostWindows>(gl: &Gl<B>) {
    let target = gl.target();
    gl.framebuffer(&[&target], None);
    over(gl, "0.0", WHITE);
    let predicate = Q::PIPE_QUERY_OCCLUSION_PREDICATE;
    let mut query = gl.context.create_query(predicate, 0).expect("a query");
    for (at, draws) in [true, false, true, true, false, false]
        .into_iter()
        .enumerate()
    {
        let Ok(begun) = gl.context.begin_query(query) else {
            panic!("not begun");
        };
        if draws {
            square(gl);
        }
        if at % 2 == 0 {
            // What is drawn while queries are off is no query's, and the query may end then.
            gl.context.set_active_query_state(false);
            square(gl);
        }
        query = gl.ended(begun);
        gl.context.set_active_query_state(true);
        // The third run's answer is never asked for.
        if at != 2 {
            assert_eq!(gl.result(&query), u64::from(draws), "run {at}");
            assert_eq!(gl.result(&query), u64::from(draws), "run {at}, again");
        }
    }
    gl.context.destroy_query(query);
    gl.ok();
}

/// More queries than a set of the device's holds, each asked for after all have run, answer each for its own draws.
fn more_queries_than_a_set_holds_answer_each_for_itself<B: HostWindows>(gl: &Gl<B>) {
    let target = gl.target();
    gl.framebuffer(&[&target], None);
    over(gl, "0.0", WHITE);
    let passes = |n: u32| n % 3 == 1 || n % 7 == 2;
    let queries: Vec<_> = (0..4500)
        .map(|n| {
            let query = gl.begun(Q::PIPE_QUERY_OCCLUSION_PREDICATE);
            if passes(n) {
                square(gl);
            }
            gl.ended(query)
        })
        .collect();
    for (n, query) in (0..).zip(queries) {
        assert_eq!(gl.result(&query), u64::from(passes(n)), "query {n}");
        gl.context.destroy_query(query);
    }
    gl.ok();
}

/// Draws and clears are skipped while the condition's query answers as the condition says, and only then, those that ask for
/// it; a query of primitives conditions nothing and is refused; one destroyed lifts its condition.
fn a_condition_skips_draws_and_clears_by_its_querys_answer<B: HostWindows>(gl: &Gl<B>) {
    let target = gl.target();
    gl.framebuffer(&[&target], None);
    over(gl, "0.0", WHITE);
    let ended = |kind, draws: bool| {
        let begun = gl.begun(kind);
        if draws {
            square(gl);
        }
        gl.ended(begun)
    };
    let surface = Surface {
        reference: Reference { count: 0 },
        format: target.template.format,
        nr_samples: 0,
        first_layer: 0,
        last_layer: 0,
        level: 0,
        texture: Some(&target),
    };
    let wait = values::RenderCondFlag(PIPE_RENDER_COND_WAIT);
    let red = [1.0f32, 0.0, 0.0, 1.0].map(f32::to_bits);
    for passed in [false, true] {
        let query = ended(Q::PIPE_QUERY_OCCLUSION_PREDICATE, passed);
        for skips_when in [false, true] {
            gl.context.render_condition(Some(&query), skips_when, wait);
            let held = passed != skips_when;
            let what = format!("passed {passed}, skipped where {skips_when}");
            let shown = |want: [u8; 4]| {
                let want = if held { want } else { [3; 4] };
                assert_eq!(gl.texels(&target, 0, 0, 4), want.repeat(16), "{what}");
                filled(gl, &target, [3; 4]);
            };
            filled(gl, &target, [3; 4]);
            square(gl);
            shown([255; 4]);
            gl.context
                .clear(PIPE_CLEAR_COLOR0, 0, 0, None, &red, 0.0, 0);
            shown([255, 0, 0, 255]);
            gl.context
                .clear_render_target(&surface, &red, 0, 0, SIDE, SIDE, true);
            shown([255, 0, 0, 255]);
            gl.context
                .clear_render_target(&surface, &red, 0, 0, SIDE, SIDE, false);
            assert_eq!(
                gl.texels(&target, 0, 0, 4),
                [255, 0, 0, 255].repeat(16),
                "{what}"
            );
            // A blit and a clear of depth keep to it where they are asked to.
            let from = gl.target();
            filled(gl, &from, [0, 255, 0, 255]);
            let whole = area(0, 0, 0, 4, 4, 1);
            let depth = gl.texture(PIPE_TEXTURE_2D, PIPE_FORMAT_Z32_FLOAT, [4, 4, 1], 1, 0);
            gl.write(&depth, 0, [0, 0, 0, 4, 4, 1], &floats(&[0.75; 16]), 16);
            let deep = Surface {
                reference: Reference { count: 0 },
                format: depth.template.format,
                nr_samples: 0,
                first_layer: 0,
                last_layer: 0,
                level: 0,
                texture: Some(&depth),
            };
            for keeps in [true, false] {
                filled(gl, &target, [3; 4]);
                let info = BlitInfo {
                    render_condition_enable: keeps,
                    ..blit((&from, 0, whole), (&target, 0, whole), PIPE_MASK_RGBA)
                };
                gl.context.blit(&info);
                gl.context.clear_depth_stencil(
                    &deep,
                    PIPE_CLEAR_DEPTH,
                    if keeps { 0.25 } else { 0.5 },
                    0,
                    0,
                    0,
                    SIDE,
                    SIDE,
                    keeps,
                );
                let done = held || !keeps;
                let texel = if done { [0, 255, 0, 255] } else { [3; 4] };
                assert_eq!(
                    gl.texels(&target, 0, 0, 4),
                    texel.repeat(16),
                    "{what}, blit"
                );
                let value = match (done, keeps) {
                    (false, _) => 0.75,
                    (true, true) => 0.25,
                    (true, false) => 0.5,
                };
                let depths = gl.texels(&depth, 0, 0, 4);
                assert_eq!(depths, floats(&[value; 16]), "{what}, a clear of depth");
            }
        }
        // Skipped until the query goes.
        gl.context.render_condition(Some(&query), passed, wait);
        filled(gl, &target, [3; 4]);
        square(gl);
        assert_eq!(gl.texels(&target, 0, 0, 4), [3; 64]);
        gl.context.destroy_query(query);
        square(gl);
        assert_eq!(gl.texels(&target, 0, 0, 4), [255; 64]);
    }
    gl.ok();
    let of_no_sample = [
        Q::PIPE_QUERY_PRIMITIVES_GENERATED,
        Q::PIPE_QUERY_TIME_ELAPSED,
    ];
    for kind in of_no_sample {
        let query = ended(kind, true);
        gl.context.render_condition(Some(&query), false, wait);
        filled(gl, &target, [3; 4]);
        square(gl);
        assert_eq!(gl.texels(&target, 0, 0, 4), [3; 64], "{kind:?} refused");
        gl.context.render_condition(None, false, wait);
        square(gl);
        assert_eq!(gl.texels(&target, 0, 0, 4), [255; 64], "{kind:?} lifted");
        gl.context.destroy_query(query);
    }
}

/// A clear of a framebuffer of several layers reaches each of them in every target and aspect it names, and none beside them,
/// and the draws after it go to the first as before.
fn a_clear_reaches_every_layer_attached<B: HostWindows>(gl: &Gl<B>) {
    let array = |format| gl.texture(PIPE_TEXTURE_2D_ARRAY, format, [SIDE, SIDE, 5], 1, 0);
    let (colour, both) = (
        array(PIPE_FORMAT_R8G8B8A8_UNORM),
        array(PIPE_FORMAT_Z32_FLOAT_S8X24_UINT),
    );
    let held = [0.5f32.to_bits(), 9].map(u32::to_le_bytes).concat();
    let green = [0.0f32, 1.0, 0.0, 1.0].map(f32::to_bits);
    for (buffers, colours, depths, stencils) in [
        (PIPE_CLEAR_COLOR0, true, false, false),
        (PIPE_CLEAR_DEPTH, false, true, false),
        (PIPE_CLEAR_STENCIL, false, false, true),
        (
            PIPE_CLEAR_COLOR0 | PIPE_CLEAR_DEPTH | PIPE_CLEAR_STENCIL,
            true,
            true,
            true,
        ),
        (PIPE_CLEAR_COLOR0 << 1, false, false, false),
    ] {
        for layer in 0..5 {
            let whole = [0, 0, layer, SIDE, SIDE, 1];
            gl.write(&colour, 0, whole, &[9; 64], 4 * SIDE);
            gl.write(&both, 0, whole, &held.repeat(16), 8 * SIDE);
        }
        layers_of(gl, &colour, Some(&both), [1, 3]);
        gl.context.clear(buffers, 0, 0, None, &green, 0.25, 0x1ab);
        for layer in 0..5 {
            let inside = (1..4).contains(&layer);
            let what = format!("{buffers:#x}, layer {layer}");
            let texel = if inside && colours {
                [0, 255, 0, 255]
            } else {
                [9; 4]
            };
            assert_eq!(gl.texels(&colour, 0, layer, 4), texel.repeat(16), "{what}");
            let depth = if inside && depths { 0.25f32 } else { 0.5 };
            let depth = depth.to_le_bytes().repeat(16);
            assert_eq!(gl.texels(&both, 0, layer, 4), depth, "{what}");
            // Of the stencil its eight bits count.
            let stencil = if inside && stencils { 0xab } else { 9 };
            assert_eq!(gl.aspect(&both, 0, layer, 1, true), [stencil; 16], "{what}");
        }
        over(gl, "-1.0", WHITE);
        square(gl);
        assert_eq!(gl.texels(&colour, 0, 1, 4), [255; 64]);
        let beside = if colours { [0, 255, 0, 255] } else { [9; 4] };
        assert_eq!(gl.texels(&colour, 0, 2, 4), beside.repeat(16));
    }
    gl.ok();
}

/// A flush's fence is done once its work is, waited for without limit or as long as asked and no longer, and stays done.
fn a_fence_is_done_when_its_work_is<B: Counted>(gl: &Gl<B>) {
    let target = gl.target();
    gl.framebuffer(&[&target], None);
    over(gl, "0.0", WHITE);
    square(gl);
    let first = gl.context.flush(values::FlushFlags(0)).expect("a fence");
    square(gl);
    let second = gl.context.flush(values::FlushFlags(0)).expect("a fence");
    let [first, second] = [first, second].map(Arc::new);
    let minute = 60_000_000_000;
    // Work a device has not come to is waited for as long as asked.
    let withhold = |withheld| gl.driver.shared.backend().withhold(withheld);
    withhold(true);
    for timeout in [0, 1, 3_000_000] {
        let from = std::time::Instant::now();
        assert!(!gl.driver.fence_finish(None, &second, timeout), "{timeout}");
        assert!(from.elapsed().as_nanos() >= timeout.into(), "{timeout}");
    }
    withhold(false);
    assert!(gl.driver.fence_finish(None, &second, minute));
    for timeout in [0, 1, u64::MAX] {
        assert!(
            gl.driver.fence_finish(Some(&gl.context), &first, timeout),
            "{timeout}"
        );
        assert!(gl.driver.fence_finish(None, &second, timeout), "{timeout}");
    }
    gl.ok();
}

/// Levels are made from the one above the first named, each half its size, in the layers named, seen in the format named, and no
/// other; of a format the interface lacks none are.
fn levels_are_made_from_the_one_above<B: HostWindows>(gl: &Gl<B>) {
    let format = PIPE_FORMAT_R8G8B8A8_UNORM;
    let texture = gl.texture(PIPE_TEXTURE_2D_ARRAY, format, [8, 8, 4], 4, 0);
    let fill = || {
        for (level, layer) in (0..4).flat_map(|level| (0..4).map(move |layer| (level, layer))) {
            let side = 8 >> level;
            let texel = [20 * layer as u8 + 5 * level as u8, 1, 2, 3];
            let texels = texel.repeat((side * side) as usize);
            gl.write(
                &texture,
                level,
                [0, 0, layer, side, side, 1],
                &texels,
                4 * side,
            );
        }
    };
    let own = values::Format(format);
    for (base, last, first_layer, last_layer) in [(0, 3, 0, 3), (1, 2, 1, 2), (1, 3, 3, 3)] {
        fill();
        let made = |format| {
            gl.context
                .generate_mipmap(&texture, format, base, last, first_layer, last_layer)
        };
        assert!(!made(values::Format(PIPE_FORMAT_R64_FLOAT)));
        assert!(made(own));
        for (level, layer) in (0..4).flat_map(|level| (0..4).map(move |layer| (level, layer))) {
            let side = 8u32 >> level;
            let taken =
                level > base && level <= last && (first_layer..=last_layer).contains(&layer);
            let from = if taken { base } else { level };
            let texel = [20 * layer as u8 + 5 * from as u8, 1, 2, 3];
            assert_eq!(
                gl.texels(&texture, level, layer, 4),
                texel.repeat((side * side) as usize),
                "levels after {base} to {last}, layers {first_layer} to {last_layer}: {level}, {layer}"
            );
        }
    }
    gl.ok();
}

/// What was made of a program is used again by one of the same text made after it is deleted, until many others were deleted
/// after it; and as long as another of its text lives.
fn a_deleted_program_is_kept_for_one_of_its_text<B: HostWindows>(gl: &Gl<B>) {
    let target = gl.target();
    gl.framebuffer(&[&target], None);
    gl.vertices(&[], &[]);
    let vertex = "#version 330
void main() { gl_Position = vec4(vec2(gl_VertexID & 1, gl_VertexID >> 1) * 2.0 - 1.0, 0.0, 1.0); }";
    let state = plain_program();
    let compiled = |red: u32| {
        let fragment = format!(
            "#version 330
layout(location = 0) out vec4 colour;
void main() {{ colour = vec4(float({red}) / 255.0, 0.0, 0.0, 1.0); }}"
        );
        let owned = [Some(vertex), Some(&fragment), None, None, None, None]
            .map(|text| text.map(|t| CString::new(t).expect("a source")));
        <Bridge as MesaCompiler>::new()
            .glsl_to_nir(owned.each_ref().map(|s| s.as_deref()))
            .unwrap_or_else(|log| panic!("{}", String::from_utf8_lossy(&log)))
    };
    let c = &gl.context;
    let whole = compiled(0)
        .vertex
        .and_then(|v| c.create_vs_state(v, &state));
    c.bind_vs_state(whole.as_ref());
    let made = |red| {
        let fragment = compiled(red).fragment.expect("a fragment program");
        c.create_fs_state(fragment, &state).expect("a program")
    };
    // Whether the device built anything for a draw by `program`.
    let builds = |red: u8, program: &_| {
        c.bind_fs_state(Some(program));
        let counts = || gl.driver.shared.backend().slow_paths().counts;
        let before = counts();
        square(gl);
        let after = counts();
        assert_eq!(gl.texels(&target, 0, 0, 4), [red, 0, 0, 255].repeat(16));
        let built = SlowPath::PipelineMiss as usize;
        after[built] > before[built]
    };
    let deleted = |program| {
        c.bind_fs_state(None);
        c.delete_fs_state(program);
    };
    let kept = crate::draw::KEPT_DELETED as u32;
    let first = made(1);
    assert!(builds(1, &first));
    assert!(!builds(1, &first));
    deleted(first);
    let again = made(1);
    assert!(!builds(1, &again), "made again");
    // Another of its text lives while as many others go as are kept.
    let other = made(1);
    deleted(again);
    let go = |from: u32| {
        for red in from..from + kept {
            let one = made(red);
            assert!(builds(red as u8, &one), "{red}");
            deleted(one);
        }
    };
    go(2);
    assert!(!builds(1, &other), "while another lives");
    deleted(other);
    go(2 + kept);
    let long_after = made(1);
    assert!(builds(1, &long_after), "after {kept} others");
    // Those deleted last are kept still.
    let last = made(1 + 2 * kept);
    assert!(!builds((1 + 2 * kept) as u8, &last), "the last deleted");
    gl.ok();
}
