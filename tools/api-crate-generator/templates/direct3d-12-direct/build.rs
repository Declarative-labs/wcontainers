//! Builds the direct crate's C test, only under the `c-caller` feature (every other build compiles no C): the descriptor
//! line's caller of the serving glue and stand-in system (tests/descriptors/descriptors.c). The archive is linked into the
//! test programs only. With STAND_INS_ASAN set, the C is built with AddressSanitizer too (clang, as the harness's
//! stand-ins are), to link with the Rust toolchain's AddressSanitizer runtime.

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    #[cfg(feature = "c-caller")]
    c_tests();
}

#[cfg(feature = "c-caller")]
fn c_tests() {
    let mut build = cc::Build::new();
    build
        .file("tests/descriptors/descriptors.c")
        .flag("-std=c11")
        .flag("-D_POSIX_C_SOURCE=200809L")
        .flag("-w")
        .opt_level(1)
        .cargo_metadata(false);
    if std::env::var_os("STAND_INS_ASAN").is_some() {
        // As the Direct3D 11 direct crate's C tests: no section per data item or function and no dead stripping of the
        // instrumented globals, which zig's clang otherwise now and then writes as a section symbol of no section.
        build
            .flag("-fsanitize=address")
            .flag("-fno-data-sections")
            .flag("-fno-function-sections")
            .flag("-fno-sanitize-address-globals-dead-stripping")
            .flag("-fno-omit-frame-pointer")
            .flag("-fno-sanitize=undefined");
    }
    build.compile("direct_descriptor_tests");
    let out = std::env::var("OUT_DIR").unwrap_or_default();
    println!("cargo:rustc-link-arg-tests={out}/libdirect_descriptor_tests.a");
    println!("cargo:rustc-link-arg-tests=-lpthread");
    // The archive comes after the libraries rustc names, so the C library and the compiler's runtime library are named
    // again after it: on aarch64 Linux the C needs `__stack_chk_guard` (glibc) and the outlined atomics (libgcc).
    println!("cargo:rustc-link-arg-tests=-lgcc");
    println!("cargo:rustc-link-arg-tests=-lc");
    println!("cargo:rerun-if-changed=tests/descriptors/descriptors.c");
    println!("cargo:rerun-if-env-changed=STAND_INS_ASAN");
    println!("cargo:rerun-if-env-changed=CC");
    println!("cargo:rerun-if-env-changed=CFLAGS");
}
