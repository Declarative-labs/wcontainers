# Native track status (restart of 2026-11-25)

Brief: pyro-parked/wcontainers-scratch/orchestrator/restart-2026-11-25/brief-native.md. Branch `native-restart`, cut
from `main` at 9fe98a6a6. Commit 6eab7518e brought from `origin/agents` (198bb11d6), by path: the four crates
(`crates/executor/implementation/{hardware-virtualization, hardware-virtualization-inside, host-process,
arm64-stop}`) and the six docs. `single_step.rs` came with its folder (agents' version; nothing edited). The
`instruction-port` branch has no edit in these folders yet (READ: `git diff --stat main instruction-port`, empty);
when it merges, every port hunk is kept.

## R0: inventory (no product code)

Measured on the rented Graviton4 (aarch64 Linux, rustc 1.99.0) with `arm-run --name native-restart`, jobs 12,
tree at 6eab7518e. Logs: pyro-parked/wcontainers-scratch/native-restart/r0/ (run1.out and run1/r0/: checks, the
linter's JSON; run2.out: the same checks with `--keep-going`). Job commands: native-restart/tools/r0-job.txt and
r0-job-2.txt. Load 1.1 at the start, 17.3 at the end of run 1, 11.4 at the end of run 2 (96 cores).

### Compiles or not (MEASURED, run 2, `cargo check --keep-going -p <crate>`)

No crate's own code reaches the compiler: each check stops in dependencies other tracks own. Run 1, without
`--keep-going`, named whichever of these failed first, which changes from run to run, so the table is run 2's.

| Crate | `--lib` | `--all-targets` | Dependencies that fail |
|---|---|---|---|
| arm64-stop | fails, 2 errors | fails, 2 | arm64 |
| host-process | fails, 352 | fails, 357 | arm64, kernel-linux; all-targets also processor-architecture-arm64, -conformance, distinguishing-state-generator-input-domain |
| hardware-virtualization-inside | fails, 353 | fails, 353 | arm64, kernel-linux, processor-architecture-arm64 (also its real target, `--bins --features kernel-test --target aarch64-unknown-none-softfloat`: 353) |
| hardware-virtualization | fails, 355 | fails, 360 | as host-process |

Error classes, by dependency:
- arm64 (1): "usage of an `unsafe` block" at crates/arm64/src/thread_state.rs:46 under the workspace `forbid`.
- kernel-linux (346): unsafe-ban errors (unsafe blocks, an `unsafe` trait implementation, E0453 `allow(unsafe_code)`
  overruled by `forbid`), E0277 `Vec<u8>` / `[u8]` not `VolatileBytes`, E0046/E0050/E0407 trait mismatches.
  Kernel track, KP1.
- processor-architecture-arm64 (2): E0053 `simulate_in_place` takes `&mut impl FnMut`, E0046 missing `Instructions`,
  `KnownBehaviors`, `DEFAULT_PERMISSION`, `list_known_behaviors`. The port's.
- processor-architecture-conformance (2): E0282, E0308. distinguishing-state-generator-input-domain (1).

A check under `-F unsafe_code` (run 1, `--lib`) stopped on the same dependencies, so it says nothing about the four
crates yet. Hypervisor.framework code (`cfg(target_os = "macos")`) is not compiled on Linux; the Mac was not used.

### `cargo reviewable check` (MEASURED, run 1)

Linter built on the machine from reviewable-rust 59ad72ce, the installed binary's commit (its sha1 equals the
install folder's build; `crates`, `Cargo.toml`, `Cargo.lock` unchanged up to `main` da55b9d7). Whole workspace:
exit 1, 81,688 findings, 259 s. No key on the rented machine, so every grammar question went unanswered
(`name_unanswered`, `summary_unanswered`: no key, nothing sent). The compiler view is missing for all four crates
(arm64 does not compile), so the rules read from it (`public_outside_interface`, `trait_outside_interface`,
`interface_item`; READ linter DECISIONS.md 7 and 57) did not run: these counts are a floor.

| Rule | arm64-stop | host-process | inside | monitor |
|---|---|---|---|---|
| magic_literal | 16 | 2,079 | 154 | 210 |
| function_summary_not_third_person | 23 | 315 | 103 | 144 |
| summary_not_one_line | 22 | 270 | 103 | 128 |
| summary_too_long | 17 | 193 | 64 | 83 |
| number_constant_without_link | 2 | 139 | 49 | 44 |
| summary_not_one_sentence | 8 | 55 | 56 | 32 |
| constant_defined_twice | | 112 | | 6 |
| summary_unanswered / name_unanswered (no key) | 3 / 10 | 205 / 154 | 4 / 10 | 82 / 35 |
| grammar_unclear / summary_unclear | 2 / 0 | 10 / 1 | 20 / 21 | 10 / 25 |
| summary_starts_with_name | 4 | 8 | 21 | 9 |
| verb_not_first | 1 | 5 | 18 | 2 |
| summary_restates_declaration | 1 | 2 | 15 | 15 |
| comment_budget_exceeded / comment_too_long | 0 / 3 | 3 / 4 | 12 / 6 | 1 / 0 |
| type_summary_not_noun_phrase | 1 | | 3 | 5 |
| conformance_not_run | 1 | 4 | 1 | 5 |
| unparsed (`#[path]` outside the folder) | | 1 | | 13 |
| compiler_view_missing | 1 | 1 | 1 | 1 |
| others (literal_restates_constant, summary_without_full_stop, hook_name) | | 3 | 2 | 3 |
| **Total** | **115** | **3,564** | **663** | **853** |

`conformance_run.rs` of the monitor and of host-process is not the one `tests!` line and names other
implementations; the inside and arm64-stop have none. `hook_name`: kvm.rs:119 `on_stop_signal` is not a trait method.

### Unsafe lines (MEASURED, the root manifest's command on agents, `git grep -nw unsafe <rev> -- '<folder>/*.rs' | grep -vE ':[0-9]+:\s*(//|#\[|#!\[|unsafe_code,|reason = )' | wc -l`)

| Crate | main | branch | Lint table on branch | `expect(unsafe_code)` marks: plain / UNSOUND / UNEXPLAINED |
|---|---|---|---|---|
| hardware-virtualization | 71 | 58 (kvm.rs 12, implementation.rs 10, hvf.rs 5, routines.rs 1, tests 30) | own `deny` (old way) | 36 / 12 / 10 |
| hardware-virtualization-inside | 51 | 49 (floor/tables.rs 25, bins 9, native.rs 6, floor 9) | own `deny` | 18 / 33 / 6 (57 marks: 49 lines plus 6 `no_mangle`, 2 `global_asm!`) |
| host-process | absent | 9 (probe.rs 4, code.rs 2, pages.rs 2, stub.rs 1) | own `deny` | 10 / 0 / 0 |
| arm64-stop | absent | 0 | workspace | 0 |

Outside these: crates/arm64/src/thread_state.rs:46, one line, on both. Marks counted by
native-restart/tools/marks.py (attributes `expect(...)` naming `unsafe_code`, by reason prefix).

### Traits (READ; verdicts by brief rule 5, INFERRED until built)

| Trait | Where | Verdict |
|---|---|---|
| `Hypervisor`, `VirtualMachine`, `VirtualCpu` (ours) | monitor implementation.rs:119, 126, 142; implemented in kvm.rs:235-559, hvf.rs:60-248 | two environments, never in one build: `cfg`-selected modules over R1's API crates (R3), or a question |
| `Stopper` (ours) | implementation.rs:158; kvm.rs:639, hvf.rs:313 | duplicates `ExecutionInterrupter`: replace (R3) |
| `Ring`, `Message` (ours) | inside link.rs:183, 75; floor/mod.rs:83 | internal: plain types (R3/R4) |
| `Scenario` (ours, test) | host-process tests/step.rs:306 | internal to one test: plain type |
| `Cpu` (legacy abi) | inside native.rs:1669, host-process executor.rs:1078 | remove (R2, R3) |
| `Execution` (runtime single-kernel) | inside native.rs:2079, host-process execution.rs:301 | goes with `Cpu` |
| `Executor` (owner's) | single_step.rs:1075, host-process execution.rs:546 | keep; written for the older shape (no `BehaviorSource`, READ agents' executor interface.rs:17) |
| `ExecutionInterrupter` (owner's) | single_step.rs:1011, host-process execution.rs:812 | keep |
| `MemorySpace` (owner's) | memory_space.rs:568, host-process execution.rs:453 | keep; `PageTable` and `BehaviorSource` are implemented nowhere |
| `VolatileBytes` (owner's) | memory_space.rs:810, host-process execution.rs:407 | own implementations beside the owner's `pointer` and `shared-mapping` ones: check whether those serve (R2, R3) |
| kernel's `Host`, `Clock`, `RandomSource`, `StreamTransport` | inside host.rs:95-135 | keep |

### Re-measure (for the check)

Upload the linter source (`git -C reviewable-rust archive 59ad72ce | arm-run --ssh 'tar -x -C <your target>/linter-src'`),
then run tools/r0-job.txt and r0-job-2.txt with your own `--name`, and summarize the JSON with tools/findings.py.

## R1: the mapping rule for `crates/kvm` and `crates/hypervisor-framework` (proposal of the first run; superseded by "R1: built" below)

Each crate: interface.rs holds one generated trait, mirroring the API one to one; `implementation/direct` is its one
implementation and holds every unsafe line, each marked; a conformance crate per the linter's A7.

Source the generator reads:
- KVM: `include/uapi/linux/kvm.h` and `arch/arm64/include/uapi/asm/kvm.h` at the kernel version kvm-bindings 0.14.2
  was generated from, plus `Documentation/virt/kvm/api.rst` for each ioctl's "Type" (system, vm, vcpu, device) and
  parameters. kvm-ioctls 0.25.1 defines 74 ioctls (MEASURED, grep of `ioctl_*_nr!`); the header has more.
- Hypervisor.framework: the arm64 headers of the pinned macOS SDK (hv_vm.h, hv_vcpu.h, hv_gic*.h, hv_vm_config.h,
  hv_vcpu_config.h, hv_vm_allocate.h, hv_sme_config.h): about 90 functions (MEASURED, grep of the local SDK).
  The x86 headers (hv_vmx.h, hv_arch_*) are left out.

| API item | Trait item |
|---|---|
| ioctl / `hv_*` function | one method, named as the API names it, prefix `KVM_` / `hv_` dropped, lower case: `create_vm`, `set_user_memory_region`, `arm_vcpu_init`, `vcpu_get_reg`, `vm_map`. Every name goes in reviewable-external-names.toml with its documentation link (G4), so no API name is reworded |
| object the API creates (KVM file descriptor of the system, a VM, a vCPU, a device; HVF vCPU, GIC, configs) | an opaque associated type of the one trait, released on drop (`close`, `hv_vcpu_destroy`); a method takes it by `&` when the call only reads it, `&mut` when it changes it |
| structure, constant, enum, flag | plain data: kvm-bindings' and applevisor-sys's generated types, through type aliases; flag sets as `bitflags` |
| pointer used only during the call | `&T` in, `&mut T` in and out, the return value out; pointer and length, or a flexible array (`kvm_reg_list`, `kvm_irq_routing`), a slice |
| memory the other side keeps using after the call (`KVM_SET_USER_MEMORY_REGION`, `hv_vm_map`) | taken by value and kept by the VM's handle until it is unmapped, so no safe caller can free memory the guest still reaches |
| memory the other side writes while we hold it (KVM's `kvm_run` page; `hv_vcpu_exit_t` from `hv_vcpu_create`) | the owner's `VolatileBytes`; the pointer's promise made once, in `PointerAndLength::new` inside `direct` |
| failure (`-1` and errno; `hv_return_t`) | `Result`; one error type per API (errno; the `HV_*` codes) shared by every method, under one reasoned `explicit_shared_error` exclusion |
| thread rule (an HVF vCPU only on the thread that made it; `hv_vcpus_exit` from any thread) | the vCPU type is not `Send`; `vcpus_exit` takes plain `Copy + Send` vCPU ids |
| call missing on the running system (newer macOS function; ioctl behind a capability) | still a method; it returns the API's own refusal (`HV_UNSUPPORTED`, the kernel's errno); no `cfg` in the trait |
| what kvm-ioctls / applevisor wrap | `direct` calls them; the rest through vmm-sys-util / applevisor-sys, one marked line each. `KVM_RUN` is the exception: kvm-ioctls holds `&mut kvm_run` over the run page (kvm.rs:91-97, 372, 410, the UNSOUND marks), which the `VolatileBytes` row forbids, so `direct` makes that call itself |
| our hvf_vector.c (a vector register passed by value, which Rust cannot) | stays in `direct` |

Open points in the rule, for the owner:
1. One trait per API with a handle type per object (above), or one trait per object kind.
2. The whole API (A7 then needs a suite case for every method, generated refusals for the unused) or only the calls
   used today (kvm.rs and hvf.rs).
3. KVM: arm64 and generic ioctls only, x86 added when an x86 host is served.
4. Each trait has one implementation (`direct`) today; brief rule 5 accepts a trait for several environments only.

## R1: built (run of 2026-11-25 evening)

Ruling it builds on (READ, the orchestrator's task text): one crate named for the API holds a safe trait; its
`implementation/direct` makes the real calls and holds every marked `unsafe`; our own code is the other
implementation. Branch state: the owner's main of today merged (d11d8a87d, a normal merge, no conflict);
the port's own commit that gives `PointerBytes` and `SharedMapping` an `address()` cherry-picked unchanged
(8117188b3, from instruction-port a14efecce), so the port's later merge meets the same lines.

### The mapping rule as built (the open points of the first run, decided)

1. One trait per API, one associated type per object the API makes (KVM: `System`, `Vm`, `Vcpu`, `Device`;
   HVF: `VmConfig`, `VcpuConfig`, `GicConfig`, `GicState`, `Vm`, `Vcpu`). Drop is the API's close, release
   or destroy.
2. Scope: KVM, every ioctl of Linux 7.0's kvm.h that applies to ARM64 (CORRECTED by the repair run below: the
   first build held only what kvm-ioctls 0.25.1 offers plus two, 42 ioctl methods, and missed 12; now 45 ioctls
   as 54 methods, the table in "R1 repair"). HVF, every function applevisor-sys 1.0.0 declares for ARM64
   (generated from Apple's headers) except `hv_vm_allocate` and `hv_vm_deallocate`: 85 function methods.
3. ARM64 only (`#![cfg(target_arch = "aarch64")]` on both interfaces).
4. Each trait has one implementation (`direct`) today.
Non-API methods, one rule each: `create_user_memory` (both: the memory a slot or `vm_map` keeps, a
`SharedMapping`, so no new `VolatileBytes` kind), KVM's `vcpu_run_page` (a borrow of the vCPU's
`PointerBytes`, so it cannot outlive the mapping), HVF's `vcpu_exit` (the exit record decoded from its bytes)
and `vcpu_id` (the `Copy` id `vcpus_exit` takes from any thread). Names: the API's name without its prefix,
each in reviewable-external-names.toml with its documentation link (42 KVM, 86 HVF). Errors: one per API
(`rustix::io::Errno`; HVF's `hv_return_t`), each under one reasoned `explicit_shared_error` exclusion.
Pointers into our memory that KVM keeps reading (`kvm_device_attr.addr`, `kvm_dirty_log`) never come from a
caller: the attribute value goes through a buffer at least as long as any ARM64 attribute
(`size_of::<kvm_smccc_filter>()`), and the dirty log is sized from the slot's own length.

### Files

| Crate | Files | Lines with `unsafe` (root manifest's command) | Marks |
|---|---|---|---|
| wcontainers-kvm | crates/kvm/interface.rs | 0 (workspace `forbid`) | 0 |
| wcontainers-kvm-conformance | crates/kvm/conformance/suite.rs (21 tests since the repair; 11 before) | 0 (workspace `forbid`) | 0 |
| wcontainers-kvm-direct | implementation.rs, conformance_run.rs | 20 since the repair (9 before) | 20 (all marked, none UNSOUND) |
| wcontainers-hypervisor-framework | crates/hypervisor-framework/interface.rs | 0 (workspace `forbid`) | 0 |
| wcontainers-hypervisor-framework-conformance | suite.rs (5 tests) | 0 (workspace `forbid`) | 0 |
| wcontainers-hypervisor-framework-direct | implementation.rs, build.rs, vector.c, conformance_run.rs | 93 | 93 (one per framework call, plus the extern block and 6 drops) |

### Where each unsafe line of kvm.rs (12) and hvf.rs (5) goes

| Line | What | Destination |
|---|---|---|
| kvm.rs:159 | `KVM_ARM_SET_COUNTER_OFFSET` | kvm direct `arm_set_counter_offset` |
| kvm.rs:183 | vCPU `KVM_GET_DEVICE_ATTR` | kvm direct `get_attribute` (VM, vCPU and device) |
| kvm.rs:325 | `set_user_memory_region` | kvm direct `set_user_memory_region` |
| kvm.rs:374 | second mapping of the run page | kvm direct `create_vcpu` (memmap2, safe) and `run_page_bytes` (the one promise) |
| kvm.rs:93, 99 | `unsafe impl Send`/`Sync for Remote` (UNSOUND) | gone: the run page is `PointerBytes`, `Send` and `Sync` with no `unsafe impl` |
| kvm.rs:415 | atomic view of `immediate_exit` (UNSOUND) | gone: R3 writes the byte through `vcpu_run_page` |
| kvm.rs:426 | `munmap` of the second mapping | gone: memmap2 unmaps on drop |
| kvm.rs:132, 140 | `sigaction` for the stop signal | not KVM: R3, by a safe crate (INFERRED: signal-hook's `flag::register`) |
| kvm.rs:344 | `madvise(MADV_DONTNEED)` in `give_back` | not KVM: R3, a hole punched in the memory file (INFERRED: rustix `fallocate`, safe; needs the file kept) |
| kvm.rs:654 | `tgkill` of the vCPU's thread | not KVM: R3, by a safe call (INFERRED: rustix or nix; to check) |
| hvf.rs:25 | the C function's declaration | hvf direct (the same C file, vector.c) |
| hvf.rs:86, 105 | `hv_vm_map`, `hv_vm_unmap` (map UNSOUND) | hvf direct `vm_map` (keeps the memory), `vm_unmap` |
| hvf.rs:299 | the C function's call | hvf direct `vcpu_set_simd_fp_reg` |
| hvf.rs:322 | `hv_vcpus_exit` | hvf direct `vcpus_exit` |

The monitor still holds its own 58 lines until R3 switches it onto these crates.

### Measured (rented Graviton4, Linux 7.0.0-1018-aws, rustc 1.99.0; job tools/r1-full-job.txt)

- `cargo fmt`, then `cargo clippy --all-targets -- -D warnings` on the three KVM crates: exit 0.
- `cargo test -p wcontainers-kvm-direct` (KVM, /dev/kvm): 11 passed, 0 failed.
- Hostile cases in the suite: register bytes shorter than the register refused both ways (`EINVAL`);
  attribute values longer (128 bytes) and shorter (1 byte) than the attribute; a vCPU run after its VM, its
  memory's handle and the system are dropped; a vCPU made on one thread and run on another; overlapping
  slots refused (`EEXIST`) until one is taken away; a dirty log asked of an empty slot (`ENOENT`).
- Mutation check: with the slot's keep-alive removed (`Some(_) => None`), `keeps_memory_mapped_while_a_vcpu_lives`
  and `refuses_overlapping_slots_until_one_is_taken_away` fail (9 passed, 2 failed), so the test sees it.
- HVF: `cargo clippy --all-targets -- -D warnings` on the three crates, with the suite and its run type-checked
  as if on macOS (the job edits their `cfg` in the machine's copy only): exit 0. NOT RUN on a Mac: this run's
  rules ban building on the Mac, so the 5 HVF tests have never run.
- `cargo reviewable check` (linter 59ad72ce, no model key on the machine): findings in these crates by class:

| Class | kvm | hvf | Why it stays |
|---|---|---|---|
| summary_unanswered, name_unanswered | 89, 26 | 34, 12 | need the model's answers; no key on the rented machine and nothing is sent out |
| public_outside_interface (a handle's private fields) | 8 | 14 | see linter conflict 1 |
| conformance_not_run (the run's platform `cfg`) | 1 | 1 | see linter conflict 2 |
| constant_defined_twice (build.rs: `TARGET_OS`, `MACOS`, `RERUN_IF_CHANGED`) | 0 | 3 | the inside's build_environment.rs holds the same; they meet when R3 moves the monitor's HVF build lines here |

### Linter conflicts, for the orchestrator (the rule is not loosened; smallest examples)

1. `public_outside_interface` wants a type that fills an associated type to be plain data with every field
   public. An API handle cannot be: `pub struct KvmVm(Arc<Machine>);` fills `Kvm::Vm`; a public field would let
   safe code build a VM handle around any file descriptor, or drop the memory a slot still reaches.
2. `conformance_not_run` wants conformance_run.rs to be exactly the `tests!` line. The KVM suite builds only on
   Linux ARM64 and the HVF suite only on macOS ARM64, so the run starts with `#![cfg(...)]`, as
   crates/raw-sockets/implementation/host/conformance.rs already does on main; without it, every
   `cargo test --workspace` on the x86 machine or on Linux would fail to build that target.

### What R1 still lacks (superseded by "R1 repair" below)

- The HVF suite run on the Mac (waits on a Mac slot; this run's rules ban the Mac).
- The two linter conflicts (ruled: see "R1 repair"), and the model's answers for summaries and names.
- An independent check by a fresh agent (run: DOES NOT HOLD on two points, repaired below).
- The instruction port's `crates/kvm` (done in the repair: one crate).

## R1 repair (run of 2026-11-25 night)

The independent check of R1 said DOES NOT HOLD on two points: the KVM trait was not the whole API, and two
mutants survived the suite. Both are repaired here.

### Branch state

- The owner's main of today (1b6b5d6dc, the processor core interface) merged: f3218432c, a normal merge, no conflict.
- origin/arm64-instructions (d708c4a55) merged: 87edf3b6a, a normal merge. Conflicts: the seven files of
  `crates/kvm` (both branches added the crate; this branch's whole-API crate kept, the port's one-method crate
  of 5d54c52d0 replaced by it), `Cargo.lock` (the port's taken, then cargo's update on the machine), and
  `single_step.rs` (the port deleted it; deleted, every port hunk kept). The port retired the monitor's
  single-step executor, so three files brought from agents that stood only on it went too: monitor
  `memory_space.rs` (agents' `GuestMemorySpace`), `conformance_run.rs` (the executor suite on
  `SingleStepMachine`) and `tests/guest_memory.rs`, with `pub mod memory_space`, the `conformance` test entry
  and its five dev-dependencies. They are in 6eab7518e for R3 to take from.

### The whole KVM API (MEASURED: `grep` of every `_IO*(KVMIO, ...)` define in Linux 7.0's
`include/uapi/linux/kvm.h`, from the rented machine's linux-aws-7.0 headers; arm64 placement READ in
arch/arm64/include/uapi/asm/kvm.h, which defines `__KVM_HAVE_IRQ_LINE` and `__KVM_HAVE_VCPU_EVENTS`, and in
docs.kernel.org's api.html "Architectures" lines; the arm64 handler behavior for the excluded generic ones is
INFERRED from the kernel's arm.c, not read in this run)

The trait now holds 54 ioctl methods over 45 ioctls (one ioctl on several objects is one method each), plus
three that are not ioctls: `create_user_memory`, `vcpu_run_page`, and new `vcpu_dirty_ring` (the vCPU's
dirty ring pages, mapped at `KVM_DIRTY_LOG_PAGE_OFFSET` when the VM turned dirty rings on before making it).
New: `set_user_memory_region2`, `create_irq_chip`, `irq_line_status`, `arm_set_device_addr`,
`arm_mte_copy_tags`, `arm_get_reg_writable_masks`, `vm_get_stats_fd`, `vcpu_get_stats_fd`, `set_signal_mask`,
`clear_dirty_log`, `reset_dirty_rings`, `pre_fault_memory`. `vcpu_run_page` now says what it maps: the
`kvm_run` page and the coalesced MMIO ring after it (the vCPU mapping is `KVM_GET_VCPU_MMAP_SIZE` long, which
on ARM64 covers both). Not an ioctl and not in the trait: mapping a guest_memfd (a plain file mapping) and
reading a statistics file (a plain read). docs.kernel.org already lists `KVM_SET_MEMORY_ATTRIBUTES2`, which
the 7.0 header does not have.

| ioctl | In the trait | Object, method | How `direct` calls it, or why it is not in the trait |
|---|---|---|---|
| `KVM_GET_API_VERSION` | yes | system: `get_api_version` | kvm-ioctls |
| `KVM_CREATE_VM` | yes | system: `create_vm` | kvm-ioctls |
| `KVM_CHECK_EXTENSION` | yes | system, VM: `check_extension, vm_check_extension` | kvm-ioctls |
| `KVM_GET_VCPU_MMAP_SIZE` | yes | system: `get_vcpu_mmap_size` | kvm-ioctls |
| `KVM_CREATE_VCPU` | yes | VM: `create_vcpu` | kvm-ioctls |
| `KVM_GET_DIRTY_LOG` | yes | VM: `get_dirty_log` | kvm-ioctls |
| `KVM_SET_USER_MEMORY_REGION` | yes | VM: `set_user_memory_region` | kvm-ioctls, marked (unsafe there) |
| `KVM_SET_USER_MEMORY_REGION2` | yes | VM: `set_user_memory_region2` | kvm-ioctls, marked (unsafe there) NEW |
| `KVM_CREATE_IRQCHIP` | yes | VM: `create_irq_chip` | kvm-ioctls NEW |
| `KVM_IRQ_LINE` | yes | VM: `irq_line` | kvm-ioctls |
| `KVM_IRQ_LINE_STATUS` | yes | VM: `irq_line_status` | raw, marked NEW |
| `KVM_SET_GSI_ROUTING` | yes | VM: `set_gsi_routing` | kvm-ioctls |
| `KVM_IRQFD` | yes | VM: `irqfd` | raw, marked |
| `KVM_IOEVENTFD` | yes | VM: `ioeventfd` | raw, marked |
| `KVM_SIGNAL_MSI` | yes | VM: `signal_msi` | kvm-ioctls |
| `KVM_ARM_SET_DEVICE_ADDR` | yes | VM: `arm_set_device_addr` | raw, marked NEW |
| `KVM_ARM_MTE_COPY_TAGS` | yes | VM: `arm_mte_copy_tags` | raw, marked NEW |
| `KVM_ARM_SET_COUNTER_OFFSET` | yes | VM: `arm_set_counter_offset` | raw, marked |
| `KVM_ARM_GET_REG_WRITABLE_MASKS` | yes | VM: `arm_get_reg_writable_masks` | raw, marked NEW |
| `KVM_CREATE_DEVICE` | yes | VM: `create_device` | kvm-ioctls |
| `KVM_SET_DEVICE_ATTR` | yes | VM, vCPU, device: `vm_set_device_attr, vcpu_set_device_attr, set_device_attr` | raw, marked (one shared line) |
| `KVM_GET_DEVICE_ATTR` | yes | VM, vCPU, device: `vm_get_device_attr, vcpu_get_device_attr, get_device_attr` | raw, marked (one shared line) |
| `KVM_HAS_DEVICE_ATTR` | yes | VM, vCPU, device: `vm_has_device_attr, vcpu_has_device_attr, has_device_attr` | kvm-ioctls |
| `KVM_RUN` | yes | vCPU: `run` | raw, marked |
| `KVM_SET_SIGNAL_MASK` | yes | vCPU: `set_signal_mask` | raw, marked NEW |
| `KVM_GET_MP_STATE` | yes | vCPU: `get_mp_state` | kvm-ioctls |
| `KVM_SET_MP_STATE` | yes | vCPU: `set_mp_state` | kvm-ioctls |
| `KVM_SET_GUEST_DEBUG` | yes | vCPU: `set_guest_debug` | kvm-ioctls |
| `KVM_GET_VCPU_EVENTS` | yes | vCPU: `get_vcpu_events` | kvm-ioctls |
| `KVM_SET_VCPU_EVENTS` | yes | vCPU: `set_vcpu_events` | kvm-ioctls |
| `KVM_ENABLE_CAP` | yes | VM: `enable_cap` | kvm-ioctls |
| `KVM_GET_ONE_REG` | yes | vCPU: `get_one_reg` | kvm-ioctls |
| `KVM_SET_ONE_REG` | yes | vCPU: `set_one_reg` | kvm-ioctls |
| `KVM_ARM_VCPU_INIT` | yes | vCPU: `arm_vcpu_init` | kvm-ioctls |
| `KVM_ARM_PREFERRED_TARGET` | yes | VM: `arm_preferred_target` | kvm-ioctls |
| `KVM_GET_REG_LIST` | yes | vCPU: `get_reg_list` | kvm-ioctls |
| `KVM_CLEAR_DIRTY_LOG` | yes | VM: `clear_dirty_log` | raw, marked NEW |
| `KVM_ARM_VCPU_FINALIZE` | yes | vCPU: `arm_vcpu_finalize` | kvm-ioctls |
| `KVM_RESET_DIRTY_RINGS` | yes | VM: `reset_dirty_rings` | raw, marked NEW |
| `KVM_GET_STATS_FD` | yes | VM, vCPU: `vm_get_stats_fd, vcpu_get_stats_fd` | raw, marked (one shared helper, 2 lines) NEW |
| `KVM_SET_MEMORY_ATTRIBUTES` | yes | VM: `set_memory_attributes` | kvm-ioctls |
| `KVM_CREATE_GUEST_MEMFD` | yes | VM: `create_guest_memfd` | kvm-ioctls, marked descriptor adoption |
| `KVM_PRE_FAULT_MEMORY` | yes | vCPU: `pre_fault_memory` | raw, marked NEW |
| `KVM_REGISTER_COALESCED_MMIO` | yes | VM: `register_coalesced_mmio` | kvm-ioctls |
| `KVM_UNREGISTER_COALESCED_MMIO` | yes | VM: `unregister_coalesced_mmio` | kvm-ioctls |
| `KVM_GET_MSR_INDEX_LIST` | no | | x86 |
| `KVM_S390_ENABLE_SIE` | no | | s390 |
| `KVM_GET_SUPPORTED_CPUID` | no | | x86 |
| `KVM_GET_EMULATED_CPUID` | no | | x86 |
| `KVM_GET_MSR_FEATURE_INDEX_LIST` | no | | x86 |
| `KVM_SET_NR_MMU_PAGES` | no | | x86 |
| `KVM_GET_NR_MMU_PAGES` | no | | x86 |
| `KVM_SET_TSS_ADDR` | no | | x86 |
| `KVM_SET_IDENTITY_MAP_ADDR` | no | | x86 |
| `KVM_S390_UCAS_MAP` | no | | s390 |
| `KVM_S390_UCAS_UNMAP` | no | | s390 |
| `KVM_S390_VCPU_FAULT` | no | | s390 |
| `KVM_S390_KEYOP` | no | | s390 |
| `KVM_GET_IRQCHIP` | no | | x86 (arm64 uses the GIC device's attributes) |
| `KVM_SET_IRQCHIP` | no | | x86 (arm64 uses the GIC device's attributes) |
| `KVM_CREATE_PIT` | no | | x86 |
| `KVM_GET_PIT` | no | | x86 |
| `KVM_SET_PIT` | no | | x86 |
| `KVM_REINJECT_CONTROL` | no | | x86 |
| `KVM_CREATE_PIT2` | no | | x86 |
| `KVM_SET_BOOT_CPU_ID` | no | | x86 |
| `KVM_XEN_HVM_CONFIG` | no | | x86 (Xen) |
| `KVM_SET_CLOCK` | no | | x86 |
| `KVM_GET_CLOCK` | no | | x86 |
| `KVM_GET_PIT2` | no | | x86 |
| `KVM_SET_PIT2` | no | | x86 |
| `KVM_PPC_GET_PVINFO` | no | | ppc |
| `KVM_SET_TSC_KHZ` | no | | x86 |
| `KVM_GET_TSC_KHZ` | no | | x86 |
| `KVM_PPC_GET_SMMU_INFO` | no | | ppc |
| `KVM_PPC_ALLOCATE_HTAB` | no | | ppc |
| `KVM_CREATE_SPAPR_TCE` | no | | ppc |
| `KVM_CREATE_SPAPR_TCE_64` | no | | ppc |
| `KVM_ALLOCATE_RMA` | no | | ppc |
| `KVM_PPC_GET_HTAB_FD` | no | | ppc |
| `KVM_PPC_RTAS_DEFINE_TOKEN` | no | | ppc |
| `KVM_PPC_RESIZE_HPT_PREPARE` | no | | ppc |
| `KVM_PPC_RESIZE_HPT_COMMIT` | no | | ppc |
| `KVM_PPC_CONFIGURE_V3_MMU` | no | | ppc |
| `KVM_PPC_GET_RMMU_INFO` | no | | ppc |
| `KVM_PPC_GET_CPU_CHAR` | no | | ppc |
| `KVM_SET_PMU_EVENT_FILTER` | no | | x86 (arm64 uses the vCPU attribute KVM_ARM_VCPU_PMU_V3_FILTER) |
| `KVM_PPC_SVM_OFF` | no | | ppc |
| `KVM_GET_REGS` | no | | generic vCPU ioctl; api.rst: every architecture but arm64; arm64's handler returns EINVAL |
| `KVM_SET_REGS` | no | | generic vCPU ioctl; api.rst: every architecture but arm64; arm64's handler returns EINVAL |
| `KVM_GET_SREGS` | no | | x86, ppc (api.rst); arm64's handler returns EINVAL |
| `KVM_SET_SREGS` | no | | x86, ppc (api.rst); arm64's handler returns EINVAL |
| `KVM_TRANSLATE` | no | | x86 (api.rst); arm64's handler returns EINVAL |
| `KVM_INTERRUPT` | no | | x86, ppc, mips, riscv, loongarch (api.rst); not in arm64's vCPU ioctls |
| `KVM_GET_MSRS` | no | | x86 |
| `KVM_SET_MSRS` | no | | x86 |
| `KVM_SET_CPUID` | no | | x86 |
| `KVM_GET_FPU` | no | | x86, loongarch (api.rst); arm64's handler returns EINVAL |
| `KVM_SET_FPU` | no | | x86, loongarch (api.rst); arm64's handler returns EINVAL |
| `KVM_GET_LAPIC` | no | | x86 |
| `KVM_SET_LAPIC` | no | | x86 |
| `KVM_SET_CPUID2` | no | | x86 |
| `KVM_GET_CPUID2` | no | | x86 |
| `KVM_TPR_ACCESS_REPORTING` | no | | x86 |
| `KVM_SET_VAPIC_ADDR` | no | | x86 |
| `KVM_S390_INTERRUPT` | no | | s390 |
| `KVM_S390_STORE_STATUS` | no | | s390 |
| `KVM_S390_SET_INITIAL_PSW` | no | | s390 |
| `KVM_S390_INITIAL_RESET` | no | | s390 |
| `KVM_NMI` | no | | x86 |
| `KVM_X86_SETUP_MCE` | no | | x86 |
| `KVM_X86_GET_MCE_CAP_SUPPORTED` | no | | x86 |
| `KVM_X86_SET_MCE` | no | | x86 |
| `KVM_GET_DEBUGREGS` | no | | x86 |
| `KVM_SET_DEBUGREGS` | no | | x86 |
| `KVM_GET_XSAVE` | no | | x86 |
| `KVM_SET_XSAVE` | no | | x86 |
| `KVM_GET_XCRS` | no | | x86 |
| `KVM_SET_XCRS` | no | | x86 |
| `KVM_DIRTY_TLB` | no | | ppc (booke) |
| `KVM_KVMCLOCK_CTRL` | no | | x86 |
| `KVM_S390_MEM_OP` | no | | s390 |
| `KVM_S390_GET_SKEYS` | no | | s390 |
| `KVM_S390_SET_SKEYS` | no | | s390 |
| `KVM_S390_IRQ` | no | | s390 |
| `KVM_S390_SET_IRQ_STATE` | no | | s390 |
| `KVM_S390_GET_IRQ_STATE` | no | | s390 |
| `KVM_SMI` | no | | x86 |
| `KVM_S390_GET_CMMA_BITS` | no | | s390 |
| `KVM_S390_SET_CMMA_BITS` | no | | s390 |
| `KVM_MEMORY_ENCRYPT_OP` | no | | x86 (SEV, TDX) |
| `KVM_MEMORY_ENCRYPT_REG_REGION` | no | | x86 (SEV) |
| `KVM_MEMORY_ENCRYPT_UNREG_REGION` | no | | x86 (SEV) |
| `KVM_HYPERV_EVENTFD` | no | | x86 |
| `KVM_GET_NESTED_STATE` | no | | x86 |
| `KVM_SET_NESTED_STATE` | no | | x86 |
| `KVM_GET_SUPPORTED_HV_CPUID` | no | | x86 |
| `KVM_S390_NORMAL_RESET` | no | | s390 |
| `KVM_S390_CLEAR_RESET` | no | | s390 |
| `KVM_S390_PV_COMMAND` | no | | s390 |
| `KVM_X86_SET_MSR_FILTER` | no | | x86 |
| `KVM_XEN_HVM_GET_ATTR` | no | | x86 (Xen) |
| `KVM_XEN_HVM_SET_ATTR` | no | | x86 (Xen) |
| `KVM_XEN_VCPU_GET_ATTR` | no | | x86 (Xen) |
| `KVM_XEN_VCPU_SET_ATTR` | no | | x86 (Xen) |
| `KVM_XEN_HVM_EVTCHN_SEND` | no | | x86 (Xen) |
| `KVM_GET_SREGS2` | no | | x86 |
| `KVM_SET_SREGS2` | no | | x86 |
| `KVM_GET_XSAVE2` | no | | x86 |
| `KVM_S390_PV_CPU_COMMAND` | no | | s390 |
| `KVM_S390_ZPCI_OP` | no | | s390 |

151 ioctls: 45 in the trait, 106 not; unclassified: 0; in the trait but not in the header: []

Rules for the new pointers, each with a suite test that fails without it: an attribute value goes through a
fixed buffer as long as the longest ARM64 attribute (`kvm_smccc_filter`, 24 bytes), and a value longer than
that is refused with `E2BIG` both ways; `clear_dirty_log` refuses a bitmap with fewer bits than pages;
`set_user_memory_region2` keeps a view of exactly `memory_size` bytes and refuses a size larger than the
memory, or a size with no memory (KVM would take host address 0 on); `irqfd` refuses
`KVM_IRQFD_FLAG_RESAMPLE` with no resample file (KVM would read descriptor 0); `arm_mte_copy_tags` takes the
tag buffer as `&mut [u8]` and names a length of exactly 16 bytes a tag; `arm_get_reg_writable_masks` writes
into an array of `KVM_ARM_FEATURE_ID_RANGE_SIZE`; `set_signal_mask` passes the length KVM checks before it
reads; the stats files and the guest_memfd come back as `OwnedFd`.

### Tests and mutants (MEASURED, rented Graviton4, Linux 7.0.0-1018-aws, rustc 1.99.0; jobs
pyro-parked/wcontainers-scratch/native-restart-r1-repair/r1-repair-job{,-2,-3}.sh, output run1.out, run2.out, run3.out)

`cargo test -p wcontainers-kvm-direct`: 21 passed, 0 failed, eight runs in a row. The checker's two tests are
in the suite as `sizes_the_dirty_log_from_a_large_slot` and `keeps_the_slot_through_a_refused_change`.
Each mutant is one edit of `direct`'s implementation.rs, then the suite:

| Mutant | Result | Test that sees it |
|---|---|---|
| keepalive (a slot keeps no view) | killed, 5 fail | keeps_memory_mapped_while_a_vcpu_lives and four more |
| dirty_half (log sized from half the slot) | killed | sizes_the_dirty_log_from_a_large_slot |
| remove_on_failure (a refused change drops the slot) | killed | keeps_the_slot_through_a_refused_change |
| buffer shorter than the longest attribute (the design that replaces `no_buffer_growth`) | killed, 2 fail | sets_up_the_interrupt_controller_and_its_interrupts, reads_and_sets_vcpu_and_vm_attributes |
| no length check on a read attribute | killed | sets_up_the_interrupt_controller_and_its_interrupts |
| run_no_error (`KVM_RUN`'s error dropped) | killed | refuses_to_run_a_vcpu_not_yet_initialized (`ENOEXEC`) |
| irqfd_ignores_resample | killed | sets_up_the_interrupt_controller_and_its_interrupts |
| has_attr_always, user_memory_unsealed, memory_any_length | killed | as in the check |
| bitmap_unchecked, size_without_memory, no_dirty_ring | killed | clears_the_dirty_log..., gives_memory_as_a_slot_of_the_second_kind, keeps_a_dirty_ring_of_the_pages_written |
| resample_unchecked (our `EINVAL` for resample with no file removed) | SURVIVES | KVM then reads descriptor 0, which in the test process is not an event file, and refuses with the same `EINVAL`; seen only where descriptor 0 is an event file |

`unsafe {}` planted in interface.rs and in suite.rs: both refused by the compiler ("usage of an `unsafe`
block"), exit 101. HVF: `cargo clippy --all-targets -- -D warnings` on its three crates with the suite and its
run type-checked as if on macOS, exit 0. NOT RUN: the HVF tests, which need the owner's Mac, where this run's
rules allow no hypervisor work; that half is type-checked only.

### The chip source on the one KVM crate (MEASURED)

Callers changed, all in crates/behavior-source/implementation/kvm-single-step (the only users of the port's
crate: `git grep wcontainers-kvm` on origin/arm64-instructions):
- machine.rs: `create_machine` makes the system, VM, memory slot, vCPU and GIC through `DirectKvm`'s trait
  methods (`open`, `create_vm`, `vm_set_device_attr` for the SMCCC filter, `create_user_memory` and
  `set_user_memory_region`, `arm_preferred_target`, `check_extension`, `create_vcpu`, `arm_vcpu_init`,
  `arm_vcpu_finalize`, `create_device`, `set_device_attr`); `Machine::run` calls `run` and reads the exit reason
  and the hypercall's function from `vcpu_run_page` as volatile bytes instead of kvm-ioctls' `VcpuFd::run`
  (which held a reference over the run page); `get` and `set` call `get_one_reg` and `set_one_reg`. Its guest
  memory is the slot's memory file, kept by the VM handle, instead of anonymous memory kept by forgetting a view.
- Cargo.toml: the `kvm-ioctls` dependency removed.
The port's two KVM suite tests are covered by this suite: fresh memory zeroed (refuses_overlapping_slots...)
and an overlapping slot refused (`EEXIST`).
Chip source tests: `--lib` 2 passed, 6 ignored (as the port has them). Its executor conformance run fails
1 of 4 (`measured_behavior_agrees_with_the_source`: "an instruction shows no one known behavior",
suite.rs:90), twice; the port's own kvm crate and chip source in the same tree fail the same test the same
way (run2.out, "port's chip source conformance exit 101"), so it is the instruction track's, not this move's.

### Linter (MEASURED, run4.out: `cargo reviewable check` from reviewable-rust da55b9d7 built on the machine; whole
workspace exit 1, 83,840 findings; these crates' share by tools/findings.py)

| Class | kvm (three crates) | hvf (three crates) | Why it stays |
|---|---|---|---|
| summary_unanswered, name_unanswered | 131, 39 | 34, 12 | need the model's answers; no key on the rented machine, nothing sent out |
| public_outside_interface (a handle's private field) | 8 | 14 | the orchestrator's ruling: reported, counted, listed for the owner |
| conformance_not_run (the run's platform `cfg`) | 1 | 1 | the same ruling |
| constant_defined_twice (build.rs) | 0 | 3 | as in R1 |

Every other finding in crates/kvm is fixed (the interface's comments cut to its budget, 2,900 of 2,918
characters by this run's count). `cargo fmt` and `cargo reviewable format`: no change. The chip source has
308 findings, nearly all in the port's own files; in machine.rs the 12 error-message strings, `MachineError`'s
public field, `to_id`'s two-line summary and the 12 register constants without a link are the port's lines,
unchanged by the move (INFERRED: compared by reading, the linter was not run on the port's tree).

### Linter rulings applied (orchestrator, this run)

No exclusion added. An API handle keeps its private field, so safe code cannot forge one; its
`public_outside_interface` findings stay reported and counted (KVM 8, HVF 14). The suite runs keep their
platform `cfg` line, as main's raw-sockets host conformance.rs does; their `conformance_not_run` findings stay
reported (KVM 1, HVF 1).

### Lint tables (task of this run)

The monitor, the inside and host-process keep their own `deny` table only because each still holds its marked
lines (58, 49, 9); each goes back to `[lints] workspace = true` when R3, R4 and R2 empty it. arm64-stop and every
new crate except the two `direct` ones inherit the workspace (`forbid`).

### Milestones after R1

R1 is repaired and waits on its second independent check. R2 (form P, the host-process form) and R3 (the VM
monitor) build only once KP1 (kernel), TR1 (translator) and RT1 (runtime) are on this branch; the instruction
port is on it now (87edf3b6a). Their tests also need X2 and X3 (executor). None of KP1, TR1, RT1, X2, X3 is
merged here (READ: `git log` of this branch), so neither starts its build in this run. What R2 can take
without them is reading: the unstopped-stub fault sits in host-process executor.rs `end_stub` (833) and the
memory drop (1240-1272): a stub not seen to end is only marked `unstopped` or counted as left unreaped, and
(INFERRED, read, not run) the blocks it was given stay mapped in it while `drop_unmapped_blocks`
(execution.rs:85) drops them once no record maps them.
The fix and its failing-first test need the crate to compile, so they wait with the build. Form I (the kernel
in process with our own memory checks) is R5, after R4, and waits on the owner's answers to brief question 4.
R4 (the inside) waits on question 3 for its unsafe lines with no outside API.

## Merges, R2 and form I's milestone (run of 2026-11-26)

### Merges (MEASURED: `git merge-base --is-ancestor`, and `git diff --quiet` per file)

- origin/kernel-port at e177511f5: 47272ad81, a normal merge, no conflict.
- origin/translator-port at its tip 15968cb89: 978b44497, a normal merge, no conflict.
- The owner's main (his checkout, fetched: ac696ea19) was already inside after the kernel port's merge; fetched
  again at the end of the run, still ac696ea19 and inside.
- Every file beside an `interface.rs` in the 29 interface folders of his main (91 files, the folder's own files, not
  its subfolders) is byte-identical to his main: 0 differ. This branch adds two interface folders of its own,
  `crates/kvm` and `crates/hypervisor-framework` (R1).

### What builds now (MEASURED, rented Graviton4, `cargo check --keep-going -p <crate> --lib` and `--all-targets`, tree 978b44497)

| Crate | `--lib` | `--all-targets` | What fails |
|---|---|---|---|
| kernel-linux | 0 errors | 22 | runtime-single-kernel (dev-dependency) |
| runtime-single-kernel | 22 | 23 | its own: `unsafe` under `forbid` (7), trait mismatches with the system interface (E0049 and more): RT1 |
| translator, arm64, guest-cpu, processor-architecture-arm64, executor-conformance, translator-test | 0 | 0 | |
| arm64-stop | 0 | 0 | |
| host-process | 4 | 33 | runtime-single-kernel; all targets also precise-instruction-set-translator (10: E0107 `Arm64` without its level, E0599 old variant names), the instruction track's |
| hardware-virtualization (monitor) | 5 | 23 | runtime-single-kernel, through the inside |
| hardware-virtualization-inside | 4 | 4 | runtime-single-kernel (`container.rs` on every target; `native.rs`'s `Execution` on the inside's own target) |
| executor-wasmtime, executor-unicorn | 22 | 33 | runtime-single-kernel; all targets also the two precise instruction sets |

### R2: form P on the owner's interfaces (built as far as it goes without RT1, X2, X3)

Commits: 37ba12d47 (the interfaces), ac9ac56ff (the security fixes and their tests).

Built (READ in the code; each measured below):
- `HostProcess` implements his `BehaviorSource` (`Architecture = Arm64<User>`, error `SingleInstructionRefusal`:
  an exclusive monitor that holds an address, which no host call can set in a stub's thread, or a host refusal,
  where it used to panic) and `Executor` (`create_guest_memory` gives the space and its page table,
  `prepare_execution` gives `HostProcessExecution` and its interrupter). `HostProcessMemory` implements
  `MemorySpace` (`borrow`, `zero`), `HostProcessPageTable` implements `PageTable` (`set_permissions`, `map_from`,
  `unmap_from`, `copy_from`); the space and its table share one handle, and the stub ends when both are dropped.
  `HostProcessExecution::run` is the loop "run until the next trap (`run_until_trap`), then ask the handler
  (`ask_handler`)", so a synchronous `run_until_trap` with one free function calling the handler is a small change.
  `Wait` is `core::future::Pending<()>`, never made: form P runs every execution to its end.
- Exceptions are his typed `Exception`: a system call is `SupervisorCall` with the pc after it (the legacy shape had
  the pc at it), an abort is `DataAbort` or `InstructionAbort` with `TranslationFaultLevel0` above the 48 bits,
  level 3 otherwise, a stub that ended is `Undecoded` with an SError syndrome.
- The legacy `Cpu` impl is gone: its methods are the executor's own (`impl HostProcessExecutor`), and the runtime's
  `Execution` impl is gone with the library's dependency on the runtime. `run_translated` is public, so the forged
  exits test runs its guest without the runtime's loop.
- Tests moved to the interface: tests/copy.rs and tests/interrupt.rs. Removed: the copy within one space
  (`a_copy_within_one_space_reads_its_bytes_as_they_were_before_it`): `PageTable::copy_from(&mut self, .., other:
  &Self, ..)` cannot name one table twice, so the interface rules it out.
- `autotests = false`; the five test targets that need other tracks build only with the new feature
  `tests-on-other-tracks` (`required-features`), whose optional dependencies are the old dev-dependencies:
  kernel, busybox, speed, differential (RT1; kernel also X2's wasmtime executor, busybox X3's unicorn executor,
  speed both) and conformance (the instruction track's precise-instruction-set-translator, which does not compile
  on this base). tests/run.rs drives `run_translated` a turn at a time as the runtime's loop did (its own `Turn`,
  the count as `until` and a nanosecond a unit as the slice, as the removed `turn_end` did), so it builds now.

Security fixes, each with a test that fails without it (MEASURED: the tests run on 37ba12d47 with ac9ac56ff's
tests/memory.rs and Cargo.toml, job native-r2-before, then on ac9ac56ff):

| Fault | Fix | Test | Without the fix | With it |
|---|---|---|---|---|
| A stub not seen to end keeps every shared block it was given (DESIGN-4 change 2) | a stub is killed by its own process pidfd (`Stub::kill`, rustix's safe `pidfd_send_signal`), not by asking the zygote, which may answer nothing (DESIGN-4 change 3) | `a_stub_whose_turn_failed_while_the_zygote_answers_nothing_keeps_no_shared_block` (zygote stopped, its sockets shut; B's turn refused; B unmaps the block; B's stub must map no "wcontainers shared block") | FAILED (memory.rs:792: the stub still maps it) | ok |
| The same kill, after a refused command | as above | `a_kill_the_zygote_cannot_answer_after_a_refused_command_never_leaves_a_narrowed_page_writable` (was `a_failed_kill_...`: its "the stub lives on" becomes "the stub is killed, a zombie") | FAILED (memory.rs:744) | ok |
| pidfd: "seen to end" rested on the stub's socket hanging up, which any holder of a copy of the socket keeps off | `Stub::wait_ended` polls the stub's process pidfd, readable once every thread has ended; the pidfd is opened when the zygote reports the fork, before anyone may reap | `a_dropped_memory_s_stub_whose_socket_is_held_open_is_still_seen_to_end` (was `..._not_seen_to_end_is_not_waited_for`) | FAILED (memory.rs:817: left unreaped) | ok |
| EINTR: a signal to the embedder's thread made `wait_hung_up` and `end` fail, so a live stub counted as not seen to end and its memory was lost | every wait retries `EINTR`: `wait_ended`, `hung_up`, the zygote's `sendmsg` and `recv`, `waitpid` of the zygote | `signals_at_the_embedder_s_thread_leave_no_stub_unreaped` (SIGUSR2 with a signal-hook handler sent without pause at the test's thread through 200 memories) | FAILED (8 stubs "not seen to end, left unreaped" in the first rounds) | ok |

The pidfd path for a stub that truly survives its kill (D state for 10 s) still marks it unstopped and leaves it to
the zygote's end; no test reaches it (INFERRED: no unprivileged way to hold a process off SIGKILL).

Measured (rented Graviton4, Linux 7.0.0-1018-aws, rustc 1.99.0, load 5 to 18; rented Xeon, load 17 to 22):
- `cargo check -p wcontainers-executor-host-process --all-targets`: exit 0, 0 warnings. `cargo clippy --all-targets
  -- -D warnings`: exit 0 on both machines.
- `cargo test -p wcontainers-executor-host-process --no-fail-fast` on Graviton4: exit 0; 21 test binaries plus the
  library's: 96 passed, 0 failed, 5 ignored (measurements). tests/memory.rs five more times: 17 passed each.
  On the Xeon: exit 0 (copy, floor, forged, interrupt, in_process_* and translated hold no test there).
- Form P's own test binaries (27 targets): 20 build and pass here (zygote, stub, files, host, threads, stop, touch,
  memory, slice, placement, embedder, floor, step, translated, run, interrupt, copy, forged, in_process_attacks,
  in_process_way; in_process_cost and in_process_speculation are measurements, run below); kernel, busybox,
  speed, differential and conformance wait as listed above. tests/run.rs after its move (Graviton4):
  14 passed, 0 failed; clippy with warnings denied clean.

What R2's bar still lacks, and what each waits on:
- The executor conformance suite: precise-instruction-set-translator (instruction track: `Arm64` now takes its
  privilege level, and the variant names changed).
- kernel, busybox, speed, differential: RT1; kernel and speed also X2 (wasmtime executor), busybox and speed X3
  (unicorn executor). tests/differential.rs still implements the runtime's `Answer`; it moves once the runtime's
  loop on the owner's interfaces is known.
- Zero unsafe in the crate: 9 lines left (unchanged), none with a safe route found this run:
  - code.rs:235, 244 `dc cvau`, `ic ivau` (no crate wraps cache maintenance by address);
  - probe.rs:167 `mrs ctr_el0` (aarch64-cpu 12 has no CTR_EL0), :199 the SVE probe's assembly, :254 and :261 the
    fixed `mmap` (`FIXED_NOREPLACE`) and `munmap` of the user-space search (rustix keeps fixed mappings unsafe;
    region 3.0.2's safe `alloc_at` maps with `MAP_FIXED`, which replaces, so it is no route);
  - pages.rs:368, 383 the atomic views of the thread pages the stub writes (VolatileBytes has no atomics; this is
    the guest-memory views design owed to the owner with the thread-test review, brief rule 9: stopped);
  - stub.rs:871 `tgkill` (a thread pidfd needs Linux 6.9 and an id the stub cannot forge: enforcement decision 7);
  - and outside the count, the zygote's two assembly modules under `expect(unsafe_code)`.
  These are the orchestrator's questions (brief: unsafe that fits neither an API crate nor VolatileBytes).
- The crate keeps its own `deny` lint table while those lines stay.

Linter (MEASURED: reviewable-rust da55b9d7 built on the machine, no model key, whole workspace exit 1, 97,078
findings, 302 s; tools/findings.py): host-process 3,899 (R0: 3,564; the compiler view now runs, adding
`public_outside_interface` 294, `implementation_folder` 10, `trait_not_implemented` 1); magic_literal 2,073 and the
comment rules are the old code's. New since R0 and for the orchestrator: `implementation_folder` on
`impl VolatileBytes for HostProcessBytes` (execution.rs:351) and `impl BehaviorSource for HostProcess` (:493),
and `trait_not_implemented` on `impl MemorySpace for HostProcessMemory` (:397): the linter wants each under its own
interface's folder, where the executor interface makes `Executor: BehaviorSource` and names `MemorySpace`.
arm64-stop 176, crates/kvm 179, crates/hypervisor-framework 64 (as R1).

### R3: the VM monitor (does not build without RT1)

MEASURED above: the monitor's library stops in runtime-single-kernel, through the inside, whose `container.rs`
runs the runtime's loop beside the kernel in the virtual machine, on every target; and every monitor test boots an
inside image built from the same crate for `aarch64-unknown-none-softfloat`. So nothing of R3 compiles until RT1,
and its tests need X2 (exits, container) and X3 (busybox, kernel, speed) too. Ready for it: R1's `crates/kvm` and
`crates/hypervisor-framework` (the monitor's switch onto them, `Stopper` to `ExecutionInterrupter`, guest memory as
the slot's `SharedMapping` as the chip source does since R1's repair).

### RI: form I, the kernel in process with our own inline memory checks (new milestone, after R2)

The owner ruled on 2026-11-23 that where no virtual machine is available both native forms are built. Form I's
milestone, from the plan's W2 (docs/native-without-virtual-machine.md section 13) on the owner's interfaces:

Builds: an in-process executor implementing `Executor`, `BehaviorSource`, `MemorySpace` + `PageTable` and
`ExecutionInterrupter` over windows of one pool in the embedder's process, running the translator's
`Way::InProcess` code. Pass bar (each MEASURED on Graviton4, then on the Xeon at W3):
1. Exactness: in_process_way's four seeded tests and the window-edge test (every access form at, inside and
   outside each edge, sp moved out by every form) with 0 disagreements against the reference, cases counted.
2. Isolation: in_process_attacks passes; two I memories and a P memory in one embedder each read and write every
   edge of its window, and none sees another's bytes.
3. Speculation: in_process_speculation, every shape: under I the secret's line is cached no more often than an
   untouched line; under the uncut way at least half the rounds, which shows the test sees a leak.
4. Cost: the check's cost per access shape no higher than today's (below); the translator's benchmark set within
   the sound form's figure plus 3 points; a `getppid` entry under 100 ns median.
5. The executor conformance suite and form P's kernel, busybox and differential tests run on the I executor.
6. The crossover: busybox `sh` starting 1,000 programs, a Python start and the compute benchmark in both forms,
   with the kernel entries per second at which they cost the same.
7. Unsafe only in the places the owner rules for form I's primitives (brief question 4: entering translated code,
   the signal stack and handlers, the raw mask, fixed windows, cache maintenance), each marked; 0 elsewhere.

Started (MEASURED, job native-r2-formi, Graviton4, release, pinned to CPU 63, load 31 to 34):
- Item 3: every shape under the in-process way cached the secret's line 0.000 of rounds (an untouched line 0.000);
  under the uncut process way 1.000 for pair, acquire, vector, structure and stack pointer, 0.670 to 0.789 with
  the address loaded first. Holds.
- Item 4's per-shape baseline (20,000,000 iterations, 15 pairs a shape, medians of the pairs' ratios): no access
  -0.0%, register offset +16.6%, at base +14.6%, immediate offset +14.6%, byte +10.2%, pair +13.7%, load and store
  +24.3%, stack -0.0%.
- Items 1 and 2 on translated code in the emulator and in a P stub: in_process_way 4 passed, in_process_attacks 2
  passed.

What RI waits on: the executor itself needs the owner's answers to brief question 4 (its primitives, all
inherently unsafe and with no outside API) and enforcement decision 2 (its own process or ours behind a lock);
items 5 and 6 also need RT1, X2 and X3.

## Merges, R2's bar test by test, the Linux process API crate, RI's decisions (run of 2026-11-26, second)

### Merges (MEASURED: `git merge-base --is-ancestor`, and `git diff --quiet` per file)

- His main (his checkout, fetched: ac696ea19) and origin/kernel-port (e177511f5) were already inside.
- origin/translator-port 82e47e5bb: merged, no conflict. origin/arm64-instructions 44e944a2f: merged, no conflict.
  origin/executor-restart 62d137472: merged, no conflict. origin/runtime-restart 322758f61: merged, one conflict in
  `Cargo.lock` (both sides' packages kept; cargo's update on the machine settled it).
- His 29 interface folders: 91 files beside an `interface.rs`, 0 differ from his main.

### What builds now (MEASURED, Graviton4, `cargo check --keep-going -p <crate>`, tree 221da738e)

| Crate | `--lib` | `--all-targets` | What fails |
|---|---|---|---|
| kernel-linux | 1 error | 1 | `running.rs:203` builds a `Processor` without the two SVE fields the arm64-instructions merge added (E0063): kernel track, one line |
| runtime-single-kernel | 0 (with the kernel line patched in the machine copy only) | 0 | RT1 builds |
| executor-wasmtime, executor-unicorn | 76 | 76 to 87 | wasmtime's own: `syndrome`, `INSTRUCTION_BYTES` gone from processor-architecture-arm64, `set_permissions`/`map_from` moved to `PageTable` (X2 not done) |
| precise-instruction-set-translator | 11 | 12 | instruction track (as before) |
| hardware-virtualization-inside, monitor | 4 to 84 | | `syndrome` import, and the kernel's container API changed under `container.rs` (R3) |
| arm64-stop, host-process | 0 | 0 | |

### R2's bar, test by test (MEASURED unless marked)

| Test of the bar | Builds | Runs | Waits on |
|---|---|---|---|
| executor conformance suite (`conformance_run.rs`) | yes, now against a Neoverse V2's recorded behaviors (behavior-source recording `neoverse-v2`, measured with the ARM64 generator), no longer the translator's precise set | 21 interface cases ok and `next_state_after_an_error...` ok; `agrees_with_precise_instruction_set` fails in 0.09 s at `measure_recording` and `measured_behavior_agrees_with_the_source` fails at suite.rs:90. CORRECTED in the third run below: the second failure is form P's, not the instruction track's (form P refuses every generated state: the generator's code page is at 4 KiB, form P's guest area starts at 64 KiB), and the two "ok" and the two long cases pass only because two refusals count as agreeing | the instruction track for the first (the recording holds 10 instructions, and none of them measures on today's generator); the owner's question below for the second |
| differential | yes: moved off the runtime's `Answer`/`Execution` loop onto `run_translated`, as run.rs | 1 passed, 0 failed, 928 s (before the unsafe move; rerun below) | |
| kernel | no | | X2 (the wasmtime executor), and the kernel taking an executor without the abi's `Cpu` (the runtime's `Executor` and the kernel's `GuestMachine::new` ask `Cpu` for `address_space` alone; form P no longer implements `Cpu`, as the brief asks) |
| busybox | no | | X3 (the unicorn executor) and the same `Cpu` bound |
| speed | no | | X2, X3 and the same bound |
| form P's other 22 binaries | yes | see below | |

`tests-on-other-tracks` now holds only kernel, busybox and speed; conformance and differential are plain test
targets.

### The Linux process API crate (the orchestrator's ruling 1)

`crates/linux-process`: `interface.rs` holds one trait `LinuxProcess` (associated `FixedMapping`, `SharedWords`),
`implementation/direct` (`DirectLinuxProcess`) holds every marked line, `conformance/suite.rs` 10 tests (7 on
x86_64, where the four ARM64 instructions do not exist). Built for Linux on both architectures (form P runs on the
Xeon too). New names in reviewable-external-names.toml.

| host-process line | What | Now |
|---|---|---|
| stub.rs:878 | `tgkill` | `tgkill`; a stub thread id that is no thread now gives `ESRCH` before any call |
| probe.rs:254, :261 | fixed `mmap` (`FIXED_NOREPLACE`) and `munmap` | `mmap_fixed_noreplace`, unmapped on the handle's drop (`ENOSYS` where an old Linux maps elsewhere) |
| pages.rs:368, :383 | atomic views of the thread pages | `create_shared_words`, `shared_words32/64`, `shared_words_file`: the memory file is now sealed against shrinking (`F_SEAL_SHRINK`), so no other holder can make a word fault |
| probe.rs:167 | `mrs ctr_el0` | `read_ctr_el0` |
| probe.rs:199 | the SVE probe's assembly (and its `compile_error!` guard) | `predicates_after_system_call` |
| code.rs:235, :244 | `dc cvau`, `ic ivau` | `dc_cvau`, `ic_ivau` |

Lines with `unsafe` (root manifest's command): host-process 9 -> 0; linux-process 0 -> 9 (direct 9, each marked,
none UNSOUND; interface and suite 0 under the workspace `forbid`).

NOT MOVED, for the orchestrator (one line): the zygote's two `global_asm!` modules (aarch64.rs 1,474 lines,
x86_64.rs 964) are form P's own program run in another process, with 223 const operands from form P's layout, page
protocol and stub descriptors; moving them into the API crate's `direct` would move that whole layout into an
outside-API crate, so host-process keeps its `deny` table for these two marks only. Proposal: either that, or a
crate `host-process-zygote` (layout plus assembly, its own `deny` table).

Measured (rented Graviton4 and Xeon, Linux 7.0.0-1018-aws, rustc 1.99.0):
- `cargo clippy --all-targets -- -D warnings` on the three linux-process crates and host-process: exit 0 on both.
- linux-process suite: 10 passed, 0 failed, three runs in a row (Graviton4); 7 passed (Xeon). Hostile cases:
  a thread id of another process refused both ways (`ESRCH`); a held page refused (`EEXIST`) and free again after
  drop (read from /proc/self/maps); a heap page refused, its bytes unchanged; a misaligned address and length 0
  refused (`EINVAL`), a page at the top of the address space refused; the shared file refuses `ftruncate` to 0
  (`EPERM`) and keeps its size; an empty memory refused; two memories apart and zeroed.
- host-process on the Xeon: every binary, 67 passed, 0 failed, 2 ignored.
- host-process on Graviton4 after the move (job native-r2d): the library and 23 binaries (every one but kernel,
  busybox, speed and conformance): exit 0, 111 passed, 0 failed, 5 ignored (measurements); differential 1 passed.
  The executor interface's own suite cases in conformance (21 of them: borrow, zero, copy, map, unmap, permissions,
  system call, fault, interrupt answers): all ok.

### RI: form I, against its bar (the orchestrator's rulings 2 and 3)

Ruling 2 (where form I's primitives go): they go in the Linux process API crate's `direct` (brief question 4's
proposal), which is ours, not an owner interface file, so no owner line is needed. Already there and reusable by
form I: fixed windows (`mmap_fixed_noreplace`), cache maintenance (`dc_cvau`, `ic_ivau`, `read_ctr_el0`). Still
to add, each one marked method: entering translated code with every register loaded and coming back (the runner's
jump), the signal stack and its handlers, the raw signal mask (glibc refuses signals 32 and 33).

Ruling 3 (own process or lock), decided by measurement: OWN PROCESS. The lock is not as safe (MEASURED today,
challenge-3-probe/lock.c, built and run in a fresh `mktemp` folder on each machine, then removed; Linux
7.0.0-1018-aws, aarch64 and x86_64, the same lines on both):
```
lock in place
(b) forked child after the lock: sigaction(SIGSEGV) = -1 errno EPERM
(c) exec'd program after the lock: sigaction(SIGSEGV) = -1 errno EPERM
(a) fault outside guest code after the lock: child ended by Alarm clock
```
With the lock, a fault outside guest code spins until a timer kills it instead of crashing, and every child the
process forks or execs after it (the zygote's stubs, any program) can no longer install a fault handler: form P
and the wasmtime executor (READ: it panics without its handlers) stop working in that process.

What "own process" means for the build (INFERRED, the design to build next): form I's runners and the kernel run in
one process of form I's own, started by exec from the embedder like the zygote, holding none of the embedder's
memory; the embedder talks to it over a socket, one crossing per container start and per arrival, not per guest
system call (the kernel is in that process too). It owns its fault handlers, so no lock.

Bar items, state:
1. Exactness: in_process_way 4 passed (MEASURED this run, on translated code in a P stub, its window at 0); the
   window-edge test on the I executor waits on the executor.
2. Isolation: in_process_attacks 2 passed (MEASURED this run, as item 1); the two-I-plus-one-P test waits on the
   executor.
3. Speculation: holds (MEASURED the run before, numbers above).
4. Cost: per-shape baseline measured the run before; the I executor's figures wait on it.
5. Conformance, kernel, busybox, differential on I: wait on the executor, and kernel and busybox also on X2, X3.
6. Crossover: waits on the executor, and on X2, X3 for busybox.
7. Unsafe only in the API crate's `direct`: holds for what is built (0 in host-process; 9 marked in linux-process).
The executor itself (the entry, signal stack and mask primitives, and the own process) is the next piece of RI.

## The conformance claim corrected, the owner's question, the zygote's crate (run of 2026-11-26, third)

### Merges (MEASURED)

His main (his checkout, fetched: ac696ea19) is already inside (`git merge-base --is-ancestor FETCH_HEAD HEAD`: 0;
`git log HEAD..FETCH_HEAD`: 0 commits), so no merge this run; it already holds the named iterators, `MemoryReader`,
`Execution<'execution>` and the processor-cores and observation-collector crates. No owner interface file changed.

### Correction: R2's conformance failures are not both the instruction track's

The second run said both failures belong to the instruction track. The independent check did not hold that, and
this run measured why (job native-r2m, Graviton4, release, `tests/moved.rs`):
- Form P refuses every state the ARM64 generator makes: on the 10 instructions the recording holds, 78,836 of
  78,836 states (READ: the generator's `CODE_ADDRESS` is one page, 0x1000, its data pages follow; form P's guest
  area starts at `LOWEST_ADDRESS`, 64 KiB, the lowest a Linux process may map, so `checked` gives `BadAddress`).
  So `measured_behavior_agrees_with_the_source` fails on form P itself, and `execute_agrees_with_execute_in_place`,
  `execution_is_deterministic` and `next_state_after_an_error...` passed only because two refusals count as the
  same outcome.
- The recording measures none of its own 10 instructions on today's generator: each ends `ExecutionFailed
  (NotRecorded)`: its states are no longer the generator's (the instruction track changed the generator on
  2026-11-25 after the recording was made). That failure, `agrees_with_precise_instruction_set` at
  `measure_recording`, is the instruction track's.

### What the owner's interfaces allow (READ, his main ac696ea19)

Nothing lets a source say which addresses its memory has, or tells a generator where to put a state:
- `BehaviorSource`: `execute_single_instruction(_in_place)`, `measure_instruction(s)`; no address item.
- `DistinguishingStateGenerator::generate_states(&self, instruction)`: no placement.
- `InstructionInputDomain::build_state(&self, instruction, operands)`: no placement; the ARM64 domain
  (`Arm64InputDomain`, a unit struct, the instruction track's) fixes its pages in constants.
- `Executor`, `MemorySpace`, `PageTable`: a range outside the space gives `InvalidAddressError`, but nothing says
  which range is inside. `ProcessorArchitecture::ADDRESSABLE` is the architecture's, the same for every source.

So no file of his changes, and the one question for the owner is below.

### For the owner (one question)

May a behavior source say which addresses a state's memory may use, so that measuring puts every generated state
there? Form P cannot map below 64 KiB (Linux's lowest address for a process) and the ARM64 generator puts its code
at 4 KiB, so today form P runs none of the generated states.

```rust
// Before (crates/behavior-source/interface.rs)
pub trait BehaviorSource {
    type Architecture: ProcessorArchitecture;
    type Error;
    // ...
        for before in generator.generate_states(instruction) {

// After
pub trait BehaviorSource {
    type Architecture: ProcessorArchitecture;
    type Error;

    /// The addresses a state's memory may use on this source.
    fn addresses(&self) -> Range<u64>;
    // ...
        for before in generator.generate_states(instruction, self.addresses()) {
```

with `DistinguishingStateGenerator::generate_states(&self, instruction, addresses: Range<u64>)` placing every state
inside `addresses`. The pending one-liner `MemorySpace::addresses()` is not the right shape for this: measuring holds
a `BehaviorSource`, not a memory space (a recording and the KVM chip source have none), and the generator is called
from `BehaviorSource::measure_instruction`. On `BehaviorSource` the same item also serves the kernel's need behind
that one-liner (the size of a space, read from the executor in `GuestMachine::new`), since `Executor: BehaviorSource`;
its doc must not say "from 0": form P's addresses start at 64 KiB.

### Form P measured with the generator moved into its guest area (MEASURED, test code of this crate)

`tests/moved.rs`: `MovedUp` wraps the ARM64 generator and moves each state up by 64 KiB: the program counter, every
memory change, the base register of an access (the generator sets it to the address less the access's offset), and
every register or exclusive-monitor address inside the generator's pages; tags and bits above 48 stay. INFERRED:
a register that holds a value in that range only as data moves too, which changes the state but not the check,
since form P and every behavior run the same moved state.

Recorded instructions (job native-r2m, 2026-11-26 11:26 UTC, 54 s):

| Instruction | States | Refused unmoved | Refused moved | Meet a known behavior | Meet none | Of those, with the tag kept | Form P measured |
|---|---|---|---|---|---|---|---|
| Rdvl | 27 | 27 | 0 | 27 | 0 | | one known behavior |
| Brk | 18 | 18 | 0 | 18 | 0 | | one known behavior |
| StpSignedOffset64 | 31,280 | 31,280 | 0 | 19,994 | 11,286 | 11,286 | no behavior agrees |
| LdrImmediatePostIndex64 | 9,024 | 9,024 | 0 | 7,200 | 1,824 | 1,824 | no behavior agrees |
| StrImmediateUnsignedOffset64 | 15,036 | 15,036 | 0 | 10,512 | 4,524 | 4,524 | no behavior agrees |
| LdrImmediateUnsignedOffset64 | 10,528 | 10,528 | 0 | 8,408 | 2,120 | 2,120 | no behavior agrees |
| AddShiftedRegister64 | 3,680 | 3,680 | 0 | 3,680 | 0 | | one known behavior |
| AddsShiftedRegister64 | 4,880 | 4,880 | 0 | 4,880 | 0 | | one known behavior |
| Csel64 | 4,360 | 4,360 | 0 | 4,360 | 0 | | one known behavior |
| MrsCtrEl0 | 3 | 3 | 0 | 3 | 0 | | one known behavior |
| total | 78,836 | 78,836 | 0 | 59,082 | 19,754 | 19,754 | 6 of 10 |

Every state that meets no behavior is a data abort through a tagged base (top byte 0xA5): form P reports the address
without its tag (0x12000), every known behavior expects it with the tag (0xA500000000012000, or 0x0500... for the
other behavior). Cause (READ): the stub's fault handler takes the address from `si_addr`, and Linux clears bits 63:56
there unless the handler is installed with `SA_EXPOSE_TAGBITS`; the aarch64 zygote's `action_flags` lack it. The fix
is that flag plus untagging the address wherever form P looks up its own pages (`resolve_fault`, `abort`'s
mapped-or-not); NOT MADE, for the orchestrator (one line): it changes the address `TrapHandler::handle_memory_fault`
receives, which the kernel turns into a guest's `si_addr`, so a guest can observe it, unless the kernel strips the
tag as Linux does for a handler without the flag.

Every instruction: see "Every instruction, moved" below. The behavior-source suite on the moved generator (the
`behavior_source` module of tests/moved.rs): `measured_behavior_agrees_with_the_source` FAILED (suite.rs:90, as the
outcomes below explain); the other three were stopped unfinished after 1 h 15 min.

### Every instruction, moved (MEASURED, job native-r2all 20261126-123210, Graviton4, release, 10 threads)

`every_instruction_measured_on_form_p_when_moved` measures each listed instruction on form P from the moved states,
a line per instruction (log kept at wcontainers-scratch/native-restart-r2c/all.txt):

| Outcome | Instructions |
|---|---|
| one known behavior | 2,881 |
| no behavior agrees | 1,530 |
| no known behavior (Hint, MsrImmediate, Sys, Sysl) | 4 |
| refused | 0 |
| never ended | 9 |
| listed | 4,424 |

The 9 that never ended: B, BCond, Bl, Cbnz32, Cbnz64, Cbz32, Cbz64, Tbnz, Tbz (the listed instructions with no
line; Br, Blr and Ret ended). After 30 minutes their 9 stubs each ran at 99.9% CPU and the 9 measuring threads
slept waiting on them; the job was stopped. INFERRED: a state whose branch targets its own instruction (offset 0) is
a loop inside one piece, which no landing ends, so the single instruction's count never stops it: a form P fault in
`run_alone`, to fix and test next. Of the 1,530 that agree with no behavior, the tagged base explains every state of
the four recorded memory instructions above; the rest are not yet sorted by cause, and some are this test's move
(INFERRED: a base in a vector register, as SVE gathers have, is not moved, and an index register that holds a
value inside the generator's pages is).

### The zygote's own crate (the orchestrator's ruling 1)

`crates/executor/implementation/host-process-zygote` (`wcontainers-executor-host-process-zygote`, commit b8fd1c392):
`layout.rs` (moved whole: where a stub's process holds its pages), `pages.rs` (the control and register pages'
offsets, `Resume`, `CommandKind`, `ExitKind`), `stub.rs` (a stub's fixed descriptors, thread flags, stop signal),
`zygote.rs` (its stack frame, the shared block's receive frame, `StubDescriptor`, `Request`, `MESSAGE`,
`ZygoteEnd`, the restartable-sequences numbers, the section name, `TOP_AT`), and the two assembly modules
`zygote/aarch64.rs` (1,474 lines) and `zygote/x86_64.rs` (964), unchanged, each under its own
`#[expect(unsafe_code, reason = "..")]`. Its manifest holds the `[lints.rust] unsafe_code = "deny"` table;
dependencies: wcontainers-abi, libc, linux-raw-sys only. host-process re-exports what its tests name
(`layout`, `pages::{control, register, Resume, ExitKind}`, `stub::{SOCKET_FD, MEMORY_FD, BLOCK_FD, STOP_SIGNAL}`,
`zygote::ZygoteEnd`), keeps the `Zygote` that starts and talks to it, and now has `[lints] workspace = true`: its own
`deny` table is gone. The two layout checks against the ARM64 output crate (the slot table, the floor entries) stay
in host-process (code.rs, pages.rs), so the zygote's crate depends on nothing of ours but the abi.

Measured at b8fd1c392 (Linux 7.0.0-1018-aws, rustc 1.99.0):
- Graviton4 (load 51 to 56): `cargo fmt --check` of both crates exit 0; `cargo clippy --all-targets -- -D warnings`
  exit 0, 0 findings; the library and 20 binaries (zygote, stub, files, host, threads, stop, touch, memory, slice,
  placement, embedder, floor, step, translated, run, interrupt, copy, forged, in_process_way, in_process_attacks):
  exit 0, 110 passed, 0 failed, 3 ignored. Before the format pass, the same with differential and the two in-process
  measurements (job of 11:36): 110 passed, 1 failed (run.rs:787 "it ran", a counted turn that made no progress at
  load 47), 5 ignored; run, zygote and stub then five times in a row: 14, 8 and 8 passed each time.
- Xeon, `--jobs 12` (load 7 to 11): clippy as above exit 0; every target of both crates: exit 0, 67 passed, 0
  failed, 2 ignored (the count of the second run's Xeon line). At 11:53 the placement test
  `the_runners_of_two_containers_take_different_cpus_and_their_threads_follow` failed 10 times in 10 on this tree
  and 3 in 3 on the unchanged 48ef08c11 ("the guest thread follows its runner", left Some(1), right Some(4)): not
  this change; it passed at 12:04.
- Unsafe (the root manifest's command): host-process 0 -> 0, host-process-zygote 0 (its two marks are
  `#[expect(unsafe_code)]` attributes, which the command leaves out, as before in host-process).
- Linter: not run this run.

### The abi `Cpu` bound (the orchestrator's ruling 2; READ at origin's tips, 2026-11-26 12:06 UTC)

- Kernel, origin/kernel-port 36bf10eed: `git grep -nw Cpu origin/kernel-port -- crates/kernel`: no line. The last
  call (`executor.address_space()` in `GuestMachine::new`) is gone in cacbe5488 ("the kernel bounds its spaces by the
  start's ceiling"); docs/status-kernel.md there still lists it as owner line 3 (not yet updated).
- Runtime, origin/runtime-restart 93637d42e (2026-11-25 23:06, older than the kernel's change): 13 lines left, all
  in single-kernel: container.rs:10, 37 (the bound) and 168 (`Cpu::address_space(&executor).end`, the one call);
  described.rs:9, 42, 53, 72, 282, 294 (bounds); implementation.rs:13, 166 (`exit(&mut self, cpu: &mut dyn Cpu,
  ..)`), 173, 174 (its own `Execution: Cpu` trait). docs/status-runtime-restart.md line 30 says the bound is kept
  only for the kernel's `address_space`, which the kernel no longer reads.
- So form P's kernel, busybox and speed tests wait on the runtime dropping those lines (and on X2, X3), not on the
  kernel. This branch does not hold kernel-port 36bf10eed (no merge was asked this run).

### Form I (RI): state

Not built this run: the correction, the measurement on the moved states and the zygote's crate took it. Nothing
of RI waits on another track. The first piece, in order:
1. The memory: one pool reserved in a process of form I's own, each memory a window of `WINDOW_BITS` (4 GiB) at
   `Way::InProcess { slot }`'s base, `MemorySpace` + `PageTable` over it with a memfd per memory as form P does
   (the embedder's view through memmap2), the window's mapping fixed with linux-process's `mmap_fixed_noreplace`.
2. The entry: a marked method in linux-process `direct` that loads a register block, x28 the register page, and
   branches to translated code at `IN_PROCESS_ENTRIES`' floor; the floor's entries come back through it.
3. Faults and stops: the signal stack and handler, and the raw mask, each one marked method there.
Then bar items 1 and 2 on it (in_process_way's window-edge test, two I memories and a P memory in one embedder).

## The last run's work pushed, R2's bar at it, form I's first piece (run of 2026-11-27)

### The last run's work, committed and pushed (MEASURED: `git status`, `git log`, `git push`)

It sat uncommitted in this worktree: 10 files, 579 lines added, 92 removed. Formatting: `cargo fmt` of the four crates
on the rented machine changed one file only (tests/interrupt.rs, a 3-line layout; md5 of every `.rs` in the six
folders before and after), fetched back with `arm-run --fetch`. The inside's native.rs and the monitor's
tests/runner/mod.rs are outside cargo fmt's packages; `rustfmt --check` on them reports only lines above this run's
one-line changes (old marked `unsafe` blocks), left as they were. Commits, pushed (origin tip ef04a4a78):
- cf7f2a7a3 a counter read's stop carries the guest's state at the read (arm64-stop; the inside and the monitor's
  test runner ignore the new field);
- afea587d8 the zygote's fault handler keeps the top byte of a fault's address (`SA_EXPOSE_TAGBITS`);
- 0f5b2ce44 form p ends a guest at its time slice (`HostProcessConfig { slice }`, default one 1000 Hz tick),
  stops at counter reads, reports a fault's tag and ends a lone branch to itself. The tag (READ, execution.rs:660,
  863, 884): the state the execution stops at keeps the chip's address with its tag; the handler is given
  `untagged(address)`, as Linux gives a handler installed without `SA_EXPOSE_TAGBITS`, so what the kernel turns
  into a guest's `si_addr` does not change;
- ef04a4a78 the executor conformance suite tests the time slice, counter reads, branches to themselves and tagged
  fault addresses (four new cases: `branch_to_itself_runs_once_alone`, `slice_ends_a_guest_that_never_traps`,
  `counter_read_ends_execute_at_the_read`, `fault_through_a_tagged_address_keeps_the_tag_in_the_state`).

### Merges (MEASURED)

His main (his checkout, fetched: ac696ea19) is already inside (`git merge-base --is-ancestor FETCH_HEAD HEAD`: 0;
`git log HEAD..FETCH_HEAD`: 0 commits): no merge. The 91 files of his 29 interface folders: 0 differ from his main.

### R2's bar at ef04a4a78 (MEASURED, Linux 7.0.0-1018-aws, rustc 1.99.0, 12 jobs)

Graviton4 (job native-restart 20261127-040352, load 27 to 40), every target of host-process by name, then the lib:
- `cargo fmt --check` of host-process, conformance, arm64-stop, the zygote and the three linux-process crates: 0;
  `cargo clippy --all-targets -- -D warnings` on the same: 0.
- 21 binaries and the lib: 134 passed, 0 failed, 3 ignored (stub 1, memory 1, floor 1). Conformance with
  `--skip behavior_source --skip agrees`: 25 passed (the four new cases among them), 5 left out: the three
  behavior-source cases and `agrees_with_precise_instruction_set`, which wait on the owner's question below and the
  instruction track's recording. Differential 1 passed (53 s). That run's `--skip agrees` also left out two of
  in_process_way's four; they ran at 72c6e0209 below: 4 passed.
- linux-process suite: 10 passed.

Xeon (job 20261127-040626, load 15 to 23; a first start at 96 jobs, the machine's default, was stopped after clippy
and run again at 12): clippy exit 0; host-process, its zygote and linux-process, every target: 74 passed, 0 failed,
2 ignored.

### Form I (RI): its first piece, the memory (commits b60f54ef8, 72c6e0209)

Built (form I's own process holds the pool, the orchestrator's ruling 3; this piece is what runs inside it):
- `crates/linux-process`: two more methods, each one marked line in `direct`: `map_file_within` (a shared mapping
  of a file at whole pages inside a fixed mapping the handle holds, `MAP_FIXED` over its own reservation only) and
  `protect_within` (`mprotect` there). Both refuse pages not wholly inside (`EINVAL`) and any executable protection
  (`EPERM`): bytes another party writes never run as this process's code. Two new suite cases.
- `crates/executor/implementation/in-process` (`wcontainers-executor-in-process`, ARM64 Linux, `[lints] workspace
  = true`, 0 `unsafe`): `InProcessPool` hands out slots 1 to `IN_PROCESS_SLOTS` (2,047), each reserved whole
  (`1 << SLOT_BITS`, 8 GiB, by `mmap_fixed_noreplace`; a slot something else of the process maps is passed over);
  `InProcessMemory` + `InProcessPageTable` implement his `MemorySpace` + `PageTable` over a 4 GiB sealed memory file
  shown in the window at the slot's base (`Way::window_base`), the 4 GiB after it never mapped (the mark lies
  there). Guest permissions give the host pages read and write only; execute gives nothing (guest code never runs
  from its own pages). Borrowed bytes go by position in the files (pread, pwrite), no view of guest memory in Rust.
  `map_from` moves the other memory's pages into a shared block (a memory file of their own) that both windows then
  show, so a memory's own file is never shown by another; `unmap_from` shows the own file again (zero there);
  `copy_from` copies data extents (holes stay holes) and shows the same blocks for mapped pages; `zero` punches
  holes. The slot is given back only after its reservation is unmapped.
- Tests (crate's own; checks read the window through `/proc/self/mem` and its protections from `/proc/self/maps`):
  tests/memory.rs 9 (zeros and nothing allowed when new, the mark's bytes never mapped; borrowed bytes are the
  window's, across pages and at the window's last page; permissions per page; two memories apart; addresses past
  the window, reversed or unaligned refused; zero; mapping both ways, a mapping of a mapping, permissions kept;
  unmapping; copy of bytes, holes, permissions and mappings), tests/slots.rs 1 (every slot taken once, `NoSlot`
  after, given back unmapped and taken again).

Measured at the pushed 72c6e0209 (job native-restart 20261127-041727, Graviton4, load 50 to 113): fmt and clippy
of the eight crates exit 0; in-process 10 passed (`slots taken 2047, left out 0`, run before); linux-process 12
passed; host-process 136 passed, 0 failed, 3 ignored (21 binaries, conformance as above, the lib); in_process_way 4,
in_process_attacks 2. Ten runs in a row of the in-process and linux-process tests: every one passed, after a race
of this run's own was fixed: the first version of the two new suite cases searched for pages where an older case
does and, run in parallel, mapped the page that case had just checked was unmapped (1 failure in 3); each new case
now searches a region of its own. Xeon (job 20261127-041733): clippy exit 0, every target 76 passed, 0 failed (the
in-process crate is empty there until W3).

Not run: `cargo reviewable check` (no linter build on the machine this run); the linter's findings on the new crate
are unknown.

RI's bar, state: items 1 and 2 (window edges on the I executor; two I memories and a P memory in one embedder)
need the executor; the memory's part of item 2 holds for two I memories (two_memories_have_windows_apart,
the mapping and copy tests). Item 3 holds (run of 2026-11-26). Items 4 to 6 wait on the executor, 5 and 6 also on
X2, X3. Item 7: holds for what is built (0 in in-process; linux-process 11 marked, none UNSOUND).

Next piece, waiting on no other track: the entry (a marked method in linux-process `direct` that loads a register
block, x28 the register page, and branches to translated code at `IN_PROCESS_ENTRIES`' floor, the floor's entries
coming back through it), then faults and stops (signal stack, handler, raw mask), then `Executor` and
`ExecutionInterrupter` written as a loop of "run until the next trap, then ask the handler".

For the owner, still open (written above, "For the owner (one question)"): may a behavior source say which addresses
a state's memory may use (`BehaviorSource::addresses()`)?

## Form I's entry: code runs in this process until it calls the floor (run of 2026-11-27, second)

### The start of this run (MEASURED: `git status`, `git log`, `git fetch`)

The work the brief called uncommitted was already committed and pushed by the run before (origin tip 03b15216f, the
section above); the worktree was clean. His main (fetched: ac696ea19) was already inside; the owner's interface files
(every `crates/*/interface.rs` his main holds) are byte-identical to his main (`git diff --quiet`: 0). The four
interface files this branch adds (kvm, hypervisor-framework, linux-process, linux-socket-options) are the tracks'
API crates, not on his main.

### Built (commits c019fd1cd, 041ebbda8, b7c8eae95; pushed, origin tip b7c8eae95)

- `crates/linux-process`, three more items. `map_code(address, code)`: a memory file of the bytes, sealed against
  shrinking, growing and every write, then mapped shared, readable and executable, `MAP_FIXED_NOREPLACE` (one marked
  line): no one, this process included, can change code that runs. `exit_code()`: the 16 bytes of an exit (`stp x23,
  x30, [x28, #256]`, `ldr x23, [x28, #272]`, `blr x23`, `udf`). `run_code(&mut RunFrame)`: one naked function of
  assembly, which keeps x19 to x30, d8 to d15, FPCR and TPIDR_EL0 on the thread's stack, loads every register from
  the frame (x28 the frame, x23 the code's first address) and branches; an exit saves every register the code left
  into the frame, puts the thread's back and returns the exit's address. New plain types in the interface:
  `Arm64Registers`, `RunFrame` (32 words the code owns, at x28 + 0, then 4 words of the run, then the registers).
- `crates/executor/implementation/in-process`, module `run`: `floor()` maps one page of exits at the in-process way's
  entries (`IN_PROCESS_ENTRIES`' page), once per process; `InProcessThread` holds a frame, `enter(way, state, page,
  float, at)` takes the stop crate's `in_process::rejoin`, `run()` gives `Exit::Call(code)` from the exit's address,
  and `hardware()`, `page()`, `after()` give what `in_process::resolve` reads. Compile-time checks tie the exits to
  the way: x28 is `PAGE`, x23 is `SCRATCH`, an exit is one entry, the page and the 4 words after it fit the frame.
- No new trait. No owner file changed. The `Executor` itself is not written yet: the run is the step it loops on.

### Tests (MEASURED)

- linux-process suite, 2 new: `maps_code_no_one_can_write` (refuses an unaligned address, part of a page, nothing:
  `EINVAL`; a mapped place: `EEXIST`; maps `r-xs`; a write through `/proc/self/mem` is refused and the bytes stay;
  the drop unmaps); `runs_code_until_an_exit_and_keeps_the_thread_s_own` (code that changes TPIDR_EL0, FPCR's rounding
  mode, sp, d8 and x19, then exits: every register in the frame is what it left, x23 the exit, x28 the frame, pc and
  x30 after the branch, the frame's own words untouched; after it the test thread's thread-local reads its value and
  1/3 rounds as before; then two threads run it at once).
- in-process tests/run.rs, 3 new, on translated code of the in-process way run natively in this process
  (`ldr x1, [x2]`, `add x3, x1, #5`, `str x3, [x2, #8]`, `add x15, x24, #1`, `movz x8, #172`, `svc #0`):
  each resolves through `in_process::resolve` to `Stop::Syscall` with every one of the 31 registers the guest's
  (x15 and x24, which the way withholds, among them), pc after the `svc`, sp unchanged, the store in the memory's
  window. `two_memories_run_apart_each_in_its_own_window` (slots of one pool, runs A, B, A: each reads and writes only
  its own); `a_thousand_runs_leave_the_thread_its_own` (1,000 runs on one thread, the guest's thread pointer kept
  apart from the thread's, its thread-local and rounding as before).
- A race in the old suite fixed: `refuses_a_page_at_a_bad_address_or_length` searched the same page as
  `maps_a_fixed_page_and_unmaps_it_on_drop` and, run at once, mapped the page the other had just checked was unmapped
  (1 failure, job 20261127-061904); it now searches its own region.

Before the push (Graviton4, job 20261127-062112, load 43 to 46): `cargo fmt --check` of the four crates 0; clippy
`--all-targets -D warnings` of them and host-process and its zygote 0; the in-process and linux-process tests ten
times in a row, each time memory 9, run 3, slots 1, linux-process 14 passed, 0 failed. Xeon (job 20261127-062129):
clippy 0; linux-process 10 passed, three times.

At the pushed b7c8eae95 (Linux 7.0.0-1018-aws, rustc 1.99.0, 12 jobs), linux-process's three crates, in-process,
host-process, its zygote and arm64-stop; tests with `--skip behavior_source --skip
agrees_with_precise_instruction_set` (the cases that wait on the owner's question and the instruction track):
- Graviton4 (job 20261127-062450, load 43 at the start, up to 198 from other jobs): `cargo fmt --check` 0; clippy
  `--all-targets -D warnings` 0; tests exit 0, 43 test binaries, 164 passed, 0 failed, 6 ignored (1,377 s, most of it
  differential in this build).
- Xeon (job 20261127-062456): clippy 0; tests exit 0, 77 passed, 0 failed, 2 ignored (in-process is empty there).

Not run: `cargo reviewable check` (its naming rules ask a decision model over the network; no build of it on the
machines this run); the hostile-guest suite as a whole (in_process_attacks ran in host-process above: passed).

### Security (MEASURED, the root manifest's command, and `#[expect(unsafe_code` marks)

- linux-process: lines 11 -> 12 (`map_code`'s mmap), all in `direct`; marks 11 -> 13. The 13th is the attribute
  `#[unsafe(naked)]` of the run, which the command leaves out (it starts `#[`); its mark sits on the module `entering`,
  since rustc refuses `expect` on a naked function (E0736). That mark is UNSOUND: a safe fn runs whatever code the
  frame's pc names on its own stack; only the translated code's promise (it reaches its window and its frame alone)
  keeps this process's memory as Rust holds it. FOR THE ORCHESTRATOR (one line): `run_code` is safe by signature and
  UNSOUND by Rust's rules, as every entry into other code is; ruling 2 put it here; say whether an UNSOUND mark is
  acceptable for it, or which form you want.
- in-process 0 -> 0; host-process 0; zygote 0 by the command (its two marks unchanged); arm64-stop 0.
- New dependencies: none from outside; in-process now depends on arm64-stop (ours), and in its tests on the
  translator, guest-cpu and arm64 (ours).
- A signal that reaches a thread while its guest code runs is taken on the guest's stack inside the window: the next
  piece (the signal stack) closes that. Until then nothing of form I runs outside these tests.

### RI's bar, state

Item 1: the four seeded in_process_way tests run on unicorn and in a P stub; on form I natively, the six instructions
above pass; the window-edge test needs faults (next piece). Item 2: two I memories each see only their own bytes,
natively (above); a P memory beside them in one embedder waits on the executor. Item 3 holds. Items 4 to 6 wait on
the executor, 5 and 6 also on X2, X3. Item 7: holds (0 in in-process; linux-process 13 marks, 1 UNSOUND, above).

Next piece, waiting on no other track: faults and stops (a signal stack per thread and the fault handler, both marked
methods in linux-process `direct`, the raw mask), so that the mark, a guest fault and an unmapped slot end a run as a
`Taken::Access`; then `Executor` and `ExecutionInterrupter` written as a loop of "run until the next trap, then ask
the handler"; the slot table's pages (map_code within a reservation) for pieces that jump.

For the owner, still open (written above): may a behavior source say which addresses a state's memory may use
(`BehaviorSource::addresses()`)?

## Form I's faults, stops and executor (run of 2026-11-27, third)

### Start (MEASURED: `git fetch` of his checkout, `git merge-base --is-ancestor`, `git diff --quiet`)

His main is still ac696ea19 and already inside (ancestor: 0); every owner `crates/*/interface.rs` is byte-identical to
it. The four interface files his main lacks (kvm, hypervisor-framework, linux-process, linux-socket-options) are the
tracks' API crates.

### The check's weak tests, planted again (MEASURED, mutants in job native-ri3-mut on Graviton4)

- Rounding: both run tests now compute 1/10, which rounds to 0x3fb999999999999a to nearest and one unit lower toward
  zero, and read FPCR itself back (`LinuxProcess::read_fpcr`, one marked line) before and after; the guest's mode in
  the runs is toward zero. Mutant: FPCR's restore (`msr fpcr, x9`) deleted: `runs_code_until_an_exit_and_keeps_the_thread_s_own`
  FAILED (exit 101).
- Write seal: `maps_code_no_one_can_write` now also takes the code's file (`LinuxProcess::code_file`) and expects the
  seal listed, a write refused (`EPERM`) and a second, writable shared mapping of the file refused (`EPERM`, memmap2's
  safe `map_raw`). Mutant: `SealFlags::WRITE` removed: the test FAILED (exit 101). An `mprotect` of the mapping itself
  has no test: no safe call reaches it from a test under `forbid`.

### The UNSOUND mark (the orchestrator's ruling)

- `InProcessThread::enter` and `run` are private to the executor crate: module `run` is no longer public, and the
  executor (below) is its only caller. No safe public method of the executor runs code a caller names.
- `LinuxProcess::run_code` keeps its one UNSOUND mark. Its obligation is written in its doc and in the mark: the code
  reads and writes no memory but the mappings made for it and the frame's own words; its stack is its own, whatever its
  stack pointer holds; it makes no system call; it changes the general and vector registers, NZCV, FPSR, FPCR and
  TPIDR_EL0 and no other register user space can write (TPIDR2_EL0, SVCR, DIT, SSBS, TCO, the SVE bits above 128);
  x28 holds the frame at each of its instructions.
- For the owner (policy, not a design change here): may a safe method of an outside API crate run machine code its
  caller names, or must it take a value only the translator can make? Today: a safe method, marked UNSOUND.

### RI's third step: signal stack, handlers, raw mask (commits 00a7791bd, 45bdc04f0)

In `crates/linux-process` (`direct`, each use one marked block):
- `prepare_run_thread()` gives a `RunThread` (not `Send`): a signal stack of its own (a guard page, then a record
  page at the stack's bottom, then at least 256 KiB, or 8 times AT_MINSIGSTKSZ), the run's handlers installed once per
  process (SIGSEGV, SIGBUS, SIGILL, SIGTRAP with `SA_ONSTACK | SA_NODEFER`, the stop `RUN_STOP_SIGNAL` = SIGUSR1 with
  `SA_ONSTACK`, each blocking the stop), and every signal blocked but those and SIGFPE by the raw `rt_sigprocmask`,
  which reaches 32 and 33. Its drop puts the earlier stack and mask back. `EBUSY` for a second one on a thread.
- `run_code(&mut RunThread, &mut RunFrame) -> RunEnd`: `Exit(address)`, `NotEntered`, `Stopped`, `Fault { address,
  write, alignment }`, `Raised(signal)`. The run writes into the record where its parts lie, then the frame; the
  handler finds the record by the signal stack's address the kernel hands it (never through the thread pointer, which
  may be the guest's; it touches no thread-local and sets no errno). A stop before the code starts ends the run
  `NotEntered` (also one that came before the run); in the code, `Stopped` with every register; in an exit or the
  run's own saving, it waits for the next run; a fault in the code ends the run with ESR's WnR from the frame's record
  and BUS_ADRALN for alignment; a fault anywhere else goes back to the handler the process had before.
- In-process `run`: a stop inside a floor entry before it changed a register is the call it was making; an alignment
  fault at sp or pc is `Taken::StackAlignment` / `JumpAlignment`; every other fault `Taken::Access`; the mark, a guest
  fault and an unmapped slot each end the run as `Taken::Access`.

Tests (linux-process suite, now 18): faults of a load and a store at an unmapped page, a load through a misaligned sp,
a branch to a misaligned address, `udf`, `brk` (registers at the instruction, the thread's own kept; an exclusive load
of a misaligned address did not fault on Graviton4, so it is not used); a stop from another thread while code runs
`b .` with its sp pointing into this process's memory (a pattern), at an unmapped page and at 0; a stop before the run;
the mask (`SigBlk` of `/proc/thread-self/status`: all but the eight, 32 and 33 among the blocked; another thread's
unchanged; back after the drop; `EBUSY`).
Mutants (MEASURED): stop handler without `SA_ONSTACK`: the stop test FAILED (the pattern was written); no signal stack
at all: the test binary died of SIGSEGV; the mask not set: the mask test FAILED.

### The executor and its interrupter (commits c11e93117, 1c22d1349)

`execution.rs`: `InProcess` implements `Executor` and `BehaviorSource`; `InProcessExecution::run` is a loop of
"run until the next trap, then ask the handler" (`Run::until_trap`, `ask_handler`), so a synchronous `run_until_trap`
is a small change. The reference path: every guest instruction is a piece of its own (`LookAhead::None`), translated
for the in-process way, cached by slot, displacement, address and instruction word, and mapped sealed in a code area;
no slot table page is mapped, so every exit faults in the slot table and lands. Each slot's slot table (2^35 bytes)
and displaced code's (slot 0's) are reserved inaccessible, so nothing else of the process can be mapped where code
jumps. `InProcessInterrupter` asks before the next entry and sends the stop to the thread; a slicer ends a slice of
1 ms with no trap or translation as an interrupt. A fault's tag comes from the access's operand (the in-process way
drops it before the host access, so no host fault reports it).

Tests (in-process, run 9, memory 10, slots 1), all through the executor: system call and its return; two memories;
1,000 executions keep the thread's own (thread-local, FPCR, a tenth); faults (read of a page that allows nothing, write
of a read-only page, a jump to a page without execute; retry after the handler allows the page); **every access form
outside its window is stopped**: 18 forms (ldr base, immediate, unscaled negative, register, shifted register,
sign-extended word, pre- and post-index, ldp, ldrb, str, stp, ld1, st1, ldxr, stxr, ldar, a load through sp) at 4
targets each (the other memory's data by its host offset, this window's guard, 2^40, below 0): 72 stopped, each a
fault at the guest's address, the other memory's data unchanged; signals while guest code runs with a hostile guest
sp (into its own writable page holding a pattern, into a page it may not touch, outside its window): the pattern is
untouched; sp moved out and back in; an interrupt before the run; the slot tables held inaccessible.
The outside test found a real fault: a vector structure store outside the window was given to the handler as a read
(fixed: `SimdMemory { load: false }` is a store).
Mutants (MEASURED): fault handlers without `SA_ONSTACK`: the run binary died of SIGSEGV; the vector store read: FAILED;
displaced code not run displaced: hangs (timeout 300 s, exit 124); the request not taken before entry: hangs (124);
the slot table not reserved: FAILED.

The executor suite (`conformance_run.rs`, against the Neoverse V2 recording, MEASURED): 25 cases pass, among them
the slice, a branch to itself alone, a fault through a tagged address, a counter read, interrupts answered continue.
Fail: `agrees_with_precise_instruction_set` and `behavior_source::measured_behavior_agrees_with_the_source` fail in
the recording's own measurement ("an instruction shows no one known behavior"), the two form P's bar skips too;
`interrupt_after_the_end_does_nothing`: the reference path's one fault per instruction makes even one count down
outlast the 1 ms slice. `behavior_source::execute_agrees_with_execute_in_place` and `execution_is_deterministic` did
not finish in 30 minutes at that speed. Linking pieces through slot table pages is what removes both.

### Off the legacy `abi` crate

`PAGE_SIZE` is gone from in-process (its own `GUEST_PAGE`, with its link). `Permissions`, `Access` and
`SystemCallRequest` stay: his executor interface names them (`PageTable::set_permissions`, `TrapHandler`).

### The bar at the pushed 1c22d1349 (MEASURED, Linux 7.0.0-1018-aws, rustc 1.99.0, 12 jobs)

Crates: linux-process (interface, direct, conformance), in-process, host-process, its zygote, arm64-stop. Tests skip
`behavior_source`, `agrees_with_precise_instruction_set`, `interrupt_after_the_end` and `interrupts_answered_continue`
(the names above; the last two also skip form P's copies, which passed at b796f5c04: 43 binaries, 175 passed, 0
failed, 6 ignored, job 20261127-133632).
- Graviton4 (job native-ri3 20261127-150123, load 82 to 103): `cargo fmt --check` 0; clippy `--all-targets -D warnings`
  0; form I and linux-process five times in a row, each time suite 23, run 9, memory 10, slots 1, linux-process 18
  passed, 0 failed; all tests exit 0, 44 binaries, 195 passed, 0 failed, 6 ignored.
- Xeon (job 20261127-150128): clippy 0; tests exit 0, 77 passed, 0 failed, 2 ignored (form I is ARM64 only).

### Linter (MEASURED: `cargo reviewable check` from reviewable-rust da55b9d7 built on the machine, no model key, so the
naming and summary questions are unanswered; findings in linux-process and in-process)

At d19523a8c (before this run): 566. At 1c22d1349: 875. By rule at 1c22d1349: magic_literal 288, number_constant_without_link
86, summary_not_one_line 84, name_unanswered 80, summary_unanswered 75, function_summary_not_third_person 68,
public_outside_interface 52, summary_too_long 42, conformance_not_run 30, constant_defined_twice 25,
summary_not_one_sentence 16, conformance_untested_method 8, comment_too_long 5, interface_item 4,
summary_starts_with_name 4, hook_name 2, implementation_folder 2, verb_not_first 2, comment_budget_exceeded 1,
trait_not_implemented 1. Most magic literals are the run's assembly offsets and the tests' instruction encodings. Not
cleaned this run.

### Security (MEASURED: the root manifest's command, `git grep -nw unsafe <rev> -- '<folder>/*.rs' | grep -vE ...`)

| Crate | unsafe lines d19523a8c | 1c22d1349 |
|---|---|---|
| linux-process (all in `direct`) | 12 | 25 |
| in-process | 0 | 0 |
| host-process | 0 | 0 |
| host-process-zygote | 0 | 0 (its 2 marks unchanged) |
| arm64-stop | 0 | 0 |

The 13 new blocks, each marked with its reason: the signal stack's map, its guard, its record, the stack and raw
mask set, their restore on drop, the handlers' install, the earlier handler put back, the handler's five (its
arguments as references, the fault address, the frame's records, the stack's record, the running frame), and
`read_fpcr`. Plus the naked run's attribute, under the module's one UNSOUND mark (unchanged in number). No lint table
lowered, no exclusion; every crate keeps `[lints] workspace = true` but `direct`'s existing deny table. New
dependencies: none from outside (in-process now uses aarch64-cpu, already in the lock, and our crates; the
linux-process conformance crate uses memmap2, already in the lock). Hostile-guest tests: in_process_attacks passed in
the bar; on form I itself the outside-window test (72 accesses, 18 forms) and the hostile-stack signal test pass.

### RI's bar, state

Item 1 (exactness at window edges, seeded): not yet on form I. Item 2: two I memories apart and every access form
stopped at the other's data (above); a P memory beside them waits. Item 3 holds. Item 4 (cost) waits on linked
pieces. Item 5: the executor suite runs on I (25 pass; three fail as above); kernel, busybox and differential tests
wait on X2, X3. Item 6 waits on the same. Item 7: unsafe only in linux-process `direct`, each marked, one UNSOUND.

Next, waiting on no other track: slot table pages (code mapped within the reserved table, one sealed page per 256
slots, each slot unlinked when its line is announced changed or its page loses execute), so pieces link and the
suite's count-down cases finish; then look-ahead beyond one instruction, and the window-edge exactness test.

## The owner's `run_code` ruling, the check's plants, one operation per mark (run of 2026-11-27, fourth)

### Start (MEASURED: `git fetch` of his checkout, `git merge-base --is-ancestor`, `git diff --quiet`)

His main is still ac696ea19, already merged (`merge-base --is-ancestor` 0). Branch `translator-confinement` 5db90a9ff
merged (a fast-forward: it was cut from this branch's tip) for `TranslatedInstructions`. Every owner `interface.rs` that
main has is byte-identical to main's.

### The ruling: `instructions`, the mapping a run takes, a `pc` outside it refused (commits 7f43c42d7, 7d8640f4e)

- linux-process: `CodeMapping` is `InstructionMapping`, `map_code` is `map_instructions(address, instructions,
  window, displaced)`, `code_file` is `instructions_file`, `exit_code` is `exit_instructions`, `run_code` is
  `run_instructions(thread, &InstructionMapping, frame)`; every doc line says instructions. New `RunEnd::Refused` and
  `WINDOW_BASE_REGISTER` (x24).
- `run_instructions` refuses, running nothing and changing nothing, a `pc` that is not a 4-byte-aligned address inside
  the mapping, and for instructions not displaced a stack pointer (top byte ignored) outside the mapping's window; it
  sets x24 to the window's base itself (FOR-THE-NATIVE-TRACK.md (b), (c)).
- The executor translates with `translate_instructions` and maps `TranslatedInstructions::padded`, each piece with its
  window and displacement; `Loaded` holds the `TranslatedInstructions`.
- The pool reserves 64 KiB below every window (FOR-THE-NATIVE-TRACK.md (d)): a slot is `[base - 64 KiB, base + 2^33
  - 64 KiB)`, so a window's lower guard is its own whether the slot below is held or not. The test checks it for slot 1
  and another, held and given back.
- Not done, and why: `Entry::Start | Resume(Stopped)` (refusal by construction, entry only at a piece's start or a stop
  point). The executor's resumes (`Resolved::Again` and the others) re-enter at a `pc` the stop crate computes with
  answered registers; carrying a `Stopped` token through them is the next run's change. Until then a caller can still
  enter mid-piece inside the mapping. The one UNSOUND mark stays, its obligation narrowed to that and to the bytes
  being the translator's: linux-process cannot name `TranslatedInstructions` (it is below the translator), so
  `map_instructions` takes bytes. For him, one line: may `TranslatedInstructions` live where linux-process can name it
  (or linux-process take a sealed token the translator crate makes), so that `map_instructions` takes only it?

### The check's surviving plants, each with a test (MEASURED, job nr-hand on Graviton4, each plant 3 rounds)

| Plant | Test that catches it | Rounds caught |
|---|---|---|
| L12 `stp q0, q1` of the exit deleted | `takes_every_register_in_and_gives_every_register_back` (every x +1, x29 += x30, every v inverted) | 3 of 3 |
| I7 interrupt asked before the run not checked | `an_interrupt_asked_before_the_execution_is_taken_first_by_a_guest_that_keeps_making_system_calls` | 3 of 3 |
| I11 the write of an atomic to a read-only page | `a_fault_is_a_write_or_a_read_as_linux_reports_it` (ldadd, dc zva on READ_ONLY and outside, ic ivau) | 3 of 3 |
| I6 code change announced on a forbidden page goes on | same test, `ic ivau` on NOTHING, and goes on on READ_ONLY and DATA | 3 of 3 |
| L3 a stop in the entry not aborted (timing) | `keeps_every_register_through_stops_that_land_anywhere` (2,000 stops at least) | 3 of 3 |
| I9 a stop in an exit on the floor page (timing) | `interrupts_that_land_anywhere_change_nothing_the_guest_sees` | 2 of 3 at 2,000 calls; lengthened |
| dc zva not a write (check item 3) | `a_fault_is_a_write_or_a_read_as_linux_reports_it` | 3 of 3 |
| no guard below the window | the slots and memory tests | 3 of 3 |

The check's other items: I10 (`JumpAlignment`) is unreachable and removed (a misaligned pc is found before entry; a
piece branches only to aligned addresses), and with it the alignment-at-pc arm of the stop; the host's write bit is no
longer used (the instruction decides, `access_of`, atomics and `dc zva` now writes, as Linux's `is_write_abort`); a
foreign fault or stop now goes to the handler the process had before (a SA_SIGINFO handler is called, a default or
ignore is put back for a fault), and a run's handler stays: `earlier_handlers` test, own process, with signal-hook's
safe handlers. Not this track's and left: `dc cvau` on a forbidden page (the translator's `CleanCache` copy), the
whole-workspace `cargo fmt` diffs in other crates, form P's load-dependent flake in `moved.rs`.

### Mutants (MEASURED: cargo-mutants 27.1.0 on Graviton4 only, each copy building in its own folder; not in any lock)

A first run (nr-mut0) shared one build folder between copies, so its verdicts are void; it was stopped. The valid runs:

- in-process `execution.rs`, `run.rs`, `memory.rs`, against tests run, memory, slots and behavior (the executor
  conformance suite is too long per mutant): at 2fd27f085 74 missed of 366; at 3eeb1ec26 15; at 0132e8f2c (job
  nr-mut3) 310 mutants, 210 caught, 13 timeouts, 73 unviable, **14 missed**.
- linux-process `direct/implementation.rs`, against its conformance suite and the earlier-handler test: at 0132e8f2c
  99 of 262 done when the machine reached a load of 424 and the job was stopped: 52 caught, 36 timeouts, 18 unviable,
  **11 missed**.

Each survivor at 0132e8f2c, and what was done:

| Survivor | Verdict |
|---|---|
| execution.rs:52 `+`→`-`, `<<`→`>>` (the instruction area's start) | equivalent: any start outside the windows, tables and floor serves; the test that pieces lie outside every slot and table catches the one that is not |
| execution.rs:160, 162 (the next free place's bound and step) | equivalent: allocation order and the area's 2^40 bytes, never filled by a test |
| execution.rs:505 the landing guard made false | not equivalent: a two-piece loop then takes seconds, not a slice each; the test now bounds it (5 s), after this run's mutants |
| execution.rs:643, every linux-process `|`→`^` (11 sites) | equivalent: each `|` joins disjoint bits (flags, instruction fields, a tag on an untagged address) |
| memory.rs:200 `Block::eq` → false | equivalent: only stops adjacent equal ranges from merging; the `true` mutant is caught by the side-by-side blocks test |
| memory.rs:284, 298 `<`→`>` (stop after a short read or write) | equivalent: a memory file's reads and writes below its end are whole |
| memory.rs:746 `<`→`<=`, 760 `-`→`/` (copy loop) | equivalent: one more empty turn; a slower copy of the same bytes |
| run.rs:36 `/`→`%` | equivalent: weakens a compile-time assertion only |
| run.rs:143 `&`→`^` (the floor page of a stopped pc) | equivalent for every pc the test reaches; the floor-stop arm itself is caught by the interrupt storm |
| run.rs:181 `resume` → () | not equivalent, and a real defect behind it: checking every general register after `msr`/`mrs fpsr` FOUND that the guest's x30 came back as a host address (0x2004_0000_..., this process's instruction area). Form I gave the stop crate a call's pc after its branch into the floor; form P and the stop crate's `after_call` take it at the branch, so the resume skipped the piece's reload of x30 from the register page. Fixed in run.rs (the pc at the branch, as form P's `h.pc - INSTRUCTION`); a guest-visible register and a leak of a host address to the guest (SECURITY) |
| direct:115 `KEPT_BYTES` `+`→`*`, 135 `1 << 18`→`>>` | equivalent: a larger save area; the signal stack's floor from AT_MINSIGSTKSZ |

### Assembly plants (MEASURED, job nr-asm at 0132e8f2c; the plant list, once in docs/, is now in the track's scratch folder)

156 plants, one per instruction line of the naked run: 95 caught by a failing test, 55 past the 150 s limit (each of
those copies' test binaries was still spinning more than three hours later, found and killed at 00:15: a hang, so
caught; the driver now kills a timed-out copy's whole process group), 6 missed: the saves and restores of the thread's d8 to d15 (5 lines; a
caller's values in those registers are seen only by code built with optimization, and the tests are built without),
and the exit's save of FPSR (the every-register test now sets every FPSR flag, after the plant run).

### Two stop-storm defects in this run's own test (MEASURED, fixed in a4185d5b8 and fe315a8f8)

The first form of `keeps_every_register_through_stops_that_land_anywhere` ran a stopped run on from its frame. It hung
in the bar for 36 minutes: a stop between `add x23` and `blr x23` resumed with x23 the first address again (the run
sets x23 at every start), so `blr x23` branched to itself. The executor never does that (a stopped piece starts again
at its first instruction); the test now does the same and checks the registers at each stop. A stop sender with no
pause also starved the runner on a loaded host; it now pauses between stops. The L3 plant is caught 3 of 3.

### The bar at the pushed fe315a8f8 (MEASURED, Graviton4, job nr-bar 20261128-033952, load 105 to 160, 12 jobs)

Crates: linux-process (interface, direct, conformance), in-process, host-process, its zygote, arm64-stop. Skips:
`behavior_source`, `agrees_with_precise_instruction_set`, `interrupt_after_the_end` (the check's run showed
`interrupts_answered_continue_change_nothing` passes; its skip is gone).
- `cargo fmt --check` 0; clippy `--all-targets -D warnings` 0.
- All tests: 46 binaries, 224 passed, 1 failed, 6 ignored. The failure is form P's `recorded_instructions_on_form_p_when_moved`
  (StpSignedOffset64: 1 of 31,280 moved states meets no known behavior), host-process code this run did not change: the
  load-dependent flake the check found.
- in-process and linux-process five rounds in a row: 89 passed, 0 failed each round.
- Xeon at 0132e8f2c (job nr-bar-x86 20261127-211010): fmt 0, clippy 0, 46 binaries, 77 passed, 0 failed, 2 ignored.
  The commits after it change only ARM64-only code and docs (INFERRED); the machine could not be reached afterwards.

### Linter

Not measured this run: the Xeon, where it was building, went away mid-build, and the ARM64 machine stayed above a load of
150 for hours. 875 findings at 1c22d1349 (last run); not cleaned.

### Security (MEASURED: the root manifest's command; `#[expect(unsafe_code` marks)

| Crate | unsafe lines 21d82e37e | fe315a8f8 |
|---|---|---|
| linux-process (all in `direct`) | 25 | 30 |
| in-process | 0 | 0 |
| host-process | 0 | 0 |
| host-process-zygote | 0 | 0 |
| arm64-stop | 0 | 0 |

Each of the 30 is one operation under its own `#[expect(unsafe_code, reason = ...)]` whose reason is its obligation
(31 marks: those and the `entering` module's, over the naked run's attribute, the one UNSOUND mark). The 5 more: the
blocks that did two or more things are split (stack and mask set, their put-back, the handler's two arguments), the
handler install is now one raw `rt_sigaction` (no `zeroed`, `sigemptyset`, `sigaddset`), and the chain to an earlier
handler takes two `transmute`s (one per handler form). New dependencies: none from outside (signal-hook 0.3.18, already
in the lock for host-process, now a dev-dependency of `direct`). No lint table lowered, no exclusion; the two
`cfg_attr(not(aarch64), expect(dead_code))` are on fields only ARM64 reads. Hostile-guest tests: in_process_attacks
passed in the bar; on form I the outside-window test (18 forms x 4 targets) and the hostile-stack signal test pass.
Security fixed this run: a guest's x30 no longer comes back as this process's instruction address after a float status
access; 64 KiB below every window are held (the confinement track's measured reach below a base); a foreign fault no
longer turns form I's handler off for good; atomics and `dc zva` outside the window are writes.

### Next

Waiting on no other track: `Entry::Start | Resume(Stopped)` in linux-process (refusal by construction; a resume keeps
x15, x23, x30 and the piece's kept registers, FOR-THE-NATIVE-TRACK.md section 1), carried through the executor's
resumes; then RI's slot table pages (linked pieces), look-ahead, the window-edge exactness test; the linter clean-up.

## His main merged, the check's plants and wrong value, the re-entry pinned (run of 2026-11-28, fifth)

### Start and the merge (MEASURED: `git fetch` of his checkout, `git merge`, `git diff --quiet`)

- His main was b9cab24fe. Merged normally in c6f95a9ec. The conflict was in `crates/volatile-bytes/implementation/{pointer,shared-mapping}`; both folders are now exactly those of `volatile-bytes-follow-up` 3331c4714 (`git diff --quiet 3331c4714 -- <folder>`: equal), the proven versions (the copy bounded by the view's own length).
- Every `crates/*/interface.rs` his main has is byte-identical to it at the tip, and so is every file beside them his main has (loop of `git diff --quiet`; the only differing top-level files are translator-test and translator manifests and scripts, other tracks', unchanged by this run).
- This branch had added only `address()` to `PointerBytes` and `SharedMapping`; `part` and `bytes(count)` had come from his earlier main, and his main removed `part`. Callers moved:
  - form I's and form P's bytes implement `read_at` and `write_at` (their `read`/`write` are the trait's defaults); a copy past the end moves nothing before any address is formed.
  - the KVM behavior source (`kvm-single-step`) reads and writes guest memory through `read_at`/`write_at` at an offset it checks.
  - `crates/kvm` and `crates/hypervisor-framework` truly need an address to give the API: KVM's `userspace_addr`, `hv_vm_map`'s `addr`. Not re-added to volatile-bytes. For now each direct crate maps its own memory (`UserMemory`, `HvfMemory`: an `Arc<MmapRaw>` and a `PointerBytes`, one marked `PointerAndLength::new` each). The linter flags both types (`implementation_folder`, `public_outside_interface`). For the owner: code below.
- The hypervisor-framework change could not be compiled: the Mac is not used, and the ARM64 machine has no Darwin target (`rustup target list --installed`). INFERRED to build.

For the owner, one line: `crates/volatile-bytes/implementation/shared-mapping`: `pub fn address(&self) -> usize` and `impl Clone for SharedMapping` (or a view kept by its `Arc`) for the two API crates that give memory to the hardware by address; until then each maps its own memory under one marked line.

### (1) The check's wrong value: the write bit of an atomic (MEASURED, probe through `run_instructions`, Graviton4, CPU part 0xd4f)

| Access | unmapped | inaccessible | read-only |
|---|---|---|---|
| ldadd, stadd, ldaddal, swp, cas, casp | read | read | write |
| str, stlr, stxr, dc zva | write | write | write |
| ldr, ldxr | read | read | (no fault) |
| ic ivau, dc cvau | no fault | no fault | no fault |

Form I now reports an atomic or a compare-and-swap as a read where its page cannot be read (outside the window always) and as a write where it can. The committed test states every row for ldadd, swp, cas, str and dc zva on READ_ONLY, NOTHING and GUARD, from this measurement. Probe and log: scratch `native-restart-run5/evidence/`.

### (1) The check's ten surviving plants (MEASURED, plant loop in release at c5abb8d99)

Plant loop in release at c5abb8d99 (the check's 31 plants, their texts as the code now has them, and this run's own), job nr5-plant; a second pass at 9aac1f8e4 for the plants added after it, job nr5-plant2. Each plant is applied alone, and the two packages' tests run in their own process group.

| Plant | c5abb8d99 | 9aac1f8e4 |
|---|---|---|
| A01-A06 (pc and sp refusals, tag, x24) | caught | |
| A07 one-argument earlier handler not called | caught | |
| A08 earlier default action not put back | caught | |
| A09, A10 | caught | |
| A11 stop handler without SA_RESTART | caught | caught |
| A12, A13, A14 d8 to d15 not saved or restored | caught | |
| A15, A17 | caught | |
| A16 FPCR not read | caught | |
| A18 a fault handler that defers the fault | | caught |
| A19 a stop with no handler before given back to the default | | caught |
| B01 `cas` always a read, B02 an atomic always a write | caught | |
| B03-B08, B10-B15 | caught | |
| B09 an atomic outside the window readable | caught | |
| C01, C02 the pc of a call, ended or stopped in the floor | caught | |
| D01-D03 | caught | |
| E01 a continuation reached panics | reached: the run binary was killed at 1500 s (exit 137) | |
| F01, F02, F04-F06 the C handlers' own lines | caught | caught |
| F03 the C one-argument handler installed with SA_SIGINFO | survives | survives |

F03 survives, and so do five mutants of the SA_SIGINFO guard in `on_signal_elsewhere` (below). The reason is the same for all six: AArch64's calling convention. A handler of one argument called with three, or of three called with one, gets x0 the same and leaves x1 and x2 as they were. No test can tell the two apart. The two arms stay because Rust gives no meaning to a call through a function pointer of another signature.

What changed for them:
- A07, A08: `earlier_actions.rs`, a test binary that runs itself as a child. A one-argument earlier handler comes from a C library the child preloads (`one_argument_handler.c`, built by `build.rs`). The default action is SIGILL's; the child must die of SIGILL (signal(7)).
- A11: the suite's `a_stop_between_runs_lets_a_blocked_call_go_on` (a read of a pipe goes on through 8 stops, signal(7)); the interface now states it.
- A12 to A14: `keeps_the_floats_a_call_keeps` carries eight floats around a loop of 16 runs, each changed by its own operation. Measured caught in release and in the test profile.
- A16: the run reads FPCR and TPIDR_EL0 once x9 and x10 hold addresses of its own, so a read left out restores an address, which the test sees. The thread's float control is checked by `read_fpcr` (zero, as Linux starts it) and by its effects (rounding, flush to zero, default NaN).
- B01: the write-bit test faults a `cas`.
- C02: `ended`, the end of a run split out of `InProcessThread::run`, is unit-tested: a call's pc is its `blr` whether the run ended at the exit or was stopped at any instruction of it (Arm ARM, BLR).
- C03: `InProcessThread::resume` is gone. The continuations Again, FloatStatusNotKept and LastTarget changed nothing in form I: the thread goes on from its `blr x30`, x30 already the address after it. The FPSR it handed over was the one thing that differed, and it was a defect.

A NEW DEFECT FOUND BY THE BAR (MEASURED; guest-visible, fixed in d16485072): form I lost FPSR's cumulative flags between pieces. An inexact `fadd` and then `mrs fpsr` read 0, not IXC. Form I's run takes FPSR in from its frame and gives it back exactly, so the float status is now kept from the start. Test: `an_inexact_add_sets_the_float_status_the_guest_reads_back` (Arm ARM FADD, IXC).

A SECOND DEFECT FOUND BY THE VOLATILE BYTES SUITE (MEASURED, fixed in 6872db5f8): form I's `read_at`/`write_at` at an offset at or past the end formed an address past the window and panicked. The suite now runs on form I's and form P's bytes, and on both API crates' memory.

### The check's NONBLOCKING items

- Short transfers: form I's copies loop until whole (`read_whole`, `write_whole`). A host refusal is a host failure (panic). A 2 GiB + 12 KiB borrow is written and read back whole (`a_borrow_longer_than_one_host_transfer_is_read_and_written_whole`).
- The SVE probe's one `asm!` of several instructions: unchanged.
- The landing guard: a unit test with no timing (`a_landing_ends_only_a_run_alone`).
- Linter: measured; see below.
- Entry: below, under (4).

### (2) linux-process direct: the 30 unsafe lines (MEASURED at c5abb8d99, the root manifest's command)

Lines at e397c1875 (`direct/implementation.rs` has not changed since). 25 before this track's runs of 2026-11-27, 30 at 9c831fbed, and 30 now: the same operations, renumbered. 31 lines name `unsafe_code` in a mark (`git grep -c`): these 30 and the `entering` module's over the naked run, the one UNSOUND mark.

| Line | Operation | Mark's reason (its obligation) |
|---|---|---|
| 321 | `let sent = unsafe {` | tgkill: sound with any arguments, which are plain integers, and its result an integer; unsafe only as a foreign call (neither rustix nor nix signals one thread of another process) |
| 349 | `let mapped = unsafe {` | mmap of an inaccessible page at a fixed address: sound because FIXED_NOREPLACE replaces no mapping any reference points into, and only the returned handle holds the page |
| 381 | `let mapped = unsafe {` | mmap with FIXED over pages of the handle's own mapping: sound because `pages_within` keeps them inside it, the handle is borrowed mutably and makes no reference into them, and the protection is never executable |
| 409 | `unsafe {` | mprotect of pages of the handle's own mapping: sound because `pages_within` keeps them inside it, no reference points into them, and the protection is never executable |
| 457 | `let mapped = unsafe {` | mmap of sealed instructions at a fixed address: sound because FIXED_NOREPLACE replaces no mapping any reference points into, only the returned handle holds the pages, and their file is sealed against writes, so no reference sees them change |
| 537 | `let mapped = unsafe {` | mmap at an address the kernel picks: sound because a new private mapping replaces nothing, and only the returned handle holds it |
| 554 | `unsafe { rustix::mm::mprotect(mapped, page, MprotectFlags::e` | mprotect of the new mapping's first page: sound because only this function holds the mapping yet and no reference points into it |
| 561 | `unsafe {` | ptr::write of the record at the stack's bottom: sound because that page is mapped readable and writable, the address is page-aligned, and only this function holds it yet |
| 597 | `let stack_set = unsafe { libc::sigaltstack(&wanted, &mut ear` | sigaltstack setting this thread's signal stack: sound because the stack is mapped and outlives every signal on it, since the returned handle, which never leaves this thread, puts the earlier stack back before it unmaps it, as the refusal below does |
| 606 | `let mask_set = unsafe {` | rt_sigprocmask setting this thread's raw mask: sound because both pointers are to live 64-bit sets of this frame, the size the kernel's set has, and a mask changes no memory |
| 622 | `unsafe {` | sigaltstack putting back the stack this thread had: sound because it is the stack the kernel gave back just above, before this function unmaps its own |
| 710 | `unsafe {` | slice::from_raw_parts of 32-bit atomics over the shared mapping: sound because the mapping is page-aligned, readable and writable, as long as its file, which cannot shrink, lives as long as `words`, and is reached here only through atomics |
| 724 | `unsafe {` | slice::from_raw_parts of 64-bit atomics over the shared mapping: sound as `shared_words32`, a page being aligned to 8 |
| 740 | `unsafe {` | asm `mrs fpcr`: sound because it writes only its output register and touches no memory, stack or flag (nomem, nostack, preserves_flags) |
| 754 | `unsafe {` | asm `mrs ctr_el0`, which Linux lets user space read: sound because it writes only its output register and touches no memory, stack or flag |
| 767 | `unsafe {` | asm `dc cvau`: sound because cleaning a line changes no memory's value and no register, and at an address not mapped it faults as a read does |
| 779 | `unsafe {` | asm `ic ivau`: sound because invalidating instruction lines changes no memory's value and no register, and at an address not mapped it faults as a read does |
| 800 | `unsafe {` | asm setting p0 and FFR, calling getppid and storing both: sound because it writes at most one predicate register's bytes into each buffer, names every register it changes, and the Z bits above 128 the call may clear hold nothing in code built without SVE (the compile_error above) |
| 876 | `let set = unsafe {` | rt_sigaction: sound because both pointers are to live actions of the kernel's layout and set size, and every handler this crate sets (`on_run_signal`) or puts back (one the kernel gave back) keeps to what a handler may do |
| 1018 | `let info = unsafe { &*info_at };` | dereferences the signal's information: sound because the kernel hands a handler installed with SA_SIGINFO a valid siginfo_t, read here only while the handler runs |
| 1024 | `let context = unsafe { &mut *context_at.cast::<libc::ucontex` | dereferences the interrupted context mutably: sound because the kernel hands a handler installed with SA_SIGINFO a valid ucontext_t on its signal frame, which only this handler reaches while it runs |
| 1030 | `let address = unsafe { info.si_addr() } as u64;` | reads the union's fault address: sound because the kernel fills si_addr for every fault signal of a run, and for the stop the value read is never used |
| 1040 | `let records = unsafe { &*(records_at as *const [u8; RECORDS_` | dereferences the records after the frame's registers as bytes: sound because the kernel's signal frame holds those 4096 bytes right after the registers, aligned to 16 (its uapi sigcontext header), and they are only read here |
| 1053 | `let record = unsafe { &mut *(bottom as *mut SignalStackRecor` | dereferences the record at the signal stack's bottom mutably: sound because a signal stack's bottom is mapped readable and writable, and on one of this crate's the record lies there, used by this thread's run and handler alone, never at once; on another, its first word is not its own address and nothing is written |
| 1078 | `let frame = unsafe { &mut *(record.running as *mut RunFrame)` | dereferences the running frame mutably: sound because while a run is on the record holds its frame's address, which the run borrows mutably and does not touch until this handler returns |
| 1121 | `let earlier = unsafe {` | makes the earlier handler's address a function: sound because it is an address the kernel gave back for this signal with SA_SIGINFO, which a handler of these three arguments was installed with |
| 1134 | `let earlier = unsafe { core::mem::transmute::<usize, extern ` | makes the earlier handler's address a function: sound because it is an address the kernel gave back for this signal without SA_SIGINFO, which a handler of one argument was installed with |
| 1155 | `unsafe {` | sigaltstack putting back the stack this thread had: sound because the handle never left the thread that made it, and this runs before the handle's own stack is unmapped |
| 1163 | `unsafe {` | rt_sigprocmask putting back the raw mask this thread had: sound because both pointers are to live 64-bit sets, the size the kernel's set has, and a mask changes no memory |
| 1405 | `let unmapped = unsafe { rustix::mm::munmap(self.address as *` | munmap of the handle's own pages: sound because only the handle holds them and no reference points into them |

30 lines, each under its own `#[expect(unsafe_code, reason = ...)]`.

### (3) The confinement track's request (FOR-THE-NATIVE-TRACK.md section 7)

`a_reentry_after_a_slot_fault_sets_the_frame_and_the_base` (unit test in execution.rs) translates a piece, enters it with the guest's x24 = x28 = 0x1234 and runs it. It checks that x24 is the window's base and x28 the frame's address. It also checks that a pc one instruction before the piece, a pc between two instructions, and a stack pointer outside the window of a piece not displaced are refused (`Exit::Refused`). MEASURED passing.

### (4) `Entry::Start | Resume(Stopped)`: not built, and why (READ, the run's assembly)

- A run branches into its instructions through x23 (`ldr x23, [pc]; br x23`). A resume must set every register to the stopped run's, x23 among them, and then branch to a pc with no register left.
- Ways that hold:
  - (a) resume through a signal return: the run raises its stop on itself, and the handler loads every register and pc from the frame into the context it returns to;
  - (b) the translator keeps one register free at each stop point.
- (a) is this crate's alone: its assembly, and its one UNSOUND mark's obligation narrowed to "entered at a piece's first instruction, or resumed from a `Stopped` this crate made".
- (b) is the translator's.
- Form I itself never resumes mid-piece after a stop (it starts the piece again), so nothing runs wrong today. The pc refusal holds for every pc of the mapping, not by construction.
- I stop here, as the brief says for an interface change: which of (a) or (b)?

### Mutants (MEASURED: cargo-mutants on Graviton4 only, its binary in this run's target folder, never in a lock file)

Whole files for form I (`execution.rs`, `run.rs`, `memory.rs`) and linux-process direct (`implementation.rs`); the merge's callers on the lines the run changed (`--in-diff`, from 9c831fbed). Timeouts are rerun alone with a 900 s limit, against baselines of 53 s (form I) and 0.7 s (direct).

| Files | Commit | Mutants | Caught | Timeout | Unviable | Missed |
|---|---|---|---|---|---|---|
| in-process, 3 files | c5abb8d99 | 315 | 227 | 16 | 72 | 0 |
| linux-process direct | c5abb8d99 | 212 | 168 | 14 | 21 | 9 |
| direct, the functions of every timeout and the one deferral survivor, 900 s | e397c1875 | 100 | 79 | 15 (each hung 900 s) | 6 | 0 |
| in-process, the functions of every timeout, 900 s | e397c1875 | 65 | 44 | 17 (each hung 900 s) | 4 | 0 |
| host-process `execution.rs`, changed lines | 9aac1f8e4 | 12 | 12 | 0 | 0 | 0 |
| kvm direct, changed lines | e397c1875 | 18 | 16 | 1 | 1 | 0 |
| kvm-single-step, changed lines | d389693e2 | 7 | 4 | 3 | 0 | 0 |

Earlier passes of this run (at 7a3eda2d1 and e9a191839) found 4 and 8 survivors in form I and 48 in direct. Each was answered:
- by a test of the right value: Block's equality; a place for a piece; a landing; the last page of a fixed mapping; FPCR zero; a stop with no handler before; a fault in an earlier handler; NZCV through stops;
- by the code written without a form that changes nothing: flag sets as `union`s or sums of bits apart; the kept area as a `repr(C)` layout; copy lengths from ranges; `SS_DISABLE` dropped, since Linux keeps no address for a disabled stack; the records' end at a size of zero;
- or by removal: the signal stack's fixed floor (now eight frames of AT_MINSIGSTKSZ); a `pending = 0` at a stop's end, which entry has already cleared; `PAGE_WORDS`; `resume`.

The 9 missed in direct at c5abb8d99:
- `install_run_handlers` `+`→`-` (901): it drops SA_NODEFER. Caught since e397c1875 (the rerun above; plant A18 caught).
- `read_fpcr` → 0 (734): every thread here has FPCR zero, and no safe code can set it otherwise, so a zero from the mutant and a zero from the chip are one value. The one survivor with no test.
- `dc_cvau`, `ic_ivau` → () (762, 774): on Graviton4 they change nothing a test can see. The probe found that neither faults even on an unmapped page, and form P's `publish_code` calls them only where CTR_EL0 asks.
- the SA_SIGINFO guard in `on_signal_elsewhere` (1115, 5 mutants): the calling convention, as plant F03 above.

So 8 survivors remain, every one equivalent on this chip or ABI for the reason given. None is shown unreachable, and none is removed.

### Assembly plants (MEASURED; list and runner in scratch, `native-restart-run5/scripts/asm_plants.py`)

One plant per instruction line of the naked run (156), each deleted alone, in release. The direct crate's tests are given 600 s, and a plant that runs out is tried again alone with 1200 s; it is called a hang only if it runs out twice. Job nr5-asm, at 9aac1f8e4 (the run's assembly is unchanged from c5abb8d99): 147 caught by a failing test, 4 hung twice, 5 missed.

| Missed at 9aac1f8e4 | Since |
|---|---|
| `stp d10, d11` and `ldp d10, d11` | caught: the kept-floats test now carries twelve values, more than d8 to d15, so an optimized build uses all eight |
| `mrs x9, fpcr` | caught: FPCR is now read into x1, which the caller sets to every bit, so a read left out restores a control `read_fpcr` sees. The stale register before was an address whose control bits happened to be zero in that build |
| `str x0, [x23, #{nzcv}]` (the exit's flags) | caught: the kept-floats test's instructions `cmp x0, x0` and the run must give back Z and C |
| `adr x9, 2f` before `top_exit` | survives, equivalent: x9 then still holds `0b`, the entry's first address. The exit region then starts at the entry, and `handling` classes the entry first, so no signal is handled otherwise |

The four fixed lines, all eight d8 to d15 lines and the TPIDR_EL0 read were deleted again one at a time at 4e0302c5a. Each was caught in release and in the test profile (job nr5-float). The 4 that hung twice: `adr x10, 4f`, `ldr x9, [x11, #{top_pending}]`, `str xzr, [x11, #{top_running}]` and `str xzr, [x11, #{top_pending}]`. Each breaks a stop's bookkeeping, and the stop storm then never finishes.

### The bar at the pushed 4e0302c5a (MEASURED)

Job nr5-bar 20261128-193511 at 4e0302c5a, Graviton4, load 121 to 207, 12 jobs. Packages: linux-process (interface, direct, conformance), in-process, host-process, its zygote, arm64-stop, kvm direct, kvm-single-step, volatile-bytes pointer and shared-mapping. Skips: `behavior_source`, `agrees_with_precise_instruction_set`, `interrupt_after_the_end`.
- `cargo fmt --check` 0; clippy `--all-targets -D warnings` 0.
- All tests: 66 binaries, 362 passed, 2 failed, 12 ignored. The failures:
  - kvm-single-step's `measured_behavior_agrees_with_the_source` ("an instruction shows no one known behavior"). The same at 9c831fbed, before this run (job nr5-kss-base): not this run's. Every other test of that crate passes, those that need KVM too (`--include-ignored`), at both commits.
  - form P's `recorded_instructions_on_form_p_when_moved` (moved.rs:311), the known flake; form P's code changed only in `read_at`/`write_at`.
- The volatile bytes suite: 14 of 14 on form I, on form P and on kvm direct's memory.
- in-process and linux-process direct three rounds in a row: 118 passed, 0 failed each.
- The bar before it, at d389693e2 (job 20261128-180706): the same counts, but fmt 1 (form P's `tests/volatile_bytes.rs`, which `cargo fmt` had not seen before its `[[test]]` was declared; formatted in 3f6f38d53).
- x86: not run. The Xeon could not be reached all run (every `--status` said so).

### Linter (MEASURED: reviewable-rust da55b9d7 built on the machine, no model key; his main's answers file)

At 7a3eda2d1 against 9c831fbed, findings by path. The tip's counts have no `*_unanswered` rows, since his main's answers file came with the merge.

| Path | 9c831fbed | 7a3eda2d1 |
|---|---|---|
| crates/linux-process/ | 672 | 596 |
| in-process | 360 | 230 |
| host-process `execution.rs` | 120 | 57 |
| kvm direct | 56 | 14 |
| hypervisor-framework direct | 39 | 23 |
| kvm-single-step `implementation.rs` | 150 | 92 |

On lines this run added there were 54 findings at 7a3eda2d1. Fixed in e9a191839: the one-line summaries, the duplicated test constant names, and the build script's flags. Left:
- `conformance_not_run` on the four `volatile_bytes` tests: the rule wants every suite run from `conformance_run.rs`.
- `implementation_folder` and `public_outside_interface` on `UserMemory` and `HvfMemory`: the owner item above.
- The run's assembly lines as `magic_literal`, as every line of it already was.
Not rerun at the tip.

### Security

Unsafe lines, the root manifest's command (`git grep -nw unsafe <rev> -- '<folder>/*.rs' | grep -vE ':[0-9]+:\s*(//|#\[|#!\[|unsafe_code,|reason = )'`):

| Crate | 9c831fbed | 4e0302c5a |
|---|---|---|
| linux-process (all in `direct`) | 30 | 30 |
| kvm (direct) | 20 | 21 |
| hypervisor-framework (direct) | 93 | 94 |
| volatile-bytes pointer | 7 | 11 (his proven version, 3331c4714, as it is there) |
| volatile-bytes shared-mapping | 1 | 1 |
| in-process, host-process, host-process-zygote, arm64-stop, kvm-single-step | 0 | 0 |

- The +1 in kvm and in hypervisor-framework is one marked `PointerAndLength::new` each, for the memory the API is given by address (the owner item above).
- No lint table lowered, no exclusion, no `allow`.
- New dependencies, all already in the lock: `cc` as a build dependency of linux-process direct, for the test's C library; `memmap2`, byte-sink and byte-source for hypervisor-framework direct; byte-sink and byte-source for kvm direct; the volatile bytes conformance crate for four test targets. None from outside the lock.
- UNSOUND marks: 1, `entering`, unchanged.
- Hostile-guest tests: in_process_attacks passed in the bar. On form I the outside-window, hostile-stack and slot-guard tests pass.
- Security fixes this run:
  - an atomic outside the window or on a page it may not read is reported as Linux reports it;
  - form I copies past the end form no address;
  - a fault inside an earlier handler stays deliverable (tested now);
  - a stop with no handler before never gives the default back (tested now).
- The full hostile suite is still not ported to form I.

### Next

- The owner's word on SharedMapping's address (the line above). The API crates' own memory goes away with it.
- The orchestrator's word on (4), (a) or (b). The slot table pages (linked pieces) come after it.
- Not waiting on anyone:
  - the full hostile suite ported to form I;
  - the `conformance_not_run` findings, once the suites' home is settled;
  - the x86 bar when the Xeon is back.

## The signal stack's size, every named constant planted, the check's other items (run of 2026-11-29, sixth)

His main is still b9cab24fe, already merged (`merge-base --is-ancestor`: 0). Every `crates/*/interface.rs` his main has, and every file beside them, is byte-identical to it at b17fc7f86 (loop of `git diff --quiet`: 0 differ). Code commits 150da11ea, 433e47d0a, 357a029da, 5f4fe02fb, 69ee99aec, 29c3a52da, b17fc7f86. No plant list or runner of this track is in the branch; they are in the scratch folder `native-restart-run6/scripts/`, their results in `native-restart-run6/evidence/`.

### (1) The check's blocking item: the run signal stack's size (MEASURED, release, job nr6-frames at 5f4fe02fb)

- `prepare_run_thread` now states the stack: eight frames of AT_MINSIGSTKSZ bytes in whole pages.
- `a_prepared_thread_s_signal_stack_holds_eight_frames`: a child preloads `preloaded.c` (renamed from `one_argument_handler.c`), whose SIGBUS handler, an earlier handler, runs on a prepared thread's signal stack. It writes the stack's size (`sigaltstack`) and AT_MINSIGSTKSZ, then uses 7 x AT_MINSIGSTKSZ bytes from the top down, and returns. The test states the size, 8 x 4720 rounded up to 40960 on Graviton4, and that the child succeeds.

| Plant of `SIGNAL_FRAMES` | Result |
|---|---|
| 1 (the check's) | caught: the child dies of SIGSEGV at the guard page (`signal stack 8192`) |
| 4 (half) | caught: overflow into the guard; the preloaded SIGSEGV handler ends it with 72 |
| 7 (minus one) | caught: the same, `signal stack 36864` |
| 9 (plus one) | caught: the size differs |
| 16 (double) | caught: `left: [77824, 4720]` |

### Every named constant of the files the last two runs changed (MEASURED, release, jobs nr6-pk0 to nr6-pk3 at 5f4fe02fb, nr6-kss at 5f4fe02fb)

Constants of product code only: a plant in a test's own constant changes the check, not the code under test. Each integer halved, doubled and plus one (plus one alone for a zero); a range's end so and its start plus one; a flag set and an array with each member dropped; a string changed; a struct's numeric fields so and its booleans flipped; `RUN_STOP_SIGNAL` to SIGUSR2. Every flag set written as `.union(..)` or a sum of `SA_` flags inside a function, each member dropped (the check's NONBLOCKING 2). Each plant alone; its packages tested in release, fastest first, stopped at the first that fails beyond its baseline; a package's tests killed as a process group at 1500 s.

| Files | Plants | Caught | Caught by the time limit | Refused by the compiler or a const assert | Survived |
|---|---|---|---|---|---|
| linux-process interface, direct, build script; form I run, execution, memory; form P execution; kvm direct | 375 | 223 | 11 | 72 | 69 |
| kvm-single-step | 68 | 20 | 0 | 19 | 29 |

### The survivors

Fixed by a test, each caught when planted again at b17fc7f86 (job nr6-rerun, nr6-rerunb):

| Plant | The test |
|---|---|
| `LARGEST_PREDICATE_BYTES` half, double, plus one | the predicates are as long as the longest SVE predicate, 2048 / 64 bytes |
| `UNTAGGED` half, double | a stack pointer whose whole top byte is a tag is taken; one with bit 55 set is refused |
| `NZCV` half, double | the suite's frames hold every flag, N and V too |
| `IGNORED` half, double, plus one | an earlier ignored SIGILL stays ignored (caught by the time limit: the call to address 1 is a misaligned branch, whose SIGBUS the preloaded handler returns from) |
| create_shared_words, map_instructions, form I's memory and shared block without CLOEXEC | the interface states the files close on exec; the suite reads the flags, form I's test reads `/proc/self/fdinfo` |
| form I `READABLE` without WRITE | an announcement on a page the guest may only write goes on (a write implies a read on Linux on ARM64) |
| form I `TAG` plus one | a tagged fault one byte into a page keeps that byte |
| form I `INSTRUCTION_AREA_END` double, plus one | the area ends at the displaced code's slot table |
| form I run's `INSTRUCTION_BYTES` double | the call test states the branch's link itself |
| form I `NO_WINDOW`, `WINDOW`'s start | removed: the floor maps with `Range::default()`; the memory module names only `WINDOW_END`, the one bound its code reads |

After the re-runs (MEASURED, jobs nr6-rerun and nr6-rerunb at b17fc7f86): of the 69 survivors, 19 are caught by the new tests, 3 were constants now removed, 1 ("-o") is caught from a clean build, 46 are left; the three plants of the new `WINDOW_END` are caught. kvm-single-step's 29 were not run again.

Left, each with why no test can tell it (READ unless marked):

| Plants | Why |
|---|---|
| `NOT_ENTERED` plus one, double; `WRITE` half, plus one; `ALIGNMENT` double | private flags between the handler and `run_instructions`, read only by the code that writes them: any distinct bits make the same program |
| `RUN_STOP_SIGNAL` to SIGUSR2 | every user names the constant; any signal no one else uses is the same program |
| `UNDEFINED` plus one | the exit's fourth word: `udf #1` is as undefined as `udf #0` |
| `V_AT` half; `DEFAULT_ACTION` half, double | the value is zero: the plant changes nothing |
| `RECORDS_ALIGNMENT` double; `RECORDS_BYTES` half, double, plus one | the records start at byte 288 of the frame, a multiple of 16 and of 32; the walk stops at the terminator, and Linux writes the ESR record right after the FP record (528 bytes in) |
| `EXCEPTION_CLASS_MASK` double | an EL0 data abort's class is always 0x24 and its ISS2 zero: the extra bits are never set |
| `KEPT_BYTES` double | more room kept on the thread's stack, the same offsets |
| form I `FRAME_SET_BY_THE_RUN` plus one | the run writes x28 itself before the first instruction (the re-entry test states it) |
| map flags: NORESERVE dropped (fixed page, signal stack); READ dropped from the signal stack's protection; form I's `ReadWrite` without READ | NORESERVE changes only commit accounting; Linux on ARM64 makes a writable page readable |
| form I `SLICE`, form P `DEFAULT_SLICE` (all) | a time slice's length changes when a run is interrupted, never what it gives back; the owner's coming interrupt bound replaces it |
| form I `COPY_BYTES`, form P `COPY_CHUNK` (all) | how many bytes one host call moves: the copies loop until whole (form P's three "catches" were its flaky moved.rs:311 and run.rs:787, both failing in a baseline too) |
| build script `RERUN_IF_CHANGED`, `PRELOADED_LIBRARY`, `SHARED_LIBRARY_FLAGS` drop "-fPIC" | a rebuild directive and a file name; "-fPIC" the Nix compiler wrapper adds itself (its `pic` hardening). Each passes from a clean build too (MEASURED, `cargo clean -p` first, job nr6-rerun); dropping "-o" fails that build (caught: the first pass kept the library an earlier build made) |
| kvm `KVM_ARM_MTE_COPY_TAGS` (3) | no MTE on Graviton4: the real number and a wrong one both give EINVAL on a VM without it |
| kvm `KVM_ARM_SET_DEVICE_ADDR` (3), `KVM_PRE_FAULT_MEMORY` (3) | NOT tested: no test calls either method; a test of each, stating Linux's documented result, is owed |
| kvm `USER_MEMORY_NAME` | the memory file's name, seen only in /proc |
| kvm-single-step: `SLOT_PAGES`, `ARENA_PAGES`, `RESIDENT_ROOM`, `ARENA_BYTES` half, `MEMORY_BYTES` double, `RESIDENT` end plus one (12) | NOT tested: capacities its quick tests never fill; its long cases (`execute_agrees_with_execute_in_place`, `execution_is_deterministic`) run for hours and were not run per plant |
| kvm-single-step: `WINDOW_BYTES`, `MOST_CHANGES_PAIRED`, `KEPT_ENTRIES` (8) | how much is compared or paired at once: the same result |
| kvm-single-step: `LOADING_SWITCH`, `ENTRY_SWITCH` | variables no test sets: the default path either way |
| kvm-single-step: `SME_IMPLEMENTED`, `SME_TRAPS_NOTHING` (6), `E0PD1` plus one | Graviton4 has no SME; E0PD1's plus one sets TCR_EL1 bit 0 (T0SZ's low bit) of the handler's own map, NOT explained yet |

### (2) The check's NONBLOCKING items

1. L10, the SEAL seal: now promised ("takes no further seal, so that no other holder makes a later mapping of it fail") and tested (`F_SEAL_FUTURE_WRITE` then gives `EPERM`). Both of its flag plants are caught (MEASURED).
2. `.union()` rewrites that cargo-mutants does not mutate: every member of every flag set in the changed files is a plant now (above). Of 36, the CLOEXEC ones survived and are tested now; the NORESERVE and READ ones are left, with why.
3. Survivors left in place last run: `read_fpcr` → 0 is now caught: `reads_the_rounding_a_library_set` sets rounding toward zero before main in a child and reads FPCR. `dc_cvau`/`ic_ivau` → () and the five on the SA_SIGINFO guard (calling convention, as F03) stay, as last run said; `adr x9, 2f` too.
4. A re-entry through a real slot-table fault: not built. Form I's pieces are one instruction each, so every taken branch of every multi-instruction test already goes through a slot-table fault and an `enter`; what the hardware's x24 and x28 hold there is seen only in the frame after `run_instructions`, which the re-entry test reads.
5. The hypervisor-framework change is still not compiled: no Darwin target on the machines, and no Mac builds.
6. fmt of the owner's two volatile-bytes crates: his code, unchanged.
7. `read_whole`/`write_whole` on a read or write of nothing: now the host's failure (`moved`), never a loop. cargo-mutants: its `+= → *=` and `moved → 0` mutants hang, caught by the time limit (MEASURED below).
8. Stale text: the kvm manifest says 21 uses; munmap is at line 1408.
9. S01 caught as a hang: unchanged.
10. x86: unreachable again ("the x86-64 machine (ubuntu@77.114.14.69) cannot be reached", `x86-run --status`).

### (3) Part (4) of the last run, and the slot table pages (READ)

Part (4) waits on the owner's choice, given as code in the run's result. The slot table pages wait too: linking a piece means mapping executable slot pages inside the reserved table, and under his `run_code` ruling (2026-11-27) runnable bytes are to be a value only the translator makes. Slot pages the executor writes itself would widen the one UNSOUND obligation (`map_instructions` takes any bytes until `TranslatedInstructions` reaches this crate). So they wait on the confinement track's type half and a translator-made slot page.

### cargo-mutants over the lines this run changed (MEASURED, 27.1.0 on Graviton4, its binary in this run's target folder, never in a lock file; job nr6-mut at b17fc7f86, `--in-diff` 4e0302c5a..b17fc7f86)

| Package | Mutants | Caught | Caught by the time limit | Unviable | Missed |
|---|---|---|---|---|---|
| form I | 19 | 14 | 4 (`moved` → 0 or 1, the copy loops' `+=` → `*=`) | 1 | 0 |
| linux-process direct | 0 (only doc lines changed) | | | | |
| linux-process conformance (the suite itself, tested through direct) | 17 | 8 | 0 | 0 | 9 |

The suite's nine are mutants of test code: a suite function emptied, or a test constant's shift turned. No test tests a test, so they are not survivors of the code under test.

### The bar at the pushed b17fc7f86 (MEASURED, job nr6-bar 20261129-041137, Graviton4, load 117 to 130)

- fmt 0, clippy -D warnings 0.
- 65 binaries: 365 passed, 3 failed, 12 ignored:
  - kvm-single-step `measured_behavior_agrees_with_the_source`: failing before this run (last run's job nr5-kss-base);
  - form P moved.rs:311: the known flake;
  - the owner's shared-mapping `copies_while_another_thread_writes` (mapping.rs:81): passes 10 of 10 alone (job nr6-bar 20261129-051146); a load flake in his unchanged crate.
- form I plus direct, 3 rounds: 122 passed, 0 failed each.
- The commit after it changes doc comments only (`git diff` of crates/: no line but `///` and `//!` lines).

### Linter (MEASURED: reviewable-rust da55b9d7 built on the machine, no model key, job nr6-lint at b17fc7f86)

- Findings by path: linux-process 633, form I 237, form P execution 57, kvm direct 13, hypervisor-framework direct 23, kvm-single-step 92.
- On the diff's lines (context lines included): 78. The summaries this run wrote are one short line now; the rest are earlier text in the hunks, magic literals of the suite, `conformance_not_run` on the suite's shape, and `public_outside_interface` on form I's `WINDOW_END` and `GUEST_PAGE`.

### Security

| Crate | 4e0302c5a | b17fc7f86 |
|---|---|---|
| linux-process (all in direct) | 30 | 30 |
| kvm direct | 21 | 21 |
| hypervisor-framework direct | 94 | 94 |
| volatile-bytes pointer (his, as is) | 11 | 11 |
| volatile-bytes shared-mapping | 1 | 1 |
| in-process, host-process, host-process-zygote, arm64-stop, kvm-single-step | 0 | 0 |

- linux-process direct: 31 lines name unsafe_code in a mark; 1 UNSOUND mark (`entering`), unchanged; munmap at 1408.
- No new dependency; the two manifests changed only in comments. No lint table lowered, no exclusion.
- Hostile-guest tests: in_process_attacks passed in the bar; form I's outside-window, hostile-stack and pc/sp-refusal tests pass; the full hostile suite is still not ported to form I.
- Security-relevant, new: the run signal stack's size is tested at the guard page; memory files close on exec (tested); an earlier ignored signal is never called as an address (tested); a stack pointer with bit 55 set is refused (tested).

### Next

- The owner's choice for part (4), (a) or (b); then the slot table pages, which also wait on a translator-made slot page (above).
- The owner's word on a shard's mapping for the new executor interface (in the run's result).
- Not waiting on anyone: tests for kvm's `set_device_addr` and `pre_fault_memory`, and kvm-single-step's capacities (12 plants); the full hostile suite on form I; the x86 bar when the Xeon is back.

## His main merged, a real faulting SIGILL, the kvm and kvm-single-step tests, `Entry::Start | Resume` built (run of 2026-11-29, seventh)

His main 4406c0201 merged (ace7d4128): one conflict, Cargo.lock, both sides kept; the machine's build leaves it unchanged. Every file beside a `crates/*/interface.rs` of his main: 90 compared, 0 differ (MEASURED). Baseline at the merge (job nr7-base, debug): fmt 0, clippy 0, 65 binaries, 366 passed, 2 failed (kvm-single-step `measured_behavior_agrees_with_the_source` and form P moved.rs:311, both known), form I plus direct 122 passed.

### (1) The check's two weak tests

- The ignored signal: new `an_undefined_instruction_ends_a_process_that_ignored_it`. A child ignores SIGILL before main; a run's handlers are installed; its preloaded handler of SIGWINCH runs `udf #0`. Linux forces the default action on a fault whose signal is ignored (kernel/signal.c `force_sig_info_to_task`), so the child must end by SIGILL; the test kills a child that has not ended in 60 s. preloaded.c also checks at the process's end that SIGILL is still ignored, so the sent-signal test now tells "ignore given back" from "the run's handler stays". The check's P01 is caught by both tests; "given back as the default" (P01b) by the sent one (MEASURED, job nr7 at b00f6ae08).
- `INSTRUCTION_AREA_END`: the alias and its test that restated it are removed; the area's end is `DISPLACED_SLOTS` by name, so no constant of form I is left to plant there.

### (2) The survivors

New tests and their plants (MEASURED, release, each plant alone):

| Plants | Result | Test |
|---|---|---|
| kvm `KVM_ARM_SET_DEVICE_ADDR` half, double, plus one | caught | an unknown device id is `ENODEV` (KVM api, KVM_ARM_SET_DEVICE_ADDR) |
| kss `SLOT_PAGES`, `ARENA_PAGES` (each half, double, plus one), `ARENA_BYTES` half | caught | a state that fills the 384 MiB arena exactly runs; one page more is refused with pages 98,305 and room 98,304 |
| kss `MEMORY_BYTES` double | caught | the guest memory is one first-level block of the 4 KiB granule |
| kss `E0PD1` plus one | caught | it also set T0SZ's low bit: 47-bit addresses; a store to the last page below 2^48 now runs |
| kss `RESIDENT_ROOM` double, plus one | caught (round 2, at 49240e0da) | a no-word state fills the resident pages exactly (its count is the pages written); one page more, and one a quarter past, run whole |
| `IGNORED` half, double, plus one | caught | the new test fails at its 60 s limit |

Left, each with why nothing a guest or a caller can see changes (READ; for the check to agree or not):

| Plants | Why |
|---|---|
| `NOT_ENTERED` plus one, double; `WRITE` half, plus one; `ALIGNMENT` double | private bits between the handler and `run_instructions`, written and read only there: any distinct non-zero bits are the same program |
| `RUN_STOP_SIGNAL` to SIGUSR2 | every user names the constant; any signal no one else uses is the same program |
| `UNDEFINED` plus one | the exit's fourth word, never reached: `udf #1` is as undefined as `udf #0` |
| `V_AT` half; `DEFAULT_ACTION` half, double | the value is zero |
| `RECORDS_ALIGNMENT` double; `RECORDS_BYTES` half, double, plus one | the records start at byte 288, a multiple of 32; the walk stops at the terminator and Linux writes ESR right after the FP record (528 bytes in) |
| `EXCEPTION_CLASS_MASK` double | an EL0 data abort's class is 0x24 and the bits above are zero |
| `KEPT_BYTES` double | more room on the thread's stack, same offsets |
| form I `FRAME_SET_BY_THE_RUN` plus one | the run writes x28 itself |
| NORESERVE dropped (2); READ dropped from the signal stack and from form I's `ReadWrite` (2) | commit accounting only; Linux on ARM64 makes a writable page readable |
| form I `SLICE`, form P `DEFAULT_SLICE` (6) | when an interrupt comes, never what a run gives back; the owner's bound N replaces them |
| form I `COPY_BYTES`, form P `COPY_CHUNK` (6) | bytes per host call; the copies loop until whole |
| build script (3) | a rebuild directive, a file name, and `-fPIC`, which the Nix wrapper adds itself |
| kvm `KVM_ARM_MTE_COPY_TAGS` (3) | no MTE on Graviton4: real and wrong numbers both EINVAL |
| kvm `KVM_PRE_FAULT_MEMORY` (3) | Linux 7.0 on this host answers 0 for KVM_CAP_PRE_FAULT_MEMORY; the test now states `EINVAL`, which the real number and every wrong one get from arm64's default |
| kvm `USER_MEMORY_NAME` | a name seen only in /proc |
| kss `WINDOW_BYTES`, `MOST_CHANGES_PAIRED`, `KEPT_ENTRIES` (8) | how much is compared or paired at once |
| kss `LOADING_SWITCH`, `ENTRY_SWITCH` | variables no test sets |
| kss `SME_IMPLEMENTED`, `SME_TRAPS_NOTHING` (6) | no SME on Graviton4 |
| kss `RESIDENT_ROOM` half | a smaller room only loads more states whole; the Checked mode compares every byte |
| kss `RESIDENT` end plus one | every use is in whole pages |

The check's NONBLOCKING items: P10 (`moved`) is gone: form I reads and writes its memory files with the standard library's `read_exact_at` and `write_all_at`, which fail on a read or write of nothing. P09 (the floor's window) is equivalent: no run is started on the floor's mapping. Item 3: the suite does call both kvm methods; it asserted only `is_err`, now a stated errno.

### (3) `Entry::Start | Entry::Resume`, built as (a)

Chosen: (a), a resume through the run's own breakpoint, since it puts no rule on the translator. linux-process (the track's own interface) now takes `entry: Entry`:
- `Start`: at the mapping's first instruction, whatever pc the frame holds; the stack pointer check stays.
- `Resume`: where the thread's last run that ran ended, if it was of the same mapping and ended at an exit or a stop, with the whole frame that run left (registers and words), whatever the frame holds now; else `Refused`. A stop before it starts leaves it to go on later.
- How: the thread keeps a copy of the frame at each exit or stop. A resume loads every register from it as a start does, then branches to `brk #0` inside the run; the handler, which knows it by its address, sets x23 and the pc from the frame, and the signal return gives back the rest. The entry range ends at that breakpoint, so a stop there is not entered (a stop at it once ended the run outside the mapping under a plant of the range's end, A05, which no test saw; the range now has no end of its own to plant).
- The UNSOUND obligation narrows to the bytes being the translator's: no caller can enter anywhere else.
- Form I: each piece starts with `Start`; after a call that goes on (Again, FloatStatusNotKept, LastTarget) it resumes. Its thread's `run` itself goes on after a stop inside an exit (`Exit::CallStopped`, no pc rewriting) and after any stop before the instructions start; the interrupt such a stop was sent for is seen after the piece, so N stays 1.

Cost (MEASURED, release, Graviton4, 248,000 runs each, three rounds): a start that exits at once 43 ns; a resume 1,234 to 1,268 ns; the frame copy at each exit or stop 18 ns. (b) would resume at about the start's cost, about 1.2 µs less per resume; its cost in the translator is not measured.

Tests: the resume test (refusals, a stop before a resume, another mapping run between, every register and word as left); the stop storm now resumes through 16 exits per run and after every stop; form I counts a loop of 100,000 right under an interrupt storm.

### Slot table pages

Nothing more can be built without the translator (READ): a linked piece is an executable page inside the reserved table; `map_instructions` refuses an occupied address and `map_file_within` refuses executable pages, so a new call would map caller bytes as code, which is the obligation the owner's run_code ruling keeps for translator-made bytes.

### Plants of the assembly, the resume and the C (MEASURED, release, each alone; list and runner in scratch, `native-restart-run7/scripts/code_plants.py`)

| Plant | Result |
|---|---|
| A01 `cbz x2` always a start | caught (hang, 900 s) |
| A02 every entry through the breakpoint | caught |
| A03 no `adr x23, 8f` | caught (hang) |
| A04 the resume label never stored | refused by the compiler; A04b, zero stored: caught |
| A05 the entry range's end at `br x23` | SURVIVED at b00f6ae08: removed, the range now ends at the resume label (24ad84902); A05b, that label moved: caught |
| A06 `udf` for the breakpoint | caught |
| H01 x23 not restored / H02 pc not restored | caught (hang) |
| H03 the resume known by SIGILL | caught |
| R01 record kept after a fault / R02 cleared at a stop before entry / R03 any mapping resumes / R04 a start at the frame's pc | caught |
| R05 the record's mapping not updated | SURVIVED at b00f6ae08: code made one assignment and the resume test runs another mapping between (e55a1e05a); R05b: caught |
| R06 / R06b a stop not recorded | refused / caught; R08 the frame not copied: caught |
| F01 a call that goes on started again | caught (hang) |
| F02 a stop inside an exit started again | SURVIVED (twice; once a 300 s hang under load): reachable only by a race, see below |
| F03 a stop before a resume ends the piece | caught by `a_stop_before_a_resume_leaves_it_to_go_on` |
| F04 a stop in the floor taken as a mid-piece stop | caught |
| P01, P01b (the check's ignored-signal plants) | caught |
| C01 no `udf` in the SIGWINCH handler, C03 no handler | caught; C02 the end check removed: survives, a plant of the test itself |

F02 is not equivalent: starting a one-instruction piece again after its instruction ran would run it twice. A stop lands there only between an exit's first two instructions; `a_loop_stopped_again_and_again_counts_as_it_would_alone` (100,000 counts under an interrupt storm) did not hit it in two runs. No deterministic way to put a stop there was found; it is the one survivor of this run's own code.

### The bar at the pushed beb39cd1c (MEASURED, job nr7-bar 20261129-134712, debug, Graviton4, Linux 7.0.0-1018-aws)

- fmt 0, clippy -D warnings 0.
- 65 binaries: 370 passed, 1 failed (kvm-single-step `measured_behavior_agrees_with_the_source`, failing in the baseline too), 16 ignored.
- Form I plus direct, 3 rounds: 125 passed, 0 failed each.
- At 97284c572 (form I's last change): form I's tests all pass, clippy 0.

### cargo-mutants (MEASURED, its binary in a target folder on the machine, never in a lock file)

- linux-process direct, whole implementation.rs at 24ad84902 (job nr7): 213 mutants, 158 caught, 19 caught by the time limit, 30 unviable, 6 missed: `ic_ivau` → () (Graviton4's CTR_EL0.DIC is set: no line needs invalidating) and five on the SA_SIGINFO guard in `on_signal_elsewhere` (a handler called with one argument or three: on ARM64 the extra registers still hold the kernel's info and context, so both forms call it alike); both as earlier runs reported.
- Form I, the lines changed after 24ad84902 (`--in-diff`, at 97284c572): 3 mutants, 0 missed, 1 caught by the time limit, 2 unviable.
- Form I, whole execution.rs, run.rs and memory.rs at 97284c572, three shards (jobs nr7-m1 to nr7-m3): 292 mutants, 206 caught, 14 caught by the time limit, 70 unviable, 2 missed:
  - run.rs:132, enter's `pc: at` deleted: dead since a start runs from the mapping's first instruction; removed (95a2c7421, `enter` takes no address).
  - execution.rs:254 `!=` → `==` in `execute_single_instruction_in_place` (code older than this run): the retry of a slice that ended before the one instruction ran; it differs only when the 1 ms slice ends before that instruction, which no test makes happen.

### Next

- F02 and execution.rs:254: each needs a way to make a stop or a slice land at one exact instruction; none found.
- Not waiting on anyone: the full hostile suite on form I; the x86 bar when the Xeon is back.
- The slot table pages: a translator-made slot page (above).
- The new guest-executor interface: what this code needs from it is in the run's result.

### Security

| Crate | 6f25796f2 | 95a2c7421 |
|---|---|---|
| linux-process (all in direct) | 30 | 30 |
| kvm direct | 21 | 21 |
| hypervisor-framework direct | 94 | 94 |
| volatile-bytes pointer / shared-mapping (his) | 11 / 1 | 11 / 1 |
| in-process, host-process, kvm-single-step | 0 | 0 |

- No unsafe line added (`git diff` of .rs: 0 added lines with `unsafe` outside comments and marks); the handler's resume reuses the one marked dereference of the running frame. UNSOUND marks: 1 (`entering`), its obligation narrowed to the bytes being the translator's.
- No new dependency; Cargo changes only from his main. No lint table, exclusion, help text or skill file changed.

## A resume knows its mapping by identity, the race-only survivors decided in functions, the host-dependent numbers tested (run of 2026-11-29, eighth)

His main is still 4406c0201 (fetched from his checkout; already merged). Every file beside a `crates/*/interface.rs` of his main: 104 compared, 0 differ (MEASURED).

### (1) The false claim of the seventh run, fixed

The seventh run said a caller could no longer enter translated code mid-mapping (above, "(3)", and the `entering` reason). That was false at 4903d2913: the thread kept its stop by the mapping's first address, so after a mapping was dropped and another mapped at the same address (safe code: `map_instructions` takes the caller's address), a resume ran the other mapping from the old pc with a stack pointer its start would refuse (the check's probe, MEASURED by it).

Now (07d86b645):
- each `DirectInstructionMapping` holds an identity, an `Arc<()>` made with it; the thread keeps a `Weak` to it beside the kept frame, and a resume goes on only where the two point at the same allocation. While the thread keeps the `Weak`, that allocation is never freed, so no mapping made later can have it, wherever it is mapped. Chosen over a counter because it cannot wrap and needs no overflow branch.
- every end but an exit, a stop or a stop before entry clears the kept frame in one arm, so the dead `Refused` arm the check found (K03) is gone.
- the `entering` reason now says what holds: entry only at the mapping's first instruction or where the thread's last run of that same mapping ended at an exit or a stop.
- the interface's `Entry::Resume` says "this same mapping (not one mapped at its address since)"; `dc_cvau` and `ic_ivau` no longer promise a fault at an unmapped address, which the seventh run measured false.

Tests: `refuses_a_resume_in_another_mapping_at_the_same_address` (the probe, stating `Refused` and an unchanged frame), `refuses_a_resume_after_a_fault` (K02).

### (2) The other blocking items

| Item | Done | Plants (MEASURED, job nr8-pl, release, each alone) |
|---|---|---|
| K02 a fault keeps the kept frame | test above | caught |
| K06 the resume's breakpoint known without SIGTRAP | `handling` unit test: a stop at the resume's place ends the run before its instructions (`Abort`), as anywhere in the entry | caught |
| F02 (race only) | form I's `going_on(entry, exit)` decides how a piece goes on; unit test: a stop inside an exit resumes whichever the entry, one before entry keeps the entry, every other end is returned | F02, F02b, F06, F06b caught |
| execution.rs:254 (race only) | `ran_alone(trap, at, count, pc)`; unit test of its four cases | S01 to S03 caught |
| F07 LastTarget started again | `a_call_through_the_link_register_goes_to_its_old_value_and_the_return_comes_back_after_it`: `blr x30` goes to x30's old value (BLR reads its target before it writes X30), `ret` comes back after it; each jump misses its last target first | caught |
| F08 FloatStatusNotKept started again | not reachable in form I (READ): its run makes its `FloatStatus` with `tracking: true` (execution.rs `Run::new`) and nothing sets it false, so `kept()` is always true and `resolve` never gives `FloatStatusNotKept` there; the arm stays only because the stop crate's enum is matched whole | survives, unreachable |
| V01 `KVM_PRE_FAULT_MEMORY`, and the MTE copy | kvm direct unit test against Linux's ioctl encoding: 0xc040_aed5 (`_IOWR`, 64 bytes) and 0x8030_aeb4 (`_IOR`, 48 bytes). The check's "32 bytes" is not the uapi struct: `kvm_pre_fault_memory` is 64 | V01 to V06 caught |
| kss `SME_IMPLEMENTED`, `SME_TRAPS_NOTHING` | `untrapping_sme(cpacr, features1)`; unit test from the Arm ARM fields: SME 1 and 2 turn SMEN to 0b11, every other field set leaves CPACR | M01 to M08 caught |
| `ic_ivau` → (), and now `dc_cvau` → () | untestable on any host here (not equivalent): Graviton4's CTR_EL0 has DIC and IDC set, so no maintenance is needed for code to be seen, and x86 has neither instruction | cargo-mutants missed |

The check's I-plants on the new identity (I01 any kept frame resumes, I03 the identity not kept, I04 a dropped mapping's frame accepted): caught. Plant list and runner: scratch `native-restart-run8/scripts/plants8.py`, results `native-restart-run8/evidence/`.

### (3) The mutation bar (MEASURED, cargo-mutants from a target folder on the machine, never in a lock file; whole files)

| File | Commit | Mutants | Caught | Timeout | Unviable | Missed |
|---|---|---|---|---|---|---|
| linux-process direct implementation.rs | 95a4b0451 | 214 | 169 | 16 | 22 | 7 |
| form I execution.rs and run.rs | 95a4b0451 | 148 | 100 | 11 | 37 | 0 |
| kvm direct implementation.rs, first pass | 95a4b0451 | 165 | 113 | 3 | 15 | 34 |
| the same, after the suite's new checks | 2f67637c1 | 165 | 136 | 3 | 15 | 11 |

linux-process's 7: `dc_cvau` → () and `ic_ivau` → () (untestable here: Graviton4's CTR_EL0 has IDC and DIC set; x86 has no such instructions), and the five on the SA_SIGINFO guard the check accepted with its corner (seventh run).

kvm: the first pass over the whole file (this run touched it with `mod tests;`) found 34 survivors the earlier constant plants never looked for: the suite called many methods and asserted only `Ok`. New checks (712e4ae9f, 7166fbf6c, 2f67637c1, c086225c9), each stating what KVM's documentation says:
- vCPU events: no SError pending at reset; one set is read back pending;
- a single step exits with `KVM_EXIT_DEBUG` after one instruction, its store done;
- an unknown vCPU timer attribute and an unknown VM group are `Ok(false)`; the SMCCC filter attribute is `Ok(true)` (Linux 6.4 on); the virtual timer moved to PPI 20 reads back 20; a filter range set twice is `EEXIST`;
- the counter offset 2^62 makes `KVM_REG_ARM_TIMER_CNT` the host's count less it (at least 2^64 - 2^62);
- the second slot kind is at its slot (its dirty log) and its address (a first-kind slot there is `EEXIST`);
- an event file tied to a write of the device's first word with its value is signalled once and the guest goes on to the next store's exit; a coalesced zone of that word does the same, and exits there again once taken away;
- an attribute read as long as the longest value gives the distributor's address;
- two shared interrupts set edge-triggered (GICD_ICFGR2) are pending (GICD_ISPENDR1) after `irq_line` and `irq_line_status` raise them; an event file on gsi 2 makes interrupt 34 pending by the default routes, and on gsi 5 interrupt 36 by a route set to pin 4. (Measured on the way: KVM's user read of ISPENDR gives a level interrupt's latch, not its line, and the level info group gives an edge interrupt's line as 0, so the edge form is the one the GIC architecture fixes.)
- a writable-mask range the VM lacks is `EINVAL` (KV06 plant, the range field deleted: caught).

kvm's 11 left at 2f67637c1 (the range one is caught since by c086225c9, plant KV06):
- the same value, so not a different program: `|` → `^` of `_IOC_READ | _IOC_WRITE` (3) and of `CLOEXEC | ALLOW_SEALING` (1), disjoint bits both;
- open: `has_attribute`'s ENXIO guard made true (no attribute call found that fails otherwise); `set_slot`'s size guard (2: a second-kind slot removed with its memory given keeps a view of that memory, which no call of the trait shows); the second kind's `userspace_addr`, `guest_memfd_offset`, `guest_memfd` (3: a guest must run from such a slot, and a guest_memfd one needs KVM_CAP_GUEST_MEMFD's flags).

kvm-single-step implementation.rs (this run factored `untrapping_sme` out of it), whole file at 95a4b0451, its lib tests with the ignored ones and its conformance test, skipping the known failing `measured_behavior_agrees_with_the_source` and the two long `execute_agrees_with_execute_in_place` and `execution_is_deterministic`: 414 mutants, 242 caught, 19 timeout, 58 unviable, 95 missed (prepare 17, to_page_entry 9, count_resident_pages 9, constants 7, set_up 6, check_guest_holds 6, unmapped_table 5, write_resident_bytes 5, load 5, execute_single_instruction_in_place 5, run 4, and 17 more in 12 functions). No pass over this file had been made before; the earlier runs planted its constants only.
- `untrapping_sme`'s `|` → `^`: caught since (b4277befc, a CPACR that already traps nothing keeps it; plant M09).
- A sample against the two long conformance tests the pass skipped (job nr8-pl3, each alone): KS1 (a run's join refused), KS2 (room taken as none), KS3 (pairing refused) survive them too: each only sends a state down the slower whole load, which gives the same bytes. KS4 (`write_resident_bytes` steps back instead of on) survived them, and is caught by the new `bytes_across_a_page_boundary_are_where_the_state_puts_them` (af6d83504), with KS5 (a step too far).
- The other survivors are open: the next part of this track's mutation bar.

### The bar at the pushed 95a4b0451 (MEASURED, job nr8-bar 20261129-201334, debug, Graviton4, Linux 7.0.0-1018-aws)

- fmt 0, clippy -D warnings 0.
- 65 binaries: 378 passed, 1 failed (kvm-single-step `measured_behavior_agrees_with_the_source`, failing before this run), 16 ignored.
- Form I plus direct, 3 rounds: 131 passed, 0 failed each.
- The later commits change only test files and the kvm suite; their own packages' tests pass at each (jobs nr8-k, nr8-pl2, nr8-pl3: kvm direct 25 conformance tests and its lib test; kvm-single-step's SME and boundary tests).

### Slot table pages

Still waiting on a translator-made slot page (READ, as the seventh run): nothing more is buildable without it.

### Next

- kvm direct: 5 open survivors (above). kvm-single-step: about 90 open survivors of its first whole-file pass.
- `dc_cvau` and `ic_ivau`: a Linux host whose CTR_EL0 has IDC or DIC clear.
- F08's arm is unreachable in form I (above): the check to agree or not.
- Not waiting on anyone: the full hostile suite on form I; the x86 bar.
- The slot table pages: a translator-made slot page.

### Security

| Crate | 4903d2913 | tip |
|---|---|---|
| linux-process (all in direct) | 30 | 30 |
| kvm direct | 21 | 21 |
| hypervisor-framework direct | 94 | 94 |
| volatile-bytes pointer / shared-mapping (his) | 11 / 1 | 11 / 1 |
| in-process, host-process, kvm-single-step | 0 | 0 |

- No unsafe line added. UNSOUND marks: 1 (`entering`), its reason corrected: a resume now goes on only in the mapping it stopped in, by an identity, not an address.
- No new dependency; no Cargo file changed. No lint table, exclusion, help text or skill file changed.

## His main 23314f382 merged, the four weak tests around the resume, the mutation bar (run of 2026-11-30, ninth)

His main 23314f382 is merged (c5884611f). Its volatile bytes implementations conflicted with the branch's older proven ones; they are taken whole from his main, as his new interface (`read_array_at`, `write_array_at`, `VolatileBytesMut`, `SharedVolatileBytes`) needs them. Every file beside a `crates/*/interface.rs` of his main: 90 compared, 0 differ (MEASURED).

The native crates follow his interface (5a4204da6): a write takes a mutable view (`VolatileBytesMut`); `read_to` and `write_from` are gone, so the tests give the view to the sink or source; kvm's `UserMemory` and `DirtyRing` are `VolatileBytesMut`, and `vcpu_dirty_ring` hands the ring out by a mutable borrow of the vCPU; form I's and form P's bytes implement `read_array_at` and `write_array_at` (all of the array, or nothing: form P also says nothing when the host refuses the copy). Hypervisor.framework's crate is changed the same way but NOT built (macOS only, no Mac builds this run).

Not built at his main and not this track's: crates/kernel, runtime, system, the socket and random-source implementations, the unicorn and wasmtime executors, gpu-webgl/webgpu, and his own `volatile-bytes-shared-mapping` tests `guard` and `mapping` (MEASURED, `cargo check --workspace --all-targets --keep-going`, job nr9 20261130-101923). Form P's tests behind `tests-on-other-tracks` wait on them.

### (1) The four weak tests

| Item | Test | Plant (MEASURED, job nr9-pl 20261130-105259, release, each alone) |
|---|---|---|
| C02 two live mappings in turn, then a resume of the first | `refuses_a_resume_of_a_mapping_after_another_one_ran`: A stops (signal from another thread), B exits, Resume A is `Refused` with the frame unchanged, Resume B goes on to the undefined instruction after its exit | caught |
| C01 a resume after a refused start | `a_resume_after_a_refused_start_goes_on_from_the_last_run_that_ran`: the resume goes on from the exit, x0 the exit's, not the refused frame's | caught |
| C05 a SIGTRAP past the resume place | `a_breakpoint_past_the_resume_s_place_ends_the_run`: a sent SIGTRAP and a `brk` at four places past the resume end the run | caught |
| G1 the call site's entry | `a_stop_before_the_resume_of_a_float_status_read_leaves_it_to_go_on`: the piece `mrs x0, fpsr`; the start ends at the FloatBefore call, the resume at the FloatAfter call, with or without a stop before it | caught |

The check's NONBLOCKING items: F08's arm is now `unreachable!` with its reason (form I's `Run::new` tracks the float status and nothing stops tracking); `ran_alone` loses its pc term (the count is exact); G3 and a second plant on it caught.

### (2) The mutation bar

cargo-mutants 27.1.0 on the machine, from a target folder, never in a lock file (MEASURED):

| File | Commit | Mutants | Missed | Timeout | Unviable | Caught |
|---|---|---|---|---|---|---|
| kvm direct implementation.rs (whole) | f423084a6 | 166 | 4 | 2 | 15 | 145 |
| form I execution.rs and memory.rs (whole) | f423084a6 | 254 | 0 | 14 | 64 | 176 |
| kvm-single-step implementation.rs (whole, ignored KVM tests included) | 1274df55b | 414 | 63 | 20 | 58 | 273 |
| kvm-single-step implementation.rs (whole, again) | dac7ebeda | 414 | 52 | 20 | 58 | 284 |
| host-process execution.rs (this run's diff of it) | 9b30f341e | 12 | 0 | 0 | 0 | 12 |

- kvm direct: the six open survivors of the eighth run are caught by tests that state the right value: `has_attribute` by `only_enxio_says_an_attribute_is_absent` (a constructed `kvm_ioctls::Error` for ENXIO, EINVAL, EFAULT); `set_slot`'s guard (two) by `a_slot_holds_its_memory_until_it_is_taken_away` (the mapping's `Arc` count: one hold while the slot has pages, none once a call of either kind takes it away); the second slot kind's `userspace_addr` by a guest run from such a slot (`gives_memory_as_a_slot_of_the_second_kind`); `guest_memfd` and `guest_memfd_offset` by `binds_each_range_of_a_guest_memfd_to_one_slot` (a second slot binding the same range is refused with EINVAL, `kvm_gmem_bind`'s error; MEASURED on this host: a VM without private memory binds only a guest_memfd made with `GUEST_MEMFD_FLAG_MMAP`). Plants KN1 to KN6 caught. The 4 left are `|` to `^` on disjoint bits (`_IOC_READ | _IOC_WRITE` three times, two memfd flags): the same value, equivalent. The 2 timeouts count as caught.
- kvm-single-step: 95 open at the eighth run, 63 at 1274df55b, 52 at dac7ebeda. Since dac7ebeda, new tests catch 12 more by plant, each alone (MEASURED, job nr9-pl): KV1 to KV5 (a chip without SVE refuses a predicate or a first fault register), KW1 (a state after a whole load starts the resident pages anew), KW2 to KW5 (writable runs and when they keep their first frame), KA1 (where the arena starts), KA2 (where the resident frames start, now one named constant, so the dead copy in `with_loading` is gone). Before dac7ebeda, KR1 to KR7 (the pairing guard of an incremental load) and KC1 to KC3 (the checked load's check) were caught the same way. Of the rest, 17 are equivalent: 16 `|` to `^` on disjoint descriptor, register or flag bits, and `<` to `<=` where the extra run copies no byte. About 18 stay open, each a choice of path that gives the same guest bytes or a set-up bit this chip makes moot: the room check of an incremental load (512), entering a CPU already parked (765, 782), the set-up's ASID count, SVE and E0PD reads (383, 388, 407), the order of a batch's slots (489, 491, 819), the page mask of the check (685), the checked mode's switch (966), merging runs and windows (1143, 1285) and giving room back (1156).
- linux-process direct: `dc_cvau` and `ic_ivau` still survive; only a Linux host whose CTR_EL0 has IDC or DIC clear can tell them, and Graviton4 has both set.
- host-process execution.rs: its whole-file pass is not run: the unmutated baseline of the package's tests takes 1,164 s and fails on the known `moved.rs:311` (MEASURED, job nr9-muth 20261130-130145), so 231 mutants would take about 37 hours with two at a time (INFERRED). The pass ran over this run's diff of the file, with that one test skipped: 12 mutants, 12 caught (job nr9-muth 20261130-132326).
- Not mutated: the conformance suites and test files (test code); Hypervisor.framework's direct crate (macOS only).

### The bar at the pushed d2e8b9d76 (MEASURED, job nr9-bar 20261130-121459, debug, Graviton4, Linux 7.0.0-1018-aws)

- fmt 0, clippy -D warnings 0 (the native packages, executor conformance and kvm conformance; his volatile bytes crates left out: their `guard` and `mapping` tests do not build at his main).
- 62 binaries: 342 passed, 2 failed (kvm-single-step `measured_behavior_agrees_with_the_source`, and host-process `moved.rs:311`, both failing before this run, as the check saw), 18 ignored.
- Form I plus linux-process direct, 3 rounds: 137 passed, 0 failed each.
- The later commits change only kvm-single-step (tests and two constants); its unit tests with the KVM ones pass (jobs nr9 20261130-122621 and after).

### Slot table pages

Still waiting on a translator-made slot page (READ).

### Next

- kvm-single-step: the open path-choice survivors above.
- `dc_cvau` and `ic_ivau`: a host with IDC or DIC clear.
- host-process execution.rs whole-file pass: about 37 hours on the shared machine.
- Hypervisor.framework's crate: build and test on the Mac at his word.
- Not waiting on anyone: the full hostile suite on form I.
- His `volatile-bytes-shared-mapping` tests `guard` and `mapping` do not build at 23314f382.

### Security

| Crate | 1ca479404 | tip |
|---|---|---|
| linux-process (all in direct) | 30 | 30 |
| kvm direct | 21 | 21 |
| hypervisor-framework direct | 94 | 94 |
| volatile-bytes pointer / shared-mapping (his) | 11 / 1 | 7 / 1 (his main) |
| in-process, host-process, kvm-single-step | 0 | 0 |

- No unsafe line added by this track. UNSOUND marks: 1 (`entering`), unchanged and true; now also tested against two live mappings in turn (C02) and a refused start (C01).
- No new dependency. Cargo files: byte-sink and byte-source dropped from kvm direct and Hypervisor.framework direct, moved to the tests of form I and form P. No lint table, exclusion, help text or skill file changed.

## His main c92aa9f65 merged, the check's two plants, the mutation bar file by file (run of 2026-12-01, tenth)

His main c92aa9f65 is merged with a normal merge (8f0835434). Every file beside a `crates/*/interface.rs` of his main: 104 compared, 0 differ (MEASURED). Under his 2026-12-01 direction the old kernel, runtime, system and the executors under crates/executor get no work from this track: form P (host-process) and form I (in-process) are left as they are.

### (1) The check's blocking items

- **N12** (`has_attribute` taking a third error number as absent): `only_enxio_says_an_attribute_is_absent` now checks every error number from 1 to 4095 (Linux's `MAX_ERRNO`) but ENXIO as the call's error (708abc191). Plant N12 caught (MEASURED, job nr10-pl 20261201-152847 and again 20261201-171742).
- **Sibling of N12**: the run loop's EINTR rule in kvm-single-step's `machine.rs` is now `goes_on`, tested the same way over every error number (`only_a_signal_s_error_lets_a_run_go_on`). Plants R1 (EAGAIN as well) and R2 caught; R3 a timeout (caught).
- **N04** (form P's `read_array_at`): not done. It is in crates/executor/implementation/host-process, which he will remove.
- **The mutation bar**: below.

### (2) kvm-single-step: what the survivors showed, and what changed

- **The batch was reached by nothing**: every state ran as a batch of one slot, so the slot link, the ASID count and ASIDs, and the handler's walk to the next slot never ran. They are removed (213605981): one slot a state, ASID 0, the handler rings the doorbell once its slot ends. The slot's `next` becomes an unused alignment field, and a slot is built zeroed (`to_slot`), so it starts as one that has not run.
- **The incremental entry** now writes TPIDR_EL1 on every entry after a parked run (18bf4f2ef). Before, it wrote nothing when the slot was the parked one: an incremental load uses the resident slot, but a state past the resident pages uses the arena's slot, so the slot does change. Choosing between "no write" and "TPIDR only" was unobservable; one register write a state is the general form. Chosen without asking: it is an implementation choice, and the path is not the default.
- **New tests, each stating the right value** (all in tests.rs): SVE runs at EL0 at the 128-bit length (`RDVL` gives 16) where the host has SVE; predicates go in and come back (`PFALSE P3.B` clears P3, the rest keep 0x5555); a run leaves the boot map, handler and unmapped tables as set up; a state that fits only empty resident pages starts them anew; a checked load panics when a value's page lacks a frame; an incremental entry leaves the program counter where it parked (a changed one sends the run to an instruction abort at EL1) and a plain entry writes it; the host holds one 64 KiB window of each side of a large writable run; `find_latest` joins pieces only where they meet; a change at a window's end joins only a change that starts where it ends; the resolving keeps room for 1024 entries; a doorbell before the slot ends is `SlotNotRun`; the boot map's three entries; each modeled syndrome against the Arm ARM's ESR layout (16 literal syndromes, both directions); the doorbell's SMCCC function number (0x0300_0000).
- **Bits that meet nowhere** are now joined with `union`, a field's `modify`, or `+` with a comment that the fields lie apart, so `|` to `^` mutants no longer arise; `compose_bytes` bounds its runs with `(..end).contains`. The checked load's messages print counts only: a mutant once printed 62 GB of table entries into one cargo-mutants log on the shared disk (job nr10-mut 20261201-152942, stopped, the log deleted); the mutation runner now also cuts any log past 1 GiB.

### (3) linux-process

- `dc_cvau` and `ic_ivau` on an unmapped address do not fault on Graviton4 (MEASURED: a child doing each exits 0, job nr10 20261201-154122), so not even a fault tells them from nothing here. The test was dropped again (fcefd090d). They wait on a host whose CTR_EL0 has IDC or DIC clear.
- The whole-file pass found 5 more at `on_signal_elsewhere`'s SA_SIGINFO guard. A new test runs an earlier handler of three arguments (preloaded.c, SIGILL) that checks it is given the signal, SI_TKILL, this process and a context (31f126385). Plants (job nr10-lp 20261201-174308): G1 (guard false) caught; C1 to C5 (each condition of the check) caught. G2 to G5 survive: calling a handler of one argument with three, or the reverse, leaves x1 and x2 as the kernel set them, so on AArch64 no test sees the difference; the two-way branch is what Rust's soundness needs. C6 (installed without SA_SIGINFO) survives for the same reason, and C7 (the check removed) survives because nothing gives a wrong value.

### (4) The mutation bar (MEASURED, cargo-mutants 27.1.0 installed into a target folder on the machine, never in a lock file; whole files; KVM tests included)

| File | Commit | Mutants | Missed | Timeout | Unviable | Caught |
|---|---|---|---|---|---|---|
| kvm direct implementation.rs | e567d708e | 160 | 0 | 2 | 15 | 143 |
| kvm-single-step implementation.rs | 35804f387 | 375 | 0 | 17 | 59 | 299 |
| kvm-single-step boot.rs, slot.rs, syndrome.rs, guest_layout.rs (with machine.rs) | 68b328b4f | 250 | 4, all machine.rs | 26 | 90 | 130 |
| kvm-single-step machine.rs | 2b4301a1b | 52 | 3 | 2 | 4 | 43 |
| linux-process direct implementation.rs | 35804f387 | 214 | 6 | 16 | 22 | 170 |

- kvm direct's 4 `|` survivors of run 9 are gone: the read-and-write direction is one constant summed from `_IOC_READ` and `_IOC_WRITE`, and the memory file's flags are a `union`.
- machine.rs's 3: `op1 << shift` to `-` or `>>` (op1 is 0 in every register the machine names) and `op2 << 0` to `>>` (a shift of 0): the same number, equivalent. The fourth at 68b328b4f (`word`'s `|`) is gone with `from_le_bytes`.
- guest_layout.rs's doorbell `<<` survivor at e567d708e is caught by the new doorbell test.
- linux-process's 6: `dc_cvau`, `ic_ivau`, and the 4 guard mutants above.
- Commits after a file's pass change only tests, or other files.

### (5) Plants (MEASURED, each applied alone, release, KVM tests included; lists and logs in the run's scratch folder)

- Job nr10-pl 20261201-171742 at e567d708e: N12, the run-9 survivors still in the code (M390 SVE, M409 handler stack, M514a to c room check, M687a and b check mask, M821 window, M968 checked switch, M1145a and b merging, M1158 giving room back, M1287 joining windows), the entry E1 to E8, the handler's changed tail H1 (H2 a timeout), the build script's slot offsets B1 to B3, the slot's SVE flag Z1, R1 R2 (R3 a timeout), the boot map BT1, BT2, BT4 (BT3 and BT5 timeouts), kvm K1 and K2: all caught. Z2 (a slot starting as ended) survived there; job nr10-pl 20261201-174114 at 84ca7e96f catches it with the doorbell test, and catches E1, E2 and H1 again.
- Job nr10-lp 20261201-174308 at the linux-process commit: as in (3).

### The bar at the pushed 2b4301a1b (MEASURED, job nr10-bar 20261201-184918, debug, Graviton4, Linux 7.0.0-1018-aws)

- fmt 0, clippy -D warnings 0 over the native packages, kvm conformance and the executor conformance.
- 62 binaries: 352 passed, 1 failed (kvm-single-step `measured_behavior_agrees_with_the_source`, failing before this run), 29 ignored.
- The ignored KVM tests of kvm direct and kvm-single-step: 23 passed, 0 failed.
- Form I plus linux-process direct, 3 rounds: 138 passed, 0 failed each.
- At fcefd090d (job nr10-bar 20261201-154316) form P's `a_program_runs_to_its_system_calls...` failed once on "progress counted" and `moved.rs:311` once; no file under crates/executor changed in this run.

### Next

- `dc_cvau` and `ic_ivau`: a host with IDC or DIC clear.
- linux-process's SA_SIGINFO guard: no test on AArch64 can tell its two calls apart; it stays for soundness.
- Hypervisor.framework's crate: a Mac build at his word.
- Not this track's any more: form P and form I (the old executors), N04, the hostile suite on form I, slot table pages.

## The check's three weak tests, every reset field planted, the arena's next page local to a load (run of 2026-12-01, eleventh)

His main is still c92aa9f65 and is in the branch. Every file beside a `crates/*/interface.rs` of his main: 90 compared, 0 differ (MEASURED). Nothing of the old kernel, runtime, system or crates/executor changed.

### (1) The check's blocking items, each with a test that states the right value

- **A04** (the arena's start not reset): a state that fills the arena now runs twice on one machine in every loading mode, then a store where it mapped writable pages faults at level 3 and only the new state's DATA page is writable (`each_state_starts_the_arena_anew_and_reaches_nothing_an_earlier_one_mapped`). Then the code changed so the bug cannot come back: the arena's next page is a local of each full load, starting at the arena's start, and the room check counts from it (22ea4b0f4, 0b0f3c2ae). The loaded slot's struct went with it: its slot was always the arena's first page or the resident slot, and its writable range always all of them.
- **D04** (SCTLR_EL1.SA0): `el0_has_the_controls_linux_gives_a_program` loads through SP at DATA + 8 (SP alignment fault, PC kept) and at DATA (runs, X0 = 0), as Linux's INIT_SCTLR_EL1_MMU_ON gives. The same test covers the chain's other EL0 bits: DCZID_EL0.DZP reads 0 and `dc zva` zeroes the block DCZID_EL0.BS names (DZE), CTR_EL0 reads (UCT), SCXTNUM_EL0 gives SIGILL's exception. UCT moved from `set_up` into the boot chain, so every SCTLR bit is in one place, and the stale comment that said CTR_EL0 traps is fixed.
- **F02** (the user memory file without CLOEXEC): the file is made by `create_memory_file`, and `the_memory_file_is_closed_on_exec_and_sealed_against_shrinking_only` reads F_GETFD (FD_CLOEXEC), F_GET_SEALS (F_SEAL_SHRINK only) and its size.

### (2) The siblings: one plant per field `start_state` and its siblings reset or set

- New tests: a machine is made anew only after a failure, and the new one loads and enters as the old (`a_machine_is_made_anew_only_after_a_failure_and_loads_and_enters_as_before`: a byte the machine's memory held stays through its first states and is gone after a failure); a state after one with more changes than are paired reads none of its values; a state after a load that panicked starts the resident pages anew (an unmapped DATA faults at level 3); a machine keeps room for at most 1024 entries a buffer after a state that grew one past 2048; KVM's number of a system register holds each field in its place (from the KVM API's bit pattern, with CTR_EL0, every field full, and each field another value).
- `parked = false` before a run is gone: every way out of a run leaves the machine to be renewed, which starts `parked` false (the check's A03).
- The empty resident pages have one constructor, `Resident::empty`, which the machine's start and the reset share.

### (3) Plants (MEASURED, job nr11 20261202-003527-3824305 at 0b0f3c2ae, each alone, release, KVM tests in; survivors again with the two slow tests)

- 47 plants: 36 caught, 1 a timeout (S-M, the MMU off: caught), 10 survived. Controls with no plant passed in each worker.
- Caught, the check's three: A04 (the load's first page one later), A04b (the room check `>=`), D04 (SA0), F02 (no CLOEXEC).
- Caught, the reset and set fields: W1 (writable runs kept), R1 (resident top table not filled), R2 (resident pages not emptied), E1 (empty resident pages known), E2 (their first frame one later), R5 (entry path not kept on renewal), R5b (loading not kept), R6 (no renewal), R7, R8, R10 (the renew flag's three stores), A02 (`parked` after a run), R11, R11b (a full load in an incremental mode leaves memory unknown), R12 (unknown while loading), R13 (unknown after too many changes), R14, R15 (the window buffers kept), R16 (room not released), I2, I3, I6 (the machine's first `parked`, renew flag and entry path).
- Caught, the boot chain and the memory files: S-UCI, S-UCT, S-DZE, S-M (timeout); F03 (no ALLOW_SEALING), F04 (another seal), F05 (another size), L1 and L2 (linux-process's two memory files without CLOEXEC, caught by its conformance suite); T1 and T2 (op1 of a system register's number).
- Survived, also with `execute_agrees_with_execute_in_place` and `execution_is_deterministic` put back (MODE slow):
  - T3, `op2 << 0` to `>>`: a shift of 0, the same number (READ).
  - S-C and S-I (caches): Graviton4's KVM forces stage 2 write-back (FEAT_S2FWB), so EL0 and EL1 see the same memory either way (INFERRED).
  - S-SA (EL1's stack alignment): the handler's stack pointer is always aligned (READ, handler.S).
  - S-SPAN: PAN set on entry changes only EL1 accesses to EL0's pages, and the handler reaches the slot through its own linear map (READ).
  - S-EIS and S-EOS (exception entry and return synchronize), S-NTLSMD and S-LSMAOE (AArch32 load and store multiple): no single step shows them; each is RES1 where its feature is absent, so the bit stays (INFERRED).
  - S-TSCXT: KVM traps SCXTNUM_EL0 itself on this host, so EL0 still gets SIGILL's exception without the bit (MEASURED: the test, which takes only those two, passes with the plant).
- Round 1 at 607725230 (job nr11 20261201-234247-3688635) found the survivors that (2) answers: I3, R5, R13, R16 and R12 by the new tests; I4 and I5, first values no state read, by the local next page and `Resident::empty`.

### (4) The mutation bar (MEASURED, cargo-mutants 27.1.0 in a target folder on the machine, never in a lock file; whole files)

| File | Commit | Job | Mutants | Missed | Timeout | Unviable | Caught |
|---|---|---|---|---|---|---|---|
| kvm direct implementation.rs | 0b0f3c2ae | nr11 20261202-003527-3824305 | 161 | 0 | 2 | 16 | 143 |
| kvm-single-step boot.rs and machine.rs | 0b0f3c2ae | nr11 20261202-023656-1390740 | 122 | 1 | 19 | 47 | 55 |
| kvm-single-step implementation.rs | 0b0f3c2ae | nr11 20261202-023656-1390740 | 377 | 0 | 18 | 57 | 302 |

- The one missed is T3 above, `op2 << 0` to `>>` in `to_system_id`: equivalent. The two `op1` mutants of the tenth run are caught by the new number test.
- The kvm-single-step passes ran with a 120 s test limit (the baseline test takes 24 s): a mutant that hangs the guest would otherwise take 300 s.
- linux-process's implementation.rs did not change in this run.

### The bar (MEASURED, job nr11 20261202-041426-143183 at dc0446a35, debug, Graviton4, Linux 7.0.0-1018-aws)

- fmt 0, clippy -D warnings 0 over the native packages, kvm conformance and the executor conformance.
- 62 binaries: 354 passed, 1 failed (kvm-single-step `measured_behavior_agrees_with_the_source`, failing before this run), 35 ignored. `execute_agrees_with_execute_in_place` and `execution_is_deterministic` passed.
- The ignored KVM tests: 29 passed, 0 failed (the 6 new ones among them).
- Form I plus linux-process direct, 3 rounds: 138 passed, 0 failed each.
- The same job ran the 47 plants again at dc0446a35: the same 10 survive, every other is caught or a timeout. The commits after round 3's mutants (0b0f3c2ae) change doc summaries and test constant names only.
- At the final tip d9bd94e7c (three doc lines after dc0446a35; MEASURED, job nr11 20261202-051656-1969720, release): fmt 0, clippy 0, kvm-single-step and kvm direct with the ignored tests and the two slow ones: 44 + 3 + 4 + 26 + 16 passed, 0 failed.
- The linter (reviewable-rust da55b9d7, built on the machine, no model key), same job: on this run's added lines no finding is left on a line this run wrote; the 7 left in its hunks are older (two `0` first values, a `0` buffer, two register numbers without a link, one summary in tests.rs, kvm's `SLOT`).

### Next

- The SCTLR bits that no test on Graviton4 under KVM can see (above), with `dc_cvau` and `ic_ivau`: a host without stage 2 forced write-back, with FEAT_LSMAOC, or whose CTR_EL0 has IDC or DIC clear.
- linux-process's SA_SIGINFO guard: as in the tenth run.
- Hypervisor.framework's crate: a Mac build at his word.
- Not this track's any more: form P and form I, N04, the hostile suite on form I, slot table pages.

## The check's X35: every boot register stated whole, each EL0 bit run (run of 2026-12-02, twelfth)

His main is still c92aa9f65 and is in the branch (MEASURED: `merge-base --is-ancestor` 0). No interface file changed. Nothing of the old kernel, runtime, system or crates/executor changed.

### (1) The class: bits that must stay clear

- The check's X35 (EnRCTX added to the boot SCTLR_EL1) survived because every plant only removed set bits. The boot SCTLR_EL1 is now Linux's INIT_SCTLR_EL1_MMU_ON of a little-endian kernel, every bit (read from the machine's own Linux 7.0 headers, `arch/arm64/include/asm/sysreg.h` and the generated `sysreg-defs.h`): SED, nTWE, IESB, ITFSB and EPAN joined the chain; each is RES0 or has no EL0 effect where its feature is absent.
- `each_boot_register_holds_the_value_its_reference_gives_bit_by_bit` states SCTLR_EL1, TCR_EL1, MAIR_EL1, CPACR_EL1, TTBR1_EL1 and the entry PSTATE whole, as literals cited bit by bit from Linux and the Arm manual, for three physical address sizes.
- `the_cpu_holds_each_system_register_its_set_up_writes` reads back from the virtual CPU, before any run, every register the set-up writes: the six above with the chip's IPS, E0PD1, ZEN and SMEN as its ID registers say, VBAR_EL1, SP_EL1, MDSCR_EL1 and ZCR_EL1.
- `el0_runs_or_traps_each_instruction_linux_s_sctlr_el1_governs` runs at EL0, in every loading, within a stated 30 s: `wfi` (traps), `wfe` (runs), `msr daifset` (traps, MSR-immediate syndrome), CFP and DVP RCTX (trap), `dc civac` (runs), an unaligned load (runs, little-endian bytes), PACIA, PACIB, PACDA, PACDB (pointer unchanged), a load-acquire across 16 bytes (alignment fault), an implementation-defined register read (undefined). `el0_has_the_controls_linux_gives_a_program` keeps SA0, DZE, UCT and TSCXT.
- The boot.rs comment that said `wfe` traps is fixed (the check's X32).

### (2) Found on the way: CPP RCTX loses the single step on Graviton4 under KVM (MEASURED)

- A state with CPP RCTX, X0 at CODE, `mov x0, #5` after it and `brk` after that gives no exception, PC CODE + 8, X0 = 5: two instructions ran in one step (probe job nr12 20261202-080428-353116). NOP gives PC CODE + 4; CFP traps at CODE.
- Natively on the same host, under Linux, CPP at EL0 runs and CFP and DVP give SIGILL (MEASURED, a C probe; evidence/host-rctx-probe.txt).
- So CPP is left out of the test. The source reports the state after two instructions for a CPP state on this host. No general check can see a lost step without decoding the instruction; this waits on a choice of where such a check lives.

### (3) Plants (MEASURED, each alone, release; lists and logs in the run's scratch folder)

- Job nr12 20261202-082359-1473096 at 6669eef95.
- 960 bit plants, one per bit of each value: the six `to_boot_registers` gives (384) and the nine the set-up writes (576, SveControl included). 960 caught.
- The check's X35: CAUGHT by the whole-value test, the read-back and the EL0 test.
- EL0 bits, with both whole-value tests left out so only tests that run instructions can catch: added A, UMA, EnRCTX, EnIA, EnIB, EnDA, EnDB, nAA; removed SA0, DZE, UCT, UCI: all CAUGHT by an EL0 test.
- nTWI and WXN added, against the deadline test alone: each fails at "no outcome within 30 s", test time 30.00 s (32 s with the build). Against the whole suite they and M removed run to the 1200 s limit, since every other KVM test waits too.
- Survive the EL0 tests, caught by the whole-value tests: nTWE removed (an exception return sets the event register, so `wfe` never waits), TIDCP added (FEAT_TIDCP1 makes the read undefined, as without it), TSCXT removed (KVM traps SCXTNUM_EL0 itself on this host).
- E0E added (job nr12 20261202-090109-2545665 at 93fe0dc70, the plant's first form did not compile): CAUGHT with the whole-value tests left out.

### (4) The mutation bar (MEASURED, cargo-mutants 27.1.0 in a target folder on the machine, never in a lock file)

- boot.rs, the one hand-written source file this run changed (tests.rs is the tests), job nr12 20261202-090109-2545665 at 93fe0dc70, 120 s test limit: "68 mutants tested in 19m: 8 caught, 43 unviable, 17 timeouts", 0 missed. The timeouts are boot map and register mutants that leave the guest waiting.

### The bar (MEASURED, job nr12 20261202-090109-2545665 at 93fe0dc70, release, Graviton4, Linux 7.0.0-1018-aws)

- fmt 0, clippy -D warnings 0 over kvm-single-step, kvm and kvm direct.
- Their tests with the ignored and the two slow ones: 9 binaries, 96 passed, 0 failed. The three new tests, `el0_has_the_controls_linux_gives_a_program`, `execute_agrees_with_execute_in_place` and `execution_is_deterministic` each ok.
- kvm-single-step's library tests with the ignored ones, 3 rounds: 47 passed, 0 failed each.
- The linter (reviewable-rust da55b9d7, no model key): no finding on a line this run added.

### Next

- CPP RCTX's lost step (above): the source needs a way to see that a step ran more than one instruction.
- The SCTLR bits no test on Graviton4 under KVM can see by running (C, I, SA, SPAN, EIS, EOS, nTLSMD, LSMAOE, SED, IESB, ITFSB, EPAN, nTWE, TSCXT, TIDCP) are now pinned by the whole-value tests; their EL0 effect waits on a host where each has one.
- linux-process's SA_SIGINFO guard and Hypervisor.framework's crate: as in the eleventh run.

## A step that moves exactly one instruction, whatever the instruction (run of 2026-12-02, thirteenth)

His main is still c92aa9f65 and is in the branch (MEASURED: `merge-base --is-ancestor` 0). No interface file changed: 90 files beside the 34 `crates/X/interface.rs`, 104 counting the 35 interface folders at any depth, 0 differ from his main (MEASURED; the twelfth run's "104" was the second count). Nothing of the old kernel, runtime, system or crates/executor changed.

### (1) Why CPP RCTX ran two instructions in one step (MEASURED, Graviton4, Linux 7.0.0-1018-aws, the only kernel at hand)

- It is the chip, not KVM. On the host, with no virtual machine, ptrace's single step over CPP RCTX ends with PC + 8 and X0 = 5: the `mov` after it ran too. Every other word stepped the same way ends at PC + 4, a branch at its target, a trapped one at itself: NOP, SB, ISB, DSB, DMB, CLREX, YIELD, CSDB, BTI, WFE, SEV, SEVL, DGH, XPACLRI, HINT #0x7F, SSBB, PSSBB, DC CVAU, DC CVAC, DC CIVAC, IC IVAU, PRFM, MRS of CTR_EL0, CNTVCT_EL0, DCZID_EL0, and of MIDR_EL1 and ID_AA64ISAR1_EL1, which Linux emulates, and MSR NZCV. CFP, DVP, COSP and SYS #3, C7, C3, #0 to #3 give SIGILL.
- CPP does not reach the kernel. Over 4096 copies the instruction counter counts 0 user instructions for them (a NOP counts 1 each) and 17 to 98 kernel instructions a copy, against about 410 for the emulated MRS MIDR_EL1; each takes about 1.5 microseconds. So the chip runs CPP without retiring it: neither the step nor the counter sees it. Linux's SCTLR_EL2.EnRCTX is clear, so by the Arm manual it should trap; it does not (INFERRED: a property of Neoverse V2).
- Under KVM, the same with SCTLR_EL1.EnRCTX clear and set: CPP gives no exception, PC CODE + 8, X0 = 5. CFP and DVP trap with it clear and run, stepped correctly, with it set. COSP and SYS #3, C7, C3, #3 are undefined.
- A hardware breakpoint at CODE + 4 stops CPP's run-on before the `mov` (syndrome 0xC2000022, EC 0x30, PC CODE + 4, X0 = 0). Over a NOP the step is taken first, at CODE + 4.

### (2) The fix, in the general form (a93f91f85, then d462b78aa and 457022278)

- Every state runs twice. The first finds where the instruction leads, with nothing after it the CPU can fetch: every page EL0 may fetch from but the instruction's own becomes not fetchable, and the instruction's own page holds zeros (UDF #0) but for the instruction's four bytes; data access is kept. A step, an undefined word, or a faulting fetch at another address gives that address; an exception at the instruction itself, or one taken after it (SVC), gives none.
- The second runs the state as given, with breakpoint 0 (DBGBVR0_EL1, DBGBCR0_EL1: EL0 only, all four bytes, an address match; MDSCR_EL1.MDE now set) at that address, unless it is the instruction's own or off a word. It must end there, after the step or at the breakpoint or a faulting fetch, and then reports no exception; or with the same exception as the first. Anything else is `Refusal::NotOneInstruction`. The processor and the hook are written only after both runs.
- No decoding: nothing in the source knows which instructions branch. Its cost: two runs a state, and an incremental load pairs the first run's changes with the guest's and then the second's, so a state pairs only while it and the one before have at most 64 changes together counted twice (INFERRED: about twice the time a state; optimizing is later).
- Siblings: the recorder (`behavior-source/implementation/recording`) runs states through this source, so it gets the check. The old monitor's `single_step.rs` and HVF step are to be removed: not touched. The kvm crate's conformance test steps one store through KVM's own debug step and checks only the API.

### (3) Tests (each states the right value; MEASURED at a93f91f85 and d462b78aa)

- `a_step_moves_exactly_one_instruction_whatever_the_instruction` (KVM, every loading and both entry paths): CPP, CPP then BL to itself, CPP twice, CPP at a page's last word: no exception, PC the next word, X0 and X30 0 (or CPP trapped at itself, as the Arm manual has it); NOP, also starting where the last state's breakpoint was; B to its target; LDR literal reads the state's bytes after it; SVC after itself; BRK at itself; BL to itself, BR past the addressable addresses, into the handler's half and off a word: no exception at the target. Before the fix it fails (plant F00 below, the old one-run path: CAUGHT).
- `the_next_address_is_where_the_cpu_went_on_to_unless_the_instruction_took_its_own_exception`, `a_run_is_one_instruction_only_where_it_ends_as_the_run_that_found_its_next_address_says`, `the_run_that_finds_the_next_address_can_fetch_nothing_after_the_instruction`: each rule with literal processors and changes, no KVM.
- `an_incremental_load_reuses_the_resident_pages_only_while_it_pairs_the_changes`: its last state now has 31 changes, not 33, for the two loads.
- `the_cpu_holds_each_system_register_its_set_up_writes`: MDSCR_EL1 is 0x8001 (SS and MDE).

### (4) The check's non-blocking items

1. Hanging plants: every KVM test now runs within `within_deadline` (60 s; the slowest took 1.46 s). The check's C03 (nTWI added) against the whole library: CAUGHT in 34 s with "Full wfi: no outcome within 30 s". C26 (VBAR moved): CAUGHT in 603 s with every failing test named, under the 900 s limit (31 KVM tests at 60 s each on 3 test threads).
2. Bits with no EL0 effect here (SED, EPAN, TIDCP, TSCXT and the rest): pinned by the whole-value tests only; waits on a host where each shows.
3. SME: waits on a chip with SME.
4. CPP: fixed above.
5. X34: settled by the check.
6. The interface count: stated at the top of this section.
7. The `conformance/suite.rs` folders (18 crates; his main has `conformance.rs`): older than this track's last runs and not his interface files; left as they are (READ).
8. Mutants and the linter: rerun this run, below.

### (5) Plants (MEASURED, each alone, release, the library with the ignored tests)

- Job nr13p 20261202-164222-1804275 at d462b78aa: 46 plants, 44 CAUGHT, the control passes, 1 survives: F03, BAS 0b0000. The Arm manual permits only 0b1111 for an A64 breakpoint, and Neoverse V2 matches the word with either, so no test here can tell them apart; the value stays as the manual gives it. (At a93f91f85, job nr13p 20261202-154654-3150222, the 44 then planted gave the same.)
- Caught: F00 the old one-run path; F01 control written off; F01b E clear; F02 PMC EL1; F04 BT linked; F05 MDE off (also with the read-back test left out); F06 each of the five encoding fields of DBGBVR0_EL1 and of DBGBCR0_EL1; F07 the two swapped; F08 a breakpoint on the instruction itself; F09 one off a word; F10 none; F11 no clearing before the first run; F12 the second run given the first's memory; F13 the first run reported; F14 the first run given the state's memory; F15 and F16 each guard of `to_next`; F17 to F20 each guard of `to_one_instruction`; F21 to F30 each part of `to_fetch_bounded` (no parts, either part alone, parts left fetchable, parts made writable, a fill of 0x1F bytes, no fill, a fill without the instruction, the own page's test inverted, the fetch guard dropped); F31 the cleared control left on; S01 and S02 above.

### (6) The mutation bar (MEASURED, cargo-mutants 27.1.0 in a target folder on the machine, never in a lock file)

- implementation.rs and machine.rs whole, the two hand-written source files this run changes (tests.rs is the tests), job nr13 20261202-170025-2995795 at 457022278: "502 mutants tested in 38m: 1 missed, 406 caught, 95 unviable", 0 timeouts.
- The one missed is BAS again (`0b1111 << 5` made `>> 5`, so 0), as plant F03.
- The first pass at a93f91f85 (job nr13m 20261202-160546-288657: 505 tested, 5 missed, 389 caught, 93 unviable, 18 timeouts) also missed two `|` made `^` and a `-` made `+` in the breakpoint constants, all with the same value, and `op2 << 0` made `>> 0` in `to_system_id`. The constants are now sums of fields and the cleared control is 0; op2 goes in unshifted, with a compile-time check that its shift is 0.

### The bar (MEASURED, job nr13 20261202-170025-2995795 at 457022278, release, Graviton4)

- fmt 0, clippy -D warnings 0 over kvm-single-step, kvm and kvm direct.
- Their tests with the ignored ones: 9 binaries, 100 passed, 0 failed; `execute_agrees_with_execute_in_place`, `execution_is_deterministic` and the four new tests ok.
- kvm-single-step's library tests with the ignored ones: 51 passed, 0 failed (3 more rounds at a93f91f85 and at d462b78aa: 51 passed each).
- The linter (reviewable-rust da55b9d7, no model key): 0 findings on the 837 lines this run adds since de0340ed1.

### Next

- BAS: a chip that does not match an A64 breakpoint whose BAS is not 0b1111 would show F03; none at hand.
- The SCTLR bits no test here can see by running, SME, linux-process's SA_SIGINFO guard and Hypervisor.framework's crate: as in the twelfth run.
- The cost of the second run a state (about twice the time, INFERRED): a later optimizing phase.

## The changes of the run that counts (run of 2026-12-02, fourteenth)

His main moved twice during this run: 27a4e47dc (the volatile bytes subtrait, the byte sink and source errors), merged as 4fc31050a, and 2cdee58f9 (the capability table's constructor and errors), merged as 05b2b9bb6. Neither touches this track. 90 files beside the 34 `crates/X/interface.rs` of his main, 0 differ (MEASURED).

### (1) The check's blocking item: the hook could get the first run's changes

- The first run's own page holds zeros but for the instruction, so an instruction that reads or writes its own page changes other bytes there than the run that counts. No test stated those bytes, so the check's plant K08 (`Ok(discarded)`) survived.
- New KVM test `an_instruction_that_reads_or_writes_its_own_page_reports_what_the_state_gives_there`, every loading, both entry paths. The code page is writable and fetchable; after the instruction are 0x1111_1111, 0, 0x2222_2222, 0; X2 points there, X3 = 1. Values from the Arm manual: STR WZR reports [(CODE+4, [0; 4])]; STP XZR, XZR reports [(CODE+4, [0; 4]), (CODE+12, [0; 4])]; LDADD W3, W4 reports [(CODE+4, [0x12])] and X4 = 0x1111_1111; LDR Q0 gives V0 = 0x2222_2222_0000_0000_1111_1111; LDR P0 gives P0 = 0x1111 (SVE only). Each ends at CODE+4 with no exception. Runs that do not meet may come in any order, so the test sorts them.
- `to_one_instruction` now takes only the first run's exception and program counter. Every other value of that run comes from a page that is not the state's, so the code can no longer hand one out.
- `a_run_is_one_instruction_only_where...` gains a case: with a next address, a run that ends as the first run did is still refused. It catches the check's K30.

### (2) Plants (MEASURED; job nr14f 20261202-221035-2870837 at 9edafa1c9, each alone, release, the library with the ignored tests; the same 65 at e29c0f012, job nr14p 20261202-214635-1749332)

- 65 entries: 61 CAUGHT, the control passes, 3 survive (F03 and K20, BAS 0b0000; K03, PMC 0b11).
- K08 is CAUGHT, by the new test alone.
- Each value `execute_one_instruction` returns or hands to the hook, all CAUGHT: R01 both runs' changes, R02 cut to one, R03 none, R04 the hook skips the first, R05 the hook gets the first only, R06 general purpose, vector and predicate registers each as before the run, R07 the first run's exception, R08 the run's own exception kept, R09 to R11 each field of the refusal, R12 the fetch bound from the last state's resolving.
- The program counter gets no plant: the run counts only where it equals the first run's (or the next address), so the two are one value.
- Registers no instruction can load from memory (SP, NZCV, FPCR, FPSR, TPIDR_EL0, FFR, the monitor) get none either: the two runs differ only in the own page's bytes and in which pages can be fetched.
- Siblings, each hook that passes a run's changes on, all CAUGHT: H01 held memory misses the changes, H02 changes not passed on, H03 the resident run's hook given directly, H04 the window joiner drops a change. The F group of the thirteenth run is CAUGHT again but F03; F13 cannot be written any more.
- The order of changes that do not meet is not promised, so no plant reverses it.
- PMC 0b11 adds EL1, where MDSCR_EL1.KDE is clear, so no breakpoint is ever taken there; BAS 0b0000 matches alike on Neoverse V2. Both are noted in the source.

### (3) The mutation bar (MEASURED, cargo-mutants 27.1.0 in a target folder on the machine, never in a lock file)

- implementation.rs whole, the hand-written source file this run changes, job nr14 20261202-214658-1776932 at e29c0f012: "502 mutants tested in 38m: 1 missed, 406 caught, 95 unviable", 0 timeouts. implementation.rs is the same at 9edafa1c9.
- The one missed is BAS again (`0b1111 << 5` made `>> 5`).

### (4) The self-comparing suite cases

- The order allowed giving `execute_agrees_with_execute_in_place`, `execution_is_deterministic` and `measured_behavior_agrees_with_the_source` an independent reference or removing them.
- Removing them breaks the linter's `conformance_not_run` (rule A7, his ruling of 2026-11-19: one `tests!` invocation runs the whole suite). A reference needs a change to `behavior-source/conformance/suite.rs`, not this track's. So conformance_run.rs is as it was (e29c0f012 tried it, 9edafa1c9 restores it). Brought up as one line.
- `measured_behavior_agrees_with_the_source` still fails at suite.rs:90 ("an instruction shows no one known behavior"), as before this run. The bar runs it alone and names the failure.

### (5) The check's other non-blocking items

1. K03: equivalent, noted in the source.
2. K30: CAUGHT now.
3. K20 (BAS): as before; waits on a chip that tells BAS values apart.
4. C14d: caught by the whole suite, as the check found.
5. The known failure: named in the bar above.
6. The second run's cost: 1.63 times over all 25,783,210 generated states (the check's measurement), not "about twice".
7. step.c: the duplicate COSP word is gone from the probe copy in the scratch folder.

### The bar (MEASURED, job nr14f 20261202-221035-2870837 at 9edafa1c9, release, Graviton4, Linux 7.0.0-1018-aws)

- fmt 0, clippy -D warnings 0 over kvm-single-step, kvm and kvm direct.
- Their tests with the ignored ones, but the known failure: 9 binaries, 101 passed, 0 failed; the new test, `execute_agrees_with_execute_in_place` and `execution_is_deterministic` ok. The known failure alone: "panicked at crates/behavior-source/conformance/suite.rs:90:9".
- kvm-single-step's library tests with the ignored ones, 3 rounds: 52 passed, 0 failed each.
- The linter (reviewable-rust da55b9d7, no model key): "ADDED-LINES 134 FINDINGS-ON-ADDED 0" since 4fc31050a.

### Next

- BAS and PMC: no chip at hand tells them apart.
- The self-comparing suite cases: his word on a reference in the suite.
- SCTLR bits with no EL0 effect here, SME, linux-process's SA_SIGINFO guard, Hypervisor.framework's crate: as in the twelfth run.

## Writes that change nothing on their own page (run of 2026-12-03, fifteenth)

His main moved to 850e27cfe (the capability table's constructor and failures, the channel and memory capability table interfaces), merged as d84945f3b. It touches no interface of this track. 57 files beside the top-level `crates/X/interface.rs` of his main and every `interface.rs` at any depth: 0 differ (MEASURED).

### (1) The check's blocking item: M11, the first run's changes where the run that counts changed nothing

- The first run's own page holds zeros. A write of the bytes the state already holds there changes nothing in the run that counts, but changes the zero page. No test stated that case, so `if changes.is_empty() { changes = discarded; }` survived.
- New KVM test `an_instruction_that_leaves_its_own_page_as_the_state_holds_it_reports_no_change_there`, every loading, both entry paths. The code page is writable and fetchable; after the instruction are 0x1111_1111, 0, 0x2222_2222, 0; X2 points there; X5 = 0x1111_1111, X8, X9 = 0x5555_5555, 0x6666_6666, X10 = 0x33_1111_1111, V0 the sixteen bytes.
- Values from the Arm manual, each ending at CODE+4 with no exception:
  - no change: STR W5, STRB W5, STP W5, W7, STR Q0, STLR W5 (each stores the bytes already there);
  - no change, W6 = 0x1111_1111: CAS W6, W5 (compares 0 with 0x1111_1111 and fails);
  - no change, W6 = 0x1111_1111, W7 = 0: CASP W6, W7, W8, W9 (compares 0, 0 and fails);
  - no change, W7 = 0x1111_1111: SWP W5, W7, and LDSET, LDUMAX, LDSMAX W5, W7 (each leaves 0x1111_1111 as it is);
  - no change, W11 = 1: STXR W11, W5 with the monitor open;
  - only [(CODE+8, [0x33])]: STR X10, where the zero page would also change CODE+4.
- The encodings are the host assembler's (MEASURED: `as` and `objdump` on the machine, job nr15d).
- With M11 the new test fails, and it is the only one that does: "left: (None, 4100, [(4100, [17, 17, 17, 17])], [0, 0, 0])" (MEASURED, job nr15d 20261203-103206-2720893, and the plant list below).

### (2) The other things the first run changes

The first run differs from the run that counts in two things only: the own page's bytes, and which other pages can be fetched (READ: `to_fetch_bounded`).
- Own page bytes: the K08 class (the run that counts changes bytes the zero page does not) has the fourteenth run's test; the M11 class has the new one.
- Fetch permission: the only EL0 instruction that names another page without loading or storing it is cache maintenance. A probe on Neoverse V2 (MEASURED, job nr15d 20261203-102835-2489866): IC IVAU and DC CVAU never fault, on a page EL0 may only fetch from, on one it may do nothing with, and on a read-only one; DC CIVAC faults with the same syndrome whether or not the page may be fetched from. So no instruction ends differently in the two runs on this chip. The probe is not kept in the source.

### (3) Next address worked out once

- `to_one_instruction` now takes only `found` and works out the next address itself, so the two can no longer disagree. Its `next.is_none() &&` clause decided nothing for any `found`, and is gone, with the unit case that fed an impossible input (the check's item 3). Each unit case now also states the next address its `found` gives.

### (4) Plants (MEASURED; job nr15f 20261203-103358-2911302 at 0f42d683e, each alone, release, the library with the ignored tests)

- "COUNTS 90 {'SURVIVED': 6, 'CAUGHT': 82, 'NOT-APPLIED': 2}". The control passes. F15 and F16 had old anchors; run again at the tip below.
- The check's M01 to M16: all CAUGHT but M14 and M16. M11 is caught by the new test alone.
- Siblings of M11, all CAUGHT: N01 the first run's changes added where none starts at the same address, N02 a first run's change in place of one at the same address, N03 the first run's changes where the run that counts has one, N04 both, N05 the first run's where they hold more bytes.
- T01 to T03 (where `to_one_instruction` takes the next address from): all CAUGHT.
- Run 14's F, S, R, K and H groups: all CAUGHT but F03, K03 and K20 (BAS 0b0000, PMC 0b11), equivalent on this chip as noted in the source.
- M14 (the refusal swallowed): no state reaches the refusal on a chip that behaves as the Arm manual says (section 2), and the check found 0 refusals in 25,783,210 states. It guards against a chip that runs on past the breakpoint. Removing it changes what the source promises, so it goes up as one line.
- M16 (the changes reversed): equivalent. The runs of one instruction never meet, and two snapshots are equal "regardless of the order of mutations" (READ: processor-architecture interface.rs:342).

### (5) The mutation bar (MEASURED, cargo-mutants 27.1.0 in a target folder on the machine, never in a lock file)

- implementation.rs whole, the one hand-written source file this run changes, with the library and conformance tests but the known failure and the two slow self-comparing cases.
- First pass, job nr15m 20261203-110905-2216368 at 0f42d683e: "448 mutants tested in 17m: 1 missed, 337 caught, 91 unviable, 19 timeouts". The 19 hang the CPU; the 120 s timeout cargo-mutants set came before the tests' own 60 s deadlines could all end.
- Second pass with `--iterate` and 900 s, job nr15m 20261203-113652-768992 at bbd229f8f (only comments differ from 0f42d683e): "389 mutants tested in 35m: 1 missed, 319 caught, 69 unviable", 0 timeouts. All 19 timeouts of the first pass are caught.
- The one missed is BAS again (`0b1111 << 5` made `>> 5`), the same as F03.

### The bar (MEASURED, job nr15t 20261203-111140-2445764 at bbd229f8f, release, Graviton4, Linux 7.0.0-1018-aws)

- F15 and F16 with their anchors moved: both CAUGHT; the control passes.
- fmt 0, clippy -D warnings 0 over kvm-single-step, kvm and kvm direct.
- Their tests with the ignored ones, but the known failure: 9 binaries, 102 passed, 0 failed; the new test, the fourteenth run's own page test, `a_run_is_one_instruction...`, `the_next_address...`, `execute_agrees_with_execute_in_place` and `execution_is_deterministic` ok. The known failure alone: "panicked at crates/behavior-source/conformance/suite.rs:90:9".
- kvm-single-step's library tests with the ignored ones, 3 rounds: 53 passed, 0 failed each.
- The linter (reviewable-rust da55b9d7, no model key): "ADDED-LINES 179 FINDINGS-ON-ADDED 0" since d84945f3b. At 0f42d683e it found 3 (a doc comment over 350 characters, a test summary over two lines that began with the test's name); bbd229f8f fixes them.

### Next

- M14: his word on keeping a refusal no correct chip reaches.
- BAS and PMC: no chip at hand tells them apart.
- The self-comparing suite cases: his word on a reference in the suite.
- SCTLR bits with no EL0 effect here, SME, linux-process's SA_SIGINFO guard, Hypervisor.framework's crate: as in the twelfth run.

## The refusal reached, the breakpoint's control read back (run of 2026-12-03, sixteenth)

His main is still 850e27cfe, merged before this run. 37 `interface.rs` files of his main and the 92 files beside its top-level ones: 0 differ (MEASURED). The four `interface.rs` files only this branch has (hypervisor-framework, kvm, linux-process, linux-socket-options) are this track's own crates and unchanged since b8cf7878b (MEASURED). All runs below are at 0ea46827a, Graviton4, Linux 7.0.0-1018-aws.

### (1) M14: the NotOneInstruction refusal is now reached end to end

- New KVM test `a_run_that_goes_on_past_where_the_instruction_leads_is_refused`. It writes MDSCR_EL1 with SS set and MDE clear: software step stays on and breakpoints are off (Arm manual), so breakpoint 0 at the next word stops nothing. That is the chip the guard is for.
- The state is CPP RCTX, MOV X0, #5, BRK. On Neoverse V2 a step over CPP RCTX lets the next instruction run too. The first run, with nothing fetchable after CPP RCTX, leads to CODE+4; the run as given runs MOV as well and ends at CODE+8.
- Every loading gives "NotOneInstruction { next: Some(1004), program_counter: 1008, exception: None }", with the processor and the hook untouched and the next states running as on a fresh machine (MEASURED, job nr16b). Where a chip traps CPP RCTX at EL0, both runs agree and the test says so and goes on.
- M14 (the refusal swallowed) is CAUGHT by it, and so are B10 (the processor taken as the run gave it) and B11 (the refusal made Ok).

### (2) M16 (the changes reversed): still equivalent

The runs of one instruction never meet, and two snapshots are equal "regardless of the order of mutations" (READ: processor-architecture interface.rs:342). No caller relies on an order, so none is promised.

### (3) The breakpoint's control: K03, K20, F03 and the BAS mutant

- Unit test `the_breakpoint_controls_hold_the_fields_the_arm_manual_gives`: the control put on is 0b1_1110_0101 (E 1, PMC 0b10, BAS 0b1111, every other field 0), and the one taken off is 0.
- KVM test `breakpoint_0_is_on_at_el0_where_the_instruction_leads_and_off_where_it_leads_nowhere`: after NOP, DBGBCR0_EL1 reads 0x1E5 and DBGBVR0_EL1 CODE+4; after SVC, the control reads E and PMC 0.
- Measured: a control written as 0 reads back 0x1E0 here. BAS is RES1 where no exception level has AArch32, as on a Neoverse V2, which is why BAS 0b0000 and 0b1111 act alike on this chip. The test reads ID_AA64PFR0_EL1 and expects BAS all ones only there.
- K03 (PMC 0b11), K20 (BAS 0), B01 (BAS `>>`), B02 to B07 (PMC 0b00 and 0b01, E clear, BAS 0b0011, BT linked, the off control made the on one), B08 (address a word on), B09 (the off control not written): all CAUGHT.

### (4) C14d

CAUGHT against the whole suite (by `each_boot_register_holds_the_value_its_reference_gives_bit_by_bit` and `the_cpu_holds_each_system_register_its_set_up_writes`). The plants run the whole suite only.

### (5) More of the own-page class

The own-page test adds STLXR W11, W5 and STXP W11, W5, W7 (monitor open: nothing stored, W11 = 1), and, where the chip has SVE, STR Z0 and ST1W {Z0.S} with P0 on for each word (the sixteen bytes already there: no change). Encodings by the host assembler: 880bfc45, 882b1c45, e5804040, e540e040 (MEASURED, job nr16d). LDEOR, LDADD and LDCLR change nothing in either run only with a 0 operand, so they are not in the M11 class.

### Plants (MEASURED; job nr16p 20261203-171735-2233023 at 0ea46827a, each alone, release, the library with the ignored tests)

"COUNTS 41 {'SURVIVED': 2, 'CAUGHT': 39}". The two are the control, which passes as it must, and M16 (equivalent, above).

### The bar (MEASURED, job nr16b 20261203-171800-2268447 at 0ea46827a, exit 0 after 1421 s)

- fmt 0, clippy -D warnings 0 over kvm-single-step, kvm and kvm direct.
- Their tests with the ignored ones, but the known failure: 9 binaries, 105 passed, 0 failed. Both new KVM tests, the own-page tests and the other named tests ok.
- The known failure alone still panics at crates/behavior-source/conformance/suite.rs:90:9 (his word on a reference is still owed).
- kvm-single-step's library tests with the ignored ones, 3 rounds: 56 passed, 0 failed each.
- The linter: "ADDED-LINES 179 FINDINGS-ON-ADDED 0".

### The mutation bar (MEASURED, cargo-mutants 27.1.0 in a target folder on the machine, never in a lock file)

implementation.rs whole (this run changes only its doc there; tests.rs is test code, which cargo-mutants does not mutate), every mutant with 900 s, job nr16m 20261203-171826-2305735 at 0ea46827a: "448 mutants tested in 37m: 357 caught, 91 unviable". Missed 0, timeouts 0. The BAS mutant the fifteenth run missed is caught.

### Next

- Nothing of this track waits on nobody. The self-comparing suite cases wait on his word on a reference in the suite. SCTLR bits with no EL0 effect here, SME, linux-process's SA_SIGINFO guard and Hypervisor.framework's crate stay as in the twelfth run. R2 to R4 build on the executors and kernel being removed, so nothing is done there.
