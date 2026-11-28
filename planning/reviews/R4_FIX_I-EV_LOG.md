# R4 fix integration: I-EV log

Integrator I-EV. My scope was the evidence contract, the operation-specific grants, prediction quality versus
incremental utility, and the refusal wording (Parts 0/I, §6–§10, §36, glossary, App. I/K). My findings were:
- R3XA-V1-01…18;
- R3XA-V2-01, V2-02, V2-11;
- R4-cc_4-01, cc_4-04, cc_4-07, cc_4-08;
- R3XA-V7-01.

I also handled five notes from I-DATA and one from I-RT.

Method:
- Every plan edit was made with the Edit tool, and each edit was located by content after a fresh grep or Read.
- Other integrators edited the plan concurrently. Their text was never reverted or reflowed, with one exception: a
  line that my own insertion pushed past about 118 characters was split at a sentence or clause boundary.
- Numbers were recomputed in python3 (scipy), using the scratch scripts `cnt.py`, `wrap.py` and `verify.py`.
- After my edits, `check_beads_dag.py` reports ALL OK. `check_plan_ids.py` reports 0 cycles, 0 unknown dependencies
  and 0 topological-order violations. Its UNDEF list (BET-1, NL-4, UA-1…9, among others) predates R4 and contains
  no ID of mine.

## 1. Dispositions

| Finding | Severity | Disposition | Plan sections changed | New IDs minted | Note |
|---|---|---|---|---|---|
| R3XA-V1-01 | Medium | Applied | §10.1 (`guarantee` field); §10.5; §6.9 G-CLM-05; §50.2 G-CLM-05†; G-WEDGE-04 row 4; §54.6 acceptance | — | G-CLM-05's M4 arm refuses `FCHEM-CLM-SELECTION-NOT-COVERED` (G-CLM-71). |
| R3XA-V1-02 | Medium | Applied | §27.4 (selection paragraph, arm (d)); §50.2 G-GYM-08; BD-162; App. K G-GYM-08 meaning | PD-120 | G-GYM-08 now has four arms. |
| R3XA-V1-03 | Low | Applied | §26.4 discard rule; §25.6 reasons ("selection not covered") | — | — |
| R3XA-V1-04 | Low | Applied | §6.9 G-CLM-71; §50.2 G-CLM-71† (residue); BD-451 | PD-121 | Numbers re-verified (§2, item 1). |
| R3XA-V1-05 | Medium | Applied | §6.7 chain example; §16.1 calibration bullet; BD-450 (GR-3 unit-test arm) | — | — |
| R3XA-V1-06 | Medium | Applied | §6.8 row 3; §12.3 (anchor paragraph, rewrapped) | — | §12.3 now reads "the downstream quantity holds only `PriorUse`", replacing "drops to SeedPrior". |
| R3XA-V1-07 | Medium | Applied | §37 (J-A) and §39.4 (J-B) table headers; §39.4 row 6 | — | — |
| R3XA-V1-08 | Medium | Applied | App. K FCHEM-CLM-PERMISSION-EXCEEDED; §7.6 use row; §29.6 CLM use cell | — | — |
| R3XA-V1-09 | Medium | Applied with correction | §29.4 (passport note, JSON); §56.0 e2e log line | — | Grant objects carry `basis` (§2, item 2). |
| R3XA-V1-10 | High | Applied with correction | §36 decision row; §7.4 NL-10; App. K NL-10; §36.8 Eligibility; G-DATA-97 (§36.8, §50.1) | — | Destination is separated from uses (§2, item 3). |
| R3XA-V1-11 | Medium | Applied | §18 rung table (SRM-MLIP); §18.3 Purpose; §18.3 Bans | — | — |
| R3XA-V1-12 | Low | Applied with correction | §6.0 rule 4; six "Ceiling" headers in §12 and §14–§17 | — | Uses §14–§17, not §14–§18; the §17.5 header is merged with V2-02 (§2, item 4). |
| R3XA-V1-13 | Medium | Applied with correction (rule 3) | §1.3 item 3; §1.4 pitch; Part VI intro (J-B bullet); §39.8 item 4; §39.12 | — | One wording everywhere (§2, item 5). |
| R3XA-V1-14 | Low | Applied | §2 J-A and J-B outputs; §3 GC example and TARGETs; §15 table; §9.7 sketch comment; INV-DUR-80; App. K rows; §7.3 digest; §48 lemma line | — | Also fixes the §7.3 digest's stale `permission` field (now `authority`, `grants`, `rung` and `dur`). |
| R3XA-V1-15 | Low | Applied | §6.4 IR-2; §6.9 G-CLM-70; §50.2 G-CLM-70† (residue); BD-450 | — | — |
| R3XA-V1-16 | Low | Applied | §6.7 (14.16 K); BD-452; §10.2 CRPS caveat and three-point law; §10.6 EP-13 paragraph; §10.4 EP-14 sentence; G-DATA-70 (§11 and §50.2); BD-456; BD-457 (residue) | — | All values recomputed (§2, item 1). |
| R3XA-V1-17 | Low | Applied with correction | BD-455 | PD-122 | Wording correction (§2, item 6). |
| R3XA-V1-18 | Low | Applied | §6.3 rationale (rewrapped) | — | The 1495 line was already wrapped when I checked it. |
| R3XA-V2-01 | High | Applied | §39.4 row 2; §39.8 example; §40.2 month 9; §40.3 month 9; §15.4 Reading; G-RUNG-13†; KILL-RUNG-01 | — | G-RUNG-06 arm (c) exists and backs the new text. |
| R3XA-V2-02 | Medium | Applied | §0.4 item 2; §1.3 item 2; BET-14; GOAL-04; §12 Rule; §12 decision table; §16 tack permission; §17.5 header; glossary R∅; App. I H-B2-A | — | The glossary R∅ row is merged with V5-04 under rule 4. |
| R3XA-V2-11 | Medium | Merged into R3XA-V1-13 | (as V1-13) | — | Rule 3 sets one wording for both findings. |
| R4-cc_4-01 | High | Applied with correction | §6 Propagation row; §6.0 rule 3; §6.7; INV-CLM-04 (§6.9, App. K); INV-CLM-71; ADR-071; §6.9 and §50.2 G-CLM-03 (owner staging); §54.2 acceptance; BD-047; BD-450; BD-459; WP-05; glossary ComposedEvidence; NL-07 | — | Staging wording and the I-RT axis list (§2, item 7). |
| R4-cc_4-04 | Medium | Applied with correction | §25.8; §50.2 G-CLM-01; KILL-GYM-03 (§51.1, App. K); BET-21 (residue); §54.15 (with V7-01) | — | See §2, item 8. |
| R4-cc_4-07 | Low | Applied | §6.4 GR-3 ("GR-1 plus"; no `RankGrant` precondition) | — | The same GR-3 sentence as cc_4-04, edited once. |
| R4-cc_4-08 | Low | Applied with extension | §54.3 May claim at exit | — | The same cell's "`Estimated` Prior/Rank" is also fixed. |
| R3XA-V7-01 | High | Applied with correction | §54.15 scorecard (engineering and value source cells, value "Never evidence for" cell); BD-311; App. K | PD-265 | One coherent edit with cc_4-04 (§2, item 9). PD-265 is placed between PD-264 and PD-266, as relayed. |
| from I-DATA note 1 | — | Applied (better wording) | §7.2 A8; App. K FCHEM-CLM-SYNTHETIC-PROVENANCE | — | §29.6 carries no meaning text for the code, so it needs no edit (§2, item 10). |
| from I-DATA note 2 | — | Applied | INV-CLM-13 (§7.7, App. K); G-CLM-04 (§7.7, §50.2) | — | Adds a planted arm that refuses a source-reported ν_e as an anchor with `FCHEM-CLM-MISSING-ANCHOR`. |
| from I-DATA note 3 | — | Applied | §6.3 `ClaimOrigin::Calibrated`; §36.8 Origin map | — | `rung: RungId` becomes `by: ModelSource` (`Rung` or `Fitter{study, version}`). |
| from I-DATA note 4 | — | Applied (rule 4) | Glossary R∅ | — | Same edit as V2-02. |
| from I-DATA note 5 | — | Applied | §9.3.1 Coupling to response | — | "a calibrated card fitted from measurements (`ConstitutiveFit`, `data/chemdb/models/`)". The §16.8 instance belongs to I-SCI1. |
| from I-RT | — | Applied | §6 Propagation row; INV-CLM-04 (§6.9, App. K); BD-047 | — | Determinism is removed from the ordered-axis lists: numerical and replay properties compose each by its own §45.5 rule (ADR-107), and BD-604 owns them. |
| Own residue | — | Applied | §6 Guarantee row (citation now "§6.3, §6.4; ER-V's regime use, §6.5") | — | The design is in §6.3 and §6.4, not §6.5. |

**Totals:** 26 findings.

| Disposition | Count | Findings |
|---|---|---|
| Applied | 16 | V1-01…08, V1-11, V1-14, V1-15, V1-16, V1-18, V2-01, V2-02, cc_4-07 |
| Applied with correction | 8 | V1-09, V1-10, V1-12, V1-13, V1-17, cc_4-01, cc_4-04, V7-01 |
| Applied with extension | 1 | cc_4-08 |
| Merged | 1 | V2-11, into V1-13 |
| Rejected | 0 | — |

In addition, I applied 6 relayed notes (I-DATA 1–5, I-RT) and 1 own-residue fix.

## 2. Corrections to proposed fixes, with evidence

1. **Numbers (V1-04, V1-16, cc_4-04).** All were recomputed in python3 (scipy).
   - √(2·(10² + 0.5²)) = 14.1598, which rounds to 14.16 K.
   - CRPS at y = 0.3:
     - N(0, 1): 0.269;
     - piecewise-linear CDF with linear tails to ±4.265: 0.3128;
     - piecewise-linear CDF with the inner slope continued (±1.60): 0.2951.
   - EP-13, exact expectations:
     - complete-case Brier 0.0911 against 0.1305;
     - population Brier 0.250 against 0.210;
     - bounds [0.0700, 0.2780].

     The derivation: complete-case fail share = 0.075/0.74 = 0.1014, and the withdrawn mass is 0.26.
   - EP-14: √5 = 2.236; √(5 + 0.7) = 2.387; SE 1/√30 = 0.183 and √0.7 = 0.837.
   - V1-04:
     - the honest arm passes 0.9999967;
     - a random holdout passes 0.99878;
     - 0.99³⁷ = 0.689;
     - in the winner's-curse simulation (400 seeds), the per-unit success of the top 37 of 10⁵ is 0.727, and 0.5%
       of runs pass.
   - Clopper–Pearson lower bounds at n = 20 (one-sided 95%):
     - 15/20 gives 0.544, 18/20 gives 0.717, 19/20 gives 0.784 and 20/20 gives 0.861;
     - the smallest passing count at p₀ = 0.75 is 19/20;
     - the size at a true 0.75 is 0.024, and the pass rates at true 0.90 and 0.95 are 0.392 and 0.736.
   - My paired simulation of the old cc_4-04 arm gives 0.82, 0.12, 0.93 and 0.27; cc_4 reports 0.686, 0.032, 0.855
     and 0.076. The paired test differs, but the dependence on the comparator holds either way. None of these numbers
     went into the plan.
2. **V1-09.** The proposed `"grants":["AbsoluteThreshold"]` in the e2e line had a different shape from the passport's
   grant objects. Both now use objects with `kind` and `basis`: `{"kind":"Rank","basis":"GR-2",…}` in the passport
   and `{"kind":"AbsoluteThreshold","basis":"GR-7"}` in the log line. `GrantSet` binds a `GrantBasis` (§6.3).
3. **V1-10, §36.8 Eligibility.** "Uses and destination … those every step admits" would make the destination an
   intersection of uses. The fix states two things:
   - the uses are the intersection over the chain (NL-07, INV-CLM-70);
   - the destination is the one §32.7 item 4 assigns to the chain's roles and root, and appending a step never
     widens it.
4. **V1-12.** §6.0 rule 4 says "§12 and §14–§17", not "§14–§18": §18's SRM-QM "Ordinal ceiling" is a form limit that
   the finding itself leaves alone. The §17.5 header carries both changes: "Ceiling (policy v1) | Cheaper null in its
   `UtilityComparison` (§12.5)".
5. **V1-13 and V2-11 (rule 3).** Neither proposed text was used verbatim. Every site now says the refusal "names the
   measurement or experiment set that would decide the question, or returns an irreducible-ambiguity result". Where a
   site already showed a type, it is named (`EvidenceActionPlan`, `NoKnownIdentifyingAction`). V2-12 edit 5 (§39.8
   item 4) is merged into this edit.
6. **V1-17.** "A legacy-attested calibrated observation" could be read as `Calibrated` origin. The text now reads "a
   legacy-attested observation that calibrated a model … refuses as a holdout for that model (A13)".
7. **cc_4-01.**
   - G-CLM-03 staging: the ordered-axis and provenance arms of NL-01…NL-08 run at BD-047 (M0). The grant arms run
     first at BD-450 (M0), not "rerun". The NL-70 arm runs at BD-459 (M2), and any arm not yet run is deferred under
     §54.0 rule 2.
   - The per-axis rule also names form (declared maps only) and uncertainty (joint graph).
   - From I-RT: determinism is no longer an ordered axis.
8. **cc_4-04.**
   - The G-CLM-01 ordinal validity arm adds the concrete exact-bound threshold at n = 20 (≥ 19 correct signs, bound
     0.784).
   - The §25.8 sentence "A sign-only pass confers only a `RankGrant`" was ladder fall-through. It now says a sign-only
     pass confers no `ContrastGrant` and serves as GR-2's rank record only for the scored edit-class pairs where it
     meets that contract, never as a fall-back.
   - BET-21's trigger and both KILL-GYM-03 rows now say "validity arms".
9. **V7-01.**
   - "(R4-cc_4-04)" became "(§25.8; R4 review)".
   - The empty "Never evidence for" cell of the value row now says a utility gain or miss never grants or revokes a
     permission earned under a risk contract (§12.5, §51.0), so that rule 2 holds in the scorecard itself.
   - Before editing I verified that G-WEDGE-02 rows 1, 3 and 7 and G-WEDGE-04 row 1 match the descriptions, that
     G-GYM-40 arms (r) and (p) exist (I-PROC) and that BET-180 exists (I-AMB).
10. **I-DATA note 1, A8.** The new wording is role-based rather than receipt-based:
    - every step must be an `Acquisition`, `InstrumentCorrection` or `ObservableExtraction` that keeps its
      measurement model and uncertainty;
    - a chain rooted in a run, virtual specimen or Shadow world refuses, and so does a chain carrying a
      `ConstitutiveFit`, `LatentStateInference` or `ForwardPrediction` step;
    - a run, fit or extraction receipt on an authenticated-root chain is not by itself a refusal.

    This matches §32.7 item 4 and the §36.8 role table ("ConstitutiveFit … May serve as physical evidence: No").

## 3. Counts affected (for the consolidation pass; none edited)

- **App. K PD table:** +4 rows (PD-120, PD-121, PD-122, PD-265). Any PD-row total must be regenerated.
- **G-GYM-08:** 3 arms become 4 (§27.4, §50.2, BD-162).
- **G-CLM-71:** gains the PD-121 winner's-curse arm and the calibrated honest arm.
- **G-CLM-04:** +1 arm (source-reported ν_e as an anchor).
- **BD-455:** +3 planted arms.
- **FCHEM codes:** none added or removed. Two meanings were rewritten (CLM-PERMISSION-EXCEEDED,
  CLM-SYNTHETIC-PROVENANCE), so the §29.6 totals (79 + 138 = 217) are unchanged.
- **ID families:** no new INV, ADR, gate, kill, BET or OPEN ID.
- **My extra-ID block** (190–199; PD-270–274): not used.
- **New type names in the §6.3 sketch:** `ModelSource`, `FitterVersion`. These are not register IDs.

## 4. Cross-integrator notes

1. **KILL-RUNG-03** (the §14 decision row and §51.1; BET-07 fallback). "GC does not beat R∅ → GC Rank-only (no
   contrast or threshold grant)" is a value kill that restricts grants. That contradicts §51.0, where a value kill
   never revokes a validity verdict (EP-15), the same defect V2-01 fixed for KILL-RUNG-01. Suggested wording: the
   kill stops GC contrast and threshold investment, and GC holds only the grants its own GR records support. Owner:
   §14/§51 integrator or consolidation.
2. **I-TST, V2-10 at G-GYM-08.** Its per-objective admission should include the new arm (d) (PD-120).
3. **I-TST, V2-12 edit 5 (§39.8 item 4).** Merged into my §39.8 edit; skip it.
4. **I-SCI1, §16.8.** The fitted capsule growth time is a calibrated card, not a "measured card" (I-DATA note 5). I
   fixed only §9.3.1.
5. **`ClaimOrigin::Computed { rung: RungId, … }`.** A `ForwardPrediction` from a fitted card (E′ at a new
   temperature from a Prony card) has no scale rung either. Consolidation may want `by: ModelSource` there too.
6. **§36.8 Origin map.** My insertion left two short lines inside I-DATA's paragraph. I did not reflow I-DATA's text.
7. **G-WEDGE-02 row (1) (§50.4), "beating NULL-0/1/2".** This is an exit value gate, not admission, so it is consistent
   with rule 2. I flag it only for wording review.
8. **V7-01.** The cell depends on G-GYM-40 arms (r) and (p) (I-PROC, V7-02) and on BET-180 (I-AMB, V7-12). Both
   were present when I edited, and neither may be renamed without updating §54.15.
