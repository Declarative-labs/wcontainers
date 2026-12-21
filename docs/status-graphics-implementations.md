# Status: graphics implementations

**Before any build of a fresh clone:** run `git submodule update --init --recursive` (or fill
`crates/shader-converters/implementation/linked/dxbc-spirv` and `dxil-spirv`, with dxil-spirv's spirv-headers, from a
local copy at the same commits: dxbc-spirv 6196cc6c, dxil-spirv 510991e7, spirv-headers c63848ec). Without them every
target that needs `wcontainers-shader-converters-linked` stops in its build script ("dxbc-spirv is missing"), which
looks like a failure of this track's code and is not.

The brief is orchestrator/restart-2026-11-25/brief-graphics-implementations.md in the scratch folder. Logs of every
run named here are in the scratch folder graphics-implementations/.

## GI1, the graphics tree on main (2026-11-25)

- Base: main 95bceadf0. The graphics folders, third_party and five status files come from graphics-layout 97e1daafe
  by path, unchanged except the nine lints tables, which inherit the workspace as main's did, and their TODO lines.
- `cargo check --all-targets`, x86-64 and ARM64, Mesa off: every graphics package exits 0 except
  wcontainers-gpu-webgl (its library holds unsafe code, which the workspace forbids; 161 lines by the one counting
  method of the SECURITY section, 160 as first written) and
  wcontainers-shaders (only through its dev-dependency on gpu-webgl). Mesa on, x86-64: wcontainers-nir's library
  fails (59 errors), wcontainers-opengl through it.
- Tests, both machines: gpu 37, gpu-test 202, shader-converters linked 7 and contained 7, directx-graphics-infrastructure
  13, graphics-test 16, direct3d-11 69 pass; gpu-webgpu 8 pass and 121 stop at the test helper, which refuses an
  adapter that is not a GPU.
- With the old lints table in a scratch copy only: shaders 157 (5 ignored), gpu-webgl 17, nir 41 (2 ignored),
  opengl 11 pass, and the wasm32 check exits 0, as on graphics-layout.

## GI2, the WebGPU suite on lavapipe (2026-11-25)

- The build machines have no GPU. Mesa's lavapipe, from the pinned Mesa that crates/nir/mesa builds (108 s on the
  x86-64 machine), is their Vulkan driver: the WebGPU tests now take its software adapter when `VK_DRIVER_FILES` or
  `VK_ICD_FILENAMES` names its manifest, and still refuse a software adapter otherwise.
- `cargo test -p wcontainers-gpu-webgpu` with `WEBGPU_API=vulkan`, both machines alike: 124 passed, 4 failed,
  2 ignored (before: 8 passed, 121 stopped at the adapter). The 4 failures, none ours:
  - `bc_textures_read_back_as_written_and_bc6h_and_bc7_sample_exactly`: lavapipe's own BC decoder differs from ours
    by up to 1.1e-2 (BC4 signed), 3.9e-3 for the 8-bit formats.
  - `depth_and_stencil_parts_copy_and_read_back_exactly` and the shared suite's
    `a_copy_within_one_depth_or_stencil_subresource_moves_the_region`: lavapipe stores `depth24plus` scaled by
    2^24 - 1 with rounding, so 4 of 32 texels are one step of 2^-24 off (0.6249999 for 0.625), a last-bit
    difference of the kind two real devices show.
  - `present_shows_the_frame`: the test reads a window only on Windows and macOS.
  - Ignored as on the desktop's Vulkan: `wireframe_fill_matches_direct3d` (Vulkan's line rules; the solid cell
    matches) and the BC one-step comparison.
- Found by it and fixed: a NaN copied from `r32float` into `depth32float` by a draw stayed whatever the device's
  depth clamp made of it (lavapipe: one); the copy's program now writes zero, as plan 4.12 lists and as the
  RTX 3080 and Apple M5 did.
- fmt and clippy (`--all-targets --no-deps -D warnings`) of wcontainers-gpu-webgpu exit 0.

## GI3, gpu becomes the interface (started 2026-11-25)

- Step 1 done (decision D3 of the brief): `dispatch`, `capture_vertices`, `create_resource_table`,
  `write_resource_table`, `write_timestamp` and `timestamps_disjoint` have no default; each implementation that
  lacked one now answers `GpuError::Absent` itself (Gl, WebGpu, the recorder and the three test recorders; gpu-webgl's
  tracer already forwarded each). No answer changed. The front hunks are the two test recorders of direct3d-11 and
  directx-graphics-infrastructure only.
- Both machines: checks as after GI1; gpu 37, gpu-test 202, directx-graphics-infrastructure 13, direct3d-11 69 pass;
  in the scratch copy shaders 157, gpu-webgl 17, opengl 11 pass and wasm32 exits 0; WebGPU on lavapipe as GI2;
  fmt and clippy `-D warnings` exit 0 on the six crates touched. nir's 41 pass on x86-64.
- Found, not caused by this: on ARM64 nir's tests do not link with Mesa on (ld.bfd: `_mesa_reference_shader` and
  others defined in both libmesa and Mesa's glsl standalone scaffolding). The graphics tests had only ever run on
  x86-64. Left for GI8.
- Step 2 done (decision D4, second run): `StandaloneGpu: Gpu` with `type Config`, `type NewError: Debug` and
  `fn new(config) -> Result<Self, Self::NewError>`. Implemented by the recorder (`RecorderConfig { caps }`, its
  default the full caps, never fails), WebGpu (`WebGpuConfig { adapter, device, queue }`, never fails) and Gl
  (`GlConfig { angle, off }` natively, `{ context, off }` in the browser; the error is ANGLE's text). The inherent
  constructors stay until GI4 moves every caller onto the suite. Two tests build a recorder from its config.
- Both machines, after main e6672b3eb was merged in: every graphics package checks with `--all-targets` exactly as
  after GI1 (gpu-webgl's library 166 errors, 165 of them `unsafe`; shaders only through it; its library exits 0);
  gpu 37, gpu-test 204 (202 and the 2 new), shader-converters linked 7 and contained 7,
  directx-graphics-infrastructure 13, graphics-test 16, direct3d-11 69 pass; clippy `-D warnings` and fmt of gpu,
  gpu-test, gpu-webgpu exit 0; Mesa builds (120 s ARM64, 132 s x86-64); in the scratch copy shaders 157 (5 ignored),
  gpu-webgl 17, opengl 11 pass, nir 41 (2 ignored) on x86-64 and does not link on ARM64 as before; wasm32 exits 0;
  WebGPU on lavapipe 124 passed, 4 failed, 2 ignored, the same four as GI2.
- Cargo.lock: main's lock lacks the two observation-collector packages; cargo adds them (15 lines), the same on both
  machines. No graphics package's version changed.
- Next: steps 5 and 6, the crate made by the tool's layout (`[lib] path = "interface.rs"`): the trait, its data and
  constants in interface.rs and `pub mod` data files; the shared code (`Helpers`, `PassTracker`,
  `OcclusionCounter`, the inherent methods of `FormatCaps`, `TextureDesc`, `ShaderModule`) as split impl blocks in
  sibling files, each `stray_source` they raise listed; the three free functions become methods
  (`generate_mips_by_draws` of `Helpers`, `color_target_bytes` and `helper_binding` of their data types). Public
  paths move into the data modules, so the users' imports change: 34 files outside gpu use those three functions and
  about 230 files import from the crate; each front hunk is an import or path only.

## The second run (2026-11-25)

- ORCHESTRATOR RULINGS taken in: the graphics API crates track owns the OpenGL ES with EGL crate and the Mesa
  compiler crate, so this track writes no glue and no marked `unsafe`. What each trait must offer, call by call,
  with what is lent and for how long, is in the scratch folder's graphics-implementations/NEEDED-FROM-API-CRATES.md
  (A: OpenGL ES, 145 GL ES calls of gpu-webgl, 10 extension calls, the EGL calls, the browser route, the reference
  renderer's desktop GL and Vulkan for the API track to place; B: Mesa's compiler, its 45 bridge functions, 43 in
  mesa.rs and 2 in direct.rs, and the flat form). Where code that implements no trait lives is not the owner's question: shaders stays a plain library crate;
  its `stray_source` findings stay listed below.
- What does not build under `forbid` until those traits exist, and why: gpu-webgl's library (every glow call is an
  `unsafe fn`, and so are the EGL calls taking pointers and the extension calls; no safe route exists without the
  OpenGL ES crate), shaders' tests and directx's `webgl` feature through it, and with Mesa on nir's library (59
  errors: mesa.rs and direct.rs's bridge calls) and opengl through it. They are not hidden behind a feature or a
  lowered lint.
- The check's other blocking and non-blocking points were not found: neither this file nor any page of the scratch
  folder holds them (searched for the branch name, GI1 and the check's folder, which holds only its job logs). Its
  logs show only what is known (gpu-webgl and shaders under `forbid`). They are repaired when the orchestrator
  passes them on.
- Linter da55b9d7 (x86-64 machine, no model key, so the model's rules report unanswered): layout findings in the
  nine crates are as at GI1 (stray_source 169, conformance_missing 7, crate_not_member 1; also
  depends_on_implementation 14, shader-converters' conformance_untested_method 1, test-window's 6, none from this
  run). The new code adds no layout finding; its text findings are the model's unanswered summaries and names,
  which need the key on the Mac.
- For the Metal track (`graphics-metal`, `MetalGpu<M>`): add the six required methods (`dispatch`,
  `capture_vertices`, `create_resource_table`, `write_resource_table`, `write_timestamp`, `timestamps_disjoint`),
  answering `GpuError::Absent` where it lacks one; implement `StandaloneGpu` with a plain-data config holding its
  Metal value (`MetalGpuConfig<M> { metal: M }`, `NewError = Infallible`); after GI3's steps 5 and 6 change its
  imports to the data modules; at GI4 move to `crates/gpu/implementation/metal`, export only `MetalGpu` and its
  config, drop the inherent `new`, and run the conformance crate's `tests!` from its suite.

## The third run (2026-11-26): GI3, GI4 and GI5 done, GI6 measured

### The last check's blocking point

- It found one: the run did one step and stopped although nothing waited. This run took GI3 to its end and went on
  through GI4 and GI5 and GI6's measurement. The check's own jobs (gi-check-r2) were stopped by the machines after
  51 s and 58 s (exit 143), so they hold no other finding.
- His main ac696ea19 ("verus compat", crates/executor/interface.rs only) was merged in first (65104afb4); no
  graphics crate names the executor.

### GI3, gpu as the interface crate (bcf7e0175)

- crates/gpu: `[lib] path = "interface.rs"` (the tool's template, written by hand: the tool is not run on the Mac).
  interface.rs holds `Gpu`, `StandaloneGpu`, the call data (`IndexSource`, `RingKind`, `FanOrLoop`, `ClearValue`,
  `PrepareDesc`, `Object`) and the four constants. Twelve `pub mod` data files: caps, draw, error, format, helpers,
  occlusion, passes, reflect, resource, shader, slow, state. Users import from them (`wcontainers_gpu::format::Format`).
- The shared code is impl blocks of the interface's own types in sibling files (the 14:10 ruling): caps_methods,
  defaults (the provided methods' helpers and `Helpers::generate_mips_by_draws`), format_methods
  (`Format::color_target_bytes`), helpers_methods, occlusion_methods, passes_methods, reflect_methods
  (`ShaderStage::helper_binding`), resource_methods, shader_methods; tests in defaults/tests.rs,
  helpers_methods/tests.rs and slow_tests.rs. The free functions became associated functions of those types.
- Plain data needs public fields, so `Helpers`, `PassTracker`, `OcclusionCounter` and their parts are public now:
  `Builtin`, `MipRead`, `Builtins`, `HelperRing`, `KeptRange`, `KeptDraw`, `PooledTexture`, `TemporaryTarget`,
  `OpenPass`, `PassQueries` (renamed from the private names so that no glob import meets `Range` or `Open`).
- Front hunks: imports and paths only (MEASURED: every changed line outside the graphics crates is a `use` line or
  a path, or the same statement rewrapped by rustfmt), in direct3d-11, direct3d-12, directx,
  directx-graphics-infrastructure.
- MEASURED, both machines: every graphics package checks with `--all-targets` exactly as after GI1 (gpu-webgl's
  library 166 errors, 165 of them unsafe; shaders through it; nir with Mesa 59; opengl through nir); gpu 37,
  gpu-test 204, direct3d-11 69, directx-graphics-infrastructure 13, graphics-test 16, shader-converters 7 and 7
  pass; scratch copy: shaders 157 (5 ignored), gpu-webgl 17, opengl 11, nir 41 (x86-64; ARM64 does not link, as
  before), wasm32 exit 0; lavapipe 124 passed, 4 failed (GI2's four); clippy `-D warnings` and fmt exit 0.
- Linter da55b9d7 on crates/gpu: interface_item 0, item_out_of_order 0 (`cargo reviewable format` changed nothing),
  stray_source 12 (the sibling files above, by the 14:10 ruling, which the linter does not know yet; the linter's
  branch `ruled-2026-11-25` accepts own-type impl blocks), explicit_shared_error 1 (`GpuError` is the error of 31
  methods; the rule's exclusion needs his word, so it is listed for his review of interface.rs).

### GI4, the conformance crate and three implementations (44f91fef7)

- crates/gpu/conformance (`wcontainers-gpu-conformance`, only target suite.rs): gpu-test's suite and its draws and
  routes in one file (the linter takes suite functions only from suite.rs), each suite function taking its back end
  by value; `suite!` is `tests!($value; StandaloneGpu: yes)` in the tool's fixed shape. gpu-test's `Host` trait is
  gone. `present_shows_the_frame` needed the host to read its window, so the suite has `presents_cleared_frames`
  (window 1, four surface calls, device still working) and each implementation reads its own window in its own test
  (recorder: unit test; webgpu: tests/surface.rs and tests/present.rs; webgl: tests/suite.rs).
- Seven suite functions added so the suite calls every method (`slow_paths_are_counted_and_warned_once`,
  `ring_writes_place_each_part_at_an_aligned_offset`, `binding_sets_of_one_layout_share_its_key`,
  `fences_are_done_once_waited_on`, `fans_cover_their_triangles`, `clear_texture_fills_every_texel`,
  `absent_abilities_answer_absent`). 51 suite tests.
- crates/gpu/implementation/recording (`wcontainers-gpu-recording`, was gpu-test): `Recorder` and `RecorderConfig`
  are declared in implementation.rs, their fields crate-private; the old tests are unit tests (unit_tests/);
  conformance_run.rs is one invocation. The package wcontainers-gpu-test is gone.
- crates/gpu/implementation/webgpu and webgl (packages keep their names): moved as folders, every path out of them
  two levels deeper. `WebGpuConfig` is plain data now (`backends`, `software`): `new` opens the adapter and device
  itself (a native wgpu request answers at once), so conformance_run.rs is one invocation. The browser builds from its
  own device through the inherent constructor.
- webgl keeps a private `Host` trait in examples/common/checks.rs (its own checks make two devices and read a window;
  moved there from gpu-test, not new): a `trait_outside_interface` to settle at GI7. Its ANGLE host moved to
  examples/common/angle.rs, with the one Windows `unsafe` line (`add_window`); webgl's count is unchanged (161 by the one counting method; 160 as first
  written).
- MEASURED, both machines: recording 212 (161 unit, 51 suite), gpu 37, direct3d-11 69, dxgi 13, graphics-test 16;
  webgpu on lavapipe 131 passed, 5 failed, 2 ignored: GI2's four and `presents_cleared_frames`, which fails for the
  same reason as `present_shows_the_frame` (no window on the build machines: "no window of that number was
  registered"); scratch copy shaders 157, gpu-webgl 17, opengl 11, nir 41 (x86-64), wasm32 exit 0; clippy and fmt
  clean.
- Linter on crates/gpu at GI4: trait_not_implemented 0, conformance_missing 0. conformance_not_run 3:
  webgl/conformance_run.rs starts with `#![cfg(windows)]` (ANGLE is Windows only; without it the suite fails on
  Linux), and the two browser pages (webgpu examples/scenes/suite.rs, webgl examples/browser.rs) call suite functions
  one per page. conformance_untested_method 1: `StandaloneGpu::new`, which the tool's fixed shape gives no group test
  (the same finding his shader-converters interface has). Not in GI4's bar and listed: public_outside_interface
  (the implementations' inherent constructors and methods; recording 123, webgpu 175), implementation_folder 2
  (webgpu's and webgl's own test and example targets), unparsed 63 (`#[path]` into graphics-test).

### For the Metal track (what section 4 of its status lists, checked against this layout)

- `crates/gpu/interface.rs` exists; the imports become `wcontainers_gpu::{Gpu, StandaloneGpu, caps::Features,
  error::GpuError, resource::BindingEntry}`.
- crates/gpu/implementation/metal is the folder; members already match `crates/*/implementation/*`.
- conformance_run.rs must be one invocation, e.g. `wcontainers_gpu_conformance::tests!(<wcontainers_gpu_metal::
  MetalGpu<..> as wcontainers_gpu::StandaloneGpu>::new(..config..).expect(".."); StandaloneGpu: yes);`. The shared
  suite's six new programs go into crates/gpu/conformance/suite.rs (one file), each suite function taking `mut b: B`,
  and into `tests!` in file order. `presents_cleared_frames` presents into window 1, so a value made for the suite has
  window 1 where it can.
- New provided methods (GI5) have defaults, so Metal need add nothing.

### GI5, guest bytes through VolatileBytes (b62be23ec)

- `Gpu::write_buffer_from`, `write_texture_from` and `finish_read_into` take `&impl VolatileBytes`; the defaults copy
  out once and call today's methods. gpu depends on wcontainers-volatile-bytes (workspace crate).
- WebGpu overrides `write_buffer_from` (a write the queue takes now goes from the bytes into wgpu's staging memory
  through `read_to` and a sink calling `queue.write_buffer`, one copy) and `finish_read_into` (a mapped read back of
  one run goes from the mapping into the bytes, one copy). Texture writes keep the default: wgpu has no write-with
  for textures.
- Suite: three tests with bytes that change during the call (`Drifting`: every byte goes up by one after each read):
  `buffer_writes_from_changing_bytes_land_as_held`, `texture_writes_from_changing_bytes_land_as_held`,
  `read_backs_finish_into_changing_bytes`. MEASURED pass on recording (215) and webgpu on lavapipe (134 passed, the
  same 5 failed) on both machines.
- MEASURED (webgpu tests/volatile.rs, release, lavapipe, 64 x 4 MiB, three runs):

| machine | write, copied out first | write, copied once | saved | finish read, copied out | finish read, once | saved |
|---|---|---|---|---|---|---|
| x86-64 | 295,234 to 301,859 ns/MiB | 164,437 to 172,549 | 122,685 to 137,116 | 190,685 to 195,191 | 76,049 to 86,009 | 109,182 to 119,023 |
| ARM64 | 135,026 to 144,851 | 77,292 to 79,729 | 55,296 to 66,126 | 94,008 to 105,011 | 37,849 to 39,010 | 56,159 to 66,643 |

### GI6, shaders on the contained converters: the measurement

- conversion_time (crates/shaders/examples) now reports the 99th percentile beside the 95th. Release, the corpora
  on the machines (/work/probes/shaders-corpus: dxbc 191, games 973, runner 3,020 files), each converted shader's
  first conversion (what a program pays; conversions are cached), median / 99th percentile / worst, MEASURED:

| x86-64 | linked | contained |
|---|---|---|
| process's first conversion | 0.7 to 1.0 ms | 149 to 160 ms (the module's compile) |
| corpus DXBC (164) | 122 / 356 / 408 us | 311 / 641 / 782 us |
| games DXBC (467) | 286 / 15,421 us / 16.7 s | 520 / 28,816 us / 38.2 s (bf4b9f4770dfd7ca.dxbc) |
| games DXIL (350) | 493 / 39,095 / 43,247 us | 867 / 49,167 / 51,277 us |
| runner DXBC (1,399) | 157 / 556 / 1,001 us | 304 / 867 / 1,695 us |
| runner DXIL (1,327) | 230 / 562 / 687 us | 482 / 876 / 1,048 us |
| all first conversions summed | games DXBC 17.2 s, DXIL 0.76 s; runner 0.57 s | games DXBC 39.0 s, DXIL 1.07 s; runner 1.12 s |

| ARM64 (95th percentile; the run started before the 99th was added) | linked | contained |
|---|---|---|
| process's first conversion | 0.5 to 0.9 ms | 316 to 328 ms |
| corpus DXBC (164) | 113 / 266 (95th) / 411 us | 285 / 540 (95th) / 849 us |
| games DXBC (467) | 289 / 2,706 (95th) us / 16.4 s | 528 / 5,303 (95th) us / 48.7 s |
| games DXIL (350) | 487 / 5,240 (95th) / 41,953 us | 927 / 9,564 (95th) / 60,100 us |
| runner DXBC (1,399) | 131 / 322 (95th) / 921 us | 231 / 532 (95th) / 1,950 us |
| runner DXIL (1,327) | 166 / 315 (95th) / 609 us | 384 / 591 (95th) / 942 us |

- The two routes' outputs: MEASURED (x86-64), the corpus test over all nine corpora with every written file kept
  (`WCONTAINERS_SHADERS_OUT`), linked and contained: 13 of 13 tests pass on each, 4,557 files each, `diff -r` 0
  lines. So the 122 of 1,284 converter calls whose bytes differ (graphics-layout pass 2: SPIR-V ids numbered
  differently, DXBC IR instructions in another order, lengths equal) give the same WGSL, GLSL, verdicts and cache
  records: INFERRED from that, the differences are in numbering and order only (C++ leaves the order of
  evaluation of call arguments unspecified, and the host compiler and wasi-sdk's clang choose differently).
- Fuzz, contained route, ARM64, 12,000 cases at the seeds 141421, 2236067 and 1732050: each seed passes (10 of 10 tests; 4,584 s, 6,091 s and 4,757 s), 0 process ends in 36,000 cases; every former process end is now a named refusal: "dxbc-spirv ran past its memory bound of 268435456 bytes" (33, 24, 27), "dxbc-spirv stopped: wasm trap" (105, 90, 78), "dxil-spirv ran past its memory bound" (9, 7, 4) among them (MEASURED, f6-*.err).
- The saved stage.rs and helper.rs hunks (SCRATCH/rename-crates/uncommitted/wcontainers-agents.patch lines 177 to
  276) READ: the domain stage's dispatch reads the tessellator's point total (`tess::POINT_TOTAL`, copied into a
  buffer at `INDICES_BINDING`) and sets `word::LISTED_TOTAL` to 1, so invocations past the total write records
  outside every clip volume, as the vertex stage already does for a listed strip (src/stage.rs reads
  `LISTED_TOTAL`). Not brought yet: it needs a tessellation draw test on a device (lavapipe), which is the next
  step of GI6.
- The removal of the linked route and its 5 `unsafe` lines waits on his question 1: the contained route costs
  150 to 330 ms once per process, about twice per shader, and 22 to 32 s more on the worst game shader, a cost a
  user would see.

### GI8 part A (READ, nothing to change)

- Both SECURITY findings were already fixed on graphics-layout, which this branch carries: the enum values from the
  C bridge are read by zerocopy's checked `TryFromBytes` (nir src/direct.rs `variant`, `deref_kind`), with the
  test `a_value_the_bridge_does_not_write_is_no_variant`; `PIPE_QUERY_OCCLUSION_COUNTER` (SAMPLES_PASSED) is
  counted (opengl src/query.rs), and `refuse` unwinds into the context's own reset instead of aborting (tests
  `a_refused_call_answers_its_dropped_value_and_its_context_reports_its_own_reset` and two more). MEASURED in the
  scratch copy: nir 41 and opengl 11 pass (x86-64).
- direct.rs's five `unsafe` lines are the bridge calls themselves (`wc_flat_free`, `from_raw_parts`,
  `CStr::from_ptr`, `wc_nir_flatten`), not enum reads: they go with the Mesa compiler API crate (part B).
- Not added: a hostile test that makes a SAMPLES_PASSED query through st/mesa needs a GL context over our Gallium
  driver, which part B's tooling gives.

## The fourth run (2026-11-26): the check of GI4 did not hold; its repair

### What the check measured and what this run measured first

- The check (linter da55b9d7 on a copy with gpu-webgl's old lints table, so its compiler view exists) found GI4
  reported done with its bar not met: conformance_not_run 4, conformance_untested_method 1. MEASURED again here at
  1282b3928 the same way: conformance_not_run 4, conformance_untested_method 1, public_outside_interface 124
  (recording), 175 (webgpu), 425 (webgl), implementation_folder 2, trait_outside_interface 2, crate_not_member 1,
  constant_defined_twice 1 in webgpu and 1 in webgl. GI4 is not done; this run did not call it done either.
- His main is ac696ea19, already merged into the branch (`git merge-base --is-ancestor`), so there was nothing to
  merge; no graphics crate names the instruction interfaces that changed.

### What changed, by finding (counts before and after, linter da55b9d7, x86-64, MEASURED)

| rule (crates/gpu) | before | after | how |
|---|---|---|---|
| conformance_not_run | 4 | 1 | below |
| conformance_untested_method | 1 | 1 | blocked: below |
| implementation_folder | 2 | 0 | webgpu's and webgl's library moved from src/lib.rs to implementation.rs at the folder root, its modules beside it (`[lib] path`) |
| trait_outside_interface | 2 | 0 | webgl's checks take their host from a `host` module the including file gives (the browser page, the ANGLE test), not a trait; the scenes' `Plain` trait became bytemuck's `Pod` |
| crate_not_member | 1 | 0 | the ANGLE DLL tool (webgl/angle) is no crate any more: build.cmd writes its two-line package into the build folder |
| constant_defined_twice (implementations) | 2 | 0 | webgpu's edge program uses the interface's `STORAGE_WORD`; draw-cost's `SIZE` is `TARGET_SIDE`, the fact it is |
| public_outside_interface | 124 / 175 / 425 | 4 / 83 / 177, trace 15 | below |

- conformance_not_run: the two browser pages (webgpu examples/scenes/suite.rs, webgl examples/browser.rs) no longer
  name the conformance crate: webgpu's suite page and its runner (web/suite.html, suite.mjs, the steps of web/check)
  are gone; webgl's page keeps its own checks only. The shared suite therefore no longer runs in Chrome (a WebAssembly
  runner of conformance_run.rs would bring it back). webgl's conformance_run.rs has no `#![cfg(windows)]`: its config
  names the folder of any EGL library in `WEBGL_ANGLE_DIR` (default ANGLE's on the desktop), and the back end takes an
  off-screen-only configuration where the display has no windows, so it runs on Mesa's EGL (llvmpipe, surfaceless) on
  the build machines. `Traced` left webgl: it is the implementation crates/gpu/implementation/trace
  (`wcontainers-gpu-trace`), exported, built through `StandaloneGpu` from `TracedConfig { inner, file }`, its suite run
  on `Traced<Recorder>`; the stream format and `Replay` came with it, and the replay page and a record-then-replay
  test (now on the recorder, so it runs anywhere) moved there. The ANGLE-only `impl Traced<Gl>` (on_angle, add_window)
  went, so directx's `Chosen` is `Gl`; recording a real program's frames through directx waits until directx builds
  `Traced<Gl>` itself.
- The one conformance_not_run left is the trace crate's run: its value must write `RecorderConfig { .. }`, which names
  the recording crate outside a type argument. It and conformance_untested_method (`StandaloneGpu::new`) have one
  cause, for the orchestrator (smallest example in the run's report): no suite function and no wrapper's run can make
  a value of `StandaloneGpu::Config` without naming an implementation, and the tool's `tests!` shape gives the group
  arm no config. His shader-converters, test-window and win32 interfaces have the same finding.
- public_outside_interface: every `pub` item no other crate can reach is `pub(crate)` (rustc's `unreachable_pub`,
  applied by `cargo fix`), and so is every `pub` field of a crate-private struct; the recorder's config is plain data
  without `Default` or `Clone` (`RecorderConfig { caps: None }` declares everything it records), and neither config
  derives `Clone`. Left, each a design step of its own: the inherent methods and impl blocks on the exported back ends
  that tests, examples and directx call (`add_window`, `on_angle`, `counters`, `device_descriptor`, the inherent `new`),
  the handle types filling associated types (private fields, `PartialEq`/`Eq` derived), webgl's `pub mod platform` and
  `glsl`, the trace crate's `Frame` and `Replay` (the replay page uses them).

### The fifth lavapipe failure, and D6 in the conformance value

- `presents_cleared_frames` failed because the suite presented into window 1 while every value given to `tests!` is
  built by `StandaloneGpu::new`, which names no window: the interface has no call that gives a back end a window, so
  it failed on any machine, not for want of a GPU (the recorder passed because it accepts any window number). The test
  now presents where `create_surface` succeeds and otherwise checks that the refusal loses no device. MEASURED on
  lavapipe, both machines: it passes; webgpu 135 passed, 4 failed (GI2's four), 3 ignored.
- D6: `WebGpuConfig { backends, lavapipe }` takes a CPU adapter only when it is lavapipe and `VK_DRIVER_FILES` or
  `VK_ICD_FILENAMES` names its manifest; the test helper asks the back end itself. MEASURED, both machines: with
  lavapipe named, the webgpu conformance run 53 passed, 1 failed (the depth24plus rounding); with lavapipe loaded
  through a manifest of another name, the run refuses it ("the adapter is the software llvmpipe ...").

### Measured at this commit (both machines alike unless named)

- `cargo check --all-targets` under the workspace lints: every graphics package exits 0 except gpu-webgl (167 errors,
  165 of them unsafe) and shaders through it, as before; the new trace crate exits 0.
- Tests: gpu 37, recording 215, trace 55 (51 suite, 3 volatile-bytes, 1 record-then-replay),
  directx-graphics-infrastructure 13, graphics-test 16, direct3d-11 69, shader-converters 7 and 7 pass; clippy
  `-D warnings` of gpu, conformance, recording, trace, webgpu exits 0; wasm32 checks of the libraries and of the
  three browser pages exit 0.
- New, gpu-webgl on Mesa's EGL (llvmpipe, scratch copy with its old lints table): 69 passed, 2 failed (its 17 own
  and 52 of 54 suite tests). 28 suite failures were the suite's helpers asking for the first provoking vertex, which
  OpenGL ES without ANGLE's extension lacks; they now ask for one the back end has. Left: the depth24plus rounding (as
  lavapipe) and `edges_through_pixel_centres_follow_the_top_left_rule` (texel (0, 0) not drawn; INFERRED llvmpipe's
  tie rule under OpenGL's lower-left origin, not yet shown).

### Not done in this run

- GI6's tessellation hunk: its draw tests are all Windows-only against real Direct3D 11; a test that shows the hunk on
  lavapipe needs the domain records past the tessellator's total read back, which no test does yet. Next.

## The fifth run (2026-11-26): GI4's last two findings, the present test, GI6's tessellation hunk

### His main

- `git fetch` of his checkout's main gives ac696ea19, already in this branch (`git merge-base --is-ancestor` exit 0),
  so there was nothing to merge. The instruction-interface changes named for today are not on that main yet; no
  graphics crate names those interfaces.

### GI4: the config as the group's value does not compile, so GI4 is not reached

- Settled: the config as the group's value does not compile (E0284: nothing names the implementation when it appears
  only in a projection). No `Default` was added to a config, his interface did not change, and the `tests!` macro did
  not change. GI4 stays not reached with its two findings counted (MEASURED at 49976d73c, linter da55b9d7, x86-64, a
  copy with gpu-webgl's old lints table so its compiler view exists):
  `crates/gpu/interface.rs:917 conformance_untested_method: `StandaloneGpu::new` is never called with the value it
  returns used, on a value or type bounded by `StandaloneGpu`, in code the suite functions of
  `wcontainers_gpu_conformance` reach` and `crates/gpu/implementation/trace/conformance_run.rs:1 conformance_not_run:
  it names another implementation, `wcontainers_gpu_recording`, outside a type argument of a type of
  `wcontainers_gpu_trace``. The same `new` finding stands on his shader-converters (interface.rs:139) and test-window
  (interface.rs:19) interfaces.

**The one question for the owner.** How should the shared suite open a back end from a config, so that it calls
`StandaloneGpu::new`, when it may neither give configs `Default` nor take the config as the group's value? The
smallest example and the two shapes tried, each measured at 49976d73c as a scratch patch (never committed):

```rust
// interface (his, unchanged): pub trait StandaloneGpu: Gpu { type Config; type NewError: Debug;
//                                fn new(config: Self::Config) -> Result<Self, Self::NewError>; }

// Shape A (graphics-implementations/check-gi4r2/out/experiment-default-config.patch): configs gain Default.
pub fn opens_from_a_default_config<B: StandaloneGpu>(b: B)
where
    B::Config: Default,
{
    let second = B::new(B::Config::default()).expect("a second back end");
    drop((second, b));
}
// arm: $crate::opens_from_a_default_config($value);     every run: `StandaloneGpu: yes`
// linter: conformance_untested_method 0, conformance_not_run 0, and four new findings, e.g.
//   crates/gpu/implementation/recording/implementation.rs:50 public_outside_interface: exported `RecorderConfig`
//   derives `core::default::Default`, which none of StandaloneGpu::Config requires as written here; it widens what
//   the type offers   (the same for TracedConfig, GlConfig and WebGpuConfig)

// Shape B (graphics-implementations/gi5r/config-as-value.patch): the config is the group's value.
pub fn opens_from_its_config<B: StandaloneGpu>(config: B::Config) {
    let mut b = B::new(config).expect("a back end from its config");
    ok(&mut b);
}
// arm: $crate::opens_from_its_config($value);   run: `StandaloneGpu: yes(wcontainers_gpu_recording::RecorderConfig { caps: None })`
// compiler (cargo check --all-targets, x86-64), in the recording, trace and webgpu conformance targets:
//   error[E0284]: type annotations needed
//    --> crates/gpu/implementation/recording/conformance_run.rs:1:233
//     = note: cannot satisfy `<_ as StandaloneGpu>::Config == _`
```

Around it, until he answers: both findings stay listed and GI4 is not claimed.

### The present test now tells a missing window from a refusal

- `presents_cleared_frames` passes on a refusal only if it is `GpuError::Invalid`, which is the interface's answer when
  the front asks for a window its host never named, and only if asking again gives the same refusal with the device
  still working. A refusal of any other kind (`Absent`, `OutOfMemory`, `DeviceLost`) fails as "the back end refused to
  present". Recorder: it presents (any window number). WebGPU: "no window of that number was registered". WebGL:
  "webgl: the host has no such window". Both are `Invalid`.
- What it still cannot catch: a back end that answers `Invalid` for every window. Only a host that has a window can show
  that, and the interface has no call that gives a back end one, so no value given to `tests!` has a window. Each
  implementation's own window test covers it: the recorder's unit test, webgpu's tests/present.rs (macOS) and
  tests/surface.rs (Windows), webgl's tests/suite.rs (ANGLE, Windows). None of those run on the build machines. Closing
  it inside the suite needs an interface change, for example a `Caps` field naming the windows the host gave. That is
  his file, so this part stopped here.

### The shared suite and Chrome

- Since the fourth run the shared suite no longer runs in Chrome. webgpu's suite page (web/suite.html, suite.mjs and
  its steps in web/check) went with the browser pages' direct suite calls, and webgl's browser page keeps only its own
  checks.
- Bringing it back needs two things. First, a runner that builds each conformance_run.rs test target for wasm32 and
  runs its plain `#[test]` functions in a page. The tool's `tests!` shape writes `#[test]`, which wasm-bindgen-test does
  not run. Second, a `StandaloneGpu::new` that can open a device in the browser without waiting: WebGPU's
  `requestAdapter` and `requestDevice` only answer asynchronously, and WebGL's context needs a canvas from the page.
  A dedicated worker could block on them with `Atomics.wait`. Neither exists yet.

### GI6: the tessellation hunk brought, with its test (758f63f57)

- From the saved hunks: the domain stage's dispatch reads the tessellator's point total (`tess::POINT_TOTAL`, copied
  from the counts buffer into a word buffer at `INDICES_BINDING`) and sets `word::LISTED_TOTAL` to 1. Invocations past
  the total now write a record outside every clip volume instead of running the guest's domain program on points the
  tessellator never made. The buffer is freed with the stage helper.
- Its test, crates/shaders/src/stage/helper/tests.rs: on a WebGPU device (lavapipe), 8 patches of `hs_tri_integer_ccw`
  and `ds_tri` at factor 3 with stream output, so the dispatch's bound is far above the point total. It reads back the
  domain records: every point below the total is drawn, and every record past it is `[0, 0, 0, OUTSIDE_W]`. MEASURED
  at the pushed commit 49976d73c on both machines (sixth run): it passes with the hunk, and with the hunk's one line
  taken out it fails ("invocation 96, past the 96 points, wrote no point").
- It needs shaders to dev-depend on wcontainers-gpu-webgpu and wgpu on every native target. Before, only Windows did,
  and both were already in the lock. Corrected in the sixth run (MEASURED, linter at 948af1837 against 49976d73c): it
  adds no depends_on_implementation finding (shaders 5 before and after); it adds one stray_source (the new
  src/stage/helper/tests.rs) and one constant_defined_twice (`PATCHES = 8` in tests/tessellation_draw.rs:27 and
  src/stage/helper/tests.rs:15).

### For the Metal track (two lines; current as of the eighth run)

- The Metal back end is being restarted by another agent on branch `graphics-metal` (READ origin/graphics-metal
  f2560d2d7, 2026-11-26: no crates/gpu/implementation/metal yet); this track does not touch that crate. gpu-metal goes to `crates/gpu/implementation/metal` (package name kept, `[lib] path = "implementation.rs"`,
  exporting only `MetalGpu` and its config), and its conformance_run.rs is the one line
  `wcontainers_gpu_conformance::tests!(<wcontainers_gpu_metal::MetalGpu<..> as wcontainers_gpu::StandaloneGpu>::new(..config..).expect(".."); StandaloneGpu: yes);`.
- It implements `wcontainers_gpu::Gpu` with the six required methods (`dispatch`, `capture_vertices`,
  `create_resource_table`, `write_resource_table`, `write_timestamp`, `timestamps_disjoint`, answering
  `GpuError::Absent` where it lacks one; a window its host never named is `GpuError::Invalid`) and
  `wcontainers_gpu::StandaloneGpu` (a plain-data `Config` with pub fields and no `Default`, `NewError`, `new`), taking
  its data types from `wcontainers_gpu::{caps, error, format, resource, ..}`.

## The sixth run (2026-11-26): the fifth run pushed and measured, layout work in the moved implementations, GI7 prepared

Logs in the scratch folder graphics-implementations/gi6/ (one per job, named by machine and commit); the job script
is tools/gi6-job.sh, the linter's tools/gi4r-lint.sh and tools/layout_by_crate.py.

### What the fifth run left, and what this run did first

- The fifth run had ended with nothing pushed: 758f63f57 and 8d30641a4 and its status section were only in the
  worktree, and its jobs had all ended (`arm-run --status`: gi5r-arm and gi5r-x86 exit 0; no job of this track
  running on either machine). Its folders on both machines were deleted, the untracked helpers (gi-linter-src/,
  gi4r-lint.sh, gi5r-job.sh; copies kept in tools/) removed, the section committed as 49976d73c and pushed.
- His main: `git fetch` of his checkout's main gives ac696ea19, already in this branch (`git merge-base
  --is-ancestor FETCH_HEAD HEAD` exit 0, `git log HEAD..FETCH_HEAD` empty), so there was nothing to merge.

### Measured at the pushed commit 49976d73c, and again at a856bf204 (both machines alike unless named)

- `cargo check --all-targets` under the workspace lints: 17 graphics packages exit 0 (gpu, conformance, recording,
  trace, webgpu, opengl, nir, direct3d-11, direct3d-12, directx, directx-graphics-infrastructure, graphics-test,
  graphics-test-forward, shader-converters with linked and contained, test-window); gpu-webgl exits 101 (166 error lines,
  165 of them unsafe; at a856bf204 one more, its lib test's `could not compile`) and shaders through it. With the old lints table in a scratch copy: all 19 exit 0.
- Tests: gpu 37, recording 215, trace 55, directx-graphics-infrastructure 13, graphics-test 16, direct3d-11 69,
  shader-converters linked 7 and contained 7, all pass. clippy `-D warnings` of gpu, conformance, recording, trace,
  webgpu: exit 0.
- Mesa built from the pinned source (x86-64 65 s, ARM64 99 s). webgpu on lavapipe: 135 passed, 4 failed, 3 ignored
  (GI2's four: bc_textures_read_back_as_written_and_bc6h_and_bc7_sample_exactly,
  a_copy_within_one_depth_or_stencil_subresource_moves_the_region, depth_and_stencil_parts_copy_and_read_back_exactly,
  present_shows_the_frame); its conformance run 53 passed, 1 failed (depth24plus rounding); with lavapipe loaded
  through a manifest of another name the run refuses it ("the adapter is the software llvmpipe").
- Scratch copy (old lints table for gpu-webgl, nir, opengl): webgl on Mesa's EGL 69 passed, 2 failed
  (a_copy_within_one_depth_or_stencil_subresource_moves_the_region, edges_through_pixel_centres_follow_the_top_left_rule,
  as in the fourth run); wasm32 checks of the libraries and of the scenes, browser and replay pages exit 0 (without the
  old table the library check and the browser and replay pages fail through gpu-webgl, the scenes page passes);
  shaders 158 passed, 5 ignored (GI1's 157 and the tessellation test); with `WCONTAINERS_MESA` set, nir 41 passed and
  2 ignored on x86-64 and opengl 11 passed on both; nir's tests on ARM64 still do not link against Mesa (multiple
  definitions in the state tracker's objects, as recorded for GI8).
- The tessellation test (`domain_invocations_past_the_point_total_write_no_point`): passes; with the hunk's one line
  taken out in the copy (`HUNK-LINE before=1 after=0`) it fails with "invocation 96, past the 96 points, wrote no
  point".

### Linter counts (da55b9d7, x86-64, gpu-webgl's old lints table in the copy so its compiler view exists)

Last run's commits, 948af1837 against 49976d73c (without the old table): webgpu public_outside_interface 83 to 80
(the fence is plain data); shaders stray_source 56 to 57 and constant_defined_twice 5 to 6 (the GI6 test, above);
nothing else in the layout rules changed.

This run's layout work, 49976d73c against a856bf204:

| crate | rule | before | after | how |
|---|---|---|---|---|
| webgpu | unparsed | 55 | 1 | the tests take `scene` from wcontainers-graphics-test (a dev-dependency on every native target; it was Windows-only) instead of including graphics-test/src/scene.rs, and the scenes page's modules moved from examples/scenes to tests/scenes (`[[example]] scenes`, `path = "tests/scenes/page.rs"`), so every test includes them below its own folder |
| trace | public_outside_interface | 15 | 13 | the stream file and the unwritten frame are a private `Out`, whose `Drop` writes the last frame; `id`, `run`, `make`, `void` are functions |
| recording (ac7a97aaf) | public_outside_interface | 4 | 1 | the three `impl Recorder` blocks (compute.rs, draw.rs, recorder.rs: 63 methods) are functions of their modules taking the recorder (tools/recorder_functions.py, then by hand: `Bindings::texture` kept, an unused parameter dropped); names a local would hide got another (`buffer` is `buffer_obj`, `view` `view_obj`, the test constructor `new` is `full`, ...). Left: `Id` is pub (it fills the associated types; exported it would need every field pub and its derives would widen it) |

Every other layout count in the nine crates is unchanged: webgpu 80, webgl 177 public_outside_interface; webgl
unparsed 7; conformance constant_defined_twice 27. All rules in the nine crates: 22,387 at 49976d73c, 22,317 at
a856bf204 (unparsed -54, public_outside_interface -2, text rules -14), 22,326 at ac7a97aaf (public_outside_interface
-3, name_unanswered +17: the renamed functions' names wait on the linter's naming answers, which only the Mac's key
can ask for; grammar_unclear -3, verb_not_first -2). At ac7a97aaf, MEASURED on both machines: every check as above
(17 exit 0, gpu-webgl and shaders 101), recording 215 and trace 55 and the other tests as above, clippy exit 0, webgpu
on lavapipe 135/4/3 with the same four.

Tried and taken out: webgpu's handles without `PartialEq`/`Eq` (28 findings) do not compile:
`error[E0369]: binary operation == cannot be applied to type wcontainers_gpu_webgpu::Blend` at tests/scenes.rs:134
(and five more there and at tests/bindings.rs:125). Those tests check that equal blocks made twice are one object;
they need the identity from outside the crate, so the findings stay until the tests can see it another way.

Left, by structure: the inherent constructors and accessors of the exported back ends (webgpu `new`,
`device_descriptor`, `INSTANCE_FLAGS`, `add_window`, `counters`; webgl `new`, `on_angle`, `add_window`) are called by
the fronts (direct3d-12, directx, opengl, shaders' tests), so they go when the fronts build their back ends through
`StandaloneGpu`; the helper impl blocks on `WebGpu` (8) and `Gl` (2) become functions as the recorder's did; the handles' private fields fill associated types (webgpu 14, webgl 45) and need handles
that are plain data. Note: 23ec9ae7a holds the scenes files' renames that belong to a856bf204, so 23ec9ae7a alone does
not build its webgpu tests; the pushed tip does (measured above).

### GI7 prepared (READ origin/graphics-api-crates 90b14f72a: no OpenGL ES trait yet; AC10 comes after Direct3D 12)

- The list of what the WebGL back end needs (scratch NEEDED-FROM-API-CRATES.md) re-measured at 49976d73c: the moved
  crate calls the same 145 distinct glow methods 313 times (`diff` with the list: empty); its unsafe lines by form
  (tools/gi7_sites.py): 39 one-call lines that become the plain call, 104 lines of blocks with several calls, 17
  `unsafe fn`/`impl` items. nir's 52 + 5 + 39 + 17 lines unchanged.
- Nothing more can be built before the trait exists: every one of those calls is an `unsafe fn` of glow or EGL.

### Milestones

- Reached this run: none newly. GI1 to GI3 and GI5 as recorded; the tessellation part of GI6 measured at a pushed
  commit; GI4 not reached (the question above); GI6's removal of the linked route waits on the cost question of the
  brief; GI7 waits on the API track's OpenGL ES trait (AC10); GI8 part B on its Gallium and Mesa compiler traits.
- Next: webgpu's eight private helper blocks as functions, as the recorder's (waits on nothing), then the handles
  as plain data; webgl's two with GI7.

## The seventh run (2026-11-26): webgpu's own code as functions, its handles as plain data, nir linked on ARM64

Logs and lint outputs in the scratch folder graphics-implementations/r7/ (one per job, named by machine and step); the
jobs are tools/r7-job.sh, r7-lint.sh, r7-nirlink.sh, r7-nirwhy.sh, r7-nirfix.sh; the conversion is
tools/webgpu_functions.py; counting is tools/count-unsafe.sh. The independent check of the sixth run held.

### His main

- `git fetch` of his checkout's main gives ac696ea19 ("verus compat"), already in this branch (`git merge-base
  --is-ancestor` exit 0, `git log HEAD..FETCH_HEAD` empty): nothing to merge. CORRECTED in the ninth run: this
  run also wrote that the instruction-interface changes of the day were not on that main; they are, and this branch
  holds them (ninth run, "His main", quotes the commands). No graphics crate names those interfaces.

### webgpu's eight helper impl blocks are functions (a9ddff2f4)

- blocks.rs, draw.rs, edge.rs, fill.rs, memory.rs, packed.rs, vertex.rs and implementation.rs's second block: 92
  methods became functions of their modules taking `gpu: &mut WebGpu` or `&WebGpu`; every call `x.name(..)` on a
  `WebGpu` is `name(x, ..)`. Only the block with the inherent constructor and accessors is left (it is the
  `new`/`add_window` finding below).
- Layout findings, linter da55b9d7 with gpu-webgl's old lints table in the copy (MEASURED, both machines; the tables
  of 221883a43 are identical on ARM64 and x86-64, 80,088 findings each):

| rule (crates/gpu/implementation/webgpu) | 221883a43 | a9ddff2f4 | 9fba25913 + 42d75efa2 | 58cc43187 (tip) |
|---|---|---|---|---|
| public_outside_interface | 80 | 72 | 30 | 30 |
| unparsed | 1 | 1 | 1 | 1 |
| all rules, whole workspace | 80,088 | 80,080 (ARM64 total, x86-64 table) | 80,061 | 80,051 |

  Every other graphics crate's layout counts are unchanged (tables identical but for the webgpu line). At the tip the
  tables and the per-rule totals are identical on both machines.

### webgpu's handles are plain data (9fba25913)

- The fourteen handle types filling `Gpu`'s associated types are `pub struct Buffer(pub u64)` and so on, deriving
  only `Clone` and `Debug`: the number the back end keeps the object under. The back end holds every object in a
  table per kind until `destroy` (the recorder's design); the `Rc` each handle held is now the table's.
  Blocks and binding sets that equal ones share keep a count of the creations that gave them out and leave the table
  when the last is destroyed; a read back leaves it when finished; views, samplers, shaders, query sets and surfaces,
  whose destroy did nothing before, leave it at their destroy. Textures the back end makes for itself (depth staging,
  the raw blocks of converted formats, a depth read drawn into a colour texture) leave the table once nothing names
  them by number; recorded work keeps its own hold, as before.
- A handle naming a destroyed object, or a number the back end never gave, is refused: `Invalid` where the call
  answers a result, the device lost with `Error` where it answers nothing (no panic path was added).
- The two tests that compared handles (`pipelines_and_bind_groups_are_cached`,
  `sets_differing_only_in_a_dynamic_offset_share_a_bind_group`) compare the numbers. The 28 `PartialEq`/`Eq`
  findings and the 14 private-field findings are gone (table above). Left of webgpu's 30: the inherent constructor
  and accessors the fronts call (`new`, `device_descriptor`, `INSTANCE_FLAGS`, `add_window`, `counters`, `depth24`,
  `frame_report`, `held`), the exported `Counters` and its 15 pub fields, `Depth24`, `UNORM24_MAX`, `FRAME_REPORT`:
  they go when the fronts build their back end through `StandaloneGpu` and the counters are read another way.
- New text findings of this run's code: name_unanswered +6 and summary_unanswered +6 (the new names and summaries
  wait on the model's answers, which need the key on the Mac), grammar_unclear +1 (`held`'s summary, same cause),
  number_constant_without_link +1 (`ONE_CREATION = 1`); magic_literal -1.

### nir on ARM64: the cause, and the repair (42d75efa2, 58cc43187)

- CORRECTED: the sixth run's line ("multiple definitions in the state tracker's objects") was half of it. MEASURED at
  221883a43 (tools/r7-nirlink.sh, both machines, Mesa on, `cargo test -p wcontainers-nir --no-run`):

| machine, linker | exit | lines "undefined reference" (symbols) | lines "multiple definition" (symbols) |
|---|---|---|---|
| ARM64, default (ld.bfd 2.46 through gcc) | 101 | 628 (8) | 70 (14) |
| ARM64, rust-lld forced | 101 | 0 | 5 (1: `blake3_compress_in_place_portable`) |
| x86-64, default (rust-lld) | 0, tests 41 passed, 2 ignored | 0 | 0 |
| x86-64, ld.bfd forced | 101 | 624 (8) | 65 (13) |

  So the difference is the linker, not the CPU: Rust links x86-64 Linux with rust-lld and ARM64 with the system
  ld.bfd. ld.bfd's map (r7/nirwhy-x86/why/bfd.map, "Archive member included") shows the chain: glcpp's generated
  parser (libglcpp) references `_mesa_get_shader_include_cursor`; its stand-in in libglcpp_standalone comes earlier in
  the link line, so ld.bfd, taking members in one pass in order, takes libmesa's main/shaderapi.c instead, which pulls
  main/shaderobj.c (defining `_mesa_reference_shader` and others the GLSL stand-ins define too: the multiple
  definitions, 13 symbols on x86-64 and 14 on ARM64 with blake3's), main/state.c, texobj.c and on into the state tracker (st_atom_array.cpp, st_atom_image.c), whose
  `cso_*`, `tc_*` and `u_upload_*` (7 symbols, libgallium.a) and `_mesa_glapi_tls_Context` (libglapi.a) are linked by
  nobody: the 628 undefined references. rust-lld (--why-extract, r7/nirwhy-x86/why/lld-why.txt, the `narrow` test) takes no
  member of libmesa at all. The second cause is ARM64's alone: the blake3 crate's NEON code exports the C function
  `blake3_compress_in_place_portable`, which Mesa's own BLAKE3 (libblake3, linked with Mesa) defines too.
- Repair (tools/r7-nirfix.sh tried each in a copy, both machines): libmesa is no longer linked (crates/nir/build.rs;
  "reorder", the stand-ins after their users, also linked), and on ARM64 nir takes blake3 with the crate's own
  `no_neon` feature (crates/nir/Cargo.toml, a target-specific dependency; a build that holds nir on ARM64 hashes
  without NEON, the product's wasm32 build is not touched). MEASURED in the copy: ARM64 links and nir passes 41 with
  2 ignored; x86-64 passes the same with rust-lld and with ld.bfd forced.
- MEASURED at the pushed commits 42d75efa2 and 58cc43187 (scratch copy with the old lints table, `WCONTAINERS_MESA`
  set): nir 41 passed, 2 ignored and opengl 11 passed on both machines.

### Measured at the pushed tip 58cc43187 (both machines alike)

- `cargo check --all-targets` under the workspace lints: 17 graphics packages exit 0; gpu-webgl exits 101 (167 error
  lines, 165 of them unsafe, one its lib test's `could not compile`) and shaders through it (166), as before.
- Tests: gpu 37, recording 215, trace 55, directx-graphics-infrastructure 13, graphics-test 16, direct3d-11 69,
  shader-converters linked 7 and contained 7 pass. clippy `--all-targets --no-deps -D warnings` of gpu, conformance,
  recording, trace, webgpu exit 0; `cargo fmt --check` of webgpu and nir exit 0; Cargo.lock's hash is the same before
  and after the build.
- webgpu on lavapipe: 135 passed, 4 failed, 3 ignored, the same four as GI2 (bc_textures_read_back_as_written_and_
  bc6h_and_bc7_sample_exactly, a_copy_within_one_depth_or_stencil_subresource_moves_the_region,
  depth_and_stencil_parts_copy_and_read_back_exactly, present_shows_the_frame); its conformance run 53 passed, 1 failed
  (depth24plus rounding); lavapipe through a manifest of another name is refused.
- Scratch copy: wasm32 checks of the libraries and of the scenes, browser and replay pages exit 0; nir and opengl as
  above.

### Unsafe counts: one method from now on

- The SECURITY section is CORRECTED to one counting method (non-comment lines matching the whole word): the earlier
  runs mixed the root manifest's command (which skips attribute lines) with per-file greps. 735 at GI1, 733 since the
  fourth run, as tabled there.

### GI7 and GI8 part B: what the API track should build first

- READ docs/status-graphics-api-crates.md at origin/graphics-api-crates 3ccf0fd5a: no OpenGL ES, Mesa compiler or
  Gallium trait yet (AC10 and AC11 come after Direct3D 12; AC8 waits on where our driver logic lives). The scratch
  folder's graphics-implementations/NEEDED-FROM-API-CRATES.md now opens with the order we ask for and the exact first
  methods: AC11's trait first (B1's 36 methods and B2's flat form: nir's library is the one that fails with Mesa on),
  then AC10's (EGL without the window surface, the 145 GL ES methods with a copying buffer read, the ten extension
  calls; MEASURED that the library compiles only whole: even `new`, `caps` and `status` alone reach 74 of the 145),
  then AC8's two sides (the 95 of 234 Gallium function pointers our driver fills, and the 23 Mesa helper functions it
  calls, besides our two C field readers); desktop GL and Vulkan for nir's corpus last.
- Nothing more of GI7 can be built before that trait: every remaining call is an `unsafe fn` of glow or khronos-egl.

### The second question for the owner (the present test)

The present test cannot tell a back end that refuses every window, because no call of the interface gives a back
end a window (webgpu's `add_window(u32, wgpu::Surface)` and webgl's `unsafe fn add_window(u32, *mut c_void)` are
inherent, outside it), so no value given to `tests!` has one. **May `Gpu` take the host's window through one more
method?** In crates/gpu/interface.rs (not changed by this track):

```rust
// before: pub trait Gpu, "Frames", as on this branch
    // ---- Frames ----

    /// Attaches to a host window, given by the number the host's graphics hook uses for it.
    fn create_surface(&mut self, window: u32) -> Result<Self::Surface, GpuError>;

// after
    // ---- Frames ----

    /// Gives the back end the host's window under the number the host's graphics hook uses for it. The
    /// window lives until the process ends, so a surface made on it may outlive this call.
    fn add_window(
        &mut self,
        window: u32,
        host: &'static (impl raw_window_handle::HasWindowHandle + raw_window_handle::HasDisplayHandle + Sync),
    ) -> Result<(), GpuError>;
    /// Attaches to a host window given with [`Gpu::add_window`], by its number.
    fn create_surface(&mut self, window: u32) -> Result<Self::Surface, GpuError>;
```

With it, a conformance run on a machine with a display (Windows, macOS: test-window's two implementations) gives its
value window 1 before `tests!`, and `presents_cleared_frames` fails any refusal of a window the back end accepted;
the `'static` window also removes webgl's one loan (the window outliving its EGL surface, NEEDED-FROM-API-CRATES.md
A1). Around it, until he answers: the gap stays listed, each implementation's own window test covers it, and the build
machines (no display) keep today's check.

### Milestones

- Reached this run: none newly. GI4 stays not reached, waiting on his answer to the first question (above, fifth
  run); not worked around. The second question is new.
- Done and measured at a pushed commit: webgpu's helper blocks as functions and its handles as plain data (GI4's
  layout work, not its bar), nir linking on ARM64 (GI8's), the unsafe count corrected, GI7's ordering written for the
  API track.
- Next: GI6's removal of the linked route waits on the cost question of the brief; GI7 waits on the API track's
  OpenGL ES trait (AC10); GI8 part B on its Mesa compiler (AC11) and Gallium (AC8) traits. What waits on nothing:
  webgpu's last 30 (the fronts building their back end through `StandaloneGpu`), and webgl's handles and helper blocks
  with GI7.

## The eighth run (2026-11-26): the seventh run's check finished, nir's link without `no_neon`

Logs in the scratch folder gi-check9/ (the check: arm.log, x86.log, out-*/) and graphics-implementations/r8/ (the
repair: blake3c-arm.log, blake3c-x86.log; the job is tools/r8-blake3.sh).

### His main

- `git fetch` of his checkout's main gives ac696ea19, an ancestor of this branch (`git merge-base --is-ancestor
  FETCH_HEAD HEAD` exit 0): nothing to merge. CORRECTED in the ninth run: this run also wrote that the
  instruction-interface changes of the day were not on that main; they are, and this branch holds them (ninth run,
  "His main", quotes the commands). No graphics crate names those interfaces.

### The check of the seventh run, finished (MEASURED at the pushed tip 29f39d382)

- A fresh clone of the pushed tip with its submodules (gi-check9/src), the check's own script (gi-check8/tools/chk.sh,
  its linter folder renamed only), run on both machines with `--jobs 12` (its first x86-64 call had used the
  machine's default of 96). Both jobs ran to their end: exit 0 after 1,255 s (ARM64) and 1,344 s (x86-64).
- Both machines alike:
  - linter da55b9d7 (gpu-webgl's old lints table in the copy): 80,051 findings; the per-rule table and webgpu's line
    are identical on the two machines; webgpu public_outside_interface 30, unparsed 1, as the seventh run said.
  - `cargo check --all-targets`: 17 graphics packages exit 0; gpu-webgl and shaders exit 101 (166 error lines, 165
    unsafe).
  - Tests: gpu 37, recording 215, trace 55, directx-graphics-infrastructure 13, graphics-test 16, direct3d-11 69,
    shader-converters linked 7 and contained 7 pass. clippy `-D warnings` exit 0, fmt exit 0, Cargo.lock's hash the
    same before and after.
  - Mesa built (99 s ARM64, 104 s x86-64). nir links as pushed (0 undefined, 0 multiple definitions) and passes 41
    with 2 ignored; opengl 11 pass.
  - webgpu on lavapipe: 135 passed, 4 failed, 3 ignored, GI2's four; its conformance run 53 passed, 1 failed. wasm32
    exit 0.
- The check's three plants in nir's link, ARM64: libmesa back gives 628 undefined references (8 symbols) and 65
  multiple definitions (13); libmesa back with the NEON change undone gives 628 (8) and 70 (14, `blake3_compress_in_
  place_portable` the fourteenth); the NEON change undone alone gives 5 (1, that symbol). x86-64 (rust-lld) links all
  three. So the repair and each of its two parts were needed, as the seventh run said.
- What the check named by reading: the `no_neon` feature reaches every crate in a whole-workspace ARM64 build.
  MEASURED at 9034444b8 with the old dependency put back in a copy (`cargo tree --workspace -e normal -f '{p} [{f}]'`,
  ARM64): blake3 resolves to `[default,no_neon,std]`; the translator built alone keeps `[default,std]`. Repaired below.

### nir's link without `no_neon` (b9fd01638, bc48ee898, 9034444b8)

- nir's build script now links Mesa's BLAKE3 from a copy: each member object of Meson's thin archive (objcopy cannot
  copy a thin archive whole) is renamed with `objcopy --redefine-syms`, every inner function (`blake3_*` and the
  `_blake3_*` aliases x86-64's assembly defines, but not the `blake3_hasher_*` functions Mesa's other libraries call)
  taking the prefix `wcontainers_nir_mesa_`, and the copies are archived anew in the build's output folder. The
  target-specific `no_neon` dependency is gone. It touches crates/nir/build.rs and crates/nir/Cargo.toml only; the
  Visual C++ target (no nm or objcopy) links Mesa's library as before.
- MEASURED at the pushed 9034444b8 (scratch copy with the old lints table for nir and opengl, Mesa built in the job):

| | ARM64 (ld.bfd) | x86-64 (rust-lld) | x86-64 (ld.bfd forced) |
|---|---|---|---|
| nir tests link | exit 0, 0 undefined, 0 multiple | exit 0 | exit 0 |
| nir tests | 41 passed, 2 ignored | 41 passed, 2 ignored | 41 passed, 2 ignored |
| opengl tests | 11 passed | 11 passed | |
| plant: rename off | exit 101, 5 multiple (`blake3_compress_in_place_portable`) | exit 0 | exit 0 |
| plant: rename off, `no_neon` back (the seventh run's repair) | exit 0 | exit 0 | exit 0 |
| plant: libmesa back | exit 101, 628 undefined, 65 multiple | exit 0 | exit 101, 624 undefined, 65 multiple |
| whole-workspace blake3 features | `[default,std]` | `[default,std]` | |

- `cargo fmt --check -p wcontainers-nir` and `cargo clippy --all-targets --no-deps -p wcontainers-nir -D warnings`
  exit 0 on both machines. Cargo.lock: unchanged by the commits (READ `git diff 29f39d382..9034444b8 -- Cargo.lock`
  empty). A first try (bc48ee898) renamed only names starting `blake3_`; on x86-64 the renamed references then pulled
  Mesa's assembly objects, whose `_blake3_hash_many_sse41` and ten more aliases the crate defines too (55 multiple
  definitions): 9034444b8 renames those aliases as well.
- Not measured: the hashing speed the other crates lost under `no_neon` (it no longer applies).

### webgpu's last 30 public_outside_interface findings: not reduced this run

READ at 9034444b8, each with what still calls it:

| findings | items | callers | what stops it |
|---|---|---|---|
| 1 | `add_window` | directx com/chosen.rs:117, opengl src/device.rs:72, direct3d-12 examples/directx/gpu.rs:60, trace replay.rs:104, webgpu tests/host | hosts give windows after the back end exists and the interface has no call for it: his second question (seventh run) |
| 4 | the impl block, `new`, `device_descriptor`, `INSTANCE_FLAGS` | those hosts, and direct3d-12 tests (answers, gpu, registers), directx tests/com.rs, shaders tests/common, webgpu tests/scenes/draw.rs and timestamps.rs | a host that adds a window must make its surface on the device's own wgpu instance, so it makes instance, adapter and device itself; the window-less callers could move to `StandaloneGpu` now, but the four stay public while any window host needs them, so they follow the second question |
| 20 | `Counters`, its 15 fields, `counters`, `frame_report`, `FRAME_REPORT`, `held` | 36 reads in webgpu's tests (bindings, writes, scenes and the scenes modules the browser page includes), directx tests/com.rs:957, examples/frames.rs | no interface call reports them; next step (waits on nothing): those tests become unit tests inside the crate, as the recorder's did, and the page stops printing them |
| 5 | `Depth24` (2), `depth24`, `UNORM24_MAX` (2) | webgpu tests copies.rs and depth.rs, the scenes page, direct3d-12 tests/answers.rs | `Caps`'s `DEPTH24_UNORM` answers only part (not float storage); goes with the unit-test move above |

### Milestones

- Reached this run: none newly. The seventh run's check finished and held (above). GI8's ARM64 link now holds
  without turning NEON off for other crates.
- GI4 still waits on his answer to the first question (fifth run); GI6's removal on the cost question; GI7 on the API
  track's OpenGL ES trait (AC10); GI8 part B on its Mesa compiler (AC11) and Gallium (AC8) traits.
- Next, waiting on nothing: webgpu's counter-reading tests as unit tests (20 + 5 findings), then the window-less
  callers on `StandaloneGpu`.

## The ninth run (2026-11-26): webgpu's counters inside the crate, window-less callers on `StandaloneGpu`, the Metal back end merged

Logs, lint outputs and the experiment in the scratch folder graphics-implementations/r9/ (before-*, after-*, m-*.log,
f16probe*); the job is tools/r9-job.sh, the counts tools/r9_rules.py and r9_filediff.py. Commits 8e20476d8 (Metal) and
ad62381ac (webgpu), both pushed; every number below MEASURED at ad62381ac on both machines unless named.

### His main (CORRECTED; the seventh and eighth runs were wrong here)

- `git fetch /Users/thomaseaton/Documents/GitHub/wcontainers +main:refs/owner/main` gives ac696ea19; `git
  merge-base --is-ancestor refs/owner/main HEAD` exit 0; `git log HEAD..refs/owner/main` empty: nothing to merge.
- That main holds the instruction-interface changes of the day, so this branch does too: `git grep` on refs/owner/main
  gives crates/processor-architecture/interface.rs:18 `pub trait ProcessorArchitecture: Sized + Clone`, :47
  `fn meets_expectations(`, :71 `fn simulate_state<'memory>(`, :137 `pub struct MemorySnapshot<...>`,
  crates/behavior-source/interface.rs:26 `fn execute_single_instruction_in_place(`, and `git show
  refs/owner/main:Cargo.toml` line 37 `type_complexity = "allow"`. No graphics crate names those interfaces (`git grep -l
  processor.architecture` over the graphics folders: 0 files).

### The Metal back end and its twenty shared programs (8e20476d8)

- From origin/graphics-metal-on-gpu-interface 1e837dfa6 (merge base with this branch 29f39d382; this branch changed
  none of these paths since): crates/gpu/conformance/suite.rs (+1,884, the twenty programs) and
  crates/gpu/implementation/metal (20 files), taken by `git checkout <branch> -- <paths>`, not by a merge, so the
  other branch's content that branch's merge carries is not taken. Taken beside them because gpu-metal does not
  resolve without them: crates/metal (interface, conformance, implementation/direct, byte for byte), the naga MSL
  patch it is built against (third_party/naga PATCHES and src/back/msl, this track's path) and the root manifest's two
  `overflow-checks` lines for wcontainers-metal-direct and wcontainers-gpu-metal. Cargo.lock regenerated on ARM64
  (`cargo metadata`): only the four workspace packages added, no outside crate added or changed.
- `cargo check --all-targets` of wcontainers-gpu-metal, -metal, -metal-direct and -metal-conformance exit 0 on both
  machines (their Metal code is `cfg(target_os = "macos")`; the Mac itself is not used).
- The shared suite (74 programs): on the recorder 74 passed (`--test conformance`; the recorder's whole package 235,
  was 215; trace 75, was 55). On webgpu over lavapipe 72 passed, 2 failed: GI2's depth24 rounding
  (`a_copy_within_one_depth_or_stencil_subresource_moves_the_region`, "Depth24Plus depth of texel 5:
  0.6249999180436085, not 0.625") and the new `programs_compute_in_16_bit_floats`.
- `programs_compute_in_16_bit_floats` on lavapipe: "a third in 16 bits: 0.33333334", the 32-bit value. Its cause,
  MEASURED with a scratch wgpu program (never committed; r9/f16probe.rs, same on both machines): converted to 16 bits
  and back in one program, every value comes back unrounded (1/3 as 0x3eaaaaab, 2049 as 2049), also through a 16-bit
  multiply by one; the same `f16(x)` stored into a 16-bit storage buffer is rounded right (0x3555, 0x6800, 0x7bff,
  0x0001), `quantizeToF16` rounds (0.33325195, 2048), and 2048 + 1 in 16 bits gives 2048. So lavapipe keeps a 16-bit
  value held in a register at 32-bit precision and rounds it only where it is stored as 16 bits. READ in the pinned
  Mesa: no NIR algebraic rule drops `f2f32(f2f16(x))` (only the exact `fquantize2f16` lowering names the pair), and
  gallivm's `nir_op_f2f16` emits a real `fptrunc` (lp_bld_nir_soa.c:3292); INFERRED: the pair is removed after NIR, in
  the LLVM code llvmpipe builds. A device's precision, not a defect of ours: the recorder and Metal (216 of 216 on his
  Mac) pass it. Listed beside GI2's four; no allowance added to the suite.

### webgpu's counter-reading tests are unit tests (ad62381ac)

- bindings.rs, writes.rs, scenes.rs, copies.rs and the counting halves of prepare.rs, queries.rs and pulled.rs moved
  from tests/ into unit_tests/ (as first_draws.rs, query_sets.rs, pulled_costs.rs), declared by unit_tests.rs under
  `cfg(all(test, not(target_arch = "wasm32")))`, as the recorder's are; the depth probe's test left tests/depth.rs for
  unit_tests/depth_probe.rs. The scene modules they share with the scenes page name `super::` instead of `crate::`,
  and read counts through their includer's `made`: the unit tests give the back end's counters, the page gives none
  and its checks leave the counts out (web/draw.mjs accepts "(not counted here)"; the page no longer prints counters
  or the probe's value, it shows whether `DEPTH24_UNORM` is declared). The pool check moved from renames.rs to its
  own scenes/pool.rs so tests/features.rs and the Windows tests/direct3d.rs need no `made`.
- `Counters`, `counters`, `held`, `depth24`, `Depth24`, `UNORM24_MAX` and `FRAME_REPORT` are crate-private (the
  test-only ones under `cfg(test)`); examples/frames.rs keeps the report line's prefix as its own constant.
- crates/directx/tests/com.rs's ignored `constants_rewritten_between_draws_make_no_bind_group_per_draw_on_webgpu`,
  which read `counters()`, became the unit test
  `constants_as_the_direct3d_11_front_makes_them_rewritten_per_draw_make_no_bind_group_per_draw` (the front's buffer
  usage, intent and `Discard` writes), still ignored as the known failure; run with `--ignored` on lavapipe it fails as
  its note says (2 bind groups after the first draw, pictures right).

### Window-less callers on `StandaloneGpu` (ad62381ac)

- `WebGpuConfig` gained `software` (the system's software adapter, WARP on Windows, asked for and taken), `required`
  and `without` (wgpu features the device must have or lack). direct3d-12's tests/answers.rs and tests/registers.rs
  (lavapipe taken), tests/gpu.rs (GPU only, as before), and the shaders' tests/common/mod.rs (`webgpu_on`,
  `webgpu_with`, `webgpu_on_warp`) now build webgpu through `StandaloneGpu`; answers.rs keeps its own `UNORM24_MAX`.
- Not moved, with the reason: crates/opengl/src/device.rs is a window host, not window-less (READ :49-75: it makes each
  window's surface on the device's own wgpu instance and calls `add_window`); crates/directx/src/com/chosen.rs,
  direct3d-12's examples/directx/gpu.rs, trace's replay.rs and webgl's browser examples are window or browser hosts;
  webgl's tests/against_webgpu.rs is `#![cfg(windows)]` and cannot be compiled here.
- direct3d-12 on lavapipe (new in this run): 61 passed, 3 failed: tests/gpu.rs's three, which refuse a CPU adapter
  ("the adapter is the software llvmpipe ..., not a GPU"), as their old `assert_ne!` did.

### Findings by rule (linter da55b9d7, gpu-webgl's old lints table in the copy; tables identical on both machines)

| | afe71ff74 (before) | ad62381ac (after) |
|---|---|---|
| whole workspace | 80,067 | 81,969 |
| webgpu public_outside_interface | 30 | 5 |
| webgpu all rules | 2,835 | 2,815 |
| gpu conformance all rules | 2,905 | 3,722 (the twenty programs: magic_literal +670, text rules) |
| crates/gpu/implementation/metal | 0 | 548 (public_outside_interface 33, conformance_not_run 3, summary/name_unanswered 508) |
| crates/metal | 0 | 558 (trait_not_implemented 2, conformance_untested_method 6, conformance_not_run 2, ...) |
| direct3d-12 / directx / shaders | 4,984 / 4,961 / 4,714 | 4,986 / 4,957 / 4,713 |

- webgpu's other changes: constant_defined_twice +2 (`FRAME_REPORT` in examples/frames.rs), summary_unanswered +7
  (new summaries wait on the model's answers; the key stays on the Mac), the moved files' text findings unchanged in
  number. direct3d-12 constant_defined_twice +2: `UNORM24_MAX` in answers.rs, and registers.rs's `TARGET_SIDE` now
  also defined in crates/metal/conformance.
- webgpu's 5 left: the inherent impl block, `new`, `device_descriptor`, `INSTANCE_FLAGS`, `add_window`; every caller
  left is a window or browser host (above), so they wait on his second question (seventh run).

### Measured at ad62381ac (both machines alike)

- `cargo check --all-targets`: 21 graphics packages exit 0 (the four Metal ones included); gpu-webgl and shaders exit
  101 (166 error lines, 165 unsafe), as before. clippy `--all-targets --no-deps -D warnings` of gpu, conformance,
  recording, trace, webgpu, gpu-metal, direct3d-12, direct3d-11 exit 0; rustfmt `--check` of the 47 changed files and
  `cargo fmt --check -p wcontainers-gpu-webgpu` exit 0; Cargo.lock hash the same before and after.
- Tests: gpu 37, recording 235, trace 75, directx-graphics-infrastructure 13, graphics-test 16, direct3d-11 69,
  shader-converters linked 7 and contained 7 pass.
- webgpu on lavapipe: 154 passed, 5 failed, 4 ignored (was 135, 4, 3): GI2's four
  (`unit_tests::copies::depth_and_stencil_parts_copy_and_read_back_exactly`, the BC test, the depth24 copy in the
  suite, `present_shows_the_frame`) and `programs_compute_in_16_bit_floats`; its unit tests 65 passed, 1 failed, 1
  ignored.
- Scratch copy (old lints tables): wasm32 checks of the libraries and of the scenes, browser and replay pages exit 0;
  shaders' tests 158 passed, 5 ignored on lavapipe; Mesa built (109 s ARM64, 76 s x86-64), nir 41 passed with 2
  ignored and opengl 11. gpu-webgl's tests ran without an EGL named: 17 passed, its 74 suite programs failed to open
  a context (not a measurement of webgl).

### Milestones

- Reached this run: none newly (GI4 still waits on his answer to the first question, fifth run). Done and measured at
  a pushed commit: webgpu's counter tests inside the crate and the window-less callers on `StandaloneGpu` (GI4's layout
  work), the Metal back end and its twenty programs on this branch, run on the recorder and on lavapipe.
- Next: GI4 waits on him; webgpu's last 5 on his second question; GI6's removal on the cost question; GI7 on the API
  track's OpenGL ES trait (AC10); GI8 part B on its Mesa compiler (AC11) and Gallium (AC8) traits.

## The tenth run (2026-11-27): GI7, WebGL 2 on the OpenGL ES crate's trait

Logs in the scratch folder graphics-implementations/r10/ (before-*, before2-*, before3-*, after-*, after2-*, after3-*,
profile-*, exp-keep-arm.log, dev*.log); the job is tools/r10-job.sh, the draw counter tools/r10_drawcount.py, the
mechanical passes tools/gi7_port.py, gi7_calls.py, gi7_fix.py, gi7_functions.py, gi7_handles.py, gi7_mirrors.py,
gi7_split.py. Every number below MEASURED at a pushed commit, both machines, unless named.

### His main

- `git fetch /Users/thomaseaton/Documents/GitHub/wcontainers main` gives ac696ea19; `git merge-base --is-ancestor
  FETCH_HEAD HEAD` exit 0 and `git log HEAD..FETCH_HEAD` empty: nothing to merge (the day's instruction-interface
  changes are in it, as the ninth run recorded; no graphics crate names those interfaces).

### What came from the API track (24c372f21)

- `crates/egl` and `crates/opengl-es` (interfaces, constants, `implementation/direct`, the OpenGL ES conformance
  crate) from origin/graphics-api-crates as at 1571b4566, the docs-only rerun of 9429dd43f (`git diff 1571b4566
  origin/graphics-api-crates -- crates/egl crates/opengl-es` empty), by `git checkout <branch> -- <paths>`. No
  generator path was taken: the crates build without one (the generator is its own workspace, tools/
  api-crate-generator, and nothing in the two crates reads it); their files name it in their first line only.
- MEASURED: all five packages check with `--all-targets`, clippy `-D warnings` exits 0, and the OpenGL ES suite on
  the direct crates over the pinned Mesa's EGL passes 4 of 4 (`TEST-OPENGL-ES-DIRECT`).

### GI7: gpu-webgl on the trait (19feea113, 900024812, 0833bd8d2, d0f51528a)

- `Gl<O: OpenGlEs>`: every glow call is a call of the trait (`O` is the OpenGL ES context); glow and khronos-egl are
  gone from webgl's dependencies (nir still uses them). Natively `Gl<wcontainers_opengl_es_direct::OpenGlEsContext>`
  implements `StandaloneGpu` with `GlConfig { egl: Option<PathBuf>, off }`: it loads the EGL library (once per
  process and folder: below), makes an OpenGL ES 3 context with a 1 by 1 pixel buffer, and keeps the EGL objects in
  a guard destroyed after the context's last call. In the browser `Gl<O>` implements `StandaloneGpu` for any `O`
  with `GlConfig { gl: O, off }`, waiting for the OpenGL ES crate's implementation on WebGL.
- platform.rs is the OpenGL ES calls in the forms the back end uses (names, logs, strings, extensions, the copying
  buffer read) and the EGL context; the old native and browser platform modules (function pointers, transmutes, the
  JSPI import, khronos-egl) are gone. The extension calls are the trait's `*_oes`, `*_ext`, `*_angle` methods.
- What the trait lacks (NEEDED-FROM-API-CRATES.md, section "After GI7", for the API track): glStencilFuncSeparate
  and glStencilOpSeparate (missed by our own list; until then a block whose faces differ loses the device as not
  built, no test meets it), eight extension values (defined in platform.rs with the registry's numbers until then),
  the WebGL implementation, eglCreateWindowSurface, an owned EGL context, the cost of the glue's checks, and the
  library unloaded with its last handle.
- What it costs: no window surface natively, so `create_surface` refuses every window (as it did on Linux, where no
  host ever gave one); the Windows ANGLE test `present_shows_the_frame` is ignored with that reason; directx's
  `webgl` feature (Windows only) would not build: the change it needs is graphics-implementations/r10/
  directx-webgl.patch, not applied (directx is not this track's). The browser pages (webgl's `browser` and
  `draw-cost`, trace's `replay`) do not build for wasm32 until the WebGL implementation exists; the browser's
  `#[unsafe(no_mangle)] extern "C" fn suite_run` is a `#[wasm_bindgen]` export now (INFERRED to keep the plain
  WebAssembly export the page's `WebAssembly.promising` calls; not run, the page cannot build yet).
- Its two helper impl blocks are functions taking `gpu: &mut Gl<O>` (900024812, tools/gi7_functions.py): 66 methods;
  the constructor and the six public accessors stay in one inherent block.
- Its handles are plain data (d0f51528a): `Buffer`, `Texture`, `TextureView`, `Sampler`, `Shader`, `Program`,
  `Blend`, `DepthStencil`, `Raster`, `VertexLayout`, `BindingSet`, `QuerySet`, `Readback`, `Surface` are `pub struct
  X(pub u64)`, deriving only `Clone` and `Debug`; `Fence<F>` is `{ sync: Option<F>, done: Rc<Cell<bool>> }` with pub
  fields, as webgpu's. The back end keeps each object in a table per kind until `destroy` (a read back until it is
  finished; shaders and programs of equal text are one object and leave with their last handle); a number it never
  gave or already destroyed is refused (`Invalid` where the call answers a result, the device lost where it answers
  nothing). The Gpu methods the back end also called itself are split into a method that looks the handles up and an
  internal function on the objects it holds (`make_texture`, `write_texture_held`, `read_back_held`, ...); a draw's,
  a pass's and a copy's objects are looked up once at the method (`Drawn`, `HeldPass`, `Region`, `Place`, `Source`).
  Textures the back end makes for itself never enter the table.
- The EGL library once per process (0833bd8d2): the speed comparison below found the whole suite in one process
  31% slower after the port, every program about 55 ms more (in-process profile, ARM64: sum 12,084 ms before, 15,881
  after); the glue unloads the library with its last handle and Mesa loads its driver again. A scratch copy keeping a
  second load alive gave 12.2 s (exp-keep-arm.log); the commit keeps the loaded library in a process-wide list.

### Unsafe lines (the track's one method, tools/count-unsafe.sh)

| crate | d19c23829 (before) | d0f51528a (after) |
|---|---|---|
| gpu-webgl | 159 (implementation.rs 96, platform.rs 41, state.rs 8, shader.rs 5, depth.rs 4, caps.rs 3, examples/browser.rs 1, examples/common/angle.rs 1) | 0 |
| every other crate of the track | unchanged (webgpu 19, shaders 71, shader-converters 5, nir 113, opengl 354, test-window 12, the rest 0) | unchanged |
| total | 733 | 574 |

Brought in, not written here (the API track's `implementation/direct` crates, each denying unsafe code and marking
each use): egl-direct 56 lines, 39 `#[expect(unsafe_code, reason)]` marks; opengl-es-direct 474 lines, 318 marks
(the API track's own count, 95 and 792, counts comment lines too); egl, opengl-es and the conformance crate 0.

### Measured at the pushed tip d0f51528a (both machines alike unless named; after3-*.log)

- `cargo check --all-targets`: egl, egl-direct, opengl-es, opengl-es-direct, opengl-es-conformance, gpu-webgl,
  shaders, gpu-trace, directx exit 0 under the workspace lints, `forbid` included (before: gpu-webgl 101 with 166
  error lines, shaders through it). clippy `--all-targets --no-deps -D warnings` and `cargo fmt --check` of gpu-webgl
  exit 0; clippy of the webgl library for wasm32 exits 0 (dev22). Cargo.lock: the five API packages added, glow and
  khronos-egl no longer webgl's (still nir's); the same hash before and after each job on both machines.
- wasm32: the libraries of gpu-webgl, gpu-webgpu, gpu, gpu-trace, opengl-es and egl exit 0; webgpu's scenes page 0;
  webgl's `browser` and `draw-cost` and trace's `replay` 101 (no WebGL implementation of the trait yet).
- gpu-webgl on the pinned Mesa's EGL (llvmpipe, surfaceless, no old lints table any more): 89 passed, 2 failed, its
  17 own tests and 72 of the 74 suite programs; the two are the ones that failed before the port, the same way
  (`a_copy_within_one_depth_or_stencil_subresource_moves_the_region`: depth24 rounding, 0.6249999 for 0.625;
  `edges_through_pixel_centres_follow_the_top_left_rule`: texel (0, 0) not drawn). Before (d19c23829, scratch copy
  with the old table, both machines): the same 89 and 2.
- shaders 158 passed, 5 ignored (lavapipe); the OpenGL ES suite on the direct crates 4 of 4.
- Not run: ANGLE (Windows only, the desktop is not used in this run), the browser page (cannot build yet).

### Speed before and after (release, llvmpipe with LP_NUM_THREADS=4, one test thread)

The draw-heaviest suite programs by the number of interface draws each makes (counted on the recorder through the
trace crate, tools/r10_drawcount.py: 55, 8, 6, 5, 4, 3, 3), each run alone 7 times, median ms; and the whole suite in
one process, 3 runs. "absent" is `absent_abilities_answer_absent`, which draws nothing: the process, the context and
the probes.

| ARM64 | d19c23829 (two runs) | 19feea113 | 0833bd8d2 | d0f51528a |
|---|---|---|---|---|
| every_vertex_format_reads_its_element (55 draws) | 717, 726 | 727 | 723 | 722 |
| the_occlusion_counter_counts_every_sample_that_passes (8) | 376, 380 | 379 | 378 | 377 |
| missing_components_read_their_defaults (6) | 445, 450 | 449 | 448 | 445 |
| stencil_operations_and_tests (5) | 250, 252 | 253 | 251 | 250 |
| copies_between_depth_stencil_textures_move_both_aspects (4) | 245, 249 | 247 | 250 | 246 |
| vertices_pulled_from_storage_match_the_fetched_ones (3) | 175, 177 | 176 | 177 | 175 |
| textured_draw_with_depth_and_blending (3) | 266, 269 | 268 | 266 | 266 |
| absent | 176, 179 | 177 | 177 | 176 |
| whole suite, one process (s) | 12.12 to 12.25 | 16.00 to 16.11 | 12.11 to 12.13 | 12.08 to 12.11 |

| x86-64 | d19c23829 (three runs) | 19feea113 | 0833bd8d2 | d0f51528a |
|---|---|---|---|---|
| every_vertex_format_reads_its_element | 667, 718, 666 | 669 | 668 | 727 |
| the_occlusion_counter_counts_every_sample_that_passes | 244, 262, 243 | 247 | 248 | 265 |
| missing_components_read_their_defaults | 272, 270, 272 | 274 | 278 | 298 |
| stencil_operations_and_tests | 204, 202, 204 | 204 | 208 | 225 |
| copies_between_depth_stencil_textures_move_both_aspects | 201, 199, 201 | 203 | 205 | 222 |
| vertices_pulled_from_storage_match_the_fetched_ones | 169, 168, 172 | 178 | 172 | 176 |
| textured_draw_with_depth_and_blending | 217, 216, 223 | 233 | 223 | 221 |
| absent | 170, 169, 172 | 187 | 174 | 171 |
| whole suite, one process (s) | 10.34 to 11.05 | 13.89 to 14.72 | 10.31 to 10.33 | 10.35 to 10.39 |

- Reading: on ARM64, the quieter machine, every draw-heavy program is within 1% of before at every commit: the glue's
  checks (an eglGetCurrentContext per command, the per-draw attribute queries, the pixel store reads) cost nothing
  visible next to llvmpipe's own work, and the plain-data handles nothing either. On x86-64 the numbers move by up
  to 8% between runs of the same commit (before: 667 and 718 for the first program), and the tip's run met a
  one-minute load of 8 against 4 to 5 for the others; its whole suite equals before's. The one real loss, the
  library reloaded for every back end, is gone since 0833bd8d2.
- The x86-64 before run (before-x86.log) built with 96 jobs: its job omitted `--jobs 12`, against the run's rule
  (every later job passed it). Its times are kept because the runs that followed with 12 agree with it.

### Linter (da55b9d7, x86-64, no model key; r9/after-x86 at ad62381ac, the code of d19c23829, against r10/after3-x86)

| crates/gpu/implementation/webgl | before | after |
|---|---|---|
| all rules | 6,724 | 6,649 |
| public_outside_interface | 177 | 88 (the handles' private fields and `PartialEq`, the helper blocks, `pub mod platform` and the Rc handle types gone) |
| conformance_not_run | 0 | 2 (below) |
| unparsed | 7 | 7 |
| name_unanswered, summary_unanswered | 0, 4 | 20, 18 (new names and summaries wait on the model's answers; the key stays on the Mac) |

- New, for the orchestrator: conformance_not_run 2: "`wcontainers_gpu::StandaloneGpu` is implemented for
  `wcontainers_gpu_webgl::Gl<wcontainers_opengl_es_direct::OpenGlEsContext>`, which is not an exported type, so the
  conformance suite, run on the exported one, never runs this implementation" (and its twin on the run's line). The
  native `StandaloneGpu` names the direct implementation because the EGL type cannot be named by `Gl<O>` alone (a
  generic impl over `O: OnEgl<E>` leaves `E` unconstrained). It runs: conformance_run.rs builds that type and its 74
  programs run (above).
- crates/egl 141 and crates/opengl-es 1,377 findings come with the API track's crates (their own status counts them).

### Milestones

- GI7 reached by its brief's bar where it can be measured here: the crate and shaders build under `forbid` with all
  targets on both machines; gpu-webgl's 17 and the shared suite pass as before the port (on Mesa's EGL, not ANGLE:
  ANGLE is the desktop's, not used in this run); shaders 158 (157 and the tessellation test); wasm32 check of the
  library exit 0 under `forbid`. Not met: the browser pages, which wait on the trait's WebGL implementation. The
  independent check is owed.
- Also done: webgl's two helper blocks as functions, its handles as plain data, gpu-webgl's 159 unsafe lines gone.
- Next: GI4 and the window question wait on the owner; GI6's removal on the cost question; GI8 part B on the API
  track's Mesa compiler (AC11) and Gallium (AC8) traits; the browser route and two-sided stencil on the API track
  (NEEDED-FROM-API-CRATES.md, "After GI7").

## The eleventh run (2026-11-27): GI8 part B on the Mesa compiler's trait, the bridge's home, the two webgl failures

Logs in the scratch folder graphics-implementations/r11/ (at-383cea56b-arm.log and -x86.log are the measurement
at the pushed tip; dev*.log the work; probe*-*.log the experiments; lint-* the linter outputs); the job is
tools/r11-job.sh, the port of direct.rs tools/gi8b_direct.py with gi8b_flat.rs.txt, the rule tables
tools/r11_rules.py, the experiment r11/probe_r11.rs (never committed: put into a scratch copy only). Commits
8570ccee4, 915486ad5, 383cea56b, pushed.

### His main

- `git fetch /Users/thomaseaton/Documents/GitHub/wcontainers main` gives ac696ea19; `git merge-base --is-ancestor
  FETCH_HEAD HEAD` exit 0, `git log HEAD..FETCH_HEAD` empty: nothing to merge (MEASURED). The day's
  instruction-interface changes are in it, as the ninth run recorded; no graphics crate names those interfaces.

### The API track's proposal: the bridge's C and its build move into crates/mesa-compiler/implementation/direct

**Yes.** The bridge is the outside API's C; it belongs beside the only crate that calls it, and nir then holds no
C. A second reason, MEASURED this run: nir's tests link today only because the direct crate's undefined `wc_*`
references are met by the archive nir's build makes (both linkers, ARM64 ld.bfd and x86-64 rust-lld); nir itself no
longer names a bridge function, so with ld.bfd's one pass this rests on the order rustc lists the two crates'
archives (INFERRED). With the build in the direct crate its own archive follows its own references.

What moves (paths as on this branch):
- crates/nir/bridge/: bridge.c, bridge.h, bridge_private.h, flat.c, flat.h, glsl.cpp, spirv.c, to
  crates/mesa-compiler/implementation/direct/bridge/.
- From crates/nir/build.rs into the direct crate's own build.rs: the bridge's compile (the `cc` build of bridge.c
  and flat.c, spirv.c with `standalone`, and the GLSL front glsl.cpp: lines 144 to 171 and 194 to 202), the include
  folders and the flags read from Mesa's compile commands (`INCLUDES`, `FLAGS_FROM`, `CPP_FLAGS_FROM`), the static
  link of Mesa's compiler libraries (`LIBRARIES`, lines 204 to 219), the renamed copy of Mesa's BLAKE3
  (`renamed_blake3`, `tool` and their constants), `mesa_dependencies` and `SYSTEM_LIBRARIES`.
- nir's `standalone` feature becomes the direct crate's (nir's feature turns it on), since the OpenGL driver linked
  into Mesa's own library takes only bridge.c and flat.c and links no Mesa library twice.

What nir keeps: src/ (bind.rs, direct.rs, lib.rs, mesa.rs, spirv.rs, the routes over the trait), tests/ and
corpus/, and a build.rs that only sets `cfg(mesa)` and the converter version's parts and the reference paths:
`WCONTAINERS_MESA_MADE_FROM`, `WCONTAINERS_NIR_SOURCES`, `WCONTAINERS_LAVAPIPE`, `WCONTAINERS_EGL`. The pinned Mesa
build itself (crates/nir/mesa: the flake, `build`, meson_build.rs) stays where it is for now: opengl's build.rs,
the webgpu suite on lavapipe and the webgl suite on Mesa's EGL use it too; moving it is a separate step.

Conditions, each measured before as needed: (a) the ARM64 link repairs stay (no libmesa; Mesa's BLAKE3 from the
renamed copy: seventh and eighth runs); (b) with no `WCONTAINERS_MESA` the direct crate compiles nothing and links
nothing, so every build without Mesa still checks; (c) the converter version still changes when the bridge's C
changes (cache keys): the direct crate hands its bridge's hash to nir (a `links` key and `DEP_` variable, as
shader-converters-linked does) or nir hashes the moved folder; (d) the standalone-only functions are declared
only with the feature (NEEDED-FROM-API-CRATES.md, "After GI8 part B's first step", item 3).

### GI8 part B, first step: nir on the Mesa compiler's trait (8570ccee4, 915486ad5, 383cea56b)

- crates/mesa-compiler and crates/mesa-compiler/implementation/direct taken from origin/graphics-api-crates
  051b56c5f by `git checkout <commit> -- crates/mesa-compiler` (only that path; nothing else of that branch), byte
  for byte. Cargo.lock: the two workspace packages added and nir's and opengl's new edges, no outside crate
  (14 added lines; hash 7c2859246daceed2 the same before and after every job on both machines).
- `Nir<M: MesaCompiler>` holds the compiler and its shader; its methods (`impl<M: MesaCompiler + Clone>`) call the
  trait; `route`, `route_patches` and `module` are generic. nir's own types (`Stage`, `Swizzle`, `Wrap`,
  `TextureSwizzle`, `NearestSampler`, `PositionTransform`, `StreamedOutput`, `GlslName`) stay and are converted to
  the trait's at the call, so opengl's code changed only in naming `Nir` (an alias over the direct crate's
  `Bridge` in src/state.rs). `from_raw` and `compiler_options` are gone (the Gallium side, AC8).
- Every number the bridge gives is read by a checked conversion (zerocopy's `TryFromBytes` on the enumerations, in
  their C order), refused by name as `ConvertError::Unknown(enumeration, value)`: the flat form's stage, type
  kinds, scalars, dimensions, variable modes, built-ins, interpolations, storage formats, instruction kinds,
  geometry and tessellation enumerations; `to_common_form`'s result code and each binding's kind (the kind was an
  unchecked array index before); the GLSL names' kind and interpolation. CORRECTION of the third run's part A note:
  there only the instruction operations (`variant`, `deref_kind`) were checked; the structure fields above were still
  `repr(C)` Rust enums the bridge filled in place (`Kind`, `FlatStage`, `TypeKind`, `FlatScalar`, `Dim`, `VarMode`,
  `FlatBuiltIn`, `FlatInterpolation`, `Format`, the geometry and tessellation enums, `BindResult`, `GlslNameKind`,
  `Interpolation`), undefined for a value outside them (READ at 7e53ee79e). Now every one is checked.
- Hostile test, tests/hostile_compiler.rs: a stand-in implementation of the trait giving numbers past every
  enumeration (0x80000001); 7 tests, each refusal by name, no panic, no Mesa reached.
- MEASURED at the pushed 383cea56b, both machines alike (Mesa built in the job, 101 s x86-64):

| | ARM64 (ld.bfd) | x86-64 (rust-lld) |
|---|---|---|
| check, Mesa on, workspace lints (`forbid`): mesa-compiler, mesa-compiler-direct | exit 0, 0 errors | exit 0, 0 errors |
| check, Mesa on, `forbid`: nir `--lib` | exit 0 (before: 59 errors, GI1) | exit 0 |
| check `--all-targets`, Mesa on, `forbid`: nir | exit 101: 43 unsafe errors, all in the corpus tests' llvmpipe.rs and lavapipe.rs (A6, A7) | the same |
| check without Mesa: nir, opengl | exit 0 | exit 0 |
| nir `--lib --test route --test hostile_compiler` under `forbid` | 35 passed | 35 passed |
| nir, whole package, old table in the scratch copy | 48 passed, 2 ignored (41 + 7 hostile) | 48 passed, 2 ignored |
| clippy `-D warnings` (nir, mesa-compiler, -direct; lib, route, hostile_compiler) | exit 0 | exit 0 |
| `cargo fmt --check -p wcontainers-nir` | exit 0 | exit 0 |
| opengl, Mesa on, old table in the scratch copy | does not compile: `compiler_options` not found (screen.rs:578), `from_raw` not found (state.rs:1138), 3 errors following from them | the same |
| gpu-webgl on Mesa's EGL (unchanged code) | 89 passed, 2 failed (the two below) | 89 passed, 2 failed |

- What it costs: opengl's Mesa build (scratch copy, old table) passed 11 tests before this run and does not compile
  now, until the Gallium crate gives the screen's options and the shader states' owned shaders
  (NEEDED-FROM-API-CRATES.md, "After GI8 part B's first step", item 1). It was never under `forbid`. GI8's bar (the
  GLES lists, at least 110,431 of 110,703) needs opengl, so it waits on AC8.
- Linter da55b9d7, no model key, tables identical on both machines (83,865 findings each), against the same linter
  on 7e53ee79e (ARM64): crates/nir 984 to 953 (magic_literal 121 to 105, name_unanswered 58 to 40, verb_not_first 28
  to 14; summary_unanswered 6 to 16 and the summary-form rules +3 to +6 for the new items, which wait on the model's
  answers; depends_on_implementation 1 to 2: nir's tests depend on the direct crate, as they must to reach Mesa);
  crates/opengl 1,327 to 1,329 (depends_on_implementation +1: it names the direct crate, being Mesa's driver;
  summary_unanswered +1); crates/mesa-compiler 477 (the API track's crates: number_constant_without_link 209,
  summary_unanswered 79, magic_literal 67, name_unanswered 47, public_outside_interface 8, the rest below 20).
  Also new, from the added crate: shaders' constant_defined_twice +1 (`NARROW_BITS = 16` in
  src/dxil/widths.rs equals the bridge's; shaders cannot name it). compiler_view_missing 53 to 43 is the before
  run's own compile gap (wcontainers_arm64 did not compile in that copy), not this change.

### The two suite programs that fail on webgl over Mesa: causes (MEASURED, both machines alike)

Experiment r11/probe_r11.rs, run in a scratch copy of webgl as unit tests against Mesa's EGL (llvmpipe, LLVM
21.1.8; ARM64 128-bit and x86-64 256-bit give the same lines).

**`edges_through_pixel_centres_follow_the_top_left_rule`: Mesa's GL state tracker, under the upper-left clip
origin the back end chooses; the test's expectation is right (Direct3D's rule, which the fronts need).** The suite's
two triangles drawn in plain GL, each route of the back end, memory row 0 (Direct3D's top) first:

| EXT_clip_control upper-left, y as given (the back end's route where the extension exists) | lower-left, y negated in the program (its route without it) | the suite's expectation |
|---|---|---|
| `....` `AAB.` `ABB.` `BBB.` | `AAA.` `AAB.` `ABB.` `....` | `AAA.` `AAB.` `ABB.` `....` |

With the upper-left origin the top row and left column are dropped and the bottom row taken: the bottom-left
rule. READ in the pinned Mesa, src/mesa/state_tracker/st_atom_rasterizer.c:277-283: `bottom_edge_rule` is set for
a top-origin framebuffer and toggled again when `ClipOrigin == GL_UPPER_LEFT`, and llvmpipe applies it
(lp_setup_tri.c:312, 505). GL does not fix which edge rule a rasterizer uses, so this is allowed GL; the back end
assumes upper-left gives Direct3D's rule (true on ANGLE over Direct3D 11, the route it was built on). Fix, next
step: the back end probes the rule once (these two triangles) and, where upper-left gives the bottom-left rule,
draws with the lower-left origin and y negated (keeping `ZERO_TO_ONE` depth through EXT_clip_control), which the
second column shows gives Direct3D's rule on llvmpipe. Not built this run.

**`a_copy_within_one_depth_or_stencil_subresource_moves_the_region` (Depth24Plus texel 5, 0.6249999 for 0.625):
the back end's write and read arithmetic, which Mesa's compiler and sampler do not meet; the expectation is right.**
The texel was not copied: it is the write and the read alone. Per value v (24-bit), the float the write program
makes (E), what llvmpipe stores for it and what the read program gives back:

| v (texel) | v / (2^24 - 1), nearest float | E, the write program's float | stored | read back |
|---|---|---|---|---|
| 10,485,759 (0.625, texel 5) | 0x3f200000 | 0x3f1fffff | 10,485,758 | 10,485,758 (fails) |
| 12,582,911 (0.75) | 0x3f400000 | 0x3f3fffff | 12,582,910 | 12,582,910 |
| 14,680,063 (0.875) | 0x3f600000 | 0x3f5fffff | 14,680,062 | 14,680,063 |
| 16,777,215 (1.0) | 0x3f800000 | 0x3f7fffff | 16,777,214 | 16,777,215 |
| 14,680,063 written from 0x3f600000 | | | 14,680,063 | 14,680,064 |

- Write: E is v 2^-24 exactly, one float step under the nearest: the program's `v * 2^-24 + v * 2^-48` (convert.rs;
  webgpu's fill.rs writes the same sum in WGSL) is regrouped by Mesa's NIR into `v * (2^-24 + 2^-48)` (READ:
  nir_opt_algebraic.py:246, the inexact rule `fadd(fmul(a, b), fmul(a, c))` to `fmul(a, fadd(b, c))`), and
  2^-24 + 2^-48 rounds to 2^-24. llvmpipe then stores round(E (2^24 - 1)) (READ: lp_bld_conv.c:307-323), one low
  for every v above 2^23. GLSL ES and WGSL let a compiler regroup; the comment's "rounded once" does not hold.
- Read: llvmpipe samples a stored k as k times the float nearest 1/(2^24 - 1) (READ: lp_bld_conv.c:416-427), one or
  two steps above k 2^-24, so the read program's round(d (2^24 - 1)) gives k + 1 in the upper quarter of each
  binade (k = 14,680,063 reads 14,680,064 in the last row). For 0.875 and 1.0 the two errors cancel; for 0.625 and
  0.75 only the write's shows (the suite stops at the first, texel 5).
- The same two steps explain GI2's lavapipe failure of this program and of webgpu's
  `depth_and_stencil_parts_copy_and_read_back_exactly` (identical message; webgpu's write is the same sum).
  INFERRED for webgpu's read: not probed.
- Fix, next step, both halves together (the write alone turns 0.875 into a failure: k + 1 on read): write the
  nearest float with integers only (`uintBitsToFloat(floatBitsToUint(float(v) * 2^-24) + (v != 0 ? 1 : 0))`: v
  2^-24 is exact and the remainder is more than half and at most one step; MEASURED above: the "E + 1" write of
  0x3f200000 stores 10,485,759), and read by inverting the device's own conversion, chosen by a probe at start
  (nearest float, as a Direct3D device gives, against k times the rounded reciprocal, as llvmpipe gives), since the
  two give the same float for different k in the upper quarter. The write half is saved as
  r11/depth-write-fix/write-half.patch, not committed.

### shader-converters' 5 lines and opengl's 354: which API crate takes them, and what each waits on (READ)

- shader-converters, 5 (implementation/linked/implementation.rs: the `BoundaryFunction` type, the `unsafe extern
  "C"` block of our C boundary over dxbc-spirv and dxil-spirv, the call, the config's `PointerAndLength`, the
  output read). The outside API is our C boundary (cpp/) over the two converters; by the one-crate-per-API ruling
  they go to the API track's crate for it (the generator's trait over that boundary, linked/ becoming its
  `implementation/direct`), or go entirely with the linked route if GI6 removes it. Waits on: the owner's question
  1 (may the linked route stay, given the contained route's measured cost: 150 to 330 ms once per process, about
  twice per shader, 22 to 32 s more on the worst game shader, third run); only if it stays does the API track
  write the crate.
- opengl, 354 (MEASURED by kind with the counting method: 249 lines in `unsafe` blocks reading and writing Gallium's
  structures through pointers and calling Mesa's helpers, 82 `unsafe extern "C" fn` callbacks Mesa calls through
  `pipe_screen` and `pipe_context`, 13 `unsafe fn` of ours, 8 `Box::from_raw` of driver objects Mesa hands back, 1
  `extern` block, 1 `#[unsafe(no_mangle)]` entry point `wcontainers_screen_create`). All go to the Gallium crate
  (AC8): its trait of the 95 callbacks our driver fills, its trait of the 23 helper calls and our two field readers
  (NEEDED-FROM-API-CRATES.md, seventh run), with the screen's NIR options and owned shader states of item 1 above;
  opengl then implements the callbacks' trait over `Gpu`. Waits on: AC8, which the API track's ORDER line has
  waiting on agreement of where the OpenGL driver lives (the back-ends track).

### Milestones

- Reached: none of the brief's bars newly. Done and measured at a pushed commit: GI8 part B's first step (nir on
  the Mesa compiler's trait, its library under `forbid` with Mesa on, nir 113 to 56 `unsafe` lines, the enum
  SECURITY finding closed on our side with a hostile test); the proposal answered; both webgl failures' causes found
  by experiment. GI7's independent check held (orchestrator's note).
- Next: the two webgl fixes above (wait on nothing; the next run's first work); GI8 part B's rest (opengl as the
  Gallium trait's implementation, the GLES lists) waits on AC8 and on the bridge's move (the API track); nir's
  corpus tests' 56 lines on A6 (a desktop OpenGL crate) and A7 (Vulkan); GI4 and the window question on the owner;
  GI6's removal on question 1.
- Not done: the hostile-guest suite (none exists; the thread-test design review is still owed to the owner).

## The twelfth and thirteenth runs (2026-11-27): both webgl failures fixed, nir on the Mesa compiler's typed chain, the OpenGL ES items, the page harness

Logs in the scratch folder graphics-implementations/r12/ (the twelfth run: dev*.log, at-92cfc5a76-x86.log) and r13/
(dev13a-x86.log and -arm.log, at-93ad9bfa6-x86.log and -arm.log, the outputs at-93ad9bfa6-x86/out); the job is
r13/tools/r13-job.sh (at-ade36e509 and at-07e3baae7 logs are the last two commits); the 24-bit depth model r13/tools/d24model.py; the linter tables r13/tools/lint_table.py. The
twelfth run pushed four commits and ended before writing them here; this section records both runs.

### His main

- `git fetch /Users/thomaseaton/Documents/GitHub/wcontainers main` gives ac696ea19; `git merge-base --is-ancestor
  FETCH_HEAD HEAD` exit 0: nothing to merge (MEASURED). The day's instruction-interface changes are in it; no
  graphics crate names those interfaces (READ).

### Commits

- Twelfth run: d6ddfef3a (the egl, opengl-es and mesa-compiler crates from origin/graphics-api-crates 2624f6088: the
  separate stencil calls of ac4e18eb7, the WebGL implementation of 44f2a1e9c, the owning contexts and the kept library
  of d932fd4e0, the bridge and its build in the direct crate of ca2efaa55 and a125704bb); 2778d32da (nir drops its
  copy of the bridge and its build: crates/nir/bridge/ removed, 5,909 lines out; nir's build compiles no C and hashes
  the direct crate's bridge folder into the converter's version, so cache keys still follow the bridge; a program
  links the bridge once, from the direct crate); c34db49e6 (the webgl fixes below; webgpu's 24-bit depth write and
  read the same way; webgl's eight extension values from gl.xml dropped for the OpenGL ES crate's constants; the suite
  gains `each_face_takes_its_own_stencil_operations`, so it holds 75 programs); 92cfc5a76 (the pages on the OpenGL ES crate's WebGL
  implementation, the browser page running the shared suite, the Chrome launcher on the Linux machines).
- Thirteenth run: 143d1953c (crates/mesa-compiler from origin/graphics-api-crates d6e535461, byte for byte: the trait
  typing each shader by its place in the callers' chains; egl and opengl-es were already equal to that tip, MEASURED
  by `git diff --stat HEAD origin/graphics-api-crates -- crates/egl crates/opengl-es`, empty); c057d4334 (nir on that
  chain); 93ad9bfa6 (webgpu's 24-bit depth copies, its unit test, the page's formatting). Cargo.lock unchanged (hash
  a13195fd6d21d7bc before and after every job, both machines).

### 1. The two webgl failures and webgpu's fill

- Edge rule (c34db49e6): the back end draws the suite's two triangles once at creation; where the upper-left clip
  origin gives the bottom-left rule (llvmpipe through st/mesa, eleventh run), it draws with the lower-left origin and y
  negated, keeping zero-to-one depth.
- 24-bit depth (c34db49e6): written as the nearest float by integers only (`bits(v 2^-24) + 1`, zero kept), which no
  compiler regroups; read by inverting the device's own conversion, which a probe at creation finds (the nearest float,
  as Direct3D gives, or k times the rounded reciprocal, as llvmpipe and lavapipe give). webgpu's fill and read do the
  same.
- New this run (93ad9bfa6): webgpu copied 24-bit depth into 24-bit depth by writing the float it sampled, which
  lavapipe stores as the next value in the upper part of each binade (MEASURED: `group_textures_copy_into_part_of_depth_exactly`,
  texels stored k + 1, e.g. 13,123,517 read back 13,123,518; reproduced exactly by d24model.py). The copy now finds the
  stored value as a read does and writes its nearest float. And `depth_and_stencil_parts_copy_and_read_back_exactly`
  expected `round(d (2^24 - 1))` of the sampled float, the nearest-float model: on lavapipe the read gave exactly the
  words written (texel 6: 7,158,282 = 6 x 0x123457) and the test's expectation was one high in 12 of 32 texels; the
  test now expects the words written. On a GPU host the copy quantises a float-stored `depth24plus` to 24-bit steps,
  as Direct3D's D24 does (INFERRED; no GPU host in this run).
- MEASURED at the pushed 93ad9bfa6 (Mesa's EGL and lavapipe from the pinned Mesa, llvmpipe LLVM 21.1.8):

| | x86-64 | ARM64 |
|---|---|---|
| gpu-webgl on Mesa's EGL, whole package | 92 passed, 0 failed (lib 17, shared suite 75 of 75) | the same (shared suite 75 of 75) |
| opengl-es-direct | 17 passed | 17 passed |
| gpu-webgpu on lavapipe | 157 passed, 3 failed, 4 ignored (was 155, 5, 4 at 92cfc5a76) | 157 passed, 3 failed, 4 ignored (the same three) |
| shaders | 158 passed, 5 ignored | 158 passed, 5 ignored |
| recording, gpu, trace | 349 passed | 349 passed |

  At the tip 07e3baae7 (after 93ad9bfa6 only fill.rs's comments and literals changed): x86-64 webgpu on lavapipe
  157 passed, 3 failed, 4 ignored, shaders 158 passed, checks as above, clippy and fmt exit 0; ARM64 the same (webgpu 157, 3, 4; shaders 158; checks, clippy and fmt exit 0).
  The three webgpu failures, none ours, as recorded before: lavapipe's BC7 decoder (1.19e-3 off ours), its 16-bit
  floats held at 32-bit precision in registers (`programs_compute_in_16_bit_floats`, ninth run), and the window read
  only Windows and macOS have. The shared suite on webgpu over lavapipe: 74 of 75 (the 16-bit one).

### 2. nir on the typed chain; its remaining 56 lines

- The API track's d6e535461 replaced the per-step methods on one shader type by six types, one a place in the
  callers' chains: `SpirvShader` (read), `SpirvCommon` (its common form: Zink's writer or flattened), `Received` (a
  GLSL stage from st/mesa), `Prepared` (the driver's steps at creation, done inside the bridge), `Made` (pass-through
  and point-square programs), `Variant` (a draw's steps, done inside the bridge, then flattened).
- nir follows it (c057d4334): `SpirvProgram<M>`, `CommonProgram<M>`, `GlslStage<M>` with `Received<M>`, `Prepared<M>`
  (the creation facts as fields: key, streamed outputs and strides, sample reads and mask, target fetch, formatless
  images, integer-sampled units, named layer, pass-through programs, generic end, geometry vertices, control points,
  points made), `Made<M>`, `Variant<M>` (its key and reflection) and `Squares<M>`; `DrawSettings` is the variant's
  draw state. `direct::route` and `direct::module` take the flat form, so route B no longer names the compiler and
  `route_patches` is gone (`Variant::flatten(points_in)`). Every number the chain gives is checked: the variant
  result (`enum wc_variant_result`) and square kind (`enum wc_squares_kind`) join the binding result and kinds, each
  refused by name.
- What changed for the tests: GLSL programs now go through the driver's creation steps before their variant (as the
  driver does); an integer cube map array that is also gathered is refused by name (the bridge refuses the variant);
  a new test keeps the cube-to-2D-array load covered without the gather; the hostile compiler gains three refusals
  (variant result, square kind, squares made with no program). The corpus's candidate A no longer takes GLSL
  programs: the chain gives a draw's variant no Zink writer, so they report "not run" with that reason
  (NEEDED-FROM-API-CRATES.md, thirteenth run, item 4).
- MEASURED at 93ad9bfa6:

| | x86-64 | ARM64 |
|---|---|---|
| check, Mesa on, `forbid`: mesa-compiler, -direct, -conformance; nir `--lib` | exit 0 | exit 0 |
| check `--all-targets`, Mesa on, `forbid`: nir | exit 101, 43 unsafe errors, all in the corpus tests' llvmpipe.rs and lavapipe.rs | the same |
| check without Mesa: nir, opengl, mesa-compiler-direct | exit 0 | exit 0 |
| nir `--lib --test route --test hostile_compiler`, `forbid` | 39 passed (was 35) | 39 passed |
| nir whole package, old table in the scratch copy | 52 passed, 2 ignored (was 48) | 52 passed, 2 ignored |
| mesa-compiler-direct's own tests | 5 passed | 5 passed |
| clippy `-D warnings` (nir, mesa-compiler, -direct; lib, route, hostile_compiler; and gpu-webgl, -webgpu, -conformance, -trace all targets) | exit 0 | exit 0 |
| `cargo fmt --check` (nir, gpu-webgl, -webgpu, -conformance, -trace) | exit 0 | exit 0 |

- opengl with Mesa on still does not compile (it was never under `forbid`): besides its own 1,497 unsafe errors, it
  names the removed `Nir`, `from_raw`, `compiler_options` and `route_patches` (x86-64 1,506 errors, ARM64 1,505; 1,504 and 1,503 before). Its
  creation and draw steps are now the chain's `received_prepare` and `prepared_variant`/`made_variant`; it moves with
  the Gallium trait (AC8).
- nir's 56 lines, READ: tests/corpus/llvmpipe.rs 39 (the GLSL references on llvmpipe: EGL with a desktop OpenGL 4.5
  context and glow, because the references compile desktop GLSL 430 and 450 that an OpenGL ES context refuses) and
  tests/corpus/lavapipe.rs 17 (the SPIR-V references on lavapipe through ash). They go behind a desktop OpenGL with
  EGL API crate (A6) and a Vulkan API crate (A7); the OpenGL ES crate cannot take llvmpipe.rs. Neither crate exists on
  any origin branch (MEASURED: `git ls-tree` of every remote branch; `crates/opengl` there is our Gallium driver). They
  wait on the API track writing those two crates.

### 3. The OpenGL ES items

- Taken in d6ddfef3a and used in c34db49e6 (READ): the separate stencil calls (webgl sets front and back faces
  apart; the suite's new `each_face_takes_its_own_stencil_operations` checks it, passing on webgl over Mesa and on the recorder), the WebGL
  implementation (the pages run on `Gl<WebGl>`), the owning contexts and the kept library (native `Gl<O>` takes an
  owning context; EGL stays loaded once loaded from a folder). webgl's platform constants for extension values are
  gone (platform.rs keeps only WebGL extension names).

### 4. The page harness

- The form under the workspace rules: no wasm test macros; an example (`crates/gpu/implementation/webgl/examples/
  browser.rs`, `cfg(target_arch = "wasm32")`) exporting the suite's programs through `#[wasm_bindgen]`, built for
  wasm32 with the workspace lints (`forbid`), bound by wasm-bindgen-cli 0.2.130 and driven in headless Chromium
  (nixpkgs) by `browser/suite.mjs` through playwright-core 1.55.0. Tools are installed on the machine only, under the
  job's tools folder; nothing is installed on the Mac.
- MEASURED at 93ad9bfa6, x86-64: wasm32 check of the libraries and the three pages exit 0, clippy of the page exit 0;
  Chrome 155.0.8059.39: 74 passed, 0 not run, 1 failed of the 75. ARM64: the same: Chrome 155.0.8059.39, 74 passed, 0 not run, 1 failed (the same test).
- The failure: `occlusion_queries_answer_whether_samples_passed` reads [false, false, false]. WebGL gives query
  results only after control returns to the browser; the suite runs in one task, and `wait_read` has no way to give
  the task loop a turn, so the back end loses the device rather than spin. It waits on the API track: a wait between
  the browser's tasks in the OpenGL ES crate's WebGL implementation or a host-imports crate (NEEDED-FROM-API-CRATES.md,
  A1 item 3(a)). The OpenGL ES crate's own conformance suite cannot run on the page: it is written over EGL
  (`<E: Egl, G: OnEgl<E>>`); an EGL-free form is asked of the API track (thirteenth run, item 2).

### Linter

- Linter da55b9d7, no model key, x86-64, at 92cfc5a76 and 93ad9bfa6 (tables r13/lint-92cfc5a76 and
  at-93ad9bfa6-x86/out; lint_table.py): 84,897 to 84,977. By crate: nir 940 to 922 (name_unanswered 38 to 25,
  summary_not_one_sentence 48 to 40, magic_literal 102 to 98; summary_unanswered 17 to 28 and
  function_summary_not_third_person 241 to 248 for the new items, which wait on the model's answers); gpu 16,400 to
  16,411, all in webgpu's fill.rs from 93ad9bfa6 (four summaries, a long comment, six literals), fixed in
  ade36e509 and 07e3baae7: at 07e3baae7 the total is 84,968 and gpu 16,402 (name_unanswered and summary_unanswered
  one more each, which wait on the model's answers); mesa-compiler 689 to 782 (the API track's
  crate, byte for byte; public_outside_interface 9 to 29, function_summary_not_third_person 27 to 52, magic_literal
  177 to 208); compiler_view_missing 5 to 0 (direct3d-11, direct3d-12, nir, shader-converters), a compile gap of the
  before copy.

### Milestones

- Reached, by the bar the order set: (1) the shared suite passes 75 of 75 (the 74 and the twelfth run's two-sided stencil program) on
  webgl over Mesa on x86-64 and ARM64, and webgpu's fill and copies write and read 24-bit depth exactly on lavapipe;
  (2) nir follows the typed chain with its library under `forbid`, its own copy of the bridge gone, the 56 corpus
  lines named with what they wait on; (3) the OpenGL ES items taken and the platform constants gone; (4) the page
  harness runs the suite in headless Chrome, 74 of 75.
- Next: the browser's wait between tasks, A6, A7 and the EGL-free suite on the API track; opengl and the GLES lists
  (GI8 part B's bar) on AC8; GI4 and the window question on the owner; GI6's removal on question 1.
- Not done: the hostile-guest suite (none exists; the thread-test design review is still owed to the owner).

## The fourteenth run (2026-11-27): the Mesa compiler without candidate A and with shaders typed by stage, webgl's browser wait, the unsafe lines' needs, the Gallium plan read against opengl

Logs in the scratch folder graphics-implementations/r14/ (at-<commit>-arm.log and -x86.log are the measurements at
pushed commits; dev-*.log the work; base-1873c5569/ the corpus before the change; at-17faff388-x86/ the linter and
page outputs). Jobs: r14/tools/r14-job.sh (STEPS) and r14/tools/r14-corpus.sh; the lists r14/tools/unsafe_lines.py,
classify_lines.py, gallium_review.py. Every x86 job passed `--jobs 12`.

### His main

- `git fetch /Users/thomaseaton/Documents/GitHub/wcontainers main` gives ac696ea19; `git merge-base --is-ancestor
  FETCH_HEAD HEAD` exit 0: nothing to merge (MEASURED). The day's instruction-interface changes are in it; no
  graphics crate names those interfaces (READ). No owner interface file changed: the run's commits touch no
  `crates/*/interface.rs` but the API track's crates/mesa-compiler/interface.rs, taken byte for byte (`git ls-tree
  FETCH_HEAD crates/mesa-compiler crates/opengl-es`: empty, so they are not his files).

### Commits (all pushed; tip below)

- 1bd5577bc: crates/mesa-compiler and crates/opengl-es from origin/graphics-api-crates ce6ec529a byte for byte
  (d2f7afc6c's geometry and tessellation stages in `glsl_to_nir`, then ce6ec529a: `spirv_common_to_spirv` removed and
  the received and prepared shaders typed by stage); nir follows: `Stage` has the six stages, `mesa::Staged` holds
  the compiler's type for each, `Prepared::variant` no longer takes a stage (the set follows the program's own),
  `points_as_squares` refuses a stage other than vertex or tessellation evaluation and `geometry_points_as_squares`
  one other than geometry, by name; candidate A removed (below). New tests in tests/route.rs: a geometry program
  from GLSL through route B and the stage helper, one writing a point size drawn as squares naming its layer, a
  tessellation pair through `hull` and `domain`, and the stage refusals.
- 374bb31a8: the two crates at 0e473154c (the glue makes stage-typed shaders by a function; fuzzing and probe as
  programs).
- 70b478872: nir's new summaries say what each function does; the refusals and the patch size are named constants
  (the linter's findings on this run's own lines).
- 17faff388: the two crates at 3d6d06865 (the OpenGL ES suite's EGL-free forms, run in Chrome on WebGL, and the
  WebGL implementation giving the browser turns while a query's result or a fence is not yet there); webgl reads a
  query's results through that wait: in the browser `wait_read` asks each query's QUERY_RESULT once (which waits)
  and loses the device by name only where the host gave no turn (no JSPI); the pages drop the importmap of the old
  `wcontainers-device` host import and its device.js, which no Rust code imported any more. gpu-webgl declares no
  host import (READ: no `extern` block, no `wasm_bindgen(module` in the crate). Cargo.lock: one line, the WebGL
  implementation's new dev-dependency on the OpenGL ES conformance crate (hash a13195fd6d21d7bc to
  ee279c2c1aa4481c, the same on both machines).
- The status commit after these: this section and a one-line comment in webgl (the linter's summary_not_one_line on
  `NO_TURN`), which changes no code.

### Measured at the pushed 17faff388 (x86-64 job gi-r14 20261127-081012, ARM64 20261127-081005; both alike unless named)

| | x86-64 | ARM64 |
|---|---|---|
| check `--all-targets`, Mesa on, `forbid`: mesa-compiler, -direct, -conformance, opengl-es, -direct, -conformance, egl, -direct, gpu, -conformance, -recording, -trace, -webgl, -webgpu, shaders | exit 0 each | exit 0 each |
| the same: nir | exit 101, 43 unsafe errors, all in the corpus tests' llvmpipe.rs and lavapipe.rs (A6, A7) | the same |
| the same: opengl (never under `forbid`; AC8) | exit 101, 1,506 errors (1,497 unsafe; the rest the removed `Nir`, `compiler_options`, `route_patches`) | 1,505 (1,496) |
| nir `--lib`, Mesa on, `forbid` | exit 0 | exit 0 |
| check without Mesa: nir, opengl, mesa-compiler-direct | exit 0 | exit 0 |
| wasm32: the libraries, webgl's `browser` and `draw-cost`, trace's `replay`; clippy of the page | exit 0 each | exit 0 each |
| nir `--lib --test route --test hostile_compiler`, `forbid` | 42 passed (39 at the last run) | 42 passed |
| nir whole package, old table in the scratch copy | 55 passed, 2 ignored (52 before) | the same |
| mesa-compiler-direct's own tests | 5 passed | 5 passed |
| gpu-webgl on Mesa's EGL (lib 17, shared suite 75) | 92 passed | 92 passed |
| opengl-es-direct | 18 passed | 18 passed |
| gpu-webgpu on lavapipe | 157 passed, 3 failed, 4 ignored (the three known: BC7 decoder, 16-bit floats, the window read) | the same |
| shaders | 158 passed, 5 ignored | the same |
| recording, gpu, trace | 349 passed | 349 passed |
| clippy `-D warnings` (gpu-webgl, -webgpu, -conformance, -trace all targets; nir, mesa-compiler, -direct) | exit 0 | exit 0 |
| `cargo fmt --check` (nir, gpu-webgl, -webgpu, -conformance, -trace) | exit 0 | exit 0 |
| **the shared suite on webgl in headless Chrome 155.0.8059.39 (SwiftShader)** | **75 passed, 0 not run, 0 failed** (74 at the last run) | **75 passed, 0 not run, 0 failed** |
| the API track's OpenGL ES suite page, EGL-free forms, same Chrome | 12 passed, 0 failed; "query_results_wait without JSPI" fails as that page means it to (no turn: 0 samples) | the same |
| its query measurement, 200 queries read as soon as ended | each passed 200; 1.769 ms a draw in a query, 0.182 ms a plain draw read back; 106.45 turns a query | each passed 200; 1.711 ms, 0.289 ms; 55.73 turns a query |

- The bar the order set (75 of 75 in headless Chrome, both machines): held. `occlusion_queries_answer_whether_
  samples_passed` and `the_occlusion_counter_counts_every_sample_that_passes`: ok on both (r14/at-17faff388-arm/
  browser-suite.txt).
- INFERRED from the measurement: a query read as soon as it ended costs about 1.5 ms more than a plain read back in
  Chrome on SwiftShader, the browser's turns the wait takes; a front that reads queries a frame later pays none.

### What went with candidate A (MEASURED: the corpus before and after, x86-64, the same seeded sample)

`r14-corpus.sh`: the pinned Mesa, `crates/nir/corpus/fetch`, then `cargo test --release -p wcontainers-nir --test
corpus` with WC_NIR_SHADERS=2000 (seed 0x5eed, 2,000 of 17,648 items), 12 at once, nir's old lints table in the
scratch copy only (A6 and A7).

| | before, 1873c5569 (both routes) | after, 17faff388 (route B only) |
|---|---|---|
| shaders; reached no route | 2,000; 670 | 2,000; 670 |
| candidate A (zink-spirv-naga) | 1,313 of 1,328 converted, 83 match the reference, 0 differ, 1,230 not compared (every GLSL program: "candidate A takes only programs read from SPIR-V") | not run |
| route B (nir-naga) | 1,306 of 1,328 converted, 1,287 match, 19 differ, 0 not compared | the same: 1,306, 1,287, 19, 0; the route B outcome of every one of the 2,000 shaders identical (the two result files compared shader by shader) |
| shaders A matched and B did not | 0 | |
| wall time of the run (12 children) | 732 s | 367 s |
| shaders B matched and A failed | 8 | |
| the 83 both match: median, mean conversion | A 357.8 us, 423.9 us; B 334.7 us, 365.0 us | |

So the coverage that went: candidate A's own conversion of SPIR-V programs (its 83 compared matches are all matched
by route B as well) and the time comparison between the two routes; the corpus's `WC_NIR_DUMP` of Zink's SPIR-V;
two route tests' cross-check of bindings between the routes. No program route B converts or matches is lost, and
no product code called candidate A (opengl uses only route B).

### The unsafe policy, the four crates: every line and what it waits on (READ)

Written in full to NEEDED-FROM-API-CRATES.md, "Fourteenth run" (every one of the 107 lines with the calls in its
block). Summary: no API crate for any of these outside APIs is on origin/graphics-api-crates at 3d6d06865 (its
crates/ holds egl, opengl-es and mesa-compiler; the Direct3D 11, DXGI, d3dcommon and COM crates are generator output
in job folders, not under crates/; there is no Direct3D 12, Win32-windowing, AppKit or ScreenCaptureKit crate, and
the owner's `win32` trait has no window calls). So nothing moved this run and the count stayed at 517; each line
waits as follows.

| crate | lines | outside API | waits on |
|---|---|---|---|
| gpu-webgpu tests/direct3d.rs | 18 | Direct3D 11 | D1: the generated Direct3D 11 crate in crates/ with its calling glue (GetData's S_FALSE, CreateQuery, Map as a copy, initial data) |
| gpu-webgpu tests/direct3d.rs:612 | 1 | d3dcompiler_47 (D3DCompile) | D2: a crate for the HLSL compiler, or DXBC bytes made once on the desktop (this track; needs the desktop) |
| shaders tests | 52 | Direct3D 11 | D1 |
| shaders tests | 19 | Direct3D 12 | D3: a Direct3D 12 crate (none exists) |
| test-window win32 (marked) | 4 | Win32 windows and GDI | W1: a windowing crate or the owner's `Win32` trait growing window calls; and the window question |
| test-window appkit (marked) | 8 | AppKit, ScreenCaptureKit | K1: AppKit and ScreenCaptureKit crates; and the window question |
| shader-converters linked (marked) | 5 | our C boundary over dxbc-spirv and dxil-spirv | Q1 (owner's question 1) |

The Direct3D tests are `cfg(windows)` and the Windows desktop is not used in this run, so none of them was run here;
shaders and gpu-webgpu build under `forbid` on Linux with all targets (table above).

### opengl prepared for AC8: the Gallium plan, pointer by pointer (READ)

The API track's plan (tools/api-crate-generator/src/gallium.rs and inputs/gallium/in-scope.txt, unchanged from
d2f7afc6c to 3d6d06865) read against crates/opengl as it is at 17faff388: of 98 pointers, 74 fit as planned; 24 need
a change in the plan or a condition kept. Every pointer's row and the nine disagreements (G1 TGSI programs, G2 four
pointers that are Mesa's own functions and two transfer-vtbl entries the plan lacks, G3 counted objects the driver
keeps past the call, G4 the 25 Mesa helpers and their nested calls into our context, G5 fields the driver fills, G6
a failed begin_query, G7 flush_frontbuffer's drawable read on WGL, G8 absent objects, G9 bytes read through
user_buffer and index.user) are in NEEDED-FROM-API-CRATES.md, "Fourteenth run", each with the lines of our code that
show it. No unsafe was written; opengl's 354 lines are unchanged and move with the Gallium trait (AC8).

### Linter (da55b9d7, x86-64, no model key)

At 1bd5577bc and 17faff388 against 07e3baae7 (r13): 84,968 to 85,111 to 85,330 (r13/tools/lint_table.py). Ours:
nir 922 to 931 to 925 (the new items' summaries, then fixed in 70b478872: function_summary_not_third_person 252 to
244; summary_unanswered 28 to 38 waits on the model's answers); gpu 16,402 to 16,403 (webgl's `NO_TURN` summary on
two lines, made one line in the status commit). The API track's crates, byte for byte: mesa-compiler 782 to 955,
opengl-es 2,042 to 2,225 (their new suite forms and glue). direct3d-11 2,131 to 2,133: constant_defined_twice, its
stage constants now equal the Mesa compiler suite's `GEOMETRY`/`STAGES` (crates the fronts cannot name).

### Milestones

- Reached, by the bars the order set: (1) the API track's Mesa compiler taken at each tip as it landed (d2f7afc6c,
  ce6ec529a, 0e473154c, 3d6d06865), nir on the stage-typed trait, candidate A removed with its coverage stated;
  (3) the browser occlusion test: 75 of 75 in headless Chrome on both machines through the API track's WebGL wait,
  no host import in gpu-webgl; (2) and (4): every one of the four crates' 107 lines and every Gallium pointer
  written with what it waits on. The count did not go down: 517 (no API crate exists for these APIs).
- Next: D1 (the Direct3D 11 crate under crates/) moves 70 lines, D3 19, D2 1 (or DXBC bytes from the desktop), W1/K1
  12 with the window question, Q1 5 on the owner; opengl's 354 and the GLES lists (GI8 part B's bar) on AC8 with
  the G1 to G9 answers; nir's 56 on A6 and A7; GI4 and the window question on the owner.
- Not done: the hostile-guest suite (none exists; the thread-test design review is still owed to the owner).

## The fifteenth run (2026-11-27): the exact 24-bit depth checks, opengl onto the Gallium trait

Logs in the scratch folder graphics-implementations/r15/ (at-<commit>-<machine>.log: measurements at pushed commits;
tools/r15-job.sh with STEPS, its `mutate` step applying each plant alone in the job's copy and its `opengl` step;
tools/collisions.py). Every x86 job passed `--jobs 12`. Claims at a commit were run from a clean worktree of that pushed
commit (its submodules filled from the local copies at the same commits).

### His main

- `git fetch /Users/thomaseaton/Documents/GitHub/wcontainers main` gives ac696ea19, already in the branch
  (`merge-base --is-ancestor` exit 0): nothing to merge. No owner interface file changed by this run's commits.

### Commits (all pushed)

- 2cc5a8bd5: the shared suite reads 24-bit depth back bit for bit where a back end reports `DEPTH24_UNORM`
  (`a_copy_within_one_depth_or_stencil_subresource_moves_the_region` and
  `depth_copies_through_buffers_keep_their_pitches_and_values`); one step of 2^-24 is still accepted where depth is
  stored as float. The property is the interface's: format.rs:72 (24-bit depth "stored as 24-bit unsigned normalised
  where DEPTH24_UNORM"), resource.rs:374 (a read back or buffer copy moves depth "in four bytes (32-bit float, or
  24-bit unorm in the low bits of a word)") and interface.rs:350 to 352 (buffer bytes into 24-bit depth "are 24-bit
  unorm in the low bits of a 32-bit word"). No interface file changed.
- 8e954bd88: that test names every word that came back otherwise. This commit also brought crates/gallium from
  origin/graphics-api-crates f3af6417f byte for byte (staged before it; its message does not say so).
- b5c186282: the copy within one depth subresource writes, for 24-bit depth, words a nearest-word read or copy gets
  one off (`DEPTH24_COPIED`: 0x7fffff, 0xc00000 and others) instead of eighths, and names every texel that came back
  otherwise. f2152bc7a: rustfmt's layout of one assertion.
- e2d978f32, dddbc6ca0, 441ef6514: opengl onto the Gallium trait (below).

### (1) The weak test, measured (both machines alike unless named)

| at | test | x86-64 | ARM64 |
|---|---|---|---|
| de60c7c76 (before) | webgpu plant "unorm24 read rounded" against the shared suite on lavapipe | survives: 74 passed, 1 failed (16-bit floats, known) | (x86 only) |
| 2cc5a8bd5 | webgl on Mesa (17 + shared 75) | 91 passed, 1 failed | the same |
| 2cc5a8bd5 | webgpu on lavapipe | 156 passed, 4 failed, 4 ignored (the three known and the depth word test) | the same |
| 2cc5a8bd5 | shared suite in headless Chrome 155 (SwiftShader) | 75 passed, 0 failed | the same |
| 2cc5a8bd5 | shaders; recording, gpu, trace | 158 (5 ignored); 349 | the same |

The new failure on the unplanted code is one word: `Depth24Plus words in the buffer: ["layer 0 row 2 column 1:
0xffffff, not 0xfffffe"]`, on webgl over llvmpipe and webgpu over lavapipe, both machines. Cause (INFERRED, computed
by tools/collisions.py over all 2^24 words with the product the back ends' comment gives for these devices,
f32(c) * f32(2^-24 (1 + 2^-23))): exactly one pair of neighbouring stored words samples to one float, 0xfffffe and
0xffffff (both 1.0). Both back ends read 24-bit depth by sampling it (no API of theirs copies it out), so no read can
tell those two apart on these devices: the back ends do not meet the interface's read-back-as-written for that one
word there. SwiftShader samples by the nearest float and passes. This is a property of the devices' sampling, not of
the test; the test keeps the word and names it (the suite's doc says so), so on Mesa it fails on that word alone. For
the owner (not changed here): either a listed loss in the interface for 24-bit depth read by sampling on such
devices, or a back end route that reads depth without sampling.

The plants, each applied alone (`mutate`), at b5c186282 on both machines, every result alike:

| plant | a_copy_within_one_depth... | depth_copies_through_buffers... (words wrong) | verdict |
|---|---|---|---|
| none (webgl), none (webgpu) | passes | fails: 0xfffffe only | baseline |
| webgl depth.rs: plain rounding instead of unorm24 | **fails** (texels 0 to 3) | fails: 0x7fffff, 0xfffffe, 0xc00000 | killed |
| webgl: depth24_reciprocal forced to 0 | **fails** | fails: the same three | killed |
| webgl convert.rs: plain rounding in the copy program's 24-bit read | passes | fails: 0xfffffe only | survives |
| webgpu fill.rs: unorm24 returns the plain rounding (shared suite) | **fails** | fails: the same three | killed |
| the same, webgpu's whole package | also its own unit_tests::copies (2 tests) | | killed |

So two of the three plants the check found now fail a test that passes without them (and, at 8e954bd88 before the
copy test changed, they already failed the word test with two more words than the baseline, MEASURED on x86-64). The
convert.rs plant survives every test on both machines (READ, why): webgl copies a same-format depth region by
`blit_same` (implementation.rs:5885) and within one subresource through a buffer (`copy_within`, :5879 and :1758); a
24-bit depth texture has no colour partner the interface lets it copy to (the recorder's `bits_group`,
recording/texel.rs:225), so convert.rs:140's 24-bit source arm is reached by no call of the suite on Mesa; and in
Chrome, which samples by the nearest float, plain rounding is already exact, so the plant changes no value there either
(INFERRED). No device available here can tell it apart; reported, not changed (the order: fix the test, not the code).

The webgpu side had the same hole: at de60c7c76 the rounded webgpu read passed the whole shared suite on lavapipe
(74 of 75, the one failure the known 16-bit floats); its own unit tests (unit_tests::copies) caught it. Now the shared
suite catches it too.

### (2) opengl onto the Gallium trait, compile-only

Done so far, each moved off the bindings (not duplicated): the driver implements `Gallium` (`Driver<B>`) and
`GalliumContext` (`DriverContext<B>`) in safe Rust under `forbid` (crates/opengl/src/driver.rs); the blend, depth and
stencil, rasterizer, sampler and vertex element states (states.rs, kinds as `Arc`s whose blocks go back to the back end
when the last holder drops them); their binds and deletes; blend colour, stencil reference, sample mask, scissor,
viewport, patch vertices, clip (ignored, as before), polygon stipple; the reset status (guest.rs: the guest-call
machinery keyed by context, used by the old code too); barriers; the screen's names, format support, context creation
and slow-path report; resources and their buffer and texture maps, unmaps, flushes and subdata (resources.rs, the
trait's `Resource` and `Mapping` kinds). Gallium's values come from the bindings' constants alone (build.rs writes
pipe_values.rs: `pub const` lines and C number types, 0 `unsafe`; src/pipe.rs). Kinds not yet moved are an uninhabited
`Unmoved`; a call that would make one is refused by name. The trait was taken at each tip: f3af6417f, then b06f8f476
(origin 33eb398e1: counted kinds as `&Arc`, `begin_query -> Result`, client bytes carried, Mesa's own pointers gone),
with crates/mesa-compiler at the same tip.

| at (pushed) | errors, `cargo check --all-targets -p wcontainers-opengl`, Mesa on, x86-64 / ARM64 | of them unsafe | opengl lines naming `unsafe` (count-unsafe.sh) |
|---|---|---|---|
| de60c7c76 (start) | 1,506 / 1,505 | 1,497 / 1,496 | 354 |
| e2d978f32 (states, setters, screen calls) | 1,458 / 1,457 | 1,449 / 1,448 | 306 |
| dddbc6ca0 (trait at b06f8f476) | 1,456 (dev check, x86) | 1,449 | 306 |
| 441ef6514 (resources and maps) | 1,423 / 1,422 | 1,414 / 1,413 | 271 |

Of the 1,423 at 441ef6514, 1,144 are in the bindings bindgen writes (OUT_DIR/gallium.rs, used by the modules not yet
moved), the rest in those modules (state.rs 58, draw.rs 48, view.rs 35, context.rs 31, query.rs 25, stream.rs 19,
blit.rs 18, resource.rs 16, screen.rs 13, indices.rs 8, compute.rs 4, present.rs 2); none in driver.rs, states.rs,
resources.rs, guest.rs, pipe.rs, format.rs, packed.rs. Without Mesa opengl checks (exit 0); `wcontainers-gallium`
checks (exit 0). At 441ef6514 also: nir `--lib --test route --test hostile_compiler` 42 passed and
mesa-compiler-direct 5 passed on both machines (the Mesa compiler's glue changed with the tip); Cargo.lock 85577b9eeb628013
on both machines before and after (the gallium package and opengl's two new edges). Clippy cannot run on opengl with
Mesa while the unmoved modules fail; `cargo fmt --check` of opengl exits 0. crates/gallium as the API track wrote it
does not pass `cargo fmt --check` (generated; not changed here).

What the trait cannot express yet, written at once to NEEDED-FROM-API-CRATES.md, "Fifteenth run": **G10 (new)**: the
generator dropped `pipe_sampler_state.min_lod` (p_state.h:487 declares `float min_lod, max_lod;`; interface.rs
`SamplerState` has `max_lod` only), so every sampler is refused by name (states.rs `min_lod`); **G5**: no capabilities
(the screen cannot report `prefer_real_buffer_in_constbuf0` or anything else); **the values**: the trait names no
PIPE_* constant; **G4**: no format description and no `u_default_texture_subdata` (multisampled subdata refused).

G9 measured on our side (READ, the pinned Mesa source): today the driver reports neither `prefer_real_buffer_in_constbuf0`
nor `user_vertex_buffers` (fill_caps sets neither, `u_init_pipe_screen_caps` neither), and Mesa 26.3.1 has no
capability for user indices at all; so st/mesa passes constant buffer 0 as `user_buffer` (st_atom_constbuf.c:124 and
:182) and client indices as `index.user` (main/draw.c:1662 to 1674, 2043 to 2077), and uploads client vertex arrays
itself (st_atom_array.cpp:431 to 506). The API track's trace (MEASURED there) agrees, and the trait at b06f8f476
carries both as bytes.

Next for the port, in order: the framebuffer and clears (context.rs), sampler views (view.rs), shaders and their
variants (the rest of state.rs, on the stage-typed received programs), queries (query.rs), stream output (stream.rs),
then draw.rs, blit.rs (G4's blitter), present.rs (G7); the screen's caps on G5.

Linter (da55b9d7, x86-64, no model key; at 441ef6514 with this page's draft; r15/lint/lint.err against
r14/at-17faff388-x86/lint.err): total 85,330 to 85,662. Ours: opengl 1,329 to 1,464 (the moved code's text rules:
magic_literal 337 to 381, function_summary_not_third_person 249 to 270, summary_not_one_line 255 to 277,
summary_unanswered 18 to 35 waiting on the model's answers, stray_source 19 to 24 for the new files, which the crate's
old layout raises for every file; constant_defined_twice 0 to 2, both fixed in the closing commit: `COLOR_CHANNELS`
now derived from the trait's `BlendColor`, build.rs's `STATEMENT_END` renamed `VALUE_END`); gpu 16,403 to 16,412 (the
suite's new words and messages: magic_literal +5, the rest one each). Brought in byte for byte: gallium 0 to 233,
mesa-compiler 955 to 910. The text findings of the moved code are left for when the port is whole, as the brief orders
the text rules after the moves.

### (3) Direct3D

origin/graphics-api-crates-direct3d a830d8964 brought the Direct3D 11, DXGI, d3dcommon and COM API crates (trait
`Direct3D11` with `create_device`, interface.rs:100; the calling glue's `SystemDirect3D11`, direct/call.rs:30539). D1's
70 lines did not move this run: they are `cfg(windows)` and the rented machines' toolchain has no Windows target
(MEASURED: `ls $(rustc --print sysroot)/lib/rustlib/` on the x86-64 machine lists wasm32-unknown-unknown, wasm32v1-none,
x86_64-unknown-linux-gnu, -musl and x86_64-unknown-none), so no compile of the moved code could be made; and the
crates arrive with that track's move of the fronts (51637d1c4, 118 files, 273,638 lines against this branch: paths
not this track's), which is the orchestrator's merge. Written to NEEDED, "D1 against ... a830d8964".

### Milestones

- Reached: (1) the exact check in the suite, as a test of what the interface states; two of three plants now fail a
  test that passes without them, on both machines; the third is reached by no call on these devices (above). (2) opengl
  implements the Gallium trait at its newest tip, compile-only, states, setters, screen calls and resources moved: errors
  1,506 to 1,423 (x86-64), unsafe lines 354 to 271. (4) the fresh-clone note heads this page.
- Not reached: the depth word test passing on Mesa (one word, a device limit, for the owner); D1 (a Windows target or
  the desktop, and the orchestrator's merge of the fronts' move); the rest of the port (G5, G10, the values, G4).
- Waiting on the owner, unchanged: GI4 and the window question.

## The sixteenth run (2026-11-27): every argument told apart, dead depth code gone, the depth word decided by comparison, the Direct3D merge, opengl's framebuffer, clears and caps

Logs in the scratch folder graphics-implementations/r16/ (at-<commit>-<machine>.log at pushed commits, plants-*,
repeat-*, merge-check-x86.log; tools/r16-job.sh with STEPS, its `nirmut` step one plant per argument of nir's steps,
`mutate` the depth plants, `depthcost` the measurement tool tools/depth_cost.rs.txt copied into the job's copy only).
Every x86 job passed `--jobs 12`. His main (FETCH_HEAD ac696ea19) was already in the branch: nothing to merge. No owner
interface file changed by this run's commits (the interface.rs files the merges brought are the API crates').

### Commits (all pushed; tip 025bbc980 before this page)

- 5f84882b8, 46d3a9b58: nir's tests tell apart two values of every argument of the route's steps (tests/arguments.rs,
  14 tests; the four programs both files draw shared in tests/support/programs.rs).
- 082bfc000: dead depth code removed and the depth word decided by comparison (below); the shared suite's
  `every_24_bit_depth_word_copies_out_as_written`. 901d99f67: the browser host runs it. 025bbc980: webgl decides a
  region off the origin through integer colour blits instead of a depth blit.
- f7dc236fa, c681baecb: origin/graphics-api-crates-direct3d merged by normal merges (ffa1fb064, then f710cf5b2 with
  the tested length rules), the fronts' move to implementation/translated followed (below).
- 911ec2938: crates/gallium and crates/mesa-compiler at origin/graphics-api-crates ff4b6fa2d; opengl on that trait,
  its framebuffer, clears and caps moved (below).

### (1) Weak tests: every argument of nir's steps (MEASURED, x86-64; nir 56 tests on both machines)

The three plants of the check, before (0f60a2f97, plants-at-0f60a2f97-x86.log): names of the geometry and evaluation
stages swapped, 42 of 42 pass; `geometry_points_as_squares` ignoring `block`, 42 pass; `named_layer_location`
returning `at + 1`, 42 pass. The sweep then planted every argument of every function of src/mesa.rs this track
changed since 6a001c3ed (and the fields the helpers forward: the transform's four, the settings' seven, a swizzle's
two, a nearest sampler's six, a reflected binding's five, a GLSL name's four), 52 plants: at 0f60a2f97, 33 survived
(listed in plants-at-0f60a2f97-x86.log). At 911ec2938 (at-911ec2938-x86.log, `nirmut`): **52 of 52 fail a test**
that passes without them (`NMUT none exit=0 56 passed`). The tests check values where the step's result shows them
(each stage's own uniform name; the squares' block among the uniform bindings' registers; the layer named at
`at + 1`; count 3 and stride 4; the fetched texture's register 3 against 5) and otherwise that the result differs
for two values (the flattened program, or the variant's key for `key_transform`). Two arguments, the target fetch's
unit and kind, could not be reached at 0f60a2f97 (the Mesa compiler's GLSL context reported no framebuffer fetch);
ff4b6fa2d reports EXT_shader_framebuffer_fetch_non_coherent and both are now told apart. Not covered by a running
test: opengl's new code (driver.rs, states.rs, resources.rs, framebuffer.rs, caps.rs), which does not build with
Mesa while the unmoved modules fail; webgl's and webgpu's changed depth functions are planted in (3).

### (2) Dead code, removed (READ, and MEASURED that nothing changed)

- webgl convert.rs: the copy program's 24-bit depth source arm; `program` now refuses a 24-bit depth source (no copy
  the interface allows draws from it), and the copy programs lost their `reciprocal24` uniform.
- webgl depth.rs and webgpu fill.rs: the `e + 1` branch of `unorm24` (the check's scan of all 2^24 words under both
  conversions never needed it).
- Same results after on both machines: webgl, webgpu on lavapipe, shaders, recording as in (3).

### (3) The depth word: decided by comparison (MEASURED, both machines unless named)

Built in both back ends: the start probe's conversion (product with the rounded reciprocal on llvmpipe and lavapipe,
nearest float elsewhere) is scanned over all 2^24 words once a process, each converted as the device does and read
back as the sampling read does; the words read as another (on Mesa exactly one, 0xfffffe, read as 0xffffff) are
decided after the sampling read by one draw each with the depth test EQUAL against the source texture as the depth
attachment, at the float nearest word / (2^24 - 1) (which the device stores as that word), writing the word where the
texture holds it. Where the probe finds the nearest-float conversion (Chrome) the list is empty and no pass is drawn
(no code runs past `is_empty()`). webgpu draws the read into a colour texture of the level's size at the region's
place, then the pass with the level as a read-only depth attachment, then copies the region out; 24-bit depth
textures with COPY_SRC get RENDER_ATTACHMENT on such devices. webgl draws the pass into the read's own texture, or for
a region off the origin into a colour texture reaching the region's place, copied there and back by integer colour
blits.

| at | x86-64 | ARM64 |
|---|---|---|
| webgl on Mesa (17 own + shared 76), 082bfc000 / 911ec2938 / 025bbc980 | 93 passed, 0 failed (was 91 + 1 failed: the word) | the same |
| webgl shared suite six times in a row, 025bbc980 (repeat-*) | 6 x 76 passed | 6 x 76 passed |
| webgpu on lavapipe | 158 passed, 3 failed (the known three: BC decoder, 16-bit floats, window read), 4 ignored | the same |
| shared suite in headless Chrome 155 (SwiftShader), 911ec2938, 025bbc980 | 76 passed, 0 failed | the same |
| `every_24_bit_depth_word_copies_out_as_written` (all 2^24 words, four 2048-square layers) | passes on webgl/llvmpipe, webgpu/lavapipe, recording, Chrome | the same |

Plants, each applied alone (`mutate`, at 082bfc000 and 911ec2938 on x86-64, every one failing the word test and the
full scan or, for the region plants, the word test): no pass; no collision found; the pass's word one off; its depth
one word off (both back ends); the off-origin region placed at the origin (webgl). The webgpu "scissor at the origin"
plant did not apply (its text changed with rustfmt).

A measurement trap found and fixed in the tool: the `mutate` step restored each planted file with its old mtime, so
a later build in the same folder kept the last plant's binary; one webgl run at 911ec2938 (x86-64) and the first
repeats at 025bbc980 failed only on the word test for that reason (the same test as the last plant, deterministic).
The step now touches the restored file; the repeats from fresh builds pass 6 of 6 on both machines.

Extra cost per readback (MEASURED, release build, read of a region off the origin of a Depth24Plus texture against
the same read of a Depth32Float one, both drawn into a colour texture; 40 reads each, tools/depth_cost.rs.txt,
repeat-* logs at 025bbc980):

| side of the texture | webgl/llvmpipe x86-64 | ARM64 | webgpu/lavapipe x86-64 | ARM64 |
|---|---|---|---|---|
| 64 (62 x 62 read) | 64.5 us (135.5 against 71.0) | 56.1 us | 81.6 us (231.9 against 138.6) | 76.1 us |
| 512 (510 x 510 read) | 582 us (3,637 against 2,874) | 677 us | 395 us (1,128 against 734) | 479 us |

The difference includes the 24-bit read's own decoding besides the pass. Zero where the probe finds no collision
(Chrome): INFERRED from the code (the list is empty there, MEASURED indirectly: the shared suite, the word test and
the full scan pass in Chrome on both machines); no timing was taken in the browser.

### (4) GI8 part B: opengl on the newest Gallium trait (compile-only)

Taken: ff4b6fa2d's trait (typed values, `end_query` handing back the active query, `SamplerState.min_lod`, the
screen's capabilities). Moved this run: the framebuffer and its surfaces as counted handles with the pass tracker's
targets, and the three clears (framebuffer.rs, with the twin a target in another format draws into); the screen's
caps (caps.rs, from the old screen.rs, on the trait's `Caps`, `ShaderCaps`, `ComputeCaps`); every moved call on the
typed values; samplers take `min_lod` (G10 closed). The old clears and framebuffer setter are gone from context.rs;
the old screen.rs keeps its caps code and its tests until the trait's caps have a constructor a test can fill
(NEEDED, sixteenth run), and context.rs keeps the framebuffer helpers the unmoved draw.rs uses.

| at (pushed) | errors, `cargo check --all-targets -p wcontainers-opengl`, Mesa on, x86-64 / ARM64 | of them unsafe | opengl lines naming `unsafe` |
|---|---|---|---|
| 0f60a2f97 (start) | 1,423 / 1,422 | 1,414 / 1,413 | 271 |
| 911ec2938 | 1,411 / 1,410 | 1,404 / 1,403 | 261 |

None of the errors is in driver.rs, states.rs, resources.rs, framebuffer.rs, caps.rs, guest.rs, pipe.rs, format.rs or
packed.rs. Without Mesa opengl checks (exit 0); wcontainers-gallium checks (exit 0); nir and the Mesa compiler's
direct crate pass with the new tip (56 and 6, both machines). Next, in order: sampler views (view.rs), shaders on the
received programs typed by stage, queries, stream output, draw, blit, present.

### (5) D1: the merge done, the 70 lines not moved

The Direct3D branch merged by normal merges (103 conflicts, MEASURED by `git merge-tree`): the answer and register
files placed at the new paths; the API crates' manifests taken; this branch's front contents (graphics-layout's) kept
with the move's renames (`wcontainers_direct3d_11` to `_translated`, the same for 12, the infrastructure's tests on
its translated crate) and paths made three folders deeper; graphics-layout's test-only record.rs at
implementation/translated/tests/support; the translated manifests given this branch's extra dependencies
(zerocopy, bcdec_rs, naga, blake3) and webgpu's path; gallium and the Mesa compiler kept at the API tip;
frames.rs names the translated crates as the front. MEASURED at 911ec2938 on both machines (merge-check in the
claim runs): `cargo check --all-targets` exit 0 for the Direct3D 11, 12 and DXGI API crates and translated fronts,
directx, gpu, conformance, recording, webgpu, webgl, shaders, graphics-test, -forward, gallium, mesa-compiler; the
translated Direct3D 11 front, DXGI front and recording tests 319 passed, 0 failed; Cargo.lock 0f50904f49f90483 on
both machines, unchanged by `cargo metadata`. Not done: moving gpu-webgpu's 19 lines and shaders' 71 onto the
committed traits, and the Windows type-check (written in NEEDED with what it needs).

### Linter (da55b9d7, x86-64, no model key, at 911ec2938; r16/lint911 against r15/lint)

Total 85,662 to 112,176, the rise from the merged API crates. Ours: gpu 5,167 to 5,191; webgl 6,703 to 6,759; webgpu
2,839 to 2,894; nir 925 to 947; opengl 1,464 to 1,610 (the moved code's text rules, and constant_defined_twice for the
caps constants left in the old screen.rs until its tests move); the rest unchanged. New structural findings:
constant_defined_twice for `UNORM24_MAX`/`UNORM24_BITS` and `GONE` between webgl and webgpu (two back ends, no shared
crate but the interface, which this run may not change); nir's four shared programs fixed by the shared file.

### Milestones

- Reached: (1) every argument of nir's steps told apart, 52 of 52 plants failing a test; (2) the dead code removed;
  (3) the depth word read exactly by comparison on llvmpipe and lavapipe, both machines, the full 2^24 scan a test on
  every back end, the cost measured; the Direct3D merge with the fronts' move (D1's first half).
- Next: GI8 part B's sampler views and on (waits on nothing); D1's 70 lines onto the Direct3D 11 and DXGI traits
  with the Windows type-check (waits on nothing but the work); GI4 and the window question wait on the owner.

## The seventeenth run (2026-11-27): tests that state the right value, a mutation tool, sampler views and program stages on the Gallium trait

Logs: scratch graphics-implementations/r17 (job script r17/tools/r17-job.sh, never committed). The x86-64 machine
went away mid-run (MEASURED: `x86-run: the x86-64 machine ... cannot be reached` at about 16:00), so every claim
below is from ARM64 runs at pushed commits, except where x86-64 is named.

### Commits (all pushed; tip ae59195bc before this page)

2573a2888 (nir stand-in test), 6a5383aef (shared constants, unused usage), daae3bf0a (merge Direct3D 31013a964),
ae8899d25 (merge API crates d2cd0e0c4), 05fdc939a and acbfc7b99 (suite and unit tests), 4bee9d28c (sampler views),
114a09c1c (rustfmt), 6aa7a1c80 (nir `Received::new`), 32740c0f8 (program stages), ae59195bc (webgl handle test,
checked subtraction).

### (1) mesa.rs: every value it forwards stated exactly

`crates/nir/tests/forwarded.rs` (21 tests): a stand-in Mesa compiler records every call with its arguments and
answers values the test chose; each test states the one right record and result from the step's documentation and
the bridge's enumerations (no `assert_ne`). MEASURED at 32740c0f8, ARM64: nir `--lib --test route --test
hostile_compiler --test arguments --test forwarded` 77 passed. The check's 12 field plants, its 4 `assert_ne`
survivors and 34 more (one per remaining forwarded field: StreamedOutput's six, streams_elsewhere, strides, every
flag and bit set, generic_end, the GLSL name's seven fields, every reflected binding field, every position-transform,
draw-setting, swizzle and sampler field, the three keys): 50 plants, 50 fail a test (exit 101), the unplanted run
passes. cargo-mutants does not mutate struct-literal fields, so these plants are the coverage for them.

### (2) Mutation tool (cargo-mutants 27.1.0, installed on the machines only, not in the lock)

Each run copies the tree three times (`-j 3`, cargo `-j 4`), its test command the package's suite.

| file | scope | mutants | caught | survived | not viable | not covered (why) |
|---|---|---|---|---|---|---|
| crates/nir/src/mesa.rs | whole file | 84 | 23 | 0 | 61 | struct fields: by the 50 plants above |
| crates/gpu/implementation/webgl/{implementation,convert,depth}.rs | lines changed since 0f60a2f97 | 83 | 70 (9 by timeout) | 2 | 11 | the rest of the files (1,447 listed whole): unchanged code, time |
| crates/gpu/implementation/webgpu/{fill,implementation}.rs | lines changed since 0f60a2f97 | 51 | 46 | 1 | 4 | the rest (628 listed whole): unchanged code, time |

Survivors, each shown (MEASURED at ae59195bc and 32740c0f8, ARM64; x86-64 equal for webgpu at 05fdc939a):
- webgpu fill.rs `RENDER_ATTACHMENT | COPY_SRC` to `^`: equivalent (two distinct flag bits: `|` and `^` are equal).
- webgl depth.rs `colliding`'s cache test `==` to `!=`: equivalent (the mutant scans again and returns the same list).
- webgl `own_equal_draw_into`'s depth-range reset: reached, but llvmpipe clamps `gl_FragDepth` to 0..1, not to the
  depth range, so no run here tells it apart (the suite test a_24_bit_depth_copy_after_a_narrow_depth_range... passes
  with and without it). It matters where written depth is clamped to the viewport (ANGLE on Direct3D 11).

Not run through the tool: crates/gpu/conformance/suite.rs (the tests themselves); crates/opengl (the crate does
not build under the workspace's `forbid` until its old files move, so no mutant compiles); the constant renames in
webgpu draw.rs, memory.rs, blocks.rs, packed.rs, vertex.rs, probe.rs and webgl convert.rs (the same value from
crates/gpu); format_methods.rs and resource_methods.rs (two constants and a string, no code). C or generated code:
none changed by this track this run, so no plant list was needed.

Fixed by the tool's survivors: tests of a 24-bit level and a texel off its origin, depth32float's floats at the
24-bit words, an index of 0xffff without restart, a depth copy after a narrow depth range (suite, every back end);
a never-made surface refused by configure and present, the comparison pass made once a format (webgpu unit tests);
a destroyed query set refused by write_timestamp with `GpuError::GONE` (webgl tests/handles.rs). Removed as reached
by nothing: the 0 guard of both depth scans' `e - 1` (webgpu: word 0 alone reads as 0; webgl: a checked subtraction),
webgl's usage on its own single-sampled texture (read nowhere).

### (3) The FIX items

- webgpu implementation.rs:1502-1512 (render attachment for colliding Depth24 copies): removed (6a5383aef); a texture
  without RENDER or COPY_DST holds only zero, and fill.rs reads it the plain way when it is not an attachment.
- `UNORM24_BITS`, `UNORM24_MAX` are `Format`'s constants (crates/gpu/format_methods.rs), `GONE` is `GpuError::GONE`
  (crates/gpu/resource_methods.rs); interface.rs untouched. MEASURED: the linter's constant_defined_twice for them in
  our crates is gone (one left, in crates/direct3d-12/implementation/translated/tests/answers.rs, not ours).

### (4) D1: stopped at the system library's constructor

Merged 31013a964 (daae3bf0a, no conflict). The only way to a value implementing `Direct3D11` over the real d3d11.dll is
`SystemDirect3D11::new(Library)`, an `unsafe fn` (direct/call.rs:30794); DXGI and Direct3D 12 the same. Our tests
cannot call it without `unsafe`. Asked as code in NEEDED-FROM-API-CRATES.md (seventeenth run): a safe
`SystemDirect3D11::system()` in each direct crate. MEASURED, the Windows type-check (the Direct3D track's status 0.6
toolchain, copied as .gi-wintool, not committed): `cargo check --target x86_64-pc-windows-gnu --all-targets` for
gpu-webgpu and shaders stops in graphics-test's build script ("the Windows SDK is not installed", build.rs:86): its
HLSL is compiled by fxc and dxc, which Linux lacks. Shaders' tests also need the Direct3D 12 GPU address and
descriptor lines (the Direct3D track's next items 1 and 2). Count moved: 0 (19 and 71 stay).

### (5) GI8 part B (compile-only, both machines' builds of the trait)

Sampler views (crates/opengl/src/views.rs: created from the resource and typed template, twins, texel buffers,
layers, integer cube faces, given back on drop; set per stage with trailing slots emptied) and program stages
(src/shaders.rs: each `create_*_state` takes the stage's received program, prepared once through
`Received::new` and `prepare`; bound per stage, dropped with the last holder). MEASURED at ae59195bc, ARM64: opengl
check errors 1,410 (1,403 unsafe lint errors in the old files and the bindings), the same as before: the new files add
none. Queries, stream output, draw, blit and present not moved.

### Claim run at ae59195bc (ARM64, r17/claim-at-ae59195bc-arm.log)

check `--all-targets` exit 0: gpu, conformance, recording, trace, webgl, webgpu, shaders, egl, opengl-es and the
mesa compiler crates; nir 47 errors (the corpus, glsl_buffers, glsl_reference and narrow targets' unsafe, D7, as
before), opengl as above; no-Mesa nir and opengl 0. Tests: nir 77 passed; webgl 98 passed; opengl-es direct 18;
webgpu on lavapipe 164 passed, 3 failed (BC decoder, 16-bit floats, the window read: as before), 4 ignored; shaders
158 passed, 5 ignored; recording 359 passed. Clippy 0, rustfmt 0. Linter (da55b9d7): 119,776 in all (the merged API
crates); ours: gpu 1,367, conformance 3,989, recording 1,026, trace 129, webgl 6,756, webgpu 2,896, nir 992, opengl
3,931, shaders 4,715, shader-converters 254, test-window 47. Cargo.lock 832f07622182af5f, unchanged by the run.

### Milestones

- Reached: FIX (1) to (3) as above, with three survivors explained; GI8 part B's sampler views and program stages.
- Not reached: D1 (the system constructor, the Windows SDK, the Direct3D 12 lines); the comparison pass limited to
  colliding reads (item 6, not started).
- Next: GI8 part B's queries (end_query handing back the active query), then stream output, draw, blit, present;
  waits on nothing. D1 waits on the API track's `system()` constructors.

## The eighteenth run (2026-11-27): the depth-range reset removed, every 24-bit word run through both conversions, committed plant lists, fill.rs covered whole

Commits fe4be8bd4..38e92d0c9 on the owner's main merged at 0a860e7f2 (FETCH_HEAD 1f24bddad). Logs in
pyro-parked/wcontainers-scratch/graphics-implementations/r18. All MEASURED on the x86-64 machine unless marked.

- Depth-range reset before webgl's comparison pass (the check's survivor at implementation.rs:2402): REMOVED.
  The browser suite (Chromium 155, ANGLE on SwiftShader) passes 80 of 80 with the reset planted away and also
  with the whole comparison pass planted away, so that device never runs the pass. READ/INFERRED: the pass runs
  only where stored words are sampled by the product (llvmpipe), which clamps `gl_FragDepth` to 0..1; a
  device sampling the nearest float (Direct3D's rule, so ANGLE over Direct3D 11) has no colliding word.
- The browser host was missing the four suite tests the seventeenth run added; it now lists them and the new
  16-bit test (browser suite 81 passed, 0 failed).
- The two WGSL survivors: webgpu unit test unorm24_read.rs runs `unorm24_functions` and `NEAREST_OF_UNORM24`
  for all 2^24 words under both conversions in two compute dispatches (a read in the same invocation let Mesa
  regroup the products) and states each right word: the sampled float, the word read back (0xfffffe reads as
  0xffffff only under the product), the nearest float. The same for webgl's GLSL in depth.rs's tests.
- Found by the plants: rounding, truncating and taking the ceiling of d (2^24 - 1) give the same word for every
  sampled depth, so `round` and the `min` cap are gone from both `unorm24`s, and the `e > 0u` guard too (0 - 1
  wraps to a word whose float is above 1). webgl's 16-bit read had no test that told rounding from truncating:
  new suite test every_16_bit_depth_word_copies_out_as_written (passes on recording, webgl, webgpu, browser).
- Committed plant lists: crates/gpu/implementation/webgpu/plants.txt (41) and webgl/plants.txt (35), run by
  tools/plants/run-plants.py (the API track's runner, same blob). At the last full run (wip5) every plant
  but the equivalent whole-part ones was caught, each by named tests; those two are dropped and said in the
  lists' headers.
- fill.rs whole file under cargo-mutants 27.1.0: 169 mutants at 0a860e7f2 (98 caught, 50 missed); after the
  new tests (unit_tests/fills.rs: a packed target's rounding at its level and layer, four samples, the present
  and resolve draws, a converted format at level 1 layer 1, depth and stencil by draws across layers, each
  fill program made once and counted, clears by draws, which formats are made bindable; r32sint into depth)
  159 mutants: 136 caught, 4 missed, 19 unviable, 0 caught only by the timing test. The 4 were removed or
  covered after: the two layer counts a 2D or 3D view already implies, the dimension that then matters, and
  the clear pipeline's count (now in the counting test). The sign mask in `depth_of_float_bits` and the `|` of
  two distinct flags were removed (`union`).

Claim at the final code (x86-64): check exits 0 for every listed package but nir (47, D7) and opengl (1413,
1404 unsafe: one more than before, from the owner's merge, INFERRED); webgl 101 passed; opengl-es direct 18;
webgpu on lavapipe 176 passed, the 3 known failures, 4 ignored; shaders 158 passed, 5 ignored; recording 361.
fmt 0 diffs (wip5). The x86-64 machine was replaced twice during the run; the final plants, mutants, clippy and
linter runs were lost with it and are owed.

## The nineteenth run (2026-11-28): the owed measures at e5912688d, every shader program of webgpu and webgl planted, opengl's queries on the Gallium trait

Owner's main b9cab24fe merged (f55d7a712; the lock kept one entry a package, b7147bc85; the suite's `Drifting`
takes the volatile bytes trait's `read_at` and `write_at`, d62e2312e). From this run on nothing but source is in
the repository: the plant lists and their runner left it in one commit (72b2c1977) and live in scratch
graphics-implementations/evidence/r19 (with the generator that writes the shader lists, the job script and the
logs). All MEASURED on the x86-64 machine unless marked.

- Owed at e5912688d: plant lists webgpu 41 of 41 and webgl 35 of 35 caught; cargo-mutants 27.1.0 over the whole of
  webgpu fill.rs (ARM64) 157 mutants, 138 caught, 0 missed, 19 unviable; clippy `-D warnings` over the gpu crates
  failed with the check's three findings (fixed in b4f3e20d1, clippy 0 since); rustfmt 0; linter 119,926 in all.
- The shader text, planted whole: a generator (scratch) writes one plant per operator, constant, swizzle and chosen
  built-in of every WGSL and GLSL program of webgpu fill.rs and packed.rs (clear, stencil, present, resolve, cover,
  depth programs, reads, comparison pass, packing, rounding) and webgl depth.rs and convert.rs (reads, comparison
  pass, cube direction, probes, copies), each plant the exact line around it; the runner first runs the test command
  unplanted and counts a plant whose shader fails to compile as not built. A constant whose larger value is the same
  program (a covering triangle made larger, a colour of one or more stored as one) is planted downward, and a clip
  depth of 0 to 2 (1 is still inside), each said in the generator.
- What the survivors of the rounds below showed, and what was done:
  - Reached code with no test that told it apart, now tested with the right value: a resolve of samples that differ
    and differ by place; a frame of texels that all differ presented by a draw; infinities and the NaNs next to them
    copied into depth32float from r32float, r32uint, r32sint and a buffer; a 3D packed target rounded at slice 1 (which
    also found the rounding drew through a 2D view of a 3D texture, now a 3D view); every cube face of two levels read
    and copied texel for texel; every sRGB byte copied into its linear twin and back; half floats and R11G11B10 of
    every kind drawn into float targets and read back as bits; every half-float word and 2,048 R11G11B10 words
    written and read back; copies within typeless groups of every value (signed into unsigned, unorm into sint, snorm
    sources, every 16-bit depth word into r16uint and r16unorm); every converted format's buffer copies against the
    host's widening and packing at an off-origin region; three-channel twins copied word for word; bgr5a1unorm's
    rounding; the 16-bit depth read run on every word under both conversions (unit_tests/unorm16_read.rs).
  - Code nothing could tell apart, removed: the three zero channels every one-channel program wrote (webgpu's reads,
    comparison pass and packing; webgl's reads and comparison pass); the resolve's `<` (a load past the last sample
    may give any sample), now `!=`; the cube divisor's `.x` (a cube face is square), now the whole size; the 24-bit
    write's zero guard (word 0 plus one bit is a denormal, stored as 0); a 16-bit cap no sampled depth reaches; the
    cube reads' level of detail (the draw leaves one level); the 24-bit and bias probes' own copy of the covering
        triangle (they take the full-screen one); the comments inside the copy program's GLSL; webgpu's packing
    `round` (a held 8-bit value k sampled as the nearest float to k / 255 or as k times the nearest to
    1 / 255, times 255, is never below k: every k checked on the processor) and its repeat loop (two copies
    fill 8 bits for 4 to 8, one bit is all eight: every code checked equal to the loop and to the host's
    `widen`); the 16-bit widening's red, green and blue defaults (every such format sets them).
  - A generator defect, fixed: a plant's text was made unique by a count of non-overlapping matches, so three
    plants on repeated lines landed on the line above theirs; uniqueness now counts overlapping matches.
- Rounds (each list run whole on the tree named; a plant whose shader does not compile is not counted caught):

| list | tree | plants | caught | survived | not built |
|---|---|---|---|---|---|
| webgl | 72b2c1977 + wip3 | 295 | 168 | 127 | 0 |
| webgpu | 72b2c1977 + wip3 (stopped after 213 of 314) | 213 | 181 | 29 | 3 |
| webgl | 93a2d93f9 + wip6 | 285 | 252 | 33 | 0 |
| webgpu | 93a2d93f9 + wip6 | 314 | 294 | 19 | 1 |
| webgl | 4edcadfc8 | 268 | 247 | 21 | 0 |
| webgl | 6d41feb83 + wip9 (= 67124d106's shader text) | 267 | 252 | 15 | 0 |
| webgpu | 4edcadfc8 + wip8 (= 6d41feb83's shader text) | 313 | 310 | 3 | 0 |
| webgpu, those 3 and the one plant whose line rustfmt moved | 850265f7e | 4 | 4 | 0 | 0 |

- webgpu: every plant of its 313 caught, each by named tests (MEASURED on the trees in the table; the tip only
  adds tests since, so INFERRED caught there too).
- What still survives, all on webgl, each reached by no draw on this host (MEASURED: they survive every
  run; READ: the conditions in implementation.rs), so the part is not reached yet: the stencil fetch's `.r`
  (depth.rs fragment, 1 plant; taken only with WEBGL_stencil_texturing, implementation.rs:2130 to 2140); the
  edge-rule probe (EDGE_PROBE, 9; drawn only with EXT_clip_control, implementation.rs:808); the decode from a
  signed normalised source (convert.rs, 4; Mesa reads such textures by readPixels as stored, so no copy draws
  from one); the encode into a half float (convert.rs `unhalf`, 1; only a multisampled half-float copy draws
  into one, implementation.rs:1447). Next: the browser suite (Chromium, ANGLE) runs these 15 plants with the
  suite tests that reach them, and a multisampled half-float copy test.
- GI8 part B, queries (93a2d93f9, compile-only like the earlier parts): crates/opengl/src/queries.rs puts
  occlusion predicates (the pass tracker's interface queries, paused and resumed for st/mesa's own draws),
  exact sample counts (the occlusion counter) and times elapsed on the trait's `Query` and `ActiveQuery`
  (one state, the begun query handed back by `end_query`), timestamps on `EndOnlyQuery`, `get_timestamp`, and
  the render condition (clears skipped while it holds, waiting for the answer). A refused begin or end hands
  back a second handle on the same query. MEASURED, x86-64 with Mesa: opengl's check 1,413 errors (1,404 the
  unsafe lint in the old files), as at e5912688d; none in queries.rs or driver.rs. Not yet moved: counts of
  primitives streamed and made (they need the draw), stream output, draw, blit, present.
- D1: the Direct3D branch now has the safe constructors (READ, origin/graphics-api-crates-direct3d 63badaa79:
  `system()` in each direct crate's serve.rs); moving webgpu's 19 and shaders' 71 lines onto them is next, with
  the Windows SDK question of graphics-test/build.rs still open.

Claim at 6d41feb83 (x86-64, evidence/r19/logs/claim-at-6d41feb83-x86.log): check `--all-targets` exit 0 for the
fifteen listed packages; nir 47 errors (D7, as before), opengl 1,413 (as before); no-Mesa nir, opengl and the Mesa
compiler's direct crate 0. Tests: webgl 106 passed; opengl-es direct 18; recording 371; webgpu on lavapipe 192
passed, the 3 known failures, 4 ignored (67124d106 + wip); shaders 158 passed, 5 ignored; clippy 0; rustfmt 0. Linter
(the track's build): 90,959 in all; ours 20,705 (gpu 1,254, conformance 4,080, recording 854, trace 109, webgl
6,295, webgpu 2,550, nir 584, opengl 1,189, shaders 3,564, shader-converters 192, test-window 34), from 23,949 at
e5912688d (INFERRED: the owner's merged reviewable-answers.toml); queries.rs adds only text rules and the
`stray_source` every moved opengl file has. Cargo.lock 686dbd1e2d382be0, 9fe5bd53a137b664 after `cargo metadata`
(the owner's verus packages; not committed).

## The twentieth run (2026-11-28): packed.rs measured to 0 missed, every shader program planted, the edge probe gone, opengl's stream output and bound state on the Gallium trait

Owner's main b9cab24fe already merged (FETCH_HEAD = b9cab24fe, an ancestor of the tip). Nothing but source is in the
repository: the plant lists, their generator and runners, the job script, logs and verdicts are in scratch
graphics-implementations/evidence/r20 (r19's are in evidence/r19). The x86-64 machine could not be reached all run
(`x86-run: ... cannot be reached`), so every measure below is ARM64.

- (1) packed.rs, the check's 26 survivors. Each was code no test told apart, now tested with the right value or
  rewritten so that no mutant of it is the same program (921b864e7): a pass and a resolve (in a pass and by
  `resolve`) on each drawn converted format leave `b5g6r5unorm` and `bgr5a1unorm` rounded to their bits (0.4 as
  0b01100011 / 0b01100101 and 99, 99, 99, 0) and `a8unorm`, `bgrx8unorm` as cleared; a copy past level 1's width,
  level 0's width, its height and its layers is refused before any raw-block texture is made (no `FormatConverted`
  use, the device lost with an error); copies of no rows and of no layers each way make nothing; a row as wide as the
  device's widest texture is copied in runs, word for word, through `r16uint`; `raw_run` is a function of the format
  and the widest texture, stated for each raw texel size at four widths; the run loop is `step_by` (no `<` to mutate,
  no timeout); the widening is the formula of `REPEAT_WGSL`, its two parts added (they share no bit), stated for every
  code of 1, 4, 5 and 6 bits bit by bit; `raw_blocks` names the two usages it needs (`create_texture` adds both copies
  to every integer texture); the run functions' width test, reached by nothing (a run is never empty), is gone; the
  three-channel program bitcasts `u32` too; a strip's odd triangle is counted per run, not by `run - n`'s parity.
  MEASURED, cargo-mutants 27.1.0 over fill.rs and packed.rs at c13882174, `CARGO_INCREMENTAL=0`, the check's test set:
  406 mutants, 374 caught, 0 missed, 0 timeouts, 32 unviable (fill.rs 140 / 0 / 0 / 19, packed.rs 234 / 0 / 0 / 13;
  every unviable one a type error, e.g. `Default` of a wgpu type). A first run with incremental builds gave 285
  unviable from link failures in its parallel copies (undefined generic instances), so it was measured again.
- (2) The 15 webgl plants the last run left (stencil fetch, edge probe, snorm decode, half-float encode), in Chromium
  155 on ARM64 and natively on Mesa:
  - stencil fetch `.r`: caught (a_copy_within_one_depth_or_stencil_subresource_moves_the_region,
    depth_copies_through_buffers_keep_their_pitches_and_values).
  - half-float encode `.x`: caught natively and in Chrome by the new suite test
    a_multisampled_half_float_copy_keeps_each_channel (a four-sample `rgba16float` copy resolved, every channel's half
    word stated; c13882174).
  - edge probe (9): MEASURED that Mesa has EXT_clip_control (so the probe runs) and that the whole native suite
    passed with the probe answering either way (its plants make it answer both); Chrome has the extension too. Nothing
    told it apart, so the probe and the upper-left route are gone: programs negate y under the lower-left origin on
    every host, EXT_clip_control setting the clip depth only.
  - snorm decode (4): reached only by a copy on the GPU from a drawn `rgba8snorm` texture, which needs
    EXT_render_snorm. Chrome lacks it (MEASURED: signed_normalised_texels_drawn_then_copied "not run: Rgba8Snorm does
    not render here"); the native check runner was Windows-only, so tests/checks_on_mesa.rs now runs the two snorm
    checks on Mesa, failing where their route ran nothing.
- The check's findMSB plant (`~v` as `-v`): caught in Chrome by bit_operations_equal_their_definition, whose seeded
  values now hold negatives (every fourth complemented; the hash of 13 is -1).
- Every other shader program planted (the check's blocking item 2): webgpu edge.rs, vertex.rs, memory.rs's query sum
  and probe.rs (233 plants on lavapipe: 185 caught, 48 survived, 0 not built), and webgl shader.rs's rewrites and
  polyfills (372: natively 15 caught; in Chrome, each item with the checks that draw through it, 247 caught; 110
  survived; 0 not built). What the survivors showed, and what was done:
  - Comments inside WGSL (13 plants): removed. `half`'s mantissa mask (a wider mask adds the exponent's own lowest bit
    again): now `extractBits`. A conversion invocation past the last element, and an edge invocation past the last
    word, repeat the last one instead of a guard whose mutants only write past the binding. The operation loop ends at
    `!=`. The byte loop's limit is `min(4u, o.w)` (k is 0 whenever o.w is under 4).
  - Reached but untested, now tested: the `Bytes` operation (an attribute copied as it is) with two seeded floats after
    each converted attribute, read back as bits; the second row of workgroups (a stream of 4,194,368 elements whose
    last 64 are drawn); the carried query sum run alone on chosen 64-bit counts (carry, replace at slot 0 exactly, two
    pairs into one place, a wrap); gathers of textures with a second level and samplers that allow it, gathers through
    a sampler whose levels start at 1, and depth-array (with and without an offset) and depth-cube gathers; bit
    operations on powers of two and on offset 0 with count 32; a sample mask of sample 1 alone on a one-sample target.
  - The same program, rewritten: the depth probe writes its one `r32float` channel and loads texel (0, 0) of its 1 by
    1 target; bitfieldInsert's `min(o, 31)` (its mask is 0 when o is 32) is gone; the opaque float helpers mix in their
    zero uniform with `|` (a `^` of zero and an `|` of zero are one program; an `&` is not).
  - Found, not fixed: seven of webgl's own checks fail unplanted in Chrome on ARM64 (bgra_surfaces_present,
    depth_and_stencil_read_back, float_targets_drawn_with_every_kind_of_value_read_back_its_bits,
    generate_mipmap_equals_the_draws, linear_values_interpolate_in_window_space, loads_count_levels_from_the_view,
    present_shows_the_frame); no browser run before this one ran the checks. sizes_from_uniforms' 12 plants cannot be
    caught while loads_count_levels_from_the_view fails.
- Rounds after those changes (the lists regenerated on the new text; a plant whose text and change were caught
  before is not run again), MEASURED, ARM64:
  - webgpu, 160 plants on lavapipe at 4cea90941: 156 caught, 4 survived (one of the caught, `i++` made `i += 2u` in
    the conversion's operation loop, never ends on an odd count: run alone at 53ba45db9 with a 900 s limit, caught by
    status 124, a device that hangs). The four: the
    conversion's and the edge program's `- 1u` clamps made `+ 1u` (an invocation past the end then writes past the
    binding, which lavapipe discards: no test here can see it), and `o.w` read as `o.x` in the byte loop's two bounds
    (the scene's floats start at their own size, 8 bytes in, so offset and size agree; a stream whose copied
    attribute starts at 0 tells them apart). Not reached yet.
  - webgl, 118 plants in Chrome at 53ba45db9: 12 caught (findMSB's smear on powers of two, bitfieldInsert, the
    single-sample mask, the uint opaque helper), 106 survived. Of these, 99 cannot be judged this round: the extended
    gathers check fails unplanted (its depth-array gather loses the device, "Fragment shader is not compiled": a
    fault the new test found, not fixed), and sizes_from_uniforms' check fails unplanted (above). The other 7: two
    on `_wc_ones` at n = 32 (INFERRED: this host's `1u << 32` is 0, so the guard is the same program here), one on the
    int opaque helper (no check reaches it), two on gathers_at_level_zero (behind the gathers check), two more of
    the same gather kind.
  - The snorm decode natively (tests/checks_on_mesa.rs at 53ba45db9's checks): 3 of 4 caught; `round` made `floor`
    survives, since Mesa reads each signed normalised value as the float nearest k / 127 and every such float times
    127 is k exactly (MEASURED on the host for 8 and 16 bits); a device reading k times the float nearest 1 / 127
    reads 9, 13, ..., 104 below k (8 of 255 values for 8 bits, 768 for 16), so the check now draws 9 and 104.
- GI8 part B (compile-only, adb7d56cc): stream output targets on the trait's `StreamOutputTarget` (crates/opengl/src/
  streams.rs: a buffer range and its filled-size word, bound with `APPEND` or an offset, the block of filled sizes),
  and the state the draw reads (src/bound.rs: each stage's uniform buffers, as a range or st/mesa's copied bytes,
  storage buffers with their writable bits, images, and the vertex buffers). MEASURED, ARM64 with Mesa: opengl's
  check 1,410 errors (1,403 the unsafe lint in the old files), none in streams.rs, bound.rs, driver.rs or lib.rs; the
  no-Mesa check and wcontainers-gallium exit 0. Left: draw_vbo, blit, flush, flush_frontbuffer, generate_mipmap,
  launch_grid, resource_copy_region; the counts of primitives need the draw.

Claim at 53ba45db9 (ARM64, evidence/r20/logs/claim-r20c-arm.log; the tree then, plus this page): check
`--all-targets` exit 0 for gpu, conformance, recording, trace, webgl, webgpu, egl, egl direct, opengl-es, its direct
and conformance crates, shaders and the three Mesa compiler crates; nir 47 errors and opengl 1,412 (the unsafe lint
in the old files, as before); no-Mesa nir, opengl and the Mesa compiler's direct crate 0; wasm32 libraries, the
browser, draw-cost and replay examples 0, wasm clippy 0. Tests: webgl 109 passed (the two Mesa checks among them);
opengl-es direct 18; webgpu on lavapipe 202 passed, the 3 known failures, 4 ignored; shaders 158 passed, 5 ignored;
recording 373. Clippy 0 (gpu crates and nir), rustfmt 0. Linter (the track's build): 91,134 in all; ours 20,880
(from 20,705: gpu 1,254, conformance 4,114, recording 854, trace 109, webgl 6,337, webgpu 2,619, nir 584, opengl
1,219, shaders 3,564, shader-converters 192, test-window 34), the new code's text rules, streams.rs's and bound.rs's
`stray_source` as every moved opengl file has, and two `unparsed` for checks_on_mesa.rs's `#[path]` modules, as
tests/suite.rs has. Cargo.lock 686dbd1e2d382be0, 9fe5bd53a137b664 after `cargo metadata` (as before, not committed).

The machine's disk filled during the run (other tracks' builds and this track's 17 job folders); every finished
folder of this track was deleted then and the work rerun.

### Milestones

- Reached: (1) packed.rs and fill.rs at 0 missed by cargo-mutants (406 mutants, 374 caught, 32 unviable type
  errors); the 15 webgl plants: 13 caught or their code removed (stencil fetch and half-float caught, the 9 of the
  edge probe removed with it, 3 of 4 snorm caught on Mesa), the snorm `round` not reached on any host measured;
  the check's findMSB plant caught; GI8 part B's stream output and bound state (compile-only).
- Not reached: every shader program planted with 0 survivors (webgpu 4 survivors; webgl 106, 99 of them behind two
  checks that fail unplanted in Chrome).
- Next, in order (none waits on another track): the depth-array gather's GLSL that does not compile in Chrome, then
  the gather and sizes plants again; a vertex stream whose copied attribute starts at 0, and the clamps; a check
  that reaches the int opaque helper; then GI8 part B's draw (draw_vbo), blit and present; D1 on the Direct3D
  track's `system()` constructors (the Windows SDK question still open).

## The twenty-first run (2026-11-29): webgl's checks green in Chrome with no plant, every shader program planted to 3 tie-only survivors, the check's plants caught

Owner's main 4406c0201 merged (caf388875). Nothing but source is in the repository: the plant lists, their
generator and runners, the job script, the raw WebGL probe, logs and verdicts are in scratch
graphics-implementations/evidence/r21. The branch holds no plant list or runner of this track's (`git ls-files`
finds only the API track's plant-khronos.py and the owner's plants.sh and mutants.sh). Everything ran on ARM64.

- (1) The suite with no plant. MEASURED in Chromium 155 (ANGLE on Vulkan on SwiftShader) at caf388875: 8 fail.
  Each was settled as follows (code where the test states the documented value, test where the specification
  shows it stated another):
  - `gathers_equal_their_footprints`: CODE. naga's GLSL writer gave a comparison gather of a depth 2D array (and
    cube) the two zero gradients of its `textureGrad` stand-in for level-0 shadow samples, which no gather takes
    ("no matching overloaded function found"); third_party/naga's writer now leaves gathers out of that stand-in
    (0876c69df), with a unit test (`comparison_gathers_of_arrays_and_cubes_take_no_gradients`).
  - `present_shows_the_frame`, `bgra_surfaces_present`: TEST HOST. The browser host handed the checks a canvas of
    300 by 150 (HTML's default) where the native host's window is 4 by 4; `host::window` now sizes the canvas 4 by
    4 (the OpenGL ES trait has no command for a drawing buffer's size, so the host sizes its window, as WebGPU's
    canvas also leaves to the page).
  - `depth_and_stencil_read_back`: TEST. It demanded the nearest 24-bit word; a cleared 0.25 may be either nearest
    word (OpenGL 4.6 and Vulkan's float-to-normalised conversion only recommend round to nearest), and depth stored
    as a float without `DEPTH24_UNORM` reads back within one step (format.rs; the shared suite's
    `depth_copies_through_buffers_keep_their_pitches_and_values`). It now takes either nearest word.
  - `loads_count_levels_from_the_view`: CODE. MEASURED with a raw WebGL page: on an immutable texture whose base
    level is raised and whose most level is above it, ANGLE on Vulkan loads (texelFetch) another level (base 1,
    lod 0 reads level 2), while sampling and a most level equal to the base read right. A probe at creation finds
    this; units read only by loads then keep base level 0 and their loads add the view's first level through a
    hidden uniform (`loads_from_uniforms`, `unit_levels`).
  - `float_targets_drawn_with_every_kind_of_value_read_back_its_bits` (shared suite): CODE. MEASURED: SwiftShader
    writes a NaN for an infinity drawn into 16-bit float and small float targets, and 0 for a NaN into small floats
    (uploads keep them). Probes at creation now take drawing, blending, resolving and multisampling from the
    formats whose draws lose them, as `FormatUse::RENDER` promises Direct3D's and Vulkan's conversions.
  - `linear_values_interpolate_in_window_space`: TEST. GL ES sets interpolation no precision; MEASURED,
    SwiftShader's own perspective-correct values are 2.1e-3 from the host's and the carried linear ones 1.5e-3.
    Linear values are now held to the device's own error (at least 1e-3), that error at most 1e-2 (a value with
    perspective is 0.24 off).
  - `generate_mipmap_equals_the_draws`: TEST. GL ES's automatic mipmap generation requires no filter; MEASURED,
    SwiftShader rounds a box average of 160.5 to 160 where the draws give 161 (8-bit at most 1 step, `r32float` at
    most 3.6e-7). Each component is now held to one step of the format (2^-20 for the floats in [0, 1) written).
  MEASURED at 3e6fd9ddb and again at ede461a44: Chrome 146 passed, 5 not run, 0 failed (the shared suite 87 of
  87); webgl natively on Mesa 114 passed (with loads, gathers, bits and sizes run there too); webgpu on lavapipe
  204 passed, 3 failed (the known three: BC decoder, 16-bit floats, window read), 4 ignored; clippy 0, rustfmt 0,
  wasm32 checks 0.
- (2) Every shader program planted. MEASURED:
  - webgpu edge, vertex, query-sum and probe programs, 205 plants at 3e6fd9ddb (unchanged since): 205 caught, 0
    survived, 0 did not build. The two clamps are gone: the edge and vertex programs run whole workgroups, as many
    to a dispatch as the device takes, then one workgroup per word or element (`with_group_of(1, ..)`), so every
    invocation has its own; a misaligned 300-byte copy (76 words) and a stream of 4,194,373 elements reach each
    dispatch kind; streams draw with the converted attribute first and second.
  - webgl shader.rs (9 functions), 369 plants at 354277d32: 352 caught, 17 survived, 0 did not build (two plants
    of `0xffffffffu` that overflowed are planted as `0xfffffffeu`). After new checks (a non-square integer array
    gathered with an offset, scrambled depths with a 2D offset and a 5 by 4 array, cube directions 2.5 long, sizes
    of 2D arrays and 3D textures at levels), the 17 and the 8 rows whose verdict line was lost were run again at
    ede461a44: 22 caught, 3 survived. Rows 369: caught 366, survived 3, never run 0.
  - The 3 survivors are the cube face choice at exact ties (`>=` to `>` in `_wc_face`): GL leaves the face of a
    direction whose largest components tie to the implementation (INFERRED from the OpenGL specification's cube
    map selection), and either face's footprint is a gather the device could give, so no test can state one
    without promising what no caller relies on. Not removed: a face choice needs a tie rule.
  - Earlier survivors settled: the linear-by-w plants caught by the checks run again with
    NV_shader_noperspective_interpolation off; the int opaque helper caught by signed-bit routes added to
    `special_float_values_keep_their_bits`; `_wc_ones` written as one shift for counts 1 to 32 (no branch);
    gathers always read their own uniform, so the "read elsewhere" test, which changed nothing a test could see,
    is gone.
- (3) The check's own plants, 10 at 3e6fd9ddb (ck6 and ck8 rewritten to the code that replaced theirs): 10 caught.
  ck5 by `a_draw_past_a_converted_streams_last_whole_element_is_refused` (a draw reaching a stream's partial last
  element is refused, as draw.rs says); ck6r by the long stream; ck9 by `probe::tests::the_reading_names_the_storage`.
- Linter at 3e6fd9ddb: 91,298 findings in all; ours 20,918 to 21,080, all text rules but one
  public_outside_interface (`Linked::bases`, the form of its neighbours).

### Milestones

- Reached: (1) the suite passes with no plant in Chrome and natively; the check's plants (3).
- Not reached: (2) 0 survivors: webgpu 0 of 205; webgl 3 of 369, the cube face at exact ties.
- Next, in order (none waits on another track): a ruling or a rule for cube face ties; the snorm `round` plant,
  reached only on a device that samples snorm low (none measured); GI8 part B's draw_vbo, blit and present on the
  Gallium trait; D1 on the Direct3D track's `system()` constructors.

## The twenty-second run (2026-11-29): the suite measured reliable, the check's survivors given tests, the tie face measured

Owner's main 4406c0201 is already in the branch (an ancestor of 1814f5de6). Evidence (job script, plant lists and
runners, logs) is in scratch graphics-implementations/evidence/r22; nothing but source is committed. ARM64 only (the
x86-64 machine did not answer).

- (1) The suite with no plant. The r21 check saw two failing full browser runs of seven (the loads and level
  checks reading level 0 where the view starts at 1) and one failing gather, each in a plant runner's baseline
  while four baselines and the webgpu plants ran at once at a load of 120 to 200 and with the disk nearly full.
  MEASURED here, none reproduced: 6 full runs with console reports of the probe and of every hidden base uniform
  (the probe read level 2 in each of the 45 pages read back, so every page took the workaround), 18 on three separate clean
  builds of 1814f5de6 (each wasm hashing 0684ef858a2653f4: the build is deterministic), 12 with three browsers at once
  beside a loop of the webgpu suite on lavapipe, 8 with four browsers each pinned to two cores, and 20 of the plant
  runners' own command (webgl's native tests, the full browser list, the linear checks without
  NV_shader_noperspective_interpolation) on e02dbc67e in four streams of five, and 20 more on b9c45df23: 84 full
  browser runs, 0 failed. No ordering or state fault was found in the probe or the hidden uniform: the uniform is
  set only after the program is in use, is held per linked program (programs of one pair share one), and starts at
  GL's 0. The probe is gone all the same (b9c45df23): a unit read only by loads keeps base level 0 and takes the
  view's first level from its hidden uniform on every device, the one route SwiftShader needs and every device reads
  right, so nothing at creation decides it.
- (2) The check's survivors. `lossy_float_targets` now judges the probes' readings as a function of them, with unit
  tests of every guard (a device keeping every special value withdraws nothing; each wrong half or small float
  withdraws its formats alone); and on Mesa, which keeps them, `float_targets_of_a_device_keeping_special_values_report_drawing`
  states the uses and sample counts reported. The special values the probes draw are each exact in the target
  (infinities, 2 and -0.5; an infinity, a NaN of all mantissa bits and 1), so no plant of them is lost in rounding.
  The loads route is one (above); `a_view_from_a_raised_level_is_loaded_and_sampled_in_one_draw` (on Mesa) loads
  through a sampled unit, which keeps the view's base level. `present_shows_the_frame` presents frames whose sixteen
  texels all differ, so a stretch, an offset or a flip shows.
- (5), (6) Plant lists, each run to the end, the suite passing with no plant before each (MEASURED):

  | List (test command) | Rows | Caught | Of them by a hang | Survived | Did not build | Never run |
  |---|---|---|---|---|---|---|
  | webgpu shader text (lavapipe) | 205 | 205 | 1 (`CONVERT_WGSL 28:34 i++`) | 0 | 0 | 0 |
  | webgl shader.rs (Chrome) | 369 | 366 | 0 | 3 (`_wc_face`) | 0 | 0 |
  | webgl probes and snorm text (Mesa and Chrome) | 12 | 12 | 0 | 0 | 0 | 0 |
  | the r21 check's webgl plants, rewritten (full suites) | 9 | 9 | 0 | 0 | 0 | 0 |
  | the r20 and r21 checks' webgpu plants (lavapipe) | 13 | 13 | 0 | 0 | 0 | 0 |

  The webgl shader.rs list ran at e02dbc67e; b9c45df23 changes no shader text and no browser route (SwiftShader took
  the hidden uniform at every page before it), so its verdicts stand. The three survivors are the cube face at exact
  ties, measured above as unobservable by the device's own samples.
- (3) Cube gathers at exact ties: `cube_gathers_at_ties_take_a_tied_faces_footprint` gathers towards all twelve
  edges (each pair of components, both signs, three positions along the edge) and compares with the device's own
  nearest samples. MEASURED: both tied faces' footprints hold the same four texels in another order, and the
  device's own sample at the tie is among them on either; a device without gathers shows its face choice by no
  sample. The three `>=` plants are run against it and reported apart.
- (4) The snorm rule: `convert::snorm_bits`, tested natively on Mesa with readings 0.4 of a step below and above
  each integer (`signed_normalised_readings_take_the_nearest_integer`), which catches `round` to `floor`.
- Linter at e02dbc67e: 91,625 findings in all; ours 21,209 to 21,407, all text rules (magic_literal and the summary
  rules in checks.rs, convert.rs, implementation.rs and checks_on_mesa.rs).

### Milestones

- Reached: the suite reliable with no plant (84 runs, 0 failed); the check's four survivors caught (ck1, ck2 by the
  rule's unit tests and the Mesa report; ck3 gone with the probe, its replacement ck8 caught; ck6 and a flip and an
  offset caught); the snorm plant caught; webgpu 0 survivors.
- Not reached: webgl 0 survivors (3, the cube face at exact ties, which no sample of the device tells apart);
  GI8 part B.
- Next: GI8 part B's draw_vbo on the Gallium trait (waits on nothing); D1, GI4's window question and GI7 wait on
  other tracks or the owner.

## The twenty-third run (2026-11-30): cube ties broken as the devices sample, withdrawn targets and the hidden base tested, the owner's byte traits, five Gallium calls

The owner's main 23314f382 is merged (ca88169c1); every one of his 35 `interface.rs` files is byte-identical to his main
at the tip (MEASURED). Evidence (job script, plant lists and runners, logs) is in scratch
graphics-implementations/evidence/r23; nothing but source is committed. ARM64 only (the x86-64 machine was ended).

- (1) Cube gathers at exact ties. The last run's claim that the device's own samples cannot show which face it takes at
  a tie was wrong: every texel's red value names its face, so the nearest sample at a tie shows it. Both devices
  (llvmpipe and Chrome's SwiftShader) break a tie of two components z before y and y before x; `_wc_face` broke them
  x first. It is now `a.z >= max(a.x, a.y)`, then `a.y >= a.x` (x's and z's tied footprints hold the same texels in the
  same order, so that tie is free). `cube_gathers_at_ties_take_the_sampled_faces_footprint` compares each of 36 tie
  gathers with the footprint on the face the device sampled, and 12 gathers off the ties (the third component between
  the other two, far enough from the largest that another face's footprint lands on other texels) with the largest
  component's. A tie of all three is left out: SwiftShader samples +x's face at (1, 1, 1) (MEASURED), where the rule
  of two takes z's. All three guards' plants (`>=` to `>` twice, `max` to `min`) are caught by that check (MEASURED,
  tie list).
- (2) The check's three survivors. q3 and q4: withdrawing a lossy float target is `withdraw_drawing`, unit-tested
  (`a_withdrawn_target_reports_no_blending_resolving_or_samples`), and every device is held to
  `formats_that_are_no_target_report_no_target_use` (no blending without drawing; no resolving and one sample only
  without drawing or depth), on Mesa and in Chrome. q7: `loads_count_levels_from_the_view` walks the views' first levels
  0, 1, 2, 1, 0, so the same programs load from level 0 after a raised level. The check's twelve plants and this run's
  three more on the withdrawal are all caught (MEASURED).
- (3) The earlier unplanted failures. Not reproduced, cause not found. Twenty rounds of four plant-runner baselines at
  once (each a fresh copy and target folder: webgl's native tests on Mesa, the full browser list, the linear checks
  without NV_shader_noperspective_interpolation), beside the plant lists: 80 runs, 0 failed (MEASURED at 19372a2b6,
  whose webgl back end is the tip's, the cube check gaining its off-tie gathers since: each 124 native tests passed, 148 passed and 5 not run in Chrome, both linear checks
  passed without the extension; the load 55 to 133 as runs started and ended, 43 GB free at the least). The r21
  failures (loads reading level 0 where the view starts at 1, in two checks of one page) fit the raised base level
  probe of that code deciding the other way in that page; at e02dbc67e with console reports, 600 probes (12 runs of 50
  pages, load 64 to 94) all read [2, 0, 0, 0] (MEASURED), so that is not shown either. The probe is gone since
  b9c45df23.
- (4) Plant lists, each run to the end on 31badb73e unless the row says otherwise (the code planted is the tip's), the
  suite passing with no plant before each (MEASURED):

  | List (test command) | Rows | Caught | Of them by a hang | Survived | Did not build | Never run |
  |---|---|---|---|---|---|---|
  | webgpu shader text (lavapipe) | 205 | 205 | 1 (`CONVERT_WGSL 28:34 i++`) | 0 | 0 | 0 |
  | webgl shader.rs (Chrome), first half on 31badb73e | 183 | 183 | 0 | 0 | 0 | 0 |
  | webgl shader.rs (Chrome), second half on a692b1859 | 184 | 184 | 0 | 0 | 0 | 0 |
  | `_wc_face`'s tie guards (Mesa and Chrome), a692b1859 | 3 | 3 | 0 | 0 | 0 | 0 |
  | webgl probes and snorm text (Mesa and Chrome) | 12 | 12 | 0 | 0 | 0 | 0 |
  | the r22 check's webgl plants and three on the withdrawal (full suites) | 15 | 15 | 0 | 0 | 0 | 0 |
  | the r21 check's webgl plants, rewritten (full suites) | 9 | 9 | 0 | 0 | 0 | 0 |
  | the r20 and r21 checks' webgpu plants (lavapipe) | 13 | 13 | 0 | 0 | 0 | 0 |
  | a read back off a word into guest bytes (lavapipe) | 1 | 1 | 0 | 0 | 0 | 0 |

  a692b1859 and 31badb73e hold the same webgl code and checks (the commits between touch opengl alone). One generated
  row of the shader.rs list (`_wc_ones`'s `0xffffffffu` to `0x100000000u`) did not compile and was rewritten to
  `0xfffffffeu`, then run alone: caught. The list of opengl's copy and glue (36 rows) cannot run while the crate does
  not build (GI8 below).

- The owner's split of the byte traits. His main splits `VolatileBytes` (reads) from `VolatileBytesMut` (writes,
  `&mut self`) and drops the sink and source routes. `Gpu::finish_read_into` takes `&mut impl VolatileBytesMut`;
  the conformance suite's drifting bytes implement both, and its tests write three pages and a part and read back a
  range off a word. WebGPU's two overrides are gone: with no sink, its write could reach the queue's staging bytes
  only through a copy of its own, and its read override answered as the default does, so plants that took the
  default instead survived (the plants of the run's interim route, 4 of 10, MEASURED). GI5's measured saving is
  withdrawn with them; both are the interface's defaults now.
- GI8 part B: `resource_copy_region`, `flush` with its fence and `fence_finish`, `generate_mipmap` and
  `flush_frontbuffer` are on the Gallium trait (resources.rs `copy_region`, windows.rs); `blit` waits on the API
  track's G4 (Mesa's blitter), `draw_vbo` and `launch_grid` on moving draw.rs's program building. The moved files
  type-check (MEASURED: `cargo check -p wcontainers-opengl --all-targets` with Mesa reports 1,410 errors before and
  after, none in them; a canary type error planted in driver.rs and windows.rs is reported, 1,416). Their tests on the
  recorder (four for the copies, one for flush and fence, one for mipmaps) are written but cannot run: with Mesa the
  crate does not build under `forbid` (1,403 of the 1,410 are `unsafe` in the old route and OUT_DIR/gallium.rs; 7 are
  the old route's calls of nir functions that no longer exist).
- Linter (MEASURED, ARM64, f1d1ee86e's tree): 91,655 findings; ours 21,407 to 21,435: the comment and summary rules
  in checks.rs, shader.rs, suite.rs, driver.rs and resources.rs, and one `stray_source`, windows.rs, a sibling file of
  the moved driver like driver.rs and resources.rs (D2); `implementation_folder` 1 to 0 (webgpu's memory.rs).

### Milestones

- Reached: webgl 0 survivors in every list (the tie face fixed and planted); the check's three survivors caught;
  twenty contended rounds of four baselines (80 runs, 0 failed); every list run to the end on the tip.
- Not reached: the cause of the r21 failures (not reproduced); GI8 part B (five calls moved, compile-only; its tests
  wait on the old route leaving the build).
- Next: GI8 part B's `draw_vbo` and `launch_grid` (draw.rs's program building and bindings onto the trait; waits on
  nothing), then the old route out of the build so the recorder tests run; `blit` on the API track's G4.

## The twenty-fourth run (2026-12-01): every index write route of webgl tested, GI5 back with its copy observed, webgl's checks on Mesa

The owner's main c92aa9f65 is merged (b8002c2a5); his 34 `interface.rs` files and the files beside them are
byte-identical to his main at the tip (MEASURED). Evidence (job script, plant lists, runner, logs) is in scratch
graphics-implementations/evidence/r24; nothing but source is committed. ARM64 only.

- (1) The check's weak test, restart.rs `Maxima::cleared`. Its plant (a part-covered index left out of the clear)
  could not draw a wrong picture: both callers clear only where no byte written is 0xff (a copy's source has none in
  its 8-bit set, a clear's pattern has none), so the index they touch in part can no longer hold the largest value.
  The general form follows that: `cleared` now says so and removes every index the bytes touch, in whole or in part,
  and `wrote` uses it. Unit test `bytes_cleared_in_part_of_an_index_rule_the_whole_index_out` states it per width,
  with an empty range; through a draw, `lists_draw_the_largest_index_as_a_vertex` now writes the largest value's
  low byte by a copy and by a clear (to 3: no rewrite counted; to 0xff: drawn as a vertex, one rewrite), a pattern
  [0, 0xff] over two indices, a clear past the 256 bytes written from the host, texels copied into indices (host and
  GPU routes), indices captured from a vertex program, and indices drawn twice (read once, then known). The check's
  plant is caught by both (MEASURED). restart.rs and every call site feeding it are on a plant list (27 rows, below).
- (2) GI5 met for WebGPU. The guest byte routes are back, now as the plain write and read with the bytes' source
  given: a write takes `WriteSource::Owned` or `Held` through every route of `write_buffer` (the queue's staging
  bytes by 4 KiB parts; the staging ring and lead copies read the held bytes once into their padded block), and a
  read back gives each row, packed or not, to the destination once. `tests/guest_copies.rs` observes the copy: on
  Linux the resident peak during `write_buffer_from` and `finish_read_into` of 64 MiB rises no more than during
  `write_buffer` and `finish_read` of owned bytes (plus a quarter); the default routes add a whole copy and fail it
  (MEASURED, plants h1 and h2). Measured on lavapipe (ARM64, three rounds, load about 62): write 123,548 to 132,326
  ns/MiB copied out first against 72,177 to 72,497 copied once; read 84,811 to 88,534 against 34,990 to 35,471.
  x86-64 not measured (no machine).
- (3) Read backs into fewer bytes than they hold: no guard any more. The interface leaves it open; the length check
  was reached by no test (two survivors), so the bytes past the destination's end are dropped, as webgl does.
- (4) `assert_ne` replaced by the right value where this track's tests used it: lost devices are
  `Lost(LossReason::Error)` (webgl's two checks, webgpu's unfilterable sampler), the drifting bytes hold their first
  value plus the number of reads. The recorder's occlusion test keeps "non-zero", which is what
  `QueryKind::OcclusionAny` promises.
- (5) webgl's own checks on Mesa: checks_on_mesa runs 58 of the 63 checks the Windows suite runs (was 9), so
  cargo-mutants' native runs reach them. Left out, MEASURED: one presents; `clip_and_cull_distances` and
  `polygons_filled_with_lines` (features absent on Mesa); four whose 16-bit float texels Mesa's copies quiet (a
  signalling NaN 0x7c01 read back as 0x7e01). The not-run notes are kept per thread now: side by side, one check
  took another's.
- (6) GI8 part B: `fence_finish` waits without limit only for Gallium's infinite timeout (u64::MAX) and otherwise
  polls the fence until the timeout passes (compile-only, as before: 1,410 errors with Mesa, none in driver.rs).

Plant lists, each baseline passing with no plant (MEASURED):

| List (test command) | Commit | Rows | Caught | Survived | Did not build |
|---|---|---|---|---|---|
| cargo-mutants, restart.rs whole (webgl native) | 06a679d0c | 44 | 43 | 0 | 1 unviable |
| cargo-mutants, webgpu's changed lines (`--in-diff`, lavapipe) | 6e39f0f84 | 46 | 42 | 0 | 4 unviable |
| restart.rs and its call sites (full native and Chrome) | 2bc45d29d | 27 | 26 | 1 (t2) | 0 |
| t2, t1, w2, k3, r12 again after their tests | 0ca46569e | 5 | not run: the baseline failed, twice (below) | | |
| GI5 routes, by argument and branch (lavapipe) | 32a43c9fe | 15 | 15 | 0 | 0 |
| widening to whole words, restart.rs's siblings in webgpu (lavapipe) | 1ef6ba00c | 6 | 6 | 0 | 0 |

t2 (texels copied into indices on the GPU not marked unknown) survived because the check copied into an index-only
buffer, which takes the host route; the check now copies into both kinds (not yet planted again). The reruns'
baselines failed twice, both in the plant runner's own baseline on Mesa: `lists_draw_the_largest_index_as_a_vertex`,
"U8 read once, copied on the GPU" (a fourth rewrite where three were due: the second draw's indices, read back at
byte 3, left the range marked as holding 0xff). It passed everywhere else at the same commit: 20 native runs (16 with the
tracking printed), the final unplanted run, 4 rounds of 3 fresh-copy baselines at once (12 runs, native 176 and Chrome 150 passed each, load
58 to 91), and once in the runner's setting with the tracking printed (MEASURED). Cause not found; the lead is the
read back of index bytes at an offset (`map_buffer_range_read`) returning other bytes, which would also feed a
rewritten draw wrong indices. So the suite does not pass every time at the tip: this is the first item of the next
run.

The rest of webgl's hand-written Rust on cargo-mutants (native tests on Mesa, two shards, stopped at 532 of 2,590
mutants when hanging mutants slowed it to about 100 an hour): 267 caught, 14 by a timeout, 36 unviable, 155 missed
natively (implementation.rs 129, caps.rs 19, convert.rs 6, depth.rs 1). The missed ones still need the Chrome suite
(the runner now applies cargo-mutants' own diffs) and then tests; caps.rs's include `|` to `^` between disjoint
flags, which no test can tell apart, so those lines need another form.

Unplanted at the tip 0ca46569e (MEASURED): every graphics package checks with Mesa as before (opengl 1,412 errors,
1,403 `unsafe`; nir all-targets 47); WASM-LIBS, the three examples and WASM-CLIPPY 0; webgl native 176 passed;
OpenGL ES direct 18; webgpu on lavapipe 208 passed, the known 3 failed (BC decoder, 16-bit floats, window read);
shaders 158; recording 377; CLIPPY-GPU, CLIPPY-NIR and FMT 0; Chrome shared suite 89/89, full list 150 passed and
5 not run. Linter (5de8a1af9): 91,794 findings; ours 21,435 to 21,570, all text rules (magic literals and
summaries) apart from `constant_defined_twice` 86 to 88 (guest_copies.rs's, since fixed; depth16.rs's `W` against
an example of the directx crate).

### Milestones

- Reached: the check's blocking item (unit test and draw); restart.rs and its call sites planted, 26 of 27 caught and
  the 27th given its test; GI5 for WebGPU (copy observed by a test, saving measured on ARM64); webgpu's changed lines
  0 survivors.
- Not reached: a webgl suite that passes every time (the failure above, 2 of 36 runs at the tip, cause not found); t2's test
  not planted again; survivors 0 over all of webgl's and webgpu's hand-written Rust (532 of 2,590 webgl mutants run;
  webgpu's 2,435 not run).
- Next: the failure above first (trace the second draw's read back of indices in the runner's setting), then t2, t1,
  w2, k3 and r12 planted again; the webgl sweep to its end with a shorter timeout, its native survivors through the Chrome suite, tests for
  the real ones; then webgpu's files. Waits on nothing. GI5 on x86-64 waits on a machine.

## The twenty-fifth run (2026-12-01): every buffer range kept to its own buffer, the third guest byte route, t2 caught

His main c92aa9f65 was already merged at the start (6d317965f); his 34 `interface.rs` files and the files beside them
are byte-identical to it at the tip (MEASURED). Evidence (job scripts, plant lists, runner, logs) is in scratch
graphics-implementations/evidence/r25; nothing but source is committed. ARM64 only.

- (1) SECURITY first: a buffer range past its buffer's end. Uniform buffers written often share one API buffer (the
  arena), so a range past one buffer's end reaches the next buffer, and WebGPU's own checks cannot see it. Every call
  that turns a guest offset into a place in a buffer now refuses such a range by one rule (memory.rs `inside`:
  offset plus length within the size, no wrap past 2^64): `write_buffer` and `write_buffer_from`, `copy_buffer` (both
  ends; its sum could wrap before), `clear_buffer` (could wrap before), `read_back` of a buffer (had no bound),
  `copy_buffer_to_texture` and `copy_texture_to_buffer` (had no bound; the rows and layers counted in 128 bits),
  `resolve_queries`, binding sets' buffer ranges (had no bound), and a draw's vertex and index buffer offsets (a
  guest offset past the end made wgpu panic the device thread). unit_tests/bounds.rs states it on three arena
  buffers in a row: a range ending one byte and four bytes past the middle one's end, or passing 2^64, is refused
  (the device lost with `Error`, nothing recorded) and all three keep every byte; ranges starting at zero or ending
  exactly at the end land in the middle buffer alone.
- (2) The check's second survivor: a read back finished into fewer bytes than it holds gives the first of them and
  drops the rest, through `finish_read` and `finish_read_into`, for buffers and texture rows; a longer destination
  keeps its bytes past the read (tested).
- (3) GI5's third method: WebGPU overrides `write_texture_from`. A texture holding the guest's own format takes each
  row once from the held bytes into the queue's staging memory (4 KiB parts), copied in the lead encoder ahead of
  recorded commands or in command order; textures record a lead copy as buffers do, so an owned write after it goes
  the same way and lands after it. Converted and decoded formats convert from one copy, as they do owned bytes. Tested
  per route, in call order with owned writes, for rows longer than a part, too few bytes (refused), a BC texture on
  both devices and a converted format; tests/guest_copies.rs observes the copy as for buffers (the two peak tests
  now take turns: side by side, one's copies showed in the other's peak).
- (4) webgl's t2: the check's texture-to-index copy used 8- to 32-bit integer texels, which `readPixels` repacks, so
  even a buffer holding vertices took the host route and the GPU route's `unknown` was reached by nothing. The texels
  are `rgba8unorm` now, and the check states the route (`HostCopyReadBack` once for an index-only buffer, none for
  one holding vertices too). t2, t1, w2, k3 and r12 are caught.

Plant lists and cargo-mutants, each baseline passing with no plant (MEASURED):

| List (test command) | Commit | Rows | Caught | Survived | Did not build |
|---|---|---|---|---|---|
| buffer bounds, every path by bound, wrap and base, the check's u1 and u2 (lavapipe) | d21297ce7 | 32 | 32 | 0 | 0 |
| `write_texture_from` and the texel route, by argument and branch (lavapipe) | d21297ce7 | 22 | 22 | 0 | 0 |
| cargo-mutants, the run's changed lines of five webgpu files (`--in-diff`, lavapipe) | d21297ce7 | 127 | 122 | 0 | 5 unviable |
| webgl t2, t1, w2, k3, r12 (full native and Chrome) | 29ce64f5b | 5 | 5 | 0 | 0 |

The webgl flake is still open. Twice this run, both in the plant runner's own baseline, `lists_draw_the_largest_index_as_a_vertex`
failed at "U8: copied from a texture, VERTEX | INDEX" (nothing drawn); it passed in 2 more runner baselines, 1 with
prints added, 30 runs of the check alone, 12 of the whole Mesa binary, 30 of it six at a time (load 66 to 84) and 3
of webgl's whole native command (MEASURED). Both this and r24's failure are 8-bit indices the GPU wrote into the
buffer's data twin and the draw then read; the cause is not found.

Unplanted at the tip (MEASURED): every graphics package checks with Mesa as before (opengl 1,412 errors, 1,403
`unsafe`; nir all-targets 47); WASM-LIBS, the three examples and WASM-CLIPPY 0; webgpu on lavapipe 231 passed, the
known 3 failed, 4 ignored; shaders 158; recording 377; CLIPPY-GPU, CLIPPY-NIR and FMT 0 (d21297ce7); webgl native
176 passed, OpenGL ES direct 18, Chrome shared suite 89/89 (c674f8851; webgl unchanged since but for the check, whose
full native and Chrome run is the replant baseline above). Lock ff4e327184dc1896, unchanged.

### Milestones

- Reached: the check's two blocking items, each with its test and the check's own plant caught; every sibling path
  of the arena bound tested and planted; GI5's three methods overridden on WebGPU; t2 caught.
- Not reached: a webgl suite that passes every time (above); survivors 0 over all of webgl's and webgpu's hand-written
  Rust. The 155 webgl mutants the r24 sweep missed natively, each applied by cargo-mutants' own diff at 6d317965f and
  run by the whole Chrome list (155 checks): 22 caught, 133 survive both (implementation.rs 108, caps.rs 18,
  convert.rs 6, depth.rs 1; by function: caps 18, destroy_held 13, blit_keeps 10, copy_samples 8, stencil_copy_of 5,
  blit_resolve 5, and 31 others with 4 or fewer) (MEASURED).
- Next: the flake (it waits on nothing); tests for those 133, or the code reached by nothing removed; the other
  2,058 webgl mutants and webgpu's files. GI5's cost on x86-64 waits on a machine.

## The twenty-sixth run (2026-12-02): one generator for every arena range, the arena's slices, the flake measured

His main c92aa9f65 was already merged (FETCH_HEAD an ancestor, 0 commits to take); his interface files are untouched
(MEASURED). Evidence is in scratch graphics-implementations/evidence/r26; nothing but source is committed. ARM64 only.

- (1) SECURITY: the check's three survivors (a depth aspect of `depth32float-stencil8` or `depth24plus-stencil8`, or
  every uncompressed format, counted as one byte a texel by the buffer-texture bound) came from tests that used one
  1-byte format. unit_tests/arena_ranges.rs is one generator: for every path that turns guest numbers into a range of
  an arena buffer (writes, writes from held bytes, read backs, copies between buffers both ways, copies between a
  buffer and a texture both ways for every format and aspect at three layouts, clears for each pattern length, query
  resolves, uniform and storage binding ranges, and texture writes' byte counts), on three arena buffers in a row, it
  makes the range ending exactly at the end (carried out, only its own bytes change), the same on buffers a byte
  shorter, the range one unit on (byte, pattern, result, block), and the range past 2^64 (each refused, nothing
  recorded, all three buffers keep every byte). Block sizes come from its own table of the WebGPU specification's
  "texel block copy footprint" (DXGI sizes for the formats WebGPU lacks), not from the back end's. 76 of the 82 formats
  and aspects run on lavapipe; ETC2 and ASTC (6) are not held by it.
- (2) The bound was not the only one: every route of a buffer-texture copy through a staged texture checked it again
  with the staged format, so an undercounted aspect was caught later by chance (k30 survived that way). The guest's
  call is now bounded once (memory.rs `copy_buffer_texture`) and its routes copy their rows by `copy_rows`, which does
  not check again.
- (3) The arena's own slices: unit_tests/arena_slices.rs runs 900 seeded steps of creations, destroys, discards under
  recorded copies, partial writes and submits against a model (every live buffer holds its bytes, every copy recorded
  before a discard takes the bytes from before, no two live slices of one API buffer overlap, each inside its API
  buffer), states that a full arena is replaced by one twice as large and one made for a large buffer holds four of
  its slices, and that destroyed buffers' slices are taken again after a submit. bindings.rs states that a uniform
  bound in a set and moved into a newer arena is read from there.
- (4) Clears take only the interface's pattern lengths (1, 2, 4, 8, 16) and whole patterns, as webgl does; webgpu took
  any length before. unit_tests/copy_routes.rs states the rules that pick routes: 16-bit depth from a buffer only
  whole, counted at the copy's level; part of stencil drawn; every write route counting for vertex shadows; an ordered
  depth write landing after recorded work and one nothing uses not splitting the pass; staged writes counted; whole
  word copies in the arena and clears staying native; and Direct3D 12's gap rule (turned on in the device).
- (5) The webgl flake: not reproduced, and the check now reports what it saw. 0 failures in 15,981 runs of the check
  alone (plain, GL finish before each twin read, Mesa's shader cache off, two cores for four threads), 280 runs of the
  whole Mesa binary, 160 of them four at once sharing a cold shader cache folder (Mesa wrote nothing to it), 24 runs of
  webgl's whole native command each built from nothing, and 53.5 million readPixels-into-buffer-then-map runs of 1 by 1
  texels plus 21,548 of 1024 by 1024 on two cores, none stale (MEASURED). So llvmpipe's map does wait for the copy, and
  load, a cold cache and a fresh build do not bring it back. The same assertion fails when the copy into indices is not
  marked unknown (plant w01): the message now says what the buffer holds, how many rewrites ran and what the same draw
  gives again, which with w01 reads "holds [1, 2, 255, 3] (Ok(())), 0 rewrites, drawn again 0".

Plant lists and cargo-mutants (MEASURED; each baseline passed with no plant):

| List | Commit | Rows | Caught | Survived |
|---|---|---|---|---|
| arena: r25's 32 bound plants, the check's 23 bound plants (k16, k30, k31 among them), and each format row's block bytes one too small and one too large (160) | a8960607e | 215 | 199 | 16 |
| the same arena list again at the run's last code | b25c9ee18 | 215 | 199 | 16 |
| cargo-mutants `--in-diff`, the bound split | a8960607e | 3 | 3 | 0 |
| cargo-mutants, memory.rs's 26 bound and arena functions | a8960607e | 326 | 267 | 57 (2 unviable) |
| those 57 again with the new tests (lines since changed: 2 not run) | work, then 2740ffde3 | 55 | 40 | 15 |
| cargo-mutants, the rest of memory.rs and packed.rs | 6d1ad51d9 | 645 | 525 | 68 (48 unviable, 4 timeouts) |
| of those 68, the arena moves and slice releases, with the new tests | b25c9ee18 (before rustfmt) | 7 | 5 | 2 |

The 16 arena survivors: the block bytes of ETC2 and ASTC (12), formats lavapipe does not hold; and of the two
combined depth-stencil rows (4), which no copy bound reads (each aspect counts its own format's row); all 16 also
survive the whole webgpu suite, and 15 the gpu crate, recording and trace tests. The 15 bound survivors are
equivalent: `|` for `^` over distinct flags (5), the temporary's place kept in the same place of its word (`%` for
`+`, 2), and the split of layered copies into textures for wgpu's Direct3D 12 (8: both routes are right on Vulkan;
INFERRED that Direct3D 12 tells them apart). Of the rest's 68, 61 are not yet answered (`resolved` 15,
`copy_texture_impl` 14, `aspect_as_colour` 6, the staging pool and ring 9, depth and stencil copies 9, and others); the
renamed buffer's generation (`moved` `+` for `*`) and the extra bind group (`moved` `&&` for `||`) also survive.

### Milestones

- Reached: the check's blocking item (k16, k30, k31 caught, by the generator alone) and its siblings: every arena path
  for every held format; the arena allocator stated against a model.
- Not reached: survivors 0 over memory.rs and packed.rs (61 of the rest unanswered); the flake's cause.

At b25c9ee18 (MEASURED): every graphics package checks with Mesa as before (opengl 1,412 errors, 1,403 `unsafe`; nir
all-targets 47); WASM-LIBS, the three examples and WASM-CLIPPY 0; webgpu on lavapipe 244 passed, the known 3 failed
(BC7 tolerance, 16-bit floats, the window read), 4 ignored; webgl native 176, OpenGL ES direct 18; shaders 158;
recording 377; CLIPPY-GPU, CLIPPY-NIR and FMT 0. Lock ff4e327184dc1896, unchanged.

## The twenty-seventh run (2026-12-02): every memory.rs and packed.rs mutant caught, the format rows stated without a device

His main moved to 27a4e47dc (an extendable subtrait of `VolatileBytes`, bounded error types for byte sinks and
sources, both additive): merged in f39328926; his 34 top-level interface files are byte-identical to it after the merge
(MEASURED). Evidence is in scratch graphics-implementations/evidence/r27; nothing but source is committed. ARM64 only.

- (1) The check's non-blocking items. The format table rows no device here holds (ETC2 4, ASTC 2) and the two combined
  depth-stencil rows are stated with no device: unit_tests/arena_ranges.rs `rows_count_the_footprints_blocks` checks
  `row_bytes` for every row of its own WebGPU footprint table, block width and height included, and the combined rows
  at their DXGI sizes (`D24_UNORM_S8_UINT` 4 bytes, `D32_FLOAT_S8X24_UINT` 8). `every_format` now fails when a format
  the device's features promise is not held (ETC2 and ASTC follow their WebGPU features, every other format is always
  held). The clear's dead block unit is gone: the block is the range or 64 KiB, a multiple of every pattern length.
- (2) The 61 survivors left by the last run, and `moved`'s two, each meet a test stating the right value, or the code
  is gone:
  - the staging pool against a model (unit_tests/staging.rs, 600 seeded steps of retires, reclaims, takes and give
    backs; every answer the model's, and exactly the storage the model destroyed is destroyed, which a queue write
    into it shows); the ring's regions, doubling and start again after a submit; frames staging most of the ring
    taking one ring; a pattern clear staging one 64 KiB block; a destroyed texture's spares destroyed when their work
    completes and a destroyed buffer's free spares at once;
  - the query results' layout as functions (memory.rs `query_parts`, `query_places`, `query_place`, `SpareLayout`)
    stated against a layout built slot by slot (unit_tests/query_layout.rs, 5,000 seeded layouts, no device), and
    queries carried across seven and nine splits through the spare slots and onto a further page counting each
    stretch (writes.rs); results past the set's end refused. The refusal of an exact-count occlusion set is gone:
    no such set is ever made (`create_query_set` answers `Absent(OCCLUSION_COUNT)`);
  - copies between textures (unit_tests/texture_copy_routes.rs): distinct layers go straight, either way and next to
    each other, regions of one layer and slices of a 3D texture through a buffer, two layers through a buffer land
    whole, whole depth levels past the first copied and read by WebGPU itself, part of one read by a draw; copies the
    interface does not name refused, and depth and stencil copies and read backs by a draw refused before any work
    when a texture is multisampled or lacks its copy usage;
  - a vertex buffer renamed between two draws of a pass is read from its new storage, and moves no bind epoch
    (bindings.rs).
- (3) Choices, each a general rule: flag sets are built with `union` (as fill.rs, packed.rs and the staging usages
  already were), since `|` and `^` over distinct flags cannot be told apart; a byte's place in its word is one
  function (`word_place`); a query begun outside its own slot adds `REPLACE` to its slot word (the bits are apart);
  an unreachable condition of the copy routes is gone (a depth destination reaching the buffer route is a whole copy
  between equal formats, which WebGPU copies itself); and every layer of a copy between a buffer and a texture is a
  copy of its own, either way. That last replaces a split made only for copies into textures with gaps between
  layers (wgpu's Direct3D 12 reads the layers of one copy at the extent's height): the 8 mutants the last run marked
  INFERRED to Direct3D 12 no longer exist, and each layer's place is now read by every layered copy here.
- Not answered, as the check found: multisampled depth and stencil copies by a draw are not built (refused, now
  stated); the webgl flake was not seen again and was not worked on this run.

cargo-mutants (on the rented machine, the webgpu suite on lavapipe; each baseline passed with no mutant; MEASURED):

| Files | Commit | Mutants | Caught | Timeouts | Unviable | Missed |
|---|---|---|---|---|---|---|
| memory.rs, the survivors' functions and the code changed | dcd63dbf3 | 349 | 305 | 2 | 38 | 4 |
| those 4 lines | 779bfd85b | 9 | 9 | 0 | 0 | 0 |
| memory.rs and packed.rs, whole | 5de1b5287 | 975 | 885 | 3 | 79 | 8 |
| `copy_rows`, after the layer change | 112ba679a | 79 | 79 | 0 | 0 | 0 |

The timeouts are hangs: the pattern block computed as 0, `slice_size` answering 0, and the clear's loop running to
`<=`. The 4 missed were the buffer give back's count (`-=`, `*=`), the bind epoch (`&&` for `||`) and the spare
region's binding size; the 8 the layer split. Plants (MEASURED, 112ba679a): the last run's 16 row survivors, the check's
f01 and f02, and half-width blocks for the 6 ETC2 and ASTC rows: 24 caught of 24.

### Milestones

- Reached: survivors 0 over memory.rs and packed.rs (MEASURED as above); the check's non-blocking items 1, 2, 3, 6.
- Not reached: the webgl flake's cause; cargo-mutants over the other webgpu files.

At 1c670bd0a, after the merge (MEASURED): every graphics package checks with Mesa as before (opengl 1,412 errors,
1,403 `unsafe`; nir all-targets 47; the rest 0); webgpu on lavapipe 263 passed, the known 3 failed (BC7 tolerance,
16-bit floats, the window read), 4 ignored; webgl native 176, OpenGL ES direct 18, shaders 158, recording 377;
CLIPPY-GPU, CLIPPY-NIR and FMT 0. The lock is f7386e03c056dfcc before and after every job since the merge (his main's
new reservation crate); ff4e327184dc1896 before it. Linter at 891fa2921: the workspace's findings 91,861; on lines this
run added, 7, all text rules on code it moved or made visible to the tests (`magic_literal` 4 in the query layout functions,
`number_constant_without_link` 3 on the pattern block and the ring's constants) after the summaries were made one
line in the commit that records the run.

## The twenty-eighth run (2026-12-03): carried query counts stated over one to three stretches, the other webgpu files swept

His main moved to 2cdee58f9 (a capability table constructor and failure types) and then to 096dadf33 (the preliminary
channel and memory capability table interfaces), all additive: merged in f63074385 and 49c4896c4; his 35 top-level
interface files are byte-identical to 096dadf33 after the merge, and the lock's delta is his main's (MEASURED). No
graphics file changed in either merge. Evidence is in scratch graphics-implementations/evidence/r28. ARM64 only.

- (1) The check's blocking item. A query not begun in its own slot that counted in an earlier stretch and was then
  carried lost that stretch under the plant q08 (`REPLACE` on every carried stretch), and no test saw it. Now
  unit_tests/carried_queries.rs runs every case of one, two and three stretches with every choice of stretches that
  draw (14 cases), in own slots (a set of 32) and begun on a further page (a set of 16 whose spare slots a 17-split
  query took), over a stale own-slot count: each result is the number of stretches that drew times one triangle's
  count from a query that never split, resolved and read alike; begun again in its own slot, frame 1's stretches are
  dropped. The query sum is stated on the GPU from 64-bit addition: none, one, two and three pieces, a carry out of
  the low word, and a replacing piece. The pages a set takes are stated (one, then two).
- (2) The class: every value built up piece by piece in the back end has a plant on its accumulate-or-replace choice
  (80 plants: the query sum's choices, the carried slots, the result places, the rings, the pool, every counter,
  the packed fields' bit places, the dynamic offsets), and tests with one, two and three pieces stating the totals:
  texture bytes of both write kinds, staged writes not in whole words, spares given back by three buffers and three
  textures, a uniform and a vertex buffer renamed before each of three draws, three creations of one binding set,
  bind group layouts, compute pipelines, depth draw programs, bind groups and binding sets over three prunings, and
  dynamic offsets over one to three groups (no device). The three loops that split a range into pieces (pattern
  clears, edge merges, vertex conversion runs) are one function, `memory::pieces`, stated with no device.
- (3) cargo-mutants over draw.rs, implementation.rs, fill.rs, convert.rs, blocks.rs, edge.rs, vertex.rs and
  probe.rs. Survivors not closed are listed by function in evidence/r28/logs/survivors-by-function.txt; what each
  group waits on is in the next part.
- Choices, each a general rule: flag sets in the eight files are built with `union` and `insert`; writing a resource
  table matches on its empty type (`NoTable` has no values); the dynamic offsets are one function; the BC block
  decoder is visible to the unit tests.

Plants (MEASURED, each applied alone, the webgpu suite on lavapipe, baseline passed with no plant):

| List | Commit | Plants | Caught | Survived |
|---|---|---|---|---|
| accumulate-or-replace, first | b6c93c83f | 78 | 60 | 18 |
| the same after this run's tests (3 plants replaced by 5 on `pieces`) | dbef65bec | 80 | 79 | 1 |

q08 is caught by `carried_queries_count_each_stretch_that_drew`. The one survivor, the frames presented count, is
reached only by `present`, which needs a window this machine does not have.

cargo-mutants (MEASURED; the suite's three known failures skipped as before):

| Run | Commit | Mutants | Caught | Timeouts | Unviable | Missed |
|---|---|---|---|---|---|---|
| the eight files, whole | 1e751154a | 1,314 | 850 | 7 | 142 | 315 |
| the 315's patterns again, and every function this run changed | 7a6043e48 | 599 | 345 | 0 | 5 | 249 |

Of the 249, 245 are among the sweep's 315 (70 closed by this run's tests) and 4 are in layout.rs `derive`, code this
run did not change but swept for the first time.

### Milestones

- Reached: the check's blocking item and its class (MEASURED as above).
- Not reached: survivors 0 over the eight files (249 left, listed by function).

At 7a6043e48 (MEASURED): every graphics package checks with Mesa as before (opengl 1,412 errors, 1,403 `unsafe`; nir
all-targets 47; the rest 0); webgpu on lavapipe 296 passed, the known 3 failed (BC7 tolerance, 16-bit floats, the
window read), 4 ignored; webgl native 176, OpenGL ES direct 18, shaders 158, recording 377; CLIPPY-GPU, CLIPPY-NIR
and FMT 0. Lock 6d569201275f988d before and after every job. Linter at fbee72cc5: the workspace's findings 91,923;
on lines this run added 62, of them 57 summary rules. After the summaries were made one line and stopped repeating
the text after them (MEASURED on the final text): the workspace's findings 91,899, and 3 on lines this run added, all
text rules: `magic_literal` 1 (the moved dynamic offset count) and `constant_defined_twice` 2 (`DRAWS` in two new
tests).

## The twenty-ninth run (2026-12-03): spare query slots given back, the BC route and the draw rules stated, two defects found

His main moved to 850e27cfe (the channel's single-buffer read form): merged in 41b0aed21; no graphics file changed; his 35
top-level interface files are byte-identical to it after the merge and the lock is unchanged since the last run
(MEASURED). Evidence is in scratch graphics-implementations/evidence/r29. ARM64 only.

- (1) The check's blocking items. Spare query slots given back were never freed (its plant m13) and a re-begun query's
  slots were never given back (m14), and no test saw either. Now unit_tests/carried_queries.rs states the page count
  from `create_query_set`'s rule (a set's own page holds as many spare slots again as it has queries; a further page
  is 4096 slots): a set of 2 queries carried over 2 splits in each of 6 frames keeps 1 page with every frame's counts;
  a set of 1 query whose slot is given back in an open pass part takes another and keeps 2 pages over 2 frames; a
  resolve ending before a carried query, and one ending at a page edge before a carried query of the next page,
  leave it out (the check's m06, which panics at the page edge). The class: every place that gives back, collects and
  hands out again (query slots, arena slices, the rename pool, storage destroyed at a submit, a ring, blocks and
  binding sets, caches, vertex shadows) has plants (scratch evidence/r29/tools/siblings-webgpu.txt).
- (2) cargo-mutants' survivors of the last run, by function, each to a test with a stated value or the code removed:
  the BC route against a model of the blocks (levels, layers, 3D slices, edges, buffer pitches, copies from and into
  uncompressed textures) and golden BC6H mode 11 and BC7 mode 6 blocks worked from the formats' definitions; packed
  targets blended primitive by primitive (the count of steps a 5:6:5 target holds, per draw kind, topology, restart
  and instance); draw limits, the scissor, the blend constant, indirect offsets, two layouts of one set; format uses
  and usages from WebGPU's table; resolves into a named level and layer by both routes; dispatch limits and offsets;
  edge merges' bytes and pieces (new counters) on the device and on one with a 1 MiB storage binding; converted
  vertex streams up to one binding and their dispatches (a new counter); shadows going with their buffer or layout;
  clears' bits and when they are drawn; pipeline rules (integer targets, unblendable formats, no fragment stage, depth
  bias on triangles only, storage offsets, static bindings in the arena); refused calls (transform feedback,
  timestamps, buffer size, two kinds of one slot).
- Defects found and fixed, each with its test: a new decoded BC texture sampled as zero where its zero blocks decode
  to opaque black (BC1) or alpha one (BC6H); a device with the adapter's own format features but without
  float32-filterable or float32-blendable declared FILTER and BLEND for 32-bit floats, so a sampler with an `r32float`
  texture failed the device.
- Removed as redundant, each shown by its survivor and a reason: the settle at a pass's begin (every spare slot is
  taken after a split, which settles); `COPY_SRC` on the depth read's colour texture (`create_texture` adds copies);
  the vertex window's word mask (WebGPU's limit is whole words); the count and range guards before a strip's index
  read; the one-piece special case of a blend-reading draw; the second group-reuse path in `draw_in`; the guards
  around empty immediates; the resolve views' dimension (WebGPU's default). Flag sets and tolerances are written with
  set methods and ranges, as the last run's rule.

Plants (MEASURED, each applied alone, the webgpu suite on lavapipe, baseline passed with no plant):

| List | Commit | Plants | Caught | Survived |
|---|---|---|---|---|
| give back, collect, hand out again (with the check's m06, m13, m14, m17, w03, u03) | c8435e343 | 34 | 27 | 7 |
| the same after this run's tests (s04 and u03 removed with their code) | 3f73d8d7a | 32 | 32 | 0 |
| static bindings in the arena, a set's buffer until its submit | ec0512316 to e1f9384d7 | 3 | 3 | 0 |
| resolve routes and view fields | a3e440b4f | 7 | 7 | 0 |
| the edge window start, the layout kind guard, the conversion's workgroups | 8db7f4d3e to 5a509d316 | 4 | 4 | 0 |

cargo-mutants 27.1.0 (MEASURED; the suite's three known failures skipped as before):

| Run | Commit | Mutants | Caught | Unviable | Missed |
|---|---|---|---|---|---|
| blocks.rs whole, draw.rs `primitives` and `reads_target` | c8435e343 | 287 | 256 | 10 | 21 |
| the last run's 249 by pattern, blocks.rs and edge.rs whole (stopped at 375 of 610) | a8bd2c245 | 375 | 324 | 10 | 41 |
| every line this run changed (`--in-diff`) | f228472e5 | 93 | 79 | 14 | 0 |
| the 41's and the rest of the 249's patterns, edge.rs whole | 6d514ec7f | 320 | 284 | 2 | 34 |
| every line this run changed (`--in-diff`), again | 5a509d316 | 98 | 84 | 14 | 0 |
| the 34's patterns | 5a509d316 | 60 | 40 | 0 | 20 |
| every line changed after 5a509d316 (`--in-diff`) | 025ffd9c8 | 9 | 9 | 0 | 0 |

Of the last run's 249 survivors, these remain, none of them a weak test (MEASURED at 5a509d316, the edge.rs ones then
closed by a counter of the words merged and 9 plants caught at 025ffd9c8):

- Reached only through a window, which the rented machine has not (INFERRED): `surface_of`, `add_window`,
  `configure_surface` 5, `present` 2 (the frames presented count).
- Reached only in the browser (INFERRED): resolve_impl's `format != stored` inside `cfg!(target_arch = "wasm32") &&`.
- Reached by no call: `write_resource_table`, whose table type `NoTable` has no values (its body is `match *table {}`;
  the trait requires the method).
- edge.rs `merge_piece` 8: the window start and the count of words; now stated through `edge_words` (plants ex1 to
  ex9 caught, and the `--in-diff` run over the last changes caught all 9).
- draw.rs `draw_in`'s update of the last group, made unconditional at 025ffd9c8 (the condition only saved a move).

### Milestones

- Reached: the check's blocking items m13, m14 (and m17, m06) with tests stating page counts and results; their
  class (32 plants, 0 survivors); the 249 survivors by function, all but the window, browser and uninhabited ones
  above closed by a test with a stated value or the code removed; every line this run changed has no surviving
  mutant (MEASURED, `--in-diff`).
- Not reached: survivors 0 over the eight files: 11 remain, 9 reached only through a window, 1 only in the browser,
  1 by no call.

At 025ffd9c8 (MEASURED): every graphics package checks with Mesa as before (opengl 1,412 errors, 1,403 `unsafe`; nir
all-targets 47; the rest 0); webgpu on lavapipe 351 passed (296 at the last run), the known 3 failed (BC7 tolerance,
16-bit floats, the window read), 4 ignored; webgl native 176, OpenGL ES direct 18, shaders 158, recording 377;
CLIPPY-GPU, CLIPPY-NIR and FMT 0. Lock fdd7799aac949c0c before and after every job. Linter at 025ffd9c8: the
workspace's findings 91,927; on lines this run added 41, all text rules (`summary_repeated` 26, `magic_literal` 8,
`summary_starts_with_name` 4, `summary_not_one_sentence` 1, `constant_defined_twice` 1 (`TARGET_SIDE`, also a
Direct3D 12 test's), `number_constant_without_link` 1 (`PARAMS`)), which the brief leaves for after the moves.

## The thirtieth run (2026-12-03): what a draw or a dispatch hands its program, one plant per value

His main is still 850e27cfe (merged at the last run); his 35 top-level interface files are byte-identical to it and
the lock is unchanged (MEASURED). Evidence is in scratch graphics-implementations/evidence/r30. ARM64 only.

- (1) The check's blocking item: its plant c23 (a dispatch never sets its immediates) survived, as no compute program
  read them. The class is every value a draw or a dispatch hands its program: immediates, binding sets and their
  indexes, dynamic offsets, vertex and index buffers (offset, format, storage, slot, shadow), the draw and dispatch
  ranges, the indirect offsets, the viewport, scissor, blend constant and stencil reference, and each guard that skips
  handing one over again (55 plants, scratch evidence/r30/tools/args-webgpu.txt). At b3d3eba29 20 survived.
- New tests, each stating its values from the interface's rules: unit_tests/dispatch_args.rs (a compute program
  stores the immediates 7, 11, 13, 9 it reads; a 2 by 3 by 4 grid writes 1 + x + 10y + 100z at x + 2y + 6z; sets 1
  and 2 read at their indexes; two arena constants read at their dynamic offsets give 5 to 8 and 25 to 28);
  unit_tests/draw_inputs.rs (six indexed draws of one pass, each reading its own index offset, format and storage,
  the first vertex and instance stated per pixel by `DrawRange`'s rule; four draws reading their vertex stream at
  their own offset, directly and through two shadows made in an earlier pass); unit_tests/packed_blend.rs (a draw
  drawn primitive by primitive keeps each piece's instance and the base vertex: the steps of each column stated).
- Removed, shown by its survivors (rv3, rx2, dw5, rr7, rr9) and a reason: the arena base added to vertex, index and
  indirect buffers' offsets, and to a converted stream's source. Only uniform-only buffers live in the arena, and
  its usage has no VERTEX, INDEX or INDIRECT, so those buffers start at byte 0 of their storage.

Plants and cargo-mutants (MEASURED, the webgpu suite on lavapipe, the three known failures skipped, baseline passed):

| What | Commit | Count | Caught | Unviable | Survived or missed |
|---|---|---|---|---|---|
| plants: the values a draw or dispatch hands its program | b3d3eba29 | 55 | 35 | 0 | 20 |
| the same after this run (the 5 arena-base plants gone with their code) | 5f39786ff | 50 | 50 | 0 | 0 |
| cargo-mutants `--in-diff` over every changed `.rs` file | 5f39786ff | 23 | 10 | 11 | 2 |
| the same after the test outputs use the shared buffer helper | bcfb19d79 | 21 | 10 | 11 | 0 |

The 2 missed at 5f39786ff were the `|` of a test helper's usage flags; this back end gives every buffer outside the
arena COPY_SRC and STORAGE whatever its flags, so the helper now takes `writes::buffer`, which adds them itself.

At 5f39786ff (MEASURED): every graphics package checks with Mesa as before (opengl 1,412 errors, 1,403 `unsafe`; nir
all-targets 47; the rest 0); webgpu on lavapipe 358 passed (351 at the last run), the known 3 failed, 4 ignored;
webgl native 176, OpenGL ES direct 18, shaders 158, recording 377; CLIPPY-GPU, CLIPPY-NIR and FMT 0.

At 1bb660b7d (MEASURED): FMT 0; the new tests 9 passed; the linter's findings 91,927 in the workspace, 0 on lines
this run added (the 18 summary findings of bcfb19d79 fixed by one-line summaries).

Not reached, as before: 11 survivors of the last run's files, 9 reached only through a window, 1 only in the browser,
1 by no call (`write_resource_table`); they wait on a host with a display or the browser suite with mutants.

## The thirty-first run (2026-12-03): what a webgl draw hands its program, one plant per value

His main is still 850e27cfe, an ancestor of the branch (no merge needed); his 35 top-level interface files are
byte-identical to it and the lock is unchanged (MEASURED). Evidence is in scratch graphics-implementations/evidence/r31.
ARM64 only.

- (1) The check's blocking item: its plant w05 (apply_vertices ignores the vertex binding's offset) survived the whole
  webgl suite, as every webgl `VertexBinding` had offset 0. The class is every value a webgl draw hands its program:
  streams (binding and attribute offsets, stride, step rate, buffer), indices (offset, first, format, buffer), the
  draw's numbers (first vertex, base vertex, first instance, instances, also in fans and in rewritten indices),
  uniform blocks (buffer, offset, size, point), textures and samplers (unit, level range, base and size uniforms),
  immediates of every type, viewport, depth range, scissor, blend constant and stencil reference, and each guard that
  skips handing one over again: 114 plants at 270c4c439, one per argument of each call, per field of each copy and
  per guard (scratch evidence/r31/tools/make_plants.py). 26 survived, w05 among them.
- New checks in examples/common/checks.rs (run natively on Mesa by tests/checks_on_mesa.rs, on ANGLE by tests/suite.rs
  and in Chrome by examples/browser.rs), each stating its values from the interface's rules:
  `streams_read_at_their_offsets` (eight point draws of one pass, streams bound at 0, 16, 0 again, another buffer,
  attribute offsets and strides not tight, a step rate of 2, indices at byte offsets 2 and 4, base vertices and first
  instances: each pixel's vertex, instance and both elements stated); `uniform_blocks_read_their_own_buffers_and_ranges`
  (two blocks in one program, their buffers swapped between draws, a 16-byte range then a 32-byte one of one buffer,
  viewports at y 1); `sampled_views_read_only_their_levels` (level 1 of a one-level view clamps to its level 0);
  `a_draw_without_streams_after_a_streams_buffer_is_destroyed`; `blend_constants_weigh_each_channel`;
  `immediates_of_every_type_reach_the_program` (scalars and vectors of 1 to 4 of each kind, the nine matrix shapes, at
  WGSL's offsets); `fans_and_rewritten_indices_keep_their_numbers` (sequential and guest fans, the ring's later parts,
  rewritten indices with instances and base vertices).
- Removed, each shown by its survivor and a reason: the attribute count in apply_vertices' changed guard (v11: a
  layout's id is never reused and never 0, so the same id holds as many attributes); the index binding of the call
  draw_unrestarted hands draw_from (u04: draw_from reads the index from the held copy only, so the call's is `None`);
  the fan's own restart rewrite (f09: `draw` rewrites such indices itself, as any index buffer's, the result the same).
  The last costs such a fan one read back of its indices (INFERRED: rare, a fan with GL's restart value and no
  restart).

Plants and cargo-mutants (MEASURED, the whole webgl suite on Mesa's surfaceless EGL, baseline passed):

| What | Commit | Count | Caught | Unviable | Survived or missed |
|---|---|---|---|---|---|
| the check's ten webgl plants, inside the list below | 270c4c439 | 10 | 9 | 0 | 1 (w05) |
| plants: every value a webgl draw hands its program | 270c4c439 | 114 | 88 | 0 | 26 |
| the same with the new plants of immediates and fans | 35c7d78d3 | 127 | 126 | 0 | 1 (f09) |
| the same after the removals (f08, f09, u04, v11 gone with their code) | 3fa398d08 | 125 | 124 | 0 | 1 (f05) |
| the same after a guest fan of the check takes a base vertex | 12b3ca1ec | 125 | 125 | 0 | 0 |
| cargo-mutants `--in-diff` over every changed `.rs` file | 35c7d78d3 | 5 | 4 | 1 | 0 |
| the same | 3fa398d08 | 8 | 7 | 1 | 0 |

cargo-mutants mutates implementation.rs only: the checks are included by `#[path]` from tests and examples, which it
does not walk; the plants above stand for them.

f05 (a guest fan loses its base vertex) survived at 3fa398d08 once the fan's own rewrite was gone: every guest fan of
the check had base vertex 0. Its second fan now reads indices 4, 5, 6 with base vertex 6.

At 3fa398d08 (MEASURED): webgl native 183 passed (176 at the last run), OpenGL ES direct 18, recording 377; in Chrome
155 the fan, immediates and stream checks pass (3 passed; all 7 new checks and the two older stream and immediates
checks at 35c7d78d3, 9 passed); wasm32 libraries, examples and clippy exit 0; CLIPPY-GPU, CLIPPY-NIR and FMT 0. At
12b3ca1ec: webgl native 183 passed, OpenGL ES direct 18; CLIPPY-GPU, CLIPPY-NIR and FMT 0. At 35c7d78d3:
every graphics package checks with Mesa as before (opengl 1,412 errors, 1,403 `unsafe`; nir all-targets 47; the rest
0); webgpu on lavapipe 358 passed, the known 3 failed, 4 ignored; shaders 158 passed, 5 ignored; the shared suite in
Chrome 89 passed. The linter's findings: 92,432 in the workspace; on lines this run added 507, all `magic_literal`
(the stated values of the new checks), a text rule the brief leaves for after the moves.

Not reached, as before: 11 survivors of earlier runs' files, 9 reached only through a window, 1 only in the browser,
1 by no call (`write_resource_table`); they wait on a host with a display or the browser suite with mutants.

## The thirty-second run (2026-12-03): state handed over only when it changed, two values per test

His main is still 850e27cfe, an ancestor of the branch (no merge needed); his 35 top-level interface files are
byte-identical to it and the lock is unchanged (MEASURED). Evidence is in scratch graphics-implementations/evidence/r32.
ARM64 only.

- (1) The check's blocking item: its plant x24 (the webgl draw sets the scissor only while it is unknown, so a later
  draw keeps the old one) survived, as every test set the scissor once. Reproduced first at 3106a072e (g09, the same
  plant: SURVIVED). The class is every guard that hands state over only when it changed. 77 plants, one per guard,
  each letting the hand-over happen only while the held value is still the one the device starts with: webgl's draw
  (program, blend, depth-stencil and raster blocks, stencil reference, viewport, depth range, scissor, blend constant,
  index buffer, id uniforms, binding walk, texture units, level range, base and size uniforms, samplers, uniform
  blocks, attribute pointers and arrays, immediates), its clears, framebuffers, stencil texturing mode and mip
  generation, every `set_if!` and `all_targets` of state.rs, and webgpu's pass state (pipeline key and pipeline, bind
  groups, streams, index, viewport, scissor, blend constant, stencil reference). At 3106a072e 29 of the 67 webgl ones
  survived; webgpu's baseline was not run there.
- Fifteen new shared tests in crates/gpu/conformance (run on recording, trace, webgpu on lavapipe, webgl on Mesa and in
  Chrome). Each draws one value then another in one pass and states the picture, then states a second pass's:
  scissor (and the scissor switched off), viewport and depth range, blend constant, stencil reference, depth and
  stencil blocks (each value of the block changed in turn), blend blocks (shared and, with INDEPENDENT_BLEND, per
  target), alpha to coverage, raster blocks (cull, facing, depth offset, and where present depth clamp, edges and the
  provoking vertex), programs, binding sets (texture, sampler, uniform buffer, its offset, view level), streams and
  indices (buffer, offset, layout, attribute location, index buffer and offset), the depth and stencil aspects of one
  texture, a pass without attachments after a drawn one, mip generation over two level ranges, and a copy after
  draws whose state an own draw must not take. Values come from WebGPU's rules (viewport transform, blend equations,
  stencil and depth tests, facing), none from the code tested.
- Found and fixed: the recording back end refused alpha to coverage and lost the device; it now keeps the first
  round(alpha times samples) samples (none at 0, all at 1, as the APIs require).
- Removed, each shown by its plant to change nothing: own_framebuffer's restoring of the draw binding (g28: every user
  binds through `applied`, which records the truth); plain()'s alpha-to-coverage reset (the back end's own draws are
  single-sampled, where it does nothing); the clip-distance state, its draw guard and its count (no program with clip
  distances reaches webgl: CLIP_DISTANCE stays absent in its caps, so create_shader refuses them).
- The check's non-blocking 3: r31's six labels r17, r19, r21, b08, r06 and b17 compared with values the state never
  holds; the lists of this run drop them for g07, g08, g09, g16, g11 and g18, which compare with the starting value.

Plants (MEASURED, each alone under the whole package's tests; baseline passed every time):

| What | Commit | Count | Caught | Survived |
|---|---|---|---|---|
| webgl guards, before the new tests | 3106a072e | 67 | 38 | 29 (x24 among them) |
| webgl: r31's list less its six, and the guards | 7cfc8f9c4 | 185 | 177 | 8 |
| webgpu guards | 7cfc8f9c4 | 10 | 10 | 0 |
| webgl: the same less the four whose code is gone | 50d745a50 | 182 | 177 | 5 |
| webgpu guards | 50d745a50 | 10 | 10 | 0 |
| in Chrome 155, the five reached only through extensions Mesa lacks, and depth clamp | 50d745a50 | 6 | 5 | 1 |

The 5 that survive on Mesa at 50d745a50 are reached only through WebGL extensions that Mesa's GLES does not give:
the stencil texturing mode (g31, WEBGL_stencil_texturing), edges and their offset (s-raster-fill_lines,
s-raster-line_offset, s-plain-fill_lines, WEBGL_polygon_mode) and the provoking vertex (s-raster-provoking,
WEBGL_provoking_vertex). In Chrome all but the provoking vertex are caught (MEASURED); this Chrome has no
WEBGL_provoking_vertex (MEASURED by a probe plant), so that one waits on a host that has it (ANGLE on Windows, or
Chrome with a GPU), with the 11 of earlier runs.

cargo-mutants 27.1.0 (MEASURED, `--in-diff` of the run's changes):
- recording/draw.rs: 9 mutants, 9 caught. webgl's implementation.rs, state.rs and shader.rs: 6, 4 caught, 2 unviable.
- conformance/suite.rs (the tests themselves): 286; the 15 that empty a test function are left out (a test emptied
  checks nothing). Of 271, recording caught 210, 5 unviable, 56 missed; those 56 as cargo-mutants' own diffs against
  the new tests on webgl and webgpu: 9 more caught. The 47 missed everywhere are mutants of test code, sorted in
  evidence/r32/mutants/suite-mutants-classified.txt: 22 equivalent (`|` to `^` of disjoint flags, or a field set to
  its default), 6 make a test's precondition empty, 6 in the provoking-vertex part no back end here runs, 5 test
  data, 5 widen a test's skip condition, 3 set-up draws whose own pixels the test does not state.

At 50d745a50, 996ed318d and 907a16442 (MEASURED, each the same): webgl native 198 passed (183 before), OpenGL ES
direct 18, recording with gpu and trace 407, webgpu on lavapipe 373 passed with the known 3 failed and 4 ignored,
shaders 158 passed and 5 ignored; CLIPPY-GPU, CLIPPY-NIR and FMT 0. At 50d745a50 and 996ed318d: wasm32 libraries,
examples and clippy exit 0; in Chrome 155 the shared suite 104 passed (50d745a50); every graphics package checks with
Mesa as before (opengl 1,412 errors, 1,403 `unsafe`; nir all-targets 47; the rest 0). Lint at 907a16442: 93,429
findings in the workspace; on lines this run added 1,006, all `magic_literal` (the tests' stated values, a text rule
the brief leaves for after the moves); the summary, comment and constant findings on added lines (80 at 50d745a50)
were fixed at 996ed318d and 907a16442. 996ed318d and 907a16442 change comments and one local's form only.

## The thirty-third run (2026-12-04): a removal measured, each field of a guard changed alone

- CORRECTION of the thirty-second run: it removed plain()'s alpha-to-coverage reset (fdaa8c718) saying the back end's
  own draws are single-sampled. That was false: `copy_samples` draws into a four-sample destination, so after a guest
  draw with alpha to coverage on, source texels of alpha 0 wrote no sample. The reset is back (2c1048304) and the
  shared test `a_copy_of_samples_takes_no_alpha_to_coverage_of_the_draw_before` states the copied samples
  (255, 0, 0, 0); its plant (the reset taken out) is CAUGHT on Mesa (MEASURED).
- Rule from now on: a removal is measured before it is claimed, by a test that fails without the code or by a plant
  showing it changes nothing at every call site. The removals of runs 30 to 32, each MEASURED at 2c2a3567f (webgl on
  Mesa, webgpu on lavapipe; "restored" plants put the code back and must survive, "reached" plants panic there and
  must be caught):
  - 5f39786ff, the arena base at six webgpu sites: each restored SURVIVED (6), each reached CAUGHT (6), and a
    new test states webgpu refuses a uniform-only buffer as vertices, indices or arguments.
  - e33d42785, the attribute count in apply_vertices: restored SURVIVED; draw_unrestarted's index binding: handed
    back SURVIVED; both places reached (CAUGHT).
  - 3fa398d08, the fan and loop rewrite: the commit reversed as a patch SURVIVED; draw's rewrite skipped for fans
    CAUGHT, for loops CAUGHT by the new webgl check `a_loop_of_guest_indices_without_restart_keeps_its_largest_index`
    (it SURVIVED before that check).
  - e3f69ba31, own_framebuffer's restore: a sentinel framebuffer bound in its place SURVIVED; the binding moving
    there CAUGHT.
  - e8e8e8c83, the clip-distance state: create_shader's refusal taken away CAUGHT by the new test
    `a_shader_writing_clip_distances_is_refused_as_needing_them`, so no program writing clip distances reaches a draw.
- The class of the check's survivors (a guard that misses a change of one field): one plant per field of every
  many-field guard, 67 in webgl (draw viewport, depth range, scissor and blend constant; clear scissor; own depth
  range and viewport; texture levels and sizes; uniform blocks; attribute pointers; stencil compare per face,
  reference, read mask and the six operations; per-target and shared equation, factors and write mask; polygon
  offset) and 22 in webgpu (viewport, scissor, blend constant, vertex and index bindings). Before the new tests 49
  of 71 and 11 of 22 survived; at 2c2a3567f 0 of 22 webgpu and 2 of 67 webgl survive (MEASURED). The check's own
  plants c01, c02, c06, s11 and x24 are all CAUGHT.
- New shared tests, each changing one field at a time and stating every picture from WebGPU's rules: scissor and
  viewport fields, depth range ends, blend constant channels, every field of a target's blend (shared and per
  target), each field of each stencil face, depth offset slope, constant and clamp, clear rectangles, copy regions,
  texture array sizes, a view loaded then sampled beside another texture, and the 24-bit depth copy after ranges
  narrowed at one end.
- Found and fixed: the recording back end could not run `textureNumLayers` (9bfd090a1). webgl's texture rebind
  compared the sampler too; a new sampler alone needs no rebind (`bind_sampler` names its unit), and the plant
  showing that SURVIVED the whole suite, so the compare went (1a0d2b1ed).
- Still open, each listed and not counted as done: own_depth_draw_into's depth range reset (2 plants) survives on
  Mesa and in Chrome, which clamp a written depth to 0 and 1, not to the range; ANGLE on Direct3D 11 clamps to the
  range (READ implementation.rs, own_equal_draw_into), so it waits on that host. The depth offset clamp's sign: a
  positive clamp in place of a negative one is not told apart on llvmpipe or lavapipe (MEASURED); WebGPU's rule
  says a negative offset under a positive clamp lands, a step for a host that follows it.
- His main 6f964f331 (the volatile-bytes `copy_from`) is not merged: with it wcontainers-volatile-bytes does not
  compile (E0046, its ref_cell implementation lacks `copy_from`), and every gpu crate depends on it (MEASURED).

## The thirty-fourth run (2026-12-04): every term of every guard planted, the aspect rebind stated

- CORRECTION of the thirty-third run: it said the guard class was closed "field by field". It was not. The texture
  rebind guard in webgl's apply_bindings has three terms and only two had a plant; dropping `|| other_aspect` hid a
  wrong draw (a depth view, the stencil view of the same texture, the depth view again: the third draw wrote
  nothing). The new shared test `each_draw_samples_its_own_aspect_on_a_later_unit` states the three texels by
  WebGPU's rules (1, 7, 1 compared; 25, 7, 25 loaded) and passes on recording, webgl (Mesa), webgpu (lavapipe) and
  in Chrome 155. The check's plant k06 is CAUGHT in Chrome by it (MEASURED at 2f0ebd477 and e962fc18f). On Mesa
  the term is never reached: Mesa has no GL_ANGLE_stencil_texturing, so webgl copies the stencil instead (READ
  platform.rs and implementation.rs), and k06 survives there.
- Rule from now on: the guard plant list is GENERATED from the code. A syn tool (scratch guard-terms) lists every
  term of every `&&` or `||` chain of two or more terms in every Rust file the track owns, and each term gets one
  plant that drops it (`true` in an `&&` chain, `false` in an `||` chain); `let` terms are listed, not planted.
  Found at 2f0ebd477: 3,235 terms in 322 files (108 `let` terms); 543 macro calls were not parsed as expressions.
  Plants run, each against its own package's whole suite (webgl on Mesa, webgpu on lavapipe, gpu's survivors also
  through webgl, webgpu and the Direct3D 11 and DXGI fronts, webgl's survivors again in Chrome 155):

  | group | kind | terms | let terms (not planted) | run | CAUGHT | SURVIVED | DID NOT BUILD | not run |
  |---|---|---|---|---|---|---|---|---|
  | conformance | test | 83 | 1 | 82 | 39 | 43 | 0 | 0 |
  | gpu | code | 70 | 2 | 68 | 30 | 37 | 1 | 0 |
  | gpu | test | 8 | 0 | 8 | 6 | 2 | 0 | 0 |
  | nir | code | 133 | 2 | 0 | 0 | 0 | 0 | 131 |
  | nir | test | 121 | 5 | 0 | 0 | 0 | 0 | 116 |
  | opengl | code | 552 | 8 | 0 | 0 | 0 | 0 | 544 |
  | opengl | test | 7 | 0 | 0 | 0 | 0 | 0 | 7 |
  | recording | code | 271 | 9 | 262 | 211 | 51 | 0 | 0 |
  | recording | test | 64 | 0 | 64 | 33 | 31 | 0 | 0 |
  | shader-converters | code | 8 | 0 | 8 | 0 | 2 | 6 | 0 |
  | shaders | code | 767 | 45 | 0 | 0 | 0 | 0 | 722 |
  | shaders | test | 317 | 0 | 0 | 0 | 0 | 0 | 317 |
  | trace | code | 2 | 2 | 0 | 0 | 0 | 0 | 0 |
  | webgl | code | 351 | 17 | 334 | 158 | 167 | 9 | 0 |
  | webgl | test | 47 | 0 | 47 | 11 | 36 | 0 | 0 |
  | webgpu | code | 283 | 13 | 270 | 205 | 65 | 0 | 0 |
  | webgpu | test | 151 | 4 | 145 | 35 | 110 | 0 | 2 |
  | all | all | 3235 | 108 | 1288 | 728 | 544 | 16 | 1839 |
  "test" counts files only test builds hold (#[cfg(test)] modules, tests, examples, the conformance suite). webgl's
  CAUGHT holds 24 that only Chrome catches. 16 plants did not build (webgl 9, a build script of shader-converters
  6, gpu 1). Two hung (a wait loop with its end dropped, webgl and webgpu); the hung test binary was stopped by
  process id after 80 minutes and counted CAUGHT. shaders, nir and opengl were not run in this run.
- Closed by this run: the boolean evaluator of the recording back end (6 plants, by the new shared test
  `programs_combine_and_convert_booleans_known_at_run_time`); 9 feature refusals of the recording back end, by
  running the whole shared suite again on a recorder declaring only the last provoking vertex and clip depth from
  0 to 1 (`conformance_without_features`, 119 tests); webgpu's partial stencil copies (3 plants, by the new shared
  test `stencil_copies_take_each_field_of_their_own_region`); webgl's program compare in apply_bindings, which a
  new program already makes redundant (the draw binds its program first and that forgets the applied sets), is
  removed (73e95ed8d).
- The removal of 1a0d2b1ed (the sampler out of the rebind guard) is now measured: a plant asserting, where no rebind
  is made, that GL's unit already holds the texture never fires in the whole webgl suite on Mesa or in Chrome.
- m006, the depth offset clamp: its old step was equivalent (a positive constant with a negative clamp lands
  nowhere). The steps now share one constant, and new steps state a clamp of -0.01 lands and a clamp of 0.001
  lands, as a positive clamp bounds only a positive offset. Llvmpipe, lavapipe and Chrome follow that rule
  (MEASURED); the constant's sign taken away is CAUGHT on webgl, webgpu and in Chrome.
- His main 6f964f331 is merged (f9b7251e0). Until his main carries his `copy_from` implementations, every build here
  applied his staged patch 2-copy-from-implementations-and-conformance.patch in the build copy only; nothing of it
  is committed. The suite's `Drifting` bytes implement `copy_from`, stated by a unit test of the conformance crate.
- Still open, each listed with its plants in scratch evidence/r34: the survivors in the table; shaders, nir and
  opengl (1,397 code terms) not yet run; own_depth_draw_into's depth range (k20) waits on ANGLE on Direct3D 11.

## The thirty-fifth run (2026-12-04): a set above the first stated, gpu core's survivors closed

- His main 6e3d8f3f3 is merged (4360730c4): his `copy_from` implementations and the channel's `LentBytes`. The
  build-only volatile-bytes patch is gone from every build copy. Every file under crates/volatile-bytes and
  crates/channel, and all 35 `crates/*/interface.rs`, are byte-identical to his main (MEASURED with git diff).
- The skip in webgl's apply_bindings compares all binding sets. The new shared test
  `each_draw_reads_its_own_set_above_the_first` draws one program twice per set index 1, 2 and 3, only that set
  changing (a texture and a uniform), and states both columns by WebGPU's rules: (30, 100, 51, 255) and (30, 200,
  153, 255). It passes on recording, webgl (Mesa), webgpu (lavapipe) and in Chrome 155. The check's plant w08
  (compare set 0 only) is CAUGHT on Mesa (`PLANTS 1: caught 1`) and in Chrome (`the second draw's set at index 1`).
- gpu core: 37 survivors at the thirty-fourth run; now 61 plants, 59 CAUGHT, 1 SURVIVED, 1 that did not build is
  CAUGHT after its closure was written to compile under the plant (all MEASURED). New tests: the pass tracker's
  split refusals and clears per attachment and aspect, its pooled temporaries, a multisampled target copied in only
  where loaded, a query past its set's room, a storage write after a read; the occlusion counter's depth copied
  once, halves with and without a depth target, a multisampled count making no texture twice, a strip with restart
  refused; a line loop's pieces of fewer than two vertices; the counter's GPU-summing derivation handed stated caps.
  Removed as redundant over every call: the pass tracker's first conflict conjunct (it is false only where the
  second is), `count <= 128` in takes_samples (a power of two above 128 keeps no bit of the byte), the counter's
  `size.2 > 1` (its single-sampled key is `t` itself). The one survivor: end_into's `sum == 0`, reached only where
  one query is summed partly on the GPU and partly past the bound, which lavapipe cannot reach in a test's time.
- recording: 295 plants, 241 CAUGHT, 54 SURVIVED (MEASURED); outside the proptest strategies of sequence.rs (24),
  30 survive, from 51. New tests: matrix arithmetic, `break if`, texel loads outside a view on every axis, indexed
  bases, per-face references and 8-bit indices with their features, draws writing nothing into read-only aspects,
  and the shared `depth_is_written_only_where_both_tests_pass`. Removed: the Bool arm of `Value::numbers` (no
  validated module gives a boolean there) and the raster's depth read-only term (such a draw is refused first).
- webgpu: the format uses and the adapter choice are functions now, tested with stated usages, flags and adapter
  reports (unit_tests/derivations.rs); their 27 plants are all CAUGHT on lavapipe. The `!depth` term of the drawn
  resolve is removed (no depth format samples as float), and so are the origin terms of three whole-region checks
  (a region within its texture as wide and high as its level starts at 0; a region outside is unspecified).
- nir: its 131 code plants ran for the first time against the suites that build under `forbid` (lib, route,
  hostile_compiler, arguments, forwarded): 48 CAUGHT, 83 SURVIVED, all 83 in src/direct.rs, which no test that
  builds today reaches (its corpus tests need the Mesa compiler API crate, GI8 part B).
- opengl: none of its 551 plants can run. The package does not compile on this tree, even with the old lints table
  in a scratch copy (TEST-OPENGL-LIB exit 101: 8 errors, the `wcontainers_nir::mesa` items it names are gone);
  it waits on GI8 part B. shaders (1,039 plants) not run in this run.
- Not closed, with what each needs: webgl's 167 survivors (most are state caches whose drop repeats a GL call with
  the same value: a counting wrapper over the OpenGL ES trait); webgl's other_aspect format term (w07) is not
  redundant: without it the stencil copy, a colour texture, gets a stencil mode call every draw, so it waits on that
  wrapper too; webgpu's survivors outside the derivations (about 46, INFERRED from the thirty-fourth run's 65 less
  those closed); w05 (a capture program's reset of the applied sets), no probe made.
- The suite at 0c19fb78f (job gi-r35j, MEASURED): webgl on Mesa 217 passed; OpenGL ES direct 18; recording, gpu and
  trace 578; recording without features 121; conformance lib 1; webgpu on lavapipe 394 passed, the known 3 failed, 4
  ignored; shaders 158 passed, 5 ignored; clippy (gpu and nir), fmt and the wasm32 builds exit 0; Chrome 155 `121
  passed; 0 not run; 0 failed`. The lock is fdd7799aac949c0c before and after.
- Linter, on the lines this run added in the track's crates (MEASURED at 245020f7a by matching its findings to the
  diff): 108 magic_literal in the new suite tests, as in every suite test before them (text rules, left for after
  the moves); in occlusion_methods.rs one magic_literal on a moved line and two number_constant_without_link (the
  summing program's own sizes, which no outside page states); one summary_repeated, fixed after that run.

## The thirty-sixth run (2026-12-05): the check's two plants caught, the pool fixed, alternatives planted

- Format uses: `only_the_three_canvas_formats_are_presented` states each format's PRESENT from WebGPU's canvas
  formats (bgra8unorm, rgba8unorm, rgba16float), whatever its usages and flags. The check's g20 and the plants
  dropping each other alternative are CAUGHT (`PLANTS 5: caught 5`, gi-r36d, MEASURED). The doc of `caps` is back
  on `caps`.
- `copies_of_whole_rows_or_columns_of_depth_or_stencil_move_only_them` (shared) copies rows 1 and 2 of a 4 by 4
  depth or stencil texture into rows 2 and 3 of another, then columns 1 and 2 into columns 0 and 1, and states
  every texel of each aspect. It passes on recording, webgl (Mesa), webgpu (lavapipe) and in Chrome 155. g19 (the
  height term of `covers`) and its width sibling are CAUGHT.
- The occlusion counter pooled its single-sampled target with the usage of the count that made it. Every counting
  target is now made sampled (a device without multisample reads refuses only binding a multisampled one), and
  `Caps::occlusion_sums` answers the one value its caller uses. Two recorder tests state the pooled one-sample
  target carries SAMPLE, after a four-sample count and after a count read back past the r16float bound. The three
  pool plants are CAUGHT.
- The term tool now plants every alternative of a `matches!` pattern, a match arm (where the match has a catch-all
  arm; the others are counted as checked by the compiler), an `if let` and a `while let`, and it counts a file
  declared only under `#[cfg(test)]` as test code (sequence.rs, the recorder's proptest strategies).
- New tests: capture refusals per rule, each on its own device (shared); copies between subresources of one texture
  taking no `CopyWithinTexture` (shared); mips generated for some layers leaving the others (shared); webgl's
  multisampled texture refusals, buffer clears not whole or past the end, resolves from one sample or into several,
  and copies of multisampled textures not whole or of integer or depth formats; recorder abilities taken with their
  feature; every normalised integer twin's mips at its scale; each built-in program's bindings against naga's
  analysis.
- Removed as implied by a rule: the recorder's stencil read-only guard at the stencil write (the draw rules refuse
  any draw whose stencil write could change a read-only stencil); the base-layer terms of the recorder's and
  webgl's view and binding checks (a view's range lies inside its texture, so one of all layers starts at 0).
- Plants (MEASURED, ARM64): gpu core 88, 84 CAUGHT, 4 SURVIVED (gi-r36i at 110282e23); recording 336, 273 CAUGHT,
  63 SURVIVED, 46 of them alternatives (gi-r36h); webgl, the 92 plants of the functions this run's tests aim at, 52
  CAUGHT and 38 SURVIVED at 6a2a4a779 (gi-r36c), then 5 of the 7 aimed at by the last tests CAUGHT (gi-r36f);
  webgpu 336 listed, PARTIAL at the run's end.
- cargo-mutants on the changed lines of occlusion_methods.rs, recording's draw.rs and recorder.rs (gi-r36d): 29
  mutants, 26 caught, 2 unviable, 1 missed: `|` to `^` in `(old & !write) | (new & write)`, equal for the disjoint
  masks.
- The suite at 6a2a4a779 (gi-r36c, gi-r36d): webgl on Mesa 222 passed; OpenGL ES direct 18; recording, gpu and
  trace 592; webgpu on lavapipe 399 passed, the known 3 failed, 4 ignored; shaders 158 passed, 5 ignored; clippy,
  fmt and wasm32 builds exit 0; Chrome 155 `125 passed; 0 not run; 0 failed`, with webgl's checks `195 passed; 5
  not run; 0 failed`. The lock is fdd7799aac949c0c before and after.

## The thirty-seventh run (2026-12-05): webgl's views refused when made, the check's v1 and v2 caught

- webgl's `make_view` now refuses, as a front's bug (`Invalid`), a view whose range lies outside its texture or whose
  dimension does not fit its texture and layer count (`ViewDimension`), as the recorder does; the rest is as before.
  `sampled_views_are_whole_textures_of_one_mip_range` adds the check's two cases (one layer of a 3-layer array as an
  array; a one-layer 2D texture as an array), each made to draw into and refused when bound; three views refused
  when made (two of three layers, one layer over two levels, a cube over two levels as an array); and 13 misfit
  views refused as invalid, a 3D slice viewed as 2D among them. The check's v1 and v2 and one plant per term and
  alternative of each condition changed (23 in all) are CAUGHT (gi-r37b; F7 again after the disk filled, gi-r37d).
- webgl's `capture_vertices` refuses a target buffer made without CAPTURE (it tested for a data GL buffer, which an
  index-free buffer of any use has), and the capture check states each target rule alone.
- webgpu: `DepthSource::of` takes a combined format only from itself (the arms named sources the copy refuses
  first); `readable` names only colour formats, the depth term being the caller's. A shader's entry point, the
  raster refusals, the colour COPY_DST usage, the arena's rule, the view remade after a rename, the timestamp rule
  (now `timestamps_in_nanoseconds`), signed BC4, BC5 and BC6H decoding, the bindable usages for copies and the
  24-bit read routes each have a test stating the value. Removed, as nothing can tell them apart: the term
  `!required_features().is_empty()` (an empty set is contained in any), the `!into` of the conversion key (both
  programs equal) and the second term of the 24-bit scan (the list is 0xfffffe either way, stated by a test).
- Still SURVIVING in webgl (MEASURED, gi-r37d at c454dc268): the Stencil alternative of the multisampled copy refusal
  (Mesa takes no four-sample `stencil8`), the host and capability terms of `generate_mips`'s native route, the 3D
  term of `within_one_subresource`.
- Plants (MEASURED, ARM64): webgl 23 + 15, 34 CAUGHT, 4 SURVIVED; webgpu 28 + 6 at the pushed tip, all CAUGHT
  (gi-r37c). The webgpu generated list is now run whole: its other 211 plants at c33dcb461 (gi-r37a) gave 176
  CAUGHT, 33 SURVIVED and 2 not built (the machine's disk filled). The last run's 19 survivors are all closed
  (caught, or the term removed); of the 33 new ones 5 are caught by this run's tests, 28 stay open (memory.rs 16,
  implementation.rs 8, layout.rs 2, packed.rs 1, vertex.rs 1).
- Suite at c454dc268: webgl on Mesa 222 passed, OpenGL ES direct 18, recording, gpu and trace 595, webgpu on
  lavapipe 409 passed with the known 3 failed and 4 ignored, shaders 158 and 5 ignored, wasm32 builds exit 0; at
  e26133c72 clippy and fmt exit 0. The lock is fdd7799aac949c0c before and after.

## The thirty-eighth run (2026-12-05): m10 caught, operands and field reads planted, webgpu's 28 closed

- The check's m10 (the `base_mip` addend dropped from webgl `make_view`'s range check) is CAUGHT by a new case of
  `sampled_views_are_whole_textures_of_one_mip_range`: levels 1 and 2 of a two-level texture are `Invalid`
  (gi-r38b: m10 and m11 caught). The recorder's same check, its siblings rm10 and rm11, is CAUGHT too (gi-r38a).
- The condition tool (scratch `cond_operands`) now plants, for each condition touching a changed line (deletions
  included), one plant per term, alternative, operand of each arithmetic expression (each side dropped), and field
  read (a number one above and one below, a bool negated, a field compared for equality with the answer changed);
  a condition of one term is held true and false. Run over the conditions of the last four runs and this one (128
  conditions, 499 rows, 334 code plants of them; the rest are test code or `let` terms): every plant built was CAUGHT
  but those listed open below (gi-r38c, gi-r38d, gi-r38e).
- webgpu's 28 open survivors are closed: caught by new tests (unit_tests/route_choices.rs: zero clears off words,
  a buffer the lead encoder writes destroyed before the submit, waits on submitted read backs, a nested query,
  empty texture writes, texture writes into used textures in each mode, copies between equal formats and twins,
  copies between 3D slices, part of a `stencil8` level read back, whole stencil levels from a buffer, copies into
  textures with gaps where reads keep them, the shadow streams, a packed target's clear, the formats with stencil;
  a sampler paired only with filterable textures; a renamed buffer's bind group checked again, counted by a new
  `group_rechecks` counter), or removed as nothing can tell them apart: the encoder term of `pending` and of
  `destroy` (a use in this serial is in the encoder being recorded), `!multi` in the layout (a multisampled
  texture is never sampled through a sampler), `blocks.is_some()` before `held != format` (decoded blocks are held
  in another format). The browser-only resolve rule became `resolve_draws_from_samples`, stated by a test.
- Real defect fixed: a webgpu texture write of an empty extent with rows lost the device (WebGPU counts bytes for
  the rows of a zero-wide write); it now writes nothing.
- webgl: the bindings fast path (`applied.sets`) is gone, as nothing could see it: every draw walks its units and
  blocks, binding only what differs. The host term of `generate_mips`'s native route is gone. (CORRECTED in the
  thirty-ninth run: this removal was a defect. `generateMipmap` never marked its levels drawn, so the host copy of a
  signed normalised texture kept them stale and read back zeros.) The multisampled copy refuses depth and
  stencil by the `depth_stencil` fact. New checks: a cube viewed as a cube array, capture ranges one byte short and
  one byte past the end and one ending at the buffer's end, ignored 3D layers in copies within one level, and mips
  of `r32float` on a device without OES_texture_float_linear (a new host `make_without`, on Mesa, ANGLE and the
  browser).
- In Chrome (MEASURED, gi-r38e): the check's k06, w06 and w10 are CAUGHT; w07 survives there too.
- Still open: webgpu `within`'s 3D term (wgpu takes a copy between slices of one 3D level that do not overlap;
  a browser's WebGPU refuses one subresource as both ends), `block_until`'s lost term (only the browser waits
  with nothing else to end it), the
  `samples - 1` plant of the resolve rule (lavapipe offers no 2-sample count), webgl's capability term negated in
  `generate_mips` (both routes give the same texels; nothing states which ran), w07 (needs a browser without
  WEBGL_stencil_texturing), k20 (ANGLE on Direct3D 11), n06 (the recorder's summing program).
- cargo-mutants 27.1.0 over this run's code diff (MEASURED, gi-r38e): webgpu 26 caught, 0 missed, 2 unviable;
  webgl 16 caught, 0 missed, 1 unviable.
- Suite at 95fc9405f, from a fresh clone (MEASURED, ARM64, gi-r38f): webgl on Mesa 223 passed, OpenGL ES direct 18,
  recording, gpu and trace 595, webgpu on lavapipe 426 passed with the known 3 failed and 4 ignored, shaders 158
  and 5 ignored; clippy (gpu, nir, wasm32), fmt and the wasm32 builds exit 0. The lock is fdd7799aac949c0c before
  and after. The ANGLE host's `make_without` is not built here (Windows only, INFERRED).

## The thirty-ninth run (2026-12-05): the generate_mips host copy defect fixed, every removal put back and probed

- The defect the check found, fixed in the general way: every route that changes a level on the GPU other than
  through the host copy (a pass, `generateMipmap`) now calls `changed_on_gpu`, which marks those levels, so
  `host_current` reads them back by draws before the host copy is read; levels replaced whole lose their minimum
  mark (GL ES 3.0 2.1.6.2: GPU writes give no -128). `generate_mipmap_equals_the_draws` takes `rgba8snorm`,
  `rg8snorm` and `r8snorm` (each generated level equals the draws), and states the `generateMipmap` calls by a new
  `generate_mipmap_calls` count. The check's h01 (the host term put back) and the removal (h02) are both CAUGHT.
- Siblings: copies, buffer copies and writes into a kept texture go through its host copy; a new check reads one
  back after each route (`host_copies_follow_every_route_that_changes_a_level`); no kept format resolves (signed
  normalised formats take one sample, now stated). webgpu keeps a host copy only of BC blocks, which no pass,
  resolve or mip draw can target; recording has no GPU side.
- `mips_of_one_value_keep_it_where_generate_mipmap_cannot_serve` ran only on Windows: it now runs on Mesa too.
- Every term removed in runs 34 to 38 was put back (restore plants R, 30) with the old and new conditions compared
  at every call (A) and the inputs where they could differ reached (X) (MEASURED, gi-r39b, gi-r39c, gi-r39d). Every
  R and A survives. X is caught (the differing inputs reached, so the agreement holds there) for 17; for webgpu's
  combined-format depth sources, the encoder terms of `pending` and `destroy`, and `!depth` in `drawn_resolve`,
  no test reaches an input where the old and new terms differ.
- The field tool types each field read from the gpu crates' declarations: enums get another variant, bitflags the
  complement, structs every number and bool changed, arrays and Vecs an empty slice, Options none. Over the
  conditions changed since the thirty-third run: 79 field reads, each with a row of its own type CAUGHT (MEASURED);
  110 rows did not build, every one a candidate of another type for a field name declared with several, or a row
  of the old tool, on a read whose own row is caught. The surviving rows: `samples - 1` (lavapipe has no 2-sample
  count), and four first-field-only struct rows replaced by the every-field rows, which are caught.
- w07 is CAUGHT in Chrome with WEBGL_stencil_texturing switched off (unplanted 3 passed; planted 3 failed).
- cargo-mutants 27.1.0 over this run's webgl code diff: 21 caught, 0 missed (MEASURED, gi-r39d). The first run's 2
  misses are closed: a level 1 cleared whole by a pass, and the generated levels' mask by subtraction.
- Suite at bedec9e67, from a fresh clone (MEASURED, ARM64, gi-r39d): webgl on Mesa 226 passed, OpenGL ES direct 18,
  recording, gpu and trace 595, webgpu on lavapipe 426 passed with the known 3 failed and 4 ignored, shaders 158
  and 5 ignored; clippy (gpu, nir, shaders, recording, wasm32) and the wasm32 builds exit 0. The lock is
  fdd7799aac949c0c before and after.

## The fortieth run (2026-12-06): every target judged by its own load op, index plants added

- The check's c07 (webgl `begin_pass` judging every target by the first target's load op) is CAUGHT by a new check,
  `each_target_of_a_pass_is_replaced_by_its_own_load_op` (two passes of two and three targets whose load ops
  differ; a cleared `rgba8snorm` target reads the clear, a loaded one keeps its bytes, and a loaded target that may
  still hold -128 is refused). Its last-slot twin c07L is caught too (MEASURED, gi-r40b, fresh clone 03078cdd6).
- The plant tool now plants indexes: `index_plants` (scratch) replaces each index, each `.get(i)` and each loop
  or closure index by the first and the last value. Over the statements changed since the thirty-third run:
  164 index sites, 40 in code, all planted; 38 caught, 3 did not build (borrows), and the 3 survivors are caught by
  new tests (a recorder stencil test in every stencil format, a capture whose two targets have different strides,
  and webgpu's format table by hand). The audit of every loop over targets, colours, views, layers, levels and
  slices in crates/gpu: 290 code plants (MEASURED, gi-r40b).
- New tests for indexes and loops of two or more with differing values: draws use every level and layer of a view,
  a draw reads no level of a view it writes, one subresource attached twice among three, the blend rule target by
  target, each colour target keeps its own load op (pass tracker), clears by draw among three targets of
  different formats (webgpu), depth in every depth format, signed and unsigned fitting, indexed occlusion halves.
- Real defect found and fixed: webgpu destroyed a texture at once while the lead encoder still copied into it; the
  submit then failed. `destroy` now waits for the submit (`a_texture_written_ahead_and_destroyed_before_the_submit`).
- Removals: webgpu's separate refusal of a copy between a combined depth-stencil format and another is gone, as
  `DepthSource::of` and the stencil arm refuse every such copy (`copies_between_a_combined_format_and_another_lose_the_device`);
  the restored W4 arms are now CAUGHT. The native copy takes every aspect. W13 (`!depth` in `drawn_resolve`) is
  stated by `depth_formats_take_depth_uses_only` over all 6 depth formats. W9 and W10 (the encoder term of
  `pending`) are equivalent (READ): every call that sets `used_in` to the serial records into the main encoder in
  the same call, and only `submit` takes that encoder, moving to the next serial, so "used in this serial" never
  holds while no encoder records. The added arm W4D (a depth-only source into a combined destination) is equivalent:
  the stencil arm refuses any other source into a combined format, so the device is lost either way.
- cargo-mutants 27.1.0 over the run's webgpu code diff: 3 caught, 0 missed (MEASURED, gi-r40e).
- Suite at 379de7683, fresh clone (MEASURED, ARM64, gi-r40e): webgl on Mesa 228 passed, OpenGL ES direct 18,
  recording, gpu and trace 603, webgpu on lavapipe 430 passed with the known 3 failed and 4 ignored, shaders 158
  and 5 ignored; clippy (gpu, nir, shaders, recording, wasm32) and the wasm32 builds exit 0.
- Open: recording's older guard-term list keeps 59 survivors (draw.rs, recorder.rs, program.rs, texel.rs,
  compute.rs); gpu core's `sum == 0` (n06); 7 index plants in the occlusion counter's pool and the pass tracker's
  store op; webgl's index audit 39 (host.rs decoders, copy loops); webgl's whole guard-term list.

## The forty-first run (2026-12-06): the check's c08 and G8 caught, every index read planted

- His main e51fe2498 was already merged (an ancestor of the tip); his 38 interface files are byte-identical
  (MEASURED). No package naming crates/processor-cores is on this branch, so nothing was removed.
- c08 (webgl `begin_pass` judging a level's slices by level 0): new check
  `a_cleared_slice_replaces_only_a_level_of_one_slice` (a 2x2x2 `rgba8snorm` 3D texture of two levels:
  level 1's one slice cleared reads the clear; slice 0 of level 0 cleared leaves slice 1's -128, whose read
  is refused). c08 and its neighbour c08n (level + 1) are CAUGHT on the whole webgl suite (MEASURED, fresh
  clones of 364b07520 and 7d51ee9e5).
- G8 (webgpu's stencil-copy refusal): `copies_between_a_combined_format_and_another_lose_the_device` now
  copies into `stencil8` from both combined formats and `r8uint`; G8 is CAUGHT (same two clones).
- Siblings: the index tool now plants every READ of a level, layer, slice or sample index by name (mip,
  base_mip, level, layer, base_layer, slice, depth_slice, sample, face, origin z, and their kin) as the
  index times 0 and the index plus 1. Over every gpu file but Metal: 515 sites, 1,030 plants, all run.
  First pass: webgpu 236 (185 caught, 27 survived, 24 did not build), webgl 360 (229, 109, 22), recording
  364 (243, 69, 52), gpu core 58 (39, 15, 4), trace 12 (10, 2). Plants on an integer `Option` were run
  again through `map`; the level-of-detail enum was planted by hand as a float. The rest that did not
  build are no index: the mip filter, depth values named z, shader IR handles and enums, per-face stencil
  states, a level size array.
- New tests (shared suite unless named): views read from their own first level and layer; a pass on a
  3D slice changes that slice alone; per-face stencil references and masks (run on a recorder with
  `STENCIL_PER_FACE`); the pass tracker at a level, layer and slice, fitted or not; 16-bit packed
  formats drawn at a level, layer and slice; the occlusion counter on pooled targets of two sizes, with
  alpha to coverage, and a count summed partly on the GPU and partly read back; recording rules for the
  level and layer a draw reads and uses and for a pass's resolve and depth targets in use; webgl's
  per-level smallest-value mark.
- Old survivors closed: n06 (end_into's sum term) CAUGHT; the counter's pooled-target indexes O382,
  O531, O662 and the alpha-to-coverage slot O505 CAUGHT. R9 was equivalent (a replaced attachment
  discarded by the front is never copied back), so the override is removed: the front's store op is
  taken.
- At the tip, survivors of index plants left: webgl 95 (host.rs's level clamps, copy and mip routes),
  webgpu 21 (memory.rs copies, blocks.rs, the resolve into a packed target, a packed copy), recording 13
  outside the test-only sequence.rs, gpu core 6 (the counter's depth copy at a level or layer,
  defaults.rs:116, passes_methods.rs:483), trace 0. Read as equivalent: recording's resolve and depth
  attachment slice times 0 (always slice 0), the TEXTURE_VIEWS mip-range list plus 1 (equality kept),
  the resolve source's level times 0 (one level when multisampled), webgpu's zeroed block levels
  (blocks.rs:54), webgl host.rs's clamps of a region to its level (only a region past the level, which
  loses the device, reaches them).
- cargo-mutants 27.1.0 over the run's code diff (passes_methods.rs): 1 caught, 0 missed (MEASURED).
- Suite at 7d51ee9e5, fresh clone (MEASURED, ARM64): webgl on Mesa 236 passed, OpenGL ES direct 18,
  recording, gpu and trace 625, webgpu on lavapipe 436 passed with the known 3 failed and 4 ignored,
  shaders 158 and 5 ignored; clippy (gpu, nir, shaders, recording, wasm32), fmt and the wasm32 builds
  exit 0; Cargo.lock 526bc57ac86a7d02 unchanged.
- Open, in order: webgl's 95 index survivors, webgpu's 21, recording's 13, gpu core's 6; k20 (ANGLE on
  Direct3D 11); k06, w06, w10 and w07 (caught in Chrome only); recording's older guard-term 59; webgl's
  whole guard-term list.

## The forty-second run (2026-12-06): the check's P6 caught, the pass slots planted, index survivors cut

- His main e51fe2498 was already an ancestor of the tip; his interface files are byte-identical (MEASURED). No
  package naming crates/processor-cores is on this branch.
- P6 (`open_pass` recording a fitted resolve temporary in colour slot 0): new test
  `a_fitted_resolve_in_slot_one_holds_its_own_resolved_clear` (slot 0 4x4 with a 4x4 resolve target cleared red,
  slot 1 2x2 with a 2x2 resolve target cleared green: 16 red, 4 green). P6 is CAUGHT on fresh clones of
  dbfdeb050 and a1bda8d66 (MEASURED).
- Siblings, every per-slot array of the pass code planted with its index as 0: passes_methods.rs 10 (the clear's
  slot, the copy-back and resolve slots in `close`, the load, store, replacement, view and resolve slots in
  `open_pass`), the counter's binding slots, recording's attachment and blend slots (3), webgpu's target and
  clear slots (3), webgl's draw buffers, pass resolves and blend targets (3): 20 plants, 20 CAUGHT (new tests:
  the counter counting a draw with its slot 1 set; a pass resolving from colour slot 1; a target keeping its own
  write mask beside a BGRX one).
- Index survivors of the forty-first run, each planted again on fresh clones (dbfdeb050, a0e4d1613, a1bda8d66):
  - recording 13: 8 CAUGHT; 2 removed (the resolve source's level and layer, reached by nothing: a resolve's
    source is multisampled, so one level and one layer, recorder.rs refuses any other); 3 equivalent (READ: the
    literal slice 0 of a resolve and a depth attachment times 0; the TEXTURE_VIEWS mip-range base plus 1 keeps
    every equality the check compares).
  - gpu core 6: 5 CAUGHT (the counter's depth copy at level 1 of layer 1; mips of a cube without texture views
    read from the level above); 1 removed (`copy_samples`' destination slice, always 0: both are multisampled).
  - webgpu 21: 15 CAUGHT; 6 equivalent (READ: memory.rs 607/609 are the uniform arena's byte size, no index, and
    a larger arena or the redundant `max(slice)` changes nothing a caller sees; blocks.rs:54 sizes the zero
    blocks of a level larger, and their length is never read; fill.rs:619 only matches `Some` against `None`).
  - webgl 95: 22 CAUGHT; 10 equivalent (READ: host.rs 46, 63, 121, 131 bound a region by its level, which only a
    region past the level, losing the device, reaches; host.rs:110 lays the host copy's levels out larger, read
    and written through the same offsets; the pass size at 4420 only bounds the scissor handed to GL, which clips
    it itself; `own_framebuffer`'s view level and layer, 2155 and 2157, are never read: `framebuffer` attaches the
    key's); 63 open: the twins' whole copies (1592-1655), the pixel-buffer copy (1710, no float blits on Mesa),
    `bind_source` (2398-2401), the stencil draws (2534, 2558, 2650, 2651), the host copy's refresh and reads
    (2721, 2801-2804, 6194, 6198, 6323, host.rs 148, 192), the decoded blocks' upload (2872-2943), the
    signed-normalised minimum marks (5982-6001), `copy_texture_held`'s draw test (6055), depth.rs:297.
- New shared tests (recording, webgpu and webgl run them): texture writes at a level and layer on every write route
  (`rgba8unorm`, `rgba8snorm`, `rgb32float`, `rgb9e5ufloat`); copies within one subresource at level 1 of layer 1;
  copies between subresources and through buffers per format route; copies into one-layer levels and cube faces;
  buffer and texture copies at 3D slices and array layers (`rgba8unorm`, `b5g6r5unorm`, `rgba8snorm`); a pass
  resolving into a level and layer; packed resolves at a level and layer, read back and loaded, and one whose
  average is off the format's steps; a signed-normalised level drawn into, read back, copied out and copied on.
  Recording: loads and samples at a view's own level and 3D slice; per-sample varyings at each sample's position;
  dispatches numbered along z; a 3D copy's overlap by slice; a resolve into a level and layer; a replayed pass on
  a 3D slice. webgpu: BC copies from level 1 of layers 1 and 2; a 3D decoded texture's every slice.
- cargo-mutants 27.1.0 over the run's code diff (passes_methods.rs, recorder.rs), fresh clone of a0e4d1613: 3
  caught, 0 missed (MEASURED).
- Suite at a1bda8d66, fresh clone (MEASURED, ARM64): webgl on Mesa 245 passed, OpenGL ES direct 18, recording,
  gpu and trace 661, webgpu on lavapipe 445 passed with the known 3 failed and 4 ignored, shaders 158 and 5
  ignored; clippy (gpu, nir, shaders, recording, wasm32), fmt and the wasm32 builds exit 0; Cargo.lock
  526bc57ac86a7d02 unchanged.
- Open, in order: webgl's 63; k20 (ANGLE on Direct3D 11); k06, w06, w10 and w07 (caught in Chrome only);
  recording's older guard-term 59; webgl's whole guard-term list. n06 is reached only where the counter sums on
  the GPU, which needs workgroup memory the recorder lacks; it is caught on webgpu.

## SECURITY

CORRECTED in the seventh run: every count below is by the track's one counting method, used from now on: lines of
`.rs` files under each crate folder that match the whole word `unsafe` and are not comment lines (after leading blanks
they do not start with `//`); attribute lines, strings and `reason =` lines count, so `unsafe_code` does not match
and `#[unsafe(no_mangle)]` does (scratch graphics-implementations/tools/count-unsafe.sh). The root manifest's command
that the runs before used leaves attribute lines out, so it missed webgl's `#[unsafe(no_mangle)]`
(examples/browser.rs) and opengl's (src/screen.rs:591): its 733 and 731 were 735 and 733. MEASURED with the one method:

| crate | graphics-layout 97e1daafe | GI1 9843ce0ce | third run 1282b3928 | fourth to sixth runs (948af1837, 221883a43) | seventh run (a9ddff2f4, 9fba25913, 42d75efa2, 58cc43187) |
|---|---|---|---|---|---|
| gpu (interface and shared code) | 0 | 0 | 0 | 0 | 0 |
| gpu-test / conformance, recording, trace | 0 | 0 | 0 | 0 | 0 |
| gpu-webgpu | 19 | 19 | 19 | 19 | 19 |
| gpu-webgl | 161 | 161 | 161 | 159 | 159 |
| shaders | 71 | 71 | 71 | 71 | 71 |
| shader-converters | 5 | 5 | 5 | 5 | 5 |
| nir | 113 | 113 | 113 | 113 | 113 |
| opengl | 354 | 354 | 354 | 354 | 354 |
| test-window | 12 | 12 | 12 | 12 | 12 |
| total | 735 | 735 | 735 | 733 | 733 |

- Marked exceptions in crates with their own deny table: shader-converters linked 5, test-window appkit 8 and win32 4.
  No marked exception is written by this track (ruling of 2026-11-25); none added in any run.
- The fourth run's two fewer webgl lines are the ANGLE-only `impl Traced<Gl>`, removed with it.
- New dependencies, by run: third run none from outside the workspace (wcontainers-volatile-bytes in gpu, webgpu and
  conformance; byte-sink and byte-source in webgpu and conformance); fourth run bytemuck (already in the lock through
  webgpu) as a webgl dev-dependency, and the trace crate uses postcard, serde and naga as webgl did; sixth run none
  (wcontainers-graphics-test, already a Windows dev-dependency of webgpu, on every native target); seventh run none
  (nir takes the blake3 it already had with its `no_neon` feature on ARM64; Cargo.lock unchanged, MEASURED by hash
  before and after the build on both machines); eighth run none (the `no_neon` feature dropped; nir's build script
  calls nm, objcopy and ar from the toolchain, no new crate). Unsafe lines at 9034444b8: the same 733 (gpu-webgpu 19,
  gpu-webgl 159, shaders 71, shader-converters 5, nir 113, opengl 354, test-window 12, the rest 0).
- Ninth run (8e20476d8, ad62381ac): the track's crates hold the same 733 (MEASURED with count-unsafe.sh at afe71ff74
  and ad62381ac). Brought in with the Metal back end, not written here: crates/metal/implementation/direct 44 lines,
  its `unsafe` blocks under 37 `#[expect(unsafe_code, reason)]` marks in a crate whose own table denies unsafe code
  (an outside API's `implementation/direct`, the place the rules allow); crates/gpu/implementation/metal 0. No new
  outside crate (Cargo.lock: the four Metal workspace packages only).
- No hostile-guest suite exists, so none was run in any run (the thread-test design review is still owed to the owner).
- Tenth run (24c372f21 to d0f51528a): gpu-webgl 159 to 0 lines (MEASURED with count-unsafe.sh at d19c23829 and
  d0f51528a); the track's total 733 to 574. No marked exception written here. Brought in with the API track's crates,
  not written here: egl-direct 56 lines under 39 marks and opengl-es-direct 474 under 318, each in a crate whose own
  table denies unsafe code (an outside API's `implementation/direct`). New dependencies: the five workspace crates
  wcontainers-egl, -egl-direct, -opengl-es, -opengl-es-direct, -opengl-es-conformance (libloading 0.8.9 through
  egl-direct, already in the lock); webgl dropped glow and khronos-egl. No hostile-guest suite exists, none was run.
- Eleventh run (8570ccee4 to 383cea56b): nir 113 to 56 lines (src/mesa.rs 52 and src/direct.rs 5 to 0; the corpus
  tests' llvmpipe.rs 39 and lavapipe.rs 17 left), MEASURED with count-unsafe.sh at 7e53ee79e and 383cea56b; the
  track's total 574 to 517 (webgpu 19, shaders 71, shader-converters 5, nir 56, opengl 354, test-window 12, the
  rest 0). No marked exception written here. Brought in, not written here: crates/mesa-compiler/implementation/direct
  49 lines under 48 `#[expect(unsafe_code, reason)]` marks, in a crate whose own table denies unsafe code (an
  outside API's `implementation/direct`); crates/mesa-compiler 0. Closed on our side: enumerations from the C bridge
  read with no range check (every one now a checked conversion, hostile test tests/hostile_compiler.rs, 7 passing on
  both machines). New dependencies: the workspace crates wcontainers-mesa-compiler and -direct only (no outside
  crate; Cargo.lock hash 7c2859246daceed2 before and after every job). The SAMPLES_PASSED finding stays as part A
  recorded it (counted, refusals unwind); its hostile test through st/mesa waits with opengl on AC8. No
  hostile-guest suite exists, none was run.
- Twelfth and thirteenth runs (d6ddfef3a to 93ad9bfa6): the track's crates hold the same 517 lines (MEASURED with
  count-unsafe.sh at 6a001c3ed and 93ad9bfa6: webgpu 19, shaders 71, shader-converters 5, nir 56 (corpus
  llvmpipe.rs 39, lavapipe.rs 17), opengl 354, test-window 12, the rest 0). No marked exception written here.
  Brought in, not written here: crates/mesa-compiler/implementation/direct 48 to 36 lines, each under its own
  `#[expect(unsafe_code, reason)]` (36 marks), in a crate whose own table denies unsafe code; crates/mesa-compiler 0.
  New dependencies: none (Cargo.lock hash a13195fd6d21d7bc before and after every job on both machines; the page
  harness's wasm-bindgen-cli, playwright-core and Chromium are tools on the machines, not in the lock). No
  hostile-guest suite exists, none was run.
- Fourteenth run (1bd5577bc to 17faff388): the track's crates hold the same 517 lines (MEASURED with count-unsafe.sh
  at 1873c5569 and 1bd5577bc, and unchanged in the later commits, which touch only webgl's library (0 lines) and the
  API track's crates: webgpu 19, shaders 71, shader-converters 5, nir 56 (corpus llvmpipe.rs 39, lavapipe.rs 17),
  opengl 354, test-window 12, the rest 0). Every one of the 107 lines of webgpu, shaders, test-window and
  shader-converters is written with its outside API and what it waits on (NEEDED-FROM-API-CRATES.md); none could move,
  since no API crate for those APIs exists. No marked exception written here. Brought in, not written here:
  crates/mesa-compiler/implementation/direct 37 to 67 lines naming `unsafe` (66 in implementation.rs, 1 in its
  Cargo.toml's deny table), 66 `#[expect(unsafe_code, reason)]` marks, in a crate whose own table denies unsafe code;
  crates/opengl-es/implementation/webgl 0 (its browser wait is a wasm-bindgen `suspending` import, no `unsafe`).
  New dependencies: none from outside the workspace (Cargo.lock: one edge, opengl-es-webgl to opengl-es-conformance;
  hash ee279c2c1aa4481c on both machines). No hostile-guest suite exists, none was run.
- Fifteenth run (2cc5a8bd5 to f2152bc7a): opengl 354 to 306 (e2d978f32) to 271 lines (441ef6514), MEASURED with
  count-unsafe.sh at each; the track's total 517 to 469 to 434 (webgpu 19, shaders 71, shader-converters 5, nir 56,
  opengl 271, test-window 12, the rest 0). The new modules (driver.rs, states.rs, resources.rs, guest.rs, pipe.rs)
  hold none and check under `forbid`. No marked exception written here. Brought in, not written here: crates/gallium
  (0 lines) and crates/mesa-compiler at origin 33eb398e1 (its direct crate: 66 to 35 lines of .rs naming `unsafe`, 34
  `#[expect(unsafe_code, reason)]` marks, in a crate whose own table denies unsafe code). New dependencies: none from outside the workspace (Cargo.lock: the
  wcontainers-gallium package and opengl's edges to it and to wcontainers-mesa-compiler; 85577b9eeb628013 on both
  machines). No hostile-guest suite exists, none was run.
- Sixteenth run (5f84882b8 to 025bbc980): opengl 271 to 261 lines (911ec2938), MEASURED with count-unsafe.sh at
  0f60a2f97, 082bfc000, f7dc236fa, c681baecb and 911ec2938; the track's total 434 to 424 (webgpu 19, shaders 71,
  shader-converters 5, nir 56, opengl 261, test-window 12, the rest 0). No marked exception written here. Brought in,
  not written here: crates/gallium/implementation/direct 4 lines under 4 marks, crates/mesa-compiler/implementation/
  direct 34 under 34 (ff4b6fa2d); with the Direct3D merge, each in a crate whose own table denies unsafe code:
  direct3d-11 direct 4,148 lines (367 marks), direct3d-12 direct 470 (28), DXGI direct 1,526 (134), COM direct 41
  (22), d3dcommon direct 29 (3); the fronts moved unchanged (direct3d-12 translated 495, directx 1,054, as before the
  move). New dependencies: none from outside the workspace beyond what the merged API crates already carried
  (Cargo.lock 0f50904f49f90483 on both machines). No hostile-guest suite exists, none was run.
- Nineteenth run (f55d7a712 to 826e17be8): the track's crates hold the same 424 lines (MEASURED with count-unsafe.sh
  at e5912688d and 4edcadfc8: webgpu 19, shaders 71, shader-converters 5, nir 56, opengl 261, test-window 12, the rest
  0; the run's diff adds no line naming `unsafe`; queries.rs holds none). No marked exception written here. New
  dependencies: none (the merged lock's new packages are the owner's verus crates). Tools on the machines only:
  cargo-mutants 27.1.0. No hostile-guest suite exists, none was run.
- Twentieth run (921b864e7 to 53ba45db9): the same 424 lines (MEASURED with count-unsafe.sh at 0f2efa713 and
  53ba45db9: webgpu 19, shaders 71, shader-converters 5, nir 56, opengl 261, test-window 12, the rest 0); the run's
  code adds no line naming `unsafe` (streams.rs and bound.rs hold none); no marked exception written here; no new
  dependency (the lock unchanged). Tools on the machine only: cargo-mutants 27.1.0, wasm-bindgen-cli 0.2.130,
  playwright-core 1.55.0 under /work/target, deleted at the end. No hostile-guest suite exists, none was run.
- Twenty-first run (0876c69df to ede461a44): the same 424 lines (MEASURED with count-unsafe.sh at 6637818d5 and
  ede461a44: webgpu 19, shaders 71, shader-converters 5, nir 56, opengl 261, test-window 12, the rest 0); the run's
  .rs diff adds no line naming `unsafe` (the naga patch is one condition); no marked exception written; no new
  dependency (no manifest or lock changed by the run's commits). Tools on the machine only: wasm-bindgen-cli
  0.2.130, playwright-core 1.55.0, deleted at the end. No hostile-guest suite exists, none was run.
- Twenty-second run (ab5e608d4 to b9c45df23): the same 424 lines (MEASURED with count-unsafe.sh at 1814f5de6 and
  b9c45df23: webgpu 19, shaders 71, shader-converters 5, nir 56, opengl 261, test-window 12, the rest 0; BLOCK 0);
  the run's .rs diff adds no line naming `unsafe`; no marked exception written; no new dependency (no manifest or
  lock changed). Tools on the machine only: wasm-bindgen-cli 0.2.130, playwright-core 1.55.0, the linter build,
  deleted at the end. No hostile-guest suite exists, none was run.
- Twenty-third run (ca88169c1 to f1d1ee86e): the same 424 lines (MEASURED with count-unsafe.sh at 021c5f8ef and f1d1ee86e:
  webgpu 19, shaders 71, shader-converters 5, nir 56, opengl 261, test-window 12, the rest 0; BLOCK 0); the run's .rs
  diff adds no line naming `unsafe`; no marked exception written; no new dependency (Cargo.lock drops webgpu's and the
  conformance suite's edges to byte-sink, byte-source and volatile-bytes, and the kernel's to vstd as cargo
  regenerates the owner's main). Tools on the machine only: wasm-bindgen-cli 0.2.130, playwright-core 1.55.0, the linter
  build, deleted at the end. No hostile-guest suite exists, none was run.
- Twenty-fifth run (6d317965f to 29ce64f5b): the same 424 lines (MEASURED with count-unsafe.sh at 6d317965f and
  29ce64f5b: webgpu 19, shaders 71, shader-converters 5, nir 56, opengl 261, test-window 12, the rest 0; BLOCK 0); the
  run's diff adds no line naming `unsafe`; no marked exception written; no new dependency (the lock unchanged). The
  arena bound is a cross-buffer guard: every path to it is tested and planted. Tools on the machine only: cargo-mutants
  27.1.0, wasm-bindgen-cli 0.2.130, playwright-core 1.55.0, deleted at the end. No hostile-guest suite exists, none was
  run.
- Twenty-sixth run (cdcbbc324 to b25c9ee18): the same 424 lines (MEASURED with count-unsafe.sh at cdcbbc324 and
  b25c9ee18: webgpu 19, shaders 71, shader-converters 5, nir 56, opengl 261, test-window 12, the rest 0; BLOCK 0); the
  run's .rs diff adds no line naming `unsafe`; no marked exception written; no new dependency (the lock unchanged).
  The arena guard is now stated for every path, every held format and aspect, and the allocator itself. Tools on the
  machine only: cargo-mutants 27.1.0, deleted at the end. No hostile-guest suite exists, none was run.
- Twenty-seventh run (b02d92eb0 to the record): the same 424 lines (MEASURED with count-unsafe.sh at 4684b7370 and
  112ba679a: webgpu 19, shaders 71, shader-converters 5, nir 56, opengl 261, test-window 12, the rest 0; BLOCK 0); the
  run's .rs diff adds no line naming `unsafe`; no marked exception written; no new dependency (the lock changes only by
  his main's merge). Tools on the machine only: cargo-mutants 27.1.0, the linter build, deleted at the end. No
  hostile-guest suite exists, none was run.
- Twenty-ninth run (41b0aed21 to 025ffd9c8): the same 424 lines (MEASURED with count-unsafe.sh at 8f02d7ed5 and
  025ffd9c8: webgpu 19, shaders 71, shader-converters 5, nir 56, opengl 261, test-window 12, the rest 0; BLOCK 0); the
  run's .rs diff adds no line naming `unsafe`; no marked exception written; no new dependency (the lock unchanged).
  Tools on the machine only: cargo-mutants 27.1.0, the linter build, deleted at the end. No hostile-guest suite
  exists, none was run.
- Thirtieth run (5005afee2 to the record): the same 424 lines (MEASURED with count-unsafe.sh at b3d3eba29 and
  bcfb19d79: webgpu 19, shaders 71, shader-converters 5, nir 56, opengl 261, test-window 12, the rest 0; BLOCK 0); the
  run's .rs diff adds no line naming `unsafe`; no marked exception written; no new dependency (the lock unchanged).
  Tools on the machine only: cargo-mutants 27.1.0, the linter build, deleted at the end. No hostile-guest suite
  exists, none was run.
- Thirty-first run (e33d42785 to the record): the same 424 lines (MEASURED with count-unsafe.sh at 270c4c439 and
  3fa398d08: webgpu 19, shaders 71, shader-converters 5, nir 56, opengl 261, test-window 12, the rest 0; BLOCK 0); the
  run's .rs diff adds no line naming `unsafe`; no marked exception written; no new dependency (the lock unchanged).
  Tools on the machine only: cargo-mutants 27.1.0, wasm-bindgen-cli, playwright-core, the linter build, deleted at the
  end. No hostile-guest suite exists, none was run.
- Thirty-second run (222b6c410 to the record): the same 424 lines (MEASURED with count-unsafe.sh at 3106a072e and
  996ed318d, and 907a16442 changes comments only: webgpu 19, shaders 71, shader-converters 5, nir 56, opengl 261, test-window 12, the rest 0; BLOCK 0); the
  run's .rs diff adds no line naming `unsafe`; no marked exception written; no new dependency (the lock unchanged).
  Tools on the machine only: cargo-mutants 27.1.0, wasm-bindgen-cli, playwright-core, the linter build, deleted at the
  end. No hostile-guest suite exists, none was run.
- Thirty-third run (2c1048304 to the record): the same 424 lines (MEASURED on `git archive` exports of 7bbf55a5d and
  1a0d2b1ed, comments and strings stripped: webgpu 19, shaders 71, shader-converters 5, nir 56, opengl 261,
  test-window 12, the rest 0); the run's .rs diff adds no line naming `unsafe`; no marked exception written; no new
  dependency (the lock fdd7799aac949c0c before and after). Tools on the machine only, deleted at the end. No
  hostile-guest suite exists, none was run.
- Thirty-fourth run (f9b7251e0 to the record): the same 424 lines (MEASURED on `git archive` exports of e8ddad694
  and e962fc18f, comments and strings stripped: webgpu 19, shaders 71, shader-converters 5, nir 56, opengl 261,
  test-window 12, the rest 0); the run's .rs diff adds no line naming `unsafe`; no marked exception written; no new
  dependency (the lock fdd7799aac949c0c before and after; recording gained a test target only). Tools on the
  machine only (cargo-mutants 27.1.0, wasm-bindgen-cli, playwright-core, the linter build, the guard-terms tool),
  deleted at the end. No hostile-guest suite exists, none was run.
- Thirty-fifth run (4360730c4 to the record): the same 424 lines in the track's crates (MEASURED on `git archive`
  exports of 59ec3ed99 and 081b018c2, comments and strings stripped: webgpu 19, shaders 71, shader-converters 5, nir
  56, opengl 261, test-window 12, the rest 0). The run's own .rs diff adds no line naming `unsafe`; the 4 such lines
  in the branch diff are his merged volatile-bytes code. No marked exception written; no new dependency (the lock
  fdd7799aac949c0c before and after). No hostile-guest suite exists, none was run.
- Thirty-sixth run (3a8d23a12 to the record): the same 424 lines in the track's crates (MEASURED on `git archive`
  exports of a15e92308 and 110282e23, comments and strings stripped: webgpu 19, shaders 71, shader-converters 5, nir
  56, opengl 261, test-window 12, the rest 0); the run's .rs diff adds no line naming `unsafe`; no marked exception
  written; no new dependency (the lock fdd7799aac949c0c before and after). Tools on the machine only (cargo-mutants
  27.1.0, wasm-bindgen-cli, playwright-core, the guard-terms tool), deleted at the end. No hostile-guest suite
  exists, none was run.
- Thirty-seventh run (2efe1db6b to the record): the same 424 lines in the track's crates (MEASURED on `git archive`
  exports of c33dcb461 and e26133c72, comments and strings stripped); the run's .rs diff adds no line naming
  `unsafe`; no marked exception written; no new dependency (the lock fdd7799aac949c0c before and after). No
  hostile-guest suite exists, none was run.
- Thirty-eighth run: the same 424 lines in the track's crates; the run's .rs diff adds no line naming `unsafe`; no
  marked exception written; no new dependency (the lock fdd7799aac949c0c before and after). Tools on the machine
  only (cargo-mutants 27.1.0, wasm-bindgen-cli, playwright-core, the condition tool), deleted at the end. No
  hostile-guest suite exists, none was run.
- Thirty-ninth run (019810ac8 to the record): the same 424 lines in the track's crates (MEASURED with
  count-unsafe.sh at 16a33f3fc and bedec9e67: webgpu 19, shaders 71, shader-converters 5, nir 56, opengl 261,
  test-window 12, the rest 0; BLOCK 0); the run's .rs diff adds no line naming `unsafe`; no marked exception
  written; no new dependency (the lock and manifests unchanged). Tools on the machine only (cargo-mutants 27.1.0,
  wasm-bindgen-cli, playwright-core, the condition tool), deleted at the end. No hostile-guest suite exists, none
  was run.
- Fortieth run (e2fbcd17b to the record): the same 424 lines in the track's crates (MEASURED with count-unsafe.sh
  at ea2e99d51 and 88318f569: webgpu 19, shaders 71, shader-converters 5, nir 56, opengl 261, test-window 12, the
  rest 0; BLOCK 0); the run's .rs diff adds no line naming `unsafe`; no marked exception written; no new
  dependency of the track (the lock changed only by his main's merges). Tools on the machine only (cargo-mutants
  27.1.0, the condition and index tools), deleted at the end. No hostile-guest suite exists, none was run.

## The forty-fourth run (2026-12-06): webgl's 63 index survivors, the check's Q5

- His main e51fe2498 is an ancestor of the tip; his 38 interface files are byte-identical (MEASURED). Nothing on
  the branch names crates/processor-cores.
- Q5 (`open_pass` fitting ignoring a resolve target's size): new test
  `a_resolve_target_alone_smaller_than_the_pass_holds_the_resolved_clear` (4x4 target, 4 samples, 2x2 resolve
  target, cleared red: 4 red texels, fitting counted once). Siblings S1, S3, S4, S5 planted: 5 of 5 CAUGHT. S2
  (the depth target chained into the common area a second time) is removed: the pass's size already starts from
  the depth target's (new test `a_smaller_depth_target_bounds_the_pass_and_the_colour_copies`).
- webgl's 63 open index plants, on a fresh clone of 0e0ccbd05 (MEASURED): 13 gone with their code, 43 CAUGHT,
  7 survive, all equivalent.
  - Removed as reached by nothing: the host copy's clamp of a region to its level (host.rs 148, 192), because
    every texture region is now checked against its level when the call names it (`fits`, `placed`: a level
    the texture has, a corner on the block grid, blocks, rows and layers inside the level; else the device is
    lost with the rule); `bind_source`'s cached level range (2398-2401), now set at each fetch and recorded for
    the draws after it; the stencil write's source level and layer (2558), its source being the scratch texture
    itself; the minimum mark's reset on a whole-level write (5985, 5988), which the host copy's own check after
    the write already makes; `own_framebuffer`'s view (the check's Z1), `framebuffer` taking textures.
  - Equivalent (each A-next twin at the same place CAUGHT): `fill_stencil_copy`'s level size (1592 x2),
    `copy_whole`'s level extent (1652, 1653) and `stencil_bits`' counted texture size (2650, 2651), each planted
    as level 0's size: a larger size only widens a draw GL clips to the level's framebuffer, or an upload
    `upload_blocks` cuts to the level. depth.rs:297 (the probe's uniform location as 0): the probe program's only
    uniform `z` is at location 0 on Mesa (measured: `uniform z at Some(0)` on every device made).
- New code's plants: 14 index plants of the changed lines (`fits`, `placed`, `bind_source`), 13 CAUGHT; the
  record plants of `bind_source` 2 of 4 CAUGHT. Equivalent: the fetch's maximum level as `mip + 1` (the record
  and GL then agree, and a fetch reads the base level); the record as `(mip + 1, mip)` or `(mip, 0)`, which no
  view's range equals unless it is the truth.
- cargo-mutants 27.1.0 over the run's code diff (webgl implementation.rs and host.rs, passes_methods.rs): 58
  caught, 0 missed, 11 unviable; the one missed at c3288ca1c (a block row's count divided, 4773) is caught at
  0e0ccbd05 by the new `block rows past the level` case.
- Tests changed: a draw after a fetch reads its view's levels (three levels, level 1 fetched twice); signed
  normalised levels drawn at layer or slice 1 of both levels; the region rule named in the log of every refused
  region; the stencil, 24-bit depth, BC and snorm checks of the level and layer.
- Suite at 0e0ccbd05, fresh clone (MEASURED, ARM64): webgl on Mesa 252, OpenGL ES direct 18, recording, gpu and
  trace 669, webgpu on lavapipe 447 passed with the known 3 failed and 4 ignored, shaders 158 and 5 ignored;
  clippy, fmt and the wasm32 builds exit 0; Cargo.lock unchanged.

## The forty-fifth run (2026-12-07): his volatile-bytes rule followed, the check's N02 and N11 caught, recording's 59

- His main 18bee0e91 merged (29bc40d82, a clean merge); his 41 interface files are byte-identical at the tip
  (MEASURED, fetched again at the end). His new rule (a condition the caller knows is a `requires`) is followed
  by every graphics call of a changed `VolatileBytes` method, each now asking only for bytes inside the view:
  - `gpu` interface 283, 300 (`write_buffer_from`, `write_texture_from` defaults): the copy is as long as the
    bytes; the count returned before was dropped. 411 (`finish_read_into` default): the copy is as long as `dst`.
  - webgpu memory.rs 664 and 821 (the held reader): no count; 731 (`write_now`) reads `min(left, 4096)` bytes a
    part, where before it asked 4096 and took the count; 1038 (`staging_rows`) is kept inside the bytes by
    `write_texels`' span check; 817 reads the whole; 2256 (`finish_read_into`) cuts a run at the end of `dst`
    and drops one starting past it, as before.
  - shader-converters linked 112: the copy is as long as the allocation (`StandaloneVolatileBytes` is gone).
  - conformance `Drifting` reads and writes exactly what is asked and panics past its end, so a caller breaking
    the requirement fails its test (`a_read_or_write_past_the_end_panics`, `array_reads_and_writes_...`).
  - New webgpu tests: `a_read_back_finished_into_shorter_bytes_fills_them_and_drops_the_rest` (8, 16, 20 bytes
    of 16-byte rows) and `a_texture_write_from_held_bytes_short_of_its_rows_is_refused` (rows 20 apart).
- The check's blocking items: N02 (the block-grid term alone) is CAUGHT by `regions_outside_their_level_lose_the_device`,
  whose two off-grid cases now keep their extent inside the level ([2,0]+[2,4], [0,2]+[4,2]); N11 (read_back_now's
  region check) is CAUGHT by its new `read back now` call. Siblings: webgpu's decoded-block grid terms (WGX, WGY)
  CAUGHT; recording's grid terms are removed, as every format the recorder holds has blocks of one texel (new test
  `every_format_held_has_blocks_of_one_texel`).
- Non-blocking: P1 and P7 CAUGHT by `a_replaced_attachment_takes_the_fronts_store_op_and_is_copied_back_only_when_stored`;
  n06 CAUGHT on webgpu (`the_occlusion_counter_counts_every_sample_that_passes`); k06, w06 and w10 CAUGHT in
  Chrome 155, and w07 in Chrome without WEBGL_stencil_texturing (MEASURED, gi-r45bb). Equivalent, each a plant
  that adds code: W4D (a depth-only source into a combined format: the stencil arm refuses the same input) and r01
  (a skip of textures with no host copy: their `drawn` and `minimum` marks are read only where a host copy is).
  k20 waits on ANGLE on Direct3D 11.
- The browser host lacked 18 shared tests (and this run's 4); all 22 are listed now. One fails in Chrome 155 on
  SwiftShader (MEASURED): `programs_read_a_view_from_its_own_first_level_and_layer`, a `texelFetch` of a unit that
  is also sampled (so its base level is raised) reads 0 at texel (1, 1) of the view's level 0, ANGLE on Vulkan's
  known fault with a raised base level. Open, first in the next list.
- Recording's older guard-term list: 62 plants found again by their text, 7 gone with their code; 59 CAUGHT and the
  last 2 (LogicalAnd, LogicalOr of booleans, which WGSL lowers to branches) CAUGHT by
  `dispatches_combine_booleans_by_logical_operators`. Removed as reached by nothing: the boolean capture arm, the
  second blend source in draws (the recorder now refuses such a program as DUAL_SOURCE_BLEND absent), the return
  out of a continuing block, the matrix term of multiplies, a 3D attachment's layer term, the merging of row
  ranges. New tests in recording: compute (capture limits, two read-only bindings, booleans, vector stores, signed
  captures), rules (indirect arguments' scope and usage, a stream no attribute reads, read-only depth, cube
  sampling refused, a discard in continuing, storage formats, view formats, multisampled copies, aspect copies,
  caps facts) and the shared suite (normalised blend clamps, slope-only and float depth offsets, a depth test with
  no depth aspect, min and max ignoring factors).
- webgl caps: SAMPLE_SHADING needs both sample extensions, RESOLVE exactly for multisampled float formats
  (`resolves`), sample counts as bits (`sample_bits`), each tested.
- cargo-mutants 27.1.0 over the run's code diff (MEASURED): webgpu memory.rs 6 caught 2 unviable; gpu interface 2
  caught; recording recorder.rs 20 caught 7 unviable, compute.rs 4 caught, draw.rs 1 caught, program.rs 1 caught
  3 unviable 1 hang (CAUGHT by a hang); shader-converters linked 3 caught; webgl caps.rs 13 caught 1 unviable.
  The 11 mutants of the suite's own new test functions (a test replaced by nothing passes) are not counted.
- webgl's whole guard-term list (501 plants of code terms at a3b36f812, 3 workers from each end, stopped to hand
  the rest on): 266 run, 116 CAUGHT, 140 SURVIVED, 10 DID NOT BUILD (shader errors); 235 not run (names kept in
  scratch r45/out/webgl-terms/not-run.txt). Survivors by file: shader.rs 60, convert.rs 25, host.rs 24, format.rs
  17, implementation.rs 11, caps.rs 6 (all 6 CAUGHT at 9be822336), state.rs 5, depth.rs 1, platform.rs 1. Most of
  convert.rs's are copy routes a draw takes or not, with the same texels either way.
- Suite at 9be822336, fresh clone (MEASURED, ARM64, gi-r45h): webgl on Mesa 260, OpenGL ES direct 18, recording,
  gpu and trace 706, webgpu on lavapipe 453 passed with the known 3 failed and 4 ignored, shaders 158 and 5
  ignored, shader converters 14; clippy, fmt and the wasm32 check exit 0; Cargo.lock 65f42437ee80278e (his main's)
  unchanged by the run's jobs.
- Open, in order: the Chrome failure above; webgl's 140 guard-term survivors and its 235 terms not run; k20 (ANGLE
  on Direct3D 11); the x86 rerun.

## The forty-sixth run (2026-12-08): his main followed, Chrome's base-level fault fixed, webgl's guard-term list run whole

- His main followed: 17e44aa59 merged by 44d668fad, then fec7cde45 by 5bd7893b6 ("merge his main" both times); every
  owner interface file is byte-identical to fec7cde45. Graphics used none of `narrow`, `ReservedBytes`, `set_length`
  or the reservation crate (READ, `git grep`), so no graphics code changed for them.
- Chrome's failure (`programs_read_a_view_from_its_own_first_level_and_layer`) was the code, not the test: WGSL's
  `textureLoad(t, p, l)` reads level l of the view, the view's first level plus l (GLES 3.0 section 3.8.10 says the
  same of `texelFetch` at a raised base level); ANGLE on Vulkan (SwiftShader) reads another level once the base level
  is raised. The general form now: every unit binds its view's own levels, and each `texelFetch(t, p, l)` becomes a
  nearest `textureLod` at the centre of texel p of level l through `t_load`, a twin uniform of the same texture whose
  unit takes the point sampler. The `_base` uniform route is gone. Chrome 155: 222 passed, 0 failed, with and without
  WEBGL_stencil_texturing (MEASURED, gi-r46d); at the run's last code 229 passed, 0 failed. New shared test
  `loads_read_every_texel_of_every_level_beside_samples` (2D, 2D array and 3D views of non-power-of-two sides, loaded
  and sampled with a sampler whose levels start at 1): plants T1 to T12 CAUGHT on Mesa or in Chrome.
- 16-bit float textures are now kept on the host (`HostCopyKept`): a draw reads a half through the sampler, which made
  a signalling NaN quiet on llvmpipe (MEASURED: 0x7c39 read as 0x7e39), found by the widened shared test
  `typeless_group_copies_keep_every_bit` (every ordered pair of each of Direct3D's eleven plain colour typeless
  groups). A pass, a resolve or `generateMipmap` marks the level drawn; the host copy is read back through the unsigned
  twin before it is read; a partial host write brings a drawn level current first. New shared test
  `writes_into_a_drawn_16_bit_float_level_keep_their_bits`; float blits are probed for 32-bit floats alone.
- check.nonBlocking: Z2 (`sample_bits`' redundant upper bound) removed: counts are taken where they fit a byte
  (`u8::try_from`), with 260, -252 and 512 tested. W4D CAUGHT on lavapipe by the widened
  `copies_between_other_groups_are_refused` (32-bit depth and its combined format, both ways). The off-grid corner with
  an oversized extent is back in `regions_outside_their_level_lose_the_device` as two cases. k06, w06, w10, w07, r01
  and k20 are as the check says (k20 waits on ANGLE on Direct3D 11).
- webgl's guard-term list, run whole: 519 plantable code terms at e54d09ac7, each alone under the whole webgl suite on
  Mesa: 266 CAUGHT, 225 SURVIVED, 28 DID NOT BUILD (shader errors). The 225 survivors (and 16 terms on lines this run
  changed) run again at 7d7d31a78 after this run's tests: 110 CAUGHT, 120 SURVIVED, 1 DID NOT BUILD. 7 of the 120 are on
  code removed since (the copy program's width guard, the partial-write guard). Removed as reached by nothing: the
  shadow rename of load twins, the copy program's width guard, the marks on copies into textures no host copy holds, the resolve's replaced mark, the
  partial write's guards, the origin term of `covers_level`. New tests: format uses per extension, the feature each
  program use needs, the text rewrites at whole names, the flip, host-decoded BC formats against the GPU's decoder,
  the two-pixel formats, the switches, the blend refusals, the second-source factors, stream rebinds, a resolve into a
  kept level, every drawn kept format read back, depth copies into their own format, the collision scan. The flip
  setting stays (the shaders crate's tests turn it off), now with a test of both values.
- cargo-mutants 27.1.0 over the run's webgl diff at 9523c4d5e: 83 mutants, 63 caught, 14 missed, 3 unviable, 3
  timeouts. 12 of the 14 are on code removed or tested since; `probe_float_blits` replaced by true or by false survives
  on Mesa and in Chrome (FB1, FB2: every host here blits floats exactly), open.
- Chrome 155 for the first 33 survivors (all extensions): 6 CAUGHT, 27 SURVIVED. The final plants at 7b99d8764: T2,
  T5, T6, T8 to T12, S1 to S3, H1, H3 and B1 CAUGHT on Mesa; T1, T3 and T4 survive on Mesa and are CAUGHT in Chrome;
  H2 (drawn `rgba16snorm` read through `rgba16uint`) SURVIVED, as both twins take the same bits, so the arm is gone.
- Suite at 658d9e82c, fresh clone (MEASURED, ARM64, gi-r46fe): webgl on Mesa 276, OpenGL ES direct 18, recording,
  gpu and trace 715, webgpu on lavapipe 456 passed with the known 3 failed and 4 ignored, shaders 158 and 5 ignored,
  shader converters 14; clippy, fmt and the wasm32 check exit 0; Chrome 229 passed, 0 failed, both ways (7b99d8764).
- Open, in order: webgl's 107 survivors on current code (Mesa, less those Chrome caught; most of implementation.rs's
  are state caches whose skip only saves a GL call), Chrome for the 74 not yet run there; the 29 plants that did not
  build; the float blit probe on a host whose blits lose bits; k20; x86.


## The fiftieth run (2026-12-09): the held-values check tested per value, the kept bindings, the recorded calls

- A correction of run 49's report: it said the held-values check had "a should_panic test for each hook". Only the
  hook in `open_writes` had one. Now (webgl held.rs): one test per kept value, each through a guest draw where
  exactly that value is set behind the back end's back, on a target with eight stencil bits, naming that value
  alone; a should_panic test through the back end's own draw. The check's plants: 61 run at cb2ed4556, 55 CAUGHT
  (C01, C02 and C05 among them). The 3 held survivors are checks of ANGLE-only values (line offset, polygon mode,
  provoking vertex), reached by nothing on Mesa. The depth clamp stays unread: Mesa names GL_EXT_depth_clamp but
  answers glGetBooleanv(GL_DEPTH_CLAMP_EXT) with GL_INVALID_ENUM (MEASURED), and the OpenGL ES trait has no
  glIsEnabled.
- The 10 cache-write survivors (webgl kept.rs): next-object tests for the program (K84) and the vertex layout (K92);
  call counts (calls::Recorded now keeps a log) for the program's link (K83), the uniform block range (K89, K90),
  the empty pass and resolve framebuffers (K75, K82), a fetch's level range (K104); a view drawn again after its
  levels are generated (K106). At bd586530e: 9 CAUGHT. K108 (stencil mode) SURVIVED. (Corrected in run 51: the
  mode switch is reached 0 times on Mesa, which lacks WEBGL_stencil_texturing; K108 is host-bound, as H20, H21 and
  H28 are. "Mesa reads depth whatever the mode" was never measured.)
- calls.rs: a generated test calls each of its 157 methods once with values no other argument shares, on a context
  keeping its arguments. The plant generator now reads signatures over several lines (763 plants, 323 before).
  Run: 453 CAUGHT, 0 SURVIVED; about 310 not run (stopped for time).
- Term survivors at bd586530e (webgl, 20): 3 CAUGHT (per-face stencil operations, uniform blocks at one binding of two
  sets, a flat value beside a linear one). Shared (4) and the r46 list (69 of 110 run, 6 CAUGHT) are open.
- Suites at bd586530e, fresh clone, ARM64 (MEASURED): webgl 661, GLES direct 18, recording 747, lavapipe 469 with the
  known 3 failed and 4 ignored, shaders 163 and 5 ignored, converters 14; clippy, fmt and wasm32 exit 0.

## The fifty-first run (2026-12-09): the programs after the back end's own draws, each held GL name, the plant lists run

- His main is still 12a735520 (fetched at the start and the end, an ancestor of the tip); no owner interface file
  differs from it.
- The program record. The back end's own draws (copies, depth and stencil writes, read backs, the 24-bit equal pass,
  the creation probes) all go through `own_draw`, which now keeps no program as in use after it (ef59dbbbb); the six
  resets spread over the routes are gone. Every route that draws with a program of the back end's own has the test
  the colour copy has, each stating the guest's drawn colour after it (shared suite, 3 by 3 texels):
  - colour copy by draw: `a_copy_takes_none_of_the_state_of_the_draw_before`;
  - depth written by draw (`own_depth_draw_into`): `a_draw_after_a_depth_write_takes_its_own_program`;
  - stencil written by draw (`stencil_by_draw`): `a_draw_after_a_stencil_write_takes_its_own_program`;
  - depth read back (`fetch`): `a_draw_after_a_depth_read_back_takes_its_own_program`;
  - stencil read back (`stencil_bits`, then `fetch`): `a_draw_after_a_stencil_read_back_takes_its_own_program`;
  - 24-bit depth read back (`fetch`, then the equal pass): `a_draw_after_a_24_bit_depth_read_back_takes_its_own_program`;
  - the creation probes run before any guest draw; a stencil view's copy is filled inside a draw before that draw
    puts its program in use.
  Plants (whole webgl suite on Mesa): Q01, Q02, Q03 CAUGHT at 413b034d8; the three other resets (equal pass, stencil
  bits, bias probe) SURVIVED as redundant and were removed with the move; R01 (`own_draw`'s reset removed) CAUGHT at
  d46297969. R02 (the record set to 1) SURVIVED: equivalent, as ids start at 2.
- The held-values check: each GL name it reads one of a pair from now has a test where that name alone is wrong:
  guest-draw tests per face for the stencil read mask, reference, compare and each operation, per channel for the
  blend equation, per factor, the offset factor and units, the near and far depth; and an answering context
  (`calls::Recorded::answers`) for every name of a pair, the write masks included (the OpenGL ES trait has no
  glStencilMaskSeparate; listed in NEEDED-FROM-API-CRATES.md). The check's Q12, Q13, Q14 and all 27 name plants
  CAUGHT (33 run, 30 CAUGHT; the 3 survivors are the redundant resets above).
- calls.rs: all 763 plants have a verdict: 445 CAUGHT in run 50, 319 run here, all CAUGHT (5 by a hang: a query id
  changed, so the test waits for a result that never comes). The plant runner now writes a test's output to a file
  capped at 2 GiB: one plant's test printed without end and grew the runner to 97 GB, which the kernel killed (the
  cause of run 50's two dead runners, MEASURED in the kernel log).
- Run 50's weak tests: the block comparison of multisampled copies compares bytes only, as every format taking
  samples has blocks of one texel (`every_format_taking_samples_has_blocks_of_one_texel`); the (0, 1) case holds the
  two words that sample alike at the origin and below, each way (CAUGHT); the second-unit level tests were never on
  a second unit (MEASURED: units follow the GLSL names, and the depth texture's float copy was bound at 2^21, which
  sorts first). A defect found there: the back end's copies of variables were bound at 2^20 and 2^21, where a
  module's own binding would collide; they are now bound past every binding of the module, and a module bound at
  the last number is refused (8ece9aa8b, `copies_are_bound_past_every_binding_of_the_module`). Both level terms
  CAUGHT.
- Shared: the 4 occlusion-counter terms CAUGHT on the recording suite, by a recorder test of depth copies across
  sample counts and by the shared test's heights growing after widths (the reduced recorder now declares no 32-bit
  float blending, so the copy kept for halves is made).
- The r46 list, run whole (its 110 plants at 8ece9aa8b, the survivors again at a439150b2): 7 CAUGHT, 103 SURVIVED.
  New tests from it: a draw made again sets nothing again; a second sampler's copy of a plain depth read names its
  own texture. Reach of the 105 surviving sites (these and two webgl terms) in one unplanted webgl run (MEASURED,
  markers): 15 reached by nothing on Mesa (stencil texturing, surfaces, a Stencil8 clear, a copy into 16-bit
  floats, constant and zero operands of plain depth reads, the line offset), 89 reached, 1 not marked. Open.
- The webgl terms of run 50: 7 more CAUGHT; host-bound: 2488 (GLES's gl_FragDepth ignores the depth range), 5125
  (surfaces), 6158 (float blits that lose bits), platform 276 (a second EGL library); equivalent: state.rs 164 and
  232 `.on` (INFERRED), shader.rs 1475 and 1491 term 1 (copies are bound past every binding, so a binding number
  alone names one).
- K108 is host-bound with H20, H21 and H28 (corrected above).
- Shader terms (127 at 413b034d8): 23 CAUGHT, 99 SURVIVED, 5 did not build; every surviving site is reached by the
  shaders suite (MEASURED, markers). Open.
- cargo-mutants 27.1.0 over the run's diff: webgl's files 25 mutants, 20 caught, 3 unviable, 2 missed (the held
  tests' value helpers, replaced by fixed values in da5a1e7b6); the suite's new test code under the recording suite
  23 mutants, 8 caught, 15 missed: 10 empty a test (the test replaced by nothing, or its early return turned),
  `N * N` equal to `N + N` at 2 (now 3 by 3), 2 of `|` to `^` of distinct flags (equivalent), and 2 the recorder
  does not see (a usage flag, an aspect field).
- Commit messages: cb2ed4556 (run 50) has 12 words and stays as it is (no force push); this run's 9f4e83656 has 12
  words too, made before the count was checked; every later message was counted with `wc -w` first.
- Suites at f8073d360, fresh clone, ARM64 (MEASURED, gi-r51fin2): webgl 701, GLES direct 18, recording 763, lavapipe
  474 with the known 3 failed and 4 ignored, shaders 163 and 5 ignored, converters 14; clippy, fmt (0 diffs) and
  wasm32 exit 0; Cargo.lock e32580e63b04b66a before and after.
- Open, in order: the 89 reached r46 survivors; the 99 shader term survivors; the host-bound list (ANGLE, Chrome,
  a host whose float blits lose bits, a second EGL library); x86.

## The fifty-second run (2026-12-10): the check's three blocking items, the r46 survivors closed

- His main: 12a735520 at the start and before the last commit, already an ancestor of the branch; no owner
  interface file differs from it (MEASURED, `git diff FETCH_HEAD HEAD` on every `crates/*/interface.rs`).
- Blocking 2, the copy bindings' overflow guard (55bd737c1): `copies_are_bound_past_every_binding_of_the_module`
  now holds the split case (one copy and two copies past 2^20, a variable at the last number, a first free number
  serving one copy of two), on both routes. `first_free_binding` takes the copied variable's binding, so the arm
  for a module with no binding (the check's S03, reached by nothing) is gone. Plants of every checked call,
  refusal and guard of it, the check's S05 among them (`B-split-wrap`): 13 of 13 CAUGHT on the whole webgl suite
  (MEASURED, gi-r52b).
- Blocking 3, names holding several values: VIEWPORT (x, y, width, height), SCISSOR_BOX (x, y, width, height),
  BLEND_COLOR (red, green, blue, alpha), COLOR_WRITEMASK (red, green, blue, alpha) and DEPTH_RANGE (near, far) each
  have a guest-draw test and a unit case per part, the part alone wrong. POLYGON_MODE_ANGLE holds the front and
  back mode, which WEBGL_polygon_mode sets together (FRONT_AND_BACK only), so the check reads the first; it is
  ANGLE's alone. Plants taking each part as kept: 18 of 18 CAUGHT on the whole webgl suite (MEASURED, gi-r52b).
- Blocking 1, the 89 reached r46 survivors and the one not marked (ledger: evidence r52/out/r46-ledger.tsv): 71
  now CAUGHT by tests that state the outcome (outcomes.rs and the format, platform, convert and shader modules'
  tests), 8 removed as deciding nothing (twin_of's refusal, two terms; the capture's 0-byte output term; the
  flip's stage term; set_immediates' early return; the input declaration's suffix term; the blocks' equality
  after the host route; the float blit's target term), 7 equivalent (READ, each reason in
  the ledger), 4 host-bound (the float blit probe's last term and its switch, the stencil aspect switch, the
  stencil-count term without WEBGL_stencil_texturing). Plant runs, webgl library tests, all at pushed commits
  (MEASURED, gi-r52w and gi-r52v): p52r1 15/15, p52r2 15/17, p52r3 16/16 (one by a hang), p52r4 15/18, p52r5 7/11,
  p52r6 5/6; every survivor since caught by a later test, removed, or listed equivalent or host-bound.
- Shader terms: 1 of the 99 caught (`capabilities`' member term, `only_a_primitive_number_read_needs_primitive_index`,
  MEASURED). 98 open. New DXBC and DXIL inputs come from the Windows SDK's fxc and dxc (tests/own/compile.cmd);
  most of the 98 need an input the corpus lacks (INFERRED per term, not checked one by one).
- Found while testing: the recorder now answers program, query and query-object parameters too (for a link not
  done, timestamps of no bits, a query never available). Mesa samples 24-bit depth word 0xfffffe as another's
  float (MEASURED: `depth24_colliding` is [0xfffffe]).
- cargo-mutants 27.1.0 over the run's diff, webgl library tests (MEASURED, gi-r52m): 101 mutants to 4d9d1bb9f, 53
  caught, 35 unviable, 1 timeout (the query-object answer emptied: the lost-wait test hangs), 12 missed; of these
  set_immediates emptied and its `==` turned are CAUGHT by the whole suite, the covering triangle's vertex moved
  is CAUGHT by `the_covering_triangle_covers_every_texel` (c65a6e10b), and 9 are equivalent in test helpers (a
  texture's usage flags, which this back end reads for no single-sampled texture, and a view's dimension, which
  does not decide whether a target is an array's layer). 4 more over 4d9d1bb9f..2c0c0a0b0: 4 caught.
- Suites at c65a6e10b, fresh clone, ARM64 (MEASURED, gi-r52fin): webgl 756 (498 library), GLES direct 18,
  recording 763, lavapipe 474 with the known 3 failed and 4 ignored, shaders 164 and 5 ignored, converters 14;
  clippy and clippy-shaders exit 0; fmt of the gpu packages 0 diffs; the shaders' fmt has 1 diff, in
  container.rs's test (1c6e48fdf, an earlier run's, untouched here); wasm32 exit 0; Cargo.lock e32580e63b04b66a
  before and after.
- Mistakes: 786578c56 and d3f8c512f did not build (missing imports; a parameter made `pub(crate)` by a scripted
  edit), fixed in eb78001f2 and 872b33627; claims are from later commits only.
- Open, in order: the 98 shader terms (most need DXBC or DXIL the corpus lacks, which Windows' fxc and dxc make);
  the host-bound list (ANGLE, Chrome, a host whose float blits lose bits, a second EGL library); x86.

## The fifty-third run (2026-12-10): the 98 shader terms sorted by measurement, programs built on Linux

- His main: 12a735520 at the start and before the last commit, already an ancestor of the branch; no owner
  interface file differs from it (MEASURED). His volatile-bytes rule of 2026-12-06 was already followed (run 45);
  each call site reads or writes exactly its view's length (READ): gpu interface.rs 283, 300, 411; webgpu
  memory.rs 664 and 821 (callers 474, 731, 1040 stay inside the source's length), 2256 (clamped to
  `dst.len() - at`); shader-converters linked implementation.rs 112 (a vector of the stated length); the
  conformance suite's `Drifting` view panics on a read or write past its end.
- Tools, on the rented ARM64 machine only, never a dependency: nixpkgs' dxc 1.10.2605.37 (LICENSE.TXT: LLVM
  Release License, University of Illinois/NCSA, READ) builds every dxc line of tests/own/compile.cmd (150 of
  150, MEASURED). vkd3d-compiler 2.1 (COPYING: LGPL 2.1 or later, READ; run as a tool) emits DXBC; nixpkgs' vkd3d
  needs wine (i686 only), so it is built from the release tarball, whose headers are made already. It builds 87
  of compile.cmd's 162 fxc lines; it lacks shader model 5.1 resource arrays, geometry instancing and some
  methods (MEASURED). tests/linux holds HLSL written here (dxil.hlsl, dxbc.hlsl), their compiled programs and
  compile.sh, which names each tool's version; expected outcomes come from Direct3D's rules, never from a
  tool's reading of the bytes.
- How the 98 were sorted (MEASURED): a probe at each term noted where any test's input gives the term another
  value (33 of 98), and an outcome hash per conversion showed which plants change what a test converts (11 do,
  in tests that state no outcome for it). Candidate programs from dxc and vkd3d, converted under a dozen keys,
  showed which reach each of the rest.
- Result at 979bbf309, each plant alone under the whole shaders suite (MEASURED, gi-r53g; ledger: evidence
  r53/out/sterm-ledger.tsv): 50 CAUGHT, and the level-count term at c82247d72 (gi-r53h), so 51; 10 removed or
  reshaped (dxil.rs's 64 KiB term, implied by `declared >= length`; the conversion's integer width, which
  `widths` makes 32 bits; images' storage class and format terms, implied by SPIR-V's rule and by dxil-spirv's
  formats, READ dxil_converter.cpp 1780-1830; two entry-point filters, dxil-spirv declaring one entry point, READ
  spirv_module.cpp 420; four name lookups gathered into `named_function`, its plants CAUGHT; the 16-bit float
  refusal kept, its new form's plant CAUGHT); 37 open: 36 survivors and the selected inputs' map, whose plant
  survives because both inputs share one type.
- Open, by class: needing an outcome assertion for an input that reaches them (images 193, 204, 222, 399, 1468;
  tessellation 186, 191, 279; widths 239, 308, 358; offset 75; geometry 732; evaluate 176; hull 592); in code
  (staged 272 and 423, constants 249, geometry 1555 and 1599 unless dxbc-spirv shows them unreachable); fxc only,
  so on Windows (lower 679: a counter of an array of views, shader model 5.1; geometry 765 and 787: a layer or
  primitive number written as `int`).
- Found: the DXIL route reflects a clip distance a geometry program writes on its second stream (gs_two_streams:
  [Position, Position, ClipDistance]); the DXBC route reflects none, as Direct3D draws stream 0 alone
  (MEASURED). WebGL 2 does not build one texture expression sampled through two samplers (ps_pairs' verdict).
- The check's non-blocking items: S09, `first_free_binding`'s `bound` is gone (folding from 0; seeding it with
  1 changes nothing, every texture binding being 32 or past it, READ resource.rs). R10: the 2D array case is in
  the compressed-texture test. R16: a one-byte read back of a buffer at an odd offset gives that byte. C02: the
  lost-device query test now waits for the work and states the read back pending while GL says so. I02: host-bound
  (implementation.rs 6146 returns first wherever float blits keep their bits, so `as_stored` with from == to is
  reached only on a host whose blits lose them).
- Unsafe lines, counted as the check counts (comments and string literals removed, `git archive` export of
  crates/): identical at 9464ed04f and 979bbf309: gpu 19, nir 56, opengl 261, opengl-es 480, shader-converters 5,
  shaders 71, test-window 12, volatile-bytes 9, whole tree 10096 (MEASURED). The old count (gpu 20,
  shader-converters 6, test-window 14) took every file: chrome.mjs's `--enable-unsafe-swiftshader` and three
  Cargo.toml comment lines.
- Suites at f366f107a, fresh clone, ARM64 (MEASURED, gi-r53z): webgl 757 (499 library), GLES direct 18,
  recording 763, lavapipe 474 with the known 3 failed and 4 ignored, shaders 191 and 5 ignored, converters 14;
  clippy, clippy-shaders, both fmt checks and wasm32 exit 0; Cargo.lock e32580e63b04b66a before and after.
- Plants of this run's own code, each alone (MEASURED): named_function's two (first named, none found), the
  16-bit float refusal's new form, the storage format placeholder, the image variable arm, the cleared modes and
  the 64 KiB rule (N01 to N06, N08) CAUGHT under the whole shaders suite at 979bbf309; N07 (the selected inputs'
  map) SURVIVED, as above. Webgl's under the whole webgl suite at f366f107a (gi-r53z): the check's R10, R16 and
  C02 CAUGHT; the first free binding folded from 1 SURVIVED (every texture binding is 32 or past it).
- cargo-mutants 27.1.0 over the run's product diff at 979bbf309 (gi-r53m): shaders, whole suite, 40 mutants: 15
  caught, 25 unviable, 0 missed; webgl's shader.rs, library tests, 6 mutants: 4 caught, 2 unviable, 0 missed.
- Open, in order: the 37 shader terms above; the DXIL route's stream of a second stream's clip distance; the
  host-bound list (ANGLE, Chrome, a host whose float blits lose bits, a second EGL library); x86.

## The fifty-fourth run (2026-12-10): the open shader terms closed, two defects fixed, the check's items

- His main: 12a735520 at the start and before the last commit, an ancestor of the branch; every interface file
  on it is identical at the tip (MEASURED). Volatile-bytes call sites unchanged from run 53, each asking exactly
  its view's length (READ): gpu interface.rs 283, 300, 411; webgpu memory.rs 664 and 821 (read_at closures whose
  callers stay inside the source), 817 (a vector of `data.len()`), 2256 (clamped to `dst.len() - at`);
  shader-converters linked implementation.rs 112.
- The 34 open shader terms (run 53's ledger), each now tested, reshaped or removed (MEASURED at 054ff4de1, gi-r54f,
  and 9b2fdbd65, gi-r54h, each plant alone under the whole shaders suite):
  - Tested, CAUGHT: staged 272 (a stand-in after a function giving an integer, built in code); tessellation 186
    (`ds_factors_none` reads its factors); widths 239 and 358 (built in code: a private struct's member decorated
    otherwise than by an offset; an instruction of another set numbered as GLSL's unsigned minimum); geometry 732
    (`gs_layer_first`), 1555 and 1599 (`gs_distances`' IR with one input counted past its triangle); hull 592 (a
    hull handed to `staged::hull` with its factors listed first); constants 249 (a signed row index through the
    constants texture); offset 75 (`cs_texture_atomics`' structured buffer gives its 16-byte stride); selected 91
    (a layer read as signed and a viewport as unsigned, built in code: plant N07 CAUGHT).
  - Reshaped: the texel atomic stand-ins are keyed by image and operation alone (dxil-spirv gives a texel pointer
    an unsigned coordinate of the image's dimensions and the image's texel type, READ dxil_buffer.cpp; an atomic
    of SPIR-V always gives a result): terms 4 to 6 of images 399 are gone, its three left CAUGHT by
    `cs_buffer_atomics` run on lavapipe (tests/typed_compute.rs, values worked out from HLSL's rules). Typed
    stores are matched by their place in one traversal (images 1468's three terms gone; the old order's plant
    CAUGHT by `cs_branch_stores` on lavapipe). Images 193, 204 and 222 compare bindings alone (cpp/dxil.cpp numbers
    every class's resources in one table; only a counter shares its view's index, and only structured buffers,
    which declare no image, have counters): their binding terms CAUGHT by `cs_texels_and_images` and
    `cs_line_arrays`. Evaluate 176 finds the pixel position input once (its plant CAUGHT by
    `ps_front_then_centroid`). Tessellation 191 takes an array of none in any storage class (naga's reader refuses
    one anywhere). The per-point flag of tessellation 279 and staged.rs 423 is the patch decoration's opposite
    (a built-in of one value has no count to split; plants CAUGHT on both routes).
  - Removed, reached by nothing: walk_struct's run of members (a probe that panics there changed no outcome of
    any input; dxbc-spirv gives every struct access one member, READ ir_pass_propagate_resource_types.cpp) and its
    refusal; widths 308's Int16 capability removal (naga's reader is not strict about capabilities).
  - Left: lower 679, geometry 765 and 787, which need fxc (Windows); SURVIVED as expected.
- Defects fixed, each with a test stating the right outcome:
  - Streams: Direct3D 11 draws stream 0 alone, so a second stream's clip distance and layer are not reflected and
    each stream's position is its own. The DXIL route took no stream for a built-in output (SPIR-V carries none),
    so it reflected `gs_two_streams`' second-stream clip distance; and both routes gave every element of one
    system value the first value's stream. Now a DXIL built-in output is a value of each stream whose signature
    holds it, and each signature element keeps its own stream: both routes reflect [Position 0, Position 1].
  - WebGL 2: one texture expression sampled through two samplers (dxc loads a texture once) was refused. Each
    sample through a sampler its texture does not keep is now a call of a function sampling a copy of the
    texture's variable, through the machinery that read plain depth through a float copy: `ps_pairs` writes with
    its three texture-sampler pairs, each naming its own slots.
- The check's other items: `first_free_binding` is tested on a lone variable at 0 and a uniform buffer above every
  texture (K20, K21 CAUGHT); `named_function`'s test holds names that begin others (K01 CAUGHT); `declared_sizes`'
  test holds a size above 4096 and a size of 0 (K11, K12 CAUGHT); `entry` takes the one entry point (K08 CAUGHT);
  the reduced recorder's fixture is tested to blend no 32-bit float (W01, W02 CAUGHT).
- Found, open: dxil-spirv declares a structured buffer of `uint4` written whole twice at one binding (as words
  and as vectors; `cs_texture_atomics`, `cs_buffer_atomics`), which WGSL forbids in one entry point.
- Suites at 054ff4de1, fresh clone, ARM64 (MEASURED, gi-r54f): webgl 759 (501 library), GLES direct 18, recording
  764, lavapipe 474 with the known 3 failed and 4 ignored, shaders 206 and 5 ignored, converters 14; clippy,
  clippy-shaders, both fmt checks and wasm32 exit 0; Cargo.lock e32580e63b04b66a before and after; the 31
  programs of tests/linux rebuilt from compile.sh byte-identical. At 9b2fdbd65 (gi-r54h): shaders 207 and 5
  ignored, clippy-shaders and fmt 0.
- Plants, each alone (MEASURED): 31 under the whole shaders suite at 054ff4de1: 26 CAUGHT, 5 SURVIVED (the three
  fxc ones, and the built-in stream's minimum and the staged per-point flag, then closed: at 9b2fdbd65 seven
  stream and per-point plants, CAUGHT 7 of 7); webgl's K20, K21 and the shared-expression refusal under its
  library tests, CAUGHT 3 of 3; recording's W01 and W02 under the reduced recorder's suite, CAUGHT 2 of 2.
- cargo-mutants 27.1.0 over the run's diff (MEASURED): shaders at 054ff4de1, whole suite, 74 mutants: 60 caught,
  14 unviable, 0 missed; at 9b2fdbd65 over its own diff, 3: 1 caught, 2 unviable. Webgl's shader.rs, library
  tests, 16: 12 caught, 3 unviable, 1 missed (the integer-level guard, which no read reaches once depth reads
  go through their float copy; the guard is removed at 81db2b75e).
- The linter (`cargo reviewable check`, the copy in gi-linter-src, no model key; MEASURED, gi-r54l): 98,775
  findings before the run, 98,904 after; in the files the run changed 1,398 and 1,472, all text rules
  (summary_not_one_line +29, summary_too_long +26, summary_not_one_sentence +8, literal_restates_constant +4,
  comment_too_long +3, magic_literal +2, summary_without_full_stop +2); no layout rule changed.
- At 81db2b75e, the last code commit, fresh clone (MEASURED, gi-r54j): webgl 759 (501 library), shaders 207 and 5
  ignored, webgl clippy, fmt and wasm32 0; webgl's three plants CAUGHT again; cargo-mutants over that commit's
  diff, 3 mutants: 2 caught, 1 unviable, 0 missed; Cargo.lock unchanged.
- Unsafe lines (the check's count, `git archive` exports): identical at ee4cc46d8 and 054ff4de1: gpu 19, nir 56,
  opengl 261, opengl-es 480, shader-converters 5, shaders 71, test-window 12, volatile-bytes 9, whole tree 10096
  (MEASURED); the later commits add no line naming `unsafe` (READ in the diff).
- Open, in order: the uint4 structured buffer declared twice at one binding by dxil-spirv; the three fxc terms
  (Windows); the games corpus' 13 records that name the old two-sampler refusal (its programs live outside the
  repository and are not on the rented machine, so the records are not rerun); the host-bound list (ANGLE,
  Chrome, a host whose float blits lose bits, a second EGL library); x86.

## The fifty-fifth run (2026-12-10): the check's three blocking items, buffer views, the survivors

- His main: 12a735520 at the start and before the last commit, an ancestor of the branch; every interface file
  on it is identical at the tip (MEASURED). Volatile-bytes call sites unchanged (READ at the tip): gpu
  interface.rs 283, 300 (`data.read` into `data.len()` bytes), 411 (`dst.write` of `dst.len()` bytes); webgpu
  memory.rs 664 and 821 (`read_at` closures whose callers stay inside the source), 817 (`data.read` into
  `data.len()` bytes), 2256 (`write_at` clamped to `dst.len() - at`); shader-converters linked
  implementation.rs 112 (`read` into the stated length).
- Correction: run 54's "cargo-mutants 0 missed" for shaders was measured at 054ff4de1, before 9b2fdbd65 changed
  the per-stream code; at the pushed tip the check's run gave 2 missed (`system_of`'s position and viewport
  arms). From this run on, the mutation claim is a run over the whole diff of the run at the pushed tip.
- Streams, measured: dxil-spirv declares every stage value of a geometry shader a variable of its own decorated
  with its stream (a position on each stream, the layer and viewport of the second), and gathers the clip
  distances, and the cull distances, into one array of no stream (MEASURED: the SPIR-V of `gs_two_streams`,
  `gs_clip`, `gs_streams` and five more; READ `emit_stage_output_variables`). So run 54's expansion of the
  position, primitive number, layer and viewport to every stream of their signature was wrong: two positions
  apart made the second stream stream the first's (`gs_streams_apart` on lavapipe, MEASURED). Only a clip or
  cull distance takes the streams of its signature now, each once however many registers hold it.
  - Tests stating the outcome: `each_stream_streams_the_position_it_writes` (tests/geometry_compute.rs, the stage
    helper's compute route on lavapipe with stream output: stream 0 the vertex positions, stream 1 the same or
    twice them, worked out from the HLSL); `a_geometry_program_writing_clip_distances_in_two_registers_streams_
    its_corners` (`gs_clip`, three clip distances over two registers: six corners streamed as written);
    `values_of_streams_not_drawn_are_not_reflected` takes `gs_streams_apart` (a clip and a cull distance, the
    layer and the viewport on the second stream: none reflected). The placeholder-position test that caught
    neither of the check's survivors is gone.
- Buffer views: dxil-spirv declares a raw or structured buffer once for each element type its analysis finds
  (words, and vectors where an access could be vectorised), at one binding; with the scalar-aligned binding and
  conservative vectorisation the converter sets, it accesses every such buffer through its words alone (READ
  `build_buffer_access`; MEASURED: five candidate programs and `cs_shared`, the one of 337 committed programs
  with a second view under the default key, all use the words alone). The DXIL route now keeps each storage buffer binding's first view (its words) and drops
  the rest before the reader; a program using another view is refused by name (`AliasedView`). A constant
  buffer's second view stays `components`'. Tests: `cs_vector_views` (two float4 structured buffers, read and
  written whole and by a component) declares each buffer once, lists each binding once, and runs on lavapipe
  to the values worked out from HLSL; a unit test drops the unused views and refuses the program with a length
  taken through one. `cs_texture_atomics`' structured buffer now reports the program's element, a word (4).
- WebGL 2: one copy per pair of a texture and a sampler however many samples (the code already made one): a
  test samples one texture three times and another twice through a sampler they do not keep, two copies and
  four combined samplers (the check's M02 CAUGHT). A real program could not run out of texture units by it.
- The check's survivors: L06 tested (`an_arrays_elements_take_its_own_declaration`); L14's pixel-only guard
  removed (another stage's inputs have no interpolation mode, so its position is never moved; the guard planted
  back survives every suite); L03's form is now the side's own signature (an input's stream is read by nothing:
  the probe planting the output signature survives); L12 stays as judged (no DXIL hull or domain value is a
  built-in of one value per point).
- Suites at ae182e72b, fresh clone, ARM64 (MEASURED, gi-r55fin): webgl 760 (502 library), GLES direct 18,
  recording 764, lavapipe 474 with the known 3 failed and 4 ignored, shaders 211 and 5 ignored, converters 14;
  clippy, clippy-shaders, both fmt checks and wasm32 exit 0; Cargo.lock e32580e63b04b66a before and after; the
  33 programs of tests/linux rebuilt from compile.sh byte-identical.
- Plants at ae182e72b, each alone (MEASURED): 13 under the whole shaders suite, CAUGHT 13; webgl's M02 under its
  library tests, CAUGHT; the two probes of removed or unobservable choices SURVIVED as they should.
- cargo-mutants 27.1.0 over the run's whole diff at ae182e72b (MEASURED): shaders, whole suite, 19 mutants: 15
  caught, 4 unviable, 0 missed (the position and viewport arms are gone with the expansion, the clip and cull
  arms CAUGHT); webgl's diff is test code alone, no mutant.

## The fifty-sixth run (2026-12-11): every built-in on two streams, WebGPU's blendable column, the view corners

- His main: 12a735520 at the start and before the last commit, an ancestor of the branch; all 41 interface files
  on it identical at the tip (MEASURED). No volatile-bytes call changed; the call sites are as run 55 lists them.
- Two streams (the check's G04, G05, G08 and their siblings). New dxc programs in tests/linux: `gs_both_streams`
  (both streams write the position, a clip and a cull distance, the layer, the viewport, the primitive's number
  and texture coordinates, each stream its own values) and `gs_clip_cull_apart` (a clip distance on stream 0; a
  cull distance and the primitive's number on stream 1). Tests (tests/geometry_compute.rs, the stage helper's
  compute route on lavapipe): `each_stream_records_its_own_built_ins` states every word of each stream's vertex
  records (stream 0 its own layer 3, viewport 4, distances, number and coordinates; stream 1 its own position and
  coordinates, zeros where only the drawn stream is recorded), what each stream streams out, and the reflection;
  `a_clip_and_a_cull_distance_on_two_streams_stay_their_own` states the 8-word records and that neither stream
  1 value reaches stream 0. A distance's variable now takes the first stream whose output signature names it
  (the drawn stream's where it has one), no longer every such stream: the others were never recorded or
  reflected, so that code decided nothing (MEASURED: its plants G01, G02, G10 survived) and is gone.
- Per built-in, the program writing it on two streams and the test: position (`gs_two_streams`,
  `gs_streams_apart`, `gs_both_streams`; `each_stream_streams_the_position_it_writes`, `each_stream_records_its_
  own_built_ins`); clip and cull distances, layer, viewport, primitive number, a value of the program's own
  (`gs_both_streams`, and `gs_clip_cull_apart` for clip and cull on different streams; the two new tests); any
  other output built-in is refused by name (`geometry_built_ins_are_taken_by_side`). The DXBC route has no such
  program: vkd3d 2.1 declares every output after its last `dcl_stream` (MEASURED disassembly of a build of
  `gs_both_streams`), which the DXBC route reads as the last stream's; an fxc build waits on Windows.
- WebGPU blending (the Direct3D track's finding). WebGPU's format table (26.1.1, its blendable column, read from
  the editor's draft and the recommendation, equal): r8unorm, rg8unorm, rgba8unorm, rgba8unorm-srgb, bgra8unorm,
  bgra8unorm-srgb, r16float, rg16float, rgba16float and rgb10a2unorm always; the three 32-bit floats with
  float32-blendable; rg11b10ufloat with rg11b10ufloat-renderable; the 8-bit signed and the six 16-bit normalised
  formats with texture-formats-tier1 (natively the pair 16-bit-norm and adapter format features stands for it);
  no other. The back end took blending from wgpu's guaranteed table, which marks every filterable float format
  blendable, while wgpu checks a pipeline's blend by the adapter's flags on a device with adapter format
  features. Now a format blends only where the table and the flags wgpu checks by both say so. Tests:
  `the_blending_table_is_webgpus_blendable_column` (every held format under seven feature sets) and
  `every_format_answered_blendable_takes_a_blending_draw`. On the pinned lavapipe (Mesa 26.3.1) 28 formats blend
  and draw; on nixpkgs' lavapipe (Mesa 26.2.4, the Direct3D track's) 22, the six signed normalised formats no
  longer answered, and every draw taken (MEASURED). The old answer planted back is caught there.
- The AliasedView pass's corners: N06 (`views_are_grouped_by_set_and_binding_together`), N07
  (`one_used_view_of_two_dropped_is_refused`), N10 (`a_view_with_no_set_is_no_buffers_view`) each CAUGHT. N09
  (the merge after the register encoding) decides nothing: the encoding rewrites Location decorations alone,
  which no storage buffer carries.
- The plant runner (scratch) built its unplanted run in worker 0's target folder, so worker 0's test binaries
  read data files from the unplanted copy: plants of HLSL test programs on that worker could not be caught.
  Fixed; no Rust plant's verdict depended on it.
- Suites at 8df764b4b, fresh clone, ARM64 (MEASURED): webgl 760 (502 library), GLES direct 18, recording 764,
  lavapipe 476 with the known 3 failed and 4 ignored, shaders 216 and 5 ignored, converters 14; the format tests
  on nixpkgs' lavapipe 8; clippy, clippy-shaders, both fmt checks and wasm32 exit 0; Cargo.lock e32580e63b04b66a
  before and after; the 35 programs of tests/linux rebuilt from compile.sh byte-identical.
- Plants at 8df764b4b, each alone (MEASURED): shaders 23 (the check's and the new rule's), 20 CAUGHT, 3 survive as
  equivalents (N09 above; G06, a second primitive-number value in stream 0 after the drawn stream's own, which
  the record takes first; E02, the pixel guard the last run removed); the per-stream picks of the geometry
  lowering 9 of 9; the HLSL of the two programs 12 of 12; WebGPU blending 7 of 7.
- cargo-mutants 27.1.0 over the run's whole diff 84c1d3f2c..8df764b4b at that tip (MEASURED): shaders, whole
  suite, 3 mutants, 1 caught, 2 unviable; WebGPU, its library tests on nixpkgs' lavapipe, 20 mutants, 18
  caught, 2 unviable; 0 missed.

## The fifty-seventh run (2026-12-11): his main merged, the check's four conditions, a downlevel device, the mutation bar on whole files

- His main: 2bff7de4c, merged at 22b5656f0 (kernel-core, address-space, logical-core, processor, machine, memory,
  guest-executor interfaces; Cargo.lock 3 lines); fetched again before the last commit, unchanged. Every one of
  the 40 `crates/*/interface.rs` on his main is identical at the tip (MEASURED). The old kernel, runtime, system
  and executor folders are still on it. No volatile-bytes call changed; the call sites are as run 55 lists them
  (the linked converters' read is now at implementation.rs:115).
- The check's G01, X02, X08 and Y01 (conditions that decided nothing on any committed program) are gone, not
  tested around. A distance's variable is now the drawn stream's (0) where stream 0's output signature names it
  and of no stream (`NO_STREAM`) otherwise: only "stream 0 or not" is read for a distance, so which other stream
  held it, the fallback for a distance named by no element (X02) and the filter's breadth (X08) were choices
  nothing could tell apart. The rule takes no side (G01): an input distance's stream is read by nothing, its
  reflected stream being its input signature element's. The layer, viewport and primitive number of the drawn
  stream are found by one `drawn` lookup, so there is no first-or-last choice left (Y01). Plants (MEASURED, at
  the tip): 11 of 12 CAUGHT; S5 (`NO_STREAM` 4 made 1) survives as the only thing it could be: a constant read
  only as "not 0".
- A downlevel device (the last run's READ-only note). wgpu's OpenGL adapter never claims WebGPU's format
  support, so llvmpipe through Mesa's EGL is a downlevel device here (wgpu's `gles` feature is now on for this
  crate's tests only; Cargo.lock unchanged). Built and measured, it showed three faults, each fixed in general
  form: the back end took the adapter's format flags only with adapter format features, while wgpu also takes
  them on any device lacking WebGPU's format support (wgpu-core 30.0.2, `describe_format_features`); the
  depth probe drew into `r32float`, which a downlevel device may not draw into (it now loads the depth's bits
  into `r32uint`, which every device draws into, and reads the same bytes); a converted format was served even
  where its held format cannot be drawn into, although every copy of one is a draw. Formats with an sRGB twin
  are left out of the test where the adapter lacks view formats (llvmpipe's does): their textures carry the twin
  as a view format, which the interface promises. Correction (run 58): the back end still took such a device
  and answered those formats usable, and its first such texture lost the device; the test's filter hid it.
  Run 58 refuses the device.
  `a_downlevel_device_takes_every_use_its_formats_are_answered_with`: 278 textures of every use and sample
  count answered, and blending draws into 6 formats, all taken. `a_device_with_the_adapters_format_features_
  takes_its_sample_counts`: on lavapipe 63 formats' counts are the adapter's, not WebGPU's. Plants W1 to W7: 5 of
  5 CAUGHT.
- Shader converters, whole crate. Rust: the linked and contained implementations' unreached "no reason" branch,
  the WASI arms the C library never calls (environment and argument reads with empty sizes, exit, other
  descriptors) and the standard-error-only guard (the converters write nowhere else) are removed. The shared
  suite now states exact lists (registers with ranges and unbounded ranges, samplers, constant sizes, both DXBC
  shader models' dynamically indexed buffers, every view word of buffers and 1D, 2D and multisampled array
  textures), exact refusals, a failed assertion's text, two shaders on one value, and views refused from DXBC.
  The contained implementation's own tests state the memory bound (sticky past it), a shader past it, a failed
  assertion ending the run with what it wrote, and the pool: instances go back when a thread's last value is
  dropped, and a conversion waiting on a full pool starts once one goes back.
- Found: dxil-spirv's list readers given a DXBC program fail dxbc-spirv's one-logger assertion (`!s_logger`,
  util_log.cpp:12; MEASURED). No caller gives them DXBC (READ: crates/shaders/src/dxil.rs). Making every list
  reader refuse DXBC is a change to cpp/, which waits on a rebuild of converters.wasm (wasi-sdk 25 is not on
  the rented machine).
- The scratch cargo-mutants runner of this run's first job shared arm-run's `CARGO_TARGET_DIR` between
  concurrent mutants, so one mutant's test binary could be another's (MEASURED: a contained `call` made to return
  nothing passed). Each copy now builds in its own target folder; every count below is from that form. Run 56's
  runner set the folder the same way (INFERRED: its counts may hold such mix-ups).
- Suites at 047b85438, fresh clone, ARM64, --no-fail-fast (MEASURED): webgl 761 (503 library), GLES direct 18,
  recording 764, lavapipe 478 with the known 3 failed and 4 ignored, shaders 216 and 5 ignored, converters 25;
  the format tests on nixpkgs' and the pinned lavapipe 10 each; clippy, clippy-shaders, both fmt checks, the
  converters' fmt and clippy, and wasm32 exit 0; Cargo.lock ccd1d9cdb5db3eb5 before and after (his main's merge
  changed it from run 56's). compile.sh could not run (the pinned dxc was gone from the machine's store); the
  committed programs of tests/linux are unchanged.
- Plants at 047b85438, each alone (MEASURED): the distance and drawn built-in rules 11 of 12 (S5 above); the
  downlevel rules 5 of 5; the linked converters' C++ (cpp/, one plant per slot of `fill`, per option and argument,
  per guard and branch) 146 plants, 108 CAUGHT, 38 survive: 14 options of dxbc-spirv and dxil-spirv that choose
  an IR form or a bound Direct3D leaves undefined (X12, X13, X15, X18 to X25, L24); 7 log and copy details
  (H08 to H10, H15, L01, L02, X26) that no committed failure tells apart; 5 cases of the remembered modules (L49,
  L52 to L54) that change speed alone; 11 guards of malformed metadata or of what dxc never writes (L31, L36 to
  L39, L63, L65, L67, L80, L83, L84, L86, L92) and a cube-array edge (L74) and a register of a shader model 5.1
  range whose id is not its first register (X07), which need hand-made containers or fxc. Each needs a test or
  its removal from cpp/; removal waits on a rebuild of converters.wasm.
- cargo-mutants 27.1.0 at 047b85438 (MEASURED): shaders, over the run's diff, 27 mutants, 13 caught, 14
  unviable; WebGPU library tests over the run's diff 12, 9 caught, 3 unviable, and probe.rs whole 18, 16 caught,
  2 unviable; shader converters whole: the conformance suite 29 (18 caught, 1 unviable, 10 that empty a test
  function, which no test can catch), linked 8 (6 caught, 2 unviable), contained 64 (50 caught, 6 that hang, 5
  unviable, 3 missed: `KEPT_RESIDENT` 4 MiB made 0, which changes speed alone; the pool wait's condition
  inverted, which spins instead of sleeping; the allocator's guard made `&&`, whose case ends by the memory
  bound either way). WebGL whole files at 22b5656f0 (no other WebGL file changed since): capture.rs 41 (39
  caught, 2 hang), convert.rs 55 (53 caught, 2 unviable); caps.rs 41 (27 caught, 2 unviable, 12 missed: its
  three limit mutants are caught at 047b85438 by `the_limits_are_the_contexts_less_what_the_back_end_keeps`, the
  9 others make `|` of distinct flags `^`, the same value). Not reached in this run: WebGL's other 12 files
  (3,102 mutants; one mutant costs about 18 processor-minutes), WebGPU's other files, the shaders crate's readers.

## The fifty-eighth run (2026-12-11): his main merged, the check's items, a faster WebGL suite, the mutation bar on three WebGL files, the converters rebuilt

- His main: 2bff7de4c at the start (already merged). Later it was dcad1a16b, which deletes the
  old kernel, runtime, system and executor folders and the old socket, route-resolver, readiness, configurable and
  negative-route-advisable crates; merged at ab58b83f0 with his side for all of it (only Cargo.lock conflicted).
  The lock: the branch's, resolved again by `cargo metadata` on the rented machine (5855b95c0d0d672e): 18
  packages added, each at his lock's version. crates/nir/mesa/build_environment.rs is his move (meson_build.rs
  names it by `#[path]`). Every one of the 30 `crates/*/interface.rs` on his main, and every file of the 14 owner
  crate folders, is identical at the tip (MEASURED). It moved three more times (6e229a459 merged at b33c4c16d,
  b069a0691 at aa18fc20a, cc48bafa1 at 93b5c6f36): each only the channel and kernel-core interfaces and
  reviewable-answers.toml, no conflict, the lock unchanged. Every claim below is from aa18fc20a; the only change
  after it is that last merge of his channel interface and answers file, which no graphics package depends on
  (`cargo tree`, MEASURED: webgl, webgpu, shaders and the contained converters reach no wcontainers-channel).
- Volatile bytes: no call changed this run. Each call asks only for bytes its own length check keeps inside the
  view (READ): gpu interface.rs:283 and :300 read into a copy of `data.len()` bytes; interface.rs:411 writes a
  copy of `dst.len()` bytes; webgpu memory.rs:817 reads into a copy of `data.len()` bytes; memory.rs:664 and :821
  are `read_at` closures whose callers read parts of `0..len` only (`staging_from` the whole length,
  `write_now` parts of a view of exactly that length, `staging_rows` rows `write_texels` checked against the
  bytes); memory.rs:2256 writes `min(run, dst.len() - at)` bytes, nothing where `at` is past the end; the linked
  converters' implementation.rs:115 reads into a vector of the given length.
- The check's item 1 (a downlevel device without view formats): the interface allows a view as the sRGB twin of
  every format that has one (`TextureDesc::reinterpret`), and `Rgba8Unorm`, which every back end serves, has
  one; wgpu takes a texture with view formats only with `VIEW_FORMATS` (wgpu-core 30.0.2), which no OpenGL
  adapter has. So `WebGpu::new` now returns a `Result` and refuses such a device (every caller follows; the
  Direct3D 12 example's one line is listed in its commit). The downlevel test has no filter: it states the
  refusal, then makes a texture of every format, use and sample count answered on llvmpipe's EGL device as the
  back end makes them (`made_as`, now one function the back end and the test share) and a blending pipeline
  into each format answered blendable, all taken (358 textures, 15 formats). Plants R1 (the refusal gone), R2
  (inverted) and the check's D plants (D05's line is gone) 10 of 10 CAUGHT.
- Item 2: `*allowed = empty` and the `uses = empty` beside it decided nothing (`uses` starts empty); both gone.
- Item 3: `gs_viewport_only` (tests/linux/dxil.hlsl, dxc 1.10.2605.37) writes viewport 5 and no layer;
  `a_viewport_written_without_a_layer_reaches_the_draw` states each vertex record (the position, then the slot
  (0, 5, 0, 0)). Plant C07 CAUGHT.
- Item 7 (E03 and E04 caught only by the plant runner's time limit): a write counted short, or only its first
  vector kept, makes the C library write again without end, so every conversion that writes to standard error
  hangs, in every test binary of the crate (MEASURED again this run with a bounded assertion test). The write's
  gathering is now a function of its own (`gathered`) with a test of its own stating the bytes and the count of
  two vectors; the failed-assertion test awaits each run for its patience and ends its binary when one never
  returns. E03 and E04 run against that test: both CAUGHT by status, no hang.
- The WebGL suite (MEASURED, perf and timing jobs): 80% of a test's processor time is LLVM compiling
  llvmpipe's shaders (perf: libLLVM 80%, `LLVMGetPointerToGlobal`, 55% of a test making the device's probes),
  and the tests of one process run one at a time (1 thread 208 s, 12 threads 187 s; three processes at once 71
  s for the same tests). With llvmpipe's LLVM optimisation passes off (`GALLIVM_PERF=nopt`) all 761 tests pass
  and the suite takes 92 s and 114 processor-seconds against 355 s and 376: the mutation runs use it, each
  mutant a process of its own.
- Found by a mutant and fixed: WebGL captured a layout whose attributes GL ES cannot read as stored
  (`VertexFormatConverted`) with the unconverted program, and with the extension off changed program while
  transform feedback ran (GL error 0x502). The capture now runs the capture program's variant. Shared test
  `a_capture_reads_each_attribute_as_its_format_says` (bgra8unorm): recording, WebGPU on lavapipe and WebGL pass.
- Shader converters (cpp/): wasi-sdk 25 (arm64 Linux release, its own folder on the rented machine) rebuilds the
  committed converters.wasm byte for byte. The DXBC logger fault is gone: the list readers and `DxilToSpirv` take
  DXIL alone (a DXBC program is refused as no DXIL container; `DxilToSpirv` given DXBC failed the same assertion),
  the list readers' second logger and their DXBC path are removed (run 57's L52 with them), and the failed
  conversion's free of the SPIR-V is removed (L31: both routes free every buffer given). New tests: every
  texture kind and a program of no resource list in the views (L74, L80), unsigned division by zero
  (tests/division.rs, Direct3D's 0xffffffff, which lavapipe gives with and without dxbc-spirv's lowering, so
  X20 still survives: the option decides something only where a driver's unsigned division by zero differs,
  INFERRED). All of tests/linux built again (dxc, and vkd3d 2.1 as run 53
  builds it): the 38 committed programs are byte-identical. Not reached: the other 33 of run 57's 38 survivors
  (X07 needs fxc: vkd3d's shader model 5.1 constant buffer carries no dynamic-index flag, MEASURED).
- Suites at aa18fc20a, fresh clone, ARM64, --no-fail-fast (MEASURED): webgl 783 (522 library), GLES direct
  18, recording 770, lavapipe 480 with the known 3 failed (`bc_textures_read_back_as_written_and_bc6h_and_bc7_
  sample_exactly`, `programs_compute_in_16_bit_floats`, the window read) and 4 ignored, shaders 218 and 5
  ignored, converters 26; clippy, clippy-shaders, every fmt check, the converters' clippy and wasm32 exit 0;
  Cargo.lock 5855b95c0d0d672e before and after.
- Plants at aa18fc20a, each alone (MEASURED): C07 1 of 1; E03 and E04 2 of 2 by status; the WebGPU refusal and
  downlevel rules 10 of 10; this run's C++ (cpp/dxil.cpp's DXBC refusals and remembered module, L74, L80, X20) 6
  of 8. C02 survives: refusing what dxil-spirv's container reader cannot read before the parse of the blob, which
  refuses it too, changes only the reason where that reader logs one (run 57's L92, the same class). X20
  survives as above.
- cargo-mutants 27.1.0 over the run's diff at aa18fc20a (MEASURED): WebGPU 29 (23 caught, 6 unviable); WebGL
  `capture_vertices` 2 (2 caught); the contained converters 16 (12 caught, 4 time out: a write answered as
  fewer bytes than taken makes the C library write without end, E03's class); the converters' suite 2 and the
  shared suite 14 (7 caught; missed: 4 make `|` of distinct flags `^`, the same value, 1 makes the one-texel
  test's `needs` ask for nothing, which every device here has anyway, and 2 empty a test function); the shaders
  crate's and the contained tests' changes hold no mutant.
- The mutation bar over whole WebGL files, cargo-mutants 27.1.0 at aa18fc20a, each mutant its own copy and
  target folder, `GALLIVM_PERF=nopt` (MEASURED). Done: calls.rs 409 (400 caught, 5 time out, 4 unviable, 0
  missed), shader.rs 346 (311 caught, 2 time out, 33 unviable, 0 missed),
  host.rs 238 (232 caught, 6 unviable, 0 missed). A first pass at
  4a4c6e2ff found 13, 34 and 7 missed; each now has a test that states the outcome or its code is gone as
  deciding nothing: calls.rs's judge of redundant sets has tests of its own (calls_tests.rs); in shader.rs the
  indentation copied into two inserted lines, a check that main had begun, two names given to copies, a guard
  of depth on a variable whose type is a depth texture, a guard of constant components that validation gives
  already, two `binding.is_none()` guards, a direct location result no vertex program has, the empty emit before
  a read's call and the `0` arm of the conversion of no attribute are removed; tests state calls in every kind
  of block, a plain depth read's offset of each constant form and in a switch inside an `if`, a linear value's
  carrier declaration, the features of a cull distance, point size, dual-source blend, per-sample value, binding
  array and 64-bit float, the bytes transform feedback writes per output, the fragment shader compiled only for
  captures that draw, and the size uniform now starts at GL's zero; in host.rs a 16-bit loaded case, a minimum
  in a second row or layer (`a_minimum_past_the_first_row_or_layer_is_found`) and two rows of decoded blocks.
  Not reached this run (first pass not finished): format.rs, depth.rs, state.rs, kept.rs, platform.rs,
  outcomes.rs, restart.rs, held.rs, implementation.rs (2,088 mutants listed at 4a4c6e2ff), the rest of WebGPU
  and the shaders crate's readers.

## The fifty-ninth run (2026-12-12): the check's two blocking items and their siblings, the mutation bar on every WebGL file

- His main: cc48bafa1 at the start and before the last commit, already merged; all 29 `crates/*/interface.rs` on
  it and the owner crate folders are identical at the tip (MEASURED). Volatile bytes: no call changed; each keeps
  inside its view by its own length, as the fifty-eighth run lists. Every claim below is from fresh clones of
  a03785e70, the last code commit.
- P03 (an undeclared use of a converted format): `a_converted_format_refuses_a_use_it_does_not_declare` states
  the Invalid refusal of all 16 undeclared drawing and storage uses on a device with WebGPU's guarantees, the
  device still sound and a sampled texture of each format still made. P01 to P09 of the check: 8 of 8 CAUGHT
  (P04's line is gone).
- G02 (the capture's own `use_program`): the shared capture test captures again after a capture by another
  program. G01, G02 and five more plants of the capture fix (S02 to S06), with G04 to G06: CAUGHT. The refusals
  of runs 56 to 58 in WebGL (the variant that cannot be made or linked, the converted attribute naga did not
  write) have tests. G03 survives and is equivalent: GL starts a size uniform at 0, the 2D and 3D size helpers
  clamp it to 1, and WebGL makes no one-layer array view (no texture views), so no first set of a size of ones
  changes an answer. The cells now start at None.
- The check's other items: `copies & allowed` is gone (wgpu 30 gives every format both copies) and the comment
  says so.
- One defect found and fixed: a new WebGL device counted its own probes' routes as the guest's slow paths and
  queued warnings for them; `the_back_end_reports_its_context_extensions_and_frames` fails without the fix.
- The mutation bar (cargo-mutants 27.1.0, whole files, at a03785e70, `GALLIVM_PERF=nopt`):

  | File | Mutants | Caught | Missed | Unviable | Timeouts |
  |---|---|---|---|---|---|
  | format.rs | 204 | 190 | 8 | 6 | 0 |
  | depth.rs | 113 | 100 | 1 | 4 | 8 |
  | state.rs | 88 | 85 | 1 | 2 | 0 |
  | kept.rs | 83 | 27 | 17 | 39 | 0 |
  | platform.rs | 68 | 60 | 5 | 2 | 1 |
  | outcomes.rs | 108 | 65 | 11 | 32 | 0 |
  | restart.rs | 44 | 43 | 0 | 1 | 0 |
  | held.rs | 32 | 20 | 7 | 5 | 0 |
  | implementation.rs | 1383 | 1042 | 196 | 132 | 13 |

  The misses outside implementation.rs are flags of distinct bits joined by `^` in place of `|`, test helpers'
  usage flags this back end does not check, test helpers emptied, a failure message's example count, the
  `WEBGL_polygon_mode` call (ANGLE only), diagnostics (standard error, `Debug`), the library cache's lookup and
  the uniform block index GL never drops here. implementation.rs's 196 are open: copies within one texture,
  block uploads, the creation probes whose answer on llvmpipe equals the mutant's, depth and stencil copies and
  resolves, the destruction of held objects.
- C++: L02 and L92 are CAUGHT by `gives_the_first_reason_its_converter_logs` (inputs found by changing each byte
  of two shaders through the contained converters). 32 of the 34 survive; C02 is equivalent (dxil-spirv's
  container reader logs nothing, READ dxil_parser.cpp), L49 and L53 change only what the cache holds.

## The sixtieth run (2026-12-12): combined uses of a converted format, every flag-set test planted, WebGPU's small files under the mutation bar

- His main: cc48bafa1 at the start and before the last commit, already merged; no owner interface file changed
  (MEASURED). No volatile-bytes call changed this run. Every claim below is from fresh clones of pushed commits:
  the suites and the check's plants at 1c490369b, the last code commit.
- W04 (the check's blocking item: `contains` made `intersects` in `made_as`):
  `a_converted_format_asked_for_combined_uses_needs_each_declared` asks each of the 11 converted formats for
  every one of the 31 sets of sampling, drawing, storage and both copies on a device with WebGPU's guarantees,
  and states 133 made and 208 refused as Invalid, the device sound after each. W03, W04 and P03 CAUGHT.
- The check's other items: K06 and K07 (the TIMESTAMPS guards of `write_timestamp` and `timestamps_disjoint`)
  are CAUGHT by the timestamp test, which now writes into a set made while the feature was there; K15 (every
  face of a compressed cube upload at the first) is CAUGHT by
  `faces_of_a_compressed_cube_written_at_once_reach_their_own_faces`; K11's `all.sort()` is gone (the set it
  sorts is a `BTreeSet`).
- The siblings: every flag-set test in the track's production code planted by one rule (tools in the scratch
  folder, r60/tools/flagplants.py): `contains` made `intersects` and back, integer masks' `!= 0` made `== M`
  and back (Rust and WGSL alike), and every guard answering `Absent` made never to fire. A `contains` on a
  slice, string or set is found by rustc refusing `intersects` and dropped. A plant whose flag argument is one
  bit (a constant of one bit, from our bitflags, wgpu-types, naga or dxbc-spirv's flag enums) is equivalent
  by arithmetic (any of one bit is all of it) and listed, not run: 213 such sites. Run, at 8aaac1275:

  | Group | Run | Caught | Survived | Did not build |
  |---|---|---|---|---|
  | gpu | 2 | 2 | 0 | 0 |
  | recording | 25 | 15 | 7 | 3 |
  | WebGL | 47 | 19 | 8 | 20 |
  | WebGPU | 25 | 11 | 14 | 0 |
  | shaders | 26 | 4 | 21 | 1 |

  Every survivor tests one bit at run time (a loop over single flags, `1 << mip`, a wgpu feature, a
  `StorageAccess::STORE`), READ at each site, except eleven. Seven now have tests and are CAUGHT at 1c490369b:
  a write-only storage texture on WebGPU's guarantees (`LOAD | STORE` made any), the primitive number's
  location after either line route, and the five transform feedback guards of the replay routes (WebGPU
  has none). Four are open, all WGSL reached on Linux by no test: the tessellator's NaN test and its
  fixed-point conversion's NaN test (a NaN whose fraction is not all ones), its fraction test in
  `fxp_ceil`, and the filter's border test over three axes. The tessellator's suite is Windows only. The
  three recorder guards the generator spanned wrongly were planted again by hand: CAUGHT. Did not build: test
  code the prefilter's check did not reach, one GLSL type error, one misread mask.
- The mutation bar on whole WebGPU files (cargo-mutants 27.1.0, nixpkgs' lavapipe, each mutant in its own
  copy and target folder; at a5deba40f, whose WebGPU library files 1c490369b keeps):

  | File | Mutants | Caught | Missed | Unviable | Timeouts |
  |---|---|---|---|---|---|
  | wait.rs | 7 | 1 | 5 | 0 | 1 |
  | layout.rs | 51 | 46 | 1 | 4 | 0 |
  | edge.rs | 104 | 103 | 0 | 1 | 0 |
  | convert.rs | 38 | 28 | 0 | 10 | 0 |
  | blocks.rs | 236 | 227 | 0 | 9 | 0 |
  | vertex.rs | 99 | 88 | 0 | 11 | 0 |
  | packed.rs | 247 | 234 | 0 | 13 | 0 |
  | fill.rs (at 1c490369b) | 152 | 133 | 0 | 19 | 0 |
  | draw.rs (at 1c490369b) | 270 | 236 | 1 | 33 | 0 |
  | memory.rs (at 1c490369b) | 704 | 632 | 0 | 66 | 6 |

  layout.rs's miss (`texture_bit`'s bound) has a test and its plant is CAUGHT. wait.rs's five are the browser
  build's own code (JSPI), reached only by the browser suite, which did not run.
- WebGL: 26 of implementation.rs's 196 misses make `|` of distinct bits `^` (the same value). Four more,
  in `upload_blocks` (a face's bytes, the decoded upload's clipped width and height, each face's target),
  have tests and their plants (UB1 to UB4, with K15) are CAUGHT at 0373aff0b: the 8 by 8 compressed cube and
  `a_block_past_a_small_levels_edge_reaches_gl_as_the_level` (one BC1 block into a 2 by 2 level, natively
  and decoded). `timestamps_disjoint` made `Ok(true)` or `Ok(false)` is refused by the timestamp test, which
  states Absent without the feature (INFERRED from K07, CAUGHT; the mutant itself not run). The cfg(test) modules (held, kept, outcomes,
  calls) are test code and leave the counts.
- WebGPU draw.rs's one miss (`format != stored` made `==` in `resolve_impl`) is the browser's own branch
  (`cfg!(target_arch = "wasm32") && ...`): reached only by the browser suite, like wait.rs's.
- Not reached this run: WebGPU's implementation.rs and probe.rs's later changes, the shaders crate's readers,
  WebGL implementation.rs's other misses. The open misses, as one number (production code, not shown
  equivalent): 181. WebGL implementation.rs 164 (196 less 26 equivalent, 4 now tested, 2 timestamp
  mutants), platform.rs 5, state.rs 1 (ANGLE only), depth.rs 1; WebGPU 6 (the browser's own code in wait.rs
  and draw.rs); the flag sweep's 4 WGSL survivors. C++: 32 of run 59's 34 survive, 3 of them equivalent;
  of the check's C01 to C04, C01 is equivalent and C03 survives: 30 open.
- Commits: a8fb90b07, 8aaac1275, f265336af, 1c490369b, 0373aff0b; the claims at 0373aff0b: every suite as
  at 1c490369b but WebGL 798 (the new test), and the check's and this run's 19 plants CAUGHT (MEASURED, fresh
  clone). Tools on the machine only: cargo-mutants 27.1.0, deleted at the end. No hostile-guest suite exists,
  none was run. The linter did not run (it lives on the x86 machine).

## The sixty-first run (2026-12-13): the check's P7 and every enum rule swapped, the shaders crate's readers, WebGPU's implementation.rs under the mutation bar

- His main: cc48bafa1 at the start and before the last commit, already merged; no owner interface file changed
  and no volatile-bytes call changed (MEASURED). Every claim below is from fresh clones of e827fdca7, the last
  code commit (pushed).
- P7 (the check's blocking item: a load-only storage texture bound write-only, which lost the device):
  `a_load_only_storage_texture_is_bound_read_only` reads an `r32float` storage texture declared `read` on a
  device with WebGPU's guarantees and states 2, 4, 6, 8 written and the device Ok. P7 and its sibling P7b
  (bound read-write) are CAUGHT. The read-write arm had no test either: `a_loaded_and_stored_storage_texture_is_bound_read_write`.
- Its siblings: every arm of every rule that maps one of our enums to a wgpu or GL enum was swapped for each
  other value of its rule (tools/swapplants.py in scratch: one build holding every plant behind a run-time
  number, each plant then run alone against the whole package's test binaries). Before the new tests, on the
  rules not written out by name, the swaps that survived were: the read-write arm (3), the copy rows of the
  texture use table and the storage row of the buffer use table (11, which change nothing: both copies and
  storage are added to every texture or buffer anyway; the rows are removed), the presented row (5, now
  `a_converted_format_asked_to_be_presented_needs_drawing_declared`), WebGPU's blend factors (20 of 51 run;
  now a name table and the shared suite's `every_blend_factor_weighs_by_what_it_names`, which draws each factor
  as source and destination on every implementation), ASTC's channel (2), WebGL's blit masks' stencil and
  resolve arms (10: no stencil-only format is held in GL ES here, so the arms are removed and the mask is
  written once, `blit_mask`). At e827fdca7 (MEASURED): WebGPU 32 rules, 6,732 plants, 6,732 caught; WebGL 20
  rules, 5,421 plants, 5,420 caught. The survivor: a read back of a buffer staged as a pixel pack buffer
  rather than a copy buffer, which only WebGL's buffer types in a browser tell apart (open).
- The check's other items: B3 and B6 (a block upload at an offset past a level's edge, and its decoded rows'
  pitch) and B3's sibling in y are CAUGHT by `a_block_at_an_offset_past_a_levels_edge_reaches_gl_inside_the_level`;
  S3 by `cull_distances_beside_the_primitive_number_sit_after_it`; P1 by the presented test. G03 survives,
  equivalent as accepted. Plants at e827fdca7: WebGPU 8 of 8, WebGL 7 of 8 (G03), shaders 5 of 5 CAUGHT.
- The mutation bar (cargo-mutants 27.1.0, each mutant in its own copy and target folder, at e827fdca7):

  | File | Mutants | Caught | Missed | Unviable | Timeouts |
  |---|---|---|---|---|---|
  | webgpu probe.rs | 18 | 16 | 0 | 2 | 0 |
  | webgpu implementation.rs | 356 | 284 | 10 | 58 | 4 |
  | shaders container.rs | 172 | 157 | 4 | 10 | 1 |
  | webgl implementation.rs, the 396 mutants whose descriptions were open at run 59 | 396 | 228 | 140 | 27 | 1 |

  WebGPU implementation.rs's misses: nine are the window's own code (`surface_of`, `add_window`,
  `configure_surface`, `present`), reached only with a host window; `write_resource_table` takes a value of an
  uninhabited type, so no call reaches it (equivalent). container.rs's: `(bits >> 2) | 1` made `^` is
  equivalent (the bits are even); open: an operand index start without an extended opcode word, and the
  semantic index and register `place_system_values` copies. The readers were 42 misses at 27f956c67 before
  `tests/readers.rs`. WebGL implementation.rs: new tests for deleted shaders and programs, a texture's
  framebuffers, a sampler's parameters, a buffer's usage hint, texture storage targets and a long buffer clear.
- Open misses, one number: 157 in the files counted before (WebGL implementation.rs 140, platform.rs 5,
  state.rs 1, depth.rs 1, WebGPU's browser code 6, the four WGSL survivors), was 181; with this run's newly
  measured files, 170 (WebGPU's window code 9, container.rs 3, the WebGL read-back swap 1). C++: 30, unchanged.
- Suites at e827fdca7 (fresh clone, --no-fail-fast): WebGL 817, GLES direct 18, recording 776, lavapipe 493
  passed and the 3 known failures, shaders 225 and 5 ignored, converters 28; clippy, fmt, wasm32 exit 0;
  Cargo.lock unchanged. No hostile-guest suite exists; none was run. The linter did not run (x86 only).

## The sixty-second run (2026-12-13): his no-unwind buffer methods, the token fields' boundary bits, every bit-field reader planted

- His main: 60c38d78a merged first (a6bbf6d56: `no_unwind` on every executable buffer method, `Message::length`
  taking the message), then b2c3450ba before the last code commit (842989b8b: the old internet-protocol crate
  removed; the lock lost its three entries by cargo's own resolution, 327594502). Every `crates/*/interface.rs`
  and data file on his main is byte-identical at the tip; the branch's only other interface files are ones his
  main lacks (MEASURED). The test bytes in the shared suite (`Drifting`), the one implementation of the buffer
  traits in graphics, no longer panic: a request past the end changes nothing and is counted, and every test
  that hands them to a back end states that none was made. The buffer calls of graphics are unchanged and
  each still asks only for bytes inside its own length check (gpu interface.rs:283, :300, :411; webgpu
  memory.rs:664, :817, :821, :2256; the linked converters' implementation.rs:115).
- The check's blocking item: `an_instructions_words_give_their_fields_where_direct3d_puts_them` now reads each
  token field from words that set exactly its lowest bit, its highest bit, all of it, and the bits just below
  and above, with the stated maxima (opcode 0x7ff, length 127, dimension 31, 63 points, 3 indices, return type
  15), and bit 30 alone answers no extended word. The check's Z05, Z09 and Z10 to Z16, and container.rs's two
  other open misses (an operand with no extended words, the register a placed value takes), are CAUGHT, 11 of
  11 at the tip.
- The siblings: every bit-field or mask reader of the track's code got width one less and one more and shift
  one less and one more (evidence/r62/tools/bitplants.py: 263 plants, each alone under its whole suite).
  Survivors got tests: the shaders crate's program version (`a_programs_shader_model_is_its_version_tokens_low_two_nibbles`),
  dxbc-spirv's IR tokens and type bytes (`an_instructions_tokens_give_their_fields_where_dxbc_spirv_puts_them`,
  `loads_and_stores_take_their_references_before_their_literals`, `the_longest_tokens_hold_56_and_64_bits`),
  small floats (`small_floats_decode_by_their_fields`), stream output entries
  (`a_stream_entrys_packed_word_gives_buffer_first_and_count`), slots through buffers
  (`only_the_named_slots_storage_textures_go_through_buffers`), the recording device's packed vertex fields
  (`ten_ten_ten_two_words_give_their_four_fields`, `eleven_eleven_ten_words_give_their_three_floats`), the
  24-bit depth word, a second 10-10-10-2 element in the shared suite, and WebGL's attribute conversion text and
  its neighbour case. WebGL's read back now stages every buffer but an index buffer on the pixel pack target
  (the other-data type, WebGL 2.0 section 5.1), so the open read-back swap is gone with the choice it made.
- Results: shaders 85 plants, 58 caught first, 14 more by the new tests; recording 68, 46 first, 9 more;
  WebGPU 46, all 46 (one rewritten to build); WebGL 64, 59 (5 caught by their device loss when the generated
  GLSL stops compiling, which the runner's heuristic first called unbuilt). Equivalent, each READ: the
  recording sequence generator's option bits (11; random bits, any bit choice is valid), a 2-bit field read 3
  wide at bit 30 (2), a mantissa or sign mask one bit wide where the extra bit always equals the bit it is
  ORed into (B-mantissa-b, W-half-sign-c, W-f32-0-f, W-f32-1-f), the R11G11B10 decode's sign bit (W-f32-1-d:
  sampled unsigned floats are never negative), green's bit 11 in WebGL's small-float probe (only masked bits
  are read). Not reached (open): 12 shaders plants in generated shader code (the gather offset width, DXIL
  16-bit constants, pulled vertex masks and shifts, narrow texels through buffers), reached only by the
  Windows draw suites; 7 in nir (its SPIR-V reader and 16-bit shift mask), whose test targets do not build
  under `forbid` until GI8 part B.
- The mutation bar (cargo-mutants 27.1.0, each mutant in its own copy and target folder, at 703edec92, the last
  code commit):

  | File | Mutants | Caught | Missed | Unviable | Timeouts |
  |---|---|---|---|---|---|
  | shaders container.rs | 172 | 160 | 1 | 10 | 1 |
  | shaders ir.rs | 84 | 74 | 2 | 3 | 5 |
  | shaders builtin.rs | 93 | 89 | 2 | 2 | 0 |
  | gpu format_methods.rs | 8 | 7 | 0 | 1 | 0 |
  | recording draw.rs, `decode_vertex` and `small_float` | 85 | 84 | 1 | 0 | 0 |
  | conformance suite.rs, `Drifting` | 23 | 13 | 2 | 8 | 0 |
  | webgl implementation.rs, the run's diff | 4 | 0 | 0 | 4 | 0 |

  Every miss is equivalent: `|` made `^` of disjoint bits (container.rs's checksum, ir.rs's token assembly
  twice, builtin.rs's float assembly twice, recording's byte assembly), and `Drifting`'s two assertion helpers
  emptied (they are the check itself). ir.rs had 5 misses at 1a4d151f4; its literal starts and its longest
  tokens now have tests. The timeouts are hangs (a token reader that never advances). The same file's run
  also mutated 120 field deletions in the suite's test bodies; they are test code and are not counted.
- Open misses, one number: 166 on last run's measure (was 170: container.rs's 3 and the read-back swap are
  gone), and 19 newly measured places not reached (the 12 shaders and 7 nir plants above): 185. C++: 30,
  not reached this run (each still needs a hand-made container, fxc, or a converters.wasm rebuild).
- Suites at 703edec92 (fresh clone, --no-fail-fast): WebGL 818, GLES direct 18, recording 779, lavapipe 493
  passed and the 3 known failures, shaders 234 and 5 ignored, converters 28; clippy, fmt, wasm32 exit 0;
  Cargo.lock db9ef7992ea7c8a8 before and after. `unsafe` lines per crate identical to bb665ba6c (MEASURED).
  No hostile-guest suite exists; none was run. The linter did not run (x86 only).

## The sixty-third run (2026-12-13): recording's draws under the whole-file bar, every recording file after it, every error case given its text

- His main is still b2c3450ba (fetched at the start and the end, MEASURED); it is merged, and every interface or data
  file on it is byte-identical at the tip. The branch's other interface files are graphics ones his main lacks.
- The check's blocking item: draw.rs (changed last run by one visibility word) had 99 misses over the whole file. Each
  now has a test that states the right value from the rule it breaks, in `unit_tests/draws.rs`: comparisons by name,
  texel addresses by Vulkan's repeat, mirrored-repeat and clamp formulas, blend operations, clipping where an edge's
  distance is zero (values without perspective interpolated as seen on the screen), values without perspective
  affine on the screen, an unstated float interpolation taken as perspective, the far plane, positions divided by w,
  slope-scaled bias on two planes with each slope steeper (and its clamps), constant bias in steps of 16- and 24-bit
  formats and a fractional step, culling, per-sample shading at covered samples only, implicit level of detail over
  one level only, explicit levels and layers clamped to the view, linear filtering along a 3D texture's depth, the
  magnification filter at level of detail 0, a signed texture's sample type, a sampler bound where the program
  declares one, the bytes an indexed draw and an instance stream read (by the no-overwrite rule). A binding array
  is now refused at the draw (this back end has no resource tables); `Bindings::load` lost a guard that changed
  nothing.
- Every other production file of the recording crate then went under the whole-file bar (recorder.rs, program.rs,
  compute.rs, texel.rs, stream.rs, implementation.rs; sequence.rs is test code, `#[cfg(test)]`). New tests:
  `unit_tests/evaluator.rs` (each WGSL operator against Rust's own arithmetic, matrices and arrays read from
  buffers, `sign`, `step`, `normalize`, `cross`, `smoothstep`), `unit_tests/texels.rs` (every colour format from
  what its name says, out-of-range integers, sRGB, depth texels), and rules in `draws.rs`, `compute.rs`,
  `recorder.rs` and `calls.rs` (features at their limits, copy spans, read-back waits, surface calls in the
  stream, a 3D target's slice). The evaluator test found a defect, now fixed: a float of a matrix column read
  through a pointer path, where the module holds no type of the column, read the column's first float; the
  fix's own survivors (column 0 read by index, column 1 read whole) have reads of their own.
  Removed as reached by nothing: a 1D image size (no 1D view can be bound), a boolean read from a buffer (not
  host-shareable), a bare location result of a vertex program (it must return a position), a boolean stage
  value. The surface texture lost `COPY_DST`: the interface promises it is drawn into and shown, not copied into
  (the front and swap chain suites pass without it).
- The linter's `error_without_text`: every error case in the track's crates and the fronts it carries has a
  one-line text through `thiserror` 2.0.21 (his form): gpu `GpuError`; shaders `ConvertError`, `LoadError`,
  `StageError`, `Malformed`; nir `ConvertError`; the converters' `Failure`; Direct3D 11's and 12's `Error`; DXGI's
  `SwapChainError`. Hand-written `Display` impls they replace are gone. Linter at the tip: 42 such findings in
  these crates before, 3 after, all opengl's query handles (`Query`, `ActiveQuery`), the error of its Gallium
  driver's `begin_query` and `end_query`, which GI8 part B reshapes on the API track's trait; opengl does not build
  under `forbid`, so no change there can be checked.
- Those files went under the whole-file bar too. swapchain.rs got tests (`DXGI_SWAP_EFFECT` values, the size
  check, what destroy and resize release, back buffer usages, latency, retired frames, sync intervals); shaders
  got tests (a short cache file, the bare header, `rewrite`'s entry-point name, storage writes through texture
  arrays, every refused geometry variant, and a clip-distance pass-through that clamps no depth).
- Measuring fault found and fixed: cargo-mutants 27.1.0 runs its baseline on the mutated package alone but each
  mutant on every `--test-package`. Direct3D 12's suite fails 4 tests here with no plant (a path from before the
  crate moved, and its GPU-only tests refusing llvmpipe; the first also fails at c36df1af3, MEASURED), so a run
  including it counted every mutant caught. Those runs were discarded; the final ones use suites that pass with
  no plant (shaders 238, Direct3D 11 69, DXGI 20, recording 827).
- The mutation bar (cargo-mutants 27.1.0, each mutant in its own copy and target folder, all at 638424148, the
  last code commit; the three survivors of 9444805e2 were each planted by hand and caught before it):

  | File | Mutants | Caught | Missed | Unviable | Timeouts |
  |---|---|---|---|---|---|
  | recording draw.rs | 920 | 880 | 11 | 29 | 0 |
  | recording program.rs | 304 | 275 | 1 | 27 | 1 |
  | recording compute.rs | 80 | 78 | 0 | 2 | 0 |
  | recording texel.rs | 196 | 188 | 0 | 8 | 0 |
  | recording recorder.rs | 923 | 833 | 34 | 56 | 0 |
  | recording stream.rs | 11 | 4 | 0 | 7 | 0 |
  | recording implementation.rs | 0 | 0 | 0 | 0 | 0 |
  | shaders lib.rs | 70 | 56 | 6 | 8 | 0 |
  | shaders cache.rs | 121 | 75 | 0 | 46 | 0 |
  | shaders container.rs | 172 | 160 | 1 | 10 | 1 |
  | shaders stage/helper.rs | 549 | 190 | 274 | 85 | 0 |
  | DXGI swapchain.rs | 100 | 87 | 4 | 9 | 0 |
  | gpu error.rs, shader-converters interface.rs, Direct3D 12 lib.rs | 0 | | | | |
  | Direct3D 11 error.rs | 1 | 0 | 0 | 1 | 0 |
  | nir lib.rs | 1 | not run: nir's test targets do not build under `forbid` (43 errors), so the baseline fails | | | |

  Equivalent, each READ: `|` made `^` over disjoint flag bits, where `^` binds tighter than `|` (recorder.rs's
  feature list 25, texture usages 2, the surface's usages 1; swapchain.rs's back buffer usages 4; lib.rs's flag
  sets 6; draw.rs's byte and mask assembly 4; container.rs's checksum 1); a block of one texel, which every format
  the back end holds has (`for_rows` 2, `copy_texture` 2); `touch_slice`'s level, which only a 3D texture's depth
  reads and a 3D texture has one layer; `binding_layout_key`, which already returns the default;
  `vertex_format`'s `Uint8x1`, variant 0; `ends.1 >= 0`, which adds a range starting past its end; `area <= 0`
  twice, where area 0 has returned; `b.0 >= a.0` where `a.1 == b.1`, only for a vertex met twice, area 0; the
  visited box made larger (`<<` twice), whose extra pixels stay uncovered; `cast`'s `-0.0` made `0.0`, equal as
  floats. The timeouts are hangs (container.rs's token reader, program.rs's multiply test made `!=`).
  Open: helper.rs's 274, whose routes (`run_with` 191, tessellation, index words, stream declarations,
  antialiased lines, numbered primitives, cull distances) only the Windows draw suites run (INFERRED: those
  suites are `#![cfg(windows)]`); 13 of them are flag-operator swaps not yet judged one by one.
- Open misses, one number: 185 on last run's measure (draw.rs's 99, which the check measured, are closed: the
  honest start was 284), and 275 newly measured in files this run had to change for the linter (helper.rs 274,
  nir lib.rs 1): 460. C++: 30, not reached this run.
- Suites at 638424148 (fresh clone, --no-fail-fast, MEASURED): WebGL 818, GLES direct 18, recording 827, lavapipe 493
  passed and the 3 known failures, shaders 238 and 5 ignored, converters 28, fronts 149 passed and Direct3D 12's 4
  failures above; clippy (the track's packages, shaders, converters, fronts), fmt and wasm32 exit 0; Cargo.lock
  164d5d82ff35348b before and after (the run added `thiserror` to seven packages' dependency lists). `unsafe` lines
  per crate identical to c36df1af3 (9443 in all). No hostile-guest suite exists; none was run.

## The sixty-fourth run (2026-12-14): the check's four blocking items, the stage helper's routes on Linux, sibling arm plants

- His main is b2c3450ba (fetched at the start and the end; the UDP commit badf629ac is no longer on it), merged; every
  owner interface file, AGENTS.md, volatile-bytes, channel and standard-library-assumptions identical to it.
- Blocking items, each with a test stating the right value and the check's plant CAUGHT (fresh clones): stencil
  operations at 0 and 255 (R11, R13, R14, R15 and every arm made its neighbour, T1 to T8); a capture at a
  `capture_components` of exactly a `vec2` and a `u32` taken (R07); a frame latency of 16 taken and 17 refused (D05);
  error texts stated (S01, H03). H01 survives and is equivalent: `index_words` binds from any aligned place at or
  below the offset and passes the rest of the offset.
- `crates/shaders/tests/stage_routes.rs` (Linux, WebGPU on lavapipe) states every route of the stage helper by a
  model of Direct3D 11's rules sharing no code with it: input assembly of each topology (adjacency included, strips
  restarting), the geometry shaders of `geometry.hlsl`, stream output to four buffers and four streams with gaps,
  strides, room and statistics, the primitives each final draw draws (drawn on the device), cull and clip
  distances, flat values from the other end, primitive numbers, antialiased and aliased lines, patches into a
  geometry shader, 16- and 32-bit indices, a vertex shader writing storage, isoline tessellation with stream output,
  a geometry shader or cull distances after it, and the refusals by name.
- Mutation (cargo-mutants 27.1.0): helper.rs 549 mutants, 391 caught, 73 missed, 85 unviable, 0 timeouts (subset
  run at 3f71c67ea, its 83 survivors run again with the whole shaders suite at 830a004cc); draw.rs 920/880/11/29/0
  and program.rs 304/274/1/27/2 and container.rs 172/160/1/10/1 at 3f71c67ea, every miss equivalent as before.
- Sibling plants (each arm of a match without a wildcard made its neighbour's): 69 rerun at 830a004cc, 54 caught,
  15 survive (H01, Bpr027 and Bpr031 equivalent; 12 open).
- The hostile doubles' bytes no longer panic inside a buffer method (generator and the four generated crates).

## The sixty-fifth run (2026-12-14): the stage helper's layouts and stream declarations stated, every check plant caught

- His main: f73d3acef merged first (df2ce35d1), then 0aa6cf409 (9aa406f58; `SharedVolatileBytesMut::unsplit` is now
  `rejoin`, which no code of this track calls). Every owner interface file, AGENTS.md, volatile-bytes, channel,
  standard-library-assumptions and the two infallible crates identical to it (MEASURED, `git diff`).
- The stage helper (`crates/shaders/src/stage/helper.rs`): each buffer's size is one small function of its layout
  (`cull_layout`, `tessellated_bounds`, `geometry_layout`, `line_layout`, `numbered_layout`, `patch_layout`,
  `domain_layout`, `strip_list_bytes`), stated in a unit test with sizes where every sum and product differs, and
  refused past the words a program indexes; the final draws' counts come from the same layouts. The stand-in buffer
  is made in one place and holds one range per stream output buffer (range 0 also stands in for the index words).
  `index_words` binds the buffer's whole words from the alignment below the offset (the size is a whole number of
  words, so its mask is gone). A stream output gap may now span more than a register, as Direct3D's declaration
  allows; a value's components are checked against its register where its place is known.
- New tests: the stream declaration placed and refused as Direct3D does (a packed buffer, a start component, one
  buffer taking two streams, a stride not of whole words, 64 elements and 65); index words; `grow`; `destroy`;
  the line and numbered routes' clip distance slot; a patch's words; a draw with nothing to run; the helper's slow
  paths and the final draw's topology for each route; tessellated lines and points, turned and unturned, a geometry
  shader after tessellation, the hull's values read by the domain and geometry stages; a filled block too short for
  its streams; several draws through one helper.
- The recording back end: `IsNan` and `IsInf` are evaluated per component (SPIR-V's `OpIsNan`, `OpIsInf`). New
  tests: sampling with a bias (WGSL's `textureSampleBias`), built-in inputs refused by name, an abstract integer
  literal, a bitcast to `bool`, a load from no texture, a zero abstract integer, a `break` outside a loop, an
  unknown compute input, a signed store's two's complement bits, `abs`.
- Plants (each alone after a clean baseline, fresh clones): the check's N01 to N10, H01, A022, A023, R07, R11, R13
  to R15 and the recording siblings Bdr010, Bdr059, Bdr068, Bpr008, Bpr013, Bpr023, Bpr024, Bpr040, Bco005 all
  CAUGHT; the generated arm plants over helper.rs (28) and program.rs (61) caught but for A025 (a buffer given more
  usage than it needs, which every back end takes: equivalent) and Bpr027 and Bpr031 (identity casts: equivalent);
  each arm plant that did not compile was written again so that it does, and caught (Y001 to Y041, Bpr004).
- Mutation (cargo-mutants 27.1.0): helper.rs at 232f556a2 560 mutants, 461 caught, 13 missed, 86 unviable, 0
  timeouts (at a9688bd2d, before the gap fix: 566, 466, 14, 86, 0); program.rs at 3ded20ef5 304, 274, 1, 27, 2
  (both timeouts hangs). Of the misses: twelve are `|` made `^` between single-bit flags or disjoint fields (equal
  values); program.rs's `-0.0` made `0.0` compares equal as floats; one is open: the domain stage's point total
  asked with `STORAGE & COPY_DST` (no usage) passes because WebGPU's back end adds those usages to every buffer,
  and the only back end that checks usage (recording) cannot run the helper (no workgroup memory).
- Open misses, one number: 187 (was 271): last run's other areas 185 (not measured again), helper.rs 1, nir
  lib.rs 1 (not run). C++: 30, not reached this run.
- Suites at 232f556a2 (fresh clone, --no-fail-fast): WebGL 821, GLES direct 18, recording 845, lavapipe 494 passed
  and the 3 known failures, shaders 287 and 5 ignored, converters 29, fronts 153 passed and Direct3D 12's 4 known
  failures; clippy (the track's packages, shaders, fronts), fmt and wasm32 exit 0 (fmt-shaders' one difference, in
  a test, fixed at 852455788, where shaders, its clippy and fmt pass again). `unsafe` lines per crate identical to
  e379cb309 (9443 in all). No hostile-guest suite exists; none was run.

## The sixty-sixth run (2026-12-14): every helper buffer's usage checked by replay, the warnings bar met, WebGL measured again

- His main: 0aa6cf409 at the start (already merged), 019d0797b before the last commit (merged, b04e10281: his
  `warnings = deny` lints, two provided `is_empty` methods, his doc repairs). In his repair of the old
  `crates/gpu/src/reflect.rs` the link reads `crate::LogicOp::Copy`, which this layout does not export; the line keeps
  `crate::state::LogicOp::Copy`, which resolves. Every owner interface file identical to his main (MEASURED).
- Usage checked end to end: each stage route of `tests/stage_routes.rs` runs on WebGPU through the trace back end and
  its calls are replayed on the recording back end, which checks every rule of the interface (each buffer used only as
  its usage allows among them). `rules_kept` states that nothing but the recording back end's own limits is refused:
  workgroup memory, a store into a private variable, `arrayLength`, a load past a binding's range, points, lines and
  indirect draws, dispatches past 512 groups, and the test's own read backs of the helper's buffers. The tessellated
  draw is drawn as a front draws it (indexed indirect from the tessellator's buffers). A replayed frame now keeps every
  refused call (`Frame::failures`), and the recording back end names the rules broken (`Recorder::violations`).
- The stand-in buffer: each unbound stream output buffer binds its own range (WebGPU refuses writable bindings that
  alias), its stride at least the range's 16 bytes (`stand_in_layout`, `stream_out_ranges`, each stated by a test).
  A gap of no component is refused; a declaration of more than Direct3D's 512 entries is refused (its byte count
  cannot overflow), one of 512 taken.
- Every doc link of the track's packages resolves: under his `warnings = deny` and rustdoc's own lints, 13 packages
  check with all targets and document with 0 errors (MEASURED at 07b33cd87 and b04e10281).
- Plants (fresh clones, each alone after a clean baseline): the check's P11, P19, P21, P23, P24, P25 and the usage
  siblings of helper.rs and tessellate.rs (U01 to U19, T01 to T04): 29 of 29 CAUGHT at 07b33cd87. GeometryReplay's six
  usage requests (G01 to G06, `stage/replay.rs`) SURVIVE: only the Windows suites run its routes.
- Mutation (cargo-mutants 27.1.0): helper.rs at 07b33cd87 577 mutants, 471 caught, 12 missed (each `|` made `^`
  between single-bit flags or the declaration's disjoint packed fields: equal values), 94 unviable, 0 timeouts;
  trace stream.rs at a21ef92a7 74, 29, 0, 42, 3 (the timeouts hang a replay loop); recording implementation.rs 3, 3,
  0, 0, 0; WebGL implementation.rs at 7c207b9a7 (its code and tests unchanged to the tip but one doc line) 1377, 1070,
  162, 132, 13: 44 of the 162 are equal values (25 `|` made `^` between single-bit flags; 17 `|` made `&` and 2
  deleted fields in the usage of a texture or buffer the back end makes for itself, of which it reads only
  `TextureUsage::STORAGE` and, of a buffer, `INDEX`, `CAPTURE` and whether any use besides copies is present), 118 open.
- Open misses, one number: 170 (was 187): WebGL implementation.rs 118 (MEASURED, was 140), GeometryReplay's usage 6
  (MEASURED, newly planted), helper.rs 0 (was 1), the other areas of earlier runs 45 (not measured again), nir lib.rs 1
  (not run). C++: 30, not reached.

## The sixty-seventh run (2026-12-14): the geometry replay route on the recording back end, the recorder's broken rules stated in order, WebGL measured again

- His main 930d54984 merged (9ab96092a): his four data crates for the network crates, nothing else. Every owner
  interface or data file identical to his main (MEASURED with `git diff --name-status`; only graphics files his
  main lacks are added). At 9ab96092a, under his `warnings = deny`, the track's 13 packages check with all targets and
  document with 0 errors (MEASURED).
- `Recorder::violations()` is now stated with two broken rules in order (the rules test of copies and clears inside
  a pass) and through every `refused` check of the rules tests: the check's R03 (only the first rule given) and R04
  are CAUGHT.
- The geometry replay route (`GeometryReplay`, a front's route without compute) runs on the recording back end in
  `tests/stage_routes.rs`, against the same Direct3D model as the stage helper: stream output and drawn primitives of
  each geometry shader, a vertex shader alone streamed and drawn from its capture, indexed strips, cull distances,
  primitive numbers, antialiased and aliased lines, and the refusals (topology, adjacent strips, lines). The recording
  back end checks every rule as each call comes and finds none broken; a front's draw of the final records is checked
  through a capture of them (each buffer's `VERTEX` usage among them). The check's G01, G03, G06 and their siblings
  G02, G04, G05, G07, G08 (the records' texture without `SAMPLE` or `COPY_DST`) are all CAUGHT.
- The recording back end's evaluator runs private globals (each invocation its own, shared by the functions it calls)
  and WGSL's `extractBits` and `insertBits`; each stated by a test from WGSL's definition. With them the stage helper's
  replay no longer needs the private-store exception in `rules_kept`, which is gone.
- WebGL: new tests state the vertex stride limit, a 3D view's depth from its first level, a framebuffer name GL gives
  again, a sampler's levels of detail, ending a query none runs, the canvas surface's life, four separate capture
  targets, a query used again before its read back finishes, and every colour target written.
  targets, a query used again before its read back finishes, and every colour target written. The shared suite's
  four new tests pass on WebGL, the recording back end and lavapipe.
- Plants (fresh clones, each alone after a clean baseline): R01, R03, R04, R05, G01 to G08 CAUGHT (b6ddec82d);
  W01 to W03, W06 to W09, W12 to W16 and the compiling forms W05b, W10b CAUGHT (WebGL, 838 passed with no plant);
  W05, W10, W11 do not compile under `warnings = deny` (written again as W05b, W10b, W11b); W04 (the kept draw
  framebuffer not forgotten) SURVIVES: Mesa does not give the destroyed framebuffer's name again here; W11b
  survived at 4fa07d034; the old handle's present is stated since and W11b is CAUGHT at f038215cf, where R01, R03,
  R04, R05 and G01 to G08 are CAUGHT again. Suites at f038215cf (fresh clone, --no-fail-fast): WebGL 838, GLES direct
  18, recording 863, lavapipe 498 and the 3 known failures, shaders 292 and 5 ignored, converters 29, fronts 153 and
  Direct3D 12's 4 known failures; clippy, fmt, wasm32 exit 0; 13 packages check and document with 0 errors.
- Mutation (cargo-mutants 27.1.0): recording program.rs at b6ddec82d, whole file, 343 mutants, 277 caught, 2 missed
  (`|` made `^` over the disjoint bits of `insertBits`; `-0.0` made `0.0`, equal as floats), 62 unviable, 2
  timeouts (hangs). WebGL implementation.rs at 2f2c2a340, the 162 mutants missed at run 66: 123 still missed, 16
  caught, 23 no longer compile under `warnings = deny`. Of the 123, 44 are run 66's equivalents and 6 more are
  equivalent (READ): `binding_layout_key` already returns the default; a query read back never reads its `size`;
  the pass size only clips scissors, which GL clips to the framebuffer anyway (`gl_rect` twice, `begin_pass`'s
  level shift). 73 open (was 118).
- Open misses, one number: 119 (was 170): WebGL implementation.rs 73, GeometryReplay 0 (was 6), the other areas of
  earlier runs 45 (not measured again), nir lib.rs 1 (not run). C++: 30, not reached.
- `unsafe` lines per crate identical to run 66 (9443 in all, MEASURED). No hostile-guest suite exists; none was run.

## The sixty-eighth run (2026-12-14): WebGL's misses from 73 to 4, the replay route's and the gpu crate's files measured whole

- His main e9b2da2ec merged (18211421b): his guest executor, kernel core and processor architecture interfaces,
  nothing of graphics. Every owner interface or data file identical to his main (MEASURED with `git diff`); at
  18211421b and at the tip e1368cdc5 the track's 13 packages check with all targets and document with 0 errors
  under his `warnings = deny` (MEASURED, fresh clones).
- The check's blocking plants at cd63109fa (fresh clone, each alone after a clean baseline): R01, R03, R04, R05 and
  G01 to G08 CAUGHT (R02 does not compile), and W04 CAUGHT by the new binding test (MEASURED).
- WebGL, behaviour changed and stated: `present` on a lost device gives `DeviceLost` whatever the loss (the
  interface's rule that every later call fails the same way; it gave `OutOfMemory` for a memory loss); a copy
  within one subresource of a format GL neither copies out nor keeps on the host (32-bit floats without
  EXT_color_buffer_float) is refused by name as not built (its old route through a texture ended in a refusal
  anyway, MEASURED); the reset of the program in use when a program is destroyed is gone (ids are never reused).
  The depth sampling probe's judgement is a function of its own, stated like the storage probe's.
- WebGL, new tests (each from the interface's or GL's rule): eight colour targets with depth and stencil discarded,
  a query used again after its read back, a resolve into level 1 of a host-kept texture, a float copy of two
  wide layers, two 3D slices copied within a level, an empty pass's sample count, a drawn level's read leaving
  the other levels' host copy, attribute arrays across draws and buffers, immediates at their limit, fans and
  loops whatever the call's topology, point and line lists captured while drawn, a capture below vertex 0 and
  one short of room for its instances, indices copied from three layers and drawn, cube faces copied from a
  texture and from a buffer, a read back pending on its sync object, a timestamp's 64 bits, the stencil read
  with WEBGL_stencil_texturing (GL ES 3.2 has it), decoded cube faces written at once, a probe row judged lost
  when its copy fails, and GL's bindings kept after a bound texture is destroyed.
- Mutation, WebGL implementation.rs, whole file (cargo-mutants 27.1.0, 1368 mutants, each in its own copy and
  target folder): first half at 0e8b0ba99 and second half at 28f195533, the first half's misses and the 7
  mutants whose run met a full disk again at e1368cdc5; implementation.rs is the same at all three. 968 caught,
  70 missed, 320 unviable, 10 timeouts (hangs). Of the 70, 66 are equivalent (READ): usage requests of the back
  end's own textures and buffers (it reads only STORAGE, INDEX, CAPTURE and whether another use is there), `|`
  made `^` over disjoint bits, counters that only skip scans of no-ops (`twins`, `stale_buffers`), oversized
  scratch sizes and extents that draws clip and uploads clamp, `POINT_SAMPLER` made `Id::MAX` (the unit then
  holds that sampler), no two floats exactly half a 24-bit step apart, a `unit` uniform every depth copy program
  has, a resize to the same length, a never-read `size`, `reinterpret` and source sample count, the captured
  draw's index, and run 67's `gl_rect`, `begin_pass` and `binding_layout_key`. Open 4 (was 73): the draw's
  refresh gate (`stale_buffers > 0`, made `== 0`), the initial level range of a new texture (2), and
  `wait_read`'s browser-only branch (not compiled natively).
- Mutation, newly measured whole files: shaders stage/replay.rs 277 mutants at 0e8b0ba99 (177 caught, 44 missed,
  56 unviable), the misses again at cd63109fa and one at e1368cdc5: 30 caught, 11 equivalent (`^` over disjoint
  flags 8, the depth convention of a capture nothing draws, a whole-word floor of 0, a parity of `i + start`),
  15 open (the line route's clip slots, the records texture's growth and its limit, stream output's filled-size
  edges and advance, `nested_array`, near-plane clipping of lines, the records' byte size). gpu crate's own
  files (interface.rs, occlusion_methods, passes_methods, helpers_methods, reflect, reflect_methods, defaults,
  format, format_methods, caps_methods, resource_methods, shader_methods, slow) at f276c98f8, tested by the
  recording packages only: 466 mutants, 267 caught, 50 missed (13 `^` over disjoint bits), 149 unviable; trace
  implementation.rs: 87, 6 caught, 5 missed, 76 unviable.
- Open misses, one number: 107. On last run's measure 50 (was 119): WebGL 4, the other areas of earlier runs 45
  (not measured again), nir lib.rs 1. Newly measured: replay.rs 15, the gpu crate's files 37, trace 5. C++: the
  32 plants not reached (their job was stopped when the machine's disk filled).
- Suites at e1368cdc5 (fresh clone, --no-fail-fast, MEASURED): WebGL 864, GLES direct 18, recording 863, lavapipe 498
  and the 3 known failures, shaders 298 and 5 ignored, converters 29, fronts 153 and Direct3D 12's 4 known
  failures; clippy (track, shaders, fronts), fmt and wasm32 exit 0; fmt of the fronts 13 known differences.
  `unsafe` lines per crate identical to 2edf29bde (9443 in all, MEASURED). No hostile-guest suite exists; none
  was run.

## The sixty-ninth run (2026-12-15): the check's signed insert, WebGL's last native misses, the replay route's and the gpu crate's open misses planted

- His main is still 8bb8415ef (fetched at the start and at the end; an ancestor of the tip). Every owner interface or
  data file identical to it (MEASURED with `git diff`). This run changed tests only; no production code.
- The check's blocking item: a signed `insertBits` that ignored its new bits survived. The evaluator test now
  inserts non-zero signed bits (`insertBits(0i, 0xabi, 4u, 8u)` is 0xab0, `insertBits(0x0fffffffi, -1i, 28u, 4u)`
  is -1). The check's own plant P05: CAUGHT by `insert_bits_replaces_the_field_wgsl_names` (MEASURED at 7ce41899c).
- WebGL, three of the four open misses stated (MEASURED at 7ce41899c, each plant alone after a clean baseline of
  866): a draw from a twin's vertices after a copy reached only its index buffer reads the copied vertices
  (`stale_buffers > 0` made `== 0` CAUGHT); generating every level of a new texture sets no level range (the new
  texture's range made `levels + 1` and `levels / 1`, both CAUGHT). Open 1: `wait_read`'s browser-only branch.
- Trace: its 5 open misses are stated (a read back pending until a later submit, disjoint timestamps as the back
  end answers them, a resource table write refused by name): T01 to T05 CAUGHT (MEASURED at a5bc7af5a).
- gpu crate (plants that make the same edit as each open mutant, on the recording packages; MEASURED at a5bc7af5a
  and 8a874e7dc): new tests for the slow-path warning, the ring's very end and empty parts, a fan with restart, a
  tracker's open pass and generations, snorm integer twins mipped from -1, foreign twins refused, integer samples
  fitted, and a list whose halves differ. Of 37 open, 18 CAUGHT; 3 equivalent (READ: an empty part at the ring's
  end or at 0, both inside it; a primitive count over-estimated (2), which only splits more or sums on the host).
  The GPU summing of the occlusion counter (11), which the recorder never takes (it has no workgroup memory), was
  planted again on the WebGPU suite over lavapipe at da7124496 (baseline 498 passed and the 3 known failures): 8
  CAUGHT by the occlusion counter's tests; `end_into`'s copy on the GPU deleted is equivalent (READ: the other arm
  writes the same count after reading it back, it only waits). Open 7: the summing buffer's two usage flags made
  `&`, a line list's primitive count, an instance half's first instance, and the three point and line arms of
  `halves`.
- replay.rs (plants, shaders library and stage_routes, MEASURED at 8a874e7dc): the filled block's size and the
  counts' place on the replay route (6) and the records texture's byte size, growth and reuse (3) CAUGHT; the
  records texture remade when it still fits (`/`) is equivalent (READ: only a texture made again). At 301180625:
  the texture's limit (2) and `nested_array` CAUGHT, each by its own named test. Open 2: the line route's clip
  slots and the near-plane w of lines (no test draws a line with clip distances or across the near plane).
- Open misses, one number: 56 (was 107): WebGL 1, replay.rs 2, the gpu crate's files 7, trace 0, the other areas
  of earlier runs 45 (not measured again), nir lib.rs 1. C++ plants (32) and the whole-file bar over new files: not
  reached; the rented machine's disk was full from other jobs for most of the run (under 1 GB free three times;
  each time this run's job was stopped and its folders deleted).
- Suites at da7124496 (fresh clone, --no-fail-fast, MEASURED): WebGL 866, GLES direct 18, recording 873, lavapipe
  498 and the 3 known failures, shaders 301 and 5 ignored, converters 29, fronts 153 and Direct3D 12's 4 known
  failures; clippy (track, shaders, fronts), fmt, fmt-shaders and wasm32 exit 0; fmt of the fronts 13 known
  differences; `cargo check --all-targets` and `cargo doc` with `-D warnings` of the 13 track packages 0 errors under
  his `warnings = deny`. Cargo.lock 486de8c0f4514bb8 before and after.

## The seventieth run (2026-12-15): the ring's aligned fit, every `next_multiple_of` planted, the gpu crate's and the replay route's last misses, six shaders files under the mutation bar

- His main: 4a0b92c4a merged first (609fe0249), 9a07f6295 before the last commit (8f2cd90bd: byte sink and source,
  the channel on them, chain and slice crates). Every owner interface and data file is byte-identical to his main;
  this track builds against none of his new crates. At 609fe0249 the 13 track packages give 0 errors under `cargo
  check --all-targets` and `cargo doc` with `-D warnings` (his `warnings = deny`), no `#[allow]` added.
- The check's blocking item: `write_buffer_ring`'s fit now has a test whose alignment (6) does not divide the
  ring's 4 MiB: 8 bytes before the end the part wraps to 0 with a discard (`a_part_that_fits_only_before_its_alignment_wraps`).
  The check's K04 (A01 here) is CAUGHT. Siblings, one plant per `next_multiple_of` of the track's compiled code
  (the call dropped): the ring's padded total (`parts_padded_to_their_alignment_wrap_where_their_bytes_alone_fit`),
  its word floor for alignments under 4 (`parts_aligned_below_a_word_take_a_word_each`), the empty part's offset
  (now stated as 0), the part heads, `color_target_bytes`, the recorder's block-grid fit (a block format given by
  caps: `a_block_past_a_small_levels_edge_is_inside_the_level`; the recorder now refuses a corner off the block
  grid, which the comment there had assumed), WebGL's region fit and restart maxima (3), and WebGPU's 20 sites.
  All CAUGHT but one: the immediates size of a program, `.next_multiple_of(4)`, is equivalent (READ naga 30.0.2
  valid/type.rs:304-312: f16, the only scalar under a word, is refused in immediates, so every immediate type's size
  is a multiple of 4). New tests: immediates of 14 bytes reach the program padded (`immediates_short_of_a_word_reach_the_program_padded`),
  shadow attributes start at whole words (`shadow_attributes_start_at_whole_words`). The opengl crate's 13 sites
  are in no crate that builds under `forbid` (GI8 part B).
- The gpu crate's 7: the occlusion counter's primitives per topology, its halves of points, lines and strips and of
  instances (`defaults::tests`), and its GPU summing within its sum buffer's usage on the recording back end given
  8 bytes of workgroup memory (the dispatch's one refusal is its workgroup atomic, stated). All 7 CAUGHT.
- replay.rs's 2: the line route's records hold the clip distances' slot (`the_line_routes_records_hold_the_clip_distances_slot`);
  the near plane's multiple of w is now `near_w` with its test. CAUGHT (M07, R01, R02).
- The earlier areas, measured again where this machine reaches them (WebGL, at b5c1099e0 and 280352e10):
  `block_index` answering 0 is CAUGHT by a new suite test of three uniform blocks (Mesa lists blocks so that two
  swap back unseen); `report` writing nothing is open (it writes only to standard error); Held's `Debug` text, the
  EGL library cache found for another folder (it loads the same library again) and a configuration attribute EGL
  does not give read as 1 (EGL gives every attribute asked) are equivalent; `polygon_mode` is reached only on ANGLE.
  depth.rs's one is test code. Not measurable here: WebGPU's browser code 6, its window code 9, the four WGSL
  survivors, the 12 shaders plants of the Windows draw suites, nir 7 (INFERRED from their runs).
- The mutation bar (cargo-mutants 27.1.0 at 855a2aaba, each mutant in its own copy and target folder, the shaders
  suite): cache.rs 121 (38 caught, 0 missed, 83 unviable), common.rs 36 (20, 3, 13), stage/tessellate.rs 116 (25,
  18, 73), staged.rs 35 (20, 1, 14), typed.rs 34 (24, 7, 3), refusal.rs 0 mutants; no timeouts. The 29 misses
  planted again with new tests: 18 CAUGHT (typed entry stages and atomic words, a texture slot's store, the domain
  stage, a full storage texture array, a depth gather, the tessellator's declarations and buffers); 3 equivalent
  (`|` made `^` of disjoint usage bits); open 8: 6 sizes of the tessellator's buffers, its scan dispatch, and the
  gather offset's sign shift.
- C++ (run 59's 34 and the check's C01, C03, at 855a2aaba): 3 CAUGHT (X12, L02, L92), 33 survive; of them C02 is
  equivalent and L49, L53 only change what the cache holds: 30 open.
- W02 and V03 (accepted as equivalent earlier) are CAUGHT by today's tests.
- Open misses, one number: 50 (was 56). Measured: WebGL's browser-only branch 1, `report` 1, `polygon_mode` 1, the
  shaders files' 8. INFERRED: 38 of the earlier areas, nir lib.rs 1.
- Suites at 4a3609b71 (fresh clone, --no-fail-fast, MEASURED): WebGL 869, GLES direct 18, recording 884, lavapipe
  501 and the 3 known failures, shaders 307 and 5 ignored, converters 29, fronts 153 and Direct3D 12's 4 known
  failures; clippy (track, shaders, fronts) and wasm32 exit 0; `cargo check --all-targets` and `cargo doc` with `-D
  warnings` of the 13 track packages 0 errors; the ring's and the gpu crate's 17 plants CAUGHT again. At f1ca38d8c
  (the new tests formatted): fmt and fmt-shaders exit 0, recording 884, the shaders library with typed, rewrite and
  staged 93, clippy exit 0. Cargo.lock 0a0746d4cfbf2737 (his main's new crates) before and after each.

## The seventy-first run (2026-12-16): the ring's odd alignments, the check's three weak tests and their siblings, one path for run-time gather offsets, the tessellator's buffers

- His main merged twice (bb919da64 at 2480f7e9a, 03a9b46ff at aeab141ba; Cargo.lock taken as the union of both
  sides' new packages). Every owner file is byte-identical to his main. No graphics package depends on what changed.
- The ring (`write_buffer_ring`): each part now starts at the least common multiple of `align` and 4, and the fit
  check is the exact end from the head. Before, an odd alignment could start a part off a word and write its
  tail word past the ring's end (the check's Z01: 23 bytes before the end, 21 bytes aligned to 7). Since every
  start and every ring size is a multiple of 4, no tail word passes the end. The empty-parts branch is gone: the
  general path gives the same offsets. Tests: `a_part_of_an_odd_alignment_wraps_before_its_tail_word_passes_the_end`
  (Z01's numbers) and `parts_of_an_odd_alignment_start_at_multiples_of_it_and_of_a_word` (3, 6 and 5 give steps
  of 12, 12 and 20).
- The block grid: a 2 by 1 block format (Rgbg8Unorm given by caps) tells the axes apart, for writes
  (`a_block_wider_than_high_keeps_each_side_on_its_own_axis`) and for the three copies
  (`a_block_wider_than_high_is_copied_by_its_own_axes`). The check's Q07 and Q08 are CAUGHT, and so is every site that
  pairs a block's width or height (the level bound, the row length, the first byte and row, the region's rows,
  `level_rows`, `write_texels`, and the copies), each planted. copy_buffer_to_texture's span, which sets only the range
  a NoOverwrite write must not cover, is stated too (`a_copy_into_a_wide_block_format_uses_the_rows_it_reads`).
- `OcclusionCounter::primitives` over several draws is the saturating sum (`the_occlusion_counter_sums_the_primitives_of_its_draws`):
  the check's O04 is CAUGHT.
- Typed buffers' atomics: a float view written only by an exchange takes atomic u32 words, and an atomic alone into a
  view bound read only (a texture slot, or a storage slot whose variable allows only loads) is malformed. The
  check's N07 and N08 are CAUGHT.
- Run-time gather offsets (`gather4_po`) now take one path. The naga reader keeps the offset as given, and
  `common::gather_offsets` moves the coordinate by its low six bits, signed, for the DXIL route (called in
  `dxil::lower` after the arrays are split) as for the NIR route. The reader's own copy of the rule is removed, and so
  is the DXBC route's shift, which re-extended what dxbc-spirv's `SBitExtract` had already taken (READ
  dxbc_converter.cpp, programmable offsets). New: `cs_gather_offsets` in tests/linux (dxc 1.10.2605.37 and
  vkd3d-compiler 2.1, which give the committed cs_texels_and_images.dxil and cs_flow.dxbc byte for byte) and
  tests/gather.rs, which runs it on lavapipe through both routes and in the common form
  (`tests/own/gather_offsets.wgsl` with its offset made a run-time value). Offsets 63, 1, -1 and 66 gather the texels
  Direct3D's rule picks. common.rs:201, cargo-mutants' last miss there, is CAUGHT.
- The tessellator on lavapipe: 100 triangle patches at factor 1 (more than one workgroup) make one triangle each at the
  domain's corners, and two quad patches at factor 64 make 65 * 65 points and 24576 indices each, every index naming
  its own patch's points. The scan pass's one group and the points' and indices' sizes are CAUGHT. The counts and
  indices sizes made larger only cost memory. Taking the header's 4 words off the indices bound stays inside its
  slack: a factor-64 quad uses 24576 of the 26136 words it reserves (measured for quads; for the other domains INFERRED).
- Plants (each alone after a clean baseline, fresh clones of pushed commits, MEASURED): ring 7 of 7 CAUGHT; the
  block axes 15 of 15 CAUGHT (8 single swaps did not compile under `warnings = deny` and were planted as pairs); the
  occlusion sum 2 of 2; typed atomics 3 of 3; gathers 6 of 6; the tessellator 5 of 7 (the counts buffer made larger,
  and the indices bound short of its header's 4 words, survive as above).
- cargo-mutants 27.1.0: crates/gpu/interface.rs whole at d292819 (unchanged since), 75 mutants, 45 caught, 2 missed
  (`|` made `^` of disjoint usage bits: equivalent), 28 unviable, 0 timeouts; the lines this run changed in the
  shaders crate, 5 mutants, all unviable. naga is not a workspace member, so its changed lines have hand plants.
- Open misses, one number: 42 (was 50). Closed: common.rs:201 and the tessellator's 7 (5 CAUGHT, 2 equivalent: a
  larger buffer, and 4 words inside the bound's slack). Measured open: WebGL's browser-only branch 1, `report` 1,
  `polygon_mode` 1. INFERRED 39: WebGPU's browser code 6 and window code 9, the four WGSL survivors, the 12 shaders
  plants of the Windows draw suites, nir 7 and nir lib.rs 1.

## The seventy-second run (2026-12-16): the check's five survivors, the WGSL survivors, what the DXIL route reports, dxil.rs and stage.rs under the mutation bar

- His main b519060b1 merged first (d382246c6, "merge his main"); it is still his main at the end. Every owner
  interface and data file is byte-identical to it. No graphics package depends on what changed.
- The check's five survivors, each with a test that states the right outcome, and each plant CAUGHT at 6e76961f1
  (fresh clone, each plant alone after a clean baseline, MEASURED):
  - The ring's growth (`let total = end_from(0);`): a new ring holds parts of 4 MiB - 31 and 16 bytes at align 32
    with their padding, so it is made 8 MiB and the second part starts at 4 MiB
    (`a_new_ring_is_made_large_enough_for_its_parts_and_their_padding`). R06 and three siblings (the padding left
    out, the default size kept, a short ring kept) CAUGHT. The comment that said the ring's size is a multiple of
    lcm(align, 4) now says what the safety needs: a multiple of 4.
  - Six gather bits: `cs_gather_offsets` now also gathers at offsets 33 and 18, which move otherwise under five bits
    or seven, on a texture 64 texels wide so no move is clamped. G90 (five bits) and G94 (seven) CAUGHT on all
    three routes.
  - The order of `gather_offsets` after `arrays::split`: new `cs_gather_offsets_of_element` gathers from an element
    of a texture array; D02 (the call moved before the split) CAUGHT.
  - Typed atomics' operations: `tests/own/typed_atomics.wgsl` runs every operation `typed` makes, on lavapipe, on
    an r32uint and an r32sint view, with the values HLSL's Interlocked operations give. N73, N74, N75 and the six
    other arms (N76 to N81) CAUGHT.
  - An indirect draw's primitives are unknown (u64::MAX), alone and after other draws. O72 and O75 CAUGHT.
  - Sibling of the ring: WebGPU's staging ring (`Ring::region`); its four plants (WR1 to WR4) CAUGHT by the
    existing test.
- The four WGSL survivors: closed. The tessellator's NaN test: a NaN factor with a fraction not all ones culls its
  patch (MK175 CAUGHT). `fxp_ceil`: fractional even partitioning takes 3.0 to 4 segments (MK182 CAUGHT). The
  filter's border test over three axes: tests/filter.rs samples a 3D texture past each face through a border
  applied in the program (MK187 CAUGHT). The fixed-point conversion's NaN branch is reached by nothing (every
  factor is culled or clamped first, READ) and is removed.
- nir's corpus test had an unused parameter (an error under `warnings = deny`); it is removed. nir's test targets
  still do not build under `forbid` (43 `unsafe` blocks, MEASURED), so nir's 8 open misses cannot be measured here.
- What the DXIL route reports beyond a program's code, new tests/extras.rs and five Linux pixel programs: a compute
  program's workgroup size; a pixel program's side effects and discards in an if, a loop, a switch or at the top;
  a geometry program's replay form is a vertex program. pixel_extras now walks blocks with the shared
  `variant::each_block`, and dxil.rs's own copy of that walker is removed.
- Two refusals in `unconverted` were reached by nothing: `nonfinite::calls` and `components::rows` run first and
  make or refuse those forms. Both are removed; tests/dxil_forms.rs states that no literal stays infinite and that
  every uniform array steps by 16 bytes.
- Direct3D's float to integer rule on lavapipe (`cs_float_to_int`): NaN, both infinities, 2^31, values past the
  limits, negative values into unsigned. The unit test also converts in a function before the entry point.
- cargo-mutants 27.1.0, each mutant in its own copy and target folder, the shaders suite on lavapipe (MEASURED):

  | File | Mutants | Caught | Missed | Unviable | Timeouts |
  |---|---|---|---|---|---|
  | crates/shaders/src/dxil.rs whole, at 6e76961f1 (two shards) | 275 | 145 | 31 | 99 | 0 |
  | crates/shaders/src/stage.rs whole, at 9f195bd50 (unchanged since) | 323 | 172 | 45 | 106 | 0 |

  dxil.rs's 31: the stage values' reflection (interpolation, built-ins, placed values) 18, the clip link flag 1,
  `unconverted`'s struct argument and subgroup barrier 2, the register layout a compute program skips 1
  (equivalent: a compute entry point has no located value, READ), `helper_invocations`' struct arm 1, a helper's name 2
  (a label only), `draw_bases`' name 1, entry-point index arithmetic with one entry point 2, `bindings` 2,
  `output_interpolation` 1. stage.rs's 45: the line route (`line_drawing` 9), `vertex_as_compute` 6,
  `passthrough_of` 6, `capture_program_for` 4, `read_slots` 3, and 9 others; these are the WebGL replay routes.
- C++ plants at abc8b3b6 (36): 3 CAUGHT (X12, L02, L92), 33 survive; of them C02 is equivalent and L49, L53 only
  change what the cache holds: 30 open, as before.
- Open misses, one number: 38 on last run's measure (was 42): the WGSL 4 are closed. Measured open: WebGL 3, nir 8
  (the suite does not build). INFERRED 27: WebGPU's browser code 6 and window code 9, the 12 shaders plants of the
  Windows draw suites. Newly measured: dxil.rs 31 and stage.rs 45; of this run's own plants, 3 stay open (the
  float conversion's low bound at `<=`, equivalent: -2^31 and 0 convert exactly; the unsigned low bound, which
  WGSL's own clamp hides and GLSL needs; `components::rows`, which no Linux program reaches).
- Suites at 6e76961f1 (fresh clone, --no-fail-fast, MEASURED): WebGL 869, GLES direct 18, recording 892, lavapipe
  501 and the 3 known failures, shaders 327 and 5 ignored, converters 29, fronts 153 and Direct3D 12's 4 known
  failures; clippy (track, shaders, fronts), fmt, fmt-shaders and wasm32 exit 0; fmt of the fronts 13 known
  differences; `cargo check --all-targets` and `cargo doc` with `-D warnings` of the 13 track packages 0 errors,
  nir's library 0 errors. Cargo.lock d802e014bbff81bb before and after.

## The seventy-third run (2026-12-16): the check's four survivors, tessellator points and bounds, the DXIL route's stage values

- His main f144a82fe (it moved during the run) merged last (7a8005df6, "merge his main"). Every owner interface
  and data file, AGENTS.md and reviewable-answers.toml are byte-identical to it. No graphics package depends on
  what changed.
- The check's four survivors, at 7a8005df6 (fresh clone, each plant alone after a clean baseline of shaders 342
  passed and 5 ignored, MEASURED):
  - P05, texel atomics as a pixel program's side effect: new `ps_texel_atomic` (InterlockedAdd on an
    RWTexture2D<uint>, through its texel buffer) reports `side_effects: true`. CAUGHT by
    `a_pixel_program_reports_its_writes_and_discards_wherever_they_lie`.
  - T07, a NaN inner factor: the clamp is now one plain function (a NaN or a factor below the bound takes the
    lower bound, one above the upper); `tess_min`, `tess_max` and `flush` are gone (their zero-sign and NaN
    branches were reached by nothing: every bound is at least 1). The check's T07 text no longer exists; its
    effect on the new clamp (a NaN taking the upper bound, T07n) is CAUGHT by
    `a_nan_inner_factor_takes_the_lower_bound` (a triangle at 3 with a NaN inner factor: 10 points, 27 indices)
    and `a_nan_inner_factor_takes_fractional_evens_lower_bound` (a quad at 2 with NaN inner factors: the grid of
    0, 1/2, 1). Siblings C01 (a NaN kept), C02 (no lower clamp), C03 (no upper clamp) and C05 (fractional odd's
    upper bound 64) CAUGHT.
  - T08, fractional even's lower bound 2: `fractional_even_partitioning_takes_a_factor_below_two_as_two` states
    the right outcome (a quad at 1.5 is the quad at 2). T08 SURVIVES as an EQUIVALENT plant: under fractional
    even every factor in [1, 2] has a half factor in (1/2, 1] (exactly 1/2 is moved to 1), so its points are
    0, 1/2 and 1, as at 2 (READ, and the test passes under the plant, MEASURED).
  - T10, where points lie: four tests state every point of a quad from Direct3D's reference rule: fractional
    even at 3.0 (0, 3/8, 1/2, 5/8, 1), fractional odd at 2.0 (0, 1/6, 5/6, 1, to the nearest 2^-16), integer
    at 3 (0, 0x5555, 0xAAAB, 1 in 2^-16) and the 1.5 quad above. CAUGHT.
- Siblings in the DXIL route's report of a pixel program: `per_sample` had no test; new `ps_sample_index` and
  `ps_sample_input` run once per sample, `ps_plain` does not.
- The check's non-blocking item on dxil_forms (shape only): `cs_constant_component` now runs on lavapipe with
  a constant buffer of 1.0 to 8.0 and writes each value it picks at run time. An infinite constant's value is
  stated by `float_to_integer_conversions_take_direct3ds_rule` (`|x| < infinity`).
- dxil.rs misses: new tests/stage_values.rs states every input and output of `ps_modes` (each interpolation mode,
  signed and unsigned, primitive number, front face, coverage), `vs_modes` (instance number; struct outputs, with
  and without the pixel stage's modes asked) and `ps_float_and_uint` (an integer target is flat). New
  `ps_clip_read`: a pixel program reading clip distances is refused unless the link is asked and names at least
  one. `output_interpolation`'s retype of entry-point locals is removed: naga's reader makes the result with no
  local, and no pass before it adds one (READ).
- nir: its test targets still do not build under `forbid` (43 `unsafe` blocks); they move with GI8 part B.
- cargo-mutants 27.1.0 over crates/shaders/src/dxil.rs whole at 7a8005df6 (two shards, each mutant in its own
  copy and target folder, the shaders suite on lavapipe, MEASURED): 274 mutants, 161 caught, 14 missed, 99
  unviable, 0 timeouts (was 31 missed of 275). The 14: the compute arm of the register layout 1 (equivalent:
  a compute entry point has no located value), `unconverted`'s struct arm 1 and subgroup barrier 1 (reachable
  only through AMD's AGS barrier in dxil-spirv, READ: a test owed), `helper_invocations`' struct arm 1, two
  helper names 2 (labels only), the float conversion's function index 1, `direct3d_float_to_int` 1, `outline` 1,
  `placed_value`'s own mask 3 (no placed value lacks a signature element in any program built here), `bindings`
  2 (a class dxil-spirv never mismatches, and the slot limit's edge).
- stage.rs's 45 misses, run again at c839229 with the Direct3D 11 front's suite added: 3 caught by it, 43 still
  missed (the WebGL replay and line routes); stage.rs is unchanged since.
- Suites at 7a8005df6 (fresh clone, --no-fail-fast, MEASURED): WebGL 869, GLES direct 18, recording 892,
  lavapipe 501 and the 3 known failures, shaders 342 and 5 ignored (was 327), converters 29, fronts 153 and
  Direct3D 12's 4 known failures; clippy (track, shaders, fronts), fmt, fmt-shaders and wasm32 exit 0; fmt of
  the fronts 13 known differences; `cargo check --all-targets` and `cargo doc` with `-D warnings` of the 13
  track packages 0 errors. Cargo.lock d9fb71ac7444b776 (his main's) before and after.
- Open misses, one number: 38, as last run (none of them was run again here): measured WebGL 3 and nir 8;
  INFERRED 27, WebGPU's browser code 6 and window code 9 and the 12 shaders plants of the Windows draw suites.
  Counted apart, as before: dxil.rs 14 (was 31), stage.rs 43 (was 45), last run's own FI5, FI8 and DF1, and
  this run's T08 (equivalent).

## Run 74 (2026-12-17)
- His main c32978c45, then 800d759c7, merged (85b75a9e0, 31282a163); every interface file of his main, AGENTS.md
  and reviewable-answers.toml byte-identical at the tip. No graphics package of his changed.
- The check's five survivors are caught, each by a named test (shaders suite on lavapipe, fresh clone of
  0985e5a95, MEASURED): X11 and X18 (fractional odd raises an inner factor at or below 1 to 1 + 2^-16 once an edge
  is past 1: the inner ring lies on the corners), X13 (an isoline's density is clamped to 64), X14 (an integer
  quad's inner factor of 1 counts as even), X07 (clip and cull distances reflect as perspective floats). Their 27
  siblings (the frame rule per inner factor and per edge, the isoline bounds and rounding, the triangle's even rule,
  each built-in's reflection, the per-sample rule, the coverage argument) are caught but S22 (a vector built-in's
  kind taken as float), which is equivalent: the one vector built-in reflected is the position, a float4 by
  SPIR-V's rule.
- Removed as reached by nothing: the struct arms of `pixel_extras`' per-sample rule and of `helper_invocations`'
  coverage search; both routes give every entry-point input its own argument (naga's SPIR-V reader, READ, and
  the DXBC lowering's own argument code, READ).
- cargo-mutants 27.1.0, whole files at 0985e5a95, each mutant in its own copy and target folder, shaders suite on
  lavapipe (MEASURED): dxil.rs 272 mutants, 160 caught, 13 missed, 99 unviable, 0 timeouts; variant.rs 463
  mutants, 217 caught, 71 missed, 175 unviable, 0 timeouts. New tests then catch nine of the misses, each run as a
  plant at 6559491b0: the sampler slot limit (`ps_sixteen_samplers`, `ps_seventeen_samplers`), where constant
  buffers read as storage bind (`cs_constants_beside_views`, `cs_constants_past_storage`) and the linked-location
  rules of vertex and pixel programs.
- dxil.rs's 12 left: 6 with a reason (the compute arm of the register layout, three function names, the entry
  point index with one entry point, a resource class dxil-spirv never mismatches) and 6 open (the result struct
  arm, AGS's subgroup barrier, `outline` with a read in the entry point beside other functions, `placed_value`'s
  own mask 3). variant.rs's 63 left: 5 with a reason (Uniform's first binding is 0, twice; three function names)
  and 58 open, nearly all arithmetic of the programs a variant writes, which only the Windows draw suites run.

## Run 75 (2026-12-17)
- His main 118263972 was already in the tip; eca4c8ffc merged at the end (a27175da3; one Cargo.lock conflict, both
  sides kept). Every interface file of his main (44), AGENTS.md and reviewable-answers.toml byte-identical.
- The check's three survivors are caught (shaders suite on lavapipe, fresh clones of the pushed commits, MEASURED):
  T3 (the frame threshold at 1.5) by `fractional_odd_raises_the_inner_factors_for_any_one_edge_past_one` (an edge at
  1.25) and `fractional_odd_raises_the_other_inner_factor_for_one_just_past_one` (an inner factor at 1.25: the ring
  at 0xaab from either end); T8 (the all-ones quad under fractional odd) by `a_quad_at_one_is_two_triangles_over_its_corners`;
  V5 (one linked distance) by `a_pixel_program_reads_a_single_linked_distance`.
- Siblings, each run as a plant: the frame rule per edge and per inner factor of quad and triangle at 1.5 (6), the
  corner case's partitioning guard both ways for quad and triangle (4), each factor its guard compares (6, with
  `a_quad_with_one_factor_past_one_is_not_two_triangles` and the triangle's), the second triangle's corner, and the
  one-distance rule of the DXIL and DXBC routes (`clip_distances_a_pixel_program_reads_come_from_the_linked_values`
  now keys one distance): all CAUGHT; `> 0` to `>= 0` does not compile (u32).
- dxil.rs's 6 open misses are caught by four unit tests (the result structure's built-ins, a subgroup barrier in
  any function, a 1D read in the entry point beside another function, a value the signature does not name).
- stage.rs: 12 of its 43 misses caught (the line route's slot bits by `line_records_take_each_slot_by_its_interpolation`,
  the one-vertex-entry checks, the patch bound). The patch bound was one row and column past the most points a patch
  makes (n = factor rounded up + 3): it is now + 2, 65 a side at 64; one point fewer fails the tessellator's own tests.
- cargo-mutants 27.1.0 over crates/shaders/src/lower.rs whole (at e45ad48b5, four shards, each mutant in its own copy
  and target folder): 1199 mutants, 597 caught, 220 missed, 372 unviable, 10 timeouts. Of the 220: 8 caught since
  by new unit tests (the scalar refusals, a combined interpolation, the level-zero check), 3 removed with an unread
  list in `functions`, 4 equivalent (two `|` to `^` of disjoint bits, `f + 1` to `f * 1` in `call_order`, a
  function's name), 205 open.
- Open misses as one number: 145 to 127 on last run's set; 332 with lower.rs measured for the first time.

## Run 78 (2026-12-18)
- His main 2b28974cb (4a1ef228d), then 21403b426 (dca32b0d2), merged; every interface file of his main, the
  volatile-bytes folder, AGENTS.md and reviewable-answers.toml byte-identical (66 files, 0 differ). No graphics
  package of his changed (volatile bytes in spec and proof items only).
- The check's A10 and A11 are caught (shaders suite on lavapipe, fresh clone of 96c7f5786, MEASURED):
  `cs_thread_ids` is now a 4 by 2 group dispatched as two groups, and its invocations write their place in the
  group, their group, their index in the group and their place in the dispatch, each stated from Direct3D's
  definitions. Siblings, each a plant: every pair of the four compute built-ins swapped, the entry point's group
  size swapped, a declared size taken one side short, the compute arm of the reflected extras deleted, the place
  in the group's arm deleted (cargo-mutants' 1907:13): all CAUGHT.
- New: a float unequal to itself (`cs_is_nan`, dxbc-spirv's NaN test; both signs of NaN, infinities, a negative
  number), view counters taken, taken back and appended to (`cs_decrement` and `cs_atomics` of tests/own on
  lavapipe: the count before an increment, after a decrement), and the binary32 fields of crate::build against
  IEEE 754. Their plants (the NaN mask's sign, `>` made `>=`, a counter's increment and decrement swapped, the
  decrement's minus one moved or dropped four ways): all CAUGHT.
- Equivalent, READ: the exchange loop's `min` flag taking U_MIN and its I32 arm (3734:13), and the I32 arm of
  INC and DEC (3640:21): memory that takes an unsigned extreme is declared U32 (`declared_ty`), an LDS atomic
  names a DclLds (dxbc-spirv's ir.md), and INC and DEC come only from counters (dxbc_converter.cpp), which are U32.
- cargo-mutants 27.1.0, whole files at 83289b4e0, each mutant in its own copy and target folder, shaders suite on
  lavapipe (MEASURED): build.rs 85 (30 caught, 4 missed, 51 unviable), builtin.rs 93 (80, 2, 11), ir.rs 84 (70,
  2, 12), dxbc.rs 11 (5, 0, 6), converters.rs 7 (0, 0, 7); no timeouts. The misses again at 96c7f5786: build.rs
  30:68 (both) CAUGHT; 6 left, each equivalent: `|` made `^` over disjoint bits (build 47:80, builtin 252:71 and
  254:88, ir 206:23 and 216:30) and the helper block's span (12 bytes round to 16 by 8 or by 16).
- Suites at 96c7f5786 (fresh clone, --no-fail-fast, MEASURED): WebGL 869, GLES direct 18, recording 892,
  lavapipe 501 and the 3 known failures, shaders 417 and 5 ignored, converters 29, fronts 153 and Direct3D 12's 4
  known failures; clippy (track, shaders, fronts), fmt, fmt-shaders and wasm32 exit 0; fmt of the fronts 13 known
  differences; check and doc with `-D warnings` of the 13 track packages 0 errors. Cargo.lock 66290d9f60e99426
  before and after.
- Open misses, one number: 250 to 241 (lower.rs 145, variant.rs 58, others 38).

## Run 79 (2026-12-18)
- His main 97b730076 merged (2293da151); every owner interface file, crates/volatile-bytes, AGENTS.md and
  reviewable-answers.toml equal to it (MEASURED, `git diff` empty). No file of crates/gpu changed: the
  volatile-bytes call sites listed in earlier runs stand.
- The group size's depth: `cs_thread_ids` is now a 4 by 2 by 3 group dispatched as 2 by 2 by 2 groups, so every
  side of the group, of the group's place and of the place in the dispatch is above 1; each word is stated from
  Direct3D's definitions and the reflected size must be [4, 2, 3]. The check's Q07 and Q08 (a third side forced
  to 1), and a declared size taken two sides short: CAUGHT (MEASURED at 28b607fba, shaders suite).
- Direct3D's `ne`: dxbc-spirv turns a comparison only selects use into the inverse equality, so `cs_not_equal`
  uses it through a branch and a logical and. Q04 (an ordered `!=`): CAUGHT.
- Removed as reached by nothing: the exchange loop's unsigned arm (memory an unsigned extreme reaches is declared
  unsigned, so only a signed extreme meets the other signedness) and `atomic_op::SUB` (dxbc-spirv makes none;
  its synchronisation pass makes loads and stores only). New tests: `cs_barriers` (each of the six barriers
  orders its memory and waits only when synchronised, read from the converted module and run), `cs_atomic_forms`
  (atomics that only read or only write), the refusal of a typed atomic of the other signedness (vkd3d's build
  with its `atomic_umin` made fxc's `atomic_imin` in the test, checksum made again).
- Plants of the run, 28, on the whole shaders suite at 28b607fba (baseline 421 passed, 0 failed): all CAUGHT.
- cargo-mutants 27.1.0 over the lower.rs lines the run tested or changed at 28b607fba: 50 mutants, 38 caught,
  6 missed, 6 unviable. Missed: 1442:13, 2401:13, 2829:21, 5073:25 (already open), 3221:53 (`|` made `^` over
  disjoint bits, equivalent) and 3635:21 (the I32 arm of INC and DEC, equivalent as before).
- Whole files at 0df42ca73 (later commits change tests only): lower/evaluate.rs 138 (60 caught, 43 missed, 35
  unviable), lower/hull.rs 232 (139, 39, 54); no timeouts.
- Suites at 28b607fba (fresh clone, --no-fail-fast, MEASURED): WebGL 869, GLES direct 18, recording 892,
  lavapipe 501 and the 3 known failures, shaders 421 and 5 ignored, converters 29, fronts 153 and Direct3D 12's 4
  known failures; clippy (track, shaders, fronts), fmt, fmt-shaders and wasm32 exit 0; check and doc with
  `-D warnings` of the 13 track packages 0 errors. Cargo.lock 66290d9f60e99426 before and after.
- Open misses: 241 to 227 on the files counted before (lower.rs 145 to 131); evaluate.rs and hull.rs, reached
  this run, add 82 (309 in all).

## Run 80 (2026-12-18)
- His main f2c18af88 (pushed after his checkout's 97b730076, which it contains) merged (7b58339f4); every owner
  interface file, crates/volatile-bytes, AGENTS.md and reviewable-answers.toml equal to it (MEASURED, `git diff`
  empty). No file of crates/gpu changed: the volatile-bytes call sites listed in earlier runs stand.
- The typed signedness refusal, both ways: `typed_extreme` makes `cs_typed_signed_min`'s view `uint` or `int`
  and its operation each of `atomic_imax`, `imin`, `umax` and `umin`; the four of the view's own signedness
  convert and the four of the other are refused by name. The check's N19 (only a signed operation on unsigned
  texels refused) and N03 (only signed ones refused): CAUGHT.
- Typed atomics that only read or only write (`cs_through_forms`: an addition of 0 whose old value is used, an
  exchange whose old value is not, through a buffer of texels): the check's N09 (component 1 read) and N10
  (nothing stored): CAUGHT. Typed minimums and maximums are run and compared with Rust's `min` and `max` of the
  texels' type (`cs_through_signed_extremes`, `cs_through_unsigned_extremes`).
- A buffer is writable only through a view that writes it (`cs_buffer_access`: t0 read, u0 written, u1 only
  read; dxbc-spirv marks a view never written read-only): 776:29 (`||` made `&&`) and a flipped read-only test:
  CAUGHT.
- Plants of the run, 8, on the whole shaders suite at 78d441552 (baseline 424 passed, 0 failed): all CAUGHT.
- cargo-mutants 27.1.0 over the lower.rs lines the run's tests reach (768-792, 3583-3600, 3612-3629) at
  78d441552: 33 mutants, 24 caught, 6 missed, 3 unviable. Missed: 783:55 (`|` made `^` over disjoint bits,
  equivalent), 790:31 (`<` made `<=` on a register below 64: only a register of 64 or more tells them apart,
  open), and 1442:13, 2401:13, 2829:21, 5073:25 (already open or equivalent).
- The open misses of lower.rs measured again (cargo-mutants at 1fa95dbb5, every mutation of the open list,
  matched by mutation and function on any line): 225 mutants, 81 caught, 142 missed, 1 timeout, 1 unviable.
  Of the 168 listed in run 77, 142 still survive; less 20 equivalent (the 14 READ and 4 INFERRED of run 77,
  3221:53 and 3635:21) and 776:29, caught at 78d441552: 121 open (lists: evidence/r80/out/open-now.txt).
- Suites at 78d441552 (fresh clone, --no-fail-fast, MEASURED): WebGL 869, GLES direct 18, recording 892,
  lavapipe 501 and the 3 known failures, shaders 424 and 5 ignored, converters 29, fronts 153 and Direct3D 12's 4
  known failures; clippy (track, shaders, fronts), fmt, fmt-shaders and wasm32 exit 0; check and doc with
  `-D warnings` of the 13 track packages 0 errors. Cargo.lock 21fe056d5c39af7c before and after.

## Run 81 (2026-12-18)
- His main 5a6b9d7ae (pushed after his checkout's 97b730076, which it contains) merged (7d8f8f53a); every owner
  interface file equal to it. It changes no graphics file; crates/volatile-bytes did not change, and no file of
  crates/gpu changed, so the volatile-bytes call sites listed in earlier runs stand.
- The check's K01, K03 and K09 (a typed atomic's old value dropped, its read at element 0, its compare and value
  swapped): CAUGHT by `typed_atomics_give_the_texels_old_value` (`cs_through_old_values`: an addition and a
  compare-exchange whose old values are stored, as `uint` and with its view made FLOAT) and
  `a_typed_atomic_reads_the_texel_it_names` (`cs_through_read_elsewhere`). `cs_through_forms` now also runs with
  its view made SINT and FLOAT.
- K13 (a read-only storage image read by the wrong flag): CAUGHT by `a_storage_image_takes_the_access_the_program_makes`
  (`cs_image_access`: u0 only read, u1 only written, u2 both). K14, K15 and K16 and the same look at loads and stores
  (L1 to L3, S1, S2): CAUGHT by tests that place a typed view inside its buffer and shorten it
  (`cs_buffer_atomics`, `cs_placed_views`, `cs_placed_texels` through a storage buffer and through a texture).
- Every typed atomic form, its read and write too, is refused on a view of a format atomics refuse
  (`TexelBuffer::atomic_scalar`): before, an atomic read or write on an `Rgba8Uint` view converted while every other
  form was refused. This makes lower.rs's 4106:42 equivalent (READ: a one-component element is written alone).
- The DXIL route's bitcasts between an atomic's value kind and its view's are removed: dxil-spirv gives both the
  view's texel type (`emit_atomic_access_chain`), so nothing reached them (D3 survived; a float view's exchange
  converts with both `Uint`, MEASURED).
- Sixteen-bit typed stores (`cs_narrow_stores`, and `cs_through_2d` as `R16Uint`) keep their neighbours: lower.rs
  868:90 and 975:85, planted, CAUGHT.
- Plants of the run, 27, on the whole shaders suite at 244fd6d04 (baseline 433 passed, 0 failed, 5 ignored): 26
  CAUGHT; D2 (the compare-exchange's exchanged flag) survives and is equivalent (READ: naga's SPIR-V reader takes
  only the old value of a compare-exchange, front/spv/next_block.rs).
- cargo-mutants 27.1.0 over the run's changed source lines at 244fd6d04: 16 mutants, 5 caught, 0 missed, 11
  unviable. Whole lower/geometry.rs at 7d8f8f53a: 344 mutants, 216 caught, 41 missed, 87 unviable, 0 timeouts;
  the 41 run again at 244fd6d04 all survive (open, listed in evidence/r81/out/geomre81/missed.txt).
- Open misses of lower.rs: 121 to 115 (934:24, 4097:21, 4098:21 caught by cargo-mutants at 1888e0952; 868:90 and
  975:85 by plants; 4035:22 equivalent, READ: a storage coordinate always has three parts).
- Suites at 244fd6d04 (fresh clone, --no-fail-fast, MEASURED): WebGL 869, GLES direct 18, recording 892,
  lavapipe 501 and the 3 known failures, shaders 433 and 5 ignored, converters 29, fronts 153 and Direct3D 12's 4
  known failures; clippy (track, shaders, fronts), fmt, fmt-shaders and wasm32 exit 0; check and doc with
  `-D warnings` of the 13 track packages 0 errors. Cargo.lock 2ab452978c10023f before and after.
- His newer pushed main 4aa987ffe (byte sink, sink, channel and translator interfaces; no graphics file) merged
  at the end (21d30a985). At 21d30a985: check and doc with `-D warnings` of the 13 track packages 0 errors,
  shaders 433 and 5 ignored, recording 892, Cargo.lock 696fe1aee5b2850c before and after (MEASURED).

## Run 82 (2026-12-19)
- His main fef01137c merged first (34dc5526d; Cargo.lock's one conflict resolved by keeping the graphics packages
  and dropping the removed translation-records package), then d7ae62e25 (619ccdf48). Every owner interface file,
  crates/volatile-bytes, AGENTS.md and reviewable-answers.toml equal d7ae62e25. No file of crates/gpu changed, so the
  volatile-bytes call sites listed in earlier runs stand.
- The check's Q02 (the size guard of `TexelBuffer::atomic_scalar` removed): CAUGHT by
  `typed_atomics_on_a_format_other_than_one_32_bit_component_are_refused_by_name`, which now binds `R16Uint` and
  `R8Uint` too, and by the same formats in the typed route's and the storage route's refusal tests. Siblings, one
  plant per conjunct and arm: A2 (components), A3 (a view without atomic words, by a unit test of `atomic_scalar`),
  T1 to T3 (`texel_atomic`'s float arm, `written`, `narrow`; T2 and T3 by
  `only_written_views_of_narrow_elements_take_atomic_words_on_the_dxbc_route`): all CAUGHT.
- Q13 and Q14 (a DXIL atomic's layer dropped; a storage texture's view counted one layer long): CAUGHT by
  `a_texel_past_the_first_layer_through_its_buffer_is_its_own` (`cs_through_layers` as DXBC and DXIL,
  `cs_through_volume`).
- lower.rs 4035:22 is no longer called equivalent: a coordinate of more than three places is malformed, CAUGHT by
  `a_texel_named_by_more_than_three_places_is_malformed` (cs_through_volume's IR, its atomic given a layer).
- Q07 (the DXIL compare-exchange's `exchanged` field) stays: the stand-in's result is the two-member structure naga
  makes for a compare-exchange, so both members are written, and `exchanged` is what the structure means. naga's
  SPIR-V reader reads only the old value, so the plant is equivalent (READ, next_block.rs).
- New tests for open misses: structure addresses (`a_structure_address_names_its_member_and_at_most_a_component`,
  `a_group_shared_structures_vector_member_takes_each_component`), depth textures read plainly on both routes
  (`a_depth_texture_sampled_plainly_takes_only_a_whole_level`), the slot a level query names
  (`a_level_of_detail_is_asked_of_the_texture_named`), the DXIL route's named layer
  (`the_named_layer_reaches_the_pixel_shader_on_the_dxil_route`).
- Plants of the run, 33, each alone on the whole shaders suite at 619ccdf48 (baseline 442 passed, 0 failed, 5
  ignored): 30 CAUGHT. Survivors: F3 (lod.rs 212, a clamped sample of a depth texture taken; every clamped form is
  refused earlier by the depth reads, MEASURED for the implicit form: INFERRED unreachable), G4 (selected.rs 144, a
  signed layer variable; dxc refuses an `int` SV_RenderTargetArrayIndex, MEASURED: INFERRED unreachable), G6
  (selected.rs 219, an empty Emit; the module still validates and an empty Emit emits nothing: equivalent).
- cargo-mutants 27.1.0, whole dxil/{lod,depth,nonfinite,selected,aliases}.rs at 34dc5526d: 147 mutants, 57 caught,
  24 missed, 63 unviable, 3 timeouts. The open misses looked at, again at 619ccdf48 (by mutation and function, any
  line): 49 mutants, 25 caught, 22 missed, 2 unviable. The run's changed source lines (test code only): 0 mutants.
- Open misses: on the files counted before 334 to 326 (lower.rs 115 to 107: 936:29, 4233 four, 4677 three); the five
  dxil files add 13 (nonfinite.rs 10, selected.rs 2, lod.rs 1): 339 in all.
- Suites at 619ccdf48 (fresh clone, --no-fail-fast, MEASURED): WebGL 869, GLES direct 18, recording 892, lavapipe
  501 and the 3 known failures, shaders 442 and 5 ignored, converters 29, fronts 153 and Direct3D 12's 4 known
  failures; clippy (track, shaders, fronts), fmt, fmt-shaders and wasm32 exit 0; check and doc with `-D warnings`
  of the 13 track packages 0 errors. Cargo.lock f391b89d8d7c8c0a before and after.

## Run 83 (2026-12-19)
- His main is still d7ae62e25 (fetched three times, last before the last code commit); nothing to merge. Every owner
  interface file, crates/volatile-bytes, AGENTS.md and reviewable-answers.toml equal it. No file of crates/gpu
  changed, so the volatile-bytes call sites listed in earlier runs stand.
- The check's N01 and N02 (a depth texture's whole level sampled as level 0, DXIL and DXBC): CAUGHT.
  `a_depth_texture_sampled_plainly_takes_only_a_whole_level` now states, on both routes, the constant level each
  plain depth sample takes (1 for `ps_depth_whole_level`, 0 for `ps_depth_zero_level`) and the (0, 0, 1) each read
  is widened with. The same test catches N16c and N17c (DXIL widening) and S1b and S2b (the DXBC twin).
- The check's N06 and N07 (the DXIL route's layer never stored; a helper value read from member 0): CAUGHT.
  `the_named_layer_reaches_the_pixel_shader_on_the_dxil_route` states what is stored into each selection
  variable, with the key and without it. Its DXBC twin now states which argument or helper member each read
  takes (S3, S4 CAUGHT); S5 (the DXIL route's flag ignored) CAUGHT.
- G4 (a signed layer variable read as unsigned) is no longer INFERRED unreachable: the unit test
  `a_signed_layer_variable_takes_the_layer_by_its_bits` drives `finish` with an `i32` variable (S8 CAUGHT).
- N13b (a storage texture's view counted pitch * pitch * layers): CAUGHT by
  `a_texel_past_the_layers_rows_through_its_buffer_is_outside_its_view` (height past rows); siblings S6, S7, S9, S10
  CAUGHT.
- N15: `ps_line_lod` reaches the level query as a 2D texture (one_d runs first, dxil.rs 230 before 329), so the
  D1 arm of dxil/lod.rs was reached by nothing. It is removed: a 1D image there falls to the malformed arm. Plant
  N15b, which puts the arm back, survives, as code reached by nothing must.
- lower.rs 867:13: `a_storage_view_of_narrow_elements_only_read_takes_plain_words` (new DXBC `cs_read_narrow`,
  run on lavapipe) catches L867 and L867b.
- lower.rs 4646 to 4649 (the clamp guard): `a_clamp_is_taken_only_by_a_plain_sample_in_a_pixel_shader` (three IRs
  each given a clamp: a depth texture, a cube, a compute shader) catches C4646 to C4650.
- dxil/nonfinite.rs: five unit tests (an infinite double refused, a finite one kept; a splat; only infinite and NaN
  literals become calls; a finite part stays a literal; a private start value stored by the entry point only)
  catch NF1 to NF9.
- dxil/lod.rs's dimensions are now one match on the image type; the new DXIL `ps_volume_lod` and `ps_cube_lod`
  state that a 3D texture takes a level query and a cube is refused by name (L217, L218, L221, L222 CAUGHT).
- Plants of the run, 38, each alone on the whole shaders suite at a09edd531 (baseline 451 passed, 0 failed, 5
  ignored): 37 CAUGHT; N15b survives (it puts back the removed arm, which nothing reaches).
- cargo-mutants 27.1.0 at a09edd531, whole files (caught, missed, unviable, timeouts): dxil/lod.rs 26, 1, 8, 3
  (212, the depth clamp guard; the timeouts are the loops at 130 and 134); dxil/nonfinite.rs 26, 0, 17, 0;
  dxil/selected.rs 15, 1, 5, 0 (219, equivalent). First reached: dxil/components.rs 29, 12, 21, 0; dxil/one_d.rs
  13, 3, 36, 0; dxil/tessellation.rs 20, 11, 22, 0.
- Open misses: on the files counted before 339 to 323 (lower.rs 107 to 102, nonfinite.rs 10 to 0, selected.rs 2
  to 1); the three files first reached add 26: 349 in all.
- Suites at a09edd531 (fresh clone, --no-fail-fast, MEASURED): WebGL 869, GLES direct 18, recording 892, lavapipe
  501 and the 3 known failures, shaders 451 and 5 ignored, converters 29, fronts 153 and Direct3D 12's 4 known
  failures; clippy (track, shaders, fronts), fmt, fmt-shaders and wasm32 exit 0; check and doc with `-D warnings`
  of the 13 track packages 0 errors. Cargo.lock f391b89d8d7c8c0a before and after.

## Run 84 (2026-12-19)
- His main is still d7ae62e25 (fetched at the start and again before each commit); nothing to merge. Every owner
  interface file on his main, crates/volatile-bytes, AGENTS.md and reviewable-answers.toml equal it. No file of
  crates/gpu changed, so the volatile-bytes call sites listed in earlier runs stand.
- The check's X01 (a NaN in a constant read as infinity) and X02 (a shared variable starting at an infinity not
  refused): CAUGHT by `a_nan_or_negative_infinity_constant_keeps_its_bits` (two NaN payloads and minus infinity
  keep their bits) and `a_shared_variable_starting_at_an_infinity_is_refused`.
- X07 and X08 (a clamped sample's bias dropped; its gradients swapped, DXIL route): CAUGHT by
  `a_clamped_sample_passes_its_own_operands_on_the_dxil_route`, which states the constant gradients, bias and
  clamp each call of `clamped_gradients` takes (new DXIL `ps_clamp_bias`, `ps_clamp_gradients`).
- X09 and X10 (a level query or clamp outside a pixel program): CAUGHT by the unit test
  `a_query_outside_a_pixel_program_is_refused_by_its_own_name` (vertex and compute, each stand-in by its name).
- X23 (dxil/lod.rs 212, the depth texture's clamp guard) was reached by nothing and is REMOVED. A clamped plain
  sample of a depth texture is refused as DepthSampleGradient before it (`ps_depth_clamp`, and the new
  `ps_depth_bias_clamp`, `ps_depth_gradient_clamp`), and a clamped comparison by naga's reader (MinLod on a
  Dref sample, the new `ps_depth_compare_clamp`); the test states all four.
- dxil/components.rs: three unit tests drive `rows` on built modules and interpret the reader it makes: element i
  of a pair view is words 2i and 2i + 1, a float view through float rows takes word i unconverted, and four
  forms are refused (a float 8 bytes apart, three floats, rows of two words, a pointer loaded twice). 302:18
  (`>` to `>=`) is equivalent: every member access and every read of a view comes through a counted member 0,
  so with none counted both counts are 0 (READ).
- dxil/tessellation.rs: unit tests build the domain program dxil-spirv writes for a patch of none (dxc builds
  none from HLSL: it refuses `OutputPatch<T, 0>`, MEASURED exit 5): unread, its array of none goes with every
  pointer to it, its name and decoration; read through an element or copied whole, it is refused by name;
  `prepare` drops it only under a container of a patch of none (`ds_tri_none`), not of one point (`ds_tri`);
  a value of another shape is refused by its own stage's name.
- dxil/one_d.rs: `a_one_d_store_takes_row_zero_beside_a_two_d_store` (new DXIL `cs_line_store`) states that the 1D
  store takes (x, 0) beside a 2D store (339 CAUGHT). 332 (the entry point arm) stays open: dxil-spirv's stores
  sit in a function the entry point calls (MEASURED: stores per function [0, 1, 0]), so no DXIL program reaches
  it; a built module whose entry point stores is owed.
- lower.rs 1442 and 2401 (a function's name deleted) are equivalent: names are only identifiers (naga's namer,
  proc/namer.rs 304 and 320), and nothing in the crate looks a function up by name (READ).
- Plants: the check's seven on the whole shaders suite at 49b2e271c (baseline 462 passed, 0 failed, 5 ignored):
  X01, X02, X07, X08, X09, X10 CAUGHT; X23's text is gone with the guard.
- cargo-mutants 27.1.0 at 49b2e271c, whole files (caught, missed, unviable, timeouts): dxil/lod.rs 25, 0, 8, 3;
  dxil/nonfinite.rs 26, 0, 17, 0; dxil/components.rs 40, 1, 21, 0 (302, equivalent); dxil/one_d.rs 14, 2, 36, 0
  (332 twice); dxil/tessellation.rs 31, 0, 22, 0. First reached: dxil/geometry.rs 32, 6, 21, 0; dxil/staged.rs
  45, 2, 48, 0; dxil/widths.rs 28, 17, 15, 0.
- Open misses: on the files counted before 349 to 325; the three files first reached add 25: 350 in all.
- Suites at 49b2e271c (fresh clone, --no-fail-fast, MEASURED): WebGL 869, GLES direct 18, recording 892, lavapipe
  501 and the 3 known failures, shaders 462 and 5 ignored, converters 29, fronts 153 and Direct3D 12's 4 known
  failures; clippy (track, shaders, fronts), fmt, fmt-shaders and wasm32 exit 0; check and doc with `-D warnings`
  of the 13 track packages 0 errors. Cargo.lock f391b89d8d7c8c0a before and after.

## Run 85 (2026-12-19)
- His main is still d7ae62e25 (fetched at the start, before each commit and at the end); nothing to merge. The 66
  owner files (every interface.rs on his main, crates/volatile-bytes, AGENTS.md, reviewable-answers.toml) equal
  it. No file of crates/gpu changed, so the volatile-bytes call sites listed in earlier runs stand.
- The check's W03 (a plain clamped sample takes its clamp as a bias too) and its sibling W05 (a clamped cube sample
  refused by the cube level query's name): CAUGHT by `a_clamped_sample_passes_its_own_operands_on_the_dxil_route`,
  which now states the plain form's operands (no bias, 0; clamp 1.5; new DXIL `ps_clamp_plain`) and refuses a
  clamped cube sample as SampleClamp (new DXIL `ps_cube_clamp`).
- Z14, Z17 and Z15b (a whole load, a store, a call argument of the array of none not refused): CAUGHT. The domain
  unit test now uses the array once through every row of `POINTER_OPERANDS` (each access chain kind, load, store,
  copy out, copy in) and as a call's argument; seven sibling plants S01 to S07 on that table are CAUGHT too.
- Z06 (a member other than 0 of a constant view) and W10 (a view of 16- or 64-bit scalars): CAUGHT by new cases of
  `a_view_rows_cannot_read_is_refused`. components.rs's `chain` count (302, equivalent) is removed.
- one_d.rs 332: CAUGHT by `an_entry_points_store_takes_row_zero_beside_other_functions` (WGSL modules whose entry
  point stores to a 1D texture beside a function of their own, with and without a read made a helper).
- staged.rs `Ids::next`: CAUGHT by `fresh_ids_start_at_the_bound_and_the_bound_passes_them`.
- geometry.rs: the mode tables are stated against dxbc-spirv's `PrimitiveType` numbers; the stream mask is stated
  as 0b111 for `gs_rows_streams` as it is, with its emitted streams made 0, and with its declared streams made 0,
  and one stand-in function per stream (three).
- widths.rs: a module declaring a 64-bit type is refused by that type's name before naga reads it (the scan of the
  read module, reached only where the reader took a 64-bit type, is gone); new unit tests state the laid-out array
  refusal, the 16-bit stage value refusal (scalar and vector, input and output), the masked vector sum, which
  widths and constants change, and the refusal of an unlisted instruction with 16 bits at either end.
- Plants at 0097baf6a, each alone on the whole shaders suite (baseline 472 passed, 0 failed, 5 ignored): the check's
  W03, W05, W10, Z06, Z14, Z15b, Z17 and this run's S01 to S04, S05b, S06, S07 CAUGHT (S05 did not build: its
  constant went unused under `warnings = deny`).
- cargo-mutants 27.1.0 at 0097baf6a, whole files (caught, missed, unviable, timeouts): dxil/components.rs 35, 0, 21,
  0; dxil/geometry.rs 38, 0, 21, 0; dxil/one_d.rs 16, 0, 36, 0; dxil/staged.rs 47, 0, 48, 0; dxil/tessellation.rs
  31, 0, 22, 0; dxil/widths.rs 39, 0, 15, 0. First reached: dxil/evaluate.rs 71, 35, 110, 3; dxil/arrays.rs 69, 47,
  49, 0; dxil/buffer_arrays.rs 24, 5, 17, 0; dxil/registers.rs 70, 11, 59, 0.
- Open misses: on the files counted before 350 to 322; the four files first reached add 98: 420 in all.
- Suites at 0097baf6a (fresh clone, --no-fail-fast): WebGL 869, GLES direct 18, recording 892, lavapipe 501 and the
  3 known failures, shaders 472 and 5 ignored, converters 29, fronts 153 and Direct3D 12's 4 known failures;
  clippy (track, shaders, fronts), fmt, fmt-shaders and wasm32 exit 0; check and doc with `-D warnings` of the 13
  track packages 0 errors. Cargo.lock f391b89d8d7c8c0a before and after.

## Run 86 (2026-12-20)
- His main is still d7ae62e25 (fetched at the start, before each commit and at the end); nothing to merge. The 66
  owner files equal it. No file of crates/gpu changed, so the volatile-bytes call sites listed before stand.
- The check's P12 (more members of a view than reads pass): CAUGHT by `a_view_rows_cannot_read_is_refused`, which
  now also has a pointer to an element loaded by nothing and one component read through the element's pointer.
  P11, and P13 with its sibling P13b (rows of 64-bit or 16-bit words), CAUGHT by the same test.
- Siblings of P12, every count compared for equality in the shaders crate, planted `<` and `>` (K01 to K16): CAUGHT
  where the two counts can differ either way. New tests: two arrays of different lengths picked as a pair, a texel
  pointer left unused or serving two operations (`each_texel_pointer_serves_one_atomic_operation`), more linked clip
  distances than written, a narrow output widened to its format (`a_narrow_output_is_widened_to_its_formats_components`),
  the exact refusal of a stream with no emit function, and an instruction count that does not match
  (`the_instruction_count_must_match_the_instructions`). Equivalent, as the code makes one count never exceed the
  other: K03, K05 (images.rs:312), K09, K12 (targets.rs:71 and 159), K13 (geometry.rs:530).
- New unit tests: arrays.rs (equal values, constants, slot limits, texel pointers when typed, refusals at every
  depth, a sample picked at run time switching over the elements); buffer_arrays.rs (stores through a pick, a
  pointer passed to a function); registers.rs (pixel registers read by component, vertex rows and shared registers,
  target rows and signed padding); evaluate.rs (evaluations at any depth, w and its slopes, four samples' coverage
  and Direct3D's standard positions, linear, flat and array inputs, integer and built-in refusals, an invariant
  position, interpolation per sample, a centroid input with four samples).
- Code: evaluate.rs's `replace` rebuilds each block in one pass instead of keeping an index (no more timeouts);
  buffer_arrays.rs drops a guard its later `retain` repeats; arrays.rs drops a slice its zip already stops.
- cargo-mutants 27.1.0 at df101c6d1, whole files (caught, missed, unviable, timeouts): dxil/arrays.rs 114, 0, 49,
  0; dxil/buffer_arrays.rs 26, 0, 17, 0; dxil/components.rs 35, 0, 21, 0; dxil/registers.rs 81, 0, 59, 0;
  dxil/evaluate.rs 97, 2, 110, 0 (141 equivalent: a stand-in's value is a load the same function reads plainly;
  1069 open: two failing evaluations); ir.rs 68, 2, 12, 2 (206 and 216 equivalent: disjoint bits); measured again:
  lower/evaluate.rs 60, 43, 35, 0; lower/hull.rs 139, 39, 54, 0. First reached: dxil/images.rs 124, 35, 112, 0;
  variant/targets.rs 47, 26, 45, 0.
- Open misses: on the files counted before 420 to 323; images.rs and targets.rs, first reached, add 61: 384 in all.
- Suites at df101c6d1 (fresh clone, --no-fail-fast): WebGL 869, GLES direct 18, recording 892, lavapipe 501 and the
  3 known failures, shaders 497 and 5 ignored, converters 29, fronts 153 and Direct3D 12's 4 known failures;
  clippy (track, shaders, fronts), fmt, fmt-shaders and wasm32 exit 0; check and doc with `-D warnings` of the 13
  track packages 0 errors. Cargo.lock f391b89d8d7c8c0a before and after.

## Run 87 (2026-12-20)
- His main is still d7ae62e25 (fetched at the start, before the commit and at the end); nothing to merge. The 66
  owner files equal it. No file of crates/gpu changed, so the volatile-bytes call sites listed before stand.
- The check's I1 (a texel pointer serving two operations beside an unused one): CAUGHT by
  `each_texel_pointer_serves_one_atomic_operation`, which now has [2, 0], [0, 2] and [1, 2]. R3 (row 0 at every
  register): CAUGHT by `a_vertex_programs_output_rows_take_their_own_registers` (a whole output array and a packed one
  sharing its registers). R1 and R4: CAUGHT by `a_register_of_mixed_scalars_is_flat_unsigned_words`.
- Siblings: every `rows > 1` branch of `lay_out` planted (W1b to W6), all CAUGHT; a pixel input array got its own test
  (`a_pixel_programs_input_rows_are_read_from_their_own_registers`). Every dedup in the crate planted away (D1 to
  D6): D1, D2, D5 CAUGHT; D3 CAUGHT by a new `lower::tests::a_register_two_declarations_cover_takes_one_slot`; D4
  equivalent (the spill loop skips a value already spilled); D6 open (hull.rs:152: two hull values packed in one
  register, which needs an fxc-built form).
- ir.rs reserves nothing from decoded counts (a huge count aborted the process); `counts_past_the_bytes_given_are_no_form`
  CAUGHT both plants (C1, C2: `memory allocation ... failed`, SIGABRT). arrays.rs: a stale doc paragraph removed.
- New unit tests on open misses: images.rs (nested texel atomics, entry points after functions, every use of an
  image, atomic words, the texture route's refusal, coordinate components, a texel's index, counters, the
  compare-exchange name), targets.rs (a single float widened, the wrapper needed, an encoded output's zeros and
  sign extension), dxil/evaluate.rs (the first failing evaluation is the error, which closes 1069).
- Suites at 4f1bca714 (fresh clone, --no-fail-fast): WebGL 869, GLES direct 18, recording 892, lavapipe 501 and the
  3 known failures, shaders 514 and 5 ignored, converters 29, fronts 153 and Direct3D 12's 4 known failures;
  clippy (track, shaders, fronts), fmt, fmt-shaders and wasm32 exit 0; check and doc with `-D warnings` of the 13
  track packages 0 errors. Cargo.lock f391b89d8d7c8c0a before and after.
- cargo-mutants at 4f1bca714 did not finish: the rented machine went away at about 23:50 UTC with the three runs
  part way (images.rs 134 of 271 tried, 3 missed, all known equivalents or open; registers.rs, ir.rs and arrays.rs
  105 tried, 2 missed, the known ir.rs equivalents, 1 known timeout; targets.rs and dxil/evaluate.rs 157 tried, 1
  missed, the known equivalent 141). The whole-file counts are owed on the next machine.

## Run 88 (2026-12-21)
- His main is still d7ae62e25 (fetched at the start and before each commit); nothing to merge. No file of crates/gpu
  changed, so the volatile-bytes call sites listed before stand.
- The check r87 job ran at 0fb1cba82 on the new machine: its 20 plants gave 14 CAUGHT, 4 that did not compile under
  `warnings = deny` (K1, K2, K4, T3) and 2 SURVIVED (E1, K6). Their compiling forms K1b, K2b, K4b, T3b are CAUGHT.
  E1 is CAUGHT by `the_first_call_that_cannot_be_evaluated_is_the_error` (two failing calls in either order); K6 by
  `every_use_of_an_image_is_counted_wherever_it_stands`, which now stores in every kind of nested block.
- images.rs: the 1D arms of the size query and of a texel atomic's index removed (`one_d` makes every 1D image 2D
  before), the `unreachable!` of `found_in` removed (`texel_pointer` gives the coordinate), the through-buffer rule
  is `through_buffer` with its own test, and `each_cast_image_is_loaded_by_a_function_of_its_own` closes 934.
  `only_the_named_slots_storage_textures_go_through_buffers` takes every slot and all four, and reads back.
- registers.rs: an output's value is part of its `Value` (`Value<E>`), so the three `expect`s are gone.
- hull.rs: `the_registers_named_are_kept_in_order_each_once` closes D6.
- Suites at 9cdd72dc7 (fresh clone, --no-fail-fast): WebGL 869, GLES direct 18, recording 892, lavapipe 501 and the
  3 known failures, shaders 518 and 5 ignored, converters 29, fronts 153 and Direct3D 12's 4 known failures; clippy,
  fmt and wasm32 exit 0; check and doc with `-D warnings` of the 13 track packages 0 errors. Plants y88, y87, y87cc:
  37 CAUGHT, D4 SURVIVED (equivalent).
- cargo-mutants 27.1.0 at 9cdd72dc7, whole files: images.rs 282 (143 caught, 13 missed, 126 unviable); registers.rs
  146 (81, 0, 65); ir.rs 84 (69, 2, 12, 1 timeout); arrays.rs 163 (114, 0, 49); targets.rs 118 (55, 18, 45);
  dxil/evaluate.rs 209 (98, 1, 110); lower/hull.rs 232 (139, 39, 54); lower/evaluate.rs 138 (60, 43, 35).
- Later, his main moved to 0ddeae523 (the new volatile-bytes interface: every read and write takes a memory writer;
  the RefCell bytes are gone, `ExclusiveSlice` replaces them). Merged as 3eb0e25ac (Cargo.toml and Cargo.lock
  conflicts resolved by keeping both sides). 8e63cccbc follows it: `HeldBytes` and `HeldBytesMut` carry guest bytes
  with their memory writer through `write_buffer_from`, `write_texture_from` and `finish_read_into`; webgpu's held
  write source is an `FnMut`; the tests use `ExclusiveSlice`; the suite's `Drifting` takes the new signatures. NOT
  BUILT: the rented machine stopped answering at about 11:00 UTC and had not returned at 14:08 UTC. The fronts'
  own volatile-bytes calls (direct3d-11, direct3d-12, directx-graphics-infrastructure, component-object-model) are
  the API track's and were not changed.
