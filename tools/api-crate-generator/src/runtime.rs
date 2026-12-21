//! COM's bookkeeping, written once, which every generated `direct` crate stands on.
//!
//! The generator copies it into `component-object-model/implementation/direct`. Its text is in templates/ beside this
//! program.

use std::path::Path;

use crate::emit::HEADER;
use crate::tree::{DIRECT_FOLDER, IMPLEMENTATIONS_FOLDER, MANIFEST_FILE, SOURCE_FILE};

/// The files of the COM crate's `direct` implementation, by name.
const FILES: &[(&str, &str)] = &[
    (SOURCE_FILE, include_str!("../templates/component-object-model-direct/implementation.rs")),
    ("bounded.rs", include_str!("../templates/component-object-model-direct/bounded.rs")),
    ("bounded_tests.rs", include_str!("../templates/component-object-model-direct/bounded_tests.rs")),
    ("foreign.rs", include_str!("../templates/component-object-model-direct/foreign.rs")),
    ("key.rs", include_str!("../templates/component-object-model-direct/key.rs")),
    ("lent.rs", include_str!("../templates/component-object-model-direct/lent.rs")),
    ("lent_tests.rs", include_str!("../templates/component-object-model-direct/lent_tests.rs")),
    ("objects.rs", include_str!("../templates/component-object-model-direct/objects.rs")),
    ("objects_tests.rs", include_str!("../templates/component-object-model-direct/objects_tests.rs")),
    ("pointers.rs", include_str!("../templates/component-object-model-direct/pointers.rs")),
    ("pointers_tests.rs", include_str!("../templates/component-object-model-direct/pointers_tests.rs")),
    ("unknown.rs", include_str!("../templates/component-object-model-direct/unknown.rs")),
];

/// The manifest: a `direct` crate denies unsafe code and marks each use.
const MANIFEST: &str = r#"[package]
name = "wcontainers-component-object-model-direct"
description = "COM's bookkeeping under every generated direct crate: our objects as the C side holds them, and the C side's objects as we hold them."
version = "0.1.0"
edition = "2024"
publish = false

[lib]
path = "implementation.rs"

[features]
# A table of objects small enough for a test to fill: 12,288 objects instead of 16,773,120, and a quarantine of 1,024.
small-table = []
# Shadow memory of exactly the length lent, never rounded up to a size class: AddressSanitizer then reports a touch one
# byte past what the glue lends (the exact C tests turn it on).
exact-shadow = []

[dependencies]
wcontainers-component-object-model = { path = "../.." }
wcontainers-volatile-bytes = { path = "../../../volatile-bytes" }
wcontainers-volatile-bytes-pointer = { path = "../../../volatile-bytes/implementation/pointer" }
# The memory writer that reads and writes the pointer view's bytes, and its trait.
wcontainers-memory-write-logs = { path = "../../../memory-write-logs" }
wcontainers-memory-write-logs-atomic-invariant = { path = "../../../memory-write-logs/implementation/atomic-invariant" }
# The proof-only value a pointer view of memory is made with (its contents, known only to proofs).
vstd = { version = "=0.0.0-2026-11-22-0344", default-features = false, features = ["alloc"] }
# The C library's memcpy, which the copy out of C's read-only bytes calls, as the owner's pointer crate does.
libc = { version = "0.2.191", default-features = false }

# A C boundary: its own table only so that unsafe code is denied, not forbidden, each use marked with its reason;
# every other line is the workspace's ([workspace.lints] of the root manifest).
[lints.rust]
unsafe_code = "deny"
unsafe_op_in_unsafe_fn = "deny"

[lints.clippy]
type_complexity = "allow"
"#;

/// Writes the COM crate's `direct` implementation under `crate_folder`.
pub fn write(crate_folder: &Path) -> Result<(), String> {
    let folder = crate_folder.join(IMPLEMENTATIONS_FOLDER).join(DIRECT_FOLDER);
    std::fs::create_dir_all(&folder).map_err(|error| format!("{}: {error}", folder.display()))?;
    for (name, text) in FILES {
        let written = format!("//! {HEADER}\n//!\n{text}");
        std::fs::write(folder.join(name), written).map_err(|error| format!("{name}: {error}"))?;
    }
    std::fs::write(folder.join(MANIFEST_FILE), MANIFEST).map_err(|error| error.to_string())
}
