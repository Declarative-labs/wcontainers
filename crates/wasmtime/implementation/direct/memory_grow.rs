//! What `memory.grow` gives, as the WebAssembly specification states it, for the tests that grow a memory.

/// What `memory.grow` gives when the memory cannot grow: -1.
///
/// <https://webassembly.github.io/spec/core/exec/instructions.html#xref-syntax-instructions-syntax-instr-memory-mathsf-memory-grow>
pub(crate) const GROW_FAILED: u64 = u64::MAX;
