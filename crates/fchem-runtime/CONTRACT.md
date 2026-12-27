# fchem-runtime

## Purpose and layer

L0, Airlock group, crate 24 of §44.2 (ADR-016.13): the sole asupersync `Cx` constructor, the §42.3 region tree,
the §42.4 mapping from RULE 1.1 envelopes to asupersync `Budget`, the versioned `RuntimeProfile` and the lab entry.
Journey step served: all journeys (the first receipt). It has no `fchem-*` dependency. Its dependencies are FD-16
(asupersync at `9c64d5d890577de8d5ae414adf8250c14bc196bd`, pinned once by the root `[patch.crates-io]`, §42.7) and
FrankenSim `fs-blake3` for the workspace `ContentHash` inside `LineageId`. Row 24 lists FD-16 only, so the
`fs-blake3` edge is a recorded deviation. Lineage charging (CG4-05), envelope liveness (G-SUB-08) and the
child-process watchdog are BD-030, BD-602 and BD-183; they are not in this slice.

BD-602 and BD-030 add the §46.7 `ResourceContract` and its one allocator, `HostCapacity`, the §46.8 attempt, study and
campaign objects, the cooperative `KernelBudget` layer, the ≤ 8-core thread grant and lineage charging (CG4-05 and
G-SUB-08's in-process half). The child-process watchdog and G-SUB-08's process half stay BD-183 and BD-606 (M1).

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

`currency::ResourceContract` holds one lineage's caps (its envelope met with `RULE_1_1`) and its ledger in the eleven
§46.7 currencies, each charged separately (`Currency::ALL`): elapsed wall (the measure of the union of recorded
intervals at the declared `ClockPrecision`), CPU seconds (user + system summed), CPU entitlement (simultaneous peak,
≤ 8), CPU bandwidth (quota per period, metered apart), runnable threads, logical partitions (`map_partitions` onto
≤ 8 threads), processes (with their enforcement status), kernel tasks (by `TaskClass`), charged memory (the group
peak; lease peaks are kept, never summed), storage bytes (summed) and campaign budget (spent by every attempt,
checkpoint and resume). `charges()` returns all eleven with their estimated part, cap, breach, source and
enforcement. `currency::accounting` holds the interval union (`union_measure`) and the wall and CPU ledgers;
`currency::measure` the lineage clock (`MonotonicClock`, the scaled `ManualClock`) and the `/proc/self` diagnostics.
`currency::allocator::Allocator` is the one allocator: `request` and `request_joined` (nested by `meet`),
`run_pool`, `map_partitions`, `begin_attempt` (atomic reservation against the lineage's remaining wall) and
`finish_attempt` (charges every outcome; returns the `AttemptRecord`). `host::HostLedger::admit` is the two-ledger
admission over a `HostCapacity` record. `campaign` holds `ExecutionAttempt`, `ExecutionGroupId`, `ExecutionGroup`,
`ResumableStudy`, `Campaign` (`dry_run`, `execute`), `FeasibilityReport` and `CampaignLedger`. `lineage::admit`
compares a caller's `RunEstimate` with the lineage's remaining envelope; `lineage::run_attempt` reserves, runs under
`run_bounded` and settles one attempt. `lineage::run_judged` includes the caller's judgment in the attempt.
If that judgment panics the caller receives `Outcome::Panicked` and the ledger retains the failed attempt's charge.
`budget::kernel` holds `BudgetedCheckpoint` and `KernelArena`.
`envelope::threads` holds `ensure_thread_env`, `verify_thread_env`, `apply_thread_env` and `core_grant`;
`profile::reserve::ProfileReservations` charges a profile's workers, blocking and control capacity to a lineage.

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
- Each pool draws from its allocator grant. Nested grants take the fieldwise minimum of parent and request.
  Child reservations and active parent workers share the parent's core and runnable-thread limits. Workers
  reserved by open profiles and active pools also share one lineage-wide runnable-thread limit. I/O-blocked
  threads are counted separately. A request above eight cores or for more runnable threads than cores is
  refused. Direct release closes the subtree to new work. Cores remain charged until the last worker joins,
  including on panic.
- An attempt runs only after its wall is reserved atomically against the lineage's remaining envelope (cap -
  charged - open reservations); every attempt is charged whatever its outcome; nothing removes a charge, so a retry
  never clears one. An overrun stays in the charge as an explicit breach, never clipped. An unresolved reservation
  and a restart gap are charged and tagged estimated (R6X E15).
- A grant snapshot cannot release an attempt or a host job. Only the original lease can settle an attempt.
  An attempt reported complete while a pool is still running is charged as unresolved. The ledger keeps
  larger observations of CPU and memory. The initial wall charge covers the reservation and any observed
  overrun. Workers joining later add only the time beyond that charge. The process stays live through
  the final join. If the caller's clock panics during settlement, the allocator accounts for the full
  reservation and releases idle grants before propagating the panic. A busy host job keeps its scheduler
  slot and its cores until retirement is retried after the workers join.
- A lineage's elapsed wall is the union of its intervals, never a sum of concurrent children; its CPU is a sum.
- Host admission keys live jobs by a unique job id and charges each scientific root (`JobRequest::root`) against its
  separate lineage contract. The requested memory and declared runnable and I/O threads must fit with existing
  grants under the host's memory and kernel task budgets. The OS boundary enforces any hard task limit. Without
  recorded authority the ceiling is eight cores and zero unqualified slots. A refused allocator or scheduler
  join leaves both ledgers unchanged (R6X E17).
- `enter` verifies `RAYON_NUM_THREADS` within the profile's core grant before the runtime starts and never
  re-executes; `ensure_thread_env` re-executes a standalone binary once, in place, and never twice. Nothing mutates
  the process environment (INV-SUB-08).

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

`FCHEM-SUB-CAMPAIGN-UNAPPROVED` (§29.6: "a chained campaign before OPEN-OWN-02 admits one") is raised by
`Campaign::execute`; its fix names OPEN-OWN-02's owner ruling and carries the dry-run report's digest, and the report is
attached (`CampaignRefusal`). `FCHEM-SUB-CHECKPOINT-MISMATCH` is raised by `ResumableStudy::resume` when the saved
state's content hash is not the recorded checkpoint identity; its fix names the recorded identity.
`FCHEM-SUB-CAMPAIGN-BUDGET` is not emitted (post-ruling arm). `FchemError::Resource(ResourceError)` is a typed
resource refusal for which §29.6 registers no SUB code (an over-grant, a lineage envelope exhausted at admission or
reservation, false independence, withheld host capacity, a failed scheduler join, an unset or over-grant
`RAYON_NUM_THREADS`, an undeclared restart reference); it renders no `FCHEM-*` string (`FCHEM-GYM-EXCEEDS-MACHINE-LAW`
is the gym area's).

## Determinism class

| Operation | Numerical semantics | Bound provenance | Replay scope | Stochastic estimand | Portability |
|---|---|---|---|---|---|
| `enter` | `ExactValue` (profile check, attestation; the closure's value keeps its own row) | n/a (exact) | `none` (production scheduler, wall clock) | None | n/a |
| `run_bounded` | `ExactValue` (`KernelBudget` integer derivation; the kernel's value keeps its own row) | n/a (exact) | `none` for where cancellation lands (wall-clock deadline); `cross-isa` for the derivation (fails closed to same-isa until OPEN-SUB-102) | None | derivation shown on x86_64 Linux (rch) only |
| `lab::run` | `ExactValue` (report integers and hashes) | n/a (exact) | `one-host` per seed (same seed, same report; shown within one process) | None | x86_64 Linux (rch) only; `cross-isa` not shown |
| `map_run_budget`, `meet`, `nest`, `Envelope::meet` | `ExactValue` (integer nanoseconds) | n/a (exact) | `cross-isa` (integer only; §45.1 Exact; fails closed to same-isa until OPEN-SUB-102) | None | shown on x86_64 Linux (rch) only; CG5-02 goldens not run |
| `RuntimeProfile` validation and `CaptureReservations` | `ExactValue` | n/a (exact) | `cross-isa` (fails closed to same-isa until OPEN-SUB-102) | None | shown on x86_64 Linux (rch) only |
| `ResourceContract::{new, lineage, caps, precision, wall_cap_ticks, wall, cpu, record_wall, observe_cpu, estimate_cpu, acquire_cores, release_cores, meter_bandwidth, acquire_threads, release_threads, record_partitions, process_started, process_exited, set_process_enforcement, acquire_tasks, release_tasks, live_tasks, observe_group_memory, reserve_unobserved_memory, observe_lease, leases, record_storage, bind_campaign_cap, spend_campaign, campaign_spend, charge, charges, to_json}`, `Charge::to_json`, `Charges::{get, to_json}`, `Currency::{name, unit}`, `Source::{is_diagnostic, name}`, `Enforcement::name`, `ClockPrecision::{new, tick_nanos, ticks_floor, ticks_ceil, duration}`, `map_partitions`, `PartitionMap::{threads, partitions}` (BD-602.01) | `ExactValue` (integer ticks, bytes and counts; no floating point) | n/a (exact) | `same-isa` (a pure function of the recorded inputs, integer only) | None | shown on x86_64 Linux (rch) only |
| `accounting::union_measure`, `Interval::{new, len, is_empty}`, `WallLedger::{record, entries, observed_ticks, charged_ticks, estimated_ticks}`, `CpuLedger::{observe, estimate, samples, observed_ticks, estimated_ticks, charged_ticks, weakest_source}` (BD-602.03) | `ExactValue` (integer ticks: sort, merge, sum) | n/a (exact) | `same-isa` (integer only; checked against an independent clock-tick oracle) | None | shown on x86_64 Linux (rch) only |
| `Allocator::{new, with_clock, open_lineage, now_ticks, request, request_joined, release, map_partitions, run_pool, begin_attempt, finish_attempt, record_restart_gap, remaining_wall_ticks, meter_bandwidth, record_partitions, record_storage, spend_campaign, contract, attempts, grants}`, `Share::{of_envelope, meet, envelope}`, `AttemptReport::{ended, unresolved}`, `AttemptKind::name`, `AttemptOutcome::name`, `AttemptRecord::to_json` (BD-602.02, BD-602.03) | `ExactValue` (integer ticks and counts) | n/a (exact) | `none` on `MonotonicClock` (attempt intervals read the wall clock); the same inputs on a `ManualClock` give the same ledger | None | shown on x86_64 Linux (rch) only |
| `measure::{self_cpu_ticks, parse_proc_stat, self_rss_peak_bytes}`, `MonotonicClock::start`, `ManualClock::{new, advance}` (BD-602.01, BD-030.03) | `ExactValue` (integer conversion of host counters) | n/a (exact) | `none` (host measurements; diagnostics) | None | `/proc` read on x86_64 Linux (rch) only; `None` elsewhere |
| `HostCapacity::ceiling_cores`, `HostLedger::{new, capacity, live, held_cores, admit, retire}`, `RecordSlots` claim and release (BD-602.04) | `ExactValue` (integer cores) | n/a (exact) | `same-isa` (integer only, over fixture records) | None | shown on x86_64 Linux (rch) only |
| `Campaign::{dry_run, execute}`, `FeasibilityReport::{canonical_text, digest}`, `CampaignLedger::{attach, spend, spent}`, `ResumableStudy::{new, declare_reference, reference, stopping_criterion, checkpoint, begin_attempt, record_checkpoint, resume}`, `ExecutionAttempt::{new, envelope}`, `ExecutionGroup::{open, restart}` (BD-602.05) | `ExactValue` (nearest-rank integer quantiles, BLAKE3 digests) | n/a (exact) | `same-isa` for the report, its digest and the refusals; an attempt's interval keeps the `Allocator` row | None | shown on x86_64 Linux (rch) only |
| `lineage::{admit, outcome_class}` (BD-030.01) | `ExactValue` (integer comparison) | n/a (exact) | `same-isa` (integer only) | None | shown on x86_64 Linux (rch) only |
| `lineage::{run_attempt, run_judged}` (BD-030.03, BD-075.07) | `ExactValue` (the record's integers; the kernel's value keeps its own row) | n/a (exact) | `none` (wall clock and `/proc/self` CPU) | None | shown on x86_64 Linux (rch) only |
| `BudgetedCheckpoint::{new, steps, observed, budget}`, `KernelArena::{new, try_alloc, held, limit, refused}`, `ArenaLease::bytes`, `Checkpoint::arena` (BD-030.02) | `ExactValue` (step and byte counts) | n/a (exact) | `none` for where a wall stop lands (runtime clock; virtual under the lab); step and byte stops are integer comparisons | None | shown on x86_64 Linux (rch) only |
| `threads::{core_grant, verify_thread_env, apply_thread_env}` (BD-030.04) | `ExactValue` | n/a (exact) | `same-isa` (integer parse and comparison) | None | shown on x86_64 Linux (rch) only |
| `ensure_thread_env` (BD-030.04) | `ExactValue` | n/a (exact) | `one-host` (reads the process environment; re-executes in place on Unix) | None | exec shown on x86_64 Linux (rch) only |
| `ProfileReservations::{open, capacity, capture, control, general_held, control_held, close}`, `ReservedCapacity::of` (BD-030.06) | `ExactValue` (integer counts and bytes) | n/a (exact) | `same-isa` (integer only) | None | shown on x86_64 Linux (rch) only |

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

`run_bounded` hands the kernel a `BudgetedCheckpoint` around that checkpoint: call `k` passes only while `k ≤ steps`,
the kernel's elapsed wall on the runtime's clock is below `KernelBudget.wall`, and its `KernelArena` (reached through
`Checkpoint::arena`) has refused nothing; otherwise it stops with `CostBudget`, `Deadline` or `MemoryBudget` (mapped
to asupersync `ResourceUnavailable`), stickily. An attempt run through `lineage::run_attempt` is charged whether it
completes, fails, panics or is cancelled.

## Unsafe boundary

Empty for first-party source: `#![forbid(unsafe_code)]` at the crate root, with no `allow(unsafe_code)`. The trusted
boundary is `registries/trusted-boundary.toml` (§44.5), populated and enforced by `xtask check-licenses` (including
asupersync and `fs-blake3`).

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

Conformance entry G-SUB-101/accounting (§48.2): id G-SUB-101; planted defect: G-SUB-101's accounting mutants (zero, sum-of-walls, double-count, dropped-last, restart-gap), each of which must be killed by the gate against the independent clock-tick oracle over the §46.7 worked fixture, two fixed shapes and 500 seeded interval sets: `tests/g_sub_101.rs::g_sub_101_planted_accounting_mutants_are_killed`; honest control, exact union and summed CPU: `tests/g_sub_101.rs::g_sub_101_honest_union_and_sum_match_the_tick_oracle`.

Conformance entry G-SUB-101/threads (§48.2): id G-SUB-101; planted defect: 9 runnable threads on an 8-core grant, which must be refused: `tests/g_sub_101.rs::g_sub_101_planted_nine_runnable_threads_on_an_8_core_grant_are_refused`; honest controls, 32 logical partitions on ≤ 8 threads and a nested reservation: `tests/g_sub_101.rs::g_sub_101_honest_32_partitions_on_8_threads_and_nested_reservations_pass`.

Conformance entry G-SUB-101/host-capacity (§48.2): id G-SUB-101; planted defect: two fragments of one lineage as "independent" jobs, and the same pair without the expanded authority, both of which must be refused: `tests/g_sub_101.rs::g_sub_101_planted_fragments_of_one_lineage_and_the_unauthorized_pair_are_refused`; honest control, two independent eight-core jobs on a recorded sixteen-core host with two qualified disjoint slots (fixture record): `tests/g_sub_101.rs::g_sub_101_honest_two_independent_eight_core_jobs_fit_a_sixteen_core_host`. The failed-join case is `tests/host.rs::a_failed_allocator_scheduler_join_leaves_both_ledgers_unchanged`.

Conformance entry G-SUB-102/pre-ruling (§48.2): id G-SUB-102, pre-ruling arm; planted defect: executing any campaign before OPEN-OWN-02 rules, which must be refused `FCHEM-SUB-CAMPAIGN-UNAPPROVED` with its cause, fix and dry-run report and spend nothing: `tests/g_sub_102.rs::g_sub_102_planted_executing_a_campaign_is_refused_unapproved`; honest control, the dry run runs: `tests/g_sub_102.rs::g_sub_102_honest_the_dry_run_report_runs`. The post-ruling arm waits on OPEN-OWN-02.

Conformance entry G-SUB-08/threads (§48.2): id G-SUB-08, in-process half; planted fixture (no PD id in the plan): a 9-thread pool on an 8-core grant, which must be refused before any thread starts: `tests/g_sub_08_in_process.rs::g_sub_08_planted_a_9_thread_pool_is_refused`; honest control, an 8-thread pool: `tests/g_sub_08_in_process.rs::g_sub_08_honest_an_8_thread_pool_runs`.

Conformance entry G-SUB-08/retry-storm (§48.2): id G-SUB-08, in-process half; planted fixture: a retry storm past 3600 s on a scaled test clock, which must be stopped at the lineage's remaining wall and charged (a measured overrun kept as a breach): `tests/g_sub_08_in_process.rs::g_sub_08_planted_a_retry_storm_past_3600_s_is_stopped_and_charged`; honest control, retries inside the envelope: `tests/g_sub_08_in_process.rs::g_sub_08_honest_retries_inside_the_envelope_complete`.

Conformance entry G-SUB-08/resumed-chain (§48.2): id G-SUB-08, in-process half; planted fixture: a resumed chain that would pass the lineage's remaining envelope, which must be refused: `tests/g_sub_08_in_process.rs::g_sub_08_planted_a_resumed_chain_past_the_remaining_envelope_is_refused`; honest control, a resume within it: `tests/g_sub_08_in_process.rs::g_sub_08_honest_a_resume_within_the_envelope_runs`.

Conformance entry G-SUB-08/thread-env (§48.2): id G-SUB-08, in-process half; planted fixture: an unset or too-large `RAYON_NUM_THREADS`, which must give one in-place exec with the same PID through `ensure_thread_env`, and a refusal without exec through `enter`: `tests/g_sub_08_in_process.rs::g_sub_08_planted_a_bad_rayon_num_threads_execs_once_or_is_refused`; honest control, a correct value with no exec and entry admitted: `tests/g_sub_08_in_process.rs::g_sub_08_honest_a_correct_rayon_num_threads_runs_without_exec`. G-SUB-08's process half (a 20 GiB allocator, a non-checkpointing kernel, PD-250) is M1 (BD-183, BD-606), so G-SUB-08 is not live as a whole.

Conformance entry G-VV-CG4-05 (§48.2): id G-VV-CG4-05; planted defect PD-38, a retry that is not charged, which must fail the gate: `tests/cg4_05.rs::cg4_05_planted_pd38_an_uncharged_retry_fails_the_gate`; honest control, failed and retried attempts charged cumulatively, an oversized estimate refused at admission and a kernel stopped at its reservation: `tests/cg4_05.rs::cg4_05_honest_failed_and_retried_attempts_are_charged_cumulatively`. `fchem-gym`'s share of CG4-05 is not built.

The registry `gate_evidence` records for G-SUB-101, G-SUB-102's pre-ruling arm, G-SUB-08's in-process half and G-VV-CG4-05 are not written: they need the ledger (BD-063).

## No-claim boundaries

The crate carries no claim, colour or grant, and mints no `Verified` or `Validated` status. It enforces envelopes
cooperatively. Hard limits exist only through a qualified host class's boundary (§46.3, §46.6). A passing lab run
means no failure for its seeds, never "all interleavings" (§42.6), and it qualifies orchestration only, not kernel
numerics. `mem_bytes` and `cores` are carried in `Envelope` and `KernelBudget`, but nothing here enforces them.

BD-602 and BD-030 add cooperative, in-process accounting only: the allocator refuses over-grants and charges every
attempt, and `KernelArena` refuses allocations past `KernelBudget.bytes`, but no OS boundary holds a process to its
grant; that is G-SUB-08's process half (M1, BD-183, BD-606). A `/proc/self` CPU or RSS figure is a diagnostic (it
counts the whole process), and a `macos-dev` sample is diagnostic only. Charged memory without a boundary is the
reservation, tagged estimated. `HostCapacity` records here are fixtures. Non-Rayon threads a foreign crate starts are
not bounded (§46.3, known gap).
