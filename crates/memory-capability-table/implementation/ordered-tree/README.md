# wcontainers-memory-capability-table-ordered-tree

`OrderedShardTree<MemoryView>` holds a task's shards in an AVL tree ordered by start address. It implements
`CapabilityTable`, `GuestMemoryAccess` and `MemoryCapabilityTable` once, for every `MemoryView: SharedVolatileBytes`.
`lookup` and `borrow_for_read` walk one path from the root; `borrow_for_write` walks it twice (once to check, once to
narrow). The lend types are written as in the list table: `ReadOnlyShardBytes`, a shared reference to the held view with an
offset and a length, and `WritableShardBytes`, a view made by `narrow` that lives no longer than the table's mutable
borrow.

## Why not the standard library's `BTreeMap`

vstd 0.0.0-2026-11-22 specifies `BTreeMap::get`, `insert`, `remove`, `get_mut` and the mutable cursors, but not `range`
or the shared cursors. The lookup needs the greatest start at or below an address through `&self`, and Verus refuses
`range` ("`alloc::collections::btree::map::impl&%20::range` is not supported"). The mutable cursors need `&mut self`,
which `lookup` and `borrow_for_read` do not have. So this crate is the smallest verified balanced tree instead.

## What is proven

Strict Verus (`--no-cheating`; no `assume`, `admit`, `external_body`, `external` or `uninterp` in this crate):

- Every method meets its clauses in `crates/capability-table/interface.rs` and `crates/memory-capability-table/interface.rs`,
  including `lemma_shards_are_disjoint` and `lemma_reached_shards_are_held`.
- Both lend types meet the clauses of `VolatileBytes` (and `VolatileBytesMut` for the write lend).
- The tree's invariant: keys are ordered, every node stores its height and its two subtrees differ in height by at most
  one, no two shards overlap, and each shard ends at or before the last address. Insertion, removal and the rotations
  keep it.

## What is assumed, not proved

- The `MemoryView` meets the clauses of `VolatileBytes`, `VolatileBytesMut` and `SharedVolatileBytes`; above all, that
  `narrow` returns a view of exactly the asked bytes and, for all of them, the same view.
- vstd's specifications of `Box`, `Option` (`take`, `unwrap`), slices' `split_at_mut` and `core::mem::swap`, and the
  soundness of Verus and Z3.
- That a path is short: the proof shows the balance, not the classical bound it gives (an AVL tree of n nodes is at most
  about 1.44 log2(n) high).

## Behavior the clauses leave open

- `create` and the two duplicates refuse a shard that would overlap a held one (`MemoryError::Overlap`) or end past the
  last address (`MemoryError::OutOfMemory`). So `split` never makes a second start that wraps.
- Heights are stored in a `u8`, so a tree 255 high refuses another shard with `MemoryError::OutOfMemory`; a balanced
  tree that high holds more nodes than any memory does.
- Nothing on the access path allocates or takes a lock; the write lend calls `narrow` once.

## Running

- Verus: `cargo verus focus --package wcontainers-memory-capability-table-ordered-tree` plus the packages it depends on,
  with `-- --no-cheating -Aduplicate_features`.
- No tests: what this crate does is proven. What the proof assumes of a `MemoryView` is tested by that view's crate
  through the volatile-bytes conformance suite.

## Open questions

- `new` builds an empty table outside any interface; `KernelCore::create_task` needs one, and no interface states it.
- The lend types are written twice, here and in the list table, because an implementation crate exports nothing else.
