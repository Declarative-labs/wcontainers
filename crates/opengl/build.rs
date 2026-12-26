//! Takes Gallium's values from the pinned Mesa's headers when `WCONTAINERS_MESA` names its Meson build
//! folder; without it the crate builds without the driver.

use std::env;
use std::path::PathBuf;

#[path = "../nir/mesa/meson_build.rs"]
mod meson_build;
use meson_build::{
    CFG, CHECK_CFG, MESA_VARIABLE, RERUN_IF_CHANGED, RERUN_IF_ENV_CHANGED, mesa_defines,
    source_folder,
};

/// The headers that hold the values, and the file of them in `OUT_DIR` (`src/pipe.rs` includes it):
/// their constants and the plain number types they are declared with. It holds no function,
/// structure or union.
const GALLIUM_HEADER: &str = "bridge/gallium.h";
const VALUES: &str = "pipe_values.rs";
/// The lines of the bindings `VALUES` keeps: constants, and type names of C's integer types.
const VALUE_LINE: &str = "pub const ";
const NUMBER_TYPE_LINE: &str = "pub type ";
const C_NUMBER_TYPE: &str = " = ::std::os::raw::c_";
const VALUE_END: char = ';';
/// The enumerations whose values the driver names, with whatever types their names take in, and the
/// constants beside them.
const ALLOWED_TYPES: &str = "pipe_.*|mesa_(prim|shader_stage)";
const ALLOWED_CONSTANTS: &str = "PIPE_.*|MESA_SHADER_.*|MESA_PRIM_.*|\
     MAX_GEOMETRY_(OUTPUT_VERTICES|TOTAL_OUTPUT_COMPONENTS|SHADER_INVOCATIONS)";
/// The Gallium file whose defines the headers are read with, from Mesa's compile commands.
const DEFINES_FROM: &str = "u_screen.c";
const CLANG_HEADER_FOLDER: &str = "-I";
/// Mesa's atomics for the Visual C++ compiler call intrinsics libclang does not declare there; they
/// sit in inline functions' bodies, which the values never hold.
const UNDECLARED_CALLS_ALLOWED: &str = "-Wno-error=implicit-function-declaration";

/// The feature that brings what the driver alone depends on.
const DRIVER_FEATURE: &str = "mesa";

/// Folders of the Mesa tree, each under both its source and its build folder (generated headers).
const INCLUDES: &[&str] = &[
    "include",
    "src",
    "src/gallium/include",
    "src/gallium/auxiliary",
    "src/util",
];

fn main() {
    println!("{CHECK_CFG}");
    println!("{RERUN_IF_ENV_CHANGED}{MESA_VARIABLE}");
    let Some(build) = env::var_os(MESA_VARIABLE).map(PathBuf::from) else {
        return;
    };
    // A build that names Mesa and leaves the driver out would hold, and test, nothing.
    assert!(
        build_rs::input::cargo_feature(DRIVER_FEATURE),
        "{MESA_VARIABLE} names Mesa's build: the driver is built with this crate's feature `{DRIVER_FEATURE}`"
    );
    println!("{RERUN_IF_CHANGED}{GALLIUM_HEADER}");
    let roots = [source_folder(&build), build.clone()];
    let folders: Vec<PathBuf> = INCLUDES
        .iter()
        .flat_map(|folder| roots.iter().map(move |root| root.join(folder)))
        .collect();
    let includes = folders
        .iter()
        .map(|folder| format!("{CLANG_HEADER_FOLDER}{}", folder.display()));
    let defines = mesa_defines(&build, DEFINES_FROM);
    let bindings = bindgen::Builder::default()
        .header(GALLIUM_HEADER)
        .clang_args(includes.chain(defines))
        .clang_arg(UNDECLARED_CALLS_ALLOWED)
        .allowlist_type(ALLOWED_TYPES)
        .allowlist_var(ALLOWED_CONSTANTS)
        .default_enum_style(bindgen::EnumVariation::Consts)
        .prepend_enum_name(false)
        .layout_tests(false)
        // Mesa's comments hold C examples, which rustdoc would run as Rust.
        .generate_comments(false)
        .generate()
        .expect("bindgen reads Mesa's Gallium headers");
    let text = bindings.to_string();
    let mut values = String::new();
    let mut lines = text.lines();
    while let Some(line) = lines.next() {
        let kept = line.starts_with(VALUE_LINE)
            || (line.starts_with(NUMBER_TYPE_LINE) && line.contains(C_NUMBER_TYPE));
        if !kept {
            continue;
        }
        // A long constant goes on over several lines, to its semicolon.
        values.push_str(line);
        let mut last = line;
        while !last.trim_end().ends_with(VALUE_END) {
            let Some(more) = lines.next() else { break };
            values.push(' ');
            values.push_str(more.trim());
            last = more;
        }
        values.push('\n');
    }
    std::fs::write(build_rs::input::out_dir().join(VALUES), values)
        .expect("the values are written");
    println!("{CFG}");
}
