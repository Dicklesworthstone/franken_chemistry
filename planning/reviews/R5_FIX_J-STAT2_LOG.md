# R5 fix integration log: J-STAT2 (science fixtures, durability and phase staging)

Integrator J-STAT2 (pane cc_2, Claude). Brief: `planning/reviews/R5_FIX_INTEGRATION_BRIEF.md`, Partition row J-STAT2
and reconciliation rule 4. Findings owned: R5-cod_1-04 (H), -07, -08, -09, -10; R5-cc_5-02, -15. Every finding was
read in full in its review file, checked against the current plan text (located by content, since other integrators
were editing at the same time) and recomputed where it makes a numerical claim. All plan edits were exact-string
replacements made with the Edit tool. No file was deleted.

Scratch work went in this session's scratchpad (`.../scratchpad/J-STAT2/gf54.py` plus inline `python3 -I` runs),
following the harness's scratch rule, not in `$TMPDIR`. Nothing was written to any sibling repository.

## 1. Dispositions

| Finding | Sev. | Disposition | Plan sections changed | New IDs | Note |
|---|---|---|---|---|---|
| R5-cod_1-04 | High | Applied with correction | Part 0 phase table (M5–M6 row); §9.6 count paragraph and the DUR4 v1 analysis paragraph (new **Computed** block); §9.8 G-DUR-04 row; §37.5 G-WEDGE-06 row 1; §50.2 G-DUR-04†; §50.4 G-WEDGE-06; §54.8 Goal; App. K G-WEDGE-06 | none | The exact binomial bound counts only independent units of the registered sampling law, so the lot is the unit when coupons share risk, unless a separately admitted CR-07 clustered-outcome law is registered. A design effect guides enrollment only. The multi-lot counterexample is added as a refused G-DUR-04 arm in both rows, with a lot-level honest control. M6 is relabelled the 36-month flagship claim, and the §54.8 Goal says shorter qualified horizons report at their own analysis dates |
| R5-cod_1-07 | Medium | Applied with correction | §20A.2 (adiabatic core sentence); §20A.6 GF-41; App. E.12 GF-54 ledger-4 arm; §48.5 CG2-02 (residue) | none | GF-41 now states C_min, Q_max (including dissipated work) and T_ref over every passive boundary, and is scoped to the 0-D temperature. GF-54 gets the prescribed similarity rear face, the 4.47e-6 J·m⁻² tail, "≈" for the rounded sum, and unrounded references for solver checks |
| R5-cod_1-08 | Medium | Applied with correction | §48.3 CG0-10 and CG0-80; BD-145; App. K PD-130; §9.8 G-DUR-60 row (residue); §50.2 G-DUR-60† and G-RUNG-61†; §54.9 module table (structural relaxation row); §16.9 G-RUNG-61 row; BD-400 | none | Rule 4 followed: CG0-80 records (i) loss sign and (ii) representation separately. PD-130 gets a stated loss-sign result and the status `no-prony-representation`, so no default CG0-80 pass. BD-404's arm (a) is at M2 and arms (b)–(d) at M3. G-RUNG-61's measured predicate is stated at M3 in its own §16.9 row |
| R5-cod_1-09 | Medium | Applied with correction | §16.9 Gates bullet and G-RUNG-62 row; §50.2 G-RUNG-62†; §56.6 M3–M4 debond row | none | Sealed synthetic equal-G′ pair with a computed contrast (Kendall ratio √2) that the zero-contrast mutant fails. Matching, contrast and combined-error tolerances are sealed before the holdout opens. Each eligible measured pair is scored. With no separating pair the arm is `Indeterminate`, never a pass |
| R5-cod_1-10 | Medium | Applied with correction | §31.3 PD-231 prose; BD-308; App. K PD-231; §48.5 CG2-06; §14.4 G-RUNG-63 row and BD-401 (residue); §50.2 G-GYM-41† and G-GYM-46†; §5 A02 example (narrative and TARGET); §28A.1 A02 and A08 rows; GOAL-43; NS-41; App. K PD-262 and PD-268 | none | Concrete failing values for all four plants. PD-262: the shortened-ray check stays as a necessary check only. A change without a certified minimum is never called "the smallest", and that is propagated to the summaries. PD-268: a certified enclosure over the joint support, with an interior-violation plant |
| R5-cc_5-02 | Medium | Applied with correction | §38.5 GF-55; App. K GF-55 | none | Every GF-55 verdict is now computable: fixture thresholds f_min = x_min = 0.9; A has a 37 °C onset; C carries GF-60's two populations, passes the onset and fails `refreezes` at 0.607 |
| R5-cc_5-15 | Low | Applied | §16.6 G-RUNG-04 row; §50.2 G-RUNG-04† | none | CG0-80 listed beside CG0-10 in both rows, as reconciliation rule 4 requires |

Totals: 7 findings; 1 Applied, 6 Applied with correction, 0 Rejected, 0 Merged. No IDs minted (block 350–369,
PD-350–359, BD-635–639, ADR-126–128 and GF-62–66 unused).

## 2. Verification and corrections, with evidence

### R5-cod_1-04 (High): DUR4 sampling law and the M6 label

- **Problem confirmed.** §9.6 let the count calculation use "clusters by lot with a registered design effect", and
  named no exact analysis law for dependent outcomes. Five rows called G-WEDGE-06 "the earliest DUR4 claim", but
  §9.6 already allows a shorter-horizon DUR4 claim at any fully ascertained date.
- **Recomputed** (python3, scipy):
  - `0.95**12 = 0.540360`, `0.95**59 = 0.048495`, `1 − 0.05**(1/12) = beta.ppf(.95, 1, 12) = 0.220922`;
  - `1 − 0.05**(1/59) = 0.049508`.

  The counterexample holds: 59 coupons from 12 lots that share their lot's fate give zero failures with probability
  0.540 at a per-unit rate of 0.05, and a coupon-level binomial would certify the 0.049508 bound.
- **Corrections to the proposal.**
  - Its §9.6 line was a 150-character run-on and left the default open. The replacement states the default (the lot
    is the unit), the escape route (a separately admitted CR-07 clustered-outcome law with its own test and receipt)
    and the design effect's role (enrollment only).
  - Added the counterexample as a **Computed** block in the v1 analysis paragraph, which already says that cuts from
    one lot do not count independently.
  - Added the multi-lot arm to the §9.8 G-DUR-04 row too, which the proposal missed, so both rows agree.
  - Added a lot-level honest control to both rows: the same cohort analysed with the lot as the unit reports
    0.220922 and refuses at q_max = 0.05. The arm therefore tests that the analysis uses the right unit, and the
    mutant (a coupon binomial that accepts) fails it.
  - The §54.8 Goal says that a shorter-horizon claim is reported at its own frozen analysis date once its cohort is
    fully ascertained, citing §9.6. The proposal said "Report shorter qualified horizons at their own analysis dates".
- **Residue swept.** `earliest DUR4` now has zero hits. Line ~885 ("the earliest 36-month DUR4 claim in M6") is
  correct as written and was left. INV-DUR-05, the §10.5 row and ADR-017 say "independently enrolled units" or "the
  dependence model". They agree with the clarified rule and were left.

### R5-cod_1-07 (Medium): GF-41 and GF-54 hypotheses

- **GF-41 recomputed.** θ = T − T_b solves θ′ = (10/120)e^(−t/120) − θ/60 with θ(0) = −27, so
  θ = 10e^(−t/120) − 37e^(−t/60). The peak is at e^(−t/120) = 5/37, that is t = 120·ln(37/5) = 240.18 s, with
  θ = 25/37 K, so T_peak = 323.826 K. Bound: from the last crossing of T_ref every passive boundary term is a loss,
  and ∫C dT ≥ C_min(T_peak − T_ref), so T_peak ≤ T_ref + Q_max/C_min.
  - The reviewer is right that the bound needs a lower bound on C. Mass changes as CO₂ and blowing agent leave, so
    m·c_p,min is not one.
  - It also needs Q_max to cover every positive non-boundary heat, including dissipated work.
  - It bounds only the 0-D temperature.
- **Corrections to the GF-41 proposal.**
  - The proposed text dropped the plan's explanation that a hotter boundary is a source below T_b, and dropped the
    DERIVATION label. Both are kept.
  - The proposal wrote "Q_max/C_min = 10 K give T_peak = 323.826 K", which conflates the bound (333.15 K) with the
    trace's peak. The row now gives the closed-form trace, the peak time and both comparisons.
  - "For every route" was narrowed to "the lumped (0-D) energy balance of any route".
  - In §20A.2 the proposed half-sentence would have left "the lumped energy comparison in GF-41 bounds its peak
    temperature", where "its" referred to the spatial core. It was rewritten to bound the 0-D core temperature and to
    say that it is not a pointwise spatial bound.
- **GF-54 recomputed** (`gf54.py`: Brent root of the App. E.12 jump equation, quad on the similarity profiles,
  closed-form ierfc tails):

  | Quantity | 0 K | 4 K | 8 K |
  |---|---|---|---|
  | λ | 0.220016273 | 0.189133632 | 0.164309394 |
  | Surface heat at 300 s | | | 21,798.024312 |
  | Liquid ledger | | | 2,913.582865 |
  | Solid ledger, front to 10 mm | | | 3,054.153814 |
  | Latent ledger | | | 11,664.809840 |
  | Passed through the 10 mm plane | | | 4,165.477793 (19.109428%) |
  | Closure residual | | | 3.6e-12 |
  | Tail beyond 100 mm at 300 s | | 2.31e-6 J·m⁻² | 4.470e-6 J·m⁻² |

  - The rounded terms sum to 21,798.025, as the reviewer says.
  - The similarity value at the 100 mm face exceeds T_i by 2.24e-8 K at 300 s.
- **Corrections to the GF-54 proposal.**
  - The edit keeps the "≈" and the prescribed similarity rear face, and adds the unrounded ledgers, so a solver check
    compares each ledger with an unrounded reference.
  - It adds the 4 K tail and states that any other rear condition is a different problem with no GF-54 target.
  - Residue: CG2-02, the gate that runs GF-54, now names the unrounded comparison and the 100 mm similarity face.

### R5-cod_1-08 and R5-cc_5-15: passivity, causality and phase staging (reconciliation rule 4)

- **PD-130 recomputed.**
  - G″ = 2ω/(1 + 4ω²) > 0 for every ω > 0, with a maximum of 0.5 at ω = 0.5 rad/s.
  - KK residuals are −0.182, −0.333 and −0.208 at 0.3, 0.7 and 1.5 rad/s.
  - PD-180's G″ at 13 rad/s is −0.1067.
- **Correction to the proposal.** The proposal said PD-130's "mismatched moduli cannot claim a single-Prony
  representation". The stronger and exact statement is that every Prony series, with any number of modes and weights
  of either sign, satisfies KK (App. E.8). PD-130 fails KK, so no Prony series reproduces it. That is the stated
  reason for `no-prony-representation`.
- **Additions.**
  - Following the reviewer's own receipt (positive weights are sufficient for passivity), CG0-80 states that
    admissibility (E_i ≥ 0, τ_i > 0) implies G″ ≥ 0 at every ω. It is the only global passivity claim. A grid pass
    is evidence at the tested frequencies only.
  - A CG0-80 pass needs the loss-sign result and, wherever a representation is used or claimed, an admissible one.
  - PD-180 fails both results.
  - Residue fixed: BD-145 ("passes passivity") and App. K PD-130 ("passes CG0-80").
- **Staging.**
  - G-DUR-60 arm (a) is at M2 in BD-404 and arms (b)–(d) are at M3. This is applied to §50.2 and §54.9, and to the
    §9.8 G-DUR-60 row, which also said "fixture arms M3" and was not in the proposal.
  - G-RUNG-61's §50.2 phase now reads "M2 synthetic arms (BD-400); M3 measured arm (§56.6), scored for KILL-RUNG-61
    at the M4 exit".
  - Rule 4 asks that G-RUNG-61 sit at the phase of its measured predicate. Its §16.9 definition row had no measured
    predicate; only KILL-RUNG-61 and the §56.6 M3 row named it. The definition row now states the measured arm (M3:
    held-out size fraction and hold protocol on PROT-DSC-60 panels, decided by KILL-RUNG-61) beside the M2 synthetic
    arms. BD-400 says that its M2 Done-when covers the synthetic held-out arms and that the measured arm is the §56.6
    M3 row.
- **R5-cc_5-15.** Confirmed: BD-145 runs CG0-80, but neither G-RUNG-04 row listed it. Added to both.

### R5-cod_1-09 (Medium): the measured tack control

- **Problem confirmed.** "On at least one measured pair … agrees within the declared tolerance" is satisfied by a
  tack-by-modulus provider (contrast 0) on a pair whose measured contrast is 0 ± 0.2. The synthetic arm only
  required predicted tack to "differ", with no threshold.
- **Corrections to the proposal.**
  - The plan's verdict vocabulary is fs-evidence's `Compliant`, `NonCompliant` and `Indeterminate`, and has no
    "inconclusive" anywhere. The edit uses `Indeterminate`, says it is never a pass, and says that the lane then
    claims no measured equal-G′ surface-state discrimination.
  - "At least one pair" is replaced by "each eligible pair", which removes the freedom to pick a favourable pair.
  - The proposal said only "report error and direction". The pass predicate is kept: agreement within the sealed
    contrast tolerance, and the correct sign wherever the measured difference clears the sealed combined-error
    threshold.
  - The synthetic arm gets a computed known answer, so it is decidable. The Kendall flat punch gives
    F = √(8πa³E*w), so equal E* with w = 0.04 against 0.08 J·m⁻² gives a ratio of √2 = 1.414, and the
    zero-contrast mutant misses it far outside the 10⁻³ limit tolerance.
  - The "other test axes matched or adjusted as declared" condition from the reviewer's analysis is included.
- **Residue.** The §16.9 Gates bullet is updated. The PROT-TACK-60 panel rows still require "at least one
  equal-G′(1 Hz) pair". That is a panel-design minimum and is consistent, so it was left.

### R5-cod_1-10 (Medium): values that make the plants fail

- **PD-231.** numpy, k = diag(1, 1, 4), rotation by 45° about axis 2: the co-rotated n·k·n is 4.000 and the
  frame-only mutant gives 2.500. An isotropic k gives 1.000 in both cases, so it hides the defect.
  - Correction: the proposal replaced the existing invariant sentence. The edit keeps it and appends the concrete
    values.
  - The values were added to BD-308 and to App. K.
- **PD-230 (CG2-06).** Confirmed: a fallback fixture "from compounds of its own set" has no independently enumerated
  expected trace.
  - Correction: the proposal's "the card stays ungated" can be read as exempting the card from the gate, which would
    loosen the rule. It now says that CG2-06 is unmet and the card stays unadmitted, the wording G-RUNG-63's §50 row
    already uses.
  - Residue: the G-RUNG-63 §14.4 row and BD-401 now name the independent fixture.
- **PD-262 (G-GYM-41).** Verified: under x ≥ 1 or y ≥ 2 from (0, 0), the point (0, 2 − δ) is infeasible, so the
  edit (0, 2) passes the shortened-ray check, while (1, 0) has norm 1 and is the true minimum.
  - Correction: the proposal kept the ray check only "where monotonicity along the ray is known". The check is a
    sound necessary condition on every case, so it stays everywhere, labelled as never sufficient on its own.
  - Minimality is scored against a minimum that the battery certifies independently.
  - A change with no certified minimum, on the battery or in use, is reported as restoring and never as "the
    smallest". This was propagated as residue to the §5 A02 example (narrative and TARGET), the §28A.1 A02 row, GOAL-43,
    NS-41 and App. K PD-262.
  - BET-43 was left. Its "smallest restoring change … for a declared share of a planted infeasible battery" concerns
    battery cases with certified minima, so it is consistent.
- **PD-268 (G-GYM-46).** g(x) = (x − 0.5)² − 0.01 gives 0.24, 0.0525, 0.24 and −0.01 at x = 0, 0.25, 1 and 0.5. It
  passes at the nominal point and both corners and fails inside.
  - Applied: a certified enclosure over the declared joint support, or exhaustive evaluation of a finite support,
    never nominal or corner samples, plus the interior plant.
  - Residue: the §28A.1 A08 row and App. K PD-268. The K wording avoids "only at nominal … including endpoints",
    which would contradict itself.

### R5-cc_5-02 (Medium): GF-55's witnesses

- **Problem confirmed.** The requirement is onset ≥ T_return = 22 °C. Card C's 15 °C onset fails it, so C cannot be
  the requirement-passing card that fails `refreezes` (G-GYM-50: "each counter is failed by some requirement-passing
  card"). Card A's onset was not given.
- **Corrections to the proposal.** The proposal ("its 1 µm majority … below x_min") left x_min and the fractions
  unstated, so the verdict could not be decided. The fixture now declares f_min = x_min = 0.9 as fixture values, not
  owner thresholds, and reuses GF-60's populations and closed-form survival law.
  - Card C has equal latent mass at 5 µm and 1 µm, with mean induction times of 60 s and 7,500 s. After the 1,800 s
    rest, 0.5 + 0.5·(1 − e^(−0.24)) = 0.606686 → 0.607 < 0.9 has crystallized. The 24 °C onset from the large
    capsules passes `recharge`.
  - Card B is a single 5 µm population: 1 − e^(−30) = 1.000.
  - Card A: 37 °C onset (passes `recharge`); melt fraction at 33 °C is 0 (fails `melts`).
  - Check: GF-60's 600 s value, 0.538419, reproduces with the same law.
- **Bead dependency.** The card values are declared from the closed form, so no population kernel runs. BD-103 (M1)
  gains no dependency on BD-400 (M2).
- **Index.** App. K GF-55 is updated.
- **Unchanged.** PD-155 (passes A, fails B) is unchanged and still holds.

### Checker runs (after all edits; results provisional while others edit)

- `python3 -I -B planning/tools/check_beads_dag.py COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` gives `ALL OK`.
  J-DEL's updated checker ran with its negative controls refused.
- `check_plan_ids.py`:
  - `defined=1708 referenced=1632 undefined=21 dup_in_K=0`;
  - `beads=257 edges=667 unknown_deps=[]`, `cycles=0`, `topo_order_violations=0`.

  The 21 undefined tokens are the known provenance references (AN-001, BET-1/2/7, G-FC-4, GF-1, NL-1/4/8,
  OPEN-GYM-1, OPEN-OWN-LAB, OPEN-OWN-RIDER, UA-1…9).
- `r3x_coverage.py`: `entries=99`, zero missing dispositions, zero missing plan citations.
- My bead edits (BD-145, BD-308, BD-400, BD-401) change only Done-when text. No dependency was added or removed.

## 3. Counts affected (for the consolidation pass)

- **No register counts change.** No gate, kill, OPEN, INV, BET, PD, GF, ADR or bead was added or removed.
- G-RUNG-04 now cites CG0-80, an existing §48 gate already counted in §50.0 and §48.14. No count changes.
- §56 is unchanged at 257 beads and 667 edges.
- **The plan's line count changed** (15,185 lines at my last check, with other integrators' edits included). My
  additions are about +25 wrapped prose lines (§9.6, §20A.2, §31.3, §38.5, App. E.12, §5) plus longer table rows.
  Consolidation recounts.

## 4. Cross-integrator notes

1. **Concurrent-write loss (important for every integrator).**
   - One of my applied edits (the §5 A02 TARGET sentence) silently disappeared from the file after a later
     concurrent write by another pane. I re-read the region and reapplied it.
   - A second edit (the §16.9 Gates bullet) failed with a write-verification size mismatch and was retried.
   - At the end I checked 51 distinguishing strings from my edits, and each occurs exactly once.

   Every integrator should re-verify its own edits by content before declaring done, and consolidation should diff
   the final plan against each log.
2. **§54.4 and §54.5 milestone blocks** (J-DEL owns §54.4 under R5-cc_5-09). Neither block names G-DUR-60 arm (a)
   (BD-404, M2) or G-RUNG-61's M2 synthetic arms by ID. G-RUNG-61's M2 arm is covered through G-WEDGE-02 row 2
   (GF-60, or BD-400's shelved form), and BD-404 is not a BD-180 dependency, so nothing blocks. If consolidation
   wants every staged arm cited by ID and phase in §54, these are the two candidates. I did not edit §54.4.
3. **Rule 4 is complete in my scope:**
   - G-RUNG-04 lists CG0-80 beside CG0-10;
   - PD-130 has a stated loss-sign result and a representation status separate from its Prony admissibility, and
     gets no default CG0-80 pass;
   - arm (a) is at M2 in BD-404 and the rest at M3;
   - G-RUNG-61's measured predicate is stated at M3.

   No other integrator's finding touches CG0-10, CG0-80, BD-145, BD-400 or BD-404.
4. **PROT-TACK-60 panel rows** (§23 protocol table and the §38 or §39 protocol list) still say "at least one
   equal-G′(1 Hz) pair". That is a panel minimum, consistent with G-RUNG-62's "each eligible pair". No edit.
5. **No conflict found** with J-STAT1's or J-EPI's rows. The rows I touched in Part 0 (the M5–M6 phase row, GOAL-43
   and NS-41) are not among J-EPI's rule-9 rows.

PASS R5-FIX J-STAT2 DONE

## 5. Final re-verification

Run after all four R5 integrators had finished and no other pane was editing the plan. It was read-only first.

**Method.** The script `.../scratchpad/J-STAT2/reverify.py` lists every J-STAT2 edit site with the full final text I
wrote there; for a site edited more than once, that is the composite final text. For each site it checks two things:
- the full new text occurs in the plan exactly once, so a partial overwrite anywhere in the replacement fails;
- a distinguishing fragment of the replaced text occurs zero times, so a stale write that reintroduced the old
  wording fails.

This is stricter than the end-of-pass check in §4 item 1. That check used 51 short substrings; this one compares the
whole replacement text of each of the 49 edit sites.

**Result.**
- **49 edit sites checked; 49 intact; 0 missing; 0 partly overwritten; 0 with old text restored.**
  - Sites: E01–E09 (R5-cod_1-04), E10–E13 (-07), E14–E25 (-08 and R5-cc_5-15), E26–E30 (-09), E31–E43 and E46–E49
    (-10 with residue), E44–E45 (R5-cc_5-02).
  - That includes the §5 A02 TARGET sentence (E37), the edit lost and reapplied during the pass, and the §16.9 Gates
    bullet (E30), which was retried after a write-verification failure. Both are present once.
- **Edits reapplied: none.**
- **One wrap correction.** The check found one overlong line (198 characters) inside my own GF-55 text (§38.5, E44).
  It was left by my last rewrap during the pass, not by another pane. I re-read the region and re-wrapped it with one
  exact-string Edit that only replaces a space with a line break, so no wording changed. The re-run then gave 49 of 49
  intact. No other multi-line edit has a line over 118 characters.
- **`planning/tools/check_beads_dag.py`.** J-STAT2 never edited it. Its working-tree change belongs to J-DEL, which
  verifies it.

**Checkers after re-verification.**
- `check_beads_dag.py` gives `ALL OK`.
- `check_plan_ids.py`: `defined=1708 referenced=1632 undefined=21 dup_in_K=0`; `beads=257 edges=667
  unknown_deps=[]`, `cycles=0`, `topo_order_violations=0`. The 21 undefined tokens are the known provenance
  references.
- `r3x_coverage.py`: zero entries without a disposition, zero without a plan citation.
- The plan is 15,203 lines.

PASS R5-FIX J-STAT2 REVERIFIED
