# R7 Fix Integration Log: F-GEM

- **Integrator:** `F-GEM` (Gemini family)
- **Date:** 2026-11-28
- **Scope:** Delivery, the §56 bead graph, `planning/tools/check_beads_dag.py`, and ED-12 (`CrossingForecast`): `R7-cc_8-01` (H), `R7-cc_8-02` (H), `R7-cc_8-03` (H), `R7-cc_8-04` (M), `R7-cc_8-05` (M), `R7-cc_8-06` (M), `R7-cc_8-07` (L), `R7-cc_8-08` (L), `R7-cc_7-01` (H), and `R7-cc_9-01` (M).
- **Files edited:** `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` (targeted exact-string edits only), `planning/tools/check_beads_dag.py`, and this log (`planning/reviews/R7_FIX_F-GEM_LOG.md`). `planning/tools/plan_beads_parse.py` required no change.
- **Verification artifacts (read-only / scratch, nothing deleted):** `$TMPDIR/F-GEM/verify_ed12.py`, `$TMPDIR/F-GEM/run_mutants.py`, `$TMPDIR/F-GEM/check_anchors.py`, and mutated copies `mut_M09_new_source.md`, `mut_M34_dropped_edge.md`, `mut_M35a_bd003_bp.md`, `mut_M35b_bd016_bp.md`.

---

## 1. Findings Disposition Table

| Finding | Severity | Disposition | Plan / Tool Sections Changed | New IDs Minted | Note |
|---|---|---|---|---|---|
| `R7-cc_7-01` | High | Applied with correction | §9.7, §9.8 (`INV-DUR-510`, `G-DUR-510`), §10.2 (residue), §29.6 (DUR row), §50.2 (`G-DUR-510†`), §56.5 (`BD-147`), App. K (`INV-DUR-510`, `PD-480`, `PD-495`, `FCHEM-DUR-PATH-LAW-UNDECLARED`) | `PD-480`, `PD-495` | Unified with `R7-cc_9-01` per Reconciliation Rule 8. Corrected `R7-cc_7-01`'s `PersistentFailure{dwell}` marginal formula so it applies under `DiscreteInspectionOnly` only and gives `[0, 1]` under `ContinuousTimeBridge` with `absorbing = false`, plus added absorbing `PersistentFailure` and missing-next-checkpoint edge cases. Severity call: **High** (see §2.1). |
| `R7-cc_9-01` | Medium | Merged into `R7-cc_7-01` | Same as `R7-cc_7-01` | (`PD-495`, listed above) | All `absorbing: true` requirements (qualified §9.7 opening sentence, exact `p_K` at checkpoint horizons, nondecreasing marginal and zero-recovery joint-law coherence refusals naming the absorbing-flag conflict, `absorbing = false` declaration on arm (a), arm (e) absorbing control + `PD-495`, §29.6 and App. K updates) landed in the unified ED-12 fix. |
| `R7-cc_8-01` | High | Applied with correction | §0.4 items 9 and 16, §46.1, §53.1 (`OPEN-SUB-100†`), §53.2 (`OPEN-OWN-01`), §54.1 row 2, §54.16 (`Default inputs`), §56.2 (`BD-002`, `BD-003`, `BD-016`), App. K (`OPEN-OWN-01`), `planning/tools/check_beads_dag.py` | None | Bound bootstrap build exception to existing `OPEN-OWN-01` (no new owner ruling invented), named rch `rabs-sandbox/src/cgroup_envelope.rs` (verified at `7c79346d`), stated the explicit "neither" branch (`Unavailable`, blocked never failed), closed residue in §0.4 item 9, `OPEN-SUB-100†`, and `BD-002`, tightened §54.16 `Default inputs` wording against stress-scenario defaults, and implemented the M35 build-path disposition checker assertion + negative controls. |
| `R7-cc_8-02` | High | Applied with correction | §29.7, §50.1 (`G-SUB-104†`), §54.16 item 2, §56.1 (edge total `673 → 674`, first dependent `BD-607`), §56.4 (`BD-675`, `BD-607`, `BD-109`, `BD-608`), App. K (`PD-485`, `PD-486`) | `PD-485`, `PD-486` | Added `BD-607 → BD-675` (`science` edge; `WP-20 → WP-21` already in §55.1; chains 7/27/41/51 and WP SCC 35 unchanged; 75/75 projections OK). Split `G-SUB-104` restoration across `BD-675`, `BD-607` (`PD-485`), and `BD-608` (`PD-486`). Updated `BD-109` and §56.1 (`BD-675`'s first dependent is now `BD-607`) and stated explicitly how `BD-109`'s restore-activation fence lifts only once all three pass (recorded at `BD-142`; stays fenced if any is deferred). |
| `R7-cc_8-03` | High | Applied with correction | §42.6, §46.1, §50.1 (`G-SUB-09†`), §54.16 (`Owner's macOS host` row), §56.3 (`BD-029`), §56.4 (`BD-183`, `BD-606`, `BD-607`) | None | Verified asupersync `9c64d5d89` commit message ("not compiled or executed here") and bounded saturation arithmetic (18 × 64 KiB = 1,152 KiB). Split `G-SUB-09` production arms cleanly across `BD-606` (parked-child regression; saturation pool/queue/byte/ambient-default/inline-fallback legs) and `BD-607` (ledger-finalizer, commit, terminal-intent handoff legs), both runnable in-process on `macos-dev`. Cleaned residue in `BD-183`, `G-SUB-09†` `On fail`, and §54.16 `Owner's macOS host`. |
| `R7-cc_8-04` | Medium | Applied | §29.7, §50.1 (`G-SUB-104†`), §56.4 (`BD-675`) | None | Confirmed `rusqlite` is in §41.5 `forbidden_packages` and FD-17 `frankensqlite` stays rev-less until M2. M1 `BD-675` rebuilds the receipt-log query projection with no SQL engine; `BD-150` owns the M2 `fsqlite` index rebuild arm. |
| `R7-cc_8-05` | Medium | Applied with correction | `planning/tools/check_beads_dag.py`, §56.1 (`DESIGN, projection check`), §56.2 (`BD-003`) | None | Added §56.1 sources/sink and per-section/edge-total assertions (closing M09 and M34) plus the `BD-003`/`BD-016` build-path disposition clause assertion (closing M35 from `R7-cc_8-01`). All four mutated-plan controls exit 1 with their intended diagnostics; live plan exits 0 (`ALL OK`). |
| `R7-cc_8-06` | Medium | Applied with correction | §47.6 ("Why" and item 5), §53.1 (`OPEN-SUB-12†`), §56.2 (`BD-003`) | None | Verified real repo is non-bare with `[main]` checked out and GitHub `origin`. Added non-destructive bare-repo transition (`git clone --bare`, `git switch --detach`) and push-only `origin` mirror policy (never fetched into bare `main`, never force-pushed); also aligned §47.6 item 5 residue. |
| `R7-cc_8-07` | Low | Applied | §42.2 (`RuntimeProfile`) | None | Verified all builder methods and docstrings in asupersync `9c64d5d89:src/runtime/builder.rs` (`3102`–`3539`, `5049`). Added the enforcer map distinguishing asupersync-enforced queued bounds from `fchem-runtime` caller-waiting and retained-byte reservations. |
| `R7-cc_8-08` | Low | Applied with correction | §56.2 (`BD-004`) | None | Verified in `/Users/jemanuel/projects/frankensim` that the 4 cited commits plus **6 additional** FACT-cited commits (`6383b27a`, `40fe38f418`, `b21249bd88`, `f3656d0ebd`, `d2a44387`, `08e9195c`) are absent from `origin/main` and all remote refs. Enumerated all 10 in `BD-004`'s pre-pin `git bundle` capture step. |

---

## 2. Verification Evidence and Corrections Made to Proposed Fixes

### 2.1 ED-12 Severity Call and Mathematical Correction (`R7-cc_7-01` + `R7-cc_9-01`)

- **Severity call (Reconciliation Rule 8): High.**
  - `R7-cc_9-01` rated the `absorbing: true` omission as Medium because applying the union bound to absorbing checkpoints fails closed (a wider set or an over-refusal), though failing to reject incoherent absorbing inputs is still a soundness gap.
  - `R7-cc_7-01` identified a strictly worse failure in the same sentence: applying `[max_k p_k, min(1, Σ_k p_k)]` to every `CrossingForecast` emits **false set-valued bounds that exclude the true probability** for reversible `TerminalFailure` (`[0.10, 0.15]` vs true `0.05` on `(0.10, 0.05)`), for non-absorbing `PersistentFailure` spanning two checkpoints (`[0.10, 0.20]` vs independent `0.01` and exclusive `0` on `(0.1, 0.1)`), and for non-absorbing `ContinuousTimeBridge` `FirstCrossing` (`[0.10, 0.15]` vs excursion world `1.0`). No arm of `G-DUR-510` or `BD-147` could fail an implementer who followed §9.7 literally. Because emitting an unsound bound violates the epistemic core, the combined defect is **High**.
- **Correction to `R7-cc_7-01`'s proposed `PersistentFailure{dwell}` formula.**
  - `R7-cc_7-01` proposed `[max_w max(0, Σ_{k∈w} p_k − (|w| − 1)), min(1, Σ_w min_{k∈w} p_k)]` for `PersistentFailure{dwell}` under `absorbing = false` without scoping it to `DiscreteInspectionOnly`.
  - **Counterexample (exact rational verification, `$TMPDIR/F-GEM/verify_ed12.py`):** Let checkpoints be $t_1 = 10, t_2 = 20$, `dwell = 10`, `absorbing = false`, `between_checkpoints = ContinuousTimeBridge`, and marginals $p_1 = p_2 = 0.9$. A world where 90% of units fail on $[9, 11] \cup [19, 21]$ and recover on $(11, 19)$ has $p_1 = p_2 = 9/10$ and true continuous `PersistentFailure{10}` = `0`. The discrete intersection formula yields `[8/10, 9/10]`, **excluding `0`**. Conversely, a world with `dwell < gap` failing wholly between checkpoints has probability `1` with $p_1 = p_2 = 0$.
  - **Fix applied:** Scoped `[max_w max(0, Σ_{k∈w} p_k − (|w| − 1)), min(1, Σ_w min_{k∈w} p_k)]` to `DiscreteInspectionOnly` and set `ContinuousTimeBridge` (`absorbing = false`) to `[0, 1]`. Also completed `absorbing = true` for `PersistentFailure{dwell}` (`p_{k*}` with `k* = max_w min(w)` under `DiscreteInspectionOnly`; `P(F(t_h − dwell))` under `ContinuousTimeBridge`), handled missing `t_{K+1}` (`[p_K, 1]`) and `t_h < t_1` (`[0, p_1]`) under `ContinuousTimeBridge`, qualified §9.7's opening sentence, and fixed §10.2's surviving `else set-valued Fréchet bounds (§9.7)` residue.
  - All rational checks in `$TMPDIR/F-GEM/verify_ed12.py` exited 0 (`ALL EXACT RATIONAL ED-12 CHECKS PASSED`).

### 2.2 Default-Host Build Envelope (`R7-cc_8-01`)

- **Code verification (read-only):** Checked `/Users/jemanuel/projects/remote_compilation_helper` at `7c79346d`. `rabs-sandbox/src/cgroup_envelope.rs` exists (lines 1–40 confirm measured nearest-first cgroup v2 delegation probing and `DelegationRefusal::NoWritableDelegatedRoot` fail-closed refusal), alongside `rabs-wkr/src/root_admission.rs` and `rch-common/src/remote_scoped_launch.rs`.
- **Corrections / residue closures beyond `R7-cc_8-01`'s 8 hunks:**
  1. Updated §0.4 item 9 so it aligns with §0.4 item 16 and §46.1 ("require the early build-runner qualification or OPEN-OWN-01's separately labelled bootstrap build exception, else they are `Unavailable`").
  2. Updated `OPEN-SUB-100†` (§53.1) Default cell to state that substantial builds through rch are `Unavailable` unless `OPEN-OWN-01` grants §46.1's labelled bootstrap build exception.
  3. Updated `BD-002` (§56.2) so the ADR recording `OPEN-OWN-01` explicitly records whether §46.1's bootstrap build exception is granted (with scope, limits, expiry).
  4. Tightened §54.16 `Default inputs` wording so there is no contradiction with the stress scenario ("every OPEN at its fail-closed default"): explicitly notes that base and stress schedules assume `OPEN-OWN-01` approved with either `BD-003`'s qualified boundary or cooperative exception in force in order to evaluate downstream phase feasibility, and with neither (including `OPEN-OWN-01` at its "nothing builds" default) M0's exit is reported blocked on the build path, never as a date.
  5. Implemented `R7-cc_8-01`'s proposed M35 checker assertion in `planning/tools/check_beads_dag.py` (`build_path_issues`), verified with mutated plans `mut_M35a_bd003_bp.md` and `mut_M35b_bd016_bp.md`.

### 2.3 Bead Order, Restore Fence, and Runtime Split (`R7-cc_8-02`, `-03`, `-04`)

- **Ancestry & graph verification (`plan_beads_parse.py`):**
  - Confirmed `BD-029`, `BD-047`, `BD-450`, `BD-075`, `BD-602`, and `BD-084` are all ancestors of `BD-675` (row 101, `WP-21`).
  - Confirmed `BD-029`, `BD-084`, `BD-095`, `BD-602`, and `BD-606` are all ancestors of `BD-607` (row 115, `WP-20`), and `BD-675` is already an ancestor of `BD-608` (row 133, `WP-29`, via `BD-109`) and `BD-142`.
  - Adding `BD-607 → BD-675` stays inside the existing `WP-20 → WP-21` draws-on edge (already induced by `BD-607 → BD-084`). Verified with `check_beads_dag.py`: chains remain `BD-016: 7`, `BD-075: 27`, `BD-142: 41`, `BD-180: 51`; largest WP SCC remains `35` (same 6 WPs outside); 75 of 75 branch projections pass; `ALL OK`.
- **Corrections added:**
  - Updated §56.1's `BD-675` placement bullet from "above its first dependent, BD-109" to "above its first dependent, BD-607 (and BD-109)".
  - Updated `BD-109` and `BD-608` so the restore-activation fence lift is explicit (Reconciliation Rule 13): `BD-109` keeps restore activation fenced until `BD-675`'s base arm and both `BD-607` and `BD-608` extensions pass (recorded at `BD-142`); under `BD-675`'s Deferred form, the fence stays until all three pass.
  - For `R7-cc_8-03`: verified asupersync `9c64d5d89` commit message ("This final code and its integration tests were not compiled or executed here; the RCH build fleet was unavailable") and `src/runtime/builder.rs:5137` (`shutdown_timeout -> bool`), plus arithmetic `(2 + 8 + 8) × 64 KiB = 1,152 KiB` and `2,048 − 18 = 2,030`. Also updated residue in `BD-183` ("Delegate G-SUB-09 production arms to BD-606 and BD-607"), `G-SUB-09†` `On fail` ("record production arms on unavailable host classes `Unavailable`"), and §54.16 `Owner's macOS host` row.
  - For `R7-cc_8-04`: verified `rusqlite` is in §41.5 `forbidden_packages` and FD-17 `frankensqlite` is rev-less until M2 (§41.4, `BD-004`).

### 2.4 Bare-Repository Transition, Enforcer Map, and Local-Only FrankenSim Commits (`R7-cc_8-06`, `-07`, `-08`)

- **`R7-cc_8-06`:** Verified `git -C /Users/jemanuel/projects/franken_chemistry remote -v` (`origin https://github.com/Dicklesworthstone/franken_chemistry.git`) and `git worktree list` (`[main]` checked out, non-bare). Also cleaned §47.6 item 5 residue ("local-only configuration" → "the local authority never assumes one, and any existing GitHub `origin` stays a push-only publication mirror").
- **`R7-cc_8-07`:** Verified every method and line in `/Users/jemanuel/projects/asupersync` at `9c64d5d89:src/runtime/builder.rs`: `spawn_admission` (3102), `global_queue_limit` (3154), `blocking_threads` (3199; doc 3194–3196: default `(0, 512)`, `(0, 0)` runs inline), `blocking_admission_policy` (3238; doc 3223–3236: unbounded default, counts pending queued jobs only excluding running jobs and callers waiting to submit, `Forbidden` admits nothing and starts no thread), `trace_storage_profile` (3336), `storage_bounds` (3349), `root_region_limits` (3539), and `Runtime::config` (5049).
- **`R7-cc_8-08` (correction — 6 extra commits found):** Re-verified all 4 commits named by `cc_8` (`fc82b4ab2e`, `819d36bd96`, `3e579e7e03`, `93cb0d8678`) in `/Users/jemanuel/projects/frankensim`: all 4 resolve locally, none is an ancestor of `origin/main` or `origin/master`, and `git branch -r --contains` is empty (`origin/main...main` count `411 180`). A full-plan scan of all 7–40-hex tokens against `/Users/jemanuel/projects/frankensim` found **6 more** local-only commits cited as FACT/evidence in the plan: `6383b27a` (seed-v1 874 packs, MOR cutoff), `40fe38f418` (`Cargo.lock`/`constellation.lock`), `b21249bd88` (`ViscoHyperelastic` FACT, UA-51), `f3656d0ebd` (App. H foundation ledger), `d2a44387` (E082 `Cargo.lock`), and `08e9195c` (E057). Verified `git branch -r --contains` is empty for all 6. Included all 10 in `BD-004`'s parenthetical.

---

## 3. Decidability Statements (Every Added or Changed Test)

1. **`G-DUR-510` arm (e) — Non-absorbing scoped marginal bounds (`PD-480`; §9.7, §9.8, §50.2, `BD-147`)**
   - **(i) Defect input & computed failing outcome:** `PD-480` applies the Fréchet union bound `[max_k p_k, min(1, Σ_k p_k)]` unconditionally (or applies the discrete intersection bound to continuous-time `PersistentFailure`): on `absorbing = false` marginals `(0.10, 0.05)` it emits `[0.10, 0.15]` for `TerminalFailure` at `t_2` (excluding true `0.05`) and `[0.10, 0.15]` for `ContinuousTimeBridge` `FirstCrossing` (excluding the planted inter-checkpoint excursion world at `1.0`); on `(0.1, 0.1)` it emits `[0.10, 0.20]` for discrete `PersistentFailure` spanning both checkpoints (excluding independent `0.01` and exclusive `0`); on `(0.9, 0.9)` with `dwell = 10` and `ContinuousTimeBridge` it emits `[0.80, 0.90]` (excluding `0` for failure on `[9, 11] ∪ [19, 21]`).
   - **(ii) Honest input & computed passing outcome:** Exact rational outputs (`$TMPDIR/F-GEM/verify_ed12.py`): with `absorbing = false` and `(0.10, 0.05)`, `TerminalFailure` at `t_2` = `0.05`, `FirstCrossing` = `[0.10, 0.15]` (`DiscreteInspectionOnly`) and `[0.10, 1]` (`ContinuousTimeBridge`, enclosing `1.0`); with `(0.1, 0.1)`, `PersistentFailure` spanning both checkpoints = `[0, 0.10]` (`DiscreteInspectionOnly`, enclosing `0.10`, `0.01`, `0`) and `[0, 1]` (`ContinuousTimeBridge`, enclosing `0` on the `(0.9, 0.9)` recovery world).
   - **(iii) Decision rule:** Exact match (tolerance `1e-12` in binary64, exact in rational) to each declared `(event, between_checkpoints, absorbing)` bound, every planted coherent world's probability contained in the reported bound, and `PD-480` fails on every excluded truth above.

2. **`G-DUR-510` arm (e) — Absorbing coherence & exact checkpoint evaluation (`PD-495`; §9.7, §9.8, §50.2, `BD-147`)**
   - **(i) Defect input & computed failing outcome:** `PD-495` ignores `absorbing = true` coherence: accepts decreasing marginals `(0.2, 0.1)` (where `p_1 > p_2`, implying recovery probability ≥ `0.1`), or accepts the independent (`P(F_1 ∩ F_2) = 0.01`, recovery `0.09`) or mutually exclusive (`P(F_1 ∩ F_2) = 0`, recovery `0.10`) joint laws on `(0.1, 0.1)` without refusal, or refuses coherent `(0.1, 0.1)` as undeclared.
   - **(ii) Honest input & computed passing outcome:** Declared `absorbing = true`: `(0.1, 0.1)` returns the exact point `0.10` with `FirstCrossing = TerminalFailure = PersistentFailure(Discrete)` and zero refusal; `(0.10, 0.25)` between checkpoints under `ContinuousTimeBridge` returns `[0.10, 0.25]`; decreasing marginals `(0.2, 0.1)` and the independent and mutually exclusive joint laws each refuse `FCHEM-DUR-PATH-LAW-UNDECLARED` naming the absorbing-flag conflict.
   - **(iii) Decision rule:** Exact point `0.10` (within `1e-12`) with no refusal on `(0.1, 0.1)`, `[0.10, 0.25]` between checkpoints, and deterministic refusal code `FCHEM-DUR-PATH-LAW-UNDECLARED` with absorbing-conflict reason on all three incoherent inputs; accepting any of the three fails (`PD-495`).

3. **`G-SUB-100` build arm & build-path disposition (`R7-cc_8-01`; §46.1, `BD-003`, `BD-016`)**
   - **(i) Defect input & computed failing outcome:** (a) Two 70 MiB build-script descendants under a 128 MiB request total `140 MiB > 128 MiB` and must be contained; (b) an unqualified path that dispatches a substantial build without either a qualified boundary or `OPEN-OWN-01`'s cooperative exception emits `> 0` script-start markers instead of recording `Unavailable` before dispatch; (c) a receipt labelled `build-containment: cooperative-exception` offered to satisfy hard-envelope qualification is accepted instead of refused.
   - **(ii) Honest input & computed passing outcome:** (a) On a delegated cgroup v2 runner (trying `rch` `rabs-sandbox/src/cgroup_envelope.rs` first), a 60 MiB honest build exits 0 with enforced hard-limit receipt; (b) under `OPEN-OWN-01`'s granted cooperative exception, builds run under `jobs = 8`, test threads ≤ 8, timeout 3600 s with receipt label `build-containment: cooperative-exception` and never satisfy hard qualification; (c) with neither permission, `BD-003` emits 0 script-start markers and records `Unavailable`, and `BD-016` records that every M0 build bead is blocked, never failed.
   - **(iii) Decision rule:** Unqualified unpermitted dispatch must produce `0` script-start markers and status `Unavailable`; cooperative-exception receipts must fail hard-envelope admission; qualified 140 MiB > 128 MiB defect must fail containment and 60 MiB honest build must exit 0.

4. **`G-SUB-104` restoration arm — Base store-level arm with SQL-free M1 projection (`R7-cc_8-02` & `R7-cc_8-04`; §29.7, §50.1, `BD-675`)**
   - **(i) Defect input & computed failing outcome:** (a) A restore fixture withholding a required blob or supplying a stale checkpoint without its retained post-checkpoint charge/revocation continuation activates a store instead of refusing `FCHEM-SUB-STORE-RESTORE-INCOMPLETE`; (b) an M1 implementation linking `rusqlite` or rev-less `FD-17` fails `check-stack-lock` / forbidden-packages (§41.5).
   - **(ii) Honest input & computed passing outcome:** Checkpointing a qualified multi-record ledger (withdrawn allocator grant, spent campaign-budget fixture from `BD-602`, withdrawn admission from `BD-047`/`BD-450`, consumed §42.8 command nonce from `BD-084`), journalling a post-checkpoint charge and revocation, and restoring via `fchem store restore --verify` with the verified continuation reproduces all committed queries, digests, accounting, and the SQL-free receipt-log projection byte-identically, keeping restore activation fenced in `BD-109` until `BD-607` and `BD-608` pass.
   - **(iii) Decision rule:** Zero query/digest/accounting delta on honest restore with zero SQL engine dependencies at M1; deterministic `FCHEM-SUB-STORE-RESTORE-INCOMPLETE` naming the missing closure or continuation on both defect inputs.

5. **`G-SUB-104` restoration arm — Intent-restore extension (`PD-485`; `R7-cc_8-02`; §29.7, §50.1, `BD-607`)**
   - **(i) Defect input & computed failing outcome:** `PD-485` restores a checkpointed store containing a committed intent and an active pre-commit intent, and either re-dispatches the committed intent (dispatch count = 2, free retry) or drops the active intent (reconciled count = 0).
   - **(ii) Honest input & computed passing outcome:** Checkpointing with one committed intent and one active intent, then restoring through `BD-675`'s `fchem store restore --verify`, reconciles the active intent exactly once (`reconciled = 1`) with zero re-dispatch of the committed intent (`redispatch = 0`, zero free retries).
   - **(iii) Decision rule:** Pass iff `reconciled == 1` and `redispatch == 0` and lineage charge matches the single intent; `PD-485` (`redispatch >= 1` or `reconciled == 0`) fails.

6. **`G-SUB-104` restoration arm — Capability-nonce restore extension (`PD-486`; `R7-cc_8-02`; §29.7, §50.1, `BD-608`)**
   - **(i) Defect input & computed failing outcome:** `PD-486` restores a `BD-675` checkpoint and accepts a replayed capability whose nonce was consumed before the checkpoint, or accepts a capability revoked in the post-checkpoint journal continuation (exit/status `Accepted` instead of `FCHEM-SUB-CAPABILITY-STALE` / `FCHEM-SUB-PRINCIPAL-DENIED`).
   - **(ii) Honest input & computed passing outcome:** After restoring the checkpoint with its verified continuation, presenting the pre-checkpoint consumed capability refuses `FCHEM-SUB-CAPABILITY-STALE` and presenting the post-checkpoint revoked capability refuses under §47.7 rule 2, while a fresh valid capability succeeds.
   - **(iii) Decision rule:** Pass iff consumed-nonce replay and post-checkpoint-revoked capability are both deterministically refused (`accepted == 0`) and fresh valid capability passes; `PD-486` (`accepted >= 1`) fails.

7. **`G-SUB-09` production runtime arms — Split across `BD-606` and `BD-607`, runnable on `macos-dev` (`R7-cc_8-03`; §42.6, §46.1, §50.1, `BD-029`, `BD-606`, `BD-607`)**
   - **(i) Defect input & computed failing outcome:** (a) In `BD-606` (`macos-dev` and every host class running the production runtime): the planted pre-fix asupersync parking behaviour (`9c64d5d89` reverted) hangs/fails `shutdown_timeout` (`returns false`) on a current-thread root joining parked children; submitting 2,048 × 64 KiB blocking jobs without caller-waiting/byte reservation retains `> 1,152 KiB` (up to `131,072 KiB`) or drops excess jobs instead of backpressuring/refusing `2,030` excess jobs; an ambient-default or `(0, 0)` inline-fallback profile is admitted instead of refused. (b) In `BD-607`: the planted pre-fix parking behaviour fails to reap and commit an in-flight ledger handoff on the healthy case, or saturated ordinary-pool cancellation misses its declared terminal-intent handoff deadline.
   - **(ii) Honest input & computed passing outcome:** (a) `BD-606` on `macos-dev` (and every production-runtime host class): parked-child regression returns `true` with zero concealed descendants; saturation fixture holds `≤ 18 × 64 = 1,152 KiB` retained bytes with `2,030` excess jobs backpressured or refused; ambient-default and `(0, 0)` inline-fallback profiles are refused at admission. (b) `BD-607`: healthy parked root with in-flight ledger handoff reaps and commits (stalled case enters `FinalizationPending`); saturated-pool cancellation hands off terminal intents within the declared deadline.
   - **(iii) Decision rule:** Pass iff every honest leg meets its exact bound (`retained_bytes ≤ 1,152 KiB`, `concealed_descendants == 0`, healthy commit succeeds, terminal-intent handoff within deadline, ambient/inline profiles refused) AND every planted defect fails its respective leg, executed on every host class that runs the production runtime (`macos-dev` included, never `Unavailable` there).

8. **`planning/tools/check_beads_dag.py` R7 assertions (`R7-cc_8-05` + `R7-cc_8-01`; §56.1, `BD-003`)**
   - **(i) Defect inputs & computed failing outcomes (mutated-plan runs, `$TMPDIR/F-GEM/run_mutants.py`):**
     - `mut_M09_new_source.md` (`BD-675` `Depends on` emptied to `—`): exits `1` with `FAIL sources/sinks differ from §56.1: computed ['BD-001', 'BD-013', 'BD-675'] / ['BD-180']` and `FAIL bead/edge totals differ from §56.1: computed 258 {'56.2': 17, '56.3': 72, '56.4': 95, '56.5': 74} 673`.
     - `mut_M34_dropped_edge.md` (redundant edge `BD-109 → BD-084` dropped while §56.1 says `674`): exits `1` with `FAIL bead/edge totals differ from §56.1: computed 258 {'56.2': 17, '56.3': 72, '56.4': 95, '56.5': 74} 673`.
     - `mut_M35a_bd003_bp.md` (`BD-003` build-path disposition clause removed): exits `1` with `FAIL build-path disposition clause missing in: ['BD-003']`.
     - `mut_M35b_bd016_bp.md` (`BD-016` build-path disposition clause removed): exits `1` with `FAIL build-path disposition clause missing in: ['BD-016']`.
   - **(ii) Honest input & computed passing outcome:** `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` exits `0` with `beads 258 edges 674 badcols []`, `sources ['BD-001', 'BD-013'] | sinks ['BD-180']`, `Projections: 75 of 75 OK`, both R7 in-memory controls refused, and `ALL OK`.
   - **(iii) Decision rule:** Exit `0` with `ALL OK` on the real plan; exit `1` with the named `FAIL` diagnostic on each mutated plan.

9. **`G-SUB-103` bare-repository transition and push-only `origin` mirror (`R7-cc_8-06`; §47.6, `OPEN-SUB-12†`, `BD-003`)**
   - **(i) Defect input & computed failing outcome:** Targeting a non-bare repository or a checkout with `main` attached (the current layout before transition), or attempting to fetch from `origin` into bare `main` or force-push on mirror divergence, is refused before any ref update.
   - **(ii) Honest input & computed passing outcome:** Creating the bare repository outside every checkout and DSR Git root by `git clone --bare`, detaching `~/projects/franken_chemistry` (`git switch --detach`), fetching `main` only from the bare repository, and fast-forward pushing bare `main` to `origin` after CAS (recording non-fast-forward rejection as mirror divergence without force) succeeds.
   - **(iii) Decision rule:** Pass iff `xtask integrate` refuses non-bare targets and attached-`main` worktrees (`exit != 0`, zero files modified) and advances bare `main` cleanly after transition with zero force-pushes or fetches from `origin` into bare `main`.

10. **`G-SUB-01` pre-pin authorized `git bundle` capture (`R7-cc_8-08`; `BD-004`)**
    - **(i) Defect input & computed failing outcome:** Reconstructing any of the 10 local-only FACT FrankenSim commits (`fc82b4ab2e`, `819d36bd96`, `3e579e7e03`, `93cb0d8678`, `6383b27a`, `40fe38f418`, `b21249bd88`, `f3656d0ebd`, `d2a44387`, `08e9195c`) from `origin` alone fails (`Unavailable` under §41.7, verified `origin/main=False`, `remote_branches=''` for all 10).
    - **(ii) Honest input & computed passing outcome:** Writing the authorized `git bundle` containing all 10 commits before choosing pins and recording its digest in the §41.7 source record allows exact commit/tree reconstruction from the bundle in an empty repo without touching the local clone.
    - **(iii) Decision rule:** Pass iff every FACT-cited revision missing from `origin` resolves to its exact 40-hex commit from the recorded bundle whose digest matches the §41.7 source record; missing revision or digest mismatch refuses.

---

## 4. Counts Affected (For C-R7 Consolidation)

- **§56.1 dependency edge count:** `673 → 674` (updated in §56.1 so `check_beads_dag.py` exits 0; §0.6.1 R7 row should record `edges 673 → 674`, `beads 258` unchanged; chains `7, 27, 41, 51` and WP SCC `35` unchanged).
- **App. K `PD-*` count:** `+4` (`PD-480`, `PD-485`, `PD-486`, `PD-495` added in App. K; header total and App. K grand total left untouched for C-R7 recount).
- **All other registers (§50 gates, §51 kills, §53 OPENs, §29.6 refusal codes, App. J ADRs, §56 bead count):** `+0` net new IDs (existing rows updated in place; no summary-count headers modified).

---

## 5. Checker Runs and Verification Summary

- `python3 -I planning/tools/check_beads_dag.py COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` → `exit=0`, `beads 258 edges 674 badcols []`, `kahn visited 258 of 258 (cycle-free)`, `sources ['BD-001', 'BD-013'] | sinks ['BD-180']`, `Projections: 75 of 75 OK`, `largest WP SCC 35`, `ALL OK`.
- `python3 -I planning/tools/check_plan_ids.py COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` → `exit=0`, `defined=1826 referenced=1753 undefined=21 dup_in_K=0`, `beads=258 edges=674 unknown_deps=[]`, `cycles=0`, `topo_order_violations=0` (all 21 `UNDEF` are the known provenance aliases).
- `python3 -I planning/tools/plan_beads_parse.py COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` → `exit=0`, `beads 258 edges 674 badcols []`.
- `python3 -I docs/delivery/import_beads.py --help` → `exit=0` (importer loads cleanly).
- `python3 -I planning/tools/r3x_coverage.py ...` → `exit=0`, `entries=99`, `no disposition=0`, `no R3X citation=0`.
- `python3 -I planning/tools/r6x_coverage.py ...` → `exit=0`, `items=80`, `no disposition=0`, `no R6X citation=0`.
- Code fences balanced: `116` fence lines (`even: True`).
- Anchor presence/absence check (`$TMPDIR/F-GEM/check_anchors.py`): `48/48` new anchors present once, `10/10` replaced strings absent.
- Refusal-code hygiene (Rule 15): Every refusal added or edited uses a canonical `FCHEM-<AREA>-<CODE>` name from §29.6 (`FCHEM-DUR-PATH-LAW-UNDECLARED`, `FCHEM-SUB-HOST-UNQUALIFIED`, `FCHEM-SUB-STORE-RESTORE-INCOMPLETE`, `FCHEM-SUB-CAPABILITY-STALE`), never a retired numeric alias.

---

## 6. Cross-Integrator Notes

- **F-STAT (App. A Glossary `CrossingForecast` row, `R7-cc_7-11`):** Checked the newly added glossary row at App. A (`CrossingForecast`: "checkpoint marginals alone give only the bound §9.7 assigns to that declaration (§9.7)"). It is already consistent with F-GEM's updated §9.7; if C-R7 polishes it, changing "the bound" to "the exact value or bound" would make the exact checkpoint-horizon cases (`TerminalFailure` at `t_K`, coherent absorbing `p_K`) even crisper. Left untouched by F-GEM because F-STAT owns App. A glossary additions.
- **F-GOV (§54.16 item 3, `R7-agy_2-08`):** F-GEM edited only §54.16 item 2 (`BD-607 → BD-675`), the `Owner's macOS host` resource row, and `Default inputs`, leaving §54.16 item 3 (`BD-300…BD-610`), §56.0, §56.6, and §56.7 untouched for F-GOV and C-R7.
- **`AGENTS.md` (repo root, outside F-GEM's write list):** `AGENTS.md` RULE 1.1 currently says the envelope "is enforced by cooperative and sampled caps everywhere, and as a hard limit only by the OS execution boundary of a qualified host class", which now aligns with §46.1's `OPEN-OWN-01` cooperative bootstrap build exception; `BD-003` owns updating `AGENTS.md` to match the final `OPEN-OWN-01`/`OPEN-OWN-02` dispositions.

PASS R7-FIX F-GEM DONE

---

## Final re-verification

- **Read-only content verification script:** `/var/folders/vt/n2xyn_s51b97_j3yh2qbqcnc0000gn/T/F-GEM/reverify_f_gem.py`
  ```text
  PLAN_NEW: 65 checked | PLAN_OLD: 47 checked
  TOOL_NEW: 7 checked | TOOL_OLD: 1 checked
  errors: 0
  REVERIFY F-GEM: ALL OK
  ```
- **Re-run of `python3 -I planning/tools/check_beads_dag.py COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` (exit 0):**
  ```text
  R7 negative controls:
    BD-003 build-path disposition clause removed: ['BD-003'] -> refused
    BD-016 build-path disposition clause removed: ['BD-016'] -> refused

  §55.1 WPs 41 | draws-on mismatches (wp, listed-only, derived-only):
  WPs without beads [] | bead WPs unknown []
  BD ids cited in Part IX but missing []
  largest WP SCC 35 outside ['WP-04', 'WP-15', 'WP-16', 'WP-21', 'WP-39', 'WP-41']

  ALL OK
  ```
- **Re-run of mutated-plan negative controls (`/var/folders/vt/n2xyn_s51b97_j3yh2qbqcnc0000gn/T/F-GEM/run_mutants.py`, exit 0):**
  ```text
  M09_new_source: exit=1 ok=True fails=["FAIL sources/sinks differ from §56.1: computed ['BD-001', 'BD-013', 'BD-675'] / ['BD-180']", "FAIL bead/edge totals differ from §56.1: computed 258 {'56.2': 17, '56.3': 72, '56.4': 95, '56.5': 74} 673"]
  M34_dropped_edge: exit=1 ok=True fails=["FAIL bead/edge totals differ from §56.1: computed 258 {'56.2': 17, '56.3': 72, '56.4': 95, '56.5': 74} 673"]
  M35a_bd003_build_path: exit=1 ok=True fails=["FAIL build-path disposition clause missing in: ['BD-003']"]
  M35b_bd016_build_path: exit=1 ok=True fails=["FAIL build-path disposition clause missing in: ['BD-016']"]
  REAL_PLAN: exit=0 tail='ALL OK'
  ALL MUTATED-PLAN NEGATIVE CONTROLS PASSED
  ```
- **Reapplied hunks:** 0 (all 65 plan edits and 7 `check_beads_dag.py` edits intact; 0 replaced strings surviving; 0 files deleted).

PASS R7-FIX F-GEM REVERIFIED
