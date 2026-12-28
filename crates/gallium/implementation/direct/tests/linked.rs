// Written by tools/api-crate-generator from Mesa 26.3.1's Gallium headers and the plan in src/gallium.rs. Do not edit.
//! The direct crate serves a screen in a build without the `hostile` feature too: serve.c, which fills pointers with
//! Mesa's own functions (Gallium's auxiliary library), links into a program that is not the crate's hostile test.
//! Built against the pinned Mesa only.

/// The address of the screen served, which lives as long as the process: without the hostile caller nothing of Rust's destroys it.
#[cfg(mesa)]
static SCREEN: std::sync::OnceLock<usize> = std::sync::OnceLock::new();

/// `serve` answers the address of the screen C made (None only where C could not allocate it, which nothing here refuses).
#[cfg(mesa)]
#[test]
fn serves_a_screen_without_the_hostile_caller() {
    let served = wcontainers_gallium_direct::serve::serve(wcontainers_gallium_recording::Recording::new());
    assert!(served.is_some_and(|address| SCREEN.set(address).is_ok() && address != 0), "a screen is served: {served:?}");
}
