# R6 fix log: J-STAT2 (fixtures, durability and frequency-domain controls)

Integrator J-STAT2 (pane cc_1, Claude). Findings R6-cod_1-05 through -09 from `R6_cod_1.md` (Codex). Each finding was
checked against the current plan text by content, and every number was recomputed with python3 (standard library
plus `fractions`) under `$TMPDIR/J-STAT2/checks.py`. All plan edits were made with the Edit tool as exact-string
replacements, and each anchor was confirmed unique by `grep -c` immediately before the edit. Other panes were
editing at the same time, so every edit was re-checked afterwards by content. All eleven edits are present exactly
once. No file was deleted.

## 1. Findings

| Finding | Severity | Disposition | Plan sections changed | New IDs minted | Note |
|---|---|---|---|---|---|
| R6-cod_1-05 | Medium | Applied | §37.5 G-WEDGE-05 row 2; §54.7 **Acceptance** | none | Both M5 rows now exempt a conforming, unqualified `ConditionalPrognosis` (§9.7) and cite its M2 test, G-DUR-80 (e) in BD-504. Per reconciliation rule 6, no refusal code or §9.7 semantics is restated, so J-EPI's R6-cc_6-02 code split does not reach these rows. "Unqualified" mirrors KILL-WEDGE-05's wording. The reviewer cited G-DUR-80 (d)–(e). Only (e) tests the exemption; (d) is the honest one-channel control |
| R6-cod_1-06 | Medium | Applied with correction | §20A.6 GF-41; §56 BD-302 (`Done when`) | none | The derivation now integrates the pointwise bound dT/dt ≤ P_+/C_min. The text records the reviewer's counterexample to the signed-integral claim. A capacity-and-work known answer is added, and BD-302 now runs both known answers beside the property test. Correction: the fixture also asserts the trace value, and the tolerance is required to be < 0.5 K (§2) |
| R6-cod_1-07 | Medium | Applied | §38.5 GF-55 | none | Seals the assay basis: PROT-DSC-02's isothermal hold from a fully melted charge, on the original latent mass. Card A is given card B's 5 µm population, so it passes `recharge` and `refreezes` and fails `melts` alone. The verdict for C was already right (0.606686 < 0.9) and is unchanged |
| R6-cod_1-08 | Medium | Applied with correction | §16.9 G-RUNG-62 home row; §50.2 G-RUNG-62† row; §56.6 M3–M4 debond row | none | The sign test now uses the absolute measured difference, and a modulus-only bound is sealed with the other tolerances. Correction: a pair separates only when \|Δ_meas\| exceeds that bound plus the **larger of the contrast tolerance and the combined-error threshold**. The reviewer's rule (bound plus combined error) still passes the null whenever the contrast tolerance exceeds the combined error (§2) |
| R6-cod_1-09 | Medium | Applied | §48.3 CG0-80 (PD-180 cell); §56 BD-145 (`Done when`) | none | PD-180's loss-sign grid now includes 13 rad/s, where G″ = −9763/91460 ≈ −0.1067461. CG0-80 (i) and (ii) are asserted to fail separately. The cell also records the sign change at √18.8 rad/s and the positive values on CG0-10's 0.3/0.7/1.5 rad/s grid, which show why the frequency must be sealed |

## 2. Corrections to proposed fixes, with evidence

Recomputation script: `$TMPDIR/J-STAT2/checks.py`, run with `python3 -I`.

**R6-cod_1-05.**
- Verified: §37.5 row 2 and §54.7 read "No output converts chamber or model time to field time", with no exemption.
- §9.7 DESIGN, G-DUR-80 (e) and KILL-WEDGE-05 all exempt a conforming prognosis. The C141 arm (a) prognosis
  therefore passes the refusal and the kill but fails the literal M5 row.
- A residue sweep (`field time|field-time`) found no other unscoped sites:
  - INV-DUR-06 says "by default";
  - the §39.8 refusal example "no qualified claim maps…" is already scoped;
  - App. K FCHEM-DUR-SERVICE-LIFE is already scoped.

**R6-cod_1-06.**
- Counterexample reproduced: increments (+2, −1, +2) K at C = (1, 10, 1) J/K give ∫C dT = −6 J for a net rise of
  3 K. The plan's claim "stored heat, at least C_min · (T − T_ref)" is therefore false when C varies.
- The final bound still holds pointwise above T_ref:
  - C dT/dt ≤ P_+, so dT/dt ≤ P_+/C_min when dT/dt > 0;
  - dT/dt ≤ 0 ≤ P_+/C_min while cooling.
- Hot-wall arm recomputed: peak at t = 240.1776 s, 323.825675676 K = T_b + 25/37 K. Unchanged.
- The reviewer's control catches only **bound** mutants:
  - initial capacity: 300 + 2/2 = 301 K;
  - omitted work: 300 + 1/1 = 301 K.
- A trace ≤ bound check does not catch an **integrator** that drops the work term or keeps C(0) = 2. Either gives a
  301 K trace, which is ≤ 302 K and passes. The fixture therefore asserts both the trace peak and the bound against
  302 K.
- "To the integrator's declared tolerance" separates the 1 K mutants only if that tolerance is below 0.5 K, so the
  plan now says so.

**R6-cod_1-07.**
- Verified: card A's `refreezes` value and initial state were undeclared. Under PD-155, which keeps `refreezes`,
  "passes A" was therefore not computable.
- Recomputed:
  - B and A: 1 − e^(−30) = 0.999999999999906;
  - C at 1,800 s: 0.6066860695;
  - C at 600 s: 0.5384191268;
  - τ₁ = 60·5³ = 7,500 s.
- The plan's "0.5 + 0.5·(1 − e^(−1,800/7,500)) = 0.607" differs from the exact two-term value by 4.7e−14. It is left
  as is.
- I named the population explicitly (card B's 5 µm, 60 s mean induction) rather than writing "the same isothermal
  recharge fraction as B".

**R6-cod_1-08.**
- Reviewer's counterexample reproduced:
  - G′ = 0.99 and 1.01 lie within a 0.03 matching tolerance;
  - the null `tack = 10 G′` predicts Δ = 0.20;
  - with measured Δ = 0.20, E = 0.05 and tol_c = 0.05, the old rule counts the pair and the null agrees exactly, so
    the arm passes a modulus-only provider.
- The reviewer's replacement admits a pair when |Δ| > B + E. It still fails when tol_c > E, which is the usual case,
  since a contrast tolerance includes model error as well as measurement error. Two examples:
  - B = 0.30, E = 0.05, tol_c = 0.10, Δ = 0.36: the reviewer's rule separates (0.36 > 0.35). A null predicting 0.30
    misses by 0.06 ≤ 0.10, so it passes.
  - B = 0.20, E = 0.05, tol_c = 0.10, Δ = 0.26: the same failure.
- Corrected threshold: B + max(tol_c, E). It gives 0.40 and 0.30 in these two examples, so neither pair separates.
- By the triangle inequality, any prediction with |Δ_pred| ≤ B misses a separating pair by more than tol_c.
- Orientation: a signed Δ = −0.60 never "exceeds" 0.05, so the old sign test depended on pair order. The absolute
  value removes that.

**R6-cod_1-09.**
- Exact value: G″(ω) = 0.5ω/(1 + ω²) − 0.03ω/(1 + 0.01ω²), so G″(13) = −9763/91460 = −0.1067461185.
- Minimum: −0.1067472176 at ω = 13.048.
- Sign change: 0.5 + 0.005ω² = 0.03 + 0.03ω² gives ω = √18.8 = 4.3359 rad/s.
- On CG0-10's fixture grid, G″ = 0.12862, 0.21400 and 0.18676 at 0.3, 0.7 and 1.5 rad/s. A loss-sign grid there
  passes (i).
- Both of the reviewer's numbers are right: −0.1067461185 is the value at 13 rad/s, and −0.1067472 is the
  infimum. No correction was needed.

## 3. Decidability statements

**G-WEDGE-05 row 2 and the §54.7 acceptance (R6-cod_1-05).**
- (i) Defect → fail:
  - C141's arm (a) range printed as a bare "lasts N years" is refused `FCHEM-DUR-SERVICE-LIFE`, and its emission
    fires KILL-WEDGE-05.
  - The single-Arrhenius prognosis whose `model_set` omits channel 2 against the unchanged two-member registered bank
    fails member-set equality, so it is non-conforming and is refused. The kill fires.
  - The row fails in both cases.
- (ii) Honest → pass: the arm (a) prognosis is sealed, renders its conditions, and has `model_set` = the registry
  bank {channel 1, channel 2} by digest. It is conforming, expressible, and fires neither KILL-WEDGE-05 nor
  `FCHEM-DUR-BELOW-TESTED-T`, so the row passes. Under the old text this honest output failed the row.
- (iii) Rule: a field-time output satisfies row 2 iff it meets §9.7's conformance predicate:
  - sealed;
  - rendered with its conditions;
  - every registry-bank member identity present, resolved by digest from the registry, never from the payload.
  - Every other field-time output must be refused. The rule is deterministic, with no threshold, and is exactly
    G-DUR-80 (e)'s predicate.

**GF-41 capacity-and-work known answer (R6-cod_1-06).**
- (i) Defect → fail. Each of these gives 301 K against the 302 K known answer, a 1 K miss:
  - a bound using the initial capacity (300 + 2/2);
  - a bound omitting work (300 + 1/1);
  - an integrator using the initial capacity (trace 300 + 2/2);
  - an integrator omitting work (trace 300 + 1).
  - The two bound mutants also violate trace ≤ bound (302 > 301).
- (ii) Honest → pass:
  - C_min = 1 J/K and Q_max = 2 J give the bound 302 K;
  - the trace is flat through the heat-free segment, then rises by 2 J / 1 J·K⁻¹ = 2 K to 302 K;
  - both values equal 302 K.
- (iii) Rule: |T_peak,trace − 302 K| ≤ tol and |bound − 302 K| ≤ tol, with tol the integrator's declared tolerance,
  required < 0.5 K. The 1 K mutant gap therefore separates.
- The hot-wall arm is unchanged: trace 323.8257 K < 333.15 K, while the hot-wall mutant's 306.15 K is below the
  trace.

**GF-55 verdict table (R6-cod_1-07).** Verdicts are listed as (`recharge`, `melts`, `refreezes`). The thresholds
are f_min = x_min = 0.9, T_return = 22 °C and a 33 °C melt-test temperature.
- (i) Defect → fail. PD-155 replaces `melts` with "melting onset above 34 °C":
  - A: onset 37 ≥ 22, 39 > 34, and rest fraction 0.999999999999906 ≥ 0.9, so A becomes a positive control;
  - B: 27 > 34 is false, so B fails;
  - the positive-control set is {A} ≠ the sealed {B}, so PD-155 is caught.
  - Before the fix, A's `refreezes` was undeclared. Its joint verdict under PD-155 was `Indeterminate` and "passes
    A" was not computable.
  - A second defect: an evaluator that takes A's in-use state, which never melted, as the hold's initial state. That
    departs from the sealed fully melted basis, which the fixture now fixes.
- (ii) Honest → pass:
  - A = (pass, fail at 0 < 0.9, pass at 1.000);
  - B = (pass at 24 ≥ 22, pass at 1 ≥ 0.9, pass at 1.000);
  - C = (pass, pass, fail at 0.6066860695 < 0.9);
  - the positive-control set is {B};
  - `melts` is failed by the requirement-passing A, and `refreezes` by the requirement-passing C;
  - G-GYM-50's predicate holds.
- (iii) Rule: every (card, clause) verdict equals the sealed table. The nearest margins to 0.9 are 0.293 for C's rest
  fraction and 0.1 for A's and B's rest fractions. Neither is sensitive to rounding.

**G-RUNG-62 measured discrimination (R6-cod_1-08).**
- (i) Defect → not a pass:
  - Setup: the modulus-only provider `tack = 10 G′`, a 0.03 matching tolerance, B = 0.30, E = 0.05, tol_c = 0.05.
  - The only eligible pair has G′ = 0.99/1.01 and measured |Δ| = 0.20.
  - 0.20 ≤ 0.30 + 0.05 = 0.35, so no pair separates and the arm is `Indeterminate`. The old rule gave a pass.
  - With a separating pair at Δ = 0.60, any modulus-only prediction (|Δ_pred| ≤ 0.30) misses by ≥ 0.30 > 0.05, so
    the arm fails.
  - With tol_c = 0.10 and Δ = 0.36, the threshold is 0.40, so the pair is `Indeterminate`. The reviewer's rule would
    have passed the null there.
- (ii) Honest → pass: a surface-aware provider predicts 0.58 on the separating pair (0.60 > 0.35). The miss is
  0.02 ≤ 0.05 and the sign agrees.
- (iii) Rule:
  - A pair separates iff |Δ_meas| > B + max(tol_c, E).
  - If no eligible pair separates, the arm is `Indeterminate`.
  - Otherwise the arm passes iff every eligible pair has |Δ_pred − Δ_meas| ≤ tol_c, with the signs agreeing wherever
    |Δ_meas| > E.
  - B, tol_c, E and the matching tolerance are all sealed before the holdout opens.

**CG0-80 PD-180 (R6-cod_1-09) and BD-145's matching clause.**
- (i) Defect → fail: a loss-sign arm evaluated only on 0.3/0.7/1.5 rad/s, or one that never flags, passes PD-180
  there (minimum 0.1286 > 0). The sealed 13 rad/s grid point gives G″ = −0.1067461 < 0, so (i) must report
  `passivity-violation` on its own. A broken (i) is no longer hidden behind (ii)'s weight failure.
- (ii) Honest → pass:
  - a positive-weight Prony spectrum and the low-loss plateau pass (i) and (ii), since G″ > 0 at every ω;
  - PD-130 passes (i), since 2ω/(1 + 4ω²) > 0;
  - PD-180 passes KK with residual ≤ 5e-15.
- (iii) Rules, each recorded separately:
  - (i) fails iff the minimum of G″ over the sealed grid is < 0. The margin is 0.107, far above floating-point
    error.
  - (ii) fails iff any E_i < 0.
  - KK passes iff the residual is ≤ 1e-10·max|G*|.

## 4. Counts affected (for the consolidation pass)

- New IDs (G, KILL, OPEN, INV, BET, PD, GF, ADR, BD): **none**. The J-STAT2 blocks (430–449, PD-390–394, GF-62–66,
  ADR-135–137) are unused.
- No gate, kill, PD, GF or bead was added or removed. The register counts and the §50 and §56 row counts are
  unchanged.
- Changed rows:
  - §37.5 G-WEDGE-05 row 2;
  - §54.7 Acceptance;
  - §20A.6 GF-41;
  - §38.5 GF-55 paragraph;
  - §16.9 G-RUNG-62;
  - §50.2 G-RUNG-62†;
  - §56.6 debond M3–M4 row;
  - §48.3 CG0-80;
  - BD-302 and BD-145 (`Done when` text only, no edges).
- Bead checker after the bead-cell edits: `python3 -I planning/tools/check_beads_dag.py
  COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` gives `ALL OK`, exit=0.

## 5. Cross-integrator notes

- **J-EPI (R6-cc_6-02).**
  - The M5 rows cite only §9.7 and G-DUR-80 (e). They name no refusal code, so the NOT-QUALIFIED / SERVICE-LIFE
    split needs no edit there.
  - G-DUR-80 (a)/(e), BD-504, §38.7, §39.10, INV-DUR-80 and App. K were not touched.
- **J-EPI (R6-cc_6-04).**
  - The G-RUNG-60 home-row label (§20.4) was not touched.
  - The CG0-80 cell and BD-145 now state PD-180's two separate failures. They are consistent with "CG0-10 causality,
    CG0-80 passivity".
- **J-STAT1 (§20A.6).**
  - Only the GF-41 row in §20A.6's known-answer table and BD-302's GF-41 clause were edited.
  - BD-302's dependency column and the route-statistics text (G-RUNG-40/140, BD-306/307/309) were not touched.
- **J-DEL.** R6-agy_1 names a BD-302 → BD-306 edge. My BD-302 edit is in the `Done when` cell only.
- **No-edit residue checks.**
  - §16.9's "Gates." bullet ("on measured pairs under sealed tolerances, `Indeterminate` when none separates") is
    consistent with the new separation definition.
  - The App. K rows for PD-180, GF-41 and GF-55 remain accurate.
  - The G-GYM-50 rows ("GF-55 cards A, B and C give their stated verdicts") are now fully determined.

PASS R6-FIX J-STAT2 DONE

## Final re-verification

This check ran after all four integrators had finished. It was read-only: `$TMPDIR/J-STAT2/reverify.py` was run with
`python3 -I` on `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, which now has 15,286 lines. For each edited region the
script checked three things:
- the full final new text occurs exactly once;
- it sits in the expected row;
- every replaced text, including the intermediate wraps of the GF-55 edit and the pre-tolerance GF-41 wording, is
  absent.

**Edits checked: 11 regions** (13 Edit calls: GF-41's known answer took a follow-up tolerance clause, and GF-55
took a rewrap).

| # | Region | Line now | Result |
|---|---|---|---|
| E1 | §37.5 G-WEDGE-05 row 2 | 7275 | new ×1; old ×0 |
| E2 | §54.7 Acceptance | 11384 | new ×1; old ×0 |
| E3 | §20A.6 GF-41 derivation | 3925 | new ×1; old ×0 |
| E4 | §20A.6 GF-41 capacity-and-work known answer, with the < 0.5 K tolerance | 3925 | new ×1; both old forms ×0 |
| E5 | BD-302 GF-41 clause | 12409 | new ×1; old ×0 |
| E6 | §38.5 GF-55 card A and assay basis | 7536 | new ×1; the four old fragments ×0 |
| E7 | §16.9 G-RUNG-62 home row | 3210 | new ×1; both old fragments ×0 |
| E8 | §50.2 G-RUNG-62† row | 10686 | new ×1; both old fragments ×0 |
| E9 | §56.6 debond M3–M4 row | 12465 | new ×1; old ×0 |
| E10 | §48.3 CG0-80 PD-180 cell | 10033 | new ×1; old ×0 |
| E11 | BD-145 PD-180 clause | 12347 | new ×1; old ×0 |

- **Reapplied: none.** No edit was missing or partly overwritten.
- The bead checker on the final plan exits 0.
- The J-DEL tool-file check (`check_beads_dag.py`, `plan_beads_parse.py`) belongs to J-DEL. J-STAT2 never edited
  those files.

PASS R6-FIX J-STAT2 REVERIFIED
