# Status: the graphics API crates, Direct3D part

Brief: wcontainers-scratch/orchestrator/restart-2026-11-25/brief-graphics-api-crates.md, with the orchestrator's runs of
2026-11-27 (this branch is the Direct3D half of the API track; the Gallium half stays on `graphics-api-crates`). Branch
`graphics-api-crates-direct3d`, made from f3af6417f. Marks: MEASURED (a run; its job and log named), READ, INFERRED.
Logs: wcontainers-scratch/graphics-api-crates/d3d/ (this run's in d3d/run-1127b/). Every job ran on the x86-64 machine
with `--jobs 12`.

His main: `git fetch` of his checkout's main gives ac696ea19, already inside this branch (`git rev-list --count
HEAD..FETCH_HEAD` 0, MEASURED): nothing to merge. origin/graphics-api-crates (ce6790aaa) merged with a normal merge
(9333bd4b4); only Cargo.lock conflicted (both sides kept: the Gallium direct crate's entry). No interface file of his is
touched by any commit of this branch.

## Run of 2026-12-21: the check's ANGLE survivor caught; command words, field values and failure lines named

His main is still d7ae62e25 (HEAD..FETCH_HEAD 0); all 47 interface.rs files of his are byte-identical to it. The run
changed only the generator's src and tests. Evidence: d3d/evidence/run-1270/.

- The check's 30 plants at 091a741a6 (ck70plants): 29 caught; C04 (EGL given ANGLE's file) survived. The pairing of
  each set with its files is now `files_of`, tested: EGL reads egl.xml alone, OpenGL ES gl.xml with ANGLE's added.
  A generation whose sets fail to classify fails with every set's failures, EGL's first, one to a line (tested).
- complete.rs reads a written field's value (`field_value`): a null entry is a field whose value is `Absent`, or `None`
  inside a table. `None` is named once (src/rust_types.rs `NONE_TEXT`, Debug of none checked). Failures are joined by
  `FINDING_SEPARATOR`.
- main.rs names each command word; tests/commands.rs runs `c-header`, `gallium-layouts` and `generate` with a name of
  no set (tests/written.rs runs the others). Shape's kind is its name and its suffix that name in snake case.
- Plants: 39 of this run's, all caught at e4fd3fc85 (gacWp2); P17 to P23 caught again at 08eaa4f9f (gacWp3).
  cargo-mutants over the run's diff at 08eaa4f9f: 52 / 46 / 0 / 0 (6 unviable). The check's own diff at 091a741a6:
  42 / 40 / 0 / 0 (2 unviable).
- Whole files glue, glue_hostile, glue_write, glue_call, emit and khronos/write at 9929254ca: shard 1 of 4 is now
  complete, 621 / 586 / 0 / 0 (35 unviable); all four shards 2,484 tested, 2,334 caught, 0 missed, 0 timeouts.
- Claims (fresh clones, rented ARM64): suite 361 + 3 + 1 + 7 passed, clippy 0 at 08eaa4f9f (gacWgen4); warnings and
  rustdoc 0 over 68 packages at c416527b2 (gacWwarn).
- Lint over the generator's src (linter 5a5146ba, 091a741a6 to 08eaa4f9f): 6,599 to 6,584; magic_literal 3,692 to
  3,671 (complete, khronos/mod, api and main each to 0); literal_restates_constant 555 (api.rs keeps 8).

## Run of 2026-12-20 (second): each Khronos count in its own type; each set read for its API

His main is still d7ae62e25 (HEAD..FETCH_HEAD 0); every file of his is byte-identical to it. The run changed only the
generator's src. Evidence: d3d/evidence/run-1268/.

- The check's four survivors (B11, B12, B13 and B15: a fixed GLsizei count at the compressed size, the handles count,
  the texts count and a slice's count) are caught by a test of made-up registry commands whose counts and sizes are
  GLuint or GLsizeiptr: each part carries the counting parameter's own type. Siblings: the value a form or an array
  takes (guarded, bounded, single, slice elements, plain values), the handles' kind, the multiplier and the slice's
  direction; S03 and S06 were caught only by the new tests. B14 and B16 caught too.
- The Khronos front end reads each set's files for the set's own API (EGL from egl.xml; OpenGL ES from gl.xml with
  ANGLE's file added); no API name is written there. A made-up registry test shows a require block of one API counts
  only for that API (an extension's for the API read, a feature's for its own); a made-up files test shows each set's
  read and that a missing or broken file fails named.
- One name per fact: the written tree's crates folder (src/tree.rs, 16 writing sites; undo.rs's copy removed), the GUID
  attribute (one GUID reader: emit's copy removed), the shapes the completeness check looks for, and the line comment
  start (shared with the C header reader). Each generation set says whether it writes glue. Eleven doc summaries of
  api.rs and emit.rs now hold their first sentence alone.
- Plants: 26 + 27 + 9 + 2, all caught (M07 first survived; a broken-file case caught it); the 15 classify plants
  caught again at 38b437147. cargo-mutants over the code diff: 42 / 40 / 0 / 0 and 3 / 3 / 0 / 0.
- Whole files glue, glue_hostile, glue_write, glue_call, emit and khronos/write at 9929254ca, in 4 shards of 621:
  shards 0, 2 and 3 complete, 1,863 tested, 1,748 caught, 0 missed, 0 timeouts, 115 unviable. Shard 1 is not
  complete: its first run was cut at about 590 of 621 (my clean-up removed its folder while it ran), its rerun at
  about 370 when the rented machine went down; neither had a missed mutant.
- Claims (fresh clones, rented ARM64): suite 358 + 1 + 7 passed, clippy 0 at 1ceea7119 (gacVgen6); warnings and
  rustdoc 0 over 68 packages at c900bc327 (gacVwarn; no crate under crates/ changed since).
- Lint over the generator's src (linter 5a5146ba at 9929254ca and 1ceea7119): 6,644 to 6,604; magic_literal 3,721 to
  3,692; literal_restates_constant 557 to 555; summary_not_one_line 322 to 311; summary_too_long 255 to 252;
  summary_unanswered 439 to 448 (new doc lines, no model key).

## Run of 2026-12-20: the check's nine survivors caught; no fallback type left; the tree's names shared

His main is still d7ae62e25 (HEAD..FETCH_HEAD 0); every file of his is byte-identical to it. The run changed only the
generator's src. Evidence: d3d/evidence/run-1266/.

- The check's nine survivors are caught, each by a test where the rule decides the answer: a structure's count field of
  each integer type (only `u32`, `u64` and `usize` count); typedefs of `u8`, `u32`, `i64` and a pointer, and
  enumerations of `u8` and `i64`, through the mirror, the read, the write and the value part; every number type through
  the hostile glue's known values, zeros, texts, refused answers, layouts, reads, random values and newtypes. Siblings:
  38 more plants (each type list cut to its unsigned, signed, `f32` or `f64` part at every site), all caught. The
  hostile glue's union reader now reads an `f64` member too (its doc said so; no written file changed).
- The three literal fallbacks are gone. A dropped count carries C's type of it (`Part::Count { c }`), and a count of no
  value form is refused; the Khronos count and size parts carry their value type; Gallium's value parameters are read
  without a guarded `unwrap_or`. `c_signature` reads the glued parts alone.
- src/tree.rs names the implementation folder, the direct folder, the source file and the manifest; 49 writing sites
  use them. The metadata's attribute names and the GUID's tail length are named.
- Plants: 9 + 38 + 29 + 16 + 49, all caught (one survivor, B08, caught by a new test; the Khronos registry API names
  decide nothing for the pinned registries, so that change was taken back). cargo-mutants over the code diff:
  75 / 68 / 0 / 0, 16 / 12 / 0 / 0 and 41 / 39 / 0 / 0; whole files (runtime, metadata, khronos/mod,
  gallium_recording, khronos/classify) 145 / 133 / 0 / 0.
- Claims at aa32c89f9 (fresh clones, rented ARM64): suite 354 + 1 + 7 passed, clippy 0 (gacUgen7); warnings and
  rustdoc 0 over 68 packages (gacUwarn).
- Lint over the generator's src (linter 0661c23a): 6,688 to 6,644; magic_literal 3,784 to 3,721;
  literal_restates_constant 552 to 557 (the shared names show more literals that restate them); summary_unanswered 424
  to 439 (new doc lines, no model key). Over the track's paths 54,759 to 54,715 (gacTlint2 to gacUl5).

## Run of 2026-12-19 (fourth): one const rule; Rust's number types as shared lists and helpers

His main is still d7ae62e25 (HEAD..FETCH_HEAD 0); every file of his is byte-identical to it. The run changed only the
generator's src. Evidence: d3d/evidence/run-1264/.

- The check's two sibling survivors are caught. N03: the registry reads a parameter by one rule (C11 6.7.6.1): a
  `const` word before the first `*` makes the pointee const, one after it a pointer, with or without a `<ptype>`; 11
  plants. N08: serialized() opens a test only when attribute lines alone stand between `#[test]` and its `fn` line; 4
  plants. C's `bool` in gallium's numbers is C's literal again (check item 4).
- src/rust_types.rs holds `INTEGERS`, `FLOATS` and `number_layout`, pinned to Rust's own `type_name`, `size_of` and
  `align_of`. The hostile glue's eleven type lists and its layout use them. `enum_integer`, `newtype_integer`,
  `is_count_integer` and `value_c` replace twelve repeated fallbacks, each tested. 71 of the 74 literal sites are gone;
  the f64 sample arm of the Khronos suite (reached by no command) is removed. Three unreached fallbacks keep their
  literal (gallium_interface.rs `number(b).unwrap_or`, glue_write.rs `count_c_type`, khronos/write.rs's count type).
- Plants: 93, all caught (gacTp0 to gacTp3; one survivor at 07c83f49f, E_enum_constant_use, caught at c2f14c470 by a
  new case). cargo-mutants over the code diff: 126 / 116 / 0 / 0 (10 unviable) (gacTmutd).
- Summaries made one line and third person in 14 files (doc lines only).
- Claims at c2f14c470 (fresh clones, rented ARM64): suite 342 + 1 + 7 passed, clippy 0 (gacTgen3); warnings and rustdoc
  0 over 68 packages at 07c83f49f (gacTwarn).
- Lint over the generator's src (linter 0661c23a): 6,866 to 6,688; magic_literal 3,888 to 3,784;
  function_summary_not_third_person 575 to 520; summary_not_one_line 372 to 322. Over the track's paths 54,937 to
  54,759 (gacSl3 to gacTlint2).

## Run of 2026-12-19 (third): the check's eight survivors caught; Rust's type names named once

His main is still d7ae62e25 (HEAD..FETCH_HEAD 0); every file of his is byte-identical to it. The run changed only the
generator's src. Evidence: d3d/evidence/run-1262/.

- The check's eight survivors are caught at 8e9964c9b (gacSplants3): V3, V16 and V17 by a test of every pair of
  adjacent precedence levels in both orders (C11 6.5); R11 and R12 by a text declarator test (`char *const`,
  `const void **`); L1, L2 and L3 by lines that only hold the start's text (after other text, spaces around, spaces
  after). Their 24 siblings (every other level swap, the typed registry rules, the C header reader's const and pointer
  rules, the other exact-line matches) are caught too, six after new tests.
- src/rust_types.rs names Rust's 13 number and bool type names once. 225 uses in code and 236 in tests take it; each
  constant's value and each use in code has a plant, all 238 caught (gacSu0 to gacSu3, gacST). 74 lines whose plant
  survived (unreached fallbacks and membership lists) keep their literal: they are the backlog, listed in the evidence.
  C's `bool` stays literal where it is C's.
- Summaries of gallium_values.rs and gallium_layouts.rs are one line, in the third person.
- Claims at b14339e6b (fresh clones, rented ARM64): suite 326 + 1 + 7 passed, clippy 0 (gacSgen6); warnings and
  rustdoc 0 over 68 packages (gacSwarn3); cargo-mutants over the run's code diff 379 / 368 / 0 / 0 (11) at 8e9964c9b
  (gacSmutd2).
- Lint over the generator's src (linter 0661c23a): 7,031 to 6,866; magic_literal 4,111 to 3,888;
  literal_restates_constant 494 to 559. Over the track's paths 55,102 to 54,937 (gacSl0 to gacSl3).

## Run of 2026-12-19 (second): the record-start guard; mapping, registry, recording and values literals named

His main is still d7ae62e25 (HEAD..FETCH_HEAD 0); every file of his is byte-identical to it. The run changed only the
generator's src and two new templates (templates/gallium/recording.rs, recording.toml). Evidence: d3d/evidence/run-1260/.

- The check's G25 is caught: a C++ `class` dump and an empty dump add nothing and the dumps after them are still read.
  Its siblings: a record now starts only at a line that is exactly clang's start line (G4, the check's equivalent
  corner, is now caught too); lines before the first start add nothing. K05 is caught by a test of identifier
  characters.
- mapping.rs: the 37 statements are named; `Row::ALL` is a slice with a test that it lists each row once in order.
- khronos/registry.rs: every element and attribute name is named; a version is read as major and minor with no
  unreachable fallback (a one-number version, an unreadable number and a third part each have a test); a text type whose
  last word is `const` has a test.
- gallium_recording.rs: the fixed source and manifest moved to templates; every literal of the rules is named; a fixed
  return value is for its type exactly (test).
- gallium_values.rs: every operator, prefix and text is named; a kept name is one whose first word is `pipe` (the same
  set as before; the written trees are unchanged); new tests for each integer constant form, precedence, two failures,
  names like `pipeline_*` and `PIPEX_*`, and the types written. The five number type names stay literal: as constants
  they made 134 other literals findings of `literal_restates_constant`.
- Claims at 3b3f88207 and before (fresh clones, rented ARM64): suite 323 + 1 + 7 passed, clippy 0 (gacRt10); every hand
  plant on a changed line caught (gacRp1 to gacRp9); cargo-mutants whole files gallium_values 123 / 123 / 0 / 0 (3),
  gallium_recording 38 / 38 / 0 / 0, mapping 2 / 2 / 0 / 0, khronos/registry 44 / 44 / 0 / 0 (1) at ed9ab173a (gacRw2);
  gallium_layouts 73 / 73 / 0 / 0 (2) at b435bd643 (gacRw3); over the run's whole diff 164 / 161 / 0 / 0 (3) at
  3b3f88207 (gacRn3); warnings and rustdoc 0 over 68 packages (gacRv3).
- Lint over the track's paths, each finding counted once: 55,137 to 55,102; magic_literal 18,033 to 17,877;
  literal_restates_constant 1,473 to 1,576 (other files' literals that now equal a named constant, mostly tests);
  summary_unanswered 4,378 to 4,395 (new doc lines wait on the model's answer) (gacQl2 to gacRl3).

## Run of 2026-12-19: the empty-word survivor; undo.rs, layout.rs and gallium_layouts.rs literals named

His main is d7ae62e25 (merged: ef2d1145e for fef01137c, a810f5c42 for d7ae62e25; HEAD..FETCH_HEAD 0); every file of his
is byte-identical to it. The run changed only the generator's src (names, undo, layout, gallium_layouts, cheader and
emit). Evidence: d3d/evidence/run-1258/.

- The check's N10 is caught: a test states `_BUFFER__DESC_` to `BufferDesc`. The plant N10b then showed the empty-word
  filter decides nothing (an empty word writes no character), so the filter is removed.
- undo.rs: the ten statements and the mark reader's texts are named; a new test states the whole failure of a mark no
  line matches. layout.rs: the primitive sizes, the empty record's alignment and the hidden-field prefix are named; a
  new test lays out made-up records by the C rules. The extra Com namespace decided nothing (L16) and is removed.
- gallium_layouts.rs: every literal is named; the row words are constant patterns; a row whose width is no number is
  not read (it was read as 0); a named union's dump has a test; the first line's depth check decided nothing (G05b) and
  is removed.
- Claims at a810f5c42 (fresh clones, rented ARM64): suite 317 + 1 + 7 passed, clippy 0 (gacQt3); plants of three rounds
  56 + 34 + 3 caught, survivors only K05 (unchanged line) and the three removed (gacQp1, gacQp2, gacQp4); cargo-mutants
  over the run's diff 85 / 83 / 0 / 0 (2) (gacQn3); gallium_layouts.rs whole 74 / 72 / 0 / 0 (2) (gacQw3); undo.rs
  12 / 11 / 0 / 0 (1) and layout.rs 72 / 72 / 0 / 0 at b02bbfe6b (gacQw1); names.rs 32 / 32 / 0 / 0 at 2af430415
  (gacQw2); warnings and rustdoc 0 over 68 packages (gacQv2).
- Lint, each finding counted once: magic_literal undo.rs 17, layout.rs 18 and gallium_layouts.rs 27 each to 0; the
  generator 11,259 to 11,227, magic_literal 5,911 to 5,849 (gacQl2).

## Run of 2026-12-18 (fourth): every row of the mapping rule decides one fact; the name writer's literals named

His main is still 97b730076 (HEAD..FETCH_HEAD 0); every file of his is byte-identical to it. The run changed only
tools/api-crate-generator/src/cheader.rs, names.rs and own_process.rs. Evidence: d3d/evidence/run-1256/.

- The check's five survivors (M03, M05, M11, M12, M22) are caught. `row()` was restructured so each arm takes a set of
  (type, stars, array) no other arm takes and decides the rest inside it: no plant on one tuple position is hidden by an
  earlier arm. One test states the row of each rule beside a declaration that differs from it in one fact.
- Two rules made general: a structure or an enumeration is named by its tag after `struct` or `enum` only (C11
  6.7.2.3; a typedef's bare name is in the ordinary name space, so `typedef int wc_info;` beside `struct wc_info` is no
  plain data: the check's M08 is decided this way); the bridge's memory is given back only by the structure's own
  `<name>_free`, as a shader is. Both bridge.h and the Gallium headers give the same rows: the written trees are
  unchanged (tests/written.rs 7 / 0).
- Code valid C never reaches is removed: the array check of the shader made (M04), the named `void` filter (M15b), the
  bit-field's parenthesis check (M19) and its empty width check (G02). A stray `#else` (K13) has a test: it changes
  nothing read after it. K05 (`[` in an identifier) stays: no valid C reaches it.
- names.rs: every literal is a named constant; three checks of `snake_case` that decide nothing are gone (a separator
  is only ever written after a letter or a digit); `PATH_SEPARATOR` moved here from own_process.rs (built only in
  tests). The reader's and the name writer's summaries are reworded (third person, one line).
- Claims at f5b158d9d (fresh clones, rented ARM64; later commits change comments only): suite 314 + 1 + 7 passed,
  clippy 0 (gacNt3); 93 plants, 92 caught, K05 survived (gacNp3); cargo-mutants over the run's diff 72 / 71 / 0 / 0 (1)
  (gacNn3); names.rs whole 33 / 33 / 0 / 0 (gacNw2); cheader.rs whole 208 / 202 / 0 / 0 (6) (gacNw3); warnings and rustdoc 0 over 68 packages (gacNv1).
- Lint (reviewable-rust 0661c23a), each finding counted once (the earlier runs' counts read the linter's output twice):
  cheader.rs 144 at 4d91edd44 to 116 (summary rules 0); names.rs 44 to 23 (magic_literal 18 to 0); the generator
  11,310 to 11,260, magic_literal 5,929 to 5,911.

## Run of 2026-12-18 (third): the check's two survivors; the reader's literals named; the backlog closed

His main is still 97b730076 (HEAD..FETCH_HEAD 0); every file of his is byte-identical to it. The run changed only
tools/api-crate-generator/src/cheader.rs. Evidence: d3d/evidence/run-1254/.

- The check's K06 and K08 each have a test: a prefix ends where its identifier ends (`PIPE_MODE_x, as PIPE_X`,
  `PIPE_MASK_R,G,B,A`), and a structure's name holds for its own body only.
- A `;` now clears the tag the field scan holds (C11 6.7.2.3): before, `struct pipe_x *` on the line before a function's
  name named the next function's body. Tested, with a tag in a return type, in an empty body and in a local.
- Every literal of the reader is a named constant (magic_literal 320 to 0, counted as the last run counted); the mapping
  rule's rows are constants. New tests: a basic type after another word is no name; an attribute after a body is part
  of its definition; every number type and declared value has its row; Mesa's EXCLUSIVE_CACHELINE; an empty list.
- Claims at 090f7d2a4 (fresh clones, rented ARM64): suite 311 + 1 + 7 passed, clippy 0 (gacMt4); plants of the last
  changes 19 of 19 caught (gacMp5); all 178 plants at a6ed15d37: 176 caught, K08 and Z04 survived, both now caught
  (gacMp4, gacMp5); cargo-mutants over the run's diff at 0c8879ce3 167 / 165 / 0 / 0 (2), cheader.rs whole 231 / 225 /
  0 / 0 (6) (gacMn8, gacMn9; later commits add tests only); warnings and rustdoc 0 over 68 packages (gacMv1).
- Backlog measured whole at c235b0b28 (later commits change only cheader.rs): emit.rs 691 / 647 / 0 / 0 (44), glue.rs
  368 / 336 / 0 / 0 (32), glue_c_caller.rs 182 / 169 / 0 / 0 (13), glue_hostile.rs 584 / 555 / 0 / 0 (29),
  glue_write.rs 370 / 346 / 0 / 0 (24). Every hand-written generator src file is now measured whole with 0 missed.
- Lint at 090f7d2a4 (gacMl5, reviewable-rust 0661c23a), cheader.rs as the last run counted: 522 to 244; magic_literal
  320 to 0. literal_restates_constant 24 to 46: tests state their values as literals, never by the constant they test.

## Run of 2026-12-18 (second): chains of three branches; identifier digits; the generator's backlog measured whole

His main 97b730076 is merged as 5214f0fdc, with no conflict; every interface file of his main, the root manifest,
reviewable-answers.toml and AGENTS.md are byte-identical to it. Evidence: d3d/evidence/run-1252/.

- A test states C11 6.10.1 over chains of three or more branches: only the first branch that holds is read (first,
  middle or last), `#else` only when none held, and a nested chain closes before its outer `#elif`.
- A test states that an identifier may hold digits and letters beyond ASCII, that a prefix may hold a digit
  (`PIPE_FMT2_`), and that a `;` inside a line does not stop a structure from being named.
- `#else` no longer marks its chain taken: C allows only `#endif` after it, so the mark changed nothing.
- Claims at 4ca777899 (fresh clones, rented ARM64): generator suite 303 + 1 + 7 passed, clippy 0 (gacLt1); plants 74 of
  74 caught, 2 baselines passed (gacLp1); cargo-mutants over the run's diff 3 tested, 3 caught (gacLn1); cheader.rs
  whole 228 / 222 / 0 / 0 (6) (gacLn2); warnings and rustdoc 0 over 68 packages (gacLw1). Lint (gacLl1, reviewable-rust
  0661c23a): on this run's lines, 3 `summary_unanswered` and 1 `magic_literal` (the `#else` text, as on the lines
  beside it).
- Backlog measured whole at 4ca777899 (tested / caught / missed / timeouts (unviable)): api.rs 22 / 20 / 0 / 0 (2),
  trust.rs 182 / 176 / 0 / 0 (6), glue_call.rs 245 / 227 / 0 / 0 (18), glue_record.rs 248 / 238 / 0 / 0 (10),
  glue_served.rs 72 / 69 / 0 / 0 (3), complete.rs 12 / 12 / 0 / 0, undo.rs 12 / 11 / 0 / 0 (1), names.rs 36 / 36 / 0 / 0,
  mapping.rs 2 / 2 / 0 / 0, runtime.rs 1 / 1 / 0 / 0, metadata.rs 27 / 19 / 0 / 0 (8), layout.rs 72 / 72 / 0 / 0,
  visibility.rs 100 / 100 / 0 / 0, main.rs 6 / 6 / 0 / 0; own_process.rs gives no mutant.

## Run of 2026-12-18: an `#ifndef` of a name not defined on Linux; the field scan's rules each tested

His main was 5b2c79fa0 at the start, already merged; a0bbf7260 came during the run and is merged as 212917887. All
46 interface files of his main, the root manifest, reviewable-answers.toml and AGENTS.md are byte-identical to it.
Evidence: d3d/evidence/run-1251/.

- A test states that `#ifndef` holds for each name the reader takes as not defined on Linux (`_WIN32`, `__cplusplus`,
  `_MSC_VER`, `DETECT_OS_WINDOWS`, `UTIL_ARCH_BIG_ENDIAN`), that `#ifdef` and `#if` of them do not, that `defined`
  needs no parentheses and that `#if 0` never holds.
- The keyword helper gives the words after the keyword with the white space at both ends gone; the trims after it that
  changed nothing are removed.
- The field scan names the declaration end and the identifier rule. A test states that a structure declared without a
  body names none, that a parameter is no field and that a pointer is no plain field.
- Claims at da19fe06f (fresh clones, rented ARM64): generator suite 301 + 1 + 7 passed, clippy 0 (gacKt4); plants 45
  of 45 caught, 2 baselines passed (gacKp5); cargo-mutants over the run's diff 32 tested, 30 caught, 0 missed, 2
  unviable (gacKn6); cheader.rs whole 228 / 222 / 0 / 0 (6) (gacKn7); warnings and rustdoc 0 over 68 packages
  (gacKw1). Lint (gacKl2): on the lines of this run and the last, only `summary_unanswered` and `name_unanswered`.
- Backlog measured whole at 52e106f0c (the files are the same at da19fe06f): gallium.rs 143 / 139 / 0 / 0 (4),
  gallium_glue.rs 141 / 136 / 0 / 0 (5), gallium_interface.rs 248 / 241 / 0 / 0 (7), gallium_values.rs
  127 / 124 / 0 / 0 (3). At da19fe06f: gallium_layouts.rs 74 / 72 / 0 / 0 (2), gallium_recording.rs 42 / 42 / 0 / 0,
  gallium_serve.rs 41 / 41 / 0 / 0, mesacompiler.rs 232 / 224 / 0 / 0 (8), khronos/classify.rs 75 / 71 / 0 / 0 (4),
  khronos/registry.rs 45 / 44 / 0 / 0 (1), khronos/write.rs 225 / 223 / 0 / 0 (2), khronos/mod.rs 4 / 4 / 0 / 0,
  kinds.rs 196 / 172 / 0 / 0 (24); khronos/sets.rs gives no mutant.

His main is f23032a82, merged as 603a547d6, then 7bc9e8d58, merged as b7432f9f2; neither conflicted. All his interface
files, the root manifest, reviewable-answers.toml and AGENTS.md are byte-identical to it. Evidence: d3d/evidence/run-1250/.

- The C header reader matches a keyword or a conditional directive followed by any white space, a line end or a tab as
  well as a space (C11 6.4): `struct`, `union`, `enum`, `typedef`, `#if`, `#ifdef`, `#ifndef` and `#elif`. The scan for
  fields' values reads a `struct`, `union` or `unsigned` alone on its line with the next line. Before, a keyword ending
  its line was missed; no header read has that shape, and the written tree is the same.
- The cleaned text keeps each line that is no preprocessor line with its line end; a test states it.
- The keywords are named constants.
- Measured whole with cargo-mutants (tested / caught / missed / timeouts, unviable): emit.rs 691 / 647 / 0 / 0 (44),
  glue.rs 368 / 336 / 0 / 0 (32), glue_write.rs 370 / 346 / 0 / 0 (24), glue_c_caller.rs 182 / 169 / 0 / 0 (13),
  glue_hostile.rs 584 / 555 / 0 / 0 (29), cheader.rs 228 / 222 / 0 / 0 (6).

## Run of 2026-12-17 (third): the check's survivors closed; one lookup per exception pair; the Win32 front measured whole

His main is 6ca7614f3 (his inline type parameters), merged as f7068bb6a: in the 20 graphics files where both sides
changed, this branch's newer code is kept, and five files this branch had removed stay removed. All his interface files,
the root manifest, reviewable-answers.toml and AGENTS.md are byte-identical to it. Evidence: d3d/evidence/run-1249/.

- A block comment inside a define is one space and the define goes on after it, over one line or two (C11 5.1.1.2).
- Only `System.Guid` is a GUID (16 bytes aligned to 4), and an `IUnknown` is a pointer though its namespace is not read.
- Only the two glue sets write glue; the two trait layers do not.
- Every lookup of an exception line by a pair (method and parameter, record and field) is one method of the generator,
  and a test asks it a pair whose halves come from two lines: bytes fields, initial data, Mapped data, count ranges,
  checked descriptions, the members of a list of descriptors, Gallium's client memory, its nullable parameters and its
  memory lengths, and the exports looked up by name. Checked descriptions and list members were looked up twice before
  (in the serving glue, the C caller and the descriptor parts); each now has one place.
- Three literals are named: the space a comment becomes, the line end, and the GUID's metadata name.
- The whole Win32 front is measured file by file (cargo-mutants; tested / caught / missed / timeouts, unviable):
  emit.rs 678 / 635 / 0 / 0 (43), glue.rs 368 / 336 / 0 / 0 (32), glue_write.rs 370 / 346 / 0 / 0 (24),
  glue_c_caller.rs 182 / 169 / 0 / 0 (13), glue_record.rs 248 / 238 / 0 / 0 (10), glue_hostile.rs 585 / 555 / 1 / 0 (29).
  glue_hostile.rs's one miss was a guard that only repeated what the unused-dependency dropper does (a hostile crate's
  dependency on another API's hostile crate, kept only when its code names it); the guard is removed, and the written
  tree is the same.

## Run of 2026-12-17 (second): the check's two survivors closed; layout, visibility and main measured whole

His main is 19c2f632d, merged (56a648599 for 118263972, c2bb878f0 for 19c2f632d); all 44 interface files of his, the
root manifest, reviewable-answers.toml and AGENTS.md are byte-identical to it. Evidence: d3d/evidence/run-1248/.

- The C reader keeps a character of several bytes and all the text after it. A comment becomes a space, as the C
  preprocessor makes it, and a line comment keeps its line's end, so a define before it ends there.
- An array of numbers is copied whole only when it has no width and no declared type; a made-up test states all three.
- The packing rule is tested in all three layout walks (wingdi.h's `BITMAPFILEHEADER` offsets), and a function pointer
  field (winuser.h's `WNDCLASSW`).
- `layout-check` and `once-check` are each reached by a test: the C file of assertions, which compiles against
  MinGW's headers, is kept in tests/ and compared; once-check's output is the report's section. The unused `census`
  command and two debug prints are removed. The set names and a trait-only set are tested.
- The export narrowing is tested on a made-up crate pair: a chain found only by a second pass, a field after a blank
  line, a narrowed structure's fields.
- own_process's guards each decide a test: a body that never ends fails at the 10 s limit (watched from a thread), a
  name that is no test fails, a process that ends badly fails, a body past the memory limit fails.

## Run of 2026-12-17: the check's six survivors closed; the backlog measured past Gallium

His main is 800d759c7, merged (e2d8f95a9); all 43 interface files of his, the root manifest, reviewable-answers.toml
and his channel, byte-source, internet-protocol-datagram and volatile-bytes crates are byte-identical to it. Evidence:
d3d/evidence/run-1247/.

- The loop guards of the five walks (handles, kinds, keys, define lengths, define values) are tested from above each
  loop, not only from inside it, so a guard that looks only at the walk's start no longer passes. Each loop test runs in
  a process of its own (src/own_process.rs: a time limit and a memory limit), so a walk that never ends, overflows its
  stack or grows without end fails that test by name instead of ending the test binary.
- The serving slice check is tested with a slice pointer the same as another. A count's own list now decides whether
  the count stays a parameter (`counted_list`), not any later pointer; a made-up plan states both cases.
- Every or-pattern of the Gallium files got a plant per alternative. Alternatives no input reaches are removed (the
  `int` mapping row, the colour arm of a whole-array copy, the recording's number returns but `u64`, the bracket pair
  of the parameter splitter); the parameter splitter is tested with text after a closing bracket. The define-length
  walk no longer records its start (that changed no answer); its test now holds a nine-define chain and a loop two
  defines down.
- Hangs removed: the C reader's comment loop and the mark reader now end on any text by their form.
- Backlog tests with an independent reference: layout offsets and sizes against d3d11.h, d3d12.h and wingdi.h (a
  packed record), and the export narrowing's line rules on made-up lines. The mark check counts distinct reasons as a
  set.

## Run of 2026-12-16 (third): the check's three survivors closed; the Gallium backlog closed

His main is b3d5106df, merged (1f9bba280 for f144a82fe, df8cba948 for 769dd5b9b, 997434309 for b3d5106df); all 42
interface files of his, the root manifest, reviewable-answers.toml and his channel, indexer, message, byte-source,
byte-sink, volatile-bytes and internet-protocol crates are byte-identical to it. Evidence: d3d/evidence/run-1246/.

- The check's survivors, each now caught by a test in which the rule decides the answer: a field whose array length
  names no define is recorded as unmapped (`a_field_no_rule_maps_is_recorded`, with every other unmapped kind of a
  field); a pointer planned twice is reported (`a_pointer_planned_twice_is_reported`); a pointer the same as another
  takes its rows from the plan given, not the generator's (`the_same_pointer_is_looked_up_in_the_plan_given`, and
  `a_made_up_plans_report_is_its_own`, which states a made-up plan's whole report). The equivalent `saturating_sub(1)`
  in the clang dump's depth is gone.
- Their siblings got the same plants: every use of the plan parameter read as the generator's PLAN (gallium.rs,
  gallium_serve.rs, gallium_interface.rs), and every recorded failure or problem dropped (gallium.rs,
  gallium_interface.rs, gallium_glue.rs, gallium_values.rs, gallium_layouts.rs). The serving glue's slice check and the
  trait layer's method writer now take the plan as a parameter, so made-up plans test them.
- The depth limits of four walks (handles 4, kinds 6, keys 8, define chains 4 and 16) are replaced by the general form:
  a structure or define the walk is already inside is not entered again. Tests read a nine-deep chain and two loops.
- Backlog closed with made-up tests: each operator of the expression reader, lone angle brackets, values past u32,
  values outside the subset, upper-case clashes; the clang comparison's whole reports; the C type of each number, field
  kinds, arrays of objects, bit-field checks, `held` and its lifetime, at-least sizes; counts, scalars, unions, a
  turn's return, counted handles, const-only number slices. Removed as reached by nothing: the `[f32; 2]` return rule
  (recording and trait layer), the screen guard on `Option<Self::Context>`, and a size skip no parameter order reaches.
  The expression reader advances through one method and reads tokens through a peekable iterator.
- Claims (fresh clones, rented ARM64). cargo-mutants over the run's diff at a1051a20d: 151 tested, 144 caught, 0
  missed, 0 timeouts, 7 unviable. Plants at 768c10de8: 64 plants, 59 caught, 1 survived (K38, the known equivalent in
  trust.rs), 4 end the test binary by a stack overflow (a loop guard dropped: the test's made-up loop recurses without
  end; shown one by one in dev-gacFo1-overflow.log). Generator suite at a1051a20d: 275 + 1 + 5 passed, clippy 0.
  Warnings at 997434309, 68 packages: check 0, rustdoc 0. Bar at 1f9bba280 (later commits change generator src and
  comments only): CHECKED 68; Direct3D 12's known 4; C caller 0 bad acceptances; IDENTICAL, SAME 5/5; windows-gnu
  status 0; lock file unchanged.
- Backlog, whole file (tested, caught, missed, timeouts), at 1f9bba280: gallium.rs 139, 139, 0, 0; gallium_glue.rs
  135, 135, 0, 0; gallium_interface.rs 241, 241, 0, 0; gallium_layouts.rs 72, 72, 0, 0; gallium_recording.rs 42, 42,
  0, 0; gallium_serve.rs 41, 41, 0, 0; gallium_values.rs 141, 138, 0, 3, then at a1051a20d 127, 124, 0, 0.

## Run of 2026-12-16 (second): calls that change nothing removed; Gallium's written crate checked; Khronos and Gallium measured

His main is b519060b1, merged (3bee43129); all 41 interface files of his, the root manifest and his channel, indexer,
message, byte-source, byte-sink and volatile-bytes crates are byte-identical to it. Evidence: d3d/evidence/run-1245/.

- The check's R17 (a `replace('\n', ..)` on a text that holds no line end) is removed, and so is every call of that
  kind found by a plant list made for it: each trim or replace in the code of cheader.rs, mesacompiler.rs, the
  gallium*.rs files and khronos/{classify,sets,registry}.rs replaced by a call that changes nothing. A survivor was read
  by hand: a call no input can change (a type's words are joined by one space; out parameters are never const; a
  comment's text is trimmed where it is stored; facts hold no quote) was removed, about 40 of them; one that C allows to
  matter got a test (a line continued before a Windows line end, an indented or spaced preprocessor line, a spaced
  function pointer name, an empty parameter list, spaced array lengths and widths, spaced tags). `container(..)
  .is_some_and(|_| false)` (always false) went too. Gallium's interface had its own copy of the glue's array length:
  it now calls the glue's one.
- Gallium is now checked like the others: tools/api-crate-generator/fetch-mesa.sh fetches the pinned Mesa 26.3.1
  headers (each by checksum) and makes u_format_gen.h with Mesa's own script (its checksum pinned too), and
  `gallium_written_equals_the_tree` compares every file of crates/gallium and the three reports (kept in tests/).
- Khronos: tests on made-up registries state each value type, each parameter and return guard, stale exception lines,
  groups, per-API values and version order. Gallium's plan check takes the plan as a parameter, so made-up plans test
  its pointer, structure and same-as checks and each row guard of the mapping rule.
- Claims (fresh clones, rented ARM64). The run's lines, at 32977c9e9: cargo-mutants over the run's diff, 200 tested,
  192 caught, 0 missed, 0 timeouts, 8 unviable; the plant list (one type-keeping no-op per trim or replace call of the
  files above, and five on fetch-mesa.sh's pins and output), 117 caught, 2 survived: K38 (equivalent, trust.rs) and a
  `union ` strip in gallium_interface.rs that this run did not touch (backlog). Generator suite with all five written
  trees: passed in both plant baselines. Bar at 9d4c1140e (later commits change generator src only): CHECKED 68;
  Direct3D 12's known 4; C caller 0 bad acceptances; IDENTICAL, SAME 5/5; windows-gnu status 0; lock file unchanged.
  Warnings at 513bbdf36: check 0, rustdoc 0 (68 packages).
- Backlog (whole file: tested, caught, missed, timeouts). khronos/{classify,sets,registry}.rs: 120, 99, 16, 0 at
  3bee43129, then 120, 115, 0, 0 at bbd65220c. Gallium at d5d47d6af: 854, 737, 95, 3 (gallium.rs 148, 126, 18;
  gallium_glue.rs 141, 122, 15; gallium_interface.rs 258, 227, 25; gallium_layouts.rs 74, 59, 13; gallium_recording.rs
  44, 38, 6; gallium_serve.rs 40, 38, 2; gallium_values.rs 149, 127, 16, 3 timeouts). At bbd65220c: gallium.rs 147,
  140, 3; gallium_layouts.rs 74, 61, 11; gallium_glue.rs 141, 122, 15.

## Run of 2026-12-16: the check's weak tests; cheader.rs and mesacompiler.rs closed

His main is a624cf9d8, merged (8b448cbf1 for bb919da64, 75c29dec6 for a624cf9d8; Cargo.lock both sides kept); all 41
interface files of his are byte-identical to it. Evidence: d3d/evidence/run-1244/.

- The check's weak tests: the field-family test now has a family in the nested structure and a body opened on the line
  after a `;` declaration; the enumeration test has a tag and a typedef name together. Plants Q13, Q20 and Q21 are
  caught. Siblings: a handle needs the `wc_` prefix, an enumerator keeps its whole expression, both copies of one body
  are structures, a parameter list may start with a function pointer, a `:` in an array length is no bit-field.
- mesacompiler.rs: tests on made-up bridges state every mapping rule the tree's bridge leaves out. Unreachable code
  removed: the `Option` out type, the `after` lines of an out structure, the enumeration return arm (a number's arm
  gives the same). A function is by stage when its types are; a header comment holding `@` no longer marks it.
- cheader.rs: the statement split uses `split_once` (no arithmetic, so no plant can make it endless); the census
  commands have tests.
- Claims (fresh clones, rented ARM64): whole-file cargo-mutants of cheader.rs + mesacompiler.rs at c3b4d4673: 459
  tested, 445 caught, 0 missed, 0 timeouts (was about 477, 394, 67, 2). Hand plants at c3b4d4673: 56 caught, K38
  survived (equivalent). Bar at b02a040cb: CHECKED 68; Direct3D 12's known 4; C caller 0 bad acceptances; IDENTICAL,
  SAME 5/5. Generator and warnings at 75c29dec6: 221+1+4 passed, clippy 0; check 0 and rustdoc 0 warnings.

## Run of 2026-12-15 (second): his main followed; the check's items; the Mesa compiler's oracle

His main is 99aace7d2, merged twice (0a1ec2b28 for 4a0b92c4a, 9ec7ff11d for 99aace7d2); all 37 interface files of his
are byte-identical to it. Evidence: d3d/evidence/run-1243/.

- The check's items: a fixed array the callee writes has its own test (K22 and K23 caught by it); a keyword escapes to
  `name_`, never `r#`, stated by a test (the `r#` strip has nothing left to strip); K38 at trust.rs:330 is an equivalent
  plant (the outer parentheses cannot start a match) and stays; the lock file note: fb73dc99 also added `thiserror`
  edges for metal and shader converters (no new package). Who owns crates/shader-converters is still not settled.
- The Mesa compiler: `mesa_compiler_written_equals_the_tree` writes crates/mesa-compiler from the tree's bridge headers
  and compares the five files and the report (tests/report-mesa-compiler.txt) byte for byte. Made-up C headers state
  the C reader's conditionals, function pointers, nested bodies, enumerations, handles and a last statement with no `;`.
- Claims (fresh clones, rented ARM64). Generator at 98ef816ee: 207+1+4 passed, clippy 0. Bar at 9ec7ff11d (later
  commits change generator src only; the written tree is identical): CHECKED 68; Direct3D 12's known 4; C caller 0 bad
  acceptances; IDENTICAL, SAME 5/5; lock file unchanged. Warnings at abb2aa097: check 0, rustdoc 0. Hand plants at
  98ef816ee: 5 caught, K38 survived (equivalent). The run's non-test lines: none left (cargo-mutants, guard and
  two-value plants list 0 sites).
- Backlog (whole file: tested, caught, missed, timeouts): emit.rs 678, 635, 0, 0 (was 670, 627, 0, 0); glue_call.rs
  245, 227, 0, 0; glue_write.rs 374, 350, 0, 0 (both now measured clean); kinds.rs 196, 172, 0, 0; glue_served.rs 72,
  69, 0, 0; cheader.rs + mesacompiler.rs, first measured: 477 tested, 391 missed, then 477, 328, 133, 2 with the Mesa
  oracle, then 472, 392, 66, 0 with the header tests (at 1b4971747, while the statement split was briefly rewritten;
  its five original mutants, two of them timeouts, are back with the original lines). What is left of cheader.rs is
  reached only by Gallium's generation (Mesa's pinned headers, not in the tree) and the census commands.
- Lint (owned paths): 54913 to 54925, all +12 `summary_unanswered` on the new tests (it records a model's answer, which
  no run here asks for); no `error_without_text` in this track's crates (26 in the tree, 3 in crates/opengl).

## Run of 2026-12-15: his main followed; the cut-off run's survivors closed; glue.rs's slice

His main is 8bb8415ef, merged (64248c2f6); every interface file of his is byte-identical to it. Evidence:
d3d/evidence/run-1242/, and run-1241/ for the run of 2026-12-14 that a usage limit cut off before its report (its ten
commits, 78cd63297 to d86bc261c, are pushed and carried here).

- The cut-off run's work, now reported: his `warnings = deny` main merged; the doc links it rejects repaired; every
  metal and shader converter error case given its text; each generated manifest names only the packages its code names
  (test-only ones as dev-dependencies; directx's Windows-only ones under its Windows target); the name de-duplication no
  set needs removed; trust.rs's text parsers walked by iterators and tested; a pointer classified by its parts.
- The cut-off run's own lines had 27 surviving and 11 unreached argument plants (its gacAa1, never reported). Each is
  closed: a failure carried through each `?` of the dependency pass (a missing manifest, a folder that may not be listed,
  a file taken in that is missing or is a folder; at generation, a crate file that cannot be read, now named
  `DEPENDENCIES:`); a codec's field read and written under one carrier (a field with no writing has no reading); a
  nested record's byte form found in one place (`nested_codec`); a path from no crate taken by `outside_data_path`,
  `outside_guid_path`, `outside_status_path` and `outside_enum_path` instead of a `NOWHERE` that equals the far value;
  the lent record found in one step; made-up tests for a held text, a nested array in a dotted namespace, a GUID by
  pointer and by value, the picked member's offset, a lent line on another structure and on one not read.
- glue.rs's whole-file misses (its slice): the pointer written through is one local (`written`) with its truth table
  tested; an interface by pointer is judged by the interfaces read (IUnknown's namespace is always read), the forwarding
  `uint64s` method is gone, and the counted-by-pointer and not-yet rules lost clauses they imply. Made-up tests state a
  refusal's writes, unjudged numbers reached by parameter, structure and return, each counting rule, and objects out of
  several kinds (the most derived first).
- Dropped or weakened: none of what is generated changed (the written tree is identical). The two rules above now check
  fewer clauses: an array out counted by pointer must be the one out (the count of such arrays and of counts followed
  from it), and a not-yet line needs a status and no out (a status already means no other return).
- Claims (fresh clones, rented ARM64). Generator at 8d9a97f97: 200+1+3 passed, clippy 0. Bar at e77400c4f (later
  commits change generator src only): CHECKED 68; Direct3D 12's known 4; C caller 0 bad acceptances; IDENTICAL, SAME
  5/5; windows-gnu directx status 0; lock file unchanged. Warnings at e77400c4f: check 0, rustdoc 0 over 68 packages.
  cargo-mutants over the run's lines at e725e0151: 198 tested, 183 caught, 0 missed, 15 unviable. Guard plants at
  aceeda952: 136 sites, 134 caught, 2 unviable. Hand plants at 8d9a97f97: 7 caught, 6 not applied (code removed; P03's
  line changed, rewritten in plants1242.py). The machine was lost at 15:05 UTC with the final runs at 29a6b91c6 in
  flight (two-value and guard plants, cargo-mutants over the run's lines and over glue.rs, emit.rs, glue_call.rs and
  glue_write.rs whole, hand plants): those claims are owed. The last two-value run with a verdict (e725e0151) had 7
  survivors and 3 unreached; each is closed by a later commit, not yet measured.
- Backlog (whole file: tested, caught, missed, timeouts): glue_call.rs 245, 227, 0, 0 (e725e0151, while the disk was
  low: its unviable count is not checked); trust.rs 183, 177, 0, 0 (1a04d826, the cut-off run; was 237, 182, 42, 7); glue_call.rs and glue_record.rs 493, 465, 0, 0
  (b5ed45b15); emit.rs 670, 627, 0, 0 (9396c5d85, was 636, 591, 0, 2); glue_write.rs 374, 350, 0, 0 (9396c5d85);
  glue.rs 387, 334, 22, 0 (9396c5d85, was 399, 332, 34, 2), and at 0e7170509 3 missed of the runs that finished (the
  disk filled during it), each closed since. Runs during the full disk (glue.rs at 0e7170509, emit.rs and glue_write.rs
  at e725e0151) counted build failures as unviable and are not claims.

## Run of 2026-12-14 (third): the check's non-blocking items; the C caller's misses; four files measured whole

His main is still 0aa6cf409, merged; every interface file of his is byte-identical to it. Evidence:
d3d/evidence/run-1240/.

- The check's non-blocking items: the dead `renamed` clone in the served exports is removed (the check's S01 now does
  not apply); the written-file failure test takes its two failure texts from the system itself, not from Linux's
  errno text. AC2's harness evidence (the attack tests, the fuzzing over the 27-method slice, run-harness.sh) is
  history only since the slice set's removal: the whole set's hostile, effects, lies and C-caller suites test re-entry.
- glue_c_caller.rs: each C type is stated by a test (C's `<stdint.h>` widths); an out-pointer past the masks' 32 bits
  fails generation in one place (`null_answered`), for an optional or a required one, and the scattered `< 32` guards
  are gone; the kinds a call makes (an array of objects, a bound object) are stated by a made-up test.
- Loops no mutant can make endless: the declared values' runs (kinds.rs) are built from a sorted set.
- Code reached by nothing, removed (each shown by a surviving plant first): the served crate's name de-duplication and
  its `r#` strip (`escaped` appends `_`, never `r#`), the slots' name de-duplication, out_bits' fallbacks, and in
  glue_write.rs the shape filter of lengths.rs, the absent-shape check, an optional-structure arm and two arms equal to
  their `_` arm. A checked parameter that no read judges now fails generation (a made-up test reaches it), instead of
  a check written after the read that nothing reached.
- Direct3D 12's front links no private item from public docs (4 rustdoc warnings; 0 left in this track's crates).
- Claims at bbd6995cb (fresh clones, rented ARM64): hand plants 40 of 40 caught by a named test (S01 does not apply);
  guard plants 22 of 22; two-value plants 0 survived, 0 unreached; cargo-mutants on the run's lines 34 tested, 30
  caught, 0 missed, 4 unviable; the generator's tests 172+1+3 passed, clippy 0. The bar at 6c76c704e (the generator's
  test of a returned value is the only later change): as before (CHECKED 68; Direct3D 12's known 4; C caller 0 bad
  acceptances; IDENTICAL, SAME 5/5; lock file unchanged).
- With the owner's coming `warnings = deny` (his uncommitted root manifest): `cargo check --all-targets` gives 0
  warnings over the 68 graphics packages; `cargo doc --no-deps` 67, none in this track's crates (metal 28, gpu 29,
  shaders 6, graphics-test 4).
- Backlog (whole file, cargo-mutants: tested, caught, missed, timeouts): glue_c_caller.rs 182, 169, 0, 0 (was 203,
  174, 16, 0); kinds.rs + glue_served.rs 271, 244, 0, 0 (was 282, 253, 0, 2); first measured: glue_record.rs 248, 238,
  0, 0; glue_hostile.rs 585, 556, 0, 0; glue_write.rs 394, 354, 12, 1, then 377, 348, 1, 1 after the removals, and the
  last miss and the timeout's code are closed since (the miss by a test, the timeout's loop removed).

## Run of 2026-12-14 (second): the check's survivors; Khronos's misses; the spike's slice removed

His main is 0aa6cf409 (the `rejoin` rename), merged; every interface file of his is byte-identical to it. Nothing of
this track calls `unsplit`. Evidence: d3d/evidence/run-1238/.

- The check's survivors, each with a test that states the right value: a method whose driven call cannot be made (a
  sink) is left out of the calls driven (`drive_one`); an export whose stripped name is a keyword takes its mark
  (`CreateType` to `type_`); an interface no kind derives is `()`, owned a base's row and borrowed Unmapped, each listed.
  The dead rename in `export_signature` is gone.
- emit.rs's two whole-file timeouts (`pointee` to None, the slice's `delete !`) are caught by named tests as hand
  plants.
- khronos/write.rs: the nine misses each have a test (a handle kind only returned, an EGL bool, which handle a destroy
  ends, a returned bool, the C type of a command the glue calls, a form of the other registry naming its parameter).
  The Khronos test compares every written file, the manifests too; the four `direct` manifest templates
  (egl, opengl-es, gallium, mesa-compiler) are now the tree's.
- The `direct3d-11-slice` set and the spike's harness are removed: nothing built their output, and the whole set's
  hostile crates test what the harness did (re-entry from inside the bytes included). Its 17 "no named text" failures
  were the rows a slice cut: the hostile crate now lists only rows the set carries (`never_reached`), and a row naming
  no method of the metadata fails generation as stale.
- No error case of this track's crates lacks its text: the linter's `error_without_text` finds 79 in the tree, none in
  this track's paths.
- The recorders, hostile sets and suites are written for every API with a top-level trait (one filter, both sides
  reached by COM and the others); the C caller's two repeated recorder lines are gone. A test blocks each glue file in
  turn and states generation fails there with the writer's own failure.
- Claims at 7270167b3 (fresh clones, rented ARM64): the bar as before (CHECKED 68; Direct3D 12's known 4; C caller 0
  bad acceptances; IDENTICAL, SAME 5/5); hand plants 64 of 64 caught by a named test; guard plants 16 of 16;
  two-value plants 0 survived, 0 unreached; cargo-mutants on the run's lines 48 tested, 46 caught, 0 missed, 2 unviable.
- Backlog (whole file, cargo-mutants: tested, caught, missed, timeouts): khronos/write.rs 225, 223, 0, 0 (was 225, 214,
  9, 0); kinds.rs + glue_served.rs 282, 253, 0, 2 (was 283, 253, 0, 3); glue_c_caller.rs, first measured, 203, 174,
  16, 0 (one of them, `!sliced_here`, since removed).

## Run of 2026-12-14: every planned lie stated by an assertion; one place per lookup

His main is b2c3450ba, already merged (his UDP commit badf629ac did not load: crates/internet-protocol-address is not
committed; it has since left his main). Every interface file of his is byte-identical to it. Evidence:
d3d/evidence/run-1237/.

- B1: a test calls each of the five methods of the bytes a Map lends directly and states that `At(n)` is told inside
  the nth of them. B2: a lying plan of bytes, then an honest plan, a plan of the methods or a plan of two lies, tells
  no lie in the bytes; a plan of bytes ends a plan of the drops.
- Every lies and effects test starts honest within 10 s (no lie, no re-entry, no lie of identity, nothing blocked),
  asserted: a test that failed while a blocking lie was planned no longer leaves the next one blocked.
- The two exact-call tests are a program of their own (tests/planned.rs), so a lie that makes a drive never return
  cannot keep them from running; `due` is tested in each hostile crate itself.
- The faces of a kind are found in one place (`face_keys`), seven lookups replaced; a table entry is a text (empty
  where it fails generation); a parameter's text form is one match; an object handed out names its own row; the
  driver's methods and exports share one path (`drive_one`) and a maker takes the driven call made once; the kept
  count, the newtype value, a method's refusal, another library's export and an export's trait signature are each one
  function, used at every place that did the same.
- The terse texts of nir's and shaders' error cases say when each happens.
- Plants: hand plants 47 of 47 caught by a named assertion (none by a time limit); guard and pattern plants over the
  run's lines 32 of 32; two-value argument plants 125 caught, 0 survived, 0 unreached; cargo-mutants over the run's
  lines 103 tested, 90 caught, 0 missed, 13 unviable. Bar at 4fa1d7bf5 as before (CHECKED 68; Direct3D 12's known 4).
- Backlog (whole file, cargo-mutants: tested, caught, missed, timeouts): glue_call.rs 223, 205, 0, 0 (was 4 missed);
  emit.rs 642, 596, 0, 2, 44 unviable (was 643, 598, 2, 1): the two timeouts left are `pointee` -> None and the
  slice's `delete !`.

## Run of 2026-12-13 (third): buffer doubles that never panic; patterns planted

His main is still b2c3450ba, already merged; every interface file of his is byte-identical to it. Evidence:
d3d/evidence/run-1236/.

- B1: the fuzzer's fixed array argument is `&Default::default()`, with no by-value operand and no prefix computed;
  then its `starts_with("&[")` operand was planted and decided nothing (only a fixed array by reference has a `;`
  there), so the condition is the `;` alone.
- B2: `object_enums` asks the top-level trait's name inside each of its four writing parts only; COM reaches none.
- The plant tool plants patterns (new): each `if let`/`while let`/let-chain operand and each `let ... else`, as never
  matching and as always matching (each binding given its type's far value, else its default, else a probe).
- The buffer doubles (`LyingBytes`, the bytes a Map lends) lie only by re-entering or blocking (`BytesWay`): the
  buffer traits promise never to unwind. The bytes' lies are planned apart (`plan_bytes`); the tests that existed only
  for their panics are gone, and two tests state when each double lies, call by call.
- The check's C09: COM holding DXGI's namespace but sliced to no method is accepted, which pins the slice before the
  top-name check.
- Backlog: `is_version`, the slice's export rule (an implied operand dropped), `record_name`'s clashes, `type_generic`'s
  forms and where the slice's harness goes are tested. The `direct3d-11-slice` set fails its completeness check (17
  methods of no named text); its harness is written before that check.
- Every case of the error types in direct3d-11, direct3d-12 and DXGI's fronts, gpu, shaders and nir carries its text
  (`thiserror`); the two types that had a `Display` keep its texts.
- Claims at 07138f218 (fresh clones, rented ARM64): the bar as before (CHECKED 68; Direct3D 12's known 4 failures; C
  caller 0 bad acceptances; IDENTICAL, SAME 5/5); hand plants 28 caught and 5 caught by the 3000 s limit, 0 survived;
  cargo-mutants over the run's generator lines 5 of 5 caught; guard and pattern plants over the last seven runs' lines
  153 caught, 1 unviable, 6 survived (always-matching `if let`s of older lines: in five the not-matching side is
  reached by no test, in one the made-up value falls in the arm that does nothing; open, first in the next list).
- emit.rs backlog (whole file): 643 tested, 597 caught, 2 missed, 2 timeouts (was 644, 588, 13, 1).

## Run of 2026-12-13 (second): every rule tested at every position; guards planted

His main 60c38d78a (no-unwind buffer methods, the channel's message length) and then b2c3450ba (the old internet
protocol crate gone) merged with normal merges; every folder of his with an interface.rs is byte-identical to it.
Evidence: d3d/evidence/run-1235/.

- B1, B2: `supertraits_of`'s refusals are tested as tables: an API naming itself at every position among up to four
  others, one API named twice at every pair of positions, one not in the set at every position, each with the subject
  at every place in the set; distinct names pass as their positions in any order.
- B4: `top_name` has no default any more. `Generator::over` refuses an API with no top-level trait (COM's) that holds
  an interface or is named as a supertrait (`TOP: ...`), tested as tables and through `over`; `top_name` reads the
  names it kept, and the object enums and a record's generic bound ask for it only where they write it.
- B3, B5: an owned and a borrowed object of an interface whose one deriving kind is or is not its own, and of one many
  kinds derive; an interface whose base is none, IUnknown, outside the set, in its API or in another.
- The plant tool plants guards (new): each condition of an `if`, `while` or match guard and each `&&`/`||` chain, as a
  whole and each operand, both ways. Over the last six runs' lines it found four survivors: three record checks the
  key's text form already decides, and a by-value array no C argument is. All removed; the two sibling reference
  branches take the prefix the type has; a fixed array argument is passed by reference only.
- Backlog closed: development dependencies added once where a manifest keeps them; a constant of an enumeration or a
  newtype; a typedef of no pointer or primitive is listed unmapped (it was written as `usize`); a COM clause implied.
- The status line above ("The rest got tests") was wrong: the check found four untested cases, now tested.

## Run of 2026-12-13: two values per argument; the check's survivor cured

His main is still cc48bafa1, already merged; every interface file of his is byte-identical to it. Evidence:
d3d/evidence/run-1234/.

- B1 (`from` in `top_trait` caught only for the value 0): `supertraits_of` now refuses an API naming itself and one
  naming an API twice, each with a test stating the error, so no API is its own supertrait. The argument that decided
  nothing went: `top_path` is now `own_top_path` (`crate::`) and `outside_top_path` (through the crate's name), and
  every call that passed a value naming no API (`NOWHERE`, `usize::MAX`) or the same API twice takes the right one.
  The comment in glue_served that only assumed it went. The C caller reads the resolved positions too.
- The plant tool plants each argument with two values (new): the near value as before, and a far one (the type's
  maximum, a non-empty text or list) through `crate::plant::far()`; a site is caught only when both are.
- Nonblocking items: the integer width test takes a value whose every cut differs, and one past 64 bits; the owed-test
  test reaches the unnamed-test guard; the two tests that returned silently without the metadata are `#[ignore]` and
  `expect` it.
- Whole-file cargo-mutants misses, before and after (b6697cd95): kinds.rs 17 to 0 (1 timeout: an endless loop);
  glue_call.rs 9 to 4; emit.rs 29 to 19; khronos/write.rs 9 (not changed). Removed as deciding nothing: a clause equal
  to another, a parameter found again by name, two guards no kind can fail, three empty arms the general arm writes
  the same, a root test implied by another, three typedef kind checks the form already decides, an optional-union arm
  nothing reaches, a status check `nothing_of` makes. The rest got tests.
- Bar (I) on this run's lines, MEASURED on fresh clones: argument plants near and far over the last five runs' lines
  (36e129a8b on), 691 sites: 457 caught with both values, 10 far only, 18 near only (no far value of the type), 60 with
  one value (predicates, carriers, bool literals), 142 with none; 2 survive far, both older bool arguments whose far
  value equals the value passed (`writes_glue`, `valid`); 2 timeouts (1a6bb3a0c). Hand plants 48 caught, 11 removed
  sites at 0 (b6697cd95). Entry plants 80 of 80 caught (68d5fd646). cargo-mutants over the run's diff: 77, 67 caught,
  10 unviable, 0 missed (68d5fd646). Later commits change tests and comments only.
- Bar at b6697cd95 (gacZb2): CHECKED 68; Direct3D 11 front 148 passed, three runs; Direct3D 12 front 65 passed, the
  known 4 failed; Khronos 18; API packages 1475 passed, 2 ignored; C tests 209 and 160; the C caller accepted no bad
  input; hostile and recorder packages at 12 threads, three runs, all passed; clippy 0; generator 130, 1 and 3 passed;
  generated twice, identical; windows-gnu 0; lock unchanged.
- Lint (linter da55b9d7) on this track's paths: 35282 to 35268 at 056740dba (gacZl3).

## Run of 2026-12-12 (second): entries planted; the check's four survivors cured

His main is still cc48bafa1, already merged; every interface file of his is byte-identical to it. Evidence:
d3d/evidence/run-1233/.

- B1 (`UNCHECKED_FOLDERS`, two entries deciding nothing): the harness and C caller entries went; the one folder left
  unchecked is `tests`. The completeness test now also makes a recorder (checked) and a hostile crate (not checked).
- B2 (`FOUNDATION` in `read_of`, deciding nothing): removed. Each API names what it references.
- B3 (an unknown supertrait dropped silently): `Generator::over` now resolves each API's supertraits once and fails
  naming both APIs (`SUPERTRAIT: ... is not written with it`). Its six users take the positions, so the five other
  silent drops went too. Tests: the error through generation, the positions, and a supertrait at position 0.
- The plant tool plants entries (new): each entry of an array, `vec!` or or-pattern dropped, and each list of three or
  more narrowed to one entry, const items included, each built and run as text.
- Bar (I) on this run's lines (3859d5075 on), MEASURED on fresh clones: argument, carrier and predicate plants 20 sites,
  14 caught, 6 unviable, 0 survived, 0 unreached (7dba7e043); entry plants 80 sites on the last five runs' lines, 80
  caught (9f1f21774); hand plants 46 caught, 2 baselines passed, 10 plants of removed code match 0 sites (9f1f21774);
  cargo-mutants over the run's diff 25, 24 caught, 1 unviable (9f1f21774). The later commits change tests and comments.
- cargo-mutants over every file this run changed: glue_hostile.rs 579, 0 missed; glue_call.rs and glue_record.rs 474,
  9 missed (glue_call, older lines); emit.rs, complete.rs and glue_served.rs 727, 29 missed (emit, was 36), 2 timeouts;
  kinds.rs and khronos/write.rs 437, 26 missed (kinds 17, was 44; khronos/write 9, was 20). None on this run's lines.
- New backlog tests: the rule checks' text, every integer literal, the owed tests' search, stale judgments and effects,
  a structure's refusals, pointer-width kinds, khronos values, zeros, C spellings and counts, and a bound object named
  in its own API only. One khronos guard that decided nothing went.
- Bar at 30f501617 (MEASURED, gacYb1): CHECKED 68; Direct3D 11 front 148 passed, three runs; Direct3D 12 front 65
  passed, the known 4 failed; Khronos 18; API packages 1475 passed, 2 ignored; C tests 209 and 160; the C caller
  accepted no bad input; hostile and recorder packages at 12 threads, three runs, all passed; clippy 23 packages and the
  generator, 0; generator 113, 1 and 3 passed; generated twice, identical; windows-gnu 0; lock unchanged.
- Lint (linter da55b9d7) on this track's paths: 35284 to 35282 at 30f501617 (gacYl2). On this run's lines: one moved
  `"{}::System"` (magic_literal) and one test summary starting with its name, reworded after (not re-measured).
- The backlog slice (kinds.rs, khronos/write.rs, glue_served.rs, complete.rs), survivors run again as text:

  | Kinds | Sites | Run | Caught | Survived | Timed out | Unreached |
  |---|---|---|---|---|---|---|
  | Old, before (c8f6ff37a) | 1553 | 1023 | 929 | 87 | 7 | 118 |
  | Old, after (30f501617) | 1550 | 1080 | 986 | 88 | 6 | 61 |
  | New, before | 154 | 117 | 92 | 25 | 0 | 37 |
  | New, after | 152 | 117 | 101 | 16 | 0 | 35 |

## Run of 2026-12-12: carriers of failures and filters planted; the check's three groups cured

Branch `graphics-api-crates-direct3d-layout`; his main cc48bafa1 (the channel split into a writer and a reader half) is
merged in (04b23201c); every interface file of his is byte-identical to it. Evidence: d3d/evidence/run-1232/.

- B1 (no test showed generation failing on a branching chain): `Generator::over` and `generate_over` take the metadata
  read (`read_of`), so a test can make it up. `a_branching_chain_of_versions_fails_generation` moves ID3D11Device5's base
  to ID3D11Device3 and states generation's error. The check's K13 and K14 are caught.
- The plant tool now plants every carrier (`X?`): the failure swallowed (the type's default), or a probe where the type
  has none. A carrier no test carries a failure through is unreached. Three were on recent lines; tests now carry one
  through each (`held_value` of an enum and of a structure, `driven_call` of an argument not made).
- B2 (the unmade element's arm reached by nothing): `an_optional_element_of_no_object_makes_no_call`. K01 and PR01 caught.
- B3 (a filter that decides nothing): removed. The plant tool now plants every predicate's body as true and as false.
  Its siblings on the last four runs' lines, all removed: two more `None` and `&[]` filters, the `Foreign` filter, the
  known-mark guard in the recorder, the served writer's settings of the current API, the namespaces' de-dup, and an
  equivalent arm of `literal_text`. The khronos argument count is tested (`trait_arguments`).
- K07, K08, K11, K20 (a kind's root against its newest): a made-up set where the descriptor heap, the resource and the
  device each have two versions, and Direct3D 11's device answers IDXGIDevice2. All four caught.
- The three unreached sites of the last run (a C union beside a GPU address): a made-up D3D12_INDEX_BUFFER_VIEW holds a
  D3D12_CLEAR_VALUE, and generation's error names IASetIndexBuffer's view.
- LAST_R_X3 (the recorder's bound-object answer): tested. Caught.
- Bar (I) at 43d4553c2, on this run's lines (MEASURED, fresh clones): plants 70 sites, 52 caught, 18 unviable,
  0 survived, 0 unreached; cargo-mutants over the run's diff 56, 54 caught, 2 unviable, 0 missed; hand plants 29 of 29
  caught, two baselines passed, 8 plants of removed code match 0 sites. The last four runs' lines (36e129a8b on): 611
  sites, 470 caught, 141 unviable, 0 survived, 0 unreached.
- cargo-mutants over whole files: glue_hostile.rs 583, 0 missed; glue_record.rs 0 missed; emit.rs, complete.rs and
  glue_served.rs 729, 37 missed, 3 timeouts; khronos/write.rs 20 missed; glue.rs 34 and kinds.rs 44 missed. None on this
  run's lines. They are backlog.
- The bar at a1da7c732 (crates/ unchanged since): CHECKED 68; Direct3D 11 front 148 passed, three runs; Direct3D 12 front
  65 passed, the known 4 failed; Khronos 18; API packages 1475 passed, 2 ignored; C tests 209 and 160; the C caller
  accepted no bad input; hostile and recorder packages at 12 threads, three runs, all passed; clippy 23 packages, 0;
  generated twice, identical; windows-gnu 0; lock unchanged. At 43d4553c2: generator 102 tests passed, clippy 0, the
  tree and report the same.
- Lint (linter da55b9d7) on this track's paths: 35292 to 35284.
- The backlog, argument and field plants over the whole src at c8f6ff37a, survivors run again as text (MEASURED). The
  old kinds, comparable with the last run's:

  | File group | Sites | Run | Caught | Survived | Timed out | Unreached |
  |---|---|---|---|---|---|---|
  | Direct3D and shared, before (043a24173) | 10559 | 7319 | 6602 | 689 | 28 | 441 |
  | Direct3D and shared, after | 10530 | 7313 | 6634 | 649 | 30 | 431 |
  | Khronos, before | 997 | 688 | 638 | 50 | 0 | 50 |
  | Khronos, after | 997 | 688 | 638 | 50 | 0 | 50 |
  | Gallium and Mesa compiler, before | 2416 | 172 | 120 | 52 | 0 | 1789 |
  | Gallium and Mesa compiler, after | 2416 | 172 | 111 | 49 | 12 | 1789 |
  | All, before | 13972 | 8179 | 7360 | 791 | 28 | 2280 |
  | All, after | 13943 | 8173 | 7383 | 748 | 42 | 2270 |

  The new kinds (carriers and predicates), first count: 1947 sites, 1257 run, 1093 caught, 158 survived, 6 timed out,
  690 unreached. 69 survivors did not compile as text.

## Run of 2026-12-11 (third): the check's three survivors cured; struct fields planted

Branch `graphics-api-crates-direct3d-layout`; his main dcad1a16b is merged in (two merges: fb4945c16 removed the old
kernel, runtime, system, executor and socket crates, taken as his; dcad1a16b added the proven kernel core). Cargo.lock
is his lock with what this branch adds resolved by cargo on the rented machine: no version of his or ours changed.
Evidence: d3d/evidence/run-1231/.

- B1 (the check's D16, the de-dup of a kind's traits that decided nothing): a kind now has ONE newest version (`Kind::
  newest: Key`), and a chain that branches fails generation (`newest_of`, tested with a made-up chain). Every writer
  takes a kind's traits from one function (`Generator::kind_traits`), so no de-dup is left; the dead fallbacks of
  `newest.first()` went with it. A face binds a top trait's type by itself, not by its kind's newest version (the
  lookup decided nothing).
- B2 (D22, S22a, S22c: `skip` reached nothing at the export drives): `skip` is gone. Every object a call needs is bound
  one way (`bind_held`): `let Some(v) = .. else { return Default::default(); }`, so a drive leaves with `false` and a
  maker with `None` by their return types. The generated hostile and suite files change only in that form.
- B3 (D23, the shapes written again): the shapes are read once, after the interface crates are written and before any
  glue (`read_shapes`); the two writes of the same value (struct_values, write_direct) went. Every file stayed
  byte-identical, which measures that nothing read the second writes.
- F11: a test generates the Direct3D set with Direct3D 12 made up without its one selected-union line, and states
  generation's failure (`COMPLETE FAILED: 2 findings`, the `SUITE ARGUMENT` and `HELD VALUE` lines).
- The argument-plant tool plants every struct literal field too (a shorthand field as `name: CONSTANT`).
- Removed because nothing reached them: the `LargeInteger` row and its thirteen checks (MAPPING.md row gone), a refused
  structure returned by value (every such method is rewritten to return through a pointer first), the sorted report's
  de-dup, the version test of a newest member (implied), the `crate::` trim of a top trait's bounds, the `&'_ [` slice
  forms, the recursion of a limited argument (a limit now wraps one plain argument) and of an optional list (it calls
  the slice function), and the interface id threaded through every argument (the call writes it).
- Place messages: tests over a generator in which no kind is any interface state each UNMAPPED message's place.
- Bar (I) at 896fe11df, on the lines this run wrote or changed (MEASURED, fresh clones on the rented machine):
  argument and struct-field plants 234 sites, 185 run and caught (42 of them struct fields), 49 unviable, 0 unreached,
  0 survived; cargo-mutants 27.1.0 over the run's diff 137 mutants, 119 caught, 18 unviable, 0 missed; 86 hand plants,
  86 caught, and the 15 plants of removed code (the check's D16, D22, S22, D23 among them) match 0 sites.
- The siblings, every line of the last three runs still in the tree (81ca8ac91 to 896fe11df): 538 plant sites, 399 run
  and caught, 136 unviable, 0 survived, 3 unreached: the failure context (place, name, why) of a field beside a GPU
  address that holds a C union, older code no data of the set reaches.
- At the old tip the new field planting finds exactly the check's two: glue_hostile.rs:1740 and :3362 (`skip`),
  SURVIVED; field sites over the whole src at 63abedb88: 698, 390 caught, 73 survived (one build, before text), 125
  unreached, 110 unviable.
- The bar at 896fe11df: CHECKED 68; Direct3D 11 front 148 passed, three runs; Direct3D 12 front over lavapipe 65 passed,
  the known 4 failed; Khronos 18 passed; the API packages 1475 passed, 2 ignored; C tests 209 and 160; the C caller
  accepted no bad input; the three hostile and recorder packages at 12 threads, three runs, all passed; clippy 23 of 23
  packages with 0 findings; generated twice, identical, the tree the same; windows-gnu check 0; lock unchanged.
- Lint (linter da55b9d7) on this track's paths: 35356 to 35292 findings. Seven `implementation_folder` findings are
  new on code no commit of this run touched (VolatileBytes test doubles, after his main's merge).
- The backlog (bar II), argument and struct-field plants over the whole generator src, every one-build survivor run
  again as text; sites, run, caught, survived, timed out, unreached (MEASURED):
  | File group | Sites | Run | Caught | Survived | Timed out | Unreached |
  |---|---|---|---|---|---|---|
  | Direct3D and shared, before (63abedb88) | 10589 | 7325 | 6581 | 717 | 27 | 452 |
  | Direct3D and shared, after (043a24173) | 10559 | 7319 | 6602 | 689 | 28 | 441 |
  | Khronos, before | 997 | 688 | 638 | 50 | 0 | 50 |
  | Khronos, after | 997 | 688 | 638 | 50 | 0 | 50 |
  | Gallium and Mesa compiler, before | 2416 | 172 | 120 | 52 | 0 | 1789 |
  | Gallium and Mesa compiler, after | 2416 | 172 | 120 | 52 | 0 | 1789 |
  | All, before | 14002 | 8185 | 7339 | 819 | 27 | 2291 |
  | All, after | 13972 | 8179 | 7360 | 791 | 28 | 2280 |

  "Before" counts struct fields too (the last run's 748 did not: 13406 sites). 28 survivors left the count, all by a
  cure or by their code going: the survivors that did not compile as text went from 75 to 74. The commits after
  043a24173 cured 16 more on the last three runs' lines (13, then 3: measured there, not over the whole src).
- The backlog parameters the check listed, each defined once (no wrong attribution): `is_large_integer` went with its
  row; `ask`'s value, `mapped_name`'s `of`, `requires_of`'s `api`, `version_at_most`'s number, `null_answered`'s place,
  `findings_in`'s name and text, `uint64_refusals`' list and `write_fake`'s template are each read (READ); that the
  set's data never makes them decide is INFERRED from their survival. They stay in the backlog.

## Run of 2026-12-11 (second): failure wiring tested; parameters nothing reads removed

Branch `graphics-api-crates-direct3d-layout`; his main 2bff7de4c is inside it. Evidence: d3d/evidence/run-1211b/.

- On the lines this run wrote or changed, at 954779aef (MEASURED, fresh clones): argument plants 164 sites, 80 run and
  80 caught, 84 unviable, 0 unreached; cargo-mutants over the run's diff 91 mutants, 78 caught, 0 missed, 13 unviable;
  56 hand plants, 55 caught. The one survivor (the merge of a writer's failures into generation, src/emit.rs) is older
  code, listed below.

- CORRECTION. The run before said each failure message (`KNOWN LIST`, `HELD VALUE`, `SUITE ARGUMENT`) was tested. Only
  the message functions were. Now tests drive a writer, built over the pinned metadata, with made-up types holding a C
  union in each of the three places, and state that generation fails with the message (src/glue_record.rs
  `known_answer_tests`, src/glue_hostile.rs `union_failure_tests`).
- The recorder's text order: a made-up answer of two known parts shows `Ok((1, 2))`, and a list then a value
  `Ok(([1, 2], 3))`, the values drawn in order (`a_known_answers_parts_show_the_values_drawn_in_order`).
- Every other failure the Direct3D writers push got the same plant (remove the push). Each one now has a test that
  drives it with made-up input, except the merge of the writer's failures into generation (src/emit.rs `generate`). That
  one needs a generation run that fails from end to end, and no made-up input of today's code gives one. Open.
- A table entry the glue knows no calling convention of is its own function (`table_entry`), and is tested.
- The same check of a slot's own methods was written seven times. It is now one method (`Writer::own_method`), tested.
- An interface id given to a driven call must name one of its arguments. One that names none fails generation.
- A kind's traits are each base once, by a set of those seen (the filter for bases outside the set reached nothing
  and went).
- A method's call is built once (`DrivenCall`) and every drive of it (plain, null elements, limits) takes the same one,
  in place of the same six arguments written at five places.
- cargo-mutants 27.1.0 over the whole of glue_record.rs and glue_hostile.rs (at 8d5d27177): 850 mutants, 810 caught,
  0 missed, 40 unviable. The run before: 861, 31 missed. Each older miss got a test, or its code went where it was
  equivalent (the arm of no part, the dead include, the seven copies of the slot check, the tuple check of `makers_of`).
- Parameters nothing read, removed: `driven_call` and `makers_of` `receiver_type`, `calling` `interfaces`, the Khronos
  `trait_type` `scalar_of` and `c_return_type` `command`, and `api` of `codecs`, `struct_values` and `shapes_from`. A data
  module's path is now worked out where it is included (`data_module_path`).
- Removed because nothing reached it: the recorder's include of data modules (it names none), and the arm of an answer of
  no part (the general arm writes the same `()`).
- The Khronos stand-in library (fakes/opengl-es/fake_egl.c) is kept at tests/fake-egl-opengl-es.c and compared by the
  Khronos written-tree test, so a change of the fake writer is seen.
- Every written file and both printed reports are byte-identical before and after.
- The argument plants over the whole generator src (count per file group: sites run, caught, survived, unreached):
  | File group | Sites | Run | Caught | Survived | Timed out | Unreached |
  |---|---|---|---|---|---|---|
  | Direct3D and shared, before (3659fa103) | 10225 | 7033 | 6273 | 743 | 17 | 520 |
  | Direct3D and shared, after (8d5d27177) | 10212 | 7023 | 6345 | 649 | 29 | 456 |
  | Khronos, before | 927 | 640 | 531 | 109 | 0 | 48 |
  | Khronos, after | 923 | 631 | 584 | 47 | 0 | 48 |
  | Gallium and Mesa compiler, before | 2271 | 175 | 107 | 68 | 0 | 1674 |
  | Gallium and Mesa compiler, after | 2271 | 159 | 107 | 52 | 0 | 1674 |
  | All, before | 13423 | 7848 | 6911 | 920 | 17 | 2242 |
  | All, after | 13406 | 7813 | 7036 | 748 | 29 | 2178 |

  "Before" is the run of 2026-12-11 (first): 920 survived and 2242 unreached, its survivors never confirmed as text.
  "After": every survivor of the one-build schemata was written again as text and run in a copy of its own (a no-plant
  baseline passing first in each of the 12 copies); 748 survived as text, 0 were caught, and 75 did not compile as text
  (left out of "Run"). The 748 and the 2178 are the backlog: not settled, worked down by the order in the run's report.
- Unchanged and open: the Gallium and Mesa compiler generator has no written-tree test (1674 unreached); the
  `LargeInteger` row of MAPPING.md maps nothing in this set (its 13 sites survive) and stays as the owner reviews it.

## Run of 2026-12-11: salts only where a union is reached; every call argument planted

Branch `graphics-api-crates-direct3d-layout`; his main 12a735520 is inside it. Evidence: d3d/evidence/run-1211a/.

- CORRECTION. The run of 2026-12-10 said the dead wiring was settled. It was not: the salt argument of `known_value`
  at the two known lists of glue_record.rs reached nothing (the check's K1 and K2 survived, tree byte-identical).
- At the cause: a known value takes a salt only where a C union can be met and is reached. `Shapes` has
  `known_answer` / `known_argument` (salted) and `known_answer_without_union` / `known_argument_without_union`
  (no salt; a union held is an error naming it). A recorder's list, a suite's structure of objects, a value a line of
  src/api.rs completes, an array, a list's element and a field beside a GPU address take no salt, and a union in any of
  them fails generation with a stated message (`KNOWN LIST`, `HELD VALUE`, `SUITE ARGUMENT`), each tested. K1 and K2
  can no longer be written: the calls have no salt argument. The guard that was always true (a known structure out),
  the separate "is it known" walker and the made fallback of a known answer or list (taken by no answer) went: a known
  answer of no known value fails generation.
- The generator's printed reports (Direct3D set, Khronos) are compared with kept copies
  (tools/api-crate-generator/tests/report-*.txt) by the written-tree tests: a change of any count or line is seen.
- The argument plants: every argument of every call (function, method, the format family of macros) in the whole
  generator src replaced by a constant of its type, one schemata build, one run per plant. Its counts are in the run's
  report; the survivors are listed there by file and kind. Most are outside the lines of this run: failure-message
  context (`place`), arguments of code no metadata reaches, and the Gallium and Mesa compiler generator (no test writes
  their crates).
- every_answered_format_ability_is_served (Direct3D 12 front over lavapipe) waits on the WebGPU `Gpu` (graphics
  implementations track): once it stops answering BLEND for the six SNORM formats wgpu refuses, the test shows every
  answered ability served with no device lost.

## 0. Run of 2026-11-27 afternoon: the check's findings, the two rulings, D3 continued

Commits: f710cf5b2 (lengths reference, exact C tests, CreateQuery test, the C caller moved), 54a46fafb (GPU addresses
refused, whole rows lent), c6339e7a7 (structures returned by value glued, descriptor addresses refused). All pushed.

### 0.1 The length rules against a reference that shares no code with them (FIX 1)

- **The reference** (`crates/direct3d-11/implementation/direct/lengths_reference.rs`, template
  `tools/api-crate-generator/templates/direct3d-11-direct/lengths_reference.rs`): every expected length worked out afresh
  from Microsoft's pages, each cited in its header: D3D11_SUBRESOURCE_DATA (the element at (x, y, d) is at `d *
  SysMemSlicePitch + y * SysMemPitch + x * BytesPerPixel`, pitches used only for 2D/3D), UpdateSubresource (row and depth
  pitch, box in bytes for a buffer, texels otherwise, an empty box a no-op, its worked 2 x 3 x 4 example), D3D11_BOX,
  D3D11_MAPPED_SUBRESOURCE (pData is row 0 of slice 0, the pitches are only for iterating rows and slices, a 2D texture's
  depth pitch is not used, a buffer's pitches are at least its size), DXGI_FORMAT (each format listed by number in a
  table of its own, 100 entries, every other number refused), texture block compression, subresources and
  D3D11CalcSubresource, mip sizes, and the resource limit (`min(max(128, 0.25 x VRAM), 2048)` MiB, so 2048 MiB at most).
  It uses no function of lengths.rs: only the interface's description structures, to call the rules.
- **The tests** (`lengths_tests.rs`, a unit test module of the direct crate): `upload_length_buffer_matches_the_reference`,
  `initial_and_mapped_lengths_of_a_texture_1d_...`, `upload_initial_and_mapped_lengths_of_a_texture_2d_...` and `..._3d_...`
  compare `upload_length_*`, `initial_length_*`, `mapped_length_*` and `lent_length_*` with the reference over every format
  number -1 to 200 and four past the list (plain, packed pairs, block-compressed, depth, planar and the other refused),
  every dimension (buffers of 1 byte to 4 GiB - 1, 1D and 2D arrays, 3D, full chains and fixed mip counts), every
  subresource and one past the last, 15 boxes (none, whole, inside off the block grid, one texel, empty on each axis,
  past each edge, block-aligned, one texel inside a block) and 8 pairs of pitches (packed, padded to 256, padded by an odd
  amount, zero, a depth pitch far past the rows, pitches past the largest resource); `lengths_worked_out_by_hand` checks
  the reference itself with 32 assertions of numbers written out from the pages.
- **What the reference found in lengths.rs** (both fixed):
  1. A box that does not start or end on a 4 x 4 block's edge (block-compressed) or a pair's edge (R8G8_B8G8) was
     counted by its texel width, not the blocks it touches: the box (2, 2)-(6, 6) of BC1 is 2 x 2 blocks, the rule
     said 1 x 1; the system reads every block it touches. Now `blocks_touched` (ceil(end / side) - start / side).
  2. Map's two uses needed two rules. The calling glue viewed the system's memory raised to the pitches (a 2D texture's
     depth pitch included, which the page says is not used: a system answering a large one would have had the glue read
     past what it lent); the serving glue lent no more than that. Now `mapped_length_*` is exactly what the page lets a
     program view (the calling glue's view) and `lent_length_*` is what the serving glue lends: the view raised to every
     row whole at the row pitch and every slice whole at the depth pitch (a buffer's and 1D texture's to both pitches),
     which programs fill whole, bounded as before by `within_served_bound_*`. The serving glue now lends that even past
     the implementation's own bytes (the rest cleared, nothing written back past them): the slice's pass-through game,
     whose implementation is the calling glue's exact view, needed it (it failed at f710cf5b2, passes at 54a46fafb).
- **Exactly sized C, both directions** (`tests/exact`, the direct crate's integration test, `exact.c` built by build.rs
  under the `c-caller` feature): a C caller of the serving glue (over the recorder) hands initial data and uploads in heap
  blocks of exactly the reference's length and touches exactly the reference's lent bytes of Map's memory; a C stand-in
  d3d11.dll for the calling glue reads exactly the reference's length of each initial subresource and upload (byte by
  byte, so no read is optimized away) and lends from Map a heap block of exactly the reference's view. The calling test
  also hands one byte fewer (must be refused before the system) and checks the view's length. MEASURED at 54a46fafb and
  c6339e7a7: "EXACT SERVING: 14 resources created, 591 uploads, 57 maps touching 3792896 bytes"; "EXACT CALLING: 371 short
  bytes refused, 591 exact uploads, 240 maps viewing 13019327412 bytes; the stand-in saw [31, 591, 248, 248, 0]" (the last
  0: no slot it does not serve was called); under AddressSanitizer (C instrumented with zig's clang): status 0, 0 reports.
- **Plants** (job gacdp/20261127-125951-3023771 at 54a46fafb, `.gacd/plant-lengths.sh`, log
  d3d/run-1127b/plants-lengths-54a46fafb.log): each rule's result made one byte fewer (under) or more (over) in a copy of
  lengths.rs, and the checker's three plants. "PLANTS: 35; caught by the reference tests 35; caught under asan 27".

| Rule (each of buffer, 1D, 2D, 3D) | Under: reference / exact under ASan | Over: reference / exact under ASan |
|---|---|---|
| `upload_length_*` | 4 of 4 fail / 4 of 4 ASan report (`READ of size 1`: the stand-in reading past the one-short slice the calling glue let through) | 4 of 4 / 4 of 4 ASan report (`READ of size n+1`: the serving glue reading past C's exact block) |
| `initial_length_*` | 4 of 4 / 4 of 4 ASan report (the same) | 4 of 4 / 4 of 4 ASan report (the same) |
| `mapped_length_*` (the calling glue's view) | 4 of 4 / 4 of 4 assertion (the view is shorter than the reference's: main.rs:789) | 4 of 4 / 4 of 4 ASan report (the glue reading past the stand-in's exact block) |
| `lent_length_*` (what the serving glue lends) | 4 of 4 / not caught (0 of 4) | 4 of 4 / not caught (0 of 4) |
| checker's plants: one row pitch short; depth ignored; the pitches ignored | 3 of 3 / 3 of 3 ASan report | |

  Why the exact test cannot see a lent rule one byte off (READ): the serving glue's shadow memory comes in power-of-two
  classes (COM direct `Shadow::allocate`), so a touch one byte past the lent length is still inside the glue's own block:
  not memory outside the glue, but a byte it does not copy back. The reference tests catch all 8.

### 0.2 CreateQuery's kind, both ways (FIX 2)

`create_query_hands_out_the_kind_the_object_answers` (tests/exact): the stand-in's predicate answers ID3D11Predicate and,
as the runtime's does, ID3D11Query1; its query answers ID3D11Query1. MEASURED: "CREATE QUERY: 6 predicates as predicates,
10 queries as queries, a query without ID3D11Query1 refused". `query_object_of` asks for the predicate first, so a
predicate (which also answers the query kind's interface) comes back as a predicate; asking the query kind first would
hand it out as a query. Plant (job gacdp/20261127-133458-3700618 at c6339e7a7, `.gacd/plant-query.sh`, log
d3d/run-1127b/plant-query.log): the two questions of `query_object_of` swapped in a copy: "exact create_query status 101",
"a predicate's object (5) comes back as a predicate" (main.rs:859). MEASURED.

The order for older runtimes: not followed, and why. Each kind is held by its newest interface (the brief's object
model: ID3D11Device5, ID3D11DeviceContext4, ID3D11Query1, ID3D11Texture2D1 ...), and every glued call goes through that
interface's table; an object answering only ID3D11Query (the 11.0 runtime) has no ID3D11Query1 table to hold, so
`query_object_of` asks ID3D11Predicate, then ID3D11Query1, and refuses the rest (E_NOINTERFACE; the test above). The same
holds for every kind (from_owned_older asks the newest interface): the calling glue needs the 11.4 runtime (Windows 10).
Asking ID3D11Query after ID3D11Query1 would only make sense with a per-version table, which no caller needs.

### 0.3 The rulings followed

- **Q1, the C caller**: it is the direct crate's own integration test (`crates/direct3d-11/implementation/direct/tests/
  c_caller/{main.rs,caller.rs,caller.c}`); the direct crate's build.rs compiles its C (and exact.c) only under the cargo
  feature `c-caller` (`cc` optional, `[[test]] required-features`), linking the archive into test programs only
  (`rustc-link-arg-tests`); the suite's job runs `cargo test -p wcontainers-direct3d-11-direct --features c-caller --test
  c_caller` (and `--test exact`). The separate workspace and its manifest are gone; the root manifest is not changed. The
  linter's `crate_not_member` finding is gone (0 at c6339e7a7; MEASURED in the claim below).
- **Q2, GPU virtual addresses**: under default deny each is an address. The metadata drops the type name
  `D3D12_GPU_VIRTUAL_ADDRESS`, so every UINT64 and SIZE_T a carried Direct3D 12 method reaches is judged by
  `src/api.rs UINT64_JUDGED` (41 rows: 14 addresses, 27 numbers); an address, or one not judged, refuses the method in
  both glues (it is in NOT GLUED with its reason). No line lets one through as a number. Refused for it now:
  IASetVertexBuffers, IASetIndexBuffer, SOSetTargets, SetGraphicsRootConstantBufferView, SetComputeRootConstantBufferView,
  SetComputeRootUnorderedAccessView, GetGPUVirtualAddress (all glued as numbers before), and for the descriptor handles'
  addresses (`D3D12_CPU_DESCRIPTOR_HANDLE.ptr`, `D3D12_GPU_DESCRIPTOR_HANDLE.ptr`) also OMSetRenderTargets (glued before),
  CreateRenderTargetView, CreateShaderResourceView, ClearRenderTargetView, Get{CPU,GPU}DescriptorHandleForHeapStart,
  SetGraphicsRootDescriptorTable. The line itself is next (0.5).

### 0.4 D3 continued: structures returned by value

A structure a COM method returns by value is read (src/emit.rs `returned_structures_through_pointers`) as a pointer the
caller passes first (`RetVal`, a structure out; attribute indices moved by one) and marked `ReturnsPointer`: the trait
returns the structure as for any structure out, the serving glue fills the caller's pointer and returns it, the calling
glue passes its own buffer, the refusing entries keep the same C form. Glued now: ID3D12Resource::GetDesc,
ID3D12DescriptorHeap::GetDesc. GLUED 622 -> 623 over the set (MEASURED, report d3d/run-1127b/r2/report.txt: +2 GetDesc,
-OMSetRenderTargets refused by its descriptor address). Direct3D 11, DXGI, d3dcommon and COM crates: unchanged by it
(DIFFERENT only in Direct3D 12 and the C caller's table).

### 0.5 Next, in order (D3's 11 remaining, then the rest)

| Method(s) | Needs |
|---|---|
| Get{CPU,GPU}DescriptorHandleForHeapStart, CreateRenderTargetView, CreateShaderResourceView, ClearRenderTargetView, OMSetRenderTargets, SetGraphicsRootDescriptorTable | the (heap, index) line: the trait takes a heap and an index; the calling glue bounds the index by the heap's recorded description and computes the address from the heap's start and the device's increment; the serving glue answers its own heap starts and decodes an address back to (heap, index) or refuses |
| IASetVertexBuffers, IASetIndexBuffer, SOSetTargets, Set*RootConstantBufferView / UnorderedAccessView, GetGPUVirtualAddress | the (resource, offset) line (ruling Q2): offset and the view's size checked against the resource's recorded width; the serving glue hands out addresses of its own per resource and decodes them back |
| CreateGraphicsPipelineState, CreateComputePipelineState | descriptions holding bytecode pointers, input layout, stream output, root signature object |
| CopyTextureRegion, ResourceBarrier | a union whose member the selector picks, holding a resource object |
| ExecuteCommandLists | an array of objects of several kinds |
| Map / Unmap (ID3D12Resource) | the `Lent` line of Direct3D 11's Map, range as numbers checked against the recorded width, with a reference of its own |

Then the Direct3D 12 hostile set (lies and fuzzing of its own), the layout cross-check (rerun below), D2 (the HLSL
compiler crate, section 4's design), A6 and A7 (section 6). Nothing of these waits on another track.

### 0.7 The claim at c6339e7a7 (pushed)

Job gacd/20261127-133259-3685280 (log d3d/run-1127b/claim-c6339e7a7.log); its sanitizer steps rerun on a fresh target
folder in job gacd/20261127-140114-4062562 (log asan-fresh-c6339e7a7.log), because the first job's AddressSanitizer test
step failed on probe 32 ("THROUGH 1 calls", hostile.rs:1039) three times out of three: the old plant script (`.gacd/
plant.sh`) built its planted copies into the tree's own AddressSanitizer target folder, and cargo took the planted
text-limit build, whose sources are older by mtime and hashed by relative path, as fresh for the tree. The plant script
now builds into its own folder; on the fresh folder every sanitizer step passes (below). INFERRED from that: the earlier
claims' sanitizer rows may have run on a stale planted build; only this fresh run is claimed.

| Bar | Result (MEASURED) |
|---|---|
| Generator: build, its tests; written twice; equal to the tree | 0, 0; IDENTICAL; SAME AS WRITTEN |
| GLUED / NOT GLUED over the set | 623 / 141 (a2f3a88d0: 629 / 135; the change is section 0.3's refusals and 0.4's two) |
| check, clippy -D warnings (all targets, 22 packages); windows-gnu, windows-msvc type-check | 0, 0; 0, 0 |
| Tests, default; under AddressSanitizer (fresh target) | status 0; status 0, 0 reports |
| The direct crate with `--features c-caller`: clippy; C caller honest default and AddressSanitizer | 0; 0, 0 ("cases 753 of 755, exports 9 of 9; never reached 2 = unreachable listed 2") |
| Exact C tests, default and AddressSanitizer; lengths reference tests | 0, 0 (0 reports); 0 |
| Fuzzing under AddressSanitizer, seeds 11, 12, 13 x 10M: Direct3D 11 hostile set; C caller over every table | 3 of 3 status 0 (116 to 118 s; 11,376 to 19,330 lies; 0 panics back); 3 of 3 status 0; 0 reports |
| The slice and its harness (each test alone, default, small table, AddressSanitizer) | IDENTICAL, check 0, clippy 0, tests 0; "harness runs: 75 status 0: 75" |
| The five plants of section 2 | each caught (upload-calling, upload-serving: AddressSanitizer READ past the region; text-limit: probe 32 panics; the two not-yet plants: round_trip.rs:633) |
| Layout cross-check against MinGW (`check-layout.sh direct3d-glue`, d3d12.h added) | 2,633 assertions written; 79 records MinGW does not declare (listed, left out); 2,124 compiled: compile status 0, 0 fail; the planted one is the only failure. At a830d8964's run (no d3d12.h): 1,097 compiled |
| Linter (API crates, translated fronts apart) | 27,118 findings (public_outside_interface 4,292, magic_literal 4,269, name_unanswered 3,183, function_summary_not_third_person 3,060, summary_unanswered 2,669, the rest below 500); `crate_not_member` for the C caller: gone |

One number moved that the bars do not judge: the hostile fuzz's "mappings of the system never unmapped" at the end of a
run is 10 to 12 (a2f3a88d0: 3 to 6), INFERRED from the lend change (the serving glue now lends whole rows past a lying
implementation's short bytes where it refused before, so more of the fuzz's maps stay open when its run stops).

### 0.6 How the implementations track checks its code against Windows on the rented Linux machines

It has no Windows target; this branch's jobs used two things, both on the x86-64 machine:
1. **Type-checking for Windows**: the repository's toolchain has no Windows target, so `.gacd/wintool/` (on this branch's
   scratch, not committed) is a copy of the repository's flake whose `rust-toolchain.toml` adds the targets
   `x86_64-pc-windows-gnu` and `x86_64-pc-windows-msvc` to the same Rust 1.99.0. The step is
   `CARGO_TARGET_DIR=<own folder> nix develop path:$PWD/.gacd/wintool -c cargo check -p <packages> --target
   x86_64-pc-windows-gnu` (and `-msvc`). It checks that the code compiles for Windows (the `cfg(windows)` branches
   included); it links nothing and runs nothing.
2. **Layouts against MinGW's headers**: `tools/api-crate-generator/check-layout.sh direct3d-glue <work folder>` (run from
   the repository's root inside `nix develop`, which has zig) writes one `_Static_assert` per record size and named field
   offset as the generator lays them out, and compiles it with `zig cc -target x86_64-windows-gnu` against MinGW's
   d3d11, dxgi and (from c6339e7a7) d3d12 headers; a record MinGW does not declare is listed and left out; one planted
   wrong size must be the only failure.
What neither shows (Windows, AC9): behavior of Microsoft's d3d11.dll and d3d12.dll themselves.

## 1. The Direct3D 11, DXGI, d3dcommon and COM crates in crates/ (a830d8964)

What was generator output in job folders is now committed, written by `api-crate-generator generate <winmd>
direct3d-11-glue`, in the layout of the other API crates:

| Crate (package) | Holds |
|---|---|
| `crates/component-object-model` (+ `implementation/direct`) | COM's `Guid`, `HResult`, Win32 plain data; COM's bookkeeping glue (object table, foreign objects, lent memory) |
| `crates/direct3d-common` (+ `direct`, `recorder`, `hostile`, `conformance`) | d3dcommon.h's traits and data |
| `crates/directx-graphics-infrastructure` (+ the same four) | dxgi.dll: 47 interfaces, 191 methods, 6 exports |
| `crates/direct3d-11` (+ the same four, and `direct/c-caller`) | d3d11.dll: 77 interfaces, 440 methods, 2 exports |

- Every `unsafe` line is in an `implementation/direct` crate (`unsafe_code = "deny"`, `unsafe_op_in_unsafe_fn = "deny"`,
  each use `#[expect(unsafe_code, reason = ..)]` on one operation). The interface, recorder, hostile and conformance
  crates inherit the workspace's `forbid`.
- The hand-written fronts moved out of the way to where the layout puts them (51637d1c4): `crates/direct3d-11/
  implementation/translated` (package `wcontainers-direct3d-11-translated`) and `crates/directx-graphics-infrastructure/
  implementation/translated` (`-translated`). Their dependents (`directx`, `direct3d-12`) name them with `package =`, so
  no code of theirs changed; the fronts' own tests name their crate by its new name. Nothing of the fronts implements
  the traits yet (AC4).
- The hostile C caller was a workspace of its own (b4b1dd679); by the orchestrator's ruling it is now the direct crate's
  integration test behind the `c-caller` feature (section 0.3).

MEASURED at a830d8964 (job gacd/20261127-090931-99723, log d3d/claim-a830d8964/tree.log):

| Bar | Result |
|---|---|
| Written twice; equal to the tree | IDENTICAL; SAME AS WRITTEN (every generated crate) |
| `cargo check --all-targets`, `cargo clippy --all-targets -- -D warnings` (the 17 packages, workspace lints) | 0, 0 |
| Type-check for x86_64-pc-windows-gnu and -msvc (the spike's toolchain, the same Rust 1.99.0 with both targets) | 0, 0 |
| Tests (direct crates, conformance on and through both glues, 47 hostile tests and probes, effects, lies) | status 0, default and under AddressSanitizer (0 reports) |
| The C caller, honest run, default and AddressSanitizer | 0, 0; "cases 633 of 635, exports 8 of 8; never reached 2 = unreachable listed 2" |
| Fuzzing under AddressSanitizer, seeds 11, 12, 13 x 10M calls: hostile set / C caller | 6 of 6 status 0, 0 reports |
| The DXGI front: check --all-targets, tests | 0, 0 (11 tests) |
| Lines naming `unsafe` | COM direct 95, d3dcommon direct 63, DXGI direct 2,548, Direct3D 11 direct 7,023, its C caller 4; 0 in the interface, recorder, hostile and conformance crates |

The Direct3D 11 front, `directx` and `direct3d-12` stop where they stopped on his main: `wcontainers-shaders` alone
fails with 15 `unsafe` errors under the workspace's `forbid` (MEASURED, same job), the implementations track's.

## 2. D1: what the implementations track's 70 lines need first (4b8c9e736 generator, acfe942d4 crates)

NEEDED-FROM-API-CRATES.md, fourteenth run, D1 (57 methods). At a830d8964 three of them were not glued (CreateQuery,
UpdateSubresource, CreateGeometryShaderWithStreamOutput) and GetData could not tell S_FALSE from S_OK. Now all 57 are
glued, and CreateInputLayout with them (graphics-test's helpers make input layouts): GLUED 586 -> 591, NOT GLUED 57 ->
52 (MEASURED, report d3d/d1/report.txt; each of the 57 names, and CreateInputLayout, found in the GLUED line, none missing).

1. **GetData answers whether its data is ready.** Exception line `NotYet` (src/api.rs): the trait method returns
   `Result<bool, HResult>`, `true` for S_OK (written), `false` for S_FALSE (not yet, nothing written). The serving glue
   answers S_FALSE for `false` (`status_ready` in COM's direct crate); the calling glue answers `false` for S_FALSE and
   writes nothing to the caller's bytes. The hostile implementation answers `false` every time and the recorder `true`,
   so both answers cross both glues in every run; the slice's round trip asks both and checks the caller's bytes are
   untouched while not ready.
2. **CreateQuery hands out a query or a predicate.** An object made of one of several kinds (the trait's `QueryObject`)
   is now glued for any such method: the calling glue takes the reference as an IUnknown and asks it for each kind's
   newest interface, the most derived kind first (`query_object_of`), so the kind is what the object answers, never what
   a description says; the serving glue serves the kind the implementation made, with that kind's records. Probe 31:
   an occlusion predicate's description through both glues to the recorder crosses as the query the recorder made.
   Which kind Microsoft's runtime makes for a predicate's description is not seen here (Windows, AC9).
3. **UpdateSubresource (and UpdateSubresource1) take `&[u8]`.** Exception line `Upload`: the length is the resource's
   shape's rule (lengths.rs `upload_length_*`) from its description, the box (none: the whole subresource; past the
   subresource: refused; empty: zero) and the pitches. The calling glue refuses fewer bytes; the serving glue copies that
   many once, only for a resource whose description it recorded when the resource crossed (an unrecorded one, such as
   a swap chain's buffer, is refused). Probe 18: 4 bytes for a 256-byte buffer and a box past its end refused; the exact
   256 bytes and a 32-byte box pass, each a heap allocation of exactly that length.
4. **Structures holding texts in an array in** (`D3D11_INPUT_ELEMENT_DESC`, `D3D11_SO_DECLARATION_ENTRY`): the calling
   glue passes each `CString`'s address; the serving glue copies each text once up to its first zero byte and refuses a
   null one or one past 65,536 bytes (`read_text`, one mark per text field). Such a structure anywhere else (by pointer,
   out, a fixed array) is refused by the generator. The C caller writes each element's text field as a text of ours
   (short, empty, 70,000 bytes, or null), never the random bytes' address. Probe 32.
5. **Map as a copy** needs nothing new (READ): the calling glue's `map` returns `MappedSubresource<ForeignLent>`, whose
   `VolatileBytes::read` copies the system's mapped bytes out, revoked before Unmap; the pitches come back with it.
6. **The other 53** were glued already (READ, the GLUED line at a830d8964).

MEASURED at acfe942d4 (job gacd/20261127-095247-1083459, log d3d/d1/claim-acfe942d4.log; plants job
gacd/20261127-101119-1469839):

| Bar | Result |
|---|---|
| Generator: build (no warning), its 17 tests; written twice; equal to the tree | 0, 17 pass; IDENTICAL; SAME AS WRITTEN |
| check, clippy -D warnings (all targets); windows-gnu and -msvc type-check | 0, 0; 0, 0 |
| Tests, default and AddressSanitizer (49 hostile tests and probes now) | status 0, 0 reports |
| C caller honest, default and AddressSanitizer | 0, 0; cases 633 of 635, never reached 2 = listed 2 |
| Fuzzing under AddressSanitizer, 3 seeds x 10M: hostile set; C caller | 3 of 3 (117 to 123 s, 11,338 to 19,294 lies, 0 panics back); 3 of 3; 0 reports |
| The slice: written twice, check, clippy, tests; its harness, each test alone, default + small table + AddressSanitizer | IDENTICAL, 0, 0, 0; 75 of 75 status 0 (30 asan symbols in the C) |
| Lines naming `unsafe` | Direct3D 11 direct 7,023 -> 7,081; DXGI direct 2,548; COM direct 95; d3dcommon direct 63 |

Every new check has a plant (a copy of the generator with the check removed; each must fail):

| Plant | Caught by | Deciding line |
|---|---|---|
| calling glue: upload length check removed | probe 18 under AddressSanitizer, status 101 | `READ of size 256 ... 0 bytes after 4-byte region` |
| serving glue: one byte more than the upload's rule | probe 18 under AddressSanitizer, status 101 | `READ of size 257 ... 0 bytes after 256-byte region` |
| serving glue: a structure's text limit raised to 1 MiB | probe 32, status 101 | `panicked at .../recorder/tests/hostile.rs:1039` (the 70,000-byte name reached the implementation) |
| calling glue: S_FALSE answered as ready | the slice's round trip, status 101 | `the_toy_through_both_glues ... FAILED`, round_trip.rs:633 |
| serving glue: S_OK answered for not ready | the slice's round trip, status 101 | the same |

## 3. What can be measured on Linux, and what needs Windows

Measured here, on the rented Linux machines (READ: the jobs above): the generator's own tests and its checks (complete,
asked-once, reach, kinds, reasons); both glues compiled, clippy-clean and type-checked for both Windows targets; the
whole calling glue over the whole serving glue's exports (`served`) with the recorder and the hostile implementation;
the hostile C caller (a stand-in C program calling every table entry and export with C's own pointers and counts);
fuzzing both under AddressSanitizer; the slice's spike harness (a fake d3d11 in C, correct and hostile C games). Not
rerun in this run but standing: the layout check (`check-layout.sh`: every record size and field offset compiled with
zig against MinGW's headers for x86_64-windows-gnu, 1,097 assertions, MEASURED 2026-11-25) and the mirror check.

Needs Windows (AC9; the desktop is not used in this run): the calling glue against Microsoft's d3d11.dll and dxgi.dll
(the 70 lines' tests moved onto `direct`), which kind CreateQuery's object answers for a predicate's description,
S_FALSE from a real query, real Map pitches, and the picture comparisons.

## 4. D2: what an API crate for the HLSL compiler would be (1 line: gpu-webgpu tests/direct3d.rs:612)

READ (the metadata census of 2026-11-25: d3dcompiler_47.dll's export D3DCompile and the ID3DBlob of d3dcommon):
`crates/hlsl-compiler` (top trait `HlslCompiler`, library d3dcompiler_47.dll), one export carried, `D3DCompile`. Its
parameters by kind: the source bytes and their length (bytes in), the source name (text, optional), the defines (an
array of `D3D_SHADER_MACRO`, structures holding two texts: the array-in form item 4 above gives), `pInclude`
(`ID3DInclude*`, a callback table of the program's: a kind the system trusts, so a row `NullOnly`, and the special value
`D3D_COMPILE_STANDARD_FILE_INCLUDE` refused, it reads files), entry point and target (texts), two flag words (judged),
`ppCode` and `ppErrorMsgs` (d3dcommon's `Blob` objects out). Two exception lines are new: the blob's bytes (its
`GetBufferPointer` is memory lent until Release, refused today) copied out inside the calling glue's own method while it
holds the reference, so the trait's blob gives `Vec<u8>`; and an out-parameter that holds an answer on failure (the
error blob), so the trait method returns `Result<Vec<u8>, (HResult, Vec<u8>)>` as the needs file asks. The calling glue
would load d3dcompiler_47.dll as the others load theirs. Nothing of it is built in this run.

## 5. D3: Direct3D 12's API crate, started (73f4fd2d6 generator, 891bc55ce front moved, a2f3a88d0 crates)

- **One set for every Direct3D API.** `direct3d-glue` (src/api.rs) writes COM, d3dcommon, DXGI, Direct3D 11 and Direct3D
  12 in one generation, so one COM crate holds the plain data all of them name (a second generation for Direct3D 12 alone
  would write a different COM crate into the same folder). The Direct3D 11, DXGI and COM crates it writes keep every bar
  of section 2 (below). `direct3d-11-glue` and `direct3d-11-slice` stay as they were.
- **Direct3D 12 cut to what its users call** (`DIRECT3D_12_SUBSET`): D3's 33 names (its "30 methods" with Map, Unmap
  and GetDesc) and the 18 that make the device, queue, allocator, list, heap, root signature, committed resource and
  fence and run the list: 14 interfaces, 51 methods, 10 kinds; the C tables keep every slot of each interface, the rest
  refusing. 34 enumerations, 2 masks and 8 interfaces judged (READ, src/api.rs `DIRECT3D_12_JUDGED`, `_EFFECTS`).
- **Generator changes** it needed: a structure a COM method returns crosses through a pointer the caller passes after
  `this`, which the method returns (d3d12.h's C form, `RetVal`), in every refusing entry and the C caller; an `IUnknown`
  field makes its structure generic over the API; the spike's slice is Direct3D 11 cut down, not any API with a cut;
  the C caller serves Direct3D 12's export by its own hostile library; its sweeps call an export that takes no interface
  id (D3D11CreateDevice) eight times a pass, so that the objects it makes are held by the sweeps however many cases the
  set has (with Direct3D 12's 120 cases added, the honest run had reached only 469 of 755 cases; now 753 of 755).
- **The front moved** to `crates/direct3d-12/implementation/translated` (`wcontainers-direct3d-12-translated`), its
  paths to the shared test files and shaders two levels deeper.
- **Glued: 38 of the 51.** Not glued, each with its reason in the report (READ, d3d/d3/report.txt), and what each needs:

| Method | Why not | Needs (next run) |
|---|---|---|
| CreateRenderTargetView, CreateShaderResourceView, ClearRenderTargetView, OMSetRenderTargets | `D3D12_CPU_DESCRIPTOR_HANDLE.ptr`, a pointer-width integer the system writes descriptors at: refused by kind | an exception line: a handle is (heap, index), the glue bounds the index by the heap's recorded description and computes the address from the heap's start and the device's increment |
| GetCPUDescriptorHandleForHeapStart, GetGPUDescriptorHandleForHeapStart, ID3D12Resource::GetDesc, ID3D12DescriptorHeap::GetDesc | a structure returned by value (refusing entries carry the convention; the glued form does not yet) | the `RetVal` form in both glues (the calling glue's own heap start feeds the handle line above) |
| SetGraphicsRootDescriptorTable | `D3D12_GPU_DESCRIPTOR_HANDLE` by value (a structure of one UINT64) | glue for a one-integer structure by value, and the same (heap, index) line for GPU handles |
| CreateGraphicsPipelineState, CreateComputePipelineState | descriptions holding shader bytecode pointers, the input layout, stream output and the root signature's object | the description's pointers as slices of the trait (bytes and structures in, copied once), its root signature an object |
| CopyTextureRegion, ResourceBarrier | structures holding a resource's object inside a union | a union whose member the selector field picks (the type of copy location, of barrier) |
| ExecuteCommandLists | an array of command lists of several kinds | the array form of section 2's "several kinds" |
| Map (and Unmap's range) | memory lent until Unmap, `void**`, and `D3D12_RANGE` of pointer-width integers | the `Lent` line of Direct3D 11's Map, with the range as numbers checked against the resource's recorded size |

  GPU virtual addresses (`D3D12_GPU_VIRTUAL_ADDRESS`, a UINT64 in SetGraphicsRootConstantBufferView,
  SetComputeRootConstantBufferView, SetComputeRootUnorderedAccessView, IASetVertexBuffers, IASetIndexBuffer, SOSetTargets)
  pass today as numbers, by their type. INFERRED: such an address reaches only the GPU's memory of this device, which the
  CPU reaches only through Map's lent bytes (`VolatileBytes`), so a wrong one is the GPU's fault, not memory unsafety of
  ours; the default-deny rule cannot tell an address from a number by type here. To settle: either an exception line that
  makes each a (resource, offset) bounded by the resource's size, or a ruling that they are numbers.

MEASURED at a2f3a88d0 (job gacd/20261127-103754-942542, log d3d/d3/claim-a2f3a88d0.log):

| Bar | Result |
|---|---|
| Generator build, written twice, equal to the tree | 0; IDENTICAL; SAME AS WRITTEN (all five API crates) |
| GLUED / NOT GLUED over the set | 629 / 135 (Direct3D 11's 591 and 52 unchanged; Direct3D 12's 38 glued, 13 of its 51 refused with their reasons, the rest of its slots outside the cut) |
| check, clippy -D warnings (all targets, the 22 packages); windows-gnu and -msvc type-check | 0, 0; 0, 0 |
| Tests, default and AddressSanitizer (Direct3D 12's conformance on its recorder and hostile implementation, directly and through both glues, among them) | status 0; 0 reports |
| C caller honest, default and AddressSanitizer | 0, 0; cases 753 of 755, exports 9 of 9, never reached 2 = listed 2 |
| Fuzzing under AddressSanitizer, 3 seeds x 10M: Direct3D 11's hostile set; the C caller over every table of the five APIs | 3 of 3, 3 of 3; 0 reports |
| The slice and its harness (each test alone, three builds) | IDENTICAL, check 0, clippy 0, tests 0; 75 of 75 |
| The five plants of section 2 at this commit | each caught again (status 101; the two upload plants an AddressSanitizer READ past the region) |
| The fronts with every lint capped at a warning (a measuring device: shaders' unsafe is the implementations track's) | check --all-targets of the Direct3D 11 and 12 fronts and directx 0; the Direct3D 11 front's tests 0 |
| Lines naming `unsafe` | Direct3D 12 direct 826 (new), its interface, recorder, hostile, conformance 0; Direct3D 11 direct 7,081; DXGI direct 2,548; COM direct 95; d3dcommon direct 63; the Direct3D 12 front 503 (moved, unchanged) |
| Linter on the five API crates (the translated fronts apart) | 27,104 findings: public_outside_interface 4,292, magic_literal 4,272, name_unanswered 3,236 and summary_unanswered 2,745 (the model rule sets, no key on the machine), function_summary_not_third_person 3,032, the rest below 500 each; 1 crate_not_member (the C caller, below) |

Not run on Direct3D 12 yet: a hostile set's lie tests and fuzzing of its own (Direct3D 11's lies.rs and effects.rs are
written for Direct3D 11 alone), and hostile tests of its rows (it has none: no row is needed by the 38 glued).

## 6. A6 and A7 (desktop OpenGL with EGL, Vulkan): not started

READ (the needs file's A6, A7): A6 is desktop OpenGL 4.5, compatibility profile, through Mesa's EGL; the Khronos front
end already reads gl.xml, so it is a new set of the `khronos` command for the `gl` API (A4's calls plus the 14 and the 16
entry points listed), and EGL's device enumeration (`eglQueryDevicesEXT`, `eglQueryDeviceStringEXT`,
`eglGetPlatformDisplay`) added to the EGL crate; its folder cannot be `crates/opengl`, which is the Gallium driver. A7
is the Vulkan API from vk.xml (Apache-2.0), a front end of its own: handles, structures chained by `pNext` (a raw pointer
the default-deny rule refuses unless a line names each chain), and `map_memory` lent until `unmap_memory`. Waits on
nothing but this track's time.

## Questions for the orchestrator

None open. Both of the last run's were ruled and followed (section 0.3).

## Security

Lines naming `unsafe` (the root manifest's count, comments included), a2f3a88d0 -> c6339e7a7 (MEASURED, claim above):
COM direct 95 -> 95; d3dcommon direct 63 -> 63; DXGI direct 2,548 -> 2,548; Direct3D 11 direct 7,081 (+ its separate C
caller 4) -> 7,115 (the C caller's 4 moved in as its integration test, plus tests/exact's marked calls into exact.c);
Direct3D 12 direct 826 -> 784 (the refused GPU-address and descriptor-address methods carry no marks). Direct3D 11
hostile and recorder 1 each: the line `#![forbid(unsafe_code)]` of their tests, not code. Every interface, recorder,
hostile and conformance crate: 0 `unsafe` code, under the workspace's `forbid`. Marks (`expect(unsafe_code`) in direct
crates: 953. The fronts unchanged: Direct3D 11 front 10, Direct3D 12 front 503, directx 1,077. Every `unsafe` is a
marked single operation in an `implementation/direct` crate (or its own tests) with its own deny table.

New dependencies: none. `cc` (already in the lock) is now an optional build-dependency of the Direct3D 11 direct crate,
used only under its `c-caller` feature; the test crates it names as dev-dependencies are this set's own.

Hostile suites run (MEASURED, fresh AddressSanitizer target): the C caller over every table of the five APIs, the exact C
tests both ways, Direct3D 11's hostile set's lies and 3 x 10M fuzzing, the probes; 0 reports. The repository's
hostile-guest suite is not this track's and was not run.
