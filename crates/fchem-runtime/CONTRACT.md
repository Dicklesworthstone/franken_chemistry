# fchem-runtime

## Purpose and layer

L0, Airlock group, crate 24 of §44.2 (ADR-016.13): the sole asupersync `Cx` constructor, the §42.3 region tree,
the §42.4 mapping from RULE 1.1 envelopes to asupersync `Budget`, the versioned `RuntimeProfile` and the lab entry.
Journey step served: all journeys (the first receipt). It has no `fchem-*` dependency. Its dependencies are FD-16
(asupersync at `9c64d5d890577de8d5ae414adf8250c14bc196bd`, pinned once by the root `[patch.crates-io]`, §42.7) and
FrankenSim `fs-blake3` for the workspace `ContentHash` inside `LineageId`. Row 24 lists FD-16 only, so the
`fs-blake3` edge is a recorded deviation. Lineage charging (CG4-05), envelope liveness (G-SUB-08) and the
child-process watchdog are BD-030, BD-602 and BD-183; they are not in this slice.

## Public types and semantics

`enter(RuntimeConfig, f)` is the only function in the main workspace that builds a runtime and calls `block_on`.
It validates the profile, checks the effective settings, opens one entry region bounded by the profile's envelope
(met with `RULE_1_1`) and runs `f` with that region's `Cx`. It closes the region to quiescence before returning.
`enter_attested` also returns the `ProfileAttestation`.
`run_bounded(cx, lineage, env, budget, kernel)` runs a Cx-free kernel. The kernel receives a `&mut dyn Checkpoint`
and a `KernelBudget { wall, steps, bytes }`, and the call returns `Outcome::{Ok, Cancelled, Panicked}`.
`lab::run(seed, f) -> LabReport<T>` runs `f` as the root task of a fresh `LabRuntime`. The report gives the seed,
value, schedule and trace hashes, steps, virtual time and the 12 fed oracle verdicts. `Envelope`, `RULE_1_1`
(16 GiB, 8 cores, 3600 s), `LineageId(ContentHash)`, `RunId`, `StudyId` and `SessionId` are plain data.
`SessionRegion`, `StudyRegion` and `RunRegion` are owned asupersync child regions. `map_run_budget`, `meet` and
`nest` implement §42.4. `RuntimeProfile`, `CaptureReservations` and `ProfileAttestation` implement the §42.2
profile. No public path returns an owned `Cx`, and `Cx` is not re-exported.

## Invariants

- INV-SUB-04: `RuntimeBuilder`, `block_on` and `LabRuntime::new` appear only in `profile.rs`, `enter.rs` and
  `lab.rs`. Kernels name no asupersync type. `franken_kernel` appears nowhere.
- Exactly one asupersync package, from git at FD-16, is in the main workspace's `Cargo.lock`.
- Each nesting point applies `outer.meet(inner)`: a study's budget is meet(session, study), a run's is
  meet(study, run), and envelopes meet the same way. `meet` never loosens a field.
- The session budget's deadline is the lease expiry. Expiry fences the session and cancels its subtree.
- A kernel panic poisons its run region, which cancels its siblings. The study continues or halts by its
  `StudyPolicy`.
- A run is terminal only after its kernels have ended, its region has closed and its receipt hook has committed.
  The batch lease is `NoneAtM0`.
- `enter` returns only after the entry region is quiescent, so no task spawned under it outlives it.
- The profile is versioned and declared. The effective settings read back through `Runtime::config()` and the
  blocking handle equal the declared ones. A `Forbidden` pool admits nothing and starts no thread.

## Error model

`FCHEM-SUB-RUNTIME-PROFILE` (§29.6, SUB row) is raised for five conditions:
- an absent, ambient-default or unversioned profile;
- an inline-fallback `(0, 0)` blocking pool without `Forbidden`;
- a zero queue bound;
- a profile the builder rejects;
- an effective-config mismatch, which names each differing setting.

Each refusal carries a repair.
`FchemError::Lifecycle` (lease expired, study halted, runtime unavailable) is a structural stop, not an epistemic
refusal. Cancellation and panics are outcomes (`Outcome::Cancelled`, `Outcome::Panicked`), not errors. A cancelled
kernel's partial value is discarded.

## Determinism class

| Operation | Numerical semantics | Bound provenance | Replay scope | Stochastic estimand | Portability |
|---|---|---|---|---|---|
| `enter` | `ExactValue` (profile check, attestation; the closure's value keeps its own row) | n/a (exact) | `none` (production scheduler, wall clock) | None | n/a |
| `run_bounded` | `ExactValue` (`KernelBudget` integer derivation; the kernel's value keeps its own row) | n/a (exact) | `none` for where cancellation lands (wall-clock deadline); `cross-isa` for the derivation (fails closed to same-isa until OPEN-SUB-102) | None | derivation shown on x86_64 Linux (rch) only |
| `lab::run` | `ExactValue` (report integers and hashes) | n/a (exact) | `one-host` per seed (same seed, same report; shown within one process) | None | x86_64 Linux (rch) only; `cross-isa` not shown |
| `map_run_budget`, `meet`, `nest`, `Envelope::meet` | `ExactValue` (integer nanoseconds) | n/a (exact) | `cross-isa` (integer only; §45.1 Exact; fails closed to same-isa until OPEN-SUB-102) | None | shown on x86_64 Linux (rch) only; CG5-02 goldens not run |
| `RuntimeProfile` validation and `CaptureReservations` | `ExactValue` | n/a (exact) | `cross-isa` (fails closed to same-isa until OPEN-SUB-102) | None | shown on x86_64 Linux (rch) only |

## Cancellation behavior

Cancellation is cooperative. `Checkpoint::checkpoint` returns `Err(Cancelled { cause })` once the owning region is
cancelled or the met budget deadline passes, and the refusal is sticky. That deadline is the earliest of the
region's, the caller's and run start plus the envelope's wall (§42.4). `run_bounded` checks before the kernel
starts, so a kernel in a cancelled region never runs. A kernel that never checkpoints is not stopped here. A hard
stop exists only through a qualified host class's execution boundary (§46.3, §46.6; G-SUB-08 is BD-030 and
BD-183). Region cancellation reaches the tasks in the region. A region handle's own `cx()` is a
spawning capability and does not observe it (asupersync `ChildRegion::cancel` at the pinned rev), so kernels run
behind `RunRegion::spawn_kernel`, whose task `Cx` does. Region close cancels and drains the remaining children. A task that ignores cancellation holds its region
open; under the lab this fails CG4-01 (PD-34).

## Unsafe boundary

Empty for first-party source: `#![forbid(unsafe_code)]` at the crate root, with no `allow(unsafe_code)`. The trusted
boundary is `registries/trusted-boundary.toml` (§44.5). That file does not exist yet; asupersync and `fs-blake3` are
the dependencies it will list.

## Feature flags

None of its own. It enables asupersync `full-runtime`, `runtime-core` and `native-runtime`; tokio, proc macros and
the service protocols stay off.

## Conformance tests

| Gate | Owner(s) (§48, §50.1) | Planted defect | Live from (bead) |
|---|---|---|---|
| G-VV-CG4-01 runtime under the lab | `fchem-runtime`, `fchem-gym`, `fchemd` | PD-34, a task that outlives its region | M0 (BD-029) |
| G-VV-CG4-05 budget exhaustion | `fchem-runtime`, `fchem-gym` | PD-38, a retry that is not charged | M0 (BD-030) |
| G-SUB-08 envelope liveness | `fchem-runtime` | In-process: a 9-thread pool, a retry storm past 3600 s, a resumed chain; process: a 20 GiB allocator, a non-checkpointing kernel; PD-250 (20 GiB arm on an unqualified host) | in-process M0 (BD-030); process M1 (BD-183, BD-606) |
| G-SUB-101 one definition of each currency | `fchem-runtime` | G-SUB-101's accounting mutants; 9 runnable threads on an 8-core grant | M0 (BD-602) |
| G-SUB-102 attempts and campaigns | `fchem-runtime`, `fchem-gym` | A campaign before OPEN-OWN-02 rules must refuse `FCHEM-SUB-CAMPAIGN-UNAPPROVED` | pre-ruling arm M0 (BD-602) |
| G-SUB-09 lab orchestration and production runtime | `fchem-runtime` | The planted pre-fix parking behaviour; ambient-default and inline-fallback profiles | lab M1 (BD-183); production BD-606, BD-607 |
| G-VV-CG5-01 declared properties per operation | every crate | PD-39, a `cross-isa` row over an fs-thermochem owner | M0 |

Conformance entry G-VV-CG4-01 (§48.2): id G-VV-CG4-01; planted defect PD-34, a task that outlives its region, which must fail: `tests/lab_cg4_01.rs::cg4_01_planted_pd34_task_outliving_its_region_fails` and `tests/lab_cg4_01.rs::cg4_01_planted_pd34_fails_under_the_injection_runner`; honest controls, which must pass all 12 fed oracles: `tests/lab_cg4_01.rs::cg4_01_honest_m0_tree_passes_the_12_fed_oracles` and `tests/lab_cg4_01.rs::cg4_01_honest_m0_tree_passes_under_injection_at_every_await_point` (LabInjectionRunner, AllPoints); fed-set pin: `tests/lab_cg4_01.rs::the_fed_oracle_set_is_the_12_at_the_pinned_rev`. Coverage is limited to the 12 oracles the lab feeds at the pinned rev. The plan names eight; the other four, read from `LAB_RUNTIME_FED_ORACLE_NAMES`, are cancel_correctness, down_order, supervision and reply_linearity. Whether asupersync feeds the other 12 built-in oracles is re-checked at M1 (OPEN-VV-09).

Honest controls without a gate entry here:
- `tests/enter.rs`: sole constructor, workspace substrate scan.
- `tests/types.rs`: runtime identity in `Cargo.lock`.

These are local stand-ins for BD-019's `xtask check-substrate` and `check-runtime-identity`, which are not built.
The RuntimeProfile refusals (`tests/profile.rs`) carry no gate id; G-SUB-09's production legs are BD-606's.

## No-claim boundaries

The crate carries no claim, colour or grant, and mints no `Verified` or `Validated` status. It enforces envelopes
cooperatively. Hard limits exist only through a qualified host class's boundary (§46.3, §46.6). A passing lab run
means no failure for its seeds, never "all interleavings" (§42.6), and it qualifies orchestration only, not kernel
numerics. `mem_bytes` and `cores` are carried in `Envelope` and `KernelBudget`, but nothing here enforces them.
