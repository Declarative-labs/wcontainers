//! The folders and files of a crate the generator writes, as it lays them out in the tree.

/// The folder of the written tree that holds the crates.
pub(crate) const CRATES_FOLDER: &str = "crates";
/// The folder of a crate's implementations.
pub(crate) const IMPLEMENTATIONS_FOLDER: &str = "implementation";
/// The folder of the implementation that calls the outside API through its C ABI.
pub(crate) const DIRECT_FOLDER: &str = "direct";
/// An implementation's source file, the root of its library.
pub(crate) const SOURCE_FILE: &str = "implementation.rs";
/// A crate's manifest file.
pub(crate) const MANIFEST_FILE: &str = "Cargo.toml";
/// The folder of an implementation that holds no body it serves: its tests.
pub(crate) const TESTS_FOLDER: &str = "tests";
/// An interface crate's source file, the root of its library.
pub(crate) const INTERFACE_FILE: &str = "interface.rs";
/// The extension of a Rust file.
pub(crate) const RUST_EXTENSION: &str = "rs";
/// The folder of the implementation that logs its calls, and of the one that answers them wrongly on purpose.
pub(crate) const RECORDER_FOLDER: &str = "recorder";
pub(crate) const HOSTILE_FOLDER: &str = "hostile";
