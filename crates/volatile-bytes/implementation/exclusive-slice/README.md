# wcontainers-volatile-bytes-exclusive-slice

`ExclusiveSlice` is a slice of bytes that one party has alone (`&mut [u8]`), as volatile bytes, so that a byte source
or a byte sink reaches it in place. It implements `VolatileBytes` and `VolatileBytesMut`; it is not shared, so it
does not implement `SharedVolatileBytesMut`. Every copy is the standard library's `copy_from_slice` on the slice, so
an offset or a length past the end panics; the caller's `requires` keeps them inside. A test writes
`ExclusiveSlice::new(&mut buffer[..])`.

## The unsafe items (0)

None: the borrow is exclusive, so plain slice copies are enough.

## What is assumed, not proved

- The two implementation blocks are marked `#[verifier::external]`: Verus does not check them against the trait's
  clauses (crates/memory-write-logs/README.md, item 11).
- `spec_view_target` is `arbitrary()`: the slice is of no allocation, so nothing is said of which memory it is.
- The clauses of the bytes traits on the memory writer: the copies ignore it and add no log
  entry, so the log entries the reads and writes promise are assumed.
- The ever-holds clauses of the reads and writes: each byte had the value at one moment
  (crates/memory-write-logs/README.md, item 2).
- The proof types it names are the ones of `wcontainers-memory-write-logs-atomic-invariant` (crates/memory-write-logs/README.md, "What is trusted").

## Running

- Tests: `cargo test -p wcontainers-volatile-bytes-exclusive-slice`
