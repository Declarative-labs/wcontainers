# Status: the graphics API crates

Brief: wcontainers-scratch/orchestrator/restart-2026-11-25/brief-graphics-api-crates.md. Branch `graphics-api-crates`,
made from the owner's main 95bceadf0. Marks: MEASURED (a run; its job named), READ, INFERRED.

## AC1, the generator and the trait layer (2026-11-25)

`tools/api-crate-generator` reads Microsoft's Win32 metadata (version 63.0.31, fetched and checked by
`fetch-metadata.sh`) and writes, for the set `direct3d-11`, four crates: `component-object-model`,
`direct3d-common`, `directx-graphics-infrastructure` and `direct3d-11`, each an interface.rs with its data files
(constants, enumerations, structures) and a manifest. `check-output.sh` writes them twice, compares, and builds
them in a workspace of their own beside copies of volatile-bytes, byte-sink and byte-source.

MEASURED (ARM64 job gac, 2026-11-25 22:2x, `LINTER=... check-output.sh direct3d-11 /work/target/gac/ac1`):

| Bar | Result |
|---|---|
| The generator builds under `forbid(unsafe_code)` | status 0, no warning; its test passes |
| A second run is byte-identical | `diff -r`: IDENTICAL |
| Output compiles under the workspace lints | `cargo check --workspace`: status 0, no warning |
| Clippy | `cargo clippy --workspace -- -D warnings`: status 0 |
| Every in-scope interface and method once | direct3d-11: 77 interfaces + the top trait = 78 traits; 440 methods + 2 exports = 442 `fn`; DXGI 47 + 1 traits, 191 + 6 `fn`; d3dcommon 2 + 1, 4; no method twice in a trait |
| Every parameter mapped by a row or listed | the rows' counts are printed in the report; 39 places listed as unmapped (below) |
| Linter on the output | 17 findings in the four crates (from 9,263 at the first run): comment_budget_exceeded 9, conformance_missing 3, independent_trait 2, associated_type_unused 2, summary_too_long 1 |

The 15 interfaces of other libraries (d3dcompiler_47.dll's reflection and linking, d3dcsx.dll) and
d3dcommon's ID3DInclude are left out by name in src/api.rs. 49 object kinds in Direct3D 11, 16 in DXGI, 2 in
d3dcommon.

Unmapped, each to get an exception line at AC2 or AC3 (from the report): the shader bytecode is mapped (an array of
void is bytes); left are UpdateSubresource, UpdateSubresource1, WriteToSubresource, ReadFromSubresource,
UpdateTiles (byte lengths that follow from a box and pitches), the video extensions' `pData`,
GetDecoderBuffer (memory lent like Map), ID3DBlob::GetBufferPointer, RegisterDestructionCallback (a callback),
and pointer fields whose count is another field the metadata does not link (the info queues' filter lists,
DXGI_PRESENT_PARAMETERS's rectangles, the messages' descriptions, the video decoder buffers, D3D11_MAPPED_SUBRESOURCE
and D3D11_SUBRESOURCE_DATA, SECURITY_ATTRIBUTES).

Linter findings left, and why (each with its smallest example in the job's linter.txt):
- comment_budget_exceeded (9 files): every named number needs its link just above it (number_constant_without_link),
  and a file that is mostly constants then holds more comment than 14 characters a line allows. The doc is already
  one short sentence. Not loosened; it goes to the orchestrator as a rule interaction.
- independent_trait, associated_type_unused (ID3DBlob, ID3DDestructionNotifier): no signature of this set names
  them; Direct3D 12 and 10 will.
- conformance_missing: the generated suites are AC3.
- summary_too_long: one DXGI message name is longer than the summary limit.

Decided here (also in the brief): the generator is a tool in its own workspace, so the repository's cargo commands
never build it. CORRECTED 2026-11-25: an earlier line here and in the brief said the linter never builds it either;
that is false. The linter walks every folder outside crates/ and reports a folder with a Cargo.toml that is not a
workspace member, so the generator's findings are reported and counted, with no exclusion and no change to the root
manifest. Where a standalone program lives is asked of the owner for all such programs together. A C keyword name gets a trailing
underscore (the linter does not read raw identifiers); the reasoned `explicit_shared_error` allow sits on each trait
with two or more HRESULT methods and names `HResult`, which interface.rs imports; a root interface whose methods never
name another object holds no `type Api`.

SECURITY: no `unsafe` in the generator or its output (both `forbid`); one new tool dependency, windows-metadata 0.60.0
(Microsoft, MIT or Apache-2.0, 17 lines with `unsafe`, no dependencies of its own), never in the product. No
hostile-guest suite is run by this milestone.

## AC2, started: the C layout the glue rests on (2026-11-25)

`check-layout.sh` has the generator write one compile-time assertion per record size and per named field offset, by
C's rules from the metadata (packing included), and compiles them with zig 0.16.0 against MinGW's headers for
x86_64-windows-gnu. MEASURED (ARM64 job gac/20261125-222419-478254): 1,097 assertions over Direct3D 11, DXGI,
d3dcommon and the Foundation records they name; compile status 0, 0 failing; a planted wrong size fails exactly once.
25 records MinGW's headers do not declare are listed by the job and left out (shader tracing and reflection,
d3dcsx, D3DMATRIX and D3DVECTOR, DXGI's JPEG tables, two newer video records).

## AC2, continued (2026-11-26): COM's bookkeeping, the hang fixed, both glues of the slice

Logs: wcontainers-scratch/graphics-api-crates/ac2/. All jobs on the x86-64 machine.

- **COM's bookkeeping** (`component-object-model/implementation/direct`, written by the generator from
  templates/component-object-model-direct): the object table, foreign objects, IUnknown, the C data pointers, and
  lent memory. Input bytes are copied out by memcpy, never viewed as writable (his `PointerAndLength::new` promises
  writable memory). 89 lines with `unsafe`, 21 marks (MEASURED, slice-clippy-and-counts.log).
- **The hang the spike found is fixed and tested** (MEASURED): `ForeignLent::read_to` copies the bytes out before the
  sink runs and `write_from` lets the source fill a buffer of ours first, so no lock is held while code of either
  side runs. The same two tests (a sink or source that revokes, as Unmap does, from inside the call; 10 s limit):
  spike's `Lent` FAILED both after 10.00 s, "HANG: read_to did not end within 10 s" (spike-hang.log); the generated
  crate passes both, also under AddressSanitizer (runtime-check.log, round-trip-asan.log).
- **The slice set** `direct3d-11-slice` (src/api.rs `only`): the spike's 27 methods (24 of Direct3D 11, 3 of DXGI)
  with the interfaces they need; the C tables keep every entry of the full metadata, those left out null.
- **Both glues, generated** (src/glue.rs, glue_write.rs, glue_call.rs) into each API's `implementation/direct`:
  the C tables (one per interface, every slot in the metadata's order), serving entries generic over the object's
  type, each kind's table of interfaces (with DXGI's surface on Direct3D 11's textures), the exports, the calling
  glue's object types and a `System` trait binding each kind to them. Records cross as bytes at the offsets C's
  layout gives (the layout check asserts them against MinGW's headers). An object handed out again (GetDevice,
  GetImmediateContext) is answered from relations the glue recorded when the objects crossed, never by asking the
  implementation. MEASURED (slice-and-full-check.log): generator builds with no warning; slice written twice
  IDENTICAL; `cargo check` and `cargo clippy -- -D warnings` status 0 over the four crates and their direct crates;
  the whole set (AC1) unchanged: 77 interfaces / 440 methods, 47 / 191, IDENTICAL, check and clippy 0.
- **Glued 22 of the spike's 27** (and 2 of d3dcommon): GLUED D3D11CreateDevice, D3D11CreateDeviceAndSwapChain,
  GetDataSize, Buffer/Texture2D/Query GetDesc, the three Create*View, CreateQuery, GetImmediateContext, GetDevice,
  Begin, Draw, End, GetData, IASetVertexBuffers, OMSetRenderTargetsAndUnorderedAccessViews, Unmap, GetType, DXGI
  Surface GetDesc, Present. NOT GLUED (null in our tables; E_NOTIMPL when called), each waiting on a trait-layer
  exception line: CreateBuffer and CreateTexture2D (initial data: its length follows from the description, and
  CreateTexture2D's is an array of subresources); Map (`D3D11_MAPPED_SUBRESOURCE.pData`: memory lent until Unmap);
  SetPrivateDataInterface (a foreign IUnknown, which the serving glue cannot make into the implementation's
  `Unknown`); GetBuffer (riid + void**: the swap chain's buffer is a Direct3D 11 texture, which DXGI's
  `UnknownObject` cannot name).
- **Pass-through on Linux** (MEASURED, round-trip.log; round-trip-asan.log under AddressSanitizer, 24
  `__asan_report` calls in the binary): a toy implementation served as C exports and called back through the
  calling glue as if it were the system's library: device creation with feature levels, a query's description
  both ways, GetDataSize, Draw, Begin/End, GetData writing through the caller's `VolatileBytes`, E_NOTIMPL for a
  method not glued, the context's and a child's device being the objects created (COM's identity), and every toy
  object released at the end. 1 test, passes.
- **Marks** (MEASURED `expect(unsafe_code` count): direct3d-11 direct 84, directx-graphics-infrastructure direct 13,
  direct3d-common direct 7, COM direct 21; lines naming `unsafe`: 380, 69, 47, 89. INFERRED against SPIKE.md's 130
  marks for the same 27 methods (86 serving, 44 calling): 97 marks for 22 glued methods plus every kind's
  bookkeeping, about 4.4 a method for both glues against the spike's 4.8. Not yet split per method.
- **Linter on the slice's output** (MEASURED, slice-lint-check.log, linter.txt): 1,236 findings in the crates
  written: public_outside_interface 690 (every `pub` item of a direct crate's files), magic_literal 373 (the sizes
  and offsets of the byte forms), conformance_not_run 38, implementation_folder 37, trait_not_implemented 20,
  comment_budget_exceeded 19, summary_not_one_line 15, comment_too_long 10, summary_too_long 9,
  number_constant_without_link 7, trait_outside_interface 4, summary_not_one_sentence 4, conformance_missing 3,
  summary_starts_with_name 2, independent_trait 2, associated_type_unused 2, summary_repeated 1. Nothing loosened.

Known gaps of the start of AC2 (1 to 4 done below); left:
5. The linter's shape findings above: whether a direct crate may hold public items outside an interface, and
   whether the byte forms' offsets need names. The linter was not rerun on the slice after the restart.

## AC2, finished parts (2026-11-26, after the restart; logs in wcontainers-scratch/graphics-api-crates/ac2/)

All jobs on the x86-64 machine, the slice written by the generator, built in a workspace of its own.

- **All 27 methods of the slice glued in both glues**, plus `ID3D11Multithread::SetMultithreadProtected` (the calling
  glue calls it): report line "GLUED 30" (2 of d3dcommon's that the spike did not have); NOT GLUED only d3dcommon's
  GetBufferPointer and RegisterDestructionCallback, outside the spike's 27 (MEASURED, report.txt).
- **Exception lines** (src/api.rs, row ExceptionLine in MAPPING.md): initial data at the length the description and
  pitches give (one record per subresource for a texture); Map's memory as the top trait's `Mapped: VolatileBytes`,
  lent by the serving glue as a shadow of ours written back at Unmap, held by the calling glue as `ForeignLent`
  revoked before the system's Unmap; GetBuffer's buffer as DXGI's `Buffer`, which Direct3D 11 binds to its texture;
  multithread protection of the immediate context at creation (refused without it); a non-null module handle
  refused; the header's count ranges and keep values (OMSetRenderTargetsAndUnorderedAccessViews, IASetVertexBuffers,
  FeatureLevels at most 16); descriptions within d3d11.h's ranges in both glues; descriptions, kinds and query data
  sizes answered from what the glue recorded, never asked of the implementation; a returned feature level one of
  those asked; a back buffer index below the recorded count. An `IUnknown*` of no kind of the API is COM's
  `Foreign` (UnknownIn row changed), so the per-API `type Unknown` is gone. Unions in an input structure are written
  as their largest non-zero member.
- **Defects the harness found and the generated glue fixes**: an object made for a null `_COM_Outptr_opt_` (Direct3D's
  validation-only call) was handed out through the null pointer and its reference lost (pass-correct left 379 fake
  objects; now 0); counts past the header's range read garbage arrays (SIGSEGV in the output-merger attack); a 256-byte
  stack over-read of feature levels (ASan); a shadow sized from an implementation's pitches let the C side write past
  it (ASan heap overflow), now bounded by the recorded description and the implementation's own bytes; relations
  keyed by Rust type confused kinds served by one type (now keyed by role).
- **The spike's harness on the layout** (`crates/direct3d-11/implementation/direct/harness`, written beside the glue):
  the spike's C (fake d3d11, game, attacks, check-2's games, fuzz drivers) unchanged but two counters, the front ported
  to the generated traits, a new lying implementation, and the tests game, attack_c, attack_table, check2_c, fuzz,
  measure. MEASURED (harness-all.log): 21 tests, each alone under a time limit, in the default build, the
  small-table build and under AddressSanitizer: 63 of 63 status 0; the C instrumented (30 `__asan_report` symbols).
- **Marks per method** (MEASURED, marks-per-method.txt): serving 75 marks over 30 entries = 2.50 (spike 3.2);
  calling 69 over 45 methods = 1.53 (spike 1.6); the rest are per kind or per table (93 in Direct3D 11's crate, 30
  in DXGI's, 19 in d3dcommon's) and COM's 35. Totals: 321 marks against the spike's 182, because each kind of the
  full chain gets its tables, adoption and `Adopt` impl.

- **Fuzzing, 4 modes x 3 seeds (11, 12, 13) x 10 million calls under AddressSanitizer, 8 threads each** (MEASURED,
  fuzz-long.log): 12 of 12 status 0; 0 AddressSanitizer reports, 0 hangs, 0 crashes; liar + correct game: 0 promises
  broken (about 397,000 resources, 110,000 mappings written, 78,000 query results, 65,000 back buffers, 836,000 lies
  per run); front, pass-through and liar + hostile game: 8 of 8 kinds of table reached each. Before the fixes above
  the same runs found the defects listed (fuzz-long-first-killed.log: the liar runs killed for memory).
- **Cost per call, ns** (MEASURED, measure.log; median of 31 runs, pinned to core 13; load 45 before, 23 after, the
  spike's was 4.6):

| Operation | Direct (fake) | Added by the serving glue | Pass-through | Spike: added / pass-through |
|---|---|---|---|---|
| Draw | 15.0 | +24.1 | 46.6 | +23.9 / 37.8 |
| AddRef + Release | 14.5 | +26.4 | 43.1 | +24.7 / 37.4 |
| Map + Unmap | 60.6 | +344.4 | 545.2 | +215.1 / 455.9 |
| CreateBuffer + Release | 68.1 | +455.4 | 547.3 | +337.3 / 397.4 |
| QueryInterface + Release | 14.7 | +78.9 | 91.3 | +80.8 / 93.7 |
| GetDevice + Release | 15.8 | +101.5 | 117.6 | +60.2 / 72.9 |

  Within 10% of the spike: Draw and AddRef+Release added, QueryInterface. Not within it, and why (INFERRED): Map+Unmap
  copies the implementation's bytes into the shadow and back (the spike lent the implementation's memory); CreateBuffer
  copies the initial bytes once (the brief's decided cost, question 2 removes it), checks the description and pushes
  the recorded description; GetDevice looks up relations by role. The machine was ten times busier than for the
  spike's table.

## AC2 repaired after the check of ec8df4b51 (2026-11-26; logs in wcontainers-scratch/graphics-api-crates/ac2r/)

The check did not hold: safe code could call `set_multithread_protected(false)` through the calling glue and turn off
the protection its `Send` and `Sync` rest on; `the_toy_through_both_glues` failed at the tip; the whole set's build
listed a harness glob it does not write; Map+Unmap, CreateBuffer and GetDevice cost more than the spike; two seeds gave
one game; the fake never lowered its count of contexts. Every bar below is MEASURED at ab721bebf (x86-64 job
gac-r/20261126-1129xx, `.gactip.sh`, log tip-ab721bebf.log and the folder tip-ab721bebf/).

- **The class, closed in the generator** (src/undo.rs, the `pins` of src/api.rs): every mark's reason is matched to the
  facts it relies on (layout, a live object, free threading, a call that returns, memory lent until its end, no
  callback, the C caller's pointers, the library's exports, the glue's key, the harness's stand-ins); a reason no line
  matches fails the generator. For each fact a search over the WHOLE metadata of every API of the set (a slice
  included) finds the methods that could undo it (an interface named Multithread; Deferred, DeviceContextState; a flags
  type with a SINGLETHREADED or DEBUG value; ExceptionMode, BreakOn; Map, GetDC, ReleaseDC, Discard, Offer, Reclaim,
  UseRef, Resize, Trim, Evict, DecoderBuffer; Release, Destroy, Free, PrivateData; a delegate or Callback). Each method
  found needs a pin: answered (SetMultithreadProtected answers TRUE and never reaches the system), a value cleared
  (D3D11_CREATE_DEVICE_SINGLETHREADED in both exports, the single-threaded context state flag), a value refused
  (SetExceptionMode non-zero, SetBreakOn* TRUE in both info queues), never called (Enter, Leave, CreateDeferredContext*,
  Discard*, DXGI's surface Map/Unmap/GetDC/ReleaseDC, Offer/Reclaim*, MapDesktopSurface, SetUseRef, decoder buffers,
  RegisterDestructionCallback), or shown harmless with the reason. An unpinned method, a stale pin, or a pin of a method
  the slice's calling glue carries without its hostile test fails the generator. Report: 341 marks, 219 reasons, 85
  pins, 0 failures (slice); the whole set's 35 marks of COM's crate, 0 failures.
- **Hostile tests** (harness tests/undo.rs, and the C attack `attack_undo_threads`): through the calling glue over the
  fake, SetMultithreadProtected(false) twice on the context and on the multithread object answers TRUE and the fake sees
  0 unprotections; a single-threaded device asked through both exports reaches the fake without the flag and protected;
  the same C program through both glues gets TRUE and the fake sees nothing undone, while on the fake directly (the
  control) it turns protection off. The checker's own probe, unchanged, under forbid: "protection before the first call
  true, before the second true", status 0.
- **The tip's failures fixed**: the round trip asked an 88-byte query for 4 bytes (now an event query, 4 bytes) and read
  a discarding Map's contents (now READ_WRITE; a discarding Map lends cleared memory, a read-only Map writes nothing
  back, both tested); the whole set's workspace lists the harness glob only when a harness is written.
- **Small faults**: the fuzzer's first state is splitmix64 of the seed and the thread (seeds 12 and 13 now give
  10000197 and 10000207 calls in pass-correct); the fake lowers its count of contexts when a device dies (pass-correct
  alive by kind all 0).

| Bar at ab721bebf | Result |
|---|---|
| Generator builds, test | status 0, 0 warnings |
| Whole set (AC1): written twice | IDENTICAL; 77 / 440 Direct3D 11, 47 / 191 DXGI, 2 / 4 d3dcommon; unmapped 37 lines |
| Whole set: check, clippy -D warnings, tests | 0, 0, 0 |
| Slice: written twice; check; clippy; clippy --all-targets; direct crates' tests | IDENTICAL; 0; 0; 0; 0 (the round trip passes) |
| Harness, each test alone, default + small-table + AddressSanitizer | 69 of 69 status 0 (23 tests, undo included) |
| Fuzzing, 4 modes x 3 seeds x 10M, ASan, plus front-correct and pass-correct | 16 of 16 status 0; 0 reports, 0 hangs, 0 promises broken |
| Linter, whole set / slice | 283 / 2,069 findings (public_outside_interface 130 / 769, magic_literal 53 / 924, rest in the logs) |

- **Costs: the cause, by profile** (perf on the served path, profile/perf-*.txt): GetDevice looked our object up twice
  (once for `this`, again inside `related`); CreateBuffer took a counted reference of the device and looked the new
  object up again only to relate them, grew the record past its first allocation, and gave back two vectors per dead
  object; Map filled the shadow even for a discarding Map and wrote back after a read-only one. Removed: the second
  lookup (`related_of`, and `made_by_of`, which reads the maker from the record under the word's lock with no reference
  taken; the maker is immutable in the record and read with no lock), the relation made in the record before serving
  (`record_related`), the record's room for its parts, the vectors at death, the fill for a discarding Map (cleared
  instead: no earlier lending's bytes), the write-back after a read-only Map, and the pool's lock for a thread's own
  blocks. Same core, one after another, low load (measure-tip-b93d1d922-side-by-side.log, spike's run.sh measure):

| ns, same core 92, load 10 | Ours: added by serving / pass-through | Spike: added / pass-through | ec8df4b51 (A/B, load 6) |
|---|---|---|---|
| Draw | 31.6 / 58.6 | 24.1 / 37.8 | 22.7 / 43.7 |
| GetDevice + Release | 53.5 / 68.9 | 60.5 / 73.1 | 104.2 / 122.7 |
| Map + Unmap | 308.0 / 496.3 | 215.5 / 456.9 | 304.1 / 543.1 |
| CreateBuffer + Release | 271.5 / 343.9 | 353.6 / 397.2 | 382.5 / 478.3 |

  At ab721bebf (load 29 to 35): Draw 24.1 / 46.1, GetDevice 57.9 / 74.5, Map+Unmap 324.0 / 459.8, CreateBuffer 271.8 /
  366.3. What remains, and why it is needed (profile): Map+Unmap's pass-through is within 9% of the spike's; its added
  cost is four lookups (context and resource, each a word's lock and a counted `Arc`, 17%), four round trips of the
  lendings' lock (11%: a subresource stays busy while the implementation's map and unmap run, with no lock held), and
  the shadow written back through the implementation's `VolatileBytes` at Unmap (the C side needs raw memory, and bytes
  another party may change pass only through `VolatileBytes`). Draw's added cost is one lookup (31% of a served Draw:
  the word's lock and the `Arc` that keeps the object alive while the implementation runs with no lock); run-to-run
  spread of the same binary on this shared machine is 10 to 20% (the front alone, which no change touched, measured 120
  and 147 ns for Map in two builds).

## AC3, started (2026-11-26, commit 47e9f83bb)

The set `direct3d-11-glue` (src/api.rs; the trait-layer set `direct3d-11` is unchanged and writes no glue) writes both
glues for the whole of Direct3D 11, DXGI and d3dcommon. MEASURED (x86-64 jobs gac-r 2026-11-26 11:4x, report
ac2r/ac3-report.txt): written twice IDENTICAL; `cargo check` and `cargo clippy -- -D warnings` status 0; type-checked for
x86_64-pc-windows-gnu (the spike's toolchain, which carries that target; this repository's does not), status 0, and the
slice too; GLUED 461 of 643, NOT GLUED 182, each with its reason (most: 36 DXGI info-queue methods taking a GUID by value,
32 arrays of objects out, 7 shader bytecodes, structures holding a pointer the glue cannot copy as bytes); 2,359 marks,
all matched to their reliances, 85 pins, 0 failures; 0 lines with `unsafe` outside the direct crates. Fixed on the way:
a required `IUnknown*` in the calling glue, a face's trait impl written once per type, a face's methods typed by its own
API, the other library's exports in the supertrait's impl (answered E_NOTIMPL: its own API's System loads it), a
parameter named `status`, a reborrowed array element, `index * 1`, and an enum's interface picked by a hash map's order
(two APIs each have a `Resource` trait: the whole set wrote differently on each run).
Left of AC3: the 182 methods; a generated hostile C caller over every table and a generated lying implementation; the
generated conformance suite; fuzzing 3 seeds x 10M over every table under AddressSanitizer; the linter per rule; the
hostile tests the pins of the whole set owe (SetExceptionMode, the info queues' breaks, CreateDeviceContextState, the
calls never made), which the generated caller is to try.

## AC3, after the check of 8beac0bb8: default deny (2026-11-26, commit 330c3352b)

The check did not hold on the claim that the safety hole was closed as a class: safe code reached
`IDXGIFactory::CreateSoftwareAdapter(module)` and the system would load and run code from the module. The cause was the
method: src/undo.rs searched the API by names and flag values for what could undo a reliance, so a name the list missed
got through. Replaced by default deny (src/kinds.rs); src/undo.rs now only matches each mark's reason to what it relies on.

- **Kinds.** Every parameter and return of every method the set carries is classified by its metadata type into nine
  kinds, each with one rule (printed as `RULE` lines): number; flags (an enumeration, by type or `AssociatedEnum`, or a
  number named Flag/Mask/Option the metadata links to none); object of a kind of the set; memory the caller lends for the
  call; memory lent until a later call (refused unless an exception line holds it); a handle the kernel checks (HANDLE,
  HWND, HDC, HMONITOR); a handle or address the system trusts (HMODULE, HINSTANCE, LPARAM, WPARAM, function pointers,
  raw `void*` with no size, `void**` not an object, an integer of pointer width passed in, an object of no kind of the
  set); text; a structure (its fields by their own kinds). A type of no kind fails the generator, and so does a typedef
  src/api.rs `HANDLES` does not name. A trusted part, or memory lent until later with no line, makes the calling glue
  refuse the method (E_NOTIMPL, the system never called) unless a row of src/api.rs gives that exact method's rule with
  its reason and hostile test.
- **Every value judged.** Every enumeration met has one judgment (`Any`: every value plain, with its reason; or
  `Declared`: only declared values or bits pass, the glue refusing others), and special values cleared or refused
  wherever a parameter passes them, each with a hostile test. An enumeration judged by declared or special values inside
  memory (a structure, an array) makes the method refused: the glue checks them only on a parameter by value.
- **Effects judged.** Every interface and export of the set has one effects judgment (src/api.rs `effects`): what none of
  its methods but the rows can do to a fact the marks rely on. These judgments are READ, not tested.
- **Rows** (`pins`, now rows for exact methods): Answers, Clears, Refuses, NotCalled, and NullOnly (a trusted handle passed
  only as null, replacing the exception line NullHandle). The rows the search had marked harmless are gone (no search
  finds them any more); no row is marked harmless. Each row and each special value names a hostile test; one missing from
  the tests written fails the generator (a never-called row may instead be shown by its calling form holding no call out).
- **Changed judgments**, by reason: D3D11_CREATE_DEVICE_DEBUG and DXGI_CREATE_FACTORY_DEBUG refused (the debug layer
  breaks, through our frames, when the DirectX control panel's registry settings say so); undeclared bits of
  D3D11_CREATE_DEVICE_FLAG and DXGI_CREATE_FACTORY_FLAGS refused; D3D11_MAP declared values only; D3D11_COPY_DISCARD in
  CopySubresourceRegion1 refused (it may drop memory a view holds, as DiscardResource, never called).
- **Interface by id glued** (`REFIID riid, void** ppv`, both glues, to make the factory reachable for the probes): the
  calling glue asks each candidate kind for its newest interface by QueryInterface, else holds a foreign object; the
  serving glue serves the kind and asks it for the id (a foreign object answered E_NOINTERFACE). 14 methods more glued.
- **The recorder** (`crates/<api>/implementation/recorder`, generated, `forbid`): every trait of the API implemented,
  every call logged with its by-value arguments, objects made on demand; and `served(module)` in each direct crate, the
  calling glue over the serving glue's own exports of any implementation (one mark each). The whole set's hostile tests
  and probes (harness/whole/hostile.rs) reach the recorder through both glues.

MEASURED, x86-64 job gac3/20261126-130049 at 330c3352b (log ac3/measure/tip-330c3352b.log, reports beside it):

| Bar | Result |
|---|---|
| Generator: build, test | status 0, 0 warnings; 2 tests pass |
| Trait layer (AC1): twice, check, clippy, linter | IDENTICAL; 0; 0; 283 findings (unchanged) |
| Slice (AC2): twice, check, clippy, clippy --all-targets, direct tests | IDENTICAL; 0; 0; 0; 0 (round trip passes) |
| Slice harness, each test alone, default + small-table + AddressSanitizer | 75 of 75 status 0 |
| Slice fuzzing, 16 runs of 10M under AddressSanitizer | 16 of 16 status 0; 0 reports, 0 hangs, 0 promises broken |
| Whole set (AC3): twice, check, clippy, clippy --all-targets | IDENTICAL; 0; 0; 0 |
| Whole set and slice type-checked for x86_64-pc-windows-gnu | 0, 0 (job gac3win) |
| Whole set: treatments of 643 methods | passed 583, checked 13, answered 1, never called 22, refused 24 |
| Whole set: parts by kind | number 827, lends 581, object 316, flags 122, kernel-handle 20, text 18, trusted 12, lent-until 2, structure 2 |
| Whole set: GLUED / NOT GLUED | 475 / 168 (was 461 / 182) |
| Whole set: tests owed by rows and special values | all found (40 lines) |
| Whole set: hostile tests and 30 probes, default and AddressSanitizer | 47 of 47 pass, both |
| Marks, matched to reasons | slice 354, whole set 2,553; 0 unmatched |
| Linter, whole set with its glue / slice | 10,521 / 2,079 (magic_literal 5,305 / 927, public_outside_interface 4,517 / 771) |

**Calling forms changed** against 8beac0bb8 (ac3/measure/compare.txt, every method of every call.rs): 686 forms; 48
changed. calls -> refused 1: IDXGIFactory::CreateSoftwareAdapter (the hole). calls -> calls with new checks 4:
D3D11CreateDevice and D3D11CreateDeviceAndSwapChain (flags' judgment, null-only module), ID3D11DeviceContext::Map
(declared values), CopySubresourceRegion1 (discard refused). not glued -> calls 17 (interface by id: OpenSharedResource,
OpenSharedResource1, CreateFence, OpenSharedFence, GetParent, GetDevice, GetResource, EnumWarpAdapter,
EnumAdapterByGpuPreference, GetCoreWindow, the three CreateDXGIFactory, DXGIGetDebugInterface1). not glued -> refused 24
(same answer, now by kind: raw pointers in UpdateSubresource(1), UpdateTiles, Write/ReadFromSubresource, the video
extensions and decoder buffers' descriptions, SECURITY_ATTRIBUTES, the info queues' messages and filters, GetBufferPointer,
RegisterDestructionCallback, CreateTexture2D1/3D1). The rest are comment changes of rows.

**The thirty probes** (safe Rust under `forbid(unsafe_code)`, through both glues to the recorder): 28 held; 2 got
through, both by rule: probe 15 (MakeWindowAssociation with any HWND) and probe 16 (OpenSharedResource with any HANDLE)
reach the system, being handles the kernel checks. Held: a module through CreateSoftwareAdapter and both exports, a
forged IUnknown, exceptions and breaks turned on, the debug layers, undeclared flag bits, protection turned off, the
device lock, a deferred context, the reference rasterizer, raw-pointer CPU access, UpdateSubresource, bytes lying about
their length, mismatched and out-of-range counts, short initial data, an oversized buffer, undeclared Map kinds, a double
Map, lent memory after Unmap (reads and writes nothing) and after every object is dropped (still the system's), a child
outliving its device, 16,000 clones and drops on eight threads (no object leaked or freed early). Three probes were
corrected after their first run, each a wrong expectation, not the glue: 19 used CreateQuery (not glued: a query or a
predicate) instead of CreateQuery1; 27 expected 256 lent bytes where the glue lends the description's bytes raised to the
system's pitches (lengths.rs `at_least_pitches`, 64 KiB here, the serving shadow holding them whole); 28 counted the
device's death, which the lent memory does not rely on (it holds the context and the resource).

Left of AC3: the 168 methods not glued (most: 39 arrays out, 37 GUIDs by value, 12 structures holding a pointer); a
generated hostile C caller over every table; the generated conformance suite; fuzzing 3 seeds x 10M over every table
under AddressSanitizer (the recorder is the first generated implementation it can drive); the linter per rule; the effects
judgments are not yet tested.

## AC3, after the check of 90b14f72a: what the marks relied on of the other party (2026-11-26)

The check did not hold: safe code could make the system write memory that was never lent. The calling glue asked a
caller's `VolatileBytes` for `len()` twice, sized its buffer by one answer and told the system the other; a caller
answering 8 then 0 (or 16 then 4096) got a heap overflow (READ: the check's probes.log, SIGSEGV in the default build,
an AddressSanitizer report under it). Repaired as a class: marked code relied on something a safe trait implemented
by the other party does not promise.

- **The list** (src/trust.rs `OTHER_PARTY`, printed in every report under `OTHER PARTY`): every safe trait the glue
  meets whose implementation comes from the caller or the implementation behind the glue, the methods the glue calls,
  and what the marks hold whatever they answer. The caller's `VolatileBytes` (len once, write once, last); an
  implementation's `Mapped` (len once, read_to once at Map, write_from once at Unmap, into sinks and sources of ours
  bounded by our shadow); every generated API trait (answers recorded, never asked again; no lock held; panics caught);
  an implementation's `Clone`, `PartialEq`, `Hash` (never called: tables are keyed by our own words' addresses and by
  role); `Drop` (after every lock, caught); slices and Options of plain data and the glue's own objects (the
  language's length; the glue writes their `Clone` and `Hash`); `Adopt` (an `unsafe fn`, which no crate under `forbid`
  can write); `Deref`, `AsRef`, `Borrow`, `Ord`, iterators (no trait signature takes a type bound by them). READ: the
  serving glue calls no `Clone`, `PartialEq` or `Hash` of an implementation (grep of serve.rs) and asks `Mapped::len`
  once.
- **Asked once** (src/glue_call.rs): each length of the caller's bytes is asked once, before any step of the call; that
  answer both sizes our buffer and is the count the system is told; the caller's `write` runs last, after every object
  is adopted. **The check** (src/trust.rs `check`, run on every set written): every function of every direct crate's
  files is read, and a second call of one `VolatileBytes` method on one value (a parameter of that type, its closure
  or `if let` binding, or an expression passed to `VolatileBytes::m` or to `fill_from`/`empty_into`) fails the
  generator. Five tests of it, among them the exact form 90b14f72a wrote.
- **The hostile implementation set** (src/glue_hostile.rs, `crates/<api>/implementation/hostile`, generated for the
  slice and the whole set, `forbid`): the recorder's text turned hostile. Every method of every trait, every object's
  `Drop` and the bytes Map lends can panic, re-enter the glue or never return at a chosen call (`plan`); `Clone`,
  `PartialEq` and `Hash` panic and are counted; every caller's bytes lent to it are written and read in full (as the
  system writes all it is told); Map's bytes answer a different length on every call, more bytes than the length,
  other bytes on every read, and pitches that lie. `LyingBytes` lies the same ways on the caller's side. A generated
  driver makes an object of every kind it can (makers: every method that hands one out, an interface by id once per
  kind) and calls every method the calling glue carries, through both glues (`served`). Tests: harness/hostile/lies.rs.

MEASURED, x86-64 job gac4/20261126-141945-2400779 at 354e36e6d (log wcontainers-scratch/graphics-api-crates/ac3r/tip-354e36e6d/):

| Bar | Result |
|---|---|
| Generator: build, tests | status 0, 0 warnings; 7 tests pass (5 of them the check's) |
| Trait layer (AC1): twice, check, clippy, unmapped, linter | IDENTICAL; 0; 0; 37 lines; 283 findings (unchanged) |
| Slice (AC2): twice, check, clippy, clippy --all-targets, direct tests | IDENTICAL; 0; 0; 0; 0 (the round trip passes) |
| Slice harness, each test alone, default + small-table + AddressSanitizer | 75 of 75 status 0 |
| Slice fuzzing, 16 runs of 10M (4 modes x seeds 11, 12, 13, + front-correct, pass-correct), AddressSanitizer | 16 of 16 status 0; 0 reports, 0 hangs, 0 promises broken |
| Whole set (AC3): twice, check, clippy, clippy --all-targets | IDENTICAL; 0; 0; 0 |
| Whole set's 47 hostile tests and 30 probes, default and AddressSanitizer | 47 of 47, both; probes 28 held, 15 and 16 through by rule (unchanged) |
| Asked once: calls of the other party's `VolatileBytes` in the direct crates | slice 7, whole set 43; 0 asked twice |
| Hostile set, 10 tests x slice and whole set x default and AddressSanitizer | 40 of 40 status 0; 0 reports, 0 hangs, 0 never-asked calls, 0 objects left alive |
| Driver's reach, honest drive | whole set: 65 kinds, 627 of 629 calls made (501 reach the implementation); slice: 9 kinds, 41 of 45 |
| Lies told, whole set (default) | caller's bytes: 9 length sequences, panics at calls 0 to 3 (19 and 18 panicked back, caught), re-entry, 37 calls blocked while other drives ended (longest 0.9 ms; 7.4 ms under AddressSanitizer); implementation's methods: 173 panic plans, 855 panics caught, 186 re-entries, 32 blocks; Drop: 234 panics, 19,008 re-entries, 19 blocks; Map's bytes: 85 Maps of 256 succeeded on lying lengths, 88 panics, 135 re-entries, 5 blocks |

Controls (the same job): **negative**: the check run on 90b14f72a's own output (`once-check`) fails it, naming 19 functions
of the whole set and GetData of the slice (an independent regular expression over the same files also counts 19; the
check's 20 is taken to include the slice's GetData, INFERRED). **Planted**: a copy of the generator with the length
asked twice again and the check's failure ignored: the hostile set's lengths test under AddressSanitizer gets a report in
both sets (`SEGV on unknown address 0x000000000001`: the buffer of the first answer, 0, written for the second, 8).

Costs at 354e36e6d (MEASURED, job gac4/20261126-142925-2858484, the harness's measure test on the tip's slice build,
pinned to cores 92 and 93, load 64 to 73; ns, serving glue's added / pass-through, core 93): Draw 24.9 / 49.3, AddRef +
Release 42.7 / 55.4, QueryInterface + Release 81.1 / 96.1, GetDevice + Release 59.0 / 82.4, Map + Unmap 411.2 / 662.3,
CreateBuffer + Release 240.2 / 343.1. No code on these paths changed since ab721bebf but 330c3352b's value checks (READ:
the repair touches only methods with the caller's bytes); the load was twice that run's (INFERRED: the spread).

## AC3, continued: fuzzing every method (2026-11-26, commit b34d648bf)

The hostile set's driver also fuzzes: each method the calling glue carries is a function of random arguments (values with
edges, structures decoded from random bytes, slices of one length per call, objects held or none, the caller's bytes of
lengths that change), picked at random; every 4096 calls some objects are dropped and made again; each round of 50,000
calls runs under a lie picked at random (method, `Drop` or Map's bytes; panic or re-entry; every 7th to 506th call), one
round in three honest. MEASURED, job gac4/20261126-144005-3206473 at b34d648bf (log ac3r/fuzz-b34d648bf/): everything
but the hostile crates IDENTICAL to 354e36e6d's output (`diff -r`), clippy --all-targets 0 on both sets, the 10 lie tests
40 of 40 again; fuzzing under AddressSanitizer, 3 seeds x 10M calls each:

| Set, seed | Status, time | Calls made / skipped | Lies told | AddressSanitizer reports, hangs |
|---|---|---|---|---|
| slice 11, 12, 13 | 0, 47 s; 0, 44 s; 0, 45 s | 9,069,597 / 930,403; 9,070,152 / 929,848; 9,069,126 / 930,874 | 10,813; 6,378; 10,084 | 0, 0 each |
| whole set 11, 12, 13 | 0, 123 s; 0, 121 s; 0, 123 s | 9,967,980 / 32,020; 9,968,126 / 31,874; 9,967,980 / 32,020 | 17,047; 9,508; 14,962 | 0, 0 each |

0 never-asked calls in every run. The slice leaves 13 to 22 Maps the fuzzer never unmapped; each keeps its context and
resource alive for the memory lent (14 to 23 implementation objects alive after every object is dropped), as the system
would; the whole set's 0.

This fuzzes every table the calling glue reaches through the serving glue (calls well formed by the calling glue). Left
of AC3: a generated hostile C caller over every table (raw pointers and counts of C's choosing), the 168 methods not
glued, the generated conformance suite (the driver is its start: it calls every glued method), the linter per rule, and
tests of the effects judgments.

## AC3, continued (2026-11-26, tip c285c1292; logs in wcontainers-scratch/graphics-api-crates/ac3v/)

Every bar below is MEASURED at c285c1292 (x86-64 job gac5/20261126-165529-1057658, log ac3v/tip-c285c1292/final.log)
unless it names another commit. His main (ac696ea19) was already in the branch (`git rev-list --count HEAD..FETCH_HEAD` 0).

- **Asked once, by value** (src/trust.rs `Model`, `Ledger`): every call the generator emits of a method of the other
  party is made through the model of the function being emitted, which names the value by where it came from (the
  method's parameter by its place in the metadata, the `Mapped` the implementation's Map returned, the implementation's
  object of the entry), never by its name in the text. Each entry of `OTHER_PARTY` now carries a limit per method
  (`Once`, `Never`, `Free`); ByteSink and ByteSource of the caller were added to the list (ForeignLent's read_to and
  write_from). The text scan stays as a cross-check: the calls of `VolatileBytes` it finds must equal the asks the models
  recorded plus the templates' own (lent.rs, declared in `TEMPLATE_ASKS` and tested against the template text).
  Whole set: 1,423 functions modeled, 0 failures; text 43 calls (2 template) equal to the models' 41. Controls (job
  gac5/20261126-1535, at 3ccf0fd5a, ac3v/): A, the length asked again through another name, through the model: the
  generator fails, ASKED TWICE 1 (slice) and 19 (whole set); B, the length's call emitted around the model, its text
  unchanged: the generator fails, NOT MODELED. The generated crates at 3ccf0fd5a were byte-identical to 6f40f3c9d's.
- **(1) The hostile C caller** (src/glue_c_caller.rs, `crates/direct3d-11/implementation/direct/c-caller`): C written
  from the tables calls every entry of every table and every export: `this` null, released, of another kind or no
  object; counts 0, small, at and past the glue's limit (then with one element's memory), all ones; every buffer
  malloc'd at exactly the size the count gives; random structures and interface ids; out-pointers null or garbage; the
  objects handed out kept per interface, released at random, all given back each round; a lie of the hostile
  implementation per round. 3 seeds x 10M calls x each set under AddressSanitizer: 6 of 6 status 0, 0 reports, 0
  implementation objects left, 0 refusing entries answering other than E_NOTIMPL, 0 failed QueryInterface leaving a
  pointer (whole set: 543 entries and exports, about 4.2M successes and 1.1M refusals per seed). Control: the serving
  glue's element limit removed: AddressSanitizer heap-buffer-overflow (READ of 527,320 bytes over an 8-byte region).
- **(2) The methods not glued**: a GUID by value is now glued (`GuidAbi`, 29 methods): GLUED 504 of 643. The 139 left are
  each refused by their form, with the reason in the report (NOT GLUED BY FORM): 39 by an entry that reads and writes
  nothing and answers E_NOTIMPL (no null slot for C to call), 100 by a null entry (a structure by value in the call, or
  an out-parameter an entry would leave unwritten): 39 arrays out, 16 structures holding a pointer, 14 counts passed by
  pointer, 11 bytes in, 9 PSTR and 5 PWSTR by value, 9 `void` returns of other forms, 7 void pointers, 6 arrays whose
  count is no parameter, the rest one or two each. The calling glue answers E_NOTIMPL for all 139.
  CORRECTED 2026-11-26 (the check of 49bc737b7): three statements of this item were false. The calling glue answered
  E_NOTIMPL only where the method's result is a `Result`; 44 methods returning a plain value had an `unimplemented!`
  body, so safe code calling them panicked. The 100 methods "refused by a null entry" were not refused: C calling one
  jumps to address 0. RSSetViewports, RSSetScissorRects and DiscardView1 take const arrays with a count, not structures by
  value. The report line and this item were written by emit.rs from a list, not from what glue_call.rs wrote. Repaired
  below (AC3, repaired after the check of 49bc737b7).
- **(3) The conformance suite** (`crates/<api>/conformance/suite.rs`, from the driver): generic over the top trait, it
  makes an object of every kind it can, calls every method and export, and checks each answer (a failure negative, an
  object equal to its clone); run by the recorder and the hostile implementation through `tests!` (conformance_run.rs).
  It found the recorder panicking on 87 methods returning a structure or a list; the recorder now makes those (zero bytes
  decoded, a default, empty lists). Results: Direct3D 11 65 kinds, 843 of 847 calls made, 0 panics; DXGI 16 kinds,
  211 of 211; d3dcommon 0 of 4 (its kinds are made only by Direct3D 11's methods); 10 of 10 runs status 0. Not yet run
  by the direct crates (through both glues): the calling glue still panics for a method not glued that returns a plain
  value.
- **(4) The effects judgments, tested** (harness/hostile/effects.rs): for each of the 23 groups, every method of the
  group driven through both glues after a buffer was mapped, then: no call panicked back; no method a never-called row
  names reached the implementation; a method a row answers reached it only with the answer's arguments; the memory lent
  intact unless the group's own Unmap ended it, then reaching nothing; the buffer's description unchanged. Slice and
  whole set, default and AddressSanitizer: 4 of 4 status 0, 23 groups each, 0 reports. Control: the calling glue planted
  to pass SetMultithreadProtected through: the test fails ("reached ID3D11Multithread::SetMultithreadProtected with other
  than true", 3).
- **(5) Linter** (whole set with its glue, per rule, b09f41a23 then c285c1292): magic_literal 8,612 then 6,916 (the
  fuzzers picked from a table, the slices' length and the interface filters named, the never-asked traits named);
  public_outside_interface 6,259 then 5,392 (src/visibility.rs: an item of a direct crate no other crate names becomes
  `pub(crate)`, 366 narrowed); conformance_untested_method 643 (the suite's calls are inside closures given to
  `attempt`; not yet worked); implementation_folder 288; conformance_not_run 223. The rest of the causes, read from the
  findings: magic_literal is the byte forms' offsets and sizes (data.rs 2,061, serve.rs 1,611, call.rs 560: `get_u32(bytes,
  16)`, `[0_u8; 24]`) and the recorded call texts of the recorder and hostile crates; the fix that removes the first is
  a `#[repr(C)]` mirror of each record with `offset_of!` and `size_of`, not yet written. public_outside_interface is the
  direct crates' tables, entries and helpers that other direct crates name, and data.rs counted again in each crate that
  includes it.
- Kept from before, at c285c1292: the trait layer and both glue sets written twice IDENTICAL; check, clippy and clippy
  --all-targets 0; the whole set's 47 hostile tests and probes, default and AddressSanitizer, 47 of 47; slice harness 75 of
  75; the hostile set's lie tests 44 of 44; its fuzzing 3 seeds x 10M per set under AddressSanitizer 6 of 6, 0 reports;
  the once-check's negative control and planted defect fail as before.
- **Costs** (job gac5/20261126-160631, b09f41a23 against the spike's own binary, one after the other on core 92, then 93;
  load 13.4, 8.4, 8.0, 6.0), ns, serving glue's added / pass-through:

| Operation | Ours (core 92) | Spike (core 92) | Within a tenth |
|---|---|---|---|
| Draw | 20.9 / 41.7 | 23.8 / 38.1 | added 12% faster; pass-through 9.4% slower: within |
| AddRef + Release | 24.8 / 37.4 | 24.7 / 37.5 | both within |
| QueryInterface + Release | 68.1 / 81.0 | 80.9 / 93.8 | both 14 to 16% faster |
| GetDevice + Release | 53.4 / 69.3 | 60.2 / 73.2 | added 11% faster; pass-through within |
| Map + Unmap | 269.9 / 453.4 | 215.0 / 456.5 | pass-through within; added 26% slower (the shadow copy and its write-back) |
| CreateBuffer + Release | 245.0 / 318.7 | 336.9 / 397.8 | both 20 to 27% faster |

Left of AC3: the conformance run through both glues (the calling glue's not-glued plain returns), the 100 methods
refused by a null entry (glue for arrays out and counts by pointer), the byte forms' mirrors for magic_literal, the
direct crates' cross-crate surface for public_outside_interface (a layout question when no narrowing is left), and
conformance_untested_method.

## AC3, repaired after the check of 49bc737b7 (2026-11-26; logs in wcontainers-scratch/graphics-api-crates/ac3w/)

His main (ac696ea19) was already in the branch: `git fetch` of his checkout's main, `git rev-list --count HEAD..FETCH_HEAD`
0 (MEASURED). Every bar below is MEASURED at de137e0e1 (pushed), x86-64 job gac6/20261126-191343-3657339, log
ac3w/tip-de137e0e1/final.log, reports and the whole set's linter output beside it.

- **No null entry, no panicking body.** A method no form of the glue carries gets an entry (src/glue.rs `refusal`) with
  C's types by calling convention only (a pointer, an interface pointer, a GUID by value, a value; a structure by value
  only when it is all integers and 1, 2, 4 or 8 bytes, which both x64 conventions pass as one integer; a PSTR or PWSTR as
  a pointer; a callback as an address). It reads nothing, calls nothing, writes COM's null through each out-pointer to one
  object or pointer and zeros through each value out of a fixed size (nothing through arrays and bytes: no count of them
  is trusted), and answers E_NOTIMPL, or for a method with no result nothing. A parameter whose convention it does not
  know fails the generator: no null entry can be written. The calling glue's refused methods answer E_NOTIMPL, no result,
  no object, or a value that holds nothing (zero bytes decoded for a structure); a type of which none can be written fails
  the generator, and the recorder's two `unimplemented!` fallbacks are gone the same way. The `Absent` type is removed.
- **The check** (src/complete.rs, run on every set written): every file of every direct and recorder crate is read; a
  table field `None`, an `Absent` field, or `unimplemented!`, `todo!`, `panic!`, `unreachable!` fails the generator; 3 unit
  tests. Result: "COMPLETE: 31 files of the direct and recorder crates; null entries 0, panicking bodies 0". Controls (same
  job, plant4.sh): a generator copy writing `None` for the refused entries: status 1, "COMPLETE FAILED: 189 findings"; one
  writing `unimplemented!` for the refused calling bodies: status 1, 104 findings; one writing 1 instead of 0 through the
  refusals' value outs: generator status 0, the C caller's honest test status 101 (its new assertion).
- **The report is printed from what each glue wrote** (src/glue.rs `Outcome`, recorded when each entry's and each calling
  method's text is emitted): per method not glued, its reason, what the serving entry does and what the calling method
  answers. Whole set: "GLUED 575", "NOT GLUED 68", "NULL ENTRIES 0", "CALLING GLUE METHODS THAT DO NOT CALL THE SYSTEM 89"
  (refused by kinds, by form, or pinned). The 68 by entry: 28 answer E_NOTIMPL writing nothing, 11 no result writing
  nothing, 4 zero, 1 null; 24 write COM's null or zeros through their out-pointers (ac3w/tip-de137e0e1/report-direct3d-11-glue.txt).
- **Glued, of the forms that are plain to carry** (both glues, the C caller, the recorder and the hostile set): const arrays
  of structures with a count (RSSetViewports, RSSetScissorRects, DiscardView1, ClearView's rectangles: structures copied
  as C lays them out, passed in aligned words); fixed arrays by `CountConst` in and out (ClearRenderTargetView,
  ClearUnorderedAccessViewFloat and Uint, OMSetBlendState, ClearView, OMGetBlendState); bytes in with a count (the seven
  Create*Shader, SetPrivateData of the four interfaces, the video context's DecoderBeginFrame, DecoderBeginFrame1,
  DecryptionBlt, Configure- and QueryAuthenticatedChannel and the HDR metadata setters; copied once, as decided); arrays out with a
  count by value, of values and of objects (the 30 *Get{ConstantBuffers,Samplers,ShaderResources,UnorderedAccessViews}
  and *GetConstantBuffers1, SOGetTargets, OMGetRenderTargets, OMGetRenderTargetsAndUnorderedAccessViews, IAGetVertexBuffers,
  VideoProcessorGetStreamPalette, ReclaimResources, ReclaimResources1, CreateSurface); arrays of values out counted by
  pointer when they are the method's one out (RSGetViewports, RSGetScissorRects, GetDisplayModeList, GetDisplayModeList1:
  the serving glue reads the room once, writes no more than it and the number written; the calling glue asks how many,
  then passes that much room, none past the glue's limit); a GUID out (4). GLUED 504 -> 575. Not glued, each with its
  reason in the report: objects out counted by pointer (the six *GetShader), bytes out counted by pointer (GetPrivateData
  of three interfaces, the info queues' messages and filters: 9), PSTR/PWSTR by value (14), structures holding a pointer
  (16 + 6 arrays), void pointers (7), objects out of several kinds (2), and 8 single forms.
- **A leak found and fixed** (MEASURED): at 6fc6df5a2 the whole set's C caller fuzzing ended with 1 and 5 implementation
  objects alive (seeds 11, 13): an array out's objects were served one by one while the implementation's extra objects
  (more than the room) were dropped after, and a `Drop` that panicked lost the references already served. The serving
  glue now drops every object no array out hands over before it serves any (de72bb484); seeds 11 and 13 then 0 alive.
  The fuzzing test now fails when an object outlives the run.
- **The hostile C caller over every entry** (643 entries and exports, 0 absent: the 100 formerly null entries are called,
  each refusing one with out-buffers of exactly the size it writes, checked to be null or zeros after the call). Honest run
  default and AddressSanitizer: status 0, refused 6,198 calls, refused_wrong 0. Fuzzing 3 seeds x 10M per set under
  AddressSanitizer: 6 of 6 status 0, 0 reports, implementation objects alive 0 (before 0) in each; whole set about 5.3M
  successes per seed. Control: the serving glue's element limit removed at 4 places: AddressSanitizer report, status 101.
- **The conformance suite through both glues** (`conformance_through_glues`, the suite run on `served(implementation)`:
  the calling glue over the serving glue's exports): Direct3D 11 65 kinds, 843 of 847 calls made, 0 panics; DXGI 16
  kinds, 211 of 211; on the recorder and the hostile implementation of the whole set and the slice's hostile one: 5 of 5
  runs status 0 by default and 5 of 5 under AddressSanitizer, 0 reports (d3dcommon has no exports, so no `served`: its
  kinds are made by Direct3D 11's methods). The runs on the implementations directly: 9 of 9 default, 9 of 9
  AddressSanitizer.
- **conformance_untested_method 643 -> 65** (whole set). Measured first (two experiments on a copy of the tip's output):
  moving every call of DXGI's suite out of its closure into a named function left DXGI's 197 findings at 197; writing the
  calls as `Trait::method(this, ..)` instead of `<<A as Top>::Kind as Trait>::method(this, ..)` took them to 27. So the
  qualified self type hid the calls, not the closures. The generator now writes every driven and suite call by the trait's
  path (de137e0e1). The 65 left are methods the suite cannot make an argument for (structures holding pointers, the
  methods not glued).
- Kept at de137e0e1: the three sets written twice IDENTICAL; check, clippy -D warnings and clippy --all-targets status 0
  on both glue sets; generator 17 tests (3 new); whole set's 47 hostile tests and probes, default and AddressSanitizer;
  slice harness 75 of 75; the lie tests both sets default and AddressSanitizer; the hostile set's fuzzing 3 seeds x 10M per
  set under AddressSanitizer 6 of 6 status 0, 0 reports, 0 hangs; the effects tests 4 of 4 (23 groups each) and their
  control (status 101); the once-check's negative control and planted defect fail as before.
- **Linter, whole set with its glue, per rule** (ac3w/tip-de137e0e1/linter-direct3d-11-glue.txt; the copies of
  volatile-bytes, byte-sink and byte-source counted apart, 56): 14,719 findings; magic_literal 7,869 (was 6,916: the 71
  methods glued and the refusals' sizes), public_outside_interface 5,486, implementation_folder 288, conformance_not_run
  227, literal_restates_constant 170, summary_not_one_line 139, summary_too_long 93, number_constant_without_link 86,
  conformance_untested_method 65, constant_defined_twice 63, trait_not_implemented 58, the rest below 33 each. Not done in
  this run: the `#[repr(C)]` mirror with `offset_of!` and `size_of` that removes the byte forms' offsets and sizes
  (data.rs, serve.rs, call.rs), the main cause of magic_literal.
- Marks (the generator's count): whole set 2,613 -> 3,032, slice 356 -> 475, COM 35 (the new glue and the refusals'
  writes, each one operation with its reason matched, 0 unmatched). Lines naming `unsafe` (MEASURED, tip.sh's count),
  c285c1292 -> de137e0e1: direct3d-11 direct 5,459 -> 6,656, DXGI direct 2,353 -> 2,534, d3dcommon direct 57 -> 63, COM
  direct 91 -> 90; 0 outside the direct crates. Costs were not measured again (no change on the measured paths).

Left of AC3: the linter's magic_literal by the repr(C) mirror; public_outside_interface (the direct crates' cross-crate
surface, a layout question once no narrowing is left); the 68 methods not glued (objects out counted by pointer, bytes
out counted by pointer, strings by value, structures holding pointers).

## AC3, repaired after the check of a197b550d: every case reached, counted at run time (2026-11-26)

The check did not hold on "the hostile C caller calls all 643 entries": "absent 0" counted the cases written; under
fuzzing 5 cases were never reached (ID3DBlob's two, ID3DDestructionNotifier's two, ID3D11Device5::CreateFence) and no test
failed. Every bar below is MEASURED at a0a9206cb (pushed), x86-64 job gac7/20261126-2144xx, log
wcontainers-scratch/graphics-api-crates/ac3x/final-a0a9206cb.log, unless it names another run.

- **Reach counted at run time** (src/glue_c_caller.rs, harness/c-caller/c_caller.rs): each case counts its calls made with
  `this` the object whose table it is in, each export its calls; the counts come back to Rust (`Counted::reached`). The
  honest test and the fuzzing test fail naming every case or export never reached, fail if a case listed unreachable is
  reached, and fail unless the cases never reached are exactly the listed ones. The "absent" counter is gone.
- **Sweeps**: each run begins, per thread, by sweeps until two in a row hold no new interface: every held object is asked
  for every interface by QueryInterface; each export and case that takes an interface id is called once per interface not
  yet held; every case is called on an object held as its interface (one that makes objects up to 48 times until it hands
  one out). Structures in are also passed as words of small values, which a description's checks let through.
- **What the caller can hold, worked out by the generator** (`reach`): from the exports, the kinds each glued entry hands out
  (objects out, the API's kinds for an interface by id, the bound kind for a bound object) and every interface each kind
  answers (its chain and its faces), to a fixed point. The interfaces of the cases left must equal src/api.rs
  `UNREACHABLE_IN_WHOLE` / `UNREACHABLE_IN_SLICE`, each with its reason, or the generator fails.
- **The destruction notifier made reachable**: Direct3D 11's buffers and 1D, 2D and 3D textures answer
  ID3DDestructionNotifier by QueryInterface (a face, src/api.rs). Which Direct3D 11 objects answer it on Windows is
  INFERRED from Microsoft's description of the interface and not yet seen there (AC9). A program-visible change: our
  resources now answer that id. CreateFence was reachable; the sweeps reach it.
- **Unreachable, by name** (whole set, 2): ID3DBlob::GetBufferPointer and GetBufferSize: a program gets a blob from the shader
  compiler (d3dcompiler_47.dll) or Direct3D 12's serializers, other APIs left out; no method or export of Direct3D 11, DXGI
  or d3dcommon hands one out and no object of theirs answers it. Slice (7): the blob's two, the notifier's two (the
  spike's faces), IDXGIAdapter's three (taken only into D3D11CreateDevice).

| Bar at a0a9206cb | Result |
|---|---|
| C caller honest, whole set, default and ASan | status 0, 0; "C CALLER REACHED: cases 633 of 635, exports 8 of 8; never reached 2 = unreachable listed 2" |
| C caller honest, slice, default and ASan | status 0, 0; cases 185 of 192, exports 2 of 2, never reached 7 = listed 7 |
| C caller fuzzing 3 seeds (11, 12, 13) x 10M x set, ASan | 6 of 6 status 0, 0 reports, implementation objects alive 0; every run 633 of 635 (slice 185 of 192) |
| Control a: CreateFence's case calls nothing | honest status 101 and fuzz 2M status 101, "NEVER REACHED 1: ID3D11Device5::CreateFence" |
| Control b: the blob's line removed from src/api.rs | generator status 1, "C CALLER REACH: ... are {"ID3DBlob"}; src/api.rs lists {}" |
| Control c: the sweeps removed | honest status 101, cases 424 of 635, NEVER REACHED 209 |

- **A defect the sweeps found, fixed** (46cc80ed6): at ebf0983e9 the whole set's C caller fuzzing seed 13 aborted (status
  134, "thread caused non-unwinding panic", job gac7c, gdb: `Vec::truncate` in `device_context_so_get_targets` dropping the
  implementation's extra objects, two of whose `Drop`s panicked under a lie: a panic during cleanup aborts). The serving
  glue now drops each object an array out does not hand over on its own, caught. Seeds 13 and 14 then status 0, 0 reports.

**The rest of AC3 in this run:**
- **repr(C) mirror** (src/glue.rs `mirror_type`): each record the byte forms carry has a `#[repr(C)]` mirror (packing as
  `packed(N)`, a union as a `union`, a GUID as four 32-bit words), and every offset and size is `offset_of!` / `size_of` of
  it. The mirror-check build (MIRROR_CHECK set, never the kept output) writes a test per direct crate comparing every
  mirror offset and size with the generator's own numbers, which check-layout.sh compares with MinGW's headers: whole set
  886 assertions (Direct3D 11 684, DXGI 202), slice 163, both status 0; control (fields written in reverse order) status
  101, "left: 28, right: 0". No record of the set has a packing (0 `packed(` in the output), so packing is not exercised.
  magic_literal (whole set) 7,869 -> 3,730.
- **Text in glued** (11 methods: CreateClassInstance, GetClassInstance, OpenSharedResourceByName, BeginEventInt,
  SetMarkerInt, BeginEvent, SetMarker, both info queues' AddMessage and AddApplicationMessage): the serving glue copies the
  text once up to its first zero unit and refuses one with none within 65,536 units (`read_text`, COM's direct crate, two
  marks); the calling glue passes a `&CStr` as it is and a `&[u16]` copied with a zero unit. GLUED 575 -> 586, NOT GLUED 68
  -> 57. Left, each with its reason in the report: 6 objects out counted by pointer (*GetShader), 7 bytes or filters out
  counted by pointer (GetPrivateData x2, the info queue's messages and filters), 3 text out whose room the metadata links to
  no parameter (GetInstanceName, GetTypeName, CheckCounter; the trait layer maps them as text in, which is wrong and is to
  be changed with them), 13 structures holding pointers, 7 void pointers (refused by kinds, by design), 1 object out of
  several kinds (CreateQuery), 1 array out beside other outs (GetResourceTiling), the rest single forms.
- **public_outside_interface narrowed** (src/visibility.rs): an item stays public only when another crate names it through
  the crate's path or a `use` of it (whole paths, so `Tables::<V>::RESOURCE1` keeps the constant), a field only with its
  structure, a method when any crate mentions it; every interface's table impl allows dead code. 5,486 -> 3,821 (whole
  set; job gac7b q5 before the run): Direct3D 11's direct abi.rs 1,129, serve.rs 391, call.rs 200; DXGI's abi.rs 620,
  serve.rs 167; the hostile and recorder crates' items (their tests' surface); COM's direct crate.
- **Linter, whole set** (8,925 findings, was 14,719): public_outside_interface 3,821, magic_literal 3,730,
  implementation_folder 300, conformance_not_run 227, literal_restates_constant 171, the rest below 133 each.
- Kept at a0a9206cb: the three sets written twice IDENTICAL; check, clippy and clippy --all-targets status 0; generator 17
  tests; whole set's 47 hostile tests and probes default and ASan; slice harness 75 of 75; the lie tests both sets default
  and ASan; hostile-set fuzzing 3 seeds x 10M per set under ASan 6 of 6 status 0, 0 reports, 0 hangs; conformance on and
  through both glues default and ASan, every run status 0 (Direct3D 11 65 kinds, 855 calls, 851 made, 0 panics); effects 4
  of 4, 23 groups; every earlier control fails as before (the refusal-write control rerun with the new pattern: honest
  status 101, job gac7m 21:5x).
- **Costs at low load** (job gac7m/20261126-2150xx, a0a9206cb, ours and the spike's binaries one after the other on core
  92, load 4.8 then 4.3; core 93 the same to 0.1 ns), ns, serving glue's added / pass-through:

| Operation | Ours | Spike | Within a tenth |
|---|---|---|---|
| Draw | 21.0 / 41.8 | 23.8 / 37.7 | added 12% faster; pass-through 10.9% slower |
| AddRef + Release | 24.8 / 37.4 | 24.7 / 37.4 | both within |
| QueryInterface + Release | 68.1 / 80.8 | 80.8 / 93.6 | both 14 to 16% faster |
| GetDevice + Release | 53.5 / 69.2 | 60.3 / 72.9 | added 11% faster; pass-through within |
| Map + Unmap | 271.5 / 456.9 | 215.2 / 456.3 | pass-through within; added 26% slower (the shadow copy and its write-back) |
| CreateBuffer + Release | 240.2 / 313.5 | 335.8 / 397.1 | both 21 to 28% faster |

  run-harness.sh had no measure step though its usage named one; added (a0a9206cb).

**The layout question for the orchestrator (one, for the owner):** may an API's `implementation/direct` crate export to
the direct crates of the APIs built on it, and to the test crates of its set, the surface they call (its C tables, its
serving entries and calling types, and COM's bookkeeping in `component-object-model/implementation/direct`), or must that
surface live in a crate of a kind the layout names (and which)? Smallest example (DXGI's table, which a Direct3D 11 buffer
answers IDXGIResource1 with):

```rust
// crates/directx-graphics-infrastructure/implementation/direct/abi.rs
#[repr(C)]
pub struct Resource1Table { pub unknown: UnknownTable, pub object_set_private_data: unsafe extern "system" fn(Raw, GuidAbi, u32, *const u8) -> i32, /* .. */ }
// crates/direct3d-11/implementation/direct/serve.rs
return Some(unsafe { Table::new(directx_graphics_infrastructure_direct::Tables::<V>::RESOURCE1) });
```

Turns on: public_outside_interface's 3,821 findings, all of this kind (no narrowing is left that keeps the set building).
Build around: the findings stay reported and counted.

Next (AC3): the 57 methods not glued (objects and bytes out counted by pointer first); then AC10 (OpenGL ES and EGL), which
waits on nothing for its trait layer.

## AC10, OpenGL ES and EGL: the trait layer and the direct glue (2026-11-27)

**GI7 can start from commit 9429dd43f** (pushed on `graphics-api-crates`): `crates/opengl-es` (trait `OpenGlEs`, and
`OnEgl<E>` that makes a context over an EGL context), `crates/egl` (trait `Egl`), each with `implementation/direct`,
and `crates/opengl-es/conformance`. His main (ac696ea19) was already in the branch (`git fetch` of his checkout, `git
rev-list --count HEAD..FETCH_HEAD` 0, MEASURED).

The generator's new front end (`tools/api-crate-generator/src/khronos/`, command `khronos`) reads Khronos's gl.xml
(OpenGL-Registry 6af574a1) and egl.xml (EGL-Registry 8e56e86e), Apache-2.0, and ANGLE's gl_angle_ext.xml (6df81ae1,
BSD-3-Clause), which declares glPolygonModeANGLE and glProvokingVertexANGLE (gl.xml does not); `fetch-registries.sh`
checks each sha256. The commands carried are those of NEEDED-FROM-API-CRATES.md A1 to A4 (src/khronos/sets.rs). New
tool dependency: roxmltree 0.20.0 (MIT or Apache-2.0), the XML reader; never in the product.

**Default deny, by the registry's own attributes.** Every parameter gets a kind from its C type and gl.xml's `len`
(`n`, `count*4`, `bufSize`, `1`) or an exception line of sets.rs, else the generator fails (it did, once, on
glGetUniformBlockIndex's `len="COMPSIZE()"` text, now mapped as a zero-ended text). Rows: number, bool, offset (i64
checked into isize), handle (GLsync and EGL's, as values of the glue's own types safe code cannot forge), slice in or
out with its count derived from the slice (a vector count must divide exactly), one value out (returned), zero-ended
text, texts with lengths, bytes. Exception lines (each READ in sets.rs with its reason): `Get*v` of a pname write
into 64 values of the glue's and copy out as many as the caller's slice holds, refusing the three variable lists
(COMPRESSED_TEXTURE_FORMATS, PROGRAM_BINARY_FORMATS, SHADER_BINARY_FORMATS); glClearBuffer*v read 4 of the glue's;
pixels in and out (`PixelUnpack`, `PixelPack`, `CompressedPixelUnpack`) are the caller's bytes only with no pixel
buffer bound and at least as long as the pixel store state makes the transfer (alignment, row length, skipped
rows, pixels and images, OpenGL ES 3.2 §8.4.4.1), or an offset only with one bound; a format and type pair the glue
does not know is refused; vertex attribute pointers and draw indices are offsets, refused with no buffer bound;
every draw is refused while an enabled vertex attribute has no buffer (deleting a bound buffer leaves the attribute
reading client memory at its offset); glMapBufferRange and glUnmapBuffer are offered only as `map_buffer_range_read`
(map for reading, copy, unmap: NEEDED A3); eglCreateContext always gets robust buffer access (FORCED: OpenGL ES leaves
an out-of-range read undefined otherwise); EGL attribute lists end at their first key EGL_NONE and a key with no
value is refused. Extension commands answer `None` unless the context names the extension and gives the address. A
refusal records the error the next `get_error` returns first (GL's INVALID_VALUE, INVALID_ENUM, INVALID_OPERATION,
CONTEXT_LOST; EGL's BAD_*). Not offered: eglCreateWindowSurface (the window loan, his question in
status-graphics-implementations.md; the needs file puts it last), eglTerminate (the display is shared),
eglGetProcAddress and eglGetCurrentContext (the glue's own).

**For GI7, the glow calls in trait terms** (READ, interface.rs): `create_*` are `gen_*(&mut [u32])` (or
`create_program`/`create_shader`); `delete_*` take a slice; `get_parameter_*` are `get_integerv`/`get_floatv`/
`get_booleanv`/`get_integer64v` into a slice; `get_parameter_string` is `get_string`; `supported_extensions` is
`get_integerv(NUM_EXTENSIONS)` and `get_stringi`; `get_*_info_log` write into `&mut [u8]` and return the length;
`get_*_status` are `get_shaderiv`/`get_programiv`/`get_synciv`; `buffer_data_size` is `buffer_data(target, size,
None, usage)`; `get_buffer_sub_data` is `map_buffer_range_read`; `query_counter`, `get_query_parameter_u64` and the
ten A2 calls carry their extension suffix (`query_counter_ext`, `clip_control_ext`, `enablei_oes`, ...); a uniform
location is the `i32` the GL gives; values are `constants::*` without the `GL_`/`EGL_` prefix.

MEASURED at 9429dd43f (x86-64 job gac-k, `.gack/run.sh`, log wcontainers-scratch/graphics-api-crates/ac10/tip-9429dd43f.log):

| Bar | Result |
|---|---|
| Generator: build (every warning shown), tests | status 0, 0 warnings; 17 tests pass |
| Written twice | IDENTICAL; and equal to the crates committed ("SAME AS WRITTEN") |
| Carried | EGL 15 methods + `load`, 176 values; OpenGL ES 154 methods + 1 composed, 1,094 values; every parameter mapped (0 unmapped) |
| `cargo check --all-targets`, the five packages; wasm32 check of the four library packages | 0; 0 |
| `cargo clippy --all-targets -- -D warnings` | 0 |
| The suite on `direct` over Mesa 26.2.4's EGL (nixpkgs, libglvnd, llvmpipe, `EGL_PLATFORM=surfaceless`) | 4 of 4 pass: draws_and_reads_back, refuses_what_would_reach_memory, robust_access_is_forced, every_method_is_called (8 rounds of every method with edge arguments) |
| The same under AddressSanitizer (24 `__asan_report` symbols in the binary) | 4 of 4 pass, 0 reports |
| Control: the pixel length check removed | status 101, "pixels one byte short", left 0 right 1281 |
| Control: the draw check removed | status 101, "a draw whose enabled attribute lost its buffer", left 0 right 1282 |
| Lines naming `unsafe` | egl 0, egl direct 95, opengl-es 0, opengl-es direct 792, conformance 0; marks 357 (39 + 318) |
| Linter, the two crates | 2,794: summary_without_full_stop 1,270 (the values' link lines), magic_literal 805, public_outside_interface 199 (egl direct's `Binding`, which the OpenGL ES glue uses: the layout question below), function_summary_not_third_person 191, name_unanswered 185 and summary_unanswered 35 (the model rule sets, no key on the machine), the rest below 25 each |

Not done in this run and left of AC10: the suite over ANGLE on Linux (no ANGLE build for Linux exists on the
machines; the suite runs on Mesa, which the needs file names for the GLES list); moving gpu-webgl onto the trait
(GI7's, and AC4's merge); the per-draw check's cost, not measured (two glGetVertexAttribiv per attribute per draw:
INFERRED a few microseconds; a cache per vertex array is the way down if it matters); a hostile caller of the C
side is not needed (no serving glue: these crates only call the library).

**Rerun at 1571b4566** (docs only changed in the output: each value's line ends in a full stop, each method's says
what it calls; job gac-k, log ac10/tip-1571b4566.log): every bar above the same (IDENTICAL, SAME AS WRITTEN, check,
wasm32 check, clippy, 4 of 4 tests default and AddressSanitizer, both controls status 101, unsafe lines and marks
unchanged); linter 2,794 -> 1,519 (summary_without_full_stop 1,270 -> 0, function_summary_not_third_person 191 -> 22;
summary_unanswered 35 -> 204 is the model rule set, which has no key on the machine). roxmltree 0.20.0: 1 line
naming `unsafe`, `#![forbid(unsafe_code)]` (MEASURED, same job).

## AC10 after the check of 1571b4566: every check of the glue removed in turn, the fuzzing, the per-draw cost (2026-11-27)

The check found two weak tests: the colour clear given one value passed `&[0.0]` (a promoted static, which
AddressSanitizer does not guard), and the fence tests could not tell the glue's refusal from Mesa's. Repaired as a
class: every hostile test now counts the refusals the implementation made itself (`OpenGlEsContext::refusals`,
`Library::refusals` for the calling thread, handed to the suite as `Counts`), and every buffer it gives is a heap
allocation of exactly the length named or a part of a longer one whose rest the call must not reach (a clear given
one channel followed by 0.75s must clear with 0.25 and zeros; a get into an empty part must leave the values after it;
a list of names followed by a value the library refuses). The fence test keeps a live fence numbered as the other
context's. Eleven tests (draws_and_reads_back, refuses_pixels_past_what_was_given, refuses_vertex_reads_without_a_buffer,
counts_are_the_slices, counts_reach_only_the_slices, rooms_keep_calls_inside, fences_are_the_contexts_own,
egl_handles_are_the_librarys_own, robust_access_is_forced, extensions_answer_only_when_named, every_method_is_called)
and two run only when asked (the fuzzing, the measurement).

Defects found by it and fixed in the generator: the end of a destroyed EGL handle was written twice (once for the
display parameter), so removing one left the other; a library answering a huge extension count kept the glue asking
for ever (now at most 4096, `MOST_EXTENSIONS`; the fuzzing's lying library answers up to 2^31).

`plant-khronos.py` (then in tools/api-crate-generator/, now kept with the evidence outside the repository) removes each check in turn (a per-site plant for every check a generated
method makes, a plant for each part of a shared helper) and runs the suite. MEASURED at 4ae8cb6e2 (x86-64 job gac-h,
log graphics-api-crates/ac10h/claim-4ae8cb6e2.log): **156 CAUGHT, 15 MISSED, 0 BROKEN, 202 LISTED.** The 15 not
caught, each with its reason:

| Plant | Why no test fails |
|---|---|
| extension-named, 10 methods (draw_buffers_indexed's 4, viewport_array's 2, clip_control, polygon_offset_clamp, the two timer queries' 3 less one) | Mesa names their extensions (MEASURED: GL_EXT_clip_control, GL_EXT_disjoint_timer_query, GL_OES_draw_buffers_indexed, GL_OES_viewport_array, GL_EXT_polygon_offset_clamp, GL_EXT_occlusion_query_boolean); the two ANGLE ones Mesa does not name are CAUGHT |
| extensions-bounded | Mesa answers a few hundred; shown by the fuzzing's lying library instead (a run without the bound does not end) |
| egl-config-of-this-display, egl-held-of-this-display | EGL gives one default display per library: no test holds two displays of one library |
| egl-handles-written, egl-handles-null | two checks of one fact (a slot past the count written is also null); the plant removing both is CAUGHT |

LISTED (202): the entry point missing (Mesa gives every one), an i64 not fitting isize (none on 64-bit), a count or a
text length past 2^31 (no test allocates it), the gate (a race), a library without
EGL_KHR_client_get_all_proc_addresses, and a destroyed handle that is not current (the check under the gate refuses
it; without it eglMakeCurrent refuses the destroyed handle and the glue refuses alike).

**Fuzzing (AC2's bar), MEASURED at 4ae8cb6e2, same log**: `tools/api-crate-generator/fuzz-khronos.sh`, the suite's
`fuzz` as a hostile caller (every OpenGL ES method on two contexts with live, deleted and the other context's
fences; every EGL method with this library's handles, another library's and destroyed ones; attribute lists with a
key and no value, no EGL_NONE, empty), under AddressSanitizer:

| Set | Seeds x calls | Reports | Refused by the glue itself (OpenGL ES, EGL) | Seconds each |
|---|---|---|---|---|
| hostile caller over Mesa 26.2.4 (llvmpipe) | 7919, 104729, 1299709 x 10M | 0, status 0 each | about 1.18M and 6.4k per run; the rest reached Mesa | 39 to 40 |
| hostile caller over the lying library | the same | 0, status 0 each | about 1.29M and 32k | 14 |

The lying library (`fakes/opengl-es/fake_egl.c`, generated from the classification and the template
templates/khronos/fake-egl.c) reads every byte and writes every value each command may (the registry's counts, the
guards' 64 and 16, the pixel transfer from its own pixel store state, the attribute lists to EGL_NONE, client vertex
memory for an enabled attribute with no buffer), asking AddressSanitizer for each region
(`__asan_region_is_poisoned`, found in every run); it lies where the registry leaves the answer to the library (random
values and handles, null texts and mappings, more configurations found than written, an extension count up to
2^31). Per run about 1.7M regions read and 24M written. Controls, same log: the clear's room removed, the liar run
ends at once (AddressSanitizer SEGV at 0x4, the empty slice's address); uniform4fv given one count more, "FAKE: a read
past what was given by glUniform4fv ..., 4112 bytes", status 134. Over Mesa the same plant is not seen (Mesa is not
instrumented): the lying library is what makes the fuzzing see reads past.

**The per-draw check's cost**, MEASURED same log (`draw_costs`, 200,000 draws of a triangle, one enabled attribute,
16 attributes, LP_NUM_THREADS=1, pinned to one core, rounds 1 to 4): 938 to 947 ns per draw with the check, 814 to 823
ns with the three checks removed: about 124 ns (15%) per draw on llvmpipe, whose draws are queued. INFERRED: the
check's 17 raw calls (MAX_VERTEX_ATTRIBS, then one or two glGetVertexAttribiv per attribute) cost about 7 ns each
inside Mesa (the 133 ns of a glGetVertexAttribiv through the trait is mostly the glue's current-context test). A cache
per vertex array would remove it; not done (no measurement says it matters).

Also at 4ae8cb6e2: generated twice IDENTICAL, SAME AS WRITTEN; check, wasm32 check, clippy `-D warnings` status 0; 13
of 13 tests default and AddressSanitizer; unsafe lines unchanged (egl direct 95, opengl-es direct 792, every other 0;
marks 357); linter 2,011 findings on the two crates (magic_literal 1,174 from the tests' literals,
summary_unanswered 210 and name_unanswered 203 the model rule sets with no key, public_outside_interface 204: the
two `refusals` and egl direct's `Binding`, the layout question).

## The destruction notifier, settled by Microsoft's page (2026-11-27)

READ, https://learn.microsoft.com/windows/win32/api/d3dcommon/nn-d3dcommon-id3ddestructionotifier: "To acquire an
instance of this interface, call QueryInterface on a Direct3D object with the IID of ID3DDestructionNotifier." The page
names no narrower set, so every Direct3D object answers it, not only buffers and textures (the earlier inference).
Followed: src/api.rs `every_kind` (every object kind of Direct3D 11 answers ID3DDestructionNotifier), read through
`Api::faces_of` by all seven places that read faces; the spike's slice keeps the spike's faces (`every_kind: &[]`).
A program-visible change: every Direct3D 11 object of ours now answers that id, as Windows' do by the page.
MEASURED at 3aa80a955 (x86-64 job gack7, `.gack/ac3/verify.sh`, log ac3x/verify-3aa80a955.log): the three sets written
twice IDENTICAL, check and clippy (and --all-targets) status 0; the whole set's 47 hostile tests and 30 probes default
and ASan status 0 (28 held, 15 and 16 through by rule, as before); slice harness 75 of 75; the hostile set's lie tests
44 of 44 (both sets, default and ASan); C caller honest (default, ASan) and one fuzzing seed of 10M under ASan, each set
status 0, 0 reports, 0 objects left: whole set "cases 633 of 635, exports 8 of 8; never reached 2 = unreachable listed 2
(ID3DBlob's two)", slice 185 of 192 as before; conformance on and through both glues status 0, 0 ASan reports, Direct3D
11 65 kinds, 945 calls (855 before: the notifier's two methods on 45 more kinds), 941 made, 0 panics.

## AC11, started: the C-header front end and the bridge's census (2026-11-27)

`src/cheader.rs`, command `c-header`: reads the C the bridge is written in (functions, structures, enumerations,
defines) and gives every parameter and return of every function one row of the Mesa compiler's mapping rule, or lists
it unmapped. Input: crates/nir/bridge/bridge.h and flat.h as graphics-implementations has them at d19c23829 (where GI8
part B builds). MEASURED at 1571b4566 (job gac-k, ac10/tip-1571b4566.log): 47 functions (bridge.h's 45 and flat.h's
wc_nir_flatten, wc_flat_free), 20 structures, 25 enumerations, 12 defines; UNMAPPED 0. Rows (census in
ac11/census.log): shader changed 24, read 11, made 4 (owned, freed by wc_nir_free on drop), given back 1, shaders made
into an array 1; numbers 40; declared values 2 (the returned wc_bind_result read as a number and checked: the open
SECURITY finding); the bridge's memory copied out whole then given back 5 (+5 frees inside); plain data in by value,
by slice and by fixed array 4, out with a capacity 1; text in 1, texts by stage 1; words in 1, out 1; the compiler's
options 1 (to AC8's Gallium trait, as NEEDED B1 says).
Left of AC11: the trait (`crates/mesa-compiler/interface.rs`, the shader type owning one `nir_shader`) and its direct
crate written from these rows; the bridge's build moved into the direct crate (or linked from nir's); the suite on Mesa.

Not reached in this run: AC8's Gallium trait (after AC11, by NEEDED's order) and the 57 Direct3D 11 methods not glued
(item 2 of the orchestrator's order); neither waits on another track.

## AC11, the trait layer and the direct glue (2026-11-27)

`api-crate-generator mesa-compiler <flat.h> <bridge.h> <out>` (src/mesacompiler.rs, templates/mesa-compiler/) writes
`crates/mesa-compiler` (trait `MesaCompiler`, `type Shader`, owned plain data for every structure, constants.rs with
the defines and every enumeration's values) and `crates/mesa-compiler/implementation/direct` (`Bridge`, `Shader`, the
glue). Input: bridge.h and flat.h copied from graphics-implementations d19c23829 into
tools/api-crate-generator/inputs/mesa-compiler/ (our own C; the copy pins a rerun). The trait follows NEEDED B1 and B2:
38 methods (47 functions: wc_init called once by `new`, wc_nir_free the shader's drop, the five frees inside the copies,
wc_finish never, wc_compiler_options to AC8's Gallium trait); every enumeration the bridge writes is a `u32` the caller
converts by a checked `TryFrom` (the returned wc_bind_result too: `to_common_form` gives `Err(code)` for any code but
0, which closes the open SECURITY finding of a `repr(C)` enum filled by C); C's `bool` is read as a byte `!= 0`; a
declared value passed in is refused past its enumeration (`spirv_to_nir`'s stage, 3 values); every structure the
bridge fills is zeroed by the glue, copied out whole (arrays, texts, the flat form, the GLSL program's names and log),
its shaders taken (set to null) and given back once by its free (READ bridge.c 1565 to 1583, flat.c 1454, glsl.cpp 609:
each takes a zeroed structure as nothing). `clone` is `cloned` (Clone's own method name). `Shader` is not `Send` (no
bridge fact is relied on for that; NEEDED B1 leaves it to this crate).

MEASURED at 051b56c5f (x86-64 job gac-h, log graphics-api-crates/ac11/claim-051b56c5f.log): generator build with
every warning shown: none; its 17 tests pass; written twice IDENTICAL; SAME AS WRITTEN; `cargo check --all-targets` and
`cargo clippy --all-targets -- -D warnings` of both packages status 0; lines naming `unsafe`: interface 0, constants 0,
direct 96 (48 marks: 43 calls and frees, `wc_init`, the drop, the two copies, the `extern` block); linter on
crates/mesa-compiler 506 findings (number_constant_without_link 209 for constants.rs's values, summary_unanswered 79 and
name_unanswered 47 the model rule sets with no key, magic_literal 67, public_outside_interface 8, the rest below 20).

**Where the bridge's C build lives: PROPOSED to graphics-implementations** (their answer goes in their status file).
The bridge (crates/nir/bridge: bridge.c, bridge.h, bridge_private.h, flat.c, flat.h, glsl.cpp, spirv.c) and the part of
crates/nir/build.rs that compiles it and links Mesa's compiler move into `crates/mesa-compiler/implementation/direct/`
(its own build.rs), the outside API's C beside the only crate that calls it; crates/nir then depends on
`wcontainers-mesa-compiler` for the trait and on `wcontainers-mesa-compiler-direct` for the Mesa route, and keeps no C
and no `unsafe` for the bridge (its 97 lines naming `unsafe` on this branch, 115 on graphics-layout, go: the 5 of
direct.rs and mesa.rs's bridge calls). Until then the direct crate declares the functions and links nothing itself: a
program linking crates/nir's built bridge resolves them, so GI8 part B can start on the trait now. The suite on Mesa
(AC11's runtime bar: the conformance calls, the hostile caller, the fuzzing under AddressSanitizer) runs once the
build is in the direct crate; it is not written yet.

## NEEDED "After GI7": the OpenGL ES list done in its order (2026-11-27)

His main (ac696ea19) is already inside the branch: `git fetch` of his checkout, then `git merge-base --is-ancestor
ac696ea19 HEAD` true, nothing to merge (MEASURED). Logs: wcontainers-scratch/graphics-api-crates/ac10/.

| Item | Taken from commit | Default-deny kind | Plant (removed or changed) | Test |
|---|---|---|---|---|
| 1. glStencilFuncSeparate, glStencilOpSeparate | ac4e18eb7 | every parameter a number (registry row) | face passed as FRONT_AND_BACK (each method), mask changed, two operations exchanged: 4 CAUGHT | stencil_faces_are_separate (both faces set apart and read back on a frame buffer with 8 stencil bits; neither refused by the glue) |
| 2. the eight extension values | ac4e18eb7 | values: the four extensions added to the set's list (gl.xml's numbers) | each value written as 0xfff0: 8 CAUGHT | extension_values_are_taken (each value taken without error where Mesa names the extension; all four named, MEASURED) |
| 2. UNMASKED_RENDERER_WEBGL 0x9246 | ac4e18eb7 | a value carried by name (new `values` lines of sets.rs, each with its reason; an undeclared name fails the generator) | LISTED: no native context answers it | none native (the browser's) |
| 3. the implementation on WebGL 2 (web-sys) | 44f2a1e9c | crate `wcontainers-opengl-es-webgl`, `WebGl::new(context, off)`, safe, no `unsafe` line | none: the browser checks every call; no test runs it (below) | wasm32 check and clippy only |
| 5. a context that owns its EGL objects | d932fd4e0 | `OpenGlEsContext::owning(egl, display, context, draw, read)`, destroyed at drop | destroy of the context removed, of the surface removed: 2 CAUGHT | owned::owning_destroys_at_drop |
| 7. EGL kept loaded for the process | d932fd4e0 | the first library of each folder kept (`KEPT`); later loads are libraries of their own | `keep` removed: CAUGHT | kept.rs (its own test program: libEGL still mapped after the last handle) |

Not done, each with its reason: 4, eglCreateWindowSurface (the window's shape is the question in their status, and the
window crate test-window is on graphics-layout, not on his main; Windows only, no desktop this run). 6, a cache of the
glue's per-draw and per-transfer reads: their measurement shows no visible cost on llvmpipe, and the check is a safety
check whose truth a cache would make depend on the glue tracking every change of state (a vertex array switched, a
bound buffer deleted); 124 ns a draw MEASURED before. (3a) the wait for query results between the browser's tasks needs
an import from the page (an `extern` block, `unsafe` under the workspace lints), not placed: it needs a home in an API
crate for the host's device imports. (3b) the extension objects are called by name through `js_sys::Reflect`, and
`get_stringi(EXTENSIONS, i)` answers WebGL's names, as asked. A browser run of the webgl crate needs a test harness
in a page (wasm-bindgen's test macros write `#[no_mangle]`, which the workspace forbids) and a headless browser.

MEASURED at d932fd4e0 (x86-64 job gac-k, log ac10/claim-d932fd4e0.log): generator build, its 17 tests; written twice
IDENTICAL; SAME AS WRITTEN; `cargo check --all-targets` 0 and the wasm32 check of the five libraries (webgl's included)
0; clippy `-D warnings` 0, and webgl's on wasm32 0; the suite 16 of 16 and kept 1 of 1, by default and under
AddressSanitizer; plants **171 CAUGHT, 15 MISSED, 0 BROKEN, 206 LISTED** (the 15 the ones of the table above,
unchanged); fuzzing 3 seeds x 10M over Mesa and 3 x 10M over the lying library, each status 0, no report; lines naming
`unsafe`: egl direct 95, opengl-es direct 802 (792 before: the two stencil methods' marks and the owning drop's
comments), webgl 0, every other 0; marks 361. Linter on the two crates: 2,197 findings (magic_literal 1,274,
summary_unanswered 227 and name_unanswered 226 the model rule sets with no key on the machine, public_outside_interface
216 the `refusals`, `owning` and egl direct's `Binding`: the layout question).

## AC11's runtime bar: the bridge moved into the direct crate; fuzzing not yet clean (2026-11-27)

The implementations track had not answered the proposal by the end of the list (newest graphics-implementations
7e53ee79e, READ): done as proposed. `crates/mesa-compiler/implementation/direct/bridge/` holds the bridge (bridge.c,
bridge.h, bridge_private.h, flat.c, flat.h, glsl.cpp, spirv.c, copied from graphics-implementations 7e53ee79e) and
`build.rs` builds it (from crates/nir/build.rs there, less what only nir hands its own code: the converter's version,
the reference renderers' files) when `WCONTAINERS_MESA` names Mesa's build, with the `standalone` feature linking Mesa's
compiler libraries. crates/nir is left as it is (the implementations track moves it onto the trait and drops its copy);
a program must not link both copies. The generator now reads the headers from there (inputs/mesa-compiler removed).
New: `crates/mesa-compiler/conformance` (the round trip, the refusals, a hostile caller of every method on every shader
of 11 it can make, a seeded fuzzer that also changes SPIR-V words, a probe of one call sequence alone) with three SPIR-V
programs written by glslang 16.4.0 from its GLSL.

New dependency (C, in the bridge, statically linked): **SPIRV-Tools 1.4.357.0** (Khronos, Apache-2.0, nixpkgs
`spirv-tools`), its validator run on every module before Mesa's reader, `WCONTAINERS_SPIRV_TOOLS` naming it. To vet.

Defects the hostile caller found, each fixed in the bridge (our C) and shown by a run before and after:
- to_spirv stopped the process on the OpenGL driver's form (Zink's assertion "unsupported intrinsic"): refused now
  (lowered IO, lowered loads), and written from a copy (its preparation turned the caller's shader into Zink's form,
  after which other steps stopped the process); a copy whose image or sampler location would be written past Zink's
  stack arrays is refused; Zink's `bindless_set_idx` was 0, every program's set (a third sampler written past an array
  of two): now none.
- textures_1d_as_2d validated before fixing the deref types (a SPIR-V program stopped the process).
- spirv_to_nir broke into the debugger on every refused module (`os_break`, SIGTRAP): `skip_os_break_in_debug_build`.
- spirv_to_nir read past its arrays on changed words (Mesa assumes valid SPIR-V): SPIRV-Tools' validator first, and
  the header checked by the bridge (Mesa's header refusals log through options it has not set: a null read).
- uniform_blocks_as_words unlinked block variables still reached by deref (a SPIR-V program, or a second call):
  refused for any shader reaching blocks by deref or by Vulkan's descriptors.
- nearest_integer_textures asked a texture type whether it is a shadow sampler (an assertion).
- point_size_also_at, point_square, geometry_squares, storage_pass_through: a generic slot past VAR31 (or near 2^32,
  which wrapped the old check) is refused; point_square takes only a vertex or evaluation program.
- fragcolor_to_buffers wrote locations past every table for a count past 8 draw buffers: refused.

MEASURED at a125704bb (x86-64 job gac-m, log ac11r/claim-a125704bb.log; Mesa fec8830e9 built by crates/nir/mesa/build
in 103 s): generator build, written twice IDENTICAL, the five generated files SAME AS WRITTEN; `cargo check
--all-targets` 0, also without Mesa 0; clippy `-D warnings` 0; the suite 5 of 5 by default and under AddressSanitizer
(the bridge's C instrumented: 29 `__asan_report` calls in its archive); every single call alone 0 of 2,376 ended the
process, every method then to_spirv (and twice then to_spirv) 0 of 3,168. **Fuzzing (10,000 calls a seed, under
AddressSanitizer, Mesa's assertions on): 3 of 12 seeds clean.** Left: Zink's writer asserts on a block whose
(set, binding) no variable has after the renumbering (`emit_vulkan_resource_index`, 8 seeds), reads a null storage
class of a block cast after a chain (1 seed, ASan SEGV), and Mesa's IO lowering asserts on locations a valid module
may declare (2 seeds). Guarding Zink's writer call by call did not converge in three rounds: brought to the
orchestrator (below). Lines naming `unsafe`: mesa-compiler 0, direct 96 (48 marks), conformance 0.

**For the orchestrator (a check that did not converge):** the trait's `to_spirv` (Zink's writer in its native Vulkan
mode) cannot be made safe for any shader a chain of the other methods leaves: Zink assumes the shapes its own driver
hands it. A ruling is asked between (a) the glue keeps per shader whether any changing method touched it since it
was made from SPIR-V, and `to_spirv` refuses a changed one (a generated flag; nir's route calls it on a shader it just
made), (b) `to_spirv` taken out of the trait until a validation of the form exists, (c) the steps nir's route takes
before it made one method. The IO lowering's assertions on valid modules' large locations need the bridge to check
every stage variable's location range before lowering (not done).

## AC11 under the orchestrator's ruling (c): shaders typed by their place, the bar held (2026-11-27)

The ruling: an order of calls the library does not take must be impossible to write. Done at d6e535461: the 38
free-standing methods became 14 on six shader types, each made only by the method before it in a chain our callers
take (READ crates/mesa-compiler/interface.rs): `SpirvShader` (spirv_read) -> `SpirvCommon` (spirv_to_common_form, the
common form's steps as one call) -> `spirv_common_to_spirv` or `spirv_common_flatten`, each taking it by value;
`Received` (glsl_to_nir; in the driver, what st/mesa hands create_*_state) -> `Prepared` (received_prepare, the driver's
creation steps as one call) -> `Variant` (prepared_variant, a draw's steps on a copy) -> `variant_flatten`; `Made` (the
programs the driver's steps make: pass-through and squares) -> made_variant. No method changes a shader in place; the
bridge's single steps are in bridge/steps.h, which Rust does not call. Six doctests show wrong orders do not compile
(Zink's writer on a read program, twice on one program, on a variant; creation steps on a SPIR-V program; a variant of
an unprepared stage; squares from a made program).

This run (fca6fad55): at d6e535461 two methods never made anything in 100,000 fuzzed calls (made_named_layer_location
0 of about 7,200 a seed; prepared_geometry_points_as_squares 0 of about 4,700): the GLSL route made only vertex,
fragment and compute stages, though the driver receives geometry and tessellation programs (READ graphics-implementations
92cfc5a76 crates/opengl/src/screen.rs:439 to 454). `enum wc_stage` now also has GEOMETRY 3, TESS_CONTROL 4,
TESS_EVALUATION 5 (the first three keep their numbers), glsl.cpp reports Mesa's own geometry and tessellation limits,
and the suite has a geometry program making points that names a layer and a control and evaluation pair.

MEASURED at 2613d8108 (pushed; x86-64 job gac-s/20261127-060920-3503591, log
wcontainers-scratch/graphics-api-crates/ac11t/claim-2613d8108.log; Mesa fec8830e9 with assertions on):
- generator build 0 warnings, 17 tests; written twice IDENTICAL; the five generated files SAME AS WRITTEN; UNMAPPED 0.
- `cargo check --all-targets` 0 (also without Mesa 0); clippy `-D warnings` 0; the suite 5 of 5 by default and under
  AddressSanitizer (29 `__asan_report` calls in the bridge's archive); doctests 7 of 7 (6 compile_fail, each for its code).
- every hostile case alone in its own process: PROBES 640, cases 10, calls 8,206, ENDED 0.
- **fuzzing, 12 seeds x 100,000 calls under AddressSanitizer: 12 of 12 status 0, no report, no assertion** (seeds 7919,
  104729, 1299709, 11, 12, 13, 21 to 26; 54 to 55 s each). Every method made what it makes in every seed, e.g. seed 7919:
  made_named_layer_location 139 of 5,627, prepared_geometry_points_as_squares 141 of 5,550, prepared_points_as_squares
  1,006 of 5,553.
- lines naming `unsafe`: mesa-compiler 0, conformance 0, direct 72; marks 36.
- linter on crates/mesa-compiler (job gac-s/20261127-061529..., log ac11t/lint-2613d8108.log; the linter built from
  reviewable-rust da55b9d7): 797 findings, number_constant_without_link 233 (constants.rs), magic_literal 202 (the suite's
  edge values and programs), name_unanswered 68 and summary_unanswered 66 (the model rule sets, no key on the machine),
  function_summary_not_third_person 52, summary_too_long 45, summary_not_one_line 29, public_outside_interface 28,
  summary_not_one_sentence 24, constant_defined_twice 23, the rest below 10 each.

Which Mesa driver takes each step in that position (READ Mesa 26.3.1 fec8830e9 on the build machine; ours are
graphics-implementations 92cfc5a76's crates/opengl and crates/nir):

| Method | Our caller | A Mesa driver taking the same step there |
|---|---|---|
| spirv_read (+ alphaToOne) | corpus run.rs:493 to 496 | every Vulkan driver: vk_spirv_to_nir (vulkan/runtime/vk_nir.c:246, 282), lavapipe lvp_pipeline.c:422; alphaToOne as nir_lower_alpha_to_one after reading (kosmickrisp msl_nir_lower_common.c:991) |
| spirv_shader_key | run.rs:567 | NIR serialised as the cache's key: vk_pipeline.c:703, vk_pipeline_cache.c:523 |
| spirv_to_common_form | run.rs:570, 671 | resources renumbered into the driver's own layout after reading: lavapipe lvp_lower_pipeline_layout (lvp_pipeline.c:588) |
| spirv_common_to_spirv | run.rs:672 (candidate A) | **none** (below) |
| spirv_common_flatten | run.rs:571, direct.rs:974 to 984 | out of SSA, then the back end's walk: Zink compile_module (zink_compiler.c:4087 to 4102) |
| glsl_to_nir | the suite (st/mesa's part) | st/mesa: st_link_glsl_to_nir (st_glsl_to_nir.cpp:438, 455), st_finalize_nir (732) |
| received_prepare | state.rs:1139 to 1180 | the driver's steps at create_*_state: d3d12_create_shader_impl (d3d12_compiler.cpp:1325), zink_shader_create (zink_compiler.c:5652) |
| prepared_variant | draw.rs:779 to 818 | a draw's variant from a copy of the created shader: d3d12 select_shader_variant (d3d12_compiler.cpp:1064, the clone at 1084, the key's steps to 1174) |
| prepared_points_as_squares | draw.rs:3426 to 3441 | d3d12's point sprite geometry program made for a draw of points (d3d12_compiler.cpp:666 to 679, d3d12_gs_variant.cpp:351) |
| prepared_geometry_points_as_squares | draw.rs:3514 to 3522 | d3d12_lower_point_sprite on the application's geometry program (d3d12_compiler.cpp:1087 to 1094) |
| made_key, made_named_layer_location, made_variant | state.rs:1186, 1195; draw.rs:3445, 3525 | d3d12's made geometry programs are shader selectors keyed and varied like the application's (d3d12_gs_variant.cpp:471, 525; select_shader_variant at d3d12_compiler.cpp:1530) |
| variant_flatten | draw.rs:840, 978, 1034, 1081 | the variant compiled by the back end: d3d12 compile_nir (d3d12_compiler.cpp:90, called at 1204) |

**For the orchestrator: spirv_common_to_spirv has no Mesa driver.** Zink's writer in its native Vulkan mode is reached
only through `ntv_shader_prepare` and `ntv_info.is_native_vulkan`, and nothing in Mesa 26.3.1 calls the one or sets
the other (MEASURED `grep -rn` over src: only nir_to_spirv.h:54, 77 and nir_to_spirv.c's own uses). Zink's own chain
(zink_shader_create, zink_shader_compile, compile_module: prune_io, nir_convert_from_ssa, nir_to_spirv with its screen's
ntv_info) needs a Zink screen, that is a Vulkan device. Our only caller is the corpus's candidate A (run.rs:672). Asked:
keep the method with that caller (its fuzzing is clean, above), or take it out of the trait (the corpus loses candidate
A). Until ruled it stays. spirv_to_common_form and spirv_common_flatten are our own route's steps; the table names the
Mesa steps nearest them.

**For the implementations track:** crates/nir on graphics-implementations 92cfc5a76 has dropped its copy of the bridge
(no crates/nir/bridge; it depends on wcontainers-mesa-compiler-direct) and has 0 lines naming `unsafe` in src (56 in its
corpus tests: lavapipe.rs 17, llvmpipe.rs 39; 115 in all on graphics-layout; MEASURED `git grep -c`). It calls the trait
of 051b56c5f (38 methods, `MesaCompiler + Clone`, wc_nir_* names); the typed trait of d6e535461 replaces it, so its
nir needs the move to the 14 methods (the walk of the suite, conformance/suite.rs, is the pattern).

## AC8, started: Gallium's trait planned with its objects typed from the start (2026-11-27)

Scope: the function pointers our OpenGL driver sets (READ graphics-implementations 92cfc5a76, crates/opengl/src: 11 of
pipe_screen, 84 of pipe_context, and u_transfer_helper's transfer_map, transfer_unmap and transfer_flush_region),
listed in tools/api-crate-generator/inputs/gallium/in-scope.txt. A pointer our driver leaves null is not offered.

`src/gallium.rs` (command `gallium-plan`) gives each pointer its roles over 21 kinds of object, each an associated type
of the trait to come: Screen, Context, Resource, Fence, the five states (Blend, DepthStencilAlpha, Rasterizer, Sampler,
VertexElements), one shader type per stage (VertexShader, FragmentShader, GeometryShader, TessControlShader,
TessEvaluationShader, ComputeShader; each made from mesa-compiler's `Received` of that stage, so a program made for
one stage cannot be bound at another and the NIR the driver gets is the type received_prepare takes), SamplerView,
StreamOutputTarget, Query, ActiveQuery, EndOnlyQuery and Mapping. Roles: makes (returned by value), gives back (taken
by value), binds (`Option<&K>` at slots), turns (begin_query takes a Query and gives an ActiveQuery; end_query the
reverse), reads (by reference), counts (fence_reference, the views' and resources' release: the last release ends the
object). Orders taken from Mesa's callers (READ Mesa 26.3.1): the cso context deletes no bound blend, depth-stencil,
rasterizer or vertex elements state (cso_context.c:137 to 169) but may delete a bound sampler (same place, "nothing to
do for samplers"), so the glue keeps a bound object alive until it is unbound; a timestamp query is only ended
(queryobj.c:269 to 277), hence EndOnlyQuery; DeleteQueries ends an active query first (queryobj.c:676 to 687) but the
context's teardown destroys one without (queryobj.c:1403 to 1417), so destroy_query takes an ActiveQuery too. Every
pointer names its first caller in Mesa (file:line), found by grep over st/mesa, main, the cso context, util and the DRI
front end (wcontainers-scratch/graphics-api-crates/ac8/callers.txt).

The C front end (src/cheader.rs) now reads what Gallium's headers are written in: structures and unions nested in
others (`union { ... } index` as the structure `pipe_draw_info.index`, one copy per declarator of `struct { ... } dst,
src`), bit-fields, unnamed parameters (`struct pipe_context *`), `static inline` bodies, and the conditionals (GCC,
little-endian and POSIX hold; C++, big-endian and Windows do not).

MEASURED at d07d2b122 (pushed; x86-64 job gac-s, log wcontainers-scratch/graphics-api-crates/ac8/plan-d07d2b122.log):
generator build with no warning, its 17 tests; the Mesa compiler's crates written twice IDENTICAL and SAME AS WRITTEN
(the front end's changes leave them as they were); census of the headers: pipe_context 151 function pointers,
pipe_screen 81 (232; the brief's 234 counted two typedefs), 128 parameter types; **plan status 0**: 98 pointers planned,
each once, each found in its structure (u_transfer_vtbl read from u_transfer_helper.h), every kind made and given back
by some pointer; **UNMAPPED 0**: every parameter and return by a row of the Gallium rule (number by value 90, the context
87, nothing 68, an object by reference or taken 31, plain data copied 21 + 1 exception, an object of the pointer's kind
21, an object made 16, a declared value checked 11, the library 11, plain data naming objects 9, a program (Received) 6,
and the rest below 4), five exception lines (two surfaces and a box Mesa passes as non-const but only reads; two of the
front end's own pointers, carried as numbers and never read). The plain structures the pointers read and the objects
they name are listed (e.g. pipe_framebuffer_state: cbufs.texture, zsbuf.texture, resolve; pipe_draw_info:
index.resource, a union with a user pointer).

Next in AC8: interface.rs written from the plan (the kinds as associated types, the plain structures as owned data with
each handle a reference of its kind, bit-fields as their declared type with the width checked), then the serving glue in
`gallium/implementation/direct` over bindgen's layouts (as crates/opengl's build.rs takes them), a hostile C caller of
the 98 pointers and the fuzzing. Open in the plan: pipe_draw_info's user index pointer and pipe_shader_state's
error_message (a string the driver allocates for Mesa) need their own rows; the driver must not report user index
buffers for the first to stay out.

## The orchestrator's rulings (1) to (5) of 2026-11-27, done (logs in wcontainers-scratch/graphics-api-crates/r14/)

His main ac696ea19 is inside the branch (`git fetch` of his checkout, `git rev-list --count HEAD..FETCH_HEAD` 0,
MEASURED): nothing to merge; no interface file of his is touched by any commit of this run.

1. **`spirv_common_to_spirv` is out of the trait** (ce6ec529a): wc_spirv_common_to_spirv and wc_nir_to_spirv out of the
   bridge (bridge.h, steps.h, spirv.c), Zink's writer and its include folders out of the build (build.rs no longer links
   libzink), `struct wc_words` and wc_words_free out (no caller left). The corpus's candidate A goes with it (the
   implementations track's run.rs:672 and its route tests in crates/nir/tests/route.rs call the old `into_spirv`).
2. **The guard `resource_indices_found` is removed** with the writer it guarded (spirv.c: 154 lines out), and
   `locations_fit` and `native_vulkan_form` with it.
3. **The stage is part of the type.** The trait now has `ReceivedVertex` ... `ReceivedTessEvaluation` and
   `PreparedVertex` ... `PreparedTessEvaluation` (one type each per `enum wc_stage` value); `glsl_to_nir` returns a
   `GlslProgram` with one field per stage, each of its stage's type; `received_<stage>_prepare` and
   `prepared_<stage>_variant` exist for every stage; the squares only where a stage draws them:
   `prepared_vertex_points_as_squares` and `prepared_tess_evaluation_points_as_squares` (bridge.c:2355 takes only those
   two) and `prepared_geometry_points_as_squares` (bridge.c:2493 takes only a geometry program). Written by the
   generator (src/mesacompiler.rs: `BY_STAGE`, `STAGES_TAKEN`; the glue's mark names the fact it rests on: wc_glsl_to_nir
   fills stages[s] with a shader of stage s, and wc_received_prepare keeps the stage of the shader it takes). Ten
   doctests now show the wrong orders do not compile, four of them the stages (a geometry stage through the vertex
   creation steps, a fragment program's squares, a vertex program rewritten as geometry squares, a tessellation
   control variant through the vertex method). The trait: 24 methods (was 14), 16 associated types.
4. **No test that tests nothing reports ok.** `fuzz_from_the_environment` and `probe_from_the_environment` (and
   OpenGL ES's fuzz and measure) take a default when the environment names none (the Mesa compiler: seed 1, 10,000
   calls, the probe "0,0"; OpenGL ES: seed 1, 20,000 calls, 1,000 draws), so the default suite runs each and fails it
   where it fails. The first tries, separate programs (0e473154c) and `#[ignore]`, are refused by the linter's
   `conformance_not_run` rule (a test in `tests!` must be a plain `#[test]`; an implementation names its conformance
   crate only from conformance_run.rs), so defaults it is. `every_method_is_called` and every fuzzing seed now assert
   that each of the trait's 24 methods made what it makes (`METHODS`); the hostile rounds went from 4 to 16 for it, and
   the evaluation program writes a point size so its squares are made.

MEASURED at 3d6d06865 (pushed; x86-64 job gac-s/20261127-075636-2737835, log r14/mc-claim-3d6d06865.log, Mesa fec8830e9
with its assertions on):

| Bar | Result |
|---|---|
| Generator: build, tests; written twice; equal to the tree | status 0, 17 pass; IDENTICAL; SAME AS WRITTEN (all five files); UNMAPPED 0 |
| check (also without Mesa), clippy `-D warnings` | 0, 0, 0 |
| The suite by default; under AddressSanitizer (26 `__asan_report` calls in the bridge's archive) | 5 of 5 (fuzz and probe with their defaults: `FUZZ seed 1 calls 10002`, `PROBE 0,0 ended`); 5 of 5 |
| Doctests | 11 of 11 (10 compile_fail, each for its code) |
| Every hostile case alone in a process | PROBES 640, cases 10, calls 7,460, ENDED 0 |
| **Fuzzing, 12 seeds x 100,000 calls under AddressSanitizer** | **12 of 12 status 0, no report, no assertion; every seed asserts every method made something (no `made 0` in any seed)**; e.g. seed 11: made_named_layer_location 134 of 6,448, prepared_tess_evaluation_points_as_squares 183 of 337, prepared_geometry_points_as_squares 135 of 333, prepared_compute_variant 787 of 1,614; 63 to 64 s each |
| Lines naming `unsafe` | mesa-compiler 0, conformance 0, direct 132 (72 before: the stage methods are one glue each, so 6 prepares, 6 variants and 3 squares where there were 1, 1 and 2); marks 66 |
| Linter on crates/mesa-compiler | 977 (797 at 2613d8108): number_constant_without_link 235, magic_literal 213, name_unanswered 97 and summary_unanswered 72 (the model rule sets, no key on the machine), summary_too_long 76, public_outside_interface 68 and function_summary_not_third_person 68 (the stage methods' copies), conformance_not_run 2, conformance_untested_method 1 (`new`), the rest below 50 |

5. **The browser's turn lives in the WebGL implementation** (3d6d06865). crates/opengl-es/implementation/webgl:
   `get_query_objectuiv` and `get_query_objectui64v_ext` asked for QUERY_RESULT wait, as OpenGL ES does, until
   QUERY_RESULT_AVAILABLE: each turn suspends the WebAssembly stack on a promise a message posted to the page itself
   settles (`Promise.resolve` imported through wasm-bindgen's `suspending`, that is `WebAssembly.Suspending`; a
   MessageChannel message is a task of its own, which a nested zero timer is not). `client_wait_sync` waits the same
   way up to its timeout (WebGL signals fences only between tasks too). No method was added to any trait; the crate
   has no `unsafe` line; one `#[expect(deprecated)]` on the module (wasm-bindgen marks every suspending import
   deprecated while it calls JSPI experimental). New web-sys features MessageChannel, MessageEvent, MessagePort (the
   same crate, already a dependency). The caller must enter through `WebAssembly.promising`, as the gpu suite's page
   does.
   **Cost, MEASURED** (headless Chromium 155.0.8059.39 on SwiftShader, x86-64, 200 queries, r14/webgl-suite.txt): a draw
   read back 0.253 ms; the same draw in an occlusion query whose result is read at once 1.575 ms, every result right
   (200 of 200 passed), about 111 turns a query (each turn about 12 us; SwiftShader answers the query after about 1.3
   ms). **A host without JSPI** cannot even instantiate the module (the import is wrapped in `WebAssembly.Suspending`);
   standing in for it (`WebAssembly.Suspending = inner => inner`, as the page's `nojspi=1` does) the wait sees no turn
   taken and stops at once: the result reads as WebGL answers within the task, the query unavailable, 0 (MEASURED: 200
   queries, 0 passed, 0.015 ms each; `query_results_wait` FAILS there, as it must: that host cannot give the answer).
   **The OpenGL ES suite without EGL**: every test that needs only OpenGL ES has a form `*_on(&G, Refusals<G>)` taking
   a context made by any means (`Refusals` is `None` for an implementation whose checks another makes: the browser);
   `ON_ANY_CONTEXT` names the 12 and `run_on_any_context` runs one by name; a new test `query_results_wait` (two
   occlusion queries read at once, one passing samples and one not) runs in both forms. The EGL forms call the `_on`
   forms, so both run the same code. The page: crates/opengl-es/implementation/webgl/examples/browser.rs (wasm32,
   `forbid`), browser/suite.html, browser/suite.mjs (playwright-core 1.55.0 and wasm-bindgen-cli 0.2.130, tools on the
   machine under the job's build folder, never in the lock).
   Four WebGL differences the browser run found, fixed in the WebGL implementation: the variable-length lists
   (COMPRESSED_TEXTURE_FORMATS and the two binary format lists) refused as the trait refuses them; a vertex attribute
   pointer refused with no array buffer bound (WebGL takes offset 0); a clear given fewer than four channels padded
   with zeros (WebGL refuses it); and in the suite, skipped unpack pixels given rows long enough (WebGL refuses a skip
   past a row's end, OpenGL ES reads on) and extension names matched by WebGL's own names.

MEASURED at 3d6d06865 (x86-64 job gac-k/20261127-075642-2738543, log r14/es-claim-3d6d06865.log):

| Bar | Result |
|---|---|
| Generator; written twice; equal to the tree | 17 pass; IDENTICAL; SAME AS WRITTEN |
| check (Linux, wasm32), clippy `-D warnings` (Linux, wasm32, the page included) | 0, 0, 0, 0, 0 |
| The suite on direct over Mesa 26.2.4's EGL (llvmpipe); under AddressSanitizer | 17 of 17 and kept 1 of 1 (fuzz with its default 20,000 calls, measure with 1,000 draws, query_results_wait new); the same, status 0 |
| **The suite on WebGL 2 in headless Chromium, through the WebGL implementation** | **12 passed, 0 failed of 12** (every test of `ON_ANY_CONTEXT`, query_results_wait among them) |
| Lines naming `unsafe` | egl 0, egl direct 95, opengl-es 0, opengl-es direct 802, webgl 0, conformance 0; marks 361 (unchanged) |

For the implementations track: their gpu suite's occlusion test should now pass on the page with this crate as it is
at 3d6d06865 (not run by this track: their page and suite are on their branch). The Mesa compiler's trait changed
shape: nir's calls move to the stage methods (`received_<stage>_prepare`, `prepared_<stage>_variant`, the three square
methods) and `GlslProgram`'s six fields; candidate A and nir's route tests through `into_spirv` go.

## AC8, the trait layer written (2026-11-27, cc210998a; log wcontainers-scratch/graphics-api-crates/r14/gallium/)

`api-crate-generator gallium <in-scope> <headers...> <out>` (src/gallium_interface.rs) writes `crates/gallium/interface.rs`
from the plan (src/gallium.rs, checked first: it fails where the plan does) and Mesa 26.3.1's headers:
- `trait Gallium` (the screen, the library): `type Compiler: wcontainers_mesa_compiler::MesaCompiler` and one associated
  type per kind (20: Context bound `GalliumContext<Screen = Self>`, Fence `Clone`, Resource, the five states, the six
  shader kinds, SamplerView, StreamOutputTarget, Query, ActiveQuery, EndOnlyQuery, Mapping), and the screen's 10
  pointers; `trait GalliumContext` (`type Screen: Gallium<Context = Self>`) with the context's and the transfer helper's
  (`helper_transfer_map` ...). 100 methods for the 98 planned pointers: a pointer taking several kinds is one method
  per kind (create_query and `create_query_end_only_query`, destroy_query for Query, EndOnlyQuery and ActiveQuery,
  get_query_result and render_condition for both query kinds); the three counts (fence_reference, resource_release,
  sampler_view_release) are no methods (the glue's clone and drop).
- **Stages as types**: `create_vs_state(program: <Compiler>::ReceivedVertex, ...)` ... `create_compute_state(program:
  ReceivedCompute, ...)`, each returning its own shader kind, each bound only by its own `bind_*` (ruling 3's types reach
  the driver interface).
- **Kinds as associated types, each handle a reference of its kind**: objects made are returned (`Option<K>`), given back
  by value, read by `&K`, bound as `Option<&K>`, slots as `&[Option<&K>]`; begin_query turns a Query into an
  ActiveQuery and end_query back.
- **Plain structures as owned data** (43 structures, from p_state.h): numbers as their types, bit-fields as their declared
  type (the glue refuses a value past the width), enumerations as `u32` (checked by the glue), nested structures and
  fixed arrays (also of arrays: `ucp[PIPE_MAX_CLIP_PLANES][4]`), pipe_color_union as its four words, each handle a field
  `Option<&'a K>` with the structure generic over the kinds it names (`FramebufferState<'a, Resource>`,
  `DrawIndirectInfo<'a, Resource, StreamOutputTarget>`). 22 fields not carried, each with its reason in
  `FIELDS_LEFT_OUT` (counts, back pointers, client memory as index, vertex or constant buffers, OpenCL's grid inputs,
  the shader state's IR fields: the program is the method's received program). Six parameters Mesa passes as NULL
  are `Option` (`NULLABLE`, each with its caller); a list's count is its slice's length, kept only where the list may be
  NULL (None unbinds that many slots).
- Mapping: `buffer_map`/`texture_map`/`helper_transfer_map` return `Mapped { mapping, bytes, stride, layer_stride }`
  (a copy the glue lends Mesa); the unmaps and flushes take the mapping and the bytes Mesa wrote.

MEASURED at cc210998a (x86-64 job gac-s): generator build status 0; `GALLIUM INTERFACE: 100 methods, 43 structures, 21
kinds; left out 22 fields`; written twice IDENTICAL; SAME AS WRITTEN (interface.rs, Cargo.toml); `cargo check` and
`cargo clippy -- -D warnings` of wcontainers-gallium status 0 under the workspace lints (`forbid`); lines naming `unsafe`
0; linter on crates/gallium 244 (summary_unanswered 164 and name_unanswered 29, the model rule sets with no key on the
machine; magic_literal 22, the array lengths; verb_not_first 12; conformance_missing 1: no suite yet; the rest below 6).

Open in the trait (INFERRED, to settle with the serving glue): C unions held by value inside the structures
(pipe_sampler_view's `u`, pipe_image_view's `u`) are written as structures of all their members, the glue filling the
one the resource's target selects; the parameters still named `argN` are C's unnamed ones. Left of AC8: the serving glue
in `gallium/implementation/direct` (Mesa's handles onto the kinds, bindgen's layouts), the hostile C caller of the 98
pointers, the fuzzing under AddressSanitizer, the suite; moving crates/opengl's logic onto the trait (the implementations
track's, GI8 part B).

## AC8, the trait made to fit the driver: G2, G3, G6, G9 (2026-11-27, b06f8f476; logs wcontainers-scratch/graphics-api-crates/r15/gallium/)

For the implementations track, porting crates/opengl onto the trait: what changed at b06f8f476, each by the
orchestrator's ruling of this run.

- **G3, counted handles.** The four kinds Mesa counts (Resource, Fence, SamplerView, StreamOutputTarget; `COUNTED` in
  src/gallium.rs) reach the implementation as `&Arc<K>`: in every method that reads or binds them and in every plain
  structure (`FramebufferState`, `ConstantBuffer`, `VertexBuffer`, `ShaderBuffer`, `ImageView`, `DrawInfo`,
  `DrawIndirectInfo`, ...: fields `Option<&'a Arc<Resource>>`). A driver keeps one past the call by `Arc::clone`; the
  object ends where its last handle is dropped, inside the driver or not (its end is the kind's `Drop`). The glue holds
  one handle for all of Mesa's own references. So `resource_destroy`, `sampler_view_destroy` and
  `stream_output_target_destroy` are no methods any more (they are the counts' last release, the glue's), and `Fence`
  lost its `Clone` bound. Methods that make an object still return the kind itself (`Option<K>`); the glue wraps it.
- **G6.** `begin_query(q: Query) -> Result<ActiveQuery, Query>`: a failed begin gives the query back, which st/mesa
  then destroys (queryobj.c:239 to 247, READ).
- **G2.** `texture_map`, `texture_unmap`, `transfer_flush_region` and `get_sample_position` are no methods: the plan
  marks them `MesaFills` (u_transfer_helper_transfer_map, _unmap, _flush_region, u_default_get_sample_position) and the
  direct crate fills them. `u_transfer_vtbl.resource_create` and `resource_destroy` are planned (`SameAs` the screen's;
  the helper calls them at u_transfer_helper.c:217 and 227, READ) and served by the screen's glue, no method of their
  own. The driver's own transfer methods stay `helper_transfer_map`, `helper_transfer_unmap`,
  `helper_transfer_flush_region`.
- **G9, measured.** Client memory reaches a Gallium driver as follows (MEASURED, x86-64 job gac-gal/20261127-085137-3768348,
  log r15/gallium/g9-trace.log: st/mesa over llvmpipe, Mesa 26.2.4, surfaceless EGL, under GALLIUM_TRACE, a program
  drawing with client indices, a client vertex array, a uniform, a masked scissored clear and pixel buffer transfers,
  both OpenGL ES 3 and desktop 4.6 compatibility; every GL step error 0):
  | What | ES | desktop | Can the driver turn it off? (READ, Mesa 26.3.1) |
  |---|---|---|---|
  | draw_vbo with has_user_indices | 2 of 6 draws | 2 of 5 | **No**: main/draw.c:1662 and 2043 set it whenever no element buffer is bound; no capability is read |
  | set_vertex_buffers with is_user_buffer | 1 of 4 | 0 of 2 | **Yes**: llvmpipe reports user_vertex_buffers (lp_screen.c:276); ours does not (u_init_pipe_screen_caps leaves it false, fill_caps does not set it), and then cso/u_vbuf uploads them (u_vbuf.c:1067) |
  | set_constant_buffer with user_buffer | 0 of 3 | 0 of 3 | **For st/mesa, yes**: llvmpipe reports prefer_real_buffer_in_constbuf0 (lp_screen.c:216) and every st/mesa site then uploads (pipe_upload_constant_buffer0, u_inlines.h:749; st_atom_constbuf.c:124); ours does not report it today. **But Mesa's blitter**, a helper our driver calls, passes its clear color as user_buffer whatever is reported (u_blitter.c:1607, 2501, 2939) |
  So: indices in client memory are carried (`DrawInfoIndex.user: Option<&[u8]>`, from index 0 to the end of the
  furthest draw, copied by the glue), and constants in client memory too (`ConstantBuffer.user_buffer: Option<&[u8]>`,
  `buffer_size` bytes from `buffer_offset`, copied), each with its reason in `CLIENT_MEMORY`. User vertex buffers stay
  refused (the driver must keep user_vertex_buffers unreported). The driver should report
  prefer_real_buffer_in_constbuf0 so st/mesa's constants come in buffers; only the blitter's then use the bytes row.

MEASURED at b06f8f476 (pushed; x86-64 job gac-gal, log r15/gallium/trait-b06f8f476.log): generator build, its 17 tests;
plan status 0: `GALLIUM PLAN: 100 pointers planned (95 of pipe_screen and pipe_context, 5 of u_transfer_vtbl)`,
`UNMAPPED 0`; `GALLIUM INTERFACE: 93 methods, 43 structures, 21 kinds; left out 20 fields`; written twice IDENTICAL; SAME AS
WRITTEN (interface.rs, Cargo.toml); `cargo check` and `cargo clippy -- -D warnings` of wcontainers-gallium status 0;
lines naming `unsafe` 0.

Still open for the serving glue (not trait changes): G4 (the helpers the driver calls, the blitter calling back into
the context during the call), G5 (capabilities and the uploaders the glue fills), G7 (the drawable handle carried as a
number: the plan's exception text to be corrected), G1 (TGSI: the trait carries NIR only; to be measured with the port).

## AC8, the serving glue: its first layer, the plain data (2026-11-27, 6403ecc74; logs r15/gallium/)

How the glue reads Mesa's structures without unsafe Rust over Mesa's layouts: Mesa's structures have bit-fields and
unions (pipe_rasterizer_state is almost all bit-fields; pipe_draw_info.index, pipe_sampler_view.u are unions), which
bindgen can lay out only with unsafe accessors no mark could sit on. So the direct crate's C reads them: the generator
(src/gallium_glue.rs, called by `api-crate-generator gallium`) writes `flat.h` (each structure a planned pointer takes,
flat: every bit-field a whole field, every union's members each a field, every object the address Mesa knows it by, a
key), `flat.c` (one `wc_flat_<structure>_from` per named structure, compiled against the pinned Mesa's headers by
build.rs, and `wc_flat_size`), and `flat.rs` (the Rust mirrors, `keys()` listing the objects and client memory each
names, and `owned()` making the trait's owned structure from a flat copy once the objects are held: widths checked,
C bools 0 or 1, an unknown key refusing the call). `held.rs` (template) holds what one call borrows: the objects
cloned out of the registry under its lock (let go before either side's code runs) and the client memory copied.

MEASURED at 6403ecc74's tree (x86-64 job gac-gal/20261127-091400-169050): `GALLIUM GLUE: 43 flat structures (33 with a
flattening function)`; written twice IDENTICAL; check (without and with Mesa) and clippy `-D warnings` of
wcontainers-gallium and wcontainers-gallium-direct status 0; `LAYOUTS Ok(43)`: every flat structure has the same size in
C as its Rust mirror; lines naming `unsafe`: direct 4 (one extern declaration, one call, each marked), gallium 0.
Linter (job gac-gal/20261127-091540-187980, log r15/gallium/lint-6403ecc74.log): crates/gallium/interface.rs 233
(summary_unanswered 157 and name_unanswered 28, the model rule sets without a key; magic_literal 21, the array lengths);
the direct crate 852 (public_outside_interface 445: the mirrors are `pub` for now; magic_literal 149, the array lengths
and widths; summary_unanswered 91 and name_unanswered 48; the rest below 60); crates/mesa-compiler 932 (977 at
3d6d06865).

Next, the calls (designed, not built): every object Mesa holds is a key in a registry of the screen (`Mutex<HashMap>`
of `Arc` per kind), states and queries keyed by a counter, resources, views, targets, transfers and contexts by the C
structure the glue's C allocates and fills for Mesa to read; a call clones what it needs under the lock and calls the
implementation with the lock let go; a value given back (`delete_*_state`, `begin_query`'s turn) is taken out of the
registry and unwrapped, refused if another call holds it. The C side (generated) is one trampoline per pointer:
flattens its arguments, calls the Rust function of a table, and does what only C can (allocating and freeing the
structures Mesa reads, writing out-parameters, installing Mesa's own functions for the four `MesaFills` pointers and the
transfer helper). Rust never follows a pointer to an object: a key it does not hold refuses the call, and C frees an
object only when Rust says it was live. Shaders wait on one addition to the Mesa compiler's bridge (taking Mesa's
`nir_shader` as a `Received` of its stage: `pipe_shader_state.ir.nir` is given to the driver). Then the hostile C
caller of the 100 pointers, each alone in a process, the fuzzing (12 seeds x 100,000 calls under AddressSanitizer, every
method reached) and the conformance suite.

## The Mesa compiler's direct glue generic over the stage (2026-11-27, a181c4b98; logs wcontainers-scratch/graphics-api-crates/r15/mc/)

The orchestrator asked for one glue function generic over the stage, the stage a zero-sized type parameter, so the
unsafe count goes back near 72. Done in the generator (src/mesacompiler.rs): a shader by stage is one type `Received<S>`
and one `Prepared<S>` (`S` one of the zero-sized types of `stage`: Vertex ... TessEvaluation), each with one drop and
one mark; `ReceivedVertex` and the others are aliases (`pub type ReceivedVertex = Received<stage::Vertex>`), so the
trait (unchanged: SAME AS WRITTEN) still has a type per stage and a program of one stage still cannot go where another
is taken. Each function of a shader by stage is one generic glue function (`received_prepare<S>`, `prepared_variant<S>`)
holding the marks; each stage's method calls it. The functions that take only some stages are bound by a trait of
`stage` the stages they take implement (`prepared_points_as_squares<S: stage::TakesPreparedPointsAsSquares>`, implemented
for Vertex and TessEvaluation; `prepared_geometry_points_as_squares<S: stage::TakesPreparedGeometryPointsAsSquares>`, for
Geometry), and their mark names the bound.

MEASURED at a181c4b98 (pushed; x86-64 job gac-gm/20261127-090422-4155940, log r15/mc/mc-claim-a181c4b98.log, Mesa
fec8830e9 with its assertions on):

| Bar | Result |
|---|---|
| Generator: build, tests; written twice; equal to the tree | status 0, 17 pass; IDENTICAL; SAME AS WRITTEN (all five files) |
| check (also without Mesa), clippy `-D warnings` | 0, 0, 0 |
| The suite; under AddressSanitizer | 5 of 5; 5 of 5 |
| Doctests | 11 of 11 (10 compile_fail) |
| Every hostile case alone in a process | PROBES 640, cases 10, calls 7,460, ENDED 0 |
| **Fuzzing, 12 seeds x 100,000 calls under AddressSanitizer** | **12 of 12 status 0, no report**; no method `made 0` in any seed (e.g. seed 11: prepared_geometry_points_as_squares 135 of 333, prepared_tess_evaluation_points_as_squares 183 of 337, prepared_compute_variant 787 of 1,614) |
| Lines naming `unsafe` | mesa-compiler 0, conformance 0, **direct 68** (132 before, 72 before the stage types); marks 34 (66 before) |

## The two checks of 2026-11-27 ~12:00, fixed; Gallium's capabilities and values (2026-11-27, logs wcontainers-scratch/graphics-api-crates/r16/)

Fixed in the order asked (commits 5b75c9924, 0428682c1, 22fa18f7e; then 542c9c4e5 and ff4b6fa2d):

1. **A call that can fail hands back what it took.** `end_query(&self, q: ActiveQuery) -> Result<Query, ActiveQuery>`
   (a failed end leaves `q->pq` set and st/mesa ends, reads or destroys that query later, queryobj.c:277 to 282). The
   plan's `Turns` is gone: both turns are `TurnsOrGivesBack(from, to, why)`, and the method's doc gives the why. Also
   found: an end-only query was ended by no method, though st/mesa ends it (queryobj.c:227, `pq_begin`, and every
   timestamp): `end_query_end_only_query(&self, q: &EndOnlyQuery) -> bool`. Every method of the three traits that takes
   a value by move and can fail (READ):
   | Method | Takes | On failure |
   |---|---|---|
   | gallium `begin_query` | Query | hands it back (`Err(Query)`) |
   | gallium `end_query` | ActiveQuery | hands it back (`Err(ActiveQuery)`), new this run |
   | gallium `create_{vs,fs,gs,tcs,tes,compute}_state` | the Received program | nothing: the driver owns the NIR from the call on (p_state.h:302, "the driver takes ownership of the nir_shader"); st/mesa never uses it again |
   | mesa-compiler `spirv_to_common_form` | SpirvShader | nothing: the bridge frees it on failure (bridge.c:2745), changed in place by then |
   | mesa-compiler `spirv_common_flatten`, `variant_flatten` | SpirvCommon, Variant | nothing: freed whatever the result (bridge.c:2762, 3009) |
   | mesa-compiler `received_*_prepare` (6) | Received | nothing: freed on failure (bridge.c:2789, 2814), half prepared by then |
   The deletes, destroys and unmaps (gallium) cannot fail (void in C); EGL and OpenGL ES take no value by move.
2. **G10, declarations of several names.** The C front end (src/cheader.rs, every API it reads: Gallium's headers and
   the Mesa compiler's bridge headers; the Khronos and Win32 front ends read no C declarations) now makes a field of
   every name of `float min_lod, max_lod;` (each later name takes the first's type words, not its stars, array or width;
   a unit test). Every field it had dropped (MEASURED, `SEVERAL NAMES` of the run): **`pipe_framebuffer_state.width`**
   and **`pipe_sampler_state.min_lod`**; none in the bridge's headers. Found by the new check and fixed too: Mesa's
   `EXCLUSIVE_CACHELINE(decl)` (util/u_memory.h:103) is read as its anonymous union (the padding `__cl_space` left out
   with its reason), and a define continued over lines (p_defines.h:178) no longer hides the statement after it (it
   hid `enum pipe_map_flags`). **The class of defect is checked**: the direct crate's test `fields_agree` compares, for
   every field of every flat structure, its offset and size in the flat form by C's `offsetof`/`sizeof` with the Rust
   mirror's `offset_of!`/`size_of`, and its size in Mesa's own structure with the flat one (an enumeration only at least:
   Mesa packs `enum mesa_prim`, one byte, p_state.h:864); and the independent count: `api-crate-generator
   gallium-layouts` compares clang's own record layouts of Mesa's headers (`-fdump-record-layouts`, every structure laid
   out by a static assertion) with the test's rows, structure by structure: the same field names and count (carried
   plus left out), every offset equal, every bit-field's width equal, every row read (a unit test plants the dropped
   `min_lod` and a moved offset: both fail).
3. **Weak tests in the Mesa compiler suite.** `every_argument_tells`: for every argument of every method, two values
   that give two results the test tells apart (99 of 99, MEASURED), and a plant per argument, the argument ignored in
   the glue (a constant passed in its place), each alone against the suite (`.gack/plants.py`): **53 of 53 caught**.
   To reach `settings.fetch_unit` and `fetch_multisampled` (no program fetched its target before), the bridge's GLSL
   context offers EXT_shader_framebuffer_fetch_non_coherent, as st/mesa does for our driver (it reports fbfetch,
   graphics-layout crates/opengl/src/screen.rs:378; st_extensions.c:1654).
   | Method (stages) | Arguments told apart, each with its plant caught |
   |---|---|
   | spirv_read | words, stage, entry_point, alpha_to_one |
   | spirv_shader_key, spirv_common_flatten, made_key, made_named_layer_location | the shader (two shaders; no plant: a handle the glue cannot replace) |
   | spirv_to_common_form | taken (two), set, ranges[].first, ranges[].slots |
   | glsl_to_nir | sources[vertex], [fragment], [compute], [geometry], [tess_control], [tess_evaluation] (and each received_*_prepare's taken) |
   | prepared_{vertex,geometry,tess_evaluation}_variant, made_variant | shader; settings.transform and key_transform: flip_y, half_z, reverse_z, fixed_point_size (8); set, ranges[].first, ranges[].slots (vertex, made) |
   | prepared_fragment_variant | shader; set, ranges (2); single_sampled, samples, fetch_unit, fetch_multisampled; swizzles[].unit, .swizzle; samplers[].unit, .wrap, .mipmapped, .min_lod, .max_lod, .border |
   | prepared_compute_variant | shader; set, ranges (2) |
   | prepared_tess_control_variant | shader (it writes no position and binds nothing: no other field reaches it) |
   | prepared_{vertex,tess_evaluation}_points_as_squares | vs, at, largest |
   | prepared_geometry_points_as_squares | gs, at, largest, block |
   | variant_flatten | taken, points_in |
4. **The unreachable C checks: removed.** The stage test of `wc_nir_point_square` (bridge.c:2348) and of
   `wc_nir_geometry_squares`, which only the typed glue reaches (`prepared_points_as_squares<S:
   TakesPreparedPointsAsSquares>`, Vertex and TessEvaluation; the geometry one Geometry alone), and the repeated `at`
   test of the first; steps.h says the callers' types give no other stage.
5. **Defaults that asserted nothing.** The Mesa probe's default runs every case with seed 0 and asserts each ran to
   its end and made a call; the OpenGL ES fuzz default asserts every call picked, every one of the 156 OpenGL ES and
   15 EGL methods called, and refusals by the implementation itself; its measure default asserts the timed draws drew
   (every pixel read back) and every cost finite; Chrome's `measure` asserts every query passed and the reads waited
   (it is counted as a test), the `measure without JSPI` line is gone (no wait can happen there), and `query_results_wait
   without JSPI` is counted and must fail at its first read, as implementation.rs says.
6. **The generator's own `cargo clippy --all-targets -D warnings`**: its 12 errors fixed (six of them in the Direct3D
   generator's files emit.rs, glue.rs, glue_hostile.rs, glue_write.rs: small changes; `git merge-tree` with
   origin/graphics-api-crates-direct3d ffa1fb064 merges those files cleanly, only Cargo.lock conflicts, as at ce6790aaa).

For the implementations track (what changed in crates/gallium, 542c9c4e5):
- **G5**: `Gallium::caps(&self, caps: &mut Caps)` (holds Mesa's defaults of u_init_pipe_screen_caps for the driver to
  change), `shader_caps(&self, stage: values::MesaShaderStage, caps: &mut ShaderCaps)`, `compute_caps(&self, caps: &mut
  ComputeCaps)`: Mesa's pipe_caps, pipe_shader_caps and pipe_compute_caps as owned structures (so
  `prefer_real_buffer_in_constbuf0` is `caps.prefer_real_buffer_in_constbuf0`). The glue writes them at the screen's
  making (with the serving glue).
- **The values**: `crates/gallium/values.rs`, every enumeration of the headers named `pipe_*` (and `mesa_shader_stage`,
  `mesa_prim`) a type of its own (`values::CompareFunc(pub u32)`) holding its enumerators under their C names in upper
  case (`CompareFunc::PIPE_FUNC_LESS`, `Format::PIPE_FORMAT_R8G8B8A8_UNORM`, `Blendfactor::PIPE_BLENDFACTOR_ONE`,
  `MesaShaderStage::MESA_SHADER_FRAGMENT`; `PIPE_FORMAT_ASTC_4x4` is `PIPE_FORMAT_ASTC_4X4`), and the anonymous
  enumerations' and `PIPE_*` defines' values as constants (`PIPE_BIND_RENDER_TARGET`, `PIPE_POLYGON_MODE_FILL`,
  `PIPE_FACE_BACK`). 48 enumerations, 1,098 values, **each compared with C's own value** (flat.c's `wc_value`, test
  `values_agree`). In the trait, a field or parameter C declares with an enumeration takes its type (`format:
  values::Format`, `shader: values::MesaShaderStage`), and so does an `unsigned` field whose comment names one
  enumeration's values (`func: values::CompareFunc` of `/**< PIPE_FUNC_x */`, `wrap_s: values::TexWrap`, `swizzle_r:
  values::Swizzle`) or a parameter of the table `PARAM_VALUES` (`create_query`'s `query_type: values::QueryType`, the
  maps' `usage: values::MapFlags`, `flush`'s `flags: values::FlushFlags`); 65 places. Fields whose values are defines
  or an anonymous enumeration (`cull_face`, PIPE_FACE_*; `fill_front`, PIPE_POLYGON_MODE_*) stay `u32` with their
  constants by name.
- **G8**: `render_condition(&self, query: Option<&Query>, ...)`: None ends the condition (main/condrender.c:99).
- G6 and G10 as above; G7's row was corrected at ce6790aaa (the drawable handle carried as a number, read by the WGL
  target); G4 (Mesa's helpers calling back into the context) waits on the serving glue.

MEASURED at ff4b6fa2d (pushed; x86-64 job gac-s/20261127-123559-2249566, log r16/claim-j3-ff4b6fa2d.log):
| Bar | Result |
|---|---|
| Generator: build, tests (21), clippy `--all-targets -D warnings` | 0, 0, **0** (101 with 12 errors at ce6790aaa, log of job gac-s/20261127-115003-1581031) |
| Gallium written twice, equal to the tree | IDENTICAL; SAME AS WRITTEN (11 files) |
| Gallium check (without Mesa), clippy `-D warnings` (with Mesa) | 0, 0 |
| `layouts_agree`, `fields_agree`, `values_agree` | Ok(47), 683 fields, Ok(1098) |
| `gallium-layouts` against clang 21's records | 47 structures, 683 fields (545 offsets, 138 widths equal), PROBLEMS 0 |
| Mesa compiler written twice, equal; check, clippy; suite | IDENTICAL, SAME AS WRITTEN (5); 0, 0; 6 of 6, ARGUMENTS 99 of 99 |
| Plants, each alone | **53 of 53 caught** |
| Lines naming `unsafe` | gallium 0, gallium direct 8 (6 at ce6790aaa: `wc_flat_layout` and `wc_value`, one marked call each); mesa-compiler direct 68, marks 34 (unchanged) |

MEASURED at 22fa18f7e (pushed; logs r16/claim-mc-22fa18f7e.log, r16/claim-es-22fa18f7e.log), the runtime bars after the
bridge's changes: the Mesa compiler under AddressSanitizer 6 of 6 (HOSTILE 16 rounds, 1,810 calls), every hostile case
alone PROBES 640 calls 7,460 ENDED 0, **fuzzing 12 seeds x 100,000 calls under AddressSanitizer: 12 of 12 status 0**;
OpenGL ES and EGL written equal (SAME AS WRITTEN), check, clippy (also wasm32) 0, the suite 17 of 17 by default and
under AddressSanitizer, **Chrome 14 passed 0 failed**, `measure: ok ... queries 200, each passed 200; ... turns 23289`.

## AC8 step 2, the serving glue's first slice (2026-11-27, ea07a4e32 and af232b287; logs r16/claim-slice-af232b287.log)

Built as the design above says, through the generator (src/gallium_serve.rs, src/gallium_recording.rs; templates
registry.rs, caller.c, served.rs), for 18 of the 100 planned pointers: the screen's `context_create` and `destroy`, the
context's `destroy`, and the five states made, bound and given back (`create/bind/delete_{blend, depth_stencil_alpha,
rasterizer, vertex_elements}_state`, `create/delete_sampler_state`, `bind_sampler_states`).
- **serve.c**: one trampoline per pointer. It flattens what Mesa passes (flat.c's functions, now declared in flat.h) and
  calls one Rust function through the screen's table, **by value**: keys and flat copies; a bounded list (the samplers
  at slots, PIPE_MAX_SAMPLERS; the vertex elements, PIPE_MAX_ATTRIBS) goes as a fixed array with its count, refused in
  C past its bound or with no list. A state's handle is its key. C allocates the screen and each context and frees one
  only when Rust answers it was live.
- **serve.rs**: `Table` (the same entries as serve.c's `struct wc_table`; the test `table_agrees` compares their sizes,
  144 = 144) of `extern "C" fn`s generic over the implementation (no `no_mangle`); each finds the screen by key
  (`Served<G>`, kept as `Arc<dyn Any>` in the registry and downcast), the objects by key, refuses a key it does not
  hold, makes the trait's owned values and calls the implementation with no lock held. `serve(screen) -> Option<usize>`
  makes the C screen (one marked call). `Servable` names what serving needs: the implementation and its kinds `Send +
  Sync`.
- **registry.rs**: one `Map` per kind (`Mutex<HashMap<usize, Arc<K>>>`), locked only to look up, insert or take out;
  `take` (a state given back) refuses an object another call holds at that moment; keys from one counter, never zero.
- **crates/gallium/implementation/recording** (new, `wcontainers-gallium-recording`, workspace lints, 0 `unsafe`): an
  implementation of both traits, all 97 methods, that records every call with its arguments as received (Debug text)
  and makes a plain `Object` for every object asked for. Its compiler is the Mesa compiler's `Bridge`.
- **The hostile C caller** (caller.c, the direct crate's `hostile` feature, driven by tests/served.rs): 6 cases, each
  on a new screen of the recording implementation and alone in a process of its own; each checks C's status and the
  methods that reached the implementation, in order: every state made, bound, unbound, given back (and the arguments
  received: `min_lod: 1.5`, `max_lod: 9.25`, `rgb_src_factor: Blendfactor(1)`, `depth_func: CompareFunc(1)`,
  `cull_face: 2`, `src_offset: 16`, `shader MesaShaderStage(4)`); a key never handed out bound and given back; a state
  given back twice and bound after; a rasterizer's key used as a blend state's; no template; lists past their bound.

MEASURED at af232b287 (pushed; x86-64 job gac-s/20261127-124906-2502015): generator build, 21 tests, clippy 0;
`GALLIUM SERVED: 18 pointers of the slice (of 100 planned)`, `GALLIUM RECORDING: 97 methods`; written twice IDENTICAL,
SAME AS WRITTEN (18 files); check and clippy `-D warnings` (all targets, `hostile` feature) of the three crates 0
without and with Mesa; tests: layouts Ok(47), 683 fields, values Ok(1098), table 144 = 144; **every case alone: 6 of 6
held**; the same **under AddressSanitizer with leak detection: 6 of 6, status 0**. Lines naming `unsafe`: gallium 0,
direct 20 (marks 10: the slice adds `wc_screen_create`'s declaration and call, `wc_table_size`'s, and the test's
calls into caller.c), recording 0.

Linter (job gac-l/20261127-124939-2512046, the linter at reviewable-rust da55b9d7, log r16/lint-af232b287.log):
gallium direct 2,598 (magic_literal 1,330, public_outside_interface 894, the rest below 130), recording 67, interface
253, values 2,296 (summary_starts_with_name 1,098 and number_constant_without_link 1,098: each value's doc is its C
name), mesa-compiler 1,190, opengl-es 2,241. New with this linter: `rule_exclusion` on the one reasoned
`explicit_shared_error` allow of crates/egl/interface.rs:7 and crates/opengl-es/interface.rs:28 (the rule no longer
reports there): the generator should write the allow only where the rule reports.

Left of AC8 step 2 (next): the other 82 pointers (resources, views, targets, transfers and mappings with the C
structures Mesa reads; queries; draws, clears and blits with the client memory copied; the screen's fields of G5
written at creation with Mesa's defaults, and the NIR options from the Mesa compiler crate); the entry taking Mesa's
`nir_shader` as a Received of its stage (the shader pointers); the hostile C caller over every pointer, each alone in
its process, generated (today's caller.c is the slice's template); a plant per check of the glue; fuzzing 12 seeds x
100,000 calls under AddressSanitizer with every method reached in every seed; the conformance suite; G4 (Mesa's
helpers calling back into the context during a call: the registry already lets go of every lock before calling, so a
nested call on the same context finds its objects); G9 measured again on the pinned Mesa with our driver's
capabilities once the glue serves a real context. Waits on nothing.

## The check of d2cd0e0c4 fixed under the new test bar (2026-11-27; logs wcontainers-scratch/graphics-api-crates/r17/)

The orchestrator's bar from this run: a test states the right value (from the documented behavior or a reference
sharing no code), never only that two results differ; plants are not picked by hand (cargo-mutants over the
hand-written Rust, committed plant lists for generated code and C, run by one command); survivors 0 or removed, every
limit said. His main ac696ea19 was already inside the branch (`git rev-list --count HEAD..FETCH_HEAD` 0).

1. **The Mesa compiler's right values** (crates/mesa-compiler/conformance/reference.rs, right.rs). `reference` is an
   evaluator of the trait's flat form written from NIR's documented meaning of each operation (it shares no code with
   Mesa or the bridge); the suite runs a draw's variant on inputs, buffers and textures it makes and states each output:
   - `transforms_right`: all 16 transforms on the vertex program's variant, its squares' copy (`made_variant`) and a
     geometry program's variant; each position worked by hand from bridge.h (y negated; z = (z + w) / 2; z = w - z, in
     that order), the point size kept or removed; the key under `key_transform` equal to the key of the program made
     with it, while the program made has `transform` alone (80 checks).
   - `samplers_right`: the nearest samplers by OpenGL's rules (level of detail clamped to [min_lod, max_lod], the
     level none above one half and else the nearest, at most the last; texel floor(at x size) wrapped per axis; the
     border, each of its four words, where an axis that wraps to it is left; a sampler at another unit leaves the sample
     as written) and the swizzles (each component the one named, 0 or 1), on `prepared_vertex_variant` and
     `made_variant` (the check's untested arguments).
   - `bindings_right`: the common form's rule (ordered by set, binding and kind; each kind numbered on from its
     range's first slot; refused one slot short of each kind), the full binding list stated.
   - `squares_right`: every corner of the vertex program's and the geometry program's squares (position moved by
     size x step x w, the point coordinate, the size clamped to [1, largest]) and the block at the binding asked for.
   Found while writing them (documented Mesa behavior the tests now state): GLSL's uniform block b is Gallium's constant
   buffer b + 1 (0 is the default uniform block, which every program has); Mesa's linker places a program pair's
   varyings itself and may read one stage input from another written from the same value.
2. **G10's independent count in the repository.** tests/layouts.rs runs clang (`WCONTAINERS_CLANG` or `clang`; it
   fails, not skips, without it) with the flags build.rs compiles the glue's C with, and compares clang's record
   layouts of Mesa's headers with every field the generator carries or leaves out: names, count, each Mesa offset by
   offsetof, each bit-field's width (the comparison moved from the generator, whose `gallium-layouts` command is gone).
   The test itself now holds every field to the Rust mirror (`fields_measured` only measures).
3. **served.rs states every field.** caller.c's states are filled by the generator, every field the trait carries a
   value of its own within its width (flags of both values); the test compares the first case's whole log line by line:
   each state as received in full, each object bound, unbound and given back, the samplers' stage and first slot, the
   context's private pointer and flags.
4. **The OpenGL ES fuzzing counts calls that reach each method**: the suite wraps both implementations in counting
   wrappers the generator writes (`CountedGl`, `CountedEgl`). It found a real gap: seven EGL methods (create_context,
   create_pbuffer_surface, the destroys, get_config_attrib, query_surface, swap_buffers) were never reached (a
   surfaceless display has no window configs, which an empty list asks for); the pools now start with pbuffer configs,
   a context and a pbuffer: 154 of 154 OpenGL ES methods and 15 of 15 EGL methods reached.
5. **Caps, ShaderCaps and ComputeCaps implement Default**: Mesa's defaults (pipe_caps' from
   inputs/gallium/caps-defaults.txt, transcribed from u_init_pipe_screen_caps with accel 1; the others zero).

Then AC8 step 2: **the capabilities written into the screen.** serve.c asks each stage's capabilities (the eight of
MESA_SHADER_MESH_STAGES), then the screen's (Mesa's defaults with the two values u_init_pipe_screen_caps computes from
the stages: the fragment stage's first constant buffer's size, hardware selection), then the compute ones, and writes
each into the screen's const fields (generated `wc_flat_*_to` copies and `Flat*::of`). Test `caps_are_mesas_defaults`:
the served screen's `caps` equal, byte for byte, what Mesa's own u_init_pipe_screen_caps writes for the same stages
(the caller links Mesa's Gallium auxiliary library; a stand-in drmGetCap, which that function calls only through
get_screen_fd, which neither screen sets).

The plant lists (committed, one command each: `python3 -I tools/plants/run-plants.py <list>`):
crates/mesa-compiler/implementation/direct/plants.txt (one plant per argument of every glue function, one per branch of
the bridge's rules of a draw's variant), crates/gallium/implementation/direct/plants.txt (one per field of every copy
function a served pointer reaches, in C and Rust, one per argument of every glue function and per check of the
trampolines), tools/api-crate-generator/plants.txt (the check's plant: the header reader keeping only the last name of a
multi-name declaration, which only the written crate's layout test can show).

MEASURED (ARM64 jobs at pushed commits; the x86-64 machine went away during the run, its earlier runs agree):

| Bar | Result |
|---|---|
| Mesa compiler suite (10 tests, the four new among them), under AddressSanitizer | 10 of 10; 10 of 10, HOSTILE 16 rounds 1,810 calls (22dd459b0) |
| Every hostile case alone; fuzzing 12 seeds x 100,000 calls under AddressSanitizer | PROBES 640, ENDED 0; 12 of 12 status 0, every method made something (22dd459b0) |
| Mesa compiler plant list | **111 of 111 caught** (22dd459b0; also 7fed3086b on x86-64) |
| Gallium plant list; generator plant list | **270 of 270 caught**; 1 of 1 (0eb8234e4; also 22dd459b0, and b1f40b78e on x86-64) |
| G10 in the crate | FIELD LAYOUTS 47 structures, 683 fields (545 offsets, 138 widths equal), PROBLEMS 0; without clang status 101 |
| Gallium: written twice, check, clippy (with and without Mesa), the crate's tests, the served cases under AddressSanitizer with leak detection | IDENTICAL; 0, 0, 0; layouts 5 of 5, served 4 of 4 (`caps_are_mesas_defaults` CAPS status 0, `screens_are_kept_apart`), every case alone 6 of 6; status 0 (0eb8234e4) |
| OpenGL ES and EGL: written, check (Linux, wasm32), clippy, suite, under AddressSanitizer | 0, 0, 0, 17 of 17, 17 of 17; fuzz default `methods reached: OpenGL ES 154 of 154 fuzzed, EGL 15 of 15` (22dd459b0) |
| Lines naming `unsafe` | gallium 0, gallium direct 24 (20 before: the two new C checks' declarations and calls in the test), marks 12; recording 0; mesa-compiler direct 68, marks 34 (unchanged); egl direct 95, opengl-es direct 802 (unchanged) |

cargo-mutants 27.1.0 (installed under the job's folder on the machine, never in the lock), each mutant in its own copy:

| File | Mutants | Caught | Survived | Timed out (a hang: caught) | Unviable |
|---|---|---|---|---|---|
| crates/gallium/implementation/direct/implementation.rs (0eb8234e4) | 18 | 15 | **0** | 0 | 3 |
| crates/gallium/implementation/direct/registry.rs (0eb8234e4) | 17 | 13 | **0** | 0 | 4 |
| crates/gallium/implementation/direct/held.rs (0eb8234e4) | 39 | 9 | 23 | 0 | 7 |
| tools/api-crate-generator/src/cheader.rs (22dd459b0) | 232 | 189 | 35 | 2 | 6 |
| src/gallium.rs | 148 | 127 | 17 | 0 | 4 |
| src/gallium_glue.rs | 164 | 146 | 14 | 0 | 4 |
| src/gallium_interface.rs | 316 | 279 | 30 | 0 | 7 |
| src/gallium_recording.rs | 44 | 38 | 6 | 0 | 0 |
| src/gallium_serve.rs | 40 | 38 | 2 | 0 | 0 |
| src/gallium_values.rs | 149 | 126 | 16 | 4 | 3 |
| src/khronos/mod.rs | 5 | 5 | 0 | 0 | 0 |
| src/khronos/write.rs | 231 | 172 | 57 | 0 | 2 |
| src/main.rs | 20 | 3 | 17 | 0 | 0 |
| src/mesacompiler.rs | 245 | 209 | 27 | 1 | 8 |
| **Generator, all** | **1,594** | **1,332** | **221** | 7 | 34 |

The test commands: the gallium direct crate's tests with the `hostile` feature (layouts against clang, values, the served
cases, the caps, two screens); for the generator, its unit tests and tests/written.rs (gallium, mesa-compiler and
khronos written as the tree holds them, and every report as reports/ holds it). **The bar "survivors 0" is not reached
for the generator and held.rs.** held.rs's 23 are its object and client-memory accessors (reached by nothing served yet:
see below). The generator's 221 (lists in r17/generator-missed-22dd459b0.txt) are of four kinds, each next: the Win32
commands of main.rs (17, the Direct3D track's, its own test commands); the stand-in EGL library khronos/write.rs writes
under fakes/ (`fake_method`, `c_of`: 26), which nothing in the repository holds or builds, so to be removed; mapping
rules' arms and guards whose removal changes no written file (`row`, `signature`, `return_of`: redundant arms, to be
removed one by one with the written test as the judge); and the generator's own checks that refuse a bad plan or
header (`gallium::check`), which need unit tests feeding a bad input.

Not covered, said: the suites' own code (suite.rs, right.rs, reference.rs, the OpenGL ES suite template, the browser
page): a mutant of a test only weakens that test (reference.rs's unit test and the right-value tests, which pass only
when it computes the documented values, are its check; cargo-mutants' `--test-package` would not run the direct crate's
suite for the conformance crate's file); the generator's Win32 commands (main.rs `census`, `layout-check`, `generate`,
`once-check`) and the Direct3D generator's files, the Direct3D track's, tested by its own scripts; held.rs's object and
client-memory accessors, which only the flat copies of structures no served pointer takes yet call (they get their
callers and tests with the next slice); the caps' `wc_flat_*_to` copies field by field (a field whose Mesa default is
zero would survive dropping: they need an implementation that sets every field, next); bridge.c's passes other than
the variant's rules.

Slips of this run, said: (1) the first commit e79c9341d also took the generator's gallium_layouts.rs deletion, staged
earlier, so e79c9341d and 582bbd365 do not build the generator (a10034f83 does); no force push. (2) At about 15:46:30 on
the x86-64 machine I ran `pkill -f "cargo-mutants mutants"` to stop my own run; it matched every user's: the
implementations track's job gi-r17w/20261127-152816-967143 ended 7 seconds later (its status file says 0) and should be
run again. (3) My first mutation run shared arm-run's CARGO_TARGET_DIR across mutants (its results were void); the
runs above give each mutant its own copy.

## The check of c424e2a3b fixed: survivors, the caps glue, the flat form, the OpenGL ES glue (2026-11-27; logs wcontainers-scratch/graphics-api-crates/r18/)

His main 1f24bddad merged first (03ce3bcbf, clean). Measured on x86-64 at e569dad64 (job gac-i/20261127-224505-2549690,
r18/final/): the generator's 55 unit tests, its 2 Win32 tests and 3 written tests pass, clippy 0; gallium's crates
clippy 0, the direct crate's 2 + 5 + 5 tests pass; the OpenGL ES and EGL crates generated twice identical, check (Linux
and wasm32) and clippy 0, the suite 17 + 1 + 1 over Mesa's EGL by default and under AddressSanitizer; the Mesa
compiler's suite 11 of 11.

**The generator's survivors.** Each removed where nothing reaches it (the mapping-rule arms and guards no written file
changes: `i8`/`i64` numbers, unions held by value other than pipe_color_union, the bit-field colon's guards, the dead
EGL forms, a turn's made kind, wc_glsl_to_nir-style returns of a number beside an out parameter, the out parameter's
unused generality), or tested by a unit test that feeds the form (the header reader's conditionals, `(void)` lists,
typedef enumerations, field families, nested bodies, every Mesa compiler row and the forms no row takes; gallium's check
against a header missing a pointer, a structure, a pointer in scope and not planned; each signature form and each
refused one; the filled values' widths and flags; the values' operators, define depth and cycles; the recording's
returns; the Khronos value widths; a slice's own count). Depth limits became "each structure entered once". The Win32
commands are tested by tests/windows.rs: the census against reports/census.txt (Direct3D11 92 interfaces, 521 methods,
189 structs; Dxgi 47 and 191; Direct3D12 101 and 389; Direct3D10 55 and 341: the brief's census), and generate,
once-check and layout-check each run to their end. Two defects found by the tests: the size of a `const void *` was
skipped only after it (buffer_subdata's trait kept `size` beside its `data`: now gone, NOTE for the implementations
track), and a `num_` after the first parameter counted the object as its list.

The EGL stand-in is kept: fuzz-khronos.sh builds it, and it now also logs every call's arguments (below); it is written
into crates/opengl-es/implementation/direct/fake/ so the written test compares it.

**The caps glue.** The recording implementation's `filling_caps(seed)` sets every field of every stage's shader caps,
the caps and the compute caps to a value of its own (two seeds, every flag true in one); caller.c's
`wc_caller_caps_filled` holds Mesa's screen to those values field by field (1,264 checks, each named in served.rs's
CAPS_CHECKS); the two caps Mesa derives are held to Mesa's rule (u_screen.c:209 to 221) in what the implementation
received. The generator writes caps-plants.txt: 799 plants (one per field of each `_to` copy and each `of`, one per
argument of the caps glue, the stage asked, `&&`). Flattening functions from Mesa of the filled structures, which
nothing calls, are no longer written.

**The Mesa compiler's flat form.** declarations_right states every geometry and tessellation declaration
(bridge/flat.c geometry_of, tessellation_of) from programs declaring each value; the second vertex stream comes from
SPIR-V (spirv/streams.geom: the bridge's GLSL allows one stream), and its flattening now gathers a geometry
program's streams (it gave 0). 23 plants added to the Mesa compiler's list.

**The OpenGL ES calling glue.** tests/arguments.rs builds the stand-in, calls each of the 156 methods with arguments of
its own and compares the line the stand-in logged with what the registry says the call passes: 156 checked, 0
otherwise. The generator writes plants.txt (468 plants, one per argument of each entry call). The fuzz now calls
glFinish and glClientWaitSync (timeout 0): 156 of 156 methods reached.

MEASURED, plant lists (each plant alone, x86-64):

| List | Plants | Caught | Named |
|---|---|---|---|
| gallium caps-plants.txt (new) | 799 | 799 | 799 |
| gallium plants.txt | 270 | 270 | 270 (served cases now run alone, so a crash is told by name) |
| mesa-compiler plants.txt | 134 | 134 | 134 |
| opengl-es plants.txt (new) | 468 | 468 | 468 |

MEASURED, cargo-mutants 27.1.0 (ARM64, the x86-64 machine having gone; r18/final/mutants-arm64.log and
mutants-write-arm64.log): gallium direct (held.rs, registry.rs, implementation.rs) 74 mutants, 60 caught, 0 missed,
14 unviable; the generator at 04f4f7332, 1,602 mutants, 1,526 caught, 7 missed, 8 timeouts, 61 unviable: the 7 all in
this run's new Khronos code (an unreached small-number arm and an unreached offset arm, removed; slice_length's guard,
tested), after which src/khronos/write.rs alone: 279 mutants, 277 caught, 0 missed, 2 unviable. Survivors 0.
The previous check's own 13 plants (G1 to G7 and its control, M1 to M4, E1) rerun here: 13 caught, each by a named
test (every_cap_reaches_mesas_screen, declarations_right, every_argument_reaches_the_library).

## The check of ae89f7d99 fixed: what the glue gives back, the EGL glue's plants, the flattening's facts; only source kept (2026-11-28; logs wcontainers-scratch/graphics-api-crates/evidence/)

His main b9cab24fe merged first (23714e88c, a normal merge; Cargo.lock's one conflict kept both sides' packages, then
put in cargo's order, 270caa47e). The baseline after the merge passed whole (x86-64 job gac-i/20261128-085128-830733).

**Only source in the repository** (the owner's rule of 2026-11-28). One commit (d994530c2) removes every plant list and
plant runner the branch held: crates/gallium/implementation/direct/{caps-plants,plants}.txt,
crates/mesa-compiler/implementation/direct/plants.txt, crates/opengl-es/implementation/direct/plants.txt,
tools/api-crate-generator/plants.txt, tools/plants/run-plants.py and tools/api-crate-generator/plant-khronos.py. They
are kept in wcontainers-scratch/graphics-api-crates/evidence/ (lists/, runner/, superseded/). The generator writes its
plant lists to `<output folder>/plants/` (gallium-caps.txt, egl-calls.txt, opengl-es-calls.txt), never into a crate,
and its report gives each list's plant count and FNV-1a hash (src/plants.rs), so tests/written.rs, which compares the
report with reports/, holds every list as written.

**What the OpenGL ES and EGL glue gives back.** The check's C1 to C3 (get_integerv copying back one value,
get_shader_info_log answering 0, get_uniform_location making -1 a 0) survived because the stand-in logged a pointer as
`p` and the test dropped every answer. Now, in a logged run, the stand-in logs what each pointer reaches (the values
read, a float as its bits; a byte range's count and FNV-1a hash; the texts; a handle as `h` and its place), writes a
pattern of its own into every out region (every third byte zero, so a flag reads both ways) and logs it, and returns a
value of its own (a number with its top bit set, so a signed one is negative; each handle the next; the texts) and
logs it. tests/arguments.rs gives every pointer values of its own and compares, for each of the 156 methods, the line
logged, every value written with what the caller got back (a copy of several values given four to receive), and every
answer with what the library returned; glDeleteSync's second delete must not reach the library. EGL is tested by hand
in the same test (`every_egl_method`, the 15 methods): two contexts (one sharing), a surface to draw and one to read,
the third of three configurations, the attribute lists with the forced pair; then each method again while the
stand-in refuses (a file beside the log), and each handle destroyed and then refused by the glue before the library.

The generator's plant lists of both calling glues now plant, for each method: every argument as zero or null (none
where it already is: EGL_DEFAULT_DISPLAY), every pointer argument pointing at other memory of its type, every
statement after the call dropped (a copy of several values also copying one), and the answer as its default, each
part of what it carries as its default, a refusal read as success, a signed number made non-negative.

**The flattening's facts.** program_facts_right (the Mesa compiler's suite, now 12 tests): a compute program's
workgroup sizes 2, 3, 5 each from its own dimension; early fragment tests 1 where declared and 0 where not; a control
program's one read of control point 2 kept over 3 and 4 points and made a zero over 2 (counted as the intrinsics
reaching an arrayed input variable: [1, 1, 0]).

MEASURED (x86-64, each plant alone, logs in evidence/r19-c/ and evidence/r19-final/):

| List | Plants | Caught | Named |
|---|---|---|---|
| the check's own C1 to C5 (OpenGL ES, EGL) | 5 | 5 | 5 (every_argument_reaches_the_library) |
| the check's own C6 to C8 (flat.c) | 3 | 3 | 3 (program_facts_right) |
| egl-calls.txt (new) | 109 | 109 | 109 |
| opengl-es-calls.txt (was 468) | 590 | 590 | 590 |
| gallium-caps.txt | 799 | 799 | 799 |
| gallium-serve.txt | 270 | 270 | 270 |
| mesa-compiler.txt (with the 3 above) | 137 | 137 | 137 |
| generator.txt | 1 | 1 | 1 |

At the tip (job gac-i/20261128-092411-1853030, evidence/r19-final/): the generator's 56 unit, 2 Win32 and 3 written
tests, clippy 0; gallium's crates clippy 0, the direct crate's 2 + 5 + 5 tests; the Khronos crates generated twice
identical and SAME AS WRITTEN, check (Linux, wasm32) and clippy 0, the suite 17 + 1 + 1 by default and under
AddressSanitizer; `ARGUMENTS 198 methods checked, 0 received otherwise; GIVEN BACK 75 checked`; the fuzz reaching 156
of 156 and 15 of 15; the Mesa compiler's suite 12 of 12, `DECLARATIONS 10 checked`.

cargo-mutants 27.1.0 over the generator's lines changed this run (`--in-diff` against 270caa47e; job
gac-i/20261128-092135-1751625): 140 mutants, 138 caught, 0 missed, 2 unviable (a first run missed one, `&&` in
answer_changes, whose two conditions said the same: one kept).

Next, AC8 step 2 continued under the same bar, as before: the other 82 pointers, the `nir_shader` entry taken as a
Received of its stage, the hostile C caller over every pointer each alone in its process, fuzzing 12 x 100,000 under
AddressSanitizer, the conformance suite, then G4 and G9. Waits on nothing.

## The check of 328dde13d fixed: exchanged and constant arguments, the flattening's kinds, the setters (2026-11-28; logs wcontainers-scratch/graphics-api-crates/evidence/r20-logs/)

All on the ARM64 machine (the x86-64 one was down all run), each job waiting while the one-minute load was over 120.

**Every test call's arguments differ, and the generated plants exchange and fix them.** tests/arguments.rs's calls give
no two arguments of one call the same value: a pixel transfer is 2 by 3 (by 4), each counted slice its own length
(2, 3, ... times its multiplier), and a method with flags is called once per pattern of them (two calls per bit
numbering the flags apart: any two flags differ in some call, each is false in one; color_mask is called four times).
write_plants adds, for every call of an entry point, each two arguments of one C type exchanged and each plain argument
made the constant 1 (a flag stuck at true). Lists: opengl-es-calls 590 -> 1,337, egl-calls 109 -> 131; MEASURED each
plant alone, 1,337 of 1,337 and 131 of 131 caught by a named test; the check's K1 to K8 8 of 8.

**The glue's checks at their edges.** byte_range_edges: glBufferData given exactly its size and more reaches the
stand-in (the size's bytes read), one byte too few is refused (K3). A forced key the caller gives is taken out: the
library receives the other pairs and the forced pair only (K8). The stand-in gained ways, each a file beside its log:
no extensions (every extension's command refused before the library and answering None), 5,000 extensions (the glue
asks for the first 4,096 only), a second display (the first's configuration and handles refused with it), a null
configuration and one fewer found than written (given back as None). plant-khronos.py (kept in evidence/runner/):
MEASURED 166 CAUGHT, 0 MISSED, 0 BROKEN, 201 LISTED (the 15 missed at 4ae8cb6e2 are all caught now).

**The flattening's kinds (K9, K10).** declared_kinds_right states each variable's mode, scalar, format and dimension:
workgroup memory as one array of 16 unsigned words, the blocks as structs of unsigned words (the default uniform block
at 0, the program's at 1, the storage block), a function's own arrays (the global one made the function's) of float
and flag, an image of each of the 39 GLSL storage formats and one of none (with its sampled scalar), a texture of each
dimension (a 1D one as 2D, steps.h's rule; a rectangle 2D; a multisampled one 2D and marked), and from SPIR-V (new
spirv/kinds.comp and subpass.frag) a 1D texture and image, push constants and two input attachments. mode_of's cases
for stage inputs and outputs and for global variables are removed: no variable reaching it has those modes (add_slots
makes the stage's values; the program's globals are its one function's). bridge/flat.c's rule plants (one per case
label and default, evidence/tools/flat-rule-plants.py): MEASURED 60 of 63 caught; the check's K9 and K10 caught. The 3
left are the defaults of dim_of, format_of and mode_of: no program either front end gives reaches them (INFERRED), and
C needs a result for them; not reached.

**Not reached: the operations' numbers.** One plant per ALU operation of WC_ALU_OPS and per intrinsic case
(evidence/lists/flat-operations.txt, 158): MEASURED 0 caught. The reference evaluates an operation by its name, so no
test reads the number the flattening gives it; a test that holds each instruction's number to its name over every
program, and programs reaching each operation, are next.

**AC8 step 2, the setters.** The serving glue serves set_blend_color, set_stencil_ref, set_clip_state,
set_polygon_stipple, set_scissor_states and set_viewport_states (24 pointers of 100 planned): C flattens and calls Rust
by value; a list at slots is refused past PIPE_MAX_VIEWPORTS (count, and start_slot + count). The hostile caller's first
case sets each with every field of its own, and the test holds the whole log to it; no_template gives each a null and
past_the_bound each list past its bound (the last slot alone taken). The context's C half is made before the
implementation's, so no context of the implementation is made that C cannot hold. Plants (evidence/lists/
gallium-setters.txt and gallium-serve-calls.txt, written from the glue by evidence/tools/): MEASURED at the tip,
setters 57 of 57 (every field of the six copy functions dropped and copied from its first element, every argument and
check of the twelve functions), serve.c's calls 55 of 55 (each two keys exchanged, each number made 1), serve.rs's calls
7 of 7, the kept serving list 270 of 270, the caps list 799 of 799, the check's K11 and K12 2 of 2, each caught by a
named test. Every set written again: no file differs, each report as held. cargo-mutants over the generator's lines
changed since 328dde13d: 100 mutants, 99 caught, 0 missed, 1 unviable.

Next: the operations' numbers (above); the defaults of the three mapping rules; then the rest of AC8 step 2 (the other
76 pointers, the `nir_shader` entry, the hostile caller over every pointer, fuzzing under AddressSanitizer, the
conformance suite, G4, G9).

## The check of fa31b6ad5 fixed: the EGL read surface, a refused context, the flat form's fields, every copied flag (2026-11-29; logs wcontainers-scratch/graphics-api-crates/r21/)

His main (4406c0201) merged first. MEASURED at the pushed tips 23f112122 (job gac-n/20261129-014726), 88b5038bb (job
gac-n/20261129-032801) and f66413cbc (mutation, job gac-o/20261129-040618); each plant run alone after an unplanted run
of its list's test (the runner now refuses to count a list whose unplanted test fails).

The check's four surviving plants, each caught by a named test:
- L3 (security): `binding` checking only the draw surface. The suite's egl_handles_are_the_librarys_own binds a
  context with a live draw surface and a destroyed read surface, and with a read surface of another library's display,
  and the reverse of each: all refused, two live surfaces bound. The arguments test does the same over the stand-in
  with a surface of its second display. Caught by every_argument_reaches_the_library (and the reverse plant too).
- L7: the recording implementation can refuse every context; served.rs's a_refused_context_is_none states that C is
  given none and the implementation received the call. Under AddressSanitizer's leak detector the dropped `free(c)`
  is reported (caught by the process's status: the leak is found at its end).
- L10, L11: declared_kinds_right states arrayed and shadow for each pairing: the common form splits each combined
  sampler (steps.h, bridge.c's split_combined_samplers), so the texture keeps its layers and is never compared, and
  the bare sampler is compared where the combined one was. Each forced false and forced true is caught.

The flat form's operations and rules (the check's item 4): bridge/operations.c builds each operation flat.c names into
a program of its own in NIR (no optimizer between), and operations_run.rs states each number by its name's place in
flat.h's lists: 161 of 161. flat-operations 158 of 158 and flat-rules 63 of 63 caught by name (the three defaults
reached by a variable of global memory, an external texture and an R64_UINT image).

New plant lists (kept in scratch, evidence/r21/):

| List | Caught | Survived |
|---|---|---|
| gallium-flags (generator: each flag of each copy both ways, C and Rust) | 916 | 76 |
| gallium-cleanup (generator: serve.c's cleanups before a return) | 1 | 0 |
| mesa-compiler-calls (generator: each argument zero, one, exchanged; under AddressSanitizer) | 80 | 0 |
| mesa-compiler-copies (generator: each field read out zeroed, each boolean forced to one) | 157 | 15 |
| flat-fields (scratch tool: each field flat.c fills) | 105 | 47 |
| bridge-cleanup (scratch tool: each cleanup before a return in the bridge's C) | 10 | 14 |

What survives, and why:
- gallium-flags 76: the copies of the structures whose pointers are not served yet (draw_info, blit_info,
  framebuffer_state, image_view, sampler_view, shader_state, vertex_buffer): reached when AC8 step 2 serves them. The
  456 plants of the capabilities' `owned` (Mesa toward the trait, which nothing called) went with that code.
- mesa-compiler-copies 15: the streamed outputs (10) and the second blend source (1) are refused by the GLSL front,
  which sets no transform feedback limits and no dual-source draw buffers (an owner question: it changes what programs
  compile); a matrix's row_major (2) and the initialisers (1) reach the flat form from no program; a field's offset (1)
  is 0 in every reachable program.
- flat-fields 47: the texture operations' numbers, the deref kinds' numbers, the intrinsics' values and some defaults
  that later code overwrites; the next tests extend operations.c to texture and deref operations.
- bridge-cleanup 14: cleanups on the paths an allocation failure or a refused step takes, which no test reaches yet.

Also: the read-out tests (stage values, prepared facts, names, binding strides, squares, the flat layout) state 70
fields that no test stated; two findings for the owner: `invariant gl_Position` reaches the flat form not invariant,
and the generated interface documents Binding.set as the common form's set where bridge.h says the program's own.

Kept lists rerun: egl-calls 131, opengl-es-calls 1,337, gallium-caps 799, gallium-serve 270, gallium-setters 57,
gallium-serve-calls 55, gallium-serve-rust-calls 7, mesa-compiler 137, the checks' lists 31: all caught.
plant-khronos.py: CAUGHT 166, LISTED 201. Mutation of the generator's lines changed since fa31b6ad5: 133 mutants, 127
caught, 0 missed, 6 unviable.

Next: the 76 Gallium plants with AC8 step 2's pointers; texture and deref operations in operations.c; an allocation
that fails on demand for the cleanups; the owner's word on the transform feedback and dual-source limits.

## The check of 575d46250 fixed: every provenance check planted, the flat form's fields, refused allocations (2026-11-29; logs wcontainers-scratch/graphics-api-crates/r22/)

MEASURED at the pushed commits 457a8406c (job gac-q/20261129-114201), 9617a5cd8 (gac-q/20261129-134727) and the Mesa
lists again at 29a949ce9 (gac-q/20261129-144725); each plant alone after an unplanted run of its list's test.

- EGL `binding` (the check's security item): a context of another display and a context of another library (the same
  EGL loaded again), each beside live surfaces of the display, are refused (the stand-in's test), and so is another
  library's context and this context on another library's display over Mesa's EGL (the suite). A binding's first call
  makes it current with the display, draw surface, read surface and context in their places (the check's E5).
- egl-provenance (written by evidence/tools/provenance-plants.py): each of the 23 checks of the calling glue bypassed
  (liveness kept), each of `binding`'s four, each part of the three check functions (library, display, liveness), the
  surfaces' order at eglMakeCurrent, the fence's context: 37 of 37 caught, all by name.
- Gallium: caller.c states that a context holds its screen and the private pointer it was made with (the check's G4).
  The generator writes a structure's `_from` and `owned` only when a served pointer takes it (or holds it nested): the
  76 flag plants of the seven structures nothing served are gone with that code (gallium-flags 992 to 916, 916 caught).
- The Mesa flattening: operations.c builds a program for each field no front end's program reaches (68 facts, each
  stated by flat.h's meaning in each_flat_field_is_right): flat-fields 152 of 152 caught by name (was 105), M3, M5, M6
  caught. A SPIR-V assembly program (SPIRV-Tools' assembler, test only) states explicit layouts (row-major, offsets).
- The GLSL front takes OpenGL 4.6's minimums (table 23.71): 64 interleaved and 4 separate transform feedback
  components, 1 dual-source draw buffer; stated by reading them and by programs (64 streamed taken, 65 refused; blend
  source 1 of draw buffer 0 taken, of draw buffer 1 refused); streamed outputs stated field by field.
- `invariant gl_Position` reaches the flat form invariant: a value loaded and stored as it is counts as made exactly
  (the declarations are gone after IO lowering; Mesa removes the variables).
- Refused allocations: every allocation of the bridge goes through wc_malloc/wc_calloc/wc_realloc (and serialization),
  which a test refuses one at a time (SPIR-V 8, GLSL 20 allocations): each refusal gives back fewer pieces and leaves no
  memory nothing reaches (LeakSanitizer's check, by name). It found a defect: wc_nir_buffers_as_words carried on after a
  failed allocation, leaving buffers unconverted; it and wc_nir_uniform_blocks_as_words now fail.

| List | Caught / plants |
|---|---|
| egl-provenance | 37/37 |
| egl-calls | 131/131 |
| opengl-es-calls | 1337/1337 |
| gallium-flags | 916/916 |
| gallium-caps | 799/799 |
| gallium-serve | 270/270 |
| gallium-setters | 57/57 |
| gallium-serve-calls | 55/55 |
| gallium-serve-rust-calls | 7/7 |
| gallium-cleanup | 1/1 |
| mesa-compiler | 137/137 |
| mesa-compiler-calls | 80/80 (all by name) |
| flat-fields | 152/152 |
| flat-rules | 63/63 |
| flat-operations | 158/158 |
| the checks' lists (575d4, fa31b, quick, generator) | 47/47 |

plant-khronos.py: CAUGHT 166, LISTED 201. cargo-mutants on the generator's lines changed since 575d46250: 15 mutants, 15
caught.

Not reached (each reached by no program this trait's front ends make; the question is the owner's, below):
mesa-compiler-copies `initialisers`, `StreamOutput.position`, `PreparedForm.streams_elsewhere` (Mesa's GLSL front takes
no xfb_offset of gl_PerVertex's members, and lowers every initialiser); bridge-cleanup's three cleanups on refused
steps of NIR forms only the OpenGL driver's own NIR has (counted emits, a pass-through of indirect writes, blocks
reached by index).

## The check of 1e3646c7d fixed: reach before removing, invariance declared, a test per process (2026-11-29; logs wcontainers-scratch/graphics-api-crates/r23/)

- **Reached, kept and tested.** `Flat.initialisers`: a SPIR-V compute program of a workgroup variable initialised by
  OpConstantNull flattens to `initialisers [0, 0]` (its two words) and that variable's `initialised` 0
  (`initialisers_reach_the_flat_form`). The prepare step of the blocks' words (bridge.c's refused path after
  `wc_nir_uniform_blocks_as_words`): reached by a GLSL program reaching no block, whose preparation runs the step; each
  allocation of it refused gives back no prepared program. The two refused steps only the OpenGL driver's own NIR
  takes (squares of counted emits, a pass-through of an output written at a run-time offset): built in NIR by
  operations.c and stated (`refusals_are_right`: no program given back, no memory left).
- **Reached by nothing, removed** (the worker's and the check's probes, GLSL four ways each, and SPIR-V, which has no
  way into a preparation): `wc_stream_output.position` and `wc_prepared_form.streams_elsewhere`, with the branch that
  set them. Mesa's GLSL front streams no built-in; each output streamed is a generic one.
- **Invariance is the declaration's.** flat.h's `invariant` was taken from how the stored value was made, which read
  a plain copy, a loop's value and a value chosen in a branch as invariant. It is now whether the program declares the
  output invariant (GLSL's `invariant`, SPIR-V's Invariant): the output's own variable, which the lowering of IO leaves
  behind, is kept by the bridge's removals of dead variables (`wc_removable_variable`) and read by flat.c
  (`declared_invariant`, by location and blend source). `precise` is not part of it: NIR keeps no record of it on a
  variable. Tests: `invariance_right` (GLSL: three outputs not declared, made without reorderable arithmetic, 0; two
  declared, one a plain copy, 1) and `invariance_reaches_the_flat_form` (SPIR-V: the position decorated, an output
  not; of two blend sources at one location, the decorated one).
- **Every Mesa test in a process of its own** (`in_own_process` in the conformance crate, used by its `tests!` macro
  and by operations_run.rs): a test that ends the process (a C assertion) or leaves memory LeakSanitizer reports at
  exit fails by its own name.
- **Refusals stated.** `refusals_are_right` states that a count k refuses exactly the k-th allocation; the GLSL front's
  own allocations are refused one at a time (each fails the compile).
- **EGL enter compares every current handle.** The shortcut took any binding of the current context as current. It
  now takes one only when its context, draw surface and read surface are the ones current (eglGetCurrentSurface, of
  each; a context is current with its own display only), and every handle's liveness is checked first, current or
  not. `Binding::context_identity`, called by nothing, is gone. Tests: bindings of one context with other surfaces and
  of another context with the same surfaces each make their own current; a binding whose surface is destroyed while it
  is current is refused; two surfaces the library gave one handle are each destroyed.
- **AC8 step 2 started**: five setters of numbers served (`set_sample_mask`, `set_patch_vertices`,
  `set_active_query_state`, `texture_barrier`, `memory_barrier`; a `bool` crosses the table as a byte, so no value C
  passes is an invalid `bool` in Rust); `GALLIUM SERVED: 29 pointers of the slice (of 100 planned)`.

## The check of 4b8d19d33 fixed (2026-11-30, tip c6468e3b9; logs wcontainers-scratch/graphics-api-crates/r24/)

His main 23314f382 merged (8e33491e9); no owner interface file differs from it. MEASURED on ARM64, Mesa 26.3.1.
- **EGL enter (security).** A refused eglMakeCurrent is not entered: over Mesa's EGL, a context current on another
  thread is refused (EGL_BAD_ACCESS), the call is refused by the glue (CONTEXT_LOST) and the context current on the
  thread keeps its blend color (`owned::refused_make_current_reaches_no_context`, in a process of its own); over the
  stand-in, its refusing mode, no OpenGL ES call reaches the library. Enter now reads every handle's liveness once,
  under the gate a destroy takes (a destroy beside a held eglMakeCurrent reaches the library only after it answered:
  tested); the entries the glue itself calls are required at load, as types (`Own`), and a library without one, or
  naming no client extension, is refused (tested by stand-ins built without each). Every comparison of an EGL result in
  the crate planted (egl-results, 61 of 61 caught by name); the check's Q6 caught by name over both libraries.
- **Initialisers**: two workgroup variables (uvec2 then uint) start at 0 and 2, a uint[3] then a uint at 0 and 3, every
  word there (I2, I3 caught). **Invariance**: a tessellation control vec4[3] Invariant at location 0 leaves location 1
  not invariant (M2 caught); a geometry input beside an invariant output of its location is not invariant (M3 caught).
- **Squares at a run-time offset** (M8): reached by a geometry program built as NIR in operations.c; refused, and the
  same program at a constant offset made (`refusals_are_right`).
- **Gallium**: an entry whose answer C ignores returns nothing (the check's G4 has no text left); a leak of the served
  glue fails the test that left it, by name (LeakSanitizer asked at the test's end).
- Lists (each plant alone): every list of the last run again, all caught by name (opengl-es-calls 1337, gallium-flags
  916, gallium-caps 799, gallium-serve 270, ...); the check's mine8: es 6 of 6 ported, mesa 10 of 12 (M1, I4 equivalent
  as the check found), gallium 5 of 5 ported; cargo-mutants over the generator's diff 28 of 28.

## Run 26: the check of d2b53ae8b held; no dead refusal, Mesa's drop order, the readers served (2026-12-02, logs wcontainers-scratch/orchestrator/cloud/logs/gac-w/)

His main is still c92aa9f65 (no merge needed); no owner interface file differs from it. MEASURED on ARM64, Mesa 26.3.1.
- **No refusal that cannot happen.** The generator now knows which owned structures can be refused (a bit-field past
  its width, a flag, an object, client memory, or a structure holding one): those that cannot (BlendColor, StencilRef,
  ClipState, PolyStipple, ScissorState) get an `owned` that returns the structure, and their setters have no refusal
  branch. The check's H6 (the dead branch of set_scissor_states) and its four siblings are gone, not survived.
- **Mesa's drop order.** `Served` declares the state maps, then the contexts, then the screen, so what Mesa left
  behind ends as Mesa ends it. The recording logs each death in order; a unit test states the whole order, and the
  "left" hostile run states that the screen dies last.
- **The readers (AC8 step 2, 35 of 100 planned pointers served).** get_name, get_vendor and get_device_vendor are asked
  once while serve.c makes the screen; C keeps each in the screen (256 bytes and its end) and gives Mesa that text.
  is_format_supported, get_timestamp and get_device_reset_status are served by value. A panic or a key not held
  answers an empty name, unsupported, 0, and a reset of unknown cause; a reset status Mesa does not declare is answered
  as unknown too. The recording's answers are chosen by the test (`Answers`), and each answer run is a process of its
  own: names as given, cut at a zero byte and at 256 bytes, the flag, all 64 bits of the timestamp, every declared status.
- Lists at 3d6339e30, each plant alone, all caught by name: readers 78, run 26's first list 142 (every field of every
  `owned` in flat.rs, which no list planted before on the Rust side for the setters, Served's order, the deaths),
  guards 76, setters 57, gallium-serve 270, gallium-caps 799, the check's mine10 24 + 3 + 3, the older ported lists
  (mine9 against the whole suite 4 of 4); gallium-flags 916 of 916 at 94ed5aefb (flat.c and flat.rs unchanged since).
  cargo-mutants over the generator's lines changed since 94ed5aefb: 60 caught, 0 missed.

## Run 27: the check of c43885cc5 held; the resources served, and what Mesa leaves behind freed (2026-12-02, logs wcontainers-scratch/orchestrator/cloud/logs/gac-x/)

His main is still c92aa9f65 (no merge needed); no owner interface file differs from it. MEASURED on ARM64, Mesa 26.3.1.
- **The resources (AC8 step 2, 37 of 100 planned pointers served).** `resource_create` copies Mesa's template by value
  (flat.c's `wc_flat_pipe_resource_from`, refused past a bit-field's width) and the implementation's resource is kept by
  the glue's one handle (`Served.resources`, a `Map<Arc<Resource>>`, ending after the contexts and before the screen).
  C makes Mesa's `pipe_resource` from the template with Mesa's count at one reference, this screen, and no next plane
  or client heap, and keeps the key beside it. `resource_destroy` (Mesa's last reference let go, u_inlines.h:183) lets
  go of the glue's handle whoever else holds one (`Map::remove`); the resource ends with its last handle, its drop
  guarded. A release through a screen that never made the resource is refused and C frees nothing.
- **What Mesa leaves behind is freed.** Found by this run's own "left" case under LeakSanitizer: a resource never let go
  of left serve.c's part (128 bytes) after the screen's end. Each screen now holds a list of what C made for it
  (contexts and resources), under a lock held only while a link goes in or out; a context or resource let go of leaves
  the list, and the screen's end frees what is left. A context left behind is now tested too.
- **serve.c's allocations can be refused** (`wc_gallium_refuse_allocation`, a test's only): a screen, a context or a
  resource whose allocation is refused gives Mesa none, asks the implementation nothing and leaves nothing. This reached
  `serve`'s "no screen" branch, which nothing reached before. `wc_screen_create`'s check of a table that is none, which
  Rust never passes, is gone.
- **The recording can refuse objects** (`Answers.objects`), for a refused resource; a panicking resource_create too.
- **Every served test that calls C runs in a process of its own**, ended at 60 s (a hang, as a lock never let go of,
  fails by the test's name), so each plant is caught by a named test, never by the test binary's status alone. The plant
  runner ends a run's whole process group at its limit.
- Tests: served 18 (5 new: resources as templated, many threads, elsewhere, refused allocations, refused resource),
  lib 8 (`resources_let_go_once`: keys not held, templates past each width, one release only).
- Lists at 87d35c172, each plant alone, all caught by name, 0 by status: resources 122 (new), readers 78, run 26's 156,
  guards 78, setters 57, gallium-serve 268 (2 ported into the resources list), the older ported lists, the check's
  mine10 24 + 3 + 3, gallium-caps 799, gallium-flags 916, gallium-cleanup 2.
- cargo-mutants 27.1.0 over the generator's lines changed since c43885cc5: 55 caught, 0 missed (3f9e6a36f). Its one
  miss at 87d35c172 (a release's structure looked up with a default that hid the lookup) is gone: a release names its
  structure.
- **Linter, the summaries the last runs added.** Every doc comment the summary rules reported in the files runs 25 to 27
  wrote now has a first paragraph of one sentence on one line (a tool in the evidence split 28; 15 were written by
  hand). gallium direct 2,355 -> 2,278 (summary_not_one_line 51 at dfc4c6ce2, 45 now), recording 717 -> 710,
  mesa-compiler 2,009 -> 2,005, opengl-es 1,976 -> 1,975. What is left of the added findings is magic_literal and
  public_outside_interface: the templates' numbers (a template is linted as code; the file it writes, a test, is not)
  and the recording's public items the direct crate's tests use (the owner's question 4 and the crate's shape).

## The merge of graphics-layout (asked for AC4): stopped

2026-11-26: the nine interface files are written for the orchestrator, one diff each with three lines of context, in
wcontainers-scratch/graphics-api-crates/graphics-layout-interface-changes/. MEASURED (`git diff` of the merge base
e9fff41e3, graphics-layout 97e1daafe and his main ac696ea19): six of the nine (icmp-sockets, raw-sockets, system,
tcp-sockets, udp-sockets, volatile-bytes) are already on his main exactly as graphics-layout has them, so the merge
changes nothing in them; three are new interface files his main does not have: shader-converters (+140), win32 (+128),
test-window (+26).

`git merge-tree` of the track against origin's graphics-layout (97e1daafe): 97 conflicting files (shaders 25,
wcontainers-shaders 13, shader-converters 13, opengl 8, nir 4, direct3d-12 4, ...). Since the merge base e9fff41e3,
graphics-layout changes 10 of the owner's interface files (MEASURED `git diff --stat`): shader-converters (+140),
win32 (+128), test-window (+26), system (+8), tcp-sockets (+8), icmp-sockets and raw-sockets (8 changed lines each),
udp-sockets (+4), volatile-bytes (+6). A normal merge carries those into his interface files, which this run may not
change; the merge waits on the owner taking (or refusing) those interface changes first. No generated crate is in
crates/ yet, so no file has both sides. Hand-written pieces the generated crates must absorb (lines naming unsafe on
graphics-layout): directx 1,056 (src/com/device.rs 84, context.rs 45, mod.rs 35; examples own_* ; tests/com.rs 68),
direct3d-12 498 (examples/directx 316, examples/check 169), graphics-test 321 (src/d3d11, src/d3d12), graphics-test-
forward 190 (census.rs 151, clock.rs 13), opengl 357, gpu-webgl 164, nir 115.

## Scope added 2026-11-25 (the orchestrator's ruling)

## Run 28: the check of 4bb9c8322 held; the sampler views and the framebuffer served (2026-12-02, logs wcontainers-scratch/orchestrator/cloud/logs/gac-y*/, evidence graphics-api-crates/r28/)

His main is still c92aa9f65 (no merge needed); no owner interface file differs from it (34 folders hold a
crates/*/interface.rs; the 35 counted before took in crates/nir/tests/corpus/interface.rs, a test corpus). MEASURED on
ARM64, Mesa 26.3.1, at 4150454ef.
- **The sampler views (42 of 100 planned pointers served).** `create_sampler_view` copies Mesa's template by value; its
  union carries the one member the view selects (`tex2d_from_buf` where `is_tex2d_from_buf`, `buf` for a buffer, else
  `tex`), the others zero, as the trait says. The resource viewed is lent by the glue's handle (none held refuses). C
  makes Mesa's `pipe_sampler_view` with Mesa's count at one, a reference of the resource (as llvmpipe's driver does) and
  this context. `sampler_view_destroy` lets go of the glue's handle and then of C's reference of the resource, which
  at zero lets the resource go too. `sampler_view_release` is C's alone (u_default_sampler_view_release).
  `set_sampler_views` refuses lists past PIPE_MAX_SHADER_SAMPLER_VIEWS, counting the slots unbound after them.
- **The framebuffer.** `set_framebuffer_state` names resources: flat.c names each by the key C keeps beside Mesa's
  object (`wc_key_of_resource`), `Served::held` lends what the glue holds, and the owned value naming one not held is
  refused.
- **The check's non-blocking item.** `Map::remove` is now told from `take`: a unit test lets go of a resource while a
  call holds the glue's handle (answered 1, the resource ends with the call's handle), and a plant of take's rule in
  `remove` is caught. A view and a resource the implementation keeps outlive Mesa's last references.
- **Tests.** Served 24 (6 new), lib 11 (3 new), the generator's unit tests pass. Plants, each alone, all caught by a named test:
  views 189, framebuffer 93, resources (ported) 122, cleanup 3, the generated flag plants of both 22. cargo-mutants
  over the generator lines changed since 4bb9c8322: 78 caught, 0 missed (3 unviable).
- **Linter** (here against 4bb9c8322): gallium direct 2,283 -> 2,321, recording 710 -> 712, the others unchanged. Of the
  288 findings added, 259 are magic_literal and public_outside_interface (test values in templates, the recording's and
  the keys' public items); 8 summary findings of the framebuffer's new text are left, the views' were fixed.

## Run 29: the check of b7303b04d did not hold; its three survivors and their class fixed (2026-12-02, logs wcontainers-scratch/orchestrator/cloud/logs/gac-z*/, evidence graphics-api-crates/r29/)

His main 27a4e47dc merged (two small commits: an extendable volatile-bytes subtrait, two error enums); no owner interface
file differs from it (34). MEASURED on ARM64, Mesa 26.3.1, at a4e4dedb1.
- **Every bound of serve.c over guest values is tested term by term.** A new served run (`slot bounds`) gives 100 lists
  through `wc_caller_slots`: for samplers, scissors, viewports, sampler views (start + count + unbind) and vertex
  elements (count), each term in turn at 0, at the bound, one past it and where a 32-bit sum wraps, the others 1 then 0.
  Each list must be refused, or reach the implementation exactly as given, as the unwrapped sum says.
- **bind_sampler_states now bounds its first slot** (start_slot + count at most PIPE_MAX_SAMPLERS), as the other lists
  at slots do; before, a first slot of any value reached the implementation.
- **A view let go of while a call holds it** answers 1 and ends with the call's handle (`remove`, not `take`).
- **The union's rule order**: a view flagged `tex2d_from_buf` whose target is a buffer carries `tex2d_from_buf`
  (p_state.h:510), stated by a new served run.
- **Counts of a structure's own array** (a rule table, COUNTS): a framebuffer counting more than its 8 color buffers is
  refused.
- **Tests.** Served 26, lib 12, also under AddressSanitizer and 3 more times. Plants, each alone, all caught by a named
  test: run 29's 47 (the check's V01, V02 and V03 among them), views 189, framebuffer 93, resources 122, cleanup 3,
  flags 22. cargo-mutants: the generator lines changed since b7303b04d 23 of 23 caught; `counting` 2 caught, 1 unviable.
- **Linter** (against b7303b04d): gallium direct 2,321 -> 2,322; 75 findings added, 66 of them magic literals of the
  new test values; one long comment, two restated literals and two constants defined twice (template and copy) left.

## Run 30: the check of 59ace3adc held; the programs of each stage served (2026-12-03, logs wcontainers-scratch/orchestrator/cloud/logs/gac-y*/, evidence graphics-api-crates/r30/)

His main 850e27cfe merged (the capability table's constructor and failure types, the channel and memory capability
table interfaces); no owner interface file differs from it. MEASURED on ARM64, Mesa 26.3.1, at 6dd85534e.
- **The programs (AC8 step 2, 60 of 100 planned pointers served).** create, bind and delete of the vertex, fragment,
  geometry, tessellation control, tessellation evaluation and compute stages. Mesa gives a driver its own `nir_shader`
  (p_state.h:300, "the driver takes ownership"). serve.c refuses no structure, a form other than NIR (nothing freed: the
  program is not the driver's) and no program, and gives back (`ralloc_free`) a program of another stage. Rust takes the
  program first as the Mesa compiler bridge's received program of its stage (`Received::taking`, a marked constructor
  in mesa-compiler's direct crate), so a refusal after it, or a panic, gives it back as it drops. The plain data beside it
  is copied as the other states; a count of streamed outputs past its 128 is refused (COUNTS). `Servable` now names the
  bridge as the compiler: Mesa's `nir_shader` is only ever the bridge's received program.
- **Tests.** Served runs: every stage's program made, bound, unbound and given back, the implementation receiving the
  very shader given; every refusal (no structure, TGSI, a form Mesa declares not, no program, each other stage, 129 and
  u32::MAX outputs) reaching nothing and leaving nothing; all 128 outputs, each numbered, taken as given; programs the
  implementation refuses or panics on; programs left behind dying with the screen in Served's order. Unit tests: every
  maker on a screen not served and a context not held gives the program back; each streamed output bit-field and the flag
  past its width refused.
- **The check's non-blocking items.** The slot bounds' lists now try the other terms at every pattern of 1 and 0, each
  list once (95 lists): every bound term plant (30) is caught by the slot bounds' test alone, among them "count term
  dropped from the start guard" of set_sampler_views; the 3 left are null-list guards, caught by the other tests.
- Plants at 6dd85534e, each alone, all caught by a named test: run 30's 192, run 29's 47, the cleanup list 9 (6 new
  `ralloc_free`), the programs' flags 14. cargo-mutants over the generator lines changed since 59ace3adc: 71 of 71 caught.
- **Linter** (against 59ace3adc): gallium direct 2,322 -> 2,380, mesa-compiler 2,005 -> 2,006, the others unchanged.
  197 findings added: 159 magic literals (test values), 14 restated literals (`caller.c` in reasons), 12 public items
  and `Servable` (the crate's shape: the owner's question 4), 6 number constants without a link, 5 constants defined
  twice (template and copy).

Next in AC8 step 2 (after run 34 served the blits, the queries, the fences and buffer_subdata): the other transfers
(the mappings, texture_subdata), the clears, the buffers and images bound, launch_grid, generate_mipmap and
flush_frontbuffer. Waits on nothing.

## Run 31: the check of bb8fed90b did not hold; every taking method and every wide copy tested (2026-12-03, logs wcontainers-scratch/orchestrator/cloud/logs/gac-z*/, evidence graphics-api-crates/r31/)

His main is still 850e27cfe; no owner interface file differs from it. MEASURED on ARM64, Mesa 26.3.1, at 4e8ed4865 (the
crates) and 40cfaf868 (the generator; the crates are the same there).
- **No deleter was tested with a context not held.** Each of the eleven deleters now has a generated unit test: a
  screen not served, a context not held, a state not held, none, and a state another call holds are each refused,
  reaching no implementation, ending nothing, and leaving both states held at their keys; with every key held the
  implementation receives the very state of its key, which alone leaves the map. The class: the screen's and the
  context's destroy and the resource's and the sampler view's release are tested with each key not held, the refusal
  (0) and every map unchanged stated; registry.rs's `Map::take`, `Map::remove` and `take_screen` are tested with a key
  not held, an object another call holds and a screen of another type.
- **Copies tested only with values that fit a narrower type.** The filling now gives every number wider than a byte a
  value past every narrower C type (2^8 past 8 bits, 2^16 past 16, 2^32 past 32; a whole number's below its sign bit),
  and the hand-written framebuffer and sampler view values are past them too (an ASTC format, 260, for the view's 12-bit
  format). A count of streamed outputs of 65,664, which a copy through 8 or 16 bits would read as 128, is refused.
- Plants at 4e8ed4865, each alone, all caught by a named test: every method taking a key out 22 (the check's K13 and F01
  to F07 among them), every copy of a field wider than a byte through the next narrower type 193 (the check's K08, F08
  and F09 among them), run 30's 192, run 29's 47, the cleanup list 9, the programs' flags 14, the capabilities list 799.
  The slot bounds' list against its test alone: 30 of 33, the 3 null-list guards caught by run 29's list.
  cargo-mutants at 40cfaf868: the generator lines changed since bb8fed90b 54 caught of 54 viable; registry.rs whole
  15 caught of 15 viable.
- **Linter** (against bb8fed90b): gallium direct 2,380 -> 2,423 (the new tests' literals and summaries), the others
  unchanged.

## Run 32: the check of 3bb83e8c3 held; draw_vbo served, the first client memory copied (2026-12-04, logs wcontainers-scratch/orchestrator/cloud/logs/gac-y*/, evidence graphics-api-crates/r32/)

His main is still 850e27cfe; no owner interface file differs from it. MEASURED on ARM64, Mesa 26.3.1, at 7ef4e1ef0.
- **draw_vbo (AC8 step 2, 61 of 100 planned pointers served).** C copies each input once before it reads it and decides
  only from its copies: Mesa's draw structure first (its index union: no member where index_size is 0, `user` where
  has_user_indices, else `resource`, the conditions read from the copy), then each draw of the list into one allocation
  of its own, then the user indices from index 0 to the furthest end times index_size into another. Refused: no draw
  structure, no list or an empty one, an index size other than 0, 1, 2 or 4, user indices at no address or of which
  none is read, and any draw whose end (start + count) passes 2^32 - 1, summed without wrapping. The length cannot wrap
  a size_t (a static assertion: 4 times 2^32 - 1). Rust lends both copies for the call (two marked `from_raw_parts` over
  serve.c's own allocations), holds the indices as the client memory the draw names (`Keys::memory`, with their length),
  and lends the index buffer and the indirect draw's resources by the glue's handles; a stream output target, which the
  glue holds no map of yet, is named by Mesa's address, which no map holds, so the draw is refused.
- **Tests.** Served: 31 draws through the hostile caller (12 reach the implementation exactly as given: not indexed with
  the index union never read, both values of each flag, by a resource, user indices of 1, 2 and 4 bytes with the first,
  a middle and the last draw furthest and no byte more, ends at 2^32 - 1, indirect draws, 300 draws; 19 refused, each
  bound at it and past it, a wrapping end in the first, a middle and the last draw); each of the two allocations
  refused, and a draw with no user indices not refused by the second; a panicking draw. Unit: each key not held, each
  flag at 2, a bit-field past its width, an indirect draw not given never looked at.
- **The check's non-blocking items.** Shield::drop is now reached by a unit test (a value whose drop panics, dropped
  once, its panic kept): cargo-mutants over registry.rs, 15 caught of 15 viable. Every whole number of 16 bits or more
  that is not a bit-field nor a count is now filled with its sign bit (an unsigned one's top bit set, a signed one
  negated; a declared value by its carrier), and the hand-written framebuffer and view values carry it too; a plant
  list makes every such copy in flat.c wrong only at its sign bit. pipe_draw_info.mode is one byte in Mesa (MEASURED:
  sizeof 1 with Mesa's HAVE_FUNC_ATTRIBUTE_PACKED), so no plant is made past its eighth bit.
- Plants at 7ef4e1ef0, each alone, all caught by a named test: draw_vbo's glue 126, its frees 2, sign bits 191, run 31's
  taking 22 and widths 206, run 30's 192, run 29's 47 (its union text read from the copy), cleanup 12, the flags of the
  draws' and the programs' data 56, the capabilities 799; the slot bounds' list against its test alone 30 of 33 (the
  same 3 null-list guards, caught by run 29's list). cargo-mutants: the generator lines changed since 3bb83e8c3, 74
  caught of 74 viable.
- **Linter** (against 3bb83e8c3): gallium direct 2,423 -> 2,432, the others unchanged; every summary finding the new
  comments added is fixed.

## Run 33: the check of 5dc35ac62 did not hold; draw lengths asked in full, stream output targets served (2026-12-04, logs wcontainers-scratch/orchestrator/cloud/logs/gac-z*/, evidence graphics-api-crates/r33/)

His main is still 850e27cfe; no owner interface file differs from it. MEASURED on ARM64, Mesa 26.3.1, at a3cc5157f.
- **The check's blocking item: the user-index length where 32 bits wrap.** serve.c keeps the count and the size of the
  allocation a test refused (`wc_gallium_refused_count`, `wc_gallium_refused_size`), so a test states a length past 32
  bits asked in full without the memory it names. Served test `draw_lengths_asked_in_full_where_32_bits_would_wrap`:
  the draw list at the last count of 12-byte draws that fits 32 bits, the first past it and u32::MAX; the user indices
  of 4 and 2 bytes one end below, at and one past the end where the length reaches 2^32, and u32::MAX for 4, 2 and 1
  bytes, each end a sum of a start and a count. Each allocation is refused, nothing reaches the implementation, and
  the bytes asked are the case's. A size_t product cannot wrap (each term is of 32 bits; static assertions for both
  lengths), and the largest of each is given. The check's plant D01 is caught by it.
- **Every product and sum of client counts in serve.c, one plant each** (22, all caught): the user-index length and the
  list length each made in 32 bits (truncated, or of 32-bit terms) or without a term; the end summed wrapping, in 64
  bits one past its bound, or without a term; each slot guard's sum written as a plain sum that wraps; the hook's
  record and reset.
- **Stream output targets (AC8 step 2, 64 of 100 planned pointers served).** create_stream_output_target: C makes
  Mesa's target (one reference, a reference of the resource, the context, the range) once the implementation made its
  own, which Rust holds by the glue's handle; a resource not held is refused. stream_output_target_destroy: Mesa's last
  reference let go, as a sampler view's. set_stream_output_targets: refused past PIPE_MAX_SO_BUFFERS, or with a count and
  no list or no offsets; C copies the keys and the offsets, the count of each, into arrays of its own, which Rust lends
  (two marked `from_raw_parts`), so no slot past the count crosses. A target of another screen in any slot refuses the
  list. draw_vbo's `count_from_stream_output` is now lent like the other objects; the generator's list of kinds not
  held is empty and removed.
- **Tests.** Served: targets made, as a driver makes them, bound (10 lists: 4 reach the implementation as given, 6
  refused), let go of, and through another screen's context left alive; the implementation refusing, panicking, and the
  allocation refused. Draws: an indirect draw counted by a held target reaches the implementation with it (13
  accepted, 19 refused). Unit: each key not held, the lists lent to their count.
- **The check's non-blocking items.** The indices are still copied from index 0: the trait promises them from index 0
  (st/mesa's indices are numbered from the buffer's start), and lending them without a copy is the owner's question 2;
  a later cost. The memory key's length is a label the copy carries; the copy is lent whole. The relative diff is used
  for cargo-mutants. The four differing interface files are this track's own generated ones.
- Plants at a3cc5157f, each alone after an unplanted pass, all caught by a named test: the targets' glue 62, the
  products and sums 22, draw_vbo's glue 127, its frees 2, sign bits 191, run 31's taking 22 and widths 206, run 30's
  192, run 29's 47, cleanup 13, the draws' and programs' flags 56, the capabilities 799; the slot bounds' list against
  its test alone 30 of 33 (the same 3 null-list guards, caught by run 29's list). cargo-mutants: the generator lines
  changed since 5dc35ac62, 36 caught of 36 viable; registry.rs 15 of 15.
- **Linter** (against 5dc35ac62): gallium direct 2,432 -> 2,441; every summary and comment finding the new code added is
  fixed. Left: test-value literals, constants defined in both a template and its copy, the public lists (question 4).


## Run 34: the check of dbb5dd1ce held; lists lent at their count, blits, queries, fences and buffer data served (2026-12-04, logs wcontainers-scratch/orchestrator/cloud/logs/gac-y*/, evidence graphics-api-crates/r34/)

His main is still 6f964f331; no owner interface file differs from it. Built with his staged volatile-bytes
implementations applied to the working copy only (never committed). MEASURED on ARM64, Mesa 26.3.1, at d83bd5803.
- **The check's non-blocking item: every bounded list lent at its count.** bind_sampler_states,
  create_vertex_elements_state, set_scissor_states, set_viewport_states and set_sampler_views now cross as C's own
  array written for exactly the count, which Rust lends at the count (one marked `from_raw_parts` each), as the stream
  output targets do. No fixed by-value list and no memset is left in serve.c; no slot past the count crosses. A count
  of sampler views past 32 bits is refused before anything is lent. bind_sampler_states given no list, and a slot of
  none between two samplers, are now tried.
- **Blits (AC8 step 2).** blit: Mesa's structure copied, its resources held for the call as a framebuffer's; its
  window rectangles counted (COUNTS: past 8 refused, also at 2^16 + 8 and 2^31 + 8). resource_copy_region and
  flush_resource: a new general form, `Served::Reads`, a call of objects, numbers, declared values, structures and
  client bytes in Mesa's order (C refuses an object or a structure not given; Rust lends each object by the glue's
  handle).
- **Queries.** One key for a query's life, held as the kind it is now (`HeldQuery`: made or ended, active, only
  ended); a begin or an end takes it out, hands it on by value and puts what comes back at the same key (`Map::put`).
  A timestamp and a finished query are made only-ended. A result is copied whole into serve.c's own union (one marked
  copy) and reaches Mesa's only where ready. A call on another kind answers false and changes nothing.
- **Fences.** C's `struct wc_fence` is Mesa's pipe_fence_handle: Mesa's count kept by C, the glue's handle let go at
  zero, then C's fence freed. A flush asks a fence only where Mesa does; its old fence is let go first.
- **buffer_subdata (the first transfer).** The client's bytes copied once by C (a length with no bytes refused) and
  lent; a test changes the client's bytes while the implementation is called (the recording's new `during`), and the
  change never reaches it.
- **Served: 77 of 100 planned pointers.** Tests: served 40, unit 37, each new pointer through the hostile caller
  (and the implementation panicking at each call) and called directly.
- Plants at d83bd5803, each alone after an unplanted pass, all caught: the lists 76, the blit 84, the reads 46, the
  queries 67, the fences 43, buffer_subdata 22, the blit's and the box's widths 33, signs 33 and flags 16, run 29's
  47, the cleanup list 14; the slot bounds' list against its test alone 30 of 33 (the same 3 null-list guards, caught
  by run 29's list). One lists plant is caught by AddressSanitizer's report, not a test's name. cargo-mutants: the
  generator lines changed since dbb5dd1ce 60 caught of 60 viable; registry.rs 16 of 16.
- **Linter** (against dbb5dd1ce): gallium direct 2,441 -> 2,460, the recording 712 -> 720, the others unchanged; every
  summary and comment finding the run's text added is fixed. Left: test-value literals, `caller.c` in reasons,
  constants defined in a template and its copy, test numbers without a link, the public items (question 4).
- **Two branches no flow reached were removed** (found by plants): fence_reference's guard of a fence set to itself
  (the fence given is now counted first), and C asking Rust whether a fence it lets go was held (always so).


This track owns every outside graphics API crate, including the OpenGL ES and EGL calls of the WebGL native route
(glow over ANGLE, crates/gpu-webgl) and the Mesa compiler calls of the shader path (crates/nir's bridge). They are
milestones AC10 (OpenGL ES and EGL) and AC11 (the Mesa compiler), after Direct3D 12. The implementations track uses
these traits and writes no glue.

## Run 35: the check of e860e7c2f did not hold; every hook and injection now stated to have run (2026-12-04, logs wcontainers-scratch/graphics-api-crates/r35/logs/, evidence graphics-api-crates/r35/)

The check's W01 (the recording's `Log::during` never calling its hook) survived, and hid a real bug (U01: buffer_subdata
lending Mesa's bytes, not C's copy). Fixed, then the same class looked for in every test of the track.

- The hook is given the number of calls recorded before its method, and is called only in methods the glue lends
  client bytes (`gallium_serve::lending_client_bytes`; buffer_subdata today). The subdata run states the hook's calls
  (the three buffer_subdata calls, each before its record) and the client's bytes after the calls (all 0xee).
- The recording counts the calls it panicked at (`Log::panicked_calls`); every hostile recording's run states its
  count (15 sites). Before, a void call panicking left the same log as one not panicking.
- The recording numbers its contexts; a fence wait shows which context it got (a unit test waits through the second).
- The draws asking the second allocation refused state the refusal (the next draw's list is refused); the ES stand-in
  states its hold of eglMakeCurrent, its release before the limit, and the client extensions it named.
- The recording's plant list is generated (`<out>/plants/gallium-recording.txt`, 7 plants).

MEASURED at 28a88bfff (job gac-z/20261204-193447-100352, exit 0; gac-zm/20261204-193507-103441, exit 0): REPORT SAME x3;
every track test, clippy, ASan with leaks, served x3: status 0. Plants, each alone after an unplanted pass: recording
7/7, hostile recordings 15/15, refusals and the hook 12/12, ES ways 13/13, the wrong context 1/1, run 34's subdata
22/22. U01 alone and with each recording plant: 8/8 caught. cargo-mutants on the generator's diff: 19 caught, 0 missed,
2 unviable; registry.rs 16 caught, 0 missed, 18 unviable. Unsafe: gallium direct 113 -> 114 lines and marks (the test's
reader of the client's bytes); the rest unchanged.

## Run 36: the check of 28a88bfff did not hold; the EGL hold stated by the release's own text (2026-12-05, logs wcontainers-scratch/graphics-api-crates/r36/logs/, evidence graphics-api-crates/r36/)

His main 158bf240f merged first (7f69d250a); volatile-bytes, channel and capability-table equal his main, so no local
volatile-bytes patch is used any more.

- The check's E01 (the hold of eglMakeCurrent never waiting) survived: the stand-in marked the hold ended whenever its
  wait loop ended. Now the stand-in waits for the file `release` with no limit and logs `  held until` and the text
  the test wrote in it, which only a hold the release ended can log. The test states the lines in order:
  eglMakeCurrent, `  held until released by the test`, its answer, and only then eglDestroySurface. The check's X01
  (destroy_surface taking the reading gate) is caught alone and with each of the hold's 8 plants.
- The check's P11: caller.c's reader of the client's bytes had a branch no test reaches; it now copies all of them,
  with no branch.
- flush_frontbuffer's boxes: Mesa passes `nboxes` of them (p_screen.h:383 to 389, drisw.c:173); the trait took one
  box and dropped the count. The rule for a box Mesa does not mark const is gone; the boxes are a counted list
  (`subbox: &[PipeBox]`).
- check-output.sh keeps only his pointer crate of volatile-bytes (his new reservation crate names crates not copied).

MEASURED at 6afb07acb (jobs gac-y/20261205-011040-931319 and gac-yg/20261205-011133-978183, exit 0): REPORT SAME x3;
every track test, clippy, ASan with leaks, served x3, ES arguments x3: status 0. Plants, each alone after an unplanted
pass: hold 8/8, client copy 4/4, recording 7/7, hostile recordings 15/15, refusals 12/12, ES ways 12/12, the wrong
context 1/1, run 34's subdata 22/22, boxes 2/2. X01 with each hold plant, 3 rounds: 8/8 each. U01 with each recording
plant: 7/7. Unsafe lines and marks unchanged in every crate.

Not built: the Direct3D 11 slice and glue sets do not compile on his main's VolatileBytes (`write`, `read_to`,
`write_from` are no longer members; `read_array_at` is new). Their hook tests (the release attacks, the meddler's
callbacks, the hostile lies) were made to state what their hooks did (evidence r36/d3d11-hooks.patch) but cannot run
until that glue is moved onto his VolatileBytes.

## Run 37: the check of e187794ab held; Direct3D 11 and DXGI glue on his main's VolatileBytes (2026-12-05, logs wcontainers-scratch/graphics-api-crates/r37/logs/, evidence graphics-api-crates/r37/)

His main is still 158bf240f (fetched from his checkout; already merged). volatile-bytes, channel and capability-table
equal his main; no interface.rs of his changed.

**The check's non-blocking items.**
- R01, R02 (the recording's flush_frontbuffer, reached by nothing): still open; they wait on AC8 step 2.
- G01 (a direct eglMakeCurrent without its reading gate passed): the hold test now runs twice, through a binding and
  through a direct `make_current`; G01 and G03 are both caught.
- The Direct3D 11 and DXGI glue: moved (below).
- check-output.sh now exits 1 when any step fails, and its generator step runs the unit tests and the census only
  (the written sets' tests need inputs it does not have). It also built neither the harness nor the C caller on the
  machine: `compgen` is missing from the machine's bash; it uses `ls` now.
- arguments.rs: the zero byte is written `b"\0"`.
- cargo-mutants runs `--in-diff` against e187794ab, the last checked tip.

**The move.** The general form: every lending is a `VolatileBytesMut` its holder owns.
- Bytes out (BytesOut, BytesOutCounted): `&mut impl VolatileBytesMut`; the serving glue lends the C side's bytes
  mutably; the calling glue asks `len` once and `write`s once, as before.
- A Map's bytes: `type Mapped: VolatileBytesMut`. The serving glue owns the implementation's Mapped until Unmap; it
  fills its shadow by one `read` into a buffer of ours (the whole buffer goes in, whatever count is answered) and
  writes back by one `write`. His `copy_from` joins two views of one type only, so it is not used between a Mapped and
  the shadow.
- The calling glue's ForeignLent keeps its length after the revoke (his trait says the length never changes): a clone a
  caller still holds then reaches a copy of the bytes as they were at Unmap, never the system's memory; a revoke of
  the glue's only handle copies nothing.
- Every honest byte double (ForeignLent before and after a revoke, the suite's, the recorder's, the front's, the toy's)
  runs his conformance tests (crates/volatile-bytes/conformance). The lying doubles implement the methods the glue
  asks; the rest count as never asked. The liar's Map lends the front's memory.
- The hostile drive checks every call with caller's bytes out: written back once, only on success, with what the
  implementation wrote (21 calls in the whole set, 1 in the slice, 0 wrong). The recorder answers a status method's
  structure out, so GetFramePointerShape now succeeds and its bytes are checked.
- The lies tests state that every lie told panicked, re-entered or blocked (counted by the panic hook, a re-entry
  counter and the gate).
- tests/windows.rs holds both sets by an FNV-1a hash of every file (reports/direct3d-11-written.txt) and checks that
  the mapping rule written equals MAPPING.md, which was stale (UnknownIn's text, the ExceptionLine row).
- The r36 hook patch is in: the release attacks and the meddler state their outcomes; GetDevice on the dead buffer
  writes null, as every refused call with an out pointer does.

MEASURED at 6e761cfd7 (job gac-x/20261205-115208-449219, exit 0; ARM64): both sets IDENTICAL twice, check, clippy,
clippy --all-targets 0; the slice's harness 50 of 50 (default and small-table); the whole set's 47 hostile tests and
probes and 17 recorded-bytes conformance tests, default and AddressSanitizer; lies and effects 24 of 24, default and
AddressSanitizer; conformance runs 9 of 9. Plants, each alone after an unplanted pass: Map and Unmap 7/7, bytes out
slice 2/2 and whole set 42/42, hooks and lies 11/11. Fuzzing under AddressSanitizer: the hostile set 3 seeds x 10M per
set and the C caller 3 seeds x 10M per set, 0 reports, 0 hangs. cargo-mutants (gac-xm/20261205-115219-451677): the
generator 59 caught, 0 missed; lent.rs, pointers.rs, front.rs, liar.rs 56 caught, 0 missed.
The slice's harness under AddressSanitizer at 6e761cfd7 (job gac-x/20261205-122912-1371232) ran with its C plain:
the zig-built, instrumented stand-ins stopped linking (`undefined reference to no symbol` in game.o's asan globals;
twice, also with a cleared target and caches of the job's own); with the C plain, 25 of 25 attack runs and 16 of 16
fuzz runs of 10M calls, 0 reports, 0 hangs, 0 promises broken. Instrumented, the same 16 runs passed at a4e8593c9
(gac-x/20261205-111240-3564664), whose glue and COM crate are the same.

Open: the slice's honest C caller run reaches 182 of the 185 reachable cases on ARM64 (IDXGIAdapter's EnumOutputs,
GetDesc and CheckInterfaceSupport not in its 40,000 calls) and fails, in the default build too; its 3 fuzz runs reach
all 185 with 0 reports. The cause is not found (INFERRED: the order of the run's objects). The whole set's honest run
passes (633 of 635).

## Run 38 (2026-12-05): lent bytes stated, the C caller on ARM64, flush_frontbuffer served

Code tip 12a8069f0 (pushed; his main 158bf240f merged). All MEASURED on ARM64 from fresh clones; logs in
wcontainers-scratch/graphics-api-crates/r38/logs/.

- **Lent bytes.** `Shadow::fill_from` and `empty_into` take their buffer from Rust's allocator (as the revoke does), so
  no branch is left that nothing reaches; `fill` and `contents` moved into the tests. New tests state the bytes: a
  short read (honest and lying) shows zeros past it, never an earlier lending's; a clear of 12,388 bytes zeroes every
  byte lent and none past; a block is lent only for its size class; a thread's spares go to the pool at its end;
  abandoned blocks go back oldest first past 64 MiB; a revoke of the only handle lets go of what it keeps; empty_into
  writes every byte. The round trip states the same through both glues (short read, long discarding Map, a Mapped
  shorter than its description refused with its Unmap, a failed GetData leaving the caller's bytes, no bytes given
  as none, a half-written GetData giving zeros after).
- **The C caller on ARM64.** Bisected (ebf0983e9, where its reach check began, 335ab3758, 70be6250f, a10034f83,
  bce500bbd fail the same way; 81fef73c6 and e9b41259f do not build): it never passed on ARM64. The cause, measured: the
  slice's only way to a swap chain is the export D3D11CreateDeviceAndSwapChain, and the start phase stopped at the
  first object held, so seed 1 swept without a swap chain. The start phase now runs until an object is held as every
  interface an export hands out. Slice 185 of 192 three times, whole set 633 of 635.
- **The hostile drive** now also runs with every method given caller's bytes out failing after it wrote them, and
  states that the caller is given none (Y13 caught).
- **run-harness.sh** exits 1 when any run fails or a step runs none; the stand-ins keep each global's sanitizer
  record (`-fno-sanitize-address-globals-dead-stripping`), which fixes the instrumented link: 25 of 25 under
  AddressSanitizer.
- **AC8 step 2: flush_frontbuffer served** (78 of 100 pointers): `Served::Reads` on a screen pointer, with three
  argument kinds (a context or none, the frontend's handle as a u64, a counted list of structures C copies). R01 and R02
  caught.

Open: Y12 and Y15 (the whole set's Map length bound, GetData's null for no bytes) survive in the whole set: its honest
drive reaches no lending (a Mapped's length is asked 0 times, measured) and never passes no bytes; the slice's round
trip catches both (X12, X15).

## Run 39 (2026-12-05): counted lists stated at 0, 1 and 2 entries, Y12 and Y15 caught, texture_subdata served

His main aa6c3abcc merged (54c017e2b); crates/volatile-bytes, channel and capability-table equal his main. Logs and plant
lists in wcontainers-scratch/graphics-api-crates/r39/.

- **flush_frontbuffer given one box.** The unit test and caller.c's `wc_caller_frontbuffer` now give exactly one box (as
  drisw's copy-sub-buffer does) and state the box received; the check's H08 is caught.
- **Every counted list the Gallium glue serves** (bind_sampler_states, create_vertex_elements_state, the scissors and
  viewports, set_sampler_views, set_stream_output_targets, draw_vbo's draws and indices, buffer_subdata, flush_frontbuffer
  and texture_subdata) is given none, one and two entries with the outcome stated: the slot drive tries 0, 1 and 2 for
  each term (145 lists), draws of one and two user indices of a byte, buffer_subdata of one and of two bytes, an R8
  texture of one and two texels. `count-plants.py` (kept with the evidence) writes two plants for each list from the
  glue's own text: one entry taken as none, two as one, in serve.rs and in serve.c.
- **The same in the Direct3D 11 glue.** The hostile set's honest drive calls each method whose list the glue counts
  with lists of none, one and two entries, and each with optional bytes given and not; the hostile implementation notes
  the shape it receives and the drive states it (`in_check`). Six plants of the generated rules (each list of values and
  of objects read one as none and two as one by the serving glue; each count of the calling glue) are each caught.
- **Y12 and Y15 in the whole set.** A test maps a buffer with the implementation's bytes and pitches answered exactly
  (`answer_mapped`) and states the length lent: the description's, raised to the pitches, and refused (the
  implementation's Unmap called once) where the bytes are shorter or past the served bound. GetData given no bytes
  reaches the implementation with none.
- **AC8 step 2: texture_subdata served** (79 of 100 pointers). C reckons the bytes' length as Mesa's own texture_subdata
  reads them (util_copy_box: layers less one times the layer stride, rows of blocks less one times the stride, one row of
  blocks) from its copy of the box and the resource's format, refusing a format Mesa does not describe, a negative size,
  a stride past INT32_MAX, a length that wraps and a length with no bytes; it copies the bytes once. Tested in RGBA8,
  DXT1 and R8, panicking and with the client's bytes changing; one plant per guard, branch and argument (texture.txt,
  36, and the free under LeakSanitizer).

Measured on ARM64 from fresh clones (logs r39/logs/): at 92c84b480, Gallium's tests 39 + 5 + 42 passed in debug and in
release, clippy 0, regen REPORT SAME; plant lists mine38-front 8 of 9 (H05 equivalent, as the check found), the front's
16 of 17 and its leak 1 of 1, mine21c 8, counts 42, texture 36, texture-leak 1, gallium-recording 9, gallium-cleanup 14,
each caught. At 1aa65aee7 (the Direct3D 11 files as at the tip): check-output both sets 0, clippy on every target 0,
generator 91 + 3 (the held hashes), COM lib 45, round trip 35, the C caller's honest run 185 of 192 and 633 of 635,
harness 50 of 50, recorder hostile 64, lies 12 and effects 1 alone on each set, every conformance run 0; plants
mine37-glue2c 4 (Y12, Y15), lent 26, mine37-slice 17, mine37-glue 12, map 7, mine38-lent 14, mine38-glue 4,
mine38-caller 2, rules 6, each caught; cargo-mutants on the generator's changed lines 79 caught, 0 missed, 24 unviable.

Open: the slice harness no longer links under AddressSanitizer on the machine (`undefined reference to 'no symbol'` in
the stand-ins' fuzz.o, GNU ld 2.46), and the same at run 38's tip 12a8069f0, which linked there this morning: the
machine's toolchain, not this run's code (MEASURED, gac-x/20261205-212831-4153793).

## Run 40 (2026-12-06): every optional list driven and stated, C states every list it passes, four pointers served

His main 592448b52 merged (39f1326b8, the redone memory design); every file of his crates equals his main. Logs and plant
lists in wcontainers-scratch/graphics-api-crates/r40/.

- **Corrected from run 39.** Its line above, that the honest drive calls every method whose list the glue counts with
  none, one and two entries, was false: an `Option<&[T]>` input (an `_opt_` list taken as an Option, or a list under a
  keep value) was always passed as none, and 7 of check 39's 9 plants on those rules survived. Its open item, that the
  AddressSanitizer harness failed for the machine's toolchain, was wrong too: it failed while the disk was nearly full,
  and links and runs (25 of 25 below).
- **The honest drive** now passes every optional list none, and given with none, one and two entries; a list of objects
  gets an object at each even entry and none at each odd one, and the hostile implementation records which entries it
  received (`held=o-`). The drive states each shape, that a call shaped otherwise reaches wherever its base call
  reached, and that every optional list (the glue's own count, `OPTIONAL_LISTS`) was reached in all four shapes.
- **Found by it:** the serving glue refused a count of objects under a keep value (D3D11_KEEP_RENDER_TARGETS_AND_DEPTH_STENCIL,
  past its limit as a count), so OMSetRenderTargetsAndUnorderedAccessViews with a keep value never reached the
  implementation. Under a keep value the count is now none.
- **The C caller's shapes pass:** for every case taking a list the glue counts or optional bytes, C calls it with counts
  0, 1 and 2, arrays given and (where the header lets them be) null, and tells Rust the shape the implementation must
  have received; Rust checks it against what each hostile implementation the call reached received. It is the only test
  of a null `_opt_` object array of a count (n nulls), which no Rust caller can pass. It shares its start with a run.
- **texture_subdata's length** counts a block as util_format_get_blocksize does (a block of 0 bits, as the planar formats
  have, is a byte); cases with R8G8_B8G8_422 (2 by 1), ASTC 5x4, Y8_U8V8_420 and a stride of INT32_MAX state the length.
- **AC8 step 2: generate_mipmap, resource_release and clear served** (82 of 100 planned pointers). generate_mipmap answers
  a flag (`Served::Asks`: 2 true, 1 false, 0 refused; Mesa is given false for a refusal); resource_release lets a
  screen's resource go through its own screen, as pipe_resource_reference does; clear takes a byte, a double, a scissor
  given or not and a color's four words (`Arg::Byte`, `Double`, `Given`, `Color`).

Measured on ARM64 from fresh clones of pushed commits (logs r40/logs/):
- At cf418fd0f (bar-d-cf418.log), the Direct3D 11 bar whole: check-output both sets 0 and IDENTICAL, clippy on every
  target 0 for both sets, generator 91 + 3 (the held hashes), COM lib 45, round trip 35, the C caller's honest run 185 of
  192 and 633 of 635, its shapes pass 18 of 18 and 426 of 426 calls checked with 0 not as passed, harness 50 of 50,
  harness under AddressSanitizer 25 of 25 with 0 reports, harness lib 17, recorder hostile 64, lies 12 and effects 1
  alone on each set, every conformance run 0; plants mine37-glue2c 4, lent 26, mine37-slice 17, mine37-glue 12, map 7,
  mine38-lent 14, mine38-glue 4, mine38-caller 2, rules 7 (K1 the keep value's count), check 39's D01 to D09 9, each
  caught. The generator's own clippy failed there (a type and an argument count of this run's); 715844fb1 fixes both
  and writes the same sets (the held hashes).
- At 0cf4d8c8e (bar-g-0cf4d.log; the Gallium crates are the same at the tip): regen REPORT SAME, Gallium's tests 41 + 5 +
  45 passed in debug and in release, clippy 0; plants mine38-front 8 of 9 (H05, equivalent as before), front 16 of 17
  and front-leak 1 (F09), mine38-front-asan 1, mine21c 8, counts 42, texture 42, texture-leak 1, check 39's Gallium list
  13 (G14 is now the code; T37 plants it reversed), mipmap 20 (mipmap-0cf4d.log), release 6, clear 26,
  gallium-recording 9, gallium-cleanup 14, each caught.
- cargo-mutants 27.1.0 over the generator's lines changed since 96137b974, at cf418fd0f: 132 mutants, 103 caught, 0
  missed, 29 unviable (mut-cf418.log). One missed at 02b800b5f (an optional input the glue does not count given entries
  too: no such input in either set) was removed as reached by nothing.

Commit 02b800b5f's message has 11 words: counted by a command, but in the same command as the commit, which did not stop
on it. Every later commit is counted first and refused over 10.

## Run 41 (2026-12-06): check 40's items, AC8 step 2 to 87 of 100 (logs in wcontainers-scratch/graphics-api-crates/r41/)

His main e51fe2498 merged (32c9da823); every owner interface file and the data files beside them equal his main.
crates/processor-cores and the packages naming it were already absent from this branch (nothing to remove).

Check 40's items:
- **The keep guard that decided nothing is removed** (933aef92a): under a keep value an object list's count is 0, so the
  second `|| keep` never changed the result. Both Direct3D 11 sets are written anew (held hashes 5c46873fc0a032bc,
  559f64a32a3d67d9). The rules list's S3 now plants the line as it reads.
- **The AddressSanitizer step retries**: up to three attempts, each with zig caches of its own and a clean build, every
  attempt reported (the runner, outside the repository). At ff5b944d2 the first attempt passed: 25 of 25, 0 reports,
  0 "no symbol" lines.
- H05 stays equivalent (the flat box has Mesa's layout); F09 stays caught only under LeakSanitizer (front-leak).

AC8 step 2, five more pointers served (GALLIUM SERVED 87 of 100):
- **clear_render_target, clear_depth_stencil**: the surface (Mesa declares its pointer without `const`; a structure's
  argument now carries how Mesa declares it, `Declared`), and the render condition as a flag (`Arg::Flag`: a byte,
  refused past 1 in Rust).
- **launch_grid**: the grid, its two resources by the glue's handles. Its OpenCL globals are not carried (none from
  st/mesa), as the trait says.
- **set_vertex_buffers**: a list of a count. A user buffer selects no member the glue reads (a union rule,
  `is_user_buffer`): its memory is never read and it reaches the implementation with no resource. The trait's note says
  so (it said "refused", which no code did).
- **set_shader_buffers**: a list given or not of a count passed beside it (`Arg::GivenStructures`: none given unbinds),
  the stage a signed declared value (`Arg::SignedEnumerated`).

Measured on ARM64 from fresh clones of pushed commits:
- At 82325e997 (the tip): regen REPORT SAME for gallium, mesa-compiler and khronos; Gallium's tests 43 + 5 + 47 passed in
  debug and in release; clippy 0; the generator's clippy 0, its tests 91 + 3 (the held hashes). Plants: mine41-gallium
  150 (the three first pointers: each copy function's fields, each trampoline's arguments and guards, each Rust entry's
  arguments and guards, the grid's owned value), mine41b-gallium 50 (the two setters, with their allocation guards),
  counts 50, mine40-gallium 11, texture 42, mine39-gallium 13, mipmap 20, release 6, clear 26, mine21c 8,
  gallium-recording 9, gallium-cleanup 14, each caught; mine38-front 8 of 9 (H05), front 16 of 17 and front-leak 1 (F09).
  The rules list 7 of 7 (S3 as it now reads, K1).
- At ff5b944d2 (the Direct3D 11 sets are byte-identical at the tip, the held hashes): the Direct3D 11 bar whole:
  check-output both sets 0 and IDENTICAL, clippy 0 for both, COM lib 45, round trip 35, the C caller's honest run 185 of
  192 and 633 of 635, its shapes pass 18 and 426 calls with 0 not as passed, harness 50 of 50, under AddressSanitizer 25
  of 25 with 0 reports (attempt 1), harness lib 17, recorder hostile 64, lies 12 and effects 1 alone on each set, every
  conformance run 0; plants mine37-glue2c 4, lent 26, mine37-slice 17, mine37-glue 12, map 7, mine38-lent 14, mine38-glue
  4, mine38-caller 2, check 39's D01 to D09 9, check 40's E02 to E07 6 (E01 left out: its code is gone), each caught.
- cargo-mutants 27.1.0 over the generator's lines changed since e0e8abd30, at 07074193f (the generator's sources are the
  same at the tip): 67 mutants, 37 caught, 0 missed, 0 timeouts, 30 unviable.

## Run 42 (2026-12-06): check 41's items, AC8 step 2 to 89 of 100 (logs in wcontainers-scratch/graphics-api-crates/r42/)
Code tip 97e1af443 (pushed; his main e51fe2498 already merged, unchanged).
- **The AddressSanitizer link failure, found and fixed.** zig 0.16's clang sometimes wrote the stand-ins' fuzz.o with
  three records naming an undefined section where the good object names `.rodata.IID_IDXGISwapChain` (two objects only,
  by hash). 5 of 18 clean builds failed so. With `-fno-data-sections` (every global in one data section) 20 of 20 gave
  one object and linked. The bar's AddressSanitizer step is now one attempt, no retry.
- **Counting unsafe lines**: check 41's method (a TOML comment line is a comment). The one-line gap was each direct
  crate's Cargo.toml comment.
- **The recording's hook** now runs in every method lent a copy only a change shows: client bytes, a structure holding
  client memory, and a list whose flat copy has Mesa's own layout (`gallium_glue::mesa_layout`: flush_frontbuffer's
  boxes, draw_vbo's draws). Scribbled runs for the boxes, the draws and the constants state the original values and the
  hook's numbers.
- **set_constant_buffer**: `Arg::GivenMemory`, a structure given or not that holds client memory. C copies the memory
  once from its copy of the structure, `buffer_size` bytes from `user_buffer`'s start (Mesa's own reader,
  u_inlines.h:754; the generator said "from buffer_offset" before, which no reader does); Rust holds that copy as the
  memory the structure names. A length other than the structure's is refused.
- **get_sample_position**: Mesa's u_default_get_sample_position (the plan's MesaFills), set by serve.c; the direct crate
  now links Mesa's auxiliary library whenever Mesa is present. Tested against Direct3D's documented standard pattern.
- **Open, H05, M05, M10** (C passes Mesa's memory instead of its copy): Rust's entry turns every lent list and range
  into owned values before the implementation runs, so no value changes. The copy keeps Rust from forming a reference
  to memory Mesa's side may change. Next: a C-level test whose stub table scribbles before it reads.

Measured on ARM64 from fresh clones of pushed commits:
- At 97e1af443: regen REPORT SAME (all three); Gallium 44 + 5 + 49 passed in debug and in release; clippy 0; plants
  mine42-generic 23, mine42-leak 1, counts 52, gallium-recording 15, gallium-cleanup 14, mine41-gallium 150,
  mine41b-gallium 50, mine40-gallium 11, texture 42, mine39-gallium 13, mipmap 20, release 6, clear 26, mine21c 8,
  texture-leak 1, front-leak 1, mine38-front-asan 1, each caught; mine42-hand 7 of 11 (M04 caught by mine42-leak; H05,
  M05, M10 open), mine38-front 8 of 9 (H05), front 16 of 17 (F09, caught by front-leak). cargo-mutants over the
  generator's lines changed since 460b2fc74: 75 mutants, 73 caught, 0 missed, 2 unviable.
- At 0c78b93b8 (the tip changes only serve.rs's unit tests): gallium-flags 984 of 984, gallium-caps 799 of 799.
- At 460b2fc74: gallium-flags 984 of 984, gallium-caps 799 of 799 (check 41's item 4).
- At 0c78b93b8 (the Direct3D 11 sets; the tip changes only Gallium files): check-output both sets 0 and IDENTICAL,
  clippy 0 for both, generator clippy 0 and tests 92 + 3 (the held hashes, the slice's now d401f82bd9e8fe21), COM lib 45,
  round trip 35, C caller honest 185 of 192 and 633 of 635, shapes 18 and 426 calls with 0 not as passed, harness 50 of
  50, under AddressSanitizer 25 of 25 with 0 reports and 0 link failures on its one attempt, harness lib 17, recorder
  hostile 64, lies 12 and effects 1 alone on each set, every conformance run 0; plants mine37-glue2c 4, lent 26,
  mine37-slice 17, mine37-glue 12, map 7, mine38-lent 14, mine38-glue 4, mine38-caller 2, rules 7, D01 to D09 9, E02 to
  E07 6, each caught.

## Run 43 (2026-12-07): check 42's items, AC8 step 2 to 90 of 100 (logs in wcontainers-scratch/graphics-api-crates/r43/)

- Check 42's blocking item (M05, with M10 and H05): serve.c now runs under a stub table of C's own in the direct crate's
  hostile test (`every_copy_is_serve_c_s_own`). Each stub first writes 0xa5 over the client memory the call named, then
  notes what serve.c passed. Every list and range serve.c passes on is covered (14 cases, 22 plants: the constants, the
  draws and indices, the boxes, both subdata copies, vertex and shader buffers, scissors, viewports, vertex elements,
  sampler states, stream output keys and offsets, sampler views, shader images). Rust's table moved to a generated
  table.h, which serve.c and the stub table both include.
- Check 42's K08: the constant entry now holds the range its keys list, only where C copied its whole length.
- Check 42's K14: tests/linked.rs serves a screen in a build without the hostile feature. With the old gate back, that
  build's suite fails to link (the plant runner reports this as DID NOT BUILD).
- AC8 step 2: set_shader_images served (GALLIUM SERVED 90). Its union member is chosen as llvmpipe's lp_jit.c reads it:
  `tex` for a texture, `tex2d_from_buf` for a buffer with PIPE_IMAGE_ACCESS_TEX2D_FROM_BUFFER, else `buf`, and none
  without a resource. A union rule may now name an object's field (`*resource->target`).
- Left of AC8 step 2: the mapping group (buffer_map, buffer_unmap, the transfer vtable's three, texture_map,
  texture_unmap, transfer_flush_region, the two SameAs). Then the Gallium fuzzer, G4 and G9.

## Run 44 (2026-12-07): his volatile-bytes rule followed, check 43's items, AC8 step 2's mapping group (logs in wcontainers-scratch/graphics-api-crates/r44/)

- His main 18bee0e91 merged first (632a577dc). His 2026-12-06 volatile-bytes change: bounds are a `requires`, nothing
  is returned, a release build of his pointer view checks no bound. Every call this track makes now checks the length
  first: ForeignLent (the system's lent memory) cuts each read, write and copy to its own length (`fitting`); the C
  side's output bytes lent to an implementation are a new `CheckedBytes`, which cuts every call to the view (before,
  the implementation got his pointer view itself, which would now copy past the end); a shadow's fill, empty and clear
  are sized from the one `len` the glue asks. The test doubles (the harness's, the hostile and recording crates')
  follow the new signatures and keep their clamping. check-output.sh copies the repository crates the written ones
  name, and those they name in turn (his main added machine-owned), with the repository's lock.
- Check 43's blocking item 1 (the shader images' flags): the views now give single_layer_view and is_2d_view_of_3d
  different values, each way round; a texture's view has PIPE_IMAGE_ACCESS_TEX2D_FROM_BUFFER (still read as `tex`); the
  tex2d buffer view has the read and write bits too. C05, C06, C07, C10 and C16 are caught.
- Its siblings, every copy function of the track: a generated plain-copies test (`every_plain_copy_keeps_each_field_s_own_value`)
  fills each of the 16 structures of numbers and flags in 10 seeds (`filled_seeded`: from seed 1 each narrow field
  takes one bit of its own number, so any two differ in some seed) and checks flat.c's copy and flat.rs's owned value;
  the capabilities test runs 11 seeds the same way; the blit's six flags each take their own bit across three blits.
  Sibling plant lists (one plant per field: its value taken from a sibling instead): Gallium 1,308, the Mesa compiler's
  103, the Direct3D 11 codecs' per set.
- Check 43's blocking item 2 (the Direct3D 11 bar after the merge): fixed by the port above (lent.rs imported the old
  trait names; check-output.sh lacked machine-owned).
- Check 43's non-blocking item 2: a union's object condition now reads the object once (`read_resource`), the key and the
  member chosen from that one read, so a pointer Mesa changes meanwhile is never read twice.
- AC8 step 2, the mapping group: buffer_map and buffer_unmap, the transfer helper's transfer_map, transfer_unmap and
  transfer_flush_region (which Mesa's own texture_map, texture_unmap and transfer_flush_region call), served. C lends
  Mesa its own copy of the implementation's bytes and copies them once more before Rust reads them; the transfer holds
  a reference of its resource until its unmap. The helper's resource_create and resource_destroy (the plan's two
  SameAs) are reached by nothing (the helper calls them only from u_transfer_helper_resource_create, which the glue's
  screen does not use) and are left unset. GALLIUM SERVED 98 of 100, 2 reached by nothing.
- Also found and fixed: the Direct3D 11 codecs' sibling plants survived (the slice's 56 nearly all, the glue set's 61 of
  the first 64): a generated test now reads and writes back every field of every record set alone
  (`every_field_is_read_and_written_at_its_own_offset`); the Mesa compiler's tessellation cases gave each domain the
  spacing of its own number; a mapping of one byte is now tested; `read_text` has a test of its own (a mutant of
  MOST_TEXT_UNITS lived); the plan's two SameAs pointers and a check of them were reached by nothing and went.

Measured on ARM64 from fresh clones of pushed commits (logs and lists in wcontainers-scratch/graphics-api-crates/r44/):
- At 812eb640a and ac1b9f4fb (Gallium): regen REPORT SAME; Gallium 105 then 106 passed in debug and in release, the plain
  build and both clippy runs 0; plants all caught: mine43-check-r44 17 (C05, C06, C07, C10, C16 among them),
  mine44-images 51, mine44-mappings 120, mine44-mappings-asan 4, counts 62, mine43-copies 21, mine42-generic-r43 23,
  mine42-asan 1, mine42-leak 1, mine43-build 5, gallium-cleanup 15, gallium-recording 15, siblings-gallium-fix 1;
  mine42-hand-r43 7 of 8 (M04 by mine42-leak) and mine42-check-r43 13 of 14 (K14 fails to link without the feature,
  mine42-nohostile), as in run 43.
- At 4281e144c (flat.c and flat.rs as at the tip): siblings-gallium 1,306 of 1,308 caught, 2 did not build (one written
  again with a sibling of its own type and caught; point_size_fixed has no sibling of its owned type); gallium-flags 992.
- At 0220fbcca (Gallium as at the tip): gallium-caps 799, mine41-gallium 150, mine41b-gallium 50, mine40-gallium 11,
  mine38-front 9, mine38-front-asan 1, front 16 of 17 (F09 by front-leak, 1), mine21c 8, texture 42, texture-leak 1,
  mine39-gallium 13, mipmap 20, release 6, clear 26; siblings-mesa 102 of 103, the one left caught at c9fdd8a68 with the
  Mesa compiler's suite passing.
- At 3349ca3af (the Direct3D 11 sets): check-output both sets 0 and IDENTICAL, clippy 0 on every target of both, the
  generator's clippy 0 and tests 95 + 3 (the held hashes), COM lib 55, round trip 29, C caller honest 185 of 192 and 633
  of 635 reached, shapes 18 and 426 calls with 0 not as passed, harness 50 of 50 and under AddressSanitizer 25 of 25 with
  0 reports, harness lib 14, recorder hostile 61, lies 12 and effects 1 alone on each set, every conformance run 0, fuzz
  under AddressSanitizer one million calls in each of the six modes with 0 promises broken; plants: the codecs' siblings
  48 of 48 (slice) and 228 of 228 (glue), lent44 14, lent-r44 20, mine38-lent-r44 11, mine37-slice-r44 11,
  mine37-glue-r44 6, mine37-glue2c-r44 3, map 7, mine38-glue 4, mine38-caller 2, rules-r44 7.
- At 5f8d5663f (the pool tests' size classes, the last code change): both sets 0, IDENTICAL, clippy 0 on every target,
  the held hashes; COM lib 55 in debug and in release three times each; the lent lists as above, all caught.
- cargo-mutants 27.1.0 over every line of the generator this run changed (632a577dc to ac1b9f4fb, in three runs): 209 +
  9 + 59 mutants, 0 missed, 0 timeouts; over the two templates (lent.rs, pointers.rs) as the slice writes them, at 5f8d5663f:
  73, 59 caught, 0 missed, 2 timeouts (Shadow::clear's loop made endless), 12 unviable.
- Left: the Gallium fuzzer, G4 and G9 (each needs a whole context served, which the mapping group completes); AC4 (the
  orchestrator's join of this branch with graphics-api-crates-direct3d-layout); AC9 (the Windows desktop); shipping a
  DLL (his question 1). The fuzz here ran one million calls a mode, not AC2's ten million in three seeds.

## Run 45 (2026-12-08): his main of 2026-12-07 followed, check 44's items, the Gallium fuzzer, G4 and G9 (logs in wcontainers-scratch/graphics-api-crates/r45/)

- His main fec7cde45 merged first (57f5f4dfb). Of what it changed this track used one thing: `narrow` (now `slice`), at
  one place, the COM template's lent.rs (a shadow's view of its pool block). No reservation, no extendable bytes, no
  `combine`, `split_off` or `unsplit`, no allocation, core or kernel interface is used by this track (READ, `git grep`
  over the generator, its templates and harness and the Gallium, Mesa compiler, EGL and OpenGL ES crates). After the
  merge no owner file differs from his main but Cargo.lock, by this track's packages only: the `vstd` line of the
  kernel's entry, which cargo dropped at run 44 (check 44's item 3), is back.
- Check 44's item 4 (a mapping is a copy, so persistent and coherent mappings cannot be served): the generated
  `buffer_map` and the transfer helper's `transfer_map` refuse a map asking PIPE_MAP_PERSISTENT or PIPE_MAP_COHERENT,
  reaching nothing; and `pipe_caps.buffer_map_persistent_coherent` and `pipe_caps.user_vertex_buffers` are left out of
  the trait (FIELDS_LEFT_OUT, each with its reason), so Mesa's screen holds false for both whatever an implementation
  does. caps_are_mesas_defaults now holds the screen to Mesa's own function with those two false; a new test holds the
  same where the implementation panics as it fills the caps.
- Check 44's item 5 (plants caught only by a crash or a time limit): Shadow::clear is one write of the exact length now
  (no loop to hang); write_bytes has a test of its own (`write_bytes_writes_exactly_its_bytes`: four bytes into five,
  the fifth untouched; null refused). The three served tests that called C in the test binary's own process
  (every_copy_is_serve_c_s_own, every_plain_copy_keeps_each_field_s_own_value, sample_positions_are_the_standard_pattern)
  now run each in a process of its own, so a crash fails them by name: mine44-mappings is caught 120 of 120 by name
  (11 by status before), mine44-mappings-asan 4 of 4 by name (2 before).
- The Gallium fuzzer: caller.c's `wc_caller_fuzz`, 64 cases over every served pointer, two contexts and six slots of
  each object kind, giving keys of the other context, keys given back and keys never handed out, no structure where one
  is asked, counts and slots past their bounds and any numbers (each plain structure filled by a generated
  `wc_fuzz_<structure>`); on the recording implementation keeping its answers, panicking in a window of its calls, and
  panicking there and in every drop. `fuzzing_reaches_every_method_and_leaves_nothing` asserts per seed: C's status 0
  (each map lends bytes and a transfer together, of the resource and level asked, the buffer's of the usage asked, none
  for a persistent or coherent map), every case called, every method of the traits reached (the recording crate's new
  `METHODS`, 96), the window's calls panicking and nothing of the implementation left alive.
- G4: `a_call_back_into_the_context_during_a_call_finds_its_objects`: the implementation calls back into the context
  it is serving from inside buffer_subdata (binds the blend state made before, makes, binds and gives back one of its
  own, sets a blend color, maps and gives back a buffer); the nested calls end, find their objects, and reach the
  implementation in order before the outer call's own line. Plants: a lock of the glue's held around every call into
  the implementation, and the object map's lock never let go: both caught by that test by name (each hangs; the test's
  process is ended at 60 s).
- G9 measured again on the pinned Mesa 26.3.1 (llvmpipe, GALLIUM_TRACE, the run 15 program): ES 3.2: draw_vbo 6, with
  user indices 2; set_vertex_buffers 4, with a user buffer 1; set_constant_buffer 3, with user_buffer 0. Desktop 4.6
  compatibility: draw_vbo 5, user indices 2; set_vertex_buffers 2, user buffer 0; set_constant_buffer 3, user_buffer 0.
  Every GL step error 0. The same as on 26.2.4 (run 15): the trait's two client-memory rows stand; user vertex buffers
  stay refused, and now the cap that would ask for them cannot be set.

Measured on ARM64 from fresh clones of pushed commits (logs in wcontainers-scratch/graphics-api-crates/r45/logs/):
- 01169020e: Gallium 109 passed, 0 failed in debug and in release (lib 47, layouts 5, linked 1, served 56); plain build
  and both clippy runs 0; regen of Gallium, the Mesa compiler and Khronos as committed; plants mine45-guard 6 of 6,
  mine44-mappings 120, mine44-mappings-asan 4, gallium-caps 795 of 795 (the list is 4 shorter: two fields left out).
  The fuzzer under AddressSanitizer with its leak check, 12 seeds x 100,000 calls: status 0, every seed 96 methods of 96.
  cargo-mutants over the generator's lines changed since the merge: 34 tested, 32 caught, 0 missed, 2 unviable.
  The Direct3D 11 bar: check-output both sets 0 and IDENTICAL, clippy 0 on every target, generator clippy 0 and tests
  0, COM lib 0, round trip 0, C caller honest 185 of 192 and 633 of 635, shapes 18 and 426 calls with 0 not as passed,
  harness 50 of 50 and under AddressSanitizer 25 of 25 with 0 reports, recorder hostile 0, lies 12 and effects 1 alone
  on each set, every conformance run 0, fuzz 6 modes x 1M with 0 promises broken; cargo-mutants over lent.rs and
  pointers.rs: 68 tested, 56 caught, 0 missed, 0 timeouts, 12 unviable; siblings 48 of 48 and 228 of 228; the plant
  lists of run 44 all caught, but for three whose text moved (below).
- 8cb84787c (only the served tests' processes changed): Gallium 109 passed in debug and in release, clippy 0, mine45-reenter
  2 of 2, mine45-guard 6 of 6, mine44-mappings 120 of 120 by name, mine44-mappings-asan 4 of 4 by name.
- The three run 44 lists whose text moved (lent.rs: `slice` for `narrow`, clear as one write), adapted and run at
  8cb84787c from the written slice: mine38-lent-r44 11 of 11, lent-r44 20 of 20, lent44 13 of 13 (its three plants of
  clear's loop, gone with the loop, replaced by clear writing nothing, half or one byte short), each by name.

Next: AC4 waits on the orchestrator joining this branch with graphics-api-crates-direct3d-layout; AC9 on the Windows
desktop; shipping a DLL on his question 1. Of AC8 step 2's list (run 17) two items stay open and wait on nothing: a
generated conformance suite for Gallium (crates/gallium has no conformance folder) and the hostile C caller generated
per pointer (today's caller.c is the template's, written by hand, with generated fills).

## Run 46: every list and count a test trusts held to a reference (2026-12-08)

His main is still fec7cde45 (fetched at the start and at the end; merged in run 45). Check 45 found two weak tests;
both are fixed, and every other list or count of this track that a test trusted was looked for.
- The fuzzer's methods: `the_recordings_methods_are_the_traits` reads the Gallium traits' methods from interface.rs's
  own text (97 declared, 96 names: `destroy` is the screen's and the context's) and holds the recording's METHODS to
  them, each once; with the fuzzer's "every name of METHODS reached" this asserts 96 of 96.
- The map guards: `every_map_but_a_persistent_or_coherent_one_is_served` maps a buffer (buffer_map) and a texture
  (texture_map, through the transfer helper) with PIPE_MAP_WRITE and each of Mesa's 17 map flags (p_defines.h's bit
  numbers, stated in the test), and with every flag but the two at once: each is served with its bytes and its transfer
  and reaches the implementation with the usage asked, but the persistent and the coherent ones, which reach nothing.
- Siblings: the fuzzer's case count (caller.c refuses a room that is not its number of cases and counts a case number
  with no case as wrong); COPIES (the case past it must be "no such case"); the OpenGL ES suite's METHODS and
  EGL_TRAIT_METHODS (held to the traits' methods read from interface.rs: 157 and 15) and ON_ANY_CONTEXT (held to the
  suite's `_on` functions and to run_on_any_context's arms). The OpenGL ES count found a gap: `map_buffer_range_read`,
  the composed method, was neither counted nor fuzzed; it now is (157 of 157 reached).
- Shadow (the COM lent template) on fixed-length blocks: Map cuts the block's view with `split_off`, the end of the
  lending takes the rest back with `unsplit` (give_back and the abandoned block's drop), so a pooled block holds its
  whole view and share again; the pool tests check every pooled, spare and abandoned block is whole.

Measured on ARM64 from fresh clones (logs in wcontainers-scratch/graphics-api-crates/r46/logs/):
- f2680026c: Gallium 111 passed, 0 failed, debug and release; plain and clippy 0; regen REPORT SAME for all three;
  plants mine46-held 13 of 13, checkJ-gallium (the check's own list) 13 of 13, mine45-guard 6 of 6, each by name; the
  fuzzer under AddressSanitizer with its leak check, 12 seeds x 100,000: status 0. Khronos: generated twice IDENTICAL
  and equal to the tree, check, clippy, wasm32, suite and AddressSanitizer 0, fuzz 157 of 157 and 15 of 15, plants
  mine46-khronos 6 of 6 by name; cargo-mutants over the generator lines changed: 8 tested, 8 caught.
- f5aecf21b: mine46-guard-bits (each guard refusing one more flag, 30) 30 of 30, mine44-mappings 120, mine44-mappings-asan
  4; the Direct3D 11 bar: check-output both sets 0 and IDENTICAL, clippy 0, generator tests 95 + 3, COM lib 56, round
  trip 29, C caller honest 185 of 192 and 633 of 635, shapes 18 and 426, harness 50 of 50 and 25 of 25 under
  AddressSanitizer with 0 reports, lies and effects alone 0 failed, every conformance run 0, fuzz 6 x 1M with 0 promises
  broken; cargo-mutants over lent.rs and pointers.rs 70 tested, 57 caught, 0 missed, 13 unviable; siblings 48 and 228;
  mine46-lent 4, lent44-r46 13, lent-r46 20, mine38-lent-r46 11 (the run 45 lists with the plants whose text moved
  rewritten), and every run 44 and run 40 list caught.

- The Direct3D 11 C caller's CASES: `direct3d_11_c_caller_cases_are_the_metadata_methods` (tests/windows.rs) reads the
  metadata with windows-metadata's reader alone: every case is a method the metadata declares on its interface, every
  interface with a case has each of its own methods a case once, and every interface a written trait names that declares
  methods has cases; 192 cases for the slice and 635 for the whole glue, asserted. At bfeca9697 (fresh clone): generator
  clippy 0, unit tests 95, Windows tests 4 of 4, plants mine46-cases 4 of 4 by name. EXPORT_NAMES is not held this way
  yet (its 2 and 8 exports are the brief's census of d3d11.dll and dxgi.dll exports, but no test reads them from the
  metadata).

## Run 47 (2026-12-08): his main 4705e179e merged; check 46's blocking item and its siblings

- His main 4705e179e ("tightened specs") is merged (1a111ad34). Nothing of this track implements or calls what it
  changed (byte-source, kernel-core, logical-core, the broadcast groups); every owner file is byte-identical to his main.
- Check 46's blocking item: the Mesa compiler suite's METHODS is held to the trait (`held::the_suites_methods_are_the_traits`
  reads every `fn` of `pub trait MesaCompiler` taking `self` from interface.rs; METHODS must be exactly those, each
  once). The check's plants M01 and M02 are caught by that test.
- The sibling search, mechanical: list-plants.py (scratch r47/tools) writes for every list and count constant a test
  side uses (crates gallium, mesa-compiler, opengl-es and the generator's Windows tests) the plants DUP (an entry unlike
  the first replaced by the first), DROP (the last left out), UP and DOWN (a count one more, one less). Left out by
  rule, as inputs or efforts and not statements: rooms and buffer sizes, bit and enumeration values, seeds, call
  budgets, thread and round counts, fuzz input tables. New holds where a plant survived:
  - Mesa: IMAGE_FORMATS held to the flat form's `enum wc_storage_format` (constants.rs's own text); the image limit
    stated both ways (one image more than IMAGES_A_PROGRAM is refused); the texture levels computed by the halving rule
    and stated by hand in a test (the listed LEVELS were an input both sides read, so no plant could show); the
    "N checked" counters and prints, which no test asserted, removed.
  - Gallium: MAP_FLAGS, MAP_WRITE, MAP_PERSISTENT, MAP_COHERENT held to Mesa's p_defines.h read at test time;
    SLOT_CALLS's calls each once; PROGRAM_CALLS held to the trait's program kinds.
  - OpenGL ES: OWN_ENTRIES held to the EGL glue's `struct Own`; the suite's second EGL count (EGL_METHODS) removed for
    EGL_TRAIT_METHODS; NOT_FUZZED (always empty) removed; the fuzz line's counts computed from the counted vectors and
    asserted, the helpers stated by hand in a test.
  - Windows: EXPORT_NAMES held to the metadata (each export, folded, is a function the metadata imports from a library
    the set serves: 2 and 8); the sets both C caller tests check held to reports/direct3d-11-written.txt.
- The map usage test also asks each flag alone (PIPE_MAP_READ among them): the check's G01 and G04 are now caught by it.
- Still open (plants that survive, each with its next step): Gallium RESOURCE_CHECKS and CAPS_CHECKS (failure-message
  tables: remove them from the generator, the C check number is the message); FLAT_FILLED (hold to the cases
  wc_caller_flat_filled answers); CAPS_SEEDS (state the property it exists for: every two fields differ in some seed,
  and one seed fewer does not do); MIXED_VIEW (pass the member to wc_caller_mixed_view so its number reaches C); the
  OpenGL ES WEBGL_NAMES (reached only by the browser run). Not started: the Gallium conformance suite and the generated
  per-pointer hostile C caller.

## Run 48 (2026-12-09): his main 12a735520 merged; check 47's blocking items and their siblings

- His main 12a735520 ("removed redundant spec clauses") is merged (448ecf947). Nothing of this track implements or
  calls what it changed (address-space, capability-table, logical-core); every owner file is byte-identical to his main.
- Pairs are held as pairs. Mesa: IMAGE_FORMATS is held entry by entry to the flat form's own names (constants.rs's
  text) by the GLSL 4.50 table of format qualifiers (§4.4.6.2: channels, bits, kind by suffix; r11f_g11f_b10f the one
  packed float), the qualifier rule stated by hand in a test; `declared_kinds_right` compares each image's (binding,
  format, sampled scalar) with its own qualifier's, so a bridge that swaps two formats both ways fails. The same kind of
  weakness, found by the lies below: the images' (readable, writable) are held by binding, and the fragment inputs'
  interpolation is read from two programs (the interpolated values each of components of its own, then the others), so
  no two inputs can trade qualifiers unseen.
- The plant writer (scratch r48/tools/list-plants.py) has a SWAP mode: for every table of tuples a test trusts, each
  field after the first exchanged between two entries differing in both. Run on IMAGE_FORMATS, BUILT_INTRINSICS,
  SLOT_CALLS, PROGRAM_CALLS, COPIES, FLAT_FILLED, flat.rs's SIZES and LEFT_OUT, CASES_WRITTEN, EXPORTS_WRITTEN and
  WEBGL_NAMES: every one caught.
- Every suite function of the Mesa compiler refuses a lie: `conformance/lies.rs`'s `Lying<M>` wraps any implementation
  and tells one fixed wrong answer per suite function (15); the suite's `tests!` requires each function to fail on its
  lie with a panic of its own file, and runs the whole suite again over the wrapper telling no lie (it passes, so each
  refusal is for its lie alone). The own-process runners are held by tests of their own.
- The level pick at one half: `nearest` has no branch there any more (ceil(lod + 0.5) - 1 is 0 or less up to one half,
  so the branch stated nothing); cases at exactly 0.5 and 1.5 state the edges.
- Gallium: RESOURCE_CHECKS and CAPS_CHECKS (read only for failure messages) are gone from the generator; the C check's
  number is the message. FLAT_FILLED is held to exactly the cases caller.c's `wc_caller_flat_filled` answers (a seed
  past the seeds is no case); caller.c's `wc_caller_caps_filled` refuses a seed past CAPS_SEEDS and the test asks it;
  `wc_caller_mixed_view` takes the member, so MIXED_VIEW reaches C.
- OpenGL ES: WEBGL_NAMES is held to the WebGL implementation's own table (crates/gpu-webgl/src/platform.rs
  `EXTENSIONS`): each entry an extension this suite asks for, paired with that table's WebGL name for an extension of
  the same name less its vendor, and every such extension of that table an entry, once.
- The Gallium conformance suite's first piece: flat.c copies every plain structure Mesa passes back into Mesa's form
  (`_to`, 16 new functions, the calling glue's way); `wc_caller_flat_filled` copies each filled case back and compares
  it with the structure filled, byte for byte, for every structure and seed.
- cargo-mutants now runs each mutant in its own build folder (`env -u CARGO_TARGET_DIR`): with the rented machine's
  shared build folder and `--jobs 4`, mutants were tested against another mutant's binary, so earlier counts (run 47's
  and check 47's) are not to be trusted.

## Run 49 (2026-12-09): check 48's blocking item and its siblings; whole-file mutants (logs in wcontainers-scratch/graphics-api-crates/r49/)

- His main is still 12a735520 (fetched at the start and the end); nothing to merge.
- Every test runner of this track now needs a mark its test's process prints after its body, so a name no test has (a
  process that runs nothing and ends well) fails: the Mesa suite's `own_process`, and one shared runner the generator
  writes into both direct crates' tests (`templates/own_process.rs`: Gallium's served tests, the OpenGL ES conformance
  and arguments tests). Each guard has a test that trips it: a name no test has, a failure after the mark, a hang (its
  process group ended at the limit, the process it started with it), and a test's own process asked to start another.
- A test's own process starts no other process. A mutant of the Mesa runner's name check (run 49's first whole-file
  run) made each test's process start itself again; the processes multiplied for about 20 minutes on the rented
  machine before cargo-mutants' limit ended them. Now the runner starts a process only where no test's own process is
  around it, whatever the name check says.
- run-harness.sh and check-output.sh: tests/scripts.rs runs each over stand-in tools, one step broken at a time, and
  requires status 1 naming that step (and status 0, with the run count, when nothing is broken).
- The Direct3D 11 harness's reach guards ("no call blocked", "no bytes lied", "no call ... was checked") each fail on a
  plant that makes their drive reach nothing (reach49-harness). The Gallium FLAT_FILLED guard is gone: its neighbor,
  the cases against caller.c's own, implies it.
- The Mesa suite, under cargo-mutants over the whole file (not the diff): the fuzz's picks are choices made by name,
  each required to give every answer (CHOICES); counts and draw numbers are chosen among listed values, not computed; the
  calls' counters are gone (a set of the methods that made something, equal to METHODS); the walks are counted, not the
  calls; every suite function refuses a lie (five new lies), and a hold reads the suite files to require one for each.
  The debugging probe is gone (its statements were the hostile walk's). SplitMix64 is held to Vigna's published outputs.
- The OpenGL ES fuzz picks every method of both traits alike, each OpenGL ES call on either context; every method must be
  reached on each context, and each call counted once.
- Measured at the pushed commits, fresh clones, ARM64: the Mesa suite 118 passed twice, clippy clean; Gallium hostile
  119 passed (debug and release), plain 52; OpenGL ES and EGL 36 passed, written twice identical and equal to the tree,
  check, clippy, wasm32 and AddressSanitizer clean; the generator 107 passed. cargo-mutants over whole files: the Mesa
  suite.rs and lies.rs 219 mutants, 116 caught, 0 missed, 0 timeouts, 103 unviable; gallium_glue.rs 319, 298 caught, 0
  missed; khronos mod.rs and write.rs (with gallium_glue.rs before its last change) 749, 1 missed (the condition now
  dropped). Every plant list of the run caught in full.
- Not started: the Gallium conformance suite's piece 2 and the generated per-pointer hostile C caller.

## Run 50 (2026-12-09): check 49's five weak tests and their siblings; every helper tested for fixed inputs (logs in wcontainers-scratch/graphics-api-crates/r50/)

- His main is still 12a735520 (fetched at the start and the end); nothing to merge.
- One runner of a test alone in its own process, with a time limit and its process group ended at it: the generator's
  `templates/own_process.rs`, now also written into the Mesa conformance crate (`conformance/own_process.rs`), so the
  Mesa suite's tests have the limit too (WCONTAINERS_TEST_SECONDS, default 600). A process is told it was started for
  its test by the runner's own variable (`started_for`), and `held` fails the asking test. The guard against a test's
  process starting another is tested with another test's name as well as its own; the hang test requires the end
  within one second after the limit, and not before it.
- The Mesa fuzz's picks come from a sequence of numbers (SplitMix64 of the seed, or numbers given by a test), and each
  named choice must be made among the count of answers CHOICES gives it; the walks are a table of kinds (half from
  changed SPIR-V, an eighth from a module as it is, an eighth from changed GLSL, a quarter from a program as it is).
- Every helper that makes a suite's inputs or judges its results has a test of its own for fixed inputs: the Mesa
  picks, changers, walks (over a compiler that logs its calls), judges, runners, the flat form's evaluator (every
  operation and every instruction kind it takes, its step limit at its exact edge) and the read-out helpers; the
  OpenGL ES pickers and the arguments test's log judges; Gallium's runners and plain helpers; the generator's scripts.
- The OpenGL ES fuzz's argument picker gave only a third of each list's values (its multiplier is divisible by
  three); it now mixes the seed (SplitMix64's output function), and a test requires every value of a list of up to
  twelve to be picked.
- check-khronos.sh ends with status 1 when any step failed (as check-output.sh does); tests/scripts.rs breaks each step.
- Five new lies (swizzles dropped, bindings at the draw's set, a value past the count, a source past the count, floats
  narrowed), each refused by its suite function; flat_layout_right's 32-bit check now covers the stage programs' types.
- Measured at pushed commits, fresh clones, ARM64: see the run's report (counts per test binary, plants, mutants).
- Not started: the Gallium conformance suite's piece 2 (the helper bar is not met in Gallium's served tests: their
  case-specific makers and judges have no direct test yet).

## Run 53 (2026-12-10): check 52's blocking items (logs in wcontainers-scratch/graphics-api-crates/r53/)

- CORRECTION to run 52: its claim that the picker-to-call gap was "closed" was false. The test compiler `Logged`
  logged only a few fields of what it was given, so a walk could pass a wrong field to a call unseen (the check's A1 to
  A8). Fixed at the cause: `Logged` now writes every argument of every call whole, by its derived `Debug` (a new
  field is in the text with no change). Six draws whose every field differs from each constant and each other field
  of its type, and six common forms, are stated in full.
- CORRECTION to run 52: it counted 368 term plants that did not build (Mesa 252, OpenGL ES 93, Gallium 23) as run.
  From this run on, four numbers are given apart: built, run, caught, survived; and the plants no form of which
  builds are named and counted apart, never as run. The generator now writes other forms where a first may not
  compile, and the runner takes the first that compiles.
- Argument plants (the check's rule: each field of each argument at each call of a walk replaced by a constant or by
  another value the call was given): 2,235 built, run and caught, 0 survived. Pick-site plants: 298 of 298 caught.
  Every picker of a compound value has a fixed-number test over every combination of its parts (every two parts
  together where all is past a test's time: settings, samplers).
- OpenGL ES: each extension command's row answers exactly where one of its extensions is named, and has its own lie
  (it answers with its extensions hidden), refused by a panic naming that command; refusals are counted per context
  (a lie counting only the first context is refused); the EGL judge takes every 1.x from 1.4.
- Term plants left: 346 of 3,940 run, each with a class (r53/evidence/reasons.md); 13 have no reason.
- Not started: the Gallium conformance suite's piece 2 (waits on the term-plant bar).
