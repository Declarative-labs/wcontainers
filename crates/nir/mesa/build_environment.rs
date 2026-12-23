//! What the build scripts of the crates built on Mesa share: names in the environment cargo gives them, and
//! the directives they answer with.

/// The build's output directory.
pub const OUT_DIR: &str = "OUT_DIR";

/// Runs the build script again when the environment variable named after it changes (and only then, with
/// the script's own code).
pub const RERUN_IF_ENV_CHANGED: &str = "cargo::rerun-if-env-changed=";

/// Runs the build script again when the file or directory after it changes.
pub const RERUN_IF_CHANGED: &str = "cargo::rerun-if-changed=";

/// Gives the linker the option after it, for every target of the package.
pub const LINK_ARG: &str = "cargo::rustc-link-arg=";
