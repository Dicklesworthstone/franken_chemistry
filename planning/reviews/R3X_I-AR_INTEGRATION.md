# R3X integration log: I-AR (AR01–AR25 and the additional consistency corrections)

Integrator: I-AR. Plan: `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`. The starting snapshot was 10,511 lines (SHA-256
`3e466ae7…dba4dbc5`); the plan was 14,388 lines when this log was written, with concurrent integrators working. Every
plan change was a targeted Edit. No file was deleted, and no repository other than this plan and this log was written.
ID block: 100–119 for every family, ADR-100…119, BD-600…649 and, per the lead's note, PD-200…219.

## Verification performed (read-only; FACT unless marked [U])

- **asupersync** `9c64d5d890577de8d5ae414adf8250c14bc196bd`.
  - `Cargo.toml`: version 0.7.0, edition 2024, licence `LicenseRef-MIT-OpenAI-Anthropic-Rider`.
  - `src/lib.rs`: `pub use cx::{Cx, Scope}` and `pub use lab::{LabConfig, LabRuntime}` in lines 430–540. This
    rechecks the review's R1.
- **FrankenSim revisions.** `93cb0d8678`, `819d36bd96`, `30e9e625ff`, `3e579e7e03`, `fc82b4ab2e` and HEAD `b21249bd88` all
  resolve in the local clone, and `93cb0d8678` resolves to `93cb0d8678d2dcfe5db39238bd9127cdaa588a76`. The review's R2
  reported "No commit found" for it on GitHub, so that ref needs a clean-clone fetch (§41.7).
- **`crates/fs-la/build.rs`**, byte-identical at `93cb0d8678`, `819d36bd96` and `30e9e625ff`:
  - `add_depgraph_evidence` (`:290-352`) prefers `FRANKENSIM_DEPGRAPH_RECEIPT` over `FRANKENSIM_DEPGRAPH_SALT`. The salt
    is "ONE deliberate development equivalence class, never verified graph evidence". With neither set the build fails
    closed.
  - The fingerprint binds profile, target, target features, rustflags, wrappers, `PATH`, `CARGO_PROFILE_*`,
    `CARGO_FEATURE_*` and the `RUSTC` identity.
  - `src/gemm.rs:65, :73, :92, :101` expose the fingerprint, the graph evidence, the receipt digest and the evidence
    kind.
- **FrankenSim's receipt tool** (`xtask/src/depgraph.rs`):
  - It runs `cargo metadata --locked` and `cargo tree --locked -e normal,build --no-dedupe` with `current_dir(root)`
    (`:1521`, `:1542`), where `root` is `CARGO_WORKSPACE_DIR` or the working directory (`xtask/src/main.rs:8386`).
  - It derives twice and has a verify mode.
  - Schema `fs-la-depgraph-receipt-v1`.
- **FrankenSim numerics.** `fs-math/src/det.rs:8-11` describes empirical ULP budgets against platform libm, and
  `fs-ivl/src/lib.rs:39-59` gives an enclosure without a libm error assumption.
- **FrankenSim JSON parser** (`xtask/src/depgraph.rs`).
  - Before `b46da54755` (2026-09-01), `JsonValue::Bool` had no payload. That commit added `Bool(bool)` and the test
    `json_parser_preserves_boolean_values` (`:2071`), and it is an ancestor of every plan pin.
  - `instrument_claims.rs:24-28` keeps string enums "so the accepted vocabulary stays deterministic and greppable".
- **fastmcp_rust** `83e918637`: `Cargo.toml:44` has `asupersync = { version = "=0.6.2" }`, and the lock resolves 0.6.2.
- **Cargo, empty virtual workspace** (scratch directory, pinned toolchain).
  - `cargo metadata --no-deps` exits 0.
  - A resolving `cargo metadata` exits 101 ("The manifest is virtual, and the workspace has no members").
  - `cargo generate-lockfile` exits 0 and writes `version = 4`.
  - `cargo check --locked` is [U] locally, because the rch shim refuses outside the canonical root. No build was
    needed.
- **fsync.**
  - Linux `fsync(2)` requires a separate directory fsync for the directory entry.
  - Rust std at nightly-2026-08-31 (`sys/fs/unix.rs:1266-1287`) implements `sync_all` and `sync_data` on Apple with
    `fcntl(F_FULLFSYNC)`.
  - `process.rs`: a `Child` has no `Drop` that kills it; `kill` is `SIGKILL`; `CommandExt::process_group` is stable
    since 1.64.
- **macOS 27.0.1 arm64.**
  - `ulimit -v` and `ulimit -m` fail with "Invalid argument".
  - `setrlimit(2)` has no `RLIMIT_AS`, and `RLIMIT_RSS` is advisory.
- **Linux cgroup v2 documentation.** `memory.max` may be exceeded transiently, and the charge stays with the cgroup
  after a process migrates. `cgroup.kill` handles concurrent forks. `pids.max` makes fork fail with `EAGAIN`.
- **Git 2.56.0, scratch repository** (`scratchpad/iar/gittest.sh`).
  - A local `merge --ff-only` ran no pre-push hook; reference-transaction did run.
  - `update-ref` with a stale expected value exits 128, and with the correct one it applies.
  - `-c core.hooksPath=/dev/null` bypasses every hook.
- **DSR and ACFS.**
  - DSR `e58169f330`: the README says "Fallback release infrastructure for when GitHub Actions is throttled". Its
    commands are check, build, release, installer, canary, fallback, watch, repos, config, doctor, status, report,
    prune and version. There is no `ci` command.
  - ACFS `56d82751d9` `AGENTS.md`: "Permanent CI/automation policy: DSR only". This rechecks R5.
- **franken_networkx** `16d42659`: `fnx-algorithms` is 0.4.1, `default = []`, with an unconditional `rayon = "1.10.0"`.
  This rechecks R3.
- **frankenscipy** `86002a08`: `fsci-integrate` depends on fsci-opt, fsci-runtime, fsci-sparse and `nalgebra = "0.35"`,
  with bench features. This rechecks R4.
- **rch workers** are Linux SSH hosts (from the rch configuration; no addresses are recorded in the plan). cgroup v2
  delegation on them is [U] and is OPEN-SUB-100.

## Per-entry dispositions

**AR01 — Applied with correction.**
- *Verification:* macOS, cgroup v2, std process semantics (above).
- *Correction:* the guarantee is stated per platform. On `linux-cgroup2` it is a hard cgroup v2 boundary, on a
  delegated subtree only. On `macos-dev` there is no per-job hard memory cap at all: containment is cooperative, the
  sampled watchdog is detection, and hard-bounded heavy kernels refuse or route to a qualified runner. Whether the rch
  workers qualify is [U].
- *Sections:* §0.4 sentence 9; §0.5 Airlock; §4.1 GOAL-14; §28.4; §37.4 envelopes row; §42.5; §46 header; §46.3;
  §46.6 (new); §50.1 G-SUB-08; §51.1 KILL-SUB-03; §53.1 OPEN-SUB-05 and OPEN-SUB-100; §53.2 OPEN-OWN-02 default; §54.13;
  BD-183; BD-606.
- *New IDs:* ADR-100; G-SUB-100; OPEN-SUB-100; FCHEM-SUB-HOST-UNQUALIFIED; BD-606.

**AR02 — Applied.**
- *Sections:* §46 header units row; §46.2; §46.7 (new); CG5-04; BD-602.
- *New IDs:* ADR-101; G-SUB-101; BD-602.

**AR03 — Adopted as a planned capability.** The per-run RULE 1.1 envelope stays binding.
- *Design:* the campaign path is designed (§46.8) and stays fail-closed until OPEN-OWN-02 rules.
- *Default:* campaigns refuse, and only a dry-run feasibility report runs; OPEN-OWN-02 keeps its deadline (week 1, at
  the latest month 2).
- *Sections:* §46 header retries row; §46.2; §46.8 (new); §53.2 OPEN-OWN-02 expanded; §54.9; §54.13; §56.6 row.
- *New IDs:* ADR-102; G-SUB-102; FCHEM-SUB-CAMPAIGN-UNAPPROVED and -CAMPAIGN-BUDGET.

**AR04 — Applied with correction.**
- *Verification:* the Git hook test, DSR and ACFS (above).
- *Correction:* no `dsr ci` command exists, and DSR calls itself a GitHub Actions fallback. The plan therefore specifies
  and tests its own adapter (`xtask dsr-qualify`), makes DSR the direct path and never uses Actions. How the installed
  `dsr` hosts the adapter is [U] (OPEN-SUB-103). A `reference-transaction` hook could guard updates but is bypassable,
  so the authority is `xtask integrate`'s compare-and-swap.
- *Sections:* §47.5 rows; §47.6 (new); §53.1 OPEN-SUB-12 and OPEN-SUB-103; BD-003; BD-027; BD-603.
- *New IDs:* ADR-103; G-SUB-103; OPEN-SUB-103; BD-603.

**AR05 — Applied, building on I7's fix.**
- *Verification:* the empty-workspace commands above.
- *Is I7's fix complete?* It removes the impossible criterion. BD-003 now requires only `cargo metadata --no-deps`,
  which exits 0 on an empty virtual workspace. The first lock and `--locked` check move to BD-017's xtask and to the
  excluded `tests/admission-smoke/` harness (BD-005).
- *Remaining acceptance points, now added:*
  - Each lock is generated intentionally with `cargo generate-lockfile` (BD-005, BD-017).
  - Later `--locked` runs must leave its BLAKE3 unchanged (`check-stack-lock`).
  - BD-016 records one rehearsal of the week-one procedure from an empty directory on the pinned toolchain.
- *Sections:* BD-005, BD-016, BD-017. No new IDs.

**AR06 — Applied.**
- *Verification:* `fsync(2)`; Rust std `F_FULLFSYNC`.
- *Sections:* §42.5; §42.8 (new); §50.1; §53.1 OPEN-SUB-101; BD-084.
- *New IDs:* ADR-104; G-SUB-104; OPEN-SUB-101; FCHEM-SUB-STORE-UNQUALIFIED.

**AR07 — Applied.**
- *Sections:* §42.5 steps 4–5; §42.8 terminal-state table; CG4-03; BD-607.
- *New IDs:* ADR-105; G-GYM-100; FCHEM-GYM-SALVAGE-UNREGISTERED; PD-200; BD-607.
- *Cross-reference:* salvage defers to the evidence contract (§27.2, I-EP1).

**AR08 — Applied.**
- *Sections:* §42.4 (relative budgets); §43.2 `ItemResult` split into `ScientificResult` and `ExecutionReceipt`; §43.3
  replay; §43.4 G-WK-06; §29.6 G-GYM-14 (canonical semantic response); INV-WK-07 (App. K); BD-077; BD-110; BD-168.
- *New IDs:* ADR-106.

**AR09 — Applied.**
- *Sections:* §43.2 framing; §43.5 ratchet row; §43.6 (new); BD-077; BD-081.
- *New IDs:* ADR-106 (shared with AR08); G-WK-100; FCHEM-WK-SESSION-STALE and -FRAME-LIMIT.

**AR10 — Applied.**
- *Sections:* §45.1 (Exact row, crate table); INV-SUB-12; §45.5 (new); §44.5 contract heading; CG5 group row; CG5-01;
  §49.3 rule 4; App. K G-VV-CG5-01; BD-062; BD-604.
- *New IDs:* ADR-107; BD-604.

**AR11 — Applied.**
- *Verification:* the ρ = 0.9 arithmetic: a coupled variance of 0.2 against 2 independent.
- *Sections:* §45.3; §45.4; §45.6 (new); BD-609.
- *New IDs:* ADR-108; G-GYM-101; FCHEM-GYM-COUPLING-UNDECLARED; BD-609.

**AR12 — Applied with correction.**
- *Verification:* `fs-la/build.rs` and the depgraph tool (above).
- *Correction:* a receipt minted inside FrankenSim's workspace describes FrankenSim's resolved graph, so the worker
  needs one over its own workspace with root `fchem-fsim-worker`. The plan prefers FrankenSim's tool run as a
  Subprocess with `CARGO_WORKSPACE_DIR`, whose foreign-workspace support is [U]. The fallback is a first-party
  `xtask worker-attest` plus UA-100.
- *Sections:* §41.5 toml comments; §41.7 (new); §43.1 salt bullet; §43.4 G-WK-01; BD-079; BD-082.
- *New IDs:* ADR-109; G-WK-101; FCHEM-WK-ATTESTATION; UA-100.

**AR13 — Applied.**
- *Correction to the plan:* rule 1's 4-week and quarterly cadences contradicted "one rev per project". There is now
  one coordinated window, and the quarterly figure is the worker's latest requalification point.
- *Sections:* §41.6 rules 1, 3 and 5; G-SUB-03; BD-605.
- *New IDs:* ADR-109 (shared with AR12); G-SUB-105; BD-605.

**AR14 — Applied.**
- *Verification:* fastmcp is pinned at `=0.6.2`.
- *Sections:* §42.7 (one approved runtime identity per workspace; liveness cases); G-SUB-02; BD-006; BD-019; BD-168.
- *New IDs:* ADR-110; G-SUB-106.

**AR15 — Adopted as a planned capability.**
- *Design:* §47.7, BD-608 and G-CLM-100.
- *The OPEN:* the threat model itself is OPEN-OWN-100 (month 6). Its fail-closed default is cooperative agents: no
  custody claim against the run principal, and `custody: cooperative` labels.
- *Sections:* §29.3 capabilities row; §47.3; §47.7 (new); §27.1 cross-reference; §53.2; §54.13; BD-608.
- *New IDs:* ADR-111; G-CLM-100; OPEN-OWN-100; FCHEM-SUB-PRINCIPAL-DENIED and -CAPABILITY-STALE; BD-608.
- *Cross-reference:* the sealing and blinding rules stay with I-EP1 (§27.1–§27.3, EP-07, EP-24); §47.7 supplies only
  the custody mechanism.

**AR16 — Applied.**
- *Sections:* §43.4 (G-WK-01, G-WK-07, KILL-WK-01); §43.5 BET-02; §50.1; §51.1 KILL-WK-01 and KILL-WK-03; BD-082.
- *New IDs:* ADR-112.

**AR17 — Applied.**
- *Sections:* §45.4 failure row; §54.0 rule 2; §54.2 acceptance; BD-062; BD-063; BD-600.
- *New IDs:* ADR-113; G-VV-100; OPEN-SUB-102; BD-600.

**AR18 — Applied, building on I-A's §54.15, ADR-041 and BD-311.**
- *Design:* the three scorecards are I-A's and are not duplicated. This entry adds the per-task metrics, the
  product-exit rule (a positive, independently scored decision gain is required from M2; freeze-form exits are recorded
  as tooling exits) and the refusal-only planted test.
- *Sections:* §54.0 rule 6; §51.1; §50.4; BD-311.
- *New IDs:* ADR-114; G-PORT-100; KILL-PORT-100.

**AR19 — Applied.**
- *Sections:* §54.0 rule 7 (scope tuple and six statuses); ADR-016.12; §54.4 and §54.10 D-003 rows; KILL-RUNG-01 in
  §51.1 and §54.10; BD-123; BD-175; BD-610.
- *New IDs:* ADR-114 (shared); G-VV-101; G-PORT-101; BD-610.
- *Cross-reference:* consistent with I-A's §54.15 sentence on the PU-series freeze and ADR-041's tranches.

**AR20 — Adopted as a planned capability.**
- *Sections:* §37.6 two-level contract; §43.5 ratchet row; §43.6 capability manifests; BD-184 (level 1); §56.6 M3 row
  (level 2).
- *New IDs:* ADR-115; G-GYM-102; FCHEM-GYM-EXTENSION-GAP. `FCHEM-PROT-NO-ADMITTED-RUNG` keeps its role and carries the
  same contract.

**AR21 — Adopted as a planned capability.**
- *Design:* the existing 193 beads and their edges are kept. The capacity layer covers effort ranges, resource classes
  with the scarce owner, operator, data, maintainer, lab and host resources and the beads that need them, lead times,
  edge kinds and three scenarios.
- *Sections:* §54.0 rule 8; §54.15 cross-reference; §54.16 (new); §47.5; BD-601.
- *New IDs:* ADR-116; G-PORT-102; OPEN-PORT-100; BD-601.

**AR22 — Adopted as a planned capability.**
- *Sections:* §0.7 hygiene rule; §56.7 item 6; §47.5; §50.3; BD-600 (plan compiler with typed outcomes).
- *New IDs:* ADR-117; G-VV-102.

**AR23 — Applied.**
- *Sections:* §44.4 (14-day freeze counts exercised capabilities; LOC diagnostic with `DEBT-nnn` records; KILL-SUB-04 as
  an architecture review; the semantic-ownership boundary for the `fchem-elements` foundation module with pre-approved
  extraction); §44.5; §0.7; G-SUB-06; G-SUB-07; KILL-SUB-04.
- *New IDs:* ADR-118. No crate was added.

**AR24 — Adopted as a planned capability.**
- *Naming:* "replay capsule", not "scientific capsule", to avoid collision with PCM microcapsules.
- *Sections:* §29.2; §29.7 (new; builds on FD-09 fs-package and fs-checker); §46.6 scratch note; §56.6 M3 row.
- *New IDs:* ADR-119; G-GYM-103; FCHEM-GYM-REPLAY-INCOMPLETE.

**AR25 — Applied.**
- *Verification:* fs-math and fs-ivl (above).
- *Sections:* §44.5 transcendentals; §45.5 bound provenance; BD-604.
- *New IDs:* ADR-107 (shared); G-VV-103; FCHEM-CLM-BOUND-UNPROVEN.

**Consistency correction 1 (§49.3 string enums) — Applied with correction.** The plan's stated cause is false at the
pins: the boolean-collapse defect was repaired in `b46da54755`. Rule 5 now records the restriction as a versioned
interop choice with a parser conformance test and a retirement path.

**Consistency correction 2 ("one class per crate"; "all ledger/wire/io Exact") — Applied.**
- *Sections:* §45.1; CG5 group row; CG5-01; §49.3 rule 4; §44.5; App. K.

**Consistency correction 3 (`forbid(unsafe_code)`; trusted boundary) — Applied.**
- *Sections:* §44.5: `forbid` with a documented `deny` fallback; `registries/trusted-boundary.toml`; "ledger empty"
  applies to first-party code only; transitive registry crates are no violation.

**Consistency correction 4 (full commit IDs and fetched blob hashes) — Applied.**
- *Sections:* §41.6 rule 3(b); §41.7 portable-evidence paragraph, recording `93cb0d8678`'s full id.

**Consistency correction 5 (OPEN count off by one) — OPEN.**
- *Fail-closed default:* counts are not edited, per the brief.
- *Resolution:* reconciled by BD-600's first render (G-VV-102), before the M0 exit. §44 states "95 technical OPENs + 14
  owner rulings" (109), while App. K says 110.

## Counts

| Disposition | Entries |
|---|---|
| Applied | 19 |
| Applied with correction | 4 |
| Adopted as capability | 6 |
| OPEN | 1 |

New sections: §29.7, §41.7, §42.8, §43.6, §45.5, §45.6, §46.6, §46.7, §46.8, §47.6, §47.7, §54.16.

New IDs:

| Family | IDs |
|---|---|
| ADR | ADR-100…119 |
| Gates | G-SUB-100…106, G-WK-100…101, G-GYM-100…103, G-CLM-100, G-VV-100…103, G-PORT-100…102 |
| Kill | KILL-PORT-100 |
| OPEN | OPEN-SUB-100…103, OPEN-PORT-100, OPEN-OWN-100 |
| Other | UA-100, PD-200 |
| Beads | BD-600…610 |
| Refusal codes (14) | FCHEM-SUB-HOST-UNQUALIFIED, -CAMPAIGN-UNAPPROVED, -CAMPAIGN-BUDGET, -STORE-UNQUALIFIED, -PRINCIPAL-DENIED, -CAPABILITY-STALE; FCHEM-WK-SESSION-STALE, -FRAME-LIMIT, -ATTESTATION; FCHEM-CLM-BOUND-UNPROVEN; FCHEM-GYM-COUPLING-UNDECLARED, -SALVAGE-UNREGISTERED, -EXTENSION-GAP, -REPLAY-INCOMPLETE |

No new INV, crate or WP. Amended: INV-SUB-12, INV-WK-07, INV-SUB-08's text, and INV-SUB-06's scope (control verbs and
kernels).

## Consolidation notes

1. **Counts left stale on purpose.** The following counts were not edited, as the brief requires:
   - the §50.0 gate totals (21 new gates, and a new G-PORT gate family);
   - the §51.0 kill total (+1);
   - App. K headers: G (+21), KILL (+1), ADR (+20), OPEN (+6), UA (+1), PD (+1), FCHEM (+14);
   - the total of 991;
   - the §53.0 and §44 OPEN summary;
   - the §56.1 graph facts and §56.7's "193 issues".
2. **The bead graph after this entry.**
   - *Beads:* 11 new beads.
   - *Edges added:* 30 edges, all touching a new bead: 19 from new beads to their dependencies, and 11 from existing
     beads to new ones. The latter are BD-027→605, BD-030→602, BD-062→604, BD-063→600, BD-075→601 and 603, BD-123→610,
     and BD-142→606, 607, 608 and 609.
   - *Edges removed:* none.
   - *Branches:* no new bead depends on a worker-gated or D-003-gated bead.
   - *Rerun:* the §56.1 check (topological order, branch projections, "Draws on") should be rerun.
3. **§29.6 uses one gate family per area.** The new GYM, SUB and "CLM numerics" register rows sit beside I-A's GYM
   codes. Check that each code appears exactly once across both tables.
4. **AR18 overlaps I-A.** I-A's §54.15 and the "three scorecards" of ADR-041 overlap ADR-114 rule 6 on purpose. Keep
   both, cross-referenced. I-A owns the scorecards, and I-AR owns the product-exit rule and KILL-PORT-100.
5. **Capacity sections.** §54.16 (I-AR) is the capacity model that §54.15 cites. Its title must not collide if another
   integrator also adds a §54.16.
6. **Custody.** §47.7's custody labels (`custody: cooperative`) should be checked against I-EP1's §27 sealing text and
   permission rules, so that one custody vocabulary is used.
7. **Determinism class names.** §45.5 keeps the six determinism class names as replay-scope tokens. I-D's data types,
   if they add numerical types, should use the same property names (ADR-107).
8. **Remaining "hard cap" wording.** Every "hard cap" mention found at the time of writing is now qualified per host
   class. Text that other integrators add later may still carry the older wording. A final grep for "hard cap" and for
   "byte-identical" in replay contexts should confirm that each one is qualified.
9. **Worker branch.** BD-606's no-runner form and OPEN-SUB-100's default mean M1 may exit with KILL-SUB-03 recorded
   for `macos-dev`. The G-WEDGE-01 record should list that disposition.
