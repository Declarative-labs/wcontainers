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
pub(super) fn beside<B: HostWindows>(gl: &Gl<B>) -> Gl<B> {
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
fn contexts_draw_in_turn_each_into_its_own<B: HostWindows>(gl: &Gl<B>) {
    over(gl, "0.0", WHITE);
    let others = [beside(gl), beside(gl)];
    let all = [&others[0], &others[1], gl];
    let targets = all.map(|gl| {
        let target = gl.target();
        gl.framebuffer(&[&target], None);
        target
    });
    let begun = |gl: &Gl<B>| gl.begun(Q::PIPE_QUERY_OCCLUSION_PREDICATE);
    let answer = |gl: &Gl<B>, query| {
        let query = gl.ended(query);
        let answer = gl.result(&query);
        gl.context.destroy_query(query);
        answer
    };
    let mut seen = begun(all[0]);
    let unseen = begun(all[1]);
    for x in 0..4 {
        // The second draws nothing while its query runs.
        dot(all[0], x, 0);
        dot(all[2], x, 2);
    }
    assert_eq!(answer(all[1], unseen), 0, "the draws of others");
    assert_eq!(answer(all[0], seen), 1);
    seen = begun(all[0]);
    for x in 0..4 {
        dot(all[1], x, 1);
        dot(all[2], x, 3);
    }
    assert_eq!(answer(all[0], seen), 0, "the draws of others, later");
    // A clear waits for its context's next pass, which another's call comes before.
    let blue = [0.0f32, 0.0, 1.0, 1.0].map(f32::to_bits);
    all[0]
        .context
        .clear(PIPE_CLEAR_COLOR0, 0, 0, None, &blue, 0.0, 0);
    let (from, to) = (all[1].target(), all[2].target());
    filled(all[1], &from, [1, 2, 3, 4]);
    dot(all[0], 3, 3);
    let whole = area(0, 0, 0, 4, 4, 1);
    all[2]
        .context
        .resource_copy_region(&to, 0, 0, 0, 0, &from, 0, &whole);
    dot(all[0], 0, 3);
    dot(all[1], 1, 3);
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
    for other in &others {
        other.context.destroy();
    }
}

/// The draws of one context run in one pass, another context's buffer writes between them too; its texture writes and draws end
/// the pass, and the next draw goes on in one more that loads what was drawn. Each pass is counted by its larger depth target,
/// which the device fits to the colour target anew.
fn a_pass_goes_on_until_another_context_records<B: HostWindows>(gl: &Gl<B>) {
    over(gl, "0.0", WHITE);
    let (other, target) = (beside(gl), gl.target());
    let depth = gl.texture(PIPE_TEXTURE_2D, PIPE_FORMAT_Z32_FLOAT, [8, 8, 1], 1, 0);
    gl.framebuffer(&[&target], Some(&depth));
    let (theirs, buffer) = (other.target(), other.buffer(&[0; 16]));
    other.framebuffer(&[&theirs], None);
    let passes = || {
        let mut backend = gl.driver.shared.backend();
        backend.slow_paths().counts[SlowPath::AttachmentsFitted as usize]
    };
    let before = passes();
    dot(gl, 0, 0);
    dot(gl, 1, 0);
    let usage = values::MapFlags(PIPE_MAP_WRITE);
    other
        .context
        .buffer_subdata(&buffer, usage, 0, 16, &[1; 16]);
    dot(gl, 2, 0);
    assert_eq!(passes() - before, 1, "draws beside a buffer's write");
    filled(&other, &theirs, [9; 4]);
    dot(gl, 0, 1);
    dot(gl, 1, 1);
    assert_eq!(passes() - before, 2, "after a texture's write");
    dot(&other, 0, 0);
    dot(gl, 3, 2);
    assert_eq!(passes() - before, 3, "after another's draw");
    let drawn = picture(["###.", "##..", "...#", "...."], [255; 4]);
    assert_eq!(gl.texels(&target, 0, 0, 4), drawn);
    let mut want = [[9; 4]; 16];
    want[0] = [255; 4];
    assert_eq!(other.texels(&theirs, 0, 0, 4), want.concat());
    gl.ok();
    other.ok();
    other.context.destroy();
}

/// Once the device is lost no call of any context goes on, each answers that nothing was made or known and that what it waits for
/// is over, and every context is told that it was reset by a fault that is not its own.
#[test]
fn a_lost_device_ends_every_contexts_calls() {
    let driver = Driver::new(recorder(), CString::new("a device").expect("a name"));
    let context = driver.context_create(0, 0).expect("a context");
    let gl = Gl::new((driver, context));
    let other = beside(&gl);
    let (target, buffer) = (gl.target(), gl.buffer(&[1; 16]));
    let fence = Arc::new(gl.context.flush(values::FlushFlags(0)).expect("a fence"));
    let query = other.ended(other.begun(Q::PIPE_QUERY_OCCLUSION_PREDICATE));
    let stamp = other
        .context
        .create_query_end_only_query(Q::PIPE_QUERY_TIMESTAMP, 0)
        .expect("a timestamp");
    // The recorder draws no lines, and is lost to a draw of one.
    gl.framebuffer(&[&target], None);
    over(&gl, "0.0", WHITE);
    let line = drawn(values::MesaPrim::MESA_PRIM_LINES);
    gl.draw(&line, &[(0, 2, 0)]);
    let reset = values::ResetStatus(PIPE_UNKNOWN_CONTEXT_RESET);
    for gl in [&other, &gl] {
        let (c, whole) = (&gl.context, pipe_box([0, 0, 0, 16, 1, 1]));
        assert!(c.flush(values::FlushFlags(0)).is_none());
        let read = values::MapFlags(PIPE_MAP_READ);
        assert!(c.buffer_map(&buffer, 0, read, &whole).is_none());
        assert!(!c.get_query_result(&query, true, &mut [0; 8]));
        assert!(!c.end_query_end_only_query(&stamp));
        assert!(!c.get_query_result_end_only_query(&stamp, true, &mut [0; 8]));
        assert_eq!(c.get_timestamp(), 0);
        let format = target.template.format;
        assert!(!c.generate_mipmap(&target, format, 0, 0, 0, 0));
        let kind = Q::PIPE_QUERY_OCCLUSION_PREDICATE;
        assert!(c.create_query(kind, 0).is_none());
        assert_eq!(c.get_device_reset_status(), reset);
    }
    assert!(gl.driver.resource_create(&target.template).is_none());
    assert!(gl.driver.fence_finish(None, &fence, u64::MAX));
    assert!(gl.driver.fence_finish(None, &fence, 0));
    gl.driver.destroy();
}

/// A context destroyed with a pass open, a query running in it and a clear waiting leaves its targets as they ask; the device's
/// other contexts go on, and one made after it starts without its fault.
fn a_destroyed_context_leaves_what_it_drew_and_takes_its_fault_with_it<B: HostWindows>(gl: &Gl<B>) {
    over(gl, "0.0", WHITE);
    let target = gl.target();
    gl.framebuffer(&[&target], None);
    for x in 0..3 {
        let other = beside(gl);
        other.ok();
        let drawn = other.target();
        other.framebuffer(&[&drawn], None);
        let query = other.begun(Q::PIPE_QUERY_OCCLUSION_PREDICATE);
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
        assert_ne!(other.context.get_device_reset_status(), fault);
        dot(gl, x, 0);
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
