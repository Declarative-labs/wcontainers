// Written by tools/api-crate-generator from Khronos's gl.xml (and ANGLE's gl_angle_ext.xml for ANGLE's extensions), pinned in src/khronos/write.rs. Do not edit.
//! The conformance suite on the direct crates, over the EGL library in the folder WCONTAINERS_EGL_FOLDER names, or the
//! system's when it names none.

/// The folder the EGL library is loaded from.
fn folder() -> Option<std::path::PathBuf> {
    std::env::var_os("WCONTAINERS_EGL_FOLDER").map(std::path::PathBuf::from)
}

#[cfg(not(target_arch = "wasm32"))]
mod direct {
    wcontainers_opengl_es_conformance::tests!(
        wcontainers_egl_direct::Library,
        wcontainers_opengl_es_direct::OpenGlEsContext,
        super::folder(),
        wcontainers_opengl_es_direct::OpenGlEsContext::refusals,
        wcontainers_egl_direct::Library::refusals
    );
}

/// What the direct crates add to the trait: a context that owns its EGL objects (NEEDED "After GI7" item 5).
#[cfg(not(target_arch = "wasm32"))]
mod owned {
    use wcontainers_egl::Egl;
    use wcontainers_egl::constants as egl;
    use wcontainers_egl_direct::Library;
    use wcontainers_opengl_es::constants as gl;
    use wcontainers_opengl_es::{OnEgl, OpenGlEs};
    use wcontainers_opengl_es_direct::OpenGlEsContext;

    /// A context made by `owning` destroys its EGL context and surface at its drop: the glue refuses their
    /// handles after it, as ended.
    #[test]
    fn owning_destroys_at_drop() {
        let library = Library::load(super::folder().as_deref()).expect("EGL loads from the folder named");
        let display = library.get_display().expect("the default display");
        library.initialize(&display).expect("the display initializes");
        assert!(library.bind_api(egl::OPENGL_ES_API.cast_unsigned()));
        let mut configs = vec![None; 1];
        let wanted = [egl::SURFACE_TYPE, egl::PBUFFER_BIT, egl::RENDERABLE_TYPE, egl::OPENGL_ES3_BIT, egl::NONE];
        library.choose_config(&display, &wanted, &mut configs).expect("eglChooseConfig succeeds");
        let config = configs[0].clone().expect("a configuration");
        let context = library.create_context(&display, &config, None, &[egl::CONTEXT_MAJOR_VERSION, 3, egl::NONE]).expect("a context");
        let surface = library.create_pbuffer_surface(&display, &config, &[egl::WIDTH, 1, egl::HEIGHT, 1, egl::NONE]).expect("a surface");
        let owner = OpenGlEsContext::owning(library.clone(), display.clone(), context.clone(), Some(surface.clone()), Some(surface.clone()))
            .expect("the context binds");
        assert!(owner.get_string(gl::VERSION).is_some_and(|version| version.starts_with(b"OpenGL ES 3")));
        drop(owner);
        let before = library.refusals();
        assert!(!library.destroy_surface(&display, &surface), "the surface was destroyed at the drop");
        assert!(!library.destroy_context(&display, &context), "the context was destroyed at the drop");
        assert_eq!(library.refusals(), before + 2, "both refused by the glue itself: their handles had ended");
    }

    /// The variable set for the process `refused_make_current_reaches_no_context` runs itself in.
    const ALONE_VARIABLE: &str = "WCONTAINERS_ES_TEST_ALONE";
    /// How long that process is given.
    const ALONE_LIMIT: std::time::Duration = std::time::Duration::from_secs(60);

    /// The blend color this thread's own context is given, and the one the refused binding asks for.
    const OWN_BLEND: [f32; 4] = [0.25, 0.5, 0.75, 1.0];
    const REFUSED_BLEND: [f32; 4] = [1.0, 0.0, 0.0, 0.5];

    /// A binding whose eglMakeCurrent EGL refuses is not entered. Its context is current on another thread, so EGL
    /// refuses with EGL_BAD_ACCESS (EGL 1.5 §3.7.3) and leaves this thread's current context current; the binding's
    /// OpenGL ES call then reaches no context: the glue records CONTEXT_LOST for it, and the context current on this
    /// thread keeps the blend color it was given.
    #[test]
    fn refused_make_current_reaches_no_context() {
        // Alone in a process of its own (this test run again), so that no other test's thread shares the EGL library's
        // state with its two threads, and ended by name when it does not finish in ALONE_LIMIT.
        if std::env::var_os(ALONE_VARIABLE).is_none() {
            let binary = std::env::current_exe().expect("the test binary");
            let mut child = std::process::Command::new(binary)
                .args(["--exact", "owned::refused_make_current_reaches_no_context", "--nocapture", "--test-threads=1"])
                .env(ALONE_VARIABLE, "1")
                .spawn()
                .expect("the test's own process runs");
            let started = std::time::Instant::now();
            loop {
                if let Some(status) = child.try_wait().expect("the test's own process is waited for") {
                    assert!(status.success(), "refused_make_current_reaches_no_context, in its own process: {status}");
                    return;
                }
                if started.elapsed() > ALONE_LIMIT {
                    let _ = child.kill();
                    let _ = child.wait();
                    panic!("refused_make_current_reaches_no_context did not end in {ALONE_LIMIT:?}");
                }
                std::thread::sleep(std::time::Duration::from_millis(20));
            }
        }
        let library = Library::load(super::folder().as_deref()).expect("EGL loads from the folder named");
        let display = library.get_display().expect("the default display");
        library.initialize(&display).expect("the display initializes");
        assert!(library.bind_api(egl::OPENGL_ES_API.cast_unsigned()));
        let mut configs = vec![None; 1];
        let wanted = [egl::SURFACE_TYPE, egl::PBUFFER_BIT, egl::RENDERABLE_TYPE, egl::OPENGL_ES3_BIT, egl::NONE];
        library.choose_config(&display, &wanted, &mut configs).expect("eglChooseConfig succeeds");
        let config = configs[0].clone().expect("a configuration");
        let made = || {
            let context = library.create_context(&display, &config, None, &[egl::CONTEXT_MAJOR_VERSION, 3, egl::NONE]).expect("a context");
            let surface = library.create_pbuffer_surface(&display, &config, &[egl::WIDTH, 1, egl::HEIGHT, 1, egl::NONE]).expect("a surface");
            (context, surface)
        };
        let (elsewhere, elsewhere_surface) = made();
        let (own, own_surface) = made();
        let (library, display) = (&library, &display);
        std::thread::scope(|scope| {
            // (Made inside the scope, so that a failed assertion drops `finished` before the scope waits for the other
            // thread: it then ends instead of waiting for ever.)
            let (current, current_there) = std::sync::mpsc::channel();
            let (finished, finished_here) = std::sync::mpsc::channel::<()>();
            let (context, surface) = (&elsewhere, &elsewhere_surface);
            scope.spawn(move || {
                let there = <OpenGlEsContext as OnEgl<Library>>::new(library, display, context, Some(surface), Some(surface)).expect("a binding on the other thread");
                there.flush();
                current.send(there.refusals()).expect("the test thread waits");
                let _ = finished_here.recv();
                drop(there);
                assert!(library.make_current(display, None, None, None), "the other thread releases its context");
            });
            assert_eq!(current_there.recv().expect("the other thread made its context current"), 0, "the other thread's binding entered");
            let here = <OpenGlEsContext as OnEgl<Library>>::new(library, display, &own, Some(&own_surface), Some(&own_surface)).expect("a binding on this thread");
            here.blend_color(OWN_BLEND[0], OWN_BLEND[1], OWN_BLEND[2], OWN_BLEND[3]);
            let refused = <OpenGlEsContext as OnEgl<Library>>::new(library, display, &elsewhere, Some(&elsewhere_surface), Some(&elsewhere_surface)).expect("a binding of the other thread's context");
            refused.blend_color(REFUSED_BLEND[0], REFUSED_BLEND[1], REFUSED_BLEND[2], REFUSED_BLEND[3]);
            assert_eq!(refused.refusals(), 1, "the call of a binding EGL would not make current is refused by the glue");
            assert_eq!(refused.get_error(), gl::CONTEXT_LOST);
            assert_eq!(library.get_error(), egl::BAD_ACCESS, "EGL refused eglMakeCurrent of a context current on another thread");
            let mut blend = [0.0_f32; 4];
            here.get_floatv(gl::BLEND_COLOR, &mut blend);
            assert_eq!(blend, OWN_BLEND, "the context current on this thread received no call of the refused binding");
            assert_eq!(here.refusals(), 0);
            finished.send(()).expect("the other thread waits");
        });
        assert!(library.make_current(display, None, None, None));
        for (context, surface) in [(&elsewhere, &elsewhere_surface), (&own, &own_surface)] {
            assert!(library.destroy_surface(display, surface));
            assert!(library.destroy_context(display, context));
        }
    }
}

/// The suite's lists and counts held to references that share no code with the generator writing them: the traits' own
/// methods and the suite's own test functions, each read from its file's text.
mod held {
    use wcontainers_opengl_es_conformance::{EGL_TRAIT_METHODS, METHODS, ON_ANY_CONTEXT};

    /// The methods of `OpenGlEs` (gl.xml's commands in the set, and `map_buffer_range_read`, composed of two).
    const OPENGL_ES_METHODS: usize = 157;

    /// The methods of `Egl` that take the library (the set's 15 commands; `load`, which makes the library, takes none).
    const EGL_METHODS: usize = 15;

    /// The tests the suite runs on a context made by any means: its functions named `<test>_on`.
    const ANY_CONTEXT_TESTS: usize = 12;

    /// The names of the methods of the trait `name` that take `&self`, read from the `fn` lines of its block in `interface`.
    fn methods_on_self(interface: &str, name: &str) -> Vec<String> {
        let opening = format!("pub trait {name}:");
        let mut names = Vec::new();
        let mut inside = false;
        for line in interface.lines() {
            if line.starts_with(&opening) {
                inside = true;
            } else if line == "}" {
                inside = false;
            } else if inside && let Some(declared) = line.strip_prefix("    fn ") && declared.contains("(&self") {
                names.push(declared.split(['(', '<']).next().unwrap_or_default().to_string());
            }
        }
        names
    }

    #[test]
    fn the_suites_method_counts_are_the_traits() {
        let gl = methods_on_self(include_str!("../../../interface.rs"), "OpenGlEs");
        let egl = methods_on_self(include_str!("../../../../egl/interface.rs"), "Egl");
        assert_eq!(gl.len(), OPENGL_ES_METHODS, "the methods of OpenGlEs: {gl:?}");
        assert_eq!(egl.len(), EGL_METHODS, "the methods of Egl taking the library: {egl:?}");
        assert_eq!(METHODS, gl.len(), "the suite's METHODS, each called by the fuzzing and counted");
        assert_eq!(EGL_TRAIT_METHODS, egl.len(), "the suite's EGL_TRAIT_METHODS, each counted");
    }

    #[test]
    fn the_tests_on_any_context_are_the_suites_own() {
        let suite = include_str!("../../../conformance/suite.rs");
        let mut found: Vec<&str> = suite.lines().filter_map(|line| line.strip_prefix("pub fn ")?.split(['<', '(']).next()?.strip_suffix("_on")).collect();
        found.sort_unstable();
        let mut listed = ON_ANY_CONTEXT.to_vec();
        listed.sort_unstable();
        assert_eq!(found.len(), ANY_CONTEXT_TESTS, "the suite's `_on` functions: {found:?}");
        assert_eq!(listed, found, "ON_ANY_CONTEXT against the suite's `_on` functions");
        for name in ON_ANY_CONTEXT {
            assert!(suite.contains(&format!("        \"{name}\" => {name}_on(")), "run_on_any_context runs {name}");
        }
    }
}
