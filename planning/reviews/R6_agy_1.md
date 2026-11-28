# Plan Review Round R6 — agy_1

- **Marching order:** `planning/brenner/intake/MO-07-plan-review-R6.md` (`agy_1` focus row)
- **Plan reviewed:** `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` (15,206 lines; SHA-256 `e77a9130a7443aeeb13d5fbc7068c8dd3acd36af49ae24615936ecdfb801b223`; byte-identical to `planning/reviews/snapshots/PLAN_R5.md` via `cmp -s`)
- **Tools audited:** `planning/tools/check_beads_dag.py` (551 lines; SHA-256 `56232cb3c8ce9150dd8344e4ad86aa5167d2ce1db8c7a9fe8694a783dfc203cf`), `planning/tools/plan_beads_parse.py` (58 lines; SHA-256 `7a5521fc32f245fe076fb84e86dcc5167d6fe8f776e64466beef9cdac2b71202`)
- **Pinned sibling repositories inspected read-only (`git show`):**
  - `frankensim@819d36bd96` (`819d36bd96a13087f08802f16c4de0148db36554`)
  - `asupersync@9c64d5d890`
  - `frankenscipy@f16c708bc` (and `44c93c16bd`)
  - `franken_networkx@ab73033517`
  - `fastmcp_rust@83e918637`
  - `doodlestein_self_releaser@e58169f330` (`e58169f330499c1e3c9240386780268ce8204107`)
- **Baseline checker runs (all exit 0):**
  - `python3 -I planning/tools/check_plan_ids.py COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`: `defined=1708 referenced=1632 undefined=21 dup_in_K=0`, `beads=257 edges=667 cycles=0 topo_order_violations=0`.
  - `python3 -I planning/tools/check_beads_dag.py COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`: `beads 257 edges 667 badcols []`, `Projections: 75 of 75 OK`, 29/29 negative controls refused, `ALL OK`.
  - `python3 -I planning/tools/r3x_coverage.py planning/reviews/R3X_deep_review_external.md COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md planning/reviews`: 99 entries, 0 missing dispositions or citations.

---

## 1. Verdict

**NOT STEADY** — **3 High, 3 Medium, 1 Low** findings (7 total).

R5's delivery fixes were well-executed and resolved the R5 M1 no-runner deadlock, `KILL-WK-03` / `G-WK-07` coherence, `a-star-check` isolation, dev-closure licence checking, and the R5 bead-checker exit-code and clause-parsing bugs. However, walking §56 from commit 1 under the default hosts (`OPEN-SUB-100` / `OPEN-SUB-170` defaults: no qualified Linux runner) and auditing the R5 DSR and bead-checker edits against pinned upstream code uncovered **three High structural defects** that prevent declaring steady state:

1. **Unsatisfiable M2 worker-backed `Done when` on the default no-runner path (`R6-agy_1-01`):** R5 added no-runner forms to every M1 bead that invokes the worker, but left M2's `BD-187` (J-A-04 compression-set M2 stage, `PROT-CS-03`) unconditionally demanding worker-backed (`visco`, §38.2 row 8, §38.6) physical scoring on MVC-1 beside NULL-0/1 with **no `KILL-WK-03` or `No-runner` form**, while §56.1 (`L11899`) explicitly asserts *"BD-187 changes form only under the widest freeze"*. `BD-187` is live on `NR`, `NRh+WK0`, `WK0`, and `WK1` (and is a fallback producer for `BD-177`), creating an unresolvable contradiction with `§43.4` (`FCHEM-WK-NOT-ADMITTED`), `§46.1`, and `INV-PROT-01`.
2. **Broken DSR clean-worktree wiring and dirty-worktree candidate-binding bypass (`R6-agy_1-02`):** In `BD-603` / `§47.6`, `xtask dsr-qualify` exports `<candidate>` into a clean worktree and runs `cargo xtask ci`, which fails on run 1 because `.deps/` is gitignored (`BD-003`) yet checked on every CI run by `check-stack-lock` (`BD-020`, `BD-605`), and `.cargo/config.toml` never defines `[alias] xtask = "run --package xtask --locked --"`. Worse, against `doodlestein_self_releaser@e58169f330:src/quality_gates.sh:172-204, :766-770`, DSR accepts a `--work-dir` that is **already dirty** (e.g., modified `xtask/src/`) whenever `source_before == source_after`; because `§47.6` joins `receipt.json` and `qualification.json` solely by matching Git `HEAD`, `xtask integrate` as specified accepts a passing DSR receipt produced by dirty/tampered adapter code.
3. **Execution-boundary deadlock between `BD-183` and `BD-606`, plus missing host-qualification edges (`R6-agy_1-03`):** `BD-183` (`Depends on: BD-075, BD-030`) requires executing `G-SUB-08`'s 20 GiB arm *"on a qualified host class only"* (whose boundary `BD-606` builds and qualifies), while `BD-606` depends on `BD-183` (`BD-606 → BD-183`) and has **only `BD-142`** as a successor (`succ['BD-606'] == ['BD-142']`). Consequently, `BD-081` is not ordered after `BD-606` (contradicting `OPEN-SUB-100`'s *"before BD-081's first worker spawn (BD-606)"*), and neither `BD-120` nor `BD-189` descends from `BD-183` or `BD-606` (contradicting `OPEN-SUB-100` and leaving `BD-119 → BD-188 → BD-189` ready in M0 before `BD-075`).

All seven findings have local, mechanically verified fixes requiring zero new IDs; our in-memory simulation confirms the proposed DAG fixes preserve all four longest chains (7 / 27 / 41 / 51), produce zero `§55.1` Draws-on drift, and pass 75/75 projections and 29/29 negative controls.

---

## 2. Findings Table

| ID | Severity | Section | Problem | Fix |
|---|---|---|---|---|
| `R6-agy_1-01` | **High** | `§56.5 BD-187`, `§56.1`, `§56.7`, `§54.4`, `§56.2 BD-016`, `§56.4 BD-082`, `check_beads_dag.py` | `BD-187` is live on `NR`, `NRh+WK0`, `WK0`, and `WK1` and unconditionally demands worker-backed (`visco`) physical compression-set scoring on MVC-1 (`PROT-CS-03`) beside NULL-0/1 with no `KILL-WK-03` or `No-runner` form (`§56.1` L11899 explicitly denies any alternate form outside widest D-003), contradicting `§43.4`, `§46.1`, and `INV-PROT-01`. | Add explicit `**KILL-WK-03 form**` and `**No-runner form**` clauses to `BD-187` (physical stage refuses `FCHEM-WK-NOT-ADMITTED`, live physical scoring deferred as `Unavailable` under no-runner, chemical/strain-domain/moisture refusals and `PROT-CS-03` card checks still run); update `§56.1`, `§56.7`, `§54.4`, `BD-016`, `BD-082`, and `check_beads_dag.py` (`BD-016`, `BD-183`, `BD-082` are already ancestors of `BD-187`, so zero new edges). |
| `R6-agy_1-02` | **High** | `§47.6`, `§53.1 OPEN-SUB-103`, `§56.3 BD-603`, `§44.1`, `§56.2 BD-003`, `§56.3 BD-017` | (1) `xtask dsr-qualify` exports `<candidate>` into a clean worktree and runs `cargo xtask ci`, which fails on run 1 because gitignored `.deps/` is absent while `check-stack-lock` (`BD-020`, `BD-605`) checks `.deps/` on every CI run. (2) Against `doodlestein_self_releaser@e58169f330:src/quality_gates.sh:172-204, :766-770`, DSR allows pre-existing dirty `--work-dir` when `source_before == source_after`; `§47.6`'s HEAD-only join fails to verify `dirt_sha` and `lock_sha` against `<candidate>`'s clean tree, allowing tampered `xtask` code to pass integration. (3) `.cargo/config.toml` omits `[alias] xtask = "run --package xtask --locked --"` and `§47.6` omits outer `--work-dir` rch-eligibility. | Materialize clean `.deps/` checkouts inside `dsr-qualify`'s exported worktree from `<candidate>`'s `franken-stack.lock` and `upstream.lock` (never symlink a mutable tree); require `xtask integrate` to verify DSR's `receipt.json` completely (`status == "passed"`, `dry_run == false`, `skipped == false`, `source_before == source_after`, clean-commit `dirt_sha` and `lock_sha` recomputed for `<candidate>`, `checks[].log_sha256`, and `run_dir` containing `qualification.json`); add `[alias] xtask = "run --package xtask --locked --"` at `BD-017` and note rch-eligibility of `--work-dir`. |
| `R6-agy_1-03` | **High** | `§56.4 BD-183`, `BD-606`, `BD-081`, `BD-120`, `§56.5 BD-189`, `§56.1`, `§54.16` | (1) `BD-183` requires running `G-SUB-08`'s 20 GiB arm on a qualified host class (whose `linux-cgroup2` boundary and `registries/host-classes.toml` live in `BD-606`), while `BD-606` depends on `BD-183` — circular on any qualified runner. (2) `succ['BD-606'] == ['BD-142']` only: `BD-081` omits `BD-606` (contradicting `OPEN-SUB-100`: *"before BD-081's first worker spawn (BD-606)"*). (3) Neither `BD-120` nor `BD-189` descends from `BD-183` or `BD-606` (contradicting `OPEN-SUB-100`; `BD-119 → BD-188 → BD-189` is ready in M0). | Move `G-SUB-08`'s full-size 20 GiB `linux-cgroup2` arm into `BD-606` (leaving `BD-183` owning the watchdog, process-group kill, `macos-dev` scaled arms, `G-SUB-09`, and the no-runner host-availability record); add `BD-606` to the dependencies of `BD-081`, `BD-120`, and `BD-189` (+3 edges: 667 → 670; chains 7/27/41/51 and `§55.1` unchanged). |
| `R6-agy_1-04` | **Medium** | `§44.5`, `§56.3 BD-026` | `registries/trusted-boundary.toml` omits `br` (spawned by `BD-605` `xtask upstream-audit` with a planted `br create` test), `cargo` (spawned as `Command::new("cargo")` across `xtask` through the rch shim), FrankenSim's hash-pinned `BD-181` `xtask` binary (`BD-052`, `BD-079`, `BD-127`), and dev-only `frankenlab` (`§41.3`), tripping `BD-026`'s own undeclared-tool lint. | Declare `br` and `cargo` in `registries/trusted-boundary.toml`'s OS/suite CLI tools (`§44.5`, `BD-026`) and explicitly include hash-pinned companion binaries from admitted FD/upstream checkouts (FrankenSim's `BD-181` `xtask` binary and dev-only `frankenlab`). |
| `R6-agy_1-05` | **Medium** | `planning/tools/check_beads_dag.py`, `planning/tools/plan_beads_parse.py`, `§56.1`, `§56.2 BD-016`, `§56.4 BD-082` | Mutation audit found three checker/prose gaps: (1) `check_beads_dag.py:514-517` prints `WPs without beads` but never calls `fail()`, silently passing orphan WPs (`M01` → exit 0) despite `§56.1` L11843. (2) `plan_beads_parse.py:22` and `check_beads_dag.py:119-127` silently ignore garbage tokens (`M08`, `M09` → exit 0) and reversed ranges (`M55` → exit 0). (3) `WK0`/`WK1` form sets are hardcoded (`:203-206`), drift from plan prose (`WK0` has 13 forms incl. `BD-607`, while `BD-016` and `§56.1` say 12; both `WK0`/`WK1` omit `BD-132` and `BD-187`), and never verify `**KILL-WK-03 form**` clauses (`M53` → exit 0). | Call `fail()` on non-empty `empty_wps`; reject unrecognized tokens and reversed ranges in `plan_beads_parse.py` and `expand()`; align `BD-016`, `BD-082`, `§56.1`, and `check_beads_dag.py` on `BD-607`, `BD-132`, and `BD-187`, and parse/cross-check `WK0`/`WK1` form declarations against bead clauses with negative controls. |
| `R6-agy_1-06` | **Medium** | `§41.5`, `§41.6`, `§44.1`, `§56.2 BD-008`, `BD-009`, `§56.3 BD-020`, `BD-605` | (1) `probes/r002-tierb/` (`BD-008`) and `probes/w7-md-pilot/` (`BD-009`) omit their own `[workspace]` tables (`BD-008` requires workspace-root `[patch]` sections). (2) `BD-008` runs `cargo metadata --locked` without specifying intentional `cargo generate-lockfile` + commit of `probes/r002-tierb/Cargo.lock` (AR05). (3) After `G-WK-00` passes, `probes/r002-tierb/Cargo.lock` remains committed across M0–M1 (or indefinitely under no-runner), yet `§41.6` item 6, `BD-020`, and `BD-605` do not specify whether bump PRs update active probe locks, causing the first M0 FrankenSim pin bump to fail `check-stack-lock`. | Require `[workspace]` in both probe `Cargo.toml` manifests; specify intentional `cargo generate-lockfile` + commit of `probes/r002-tierb/Cargo.lock` on `G-WK-00` pass (absent on unresolvable `G-WK-00` fail); state in `§41.5`, `§41.6`, `BD-020`, and `BD-605` that every active probe's committed `Cargo.lock` is checked and updated on shared-rev bumps until its expiry/archival record. |
| `R6-agy_1-07` | **Low** | `§56.4 BD-136`, `§54.16` | (1) `BD-136`'s `G-WK-00` failure clause (`L12200`) defers only `CG1-01` worker compositions and `CG1-03` with owner `BD-079`, omitting `CG2-01/02` worker arms (`BD-088` L12100) and `CG4-03/04` live-worker arms (`BD-081` L12088), which `BD-136`'s own `No-runner form` already lists. (2) `§54.16` (`L11637`) cites *"the live runner stages of BD-119 and BD-189"* instead of `BD-120` and `BD-189` (`OPEN-SUB-100` L10930). | Align `BD-136`'s `G-WK-00` failure deferred list with `CG1-01/03`, `CG2-01/02`, and `CG4-03/04` worker arms; fix `BD-119` → `BD-120` in `§54.16` L11637. |

---

## 3. Detailed Revisions

### R6-agy_1-01 (High): Give `BD-187` (J-A-04 compression-set M2 stage) explicit `KILL-WK-03` and `No-runner` forms

**Rationale.**
Under `§38.2` row 8 (`L7430`) and `§38.6` (`L7527`), `PROT-CS-03` (`load_unload` after `isothermal_hold`) evaluates physical compression-set recovery through FrankenSim's `visco` law inside `fchem-fsim-worker` (`INV-PROT-01` bars constitutive laws from `fchem-protocol`). Its M1 predecessor `BD-186` (`L12193`) therefore carries explicit `**KILL-WK-03 form:**` and `**No-runner form**` clauses under which the physical stage returns `Refused(FCHEM-WK-NOT-ADMITTED)` and defers live physical execution as `Unavailable`.

By contrast, `BD-187` (`L12331`) is **live on every worker-free projection** (`WK0`, `WK1`, `NR`, `NRh+WK0`, and all D-003/shelving compositions) and is an explicit fallback receipt producer for `BD-177` in both Scoped and Widest D-003 (`§56.5` L12263–12264). Yet `BD-187`'s `Done when` unconditionally requires *"The physical part scored on MVC-1 data with the PROT-CS-03 dry-against-humid recovery series (`isothermal_hold` then `load_unload`) at strains inside the provider's `admitted_max_strain` ... beside NULL-0/1"*, carries only a `**widest D-003 freeze form**` (for the chemical refusal code), and `§56.1` (`L11899`) explicitly states *"BD-187 changes form only under the widest freeze"*. Under the default hosts (`OPEN-SUB-100`, `OPEN-SUB-170`: no qualified runner), `§46.1` (`L9384–9391`) prohibits running the worker and `§43.4` (`L8869–8873`) mandates refusing every continuum-backed score with `FCHEM-WK-NOT-ADMITTED`; on `WK0`, `fchem-fsim-worker` is not even built. Walking §56 from commit 1 under the default hosts therefore hits an unresolvable contradiction at `BD-187`. Because `BD-016`, `BD-183`, and `BD-082` are already ancestors of `BD-187` (`BD-187 → BD-186 → BD-082 → BD-081 → BD-183 → BD-075 → BD-016`), adding `**KILL-WK-03 form**` and `**No-runner form**` to `BD-187` needs zero new DAG edges.

**Proposed diffs (`COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` and `planning/tools/check_beads_dag.py`):**

```diff
--- a/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
+++ b/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
@@ -11277,7 +11277,7 @@
-| **Artifacts** | ... Journeys J-A-02, J-A-03, J-A-04 (physical part scored on MVC-1 data with PROT-CS-03 at strains inside the provider's `admitted_max_strain` (INV-PROT-50); BD-187), J-B-04, J-B-05 (schema). ...
+| **Artifacts** | ... Journeys J-A-02, J-A-03, J-A-04 (physical part scored on MVC-1 data with PROT-CS-03 at strains inside the provider's `admitted_max_strain` (INV-PROT-50), or `Refused(FCHEM-WK-NOT-ADMITTED)` under KILL-WK-03 / no-runner with live physical scoring deferred; BD-187), J-B-04, J-B-05 (schema). ...
@@ -11284,1 +11284,1 @@
-| **May claim at exit** | ... Compression set, physical part only, inside each provider's `admitted_max_strain` (INV-PROT-50). ...
+| **May claim at exit** | ... Compression set, physical part only, inside each provider's `admitted_max_strain` (INV-PROT-50) when the worker is admitted (otherwise `FCHEM-WK-NOT-ADMITTED`; §43.4). ...
@@ -11899,2 +11899,3 @@
-  each ADR-063 module shelving (BD-400, BD-403 and BD-404), and with all three together. BD-187 changes form
-  only under the widest freeze. The checker compares the no-runner form list to the bead clauses.
+  each ADR-063 module shelving (BD-400, BD-403 and BD-404), and with all three together. BD-187 changes form
+  under the widest freeze (chemical refusal code) and under KILL-WK-03 / no-runner (worker-backed physical scoring
+  refused `FCHEM-WK-NOT-ADMITTED`). The checker compares the no-runner and worker-kill form lists to the bead clauses.
@@ -12331,1 +12331,1 @@
-| BD-187 | J-A-04 compression-set M2 stage | WP-32 | BD-186, BD-152, BD-166 | The physical part scored on MVC-1 data with the PROT-CS-03 dry-against-humid recovery series (`isothermal_hold` then `load_unload`) at strains inside the provider's `admitted_max_strain` (INV-PROT-50; BD-351), higher-strain series refusing `FCHEM-PROT-STRAIN-DOMAIN` until the G-PROT-50 high-strain arm admits a provider, beside NULL-0/1; the chemical part refused `FCHEM-DUR-CHEMICAL-SET` (§38.7) until the M3 discrimination step (§56.6), or, under its **widest D-003 freeze form** with no `fchem-durability` (R5 review), `FCHEM-PROT-NO-ADMITTED-RUNG` naming the coupon test as at M1; no moisture shift (OPEN-WEDGE-07 default); fresh receipt on every merge (R1 review) |
+| BD-187 | J-A-04 compression-set M2 stage | WP-32 | BD-186, BD-152, BD-166 | The physical part scored on MVC-1 data with the PROT-CS-03 dry-against-humid recovery series (`isothermal_hold` then `load_unload`) at strains inside the provider's `admitted_max_strain` (INV-PROT-50; BD-351), higher-strain series refusing `FCHEM-PROT-STRAIN-DOMAIN` until the G-PROT-50 high-strain arm admits a provider, beside NULL-0/1; the chemical part refused `FCHEM-DUR-CHEMICAL-SET` (§38.7) until the M3 discrimination step (§56.6), or, under its **widest D-003 freeze form** with no `fchem-durability` (R5 review), `FCHEM-PROT-NO-ADMITTED-RUNG` naming the coupon test as at M1; no moisture shift (OPEN-WEDGE-07 default); fresh receipt on every merge (R1 review). **KILL-WK-03 form** and **No-runner form** (BD-183's host-availability record): the worker-backed physical scoring stage returns `Refused(FCHEM-WK-NOT-ADMITTED)` (fail-closed, §43.4; live physical scoring deferred, `Unavailable` under no-runner, and never scored by an unadmitted worker or a law in `fchem-protocol`, INV-PROT-01), while `PROT-CS-03` card checks (`isothermal_hold` then `load_unload`), strain-domain (`FCHEM-PROT-STRAIN-DOMAIN`), moisture-shift (`FCHEM-PROT-MOISTURE-SHIFT`) and chemical-set (`FCHEM-DUR-CHEMICAL-SET`, or `FCHEM-PROT-NO-ADMITTED-RUNG` under the widest D-003 freeze) refusals still run with fresh tooling receipts |
@@ -12424,2 +12424,2 @@
-   BD-183 records host availability. The host-availability record changes the forms of BD-183, BD-606, BD-081,
-   BD-082, BD-088, BD-097, BD-110, BD-130, BD-132, BD-136, BD-186 and BD-607. It changes no dependency edge.
+   BD-183 records host availability. The host-availability record changes the forms of BD-183, BD-606, BD-081,
+   BD-082, BD-088, BD-097, BD-110, BD-130, BD-132, BD-136, BD-186, BD-187 and BD-607. It changes no dependency edge.
```

(Also sync `BD-187` into `BD-016` L11964, `BD-082` L12089, and `check_beads_dag.py` `WK0`/`WK1` together with `R6-agy_1-05` below.)

---

### R6-agy_1-02 (High): Fix `BD-603` / `§47.6` DSR exported-worktree `.deps/` wiring, clean-tree receipt join (`dirt_sha`/`lock_sha`), and `.cargo/config.toml` `xtask` alias

**Rationale.**
Three coupled defects break `BD-603` on the first run and weaken `G-SUB-103` (`ADR-103`):

1. **Missing `.deps/` in the exported clean worktree.** `§47.6` (`L9735–9736`) and `BD-603` (`L11986`) require `xtask dsr-qualify <candidate>` to export `<candidate>` into a clean rch-eligible worktree outside DSR's checked Git root and run `cargo xtask ci` there. Because `.deps/` is gitignored and never committed (`BD-003` L11950, `§44.1` L9015), any clean Git worktree or archive export has **no `.deps/` directory**. Yet `cargo xtask ci` (`BD-027`) executes `check-stack-lock` (`BD-020` L11976, `BD-605` L11983), which hashes `.deps/frankensim`, `.deps/asupersync`, and the §32.5 sibling clones against `franken-stack.lock` and `upstream.lock` on every run (and from M1 `workers/fsim-worker/` builds against `../../.deps/frankensim` and `../../.deps/asupersync`). Thus `cargo xtask ci` fails immediately inside the clean export unless `xtask dsr-qualify` materializes clean read-only/detached `.deps/` checkouts inside the exported worktree from `<candidate>`'s own `franken-stack.lock` and `upstream.lock` (cloning locally from cached objects or owned mirrors at the exact locked commits — never symlinking a mutable main working tree).
2. **Candidate-binding bypass on a dirty `--work-dir` (verified in `doodlestein_self_releaser@e58169f330`).** In `src/quality_gates.sh:172-204`, `_qg_source_snapshot "$work_dir"` emits `"<head>|<dirt_sha>|<lock_sha>"`, where `dirt_sha` hashes `git ls-files --stage -z` (with actual working-tree bytes via `_qg_source_entry`) plus `git ls-files --others --exclude-standard -z`, and `lock_sha` is `sha256(Cargo.lock)`. Lines `:766-770` and `scripts/verify_quality_receipt.sh:123-130` check **only** `[[ "$snapshot_before" != "$snapshot_after" ]]`; neither `dsr quality` nor DSR's receipt verifier rejects a tree that was **already dirty before the run and remained dirty**. Because `repos.yaml` executes `cargo xtask dsr-qualify "$candidate"` from inside `--work-dir`, an uncommitted modification to `xtask/src/` at `HEAD == <candidate>` runs tampered adapter code, emits a forged passing `qualification.json`, and gets DSR `status: "passed"`, `dry_run: false`, `skipped: false`, exit 0. Yet `§47.6` (`L9747-9749`) and `OPEN-SUB-103` (`L10933`) specify joining DSR's `receipt.json` and `qualification.json` solely *"by matching the Git HEAD in both DSR source snapshots to the qualification commit and resolving that commit's tree"*, leaving `dirt_sha` and `lock_sha` completely unchecked. `xtask integrate` must compute the deterministic clean-commit `dirt_sha` (exact `_qg_source_snapshot` byte format over `<candidate>`'s Git tree with zero untracked files) and `lock_sha` (`sha256(<candidate>:Cargo.lock)`), assert `source_before == source_after == "<candidate>|<clean_dirt_sha>|<clean_lock_sha>"`, and verify DSR's receipt integrity (`status == "passed"`, `dry_run == false`, `skipped == false`, `executed == total`, `passed == total`, `config_sha256 == config_sha256_after`, every `checks[].log_sha256`, and `run_dir` holding `qualification.json`).
3. **Missing `[alias] xtask` in `.cargo/config.toml` and outer `--work-dir` rch-eligibility.** `§47.6` (`L9736, L9744`), `BD-003`, `BD-027`, and `BD-603` invoke `cargo xtask ci` and `cargo xtask dsr-qualify "$candidate"`, but `.cargo/config.toml` (`§44.1` L8990, `BD-003` L11950) defines only `[build] jobs = 8` and `[env] RAYON_NUM_THREADS = "8"`. Without `[alias] xtask = "run --package xtask --locked --"` (added at `BD-017` when `xtask` enters the workspace), `cargo xtask` fails with `error: no such command: xtask`, and `--locked` also prevents Cargo from rewriting `Cargo.lock` inside DSR's `--work-dir`. Furthermore, DSR's outer `--work-dir` itself must be rch-eligible (under `~/projects/`) because `cargo xtask dsr-qualify` builds and executes through rch from `--work-dir` before exporting its inner worktree.

**Proposed diffs (`COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`):**

```diff
--- a/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
+++ b/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
@@ -8990,3 +8990,4 @@
-├── .cargo/config.toml          [build] jobs = 8; [env] RAYON_NUM_THREADS = "8" (RULE 1.1; §46.3); no salt (no
-│                               fs-la in the main graph). Cargo reads config from the working directory up, never
-│                               from --manifest-path, so nested workspaces are built from inside their directories
+├── .cargo/config.toml          [build] jobs = 8; [env] RAYON_NUM_THREADS = "8" (RULE 1.1; §46.3); [alias] xtask =
+│                               "run --package xtask --locked --" (added at BD-017); no salt (no fs-la in the main
+│                               graph). Cargo reads config from the working directory up, never from
+│                               --manifest-path, so nested workspaces are built from inside their directories
@@ -9735,17 +9736,24 @@
-   - *The run.* It takes an immutable candidate commit, exports its tree into a clean worktree eligible for rch
-     outside the checked Git root and runs `cargo xtask ci` there through rch. Large outputs go under `$BUILD_SSD`.
+   - *The run.* It takes an immutable candidate commit, exports its tree into a clean worktree eligible for rch
+     outside the checked Git root, materializes clean `.deps/` checkouts inside that exported worktree at the exact
+     commits pinned by the candidate's `franken-stack.lock` and `upstream.lock` (never symlinking a mutable working
+     tree, so `check-stack-lock` and worker builds run hermetically against the candidate's locks), and runs
+     `cargo xtask ci` there through rch. Large outputs go under `$BUILD_SSD`.
    - *The receipt.* It binds the candidate commit and tree hash, every `Cargo.lock`, `franken-stack.lock`, the
      toolchain, features, fixture and policy digests, exact commands with their exit statuses, and log hashes.
      The adapter writes `qualification.json` into `$DSR_QUALITY_RUN_DIR` when hosted by DSR, or an explicit
      out-of-tree receipt directory on the direct path. Both locations must be outside the checked Git root.
-   - *How DSR hosts it.* Run `dsr quality --tool franken_chemistry --work-dir <clean-candidate-worktree>` at the
-     candidate's checked-out commit, with `DSR_QUALITY_LOG_DIR` outside that Git root. Use one static
-     `required_checks:` shell entry in `repos.yaml`:
+   - *How DSR hosts it.* Run `dsr quality --tool franken_chemistry --work-dir <clean-candidate-worktree>` on an
+     rch-eligible clean worktree at the candidate's checked-out commit, with `DSR_QUALITY_LOG_DIR` outside that Git
+     root. Use one static `required_checks:` shell entry in `repos.yaml`:
      `candidate=$(git rev-parse --verify HEAD) && cargo xtask dsr-qualify "$candidate"`.
      DSR passes the working directory to the check and exports `DSR_QUALITY_RUN_DIR`
      (`src/quality_gates.sh:405–407, :673–689, :732–734`; R5 review). Require a clean candidate worktree
-     before hosting. The integration check joins DSR's `receipt.json` and `qualification.json`
-     by matching the Git HEAD in both DSR source snapshots to the
-     qualification commit and resolving that commit's tree. Both receipts must pass. DSR snapshots tracked and
-     unignored untracked source state at the Git root. A difference between snapshots invalidates the aggregate (exit 1), and
-     `xtask integrate` then refuses it (R3X review, AR04). Hosting stays [U] until BD-603 runs it once. Until then
+     before hosting. DSR snapshots tracked and unignored untracked source state as `"<head>|<dirt_sha>|<lock_sha>"`
+     (`src/quality_gates.sh:172–204`) and rejects only if `source_before != source_after` (`:766–770`), so an
+     already-dirty worktree that does not change during the run still exits 0. The integration check therefore
+     joins DSR's `receipt.json` and `qualification.json` by verifying `receipt.json` (`status == "passed"`,
+     `dry_run == false`, `skipped == false`, `executed == total`, `passed == total`, `config_sha256 ==
+     config_sha256_after`, every `checks[].log_sha256`, and `run_dir` containing `qualification.json`) and checking
+     that both `source_before` and `source_after` equal `"<candidate>|<clean_dirt_sha>|<clean_lock_sha>"` recomputed
+     from `<candidate>`'s Git tree and `Cargo.lock` with zero untracked files. Hosting stays [U] until BD-603 runs
+     it once. Until then
      the adapter runs on the owner's host through rch on the same command path.
@@ -10933,1 +10941,1 @@
-| OPEN-SUB-103† | ... | DSR hosts the adapter at the clean candidate worktree selected by `--work-dir`. Its one static `required_checks:` entry resolves HEAD and passes the full commit to the adapter (§47.6). The adapter worktree and run directory sit outside the checked Git root. The out-of-tree run directory holds both receipts, bound through the DSR source snapshots' Git HEAD and the qualification commit and tree (R5 review). ...
+| OPEN-SUB-103† | ... | DSR hosts the adapter at an rch-eligible clean candidate worktree selected by `--work-dir`. Its one static `required_checks:` entry resolves HEAD and passes the full commit to the adapter (§47.6). The adapter worktree (with materialized `.deps/` at `<candidate>`'s locked commits) and run directory sit outside the checked Git root. The out-of-tree run directory holds both receipts, bound by verifying `receipt.json` (`passed`, non-dry-run, log hashes, `run_dir`) and matching both DSR source snapshots verbatim against `<candidate>`'s clean-tree `<head>|<dirt_sha>|<lock_sha>`. ...
@@ -11972,1 +11980,1 @@
-| BD-017 | `xtask`, `registries/schedule.toml`, `xtask check-schedule` | WP-27 | BD-016 | Std-only xtask, the main workspace's first member: ...
+| BD-017 | `xtask`, `registries/schedule.toml`, `xtask check-schedule` | WP-27 | BD-016 | Std-only xtask, the main workspace's first member, plus `[alias] xtask = "run --package xtask --locked --"` in `.cargo/config.toml` so `cargo xtask` resolves without mutating `Cargo.lock`: ...
@@ -11986,1 +11994,1 @@
-| BD-603 | DSR qualification adapter and compare-and-swap integration (§47.6; ADR-103; R3X review, AR04) | WP-23 | BD-027 | `xtask dsr-qualify <candidate>` exports the candidate tree into a clean rch-eligible worktree outside DSR's checked Git root, runs `cargo xtask ci` through rch and writes the out-of-tree qualification receipt (candidate commit and tree hash, every lock, toolchain, features, fixture and policy digests, commands with exit statuses, log hashes). DSR hosts it through `dsr quality --tool franken_chemistry --work-dir <clean-candidate-worktree>`; the static `required_checks:` entry resolves HEAD and passes its full commit to the adapter, with `qualification.json` beside DSR's `receipt.json` in the out-of-tree run directory (§47.6; OPEN-SUB-103). One hosted run verifies the joined candidate binding. A planted tree change during the run makes DSR's aggregate fail (exit 1), and `xtask integrate` then refuses the qualification receipt. `xtask integrate <candidate>` verifies the receipt by recomputing its execution-input digest, checks base and ancestry, and advances `main` by `git update-ref refs/heads/main <candidate> <expected-base>`. ...
+| BD-603 | DSR qualification adapter and compare-and-swap integration (§47.6; ADR-103; R3X review, AR04) | WP-23 | BD-027 | `xtask dsr-qualify <candidate>` exports the candidate tree into a clean rch-eligible worktree outside DSR's checked Git root, materializes clean `.deps/` checkouts inside it from `<candidate>`'s `franken-stack.lock` and `upstream.lock` (never symlinking a mutable tree), runs `cargo xtask ci` through rch and writes the out-of-tree qualification receipt (candidate commit and tree hash, every lock, toolchain, features, fixture and policy digests, commands with exit statuses, log hashes). DSR hosts it through `dsr quality --tool franken_chemistry --work-dir <clean-candidate-worktree>` (rch-eligible); the static `required_checks:` entry resolves HEAD and passes its full commit to the adapter, with `qualification.json` beside DSR's `receipt.json` in the out-of-tree run directory (§47.6; OPEN-SUB-103). One hosted run verifies the joined candidate binding. A planted tree change during the run makes DSR's aggregate fail (exit 1), and a planted pre-existing dirty `--work-dir` (e.g. modified `xtask/src/` with unchanged `HEAD == <candidate>` and `source_before == source_after`) is refused by `xtask integrate` on its clean-commit `dirt_sha`/`lock_sha` check. `xtask integrate <candidate>` verifies DSR's `receipt.json` (`status == "passed"`, `dry_run == false`, `skipped == false`, log hashes, `run_dir`, clean-commit `source_before`/`source_after`) and `qualification.json` by recomputing its execution-input digest, checks base and ancestry, and advances `main` by `git update-ref refs/heads/main <candidate> <expected-base>`. ...
```

---

### R6-agy_1-03 (High): Break the `BD-183` ↔ `BD-606` boundary circularity and wire `BD-081`, `BD-120`, and `BD-189` after `BD-606`

**Rationale.**
Inspecting the §56 DAG (`succ['BD-606'] == ['BD-142']`, `deps['BD-606'] == ['BD-183', 'BD-602']`) reveals two ordering bugs:

1. **Circular boundary dependency on qualified hosts (`BD-183` ↔ `BD-606`).** `BD-183` (`L12086`) states *"The sampler is detection and accounting, never the hard memory guarantee, which only a qualified host class's boundary gives (BD-606; §46.6; ADR-100)"* and requires executing `G-SUB-08`'s 20 GiB allocator arm *"on a qualified host class only"*. Yet `BD-606` (`L12087`, which alone creates `registries/host-classes.toml`, implements the `linux-cgroup2` cgroup launcher, and qualifies a host class via `G-SUB-100`) depends on `BD-183`. On a qualified Linux runner, `BD-183` cannot close its 20 GiB hard-boundary arm until `BD-606` builds and qualifies the boundary, while `BD-606` is blocked on `BD-183`.
2. **Missing `BD-606` edges from `BD-081`, `BD-120`, and `BD-189`.** `OPEN-SUB-100` (`L10930`) explicitly states *"M1, before BD-081's first worker spawn (BD-606); blocks every child-process kernel and the worker: the live arms listed in §54.3 and the timed pilot runs BD-120 and BD-189"*. Yet `succ['BD-606']` contains **only `BD-142`**. On a qualified host, `BD-081` (and every downstream worker bead) is ready before `BD-606` creates `registries/host-classes.toml` or runs `G-SUB-100`. Worse, neither `BD-120` (`Depends on: BD-119, BD-402`) nor `BD-189` (`Depends on: BD-188 → BD-119`) descends from `BD-183` or `BD-606` at all (`BD-183=False`, `BD-606=False` for both), and `BD-119 → BD-188 → BD-189` does not even descend from `BD-075`, leaving `BD-189` ready in M0 before host availability is ever recorded!

**Mechanical verification of the fix.** Keep `BD-183` as the watchdog + process-group kill + `macos-dev` scaled arms + `G-SUB-09` + initial host-availability recorder, move `G-SUB-08`'s full-size 20 GiB `linux-cgroup2` arm into `BD-606` alongside `G-SUB-100` (where the cgroup boundary and `registries/host-classes.toml` actually exist), and add `BD-606` to the dependencies of `BD-081`, `BD-120`, and `BD-189` (replacing `BD-183` in `BD-081` or keeping transitive ancestry through `BD-606 → BD-183`; keeping `BD-606` directly in `BD-081`, `BD-120`, `BD-189` adds 3 edges: `667 → 670`). Running `check_beads_dag.py` in memory on the modified graph confirmed: `beads 257 edges 670`, `cycles=0`, `topo_order_violations=0`, longest chains **unchanged** (`7 / 27 / 41 / 51`), `§55.1` Draws-on **zero mismatches** (`WP-15` already draws on `WP-24` via `BD-119 → BD-030`, and `WP-26` already draws on `WP-24` via `BD-081 → BD-030, BD-183`; largest WP SCC stays 35), `75 of 75` projections OK, `ALL OK`, exit 0.

**Proposed diffs (`COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`):**

```diff
--- a/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
+++ b/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
@@ -11614,4 +11614,6 @@
    BD-505 → BD-075 is `policy` (phase order). BD-010 → BD-005, BD-402 → BD-505, BD-559 → BD-057 and BD-453,
    BD-557 → BD-555, BD-127 → BD-557, BD-306 → BD-158, BD-302 → BD-306 and BD-303 → BD-400 are `science`
    (they consume a lock, driver, crate, schema, score or scoped evidence record). BD-180 → BD-400 remains a
-   `policy` record edge under the shelving form (§56.7 item 5).
+   `policy` record edge under the shelving form (§56.7 item 5). BD-081 → BD-606, BD-120 → BD-606 and BD-189 → BD-606
+   are `science` edges (each consumes `registries/host-classes.toml` and the G-SUB-100 boundary qualification before
+   spawning a worker or timed child run).
@@ -11813,1 +11815,1 @@
-graph [U]) finds 257 beads (week 1: 17; M0: 72; M1: 94; M2 outline: 74) and 667 dependency edges.
+graph [U]) finds 257 beads (week 1: 17; M0: 72; M1: 94; M2 outline: 74) and 670 dependency edges.
@@ -12086,3 +12088,3 @@
-| BD-183 | `fchem-runtime` M1 slice: child-process watchdog and the G-SUB-09 runtime arm (ADR-016.13) | WP-24 | BD-075, BD-030 | ... unit tests on the sampler and the kill path; G-SUB-08's process half both ways (a planted 20 GiB allocator and a non-checkpointing kernel each stopped and charged; honest controls untouched) on a qualified host class only, because elsewhere the planted defect would itself break RULE 1.1. On `macos-dev` the scaled arms run instead, as fixture children bounded by construction: one touches and holds exactly 2 GiB against a declared 1 GiB contract, one loops without checkpoints against a short wall contract, and each has its own exit backstop; the sampler must detect each and the group kill must end it before the backstop. PD-250 (the 20 GiB arm scheduled on an unqualified host class) is refused by the battery planner. KILL-SUB-03 is recorded per host class (OPEN-SUB-05); G-SUB-09's runtime arm (region trees and cancellation under lab virtual time) nightly; e2e: a `J0-touch` child stage under the watchdog with RSS samples in the JSON-lines log, on a qualified runner (R1 review). **No-runner form** (OPEN-SUB-100 and OPEN-SUB-170 defaults): the bead closes on its unit tests, G-SUB-09's runtime arm, the scaled `macos-dev` arms and the recorded KILL-SUB-03 disposition. BD-183 writes the no-runner host-availability record before its consumers run (§56.7 item 5; R5 review); the 20 GiB arm, the full-size non-checkpointing arm and the e2e are recorded `Unavailable` (no eligible host; §46.1) and listed deferred with BD-606 in the branch manifest, never `PASS` (R3X review, AR01) |
-| BD-606 | The execution boundary by host class (§46.6; ADR-100; R3X review, AR01) | WP-24 | BD-183, BD-602 | ... G-SUB-100's planted and honest arms run per host class. ... e2e: a `J0-touch` heavy child stage on a qualified runner, and the same stage refused `FCHEM-SUB-HOST-UNQUALIFIED` on `macos-dev`, both logged. **No-runner form** (BD-183's host-availability record): the bead closes on its unit and property tests, the scaled `macos-dev` and pre-launch refusal arms, and the recorded KILL-SUB-03 disposition. The `linux-cgroup2` battery and live e2e are recorded `Unavailable` and listed deferred in that manifest; a qualified `linux-rlimit` runner opens only the arms its receipt covers |
-| BD-081 | Sessions, batching, streaming, cancel → drain → finalize | WP-26 | BD-080, BD-079, BD-030, BD-183 | ...
+| BD-183 | `fchem-runtime` M1 slice: child-process watchdog and the G-SUB-09 runtime arm (ADR-016.13) | WP-24 | BD-075, BD-030 | ... unit tests on the sampler and the kill path; G-SUB-08's scaled `macos-dev` process-watchdog arms as fixture children bounded by construction (one touches and holds exactly 2 GiB against a declared 1 GiB contract, one loops without checkpoints against a short wall contract, each with its own exit backstop; the sampler must detect each and the group kill must end it before the backstop), plus PD-250 (the full-size 20 GiB arm scheduled on an unqualified host class refused by the battery planner); the full-size 20 GiB and non-checkpointing hard-boundary arms run in BD-606 once the `linux-cgroup2` boundary and `registries/host-classes.toml` exist; KILL-SUB-03 is recorded for `macos-dev` (OPEN-SUB-05); G-SUB-09's runtime arm (region trees and cancellation under lab virtual time) nightly. **No-runner form** (OPEN-SUB-100 and OPEN-SUB-170 defaults): the bead closes on its unit tests, G-SUB-09's runtime arm, the scaled `macos-dev` arms, PD-250 and the recorded `macos-dev` KILL-SUB-03 disposition. BD-183 writes the no-runner host-availability record before its consumers run (§56.7 item 5; R5 review); the full-size hard-boundary arms and live child e2e are recorded `Unavailable` (no eligible host; §46.1) and listed deferred with BD-606 in the branch manifest, never `PASS` (R3X review, AR01) |
+| BD-606 | The execution boundary by host class (§46.6; ADR-100; R3X review, AR01) | WP-24 | BD-183, BD-602 | ... G-SUB-100's planted and honest arms and G-SUB-08's full-size hard-boundary process arms (the planted 20 GiB allocator and non-checkpointing kernel, plus honest controls, under the BD-183 watchdog and `linux-cgroup2` boundary) run per qualified host class. ... e2e: a `J0-touch` heavy child stage under the boundary and watchdog with RSS samples in the JSON-lines log on a qualified runner, and the same stage refused `FCHEM-SUB-HOST-UNQUALIFIED` on `macos-dev`, both logged. **No-runner form** (BD-183's host-availability record): the bead closes on its unit and property tests, the scaled `macos-dev` and pre-launch refusal arms, and the recorded KILL-SUB-03 disposition. The `linux-cgroup2` battery, G-SUB-08's full-size arms and the live e2e are recorded `Unavailable` and listed deferred in that manifest; a qualified `linux-rlimit` runner opens only the arms its receipt covers |
+| BD-081 | Sessions, batching, streaming, cancel → drain → finalize | WP-26 | BD-080, BD-079, BD-030, BD-183, BD-606 | ...
@@ -12156,1 +12158,1 @@
-| BD-120 | G-RUNG-07 run (BET-09) | WP-15 | BD-119, BD-402 | ...
+| BD-120 | G-RUNG-07 run (BET-09) | WP-15 | BD-119, BD-402, BD-606 | ...
@@ -12327,1 +12329,1 @@
-| BD-189 | G-RUNG-15 frozen timing case and its one run | WP-15 | BD-188 | ...
+| BD-189 | G-RUNG-15 frozen timing case and its one run | WP-15 | BD-188, BD-606 | ...
```

---

### R6-agy_1-04 (Medium): Declare `br`, `cargo`, FrankenSim's pinned `xtask`, and dev-only `frankenlab` in `registries/trusted-boundary.toml`

**Rationale.**
`BD-026` (`L11982`) creates and checks `registries/trusted-boundary.toml` with the declared OS tools `git`, `dsr`, `rch`, `sbh`, `kill`, `ps`, `timeout` (plus `systemd-run` at `BD-606` and conditional `prlimit`), and explicitly enforces that *"a planted process call to a tool the registry does not declare fails (G-SUB-10, G-SUB-11)"*. Walking M0–M1 immediately reveals four legitimate first-party process calls absent from that registry:

1. **`br`** — `BD-605` (`L11983`, directly below `BD-026` in M0) requires `xtask upstream-audit` to spawn **`br create`**, including a planted test asserting it runs `br create`.
2. **`cargo`** — `xtask` invokes `cargo` (`metadata`, `tree`, `check`, `rustdoc`, `build`, `xtask ci`) across `BD-019`, `BD-020`, `BD-026`, `BD-027`, `BD-603`, `BD-605`, and `BD-079`; per `AGENTS.md`, it invokes plain `cargo` on `PATH` (routed through the `rch` shim), so the spawned argv[0] is `cargo`, not `rch`.
3. **Pinned FrankenSim `xtask` binary (`BD-181`)** — spawned by `fchem-pack import-upstream` (`BD-052` L12034, `BD-127` L12177) and `xtask worker-attest` (`BD-079` L12084, `§41.7` L8401) and verified by BLAKE3 from `upstream.lock`.
4. **`frankenlab` (dev-only)** — `§41.3` (`L8155`) specifies `frankenlab` as a dev-only Subprocess CLI built from FD-16's pinned `asupersync` revision (verified binary-only in `asupersync@9c64d5d890:frankenlab/Cargo.toml`).

Without declaring these in `registries/trusted-boundary.toml`, `BD-605` and `BD-052` fail `BD-026`'s own undeclared-tool lint in M0.

**Proposed diffs (`COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`):**

```diff
--- a/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
+++ b/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
@@ -9180,2 +9180,4 @@
-  - the external OS tools the plan runs, which are `systemd-run`, `kill`, `ps` (the `macos-dev` sampler), `timeout`,
-    `git`, `dsr`, `rch` and `sbh` (§46.3, §46.5, §46.6, §47.6).
+  - the external OS and workflow CLI tools the plan runs, which are `systemd-run`, `kill`, `ps` (the `macos-dev`
+    sampler), `timeout`, `git`, `cargo`, `dsr`, `rch`, `sbh` and `br` (§46.3, §46.5, §46.6, §47.6, BD-605), plus
+    hash-pinned companion binaries from admitted FD/upstream checkouts: FrankenSim's BD-181 `xtask` binary
+    (`upstream.lock`) and FD-16's dev-only `frankenlab` CLI (§41.3).
@@ -11982,1 +11984,1 @@
-| BD-026 | `xtask check-licenses` and the clean-room lint | WP-27 | BD-020 | ... creates and checks `registries/trusted-boundary.toml` (§44.5: std, the asupersync closure, the FrankenSim crates, the G-SUB-10 transitive registry packages and the declared external OS tools `git`, `dsr`, `rch`, `sbh`, `kill`, `ps` and `timeout` (R5 review), with `systemd-run` added by BD-606 and `prlimit` declared there only if OPEN-SUB-170 admits it; R4 review); an FFI or process link to an external chemistry tool outside `tests/oracles/` fails, and so does a planted process call to a tool the registry does not declare (G-SUB-10, G-SUB-11) |
+| BD-026 | `xtask check-licenses` and the clean-room lint | WP-27 | BD-020 | ... creates and checks `registries/trusted-boundary.toml` (§44.5: std, the asupersync closure, the FrankenSim crates, the G-SUB-10 transitive registry packages, hash-pinned companion binaries from admitted FD/upstream checkouts — FrankenSim's BD-181 `xtask` binary and FD-16's dev-only `frankenlab` — and the declared external tools `git`, `cargo`, `dsr`, `rch`, `sbh`, `br`, `kill`, `ps` and `timeout`, with `systemd-run` added by BD-606 and `prlimit` declared there only if OPEN-SUB-170 admits it; R4, R5 review); an FFI or process link to an external chemistry tool outside `tests/oracles/` fails, and so does a planted process call to a tool the registry does not declare (G-SUB-10, G-SUB-11) |
```

---

### R6-agy_1-05 (Medium): Close silent-pass and hardcoded-manifest gaps in `planning/tools/check_beads_dag.py` and `plan_beads_parse.py`

**Rationale.**
Auditing `planning/tools/check_beads_dag.py` and `planning/tools/plan_beads_parse.py` against `§56.1`, `§56.7`, and `BD-003` with 60 in-memory plan-text mutations (full matrix in §4) exposed three concrete discrepancies:

1. **Silent pass on empty WPs (`check_beads_dag.py:514-517`).** `§56.1` (`L11843`) claims *"Every WP in §55.1 owns at least one bead"*. Line 515 computes and prints `WPs without beads`, but never calls `fail()`. Mutation `M01` (inserting orphan `| WP-99 | Orphan WP | M0 | — |` into `§55.1`) prints `WPs without beads ['WP-99']` and still exits `0` (`ALL OK`).
2. **Silent drop of malformed tokens and reversed ranges (`plan_beads_parse.py:22`, `check_beads_dag.py:119-127`).**
   - `plan_beads_parse.py:22` extracts dependencies via `re.findall(r'BD-\d+', deps)`, ignoring any garbage token (`M08`: adding `, FOO-999, BD-XYZ` to `BD-006` exits `0` / `ALL OK`) and silently dropping the interior of any ellipsis range written in a bead row (e.g., `BD-005…BD-007`).
   - `check_beads_dag.py:119-127` `expand(spec)` silently drops unknown tokens (`M09`: adding `, GARBAGE-999` to a `BD-178` released-edge list exits `0` / `ALL OK`) and expands a reversed range to `set()` (`M55`: appending `and BD-099…BD-090` to the no-runner form list exits `0` / `ALL OK`).
3. **Hardcoded `WK0`/`WK1` form sets drift from plan prose and skip bead-clause checks (`check_beads_dag.py:203-206`).**
   - **Live drift today:** `check_beads_dag.py:204` lists **13** `WK0` forms (including `BD-607`), while `BD-016` (`L11964`) lists only **12** (omitting `BD-607`) and `§56.1` (`L11878`) still says `12 forms`. Both `WK0['forms']` (`:204`) and `WK1['forms']` (`:206`) also omit `BD-132` (which explicitly specifies its `KILL-WK-03` refusal path at `L12189`, is named in `BD-082` `L12089`'s *"before BD-130, BD-132, BD-135..."*, and is in `NR_HOST['forms']`) and omit `BD-187` (`R6-agy_1-01`).
   - Because `WK0` and `WK1` forms are hardcoded rather than checked against bead rows (unlike `NR_HOST` at `:211-221`), mutating `BD-016`'s list (`M13`), mutating `BD-082`'s list (`M52`), or stripping every `**KILL-WK-03 form**` marker from every bead row (`M53`) all pass with `exit=0` (`ALL OK`).

**Proposed diffs (`planning/tools/plan_beads_parse.py`, `planning/tools/check_beads_dag.py`, `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`):**

```diff
--- a/planning/tools/plan_beads_parse.py
+++ b/planning/tools/plan_beads_parse.py
@@ -21,3 +21,9 @@
             bid, title, wp, deps, done = cells
-            rows.append(dict(id=bid, title=title, wp=wp, deps=re.findall(r'BD-\d+', deps), depcell=deps,
-                             line=i + 1, sec=section, done=done))
+            dep_list, bad_tokens = [], []
+            if deps not in ('—', '-', ''):
+                for tok in (t.strip() for t in deps.split(',')):
+                    if re.fullmatch(r'BD-\d+', tok):
+                        dep_list.append(tok)
+                    else:
+                        bad_tokens.append(tok)
+            rows.append(dict(id=bid, title=title, wp=wp, deps=dep_list, bad_deps=bad_tokens,
+                             depcell=deps, line=i + 1, sec=section, done=done))
--- a/planning/tools/check_beads_dag.py
+++ b/planning/tools/check_beads_dag.py
@@ -34,4 +34,6 @@
 bad = [(r['id'], d, 'missing' if d not in pos else 'not-earlier') for r in rows for d in r['deps']
        if d not in pos or pos[d] >= pos[r['id']]]
-print('duplicate ids', dup, '| duplicate deps in a row', dupdep, '| unknown or not-earlier deps', bad)
-if not rows or dup or dupdep or bad or badcols:
+bad_dep_toks = [(r['id'], r['bad_deps']) for r in rows if r.get('bad_deps')]
+print('duplicate ids', dup, '| duplicate deps in a row', dupdep, '| unknown or not-earlier deps', bad,
+      '| malformed dep tokens', bad_dep_toks)
+if not rows or dup or dupdep or bad or badcols or bad_dep_toks:
     fail('structure')
@@ -119,8 +121,21 @@
-def expand(spec):
-    """'BD-169…BD-172' and 'BD-144, BD-145' -> set of ids."""
+def expand(spec, strict=True):
+    """'BD-169…BD-172' and 'BD-144, BD-145' -> set of ids. Fails on reversed ranges or stray tokens."""
     out = set()
-    for a, b in re.findall(r'BD-(\d+)(?:…BD-(\d+))?', spec):
-        if b:
-            out |= {f'BD-{i:03d}' for i in range(int(a), int(b) + 1)}
+    cleaned = re.sub(r'\band\b', ',', spec)
+    for part in (p.strip() for p in cleaned.split(',')):
+        if not part:
+            continue
+        m = re.fullmatch(r'BD-(\d+)(?:…BD-(\d+))?', part)
+        if not m:
+            if strict:
+                fail(f'unparsed bead token in manifest: {part!r}')
+            continue
+        a, b = m.group(1), m.group(2)
+        if b is not None:
+            lo, hi = int(a), int(b)
+            if lo > hi:
+                fail(f'reversed bead range in manifest: {part!r}')
+                continue
+            out |= {f'BD-{i:03d}' for i in range(lo, hi + 1)}
         else:
             out.add(f'BD-{int(a):03d}')
     return out
@@ -203,4 +218,14 @@
 WK0 = dict(name='WK0', rec={'BD-016'}, seeds=B(78, 79) | WK_COMMON_GATED, released=E(81, 79) | WK_COMMON_REL,
-           added=set(), forms=B(81, 82, 88, 97, 110, 130, 135, 136, 173, 177, 178, 186, 607))
+           added=set(), forms=B(81, 82, 88, 97, 110, 130, 132, 135, 136, 173, 177, 178, 186, 187, 607))
 WK1 = dict(name='WK1', rec={'BD-082'}, seeds=set(WK_COMMON_GATED), released=set(WK_COMMON_REL), added=set(),
-           forms=B(130, 135, 136, 173, 177, 178, 186))
+           forms=B(130, 132, 135, 136, 173, 177, 178, 186, 187))
+for wk_name, wk_br in (('WK0', WK0), ('WK1', WK1)):
+    missing_wk = sorted(b for b in wk_br['forms'] if 'KILL-WK-03' not in done.get(b, ''))
+    if missing_wk:
+        fail(f'{wk_name} form beads missing KILL-WK-03 clause: {missing_wk}')
+bd016_m = re.search(r'BD-016.*?(BD-082,.*?) run their KILL-WK-03 forms', done.get('BD-016', ''))
+if not bd016_m or (expand(bd016_m.group(1)) | B(81, 177, 178)) != WK0['forms']:
+    fail('BD-016 KILL-WK-03 form list disagrees with WK0 forms')
+bd082_m = re.search(r'(BD-130,.*?) run their KILL-WK-03 or miss forms', done.get('BD-082', ''))
+if not bd082_m or (expand(bd082_m.group(1)) | B(177, 178)) != WK1['forms']:
+    fail('BD-082 KILL-WK-03 form list disagrees with WK1 forms')
@@ -398,1 +423,1 @@
-    with_form = {b for b in sci if any(mod in expand(clause) for clause in SHELVED_INPUT.findall(cells[b]))}
+    with_form = {b for b in sci if any(mod in expand(clause, strict=False) for clause in SHELVED_INPUT.findall(cells[b]))}
@@ -514,4 +539,7 @@
+empty_wp = sorted(set(listed) - set(wp.values()))
 unknown_wp = sorted(set(wp.values()) - set(listed))
-print('WPs without beads', sorted(set(listed) - set(wp.values())), '| bead WPs unknown', unknown_wp)
+print('WPs without beads', empty_wp, '| bead WPs unknown', unknown_wp)
+if empty_wp:
+    fail('empty work package')
 if unknown_wp:
     fail('unknown work package')
```

```diff
--- a/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
+++ b/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
@@ -11878,2 +11878,2 @@
-projections executable: ordinary (257 live); G-WK-00 failure (5 gated, 4 released, 12 forms); G-WK-01 miss (3 gated,
-3 released, 7 forms);
+projections executable: ordinary (257 live); G-WK-00 failure (5 gated, 4 released, 15 forms); G-WK-01 miss (3 gated,
+3 released, 9 forms);
@@ -11964,1 +11964,1 @@
-| BD-016 | ... BD-082, BD-088, BD-097, BD-110, BD-130, BD-135, BD-136, BD-173 and BD-186 run their KILL-WK-03 forms; ...
+| BD-016 | ... BD-082, BD-088, BD-097, BD-110, BD-130, BD-132, BD-135, BD-136, BD-173, BD-186, BD-187 and BD-607 run their KILL-WK-03 forms; ...
@@ -12089,1 +12089,1 @@
-| BD-082 | ... BD-130, BD-135, BD-136, BD-173 and BD-186 run their KILL-WK-03 or miss forms) before BD-130, BD-132, BD-135, BD-136, BD-173, BD-186 or any M2 dependent runs ...
+| BD-082 | ... BD-130, BD-132, BD-135, BD-136, BD-173, BD-186 and BD-187 run their KILL-WK-03 or miss forms) before BD-130, BD-132, BD-135, BD-136, BD-173, BD-186, BD-187 or any M2 dependent runs ...
```

---

### R6-agy_1-06 (Medium): Specify `[workspace]` tables and `Cargo.lock` lifecycle for `probes/r002-tierb/` (`BD-008`) and `probes/w7-md-pilot/` (`BD-009`)

**Rationale.**
Walking week 1 → M0 (`BD-003` → `BD-008` → `BD-009` → `BD-020` → `BD-605`) reveals three workspace/lock omissions for the two off-graph probes:

1. **Missing `[workspace]` tables in probe manifests.** Root `Cargo.toml` (`§44.1` L8987) sets `exclude = [..., "probes", ...]`, while `BD-008` (`probes/r002-tierb/`) and `BD-009` (`probes/w7-md-pilot/`) live one level deeper. In Cargo, `[patch]` tables (`BD-008` requires both `[patch.crates-io] asupersync` and `[patch."https://github.com/Dicklesworthstone/frankensim"]`) are only honored in a workspace-root manifest; `BD-007` (`tests/admission-smoke/a-star-check/`) already solved this cleanly by declaring its own `[workspace]` table, whereas `BD-008` and `BD-009` omit it.
2. **AR05 lock generation in `BD-008`.** `BD-008` (`L11955`) runs `cargo tree`, `cargo check`, and `cargo metadata --format-version 1 --locked` in `probes/r002-tierb/` without stating intentional `cargo generate-lockfile` + commit of `probes/r002-tierb/Cargo.lock` (and on an unresolvable `G-WK-00` failure, no lock is committed).
3. **Bump-PR conflict with `BD-020` / `BD-605` across M0–M1.** Once `G-WK-00` passes in week 1, `probes/r002-tierb/` does not expire until `G-WK-01` (M1 `BD-082` — or indefinitely under the default no-runner host where `G-WK-01` is `Unavailable`). Meanwhile `BD-020` (`L11976`) and `BD-605` (`L11983`) check *"every committed `Cargo.lock`"* and fail any PR where one workspace names a different FrankenSim or `asupersync` revision than another, yet `§41.6` item 6 (`L8331–8333`) does not name active probe locks. On the first 4-week FrankenSim bump in M0, `check-stack-lock` fails on `probes/r002-tierb/Cargo.lock` unless `§41.6`, `BD-020`, and `BD-605` explicitly include every active probe's committed `Cargo.lock` until its expiry/retirement record removes it from active workspaces.

**Proposed diffs (`COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`):**

```diff
--- a/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
+++ b/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
@@ -8281,2 +8281,3 @@
 `fs-exec@main` bars fs-exec from the main graph only. `xtask check-stack-lock` checks every committed `Cargo.lock`,
-including `tests/admission-smoke/a-star-check/Cargo.lock` (R5 review).
+including `tests/admission-smoke/a-star-check/Cargo.lock` (R5 review) and any active probe's committed `Cargo.lock`
+(`probes/r002-tierb/Cargo.lock` once G-WK-00 passes, until its expiry record retires it).
@@ -8331,3 +8332,4 @@
 6. **One PR per bump.** Update the stack lock and reconcile every committed workspace `Cargo.lock` in the same PR.
    Every FrankenSim bump updates both admission locks, including `tests/admission-smoke/a-star-check/Cargo.lock`,
-   and reruns X-R1-8 over all six candidates (§41.4; R5 review).
+   any active probe lock (`probes/r002-tierb/Cargo.lock` until retired), and reruns X-R1-8 over all six candidates
+   (§41.4; R5 review).
@@ -11955,2 +11957,2 @@
-| BD-008 | G-WK-00 R002 probe `probes/r002-tierb/` | WP-23 | BD-004 | The probe commits its own `.cargo/config.toml` with `[env] FRANKENSIM_DEPGRAPH_SALT = "franken-chemistry-r002-probe-v1"` ... `cargo tree` and `cargo check` through rch with that salt and the §43.1 root patches ...; the probe-scope singleton check (`cargo metadata --format-version 1 --locked` in `probes/r002-tierb/` shows exactly one `asupersync`; a planted `^0.6` requirement in the probe fails it; both arms logged; G-SUB-02 probe arm); probe receipt with cost. If the probe never resolves, that scope is recorded unavailable and BD-006 still measures the main workspace (R2 review); or the KILL-WK-03 record and its fallback |
-| BD-009 | Apple-silicon timing receipt, ≤ 8 cores, ≤ 1 h | WP-15 | BD-003 | The X-B2-1 kernel re-implemented, std only, from the §21.2 specification (`probes/w7-md-pilot/timing/SPEC.md`) as the timing half of `probes/w7-md-pilot/` (OPEN-RUNG-17 default; the second live probe, ADR-016.8); ...
+| BD-008 | G-WK-00 R002 probe `probes/r002-tierb/` | WP-23 | BD-004 | Its own `[workspace]` table in `probes/r002-tierb/Cargo.toml` (so Cargo honours its root patches independently of root `Cargo.toml`) and its own `.cargo/config.toml` with `[env] FRANKENSIM_DEPGRAPH_SALT = "franken-chemistry-r002-probe-v1"` ... On resolution, `cargo generate-lockfile` generates `probes/r002-tierb/Cargo.lock` intentionally once, committed with its BLAKE3 recorded, and `cargo tree --locked`, `cargo check --locked` and `cargo metadata --format-version 1 --locked` through rch with that salt and the §43.1 root patches leave that hash unchanged ...; the probe-scope singleton check (`cargo metadata --format-version 1 --locked` in `probes/r002-tierb/` shows exactly one `asupersync`; a planted `^0.6` requirement in the probe fails it; both arms logged; G-SUB-02 probe arm); active probe locks are checked by BD-020/BD-605 and updated on §41.6 bumps until retired; probe receipt with cost. If the probe never resolves, no lock is committed, that scope is recorded unavailable and BD-006 still measures the main workspace (R2 review); or the KILL-WK-03 record and its fallback |
+| BD-009 | Apple-silicon timing receipt, ≤ 8 cores, ≤ 1 h | WP-15 | BD-003 | Its own `[workspace]` table in `probes/w7-md-pilot/Cargo.toml`; the X-B2-1 kernel re-implemented, std only, from the §21.2 specification (`probes/w7-md-pilot/timing/SPEC.md`) as the timing half of `probes/w7-md-pilot/` (OPEN-RUNG-17 default; the second live probe, ADR-016.8); ...
```

---

### R6-agy_1-07 (Low): Fix deferred-gate mismatch in `BD-136` (`WK0`) and `BD-119` typo in `§54.16`

**Rationale.**
1. In `BD-136` (`L12200`), the `G-WK-00 failure` branch lists only *"CG1-01's worker compositions and CG1-03"* as deferred with owner `BD-079`, whereas `BD-088` (`L12100`) explicitly defers `CG2-01/02`'s worker arms with `BD-079` (`§54.3` L11265 also lists `CG2-02`'s discretised forms) and `BD-081` (`L12088`) cannot execute live-worker `CG4-03/04` arms without a worker; `BD-136`'s own `No-runner form` on the next clause already lists all three pairs (`CG1-01/03`, `CG2-01/02`, `CG4-03/04`).
2. In `§54.16` (`L11637`), the `Qualified Linux runner` row cites *"the live runner stages of BD-119 and BD-189 (§46.1; R3X review, AR01)"*. `BD-119` (`L12154`) is the probe engine + unit tests; `BD-120` (`L12156`) is the live `G-RUNG-07` pilot run (`OPEN-SUB-100` L10930 correctly cites `BD-120 and BD-189`).

**Proposed diffs (`COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`):**

```diff
--- a/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
+++ b/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
@@ -11637,1 +11637,1 @@
-| Qualified Linux runner (`linux-cgroup2`, or `linux-rlimit` if OPEN-SUB-170 qualifies it) | ... | ... and the live runner stages of BD-119 and BD-189 (§46.1; R3X review, AR01) |
+| Qualified Linux runner (`linux-cgroup2`, or `linux-rlimit` if OPEN-SUB-170 qualifies it) | ... | ... and the live runner stages of BD-120 and BD-189 (§46.1; R3X review, AR01) |
@@ -12200,1 +12200,1 @@
-| BD-136 | Activate the M1 gates (47 live) | ... **KILL-WK-03 form:** after a G-WK-00 failure, CG1-01's worker compositions and CG1-03 are published deferred with owner BD-079 and the live count is stated for the branch (§54.0 rule 2); under BD-183's **No-runner form**, ...
+| BD-136 | Activate the M1 gates (47 live) | ... **KILL-WK-03 form:** after a G-WK-00 failure, the worker arms of CG1-01/03, CG2-01/02 and CG4-03/04 are published deferred with owner BD-079 and the live count is stated for the branch (§54.0 rule 2); under BD-183's **No-runner form**, ...
```

---

## 4. Checked and Sound

### 4.1 Pinned real-code verification (`frankensim`, `asupersync`, `frankenscipy`, `franken_networkx`, `fastmcp_rust`, `doodlestein_self_releaser`)

- **`frankensim@819d36bd96`:**
  - `Cargo.toml:191`: workspace `license-file = "LICENSE"`, `LICENSE` SHA-256 `32a82e0a5754e72e51fae44b65a936c831c07376f21c90f5fb9e76897fcc3509` ("MIT License (with OpenAI/Anthropic Rider)").
  - Exact manifest closures match `§41.3`/`§41.4` and `BD-005`/`BD-007`/`BD-008`: `V0=7`, `V0+V1=8`, `V0+V1+vvreg+voi+surrogate=11`, `fs-eproc=2`, `fs-package=6`, `fs-checker=7`, `fs-crosswalk=1`, `fs-govern=7` (incl. `fs-wedge`), `fs-rand=2`, `dev-FD15=4` (zero `asupersync` across all Tier A / A\* / dev rows); `fs-material=39 + asupersync` (`build.rs` only in `fs-la`), `fs-thermal=35`, `fs-system=10`, `fs-porous=34`, `fs-conduction=45`, `fs-bo=36`.
  - Sibling external path dependencies across `crates/*/Cargo.toml` are exclusively the six siblings listed in `§32.5` / `BD-004` (`asupersync`, `franken_networkx`, `franken_numpy`, `frankenscipy`, `frankensqlite`, `frankentorch`; `frankenpandas` is not referenced).
  - `crates/fs-exec/Cargo.toml` and `crates/fs-fft/Cargo.toml` both resolve `asupersync` via `path = "../../../asupersync"`, which from `.deps/frankensim/crates/fs-{exec,fft}` resolves cleanly to `.deps/asupersync` (`BD-008`, `BD-078`); `crates/fs-fft/Cargo.toml` dev-depends on `fsci-fft` at `path = "../../../frankenscipy/crates/fsci-fft", version = "=0.4.0"`, matching `.deps/frankenscipy` at `44c93c16bd`.
  - `xtask/src/main.rs:212-223` (`CONTRACT_SECTIONS`) matches `BD-022`/`§44.5` verbatim.
  - `xtask/src/main.rs:8386-8397` and `xtask/src/depgraph.rs:85-158, :1466-1542, :1821-1918` confirm `depgraph-receipt` takes `CARGO_WORKSPACE_DIR` verbatim with no FrankenSim-root check and scopes `fs_la_closure` to the `fs-la` subtree only (`§41.7`, `BD-079`).
  - `crates/fs-la/build.rs:290-349, :386-470` confirms fail-closed panic with neither receipt nor salt, receipt-over-salt precedence, and no root/selection validation inside `build.rs` (`§41.7`, `BD-008`, `BD-079`).
  - `crates/fs-math/src/det.rs:8-11` and `crates/fs-ivl/src/lib.rs:39-59` match `§45.5`'s `EmpiricalBenchmark` vs `VerifiedInterval` distinction.
  - `crates/fs-material/src/visco.rs`, `visco/source.rs`, `visco/temperature.rs`, `visco/temperature/scalar.rs`, `visco/stress_control.rs`, `visco/modified_zener.rs`, `phase/composite.rs`, `coating.rs`, `crates/fs-thermal/src/enthalpy.rs`, `crystallization.rs`, `enthalpy/crystallization.rs`, `enthalpy/conduction.rs`, `crates/fs-system/src/system.rs`, `crates/fs-voi/src/lib.rs`: all cited APIs and signatures in `BD-079`, `BD-148`, `BD-162`, `§38.8`, and `§43.1` verified present.
- **`asupersync@9c64d5d890`:** `Cargo.toml:26` declares `version = "0.7.0"` and `license = "LicenseRef-MIT-OpenAI-Anthropic-Rider"`; `LICENSE` SHA-256 matches `32a82e0a…3509`; `src/lib.rs:502` exports `LabRuntime`/`LabConfig` by default; `frankenlab/Cargo.toml` is bin-only (`§41.3`).
- **`frankenscipy@f16c708bc`:** `Cargo.toml:28-29` declares `version = "0.5.2"` and `license = "MIT"`, while root `LICENSE` SHA-256 is `32a82e0a…3509` (rider), confirming `§41.3`/`§47.2`/`BD-026`'s root-`LICENSE` hash override. `crates/fsci-integrate/Cargo.toml` (`fsci-opt`, `fsci-runtime`, `fsci-sparse`, `nalgebra = "0.35"`), `fsci-sparse` (`rayon = "1.12.0"`), and `fsci-linalg` (`rayon = "1"`) name zero `asupersync`, confirming `§41.3` L8163 and `BD-302`.
- **`franken_networkx@ab73033517`:** `Cargo.toml:21` declares `license-file = "LICENSE"` (SHA-256 `32a82e0a…3509`); `crates/fnx-algorithms/Cargo.toml` declares `license-file = "../../LICENSE"` and `rayon = "1.10.0"`, zero `asupersync` (`§47.2`, `BD-005`, `BD-006`).
- **`fastmcp_rust@83e918637`:** `Cargo.toml` declares `version = "0.14.0"` and `asupersync = { version = "=0.6.2" }`; `rust-toolchain.toml` is `nightly-2026-08-25`, confirming `§41.3`, `§42.7`, `ADR-008`, and `ADR-110`.
- **`doodlestein_self_releaser@e58169f330`:** `dsr:6668-6675, :6727-6735` and `src/quality_gates.sh:405-407, :673-689, :732-734` confirm `dsr quality --tool <name> --work-dir <dir>` sets working directory, exports `DSR_QUALITY_RUN_DIR`, snapshots config and source before/after, and exits 1 on moving source / 2 on dry-run. (The pre-existing dirty-worktree gap is reported in `R6-agy_1-02`.)

### 4.2 Default-host §56 walk and R5 delivery fixes

- **`KILL-WK-03` and `G-WK-07` coherence:** `§2 BET-02`, `§37.5`, `§43.4`, `§43.5`, `§46.1`, `§50.1`, `§51.1`, `§54.3`, `§54.10`, `BD-082`, and Appendix K consistently separate `G-WK-07` (service-level performance, `KILL-WK-01`, `ADR-112`) from `G-WK-01` (scientific/numerical/attestation/interface admission) and name all three `KILL-WK-03` triggers (`G-WK-00` fail, `G-WK-01` `MEASURED-MISS`, and `G-WK-01` `Unavailable` at due date → `UNMEASURED-KILLED`).
- **M1 no-runner forms:** `BD-183` (host-availability record), `BD-606`, `BD-081`, `BD-082`, `BD-088`, `BD-097`, `BD-110`, `BD-130`, `BD-132`, `BD-135`, `BD-136`, `BD-186`, and `BD-607` all carry executable worker-free acceptance criteria (`BD-079` runs bounded in-process handler tests under `cargo test` via rch as build/tooling receipts only). `BD-187` is the one M2 gap (`R6-agy_1-01`).
- **`BD-005` / `BD-007` / `BD-020` / `BD-605` nested `a-star-check` isolation:** `tests/admission-smoke/Cargo.toml` sets `exclude = ["a-star-check"]`; `tests/admission-smoke/a-star-check/` declares its own `[workspace]`, intentionally generates and commits its own `Cargo.lock`, is checked by `BD-020`/`BD-605` (with a planted stale-lock test in `BD-605`), and reruns X-R1-8 on every FrankenSim bump (`§41.6`).
- **`BD-026` dev-closure licences:** `§47.2`, `G-SUB-10`, and `BD-026` consistently cover normal, build, and workspace-member dev-dependency closures (including `FD-15` and the M2 `FD-19` dev oracle) and resolve root `LICENSE` hashes from each pinned source root rather than the §32.5 0.4.0 sibling clone.
- **`BD-021` LOC debt schema & `PD-252`:** `§44.4`, `G-SUB-07`, `BD-021`, and Appendix K `PD-252` specify persisted `[[debt]]`/`[[amendment]]` fields, fixed UTC evaluation date, due-date vs day-after cutoff below budget headroom, and the ceiling correctness-fix exception cleanly.
- **`BD-187` `PROT-CS-03` card reference:** Checked against `§38.2` row 8 (`L7430`) and `§38.6` (`L7527`); `PROT-CS-03` (`load_unload` after `isothermal_hold`, M2) is intentional and distinct from M1's `PROT-CS-04` (`load_unload` only).

### 4.3 `check_beads_dag.py` in-memory plan-text mutation matrix (60 mutations, zero files created/deleted)

All 60 mutations were executed in-memory against `planning/tools/check_beads_dag.py` via `runpy.run_path` with monkeypatched `builtins.open` (`io.StringIO`). Summary of verified controls and defects:

| Category | Mutations | Observed result | Assessment |
|---|---|---|---|
| **Structure & topology** | `M02` unknown WP, `M03` dup bead ID, `M04` missing dep, `M05` topo violation, `M06` dup dep in row, `M42` bad column count, `M46` self-loop | **7/7 exit 1** (`FAIL structure` / `FAIL unknown work package`) | Sound |
| **Phase exits, orphans & M2 readiness** | `M21` drop `BD-178→BD-143`, `M22` drop `BD-558→BD-143`, `M23` drop `BD-562→BD-143`, `M24` drop `BD-187` from `BD-177`, `M28` drop `BD-180→BD-400`, `M37` `BD-110` skips `BD-142` to `BD-180`, `M38` orphan `BD-074`, `M45` range in `BD-016` deps | **8/8 exit 1** | Sound (`M45` caught only indirectly because `BD-006` orphaned; see `R6-agy_1-05`) |
| **D-003 widest & scoped manifests** | `M07` reversed `BD-172…BD-169` in D3 closure, `M10` ASCII `..` range, `M12` strip `BD-187` widest form, `M26`/`M27` gated `BD-169` as producer, `M34` scoped seed `BD-148` (`G-VV-101`), `M35` scoped seed outside widest, `M39` scoped adds edge to WK-gated `BD-161`, `M47` D3 closure drop `BD-155`, `M56` unknown `BD-999` in D3 release | **10/10 exit 1** | Sound |
| **No-runner host record & forms** | `M15` strip `No-runner` from `BD-081`, `M16` add unlisted `No-runner` to `BD-187`, `M17` swap NR recorder to `BD-082`, `M18` break `BD-183` recorder phrase, `M19`/`M20` drop `BD-183` from `BD-081`/`BD-606`, `M44` list `BD-187` without clause, `M50` non-ancestor `BD-002` in NR, `M54` drop `BD-132` from `§56.7` NR list, `M59` dual NR recorder in `BD-081` | **10/10 exit 1** | Sound |
| **Worker branches & shelving** | `M29` strip `BD-400` from `BD-169` shelved header, `M31` remove `**Shelved form**` from `BD-400`, `M32` remove `BD-400`'s shelving-record clause from `BD-180`, `M40` tamper worker prose sentence, `M41` add `BD-130→BD-078` | **5/5 exit 1** | Sound |
| **§55.1 Draws-on & Part IX citations** | `M36` unknown `BD-998` in `§56.7`, `M43` drop `WP-37` Draws-on, `M60` unknown `BD-997` in `§56.8` | **3/3 exit 1** | Sound |
| **Silent-pass bugs found (`R6-agy_1-05`)** | `M01` orphan `WP-99` in `§55.1`, `M08` garbage `FOO-999, BD-XYZ` in `BD-006` deps, `M09` garbage `GARBAGE-999` in D3 release list, `M55` reversed `BD-099…BD-090` in NR list, `M13` drop `BD-186` from `BD-016` list, `M52` gut `BD-082` form list, `M53` strip all `**KILL-WK-03 form**` markers in bead rows | **7/7 exit 0 (`ALL OK`)** | **Defects** (`R6-agy_1-05`) |
| **Expected scope boundaries (prose / syntactic limits)** | `M14`/`M58` prose counts in `§56.1`, `M25`/`M49`/`M51`/`M57` omitting a valid producer from `§56.5` prose lists, `M30`/`M33` syntactic negation (`NOT BD-400` / `rejects BD-400's §54.9 shelving record`), `M48` editing `§54.3` outside `§56` | Exit 0 (outside syntactic checker scope) | Noted; not defects |

PASS R6 DONE planning/reviews/R6_agy_1.md
