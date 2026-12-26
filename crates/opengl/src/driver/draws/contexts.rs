//! Several contexts on one device: each draws, clears, queries and copies as if it had the device alone, whatever another left
//! open, and goes on in the passes it began where nothing came between.

use super::settings::{filled, over, square};
use super::*;
use values::QueryType as Q;
use wcontainers_gpu::slow::SlowPath;

on_each_device! {
    contexts_draw_in_turn_each_into_its_own
    a_pass_goes_on_until_another_context_records
    a_destroyed_context_leaves_what_it_drew_and_takes_its_fault_with_it;
}

/// Another context of `gl`'s device, with the states and the program of a square.
fn beside<B: HostWindows>(gl: &Gl<B>) -> Gl<B> {
    let context = gl.driver.context_create(0, 0).expect("a context");
    let shared = Arc::clone(&gl.driver.shared);
    let other = Gl::new((Driver { shared }, context));
    over(&other, "0.0", WHITE);
    other
}

/// Draws pixel (`x`, `y`) alone.
fn dot<B: HostWindows>(gl: &Gl<B>, x: u32, y: u32) {
    let pixel = ScissorState {
        minx: x,
        miny: y,
        maxx: x + 1,
        maxy: y + 1,
    };
    gl.raster(true);
    gl.context.set_scissor_states(0, &[pixel]);
    square(gl);
}

/// Three contexts draw a pixel each in turn, none reading back in between; a query of one counts its own draws alone, and a
/// clear, an upload and a copy of one come between the draws of the others.
fn contexts_draw_in_turn_each_into_its_own<B: HostWindows>(gl: Gl<B>) {
    over(&gl, "0.0", WHITE);
    let all = [beside(&gl), beside(&gl), gl];
    let targets = all.each_ref().map(|gl| {
        let target = gl.target();
        gl.framebuffer(&[&target], None);
        target
    });
    let begun = |gl: &Gl<B>| {
        let query = gl
            .context
            .create_query(Q::PIPE_QUERY_OCCLUSION_PREDICATE, 0)
            .expect("a query");
        let begun = gl.context.begin_query(query);
        begun.unwrap_or_else(|_| panic!("a query not begun"))
    };
    let answer = |gl: &Gl<B>, query| {
        let query = gl.context.end_query(query);
        let query = query.unwrap_or_else(|_| panic!("a query not ended"));
        let mut bytes = [0; 8];
        assert!(gl.context.get_query_result(&query, true, &mut bytes));
        u64::from_le_bytes(bytes)
    };
    let mut seen = begun(&all[0]);
    let unseen = begun(&all[1]);
    for x in 0..4 {
        // The second draws nothing while its query runs.
        dot(&all[0], x, 0);
        dot(&all[2], x, 2);
    }
    assert_eq!(answer(&all[1], unseen), 0, "the draws of others");
    assert_eq!(answer(&all[0], seen), 1);
    seen = begun(&all[0]);
    for x in 0..4 {
        dot(&all[1], x, 1);
        dot(&all[2], x, 3);
    }
    assert_eq!(answer(&all[0], seen), 0, "the draws of others, later");
    // A clear waits for its context's next pass, which another's call comes before.
    let blue = [0.0f32, 0.0, 1.0, 1.0].map(f32::to_bits);
    all[0]
        .context
        .clear(PIPE_CLEAR_COLOR0, 0, 0, None, &blue, 0.0, 0);
    let (from, to) = (all[1].target(), all[2].target());
    filled(&all[1], &from, [1, 2, 3, 4]);
    dot(&all[0], 3, 3);
    let whole = area(0, 0, 0, 4, 4, 1);
    all[2]
        .context
        .resource_copy_region(&to, 0, 0, 0, 0, &from, 0, &whole);
    dot(&all[0], 0, 3);
    dot(&all[1], 1, 3);
    let white = [255; 4];
    let mut first = [[0, 0, 255, 255]; 16];
    (first[12], first[15]) = (white, white);
    let pictures = [
        first.concat(),
        picture(["....", "####", "....", ".#.."], white),
        picture(["....", "....", "####", "####"], white),
    ];
    for (n, ((gl, target), want)) in all.iter().zip(&targets).zip(pictures).enumerate() {
        assert_eq!(gl.texels(target, 0, 0, 4), want, "context {n}");
        gl.ok();
    }
    assert_eq!(all[0].texels(&to, 0, 0, 4), [1, 2, 3, 4].repeat(16));
}

/// The draws of one context run in one pass, another context's buffer writes between them too; its texture writes and draws end
/// the pass, and the next draw goes on in one more that loads what was drawn. Each pass is counted by its larger depth target,
/// which the device fits to the colour target anew.
fn a_pass_goes_on_until_another_context_records<B: HostWindows>(gl: Gl<B>) {
    over(&gl, "0.0", WHITE);
    let (other, target) = (beside(&gl), gl.target());
    let depth = gl.texture(PIPE_TEXTURE_2D, PIPE_FORMAT_Z32_FLOAT, [8, 8, 1], 1, 0);
    gl.framebuffer(&[&target], Some(&depth));
    let (theirs, buffer) = (other.target(), other.buffer(&[0; 16]));
    other.framebuffer(&[&theirs], None);
    let passes = || {
        let mut backend = gl.driver.shared.backend();
        backend.slow_paths().counts[SlowPath::AttachmentsFitted as usize]
    };
    let before = passes();
    dot(&gl, 0, 0);
    dot(&gl, 1, 0);
    let usage = values::MapFlags(PIPE_MAP_WRITE);
    other
        .context
        .buffer_subdata(&buffer, usage, 0, 16, &[1; 16]);
    dot(&gl, 2, 0);
    assert_eq!(passes() - before, 1, "draws beside a buffer's write");
    filled(&other, &theirs, [9; 4]);
    dot(&gl, 0, 1);
    dot(&gl, 1, 1);
    assert_eq!(passes() - before, 2, "after a texture's write");
    dot(&other, 0, 0);
    dot(&gl, 3, 2);
    assert_eq!(passes() - before, 3, "after another's draw");
    let drawn = picture(["###.", "##..", "...#", "...."], [255; 4]);
    assert_eq!(gl.texels(&target, 0, 0, 4), drawn);
    let mut want = [[9; 4]; 16];
    want[0] = [255; 4];
    assert_eq!(other.texels(&theirs, 0, 0, 4), want.concat());
    gl.ok();
    other.ok();
}

/// A context destroyed with a pass open, a query running in it and a clear waiting leaves its targets as they ask; the device's
/// other contexts go on, and one made after it starts without its fault.
fn a_destroyed_context_leaves_what_it_drew_and_takes_its_fault_with_it<B: HostWindows>(gl: Gl<B>) {
    over(&gl, "0.0", WHITE);
    let target = gl.target();
    gl.framebuffer(&[&target], None);
    for x in 0..3 {
        let other = beside(&gl);
        other.ok();
        let drawn = other.target();
        other.framebuffer(&[&drawn], None);
        let query = other
            .context
            .create_query(Q::PIPE_QUERY_OCCLUSION_PREDICATE, 0)
            .expect("a query");
        let query = other.context.begin_query(query);
        let query = query.unwrap_or_else(|_| panic!("a query not begun"));
        dot(&other, x, 1);
        other.context.bind_blend_state(None);
        square(&other);
        let fault = values::ResetStatus(PIPE_GUILTY_CONTEXT_RESET);
        assert_eq!(other.context.get_device_reset_status(), fault);
        let cleared = gl.target();
        if x == 1 {
            other.context.destroy_query_active_query(query);
        } else if x == 2 {
            other.framebuffer(&[&cleared], None);
            let red = [1.0f32, 0.0, 0.0, 1.0].map(f32::to_bits);
            other
                .context
                .clear(PIPE_CLEAR_COLOR0, 0, 0, None, &red, 0.0, 0);
        }
        other.context.destroy();
        dot(&gl, x, 0);
        let mut row = [[0; 4]; 16];
        row[4 + x as usize] = [255; 4];
        assert_eq!(gl.texels(&drawn, 0, 0, 4), row.concat(), "context {x}");
        let held = if x == 2 { [255, 0, 0, 255] } else { [0; 4] };
        assert_eq!(gl.texels(&cleared, 0, 0, 4), held.repeat(16));
    }
    let row = picture(["###.", "....", "....", "...."], [255; 4]);
    assert_eq!(gl.texels(&target, 0, 0, 4), row);
    gl.ok();
}
