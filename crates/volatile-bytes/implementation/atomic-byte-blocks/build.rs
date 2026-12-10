//! Names the build settings of the crate's two search tools, so the workspace's check of unknown settings accepts them.
//!
//! `kani` is set by `cargo kani` for Kani's harnesses (proofs.rs), and `loom` for Loom's thread-order models (threads.rs).
fn main() {
    println!("cargo::rustc-check-cfg=cfg(kani)");
    println!("cargo::rustc-check-cfg=cfg(loom)");
}
