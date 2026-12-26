// Written by tools/api-crate-generator from Khronos's gl.xml (and ANGLE's gl_angle_ext.xml for ANGLE's extensions), pinned in src/khronos/write.rs. Do not edit.
//! The tests every implementation of wcontainers-opengl-es over wcontainers-egl runs, written against the traits
//! alone: a context made, drawn with and read back; every check of the implementation's own, each shown refused by
//! the implementation itself (not the library), with every buffer a heap allocation of exactly the length named or a
//! part of a longer one whose rest the call must not reach; every method called; a query's result read as soon as it
//! ended. Every test that needs only OpenGL ES has a form taking contexts however they were made (`*_on`, run by name
//! with `run_on_any_context`), for an implementation with no EGL (a browser's WebGL 2).

use std::path::Path;

use wcontainers_egl::Egl;
use wcontainers_egl::constants as egl;
use wcontainers_opengl_es::constants as gl;
use wcontainers_opengl_es::{CompressedPixelUnpack, OnEgl, OpenGlEs, PixelPack, PixelUnpack};

/// The values the method calls pick from: edges, and numbers small enough that no draw or store takes long.
const NUMBERS: [i32; 8] = [0, 1, 2, 3, 4, 64, -1, i32::MIN];
const WORDS: [u32; 12] = [0, 1, 2, gl::TEXTURE_2D, gl::ARRAY_BUFFER, gl::RGBA, gl::UNSIGNED_BYTE, gl::FLOAT, gl::TRIANGLES, gl::COLOR, gl::FRAMEBUFFER, u32::MAX];
const SIZES: [i64; 6] = [0, 1, 4, 16, 256, -1];
const FLOATS: [f32; 6] = [0.0, 1.0, -1.0, 0.5, f32::MAX, f32::NAN];
const LENGTHS: [usize; 6] = [0, 1, 3, 4, 16, 1024];

/// The side of the pixel buffer and of the images the scenarios draw and read.
const SIDE: i32 = 4;
/// Bytes of one RGBA8 pixel.
const PIXEL: usize = 4;
/// The pixels of a SIDE by SIDE RGBA8 image.
const IMAGE: usize = (SIDE * SIDE) as usize * PIXEL;
/// One second, the most a scenario waits for its fence.
const SECOND: u64 = 1_000_000_000;

/// A SIDE by SIDE pixel buffer's attributes.
const PBUFFER: [i32; 5] = [egl::WIDTH, SIDE, egl::HEIGHT, SIDE, egl::NONE];

/// An OpenGL ES 3 context's attributes.
const CONTEXT_ES3: [i32; 3] = [egl::CONTEXT_MAJOR_VERSION, 3, egl::NONE];

/// SplitMix64's output function (Vigna's splitmix64.c, the steps after its state is advanced): a mixing of 64 bits
/// that changes about half the bits for every bit changed.
fn mixed(seed: u64) -> u64 {
    let mut z = seed;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// The value of `values` the seed picks: the mixed seed's remainder by their count, so that seeds next to each other
/// pick apart and every value is picked by some seed.
fn pick<T: Copy>(values: &[T], seed: usize) -> T {
    let count = u64::try_from(values.len()).expect("a count of 64 bits");
    values[usize::try_from(mixed(u64::try_from(seed).expect("a seed of 64 bits")) % count).expect("a place below the count")]
}

/// A length of LENGTHS, picked by the seed.
fn length(seed: usize) -> usize {
    pick(&LENGTHS, seed)
}

/// What a scenario holds: EGL's library, its display, the context and its pixel buffer, and the OpenGL ES context.
struct Made<E: Egl, G> {
    egl: E,
    display: E::Display,
    context: E::Context,
    gl: G,
}

fn make<E: Egl, G: OnEgl<E>>(folder: Option<&Path>, attributes: &[i32]) -> Made<E, G> {
    let library = E::load(folder).expect("EGL loads from the folder named");
    let display = library.get_display().expect("the default display");
    let (major, minor) = library.initialize(&display).expect("the display initializes");
    assert!(egl_is_new_enough(major, minor), "EGL {major}.{minor}");
    assert!(library.bind_api(egl::OPENGL_ES_API.cast_unsigned()));
    let mut configs = vec![None; 8];
    let wanted = [
        egl::SURFACE_TYPE, egl::PBUFFER_BIT, egl::RENDERABLE_TYPE, egl::OPENGL_ES3_BIT, egl::RED_SIZE, 8, egl::GREEN_SIZE, 8, egl::BLUE_SIZE, 8,
        egl::ALPHA_SIZE, 8, egl::NONE,
    ];
    let found = library.choose_config(&display, &wanted, &mut configs).expect("eglChooseConfig succeeds");
    assert_eq!(usize::try_from(found).ok(), Some(configs.iter().flatten().count()), "the configurations found are those written");
    let config = configs[0].clone().expect("a configuration for OpenGL ES 3 with a pixel buffer");
    assert_eq!(library.get_config_attrib(&display, &config, egl::RED_SIZE), Some(8));
    let context = library.create_context(&display, &config, None, attributes).expect("an OpenGL ES 3 context");
    let surface = library.create_pbuffer_surface(&display, &config, &PBUFFER).expect("a pixel buffer surface");
    assert_eq!((library.query_surface(&display, &surface, egl::WIDTH), library.query_surface(&display, &surface, egl::HEIGHT)), (Some(SIDE), Some(SIDE)));
    let gl = G::new(&library, &display, &context, Some(&surface), Some(&surface)).expect("the context binds");
    Made { egl: library, display, context, gl }
}

/// Whether EGL `major`.`minor` is one the suite runs on: 1.4 (pixel buffers of OpenGL ES 3 contexts) or any later 1.x
/// (each EGL 1.x specification keeps what the one before it promises; a later major version need not).
fn egl_is_new_enough(major: i32, minor: i32) -> bool {
    major == 1 && minor >= 4
}

/// `make` for a library that may lie: no answer is checked, and None when a context cannot be had.
fn reach<E: Egl, G: OnEgl<E>>(library: &E) -> Option<(E::Display, E::Context, G)> {
    let display = library.get_display()?;
    library.initialize(&display)?;
    let _ = library.bind_api(egl::OPENGL_ES_API.cast_unsigned());
    let mut configs = vec![None; 8];
    library.choose_config(&display, &[egl::SURFACE_TYPE, egl::PBUFFER_BIT, egl::RENDERABLE_TYPE, egl::OPENGL_ES3_BIT, egl::NONE], &mut configs)?;
    let config = configs.into_iter().flatten().next()?;
    let context = library.create_context(&display, &config, None, &CONTEXT_ES3)?;
    let surface = library.create_pbuffer_surface(&display, &config, &PBUFFER)?;
    let gl = G::new(library, &display, &context, Some(&surface), Some(&surface))?;
    Some((display, context, gl))
}

/// `reach`, tried until it gives a context (a lying library refuses some of the calls at random), with the library
/// loaded once.
fn reached<E: Egl, G: OnEgl<E>>(folder: Option<&Path>) -> Made<E, G> {
    let library = (0..1000).find_map(|_| E::load(folder)).expect("EGL loads");
    let (display, context, gl) = (0..1000).find_map(|_| reach::<E, G>(&library)).expect("a context within 1000 tries");
    Made { egl: library, display, context, gl }
}

fn compiled<G: OpenGlEs>(gl: &G, kind: u32, source: &str) -> u32 {
    let shader = gl.create_shader(kind);
    gl.shader_source(shader, &[source.as_bytes()]);
    gl.compile_shader(shader);
    let mut status = [0_i32];
    gl.get_shaderiv(shader, gl::COMPILE_STATUS, &mut status);
    let mut log = vec![0_u8; 4096];
    let written = gl.get_shader_info_log(shader, &mut log);
    assert_eq!(status[0], 1, "{}", String::from_utf8_lossy(&log[..usize::try_from(written).unwrap_or(0).min(log.len())]));
    shader
}

/// Makes a context, writes and reads back a buffer and an image, draws a triangle over the pixel buffer and reads it.
pub fn draws_and_reads_back<E: Egl, G: OnEgl<E>>(folder: Option<&Path>) {
    let made = make::<E, G>(folder, &CONTEXT_ES3);
    draws_and_reads_back_on(&made.gl);
    assert!(made.egl.make_current(&made.display, None, None, None));
    assert!(made.egl.destroy_context(&made.display, &made.context));
}

/// `draws_and_reads_back` on a context made by any means, whose default frame buffer is SIDE by SIDE pixels.
pub fn draws_and_reads_back_on<G: OpenGlEs>(gl: &G) {
    let version = gl.get_string(gl::VERSION).expect("a version");
    assert!(version.starts_with(b"OpenGL ES 3"), "{}", String::from_utf8_lossy(&version));
    // A buffer written whole, then in part, and read back.
    let mut buffers = [0_u32; 2];
    gl.gen_buffers(&mut buffers);
    assert!(buffers.iter().all(|&buffer| buffer != 0));
    gl.bind_buffer(gl::ARRAY_BUFFER, buffers[0]);
    let bytes: Vec<u8> = (0..=u8::MAX).collect();
    gl.buffer_data(gl::ARRAY_BUFFER, i64::try_from(bytes.len()).unwrap_or(0), Some(&bytes), gl::STATIC_DRAW);
    gl.buffer_sub_data(gl::ARRAY_BUFFER, 16, &[7; PIXEL]);
    let mut back = vec![0_u8; 32];
    assert!(gl.map_buffer_range_read(gl::ARRAY_BUFFER, 0, &mut back));
    let mut expected: Vec<u8> = (0..32).collect();
    expected[16..20].fill(7);
    assert_eq!(back, expected);
    // An image written and read back through a frame buffer.
    let mut textures = [0_u32];
    gl.gen_textures(&mut textures);
    gl.bind_texture(gl::TEXTURE_2D, textures[0]);
    gl.tex_storage_2d(gl::TEXTURE_2D, 1, gl::RGBA8, SIDE, SIDE);
    // Each of the 64 bytes its own and none zero, so that a byte not written or written elsewhere shows.
    let pixels: Vec<u8> = (1..=64).collect();
    gl.tex_sub_image_2d(gl::TEXTURE_2D, 0, 0, 0, SIDE, SIDE, gl::RGBA, gl::UNSIGNED_BYTE, PixelUnpack::Bytes(&pixels));
    let mut framebuffers = [0_u32];
    gl.gen_framebuffers(&mut framebuffers);
    gl.bind_framebuffer(gl::FRAMEBUFFER, framebuffers[0]);
    gl.framebuffer_texture_2d(gl::FRAMEBUFFER, gl::COLOR_ATTACHMENT0, gl::TEXTURE_2D, textures[0], 0);
    assert_eq!(gl.check_framebuffer_status(gl::FRAMEBUFFER), gl::FRAMEBUFFER_COMPLETE);
    let mut read = vec![0_u8; IMAGE];
    gl.read_pixels(0, 0, SIDE, SIDE, gl::RGBA, gl::UNSIGNED_BYTE, PixelPack::Bytes(&mut read));
    assert_eq!(read, pixels);
    // A triangle over the whole pixel buffer in one colour.
    gl.bind_framebuffer(gl::FRAMEBUFFER, 0);
    let vertex = compiled(gl, gl::VERTEX_SHADER, "#version 300 es\nlayout(location = 0) in vec2 at;\nvoid main() { gl_Position = vec4(at, 0.0, 1.0); }\n");
    let fragment = compiled(
        gl,
        gl::FRAGMENT_SHADER,
        "#version 300 es\nprecision mediump float;\nuniform vec4 colour;\nout vec4 drawn;\nvoid main() { drawn = colour; }\n",
    );
    let program = gl.create_program();
    gl.attach_shader(program, vertex);
    gl.attach_shader(program, fragment);
    gl.link_program(program);
    let mut linked = [0_i32];
    gl.get_programiv(program, gl::LINK_STATUS, &mut linked);
    assert_eq!(linked[0], 1);
    gl.use_program(program);
    let colour = gl.get_uniform_location(program, c"colour");
    assert!(colour >= 0);
    gl.uniform4fv(colour, &[0.0, 1.0, 0.0, 1.0]);
    let mut arrays = [0_u32];
    gl.gen_vertex_arrays(&mut arrays);
    gl.bind_vertex_array(arrays[0]);
    gl.bind_buffer(gl::ARRAY_BUFFER, buffers[1]);
    let corners: [f32; 6] = [-1.0, -1.0, 3.0, -1.0, -1.0, 3.0];
    let triangle: Vec<u8> = corners.iter().flat_map(|value| value.to_ne_bytes()).collect();
    gl.buffer_data(gl::ARRAY_BUFFER, i64::try_from(triangle.len()).unwrap_or(0), Some(&triangle), gl::STATIC_DRAW);
    gl.enable_vertex_attrib_array(0);
    gl.vertex_attrib_pointer(0, 2, gl::FLOAT, false, 0, 0);
    gl.viewport(0, 0, SIDE, SIDE);
    gl.draw_arrays(gl::TRIANGLES, 0, 3);
    let fence = gl.fence_sync(gl::SYNC_GPU_COMMANDS_COMPLETE, 0).expect("a fence");
    let waited = gl.client_wait_sync(&fence, gl::SYNC_FLUSH_COMMANDS_BIT, SECOND);
    assert!(matches!(waited, gl::ALREADY_SIGNALED | gl::CONDITION_SATISFIED), "{waited:#x}");
    let mut status = [0_i32];
    gl.get_synciv(&fence, gl::SYNC_STATUS, &mut status);
    assert_eq!(status[0].cast_unsigned(), gl::SIGNALED);
    gl.delete_sync(&fence);
    let mut drawn = vec![0_u8; IMAGE];
    gl.read_pixels(0, 0, SIDE, SIDE, gl::RGBA, gl::UNSIGNED_BYTE, PixelPack::Bytes(&mut drawn));
    assert!(drawn.chunks(PIXEL).all(|pixel| pixel == [0, u8::MAX, 0, u8::MAX]), "{drawn:?}");
    assert_eq!(gl.get_error(), gl::NO_ERROR);
    gl.delete_textures(&textures);
    gl.delete_buffers(&buffers);
    gl.delete_framebuffers(&framebuffers);
    gl.delete_vertex_arrays(&arrays);
    gl.delete_program(program);
    gl.delete_shader(vertex);
    gl.delete_shader(fragment);
}

/// Asserts that the next error is the one the glue refused with, and that the refusal left nothing pending.
fn refused<G: OpenGlEs>(gl: &G, error: u32, what: &str) {
    assert_eq!(gl.get_error(), error, "{what}");
    assert_eq!(gl.get_error(), gl::NO_ERROR, "{what}: one error only");
}

/// How a test tells the implementation's own refusals from the library's errors: the number of calls each refused
/// itself so far (the OpenGL ES context's, and EGL's on the calling thread). A check removed from the implementation
/// leaves the count where it was, even where the library refuses the call with the same error.
pub struct Counts<E, G> {
    pub gl: fn(&G) -> u64,
    pub egl: fn(&E) -> u64,
}

/// The count of the calls an implementation refused itself (`Counts::gl`), or none for one whose checks another
/// makes (a browser checks every WebGL call): then a refusal is any error, with nothing else pending.
pub type Refusals<G> = Option<fn(&G) -> u64>;

/// The method a lying implementation (`Dropping`) drops: its calls reach nothing and answer nothing.
pub trait Dropped {
    const METHOD: &'static str;
    /// What the dropped method answers where its answer is `Option<()>` (an extension's command): None, unless the lie
    /// is that it answers.
    const ANSWER: Option<()> = None;
    /// The extensions whose names the lie hides from every string the implementation answers (the context then names
    /// none of them).
    const HIDDEN: &'static [&'static str] = &[];
}

/// `answer`, unless it is the name of one of the `hidden` extensions (as `names` reads a name): then the name of no
/// extension.
fn hidden(answer: Option<Vec<u8>>, hidden: &[&str]) -> Option<Vec<u8>> {
    answer.map(|name| if hidden.iter().any(|wanted| names(core::slice::from_ref(&name), wanted)) { b"GL_WCONTAINERS_hidden".to_vec() } else { name })
}

/// The count of `gl`'s own refusals by `count` where `gl` is the first context this process asked about, else 0: counts
/// that tell only the first context's refusals (a lie each suite function counting per context must refuse).
pub fn first_context_only<G>(gl: &G, count: fn(&G) -> u64) -> u64 {
    static FIRST: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
    let at = core::ptr::from_ref(gl).addr();
    if *FIRST.get_or_init(|| at) == at { count(gl) } else { 0 }
}

/// The lies the suite's own tests tell, each the method it drops (and so what a suite function relying on it must see).
pub mod lies {
    /// No pixels read: what was drawn is never seen.
    pub struct ReadsNoPixels;
    /// No query's result read.
    pub struct ReadsNoQuery;
    /// No stencil compare set for a face.
    pub struct SetsNoStencil;
    /// No float state read.
    pub struct GetsNoFloats;
    /// No integer state read.
    pub struct GetsNoIntegers;
    /// No extension named.
    pub struct NamesNoExtension;
    /// No string answered (the version among them).
    pub struct GivesNoString;
    /// No buffer name made.
    pub struct MakesNoBuffers;
    /// No vertex array deleted.
    pub struct DeletesNoVertexArrays;
    /// No program deleted.
    pub struct DeletesNoPrograms;
    /// No shader deleted.
    pub struct DeletesNoShaders;
    /// No buffer deleted.
    pub struct DeletesNoBuffers;

    impl super::Dropped for DeletesNoVertexArrays {
        const METHOD: &'static str = "delete_vertex_arrays";
    }

    impl super::Dropped for DeletesNoPrograms {
        const METHOD: &'static str = "delete_program";
    }

    impl super::Dropped for DeletesNoShaders {
        const METHOD: &'static str = "delete_shader";
    }

    impl super::Dropped for DeletesNoBuffers {
        const METHOD: &'static str = "delete_buffers";
    }

    impl super::Dropped for ReadsNoPixels {
        const METHOD: &'static str = "read_pixels";
    }

    impl super::Dropped for ReadsNoQuery {
        const METHOD: &'static str = "get_query_objectuiv";
    }

    impl super::Dropped for SetsNoStencil {
        const METHOD: &'static str = "stencil_func_separate";
    }

    impl super::Dropped for GetsNoFloats {
        const METHOD: &'static str = "get_floatv";
    }

    impl super::Dropped for GetsNoIntegers {
        const METHOD: &'static str = "get_integerv";
    }

    impl super::Dropped for NamesNoExtension {
        const METHOD: &'static str = "get_stringi";
    }

    impl super::Dropped for GivesNoString {
        const METHOD: &'static str = "get_string";
    }

    impl super::Dropped for MakesNoBuffers {
        const METHOD: &'static str = "gen_buffers";
    }
}

/// The name the test harness gives the test `name` of the module `module` (its path without the crate's name).
pub fn test_name(module: &str, name: &str) -> String {
    match module.split_once("::") {
        Some((_, inner)) => format!("{inner}::{name}"),
        None => name.to_string(),
    }
}

/// How long the process of a lie's test may run.
pub const LIE_SECONDS: u64 = 600;

/// Asserts that the call was refused by the implementation itself, with the error, and that nothing else is pending;
/// with no count, that it was refused with some error.
fn glue_refuses<G: OpenGlEs>(gl: &G, refusals: Refusals<G>, error: u32, what: &str, call: impl FnOnce()) {
    let Some(count) = refusals else {
        call();
        assert_ne!(gl.get_error(), gl::NO_ERROR, "{what}: refused");
        assert_eq!(gl.get_error(), gl::NO_ERROR, "{what}: one error only");
        return;
    };
    let before = count(gl);
    call();
    assert_eq!(count(gl), before + 1, "{what}: refused by the implementation itself");
    refused(gl, error, what);
}

/// Asserts that the call passed the implementation's checks and the library took it without an error.
fn glue_passes<G: OpenGlEs>(gl: &G, refusals: Refusals<G>, what: &str, call: impl FnOnce()) {
    let before = refusals.map(|count| count(gl));
    call();
    assert_eq!(refusals.map(|count| count(gl)), before, "{what}: not refused");
    assert_eq!(gl.get_error(), gl::NO_ERROR, "{what}: no error");
}

/// Asserts that the EGL call was refused by the implementation itself, with the error.
fn egl_refuses<E: Egl, G>(egl: &E, counts: &Counts<E, G>, error: i32, what: &str, call: impl FnOnce() -> bool) {
    let before = (counts.egl)(egl);
    let succeeded = call();
    assert!(!succeeded, "{what}: refused");
    assert_eq!((counts.egl)(egl), before + 1, "{what}: refused by the implementation itself");
    assert_eq!(egl.get_error(), error, "{what}");
}

/// The values in a heap allocation of exactly their length: a call that reads or writes past it reaches memory the
/// allocator guards (AddressSanitizer reports it), or the values a test placed after a part it gives.
fn heap<T: Clone>(values: &[T]) -> Vec<T> {
    values.to_vec()
}

/// A value no call of these tests writes, kept past the end of what a call is given: a call that wrote or read past
/// its slice changes it, or reads it back.
const LEFT: i32 = 0x5EED_5EED;
/// `LEFT` as an unsigned value.
const LEFT_WORD: u32 = 0x5EED_5EED;
/// A clear colour's first channel, given alone; the three after it in memory are `BEYOND`.
const GIVEN: f32 = 0.25;
/// What follows the one value a clear is given: read only by a call that reads past its slice.
const BEYOND: f32 = 0.75;
/// An integer clear's first channel, given alone; `LEFT` follows it.
const GIVEN_INTEGER: i32 = 5;
/// A value no format, type or attachment is: the library refuses it, so a call that reads it shows.
const NO_VALUE: u32 = 0x1234;

/// Pixel transfers read and write only the caller's bytes, as many as the pixel store state makes the transfer, and
/// only with no pixel buffer bound; an offset only with one bound; a format or type the implementation does not know
/// is refused. Every buffer given is a heap allocation of exactly the length named.
pub fn refuses_pixels_past_what_was_given<E: Egl, G: OnEgl<E>>(folder: Option<&Path>, counts: &Counts<E, G>) {
    let made = make::<E, G>(folder, &CONTEXT_ES3);
    refuses_pixels_past_what_was_given_on(&made.gl, Some(counts.gl));
}

/// `refuses_pixels_past_what_was_given` on a context made by any means.
pub fn refuses_pixels_past_what_was_given_on<G: OpenGlEs>(gl: &G, refusals: Refusals<G>) {
    let mut textures = [0_u32; 2];
    gl.gen_textures(&mut textures);
    gl.bind_texture(gl::TEXTURE_2D, textures[0]);
    gl.tex_storage_2d(gl::TEXTURE_2D, 1, gl::RGBA8, SIDE, SIDE);
    gl.bind_texture(gl::TEXTURE_2D_ARRAY, textures[1]);
    gl.tex_storage_3d(gl::TEXTURE_2D_ARRAY, 1, gl::RGBA8, SIDE, SIDE, 2);
    let unpack = |bytes: usize| vec![0_u8; bytes];
    let two = |pixels: &[u8]| gl.tex_sub_image_2d(gl::TEXTURE_2D, 0, 0, 0, SIDE, SIDE, gl::RGBA, gl::UNSIGNED_BYTE, PixelUnpack::Bytes(pixels));
    let three = |pixels: &[u8]| gl.tex_sub_image_3d(gl::TEXTURE_2D_ARRAY, 0, 0, 0, 0, SIDE, SIDE, 2, gl::RGBA, gl::UNSIGNED_BYTE, PixelUnpack::Bytes(pixels));
    // Each edge is two literal byte counts: the longest refused and the shortest taken. A 4 by 4 RGBA8 image is 64.
    glue_refuses(gl, refusals, gl::INVALID_VALUE, "pixels one byte short", || two(&unpack(63)));
    glue_passes(gl, refusals, "pixels exactly as long", || two(&unpack(64)));
    // Each pixel store value moves the end of what is read; the caller's bytes must reach it. Skipped pixels are
    // given rows one pixel longer than the width: WebGL 2 refuses pixels skipped past a row's end (§5.35), which OpenGL
    // ES reads from the next row.
    let stores: [(&[(u32, i32)], usize, usize); 3] = [
        // Rows of 8 pixels: the last row starts 3 rows of 32 bytes in, and is 16 long.
        (&[(gl::UNPACK_ROW_LENGTH, 8)], 111, 112),
        // One row of 16 bytes skipped, then the image's 64.
        (&[(gl::UNPACK_SKIP_ROWS, 1)], 79, 80),
        // Rows of 5 pixels, one skipped: the last row's pixels start 3 rows of 20 bytes and one pixel in, 16 long.
        (&[(gl::UNPACK_ROW_LENGTH, 5), (gl::UNPACK_SKIP_PIXELS, 1)], 79, 80),
    ];
    // (Each row's store values its own: a row twice would leave one untried.)
    assert_eq!(stores.iter().map(|(values, ..)| *values).collect::<std::collections::BTreeSet<_>>().len(), 3, "each row of stores once");
    for (values, short, needed) in stores {
        for &(name, value) in values {
            gl.pixel_storei(name, value);
        }
        let name = values.last().map_or(0, |(name, _)| *name);
        glue_refuses(gl, refusals, gl::INVALID_VALUE, &format!("pixels short of the store value {name:#x}"), || two(&unpack(short)));
        glue_passes(gl, refusals, &format!("pixels as long as the store value {name:#x} asks"), || two(&unpack(needed)));
        for &(name, _) in values {
            gl.pixel_storei(name, 0);
        }
    }
    // Rows of 3 pixels aligned to 8 bytes: 16 bytes apart, the last 12 long.
    gl.pixel_storei(gl::UNPACK_ALIGNMENT, 8);
    let aligned = |pixels: &[u8]| gl.tex_sub_image_2d(gl::TEXTURE_2D, 0, 0, 0, 3, 2, gl::RGBA, gl::UNSIGNED_BYTE, PixelUnpack::Bytes(pixels));
    glue_refuses(gl, refusals, gl::INVALID_VALUE, "pixels short of the unpack alignment", || aligned(&unpack(27)));
    glue_passes(gl, refusals, "pixels as long as the unpack alignment asks", || aligned(&unpack(28)));
    gl.pixel_storei(gl::UNPACK_ALIGNMENT, 4);
    // Images: two of them (128 bytes), then the first taller by the image height (8 rows: 128 bytes, then 64), then one
    // skipped (64, then 128).
    glue_refuses(gl, refusals, gl::INVALID_VALUE, "two images one byte short", || three(&unpack(127)));
    glue_passes(gl, refusals, "two images", || three(&unpack(128)));
    for (name, value) in [(gl::UNPACK_IMAGE_HEIGHT, 8), (gl::UNPACK_SKIP_IMAGES, 1)] {
        gl.pixel_storei(name, value);
        glue_refuses(gl, refusals, gl::INVALID_VALUE, &format!("two images short of the store value {name:#x}"), || three(&unpack(191)));
        glue_passes(gl, refusals, &format!("images as long as the store value {name:#x} asks"), || three(&unpack(192)));
        gl.pixel_storei(name, 0);
    }
    let whole = unpack(IMAGE);
    glue_refuses(gl, refusals, gl::INVALID_ENUM, "a pixel type the implementation does not know", || {
        gl.tex_sub_image_2d(gl::TEXTURE_2D, 0, 0, 0, SIDE, SIDE, gl::RGBA, NO_VALUE, PixelUnpack::Bytes(&whole));
    });
    glue_refuses(gl, refusals, gl::INVALID_ENUM, "a pixel format the implementation does not know", || {
        gl.tex_sub_image_2d(gl::TEXTURE_2D, 0, 0, 0, SIDE, SIDE, NO_VALUE, gl::UNSIGNED_BYTE, PixelUnpack::Bytes(&whole));
    });
    // Offsets need an unpack buffer; bytes need none.
    let offset = u64::try_from(IMAGE).unwrap_or(0);
    let compressed = CompressedPixelUnpack::Offset { offset, size: 16 };
    glue_refuses(gl, refusals, gl::INVALID_OPERATION, "an offset with no unpack buffer", || {
        gl.tex_sub_image_2d(gl::TEXTURE_2D, 0, 0, 0, SIDE, SIDE, gl::RGBA, gl::UNSIGNED_BYTE, PixelUnpack::Offset(offset));
    });
    glue_refuses(gl, refusals, gl::INVALID_OPERATION, "an image offset with no unpack buffer", || {
        gl.tex_sub_image_3d(gl::TEXTURE_2D_ARRAY, 0, 0, 0, 0, SIDE, SIDE, 1, gl::RGBA, gl::UNSIGNED_BYTE, PixelUnpack::Offset(offset));
    });
    glue_refuses(gl, refusals, gl::INVALID_OPERATION, "a compressed offset with no unpack buffer", || {
        gl.compressed_tex_sub_image_2d(gl::TEXTURE_2D, 0, 0, 0, SIDE, SIDE, gl::COMPRESSED_RGBA8_ETC2_EAC, compressed);
    });
    glue_refuses(gl, refusals, gl::INVALID_OPERATION, "a compressed image offset with no unpack buffer", || {
        gl.compressed_tex_sub_image_3d(gl::TEXTURE_2D_ARRAY, 0, 0, 0, 0, SIDE, SIDE, 1, gl::COMPRESSED_RGBA8_ETC2_EAC, compressed);
    });
    let mut buffers = [0_u32; 2];
    gl.gen_buffers(&mut buffers);
    gl.bind_buffer(gl::PIXEL_UNPACK_BUFFER, buffers[0]);
    // As long as the image read from its start.
    gl.buffer_data(gl::PIXEL_UNPACK_BUFFER, 64, None, gl::STREAM_READ);
    let bytes = unpack(16);
    glue_refuses(gl, refusals, gl::INVALID_OPERATION, "bytes with an unpack buffer bound", || two(&whole));
    glue_refuses(gl, refusals, gl::INVALID_OPERATION, "image bytes with an unpack buffer bound", || three(&unpack(128)));
    glue_refuses(gl, refusals, gl::INVALID_OPERATION, "compressed bytes with an unpack buffer bound", || {
        gl.compressed_tex_sub_image_2d(gl::TEXTURE_2D, 0, 0, 0, SIDE, SIDE, gl::COMPRESSED_RGBA8_ETC2_EAC, CompressedPixelUnpack::Bytes(&bytes));
    });
    glue_refuses(gl, refusals, gl::INVALID_OPERATION, "compressed image bytes with an unpack buffer bound", || {
        gl.compressed_tex_sub_image_3d(gl::TEXTURE_2D_ARRAY, 0, 0, 0, 0, SIDE, SIDE, 1, gl::COMPRESSED_RGBA8_ETC2_EAC, CompressedPixelUnpack::Bytes(&bytes));
    });
    glue_passes(gl, refusals, "an offset into the unpack buffer bound", || {
        gl.tex_sub_image_2d(gl::TEXTURE_2D, 0, 0, 0, SIDE, SIDE, gl::RGBA, gl::UNSIGNED_BYTE, PixelUnpack::Offset(0));
    });
    gl.bind_buffer(gl::PIXEL_UNPACK_BUFFER, 0);
    // Reads back: the same rules for the pack state and buffer.
    let mut framebuffers = [0_u32];
    gl.gen_framebuffers(&mut framebuffers);
    gl.bind_framebuffer(gl::FRAMEBUFFER, framebuffers[0]);
    gl.framebuffer_texture_2d(gl::FRAMEBUFFER, gl::COLOR_ATTACHMENT0, gl::TEXTURE_2D, textures[0], 0);
    let read = |bytes: &mut [u8]| gl.read_pixels(0, 0, SIDE, SIDE, gl::RGBA, gl::UNSIGNED_BYTE, PixelPack::Bytes(bytes));
    glue_refuses(gl, refusals, gl::INVALID_VALUE, "a read one byte short", || read(&mut unpack(63)));
    // The bytes a read must not reach: 16 after the 64 it is given.
    let mut kept = [LEFT_WORD.to_ne_bytes()[0]; 80];
    glue_passes(gl, refusals, "a read exactly as long", || read(&mut kept[..64]));
    assert!(kept[64..].iter().all(|&byte| byte == LEFT_WORD.to_ne_bytes()[0]), "a read wrote past its bytes");
    // Rows of 8 pixels (the last 3 rows of 32 bytes in), a row skipped (16 bytes), a pixel skipped (4 bytes).
    let stores: [(u32, i32, usize, usize); 3] = [(gl::PACK_ROW_LENGTH, 8, 111, 112), (gl::PACK_SKIP_ROWS, 1, 79, 80), (gl::PACK_SKIP_PIXELS, 1, 67, 68)];
    assert_eq!(stores.iter().map(|(name, ..)| *name).collect::<std::collections::BTreeSet<_>>().len(), 3, "each pack store value once");
    for (name, value, short, needed) in stores {
        gl.pixel_storei(name, value);
        glue_refuses(gl, refusals, gl::INVALID_VALUE, &format!("a read short of the store value {name:#x}"), || read(&mut unpack(short)));
        glue_passes(gl, refusals, &format!("a read as long as the store value {name:#x} asks"), || read(&mut unpack(needed)));
        gl.pixel_storei(name, 0);
    }
    // Rows of 3 pixels aligned to 8 bytes: 16 bytes apart, the last 12 long.
    gl.pixel_storei(gl::PACK_ALIGNMENT, 8);
    glue_refuses(gl, refusals, gl::INVALID_VALUE, "a read short of the pack alignment", || {
        gl.read_pixels(0, 0, 3, 2, gl::RGBA, gl::UNSIGNED_BYTE, PixelPack::Bytes(&mut unpack(27)));
    });
    glue_passes(gl, refusals, "a read as long as the pack alignment asks", || {
        gl.read_pixels(0, 0, 3, 2, gl::RGBA, gl::UNSIGNED_BYTE, PixelPack::Bytes(&mut unpack(28)));
    });
    gl.pixel_storei(gl::PACK_ALIGNMENT, 4);
    glue_refuses(gl, refusals, gl::INVALID_ENUM, "a read of a type the implementation does not know", || {
        gl.read_pixels(0, 0, SIDE, SIDE, gl::RGBA, NO_VALUE, PixelPack::Bytes(&mut unpack(IMAGE)));
    });
    glue_refuses(gl, refusals, gl::INVALID_OPERATION, "a read offset with no pack buffer", || {
        gl.read_pixels(0, 0, SIDE, SIDE, gl::RGBA, gl::UNSIGNED_BYTE, PixelPack::Offset(offset));
    });
    gl.bind_buffer(gl::PIXEL_PACK_BUFFER, buffers[1]);
    gl.buffer_data(gl::PIXEL_PACK_BUFFER, 64, None, gl::STREAM_READ);
    glue_refuses(gl, refusals, gl::INVALID_OPERATION, "read bytes with a pack buffer bound", || read(&mut unpack(64)));
    glue_passes(gl, refusals, "a read into the pack buffer bound", || {
        gl.read_pixels(0, 0, SIDE, SIDE, gl::RGBA, gl::UNSIGNED_BYTE, PixelPack::Offset(0));
    });
    gl.bind_buffer(gl::PIXEL_PACK_BUFFER, 0);
}

/// Vertex data comes only from buffers: an offset with no array or element array buffer bound is refused, and so is
/// every draw while an enabled attribute has no buffer (its offset would be read as an address).
pub fn refuses_vertex_reads_without_a_buffer<E: Egl, G: OnEgl<E>>(folder: Option<&Path>, counts: &Counts<E, G>) {
    let made = make::<E, G>(folder, &CONTEXT_ES3);
    refuses_vertex_reads_without_a_buffer_on(&made.gl, Some(counts.gl));
}

/// `refuses_vertex_reads_without_a_buffer` on a context made by any means.
pub fn refuses_vertex_reads_without_a_buffer_on<G: OpenGlEs>(gl: &G, refusals: Refusals<G>) {
    let mut most = [0_i32];
    gl.get_integerv(gl::MAX_VERTEX_ATTRIBS, &mut most);
    // The last attribute, so that a check of fewer attributes than the context has shows.
    let last = u32::try_from(most[0] - 1).expect("at least one vertex attribute");
    gl.bind_buffer(gl::ARRAY_BUFFER, 0);
    glue_refuses(gl, refusals, gl::INVALID_OPERATION, "a vertex offset with no array buffer", || gl.vertex_attrib_pointer(last, 2, gl::FLOAT, false, 0, 0));
    glue_refuses(gl, refusals, gl::INVALID_OPERATION, "an integer vertex offset with no array buffer", || gl.vertex_attrib_i_pointer(last, 2, gl::INT, 0, 0));
    let mut buffers = [0_u32; 2];
    gl.gen_buffers(&mut buffers);
    gl.bind_buffer(gl::ARRAY_BUFFER, buffers[0]);
    gl.buffer_data(gl::ARRAY_BUFFER, 64, None, gl::STATIC_DRAW);
    glue_passes(gl, refusals, "a vertex offset into the array buffer", || gl.vertex_attrib_pointer(last, 2, gl::FLOAT, false, 0, 0x7000_0000));
    gl.enable_vertex_attrib_array(last);
    gl.bind_buffer(gl::ELEMENT_ARRAY_BUFFER, buffers[1]);
    gl.buffer_data(gl::ELEMENT_ARRAY_BUFFER, 64, None, gl::STATIC_DRAW);
    // Deleting the bound buffer leaves the attribute reading client memory at its offset.
    gl.delete_buffers(&buffers[..1]);
    glue_refuses(gl, refusals, gl::INVALID_OPERATION, "a draw whose enabled attribute lost its buffer", || gl.draw_arrays(gl::TRIANGLES, 0, 3));
    glue_refuses(gl, refusals, gl::INVALID_OPERATION, "an instanced draw whose enabled attribute lost its buffer", || {
        gl.draw_arrays_instanced(gl::TRIANGLES, 0, 3, 2);
    });
    glue_refuses(gl, refusals, gl::INVALID_OPERATION, "an indexed draw whose enabled attribute lost its buffer", || {
        gl.draw_elements_instanced(gl::TRIANGLES, 3, gl::UNSIGNED_SHORT, 0, 1);
    });
    gl.disable_vertex_attrib_array(last);
    gl.bind_buffer(gl::ELEMENT_ARRAY_BUFFER, 0);
    glue_refuses(gl, refusals, gl::INVALID_OPERATION, "indices with no element array buffer", || {
        gl.draw_elements_instanced(gl::TRIANGLES, 3, gl::UNSIGNED_SHORT, 0x7000_0000, 1);
    });
}

/// A fragment shader with one uniform of every type a `uniform*v` call sets, each used.
const EVERY_UNIFORM: &str = "#version 300 es
precision highp float;
precision highp int;
uniform float f1; uniform vec2 f2; uniform vec3 f3; uniform vec4 f4;
uniform int i1; uniform ivec2 i2; uniform ivec3 i3; uniform ivec4 i4;
uniform uint u1; uniform uvec2 u2; uniform uvec3 u3; uniform uvec4 u4;
uniform mat2 m2; uniform mat2x3 m23; uniform mat2x4 m24; uniform mat3 m3; uniform mat3x2 m32; uniform mat3x4 m34;
uniform mat4 m4; uniform mat4x2 m42; uniform mat4x3 m43;
out vec4 drawn;
void main() {
    float sum = f1 + f2.x + f3.x + f4.x + float(i1 + i2.x + i3.x + i4.x) + float(u1 + u2.x + u3.x + u4.x);
    sum += m2[0][0] + m23[0][0] + m24[0][0] + m3[0][0] + m32[0][0] + m34[0][0] + m4[0][0] + m42[0][0] + m43[0][0];
    drawn = vec4(sum);
}
";

/// The names of the uniforms a GLSL source declares (each `uniform <type> <name>`), sorted.
fn declared_uniforms(source: &str) -> Vec<String> {
    let mut names: Vec<String> = source.split(';').filter_map(|part| part.trim().strip_prefix("uniform ")?.split_whitespace().last().map(str::to_string)).collect();
    names.sort();
    names
}

/// The trait's methods whose name starts with `prefix` and that take a slice of names, read from the interface file's
/// own text, in its order.
fn name_slice_methods(prefix: &str) -> Vec<&'static str> {
    include_str!("../interface.rs")
        .lines()
        .filter_map(|line| {
            let (name, rest) = line.strip_prefix("    fn ")?.split_once('(')?;
            (name.starts_with(prefix) && rest.contains("[u32]")).then_some(name)
        })
        .collect()
}

/// Every `uniform*v` call's count is its slice's length over the values of one element: exact lengths pass (one
/// element of a uniform that is not an array; a count of more would be the library's error), a length that does not
/// divide is refused.
pub fn counts_are_the_slices<E: Egl, G: OnEgl<E>>(folder: Option<&Path>, counts: &Counts<E, G>) {
    let made = make::<E, G>(folder, &CONTEXT_ES3);
    counts_are_the_slices_on(&made.gl, Some(counts.gl));
}

/// `counts_are_the_slices` on a context made by any means.
pub fn counts_are_the_slices_on<G: OpenGlEs>(gl: &G, refusals: Refusals<G>) {
    let vertex = compiled(gl, gl::VERTEX_SHADER, "#version 300 es\nvoid main() { gl_Position = vec4(0.0); }\n");
    let fragment = compiled(gl, gl::FRAGMENT_SHADER, EVERY_UNIFORM);
    let program = gl.create_program();
    gl.attach_shader(program, vertex);
    gl.attach_shader(program, fragment);
    gl.link_program(program);
    gl.use_program(program);
    let at = |name: &core::ffi::CStr| {
        let location = gl.get_uniform_location(program, name);
        assert!(location >= 0, "{name:?} is active");
        location
    };
    type Floats<G> = fn(&G, i32, &[f32]);
    type Matrices<G> = fn(&G, i32, bool, &[f32]);
    // Each uniform with the length of one element, taken, and the lengths either side of it that do not divide,
    // refused (a single value has none: every length divides).
    let mut tried = Vec::new();
    let floats: [(&core::ffi::CStr, usize, &[usize], Floats<G>); 4] =
        [(c"f1", 1, &[], G::uniform1fv), (c"f2", 2, &[1, 3], G::uniform2fv), (c"f3", 3, &[2, 4], G::uniform3fv), (c"f4", 4, &[3, 5], G::uniform4fv)];
    for (name, element, refused, call) in floats {
        tried.push(name);
        let location = at(name);
        glue_passes(gl, refusals, &format!("{name:?} given one element"), || call(gl, location, &vec![0.0; element]));
        for &length in refused {
            glue_refuses(gl, refusals, gl::INVALID_VALUE, &format!("{name:?} given {length} values"), || call(gl, location, &vec![0.0; length]));
        }
    }
    let integers: [(&core::ffi::CStr, usize, &[usize], fn(&G, i32, &[i32])); 4] =
        [(c"i1", 1, &[], G::uniform1iv), (c"i2", 2, &[1, 3], G::uniform2iv), (c"i3", 3, &[2, 4], G::uniform3iv), (c"i4", 4, &[3, 5], G::uniform4iv)];
    for (name, element, refused, call) in integers {
        tried.push(name);
        let location = at(name);
        glue_passes(gl, refusals, &format!("{name:?} given one element"), || call(gl, location, &vec![0; element]));
        for &length in refused {
            glue_refuses(gl, refusals, gl::INVALID_VALUE, &format!("{name:?} given {length} values"), || call(gl, location, &vec![0; length]));
        }
    }
    let words: [(&core::ffi::CStr, usize, &[usize], fn(&G, i32, &[u32])); 4] =
        [(c"u1", 1, &[], G::uniform1uiv), (c"u2", 2, &[1, 3], G::uniform2uiv), (c"u3", 3, &[2, 4], G::uniform3uiv), (c"u4", 4, &[3, 5], G::uniform4uiv)];
    for (name, element, refused, call) in words {
        tried.push(name);
        let location = at(name);
        glue_passes(gl, refusals, &format!("{name:?} given one element"), || call(gl, location, &vec![0; element]));
        for &length in refused {
            glue_refuses(gl, refusals, gl::INVALID_VALUE, &format!("{name:?} given {length} values"), || call(gl, location, &vec![0; length]));
        }
    }
    let matrices: [(&core::ffi::CStr, usize, [usize; 2], Matrices<G>); 9] = [
        (c"m2", 4, [3, 5], G::uniform_matrix2fv),
        (c"m23", 6, [5, 7], G::uniform_matrix2x3fv),
        (c"m24", 8, [7, 9], G::uniform_matrix2x4fv),
        (c"m3", 9, [8, 10], G::uniform_matrix3fv),
        (c"m32", 6, [5, 7], G::uniform_matrix3x2fv),
        (c"m34", 12, [11, 13], G::uniform_matrix3x4fv),
        (c"m4", 16, [15, 17], G::uniform_matrix4fv),
        (c"m42", 8, [7, 9], G::uniform_matrix4x2fv),
        (c"m43", 12, [11, 13], G::uniform_matrix4x3fv),
    ];
    for (name, element, refused, call) in matrices {
        tried.push(name);
        let location = at(name);
        glue_passes(gl, refusals, &format!("{name:?} given one element"), || call(gl, location, false, &vec![0.0; element]));
        for length in refused {
            glue_refuses(gl, refusals, gl::INVALID_VALUE, &format!("{name:?} given {length} values"), || call(gl, location, false, &vec![0.0; length]));
        }
    }
    let mut tried: Vec<String> = tried.iter().map(|name| name.to_string_lossy().into_owned()).collect();
    tried.sort();
    assert_eq!(tried, declared_uniforms(EVERY_UNIFORM), "every uniform of the program tried, each once");
}

/// Calls that write a count of values write only as many as the slice holds: each is given an empty or short part of
/// a longer allocation, and what follows it must be left as it was. Calls that read a count read only as many: the
/// value after the part given is one the library would refuse, or an object the call would delete.
pub fn counts_reach_only_the_slices<E: Egl, G: OnEgl<E>>(folder: Option<&Path>, counts: &Counts<E, G>) {
    let made = make::<E, G>(folder, &CONTEXT_ES3);
    counts_reach_only_the_slices_on(&made.gl, Some(counts.gl));
}

/// `counts_reach_only_the_slices` on a context made by any means.
pub fn counts_reach_only_the_slices_on<G: OpenGlEs>(gl: &G, refusals: Refusals<G>) {
    type Names<G> = fn(&G, &mut [u32]);
    let makers: [(&str, Names<G>); 7] = [
        ("gen_buffers", G::gen_buffers),
        ("gen_framebuffers", G::gen_framebuffers),
        ("gen_queries", G::gen_queries),
        ("gen_renderbuffers", G::gen_renderbuffers),
        ("gen_samplers", G::gen_samplers),
        ("gen_textures", G::gen_textures),
        ("gen_vertex_arrays", G::gen_vertex_arrays),
    ];
    assert_eq!(makers.iter().map(|(what, _)| *what).collect::<Vec<_>>(), name_slice_methods("gen_"), "every maker of names, each once");
    for (what, call) in makers {
        let mut names = heap(&[LEFT_WORD; 2]);
        glue_passes(gl, refusals, what, || call(gl, &mut names[..1]));
        assert_ne!(names[0], LEFT_WORD, "{what} wrote its one name");
        assert_eq!(names[1], LEFT_WORD, "{what} wrote past its slice");
    }
    // Info logs: a shader that does not compile, and a program that does not link, each have a long one.
    let shader = gl.create_shader(gl::FRAGMENT_SHADER);
    gl.shader_source(shader, &[b"not a shader".as_slice()]);
    gl.compile_shader(shader);
    let program = gl.create_program();
    gl.attach_shader(program, shader);
    gl.link_program(program);
    let mut log = heap(&[LEFT_WORD.to_ne_bytes()[0]; 64]);
    glue_passes(gl, refusals, "get_shader_info_log", || {
        let _ = gl.get_shader_info_log(shader, &mut log[..PIXEL]);
    });
    assert!(log[PIXEL..].iter().all(|&byte| byte == LEFT_WORD.to_ne_bytes()[0]), "get_shader_info_log wrote past its slice");
    glue_passes(gl, refusals, "get_program_info_log", || {
        let _ = gl.get_program_info_log(program, &mut log[..PIXEL]);
    });
    assert!(log[PIXEL..].iter().all(|&byte| byte == LEFT_WORD.to_ne_bytes()[0]), "get_program_info_log wrote past its slice");
    let mut values = heap(&[LEFT; 4]);
    glue_passes(gl, refusals, "get_internalformativ", || gl.get_internalformativ(gl::RENDERBUFFER, gl::RGBA8, gl::SAMPLES, &mut values[..0]));
    assert!(values.iter().all(|&value| value == LEFT), "get_internalformativ wrote past its slice");
    let fence = gl.fence_sync(gl::SYNC_GPU_COMMANDS_COMPLETE, 0).expect("a fence");
    glue_passes(gl, refusals, "get_synciv", || {
        let _ = gl.get_synciv(&fence, gl::SYNC_STATUS, &mut values[..0]);
    });
    assert!(values.iter().all(|&value| value == LEFT), "get_synciv wrote past its slice");
    gl.delete_sync(&fence);
    // Deletions: the second object is bound, and only the first is given.
    type Bind<G> = fn(&G, u32);
    type Delete<G> = fn(&G, &[u32]);
    let objects: [(&str, Names<G>, Bind<G>, u32, Delete<G>); 6] = [
        ("delete_buffers", G::gen_buffers, |gl, name| gl.bind_buffer(gl::ARRAY_BUFFER, name), gl::ARRAY_BUFFER_BINDING, G::delete_buffers),
        ("delete_textures", G::gen_textures, |gl, name| gl.bind_texture(gl::TEXTURE_2D, name), gl::TEXTURE_BINDING_2D, G::delete_textures),
        ("delete_framebuffers", G::gen_framebuffers, |gl, name| gl.bind_framebuffer(gl::FRAMEBUFFER, name), gl::FRAMEBUFFER_BINDING, G::delete_framebuffers),
        ("delete_renderbuffers", G::gen_renderbuffers, |gl, name| gl.bind_renderbuffer(gl::RENDERBUFFER, name), gl::RENDERBUFFER_BINDING, G::delete_renderbuffers),
        ("delete_samplers", G::gen_samplers, |gl, name| gl.bind_sampler(0, name), gl::SAMPLER_BINDING, G::delete_samplers),
        ("delete_vertex_arrays", G::gen_vertex_arrays, |gl, name| gl.bind_vertex_array(name), gl::VERTEX_ARRAY_BINDING, G::delete_vertex_arrays),
    ];
    let mut deleters: Vec<&str> = objects.iter().map(|(what, ..)| *what).chain(["delete_queries"]).collect();
    deleters.sort_unstable();
    assert_eq!(deleters, name_slice_methods("delete_"), "every deleter of names, each once (queries below)");
    for (what, make_names, bind, binding, delete) in objects {
        let mut names = vec![0_u32; 2];
        make_names(gl, &mut names);
        bind(gl, names[1]);
        glue_passes(gl, refusals, what, || delete(gl, &names[..1]));
        let mut bound = [0_i32];
        gl.get_integerv(binding, &mut bound);
        assert_eq!(bound[0].cast_unsigned(), names[1], "{what} deleted past its slice");
        bind(gl, 0);
        delete(gl, &names[1..]);
    }
    let mut queries = vec![0_u32; 2];
    gl.gen_queries(&mut queries);
    gl.begin_query(gl::ANY_SAMPLES_PASSED, queries[1]);
    glue_passes(gl, refusals, "delete_queries", || gl.delete_queries(&queries[..1]));
    glue_passes(gl, refusals, "the query not given still ends", || gl.end_query(gl::ANY_SAMPLES_PASSED));
    // Lists of values: the one after the part given is a value the library refuses.
    let mut textures = [0_u32];
    gl.gen_textures(&mut textures);
    gl.bind_texture(gl::TEXTURE_2D, textures[0]);
    gl.tex_storage_2d(gl::TEXTURE_2D, 1, gl::RGBA8, SIDE, SIDE);
    let mut framebuffers = [0_u32];
    gl.gen_framebuffers(&mut framebuffers);
    gl.bind_framebuffer(gl::FRAMEBUFFER, framebuffers[0]);
    gl.framebuffer_texture_2d(gl::FRAMEBUFFER, gl::COLOR_ATTACHMENT0, gl::TEXTURE_2D, textures[0], 0);
    // Names of outputs to capture: only the one given.
    let captured = compiled(gl, gl::VERTEX_SHADER, "#version 300 es\nout float captured;\nvoid main() { captured = 1.0; gl_Position = vec4(0.0); }\n");
    let coloured = compiled(gl, gl::FRAGMENT_SHADER, "#version 300 es\nprecision mediump float;\nout vec4 drawn;\nvoid main() { drawn = vec4(1.0); }\n");
    let capturing = gl.create_program();
    gl.attach_shader(capturing, captured);
    gl.attach_shader(capturing, coloured);
    glue_passes(gl, refusals, "transform_feedback_varyings", || gl.transform_feedback_varyings(capturing, &[c"captured"], gl::INTERLEAVED_ATTRIBS));
    gl.link_program(capturing);
    let mut linked = [0_i32];
    gl.get_programiv(capturing, gl::LINK_STATUS, &mut linked);
    assert_eq!(linked[0], 1, "transform_feedback_varyings read past its names");
    let attachments = heap(&[gl::COLOR_ATTACHMENT0, NO_VALUE]);
    glue_passes(gl, refusals, "draw_buffers", || gl.draw_buffers(&attachments[..1]));
    glue_passes(gl, refusals, "invalidate_framebuffer", || gl.invalidate_framebuffer(gl::FRAMEBUFFER, &attachments[..1]));
}

/// Calls whose output the glue takes into room of its own copy out only as many values as the caller's slice holds,
/// and calls whose input it copies into room of its own read only that: a clear given one channel clears with that
/// channel and zeros, never with the values after it in the caller's memory.
pub fn rooms_keep_calls_inside<E: Egl, G: OnEgl<E>>(folder: Option<&Path>, counts: &Counts<E, G>) {
    let made = make::<E, G>(folder, &CONTEXT_ES3);
    rooms_keep_calls_inside_on(&made.gl, Some(counts.gl));
}

/// `rooms_keep_calls_inside` on a context made by any means.
pub fn rooms_keep_calls_inside_on<G: OpenGlEs>(gl: &G, refusals: Refusals<G>) {
    let mut integers = vec![LEFT; 8];
    glue_passes(gl, refusals, "get_integerv into nothing", || gl.get_integerv(gl::VIEWPORT, &mut integers[..0]));
    assert!(integers.iter().all(|&value| value == LEFT), "get_integerv wrote past its slice");
    glue_passes(gl, refusals, "get_integerv into one", || gl.get_integerv(gl::VIEWPORT, &mut integers[..1]));
    assert_eq!(integers[0], 0, "the viewport's x");
    assert!(integers[1..].iter().all(|&value| value == LEFT), "get_integerv wrote past its slice");
    let mut floats = vec![-1.0_f32; 8];
    glue_passes(gl, refusals, "get_floatv", || gl.get_floatv(gl::VIEWPORT, &mut floats[..0]));
    assert_eq!(floats, [-1.0; 8], "get_floatv wrote past its slice");
    let mut wide = vec![i64::from(LEFT); 8];
    glue_passes(gl, refusals, "get_integer64v", || gl.get_integer64v(gl::VIEWPORT, &mut wide[..0]));
    assert!(wide.iter().all(|&value| value == i64::from(LEFT)), "get_integer64v wrote past its slice");
    // The colour write mask is four trues.
    let mut flags = vec![false; 8];
    glue_passes(gl, refusals, "get_booleanv", || gl.get_booleanv(gl::COLOR_WRITEMASK, &mut flags[..0]));
    assert!(flags.iter().all(|&flag| !flag), "get_booleanv wrote past its slice");
    for name in [gl::COMPRESSED_TEXTURE_FORMATS, gl::PROGRAM_BINARY_FORMATS, gl::SHADER_BINARY_FORMATS] {
        glue_refuses(gl, refusals, gl::INVALID_ENUM, &format!("get_integerv of the list {name:#x}"), || gl.get_integerv(name, &mut integers));
        glue_refuses(gl, refusals, gl::INVALID_ENUM, &format!("get_floatv of the list {name:#x}"), || gl.get_floatv(name, &mut floats));
        glue_refuses(gl, refusals, gl::INVALID_ENUM, &format!("get_integer64v of the list {name:#x}"), || gl.get_integer64v(name, &mut wide));
        glue_refuses(gl, refusals, gl::INVALID_ENUM, &format!("get_booleanv of the list {name:#x}"), || gl.get_booleanv(name, &mut flags));
    }
    integers.fill(LEFT);
    glue_passes(gl, refusals, "get_vertex_attribiv", || gl.get_vertex_attribiv(0, gl::CURRENT_VERTEX_ATTRIB, &mut integers[..0]));
    let program = gl.create_program();
    glue_passes(gl, refusals, "get_programiv", || gl.get_programiv(program, gl::LINK_STATUS, &mut integers[..0]));
    let shader = gl.create_shader(gl::VERTEX_SHADER);
    glue_passes(gl, refusals, "get_shaderiv", || gl.get_shaderiv(shader, gl::SHADER_TYPE, &mut integers[..0]));
    assert!(integers.iter().all(|&value| value == LEFT), "a get wrote past its slice");
    let mut queries = [0_u32];
    gl.gen_queries(&mut queries);
    gl.begin_query(gl::ANY_SAMPLES_PASSED, queries[0]);
    if gl.get_queryiv_ext(gl::ANY_SAMPLES_PASSED, gl::CURRENT_QUERY, &mut integers[..0]).is_some() {
        assert_eq!(gl.get_error(), gl::NO_ERROR);
    }
    gl.end_query(gl::ANY_SAMPLES_PASSED);
    gl.finish();
    let mut words = heap(&[LEFT_WORD; 8]);
    glue_passes(gl, refusals, "get_query_objectuiv", || gl.get_query_objectuiv(queries[0], gl::QUERY_RESULT_AVAILABLE, &mut words[..0]));
    assert!(words.iter().all(|&value| value == LEFT_WORD), "get_query_objectuiv wrote past its slice");
    let mut results = heap(&[u64::from(LEFT_WORD); 8]);
    let _ = gl.get_query_objectui64v_ext(queries[0], gl::QUERY_RESULT, &mut results[..0]);
    let _ = drained(|| gl.get_error());
    assert!(results.iter().all(|&value| value == u64::from(LEFT_WORD)), "get_query_objectui64v_ext wrote past its slice");
    assert!(integers.iter().all(|&value| value == LEFT), "get_queryiv_ext wrote past its slice");
    // Clears: one channel given, followed in memory by values the clear must not read.
    let mut textures = [0_u32; 3];
    gl.gen_textures(&mut textures);
    let mut framebuffers = [0_u32];
    gl.gen_framebuffers(&mut framebuffers);
    gl.bind_framebuffer(gl::FRAMEBUFFER, framebuffers[0]);
    for (texture, format) in textures.iter().zip([gl::RGBA8, gl::RGBA32I, gl::RGBA32UI]) {
        gl.bind_texture(gl::TEXTURE_2D, *texture);
        gl.tex_storage_2d(gl::TEXTURE_2D, 1, format, SIDE, SIDE);
    }
    gl.framebuffer_texture_2d(gl::FRAMEBUFFER, gl::COLOR_ATTACHMENT0, gl::TEXTURE_2D, textures[0], 0);
    let colour = heap(&[GIVEN, BEYOND, BEYOND, BEYOND]);
    glue_passes(gl, refusals, "clear_bufferfv given one channel", || gl.clear_bufferfv(gl::COLOR, 0, &colour[..1]));
    let mut pixel = vec![0_u8; PIXEL];
    gl.read_pixels(0, 0, 1, 1, gl::RGBA, gl::UNSIGNED_BYTE, PixelPack::Bytes(&mut pixel));
    // 0.25 of 255 is 63.75, which a conversion may round either way.
    assert!(matches!(pixel[..], [63 | 64, 0, 0, 0]), "clear_bufferfv read past its one channel: {pixel:?}");
    glue_passes(gl, refusals, "clear_bufferfv given exactly one channel", || gl.clear_bufferfv(gl::COLOR, 0, &heap(&[GIVEN])));
    let mut channels = vec![0_u8; PIXEL * PIXEL];
    gl.framebuffer_texture_2d(gl::FRAMEBUFFER, gl::COLOR_ATTACHMENT0, gl::TEXTURE_2D, textures[1], 0);
    let signed = heap(&[GIVEN_INTEGER, LEFT, LEFT, LEFT]);
    glue_passes(gl, refusals, "clear_bufferiv given one channel", || gl.clear_bufferiv(gl::COLOR, 0, &signed[..1]));
    gl.read_pixels(0, 0, 1, 1, gl::RGBA_INTEGER, gl::INT, PixelPack::Bytes(&mut channels));
    let read: Vec<i32> = channels.as_chunks::<4>().0.iter().map(|bytes| i32::from_ne_bytes(*bytes)).collect();
    assert_eq!(read, [GIVEN_INTEGER, 0, 0, 0], "clear_bufferiv read past its one channel");
    glue_passes(gl, refusals, "clear_bufferiv given exactly one channel", || gl.clear_bufferiv(gl::COLOR, 0, &heap(&[GIVEN_INTEGER])));
    gl.framebuffer_texture_2d(gl::FRAMEBUFFER, gl::COLOR_ATTACHMENT0, gl::TEXTURE_2D, textures[2], 0);
    let unsigned = heap(&[GIVEN_INTEGER.cast_unsigned(), LEFT_WORD, LEFT_WORD, LEFT_WORD]);
    glue_passes(gl, refusals, "clear_bufferuiv given one channel", || gl.clear_bufferuiv(gl::COLOR, 0, &unsigned[..1]));
    gl.read_pixels(0, 0, 1, 1, gl::RGBA_INTEGER, gl::UNSIGNED_INT, PixelPack::Bytes(&mut channels));
    let read: Vec<u32> = channels.as_chunks::<4>().0.iter().map(|bytes| u32::from_ne_bytes(*bytes)).collect();
    assert_eq!(read, [GIVEN_INTEGER.cast_unsigned(), 0, 0, 0], "clear_bufferuiv read past its one channel");
    glue_passes(gl, refusals, "clear_bufferuiv given exactly one channel", || gl.clear_bufferuiv(gl::COLOR, 0, &heap(&[GIVEN_INTEGER.cast_unsigned()])));
    // A buffer's data is read only as far as the bytes given; fewer than the size is refused.
    let mut buffers = [0_u32];
    gl.gen_buffers(&mut buffers);
    gl.bind_buffer(gl::ARRAY_BUFFER, buffers[0]);
    let data = heap(&[1_u8; 64]);
    glue_refuses(gl, refusals, gl::INVALID_VALUE, "fewer bytes than the size", || gl.buffer_data(gl::ARRAY_BUFFER, 64, Some(&data[..8]), gl::STATIC_DRAW));
    glue_passes(gl, refusals, "as many bytes as the size", || gl.buffer_data(gl::ARRAY_BUFFER, 8, Some(&data[..8]), gl::STATIC_DRAW));
    let mut past = vec![0_u8; 64];
    assert!(!gl.map_buffer_range_read(gl::ARRAY_BUFFER, 0, &mut past), "a read past the buffer's end");
    assert_eq!(gl.get_error(), gl::INVALID_VALUE);
}

/// A fence is used only by the context that made it, and only until it is deleted: each is refused by the
/// implementation itself, also while this context holds a live fence another context's would be mistaken for.
pub fn fences_are_the_contexts_own<E: Egl, G: OnEgl<E>>(folder: Option<&Path>, counts: &Counts<E, G>) {
    let made = make::<E, G>(folder, &CONTEXT_ES3);
    let other = make::<E, G>(folder, &CONTEXT_ES3);
    fences_are_the_contexts_own_on(&made.gl, &other.gl, Some(counts.gl));
}

/// `fences_are_the_contexts_own` on two contexts made by any means.
pub fn fences_are_the_contexts_own_on<G: OpenGlEs>(gl: &G, other: &G, refusals: Refusals<G>) {
    let live = gl.fence_sync(gl::SYNC_GPU_COMMANDS_COMPLETE, 0).expect("a fence");
    let deleted = gl.fence_sync(gl::SYNC_GPU_COMMANDS_COMPLETE, 0).expect("a second fence");
    glue_passes(gl, refusals, "a fence deleted", || gl.delete_sync(&deleted));
    let mut status = vec![0_i32; 1];
    glue_refuses(gl, refusals, gl::INVALID_VALUE, "get_synciv of a deleted fence", || {
        let _ = gl.get_synciv(&deleted, gl::SYNC_STATUS, &mut status);
    });
    glue_refuses(gl, refusals, gl::INVALID_VALUE, "client_wait_sync of a deleted fence", || {
        let _ = gl.client_wait_sync(&deleted, 0, 0);
    });
    glue_refuses(gl, refusals, gl::INVALID_VALUE, "delete_sync of a deleted fence", || gl.delete_sync(&deleted));
    // The other context's first fence: this context's first is live.
    let others = other.fence_sync(gl::SYNC_GPU_COMMANDS_COMPLETE, 0).expect("the other context's fence");
    glue_refuses(gl, refusals, gl::INVALID_VALUE, "get_synciv of another context's fence", || {
        let _ = gl.get_synciv(&others, gl::SYNC_STATUS, &mut status);
    });
    glue_refuses(gl, refusals, gl::INVALID_VALUE, "client_wait_sync of another context's fence", || {
        let _ = gl.client_wait_sync(&others, 0, 0);
    });
    glue_refuses(gl, refusals, gl::INVALID_VALUE, "delete_sync of another context's fence", || gl.delete_sync(&others));
    glue_passes(gl, refusals, "this context's live fence", || {
        let _ = gl.get_synciv(&live, gl::SYNC_STATUS, &mut status);
    });
    other.delete_sync(&others);
    gl.delete_sync(&live);
}

/// EGL's handles are used only with the library that made them and only until destroyed, attribute lists are read only
/// as far as the slice and up to their first key EGL_NONE, and a context's calls after it is destroyed are refused.
pub fn egl_handles_are_the_librarys_own<E: Egl, G: OnEgl<E>>(folder: Option<&Path>, counts: &Counts<E, G>) {
    let made = make::<E, G>(folder, &CONTEXT_ES3);
    let (egl, display) = (&made.egl, &made.display);
    let mut configs = vec![None; 256];
    let list = vec![egl::RED_SIZE];
    egl_refuses(egl, counts, egl::BAD_ATTRIBUTE, "a key with no value", || egl.choose_config(display, &list, &mut configs).is_some());
    let followed = heap(&[egl::RED_SIZE, 8, egl::NONE]);
    egl_refuses(egl, counts, egl::BAD_ATTRIBUTE, "a key whose value lies past the slice", || egl.choose_config(display, &followed[..1], &mut configs).is_some());
    let wanted = vec![egl::SURFACE_TYPE, egl::PBUFFER_BIT, egl::RENDERABLE_TYPE, egl::OPENGL_ES3_BIT, egl::NONE];
    let found = egl.choose_config(display, &wanted, &mut configs).expect("configurations");
    let found = usize::try_from(found).unwrap_or(0);
    // The configurations found are the first `found` written, and the room was not filled (its last is none).
    let written: Vec<bool> = configs.iter().map(Option::is_some).collect();
    assert_eq!(written, (0..configs.len()).map(|at| at < found).collect::<Vec<bool>>(), "only the configurations written are handles");
    assert_eq!(configs.last(), Some(&None), "{found} configurations into room for {}", configs.len());
    let config = configs[0].clone().expect("a configuration");
    // A list with no EGL_NONE, followed in memory by a pair EGL would refuse: it ends at the slice, and makes the
    // surface it names.
    let unended = heap(&[egl::WIDTH, SIDE, egl::HEIGHT, SIDE, egl::WIDTH, -1]);
    let surface = egl.create_pbuffer_surface(display, &config, &unended[..4]).expect("a list ended at the slice");
    assert_eq!((egl.query_surface(display, &surface, egl::WIDTH), egl.query_surface(display, &surface, egl::HEIGHT)), (Some(SIDE), Some(SIDE)));
    // Another library's handles: the same EGL loaded again.
    let second = E::load(folder).expect("EGL loads again");
    let second_display = second.get_display().expect("its display");
    assert!(second.initialize(&second_display).is_some());
    let mut second_configs = vec![None; 1];
    assert_eq!(second.choose_config(&second_display, &wanted, &mut second_configs), Some(1), "one configuration into room for one");
    let second_config = second_configs[0].clone().expect("its configuration");
    let second_context = second.create_context(&second_display, &second_config, None, &CONTEXT_ES3).expect("its context");
    let second_surface = second.create_pbuffer_surface(&second_display, &second_config, &[egl::WIDTH, 1, egl::HEIGHT, 1, egl::NONE]).expect("its surface");
    assert_eq!((second.query_surface(&second_display, &second_surface, egl::WIDTH), second.query_surface(&second_display, &second_surface, egl::HEIGHT)), (Some(1), Some(1)));
    let other = &second_display;
    let refuse = |what: &str, call: &dyn Fn() -> bool| egl_refuses(egl, counts, egl::BAD_DISPLAY, what, call);
    refuse("choose_config on another library's display", &|| egl.choose_config(other, &wanted, &mut vec![None; 1]).is_some());
    refuse("create_context on another library's display", &|| egl.create_context(other, &config, None, &CONTEXT_ES3).is_some());
    refuse("create_pbuffer_surface on another library's display", &|| egl.create_pbuffer_surface(other, &config, &[egl::NONE]).is_some());
    refuse("destroy_context on another library's display", &|| egl.destroy_context(other, &made.context));
    refuse("destroy_surface on another library's display", &|| egl.destroy_surface(other, &surface));
    refuse("get_config_attrib on another library's display", &|| egl.get_config_attrib(other, &config, egl::RED_SIZE).is_some());
    refuse("initialize on another library's display", &|| egl.initialize(other).is_some());
    refuse("make_current on another library's display", &|| egl.make_current(other, None, None, None));
    refuse("query_string on another library's display", &|| egl.query_string(Some(other), egl::VENDOR).is_some());
    refuse("query_surface on another library's display", &|| egl.query_surface(other, &surface, egl::WIDTH).is_some());
    refuse("swap_buffers on another library's display", &|| egl.swap_buffers(other, &surface));
    refuse("swap_interval on another library's display", &|| egl.swap_interval(other, 0));
    let refuse = |error: i32, what: &str, call: &dyn Fn() -> bool| egl_refuses(egl, counts, error, what, call);
    refuse(egl::BAD_CONFIG, "create_context of another library's configuration", &|| egl.create_context(display, &second_config, None, &CONTEXT_ES3).is_some());
    refuse(egl::BAD_CONFIG, "create_pbuffer_surface of another library's configuration", &|| {
        egl.create_pbuffer_surface(display, &second_config, &[egl::NONE]).is_some()
    });
    refuse(egl::BAD_CONFIG, "get_config_attrib of another library's configuration", &|| egl.get_config_attrib(display, &second_config, egl::RED_SIZE).is_some());
    refuse(egl::BAD_CONTEXT, "create_context sharing another library's context", &|| egl.create_context(display, &config, Some(&second_context), &CONTEXT_ES3).is_some());
    refuse(egl::BAD_CONTEXT, "make_current of another library's context", &|| egl.make_current(display, Some(&surface), Some(&surface), Some(&second_context)));
    refuse(egl::BAD_SURFACE, "make_current drawing to another library's surface", &|| egl.make_current(display, Some(&second_surface), Some(&surface), Some(&made.context)));
    refuse(egl::BAD_SURFACE, "make_current reading another library's surface", &|| egl.make_current(display, Some(&surface), Some(&second_surface), Some(&made.context)));
    refuse(egl::BAD_SURFACE, "query_surface of another library's surface", &|| egl.query_surface(display, &second_surface, egl::WIDTH).is_some());
    refuse(egl::BAD_SURFACE, "swap_buffers of another library's surface", &|| egl.swap_buffers(display, &second_surface));
    refuse(egl::BAD_SURFACE, "destroy_surface of another library's surface", &|| egl.destroy_surface(display, &second_surface));
    refuse(egl::BAD_CONTEXT, "destroy_context of another library's context", &|| egl.destroy_context(display, &second_context));
    // A context binds only to live surfaces of its display: each of its draw and read surfaces checked, the other live.
    let read_surface = egl.create_pbuffer_surface(display, &config, &[egl::WIDTH, 2, egl::HEIGHT, 3, egl::NONE]).expect("a surface to read");
    assert_eq!((egl.query_surface(display, &read_surface, egl::WIDTH), egl.query_surface(display, &read_surface, egl::HEIGHT)), (Some(2), Some(3)));
    let binds = |draw: &E::Surface, read: &E::Surface| G::new(egl, display, &made.context, Some(draw), Some(read)).is_some();
    assert!(binds(&surface, &read_surface), "a context of two live surfaces of its display binds");
    assert!(!binds(&surface, &second_surface), "a context reading another library's surface beside a live draw surface binds");
    assert!(!binds(&second_surface, &surface), "a context drawing to another library's surface beside a live read surface binds");
    // The context and the display are checked too, beside live surfaces of the display: another library's context is
    // never handed to this library, nor this context on another library's display.
    assert!(G::new(egl, display, &second_context, Some(&surface), Some(&read_surface)).is_none(), "another library's context beside live surfaces of this display binds");
    assert!(G::new(egl, &second_display, &made.context, Some(&surface), Some(&read_surface)).is_none(), "a context on another library's display binds");
    assert!(egl.destroy_surface(display, &read_surface));
    assert!(!binds(&surface, &read_surface), "a context reading a destroyed surface beside a live draw surface binds");
    assert!(!binds(&read_surface, &surface), "a context drawing to a destroyed surface beside a live read surface binds");
    // Destroyed handles.
    assert!(egl.destroy_surface(display, &surface));
    refuse(egl::BAD_SURFACE, "query_surface of a destroyed surface", &|| egl.query_surface(display, &surface, egl::WIDTH).is_some());
    refuse(egl::BAD_SURFACE, "swap_buffers of a destroyed surface", &|| egl.swap_buffers(display, &surface));
    refuse(egl::BAD_SURFACE, "make_current drawing to a destroyed surface", &|| egl.make_current(display, Some(&surface), None, Some(&made.context)));
    refuse(egl::BAD_SURFACE, "destroy_surface of a destroyed surface", &|| egl.destroy_surface(display, &surface));
    let gl = &made.gl;
    // Destroyed while current on this thread: EGL keeps it until released, the implementation refuses it at once.
    let _ = gl.get_error();
    assert!(egl.destroy_context(display, &made.context));
    glue_refuses(gl, Some(counts.gl), gl::CONTEXT_LOST, "a call after the context current on the thread was destroyed", || gl.flush());
    assert!(egl.make_current(display, None, None, None));
    refuse(egl::BAD_CONTEXT, "destroy_context of a destroyed context", &|| egl.destroy_context(display, &made.context));
    refuse(egl::BAD_CONTEXT, "make_current of a destroyed context", &|| egl.make_current(display, None, None, Some(&made.context)));
    refuse(egl::BAD_CONTEXT, "create_context sharing a destroyed context", &|| egl.create_context(display, &config, Some(&made.context), &CONTEXT_ES3).is_some());
    let _ = gl.get_error();
    glue_refuses(gl, Some(counts.gl), gl::CONTEXT_LOST, "a call after the context was destroyed", || gl.flush());
    assert!(second.make_current(&second_display, None, None, None));
    assert!(second.destroy_surface(&second_display, &second_surface));
    assert!(second.destroy_context(&second_display, &second_context));
}

/// A context asked without robust buffer access gets it: the glue forces it.
pub fn robust_access_is_forced<E: Egl, G: OnEgl<E>>(folder: Option<&Path>) {
    let made = make::<E, G>(folder, &[egl::CONTEXT_MAJOR_VERSION, 3, egl::CONTEXT_OPENGL_ROBUST_ACCESS, egl::FALSE, egl::NONE]);
    let mut robust = [0_i32];
    made.gl.get_integerv(gl::CONTEXT_ROBUST_ACCESS_EXT, &mut robust);
    assert_eq!(robust[0], 1, "the context reads buffers robustly");
    assert_eq!(made.gl.get_error(), gl::NO_ERROR);
}

/// An extension's command answers exactly where the context names one of its extensions: None where it names none,
/// else the command is called.
pub fn extensions_answer_only_when_named<E: Egl, G: OnEgl<E>>(folder: Option<&Path>) {
    let made = make::<E, G>(folder, &CONTEXT_ES3);
    extensions_answer_only_when_named_on(&made.gl);
}

/// `extensions_answer_only_when_named` on a context made by any means.
pub fn extensions_answer_only_when_named_on<G: OpenGlEs>(gl: &G) {
    let named = named_extensions(gl);
    let names_any = |wanted: &[&str]| wanted.iter().any(|name| names(&named, name));
    let unlike = answered_unlike_named(&extension_calls(gl), &names_any);
    assert!(unlike.is_empty(), "commands answered where none of their extensions is named, or silent where one is: {unlike:?}");
    let _ = drained(|| gl.get_error());
}

/// An extension's command called: its name, its extensions, and whether it answered.
type ExtensionCall = (&'static str, &'static [&'static str], bool);

/// The commands of `calls` whose answer is not the one promised: each answers exactly where `named` names one of its
/// extensions.
fn answered_unlike_named(calls: &[ExtensionCall], named: &dyn Fn(&[&str]) -> bool) -> Vec<&'static str> {
    calls.iter().filter(|(_, extensions, answered)| *answered != named(extensions)).map(|(name, _, _)| *name).collect()
}

/// The extension commands of the interface, in its order: each method whose doc says it answers None where the context
/// names none of its extensions, read from interface.rs's own text.
pub fn extension_commands() -> Vec<&'static str> {
    let lines: Vec<&'static str> = include_str!("../interface.rs").lines().collect();
    lines
        .windows(2)
        .filter(|pair| pair[0].contains("; None where the context names none of "))
        .filter_map(|pair| pair[1].trim_start().strip_prefix("fn ")?.split('(').next())
        .collect()
}

/// Whether `refused` is a panic whose message names the command `command` (as `Debug` writes its name).
fn panicked_naming(refused: std::thread::Result<()>, command: &str) -> bool {
    refused.err().and_then(|payload| payload.downcast_ref::<String>().cloned()).is_some_and(|message| message.contains(&format!("{command:?}")))
}

/// The errors `next_error` gives before its first GL_NO_ERROR, read until then: the context left with none pending.
fn drained(mut next_error: impl FnMut() -> u32) -> usize {
    let mut errors = 0;
    while next_error() != gl::NO_ERROR {
        errors += 1;
    }
    errors
}

/// A program drawing in one colour, and a vertex array of one triangle at `at` (x, y of its first corner; the
/// triangle at -1, -1 covers the whole SIDE by SIDE pixel buffer).
fn triangle<G: OpenGlEs>(gl: &G, at: [f32; 2]) -> [u32; 5] {
    let vertex = compiled(gl, gl::VERTEX_SHADER, "#version 300 es\nlayout(location = 0) in vec2 at;\nvoid main() { gl_Position = vec4(at, 0.0, 1.0); }\n");
    let fragment = compiled(gl, gl::FRAGMENT_SHADER, "#version 300 es\nprecision mediump float;\nout vec4 drawn;\nvoid main() { drawn = vec4(1.0); }\n");
    let program = gl.create_program();
    gl.attach_shader(program, vertex);
    gl.attach_shader(program, fragment);
    gl.link_program(program);
    gl.use_program(program);
    let mut arrays = [0_u32];
    gl.gen_vertex_arrays(&mut arrays);
    gl.bind_vertex_array(arrays[0]);
    let mut buffers = [0_u32];
    gl.gen_buffers(&mut buffers);
    gl.bind_buffer(gl::ARRAY_BUFFER, buffers[0]);
    let [x, y] = at;
    let corners: Vec<u8> = [x, y, x + 4.0, y, x, y + 4.0].iter().flat_map(|value| value.to_ne_bytes()).collect();
    gl.buffer_data(gl::ARRAY_BUFFER, i64::try_from(corners.len()).unwrap_or(0), Some(&corners), gl::STATIC_DRAW);
    gl.enable_vertex_attrib_array(0);
    gl.vertex_attrib_pointer(0, 2, gl::FLOAT, false, 0, 0);
    gl.viewport(0, 0, SIDE, SIDE);
    [program, vertex, fragment, arrays[0], buffers[0]]
}

/// A query's result read as soon as the query ended is its result, as OpenGL ES's QUERY_RESULT waits for it: an
/// occlusion query over a triangle drawn on the pixel buffer passed samples, one over a triangle drawn outside it
/// none. Each triangle's buffer holds its three corners, and each object a triangle made is gone once deleted.
pub fn query_results_wait<E: Egl, G: OnEgl<E>>(folder: Option<&Path>) {
    let made = make::<E, G>(folder, &CONTEXT_ES3);
    query_results_wait_on(&made.gl);
}

/// `query_results_wait` on a context made by any means, whose default frame buffer is SIDE by SIDE pixels.
pub fn query_results_wait_on<G: OpenGlEs>(gl: &G) {
    let mut queries = [0_u32; 2];
    gl.gen_queries(&mut queries);
    let mut made = Vec::new();
    // The first triangle covers the pixel buffer's lower left (-1 to 1 on each axis); the second lies right of it.
    let corners: [[f32; 6]; 2] = [[-1.0, -2.0, 3.0, -2.0, -1.0, 2.0], [8.0, 1.5, 12.0, 1.5, 8.0, 5.5]];
    for ((query, at), corners) in queries.iter().zip([[-1.0, -2.0], [8.0, 1.5]]).zip(corners) {
        let objects = triangle(gl, at);
        triangle_made(gl, objects);
        let mut held = [0_u8; 24];
        assert!(gl.map_buffer_range_read(gl::ARRAY_BUFFER, 0, &mut held), "the triangle's buffer is read");
        assert_eq!(held.as_chunks::<4>().0.iter().map(|bytes| f32::from_ne_bytes(*bytes)).collect::<Vec<f32>>(), corners, "the triangle at {at:?}");
        gl.begin_query(gl::ANY_SAMPLES_PASSED, *query);
        gl.draw_arrays(gl::TRIANGLES, 0, 3);
        gl.end_query(gl::ANY_SAMPLES_PASSED);
        made.push(objects);
    }
    let read = |query: u32| {
        let mut result = [LEFT_WORD];
        gl.get_query_objectuiv(query, gl::QUERY_RESULT, &mut result);
        result[0]
    };
    assert_eq!(read(queries[0]), 1, "the triangle on the pixel buffer passed samples");
    assert_eq!(read(queries[1]), 0, "the triangle outside it passed none");
    assert_eq!(gl.get_error(), gl::NO_ERROR);
    gl.delete_queries(&queries);
    gl.use_program(0);
    gl.bind_vertex_array(0);
    for [program, vertex, fragment, array, buffer] in made {
        gl.delete_vertex_arrays(&[array]);
        gl.delete_buffers(&[buffer]);
        gl.delete_program(program);
        gl.delete_shader(vertex);
        gl.delete_shader(fragment);
        triangle_deleted(gl, [program, vertex, fragment, array, buffer]);
    }
}

/// Asserts that each name `triangle` gave is the object it is said to be: a linked program, a vertex and a fragment
/// shader, a vertex array, a buffer of the triangle's 24 bytes; each bound again as `triangle` left it.
fn triangle_made<G: OpenGlEs>(gl: &G, [program, vertex, fragment, array, buffer]: [u32; 5]) {
    let mut answer = [LEFT_WORD.cast_signed()];
    gl.get_programiv(program, gl::LINK_STATUS, &mut answer);
    assert_eq!(answer[0], 1, "the program is linked");
    for (shader, kind) in [(vertex, gl::VERTEX_SHADER), (fragment, gl::FRAGMENT_SHADER)] {
        gl.get_shaderiv(shader, gl::SHADER_TYPE, &mut answer);
        assert_eq!(answer[0].cast_unsigned(), kind, "shader {shader}'s kind");
    }
    gl.bind_vertex_array(array);
    gl.bind_buffer(gl::ARRAY_BUFFER, buffer);
    assert!(gl.map_buffer_range_read(gl::ARRAY_BUFFER, 0, &mut [0_u8; 24]), "the buffer holds the triangle's 24 bytes");
    assert_eq!(gl.get_error(), gl::NO_ERROR, "each name is its object");
}

/// Asserts that each object of a deleted triangle is gone (OpenGL ES 3.0 §2.11, §2.10.1, §2.10.3, §2.9): its vertex
/// array is refused at a bind, its program and shaders are refused as objects; its buffer's name, bound again, is a new
/// buffer of none of the 24 bytes it held, so they cannot be read (WebGL refuses the bind instead).
fn triangle_deleted<G: OpenGlEs>(gl: &G, [program, vertex, fragment, array, buffer]: [u32; 5]) {
    gl.bind_vertex_array(array);
    refused(gl, gl::INVALID_OPERATION, "a deleted vertex array bound");
    let mut answer = [LEFT_WORD.cast_signed()];
    gl.get_programiv(program, gl::LINK_STATUS, &mut answer);
    refused(gl, gl::INVALID_VALUE, "a deleted program asked about");
    for shader in [vertex, fragment] {
        gl.get_shaderiv(shader, gl::COMPILE_STATUS, &mut answer);
        refused(gl, gl::INVALID_VALUE, "a deleted shader asked about");
    }
    gl.bind_buffer(gl::ARRAY_BUFFER, buffer);
    let error = gl.get_error();
    if error == gl::NO_ERROR {
        assert!(!gl.map_buffer_range_read(gl::ARRAY_BUFFER, 0, &mut [0_u8; 24]), "a deleted buffer's name bound again is a new buffer");
        let _ = drained(|| gl.get_error());
        gl.bind_buffer(gl::ARRAY_BUFFER, 0);
        gl.delete_buffers(&[buffer]);
    } else {
        assert_eq!(error, gl::INVALID_OPERATION, "a deleted buffer bound");
    }
    assert_eq!(gl.get_error(), gl::NO_ERROR);
}

/// The tests a context made by any means takes (each `*_on` above), by name.
pub const ON_ANY_CONTEXT: [&str; 12] = [
    "draws_and_reads_back",
    "refuses_pixels_past_what_was_given",
    "refuses_vertex_reads_without_a_buffer",
    "counts_are_the_slices",
    "counts_reach_only_the_slices",
    "rooms_keep_calls_inside",
    "fences_are_the_contexts_own",
    "extensions_answer_only_when_named",
    "stencil_faces_are_separate",
    "extension_values_are_taken",
    "query_results_wait",
    "every_method_is_called",
];

/// Runs the test of `ON_ANY_CONTEXT` named on contexts `make` makes, each test on new ones; `refusals` counts the
/// implementation's own refusals, or none for one whose checks another makes. False for a name not there.
pub fn run_on_any_context<G: OpenGlEs>(name: &str, make: &dyn Fn() -> G, refusals: Refusals<G>) -> bool {
    match name {
        "draws_and_reads_back" => draws_and_reads_back_on(&make()),
        "refuses_pixels_past_what_was_given" => refuses_pixels_past_what_was_given_on(&make(), refusals),
        "refuses_vertex_reads_without_a_buffer" => refuses_vertex_reads_without_a_buffer_on(&make(), refusals),
        "counts_are_the_slices" => counts_are_the_slices_on(&make(), refusals),
        "counts_reach_only_the_slices" => counts_reach_only_the_slices_on(&make(), refusals),
        "rooms_keep_calls_inside" => rooms_keep_calls_inside_on(&make(), refusals),
        "fences_are_the_contexts_own" => fences_are_the_contexts_own_on(&make(), &make(), refusals),
        "extensions_answer_only_when_named" => extensions_answer_only_when_named_on(&make()),
        "stencil_faces_are_separate" => stencil_faces_are_separate_on(&make(), refusals),
        "extension_values_are_taken" => extension_values_are_taken_on(&make(), refusals),
        "query_results_wait" => query_results_wait_on(&make()),
        "every_method_is_called" => every_method_is_called_on(&make(), EVERY_METHOD_ROUNDS),
        _ => return false,
    }
    true
}

/// The rounds `every_method_is_called` takes in the suite.
pub const EVERY_METHOD_ROUNDS: usize = 8;

/// The extensions WebGL gives under names of its own (the WebGL extension registry), by their OpenGL ES name.
const WEBGL_NAMES: [(&str, &str); 5] = [
    ("GL_ANGLE_polygon_mode", "WEBGL_polygon_mode"),
    ("GL_ANGLE_provoking_vertex", "WEBGL_provoking_vertex"),
    ("GL_EXT_disjoint_timer_query", "EXT_disjoint_timer_query_webgl2"),
    ("GL_EXT_clip_cull_distance", "WEBGL_clip_cull_distance"),
    ("GL_EXT_blend_func_extended", "WEBGL_blend_func_extended"),
];

/// The extensions the context names (get_stringi of EXTENSIONS).
fn named_extensions<G: OpenGlEs>(gl: &G) -> Vec<Vec<u8>> {
    let mut count = [0_i32];
    gl.get_integerv(gl::NUM_EXTENSIONS, &mut count);
    (0..count[0].cast_unsigned()).filter_map(|index| gl.get_stringi(gl::EXTENSIONS, index)).collect()
}

/// Whether the names hold the OpenGL ES extension `wanted`, by its own name or, as a WebGL context names it, by its
/// name less "GL_" or its WebGL name.
fn names(named: &[Vec<u8>], wanted: &str) -> bool {
    let webgl = WEBGL_NAMES.iter().find(|(name, _)| *name == wanted).map_or_else(|| wanted.trim_start_matches("GL_"), |(_, webgl)| *webgl);
    named.iter().any(|named| named.as_slice() == wanted.as_bytes() || named.as_slice() == webgl.as_bytes())
}

/// An OpenGL ES extension's name less "GL_" and its vendor ("GL_EXT_clip_cull_distance" is "clip_cull_distance"): the
/// part two vendors' forms of one extension share.
#[cfg(test)]
fn extension_suffix(name: &str) -> &str {
    let bare = name.trim_start_matches("GL_");
    bare.split_once('_').map_or(bare, |(_, rest)| rest)
}

/// WEBGL_NAMES is the WebGL implementation's own table where this suite needs it (crates/gpu/implementation/webgl/platform.rs
/// `EXTENSIONS`, written apart from this suite against the WebGL extension registry): each entry pairs an extension this
/// suite asks for (a "GL_" name in its own text) with the WebGL name that table gives an extension of the same name
/// less its vendor, and every extension of that table this suite asks for whose WebGL name is not its own less "GL_"
/// is an entry, once.
#[cfg(test)]
#[test]
fn webgl_names_are_the_webgl_tables() {
    // (This suite's own text but WEBGL_NAMES itself.)
    let whole = include_str!("suite.rs");
    let start = whole.find("const WEBGL_NAMES").expect("WEBGL_NAMES");
    let end = start + whole[start..].find("];").expect("WEBGL_NAMES's end");
    let suite = format!("{}{}", &whole[..start], &whole[end..]);
    let asked: std::collections::BTreeSet<&str> = suite.split('"').filter(|text| text.starts_with("GL_") && text.len() > 3 && text.bytes().all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')).collect();
    let asked_suffixes: std::collections::BTreeSet<&str> = asked.iter().map(|name| extension_suffix(name)).collect();
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../gpu/implementation/webgl/platform.rs");
    let platform = std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("{}: {error} (the WebGL implementation's table this test holds WEBGL_NAMES to)", path.display()));
    let table = &platform[platform.find("const EXTENSIONS").expect("the WebGL table")..];
    let table = &table[..table.find("];").expect("the WebGL table's end")];
    // The table's entries of two quoted names, (WebGL name, OpenGL ES name): each entry the text from a "(" to its ")"
    // (an entry naming a constant has fewer quoted names, and is not one of them).
    let mut pairs: Vec<(&str, &str)> = Vec::new();
    for entry in table.split('(').skip(1).map(|rest| rest.split(')').next().unwrap_or_default()) {
        let quoted: Vec<&str> = entry.split('"').skip(1).step_by(2).collect();
        if let [webgl, gl] = quoted[..]
            && gl.starts_with("GL_")
        {
            pairs.push((webgl, gl));
        }
    }
    let needed: std::collections::BTreeSet<(&str, &str)> = pairs.iter().filter(|(webgl, gl)| *webgl != gl.trim_start_matches("GL_") && asked_suffixes.contains(extension_suffix(gl))).map(|(webgl, gl)| (extension_suffix(gl), *webgl)).collect();
    let listed: std::collections::BTreeSet<(&str, &str)> = WEBGL_NAMES.iter().map(|(gl, webgl)| (extension_suffix(gl), *webgl)).collect();
    assert!(WEBGL_NAMES.iter().all(|(gl, _)| asked.contains(gl)), "every name of WEBGL_NAMES is one this suite asks for");
    assert_eq!(listed, needed, "WEBGL_NAMES against the WebGL table's names of the extensions this suite asks for");
    assert_eq!(listed.len(), WEBGL_NAMES.len(), "an extension listed twice in WEBGL_NAMES");
}

/// The front face's stencil reference value.
const FRONT_REFERENCE: i32 = 3;
/// The back face's stencil reference value.
const BACK_REFERENCE: i32 = 5;
/// The front face's stencil value mask.
const FRONT_MASK: u32 = 0xF0;
/// The back face's stencil value mask.
const BACK_MASK: u32 = 0x0F;

/// The front and back faces' stencil compare and operations are set apart (glStencilFuncSeparate,
/// glStencilOpSeparate), each face reads back as it was set, and neither call is refused by the implementation.
pub fn stencil_faces_are_separate<E: Egl, G: OnEgl<E>>(folder: Option<&Path>, counts: &Counts<E, G>) {
    let made = make::<E, G>(folder, &CONTEXT_ES3);
    stencil_faces_are_separate_on(&made.gl, Some(counts.gl));
}

/// `stencil_faces_are_separate` on a context made by any means.
pub fn stencil_faces_are_separate_on<G: OpenGlEs>(gl: &G, refusals: Refusals<G>) {
    // A reference value reads back clamped to the stencil bits of the frame buffer drawn to: one with 8 of them.
    let mut renderbuffers = [0_u32];
    gl.gen_renderbuffers(&mut renderbuffers);
    gl.bind_renderbuffer(gl::RENDERBUFFER, renderbuffers[0]);
    gl.renderbuffer_storage(gl::RENDERBUFFER, gl::DEPTH24_STENCIL8, SIDE, SIDE);
    let mut framebuffers = [0_u32];
    gl.gen_framebuffers(&mut framebuffers);
    gl.bind_framebuffer(gl::FRAMEBUFFER, framebuffers[0]);
    gl.framebuffer_renderbuffer(gl::FRAMEBUFFER, gl::DEPTH_STENCIL_ATTACHMENT, gl::RENDERBUFFER, renderbuffers[0]);
    let mut bits = [0_i32];
    gl.get_integerv(gl::STENCIL_BITS, &mut bits);
    assert_eq!(bits[0], 8, "the frame buffer's stencil bits");
    glue_passes(gl, refusals, "the front face's compare", || gl.stencil_func_separate(gl::FRONT, gl::LESS, FRONT_REFERENCE, FRONT_MASK));
    glue_passes(gl, refusals, "the back face's compare", || gl.stencil_func_separate(gl::BACK, gl::GEQUAL, BACK_REFERENCE, BACK_MASK));
    glue_passes(gl, refusals, "the front face's operations", || gl.stencil_op_separate(gl::FRONT, gl::KEEP, gl::INCR, gl::DECR));
    glue_passes(gl, refusals, "the back face's operations", || gl.stencil_op_separate(gl::BACK, gl::INVERT, gl::REPLACE, gl::ZERO));
    let read = |name: u32| {
        let mut value = [LEFT];
        gl.get_integerv(name, &mut value);
        value[0]
    };
    let expected = [
        (gl::STENCIL_FUNC, gl::LESS.cast_signed()),
        (gl::STENCIL_REF, FRONT_REFERENCE),
        (gl::STENCIL_VALUE_MASK, FRONT_MASK.cast_signed()),
        (gl::STENCIL_BACK_FUNC, gl::GEQUAL.cast_signed()),
        (gl::STENCIL_BACK_REF, BACK_REFERENCE),
        (gl::STENCIL_BACK_VALUE_MASK, BACK_MASK.cast_signed()),
        (gl::STENCIL_FAIL, gl::KEEP.cast_signed()),
        (gl::STENCIL_PASS_DEPTH_FAIL, gl::INCR.cast_signed()),
        (gl::STENCIL_PASS_DEPTH_PASS, gl::DECR.cast_signed()),
        (gl::STENCIL_BACK_FAIL, gl::INVERT.cast_signed()),
        (gl::STENCIL_BACK_PASS_DEPTH_FAIL, gl::REPLACE.cast_signed()),
        (gl::STENCIL_BACK_PASS_DEPTH_PASS, gl::ZERO.cast_signed()),
    ];
    // The twelve values of OpenGL ES 3.0's stencil state (each face's function, reference, value mask and three
    // operations), each read once.
    assert_eq!(expected.iter().map(|(name, _)| *name).collect::<std::collections::BTreeSet<_>>().len(), 12, "each stencil value once");
    for (name, value) in expected {
        assert_eq!(read(name), value, "stencil state {name:#x}");
    }
    assert_eq!(gl.get_error(), gl::NO_ERROR);
    gl.bind_framebuffer(gl::FRAMEBUFFER, 0);
    gl.delete_framebuffers(&framebuffers);
    gl.delete_renderbuffers(&renderbuffers);
}

/// The values the four extensions of the WebGL back end add are the registry's: where the context names an
/// extension, the call taking its value passes the implementation and the library takes it (a wrong number is
/// INVALID_ENUM). An extension the context does not name is printed and skipped.
pub fn extension_values_are_taken<E: Egl, G: OnEgl<E>>(folder: Option<&Path>, counts: &Counts<E, G>) {
    let made = make::<E, G>(folder, &CONTEXT_ES3);
    extension_values_are_taken_on(&made.gl, Some(counts.gl));
}

/// `extension_values_are_taken` on a context made by any means.
/// Whether a largest anisotropy is one GL_EXT_texture_filter_anisotropic allows: at least 2.
fn anisotropy_is_promised(most: f32) -> bool {
    most >= 2.0
}

pub fn extension_values_are_taken_on<G: OpenGlEs>(gl: &G, refusals: Refusals<G>) {
    let named = named_extensions(gl);
    let names = |wanted: &str| names(&named, wanted);
    let mut samplers = [0_u32];
    gl.gen_samplers(&mut samplers);
    if names("GL_EXT_clip_cull_distance") {
        // OpenGL ES asks an enabled clip distance with glIsEnabled only, which the set does not carry: taken by both
        // calls without an error is what a wrong number (INVALID_ENUM) fails.
        glue_passes(gl, refusals, "enable CLIP_DISTANCE0_EXT", || gl.enable(gl::CLIP_DISTANCE0_EXT));
        glue_passes(gl, refusals, "disable CLIP_DISTANCE0_EXT", || gl.disable(gl::CLIP_DISTANCE0_EXT));
    }
    if names("GL_EXT_texture_filter_anisotropic") {
        let mut most = [0.0_f32];
        glue_passes(gl, refusals, "MAX_TEXTURE_MAX_ANISOTROPY_EXT", || gl.get_floatv(gl::MAX_TEXTURE_MAX_ANISOTROPY_EXT, &mut most));
        assert!(anisotropy_is_promised(most[0]), "the extension promises at least 2, read {}", most[0]);
        glue_passes(gl, refusals, "TEXTURE_MAX_ANISOTROPY_EXT", || gl.sampler_parameterf(samplers[0], gl::TEXTURE_MAX_ANISOTROPY_EXT, 2.0));
    }
    if names("GL_EXT_texture_mirror_clamp_to_edge") {
        glue_passes(gl, refusals, "MIRROR_CLAMP_TO_EDGE_EXT", || {
            gl.sampler_parameteri(samplers[0], gl::TEXTURE_WRAP_S, gl::MIRROR_CLAMP_TO_EDGE_EXT.cast_signed());
        });
    }
    if names("GL_EXT_blend_func_extended") {
        glue_passes(gl, refusals, "the second source's factors", || {
            gl.blend_func_separate(gl::SRC1_COLOR_EXT, gl::ONE_MINUS_SRC1_COLOR_EXT, gl::SRC1_ALPHA_EXT, gl::ONE_MINUS_SRC1_ALPHA_EXT);
        });
        let read = |name: u32| {
            let mut value = [LEFT];
            gl.get_integerv(name, &mut value);
            value[0].cast_unsigned()
        };
        assert_eq!(read(gl::BLEND_SRC_RGB), gl::SRC1_COLOR_EXT);
        assert_eq!(read(gl::BLEND_DST_RGB), gl::ONE_MINUS_SRC1_COLOR_EXT);
        assert_eq!(read(gl::BLEND_SRC_ALPHA), gl::SRC1_ALPHA_EXT);
        assert_eq!(read(gl::BLEND_DST_ALPHA), gl::ONE_MINUS_SRC1_ALPHA_EXT);
    }
    gl.delete_samplers(&samplers);
    assert_eq!(gl.get_error(), gl::NO_ERROR);
}

/// Calls every method of the trait, `rounds` times each with arguments picked by the round; nothing may end the
/// process, and the context still answers after.
pub fn every_method_is_called<E: Egl, G: OnEgl<E>>(folder: Option<&Path>, rounds: usize) {
    let made = make::<E, G>(folder, &CONTEXT_ES3);
    every_method_is_called_on(&made.gl, rounds);
}

/// `every_method_is_called` on a context made by any means.
pub fn every_method_is_called_on<G: OpenGlEs>(gl: &G, rounds: usize) {
    let fence = gl.fence_sync(gl::SYNC_GPU_COMMANDS_COMPLETE, 0).expect("a fence");
    for round in 0..rounds {
        for which in 0..METHODS {
            call_one(gl, &fence, which, round.wrapping_mul(METHODS).wrapping_add(which));
        }
    }
    let _ = drained(|| gl.get_error());
    assert!(gl.get_string(gl::VERSION).is_some_and(|version| version.starts_with(b"OpenGL ES 3")));
}

/// The numbers the fuzzing picks by: its only source of choice, so that a seed replays a run (`Xorshift64`), and a test
/// gives numbers of its own.
type Numbers<'a> = dyn Iterator<Item = u64> + 'a;

/// The xorshift64 sequence (Marsaglia, "Xorshift RNGs", 2003: shifts 13, 7 and 17) from a state that is not zero.
struct Xorshift64(u64);

/// The xorshift64 sequence of `seed` made odd (the sequence of 0 is 0 for ever).
fn sequence(seed: u64) -> Xorshift64 {
    Xorshift64(seed | 1)
}

/// A seed's sequence starts from the seed made odd: 0 and 1 from the state 1, 2 and 3 from the state 3 (xorshift64's
/// first outputs from those states, 1082269761 and 3246809283, worked by a separate script).
#[cfg(test)]
#[test]
fn a_seed_is_made_odd() {
    let first = |seed: u64| sequence(seed).next();
    assert_eq!([first(0), first(1), first(2), first(3)], [Some(1_082_269_761), Some(1_082_269_761), Some(3_246_809_283), Some(3_246_809_283)]);
}

impl Iterator for Xorshift64 {
    type Item = u64;

    fn next(&mut self) -> Option<u64> {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        Some(self.0)
    }
}

/// The next of the numbers.
///
/// # Panics
///
/// Where the numbers have ended (a test's own, too few for its calls).
fn next(numbers: &mut Numbers<'_>) -> u64 {
    numbers.next().expect("a number for every choice")
}

/// One of the values, picked by the next number's remainder by their count; among none, nothing, no number taken.
fn chosen<T: Clone>(values: &[T], numbers: &mut Numbers<'_>) -> Option<T> {
    if values.is_empty() {
        return None;
    }
    let at = usize::try_from(next(numbers) % u64::try_from(values.len()).expect("a count of 64 bits")).expect("a place below the count");
    values.get(at).cloned()
}

/// The attribute lists a hostile caller gives EGL: well formed, a key with no value, no EGL_NONE, empty, keys EGL
/// refuses, values out of range.
const LISTS: [&[i32]; 7] = [
    &[egl::NONE],
    &[],
    &[egl::RED_SIZE],
    &[egl::WIDTH, 1, egl::HEIGHT, 1],
    &[egl::CONTEXT_MAJOR_VERSION, 3, egl::NONE],
    &[0x7FFF_FFFF, -1, egl::NONE],
    &[egl::WIDTH, -1, egl::HEIGHT, i32::MAX, egl::NONE, 5],
];

/// The most contexts and surfaces the fuzzing keeps; past it, it destroys the oldest.
const KEPT: usize = 8;

/// The rooms for configs a hostile caller gives EGL: 0 to 11.
const ROOMS: u64 = 12;

/// EGL's handles a hostile caller holds: its own, another library's, and destroyed ones.
struct Handles<E: Egl> {
    displays: Vec<E::Display>,
    configs: Vec<E::Config>,
    contexts: Vec<E::Context>,
    surfaces: Vec<E::Surface>,
    /// The display the last EGL call was given (none where none was picked).
    last_display: Option<E::Display>,
}

/// Calls EGL method `which` with handles and lists picked by the sequence; made handles join the pool.
fn egl_call<E: Egl>(egl: &E, handles: &mut Handles<E>, which: u64, numbers: &mut Numbers<'_>) {
    handles.last_display = chosen(&handles.displays, numbers);
    let Some(display) = handles.last_display.clone() else { return };
    let list = chosen(&LISTS, numbers).unwrap_or(&[]).to_vec();
    let room = usize::try_from(next(numbers) % ROOMS).expect("a room below ROOMS");
    match which {
        0 => {
            let _ = egl.bind_api(chosen(&[egl::OPENGL_ES_API.cast_unsigned(), 0, u32::MAX], numbers).unwrap_or(0));
        }
        1 => {
            let mut configs = vec![None; room];
            let _ = egl.choose_config(&display, &list, &mut configs);
            handles.configs.extend(configs.into_iter().flatten().take(2));
            handles.configs.truncate(4 * KEPT);
        }
        2 => {
            if let Some(config) = chosen(&handles.configs, numbers) {
                let share = if next(numbers).is_multiple_of(2) { chosen(&handles.contexts, numbers) } else { None };
                if let Some(context) = egl.create_context(&display, &config, share.as_ref(), &list) {
                    handles.contexts.push(context);
                }
            }
        }
        3 => {
            if let Some(config) = chosen(&handles.configs, numbers)
                && let Some(surface) = egl.create_pbuffer_surface(&display, &config, &list)
            {
                handles.surfaces.push(surface);
            }
        }
        4 => {
            if let Some(context) = chosen(&handles.contexts, numbers) {
                let _ = egl.destroy_context(&display, &context);
            }
        }
        5 => {
            if let Some(surface) = chosen(&handles.surfaces, numbers) {
                let _ = egl.destroy_surface(&display, &surface);
            }
        }
        6 => {
            if let Some(config) = chosen(&handles.configs, numbers) {
                let _ = egl.get_config_attrib(&display, &config, chosen(&[egl::RED_SIZE, egl::NONE, 0, -1], numbers).unwrap_or(0));
            }
        }
        7 => {
            let _ = egl.get_display();
        }
        8 => {
            let _ = egl.get_error();
        }
        9 => {
            let _ = egl.initialize(&display);
        }
        10 => {
            let draw = chosen(&handles.surfaces, numbers).filter(|_| next(numbers).is_multiple_of(2));
            let read = chosen(&handles.surfaces, numbers).filter(|_| next(numbers).is_multiple_of(2));
            let context = chosen(&handles.contexts, numbers).filter(|_| next(numbers).is_multiple_of(2));
            let _ = egl.make_current(&display, draw.as_ref(), read.as_ref(), context.as_ref());
        }
        11 => {
            let given = if next(numbers).is_multiple_of(2) { Some(&display) } else { None };
            let _ = egl.query_string(given, chosen(&[egl::VENDOR, egl::EXTENSIONS, 0], numbers).unwrap_or(0));
        }
        12 => {
            if let Some(surface) = chosen(&handles.surfaces, numbers) {
                let _ = egl.query_surface(&display, &surface, chosen(&[egl::WIDTH, 0], numbers).unwrap_or(0));
            }
        }
        13 => {
            if let Some(surface) = chosen(&handles.surfaces, numbers) {
                let _ = egl.swap_buffers(&display, &surface);
            }
        }
        _ => {
            let _ = egl.swap_interval(&display, chosen(&[0, 1, -1], numbers).unwrap_or(0));
        }
    }
    // Past the most kept, the oldest are destroyed (and stay in no pool: the destroyed ones kept are those the
    // calls above destroyed).
    while handles.contexts.len() > KEPT {
        let oldest = handles.contexts.remove(0);
        let _ = egl.make_current(&display, None, None, None);
        let _ = egl.destroy_context(&display, &oldest);
    }
    while handles.surfaces.len() > KEPT {
        let oldest = handles.surfaces.remove(0);
        let _ = egl.destroy_surface(&display, &oldest);
    }
}

/// A hostile caller: `calls` calls picked by the seed over every OpenGL ES method (on two contexts, with this
/// context's live fence, a deleted one and the other context's) and every EGL method (with this library's handles,
/// another library's, and destroyed ones). Nothing may end the process; returns the calls made, how many of them the
/// implementation refused itself (OpenGL ES's, EGL's: the rest reached the library), and the calls of each method.
pub fn fuzz<E: Egl, G: OnEgl<E>>(folder: Option<&Path>, seed: u64, calls: u64, counts: &Counts<E, G>) -> Fuzzed {
    let mut numbers = sequence(seed);
    let made = reached::<E, G>(folder);
    let other = reached::<E, G>(folder);
    let live = made.gl.fence_sync(gl::SYNC_GPU_COMMANDS_COMPLETE, 0);
    let deleted = made.gl.fence_sync(gl::SYNC_GPU_COMMANDS_COMPLETE, 0);
    if let Some(fence) = &deleted {
        made.gl.delete_sync(fence);
    }
    let others = other.gl.fence_sync(gl::SYNC_GPU_COMMANDS_COMPLETE, 0);
    let fences: Vec<G::Fence> = [live, deleted, others].into_iter().flatten().collect();
    let second = (0..1000).find_map(|_| E::load(folder)).expect("EGL loads again");
    let second_display = (0..1000).find_map(|_| second.get_display()).expect("its display");
    let _ = second.initialize(&second_display);
    let mut second_configs = vec![None; 2];
    let _ = second.choose_config(&second_display, &[egl::NONE], &mut second_configs);
    // Every call reaches the implementations through counting wrappers, so what is counted is calls that reached each
    // method, not numbers picked.
    let (made_gl, other_gl, made_egl) = (CountedGl::new(&made.gl), CountedGl::new(&other.gl), CountedEgl::new(&made.egl));
    let mut handles = Handles::<CountedEgl<'_, E>> {
        displays: vec![made.display.clone(), made.display.clone(), made.display.clone(), second_display.clone()],
        configs: second_configs.into_iter().flatten().collect(),
        contexts: Vec::new(),
        surfaces: Vec::new(),
        last_display: None,
    };
    // The pools start with handles every EGL method can take: configs that make pbuffers (a surfaceless display has
    // no window configs, which an empty list asks for), a context and a pbuffer made from one (the calls that take a
    // surface or a context are then reached from the first call on; the fuzzing makes and destroys more).
    let mut own = vec![None; 4];
    let _ = made.egl.choose_config(&made.display, &[egl::SURFACE_TYPE, egl::PBUFFER_BIT, egl::RENDERABLE_TYPE, egl::OPENGL_ES3_BIT, egl::NONE], &mut own);
    handles.configs.extend(own.into_iter().flatten());
    if let Some(config) = handles.configs.last().cloned() {
        handles.contexts.extend(made.egl.create_context(&made.display, &config, None, &CONTEXT_ES3));
        handles.surfaces.extend(made.egl.create_pbuffer_surface(&made.display, &config, &PBUFFER));
    }
    assert_eq!((handles.contexts.len(), handles.surfaces.len()), (1, 1), "the fuzzing starts with a context and a pbuffer of its own");
    let (mut picked_calls, mut gl_calls, mut foreign_refused) = (0, 0, 0);
    let foreign = Some(second_display.clone());
    for _ in 0..calls {
        picked_calls += 1;
        let before = (counts.egl)(&made.egl);
        handles.last_display = None;
        if fuzz_call(&made_egl, &mut handles, [&made_gl, &other_gl], &fences, &mut numbers) {
            gl_calls += 1;
        }
        if refused_given(handles.last_display.as_ref(), foreign.as_ref(), before, (counts.egl)(&made.egl)) {
            foreign_refused += 1;
        }
    }
    let gl_methods = [made_gl.calls(), other_gl.calls()];
    let egl_methods = made_egl.calls();
    let _ = made.egl.make_current(&made.display, None, None, None);
    Fuzzed { calls: picked_calls, gl_calls, refused: [(counts.gl)(&made.gl), (counts.gl)(&other.gl)], egl_refused: (counts.egl)(&made.egl), foreign_refused, gl_methods, egl_methods }
}

/// One call of the fuzzing, picked by `numbers`: every method of both traits as likely as any other (the first
/// EGL_TRAIT_METHODS answers are EGL's methods, called by `egl_call`; the rest OpenGL ES's in their order), an OpenGL ES
/// call on the second context where the next number is even and the first where it is odd, with a fence picked from
/// `fences` and its arguments by the next number halved (`call_one`). Whether an OpenGL ES call was made (none where
/// there is no fence).
fn fuzz_call<E: Egl, G: OpenGlEs>(egl: &E, handles: &mut Handles<E>, contexts: [&G; 2], fences: &[G::Fence], numbers: &mut Numbers<'_>) -> bool {
    let (egl_count, gl_count) = (u64::try_from(EGL_TRAIT_METHODS).expect("a count of 64 bits"), u64::try_from(METHODS).expect("a count of 64 bits"));
    let which = next(numbers) % (egl_count + gl_count);
    if which < egl_count {
        egl_call(egl, handles, which, numbers);
        return false;
    }
    let gl = if next(numbers).is_multiple_of(2) { contexts[1] } else { contexts[0] };
    let Some(fence) = chosen(fences, numbers) else { return false };
    call_one(gl, &fence, usize::try_from(which - egl_count).expect("a method's place"), usize::try_from(next(numbers) >> 1).expect("a seed of usize"));
    true
}

/// Whether a call was given the display `foreign` (it was given `given`, none where it was given none) and was refused
/// by the implementation itself (its count of refusals rose from `before` to `after`).
fn refused_given<D: PartialEq>(given: Option<&D>, foreign: Option<&D>, before: u64, after: u64) -> bool {
    given.is_some() && given == foreign && after > before
}

/// What `fuzz` did.
pub struct Fuzzed {
    /// The calls picked.
    pub calls: u64,
    /// The OpenGL ES calls made, each of one method on one context.
    pub gl_calls: u64,
    /// OpenGL ES calls the implementation refused itself: on the context the fuzzing made first, and on the other.
    pub refused: [u64; 2],
    /// EGL calls the implementation refused itself.
    pub egl_refused: u64,
    /// EGL calls given the other library's display that the implementation refused itself.
    pub foreign_refused: u64,
    /// The calls that reached each OpenGL ES method of the implementation, by its place in the trait: on the context
    /// the fuzzing made first, and on the other.
    pub gl_methods: [Vec<u64>; 2],
    /// The calls that reached each EGL method of the implementation, by its place in the trait (`load` never: the
    /// library is loaded before).
    pub egl_methods: Vec<u64>,
}

/// The number the environment names, else `default`: a run asked for by name takes its input from the environment,
/// and the suite's own run tests with the default (never nothing).
fn given(name: &str, default: u64) -> u64 {
    number_or(name, std::env::var(name).ok(), default)
}

/// The number `value` (of the variable `name`) names, else `default` where it is none.
///
/// # Panics
///
/// Where the value names no number.
fn number_or(name: &str, value: Option<String>, default: u64) -> u64 {
    value.map_or(default, |value| value.parse::<u64>().unwrap_or_else(|_| panic!("{name} names a number, not {value}")))
}

/// The seed and calls the suite's own run fuzzes with, and the draws it measures.
const FUZZ_SEED: u64 = 1;
const FUZZ_CALLS: u64 = 20_000;
const MEASURE_DRAWS: u64 = 1_000;

/// Runs `fuzz` with the seed and call count WCONTAINERS_FUZZ_SEED and WCONTAINERS_FUZZ_CALLS name (`FUZZ_SEED` and
/// `FUZZ_CALLS` where they name none).
pub fn fuzz_from_the_environment<E: Egl, G: OnEgl<E>>(folder: Option<&Path>, counts: &Counts<E, G>) {
    let (seed, calls) = (given("WCONTAINERS_FUZZ_SEED", FUZZ_SEED), given("WCONTAINERS_FUZZ_CALLS", FUZZ_CALLS));
    let fuzzed = fuzz::<E, G>(folder, seed, calls, counts);
    let called = (methods_called(&fuzzed.gl_methods[0]), methods_called(&fuzzed.gl_methods[1]), methods_called(&fuzzed.egl_methods));
    println!(
        "FUZZ seed {seed} calls {}, refused by the implementation itself: OpenGL ES {}, EGL {}; methods reached: OpenGL ES {} and {} of {METHODS} (each context), EGL {} of {EGL_TRAIT_METHODS}; calls reached: OpenGL ES {}, EGL {}",
        fuzzed.calls,
        fuzzed.refused.iter().sum::<u64>(),
        fuzzed.egl_refused,
        called.0,
        called.1,
        called.2,
        fuzzed.gl_methods.iter().flatten().sum::<u64>(),
        fuzzed.egl_methods.iter().sum::<u64>()
    );
    // What the run is for: every method called with hostile arguments (on each context), the process still standing,
    // and some calls refused by the implementation itself (its checks were reached).
    assert_eq!(fuzzed.calls, calls, "every call picked");
    assert!(fuzzed.gl_methods.iter().all(|counts| counts.len() == METHODS), "a count for each OpenGL ES method on each context");
    assert_eq!(fuzzed.gl_methods.iter().flatten().sum::<u64>(), fuzzed.gl_calls, "each OpenGL ES call made reached its one method on one context");
    assert_eq!(fuzzed.egl_methods.len(), EGL_TRAIT_METHODS, "a count for each EGL method");
    assert_eq!(
        called,
        (METHODS, METHODS, EGL_TRAIT_METHODS),
        "methods reached in seed {seed}; never called: OpenGL ES {:?} and {:?} (each context), EGL {:?}",
        never_called(&fuzzed.gl_methods[0]),
        never_called(&fuzzed.gl_methods[1]),
        never_called(&fuzzed.egl_methods)
    );
    assert!(fuzzed.refused.iter().all(|&refused| refused > 0), "the implementation refused no OpenGL ES call on a context in seed {seed}: {:?}", fuzzed.refused);
    assert!(fuzzed.foreign_refused > 0, "the implementation refused no EGL call given another library's display in seed {seed}");
    assert!(fuzzed.foreign_refused <= fuzzed.egl_refused, "refusals of calls given another library's display, past every EGL refusal, in seed {seed}");
}

/// How many methods were called at least once.
fn methods_called(counts: &[u64]) -> usize {
    counts.len() - never_called(counts).len()
}

/// The places of the methods called no time.
fn never_called(counts: &[u64]) -> Vec<usize> {
    counts.iter().enumerate().filter(|(_, count)| **count == 0).map(|(at, _)| at).collect()
}

/// Counts worked by hand: places 0 and 2 never called, so two of four called.
#[cfg(test)]
#[test]
fn called_and_never_called_as_counted() {
    assert_eq!(never_called(&[0, 2, 0, 1]), [0, 2]);
    assert_eq!(methods_called(&[0, 2, 0, 1]), 2);
    assert_eq!(methods_called(&[0, 2, 1]), 2);
}

// The pickers, each for fixed inputs, its values from references that share no code with them.

/// The golden ratio's increment SplitMix64 advances its state by (splitmix64.c).
#[cfg(test)]
const INCREMENT: u64 = 0x9E37_79B9_7F4A_7C15;

/// The mixing is SplitMix64's: the states its first two steps from 0 reach mix to its first two outputs, as Vigna's
/// splitmix64.c gives them.
#[cfg(test)]
#[test]
fn the_mixing_is_splitmix64s() {
    assert_eq!(mixed(INCREMENT), 0xE220_A839_7B1D_CDAF);
    assert_eq!(mixed(INCREMENT.wrapping_mul(2)), 0x6E78_9E6A_A1B9_65F4);
}

/// A pick is the value at the mixed seed's remainder (worked by a separate script of the same mixing): seeds 1, 2, 3
/// pick the 2nd, 11th and 9th of twelve, the 2nd, 5th and 3rd of six; and seed 2's length is LENGTHS's 5th, 16.
#[cfg(test)]
#[test]
fn a_pick_is_the_mixed_seeds_place() {
    let twelve: [usize; 12] = std::array::from_fn(|at| at);
    assert_eq!([1, 2, 3].map(|seed| pick(&twelve, seed)), [1, 10, 8]);
    assert_eq!([1, 2, 3].map(|seed| pick(&twelve[..6], seed)), [1, 4, 2]);
    assert_eq!(length(2), 16);
}

/// Every value of a list of up to twelve (the lists the calls pick from hold six to twelve) is picked by one of the
/// seeds 0 to 63.
#[cfg(test)]
#[test]
fn every_value_is_picked() {
    for count in 1..=12 {
        let values: Vec<usize> = (0..count).collect();
        let picked: std::collections::BTreeSet<usize> = (0..64).map(|seed| pick(&values, seed)).collect();
        assert_eq!(picked.len(), count, "{count} values");
    }
}

/// The sequence is xorshift64 with shifts 13, 7 and 17 (Marsaglia, "Xorshift RNGs", 2003), worked by a separate
/// script: from 1, 1082269761, 1152992998833853505, then 11177516664432764457.
#[cfg(test)]
#[test]
fn the_sequence_is_xorshift64s() {
    let numbers: Vec<u64> = Xorshift64(1).take(3).collect();
    assert_eq!(numbers, [1_082_269_761, 1_152_992_998_833_853_505, 11_177_516_664_432_764_457]);
}

/// A choice takes the next number's remainder by the count (4 of three: the 2nd; 2: the 3rd); among none, nothing, no
/// number taken.
#[cfg(test)]
#[test]
fn a_choice_is_the_next_numbers_place() {
    let mut numbers = [4_u64, 2, 9].into_iter();
    assert_eq!([chosen(&["a", "b", "c"], &mut numbers), chosen(&["a", "b", "c"], &mut numbers)], [Some("b"), Some("c")]);
    assert_eq!(chosen::<u8>(&[], &mut numbers), None);
    assert_eq!(numbers.next(), Some(9), "no number taken among none");
}

/// The number a variable names, else the default; a value naming no number is refused.
#[cfg(test)]
#[test]
fn a_number_is_named_or_the_default() {
    assert_eq!(given("WCONTAINERS_NAMED_BY_NO_ENVIRONMENT", 7), 7);
    assert_eq!(number_or("X", None, 7), 7);
    assert_eq!(number_or("X", Some("12".to_string()), 7), 12);
    let refused = std::panic::catch_unwind(|| number_or("X", Some("twelve".to_string()), 7));
    let message = refused.err().and_then(|payload| payload.downcast_ref::<String>().cloned()).unwrap_or_default();
    assert_eq!(message, "X names a number, not twelve");
}

/// An extension is named by its own name, by its WebGL name from WEBGL_NAMES, or (where that table has none) by its
/// name less "GL_"; by nothing else.
#[cfg(test)]
#[test]
fn an_extension_is_named_by_each_of_its_names() {
    let named = |name: &str| vec![name.as_bytes().to_vec()];
    assert!(names(&named("GL_EXT_clip_cull_distance"), "GL_EXT_clip_cull_distance"));
    assert!(names(&named("WEBGL_clip_cull_distance"), "GL_EXT_clip_cull_distance"));
    assert!(!names(&named("EXT_clip_cull_distance"), "GL_EXT_clip_cull_distance"));
    assert!(names(&named("EXT_texture_filter_anisotropic"), "GL_EXT_texture_filter_anisotropic"));
    assert!(!names(&named("WEBGL_clip_cull_distance"), "GL_EXT_texture_filter_anisotropic"));
    assert!(!names(&[], "GL_EXT_texture_filter_anisotropic"));
}

/// An extension's suffix drops "GL_" and its vendor; a name of no vendor keeps what it has.
#[cfg(test)]
#[test]
fn an_extensions_suffix_drops_its_vendor() {
    assert_eq!(extension_suffix("GL_EXT_clip_cull_distance"), "clip_cull_distance");
    assert_eq!(extension_suffix("WEBGL_polygon_mode"), "polygon_mode");
    assert_eq!(extension_suffix("single"), "single");
}

/// Every suite function the tests run over a library (each `$crate::name::<$egl, $gl>(` of the `tests!` macro, read from
/// this file's own text) has its lie: the macro runs it over a lying implementation or lying counts and requires it to
/// refuse. A suite function no wrong implementation fails states nothing.
#[cfg(test)]
#[test]
fn every_suite_function_refuses_a_lie() {
    let suite = include_str!("suite.rs");
    let run: Vec<&str> = suite.lines().filter_map(|line| line.trim_start().strip_prefix("$crate::")?.split_once("::<$egl, $gl>(").map(|(name, _)| name)).collect();
    assert!(run.contains(&"draws_and_reads_back") && run.contains(&"every_method_is_called"), "the functions are read from the macro: {run:?}");
    let without: Vec<&&str> = run.iter().filter(|name| !suite.contains(&format!("        fn {name}_refuses_a_lie() {{"))).collect();
    assert!(without.is_empty(), "suite functions with no lie: {without:?}");
}

// The fuzzing's calls, each for fixed numbers over implementations that log what they were given.

/// What a call the suite's tests log was given, as each kind of argument writes it: a number with its type, the length
/// of a slice, the form of pixels given, a fence (the logging implementation's are numbers), a name.
#[cfg(test)]
trait Shown {
    fn shown(&self) -> String;
}

#[cfg(test)]
impl Shown for u32 {
    fn shown(&self) -> String {
        format!("u32 {self}")
    }
}

#[cfg(test)]
impl Shown for i32 {
    fn shown(&self) -> String {
        format!("i32 {self}")
    }
}

#[cfg(test)]
impl Shown for i64 {
    fn shown(&self) -> String {
        format!("i64 {self}")
    }
}

#[cfg(test)]
impl Shown for u64 {
    fn shown(&self) -> String {
        format!("u64 {self}")
    }
}

#[cfg(test)]
impl Shown for bool {
    fn shown(&self) -> String {
        format!("bool {self}")
    }
}

#[cfg(test)]
impl Shown for f32 {
    fn shown(&self) -> String {
        format!("f32 {self:?}")
    }
}

#[cfg(test)]
impl Shown for usize {
    fn shown(&self) -> String {
        format!("fence {self}")
    }
}

#[cfg(test)]
impl Shown for core::ffi::CStr {
    fn shown(&self) -> String {
        "text".to_string()
    }
}

#[cfg(test)]
impl Shown for [&core::ffi::CStr] {
    fn shown(&self) -> String {
        "texts".to_string()
    }
}

#[cfg(test)]
impl Shown for [&[u8]] {
    fn shown(&self) -> String {
        "texts".to_string()
    }
}

/// A slice of values: its length.
#[cfg(test)]
macro_rules! shown_by_length {
    ($($element:ty),*) => {
        $(
            impl Shown for [$element] {
                fn shown(&self) -> String {
                    format!("len {}", self.len())
                }
            }
        )*
    };
}

#[cfg(test)]
shown_by_length!(u8, u32, i32, i64, u64, f32, bool);

#[cfg(test)]
impl Shown for Option<&[u8]> {
    fn shown(&self) -> String {
        self.map_or_else(|| "maybe none".to_string(), |bytes| format!("maybe len {}", bytes.len()))
    }
}

#[cfg(test)]
impl Shown for PixelUnpack<'_> {
    fn shown(&self) -> String {
        match self {
            PixelUnpack::Bytes(bytes) => format!("pixels len {}", bytes.len()),
            PixelUnpack::Offset(offset) => format!("pixels offset {offset}"),
        }
    }
}

#[cfg(test)]
impl Shown for PixelPack<'_> {
    fn shown(&self) -> String {
        match self {
            PixelPack::Bytes(bytes) => format!("pixels len {}", bytes.len()),
            PixelPack::Offset(offset) => format!("pixels offset {offset}"),
        }
    }
}

#[cfg(test)]
impl Shown for CompressedPixelUnpack<'_> {
    fn shown(&self) -> String {
        match self {
            CompressedPixelUnpack::Bytes(bytes) => format!("compressed len {}", bytes.len()),
            CompressedPixelUnpack::Offset { offset, size } => format!("compressed offset {offset} size {size}"),
        }
    }
}

/// The places `pick` takes for the seeds 0 to 31 among 12, 8 and 6 values, worked by a separate script of SplitMix64's
/// output function (Vigna's splitmix64.c), sharing no code with the suite.
#[cfg(test)]
const PLACES_OF_12: [usize; 32] = [0, 1, 10, 8, 8, 0, 4, 4, 4, 3, 5, 5, 4, 1, 9, 1, 5, 6, 9, 11, 10, 1, 3, 1, 8, 4, 7, 8, 2, 10, 2, 9];
#[cfg(test)]
const PLACES_OF_8: [usize; 32] = [0, 5, 2, 0, 4, 4, 4, 4, 0, 7, 1, 5, 4, 1, 1, 1, 5, 6, 1, 7, 2, 1, 3, 5, 0, 0, 3, 4, 2, 2, 2, 5];
#[cfg(test)]
const PLACES_OF_6: [usize; 32] = [0, 1, 4, 2, 2, 0, 4, 4, 4, 3, 5, 5, 4, 1, 3, 1, 5, 0, 3, 5, 4, 1, 3, 1, 2, 4, 1, 2, 2, 4, 2, 3];

/// The seeds each call is made with in the tests below; an argument's seed is one of these plus an offset below it.
#[cfg(test)]
const SEEDS: usize = 16;

/// The fence the tests below give `call_one`.
#[cfg(test)]
const FENCE: usize = 7;

/// Every list the calls pick from, value by value: the seeds that pick each place (worked by the separate script)
/// pick the values each list's doc gives (the OpenGL ES words by the registry's values).
#[cfg(test)]
#[test]
fn every_list_answers_as_written() {
    let words = [0, 1, 2, 0x0DE1, 0x8892, 0x1908, 0x1401, 0x1406, 0x0004, 0x1800, 0x8D40, u32::MAX];
    assert_eq!([0, 1, 28, 9, 6, 10, 17, 26, 3, 14, 2, 19].map(|seed| pick(&WORDS, seed)), words);
    assert_eq!([0, 10, 2, 22, 4, 1, 17, 9].map(|seed| pick(&NUMBERS, seed)), [0, 1, 2, 3, 4, 64, -1, i32::MIN]);
    let sixes = [0, 1, 3, 9, 2, 10];
    assert_eq!(sixes.map(|seed| pick(&SIZES, seed)), [0, 1, 4, 16, 256, -1]);
    assert_eq!(sixes.map(|seed| format!("{:?}", pick(&FLOATS, seed))), ["0.0", "1.0", "-1.0", "0.5", "3.4028235e38", "NaN"]);
    assert_eq!(sixes.map(length), [0, 1, 3, 4, 16, 1024]);
}

/// The argument of the kind `kind` the seed `seed` picks, as the logging implementation writes it: a u32 from WORDS, an
/// i32 from NUMBERS, an i64 from SIZES, a u64 SIZES' magnitude, an f32 from FLOATS, a flag yes on an even seed, a slice
/// of a length from LENGTHS, pixels at offset 0 on a seed a multiple of three and else bytes of such a length,
/// optional bytes on an even seed; none for a kind no seed picks.
#[cfg(test)]
fn picked(kind: &str, seed: usize) -> Option<String> {
    let length = LENGTHS[PLACES_OF_6[seed]];
    Some(match kind {
        "u32" => format!("u32 {}", WORDS[PLACES_OF_12[seed]]),
        "i32" => format!("i32 {}", NUMBERS[PLACES_OF_8[seed]]),
        "i64" => format!("i64 {}", SIZES[PLACES_OF_6[seed]]),
        "u64" => format!("u64 {}", SIZES[PLACES_OF_6[seed]].unsigned_abs()),
        "f32" => format!("f32 {:?}", FLOATS[PLACES_OF_6[seed]]),
        "bool" => format!("bool {}", seed.is_multiple_of(2)),
        "len" => format!("len {length}"),
        "pixels" if seed.is_multiple_of(3) => "pixels offset 0".to_string(),
        "pixels" => format!("pixels len {length}"),
        "compressed" if seed.is_multiple_of(3) => "compressed offset 0 size 16".to_string(),
        "compressed" => format!("compressed len {length}"),
        "maybe" if seed.is_multiple_of(2) => format!("maybe len {length}"),
        "maybe" => "maybe none".to_string(),
        _ => return None,
    })
}

/// The names of the methods of the trait `head` names that take the implementation (`&self`), in their order, read from
/// an interface file's own text (each `fn` line inside the trait's block).
#[cfg(test)]
fn trait_methods(interface: &str, head: &str) -> Vec<String> {
    let mut names = Vec::new();
    let mut inside = false;
    for line in interface.lines() {
        if line.starts_with(head) {
            inside = true;
        } else if line == "}" {
            inside = false;
        } else if inside && let Some(declared) = line.strip_prefix("    fn ") && declared.contains("(&self") {
            names.push(declared.split('(').next().unwrap_or_default().to_string());
        }
    }
    names
}

/// Each call `call_one` makes, for every method and the seeds 0 to 15: the method at that place of the trait (read from
/// the interface file's own text), each argument picked by a seed of its own, the seed plus an offset past the one of
/// the argument before (`picked`); the fence given and names as they are; glClientWaitSync's timeout 0.
#[cfg(test)]
#[test]
fn every_call_is_its_method_with_its_own_picks() {
    let names = trait_methods(include_str!("../interface.rs"), "pub trait OpenGlEs");
    assert_eq!(names.len(), METHODS, "a call for each method of the trait");
    let gl = LoggedGl::default();
    for (which, name) in names.iter().enumerate() {
        let calls: Vec<Vec<String>> = (0..SEEDS)
            .map(|seed| {
                call_one(&gl, &FENCE, which, seed);
                let taken = gl.taken();
                assert_eq!(taken.len(), 1, "{name}: one call a seed: {taken:?}");
                taken[0].split(" | ").map(str::to_string).collect()
            })
            .collect();
        assert!(calls.iter().all(|call| call[0] == *name), "call {which} reaches {name}: {:?}", calls[0]);
        let mut last: Option<usize> = None;
        for at in 1..calls[0].len() {
            let column: Vec<&str> = calls.iter().map(|call| call[at].as_str()).collect();
            let kind = column[0].split(' ').next().unwrap_or_default();
            let fixed = match kind {
                "fence" => Some(format!("fence {FENCE}")),
                "text" | "texts" => Some(kind.to_string()),
                "u64" if name == "client_wait_sync" => Some("u64 0".to_string()),
                _ => None,
            };
            if let Some(fixed) = fixed {
                assert!(column.iter().all(|shown| *shown == fixed), "{name}: argument {at} is {fixed}: {column:?}");
                continue;
            }
            let first = last.map_or(0, |last| last + 1);
            let offset = (first..SEEDS).find(|offset| column.iter().enumerate().all(|(seed, shown)| picked(kind, seed + offset).as_deref() == Some(*shown)));
            assert!(offset.is_some(), "{name}: argument {at} ({column:?}) is no pick of a seed past the argument before's");
            last = offset;
        }
    }
}

/// Every call through the counting wrapper reaches the wrapped implementation's same method with the same arguments,
/// and is counted at that method's place alone.
#[cfg(test)]
#[test]
fn every_call_is_counted_at_its_place() {
    let (gl, bare) = (LoggedGl::default(), LoggedGl::default());
    let counted = CountedGl::new(&gl);
    assert_eq!(counted.calls(), vec![0; METHODS], "no call counted at first");
    for which in 0..METHODS {
        call_one(&counted, &FENCE, which, 3);
        call_one(&bare, &FENCE, which, 3);
        assert_eq!(gl.taken(), bare.taken(), "call {which} reached its method with its arguments");
        let counts = counted.calls();
        let expected: Vec<u64> = (0..METHODS).map(|at| u64::from(at <= which)).collect();
        assert_eq!(counts, expected, "call {which} counted at its place");
    }
}

/// A lie naming no method of the trait.
#[cfg(test)]
struct DropsNothing;

#[cfg(test)]
impl Dropped for DropsNothing {
    const METHOD: &'static str = "no method";
}

/// A lie naming one method of the trait.
#[cfg(test)]
struct DropsAttachShader;

#[cfg(test)]
impl Dropped for DropsAttachShader {
    const METHOD: &'static str = "attach_shader";
}

/// Every call through a lie reaches the wrapped implementation's same method with the same arguments, but those of the
/// method the lie names, which reach nothing; a lie naming no method drops nothing.
#[cfg(test)]
#[test]
fn a_lie_drops_its_method_alone() {
    let names = trait_methods(include_str!("../interface.rs"), "pub trait OpenGlEs");
    let lying = Dropping::<LoggedGl, DropsAttachShader> { inner: LoggedGl::default(), lie: core::marker::PhantomData };
    let truthful = Dropping::<LoggedGl, DropsNothing> { inner: LoggedGl::default(), lie: core::marker::PhantomData };
    let bare = LoggedGl::default();
    for (which, name) in names.iter().enumerate() {
        call_one(&lying, &FENCE, which, 3);
        call_one(&truthful, &FENCE, which, 3);
        call_one(&bare, &FENCE, which, 3);
        let reached = bare.taken();
        assert_eq!(truthful.inner().taken(), reached, "{name} reached through a lie naming no method");
        assert_eq!(lying.inner().taken(), if name == "attach_shader" { Vec::new() } else { reached }, "{name} through a lie naming attach_shader");
    }
}

/// `LoggedGl` made on `MakingEgl`'s context: it logs the handles it is made on (the context, then the draw and read
/// surfaces, or none) as its first call.
#[cfg(test)]
impl OnEgl<MakingEgl> for LoggedGl {
    fn new(_egl: &MakingEgl, display: &u32, context: &u32, draw: Option<&u32>, read: Option<&u32>) -> Option<Self> {
        let made = LoggedGl::default();
        made.logged("new", &[format!("{display}"), format!("{context}"), format!("{draw:?}"), format!("{read:?}")]);
        Some(made)
    }
}

/// A lie is made on a context exactly as the implementation it wraps: with the same handles, and none where it is none.
#[cfg(test)]
#[test]
fn a_lie_is_made_as_its_implementation() {
    let egl = MakingEgl::default();
    let made = <Dropping<LoggedGl, DropsNothing> as OnEgl<MakingEgl>>::new(&egl, &1, &300, Some(&400), None).expect("the lie is made");
    assert_eq!(made.inner().taken(), ["new | 1 | 300 | Some(400) | None"]);
}

/// An implementation of `Egl` for the suite's own tests: every call logs what it was given; a config chosen, a context
/// or a pbuffer made is a number of its own (configs 100, 101 and 102 at most; contexts from 300, pbuffers from 400).
#[cfg(test)]
#[derive(Default)]
struct MakingEgl {
    log: std::cell::RefCell<Vec<String>>,
    made: std::cell::Cell<u32>,
}

#[cfg(test)]
impl MakingEgl {
    fn logged(&self, line: String) {
        self.log.borrow_mut().push(line);
    }

    /// A number not made before, from `first`.
    fn make(&self, first: u32) -> u32 {
        let made = self.made.get();
        self.made.set(made + 1);
        first + made
    }
}

/// The configs `MakingEgl` chooses at most.
#[cfg(test)]
const CHOSEN: usize = 3;

#[cfg(test)]
impl Egl for MakingEgl {
    type Config = u32;
    type Context = u32;
    type Display = u32;
    type Surface = u32;

    fn load(_folder: Option<&Path>) -> Option<Self> {
        None
    }

    fn bind_api(&self, api: u32) -> bool {
        self.logged(format!("bind_api {api}"));
        true
    }

    fn choose_config(&self, dpy: &u32, attrib_list: &[i32], configs: &mut [Option<u32>]) -> Option<i32> {
        self.logged(format!("choose_config {dpy} {attrib_list:?} room {}", configs.len()));
        for (number, config) in (100..).zip(configs.iter_mut().take(CHOSEN)) {
            *config = Some(number);
        }
        i32::try_from(configs.len().min(CHOSEN)).ok()
    }

    fn create_context(&self, dpy: &u32, config: &u32, share_context: Option<&u32>, attrib_list: &[i32]) -> Option<u32> {
        self.logged(format!("create_context {dpy} {config} {share_context:?} {attrib_list:?}"));
        Some(self.make(300))
    }

    fn create_pbuffer_surface(&self, dpy: &u32, config: &u32, attrib_list: &[i32]) -> Option<u32> {
        self.logged(format!("create_pbuffer_surface {dpy} {config} {attrib_list:?}"));
        Some(self.make(400))
    }

    fn destroy_context(&self, dpy: &u32, ctx: &u32) -> bool {
        self.logged(format!("destroy_context {dpy} {ctx}"));
        true
    }

    fn destroy_surface(&self, dpy: &u32, surface: &u32) -> bool {
        self.logged(format!("destroy_surface {dpy} {surface}"));
        true
    }

    fn get_config_attrib(&self, dpy: &u32, config: &u32, attribute: i32) -> Option<i32> {
        self.logged(format!("get_config_attrib {dpy} {config} {attribute}"));
        None
    }

    fn get_display(&self) -> Option<u32> {
        self.logged("get_display".to_string());
        None
    }

    fn get_error(&self) -> i32 {
        self.logged("get_error".to_string());
        0
    }

    fn initialize(&self, dpy: &u32) -> Option<(i32, i32)> {
        self.logged(format!("initialize {dpy}"));
        None
    }

    fn make_current(&self, dpy: &u32, draw: Option<&u32>, read: Option<&u32>, ctx: Option<&u32>) -> bool {
        self.logged(format!("make_current {dpy} {draw:?} {read:?} {ctx:?}"));
        true
    }

    fn query_string(&self, dpy: Option<&u32>, name: i32) -> Option<Vec<u8>> {
        self.logged(format!("query_string {dpy:?} {name}"));
        None
    }

    fn query_surface(&self, dpy: &u32, surface: &u32, attribute: i32) -> Option<i32> {
        self.logged(format!("query_surface {dpy} {surface} {attribute}"));
        None
    }

    fn swap_buffers(&self, dpy: &u32, surface: &u32) -> bool {
        self.logged(format!("swap_buffers {dpy} {surface}"));
        true
    }

    fn swap_interval(&self, dpy: &u32, interval: i32) -> bool {
        self.logged(format!("swap_interval {dpy} {interval}"));
        true
    }
}

/// Pools of handles: displays 10 and 11, configs 20 and 21, context 30, surfaces 40 and 41.
#[cfg(test)]
fn pools() -> Handles<MakingEgl> {
    Handles { displays: vec![10, 11], configs: vec![20, 21], contexts: vec![30], surfaces: vec![40, 41], last_display: None }
}

/// `egl_call` of `which` with exactly `numbers` (each taken) over `handles`: the calls it made. Every call first takes
/// three: the display, the attribute list (LISTS) and the room for configs (below 12).
#[cfg(test)]
fn egl_called(which: u64, numbers: &[u64], handles: &mut Handles<MakingEgl>) -> Vec<String> {
    let egl = MakingEgl::default();
    let mut given = numbers.iter().copied();
    egl_call(&egl, handles, which, &mut given);
    assert_eq!(given.next(), None, "every number taken");
    egl.log.take()
}

/// EGL call 0 binds the API the number picks: OpenGL ES (0x30A0), none, then u32::MAX.
#[cfg(test)]
#[test]
fn an_egl_call_binds_each_api() {
    for (number, api) in [(0, 0x30A0), (1, 0), (2, u32::MAX)] {
        assert_eq!(egl_called(0, &[1, 3, 11, number], &mut pools()), [format!("bind_api {api}")]);
    }
}

/// EGL call 1 chooses configs on the display picked (10, then 11) with each attribute list (by the registry's values:
/// EGL_NONE alone, none, EGL_RED_SIZE alone, a width and height of 1, an OpenGL ES 3 context's, a key EGL refuses,
/// values out of range followed by more) and each room from 0 to 11 (12 is 0 again); the first two configs made
/// join the pool, which keeps 32 at most.
#[cfg(test)]
#[test]
fn an_egl_call_chooses_with_each_list_and_room() {
    let lists: [&[i32]; 7] = [&[0x3038], &[], &[0x3024], &[0x3057, 1, 0x3056, 1], &[0x3098, 3, 0x3038], &[0x7FFF_FFFF, -1, 0x3038], &[0x3057, -1, 0x3056, i32::MAX, 0x3038, 5]];
    for (number, list) in (0..).zip(lists) {
        assert_eq!(egl_called(1, &[0, number, 11], &mut pools()), [format!("choose_config 10 {list:?} room 11")]);
    }
    for room in 0..12 {
        assert_eq!(egl_called(1, &[1, 0, room], &mut pools()), [format!("choose_config 11 [12344] room {room}")]);
    }
    assert_eq!(egl_called(1, &[1, 0, 12], &mut pools()), ["choose_config 11 [12344] room 0"]);
    let mut handles = pools();
    let _ = egl_called(1, &[0, 0, 11], &mut handles);
    assert_eq!(handles.configs, [20, 21, 100, 101]);
    let mut handles = pools();
    let _ = egl_called(1, &[0, 0, 1], &mut handles);
    assert_eq!(handles.configs, [20, 21, 100]);
    handles.configs = (0..31).collect();
    let _ = egl_called(1, &[0, 0, 11], &mut handles);
    assert_eq!(handles.configs, (0..31).chain([100]).collect::<Vec<u32>>());
}

/// EGL call 2 makes a context of the config picked, sharing the context picked where the next number is even (and none
/// where it is odd), which joins the pool; with no config, nothing.
#[cfg(test)]
#[test]
fn an_egl_call_makes_a_context() {
    let mut handles = pools();
    assert_eq!(egl_called(2, &[0, 0, 0, 1, 0, 0], &mut handles), ["create_context 10 21 Some(30) [12344]"]);
    assert_eq!(handles.contexts, [30, 300]);
    let mut handles = pools();
    assert_eq!(egl_called(2, &[1, 4, 0, 0, 1], &mut handles), ["create_context 11 20 None [12440, 3, 12344]"]);
    assert_eq!(handles.contexts, [30, 300]);
    let mut handles = pools();
    handles.configs.clear();
    assert_eq!(egl_called(2, &[0, 0, 0], &mut handles), Vec::<String>::new());
    assert_eq!(handles.contexts, [30]);
}

/// EGL call 3 makes a pbuffer of the config picked with the list picked, which joins the pool; calls 4 and 5 destroy
/// the context and the surface picked (none where there is none to pick).
#[cfg(test)]
#[test]
fn an_egl_call_makes_and_destroys() {
    let mut handles = pools();
    assert_eq!(egl_called(3, &[0, 4, 0, 1], &mut handles), ["create_pbuffer_surface 10 21 [12440, 3, 12344]"]);
    assert_eq!(handles.surfaces, [40, 41, 400]);
    assert_eq!(egl_called(4, &[1, 0, 0, 0], &mut pools()), ["destroy_context 11 30"]);
    assert_eq!(egl_called(5, &[0, 0, 0, 1], &mut pools()), ["destroy_surface 10 41"]);
    let mut handles = pools();
    handles.surfaces.clear();
    assert_eq!(egl_called(5, &[0, 0, 0], &mut handles), Vec::<String>::new());
}

/// EGL call 6 asks the config picked for each attribute (EGL_RED_SIZE, EGL_NONE, 0, -1); calls 7 to 9 ask for the
/// display, the error and to initialize the display picked.
#[cfg(test)]
#[test]
fn an_egl_call_asks() {
    for (number, attribute) in [(0, 0x3024), (1, 0x3038), (2, 0), (3, -1)] {
        assert_eq!(egl_called(6, &[0, 0, 0, 1, number], &mut pools()), [format!("get_config_attrib 10 21 {attribute}")]);
    }
    assert_eq!(egl_called(7, &[0, 0, 0], &mut pools()), ["get_display"]);
    assert_eq!(egl_called(8, &[0, 0, 0], &mut pools()), ["get_error"]);
    assert_eq!(egl_called(9, &[1, 0, 0], &mut pools()), ["initialize 11"]);
}

/// EGL call 10 makes current the draw surface, read surface and context picked, each kept where the number after it
/// is even.
#[cfg(test)]
#[test]
fn an_egl_call_makes_current() {
    assert_eq!(egl_called(10, &[0, 0, 0, 1, 0, 0, 1, 0, 0], &mut pools()), ["make_current 10 Some(41) None Some(30)"]);
    assert_eq!(egl_called(10, &[0, 0, 0, 0, 1, 1, 0, 0, 1], &mut pools()), ["make_current 10 None Some(41) None"]);
}

/// EGL call 11 asks for each string (EGL_VENDOR, EGL_EXTENSIONS, 0) of the display where the next number is even and of
/// none where it is odd; call 12 asks the surface picked for each attribute (EGL_WIDTH, 0); call 13 swaps the surface
/// picked; every other number sets each interval (0, 1, -1).
#[cfg(test)]
#[test]
fn an_egl_call_queries_and_swaps() {
    for (number, name) in [(0, 0x3053), (1, 0x3055), (2, 0)] {
        assert_eq!(egl_called(11, &[0, 0, 0, 0, number], &mut pools()), [format!("query_string Some(10) {name}")]);
    }
    assert_eq!(egl_called(11, &[0, 0, 0, 1, 0], &mut pools()), ["query_string None 12371"]);
    for (number, attribute) in [(0, 0x3057), (1, 0)] {
        assert_eq!(egl_called(12, &[0, 0, 0, 1, number], &mut pools()), [format!("query_surface 10 41 {attribute}")]);
    }
    assert_eq!(egl_called(13, &[0, 0, 0, 0], &mut pools()), ["swap_buffers 10 40"]);
    for (which, number, interval) in [(14, 0, 0), (15, 1, 1), (99, 2, -1)] {
        assert_eq!(egl_called(which, &[1, 0, 0, number], &mut pools()), [format!("swap_interval 11 {interval}")]);
    }
}

/// Past KEPT contexts or surfaces, the oldest is destroyed (the context once none is current) and leaves the pool.
#[cfg(test)]
#[test]
fn an_egl_call_keeps_eight_of_each() {
    let mut handles = pools();
    handles.contexts = (30..38).collect();
    let made = egl_called(2, &[0, 0, 0, 0, 1], &mut handles);
    assert_eq!(made, ["create_context 10 20 None [12344]", "make_current 10 None None None", "destroy_context 10 30"]);
    assert_eq!(handles.contexts, (31..38).chain([300]).collect::<Vec<u32>>());
    handles.surfaces = (40..48).collect();
    let made = egl_called(3, &[1, 0, 0, 0], &mut handles);
    assert_eq!(made, ["create_pbuffer_surface 11 20 [12344]", "destroy_surface 11 40"]);
    assert_eq!(handles.surfaces, (41..48).chain([400]).collect::<Vec<u32>>());
}

/// Every EGL call through the counting wrapper reaches the wrapped implementation with its arguments and is counted at
/// the method's place in the trait (read from the interface file's own text) alone.
#[cfg(test)]
#[test]
fn every_egl_call_is_counted_at_its_place() {
    let names = trait_methods(include_str!("../../egl/interface.rs"), "pub trait Egl");
    assert_eq!(names.len(), EGL_TRAIT_METHODS);
    let egl = MakingEgl::default();
    let counted = CountedEgl::new(&egl);
    let calls: [(&str, &str, &dyn Fn()); 15] = [
        ("bind_api", "bind_api 5", &|| {
            let _ = counted.bind_api(5);
        }),
        ("choose_config", "choose_config 1 [2] room 3", &|| {
            let _ = counted.choose_config(&1, &[2], &mut [None; 3]);
        }),
        ("create_context", "create_context 1 2 Some(3) [4]", &|| {
            let _ = counted.create_context(&1, &2, Some(&3), &[4]);
        }),
        ("create_pbuffer_surface", "create_pbuffer_surface 1 2 [3]", &|| {
            let _ = counted.create_pbuffer_surface(&1, &2, &[3]);
        }),
        ("destroy_context", "destroy_context 1 2", &|| {
            let _ = counted.destroy_context(&1, &2);
        }),
        ("destroy_surface", "destroy_surface 1 2", &|| {
            let _ = counted.destroy_surface(&1, &2);
        }),
        ("get_config_attrib", "get_config_attrib 1 2 3", &|| {
            let _ = counted.get_config_attrib(&1, &2, 3);
        }),
        ("get_display", "get_display", &|| {
            let _ = counted.get_display();
        }),
        ("get_error", "get_error", &|| {
            let _ = counted.get_error();
        }),
        ("initialize", "initialize 1", &|| {
            let _ = counted.initialize(&1);
        }),
        ("make_current", "make_current 1 Some(2) Some(3) Some(4)", &|| {
            let _ = counted.make_current(&1, Some(&2), Some(&3), Some(&4));
        }),
        ("query_string", "query_string Some(1) 2", &|| {
            let _ = counted.query_string(Some(&1), 2);
        }),
        ("query_surface", "query_surface 1 2 3", &|| {
            let _ = counted.query_surface(&1, &2, 3);
        }),
        ("swap_buffers", "swap_buffers 1 2", &|| {
            let _ = counted.swap_buffers(&1, &2);
        }),
        ("swap_interval", "swap_interval 1 2", &|| {
            let _ = counted.swap_interval(&1, 2);
        }),
    ];
    for (place, (name, line, call)) in calls.iter().enumerate() {
        assert_eq!(names[place], *name, "the trait's method at place {place}");
        call();
        assert_eq!(egl.log.take(), [*line], "{name} reached with its arguments");
        let expected: Vec<u64> = (0..EGL_TRAIT_METHODS).map(|at| u64::from(at <= place)).collect();
        assert_eq!(counted.calls(), expected, "{name} counted at its place");
    }
}

/// One call of the fuzzing: number 0 is EGL's first method (and 172, past every method of both traits, is again);
/// 15 + k OpenGL ES's method k, on the second context for an even next number and the first for an odd one, with the
/// fence the next picks and the seed the next halves; with no fence, no call.
#[cfg(test)]
#[test]
fn a_fuzz_call_is_the_method_picked() {
    let names = trait_methods(include_str!("../interface.rs"), "pub trait OpenGlEs");
    let place = |name: &str| u64::try_from(names.iter().position(|listed| listed == name).expect("a method of the trait")).expect("a place of 64 bits");
    let egl = MakingEgl::default();
    let (first, second) = (LoggedGl::default(), LoggedGl::default());
    let mut handles = pools();
    let mut call = |numbers: &[u64], fences: &[usize]| {
        let mut given = numbers.iter().copied();
        let made = fuzz_call(&egl, &mut handles, [&first, &second], fences, &mut given);
        assert_eq!(given.next(), None, "every number taken");
        made
    };
    assert!(!call(&[0, 1, 3, 11, 2], &[7, 8]));
    assert!(!call(&[172, 1, 3, 11, 0], &[7, 8]));
    assert_eq!(egl.log.take(), ["bind_api 4294967295", "bind_api 12448"]);
    // Seed 5 picks WORDS' first value (place 0), seed 6 its fifth (place 4, GL_ARRAY_BUFFER).
    assert!(call(&[15 + place("attach_shader"), 0, 1, 10], &[7, 8]));
    assert_eq!((first.taken(), second.taken()), (Vec::new(), vec!["attach_shader | u32 0 | u32 34962".to_string()]));
    assert!(call(&[15 + place("delete_sync"), 1, 1, 0], &[7, 8]));
    assert_eq!((first.taken(), second.taken()), (vec!["delete_sync | fence 8".to_string()], Vec::new()));
    assert!(!call(&[15 + place("attach_shader"), 0], &[]));
    assert_eq!((first.taken(), second.taken(), egl.log.take()), (Vec::new(), Vec::new(), Vec::new()));
}

/// The nanoseconds each of `times` calls takes, timed together.
fn timed(times: u32, mut call: impl FnMut()) -> f64 {
    let start = std::time::Instant::now();
    for _ in 0..times {
        call();
    }
    per_call(start.elapsed(), times)
}

/// The nanoseconds each of `times` calls took, of `elapsed` for all.
fn per_call(elapsed: std::time::Duration, times: u32) -> f64 {
    elapsed.as_secs_f64() * 1e9 / f64::from(times)
}

/// Whether a cost was measured: a finite time above none.
fn measured(cost: f64) -> bool {
    cost.is_finite() && cost > 0.0
}

/// What a draw costs: a triangle drawn `draws` times over the 4 by 4 pixel buffer with one enabled attribute, against
/// a call the library answers at once (glGetError) and a read of one attribute's state (glGetVertexAttribiv, which
/// the per-draw check makes twice per enabled attribute and once per other one).
pub fn draw_costs<E: Egl, G: OnEgl<E>>(folder: Option<&Path>, draws: u32) -> [f64; 3] {
    let made = make::<E, G>(folder, &CONTEXT_ES3);
    let gl = &made.gl;
    let vertex = compiled(gl, gl::VERTEX_SHADER, "#version 300 es\nlayout(location = 0) in vec2 at;\nvoid main() { gl_Position = vec4(at, 0.0, 1.0); }\n");
    let fragment = compiled(gl, gl::FRAGMENT_SHADER, "#version 300 es\nprecision mediump float;\nout vec4 drawn;\nvoid main() { drawn = vec4(1.0); }\n");
    let program = gl.create_program();
    gl.attach_shader(program, vertex);
    gl.attach_shader(program, fragment);
    gl.link_program(program);
    gl.use_program(program);
    let mut buffers = [0_u32];
    gl.gen_buffers(&mut buffers);
    gl.bind_buffer(gl::ARRAY_BUFFER, buffers[0]);
    let corners: [f32; 6] = [-1.0, -1.0, 3.0, -1.0, -1.0, 3.0];
    let triangle: Vec<u8> = corners.iter().flat_map(|value| value.to_ne_bytes()).collect();
    gl.buffer_data(gl::ARRAY_BUFFER, i64::try_from(triangle.len()).unwrap_or(0), Some(&triangle), gl::STATIC_DRAW);
    gl.enable_vertex_attrib_array(0);
    gl.vertex_attrib_pointer(0, 2, gl::FLOAT, false, 0, 0);
    gl.viewport(0, 0, SIDE, SIDE);
    gl.finish();
    let draw = timed(draws, || gl.draw_arrays(gl::TRIANGLES, 0, 3));
    gl.finish();
    assert_eq!(gl.get_error(), gl::NO_ERROR);
    // The draws timed drew: every pixel of the buffer is the program's white.
    let mut read = vec![0_u8; IMAGE];
    gl.read_pixels(0, 0, SIDE, SIDE, gl::RGBA, gl::UNSIGNED_BYTE, PixelPack::Bytes(&mut read));
    assert!(read.iter().all(|byte| *byte == u8::MAX), "the draws timed drew the triangle over the buffer: {read:?}");
    let answered = timed(draws, || {
        let _ = gl.get_error();
    });
    let mut room = [0_i32; 4];
    let state = timed(draws, || gl.get_vertex_attribiv(0, gl::VERTEX_ATTRIB_ARRAY_ENABLED, &mut room));
    [draw, answered, state]
}

/// Prints `draw_costs` for WCONTAINERS_MEASURE_DRAWS draws (`MEASURE_DRAWS` where it names none), five times.
pub fn measure_from_the_environment<E: Egl, G: OnEgl<E>>(folder: Option<&Path>) {
    let draws = u32::try_from(given("WCONTAINERS_MEASURE_DRAWS", MEASURE_DRAWS)).expect("WCONTAINERS_MEASURE_DRAWS fits 32 bits");
    let made = make::<E, G>(folder, &CONTEXT_ES3);
    let mut most = [0_i32];
    made.gl.get_integerv(gl::MAX_VERTEX_ATTRIBS, &mut most);
    for round in 0..5 {
        let [draw, answered, state] = draw_costs::<E, G>(folder, draws);
        assert!(measured(draw), "the draw's cost measured: {draw}");
        assert!(measured(answered), "glGetError's cost measured: {answered}");
        assert!(measured(state), "glGetVertexAttribiv's cost measured: {state}");
        println!("MEASURE round {round} draws {draws} attributes {}: draw {draw:.0} ns, glGetError {answered:.0} ns, glGetVertexAttribiv {state:.0} ns", most[0]);
    }
}

/// `triangle_made` refuses names that are not their objects: over an implementation that answers nothing (each answer
/// left as the caller wrote it), the program is not a linked one.
#[cfg(test)]
#[test]
#[should_panic(expected = "the program is linked")]
fn names_not_their_objects_are_refused() {
    triangle_made(&LoggedGl::default(), [1, 2, 3, 4, 5]);
}

/// A call is told refused given the foreign display only where it was given that display (not another, not none where
/// there is none) and the count of refusals rose (by one; not where it stayed).
#[cfg(test)]
#[test]
fn a_refusal_given_the_foreign_display_is_told() {
    let (foreign, other) = (7_u32, 8_u32);
    let told = [
        refused_given(Some(&foreign), Some(&foreign), 1, 2),
        refused_given(Some(&foreign), Some(&foreign), 2, 2),
        refused_given(Some(&other), Some(&foreign), 1, 2),
        refused_given::<u32>(None, None, 1, 2),
        refused_given(Some(&foreign), Some(&foreign), 2, 1),
    ];
    assert_eq!(told, [true, false, false, false, false]);
}

/// The EGL versions the suite runs on are 1.4 and every later 1.x (1.5, 1.6, the largest minor version); 1.3, a 2.0, a
/// 0.4 and a 0.x of the largest minor version are not.
#[cfg(test)]
#[test]
fn egl_is_new_enough_from_1_4() {
    let versions = [(1, 3), (1, 4), (1, 5), (1, 6), (1, i32::MAX), (2, 0), (2, 4), (0, 4), (0, i32::MAX)];
    let judged: Vec<bool> = versions.iter().map(|&(major, minor)| egl_is_new_enough(major, minor)).collect();
    assert_eq!(judged, [false, true, true, true, true, false, false, false, false]);
}

/// Counts of the first context alone: the first context asked about is counted, every other is 0 (asked again, the
/// first is still counted).
#[cfg(test)]
#[test]
fn only_the_first_context_is_counted() {
    let (first, second) = (7_u64, 9_u64);
    let count: fn(&u64) -> u64 = |context| *context;
    assert_eq!([first_context_only(&first, count), first_context_only(&second, count), first_context_only(&first, count)], [7, 0, 7]);
}

/// The anisotropy promised is at least 2: 2 and 16 are, 1.5 and not a number are not.
#[cfg(test)]
#[test]
fn anisotropy_is_promised_from_2() {
    let judged: Vec<bool> = [1.5, 2.0, 16.0, f32::NAN].into_iter().map(anisotropy_is_promised).collect();
    assert_eq!(judged, [false, true, true, false]);
}

/// A call's cost is the time over the calls in nanoseconds: 3 ms over 1000 calls is 3000 ns, 1 s over 4 is 250 ms.
#[cfg(test)]
#[test]
fn a_cost_is_the_time_over_the_calls() {
    assert_eq!(per_call(std::time::Duration::from_millis(3), 1000).to_bits(), 3000.0_f64.to_bits());
    assert_eq!(per_call(std::time::Duration::from_secs(1), 4).to_bits(), 250_000_000.0_f64.to_bits());
}

/// A cost is measured when finite and above none: 1 ns is; none, below none, infinity and not a number are not.
#[cfg(test)]
#[test]
fn a_cost_is_measured_when_finite_and_above_none() {
    let judged: Vec<bool> = [1.0, 0.0, -1.0, f64::INFINITY, f64::NAN].into_iter().map(measured).collect();
    assert_eq!(judged, [true, false, false, false, false]);
}

/// The errors drained are those before the first GL_NO_ERROR, each read once and none after it.
#[cfg(test)]
#[test]
fn errors_are_drained_to_the_first_none() {
    for (errors, count) in [(vec![gl::NO_ERROR, gl::INVALID_ENUM], 0), (vec![gl::INVALID_ENUM, gl::INVALID_VALUE, gl::NO_ERROR, gl::INVALID_ENUM], 2)] {
        let mut given = errors.into_iter();
        assert_eq!(drained(|| given.next().unwrap_or(gl::NO_ERROR)), count);
        assert_eq!(given.next(), Some(gl::INVALID_ENUM), "nothing read past the first GL_NO_ERROR");
    }
}

/// A command is told where it answered with none of its extensions named, and where it was silent with one named: of
/// five commands, the one answering with neither of its two extensions named and the one silent with its one named.
#[cfg(test)]
#[test]
fn a_command_answering_unlike_its_naming_is_told() {
    let calls: [ExtensionCall; 5] = [
        ("answers named", &["GL_A"], true),
        ("answers unnamed", &["GL_B", "GL_C"], true),
        ("silent unnamed", &["GL_B"], false),
        ("answers one named", &["GL_C", "GL_A"], true),
        ("silent named", &["GL_B", "GL_A"], false),
    ];
    let named = |wanted: &[&str]| wanted.contains(&"GL_A");
    assert_eq!(answered_unlike_named(&calls, &named), ["answers unnamed", "silent named"]);
}

/// A refusal names a command where its panic's message holds the command's name as `Debug` writes it; a message
/// naming another command, a panic of no message and no panic do not.
#[cfg(test)]
#[test]
fn a_refusal_names_its_command() {
    let panicked = |message: &str| -> std::thread::Result<()> { Err(Box::new(message.to_string())) };
    assert!(panicked_naming(panicked("commands: [\"clip_control_ext\"]"), "clip_control_ext"));
    assert!(!panicked_naming(panicked("commands: [\"polygon_offset_clamp_ext\"]"), "clip_control_ext"));
    assert!(!panicked_naming(panicked("commands: [clip_control_ext]"), "clip_control_ext"));
    assert!(!panicked_naming(Err(Box::new(7_u8)), "clip_control_ext"));
    assert!(!panicked_naming(Ok(()), "clip_control_ext"));
}

/// The interface's extension commands, read from its text: the twelve methods gated by an extension, by name.
#[cfg(test)]
#[test]
fn the_extension_commands_are_the_interfaces() {
    let expected = [
        "blend_equation_separatei_oes",
        "blend_func_separatei_oes",
        "clip_control_ext",
        "color_maski_oes",
        "disablei_oes",
        "enablei_oes",
        "get_query_objectui64v_ext",
        "get_queryiv_ext",
        "polygon_mode_angle",
        "polygon_offset_clamp_ext",
        "provoking_vertex_angle",
        "query_counter_ext",
    ];
    assert_eq!(extension_commands(), expected);
}

/// The hidden extensions' names, by any form `names` reads, become the name of no extension; other answers are kept.
#[cfg(test)]
#[test]
fn hidden_extensions_name_none() {
    let hide = ["GL_EXT_clip_control", "GL_OES_draw_buffers_indexed"];
    assert_eq!(hidden(Some(b"GL_EXT_clip_control".to_vec()), &hide), Some(b"GL_WCONTAINERS_hidden".to_vec()));
    assert_eq!(hidden(Some(b"EXT_clip_control".to_vec()), &hide), Some(b"GL_WCONTAINERS_hidden".to_vec()));
    assert_eq!(hidden(Some(b"GL_OES_draw_buffers_indexed".to_vec()), &hide), Some(b"GL_WCONTAINERS_hidden".to_vec()));
    assert_eq!(hidden(Some(b"GL_EXT_polygon_offset_clamp".to_vec()), &hide), Some(b"GL_EXT_polygon_offset_clamp".to_vec()));
    assert_eq!(hidden(None, &hide), None);
    assert_eq!(hidden(Some(b"GL_EXT_clip_control".to_vec()), &[]), Some(b"GL_EXT_clip_control".to_vec()));
}

#[macro_export]
macro_rules! tests {
    ($egl:ty, $gl:ty, $folder:expr, $gl_refusals:expr, $egl_refusals:expr) => {
        fn counts() -> $crate::Counts<$egl, $gl> {
            $crate::Counts { gl: $gl_refusals, egl: $egl_refusals }
        }

        /// The counts of a lying implementation: those of the one it forwards to.
        fn lying_counts<L: $crate::Dropped>() -> $crate::Counts<$egl, $crate::Dropping<$gl, L>> {
            $crate::Counts { gl: |lying| ($gl_refusals)(lying.inner()), egl: $egl_refusals }
        }

        /// Counts that lie: the implementation's own refusals of OpenGL ES calls never counted.
        fn no_gl_counts() -> $crate::Counts<$egl, $gl> {
            $crate::Counts { gl: |_| 0, egl: $egl_refusals }
        }

        /// Counts that lie: the library's own refusals of EGL calls never counted.
        fn no_egl_counts() -> $crate::Counts<$egl, $gl> {
            $crate::Counts { gl: $gl_refusals, egl: |_| 0 }
        }

        /// Counts that lie: the refusals of every context but the first asked about never counted.
        fn first_context_counts() -> $crate::Counts<$egl, $gl> {
            $crate::Counts { gl: |gl| $crate::first_context_only(gl, $gl_refusals), egl: $egl_refusals }
        }

        /// Runs `body` (a suite function over a lie) as the test `name` in a process of its own (the runner of the module
        /// beside the one the macro is called in), which must end by a panic of the suite's own file: the suite function
        /// refused the lie.
        fn refused(name: &str, body: impl FnOnce()) {
            let name = $crate::test_name(module_path!(), name);
            let mark = format!("LIE NOT REFUSED {name}");
            if super::own_process::started_for(&name) {
                body();
                println!("{mark}");
                return;
            }
            match super::own_process::held_alone(&name, &[], &mark, std::time::Duration::from_secs($crate::LIE_SECONDS)) {
                Ok(_) => panic!("{name}: the lie was not refused"),
                Err(problem) => assert!(problem.contains("panicked at crates/opengl-es/conformance/suite.rs:"), "{name}: refused by a panic of the suite: {problem}"),
            }
        }

        #[test]
        fn draws_and_reads_back_refuses_a_lie() {
            refused("draws_and_reads_back_refuses_a_lie", || $crate::draws_and_reads_back::<$egl, $crate::Dropping<$gl, $crate::lies::ReadsNoPixels>>($folder.as_deref()));
        }

        #[test]
        fn refuses_pixels_past_what_was_given_refuses_a_lie() {
            refused("refuses_pixels_past_what_was_given_refuses_a_lie", || $crate::refuses_pixels_past_what_was_given::<$egl, $gl>($folder.as_deref(), &no_gl_counts()));
        }

        #[test]
        fn refuses_vertex_reads_without_a_buffer_refuses_a_lie() {
            refused("refuses_vertex_reads_without_a_buffer_refuses_a_lie", || $crate::refuses_vertex_reads_without_a_buffer::<$egl, $gl>($folder.as_deref(), &no_gl_counts()));
        }

        #[test]
        fn counts_are_the_slices_refuses_a_lie() {
            refused("counts_are_the_slices_refuses_a_lie", || $crate::counts_are_the_slices::<$egl, $gl>($folder.as_deref(), &no_gl_counts()));
        }

        #[test]
        fn counts_reach_only_the_slices_refuses_a_lie() {
            refused("counts_reach_only_the_slices_refuses_a_lie", || $crate::counts_reach_only_the_slices::<$egl, $crate::Dropping<$gl, $crate::lies::MakesNoBuffers>>($folder.as_deref(), &lying_counts()));
        }

        #[test]
        fn rooms_keep_calls_inside_refuses_a_lie() {
            refused("rooms_keep_calls_inside_refuses_a_lie", || $crate::rooms_keep_calls_inside::<$egl, $gl>($folder.as_deref(), &no_gl_counts()));
        }

        #[test]
        fn fences_are_the_contexts_own_refuses_a_lie() {
            refused("fences_are_the_contexts_own_refuses_a_lie", || $crate::fences_are_the_contexts_own::<$egl, $gl>($folder.as_deref(), &no_gl_counts()));
        }

        #[test]
        fn egl_handles_are_the_librarys_own_refuses_a_lie() {
            refused("egl_handles_are_the_librarys_own_refuses_a_lie", || $crate::egl_handles_are_the_librarys_own::<$egl, $gl>($folder.as_deref(), &no_egl_counts()));
        }

        #[test]
        fn robust_access_is_forced_refuses_a_lie() {
            refused("robust_access_is_forced_refuses_a_lie", || $crate::robust_access_is_forced::<$egl, $crate::Dropping<$gl, $crate::lies::GetsNoIntegers>>($folder.as_deref()));
        }

        #[test]
        fn extensions_answer_only_when_named_refuses_a_lie() {
            refused("extensions_answer_only_when_named_refuses_a_lie", || $crate::extensions_answer_only_when_named::<$egl, $crate::Dropping<$gl, $crate::lies::NamesNoExtension>>($folder.as_deref()));
        }

        #[test]
        fn stencil_faces_are_separate_refuses_a_lie() {
            refused("stencil_faces_are_separate_refuses_a_lie", || $crate::stencil_faces_are_separate::<$egl, $crate::Dropping<$gl, $crate::lies::SetsNoStencil>>($folder.as_deref(), &lying_counts()));
        }

        #[test]
        fn extension_values_are_taken_refuses_a_lie() {
            refused("extension_values_are_taken_refuses_a_lie", || $crate::extension_values_are_taken::<$egl, $crate::Dropping<$gl, $crate::lies::GetsNoFloats>>($folder.as_deref(), &lying_counts()));
        }

        #[test]
        fn fuzz_from_the_environment_refuses_a_lie() {
            refused("fuzz_from_the_environment_refuses_a_lie", || $crate::fuzz_from_the_environment::<$egl, $gl>($folder.as_deref(), &no_gl_counts()));
        }

        #[test]
        fn fuzz_from_the_environment_refuses_a_lie_of_the_second_context() {
            refused("fuzz_from_the_environment_refuses_a_lie_of_the_second_context", || $crate::fuzz_from_the_environment::<$egl, $gl>($folder.as_deref(), &first_context_counts()));
        }

        /// Each extension command's own lie (it answers while its extensions are hidden) is refused, by a panic naming
        /// that command: the commands refused are every extension command of the interface.
        #[test]
        fn extensions_answer_only_when_named_refuses_each_commands_lie() {
            assert_eq!($crate::commands_refused::<$egl, $gl>($folder.as_deref()), $crate::extension_commands());
        }

        #[test]
        fn fuzz_from_the_environment_refuses_a_lie_of_egl() {
            refused("fuzz_from_the_environment_refuses_a_lie_of_egl", || $crate::fuzz_from_the_environment::<$egl, $gl>($folder.as_deref(), &no_egl_counts()));
        }

        /// Each object of the query test's triangles left undeleted is told (the four lies of deletion).
        #[test]
        fn query_results_wait_refuses_a_vertex_array_left() {
            refused("query_results_wait_refuses_a_vertex_array_left", || $crate::query_results_wait::<$egl, $crate::Dropping<$gl, $crate::lies::DeletesNoVertexArrays>>($folder.as_deref()));
        }

        #[test]
        fn query_results_wait_refuses_a_program_left() {
            refused("query_results_wait_refuses_a_program_left", || $crate::query_results_wait::<$egl, $crate::Dropping<$gl, $crate::lies::DeletesNoPrograms>>($folder.as_deref()));
        }

        #[test]
        fn query_results_wait_refuses_a_shader_left() {
            refused("query_results_wait_refuses_a_shader_left", || $crate::query_results_wait::<$egl, $crate::Dropping<$gl, $crate::lies::DeletesNoShaders>>($folder.as_deref()));
        }

        #[test]
        fn query_results_wait_refuses_a_buffer_left() {
            refused("query_results_wait_refuses_a_buffer_left", || $crate::query_results_wait::<$egl, $crate::Dropping<$gl, $crate::lies::DeletesNoBuffers>>($folder.as_deref()));
        }

        #[test]
        fn measure_from_the_environment_refuses_a_lie() {
            refused("measure_from_the_environment_refuses_a_lie", || $crate::measure_from_the_environment::<$egl, $crate::Dropping<$gl, $crate::lies::ReadsNoPixels>>($folder.as_deref()));
        }

        #[test]
        fn query_results_wait_refuses_a_lie() {
            refused("query_results_wait_refuses_a_lie", || $crate::query_results_wait::<$egl, $crate::Dropping<$gl, $crate::lies::ReadsNoQuery>>($folder.as_deref()));
        }

        #[test]
        fn every_method_is_called_refuses_a_lie() {
            refused("every_method_is_called_refuses_a_lie", || $crate::every_method_is_called::<$egl, $crate::Dropping<$gl, $crate::lies::GivesNoString>>($folder.as_deref(), $crate::EVERY_METHOD_ROUNDS));
        }

        #[test]
        fn draws_and_reads_back() {
            $crate::draws_and_reads_back::<$egl, $gl>($folder.as_deref());
        }

        #[test]
        fn refuses_pixels_past_what_was_given() {
            $crate::refuses_pixels_past_what_was_given::<$egl, $gl>($folder.as_deref(), &counts());
        }

        #[test]
        fn refuses_vertex_reads_without_a_buffer() {
            $crate::refuses_vertex_reads_without_a_buffer::<$egl, $gl>($folder.as_deref(), &counts());
        }

        #[test]
        fn counts_are_the_slices() {
            $crate::counts_are_the_slices::<$egl, $gl>($folder.as_deref(), &counts());
        }

        #[test]
        fn counts_reach_only_the_slices() {
            $crate::counts_reach_only_the_slices::<$egl, $gl>($folder.as_deref(), &counts());
        }

        #[test]
        fn rooms_keep_calls_inside() {
            $crate::rooms_keep_calls_inside::<$egl, $gl>($folder.as_deref(), &counts());
        }

        #[test]
        fn fences_are_the_contexts_own() {
            $crate::fences_are_the_contexts_own::<$egl, $gl>($folder.as_deref(), &counts());
        }

        #[test]
        fn egl_handles_are_the_librarys_own() {
            $crate::egl_handles_are_the_librarys_own::<$egl, $gl>($folder.as_deref(), &counts());
        }

        #[test]
        fn robust_access_is_forced() {
            $crate::robust_access_is_forced::<$egl, $gl>($folder.as_deref());
        }

        #[test]
        fn extensions_answer_only_when_named() {
            $crate::extensions_answer_only_when_named::<$egl, $gl>($folder.as_deref());
        }

        #[test]
        fn stencil_faces_are_separate() {
            $crate::stencil_faces_are_separate::<$egl, $gl>($folder.as_deref(), &counts());
        }

        #[test]
        fn extension_values_are_taken() {
            $crate::extension_values_are_taken::<$egl, $gl>($folder.as_deref(), &counts());
        }

        #[test]
        fn fuzz_from_the_environment() {
            $crate::fuzz_from_the_environment::<$egl, $gl>($folder.as_deref(), &counts());
        }

        #[test]
        fn measure_from_the_environment() {
            $crate::measure_from_the_environment::<$egl, $gl>($folder.as_deref());
        }

        #[test]
        fn query_results_wait() {
            $crate::query_results_wait::<$egl, $gl>($folder.as_deref());
        }

        #[test]
        fn every_method_is_called() {
            $crate::every_method_is_called::<$egl, $gl>($folder.as_deref(), $crate::EVERY_METHOD_ROUNDS);
        }
    };
}

/// An implementation of `OpenGlEs` whose every call that reaches one of the wrapped implementation's methods is counted,
/// by the method's place in the trait.
pub struct CountedGl<'a, G> {
    inner: &'a G,
    calls: Vec<std::cell::Cell<u64>>,
}

impl<'a, G> CountedGl<'a, G> {
    /// `inner` with no call counted.
    pub fn new(inner: &'a G) -> Self {
        CountedGl { inner, calls: (0..157).map(|_| std::cell::Cell::new(0)).collect() }
    }

    fn reached(&self, at: usize) {
        if let Some(count) = self.calls.get(at) {
            count.set(count.get() + 1);
        }
    }

    /// The calls that reached each method, by its place in the trait.
    pub fn calls(&self) -> Vec<u64> {
        self.calls.iter().map(std::cell::Cell::get).collect()
    }
}

impl<G: OpenGlEs> OpenGlEs for CountedGl<'_, G> {
    type Fence = G::Fence;

    fn active_texture(&self, texture: u32) {
        self.reached(0);
        self.inner.active_texture(texture)
    }

    fn attach_shader(&self, program: u32, shader: u32) {
        self.reached(1);
        self.inner.attach_shader(program, shader)
    }

    fn begin_query(&self, target: u32, id: u32) {
        self.reached(2);
        self.inner.begin_query(target, id)
    }

    fn begin_transform_feedback(&self, primitive_mode: u32) {
        self.reached(3);
        self.inner.begin_transform_feedback(primitive_mode)
    }

    fn bind_buffer(&self, target: u32, buffer: u32) {
        self.reached(4);
        self.inner.bind_buffer(target, buffer)
    }

    fn bind_buffer_base(&self, target: u32, index: u32, buffer: u32) {
        self.reached(5);
        self.inner.bind_buffer_base(target, index, buffer)
    }

    fn bind_buffer_range(&self, target: u32, index: u32, buffer: u32, offset: i64, size: i64) {
        self.reached(6);
        self.inner.bind_buffer_range(target, index, buffer, offset, size)
    }

    fn bind_framebuffer(&self, target: u32, framebuffer: u32) {
        self.reached(7);
        self.inner.bind_framebuffer(target, framebuffer)
    }

    fn bind_renderbuffer(&self, target: u32, renderbuffer: u32) {
        self.reached(8);
        self.inner.bind_renderbuffer(target, renderbuffer)
    }

    fn bind_sampler(&self, unit: u32, sampler: u32) {
        self.reached(9);
        self.inner.bind_sampler(unit, sampler)
    }

    fn bind_texture(&self, target: u32, texture: u32) {
        self.reached(10);
        self.inner.bind_texture(target, texture)
    }

    fn bind_vertex_array(&self, array: u32) {
        self.reached(11);
        self.inner.bind_vertex_array(array)
    }

    fn blend_color(&self, red: f32, green: f32, blue: f32, alpha: f32) {
        self.reached(12);
        self.inner.blend_color(red, green, blue, alpha)
    }

    fn blend_equation_separate(&self, mode_rgb: u32, mode_alpha: u32) {
        self.reached(13);
        self.inner.blend_equation_separate(mode_rgb, mode_alpha)
    }

    fn blend_func_separate(&self, sfactor_rgb: u32, dfactor_rgb: u32, sfactor_alpha: u32, dfactor_alpha: u32) {
        self.reached(14);
        self.inner.blend_func_separate(sfactor_rgb, dfactor_rgb, sfactor_alpha, dfactor_alpha)
    }

    fn blit_framebuffer(&self, src_x0: i32, src_y0: i32, src_x1: i32, src_y1: i32, dst_x0: i32, dst_y0: i32, dst_x1: i32, dst_y1: i32, mask: u32, filter: u32) {
        self.reached(15);
        self.inner.blit_framebuffer(src_x0, src_y0, src_x1, src_y1, dst_x0, dst_y0, dst_x1, dst_y1, mask, filter)
    }

    fn buffer_data(&self, target: u32, size: i64, data: Option<&[u8]>, usage: u32) {
        self.reached(16);
        self.inner.buffer_data(target, size, data, usage)
    }

    fn buffer_sub_data(&self, target: u32, offset: i64, data: &[u8]) {
        self.reached(17);
        self.inner.buffer_sub_data(target, offset, data)
    }

    fn check_framebuffer_status(&self, target: u32) -> u32 {
        self.reached(18);
        self.inner.check_framebuffer_status(target)
    }

    fn clear_bufferfi(&self, buffer: u32, drawbuffer: i32, depth: f32, stencil: i32) {
        self.reached(19);
        self.inner.clear_bufferfi(buffer, drawbuffer, depth, stencil)
    }

    fn clear_bufferfv(&self, buffer: u32, drawbuffer: i32, value: &[f32]) {
        self.reached(20);
        self.inner.clear_bufferfv(buffer, drawbuffer, value)
    }

    fn clear_bufferiv(&self, buffer: u32, drawbuffer: i32, value: &[i32]) {
        self.reached(21);
        self.inner.clear_bufferiv(buffer, drawbuffer, value)
    }

    fn clear_bufferuiv(&self, buffer: u32, drawbuffer: i32, value: &[u32]) {
        self.reached(22);
        self.inner.clear_bufferuiv(buffer, drawbuffer, value)
    }

    fn client_wait_sync(&self, sync: &Self::Fence, flags: u32, timeout: u64) -> u32 {
        self.reached(23);
        self.inner.client_wait_sync(sync, flags, timeout)
    }

    fn color_mask(&self, red: bool, green: bool, blue: bool, alpha: bool) {
        self.reached(24);
        self.inner.color_mask(red, green, blue, alpha)
    }

    fn compile_shader(&self, shader: u32) {
        self.reached(25);
        self.inner.compile_shader(shader)
    }

    fn compressed_tex_sub_image_2d(&self, target: u32, level: i32, xoffset: i32, yoffset: i32, width: i32, height: i32, format: u32, data: CompressedPixelUnpack<'_>) {
        self.reached(26);
        self.inner.compressed_tex_sub_image_2d(target, level, xoffset, yoffset, width, height, format, data)
    }

    fn compressed_tex_sub_image_3d(&self, target: u32, level: i32, xoffset: i32, yoffset: i32, zoffset: i32, width: i32, height: i32, depth: i32, format: u32, data: CompressedPixelUnpack<'_>) {
        self.reached(27);
        self.inner.compressed_tex_sub_image_3d(target, level, xoffset, yoffset, zoffset, width, height, depth, format, data)
    }

    fn copy_buffer_sub_data(&self, read_target: u32, write_target: u32, read_offset: i64, write_offset: i64, size: i64) {
        self.reached(28);
        self.inner.copy_buffer_sub_data(read_target, write_target, read_offset, write_offset, size)
    }

    fn copy_tex_sub_image_2d(&self, target: u32, level: i32, xoffset: i32, yoffset: i32, x: i32, y: i32, width: i32, height: i32) {
        self.reached(29);
        self.inner.copy_tex_sub_image_2d(target, level, xoffset, yoffset, x, y, width, height)
    }

    fn copy_tex_sub_image_3d(&self, target: u32, level: i32, xoffset: i32, yoffset: i32, zoffset: i32, x: i32, y: i32, width: i32, height: i32) {
        self.reached(30);
        self.inner.copy_tex_sub_image_3d(target, level, xoffset, yoffset, zoffset, x, y, width, height)
    }

    fn create_program(&self) -> u32 {
        self.reached(31);
        self.inner.create_program()
    }

    fn create_shader(&self, type_: u32) -> u32 {
        self.reached(32);
        self.inner.create_shader(type_)
    }

    fn cull_face(&self, mode: u32) {
        self.reached(33);
        self.inner.cull_face(mode)
    }

    fn delete_buffers(&self, buffers: &[u32]) {
        self.reached(34);
        self.inner.delete_buffers(buffers)
    }

    fn delete_framebuffers(&self, framebuffers: &[u32]) {
        self.reached(35);
        self.inner.delete_framebuffers(framebuffers)
    }

    fn delete_program(&self, program: u32) {
        self.reached(36);
        self.inner.delete_program(program)
    }

    fn delete_queries(&self, ids: &[u32]) {
        self.reached(37);
        self.inner.delete_queries(ids)
    }

    fn delete_renderbuffers(&self, renderbuffers: &[u32]) {
        self.reached(38);
        self.inner.delete_renderbuffers(renderbuffers)
    }

    fn delete_samplers(&self, samplers: &[u32]) {
        self.reached(39);
        self.inner.delete_samplers(samplers)
    }

    fn delete_shader(&self, shader: u32) {
        self.reached(40);
        self.inner.delete_shader(shader)
    }

    fn delete_sync(&self, sync: &Self::Fence) {
        self.reached(41);
        self.inner.delete_sync(sync)
    }

    fn delete_textures(&self, textures: &[u32]) {
        self.reached(42);
        self.inner.delete_textures(textures)
    }

    fn delete_vertex_arrays(&self, arrays: &[u32]) {
        self.reached(43);
        self.inner.delete_vertex_arrays(arrays)
    }

    fn depth_func(&self, func: u32) {
        self.reached(44);
        self.inner.depth_func(func)
    }

    fn depth_mask(&self, flag: bool) {
        self.reached(45);
        self.inner.depth_mask(flag)
    }

    fn depth_rangef(&self, n: f32, f: f32) {
        self.reached(46);
        self.inner.depth_rangef(n, f)
    }

    fn detach_shader(&self, program: u32, shader: u32) {
        self.reached(47);
        self.inner.detach_shader(program, shader)
    }

    fn disable(&self, cap: u32) {
        self.reached(48);
        self.inner.disable(cap)
    }

    fn disable_vertex_attrib_array(&self, index: u32) {
        self.reached(49);
        self.inner.disable_vertex_attrib_array(index)
    }

    fn draw_arrays(&self, mode: u32, first: i32, count: i32) {
        self.reached(50);
        self.inner.draw_arrays(mode, first, count)
    }

    fn draw_arrays_instanced(&self, mode: u32, first: i32, count: i32, instancecount: i32) {
        self.reached(51);
        self.inner.draw_arrays_instanced(mode, first, count, instancecount)
    }

    fn draw_buffers(&self, bufs: &[u32]) {
        self.reached(52);
        self.inner.draw_buffers(bufs)
    }

    fn draw_elements_instanced(&self, mode: u32, count: i32, type_: u32, indices: u64, instancecount: i32) {
        self.reached(53);
        self.inner.draw_elements_instanced(mode, count, type_, indices, instancecount)
    }

    fn enable(&self, cap: u32) {
        self.reached(54);
        self.inner.enable(cap)
    }

    fn enable_vertex_attrib_array(&self, index: u32) {
        self.reached(55);
        self.inner.enable_vertex_attrib_array(index)
    }

    fn end_query(&self, target: u32) {
        self.reached(56);
        self.inner.end_query(target)
    }

    fn end_transform_feedback(&self) {
        self.reached(57);
        self.inner.end_transform_feedback()
    }

    fn fence_sync(&self, condition: u32, flags: u32) -> Option<Self::Fence> {
        self.reached(58);
        self.inner.fence_sync(condition, flags)
    }

    fn finish(&self) {
        self.reached(59);
        self.inner.finish()
    }

    fn flush(&self) {
        self.reached(60);
        self.inner.flush()
    }

    fn framebuffer_renderbuffer(&self, target: u32, attachment: u32, renderbuffertarget: u32, renderbuffer: u32) {
        self.reached(61);
        self.inner.framebuffer_renderbuffer(target, attachment, renderbuffertarget, renderbuffer)
    }

    fn framebuffer_texture_2d(&self, target: u32, attachment: u32, textarget: u32, texture: u32, level: i32) {
        self.reached(62);
        self.inner.framebuffer_texture_2d(target, attachment, textarget, texture, level)
    }

    fn framebuffer_texture_layer(&self, target: u32, attachment: u32, texture: u32, level: i32, layer: i32) {
        self.reached(63);
        self.inner.framebuffer_texture_layer(target, attachment, texture, level, layer)
    }

    fn front_face(&self, mode: u32) {
        self.reached(64);
        self.inner.front_face(mode)
    }

    fn gen_buffers(&self, buffers: &mut [u32]) {
        self.reached(65);
        self.inner.gen_buffers(buffers)
    }

    fn gen_framebuffers(&self, framebuffers: &mut [u32]) {
        self.reached(66);
        self.inner.gen_framebuffers(framebuffers)
    }

    fn gen_queries(&self, ids: &mut [u32]) {
        self.reached(67);
        self.inner.gen_queries(ids)
    }

    fn gen_renderbuffers(&self, renderbuffers: &mut [u32]) {
        self.reached(68);
        self.inner.gen_renderbuffers(renderbuffers)
    }

    fn gen_samplers(&self, samplers: &mut [u32]) {
        self.reached(69);
        self.inner.gen_samplers(samplers)
    }

    fn gen_textures(&self, textures: &mut [u32]) {
        self.reached(70);
        self.inner.gen_textures(textures)
    }

    fn gen_vertex_arrays(&self, arrays: &mut [u32]) {
        self.reached(71);
        self.inner.gen_vertex_arrays(arrays)
    }

    fn generate_mipmap(&self, target: u32) {
        self.reached(72);
        self.inner.generate_mipmap(target)
    }

    fn get_booleanv(&self, pname: u32, data: &mut [bool]) {
        self.reached(73);
        self.inner.get_booleanv(pname, data)
    }

    fn get_error(&self) -> u32 {
        self.reached(74);
        self.inner.get_error()
    }

    fn get_floatv(&self, pname: u32, data: &mut [f32]) {
        self.reached(75);
        self.inner.get_floatv(pname, data)
    }

    fn get_integer64v(&self, pname: u32, data: &mut [i64]) {
        self.reached(76);
        self.inner.get_integer64v(pname, data)
    }

    fn get_integerv(&self, pname: u32, data: &mut [i32]) {
        self.reached(77);
        self.inner.get_integerv(pname, data)
    }

    fn get_internalformativ(&self, target: u32, internalformat: u32, pname: u32, params: &mut [i32]) {
        self.reached(78);
        self.inner.get_internalformativ(target, internalformat, pname, params)
    }

    fn get_program_info_log(&self, program: u32, info_log: &mut [u8]) -> i32 {
        self.reached(79);
        self.inner.get_program_info_log(program, info_log)
    }

    fn get_programiv(&self, program: u32, pname: u32, params: &mut [i32]) {
        self.reached(80);
        self.inner.get_programiv(program, pname, params)
    }

    fn get_query_objectuiv(&self, id: u32, pname: u32, params: &mut [u32]) {
        self.reached(81);
        self.inner.get_query_objectuiv(id, pname, params)
    }

    fn get_shader_info_log(&self, shader: u32, info_log: &mut [u8]) -> i32 {
        self.reached(82);
        self.inner.get_shader_info_log(shader, info_log)
    }

    fn get_shaderiv(&self, shader: u32, pname: u32, params: &mut [i32]) {
        self.reached(83);
        self.inner.get_shaderiv(shader, pname, params)
    }

    fn get_string(&self, name: u32) -> Option<Vec<u8>> {
        self.reached(84);
        self.inner.get_string(name)
    }

    fn get_stringi(&self, name: u32, index: u32) -> Option<Vec<u8>> {
        self.reached(85);
        self.inner.get_stringi(name, index)
    }

    fn get_synciv(&self, sync: &Self::Fence, pname: u32, values: &mut [i32]) -> i32 {
        self.reached(86);
        self.inner.get_synciv(sync, pname, values)
    }

    fn get_uniform_block_index(&self, program: u32, uniform_block_name: &core::ffi::CStr) -> u32 {
        self.reached(87);
        self.inner.get_uniform_block_index(program, uniform_block_name)
    }

    fn get_uniform_location(&self, program: u32, name: &core::ffi::CStr) -> i32 {
        self.reached(88);
        self.inner.get_uniform_location(program, name)
    }

    fn get_vertex_attribiv(&self, index: u32, pname: u32, params: &mut [i32]) {
        self.reached(89);
        self.inner.get_vertex_attribiv(index, pname, params)
    }

    fn invalidate_framebuffer(&self, target: u32, attachments: &[u32]) {
        self.reached(90);
        self.inner.invalidate_framebuffer(target, attachments)
    }

    fn link_program(&self, program: u32) {
        self.reached(91);
        self.inner.link_program(program)
    }

    fn pixel_storei(&self, pname: u32, param: i32) {
        self.reached(92);
        self.inner.pixel_storei(pname, param)
    }

    fn polygon_offset(&self, factor: f32, units: f32) {
        self.reached(93);
        self.inner.polygon_offset(factor, units)
    }

    fn read_pixels(&self, x: i32, y: i32, width: i32, height: i32, format: u32, type_: u32, pixels: PixelPack<'_>) {
        self.reached(94);
        self.inner.read_pixels(x, y, width, height, format, type_, pixels)
    }

    fn renderbuffer_storage(&self, target: u32, internalformat: u32, width: i32, height: i32) {
        self.reached(95);
        self.inner.renderbuffer_storage(target, internalformat, width, height)
    }

    fn renderbuffer_storage_multisample(&self, target: u32, samples: i32, internalformat: u32, width: i32, height: i32) {
        self.reached(96);
        self.inner.renderbuffer_storage_multisample(target, samples, internalformat, width, height)
    }

    fn sampler_parameterf(&self, sampler: u32, pname: u32, param: f32) {
        self.reached(97);
        self.inner.sampler_parameterf(sampler, pname, param)
    }

    fn sampler_parameteri(&self, sampler: u32, pname: u32, param: i32) {
        self.reached(98);
        self.inner.sampler_parameteri(sampler, pname, param)
    }

    fn scissor(&self, x: i32, y: i32, width: i32, height: i32) {
        self.reached(99);
        self.inner.scissor(x, y, width, height)
    }

    fn shader_source(&self, shader: u32, string: &[&[u8]]) {
        self.reached(100);
        self.inner.shader_source(shader, string)
    }

    fn stencil_func(&self, func: u32, ref_: i32, mask: u32) {
        self.reached(101);
        self.inner.stencil_func(func, ref_, mask)
    }

    fn stencil_func_separate(&self, face: u32, func: u32, ref_: i32, mask: u32) {
        self.reached(102);
        self.inner.stencil_func_separate(face, func, ref_, mask)
    }

    fn stencil_mask(&self, mask: u32) {
        self.reached(103);
        self.inner.stencil_mask(mask)
    }

    fn stencil_op(&self, fail: u32, zfail: u32, zpass: u32) {
        self.reached(104);
        self.inner.stencil_op(fail, zfail, zpass)
    }

    fn stencil_op_separate(&self, face: u32, sfail: u32, dpfail: u32, dppass: u32) {
        self.reached(105);
        self.inner.stencil_op_separate(face, sfail, dpfail, dppass)
    }

    fn tex_parameteri(&self, target: u32, pname: u32, param: i32) {
        self.reached(106);
        self.inner.tex_parameteri(target, pname, param)
    }

    fn tex_storage_2d(&self, target: u32, levels: i32, internalformat: u32, width: i32, height: i32) {
        self.reached(107);
        self.inner.tex_storage_2d(target, levels, internalformat, width, height)
    }

    fn tex_storage_3d(&self, target: u32, levels: i32, internalformat: u32, width: i32, height: i32, depth: i32) {
        self.reached(108);
        self.inner.tex_storage_3d(target, levels, internalformat, width, height, depth)
    }

    fn tex_sub_image_2d(&self, target: u32, level: i32, xoffset: i32, yoffset: i32, width: i32, height: i32, format: u32, type_: u32, pixels: PixelUnpack<'_>) {
        self.reached(109);
        self.inner.tex_sub_image_2d(target, level, xoffset, yoffset, width, height, format, type_, pixels)
    }

    fn tex_sub_image_3d(&self, target: u32, level: i32, xoffset: i32, yoffset: i32, zoffset: i32, width: i32, height: i32, depth: i32, format: u32, type_: u32, pixels: PixelUnpack<'_>) {
        self.reached(110);
        self.inner.tex_sub_image_3d(target, level, xoffset, yoffset, zoffset, width, height, depth, format, type_, pixels)
    }

    fn transform_feedback_varyings(&self, program: u32, varyings: &[&core::ffi::CStr], buffer_mode: u32) {
        self.reached(111);
        self.inner.transform_feedback_varyings(program, varyings, buffer_mode)
    }

    fn uniform1f(&self, location: i32, v0: f32) {
        self.reached(112);
        self.inner.uniform1f(location, v0)
    }

    fn uniform1fv(&self, location: i32, value: &[f32]) {
        self.reached(113);
        self.inner.uniform1fv(location, value)
    }

    fn uniform1i(&self, location: i32, v0: i32) {
        self.reached(114);
        self.inner.uniform1i(location, v0)
    }

    fn uniform1iv(&self, location: i32, value: &[i32]) {
        self.reached(115);
        self.inner.uniform1iv(location, value)
    }

    fn uniform1ui(&self, location: i32, v0: u32) {
        self.reached(116);
        self.inner.uniform1ui(location, v0)
    }

    fn uniform1uiv(&self, location: i32, value: &[u32]) {
        self.reached(117);
        self.inner.uniform1uiv(location, value)
    }

    fn uniform2f(&self, location: i32, v0: f32, v1: f32) {
        self.reached(118);
        self.inner.uniform2f(location, v0, v1)
    }

    fn uniform2fv(&self, location: i32, value: &[f32]) {
        self.reached(119);
        self.inner.uniform2fv(location, value)
    }

    fn uniform2iv(&self, location: i32, value: &[i32]) {
        self.reached(120);
        self.inner.uniform2iv(location, value)
    }

    fn uniform2uiv(&self, location: i32, value: &[u32]) {
        self.reached(121);
        self.inner.uniform2uiv(location, value)
    }

    fn uniform3fv(&self, location: i32, value: &[f32]) {
        self.reached(122);
        self.inner.uniform3fv(location, value)
    }

    fn uniform3i(&self, location: i32, v0: i32, v1: i32, v2: i32) {
        self.reached(123);
        self.inner.uniform3i(location, v0, v1, v2)
    }

    fn uniform3iv(&self, location: i32, value: &[i32]) {
        self.reached(124);
        self.inner.uniform3iv(location, value)
    }

    fn uniform3uiv(&self, location: i32, value: &[u32]) {
        self.reached(125);
        self.inner.uniform3uiv(location, value)
    }

    fn uniform4fv(&self, location: i32, value: &[f32]) {
        self.reached(126);
        self.inner.uniform4fv(location, value)
    }

    fn uniform4iv(&self, location: i32, value: &[i32]) {
        self.reached(127);
        self.inner.uniform4iv(location, value)
    }

    fn uniform4uiv(&self, location: i32, value: &[u32]) {
        self.reached(128);
        self.inner.uniform4uiv(location, value)
    }

    fn uniform_block_binding(&self, program: u32, uniform_block_index: u32, uniform_block_binding: u32) {
        self.reached(129);
        self.inner.uniform_block_binding(program, uniform_block_index, uniform_block_binding)
    }

    fn uniform_matrix2fv(&self, location: i32, transpose: bool, value: &[f32]) {
        self.reached(130);
        self.inner.uniform_matrix2fv(location, transpose, value)
    }

    fn uniform_matrix2x3fv(&self, location: i32, transpose: bool, value: &[f32]) {
        self.reached(131);
        self.inner.uniform_matrix2x3fv(location, transpose, value)
    }

    fn uniform_matrix2x4fv(&self, location: i32, transpose: bool, value: &[f32]) {
        self.reached(132);
        self.inner.uniform_matrix2x4fv(location, transpose, value)
    }

    fn uniform_matrix3fv(&self, location: i32, transpose: bool, value: &[f32]) {
        self.reached(133);
        self.inner.uniform_matrix3fv(location, transpose, value)
    }

    fn uniform_matrix3x2fv(&self, location: i32, transpose: bool, value: &[f32]) {
        self.reached(134);
        self.inner.uniform_matrix3x2fv(location, transpose, value)
    }

    fn uniform_matrix3x4fv(&self, location: i32, transpose: bool, value: &[f32]) {
        self.reached(135);
        self.inner.uniform_matrix3x4fv(location, transpose, value)
    }

    fn uniform_matrix4fv(&self, location: i32, transpose: bool, value: &[f32]) {
        self.reached(136);
        self.inner.uniform_matrix4fv(location, transpose, value)
    }

    fn uniform_matrix4x2fv(&self, location: i32, transpose: bool, value: &[f32]) {
        self.reached(137);
        self.inner.uniform_matrix4x2fv(location, transpose, value)
    }

    fn uniform_matrix4x3fv(&self, location: i32, transpose: bool, value: &[f32]) {
        self.reached(138);
        self.inner.uniform_matrix4x3fv(location, transpose, value)
    }

    fn use_program(&self, program: u32) {
        self.reached(139);
        self.inner.use_program(program)
    }

    fn vertex_attrib_divisor(&self, index: u32, divisor: u32) {
        self.reached(140);
        self.inner.vertex_attrib_divisor(index, divisor)
    }

    fn vertex_attrib_i_pointer(&self, index: u32, size: i32, type_: u32, stride: i32, pointer: u64) {
        self.reached(141);
        self.inner.vertex_attrib_i_pointer(index, size, type_, stride, pointer)
    }

    fn vertex_attrib_pointer(&self, index: u32, size: i32, type_: u32, normalized: bool, stride: i32, pointer: u64) {
        self.reached(142);
        self.inner.vertex_attrib_pointer(index, size, type_, normalized, stride, pointer)
    }

    fn viewport(&self, x: i32, y: i32, width: i32, height: i32) {
        self.reached(143);
        self.inner.viewport(x, y, width, height)
    }

    fn blend_equation_separatei_oes(&self, buf: u32, mode_rgb: u32, mode_alpha: u32) -> Option<()> {
        self.reached(144);
        self.inner.blend_equation_separatei_oes(buf, mode_rgb, mode_alpha)
    }

    fn blend_func_separatei_oes(&self, buf: u32, src_rgb: u32, dst_rgb: u32, src_alpha: u32, dst_alpha: u32) -> Option<()> {
        self.reached(145);
        self.inner.blend_func_separatei_oes(buf, src_rgb, dst_rgb, src_alpha, dst_alpha)
    }

    fn clip_control_ext(&self, origin: u32, depth: u32) -> Option<()> {
        self.reached(146);
        self.inner.clip_control_ext(origin, depth)
    }

    fn color_maski_oes(&self, index: u32, r: bool, g: bool, b: bool, a: bool) -> Option<()> {
        self.reached(147);
        self.inner.color_maski_oes(index, r, g, b, a)
    }

    fn disablei_oes(&self, target: u32, index: u32) -> Option<()> {
        self.reached(148);
        self.inner.disablei_oes(target, index)
    }

    fn enablei_oes(&self, target: u32, index: u32) -> Option<()> {
        self.reached(149);
        self.inner.enablei_oes(target, index)
    }

    fn get_query_objectui64v_ext(&self, id: u32, pname: u32, params: &mut [u64]) -> Option<()> {
        self.reached(150);
        self.inner.get_query_objectui64v_ext(id, pname, params)
    }

    fn get_queryiv_ext(&self, target: u32, pname: u32, params: &mut [i32]) -> Option<()> {
        self.reached(151);
        self.inner.get_queryiv_ext(target, pname, params)
    }

    fn polygon_mode_angle(&self, face: u32, mode: u32) -> Option<()> {
        self.reached(152);
        self.inner.polygon_mode_angle(face, mode)
    }

    fn polygon_offset_clamp_ext(&self, factor: f32, units: f32, clamp: f32) -> Option<()> {
        self.reached(153);
        self.inner.polygon_offset_clamp_ext(factor, units, clamp)
    }

    fn provoking_vertex_angle(&self, provoke_mode: u32) -> Option<()> {
        self.reached(154);
        self.inner.provoking_vertex_angle(provoke_mode)
    }

    fn query_counter_ext(&self, id: u32, target: u32) -> Option<()> {
        self.reached(155);
        self.inner.query_counter_ext(id, target)
    }

    fn map_buffer_range_read(&self, target: u32, offset: i64, data: &mut [u8]) -> bool {
        self.reached(156);
        self.inner.map_buffer_range_read(target, offset, data)
    }
}

/// An implementation of `OpenGlEs` for the suite's own tests: every call logs the method's name and its arguments (as
/// `Shown` writes them, each after a bar), and answers its return type's default.
#[cfg(test)]
#[derive(Default)]
struct LoggedGl {
    log: std::cell::RefCell<Vec<String>>,
}

#[cfg(test)]
impl LoggedGl {
    fn logged(&self, method: &str, arguments: &[String]) {
        self.log.borrow_mut().push(std::iter::once(method).chain(arguments.iter().map(String::as_str)).collect::<Vec<_>>().join(" | "));
    }

    /// The calls logged since the last taken, each its method's name and its arguments.
    fn taken(&self) -> Vec<String> {
        self.log.take()
    }
}

#[cfg(test)]
impl OpenGlEs for LoggedGl {
    type Fence = usize;

    fn active_texture(&self, texture: u32) {
        self.logged("active_texture", &[texture.shown()]);
    }

    fn attach_shader(&self, program: u32, shader: u32) {
        self.logged("attach_shader", &[program.shown(), shader.shown()]);
    }

    fn begin_query(&self, target: u32, id: u32) {
        self.logged("begin_query", &[target.shown(), id.shown()]);
    }

    fn begin_transform_feedback(&self, primitive_mode: u32) {
        self.logged("begin_transform_feedback", &[primitive_mode.shown()]);
    }

    fn bind_buffer(&self, target: u32, buffer: u32) {
        self.logged("bind_buffer", &[target.shown(), buffer.shown()]);
    }

    fn bind_buffer_base(&self, target: u32, index: u32, buffer: u32) {
        self.logged("bind_buffer_base", &[target.shown(), index.shown(), buffer.shown()]);
    }

    fn bind_buffer_range(&self, target: u32, index: u32, buffer: u32, offset: i64, size: i64) {
        self.logged("bind_buffer_range", &[target.shown(), index.shown(), buffer.shown(), offset.shown(), size.shown()]);
    }

    fn bind_framebuffer(&self, target: u32, framebuffer: u32) {
        self.logged("bind_framebuffer", &[target.shown(), framebuffer.shown()]);
    }

    fn bind_renderbuffer(&self, target: u32, renderbuffer: u32) {
        self.logged("bind_renderbuffer", &[target.shown(), renderbuffer.shown()]);
    }

    fn bind_sampler(&self, unit: u32, sampler: u32) {
        self.logged("bind_sampler", &[unit.shown(), sampler.shown()]);
    }

    fn bind_texture(&self, target: u32, texture: u32) {
        self.logged("bind_texture", &[target.shown(), texture.shown()]);
    }

    fn bind_vertex_array(&self, array: u32) {
        self.logged("bind_vertex_array", &[array.shown()]);
    }

    fn blend_color(&self, red: f32, green: f32, blue: f32, alpha: f32) {
        self.logged("blend_color", &[red.shown(), green.shown(), blue.shown(), alpha.shown()]);
    }

    fn blend_equation_separate(&self, mode_rgb: u32, mode_alpha: u32) {
        self.logged("blend_equation_separate", &[mode_rgb.shown(), mode_alpha.shown()]);
    }

    fn blend_func_separate(&self, sfactor_rgb: u32, dfactor_rgb: u32, sfactor_alpha: u32, dfactor_alpha: u32) {
        self.logged("blend_func_separate", &[sfactor_rgb.shown(), dfactor_rgb.shown(), sfactor_alpha.shown(), dfactor_alpha.shown()]);
    }

    fn blit_framebuffer(&self, src_x0: i32, src_y0: i32, src_x1: i32, src_y1: i32, dst_x0: i32, dst_y0: i32, dst_x1: i32, dst_y1: i32, mask: u32, filter: u32) {
        self.logged("blit_framebuffer", &[src_x0.shown(), src_y0.shown(), src_x1.shown(), src_y1.shown(), dst_x0.shown(), dst_y0.shown(), dst_x1.shown(), dst_y1.shown(), mask.shown(), filter.shown()]);
    }

    fn buffer_data(&self, target: u32, size: i64, data: Option<&[u8]>, usage: u32) {
        self.logged("buffer_data", &[target.shown(), size.shown(), data.shown(), usage.shown()]);
    }

    fn buffer_sub_data(&self, target: u32, offset: i64, data: &[u8]) {
        self.logged("buffer_sub_data", &[target.shown(), offset.shown(), data.shown()]);
    }

    fn check_framebuffer_status(&self, target: u32) -> u32 {
        self.logged("check_framebuffer_status", &[target.shown()]);
        <u32>::default()
    }

    fn clear_bufferfi(&self, buffer: u32, drawbuffer: i32, depth: f32, stencil: i32) {
        self.logged("clear_bufferfi", &[buffer.shown(), drawbuffer.shown(), depth.shown(), stencil.shown()]);
    }

    fn clear_bufferfv(&self, buffer: u32, drawbuffer: i32, value: &[f32]) {
        self.logged("clear_bufferfv", &[buffer.shown(), drawbuffer.shown(), value.shown()]);
    }

    fn clear_bufferiv(&self, buffer: u32, drawbuffer: i32, value: &[i32]) {
        self.logged("clear_bufferiv", &[buffer.shown(), drawbuffer.shown(), value.shown()]);
    }

    fn clear_bufferuiv(&self, buffer: u32, drawbuffer: i32, value: &[u32]) {
        self.logged("clear_bufferuiv", &[buffer.shown(), drawbuffer.shown(), value.shown()]);
    }

    fn client_wait_sync(&self, sync: &Self::Fence, flags: u32, timeout: u64) -> u32 {
        self.logged("client_wait_sync", &[sync.shown(), flags.shown(), timeout.shown()]);
        <u32>::default()
    }

    fn color_mask(&self, red: bool, green: bool, blue: bool, alpha: bool) {
        self.logged("color_mask", &[red.shown(), green.shown(), blue.shown(), alpha.shown()]);
    }

    fn compile_shader(&self, shader: u32) {
        self.logged("compile_shader", &[shader.shown()]);
    }

    fn compressed_tex_sub_image_2d(&self, target: u32, level: i32, xoffset: i32, yoffset: i32, width: i32, height: i32, format: u32, data: CompressedPixelUnpack<'_>) {
        self.logged("compressed_tex_sub_image_2d", &[target.shown(), level.shown(), xoffset.shown(), yoffset.shown(), width.shown(), height.shown(), format.shown(), data.shown()]);
    }

    fn compressed_tex_sub_image_3d(&self, target: u32, level: i32, xoffset: i32, yoffset: i32, zoffset: i32, width: i32, height: i32, depth: i32, format: u32, data: CompressedPixelUnpack<'_>) {
        self.logged("compressed_tex_sub_image_3d", &[target.shown(), level.shown(), xoffset.shown(), yoffset.shown(), zoffset.shown(), width.shown(), height.shown(), depth.shown(), format.shown(), data.shown()]);
    }

    fn copy_buffer_sub_data(&self, read_target: u32, write_target: u32, read_offset: i64, write_offset: i64, size: i64) {
        self.logged("copy_buffer_sub_data", &[read_target.shown(), write_target.shown(), read_offset.shown(), write_offset.shown(), size.shown()]);
    }

    fn copy_tex_sub_image_2d(&self, target: u32, level: i32, xoffset: i32, yoffset: i32, x: i32, y: i32, width: i32, height: i32) {
        self.logged("copy_tex_sub_image_2d", &[target.shown(), level.shown(), xoffset.shown(), yoffset.shown(), x.shown(), y.shown(), width.shown(), height.shown()]);
    }

    fn copy_tex_sub_image_3d(&self, target: u32, level: i32, xoffset: i32, yoffset: i32, zoffset: i32, x: i32, y: i32, width: i32, height: i32) {
        self.logged("copy_tex_sub_image_3d", &[target.shown(), level.shown(), xoffset.shown(), yoffset.shown(), zoffset.shown(), x.shown(), y.shown(), width.shown(), height.shown()]);
    }

    fn create_program(&self) -> u32 {
        self.logged("create_program", &[]);
        <u32>::default()
    }

    fn create_shader(&self, type_: u32) -> u32 {
        self.logged("create_shader", &[type_.shown()]);
        <u32>::default()
    }

    fn cull_face(&self, mode: u32) {
        self.logged("cull_face", &[mode.shown()]);
    }

    fn delete_buffers(&self, buffers: &[u32]) {
        self.logged("delete_buffers", &[buffers.shown()]);
    }

    fn delete_framebuffers(&self, framebuffers: &[u32]) {
        self.logged("delete_framebuffers", &[framebuffers.shown()]);
    }

    fn delete_program(&self, program: u32) {
        self.logged("delete_program", &[program.shown()]);
    }

    fn delete_queries(&self, ids: &[u32]) {
        self.logged("delete_queries", &[ids.shown()]);
    }

    fn delete_renderbuffers(&self, renderbuffers: &[u32]) {
        self.logged("delete_renderbuffers", &[renderbuffers.shown()]);
    }

    fn delete_samplers(&self, samplers: &[u32]) {
        self.logged("delete_samplers", &[samplers.shown()]);
    }

    fn delete_shader(&self, shader: u32) {
        self.logged("delete_shader", &[shader.shown()]);
    }

    fn delete_sync(&self, sync: &Self::Fence) {
        self.logged("delete_sync", &[sync.shown()]);
    }

    fn delete_textures(&self, textures: &[u32]) {
        self.logged("delete_textures", &[textures.shown()]);
    }

    fn delete_vertex_arrays(&self, arrays: &[u32]) {
        self.logged("delete_vertex_arrays", &[arrays.shown()]);
    }

    fn depth_func(&self, func: u32) {
        self.logged("depth_func", &[func.shown()]);
    }

    fn depth_mask(&self, flag: bool) {
        self.logged("depth_mask", &[flag.shown()]);
    }

    fn depth_rangef(&self, n: f32, f: f32) {
        self.logged("depth_rangef", &[n.shown(), f.shown()]);
    }

    fn detach_shader(&self, program: u32, shader: u32) {
        self.logged("detach_shader", &[program.shown(), shader.shown()]);
    }

    fn disable(&self, cap: u32) {
        self.logged("disable", &[cap.shown()]);
    }

    fn disable_vertex_attrib_array(&self, index: u32) {
        self.logged("disable_vertex_attrib_array", &[index.shown()]);
    }

    fn draw_arrays(&self, mode: u32, first: i32, count: i32) {
        self.logged("draw_arrays", &[mode.shown(), first.shown(), count.shown()]);
    }

    fn draw_arrays_instanced(&self, mode: u32, first: i32, count: i32, instancecount: i32) {
        self.logged("draw_arrays_instanced", &[mode.shown(), first.shown(), count.shown(), instancecount.shown()]);
    }

    fn draw_buffers(&self, bufs: &[u32]) {
        self.logged("draw_buffers", &[bufs.shown()]);
    }

    fn draw_elements_instanced(&self, mode: u32, count: i32, type_: u32, indices: u64, instancecount: i32) {
        self.logged("draw_elements_instanced", &[mode.shown(), count.shown(), type_.shown(), indices.shown(), instancecount.shown()]);
    }

    fn enable(&self, cap: u32) {
        self.logged("enable", &[cap.shown()]);
    }

    fn enable_vertex_attrib_array(&self, index: u32) {
        self.logged("enable_vertex_attrib_array", &[index.shown()]);
    }

    fn end_query(&self, target: u32) {
        self.logged("end_query", &[target.shown()]);
    }

    fn end_transform_feedback(&self) {
        self.logged("end_transform_feedback", &[]);
    }

    fn fence_sync(&self, condition: u32, flags: u32) -> Option<Self::Fence> {
        self.logged("fence_sync", &[condition.shown(), flags.shown()]);
        <Option<Self::Fence>>::default()
    }

    fn finish(&self) {
        self.logged("finish", &[]);
    }

    fn flush(&self) {
        self.logged("flush", &[]);
    }

    fn framebuffer_renderbuffer(&self, target: u32, attachment: u32, renderbuffertarget: u32, renderbuffer: u32) {
        self.logged("framebuffer_renderbuffer", &[target.shown(), attachment.shown(), renderbuffertarget.shown(), renderbuffer.shown()]);
    }

    fn framebuffer_texture_2d(&self, target: u32, attachment: u32, textarget: u32, texture: u32, level: i32) {
        self.logged("framebuffer_texture_2d", &[target.shown(), attachment.shown(), textarget.shown(), texture.shown(), level.shown()]);
    }

    fn framebuffer_texture_layer(&self, target: u32, attachment: u32, texture: u32, level: i32, layer: i32) {
        self.logged("framebuffer_texture_layer", &[target.shown(), attachment.shown(), texture.shown(), level.shown(), layer.shown()]);
    }

    fn front_face(&self, mode: u32) {
        self.logged("front_face", &[mode.shown()]);
    }

    fn gen_buffers(&self, buffers: &mut [u32]) {
        self.logged("gen_buffers", &[buffers.shown()]);
    }

    fn gen_framebuffers(&self, framebuffers: &mut [u32]) {
        self.logged("gen_framebuffers", &[framebuffers.shown()]);
    }

    fn gen_queries(&self, ids: &mut [u32]) {
        self.logged("gen_queries", &[ids.shown()]);
    }

    fn gen_renderbuffers(&self, renderbuffers: &mut [u32]) {
        self.logged("gen_renderbuffers", &[renderbuffers.shown()]);
    }

    fn gen_samplers(&self, samplers: &mut [u32]) {
        self.logged("gen_samplers", &[samplers.shown()]);
    }

    fn gen_textures(&self, textures: &mut [u32]) {
        self.logged("gen_textures", &[textures.shown()]);
    }

    fn gen_vertex_arrays(&self, arrays: &mut [u32]) {
        self.logged("gen_vertex_arrays", &[arrays.shown()]);
    }

    fn generate_mipmap(&self, target: u32) {
        self.logged("generate_mipmap", &[target.shown()]);
    }

    fn get_booleanv(&self, pname: u32, data: &mut [bool]) {
        self.logged("get_booleanv", &[pname.shown(), data.shown()]);
    }

    fn get_error(&self) -> u32 {
        self.logged("get_error", &[]);
        <u32>::default()
    }

    fn get_floatv(&self, pname: u32, data: &mut [f32]) {
        self.logged("get_floatv", &[pname.shown(), data.shown()]);
    }

    fn get_integer64v(&self, pname: u32, data: &mut [i64]) {
        self.logged("get_integer64v", &[pname.shown(), data.shown()]);
    }

    fn get_integerv(&self, pname: u32, data: &mut [i32]) {
        self.logged("get_integerv", &[pname.shown(), data.shown()]);
    }

    fn get_internalformativ(&self, target: u32, internalformat: u32, pname: u32, params: &mut [i32]) {
        self.logged("get_internalformativ", &[target.shown(), internalformat.shown(), pname.shown(), params.shown()]);
    }

    fn get_program_info_log(&self, program: u32, info_log: &mut [u8]) -> i32 {
        self.logged("get_program_info_log", &[program.shown(), info_log.shown()]);
        <i32>::default()
    }

    fn get_programiv(&self, program: u32, pname: u32, params: &mut [i32]) {
        self.logged("get_programiv", &[program.shown(), pname.shown(), params.shown()]);
    }

    fn get_query_objectuiv(&self, id: u32, pname: u32, params: &mut [u32]) {
        self.logged("get_query_objectuiv", &[id.shown(), pname.shown(), params.shown()]);
    }

    fn get_shader_info_log(&self, shader: u32, info_log: &mut [u8]) -> i32 {
        self.logged("get_shader_info_log", &[shader.shown(), info_log.shown()]);
        <i32>::default()
    }

    fn get_shaderiv(&self, shader: u32, pname: u32, params: &mut [i32]) {
        self.logged("get_shaderiv", &[shader.shown(), pname.shown(), params.shown()]);
    }

    fn get_string(&self, name: u32) -> Option<Vec<u8>> {
        self.logged("get_string", &[name.shown()]);
        <Option<Vec<u8>>>::default()
    }

    fn get_stringi(&self, name: u32, index: u32) -> Option<Vec<u8>> {
        self.logged("get_stringi", &[name.shown(), index.shown()]);
        <Option<Vec<u8>>>::default()
    }

    fn get_synciv(&self, sync: &Self::Fence, pname: u32, values: &mut [i32]) -> i32 {
        self.logged("get_synciv", &[sync.shown(), pname.shown(), values.shown()]);
        <i32>::default()
    }

    fn get_uniform_block_index(&self, program: u32, uniform_block_name: &core::ffi::CStr) -> u32 {
        self.logged("get_uniform_block_index", &[program.shown(), uniform_block_name.shown()]);
        <u32>::default()
    }

    fn get_uniform_location(&self, program: u32, name: &core::ffi::CStr) -> i32 {
        self.logged("get_uniform_location", &[program.shown(), name.shown()]);
        <i32>::default()
    }

    fn get_vertex_attribiv(&self, index: u32, pname: u32, params: &mut [i32]) {
        self.logged("get_vertex_attribiv", &[index.shown(), pname.shown(), params.shown()]);
    }

    fn invalidate_framebuffer(&self, target: u32, attachments: &[u32]) {
        self.logged("invalidate_framebuffer", &[target.shown(), attachments.shown()]);
    }

    fn link_program(&self, program: u32) {
        self.logged("link_program", &[program.shown()]);
    }

    fn pixel_storei(&self, pname: u32, param: i32) {
        self.logged("pixel_storei", &[pname.shown(), param.shown()]);
    }

    fn polygon_offset(&self, factor: f32, units: f32) {
        self.logged("polygon_offset", &[factor.shown(), units.shown()]);
    }

    fn read_pixels(&self, x: i32, y: i32, width: i32, height: i32, format: u32, type_: u32, pixels: PixelPack<'_>) {
        self.logged("read_pixels", &[x.shown(), y.shown(), width.shown(), height.shown(), format.shown(), type_.shown(), pixels.shown()]);
    }

    fn renderbuffer_storage(&self, target: u32, internalformat: u32, width: i32, height: i32) {
        self.logged("renderbuffer_storage", &[target.shown(), internalformat.shown(), width.shown(), height.shown()]);
    }

    fn renderbuffer_storage_multisample(&self, target: u32, samples: i32, internalformat: u32, width: i32, height: i32) {
        self.logged("renderbuffer_storage_multisample", &[target.shown(), samples.shown(), internalformat.shown(), width.shown(), height.shown()]);
    }

    fn sampler_parameterf(&self, sampler: u32, pname: u32, param: f32) {
        self.logged("sampler_parameterf", &[sampler.shown(), pname.shown(), param.shown()]);
    }

    fn sampler_parameteri(&self, sampler: u32, pname: u32, param: i32) {
        self.logged("sampler_parameteri", &[sampler.shown(), pname.shown(), param.shown()]);
    }

    fn scissor(&self, x: i32, y: i32, width: i32, height: i32) {
        self.logged("scissor", &[x.shown(), y.shown(), width.shown(), height.shown()]);
    }

    fn shader_source(&self, shader: u32, string: &[&[u8]]) {
        self.logged("shader_source", &[shader.shown(), string.shown()]);
    }

    fn stencil_func(&self, func: u32, ref_: i32, mask: u32) {
        self.logged("stencil_func", &[func.shown(), ref_.shown(), mask.shown()]);
    }

    fn stencil_func_separate(&self, face: u32, func: u32, ref_: i32, mask: u32) {
        self.logged("stencil_func_separate", &[face.shown(), func.shown(), ref_.shown(), mask.shown()]);
    }

    fn stencil_mask(&self, mask: u32) {
        self.logged("stencil_mask", &[mask.shown()]);
    }

    fn stencil_op(&self, fail: u32, zfail: u32, zpass: u32) {
        self.logged("stencil_op", &[fail.shown(), zfail.shown(), zpass.shown()]);
    }

    fn stencil_op_separate(&self, face: u32, sfail: u32, dpfail: u32, dppass: u32) {
        self.logged("stencil_op_separate", &[face.shown(), sfail.shown(), dpfail.shown(), dppass.shown()]);
    }

    fn tex_parameteri(&self, target: u32, pname: u32, param: i32) {
        self.logged("tex_parameteri", &[target.shown(), pname.shown(), param.shown()]);
    }

    fn tex_storage_2d(&self, target: u32, levels: i32, internalformat: u32, width: i32, height: i32) {
        self.logged("tex_storage_2d", &[target.shown(), levels.shown(), internalformat.shown(), width.shown(), height.shown()]);
    }

    fn tex_storage_3d(&self, target: u32, levels: i32, internalformat: u32, width: i32, height: i32, depth: i32) {
        self.logged("tex_storage_3d", &[target.shown(), levels.shown(), internalformat.shown(), width.shown(), height.shown(), depth.shown()]);
    }

    fn tex_sub_image_2d(&self, target: u32, level: i32, xoffset: i32, yoffset: i32, width: i32, height: i32, format: u32, type_: u32, pixels: PixelUnpack<'_>) {
        self.logged("tex_sub_image_2d", &[target.shown(), level.shown(), xoffset.shown(), yoffset.shown(), width.shown(), height.shown(), format.shown(), type_.shown(), pixels.shown()]);
    }

    fn tex_sub_image_3d(&self, target: u32, level: i32, xoffset: i32, yoffset: i32, zoffset: i32, width: i32, height: i32, depth: i32, format: u32, type_: u32, pixels: PixelUnpack<'_>) {
        self.logged("tex_sub_image_3d", &[target.shown(), level.shown(), xoffset.shown(), yoffset.shown(), zoffset.shown(), width.shown(), height.shown(), depth.shown(), format.shown(), type_.shown(), pixels.shown()]);
    }

    fn transform_feedback_varyings(&self, program: u32, varyings: &[&core::ffi::CStr], buffer_mode: u32) {
        self.logged("transform_feedback_varyings", &[program.shown(), varyings.shown(), buffer_mode.shown()]);
    }

    fn uniform1f(&self, location: i32, v0: f32) {
        self.logged("uniform1f", &[location.shown(), v0.shown()]);
    }

    fn uniform1fv(&self, location: i32, value: &[f32]) {
        self.logged("uniform1fv", &[location.shown(), value.shown()]);
    }

    fn uniform1i(&self, location: i32, v0: i32) {
        self.logged("uniform1i", &[location.shown(), v0.shown()]);
    }

    fn uniform1iv(&self, location: i32, value: &[i32]) {
        self.logged("uniform1iv", &[location.shown(), value.shown()]);
    }

    fn uniform1ui(&self, location: i32, v0: u32) {
        self.logged("uniform1ui", &[location.shown(), v0.shown()]);
    }

    fn uniform1uiv(&self, location: i32, value: &[u32]) {
        self.logged("uniform1uiv", &[location.shown(), value.shown()]);
    }

    fn uniform2f(&self, location: i32, v0: f32, v1: f32) {
        self.logged("uniform2f", &[location.shown(), v0.shown(), v1.shown()]);
    }

    fn uniform2fv(&self, location: i32, value: &[f32]) {
        self.logged("uniform2fv", &[location.shown(), value.shown()]);
    }

    fn uniform2iv(&self, location: i32, value: &[i32]) {
        self.logged("uniform2iv", &[location.shown(), value.shown()]);
    }

    fn uniform2uiv(&self, location: i32, value: &[u32]) {
        self.logged("uniform2uiv", &[location.shown(), value.shown()]);
    }

    fn uniform3fv(&self, location: i32, value: &[f32]) {
        self.logged("uniform3fv", &[location.shown(), value.shown()]);
    }

    fn uniform3i(&self, location: i32, v0: i32, v1: i32, v2: i32) {
        self.logged("uniform3i", &[location.shown(), v0.shown(), v1.shown(), v2.shown()]);
    }

    fn uniform3iv(&self, location: i32, value: &[i32]) {
        self.logged("uniform3iv", &[location.shown(), value.shown()]);
    }

    fn uniform3uiv(&self, location: i32, value: &[u32]) {
        self.logged("uniform3uiv", &[location.shown(), value.shown()]);
    }

    fn uniform4fv(&self, location: i32, value: &[f32]) {
        self.logged("uniform4fv", &[location.shown(), value.shown()]);
    }

    fn uniform4iv(&self, location: i32, value: &[i32]) {
        self.logged("uniform4iv", &[location.shown(), value.shown()]);
    }

    fn uniform4uiv(&self, location: i32, value: &[u32]) {
        self.logged("uniform4uiv", &[location.shown(), value.shown()]);
    }

    fn uniform_block_binding(&self, program: u32, uniform_block_index: u32, uniform_block_binding: u32) {
        self.logged("uniform_block_binding", &[program.shown(), uniform_block_index.shown(), uniform_block_binding.shown()]);
    }

    fn uniform_matrix2fv(&self, location: i32, transpose: bool, value: &[f32]) {
        self.logged("uniform_matrix2fv", &[location.shown(), transpose.shown(), value.shown()]);
    }

    fn uniform_matrix2x3fv(&self, location: i32, transpose: bool, value: &[f32]) {
        self.logged("uniform_matrix2x3fv", &[location.shown(), transpose.shown(), value.shown()]);
    }

    fn uniform_matrix2x4fv(&self, location: i32, transpose: bool, value: &[f32]) {
        self.logged("uniform_matrix2x4fv", &[location.shown(), transpose.shown(), value.shown()]);
    }

    fn uniform_matrix3fv(&self, location: i32, transpose: bool, value: &[f32]) {
        self.logged("uniform_matrix3fv", &[location.shown(), transpose.shown(), value.shown()]);
    }

    fn uniform_matrix3x2fv(&self, location: i32, transpose: bool, value: &[f32]) {
        self.logged("uniform_matrix3x2fv", &[location.shown(), transpose.shown(), value.shown()]);
    }

    fn uniform_matrix3x4fv(&self, location: i32, transpose: bool, value: &[f32]) {
        self.logged("uniform_matrix3x4fv", &[location.shown(), transpose.shown(), value.shown()]);
    }

    fn uniform_matrix4fv(&self, location: i32, transpose: bool, value: &[f32]) {
        self.logged("uniform_matrix4fv", &[location.shown(), transpose.shown(), value.shown()]);
    }

    fn uniform_matrix4x2fv(&self, location: i32, transpose: bool, value: &[f32]) {
        self.logged("uniform_matrix4x2fv", &[location.shown(), transpose.shown(), value.shown()]);
    }

    fn uniform_matrix4x3fv(&self, location: i32, transpose: bool, value: &[f32]) {
        self.logged("uniform_matrix4x3fv", &[location.shown(), transpose.shown(), value.shown()]);
    }

    fn use_program(&self, program: u32) {
        self.logged("use_program", &[program.shown()]);
    }

    fn vertex_attrib_divisor(&self, index: u32, divisor: u32) {
        self.logged("vertex_attrib_divisor", &[index.shown(), divisor.shown()]);
    }

    fn vertex_attrib_i_pointer(&self, index: u32, size: i32, type_: u32, stride: i32, pointer: u64) {
        self.logged("vertex_attrib_i_pointer", &[index.shown(), size.shown(), type_.shown(), stride.shown(), pointer.shown()]);
    }

    fn vertex_attrib_pointer(&self, index: u32, size: i32, type_: u32, normalized: bool, stride: i32, pointer: u64) {
        self.logged("vertex_attrib_pointer", &[index.shown(), size.shown(), type_.shown(), normalized.shown(), stride.shown(), pointer.shown()]);
    }

    fn viewport(&self, x: i32, y: i32, width: i32, height: i32) {
        self.logged("viewport", &[x.shown(), y.shown(), width.shown(), height.shown()]);
    }

    fn blend_equation_separatei_oes(&self, buf: u32, mode_rgb: u32, mode_alpha: u32) -> Option<()> {
        self.logged("blend_equation_separatei_oes", &[buf.shown(), mode_rgb.shown(), mode_alpha.shown()]);
        <Option<()>>::default()
    }

    fn blend_func_separatei_oes(&self, buf: u32, src_rgb: u32, dst_rgb: u32, src_alpha: u32, dst_alpha: u32) -> Option<()> {
        self.logged("blend_func_separatei_oes", &[buf.shown(), src_rgb.shown(), dst_rgb.shown(), src_alpha.shown(), dst_alpha.shown()]);
        <Option<()>>::default()
    }

    fn clip_control_ext(&self, origin: u32, depth: u32) -> Option<()> {
        self.logged("clip_control_ext", &[origin.shown(), depth.shown()]);
        <Option<()>>::default()
    }

    fn color_maski_oes(&self, index: u32, r: bool, g: bool, b: bool, a: bool) -> Option<()> {
        self.logged("color_maski_oes", &[index.shown(), r.shown(), g.shown(), b.shown(), a.shown()]);
        <Option<()>>::default()
    }

    fn disablei_oes(&self, target: u32, index: u32) -> Option<()> {
        self.logged("disablei_oes", &[target.shown(), index.shown()]);
        <Option<()>>::default()
    }

    fn enablei_oes(&self, target: u32, index: u32) -> Option<()> {
        self.logged("enablei_oes", &[target.shown(), index.shown()]);
        <Option<()>>::default()
    }

    fn get_query_objectui64v_ext(&self, id: u32, pname: u32, params: &mut [u64]) -> Option<()> {
        self.logged("get_query_objectui64v_ext", &[id.shown(), pname.shown(), params.shown()]);
        <Option<()>>::default()
    }

    fn get_queryiv_ext(&self, target: u32, pname: u32, params: &mut [i32]) -> Option<()> {
        self.logged("get_queryiv_ext", &[target.shown(), pname.shown(), params.shown()]);
        <Option<()>>::default()
    }

    fn polygon_mode_angle(&self, face: u32, mode: u32) -> Option<()> {
        self.logged("polygon_mode_angle", &[face.shown(), mode.shown()]);
        <Option<()>>::default()
    }

    fn polygon_offset_clamp_ext(&self, factor: f32, units: f32, clamp: f32) -> Option<()> {
        self.logged("polygon_offset_clamp_ext", &[factor.shown(), units.shown(), clamp.shown()]);
        <Option<()>>::default()
    }

    fn provoking_vertex_angle(&self, provoke_mode: u32) -> Option<()> {
        self.logged("provoking_vertex_angle", &[provoke_mode.shown()]);
        <Option<()>>::default()
    }

    fn query_counter_ext(&self, id: u32, target: u32) -> Option<()> {
        self.logged("query_counter_ext", &[id.shown(), target.shown()]);
        <Option<()>>::default()
    }

    fn map_buffer_range_read(&self, target: u32, offset: i64, data: &mut [u8]) -> bool {
        self.logged("map_buffer_range_read", &[target.shown(), offset.shown(), data.shown()]);
        <bool>::default()
    }
}

/// An implementation of `OpenGlEs` that forwards every call to `G`, but those of the method `L` names: they reach nothing and
/// answer their return type's default. A lie each suite function must refuse.
pub struct Dropping<G, L> {
    inner: G,
    lie: core::marker::PhantomData<L>,
}

impl<G, L> Dropping<G, L> {
    /// The implementation it forwards to.
    pub fn inner(&self) -> &G {
        &self.inner
    }
}

impl<E: wcontainers_egl::Egl, G: OnEgl<E>, L: Dropped> OnEgl<E> for Dropping<G, L> {
    fn new(egl: &E, display: &E::Display, context: &E::Context, draw: Option<&E::Surface>, read: Option<&E::Surface>) -> Option<Self> {
        G::new(egl, display, context, draw, read).map(|inner| Dropping { inner, lie: core::marker::PhantomData })
    }
}

impl<G: OpenGlEs, L: Dropped> OpenGlEs for Dropping<G, L> {
    type Fence = G::Fence;

    fn active_texture(&self, texture: u32) {
        if L::METHOD == "active_texture" {
            return;
        }
        self.inner.active_texture(texture)
    }

    fn attach_shader(&self, program: u32, shader: u32) {
        if L::METHOD == "attach_shader" {
            return;
        }
        self.inner.attach_shader(program, shader)
    }

    fn begin_query(&self, target: u32, id: u32) {
        if L::METHOD == "begin_query" {
            return;
        }
        self.inner.begin_query(target, id)
    }

    fn begin_transform_feedback(&self, primitive_mode: u32) {
        if L::METHOD == "begin_transform_feedback" {
            return;
        }
        self.inner.begin_transform_feedback(primitive_mode)
    }

    fn bind_buffer(&self, target: u32, buffer: u32) {
        if L::METHOD == "bind_buffer" {
            return;
        }
        self.inner.bind_buffer(target, buffer)
    }

    fn bind_buffer_base(&self, target: u32, index: u32, buffer: u32) {
        if L::METHOD == "bind_buffer_base" {
            return;
        }
        self.inner.bind_buffer_base(target, index, buffer)
    }

    fn bind_buffer_range(&self, target: u32, index: u32, buffer: u32, offset: i64, size: i64) {
        if L::METHOD == "bind_buffer_range" {
            return;
        }
        self.inner.bind_buffer_range(target, index, buffer, offset, size)
    }

    fn bind_framebuffer(&self, target: u32, framebuffer: u32) {
        if L::METHOD == "bind_framebuffer" {
            return;
        }
        self.inner.bind_framebuffer(target, framebuffer)
    }

    fn bind_renderbuffer(&self, target: u32, renderbuffer: u32) {
        if L::METHOD == "bind_renderbuffer" {
            return;
        }
        self.inner.bind_renderbuffer(target, renderbuffer)
    }

    fn bind_sampler(&self, unit: u32, sampler: u32) {
        if L::METHOD == "bind_sampler" {
            return;
        }
        self.inner.bind_sampler(unit, sampler)
    }

    fn bind_texture(&self, target: u32, texture: u32) {
        if L::METHOD == "bind_texture" {
            return;
        }
        self.inner.bind_texture(target, texture)
    }

    fn bind_vertex_array(&self, array: u32) {
        if L::METHOD == "bind_vertex_array" {
            return;
        }
        self.inner.bind_vertex_array(array)
    }

    fn blend_color(&self, red: f32, green: f32, blue: f32, alpha: f32) {
        if L::METHOD == "blend_color" {
            return;
        }
        self.inner.blend_color(red, green, blue, alpha)
    }

    fn blend_equation_separate(&self, mode_rgb: u32, mode_alpha: u32) {
        if L::METHOD == "blend_equation_separate" {
            return;
        }
        self.inner.blend_equation_separate(mode_rgb, mode_alpha)
    }

    fn blend_func_separate(&self, sfactor_rgb: u32, dfactor_rgb: u32, sfactor_alpha: u32, dfactor_alpha: u32) {
        if L::METHOD == "blend_func_separate" {
            return;
        }
        self.inner.blend_func_separate(sfactor_rgb, dfactor_rgb, sfactor_alpha, dfactor_alpha)
    }

    fn blit_framebuffer(&self, src_x0: i32, src_y0: i32, src_x1: i32, src_y1: i32, dst_x0: i32, dst_y0: i32, dst_x1: i32, dst_y1: i32, mask: u32, filter: u32) {
        if L::METHOD == "blit_framebuffer" {
            return;
        }
        self.inner.blit_framebuffer(src_x0, src_y0, src_x1, src_y1, dst_x0, dst_y0, dst_x1, dst_y1, mask, filter)
    }

    fn buffer_data(&self, target: u32, size: i64, data: Option<&[u8]>, usage: u32) {
        if L::METHOD == "buffer_data" {
            return;
        }
        self.inner.buffer_data(target, size, data, usage)
    }

    fn buffer_sub_data(&self, target: u32, offset: i64, data: &[u8]) {
        if L::METHOD == "buffer_sub_data" {
            return;
        }
        self.inner.buffer_sub_data(target, offset, data)
    }

    fn check_framebuffer_status(&self, target: u32) -> u32 {
        if L::METHOD == "check_framebuffer_status" {
            return <u32>::default();
        }
        self.inner.check_framebuffer_status(target)
    }

    fn clear_bufferfi(&self, buffer: u32, drawbuffer: i32, depth: f32, stencil: i32) {
        if L::METHOD == "clear_bufferfi" {
            return;
        }
        self.inner.clear_bufferfi(buffer, drawbuffer, depth, stencil)
    }

    fn clear_bufferfv(&self, buffer: u32, drawbuffer: i32, value: &[f32]) {
        if L::METHOD == "clear_bufferfv" {
            return;
        }
        self.inner.clear_bufferfv(buffer, drawbuffer, value)
    }

    fn clear_bufferiv(&self, buffer: u32, drawbuffer: i32, value: &[i32]) {
        if L::METHOD == "clear_bufferiv" {
            return;
        }
        self.inner.clear_bufferiv(buffer, drawbuffer, value)
    }

    fn clear_bufferuiv(&self, buffer: u32, drawbuffer: i32, value: &[u32]) {
        if L::METHOD == "clear_bufferuiv" {
            return;
        }
        self.inner.clear_bufferuiv(buffer, drawbuffer, value)
    }

    fn client_wait_sync(&self, sync: &Self::Fence, flags: u32, timeout: u64) -> u32 {
        if L::METHOD == "client_wait_sync" {
            return <u32>::default();
        }
        self.inner.client_wait_sync(sync, flags, timeout)
    }

    fn color_mask(&self, red: bool, green: bool, blue: bool, alpha: bool) {
        if L::METHOD == "color_mask" {
            return;
        }
        self.inner.color_mask(red, green, blue, alpha)
    }

    fn compile_shader(&self, shader: u32) {
        if L::METHOD == "compile_shader" {
            return;
        }
        self.inner.compile_shader(shader)
    }

    fn compressed_tex_sub_image_2d(&self, target: u32, level: i32, xoffset: i32, yoffset: i32, width: i32, height: i32, format: u32, data: CompressedPixelUnpack<'_>) {
        if L::METHOD == "compressed_tex_sub_image_2d" {
            return;
        }
        self.inner.compressed_tex_sub_image_2d(target, level, xoffset, yoffset, width, height, format, data)
    }

    fn compressed_tex_sub_image_3d(&self, target: u32, level: i32, xoffset: i32, yoffset: i32, zoffset: i32, width: i32, height: i32, depth: i32, format: u32, data: CompressedPixelUnpack<'_>) {
        if L::METHOD == "compressed_tex_sub_image_3d" {
            return;
        }
        self.inner.compressed_tex_sub_image_3d(target, level, xoffset, yoffset, zoffset, width, height, depth, format, data)
    }

    fn copy_buffer_sub_data(&self, read_target: u32, write_target: u32, read_offset: i64, write_offset: i64, size: i64) {
        if L::METHOD == "copy_buffer_sub_data" {
            return;
        }
        self.inner.copy_buffer_sub_data(read_target, write_target, read_offset, write_offset, size)
    }

    fn copy_tex_sub_image_2d(&self, target: u32, level: i32, xoffset: i32, yoffset: i32, x: i32, y: i32, width: i32, height: i32) {
        if L::METHOD == "copy_tex_sub_image_2d" {
            return;
        }
        self.inner.copy_tex_sub_image_2d(target, level, xoffset, yoffset, x, y, width, height)
    }

    fn copy_tex_sub_image_3d(&self, target: u32, level: i32, xoffset: i32, yoffset: i32, zoffset: i32, x: i32, y: i32, width: i32, height: i32) {
        if L::METHOD == "copy_tex_sub_image_3d" {
            return;
        }
        self.inner.copy_tex_sub_image_3d(target, level, xoffset, yoffset, zoffset, x, y, width, height)
    }

    fn create_program(&self) -> u32 {
        if L::METHOD == "create_program" {
            return <u32>::default();
        }
        self.inner.create_program()
    }

    fn create_shader(&self, type_: u32) -> u32 {
        if L::METHOD == "create_shader" {
            return <u32>::default();
        }
        self.inner.create_shader(type_)
    }

    fn cull_face(&self, mode: u32) {
        if L::METHOD == "cull_face" {
            return;
        }
        self.inner.cull_face(mode)
    }

    fn delete_buffers(&self, buffers: &[u32]) {
        if L::METHOD == "delete_buffers" {
            return;
        }
        self.inner.delete_buffers(buffers)
    }

    fn delete_framebuffers(&self, framebuffers: &[u32]) {
        if L::METHOD == "delete_framebuffers" {
            return;
        }
        self.inner.delete_framebuffers(framebuffers)
    }

    fn delete_program(&self, program: u32) {
        if L::METHOD == "delete_program" {
            return;
        }
        self.inner.delete_program(program)
    }

    fn delete_queries(&self, ids: &[u32]) {
        if L::METHOD == "delete_queries" {
            return;
        }
        self.inner.delete_queries(ids)
    }

    fn delete_renderbuffers(&self, renderbuffers: &[u32]) {
        if L::METHOD == "delete_renderbuffers" {
            return;
        }
        self.inner.delete_renderbuffers(renderbuffers)
    }

    fn delete_samplers(&self, samplers: &[u32]) {
        if L::METHOD == "delete_samplers" {
            return;
        }
        self.inner.delete_samplers(samplers)
    }

    fn delete_shader(&self, shader: u32) {
        if L::METHOD == "delete_shader" {
            return;
        }
        self.inner.delete_shader(shader)
    }

    fn delete_sync(&self, sync: &Self::Fence) {
        if L::METHOD == "delete_sync" {
            return;
        }
        self.inner.delete_sync(sync)
    }

    fn delete_textures(&self, textures: &[u32]) {
        if L::METHOD == "delete_textures" {
            return;
        }
        self.inner.delete_textures(textures)
    }

    fn delete_vertex_arrays(&self, arrays: &[u32]) {
        if L::METHOD == "delete_vertex_arrays" {
            return;
        }
        self.inner.delete_vertex_arrays(arrays)
    }

    fn depth_func(&self, func: u32) {
        if L::METHOD == "depth_func" {
            return;
        }
        self.inner.depth_func(func)
    }

    fn depth_mask(&self, flag: bool) {
        if L::METHOD == "depth_mask" {
            return;
        }
        self.inner.depth_mask(flag)
    }

    fn depth_rangef(&self, n: f32, f: f32) {
        if L::METHOD == "depth_rangef" {
            return;
        }
        self.inner.depth_rangef(n, f)
    }

    fn detach_shader(&self, program: u32, shader: u32) {
        if L::METHOD == "detach_shader" {
            return;
        }
        self.inner.detach_shader(program, shader)
    }

    fn disable(&self, cap: u32) {
        if L::METHOD == "disable" {
            return;
        }
        self.inner.disable(cap)
    }

    fn disable_vertex_attrib_array(&self, index: u32) {
        if L::METHOD == "disable_vertex_attrib_array" {
            return;
        }
        self.inner.disable_vertex_attrib_array(index)
    }

    fn draw_arrays(&self, mode: u32, first: i32, count: i32) {
        if L::METHOD == "draw_arrays" {
            return;
        }
        self.inner.draw_arrays(mode, first, count)
    }

    fn draw_arrays_instanced(&self, mode: u32, first: i32, count: i32, instancecount: i32) {
        if L::METHOD == "draw_arrays_instanced" {
            return;
        }
        self.inner.draw_arrays_instanced(mode, first, count, instancecount)
    }

    fn draw_buffers(&self, bufs: &[u32]) {
        if L::METHOD == "draw_buffers" {
            return;
        }
        self.inner.draw_buffers(bufs)
    }

    fn draw_elements_instanced(&self, mode: u32, count: i32, type_: u32, indices: u64, instancecount: i32) {
        if L::METHOD == "draw_elements_instanced" {
            return;
        }
        self.inner.draw_elements_instanced(mode, count, type_, indices, instancecount)
    }

    fn enable(&self, cap: u32) {
        if L::METHOD == "enable" {
            return;
        }
        self.inner.enable(cap)
    }

    fn enable_vertex_attrib_array(&self, index: u32) {
        if L::METHOD == "enable_vertex_attrib_array" {
            return;
        }
        self.inner.enable_vertex_attrib_array(index)
    }

    fn end_query(&self, target: u32) {
        if L::METHOD == "end_query" {
            return;
        }
        self.inner.end_query(target)
    }

    fn end_transform_feedback(&self) {
        if L::METHOD == "end_transform_feedback" {
            return;
        }
        self.inner.end_transform_feedback()
    }

    fn fence_sync(&self, condition: u32, flags: u32) -> Option<Self::Fence> {
        if L::METHOD == "fence_sync" {
            return <Option<Self::Fence>>::default();
        }
        self.inner.fence_sync(condition, flags)
    }

    fn finish(&self) {
        if L::METHOD == "finish" {
            return;
        }
        self.inner.finish()
    }

    fn flush(&self) {
        if L::METHOD == "flush" {
            return;
        }
        self.inner.flush()
    }

    fn framebuffer_renderbuffer(&self, target: u32, attachment: u32, renderbuffertarget: u32, renderbuffer: u32) {
        if L::METHOD == "framebuffer_renderbuffer" {
            return;
        }
        self.inner.framebuffer_renderbuffer(target, attachment, renderbuffertarget, renderbuffer)
    }

    fn framebuffer_texture_2d(&self, target: u32, attachment: u32, textarget: u32, texture: u32, level: i32) {
        if L::METHOD == "framebuffer_texture_2d" {
            return;
        }
        self.inner.framebuffer_texture_2d(target, attachment, textarget, texture, level)
    }

    fn framebuffer_texture_layer(&self, target: u32, attachment: u32, texture: u32, level: i32, layer: i32) {
        if L::METHOD == "framebuffer_texture_layer" {
            return;
        }
        self.inner.framebuffer_texture_layer(target, attachment, texture, level, layer)
    }

    fn front_face(&self, mode: u32) {
        if L::METHOD == "front_face" {
            return;
        }
        self.inner.front_face(mode)
    }

    fn gen_buffers(&self, buffers: &mut [u32]) {
        if L::METHOD == "gen_buffers" {
            return;
        }
        self.inner.gen_buffers(buffers)
    }

    fn gen_framebuffers(&self, framebuffers: &mut [u32]) {
        if L::METHOD == "gen_framebuffers" {
            return;
        }
        self.inner.gen_framebuffers(framebuffers)
    }

    fn gen_queries(&self, ids: &mut [u32]) {
        if L::METHOD == "gen_queries" {
            return;
        }
        self.inner.gen_queries(ids)
    }

    fn gen_renderbuffers(&self, renderbuffers: &mut [u32]) {
        if L::METHOD == "gen_renderbuffers" {
            return;
        }
        self.inner.gen_renderbuffers(renderbuffers)
    }

    fn gen_samplers(&self, samplers: &mut [u32]) {
        if L::METHOD == "gen_samplers" {
            return;
        }
        self.inner.gen_samplers(samplers)
    }

    fn gen_textures(&self, textures: &mut [u32]) {
        if L::METHOD == "gen_textures" {
            return;
        }
        self.inner.gen_textures(textures)
    }

    fn gen_vertex_arrays(&self, arrays: &mut [u32]) {
        if L::METHOD == "gen_vertex_arrays" {
            return;
        }
        self.inner.gen_vertex_arrays(arrays)
    }

    fn generate_mipmap(&self, target: u32) {
        if L::METHOD == "generate_mipmap" {
            return;
        }
        self.inner.generate_mipmap(target)
    }

    fn get_booleanv(&self, pname: u32, data: &mut [bool]) {
        if L::METHOD == "get_booleanv" {
            return;
        }
        self.inner.get_booleanv(pname, data)
    }

    fn get_error(&self) -> u32 {
        if L::METHOD == "get_error" {
            return <u32>::default();
        }
        self.inner.get_error()
    }

    fn get_floatv(&self, pname: u32, data: &mut [f32]) {
        if L::METHOD == "get_floatv" {
            return;
        }
        self.inner.get_floatv(pname, data)
    }

    fn get_integer64v(&self, pname: u32, data: &mut [i64]) {
        if L::METHOD == "get_integer64v" {
            return;
        }
        self.inner.get_integer64v(pname, data)
    }

    fn get_integerv(&self, pname: u32, data: &mut [i32]) {
        if L::METHOD == "get_integerv" {
            return;
        }
        self.inner.get_integerv(pname, data)
    }

    fn get_internalformativ(&self, target: u32, internalformat: u32, pname: u32, params: &mut [i32]) {
        if L::METHOD == "get_internalformativ" {
            return;
        }
        self.inner.get_internalformativ(target, internalformat, pname, params)
    }

    fn get_program_info_log(&self, program: u32, info_log: &mut [u8]) -> i32 {
        if L::METHOD == "get_program_info_log" {
            return <i32>::default();
        }
        self.inner.get_program_info_log(program, info_log)
    }

    fn get_programiv(&self, program: u32, pname: u32, params: &mut [i32]) {
        if L::METHOD == "get_programiv" {
            return;
        }
        self.inner.get_programiv(program, pname, params)
    }

    fn get_query_objectuiv(&self, id: u32, pname: u32, params: &mut [u32]) {
        if L::METHOD == "get_query_objectuiv" {
            return;
        }
        self.inner.get_query_objectuiv(id, pname, params)
    }

    fn get_shader_info_log(&self, shader: u32, info_log: &mut [u8]) -> i32 {
        if L::METHOD == "get_shader_info_log" {
            return <i32>::default();
        }
        self.inner.get_shader_info_log(shader, info_log)
    }

    fn get_shaderiv(&self, shader: u32, pname: u32, params: &mut [i32]) {
        if L::METHOD == "get_shaderiv" {
            return;
        }
        self.inner.get_shaderiv(shader, pname, params)
    }

    fn get_string(&self, name: u32) -> Option<Vec<u8>> {
        if L::METHOD == "get_string" {
            return <Option<Vec<u8>>>::default();
        }
        hidden(self.inner.get_string(name), L::HIDDEN)
    }

    fn get_stringi(&self, name: u32, index: u32) -> Option<Vec<u8>> {
        if L::METHOD == "get_stringi" {
            return <Option<Vec<u8>>>::default();
        }
        hidden(self.inner.get_stringi(name, index), L::HIDDEN)
    }

    fn get_synciv(&self, sync: &Self::Fence, pname: u32, values: &mut [i32]) -> i32 {
        if L::METHOD == "get_synciv" {
            return <i32>::default();
        }
        self.inner.get_synciv(sync, pname, values)
    }

    fn get_uniform_block_index(&self, program: u32, uniform_block_name: &core::ffi::CStr) -> u32 {
        if L::METHOD == "get_uniform_block_index" {
            return <u32>::default();
        }
        self.inner.get_uniform_block_index(program, uniform_block_name)
    }

    fn get_uniform_location(&self, program: u32, name: &core::ffi::CStr) -> i32 {
        if L::METHOD == "get_uniform_location" {
            return <i32>::default();
        }
        self.inner.get_uniform_location(program, name)
    }

    fn get_vertex_attribiv(&self, index: u32, pname: u32, params: &mut [i32]) {
        if L::METHOD == "get_vertex_attribiv" {
            return;
        }
        self.inner.get_vertex_attribiv(index, pname, params)
    }

    fn invalidate_framebuffer(&self, target: u32, attachments: &[u32]) {
        if L::METHOD == "invalidate_framebuffer" {
            return;
        }
        self.inner.invalidate_framebuffer(target, attachments)
    }

    fn link_program(&self, program: u32) {
        if L::METHOD == "link_program" {
            return;
        }
        self.inner.link_program(program)
    }

    fn pixel_storei(&self, pname: u32, param: i32) {
        if L::METHOD == "pixel_storei" {
            return;
        }
        self.inner.pixel_storei(pname, param)
    }

    fn polygon_offset(&self, factor: f32, units: f32) {
        if L::METHOD == "polygon_offset" {
            return;
        }
        self.inner.polygon_offset(factor, units)
    }

    fn read_pixels(&self, x: i32, y: i32, width: i32, height: i32, format: u32, type_: u32, pixels: PixelPack<'_>) {
        if L::METHOD == "read_pixels" {
            return;
        }
        self.inner.read_pixels(x, y, width, height, format, type_, pixels)
    }

    fn renderbuffer_storage(&self, target: u32, internalformat: u32, width: i32, height: i32) {
        if L::METHOD == "renderbuffer_storage" {
            return;
        }
        self.inner.renderbuffer_storage(target, internalformat, width, height)
    }

    fn renderbuffer_storage_multisample(&self, target: u32, samples: i32, internalformat: u32, width: i32, height: i32) {
        if L::METHOD == "renderbuffer_storage_multisample" {
            return;
        }
        self.inner.renderbuffer_storage_multisample(target, samples, internalformat, width, height)
    }

    fn sampler_parameterf(&self, sampler: u32, pname: u32, param: f32) {
        if L::METHOD == "sampler_parameterf" {
            return;
        }
        self.inner.sampler_parameterf(sampler, pname, param)
    }

    fn sampler_parameteri(&self, sampler: u32, pname: u32, param: i32) {
        if L::METHOD == "sampler_parameteri" {
            return;
        }
        self.inner.sampler_parameteri(sampler, pname, param)
    }

    fn scissor(&self, x: i32, y: i32, width: i32, height: i32) {
        if L::METHOD == "scissor" {
            return;
        }
        self.inner.scissor(x, y, width, height)
    }

    fn shader_source(&self, shader: u32, string: &[&[u8]]) {
        if L::METHOD == "shader_source" {
            return;
        }
        self.inner.shader_source(shader, string)
    }

    fn stencil_func(&self, func: u32, ref_: i32, mask: u32) {
        if L::METHOD == "stencil_func" {
            return;
        }
        self.inner.stencil_func(func, ref_, mask)
    }

    fn stencil_func_separate(&self, face: u32, func: u32, ref_: i32, mask: u32) {
        if L::METHOD == "stencil_func_separate" {
            return;
        }
        self.inner.stencil_func_separate(face, func, ref_, mask)
    }

    fn stencil_mask(&self, mask: u32) {
        if L::METHOD == "stencil_mask" {
            return;
        }
        self.inner.stencil_mask(mask)
    }

    fn stencil_op(&self, fail: u32, zfail: u32, zpass: u32) {
        if L::METHOD == "stencil_op" {
            return;
        }
        self.inner.stencil_op(fail, zfail, zpass)
    }

    fn stencil_op_separate(&self, face: u32, sfail: u32, dpfail: u32, dppass: u32) {
        if L::METHOD == "stencil_op_separate" {
            return;
        }
        self.inner.stencil_op_separate(face, sfail, dpfail, dppass)
    }

    fn tex_parameteri(&self, target: u32, pname: u32, param: i32) {
        if L::METHOD == "tex_parameteri" {
            return;
        }
        self.inner.tex_parameteri(target, pname, param)
    }

    fn tex_storage_2d(&self, target: u32, levels: i32, internalformat: u32, width: i32, height: i32) {
        if L::METHOD == "tex_storage_2d" {
            return;
        }
        self.inner.tex_storage_2d(target, levels, internalformat, width, height)
    }

    fn tex_storage_3d(&self, target: u32, levels: i32, internalformat: u32, width: i32, height: i32, depth: i32) {
        if L::METHOD == "tex_storage_3d" {
            return;
        }
        self.inner.tex_storage_3d(target, levels, internalformat, width, height, depth)
    }

    fn tex_sub_image_2d(&self, target: u32, level: i32, xoffset: i32, yoffset: i32, width: i32, height: i32, format: u32, type_: u32, pixels: PixelUnpack<'_>) {
        if L::METHOD == "tex_sub_image_2d" {
            return;
        }
        self.inner.tex_sub_image_2d(target, level, xoffset, yoffset, width, height, format, type_, pixels)
    }

    fn tex_sub_image_3d(&self, target: u32, level: i32, xoffset: i32, yoffset: i32, zoffset: i32, width: i32, height: i32, depth: i32, format: u32, type_: u32, pixels: PixelUnpack<'_>) {
        if L::METHOD == "tex_sub_image_3d" {
            return;
        }
        self.inner.tex_sub_image_3d(target, level, xoffset, yoffset, zoffset, width, height, depth, format, type_, pixels)
    }

    fn transform_feedback_varyings(&self, program: u32, varyings: &[&core::ffi::CStr], buffer_mode: u32) {
        if L::METHOD == "transform_feedback_varyings" {
            return;
        }
        self.inner.transform_feedback_varyings(program, varyings, buffer_mode)
    }

    fn uniform1f(&self, location: i32, v0: f32) {
        if L::METHOD == "uniform1f" {
            return;
        }
        self.inner.uniform1f(location, v0)
    }

    fn uniform1fv(&self, location: i32, value: &[f32]) {
        if L::METHOD == "uniform1fv" {
            return;
        }
        self.inner.uniform1fv(location, value)
    }

    fn uniform1i(&self, location: i32, v0: i32) {
        if L::METHOD == "uniform1i" {
            return;
        }
        self.inner.uniform1i(location, v0)
    }

    fn uniform1iv(&self, location: i32, value: &[i32]) {
        if L::METHOD == "uniform1iv" {
            return;
        }
        self.inner.uniform1iv(location, value)
    }

    fn uniform1ui(&self, location: i32, v0: u32) {
        if L::METHOD == "uniform1ui" {
            return;
        }
        self.inner.uniform1ui(location, v0)
    }

    fn uniform1uiv(&self, location: i32, value: &[u32]) {
        if L::METHOD == "uniform1uiv" {
            return;
        }
        self.inner.uniform1uiv(location, value)
    }

    fn uniform2f(&self, location: i32, v0: f32, v1: f32) {
        if L::METHOD == "uniform2f" {
            return;
        }
        self.inner.uniform2f(location, v0, v1)
    }

    fn uniform2fv(&self, location: i32, value: &[f32]) {
        if L::METHOD == "uniform2fv" {
            return;
        }
        self.inner.uniform2fv(location, value)
    }

    fn uniform2iv(&self, location: i32, value: &[i32]) {
        if L::METHOD == "uniform2iv" {
            return;
        }
        self.inner.uniform2iv(location, value)
    }

    fn uniform2uiv(&self, location: i32, value: &[u32]) {
        if L::METHOD == "uniform2uiv" {
            return;
        }
        self.inner.uniform2uiv(location, value)
    }

    fn uniform3fv(&self, location: i32, value: &[f32]) {
        if L::METHOD == "uniform3fv" {
            return;
        }
        self.inner.uniform3fv(location, value)
    }

    fn uniform3i(&self, location: i32, v0: i32, v1: i32, v2: i32) {
        if L::METHOD == "uniform3i" {
            return;
        }
        self.inner.uniform3i(location, v0, v1, v2)
    }

    fn uniform3iv(&self, location: i32, value: &[i32]) {
        if L::METHOD == "uniform3iv" {
            return;
        }
        self.inner.uniform3iv(location, value)
    }

    fn uniform3uiv(&self, location: i32, value: &[u32]) {
        if L::METHOD == "uniform3uiv" {
            return;
        }
        self.inner.uniform3uiv(location, value)
    }

    fn uniform4fv(&self, location: i32, value: &[f32]) {
        if L::METHOD == "uniform4fv" {
            return;
        }
        self.inner.uniform4fv(location, value)
    }

    fn uniform4iv(&self, location: i32, value: &[i32]) {
        if L::METHOD == "uniform4iv" {
            return;
        }
        self.inner.uniform4iv(location, value)
    }

    fn uniform4uiv(&self, location: i32, value: &[u32]) {
        if L::METHOD == "uniform4uiv" {
            return;
        }
        self.inner.uniform4uiv(location, value)
    }

    fn uniform_block_binding(&self, program: u32, uniform_block_index: u32, uniform_block_binding: u32) {
        if L::METHOD == "uniform_block_binding" {
            return;
        }
        self.inner.uniform_block_binding(program, uniform_block_index, uniform_block_binding)
    }

    fn uniform_matrix2fv(&self, location: i32, transpose: bool, value: &[f32]) {
        if L::METHOD == "uniform_matrix2fv" {
            return;
        }
        self.inner.uniform_matrix2fv(location, transpose, value)
    }

    fn uniform_matrix2x3fv(&self, location: i32, transpose: bool, value: &[f32]) {
        if L::METHOD == "uniform_matrix2x3fv" {
            return;
        }
        self.inner.uniform_matrix2x3fv(location, transpose, value)
    }

    fn uniform_matrix2x4fv(&self, location: i32, transpose: bool, value: &[f32]) {
        if L::METHOD == "uniform_matrix2x4fv" {
            return;
        }
        self.inner.uniform_matrix2x4fv(location, transpose, value)
    }

    fn uniform_matrix3fv(&self, location: i32, transpose: bool, value: &[f32]) {
        if L::METHOD == "uniform_matrix3fv" {
            return;
        }
        self.inner.uniform_matrix3fv(location, transpose, value)
    }

    fn uniform_matrix3x2fv(&self, location: i32, transpose: bool, value: &[f32]) {
        if L::METHOD == "uniform_matrix3x2fv" {
            return;
        }
        self.inner.uniform_matrix3x2fv(location, transpose, value)
    }

    fn uniform_matrix3x4fv(&self, location: i32, transpose: bool, value: &[f32]) {
        if L::METHOD == "uniform_matrix3x4fv" {
            return;
        }
        self.inner.uniform_matrix3x4fv(location, transpose, value)
    }

    fn uniform_matrix4fv(&self, location: i32, transpose: bool, value: &[f32]) {
        if L::METHOD == "uniform_matrix4fv" {
            return;
        }
        self.inner.uniform_matrix4fv(location, transpose, value)
    }

    fn uniform_matrix4x2fv(&self, location: i32, transpose: bool, value: &[f32]) {
        if L::METHOD == "uniform_matrix4x2fv" {
            return;
        }
        self.inner.uniform_matrix4x2fv(location, transpose, value)
    }

    fn uniform_matrix4x3fv(&self, location: i32, transpose: bool, value: &[f32]) {
        if L::METHOD == "uniform_matrix4x3fv" {
            return;
        }
        self.inner.uniform_matrix4x3fv(location, transpose, value)
    }

    fn use_program(&self, program: u32) {
        if L::METHOD == "use_program" {
            return;
        }
        self.inner.use_program(program)
    }

    fn vertex_attrib_divisor(&self, index: u32, divisor: u32) {
        if L::METHOD == "vertex_attrib_divisor" {
            return;
        }
        self.inner.vertex_attrib_divisor(index, divisor)
    }

    fn vertex_attrib_i_pointer(&self, index: u32, size: i32, type_: u32, stride: i32, pointer: u64) {
        if L::METHOD == "vertex_attrib_i_pointer" {
            return;
        }
        self.inner.vertex_attrib_i_pointer(index, size, type_, stride, pointer)
    }

    fn vertex_attrib_pointer(&self, index: u32, size: i32, type_: u32, normalized: bool, stride: i32, pointer: u64) {
        if L::METHOD == "vertex_attrib_pointer" {
            return;
        }
        self.inner.vertex_attrib_pointer(index, size, type_, normalized, stride, pointer)
    }

    fn viewport(&self, x: i32, y: i32, width: i32, height: i32) {
        if L::METHOD == "viewport" {
            return;
        }
        self.inner.viewport(x, y, width, height)
    }

    fn blend_equation_separatei_oes(&self, buf: u32, mode_rgb: u32, mode_alpha: u32) -> Option<()> {
        if L::METHOD == "blend_equation_separatei_oes" {
            return L::ANSWER;
        }
        self.inner.blend_equation_separatei_oes(buf, mode_rgb, mode_alpha)
    }

    fn blend_func_separatei_oes(&self, buf: u32, src_rgb: u32, dst_rgb: u32, src_alpha: u32, dst_alpha: u32) -> Option<()> {
        if L::METHOD == "blend_func_separatei_oes" {
            return L::ANSWER;
        }
        self.inner.blend_func_separatei_oes(buf, src_rgb, dst_rgb, src_alpha, dst_alpha)
    }

    fn clip_control_ext(&self, origin: u32, depth: u32) -> Option<()> {
        if L::METHOD == "clip_control_ext" {
            return L::ANSWER;
        }
        self.inner.clip_control_ext(origin, depth)
    }

    fn color_maski_oes(&self, index: u32, r: bool, g: bool, b: bool, a: bool) -> Option<()> {
        if L::METHOD == "color_maski_oes" {
            return L::ANSWER;
        }
        self.inner.color_maski_oes(index, r, g, b, a)
    }

    fn disablei_oes(&self, target: u32, index: u32) -> Option<()> {
        if L::METHOD == "disablei_oes" {
            return L::ANSWER;
        }
        self.inner.disablei_oes(target, index)
    }

    fn enablei_oes(&self, target: u32, index: u32) -> Option<()> {
        if L::METHOD == "enablei_oes" {
            return L::ANSWER;
        }
        self.inner.enablei_oes(target, index)
    }

    fn get_query_objectui64v_ext(&self, id: u32, pname: u32, params: &mut [u64]) -> Option<()> {
        if L::METHOD == "get_query_objectui64v_ext" {
            return L::ANSWER;
        }
        self.inner.get_query_objectui64v_ext(id, pname, params)
    }

    fn get_queryiv_ext(&self, target: u32, pname: u32, params: &mut [i32]) -> Option<()> {
        if L::METHOD == "get_queryiv_ext" {
            return L::ANSWER;
        }
        self.inner.get_queryiv_ext(target, pname, params)
    }

    fn polygon_mode_angle(&self, face: u32, mode: u32) -> Option<()> {
        if L::METHOD == "polygon_mode_angle" {
            return L::ANSWER;
        }
        self.inner.polygon_mode_angle(face, mode)
    }

    fn polygon_offset_clamp_ext(&self, factor: f32, units: f32, clamp: f32) -> Option<()> {
        if L::METHOD == "polygon_offset_clamp_ext" {
            return L::ANSWER;
        }
        self.inner.polygon_offset_clamp_ext(factor, units, clamp)
    }

    fn provoking_vertex_angle(&self, provoke_mode: u32) -> Option<()> {
        if L::METHOD == "provoking_vertex_angle" {
            return L::ANSWER;
        }
        self.inner.provoking_vertex_angle(provoke_mode)
    }

    fn query_counter_ext(&self, id: u32, target: u32) -> Option<()> {
        if L::METHOD == "query_counter_ext" {
            return L::ANSWER;
        }
        self.inner.query_counter_ext(id, target)
    }

    fn map_buffer_range_read(&self, target: u32, offset: i64, data: &mut [u8]) -> bool {
        if L::METHOD == "map_buffer_range_read" {
            return <bool>::default();
        }
        self.inner.map_buffer_range_read(target, offset, data)
    }
}

/// An implementation of `Egl` whose every call that reaches one of the wrapped implementation's methods is counted,
/// by the method's place in the trait.
pub struct CountedEgl<'a, E> {
    inner: &'a E,
    calls: Vec<std::cell::Cell<u64>>,
}

impl<'a, E> CountedEgl<'a, E> {
    /// `inner` with no call counted.
    pub fn new(inner: &'a E) -> Self {
        CountedEgl { inner, calls: (0..15).map(|_| std::cell::Cell::new(0)).collect() }
    }

    fn reached(&self, at: usize) {
        if let Some(count) = self.calls.get(at) {
            count.set(count.get() + 1);
        }
    }

    /// The calls that reached each method, by its place in the trait.
    pub fn calls(&self) -> Vec<u64> {
        self.calls.iter().map(std::cell::Cell::get).collect()
    }
}

impl<E: Egl> Egl for CountedEgl<'_, E> {
    type Config = E::Config;
    type Context = E::Context;
    type Display = E::Display;
    type Surface = E::Surface;

    /// A wrapper is made only of a library already loaded.
    fn load(_folder: Option<&std::path::Path>) -> Option<Self> {
        None
    }

    fn bind_api(&self, api: u32) -> bool {
        self.reached(0);
        self.inner.bind_api(api)
    }

    fn choose_config(&self, dpy: &Self::Display, attrib_list: &[i32], configs: &mut [Option<Self::Config>]) -> Option<i32> {
        self.reached(1);
        self.inner.choose_config(dpy, attrib_list, configs)
    }

    fn create_context(&self, dpy: &Self::Display, config: &Self::Config, share_context: Option<&Self::Context>, attrib_list: &[i32]) -> Option<Self::Context> {
        self.reached(2);
        self.inner.create_context(dpy, config, share_context, attrib_list)
    }

    fn create_pbuffer_surface(&self, dpy: &Self::Display, config: &Self::Config, attrib_list: &[i32]) -> Option<Self::Surface> {
        self.reached(3);
        self.inner.create_pbuffer_surface(dpy, config, attrib_list)
    }

    fn destroy_context(&self, dpy: &Self::Display, ctx: &Self::Context) -> bool {
        self.reached(4);
        self.inner.destroy_context(dpy, ctx)
    }

    fn destroy_surface(&self, dpy: &Self::Display, surface: &Self::Surface) -> bool {
        self.reached(5);
        self.inner.destroy_surface(dpy, surface)
    }

    fn get_config_attrib(&self, dpy: &Self::Display, config: &Self::Config, attribute: i32) -> Option<i32> {
        self.reached(6);
        self.inner.get_config_attrib(dpy, config, attribute)
    }

    fn get_display(&self) -> Option<Self::Display> {
        self.reached(7);
        self.inner.get_display()
    }

    fn get_error(&self) -> i32 {
        self.reached(8);
        self.inner.get_error()
    }

    fn initialize(&self, dpy: &Self::Display) -> Option<(i32, i32)> {
        self.reached(9);
        self.inner.initialize(dpy)
    }

    fn make_current(&self, dpy: &Self::Display, draw: Option<&Self::Surface>, read: Option<&Self::Surface>, ctx: Option<&Self::Context>) -> bool {
        self.reached(10);
        self.inner.make_current(dpy, draw, read, ctx)
    }

    fn query_string(&self, dpy: Option<&Self::Display>, name: i32) -> Option<Vec<u8>> {
        self.reached(11);
        self.inner.query_string(dpy, name)
    }

    fn query_surface(&self, dpy: &Self::Display, surface: &Self::Surface, attribute: i32) -> Option<i32> {
        self.reached(12);
        self.inner.query_surface(dpy, surface, attribute)
    }

    fn swap_buffers(&self, dpy: &Self::Display, surface: &Self::Surface) -> bool {
        self.reached(13);
        self.inner.swap_buffers(dpy, surface)
    }

    fn swap_interval(&self, dpy: &Self::Display, interval: i32) -> bool {
        self.reached(14);
        self.inner.swap_interval(dpy, interval)
    }
}

/// The EGL methods of the trait (the counting wrapper's places).
pub const EGL_TRAIT_METHODS: usize = 15;

/// Calls each extension's command: for each, its name, its extensions and whether it answered.
fn extension_calls<G: OpenGlEs>(gl: &G) -> Vec<ExtensionCall> {
    let seed = 0_usize;
    let mut calls: Vec<ExtensionCall> = Vec::new();
    {
        let answered = gl.blend_equation_separatei_oes(pick(&WORDS, seed.wrapping_add(0)), pick(&WORDS, seed.wrapping_add(1)), pick(&WORDS, seed.wrapping_add(2))).is_some();
        calls.push(("blend_equation_separatei_oes", &["GL_OES_draw_buffers_indexed"], answered));
    }
    {
        let answered = gl.blend_func_separatei_oes(pick(&WORDS, seed.wrapping_add(0)), pick(&WORDS, seed.wrapping_add(1)), pick(&WORDS, seed.wrapping_add(2)), pick(&WORDS, seed.wrapping_add(3)), pick(&WORDS, seed.wrapping_add(4))).is_some();
        calls.push(("blend_func_separatei_oes", &["GL_OES_draw_buffers_indexed"], answered));
    }
    {
        let answered = gl.clip_control_ext(pick(&WORDS, seed.wrapping_add(0)), pick(&WORDS, seed.wrapping_add(1))).is_some();
        calls.push(("clip_control_ext", &["GL_EXT_clip_control"], answered));
    }
    {
        let answered = gl.color_maski_oes(pick(&WORDS, seed.wrapping_add(0)), seed.wrapping_add(1).is_multiple_of(2), seed.wrapping_add(2).is_multiple_of(2), seed.wrapping_add(3).is_multiple_of(2), seed.wrapping_add(4).is_multiple_of(2)).is_some();
        calls.push(("color_maski_oes", &["GL_OES_draw_buffers_indexed"], answered));
    }
    {
        let answered = gl.disablei_oes(pick(&WORDS, seed.wrapping_add(0)), pick(&WORDS, seed.wrapping_add(1))).is_some();
        calls.push(("disablei_oes", &["GL_OES_draw_buffers_indexed", "GL_OES_viewport_array"], answered));
    }
    {
        let answered = gl.enablei_oes(pick(&WORDS, seed.wrapping_add(0)), pick(&WORDS, seed.wrapping_add(1))).is_some();
        calls.push(("enablei_oes", &["GL_OES_draw_buffers_indexed", "GL_OES_viewport_array"], answered));
    }
    {
        let mut params = vec![0_u64; length(seed.wrapping_add(2))];
        let answered = gl.get_query_objectui64v_ext(pick(&WORDS, seed.wrapping_add(0)), pick(&WORDS, seed.wrapping_add(1)), &mut params).is_some();
        calls.push(("get_query_objectui64v_ext", &["GL_EXT_disjoint_timer_query"], answered));
    }
    {
        let mut params = vec![0_i32; length(seed.wrapping_add(2))];
        let answered = gl.get_queryiv_ext(pick(&WORDS, seed.wrapping_add(0)), pick(&WORDS, seed.wrapping_add(1)), &mut params).is_some();
        calls.push(("get_queryiv_ext", &["GL_EXT_disjoint_timer_query", "GL_EXT_occlusion_query_boolean"], answered));
    }
    {
        let answered = gl.polygon_mode_angle(pick(&WORDS, seed.wrapping_add(0)), pick(&WORDS, seed.wrapping_add(1))).is_some();
        calls.push(("polygon_mode_angle", &["GL_ANGLE_polygon_mode"], answered));
    }
    {
        let answered = gl.polygon_offset_clamp_ext(pick(&FLOATS, seed.wrapping_add(0)), pick(&FLOATS, seed.wrapping_add(1)), pick(&FLOATS, seed.wrapping_add(2))).is_some();
        calls.push(("polygon_offset_clamp_ext", &["GL_EXT_polygon_offset_clamp"], answered));
    }
    {
        let answered = gl.provoking_vertex_angle(pick(&WORDS, seed.wrapping_add(0))).is_some();
        calls.push(("provoking_vertex_angle", &["GL_ANGLE_provoking_vertex"], answered));
    }
    {
        let answered = gl.query_counter_ext(pick(&WORDS, seed.wrapping_add(0)), pick(&WORDS, seed.wrapping_add(1))).is_some();
        calls.push(("query_counter_ext", &["GL_EXT_disjoint_timer_query"], answered));
    }
    calls
}

/// Each extension command's own lie: the command answers while the context names none of its extensions (they are
/// hidden).
pub mod command_lies {
    /// glBlendEquationSeparateiOES answers while GL_OES_draw_buffers_indexed is hidden.
    pub struct BlendEquationSeparateiOes;

    impl super::Dropped for BlendEquationSeparateiOes {
        const METHOD: &'static str = "blend_equation_separatei_oes";
        const ANSWER: Option<()> = Some(());
        const HIDDEN: &'static [&'static str] = &["GL_OES_draw_buffers_indexed"];
    }

    /// glBlendFuncSeparateiOES answers while GL_OES_draw_buffers_indexed is hidden.
    pub struct BlendFuncSeparateiOes;

    impl super::Dropped for BlendFuncSeparateiOes {
        const METHOD: &'static str = "blend_func_separatei_oes";
        const ANSWER: Option<()> = Some(());
        const HIDDEN: &'static [&'static str] = &["GL_OES_draw_buffers_indexed"];
    }

    /// glClipControlEXT answers while GL_EXT_clip_control is hidden.
    pub struct ClipControlExt;

    impl super::Dropped for ClipControlExt {
        const METHOD: &'static str = "clip_control_ext";
        const ANSWER: Option<()> = Some(());
        const HIDDEN: &'static [&'static str] = &["GL_EXT_clip_control"];
    }

    /// glColorMaskiOES answers while GL_OES_draw_buffers_indexed is hidden.
    pub struct ColorMaskiOes;

    impl super::Dropped for ColorMaskiOes {
        const METHOD: &'static str = "color_maski_oes";
        const ANSWER: Option<()> = Some(());
        const HIDDEN: &'static [&'static str] = &["GL_OES_draw_buffers_indexed"];
    }

    /// glDisableiOES answers while GL_OES_draw_buffers_indexed and GL_OES_viewport_array is hidden.
    pub struct DisableiOes;

    impl super::Dropped for DisableiOes {
        const METHOD: &'static str = "disablei_oes";
        const ANSWER: Option<()> = Some(());
        const HIDDEN: &'static [&'static str] = &["GL_OES_draw_buffers_indexed", "GL_OES_viewport_array"];
    }

    /// glEnableiOES answers while GL_OES_draw_buffers_indexed and GL_OES_viewport_array is hidden.
    pub struct EnableiOes;

    impl super::Dropped for EnableiOes {
        const METHOD: &'static str = "enablei_oes";
        const ANSWER: Option<()> = Some(());
        const HIDDEN: &'static [&'static str] = &["GL_OES_draw_buffers_indexed", "GL_OES_viewport_array"];
    }

    /// glGetQueryObjectui64vEXT answers while GL_EXT_disjoint_timer_query is hidden.
    pub struct GetQueryObjectui64vExt;

    impl super::Dropped for GetQueryObjectui64vExt {
        const METHOD: &'static str = "get_query_objectui64v_ext";
        const ANSWER: Option<()> = Some(());
        const HIDDEN: &'static [&'static str] = &["GL_EXT_disjoint_timer_query"];
    }

    /// glGetQueryivEXT answers while GL_EXT_disjoint_timer_query and GL_EXT_occlusion_query_boolean is hidden.
    pub struct GetQueryivExt;

    impl super::Dropped for GetQueryivExt {
        const METHOD: &'static str = "get_queryiv_ext";
        const ANSWER: Option<()> = Some(());
        const HIDDEN: &'static [&'static str] = &["GL_EXT_disjoint_timer_query", "GL_EXT_occlusion_query_boolean"];
    }

    /// glPolygonModeANGLE answers while GL_ANGLE_polygon_mode is hidden.
    pub struct PolygonModeAngle;

    impl super::Dropped for PolygonModeAngle {
        const METHOD: &'static str = "polygon_mode_angle";
        const ANSWER: Option<()> = Some(());
        const HIDDEN: &'static [&'static str] = &["GL_ANGLE_polygon_mode"];
    }

    /// glPolygonOffsetClampEXT answers while GL_EXT_polygon_offset_clamp is hidden.
    pub struct PolygonOffsetClampExt;

    impl super::Dropped for PolygonOffsetClampExt {
        const METHOD: &'static str = "polygon_offset_clamp_ext";
        const ANSWER: Option<()> = Some(());
        const HIDDEN: &'static [&'static str] = &["GL_EXT_polygon_offset_clamp"];
    }

    /// glProvokingVertexANGLE answers while GL_ANGLE_provoking_vertex is hidden.
    pub struct ProvokingVertexAngle;

    impl super::Dropped for ProvokingVertexAngle {
        const METHOD: &'static str = "provoking_vertex_angle";
        const ANSWER: Option<()> = Some(());
        const HIDDEN: &'static [&'static str] = &["GL_ANGLE_provoking_vertex"];
    }

    /// glQueryCounterEXT answers while GL_EXT_disjoint_timer_query is hidden.
    pub struct QueryCounterExt;

    impl super::Dropped for QueryCounterExt {
        const METHOD: &'static str = "query_counter_ext";
        const ANSWER: Option<()> = Some(());
        const HIDDEN: &'static [&'static str] = &["GL_EXT_disjoint_timer_query"];
    }
}

/// `extensions_answer_only_when_named` over each extension command's own lie (`command_lies`): the commands whose lie
/// was refused by a panic naming that command.
pub fn commands_refused<E: Egl, G: OnEgl<E>>(folder: Option<&Path>) -> Vec<&'static str> {
    let mut refused_by_name = Vec::new();
    let refused = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| extensions_answer_only_when_named::<E, Dropping<G, command_lies::BlendEquationSeparateiOes>>(folder)));
    if panicked_naming(refused, "blend_equation_separatei_oes") {
        refused_by_name.push("blend_equation_separatei_oes");
    }
    let refused = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| extensions_answer_only_when_named::<E, Dropping<G, command_lies::BlendFuncSeparateiOes>>(folder)));
    if panicked_naming(refused, "blend_func_separatei_oes") {
        refused_by_name.push("blend_func_separatei_oes");
    }
    let refused = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| extensions_answer_only_when_named::<E, Dropping<G, command_lies::ClipControlExt>>(folder)));
    if panicked_naming(refused, "clip_control_ext") {
        refused_by_name.push("clip_control_ext");
    }
    let refused = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| extensions_answer_only_when_named::<E, Dropping<G, command_lies::ColorMaskiOes>>(folder)));
    if panicked_naming(refused, "color_maski_oes") {
        refused_by_name.push("color_maski_oes");
    }
    let refused = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| extensions_answer_only_when_named::<E, Dropping<G, command_lies::DisableiOes>>(folder)));
    if panicked_naming(refused, "disablei_oes") {
        refused_by_name.push("disablei_oes");
    }
    let refused = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| extensions_answer_only_when_named::<E, Dropping<G, command_lies::EnableiOes>>(folder)));
    if panicked_naming(refused, "enablei_oes") {
        refused_by_name.push("enablei_oes");
    }
    let refused = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| extensions_answer_only_when_named::<E, Dropping<G, command_lies::GetQueryObjectui64vExt>>(folder)));
    if panicked_naming(refused, "get_query_objectui64v_ext") {
        refused_by_name.push("get_query_objectui64v_ext");
    }
    let refused = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| extensions_answer_only_when_named::<E, Dropping<G, command_lies::GetQueryivExt>>(folder)));
    if panicked_naming(refused, "get_queryiv_ext") {
        refused_by_name.push("get_queryiv_ext");
    }
    let refused = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| extensions_answer_only_when_named::<E, Dropping<G, command_lies::PolygonModeAngle>>(folder)));
    if panicked_naming(refused, "polygon_mode_angle") {
        refused_by_name.push("polygon_mode_angle");
    }
    let refused = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| extensions_answer_only_when_named::<E, Dropping<G, command_lies::PolygonOffsetClampExt>>(folder)));
    if panicked_naming(refused, "polygon_offset_clamp_ext") {
        refused_by_name.push("polygon_offset_clamp_ext");
    }
    let refused = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| extensions_answer_only_when_named::<E, Dropping<G, command_lies::ProvokingVertexAngle>>(folder)));
    if panicked_naming(refused, "provoking_vertex_angle") {
        refused_by_name.push("provoking_vertex_angle");
    }
    let refused = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| extensions_answer_only_when_named::<E, Dropping<G, command_lies::QueryCounterExt>>(folder)));
    if panicked_naming(refused, "query_counter_ext") {
        refused_by_name.push("query_counter_ext");
    }
    refused_by_name
}

/// The number of the trait's methods, each of which `call_one` calls (glClientWaitSync with a timeout of 0: a picked one
/// could wait for ever).
pub const METHODS: usize = 157;

/// Calls the trait's method numbered `which`, with arguments picked by `seed`.
fn call_one<G: OpenGlEs>(gl: &G, fence: &G::Fence, which: usize, seed: usize) {
    match which {
        0 => {
            gl.active_texture(pick(&WORDS, seed.wrapping_add(0)));
        }
        1 => {
            gl.attach_shader(pick(&WORDS, seed.wrapping_add(0)), pick(&WORDS, seed.wrapping_add(1)));
        }
        2 => {
            gl.begin_query(pick(&WORDS, seed.wrapping_add(0)), pick(&WORDS, seed.wrapping_add(1)));
        }
        3 => {
            gl.begin_transform_feedback(pick(&WORDS, seed.wrapping_add(0)));
        }
        4 => {
            gl.bind_buffer(pick(&WORDS, seed.wrapping_add(0)), pick(&WORDS, seed.wrapping_add(1)));
        }
        5 => {
            gl.bind_buffer_base(pick(&WORDS, seed.wrapping_add(0)), pick(&WORDS, seed.wrapping_add(1)), pick(&WORDS, seed.wrapping_add(2)));
        }
        6 => {
            gl.bind_buffer_range(pick(&WORDS, seed.wrapping_add(0)), pick(&WORDS, seed.wrapping_add(1)), pick(&WORDS, seed.wrapping_add(2)), pick(&SIZES, seed.wrapping_add(3)), pick(&SIZES, seed.wrapping_add(4)));
        }
        7 => {
            gl.bind_framebuffer(pick(&WORDS, seed.wrapping_add(0)), pick(&WORDS, seed.wrapping_add(1)));
        }
        8 => {
            gl.bind_renderbuffer(pick(&WORDS, seed.wrapping_add(0)), pick(&WORDS, seed.wrapping_add(1)));
        }
        9 => {
            gl.bind_sampler(pick(&WORDS, seed.wrapping_add(0)), pick(&WORDS, seed.wrapping_add(1)));
        }
        10 => {
            gl.bind_texture(pick(&WORDS, seed.wrapping_add(0)), pick(&WORDS, seed.wrapping_add(1)));
        }
        11 => {
            gl.bind_vertex_array(pick(&WORDS, seed.wrapping_add(0)));
        }
        12 => {
            gl.blend_color(pick(&FLOATS, seed.wrapping_add(0)), pick(&FLOATS, seed.wrapping_add(1)), pick(&FLOATS, seed.wrapping_add(2)), pick(&FLOATS, seed.wrapping_add(3)));
        }
        13 => {
            gl.blend_equation_separate(pick(&WORDS, seed.wrapping_add(0)), pick(&WORDS, seed.wrapping_add(1)));
        }
        14 => {
            gl.blend_func_separate(pick(&WORDS, seed.wrapping_add(0)), pick(&WORDS, seed.wrapping_add(1)), pick(&WORDS, seed.wrapping_add(2)), pick(&WORDS, seed.wrapping_add(3)));
        }
        15 => {
            gl.blit_framebuffer(pick(&NUMBERS, seed.wrapping_add(0)), pick(&NUMBERS, seed.wrapping_add(1)), pick(&NUMBERS, seed.wrapping_add(2)), pick(&NUMBERS, seed.wrapping_add(3)), pick(&NUMBERS, seed.wrapping_add(4)), pick(&NUMBERS, seed.wrapping_add(5)), pick(&NUMBERS, seed.wrapping_add(6)), pick(&NUMBERS, seed.wrapping_add(7)), pick(&WORDS, seed.wrapping_add(8)), pick(&WORDS, seed.wrapping_add(9)));
        }
        16 => {
            {
                let data = vec![0_u8; length(seed.wrapping_add(2))];
                gl.buffer_data(pick(&WORDS, seed.wrapping_add(0)), pick(&SIZES, seed.wrapping_add(1)), (seed.wrapping_add(2).is_multiple_of(2)).then_some(data.as_slice()), pick(&WORDS, seed.wrapping_add(3)));
            }
        }
        17 => {
            {
                let data = vec![0_u8; length(seed.wrapping_add(3))];
                gl.buffer_sub_data(pick(&WORDS, seed.wrapping_add(0)), pick(&SIZES, seed.wrapping_add(1)), &data);
            }
        }
        18 => {
            let _ = gl.check_framebuffer_status(pick(&WORDS, seed.wrapping_add(0)));
        }
        19 => {
            gl.clear_bufferfi(pick(&WORDS, seed.wrapping_add(0)), pick(&NUMBERS, seed.wrapping_add(1)), pick(&FLOATS, seed.wrapping_add(2)), pick(&NUMBERS, seed.wrapping_add(3)));
        }
        20 => {
            {
                let value = vec![0.0_f32; length(seed.wrapping_add(2))];
                gl.clear_bufferfv(pick(&WORDS, seed.wrapping_add(0)), pick(&NUMBERS, seed.wrapping_add(1)), &value);
            }
        }
        21 => {
            {
                let value = vec![0_i32; length(seed.wrapping_add(2))];
                gl.clear_bufferiv(pick(&WORDS, seed.wrapping_add(0)), pick(&NUMBERS, seed.wrapping_add(1)), &value);
            }
        }
        22 => {
            {
                let value = vec![0_u32; length(seed.wrapping_add(2))];
                gl.clear_bufferuiv(pick(&WORDS, seed.wrapping_add(0)), pick(&NUMBERS, seed.wrapping_add(1)), &value);
            }
        }
        23 => {
            let _ = gl.client_wait_sync(fence, pick(&WORDS, seed.wrapping_add(1)), 0);
        }
        24 => {
            gl.color_mask(seed.wrapping_add(0).is_multiple_of(2), seed.wrapping_add(1).is_multiple_of(2), seed.wrapping_add(2).is_multiple_of(2), seed.wrapping_add(3).is_multiple_of(2));
        }
        25 => {
            gl.compile_shader(pick(&WORDS, seed.wrapping_add(0)));
        }
        26 => {
            {
                let data = vec![0_u8; length(seed.wrapping_add(8))];
                gl.compressed_tex_sub_image_2d(pick(&WORDS, seed.wrapping_add(0)), pick(&NUMBERS, seed.wrapping_add(1)), pick(&NUMBERS, seed.wrapping_add(2)), pick(&NUMBERS, seed.wrapping_add(3)), pick(&NUMBERS, seed.wrapping_add(4)), pick(&NUMBERS, seed.wrapping_add(5)), pick(&WORDS, seed.wrapping_add(6)), if seed.wrapping_add(8).is_multiple_of(3) { CompressedPixelUnpack::Offset { offset: 0, size: 16 } } else { CompressedPixelUnpack::Bytes(&data) });
            }
        }
        27 => {
            {
                let data = vec![0_u8; length(seed.wrapping_add(10))];
                gl.compressed_tex_sub_image_3d(pick(&WORDS, seed.wrapping_add(0)), pick(&NUMBERS, seed.wrapping_add(1)), pick(&NUMBERS, seed.wrapping_add(2)), pick(&NUMBERS, seed.wrapping_add(3)), pick(&NUMBERS, seed.wrapping_add(4)), pick(&NUMBERS, seed.wrapping_add(5)), pick(&NUMBERS, seed.wrapping_add(6)), pick(&NUMBERS, seed.wrapping_add(7)), pick(&WORDS, seed.wrapping_add(8)), if seed.wrapping_add(10).is_multiple_of(3) { CompressedPixelUnpack::Offset { offset: 0, size: 16 } } else { CompressedPixelUnpack::Bytes(&data) });
            }
        }
        28 => {
            gl.copy_buffer_sub_data(pick(&WORDS, seed.wrapping_add(0)), pick(&WORDS, seed.wrapping_add(1)), pick(&SIZES, seed.wrapping_add(2)), pick(&SIZES, seed.wrapping_add(3)), pick(&SIZES, seed.wrapping_add(4)));
        }
        29 => {
            gl.copy_tex_sub_image_2d(pick(&WORDS, seed.wrapping_add(0)), pick(&NUMBERS, seed.wrapping_add(1)), pick(&NUMBERS, seed.wrapping_add(2)), pick(&NUMBERS, seed.wrapping_add(3)), pick(&NUMBERS, seed.wrapping_add(4)), pick(&NUMBERS, seed.wrapping_add(5)), pick(&NUMBERS, seed.wrapping_add(6)), pick(&NUMBERS, seed.wrapping_add(7)));
        }
        30 => {
            gl.copy_tex_sub_image_3d(pick(&WORDS, seed.wrapping_add(0)), pick(&NUMBERS, seed.wrapping_add(1)), pick(&NUMBERS, seed.wrapping_add(2)), pick(&NUMBERS, seed.wrapping_add(3)), pick(&NUMBERS, seed.wrapping_add(4)), pick(&NUMBERS, seed.wrapping_add(5)), pick(&NUMBERS, seed.wrapping_add(6)), pick(&NUMBERS, seed.wrapping_add(7)), pick(&NUMBERS, seed.wrapping_add(8)));
        }
        31 => {
            let _ = gl.create_program();
        }
        32 => {
            let _ = gl.create_shader(pick(&WORDS, seed.wrapping_add(0)));
        }
        33 => {
            gl.cull_face(pick(&WORDS, seed.wrapping_add(0)));
        }
        34 => {
            {
                let buffers = vec![0_u32; length(seed.wrapping_add(1))];
                gl.delete_buffers(&buffers);
            }
        }
        35 => {
            {
                let framebuffers = vec![0_u32; length(seed.wrapping_add(1))];
                gl.delete_framebuffers(&framebuffers);
            }
        }
        36 => {
            gl.delete_program(pick(&WORDS, seed.wrapping_add(0)));
        }
        37 => {
            {
                let ids = vec![0_u32; length(seed.wrapping_add(1))];
                gl.delete_queries(&ids);
            }
        }
        38 => {
            {
                let renderbuffers = vec![0_u32; length(seed.wrapping_add(1))];
                gl.delete_renderbuffers(&renderbuffers);
            }
        }
        39 => {
            {
                let samplers = vec![0_u32; length(seed.wrapping_add(1))];
                gl.delete_samplers(&samplers);
            }
        }
        40 => {
            gl.delete_shader(pick(&WORDS, seed.wrapping_add(0)));
        }
        41 => {
            gl.delete_sync(fence);
        }
        42 => {
            {
                let textures = vec![0_u32; length(seed.wrapping_add(1))];
                gl.delete_textures(&textures);
            }
        }
        43 => {
            {
                let arrays = vec![0_u32; length(seed.wrapping_add(1))];
                gl.delete_vertex_arrays(&arrays);
            }
        }
        44 => {
            gl.depth_func(pick(&WORDS, seed.wrapping_add(0)));
        }
        45 => {
            gl.depth_mask(seed.wrapping_add(0).is_multiple_of(2));
        }
        46 => {
            gl.depth_rangef(pick(&FLOATS, seed.wrapping_add(0)), pick(&FLOATS, seed.wrapping_add(1)));
        }
        47 => {
            gl.detach_shader(pick(&WORDS, seed.wrapping_add(0)), pick(&WORDS, seed.wrapping_add(1)));
        }
        48 => {
            gl.disable(pick(&WORDS, seed.wrapping_add(0)));
        }
        49 => {
            gl.disable_vertex_attrib_array(pick(&WORDS, seed.wrapping_add(0)));
        }
        50 => {
            gl.draw_arrays(pick(&WORDS, seed.wrapping_add(0)), pick(&NUMBERS, seed.wrapping_add(1)), pick(&NUMBERS, seed.wrapping_add(2)));
        }
        51 => {
            gl.draw_arrays_instanced(pick(&WORDS, seed.wrapping_add(0)), pick(&NUMBERS, seed.wrapping_add(1)), pick(&NUMBERS, seed.wrapping_add(2)), pick(&NUMBERS, seed.wrapping_add(3)));
        }
        52 => {
            {
                let bufs = vec![0_u32; length(seed.wrapping_add(1))];
                gl.draw_buffers(&bufs);
            }
        }
        53 => {
            gl.draw_elements_instanced(pick(&WORDS, seed.wrapping_add(0)), pick(&NUMBERS, seed.wrapping_add(1)), pick(&WORDS, seed.wrapping_add(2)), pick(&SIZES, seed.wrapping_add(3)).unsigned_abs(), pick(&NUMBERS, seed.wrapping_add(4)));
        }
        54 => {
            gl.enable(pick(&WORDS, seed.wrapping_add(0)));
        }
        55 => {
            gl.enable_vertex_attrib_array(pick(&WORDS, seed.wrapping_add(0)));
        }
        56 => {
            gl.end_query(pick(&WORDS, seed.wrapping_add(0)));
        }
        57 => {
            gl.end_transform_feedback();
        }
        58 => {
            let _ = gl.fence_sync(pick(&WORDS, seed.wrapping_add(0)), pick(&WORDS, seed.wrapping_add(1)));
        }
        59 => {
            gl.finish();
        }
        60 => {
            gl.flush();
        }
        61 => {
            gl.framebuffer_renderbuffer(pick(&WORDS, seed.wrapping_add(0)), pick(&WORDS, seed.wrapping_add(1)), pick(&WORDS, seed.wrapping_add(2)), pick(&WORDS, seed.wrapping_add(3)));
        }
        62 => {
            gl.framebuffer_texture_2d(pick(&WORDS, seed.wrapping_add(0)), pick(&WORDS, seed.wrapping_add(1)), pick(&WORDS, seed.wrapping_add(2)), pick(&WORDS, seed.wrapping_add(3)), pick(&NUMBERS, seed.wrapping_add(4)));
        }
        63 => {
            gl.framebuffer_texture_layer(pick(&WORDS, seed.wrapping_add(0)), pick(&WORDS, seed.wrapping_add(1)), pick(&WORDS, seed.wrapping_add(2)), pick(&NUMBERS, seed.wrapping_add(3)), pick(&NUMBERS, seed.wrapping_add(4)));
        }
        64 => {
            gl.front_face(pick(&WORDS, seed.wrapping_add(0)));
        }
        65 => {
            {
                let mut buffers = vec![0_u32; length(seed.wrapping_add(1))];
                gl.gen_buffers(&mut buffers);
            }
        }
        66 => {
            {
                let mut framebuffers = vec![0_u32; length(seed.wrapping_add(1))];
                gl.gen_framebuffers(&mut framebuffers);
            }
        }
        67 => {
            {
                let mut ids = vec![0_u32; length(seed.wrapping_add(1))];
                gl.gen_queries(&mut ids);
            }
        }
        68 => {
            {
                let mut renderbuffers = vec![0_u32; length(seed.wrapping_add(1))];
                gl.gen_renderbuffers(&mut renderbuffers);
            }
        }
        69 => {
            {
                let mut samplers = vec![0_u32; length(seed.wrapping_add(1))];
                gl.gen_samplers(&mut samplers);
            }
        }
        70 => {
            {
                let mut textures = vec![0_u32; length(seed.wrapping_add(1))];
                gl.gen_textures(&mut textures);
            }
        }
        71 => {
            {
                let mut arrays = vec![0_u32; length(seed.wrapping_add(1))];
                gl.gen_vertex_arrays(&mut arrays);
            }
        }
        72 => {
            gl.generate_mipmap(pick(&WORDS, seed.wrapping_add(0)));
        }
        73 => {
            {
                let mut data = vec![false; length(seed.wrapping_add(1))];
                gl.get_booleanv(pick(&WORDS, seed.wrapping_add(0)), &mut data);
            }
        }
        74 => {
            let _ = gl.get_error();
        }
        75 => {
            {
                let mut data = vec![0.0_f32; length(seed.wrapping_add(1))];
                gl.get_floatv(pick(&WORDS, seed.wrapping_add(0)), &mut data);
            }
        }
        76 => {
            {
                let mut data = vec![0_i64; length(seed.wrapping_add(1))];
                gl.get_integer64v(pick(&WORDS, seed.wrapping_add(0)), &mut data);
            }
        }
        77 => {
            {
                let mut data = vec![0_i32; length(seed.wrapping_add(1))];
                gl.get_integerv(pick(&WORDS, seed.wrapping_add(0)), &mut data);
            }
        }
        78 => {
            {
                let mut params = vec![0_i32; length(seed.wrapping_add(4))];
                gl.get_internalformativ(pick(&WORDS, seed.wrapping_add(0)), pick(&WORDS, seed.wrapping_add(1)), pick(&WORDS, seed.wrapping_add(2)), &mut params);
            }
        }
        79 => {
            {
                let mut info_log = vec![0_u8; length(seed.wrapping_add(3))];
                let _ = gl.get_program_info_log(pick(&WORDS, seed.wrapping_add(0)), &mut info_log);
            }
        }
        80 => {
            {
                let mut params = vec![0_i32; length(seed.wrapping_add(2))];
                gl.get_programiv(pick(&WORDS, seed.wrapping_add(0)), pick(&WORDS, seed.wrapping_add(1)), &mut params);
            }
        }
        81 => {
            {
                let mut params = vec![0_u32; length(seed.wrapping_add(2))];
                gl.get_query_objectuiv(pick(&WORDS, seed.wrapping_add(0)), pick(&WORDS, seed.wrapping_add(1)), &mut params);
            }
        }
        82 => {
            {
                let mut info_log = vec![0_u8; length(seed.wrapping_add(3))];
                let _ = gl.get_shader_info_log(pick(&WORDS, seed.wrapping_add(0)), &mut info_log);
            }
        }
        83 => {
            {
                let mut params = vec![0_i32; length(seed.wrapping_add(2))];
                gl.get_shaderiv(pick(&WORDS, seed.wrapping_add(0)), pick(&WORDS, seed.wrapping_add(1)), &mut params);
            }
        }
        84 => {
            let _ = gl.get_string(pick(&WORDS, seed.wrapping_add(0)));
        }
        85 => {
            let _ = gl.get_stringi(pick(&WORDS, seed.wrapping_add(0)), pick(&WORDS, seed.wrapping_add(1)));
        }
        86 => {
            {
                let mut values = vec![0_i32; length(seed.wrapping_add(4))];
                let _ = gl.get_synciv(fence, pick(&WORDS, seed.wrapping_add(1)), &mut values);
            }
        }
        87 => {
            let _ = gl.get_uniform_block_index(pick(&WORDS, seed.wrapping_add(0)), c"name");
        }
        88 => {
            let _ = gl.get_uniform_location(pick(&WORDS, seed.wrapping_add(0)), c"name");
        }
        89 => {
            {
                let mut params = vec![0_i32; length(seed.wrapping_add(2))];
                gl.get_vertex_attribiv(pick(&WORDS, seed.wrapping_add(0)), pick(&WORDS, seed.wrapping_add(1)), &mut params);
            }
        }
        90 => {
            {
                let attachments = vec![0_u32; length(seed.wrapping_add(2))];
                gl.invalidate_framebuffer(pick(&WORDS, seed.wrapping_add(0)), &attachments);
            }
        }
        91 => {
            gl.link_program(pick(&WORDS, seed.wrapping_add(0)));
        }
        92 => {
            gl.pixel_storei(pick(&WORDS, seed.wrapping_add(0)), pick(&NUMBERS, seed.wrapping_add(1)));
        }
        93 => {
            gl.polygon_offset(pick(&FLOATS, seed.wrapping_add(0)), pick(&FLOATS, seed.wrapping_add(1)));
        }
        94 => {
            {
                let mut pixels = vec![0_u8; length(seed.wrapping_add(6))];
                gl.read_pixels(pick(&NUMBERS, seed.wrapping_add(0)), pick(&NUMBERS, seed.wrapping_add(1)), pick(&NUMBERS, seed.wrapping_add(2)), pick(&NUMBERS, seed.wrapping_add(3)), pick(&WORDS, seed.wrapping_add(4)), pick(&WORDS, seed.wrapping_add(5)), if seed.wrapping_add(6).is_multiple_of(3) { PixelPack::Offset(0) } else { PixelPack::Bytes(&mut pixels) });
            }
        }
        95 => {
            gl.renderbuffer_storage(pick(&WORDS, seed.wrapping_add(0)), pick(&WORDS, seed.wrapping_add(1)), pick(&NUMBERS, seed.wrapping_add(2)), pick(&NUMBERS, seed.wrapping_add(3)));
        }
        96 => {
            gl.renderbuffer_storage_multisample(pick(&WORDS, seed.wrapping_add(0)), pick(&NUMBERS, seed.wrapping_add(1)), pick(&WORDS, seed.wrapping_add(2)), pick(&NUMBERS, seed.wrapping_add(3)), pick(&NUMBERS, seed.wrapping_add(4)));
        }
        97 => {
            gl.sampler_parameterf(pick(&WORDS, seed.wrapping_add(0)), pick(&WORDS, seed.wrapping_add(1)), pick(&FLOATS, seed.wrapping_add(2)));
        }
        98 => {
            gl.sampler_parameteri(pick(&WORDS, seed.wrapping_add(0)), pick(&WORDS, seed.wrapping_add(1)), pick(&NUMBERS, seed.wrapping_add(2)));
        }
        99 => {
            gl.scissor(pick(&NUMBERS, seed.wrapping_add(0)), pick(&NUMBERS, seed.wrapping_add(1)), pick(&NUMBERS, seed.wrapping_add(2)), pick(&NUMBERS, seed.wrapping_add(3)));
        }
        100 => {
            gl.shader_source(pick(&WORDS, seed.wrapping_add(0)), &[b"void main() {}".as_slice()]);
        }
        101 => {
            gl.stencil_func(pick(&WORDS, seed.wrapping_add(0)), pick(&NUMBERS, seed.wrapping_add(1)), pick(&WORDS, seed.wrapping_add(2)));
        }
        102 => {
            gl.stencil_func_separate(pick(&WORDS, seed.wrapping_add(0)), pick(&WORDS, seed.wrapping_add(1)), pick(&NUMBERS, seed.wrapping_add(2)), pick(&WORDS, seed.wrapping_add(3)));
        }
        103 => {
            gl.stencil_mask(pick(&WORDS, seed.wrapping_add(0)));
        }
        104 => {
            gl.stencil_op(pick(&WORDS, seed.wrapping_add(0)), pick(&WORDS, seed.wrapping_add(1)), pick(&WORDS, seed.wrapping_add(2)));
        }
        105 => {
            gl.stencil_op_separate(pick(&WORDS, seed.wrapping_add(0)), pick(&WORDS, seed.wrapping_add(1)), pick(&WORDS, seed.wrapping_add(2)), pick(&WORDS, seed.wrapping_add(3)));
        }
        106 => {
            gl.tex_parameteri(pick(&WORDS, seed.wrapping_add(0)), pick(&WORDS, seed.wrapping_add(1)), pick(&NUMBERS, seed.wrapping_add(2)));
        }
        107 => {
            gl.tex_storage_2d(pick(&WORDS, seed.wrapping_add(0)), pick(&NUMBERS, seed.wrapping_add(1)), pick(&WORDS, seed.wrapping_add(2)), pick(&NUMBERS, seed.wrapping_add(3)), pick(&NUMBERS, seed.wrapping_add(4)));
        }
        108 => {
            gl.tex_storage_3d(pick(&WORDS, seed.wrapping_add(0)), pick(&NUMBERS, seed.wrapping_add(1)), pick(&WORDS, seed.wrapping_add(2)), pick(&NUMBERS, seed.wrapping_add(3)), pick(&NUMBERS, seed.wrapping_add(4)), pick(&NUMBERS, seed.wrapping_add(5)));
        }
        109 => {
            {
                let pixels = vec![0_u8; length(seed.wrapping_add(8))];
                gl.tex_sub_image_2d(pick(&WORDS, seed.wrapping_add(0)), pick(&NUMBERS, seed.wrapping_add(1)), pick(&NUMBERS, seed.wrapping_add(2)), pick(&NUMBERS, seed.wrapping_add(3)), pick(&NUMBERS, seed.wrapping_add(4)), pick(&NUMBERS, seed.wrapping_add(5)), pick(&WORDS, seed.wrapping_add(6)), pick(&WORDS, seed.wrapping_add(7)), if seed.wrapping_add(8).is_multiple_of(3) { PixelUnpack::Offset(0) } else { PixelUnpack::Bytes(&pixels) });
            }
        }
        110 => {
            {
                let pixels = vec![0_u8; length(seed.wrapping_add(10))];
                gl.tex_sub_image_3d(pick(&WORDS, seed.wrapping_add(0)), pick(&NUMBERS, seed.wrapping_add(1)), pick(&NUMBERS, seed.wrapping_add(2)), pick(&NUMBERS, seed.wrapping_add(3)), pick(&NUMBERS, seed.wrapping_add(4)), pick(&NUMBERS, seed.wrapping_add(5)), pick(&NUMBERS, seed.wrapping_add(6)), pick(&NUMBERS, seed.wrapping_add(7)), pick(&WORDS, seed.wrapping_add(8)), pick(&WORDS, seed.wrapping_add(9)), if seed.wrapping_add(10).is_multiple_of(3) { PixelUnpack::Offset(0) } else { PixelUnpack::Bytes(&pixels) });
            }
        }
        111 => {
            gl.transform_feedback_varyings(pick(&WORDS, seed.wrapping_add(0)), &[c"name"], pick(&WORDS, seed.wrapping_add(3)));
        }
        112 => {
            gl.uniform1f(pick(&NUMBERS, seed.wrapping_add(0)), pick(&FLOATS, seed.wrapping_add(1)));
        }
        113 => {
            {
                let value = vec![0.0_f32; length(seed.wrapping_add(2))];
                gl.uniform1fv(pick(&NUMBERS, seed.wrapping_add(0)), &value);
            }
        }
        114 => {
            gl.uniform1i(pick(&NUMBERS, seed.wrapping_add(0)), pick(&NUMBERS, seed.wrapping_add(1)));
        }
        115 => {
            {
                let value = vec![0_i32; length(seed.wrapping_add(2))];
                gl.uniform1iv(pick(&NUMBERS, seed.wrapping_add(0)), &value);
            }
        }
        116 => {
            gl.uniform1ui(pick(&NUMBERS, seed.wrapping_add(0)), pick(&WORDS, seed.wrapping_add(1)));
        }
        117 => {
            {
                let value = vec![0_u32; length(seed.wrapping_add(2))];
                gl.uniform1uiv(pick(&NUMBERS, seed.wrapping_add(0)), &value);
            }
        }
        118 => {
            gl.uniform2f(pick(&NUMBERS, seed.wrapping_add(0)), pick(&FLOATS, seed.wrapping_add(1)), pick(&FLOATS, seed.wrapping_add(2)));
        }
        119 => {
            {
                let value = vec![0.0_f32; length(seed.wrapping_add(2))];
                gl.uniform2fv(pick(&NUMBERS, seed.wrapping_add(0)), &value);
            }
        }
        120 => {
            {
                let value = vec![0_i32; length(seed.wrapping_add(2))];
                gl.uniform2iv(pick(&NUMBERS, seed.wrapping_add(0)), &value);
            }
        }
        121 => {
            {
                let value = vec![0_u32; length(seed.wrapping_add(2))];
                gl.uniform2uiv(pick(&NUMBERS, seed.wrapping_add(0)), &value);
            }
        }
        122 => {
            {
                let value = vec![0.0_f32; length(seed.wrapping_add(2))];
                gl.uniform3fv(pick(&NUMBERS, seed.wrapping_add(0)), &value);
            }
        }
        123 => {
            gl.uniform3i(pick(&NUMBERS, seed.wrapping_add(0)), pick(&NUMBERS, seed.wrapping_add(1)), pick(&NUMBERS, seed.wrapping_add(2)), pick(&NUMBERS, seed.wrapping_add(3)));
        }
        124 => {
            {
                let value = vec![0_i32; length(seed.wrapping_add(2))];
                gl.uniform3iv(pick(&NUMBERS, seed.wrapping_add(0)), &value);
            }
        }
        125 => {
            {
                let value = vec![0_u32; length(seed.wrapping_add(2))];
                gl.uniform3uiv(pick(&NUMBERS, seed.wrapping_add(0)), &value);
            }
        }
        126 => {
            {
                let value = vec![0.0_f32; length(seed.wrapping_add(2))];
                gl.uniform4fv(pick(&NUMBERS, seed.wrapping_add(0)), &value);
            }
        }
        127 => {
            {
                let value = vec![0_i32; length(seed.wrapping_add(2))];
                gl.uniform4iv(pick(&NUMBERS, seed.wrapping_add(0)), &value);
            }
        }
        128 => {
            {
                let value = vec![0_u32; length(seed.wrapping_add(2))];
                gl.uniform4uiv(pick(&NUMBERS, seed.wrapping_add(0)), &value);
            }
        }
        129 => {
            gl.uniform_block_binding(pick(&WORDS, seed.wrapping_add(0)), pick(&WORDS, seed.wrapping_add(1)), pick(&WORDS, seed.wrapping_add(2)));
        }
        130 => {
            {
                let value = vec![0.0_f32; length(seed.wrapping_add(3))];
                gl.uniform_matrix2fv(pick(&NUMBERS, seed.wrapping_add(0)), seed.wrapping_add(2).is_multiple_of(2), &value);
            }
        }
        131 => {
            {
                let value = vec![0.0_f32; length(seed.wrapping_add(3))];
                gl.uniform_matrix2x3fv(pick(&NUMBERS, seed.wrapping_add(0)), seed.wrapping_add(2).is_multiple_of(2), &value);
            }
        }
        132 => {
            {
                let value = vec![0.0_f32; length(seed.wrapping_add(3))];
                gl.uniform_matrix2x4fv(pick(&NUMBERS, seed.wrapping_add(0)), seed.wrapping_add(2).is_multiple_of(2), &value);
            }
        }
        133 => {
            {
                let value = vec![0.0_f32; length(seed.wrapping_add(3))];
                gl.uniform_matrix3fv(pick(&NUMBERS, seed.wrapping_add(0)), seed.wrapping_add(2).is_multiple_of(2), &value);
            }
        }
        134 => {
            {
                let value = vec![0.0_f32; length(seed.wrapping_add(3))];
                gl.uniform_matrix3x2fv(pick(&NUMBERS, seed.wrapping_add(0)), seed.wrapping_add(2).is_multiple_of(2), &value);
            }
        }
        135 => {
            {
                let value = vec![0.0_f32; length(seed.wrapping_add(3))];
                gl.uniform_matrix3x4fv(pick(&NUMBERS, seed.wrapping_add(0)), seed.wrapping_add(2).is_multiple_of(2), &value);
            }
        }
        136 => {
            {
                let value = vec![0.0_f32; length(seed.wrapping_add(3))];
                gl.uniform_matrix4fv(pick(&NUMBERS, seed.wrapping_add(0)), seed.wrapping_add(2).is_multiple_of(2), &value);
            }
        }
        137 => {
            {
                let value = vec![0.0_f32; length(seed.wrapping_add(3))];
                gl.uniform_matrix4x2fv(pick(&NUMBERS, seed.wrapping_add(0)), seed.wrapping_add(2).is_multiple_of(2), &value);
            }
        }
        138 => {
            {
                let value = vec![0.0_f32; length(seed.wrapping_add(3))];
                gl.uniform_matrix4x3fv(pick(&NUMBERS, seed.wrapping_add(0)), seed.wrapping_add(2).is_multiple_of(2), &value);
            }
        }
        139 => {
            gl.use_program(pick(&WORDS, seed.wrapping_add(0)));
        }
        140 => {
            gl.vertex_attrib_divisor(pick(&WORDS, seed.wrapping_add(0)), pick(&WORDS, seed.wrapping_add(1)));
        }
        141 => {
            gl.vertex_attrib_i_pointer(pick(&WORDS, seed.wrapping_add(0)), pick(&NUMBERS, seed.wrapping_add(1)), pick(&WORDS, seed.wrapping_add(2)), pick(&NUMBERS, seed.wrapping_add(3)), pick(&SIZES, seed.wrapping_add(4)).unsigned_abs());
        }
        142 => {
            gl.vertex_attrib_pointer(pick(&WORDS, seed.wrapping_add(0)), pick(&NUMBERS, seed.wrapping_add(1)), pick(&WORDS, seed.wrapping_add(2)), seed.wrapping_add(3).is_multiple_of(2), pick(&NUMBERS, seed.wrapping_add(4)), pick(&SIZES, seed.wrapping_add(5)).unsigned_abs());
        }
        143 => {
            gl.viewport(pick(&NUMBERS, seed.wrapping_add(0)), pick(&NUMBERS, seed.wrapping_add(1)), pick(&NUMBERS, seed.wrapping_add(2)), pick(&NUMBERS, seed.wrapping_add(3)));
        }
        144 => {
            let _ = gl.blend_equation_separatei_oes(pick(&WORDS, seed.wrapping_add(0)), pick(&WORDS, seed.wrapping_add(1)), pick(&WORDS, seed.wrapping_add(2)));
        }
        145 => {
            let _ = gl.blend_func_separatei_oes(pick(&WORDS, seed.wrapping_add(0)), pick(&WORDS, seed.wrapping_add(1)), pick(&WORDS, seed.wrapping_add(2)), pick(&WORDS, seed.wrapping_add(3)), pick(&WORDS, seed.wrapping_add(4)));
        }
        146 => {
            let _ = gl.clip_control_ext(pick(&WORDS, seed.wrapping_add(0)), pick(&WORDS, seed.wrapping_add(1)));
        }
        147 => {
            let _ = gl.color_maski_oes(pick(&WORDS, seed.wrapping_add(0)), seed.wrapping_add(1).is_multiple_of(2), seed.wrapping_add(2).is_multiple_of(2), seed.wrapping_add(3).is_multiple_of(2), seed.wrapping_add(4).is_multiple_of(2));
        }
        148 => {
            let _ = gl.disablei_oes(pick(&WORDS, seed.wrapping_add(0)), pick(&WORDS, seed.wrapping_add(1)));
        }
        149 => {
            let _ = gl.enablei_oes(pick(&WORDS, seed.wrapping_add(0)), pick(&WORDS, seed.wrapping_add(1)));
        }
        150 => {
            {
                let mut params = vec![0_u64; length(seed.wrapping_add(2))];
                let _ = gl.get_query_objectui64v_ext(pick(&WORDS, seed.wrapping_add(0)), pick(&WORDS, seed.wrapping_add(1)), &mut params);
            }
        }
        151 => {
            {
                let mut params = vec![0_i32; length(seed.wrapping_add(2))];
                let _ = gl.get_queryiv_ext(pick(&WORDS, seed.wrapping_add(0)), pick(&WORDS, seed.wrapping_add(1)), &mut params);
            }
        }
        152 => {
            let _ = gl.polygon_mode_angle(pick(&WORDS, seed.wrapping_add(0)), pick(&WORDS, seed.wrapping_add(1)));
        }
        153 => {
            let _ = gl.polygon_offset_clamp_ext(pick(&FLOATS, seed.wrapping_add(0)), pick(&FLOATS, seed.wrapping_add(1)), pick(&FLOATS, seed.wrapping_add(2)));
        }
        154 => {
            let _ = gl.provoking_vertex_angle(pick(&WORDS, seed.wrapping_add(0)));
        }
        155 => {
            let _ = gl.query_counter_ext(pick(&WORDS, seed.wrapping_add(0)), pick(&WORDS, seed.wrapping_add(1)));
        }
        156 => {
            let mut data = vec![0_u8; pick(&LENGTHS, seed.wrapping_add(2))];
            let _ = gl.map_buffer_range_read(pick(&WORDS, seed.wrapping_add(0)), pick(&SIZES, seed.wrapping_add(1)), &mut data);
        }
        _ => {}
    }
}
