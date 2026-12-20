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
    fake: include_str!("../../templates/khronos/fake-egl.c"),
};

/// Reads a set's registry file for the set's API, with the commands, values and extensions of `more` files added.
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

/// Writes the OpenGL ES and EGL crates into `out/crates`, and returns the report.
pub fn generate(gl: &str, egl: &str, angle: &str, out: &std::path::Path) -> Result<String, String> {
    let mut report = String::new();
    let mut failures = Vec::new();
    let mut written = Vec::new();
    for (set, path, more) in [(&sets::EGL, egl, &[][..]), (&sets::OPENGL_ES, gl, &[angle][..])] {
        let registry = read(set, path, more)?;
        match classify::classify(&registry, set) {
            Ok(classified) => written.push((set, registry, classified)),
            Err(failure) => failures.push(failure),
        }
    }
    if !failures.is_empty() {
        return Err(format!("CLASSIFY FAILED:\n{}", failures.join("\n")));
    }
    for (set, registry, classified) in &written {
        report.push_str(&write::write(registry, &[set], std::slice::from_ref(classified), out, &TEMPLATES)?);
    }
    Ok(report)
}

#[cfg(test)]
mod made_up_files {
    use super::{read, sets};

    /// Returns a registry text of one extension for OpenGL ES and EGL that requires `glEach` for every API and
    /// `glOwn<Api>` for each API alone; with `value`, it also holds that value.
    fn registry_text(extension: &str, value: &str) -> String {
        let only = |api: &str| format!("<require api=\"{api}\"><command name=\"glOwn{api}\"/></require>");
        format!(
            "<registry><enums><enum name=\"{value}\" value=\"1\"/></enums><extensions><extension name=\"{extension}\" supported=\"gles2|egl\"><require><command name=\"glEach\"/></require>{}{}</extension></extensions></registry>",
            only("gles2"),
            only("egl"),
        )
    }

    /// Checks that a set's files are read for the set's own API, the first one whole and every other one added.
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
