# wcontainers-memory-capability-table-list

`SortedShardList<MemoryView>` holds a task's shards as a `Vec` of `(start, shard)` pairs sorted by start. It implements
`CapabilityTable`, `GuestMemoryAccess` and `MemoryCapabilityTable` once, for every `MemoryView: SharedVolatileBytes`.
Every call scans the list, so the work grows with the number of shards: it is the simplest correct table, the
reference other tables are compared with. `borrow_for_read` lends `ReadOnlyShardBytes`, a shared reference to the held
view with an offset and a length. `borrow_for_write` lends `WritableShardBytes`, a view made by `narrow` that lives no
longer than the table's mutable borrow.

## What is proven

Strict Verus (`--no-cheating`; no `assume`, `admit`, `external_body`, `external` or `uninterp` in this crate):

- Every method meets its clauses in `crates/capability-table/interface.rs` and `crates/memory-capability-table/interface.rs`,
  including `lemma_shards_are_disjoint` and `lemma_reached_shards_are_held`.
- Both lend types meet the clauses of `VolatileBytes` (and `VolatileBytesMut` for the write lend): each is a view of exactly
  the lent bytes of the held shard, and every value read or written is one the shard's own view vouches for.
- The list's invariant: starts strictly increase, no two shards overlap, and each shard ends at or before the last
  address.

## What is assumed, not proved

- The `MemoryView` meets the clauses of `VolatileBytes`, `VolatileBytesMut` and `SharedVolatileBytes`; above all, that
  `narrow` returns a view of exactly the asked bytes and, for all of them, the same view.
- vstd's specifications of `Vec` (`len`, indexing, `insert`, `remove`, `set`, mutable indexing), of slices'
  `split_at_mut`, of `Option` and of `core::mem::swap`, and the soundness of Verus and Z3.

## Behavior the clauses leave open

- `create` and the two duplicates refuse a shard that would overlap a held one (`MemoryError::Overlap`) or end past the
  last address (`MemoryError::OutOfMemory`). So `split` never makes a second start that wraps.
- The write lend calls `narrow` once; nothing else on the access path allocates or takes a lock.

## Running

- Verus: `cargo verus focus --package wcontainers-memory-capability-table-list` plus the packages it depends on, with
  `-- --no-cheating -Aduplicate_features`.
- No tests: what this crate does is proven. What the proof assumes of a `MemoryView` is tested by that view's crate
  through the volatile-bytes conformance suite.

## Open questions

- `new` builds an empty table outside any interface; `KernelCore::create_task` needs one, and no interface states it.
