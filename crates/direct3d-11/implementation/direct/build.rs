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
        build
            .flag("-fsanitize=address")
            .flag("-fno-omit-frame-pointer")
            .flag("-fno-sanitize=undefined");
        // Each instrumented global sits in a COMDAT group of its own with its AddressSanitizer record; the linker's
        // section collection (ld.bfd, binutils 2.46) drops some such sections another still names (caller.o's case
        // lists), leaving references to no symbol. The test programs link with no section collection.
        println!("cargo:rustc-link-arg-tests=-Wl,--no-gc-sections");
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
