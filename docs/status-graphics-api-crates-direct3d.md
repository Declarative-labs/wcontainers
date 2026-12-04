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

## XVII. Run of 2026-12-04 midday: his copy between views, and ResourceBarrier (logs d3d/evidence/run-1211/)

His main 6f964f331 merged (744024c69, a normal merge; it adds `VolatileBytesMut::copy_from` and changes channel). His
interface files and the files beside them: 106, differing 0 (MEASURED). Every job ran on ARM64; claims are at 436085929.

### XVII.1 copy_from
- His main does not compile alone: `RefCell<&mut [u8]>` (his ref_cell) and `PointerBytes` lack `copy_from` (MEASURED,
  gacd701: E0046). This branch adds both, with no new unsafe: the pointer kind reads into a buffer of ours, then writes.
  His reservation and shared-mapping kinds lack it too (READ); this track builds neither, so they are left to him.
- Every bytes type the generator writes gets it: ForeignLent (reads, then writes, so no view's lock is held while another's
  is taken; a clone shares the view), the recorder's and the suites' bytes (honest), the hostile bytes (copy nothing, answer
  one more than asked). Each is tested against the count the trait documents and the bytes moved, over ten copies at the
  edges (templates/copy_tests.rs, lent_tests.rs; the liar's and the front's in harness/stand-ins/tests/copy.rs).
- tests/written.rs is now ignored unless asked for, and fails when asked without GAC_WINMD and GAC_TREE.

### XVII.2 ResourceBarrier
- Exception line `Selected` (src/api.rs): D3D12_RESOURCE_BARRIER's `Type` picks the union's member (0 Transition,
  1 Aliasing, 2 UAV). The trait drops `Type`; the union is `ResourceBarrierAnonymous`, an enum of the three members. New
  MAPPING.md row SelectedUnion.
- Serving glue: the list is read once; each element decoded (a Type that picks no member refuses the call, judged once);
  each resource of its member null, or one of the serving glue's resources of the list's device, both alive; then filled.
- Calling glue: each element written with its variant's Type, each resource the system's of the list's device.
- The C caller picks a member for each element (always, with no object, in the limit sweep; seven in eight otherwise).
- MAPPING.md now states each row's uses in the set, so a change of what a row maps changes a file the written test reads.

### XVII.3 Measured (at 436085929 unless named)
- Plants: copy_from 39 of 39 caught (gacd703 at 05f7970b5); ResourceBarrier 55 of 55 caught (54 at f6d7552c8, gacd708;
  the generated crates are equal at 436085929; serve_push at 436085929, gacd712).
- cargo-mutants on the generator lines changed since 6a0e7b30c: 106 tested, 99 caught, 7 unviable, 0 missed (gacd711).
  At f6d7552c8, 11 were missed: row counting (now in MAPPING.md) and guards no input reached (removed; output unchanged).
  The pointer kind's copy_from: 2 of 2 caught (gacd703).
- Bar (gacd711): generated twice IDENTICAL, SAME AS WRITTEN; check, clippy -D warnings, windows-gnu and -msvc, tests,
  ASan tests 0 reports, C caller 753 of 755 cases and 9 of 9 exports, limit sweep 137 limits wrong 0, limit drives
  D3D11 139 / DXGI 14 / D3D12 6 driven with 0 differing, descriptors 60 tests default and ASan 0 reports.
- Fuzz under ASan, 10 million calls each: C caller seeds 61 to 63 (517, 300, 282 s), Direct3D 12 seeds 61 to 63 (100,
  94, 94 s): status 0, 0 reports.
- Linter: 35,288 findings, +74 (magic_literal +23, summary_too_long +19, summary_not_one_line +15,
  constant_defined_twice +12, summary_starts_with_name +6, summary_not_one_sentence -1).

### XVII.4 Next
ExecuteCommandLists, ID3D12Resource Map and Unmap, the device check for the plain object arguments; the hostile driver
making barrier elements, so that the fuzz reaches the calling glue's barrier path with elements.

## XVI. Run of 2026-12-04: every limit comparison, generated tests and plants (logs d3d/evidence/run-1210/)

His main 850e27cfe was already merged (`git fetch` of his checkout: HEAD..FETCH_HEAD 0, MEASURED). No interface file of
his is touched (0 of the files beside his interface.rs files differ from 850e27cfe, MEASURED). Every job ran on ARM64.

### XVI.1 The glue: one comparison per count, none nothing reaches
- Each count is judged against the limit once, however many arrays it counts, in both glues (src/glue_write.rs,
  src/glue_call.rs); a count of arrays in and out shares the one judgment.
- A count of bytes alone (a shader's bytecode, private data) takes the byte limit, 1 << 24; any other the element limit
  (src/glue.rs `count_limit`). Direct3D 12's root signature blob and Direct3D 11's bytecode were limited to 64 KiB.
- A count the header's range bounds (an exception line) has no limit of the glue's; a texture description the ranges judge
  is judged as soon as it is read, so its initial data needs none (at most 30720 subresources, lengths_tests.rs).
- Comparisons (MEASURED, a grep of the six glue files): Direct3D 11 serve 98 and 11 texts, call 34; DXGI serve 10 and 2
  texts, call 3; Direct3D 12 serve 17 and 2 texts, call 12. 189 in all (before: D3D11 141 and 48, D3D12 19 and 14).

### XVI.2 The tests, generated from the code
- The C caller's limit sweep (src/glue_c_caller.rs `LIMITS`, `hostile_c_limits`): every count and text a call draws that
  the serving glue limits (136), each called at the limit (reaches the implementation) and the same call one past it (does
  not). Two that the polite caller cannot make reach are named in src/api.rs `LIMITS_NOT_SWEPT` with why.
- The suites' limit drive (src/glue_hostile.rs `drive_limits`): every array a glue limits, called through both glues at the
  limit (every answer and argument equal to the direct call's) and one past it (nothing received, the refusal's answer, per
  call). Direct3D 11 139, DXGI 14, Direct3D 12 6 driven. A list counted by pointer uses the recorder's `answer_lists_of`.
- Stand-ins for the calling glue where a serving refusal looks the same (tests/exact): CreateSurface in both calling glues,
  RSGetViewports, RSGetScissorRects, GetDisplayModeList and GetDisplayModeList1.

### XVI.3 Measured
- Plants (plants_1210.py, generated by a grep of the glue, two per comparison: tight and raised): first pass at 53ba5d015,
  382 plants: 366 caught, 16 survived. All 16 fixed. Final pass at e9238dcda: every calling plant, DXGI's and Direct3D 12's
  serving plants, 156: all caught. The other 222 (Direct3D 11's serving file and texts) are unchanged since 53ba5d015.
- cargo-mutants on the generator's changed lines at e9238dcda: 111 mutants, 106 caught, 5 unviable, 0 missed.
- Bar at e9238dcda (gacd624): generated twice IDENTICAL; check, clippy -D warnings, windows-gnu and -msvc, tests, ASan
  tests 0 reports, C caller 753 of 755 cases, exact default and ASan, descriptors default and ASan 0 reports, limit sweep
  136 limits wrong 0. C caller fuzz under ASan 3 x 10M: 0 reports.
- Fuzz under ASan at 53ba5d015 (Direct3D 11 and 12 glue unchanged since): Direct3D 12 3 x 10M, Direct3D 11 hostile
  driver 3 x 10M, C caller 3 x 10M: 0 reports.
- Linter: 35,214 findings, +1,132 (magic_literal +1,030, most other rules +1 to +31).

### XVI.4 Next
ResourceBarrier (not started).

## XV. Run of 2026-12-03 evening: gaps, every text and list at its limit (logs d3d/evidence/run-1209/)

His main 850e27cfe was already merged: `git fetch` of his checkout gives 850e27cfe, HEAD..FETCH_HEAD 0 (MEASURED). No
interface file of his is touched. Every job ran on the ARM64 machine.

### XV.1 The check's blocking items
- SG2: a stream output entry's null SemanticName is a gap (d3d11.h and d3d12.h: "If SemanticName is NULL then
  ComponentCount can be greater than 4 and the described entry will be a gap", READ learn.microsoft.com). New exception
  line src/api.rs `Exception::TextOrNull`, for D3D12_SO_DECLARATION_ENTRY and D3D11_SO_DECLARATION_ENTRY: the trait field
  is `Option<CString>`; the serving glue reads none for null, the calling glue passes null for none. The input element's
  name stays required (its pages give null no meaning).
- SG1: every list of a description is tested exactly at its limit (accepted, every element through) and one past it
  (refused), on both glues.
- The class, each with its outcome stated: every text a glue reads from a description (Direct3D 12's two, Direct3D 11's
  two) null, empty, one unit, at the limit (1 << 16 - 1 units, copied whole) and one past (refused); every list empty at
  null and at an unreadable address, one long at null, at its limit, one past it readable (refused by assertion), one past
  it unreadable (never read).

### XV.2 The non-blocking items
- Byte lengths have a limit of their own, 1 << 24 (src/glue.rs `MOST_BYTES`): shaders and cached states. Elements keep
  1 << 16. The calling glue now applies the same limits, so both sides are tested at and past them.
- A null view array with NumViews > 0: kept. The pages of IASetVertexBuffers and SOSetTargets state no meaning for it
  (READ: "[in, optional] pViews ... The number of views in the pViews array").
- Root views counted as 1 byte: kept, the stated choice.
- Plants caught only by a crash: the past-limit cases now use readable blocks, so a raised limit fails an assertion; a
  new test gives every shader its own bytes. All 228 plants of this run fail the suite with status 101.
- The video decoder extension's kept counts: those fields are no ArrayField (a void* with no exception line, a list of
  objects two levels deep). The row now says "one level, NativeArrayInfo".
- The generator mutant that times out (glue.rs `!` in the name loop) loops forever; a timeout is not a pass.

### XV.3 Measured (jobs gacd603 to gacd612)
- Bar at 5439c75ff (gacd608, exit 0): generated twice IDENTICAL, SAME AS WRITTEN; check, clippy -D warnings, windows-gnu
  and -msvc checks, windows-gnu tests check, tests, length tests, exact default and ASan, tests under ASan (0 reports),
  C caller 753 of 755 cases and 9 of 9 exports (default and ASan), descriptor C test default and ASan (0 reports). Through
  both glues: Direct3D 11 1616 = 1616, DXGI 400 = 400, Direct3D 12 94 = 94.
- Plants (gacd609, plants_1209.py): 228, all caught, each by a failing test (status 101); 8 baselines status 0.
- cargo-mutants on the generator's changed lines (gacd610, gacd611): one miss (an unreached guard), removed in
  190f32660; then 36 mutants, 34 caught, 2 unviable, 0 missed. Generator at 190f32660: builds with no warning, tests pass,
  SAME AS WRITTEN.
- Fuzz under ASan at 3bea323d7 (the glue files are equal at the tip; only test files changed): Direct3D 12 through both
  glues 3 x 10M (seeds 31 to 33, 101 to 102 s each), Direct3D 11 hostile driver 3 x 10M (2379 to 2706 s) and the C caller over every table 3 x 10M (263 to 422 s): every run status 0, 0 reports (gacd603, gacd606).
- Linter at 190f32660: 34,082 findings, +37 (magic_literal +15, summary_too_long +9, summary_not_one_line +7,
  constant_defined_twice +5, summary_not_one_sentence +1), all from the new tests.

### XV.4 Next
ResourceBarrier: D3D12_RESOURCE_BARRIER's union holds resources, chosen by its Type. Planned: an exception line naming
the selector and the member per value, the union as a Rust enum (the Type dropped), arrays of structures holding objects
in both glues, each resource judged by the list's device. Then ExecuteCommandLists, Map/Unmap, and the owner comparison
for the plain object arguments.

## XIV. Run of 2026-12-03 afternoon: the pipeline state descriptions, and the texture copy's locations (logs d3d/evidence/run-1208/)

His main 850e27cfe was already merged (53e7db6bc, an ancestor of the run's start c55e90a3f; `git fetch` of his checkout
gives 850e27cfe, MEASURED): nothing to merge. No interface file of his is touched. Every job ran on the ARM64 machine.

### XIV.1 Descriptions that point at memory or hold an object (src/glue.rs `Indirect`, `Pointed`)
- The byte form of a structure now follows, at any depth of the structures it holds by value: a `void*` field whose length
  another field states (a new exception line, src/api.rs `Exception::BytesField`: D3D12_SHADER_BYTECODE's pShaderBytecode
  of BytecodeLength bytes, D3D12_CACHED_PIPELINE_STATE's pCachedBlob of CachedBlobSizeInBytes); an array field whose count
  its `NativeArrayInfo` names (primitives: the strides; structures with their texts: the stream output entries and the
  input elements); an object field of one kind of the set (the root signature, a texture copy's resource).
- The trait (MAPPING.md, three rows restated): such a count or length is dropped (the `Vec`'s length); an object field is
  borrowed, `Option<&'a Kind>`, the structure generic over its lifetime and the API (the glue never clones an
  implementation's object, src/trust.rs). This reaches every structure of the set with such fields (Direct3D 11's video
  structures among them); only those of carried methods have glue.
- Serving glue: the description is read once; each field it points at is read once, as many elements as its count says (a
  count past the glue's limit, 1 << 16, refused before any read; none read for a count of zero, whatever the pointer; a
  null pointer with a count refused), each element's texts copied once (a null text refused); an object field is null or
  one of the serving glue's objects of the field's kind (anything else refused), and an object of a kind the descriptor
  line judges by its device passes only with the call's device, both alive (templates heaps.rs `owned_by`; the device is
  held only for the comparison, never while the implementation runs).
- Calling glue: each list points at a copy of the glue's own, its count the copy's length, null for an empty list; an
  object is the system's, of the call's device (heaps.rs `same_owner`): another device's, or one no device method made, is
  refused before the system is called.
- The root signature joins the kinds recorded by their device (the kinds an object field of a description names): every
  making method serves one only with its device recorded, and the export refuses one.
- Carried by both glues now: CreateGraphicsPipelineState, CreateComputePipelineState, and CopyTextureRegion (its two
  D3D12_TEXTURE_COPY_LOCATIONs hold a resource; the general form reaches it, so it is carried and tested here). NOT GLUED
  131 -> 128 (MEASURED, the report).
- Chosen: a null root signature passes as none (the trait's `Option`; INFERRED that d3d12.h takes it with a root
  signature in the shader); a null text (an SO entry's gap) is refused, as every text is; the limit of 1 << 16 elements and
  bytes is the glue's own, as for every array (MOST_ELEMENTS).
- Removed, reached by no form of the set (the cargo-mutants misses, XIV.3): the guard on an out or optional description,
  nested records' pointers, an array of structures without texts, several-kind object fields, and two alternatives of the
  recorder's naming.

### XIV.2 Tests stating each outcome (tests/descriptors: C over both glues, default and AddressSanitizer)
- Serving glue over the recorder, the C side laying each description out with descriptors.c's own declarations: every field
  and every byte reaches the implementation, compared with the same description passed to the recorder directly (graphics
  with and without a root signature, compute with and without); every list empty at null, and at an address nothing may
  read; each list of nine one past the limit and one long at null, refused; a null semantic name refused; the owner cases:
  the same device, another device's root signature, one whose device is gone, an object that is no root signature; a
  texture copy's resources of the list's device, another device's, a gone device's, a list whose device is gone (with its
  own resources and with a live device's); a root signature made while its device is released, and asked of the export,
  refused.
- Calling glue over the stand-in (it reads every byte each pointer names and writes what it got as one text): every field
  and a copy of every byte; null for every empty list; nine entries and nine elements; the owner cases (another device's
  root signature, one the export made, the device's own); a texture copy's resources (another device's, one no device
  made, a list no device made).
- Both glues over the recorder: every making method asked for a list and for a root signature while its device is released.
- The conformance suite through both glues: 94 lines directly, 94 through both glues (88 before).

### XIV.3 Results (MEASURED)
| Run | Commit | Result |
|---|---|---|
| plants, plants_pso.py (gacd510) | 2666d1c19 | 357: 353 caught, 3 survived, 1 invalid (a plant of mine); tests added, plant fixed |
| templates cargo-mutants, heaps.rs's lines (gacd511) | 2666d1c19 | 6: 6 caught |
| generator cargo-mutants, lines since c55e90a3f (gacd511) | 2666d1c19 | 175: 144 caught, 15 unviable, 15 missed, 1 timeout; each miss in code no form reaches, removed (8c7359532^^) |
| generator cargo-mutants, the removals' lines (gacd512) | 8c7359532 | 28: 21 caught, 7 unviable, 0 missed |
| plants, plants_pso.py (gacd513) | 8c7359532 | 357 of 357 caught, every baseline status 0 |
| bar, C test under ASan, Direct3D 12 fuzz (gacd514) | 8c7359532 | exit 0 after 2055 s |
| generator: build, clippy, written twice (gacd516) | 0d06a3bd8 | no warning; clippy 4 findings, all older; IDENTICAL, SAME AS WRITTEN |
| gate rest: linter, unsafe, Direct3D 11 hostile and C caller fuzz (gacd515) | 8c7359532 | exit 0 after 9073 s: hostile 2498, 2246, 2598 s; C caller 366, 275, 344 s; all status 0, 0 reports; marks 1094 |

0d06a3bd8 differs from 8c7359532 only by a field of the generator nothing read; it writes the same crates.

The bar at 8c7359532 (gacd514): generated twice, identical and the same as written; check, clippy, windows-gnu and
windows-msvc check, windows-gnu tests check, tests, length, exact default and ASan, tests under ASan (0 reports), the C
caller (753 of 755 cases, 9 of 9 exports, default and ASan), the descriptor C test (50 tests) default and under ASan (0
reports): all status 0. Direct3D 12: "94 lines directly, 94 through both glues"; Direct3D 11 1616 and DXGI 400, equal.
Direct3D 12's fuzz through both glues under ASan, seeds 31, 32 and 33, 10 million calls each: status 0, 0 reports, 100,
98 and 98 s; CreateGraphicsPipelineState reached the implementation 211,538 to 213,401 times, CreateComputePipelineState
212,461 to 213,656, CopyTextureRegion 53,010 to 53,513.

Linter at 8c7359532 (gacd515): 34,045 findings (+1,544 on 32,501): magic_literal +1,525, summary_too_long +18,
summary_not_one_line +6, number_constant_without_link +2, constant_defined_twice +1, comment_too_long -1,
summary_not_one_sentence -3. INFERRED: the literals are the suites' and drivers' known descriptions (a structure generic
over the API now has a known value, Direct3D 11's video structures too) and the C test's; the most per file: Direct3D 11's
suite 4,927, recorder 4,471, hostile 3,666, Direct3D 12's suite 1,708. No lint table was lowered and no exclusion added.

### XIV.4 For the orchestrator (one line each)
- Ruled and done here: an object argument made by another device is refused, and one no device method made is refused,
  for the object fields of descriptions (root signature, texture copy resource); the same rule for the other object
  arguments (SetPipelineState, SetGraphicsRootSignature, CopyBufferRegion, CreateCommandList's allocator) is not yet written.
- READ: the calling glue's record of an object's device holds the system's device by a counted reference (since the
  descriptor line); should it hold none, as the serving glue's does?

### XIV.5 Next
D3, the rest: ResourceBarrier (a union holding a resource), ExecuteCommandLists, ID3D12Resource Map/Unmap, and the owner
comparison for every other object argument. Waits on nothing. AC4 and later wait on the orchestrator's merge of
graphics-layout; AC9 on the Windows desktop.

## XIII. Run of 2026-12-03 morning: GPU virtual addresses on the (resource, offset) line (logs d3d/evidence/run-1207/)

His main 850e27cfe (the channel's single buffer read form) merged with a normal merge (53e7db6bc); no interface file of
his differs here (0 of his files beside his interface.rs files differ, MEASURED). The bar at the merge passed (gacd401,
exit 0). Every job ran on the ARM64 machine.

### XIII.1 The GPU address line (src/api.rs `Exception::Addresses`, `Exception::AddressOf`, `Need`)
- The trait: `GpuAddress { resource: &Resource, offset: u64 }` (interface.rs, a new mapping row `GpuAddress`). The root
  views (SetGraphicsRootConstantBufferView, SetComputeRootConstantBufferView, SetComputeRootUnorderedAccessView) take one;
  D3D12_VERTEX_BUFFER_VIEW, D3D12_INDEX_BUFFER_VIEW and D3D12_STREAM_OUTPUT_BUFFER_VIEW are generic over their addresses
  (`u64` as C lays them out, `GpuAddress` in a call; the stream output's two are `Option`, none when its size is zero:
  "this member isn't used and can be any value"). GetGPUVirtualAddress left the trait: the serving glue answers it.
- What the system reads from an address (`Need`): one byte for a root view (its size is the root signature's and the
  shader's), the view's SizeInBytes for a vertex, index or stream output buffer, 4 bytes for the filled size ("a 32-bit
  quantity", direct3d12/stream-output-counters).
- The calling glue: each resource CreateCommittedResource made records the system's GetGPUVirtualAddress and the
  description's width, for a buffer only (D3D12_RESOURCE_DIMENSION_BUFFER, of some bytes; d3d12.h answers zero for a
  texture), and the device that made it (`record_buffer`, `made_by_device`). An address passes only as start + offset of
  a buffer so recorded, of the call's device, the bytes read within its width (templates buffers.rs
  `system_buffer_address`).
- The serving glue: each buffer CreateCommittedResource serves gets a range of its own, taken before the implementation
  is asked (none left: E_OUTOFMEMORY), its width from a start aligned to 64 KiB (D3D12_DEFAULT_RESOURCE_PLACEMENT_ALIGNMENT)
  above every 32-bit number, never given twice; it answers GetGPUVirtualAddress itself (zero for a texture or another
  object). An address is decoded to (buffer, offset) by the range holding it and refused for an address in no live
  buffer's range, bytes read past its width, a buffer of another device, or no device on either side (`served_buffer`).
  A resource CreateCommittedResource makes is served only with its device recorded, as lists and heaps are.
- Chosen: the room check is one comparison (`fits`: the bytes read end at or before the width), so that zero bytes at
  the end pass and one byte does not; a root view reads at least one byte.

### XIII.2 The check's non-blocking items
- DR3 and DR4 (the door's no-device branch, reached only when the device's last reference goes during its method): now
  reached by a test. The recorder gained `during_next(place, run)`, which runs a test's code at the start of the next call
  of a place, as another thread of the caller's could. Tests release the device's last reference during each of the
  device's eight making methods (a list asked of each, a heap of CreateDescriptorHeap, a buffer of CreateCommittedResource)
  through both glues, and from C: each is refused (E_NOINTERFACE), its object given back, its number or range given back.
- A shader-visible RTV or DSV heap: d3d12.h's flag is invalid on them, so `shader_visible` now holds only for a CBV_SRV_UAV
  or SAMPLER heap. Such a heap has no GPU start in either glue, and its GPU descriptors are refused (tests in both glues).
- A child holding its device: not changed. Holding the device would make "no device on either side" unreachable, which
  this run's task asks to test; it is a question for the orchestrator (XIII.5).
- An owner comparison for object arguments (a resource of another device passed to CreateRenderTargetView): not added; a
  question for the orchestrator (XIII.5), because an object no device method made (a swap chain's buffer) has no device
  the glue knows.
- The report's commit count is stated from `git log` this time (XIII.4).

### XIII.3 Tests stating each outcome (tests/descriptors, C over both glues, default and AddressSanitizer)
- Serving glue over the recorder: a buffer's address is a range of its own (above 2^32, aligned to 64 KiB, the next one
  the aligned end of the last; a texture, a buffer of no bytes, another object and a released buffer answer zero); an
  address reaches the implementation as `#Resource@<identity> at byte <offset>` in each of the six methods, every field of
  each view logged; refused before the implementation, each: at the width (each root view), below, between ranges, null,
  the largest, below every range, a view's last byte past the buffer, a null filled size, a dead buffer (its range never
  given again); the owner cases for each of the six methods: same device, the other one, another device's buffer,
  another device's list, a list with no device, a buffer with no device, neither, and each stream output address alone;
  a resource another method made has no address; a buffer past the room is refused with E_OUTOFMEMORY before the
  implementation is asked; an object made while its device is released is refused.
- Calling glue over the stand-in (its buffers blocks of exactly their width, every byte the system reads read): the
  system is passed start + offset and every field of each view; refused, each: at the width (each root view), past the
  width, a two-view call with one past, a stream output to the end and one byte past, a texture (the stand-in answers it
  an address), a zero address, a resource another method made, a resource or list the export made, and the owner cases
  for each of the six methods.
- Both glues over the recorder: each of the six methods; each making method of the device with its device released.
- Unit tests (addresses_tests.rs, buffers_tests.rs, heaps_tests.rs): the rules of numbers, the record, the ranges.

### XIII.4 Results (MEASURED)
| Run | Commit | Result |
|---|---|---|
| merge check (gacd401) | 53e7db6bc | exit 0: SAME AS WRITTEN, check, clippy, Direct3D 12 tests |
| plants, every list (gacd404) | 81fda08ce | 298: 283 caught, 14 survived, 1 invalid (a plant of mine); each survivor a missing test, added |
| plants, every list (gacd408) | 0540d87a0 | 301: 297 caught, 4 survived (a stream output's two addresses of one buffer); tests added |
| templates cargo-mutants (gacd405) | 81fda08ce | 212: 142 caught, 70 unviable, 0 missed |
| generator cargo-mutants, lines since ed84c4285 (gacd405) | 81fda08ce | 244: 214 caught, 22 unviable, 8 missed, all in code no line reaches; removed (5fd33f3a4, 7a2c28c2a) |
| generator cargo-mutants, the removals' lines (gacd410) | 7a2c28c2a | 12: 11 caught, 1 unviable, 0 missed |
| plants, every list (gacd412) | 066848905 | 301 of 301 caught, every baseline status 0 |
| bar, C test under ASan, Direct3D 12 fuzz (gacd413) | 066848905 | exit 0 after 2393 s (below) |
| gate (gacd406): bar, C test under ASan, linter, unsafe, fuzz 3 seeds x 10M under ASan | 81fda08ce | exit 0 after 11701 s: hostile 2569, 2697, 2665 s; C caller 297, 269, 284 s; Direct3D 12 94, 95, 92 s; all status 0, 0 reports |

81fda08ce and 066848905 hold the same glue: between them only the descriptor C test (its template and its generated
main.rs) and the generator's removal of code no line reaches changed, and the generator writes the same crates (SAME AS
WRITTEN at 066848905).

The bar at 066848905 (gacd413): generated twice, identical and the same as written; check, clippy, windows-gnu and
windows-msvc check, windows-gnu tests check, tests, length, exact default and ASan, tests under ASan (0 reports), the C
caller (753 of 755 cases, 9 of 9 exports), the descriptor and address C test default and under ASan (0 reports): all
status 0. Direct3D 12: "88 lines directly, 88 through both glues" (76 before: the six methods and the buffer). Marks
1085. Direct3D 12's fuzz through both glues under ASan, seeds 31, 32, 33, 10 million calls each: status 0, 0 reports,
the six address methods reaching the implementation 29,626 to 91,659 times each.

Linter at 81fda08ce (gacd406): 32,501 findings (+196 on 548704f4b): magic_literal +158, summary_not_one_line +14,
constant_defined_twice +10, public_outside_interface +6, summary_too_long +4, comment_too_long +3, number_constant_without_link
+2, comment_budget_exceeded +1, summary_starts_with_name +1, summary_not_one_sentence -3. INFERRED: the literals are the
suite's and the driver's buffer description and address arguments and the glues' read sizes. No lint table was lowered
and no exclusion added. The generator's own clippy has 4 findings, all older than this run.

### XIII.5 For the orchestrator (one line each)
- Should a Direct3D 12 object hold its device, as d3d12.h's objects do (INFERRED)? It would make the "no device on either
  side" case unreachable, which this run's task asks to test: templates heaps.rs `device_record` would also push the
  device's `Counted`.
- Should an object argument of a kind the lines record by device (a resource, a heap, a list) be refused when recorded
  with another device (CreateRenderTargetView, CopyBufferRegion, SetDescriptorHeaps)? An object no device method made
  (a swap chain's buffer) has none, so the rule would refuse only another device's.

### XIII.6 Next
D3, the rest, part 3: CreateGraphicsPipelineState and CreateComputePipelineState (descriptions holding shader bytecode,
the input layout, stream output and the root signature). Waits on nothing.

## XII. Run of 2026-12-03 night: owner refusals with no device, and GPU descriptors (logs d3d/evidence/run-1206/)

His main 2cdee58f9 (a capability table constructor, one failure type per method) merged with a normal merge
(d1e71dedb); no interface file of his differs here. The bar at the merge passed (gacd301, exit 0). Every job ran on the
ARM64 machine.

### XII.1 The check's blocking item: a descriptor with no device on one side
- Why such an object existed: D3D12CreateDevice is an export with no device, and it serves whatever kind the
  implementation answers. A list answered there was served with no device recorded. A device that dies also leaves its
  lists and heaps with no live device (the record holds it without a reference).
- Fixed at the door: a list or a numbered heap is served only with its device recorded (heaps.rs `device_record`). The
  export refuses one (E_NOINTERFACE, nothing written, the implementation's object given back).
- Fixed in the comparison: in each glue, a descriptor passes only when the heap's device and the call's are the same and
  both alive. Each comparison is tested for the same device, another device and no device (the call's, the heap's,
  both): tests/descriptors `the_export_refuses_a_list_it_would_serve_with_no_device`,
  `a_list_whose_device_is_gone_has_no_owner_and_refuses_every_descriptor`,
  `a_heap_whose_device_is_gone_has_no_owner_and_is_refused_to_every_device`, and the unit tests of `system_descriptor`.
- The check's plant R04 is now caught by the list test (plant `serve.owner.call-none-passes`).
- Non-blocking: `served_list`'s two dead guards are gone. A range expands each address it is given, and an array is
  what was given, so no length check is left. The served index is now 64 bits wide, so a range step never overflows.
  Two new cases: a range from an address between descriptors, and a range past a span's room.
- The plant runner writes each planted file and the original back as new writes, so cargo always rebuilds (READ,
  run_d3.py). The checker's stale-time trap does not apply.

### XII.2 D3, the rest, first part: GPU descriptor handles
- `Exception::Descriptors` gains `gpu_handle` and `gpu_start`, and `DescriptorOf` gains `gpu`.
  SetGraphicsRootDescriptorTable's BaseDescriptor is now a `Descriptor`. GetGPUDescriptorHandleForHeapStart left the
  trait: the serving glue answers it.
- Serving glue: the GPU start is the CPU start plus 16 (`SERVED_GPU_OFFSET`, between two CPU descriptors), only for a
  heap whose description is shader visible. Any other object gets zero. A GPU descriptor is decoded back and refused
  for a CPU address, a heap that is not shader visible, an index past the count, a dead heap, or another device or no
  device (`served_gpu_heap`, sharing `judged` with `served_heap`).
- Calling glue: record_heap asks the system's GPU start only of a shader-visible heap. A GPU descriptor passes as GPU
  start + index x increment, of the same device, below the count (`system_gpu_descriptor`). The stand-in answers a GPU
  start for every heap, so only the glue's own reading of the description refuses a hidden heap.
- Chosen: a GPU descriptor may be of any heap type. The system only reads it, and the implementation, which holds the
  heap, judges its type against the root signature. Refusing sampler tables would break correct programs.
- The suite and the hostile driver hold a shader-visible heap (`g0`, src/api.rs `SUITE_VISIBLE_HEAP`) for it.

### XII.3 Plants and cargo-mutants
| Run | Commit | Result |
|---|---|---|
| owner list (plants_owner.py) | d50dddbfd tree | 22 of 22 caught (gacd305) |
| every list | 4b79b6e58 | 116 of 116 caught (gacd306) |
| generator door plants (regenerated) | 4b79b6e58 | 2 of 2 caught (gacd309) |
| every list with the GPU list | 632968c8b | 147 caught, 1 survived (gacd313): an equivalent plant, a void method's refusal returned early; dropped |
| templates cargo-mutants (heaps.rs, descriptors.rs) | 632968c8b | 145: 100 caught, 45 unviable, 0 missed (gacd313) |
| generator cargo-mutants, lines changed since 2e55f13ee | 632968c8b | 137: 132 caught, 4 unviable, 1 missed (gacd314): the GPU by-pointer guard nothing reaches, removed at 548704f4b |

| every list at the gated tip | 548704f4b | 147 of 147 caught (gacd315), the five owner plants of `judged` also by the GPU owner test alone |

### XII.4 Gates
- 4b79b6e58 (the owner refusals; gacd307, exit 0 after 11974 s): generated twice, identical and the same as written;
  check, clippy, windows-gnu and windows-msvc check, tests, length, exact, ASan tests (0 reports), the C caller (753 of
  755 cases, 9 of 9 exports), the descriptor C test under ASan (0 reports); fuzz under ASan seeds 31, 32, 33: hostile
  status 0 (2783, 2661, 2629 s), C caller status 0 (224, 238, 313 s), Direct3D 12 status 0 (87, 88, 87 s), 0 reports.
- 548704f4b (with GPU descriptors; gacd315, exit 0 after 12350 s): the same steps, all status 0, 0 reports; Direct3D 12
  "ANSWERS AND ARGUMENTS 76 lines directly, 76 through both glues"; hostile 2611, 2454, 2293 s; marks 1063; linter
  32,305 (+20 on 06cc894b5: magic_literal +6, summary_not_one_line +5, summary_too_long +4, constant_defined_twice +4,
  public_outside_interface +1).
- 7b26b4ce6 (the fuzz must also reach SetGraphicsRootDescriptorTable; gacd316, exit 0): Direct3D 12 fuzz under ASan,
  seeds 31, 32, 33, status 0, 0 reports, the table reached the implementation 7743, 7529 and 7550 times.
- 8394cfc3a (the regenerated fuzz, the code tip; gacd317, exit 0): generated twice, identical and the same as written;
  clippy, the Direct3D 12 crates' tests and the short fuzz status 0.

Correction: the earlier "0 generator mutants" (gacd308) was wrong. The diff named paths from the repository root, so
cargo-mutants matched nothing. The diff is now relative to the generator's package.

### XII.5 Next
D3, the rest: GPU virtual addresses on the (resource, offset) line. That covers GetGPUVirtualAddress,
IASetVertexBuffers, IASetIndexBuffer, SOSetTargets, Set{Graphics,Compute}RootConstantBufferView and
SetComputeRootUnorderedAccessView. It waits on nothing.

## XI. Run of 2026-12-02 evening: D3 step 1, the (heap, index) descriptor line (logs d3d/evidence/run-1205/)

His main moved to 27a4e47dc during the run (an extendable subtrait of volatile bytes, bounded sink and source errors):
merged with a normal merge (06cc894b5, only Cargo.lock auto-merged). The 35 interface.rs files of his main and the 104
files beside them are byte-identical here. Every job ran on the ARM64 machine (JOBS.txt maps each job to its log).

### XI.1 The descriptor line (src/api.rs `Exception::Descriptors`, `Exception::DescriptorOf`)
- The trait: `Descriptor { heap: &DescriptorHeap, index: u32 }` (interface.rs, a new mapping row `Descriptor`):
  CreateShaderResourceView and CreateRenderTargetView take one, ClearRenderTargetView one, OMSetRenderTargets
  `&[Descriptor]` (its count and range flag dropped) and `Option<Descriptor>` for the depth stencil view.
  GetCPUDescriptorHandleForHeapStart and GetDescriptorHandleIncrementSize left the trait: the serving glue answers them.
- The calling glue: each heap CreateDescriptorHeap made records the system's start, the description's count and type and
  the device's increment for that type (`record_heap`); a heap or list a method of the device made records that device
  (`made_by_device`). A descriptor passes only as start + index x increment of a recorded heap, of the call's device and
  of the type the method takes (D3D12_DESCRIPTOR_HEAP_TYPE_*), the index below the count (templates heaps.rs
  `system_descriptor`); a list is always passed as an array (FALSE), null when empty.
- The serving glue: each heap CreateDescriptorHeap serves gets a number of its own (never given twice) and the span
  2^44 + number x 2^32, descriptors 32 apart; it answers that start and 32 for each heap type itself. A descriptor is
  decoded back to (heap, index) and refused for an address that is no descriptor, a heap no longer alive or of another
  type, of another device (its record's relation), or an index past the count of its description (`served_heap`,
  `served_list`: a range stays in its heap, at most D3D12_SIMULTANEOUS_RENDER_TARGET_COUNT). A heap past the span's room
  (2^27 + 1 descriptors) is refused before the implementation is asked.
- Chosen: the serving glue answers its own increment, so that no implementation's answer can make addresses overlap;
  a range is passed to the system as an array, so that the system never reads past the descriptors the glue checked.

### XI.2 Tests stating each outcome
- tests/descriptors (C caller of the serving glue over the recorder, and a stand-in d3d12.dll for the calling glue; 17
  tests, default and AddressSanitizer): a descriptor reaches the implementation as `#DescriptorHeap@<identity> at <index>`
  and the system as start + index x the stand-in's own increment (CBV 64, RTV 48, DSV 40); refused, each with the
  implementation or the system given nothing: an index past the count, an address between descriptors, null, below every
  heap, the largest address, a heap of another type (SRV into RTV, RTV into DSV, DSV as a render target, RTV as the depth
  stencil view), another device's heap (views, clears, render targets, depth stencil views), a dead heap (and its span
  never given again), a heap another method made, a heap whose start is zero, a list no device made, nine render
  targets, a range past its heap. The stand-in writes or reads each descriptor's whole increment in a block of exactly the
  heap's size: a descriptor past its heap is an AddressSanitizer report.
- Both glues over the recorder: a list any of the eight device methods makes clears its device's descriptor.
- Direct3D 12's driver is fuzzed through both glues (hostile tests/fuzz.rs): descriptors of every heap at random indices;
  every method taking descriptors reached, every object given back, no refusal entry reached.

### XI.3 The check's non-blocking items
- g3 (`CountFieldName`, read by nothing): removed. g10 (the two readings of an out-pointer): two unit tests.
- h1, h2 (the C sweep's own condition): one function judges every case and export (`try_null_out`); a self-test over C's
  own stand-in entries states that an entry skipping its implementation or failing on a null out is not noted answered.
- b9 and its siblings (a null optional out drops only its own answer): a comparing sweep over the recorders calls each
  entry with every out given and again with each optional out null, the same arguments, every try; every other fixed out
  must be the same (374,322 compared, 0 different; all 20 named out-pointers compared). The self-test states that it
  notes an entry zeroing another out as dropped, and notes nothing for an entry that asks otherwise, has no other out, or
  writes it only late.
- The mapping rule: the written test compares MAPPING.md with what the generator states (it had gone stale).
- Not changed: `MOST_ALIKE` (a degenerate Hash's equal values beyond 16 serve as new objects: the cost bound chosen);
  the independent reading of the optional outs (no SAL-annotated header on the machine); fd24bc0ed's message.

### XI.4 Results (MEASURED; see XI.5 for the gate)
- Plants of the descriptor line's generated glue, one per argument, guard and branch (plants_d3.py, 94): at 31099d0d2
  89 caught, 4 survived (another device's CBV heap for an SRV, another device's DSV heap as a depth view, in the calling
  glue: tests added), 1 invalid; at 7e7aa468b and at 94a042c7b 94 of 94 caught, every baseline passing.
- Sibling plants of b9 (plants_cmp.py, 22, the check's b9 among them) and plants of the sweeps' judgment (plants_swp.py,
  12): at 0f0f6e280 34 of 34 caught.
- cargo-mutants over every hand-written Rust line this run changed (generator diffs in six rounds, templates heaps.rs and
  descriptors.rs written into the crate): 266 + 12 + 2 + 23 + 32 + 14 + 2 generator mutants and 88 + 90 template
  mutants; every missed one answered (code reached by nothing removed, or a test added) and run again: the last rounds
  0 missed.
- The gate at 06cc894b5 (his main 27a4e47dc merged; gacd226, exit 0 after 11269 s): generated twice, identical and the
  same as written; check, clippy, windows-gnu and windows-msvc check, tests, length, exact, ASan tests (0 reports), the C
  caller (753 of 755 cases, 9 of 9 exports), 1055 marks, the descriptor C caller under ASan (0 reports); fuzz under ASan
  seeds 31, 32, 33: hostile status 0 (2531, 2453, 2507 s), C caller status 0 (224, 248, 409 s), Direct3D 12 status 0
  (10,000,000 calls each; seed 33 9,459,637 called; the four descriptor methods reached 9632 to 36,636 times), 0 reports.

### XI.5 Next
D3, the rest of Direct3D 12's descriptors: GPU descriptor handles and GPU virtual addresses on the (resource, offset)
line (SetGraphicsRootDescriptorTable, the root views, vertex, index and stream output buffer views).

## X. Run of 2026-12-02 afternoon: every kind of optional out swept null; serving bounded per hash (logs d3d/evidence/run-1204/)

His main (FETCH_HEAD of his checkout) is still c92aa9f65, inside this branch: nothing to merge; no interface file of his
differs. Every job ran on the ARM64 machine.

### X.1 The rule covers every kind of optional out (the check's blocking 1)
- The C caller's null rule (`null_answered`, src/glue_c_caller.rs) listed three object kinds by hand and left out arrays
  (SOGetTargets, VSGetConstantBuffers, PSGetShaderResources, CSGetSamplers survived the check's plant). It is now read
  from the header's annotation alone (`OutKind::of`: in-out, counted, fixed array, single): every out-pointer the
  metadata marks optional and written, of an entry the glues serve. The glue's own reading of which parameters it writes
  (`is_out_pointer`) must name the same parameters, or nothing is written.
- Required out-pointers are no longer in the rule (the header promises nothing for them); the sweep still passes them
  null (E_POINTER, nothing leaks). Eight such bits of void getters left the list (GetDevice and its kind).
- The sweep no longer reads the mask in C: every out-pointer is tried up to 1024 times, interface ids in turn, and a call
  counts only when it succeeds having asked the implementation as the case asks it.
- New test `every_optional_out_of_the_header_is_swept_whatever_its_kind`: the optional outs by kind are single 87, array 1,
  counted 75, in-out 13 (176), the counts an independent ECMA-335 reader of the winmd gives (evidence ev/optional_outs.py),
  and the sweep's bits are exactly the served ones (single 70, array 1, counted 55, in-out 2: 128).

### X.2 The check's non-blocking items
- Serving compares a value with the newest 16 objects of its hash at most (`MOST_ALIKE`): a Hash answering one value
  for all costs at most 16 PartialEq asks per serve. Two tests state the asks (632 for 48 values hashing alike) and that
  distinct hashes are each found again; the check's plant c8 (`hash & 0`) is now caught by a stated value, not a hang.
- src/trust.rs: the identity entry's limits say Hash and PartialEq are asked once (per value, per candidate);
  `IDENTITY_ASKS` names where objects.rs asks them, and a test reads the template's text for it.

### X.3 Results (MEASURED)
- Plants at 29ae16619 (gacd103): 128 null plants (single 70, array 1, counted 55, in-out 2; the check's s2, s6, s7, s8
  among them) and 5 plants of the generated lists: 133 of 133 CAUGHT; baselines 0 before and after.
- COM at ade04348a (gacd104): c8 and the cap's two plants, 3 of 3 CAUGHT; cargo-mutants over objects.rs's changed lines:
  5 tested, 4 caught, 1 unviable.
- cargo-mutants over the generator's changed lines at 4520f673c (gacd105): 23 tested, 19 caught, 4 unviable, 0 missed.
- C caller fuzzing under AddressSanitizer at 29ae16619, seeds 31, 32, 33 x 10M: status 0, 0 reports (229 to 348 s).
- Gate at 4520f673c (gacd106): IDENTICAL, SAME AS WRITTEN; check, clippy, windows-gnu, windows-msvc, tests, tests under
  AddressSanitizer (0 reports), C caller default and AddressSanitizer, exact default and AddressSanitizer: all 0.

### X.4 Next
D3 step 1 (`Descriptor { heap, index }`, T.5): not started this run.

## IX. Run of 2026-12-02: a null out-pointer reaches the implementation; COM identity (logs d3d/evidence/run-1203/)

His main is still c92aa9f65, inside this branch (nothing to merge); all 36 interface.rs files of his main are
byte-identical here. Every job ran on the ARM64 machine.

### IX.1 The null ppPreviousState defect, stated through the serving glue (the check's blocking 1)
- exact tests `a_swap_with_a_null_previous_state_still_swaps_in_the_state_passed`: C calls SwapDeviceContextState through
  the serving glue over the recorder, each state once with an out-pointer and once with null: four swaps reach the
  implementation, each once, and the null one passes the same state as the one with an out (the recorder's argument
  line, the reference).
- The sibling rule for every entry with an optional out-pointer: the C caller's null sweep reads, before and after each
  call, how many calls the hostile implementations were asked on its own thread (`asked_here`, counted in each hostile
  crate whose API has such an entry). A call with the out-pointer null counts as answered only when it succeeded and
  asked the implementation exactly once (never, for the six getters `Exception::Kept` answers from the record). The
  honest test states that every one of the 57 entries (60 out-pointers) did: 0 missed.
- Plants (one per out-pointer: the entry returns before the implementation is asked when it is null, S_OK or nothing):
  60 of 60 CAUGHT, and the check's y1 and z10 CAUGHT by the C caller and by the exact tests alone.

### IX.2 A getter hands out the object the caller holds (the open point; COM's identity)
COM's bookkeeping serves an implementation's value as the object already served for an equal value of the same type and
kind while that one lives, else as a new object: real Direct3D 11 answers RSGetState with the pointer RSSetState set.
- objects.rs `serve`: the value's `Hash` once, then its `PartialEq` against each object entered under the same type,
  kind (IUnknown's table) and hash, each under no lock and caught (a panicking Hash serves a new object, never entered;
  a panicking PartialEq is not equal). A server that missed enters its object only if nothing was entered under the key
  since its look; else it compares the newer ones first, so two servers of equal values at once serve one object.
  An object leaves the index at its last Release, before its word is given back. Whatever the implementation answers,
  the object handed out is one of ours of the value's type and of the kind asked for.
- src/trust.rs: the glue now asks Hash and PartialEq (never Clone), with what it holds whatever they answer.
- The hostile set: Hash and PartialEq answer by identity, and in Direct3D 11's hostile crate lie at their own sites
  (`Site::Equal`, `Site::Hash`: panic, re-enter, never return) and answer equal always or hash all alike.
- The recorder answers an object a test names (`recorder::answer_next(identity)`, Direct3D 11's recorder only, whose
  tests use it), as a system answers the object that was set.
- Tests: COM `a_value_equal_to_a_living_objects_is_served_as_that_object`, `a_panicking_hash_or_eq_serves_a_new_object`,
  `of_two_equal_values_served_at_once_the_one_entered_first_is_the_object` (exactly three PartialEq asks);
  handed_out `a_get_of_the_rasterizer_state_answers_the_object_set` (RSGetState answers the very state set, twice; an
  answer never served is one new object, the same at its next answer; every recorder object dies) and
  `a_swap_hands_back_the_state_swapped_out`; lies `the_implementations_identity_lies`.
- Removed: `Counted::again` (reached by nothing).

### IX.3 Results (MEASURED; evidence d3d/evidence/run-1203/)
| What | At | Result |
|---|---|---|
| Gate gacd98 | 4d8e0c78d | generated twice IDENTICAL, SAME AS WRITTEN; check, clippy -D warnings, windows-gnu, windows-msvc 0; tests 0; tests under AddressSanitizer 0 (0 reports); C caller honest default and AddressSanitizer 0 ("cases 753 of 755, exports 9 of 9", "0 of the sweeps' calls missed"); exact 0 and AddressSanitizer 0 (0 reports); lengths 0 |
| Generation and C tests gacd99, gacd100 | d460c8e7f, fd24bc0ed | IDENTICAL, SAME AS WRITTEN; C caller honest 0 and AddressSanitizer 0; exact 0 and AddressSanitizer 0 (0 reports) |
| Plants gacd97: one per optional out-pointer (60, null_plants.py), the check's y1 and z10, this run's generated additions | 4d8fafb32 | cx 66 CAUGHT (60 null rows, y1, z10, 4 ask counts), 3 NOT FOUND (a row form, run again below); ho 4 of 4; lies 8 CAUGHT, 2 SURVIVED (the site table's two new rows: the table was replaced by the site's place, `site as usize`); every baseline 0 before and after |
| Plants gacd98 (the NOT FOUND rows, y1 and z10 under the exact tests alone, every ho and lies row again) | 4d8e0c78d | 17 of 17 CAUGHT; baselines 0 before and after |
| cargo-mutants 27.1.0, COM objects.rs, COM's own tests | 4d8e0c78d | 166: 111 caught, 38 unviable, 8 timeouts (the suite does not end: 600 s), 9 missed |
| The 9 missed again with the Direct3D 11 recorder's tests, and the missed of a second round | 4d8e0c78d, d460c8e7f | `Address::get`, `Shield` drop, `Served::part`, `ObjectTable::take`, `query` caught; `Known::since` caught once COM's race test states its three asks; `Counted::again` reached by nothing: removed; the quarantine constants caught each in its own build (default, small-table); `FIRST_CHUNK << chunk` caught in the default build (the small-table suite never reaches the second chunk) |
| cargo-mutants, the generator's lines changed this run | fd24bc0ed | 21 listed: 20 caught, 1 unviable, 0 missed (an equivalent guard and a second working-out of the counted crates removed on the way) |
| AddressSanitizer fuzzing, seeds 31, 32, 33 x 10M: the hostile set; the C caller over every table | d460c8e7f | 3 of 3 status 0 (2182 to 2537 s, 0 reports, 0 panics back); 3 of 3 status 0 (224 to 297 s, 0 reports) |

Unsafe lines (whole word, comment lines left out, .rs/.c/.h, exports of f11cc7563 and 4d8fafb32): COM direct 53/53,
d3dcommon direct 29/29, DXGI direct 1,536/1,536, Direct3D 11 direct 4,222/4,227 (+5: the new exact test's five marked
blocks, C calls over the serving glue), Direct3D 12 direct 455/455, the Direct3D 11 front 10/10, the Direct3D 12 front
503/503; every interface, recorder, hostile and conformance crate 0.

### IX.4 Next
D3 step 1 (the (heap, index) line through both glues, the recorder, the hostile set, the suite, the C caller and plants):
not started this run; it waits on nothing.

## VIII. Run of 2026-12-01: the null-out survivors, kept getters, the check's three plants (logs d3d/evidence/run-1202/)

His main c92aa9f65 merged first (1a4f6fdd6, a normal merge, no conflict); its 34 interface.rs files are byte-identical
here. The four Cargo.toml of crates/direct3d-11, direct3d-12, directx-graphics-infrastructure and directx differ from his
main: this track's moves from earlier milestones, not this run's. Every job ran on the ARM64 machine.

### VIII.1 A getter of changing state asks the implementation at every call (the check's blocking 3)
The serving glue answered every getter of one object of a kind given out before from its record: RSGetState,
IAGetInputLayout and SwapDeviceContextState reached the implementation once, then answered the first object forever
(a swap after the first never happened). Now only the getters an exception line names `Kept` (src/api.rs: GetDevice,
GetImmediateContext and its three versions, GetClassLinkage: an object that stays the same for the object's life) answer
from the record; every other one asks the implementation at each call. SwapDeviceContextState with a null
ppPreviousState swaps and drops only the answer. The maker fast path (`made_by_of`, `peek`) did what `related_of` does
already: removed. Tests (recorder tests/handed_out.rs): three swaps and three gets reach the implementation three times
each; GetDevice, GetClassLinkage and each GetImmediateContext answer the object that made or holds them, never asking.

### VIII.2 The null-out survivors (the check's blocking 1)
- The C caller's null sweep now passes known-good arguments every other try (`polite`: counts 0 or 1, small values,
  no null where a call needs a pointer, an object of the kind the parameter names, null for an optional one), and tries
  until the call succeeds (up to 96 times) where a null out is answered by handing out nothing. It noted which succeeded.
- The C caller took an object parameter's kind from the out form only, so every object in was picked at random (the
  kind-matched pick never worked): it now reads the metadata's interface type.
- The honest test states that every reachable case and export with such an out succeeded with it null (so that a
  reference handed through it is seen outliving the run): 0 missed.
- Direct3D 12's rows were run without the C caller, which calls every Direct3D 12 entry: its plant key now runs it.

### VIII.3 The check's three survivors and their kind (blocking 2)
- x8, x10 and every sibling: each description refusal of an exception line (`checked_*`, five in the serving glue,
  five in the calling glue). The C caller calls each case and export taking one with that description zeroed, politely
  otherwise: each must answer E_INVALIDARG (counted `checked_accepted` otherwise; the honest test states 0 and that
  every such case was called).
- x9: lending.rs `a_subresource_stays_busy_until_its_unmap_ends`: a Map from another thread during the implementation's
  Unmap answers E_INVALIDARG and never reaches it; after the Unmap a Map from another thread is lent. Siblings: the
  subresource freed right after `begin_end`, and after the write back before the implementation's Unmap.
- The calling glue's five description refusals: exact tests `a_resource_description_past_the_ranges_never_reaches_the_system`
  (a buffer and each texture of no width: E_INVALIDARG, the stand-in never called; one wide: each made) and
  `a_swap_chain_description_past_the_ranges_never_reaches_the_system` (no buffer refused; two buffers reach the stand-in).

### VIII.4 The C caller under AddressSanitizer, without a retry (non-blocking)
Measured (job gacd75): with cc's flags, 13 of 24 compiles of caller.c by zig 0.16.0 under -fsanitize=address name a
section symbol of no section; with -fno-data-sections and -fno-sanitize-address-globals-dead-stripping, 0 of 24. The
build scripts pass both; zigcc compiles once and fails an object that still names one. 12 of 12 fresh builds linked and
passed (job gacd76). Root cause inside zig: not found.

### VIII.5 Results (MEASURED; evidence d3d/evidence/run-1202/)
| Run | Commit | Result |
|---|---|---|
| Gate gacd79 | 01e19c40e | generated twice IDENTICAL, SAME AS WRITTEN; check, clippy -D warnings, windows-gnu, windows-msvc 0; tests 0; tests under AddressSanitizer 0 (0 reports); C caller honest default and AddressSanitizer 0 ("cases 753 of 755, exports 9 of 9", "0 of the sweeps' calls missed"); exact 0 and AddressSanitizer 0 (0 reports); lengths 0 |
| This run's plant list gacd73 (list72.py: every null out row, every checked refusal, the Unmap reservation, every kept answer, the C caller's caught rows of the last master list, the check's ten) | 672a05167 | 246 rows: 229 CAUGHT, 15 SURVIVED, 2 NOT FOUND (the null refusals of the old RSGetState and IAGetInputLayout paths, gone); every baseline 0 before and after. The 20 survivors of the last run: all CAUGHT |
| The 15: 6 maker fast-path rows | — | equivalent to `related_of`: the fast path removed (b82810653) |
| The other 9 (5 kept answers, 4 calling-glue refusals) and x8, x9, x10, at the tip with their tests: gacd81, gacd85 | 528344cf5, 153c95882 | 14 of 14 CAUGHT; baselines 0 before and after |
| cargo-mutants 27.1.0 over the generator's lines this run changed (the diff from 1a4f6fdd6) | 153c95882 | 30 listed: 29 caught, 1 unviable (`c_caller` as `Ok(Default::default())`: `Caller` has no default), 0 missed |
| AddressSanitizer fuzzing, seeds 11, 12, 13 x 10M: the hostile set; the C caller over every table | 0d8d304a1 | 3 of 3 status 0 (1903 to 2045 s, 0 reports, 0 panics back); 3 of 3 status 0 (170 to 175 s, 0 reports) |
| The same fuzzing, seeds 21, 22, 23 x 10M (serving code equal to the tip's) | 528344cf5 | 3 of 3 status 0 (1741 to 1985 s, 0 reports); 3 of 3 status 0 (127 to 303 s, 0 reports) |
| Fresh AddressSanitizer C builds, no retry | the tree with 6a6aad609's flags | 12 of 12 linked and passed |

Unsafe lines (whole word, comment lines left out, .rs/.c/.h, `git grep` at 638e36a1d and 153c95882): COM direct 53/53,
d3dcommon direct 29/29, DXGI direct 1,536/1,536, Direct3D 11 direct 4,221/4,222 (+1: the new exact test's one marked
block that builds the calling glue over the stand-in), Direct3D 12 direct 455/455, the
Direct3D 11 front 10/10, the Direct3D 12 front 493/493; every interface, recorder, hostile and conformance crate 0. Linter
on the four API crates: 31,999 findings (magic_literal 18,840, public_outside_interface 4,222).

### VIII.6 Next
D3 step 1 (the (heap, index) line through both glues, the recorder, the hostile set, the suite, the C caller and plants):
not started this run; it waits on nothing.

## VII. Run of 2026-11-30 evening: his new byte traits, no unshielded value across a call, the check's six survivors (logs d3d/evidence/run-1201/)

His main 23314f382 merged first (e1604c945, a normal merge, no conflict); every owner interface file is byte-identical to
it. Every job ran on the ARM64 machine (the x86-64 one was ended on 2026-11-29). Plant tools, lists, job scripts and logs
are in d3d/evidence/run-1201/; none is in the repository.

### VII.1 His new VolatileBytes (the merge broke every API crate)
His main replaced `VolatileBytes` (reads by `&self`, writes now `VolatileBytesMut`, `&mut self`; no `read_to`/`write_from`).
The generator follows it: caller's bytes out are `&mut impl VolatileBytesMut` (MAPPING.md rows BytesOut, BytesOutCounted,
Unmapped), `type Mapped: VolatileBytesMut`; the serving glue fills a shadow by one `read` of the implementation's Mapped
(count clamped to our buffer) and writes back by one `write`; `ForeignLent` keeps its length after a revoke and then reads
zeros and keeps no write (the trait's promises: a length that never changes, every copy as long as both hold). The
sink/source lending (and the spike's sink-calls-Unmap hang test) is gone with the sinks; byte-sink and byte-source are no
longer dependencies of any API crate. src/trust.rs's models: len once, read once at Map, write once at Unmap.

### VII.2 No value of the implementation's held unshielded across a call into it
- Unmap: the Mapped is shielded as it leaves the lendings, across its write and the implementation's Unmap.
- Handed-out-again objects (GetImmediateContext and the like): served before `found` drops.
- Records drop part by part, each caught; `Lendings` drops each lending alone, caught; a value refused a word drops apart
  from its record. (The new COM test of a record with two panicking parts aborted the process before this.)
- Hostile tests: lies.rs `a_call_and_the_held_values_drop_panic_at_once` (Map: len, read, a refused lending's Unmap;
  Unmap: the write back, the implementation's Unmap; each with every Drop panicking): each answers, the process lives,
  every object dies. COM: `a_panicking_drop_at_the_last_release_leaves_the_counts_right`,
  `a_value_refused_a_word_drops_and_its_panic_is_caught`, `lendings_left_at_the_objects_death_drop_one_by_one`,
  `a_panic_payload_whose_drop_panics_does_not_escape_the_guard`.
- Fuzzing: `FUZZ_TWO=1` plans two lies at once (a method or the bytes lent panic, and the drops panic, strides 1 to 5).

### VII.3 The check's other survivors
n10 (order): the recorder notes what its memory holds at its Unmap (`RecordedBytes::at_last_unmap`), lending.rs states the
written bytes are there. n9: QueryInterface through a null result answers E_POINTER and the one Release ends the object.
n5: two GetImmediateContext after the context died answer one object. n7: the text reader's bounds (pointers_tests.rs).
Siblings planted (guard rows): every guarded drop, every null check of COM's pointers, the relation update, the shields
of Map and Unmap, the write back after Unmap. Every null check of an out pointer in the serving glues (209 rows): a
required one is now refused first; the C caller's sweep passes each out pointer null (E_POINTER for a required one, no
reference through an optional one: every object dies with the run).

### VII.4 The C caller under AddressSanitizer
Cause: zig 0.16.0's clang does not write the same object for caller.c under -fsanitize=address: of eight compiles, three
named undefined symbols with no name (job gacd58 20261130-195548 job62); ld.bfd and lld both refuse those. zigcc now
compiles again until the object names none: five fresh builds linked and passed.

### VII.5 The plant bar at the tip's code (MEASURED; d3d/evidence/run-1201/tally.txt)
Master list 4988 rows (md5 79960ed691a0; check-list: 0 not where they name): the earlier 4750 rows, this run's class rows
(guard 71, the check's own 9), and the 209 null rows. Runners gacd61, gacd63, gacd65, gacd67, gacd69 (each suite run
unplanted before and after, every baseline status 0). Every row judged: 4968 CAUGHT, 20 SURVIVED, all null rows:
Direct3D 12's 9 (no C caller of Direct3D 12 passes null outs yet), D3D11CreateDevice(AndSwapChain)'s 5 null answers,
CreateVideoProcessorInputView/OutputView, GetCryptoSessionPrivateDataSize, SwapDeviceContextState (its glue refuses a
null ppPreviousState before swapping: a defect, READ serve.rs device_context1_swap_device_context_state), and two fence
rows the later sweep catches (hand run). Rows 16 and 17 ended their tests by SIGSEGV (job64), counted CAUGHT.
Fuzzing under AddressSanitizer: two lies at once 3 x 10M (0 reports, no abort), one lie 1 x 10M, the C caller 3 x 10M.

## VI. Run of 2026-11-30: the check's four survivors, COM's code under plant, the fuzzing abort (logs d3d/evidence/run-1130/)

His main (FETCH_HEAD 4406c0201) was already inside the branch: nothing to merge. Every job ran on the ARM64 machine but
gacd30 to gacd32 (x86-64, which went away during gacd32 and stayed unreachable). Plant tools, lists, job scripts and logs
are in d3d/evidence/run-1130/; none is in the repository.

### VI.1 The check's survivors, each caught by a hostile test stating the right outcome
| Check plant | Test (exact, through the serving glue's own exports, C calling) | Right outcome stated |
|---|---|---|
| m6, Lendings::reserve's busy check off | `the_serving_glue_lends_a_subresource_once_and_ends_only_what_it_lent`, `each_subresource_is_lent_and_ended_on_its_own` | a second Map of a mapped subresource answers E_INVALIDARG with a null pointer and never reaches the implementation; the first lending is written back at its one Unmap |
| m10, an Unmap with nothing lent reaching the implementation | the same two | an Unmap before any Map, a second Unmap, and an Unmap of another subresource never reach the implementation |
| m1, the alignment check off | `an_address_inside_one_of_our_objects_is_refused_at_every_entry`; COM `an_address_inside_one_of_our_objects_is_none_at_every_entry` | 1 to 7 bytes inside the device, the context or a buffer is no object as `this` of QueryInterface, AddRef, Release and Map and as Map's resource; no count changes |
| m2, one word past a chunk accepted | COM `an_address_is_a_word_only_at_its_start_and_inside_its_chunk`, `the_address_past_a_chunk_is_none_at_every_entry` | with objects alive in a later chunk, the address just past a chunk is no object at any entry; the next chunk's first object keeps its one reference |

### VI.2 The plant generator reaches COM's code and the serving glue's lending guards (`plants.py list-guards`)
50 rows: every comparison of objects.rs's `index` and `locate` (alignment and bound, each moved one either way and
switched off; the base and the chunk start moved), the quarantine, the table checks, `install`'s taken check, `add` and
`release_exact`'s counts, the zero-count checks of `counted` and `upgrade`, `query`'s first word, `weak`'s same-object
check; every guard of `Lendings` and `Reservation`; and in every serving glue the Map busy check, the refused lending's
Unmap, the nothing-lent branch, the write-back both ways, and the shields of a refused device level.
`plants.py check-list` proves every row lands where it names before a run.

### VI.3 The C caller fuzzing abort (seed 13), located and closed
The serving glue dropped the implementation's values the call handed over (D3D11CreateDevice's device and immediate
context) one after another when it refused the level answered, before serving them: with a `Drop` that panics, the
second drop ran while the first one's panic unwound, and Rust aborts there. Every value a call hands over is now held in
a `Shield` from the moment the call returns (each drops alone, caught; an array's elements each alone). Test:
`the_serving_glue_bounds_the_levels_and_checks_the_level_made_against_the_defaults` makes every hostile `Drop` panic and
states E_FAIL for the refused level, S_OK for the other, and every object made dead, for both create-device exports;
the plant taking the shields off is caught by it.

### VI.5 The bar: 4,750 rows, every one run in this run
Master list (gacd35, at d358c50c7): guard 50, the checks' 20, COM 8, lending 21, interface answers 270, descriptors 26,
Direct3D 12 249, length rules 39, DXGI 866, Direct3D 11 3,201; every row lands where it names (check-list, 0 missing).
Every baseline passed with no plant. Survivors on the way: guard rows 34 (`query`'s first word off) and 36 (`weak`'s
same-object check off), each then given a test (`an_address_inside_one_of_our_objects_is_none_at_every_entry` states
that IUnknown answers the object's own address; `a_dead_objects_found_never_makes_a_weak_of_the_later_object_in_its_word`)
and caught (gacd37, gacd44).

| Rows | Runner | Caught | Not caught |
|---|---|---|---|
| 1 to 70 (guards, the checks' 20) | gacd44, at 6a57b60bd | 70 | 0 |
| 71 to 2039 | gacd35 | all, seen in its shard logs while it ran | 0 (34 and 36 above) |
| 2040 to 2079 | gacd42 | 40 | 0 |
| 2080 to 2299 | gacd41 | 220 | 0 |
| 2300 to 2899 | gacd39 | 600 | 0 |
| 2900 to 3999 | gacd38 | 1,100 | 0 |
| 4000 to 4619 | gacd40 | 620 | 0 |
| 4620 to 4750 | gacd43 | 131 | 0 |

gacd35's own verdict files were deleted by a clean-up of mine before they were copied: rows 71 to 2039 are recorded
only by the counts taken while it ran (every row not CAUGHT printed at each look; none but 34 and 36).

### VI.4 Manifests
Every generated interface, recorder, hostile and conformance crate takes `[lints] workspace = true`. Each direct crate
keeps its own table only for `unsafe_code = "deny"`; every other line equals the workspace table, and its comment says so.

## V. Run of 2026-11-29: the check's seven survivors, every row run at the tip, the descriptor rules (logs d3d/evidence/run-1129/)

His main (FETCH_HEAD of his checkout, 4406c0201, the new guest executor interface) merged with a normal merge
(1ed65f2be, clean). Every job ran on the ARM64 machine; the x86-64 machine stayed unreachable. By the owner's rule only
source is in the repository: the Khronos half's plant runner left it (a7a431fca) for wcontainers-scratch/
graphics-api-crates/d3d/evidence/run-1129/removed-from-repository/; this run's plant tool, runner, lists, job scripts and
logs are in d3d/evidence/run-1129/.

### V.1 The check's survivors, each now caught by a test stating the right outcome
| Check plant | Test | Right outcome stated |
|---|---|---|
| chk2, add_exact's generation check off | COM objects_tests.rs `a_dead_devices_weak_never_finds_the_later_device_in_its_word` | a child's `Weak` of a device that died finds nothing, also once the device's word holds a later device of the same type |
| chk5, Shadow::clear clears half | COM lent_tests.rs `a_cleared_shadow_holds_zeros_in_every_byte_lent` | every byte of a reused block reads zero after the clear, at 1, 4095, 4096, 4097 and 8193 bytes |
| chk6, the rest past the implementation's bytes not cleared | recorder tests/lending.rs `a_keeping_map_shows_the_implementations_bytes_and_zeros_past_them`; exact `the_serving_glue_lends_zeros_past_the_implementations_bytes_and_for_a_discarding_map` | the implementation's bytes, then zero to the length lent, over a block an earlier lending filled |
| chk7, a READ Map written back | lending.rs `only_a_reading_map_gives_nothing_back_at_unmap` | after a READ Map the implementation holds its own bytes; after every other kind, what the program wrote |
| chk8, READ_WRITE treated as discarding | lending.rs (the keeping test, all four keeping kinds) | READ, WRITE, READ_WRITE and WRITE_NO_OVERWRITE show the implementation's bytes |
| chk9, a blob answers any IID | each recorder's interface_answers.rs (generated, src/glue_write.rs `interface_answers`) | every kind answers IUnknown and the interfaces it lists, and none of the set's other interfaces nor an undeclared one |
| chk10, the calling glue maps a subresource twice | exact `a_subresource_mapped_twice_never_reaches_the_system` over the stand-in (which now frees its first block when mapped again) | the second Map is E_INVALIDARG and never reaches the system; the first view still holds what was written |

The recorder can now lend chosen bytes (`RecordedBytes::lend_next`) and show what the last lending holds after its
Unmap (`last_lent`); C reads Map's memory through the serving glue (exact.c `exact_map_read`), where the calling glue's
shorter view would hide the block's rest.

### V.2 The plant generator's new forms (list-extra, in the scratch tool)
Every comparison against a generation (always and never true), the generation's step at install, every clear length
(half, one short, none), each clear condition taken out and each of its parts turned off, the end of the implementation's
bytes one further, every D3D11_MAP constant made each other kind, the calling glue's judgment of the declared kinds at
each end, each branch of each kind's interface answers (every and none), the calling glue's busy check, and one plant
per comparison, step and constant of the descriptor rules.

### V.3 The bar: every row of every list run at this run's trees, none carried (logs d3d/evidence/run-1129/)
gacd12's master list (t12/master.tsv, 4,664 rows, written at 1f94b8b65) holds every list: the check's ten plants, the
new forms (COM 8, the Map lending 21, the interface answers 270), Direct3D 12 249, the length rules 39, DXGI 866 and
Direct3D 11 3,201 (DXGI's and Direct3D 11's lists equal the last run's tip lists row for row). The machine's disk filled
twice (other tracks), which ended two of gacd12's copies at 09:42 and made me stop it and gacd15 to give space back;
their rows went to later runners (gacd19, 22 to 26) at later trees whose generated Direct3D 11 and DXGI code is byte
for byte the same (each runner checked its lists equal to gacd12's: 0 rows differ); only tests were added since.
merge.py maps every verdict back to gacd12's numbers, the later run of a row winning:

| List | Rows | Caught | Survived | Hung | Invalid | No verdict |
|---|---|---|---|---|---|---|
| The check's ten | 10 | 10 | 0 | 0 | 0 | 0 |
| COM generations and clears | 8 | 8 | 0 | 0 | 0 | 0 |
| The Map lending (clears, map kinds, judgment) | 21 | 21 | 0 | 0 | 0 | 0 |
| Interface answers, every branch | 270 | 270 | 0 | 0 | 0 | 0 |
| Direct3D 12 | 249 | 249 | 0 | 0 | 0 | 0 |
| Length rules | 39 | 39 | 0 | 0 | 0 | 0 |
| DXGI | 866 | 866 | 0 | 0 | 0 | 0 |
| Direct3D 11 | 3,201 | 3,201 | 0 | 0 | 0 | 0 |
| Descriptor rules (V.4) | 26 | 26 | 0 | 0 | 0 | 0 |

Survivors on the way, each answered and run again: the Map rows `clear.map-type-0-4.off`, `past-implementation.
one-further` and `map-kind-==-4.as-1..5` (gacd12) were caught by the discarding test over implementation's bytes longer
than any lending and by C reading the serving glue's block (gacd13, 16 of 16); Direct3D 11 rows 4091 and 4092 (the two
arguments of the Unmap the serving glue's Map makes when it cannot lend the pitches answered) by
`a_mapping_whose_pitches_cannot_be_lent_is_unmapped_as_mapped` (the recorder answers pitches a test chooses; gacd27, 2 of
2, at 18cc7d617). Direct3D 12's list was run again at ada0116df (gacd20: 249 of 249).

Gate at 18cc7d617 (gacd28, ARM64): generated twice IDENTICAL and equal to the tree; check, clippy -D warnings, windows-gnu
and -msvc type-checks, tests 0; tests under AddressSanitizer 0, 0 reports; exact default 0, under AddressSanitizer 0 with
0 reports; the C caller honest 0, under AddressSanitizer 0 on its second link (the first fails `undefined reference to
'no symbol'` in caller.o's CASES_OF asan_globals, every run of this day; a clean rebuild of the crate links), 753 of
755 cases; the C caller's fuzzer seeds 11, 12, 13 x 10M under AddressSanitizer 0 reports each. The hostile fuzz (seeds
11, 12, 13 x 10M, 0 reports each) ran at 1f47dcb1a (gacd14), whose glue equals the tip's.

Found, not fixed: one run of the C caller's fuzzer, seed 13 at 1f47dcb1a (gacd17), aborted with "thread caused
non-unwinding panic" (0 AddressSanitizer reports); three runs of the same seed with the panic hook printing (gacd21) and
the gate's did not abort. Four threads make the seed's run differ each time. The harness silences every panic, so where
it happened is not known; a likely form is a hostile value's Drop panicking while the glue unwinds from a hostile
method's panic. Next: a hook that prints only a panic raised while another unwinds, over many seeds.

### V.4 D3: the descriptor line's rules (ada0116df)
crates/direct3d-12/implementation/direct/descriptors.rs (templates/direct3d-12-direct/): `system_address` and
`system_range` (the calling glue's: start + index x increment, refused at or past the count, for an increment of zero, past
the largest address, and for a range whose last descriptor is past the heap or wraps), `served_start`, `served_fits` and
`served_descriptor` (the serving glue's own address space: a span of 2^32 bytes per heap from 2^44, descriptors 32 bytes
apart, an address decoded to (heap number, index) or refused). Chosen: the serving glue answers its own increment, not
the implementation's, because an implementation answering 0, or more than the span, would make every address decode to
one descriptor or none; and, for the next step, the calling glue keeps its per-heap record (start, count, type,
increment) in the heap's own calling-glue object, so that a heap never made by CreateDescriptorHeap has none and is
refused, and no record outlives its heap (a map keyed by address could hand a dead heap's increment to a later one). The module is
reached only by its tests until both glues call it (an `allow(dead_code)` with that reason). Its 26 plants: 26 caught
(gacd18; two survivors of the first round answered: a range of the largest heap whose last index wraps is now tested,
and a checked multiplication that cannot overflow, a u32 times 2^32, is removed).

## U. Run of 2026-11-28 afternoon: every never-run row run at the tip, the check's blocking list (logs d3d/run-1128b/)

His main (FETCH_HEAD of his checkout) is still b9cab24fe, inside this branch: nothing to merge. Every job ran on the
ARM64 machine (the x86-64 one could not be reached all run). The plant lists, their runner and every script of this run
are in wcontainers-scratch/graphics-api-crates/d3d/evidence/ (copied from the clone's untracked `.gacd/ev/`); nothing of
them is in the repository.

### U.1 The check's blocking list, fixed
- **The serving glue's paths the calling glue never takes** (the rows 2830, 2831, 2872, 2873, 2942, 2947, 2948 and DXGI
  840, 841 survived): tests/exact calls each from C on our implementation through the serving glue and states what the
  recorder receives: DiscardResource and DiscardView of the object a CopyResource or ClearRenderTargetView of the same
  object names, DiscardView1's rectangle, SetUseRef TRUE and FALSE, ReleaseDecoderBuffer's decoder and type, GetDC's
  flag and HDC and ReleaseDC's rectangle or none, CopySubresourceRegion1's D3D11_COPY_DISCARD, SetMultithreadProtected
  FALSE and TRUE, CreateDeviceContextState's single-threaded flag.
- **VideoDevice2's feature and key exchange flags** (2359, 2363): harness/whole/hostile.rs passes 1 for each and states
  the recorder receives 1.
- **The check's own plants**: (a) a system answering Map with S_OK and a null pData: tests/exact over exact.c's stand-in
  (which can now answer so) states E_FAIL and the glue's own Unmap; (b) the calling glue's IASetVertexBuffers slot bound:
  over the stand-in (through both glues the serving glue's bound hides it); (c) the serving glue's 16-level bound and (d)
  its check of the level made against the defaults: tests/exact calls the serving export from C with 17 and 16 levels,
  and with none over the hostile implementation, which now answers 11_0 and 11_1 in turn to an empty list (src/
  glue_record.rs), so 11_1 is refused as E_FAIL and nothing crosses; (e) Release's count and (f) the generation a
  reference of the glue is tied to: COM's objects_tests.rs (Release answers 1 then 0; two stale references of an
  over-released object dropped after its word holds a later object give back nothing of it); (g) the unreachable branch
  after `UnknownFound::find` is removed from the generator (in all three APIs).
- **Second objects of every kind**: a creation named Create or Enum, or an export named Create, makes a second object
  too; the DXGI suite now holds a second object of each of its 16 kinds, and so do the Direct3D 11 suite's DXGI kinds.
- **Row 2870** (and 2679) did not compile: a fixed array built by `from_fn`, whose length only the call gives, is planted
  as the array read with each element defaulted (or none of the call's own type).

### U.2 The non-blocking list
- The C tests link on aarch64 Linux: build.rs names the C library and libgcc again after the archive, and reruns when
  CFLAGS changes. The exact tests take a lock, so the default thread count is safe.
- DXGIDisableVBlankVirtualization, which MinGW's dxgi.a lacks, is looked up in the loaded dxgi.dll at each call and
  called when it is there (E_NOTIMPL only when it is not): 4 marked lines of the DXGI direct crate, type-checked for
  windows-gnu and -msvc; it runs only on Windows (AC9).
- The plant runner judges CAUGHT only when a test program failed, and runs again a plant whose build the machine broke
  (a full disk, a killed link): the ARM machine's disk filled twice this run, and an earlier runner would have counted
  such a build as caught (none of this run's or the last run's CAUGHT verdicts was: each names a failing test).
- Not done: tools/api-crate-generator/plant-khronos.py is the Khronos half's (orchestrator's ruling); the interface gap
  of a Direct3D 11 resource passed as DXGI's Resource needs a design ruling.

### U.3 The bar at the tip (07ee66ec3, then 09a61633a which adds one test; logs d3d/run-1128b/)
The lists at the tip equal the last run's final lists row for row except rows 2679, 2719, 2721, 2723 and 2870 (the plant
tool's new form for `from_fn` arrays), which are run again. A row counts as carried only when an earlier run caught the
same text and only tests were added since; every other row ran at the tip (job gacd8/20261128-201125-3368637, 12
copies, no incremental builds).

| List | Rows | Carried caught | Run at the tip | Caught | Survived | Hung | Invalid | Never run |
|---|---|---|---|---|---|---|---|---|
| Direct3D 11 | 3,201 | 2,953 | 248 | 248 | 0 | 0 | 0 | 0 |
| DXGI | 866 | 866 (837 by the last runs, 29 by this run's earlier trees) | 0 | - | 0 | 0 | 0 | 0 |
| Direct3D 12 | 249 | 0 | 249 | 249 | 0 | 0 | 0 | 0 |
| Length rules | 39 | 0 | 39 | 39 | 0 | 0 | 0 | 0 |
| The check's ten plants | 10 | 0 | 10 | 9 | 0 | 0 | 0 | 0 (1 not found: the branch it planted is removed) |

Of the earlier survivors, each was run again after its test landed and caught: 2359, 2363 (the video device test), 840,
841 (the serving test of GetDC and ReleaseDC), the check's plants 2, 3, 4, 5 (job gacd9); the other survivors of this
run (2830, 2831, 2872, 2873, 2942, 2947, 2948) are among the 248 caught at the tip.

At 09a61633a (job gacd9/20261128-225809-3547168, ARM64, MEASURED): generated twice IDENTICAL; check, clippy -D warnings,
tests 0; exact default 0 and under AddressSanitizer 0 (0 reports); every test of the five APIs under AddressSanitizer 0
reports; the C caller honest 0, under AddressSanitizer 0, cases 753 of 755 (the 2 listed); hostile fuzz seeds 11, 12, 13
x 10M calls 0 reports each (1,909 s, 1,837 s, 1,873 s); C caller fuzz seeds 11, 12, 13 x 10M 0 reports each. Earlier this
run (gacd8): windows-gnu and windows-msvc type-checks 0. The C caller under AddressSanitizer first failed to link
(`undefined reference to 'no symbol'` in caller.o): zig's shared cache held objects written while the disk was full;
with a cache of the job's own it links and passes (MEASURED, gacd8/20261128-204951-1447550).

Next: D3, the rest of Direct3D 12, from the (heap, index) descriptor line (T.5). Not started this run.

## T. Run of 2026-11-28 morning: every plant run, two objects of a kind, the constructors from outside (logs d3d/run-1128/)

His main b9cab24fe merged with a normal merge (b979c7660; only Cargo.lock conflicted, both sides kept). Its change of
`VolatileBytes` (offsets: `read_at`, `write_at`; `read`, `write` provided; the pointer form's `part` gone) is followed
by every implementation of ours and by COM's lent memory, which now reaches the pointer bytes by offset (no new
`unsafe`). By the owner's rule of 2026-11-28 the plant lists and their runner left the repository (8a4e6060f); they,
the runner's scripts and this run's lists and verdicts live in wcontainers-scratch/graphics-api-crates/d3d/evidence/
and d3d/run-1128/.

### T.1 What the check found, fixed
- **Answers from the glue's record** (GetDesc of textures, queries, a surface and a swap chain, GetType, GetDataSize,
  GetBuffer's index): harness/whole/hostile.rs `every_recorded_answer_is_its_own_creations` and
  `a_swap_chain_answers_its_own_description_and_buffers` state each right value (the description passed, mip levels the
  full chain for 0, the dimension, the query kind's data size, an index past the count refused before the
  implementation), for two objects of each kind. It found a defect: a texture's IDXGISurface::GetDesc asked the
  implementation instead of the record, because a face (IDXGISurface2) did not count as its earlier versions; fixed
  (src/glue_write.rs).
- **Zero-only arguments**: the suite maps, unmaps and uploads into the 2D texture's second subresource (src/api.rs
  `SUITE_ARGUMENTS`); DecoderBeginFrame1 is compared (out of `SUITE_DIFFERENT`). The count-then-fill calls pass null
  in the first call and the room in the second, with no branch that could not be taken (src/glue_call.rs).
- **The serving glue's answered feature level** (the check's plant a): the hostile implementation answers a level none of
  two asked names; harness/hostile/effects.rs refuses it (E_FAIL, and what was made is given back).
- **The calling glue's 17-level bound** (plant b) and **its Unmap after a refused mapping**: tests/exact over exact.c's
  stand-in, which now counts devices made and every Unmap of another resource or subresource than the one mapped.
- **DXGI's calls the calling glue never makes** (Offer/ReclaimResources(1), CreateSoftwareAdapter's module): C calls
  them on our implementation through the serving glue and the recorder receives each value
  (`the_serving_glue_passes_dxgis_calls_the_calling_glue_never_makes`). Found: a Direct3D 11 resource's IDXGIResource
  face cannot be passed to OfferResources through the serving glue (E_INVALIDARG, MEASURED): DXGI's `Resource` is a
  kind of its own, which no Direct3D 11 object is; the test passes null elements instead. Open (T.5).
- **DXGIDisableVBlankVirtualization**, which MinGW's dxgi.a lacks: `system()` no longer links it; a function of ours
  answers E_NOTIMPL (src/glue_write.rs `NOT_LINKED`).
- **Plant tool defects** (in the scratch copy): a decode plant called its own decoder (recursion: a crash or a hang,
  never the tests' verdict; the two Direct3D 12 hangs were this); it now reads zero bytes by the field's own expression.
  A bytes argument's plant is empty bytes that compile (the two invalid plants).
- **Decoders reached only with zero bytes** (refused methods' answers): a value that holds nothing is now written as
  zero literals, so those decoders go (Direct3D 11's PackedMipDesc and TileShape, Direct3D 12's descriptor handles).

### T.2 Two objects of a kind
The suite holds a second object of each kind a creation both glues carry makes (`s<n>` beside `k<n>`); a call that
names a kind again takes the second; a second reference of several kinds whose kinds have no second object takes
another kind's object. The recorder logs every object argument by kind and identity, and the suite numbers identities
per kind in the order the drive meets them, so a glue passing one object for another of its kind is seen. The plant
lister plants a swap of every two arguments of one object type in both glues (13 plants).

### T.3 The safe system constructors from outside the direct crates
crates/direct3d-11/implementation/recorder/tests/system.rs (harness/whole/system.rs), in a crate under the workspace's
`forbid(unsafe_code)` and forbidding it again, gets d3d11.dll, dxgi.dll and d3d12.dll by `System*::system()` and checks
hostile arguments refused and honest calls answered. MEASURED (job gacdw): the three direct crates' tests/system.rs and
this one link for x86_64-pc-windows-gnu with MinGW (status 0 each). They run only on Windows (AC9).

### T.4 The bar (logs d3d/run-1128/)
| Group | At | Result (MEASURED) |
|---|---|---|
| plants/direct3d-12 (249) | dbdf7e527 | 249 caught |
| plants/lengths (39), reference tests | dbdf7e527 | 39 caught |
| lengths.rs mutants | e962bc8ac (file unchanged since) | 0 missed of 289 |
| Generator mutants, this part's 12 files since f710cf5b2 | eb40b811b | 326: 306 caught, 3 missed, 15 unviable, 2 timeouts (all four functions since rewritten) |
| Generator mutants, lines changed since | 86a8da430 / af1a8fde6 | 60: 59 caught, 1 missed (fixed); then 3 of 3 caught |
| Direct3D 11 list (3,201) | 2,100 rows carried caught from dbdf7e527 / af1a8fde6 (same row, tests only added since); 665 run at 97e290623 | 663 caught, 2 survived (2359, 2363), 436 not run (the machine was lost and overloaded) |
| DXGI list (866) | 633 carried; 210 run at 97e290623 | 204 caught, 3 survived (787, 790, 793: tested since, b18d6d894), 3 hung (killed at 1,500 s on a machine at load 300), 23 not run |
| Hostile runs under AddressSanitizer, ARM64 | 86a8da430 | every test 0 reports; hostile fuzz 3 x 10M 0 reports; C caller fuzz 3 x 10M 0 reports (753 of 755 cases); exact 0 reports |
| windows-gnu link of the four tests/system.rs | e04a4e28d | status 0 each |
| Linter (reviewable-rust da55b9d7) | eb40b811b | 31,382 findings in the five API crates (magic_literal 18,360, public_outside_interface 4,256, ...) |

Found by the plant tool itself: 402 Direct3D 11 and 62 DXGI plants of one method in several kinds' impls had all
landed on the first impl; each now names its holder (`name#k`) and they are among the rows run above.

### T.5 Next: Direct3D 12's descriptor line (D3), as designed this run
The trait takes a descriptor as `Descriptor { heap: &DescriptorHeap, index: u32 }` (interface.rs, a new mapping row for
`D3D12_CPU_DESCRIPTOR_HANDLE` passed by value, in an array or optional), because only a heap object the call holds keeps
the heap's memory alive while the system writes into it. The calling glue keeps, per heap it made (keyed by the heap's
address, which a held heap keeps unique), the heap's start (GetCPUDescriptorHandleForHeapStart), its count and type
(the creation's description) and the device's increment for that type, all asked by the safe calling-glue methods at
CreateDescriptorHeap; a descriptor becomes start + index x increment only when index < count (for a range, the range's
last) and the heap's type is the one the method writes (RTV for CreateRenderTargetView and ClearRenderTargetView, CBV,
SRV, UAV for CreateShaderResourceView, DSV for OMSetRenderTargets' depth stencil): a smaller heap or another type would
let the system write past the heap. The serving glue answers its own start per served heap (disjoint ranges it hands
out), decodes an address back to (heap, index) or refuses, and asks the implementation for the increment. Then the
heap-start getters are glued, the zero-only decoders gone this run come back fed by real answers, and the suite passes
(heap, 1) with a heap of each type (two creations of different descriptions). GPU descriptors follow with the
(resource, offset) line.

## S. Run of 2026-11-27 night: the safe system constructors, valid suite arguments, every API's plant list (logs d3d/run-1127d/)

His main 1f24bddad merged with a normal merge (bfba07972, clean). Commits, all pushed: f485f13b1, 75d363f22, 78e995e15,
6faaeb1cd, ca328ceb0, e962bc8ac, 3c1e8e8b6, c7f8c6846, 009770561 and the plant runner's last change. The x86-64 machine
was lost twice (about 15:55 to 19:20 Pacific); those hours ran on the ARM64 machine, whose disk was nearly full.

### S.1 A safe way to the system's library (the implementations track's request)

Each direct crate with a library now has `System<Api>::system()`, Windows only (src/glue_write.rs `system_library`):
an `unsafe extern "system"` block `#[link(name = "d3d11" | "dxgi" | "d3d12")]` declaring each export with the
metadata's parameters (`#[link_name = "D3D11CreateDevice"]` ...), and `system()` building `Library` from those items and
calling `new` in the direct crate's one marked block, so the promise `new` asks for is kept where the exports are
declared. Two marks a crate, reasons in src/undo.rs. Its test, tests/system.rs in each direct crate (templates/system/),
is `#![forbid(unsafe_code)]`: hostile arguments refused before the system sees them (a software module, the
switch-to-reference flag and an undeclared flag, 17 feature levels; DXGI's debug and an undeclared factory flag; an
interface no device has), and an honest call gets its object (WARP at 11_0, a factory, a device). MEASURED: windows-gnu
type-check of the three direct crates' tests status 0 (x86 job gacd 20261127-213114, ARM job gacd 20261128-010350).
Not run: it needs Windows (AC9). The serving side is checked by `refusals_through_glues` (S.2).

### S.2 What the comparison now covers (the check's blocking 2)

- `SUITE_DIFFERENT` accepts only a line of what the implementation received, never an answer, and only 7 methods remain
  (GetImmediateContext 0 to 3, GetDevice, GetClassLinkage: answered from the glue's record, no arguments). The suite's
  invalid arguments became valid ones in src/api.rs `SUITE_ARGUMENTS` (CreateBuffer, CreateTexture1D/2D/3D with initial
  bytes of exactly the rule's length, UpdateSubresource(1), Map, Unmap, IASetVertexBuffers, the UAV slot, the swap
  chain's description, GetBuffer, CheckFeatureSupport, and the one value each pin passes), and the calls the calling glue
  makes of its own are taken out by `SUITE_EXTRA_CALLS` (the buffer's description for Map and UpdateSubresource, the
  multithread protection of D3D11CreateDevice(AndSwapChain)). Makers that create come first, those by interface id only
  after; a compared call that hands out an interface by id asks for one the implementation has.
- The recorder logs which objects an argument holds (an optional object, each element of an array of objects); a
  mapping's pitches are compared; a union has a known value the same in every member (src/glue_hostile.rs
  `union_known`), and each union codec has a test that a member given alone is written.
- `refusals_through_glues` (each recorder): the whole drive through both glues reaches no refusal entry of the serving
  glue, so a calling glue that forwards what it should refuse (the check's plant c, a GPU address) fails it.
- tests/exact: `the_serving_glue_passes_what_the_calling_glue_pins` (a raise flag, breaks turned on, a software module
  reach the recorder through the serving glue) and `one_byte_past_the_lent_memory_is_stopped` (under AddressSanitizer,
  C touching one byte past the lent memory of a buffer and of each texture shape is a heap-buffer-overflow).
- The calling glue passes a pin's one value (0, false, null) as a constant; codecs nothing reaches are not written.

### S.3 The bar

| Group | At | Total | Caught | Survived | Other |
|---|---|---|---|---|---|
| lengths.rs, cargo-mutants (unit tests and exact tests, dev profile: overflow checks on) | e962bc8ac | 289 | 281 | 0 | 8 unviable |
| plants/direct3d-12.tsv | e962bc8ac (86), then with the runner fix (164) | 250 | 250 | 0 | 0 invalid; plant 87 hung (killed at 600 s) |
| plants/lengths.tsv, reference tests | 009770561 | 39 | 39 | 0 | 0 |
| plants/lengths.tsv, exact C tests under AddressSanitizer | 009770561 | 39 | 39 (the four `lent_length_*.over` among them, by `one_byte_past_the_lent_memory_is_stopped`) | 0 | 0 |
| fuzz under AddressSanitizer, 3 seeds x 10M: hostile set / C caller | e962bc8ac | 6 runs | status 0, 0 reports | | |
| plants/direct3d-11.tsv (3,201; stage command: the direct crate's unit tests, the recorder's comparison and refusal count) | e962bc8ac to 009770561 | 2,305 judged | 2,217 | 23 | 5 invalid, 60 hung (killed at 900 s, most likely builds on a loaded machine), 896 not run |
| plants/directx-graphics-infrastructure.tsv (867) | e962bc8ac to 009770561 | 702 judged | 686 | 13 | 3 hung, 165 not run |
| generator, this run's functions at the tip (`--re`; answer_summary, presence_of, argument, read_value, union_known, without_unused_codecs) | 64ddf38a1 | 83 | 78 | 0 | 3 unviable, 2 timeouts (an endless loop each), the run stopped before its end |
| generator, the whole diff since f710cf5b2 | e962bc8ac | 345 | 294 | 37 | 14 unviable; most survivors since fixed (S.4) |

Verdict logs: d3d/run-1127d/gacdpx-verdicts.log (Direct3D 11), gacdpg-verdicts.log (DXGI), gacdp12-verdicts.log.

### S.4 What survives, and why (to fix next, in this order)

- Direct3D 11 and DXGI plants judged under an earlier suite and fixed since (to be rerun at the tip with the full
  command): the mapped pitches (650, 651), GetType and Buffer::GetDesc of a buffer (the new probe in the recorder's
  hostile tests, which the stage command does not run), SetPrivateDataInterface's object (the suite now passes one),
  IDXGIFactory5::CheckFeatureSupport's feature.
- Answers the serving glue gives from its record (GetType of each texture, GetDesc of textures, queries, views, a
  surface and a swap chain, GetBuffer): the suite does not compare them (the recorder is never asked); the probe of S.2
  covers a buffer only. Next: compare each with what its creation passed, for every kind.
- Arguments the suite passes as zero where zero is the only valid value it has: a buffer's subresource for Map, Unmap and
  UpdateSubresource(1), RSGetViewports' and RSGetScissorRects' counts. Next: map a texture's second subresource.
- Single cases: SetMultithreadProtected's value in the glue's own call, set_marker, SetMuteDebugOutput, the shader trace
  registers, DecoderBeginFrame1's arrays, the video device's feature check and key exchange, DXGI's
  Offer/ReclaimResources, CreateSoftwareAdapter, GetDisplayModeList1's out count, two InfoQueue filters.
- 63 hung and 1,061 not run: to rerun with fewer copies at once and a longer limit.
- The generator's remaining survivors at e962bc8ac outside the functions fixed: known_value's tuple salts,
  recorded_method (4), Shapes::zero, codecs' newtype detection.

### S.5 Not done this run

D3 (the (heap, index) line, (resource, offset), the pipeline states, the unions holding resources, ExecuteCommandLists,
Map), the Direct3D 12 hostile set, D2, A6, A7: not started; the run's time went to the bar above and to two losses of
the x86-64 machine.

## R. Run of 2026-11-27 evening: values compared, plants committed, mutation runs (logs d3d/run-1127c/)

Merged origin/graphics-api-crates d2cd0e0c4 (055ce667f, clean); his main ac696ea19 already inside (count 0). Commits:
db940d1ee, ebc7e6ac6, 24582daa0, 7051deefa, 0bcfa1fbc, 3304a1492 (all pushed).

### R.1 Every answer compared with what the implementation gave (FIX 1)

- The recorder answers KNOWN values: every integer 1 to 126 by a salt of the method and field, `true`, enumerations
  and handles non-zero, every structure a literal of known fields, made from the interface crates' text only
  (src/glue_hostile.rs `Shapes`), never from the glue's decoders (the check's point (i): the reference shares no code).
  It writes known bytes into every caller's buffer it is lent, and logs every argument it receives.
- The suite passes KNOWN arguments (enumerations a declared non-zero value no special line refuses, one element in every
  array, an object it holds where one is optional) and notes, for every method both glues carry to the implementation,
  its answer (`Debug`, every field; an object named only as one), the caller's bytes after it, and what the
  implementation received. `every_answer_and_argument_equals_the_reference` (the recorder's conformance_through_glues)
  drives the recorder directly and through both glues and compares line by line; a method that differs by design is
  named in src/api.rs `SUITE_DIFFERENT` with the reason (28 lines: debug breaks and exception modes refused, the
  immediate context and a context's device answered from the glue's record, multithread protection turned on, a row
  clearing bit 0, and the suite's own known arguments past documented ranges); any other difference fails.
- Counts by method (the generator's ANSWERS lines, MEASURED report d3d/run-1127c/report.txt):

| API | plain data, every field | a status only | holds objects (all but identity) / object or failure / object or none / list of objects | returns nothing (arguments compared) | answered by a glue's record (not the implementation's) | not glued |
|---|---|---|---|---|---|---|
| d3dcommon | 1 | 1 | 0 / 0 / 0 / 0 | 0 | 0 | 2 |
| DXGI | 74 | 51 | 3 / 24 / 1 / 1 | 17 | 11 | 15 |
| Direct3D 11 (with the DXGI faces its kinds answer) | 201 | 99 | 19 / 69 / 11 / 21 | 132 (+3 compared by the bytes they write) | 30 | 51 |
| Direct3D 12 | 6 | 6 | 0 / 9 / 0 / 0 | 12 | 1 | 19 |
| COM | (no methods: IUnknown is the bookkeeping's, tested by its own tests) |

  Not compared: an object's identity (an object comes back "an object"); the 42 methods a glue answers from its record
  (descriptions recorded at creation, the immediate context; compared with that record by the slice's round trip and
  the hostile probes, not by this test); the not-glued (both glues refuse, the hostile tests check the refusal).
- The check's three plants (d3d12 plant list, last three lines): CAUGHT, each by `every_answer_equals_the_reference`
  at suite.rs:2029 (MEASURED, job gacdp3 at ebc7e6ac6, `PLANT 248 checker.serve-getdesc-garbage: CAUGHT status 101`, 249,
  250 the same).

### R.2 The exact C tests catch what only the reference caught (FIX 2)

tests/exact now also makes BC2 and BC3 textures (2D off the block grid, 3D, a full chain) and the four 96-bit formats
(1D array, 2D, 3D), hands every box past an edge to both glues (the serving glue gets one byte and must refuse before the
implementation; the calling glue gets the whole subresource plus 64 KiB and must refuse before the system), and COM's
shadow memory is exactly the length lent under the `c-caller` feature (`exact-shadow`, lent.rs), so that a touch past
what the glue lends is outside the block. MEASURED (job gacd 20261127-152343, 24582daa0's tree): "EXACT SERVING: 21
resources created, 996 uploads, 312 boxes past an edge refused, 97 maps"; "EXACT CALLING: 622 short bytes refused, 996
exact uploads, 312 boxes past an edge refused, 406 maps"; under AddressSanitizer status 0, 0 reports.
Plants (plants/lengths.tsv, 39: each rule one byte under and over, and the checks' seven), MEASURED jobs gacdl1/gacdl2
(24582daa0) and gacd 20261127-170918 (the two whose `const fn` the runner missed, rerun): reference tests 39 of 39
CAUGHT; exact under AddressSanitizer 35 of 39 CAUGHT, among them all four the check named: bc2-eight-bytes,
r32g32b32-as-8, lent-rows-minus-one, box-past-accepted, each `ERROR: AddressSanitizer: heap-buffer-overflow`. Survived
under the exact tests: `lent_length_*.over` (4): lending one byte more of the glue's own memory is no access a C caller
touching only the documented bytes can see; the reference tests catch all four.

### R.3 The default-deny branch for an unjudged UINT64 (FIX 3)

The judging is now one function, `uint64_refusals` (src/glue.rs); generator tests `an_unjudged_uint64_refuses_the_method`
(the fence's value with its line taken out of the table, and a UINT64 no line ever held: each refused with "a UINT64
src/api.rs has not judged an address or a number"), `a_judged_number_passes`, `addresses_refuse_the_method_by_their_kind`.
MEASURED: generator tests status 0 in every job of this run.

### R.4 The Windows-target setup for the implementations track (FIX 4)

wcontainers-scratch/graphics-api-crates/d3d/wintool/: flake.nix, flake.lock, rust-toolchain.toml (Rust 1.99.0 with
x86_64-pc-windows-gnu and -msvc), check-windows.sh, README (three lines). MinGW's gcc/g++ 16.2.0 come in as
`CC/CXX/AR_x86_64_pc_windows_gnu` only (as a shell input the cross compiler also became the host's `CC` and broke the
host's build scripts), with mcfgthread's headers added (`CXXFLAGS_x86_64_pc_windows_gnu`). MEASURED (job gacd-win
20261127-161938 on the implementations branch 398a91f7b with its submodules filled): `wcontainers-shader-converters-linked`
builds for windows-gnu (libdxbc_spirv.a, libdxil_spirv.a written by MinGW's g++); the windows-gnu check then stops only
in `wcontainers-directx` (733) and the Direct3D 12 front's examples (169, 415): `unsafe` under the workspace's `forbid`,
the implementations track's code, not the toolchain. windows-msvc: crates without C or C++ build scripts only (no MSVC
compiler here): the three direct crates status 0.

### R.5 The test bar: plants and the mutation tool

| Group | Run at | Mutants or plants | Caught | Survived | Unviable / invalid | Not run |
|---|---|---|---|---|---|---|
| generator, lines changed this run and the last (cargo-mutants `--in-diff`, oracle tests/written.rs) | 7051deefa | 193 | 157 | 30 | 6 | 0 |
| lengths.rs (cargo-mutants, suite: the crate's unit tests and the exact C tests, release) | shards 0 to 2 at 7051deefa, 3 to 5 at 3304a1492 | 289 | 200 | 81 | 8 | 0 |
| plants/direct3d-12.tsv (a field of every copy function, an argument of every call each way, the check's 3) | 0bcfa1fbc | 250 | 209 | 23 | 18 (an object or a structure with no other value to name) | 0 |
| plants/lengths.tsv, reference tests / exact under ASan | 24582daa0 | 39 / 39 | 39 / 35 | 0 / 4 | 0 | 0 |

Survivors, each with why (MEASURED lists in d3d/run-1127c/):
- Generator (30, mutants-generator-missed.txt): 8 in codecs' `first_values` and flag detection (src/glue_hostile.rs
  1308 to 1331), superseded this run by `Shapes` and reached by nothing: to remove; 7 in `known_value`'s tuple salts
  and `answer_summary`'s variable names (equivalent: the output differs only where no set has a tuple answer); 4 in
  `recorded_method` and 2 in `uint64s` (fixed arrays of UINT64: none in the set); 5 in `with_dev_dependencies` and
  `returned_structures_through_pointers` and 2 in `write_direct`, paths the five APIs never take; 1 `Shapes::zero`,
  1 `argument`. Not reached for the committed set; each is to be removed or given a set that reaches it.
- lengths.rs (81, mutants-lengths-missed.txt): the description checks and the derived getters, which no test of this
  suite gives a documented value: checked_swap_chain 18, checked_texture_1d/2d/3d 23, within_served_bound and its four
  forms 10, padded_extent 3, resolved_texture_* 3, type_of_* 4, data_size_of_query 7, checked_buffer 2, total, mips;
  the 12 of data_size_of_query, type_of_buffer and checked_buffer were shards 1 and 2 at 7051deefa, before the tests
  `data_size_of_every_query_kind_is_its_documented_structure` and `a_buffer_is_of_the_buffer_dimension_and_checked_by_
  its_documented_ranges` (3304a1492; not re-measured). Next: tests from Microsoft's pages for the swap chain's,
  textures' and the served bound's rules, then a rerun of these mutants (`cargo mutants --re`).
- Direct3D 12 plants (23; jobs gacdp1 to gacdp3 at 0bcfa1fbc, logs plants-d3d12-0bcf-{1,2,3}.log; the first run at
  ebc7e6ac6, before known arguments, had 108 survivors): the unions D3D12_CLEAR_VALUE and D3D12_DEPTH_STENCIL_VALUE (5:
  a union is passed as zero bytes, its members reading the same bytes); D3D12_RANGE and the CPU and GPU descriptor
  handles (6: Unmap and the handles are not carried to the implementation through both glues, so nothing compares
  them: reached by nothing in the suite); and 12 arguments that are optional objects or their pointers
  (SetCompute/GraphicsRootSignature, CreateCommandList's and Reset's initial state, SetDescriptorHeaps, Unmap, the
  clear value's and the query heap's pointers): the recorder logs an object as "an object", so passing none instead of
  one is not seen. Next: log whether an optional object is there, and carry Unmap and the handles (D3).
### R.7 The claim at 3304a1492 (pushed; x86-64; logs claim-3304a1492-*.log)

| Bar | Result (MEASURED) |
|---|---|
| Generator build, its tests (the three UINT64 tests among them); written twice; equal to the tree | 0, 0; IDENTICAL; SAME AS WRITTEN |
| check, clippy -D warnings (22 packages); windows-gnu, windows-msvc type-check | 0, 0; 0, 0 |
| Tests (the comparison through both glues among them); under AddressSanitizer | status 0; status 0, 0 reports |
| C caller honest, default and AddressSanitizer | 0, 0: "cases 753 of 755, exports 9 of 9; never reached 2 = unreachable listed 2" |
| Exact C tests default and AddressSanitizer; lengths reference tests | 0; 0, 0 reports; 0 |
| Fuzzing under AddressSanitizer, 10M calls: hostile set / C caller | seed 11: 0 (1,475 s; 625,966 lies, 0 panics back; with known arguments ten times the work of a2f3a88d0's 117 s) / 0 (100 s); seeds 12, 13: 0 and 0 (1,434 s and 1,425 s; 546,371 and 938,934 lies; 0 panics back) / 0 and 0 (221 s, 222 s); 0 reports in all six |
| Lines naming `unsafe` | COM direct 95, d3dcommon direct 63, DXGI direct 2,548, Direct3D 11 direct 7,115, Direct3D 12 direct 784: unchanged from c6339e7a7; interface, recorder, hostile, conformance crates 0 (the hostile and recorder 1 is `#![forbid(unsafe_code)]` of their tests) |
| Linter | not run this run: its source copy (.gacd/lint) was moved away by the last run and no binary was left on the machine |

### R.6 Not done this run, and why

D3's 11 remaining Direct3D 12 methods, the Direct3D 12 hostile set, D2, A6 and A7: not started; this run's time went to
the bar above. Next in order: D3 (the (heap, index) line first), waiting on nothing.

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
