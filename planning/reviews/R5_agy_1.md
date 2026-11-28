# Plan Review R5 — `agy_1` (Convergence Confirmation: Parts VI & IX, §41–§47, Real Code, and `check_beads_dag.py`)

- **Reviewer:** `agy_1`
- **Round:** R5 (convergence confirmation)
- **Target plan:** `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` (15,054 lines; SHA-256 `147cb27f8dfdc77ca6b6f8b33659e794326dd63942113cab28a2c93e61057642`; verified byte-identical to `planning/reviews/snapshots/PLAN_R4.md` via `cmp -s`)
- **Pinned codebases checked (read-only):**
  - `frankensim@819d36bd96` (`/Users/jemanuel/projects/frankensim`)
  - `frankenscipy@f16c708bc` (`/Users/jemanuel/projects/frankenscipy`)
  - `doodlestein_self_releaser@e58169f330` (`/Users/jemanuel/projects/doodlestein_self_releaser`)
  - `franken_manim@81001ba65b` and `bb9b9fec6c` (`/Users/jemanuel/projects/franken_manim`)
  - `franken_networkx@HEAD` (`/Users/jemanuel/projects/franken_networkx`)
- **Plan checkers audited and executed (read-only):**
  - `python3 -I planning/tools/check_beads_dag.py COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` → `beads 257 edges 667`, 6 base + 37 R4 projections, 8 base + 8 R4 controls, `ALL OK` (exit 0)
  - `python3 -I planning/tools/check_plan_ids.py COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` → `defined=1708 referenced=1632 undefined=21 dup_in_K=0`, `cycles=0`, `topo_order_violations=0`
  - `python3 -I planning/tools/r3x_coverage.py planning/reviews/R3X_deep_review_external.md COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md planning/reviews` → `entries=99`, 0 missing dispositions, 0 missing citations

---

## 1. Verdict: **NOT STEADY**

**Structural reason blocking convergence:** The R3→R4 pass resolved almost all of the earlier build, confinement, heading, attestation, and scaled-fixture issues cleanly, but it introduced **two High structural defects** that sit directly on the default commit-1-in-order execution path and on the verifier meant to guard §56:

1. **Uncompletable M1 default path + broken recorder ancestry (`R5-agy_1-01`, High):** Under the plan's own fail-closed defaults (`OPEN-SUB-100` and `OPEN-SUB-170`: no qualified Linux runner; `G-WK-00` passing in week 1 because `probes/r002-tierb/` compiles via `rch` without running a worker), `§46.1` forbids spawning `fchem-fsim-worker` (`FCHEM-SUB-HOST-UNQUALIFIED`), and `BD-082`'s new no-runner form routes M1 onto the `G-WK-01` miss projection (`WK1`). Yet four downstream M1 beads (`BD-088`, `BD-097`, `BD-110`, `BD-136`) still restrict their `KILL-WK-03` fallback to the `G-WK-00` failure branch (`WK0`) and explicitly require **executing the built worker** on the `G-WK-01` miss branch — contradicting `§46.1` and deadlocking an agent following §56.4 in order. Simultaneously, naming `BD-082` as the no-runner branch recorder violates `§56.7` item 5's recorder-ancestry invariant, because `BD-082` is **not an ancestor** of six beads whose forms change under no-runner (`BD-183`, `BD-606`, `BD-081`, `BD-088`, `BD-097`, `BD-110`).
2. **Broken DAG verifier (`R5-agy_1-02`, High):** `planning/tools/check_beads_dag.py` (a) **never exits non-zero on failure** (`:522` prints `FAILURES` and exits `0`), so CI or the `§56.7` item 1 import gate treats a failing DAG as green; (b) uses a loose whole-cell substring check (`:404`, `:422`) that **falsely passes** `BD-172` even after deleting `BD-404` from its `shelved-input form` clause; (c) has **zero negative controls** exercising `released-not-edge`, `live->gated`, `recorder-not-ancestor`, or `added-touching-gated`; and (d) omits the no-runner projection, `Sall+D3`, `Sall+D3+WK1`, and `BD-187`'s freeze form — which is why `R5-agy_1-01`'s recorder-ancestry violation went undetected.

Five additional concrete wiring/specification findings (four Medium, one Low) are also actionable in the same fix pass. Once `R5-agy_1-01` and `R5-agy_1-02` (plus the four Medium wiring fixes) land cleanly, Parts VI, VII (§41–§47), and IX will be at genuine steady state.

---

## 2. Findings Table

| ID | Severity | Section | Problem | Fix |
|---|---|---|---|---|
| `R5-agy_1-01` | **High** | `§56.4` (`BD-079`, `BD-183`, `BD-081`, `BD-082`, `BD-088`, `BD-607`, `BD-097`, `BD-110`, `BD-136`), `§56.7` item 5, `§54.3` | Under the default no-runner path (`OPEN-SUB-100`/`-170`, `G-WK-00` PASS), `BD-088`, `BD-097`, `BD-110`, and `BD-136` still require executing the built worker on the `G-WK-01` miss branch (`WK1`), colliding with `§46.1` (`FCHEM-SUB-HOST-UNQUALIFIED`); and declaring `BD-082` the no-runner recorder violates `§56.7` item 5's recorder-ancestry invariant for six beads (`BD-183`, `BD-606`, `BD-081`, `BD-088`, `BD-097`, `BD-110`) | Split recording without adding any DAG edge: `BD-183` (already an ancestor of all affected M1/M2 beads) records the no-runner host-availability manifest (`KILL-SUB-03`), `BD-082` records the `WK1` M2-gating projection (`BD-148`/`-161`/`-169`), and `BD-088`, `BD-097`, `BD-110`, `BD-136` (plus `BD-079`/`BD-607` clarification) add explicit no-runner clauses |
| `R5-agy_1-02` | **High** | `planning/tools/check_beads_dag.py` (`:522`, `:212-216`, `:299-337`, `:398-466`) vs `§56.1`, `§56.7` item 5, `BD-003` | `check_beads_dag.py` exits `0` even on `FAILURES`; `:404`/`:422` falsely pass `BD-172` with `BD-404` stripped from its `shelved-input form` clause; `:433-434` omits `Sall+D3` and `Sall+D3+WK1`; the no-runner projection and `BD-187` are unmodeled; and none of the 16 negative controls tests `released-not-edge`, `live->gated`, `recorder-not-ancestor`, or `added-touching-gated` | Exit `1` when `not ok_all`; parse `shelved-input form` / `shelving record` clauses rather than whole-cell substrings; add `Sall+D3`, `Sall+D3+WK1`, `BD-187`, and the no-runner (`NR`) projection; add negative controls covering `bad_rel`, `viol`, `late_ord`/`late_proj`, `added_bad`, and mutated `BD-172` text; remove dead R3 `--patch` scaffolding |
| `R5-agy_1-03` | **Medium** | `BD-026` (`§56.3`, L11843) vs `§44.5` (L9078–9079) and `§46.5` (L9367) | `BD-026`'s `registries/trusted-boundary.toml` external-tool list omits `rch` and `sbh`, contradicting `§44.5` and causing its own undeclared-tool lint to reject `sbh check --need 20G` (`§46.5`) and `rch` | Add `rch` and `sbh` to `BD-026`'s declared external OS tools list |
| `R5-agy_1-04` | **Medium** | `§47.6` (L9624–9633), `BD-603` (L11847), `OPEN-SUB-103` (L10810) | Verified against `doodlestein_self_releaser@e58169f330` (`src/quality_gates.sh:157-205, 326-415, 732, 761-770`): `repos.yaml`'s static `required_checks:` string cannot accept a per-run `<candidate>` CLI arg, and writing a receipt/worktree inside `$work_dir` as untracked non-ignored files triggers DSR's moving-tree guard (exit 1) | Read candidate from a required env var (e.g., `"${FCHEM_CANDIDATE:?}"`, fail-closed under DSR's `bash -u` at `quality_gates.sh:406`) or `HEAD` via `-w <worktree>`, and write the clean worktree and qualification receipt outside `$work_dir` (e.g., under `DSR_QUALITY_RUN_DIR` or `$BUILD_SSD`) |
| `R5-agy_1-05` | **Medium** | `§47.2` item 3 (L9509–9525), `G-SUB-10†` (L10364), `BD-026` (L11843) | `§47.2` item 3 and `G-SUB-10†` scope `check-licenses` to the *production closure*, which excludes `fchem-process`'s M2 dev-only `fsci-integrate` (`BD-302`); and root-`LICENSE` lookup for git-pinned repos does not specify reading Cargo's git checkout of the pinned rev rather than `.deps/frankenscipy` (`0.4.0` `44c93c16bd`, `§32.5`) | Extend `check-licenses` to normal, build, and Cargo `dev-dependencies` of workspace crates, and specify resolving each pinned repo's root `LICENSE` from the resolved package's git-checkout root (or its own pinned `.deps/` fallback, never FrankenSim's `0.4.0` sibling clone) |
| `R5-agy_1-06` | **Medium** | `BD-005` (L11813), `BD-007` (L11815), `BD-020` (L11837), `BD-605` (L11844), `§41.6` (L8239–8243) | `BD-007` commits `tests/admission-smoke/a-star-check/Cargo.lock` at FrankenSim's week-1 rev, but `BD-020`, `BD-605`, and `§41.6` leave unspecified whether it is checked by `check-stack-lock` and updated in 4-week FrankenSim bump PRs (risking either a surprise bump refusal or stale A\* metadata) | Explicitly include `tests/admission-smoke/a-star-check/Cargo.lock` in `check-stack-lock` and every FrankenSim bump PR (re-running X-R1-8 on bumps), and list `exclude = ["a-star-check"]` in `tests/admission-smoke/Cargo.toml` |
| `R5-agy_1-07` | **Low** | `§44.4` (L9034–9040), `BD-021` (L11838), `G-SUB-07†` (L10361) | `DEBT-nnn` and `BUDGET-AMEND-nnn` have no declared storage file/table schema or 30-day overdue enforcement behavior in `xtask loc` | Store `[[debt]]` and `[[amendment]]` records in `registries/loc_budget.toml` with required fields (`id`, `crate`, `category`, `delta`, `rationale`, `opened_date`, `due_date ≤ opened_date + 30d`, `status`), blocking new feature growth when an open `DEBT-nnn` is overdue while still allowing correctness/security/data-integrity fixes |

---

## 3. Detailed Revisions

### `R5-agy_1-01` (High) — M1 No-runner execution contradictions (`BD-088`, `BD-097`, `BD-110`, `BD-136`, `BD-079`, `BD-607`) and broken `§56.7` item 5 recorder ancestry (`BD-183` vs `BD-082`)

#### Rationale and verified evidence
Trace a fresh agent executing `§56` in order from commit 1 under the plan's own fail-closed defaults (`OPEN-SUB-100` L10807, `OPEN-SUB-170` L10811: no qualified Linux runner; `§46.1` L9274–9285; `§46.6` L9392; `§37.3` L7087):

1. **Week 1 (`BD-008` L11816):** `probes/r002-tierb/` runs `cargo tree`, `cargo check`, and `cargo metadata` through `rch`; it never spawns a worker process. Thus `G-WK-00` **passes**, and `BD-016` (L11825) selects the **ordinary graph** (not `WK0`).
2. **Early M1 (`BD-078`..`BD-082`):** `BD-078` (L11944) and `BD-079` (L11945) build `fchem-fsim-worker`. Because no host class is qualified to run a child-process kernel or worker (`§46.1` L9280: *"every job not bounded by construction, the worker included, refuses `FCHEM-SUB-HOST-UNQUALIFIED`"*), `BD-183` (L11947), `BD-606` (L11948), `BD-081` (L11949), and `BD-082` (L11950) close in their **No-runner forms**, with `BD-082` writing the `G-WK-01` miss projection (`WK1`) to the branch manifest (`§56.7` L12277; `§54.3` L11142).
3. **Four hard contradictions downstream of `BD-081` / `BD-082`:**
   - **`BD-088` (L11961, `Deps: BD-087, BD-081`):** Its constitutive-law arms (GF-01 Prony modulus, GF-02b, GF-11, GF-54, GF-03 recovery, G-PROT-01 Hongda parity and A-8, and `e2e: J0-touch/initial touch on GF-02b`) *"run in the worker through BD-081's client"*. Its `**KILL-WK-03 form**` is restricted explicitly to `(G-WK-00 failure branch, BD-016)`, and its closing sentence asserts *"After a G-WK-01 miss the built worker's arms stay receipts, never PASS."* Under no-runner, spawning the built worker through `BD-081`'s client refuses `FCHEM-SUB-HOST-UNQUALIFIED`; the agent can close `BD-088` on neither the ordinary form nor its `G-WK-00`-only fallback.
   - **`BD-097` (L11974, `Deps: BD-095, BD-089`):** Explicitly writes `**KILL-WK-03 form** (G-WK-00 failure branch; after a G-WK-01 miss the built worker still serves this refusal test)`. Under no-runner, the built worker cannot be spawned to serve `IR → worker → reply`.
   - **`BD-110` (L12000, `Deps: BD-108, BD-081`) and `BD-082` (L11950):** `BD-110` restricts `**KILL-WK-03 form**` to `(G-WK-00 failure branch, BD-016)`, and `BD-082` (L11950) explicitly claims *"BD-110 needs no form on this branch: like BD-088's worker arms, its live-worker replay is a receipt and never a PASS until a G-WK-01 PASS exists, on every branch"*. That directly contradicts `G-WK-06†` (L10367: *"the live-worker arm is ... `Unavailable` while no qualified host can run the worker"*), `OPEN-SUB-100` (L10807), and `§54.16` (L11495: *"the live arms of BD-081, BD-082, BD-110 and BD-130"*).
   - **`BD-136` (L12061):** Its `**KILL-WK-03 form**` defers `CG1-01`/`CG1-03` only *"after a G-WK-00 failure"* and says *"after a G-WK-01 miss they keep their receipts from the built worker"*. It does not cover the no-runner `Unavailable` live arms already deferred by `BD-081` (`CG4-03`, `CG4-04` live worker arms, L11949) and `BD-088` (`CG2-01`, `CG2-02` worker arms).
   - *(Adjacent clarifications needed for unambiguous execution:)* `BD-079` (L11945) builds and unit-tests `fchem-fsim-worker` via `cargo test` through `rch` (`§46.1` L9277), so its `e2e: J0-touch/worker evaluation` should explicitly state it drives the worker request handler in-process inside `cargo test` (and `BD-607` L11971's e2e cancel-before-commit runs over `BD-081`'s lab replay transport when no qualified runner exists).
4. **Structural violation of `§56.7` item 5's recorder-ancestry invariant:**
   `§56.7` item 5 (L12274–12286) requires that *"the recording bead is an ancestor, in the projected graph, of every bead whose edges or form the branch changes"*, and `BD-081` (L11949), `BD-082` (L11950), and `§56.7` (L12277) assign no-runner recording to `BD-082`. Checking exact ancestry on the current §56 DAG (`plan_beads_parse.ancestors`):
   - `BD-082` is **NOT** an ancestor of `BD-183`, `BD-606`, `BD-081` (`BD-082` depends on `BD-081`!), `BD-088`, `BD-097`, or `BD-110` — yet `BD-183` (L11947) and `BD-081` (L11949) already direct the agent to list deferred arms *"in the branch manifest"* before `BD-082` has even run!
   - By contrast, **`BD-183`** (which already records `KILL-SUB-03` for `macos-dev`, `§46.3` L9333) **IS ALREADY an ancestor of every single one of `BD-606`, `BD-081`, `BD-082`, `BD-088`, `BD-095`, `BD-097`, `BD-110`, `BD-130`, `BD-132`, `BD-135`, `BD-136`, `BD-186`, `BD-607`, `BD-173`, `BD-177`, `BD-178`, and `BD-142`!**
   - Splitting recording cleanly — **`BD-183`** writes the **no-runner host-availability record** (its own recorder for the M1 no-runner forms, `r == cb`, matching `§56.7`'s self-recording pattern for ADR-063 shelving), while **`BD-082`** writes the **`WK1` M2-gating projection** (`BD-148`, `BD-161`, `BD-169` gated; `BD-177`/`BD-178` edges released; `BD-130`, `BD-135`, `BD-136`, `BD-173`, `BD-177`, `BD-178`, `BD-186` forms — every one of which descends from `BD-082`!) — satisfies `§56.7` item 5 on both the ordinary and projected graphs with **zero new DAG edges**.

#### Proposed diff (`COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`)

```diff
--- a/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
+++ b/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
@@ -11141,2 +11141,2 @@
-| **Acceptance** | G-WEDGE-01 rows 1–9 (§37.5). Worker: G-WK-01, -03 (an unsupported assay traced IR → worker → reply refuses without labelling a trace an observation), -04, -05, -06 (nightly), -07, -100; G-SUB-106's pipe arm (BD-081); G-WK-101 build attestation (PD-251, BD-079). Gym: G-GYM-01 (GF-01, GF-02a, GF-02b, GF-03, GF-11, GF-54) and -02 (month 4), -03 (including PD-267), -04, -11, -13, -15; G-GYM-09 and G-GYM-10 as planted refusal fixtures (their full runs are M2). Protocols: G-PROT-01, -02, -03. Rungs: G-RUNG-02 (bundle record, BD-136), -03 (closed forms), -06 (framework, no slot yet admitted), -07, -10, -14, -63 (PD-230, BD-401). Data and identity: G-DATA-03 (lineage audit before ER-E1), -05, -07, -12, -13, -14, -16, -18 (month 4) (G-DATA-05, -07, -12, -13 and -16 go live with their first M1 owners, BD-079, BD-126…BD-128; §54.0 rule 2); G-ID-03, -04. Claims: G-CLM-06. Envelopes: G-SUB-08 (both halves) and G-SUB-09 nightly (BD-183); G-SUB-100 per host class (BD-606, PD-250). 47 live G-VV gates: the 29 plus CG0-11 (closed forms; CG0-02 moved to M2, §48.14); CG1-01, -03; CG2-01, -02, -06; CG3-05, -10; CG4-03, -04; CGX-01, -02, -03 (non-MD), -05, -06, -07, -08; CGR-80 (R3X review, EP-20). **Liveness:** planted panic, hang and mid-batch cancel (G-WK-05); PD-20, PD-36, PD-44, PD-45, PD-48, PD-49, PD-50; PD-222 under GF-54; PD-121 in G-CLM-71's M1 arm; every planted loophole of the hostile set (BET-15). **Under KILL-WK-03** the branch manifest (§56.7) lists G-WK-01 and -07 as recorded (`UNMEASURED-KILLED` after a G-WK-00 failure, `MEASURED-MISS` following a measured G-WK-01 miss, `Unavailable` under the no-runner form); G-WK-03 and -05 on their client and golden-frame arms (BD-097, BD-081); G-WK-04 and -06 on their main-workspace arms; and, after a G-WK-00 failure, G-DATA-07, CG1-01's worker compositions, CG1-03 and CG2-02's discretised forms as deferred with owner BD-079. None of these arms counts as a worker `PASS` (R2 review). In the no-runner form, the golden-frame and lab-replay arms run, and the manifest records each host-dependent arm as `Unavailable` and deferred (BD-081, BD-082, BD-183, BD-606). After a measured G-WK-01 miss the built worker's runs of those arms are kept as receipts, never PASS, and any batch output is a labelled diagnostic that mints no claim and feeds no gate or score (fail-closed; §43.4; R2 ruling) |
+| **Acceptance** | G-WEDGE-01 rows 1–9 (§37.5). Worker: G-WK-01, -03 (an unsupported assay traced IR → worker → reply refuses without labelling a trace an observation), -04, -05, -06 (nightly), -07, -100; G-SUB-106's pipe arm (BD-081); G-WK-101 build attestation (PD-251, BD-079). Gym: G-GYM-01 (GF-01, GF-02a, GF-02b, GF-03, GF-11, GF-54) and -02 (month 4), -03 (including PD-267), -04, -11, -13, -15; G-GYM-09 and G-GYM-10 as planted refusal fixtures (their full runs are M2). Protocols: G-PROT-01, -02, -03. Rungs: G-RUNG-02 (bundle record, BD-136), -03 (closed forms), -06 (framework, no slot yet admitted), -07, -10, -14, -63 (PD-230, BD-401). Data and identity: G-DATA-03 (lineage audit before ER-E1), -05, -07, -12, -13, -14, -16, -18 (month 4) (G-DATA-05, -07, -12, -13 and -16 go live with their first M1 owners, BD-079, BD-126…BD-128; §54.0 rule 2); G-ID-03, -04. Claims: G-CLM-06. Envelopes: G-SUB-08 (both halves) and G-SUB-09 nightly (BD-183); G-SUB-100 per host class (BD-606, PD-250). 47 live G-VV gates: the 29 plus CG0-11 (closed forms; CG0-02 moved to M2, §48.14); CG1-01, -03; CG2-01, -02, -06; CG3-05, -10; CG4-03, -04; CGX-01, -02, -03 (non-MD), -05, -06, -07, -08; CGR-80 (R3X review, EP-20). **Liveness:** planted panic, hang and mid-batch cancel (G-WK-05); PD-20, PD-36, PD-44, PD-45, PD-48, PD-49, PD-50; PD-222 under GF-54; PD-121 in G-CLM-71's M1 arm; every planted loophole of the hostile set (BET-15). **Under KILL-WK-03** the branch manifest (§56.7) lists G-WK-01 and -07 as recorded (`UNMEASURED-KILLED` after a G-WK-00 failure, `MEASURED-MISS` following a measured G-WK-01 miss, `Unavailable` under the no-runner form); G-WK-03 and -05 on their client and golden-frame arms (BD-097, BD-081); G-WK-04 and -06 on their main-workspace arms; and, after a G-WK-00 failure, G-DATA-07, CG1-01's worker compositions, CG1-03 and CG2-02's discretised forms as deferred with owner BD-079. None of these arms counts as a worker `PASS` (R2 review). In the no-runner form, BD-183 records the host-availability manifest before BD-606, BD-081, BD-088, BD-097 and BD-110 run, BD-082 records the G-WK-01 miss projection for M2, the golden-frame, analytic and lab-replay arms run, and the manifest records each live-worker and hard-boundary arm (BD-183, BD-606, BD-081, BD-082, BD-088, BD-097, BD-110, BD-136) as `Unavailable` and deferred. After a measured G-WK-01 miss the built worker's runs of those arms are kept as receipts, never PASS, and any batch output is a labelled diagnostic that mints no claim and feeds no gate or score (fail-closed; §43.4; R2 ruling) |
@@ -11945,1 +11945,1 @@
-| BD-079 | `fchem-fsim-worker` with the §43.1 law set | WP-26 | BD-078 | Hello, Describe, Ingest, EvaluateBatch, Cancel, Ping, Shutdown; seal and stack lock checked before evaluation (INV-WK-05); ... a receipt minted in `.deps/frankensim` for FrankenSim's own root, one for another feature selection and one minted before a `Cargo.lock` change are each refused before the build (PD-251). e2e: `J0-touch`/worker evaluation |
+| BD-079 | `fchem-fsim-worker` with the §43.1 law set | WP-26 | BD-078 | Hello, Describe, Ingest, EvaluateBatch, Cancel, Ping, Shutdown; seal and stack lock checked before evaluation (INV-WK-05); ... a receipt minted in `.deps/frankensim` for FrankenSim's own root, one for another feature selection and one minted before a `Cargo.lock` change are each refused before the build (PD-251). e2e: `J0-touch`/worker evaluation (in-process over the worker's request handler inside `cargo test` through rch, so it runs without spawning an external worker process on an unqualified host; §46.1) |
@@ -11947,4 +11947,4 @@
-| BD-183 | `fchem-runtime` M1 slice: child-process watchdog and the G-SUB-09 runtime arm (ADR-016.13) | WP-24 | BD-075, BD-030 | ... **No-runner form** (OPEN-SUB-100 and OPEN-SUB-170 defaults): the bead closes on its unit tests, G-SUB-09's runtime arm, the scaled `macos-dev` arms and the recorded KILL-SUB-03 disposition; the 20 GiB arm, the full-size non-checkpointing arm and the e2e are recorded `Unavailable` (no eligible host; §46.1) and listed deferred with BD-606 in the branch manifest, never `PASS` (R3X review, AR01) |
-| BD-606 | The execution boundary by host class (§46.6; ADR-100; R3X review, AR01) | WP-24 | BD-183, BD-602 | ... **No-runner form** (OPEN-SUB-100 and OPEN-SUB-170 defaults): the bead closes on its unit and property tests, the scaled `macos-dev` and pre-launch refusal arms, and the recorded KILL-SUB-03 disposition. The `linux-cgroup2` battery and live e2e are recorded `Unavailable` and listed deferred; a qualified `linux-rlimit` runner opens only the arms its receipt covers |
-| BD-081 | Sessions, batching, streaming, cancel → drain → finalize | WP-26 | BD-080, BD-079, BD-030, BD-183 | ... **No-runner form** (OPEN-SUB-100 and OPEN-SUB-170 defaults; §46.1): golden-frame session, cancel and framing tests, the G-SUB-09 lab arm and the G-WK-100 lab-replay arm run, including stale-result refusal. Record G-WK-05's live-worker tests (including PD-36), G-WK-100's process transport, G-SUB-106's pipe arm, the live CG arms and the batch e2e as `Unavailable` and list them deferred in the branch manifest; continuum requests still refuse `FCHEM-WK-NOT-ADMITTED`. BD-082 records the no-runner disposition; only BD-016's G-WK-00 failure branch releases the BD-079 build edge (R3X review, AR01) |
-| BD-082 | G-WK-07 cost and G-WK-01 admission | WP-26 | BD-081 | ... **No-runner form** (G-WK-00 passed, OPEN-SUB-100 and OPEN-SUB-170 at their defaults): no qualified host can run the worker, so G-WK-01 and G-WK-07 are recorded `Unavailable` (no eligible host; §54.0 rule 7, a refinement of `UNMEASURED-KILLED`, never `MEASURED-MISS`) with KILL-WK-03 and its fallback; the fail-closed tests above still run, and the bead writes the G-WK-01 miss branch to the manifest (the same gated set) with that status. A host that later passes G-SUB-100 reopens the measurement there (§46.1; R3X review, AR01). **G-WK-01 miss form:** ... BD-110 needs no form on this branch: like BD-088's worker arms, its live-worker replay is a receipt and never a PASS until a G-WK-01 PASS exists, on every branch (§43.4) |
+| BD-183 | `fchem-runtime` M1 slice: child-process watchdog and the G-SUB-09 runtime arm (ADR-016.13) | WP-24 | BD-075, BD-030 | ... **No-runner form** (OPEN-SUB-100 and OPEN-SUB-170 defaults): the bead closes on its unit tests, G-SUB-09's runtime arm, the scaled `macos-dev` arms and the recorded KILL-SUB-03 disposition, and writes the no-runner host-availability entry to the branch manifest before BD-606, BD-081, BD-082, BD-088, BD-097, BD-110, BD-136 or BD-607 run (§56.7 item 5; BD-183 is an ancestor of every one of them); the 20 GiB arm, the full-size non-checkpointing arm and the e2e are recorded `Unavailable` (no eligible host; §46.1) and listed deferred with BD-606 in that manifest, never `PASS` (R3X review, AR01) |
+| BD-606 | The execution boundary by host class (§46.6; ADR-100; R3X review, AR01) | WP-24 | BD-183, BD-602 | ... **No-runner form** (OPEN-SUB-100 and OPEN-SUB-170 defaults; under BD-183's no-runner host-availability record): the bead closes on its unit and property tests, the scaled `macos-dev` and pre-launch refusal arms, and the recorded KILL-SUB-03 disposition. The `linux-cgroup2` battery and live e2e are recorded `Unavailable` and listed deferred; a qualified `linux-rlimit` runner opens only the arms its receipt covers |
+| BD-081 | Sessions, batching, streaming, cancel → drain → finalize | WP-26 | BD-080, BD-079, BD-030, BD-183 | ... **No-runner form** (OPEN-SUB-100 and OPEN-SUB-170 defaults; §46.1; under BD-183's no-runner host-availability record): golden-frame session, cancel and framing tests, the G-SUB-09 lab arm and the G-WK-100 lab-replay arm run, including stale-result refusal. Record G-WK-05's live-worker tests (including PD-36), G-WK-100's process transport, G-SUB-106's pipe arm, the live CG4-03/04 arms and the batch e2e as `Unavailable` and list them deferred in the branch manifest; continuum requests still refuse `FCHEM-WK-NOT-ADMITTED`. BD-082 records the `WK1` M2-gating projection and KILL-WK-03 disposition; only BD-016's G-WK-00 failure branch releases the BD-079 build edge (R3X review, AR01) |
+| BD-082 | G-WK-07 cost and G-WK-01 admission | WP-26 | BD-081 | ... **No-runner form** (G-WK-00 passed, OPEN-SUB-100 and OPEN-SUB-170 at their defaults; composing BD-183's no-runner host-availability record): no qualified host can run the worker, so G-WK-01 and G-WK-07 are recorded `Unavailable` (no eligible host; §54.0 rule 7, a refinement of `UNMEASURED-KILLED`, never `MEASURED-MISS`) with KILL-WK-03 and its fallback; the fail-closed tests above still run, and the bead writes the G-WK-01 miss projection (BD-148, BD-161 and BD-169 gated; BD-177 and BD-178 edges released) to the manifest with that status. A host that later passes G-SUB-100 reopens the measurement there (§46.1; R3X review, AR01). **G-WK-01 miss form:** ... On a *measured* G-WK-01 miss (qualified runner present), BD-110 needs no form because its live-worker replay is a receipt and never a PASS until a G-WK-01 PASS exists (§43.4); under the no-runner form, BD-088, BD-097, BD-110 and BD-136 run their no-runner forms under BD-183's host-availability record |
@@ -11961,1 +11961,1 @@
-| BD-088 | M1 instrument cards and known answers | WP-18 | BD-087, BD-081 | ... **KILL-WK-03 form** (G-WK-00 failure branch, BD-016): the cards pass `protocol.check`; G-GYM-02 extraction parity passes on synthetic raw traces; the closed-form known answers (GF-01's tan δ = 9/11, GF-02a, GF-03's CS = 0.3894) hold on C1 against analytic trace fixtures, with no law in `fchem-protocol`; G-PROT-01's A-3 arm still runs, since the fit-scope refusal evaluates no law (R3 review); the worker arms (G-PROT-01's parity and A-8 among them) are listed deferred with BD-079 in the branch manifest, never PASS, and a request for them refuses `FCHEM-WK-NOT-ADMITTED` (§37.5 G-WEDGE-01 row 2 fallback; R2 review). After a G-WK-01 miss the built worker's arms stay receipts, never PASS |
+| BD-088 | M1 instrument cards and known answers | WP-18 | BD-087, BD-081 | ... **KILL-WK-03 form** (G-WK-00 failure branch, BD-016): the cards pass `protocol.check`; G-GYM-02 extraction parity passes on synthetic raw traces; the closed-form known answers (GF-01's tan δ = 9/11, GF-02a, GF-03's CS = 0.3894) hold on C1 against analytic trace fixtures, with no law in `fchem-protocol`; G-PROT-01's A-3 arm still runs, since the fit-scope refusal evaluates no law (R3 review); the worker arms (G-PROT-01's parity and A-8 among them) are listed deferred with BD-079 in the branch manifest, never PASS, and a request for them refuses `FCHEM-WK-NOT-ADMITTED` (§37.5 G-WEDGE-01 row 2 fallback; R2 review). **No-runner form** (BD-183's host-availability record; §46.1): the same card, extraction-parity, analytic known-answer and G-PROT-01 A-3 arms pass; the live worker arms (GF-01 Prony, GF-02b, GF-11, GF-54, GF-03 recovery, G-PROT-01 parity and A-8, and the live GF-02b e2e) are recorded `Unavailable` and deferred in the branch manifest, never PASS, and worker requests refuse `FCHEM-WK-NOT-ADMITTED` / `FCHEM-SUB-HOST-UNQUALIFIED`. After a *measured* G-WK-01 miss (qualified runner present) the built worker's arms stay receipts, never PASS |
@@ -11971,1 +11971,1 @@
-| BD-607 | Run intents, terminal states and the shielded finalizer (§42.8; ADR-105; R3X review, AR07) | WP-20 | BD-084, BD-095 | ... e2e: a `J0-touch` study cancelled after the worker computes and before commit, then reconciled, logged |
+| BD-607 | Run intents, terminal states and the shielded finalizer (§42.8; ADR-105; R3X review, AR07) | WP-20 | BD-084, BD-095 | ... e2e: a `J0-touch` study cancelled after the worker computes and before commit, then reconciled, logged (running over BD-081's lab replay transport under BD-183's no-runner record or on the G-WK-00 failure branch) |
@@ -11974,1 +11974,1 @@
-| BD-097 | G-WK-03 end-to-end refusal (A-6) | WP-20 | BD-095, BD-089 | An unsupported assay and an unequal source state, traced IR → worker → reply, refuse without labelling a trace an observation; e2e with logged frames. **KILL-WK-03 form** (G-WK-00 failure branch; after a G-WK-01 miss the built worker still serves this refusal test): the same requests traced IR → client → `fchem-wire` golden-frame reply refuse `FCHEM-WK-NOT-ADMITTED` (§43.4 fail-closed; R2 ruling) without labelling a trace an observation; the live-worker arm is listed deferred in the branch manifest, never PASS (R2 review) |
+| BD-097 | G-WK-03 end-to-end refusal (A-6) | WP-20 | BD-095, BD-089 | An unsupported assay and an unequal source state, traced IR → worker → reply, refuse without labelling a trace an observation; e2e with logged frames. **KILL-WK-03 / No-runner form** (G-WK-00 failure branch, BD-016, or BD-183's no-runner host-availability record; after a *measured* G-WK-01 miss on a qualified runner the built worker still serves the live refusal test): the same requests traced IR → client → `fchem-wire` golden-frame reply refuse `FCHEM-WK-NOT-ADMITTED` (§43.4 fail-closed; R2 ruling) without labelling a trace an observation; the live-worker arm is listed deferred (`Unavailable` under no-runner) in the branch manifest, never PASS (R2 review) |
@@ -12000,1 +12000,1 @@
-| BD-110 | `fchem replay` and G-WK-06 | WP-29 | BD-108, BD-081 | ... Until a G-WK-01 PASS exists the live-worker arm is a qualification receipt, never a PASS (§43.4). **KILL-WK-03 form** (G-WK-00 failure branch, BD-016): `fchem replay` replays the scientific digests of main-workspace receipts and BD-081's `fchem-wire` golden-frame client sessions byte-identically at their replay scope (§45.5), each replay with its own `ExecutionReceipt` (ADR-106); the live-worker arm is listed deferred with BD-079 in the branch manifest, never PASS, and a continuum replay request refuses `FCHEM-WK-NOT-ADMITTED` (§54.3 "G-WK-04 and -06 on their main-workspace arms"; R3 review) |
+| BD-110 | `fchem replay` and G-WK-06 | WP-29 | BD-108, BD-081 | ... On a qualified runner, until a G-WK-01 PASS exists the live-worker arm is a qualification receipt, never a PASS (§43.4). **KILL-WK-03 / No-runner form** (G-WK-00 failure branch, BD-016, or BD-183's no-runner host-availability record; §46.1): `fchem replay` replays the scientific digests of main-workspace receipts and BD-081's `fchem-wire` golden-frame client sessions byte-identically at their replay scope (§45.5), each replay with its own `ExecutionReceipt` (ADR-106); the live-worker arm is listed deferred (with BD-079 on WK0, or `Unavailable` under no-runner) in the branch manifest, never PASS, and a continuum replay request refuses `FCHEM-WK-NOT-ADMITTED` (§54.3 "G-WK-04 and -06 on their main-workspace arms"; R3 review) |
@@ -12061,1 +12061,1 @@
-| BD-136 | Activate the M1 gates (47 live) | WP-28 | BD-063, BD-081, BD-089, BD-101, BD-105, BD-116, BD-114, BD-118, BD-125, BD-505, BD-502 | ... **KILL-WK-03 form:** after a G-WK-00 failure, CG1-01's worker compositions and CG1-03 are published deferred with owner BD-079 and the live count is stated for the branch (§54.0 rule 2); after a G-WK-01 miss they keep their receipts from the built worker, counted as receipts and never as PASS while the worker is unadmitted (§43.4 fail-closed; R2 review) |
+| BD-136 | Activate the M1 gates (47 live) | WP-28 | BD-063, BD-081, BD-089, BD-101, BD-105, BD-116, BD-114, BD-118, BD-125, BD-505, BD-502 | ... **KILL-WK-03 / No-runner form:** after a G-WK-00 failure, CG1-01's worker compositions, CG1-03, CG2-01/02's worker arms and CG4-03/04's live-worker arms are published deferred with owner BD-079 and the live count is stated for the branch (§54.0 rule 2); under BD-183's no-runner record, BD-079's in-process `cargo test` receipts (`CG1-01`/`CG1-03`) stay non-PASS receipts while every live-worker arm (`CG2-01`/`CG2-02` worker arms from BD-088, `CG4-03`/`CG4-04` live arms from BD-081) is published `Unavailable` and deferred with the live count stated for the branch; after a *measured* G-WK-01 miss on a qualified runner they keep their receipts from the built worker, counted as receipts and never as PASS while the worker is unadmitted (§43.4 fail-closed; R2 review) |
@@ -12274,6 +12274,8 @@
 5. **Branch manifest (R2 review).** A fallback or freeze branch is a recorded projection of this graph, written by
    the bead that selects it before any bead whose edges or form it changes runs: BD-016 for a G-WK-00 failure, BD-082
    for a measured G-WK-01 miss, BD-143 for the D-003 freeze (scoped by default, §56.5; R4 review), composing any
-   worker branch already recorded. BD-082's no-runner form uses the G-WK-01 miss projection with its live arms
-   marked `Unavailable` and KILL-WK-03 `UNMEASURED-KILLED` (§46.1). The
+   worker branch already recorded. On the no-runner path (OPEN-SUB-100 and OPEN-SUB-170 defaults, §46.1), BD-183 writes
+   the M1 no-runner host-availability record before BD-606, BD-081, BD-082, BD-088, BD-097, BD-110, BD-136 or BD-607
+   run (BD-183 is an ancestor of every one of them), and BD-082 composes the G-WK-01 miss projection for M2 with live
+   worker arms marked `Unavailable` and KILL-WK-03 `UNMEASURED-KILLED`. The
```

---

### `R5-agy_1-02` (High) — `planning/tools/check_beads_dag.py` exits `0` on `FAILURES`, false-passes broken `BD-172` shelving text, omits `Sall+D3` / `Sall+D3+WK1` / no-runner / `BD-187`, and lacks negative controls for core `§56.7` item 5 predicates

#### Rationale and verified evidence
Auditing every line of `planning/tools/check_beads_dag.py` (`1–522`) against `§56.1`, `§56.7` item 5, and `BD-003`:

1. **Always exits `0` on failure (`check_beads_dag.py:53-56, :522`):** `fail(msg)` sets `ok_all = False`, and `:522` prints `'\nALL OK' if ok_all else '\nFAILURES'`, then terminates normally with exit status `0` (there is no `sys.exit` or `SystemExit` anywhere in the file). Any CI wrapper or `§56.7` item 1 import gate checking `$?` treats a broken DAG as green.
2. **False-pass bug in R4 shelving text checks (`check_beads_dag.py:404, :422`) and synthetic R4 controls (`:451-456`):**
   - Line 404 computes `with_form = {k for k in sci if k != drop and 'shelved-input form' in done[k] and mod in done[k]}`. On `BD-172` (L12178), `BD-403` and `BD-404` appear twice: first in ordinary text (`with BD-403's surface state and BD-404's structural-state slot`, offsets 219 and 246), then in the `shelved-input form` clause (`under BD-403's or BD-404's shelved form`, offsets 405 and 417). Verified in Python: stripping `BD-404` completely from `BD-172`'s `shelved-input form` clause still leaves `'shelved-input form' in done['BD-172'] and 'BD-404' in done['BD-172'] == True`! Line 422 (`'shelving record' not in done[r] or mod not in done[r]`) has the same whole-cell substring flaw.
   - Because R4 negative controls (`:451-456`) pass `drop=dep_` instead of mutating `done[dep_]`, they never exercise the text matcher at all.
3. **Zero negative controls for four of `check()`'s core predicates (`:251-276`, `:299-337`, `:442-465`):**
   - Base controls (`:302-335`) fire ONLY `orph` (4 controls) and `m2_early` (4 controls).
   - R4 controls (`:444-463`) recompute `br['gated'] = closure(...)`, so ALL 8 fire ONLY `exits-gated`.
   - **Zero negative controls** ever test `bad_rel` (`released-not-edge`), `viol` (`live->gated` on a manifest whose `gated` set leaves a live bead pointing into it), `late_ord`/`late_proj` (`recorder-not-ancestor` in ordinary or projected graph — explicitly required by `BD-003` L11811 and `§56.7` L12285!), or `added_bad` (`added-touching-gated`).
4. **Omitted compositions and unmodeled forms:**
   - `:433-434` runs 7 `Sall` compositions (`allsh`, `+WK0`, `+WK1`, `+D3S`, `+D3S+WK0`, `+D3S+WK1`, `+D3+WK0`), omitting **`comb_flat(allsh, D3)` (`Sall+D3`)** and **`comb_flat(allsh, D3, WK1)` (`Sall+D3+WK1`)**, contradicting `§56.7` item 5 (L12321) and `§56.1` (L11774).
   - The **No-runner projection** (`NR`, with `BD-183` recording M1 forms + `BD-082` recording `WK1`) is completely unmodeled, which is why `R5-agy_1-01`'s recorder-ancestry bug went undetected.
   - `:216` omits `BD-187` from `D3['forms']` even though `BD-187` (L12185) explicitly defines a widest D-003 freeze behavior (*"or, under the D-003 freeze branch with no `fchem-durability`..."*).
   - `:3-4, :26, :30-43, :171-175, :312` carry obsolete R3 `--patch` / `PROPOSED` scaffolding that should be removed now that those edges are committed in §56.

#### Proposed diff (`planning/tools/check_beads_dag.py` and `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`)

```diff
--- a/planning/tools/check_beads_dag.py
+++ b/planning/tools/check_beads_dag.py
@@ -211,7 +211,11 @@
 WK_COMMON_REL = E(177, 169) | E(178, 148, 161)
 WK0 = dict(name='WK0', rec={'BD-016'}, seeds=B(78, 79) | WK_COMMON_GATED, released=E(81, 79) | WK_COMMON_REL,
            added=set(), forms=B(81, 82, 88, 97, 110, 130, 135, 136, 173, 177, 178, 186))
 WK1 = dict(name='WK1', rec={'BD-082'}, seeds=set(WK_COMMON_GATED), released=set(WK_COMMON_REL), added=set(),
            forms=B(130, 135, 136, 173, 177, 178, 186))
-D3 = dict(name='D3', rec={'BD-143'}, seeds=d3_seeds, released=d3_rel, added=d3_add, forms=B(176, 177, 178, 180))
+NR_HOST = dict(name='NRh', rec={'BD-183'}, seeds=set(), released=set(), added=set(),
+               forms=B(183, 606, 81, 82, 88, 97, 110, 136, 607))
+D3 = dict(name='D3', rec={'BD-143'}, seeds=d3_seeds, released=d3_rel, added=d3_add, forms=B(176, 177, 178, 180, 187))
 for br in (WK0, WK1, D3):
     br['parts'] = [br]
     br['gated'] = closure(br['seeds'], br['released'])
@@ -285,3 +289,4 @@
-    return ok, dict(orph=orph, own_miss=own_miss, m2_early=m2_early, g=g, live=live)
+    return ok, dict(bad_rel=bad_rel, viol=viol, added_bad=added_bad, orph=orph, own_miss=own_miss,
+                    late_ord=late_ord, late_proj=late_proj, lost=lost, gated_exits=gated_exits,
+                    m2_early=m2_early, g=g, live=live)
@@ -335,4 +340,26 @@
     controls.append(not ok)
+# Explicit negative controls for §56.7 item 5 predicates (released-not-edge, live->gated, recorder-not-ancestor, added-touching-gated)
+br = dict(WK1); br['released'] = WK1['released'] | E(162, 161); br['parts'] = [br]
+ok, info = check(br, quiet=True)
+print('  WK1 with non-edge BD-162 -> BD-161 released -> bad_rel', info['bad_rel'], '->', 'refused' if (not ok and info['bad_rel']) else 'NOT REFUSED')
+controls.append(not ok and bool(info['bad_rel']))
+br = dict(WK1); br['released'] = WK1['released'] - E(177, 169); br['parts'] = [br]  # keep gated set without recomputing closure -> direct live->gated
+ok, info = check(br, quiet=True)
+print('  WK1 leaving live BD-177 -> gated BD-169 -> viol', info['viol'], '->', 'refused' if (not ok and info['viol']) else 'NOT REFUSED')
+controls.append(not ok and bool(info['viol']))
+br = dict(WK1); br['forms'] = WK1['forms'] | B(81, 88); br['parts'] = [br]  # BD-082 is not an ancestor of BD-081 or BD-088
+ok, info = check(br, quiet=True)
+print('  WK1 with BD-082 recording BD-081/BD-088 -> late_proj', info['late_proj'], '->', 'refused' if (not ok and info['late_proj']) else 'NOT REFUSED')
+controls.append(not ok and bool(info['late_proj']))
+br = dict(D3); br['added'] = D3['added'] | E(180, 155); br['parts'] = [br]
+ok, info = check(br, quiet=True)
+print('  D3 adding edge to gated BD-155 -> added_bad', info['added_bad'], '->', 'refused' if (not ok and info['added_bad']) else 'NOT REFUSED')
+controls.append(not ok and bool(info['added_bad']))
 if not all(controls):
     fail('a negative control was not refused')
@@ -398,12 +425,21 @@
-def shelving(mod, drop=None, records_as_science=False):
+def _has_shelved_input_clause(text, mod):
+    """Match mod inside the sentence/clause carrying 'shelved-input form', not an earlier unrelated mention."""
+    return any(mod in seg for seg in re.findall(r'shelved-input form[^;.]*', text))
+
+def _has_shelving_record_clause(text, mod):
+    """Match mod inside the sentence/clause carrying 'shelving record'."""
+    return any(mod in seg for seg in re.findall(r'[^;.]*shelving record[^;.]*', text))
+
+def shelving(mod, drop=None, records_as_science=False, done_override=None):
     """Single-shelving manifest for module bead mod; drop = a science dependent whose shelved-input form is removed;
     records_as_science = read every record edge as a science edge (a negative control)."""
+    dmap = done_override if done_override is not None else done
     recs = set() if records_as_science else set(RECORDS)
     rec_edges = sorted(k for k in succ[mod] if k in recs)
     sci = sorted(k for k in succ[mod] if k not in recs)
-    with_form = {k for k in sci if k != drop and 'shelved-input form' in done[k] and mod in done[k]}
+    with_form = {k for k in sci if k != drop and _has_shelved_input_clause(dmap[k], mod)}
     br = dict(name='S' + mod[3:], rec={mod}, seeds=set(sci) - with_form, released=set(), added=set(),
               forms={mod} | with_form)
@@ -422,16 +458,22 @@
-    unrec = [r for r in rec_edges if 'shelving record' not in done[r] or mod not in done[r]]
+    unrec = [r for r in rec_edges if not _has_shelving_record_clause(done[r], mod)]
     if unrec:
         fail(f'{mod}: record edge from {unrec} whose Done when does not accept the shelving record')
-r4_cases = [D3S, comb_flat(D3S, WK0), comb_flat(D3S, WK1)]
+NR_HOST['parts'] = [NR_HOST]; NR_HOST['gated'] = set()
+NR = comb_flat(NR_HOST, WK1); NR['name'] = 'NR'
+r4_cases = [D3S, comb_flat(D3S, WK0), comb_flat(D3S, WK1), NR, comb_flat(D3, NR), comb_flat(D3S, NR)]
 for mod in SHELVABLE:
     s = SH[mod]
     r4_cases += [s, comb_flat(s, WK0), comb_flat(s, WK1), comb_flat(s, D3), comb_flat(s, D3, WK0),
                  comb_flat(s, D3, WK1), comb_flat(s, D3S), comb_flat(s, D3S, WK0), comb_flat(s, D3S, WK1)]
 if SH:
     allsh = comb_flat(*SH.values())
     allsh['name'] = 'Sall'
-    r4_cases += [allsh, comb_flat(allsh, WK0), comb_flat(allsh, WK1), comb_flat(allsh, D3S),
-                 comb_flat(allsh, D3S, WK0), comb_flat(allsh, D3S, WK1), comb_flat(allsh, D3, WK0)]
+    r4_cases += [allsh, comb_flat(allsh, WK0), comb_flat(allsh, WK1), comb_flat(allsh, NR),
+                 comb_flat(allsh, D3), comb_flat(allsh, D3, WK0), comb_flat(allsh, D3, WK1), comb_flat(allsh, D3, NR),
+                 comb_flat(allsh, D3S), comb_flat(allsh, D3S, WK0), comb_flat(allsh, D3S, WK1), comb_flat(allsh, D3S, NR)]
@@ -464,2 +506,8 @@
+# Mutated-text control: stripping BD-404 from BD-172's shelved-input clause (while keeping its earlier BD-404 mention) must refuse S404
+dmut = dict(done)
+dmut['BD-172'] = dmut['BD-172'].replace("under BD-403's or BD-404's shelved form", "under BD-403's shelved form")
+br, _, _ = shelving('BD-404', done_override=dmut)
+ok, info = check(br, quiet=True)
+print('  BD-404 shelved after stripping BD-404 from BD-172 shelved-input clause ->', 'refused' if not ok else 'NOT REFUSED')
+r4_controls.append(not ok)
 if not all(r4_controls):
     fail('an R4 negative control was not refused')
@@ -521,2 +569,3 @@
 print('largest WP SCC', len(big), 'outside', sorted(set(gw) - set(big)))
 print('\nALL OK' if ok_all else '\nFAILURES')
+sys.exit(0 if ok_all else 1)
```

*(Also update `§56.1` L11768–11777 to record the added no-runner projection, full `Sall` matrix, and strengthened negative controls once `check_beads_dag.py` is updated.)*

---

### `R5-agy_1-03` (Medium) — `BD-026` omits `rch` and `sbh` from `registries/trusted-boundary.toml`

#### Rationale and verified evidence
`§44.5` (L9073–9079) specifies that `registries/trusted-boundary.toml` (created and checked by `BD-026`, extended by `BD-606`) lists *"the external OS tools the plan runs, which are `systemd-run`, `kill`, `ps` (the `macos-dev` sampler), `timeout`, `git`, `dsr`, `rch` and `sbh` (§46.3, §46.5, §46.6, §47.6)."* `§46.5` (L9367) runs `sbh check --need 20G` before heavy lanes, and `xtask` wraps every Cargo command through `rch`. Yet `BD-026` (L11843) lists only `git`, `dsr`, `kill`, `ps` and `timeout` (with `systemd-run` added by `BD-606`), omitting both `rch` and `sbh` while simultaneously requiring its clean-room lint to fail *"a planted process call to a tool the registry does not declare"*.

#### Proposed diff (`COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`)

```diff
--- a/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
+++ b/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
@@ -11843,1 +11843,1 @@
-| BD-026 | `xtask check-licenses` and the clean-room lint | WP-27 | BD-020 | ... creates and checks `registries/trusted-boundary.toml` (§44.5: std, the asupersync closure, the FrankenSim crates, the G-SUB-10 transitive registry packages and the declared external OS tools `git`, `dsr`, `kill`, `ps` and `timeout`, with `systemd-run` added by BD-606 and `prlimit` declared there only if OPEN-SUB-170 admits it; R4 review); an FFI or process link to an external chemistry tool outside `tests/oracles/` fails, and so does a planted process call to a tool the registry does not declare (G-SUB-10, G-SUB-11) |
+| BD-026 | `xtask check-licenses` and the clean-room lint | WP-27 | BD-020 | ... creates and checks `registries/trusted-boundary.toml` (§44.5: std, the asupersync closure, the FrankenSim crates, the G-SUB-10 transitive registry packages and the declared external OS tools `git`, `dsr`, `rch`, `sbh`, `kill`, `ps` and `timeout`, with `systemd-run` added by BD-606 and `prlimit` declared there only if OPEN-SUB-170 admits it; R4 review); an FFI or process link to an external chemistry tool outside `tests/oracles/` fails, and so does a planted process call to a tool the registry does not declare (G-SUB-10, G-SUB-11) |
```

---

### `R5-agy_1-04` (Medium) — DSR `quality` hosting contract in `§47.6`, `BD-603`, and `OPEN-SUB-103` mismatches `doodlestein_self_releaser@e58169f330`

#### Rationale and verified evidence
Inspecting `doodlestein_self_releaser@e58169f330` (`dsr:6627-6754` and `src/quality_gates.sh:157-205, 252-320, 326-415, 689, 732-770`) shows two concrete hosting traps for a fresh agent implementing `BD-603`:

1. **Static `required_checks:` string cannot carry a literal `<candidate>` placeholder:** `dsr quality --tool franken_chemistry [-w <dir>]` (`dsr:6668-6735`) accepts no candidate-commit argument; `qg_get_checks` (`src/quality_gates.sh:252, 310-318`) reads a static YAML array of shell strings and runs each command verbatim with `bash --noprofile --norc -u -o pipefail -s` (`src/quality_gates.sh:406-407`). A `repos.yaml` entry therefore passes the candidate either via a required environment variable (e.g., `cargo xtask dsr-qualify "${FCHEM_CANDIDATE:?set FCHEM_CANDIDATE}"`, which fails closed under DSR's `-u`) or as `HEAD` when invoked with `--work-dir <candidate-worktree>`.
2. **Writing the qualification receipt or clean worktree inside `$work_dir` breaks DSR's moving-tree guard (exit 1):** `_qg_source_snapshot "$work_dir"` (`src/quality_gates.sh:173-190, 689, 762-770`) hashes `git ls-files --stage` **and** `git ls-files --others --exclude-standard` (all untracked non-ignored files) before and after running checks, and fails the aggregate (`moving=true`, exit 1) on any delta. Meanwhile DSR already exports `DSR_QUALITY_RUN_DIR="$run_dir"` to each check (`src/quality_gates.sh:732`). Specifying that `xtask dsr-qualify` places both the clean worktree and the qualification receipt **outside `$work_dir`** (under `$BUILD_SSD` and `DSR_QUALITY_RUN_DIR` or an explicit out-of-tree receipt directory) ensures honest runs pass DSR's snapshot check while a planted tree mutation still trips exit 1.

#### Proposed diff (`COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`)

```diff
--- a/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
+++ b/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
@@ -9624,9 +9624,12 @@
-   - *The run.* It takes an immutable candidate commit, exports that commit's tree into a clean worktree and runs
-     `cargo xtask ci` there through the sanctioned rch path.
-   - *The receipt.* It writes a **qualification receipt** bound to the candidate commit and tree hash, every
-     `Cargo.lock`, `franken-stack.lock`, the toolchain, the features, the fixture and policy digests, the exact
-     commands with their exit statuses, and the log hashes.
-   - *How DSR hosts it.* Through `dsr quality --tool franken_chemistry`, with `cargo xtask dsr-qualify <candidate>` as
-     that tool's one `required_checks:` entry in `repos.yaml`. DSR's aggregate receipt is kept beside the qualification
-     receipt, and both must name the same tree; a tree change during the run fails DSR's aggregate (exit 1), and
+   - *The run.* It takes an immutable candidate commit, exports that commit's tree into a clean worktree outside the
+     checked `$work_dir` (under `$BUILD_SSD`) and runs `cargo xtask ci` there through the sanctioned rch path.
+   - *The receipt.* It writes a **qualification receipt** outside `$work_dir` (into `$DSR_QUALITY_RUN_DIR` when hosted
+     by DSR, or an explicit out-of-tree receipt path, so untracked files never dirty DSR's before/after
+     `_qg_source_snapshot`) bound to the candidate commit and tree hash, every `Cargo.lock`, `franken-stack.lock`, the
+     toolchain, the features, the fixture and policy digests, the exact commands with their exit statuses, and the log
+     hashes.
+   - *How DSR hosts it.* Through `dsr quality --tool franken_chemistry`, with the static `required_checks:` entry in
+     `repos.yaml` reading the candidate from a required environment variable (`cargo xtask dsr-qualify
+     "${FCHEM_CANDIDATE:?}"`, fail-closed under DSR's `bash -u`, `src/quality_gates.sh:406`) or `HEAD` inside
+     `--work-dir`. DSR's aggregate receipt is kept beside the qualification receipt, and both must name the same tree; a
+     tree change during the run fails DSR's aggregate (exit 1), and
@@ -10810,1 +10810,1 @@
-| OPEN-SUB-103† | How the installed `dsr` hosts the `xtask dsr-qualify` adapter (§47.6; ADR-103). FACT: DSR `e58169f330` lists no `ci` command, and its dispatcher routes `quality` (`src/quality_gates.sh`) | operator | DSR hosts the adapter through `dsr quality --tool franken_chemistry`, with `cargo xtask dsr-qualify <candidate>` as the tool's one `required_checks:` entry in `repos.yaml`; DSR's aggregate receipt is kept beside the qualification receipt, and both must name the same tree. [U] until BD-603 runs it once; until then the adapter runs on the owner's host through rch, on the same command path. Never GitHub Actions (R3X review, AR04) | One adapter run hosted by `dsr quality` on a build host | M0 (BD-603) |
+| OPEN-SUB-103† | How the installed `dsr` hosts the `xtask dsr-qualify` adapter (§47.6; ADR-103). FACT: DSR `e58169f330` lists no `ci` command, and its dispatcher routes `quality` (`src/quality_gates.sh`) | operator | DSR hosts the adapter through `dsr quality --tool franken_chemistry`, with `cargo xtask dsr-qualify "${FCHEM_CANDIDATE:?}"` (or `HEAD` via `--work-dir`) as the tool's static `required_checks:` entry in `repos.yaml`, exporting the clean worktree and writing the qualification receipt outside `$work_dir` (e.g., into `$DSR_QUALITY_RUN_DIR` / `$BUILD_SSD`) so DSR's before/after `_qg_source_snapshot` stays clean; DSR's aggregate receipt is kept beside the qualification receipt, and both must name the same tree. [U] until BD-603 runs it once; until then the adapter runs on the owner's host through rch, on the same command path. Never GitHub Actions (R3X review, AR04) | One adapter run hosted by `dsr quality` on a build host | M0 (BD-603) |
@@ -11847,1 +11847,1 @@
-| BD-603 | DSR qualification adapter and compare-and-swap integration (§47.6; ADR-103; R3X review, AR04) | WP-23 | BD-027 | `xtask dsr-qualify <candidate>` exports the candidate tree into a clean worktree, runs `cargo xtask ci` through rch and writes the qualification receipt (candidate commit and tree hash, every lock, toolchain, features, fixture and policy digests, commands with exit statuses, log hashes). DSR hosts it through `dsr quality --tool franken_chemistry`, with the adapter as that tool's `required_checks:` entry (OPEN-SUB-103); one hosted run fixes that default. ... |
+| BD-603 | DSR qualification adapter and compare-and-swap integration (§47.6; ADR-103; R3X review, AR04) | WP-23 | BD-027 | `xtask dsr-qualify <candidate>` exports the candidate tree into a clean worktree outside `$work_dir` (under `$BUILD_SSD`), runs `cargo xtask ci` through rch and writes the qualification receipt outside `$work_dir` (into `$DSR_QUALITY_RUN_DIR` when hosted by DSR, or an explicit receipt path, so DSR's before/after `_qg_source_snapshot` never flags the receipt as a moving tree) with candidate commit and tree hash, every lock, toolchain, features, fixture and policy digests, commands with exit statuses, log hashes. DSR hosts it through `dsr quality --tool franken_chemistry`, with `cargo xtask dsr-qualify "${FCHEM_CANDIDATE:?}"` (or `HEAD` under `--work-dir`) as that tool's static `required_checks:` entry (OPEN-SUB-103); one hosted run fixes that default. ... |
```

---

### `R5-agy_1-05` (Medium) — `xtask check-licenses` closure scope and repository-root `LICENSE` lookup for FD-19 (`frankenscipy`)

#### Rationale and verified evidence
1. **Dev-dependency closure gap (`§47.2` L9509, `G-SUB-10†` L10364 vs `BD-026` L11843 and `BD-302` L12192):** Both `§47.2` item 3 (L9509) and `G-SUB-10†` (L10364) scope `xtask check-licenses` to *"the production closure"*. At M2 (`BD-302`, L12192), `fchem-process` pins FD-19 (`frankenscipy`, `fsci-integrate`) **strictly as a `[dev-dependencies]` oracle** (normal dep enters only at M3 with `fchem-rung-md`), and `BD-302` requires the bump PR to map every frankenscipy package to the registered rider text (`§41.3`). Without including workspace crates' Cargo `[dev-dependencies]` (FD-15 and M2 FD-19) in `check-licenses`, an agent following `§47.2` skips `fsci-integrate` in M2.
2. **Root-`LICENSE` resolution path (`§47.2` L9522):** At `frankenscipy@f16c708bc`, `Cargo.toml:29` declares `license = "MIT"` (inherited by `crates/fsci-integrate/Cargo.toml:5` with no `license-file`), while repo-root `LICENSE:1-40` carries the OpenAI/Anthropic rider. When `fsci-integrate` is consumed as a Cargo git dependency, its root `LICENSE` sits at `<cargo-git-checkout-root>/LICENSE` (resolved by walking up from `manifest_path` to the git checkout root, or from FD-19's own pinned `.deps/` fallback under `OPEN-SUB-01`) — **never** from FrankenSim's sibling `.deps/frankenscipy` clone, which `BD-004` (L11812) and `§32.5` pin at `0.4.0` (`44c93c16bd`) solely to load FrankenSim's xtask workspace.

#### Proposed diff (`COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`)

```diff
--- a/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
+++ b/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
@@ -9509,2 +9509,3 @@
-3. **Code licences.** `xtask check-licenses` reads `cargo metadata` `license` and `license_file` over the production
-   closure and maps every package to a licence text registered by BLAKE3 hash in `registries/licences.toml`. A
+3. **Code licences.** `xtask check-licenses` reads `cargo metadata` `license` and `license_file` over every workspace's
+   normal, build and Cargo `dev-dependencies` closures (covering dev-only FD-15 and M2 FD-19 alongside production
+   crates) and maps every package to a licence text registered by BLAKE3 hash in `registries/licences.toml`. A
@@ -9521,4 +9522,6 @@
    `f16c708bc`), while its `LICENSE` is byte-identical to the three above (FD-19, §41.3; R4 review). The check
-   therefore also hashes the root `LICENSE` of every repository pinned in `franken-stack.lock`; when that file is a
-   registered rider text, every package from the repository maps to the rider text, whatever its SPDX field says, and
-   a frankenscipy package mapped to plain MIT fails (planted in BD-026). Both fields null, an unmapped identifier or
+   therefore also hashes the root `LICENSE` of every repository pinned in `franken-stack.lock`, resolved from the
+   resolved package's Cargo git checkout root (or that FD row's own pinned `.deps/` fallback, never FrankenSim's
+   `0.4.0` `.deps/frankenscipy` sibling clone from §32.5); when that file is a registered rider text, every package
+   from the repository maps to the rider text, whatever its SPDX field says, and a frankenscipy package mapped to plain
+   MIT fails (planted in BD-026). Both fields null, an unmapped identifier or
@@ -10364,1 +10364,1 @@
-| G-SUB-10† | Supply chain (§47.2) | `xtask` | Every CI run | `confined_to`, forbidden packages and feature ceilings hold; `xtask check-licenses` passes over the production closure; transitive registry crates are locked, licence-checked and listed (§47.1–§47.2) | G-SUB-10 report | Block merge |
+| G-SUB-10† | Supply chain (§47.2) | `xtask` | Every CI run | `confined_to`, forbidden packages and feature ceilings hold; `xtask check-licenses` passes over the production, build and Cargo dev-dependency closures; transitive registry crates are locked, licence-checked and listed (§47.1–§47.2) | G-SUB-10 report | Block merge |
```

---

### `R5-agy_1-06` (Medium) — Pin-bump and `check-stack-lock` lifecycle of `tests/admission-smoke/a-star-check/Cargo.lock` (`BD-005`, `BD-007`, `BD-020`, `BD-605`, `§41.6`)

#### Rationale and verified evidence
`BD-007` (L11815) commits `tests/admission-smoke/a-star-check/Cargo.lock` naming six FrankenSim crates (`fs-eproc`, `fs-package`, `fs-checker`, `fs-crosswalk`, `fs-govern`, `fs-rand`) at FrankenSim's week-1 `rev =`. Meanwhile:
- `BD-020` (L11837) and `§41.5` (L8193–8196) check every committed `Cargo.lock` against `franken-stack.lock`, and `BD-605` (L11844) / `§41.6` rules 5–6 (L8239–8243) require one rev per project across every workspace's `Cargo.lock`.
- `BD-019` (L11835) explicitly enumerates its four workspaces (`harness`, `main`, `worker`, `mcp`), excluding `a-star-check/`, whereas `BD-020`, `BD-605`, and `§41.6` do not explicitly state whether `a-star-check/Cargo.lock` is included in `check-stack-lock` and updated on every 4-week FrankenSim bump PR.
- Including `tests/admission-smoke/a-star-check/Cargo.lock` explicitly in `check-stack-lock` and in every FrankenSim bump PR (re-running the X-R1-8 closure check on all six A\* crates per `§41.4` L8119), and adding `exclude = ["a-star-check"]` to `tests/admission-smoke/Cargo.toml` alongside `a-star-check/`'s own `[workspace]` table, prevents both a surprise week-4 bump refusal and stale A\* metadata.

#### Proposed diff (`COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`)

```diff
--- a/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
+++ b/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
@@ -8242,2 +8242,3 @@
-6. **One PR per bump.** The lock, every `Cargo.lock`, the singleton proof (A-10 "after every sibling bump"), all journey
-   receipts and the CG5 goldens re-run together. A shifted golden follows §45.4. Any failure keeps the old pin.
+6. **One PR per bump.** The lock, every committed `Cargo.lock` (main, `tests/admission-smoke/`,
+   `tests/admission-smoke/a-star-check/`, worker and MCP), the singleton proof (A-10 "after every sibling bump"),
+   all journey receipts and the CG5 goldens re-run together. A shifted golden follows §45.4. Any failure keeps the old pin.
@@ -11813,1 +11813,1 @@
-| BD-005 | G-SUB-01 compile receipt | WP-23 | BD-004 | ... The two members share one committed `Cargo.lock` and the main workspace's root patch (§42.7). ... |
+| BD-005 | G-SUB-01 compile receipt | WP-23 | BD-004 | ... The two members share one committed `Cargo.lock` and the main workspace's root patch (§42.7), with `exclude = ["a-star-check"]` so BD-007's nested workspace stays decoupled. ... |
@@ -11815,1 +11815,1 @@
-| BD-007 | X-R1-8 metadata check for the A\* crates and fs-rand | WP-23 | BD-004 | ... Its lock is generated intentionally once (`cargo generate-lockfile`) and committed with its BLAKE3; `cargo metadata --format-version 1 --locked` through rch, run from inside it, leaves that hash unchanged; closure report for each crate; each FD row admitted or its feature off (ADR-016.11), an admitted row joining `tier-a-smoke` and G-SUB-01 at its FD admission (BD-005); OPEN-SUB-03 closed by ADR or its default recorded |
+| BD-007 | X-R1-8 metadata check for the A\* crates and fs-rand | WP-23 | BD-004 | ... Its lock is generated intentionally once (`cargo generate-lockfile`) and committed with its BLAKE3; `cargo metadata --format-version 1 --locked` through rch, run from inside it, leaves that hash unchanged; closure report for each crate; `check-stack-lock` (BD-020, BD-605) checks this lock with the other workspaces and every FrankenSim bump PR updates it together with `tests/admission-smoke/Cargo.lock` (§41.6 rule 6), re-running the A\* closure check (§41.4); each FD row admitted or its feature off (ADR-016.11), an admitted row joining `tier-a-smoke` and G-SUB-01 at its FD admission (BD-005); OPEN-SUB-03 closed by ADR or its default recorded |
```

---

### `R5-agy_1-07` (Low) — Missing storage schema and 30-day overdue enforcement rule for `DEBT-nnn` and `BUDGET-AMEND-nnn` (`§44.4`, `BD-021`)

#### Rationale and verified evidence
`§44.4` (L9034–9040), `BD-021` (L11838), `G-SUB-07†` (L10361), and `PD-252` (L14759) align consistently on the `DEBT-nnn` correctness-fix exception and `BUDGET-AMEND-nnn` owner amendment, but none of them names where those records are persisted, what schema fields `xtask loc` validates, or what `xtask loc` enforces when an open `DEBT-nnn` passes its 30-day due date. Declaring `[[debt]]` and `[[amendment]]` tables in `registries/loc_budget.toml` keeps `BD-021` and `PD-252` deterministic.

#### Proposed diff (`COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`)

```diff
--- a/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
+++ b/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
@@ -9037,4 +9037,7 @@
   **LOC is a diagnostic, not a barrier to correctness (ADR-118; R3X review, AR23).** A correctness, security or
   data-integrity fix merges at any budget level, ceiling included, with a `DEBT-nnn` complexity-debt record: what grew,
-  why, and the repayment (a refactor, a `BUDGET-AMEND` or a semantic extraction) due within 30 days. A required
-  positive-LOC fix therefore never deadlocks. `xtask loc` reports LOC beside measured maintenance and build costs
+  why, and the repayment (a refactor, a `BUDGET-AMEND` or a semantic extraction) due within 30 days, stored as a
+  `[[debt]]` entry (`id`, `crate`, `category`, `delta`, `rationale`, `opened_date`, `due_date`, `status`) beside
+  `[[amendment]]` entries in `registries/loc_budget.toml`. An overdue open `DEBT-nnn` blocks new feature growth in that
+  crate until repaid or amended, while never blocking a further correctness, security or data-integrity fix. A required
+  positive-LOC fix therefore never deadlocks. `xtask loc` reports LOC beside measured maintenance and build costs
```

---

## 4. Checked and Sound

Every remaining focus item in the `agy_1` row and the R3→R4 diff in Parts VI, VII (§41–§47), and IX was verified directly against the plan and pinned repositories:

1. **`xtask worker-attest` closure and `depgraph-receipt` invocation (`§41.7`, `BD-079`, `G-WK-101†`, `PD-251`):** Verified against `frankensim@819d36bd96`:
   - `xtask/src/main.rs:8386-8396, :8561-8570`: takes `CARGO_WORKSPACE_DIR` verbatim as `root` and dispatches `depgraph-receipt` with no FrankenSim-root check.
   - `xtask/src/depgraph.rs:85-117, :131-158, :1160-1166, :1516-1579, :1821-1918`: `--verify` reads `FRANKENSIM_DEPGRAPH_RECEIPT` and re-derives twice; `--` precedes `--package <ROOT>`; `excluded_build_entry` (`:1160-1166`) skips `.git` and `target` at package roots so build outputs do not perturb path digests; `fs_la_closure` (`:1821-1918`) genuinely captures only the root row plus `fs-la`-rooted subtrees (excluding `fs-material`, `fs-thermal`, `fs-system`, `fchem-wire`, `fchem-laws`).
   - `crates/fs-la/depgraph_receipt_format.rs:61-100` and `crates/fs-la/build.rs:230, :304-349, :482-498`: confirm the receipt carries only `CargoIdentity`, `RootRow`, `SelectionRow`, `Vec<PackageRow>` (no `OUT_DIR`, flags, lock hash, or worker binary digest), `build.rs` accepts any well-formed canonical receipt without matching it to the active build (justifying `xtask worker-attest`'s pre/post `--verify` and `PD-251`), and `workspace_root = manifest_dir.join("../..")` + `../asupersync` matches `BD-004`'s `.deps/frankensim` + `.deps/asupersync` layout.
2. **`check-stack-lock` split across `BD-017` and `BD-020` (`§41.5`, `§41.6`, `BD-017`, `BD-020`, `BD-605`):** The week-1/M0 chicken-and-egg is resolved cleanly: `BD-017` (L11833) generates the first main `Cargo.lock` intentionally via `cargo generate-lockfile`, commits its BLAKE3, verifies `cargo check --locked` leaves it unchanged, and explicitly defers lock-change enforcement to `BD-020`. `BD-020` (L11837) distinguishes scheduled-crate additions matching pinned rows from unauthorized re-resolutions of already-locked external packages, and restricts `confined_to`/`worker_confined_to` to direct `resolve.nodes[].deps` with `dep_kinds` over `fchem-*` packages.
3. **Week-1 host workspaces (`BD-005`, `BD-006`, `BD-007`, `BD-010`):** Verified against `frankensim@819d36bd96`:
   - All six `BD-007` crates (`fs-eproc`, `fs-package`, `fs-checker`, `fs-crosswalk`, `fs-govern`, `fs-rand`) have pure in-repo `[dependencies]` (no `asupersync`, no `../frankensqlite`, no `../frankenscipy`), so `tests/admission-smoke/a-star-check/` resolves cleanly over `git + rev =`.
   - All `BD-005` `tier-a-smoke` crates (V0+V1, `fs-vvreg`, `fs-mms`, `fs-casebook`, `fs-detaudit`, `fnx-algorithms`, `fnx-runtime`) have zero `asupersync` in their resolved closures (`crates/fs-detaudit/Cargo.toml` places `fs-exec` in `[dev-dependencies]` only, which Cargo never resolves transitively for a dependency).
   - `BD-010`'s `cargo rustdoc -p <crate> --locked -- -Z unstable-options --output-format json` from inside `tests/admission-smoke/` matches Cargo's `-p` external-dependency support and `rustdoc`'s `-Z unstable-options` / `--output-format` flags.
4. **FD-19 (`frankenscipy@f16c708bc`) real-code facts and dev-only confinement (`§41.3`, `§41.4`, `BD-020`, `BD-302`):** Verified `Cargo.toml:28-29` (`version = "0.5.2"`, `license = "MIT"`), `LICENSE:1-40` (OpenAI/Anthropic rider, matching FrankenSim's), `crates/fsci-integrate/Cargo.toml:297-302` & `src/lib.rs:316` (`bdf`, `radau`; no `asupersync`; `rayon` pulled through `fsci-sparse` `1.12.0` and `fsci-linalg` `1`, capped by `RAYON_NUM_THREADS = "8"`), and `BD-020`'s per-consumer `dep_kinds` confinement (`PD-143`).
5. **`CONTRACT.md` heading (`§44.5`, `§45.5`, `§56.0`, `BD-022`, `BD-604`, Appendix A):** Verified `frankensim@819d36bd96:xtask/src/main.rs:212-223` (`CONTRACT_SECTIONS` has `"## Determinism class"` verbatim) and `:456-458` (`!text.contains(section)`). Grepped the entire plan: zero lingering occurrences of renamed headings such as `## Numerical and replay properties`.
6. **Scaled `macos-dev` fixtures and `PD-250` (`§46.3`, `§46.6`, `G-SUB-08†`, `G-SUB-100†`, `BD-183`, `BD-606`):** The 2 GiB vs 1 GiB scaled allocator, short-wall non-checkpointing fixture, fixed grandchild fan-out, `setsid` escapee with exit backstop, and `PD-250` pre-launch refusal on unqualified hosts are internally consistent across all six sites and never violate RULE 1.1 on `macos-dev`.
7. **Other R3→R4 real-code citations and Part VI / IX reconciliation:**
   - `frankensim@819d36bd96`: `crates/fs-material/src/reaction_batch/network.rs:140` (`BilinearBatchNetwork`, `BD-302`); `crates/fs-thermochem/src/kinetics.rs:494, 527-532, 551-559, 574` (`evaluate_thermodynamics`); `crates/fs-material/src/visco/{source.rs,stress_control.rs,temperature/scalar.rs}` and `visco.rs` (all `BD-079` symbols and line numbers match).
   - `franken_manim@81001ba65b` / `bb9b9fec6c`: `crates/fmn-cli/src/lib.rs:97, 6996` (`resolve_native_render_input`) and `README.md:514, 719-721` match `§41.3` FD-34 FACTs verbatim.
   - `doodlestein_self_releaser@e58169f330`: `src/quality_gates.sh:5-13, 530-543` and `dsr:170, 6627-6754, 21923-21924` (`quality` subcommand) match `§47.6` FACTs verbatim (modulo the hosting mechanics in `R5-agy_1-04`).
   - `§42.8` (`registries/storage.toml` created by `BD-084`), `§42.7` (`registries/runtime-identity.toml` checked by `BD-006`/`BD-019` over present workspaces only), Part VI (`§37–§40`) wedge/journey updates, `§55.1` WP `Draws on` exact match against all 257 beads / 667 edges, and `BD-302`/`BD-303`/`BD-306`/`BD-400`/`BD-403`/`BD-404`/`BD-505` wiring are all sound.

PASS R5 DONE planning/reviews/R5_agy_1.md
