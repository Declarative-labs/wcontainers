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
