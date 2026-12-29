//! Stream output (transform feedback): what each last stage before the rasterizer writes into the buffers bound, vertex after
//! vertex as OpenGL orders each primitive's, from where each buffer was filled to. The test's compiler tells no stream output,
//! so a program is told what it streams as st/mesa's linker would.

use super::primitives::decomposed;
use super::settings::filled;
use super::*;
use crate::stream::declaration;
use values::MesaPrim as P;
use values::QueryType as Q;
use wcontainers_gpu::slow::SlowPath;
use wcontainers_nir::mesa::{StreamedOutput, StreamedOutputs};

on_each_device! {
    ;
    each_primitives_vertices_are_streamed_and_drawn
    targets_go_on_from_where_they_were_filled
    a_target_beside_an_unbound_one_is_filled
    what_does_not_fit_is_not_written_and_not_counted
    later_stages_stream_what_they_make
    a_streamed_position_is_the_one_written
    four_targets_take_a_value_each
    each_of_four_targets_goes_on_from_its_own_fill
    targets_that_change_places_go_on_each_from_its_own
    what_no_target_takes_is_not_streamed
    targets_that_cannot_be_bound_are_refused
    each_range_of_three_is_streamed
    each_program_streams_the_attributes_it_reads
    each_program_streams_the_values_it_gives
    the_third_target_alone_is_filled_from_its_own_place
    each_count_of_many_that_run_at_once_is_its_own
}

/// Which stage of a program streams.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Streams {
    Vertex,
    Evaluation,
    Geometry,
}

/// The value at `location`, or the position where none, its components from `first` on, at `offset` of a vertex in `buffer`.
pub(super) fn value(
    buffer: u32,
    offset: u32,
    location: Option<u32>,
    first: u8,
    components: u8,
) -> StreamedOutput {
    StreamedOutput {
        buffer,
        offset,
        location: location.unwrap_or(0),
        position: location.is_none(),
        first_component: first,
        components,
    }
}

/// A fragment program that draws white, and reads each of the `count` numbers it is told apart from the others: the linker, which
/// knows of no stream output here, drops what nothing reads and moves what it can of the rest to the stage before.
fn white(count: usize) -> String {
    let kind = ["float", "vec2", "vec3", "vec4"][count - 1];
    let powers = ["at", "at * at", "at * at * at", "at * at * at * at"];
    format!(
        "#version 410
layout(location = 0) in {kind} told;
layout(location = 0) out vec4 colour;
void main() {{ float at = gl_FragCoord.x; colour = vec4(dot(told, {kind}({})) > -1.0); }}",
        powers[..count].join(", ")
    )
}

/// Binds the programs of `sources`, of which `stage` streams `outputs`, a vertex every so many bytes of each buffer.
pub(super) fn streaming<B: HostWindows>(
    gl: &Gl<B>,
    sources: &Sources<'_>,
    stage: Streams,
    outputs: &[StreamedOutput],
    strides: [u32; 4],
) {
    gl.program(sources);
    let at = match stage {
        Streams::Vertex => Stage::Vertex,
        Streams::Evaluation => Stage::TessEvaluation,
        Streams::Geometry => Stage::Geometry,
    } as usize;
    let mut set = gl.context.set.borrow_mut();
    let bound = set.shaders[at].take().expect("the stage's program");
    let Ok(shader) = Rc::try_unwrap(bound) else {
        panic!("held elsewhere");
    };
    // Mesa's key of a program is of what it streams too (`nir_serialize`), which this harness adds to the program after its key was made.
    let declared = format!("{:?}{outputs:?}{strides:?}", shader.prepared.key);
    let mut prepared = shader.prepared;
    prepared.key = *blake3::hash(declared.as_bytes()).as_bytes();
    set.shaders[at] = Some(Rc::new(Shader {
        streamed: Ok(Some(declaration(&StreamedOutputs {
            outputs: outputs.to_vec(),
            strides,
        }))),
        prepared,
        ..shader
    }));
}

/// The bytes of `buffer`, as numbers.
pub(super) fn numbers<B: HostWindows>(gl: &Gl<B>, buffer: &Held<B>) -> Vec<f32> {
    gl.context.texture_barrier(0);
    let mut backend = gl.driver.shared.backend();
    let size = u64::from(buffer.template.width0);
    let source = ReadSource::Buffer {
        buffer: buffer.buffer().expect("a buffer"),
        offset: 0,
        size,
    };
    let mut bytes = vec![0; size as usize];
    backend
        .read_back_now(&source, &mut bytes)
        .expect("a read back");
    let words = bytes.as_chunks::<4>().0.iter();
    words.map(|w| f32::from_le_bytes(*w)).collect()
}

pub(super) type Target<B> = Arc<StreamTarget<B>>;

/// `size` bytes of `buffer` from `offset` to stream into.
pub(super) fn target<B: HostWindows>(
    gl: &Gl<B>,
    buffer: &Held<B>,
    offset: u32,
    size: u32,
) -> Target<B> {
    let made = gl.context.create_stream_output_target(buffer, offset, size);
    Arc::new(made.expect("a target"))
}

/// Binds `targets` from the bytes `from` of each on, or from where each was filled to where none.
pub(super) fn bind<B: HostWindows>(gl: &Gl<B>, targets: &[Option<&Target<B>>], from: Option<u32>) {
    let offsets = vec![from.unwrap_or(u32::MAX); targets.len()];
    gl.context
        .set_stream_output_targets(targets, &offsets, P::MESA_PRIM_POINTS);
}

/// A program giving vertex n the place (n, 10 + n) scaled into the picture and four numbers of its own.
const NUMBERED: &str = "#version 410
layout(location = 0) in vec2 at;
layout(location = 0) out vec4 told;
void main() {
    gl_Position = vec4(at, 0.25, 1.0);
    float n = float(gl_VertexID) + 100.0 * float(gl_InstanceID);
    told = vec4(n, n + 0.25, n + 0.5, n + 0.75);
}";

/// Every primitive's vertices are written in OpenGL's order (13.3 of OpenGL 4.6: each primitive as a list's), each value at its
/// place in its own buffer with the gaps between left as they were, by vertices and by indices, for each instance; and they are
/// drawn as well, but where the rasterizer discards them.
fn each_primitives_vertices_are_streamed_and_drawn<B: HostWindows>(gl: &Gl<B>) {
    let picture = gl.target();
    gl.framebuffer(&[&picture], None);
    let places = gl.buffer(&corners());
    let place = |n: usize| [(n % 5) as f32 / 2.0 - 1.0, (n / 5) as f32 / 2.0 - 1.0];
    let indices: [u16; 7] = [3, 0, 1, 5, 6, 10, 11];
    let held = gl.buffer(&indices.map(u16::to_le_bytes).concat());
    for mode in [
        P::MESA_PRIM_POINTS,
        P::MESA_PRIM_LINES,
        P::MESA_PRIM_LINE_STRIP,
        P::MESA_PRIM_LINE_LOOP,
        P::MESA_PRIM_TRIANGLES,
        P::MESA_PRIM_TRIANGLE_STRIP,
        P::MESA_PRIM_TRIANGLE_FAN,
    ] {
        for (indexed, instances, discards) in [(false, 1, 0), (true, 2, 0), (false, 1, 1)] {
            gl.raster_of(|state| state.rasterizer_discard = discards);
            streaming(
                gl,
                &Sources {
                    vertex: Some(NUMBERED),
                    fragment: Some(&white(4)),
                    ..Sources::default()
                },
                Streams::Vertex,
                // Out of their order: a gap of one number, two of the four told, and after another the whole position.
                &[
                    value(1, 4, None, 0, 4),
                    value(0, 4, Some(0), 1, 2),
                    value(1, 0, Some(0), 3, 1),
                ],
                [16, 24, 0, 0],
            );
            gl.vertices(&[(&places, 0, 8)], &[(0, 0, PIPE_FORMAT_R32G32_FLOAT, 0)]);
            let buffers = [(); 2].map(|()| gl.buffer(&floats(&[-9.0; 256])));
            let targets = buffers.each_ref().map(|b| target(gl, b, 0, 1024));
            bind(gl, &[Some(&targets[0]), Some(&targets[1])], Some(0));
            filled(gl, &picture, [0; 4]);
            let info = DrawInfo {
                index_size: if indexed { 2 } else { 0 },
                index: DrawInfoIndex {
                    resource: indexed.then_some(&held),
                    user: None,
                },
                instance_count: instances,
                ..drawn(mode)
            };
            let generated = gl.begun(Q::PIPE_QUERY_PRIMITIVES_GENERATED);
            let emitted = gl.counted(Q::PIPE_QUERY_PRIMITIVES_EMITTED, || {
                gl.draw(&info, &[(1, 6, 0)]);
            });
            let generated = gl.ended(generated);
            bind(gl, &[], None);
            // Vertex n of the range is the corner its number or its index names.
            let named = |n: usize| {
                if indexed {
                    usize::from(indices[n + 1])
                } else {
                    n + 1
                }
            };
            let primitives = decomposed(mode, 6);
            let each = primitives.iter().flatten().map(|n| named(*n));
            let each: Vec<usize> = each.collect();
            let mut want = [vec![-9.0f32; 256], vec![-9.0; 256]];
            let all = (0..instances).flat_map(|i| each.iter().map(move |n| (i, *n)));
            for (at, (instance, n)) in all.enumerate() {
                let told = n as f32 + 100.0 * instance as f32;
                want[0][4 * at + 1..][..2].copy_from_slice(&[told + 0.25, told + 0.5]);
                let [x, y] = place(n);
                want[1][6 * at..][..5].copy_from_slice(&[told + 0.75, x, y, 0.25, 1.0]);
            }
            let what = format!("{mode:?}, indexed {indexed}");
            for (buffer, want) in buffers.iter().zip(&want) {
                assert_eq!(&numbers(gl, buffer), want, "{what}");
            }
            let count = primitives.len() as u64 * u64::from(instances);
            assert_eq!((emitted, gl.result(&generated)), (count, count), "{what}");
            gl.context.destroy_query(generated);
            // The triangles of a list lie between the pixels' centres here.
            if mode != P::MESA_PRIM_TRIANGLES {
                let shown = gl.texels(&picture, 0, 0, 4) != [0; 64];
                assert_eq!(shown, discards == 0, "{what}: drawn as well");
            }
        }
    }
    gl.ok();
}

const POINT: &str = "#version 410
layout(location = 0) out float told;
void main() { gl_Position = vec4(-2.0, 0.0, 0.0, 1.0); told = float(gl_VertexID); }";

/// Points of one number a vertex, streamed into the first buffer.
fn points_of<B: HostWindows>(gl: &Gl<B>) {
    let picture = gl.target();
    gl.framebuffer(&[&picture], None);
    streaming(
        gl,
        &Sources {
            vertex: Some(POINT),
            fragment: Some(&white(1)),
            ..Sources::default()
        },
        Streams::Vertex,
        &[value(0, 0, Some(0), 0, 1)],
        [4, 0, 0, 0],
    );
    gl.vertices(&[], &[]);
}

/// A target bound again goes on after what was written there, by draw after draw and after others were bound, or starts at the
/// offset named; each keeps to its own part of its buffer, wherever that starts, and nothing is written while none is bound.
fn targets_go_on_from_where_they_were_filled<B: HostWindows>(gl: &Gl<B>) {
    points_of(gl);
    let points = drawn(P::MESA_PRIM_POINTS);
    let buffer = gl.buffer(&floats(&[-9.0; 32]));
    // Two parts of one buffer, the second from no place a device binds at.
    let [first, second] = [(8, 40), (68, 40)].map(|(at, size)| target(gl, &buffer, at, size));
    // One never filled goes on from its start.
    bind(gl, &[Some(&first)], None);
    gl.draw(&points, &[(1, 2, 0), (5, 1, 0)]);
    bind(gl, &[Some(&second)], Some(4));
    gl.draw(&points, &[(10, 1, 0)]);
    bind(gl, &[Some(&first)], None);
    gl.draw(&points, &[(6, 1, 0)]);
    bind(gl, &[], None);
    gl.draw(&points, &[(77, 3, 0)]);
    bind(gl, &[Some(&second)], None);
    gl.draw(&points, &[(11, 2, 0)]);
    let mut want = [-9.0f32; 32];
    want[2..6].copy_from_slice(&[1.0, 2.0, 5.0, 6.0]);
    want[18..21].copy_from_slice(&[10.0, 11.0, 12.0]);
    assert_eq!(numbers(gl, &buffer), want);
    bind(gl, &[Some(&first)], Some(12));
    gl.draw(&points, &[(20, 2, 0)]);
    want[5..7].copy_from_slice(&[20.0, 21.0]);
    assert_eq!(numbers(gl, &buffer), want);
    // An unbound first slot: nothing is written for it, and the program's next buffer is its own.
    bind(gl, &[None, Some(&second)], Some(0));
    gl.draw(&points, &[(30, 1, 0)]);
    assert_eq!(numbers(gl, &buffer), want);
    bind(gl, &[], None);
    gl.ok();
}

/// Of a program that streams into two buffers the one bound takes its own, whichever it is, also as the first a context has.
fn a_target_beside_an_unbound_one_is_filled<B: HostWindows>(gl: &Gl<B>) {
    for bound in [[true, false], [false, true], [true, true], [false, false]] {
        let own = super::contexts::beside(gl);
        let shown = own.target();
        own.framebuffer(&[&shown], None);
        own.vertices(&[], &[]);
        let vertex = "#version 410
layout(location = 0) out vec2 told;
void main() { gl_Position = vec4(0.0, 0.0, 0.0, 1.0); told = vec2(gl_VertexID, gl_VertexID + 50); }";
        let fragment = white(2);
        streaming(
            &own,
            &Sources {
                vertex: Some(vertex),
                fragment: Some(&fragment),
                ..Sources::default()
            },
            Streams::Vertex,
            &[value(0, 0, Some(0), 0, 1), value(1, 0, Some(0), 1, 1)],
            [4, 4, 0, 0],
        );
        let buffers = [(); 2].map(|()| own.buffer(&floats(&[-9.0; 4])));
        let targets = [0, 1].map(|n: usize| target(&own, &buffers[n], 0, 16));
        let given = [0, 1].map(|n: usize| bound[n].then_some(&targets[n]));
        bind(&own, &given, Some(0));
        let paths = || own.driver.shared.backend().slow_paths().counts;
        let before = paths()[SlowPath::StreamOutAsCompute as usize];
        own.draw(&drawn(P::MESA_PRIM_POINTS), &[(3, 2, 0)]);
        let ran = paths()[SlowPath::StreamOutAsCompute as usize] > before;
        assert_eq!(ran, bound != [false; 2], "{bound:?}");
        for (n, first) in [3.0f32, 53.0].into_iter().enumerate() {
            let want = match bound[n] {
                true => [first, first + 1.0, -9.0, -9.0],
                false => [-9.0; 4],
            };
            assert_eq!(numbers(&own, &buffers[n]), want, "{bound:?}, buffer {n}");
        }
        bind(&own, &[], None);
        own.context.destroy();
        gl.ok();
    }
}

/// A primitive that does not fit whole in what is left of a target is not written, nor any after it, and counted as made, not
/// as written.
fn what_does_not_fit_is_not_written_and_not_counted<B: HostWindows>(gl: &Gl<B>) {
    points_of(gl);
    let buffer = gl.buffer(&floats(&[-9.0; 32]));
    let short = target(gl, &buffer, 0, 7 * 4);
    bind(gl, &[Some(&short)], Some(0));
    let mut generated = 0;
    let written = gl.counted(Q::PIPE_QUERY_PRIMITIVES_EMITTED, || {
        generated = gl.counted(Q::PIPE_QUERY_PRIMITIVES_GENERATED, || {
            let triangles = drawn(P::MESA_PRIM_TRIANGLES);
            gl.draw(&triangles, &[(1, 3, 0), (4, 7, 0)]);
        });
    });
    assert_eq!((written, generated), (2, 3));
    let mut want = [-9.0f32; 32];
    want[..6].copy_from_slice(&[1.0, 2.0, 3.0, 4.0, 5.0, 6.0]);
    assert_eq!(numbers(gl, &buffer), want);
    bind(gl, &[], None);
    gl.ok();
}

/// A geometry program's and an evaluation program's vertices are streamed in place of the vertex program's: those of each
/// primitive it makes, and drawn as well.
fn later_stages_stream_what_they_make<B: HostWindows>(gl: &Gl<B>) {
    let picture = gl.target();
    gl.framebuffer(&[&picture], None);
    gl.vertices(&[], &[]);
    let vertex = "#version 410
layout(location = 0) out float number;
void main() { gl_Position = vec4(0.0, 0.0, 0.0, 1.0); number = float(gl_VertexID); }";
    // A square of two triangles of each point.
    let geometry = "#version 410
layout(points) in;
layout(triangle_strip, max_vertices = 4) out;
layout(location = 0) in float number[];
layout(location = 0) out vec2 told;
void main() {
    for (int i = 0; i < 4; i++) {
        gl_Position = vec4(2.0 * float(i & 1) - 1.0, 2.0 * float(i >> 1) - 1.0, 0.0, 1.0);
        told = vec2(number[0], float(i));
        EmitVertex();
    }
}";
    let control = "#version 410
layout(vertices = 1) out;
layout(location = 0) in float number[];
layout(location = 0) out float passed[];
void main() {
    passed[gl_InvocationID] = number[0];
    gl_TessLevelInner[0] = gl_TessLevelInner[1] = 1.0;
    gl_TessLevelOuter[0] = gl_TessLevelOuter[1] = gl_TessLevelOuter[2] = gl_TessLevelOuter[3] = 1.0;
}";
    let evaluation = "#version 410
layout(quads, equal_spacing, ccw) in;
layout(location = 0) in float passed[];
layout(location = 0) out vec2 told;
void main() {
    gl_Position = vec4(gl_TessCoord.xy * 2.0 - 1.0, 0.0, 1.0);
    told = vec2(passed[0], gl_TessCoord.x + 2.0 * gl_TessCoord.y);
}";
    for stage in [Streams::Geometry, Streams::Evaluation] {
        let geometric = stage == Streams::Geometry;
        streaming(
            gl,
            &Sources {
                vertex: Some(vertex),
                geometry: geometric.then_some(geometry),
                control: (!geometric).then_some(control),
                evaluation: (!geometric).then_some(evaluation),
                fragment: Some(&white(2)),
                ..Sources::default()
            },
            stage,
            &[value(0, 0, Some(0), 0, 2)],
            [8, 0, 0, 0],
        );
        gl.context.set_patch_vertices(1);
        let buffer = gl.buffer(&floats(&[-9.0; 64]));
        let whole = target(gl, &buffer, 0, 256);
        bind(gl, &[Some(&whole)], Some(0));
        filled(gl, &picture, [0; 4]);
        let mode = if geometric {
            P::MESA_PRIM_POINTS
        } else {
            P::MESA_PRIM_PATCHES
        };
        let mut generated = 0;
        let written = gl.counted(Q::PIPE_QUERY_PRIMITIVES_EMITTED, || {
            generated = gl.counted(Q::PIPE_QUERY_PRIMITIVES_GENERATED, || {
                gl.draw(&drawn(mode), &[(3, 2, 0)]);
            });
        });
        bind(gl, &[], None);
        assert_eq!((written, generated), (4, 4));
        let got = numbers(gl, &buffer);
        assert_eq!(got[24..], [-9.0; 40]);
        // Six vertices of each, each triangle of three corners of its own.
        let (vertices, _) = got[..24].as_chunks::<2>();
        for (at, triangle) in vertices.chunks(3).enumerate() {
            let from = 3.0 + (at / 2) as f32;
            assert!(triangle.iter().all(|v| v[0] == from), "{triangle:?}");
            let mut seen: Vec<_> = triangle.iter().map(|v| v[1] as u32).collect();
            if geometric {
                let order = [[0, 1, 2], [2, 1, 3]][at % 2];
                assert_eq!(seen, order, "{at}");
            }
            seen.sort_unstable();
            seen.dedup();
            assert_eq!(seen.len(), 3, "{triangle:?}");
        }
        assert_eq!(gl.texels(&picture, 0, 0, 4), [255; 64], "drawn as well");
    }
    gl.ok();
}

/// A program of each stage that says what it streams streams nothing where no buffer was ever bound for it, and is drawn.
fn what_no_target_takes_is_not_streamed<B: HostWindows>(gl: &Gl<B>) {
    let vertex = "#version 410
void main() { gl_Position = vec4(0.0, 0.0, 0.0, 1.0); }";
    let geometry = "#version 410
layout(points) in;
layout(triangle_strip, max_vertices = 4) out;
void main() {
    for (int i = 0; i < 4; i++) {
        gl_Position = vec4(2.0 * float(i & 1) - 1.0, 2.0 * float(i >> 1) - 1.0, 0.0, 1.0);
        EmitVertex();
    }
}";
    let own = super::contexts::beside(gl);
    let shown = own.target();
    own.framebuffer(&[&shown], None);
    own.vertices(&[], &[]);
    streaming(
        &own,
        &Sources {
            vertex: Some(vertex),
            geometry: Some(geometry),
            fragment: Some(WHITE),
            ..Sources::default()
        },
        Streams::Geometry,
        &[value(0, 0, None, 0, 4)],
        [16, 0, 0, 0],
    );
    let ran = || {
        let counts = own.driver.shared.backend().slow_paths().counts;
        counts[SlowPath::StreamOutAsCompute as usize]
    };
    let before = ran();
    own.draw(&drawn(P::MESA_PRIM_POINTS), &[(0, 1, 0)]);
    assert_eq!(own.texels(&shown, 0, 0, 4), [255; 64]);
    assert_eq!(ran(), before);
    own.context.destroy();
    gl.ok();
}

/// Each of the four buffers a program may stream into takes the value that is its own.
fn four_targets_take_a_value_each<B: HostWindows>(gl: &Gl<B>) {
    let shown = gl.target();
    gl.framebuffer(&[&shown], None);
    gl.vertices(&[], &[]);
    let vertex = "#version 410
layout(location = 0) out vec4 told;
void main() { gl_Position = vec4(0.0, 0.0, 0.0, 1.0); told = vec4(gl_VertexID) + vec4(0.0, 10.0, 20.0, 30.0); }";
    streaming(
        gl,
        &Sources {
            vertex: Some(vertex),
            fragment: Some(&white(4)),
            ..Sources::default()
        },
        Streams::Vertex,
        &[0u8, 1, 2, 3].map(|n| value(n.into(), 0, Some(0), n, 1)),
        [4; 4],
    );
    let buffers = [(); 4].map(|()| gl.buffer(&floats(&[-9.0; 4])));
    let targets = buffers.each_ref().map(|buffer| target(gl, buffer, 0, 16));
    bind(gl, &targets.each_ref().map(Some), Some(0));
    gl.draw(&drawn(P::MESA_PRIM_POINTS), &[(2, 3, 0)]);
    bind(gl, &[], None);
    for (n, buffer) in buffers.iter().enumerate() {
        let first = 2.0 + 10.0 * n as f32;
        let want = [first, first + 1.0, first + 2.0, -9.0];
        assert_eq!(numbers(gl, buffer), want, "buffer {n}");
    }
    gl.ok();
}

/// Four targets, of as many numbers a vertex as each one's place, go on each from where it was filled to: after a pause in which four
/// others took their places, and then each at the place after its own.
fn each_of_four_targets_goes_on_from_its_own_fill<B: HostWindows>(gl: &Gl<B>) {
    let shown = gl.target();
    gl.framebuffer(&[&shown], None);
    gl.vertices(&[], &[]);
    let vertex = "#version 410
layout(location = 0) out vec4 told;
void main() { gl_Position = vec4(0.0, 0.0, 0.0, 1.0); told = vec4(gl_VertexID) + vec4(0.0, 10.0, 20.0, 30.0); }";
    streaming(
        gl,
        &Sources {
            vertex: Some(vertex),
            fragment: Some(&white(4)),
            ..Sources::default()
        },
        Streams::Vertex,
        &[0u8, 1, 2, 3].map(|n| value(n.into(), 0, Some(0), 0, n + 1)),
        [4, 8, 12, 16],
    );
    let made = || {
        let buffer = gl.buffer(&floats(&[-9.0; 32]));
        let whole = target(gl, &buffer, 0, 128);
        (buffer, whole)
    };
    let (own, others) = ([(); 4].map(|()| made()), [(); 4].map(|()| made()));
    // What each buffer holds: of each vertex drawn while its target was at a place, that place's numbers.
    let mut held = [[(); 4].map(|()| Vec::new()), [(); 4].map(|()| Vec::new())];
    let points = drawn(P::MESA_PRIM_POINTS);
    let steps: [(usize, usize, Option<u32>, u32, u32); 5] = [
        (0, 0, Some(0), 1, 2),
        (1, 0, Some(0), 5, 3),
        (0, 0, None, 3, 1),
        (0, 1, None, 7, 1),
        (1, 0, None, 8, 1),
    ];
    for (whose, turned, from, first, count) in steps {
        let targets = [0, 1, 2, 3].map(|place| {
            let of = [&own, &others][whose];
            Some(&of[(place + turned) % 4].1)
        });
        bind(gl, &targets, from);
        gl.draw(&points, &[(first, count, 0)]);
        for place in 0..4 {
            let numbers = &mut held[whose][(place + turned) % 4];
            for vertex in first..first + count {
                let each = (0..=place).map(|c| (vertex + 10 * c as u32) as f32);
                numbers.extend(each);
            }
        }
        // The places go straight to others in the last steps, and to none before.
        if turned == 0 {
            bind(gl, &[], None);
        }
    }
    for (held, made) in held.iter().zip([&own, &others]) {
        for (n, (want, (buffer, _))) in held.iter().zip(made).enumerate() {
            let mut want = want.clone();
            want.resize(32, -9.0);
            assert_eq!(numbers(gl, buffer), want, "target {n}");
        }
    }
    gl.ok();
}

/// Two targets bound again in each other's places, neither unbound between, go on each from where it was filled to.
fn targets_that_change_places_go_on_each_from_its_own<B: HostWindows>(gl: &Gl<B>) {
    let shown = gl.target();
    gl.framebuffer(&[&shown], None);
    gl.vertices(&[], &[]);
    let vertex = "#version 410
layout(location = 0) out vec2 told;
void main() { gl_Position = vec4(0.0, 0.0, 0.0, 1.0); told = vec2(gl_VertexID, gl_VertexID + 50); }";
    streaming(
        gl,
        &Sources {
            vertex: Some(vertex),
            fragment: Some(&white(2)),
            ..Sources::default()
        },
        Streams::Vertex,
        &[value(0, 0, Some(0), 0, 1), value(1, 0, Some(0), 0, 2)],
        [4, 8, 0, 0],
    );
    let buffers = [(); 2].map(|()| gl.buffer(&floats(&[-9.0; 8])));
    let [a, b] = buffers.each_ref().map(|buffer| target(gl, buffer, 0, 32));
    let points = drawn(P::MESA_PRIM_POINTS);
    bind(gl, &[Some(&a), Some(&b)], Some(0));
    gl.draw(&points, &[(1, 2, 0)]);
    bind(gl, &[Some(&b), Some(&a)], None);
    gl.draw(&points, &[(3, 1, 0)]);
    bind(gl, &[Some(&a), Some(&b)], None);
    gl.draw(&points, &[(4, 1, 0)]);
    bind(gl, &[], None);
    let n = -9.0;
    assert_eq!(
        buffers.each_ref().map(|b| numbers(gl, b)),
        [
            vec![1.0, 2.0, 3.0, 53.0, 4.0, n, n, n],
            vec![1.0, 51.0, 2.0, 52.0, 3.0, 4.0, 54.0, n],
        ]
    );
    gl.ok();
}

/// The position a stage streams is the one its program writes, whichever way up the picture is drawn.
fn a_streamed_position_is_the_one_written<B: HostWindows>(gl: &Gl<B>) {
    let picture = gl.target();
    gl.framebuffer(&[&picture], None);
    gl.vertices(&[], &[]);
    gl.context.set_patch_vertices(1);
    let vertex = "#version 410
void main() { gl_Position = vec4(-0.5, 0.25, 0.125, 1.0); }";
    let geometry = "#version 410
layout(points) in;
layout(points, max_vertices = 1) out;
void main() { gl_Position = gl_in[0].gl_Position; EmitVertex(); }";
    let control = "#version 410
layout(vertices = 1) out;
void main() {
    gl_out[gl_InvocationID].gl_Position = gl_in[0].gl_Position;
    gl_TessLevelInner[0] = gl_TessLevelInner[1] = 1.0;
    for (int i = 0; i < 4; i++) gl_TessLevelOuter[i] = 1.0;
}";
    let evaluation = "#version 410
layout(quads, equal_spacing, ccw, point_mode) in;
void main() { gl_Position = gl_in[0].gl_Position; }";
    let half = SIDE as f32 / 2.0;
    for (stage, mode, points) in [
        (Streams::Vertex, P::MESA_PRIM_POINTS, 1),
        (Streams::Geometry, P::MESA_PRIM_POINTS, 1),
        (Streams::Evaluation, P::MESA_PRIM_PATCHES, 4),
    ] {
        let tessellated = stage == Streams::Evaluation;
        streaming(
            gl,
            &Sources {
                vertex: Some(vertex),
                geometry: (stage == Streams::Geometry).then_some(geometry),
                control: tessellated.then_some(control),
                evaluation: tessellated.then_some(evaluation),
                fragment: Some(WHITE),
                ..Sources::default()
            },
            stage,
            &[value(0, 0, None, 0, 4)],
            [16, 0, 0, 0],
        );
        for up in [1.0f32, -1.0] {
            gl.context.set_viewport_states(
                0,
                &[ViewportState {
                    scale: [half, half * up, 0.5],
                    translate: [half, half, 0.5],
                    swizzle_x: values::ViewportSwizzle(0),
                    swizzle_y: values::ViewportSwizzle(2),
                    swizzle_z: values::ViewportSwizzle(4),
                    swizzle_w: values::ViewportSwizzle(6),
                }],
            );
            let buffer = gl.buffer(&floats(&[-9.0; 32]));
            let whole = target(gl, &buffer, 0, 128);
            bind(gl, &[Some(&whole)], Some(0));
            gl.draw(&drawn(mode), &[(0, 1, 0)]);
            bind(gl, &[], None);
            let mut want = [-0.5f32, 0.25, 0.125, 1.0].repeat(points);
            want.resize(32, -9.0);
            assert_eq!(numbers(gl, &buffer), want, "up {up}");
        }
    }
    gl.ok();
}

/// More targets than there are buffers, or targets without an offset each, are refused, and no target is made in a texture.
fn targets_that_cannot_be_bound_are_refused<B: HostWindows>(gl: &Gl<B>) {
    let guilty = values::ResetStatus(PIPE_GUILTY_CONTEXT_RESET);
    let texture = gl.target();
    let made = gl.context.create_stream_output_target(&texture, 0, 64);
    assert!(made.is_none());
    gl.ok();
    let buffer = gl.buffer(&[0; 64]);
    let one = target(gl, &buffer, 0, 64);
    for (targets, offsets) in [(5, 5), (2, 1)] {
        let other = super::contexts::beside(gl);
        let targets = vec![Some(&one); targets];
        other
            .context
            .set_stream_output_targets(&targets, &vec![0; offsets], P::MESA_PRIM_POINTS);
        assert_eq!(other.context.get_device_reset_status(), guilty);
        other.context.destroy();
    }
    gl.ok();
}

/// A program that streams a number, and a fragment program that reads it.
fn one_number<B: HostWindows>(gl: &Gl<B>, vertex: &str, buffer: u32) {
    let fragment = white(1);
    let sources = Sources {
        vertex: Some(vertex),
        fragment: Some(&fragment),
        ..Sources::default()
    };
    let mut strides = [0; 4];
    strides[buffer as usize] = 4;
    let told = value(buffer, 0, Some(0), 0, 1);
    streaming(gl, &sources, Streams::Vertex, &[told], strides);
}

const COUNTED: &str = "#version 410
layout(location = 0) out float told;
void main() { gl_Position = vec4(0.0, 0.0, 0.0, 1.0); told = float(gl_VertexID); }";

/// Every range of a draw of three is streamed, one after another.
fn each_range_of_three_is_streamed<B: HostWindows>(gl: &Gl<B>) {
    let shown = gl.target();
    gl.framebuffer(&[&shown], None);
    gl.vertices(&[], &[]);
    one_number(gl, COUNTED, 0);
    let buffer = gl.buffer(&floats(&[-9.0; 8]));
    let whole = target(gl, &buffer, 0, 32);
    bind(gl, &[Some(&whole)], Some(0));
    // Triangles, which a program streams as three vertices each: points go one draw at a time.
    let ranges = [(3, 3, 0), (0, 0, 0), (7, 3, 0)];
    gl.draw(&drawn(P::MESA_PRIM_TRIANGLES), &ranges);
    bind(gl, &[], None);
    let want = [3.0, 4.0, 5.0, 7.0, 8.0, 9.0, -9.0, -9.0];
    assert_eq!(numbers(gl, &buffer), want);
    gl.ok();
}

/// Two programs that stream one after the other each read their own attributes, constants and textures, of other places, formats and
/// numbers.
fn each_program_streams_the_attributes_it_reads<B: HostWindows>(gl: &Gl<B>) {
    let shown = gl.target();
    gl.framebuffer(&[&shown], None);
    let held = gl.buffer(&floats(&[1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]));
    let buffer = gl.buffer(&floats(&[-9.0; 4]));
    let whole = target(gl, &buffer, 0, 16);
    let (single, pair) = (PIPE_FORMAT_R32_FLOAT, PIPE_FORMAT_R32G32_FLOAT);
    let points = drawn(P::MESA_PRIM_POINTS);
    bind(gl, &[Some(&whole)], Some(0));
    for (declared, read, elements, stride) in [
        (
            "layout(location = 0) in float a;",
            "a",
            vec![(0, 0, single, 0)],
            4,
        ),
        (
            "layout(location = 0) in vec2 a; layout(location = 1) in float b;",
            "a.y * 100.0 + b",
            vec![(0, 0, pair, 0), (0, 12, single, 0)],
            16,
        ),
        (
            "layout(location = 0) in float a;",
            "a * 1000.0",
            vec![(0, 4, single, 0)],
            8,
        ),
    ] {
        let vertex = format!(
            "#version 410
{declared}
layout(location = 0) out float told;
void main() {{ gl_Position = vec4(0.0, 0.0, 0.0, 1.0); told = {read}; }}"
        );
        one_number(gl, &vertex, 0);
        gl.vertices(&[(&held, 0, stride)], &elements);
        gl.draw(&points, &[(1, 1, 0)]);
    }
    bind(gl, &[], None);
    // The second number; the sixth hundreds and the eighth; and the fourth thousands.
    assert_eq!(numbers(gl, &buffer), [2.0, 608.0, 4000.0, -9.0]);
    gl.ok();
}

/// Two programs that stream values of other places and widths one after the other each stream their own.
fn each_program_streams_the_values_it_gives<B: HostWindows>(gl: &Gl<B>) {
    let shown = gl.target();
    gl.framebuffer(&[&shown], None);
    gl.vertices(&[], &[]);
    let buffer = gl.buffer(&floats(&[-9.0; 8]));
    let whole = target(gl, &buffer, 0, 32);
    bind(gl, &[Some(&whole)], Some(0));
    let points = drawn(P::MESA_PRIM_POINTS);
    for turn in 0..2 {
        one_number(gl, COUNTED, 0);
        gl.draw(&points, &[(3 + turn, 1, 0)]);
        let vertex = "#version 410
layout(location = 0) out vec4 first;
layout(location = 1) out vec2 second;
void main() {
    gl_Position = vec4(0.0, 0.0, 0.0, 1.0);
    first = vec4(0.0, 11.0, 12.0, 13.0) + float(gl_VertexID); second = vec2(21.0, 22.0) + float(gl_VertexID);
}";
        let fragment = "#version 410
layout(location = 0) in vec4 first;
layout(location = 1) in vec2 second;
layout(location = 0) out vec4 colour;
void main() { colour = first + second.xyxy * gl_FragCoord.x; }";
        let sources = Sources {
            vertex: Some(vertex),
            fragment: Some(fragment),
            ..Sources::default()
        };
        let outputs = [value(0, 0, Some(1), 0, 2), value(0, 8, Some(0), 3, 1)];
        streaming(gl, &sources, Streams::Vertex, &outputs, [12, 0, 0, 0]);
        gl.draw(&points, &[(1 + turn, 1, 0)]);
    }
    bind(gl, &[], None);
    let want = [3.0, 22.0, 23.0, 14.0, 4.0, 23.0, 24.0, 15.0];
    assert_eq!(numbers(gl, &buffer), want);
    // The same of the programs that place a patch's points.
    gl.context.set_patch_vertices(1);
    let control = "#version 410
layout(vertices = 1) out;
void main() {
    gl_TessLevelInner[0] = gl_TessLevelInner[1] = 1.0;
    for (int i = 0; i < 4; i++) gl_TessLevelOuter[i] = 1.0;
}";
    let placed = "layout(isolines, point_mode) in;
void main() { gl_Position = vec4(0.0, 0.0, 0.0, 1.0); float n = gl_TessCoord.x * 4.0;";
    let one =
        format!("#version 410\nlayout(location = 0) out float told;\n{placed} told = n + 1.0; }}");
    let two = format!(
        "#version 410
layout(location = 0) out vec4 first;
layout(location = 1) out vec2 second;
{placed} first = vec4(n, n + 5.0, n + 6.0, n + 7.0); second = vec2(n + 8.0, n + 9.0); }}"
    );
    let reads_two = "#version 410
layout(location = 0) in vec4 first;
layout(location = 1) in vec2 second;
layout(location = 0) out vec4 colour;
void main() { colour = first + second.xyxy * gl_FragCoord.x; }";
    let reads_one = white(1);
    let outputs = [value(0, 0, Some(1), 0, 2), value(0, 8, Some(0), 3, 1)];
    let told = [value(0, 0, Some(0), 0, 1)];
    for turn in 0..2 {
        for (evaluation, fragment, outputs, stride, want) in [
            (&one, reads_one.as_str(), &told[..], 4, vec![1.0, 5.0]),
            (
                &two,
                reads_two,
                &outputs[..],
                12,
                vec![8.0, 9.0, 7.0, 12.0, 13.0, 11.0],
            ),
        ] {
            let sources = Sources {
                vertex: Some("#version 410\nvoid main() { gl_Position = vec4(0.0); }"),
                control: Some(control),
                evaluation: Some(evaluation),
                fragment: Some(fragment),
                ..Sources::default()
            };
            streaming(
                gl,
                &sources,
                Streams::Evaluation,
                outputs,
                [stride, 0, 0, 0],
            );
            let buffer = gl.buffer(&floats(&[-9.0; 8]));
            let whole = target(gl, &buffer, 0, 32);
            bind(gl, &[Some(&whole)], Some(0));
            gl.draw(&drawn(P::MESA_PRIM_PATCHES), &[(0, 1, 0)]);
            bind(gl, &[], None);
            let got = numbers(gl, &buffer);
            assert_eq!(
                got[..want.len()],
                want,
                "turn {turn}, {stride} bytes a point"
            );
        }
    }
    gl.ok();
}

/// Of three targets the third alone is bound, from a place of its own: it is filled from there, and drawn beside.
fn the_third_target_alone_is_filled_from_its_own_place<B: HostWindows>(gl: &Gl<B>) {
    let shown = gl.target();
    gl.framebuffer(&[&shown], None);
    gl.vertices(&[], &[]);
    one_number(gl, COUNTED, 2);
    let buffer = gl.buffer(&floats(&[-9.0; 6]));
    let whole = target(gl, &buffer, 0, 24);
    let targets = [None, None, Some(&whole)];
    gl.context
        .set_stream_output_targets(&targets, &[0, 4, 8], P::MESA_PRIM_POINTS);
    gl.draw(&drawn(P::MESA_PRIM_POINTS), &[(5, 2, 0)]);
    bind(gl, &[], None);
    assert_eq!(numbers(gl, &buffer), [-9.0, -9.0, 5.0, 6.0, -9.0, -9.0]);
    gl.ok();
}

/// Samples, the primitives made and those streamed are counted at once, the latter twice, whichever is begun last, of a draw that streams and of one that
/// does not.
fn each_count_of_many_that_run_at_once_is_its_own<B: HostWindows>(gl: &Gl<B>) {
    let shown = gl.target();
    gl.framebuffer(&[&shown], None);
    gl.vertices(&[], &[]);
    one_number(gl, COUNTED, 0);
    let buffer = gl.buffer(&floats(&[-9.0; 8]));
    let whole = target(gl, &buffer, 0, 8);
    // Two of primitives made, and two of those streamed, may run beside each other.
    let kinds = [
        Q::PIPE_QUERY_OCCLUSION_COUNTER,
        Q::PIPE_QUERY_PRIMITIVES_GENERATED,
        Q::PIPE_QUERY_PRIMITIVES_EMITTED,
        Q::PIPE_QUERY_PRIMITIVES_GENERATED,
        Q::PIPE_QUERY_PRIMITIVES_EMITTED,
    ];
    for streams in [true, false] {
        for first in 0..kinds.len() {
            let mut kinds = kinds;
            kinds.rotate_left(first);
            let targets = [Some(&whole)];
            bind(gl, if streams { &targets } else { &[] }, Some(0));
            let running = kinds.map(|kind| gl.begun(kind));
            // Three points over one pixel, of which the target holds two.
            gl.draw(&drawn(P::MESA_PRIM_POINTS), &[(0, 3, 0)]);
            for (kind, query) in kinds.into_iter().zip(running) {
                let query = gl.ended(query);
                let want = match kind {
                    Q::PIPE_QUERY_PRIMITIVES_EMITTED if streams => 2,
                    Q::PIPE_QUERY_PRIMITIVES_EMITTED => 0,
                    _ => 3,
                };
                let what = format!("{kind:?} of {kinds:?}, streams {streams}");
                assert_eq!(gl.result(&query), want, "{what}");
                gl.context.destroy_query(query);
            }
        }
    }
    bind(gl, &[], None);
    gl.ok();
}
