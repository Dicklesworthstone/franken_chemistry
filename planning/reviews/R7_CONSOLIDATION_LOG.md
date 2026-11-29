# R7 Consolidation Log (`C-R7`)

- **Role:** `C-R7` (Gemini), consolidation pass for round R7 under `planning/brenner/intake/MO-CONSOL-R7.md`.
- **Date:** 2026-11-28
- **Baseline:** `planning/reviews/snapshots/PLAN_R6X.md` (commit `daa9f03`, v0.8, 16,904 lines, 258 beads, 673 edges).
- **Post-integration input:** commit `9f6da02` / `HEAD` `afb6ba4` (17,109 lines, 258 beads, 674 edges; 1,892-line diff across `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` and `planning/tools/check_beads_dag.py`).
- **Post-consolidation output:** `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` v0.9, **17,114 lines**, SHA-256 prefix `a4e34e2723c60bc1`, 258 beads, 674 edges, 116 code fences (`balanced=True`); `planning/tools/check_beads_dag.py` updated with 2 additional in-memory R7 negative controls (`V-R7-08`).
- **Scratch scripts (persisted, none deleted):** `/var/folders/vt/n2xyn_s51b97_j3yh2qbqcnc0000gn/T/c-r7/` (`r7_diff.patch`, `verify_decidability.py`, `audit_plan.py`, `inspect_details.py`, `recount_and_sweep.py`, `recount_exact.py`, `final_checks_pre_edit.py`, `verify_vw_and_meta.py`, `verify_vr7.py`, `run_mutants_vr7.py`, `mutants/`).
- **New IDs minted by C-R7:** 0. **Files deleted:** 0. **Commits created:** 0.

---

## 1. Hunk Review & Independent Audit of F-STAT's Dispositions (Task 1)

All 1,892 lines of `git diff daa9f03 9f6da02 -- COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md planning/tools/` were inspected hunk by hunk against the five fix logs (`R7_FIX_F-SCI-A_LOG.md`, `R7_FIX_F-SCI-B_LOG.md`, `R7_FIX_F-STAT_LOG.md`, `R7_FIX_F-GEM_LOG.md`, `R7_FIX_F-GOV_LOG.md`), the five R7 reviews (`R7_agy_1.md`, `R7_agy_2.md`, `R7_cc_7.md`, `R7_cc_8.md`, `R7_cc_9.md`), and the ten "important architecture to preserve" items from R6X.

### 1.1 Summary Across All Five Integrators

| Integrator | Family | Findings | Applied | Corrected | Partial | Merged | New IDs | Hunk review verdict |
|---|---|---:|---:|---:|---:|---:|---|---|
| F-SCI-A | Claude | 7 (3H, 2M, 2L) | 2 | 5 | 0 | 0 | `PD-505` | Sound; smallest sufficient fixes; exact SI `R` (`8.31446261815324`), α_T·T·V·dp/dt, GF-70 closed-form rule, CG0-05/CG0-06 splits all match logs and preserve R6X architecture. |
| F-SCI-B | Claude | 11 (2H, 5M, 4L) | 3 | 6 | 0 | 2 | none | Sound in plan text; one factual correction to F-SCI-B's log note on `BD-304`/`BD-353` ancestry (see below) and two cross-integrator completions applied by C-R7 (`G-RUNG-51†` phase cell; M4 kill-list parity). |
| F-STAT | Claude | 16 (0H, 11M, 5L) | 7 | 7 | 0 | 2 | `PD-481..484`, `PD-497` | **Independently audited (Gemini):** concur with all 16 dispositions (§1.2 below). |
| F-GEM | Gemini | 10 (4H, 4M, 2L) | 2 | 7 | 0 | 1 | `PD-480`, `PD-485`, `PD-486`, `PD-495` | Sound; C-R7 added two boundary clauses to §9.7 absorbing `PersistentFailure{dwell}` (`0` if no window spans `dwell`; `[p_K, 1]` if `t_h − dwell > t_K`) and corrected the `import_beads.py --help` exit-code record (`exit=1`, not `0`). |
| F-GOV | Claude | 11 (3H, 6M, 2L) | 3 | 6 | 2 | 0 | none | Sound; both partial rejections (`R7-agy_2-06 (a)(ii)` keeping contradictory clauses as `FCHEM-GYM-EVALUATOR-UNQUALIFIED`, not `InfeasibilityCertified`; `R7-agy_2-10` keeping App. K `OPEN-VV-10` aligned with §53.1) preserve epistemic discipline. |
| **Total** | | **55 (12H, 28M, 15L)** | **17** | **31** | **2** | **5** | **10 PDs** | **No epistemic rule loosened; all 10 R6X architectural invariants preserved.** |

**Factual note on `R7_FIX_F-SCI-B_LOG.md` (`R7-agy_1-01` / `BD-304`):** F-SCI-B's log stated that `BD-353` is not an ancestor of `BD-304`. Walking §56 directly (`audit_plan.py`) shows `BD-304` depends on `BD-190`, which depends on `BD-353` (`BD-304 → BD-190 → BD-353`). The edited plan text in `BD-304` itself is still completely correct: M2 `BD-304` uses the 0-D volume-balance thinning admission (`INV-RUNG-491`) and explicitly defers the through-thickness profile on a declared kinematic form to §56.6's M3 row. No plan edit is needed for `BD-304`.

### 1.2 Independent Gemini Audit of F-STAT's 16 Dispositions (Compensation Rule)

Because F-STAT (Claude) integrated Claude-authored findings (`R7-cc_7-02…-12`, `R7-cc_9-02…-05`, `-11`) during Codex's rate limit, C-R7 independently audited every F-STAT disposition against `R7_cc_7.md`, `R7_cc_9.md`, and the plan diff:

| Finding | Sev. | F-STAT disposition | Independent C-R7 (Gemini) audit verdict & rationale |
|---|---|---|---|
| `R7-cc_7-02` | M | Applied with correction | **Concur.** Struct `IdentifiedResult { form, status, claim_kind, support, uncertainty, enclosure_receipt: Option<ContentHash> }` in `fchem-claim` (L1, from M1, `BD-128`) solves two genuine bugs in `cc_7`'s draft: (a) `ObservabilityReport.identified: Vec<IdentifiedResult>` carries `status`/`claim_kind` directly without a parallel wrapper, and (b) `ContentHash` avoids an illegal L1 dependency from `fchem-claim` on `fchem-formulation::EnclosureReceipt`. Using `f64` weights in `CompatibleExplanationDistribution` avoids an ungrounded rational type while keeping `IdentifiedResult` an analysis output, never a `ClaimForm` or grant. Verified single owning definition at §26.6 and `BD-128` upstream of `BD-400`, `BD-503`, `BD-506`. |
| `R7-cc_7-03` | M | Applied | **Concur.** Restores M1 `StateEffect` schema in §24.3 and `BD-086` while keeping M3–M4 multi-step material-flow planning cleanly separated in §56.6. |
| `R7-cc_7-04` | M | Applied with correction; merged with `R7-cc_9-04` | **Concur.** Registering the data-match tolerance as `relative ΔE′ ≤ 1e-5` and `|ΔE″| ≤ 1e-3 MPa` (rather than `cc_7`'s `1e-6`, which excludes Model B's `3.290e-7 / 5.000e-4 MPa`? No: Model B passes both, and C-R7 verified in Python that the multi-mode LP minimum at `t = 10 s` is `1.49907 MPa` under `1e-5, 1e-3` vs `1.49909 MPa` under `1e-6, 1e-3` — both > `1.25 MPa` with a dual-verified outer lower bound > `1.4990`, and at `4,000 s` `1.14639` vs `1.14861 MPa` < `1.25 MPa`). Requiring `SetEnclosure::Sound` with `PD-482` (`SetEnclosure::Sampled`) closes the decision-invariance loophole cleanly. |
| `R7-cc_7-05` | M | Applied; `R7-cc_9-02` merged | **Concur.** Deterministic 1,000-point `N(0,1)` quantile-grid honest control (`y_i = Φ⁻¹((i−0.5)/1000)`) gives exact `500/800/950` overall and `250/400/475` in both odd/even subgroups with all 6 Clopper–Pearson CIs inside `nominal ± 0.05` (independently recomputed); preserves invalidation-to-`Unassessed` and negative controls (`PD-481`). |
| `R7-cc_7-06` | M | Applied with correction | **Concur.** Splitting `ProtocolDeviation` handling across `ContrastAnalysis`, `AllocationPlan`, `G-GYM-80 (e)`, `BD-501`, §35.1, and `FCHEM-GYM-DEVIATION-STRATEGY` (`PD-484`) cleanly prevents post-hoc reassignment/strategy shopping without conflating protocol deviations with measurement-model errors. |
| `R7-cc_7-07` | M | Applied | **Concur.** Fixes §23.3 and §39.7 driver-kernel cells for measured-only protocols (`PROT-DSC-04`, `-AGE-06`, `-AGE-07`, zero `ExecutionBinding`s per ED-08). |
| `R7-cc_7-08` | M | Applied with correction | **Concur.** Adds `Obtain`/`Retain` separation in §33.7 and `G-DATA-93 (h)` (`BD-550`) and aligns `OPEN-DATA-01` in §33.6 and §53.1 without weakening deny-all rights gating. |
| `R7-cc_7-09` | L | Applied | **Concur.** Adds `PD-483` to `INV-SUB-12` (§45.1), `BD-604`, and App. K. |
| `R7-cc_7-10` | L | Applied | **Concur.** Renames `INV-WEDGE-03` coverage to "evaluation coverage" across `INV-WEDGE-03`, §10.3, and §29.7 item 2, eliminating ambiguity with statistical coverage. |
| `R7-cc_7-11` | L | Applied with correction | **Concur.** Adds 20 missing R6X glossary rows to App. A, each checked against its owning type; `CrossingForecast` wording stays consistent with F-GEM's §9.7 fix. |
| `R7-cc_7-12` | L | Applied with correction | **Concur.** Corrects `ExperimentActionKind` comment in §27.4 to "not a material latent" (accurate alongside instrument calibration latents). |
| `R7-cc_9-02` | M | Merged into `R7-cc_7-05` | **Concur.** Fully covered by `PD-481` without minting a duplicate `PD-496`. |
| `R7-cc_9-03` | M | Applied with correction | **Concur.** Independently verified exact binomial calculations: single cohort `k ≥ 28` has Type I `0.034152` and power `0.995400`, 5-cohort FWER `0.159486`; alpha-spending `α_r = α·2⁻ʳ` yields `k ≥ 29, 31, 32, 33, 33` with power `0.9916, 0.9752, 0.9602, 0.9385, 0.9385` (noting power drops below `0.95` at `r ≥ 4` is the right correction), and `PD-497` tests α-recycling cleanly. |
| `R7-cc_9-04` | M | Merged into `R7-cc_7-04` | **Concur.** Relative-`E″` warning (`2.525e-3` / `4.545e-3`) and `1e-5, 1e-3` tolerance both landed in §26.6 and `G-GYM-511`. |
| `R7-cc_9-05` | M | Applied | **Concur.** Independently verified `G-DATA-12 (a)` off-grid Prony NNLS: `E_∞ = 1.0` gives `1.5477% / 0.0261008`, fitted `E_∞ = 0.97712` (`0.98325@1.0`, `1.04619@1.77828`) invariant across `k = 0..16, 20, 24`, `E_∞ = 0` fails at `15.7630%`, single-node fails at `10.5914%`. |
| `R7-cc_9-11` | L | Applied | **Concur.** All 12 §50.1 phase cells (`G-DATA-05, -07, -09…-16`, `G-ID-05, -06`) verified directly against their closing beads in §56 (`audit_plan.py`). |

**Audit of the three items F-STAT flagged for Gemini scrutiny:**
1. **`1e-5` vs `1e-6` relative `ΔE′` tolerance (`R7-cc_7-04`/`-09-04`):** Sound; LP minima differ by `0.00002 MPa` at `t = 10 s` (`1.49907` vs `1.49909 MPa`) and `0.00222 MPa` at `4,000 s` (`1.14639` vs `1.14861 MPa`), preserving the exact `1.25 MPa` separation while accommodating realistic DMA precision.
2. **Struct form of `IdentifiedResult` (`R7-cc_7-02`):** Strictly better than a bare enum + wrapper; keeps `fchem-claim` L1-clean via `ContentHash`.
3. **Registering the coverage OC envelope at run time rather than hard-coding one (`R7-cc_7-05`):** Matches §48.2's OC-envelope contract (`n = 200, k ≥ 182` gives honest false-fail `0.00582` and power `0.99175` at `p = 0.85`).

---

## 2. Decidability Recomputations (Task 2)

Every added or changed quantitative/statistical/structural decidability statement across all five integrators was independently recomputed in `python3` under `/var/folders/vt/n2xyn_s51b97_j3yh2qbqcnc0000gn/T/c-r7/` (`verify_decidability.py`, `recount_exact.py`, `final_checks_pre_edit.py`, `verify_vw_and_meta.py`) and cross-checked verbatim against the decision rules stated in the plan.

| Integrator | Test / Fixture | Independent C-R7 recomputation | Plan decision rule check |
|---|---|---|---|
| F-SCI-A | `R_SI`, `GF-50`, `GF-70` (`G-RUNG-53`, `PD-411`) | `R = 8.31446261815324`: constrained `J = 3.027930171992`; `G0 = 0.246108093`, `G12 = G31 = 0.081279316`, `G13 = 0.745198122`, `rotG13 = 0.579218420`, `Π = 0.663918806`, pure shear `0.413238719` (analytic = FD to 9 digits). Old 5-dec error `8.41e-6`, new printed ≤ `7.26e-7`, `R = 8.314` misses by `5.56e-5`, `PD-411` misses by `0.8909`. | Exact match (§12.2, §16.7, App. E.0, E.21). |
| F-SCI-A | `GF-77 (a)–(f)` (`G-RUNG-41`) | (a) `227.357485 K` (flipped sign `395.852373 K`); (d,e) SI `385.9088, 480.2724, 420.2724, 351.5453 K` (`R=8.314` off by `4.8e-3–6.6e-3 K`, fails `1e-3 K`); (f) compressed liquid `300.910470 K` vs ideal `V·dp/dt` `305.050505 K` (`α_T=0` gives `300 K`). | Exact match (§20A.2, §20A.6, §50.2 `G-RUNG-41†`). |
| F-SCI-A | `CG0-05 (ii)` (`PD-505`) | Per-reaction `[0,0,0]`, old summed `0`, Wegscheider `−0.405465`, Hess `+0.405465`; `p°/RT = 40.339546 mol/m³`. | Exact match (§48.3 `CG0-05`, App. K `PD-505`). |
| F-SCI-A | `CG0-06 (c)` (`+1e12 J` shift) | `ξ_eq,V = 17.972129`, `ΔA_V = −4.289935 J`, `ΔG_V = +218.470748 J`; `ξ_eq,p = 22.360680`, `ΔG_p = −5.186675 J`, `ΔA_p = +271.969147 J` (printed 5-dec `ξ` moves `ΔA_p` by `0.016054 J`); `tol_V = 1.6928e-7`, `tol_p = 1.8066e-7`; `ulp(1e12) = 1.2207e-4 J`. | Exact match (§48.3 `CG0-06`). |
| F-SCI-B | `GF-73` (`G-RUNG-66`) | Unbiased MFPT `36.483535` (`x₀=−1`), `36.528368` (`−2.5`), `36.315365` (`−0.7`); biased raw `10.560068` (`3.454858×`); hyperdynamics clock `37.088286` (boost `3.512126`, `+1.6576%`); basin ratios: `[-2.5,0]` `3.493285 → 36.8893 (+1.112%)`, `[-2.5,-0.5]` `3.702412 → 39.0977 (+7.165% FAIL)`, `[-2.5,1]` `1.831639 → 19.3422 (−46.984%)`; Kramers ratio `1.1066`; EM `dt=1e-3` (`37.837±0.591`) vs `dt=2.5e-4` (`36.214±0.569`), CV `0.99`. | Exact match (§18.5 `G-RUNG-66`, App. E.23). |
| F-SCI-B | `G-RUNG-50` FD & 3-D virtual work (`PD-410`) | 200-state FD on registered sampler: honest max `3.76e-11` (`μ`), `1.08e-11` (`s`), `max\|μ\| = 13,601.6 ≤ 1.5e4`; `PD-410` min `3.90e-4`, med `2.33e-2`, max `8.10e-2`. 200-state 3-D virtual-work (9-pt Simpson, rel ≤ `3e-3` in `C, J, F`): honest max `1.335e-10` (unconstrained) / `1.408e-10` (constrained `J=1+v₁C`), well below `4e-10` & `1e-8`; `PD-410` med `3.195e-2` / `3.298e-2` (plan `3e-2`), min `3.62e-5 >> 1e-8`. | Exact match (§16.7 `G-RUNG-50`). |
| F-SCI-B | `G-RUNG-51` (`PD-418`), `GF-76`, `CGX-03` (`PD-46(i)`) | `PD-418`: spectral `[2021.3, 8085.2, 32340.7]`, 2nd-FD `[819.2, 3276.8, 13107.2]`. `GF-76` eigen-series (`Bi_m = 0.01, 0.1, 1, 10`): `10.0768%, 10.7738%, 17.9368%, 54.7559%`. `PD-46(i)`: `n_eff=2500`, `sd_T=0.081650`, `se_T=0.001633`, `z=29.39` (empirical sample SD `0.0835` gives `28.7`). | Exact match (§16.6, §20A.2, §48.9, App. E.22). |
| F-STAT | `G-GYM-511` (`PD-482`), `G-CLM-07 (b,c)` (`PD-481`, `PD-497`), `G-DATA-12 (a)` | `G-GYM-511`: LP min `E(10/4000/20000) = 1.49907 / 1.14639 / 0.39111 MPa` (dual lower bound > `1.4990 > 1.25` at `10 s`); OC `n=200, k≥182` gives `ff=0.00582, power=0.99175`. `G-CLM-07 (c)`: exact `500/800/950` and `250/400/475` odd/even, all 6 CP CIs within `±0.05`. `G-CLM-07 (b)`: `k≥28` Type I `0.034152`, power `0.995400`, 5-cohort FWER `0.159486`; `r=1..5` `k≥29,31,32,33,33` power `0.9916..0.9385`; `Σ_{r=1}^{199} = 0.03758 < 0.05`. `G-DATA-12 (a)`: `1.5477% / 0.0261008`, `E_∞=0.97712`, `E_∞=0` fails `15.7630%`, 1-node fails `10.5914%`. | Exact match (§10.3, §26.6, §36.2, §50.1–§50.2). |
| F-GEM | `G-DUR-510` (`PD-480`, `PD-495`), `G-SUB-09` saturation, `G-SUB-100` build arm, `check_beads_dag.py` R7 controls | Exact rationals for all `CrossingForecast` combinations (`absorbing ∈ {false, true}` × `{FirstCrossing, TerminalFailure, PersistentFailure}` × `{DiscreteInspectionOnly, ContinuousTimeBridge}`); `18 × 64 = 1,152 KiB`, `2048 − 18 = 2030`, `140 > 128 MiB`; all 4 R7 negative controls in `check_beads_dag.py` refuse cleanly. C-R7 tightened two absorbing `PersistentFailure{dwell}` edge cases in §9.7 (`0` when no window spans `dwell`; `[p_K, 1]` when `t_h − dwell > t_K`). | Exact match (§9.7, §9.8, §42.6, §46.1, `check_beads_dag.py`). |
| F-GOV | `§48.12` floors on all 14 M0 rows (`§49.4`), `§50.4` vs `§37.5` (`G-WEDGE-00..06`), `PD-450`/`PD-456` | Verified all 13 B6 seed rows + J0-network plateau row in §49.4 obey §48.12's 11 proposition kinds and exactness floors (`X-Exact` no longer forces irrelevant CG0 gates); verified all 7 wedge exits `G-WEDGE-00..06` reconcile between §37.5 and §50.4. | Exact match (§37.5, §48.12, §49.4, §50.4). |

---

## 3. Reconciliation Rules 1–18 Check (Task 3)

Verified every rule in `planning/reviews/R7_FIX_INTEGRATION_BRIEF.md` against the post-consolidation plan:

1. **Rule 1 (`R` constant of record):** Single owner App. E.0 (`8.31446261815324 J·mol⁻¹·K⁻¹`); every other section cites or matches it; zero rounded `8.314` residue.
2. **Rule 2 (`GF-70` & `GF-77` pressure/strain definitions):** Single owners §16.7 / App. E.21 and §20A.2; all downstream gates (`G-RUNG-53`, `G-RUNG-41`, `BD-302`) cite them.
3. **Rule 3 (`CG0-05` / `CG0-06` split and `+1e12 J` shift):** Single owners in §48.3; §48.12 and App. K `PD-505` align.
4. **Rule 4 (`INV-RUNG-491` per-balance film reduction):** Single owner §20A.2; `BD-304`, §21, §29.6, and §56.6 all cite it consistently.
5. **Rule 5 (`G-RUNG-50` sampler & `PD-410` normalization):** Single owner §16.7 (`G-RUNG-50`); `BD-352` and App. K align.
6. **Rule 6 (`INV-RUNG-490` capsule integrity vs DSC):** Single owner §16.8 / §38.3; §9.8, §20, §38.4, and H005 all aligned (no DSC-alone intactness residue).
7. **Rule 7 (`WP-41` & M5/M6 milestone tables):** §54.0, §54.7, §54.12, and §56.6 match; M4 kills now aligned as well (§54.0, §54.6, §54.12).
8. **Rule 8 (`IdentifiedResult` single definition):** Defined once in §26.6 (`fchem-claim`, L1, `BD-128`); cited by §16.8, §27.4, §28A, §36.2, §44.2, `BD-400`, `BD-506`, App. A.
9. **Rule 9 (`StateEffect` M1 vs M3–M4 split):** M1 schema owned by §24.3 / `BD-086`; M3–M4 material-flow planning in §56.6 cites it.
10. **Rule 10 (`G-GYM-511` tolerance & `SetEnclosure::Sound`):** Owned by §26.6; `G-GYM-511†` (§50.2), §27.4, and `PD-482` cite it.
11. **Rule 11 (§50 phase columns):** All 12 `R7-cc_9-11` §50.1 rows match §56 closing beads; `G-GYM-45` matches §56.6; C-R7 added `; GF-72 arm with SRM-PF (M4 at the earliest)` to `G-RUNG-51†`'s phase cell (§50.2) per F-SCI-B note 1.
12. **Rule 12 (`CrossingForecast` scoped bounds & absorbing coherence):** Single owner §9.7 (`INV-DUR-510`, `G-DUR-510`); §10.2, §29.6, §50.2, `BD-147`, App. A, and `PD-480`/`PD-495` cite it.
13. **Rule 13 (Build-path containment & `OPEN-OWN-01` bootstrap exception):** Single owner §46.1; §0.4, §53.1 (`OPEN-SUB-100†`), §53.2 (`OPEN-OWN-01`), §54.1, §54.16, `BD-003`, `BD-016` cite it.
14. **Rule 14 (`BD-675` restore scope & `BD-607 → BD-675` edge):** Single owner §29.7 (`G-SUB-104†`); §50.1, §54.16, §56.1, `BD-675`, `BD-607`, `BD-109`, `BD-150` consistent.
15. **Rule 15 (`G-SUB-09` production legs & saturation arm):** Single owner §42.6; §46.1, §50.1, `BD-029`, `BD-183`, `BD-606`, `BD-607` consistent.
16. **Rule 16 (`§48.12` proposition kinds & `refusal` / `domain-enclosure` floors):** Single owner §48.12; §49.1–§49.4, `CGR-01` (`PD-450`), `BD-059`, `BD-066` aligned.
17. **Rule 17 (`§54.0 rule 7` three-field status & `§37.5` one-definition wedge exits):** Single owners §54.0 rule 7 and §37.5; §37.0–§37.3, §50.3–§50.4, `BD-600`, `BD-610` aligned.
18. **Rule 18 (Shared summary counts & §54.12 concurrent rows):** No integrator edited summary counts; C-R7 recounted and updated every stale summary count directly from plan text (§7 below) and preserved all integrators' §54.12 entries intact.

---

## 4. Cross-Integrator Notes Disposition (Task 4)

Every cross-integrator note across all five fix logs was checked and disposed of:

| Source log | Item | C-R7 disposition |
|---|---|---|
| F-SCI-A §5 | `G-RUNG-50` R-dependent numbers (`Π`, `Π·V₁/RT`) | Verified unchanged under exact SI `R` (`verify_decidability.py`); no edit needed. |
| F-SCI-A §5 | `BD-353` "per-species mass closes … with no booked reaction" | Verified consistent as written (no reaction booked); left untouched to preserve exact wording. |
| F-SCI-A §5 | `GF-77` printed answers rounding (≤ 0.55 of `10⁻³ K`) | Verified within `10⁻³ K` tolerance (`(a) 227.357485` printed `227.357`); no edit needed now. |
| F-SCI-B §5.1 | `G-RUNG-51†` phase cell (`§50.2`) missing GF-72 arm phase | **Applied:** updated `G-RUNG-51†` phase cell to `M2 (BD-353); moving-domain arm M3; GF-72 arm with SRM-PF (M4 at the earliest)` so §50's phase column is self-contained per §54.0 rule 2. |
| F-SCI-B §5.2 | M4 kill-list gap (`KILL-GYM-510, -511, -530…533`) | **Applied:** added to §54.0 M4 kills cell, §54.6 **Kill / freeze at exit** row, and §54.12 Month-24 row (with `G-GYM-510, -511, -530…533`), fulfilling `MO-CONSOL-R7.md` Task 9 bullet 5. |
| F-SCI-B §5.3–5.6 | `G-RUNG-50` case/R split; §56.6 SRP M3 runner clauses; §54.12 Month-30 split; H005 / §20A.8 / ProcessModel clean | Verified intact across all integrators; no further edit needed. |
| F-STAT §5 | `CrossingForecast` App. A row; App. K PD ordering; §56.6 parenthetical; `INV-WEDGE-03` "evaluation coverage" | Verified consistent across F-GEM, F-SCI-B, F-GOV; App. K `PD-480…486, -495, -497, -505` clean with 0 duplicates. |
| F-STAT §5 | Three Gemini audit flags (tolerance `1e-5`, struct `IdentifiedResult`, registered OC envelope) | Audited in §1.2 above; concurred on all three. |
| F-GEM §6 | App. A `CrossingForecast` polish ("the bound" → "the exact value or bound") | **Declined (already consistent):** F-GEM noted the existing row is already consistent with §9.7, and `R7_FIX_F-STAT_reverify.py` asserts that exact row verbatim; left untouched to avoid gratuitous churn and keep all 5 verify scripts green. |
| F-GEM §6 | §54.16 item 3 (`BD-675`) & `AGENTS.md` RULE 1.1 | §54.16 item 3 confirmed updated by F-GOV; `AGENTS.md` RULE 1.1 aligns with §46.1 and is owned by `BD-003` (no edit needed). |
| F-GOV §5 | F-SCI-B §54.12 Month 30; F-STAT `INV-WEDGE-03`; F-GEM §54.16 | Verified all three coexist cleanly without clobbering. |
| F-GOV §5 | `import_beads.py --help` exit code discrepancy | Verified directly: `python3 -I docs/delivery/import_beads.py --help` exits `1` (prints usage via `sys.exit(__doc__)`), not `0` as F-GEM's log reported; script imports cleanly and parses §56 cleanly. |
| F-GOV §5 | §25.4 `L5156` `"touch cooling over a dwell"` under `OPEN-OWN-05` | **Applied:** relabelled to `"contact transient over a dwell, sustained heat-absorption duration and recharge (labelled apart, never \"cooling\", under OPEN-OWN-05)"`. |
| F-GOV §5 | Polishing suggestions (`Enclosure` row in §48.12 exactness table; `domain-enclosure` arm in `PD-450`) | Deferred to bead polishing rounds (not defects; `domain-enclosure` already carries `G-VV-103` in §48.12). |
| F-GOV §5 | `/tmp/x_ids` housekeeping note | Untouched per RULE 1 (no file deletion). |

---

## 5. Concurrent-Write & Edit-Presence Check (Task 5)

All five integrator content-verification scripts were run at `HEAD` (`afb6ba4`), after C-R7's initial pass (`17,111` lines, SHA-256 `2860dca721172fa6`), and after applying the V-R7 part-1 addendum (`17,114` lines, SHA-256 `a4e34e2723c60bc1`). Zero concurrent-write losses occurred. After the addendum, all four other verify scripts still pass with 0 errors (`exit=0`), and `F-GEM_reverify.py` passes 61/65 `PLAN_NEW`, 47/47 `PLAN_OLD`, 7/7 `TOOL_NEW`, and 1/1 `TOOL_OLD`; its 4 mismatches are exclusively the four narrowed `"checkpoint-horizon p_K"` strings intentionally replaced by `V-R7-01` (`§9.7 opening`, `§10.2 caveat`, `§29.6 DUR -PATH-LAW-UNDECLARED`, `App. K FCHEM-DUR-PATH-LAW-UNDECLARED`):

| Verify script | Pre-consolidation (`afb6ba4`) | Post pass-1 (`2860dca721172fa6`) | Post V-R7 addendum (`a4e34e2723c60bc1`) |
|---|---|---|---|
| `planning/reviews/r7_verify/F-GEM_reverify.py` | `PLAN_NEW: 65 \| PLAN_OLD: 47 \| TOOL_NEW: 7 \| TOOL_OLD: 1 \| errors: 0` (`exit=0`) | `errors: 0` (`exit=0`) | `errors: 4` (`exit=1`) — **exact 4 `V-R7-01` replacements only**; 61/65 `PLAN_NEW`, 47/47 `PLAN_OLD`, 7/7 `TOOL_NEW`, 1/1 `TOOL_OLD` pass |
| `planning/reviews/r7_verify/F-GOV_reverify.py` | `new strings: 64; replaced strings: 36 \| ALL OK` (`exit=0`) | `ALL OK` (`exit=0`) | `ALL OK` (`exit=0`) |
| `planning/reviews/r7_verify/F-SCI-A_verify_edits.py` | `checked 34 present and 13 absent; problems: 0` (`exit=0`) | `problems: 0` (`exit=0`) | `problems: 0` (`exit=0`) |
| `planning/reviews/r7_verify/F-SCI-B_verify_edits.py` | `31 present, 11 absent \| PROBLEMS 0` (`exit=0`) | `PROBLEMS 0` (`exit=0`) | `PROBLEMS 0` (`exit=0`) |
| `planning/reviews/R7_FIX_F-STAT_reverify.py` | `groups=47 new_strings=91 old_strings=71 failing_groups=0 \| PASS` (`exit=0`) | `PASS` (`exit=0`) | `PASS` (`exit=0`) |

---

## 6. §56 Importer Walk & Ancestor Satisfiability (Task 6)

- `python3 -I planning/tools/plan_beads_parse.py COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`: **`beads 258 edges 674 badcols []`**, `dup ids []`, `bad deps []`, `sources ['BD-001', 'BD-013']`, `sinks ['BD-180']`, `per section {'56.2': 17, '56.3': 72, '56.4': 95, '56.5': 74}` (`exit=0`).
- Note on `docs/delivery/import_beads.py --help`: module loads cleanly and prints usage to stderr with `exit=1` (`sys.exit(__doc__)`; recorded accurately per F-GOV's cross-integrator note).
- All 24 R7-changed beads (`BD-003, 004, 005, 008, 016, 018, 029, 059, 066, 086, 109, 128, 147, 150, 159, 183, 302, 304, 501, 550, 600, 604, 606, 607, 610, 675` — 26 touched rows across the 5 integrators) were parsed and audited in `audit_plan.py`:
  - Every bead parses cleanly with its exact `BD-NNN`, WP, `Depends on` list, and `Done when` intact (zero malformed columns, zero missing ancestors).
  - Default-host walk (`OPEN-SUB-100` / `OPEN-SUB-170` defaults): `BD-003` and `BD-016` carry the explicit build-path disposition (`OPEN-OWN-01` cooperative bootstrap build exception vs `Unavailable` until a build runner qualifies); `BD-005` and `BD-008` cite that branch; `BD-183`, `BD-606`, `BD-029`, and `BD-607` name their no-runner forms and split lab vs production legs; `BD-675` now sits upstream of `BD-607` (`BD-607 → BD-675`) and `BD-109` (`BD-109 → BD-675`), and tests M1 restoration SQL-free while `BD-150` tests M2 fsqlite index reconstruction.
  - `BD-128` (`IdentifiedResult` M1 definition) is a verified ancestor of `BD-400`, `BD-503`, and `BD-506`.
  - `BD-304` depends on `BD-302` and `BD-190` (with `BD-353` upstream via `BD-190`), and its M2 per-balance admission is fully satisfiable by those ancestors.

---

## 7. Full Recount Table (Task 7)

Every stated count was recounted directly from `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` via `/var/folders/vt/n2xyn_s51b97_j3yh2qbqcnc0000gn/T/c-r7/recount_and_sweep.py` and `recount_exact.py`, then re-verified after C-R7 edits:

| Location | Quantity | Pre-consolidation stated | Actual counted | Post-consolidation status |
|---|---|---:|---:|---|
| App. K total (`L15448`) | Total indexed IDs | `1,519` | **1,529** | **Updated** `1,519 → 1,529` (+10 R7 PDs) |
| App. K `PD` header (`L16620`) | Planted defects | `184` | **194** | **Updated** `184 → 194` |
| App. K other 24 family headers | `GOAL` (27), `NONGOAL` (9), `NS` (11), `BET` (46), `INV` (166), `NL` (13), `G` (264 + 2 aliases = 266), `KILL` (82), `ADR` (85), `OPEN` (133), `FD` (35), `RISK` (26), `UA` (36), `J` (13), `TASK` (14), `PROT` (37), `SR` (10), `W` (7), `DUR` (5), `ER` (4), `GF` (36), `MVC` (3), `NULL` (4), `FCHEM` (267) | all exact | all exact | Verified (`bad_family_headers=[]`) |
| Part VIII map (`L11317`) | §48 planted defects | `184` | **194** | **Updated** `184 → 194` |
| Part VIII map (`L11317–11322`) | §48 gates (`74 + 4`), §49 (`14` rows), §50 (`186 / 264`), §51 (`82`), §52 (`26` risks, `10` stories), §53 (`114 + 19`) | all exact | all exact | Verified |
| Part IX map (`L12769–12770`) | §55 WPs (`41`), §56 beads (`258`) | `41`, `258` | **41**, **258** | Verified |
| §48.0 summary & §48.14 staging | CG0..CGO (`13+6+11+13+5+5+8+9+4 = 74`), live M0/M1/M2/M3 (`29/47/64/74`) | `74`, `29/47/64/74` | **74**, **29/47/64/74** | Verified (0 missing, 0 extra) |
| §50.0 gate register | 13 areas totaling `264` (`186` outside G-VV, `78` G-VV) | `264 (186)` | **264 (186)** | Verified (`§50.1–50.4`: 190 rows + §48: 74 rows) |
| §51.0 kill register | 7 families totaling `82` | `82` | **82** | Verified (`§51.1`: 82 rows) |
| §53.0 & §53.2 OPEN register | 7 technical groups (`114`) + owner rulings (`19`) = `133` | `133 (114 / 19)` | **133 (114 / 19)** | Verified |
| §29.6 refusal catalogue vs App. K `FCHEM` | Canonical (`229`), named aliases (`6`), numeric `[nnn]` (`32`) = `267` | `267` (`229 / 6 / 32`) | **267** (`229 / 6 / 32`) | Verified (1-to-1 set identity with App. K `FCHEM`) |
| App. A glossary (`L14252–14254`) | Total terms / added / `⁺` / `†` / unmarked | `148 / 86` | **168 / 106** (`68⁺`, `5†`, `95` unmarked) | **Updated** `148 → 168`, `86 → 106`, added `and R7` |
| §56.0 (`L13459`) & §56.7 item 1 (`L14130`) | Bead / issue count | `257` | **258** | **Updated** `257 → 258` in both places |
| §56.1 graph facts | Beads `258` (`17/72/95/74`), edges `674`, chains `7/27/41/51`, WP SCC `35 of 41` | `258`, `674`, `7/27/41/51`, `35/41` | **258**, **674**, **7/27/41/51**, **35/41** | Verified against `check_beads_dag.py` |
| Part 0 & Part I summaries | Version row (`L17`), §0.6.1 R7 row (`L346`), §0.1–§4 counts | `0.8`, `Pending` | **`0.9`**, R7 row filled (`17,114` lines) | **Updated** (Task 8 + V-R7 addendum); no other stale counts in Part 0 / Part I |

---

## 8. Residue Sweep (Task 9)

Every R7-replaced rule (including all nine items enumerated in `MO-CONSOL-R7.md` Task 9) was swept across the entire 17,114-line plan:

1. **`V·dp/dt` as the general pressure term:** 5 hits total (§20A.2 `L4220–4221`, `L4248`, §20A.6 `L4447`, §50.2 `G-RUNG-41†` `L12205`). Every hit either writes the general `α_T·T·V·dp/dt` form, states that `V·dp/dt` holds only for an ideal gas, or names the ideal-gas planted-defect control on `GF-77 (f)`. **Clean.**
2. **`R = 8.314` with fewer digits than `8.31446261815324`:** 2 hits total (App. E.0 `L14667–14668`): explicitly warns that rounded `8.314` fails `10⁻³ K`, and records `fsci-constants`'s stored `8.314_462_618` as a verified `FACT`. **Clean.**
3. **Thermal Biot number as the only lumped-film test:** 8 hits total (§20A.2 `L4177–4195`, `L4324`, `INV-RUNG-491`, §21 `L4509`, §29.6 `L6391`, `BD-304`). Every occurrence explicitly scopes `Bi_T` to uniform temperature only and enforces `INV-RUNG-491` per-balance admission (`Bi_m`, `L²/D`, Damköhler). **Clean.**
4. **"Capsule damage stays a hypothesis" against `INV-RUNG-490`:** 13 hits total (§9.3, §9.8, §11.4, §16.2, §20, §38.1, §38.3, §38.4, `OPEN-OWN-10`, App. A). Every hit either states the hypothesis/literature gap or reconciles it explicitly with `INV-RUNG-490` (orthogonal integrity observation for shells; DSC reads only `recoverable_latent_fraction`). **Clean.**
5. **Milestone kill/gate lists under §54.0 rule 2:** Swept all 82 kills in §51 against §54.0, §54.2–§54.8, and §54.12.
   - **Fixed:** Added `KILL-GYM-510, -511, -530…533` to §54.0 M4 kills cell (`L12783`), §54.6 **Kill / freeze at exit** row (`L12965`), and §54.12 Month-24 row (`L13133`, alongside `G-GYM-510, -511, -530…533`).
   - **Verified non-gaps:** The remaining 7 kills not in §54.0's phase-exit cells are either retired (`KILL-WEDGE-03`), continuous/event-triggered (`KILL-SUB-04`, `KILL-DATA-02`, `KILL-DATA-90`, `KILL-WEDGE-10`), per-pin-bump (`KILL-SUB-02`), or phase-review LOC census (`KILL-PORT-03`), matching §54.0's convention for non-phase-exit kills.
   - **Fixed:** Added `; GF-72 arm with SRM-PF (M4 at the earliest)` to `G-RUNG-51†`'s §50.2 phase column (`L12197`).
6. **`IdentifiedResult` defined in more than one place:** Swept all occurrences (`L5643` is the sole definition, in `fchem-claim` L1). **Clean.**
7. **Marginal-only crossing bound stated for combinations it does not cover:** Swept all `CrossingForecast` / Fréchet / marginal-only hits (§9.7, §9.8, §10.2, §29.6, §50.2, `BD-147`, App. A, `PD-480`, `PD-495`). **Tightened** two absorbing `PersistentFailure{dwell}` boundary clauses in §9.7 (`L1988–1993`). **Clean.**
8. **Every build on a default host made `Unavailable`:** Swept all `Unavailable` hits; §0.4, §46.1, §53.1, §53.2 (`OPEN-OWN-01`), §54.1, §54.16, `BD-003`, `BD-016` consistently permit the `OPEN-OWN-01` cooperative bootstrap build exception (`build-containment: cooperative-exception`) alongside qualified build runners, refusing silently uncontained builds. **Clean.**
9. **Arms owned by beads lacking required ancestors:** Verified across all 258 beads and all 26 R7-touched beads via `check_beads_dag.py` and `audit_plan.py` (§6 above). **Clean.**
10. **Extra sweeps:** Zero remaining stale `1,519`, `Planted defects (184)`, `184 planted defects`, `first 257`, `creates the 257`, `148 terms`, `86 added`, or `touch cooling` (§25.4 `L5157` relabelled under `OPEN-OWN-05`).

---

## 9. C-R7 Direct Plan & Tool Edits (For V-R7 Part 2 Verification)

All edits were applied strictly via targeted exact-string `edit_file` replacements (`git diff --stat`: `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` 67 insertions/deletions net `+5` lines `17,109 → 17,114`; `planning/tools/check_beads_dag.py` `+23/−3` lines):

### 9.1 Consolidation Pass 1 Edits
1. **`L17` (Version row):** `0.8` → `0.9`, incorporating review rounds R1–R7 and R6X/R7 consolidations.
2. **`L346` (§0.6.1 R7 row):** Filled in reviewers/verdicts, 55 findings by severity + V-R7 part 1 addendum (`0/3/5`), 5 integrators' dispositions, C-R7 consolidation, and churn `16,904 → 17,109 → 17,114`, `258` beads, `673 → 674` edges.
3. **`L1990–1995` (§9.7):** Added `(..., or 0 if no window spans dwell)` and `, [p_K, 1] if t_h − dwell > t_K` to absorbing `PersistentFailure{dwell}` (also satisfies `V-R7-04`).
4. **`L5159–5161` (§25.4):** Relabelled `"touch cooling over a dwell, cooling duration and recharge"` → `"contact transient over a dwell, sustained heat-absorption duration and recharge (labelled apart, never \"cooling\", under OPEN-OWN-05)"`.
5. **`L11319` (Part VIII map):** `184` → `194` planted defects across the plan.
6. **`L12199` (§50.2 `G-RUNG-51†` phase cell):** Appended `; GF-72 arm with SRM-PF (M4 at the earliest)`.
7. **`L12785` (§54.0 M4 kills cell), `L12967` (§54.6 kill row), `L13135` (§54.12 Month-24 row):** Added `KILL-GYM-510, -511, -530…533` (and `G-GYM-510, -511, -530…533` in Month 24).
8. **`L13462` (§56.0) & `L14133` (§56.7 item 1):** `257` → `258` units of work / issues.
9. **`L14255–14257` (App. A glossary header):** `148` → `168` terms, `86` → `106` added, `R4 and R6X` → `R4, R6X and R7`.
10. **`L15451` (App. K total) & `L16623` (App. K `PD` header):** `1,519` → `1,529` IDs; `(184)` → `(194)`.

### 9.2 Lead Addendum: V-R7 Part 1 Dispositions (`V-R7-01` … `V-R7-08`)

Every finding from `planning/reviews/R7_VERIFY_cc.md` Part 1 (§1.1, §1.5) was independently verified (`verify_vr7.py`, `run_mutants_vr7.py`) before applying:

| Finding | Sev. | Disposition | Plan / tool locations | Independent verification evidence |
|---|---|---|---|---|
| `V-R7-01` | Medium | **Applied** (6 edits) | §9.7 (`L1965–1966`), §10.2 (`L2119`), §29.6 (`L6394`), App. K (`L17112`), §9.8 `G-DUR-510 (e)` (`L2033`), `BD-147` (`L13993`) | Recomputed exact `Fraction` in `verify_vr7.py`: absorbing onsets `1/10` at `t = 5, 15, 25` give marginals `(1/10, 1/5, 3/10)` at `(10, 20, 30)`; `PersistentFailure{dwell=10}` at `t_h = 30` is exactly `p_2 = 1/5 = 0.2` under both `DiscreteInspectionOnly` (`k* = 2`) and `ContinuousTimeBridge` (`t_h − dwell = 20 = t_2`), distinguishing `p_{k*} = 0.2` from `p_K = 0.3`. Broadened the four narrow `"checkpoint-horizon p_K"` summaries to `"§9.7's exact marginal-only cases"`. |
| `V-R7-02` | Medium | **Applied** | §43.4 `G-WK-01` (`L10203`) | Verified with `plan_beads_parse`: `BD-606` is an ancestor of `BD-082`, `BD-088`, `BD-097`, `BD-110`, `BD-130`, `BD-132`, `BD-136`, and `BD-186`; `BD-607` is neither ancestor nor descendant of `BD-082` nor of any of those M1 beads. Scoped `G-WK-01` to `BD-606`'s pre-spawn production legs, keeping `BD-607`'s legs on the receipt path without adding an edge. |
| `V-R7-03` | Medium | **Applied** (2 edits) | §54.2 M0 acceptance (`L12911`), §54.3 M1 acceptance (`L12924`) | Verified both phase summaries still named only `BD-183` and `BD-606`; added `BD-607` (`§42.6` ledger-finalizer and intent-handoff legs). |
| `V-R7-04` | Low | **Already applied in C-R7 pass 1** | §9.7 (`L1990–1995`) | Pass 1 independently added both boundary cases (`or 0 if no window spans dwell` under `DiscreteInspectionOnly`; `[p_K, 1] if t_h − dwell > t_K` under `ContinuousTimeBridge`), matching `V-R7-04`'s mathematical bounds with explicit inequality `t_h − dwell > t_K`. |
| `V-R7-05` | Low | **Applied** | §9.7 (`L1974–1976`) | Added the explicit event-semantics sentence separating `DiscreteInspectionOnly` (inspected states at checkpoints `t_k ≤ t_h`) from `ContinuousTimeBridge` (latent path at every `t ≤ t_h`). |
| `V-R7-06` | Low | **Applied** | §46.1 (`L10791`) | Verified `jobs = 8`, test runners ≤ 8 threads, and `timeout ≤ 3600 s` are set in `§46.5` (`L10873`), while `§46.3` holds the enforcement-layer table; updated citation to `the cooperative controls of §46.3 and §46.5`. |
| `V-R7-07` | Low | **Applied** | §54.16 (`L13331–13332`) | Verified *Default inputs* (`L13344–13347`) assumes `OPEN-OWN-01` approved with a build path for base and stress schedules; updated the stress-scenario definition to match. |
| `V-R7-08` | Low (tool) | **Applied** (with subset-match refinement) | `planning/tools/check_beads_dag.py` (`L75–90`, `L557–567`) | Extracted `fact_issues(srcs, snks, per, n_edges)` and added the two missing in-memory R7 negative controls (`a Depends-on cell emptied` checking `{'sources/sinks', 'totals'} <= set(got)` and `a dropped edge` checking `{'totals'} <= set(got)`). Verified real plan (`exit=0`) and all 4 mutated-plan runs (`exit=1`) below. |

**`V-R7-08` mutated-plan runs & real-plan run (`run_mutants_vr7.py`, mutants persisted in `/var/folders/vt/n2xyn_s51b97_j3yh2qbqcnc0000gn/T/c-r7/mutants/`):**
```text
=== REAL PLAN: exit=0 ===
  sources ['BD-001', 'BD-013'] | sinks ['BD-180']
  per section {'56.2': 17, '56.3': 72, '56.4': 95, '56.5': 74}
  R7 negative controls:
    BD-003 build-path disposition clause removed: ['BD-003'] -> refused
    BD-016 build-path disposition clause removed: ['BD-016'] -> refused
    a Depends-on cell emptied (a new source, one edge fewer): ['sources/sinks', 'totals'] -> refused
    a dropped edge: ['totals'] -> refused
  ALL OK

=== mut_M09_empty_dep.md (BD-675 Depends-on emptied to —): exit=1 ===
  FAIL sources/sinks differ from §56.1: computed ['BD-001', 'BD-013', 'BD-675'] / ['BD-180']
  FAIL bead/edge totals differ from §56.1: computed 258 {'56.2': 17, '56.3': 72, '56.4': 95, '56.5': 74} 673

=== mut_M34_drop_edge.md (redundant edge BD-109 → BD-084 dropped): exit=1 ===
  FAIL bead/edge totals differ from §56.1: computed 258 {'56.2': 17, '56.3': 72, '56.4': 95, '56.5': 74} 673

=== mut_M35a_bd003_bp.md (BD-003 build-path disposition clause removed): exit=1 ===
  FAIL build-path disposition clause missing in: ['BD-003']

=== mut_M35b_bd016_bp.md (BD-016 build-path disposition clause removed): exit=1 ===
  FAIL build-path disposition clause missing in: ['BD-016']
```

---

## 10. Final Checker Outputs (Post-Consolidation & V-R7 Addendum)

All commands run from `/Users/jemanuel/projects/franken_chemistry` against `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` (`17,114` lines, SHA-256 prefix `a4e34e2723c60bc1`):

```text
$ python3 -I planning/tools/check_plan_ids.py COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
defined=1826 referenced=1753 undefined=21 dup_in_K=0
  [21 known provenance aliases: AN-001, BET-1/2/7, G-FC-4, GF-1, NL-1/4/8, OPEN-GYM-1, OPEN-OWN-LAB/RIDER, UA-1..9]
beads=258 edges=674 unknown_deps=[]
cycles=0 []
sinks_not_named_elsewhere=0 []
topo_order_violations=0 []
exit=0

$ python3 -I planning/tools/check_beads_dag.py COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
beads 258 edges 674 badcols []
duplicate ids [] | duplicate deps in a row [] | unknown or not-earlier deps []
kahn visited 258 of 258 (cycle-free)
sources ['BD-001', 'BD-013'] | sinks ['BD-180']
per section {'56.2': 17, '56.3': 72, '56.4': 95, '56.5': 74}
chain BD-016 7 | chain BD-075 27 | chain BD-142 41 | chain BD-180 51
Projections: 75 of 75 OK
R2 and R3 negative controls: all refused
R4 negative controls: all refused
R5 negative controls: all refused
R7 negative controls:
  BD-003 build-path disposition clause removed: ['BD-003'] -> refused
  BD-016 build-path disposition clause removed: ['BD-016'] -> refused
  a Depends-on cell emptied (a new source, one edge fewer): ['sources/sinks', 'totals'] -> refused
  a dropped edge: ['totals'] -> refused
§55.1 WPs 41 | draws-on mismatches: none | WPs without beads [] | bead WPs unknown []
BD ids cited in Part IX but missing []
largest WP SCC 35 outside ['WP-04', 'WP-15', 'WP-16', 'WP-21', 'WP-39', 'WP-41']
ALL OK
exit=0

$ python3 -I planning/tools/r3x_coverage.py planning/reviews/R3X_deep_review_external.md COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md planning/reviews
entries=99 logs=['I-A', 'I-AR', 'I-D', 'I-EP1', 'I-EP2', 'I-S1', 'I-S2']
owner logs not yet written: []
no disposition in owner log (0): []
no R3X citation in plan (0): []
exit=0

$ python3 -I planning/tools/r6x_coverage.py planning/reviews/R6X_deep_review_external.md COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md planning/reviews
items=80 logs=['K-DATA', 'K-ENG', 'K-GOV', 'K-SCI1', 'K-SCI2', 'K-STAT']
owner logs not yet written: []
no disposition in owner log (0): []
no R6X citation in plan (0): []
exit=0

$ python3 -I planning/tools/plan_beads_parse.py COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md
beads 258 edges 674 badcols []
dup ids [] | bad deps [] | sources ['BD-001', 'BD-013'] | sinks ['BD-180']
per section {'56.2': 17, '56.3': 72, '56.4': 95, '56.5': 74}
exit=0

$ # Code fences & checksum
lines=17114 fences=116 balanced=True sha256=a4e34e2723c60bc1
```

Four integrator verify scripts (`F-GOV_reverify.py`, `F-SCI-A_verify_edits.py`, `F-SCI-B_verify_edits.py`, `R7_FIX_F-STAT_reverify.py`) exited `0` with `0` errors after the V-R7 addendum; `F-GEM_reverify.py` passed 61/65 `PLAN_NEW`, 47/47 `PLAN_OLD`, 7/7 `TOOL_NEW`, and 1/1 `TOOL_OLD`, reporting only the exact 4 `"checkpoint-horizon p_K"` strings intentionally replaced by `V-R7-01`.

PASS C-R7 DONE planning/reviews/R7_CONSOLIDATION_LOG.md
