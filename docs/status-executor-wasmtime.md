# Executor track, X2: the WebAssembly executor on the owner's interfaces

Branch `executor-wasmtime`, cut from `origin/executor-restart` 9aaaf77a3 (2026-11-26). His main `ac696ea19` was already in
it ("already up to date", MEASURED `git merge-base --is-ancestor`); `origin/executor-restart` dd61eb7c merged in
(`ee26ae9f`, no conflict). Every file of his interface folders (`crates/*/interface.rs` and the data files beside it) is
byte-identical to his main (MEASURED: `git diff --stat owner/main HEAD` over those paths is empty). Brief:
`orchestrator/restart-2026-11-25/brief-executor.md`, X2. Scratch: `wcontainers-scratch/executor-wasmtime/`.

Marks: MEASURED (run on a rented machine, the command given), READ (read in a file), INFERRED (not run).

## X2, 2026-12-10, run 79: every field of every compound equality planted; the size after a growth proven (newest)

His main is still `12a735520`, already merged (MEASURED, fetched at the start, before each commit and at the end);
117 owner files, 0 differ. No executor milestone started: X3 and X4 wait on scheduling.

Check 78's blocking item: the `asked` match in `HostMemories::new_memory` compares a whole `MemoryType`, and the only
test that told two types apart used types that differ in the maximum alone, so the check's plant Y02 (compare by the
maximum only) survived. Run 78 said plants K07 and K08 hold that match: that was wrong; they hold it only for the
maximum. `MemoryType`'s `==` compares wasmtime-environ's `Memory`: index type (64-bit), minimum, maximum, shared, page
size (READ: wasmtime-environ 50.0.1 `types.rs`, derived `PartialEq`). Now:
- `memory_of_another_type_leaves_the_host_memory_to_the_one_asked_for` has one row per field, each a type that differs
  from the asked one in that field alone; each row must make its own memory (capacity one page, not the host memory's
  two) and leave the host memory in the slot.
- Sibling: the module cache in `HostMemories::module` compares the same type. `module_of_one_memory_defines_a_memory_of_its_type`
  asks for the module of the asked type and of each of the five, and checks each module defines exactly that type and
  six modules are kept. The module now encodes `shared` from the type (it wrote `false` for every type, so two types
  that differ only in `shared` got the same module and that field of the cache's comparison constrained nothing).
- Siblings in the executor glue, one plant per field: the translation key (hash, start, look-ahead), the exact slot's
  key (address, instruction word), the run of placed pages one mapping covers (place, file, offset) and the test for a
  page shown from its own file (file, offset).
  - New tests: `code_translated_from_each_start_has_the_pieces_of_that_start` (engine.rs; the translator's `LookAhead`
    contract: one piece at the start when bounded, a piece for every instruction reached at none),
    `the_same_load_retried_at_two_addresses_carries_on_after_each`, `a_load_written_over_a_retried_load_retries_as_itself`,
    `pages_mapped_together_from_two_spaces_show_each_its_own`, `a_page_mapped_back_at_another_address_unmaps_to_its_own`
    (space_changes.rs).
  - Before them (MEASURED at `4f035177c`, jobs `xw79-bd`, `xw79-bg`): 8 of the 11 type plants survived (only maximum
    in the match; maximum and 64-bit in the cache were caught), and X01, X02, R02 and O02 of the glue survived.
- Pure reductions (ruling 1), made without asking: the translation key's `length` is gone, since the BLAKE3 hash of the
  bytes already differs for bytes of another length (its plant T04 survived, MEASURED); `thread_for`'s pointer
  comparison is gone, as it was true of every store found once the stores of spaces gone are dropped.

The size after a growth (item 3): `memory_growth` now takes the memory's size and returns it with the growth:
`InPlace { size }` or `Moved { capacity, copied, size }`, proven in strict mode that the size after is the size asked,
and that a move copies the memory's own bytes and never more than the new size (`copied <= new_size`, and `copied ==
size` when the size is not more). `OwnMemory::grow_to` sets its size from that value and passes `copied` to the move.

Check 78's other items: F02 is again equivalent (BorrowedFd rules out EBADF); PR07 stays caught only by a fault (no
assert can come first); X07's assert is at `reservation_run.rs:230` (run 78 said 231); the three stale copies of
`fresh.sh` under `evidence/run73/logs/*/.pl/` that named his linter checkout are deleted (records only; no script under
`evidence/` or `scripts/` names either of his checkouts, READ: grep).

cargo-mutants over the glue files this run changed found survivors in code that was there before, now tested:
- engine.rs: the count of a translation's pieces (0 or 1 in its place) and the bound on kept translations (`<<` to
  `>>`, `>=` to `<`). New: `pieces_of_two_loads_each_get_a_slot_of_their_own` (each piece of two loads its own slot)
  and `a_translation_is_kept_while_others_are_made` (the same code from the same start gives the same translation
  after another is made; that other has its own pieces).
- implementation.rs: the drop of stores of spaces gone (`> 0` to `== 0`, `< 0`, `>= 0`) and `forget`. New:
  `a_store_is_kept_for_each_live_space_and_dropped_after_it`.
- Also new, it kills no plant of its own: `a_loop_calling_a_function_of_another_load_runs_each_instruction_as_written`.

Results (MEASURED; fresh clones from GitHub; evidence in `evidence/run79/`):
- Bar at the tip `8bf8cdf02` (`xw79-bar7`): META, VERUSFMT, TRUST_MARKERS, VERIFY (normal, strict: 12 verified, 0
  errors), FMT (5), CHECK (6), CLIPPY, DIRECT, SUITE all 0. Direct 19, 17, 12, 11 (1 ignored), 1, 2, 14; pointer 19; executor 5, 23, 11, 9, 1, 31,
  5, 4, 14, 22; all 0 failed. Linter pairs 57, the same set as run 78 (the engine test's first constants repeated
  others in the workspace and its first summaries counted a bare link whole; both fixed before the tip).
- Type and direct-crate plants at `e199be494` (`xw79-d1`, `-d2`, `-d3`; `implementation.rs` and `memory_bounds.rs` of
  the direct crate are the same at the tip, READ: `git diff`): 161 plants (run 78's 141 kept, 26 of them ported to the
  new `grow_to` as U*, Y02, A01 to A05 and M01 to M05 new, U05 to U13 new): 151 caught, 5 survive (G11, G13, G33, F02,
  F03, as before, each equivalent), 5 duplicates, 0 not applied or not compiled. Y02 and A01 to A05 fail at
  `implementation.rs:983` (the row of the field dropped; Y02 at the 64-bit row, the first), M01 to M05 at
  `implementation.rs:1019`. Unplanted first and last in each job: 192 passed, 0 failed.
- Glue plants at the tip (`xw79-g5`): 10 of 10 caught, each by an assert. T01 at `engine.rs:267` and the conformance
  suite; T02 at `engine.rs:227`, after which a later binary hangs, so the job's suite ends by its time limit (exit
  124); T03 at `engine.rs:227` and `interrupt_bound.rs:567`; X01 `space_changes.rs:1168`, X02 `:1214`, R01 `:622`, R02
  `:1250`, R03 `:622`, `:833`, `:972`, O01 `:301`, `:1250` and `suite.rs:910`, O02 `:1279`. Unplanted first and last:
  201 passed, 0 failed (the direct crate's 7 binaries and the executor's; the pointer binary's 19 are not in this
  count).
- Proof plants at `ab9245e25` (`xw79-rule`; `memory_bounds.rs` is the same at the tip): 75 of 75 refused in strict
  mode (run 78's 66 kept, V02, V03 and V10 moved to the new form, W51 to W59 new on the size after and the bytes
  copied); 74 by a failed postcondition, the control by strict mode (accepted normally). Unplanted: 12 verified, 0
  errors, before and after.
- cargo-mutants 27.1.0, each hand-written file this run changed: direct `implementation.rs` (at `05c7995e9`, the same at
  the tip) 59 mutants, 50 caught, 0 missed, 9 unviable; `engine.rs` (tip) 15, 5 caught, 0 missed, 10 unviable;
  executor `implementation.rs` (at `268af8b60`, the same at the tip) 14, 5 caught, 0 missed, 9 unviable;
  `memory_bounds.rs` and `tests/space_changes.rs` 0 found (inside `verus!`; a test target).
- `space.rs` and `single_instruction.rs` end as they were at `4f035177c`: a test first put in `space.rs` moved to
  `engine.rs`, and `forget` (first removed) is kept, so neither is a file this run changed.
- The direct crate's `unsafe` uses at the tip: 217, 239, 298, 336, 360, 377, 401, 410, 421, 451, 497 (the
  `MemoryCreator` impl moved from 492 as `grow_to` grew).

## X2, 2026-12-10, run 78: the host memory slot proven; four crash-only plants now fail an assert

His main is still `12a735520`, already merged (MEASURED, fetched at the start, before each commit and at the end);
117 owner files, 0 differ. No executor milestone started: X3 and X4 wait on scheduling.

Check 77's one blocking item was tooling, not code: the run's clone script exported the linter with `git archive` run
inside his reviewable-rust checkout. Every `fresh.sh` under `evidence/` now exports it from this track's own clone of
the linter's GitHub origin (`linter-repo`, da55b9d7). No other script runs git or cargo inside either of his checkouts
(READ: grep of every script there). The linter so exported gives the same 57 (file, rule) pairs as run 77, at
`be3c6d592` and at `7b0e4e2c6` (MEASURED: jobs `xw78-base`, `xw78-bar`).

`memory-bounds` now also proves, in strict mode, the slot a host memory is lent through:
- `take_matching(slot, is_match)`: when `is_match`, returns what the slot held and leaves it empty; else returns none
  and leaves the slot as it was. `MemoryCreator::new_memory` calls it with whether the request is the one asked of this
  creator on this thread (the type and the creator compared in plain code).
- `emptied(slot)`: exactly when the slot holds nothing. `new_memory`'s check that a memory was made calls it.
These rest on vstd's specifications of `Option::take` and `Option::is_none`, which vstd assumes.

Tests that state the right outcome before a fault (check 77's crash-only plants):
- G25 and PD01 (a move's refused opening ignored, or opened as nothing): `resource_limit_run.rs:224`, a move of an empty
  memory refused by the data limit gives -1 and keeps size 0, checked before the growth lifted. It runs first.
- X07 (a mapping that closes its range before the refused map): `reservation_run.rs:231`,
  `refused_file_mapping_leaves_the_map_as_it_was`, which reads the process's map, not the bytes.
- E03 (a reservation of the guard twice): `unmapping_run.rs:79`, a guard shorter than the length but more than half of
  it, so the reservation holds the length and cuts the guard short with no mapping past it.
- PR07 (a move copies the size asked): none can exist. A move copies inside `grow_to`, and the old reservation's bytes
  past its size are never open, so every move under this plant faults in the call before it returns.

Results (MEASURED; fresh clones from GitHub; evidence in `evidence/run78/`):
- Bar at `7b0e4e2c6` (`xw78-bar`): META, VERUSFMT, VERIFY (normal, strict: 12 verified, 0 errors), FMT (5), CHECK (6),
  CLIPPY, DIRECT, SUITE all 0. Direct 18, 17, 12, 11 (1 ignored), 1, 2, 14; pointer 19; executor 1, 23, 11, 9, 1, 26, 5,
  4, 14, 22; all 0 failed. Linter pairs 57, the same set as run 77.
- Proof plants at `8717ffd40` (`xw78-rule`; `memory_bounds.rs` is the same at the tip): 66 of 66 refused in strict
  mode (run 77's 58 kept, 8 new: W43 to W50); 65 by a failed postcondition, the control by strict mode (accepted
  normally). Unplanted: 12 verified, 0 errors, before and after.
- Plain plants at `05043e769` (`xw78-a1`, `-a2`, `-b`, `-e`, `-n`, `-k`; the tip differs only in one doc comment of
  `reservation_run.rs`): 141 (run 77's 133 and K01 to K08 on the new calls): 136 caught, 5 survive (G11, G13, G33,
  F02, F03, as before), 0 not applied, duplicate or not compiled. Unplanted first and last in each job: 191 passed, 0
  failed (the direct crate's 7 binaries and the executor's; the pointer binary's 19 are not in this count).
  `resource_limit` alone 20 of 20.
- cargo-mutants 27.1.0 at `7b0e4e2c6`: `implementation.rs` 59 mutants, 50 caught, 0 missed, 0 timed out, 9 unviable;
  `memory_bounds.rs` 0 found (inside `verus!`); `resource_limit_run.rs`, `reservation_run.rs` and `unmapping_run.rs` 0
  found (test targets).
- Line numbers of the direct crate's `unsafe` at the tip: 217, 239, 298, 336, 360, 377, 401, 410, 421, 451, 492 (run
  77's report gave 448 and 489 for the last two).

## X2, 2026-12-10, run 77: a reservation's mapped length and its fit proven

His main is still `12a735520`, already merged (MEASURED, fetched at the start, before each commit and at the end);
117 owner files, 0 differ. No executor milestone started: X3 and X4 wait on scheduling.

`memory-bounds` now also proves, in strict mode:
- `reserved_bytes(length, guard, host_page)`: none exactly when `length + guard` passes `usize::MAX`; else at least
  `length + guard` and at least `host_page`, and one of the two. `Reservation::new` calls it and gives `EINVAL` for none.
- `fits_reservation(size, length)`: exactly `size <= length`. `Reservation::open`'s bound and `StoreMemory::grow_to`'s
  bound call it (the same rule, so one function).
`reserved_bytes` checks the sum with `usize::MAX - guard`, not `checked_add` (clippy's `manual_map` refuses the match).

The proofs rest on vstd's own specifications of `Option::unwrap_or`, `saturating_add`, `min`, `max`, `checked_rem`
and `checked_add`, which vstd assumes (READ: the calls in `memory_bounds.rs`). vstd is the library chosen for proofs;
`crates/standard-library-assumptions` holds only what vstd does not describe.

Results (MEASURED; plants and cargo-mutants at `c49834bea`, the bar at `d2c3fbaae`, which changes only two doc lines
of `memory_bounds.rs`; fresh clones; jobs `xw77-bar2`, `-rule`, `-e`, `-a1`, `-a2`, `-b`, `-n`, `-mud`, `-mub`;
evidence in `evidence/run77/`):
- Proof plants: 58 of 58 refused in strict mode (run 76's 45 kept, 13 new: W30 to W42); 57 by a failed postcondition,
  the control `assume(false)` by strict mode (accepted normally). Unplanted: 10 verified, 0 errors, before and after.
- Plain plants: 133 (run 76's 117 less X14, whose line is gone and which E16 replaces, plus E01 to E17 on the new
  calls): 128 caught, 5 survive (G11, G13, G33, F02, F03, as before), 0 not applied, duplicate or not compiled. F02 was
  run first again: survives. Unplanted first and last in each job: 190 passed, 0 failed. `resource_limit` alone 20 of 20.
- Caught only by a SIGSEGV: G25, PD01, PR07, X07 (as before) and E03 (a reservation of the guard twice: shorter than
  length and guard when the guard is less than the length, so the fixed mapping lands past it and three test binaries
  crash before an assert reports).
- cargo-mutants 27.1.0: `implementation.rs` 59 mutants, 50 caught, 0 missed, 0 timed out, 9 unviable (61 before: the
  two comparisons now in the proven crate); `memory_bounds.rs` 0 found (inside `verus!`).
- Bar: META, VERUSFMT, VERIFY (normal, strict), FMT (5), CHECK (6), CLIPPY, DIRECT, SUITE all 0. Direct 18, 17, 12, 10
  (1 ignored), 1, 2, 14; pointer 19; executor 1, 23, 11, 9, 1, 26, 5, 4, 14, 22; all 0 failed. Linter pairs 57, the
  same set as run 76.

## X2, 2026-12-09, run 76: the fit, range, page and file checks proven

His main is still `12a735520`, already merged (MEASURED, fetched at the start, before each commit and at the end);
117 owner files, 0 differ. No executor milestone started: X3 and X4 wait on scheduling.

The proven crate is renamed for what it holds: `wasmtime/implementation/direct/memory-bounds`
(`wcontainers-wasmtime-direct-memory-bounds`, was `memory-growth`). Beside `memory_growth` it now proves, in strict mode
with nothing trusted:
- `own_memory_capacity(minimum, reserved)`: holds the minimum and the reservation asked, and is one of them.
- `fits_host_memory(maximum, reserved, guard, length, host_guard)`: exactly when there is a maximum inside the length,
  the reservation asked (if any) is inside the length, and the guard inside the host guard.
- `offsets_inside(start, end, length)`: some exactly when `start <= end <= length`, then `(start, end - start)`.
- `bytes_inside(length, offset, wanted)`: the start is the offset, or the length past it; the count is at most the
  wanted, ends inside the length, and is the wanted or reaches the length.
- `whole_pages(bytes, page)`: `bytes % page == 0`, or no bytes when the page is none (as `is_multiple_of`).
- `file_holds(size, offset, length)`: exactly when `offset + length <= size`, with no overflow.
`new_memory`, `Reservation::range`, `read_at`, `write_at`, `copy_from`, `new_host_memory`, `map_file` and `check_file`
call them; the local `inside` is gone. Direct product code 456 -> 450 lines; the proven file 41 -> 117.

One behavior differs, at a point nothing reaches: a host memory of length `usize::MAX` used to take a type of no
maximum; now no maximum never fits, as the creator's safety comment says. A length is a whole number of host pages, so
`usize::MAX` is never one.

Check 75's items: P08 (a refused move ignored) is now caught by an assert made before any load (`resource_limit_run.rs`,
the refused growth and the size after it); the refusal left the final tuple, where it was implied. New test
`copies_only_what_the_shorter_view_holds`: plant B30 (a copy's source count taken from the destination's length)
survived without it.

Results at `11c815ae4` (MEASURED, fresh clone; jobs `xw76-bar3`, `-a1c`, `-a2c`, `-nc`, `-bc`, `-rule3`, `-mud3`,
`-mub2`; evidence in `evidence/run76/`):
- Proof plants: 45 of 45 refused in strict mode (run 75's 15 kept, X12 moved here with the file check, 29 new on the
  six new functions); the control `assume(false)` is accepted normally and refused strictly. Unplanted: 8 verified, 0
  errors, before and after.
- Plain plants: 117 (run 75's 85 less X12, 32 new on the calls, and C08, the check's P08): 112 caught, 5 survive (G11,
  G13, G33, F02, F03, as before), 0 not applied or not compiled. Unplanted first and last: 190 passed, 0 failed.
  `resource_limit` alone 20 of 20.
- Caught only by a SIGSEGV: G25, PD01, PR07, X07. Each faults inside the product's own call (a copy into or out of
  closed pages, or a reader during a mapping), so no assert can run before it.
- cargo-mutants 27.1.0: `implementation.rs` 61 mutants, 52 caught, 0 missed, 9 unviable; `memory_bounds.rs` 0 found
  (inside `verus!`); `resource_limit_run.rs` and `copy_from_run.rs` 0 found (test targets, at `5c78ce8a1`, unchanged
  since).
- Bar: META, VERUSFMT, VERIFY (normal, strict), FMT (5), CHECK (6), CLIPPY, DIRECT, SUITE all 0. Direct 18, 17, 12, 10
  (1 ignored), 1, 2, 14; pointer 19; executor 1, 23, 11, 9, 1, 26, 5, 4, 14, 22; all 0 failed. Linter pairs 57, the
  same as run 75 with the crate renamed (`stray_source`, `conformance_missing` on it, with the orchestrator).

## X2, 2026-12-09, run 75: the memory growth rule proven in its own crate

His main is still `12a735520`, already merged (MEASURED, fetched at the start and before each commit); 117 owner files,
0 differ. No executor milestone started: X3 and X4 wait on scheduling.

By his ruling (3) every crate of this track is plain code Verus does not check, so each keeps its suite. Code lines (not
blank, not comment) at `5f18841db`, READ: `wasmtime` interface 49; `wasmtime/conformance` 1,140 (suite);
`wasmtime/implementation/direct` 456 product and 1,834 test; `executor/implementation/wasmtime` 2,855 product and 3,351
test; `executor/conformance` 1,553 (suite). New: `wasmtime/implementation/direct/memory-growth`, 41 lines, verified.

Pure logic with no outside call that could be proven in a crate of its own:
- direct: the growth rule (done, below); `Reservation::range` (start, end, length: `start <= end <= length`);
  `inside` (the clamped start and count of a read or write); the page-multiple checks of `new_host_memory` and
  `map_file`; the end-inside-size sum of `check_file`; `new_memory`'s fit rule (maximum, reservation and guard inside the
  host memory) and an own memory's first capacity (`max(reservation, minimum)`); `Reservation::new`'s mapped length
  (`max(length + guard, host page)`); `open`'s bound.
- executor glue (to be removed with the old executors, so nothing is invested there): `pages_of`, `split_at_windows`,
  `overlaps`, the permission bits of `Pages`, `code_pages`, `slot_entry`, `inside` again, `to_system_access`, `reusable`.

Done: `memory_growth(length, maximum, new_size) -> Option<MemoryGrowth>` (`InPlace` or `Moved { capacity }`), in Verus's
syntax, verified normally and in strict mode (`--no-cheating`): 2 verified, 0 errors, 0 trust markers. Its clauses: none
exactly when past the maximum; in place exactly when not refused and inside the reservation; a move's capacity holds
the size asked, is at least twice the length inside the maximum, and is one of the two. `OwnMemory::grow_to` calls it;
`moved_capacity` is gone. Direct product code 461 -> 456 lines. Tests unchanged by the move; two were added after:
`own_memory_reserving_past_its_maximum_grows_only_up_to_its_maximum` (plant N03 survived without it) and guest loads
of each new page in `own_memory_that_may_move_grows_by_many_pages_from_any_size` (Y11 is now an assert, not only a
signal). Evidence: `evidence/run75/`.

Results at `5f18841db` (MEASURED, fresh clone, jobs `xw75-bar3`, `-a1c`, `-a2c`, `-n3`, `-rule3`, `-mud3`, `-ny11`):
- Proof plants: 15 of 15 refused in strict mode (4 carried from the old capacity code: R08, R09, X13, Y06; 10 new; the
  control `assume(false)` is accepted normally and refused strictly). Unplanted, strict: 2 verified, 0 errors.
- Plain plants: 85; 80 caught, 5 survive (G11, G13, G33, F02, F03, as before), 0 not applied. The 20 earlier plants on
  `grow_to` were ported (`port75.py`), with Y07 to Y11 of check 74 and four new ones on the call to the rule.
  `resource_limit` alone 20 of 20. Unplanted first and last: 189 passed, 0 failed.
- G11 and G13 now rest on proven clauses: a move's capacity is the size asked or at most twice the length, and the
  length is below the size asked, so half the capacity and the old length are below it; `open` refuses with `EINVAL`.
- cargo-mutants 27.1.0 over `direct/implementation.rs`: 83 mutants, 74 caught, 0 missed, 9 unviable. Over
  `memory_growth.rs` it finds 0 (it does not look inside `verus!`), so the proof plants cover it (`xw75-mur`, `8dbb507c`).
- Bar: META, VERUSFMT, FMT (5), CHECK (6), CLIPPY, DIRECT, SUITE all 0. Direct 18, 17, 11, 10 (1 ignored), 1, 2, 14;
  pointer 19; executor 1, 23, 11, 9, 1, 26, 5, 4, 14, 22; all 0 failed. Linter pairs 57: run 74's 55 plus `stray_source`
  and `conformance_missing` on the new crate, the same `stray_source` his `standard-library-assumptions` gets.

## X2, 2026-12-09, run 74: every argument of every fallback, and a refused move that changes nothing

His main `12a735520` ("removed redundant spec clauses", after `6d9cb0d73`, the channel's `read_into`) merged
(`943a2b1ae`); no conflict. 117 owner files, 0 differ (MEASURED, `owner_files.sh`). Nothing here calls `read_into` or
the removed clauses. No executor milestone started: X3 and X4 wait on scheduling.

Check 73 found X03 (a move whose reservation is refused falls back to a quarter of the guard) and X11 (the old
reservation opened whole before a move) surviving. The method is fixed, not only the two (evidence/run74/calls74.txt):
- Every call the kernel may refuse, at each caller, gets one plant per argument a wrong retry could make smaller (guard:
  none, half, quarter, one host page less; length: half, one host page less, the old length, the minimum, the size
  asked; bytes opened: none, half, one host page less, the size before) and per state set before the call.
- `resource_limit` now leaves every limit exactly one host page short of the step it refuses, and every memory there
  has a guard of 64 WebAssembly pages, so each smaller fallback fits where the right code is refused.
- After every refused growth the test states that the size, the first byte and the memory's place are unchanged and
  that a load of the byte just past the size traps (`MemoryOutOfBounds`); the load's static offset of one page lets
  wasmtime leave that byte to the closed pages, which is where X11 showed.

Product change: the new tests found that a move whose new reservation was refused the size asked, after the copy, had
already replaced the old reservation (the memory moved on a refused growth). `Reservation::moved` now opens the size
asked in the new reservation before it copies, and the old one is replaced only when that worked; a growth in place
opens in its own branch.

Plants (MEASURED at `cf4f60ce`, fresh clone, jobs `xw74-g1d`, `xw74-g2d`, `xw74-oldd`; unplanted first and last in
each: direct 0, executor 0, 188 passed, 0 failed): 80 plants, 75 caught, 5 survive, 0 not applied. X03, X11 caught.
- G11 (a move's reservation falls back to half the capacity) and G13 (to the old length): equivalent. The capacity is
  `max(new_size, min(2 * length, maximum))` and a move happens only when `new_size > length`, so half of it, and the old
  length, are below the size asked; `open` refuses that with `EINVAL`, the new reservation is dropped and the old memory
  is untouched.
- G33 (a refused file mapping retried with half the length): equivalent; `EACCES` and `EPERM` come from the
  descriptor's mode and seals, never from the length (mmap(2), fcntl(2)).
- F02 and F03: as in run 73 (equivalent; unreachable).
- Thirteen earlier plants whose code changed shape were carried to the new code as `ported_plants.py` (PR01, PR02,
  PX09, PD05, PM18, PQ07, PR06, PD01, PR07, PF10, PD04, PR11), all caught; R10 is the same cell as G28.

Bar at `cf4f60ce` (MEASURED, job `xw74-bar3`, fresh clone): META 0, FMT 0 for 4 packages, CHECK 0 for 5, CLIPPY 0,
DIRECT 0, SUITE 0. Direct crate 17, 17, 11, 10 (1 ignored), 1, 2, 14 passed, 0 failed; pointer 19; executor 1, 23, 11,
9, 1, 26, 5, 4, 14, 22 passed, 0 failed. `resource_limit` alone 20 of 20 (`xw74-g1d`). cargo-mutants 27.1.0 over
`direct/implementation.rs`: 88 mutants, 79 caught, 0 missed, 0 timed out, 9 unviable (`xw74-mudd`); over the test files
this run changed it finds 0 mutants (it does not mutate test targets; `xw74-mutests`), so the plants above test them.
Linter pairs: 55, the same as run 73.

## X2, 2026-12-08, run 73: every refusal the kernel may give, and each way to go on wrongly

His main `4705e179e` ("tightened specs") merged (`33535391d`), then `aba7d373f` (the kernel core constructor,
`8a752d42f`); no conflict. 117 owner files, 0 differ (MEASURED, `owner_files.sh`, at the end). Nothing here
implements or calls what changed: the executor suite and `space_changes` only call `ByteSource::read`, whose new
clauses give a caller more. No product code changed this run; only tests. No executor milestone started: X3 and X4
wait on scheduling.

Check 72 found three plants that survive and that a test can reach. Each now has a test that states the outcome from
the WebAssembly specification of `memory.grow` and of instantiation, or from mmap(2) and fcntl(2):
- R04 (a new memory whose reservation is refused falls back to no guard): `resource_limit` makes an engine reserving 64
  pages with a guard of 64, and leaves the address space room for the reservation and half the guard. The instance is
  not made; once the limit is lifted it is. The same for a host memory: `ENOMEM`, then made once lifted.
- R07 (a move copies the reservation's length, not the size): `reservation` grows memories by many pages at once from a
  size below, at and inside the reservation. `memory.grow` gives the size before, new pages hold zeros, old bytes stay,
  and the memory moves only past its reservation.
- R11 (a refused move sets the size to the old length): `resource_limit` has three new rows, a move from a size below
  the reservation refused at each place: opening the bytes copied, opening the pages grown, reserving the new one.

Every call in the direct crate the kernel may refuse (evidence/run73/calls73.txt), and each way to go on wrongly after
it, as a plant (MEASURED at `65e4ebc4`, fresh clone, jobs `xw73-f2`, `xw73-r2`, `xw73-d2`; unplanted first and last:
direct 0, executor 0, 188 passed, 0 failed):

| Call | Refused by | Plants caught | Survive, and why |
|---|---|---|---|
| fcntl F_GET_SEALS | a file with no seals (ext4 /tmp) | F01 | F02 equivalent: no seal gives the same `EINVAL` |
| fstat | nothing a test can cause | | F03 unreachable: a `BorrowedFd` is open; EFAULT, EOVERFLOW (64-bit) cannot happen; ENOMEM is the kernel out of memory |
| mmap, a reservation | RLIMIT_AS | F04, F09, F10, R03, R04, R11, D02 | D04 equivalent (the `open` after it asks past the old length: `EINVAL`, so -1) |
| mmap, a file over it | a file not open read-write (`EACCES`), sealed against writing (`EPERM`) | F05, F06, F07, F08 | |
| mprotect | RLIMIT_DATA | M18, Q07, D01, D03, D05, R01, R02, R05, R06, R10 | |
| munmap (drop) | the map count limit only | | no plant: the value is gone, nothing reads any state after it; the addresses leak and nothing names them |
| `Instance::new` | wasmtime's own refusals | F12 (the next host memory's slot kept) | |

Also caught: R07, R08, R09, R12, R13 (check 72's other plants). 31 plants, 28 caught, 3 survive as above (F02, F03, D04).

New tests (all in this track's files):
- conformance: a file sealed against writing is now refused with `EPERM` (fcntl(2) says no shared writable mapping may
  show it); a host memory made, and a page mapped, share what is written with the file; a file reopened only for
  reading or only for writing is refused with `EACCES`, and the page asked over stays as it was.
- `resource_limit`: a move whose doubled reservation is refused, though the size asked would fit, gives -1: a move
  reserves twice the length or nothing (`moved_capacity`'s documented rule).

Bar at `cf357ea2d` (MEASURED, job `xw73-bar3`, fresh clone): META 0, FMT 0 for 4 packages, CHECK 0 for 5, CLIPPY 0,
DIRECT 0, SUITE 0. Direct crate 17, 17 (conformance), 11, 10 (1 ignored), 1, 2, 14 passed, 0 failed; pointer 19;
executor 1, 23, 11, 9, 1, 26, 5, 4, 14, 22 passed, 0 failed. `resource_limit` alone 20 of 20 (`xw73-f2`). cargo-mutants
27.1.0 over `direct/implementation.rs`: 79 caught, 0 missed, 9 unviable (`xw73-mud2`). Linter pairs: 55, the same as
run 72. Commit `cf357ea2d`'s message has 12 words, over the rule; carried (no force push).

T133, T151, T160 and T197, reason restated (check 72): `HostMemories` is private and reached only through wasmtime,
which checks minimum <= maximum before it asks and only ever grows, so these inputs cannot reach it through the safe
trait.

## X2, 2026-12-08, run 72: growths the kernel refuses are tested

His main is still `fec7cde45`, already merged (MEASURED: fetched from his checkout at the start and the end). No owner
file changed. No executor milestone started: X3 and X4 wait on scheduling.

Check 71 found the reason given below for M18 and Q07 FALSE. A test can make the kernel refuse mprotect(2): since Linux
4.7 it refuses (ENOMEM) when making private bytes writable would pass the process's data limit, RLIMIT_DATA (READ,
setrlimit(2)). The new test binary `resource_limit` (one test, since a limit holds for the whole process) lowers a
limit through rustix's safe `setrlimit` to what the process takes now and a little more, calls `memory.grow`, lifts the
limit, and states the outcome from the WebAssembly specification of `memory.grow`: -1, the size and the bytes as they
were; once lifted, the same growth gives the size before. Rows: a growth in place, for a memory that may not move and
for one that may; a move refused at opening the bytes it copies, at opening the pages grown after the copy, and at
reserving the new reservation (the address space limit, RLIMIT_AS). An instance whose memory the kernel refuses to
open is not made, and is made once the limit is lifted.

Plants (MEASURED, fresh clones of pushed commits; evidence/run72/):
- The check's M18 and Q07: CAUGHT. With the test cut to one row at a time, each in-place row catches both, for a
  memory that may move and one that may not (M18: grow gives 1, not -1; Q07: the size is 2 pages, not 1).
- Their siblings, every error of a call the kernel may refuse under a limit (`limit_plants.py`): D01 (the move's
  opening ignored), D02 (the size set before the move), D03 (a new memory's opening ignored), D05 (the size set
  though the opening fails) CAUGHT. D04 (a refused move ignored) survives, equivalent: the `open` after it is asked a
  length past the old reservation and refuses with EINVAL, so `memory.grow` gives -1 just the same.
- The 112 other survivors of run 71, run again with the new test: 112 survive, 0 caught. Each keeps its reason.
- Every survivor filed as "no test can cause it" or "reached by nothing" was gone through again
  (`survivors72.txt`). M18 and Q07 are caught. S02 (check 71's panic in `Space::read`'s one-part arm) stays
  unreached: every caller reads an aligned word or code below `SLOTS_COVER`, inside one window. T133, T151, T160 and
  T197 stay: a unit test can call the creator as a stand-in for wasmtime, but no documentation states a right answer
  for a minimum above the maximum or a shrink. CT10 (run 58, the translator's table-end check) can be reached by a
  stand-in host whose bytes after window 0's first spill page allow access; that host belongs in the translator's
  test runner, which this track does not change, so it goes to the translator track.
- cargo-mutants 27.1.0 over the whole of `direct/implementation.rs`: 79 caught, 0 missed, 9 unviable.

The check's other findings:
- "Doubling keeps the bytes copied below twice the final size" is now asserted: a unit test grows a memory one page
  at a time from one page to 1,024 and checks after every growth that the bytes copied by its moves are fewer than
  twice its size.
- wasmtime's `MemoryCreator` doc (50.0.1, memory.rs:791) says `grow` should never move the base when
  `reserved_size_in_bytes` is `Some`, and wasmtime always passes `Some` (trampoline/memory.rs:112). Its own code
  refuses a growth past the capacity for a memory that may not move (vm/memory.rs:676), checks the base only for a
  growth inside the capacity (:698), and reads the base again after every growth, refused or not (vm/instance.rs:787).
  So a move past the reservation is sound in practice; the doc's wording says otherwise (READ).
- Commit `d7c62d086`'s message has 12 words, over the rule. History is not rewritten (no force push); it is carried
  with `7aaa2de57`.

Bar at `5d8ff44d0` (MEASURED, job `xw72-bar2`, a fresh clone): META 0, FMT 0 for 4 packages, CHECK 0 for 5, CLIPPY 0,
DIRECT 0, SUITE 0. Direct crate 17, 16, 11, 9, 1 (`resource_limit`), 2 and 14 passed, 0 failed (1 ignored, the cost);
pointer 19; executor 1, 23, 11, 9, 1, 26, 5, 4, 14, 22 passed, 0 failed. `resource_limit` alone 20 of 20 (`xw72-lim3`).
Linter pairs in this track's files: 55, the same as run 71 (the first bar found `GROW_FAILED` defined twice; both test
binaries now share `memory_grow.rs`). Security: no new `unsafe` line (direct crate 15, as before); no new dependency
(rustix's `process` feature for the tests only).

## X2, 2026-12-08: his main with allocation on the logical core; own memories grow by moving

His main `fec7cde45` merged (`dfc7cee0a`, no conflict). 117 files of his interface folders, 0 differ, also against his
main fetched again at the end (MEASURED, `owner_files.sh`). No executor milestone started: X3 and X4 wait on scheduling.

What his change removed, and where this track used it (READ, `git grep` at `6c962651b` and at `dfc7cee0a`): none of
these crates named `ExtendableVolatileBytesMut`, `writes_only_between`, `ReservedBytes`, the reservation crate, `narrow`
or `SharedVolatileBytesMut` (0 lines). Nothing called `list_cores`, `cores()`, `run_on_core` or the allocation on the
memory. So nothing failed to build (MEASURED: check, clippy and every test at the merge, job `xw71-probe`).

Every place that grows a memory, checked against "every allocation has a fixed length for its whole life":
- `direct/implementation.rs` `Reservation`: one mapping of length and guard. Its length never changes. It is the
  fixed-length allocation everything else builds on. No change.
- `StoreMemory::grow_to` (a store's memory over a host memory): grows only inside the host memory's fixed length; a
  memory type whose maximum passes it is refused when made, so `memory.grow` past the maximum gives -1 as the
  specification says. No change.
- `OwnMemory::grow_to` (a memory the engine makes for itself): opened more of its reservation and REFUSED any growth past
  it, even one its type allowed. Now a growth past the reservation moves the memory: a new fixed-length reservation
  of twice the length (or the size asked, when more; never past the type's maximum), with the same guard; the opened
  bytes copied; the old reservation unmapped. wasmtime asks this only of a memory it lets move.
- The executor's guest memories are host memories of `GUEST_BYTES`, and its engine sets `memory_may_move(false)`
  (READ engine.rs:92). They never grow past their length and never move.

The mechanism, and what it costs (MEASURED, `growth_cost`, fastest of 5 runs, three jobs): 16,383 growths of one page,
to 1 GiB, each page written once.

| | total | per growth | slowest growth |
|---|---|---|---|
| reserved whole (in place) | 28.0 to 28.3 ms | 1.71 to 1.73 µs | 4.7 µs to 154 µs |
| one page reserved (moving) | 416 to 433 ms | 25.4 to 26.5 µs | 199 to 201 ms (the last move, 512 MiB copied) |

Doubling keeps the bytes copied below twice the final size. While a move runs, both reservations are mapped.

Tests (from the WebAssembly specification of `memory.grow`): a memory grown one page at a time to 9 pages gives the
size before each time, holds zeros in each new page and keeps every byte written before; it moves exactly 4 times, at
2, 3, 5 and 9 pages; after the last move it has 16 pages and the engine's guard. A growth past the type's maximum
gives -1; one to it is taken. Each reservation it moved from is unmapped. A unit test gives the capacity for rows of
maximum and size. `open` is tested directly: it refuses one byte or a page past the length.

Plants (MEASURED, fresh clones of pushed commits; lists and reasons in evidence/run71/):
- 1242 applied over every family, with the generators run again on the new code, and 20 new growth plants (H01 to
  H21: no copy, a short or reversed copy, no opening first, every wrong move condition and capacity, a wrong guard, the
  old reservation kept, the maximum unchecked). Every H plant is CAUGHT.
- Survivors in all: 114. 106 are the same plants as run 70's survivors, with their reasons. 8 are new: 6 equivalent
  (3 X plants checked over every pair of values; T223, T232; the last check's C07, a second cut). M18 and Q07 are
  reached only when the kernel refuses mprotect(2), which no test can cause; the check stays. (FALSE: see run 72
  above; both are caught now.)
- 48 plants were first shown caught only by tests that read the process's map. Those tests ran side by side and could
  see each other's mappings; `5015d9694` runs them one at a time. Run again: 44 caught, 4 survive (G066, X118 and Y048
  as in run 70; X248, equivalent).
- cargo-mutants 27.1.0: the whole of direct/implementation.rs 79 caught, 0 missed, 9 unviable; the changed lines of
  space.rs 2 caught, 0 missed.

`Space::read` now reads one part only and panics on a read that crosses a window: the loop over several parts was
reached by nothing (the last check's C14). Every caller reads a word at an aligned address or code below `SLOTS_COVER`.

BS01 and BS07: recorded as equivalent; each call keeps its own check before a callee with a `requires`.

Bar at `d83499585` (job xw71-bar): META 0, FMT 0 for 6 packages, CLIPPY 0, CLIPPY_SHAPE 0, TRANS 0, TT_LIB 0, TT 0,
RANDOM 0, CHECK 0 for 5 packages, CLIPPY_MEMORY 0, DIRECT 0, SUITE 0. At `5015d9694` (xw71-fin2): FMT, CHECK and
CLIPPY_MEMORY 0; direct crate 16, 16, 11, 9, 2 and 14 passed (1 ignored, the cost); pointer 19; executor 1, 23, 11, 9,
1, 26, 5, 4, 14, 22 passed, 0 failed; repeats 20 of 20 for reservation, unmapping and the direct crate. Linter pairs
in this track's files: 55, the same as run 70's.

Security: one new `unsafe` line, the marked copy between two reservations in the direct crate (14 to 15 there). No new
dependency.

## X2, 2026-12-07 evening: volatile bytes bounds as `requires`, relations between values, memories of no bytes

His main `18bee0e91` merged (`7663ebe07`, no conflict). 116 files of his interface folders, 0 differ (MEASURED). No
executor milestone started.

Volatile bytes: the bounds of each read and write are now a `requires`, and the pointer view checks nothing in a
release build. Every call into memory that does not check is cut first: `DirectBytes` cuts the offset and the count to
the view before each call of the pointer's copies; `WasmtimeBytes` cuts each call to its part; `Space::read` and the
single instruction's borrows check the borrow's length. Every method keeps what it did before: it moves only the bytes
inside the view; a by-value read leaves zeros past the end. New tests state it: reads, writes and by-value forms past
the end in both crates (`copy_from_run.rs`, `tests/copy_from.rs`). The executor suite's
`read_and_write_copy_as_many_as_the_shorter_holds` became `read_and_write_copy_exactly_the_bytes_asked` (the interface
promises no cut any more).

The check of run 69 found U18, U23, U25 and U26 alive: no mapping's file offset lay at or past the memory's length,
and no file was longer than the memory or the length and guard. New rows take them. A new generator
(`relation_plants.py`) plants, for each pair of values in each place that takes input, a refusal of `>`, `<` and `==`:
231 plants. Its first round left 12 relations no test held; each now has a case. The other 34 are equivalent (the
relation cannot hold, or the code refuses it already with the same answer, or WebAssembly never asks it).

An own memory of no bytes and no guard was refused (mmap(2) refuses no bytes). A reservation now spans one host page
at least.

MEASURED in fresh clones on the ARM64 machine (4 KiB pages):
- At `a13ab8952` (before the rows): U18, U23, U25, U26 survived. At `30eb12fe3` and at `2eaefcb59`: all four caught.
- At `2eaefcb59` (the last code): relation plants 197 caught, 34 equivalent; stricter plants 103 caught, 12
  equivalent (Y052 is now caught); the check's U, Z and V04 with this run's B plants 61 caught, 2 equivalent (BS01,
  BS07: a second cut before code that cuts again); V and X 390 caught, 7 duplicates, 57 equivalent (run 68's list);
  the older families 356 caught, 21 duplicates, 2 equivalent (P16, G066, as accepted). cargo-mutants 27.1.0 over
  `direct/implementation.rs`: 74 caught, 0 missed, 8 unviable; over the changed lines of `space.rs` and
  `single_instruction.rs`: 31 caught, 0 missed.
- Unplanted in every job: 179 passed, 0 failed. fmt, clippy, check, translator and executor tests exit 0. Repeats 20
  of 20 each. Linter: the same 55 (file, rule) pairs in this track's files as at `2d42d4ee1`.

## X2, 2026-12-07: plants that refuse more, and accepted values of every shape

His main is still `e51fe2498` (fetched again; an ancestor of this branch). 112 files of his interface folders, 0 differ
(MEASURED). No executor milestone started.

The check of run 68 found Z02 alive: a length had to be an even count of host pages, and no test took an odd count.
Every accepted case had been of one shape (even, a power of two, or equal to another value). The generator now also
plants the other direction: for each refusal site (its polarity read from the code) a stricter multiple (2p, p*p,
16p), a power-of-two, even, odd, non-zero or one-page count, each comparison off by one the other way, halved,
doubled, made an equality or refusing zero, and each `checked_add` refusing more. 115 plants (Y001 to Y115). No
refusal holds an `&&` and no acceptance an `||`, so no joiner plant exists.

New cases, each from documented behavior: host memories of 1, 3 and 5 pages with guards of 0, 1, 3 and 5 pages and
files longer than asked (each page shown in order, nothing lent past the length); mappings of 1, 3 and 5 pages from
offsets 0, 1 and 3 pages; engine guards of one host page and of none; creator rows of odd, unequal bounds and a
maximum of 0; store and own memories grown to 0, odd and non-power-of-two sizes; an own memory of no bytes; no bytes
at offset 0.

MEASURED in fresh clones on the ARM64 machine (4 KiB pages):
- At `2172a5ae0`: Z02 caught (whole_host_pages_of_any_count_are_taken); 22 Y plants survived.
- At `7931deec1` (code at `55c39ab35`, then a literal named): Y001 to Y115 and the check's Z01 to Z22: 124 caught, 13
  survived, 0 duplicates, 0 not compiled; the 13 are equivalent (a length of 0 and sums past 2^63 refused by mmap(2)
  or by st_size anyway; write seals refused with EPERM; a host memory of length 0 cannot exist).
- At `55c39ab35`: V01 to V16 and X001 to X430: 57 survived, exactly run 68's equivalent list; the older 352: 2
  survived (G066, P16, as accepted). cargo-mutants 27.1.0 over `direct/implementation.rs`: 75 caught, 0 missed.
- Unplanted in every job: 177 passed, 0 failed; direct unit 12/0, conformance 16/0. Repeats 20 of 20 each. fmt,
  clippy, check, translator and executor tests exit 0. Linter: the same 16 (file, rule) pairs as run 68.

## X2, 2026-12-06 evening: every refusal condition planted with its values combined

His main is still `e51fe2498` (fetched again; an ancestor of this branch). 112 files of his interface folders, 0 differ
(MEASURED). No executor milestone started; nothing is built against `LogicalCore` or `run`.

The check of run 67 found V04 alive: a length and a guard off whole pages in opposite ways were taken when the check
was planted as one check of their sum. The cases are no longer chosen by hand. A generator reads the code: every `if`
whose body returns, every `ensure!`, the `fits` conjunction, the closures that choose the host memory or a kept module,
and every `checked_add` or `max` that feeds a refusal; it stops if a site it finds has no entry or an entry is not
found. For each condition over two or more values it plants each check alone, each pair of checks with their values
combined first, and each value combined with each other value of the condition; the ways of combining are sum,
difference both ways, exclusive or, minimum, maximum and product, all wrapping. map_file's end check is joined with
mmap(2)'s own check of the start. 430 plants (X001 to X430); single-value conditions (the seal, `made`, `!fits`) have
none.

MEASURED in fresh clones on the ARM64 machine (4 KiB pages):
- At `65fe8393d` (the V04 rows only): V04 caught (suite.rs, mappings_that_could_fault_are_refused). Of the X plants,
  82 survived. 25 needed a case: lengths and guards under a page or under each other, a guard of no bytes (taken),
  and creator rows where one bound passes while the others are inside by as much, a reservation that wraps to the
  length, a reservation past the maximum inside the length (fits), and a host memory whose guard is longer than its
  length. 57 are equivalent, each with its reason in the run's evidence; an exhaustive check at 8 bits with pages of 4
  and 16 bytes holds for all 65 claims.
- At `e6f257611`: V01 to V16 and X001 to X430: 382 caught, 7 duplicates, 57 survived, 0 not compiled; the 57 are
  exactly the equivalent list. Run 66's 306, C01 to C17 and J plants again: 324 caught, 26 duplicates, 2 survived
  (G066, P16, as accepted before). Unplanted before and after, each job: 175 passed, 0 failed.
- cargo-mutants 27.1.0 over `direct/implementation.rs`: 75 caught, 0 missed, 0 timeout, 8 unviable.
- Repeats: reservation, unmapping and the whole direct crate 20 of 20 each.
- Bar: fmt, clippy, check and every test command exit 0; direct unit 11/0 (one new test), conformance 15/0; executor
  conformance 23/0. Linter: the same 16 (file, rule) pairs as run 67, none on a line of this run.

## X2, 2026-12-06 later: each refusal check tried while the others sit at their edge

His main `e51fe2498` merged first (`c8baf6945`): 112 files of his interface folders checked against it, 0 differ
(MEASURED). The packages that still named the removed `crates/processor-cores` (its three implementations, the
observation collector's pinned behavior sources, the collected instruction set, `tools/collect-observations`) are
removed in `7f24c011a`, with their members entry; they are kept in git at `8240abedb`. The workspace now loads as
committed: `cargo metadata` exits 0 in a fresh clone, with no build copy patched (MEASURED).

The check of run 66 found two plants alive, C01 and C06, each a check whose cause was never the one deciding: offsets
past the length that end exactly at it were refused only for their end, and a length a byte past whole pages only for
its too-short file. The rule now: a refusal decided by several checks, joined by `||` or `&&` or one after another, has a
case for each check one unit past its limit while every other check sits exactly at its own. Each such pair is planted
with one check weakened by the other: it refuses only while the other is not at its edge (plants J01 to J30).

New cases: offsets from a byte past, a page past and the top of `u64` back to the length; lengths and guards off whole
pages over a file of exactly the length asked; ends off whole pages, and addresses past the length, mapped from a file
that holds exactly them; addresses of no page that are not whole pages; whole pages from past the length back to it; the
last page of a file that may shrink at the end of the memory; the last page of the file at the end of the memory, taken;
and four unit rows passing the maximum or the reservation while the other two bounds sit at theirs.

MEASURED in fresh clones on the ARM64 machine (Linux 7.0, 4 KiB pages):
- Before, at `7f24c011a`: C01, C06, J05, J08, J11 and J12 survive (J01 is C01). J12 maps a file past the memory's length
  into its guard when the file holds exactly the addresses asked, a host-safety hole of the kind C01 is.
- After, at `7aaa2de57`: 352 plants (run 66's 306, the check's C01-C17, J01-J30 but J09): 324 caught, 26 duplicates,
  2 survived, 0 not compiled; unplanted before and after, each job, 174 passed, 0 failed. C01 fails at suite.rs:151,
  C06 at :255. Survivors as accepted before: G066 (equivalent mmap hint) and P16 (valid under the interface).
- Pairs not planted, each with its reason, in `joint_plants.py list`: two are equivalent (a mapping of no byte is
  refused by mmap(2) itself), three cannot hold together (an end at the length is whole pages; an overflowing sum never
  meets a file's size; reversed addresses wrap past any file).
- cargo-mutants 27.1.0 over `direct/implementation.rs`: 75 caught, 0 missed, 0 timeout, 8 unviable.
- Repeats: reservation, unmapping and the whole direct crate 20 of 20 each.
- Bar: fmt, clippy, check and every test command exit 0; binaries as run 66 (direct conformance 15/0, unit 10/0;
  executor conformance 23/0). Linter: the same 16 (file, rule) pairs as run 66, none on a line of this run.

Correction: run 66 below says 16 KiB pages; the machine has 4 KiB pages (`getconf PAGESIZE` 4096, measured by the check).

## X2, 2026-12-06: each refusal tried at its edge

His main `592448b52` merged first (`1ddc743cf`): 110 files of his interface folders checked against it, 0 differ;
`crates/volatile-bytes`, `crates/channel` and `crates/capability-table` equal his main (MEASURED, `git diff`).

The check of run 65 found plant P10 alive: `Reservation::range` taking offsets whose start is one byte past their end.
Under it `host_memory_bytes` lends a view whose length wraps to about `usize::MAX` (INFERRED from the code). The cause:
each refusal had a case per cause, none at the edge of it. Now every comparison that decides a refusal is tried at its
limit and one unit past it, and each is planted off by one in each direction (plants E01 to E22):

| Refusal (interface line) | Comparison | At the limit (taken) | One past (refused) | Plants |
|---|---|---|---|---|
| `new_host_memory` length not whole pages (:29-31) | `length` multiple of a page | 4 pages | a byte more, a byte less | E01, E02 |
| `new_host_memory` guard not whole pages (:29-31) | `guard` multiple of a page | 2 pages | a byte more, a byte less | E03, E04 |
| `map_file` not whole pages (:39-40) | end multiple of a page; start and offset by mmap | page to 2 pages | end, start and offset each a byte more and a byte less | E05, E06 |
| file shorter, both mappings (:29-31, :39-40) | `end > size` | a file of the length; the file's last page at its end | a byte short, a page short | E07, E08 |
| `host_memory_bytes` past the length (:49) | `end > length` | `0..length`, last byte, `length..length` | `0..length+1`, `length+1..length+1` | E13, E14 |
| `host_memory_bytes` end before start (:49) | `start > end` | `at..at` | `start..start-1` at 1, a page, the length | E11, E12 (= P10) |
| `map_file` outside the memory (:39-40) | `end > length` | last page | a page past; `start..start-1` at 1, a page, the length | E13, E14 |
| `new_memory` type larger (:58-60) | `maximum <= length` | type of the length | one-byte pages a byte larger; unit row a byte larger | E17, E18 |
| `new_memory` reservation larger (:58-60) | `reserved <= length` | the length | a byte, a host page, a WebAssembly page more | E19, E20 |
| `new_memory` guard larger (:58-60) | `guard <= guard` | the guard | a byte, a host page, a WebAssembly page more | E21, E22 |
| store memory grows past its host memory | `new_size <= length` | to the length | a byte, a page more | E15, E16 |
| own memory grows past its reservation | `length > self.length` | to the reservation | a byte, a page more | E09, E10 |

The suite now states only what the interface states. It required mmap's `EPERM` for a file sealed against shrinking
and writing, of which the interface says nothing: for such a file any answer is taken, and a memory made, or a page
mapped, must show the file. Likewise `map_file` of no page, or of whole pages that end before they start, may answer
either way and must leave the memory showing what it showed.

MEASURED at `92a91a379`, Graviton (16 KiB pages), fresh clone:
- 306 plants (E01-E22, the check's P01-P16, run 65's 268): 277 caught, 27 duplicates (P10 is E12), 2 survived, 0 not
  compiled. Unplanted before and after, each job: 174 passed, 0 failed. P10 is caught by `host_memory_shows_its_file`
  ("bytes were lent for offsets 0x1 to one byte before it").
- Survivors: G066, the address hint of the reservation's mmap (equivalent, as in run 65); P16, a check of its own that
  refuses a write-sealed file with `EINVAL`, which the interface allows, so it is a valid implementation now.
- cargo-mutants 27.1.0 over `direct/implementation.rs`: 75 caught, 0 missed, 0 timeout, 8 unviable.
- Repeats: reservation, unmapping and the whole direct crate 20 of 20 each.
- Bar: fmt, clippy, check and every test command exit 0. Direct crate binaries (passed/failed): unit 10/0, conformance
  15/0, copy_from 8/0, reservation 7/0, unmapping 1/0, volatile_bytes 17/0, pointer 20/0. Executor suite: unit 1/0,
  conformance 23/0, copy_from 8/0, interrupt_bound 9/0, slice 1/0, space_changes 26/0, stack_pointer 5/0, time_slice
  4/0, volatile_bytes 17/0, windows 22/0. Linter: 0 findings on lines of this run (`git blame`).
- The workspace on this branch does not load: other tracks' packages (the processor-cores implementations, the
  observation collector's pinned behavior sources, the collected instruction set, `tools/collect-observations`) name
  `crates/processor-cores`, which his main removed. Each build copy drops exactly those packages first.

## X2, 2026-12-05 night: every documented refusal of the wasmtime API crate has its cases

The check of run 64 found plant Q11 alive: `check_file` accepting a file sealed only against growing passed every test,
since the suite tried only a file with no seals. Every refusal `crates/wasmtime/interface.rs` documents now has a case
for each way its cause can hold, each stating the documented answer.

- Seals (new suite case `each_seal_set_gets_its_documented_answer`): no seal, each named seal, each pair, on an
  executable memory file and on one made not executable (`MFD_NOEXEC_SEAL`): 44 files, each through `new_host_memory`
  and `map_file`. The answer comes from the seals the file holds (sealing an executable file against execution also
  seals it against shrinking, growing and writing): `EINVAL` without the shrink seal; else mmap(2)'s `EPERM` for a
  write seal; else mapped. A refused `map_file` must leave the page showing what it showed (MEASURED on Linux 7.0).
  A file that cannot be sealed (`O_TMPFILE`) is refused through both.
- Shorter files, pages, ranges, bytes and types: a file short by a page, a byte and all of it; a guard a byte short and
  both bounds off; addresses past the end, at it, far past it and at the top of `u64`; start and end both off a page;
  a map that crosses the file's end or its last partial page; bytes at, past and far past the length; a type with only
  its maximum too large, a 32-bit one, one of one-byte pages a byte too large; an engine whose reservation and guard
  are both too large; a handler asked for on another thread during a call.
- One defect found and fixed: a store memory was made on an engine configured by another `DirectWasmtime` value (the
  slot of the asked host memory was per thread, not per value). The interface refuses it. The slot now names the
  creator asked, and only that creator takes it. Tests: a unit test of the creator, and a direct-crate test of an
  engine of another value (two values cannot be made through the trait, so it is not a suite case).
- The 30 operands run 64's generator left without a value now each get one of their type (another reservation, file,
  engine, type or creator, an empty buffer or view, bytes each flipped, a pointer a page on, flags emptied or all set);
  each `debug_assert` is planted negated and run in a debug build. 29 of 30 are caught. The one left is the address
  hint of the reservation's `mmap`: mmap(2) takes a non-null address only as a hint, and nothing here promises an
  address, so no value of it can change an outcome; it is a required argument of rustix's call and cannot be removed.
- MEASURED at `d63a0cadb`, Graviton, fresh clone: 268 plants (the check's 21, 10 seal plants, 21 condition, 10 swap,
  67 earlier hand plants, 139 generated), 254 caught, 13 duplicates, 1 survived (the hint above), 0 not compiled.
  Unplanted before and after: 174 passed, 0 failed; the debug build of the direct crate 58 passed, 0 failed. Repeats
  20 of 20 for the reservation tests, the unmapping test and the direct crate. cargo-mutants 27.1.0 over the file: 83
  mutants, 75 caught, 8 unviable, 0 missed. Bar all 0. The linter: 0 findings on the lines this run changed.

## X2, 2026-12-05 evening: the check's four survivors, and plants over the whole direct crate

No non-test code changed. The check of run 63 found four plants in older code that no test caught; each now fails a
test that states the right outcome.

- N17 (the module cache matching on the type alone): the code was right (the probe passed unplanted), the suite never
  asked one value for one type from two engines. New suite case: two engines configured alike each get a store memory
  over their own host memory, and a write through it reaches that host memory. A unit test also states that the cache
  keeps one module for each engine, not one for each ask.
- N19 (`memory64: true`): new suite case: a store memory has the type asked for, of 32-bit and 64-bit addresses and of
  one-byte pages (custom page sizes).
- N22 (the outer handler lost after a nested call): new suite case: inside an outer call, an inner call lends its own
  handler, then the outer one is lent again.
- N02 (Drop unmapping the length without the guard): a new test binary of its own (`unmapping_run.rs`, one test, so no
  other test maps addresses while it reads `/proc/self/maps`) states that no mapping of the reservation, guard included,
  is left after the drop.
- Plants generated over the whole of `implementation.rs` before its unit tests (`glue_plants.py`): every `&&`/`||`
  operand, every `if` condition taken and not taken, every `!`, every struct field and tuple constructor argument, every
  field assignment, every argument of a call to a function of the file or of the marked outside calls, every flag union,
  every pointer offset and every statement: 104 plants. Four survived the first round and are now caught: a module with
  no explicit page size (the one-byte-page case), the cache never filled (the unit test above), the file mapped write
  only and an own memory opened write only (the map now must show `rw-s` and `rw-p`).
- MEASURED at `2ca5ee6fd`, Graviton, fresh clone: 202 plants (run 63's 73, the check's 25, the 104 generated), 173
  caught, 29 duplicates of an earlier plant, 0 survived, 0 not compiled. Unplanted suites before and after: 169
  passed, 0 failed. The reservation tests, the unmapping test and the direct crate passed 20 of 20 runs each.
  cargo-mutants 27.1.0 over the file: 82 mutants, 74 caught, 8 unviable, 0 missed. Bar all 0. The linter: 0 findings
  on the lines this run changed.

## X2, 2026-12-05 later: a host guard shorter than its length

The check of run 62 found one weak test: with `new_memory` comparing the engine guard with the host memory's length
instead of its guard (its M04), every suite passed, since every test's host memory had a guard as long as its length.

- The conformance case now uses a host memory of two WebAssembly pages with a guard of one: an engine reserving two
  pages with a guard of two gets no memory, and the same engine with a guard of one does.
- Siblings, generated from the code (`swap_plants.py` in the run's evidence): every comparison operand that is a field
  is swapped for each other field of its type reachable from its path, and every parameter for each other parameter of
  its type: 10 plants. The three comparisons of locals are swapped by hand: 3 plants. The unit tests' host memories
  now differ in length and guard, and one table states each bound of `new_memory` alone, with the minimum, maximum,
  reservation and guard each told apart.
- The rest of the check: an own memory's inaccessible part is read from `/proc/self/maps` and must be the rest of its
  reservation, then exactly the engine's guard (its M32 and M33); a store memory's capacity is its host memory's
  length, not the length with the guard (its M26).
- MEASURED at `d2f895b5d`, Graviton: 73 plants (10 swaps, 3 local swaps, the check's 39, the 21 condition plants), 73
  caught; M04 fails `store_memory_past_its_host_memory_is_refused` (suite.rs:346) and the bounds table. Unplanted
  suites before and after: 163 passed, 0 failed; the reservation tests and the direct crate 20 of 20 runs each.
  cargo-mutants 27.1.0 over the file: 82 mutants, 74 caught, 8 unviable, 0 missed. Bar all 0. The linter: 0
  findings on the lines this run changed.

## X2, 2026-12-05: every guard of the direct crate tested

The check of run 61 found three guards with no test: `new_memory` refusing an engine reservation (C20) or guard (C21)
larger than the host memory's, which the `MemoryCreator` SAFETY note relies on, and `map_file` refusing a part-page
end (C14). His main `158bf240f` is merged (`aa0645391`); the three folders of his are byte-identical to it.

- Conformance states each refusal: an engine reserving one page more, or with a guard one page larger, gets no
  memory (the same host memory and type with the fitting engine does); `0..1`, `0..page+1` and an offset whose end
  passes `u64::MAX` give `EINVAL`. The interface now promises the first two, and `type Bytes` requires
  `VolatileBytesMut`, since every caller writes.
- Every condition the file's SAFETY notes rely on is planted from the code (`condition_plants.py` in the run's
  evidence): 21 terms, 21 plants, 21 caught (MEASURED at `9592b5779`). Not planted, with the reason: 2
  `debug_assert`, 3 conversions that cannot fail on a 64-bit host, 2 patterns.
- Checks whose removal nothing could see are gone and left to the kernel, as mmap(2) documents: a length of no bytes,
  a start or an offset not whole pages (EINVAL). The range check is one function, `range`, shared by `map_file` and
  `bytes`. `open` refuses a length past the reservation, which covers an own memory's growth.
- Guards that wasmtime's calls never reach today (a store memory grown past its length; a memory of another type
  while a host memory waits; an absent maximum or reservation) keep their checks and get unit tests that call the
  creator and the memory directly.
- New direct tests: the guard after a host memory is private and reserves no swap (`/proc/self/smaps`), so the
  check's C23 and C24 are caught; an own memory grows only inside its reservation; an own memory larger than the
  reservation is made whole; a guard past the address space is refused.
- cargo-mutants 27.1.0 over the whole file: 82 mutants, 74 caught, 8 unviable, 0 missed. The check's plants: 25
  apply and all are caught; C13, C15 and C16 name code that is gone.

## X2, 2026-12-04 evening: copies between views of guest memory

His main made `VolatileBytesMut::copy_from` required; `DirectBytes` and the executor's `WasmtimeBytes` had none, so
the executor suite did not build (E0046). His main `6e3d8f3f3` now holds his implementations and is merged
(`02e477a81`); every file beside an `interface.rs` of his is byte-identical to it (106 files, 0 differ, MEASURED).

- `DirectBytes::copy_from` forwards to the pointer bytes' copy (his `memmove`), which allows overlapping views: no new
  `unsafe`. `WasmtimeBytes::copy_from` reads the source into a buffer before writing, so overlapping views of a guest
  memory copy as the interface states; the buffer is bounded by the view's length.
- Tests state the count and every byte against a reference that shares no code with the copy (the memory file read
  through the file for the direct crate; a closed form of the numbered bytes for the executor, across window 0's end):
  disjoint views, overlap toward the end and toward the start, two views of the same bytes (one value cannot be both
  `&mut self` and `&Self`), each end, offsets past either end and at `u64::MAX`, `usize::MAX` and zero length.
- cargo-mutants 27.1.0 over the whole of `direct/implementation.rs` first missed 10 older mutants. Each is now caught
  or its code is gone: the flag `|` (identical to `^` for disjoint flags) is `union`; the empty-range test of
  `map_file` is left to the kernel (mmap(2): EINVAL for length 0); a host memory needs a maximum within its length,
  which covers its minimum; new tests state a part-page length or guard refused, an empty and a reversed range
  refused, the last page mapped, a memory with no maximum refused, a refused memory leaving its host memory to no
  later memory, and the reservation unmapped once its last holder drops (`/proc/self/maps`).
- Final counts (MEASURED at `f09a8767b`): direct, 81 mutants, 73 caught, 8 unviable, 0 missed; the changed lines of
  `space.rs`, 2 caught. Generated plants: 26 for the direct glue (one per argument and result), 20 for
  `WasmtimeBytes::copy_from` (one per use of each number, the source, each method and the result): 45 caught, 1 not
  compiled (the borrow rules refuse a view as its own source).
- The plants of runs 59 and 60 and the check's, run against the executor suite and the translator suites: width 42,
  order 6, run 59's 19 that still apply and its 23 on `full/proof.rs` as at `0aee97a17`, the check's 22. The executor
  suite caught 1 (O11); the generators caught all but T03, N15, and O03 and O04 (whose code is gone). T03 and N15
  stand as equivalent, as the checks read them.

## X2, 2026-12-04 afternoon: the width class planted from the code

The check of run 59 found A05: in `step_value` the `narrow` test with its S32 arm dropped survived every suite, so an
immediate step under a signed 32-bit count was read as all 64 bits (a lost proof, not an escape). The morning's
"every width decision" was wrong: that `narrow` was not planted. Now the class is generated from the code
(`evidence/run60/width_plants.py`): every place `full/proof.rs` matches on a `Domain` or a width, 15 places, the same
count as a grep of the three forms (`matches!` on a domain or bits, `bits == U32_BITS` or `U64_BITS`, `match` on a
domain or a bits pair). One plant per arm dropped and per member added: 39, plus 3 for the region's fallback domain.

Code changes in `full/proof.rs`, each general:

- `Domain::bits` gives the width a domain reads; every "is it 32 bits" question asks it, so the S32 and U32 arms are
  written once. The step's rule is the width alone: all 64 bits, then the low 32 sign extended when the width is 32,
  for an immediate and a register alike. The separate immediate-only guard is gone.
- A moving region's lower address is picked by the step's sign bit (`i64::MIN`), with no bare 0.

Rows added in `full_runs.rs`, each stating the value by ARM64 or x86-64 meaning: ecx from 1024 by `add ecx,
0xFFFFFF00` while above 0 signed (four turns: proof holds from 32 below the page end, fails a byte higher); x5 by a
register step of 2^32 + 1 while below 4, unsigned and signed (one turn; the step is above the largest, so the proof
fails); a moving 64-bit index from -32 (four loads below x4; the proof holds).

Plants (MEASURED, each applied alone, built and run; generators shape and full_runs, then every translator suite):
at `8f4089b5c` 41 of 42 caught by a generator; the survivor, `bits() == U32_BITS` of the moving index's end check
with U64 added, is caught by the negative index row (job `xw60-fin`). At `e78569a55` all 42 again (jobs `xw60-f0`,
`xw60-f1`) and 6 plants of the sign-bit pick (`order_plants.py`, job `xw60-ord`): caught 6 of 6. The check's own A05
and A06, applied to `full/proof.rs` as it was at `0aee97a17`: A05 now fails the new x86-64 row (planted
`(Finished(0), 1)`, stated `(Finished(0), 0)`); A06 is caught by the rows it was caught by before.

cargo-mutants 27.1.0 on `full/proof.rs` at `e78569a55` (job `xw60-mu`): 149 mutants, 131 caught, 18 unviable, 0
missed. The bar at `e78569a55` (job `xw60-bar3`, his staged volatile-bytes patches applied for building only): FMT 0
for all 6 packages, CLIPPY 0 (translator, guest-cpu, arm64, x86), CLIPPY_SHAPE 0, TRANS 0, TT_LIB 0, TT 0 (full_runs
55 passed), RANDOM 0. The linter (reviewable-rust da55b9d7): 0 findings on lines changed since `505aead0e`, the
last run's `i64_const(0)` among them.

The executor suite does not build on this branch: his `VolatileBytesMut::copy_from` has no implementation in
`wcontainers-wasmtime-direct` (E0046) even with his staged volatile-bytes patches applied (job `xw60-bar3`: CHECK
volatile-bytes 0, pointer 0, wasmtime-direct 101, executor-wasmtime 101). So no plant ran it; the translator suites did.

## X2, 2026-12-04 morning: every width flag and both table-end checks planted

The check of run 58 found two survivors in translator code: M13, the `wide` argument of `moves` for the index planted
false (an index moved by a 32-bit add was proven as a fixed 64-bit step: an escape), and CT10, the table end checked on
a range's low end (an escape on a host that places another window right after the page past window 0). Both now fail
stated rows (MEASURED, `evidence/run59/plants.py`, jobs `xw59-qa` and `xw59-qd` at `52d6eb88d`): planted, M13 faults
without registers where a checked fault at the wrapped address is stated; CT10 finishes where a checked fault in window
1's second page is stated.

Code changes, each general:

- `full/proof.rs`: an index is read wide unless its domain is U32 or S32, and a 32-bit guard bounds it only then (no
  arm for S64, which no index has). A moving region's lower address is chosen by its step's sign (the last turn is
  never before the first), its higher one is their sum less it; the separate signed maximum is gone.
- `translator-test/src/runner.rs`: `Machine::with_address_windows` and `set_window_place` make a host with address
  windows placed anywhere (window table at `PERMISSIONS_AT`, permission table after it); the engine reserves
  `LARGEST_MEMORY_BYTES` (2^32 plus one WebAssembly page) so compiled code reaches past 4 GiB.

Rows added: a 64-bit index (`ldrb [x4, x6]`, `ldr [x4, x6, lsl #3]`, `sxtx #3`, and x86-64 `[rdi + rsi]`) moved by a
32-bit and by a 64-bit add; a base moved by `add w4` from 2^32 above the page; a 32-bit guard on an index read as 32
bits (zero and sign extended) that a 64-bit load sets; a window host whose window 2 sits right after the page past
window 0, with a loop from window 0 into window 1; a unit test of both tables' layout with windows.

Plants (42, each applied alone, built and run; the generators first, then every translator suite and the executor
suite): every width decision (24: both arguments of `moves`, its guard, the bounded index's 32-bit guard, the counting
exit's guard, the 32-bit index end check), the new order code (15) and the table-end checks (3: the proof's, and the
sibling in `keep_pages`, the kept run's end on its first page or one short). 39 are caught by a generator. Three
survive every suite and are equivalent (READ): O03 and O04 (`step < 0` as `step <= 0` or `step < 1`) differ only at a
step of 0, where the first and last addresses are equal; T03 (the kept run's 8 bytes ending one page later) reaches at
most the page past window 0, which the contract makes the next window's first page in bytes and table byte (as CP05).
cargo-mutants on `full/proof.rs` at `52d6eb88d`: 146 mutants, 127 caught, 19 unviable, 0 missed.

His main moved to `6f964f331` during the run and is merged (`aa1da4c3e`). It adds `VolatileBytesMut::copy_from`
with no implementation in `crates/volatile-bytes` (its own `ref_cell`), so on it `wcontainers-volatile-bytes`, and with
it the translator tests and the executor, do not build (MEASURED, job `xw59-bm`: E0046). The translator crates build
and pass there.

His main is still `850e27cfe` (MEASURED, fetched from his checkout), an ancestor of this branch; all 92 files of his
interface folders are byte-identical to it (MEASURED). Changed: `full/proof.rs`, `translator-test/src/runner.rs`,
`translator-test/tests/full_runs.rs`, and one test in `executor/implementation/wasmtime/tests/windows.rs`.

The check of run 57 found three constants with no plant whose plants let guest memory be reached unchecked: the U32
and S32 domain maxima one higher (K01, K02) and the 32-bit not-equal mask cut to 31 bits (K10). Each now fails a
stated row (MEASURED, its own `plants.py`, job `xw58-pc` at `129d253b4`): planted, the run faults without registers
where a checked fault with one failed proof is stated.

The class (`evidence/run58/plants.py`, 106 plants, each applied alone, built and run): every value of
`Domain::bounds` one more, one less and the neighbouring domain's; `MAX_STEP`, `MAX_TURNS` and the bounded index's
reach limit; `U32_BITS` and `U64_BITS`; both 32-bit masks; the bounded index's least value; the tables of domains
(comparison, extend, step, base); the steps table and the steps read ahead; the inclusive move and the turn added;
the page shift at the table end and in the page walk; `WINDOW_PAGES`; the table check. 100 fail a test at a stated
value (99 a generator, CT11 the executor suite). Six survive every translator and executor test (READ, each argued):

- CD07, CD10: a 64-bit index extend or a base read as S64 rather than U64. Every reader on that path (`read`,
  `step_value`, `moves`, the 32-bit end check) treats the two alike.
- CP05, CP06: `WINDOW_PAGES` one more or less. One more admits only the page past window 0, whose byte and memory the
  contract makes the next window's first page; one less sends window 0's last page the slow way, same answer.
- CT06: the table end accepted as a last byte (R29 of run 57, same argument).
- CT10: the table end checked on the low end. The walk from a low end inside the table stops at the zero byte after
  it, and with windows at the bytes after window 0's first spill page, which the wasmtime space leaves zero (READ,
  `space.rs` `show_spill`). A host whose spill bytes allow access would turn this into an escape; no host here has
  one, so no test can state it. The new window test states the fault where window 1 allows nothing.

Code changes in `full/proof.rs`, each general:

- `MAX_ADDRESS` is gone. The table check now reads the range unsigned: the low end must not be above the high end
  (a range that wrapped past 0) and the high end must lie in the table. As the turns move an address by at most 2^60,
  every range that crossed 0 or 2^63 is refused. Its plants were equivalent at one more and one less.
- The bounded index's upper limit `i32::MAX` is gone; the reach test is `max > MAX_STEP >> shift`, which cannot
  overflow. A guard below 0 still gives no bound (the new row `cmp x6, #0`, `b.hs` states it).
- `moves` takes whether the read is 64 bits, not a domain; a narrow step is read at 32 bits signed, else at its domain.

Rows added (all held on their first run): each domain end exactly and one past, at 32 bits (wrapping, the loop never
stops) and 64 bits; 32-bit counts crossing 2^31 and 0; 32-bit not-equal distances 3, wrapped, and 2^31 + 4; rising
32-bit indexes to 2^32 - 1 and 2^31 - 1 and one past; guards below 1 and below 0; an x86-64 guard at 2^21 and 2^21 + 1;
a narrow register step of 2^32 - 1 at 32 and at 64 bits; a base moved by `add w4`; a range from 16 below 0; the end of
the table with the bytes after it allowing everything (the runner keeps a table's worth of bytes there and
`fill_after_the_table` sets them; its unit test states which).

Also run (MEASURED): the 129 plants of run 57 at `129d253b4` and `c23879190`: 114 caught by a generator, S01 caught after
the new 64-bit step row (`1b536fca0`), 12 no longer apply (code removed, or re-planted above as CT04 to CT12), N14 and
N19 survive as before. cargo-mutants 27.1.0 over `proof.rs`: 144 mutants, 143 caught or unviable in phase 1, the last
(`windows` field) caught in phase 2; over `fill_after_the_table` 5 of 5 caught; three hand plants on the runner's new
layout line all caught. The bar at `129d253b4` (job `xw58-bar`): every step 0; call cost 14.95 ns.

## X2, 2026-12-03 evening: a hand plant for every Wasm-builder term of the loop proof

His main is still `850e27cfe` (MEASURED, fetched from his checkout), an ancestor of this branch; all 92 files of his
interface folders are byte-identical to it (MEASURED). Only `full/proof.rs`, `translator-test/src/runner.rs` and
`translator-test/tests/full_runs.rs` change.

The check of run 56 found four ways for guest memory to be reached unchecked that no test stated. Each now has a row
that states the right value from ARM64 meaning, and its plant fails that row (MEASURED, gen=101):

- C05, the below ceiling made a floor: steps of 3 whose distance is not a multiple of the step, below and above, in
  and out, counted first and after (`every_counting_exit_relation_and_step_ahead_tests_exactly_its_turns`).
- C06, no domain check on the last value: `a_counter_that_would_wrap_gets_no_proof` (down by 3 from 5 above 1 at 64
  and 32 bits, up by 3 to just below 2^32 - 1).
- C14 and C15, a signed guard and a 32-bit guard on a 64-bit index trusted: the index -1 and 2^32 stored before the
  loop, so the access is checked and faults at x4 - 8 or x4 + 2^35 (`every_index_bound_covers_exactly_its_values`).
- C18, the sign extension of a narrow constant step: `a_narrow_constant_step_counts_as_its_32_bits_x86_64`
  (`add ecx, 0xFFFFFFFF` with a 4-byte and a 1-byte immediate).

The check's own five plants (its `plants.py`, applied alone at `77d4d3b4f`, job `xw57-p3`): 5 of 5 caught at a stated
value; planted, the runs finish or fault without registers where a checked fault is stated.

The class: `evidence/run57/plants.py` has 129 plants, one per guard, per branch and per arithmetic term of every
Wasm-builder call in `proof`, `turns`, `region`, `read`, `step_value`, `within` and `pages_allow`, and of the Rust
guards there that cargo-mutants does not change (match patterns, `if` conditions, `?` exits). Each was applied alone,
built and run at `1f447b61b` (jobs `xw57-p1` to `p5`): 126 fail a test at a stated value (123 a generator; R30
and R32 a generator after their texts were fixed for the moved table bound; R31, the table bound taken without
windows, the executor suite, which runs with address windows). Three run every translator and executor test and
survive, each equivalent:

- N14 and N19, the not-equal arm's remainder and division made signed (READ, `turns`): at 32 bits the distance is
  masked to 0..2^32 - 1, so both signs agree; at 64 bits a distance at or above 2^63 is refused either way (unsigned it
  gives at least 2^39 turns, signed a negative count, both at or above `MAX_TURNS`).
- R29, a last byte exactly at the table's end (or window 0's) accepted (READ, `contract.rs`): the page it then reads is
  the byte after the table, which the contract makes zero, or with address windows the byte of the first page past
  window 0's place, which the contract makes the next window's first page. Either way the answer is the same.

Rows the plants asked for (all stated by hand and held on the first run, except one noted below): the largest step and
one more, up and down, for not equal, below, above and a moving base; a step of 0 for each relation; exactly the most
turns and one more; a counter that never meets its bound or steps away from it; a counter past its bound by less than a
step (proven, one turn) and by a step or more (refused); counters and bounds outside the domain (2^64 - 1, 2^64 - 5);
32-bit bounds with the top half set, from 2^31, and up to 2^32 - 1; guards at most 3 (signed and not), a guard on an
index 4 at the entry, a 32-bit guard in the block after the 64-bit load; a fixed index of 1 with a moving base, an index
moved before its load, a 64-bit index moved by 2^32 + 1 read as 32 bits, two loads through one base with the higher
first; an exit under equal, a base and an index both moving, a base moved in an inner loop; addresses 2^44 above and
below the stack, 8 below 0 and 4 below 2^63. One run was not stated: from 8 bytes below the allowed page, the higher-
first group run fails the proof twice (MEASURED); no document says that code which checks each access proves the loop
again, so `a_group_proof_covers_its_lowest_access_from_the_first_turn` states the stop alone.

`no_proof_reads_beside_the_table`: the runner gains `fill_before_the_table`, which sets the unused bytes between the
thread state and the permission table (with address windows the window table ends there, READ `contract.rs`); with
them all ones, proofs from 4 below 2^63 and 8 below 0 are still refused, and one from address 0 holds. Its own unit
test states exactly which bytes it writes.

`full/proof.rs`, each change general and with no special case:

- The page check reads one table byte a page. The eight-at-a-time path had two equivalent cargo-mutants survivors
  (`PAGES_PER_LOAD - 1`) and saves nothing a test or a guest can see. Its test is now
  `a_proof_tests_every_page_for_its_access`.
- The ordered arms work out the turns as the rounded-up steps to the bound with no branch for a counter already past
  it: past by less than a step is one turn, as before; past by a step or more is now refused (it runs one turn anyway).
  The branch's two plants (N14, N15 of the last check) were equivalent.
- The entry check of the counter and the bound applies at 32 bits too (it always holds there), and a step is read as 32
  bits exactly when its domain is (no caller reads a 32-bit change at 64 bits, READ `versioned`, `counting_exit`).
- The table bound comes from `Table::push_pages` instead of a copy of its window branch.

cargo-mutants 27.1.0 at `1f447b61b` (job `xw57-m`): `full/proof.rs`, 144 mutants, 124 caught and 19 unviable by the
tests that reach the proof; the one left (the `windows` field of the table deleted) is caught by every translator and
executor test. The new runner function: 3 mutants, 3 caught by its unit test (MEASURED). The bar at `1f447b61b` holds: fmt 0 in all 6 packages, clippy 0 (and on the test files and the runner's unit
test), the translator, the translator test library, the translator suites, the random and the executor suites 0;
`full_runs` 41 passed; 14.97 ns per call and return (MEASURED, job `xw57-bar`). The last commit changes three test
summaries only; its first pass is clean (job `xw57-b`).

The linter (reviewable-rust `da55b9d7`) on lines this run added: 4 doc findings in `full_runs.rs`, now fixed; 3 in
`proof.rs`, branch depths written as numbers as every other branch there (56 findings of that kind in the file before).

## X2, 2026-12-03: the whole loop proof under cargo-mutants

His main `850e27cfe` (the capability table's constructor and failure types, the channel and memory capability table
interfaces) is merged (`b072f200b`, no conflict); all 92 files of his interface folders are byte-identical to it
(MEASURED, a `git diff` per file). Nothing under `crates/executor` and no translator source came with it.

New tests in `full_runs.rs`, every value worked out by hand from ARM64 meaning and the proof's documentation before
the run (MEASURED, jobs `xw56-f`):

- `every_counting_exit_relation_and_step_ahead_tests_exactly_its_turns` gains signed inclusive rows: `b.le` and `b.ge`
  counted first, `b.gt` and `b.lt` out counted after, each with the counter crossing 0.
- `only_a_counting_exit_outside_every_inner_loop_bounds_the_turns` (for speed: for size a loop with a loop inside has
  no copy): the exit in the outer loop's own block is proven, the one inside the inner loop is not (the check's N13).
- `every_counter_and_bound_kind_gives_exactly_its_turns`: a bound in a register on either side, a bound that moves
  too, 32-bit counts at 32 bits (unsigned and signed) and at 64 bits, counters at 2^40 and -2^40, not-equal counts from
  -4 and by steps of 4 down, a base moved by a register, a moving 64-bit index, a counter a write-back load sets, two
  loads through one base.
- `every_remaining_step_kind_gives_exactly_its_turns`: a not-equal count by 4 up, a 32-bit count wrapping to 0, a count
  below 16 by 4, a moving base with a fixed index, a 64-bit count by a step of 2^32 + 1 compared at 32 bits, and a base
  moved by 2^32 + 8 (no proof; the checked load faults 2^32 + 8 above).
- `every_index_bound_covers_exactly_its_values`: byte and 4-byte loaded indexes, guards below 4, at most 2^21 (exactly
  the largest step) and at most 2^22 (past it), a guard on another register, a guard after which the index is set
  again, a guarded loop at the very start.
- `a_proof_asks_each_page_for_the_access_it_makes` (loads and stores on the code page),
  `a_proof_tests_eight_pages_at_a_time_for_its_access` (eight read-only pages, then the eighth allowing nothing),
  `an_access_through_a_segment_has_no_proof_x86_64`.

One run was not stated: two loads through one base started a byte past the top gives 2 proof failures (MEASURED); the
second comes from the group check leaving and re-entering, which no document states, so the row keeps the other three
runs.

`full/proof.rs`: the entry address bound is now `-MAX_ADDRESS..=MAX_ADDRESS`, as its comment says, not `MAX_ADDRESS - 1`
at the top. Any address that far up is past the page table, whose check fails it next, so nothing a guest sees changes.

Plants (evidence `run56/plants.py`, 12, each alone, built and run at `135f7da28`, jobs `xw56-qa`, `xw56-qb`): the
inclusive bound dropped for signed domains, its sign swapped for them, and dropped for each of the four signed rows
alone; the ARM64 conditions 10 to 13 with inclusive flipped; N13 and its reverse. 12 of 12 fail a generator at a stated
value, each signed row by the plant aimed at it (MEASURED).

cargo-mutants 27.1.0 over all of `full/proof.rs` at `f58fae2eb` (job `xw56-m3`): 150 mutants, 128 caught, 19 unviable,
3 missed. At `3e456455f` with every translator and executor test (job `xw56-m4`): `558:34` (`2 * MAX_STEP` made
`2 + MAX_STEP`) is caught by the new row. The two left are at `884:48`, `PAGES_PER_LOAD - 1` made `+ 1` or `/ 1`: both only
need more pages left before the eight-at-a-time load, and the page-at-a-time path tests the same bit of the same pages,
so every answer is the same (READ: `pages_allow`). They are equivalent; no test can tell them apart (each ran every
test and survived, 852 s and 1109 s). Dropping the eight-at-a-time load would end them but costs speed for no safety,
so it stays.

The bar at `f58fae2eb` holds: fmt 0 in all 6 packages, clippy 0, the translator, the random and the executor suites 0,
`full_runs` 31 passed; 14.98 ns per call and return (MEASURED, job `xw56-b`).

The linter (reviewable-rust `da55b9d7`) on `crates/translator-test` found 155 in `full_runs.rs` before this run, all
about doc summaries (length, one line, one sentence, repeated, starting with the name) and 5 constants defined twice.
Every item of the last two runs now passes: 0 findings after line 2170, 101 left, all in older items (MEASURED, job
`xw56-l`).

## X2, 2026-12-02 evening: the steps rule with blocks placed out of turn order

His main `27a4e47dc` (the volatile-bytes subtrait and the sink and source errors) is merged (`01beab50f`, no conflict);
all 104 files of his interface folders are byte-identical to it (MEASURED). The bar holds at the merge (job `xw55-m`).

The check found every loop of the steps-rule test placed in turn order, so a rule by address passed: E10 (the counting
exit reading the rule at the count's own block) and E12 (the counting exit's block dominating any latch, not all) ran a
last load unchecked. `full_runs.rs` now has three tests, every value worked by hand before the first run, all holding
on it (MEASURED, job `xw55-f2`):

- `every_steps_rule_use_goes_by_the_turn_not_by_the_placing`: 12 loops whose placing differs from the turn: the move
  placed after the access it comes before, the access placed after the move, two ways with the move placed first; the
  count placed after its comparison, the comparison placed after its count (the check's probe), the only way back
  placed first, the count after a way back placed first; the count placed before a way back that skips it; the
  counting exit placed before and after a way back that skips it (the second is the check's E12 probe); a count on one
  way of the turn placed before and after the comparison. Each states the stop and the proof failures at both bounds,
  or, with no proof, the checked fault at `STACK` from `STACK` less 40 and less 48.
- `every_counting_exit_relation_and_step_ahead_tests_exactly_its_turns`: below, at most, above, at least (unsigned),
  below and above (signed), counted before the comparison, and two counted after it, at both bounds.
- `every_moving_32_bit_index_bound_tests_exactly_its_turns`: a moving index zero extended and sign extended whose last
  value is the lowest of its kind (proof holds, both bounds) and one less (the proof fails, the checked load faults at
  the wrapped address).

Plants (evidence `run55/plants.py`, 16, each alone, built and run at `8b0eee24d`, jobs `xw55-q0` to `xw55-q3`, the
unplanted generators passing first): dominance swapped for address order at each arm of the rule, at both arms, at the
counting exit's block, at the latch guard and at all four; E10, its sibling at the access (G01) and E12; the 32-bit
index guard short to 0, short plus 1, and dropped; the below/above step ahead to 0 and plus 1; the inclusive bound
dropped and its sign swapped. 16 of 16 fail a generator at a stated value (MEASURED). Under E10, A01, A03, A05, A06,
E12, E13, E14, E15, G01, I01 and I02 a run finishes, or traps unchecked, where a checked fault is stated: real escapes.

The bar at `8b0eee24d` holds: fmt 0 in all 6 packages, clippy 0, the translator, the random and the executor suites 0,
`full_runs` 24 passed; 14.97 ns per call and return (MEASURED, job `xw55-b`). Only test code changed, so cargo-mutants
has no file to mutate.

## X2, 2026-12-02: the loop proof's steps rule over several blocks

The check found the steps rule's two arms for a register moved in another block (`full/proof.rs`, `steps`) pinned by
nothing. `full_runs.rs` now has `every_steps_bound_of_a_loop_of_several_blocks_tests_exactly_its_bytes`: the smallest
ARM64 loops of two and of three blocks with the base moved before its access, after it, and on another way of the turn
(a loop of four blocks), and with the counter moved before its comparison and after it, each with the stop and the
times the proof failed stated at the last and first byte the proof covers and a byte past each. Every value was worked
by hand before the first run, and all held on it. `a_counter_one_way_back_skips_bounds_no_turns` states that a counter
one way back skips gives no proof, so the sixth load faults at `STACK`.

Plants (evidence `run54/plants.py`, 22, each alone, built and run at `6f9231cfa`, jobs `xw54-p0` to `xw54-p2`, the
unplanted generators passing first in each): every value and guard of the rule's four arms, and every value and the
latch guard of the counting exit's arms. 22 of 22 fail a generator at a stated value (MEASURED). The swap of the two
arms (D01) runs the last turn's load unchecked: a load a byte past the proof finishes where a read fault is stated.

The group-start plants u02 (a byte up or down on every group access's start) are equivalent, as a reader can check in
`checks` in `full.rs`: `start` is made in one expression for every access, `after` and so `moved` do not read it, so
every start and `end` move by the same byte; they are used only in `hi.max(end) - lo.min(start)` and in `from: lo -
first_start` and `len: hi - lo`, all differences in which the byte cancels, and nothing else leaves the function. Run
over the benchmark set and busybox, musl, ripgrep and git at every look-ahead (727 modules), u02 up, u02 down and P14x
emit byte-identical modules, while a control plant (u04, a group's after a byte up) changes 166 (MEASURED, job
`xw54-o2` at `c09c7cdad`).

The bar at `c09c7cdad` holds: fmt 0 in all 6 packages, clippy 0, the translator, the random and the executor suites
0, `full_runs` 21 passed; 14.95 ns per call and return (MEASURED, job `xw54-b`). Only test code changed, so cargo-mutants
has no file to mutate.

## X2, 2026-12-02: the bound generator covers ARM64 and the loop proof

The check found the stack pointer access's write-back term pinned by nothing on ARM64: placing a post-index access after
its move (C01) or doubling a pre-index move (C04) passed every suite, and an ARM64 pair store then wrote a page that
allows nothing. The cause was that the generator was x86-64 only. `full_runs.rs` now has
`every_frame_and_group_bound_holds_on_both_sides_of_its_byte_arm64`: for every place a frame or group bound is made,
joined, shifted or compared on ARM64, and every way an access through the stack pointer or a group's base is placed
against one (pre and post index, moving down and up, accesses wider than their move, the check's two probes), the
smallest ARM64 function at that bound, with the site counts, the stop and the leave count stated on both sides. The
emitted generator gains ARM64's frame and group check bytes, and `every_proven_region_bound_tests_exactly_its_bytes`
states where a loop proof's region starts and ends for post-index, pre-index and moved-first bases. ARM64 has no red zone
and keeps its return address in a register, so the arms for those stay x86-64's (`shape.rs`).

The plant list (evidence `run52/plants.py`, 112 plants) adds the check's C01 to C04, a one-byte move each way and a swap
of `ahead` and `behind` at every use, and the loop proof's region bounds in `full/proof.rs`. Equivalent plants, with
the reason no value can exist: a constant added to every group access's start (`+ ahead ± 1` in the group's start)
moves all of a group's bounds together, and groups are compared only as spans and as offsets from their first access;
P14x (a skip that also needs `hi >= 1`) holds whenever the skip's bottom test does, since a frame reaching below the red
zone was made by a check over that move, whose top is above the stack pointer; M11 (the span from the group's old
bottom) differs only for a group longer than a page, which the emitter refuses (`permission_exact` asserts it), so no
translation exists to compare.

Result at `83f116bb2` (MEASURED, jobs `xw-p520` to `xw-p523`, the unplanted generators passing first in each): 108 of
112 plants fail a generator at a stated value; the meeting frame's bottom a byte down and top a byte up (w02, w03), which
never settle where two ways meet, fail the ARM64 generator alone at a stated value (a load a byte past the frame runs
unchecked where a fault is stated); the two group-start plants above survive every suite, as equivalent. The check's
C01 and C04 are caught by the post-index and pre-index pair rows (the probe's store finishes where a write fault at the
frame's top is stated). The bar at `83f116bb2` holds: fmt, clippy, the translator, random and executor suites 0; 14.98 ns
per call and return (MEASURED, job `xw-b52`). Only test code changed, so cargo-mutants has no file to mutate.

The check's plant P03 (the join's bottom a byte low) survived. One generator now covers every place in `full.rs` where a
frame or group bound is made, joined, shifted or compared: `shape.rs`
`every_frame_and_group_bound_holds_on_both_sides_of_its_byte_x86_64` (23 bounds, the sites on both sides of each byte)
and `full_runs.rs` `every_emitted_frame_and_group_bound_tests_exactly_its_bytes` (6 bounds of the emitted checks, run
with the byte past them on a page that allows nothing). 86 plants, a one-byte move each way of each place, are all
caught by the generators at `662be0d19` (MEASURED, jobs `xw-r500` to `xw-r503`); two of them (the meeting frames'
bottom down, top up) never reach a fixpoint and are stopped at 900 s.

The generator found a real bug: a stack pointer access of an instruction that moves the stack pointer before its access
was measured from the moved stack pointer, but x86-64's push and call give their addresses from the one before. A push of
`[rsp+33]` under a frame ending at 40, and a call's return address under a frame ending a byte below the stack pointer,
went unchecked. `53bfceb73` measures every stack access from the stack pointer before the instruction, with its write
back before it (ARM64 pre-index gives the same answer). The skip of a move down the frame already reaches compares only
the frame's bottom now: its top was never decisive (the check's P14), and a skip keeps the frame as it is.

cargo-mutants 27.1.0 over this run's diff of `full.rs`: 22 mutants, 19 caught, 2 timeouts, 1 unviable, 0 missed
(MEASURED, job `xw-m50/20261201-235431-493437`, unplanted pass 0 first). The bar at `662be0d19` holds: fmt, clippy, the
translator, random and executor suites 0; 14.96 ns per call and return (MEASURED, job `xw-c50`).

## X2, 2026-12-01: the frame and group checks stated at their edge bytes

The check's plant F1 (the frame guard `lo <= high + 16`) survived: a known frame a few bytes above a check joined it
across bytes nothing tested. `shape.rs` `a_frame_a_gap_above_a_check_stays_apart_from_it_x86_64` states the sites for
gaps of 0, 1 and 8 bytes (0, 1, 1). Every sibling bound that decides what is known of the stack or of a group got the
same plant, widened by one byte (17 plants, `c01`..`c17`); new tests in `shape.rs` and `full_runs.rs` state each edge
byte. All 19 plants are caught at `0ba426d56` (MEASURED, job `xw-b47/20261201-180918-1416952`). The join keeps the
check's low (`b9ce55207`): a probe asserting `lo >= low` in place ran every suite with no failure (MEASURED, `p00`).

## X2, 2026-11-30 (day): his main 23314f382 merged, the frame join tested, full.rs at 0 survivors

His main `23314f382` merged (`d0ca077b5`, no conflict); every file beside his `crates/*/interface.rs` is byte-identical
to it (MEASURED, `git diff --quiet` per file, 0 differ). His new `VolatileBytes` (reads by array, writes in
`VolatileBytesMut` through `&mut`, no sink or source methods) is followed in `419589f0c`: `DirectBytes` and
`WasmtimeBytes` implement both traits (an array is read or written only when all of it lies inside), the executor and
wasmtime suites write through mutable views, and a sink or source now takes the view. `crates/wasmtime/interface.rs`
still bounds `Bytes` by `VolatileBytes` only, so its suite asks `VolatileBytesMut` where it writes (an owner file, not
changed). `0f16459e7` runs the volatile bytes suite on `DirectBytes` too (16 tests).

The frame join (`full.rs` `a.max(c) < b.min(d)`) is reachable, against what the last run said: the check's probe is now
`shape.rs` `frames_that_only_touch_where_ways_meet_leave_nothing_known_x86_64` (two ways whose frames only touch; the
load after the join needs no check of its own, 0 sites). Both survivors (`true`, `<=`) fail it (plants MEASURED).

The frame check's upper half (`hi >= low`) is unreachable and removed (`00642e098`), with the reason at the code: every
known frame reaches up to at least the red zone's bottom (a check reaches the stack pointer or above, a move up keeps
only what stays above that bottom, a join keeps what both reach) and a check reaches below it. A probe that asserts it
in place ran the whole translator and executor test set without one failure (MEASURED, plant `u00`).

`AfterStop::Continue` is gone: every stop that carries on in place forgets the kept runs of pages, as any stop may change
the table (the general rule; the check's f04 and f05 planted the other choice at a system call and after a raised
stop, where no kept run exists today). The resets sit inside the stop branch, so the hot path is unchanged: CALL COST
15.01 ns, as at the last tip.

Left as stated reasons, not tests: d01 (the old "a call leaves nothing dirty" special case) and s02 (a case inside the
piece also counted elsewhere) change no result; d01 only skips write backs after a call, which the general rule keeps,
and s02 only adds an unused block and lookup way out (MEASURED survived, plant runner).

Mutation (cargo-mutants 27.1.0, ARM64):
- whole `full.rs` at `73b86588d` (job `xw-mut/20261130-104218-4036886`, 8 h): 653 mutants, 552 caught, 64 unviable,
  37 timeouts, 0 missed.
  The 37 again with a 1500 s limit (job `xw-mut/20261130-185546-1730330`, tree `0f16459e7`, `full.rs` unchanged): the same
  test set unplanted passes in 151 s (exit 0); 9 now fail a test, 30 still run past 1500 s (10 times the unplanted
  time), so each counts as caught by hanging. Survivors 0.
- the last pass's 38 timeouts, again at `aaa8350e4` with a 1500 s limit (job `xw-to/20261130-102732-3104796`): the
  same test set unplanted passes in 213 s (exit 0); 8 now fail a test, 30 still run past 1500 s (7 times the unplanted
  time), so each counts as caught by hanging.
- the run's changes to `space.rs`, `single_instruction.rs` and the direct `implementation.rs` (`--in-diff`, job
  `xw-me/20261130-134259-3812307` at `0f16459e7`): 21 caught, 0 missed (5 `DirectBytes` array mutants missed before the
  direct suite run was added).

Bar at `0f16459e7` (MEASURED, job `xw-bar/20261130-185624-1754648`, exit 0): FMT 0 x6, CLIPPY 0, CLIPPY_SHAPE 0, TRANS
0, TT 0 (shape 24, full_runs 14, jumps 8, smoke 14, test_guest 17, valid 14), RANDOM 0 (changes 6, programs 25,
progress_count 5, binaries 3, layer2 1, seeded 1; the x86-64 cases that need a real x86-64 Linux skipped, no x86
machine), SUITE 0 (conformance 23, interrupt_bound 9, space_changes 26, stack_pointer 5, time_slice 4, volatile_bytes 16,
windows 21, direct conformance 6, direct volatile_bytes 16), CALL COST 15.01 ns.

Plant lists and runners are in scratch only (`executor-wasmtime/evidence/run31/`); none is in the repository.

## X2, 2026-11-29 (evening) to 11-30: the frame-check regression fixed, every removed condition tested

His main is still `4406c0201`, an ancestor of the tip (MEASURED, fetched again); the 90 files beside his
`crates/*/interface.rs` are byte-identical at the tip (MEASURED, `git diff --quiet` per file).

Security regression of the last run, fixed (MEASURED): `1737685ec` had dropped the overlap test where a frame check
joins the known frame; a frame far above the stack pointer then counted the bytes between as checked and a store into
a page that allows nothing succeeded. The guard is back (`3a049cc11`) and `full_runs.rs`
`a_frame_far_above_the_stack_pointer_covers_none_of_the_bytes_below_it` states the write fault (the check's probe).
With the guard removed again the test fails (plant runner, below).

Every condition the last run removed or changed (`1737685ec`, `073ead151`, `92e35cb12`), each now with a test that fails
when it matters (plant MEASURED caught) or restored:
- frame overlap guard: restored, test above;
- switch case outside the piece: the `index` condition restored (a case no piece starts takes the slow path, counted),
  test `jumps.rs` `a_switch_in_a_loop_piece_to_another_loops_top_takes_the_slow_path`; both the 1737685ec form and `||`
  caught;
- move by nothing keeps a frame check's reach: tested by `shape.rs` (the old `<` form caught);
- `loop_piece` term: unreachable (line 76: no loop piece without stop checks, whose entry check tests the depth); the
  reason is now tested, `shape.rs` `without_stop_checks_no_loop_gets_a_loop_piece` (plant caught);
- leader after a block end: unreachable (a join needs one instruction ending at the offset, and the block-ending one
  is not joined past); the rule it relies on is caught by `shape`/`changes`/`valid` (plant caught);
- `ALIGN > 1` -> `ALIGN_SHIFT != 0`: the same value, caught by the existing switch tests;
- `checked_for_writing`: `full_runs.rs` `a_read_write_after_a_read_on_a_read_only_page_faults_for_writing_x86_64`
  (the check's q01 caught).

The five survivors of the last run: `flags_live`/`flags_needed_after` -> true caught by `shape.rs`
`flags_nothing_reads_are_not_written` (an add with carry whose flags are dead translates to the same function bodies as
one without flags); `stack_aligned` -> false caught by
`an_access_through_a_stack_pointer_known_aligned_has_no_alignment_check`; `branch`'s `to == 0` arm and `reload` removed
as the general form (the contract lets no hook change a register: `contract.rs` hook docs), with the call special cases
of the dirty and live analysis (`p13`, `p14` of the check) and the then unused `own` field and `load_count`.

The check's Plan::new plants: `Plan::new` renamed `Plan::of_function` so cargo-mutants mutates it. p02 caught by
`stack_pointer.rs` `ways_that_meet_after_a_stack_pointer_set_off_its_alignment_fault_at_the_next_access`; p09 by
`full_runs.rs` `a_stop_at_a_switchs_jump_back_leaves_no_access_unchecked`.

cargo-mutants 27.1.0 over the whole of full.rs at `07160a021` (ARM64, job `xw-mut/20261129-211010-725857`, 8 h):
655 mutants, 542 caught, 38 timeouts, 64 unviable, 11 missed (no "No space" in any log). Tests for 9 of the 11 written
after it (pre-index stack access measured from where the stack pointer moved: a security gap, now
`a_load_that_moves_the_stack_pointer_up_first_is_checked_from_where_it_moved`; a frame known on both ways to a
point; a register a loop leaves alone; a loop whose switch goes only forward). The two left, the frame join guard
`a.max(c) < b.min(d)` -> `true` and `<` -> `<=`, are INFERRED equivalent: every known frame holds the bytes from
the red zone's bottom to the stack pointer, so two frames that meet always overlap and the guard never fails; it stays.

The 11 run again at the tip `2eef3765f` (MEASURED, job `xw-mut/20261130-045350-1420409`): 11 caught, the same 2 missed.

Bar at `07160a021` (MEASURED, job `xw-bar/20261129-205007-3272349`, exit 0): FMT 0 x3, CLIPPY 0, CLIPPY_SHAPE 0,
TRANS 0, TT 0, RANDOM 0 (changes 6 incl. the random programs with changes for both guests, layer2 1, programs 25,
progress_count 5, binaries 3; the x86-64 cases that need a real x86-64 Linux are skipped, the machine is unreachable),
SUITE 0. CALL COST 15.01 ns per call and return (14.48 before, at load about 119 against lower).

Plant lists and runners: in scratch only, `wcontainers-scratch/executor-wasmtime/evidence/run30/`.

## X2, 2026-11-29 (afternoon): the full.rs survivors worked by group

His main is still `4406c0201`, an ancestor of the tip (MEASURED); the 90 files beside his 33 `crates/*/interface.rs`
are byte-identical at the tip (MEASURED, `git diff --quiet` per file). Commits `1737685ec` .. `3c8401e2d`, all pushed;
only `full.rs` and five test files changed (MEASURED `git diff --stat`).

What was open at `f7f4ae272` (READ, the earlier passes' files): pass 25's 138 survivors, its 26 timeouts, 23 mutants
it marked unviable only because the disk was full (each had been viable in pass 21), and the two pass 21 survivors it
never ran: 189 in all. Three mutants of pass 28 met a full disk too (one marked caught, two unviable, MEASURED: "No
space left on device" in their logs) and were run again in pass 29.

Code (full.rs), each kept by the bar below:
- A switch case outside its piece (another part of a cut function, or another function's entry) is a tail call
  through the lookup without the slow path whatever module holds it (before: only when the case was in this module).
- Shown always true and dropped: the overlap test when a frame check joins the known frame (a known frame reaches from
  the red zone's bottom or below to above it); the `loop_piece` term of the entry depth check (loop pieces exist only
  with stop checks, whose entry check tests the depth); the leader added after a block-ending instruction (no block
  joins past one).
- A move of the stack pointer by nothing no longer ends a frame check's reach (as its comment says: only a move up,
  by an unknown amount, a call or a system call ends it).
- Where overlapping instruction streams meet is found by counting the instructions that end at each offset, instead of
  a shortcut past the furthest end plus a scan (the same blocks; the shortcut had mutants no result can tell apart).
- The rotate of a table index is made when the alignment shift is not 0 (was: alignment above 1; the same output).
- Named once: `only(state)` for the flag-state set of one state, `Registers::of_bits` for one register, and
  `checked_for_writing` for the read/write split of groups and kept runs.

New tests (each states the documented value): `translator-test/tests/jumps.rs` (switches at full, ARM64 and x86-64,
the `br_table` limit, a case in another part, a way into a switch's jump, jumps not recognised inside and outside
their function), `tests/full_runs.rs` (what a call knows of the stack pointer, where a call returns, frame and group
checks page by page, the progress count, flags on a way out and from a callee, a stop in a proven loop, flags known only
at run time, an x86-64 trap's pc), `shape.rs` +12 (stop and depth check places, pieces that call or leave, frame checks
and their limit, x86-64 frames, groups and overlapping streams, proven loops' copies, a function too large for an
engine, unsupported and guest warnings, size's ways out through the module's functions), `test_guest.rs` +1 (a loop
whose piece would need more entries), executor `stack_pointer.rs` +1 (a stack pointer set from a register off its
alignment faults: the check's plant k12). The check's plant k02 (cut rounding) is answered by an even-count case.

Mutation passes, cargo-mutants 27.1.0 on ARM64 only, never in a lock file (lists, runners and logs in scratch
`evidence/run26/`, `evidence/run27/`, `fetched/mutants-run26..29/`):

| Pass | Commit | Mutants | Caught | Missed | Timeout | Unviable |
|---|---|---|---|---|---|---|
| 26 (stopped: slow build of every test target) | f7f4ae272 | 13 of 190 | 2 | 7 | 4 | 0 |
| 27 (stopped for 28) | 139d7f0c7 | 26 of 182 | 9 | 5 | 12 | 0 |
| 28 | 073ead151 | 165 | 133 | 16 | 14 | 2 |
| 29 | 3c8401e2d | 22 | 15 | 5 | 2 | 0 |

Every timeout was run again with its diff planted on the tip, each test target under `timeout 300`
(`evidence/run27/hangs.py`, logs `hangs-*.log`): unplanted, shape takes 0.3 s, jumps 0.2 s, full_runs 0.1 s, smoke
12.6 s; planted, either a test fails (caught) or shape is stopped by the bound (a hang). Each of the 189 followed to
its end by line from commit to commit (`evidence/run27/fates.py`, `fates.txt`), with the 27 mutants of the lines this
run changed ("new:"), by group, largest first:

| Group | Mutants | Caught | Hang | Survived | Removed |
|---|---|---|---|---|---|
| table_jump | 21 | 16 | 0 | 0 | 5 |
| frame_checked | 16 | 6 | 4 | 0 | 6 |
| leaves_piece | 13 | 13 | 0 | 0 | 0 |
| checks | 11 | 10 | 0 | 0 | 1 |
| piece, node, copies, call | 32 | 23 | 2 | 0 | 7 |
| explore, entries, halves, read, whole, whole_at, functions, stretches, try_get, reach_next_functions, before | 26 | 13 | 7 | 0 | 6 |
| stop_check_or_deep, trap, shift, frame_check, frame_after, pushes_return, aligned_after, Whole | 30 | 30 | 0 | 0 | 0 |
| flags: push_flags_word, save, flags_word_function(s), set_flags, condition, write_back_flags, flags_needed_after, flags_live | 15 | 12 | 0 | 2 | 1 |
| the rest (unrecognised_jump, branch, set_vector, warn, ret, only_access, register, within, block_code, reload, set, stack_aligned, raise_stop, syscall, next, dirty_after_syscall, FIRST_SHAPE_STATE) | 25 | 17 | 0 | 3 | 5 |
| new: lines changed this run | 27 | 27 | 0 | 0 | 0 |
| all | 216 | 167 | 13 | 5 | 31 |

"Removed" is a mutant whose line this run deleted or rewrote; the mutants of the rewritten lines are the "new" row.

THE BAR IS NOT MET IN FULL: 5 survivors remain, each a mutant no result can tell from the code, offered as equivalent
for the check to agree or refute (none makes the guest see anything different; each only does more work):
- `branch`: `to == 0` guard false: a stop at a jump back to the piece's entry carries on in place (or proves again in
  place) instead of in a new call of the same piece; the same state, the same next look.
- `flags_needed_after -> true` and `flags_live -> true`: dead flags are worked out and kept anyway.
- `reload -> ()`: after a stop or a system call the registers are not loaded back from the thread block, which holds
  the same values: neither the stop hook nor a system call changes a register but the result (the executor's
  handlers can only return a value or end the run, READ `crates/executor/interface.rs` 80-95).
- `stack_aligned -> false`: the stack pointer's alignment is checked at every access through it, also where known.

Bar at `3c8401e2d` (MEASURED, ARM64, job `xw-bar/20261129-165058-2238521`, `evidence/run27/bar.log`): FMT 0 for
translator, translator-test and executor-wasmtime; CLIPPY 0; CLIPPY_SHAPE 0 (shape, jumps, full_runs, test_guest);
TRANS 0; TT 0: changes 6, checks 1 (Chrome and x86-64 reference cases skipped), full_runs 10, jumps 6, lookaheads 2,
omit 1, shape 18, smoke 14, test_guest 17, translator_threads 1, valid 14; SUITE 0: conformance 23, interrupt_bound 9,
slice 1, space_changes 26, stack_pointer 4, time_slice 4, volatile_bytes 14, windows 21, direct 6. Call cost 14.50 ns
per call and return.

Full behavior list at `9092010f2` (the tip's code; MEASURED, ARM64, job `xw-list/20261129-142522-3125529`,
`evidence/run27/full-list.log`, `cargo test --release --test conformance -- --test-threads 6 agrees behavior_source`):
5 of 5 pass, `agrees_with_precise_instruction_set` and the behavior-source suite 4 of 4, in 9,686 s at load 120 to 250.
The x86-64 machine was not used (the brief's x86 bar waits on it).

## X2, 2026-11-29: the mutation bar over translator full.rs

His main `4406c0201` merged (`63ec51f52`, no conflict); all 90 files beside each `crates/*/interface.rs` of his main are
byte-identical at the tip (MEASURED, `git diff --quiet` per file). The merge changed nothing under translator, translator-test
or executor (MEASURED). Commits `046713798` .. `c0332948a`, all pushed.

- Code: the return's look carries on in place (`AfterStop::Continue`, full.rs `ret`), the check's plant c05: after a return
  no register is reloaded and no kept page is used, so the reload had no effect (READ).
- New tests, each stating the documented value, each with its plants caught (MEASURED, ARM64; runner and lists in
  scratch `evidence/run20/`):
  - interrupt_bound: a switch that jumps back into its own block stops at its look with pc at the case (plant c11
    caught: "did not stop within 10s"); a bounded stretch runs at most BOUND instructions before it looks (plant c08,
    stretches of 4 x the bound, caught: (68612, 768, Breakpoint) against (66560, 255, None)).
  - translator-test `shape.rs`: loop pieces only for speed; the bytes read; frame, group and lone check counts; entries
    of calls and built addresses; where a function of too many blocks is cut, and cut again (31 plants, all caught).
  - executor `stack_pointer.rs`: an access through a stack pointer off its alignment faults; a frame covers nothing once
    the stack pointer is set (6 plants caught).
- cargo-mutants 27.1.0 over the whole of full.rs, ARM64 only, never in a lock file:

| Pass | Commit | Tests | Tested | Caught | Missed | Timeout | Unviable |
|---|---|---|---|---|---|---|---|
| 21 | 210f307d2 | translator, executor, direct | 610 | 183 | 327 | 25 | 75 |
| 25 (`--iterate` on 21) | c0332948a | + translator-test shape, smoke, test_guest, lookaheads, omit, threads; executor's other targets | 285 left | 98 | 138 | 26 | 23 |

  THE BAR IS NOT MET: 138 survivors remain in full.rs (list: scratch `fetched/mutants-run25/missed.txt`), most in
  table_jump (15), leaves_piece (13), checks and frame_checked (22), piece, copies, stop_check_or_deep, node. None is on a
  line this run's code changed. 26 timeouts are mutants under which a test hangs past 180 s.
- Bar at `c0332948a` (MEASURED, ARM64, job xw-bar/20261129-095357-3380871): fmt 0 (translator, translator-test,
  executor); clippy -D warnings 0; TRANS 0; translator-test shape 6, smoke 14, omit 1, lookaheads 2, test_guest 16,
  changes 6, threads 1 (TT 0); executor suite 23, interrupt_bound 9, space_changes 26, stack_pointer 3, windows 21,
  slice 1, time_slice 4, volatile_bytes 14, direct 6 (SUITE 0). Call cost 14.51 ns per call and return (14.32 before).
  The full behavior list (`agrees`) was not rerun; x86 unreachable all run.

## X2, 2026-11-28: every path reaches a look for an interrupt within a stated bound

His main is still `b9cab24fe` (MEASURED: `git fetch <his checkout> main`, FETCH_HEAD is an ancestor of the tip, nothing to
merge); no owner interface file is touched by this run. Commits: `ca1d5e25d` .. `d2dc7a2e2`, all pushed.

### The bug, reproduced

`tests/interrupt_bound.rs`, run at `7d3575f97` plus the new test file only (MEASURED ARM64, job
`xw-repro/20261128-121812-1922548`, `fetched/interrupt-bound/`): 4 of 4 fail at `Bounded(256)`.

| Test | Right value (the contract) | At `7d3575f97` |
|---|---|---|
| one `RET` with X30 at its own address, interrupted | stops at the `RET`, 1 interrupt | never stops ("did not stop within 10s") |
| the same, slice of 1 event | stops at the `RET`, 1 interrupt | never stops |
| 200 calls of a function of 200 additions, slice of 1 event | stops at the callee's entry, X0 = 0 | stops at the caller's jump back, X0 = 40,000 |
| a chain 6 deep, each caller adds 200 after its call, slice at the last return | stops right after that return, X0 = 0 | X0 = 1,000 |

The slice and the interrupt are seen at the same looks: with the progress count kept, the interrupter sets the limit to 0
and a slice sets it to the slice's end (READ `space.rs` `raise_stop_flag`, `thread.rs` `stop`), so a slice of a few events
states the place of the first look exactly. Each test runs at none, `Bounded(256)` and full.

### The fix and the bound

Translated code now looks (tests the flag or the count against its limit, and calls the stop hook if so) at the entry of
every piece (before: only a piece that calls or leaves, and a loop piece), at every jump back, at every return (new; with
`pc` where it returns to), after every system call and after an instruction that raises the flag
(`crates/translator/src/contract.rs`, "Where a thread looks at its stop flag"). A first version looked after each call
in the caller instead of at the return (`de49140b7`); `translator-test`'s `changes` test failed on it at both guests
(MEASURED ARM64 `xw-chg`, passing at `7d3575f97` in `xw-chgb`): a callee may return its flags only in its locals when the
caller does not need them, so a look in the caller saved stale flags. The look at the return (`f40f0b626`) saves them.

Every shape of translated code, and what ends a stretch without a look (READ at `f40f0b626`):

| Shape | Its looks | Ways on, each ending at a look |
|---|---|---|
| piece of look-ahead none (none, `Bounded(1)`, the exact slot) | entry | one instruction, then a tail call or call to a piece (entry look), a return into a caller (see the last row), a system call (look after), a trap (leaves) |
| function piece at full or `Bounded(N)` (at most N instructions, `Reach::Count`) | entry, jump back, return, system call, raised flag | jump to another piece or the dispatcher (entry look), call (callee's entry look), return (look), jump through a table backwards (look), a failed check (the exact slot's entry look), a trap (leaves) |
| loop piece (entered only from a stop check, `Hand`; within its function's instructions, `Reach::Within`) | as a function piece | as a function piece |
| the two copies of a proven loop | their jumps back | `Reprove` only after a look |
| the thread module's bottom loop, the dispatcher, the exact function, the unwinder | none | they run no guest instruction; each ends in a piece's entry or leaves `run` |
| a caller's code after a call, once the callee returns | none of its own | the callee's return looked (full) or its one-instruction piece looked at its entry (none) |

So between two looks a thread runs the instructions of one piece only, along a path with no jump back, each at most once.
The bound in guest instructions, once the raised flag is seen by the thread's next load of it:

| Look-ahead | Bound | In this executor (code at run time is translated from at most 5 pages) |
|---|---|---|
| none, `Bounded(1)` | 1 | 1 |
| `Bounded(N)` | N | min(N, 5,120); 256 by default (`AT_RUN_TIME`) |
| full | the instructions of the largest piece, at most bytes / `Guest::ALIGN` | 5,120 |

Stated in `WasmtimeTranslatorConfig::look_ahead`'s documentation. That a host's atomic store is seen by the thread's next
plain load of shared memory is INFERRED (both machines' caches are coherent), not proven.

Three more tests came from the mutants (below): a loop whose header is not its piece's entry, stopped at every slice and
carried on, runs the code before it once; a recursion 65,536 deep returns through every frame to its breakpoint with the
stack pointer back; an interrupter used after its run ended stops no later run (each MEASURED passing, ARM64).
`d2dc7a2e2` checks the stack budget at every piece's entry look again (as before this run), which leaves no condition
there that no test can see.

### The bar (MEASURED)

| Machine, tip | fmt | clippy `-D warnings` | translator, arm64, guest-cpu | translator-test smoke, progress_count, omit, lookaheads, test_guest, changes | executor suite / interrupt_bound / space_changes / windows / slice / time_slice / volatile_bytes / direct | full list |
|---|---|---|---|---|---|---|
| ARM64 `f40f0b626` | 0 at `a44186f84` (x86) | 0 | pass | all pass (TT 0) | 23 / 4 / 26 / 21 / 1 / 4 / 14 / 6 | "5 passed; 0 failed ... 6593.08s", FULL 0 |
| x86 `f40f0b626` | 0 at `a44186f84` | 0 | pass | all but `csmith_programs_count_the_same_everywhere`, which fails on x86 at `7d3575f97` too | 23 / 4 / 26 / 21 / 1 / 4 / 14 / 6 | "5 passed; 0 failed ... 11415.98s", FULL 0 (load up to 310, the machine unreachable for spells) |
| ARM64 `d2dc7a2e2` (final) | 0 | 0 | pass | all pass (TT 0) | 23 / 7 / 26 / 21 / 1 / 4 / 14 / 6 | "5 passed; 0 failed ... 7128.14s", FULL 0 (load about 150 to 200) |

`fmt` failed at `f40f0b626` in the new tests only; `a44186f84` lays them out as rustfmt does and changes nothing else.
The x86 machine was taken away at about 16:30 UTC, so the final tip is measured on ARM64 only.

The wider translator-test set (layer1, layer2, programs, translator_threads, cases, float_hook, reciprocals, output, valid,
decoding, checks, reference_x86_64, seeded and the six above), x86, before (`7d3575f97`) and after (`f40f0b626`): the
same 39 failing tests in both, all needing an ARM64 reference host, Linux in Docker or Chrome; one more after,
`a_container_that_does_not_start_fails_the_case`, which only starts a Docker container and runs no translated code
(INFERRED: a Docker hiccup). Lists: `fetched/interrupt-bound/xw-tt-x86.txt`, `xw-ttb-x86.txt`.

### What the looks cost (MEASURED, fastest of 5 runs of 50M rounds)

| | ARM64 before `7d3575f97` | ARM64 after `f40f0b626` | x86 before | x86 after |
|---|---|---|---|---|
| a call of a function that only returns (`tests/call_cost.rs`, new) | 10.94 ns | 13.56 ns | 7.37 ns | 8.38 ns |
| one word below 4 GiB / window 1 / top page | 0.54 / 2.79 / 2.76 ns | 0.72 / 2.99 / 2.95 ns | 0.00 / 2.75 / 2.76 ns | 0.00 / 3.15 / 3.01 ns |
| trap | 80.5 ns | 79.5 ns | 68.2 ns | 68.5 ns |
| full list | 7,109 s (load 36 to 118) | 6,593 s (load 101 to 135) | 8,416 s | 11,416 s (load up to 310) |

A call and return costs two more looks (the callee's entry and its return): about 2.6 ns on ARM64 and 1.0 ns on x86. At the final tip, where a leaf's entry look also checks the stack budget, the ARM64 call is 14.32 ns (3.4 ns over before); the full list 7,128 s.
On ARM64 the full list is not slower beyond the noise of the shared machine; the x86 pair is not comparable (the after
run met loads up to 310), and the paired rerun started at 16:19 was lost with the machine. The access rows after were
measured beside other jobs at load 100+.

### The check's five surviving plants, and the looks, planted (MEASURED both machines)

`evidence/plants.py` in the scratch folder (not in the repository), each one exact replacement, base and planted run:

| Plant | Caught by | ARM64 `de49140b7` / x86 `f40f0b626` |
|---|---|---|
| p01 frame check asks only write | `a_frame_pushed_onto_a_page_that_only_allows_writing_faults_when_read_back` (fault at sp-16 on read, nothing read, the push stored) | caught / caught |
| p07, p08 `read_at`/`write_at` skip reset | `reads_and_writes_at_an_offset_past_a_window_end_reach_that_offset` (word = address / 8, written word kept, window 1's first word kept) | caught / caught |
| p12 direct `start > end` guard removed | the wasmtime suite: a reversed range lends nothing (`crates/wasmtime/interface.rs` now says so) | caught / caught |
| p14 no place is the last window's | `a_window_never_given_a_place_faults_once_every_place_is_given` | caught / caught |
| g1 entry look only where a piece calls out | interrupt_bound | caught / caught |
| g2 no look at a return; g3 the look at a return records the return's own address | `callers_returned_to_after_the_slice_run_none_of_their_instructions` | caught / caught (ARM64 ran the after-call form) |
| t1 `finish` keeps the interrupter's target | survives (ARM64 `d2dc7a2e2`, x86 `5421205a2`) | equivalent in results: the later run's own raised flag decides, so the old interrupter only makes it call the stop hook once more and carry on; the clearing lets the space go |

At the final tip `d2dc7a2e2` (ARM64, job `xw-mut/20261128-171621-576244`): 8 of 9 caught, t1 as above.

### cargo-mutants (27.1.0, x86, never in a lock file), whole files

Over the lines this run changed (`--in-diff evidence/run.diff`, translator, executor, wasmtime-direct and translator
packages' tests without the full list), ARM64:

| Run | Tip | Caught | Missed | Unviable |
|---|---|---|---|---|
| 12 | `5421205a2` | 5 | 6 | 2 |
| 13 | `0b5009f43` (the loop and recursion tests) | 9 | 2 | 2 |
| 14 | `d2dc7a2e2` (the stack budget at every entry) | 7 | 1 | 2 |

The one left: `branch`'s guard `to == 0` -> false. A jump back to the entry then carries on in place after the stop hook
instead of a new call of its own piece (`Hand`): the same registers and memory, so no result changes (INFERRED from the
code); the new call is there so an engine that optimises a function while it runs (a browser's) runs the new code.

Whole files (`full.rs`, `code.rs`, `contract.rs`, the executor's `thread.rs` and `implementation.rs`), x86 at
`f40f0b626`, the same tests: the machine went away at 997 of the 1,232 mutants, with 366 caught, 466 missed, 32 timeouts,
133 unviable (MEASURED by `wc -l` on the machine at 16:16 UTC). The 255 survivors fetched at the 663rd
(`fetched/mutants-run10/missed-partial.txt`) are all on lines this run did not change: 190 in `code.rs` (look-ahead none,
x86-64 and the measuring features, reached by translator-test's suites with references), 39 in the executor's
`thread.rs` (most in the single-step and alignment paths the skipped behavior-source suite reaches), 14 in `full.rs`, 9
in `contract.rs`, 4 in `implementation.rs`. They wait on a ruling: whether a file this run changed only in comments, or
in a few lines, must reach 0 survivors over its whole length (the check of 2026-11-28 asked the same).

### Removed from the repository

`crates/volatile-bytes/implementation/pointer/plants.sh` (another track's plant runner, not on his main) left in
`de49140b7`; kept at `wcontainers-scratch/executor-wasmtime/evidence/from-branch/volatile-bytes-pointer-plants.sh`. The
branch holds no other plant list or runner of this track's; this run's are `evidence/plants.py` and `evidence/bar.sh`.

### What of this carries over to a Linux kernel on the core

Nothing here is Linux behavior: the looks and their bound are the executor's, and they are what the owner's "after its
interrupter is used, a run executes at most N more guest instructions" needs from this executor (N as in the table).

### Next

1. The x86 bar at the final tip and the paired full list (before and after side by side): wait on the x86 machine.
2. The whole-file survivors: wait on the ruling above; the executor's own 39 in `thread.rs` can start at once.
3. Speed outside window 0 (kept runs and group checks for placed addresses): waits on nothing; a fresh full list on
   both machines.
4. Code above 4 GiB: a design choice (windows for the array of slots).
5. The linter findings that wait on the model key or on answers; the `Executor` shape he is deciding.

### Security

Lines with `unsafe` (`git grep -w unsafe`, code and comments) at `7d3575f97` and `d2dc7a2e2`: executor-wasmtime 1 and 1
(a Cargo.toml comment, 0 in code); `crates/wasmtime` 21 and 21 (the marked uses in `implementation/direct`, unchanged);
translator 0 and 0; arm64 0 and 0; guest-cpu 0 and 0. No new dependency; no lint lowered; no exclusion. The hostile-guest
suite does not exist yet (the thread-test design review is owed to the owner). Security-relevant now tested: a guest
that only returns, or calls, or recurses, is stopped within the bound; a frame read back from a write-only page faults;
a reversed range lends no host bytes; an unplaced window faults with every place taken; an old interrupter stops no
later run.

## X2, 2026-11-27 night: the check's five surviving plants, cargo-mutants over the window work

His main moved during the run to `b9cab24fe` (14 commits: Verus specifications for byte sink, byte source and volatile
bytes, the capability table, kernel-core, memory shard). Merged normally (`5a499dbfa`); the five conflicts were all in
volatile-bytes implementation files his main rewrote, taken as his. Every file beside each `crates/*/interface.rs` of
his main is byte-identical to his main after the merge (MEASURED: `git diff` per file, empty). Followed in `273ff83b9`:
`VolatileBytes` now asks `read_at`/`write_at` (and gives `read`/`write`), so the WebAssembly, simulation and stand-in
byte views implement them, and the wasmtime crate lends a host memory's bytes at offsets directly (his `PointerBytes`
no longer has `part`). Commits this run: `7f00de2db` .. `f7c400c42`, all pushed.

### The five plants the check left alive, each now killed by a test stating the right value

Tests in `tests/windows.rs` (MEASURED x86 at `51ba2acf6`, `xw-plants/run.sh`: the check's own patches applied one at a
time, executor and wasmtime-direct tests without the full list):

| Plant | Caught by (right value from the design) |
|---|---|
| t01 no clamp of the window number | `an_address_at_or_above_two_to_the_48_faults_at_that_address`: bits 48-55 set fault at that address, Read and Write |
| t14 an unplaced window shows window 0 | `a_window_never_given_a_place_faults_at_the_address` (and t01's test) |
| t03 fast test accepts every place | 6 tests: one load, two loads, a store, a loop, a 64/68 KiB stepped loop in window 1 past 64 KiB, each reading or writing its own word (word = address / 8) |
| t05 loop proof bound | the two window-1 loop tests |
| t20 `Space::bytes` not split at a window end | `a_borrow_across_a_window_end_past_the_64_kib_after_it_holds_each_address_once` (written whole and read whole) |
| t04 kept-run room (the check's "could not show it matters") | the 64 KiB stepped loop: a step of 64 KiB takes an address as computed to the place of the one before |

t06 (group exact check), t07 and t09 (range check placing) no longer apply: the code is gone. A translation with address
windows now asserts it is optimised for speed (the only way the executor translates), so the module's exact function
never gets an address as computed; `check_range` asserts no windows (only x86-64 and the test guest call it).

### cargo-mutants (27.1.0, x86 machine, never in a lock file)

Scope: every line of hand-written Rust changed since the list merge `1242fecd5` in translator, arm64, guest-cpu, the
executor's non-test files and wasmtime-direct (`--in-diff`, 537 mutants at the first run). Tests: executor and
wasmtime-direct packages, release, without the full list (`--skip agrees --skip behavior_source`).

| Run | Tip | Caught | Missed | Timeout (detected) | Unviable |
|---|---|---|---|---|---|
| run 2 | `51ba2acf6` | 316 | 132 | 20 | 69 |
| run 3 | `cf3ad2520` | 343 | 56 | 25 | 68 |
| run 4 (ARM64; the x86 machine was taken away twice) | `a6dc5e219` | 342 | 26 | 18 | 96 |
| run 6: the 31 of run 4's unviable whose build hit the shared machine's full disk, and the copy lines | `b3c370030` | 35 | 6 | 9 | 1 |
| run 7: `copy_from` after its run condition lost its redundant half | `06ebe56d5` | 12 | 1 | 0 | 0 |
| run 8: the lines the merge changed (WebAssembly bytes, direct crate) | `273ff83b9` | 22 | 3 | 0 | 2 |
| run 9: direct crate after a suite check of the whole length and an empty range | `f7c400c42` | 15 | 0 | 0 | 2 |

Run 7's one survivor is `run.end == page` -> false: no run is merged, so each page is copied alone (equivalent).

Between runs, each survivor got a test stating the right bytes, registers or fault (`tests/space_changes.rs`, 24 tests;
`tests/windows.rs` 19; `crates/arm64/tests/offer.rs`; a growth test in the wasmtime suite), or its code was shown
unreachable and removed: `SPACE_PAGES`, `any_code`, `drop_code_locked`'s unused result, `zero`'s fallback after a hole
punch that cannot fail on a memory file, `copy_file_data`'s retry of a short write and its read-of-zero check, the
step's stop count (now a flag), the run merging in `write_permission_bytes` (now one write per window).

Real defects of coverage the survivors showed, all now tested: no test changed run code (borrow write, copy, map,
unmap, zero, losing execute, a store by another run); no test pushed a frame onto a page that forbids writing (deleting
the frame check passed every test); no test ran two threads on one space (every thread sharing block 0 passed); no
test used a rounding mode (the float hook); no test copied or mapped across window ends or over mapped pages.

Survivors left that change only speed or memory, never a result (equivalent mutants; INFERRED from the code, each
named):

| Mutant | Why no result changes |
|---|---|
| scratch reuse guard -> false; `windows_given` -> 0 | every single instruction gets a new scratch space |
| `GUEST_GUARD_BYTES` `<<` -> `>>` | a guard of 0: wasmtime then bounds-checks each access itself |
| `WINDOW_PAGES` `/` -> `%`; `keep_pages` -> () | the fast test or the kept run never accepts, so every access takes the exact path |
| `bits() \| MAPPED`, `PUNCH_HOLE \| KEEP_SIZE` `\|` -> `^` | disjoint bits |
| `zero` guard `cleared == bytes` -> false | a whole own page is written with zeros instead of given back |
| run-merge conditions in `show_locked` and `copy_from` that only stop merging | each page mapped or copied by its own call |
| `copy_file_data` `hole - from` -> `/`; `copy_own_locked` `- target` -> `/ target` | reads or copies in smaller pieces |

Six survivors lie in code only the offer, x86-64 or the test guest reach, so the executor's tests cannot see them; they
are a committed plant list, `xw-plants/plants6.sh` style, run by hand on ARM64 at `b3c370030` against
`crates/arm64/tests/offer.rs` and `crates/translator-test/tests/test_guest.rs` (MEASURED, baseline both 0):

| Plant | offer | test_guest |
|---|---|---|
| arm64 `address_windows` -> true | 101 caught | 0 |
| `Guest::address_windows` default -> true | 0 | 101 caught |
| `NoneEmitter::check_range` -> 0, -> 1 | 0 | 101 caught, 101 caught |
| `FullEmitter::check_range` -> 0, -> 1 | 0 | 101 caught, 101 caught |

So after runs 4, 6 and 7 and the plants, every survivor left is one of the 21 equivalent mutants in the table above
(plus `copy_own_locked`'s chunk bound `- target` -> `/ target`, which only copies a page at a time). The
behavior-source suite and the full list were left out of the mutant runs for time (the suite alone passes 400 s); the
Step-mode stop count they reach became a flag, so it has no arithmetic left to mutate.

### Bar

| Machine, tip | fmt (7 crates) | clippy | translator, arm64, guest-cpu | executor suite / windows / space changes / direct | full list |
|---|---|---|---|---|---|
| ARM64 `51ba2acf6` | 0 | 0 | pass | 23 / 15 / - / 5 | "5 passed; 0 failed ... 6903.42s", FULL 0 |
| x86 `b3c370030` | 0 | 0 | pass | 23 / 19 / 25 / 5 | "5 passed; 0 failed ... 9073.98s", FULL 0 |
| x86 `273ff83b9` (after his main) | 0 | 0 | pass | 23 / 19 / 25 / 6 | "5 passed; 0 failed ... 7768.26s", FULL 0 |
| ARM64 `f7c400c42` (after his main) | 0 | 0 | pass | 23 / 19 / 25 / 6 | "5 passed; 0 failed ... 5958.07s", FULL 0 |

Cost per access, fastest of 5 runs of 50M rounds (MEASURED):

| Loop | ARM64 `06ebe56d5` | x86 `273ff83b9` |
|---|---|---|
| one word below 4 GiB | 0.54 ns | 0.00 ns |
| one word, window 1 | 2.83 ns | 2.73 ns |
| one word, top page | 2.75 ns | 2.73 ns |
| each word of a page, below 4 GiB | 0.63 ns | 1.06 ns |
| each word of a page, window 1 | 3.95 ns | 3.54 ns |
| each word of a page, top page | 3.93 ns | 3.63 ns |
| trap | 80.4 ns | 68.1 ns |

No change against the last run (0.54 / 2.80 / 2.76 / 3.94 ns ARM64): the reworked fast and exact paths cost nothing.

### The check's nonblocking list

1. Code above 4 GiB: still only data there; unchanged, in Next.
2. Containers never reach above 4 GiB (the kernel harness passes SPACE_32_BIT): unchanged, the kernel track's file.
3. t04, t06: t04 is now caught (the 64 KiB stepped loop); t06, t07, t09 are gone with their code.
5, 6. The list branch: not touched this run.
7. Linter at `51ba2acf6` (reviewable-rust da55b9d7, no key, whole workspace, x86): 105,916 findings in the workspace,
   none on a line the window work added in translator, arm64 or guest-cpu (MEASURED: findings matched against the
   added lines of `1242fecd5..HEAD`, 0 of 132 in those crates). The check's +28 were on lines that existed before.
9. `map_over`'s doc says readable again. The constants that exist only for the literal rule stay: the rule asks for them.

### Next

1. Speed outside window 0 (kept runs and group checks for placed addresses): changes window-0 code, so a fresh full list.
2. Code above 4 GiB: waits on a design choice (windows for the array of slots).
3. The 243 linter findings that wait on model answers.
4. The `Executor` shape he is deciding: every caller of `execute` here is already a loop of "run until the next trap, then
   ask the handler".

## X2, 2026-11-27: the list merged, a 2^48 space, the linter, the presented chip, the costs

His main `ac696ea19` is still in the branch (MEASURED: `git fetch <his checkout> main`, FETCH_HEAD `ac696ea19`, nothing to
merge). Every owner interface file is byte-identical to his main (MEASURED: `git diff ac696ea19 HEAD` over each
`crates/*/interface.rs` of his main is empty). Commits, all pushed: `1242fecd5` merges `arm64-instructions` 079919923;
`b9257a686` adds the access cost test; `732842ebf` the translator's address windows; `733297805` the executor's windows;
`dac03cd41` their tests; `5c7f30eb7` the linter work.

### 1. `arm64-instructions-for-wasmtime` merged into `arm64-instructions`

`arm64-instructions` 39ec6ca78 -> `233a8e39b` (normal merge of aba673597, "merge arm64-instructions-for-wasmtime into
arm64-instructions"), `4caea397f` (the build script as rustfmt wants it), `079919923` (the Apple M5 and Neoverse V2 chip
crates name no reservation granule: `reservation_granule_bytes: None`, as their other unmeasured choices). Pushed.

MEASURED on Graviton4 at `079919923` (log `fetched/list-merge/bar.log`, `tests.log`):

| Run | Result |
|---|---|
| `cargo fmt --check` of the arm64, Apple M5, Neoverse V2, collected and measured crates | 0 (build.rs:231 fixed) |
| clippy `-D warnings`, same crates, all targets | 0 |
| `cargo check` of the Apple M5 and Neoverse V2 crates | 0 (they did not build before) |
| whole list through the owner's `measure_instructions` (`this_chip_measures_as_its_baked_sample`, `CriticalValueCut`) | passes in 285 s: the fresh measurement of every listed instruction equals the baked Neoverse V2 sample, and `measure_instructions` returns no error, so no instruction disagrees; the sample holds all 4,430 listed instructions (`every_arm64_sample_holds_each_listed_instruction...` passes) |
| planted-bug harness (`planted_bugs`, one core) | 669 of 671 caught in 99 s, the same as at 39ec6ca78 (missed: 508 pointer authentication, 3618 SVE as before) |
| tests of the five crates, `--no-fail-fast` | all pass except `agrees_with_recordings` in Apple M5 and Neoverse V2, which compares their ten hand-written instructions with a recording of all 4,430; it failed the same way when those crates were restored (orchestrator log line 2078) |

`cargo fmt --check` of the whole workspace still differs in other tracks' files (x86 crates, direct3d-12, volatile-bytes
tests, two owner interface files `precise-instruction-set/interface.rs` and `privilege-level/interface.rs`); none is
mine and none was touched.

### 2. The top page of a 2^48 space: address windows

A space has the 2^48 bytes of a 48-bit virtual address. The design (contract in `crates/translator/src/contract.rs`,
"Address windows"):

- The addresses are cut into windows of 4 GiB (65,536 windows). The guest memory (the WebAssembly memory) holds eight
  of them, each at a place followed by 64 KiB whose first page shows the next window's first page. Window 0 is always
  at place 0; any other window gets a place when one of its addresses is first given bytes or permissions.
- The window table (65,537 i64s in the state memory, ending where the permission table starts) gives each window's
  place; a window with none gives a place past the permission table, whose pages allow nothing.
- What the generated code does to an address: nothing new on the fast path. The fast permission test reads the
  permission byte of the address as computed, but only within window 0's pages; any other address fails it. Its slow
  path untags the address as before and then places it: `place = table[min(address >> 32, 65536)] + (address &
  0xffff_ffff)` (one i64 load from the state memory, nine more operations), checks the place exactly, and the access
  uses the place. A fault is reported at the address as the program computed it. Group checks, frame checks, kept runs
  and loop proofs (which use the address as computed) are limited to window 0, so an address outside it never skips its
  check. An access across the end of a window reaches the next window's first page through the page after the place.
- The switch is the ARM64 offer: `Offer { addresses: Addresses::Windows, .. }`, which this executor gives
  (`Guest::address_windows`, default false). With the default offer the translator's output is byte-identical
  (MEASURED x86-64: `WC_OUTPUT_SETS=bench` output test, 505 modules, sha256 `62764764...2396` at `b9257a686` and with
  the change).
- The executor keeps page records, backings and permission bytes by place, splits every range at window ends, and
  borrows in one part per window. A ninth window is refused (`InvalidAddressError` from `set_permissions` and `borrow`,
  `OutOfMemory` from `map_from` and `copy_from`). Code still runs only below the array of slots' cover (just under
  4 GiB): the list's unexecutable state stays the one past it. The exclusive monitor's address is given back as the
  address, not the place.

What it costs per access (`tests/access_cost.rs`, fastest of 5 runs of 50,000,000 rounds, minus the same loop without
the accesses; MEASURED at `b9257a686` before and `dac03cd41` after):

| Loop | ARM64 before | ARM64 after | x86-64 before | x86-64 after |
|---|---|---|---|---|
| load, add, store one word, below 4 GiB (0x20000) | 0.54 ns | 0.54 ns | 0.00 ns | 0.00 ns |
| the same at 0x1_0001_0000 (window 1) | refused | 2.80 ns | refused | 2.76 ns |
| the same on the top page (0xffff_ffff_f000) | refused | 2.76 ns | refused | 2.76 ns |
| each word of a page in turn, below 4 GiB | 0.45 ns | 0.63 ns | 0.78 ns | 0.91 ns |
| the same in window 1 | refused | 3.96 ns | refused | 3.57 ns |
| the same on the top page | refused | 3.94 ns | refused | 3.55 ns |
| trap cost (`tests/trap_cost.rs`) | 80.8 ns | 80.8 ns | 73.6 ns | 70.9 ns |

Below 4 GiB the code is unchanged (the before and after rows differ within the noise of a loaded machine, the ARM64 one
at load 95 to 125). Outside window 0 every access takes the slow path, about 2.8 ns more; a kept run or group check
there would remove most of it, which is the next speed step (it changes window 0's code too).

The bar at `dac03cd41` (MEASURED):

| Run | ARM64 (Graviton4) | x86-64 |
|---|---|---|
| executor suite without the full-list tests | 23 of 23 | 23 of 23 |
| `tests/windows.rs` (top page, across a window's end both ways, faults, monitor, copy and map, ninth window) | 7 of 7 | 7 of 7 |
| slice 1, time slice 4, volatile-bytes 5, `wasmtime-direct` 5 | pass | pass |
| full list (`agrees` and `behavior_source`, `CriticalValueCut`) | **0 disagree**: 5 of 5 (`agrees_with_precise_instruction_set` and the behavior-source suite 4 of 4) in 6,491 s at load 84 to 125 | **0 disagree**: 5 of 5 in 4,754 s |
| containers through the kernel harness (tree = `dac03cd41` + `origin/kernel-port` f02018c89, `--features runtime`) | hello 1 of 1; busybox 3 of 4, the same 2 of 35 host-specific commands (`/proc/config.gz`, `/proc/sys`); counterclock 2 of 2 | not run |

At the tip `5c7f30eb7` (the linter work only) on x86-64: fmt 0, clippy `-D warnings` 0 over the translator, guest-cpu,
arm64, x86, executor and wasmtime crates, the suite 23 of 23 and windows 7 of 7, the translator's and arm64's tests pass
(MEASURED, `fetched/run10-x86/20261127-143058-20768.log`). The generator's states hold no address above 4 GiB (the slice
test: 78,836 states, 0 refused, before and after), so the full list does not reach outside window 0; `tests/windows.rs`
does.

Logs: `fetched/run10-arm/`, `fetched/run10-x86/`.

### 3. The linter (`cargo reviewable check`, reviewable-rust da55b9d7, no model key)

Findings in my two crates, MEASURED on Graviton4 (whole workspace run, findings by path). Before: 409 at `53cbce1e9`
(161 waiting on the model); 463 on the windows work before this pass (`fetched/lint10/`). After, at `5c7f30eb7`
(`fetched/lint12/`):

| Rule | At `5c7f30eb7` | Why left |
|---|---|---|
| `summary_unanswered`, `name_unanswered` | 243 | the model's answers (no key); the new code added names and summaries |
| `magic_literal` | 0 (was 75, then 87) | |
| `number_constant_without_link`, `verb_not_first`, `literal_restates_constant`, `function_summary_not_third_person` | 0 | tuning numbers link to the table below |
| `summary_not_one_line`, `summary_too_long`, `summary_starts_with_name`, `comment_too_long` | 13 | 11 in `crates/wasmtime/interface.rs` and 2 SAFETY comments of marked uses in the direct crate: the API crate's interface states the contract its marked uses rely on, so its wording is for the owner's review of that crate |
| `public_outside_interface` | 26 | owner question 5 (how an executor is built: `new`), derives a type adds beyond its trait, and the direct crate's types whose fields must stay private (they hold the host memory) |
| `conformance_not_run` | 11 | the executor suite's `tests!` takes four values and the behavior-source and volatile-bytes suites run beside it: the suite's shape, not this crate's |
| `constant_defined_twice` | 14 | each test file is its own crate and cannot name another's constant; four name other crates' constants |
| `implementation_folder`, `interface_item`, `comment_budget_exceeded` | 4 | `VolatileBytes` implemented outside its interface's folder (the API crate shape), the API crate's re-export and its comments |
| **all** | **311** (executor 239, `crates/wasmtime` 72) | 243 wait on the model, 68 on the reasons given |

The translator's own new lines (`crates/translator`, the address windows) were not counted here.

### Tuning numbers

Each tuning number's link points here. They were chosen, not measured, unless the row says so.

| Constant | Value | Why |
|---|---|---|
| `HOST_WINDOWS` | 8 | Linux places a program's text and heap, its mappings and its stack in three or four windows; eight is 32 GiB of host addresses per space |
| `KEPT_TRANSLATIONS` | 2^16 | a process may map only so many; the full list makes millions of single-instruction modules |
| `DEFAULT_SLICE` | 2^22 events | a few milliseconds of a short loop |
| `SCRATCH_STEPS` | 2^10 | bounds a scratch store's instances and slots |
| `BLOCKS_BYTES` | 1 MiB | thread blocks of a space |
| `CHUNK_PAGES`, `COPY_BYTES` | 2^12, 1 MiB | record chunk and copy buffer sizes |
| `PAGES_BEHIND`, `PAGES_AHEAD` | 1, 4 | the code a run-time translation sees around its start |
| `CPU_HOOK_ARGUMENTS` | 8 | room for the guest hooks' arguments; a test checks each fits |
| wasmtime suite `PAGES`, `GUARD_PAGES` | 4, 2 | small memories for the API crate's tests |

### 4. The chip this executor presents

READ from `crates/arm64/src/forms.rs` (`OFFERED_FEATURES`), the list's `PRESENTED_SYSTEM_REGISTERS` and the behaviors the
full list measured; the ID register fields are INFERRED from the Arm ARM.

| Feature | Presented | Decided by | ID register field | HWCAP |
|---|---|---|---|---|
| FEAT_FP, FEAT_AdvSIMD | yes | translator | PFR0.FP = 0, PFR0.AdvSIMD = 0 (no half precision) | `fp`, `asimd` |
| FEAT_CRC32 | yes | translator | ISAR0.CRC32 = 1 | `crc32` |
| FEAT_LSE | yes | translator | ISAR0.Atomic = 2 | `atomics` |
| FEAT_LSE2 | no | a misaligned ordered or atomic access is an alignment fault | MMFR2.AT = 0 | no `uscat` |
| FEAT_FP16 | no | the half-precision fixed-point conversions are undefined; FPCR keeps no FZ16 | PFR0.FP and AdvSIMD = 0 | no `fphp`, `asimdhp` |
| FEAT_AES, FEAT_PMULL | no | PMULL of 64-bit elements is undefined | ISAR0.AES = 0 | no `aes`, `pmull` |
| FEAT_SSBS | no | MRS and MSR of SSBS are undefined | PFR1.SSBS = 0 | no `ssbs` |
| FEAT_DIT | no | MRS and MSR of DIT are undefined | PFR0.DIT = 0 | no `dit` |
| FEAT_MTE | no | MRS and MSR of TCO are undefined | PFR1.MTE = 0 | no `mte` (HWCAP2) |
| FEAT_RNG | no | MRS of RNDR and RNDRRS is undefined | ISAR0.RNDR = 0 | no `rng` (HWCAP2) |
| AArch32 | no | FPSR's N, Z, C, V read zero | PFR0.EL0 = 1 | none |
| SHA1/2/3, SM3/4, SVE, PAuth, BTI, DotProd, FCMA, JSCVT, LRCPC, BF16, I8MM | no | not offered | 0 | none |
| CTR_EL0 | 0x8444_C004 | MRS CTR_EL0 | DIC = 0, IDC = 0 | |
| DCZID_EL0 | block of 64 bytes (BS = 4) | DC ZVA | | |
| TPIDRRO_EL0 | 0 | MRS | | |
| FPCR, FPSR bits held | 0x07C0_0000 (AHP, DN, FZ, RMode); 0x0800_009F (QC and the cumulative flags) | MRS and MSR | | |
| Addresses | 48 bits (this section's windows) | | MMFR0.PARange is the kernel's | |

For the kernel track: the call of the owner's interfaces that carries this chip is `BehaviorSource::measure_instruction`
(`crates/behavior-source/interface.rs`, which `Executor` extends): measured on this executor, MRS gives the
`SystemRegisterChoices` above, a misaligned LDAR the LSE2 answer, SCVTF (fixed point, half) the FP16 answer, PMULL
(64-bit) the PMULL answer. The kernel turns them into `ProcessorFeatures::Arm64(Arm64Features)`
(`crates/kernel/arm64_features.rs`) and passes it as `supported` to `ProcessorInputs::choose_processor_features`
(`crates/system/interface.rs`). No owner call returns `Arm64Features` from an executor directly.

### 5. The trap cost and a kernel call end to end

| | ARM64 (Graviton4) |
|---|---|
| one trap, answered from inside the run (`tests/trap_cost.rs`) | 80.8 ns |
| one `getpid` end to end through the kernel on this executor (throwaway `callcost` guest and test in the kernel harness, 200,000 and 400,000 calls, the difference, median of 5) | 3,629 ns (3,544 ns before the windows, at `b9257a686`) |
| the same on the stand-in | 21,042 ns (21,004 ns) |

The kernel's own handling, not the trap, is most of a call: 81 ns of the 3.6 microseconds. Logs:
`fetched/run10-arm/callcost-before.log`, `containers-after.log`. The guest and test are in
`wcontainers-scratch/executor-wasmtime/callcost/` (not committed: the harness is the kernel track's).

### Next

X2's bar holds by my measurement at `dac03cd41` on both machines; the independent check has not run. Left: the 243 linter findings that wait
on the model's answers; a kept run outside window 0 (speed); code above 4 GiB (the array of slots covers only the first
4 GiB). X3 (the stand-in) waits on nothing from this branch.

## X2, 2026-11-26 evening: the orchestrator's three rulings (newest first; the sections after this one are older)

His main `ac696ea19` is still in the branch (MEASURED: `git fetch <his checkout> main`, FETCH_HEAD `ac696ea19`,
`git merge-base --is-ancestor FETCH_HEAD HEAD`). Merged: `origin/arm64-instructions` 39ec6ca78 (`46d0dc453`), and the
branch `arm64-instructions-for-wasmtime` made for ruling 2, at 70a17afc3 (`bb11b9c05`) and bd9d83dd8 (`53cbce1e9`).
Every owner interface file is byte-identical to his main (MEASURED: `git diff FETCH_HEAD HEAD` over the 30 folders with an
`interface.rs` on his main, leaving out `implementation/` and `conformance/`, is empty).

### READY FOR A CONTAINER: `53cbce1e9`

MEASURED, Graviton4, throwaway tree = `53cbce1e9` merged with `origin/kernel-port` 353987bad (no conflict, no patch: the
kernel track's harness already runs the kernel on this executor, and d77525c9d answers the trapped registers);
`cargo test --release -p wcontainers-executor-unicorn --features runtime --test hello --test busybox --test counterclock`;
logs `fetched/run9-arm/hb9.log`, `hb9b.log`:

| Test | Result |
|---|---|
| `hello_matches_reference` | passes |
| busybox | 3 passed, 1 failed, 1 ignored: `system` differs in 2 of 35 commands, the same two host-specific ones as before (`/proc/config.gz`, `/proc/sys` values) |
| counterclock | 2 of 2 (`counter_never_goes_backwards` failed at `9802b9416` until the kernel answered the trap) |

### What changed (commits on this branch)

| Commit | What |
|---|---|
| `cd2b7fc8e` | ruling 1, translator side: the ARM64 offer `KeptRegisters::Trapped` (was `CounterAccess::Trapped`) raises `TrapKind::SystemAccess` for every access EL1 keeps from EL0 as Linux sets it: DAIF, DAIFSet and DAIFClr (SCTLR_EL1.UMA clear), SCXTNUM_EL0 (TSCXT set), the timers, reads of the activity monitors, the counter, and the whole identity register space (FEAT_IDST), including the ones Linux gives no value; DC CVAU is never checked (the list: it never faults at EL0) |
| `52406c3bc` | ruling 1, executor side: translates under `KeptRegisters::Trapped`; a trapped MSR (immediate) reports its op0; a fault of DC CVAC or CIVAC is the list's `Undecoded` cache maintenance syndrome, not a `DataAbort` |
| `bb11b9c05` | ruling 2: merges 70a17afc3, the list's behaviors of a chip without FEAT_LSE2 (a misaligned ordered or atomic access is an alignment fault), without FEAT_FP16 (the half-precision fixed-point conversions) and without FEAT_PMULL (PMULL of 64-bit elements) |
| `53cbce1e9` | ruling 2: merges bd9d83dd8, the list's MRS and MSR (register) of a chip without FEAT_SSBS, FEAT_DIT, FEAT_MTE, FEAT_RNG, FEAT_FP16 and AArch32 |

What the list lacked and why, rows and the manual's words: `wcontainers-scratch/executor-wasmtime/NEEDED-FROM-ARM64-LIST.md`
(sections 1 to 4). Branch `arm64-instructions-for-wasmtime` (two commits on 39ec6ca78, pushed), for the orchestrator to merge
into `arm64-instructions`. MEASURED for bd9d83dd8 on Graviton4: clippy `-D warnings` on the arm64, measured and collected
crates clean; tests of `processor-architecture-arm64` (49 + 3 + 1), `collected` (3 + 3), `measured` (4 + 3) and
`behavior-source-recording` (10 + 4) pass; `this_chip_measures_as_its_baked_sample` passes (the Neoverse V2 still
measures as its sample: the new behavior is listed third).

### For the kernel track: what a program on this executor must be told

It runs on a chip without FEAT_LSE2, FEAT_FP16, FEAT_PMULL, FEAT_SSBS, FEAT_DIT, FEAT_MTE and FEAT_RNG. The identity
registers it now traps (the kernel answers them) and AT_HWCAP/AT_HWCAP2 must say so: ID_AA64MMFR2_EL1.AT 0 (no
HWCAP_USCAT); ID_AA64PFR0_EL1.FP and AdvSIMD 0 (no HWCAP_FPHP, HWCAP_ASIMDHP) and DIT 0 (no HWCAP_DIT);
ID_AA64ISAR0_EL1.AES below 2 (no HWCAP_PMULL) and RNDR 0 (no HWCAP2_RNG); ID_AA64PFR1_EL1.SSBS 0 and MTE 0 (no HWCAP_SSBS,
HWCAP2_MTE). INFERRED from the list; not checked against `d77525c9d`'s answers.

### The bar now (MEASURED at `53cbce1e9` unless marked)

| Run | ARM64 (Graviton4) | x86-64 |
|---|---|---|
| executor suite without the full-list tests | 23 of 23 | 23 of 23 |
| `tests/slice.rs`, the ten slice instructions | passes (10 of 10) | passes |
| `tests/time_slice.rs` | 4 of 4 | 4 of 4 |
| volatile-bytes 5, `wcontainers-wasmtime-direct` 5 | pass | pass |
| trap cost (`cargo test --release --test trap_cost -- --ignored`, fastest of 5 runs of 1,000,000 system calls) | 81.0 ns (82.8 at `6d3e773dc`, 80.2 before X2's trap changes) | 72.9 ns (78.9 at `6d3e773dc`, 74.6 before) |

Logs: `fetched/run9-arm/`, `fetched/run9-x86/` (`cost9.log`, `rest9.log`, `full9.log`).

Full list (`cargo test --release --test conformance -- --test-threads 6 agrees behavior_source`, `CriticalValueCut`):

| Commit | ARM64 | x86-64 |
|---|---|---|
| `9802b9416` | 143 instructions disagree | 143 |
| `52406c3bc` (rulings 1 and the first list commit) | 2 disagree: MsrRegister 4,833 of 118,437 states, Mrs 1,120 of 130,737; behavior source 3 of 4 (65 min; log `fetched/run8-arm/full8.log`) | the same 2 and the same counts (60 min; `fetched/run8-x86/full8.log`) |
| `53cbce1e9` | **0 disagree**: `agrees_with_precise_instruction_set` passes, and the behavior-source suite 4 of 4 (`measured_behavior_agrees_with_the_source` passes too); 5 of 5 in 94 min (`fetched/run9-arm/full9.log`) | the same: 5 of 5 in 104 min (`fetched/run9-x86/full9.log`) |

The 2 at `52406c3bc`, by encoding (MEASURED: a throwaway test over every generated state of the two, not committed):
under the Neoverse V2 choices, MRS and MSR of DIT, SSBS and TCO are undefined here and complete in the list; MRS of RNDR
and RNDRRS are undefined; MRS CTR_EL0 reads 0x8444_C004 (the list had 0xB444_C004 in the generic MRS, though its own
`MrsCtrEl0` already had the presented value); TPIDRRO_EL0 reads 0; MSR FPCR keeps no FZ16 and MSR FPSR no N, Z, C or V.
Every one is a chip without those features, which the list did not have: bd9d83dd8 adds it. The same test at `53cbce1e9`:
the new behavior meets every state the executor ran of both instructions (no encoding shows a disagreeing state).

`36f4725b4` (merges aba673597) changes only the comments of the new list items, for the linter; the full list was run
at `53cbce1e9`.

### The linter (`cargo reviewable check`, reviewable-rust da55b9d7 built on the machine, no model key)

MEASURED at `53cbce1e9`, findings by path over the whole workspace's run (102,561 in all): `crates/executor/implementation/wasmtime`
307, `crates/wasmtime` 102 (of these 409: 161 need the model's answer, `summary_unanswered` 111 and `name_unanswered` 50;
then `magic_literal` 75, `summary_not_one_line` 44, `summary_too_long` 32, `public_outside_interface` 26,
`number_constant_without_link` 18, `function_summary_not_third_person` 18, `conformance_not_run` 11, and 25 more of
nine kinds). The list's `system_register.rs` went from 117 to 111 with aba673597; the 6 left on the lines I added are 4
`public_outside_interface` (every field of that crate's types is `pub`) and 2 that need the model's answer. Working the
409 down is not started: it is the linter part of X2's bar.

### Next

X2's agreement bar is met by measurement at `53cbce1e9` on both machines: 0 disagreeing instructions on the full list, the
executor suite 23 of 23 plus the 2 full-list tests, the behavior-source suite 4 of 4. `e8806f744` changes only
function summaries (fmt, clippy and the suite without the full list rerun on x86: clean, 23 of 23). Left of X2: (1) the linter's 409 findings in the two crates (mine; 161 wait on a model key or the orchestrator's answers);
(2) "the top page of a 2^48 space accepted": a space is still 4 GiB, a change of the translator's contract (translator
track); (3) the independent check of this section. X3 (the stand-in) is on `executor-restart`; it waits on nothing from
this branch beyond `53cbce1e9`.

## X2 continued, 2026-11-26 afternoon

His main `ac696ea19` was already in the branch (MEASURED: `git merge-base --is-ancestor FETCH_HEAD HEAD` after
`git fetch <his checkout> main`). Merged: `origin/executor-restart` 914b4e9d1 (`18a5611a2`) and `origin/arm64-instructions`
31c296c51 (`6473ee15b`), no conflict. Every owner interface file is byte-identical to his main (MEASURED: `git diff
FETCH_HEAD HEAD` over every folder with an `interface.rs` on his main, leaving out `implementation/` and `conformance/`,
is empty; `crates/kvm`, `crates/linux-socket-options` and `crates/wasmtime` have an `interface.rs` his main lacks: API
crates of the tracks, not his).

### READY FOR A CONTAINER: `9802b9416`

hello and busybox run on this executor at `9802b9416` (MEASURED, Graviton4, throwaway tree = this commit merged with
`origin/kernel-port` 406fba566, the harness pointed at `WasmtimeExecutor` and one line in the kernel; patch:
`wcontainers-scratch/executor-wasmtime/hello-tree-throwaway.patch`; `cargo test --release -p wcontainers-executor-unicorn
--features runtime --test hello --test busybox`, log `fetched/run6-arm/hb3.log`; `counterclock` at `e4a430b6c`, log
`fetched/run5-arm/hb2.log`):

| Test | Result |
|---|---|
| `hello_matches_reference` | passes |
| busybox | 3 passed, 1 failed, 1 ignored: `system` differs in 2 of 35 commands, the same two host-specific ones as on the stand-in (`/proc/config.gz`, `/proc/sys` values) |
| `counter_never_goes_backwards` | fails, as the ruling makes it until the kernel answers the trap: `running.rs:172` "an execution ended on an exception no exit names: SystemAccessTrapped(SystemAccess { op0: 3, op1: 3, crn: 14, crm: 0, op2: 0, rt: 23, direction: Read })" |

What a container needs from the other tracks (none is this branch's):

- Kernel (`origin/kernel-port`): (1) `running.rs` `to_processor` names the new field: `process_state_controls: 0,` (the
  field arrived with arm64-instructions 58791651d; without it the kernel does not build on this branch). (2) Answer
  `Exception::SystemAccessTrapped(SystemAccess { op0: 3, op1: 3, crn: 14, crm: 0, op2, rt, direction: Read })` by
  emulating the read, as Linux's `do_el0_sys` handlers do: op2 2 (CNTVCT_EL0) or 1 (CNTPCT_EL0) write the kernel's clock
  in ticks at its frequency to `rt` (31 is the zero register: nothing written), op2 0 (CNTFRQ_EL0) writes that frequency;
  then pc + 4 and run on, no signal. Any other trapped access: SIGILL, ILL_ILLOPC, as Linux. Today `exit_of` panics on it.
  Then `counter_never_goes_backwards_across_saves` can lose its `runtime` ignore. (3) The harness's `runtime` feature names
  `WasmtimeExecutor` as `Back` (driver.rs, in the patch above). `handle_interrupt` needs no change: its `Terminate`
  already ends the slice.
- Runtime: build the executor with `WasmtimeExecutor::new(WasmtimeTranslatorConfig::default())`, which now bounds runs.

### What changed (commits on this branch)

| Commit | What |
|---|---|
| `492c943d8` | translator, guest-cpu, arm64: (1) a memory fault reports the address as the program computed it, tag included (`push_fault`, code.rs and full.rs: the fault address plus the distance between the program's address and the untagged one); (2) `Access::Modify` for an atomic read-modify-write: checked for read and write, a fault is a read where the page cannot be read, a write where it can (CAS, CASP, LDADD to SWP); (3) the ARM64 `Offer` (was `()`): `CounterAccess::Read` (default, key 0, today's output) or `Trapped`, under which a read of CNTVCT_EL0, CNTPCT_EL0 or CNTFRQ_EL0 raises the new `TrapKind::SystemAccess` (detail: the word); (4) MDCCSR_EL0, DBGDTR_EL0 and DBGDTRRX_EL0 read zero and DBGDTR/DBGDTRTX writes do nothing (MDSCR_EL1.TDCC clear) |
| `b547d187f` | executor: translates under `Offer { counter: Trapped }` and `ProgressCount::Kept`; a `SystemAccess` trap ends the run with `SystemAccessTrapped` at the MRS; the hook untags a fault address for pages and handler and keeps the tag in `DataAbort`; `WasmtimeTranslatorConfig::slice` (default `DEFAULT_SLICE`, 2^22 progress events): when the count reaches the slice's end, the stop hook calls `handle_interrupt`, as for an interrupt from outside; the stop flag is now the progress limit (raised = 0) |
| `33e3f9f78` | executor: at most 65,536 kept translations (each wasmtime module holds mappings; the full list hit the 1,048,576 map limit: "unable to make memory executable ... Cannot allocate memory (os error 12)" on both machines) |
| `6e358a5c3` | stand-in: `process_state_controls` reported clear (TODO marked, for X3) so the unicorn crate builds after the merge |
| `321fe3abe`, `6d3e773dc` | an alignment trap of an exclusive, acquire, release or atomic access carries the computed address; the executor reports it as `DataAbort { AlignmentFault, access, address }` (Write for STXR/STLXR/STLR, Read otherwise, as the list), no longer as a stack pointer fault |
| `e4a430b6c` | DC ZVA checks one byte at the register's address, so its fault reports that address, as the list |
| `9802b9416` | IC IVAU never faults at EL0 (the list: it never does) and hands the hook its untagged address |

For the translator track (origin `translator-port`), the translator-side commits are `492c943d8`, `321fe3abe`,
`e4a430b6c` and `9802b9416`: every module with a checked access changes (one more local and its copy per check; the fault path), so
TR1's WebAssembly hashes must be taken again; the default offer keeps key 0, so the description section is unchanged.
`translator-test` was adapted (the `()` offers, the new trap kind as SIGILL; its offer reads the counter, so none
traps). Its runner now gets tagged fault and alignment addresses; Linux gives `si_addr` untagged by default, so its
memory-fault and alignment stops should untag before comparing (INFERRED: layer 1 showed no such case, below).
The native track's `hardware-virtualization` tests pass `()` as the ARM64 offer in three places (tests/carry.rs:65,
178; tests/registers.rs:85): `wcontainers_arm64::Offer::default()`.

### The bar now (MEASURED unless marked)

| Run | ARM64 (Graviton4) | x86-64 |
|---|---|---|
| executor suite without the full-list tests | 23 of 23 | 23 of 23 |
| `tests/slice.rs`, the ten slice instructions | 10 of 10 (was 6) | 10 of 10 |
| `tests/time_slice.rs` (new: slices answered continue change nothing, terminate ends at the slice, no slice asks nothing, counter reads trap at their MRS) | 4 of 4 | 4 of 4 |
| volatile-bytes 5, `wcontainers-wasmtime-direct` 5 | pass | pass |
| clippy `-D warnings` all targets (arm64, guest-cpu, translator, translator-test, executor-wasmtime); rustfmt | clean | |
| trap cost (`tests/trap_cost.rs`, fastest of 5 runs of 1,000,000 system calls) | 82.8 ns at `6d3e773dc` (83.1 at `b547d187f`; 80.2 before) | 78.9 ns at `6d3e773dc` (74.6 before) |
| determinism probe (`tests/determinism.rs`, every listed instruction) | 0 instructions give two states (was 1, MRS of the counter) | 0 |
| translator crates' tests (`-p wcontainers-arm64 -p wcontainers-guest-cpu -p wcontainers-translator`) | all pass | |
| translator-test `valid`, `progress_count`, `smoke`, `checks`, `test_guest`, `decoding`, `layer1` | 65 pass; the 7 x86-64 ones need a reference machine; `sample_matches_the_cpu_in_chrome_arm64` needs the browser; `every_form_matches_the_cpu_arm64`: 1 form differs, MSR FPSR (reference FPSR 0x80000000, translated 0), a path these commits do not touch (INFERRED pre-existing, not rerun on the parent) | |

Full list (`cargo test --release --test conformance -- --test-threads 6 agrees behavior_source`, `CriticalValueCut`):

| Run | ARM64 | x86-64 |
|---|---|---|
| `agrees_with_precise_instruction_set` | fails at `e4a430b6c`: 33,322,792 states executed, 0 refused; 143 instructions disagree (538 this morning); 51 min | fails at `6d3e773dc`: the same 143 (classified the same, 131 + 11 + 1); 63 min |
| `next_state_after_an_error_executes_as_on_a_fresh_source` | passes | passes |
| `execute_agrees_with_execute_in_place` | passes (failed before: the counter) | passes |
| `execution_is_deterministic` | passes (failed before: the counter) | passes |
| `measured_behavior_agrees_with_the_source` | fails: "an instruction shows no one known behavior" (the disagreeing ones below; the 4 with no behavior now have one) | fails, the same |

So the behavior-source suite passes 3 of 4 (was 1 of 4).

Disagreeing instructions by cause at `e4a430b6c` on ARM64, first differing state of each (`scripts/classify.py` in scratch), 143 in all:

- 130: FEAT_LSE2. The list lets LDAR, STLR, CAS, CASP and the LSE atomics lie anywhere inside 16 bytes (a Neoverse V2;
  `Alignment::WithinSixteenBytes`, no other choice), so a state with x = 0x2001 on an unmapped page is a translation
  fault there; the translator requires natural alignment and gives an alignment fault (WebAssembly atomics trap when
  misaligned). Casp32, Caspl32, Caspa32, Caspal32, Stlrh, Ldarh, Stlr32, Ldar32, Stlr64, Ldar64, Cash, Caslh, Casah, Casalh
  and the rest of the CAS, CASP, LDADD to SWP, LDAR and STLR family. Either the list adds the choice of a chip before
  FEAT_LSE2 (an alignment fault, as `MisalignedExclusive::AlignmentFault` does for the exclusives: arm64-instructions
  track), or the translator implements LSE2 (a misaligned access inside 16 bytes done without a WebAssembly atomic:
  translator track, a question of its concurrency contract).
- 11: the translator takes as undefined what the list defines:
  - ScvtfScalarImmediate, UcvtfScalarImmediate, FcvtzsScalarImmediate, FcvtzuScalarImmediate and the four
    VectorImmediateImmediate forms (first word `5f1fe440`): immh = 001x, half precision, FEAT_FP16. The list's rows name
    only FEAT_AdvSIMD, so the half-precision encodings get no "without the feature" behavior, which rows naming FEAT_FP16
    get; the translator offers no FP16 anywhere (decode_simd.rs: "Half precision needs FEAT_FP16, which we do not
    offer").
  - PmullAsimddiffL, size 11 (`0ee4e040`): FEAT_PMULL, which the translator does not offer either; same list cause.
  - Both: the arm64-instructions track gives these encodings the behavior of a chip without FEAT_FP16 or FEAT_PMULL.
  - MsrRegister (`d51b4220`, MSR DAIF) and MsrImmediate (`d50340df`, MSR DAIFSet): the list has EL1 trap them
    (SCTLR_EL1.UMA clear: `SystemAccessTrapped`); the translator says undefined. The MDCCSR/DBGDTR cause of this morning
    is gone (`492c943d8`).
- 1: Mrs (`d5380000`, MRS MIDR_EL1): the list has EL1 trap every ID register read (FEAT_IDST); the translator answers
  in place with the values Linux's emulation gives.
- 1: Sys. At `e4a430b6c` its first differing state was IC IVAU (`d50b7520`) of an address above 48 bits, which the list
  says never faults and the translator checked: fixed in `9802b9416`.

The DAIF and ID-register causes are one question, for the orchestrator: should the executor trap every register the
list says EL1 traps (DAIF, DAIFSet/Clr, SCXTNUM_EL0, the timers, the activity monitors, the ID space), as it now does
the counter, so that the kernel answers them as Linux does (ID registers emulated, the rest SIGILL)? It is the same
offer switch in the translator (`CounterAccess::Trapped` would grow into "EL1 traps as Linux sets it"); it needs the
kernel to answer `SystemAccessTrapped` first, since a program that reads MIDR_EL1 (glibc does, given HWCAP_CPUID)
would then stop the kernel where today it reads Linux's value.

Re-measured at `9802b9416` (MEASURED, both machines, logs `fetched/run7-arm/full7.log`, `fetched/run7-x86/full7.log`):
33,322,792 states executed, 0 refused, 143 instructions disagree on each machine (49 and 50 min); the behavior-source
determinism tests pass on both. The causes are the four above; Sys's first differing state is now DC CVAC (`d50b7a20`)
of an unmapped address: the list gives the cache maintenance abort as `Undecoded { syndrome: 0x92000147 }` (EC 0x24,
CM and WnR set, a level 3 translation fault), the executor a `DataAbort`. Its fix is two small parts: the executor
reports a fault of DC CVAC or CIVAC as that `Undecoded` exception (mine, next), and DC CVAU, which the list says never
faults, stops being checked (translator: `CleanCache` does not tell CVAU from CVAC today, decode_forms.rs:191).

### Next

X2's remaining bar (full-list agreement) waits on: the list track for the FP16 and PMULL feature choices and the
LSE2 choice, or the translator track for LSE2; the orchestrator's ruling on the EL1-trapped registers (DAIF, the ID
registers). X3 (the stand-in) waits on the kernel and runtime compiling on this base: the kernel needs the one line above.

## What was built

- `crates/wasmtime` (new, the outside-API crate for wasmtime, in the layout of `linux-process` on `native-restart`):
  `interface.rs` is one safe trait `Wasmtime`; `implementation/direct` holds every `unsafe` use, each one marked line;
  `conformance` is its suite. The trait has seven methods: `with_host_memory` (the engine takes every linear memory
  from us), `new_host_memory` and `map_file` (a reservation with memory files mapped over it, which every store's guest
  memory is), `host_memory_bytes` (its bytes, only as `VolatileBytes`, through `volatile-bytes-pointer`'s
  `PointerAndLength`), `new_memory` (a store's memory over a host memory), and `call_with_trap_handler` with
  `with_trap_handler` (the trap handler of a run, reachable from the hooks the translated code calls, since a store's
  data must be `'static`).
- `crates/executor/implementation/wasmtime` rewritten on the owner's `Executor`, `Execution`, `MemorySpace`, `PageTable`
  and `BehaviorSource` (`WasmtimeExecutor`, `WasmtimeMemory`, `WasmtimePageTable`, `WasmtimeBytes`,
  `WasmtimeInterrupter`, `WasmtimeExecution`). 0 lines with `unsafe`, under the workspace's `forbid`.
  - A space: 4 GiB of guest addresses in a sealed memory file, mapped into one host memory; `map_from` maps the other
    space's file pages over it, `unmap_from` maps its own file back after punching the pages to zero, `copy_from` copies
    only the data extents of the other file (`SEEK_DATA`), carries its mappings and permissions. A state memory per
    space (blocks, the permission table, the array of slots), reached only through WebAssembly's own loads and stores
    (the module of the translator's test runner).
  - `run` is the loop "run until the next trap, then ask the handler": the hooks (system call, stop, memory fault, load
    code) ask the handler from inside the run; the guest's WebAssembly frames stay where they are. Retry of a fault runs
    the instruction again alone (`UNWIND_GO_TO_EXACT`). The interrupter raises the thread's stop flag with
    WebAssembly's own atomic store. Code is translated where a thread reaches it (bounded look-ahead), kept for every
    executor of the process by the hash of its bytes, dropped when written over (host writes, guest writes to a page
    that holds code, `ic ivau`, a lost execute permission, map/unmap/copy over it).
  - Threads of one space on several host threads: a change that no piece in progress may run past (a load, a
    narrowing, dropped code, a mapping) raises every other thread's stop flag and waits until none runs guest code, as
    the translator's contract asks; a thread that saw such a change leaves and runs again from its registers.
  - The behavior source runs one instruction on a scratch space per executor (cleared after each, made anew every 1,024).
- The old crate's files that served the runtime's own `Cpu`/`Execution`/`Executor` (the deserialize cache, the custom
  memory, the CLI, the ELF start reader, 12 test files) are gone.

## The bar (MEASURED unless marked)

| Run | ARM64 (Graviton4) | x86-64 |
|---|---|---|
| `wcontainers-wasmtime-direct` conformance | 5 of 5 | 5 of 5 |
| executor suite without the two full-list tests | 23 of 23 | 23 of 23 |
| volatile-bytes suite | 5 of 5 | 5 of 5 |
| clippy `-D warnings` all targets, the four new crates; rustfmt | clean | |
| trap cost (`tests/trap_cost.rs`, release, fastest of 5 runs of 1,000,000 system calls) | 80.2 ns | 74.6 ns |

The full-list tests (`cargo test --release --test conformance -- --test-threads 6 agrees behavior_source`, the set
measured from this executor by `list_translator_behaviors`, `CriticalValueCut`, all 4,430 listed instructions; logs
in scratch `fetched/full2-arm.log`, `full2-x86.log`):

| Run | ARM64 | x86-64 |
|---|---|---|
| `agrees_with_precise_instruction_set` | fails: 25,783,206 states executed, 0 refused; 538 instructions disagree (1,542,679 of their 4,885,104 states); 4 not compared (no known behavior) | the same 538, the same counts |
| `next_state_after_an_error_executes_as_on_a_fresh_source` | passes | passes |
| `execute_agrees_with_execute_in_place`, `execution_is_deterministic` | fail (the counter, below) | fail |
| `measured_behavior_agrees_with_the_source` | fails (the 4 with no behavior) | fails |
| time | 732 s | 878 s |

Before the step fix of `4bae8d25` the ARM64 run had 541: BR, BLR and RET to a misaligned address ended their own step
with the next fetch's alignment fault.

### The ten slice instructions (`tests/slice.rs`, `CriticalValueCut`, 78,836 states, both machines the same)

6 of 10 show one known behavior that keeps the translator's choices over every state: ADD, ADDS, CSEL, BRK, RDVL
(undefined), MRS CTR_EL0 (`CACHE_TYPE`). 4 do not: LDR (unsigned offset), STR, STP, LDR (post-index): 2,120, 4,524,
11,286 and 1,824 states disagree, and every one of these 19,754 states agrees with a behavior once its fault address
gets back the tag bits the behavior keeps. The translator reports the address of a faulting tagged access with its
whole top byte cleared (the ARM64 guest untags before the permission check and hands the hook the untagged address);
the known behaviors keep the top byte (`KeepsTopByte`) or clear only its top nibble (`ClearsTopNibble`). That is the
translator's to change (or a behavior the list lacks), not the executor's: the hook never sees the tagged address.
0 states refused. 4.3 s on ARM64 in release, 7.1 s in a test build.

### hello and busybox through the kernel (throwaway, not committed)

The kernel track's harness (`crates/executor/implementation/unicorn`, its files) is hard-wired to the stand-in. In a
throwaway worktree (this branch merged with `origin/kernel-port` 36bf10ee), its `runtime` feature was pointed at
`WasmtimeExecutor` (driver.rs 30 lines, layer1.rs 8; patch: `wcontainers-scratch/executor-wasmtime/kernel-harness-on-wasmtime.patch`):

- `hello_matches_reference`: passes on this executor.
- busybox: 3 passed, 1 failed, 1 ignored — the same as on the stand-in in the same tree: `system` differs in two
  commands on both (`/proc/config.gz` is absent in the reference container; `/proc/sys` `protected_*` and
  `perf_event_paranoid` are the rented host's). A first run on this executor also failed `files` on a timestamp's minute
  rolling over between ours and the reference; it passed on rerun.
- The merged tree's stand-in path does not build as it is: `origin/kernel-port`'s driver.rs still calls the
  stand-in's `refused_in_a_copy`, which `origin/executor-restart` dd61eb7c removed (for the kernel track).

## What each waiting track can start from

- Translator, TR4: from `4bae8d25` (or this status's commit). The measured set is in `conformance_run.rs`
  (`list_translator_behaviors`). The disagreements below are the translator's list to work through.
- Runtime, RT2; native, R2 and R3: the executor half of X2 is from `4bae8d25`. Construction is an inherent
  `WasmtimeExecutor::new(WasmtimeTranslatorConfig)` (open question 5); every executor of the process shares one engine,
  so a space made by one runs on any other.
- x86 front end, XF4: the executor is ARM64 only (`Arm64<User>`, the `wcontainers-arm64` guest); an x86-64 one needs
  the guest made a parameter of `engine.rs`, `thread.rs` and the block conversion. XF4 can start reading from `4bae8d25`.
- Kernel track: hello and busybox run on this executor with the patch above.

## Not reached, and why

- The executor suite's full-list agreement and the behavior-source suite: see the table above. Of the disagreeing
  538 instructions, the first differing state of each (`scripts/classify.py` in scratch over both logs):
  - 359: the fault address of a tagged access, as in the slice (the ST1 to ST4 and LD1 to LD4 families, the exclusives,
    the loads and stores of every addressing form).
  - 168: the LSE atomics (CAS, CASP, LDADD, LDCLR, LDEOR, LDSET, LDSMAX, LDSMIN, LDUMAX, LDUMIN, SWP in every size and
    ordering) report a fault on an unmapped page as a write; the list's behavior has a read.
  - 11: the translator takes as undefined what the list defines: MSR (register) and MRS of the debug registers
    (`d5130400` MSR op0=2 op1=3 CRn=0 CRm=4; `d5330100` MRS MDCCSR_EL0), SCVTF, UCVTF, FCVTZS and FCVTZU with fixed
    point (scalar and vector), and PMULL of 64-bit elements (`0ee4e040`).
  None is the executor's: in each the hooks hand on what the translated code reports.
- The behavior-source suite's determinism (`execution_is_deterministic`, `execute_agrees_with_execute_in_place`):
  `tests/determinism.rs` (ARM64, release): one instruction gives two states, `Mrs`, 80 states, all reads of the
  counter, which the clock hook answers with the host's monotonic nanoseconds. The executor interface has no clock the
  kernel could answer, so a read of the counter is the host's; the list's MRS behaviors leave it decided.
- `measured_behavior_agrees_with_the_source` fails at the 4 instructions with no known behavior (Hint, MsrImmediate,
  Sys, Sysl), as on the simulation.
- The brief's "top page of a 2^48 space accepted": not lifted. A space is 4 GiB: the translator's contract puts the
  array of slots (one 32-bit entry for each instruction address it covers) and the permission table (one byte for each
  page) in a 32-bit state memory, so code above about 4 GiB less 2 MiB cannot be placed. The kernel's first tier is
  4 GiB, below which it places the stack, the mmap base and programs (READ: kernel memory.rs `PLACEMENT_TIERS`).
  Lifting it is a change of the translator's contract.
- Several threads of one space at once run through the gate above, which no suite test exercises yet: the thread-test
  design review is owed to the owner first, so no such test was written.

## SECURITY

Lines with `unsafe` (raw word, `grep -rn unsafe`), before (`9aaaf77a`) and after:

| Crate | Before | After | Marked uses |
|---|---|---|---|
| `wcontainers-executor-wasmtime` | 62 (all code) | 1 (a comment in Cargo.toml), 0 in code | none: `forbid` from the workspace |
| `wcontainers-wasmtime` (interface) | new | 2 (doc comments), 0 in code | none: `forbid` |
| `wcontainers-wasmtime-conformance` | new | 0 | none: `forbid` |
| `wcontainers-wasmtime-direct` | new | 30 (28 outside comments) | 10, each `#[expect(unsafe_code, reason = ..)]` with a SAFETY comment: `unsafe impl LinearMemory` (2), `unsafe impl MemoryCreator`, the reservation's `mmap_anonymous`, the file's fixed `mmap`, `mprotect` of a memory the engine grows, `munmap`, `PointerAndLength::new`, the handler's lifetime erased (`transmute` of a `NonNull<dyn TrapHandler>`), and lending it back (`NonNull::as_mut`) |

- The direct crate's manifest has its own `[lints.rust] unsafe_code = "deny"` (an outside API's `implementation/direct`
  with marked exceptions); every other crate keeps `[lints] workspace = true`. No lint lowered, no linter exclusion, no
  UNSOUND mark.
- Bytes a guest can change are reached only through `VolatileBytes` (`volatile-bytes-pointer`); the state memory only
  through WebAssembly loads and stores.
- New dependencies: none from outside the workspace. The new crates use wasmtime 50.0.1, wasm-encoder 0.263.0, rustix
  1.1.6, blake3 1, thiserror 2 and zerocopy, all already in the lock file. The executor crate dropped aarch64-cpu,
  libc, mach2, rayon, object, gimli, pico-args, tempfile, postcard, serde, serde_bytes, tar, serde_json, flate2, zstd,
  sha2, build-rs, cargo_metadata, cargo-lock, and the paths to `runtime-single-kernel` and `docker`.
- The hostile-guest suite was not run: none exists; the thread-test design review is owed to the owner first.
- Other tracks' crates that named the old executor and no longer build against it (they did not build before either,
  through the runtime): `hardware-virtualization`'s tests (dev-dependency) and the unicorn harness's `runtime` feature.
