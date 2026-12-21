# wcontainers-volatile-bytes-pointer

`PointerBytes` is bytes at a pointer for a length that another party (a guest, a C caller, another thread or process)
may change at any moment. It implements `VolatileBytesMut`. Every copy (`read_at`, `write_at`, `copy_from`; `read` and
`write` are the interface's, from offset 0) copies exactly the bytes asked, goes through the C library's `memmove`, and
never forms a reference or a slice over the bytes. The range comes from the caller's `requires`: a release build makes no
run-time bounds check, and a debug build checks it with `debug_assert!` in `at` (the arithmetic of `fits`, proved by
Kani). Its `Config` is `PointerAndLength`, made only by the `unsafe fn PointerAndLength::new`, so the promise is made
once and `new` stays safe. It does NOT keep the memory alive, map it, or free it: the caller does.

## The unsafe items (5)

1. implementation.rs:232, `unsafe fn copy`: the one call to `memmove`, through a pointer read by a volatile load so the
   compiler cannot swap in its own copy. Rests on: the caller gives a readable source and a writable destination; the
   two may overlap.
2. implementation.rs:107, the copy out in `read_at`. Rests on: the caller's requirement that the buffer's bytes from the
   offset lie inside the view, checked only in a debug build.
3. implementation.rs:136, the copy in in `write_at`. Rests on the same requirement.
4. implementation.rs:155, the copy in `copy_from` from another view, which may be of the same bytes. Rests on: the
   caller's requirements that the length from each offset lies inside each view, checked only in a debug build.
5. implementation.rs:33, `unsafe fn PointerAndLength::new`: the promise. Rests on its caller: while the value and every
   view made from it live, the bytes are valid for reads and writes from any thread, never trap, and no one forms a
   reference or a slice over them.

## What is assumed, not proved

- `memmove` writes only the destination's bytes, and each byte it copies from a source that changes meanwhile is some
  value that byte held during the call. It may read or write a byte more than once. Where the source and the
  destination overlap, no byte it writes is read back as a source byte.
- The pointer is kept in an `AtomicPtr` only so the type is `Send` and `Sync` with no `unsafe impl`; the promise
  covers every thread.
- Every caller keeps the `requires` of the reads, writes and `copy_from`. The methods are safe Rust, so a caller that
  Verus does not check and that asks past the end makes a release build copy outside the view.
- The clauses of the bytes traits on the memory writer and who may write the bytes: the copies ignore the memory
  writer and add no log entry, and `attach_again`, `detach_into` and `replace_policy` do nothing at run time, so the log
  entries and the attachments they promise are assumed (crates/memory-write-logs/README.md, items 11 and 12).
- The ever-holds clauses of the reads, writes and `copy_from`: each byte had the value at one moment
  (crates/memory-write-logs/README.md, item 2).
- That its bytes are `Coherent`: every alias of them has the one ordinary cached memory type
  (crates/memory-write-logs/README.md, item 11).

## Running

- Tests: `cargo test -p wcontainers-volatile-bytes-pointer`
- Miri: `cargo +nightly miri test -p wcontainers-volatile-bytes-pointer`
- Kani (the range arithmetic of `fits` and `range`, proofs.rs): `cargo kani -p wcontainers-volatile-bytes-pointer`

## Open questions

- The constructor: this branch adds `StandaloneVolatileBytes` (`type Config; fn new(config: Self::Config) -> Self;`)
  to crates/volatile-bytes/interface.rs, following the `StandaloneClock` idiom.
