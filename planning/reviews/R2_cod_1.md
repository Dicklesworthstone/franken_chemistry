# R2 plan review — cod_1

## Verdict

The epistemic core is converging. The delivery plan is still structurally unstable under the branches it explicitly intends to ship. The most important revision is to make the fallback evidence and its producers executable in the same dependency graph as the normal exit. An acyclic table certifies ordering of the declared edges. It does not show that an exit can produce its receipts when the worker or a data lane is gated. I found an additional hard lower bound on cohort size for ER-V and a month-0 enrollment requirement that the ordinary DUR4 acquisition calendar cannot meet for a full 36-month duty horizon.

I reviewed the R0→R1 changes in Parts II, III, IV and VIII, Part IX, and the linked rows in the other parts, the glossary and ID index. All four integration logs were consulted. `Plan:<line>` references are line numbers in `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`. The live plan and `planning/reviews/snapshots/PLAN_R1.md` were byte-identical during this review (SHA-256 `ab616c5d1de438fd27d8333be2800dd91e77a8312a3ed7f1593d993cbd024cdc`). Patches below are proposals against that input. I verified the text of the patches and worked examples. Source implementation, corpus acquisition, staffing and build estimates are **[U]**.

## Findings table

| ID | Severity | Section | Problem | Fix |
|---|---|---|---|---|
| R2-cod_1-01 | high | §37.5, §50.4, §54, §56.4–56.5 | The new fallbacks release edges but still require live worker or slipped-deliverable evidence. | Declare each branch before scheduling. Give its retained rows their own receipt producers, and check the projected graph and evidence. |
| R2-cod_1-02 | high | §10.5, §34.3, §54.5–54.6, §56.6 | MVC-2 schedules 6–10 coupons and the promotion design opens on the month-24 seal, also the promotion deadline. | Plan a separate funded, blinded cohort with a feasible design before acquisition. Take the existing no-ER-V exit if it cannot be delivered. |
| R2-cod_1-03 | high | §12.5, §15.4, §34.1, §51.1, §56.4–56.5 | All-pairs concordance can leave one statistical block. Series found and design feasible are distinct states. | Freeze independent pair or panel units, seal a material-edge decision and power, then record an explicit deadline disposition. |
| R2-cod_1-04 | high | §7.2, §27.3, §56.5–56.6 | BD-191 requires positive K-OBS admission in M2, while the production witness may first enroll in M3. | Reuse BD-157's test-policy admission arm, and separately exercise production ingest with an unwitnessed raw observation. |
| R2-cod_1-05 | high | §9.6, §37.5, §53.2, §54.8, BD-139 | A 36-month duty horizon needs enrollment at month 0. The scheduled review is month 6 and ordinary lab acquisitions start at month 12. | Ask for a separate launch decision when a full-horizon claim is requested. Otherwise keep the archive exit and bound H from actual qualified enrollment. |
| R2-cod_1-06 | high | §16.3, §23.5, §37.5, §48.5, App. E.12 and K | GF-11 assigns the analytic surface flux to the moving melt front, where the expected flux is lower. | Specify both extraction points and a conservation check. Make the wedge assert exact fixture references. |
| R2-cod_1-07 | medium | §37.2, §49.1–49.3, §50.0, BD-059 | Candidate-bound evidence is required in-tree, but committing the receipt changes the HEAD that some checks require. | Define the semantic input projection and an external exact-commit receipt path. Run a publish-and-recheck fixture. |
| R2-cod_1-08 | high | §25.7, §37.5, §51.1, BD-125, BD-133 | The planned repair can reuse the same sealed outcomes for promotion or the value kill after they informed a prior decision. | Seal the attempt order and distinct dependence blocks, and allocate error across any confirmatory looks. |

## Revisions

### R2-cod_1-01 — Make the no-worker and data-free exits executable

R1 added a useful tooling exit and kept the worker work on the roadmap (`planning/reviews/R1_cc_1_INTEGRATION.md:79–104`). Its repair passes a graph-only check and fails a check of what the remaining beads must deliver. Releasing BD-081 → BD-079 removes the final M1 path to the worker bead. BD-136 still requires all 17 added M1 gates, including CG1-01 and CG1-03, whose producer is BD-079. BD-130 and the compression-set bead BD-186 still describe real-worker routes, BD-135 needs both beads, and wedge row 6 has only the missing-benchmark fallback. The case with enough benchmarks and no worker therefore still demands a worker-dependent score. Also distinguish G-WK-00 failure, when the worker is unbuilt, from G-WK-01 failure, when the worker may already have been built and measured. The latter receipt is a measured failure. (Plan:4666–4675, 7457–7459, 7559, 7961–7966, 8045–8057, 8064.)

The D-003 graph closure is correctly enumerated, but the proposed edge release has no receipt producer for several retained requirements. BD-176 and BD-177 are in the closure. Their freeze forms still run the integrity and surface tests, and no explicit change to their own dependencies replaces the slipped bead evidence. BD-187 has a separate freeze form, which is useful for the surviving compression-set refusal. For worker loss, the M2 list slips BD-161 and its descendants, while BD-173 still asks for quarterly worker reconvergence via the terminal BD-082 fallback. This is an evidence dependency even if every remaining issue is structurally ready. (Plan:8068–8083, 8097–8114, 8121, 8126–8132.) Whether the hosted issue import can represent conditional edges is **[U]**. A materialized manifest of ordinary edges and scoped receipt obligations works without relying on that capability.

One other date should move out of the opening dependency. BD-017 waits on BD-016, which includes a week-2 check even though §54.1 promises a week-1 record. Record the dated check independently of closing the opener and still require its disposition at M0. This only removes a built-in wait. Staff capacity and runtime feasibility **[U]**. (Plan:7615–7618, 7843–7855, 7863, 7945–7951.)

```diff
--- a/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
+++ b/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
@@ -4670,3 +4670,3 @@
 | | 5 | Contact transient and latent capacity are scored separately, and neither is labelled "cooling" | none | OPEN-OWN-05 |
-| | 6 | F-E2 (±25% on held-out PCM-composite benchmarks) is scored, given ≥ 5 rights-cleared benchmarks admitted by month 4 | KILL-WEDGE-09 has fired. The gate record states that the thermal half rests on synthetic oracles and seed-v1 anchors only. | B5; DR-X2-17 |
+| | 6 | F-E2 (±25% on held-out PCM-composite benchmarks) is scored, given an admitted worker and ≥ 5 rights-cleared benchmarks admitted by month 4 | KILL-WK-03: F-E2 unscored and continuum unavailable, even if benchmarks exist. KILL-WEDGE-09: F-E2 unscored for missing benchmarks. In either case the thermal half cites synthetic oracles and any eligible seed-v1 anchors as tooling evidence only. | B5; DR-X2-17 |
 | | 7 | Tg and PCM metrics pass as **correctness** gates, never as value evidence. On the sealed MVC-0 scaffold hold-out: Tg Spearman ρ ≥ 0.80, MAE ≤ 35 K global and ≤ 25 K in-family; PCM Tm/ΔHf ranking ρ ≥ 0.85 (**TARGETs**). | none | DR-X2-03; B5 |
@@ -4676,3 +4676,3 @@
 | **G-WEDGE-02** (month 12; end of M2) | 1 | J-A-03: cellular scaling returns an endpoint or refuses (G-VV-CG3-08). Composite k bounds bracket the Maxwell–Eucken value (B2 G-R2). With ≥ 8 MVC-1 foams, held-out foams are ranked on touch and stiffness beside NULL-0/1/2. | ranking recorded as unscored | B2; B5 |
-| | 2 | J-A-02: the finite-rate crystal-fraction composite in `fchem-laws` reproduces a planted supercooling fixture, and PROT-DSC-02 runs end to end | none | C082 |
+| | 2 | J-A-02: the finite-rate crystal-fraction composite in `fchem-laws` reproduces a planted supercooling fixture, and PROT-DSC-02 runs end to end | Under KILL-WK-03 only, the recharge request demonstrably refuses `FCHEM-WK-UNAVAILABLE` over the surviving CLI/MCP route. The worker fixture and physical stage remain deferred. | C082 |
 | | 3 | J-B-04: the coating screen is scored only on the frozen subset of rule-undecidable within-class pairs. B5's ≥ 80% pairwise ordinal accuracy (**TARGET**) applies to those pairs only, with a powered edge over the predictive baseline; NULL-R's deferrals are compared only under §25.5's registered costs (R1 review). | KILL-WEDGE-12 | DR-X2-08; BET-08 |
@@ -6977,4 +6977,4 @@
 | G-WEDGE-00 | M0, month 2 | Owner packet sent with workspace approval; Tier A pins and G-SUB-01…03 green; G-WK-00 receipt; method-keyed Tg model (C124); licence firewall (G-DATA-06: planted packs rejected 100%); claim/admit core (`Verified` for model-free enclosures, `Validated` deny-all; §7.1); `fchem-molgraph` parses 100% of PolyMetriX's 7,367 PSMILES plus a PubChem test subset deterministically; an fs-matdb round trip replays bit-identically; incremental test build ≤ 60 s; 29 gates live (§48.14); the worker-free journey runs on every merge (D-002) | No M1 crate is created until it passes (KILL-PORT-02) |
-| G-WEDGE-01 | M1, month 6 | Claim relabelled "tooling and PCM thermal handoff proven" (DR-X2-03): worker receipt and replay (G-WK-01); an unsupported assay refused (G-WK-03); a same-recipe history collision (G-ID-01); `J0-touch` and the coating refusal journey on one contract; Tg and PCM metrics as **correctness** gates (Tg Spearman ρ ≥ 0.80, MAE ≤ 35 K global / ≤ 25 K in-family; PCM T_m/ΔH_f ranking ρ ≥ 0.85; TARGET); CG0 residuals < 1e-10; same-ISA bit replay; E2E receipt fresh at HEAD | KILL-WEDGE-06, KILL-VV-01; month-4 tripwire per G-DATA-18 |
-| G-WEDGE-02 | M2, month 12 | (1) The foam gym ranks held-out MVC-1 foams on touch cooling and stiffness, beating NULL-0/1/2; (2) the coating screen reaches ≥ 80% pairwise ordinal accuracy **on the frozen subset of pairs NULL-R cannot decide** (DR-X2-08) with a powered edge over the predictive baseline, NULL-R's deferrals compared only under §25.5's registered costs, and refuses every planted "5-year service-life" query with a typed MR47 refusal; (3) the anti-exploitation suite catches 100% of planted gaming candidates; (4) both flagship journeys run on one CLI/MCP surface with fresh receipts | KILL-WEDGE-06 (month-12 arm); BET-08 fallback |
+| G-WEDGE-01 | M1, month 6 | Normative rows and fallback receipts in §37.5. Publish the selected branch, supported protocols, and the expected and executed gate IDs for that branch (§56.4). The worker fallback may close only as "tooling proven". | KILL-WK-03, KILL-WEDGE-06, KILL-VV-01; month-4 tripwire per G-DATA-18 |
+| G-WEDGE-02 | M2, month 12 | Normative rows and branch-specific receipts in §37.5 and §56.5. Keep the MR47, integrity and surviving CLI/MCP checks live on each eligible branch. | D-003 freeze, KILL-WK-03, KILL-WEDGE-06 (month-12 arm), BET-08 fallback |
 | G-WEDGE-03 | M3, month 18 | MD per-slot admission (G-RUNG-06 on SR3); multi-fidelity escalation beats single-rung budgets by ≥ 3× compute at matched top-k recall; the mechanism-change detector catches a planted, powered and identifiable two-mechanism non-Arrhenius shift with ≥ 90% power and ≤ 5% false positives (G-DUR-02 arm (b); the C141 hot window stays a low-power fixture); L4 assimilation passes planted truth plus a real MVC-2 holdout if OPEN-OWN-06 funds one, else the row stays NoClaim at L4 | Lanes frozen per KILL-RUNG-02 |
@@ -7021,3 +7021,3 @@
   `MEASURED-MISS` (evidence: the test ran and failed), because they have different consequences for the science.
-- **DESIGN.** Every fallback is named before the kill can fire, ships when it fires, and is never re-scoped. IDs are
+- **DESIGN.** Every fallback is named before the kill can fire, ships when it fires, and is never re-scoped. The named fallback must resolve to an executable evidence path in the delivery manifest (§56). IDs are
   never deleted; a retired kill gets `superseded_by`.
@@ -7401,7 +7401,10 @@
 1. A phase opens on the previous exit gate; its month is the latest it may close (ADR-016.10, ADR-017). It exits only
-   when every row of its exit gate holds with receipts fresh at HEAD (INV-WEDGE-04). A row with a named fallback may
-   exit on that fallback, stated in the gate record; a row whose fallback is "none" blocks the exit (§37.5).
+   when every applicable row holds under the recorded branch and has fresh receipts (INV-WEDGE-04). The only allowed
+   substitutions are the named fallbacks in §37.5 and their evidence obligations in §56. A row whose fallback is
+   "none" remains blocking. A fallback receipt never sets the replaced physical gate to PASS.
 2. A gate goes live in the PR that creates its first owner crate (D-013) and passes only with a recorded measurement
    and two-directional liveness: its planted defect fails and its honest control passes (G-VV-CGR-06). A desk check is
-   `PENDING`, never `PASS` (§50.0). A fooled gate is Sev-0 (KILL-VV-02).
+   `PENDING`, never `PASS` (§50.0). A fooled gate is Sev-0 (KILL-VV-02). The staging totals are for the full branch.
+   For each fallback branch publish the applicable gate IDs and the deferred IDs with their blocked owners or prerequisites.
+   KILL-VV-01 uses the non-empty claim-row key set frozen for the selected branch, never a denominator trimmed after scoring.
 3. An unmeasured kill fires at its date and is recorded `UNMEASURED-KILLED`, kept apart from `MEASURED-MISS` (E036;
@@ -7458,3 +7461,3 @@
 | **Kill / freeze at exit** | KILL-WEDGE-06 (fewer than 3 virtual-experiment protocols end to end with fresh receipts → freeze new crates and all [M] lanes). KILL-VV-01 (fewer than 50 % of the G-WEDGE-01 rows green with live batteries, counted over the claim-row keys frozen with the wedge acceptance manifest → freeze new rows and crates). KILL-VV-03 (nightly cost), -04 (mutation audit by another agent, reported separately), -05 (zero pre-fix CG catches among ≥ 1 eligible adjudicated defect in the frozen month-6 review scope, from BD-137's CGR-08 list with pre-fix replay receipts; no eligible defect defers the measured arm). KILL-WK-01 (overhead > 20 %), KILL-WK-03 (G-WK-01 fails). KILL-RUNG-03 (BET-07), KILL-RUNG-04 (BET-09). KILL-DATA-01 (fewer than 14 independent clusters). Month 4: KILL-DATA-03 and KILL-WEDGE-09 (fewer than 5 rights-cleared PCM-composite benchmarks). Months 4–6: KILL-WEDGE-11 (contact-chain misfit beyond F-E2 ±25 %). Month 6: KILL-WEDGE-02 (per family, on the sealed MVC-0 holdout, against NULL-0 after at most one repair pass; BD-133), KILL-WEDGE-08 (red team), KILL-GYM-04 (BET-20; BD-185), KILL-SUB-05 (pack-family asks, clocked from their BD-012 filing dates), and KILL-DATA-04 with KILL-RUNG-01 recorded `UNMEASURED-KILLED` if there is no PU series and no lab (BD-123). KILL-PORT-02 and KILL-WEDGE-10 continuous |
-| **Crates created** | `fchem-rung-gc`, `fchem-rung-network` (closed forms; ADR-016.3), `fchem-protocol`, `fchem-wire`, `fchem-fsim-client`, `fchem-arena` (.4), `fchem-ir` (.6), `fchem-ledger` (.5), `fchem-gym`, `fchem-cli`: 22 main-workspace crates. Worker: `fchem-fsim-worker` after a G-WK-00 PASS only; if KILL-WK-03 fired, BD-078 and BD-079 stay open as gated, BD-081 and BD-082 close in their KILL-WK-03 forms, and the worker count is 0 (§54.10). Off-graph: `probes/w7-md-pilot/` (expires at the month-12 K2 decision). At most two live probes; nothing depends on a probe (G-SUB-05) |
+| **Crates created** | `fchem-rung-gc`, `fchem-rung-network` (closed forms; ADR-016.3), `fchem-protocol`, `fchem-wire`, `fchem-fsim-client`, `fchem-arena` (.4), `fchem-ir` (.6), `fchem-ledger` (.5), `fchem-gym`, `fchem-cli`: 22 main-workspace crates. Worker: `fchem-fsim-worker` after a G-WK-00 PASS only; KILL-WK-03 disables worker use. Count 0 built worker crates if G-WK-00 failed, or count any built but unadmitted worker separately if G-WK-01 failed (§54.10). Off-graph: `probes/w7-md-pilot/` (expires at the month-12 K2 decision). At most two live probes; nothing depends on a probe (G-SUB-05) |
 | **Data and dates** | Month 2: search reports. Month 3: the OPEN-OWN-06 lab decision and the D-003 branch (§54.10). Month 4: tripwire G-DATA-18 (≥ 5 PCM coupon benchmarks admitted to MVC-0 and at least one matched formulation-level evidence item; RISK-06). Month 6: MVC-0 sealed (G-DATA-09): ≥ 25 pure substances and PCMs, the PolyMetriX scaffold split, ≥ 10 coupon benchmarks, the synthetic oracles, and the PU series if found (§34.3) |
@@ -7556,5 +7559,5 @@
 |---|---|---|
-| D-003 freeze branch: no PU series, no lab | Month 3 | No physics crate beyond the month-6 row; M2 physics rows slip and are re-dated by owner ruling (ADR-016.12); K1 recorded `UNMEASURED-KILLED` at month 6 (KILL-DATA-04); G-WEDGE-02 exits in its freeze form (rows 1–3 on tooling only, rows 4–8 as the §37.5 freeze row states), with BD-143 recording one sanctioned edge change per slipped direct dependency of BD-180 (§56.5) |
+| D-003 freeze branch: no PU series, no lab | Month 3 | No physics crate beyond the month-6 row; M2 physics rows slip and are re-dated by owner ruling (ADR-016.12); K1 recorded `UNMEASURED-KILLED` at month 6 (KILL-DATA-04); G-WEDGE-02 exits in its freeze form (rows 1–3 on tooling only, rows 4–8 as the §37.5 freeze row states), with BD-143 projecting the branch graph and identifying the receipt producer for each surviving obligation (§56.5) |
 | Series found, or lab funded | Month 3 | rung-network (kinetic MC) and rung-meso built in months 6–12, timed to the lab batch if funded; the no-aging coating network coupon joins wedge 1A (DR-X2-16) |
-| G-WK-00 or G-WK-01 fails (KILL-WK-03) | Week 1; M1 | Continuum protocols refuse `FCHEM-WK-UNAVAILABLE`; `J0-touch` thermal half on synthetic oracles; `fchem-rung-meso` bounds give Rank-only answers from M2; no worker crate. BD-078 and BD-079 stay open as gated (ADR-015), BD-081 and BD-082 close in their KILL-WK-03 forms, and BD-142 records the one edge change (BD-081 → BD-079 released); G-WEDGE-01 exits row 1 on this fallback with the gate label reduced to "tooling proven"; the M1 count is 22 with worker 0; M2's `fchem-laws` stays gated (R1 review) |
+| G-WK-00 or G-WK-01 fails (KILL-WK-03) | Week 1; M1 | Continuum protocols refuse `FCHEM-WK-UNAVAILABLE`; `J0-touch` thermal tooling uses synthetic oracles; `fchem-rung-meso` bounds give Rank-only answers from M2 where D-003 permits. G-WK-00 failure leaves BD-078/079 gated and the worker unbuilt. G-WK-01 failure preserves any built crate and its measurement, with worker use disabled. The branch record precedes dependent work, and BD-142 cites it. G-WEDGE-01 rows 1 and 6 use their named fallbacks, with the label "tooling proven"; `fchem-laws` stays gated. |
 | KILL-RUNG-01 fires (month 9 miss, or month 6 unmeasured) | Months 6–9 | Rungs stay Prior/Rank tooling; no further rung investment; data-led design with physics-guided interpolation; SR3 keeps the envelope already scheduled for it in §54.9 (W7, the G-RUNG-15 timing case, the G-RUNG-05 battery and its G-RUNG-06 tests) and gets no budget beyond that until its own G-RUNG-06 passes (R1 review) |
@@ -7607,3 +7610,3 @@
 Counts: 12 / 22 / 26 (25 without io) / 27 main-workspace crates at months 2 / 6 / 12 / 18 (26 at month 18 if
-KILL-RUNG-04 fired), plus `xtask`; worker 0 / 1 / 2 / 2 (0 throughout if KILL-WK-03 fired); MCP 0 / 0 / 1 / 1
+KILL-RUNG-04 fired), plus `xtask`; worker 0 / 1 / 2 / 2 on the admitted-worker branch (on fallback record built and admitted counts separately); MCP 0 / 0 / 1 / 1
 (§44.3). Under X-R1-6's merges (OPEN-OWN-09) the rows would hold 11 / 18 / 22 / 23.
@@ -7615,3 +7618,3 @@
 | Week 1 | Owner packet; G-SUB-01, -02, G-SUB-03 baseline, G-WK-00; X-R1-8; timing receipt; UA filings; searches start; the xtask smoke test (OPEN-DATA-10) | BD-001…BD-016, BD-181 |
-| Week 2, then monthly | KILL-WEDGE-01 | BD-016, BD-069 |
+| Week 2, then monthly | KILL-WEDGE-01 | Separate dated checkpoint owned by WP-37 after BD-016; BD-069 supplies the M0 build measurement |
 | Month 1 | OPEN-OWN-13 (c), (d), (e); licence survey; `J0-touch` identity and recipe stages | BD-013, BD-067, BD-071 |
@@ -7843,5 +7846,5 @@
 | BD-005 | G-SUB-01 compile receipt | WP-23 | BD-004 | A V0+V1 consumer compiles through rch on `nightly-2026-08-31` inside `franken_chemistry/`; command and output in `DEPENDENCY_ADMISSION.md`; gate record PASS, or the KILL-SUB-01 path opened after two failing clean pins |
-| BD-006 | G-SUB-02 singleton check (A-10), week-1 script | WP-23 | BD-004 | `cargo metadata --format-version 1 --locked` shows at most one `asupersync` package in the main workspace (zero is honest until BD-029 adds `fchem-runtime`'s dependency; exactly one, 0.7.0, from then on) and exactly one in `probes/r002-tierb/`; a planted `^0.6` requirement fails the script in both; both arms logged |
+| BD-006 | G-SUB-02 singleton check (A-10), week-1 script | WP-23 | BD-004 | `cargo metadata --format-version 1 --locked` shows at most one `asupersync` package in the main workspace (zero is honest until BD-029 adds `fchem-runtime`'s dependency; exactly one, 0.7.0, from then on) and alone; a planted `^0.6` requirement fails the main check. BD-008 records the R002-specific singleton disposition and planted arm |
 | BD-007 | X-R1-8 metadata check for the A\* crates and fs-rand | WP-23 | BD-004 | Closure report for fs-eproc, fs-package, fs-checker, fs-crosswalk, fs-govern and fs-rand against `rev =`; each FD row admitted or its feature off (ADR-016.11); OPEN-SUB-03 closed by ADR or its default recorded |
-| BD-008 | G-WK-00 R002 probe `probes/r002-tierb/` | WP-23 | BD-004 | `cargo tree` and `cargo check` through rch with salt and root patch exit 0 for fs-material, then fs-bo, with one asupersync id, on `-08-31` first (OPEN-SUB-02); probe receipt with cost; or the KILL-WK-03 record and its fallback |
+| BD-008 | G-WK-00 R002 probe `probes/r002-tierb/` | WP-23 | BD-004 | `cargo tree` and `cargo check` through rch with salt and root patch exit 0 for fs-material, then fs-bo, with one asupersync id, on `-08-31` first (OPEN-SUB-02); probe receipt with cost and the probe-scope singleton check including its planted arm. If the probe never resolves, that scope is unavailable and BD-006 still measures the main workspace; or the KILL-WK-03 record and its fallback |
 | BD-009 | Apple-silicon timing receipt, ≤ 8 cores, ≤ 1 h | WP-15 | BD-003 | The X-B2-1 kernel re-implemented, std only, from the §21.2 specification (`probes/w7-md-pilot/timing/SPEC.md`) as the timing half of `probes/w7-md-pilot/` (OPEN-RUNG-17 default; the second live probe, ADR-016.8); unit tests on the force and list kernels and an energy-drift check; on x86-64 through rch it reproduces the §21.2 row-3 figure within C099's 10–20 % band; then timed at 1 and 8 threads under `timeout 3600` on an aarch64 host reached through a sanctioned path, with wall, peak RSS and host-topology hash in a receipt and a JSON-lines run log, and OPEN-RUNG-05 updated with the measured figure. **Or**, if no sanctioned aarch64 path exists by the end of week 1 (refusal evidence such as RCH-E327 recorded), OPEN-RUNG-05's default recorded: MD planning uses the x86 reference figures labelled projected. Either outcome closes the bead |
@@ -7854,3 +7857,3 @@
 | BD-181 | Week-1 xtask smoke test in `.deps/frankensim` (OPEN-DATA-10) | WP-23 | BD-004 | FrankenSim's pinned xtask builds in `.deps/frankensim` with its sibling clones through rch (re-resolving if `--locked` refuses, then restoring the clone's tracked files and re-hashing them, §32.5); the binary's BLAKE3 and the sibling revisions written to `upstream.lock`; it compiles one manifest outside its root with absolute paths; planted: a sibling at the wrong revision fails the re-hash; JSON-lines build log; OPEN-DATA-10 closed by ADR, or its default recorded (`fchem-pack` alone, packs `parity-unverified`, none staged upstream) (R1 review) |
-| BD-016 | Week-1 gate record and week-2 drag check | WP-37 | BD-005, BD-006, BD-007, BD-008, BD-009, BD-010, BD-181 | `gate_evidence` rows for G-SUB-01…03 and G-WK-00 with value, artefact, commit and date; KILL-WEDGE-01 measured at week 2 (incremental build, drag, open conflicts) and recorded |
+| BD-016 | Week-1 gate record | WP-37 | BD-005, BD-006, BD-007, BD-008, BD-009, BD-010, BD-181 | `gate_evidence` rows for G-SUB-01…03 and G-WK-00 with value, artefact, commit and date. Close on those week-1 dispositions. WP-37 tracks KILL-WEDGE-01 independently at week 2, from the then-current build, drag and conflict data, and §54.2 requires the checkpoint disposition. |
 
@@ -7954,3 +7957,9 @@
 
-**Airlock: wire and worker.** Nothing in this block starts before G-WEDGE-00 (KILL-PORT-02) and G-WK-00.
+**Airlock: wire and worker.** All these beads wait for G-WEDGE-00. Only the live worker branch waits for G-WK-00 PASS.
+Before BD-081 runs, select its ordinary edge to BD-079 or its golden-frame form backed by the BD-008 failure receipt.
+BD-082 selects the no-probe fallback or records the actual G-WK-01 measurement; a later admission miss preserves completed
+build work. BD-142 records the selected graph, with BD-081/082 fallback receipts and separate worker-built and worker-admitted states.
+In the no-worker branch BD-130 must run the refusal and separate synthetic thermal stages. BD-136 leaves the live-worker
+arms, including CG1-01/03, deferred and counts only applicable arms. Keep independent client liveness and the required
+end-to-end protocol count; a refused continuum invocation alone contributes no completed protocol.
 
@@ -7960,3 +7969,3 @@
 | BD-077 | FCHEMWK v1 frames, codecs and `RunOutcome` | WP-25 | BD-076, BD-025 | Fuzz and round-trip property tests; trailing bytes, a bad hash and an unknown kind refused; 64 MiB cap; no colour or pack on the wire (INV-WK-08; G-VV-CGX-07: PD-50 fails); kinds 7 used, ≤ 12 under the ratchet; e2e: `J0-touch`/worker request frames logged |
-| BD-078 | Worker workspace `workers/fsim-worker/` | WP-26 | BD-077, BD-008 | Opens only on BD-008's G-WK-00 PASS record; if BD-008 closed on the KILL-WK-03 record, this bead and BD-079 stay open as gated, never closed as dropped (ADR-015), BD-081 and BD-082 close in their KILL-WK-03 forms, and BD-142 records the one sanctioned edge change (BD-081 → BD-079 released). Own `Cargo.lock`, toolchain and salt; two root patches, `[patch.crates-io] asupersync` and `[patch."https://github.com/Dicklesworthstone/frankensim"]` (§43.1); path dependency on the 2-crate wire closure (`fchem-wire`, `fchem-elements`, over FD-01…03); G-SUB-02 one asupersync and no fs-\* name twice, with the planted manifest lacking the git-URL patch (fs-evidence split into a git and a path package) failing; `cargo tree` shows no fsqlite or fs-matdb-store (INV-WK-09); G-WK-04 builds the wire closure in both workspaces |
+| BD-078 | Worker workspace `workers/fsim-worker/` | WP-26 | BD-077, BD-008 | Opens only on BD-008's G-WK-00 PASS record; if BD-008 closed on the KILL-WK-03 record, this bead and BD-079 stay open as gated, never closed as dropped (ADR-015), BD-081 and BD-082 close in their KILL-WK-03 forms, and the branch manifest activates BD-081 without its BD-079 dependency before it runs (§56.4). Own `Cargo.lock`, toolchain and salt; two root patches, `[patch.crates-io] asupersync` and `[patch."https://github.com/Dicklesworthstone/frankensim"]` (§43.1); path dependency on the 2-crate wire closure (`fchem-wire`, `fchem-elements`, over FD-01…03); G-SUB-02 one asupersync and no fs-\* name twice, with the planted manifest lacking the git-URL patch (fs-evidence split into a git and a path package) failing; `cargo tree` shows no fsqlite or fs-matdb-store (INV-WK-09); G-WK-04 builds the wire closure in both workspaces |
 | BD-079 | `fchem-fsim-worker` with the §43.1 law set | WP-26 | BD-078 | Hello, Describe, Ingest, EvaluateBatch, Cancel, Ping, Shutdown; seal and stack lock checked before evaluation (INV-WK-05); `PcmComposite` on fs-thermal's enthalpy timeline; fs-system's `thermal_effusivity` and `effusivity_partition` for the contact stage; G-DATA-07 fails a one-byte tamper; G-VV-CG1-03: the enthalpy-method front position at p = 1 and T away from the front at p = 2 against the Neumann similarity solution, with PD-04 (1.008) reported as a mis-declared gate; G-VV-CG1-01: the worker composition MMS rows declared as data with gaps explicit; every refusal carries an `FCHEM-WK-*` code; e2e: `J0-touch`/worker evaluation |
@@ -8044,3 +8053,3 @@
 | BD-129 | `J0-network` network stage beside R∅ | WP-33 | BD-116, BD-065, BD-096, BD-091 | Gel point, sol fraction and plateau bracket Rank-capped with the R∅ margin on the receipt; passport present; fresh receipt on every merge |
-| BD-130 | `J0-touch` worker stages | WP-32 | BD-067, BD-082, BD-088, BD-096, BD-100 | Before G-WK-01 the stage returns `Refused(FCHEM-WK-NOT-ADMITTED)` and the journey is green; after it, initial touch and sustained absorption are scored separately against NULL-0 and NULL-1, sustained absorption reported per flux with the time at which the surface would have to exceed the skin-analog temperature (GF-11; OPEN-WEDGE-03 default); GF-02b within 1 %; recharge refuses `FCHEM-PROT-SUPERCOOL-UNMODELLED`; same-ISA bit replay; KILL-WEDGE-11 status recorded |
+| BD-130 | `J0-touch` worker stages | WP-32 | BD-067, BD-082, BD-088, BD-096, BD-100 | Under KILL-WK-03 the continuum route returns `Refused(FCHEM-WK-UNAVAILABLE)`, and the synthetic thermal fixture runs under its own scope. On the worker branch before G-WK-01 the stage returns `Refused(FCHEM-WK-NOT-ADMITTED)` and the journey is green; after it, initial touch and sustained absorption are scored separately against NULL-0 and NULL-1, sustained absorption reported per flux with the time at which the surface would have to exceed the skin-analog temperature (GF-11; OPEN-WEDGE-03 default); GF-02b within 1 %; recharge refuses `FCHEM-PROT-SUPERCOOL-UNMODELLED`; same-ISA bit replay; KILL-WEDGE-11 status recorded |
 | BD-131 | The coating refusal journey on the `J0-touch` contract | WP-33 | BD-066, BD-096 | J-B-02 runs from the gym harness under the same contract and receipt schema as `J0-touch` |
@@ -8049,4 +8058,4 @@
 | BD-134 | G-RUNG-14: QSPR vs GC vs R∅ (BET-07) | WP-11 | BD-114, BD-125, BD-117 | Scaffold-grouped blind split (DR-X3-03/04); sealed result; KILL-RUNG-03 recorded (drop QSPR, or cap GC at Rank) |
-| BD-186 | J-A-04 compression-set physical stage (M1) | WP-32 | BD-088, BD-096, BD-082, BD-100 | `data/journeys/j-a-04/` keyed to `compression_set_iso1856` (or `_astm_d3574_d`, declared before any data) via PROT-CS-04; `load_unload` after a strain hold with the worker's `visco` law gives the Prony recovery, and GF-03 × ε on the original-thickness basis holds on synthetic cards; before G-WK-01 the stage returns `Refused(FCHEM-WK-NOT-ADMITTED)` and the journey stays green; the chemical part refuses `FCHEM-PROT-NO-ADMITTED-RUNG`, naming the coupon test; passport present; JSON-lines journey log; fresh receipt on every merge (R1 review) |
-| BD-135 | ≥ 3 virtual-experiment protocols end to end | WP-31 | BD-130, BD-132, BD-133, BD-186 | The receipt census shows ≥ 3 distinct protocols green at HEAD with fresh receipts; otherwise KILL-WEDGE-06 fires |
+| BD-186 | J-A-04 compression-set physical stage (M1) | WP-32 | BD-088, BD-096, BD-082, BD-100 | `data/journeys/j-a-04/` keyed to `compression_set_iso1856` (or `_astm_d3574_d`, declared before any data) via PROT-CS-04; `load_unload` after a strain hold with the worker's `visco` law gives the Prony recovery, and GF-03 × ε on the original-thickness basis holds on synthetic cards; before G-WK-01 the stage returns `Refused(FCHEM-WK-NOT-ADMITTED)` and the journey stays green; the chemical part refuses `FCHEM-PROT-NO-ADMITTED-RUNG`, naming the coupon test; passport present; JSON-lines journey log; fresh receipt on every merge. KILL-WK-03 form: check GF-03 × ε in the synthetic oracle and run the typed unavailable refusal through the public PROT-CS-04 route. Preserve the live `visco` evaluation as deferred |
+| BD-135 | ≥ 3 virtual-experiment protocols end to end | WP-31 | BD-130, BD-132, BD-133, BD-186 | The receipt census shows ≥ 3 distinct protocols green at HEAD with fresh receipts; otherwise KILL-WEDGE-06 fires. Rehearse the count for each branch. For the worker-free branch, eligible synthetic protocols must consume the public protocol, return a new evaluated observable from a registered independent fixture and issue a fresh scoped receipt; worker refusal alone contributes zero |
 
@@ -8056,3 +8065,3 @@
 |---|---|---|---|---|
-| BD-136 | Activate the M1 gates (46 live) | WP-28 | BD-063, BD-081, BD-089, BD-101, BD-105, BD-116, BD-114, BD-118, BD-125 | The 17 gates §48.14 adds at M1 (CG0-02 moved to M2) each recorded with both arms at HEAD, each `gate_evidence` receipt candidate-bound (§49.3 rule 2; BD-059); the G-RUNG-02 bundle record (M1) written from its component gates |
+| BD-136 | Activate the M1 gates (46 live) | WP-28 | BD-063, BD-081, BD-089, BD-101, BD-105, BD-116, BD-114, BD-118, BD-125 | The 17 gates §48.14 adds at M1 (CG0-02 moved to M2) recorded with both arms fresh under §49.3 where applicable. On the worker fallback publish applicable and deferred IDs from the branch manifest; synthetic receipts cannot activate the live-worker arms, each `gate_evidence` receipt candidate-bound (§49.3 rule 2; BD-059); the G-RUNG-02 bundle record (M1) written from its component gates |
 | BD-137 | Mutation audit and the CGR-08 defect review | WP-28 | BD-136 | An offline mutation audit by an agent other than the gate authors leaves ≤ 20 % non-equivalent mutants alive in CG0-gated code (KILL-VV-04; BET-17), reported separately; the CGR-08 reviewed list of eligible adjudicated defects in the frozen month-6 review scope (a defect is eligible when it falls in an already-required gate family and replays against its pre-fix revision), each with its pre-fix replay receipt, giving KILL-VV-05 PASS, `MEASURED-MISS` (zero pre-fix CG catches), `UNMEASURED-KILLED` (no audit) or deferred (zero eligible defects) (BET-16) |
@@ -8063,3 +8072,3 @@
 | BD-185 | BET-20 realistic-instrument test (KILL-GYM-04) | WP-18 | BD-088, BD-125 | One `Realistic` DSC card (scan-rate lag and thermal-mass broadening as a data card with its own uncertainty, §23) against the `Ideal` card on independent MVC-0 PCM raw traces at ≥ 2 scan rates (whether MVC-0 holds them is [U]): the agreement gain at the tolerance and cost stated before the run, and the rate-refusal count on real traffic; unit tests on the card's lag and broadening terms; metamorphic: at zero scan rate the `Realistic` card reduces to `Ideal`; KILL-GYM-04 PASS or `MEASURED-MISS`, or `UNMEASURED-KILLED` with the data shortfall named; JSON-lines run log (R1 review) |
-| BD-142 | G-WEDGE-01 gate record (M1 exit) | WP-37 | BD-082, BD-097, BD-098, BD-102, BD-104, BD-106, BD-110, BD-111, BD-120, BD-123, BD-126, BD-128, BD-129, BD-131, BD-134, BD-135, BD-137, BD-138, BD-139, BD-140, BD-141, BD-185 | Rows 1–9 of §37.5 PASS or exit on their named fallbacks with fresh receipts; 22 crates plus the worker, or the KILL-WK-03 record (row 1 on its fallback, the label reduced to "tooling proven", worker count 0, and the sanctioned edge change BD-081 → BD-079 released, BD-078 and BD-079 staying open as gated); the §54.3 kill checks recorded by name, among them KILL-WEDGE-02 (BD-133), KILL-GYM-04 (BD-185), KILL-DATA-04 and KILL-RUNG-01's no-data arm (BD-123); the phase review lists the defaults in force |
+| BD-142 | G-WEDGE-01 gate record (M1 exit) | WP-37 | BD-082, BD-097, BD-098, BD-102, BD-104, BD-106, BD-110, BD-111, BD-120, BD-123, BD-126, BD-128, BD-129, BD-131, BD-134, BD-135, BD-137, BD-138, BD-139, BD-140, BD-141, BD-185 | Rows 1–9 of §37.5 PASS or exit on their named fallbacks with fresh receipts; 22 main crates plus the admitted worker, or the KILL-WK-03 manifest and fresh fallback receipts (rows 1 and 6 on their fallbacks; label "tooling proven"; report built and admitted worker counts separately); the §54.3 kill checks recorded by name, among them KILL-WEDGE-02 (BD-133), KILL-GYM-04 (BD-185), KILL-DATA-04 and KILL-RUNG-01's no-data arm (BD-123); the phase review lists the defaults in force |
 
@@ -8067,18 +8076,18 @@
 
-Outline beads keep the same ids and edges when the M2 polishing round expands them. Under the D-003 freeze branch,
-BD-144…BD-148, BD-153 (ADR-016.3: kinetic MC waits for D-003) and their downstream closure (BD-155, BD-159, BD-163,
-BD-165, BD-167, BD-169…BD-172, BD-176…BD-178, BD-190; computed by the §56.1 graph check) stay open as gated,
-re-dated by owner ruling, never closed as dropped (ADR-015). BD-143 then records the sanctioned edge changes, one per
-slipped direct dependency of BD-180, each with the freeze form of its G-WEDGE-02 row (§37.5 freeze row): BD-155
-(row 7 exits on the month-6 `UNMEASURED-KILLED` record, KILL-DATA-04); BD-159 and BD-163 (G-CLM-07 and G-GYM-05 move
-with `fchem-durability`); BD-167 (the Shadow Lab moves with BD-165); BD-176 (row 5 runs on the M1 hostile set and
-the M2 seal chain, BD-106 and BD-160); BD-177 (row 8 runs the journeys that exist, `J0-touch`, `J0-network`, J-B-02,
-the J-A-04 M2 stage and NS-09, through CLI and MCP, BD-168, BD-184, BD-187); BD-178 (activates only the M2 gates
-whose owner crates exist). Row 4 runs the MR47 battery on J-B-02's M0 refusal path (`fchem-claim`, `fchem-admit`;
-BD-066); row 6 is recorded "deferred with `fchem-durability`". The polishing round checks whether BD-165 needs BD-145
-and, if not, drops that edge so WLF/TTS (NS-03) survives the freeze. The slipped beads move to the re-dated phase by
-the same ADR (ADR-016.12). **KILL-WK-03 likewise** keeps BD-078 and BD-079 open as gated, with BD-142 recording the
-one edge change BD-081 → BD-079 (§56.4); at M2, BD-148, BD-161 and their downstream beads slip with the worker, and
-BD-143 records their edge changes in the same form (for example BD-162 records KILL-GYM-02 `UNMEASURED-KILLED` with
-the gap ladder as default, and BD-177 runs the journeys that exist) (R1 review).
+Outline beads keep their ids. BD-143 materializes the applicable graph before work. For D-003, keep BD-144…BD-148 and
+BD-153 and any work that still requires them gated. The normal graph has seven direct blockers of BD-180 in this
+closure: BD-155, BD-159, BD-163, BD-167, BD-176, BD-177 and BD-178. Replace the BD-155 evidence with the dated K1
+disposition. Defer the BD-159/163/167 deliverables with their blocked producers. Re-scope the positive work rather
+than releasing its evidence: a BD-176 integrity receipt must run BD-106 and BD-160; a BD-177 surface receipt must
+run BD-168 and the available journey stages, including J-A-04 only at its available scope; BD-178 certifies the
+applicable battery and lists deferred arms. BD-066 supplies row 4's MR47 refusal, and row 6 records its named deferral.
+Under KILL-WK-03, gate worker-only BD-148 and BD-161 while leaving any data-eligible main-side physics open. BD-162
+records the gap-ladder fallback and cites the worker decision. BD-173 records worker-unavailable with no RECONV
+measurement; it does not increment a worker reconvergence-failure streak. BD-177 must run the named recharge refusal
+when §37.5 row 2 uses that fallback. A combined branch must satisfy both sets of constraints.
+
+Before import, rehearse normal, D-003-only, KILL-WK-03-only and combined cases. For each, enumerate the gate evidence
+expected at exit, resolve every producer in the chosen graph, and prove none reaches a still-gated bead. A missing
+required producer blocks the exit even if its graph is acyclic. Leave the gated work and its ordinary edges in the plan.
+BD-143 and BD-180 cite the chosen manifest and the replacement receipts. Recompute the §55.1 package edges on changes.
 In outline, a new crate's row and first slice share one bead, so the row rule (§56.0 rule 2) and the code rule both
@@ -8088,3 +8097,3 @@
 |---|---|---|---|---|
-| BD-143 | M2 entry record: rows opened per the D-003 branch | WP-37 | BD-142, BD-123 | `schedule.toml` opens the rows the branch allows, or marks thermo-bridge, rung-meso, durability and `fchem-laws` slipped; under the freeze branch (or KILL-WK-03) the slipped bead set and one sanctioned edge change per slipped direct dependency of BD-180, each with its freeze form, recorded as above and re-checked by the graph check; `check-schedule` green; the creation list in the phase review |
+| BD-143 | M2 entry record: rows opened per the D-003 branch | WP-37 | BD-142, BD-123 | `schedule.toml` opens the rows the branch allows, or marks thermo-bridge, rung-meso, durability and `fchem-laws` slipped; under the freeze branch (or KILL-WK-03) the pre-work branch manifest records the slipped set, the remaining required receipt producers and their projected edges, as above; rehearse its graph and evidence checks before scheduling; `check-schedule` green; the creation list in the phase review |
 | BD-144 | `fchem-thermo-bridge`: row, `CONTRACT.md`, first slice | WP-14 | BD-143, BD-011 | The only fs-thermochem importer (a planted second importer fails `check-stack-lock`); G-VV-CG0-05 (PD-01), CG0-06, CG0-07 (PD-12) and CG2-07 against the dev oracle; UA-07/08 fallbacks local; e2e: J-B kinetics card re-referenced and logged |
@@ -8120,3 +8129,3 @@
 | BD-172 | J-B-05 exposure stage and the service-life battery | WP-33 | BD-147, BD-131, BD-190, BD-191 | Ordered histories through durability, including light (`Irradiance`) and cleaner-wipe segments; the migration flag from BD-190 and the measured-only surface slot; `FCHEM-DUR-MECHANISM-UNRANKED` before marker data; 100 % of planted "N-year" queries refuse [402] (G-WEDGE-02 row 4) |
-| BD-173 | G-WK-02 RECONV, quarterly from month 6 | WP-26 | BD-082 | Each quarter's record against the union of conditions; consecutive failures counted for KILL-WK-02 |
+| BD-173 | G-WK-02 RECONV, quarterly from month 6 | WP-26 | BD-082 | Each quarter's record against the union of conditions; consecutive measured failures counted for KILL-WK-02. With KILL-WK-03 active, report no admitted worker and no RECONV measurement |
 | BD-188 | All-atom extension of the `probes/w7-md-pilot/` engine for the G-RUNG-15 case | WP-15 | BD-119 | Off-graph (ADR-016.8; it adds no probe): bonded terms (bonds, angles, torsions), erfc-damped real-space electrostatics plus the declared reciprocal part, or a declared cutoff scheme, and a dev-only all-atom force field (INV-RUNG-15; OPEN-OWN-13 (a)); unit tests per force term against finite differences; PD-28 (a planted Newton's-third-law violation) fails and the energy-drift control passes; metamorphic: a rigid translation and rotation leave energies and relative forces unchanged; JSON-lines log; `check-schedule` still shows ≤ 2 probes and no crate dependent (R1 review) |
@@ -8129,5 +8138,5 @@
 | BD-177 | Month-12 flagship battery on one surface | WP-31 | BD-168, BD-169, BD-170, BD-171, BD-172, BD-187, BD-184 | G-WEDGE-02 row 8: both flagships through CLI and MCP with fresh receipts; KILL-GYM-06 measured; the KILL-GYM-01 census inputs (task, candidate, arm and ladder manifests) frozen for the month-18 census (§56.6) |
-| BD-178 | Activate the M2 gates (61 live) | WP-28 | BD-136, BD-144, BD-145, BD-147, BD-148, BD-153, BD-161 | The 15 gates §48.14 adds at M2 (CG0-02 among them) recorded with both arms at HEAD; under the D-003 freeze branch only the gates whose owner crates exist are activated, the rest stay published with owner and date |
+| BD-178 | Activate the M2 gates (61 live) | WP-28 | BD-136, BD-144, BD-145, BD-147, BD-148, BD-153, BD-161 | The 15 gates §48.14 adds at M2 (CG0-02 among them) recorded with both arms at HEAD; under either fallback branch activate only gates with the relevant implemented scope and live evidence, and list deferred gate IDs with owner, prerequisite and date |
 | BD-179 | Documentation, M2 | WP-39 | BD-168, BD-141 | MCP tool docs and the refusal catalogue regenerated and executed in CI; delivery records current |
-| BD-180 | G-WEDGE-02 gate record (M2 exit) | WP-37 | BD-149, BD-155, BD-157, BD-159, BD-163, BD-164, BD-167, BD-173, BD-174, BD-175, BD-176, BD-177, BD-178, BD-179 | Rows 1–8 of §37.5 PASS or exit on their fallbacks, or in their freeze forms through BD-143's edge record; 26 crates (25 without io), worker 2, MCP 1 (fewer under the freeze branch or KILL-WK-03, as recorded); the §54.4 kill checks recorded; the M3 bead round minted from §56.6 |
+| BD-180 | G-WEDGE-02 gate record (M2 exit) | WP-37 | BD-149, BD-155, BD-157, BD-159, BD-163, BD-164, BD-167, BD-173, BD-174, BD-175, BD-176, BD-177, BD-178, BD-179 | Rows 1–8 of §37.5 PASS or exit on their fallbacks, or in their freeze forms through BD-143's branch manifest and the surviving evidence receipts; 26 crates (25 without io), worker 2, MCP 1 (fewer under the freeze branch or KILL-WK-03, as recorded); the §54.4 kill checks recorded; the M3 bead round minted from §56.6 |
 
```

### R2-cod_1-02 — Budget ER-V on independent held-out units before buying coupons

At the worked p₀ = 0.8, even a maximally favourable ten independent successes has tail 0.8¹⁰ = 0.107374, so no outcome can pass at αᵣ = 0.05 or 0.025. Six to ten coupons is the entire MVC-2 budget, before any reserve or grouping by lot, source or regime. The extra units might exist in another admissible, independently blinded source **[U]**. The current plan names no such cohort. Calling the 6–10 per-coupon comparisons ER-V in §34.3 and §54.6 conflicts with the stricter G-CLM-05 rule. The new §56.6 task then waits for the corpus seal, due at the same exit at which its fully registered attempt is expected. Earlier witnessed registration on blinded metadata solves that sequencing problem without relaxing any of the R1 statistics. (Plan:1368–1376, 1401–1416, 4285–4290, 4693, 7487, 7493–7502, 8151–8152. R1 disposition: `planning/reviews/R1_cc_1_INTEGRATION.md:288–297`.)

```diff
--- a/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
+++ b/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
@@ -4284,8 +4284,8 @@
 | MVC-1 (month 12) | ≥8 PU and PE/EVA foams at 30–320 kg/m³, with ≥4 CC-BY PU-foam papers (relative density, cell size, k, modulus, compression set). ≥12 pairwise hydrolysis and plasticizer studies, scored ordinally (Kendall τ, pairwise accuracy) and on G′(1 Hz) direction, never on absolute lifetime. NULL-R is scored only on rule-undecidable pairs (DR-X2-08). | Ordinal mechanism ranking at ER-E1; foam-scaling claims at Estimated |
-| MVC-2 (months 12–24) | 6–10 physical coupons, 2–3 chemistries per flagship, raw instrument files, calibration certificates, all 15 `CorpusDataset` fields, ≥25 % of formulations untouched by calibration. B5 estimates $5K–$15K [U]. | First ER-V attempts (M4) on per-coupon comparisons |
-
-**DESIGN, cluster sizing (C130, C132, C149).** Count independent clusters (lineage × specimen batch), not rows. Showing
-a pass rate ≥ p0 with zero failures at γ = 0.05 needs n ≥ ln γ / ln p0: 14 clusters at p0 = 0.8 and 29 at p0 = 0.9.
-For 80 % power at p0 = 0.8 against p1 = 0.95, about 30 to ≥37 clusters are needed, and roughly double that under
-anytime-valid statistics (fs-eproc). So MVC-2's 6–10 coupons support per-coupon ER-V comparisons, never a rate claim.
+| MVC-2 (months 12–24) | 6–10 physical coupons, 2–3 chemistries per flagship, raw instrument files, calibration certificates, all 15 `CorpusDataset` fields, ≥25 % of formulations untouched by calibration. B5 estimates $5K–$15K [U]. | Lab round-trip and scoped coupon comparisons at the earned rung; assess ER-V separately |
+
+**DESIGN, cluster sizing (C130, C132, C149).** Report the independent blocks available in each regime, the number
+reserved from calibration, and the required n and critical count from §10.5 at the allocated αᵣ. At p₀ = 0.8,
+ten successes in ten independent units have exact tail 0.107374. MVC-2 as budgeted is a pilot; any ER-V attempt needs
+a separately identified, deliverable cohort sufficient for the registered design and meeting §7.2.
 
@@ -7494,5 +7494,5 @@
 |---|---|
-| **Goal** | Reproduce blind held-out formulation rankings for both flagships where eligible data exist; make the first ER-V attempts through `fchem-admit`; settle every [M] lane; ship a third-party verification bundle |
+| **Goal** | Reproduce blind held-out formulation rankings for both flagships where eligible data exist; run the first ER-V attempts through `fchem-admit` where the pre-acquisition cohort review admits a design; settle every [M] lane; ship a third-party verification bundle |
 | **Artifacts** | The K-PROMO path in `fchem-admit`, deny-all until P-FCHEM-ADMIT-1 holds in full, with the per-query claim binding (the private `ClaimAdmissionHandle` and canonical claim digest from BD-050, extended to promotion). The ER-V design registration (frame, blocks, success predicate, p₁, power) sealed before any outcome access. The verification bundle over fs-package and fs-checker (FD-09). MVC-2 sealed by month 24. SRM-MLIP entry after SRM-QM admission; SRM-PF entry. A state record for every lane, graduated or shelved in one of the §54.9 states |
-| **Acceptance** | G-WEDGE-04 rows 1–5 (§37.5). G-CLM-05: the registered §10.5 design (frame, estimand, one unit per dependence block, success predicate, p₀, p₁, planned power), registered before outcome access, passing its one-sided exact (Clopper–Pearson) test at the allocated αᵣ; worked cases at p₀ = 0.8: 28/30 at αᵣ = 0.05, 38/41 at αᵣ = 0.025, while 29/30 at αᵣ = 0.025 (power 0.554) is underpowered and not run (C149; D-004; R1 review). G-RUNG-06 per admitted molecular slot, which measures BET-14. G-RUNG-12 before SRM-MLIP trains. UA-16 is needed here (Appendix F) |
+| **Acceptance** | G-WEDGE-04 rows 1–5 (§37.5). G-CLM-05: the registered §10.5 design (frame, estimand, one unit per dependence block, success predicate, p₀, p₁, planned power), registered before outcome access; any qualifying attempt must pass its one-sided exact (Clopper–Pearson) test at the allocated αᵣ; worked cases at p₀ = 0.8: 28/30 at αᵣ = 0.05, 38/41 at αᵣ = 0.025, while 29/30 at αᵣ = 0.025 (power 0.554) is underpowered and not run (C149; D-004; R1 review). G-RUNG-06 per admitted molecular slot, which measures BET-14. G-RUNG-12 before SRM-MLIP trains. UA-16 is needed here (Appendix F) |
 | **Kill / freeze at exit** | KILL-CLM-02 consequence: if it fired, ER-V is declared unreachable in-plan and row 4 becomes ER-E1 scoring. KILL-WEDGE-13 (BET-10) and KILL-RUNG-08 decided: measured, or `UNMEASURED-KILLED` if no powered paired DMA + probe-tack set or no plateau evidence exists (E036). KILL-DUR-02 at this exit if OPEN-OWN-08 caps the plan at 24 months. KILL-WEDGE-14 (proxy citation, continuous). KILL-VV-06. BET-14 has no kill: if no molecular slot passed, the lanes stay gated campaign lanes and OPEN-OWN-04 is asked again with the measured results. A red G-WEDGE-04 means re-scope before M5 spend |
@@ -7501,3 +7501,3 @@
 | **Owner rulings due** | OPEN-OWN-08: under a 24-month cap the plan ends at this exit, G-WEDGE-05 and -06 do not exist, and no DUR4 claim is made |
-| **May claim at exit** | DUR2 exposure-bounded comparisons against controls. First ER-V attempts, each in a fixed regime for per-coupon comparisons; 6–10 coupons never support a rate claim (§34.3). ER-E1 and Rank elsewhere |
+| **May claim at exit** | DUR2 exposure-bounded comparisons against controls. Report MVC-2 coupon results at their earned rung. ER-V only where the separate G-CLM-05 design passed and `fchem-admit` bound its admission to the query. Otherwise record the no-ER-V fallback and the reason. |
 
@@ -7628,3 +7628,3 @@
 | Month 18 | G-WEDGE-03; G-CLM-01 (KILL-GYM-03); KILL-GYM-01 (frozen census); KILL-CLM-02 (live enrolled witness) | M3 epic (§56.6) |
-| Month 24 | G-WEDGE-04; MVC-2 sealed; first ER-V attempts; KILL-WEDGE-13 and KILL-RUNG-08 decided at the latest; end of the ≤ 2-lane SRM default (OPEN-RUNG-13); KILL-DUR-02 under a 24-month cap | M4 epic |
+| Month 24 | G-WEDGE-04; MVC-2 sealed; first eligible ER-V attempts or recorded no-ER-V disposition; KILL-WEDGE-13 and KILL-RUNG-08 decided at the latest; end of the ≤ 2-lane SRM default (OPEN-RUNG-13); KILL-DUR-02 under a 24-month cap | M4 epic |
 | Month 30 | G-WEDGE-05; KILL-DUR-02 at the latest | M5 epic |
@@ -8151,3 +8151,4 @@
 | M3–M4 | MVC-2 if OPEN-OWN-06 funds it; the lab round-trip kit on real coupons | WP-35 | OPEN-OWN-06 ruling | MVC-2 sealed by month 24 |
-| M4 | The ER-V design registration (frame, blocks, success predicate, p₁, power; §10.5) sealed before any outcome access; K-PROMO after G-CLM-05, with the per-query claim binding (`ClaimAdmissionHandle` and claim digest, BD-050) and its L12 arm; the verification bundle; first ER-V attempts | WP-06, WP-07 | MVC-2 seal | G-WEDGE-04 rows 1–4 |
+| M3 before acquisition or archive access | Qualify any proposed ER-V cohort from blinded metadata: funded or access-cleared independent blocks per regime, witness and outcome/analysis dates, allocation αᵣ, critical count and power. Seal the full §10.5 design before access. Report unavailable cohorts with the shortfall and the no-ER-V exit. | WP-06, WP-07, WP-35 | Funded cohort or approved blinded archive with a custodian; M2 review identifies candidate sources | Qualified registration or no-ER-V disposition |
+| M4 | Run eligible registered ER-V attempts after acquisition or authorized archive release. K-PROMO requires G-CLM-05 plus per-query claim binding (BD-050) and its L12 arm. Complete the verification bundle independently. | WP-06, WP-07 | Sealed registration and outcome availability for each attempt | G-WEDGE-04 rows 1–4, including row 4's no-ER-V fallback where needed |
 | M4 | KILL-WEDGE-13 (BET-10) and KILL-RUNG-08 decided: a powered paired DMA + probe-tack test and the plateau evidence, or `UNMEASURED-KILLED` at the M4 exit (E036) | WP-33, WP-12 | MVC-1 or MVC-2 paired films | The M4 exit record |
```

### R2-cod_1-03 — Make K1's independent unit and deadline outcome decidable

R1 correctly separates predictive baselines from NULL-R's decision costs and flags dependence between pairs (`planning/reviews/R1_cod_1_INTEGRATION.md:210–238`). The current fallback design can still have effectively one unit. In a complete set of 28 unordered comparisons on eight specimens, the pairs containing specimen 1 link to every other pair through a shared specimen, so transitive aggregation yields one component even if the eight specimens are independent. The per-specimen arm-swap example gives no exchangeability guarantee under a weaker null of equal average predictive loss. A paired deployment claim needs a stated estimand and an inference rule justified for that null.

A discovered series can have the wrong observables, too few independent panels, or unready outcomes. Lab funding in month 3 does not create the month-9 scored dataset, especially on the MVC-2 calendar. In those cases BD-155's current normal form offers PASS or MEASURED-MISS only, and BD-123 is the month-3 decision tasked by BD-142 to cover the month-6 no-data arm. Register a data-feasibility checkpoint at month 6 and a terminal statistic at month 9 if feasible. Keep the accepted KILL-RUNG-01 fallback intact. (Plan:1674–1688, 1964–1980, 4268–4285, 4682, 7034, 7471, 7622–7623, 8033, 8064, 8101.)

```diff
--- a/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
+++ b/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
@@ -1970,5 +1970,5 @@
 | Freeze | Cohort, paired loss, material effect, ties, censoring, lot/source clusters and power analysis sealed before scoring | DR-X3-11 |
-| Statistic | Paired loss difference (concordance on identical pairs) against the frozen predictive comparator; Kendall τ per arm reported. Pairs that reuse a specimen or share a dependence block are aggregated before inference, since pairwise concordances on shared specimens are dependent. An exact permutation tail is used only when the registered assignment is exchangeable under the paired null (e.g. a per-specimen swap of the two arms' predictions); otherwise a valid predeclared bound on independent block differences. Material edge and power are declared before draws | ADJ_cod1 check 5; §12.5 (R1 review) |
+| Statistic | Define the independent sampling unit before drawing: use disjoint prespecified matched pairs, or independently sampled panels with a fixed within-panel pairing and weighting rule. A panel contributes one bounded mean concordance-loss gain against the frozen predictor, retaining all eligible comparisons and scoring refusals under the sealed policy. Rebuild dependence blocks before power calculations; overlapping panels that connect transitively form one unit. Freeze the design's population estimand and one-sided decision for a material gain, with α and power. Use permutation only under a justified assignment law for that null; otherwise use a valid bound for independent panel gains. Pooled Kendall τ per arm is diagnostic. | ADJ_cod1 check 5; §12.5 |
 | Power arithmetic | Null SD of τ is √(2(2n+5)/(9n(n−1))) = 0.2887 at n = 8 (0.1622 at n = 20), for one correlation over independent untied items. One-sided 5% against zero needs τ̂ ≳ 0.47 (normal) or ≥ 0.571 (exact, tail 0.031). Beating a fixed comparator at 0.30 needs τ̂ > 0.775. These are single-correlation planning checks; the paired comparison is sized from its frozen design | D-004; ADJ_cod1; App. E |
-| Reading | n = 8 is a pilot scope. A powered miss is `MeasuredMiss` for that slot use. No eligible series by month 6 is `UnmeasuredKilled` (E036), recorded separately | D-004 |
+| Reading | n = 8 is a pilot scope. At month 6 confirm an eligible, powered design with outcomes deliverable by month 9; no such path gives `UNMEASURED-KILLED`. For an eligible test use the frozen rule at month 9: a completed powered test that misses the admission criterion is `MEASURED-MISS` for the slot; missing eligible measurement at the analysis date is `UNMEASURED-KILLED`. Publish the effect and interval. | D-004; E036 |
 | If killed | SR1b stays SeedPrior/Rank tooling; no predictive claim; no further rung investment. The architecture is unchanged | BET-01 (meta BET-1) |
@@ -4269,4 +4269,4 @@
 (the file or page hash), member count, which variables vary, which observables exist, and whether uncertainty is stated.
-A search that finds nothing still produces its report: it turns K1 from `UNMEASURED-KILLED` into a recorded result
-(D-004). "≥8" is a search target; the ≥25 % holdout is a floor (D-004).
+A search that finds nothing still produces its report. It documents the reason for an `UNMEASURED-KILLED` decision
+at the month-6 design review (D-004). "≥8" is a search target; the ≥25 % holdout is a floor (D-004).
 
@@ -4681,3 +4681,3 @@
 | | 6 | The coating schema carries the three state variables. G-DUR-01 (A-5): an equal-G′ pair with a different counterface or contamination returns Indeterminate unless probe results exist. | none | C067; D-008 |
-| | 7 | KILL-RUNG-01 (K1) measured at month 9 as a frozen paired test, or recorded `UNMEASURED-KILLED` at month 6 | none | E036; D-004 |
+| | 7 | KILL-RUNG-01 (K1) has its dated §15.4 disposition: eligible test analyzed at month 9, or `UNMEASURED-KILLED` at the applicable month-6 or month-9 deadline | none | E036; D-004 |
 | | 8 | Both flagship journeys run on one CLI/MCP surface with fresh receipts | none | — |
@@ -7033,3 +7033,3 @@
 | KILL-DATA-05† | KILL-B7-1 | Any GPL translation, `gaff2.dat`, SGTE, PoLyInfo, COMPASS, ORCA or MACE-OFF23 (ASL) weight in the repo or CI | G-DATA-06 | Continuous | Stop-ship; purge and regenerate cleanly |
-| KILL-RUNG-01 | B2 K1 | SR1b/SR2 show no material predictive edge over R∅ on the frozen paired test (G-RUNG-13; §12.5), with NULL-R compared under §25.5; or no eligible PU series exists by month 6 (`UNMEASURED-KILLED`) | G-RUNG-13; G-DATA-17 | Month 9 (month 6 if no data) | Middle-out is abandoned as a **predictive** ladder: rungs stay Prior/Rank tooling, no predictive claim, no further rung investment, data-led design with physics-guided interpolation. B2 freezes R3 planning; under ADR-015 that means SR3 keeps the envelope already scheduled for it in §54.9 (W7, the G-RUNG-15 timing case, the G-RUNG-05 battery and its G-RUNG-06 tests) and gets no budget beyond that until its own G-RUNG-06 passes, and the lane stays on the roadmap (R1 review) |
+| KILL-RUNG-01 | B2 K1 | SR1b/SR2 show no material predictive edge over R∅ on the frozen paired test (G-RUNG-13; §12.5), with NULL-R compared under §25.5; or month 6 has no eligible powered design deliverable by month 9, or the sealed month-9 analysis has no eligible measurement (`UNMEASURED-KILLED` in both cases; §15.4) | G-RUNG-13; G-DATA-17 | Month 9 (month 6 if no data) | Middle-out is abandoned as a **predictive** ladder: rungs stay Prior/Rank tooling, no predictive claim, no further rung investment, data-led design with physics-guided interpolation. B2 freezes R3 planning; under ADR-015 that means SR3 keeps the envelope already scheduled for it in §54.9 (W7, the G-RUNG-15 timing case, the G-RUNG-05 battery and its G-RUNG-06 tests) and gets no budget beyond that until its own G-RUNG-06 passes, and the lane stays on the roadmap (R1 review) |
 | KILL-RUNG-02 | B2 K2 | β3 fails as restated per one-hour 8-core run (D-001): at month 12 no eligible all-atom timing receipt (`UNMEASURED-KILLED`), a frozen 30k-atom all-atom workload below 0.10 ns per run (`MEASURED-MISS`), or 0.10 to < 0.21 ns with no recorded owner allocation (§17.7) | G-RUNG-15 | Month 12 | MD frozen to united-atom PCM and alkyl tasks (W7, W1-UA); no all-atom polymer MD |
@@ -7622,3 +7622,3 @@
 | Month 6 | G-WEDGE-01; MVC-0 sealed; KILL-WEDGE-02, -06, -08; KILL-VV-01, -03, -04, -05; KILL-GYM-04; KILL-SUB-05; KILL-DATA-04 and KILL-RUNG-01 (no-data arm); the month-6 owner rulings; G-WK-02 starts quarterly | BD-123, BD-125, BD-133, BD-135…BD-142, BD-173, BD-185 |
-| Month 9 | G-RUNG-13 (KILL-RUNG-01 measured); G-GYM-06; G-GYM-09 full run | BD-155…BD-157 |
+| Month 9 | G-RUNG-13 (KILL-RUNG-01 terminal disposition if still open after month 6); G-GYM-06; G-GYM-09 full run | BD-155…BD-157 |
 | Months 9–12 | G-GYM-07, -08; KILL-GYM-02 | BD-160, BD-162 |
@@ -8032,3 +8032,3 @@
 | BD-122 | Lineage audit and de-duplication | WP-34 | BD-052 | G-DATA-03 audit on a sample (for example 50 "Gold" polymers, C137) prints independent-cluster counts; fewer than 14 fires KILL-DATA-01 |
-| BD-123 | Month-3 branch record (D-003; OPEN-OWN-06) | WP-37 | BD-073, BD-001 | ADR records one of the three §34.2 branches; under the freeze branch `schedule.toml` marks the M2 physics rows slipped (ADR-016.12) |
+| BD-123 | Month-3 branch record (D-003; OPEN-OWN-06) | WP-37 | BD-073, BD-001 | ADR records one of the three §34.2 branches; under the freeze branch `schedule.toml` marks the M2 physics rows slipped (ADR-016.12). WP-34 also supplies a separate dated month-6 K1 feasibility receipt for BD-142: cohort provenance, independent units, planned power and analysis availability. Record the KILL-RUNG-01 no-design disposition there if needed; cite KILL-DATA-04 only when its own trigger holds |
 | BD-124 | Month-4 tripwire | WP-34 | BD-121, BD-122, BD-073 | G-DATA-18 record: admitted PCM benchmarks and matched formulation evidence counted; KILL-DATA-03, KILL-WEDGE-09 and RISK-06 status recorded |
@@ -8100,3 +8100,3 @@
 | BD-154 | NULL-2, NULL-R and pre-analysis plans | WP-19 | BD-143, BD-091 | NULL-2 joins `J0-touch` scoring; NULL-R encoded from a sourced rule of thumb as a cohort selector (it defines the rule-undecidable subset) and compared only under §25.5's registered costs; G-GYM-12 planted battery both ways; plans frozen before any score |
-| BD-155 | K1: G-RUNG-13 (month 9) | WP-12 | BD-153, BD-145, BD-154, BD-125, BD-117 | Frozen paired test (D-004) of SR1b/SR2 against R∅ on crosslinked-PU orderings, with NULL-R compared only under §25.5's registered costs; sealed; pass or `MEASURED-MISS` recorded for KILL-RUNG-01 (BET-01). **Freeze form** (D-003 freeze branch): not run; BD-180 cites the month-6 `UNMEASURED-KILLED` record (KILL-DATA-04) through BD-143's edge record |
+| BD-155 | K1: G-RUNG-13 (month 9) | WP-12 | BD-153, BD-145, BD-154, BD-125, BD-117 | Frozen paired test (D-004) of SR1b/SR2 against R∅ on crosslinked-PU orderings, with NULL-R compared only under §25.5's registered costs; sealed by the month-6 feasibility checkpoint in BD-123. Record the §15.4 terminal disposition and actual denominator. If month 6 already fired KILL-RUNG-01, BD-180 cites that receipt through BD-143's edge record. Cite KILL-DATA-04 in addition only when its trigger holds |
 | BD-156 | Prediction seals: G-GYM-06 (month 9) | WP-22 | BD-150, BD-100 | `predict.seal/list/score`; the seal chain replays; a reordered seal rejected; `FCHEM-GYM-PRESEAL-INGEST` [850] on a pre-seal ingest |
```

### R2-cod_1-04 — Keep the measured-ingest fixture green under the production deny-all policy

BD-191 closes on measured ingest admitting through K-OBS. It depends on BD-151, whose production path denies positive authority until A3 is available; BD-157's M2 positive arm is explicitly fixture-only, and the live witness is a later M3 task. Thus the default policy can prevent BD-191 → BD-172 → BD-177 → BD-180 from closing. That path persists even with a successful physical-cohort search. R1's changes to A3 and the fixture policy were sound. Apply the same boundary to the new measured-only cards. Preserve the plan's permission to retain authorized but unadmitted raw observations and require production to refuse positive authority there. For the fixture use the same entry point and a test-only policy; a live enrolled witness remains required for KILL-CLM-02. Live witness availability **[U]**. (Plan:925–939, 3281–3285, 8097, 8103, 8119, 8120, 8129, 8132, 8149; `planning/reviews/R1_cc_1_INTEGRATION.md:288–296, 352–364`.)

```diff
--- a/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
+++ b/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
@@ -8118,3 +8118,3 @@
 | BD-190 | Film-migration transport in `fchem-rung-meso` (§16; OPEN-RUNG-09 default: local kernel, UA-23) | WP-13 | BD-145 | 1-D migration with partition and declared source faces: a migrant without a declared source face refuses; the substrate-face (x = 0) reservoir is supported beside the cleaner and air faces; unit tests per boundary condition; the migration-with-partition MMS rows declared as data (CG1-01); metamorphic: mirroring the faces mirrors the profile; surface accumulation reported as a flag, never as tack (§16.6 failure modes); e2e: the J-B-05 exposure stage's migration flag logged (R1 review) |
-| BD-191 | Measured-only M2 cards and their keys | WP-18 | BD-152, BD-151 | PROT-AGE-06 (with its mandatory dark-control arm at matched specimen T and RH), PROT-AGE-07, PROT-SURF-01 and PROT-DSC-04 pass `protocol.check` as measured-ingest-only cards: their measured ingest admits through K-OBS, and a virtual run of each refuses; `lab.sheet` refuses a planted light-only plan with `FCHEM-DUR-NO-DARK-CONTROL`; the §30.5 rows `recovery_time_to_fraction`, `oxidation_induction_time` and the four surface keys (`surface_roughness_sq`, `specular_gloss_60`, `water_contact_angle`, `kinetic_friction_coefficient`) registered with their mandatory axes, a card missing one refused (G-DATA-13); e2e: the J-B-05 measurement plan lists the cards (R1 review) |
+| BD-191 | Measured-only M2 cards and their keys | WP-18 | BD-152, BD-157 | PROT-AGE-06 (with its mandatory dark-control arm at matched specimen T and RH), PROT-AGE-07, PROT-SURF-01 and PROT-DSC-04 pass `protocol.check` as measured-ingest-only cards: their witnessed fixture admits through K-OBS only under BD-157's test policy, a virtual run of each refuses, and production without A3 may retain the permitted raw record but yields no positive admission. The fixture's receipt cannot enter the production receipt store or satisfy KILL-CLM-02; `lab.sheet` refuses a planted light-only plan with `FCHEM-DUR-NO-DARK-CONTROL`; the §30.5 rows `recovery_time_to_fraction`, `oxidation_induction_time` and the four surface keys (`surface_roughness_sq`, `specular_gloss_60`, `water_contact_angle`, `kinetic_friction_coefficient`) registered with their mandatory axes, a card missing one refused (G-DATA-13); e2e: the J-B-05 measurement plan lists the cards (R1 review) |
 | BD-172 | J-B-05 exposure stage and the service-life battery | WP-33 | BD-147, BD-131, BD-190, BD-191 | Ordered histories through durability, including light (`Irradiance`) and cleaner-wipe segments; the migration flag from BD-190 and the measured-only surface slot; `FCHEM-DUR-MECHANISM-UNRANKED` before marker data; 100 % of planted "N-year" queries refuse [402] (G-WEDGE-02 row 4) |
```

### R2-cod_1-05 — Make the DUR4 enrollment cut a real scheduling decision

R1 considered a month-0 bead and deliberately used BD-139 because no ruling or lab was available at launch (`planning/reviews/R1_cc_1_INTEGRATION.md:294–304`). The new evidence is the integrated dependency calendar. At BD-139 a 36-month horizon already missed its latest start by six months. At the earliest scheduled ordinary MVC-2 acquisition, even instant enrollment gives H ≤ 24 months; a staggered roster needs its last relevant unit on test by month 36 − H. BD-139 does identify missed windows. It cannot make a missed enrollment possible. Treat longer horizon qualification as conditional on an earlier owner-funded cohort or an independently admissible existing cohort with the required pre-acquisition design **[U]**. Do not enlarge MVC-2 implicitly or add a launch blocker for ordinary tooling. (§9.6 at Plan:1250–1269; Plan:7313–7316, 7487, 7518–7521, 8060, 8155.)

The exit's wording also needs to accept what the analysis accepts. At the worked α = q_max = 0.05, one early failure among 93 independently enrolled units with the others observed through H can satisfy the exact bound. §54.8's literal “observed through the full stated horizon” for all units would reject it, or invite dropping the early failure. Cite the fixed cohort's ascertainment rule from §9.6. I reproduced the 59, 93, 124 and 153 thresholds by inverting the lower binomial tail. (Plan:1251–1269, 4695–4699, 7519, 8093.)

```diff
--- a/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
+++ b/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
@@ -4696,3 +4696,3 @@
 | | 2 | Assimilated posteriors stay `Estimated` (fs-assimilate has no promotion API). No output converts chamber or model time to field time. | none | E141; MR47 |
-| **G-WEDGE-06** (month 36; end of M6) | 1 | The earliest DUR4 claim stands on a CR-07-admitted bound meeting §9.6's enrollment, horizon and bound criteria: ≥ 59 independently enrolled representative units, each resolved through the full stated horizon, and an exact upper failure bound ≤ q_max at one frozen analysis. Worked case: zero failures in 59 gives a one-sided 95% upper bound of 0.049508 (R1 review). | no DUR4 claim | DR-X1-8; B4 |
+| **G-WEDGE-06** (month 36; end of M6) | 1 | The earliest DUR4 claim stands on a CR-07-admitted bound meeting §9.6's enrollment, horizon and bound criteria: ≥ 59 independently enrolled representative units, each ascertained by the frozen analysis date under §9.6, with early failures and conservative withdrawal-as-failure retained, and an exact upper failure bound ≤ q_max at one frozen analysis. Worked case: zero failures in 59 gives a one-sided 95% upper bound of 0.049508 (R1 review). | no DUR4 claim | DR-X1-8; B4 |
 | | 2 | Final journey receipts are archived with replay handles | none | — |
@@ -6982,3 +6982,3 @@
 | G-WEDGE-05 | M5, month 30 | DUR2/DUR3 checkpoint forecasts (C144); the exit criterion is not defined in any source (OPEN-WEDGE-09) | Default: no DUR claim above DUR1 |
-| G-WEDGE-06 | M6, month 36 | The earliest DUR4 claim: ≥ 59 independently enrolled units observed through the full stated horizon (DR-X1-8, D-015), with G-DUR-04 and the CR-07 receipt meeting §9.6's enrollment, horizon and failure-bound criteria (worked 59/59 case: 0.049508 at α = 0.05); only if OPEN-OWN-08 sets 36 months | No DUR4 claim |
+| G-WEDGE-06 | M6, month 36 | The earliest DUR4 claim: ≥ 59 independently enrolled units ascertained under §9.6 (DR-X1-8, D-015), with G-DUR-04 and the CR-07 receipt meeting §9.6's enrollment, horizon and failure-bound criteria (worked 59/59 case: 0.049508 at α = 0.05); only if OPEN-OWN-08 sets 36 months | No DUR4 claim |
 
@@ -7315,3 +7315,3 @@
 | OPEN-OWN-07 | Ratify or amend the five-item loss ordering that weighs posture against scope (C001) | It weighs every recommendation (R001–R013) and the build order, and is a lead-agent HYPOTHESIS | The MOR weighting | Ratified → it stands. Amended → R001–R013 are re-ranked and the build order re-checked | Month 2 |
-| OPEN-OWN-08 | Horizon: 24 months (B5) or 36 (ADR-017)? (X-R1-5; D-015) | A DUR4 claim needs ≥ 59 representative units observed through its stated horizon (DR-X1-8); a horizon H in a 36-month plan needs units in exposure by month 36 − H | No DUR4 claim within the plan | 36 → M5 and M6 run, and DUR4 at month 36 only if OPEN-OWN-06 supplies the units in time. 24 → the plan ends at M4 with DUR2/DUR3 forecasts at most | Month 6, with OPEN-OWN-06 |
+| OPEN-OWN-08 | Horizon: 24 months (B5) or 36 (ADR-017)? If a full 36-month duty claim is requested, is the separate DUR4 enrollment funded and approved at launch? | A DUR4 cohort needs ≥ 59 independent representative units and a §9.6 design. The latest eligible enrollment for horizon H is month 36 − H. | No DUR4 claim within the plan | 36 → M5 and M6 run. Qualify DUR4 only with timely admissible enrollment and a passing bound. A later cohort can support only its own predeclared, shorter H. 24 → the plan ends at M4 with at most DUR2/DUR3 forecasts. | Horizon by month 6. Decide funding, design and enrollment by month 36 − H for the optional DUR4 scope. |
 | OPEN-OWN-09 | Keep R1's separate crates on a dependency-closed schedule, or take the X-R1-6 merges (polymer into molgraph, wire into claim, fsim-client into runtime, the cli hosted in gym), reaching 18 by month 6 (rows 11 / 18 / 22 / 23, §54.10; R1 review)? (X-R1-6; D-002) | **FACT (D-002):** `J0-touch` needs 12 crates plus the worker and both journeys need 13; with the merges, 9 and 10. Merging saves crates now at a later refactor cost | ADR-016: separate crates, dependency-closed, with KILL-PORT-02 and the 14-day freeze (the meta default preferred merges; ADR-016 binds) | Merges → the §44 schedule shrinks and gate owners are renamed; the gate set is unchanged. Separate → the default holds | Month 2, before any crate beyond the month-2 list |
@@ -7518,4 +7518,4 @@
 | **Goal** | The earliest DUR4 claim, and the archive |
-| **Acceptance** | G-WEDGE-06 rows 1–2 (§37.5): ≥ 59 independently enrolled representative units observed through the full stated horizon H and a CR-07-admitted exact upper failure bound ≤ q_max at one frozen analysis (§9.6), where zero failures in 59 give a one-sided 95 % upper bound of 0.049508 on the failure fraction (DR-X1-8; D-015); final journey receipts archived with replay handles |
-| **Data, rulings** | Units must be in exposure by month 36 − H, which needs OPEN-OWN-06 to have supplied them and OPEN-OWN-08 to have set 36 months |
+| **Acceptance** | G-WEDGE-06 rows 1–2 (§37.5). For DUR4, ascertain ≥ 59 independently enrolled representative units using §9.6's full-horizon, early-failure and withdrawal rules, and require the CR-07-admitted exact upper failure bound ≤ q_max at the frozen analysis. Archive final journey receipts with replay handles on either exit. |
+| **Data, rulings** | For an optional 36-month duty horizon, fund and approve the §9.6 design and have the roster on test at launch, or show admissible pre-existing enrollment with the same guarantees. Otherwise register only a prospective horizon whose cohort can enter by month 36 − H. If no cohort qualifies, take the no-DUR4 archive exit. |
 | **May claim at exit** | At most "family F met endpoint limits X under protocol P through observed horizon H" (B4). Without the units: the scope that passed, plus `OutOfHorizon`. Never a service life |
@@ -8059,3 +8059,3 @@
 | BD-138 | Month-6 ratio and cost report | WP-28 | BD-136 | ≥ 50 % of the G-WEDGE-01 rows green with live batteries, counted over the claim-row keys frozen with the wedge acceptance manifest (KILL-VV-01; an empty denominator cannot qualify); nightly CG0–CG5 ≤ 64 core-hours with every job inside one RULE 1.1 envelope (KILL-VV-03; BET-19) |
-| BD-139 | Month-6 owner rulings or defaults | WP-37 | BD-001 | OPEN-OWN-04, -05, -08, -10, -11, -12, -13 (b) and -14 each closed by ADR or recorded as governed by its default; if OPEN-OWN-08 sets 36 months, the ruling states the horizon H and the record states the DUR4 enrollment deadline (units in exposure by month 36 − H, §53.2) and whether OPEN-OWN-06's lab can meet it, so an unreachable H is recorded at month 6, not discovered at month 36 |
+| BD-139 | Month-6 owner rulings or defaults | WP-37 | BD-001 | OPEN-OWN-04, -05, -08, -10, -11, -12, -13 (b) and -14 each closed by ADR or recorded as governed by its default; if OPEN-OWN-08 sets 36 months, the ruling states the horizon H and the record states the DUR4 enrollment deadline (units in exposure by month 36 − H, §53.2) with dated qualifying enrollment or a funded acquisition and ascertainment plan that can still meet it. A missed cutoff triggers the no-DUR4 disposition for that H at once. Ordinary tooling remains independent of enrollment |
 | BD-140 | KILL-SUB-05 checkpoint | WP-38 | BD-012, BD-127 | The status of UA-01, -05, -06, -09, -10 and -11 recorded two quarters after each filing date (BD-012); if not accepted, the §32.6 local fallbacks (`material-tsv-v1` and `constitutive-v1` cards plus the `fchem.sidecar.v1` block, emitted under `fchem-*` pack ids; manifest-compatible, never presented as FrankenSim formats; §51.1) are the recorded fallback |
```

### R2-cod_1-06 — Measure PCM contact input and latent-front flux as different quantities

Differentiate the temperature profile implied by App. E.12. For the positive heat flux toward the front,
`q(x,t)=kΔT exp(−x²/(4αt))/(√(παt) erf λ)`. At x = 0 this is exactly the plan's expression. At x = s(t) it is smaller by exp(−λ²). With the plan's inputs and ΔT = 4 K, I solve λ = 0.220016 and get coefficients 473.263 at the driven surface and 450.899 at the front. At ΔT = 6 K the coefficients are 588.580 and 547.970. The differences are the sensible heat accumulating in the liquid. This gives an independent fixture invariant: boundary energy input minus latent-front energy equals sensible energy storage. To report heat absorbed from the contact load, extract the surface flux; to verify the Stefan condition, extract the front flux and compare with ρ w_PCM L ds/dt. Do not fit a discretized front to the surface coefficient. These are derivations from the specified one-phase fixture, not a claim about the real foam or the worker implementation **[U]**. (Plan:2036–2051, 2813, 4667, 6461, 8652–8659, 9947; the R1 rate-limit decision is in `planning/reviews/R1_cc_3_INTEGRATION.md:85–116`.)

The same wedge row should use 9/11 for GF-01's reference. Comparing to the five-digit display value 0.81818 at 1e-12 tolerance rejects the exact ratio 4.5/5.5 by about 1.82e-6. Keep the display value rounded. (Plan:2813, 4667, 6460.)

```diff
--- a/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
+++ b/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
@@ -2043,3 +2043,3 @@
 conduction-limited, not capacity-limited. With k = 0.035 W/(m·K), ρc_p = 7.5×10⁴ J/(m³·K) and the skin held 4–6 K
-above T_m, the one-phase Neumann solution gives q(t) ≈ 473–589/√t W/m²: 100 W/m² for only 22–35 s, 50 W/m² for
+above T_m, the one-phase Neumann solution gives driven-surface q(0,t) ≈ 473–589/√t W/m²: 100 W/m² for only 22–35 s, 50 W/m² for
 90–139 s, and the whole 1 cm melts in 750–1,110 s at a falling flux (GF-11; App. E.12). A fixed 50 W/m² drive capped
@@ -2773,3 +2773,3 @@
 | **Probe tack** | PROT-TACK-01 contact, dwell, withdraw · `contact_transient` | `probe_tack_max_stress`, `probe_tack_work` (axes `probe_material`, `probe_geometry`, `probe_surface_finish`, `contact_time`, `contact_pressure`, `debond_rate`, `temperature`, `relative_humidity`, `film_thickness`, `substrate`, `contamination`; §8.3); failure mode and residue as categorical outputs | **None.** fs-tribo excludes normal adhesion and adhesion-driven contact-area evolution (`fs-tribo/CONTRACT.md:2016-2020`; DR-X4-7). `fchem-tack-screen` in `fchem-rung-meso` is a screen, not a provider | MaxForcePerArea, WorkPerOriginalArea | **Every virtual run**: FCHEM-PROT-NO-ADHESION-LAW with next action `lab.sheet PROT-TACK-01`. Measured and Shadow Lab traces are accepted | M1 (record format + refusal); M2 ingest |
-| **Contact temperature / effusivity** | PROT-TOUCH-01 initial contact (T_c, q(t) over a short dwell); PROT-TOUCH-02 sustained absorption (heat absorbed over a session dwell) · `contact_transient` | `contact_temperature`, `contact_heat_flux`, `effusivity` (axes `contact_time`, `initial_temperatures`, `contact_condition`, `contact_pressure`, `compressive_strain`: a loaded cushion is evaluated at its compressed density, ρc_p and k; R1 review) | Worker fs-thermal enthalpy conduction with `PcmComposite` (DR-X2-15); SR2 composite k and effusivity bounds (Hashin–Shtrikman, Maxwell–Eucken; §16); PROT-TOUCH-02's known answer is the conduction-limited melt front GF-11 | ValueAt{t}, IntegralOver{0..t_dwell} | Homogenised foam predictions near 1 s, where heat penetration depth is comparable to cell size (C111, C112): flagged `out-of-domain`; perception claims (OPEN-GYM-04) | M1 (`J0-touch`) |
+| **Contact temperature / effusivity** | PROT-TOUCH-01 initial contact (T_c, q(t) over a short dwell); PROT-TOUCH-02 sustained absorption (heat absorbed over a session dwell) · `contact_transient` | `contact_temperature`, `contact_heat_flux`, `effusivity` (axes `contact_time`, `initial_temperatures`, `contact_condition`, `contact_pressure`, `compressive_strain`: a loaded cushion is evaluated at its compressed density, ρc_p and k; R1 review) | Worker fs-thermal enthalpy conduction with `PcmComposite` (DR-X2-15); SR2 composite k and effusivity bounds (Hashin–Shtrikman, Maxwell–Eucken; §16); PROT-TOUCH-02's known answer is the GF-11 surface and moving-front flux check | ValueAt{t}, IntegralOver{0..t_dwell} | Homogenised foam predictions near 1 s, where heat penetration depth is comparable to cell size (C111, C112): flagged `out-of-domain`; perception claims (OPEN-GYM-04) | M1 (`J0-touch`) |
 | **Compression set, ISO 815-1 family** | PROT-CS-01 · `load_unload` | `compression_set_iso815_1` (axes `method_variant`, `strain`, `dwell_duration`, `dwell_temperature`, `recovery_time`, `recovery_temperature`) | Physical part: Prony recovery (GF-03) and, from M2, a cellular-law adapter in `fchem-laws`; chemical set (network rearrangement, C086): no verifiable model | CompressionSet{convention}; basis convention **[U]** (DR-X1-11) | Permanent set from a pure Prony solid (`mechanism-incomplete`; GF-03); chemical set refused; pooling with PROT-CS-02 or PROT-CS-04 | M1 (physical, flagged) |
@@ -2812,3 +2812,3 @@
 |---|---|---|---|
-| G-GYM-01 | Known answers | GF-01 (Prony DMA: E′ = 5.5 MPa, E″ = 4.5 MPa, tan δ = 0.81818), GF-02a (PCM DSC integral 240 kJ/kg), GF-02b (contact 26.5 °C over a declared early-time window), GF-03 (CS = 0.3894 on the ISO 815-1 basis; × (h₀ − h_s)/h₀ on the original-thickness basis), GF-11 (PROT-TOUCH-02 melt front: q(t) = 473/√t W/m² at Ste = 0.10) within tolerance on C1 | month 4 (M1) |
+| G-GYM-01 | Known answers | GF-01 (Prony DMA: E′ = 5.5 MPa, E″ = 4.5 MPa, tan δ = 9/11 (0.81818 displayed)), GF-02a (PCM DSC integral 240 kJ/kg), GF-02b (contact 26.5 °C over a declared early-time window), GF-03 (CS = 0.3894 on the ISO 815-1 basis; × (h₀ − h_s)/h₀ on the original-thickness basis), GF-11 (PROT-TOUCH-02 at Ste = 0.10: q(0,t) ≈ 473.263/√t W/m² at the driven surface; q(s(t),t) ≈ 450.899/√t at the moving front, with targets evaluated from App. E.12) within tolerance on C1 | month 4 (M1) |
 | G-GYM-02 | Parity, as amended by DR-X4-8 | `hongda-pu65-deng2025-prony-reference` gives **source-bound evaluator parity only** (it is an axial Prony fit, not a raw trace, and is never ingested as a measured trace); both extraction backends agree bit for bit on independent *synthetic raw* traces (PO-GYM-05): G-DATA-11 runs both normalizers and the shared extraction in fixture mode with synthetic origin preserved, comparing extracted values and flags, and production measured ingest refuses the same synthetic payload as a physical observation; real parity is a separate receipt that waits for a licensed raw trace with a matching method | month 4 (M1) |
@@ -4666,3 +4666,3 @@
 | **G-WEDGE-01** (month 6; end of M1; was G-FC-1). Label: "tooling and PCM thermal handoff proven". | 1 | `fchem-fsim-worker` evaluates `PcmComposite` on fs-thermal's enthalpy timeline for J-A-01 after worker admission G-WK-01. Same-ISA replay is bit-identical. | KILL-WK-03 has fired: the gate record states that continuum protocols refuse `FCHEM-WK-UNAVAILABLE`, that the thermal half rests on synthetic oracles (BET-06), and that the label is reduced to "tooling proven" (R1 review) | DR-X2-03 |
-| | 2 | Known answers hold. GF-02a: 240 kJ/kg, relative error ≤ 1e-9. GF-02b: 26.5 °C, finite slab within 1% at early time. GF-01: E′ = 5.5 MPa, E″ = 4.5 MPa, tan δ = 0.81818 (≤ 1e-12). GF-03: CS = 0.3894. GF-11: melt-front flux 473/√t W/m² at Ste = 0.10 (finite slab, within its declared tolerance). | none | G-GYM-01 |
+| | 2 | Known answers hold. GF-02a: 240 kJ/kg, relative error ≤ 1e-9. GF-02b: 26.5 °C, finite slab within 1% at early time. GF-01: E′ = 5.5 MPa, E″ = 4.5 MPa, tan δ = 9/11 (≤ 1e-12 against the unrounded ratio). GF-03: CS = 0.3894. GF-11: driven-surface and moving-front fluxes at Ste = 0.10, compared to the two App. E.12 targets over the sealed finite-slab early-time window and under their declared tolerances. | none | G-GYM-01 |
 | | 3 | Unsupported assays are refused: a virtual PROT-TACK-01 and a DMA sweep through Tg both return typed refusals | none | B3 §6.4 |
@@ -6459,4 +6459,4 @@
 |---|---|---|---|---|
-| CG2-01 | GF-01…GF-07 analytic fixtures (§23, §25) | `fchem-protocol`, `fchem-arena` | Reproduced: GF-01 E′ = 5.5, E″ = 4.5, tan δ = 0.81818; GF-02b 26.5 °C; GF-03 CS = 0.3894 (τ_r = τ₁(E∞+E₁)/E∞); GF-04 Fox 272.7 → 285.7 K; GF-05 ν = 400.9 and 115.2 mol/m³ under G = νRT (DR-X4-12) | M1 |
-| CG2-02 | MVC-0 item 4 planted-truth oracles: Stefan slab (GF-11 at §38.1 inputs), contact step, generalized-Maxwell harmonic + WLF, `PcmComposite` enthalpy and entropy closure | Journeys harness in `fchem-gym` + `data/journeys/`; worker | Closed forms within 1e-9 relative; discretised forms within the CG1 order gate | M1 |
+| CG2-01 | GF-01…GF-07 analytic fixtures (§23, §25) | `fchem-protocol`, `fchem-arena` | Reproduced: GF-01 E′ = 5.5, E″ = 4.5, tan δ = 9/11 (0.81818 displayed); GF-02b 26.5 °C; GF-03 CS = 0.3894 (τ_r = τ₁(E∞+E₁)/E∞); GF-04 Fox 272.7 → 285.7 K; GF-05 ν = 400.9 and 115.2 mol/m³ under G = νRT (DR-X4-12) | M1 |
+| CG2-02 | MVC-0 item 4 planted-truth oracles: Stefan slab (GF-11 at §38.1 inputs, separate surface and front targets plus energy balance; a swapped extraction point fails), contact step, generalized-Maxwell harmonic + WLF, `PcmComposite` enthalpy and entropy closure | Journeys harness in `fchem-gym` + `data/journeys/`; worker | Closed forms within 1e-9 relative; discretised forms within the CG1 order gate | M1 |
 | CG2-03 | Ewald vs direct sum | `fchem-rung-md` | Small neutral cells: \|E_Ewald − E_direct\|/\|E\| ≤ 1e-8; rock-salt Madelung constant to 1e-6 [U reference]; invariant to the splitting α within 1e-8. **The oracle must not use fsci-fft when PME does** (PD-25†: an fsci-fft-backed oracle is refused) | M3 |
@@ -8654,6 +8654,9 @@
 cm at 50 kg·m⁻³, 30 wt %, 200 kJ·kg⁻¹ holds 30 kJ·m⁻² (C077). *Rate limit (Neumann, one phase):* s(t) = 2λ√(αt),
-λe^{λ²}erf λ = Ste/√π, Ste = c_pΔT/(w_PCM L), q(t) = kΔT/(√(παt)·erf λ); at k = 0.035, ρc_p = 7.5×10⁴ J·m⁻³·K⁻¹,
-ΔT = 4–6 K above T_m: λ = 0.220–0.267, q ≈ 473–589/√t W·m⁻² (50 W·m⁻² for 90–139 s, 100 W·m⁻² for 22–35 s), full
-1 cm in 1,107–749 s (GF-11). *Fixed-flux cap:* a skin side held at most ΔT above T_m sustains q only while s ≤ kΔT/q,
-50 W·m⁻² for 176–271 s. This supersedes DR-X3-15's 300–600 s at 50–100 W·m⁻² (R1 review). *Validity
+λe^{λ²}erf λ = Ste/√π, Ste = c_pΔT/(w_PCM L), q(x,t) = kΔT·exp(−x²/(4αt))/(√(παt)·erf λ). At k = 0.035,
+ρc_p = 7.5×10⁴ J·m⁻³·K⁻¹ and ΔT = 4–6 K above T_m, λ = 0.220–0.267. The contact surface has
+q(0,t) ≈ 473–589/√t W·m⁻² (50 W·m⁻² for 90–139 s, 100 W·m⁻² for 22–35 s). The moving front has
+q(s(t),t) = exp(−λ²)q(0,t) ≈ 451–548/√t W·m⁻² = ρ·w_PCM·L·ds/dt. Integrate the surface and front fluxes
+separately: their energy difference is sensible energy stored in the melted layer. The full 1 cm melts in
+1,107–749 s (GF-11). *Fixed-flux cap:* a skin side held at most ΔT above T_m sustains q only while s ≤ kΔT/q,
+50 W·m⁻² for 176–271 s in the stated approximation. This supersedes DR-X3-15's capacity-only estimate (R1 review). *Validity
 (`PcmComposite`):* local thermal equilibrium, fixed masses, additive enthalpy, one melting constituent.
@@ -9946,3 +9949,3 @@
 | GF-10 | Equal-gap tests: margins alone cannot rank; VOI needs calibration | §27.4 |
-| GF-11 | Neumann one-phase PCM melt front: 473–589/√t W/m² at §38.1 inputs | §16.3 (also §23.5, §38.1, §48.5, App. E.12) |
+| GF-11 | Neumann one-phase PCM: 473–589/√t W/m² at the driven surface and 451–548/√t at the front, at §38.1 inputs | §16.3 (also §23.5, §38.1, §48.5, App. E.12) |
 
```

### R2-cod_1-07 — Specify candidate receipts that survive publication without self-reference

R1 closes the old loophole where unchanged test names looked current after implementation changes (`planning/reviews/R1_cod_1_INTEGRATION.md:328–353`). Its new rules allow a verified dependency digest, while INV-WEDGE-04 still requires exact HEAD and the registry expects resolvable in-tree evidence. A receipt generated from commit A cannot both name A and appear in A if the receipt itself changes the commit. A second commit B that publishes A's receipt must either rerun exact-HEAD evidence out of tree or prove identical execution inputs. A digest that includes generated receipt and result fields repeats the same circularity; a digest that omits executable configuration or an input pack admits stale evidence. Define the normalization and the trust path, and make BD-059 exercise the publication round trip. (Plan:4593, 6715–6718, 6777–6783, 6863–6866, 7401–7403, 7930, 8057.)

```diff
--- a/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
+++ b/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
@@ -4592,3 +4592,3 @@
 | INV-WEDGE-03 | **Outcome ratchet.** Once a stage has returned `Evaluated` at a passed gate, its refusals leave the allowed set for later phases. An outcome outside the allowed set turns the journey red. A regression cannot hide behind an honest-looking refusal. | harness; `journey.toml` diff review |
-| INV-WEDGE-04 | A receipt is fresh only at the current HEAD with a matching `spec_hash`. Gate exits cite fresh receipts only. | xtask `check-maturity` |
+| INV-WEDGE-04 | An exit cites fresh receipts with a matching `spec_hash`. Freshness means an exact candidate-revision receipt or a receipt with a complete matching execution-input digest under §49.3. | xtask `check-maturity` |
 | INV-WEDGE-05 | A journey's verdict inherits the weakest permission of its stage inputs (NL-07). No journey output cites a gate result as evidence for a formulation claim (RISK-06). | `fchem-claim`; KILL-WEDGE-14 |
@@ -6717,3 +6717,3 @@
 | `determinism` | `cross-isa`, `same-isa`, `one-host`, `statistical`, `fast-mode` | kitchen; B6 | Weakest owner's ceiling |
-| `evidence` | `[{ kind, ref }]`, kinds `test`, `fixture`, `receipt`, `vvreg` | instrument | Resolvable in-tree |
+| `evidence` | `[{ kind, ref }]`, kinds `test`, `fixture`, `receipt`, `vvreg` | instrument | Fixtures and source refs resolve in-tree; execution receipts resolve by digest from the delivery ledger or CI artefact store (§49.3) |
 | `budget_row` | `{ ram_gib, cores, wall_s, receipt }` or `null` | D25 + RULE 1.1 | ≤ 16 GiB, ≤ 8 cores, ≤ 3600 s; a measured receipt, never a p90 estimate (DR-X4-11) |
@@ -6777,3 +6777,3 @@
 1. **D21.** Rows and gate ids are never deleted relative to HEAD; a superseded row carries `superseded_by`.
-2. **Verification-Tooling Honesty.** `green` requires `implemented` plus resolvable in-tree evidence for every id in
+2. **Verification-Tooling Honesty.** `green` requires `implemented` plus resolvable evidence for every id in
    `gate_battery`, and a `gate_evidence` entry with planted and honest refs for each. The checker derives `green` only
@@ -6783,2 +6783,9 @@
    unchanged test names is the stale-evidence negative control (PD-52; R1 review).
+   A CI producer may publish an exact-revision receipt in the delivery ledger or content-addressed artefact store
+   outside the source commit it measures. For in-tree receipt publication and reuse, the checker recomputes a
+   versioned digest of the transitive execution inputs: sources, pins, toolchain, manifests, flags and policy,
+   obligation and scope definitions, tolerances, fixtures and corpus selections. An execution path with an undeclared
+   input is ineligible for digest reuse. The projection excludes generated status and receipt fields whose contents
+   the gate does not consume. Publishing a receipt alone preserves the input digest; changing a read dependency,
+   gate definition, input pack or fixture invalidates it. Any required environment constraints still match.
 3. **D25 + RULE 1.1.** `live_default: "yes"` requires `green` and a `budget_row` within ≤ 16 GiB, ≤ 8 cores and
@@ -6863,5 +6870,5 @@
 - Gate records are `fchem-ledger` entries from M1 and registry `gate_evidence` before; phases follow ADR-017.
-- **DESIGN.** A record counts for a claim only when it binds the candidate revision under review, or a dependency
-  digest that covers every input the gate reads, and resolves to a passing execution receipt. A record from another
-  revision, a superseded dependency or a missing artefact is stale and leaves the gate `PENDING` (§49.3; R1 review).
+- **DESIGN.** Apply §49.3's freshness rule to gate and wedge records. Require a passing receipt with matching
+  scope and input identities. Missing artefacts, superseded dependencies and mismatched candidate or verified
+  execution-input identities leave the gate `PENDING`.
 - † marks an ID assigned in this plan for a local gate that R1 §3.3 does not map.
@@ -7929,3 +7936,3 @@
 | BD-058 | Gauntlet drivers and the liveness harness | WP-28 | BD-057 | Planted-fixture registry; every gate runs a planted arm (must fail) and an honest arm (must pass); a gate whose planted arm passes turns red (CGR-06; PD-57); G-VV-CG1-02: the asymptotic-range rule rejects the PD-04 T-ladder global fit (1.81) and qualifies the local orders 2.00, 2.00 |
-| BD-059 | `fchem-claims.json` and `xtask check-chem-claims` | WP-28 | BD-058, BD-023 | §49.1 row schema; M0 seed rows; `green` derived only from candidate-bound `gate_evidence` receipts (dependency, policy, obligation, fixture and scope digests; §49.3 rule 2); CGR-01 fails PD-52 (the stale-evidence negative control: a changed implementation under unchanged test names) and PD-53; a row whose class the map marks unsupported, has no map row, or carries a mismatched evidence regime is refused (rule 6); CGR-02 manifest parity |
+| BD-059 | `fchem-claims.json` and `xtask check-chem-claims` | WP-28 | BD-058, BD-023 | §49.1 row schema; M0 seed rows; `green` derived only from candidate-bound `gate_evidence` receipts (dependency, policy, obligation, fixture and scope digests; §49.3 rule 2); CGR-01 fails PD-52 (the stale-evidence negative control: a changed implementation under unchanged test names) and PD-53; a row whose class the map marks unsupported, has no map row, or carries a mismatched evidence regime is refused (rule 6); CGR-02 manifest parity; the publish-and-recheck fixture accepts a receipt-only commit with an identical execution-input digest, refuses when a read fixture changes, and keeps an exact-revision artefact resolvable without a source-commit mutation |
 | BD-060 | Tolerance ratchet, non-deletion, closure evidence | WP-28 | BD-059 | CGR-05 fails PD-56; CGR-07 fails PD-58; CGR-08 fails PD-59 |
```

### R2-cod_1-08 — Give each repair attempt a fresh protected holdout

KILL-WEDGE-02 says to measure on the sealed MVC-0 scaffold holdouts after one repair pass. BD-133 implements one measuring task with no distinguished first look, repair basis, second sealed partition or outcome-visibility rule. KILL-GYM-03 likewise allows repair after a failed powered test; §25.7 bans retrospective rescoring, so which evidence remains eligible is underspecified. If a team sees a fail or scores on holdout A and tunes a repair from that information, replay on A measures the repaired candidate selected using A. Even identical candidates tried on two independent null holdouts at 0.05 with success on either would have family error 1−0.95² = 0.0975. The repair can retain its one chance using discovery data and a disjoint, presealed reserve, with a preallocated confirmatory budget where applicable. If a second eligible split cannot be funded, the first scored decision stands. The absolute correctness thresholds and the separate value kill should each get its own disposition. (Plan:3037–3045, 3058–3069, 4672, 7047, 7056, 8035, 8048.)

```diff
--- a/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
+++ b/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
@@ -3045,2 +3045,8 @@
 non-monotone in n (C130). Twenty pairs is a pilot floor, not a powered design (X4 §2 E).
+For a gate with a repair allowance, seal the attempt policy with the first analysis. Once a protected holdout yields
+a decision or diagnostic to the repair team, it is retired for that successor's confirmatory decision. A repair uses
+discovery data and gets one look on a separate presealed holdout, disjoint at the required family/source and dependence-block
+levels. Allocate statistical error across all attempts that can qualify the same claim and size each at its own level.
+If the reserve is unavailable, the first scored disposition stands; if no eligible look ran, apply the dated no-measurement
+rule. A deterministic benchmark replay can diagnose the repair without conferring a new blind score.
 
@@ -7046,3 +7052,3 @@
 | KILL-WEDGE-01 | KILL-B5-01 | Consuming FrankenSim causes > 20% engineering-hour drag, incremental builds > 90 s, or asupersync/nightly conflicts unresolved for > 10 working days | Hours and build logs | Week 2, then monthly | Amended (DR-X2-01, ADR-012): KILL-SUB-01's lift of fs-qty; L3 stays in the worker; never in-process consumption of Cx-bearing crates |
-| KILL-WEDGE-02 | KILL-B5-02 | On MVC-0 sealed scaffold holdouts, a property family fails to beat NULL-0 by ≥ 20% MAE, or Spearman ρ < 0.70, after one repair pass | Sealed holdout | Month 6 | Kill the bottom-up prediction claim **for that family**; keep curated data, continuum physics and the test planner; tombstone in the ledger. Proxy families only (DR-X2-03) |
+| KILL-WEDGE-02 | KILL-B5-02 | On MVC-0 sealed scaffold holdouts, a property family fails to beat NULL-0 by ≥ 20% MAE, or Spearman ρ < 0.70, at the terminal eligible look under §25.7's maximum one-repair policy | Sealed holdout | Month 6 | Kill the bottom-up prediction claim **for that family**; keep curated data, continuum physics and the test planner; tombstone in the ledger. Proxy families only (DR-X2-03) |
 | KILL-WEDGE-03 | KILL-B5-03 | **Retired** (DR-X2-05): the 0.2 ns/day arm cannot fire on a correct implementation | — | — | `superseded_by` G-VV-CG2-05 (density as a correctness gate) and G-RUNG-07 |
@@ -7055,3 +7061,3 @@
 | KILL-GYM-02 | KILL-VOI | G-GYM-08 fails | G-GYM-08 | Months 9–12 | Fixed purchase ladders, pre-declared per requirement in the task file |
-| KILL-GYM-03 | KILL-CONTRAST | G-CLM-01 fails after one repair cycle | G-CLM-01 | Month 18 | Contrasts are advisory ordinal and cannot discard candidates |
+| KILL-GYM-03 | KILL-CONTRAST | G-CLM-01 fails at the terminal eligible look under §25.7's maximum one-repair policy | G-CLM-01 | Month 18 | Contrasts are advisory ordinal and cannot discard candidates |
 | KILL-GYM-04 | KILL-PROTOCOL-REALISM | BET-20 (B3 BET-G1, as amended in §23.1) falsified: no flagship observable gains agreement with independent raw traces at stated tolerance and cost (a changed verdict alone does not count; X4 §2 C), and no rate refusal fires on real traffic | Protocol battery | Month 6 | Ideal instrument only; protocol identity and extraction rules stay |
@@ -8034,3 +8040,3 @@
 | BD-124 | Month-4 tripwire | WP-34 | BD-121, BD-122, BD-073 | G-DATA-18 record: admitted PCM benchmarks and matched formulation evidence counted; KILL-DATA-03, KILL-WEDGE-09 and RISK-06 status recorded |
-| BD-125 | MVC-0 curation and seal | WP-34 | BD-124, BD-056, BD-039 | §34.3 items 1–5 two-key curated; splits frozen and lineage-audited; seal recorded before any model sees the holdout (G-DATA-09); G-VV-CG2-02 synthetic oracles pass |
+| BD-125 | MVC-0 curation and seal | WP-34 | BD-124, BD-056, BD-039 | §34.3 items 1–5 two-key curated; splits, any independent repair reserve, and the attempt order frozen and lineage-audited; seal recorded before any model sees the holdout (G-DATA-09); G-VV-CG2-02 synthetic oracles pass |
 | BD-126 | Durability-card axes and σ_R lint | WP-08 | BD-053 | G-ID-03 refuses a card missing `recovery_time`; G-DATA-13 refuses a card missing its mandatory endpoint axes; G-ID-04 refuses ER-V without a σ_R source |
@@ -8047,3 +8053,3 @@
 | BD-132 | J-B-03 coating DMA stage | WP-33 | BD-089, BD-096 | PROT-DMA-01 near 1 Hz at skin temperature from a measured master curve; E-to-G without ν refuses `FCHEM-ID-MISSING-AXIS`; out-of-band and through-Tg refusals on the receipt |
-| BD-133 | Wedge-1A Tg coupon | WP-31 | BD-114, BD-125, BD-096 | On the sealed MVC-0 scaffold holdout: Tg Spearman ρ ≥ 0.80, MAE ≤ 35 K global and ≤ 25 K in-family; PCM T_m/ΔH_f ranking ρ ≥ 0.85 (TARGETs), recorded as correctness gates, never value evidence; and, per property family, MAE against NULL-0 and Spearman ρ after at most one recorded repair pass, giving KILL-WEDGE-02 PASS or `MEASURED-MISS` for that family |
+| BD-133 | Wedge-1A Tg coupon | WP-31 | BD-114, BD-125, BD-096 | On the sealed MVC-0 scaffold holdout: Tg Spearman ρ ≥ 0.80, MAE ≤ 35 K global and ≤ 25 K in-family; PCM T_m/ΔH_f ranking ρ ≥ 0.85 (TARGETs), recorded as correctness gates, never value evidence; and, per property family, MAE against NULL-0 and Spearman ρ under §25.7's sealed attempt policy. Record separate correctness and value dispositions and the partition and dependence-block IDs at every eligible look; no eligible look at the deadline records `UNMEASURED-KILLED` |
 | BD-134 | G-RUNG-14: QSPR vs GC vs R∅ (BET-07) | WP-11 | BD-114, BD-125, BD-117 | Scaffold-grouped blind split (DR-X3-03/04); sealed result; KILL-RUNG-03 recorded (drop QSPR, or cap GC at Rank) |
```

## Checked and sound

- **Fixed-n promotion and durability arithmetic.** Recomputed with direct binomial tails. At p₀ = 0.8 and p₁ = 0.95, 28/30 at αᵣ = 0.05 has power 0.812179. At αᵣ = 0.025, 29/30 has power 0.553542 and 38/41 has power 0.852595. At n = 47 the minimum is 44 with power 0.792644. G-CLM-05 correctly recomputes the cutoff rather than transporting a count. At q_max = α = 0.05, the first allowed n for 0/1/2/3 failures is 59/93/124/153 with §9.6's floor. The original bounds and their registered denominator survive. (Plan:1250–1269, 1381–1418.)
- **Virtual confirmation and formula scope.** For a conditionally level-αᵢ test on each request, αᵢ = α/[i(i+1)] telescopes to total α, even with adaptive selection from past receipts. The conditional sampling-law requirement, separate positive control, draw retirement and regression-only simulation keep the claims of the gate appropriately scoped. A deterministic grid can only support its own sensitivity receipt; a statistical formula needs simultaneous coverage, including its selected witnesses. Ten independent 95% intervals have joint probability 0.598737. (Plan:2964–2977, 3207–3235, 8106.)
- **Authority and scale boundaries.** I checked the claim digest's explicit exclusions of derived fields, scope checked on every use and refusal after revocation. The intended design distinguishes the model root enclosure from physical uncertainty, and refuses authority based on a raw colour or a model bracket. NULL-R can define the undecidable cohort and gets a policy-cost comparison only with registered costs. The separate K2 probe, deadline and four recorded outcomes give the all-atom decision a path without substituting W7 for it. Probe performance and implementation **[U]**. (Plan:948–963, 1642–1647, 1964–1979, 2217–2228, 2999–3014, 7532–7534, 8118–8125.)
- **Base delivery graph.** Parsed 191 bead rows and 435 dependency edges. Every dependency resolved to an earlier row. The two sources were BD-001 and BD-013 and the only sink was BD-180. Maximum lengths in bead nodes to BD-016/075/142/180 are 7/26/38/45. The D-003 branch's seven direct slipped blockers match the table. This confirms the base DAG and §56.5's closure enumeration. On the evidence side those seven releases still need the surviving producers from revision 01. Week-1 and phase durations require estimates and measurements **[U]**. (Plan:7805–7829, 8068–8083.)

### Reproduction

Run from the workspace. These checks read the plan and write to stdout.

```sh
p=COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
cmp "$p" planning/reviews/snapshots/PLAN_R1.md
shasum -a 256 "$p" planning/reviews/snapshots/PLAN_R1.md
rg -n '^#' "$p"
diff -u planning/reviews/snapshots/PLAN_R0.md planning/reviews/snapshots/PLAN_R1.md
rg -n '^(\| BD-(016|017|078|079|081|082|130|136|142|143|155|157|173|176|177|178|180|191) \|)' "$p"
python3 - <<'PY'
from math import comb, erf, exp, pi, sqrt
from pathlib import Path
import re

p = Path("COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md")
rows = {m[1]: re.findall(r"BD-(\d+)", line.split("|")[4])
        for line in p.read_text().splitlines()
        if (m := re.match(r"^\| BD-(\d+) \|", line))}
depth = {}
for k, deps in rows.items():
    depth[k] = 1 + max((depth[d] for d in deps), default=0)
print(len(rows), sum(map(len, rows.values())), [depth[x] for x in ("016", "075", "142", "180")])
frozen = {"144", "145", "146", "147", "148", "153"}
for k, deps in rows.items():
    if frozen.intersection(deps):
        frozen.add(k)
print("D-003 direct blockers", sorted(frozen.intersection(rows["180"])))
for n, alpha in [(10, .05), (30, .05), (30, .025), (41, .025), (47, .025)]:
    def tail(p, k):
        return sum(comb(n, j) * p**j * (1-p)**(n-j) for j in range(k, n+1))
    k = next(k for k in range(n + 2) if tail(.8, k) <= alpha)
    print("ER-V", n, alpha, k if k <= n else "no passing count", tail(.95, k))
for f in range(4):
    n = next(n for n in range(59, 201)
             if sum(comb(n, j) * .05**j * .95**(n-j) for j in range(f+1)) <= .05)
    print("DUR4", f, n)
for delta in (4, 6):
    lo, hi = 0., 1.
    for _ in range(60):
        mid = (lo + hi) / 2
        if mid * exp(mid*mid) * erf(mid) < (delta/40) / sqrt(pi):
            lo = mid
        else:
            hi = mid
    surface = .035 * delta / (sqrt(pi*.035/75000) * erf(mid))
    print("Stefan", delta, mid, surface, surface * exp(-mid*mid))
PY
```
