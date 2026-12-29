//! Builds the direct crate's C tests, only under the `c-caller` feature.
//!
//! The suite's job turns it on, and every other build compiles no C. Each archive is linked into the test programs only. With
//! STAND_INS_ASAN set, the C is built with AddressSanitizer too (clang), to link with the Rust toolchain's runtime.
//!
//! - The C callers and stand-in systems the crate has (`CALLERS`), as one archive.
//! - The C between the two glues (tests/documented), against the Windows headers MinGW-w64 has, as zig carries them: under
//!   the GNU Lesser General Public License, version 2.1 or later, of which the test's object uses the data structure
//!   layouts and names alone (its section 5), and of which nothing is copied here. They are looked in last, and the
//!   headers of Windows's own C library that they include are left empty: tests/documented/windows_types.h of the COM
//!   crate stands for those.

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    #[cfg(feature = "c-caller")]
    c_tests();
}

/// The C callers and stand-in systems a direct crate may have.
#[cfg(feature = "c-caller")]
const CALLERS: [&str; 3] = [
    "tests/c_caller/caller.c",
    "tests/exact/exact.c",
    "tests/descriptors/descriptors.c",
];

/// The C between the glues, that which compares the types of functions, and the folder of what both include beside the generated text.
#[cfg(feature = "c-caller")]
const DOCUMENTED: [&str; 2] = [
    "tests/documented/documented.c",
    "tests/documented/signatures.c",
];
#[cfg(feature = "c-caller")]
const DOCUMENTED_INCLUDES: &str =
    "../../../component-object-model/implementation/direct/tests/documented";
/// The headers alone, whose text the test reads (`HEADERS_TEXT`, in the folder of what is built).
#[cfg(feature = "c-caller")]
const DECLARED: &str =
    "../../../component-object-model/implementation/direct/tests/documented/declared.c";
#[cfg(feature = "c-caller")]
const HEADERS_TEXT: &str = "headers.txt";
/// How the text keeps the line of each constant, and leaves out where each line is from.
#[cfg(feature = "c-caller")]
const AS_TEXT: [&str; 2] = ["-dD", "-P"];

/// The headers the Windows headers include that none of the names used here are in.
#[cfg(feature = "c-caller")]
const LEFT_EMPTY: [&str; 7] = [
    "oaidl.h",
    "ocidl.h",
    "d3d10_1.h",
    "d3d10misc.h",
    "d3d10shader.h",
    "d3d10effect.h",
    "d3d10_1shader.h",
];

/// Returns a build of C of the tests: with AddressSanitizer where it is asked for.
#[cfg(feature = "c-caller")]
fn build() -> cc::Build {
    let mut build = cc::Build::new();
    build.flag("-w").opt_level(1).cargo_metadata(false);
    if std::env::var_os("STAND_INS_ASAN").is_some() {
        // No section per data item or function, and no dead stripping of the instrumented globals: with cc's defaults,
        // zig 0.16.0's clang now and then writes an object holding a section symbol of no section, which no linker takes
        // (13 of 24 compiles of the C caller); with the data sections and dead stripping off, none (0 of 24), until the C
        // caller of the descriptor line, whose object named four such symbols at every compile with function sections on
        // and none with them off. Globals are instrumented either way.
        build
            .flag("-fsanitize=address")
            .flag("-fno-data-sections")
            .flag("-fno-function-sections")
            .flag("-fno-sanitize-address-globals-dead-stripping")
            .flag("-fno-omit-frame-pointer")
            .flag("-fno-sanitize=undefined");
    }
    build
}

/// Returns the folder of zig's Windows headers, as `zig env` tells its library's.
#[cfg(feature = "c-caller")]
fn windows_headers() -> Option<std::path::PathBuf> {
    let told = std::process::Command::new("zig").arg("env").output().ok()?;
    let text = String::from_utf8(told.stdout).ok()?;
    let line = text.lines().find(|line| line.contains("lib_dir"))?;
    let folder = line.split('"').rev().nth(1)?;
    let headers = std::path::Path::new(folder).join("libc/include/any-windows-any");
    headers.join("d3d11.h").exists().then_some(headers)
}

#[cfg(feature = "c-caller")]
fn c_tests() {
    let out = std::env::var("OUT_DIR").unwrap_or_default();
    let mut archives = Vec::new();
    let callers: Vec<&str> = CALLERS
        .into_iter()
        .filter(|file| std::path::Path::new(file).exists())
        .collect();
    if !callers.is_empty() {
        build()
            .files(&callers)
            .flag("-std=c11")
            .flag("-D_POSIX_C_SOURCE=200809L")
            .compile("direct_c_tests");
        archives.push("direct_c_tests");
    }
    let Some(headers) = windows_headers() else {
        println!("cargo::error=the Windows headers of zig are needed: run inside `nix develop`");
        return;
    };
    let empty = std::path::Path::new(&out).join("left_empty");
    let written = std::fs::create_dir_all(&empty).and_then(|()| {
        LEFT_EMPTY
            .iter()
            .try_for_each(|name| std::fs::write(empty.join(name), ""))
    });
    if let Err(error) = written {
        println!("cargo::error={}: {error}", empty.display());
        return;
    }
    let against_the_headers = || {
        let mut build = build();
        build
            .flag("-std=gnu11")
            .include(DOCUMENTED_INCLUDES)
            .include(&empty)
            .flag("-idirafter")
            .flag(&headers);
        build
    };
    let text = against_the_headers()
        .flags(AS_TEXT)
        .file(DECLARED)
        .try_expand()
        .map_err(|error| error.to_string());
    let kept = text.and_then(|text| {
        std::fs::write(std::path::Path::new(&out).join(HEADERS_TEXT), text)
            .map_err(|error| error.to_string())
    });
    if let Err(error) = kept {
        println!("cargo::error={DECLARED}: {error}");
        return;
    }
    against_the_headers()
        .files(DOCUMENTED)
        .compile("direct_documented_tests");
    archives.push("direct_documented_tests");
    for archive in archives {
        println!("cargo:rustc-link-arg-tests={out}/lib{archive}.a");
    }
    println!("cargo:rustc-link-arg-tests=-lpthread");
    // The archives come after the libraries rustc names, so the C library and the compiler's runtime library are named
    // again after them: on aarch64 Linux the C needs `__stack_chk_guard` (glibc) and the outlined atomics (libgcc).
    println!("cargo:rustc-link-arg-tests=-lgcc");
    println!("cargo:rustc-link-arg-tests=-lc");
    for file in callers
        .into_iter()
        .chain(DOCUMENTED)
        .chain([DOCUMENTED_INCLUDES])
    {
        println!("cargo:rerun-if-changed={file}");
    }
    println!("cargo:rerun-if-env-changed=STAND_INS_ASAN");
    println!("cargo:rerun-if-env-changed=CC");
    println!("cargo:rerun-if-env-changed=CFLAGS");
}
