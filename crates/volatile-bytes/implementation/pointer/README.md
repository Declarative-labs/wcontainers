# wcontainers-volatile-bytes-pointer

`PointerBytes` is bytes at a pointer for a length that another party (a guest, a C caller, another thread or process)
may change at any moment. It implements `VolatileBytesMut` and `SharedVolatileBytesMut`, checked by Verus against their
contracts and the memory write logs. Every copy (`read_at`, `write_at`, `copy_from`) copies exactly the bytes asked,
goes through the C library's `memmove`, and never forms a reference or a slice over the bytes; the range comes from the
caller's `requires`, with no run-time check. The pointer and length come in a `PointerAndLength`, made only by the
`unsafe fn PointerAndLength::new`, so the promise is made once and `PointerBytes::new` stays safe. It does NOT keep the
memory alive, map it, or free it: the caller does.

## The unsafe items (2)

1. implementation.rs:66, `unsafe fn PointerAndLength::new`: the promise. Rests on its caller: while the value and every
   view made from it live, the bytes are valid for reads and writes from any thread, never trap, have no reference or
   slice over them and are ordinary cached memory; they hold the given contents when `PointerBytes::new` makes them an
   allocation; every party that reaches them is a memory writer of it, with a fraction of the ownership of its access
   turn and as its writer policy allows; and no other allocation covers them.
2. implementation.rs:389, in `copy`, the one call to `memmove`, through a pointer read by a volatile load so the
   compiler cannot swap in its own copy. Rests on: the requirements put each end inside a buffer of this program or
   inside a view; the two may overlap.

## What is assumed, not proved

- `copy` is the one `#[verifier::external_body]` function, so the crate fails a check with `--no-cheating`. Its seven
  `TRUSTED` comments: four on what `memmove` stores and returns, also when the two ends are the same bytes and it does
  nothing, and three on the chip: which value is returned for a byte of an allocation, and that it meets the two
  requirements of `MemoryWriter::observe_read`.

## Running

- Tests: `cargo test -p wcontainers-volatile-bytes-pointer`
- Proofs: `cargo verus focus -p wcontainers-volatile-bytes-pointer`
