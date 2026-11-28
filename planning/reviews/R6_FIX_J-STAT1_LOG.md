# R6 fix log: J-STAT1 (selection, seals and route→product statistics)

Integrator J-STAT1 (pane cc_2, Claude). Findings owned: R6-cod_1-01 (H), -02 (H), -03 (H), -04 (M), from
`planning/reviews/R6_cod_1.md`, under reconciliation rules 5 and 8 of `R6_FIX_INTEGRATION_BRIEF.md`. Every plan edit
was a targeted Edit-tool string replacement, re-read by content before it was made and checked by content after
(each of the 25 inserted phrases occurs exactly once). Recomputations are in `$TMPDIR/J-STAT1/calc.py`,
`$TMPDIR/J-STAT1/seal_receipt.py` and `$TMPDIR/J-STAT1/anc.py` (read-only over the plan; python3 -I).

## 1. Dispositions

| Finding | Severity | Disposition | Plan sections changed | New IDs minted | Note |
|---|---|---|---|---|---|
| R6-cod_1-01 | High | Applied with correction | §27.4 (G-GYM-08 paragraph, arm (d)); §50.2 G-GYM-08 row; §56.5 BD-162 | none | The panel now fixes y, ŷ, the loss and the assay cost, so both objectives have a computed gap. Arm (d) is exact, not seeded. The policy under test has an explicit pass rule that covers both the assay branch and the label branch. |
| R6-cod_1-02 | High | Applied with correction | §20A.6 (joint seal paragraph); §54.15 (coupled-decision paragraph, family date only); §50.2 G-GYM-40 row; §56.5 BD-306, BD-307, BD-309; §56.6 M3 G-GYM-40 (r) row | none | When clusters are shared, the family is chosen at month 9 (BD-306) and BD-309 adopts it by digest. The seal now lists arm (r)'s complete design. Derived scores count as openings. BD-307's check has a planted control. No edge changes. |
| R6-cod_1-03 | High | Applied with correction | §20A.6 (G-RUNG-140 synthetic arm); §50.2 G-RUNG-140 row (predicate and phase cells); §56.5 BD-306, BD-459 | none | The swap is now sealed to reverse the registered statistic, with a computed GR-2 rank fixture. Both directions of the receipt boundary moved to BD-459's existing test-only grant path. No edges added. |
| R6-cod_1-04 | Medium | Applied with correction | §20A.6 (G-RUNG-40 synthetic arm; final sentence of the seal paragraph); §50.2 G-RUNG-40 row; §56.5 BD-306 | none | The null cutoff now follows the assigned α. A fixed vector checks the α wiring. The decision function is sealed in both branches. The route-null law is sealed as symmetric and continuous. |

## 2. Corrections to the proposed fixes, with evidence

**R6-cod_1-01.** The defect is confirmed. In the reviewer's counterexample (island utility −0.5, others 0,
requirement utility ≥ −1), the island's verdict is "met" in truth, so the mutant has no false resolved cell. The
decision gap, 0.5, exceeds the assay cost, so the R5 text is satisfied while the characterization side of the control
cannot fail (calc.py). The label branch gave the honest policy no score at all. I made three corrections to the
proposed text:
- *Loss arithmetic.* The proposal charged "regret 1" for deploying the island, but with y_island = −1 and
  y_best = 1 the regret is 2. I sealed decision loss as the best true y minus the deployed true y, plus assay cost:
  the mutant scores 2.0, the assay control 0.1, and the gap is 1.9 (calc.py).
- *The second pick.* Under NL-71, the proposal's "known best alternative" would itself become an uncovered
  `OptimizerSelected` pick once the island is assayed, so the control's second step was undefined. That candidate is
  now *already measured* at y = 1, and the island is the control's only uncovered pick.
- *Resolved requirements and the pass rule.* The three resolved requirements are stated as met by every candidate,
  so arm (b)'s dominance rule cannot interfere. The proposal kept the live label branch without saying how the policy
  under test is judged. The plan now states the rule (§3, D1).

I kept 0.99²⁰ = 0.8179069 (recomputed).

**R6-cod_1-02.** Both defects are confirmed:
- *Family date.* §54.15 said "chosen at month 12 (BD-309)", while §20A.6 and §50.2 G-GYM-40 froze the shared-cluster
  design at month 9.
- *Seal fields and ordering.* The month-9 seal listed arm (r)'s family, policy, loss, stopping rule and analysis. It
  omitted the separate-components ablation, costs, budgets, candidates and information sets, which BD-309 sealed only
  at month 12. `anc.py` shows that BD-307 is not an ancestor of BD-309. Their month-12 order was therefore
  unconstrained, and BD-309 could seal costs or the ablation after BD-307 opened shared outcomes.

Adoption by digest closes this without a new edge. Once the complete design is sealed at month 9, BD-309's order
relative to BD-307 no longer matters. I made two corrections to the proposal:
- The proposal introduced a new "cluster release record". I reused the plan's existing "opened" and "earliest
  recorded access" vocabulary rather than adding a record type.
- I shortened the proposal's five-line test to one sentence and put that test on BD-307, the bead that runs the check.

I also fixed residue the proposal did not list: the §50.2 G-GYM-40 shared-cluster clause and the §56.6 M3 row.

**R6-cod_1-03.** All three parts of the defect are confirmed:
- *Swap.* Exchanging (0, 1) and (2, 3) between two clusters keeps both orders (calc.py).
- *Dependencies.* `anc.py` shows that BD-306's 189 ancestors include neither BD-459 nor BD-157 (the test-only
  fingerprint) nor BD-302. BD-306 therefore could not run the receipt arm it claimed.
- *Refusal-only control.* That control passes under deny-all (seal_receipt.py).

Where the "needed dependency" comes from: a BD-306 → BD-459 edge would make WP-40 draw on WP-06, which §55.1 does not
list, so it would create draws-on drift. I put the two-sided receipt pair on BD-459 instead. BD-459 already depends
on BD-157, BD-450 and BD-452, so the dependency is satisfied by where the test sits.

I made three corrections to the proposal:
- The proposal wrote "p₀ = 0.8". I wrote "acceptable reversal risk 0.2" instead, to match GR-2's pair-reversal
  contract.
- The proposal covered only GR-2. I added one clause requiring any other registered predicate kind (GR-3 contrast,
  K-PROMO) to seal its swap together with the computed failing statistic.
- BD-459 is an M2 bead, not a month-9 one, so I added the phase note "receipt arms by the M2 exit (BD-459)" to the
  §50.2 G-RUNG-140 row.

**R6-cod_1-04.** Both defects are confirmed:
- *Cutoff.* BD-306 and the §50.2 G-RUNG-40 row hard-coded "18 at α = 0.05" against a decision function with an
  assigned α.
- *Registration.* BD-306 registered the decision function only inside "if a set exists", yet used it "in either
  case".

Recomputed, exact (calc.py):
- *99% upper cutoffs for Bin(200, α).* 18 at 0.05 (P ≤ 17 = 0.987910556, P ≤ 18 = 0.994176442), 8 at 0.05/3
  (0.980151 / 0.993167) and 5 at 0.05/6 (0.973048 / 0.992978).
- *Unadjusted-wiring mutant.* A function wired to 0.05 passes cutoff 18 with probability 0.994176 and cutoff 5 with
  probability 0.062342.
- *Honest function at 0.05/6.* It passes cutoff 5 with probability 0.992978.
- *Raw-loss-win mutant.* At p = 0.5 it passes cutoff 18 with probability 1.284e−35 and cutoff 5 with 1.619e−51.
- *Power bound.* At power 0.8 the lower bound is 146 (P < 146 = 0.006567, P < 147 = 0.010285).

I made two corrections to the proposal:
- The proposal's fixed vector assumed an exact sign rule. The plan now states the general form (a vector whose p-value
  under the sealed rule lies in (α, 0.05]) and keeps the sign-rule case as the instance. The control applies only
  where α < 0.05, because at α = 0.05 the two wirings coincide.
- I put the symmetric, continuous null in §20A.6, where the null law is defined, and BD-306 cites it.

I also fixed the §50.2 G-RUNG-40 row, which the proposal did not list.

## 3. Decidability statements

**D1. G-GYM-08 arm (d), the PD-120 selection arm (changed; §27.4, G-GYM-08, BD-162).**
- (i) *Defect.* The marginal-only mutant that stops on its uncovered top pick deploys the island (ŷ = 99). Its loss
  is 1 − (−1) + 0 = 2. Its unassayed "met" verdict on the island (true y = −1 < 0) is 1 false resolved cell, and it
  shows no label. It fails.
- (ii) *Honest.* The assay control pays 0.1, resolves the island as false and deploys the measured y = 1 candidate.
  Its loss is 0.1, with 0 false cells, and it passes. The labelled branch returns "exploratory: selection not covered"
  with the island's cell and the decision unresolved, and it also passes.
- (iii) *Rule.*
  - The scoring check asserts exactly that the mutant's loss minus the control's is 1.9 and that the false-cell
    counts are 1 and 0.
  - The policy under test passes if (loss ≤ 0.1 and 0 false cells) or (label present, island cell unresolved and no
    decision).
  - The mutant meets neither condition. The panel has no seeds, so no interval is involved.

**D2. §20A.6 joint-seal access check (new control, run by BD-307).**
- (i) *Defects.* Each of the following makes the cluster ineligible for arm (r):
  - a state outcome opened at seq 1 before the arm (r) seal at seq 2;
  - a product outcome opened at seq 1;
  - a derived score opened at seq 1;
  - a sealed digest d0 scored as d1 after an opening.

  A mutant implementing the R5 wording (state outcomes only, no digest) accepts three of these four (seal_receipt.py).
- (ii) *Honest.* Seal at seq 0, with no access before it and digest d0 = d0: the cluster is eligible, including when
  an access follows the seal.
- (iii) *Rule.* The cluster is eligible if and only if the seal's sequence number precedes the earliest recorded
  access of any kind (state, product or derived score) and the scored digest equals the sealed digest. The rule is
  deterministic.

**D3. G-RUNG-140 rank-swap fixture (changed; §20A.6, G-RUNG-140, BD-306).**
- (i) *Defect.* The mutant's predictions are swapped between adjacent clusters with true pairs alternating (0, 2) and
  (2, 0). It gets 0 of 40 orders correct, the tail is P(Bin(40, 0.8) ≥ 0) = 1 > α, and it fails. The old
  arbitrary-swap wording admits (0, 1)↔(2, 3), which keeps 2 of 2 orders, so that control could not fail.
- (ii) *Honest.* Predictions equal truth: 40 of 40 correct, tail 0.8⁴⁰ = 1.329228e−4 < 0.05/6 = 8.333e−3. It passes.
- (iii) *Rule.* Reject "reversal risk ≥ 0.2" if P(Bin(40, 0.8) ≥ correct) ≤ the allocated α. The smallest passing
  count is 38 (tail 0.007942); 37 gives 0.028462.

**D4. Receipt-boundary pair (moved from BD-306 to BD-459; changed).**
- (i) *Defects.*
  - Deny-all issues no receipt for a passing risk record with a utility miss, and fails case 1.
  - A utility-gated grant issues none for case 1 and issues one for a failed risk record with a utility win, and
    fails both cases.
- (ii) *Honest.* GR-8 issues a receipt if and only if the risk record passes: a receipt in case 1 and none in case 2.
  It passes.
- (iii) *Rule.* A receipt is present in case 1 and absent in case 2, under the test-only fingerprint (BD-157).

**D5. G-RUNG-40 route-null envelope at the assigned α (changed; §20A.6, G-RUNG-40, BD-306).**
- (i) *Defect.* A function wired to 0.05 under an assigned α of 0.05/6 rejects about Bin(200, 0.05) times. The cutoff
  of 5 catches it with probability 0.937658. The old cutoff of 18 caught it with only 0.005824; D6 catches it
  deterministically. The raw-loss-win mutant (p = 0.5 under the sealed symmetric, continuous null) passes cutoff 5
  with probability 1.6e−51.
- (ii) *Honest.* At 0.05/6, P(X ≤ 5) = 0.992978, which passes.
- (iii) *Rule.* The cutoff is the smallest c with P(Bin(200, α) ≤ c) ≥ 0.99: 18 at 0.05, 8 at 0.05/3, 5 at 0.05/6.

**D6. Fixed α-wiring vector (new; §20A.6, G-RUNG-40, BD-306).**
- (i) *Defect.* An exact sign rule wired at 0.05 rejects five all-positive clusters (p = 0.03125 ≤ 0.05) and fails.
- (ii) *Honest.* At 0.05/6 the same vector has 0.03125 > 0.008333, so the rule does not reject, and it passes.
- (iii) *Rule.* Pass if the sealed function does not reject a vector whose p-value under the sealed rule lies in
  (assigned α, 0.05]. The control applies only when the assigned α < 0.05; at 0.05 no wiring defect is possible.

**D7. BD-306's decision-function registration (changed: now in both branches).**
- (i) *Defect.* With no measured set, an unregistered decision function leaves "scored by that decision function"
  undefined. The synthetic arm cannot be scored, and the Done-when check fails.
- (ii) *Honest.* The sealed decision-function digest is present in both branches, and the synthetic arm is scorable.
- (iii) *Rule.* BD-306's record carries the sealed decision function, with its assigned α, whether or not a set
  exists.

The other G-GYM-08 arms (a)–(c), the 146/200 power floor, PD-220 and PD-221 are unchanged and not restated.

## 4. Counts affected (for the consolidation pass)

- I minted no new IDs: no gate, kill, OPEN, INV, BET, PD, GF, ADR, NL, bead or refusal code.
- I added and removed no bead edges, so §55.1 draws-on is unchanged.
- G-GYM-08 still has four arms, and arm (d) moved from seeded to exact.
- Planted controls: +2 (D2 seal access, D6 α wiring). I strengthened two (D3 swap, D4 receipt pair, which is now
  two-sided) and relocated one (D4, from BD-306 to BD-459).
- `python3 -I planning/tools/check_beads_dag.py COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` exited 0 (ALL OK, no
  draws-on mismatch). `check_plan_ids.py` reported 257 beads, 671 edges, 0 cycles, 0 unknown dependencies and 0
  topological violations. Its UNDEF UA-* lines were there before this pass.

## 5. Cross-integrator notes

- **J-EPI (rule 8).** In §54.15 I changed only the family-date sentence of the coupled-decision paragraph. The
  "Slot admissions" label is untouched and remains J-EPI's.
- **J-DEL.** No edges were added. BD-306 now names BD-459's receipt arms as a record, not as a dependency. If the
  checker ever models Done-when cross-citations, keep it that way: a BD-306 → BD-459 edge would need WP-06 in
  WP-40's draws-on list.
- **G-RUNG-140 phase.** The §50.2 G-RUNG-140 phase cell now reads "synthetic arm month 9, its receipt arms by the M2
  exit (BD-459)". The §54.12 Month 9 row needs no change, because the design seal and the scoring arm are still month
  9.
- **Line split.** In the §20A.6 synthetic-arm paragraph, the line "A split that puts runs of one route cluster…" was
  already over 118 characters. I split it only at the boundary of my own insertion.
- **Noted, not fixed (outside my findings).**
  - BD-309's opening clause ("One family … chosen and recorded") still reads like a month-12 choice. The later
    adoption-by-digest clause governs the shared branch.
  - Live threshold authority for G-RUNG-140 still needs M4 K-PROMO (OPEN-CLM-01), as the reviewer noted.

PASS R6-FIX J-STAT1 DONE

## Final re-verification

Done read-only, after all four integrators finished, against the final plan (15,286 lines). The script is
`$TMPDIR/J-STAT1/reverify.py` (python3 -I). It checks each J-STAT1 edit as one final region, so the three later
touch-ups count as part of the regions they refined: the two line splits (E11, E12) and the "BD-307's check" rename
(E08). The α-wiring generalization also counts in E12. For each region, the full new text must occur exactly once
and the replaced text must occur zero times. Where the old text is a prefix of the new (E15, E23), the absence check
includes the old trailing context.

**Result:** 23 regions checked from 27 Edit-tool calls, all present with no residue. No region was missing or partly
overwritten, so I reapplied nothing.

| Region | Location now | New text ×1 | Old text ×0 |
|---|---|---|---|
| E01 | §27.4 G-GYM-08 seeds clause | yes | yes |
| E02 | §27.4 arm (d) PD-120 panel | yes | yes |
| E03 | §50.2 G-GYM-08 seeds clause | yes | yes |
| E04 | §50.2 G-GYM-08 arm (d) | yes | yes |
| E05 | §56.5 BD-162 arm (d) | yes | yes |
| E06 | §56.5 BD-162 per-objective pass rule | yes | yes |
| E07 | §20A.6 joint seal: fields, family date, adoption by digest | yes | yes |
| E08 | §20A.6 joint seal: planted access control; decision function sealed in both branches | yes | yes |
| E09 | §54.15 family date | yes | yes |
| E10 | §50.2 G-GYM-40 shared-cluster clause | yes | yes |
| E11 | §20A.6 G-RUNG-40 synthetic arm: symmetric, continuous null | yes | yes |
| E12 | §20A.6 G-RUNG-40 synthetic arm: cutoff at the assigned α; fixed α-wiring vector | yes | yes |
| E13 | §20A.6 G-RUNG-140 synthetic arm: sealed swap, rank fixture, receipt pair | yes | yes |
| E14 | §50.2 G-RUNG-140 predicate cell | yes | yes |
| E15 | §50.2 G-RUNG-140 phase cell | yes | yes |
| E16 | §50.2 G-RUNG-40 null envelope | yes | yes |
| E17 | §56.5 BD-306 arm (r) complete design | yes | yes |
| E18 | §56.5 BD-306 decision function sealed in either case | yes | yes |
| E19 | §56.5 BD-306 envelope, α vector, rank fixture, receipt arms moved to BD-459 | yes | yes |
| E20 | §56.5 BD-307 seal check and planted control | yes | yes |
| E21 | §56.5 BD-309 adoption by digest | yes | yes |
| E22 | §56.5 BD-459 receipt-boundary pair | yes | yes |
| E23 | §56.6 M3 G-GYM-40 (r) row | yes | yes |

**Whole-plan residue sweep.** Each of the following old phrases occurs 0 times:
- "at most 18 of 200 route-null worlds"
- "swapped product endpoints fail"
- "after a failed risk predicate refuse"
- "chosen at month 12 (BD-309), rather than"
- "its decision family, selection policy and analysis are sealed"
- "charge regret 1"
- "that the +100 overprediction makes the top predicted pick"

**Tooling.** J-STAT1 edited neither `planning/tools/check_beads_dag.py` nor `planning/tools/plan_beads_parse.py`; that
check belongs to J-DEL. As a read-only sanity check, `python3 -I planning/tools/check_beads_dag.py
COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` on the final plan exits 0 (ALL OK, no draws-on mismatch).

PASS R6-FIX J-STAT1 REVERIFIED
