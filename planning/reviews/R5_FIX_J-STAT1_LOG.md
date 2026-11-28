# R5 fix integration log: J-STAT1 (claim authority, selection and decision statistics)

Integrator: J-STAT1 (cc_1, Claude). Brief: `R5_FIX_INTEGRATION_BRIEF.md`, Partition row J-STAT1 and reconciliation
rules 1, 2, 3 (and rule 8's note that J-STAT1 changes KILL-RUNG-40's wording). Plan at start: byte-identical to
`snapshots/PLAN_R4.md` (SHA-256 `147cb27f8dfdc77c…`). All edits are targeted exact-string Edit-tool replacements;
other integrators edited concurrently, so every region was located by content. Scratch and recomputation scripts:
`$TMPDIR/J-STAT1/` (`verify1.py`, `verify_pd121.py`, `verify_c141.py`).

## 1. Dispositions

| Finding | Sev. | Disposition | Plan sections changed | New IDs | Note |
|---|---|---|---|---|---|
| R5-cod_1-01 | High | Applied with correction | §20A.6 (G-RUNG-40 design, G-RUNG-140 design, KILL-RUNG-40 paragraph); §20A.7 G-RUNG-140 and KILL-RUNG-40 rows; §50.2 G-RUNG-40 and G-RUNG-140 rows; §51.0 value-kill list; §51.1 KILL-RUNG-40 trigger and fallback; §2 BET-40; §56.6 M3 G-RUNG-140 row | none | Endpoint authority now comes only from a sealed endpoint-risk predicate through GR-8 (GR-2 / GR-3 / K-PROMO); CRPS against the baselines is the `UtilityComparison`. Extended to G-RUNG-40's per-observable slot grants (§12.5) under rule 1; see §2 |
| R5-cod_1-02 | High | Applied with correction | §20A.6 (G-RUNG-140 attribution control; new "one seal before any shared outcome" paragraph); §50.2 G-GYM-40 (timing and arm (r)); §54.15 coupled-decision paragraph; §2 BET-49; §54.12 month-9 row; §56.6 M3 rows (G-RUNG-140, G-GYM-40 arm (r)); BD-306, BD-307, BD-309 | none | One design chosen: a joint seal of every analysis scored on shared clusters, recorded by BD-306 and checked by BD-307, with ineligibility (untouched disjoint clusters or unmeasured) if violated. Retrospective assay counts need a complete sealed panel. Attribution gap restated as a paired controlled substitution |
| R5-cod_1-03 | High | Applied with correction | §6.9 G-CLM-71; §50.2 G-CLM-71†; BD-451; §27.4 arm (d); §50.2 G-GYM-08; BD-162 | none | PD-121 law fixed (iid Gaussian truth, independent error); deterministic marginal-only-grant refusal plus a 400-frame OC envelope (≤ 5 passing frames). PD-120 moved to its own sealed 100-candidate panel with one island pick and losses under both objectives |
| R5-cod_1-05 | Medium | Applied with correction | §20A.6 (G-RUNG-40 design: cluster floor under multiplicity; synthetic-arm paragraph; G-RUNG-140 synthetic controls); §50.2 G-RUNG-40 and G-RUNG-140; BD-306; BD-505 | none | One sealed decision function scores the synthetic and measured route arms and G-RUNG-140; G-RUNG-140 synthetic arm has scored honest and two mutant outcomes; BD-505's planted arm separated at 0.05 |
| R5-cod_1-06 | Medium | Applied with correction | §9.7 struct (`bank` field, `model_set` comment) and new "conforming prognosis" paragraph; INV-DUR-80; G-DUR-80 (§9.8 and §50.2); KILL-WEDGE-05 (§51.1); claims-registry rule 14 (§49.3); BD-504; §4.3 anti-goal 6; §36.7 | none | Model set resolved from a sealed, hash-chained mechanism bank independent of the payload, in the passport, rule-14 and renderer paths; mutation test for simultaneous payload omission |
| R5-cc_5-01 | Medium | Applied with correction | §15.4 "If killed"; §51.1 KILL-RUNG-01 fallback; §54.10 KILL-RUNG-01 row; §40.3 month-9 and month-12 rows; §40.5 KILL-WEDGE-12; §51.1 KILL-WEDGE-12; §51.0 list; residue in §2 BET-01, BET-08, §39.9 BET-08, §5 NS-02 TARGET line | none | Both kills reworded as utility kills; KILL-WEDGE-12 fallback corrected so a standing GR-2 grant still answers; see §2 |
| R5-cc_5-07 | Low | Applied with correction | §38.7, §39.8 example, §39.10, §29.6, App. K FCHEM-DUR-SERVICE-LIFE rows; residue in §23.3 PROT-AGE rows (service equivalence, radiant dose) | none | Trigger is "any field-time or service-life statement other than a conforming `ConditionalPrognosis`", merged with rule 3 and R5-cod_1-06's bank binding |

Totals: 7 findings; 0 Applied as proposed, 7 Applied with correction, 0 Rejected, 0 Merged (R5-cc_5-07 and R5-cod_1-06
were integrated as one concept under rule 3, each keeping its own disposition).

## 2. Verification and corrections, with evidence

**R5-cod_1-01 (rule 1).** Verified: G-RUNG-140's pass predicate ("beats, per endpoint by CRPS, the formulation-only
baseline, R∅ and NULL-0") was declared to be the pipeline's `EndpointValidation`, contradicting GR-8 (which requires
a GR-2 / GR-3 record or a K-PROMO receipt) and §12.5 item 2b. Counterexamples recomputed (`verify1.py`): a point
forecast's CRPS is its absolute error, so error 1 beats references at error 2 while failing a 0.1 requirement 10×,
and error 0.05 loses to a null at 0.01 while meeting it. Corrections and extensions to the proposed diff:
- The same defect sat in G-RUNG-40: "CRPS beats the formulation-only baseline …" with failure "the slot stays SeedPrior"
  made slot admission depend on a utility comparison. Rule 1 names KILL-RUNG-40 (both arms), so §20A.6, §50.2
  G-RUNG-40, §51.1 KILL-RUNG-40 and BET-40 now state that the comparison is the `UtilityComparison` and that SRP slot
  grants come only from §12.5 / G-RUNG-06 admission. A slot without its own admission still stays SeedPrior.
- G-RUNG-140's failure column now separates the two misses: a risk-predicate miss gives no `EndpointValidation`
  (NL-07 stands); a utility miss fires KILL-RUNG-40's endpoint arm, a utility kill that leaves a risk-earned grant
  in force. KILL-RUNG-40's trigger now reads "G-RUNG-140's utility record". KILL-RUNG-40 was added to §51.0's list.
- The reviewer's K-PROMO point ("an unwitnessed score cannot substitute for K-PROMO") is stated explicitly.

**R5-cod_1-02 (rule 2).** Verified: BD-307 (G-RUNG-40 scoring, month 12) and BD-309 (G-GYM-40 design, month 12)
had no ordering, and the R4 text sealed only the SRP predictions before state access. In a world whose product
outcome equals the state, opening state outcomes opens the product answer. Verified the assay-count gap: two logged
histories that agree on assays actually run can disagree on one a new policy requests. Verified the attribution claim
is wrong: with compensating biases (downstream law +1, SRP state −1) the predicted-state chain can beat the
measured-state chain, so the difference is not "SRP's share of the error". Design chosen: the **joint seal**
(not disjoint clusters, which would need ≥ 10 route clusters for G-RUNG-40 plus G-RUNG-140).
- **Correction 1 (bead graph).** I first added BD-307 → BD-309, moving BD-307 below BD-309. `check_beads_dag.py`
  then failed (`FAIL draws-on drift`: WP-40 newly draws on WP-41) and the §55.1 SCC grew from 35 to 37 WPs. I
  reverted the edge and the row move. The arm (r) seal for shared clusters now sits in BD-306 (month 9, already
  upstream of BD-307), with G-RUNG-140's design. That matches R4's stated intent ("arm (r)'s selection is sealed
  with the chain's predictions"). BD-309 adopts that design for shared clusters or names untouched disjoint ones.
  Net bead-graph change: none (257 beads, 667 edges).
- **Correction 2 (sequencing).** The proposed text sealed "the SRP fit, downstream laws and predictions" without saying
  who seals them. BD-302 (`fchem-process`) depends on BD-306, so BD-306 cannot seal SRP predictions or a pipeline
  digest at month 9. Now BD-306 seals the designs; the SRP predictions and G-RUNG-140's product-prediction pipeline
  digest are sealed before BD-307 opens any shared outcome, and BD-307 checks every seal first. A missing seal
  makes the cluster ineligible for the analysis whose seal was missing.
- Added a negative control to BD-309: a logged-history assay comparison missing a requested assay refuses as
  unidentified.

**R5-cod_1-03.** All numbers reproduce (`verify1.py`, `verify_pd121.py`):
- the Gaussian-law per-frame probability of ≥ 34/37 is 0.0041004 by quadrature over the Beta(38, 99,963) order
  statistic, with selected per-unit success 0.725182;
- Monte Carlo gave 10/1,200 Gaussian frames passing (the reviewer had 9/1,200);
- the three-point truth (−10, 0, 10 at 0.005/0.99/0.005, SD 1) passes in 297/300 frames (the reviewer had
  1,192/1,200), which confirms that "truth SD 1" does not fix the law;
- the envelope of ≤ 5 of 400 is met with probability 0.99335 (≤ 4: 0.97432; ≤ 6: 0.99851);
- for PD-120, 0.99²⁰ = 0.8179, so most 20-candidate campaigns hold no island.

Corrections:
- The envelope is stated as an exact-count `StochasticOperatingCharacteristic` gate registered in-crate. I did not
  add BD-451 → BD-505 (the OC driver), because that would add a WP-05 → WP-28 draws-on edge, the same §55.1 drift as
  above.
- The deterministic arm is the marginal-only grant refusal, as the reviewer suggested.
- A mutant that scores the picks as if unselected fails the envelope (it passes about every frame, at the
  random-holdout rate 0.9999967).
- PD-120's loss gap and assay cost are sealed with the panel rather than fixed numerically. The arm is decidable
  once sealed, and the mutant fails whenever the gap exceeds the cost.

**R5-cod_1-05.** Recomputed (`verify1.py`):
- P(Bin(200, 0.05) ≤ 17/18) = 0.9879/0.9942;
- P(Bin(200, 0.8) < 146/147) = 0.0065667/0.0102846;
- the raw-win null P(Bin(200, 0.5) ≤ 18) = 1.28e-35;
- the minimum all-wins cluster count is 5/6/7 at k = 1/3/6 under per-test α/k;
- BD-505 at the 11-of-500 cutoff: honest 0.01 accepted with probability 0.994792, 0.03 with 0.180722, 0.0101 with
  0.994383 (no separation), 0.05 with 0.001144;
- the power-0.8 detector passes the ≥ 170 cut with probability 0.043022.

Corrections and additions:
- The multiplicity floor for the cluster count (from the review's analysis; its diff omitted it) is now in §20A.6.
- A planted raw-loss-win statistic is a negative control in BD-306: it fails the null envelope at about 100 of 200
  worlds.
- The null bound is stated at the assigned α (18 at α = 0.05).

**R5-cod_1-06 (rule 3).** Verified: the exemption named "every registered alternative", but rule 14, the renderer lint
and BD-504 checked only the payload's own `model_set`, so dropping a channel from both the payload and the
caller's list passed. C141 numbers reproduce (`verify_c141.py`): 49.83× and 332.13× at E₂ = 60 and 35 kJ/mol,
apparent Ea 124.0 and 126.1 kJ/mol.

Corrections:
- I defined a **conforming** prognosis in §9.7 instead of the brief's "qualified prognosis": the plan reserves
  "qualified" for decision-grade claims, which a prognosis never is (INV-DUR-02, INV-DUR-80).
- I added the bank's registry semantics. The bank is a hash-chained row keyed by endpoint and stress-path family,
  registered before any citing prognosis and any scoring data. A prognosis sealed before an alternative was added
  stops conforming until re-issued, which is fail-closed.
- G-DUR-80 (d)'s one-channel world is registered with a one-channel bank, so its honest control is kept.

**R5-cc_5-01 (rule 1).** Verified the five residue lines and the scenario (a GR-2 `RankGrant` demoted by a K1 utility
miss).

Corrections:
- cc_5's KILL-WEDGE-12 text ("J-B's decision answers are measurement plans and refusals") would still override a
  standing GR-2 grant. It now reads "J-B questions that no standing grant answers get measurement plans and
  refusals".
- I swept residue the finding did not list: BET-01, BET-08 (§2 and §39.9), the NS-02 TARGET line, and §40.3's
  month-9 ("rungs stay Prior/Rank tooling", which caps an SR2 `ContrastGrant` at Rank) and month-12 rows.
- §40.3's month-6 row is left as is: SR1b is Rank-only by INV-RUNG-11, and the row already says a GR-2 Rank stands.

**R5-cc_5-07 (rule 3).** Verified the over-broad trigger at the four cited sites plus §29.6 ("years") and §23.3.

Correction: cc_5's wording ("any qualified field-time or bare … mapping") would let a conditioned but
non-conforming prognosis, one missing a bank member, escape the refusal. Every site now reads "other than a
conforming `ConditionalPrognosis`: bare, offered as a qualified claim, or a prognosis whose model set misses its
sealed bank". §39.8's example text was applied as proposed.

## 3. Counts affected (for the consolidation pass)

- No new IDs minted. No register-count change: gates 252, kills 72, OPEN, PD, ADR and NL counts are all unchanged.
- Bead graph: 257 beads and 667 edges, unchanged. No row moved (the BD-307 move was reverted). The §55.1 SCC
  statement ("35 of the 41 WPs") is unchanged.
- §51.0's value-kill enumeration grew from 3 to 5 IDs (KILL-RUNG-40, KILL-WEDGE-12). It is a list, not a count.
- The plan's line count changed through added prose: §20A.6 gained about 30 lines, and §9.7 and §27.4 a few each.
  Recount at consolidation.
- Checkers after my last edit, run concurrently with other integrators:
  - `check_beads_dag.py`: `ALL OK`, projections 75/75;
  - `check_plan_ids.py`: beads 257, edges 667, unknown dependencies 0, cycles 0, topological violations 0;
  - `r3x_coverage.py`: 0 missing.

## 4. Cross-integrator notes

- **J-EPI (§39.4, owned).** Row 10 still reads "`FCHEM-DUR-SERVICE-LIFE` for any field time". Under rule 3 it should
  read "for any field time outside a conforming `ConditionalPrognosis` (§9.7)". I did not edit it.
- **J-DEL (§54.4, rule 8).** KILL-RUNG-40 is now explicitly a utility kill whose endpoint arm fires on G-RUNG-140's
  utility record. A §54.4 citation by ID and phase stays correct. G-RUNG-40's synthetic arm is now judged by the
  sealed decision function, and "§54.4 … G-RUNG-40's synthetic arm green (PD-220 and PD-221 refused)" stays correct.
- **J-DEL (bead checker).** Adding any bead edge across work packages (as BD-307 → BD-309 did) trips the draws-on
  check and changes the §55.1 SCC sentence. The checker caught it, which shows the WP-projection control bites.
- **J-STAT2.** No overlap. My §9.7 and §9.8 edits sit beside J-STAT2's §9.6 and G-WEDGE-06 rows (R5-cod_1-04) and do
  not touch them.
- **Not changed, by judgment.** §6.7's chain example cites "a whole-chain endpoint record … of the kind G-WEDGE-02 (1)
  runs" earning GR-8. GR-8 itself requires a GR-2 / GR-3 record or K-PROMO, and G-WEDGE-02 (1) ranks "beside"
  NULL-0/1/2, so it is not a utility-as-validity defect. App. K's G-RUNG-140 and KILL-RUNG-40 index rows stay
  accurate as summaries.

PASS R5-FIX J-STAT1 DONE

## 5. Final re-verification

Run after all four integrators had finished, with no other pane editing the plan. Every check was read-only and
compared content, not line numbers. Scripts are in `$TMPDIR/J-STAT1/`.

**Edits checked: 77**, which is every successful Edit-tool edit J-STAT1 made to the plan in this session, as
extracted from the session transcript. Three independent checks:

1. **Inventory check** (`reverify.py`).
   - Edit sites: 61. Distinguishing new strings: 94, each found exactly once.
   - Replaced R4 strings: 37, none found. A stale whole-file write would bring these back.
   - BD-307 appears in exactly one row, in its original order (BD-305, BD-307, BD-308, BD-309).
2. **Transcript check** (`reverify_transcript.py`, `inspect_edits.py`, `compose_check.py`). I composed all 77 edits
   in order, letting each later edit of mine rewrite the earlier text it touched. That left 75 fragments, and all
   75 are in the plan.
   - 64 edits are present verbatim.
   - 11 were changed only by my own later edits. Example: [67], the conforming-prognosis exemption, now carries
     [76]'s bank-registry sentence.
   - 1 is a deletion ([31], the BD-307 row move that I reverted), and its old text is absent.
   - 0 are lost.
3. **Old-text check** (`old_check.py`). For every one of the 77 edits that was not a pure insertion, the replaced
   text is absent (0 found).

**Reapplied: none.** No J-STAT1 edit was missing or partly overwritten, so I made no plan edit in this step.

**`planning/tools/check_beads_dag.py`.** J-STAT1 made no edits to it. The transcript shows no Edit on any file but
the plan, and I created this log with Write. Re-verifying that file falls to J-DEL; here it was only run as a
checker.

**Checkers on the final plan:**
- `check_beads_dag.py`: `ALL OK`; largest WP SCC 35.
- `check_plan_ids.py`: beads 257, edges 667, unknown dependencies 0, cycles 0, sinks not named elsewhere 0,
  topological violations 0.
- `r3x_coverage.py`: owner logs missing 0, entries with no disposition 0, entries with no R3X citation 0.

PASS R5-FIX J-STAT1 REVERIFIED
