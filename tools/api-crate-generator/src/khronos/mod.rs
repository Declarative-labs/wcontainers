//! The generator's front end for Khronos's registries: the OpenGL ES and EGL crates the WebGL route calls natively.
//!
//! It reads gl.xml, egl.xml, and ANGLE's gl_angle_ext.xml for ANGLE's own extensions.
//!
//!   api-crate-generator khronos <gl.xml> <egl.xml> <gl_angle_ext.xml> <output folder>

mod classify;
mod registry;
mod sets;
mod write;

pub use classify::scalar as classify_scalar;

const TEMPLATES: write::Templates = write::Templates {
    egl_direct: include_str!("../../templates/khronos/egl-direct.rs"),
    egl_manifest: include_str!("../../templates/khronos/egl-direct.toml"),
    gl_direct: include_str!("../../templates/khronos/opengl-es-direct.rs"),
    gl_manifest: include_str!("../../templates/khronos/opengl-es-direct.toml"),
    gl_direct_test: include_str!("../../templates/khronos/opengl-es-direct-test.rs"),
    gl_direct_kept: include_str!("../../templates/khronos/opengl-es-direct-kept.rs"),
    gl_suite: include_str!("../../templates/khronos/opengl-es-suite.rs"),
    gl_suite_manifest: include_str!("../../templates/khronos/opengl-es-suite.toml"),
    gl_direct_arguments: include_str!("../../templates/khronos/opengl-es-direct-arguments.rs"),
    own_process: include_str!("../../templates/own_process.rs"),
    fake: include_str!("../../templates/khronos/fake-egl.c"),
};

/// Reads a set's registry files for the set's API: `path` whole, and what `more` adds.
fn read(set: &sets::Set, path: &str, more: &[&str]) -> Result<registry::Registry, String> {
    let read_one = |path: &str| -> Result<registry::Registry, String> {
        let text = std::fs::read_to_string(path).map_err(|error| format!("{path}: {error}"))?;
        registry::read(&text, set.api).map_err(|error| format!("{path}: {error}"))
    };
    let mut registry = read_one(path)?;
    for path in more.iter().copied() {
        registry.merge(read_one(path)?)?;
    }
    Ok(registry)
}

/// Returns each set with its registry files: the one read whole, then the ones added.
///
/// EGL reads egl.xml alone; OpenGL ES reads gl.xml and adds ANGLE's file, whose extensions are OpenGL ES's.
fn files_of<'a>(gl: &'a str, egl: &'a str, angle: &'a str) -> Vec<(&'static sets::Set, &'a str, Vec<&'a str>)> {
    vec![(&sets::EGL, egl, Vec::new()), (&sets::OPENGL_ES, gl, vec![angle])]
}

/// Writes the OpenGL ES and EGL crates into `out/crates`, and returns the report.
pub fn generate(gl: &str, egl: &str, angle: &str, out: &std::path::Path) -> Result<String, String> {
    let mut report = String::new();
    let mut failures = Vec::new();
    let mut written = Vec::new();
    for (set, path, more) in files_of(gl, egl, angle) {
        let registry = read(set, path, &more)?;
        match classify::classify(&registry, set) {
            Ok(classified) => written.push((set, registry, classified)),
            Err(failure) => failures.push(failure),
        }
    }
    if !failures.is_empty() {
        return Err(format!("CLASSIFY FAILED:\n{}", failures.join(crate::complete::FINDING_SEPARATOR)));
    }
    // The OpenGL ES suite counts the EGL calls that reach the implementation too: it takes EGL's set.
    let egl = written.iter().find(|(set, _, _)| set.api == "egl").map(|(set, _, classified)| (*set, classified));
    for (set, registry, classified) in &written {
        report.push_str(&write::write(registry, &[set], std::slice::from_ref(classified), egl, out, &TEMPLATES)?);
    }
    Ok(report)
}

#[cfg(test)]
mod made_up_files {
    use super::{classify, files_of, generate, read, sets};

    #[test]
    fn every_sets_classify_failures_fail_the_generation() {
        let folder = std::env::temp_dir().join(format!("gac-khronos-fail-{}-{:?}", std::process::id(), std::thread::current().id()));
        std::fs::create_dir_all(&folder).expect("the folder is made");
        let empty = folder.join("empty.xml");
        std::fs::write(&empty, "<registry></registry>").expect("the empty file is written");
        let empty = empty.to_str().expect("a path of text");
        let failures = |set: &sets::Set| classify::classify(&read(set, empty, &[]).expect("the empty file reads"), set).map(|_| ()).expect_err("an empty registry has none of the set's commands");
        let (egl, gl) = (failures(&sets::EGL), failures(&sets::OPENGL_ES));
        assert!(egl.starts_with("eglBindAPI: not in the registry") && gl.starts_with("glActiveTexture: not in the registry"), "{egl}\n{gl}");
        let answer = generate(empty, empty, empty, &folder.join("out"));
        let written = folder.join("out").exists();
        std::fs::remove_dir_all(&folder).expect("the folder is removed");
        assert_eq!(answer, Err(format!("CLASSIFY FAILED:\n{egl}\n{gl}")));
        assert!(!written, "nothing is written when a set fails");
    }

    /// Checks that one set failing to classify fails the generation with its failures alone, and writes nothing.
    ///
    /// The other set reads the pinned registries and classifies. It needs `GAC_KHRONOS` (gl.xml, egl.xml and ANGLE's
    /// file, one per line), and fails when asked for without it.
    #[test]
    #[ignore = "needs GAC_KHRONOS"]
    fn one_sets_classify_failure_fails_the_generation() {
        let Some(registries) = std::env::var_os("GAC_KHRONOS") else {
            panic!("GAC_KHRONOS (the pinned registries, one per line) must be set");
        };
        let registries: Vec<String> = registries.to_string_lossy().lines().map(str::to_string).collect();
        let [gl, egl, angle] = registries.as_slice() else {
            panic!("GAC_KHRONOS holds three paths: {registries:?}");
        };
        let folder = std::env::temp_dir().join(format!("gac-khronos-one-{}-{:?}", std::process::id(), std::thread::current().id()));
        std::fs::create_dir_all(&folder).expect("the folder is made");
        let empty = folder.join("empty.xml");
        std::fs::write(&empty, "<registry></registry>").expect("the empty file is written");
        let empty = empty.to_str().expect("a path of text");
        let failures = |set: &sets::Set| classify::classify(&read(set, empty, &[]).expect("the empty file reads"), set).map(|_| ()).expect_err("an empty registry has none of the set's commands");
        let (egl_failures, gl_failures) = (failures(&sets::EGL), failures(&sets::OPENGL_ES));
        assert!(egl_failures.starts_with("eglBindAPI: not in the registry") && gl_failures.starts_with("glActiveTexture: not in the registry"));
        // EGL alone fails: OpenGL ES reads gl.xml with ANGLE's file.
        let egl_out = folder.join("egl-fails");
        let egl_answer = generate(gl, empty, angle, &egl_out);
        let egl_written = egl_out.exists();
        // OpenGL ES alone fails: EGL reads egl.xml.
        let gl_out = folder.join("gl-fails");
        let gl_answer = generate(empty, egl, empty, &gl_out);
        let gl_written = gl_out.exists();
        std::fs::remove_dir_all(&folder).expect("the folder is removed");
        assert_eq!(egl_answer, Err(format!("CLASSIFY FAILED:\n{egl_failures}")));
        assert_eq!(gl_answer, Err(format!("CLASSIFY FAILED:\n{gl_failures}")));
        assert!(!egl_written && !gl_written, "nothing is written when one set fails");
    }

    /// Checks that EGL reads its own file alone, and OpenGL ES its own file with ANGLE's added.
    #[test]
    fn each_set_reads_its_own_files() {
        let files: Vec<(&str, &str, Vec<&str>)> = files_of("gl.xml", "egl.xml", "angle.xml").into_iter().map(|(set, path, more)| (set.folder, path, more)).collect();
        assert_eq!(files, [("egl", "egl.xml", vec![]), ("opengl-es", "gl.xml", vec!["angle.xml"])]);
    }

    /// Returns a registry text of one extension and one value, both named by the caller.
    ///
    /// The extension requires `glEach` for every API and `glOwn<Api>` for each API alone.
    fn registry_text(extension: &str, value: &str) -> String {
        let only = |api: &str| format!("<require api=\"{api}\"><command name=\"glOwn{api}\"/></require>");
        format!(
            "<registry><enums><enum name=\"{value}\" value=\"1\"/></enums><extensions><extension name=\"{extension}\" supported=\"gles2|egl\"><require><command name=\"glEach\"/></require>{}{}</extension></extensions></registry>",
            only("gles2"),
            only("egl"),
        )
    }

    #[test]
    fn a_sets_files_are_read_for_its_own_api() {
        let folder = std::env::temp_dir().join(format!("gac-khronos-read-{}-{:?}", std::process::id(), std::thread::current().id()));
        std::fs::create_dir_all(&folder).expect("the folder is made");
        let first = folder.join("first.xml");
        let second = folder.join("second.xml");
        std::fs::write(&first, registry_text("GL_X_first", "GL_FIRST")).expect("the first file is written");
        std::fs::write(&second, registry_text("GL_X_second", "GL_SECOND")).expect("the second file is written");
        let (first, second) = (first.to_str().expect("a path of text"), second.to_str().expect("a path of text"));
        for (set, other) in [(&sets::OPENGL_ES, &sets::EGL), (&sets::EGL, &sets::OPENGL_ES)] {
            let registry = read(set, first, &[second]).expect("the made-up files read");
            let both = ["GL_X_first".to_string(), "GL_X_second".to_string()];
            assert_eq!(registry.extensions_of("glEach", set.api), both, "{}", set.api);
            assert_eq!(registry.extensions_of(&format!("glOwn{}", set.api), set.api), both, "{}", set.api);
            assert_eq!(registry.extensions_of(&format!("glOwn{}", other.api), set.api), Vec::<String>::new(), "{}", set.api);
            assert!(registry.value("GL_FIRST", set.api).is_some() && registry.value("GL_SECOND", set.api).is_some(), "{}", set.api);
            // The first file alone is read when nothing is added.
            let alone = read(set, first, &[]).expect("the made-up file reads");
            assert_eq!(alone.extensions_of("glEach", set.api), ["GL_X_first".to_string()], "{}", set.api);
        }
        // A file that is not there fails, named.
        let missing = folder.join("missing.xml");
        let missing = missing.to_str().expect("a path of text");
        assert!(read(&sets::EGL, first, &[missing]).is_err_and(|error| error.starts_with(missing)));
        assert!(read(&sets::EGL, missing, &[]).is_err_and(|error| error.starts_with(missing)));
        // A file that is no registry fails, named, first or added.
        let broken = folder.join("broken.xml");
        std::fs::write(&broken, "<registry>").expect("the broken file is written");
        let broken = broken.to_str().expect("a path of text");
        assert!(read(&sets::EGL, broken, &[]).is_err_and(|error| error.starts_with(broken)));
        assert!(read(&sets::EGL, first, &[broken]).is_err_and(|error| error.starts_with(broken)));
        std::fs::remove_dir_all(&folder).expect("the folder is removed");
    }
}
