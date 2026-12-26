//! The OpenGL ES calls in the forms the back end uses them, and where its context comes from: natively an
//! OpenGL ES 3 context of an EGL library (ANGLE's, the layer Chrome itself draws WebGL 2 with, or Mesa's), made
//! through the OpenGL ES and EGL crates' traits. The browser's WebGL 2 waits for those crates' implementation on
//! web-sys (NEEDED-FROM-API-CRATES.md in the track's scratch folder).

use std::collections::BTreeSet;
use wcontainers_opengl_es::OpenGlEs;
use wcontainers_opengl_es::constants as gles;

/// The WebGL extension names, with the GL names ANGLE reports for each natively.
const EXTENSIONS: &[(&str, &str)] = &[
    ("EXT_clip_control", "GL_EXT_clip_control"),
    ("WEBGL_provoking_vertex", "GL_ANGLE_provoking_vertex"),
    ("EXT_color_buffer_float", "GL_EXT_color_buffer_float"),
    ("OES_texture_float_linear", "GL_OES_texture_float_linear"),
    ("EXT_float_blend", "GL_EXT_float_blend"),
    (
        "KHR_parallel_shader_compile",
        "GL_KHR_parallel_shader_compile",
    ),
    (
        "EXT_texture_filter_anisotropic",
        "GL_EXT_texture_filter_anisotropic",
    ),
    ("WEBGL_stencil_texturing", "GL_ANGLE_stencil_texturing"),
    (
        "EXT_disjoint_timer_query_webgl2",
        "GL_EXT_disjoint_timer_query",
    ),
    // ANGLE reports DXT1, DXT3 and DXT5 apart; WebGL's extension needs all three.
    (
        "WEBGL_compressed_texture_s3tc",
        "GL_ANGLE_texture_compression_dxt5",
    ),
    (
        "WEBGL_compressed_texture_s3tc_srgb",
        "GL_EXT_texture_compression_s3tc_srgb",
    ),
    (
        "EXT_texture_compression_rgtc",
        "GL_EXT_texture_compression_rgtc",
    ),
    (
        "EXT_texture_compression_bptc",
        "GL_EXT_texture_compression_bptc",
    ),
    ("EXT_texture_norm16", "GL_EXT_texture_norm16"),
    ("EXT_render_snorm", "GL_EXT_render_snorm"),
    ("OES_draw_buffers_indexed", "GL_OES_draw_buffers_indexed"),
    ("WEBGL_blend_func_extended", "GL_EXT_blend_func_extended"),
    ("WEBGL_polygon_mode", "GL_ANGLE_polygon_mode"),
    ("EXT_depth_clamp", "GL_EXT_depth_clamp"),
    ("EXT_polygon_offset_clamp", "GL_EXT_polygon_offset_clamp"),
    (
        "EXT_texture_mirror_clamp_to_edge",
        "GL_EXT_texture_mirror_clamp_to_edge",
    ),
    ("WEBGL_clip_cull_distance", "GL_ANGLE_clip_cull_distance"),
    (
        NOPERSPECTIVE_INTERPOLATION,
        crate::shader::NOPERSPECTIVE_EXTENSION,
    ),
    (SAMPLE_VARIABLES, "GL_OES_sample_variables"),
    (
        MULTISAMPLE_INTERPOLATION,
        crate::shader::SAMPLE_QUALIFIER_EXTENSION,
    ),
];

/// The WebGL extension giving GLSL's `noperspective` qualifier.
pub const NOPERSPECTIVE_INTERPOLATION: &str = "NV_shader_noperspective_interpolation";

/// The WebGL extension giving the sample number, position and mask to fragment programs.
pub const SAMPLE_VARIABLES: &str = "OES_sample_variables";

/// The WebGL extension giving GLSL's `sample` qualifier.
pub const MULTISAMPLE_INTERPOLATION: &str = "OES_shader_multisample_interpolation";

/// The extensions the back end uses that the context has, by WebGL name, less those switched off.
pub(crate) fn extensions(have: &BTreeSet<String>, off: &[&str]) -> BTreeSet<&'static str> {
    EXTENSIONS
        .iter()
        .filter(|(web, native)| {
            (have.contains(*web) || have.contains(*native)) && !off.contains(web)
        })
        .map(|(web, _)| *web)
        .collect()
}

/// Every extension the context names.
pub(crate) fn supported(gl: &impl OpenGlEs) -> BTreeSet<String> {
    let mut count = [0];
    gl.get_integerv(gles::NUM_EXTENSIONS, &mut count);
    (0..count[0].max(0) as u32)
        .filter_map(|i| gl.get_stringi(gles::EXTENSIONS, i))
        .map(|name| String::from_utf8_lossy(&name).into_owned())
        .collect()
}

/// A string of the context's, empty where it gives none.
pub(crate) fn string(gl: &impl OpenGlEs, name: u32) -> String {
    gl.get_string(name)
        .map(|text| String::from_utf8_lossy(&text).into_owned())
        .unwrap_or_default()
}

/// One integer of the context's state.
pub(crate) fn integer(gl: &impl OpenGlEs, name: u32) -> i32 {
    let mut value = [0];
    gl.get_integerv(name, &mut value);
    value[0]
}

/// One float of the context's state.
pub(crate) fn float(gl: &impl OpenGlEs, name: u32) -> f32 {
    let mut value = [0.0];
    gl.get_floatv(name, &mut value);
    value[0]
}

/// One new object name from a `glGen*` call; none where GL gave 0.
pub(crate) fn one(generate: impl FnOnce(&mut [u32])) -> Option<u32> {
    let mut name = [0];
    generate(&mut name);
    (name[0] != 0).then_some(name[0])
}

/// A uniform's location in a linked program; none where the program has no such uniform.
pub(crate) fn location(gl: &impl OpenGlEs, program: u32, name: &str) -> Option<i32> {
    let name = std::ffi::CString::new(name).ok()?;
    Some(gl.get_uniform_location(program, &name)).filter(|&at| at >= 0)
}

/// A uniform block's index in a linked program; none where the program has no such block.
pub(crate) fn block_index(gl: &impl OpenGlEs, program: u32, name: &str) -> Option<u32> {
    let name = std::ffi::CString::new(name).ok()?;
    Some(gl.get_uniform_block_index(program, &name)).filter(|&index| index != gles::INVALID_INDEX)
}

/// Whether a shader compiled.
pub(crate) fn compiled(gl: &impl OpenGlEs, shader: u32) -> bool {
    let mut status = [0];
    gl.get_shaderiv(shader, gles::COMPILE_STATUS, &mut status);
    status[0] != 0
}

/// Whether a program linked.
pub(crate) fn linked(gl: &impl OpenGlEs, program: u32) -> bool {
    let mut status = [0];
    gl.get_programiv(program, gles::LINK_STATUS, &mut status);
    status[0] != 0
}

/// Whether a program's compile and link have ended (KHR_parallel_shader_compile).
pub(crate) fn completed(gl: &impl OpenGlEs, program: u32) -> bool {
    let mut status = [0];
    gl.get_programiv(program, gles::COMPLETION_STATUS_KHR, &mut status);
    status[0] != 0
}

/// A log of `glGetShaderInfoLog` or `glGetProgramInfoLog`, as text.
fn log(length: i32, read: impl FnOnce(&mut [u8]) -> i32) -> String {
    let mut bytes = vec![0; length.max(1) as usize];
    let written = read(&mut bytes);
    bytes.truncate(written as usize);
    String::from_utf8_lossy(&bytes).into_owned()
}

/// A shader's compile log.
pub(crate) fn shader_log(gl: &impl OpenGlEs, shader: u32) -> String {
    let mut length = [0];
    gl.get_shaderiv(shader, gles::INFO_LOG_LENGTH, &mut length);
    log(length[0], |bytes| gl.get_shader_info_log(shader, bytes))
}

/// A program's link log.
pub(crate) fn program_log(gl: &impl OpenGlEs, program: u32) -> String {
    let mut length = [0];
    gl.get_programiv(program, gles::INFO_LOG_LENGTH, &mut length);
    log(length[0], |bytes| gl.get_program_info_log(program, bytes))
}

/// One value of a query object.
pub(crate) fn query_value(gl: &impl OpenGlEs, query: u32, name: u32) -> u32 {
    let mut value = [0];
    gl.get_query_objectuiv(query, name, &mut value);
    value[0]
}

/// How many bits the GPU's timestamps have; zero where it writes none.
pub(crate) fn timestamp_bits(gl: &impl OpenGlEs) -> u32 {
    let mut bits = [0];
    match gl.get_queryiv_ext(gles::TIMESTAMP_EXT, gles::QUERY_COUNTER_BITS_EXT, &mut bits) {
        Some(()) => bits[0] as u32,
        None => 0,
    }
}

/// The sample counts GL takes for a renderbuffer of `internal`.
pub(crate) fn sample_counts(gl: &impl OpenGlEs, internal: u32) -> Vec<i32> {
    let mut n = [0];
    gl.get_internalformativ(
        gles::RENDERBUFFER,
        internal,
        gles::NUM_SAMPLE_COUNTS,
        &mut n,
    );
    let mut counts = vec![0; n[0] as usize];
    gl.get_internalformativ(gles::RENDERBUFFER, internal, gles::SAMPLES, &mut counts);
    counts
}

/// Copies bytes of the buffer bound at `target` into `dst`, waiting for the GPU: what WebGL's
/// `getBufferSubData` does, by the OpenGL ES crate's copying read of a mapped range. False when the read
/// failed and `dst` holds nothing read.
pub(crate) fn get_buffer_sub_data(
    gl: &impl OpenGlEs,
    target: u32,
    offset: u64,
    dst: &mut [u8],
) -> bool {
    dst.is_empty() || gl.map_buffer_range_read(target, offset as i64, dst)
}

/// Writes `line` on the host's error output: standard error natively, the console in the browser.
pub fn report(line: &str) {
    #[cfg(not(target_arch = "wasm32"))]
    eprintln!("{line}");
    #[cfg(target_arch = "wasm32")]
    web_sys::console::error_1(&line.into());
}

#[cfg(not(target_arch = "wasm32"))]
pub(crate) use native::*;

#[cfg(not(target_arch = "wasm32"))]
mod native {
    use std::path::{Path, PathBuf};
    use std::sync::{Mutex, PoisonError};
    use wcontainers_egl::Egl;
    use wcontainers_egl::constants as egl;
    use wcontainers_opengl_es::OnEgl;

    /// The EGL objects a context made by [`context`] lives in, destroyed when this is dropped: after the
    /// back end's last OpenGL ES call, since the back end holds it as its last field. The display stays
    /// initialised: every back end of the process shares it, and terminating it would end their contexts too.
    pub(crate) struct Held {
        release: Option<Box<dyn FnOnce()>>,
    }

    impl Drop for Held {
        fn drop(&mut self) {
            if let Some(release) = self.release.take() {
                release();
            }
        }
    }

    impl core::fmt::Debug for Held {
        fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
            f.write_str("Held")
        }
    }

    /// The EGL library in `folder` (the system's where none is named), loaded once for the process: the
    /// OpenGL ES crate unloads a library with its last handle, and Mesa's then loads its driver again for the
    /// next context (55 ms a back end on the ARM64 build machine, MEASURED in the tenth run).
    pub(crate) fn library(
        folder: Option<&Path>,
    ) -> Result<wcontainers_egl_direct::Library, String> {
        static LOADED: Mutex<Vec<(Option<PathBuf>, wcontainers_egl_direct::Library)>> =
            Mutex::new(Vec::new());
        let mut loaded = LOADED.lock().unwrap_or_else(PoisonError::into_inner);
        once(
            &mut loaded,
            folder,
            <wcontainers_egl_direct::Library as Egl>::load,
        )
    }

    /// What `load` gives of `folder`, kept in `loaded`: given again for a folder it was loaded from before.
    pub(super) fn once<L: Clone>(
        loaded: &mut Vec<(Option<PathBuf>, L)>,
        folder: Option<&Path>,
        load: impl FnOnce(Option<&Path>) -> Option<L>,
    ) -> Result<L, String> {
        if let Some((_, library)) = loaded.iter().find(|(named, _)| named.as_deref() == folder) {
            return Ok(library.clone());
        }
        let library = load(folder).ok_or_else(|| {
            format!("no EGL library giving every entry point by name in {folder:?}")
        })?;
        loaded.push((folder.map(Path::to_path_buf), library.clone()));
        Ok(library)
    }

    /// Makes an OpenGL ES 3 context through the EGL `library`, with a 1 by 1 off-screen surface, since every
    /// picture is drawn into textures. The OpenGL ES crate makes the context current on the calling thread
    /// before each call, and gives no window surface yet.
    pub(crate) fn context<E: Egl + 'static, O: OnEgl<E>>(library: E) -> Result<(O, Held), String> {
        let display = library.get_display().ok_or("EGL gave no default display")?;
        library
            .initialize(&display)
            .ok_or_else(|| format!("eglInitialize: {:#x}", library.get_error()))?;
        if !library.bind_api(egl::OPENGL_ES_API as u32) {
            return Err(format!("eglBindAPI: {:#x}", library.get_error()));
        }
        // EGL sorts deeper colour buffers first, so the RGBA8 one is picked out.
        let attributes = [
            egl::SURFACE_TYPE,
            egl::PBUFFER_BIT,
            egl::RENDERABLE_TYPE,
            egl::OPENGL_ES3_BIT,
            egl::NONE,
        ];
        let mut configs = vec![None; 256];
        library
            .choose_config(&display, &attributes, &mut configs)
            .ok_or_else(|| format!("eglChooseConfig: {:#x}", library.get_error()))?;
        let config = configs
            .into_iter()
            .flatten()
            .find(|c| {
                let is = |a, size| library.get_config_attrib(&display, c, a) == Some(size);
                [
                    egl::RED_SIZE,
                    egl::GREEN_SIZE,
                    egl::BLUE_SIZE,
                    egl::ALPHA_SIZE,
                ]
                .into_iter()
                .all(|a| is(a, 8))
                    && is(egl::SAMPLES, 0)
            })
            .ok_or("the EGL library has no RGBA8 OpenGL ES 3 configuration")?;
        let context = library
            .create_context(
                &display,
                &config,
                None,
                &[egl::CONTEXT_CLIENT_VERSION, 3, egl::NONE],
            )
            .ok_or_else(|| format!("eglCreateContext: {:#x}", library.get_error()))?;
        let Some(pbuffer) = library.create_pbuffer_surface(
            &display,
            &config,
            &[egl::WIDTH, 1, egl::HEIGHT, 1, egl::NONE],
        ) else {
            let error = library.get_error();
            library.destroy_context(&display, &context);
            return Err(format!("eglCreatePbufferSurface: {error:#x}"));
        };
        let gl = O::new(&library, &display, &context, Some(&pbuffer), Some(&pbuffer));
        let release = move || {
            library.make_current(&display, None, None, None);
            library.destroy_surface(&display, &pbuffer);
            library.destroy_context(&display, &context);
        };
        match gl {
            Some(gl) => Ok((
                gl,
                Held {
                    release: Some(Box::new(release)),
                },
            )),
            None => {
                release();
                Err("the OpenGL ES crate did not bind the context".into())
            }
        }
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    /// An extension the back end uses is found by its WebGL name (a browser's) or its native one (an
    /// EGL library's), and not where it is switched off.
    #[test]
    fn extensions_are_found_by_either_name_unless_off() {
        let (web, native) = EXTENSIONS[0];
        for name in [web, native] {
            let have = BTreeSet::from([name.to_string()]);
            assert_eq!(extensions(&have, &[]), BTreeSet::from([web]), "{name}");
            assert_eq!(extensions(&have, &[web]), BTreeSet::new(), "{name} off");
        }
    }

    /// What a context lives in says only that it is held: EGL's objects have no text of their own.
    #[test]
    fn what_a_context_lives_in_is_named_held() {
        let b = crate::kept::recorded();
        assert_eq!(format!("{:?}", b.held), "Some(Held)");
    }

    /// A library is loaded once from each folder and from the system, however often and in whatever order they are asked for,
    /// and one that is not there is asked for again.
    #[test]
    fn a_library_is_loaded_once_a_folder() {
        let folders = ["a", "b", "c"].map(std::path::PathBuf::from);
        let mut loaded = Vec::new();
        let mut loads = 0;
        for turn in 0..2 {
            for (n, folder) in [None, Some(&folders[0]), Some(&folders[1])]
                .into_iter()
                .enumerate()
            {
                let given = once(&mut loaded, folder.map(|f| f.as_path()), |asked| {
                    assert_eq!(asked, folder.map(|f| f.as_path()));
                    loads += 1;
                    Some(10 + n)
                });
                assert_eq!(given, Ok(10 + n), "turn {turn}");
            }
            let none = once(&mut loaded, Some(&folders[2]), |_| None);
            let why = "no EGL library giving every entry point by name in Some(\"c\")";
            assert_eq!(none, Err(why.into()), "turn {turn}");
        }
        assert_eq!((loads, loaded.len()), (3, 3));
    }

    /// A read of no bytes succeeds and asks GL for nothing.
    #[test]
    fn an_empty_buffer_read_asks_gl_for_nothing() {
        let b = crate::kept::recorded();
        *b.gl.log.borrow_mut() = Some(Vec::new());
        assert!(get_buffer_sub_data(&b.gl, gles::ARRAY_BUFFER, 0, &mut []));
        assert_eq!(b.gl.log.borrow_mut().take(), Some(Vec::new()));
    }

    /// The context draws by default into an RGBA8 configuration without samples (the pbuffer the
    /// back end makes current), whatever deeper or multisampled ones EGL lists first.
    #[test]
    fn the_default_framebuffer_is_rgba8_without_samples() {
        let b = crate::kept::recorded();
        b.gl.bind_framebuffer(gles::FRAMEBUFFER, 0);
        let bits = [
            gles::RED_BITS,
            gles::GREEN_BITS,
            gles::BLUE_BITS,
            gles::ALPHA_BITS,
            gles::SAMPLES,
        ]
        .map(|name| integer(&b.gl, name));
        assert_eq!(bits, [8, 8, 8, 8, 0]);
    }

    /// An EGL library of nine configurations that keeps what it is asked to make and destroy: the first of ten bits a
    /// channel, the second of eight with four samples, four each without one channel, then three of eight bits without
    /// samples, which EGL lists the plainest first.
    #[derive(Clone, Default)]
    struct Told {
        calls: std::rc::Rc<std::cell::RefCell<Vec<String>>>,
        no_surface: bool,
        no_context: bool,
    }

    impl Told {
        fn told(&self, call: String) {
            self.calls.borrow_mut().push(call);
        }
    }

    /// Which of the four sizes, alpha first, configuration `config` of the third to the sixth lacks.
    fn config_of(config: u32) -> i32 {
        config as i32 - 3
    }

    impl wcontainers_egl::Egl for Told {
        type Config = u32;
        type Context = u32;
        type Display = u32;
        type Surface = u32;
        fn load(_folder: Option<&std::path::Path>) -> Option<Self> {
            None
        }
        fn bind_api(&self, api: u32) -> bool {
            self.told(format!("bind_api {api:#x}"));
            true
        }
        fn choose_config(
            &self,
            _: &u32,
            wanted: &[i32],
            configs: &mut [Option<u32>],
        ) -> Option<i32> {
            self.told(format!("choose_config {wanted:x?}"));
            for (config, place) in (1..=9).zip(configs) {
                *place = Some(config);
            }
            Some(9)
        }
        fn create_context(
            &self,
            _: &u32,
            config: &u32,
            _: Option<&u32>,
            wanted: &[i32],
        ) -> Option<u32> {
            self.told(format!("create_context of {config} {wanted:x?}"));
            Some(20)
        }
        fn create_pbuffer_surface(&self, _: &u32, config: &u32, wanted: &[i32]) -> Option<u32> {
            self.told(format!("create_pbuffer_surface of {config} {wanted:x?}"));
            (!self.no_surface).then_some(30)
        }
        fn destroy_context(&self, dpy: &u32, context: &u32) -> bool {
            self.told(format!("destroy_context {dpy} {context}"));
            true
        }
        fn destroy_surface(&self, dpy: &u32, surface: &u32) -> bool {
            self.told(format!("destroy_surface {dpy} {surface}"));
            true
        }
        fn get_config_attrib(&self, _: &u32, config: &u32, attribute: i32) -> Option<i32> {
            // EGL's numbers of the alpha, blue, green and red sizes and of the samples.
            Some(match (attribute, config) {
                (0x3021..=0x3024, 1) => 10,
                (0x3031, 2) => 4,
                // One lacks a channel's size, each another's.
                (0x3021..=0x3024, 3..=6) if attribute == 0x3021 + config_of(*config) => 0,
                (0x3021..=0x3024, _) => 8,
                _ => 0,
            })
        }
        fn get_display(&self) -> Option<u32> {
            Some(10)
        }
        fn get_error(&self) -> i32 {
            0x3003
        }
        fn initialize(&self, _: &u32) -> Option<(i32, i32)> {
            Some((1, 5))
        }
        fn make_current(
            &self,
            dpy: &u32,
            draw: Option<&u32>,
            read: Option<&u32>,
            context: Option<&u32>,
        ) -> bool {
            self.told(format!("make_current {dpy} {draw:?} {read:?} {context:?}"));
            true
        }
        fn query_string(&self, _: Option<&u32>, _: i32) -> Option<Vec<u8>> {
            None
        }
        fn query_surface(&self, _: &u32, _: &u32, _: i32) -> Option<i32> {
            None
        }
        fn swap_buffers(&self, _: &u32, _: &u32) -> bool {
            false
        }
        fn swap_interval(&self, _: &u32, _: i32) -> bool {
            false
        }
    }

    impl wcontainers_opengl_es::OnEgl<Told> for crate::calls::each_call::Probe {
        fn new(
            egl: &Told,
            display: &u32,
            context: &u32,
            draw: Option<&u32>,
            read: Option<&u32>,
        ) -> Option<Self> {
            egl.told(format!("bound {display} {context} {draw:?} {read:?}"));
            (!egl.no_context).then(Self::default)
        }
    }

    /// A context is made in the first configuration for off-screen surfaces and OpenGL ES 3 of eight bits a channel without
    /// samples, on a surface of one texel. What it lives in is destroyed when the back end lets it go, its surface before
    /// it and neither current, and at once where a later step fails. The numbers are EGL's (its registry's `egl.xml`).
    #[test]
    fn a_context_destroys_what_it_lives_in() {
        let made = [
            "bind_api 0x30a0",
            // The surface type is a pixel buffer, the client OpenGL ES 3.
            "choose_config [3033, 1, 3040, 40, 3038]",
            "create_context of 7 [3098, 3, 3038]",
            "create_pbuffer_surface of 7 [3057, 1, 3056, 1, 3038]",
        ];
        let bound = ["bound 10 20 Some(30) Some(30)"];
        let gone = [
            "make_current 10 None None None",
            "destroy_surface 10 30",
            "destroy_context 10 20",
        ];
        let context = context::<Told, crate::calls::each_call::Probe>;
        let whole = Told::default();
        let calls = whole.calls.clone();
        let (_gl, held) = context(whole).expect("a context");
        assert_eq!(*calls.borrow(), [&made[..], &bound].concat());
        drop(held);
        assert_eq!(*calls.borrow(), [&made[..], &bound, &gone].concat());

        let failing = Told {
            no_surface: true,
            ..Told::default()
        };
        let calls = failing.calls.clone();
        let refused = context(failing).err();
        assert_eq!(refused.as_deref(), Some("eglCreatePbufferSurface: 0x3003"));
        assert_eq!(*calls.borrow(), [&made[..], &gone[2..]].concat());

        let failing = Told {
            no_context: true,
            ..Told::default()
        };
        let calls = failing.calls.clone();
        let refused = context(failing).err();
        let why = "the OpenGL ES crate did not bind the context";
        assert_eq!(refused.as_deref(), Some(why));
        assert_eq!(*calls.borrow(), [&made[..], &bound, &gone].concat());
    }
}
