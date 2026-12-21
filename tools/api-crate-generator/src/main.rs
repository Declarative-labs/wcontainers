//! Writes an outside API's crate from the API's own description.
//!
//!   api-crate-generator generate <Windows.Win32.winmd> <api> <output folder>
//!   api-crate-generator layout-check <Windows.Win32.winmd> <api> <output.c> [C type left out]...
//!   api-crate-generator once-check <Windows.Win32.winmd> <folder holding crates/>
//!
//! and, from C headers and Khronos's registries, `c-header`, `gallium-plan`, `gallium`, `gallium-layouts`,
//! `gallium-census`, `mesa-compiler` and `khronos`.

mod api;
mod complete;
mod cheader;
mod mesacompiler;
mod emit;
mod gallium;
mod gallium_glue;
mod gallium_interface;
mod gallium_layouts;
mod gallium_recording;
mod gallium_serve;
mod gallium_values;
mod khronos;
mod layout;
mod mapping;
mod metadata;
mod names;
#[cfg(test)]
mod own_process;
mod runtime;
mod rust_types;
mod tree;
mod trust;
mod undo;
mod visibility;

use std::process::ExitCode;

use windows_metadata::reader::TypeIndex;

use cheader::NAME_LIST_SEPARATOR;

/// The command that prints a C header's census.
const C_HEADER: &str = "c-header";
/// The command that checks Gallium's planned trait layer.
const GALLIUM_PLAN: &str = "gallium-plan";
/// The command that writes Gallium's driver interface.
const GALLIUM: &str = "gallium";
/// The command that compares clang's record layouts with the glue test's field rows.
const GALLIUM_LAYOUTS: &str = "gallium-layouts";
/// The command that prints the census of Gallium's headers.
const GALLIUM_CENSUS: &str = "gallium-census";
/// The command that writes the Mesa compiler's crates.
const MESA_COMPILER: &str = "mesa-compiler";
/// The command that writes the OpenGL ES and EGL crates.
const KHRONOS: &str = "khronos";
/// The command that writes the C layout assertions of an API.
const LAYOUT_CHECK: &str = "layout-check";
/// The command that checks crates written earlier for the once-per-value rule.
const ONCE_CHECK: &str = "once-check";
/// The command that writes an API's crates.
const GENERATE: &str = "generate";

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let Some((command, rest)) = arguments.split_first() else {
        eprintln!("usage: api-crate-generator generate|layout-check|once-check <Windows.Win32.winmd> ...");
        return ExitCode::FAILURE;
    };
    // A C header's census and its default-deny classification (AC11's bridge, AC8's Gallium headers).
    if command == C_HEADER {
        let texts: Result<Vec<String>, String> = rest.iter().map(|path| std::fs::read_to_string(path).map_err(|error| format!("{path}: {error}"))).collect();
        return match texts {
            Ok(texts) => {
                print!("{}", cheader::census(&cheader::read(&texts)));
                ExitCode::SUCCESS
            }
            Err(error) => {
                eprintln!("api-crate-generator: {error}");
                ExitCode::FAILURE
            }
        };
    }
    // Gallium's trait layer, planned (AC8): the pointers in scope, each with its roles over the kinds, checked.
    if let (GALLIUM_PLAN, [in_scope, headers @ ..]) = (command.as_str(), rest) {
        let texts: Result<Vec<String>, String> = std::iter::once(in_scope).chain(headers).map(|path| std::fs::read_to_string(path).map_err(|error| format!("{path}: {error}"))).collect();
        return match texts.and_then(|texts| gallium::check(gallium::PLAN, &texts[0], &cheader::read(&texts[1..]))) {
            Ok(report) => {
                print!("{report}");
                ExitCode::SUCCESS
            }
            Err(error) => {
                eprintln!("api-crate-generator: {error}");
                ExitCode::FAILURE
            }
        };
    }
    // Gallium's driver interface (AC8): the function pointers of p_screen.h and p_context.h.
    if let (GALLIUM, [in_scope, headers @ .., out]) = (command.as_str(), rest) {
        let texts: Result<Vec<String>, String> = std::iter::once(in_scope).chain(headers).map(|path| std::fs::read_to_string(path).map_err(|error| format!("{path}: {error}"))).collect();
        return match texts.and_then(|texts| gallium_interface::generate(&texts[0], &texts[1..], std::path::Path::new(out))) {
            Ok(report) => {
                print!("{report}");
                ExitCode::SUCCESS
            }
            Err(error) => {
                eprintln!("api-crate-generator: {error}");
                ExitCode::FAILURE
            }
        };
    }
    // The independent count: clang's record layouts of Mesa's headers against the glue test's field rows.
    if let (GALLIUM_LAYOUTS, [dump, printed]) = (command.as_str(), rest) {
        let texts: Result<Vec<String>, String> = [dump, printed].iter().map(|path| std::fs::read_to_string(path).map_err(|error| format!("{path}: {error}"))).collect();
        return match texts.map(|texts| gallium_layouts::compare(&texts[0], &texts[1])) {
            Ok(Ok(report)) => {
                print!("{report}");
                ExitCode::SUCCESS
            }
            Ok(Err(report)) => {
                print!("{report}");
                ExitCode::FAILURE
            }
            Err(error) => {
                eprintln!("api-crate-generator: {error}");
                ExitCode::FAILURE
            }
        };
    }
    if command == GALLIUM_CENSUS {
        let texts: Result<Vec<String>, String> = rest.iter().map(|path| std::fs::read_to_string(path).map_err(|error| format!("{path}: {error}"))).collect();
        return match texts {
            Ok(texts) => {
                print!("{}", cheader::gallium_census(&cheader::read(&texts)));
                ExitCode::SUCCESS
            }
            Err(error) => {
                eprintln!("api-crate-generator: {error}");
                ExitCode::FAILURE
            }
        };
    }
    // The Mesa compiler's crates from the bridge's headers.
    if let (MESA_COMPILER, [flat, bridge, out]) = (command.as_str(), rest) {
        let texts: Result<Vec<String>, String> = [flat, bridge].iter().map(|path| std::fs::read_to_string(path).map_err(|error| format!("{path}: {error}"))).collect();
        return match texts.and_then(|texts| mesacompiler::generate(&texts, std::path::Path::new(out))) {
            Ok(report) => {
                print!("{report}");
                ExitCode::SUCCESS
            }
            Err(error) => {
                eprintln!("api-crate-generator: {error}");
                ExitCode::FAILURE
            }
        };
    }
    // Khronos's registries, not Microsoft's metadata.
    if let (KHRONOS, [gl, egl, angle, out]) = (command.as_str(), rest) {
        return match khronos::generate(gl, egl, angle, std::path::Path::new(out)) {
            Ok(report) => {
                println!("{report}");
                ExitCode::SUCCESS
            }
            Err(error) => {
                eprintln!("api-crate-generator: {error}");
                ExitCode::FAILURE
            }
        };
    }
    let Some((winmd, rest)) = rest.split_first() else {
        eprintln!("usage: api-crate-generator {command} <Windows.Win32.winmd> ...");
        return ExitCode::FAILURE;
    };
    let Some(index) = TypeIndex::read(winmd) else {
        eprintln!("api-crate-generator: cannot read {winmd}");
        return ExitCode::FAILURE;
    };
    match (command.as_str(), rest) {
        (LAYOUT_CHECK, [name, out, left_out @ ..]) => {
            let Some(api) = api::by_name(name) else {
                eprintln!("api-crate-generator: no API named {name}");
                return ExitCode::FAILURE;
            };
            match layout::write_check(&index, api, std::path::Path::new(out), left_out) {
                Ok(count) => {
                    println!("LAYOUT CHECK: {count} assertions written to {out}");
                    ExitCode::SUCCESS
                }
                Err(error) => {
                    eprintln!("api-crate-generator: {error}");
                    ExitCode::FAILURE
                }
            }
        }
        // The check that every safe trait of the other party is asked once per value, on crates written earlier.
        (ONCE_CHECK, [out]) => match trust::check(std::path::Path::new(out), None) {
            Ok(report) => {
                println!("{report}");
                ExitCode::SUCCESS
            }
            Err(failure) => {
                println!("{failure}");
                ExitCode::FAILURE
            }
        },
        (GENERATE, [name, out]) => {
            let Some(api) = api::by_name(name) else {
                eprintln!("api-crate-generator: no API named {name}; known: {}", api::names().join(NAME_LIST_SEPARATOR));
                return ExitCode::FAILURE;
            };
            match emit::generate(&index, api, std::path::Path::new(out), api::writes_glue(name)) {
                Ok(report) => {
                    println!("{report}");
                    ExitCode::SUCCESS
                }
                Err(error) => {
                    eprintln!("api-crate-generator: {error}");
                    ExitCode::FAILURE
                }
            }
        }
        _ => {
            eprintln!("usage: api-crate-generator generate|layout-check|once-check <Windows.Win32.winmd> ...");
            ExitCode::FAILURE
        }
    }
}
