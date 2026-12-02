//! Builds the direct crate's C tests, only under the `c-caller` feature (the suite's job turns it on; every other build
//! compiles no C): the generated hostile C caller (tests/c_caller/caller.c) and, for a whole API, the exactly sized
//! caller and stand-in system (tests/exact/exact.c). The archive is linked into the test programs only. With
//! STAND_INS_ASAN set, the C is built with AddressSanitizer too (clang, as the harness's stand-ins are), to link with
//! the Rust toolchain's AddressSanitizer runtime.

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    #[cfg(feature = "c-caller")]
    c_tests();
}

#[cfg(feature = "c-caller")]
fn c_tests() {
    let mut build = cc::Build::new();
    build
        .file("tests/c_caller/caller.c")
        .flag("-std=c11")
        .flag("-D_POSIX_C_SOURCE=200809L")
        .flag("-w")
        .opt_level(1)
        .cargo_metadata(false);
    if std::path::Path::new("tests/exact/exact.c").exists() {
        build.file("tests/exact/exact.c");
        println!("cargo:rerun-if-changed=tests/exact/exact.c");
    }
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
    build.compile("direct_c_tests");
    let out = std::env::var("OUT_DIR").unwrap_or_default();
    println!("cargo:rustc-link-arg-tests={out}/libdirect_c_tests.a");
    println!("cargo:rustc-link-arg-tests=-lpthread");
    // The archive comes after the libraries rustc names, so the C library and the compiler's runtime library are named
    // again after it: on aarch64 Linux the C needs `__stack_chk_guard` (glibc) and the outlined atomics (libgcc).
    println!("cargo:rustc-link-arg-tests=-lgcc");
    println!("cargo:rustc-link-arg-tests=-lc");
    println!("cargo:rerun-if-changed=tests/c_caller/caller.c");
    println!("cargo:rerun-if-env-changed=STAND_INS_ASAN");
    println!("cargo:rerun-if-env-changed=CC");
    println!("cargo:rerun-if-env-changed=CFLAGS");
}
