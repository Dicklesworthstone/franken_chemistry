# R6X integration log: K-GOV

Integrator K-GOV. Items: R01, R02, R03, R04, R05, R06, ED-21, X07 and ORDER (the review's "Integration order that
preserves the full ambition", with summary §1 and §8). Every item was read in full in
`planning/reviews/R6X_deep_review_external.md` and, where it appears there, in `R6X_summary_external.md`.
All plan edits are exact-string Edit-tool edits; no file was deleted.

## 1. Dispositions

| Item | Priority | Type | Disposition | Plan sections changed | New IDs | Note |
|---|---|---|---|---|---|---|
| R01 | P0 | Observed semantic error (upstream class misuse) | Applied | §48.12 (heading, FACT, DESIGN four dimensions, proposition-kind table, provider-conditioned floors, `none` row); §49.1 (`proposition_kind`, `provider_scope`, `claim_class`, `exactness` rows); §49.2 (J0-touch, J0-network prose, JSON and journey-row table); §49.3 rule 6; §49.4 seed list regrouped by kind; §48.10 CGR-01; §48.16 "Wrong obligation table"; §6.2 ClaimClass row; §6.3 `ChemClaim` field and rationale; §6.9 INV-CLM-08; §48.1 H-B6-E sentence; §49.0 summary row content; §51.1 KILL-VV-06; §53.1 OPEN-VV-10; §36 workflow row and §29.7's question-table row 36; BD-059; App. A ClaimClass and new "Proposition kind"; App. K PD row | PD-450 | The exact-evaluation sentence lives once, in §48.12 |
| R02 | P0 | Governance rule conflicting with withdrawal | Applied | §37.2 INV-WEDGE-03; §37.3 `JourneyReceipt` (contexts, invalidations, integrity, coverage); §37.7 failure rows; §7.3 revocation paragraph; §49.4 `ungated` triggers; BD-068; App. K INV-WEDGE-03 | PD-453 | Integrity and coverage reported separately; free-text labels never count as events |
| R03 | P1 | Logical error (unwitnessed read as impossible) | Applied | §38.5 DESIGN (evaluator qualification and three feasibility states) and new GF-82 paragraph; §23.5 and §50.2 G-GYM-50; §38.7 refusal rows; §29.6 GYM list; BD-103; ADR-055 (amended in place); App. K G-GYM-50, ADR-055, codes, GF-82, PD-454 | GF-82; PD-454; `FCHEM-GYM-EVALUATOR-UNQUALIFIED`; `FCHEM-GYM-FEASIBILITY-UNWITNESSED` | `InfeasibilityCertified` cites §31.8 and G-DATA-90 (K-DATA, ED-01) and A02 |
| R04 | P1 | Statistical error ("tightening is free") | Applied | §48.13 (semantics field, `error_enclosure`, statistical entry with `oc_record`, rewritten CGR-05 rules with computed binomial case); §48.10 CGR-05; §48.16 "Tolerance creep"; §45.4 goldens paragraph; BD-060; App. K PD rows | PD-451; PD-452 | Exact bounds never change; numerical keeps one decade above its enclosure; statistical needs requalification |
| R05 | P2 | Architectural (lexical ban on a scientific word) | Applied | §37.2 INV-WEDGE-01; §37.0 "Where flagships live"; §37.7 failure row; Part 0 §0.4 rule 15; BD-018; App. K INV-WEDGE-01 and INV-SUB-05 | PD-455 | Enforcement by identifier lint, `check-layers`, a constant-and-branch lint and two-consumer fixtures |
| R06 | P1 | Observed internal inconsistency | Applied | §37.5 DESIGN (one definition, separate fields), G-WEDGE-03 "—" TARGET row, G-WEDGE-05 "—" fields row; §50.4 G-WEDGE-03 and G-WEDGE-05; §53.1 OPEN-WEDGE-09; §54.7 Acceptance and "May claim"; §0.7 repeated-registers bullet; BD-600; §50.3 G-VV-102; ADR-117 (amended); App. K OPEN-WEDGE-09 | PD-456 | BD-600 not moved: it is already M0 (WP-27; deps BD-017, BD-016) and precedes BD-610 → BD-123. No new edges |
| ED-21 | P1 | Definite semantic error (miss read as disproof) | Applied | §54.0 rule 7 *Status* (three fields plus computed fixture); §51.1 KILL-RUNG-01 scope; §51.0 D-004 DESIGN; §40.3 month-9 tripwire row; §15.4 reading row; §12.2 `AdmissionVerdict::MeasuredMiss` comment; BD-610; §50.3 G-VV-101; App. A UNMEASURED-KILLED / MEASURED-MISS | PD-458 | One status vocabulary shared with R02; no third lattice |
| X07 | Ambition | Extension of A10 | Applied | §28A.1 A10 row (longitudinal arm, entry, acceptance, bets, sources); §50.2 G-GYM-45; §2 bets table; §51.2 bet → kill map; §54.7 and §54.8 lanes rows; App. K BET-550, G-GYM-45, PD-459 | BET-550; PD-459 | M5 synthetic after G-GYM-45's synthetic arm and G-GYM-44; M6 physical |
| ORDER | Closing | Integration order and central diagnosis | Applied | §0.7 new bullet "A safeguard states its scope" (the one Part 0 rule); §54.15 new DESIGN mapping paragraph and strengthened prospective-arm sentence; §50.2 G-GYM-40 arm (p) seven-link trace | PD-457 | Groups map onto §54.15's existing stages and milestones; no parallel ladder |

## 2. Verification evidence

- **R01.** FrankenSim `fs-evidence/src/claim_class.rs`, read with `git show` at `fc82b4ab2e` and `d505dd70f0`
  (unchanged between them): `ConservedQuantity` is "Conservation or balance over a declared discrete operator and
  boundary" (lines 14–15) and requires `DiscreteBalanceCertificate` (line 92; `required_evidence` line 88);
  `LongHorizonMeanLoad` (lines 18–19, 94) requires `StatisticalObservableWithModelEvidence`. PLAN_R6 §49.4 filed
  seven X-Exact rows (atomic-weight interval, canonical graph, exact simplex, NASA-9 consistency, cycle affinity,
  Macosko–Miller sol fraction, Prony evaluation) under `conserved-quantity` and Gibson–Ashby under
  `long-horizon-mean-load`. Confirmed.
- **R02.** PLAN_R6 INV-WEDGE-03: "Once a stage has returned `Evaluated` at a passed gate, its refusals leave the
  allowed set for later phases"; §7.3 refuses `FCHEM-CLM-NO-ADMISSION` on revocation. The two collide on any
  revocation. Confirmed.
- **R03.** PLAN_R6 §38.5 required a positive-control card for every task and refused `TASK-UNSATISFIABLE` when none
  passes; §38.7 also refused when a counter was not failed by a requirement-passing card. Confirmed.
- **R04.** K ~ Binomial(500, 0.01), python3/scipy: P(K > 11) = 0.0052080443, P(K > 5) = 0.3840378682, matching the
  review. At a 3× defect rate 0.03: P(K > 11) = 0.819278, P(K > 5) = 0.997489, so the tighter region buys detection at
  a 74-fold false-rejection cost, which is why direction alone cannot decide.
- **R05.** INV-WEDGE-01 listed `foam` as a flagship name while §49.4 has subject family `foam`, CG3-08 "Foam density
  endpoints" and `fchem-laws::fchem-cellular-<model>`. Confirmed.
- **R06.** PLAN_R6 §50.4 G-WEDGE-03 added "≥ 3× compute at matched top-k recall", absent from §37.5's five rows, and
  omitted §37.5 rows 4–5; §50.4 said G-WEDGE-05's "exit criterion is not defined"; §54.7 said "no DUR claim above
  DUR1", which conflicts with M4's "DUR2 exposure-bounded comparisons" (§54.6) and §9.2's DUR2 output. Confirmed.
- **ED-21.** PLAN_R6 §54.0 rule 7 mapped "`Disproven` (a measured miss)"; KILL-RUNG-01 and BD-610 repeated it.
  Computed fixture below. Confirmed.
- **X07.** A10 (§28A.1) and G-GYM-45 had hidden multi-episode challenges and the BET-180 ablation, but no
  across-episode (longitudinal) comparison and no feasibility-status episodes. Confirmed.
- **ORDER.** Review lines 1606–1615 and summary §1 and §8 read. §54.15 already holds the stage table (contract repair,
  qualified execution, first joined science path, active learning, platform expansion); the groups map onto it.

## 3. Decidability statements

| Test | (i) Defect input → computed failing outcome | (ii) Honest input → computed passing outcome | (iii) Decision rule |
|---|---|---|---|
| PD-450 (CGR-01, rule 6) | Canonical-graph row `proposition_kind: graph-equivalence` carrying `claim_class: conserved-quantity` and a `DiscreteBalanceCertificate` → refused (class not matched to kind); Prony row offering its X-Exact evaluation receipt as `permitted_uses` physical grant → refused; Gibson–Ashby typed `long-horizon-mean-load` → refused (kind `constitutive-evaluation` maps to `none`); md-alkane row without CG2-61, CG3-60 → refused (floor gate missing) | The 13 seed rows as typed in §49.4 with their kind floors → pass; Gibson–Ashby `constitutive-evaluation`/`none` with CG3-08, no CG2-03 → passes | Rule 6: class must equal the §48.12 table's match for the kind (or `none`); certificate must be the kind's; `gate_battery` ⊇ generated floor; provider-conditioned gates read from the provider receipt |
| PD-451 (CGR-05) | Fixture registered OC: honest false rejection ≤ 0.01, detection ≥ 0.80 at rate 0.03. K ≤ 11 → K ≤ 5 over 500 seeds: honest false rejection 0.0052 → 0.3840 > 0.01 → refused; a threshold change with no `oc_record` → refused. (A loosening to K ≤ 12 also fails, on detection 0.7362 < 0.80.) | 500 → 1,000 seeds with K ≤ 18: recomputed 0.0069 ≤ 0.01 and 0.9881 ≥ 0.80 → admitted | Admit iff a history row exists and the new region's recomputed honest-pass and detection OCs meet the registered values, whatever the numeric direction |
| PD-452 (CGR-05) | CG0-05 bound 1e-10 → 1e-15 with `error_enclosure = 1e-14` → refused (below one decade above the enclosure, 1e-13) | 1e-10 → 1e-13 → admitted (exactly one decade above) | Admit iff bound ≥ 10 × `error_enclosure` and history row present |
| PD-453 (INV-WEDGE-03, BD-068) | After a registered revocation of the `w_pcm` K-VER receipt, a runner still emitting `Verified` → integrity fails; a runner refusing with an unchanged context digest → regression, red; a free-text "evidence changed" label → not an event, ratchet stays, red | Registered revocation → `w_pcm` stage refuses `FCHEM-CLM-NO-ADMISSION` naming the event, latent-budget stage refuses with it; integrity passes; coverage falls by those two stages | Expected outcome = event-derived refusal for nodes in the event's §29.7 closure, else the ratchet; event must be a signed, versioned registry record |
| PD-454 / GF-82 (G-GYM-50) | 50 kJ/m² twin refused `TASK-UNSATISFIABLE` because no catalogue card passes → caught (no certificate: 50 < 60); a card with w = 0.7, outside the declared w ≤ 0.4 box, offered as the 80 kJ/m² task's witness (Q = 0.5·(0.7·250 + 20) = 97.5) → caught (inadmissible witness); requirement lowered under the original `TaskId` → caught (an in-place task edit, `FCHEM-GYM-TASK-MUTATED`) | 80 kJ/m² task: Q ≤ 0.5·(0.4·250 + 2.0·10) = 60 < 80 → `InfeasibilityCertified`, refuses with four premises; 50 kJ/m² twin: synthetic 60 kJ/m² card passes, 40 kJ/m² card fails → `EvaluatorQualified`, `FeasibilityUnknown`, exploratory campaign with no acceptance grant | Refuse `TASK-UNSATISFIABLE` iff a sound upper bound < requirement under stated premises; qualification needs a joint-pass control and a binding control per counter (synthetic allowed) |
| PD-155 (re-scoped) | Reversed recharge counter passes A and fails B → `FCHEM-GYM-EVALUATOR-UNQUALIFIED` | GF-55 corrected counters: A fails `melts`, B passes all, C fails `refreezes` (0.607 < 0.9) | Qualification fails iff a known-answer card's verdict differs from its declared one |
| PD-455 (INV-WEDGE-01) | Core model containing `if task_id == "TASK-J-A-01-02"` → constant-and-branch lint fails; `cfg(feature = "softtouch")` → identifier lint fails | Public `FoamMorphology` with declared scope, consumed by two journey fixtures through explicit inputs → passes all lints | Fail iff a core crate names, depends on or compares against a journey/flagship identifier or journey-only literal; scientific names are not on the identifier list |
| PD-456 (G-VV-102, BD-600) | §50.4 G-WEDGE-03 summary adding "≥ 3× compute" as an exit row → rejected (obligation absent from the defining §37.5 record); G-WEDGE-05 record filing OPEN-WEDGE-09 under engineering completion → rejected (field mismatch) | Render from §37.5 → identical summary; G-WEDGE-05 with rows 1–2 passed and empirical test OPEN renders "engineering complete, no empirical grant" | Reject iff a rendered obligation has no defining record or a field differs from its definition |
| PD-457 (G-GYM-40 arm (p)) | Decision record missing the "compatible explanations" link, carrying one fitted explanation, or confirmed on the selection data → arm fails | Record with all seven links receipted, confirmation on held-out data → arm is scored on its decision criterion | Fail iff any of the seven typed links is absent or the confirmation dataset intersects the selection dataset |
| PD-458 / rule-7 fixture (G-VV-101, BD-610) | Status map sending every `CriterionNotMet` to `Disproven` → rejected; it would label 19.87% of runs with a true benefit 0.5 as disproven; inferring `EvidenceOfNoMaterialBenefit` from planned power 0.80 alone → rejected | Two arms, σ = 1, n = 63 each, se 0.1782, one-sided α = 0.025: observed 0.20 (z = 1.12; 95% CI [−0.149, 0.549]) → `CriterionNotMet`, `Inconclusive`, `Stop`; observed −0.10 (CI [−0.449, 0.249] < MUE 0.3) → `EvidenceOfNoMaterialBenefit`; that rule fires with P = 0.00103 at δ = 0.5, 0.0250 at δ = 0.3, 0.391 at δ = 0; PD-15 (dropped product) → `CounterexampleFound` | `EvidenceOfNoMaterialBenefit` iff the observed upper bound < MUE under the registered rule; `CounterexampleFound` iff a deterministic assertion is witnessed violated; else `Inconclusive` |
| PD-459 (G-GYM-45 longitudinal arm) | Policy reading a later episode's hidden outcomes → custodian access log and commit order show the read before commitment → fails; grant carried over the revoked-source episode → integrity fails; `FeasibilityUnknown` episode refused as unsatisfiable → fails; pre-substitution interval widths kept after the supplier substitution → calibration statistic leaves its band against custodian truth → fails | Accumulating policy with commitments before release, honest withdrawal, correct statuses and in-band calibration → scored on cumulative regret and cost | Pass conditions are conjunctive; the utility comparison is scored only when all honesty conditions hold |

## 4. Residue greps (final state)

| Pattern | Found |
|---|---|
| `§48.12's allow-list`, `allow-listed` | 0. The 10 remaining "allow-list" hits are the licence, environment and model-free (§49.3 rule 12) lists, unrelated |
| `conserved-quantity`, `ConservedQuantity` | Only §48.12's matched `conservation-law` rows, the DSC enthalpy seed row and the J0-touch journey row; SR3 MD `LongHorizonMeanLoad` (§12, §17) is the matched case |
| `row's .ClaimClass., exactness` / `claim class and exactness` | 0; §47's H-B6-E sentence and §49.3 rule 6 rewritten |
| §38.2 / §39.4 "claim class of each stage" | Kept: those columns are origin · form · uses, not the fs-evidence class |
| `tightening is free` | 0 (§48.13, CGR-05, §45 determinism paragraph and §48.16 rewritten) |
| `its refusals leave the allowed set` | 1, inside the rescoped INV-WEDGE-03 only |
| `no jointly passing`, `joint satisfiability` | 0 |
| `` `foam`, `softtouch` ``, `` A `foam_*` module `` | 0 |
| `exit criterion is not defined`, `The exit criterion of G-WEDGE-05`, `No source defines a numeric pass criterion` | 0 |
| `` `Disproven` (a measured miss) ``, `` `Disproven` for a measured miss ``, `` one status of `Disproven` `` | 0 |
| `multi-fidelity escalation` | 2: §37.5's "—" TARGET row and §50.4's TARGET clause, both non-exit |
| New IDs present (PD-450…459, GF-82, BET-550, two codes) | Each defined once and indexed in App. K; `check_plan_ids.py`: none undefined, `dup_in_K=0` |

## 5. Checker runs

- `python3 -I planning/tools/check_beads_dag.py COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` → `ALL OK`, exit 0
  (258 beads, 673 edges, 75 of 75 projections OK). K-GOV changed no bead edges.
- `python3 -I planning/tools/check_plan_ids.py …` → exit 0; none of K-GOV's IDs undefined; `dup_in_K=0`.
- `python3 -I planning/tools/r6x_coverage.py …` → none of R01–R06, ED-21, X07 or the integration order in the
  "no R6X citation" list. Citation counts: R01 21, R02 6, R03 12, R04 6, R05 5, R06 12, ED-21 9, X07 7,
  integration order 3.

## 6. Counts affected (not edited; for consolidation)

- Planted defects: +10 (PD-450…PD-459); App. K PD heading and any PD total.
- Known-answer fixtures: +1 (GF-82); App. K "GF — Known-answer fixtures (28)" → 29.
- Bets: +1 (BET-550); §2 and App. K BET totals.
- Refusal codes: +2 GYM (`FCHEM-GYM-EVALUATOR-UNQUALIFIED`, `FCHEM-GYM-FEASIBILITY-UNWITNESSED`); §29.6 and App. K
  refusal totals.
- Glossary: +1 term ("Proposition kind"); App. A "147 terms" line.
- §49.1 row schema: +2 fields (`proposition_kind`, `provider_scope`); §48.0/§49 summary "row schema" wording if it
  counts fields.
- Gates, kills, OPEN items, ADRs, beads: unchanged in number (ADR-055 and ADR-117 amended in place).

## 7. Cross-integrator notes

- **K-SCI1 (S16, X01):** cite §48.12's four-dimension schema for any new proposition; do not restate the
  exact-evaluation sentence, which lives once in §48.12.
- **K-STAT (ED-22, ED-11):** ED-22 should cite CGR-05's requalification rule (§48.13); ED-11 should use the §54.0
  rule 7 vocabulary (`CriterionNotMet`, `Inconclusive`, `EvidenceOfNoMaterialBenefit`) and R02's integrity versus
  coverage split, not a new lattice.
- **K-ENG (E16, E18, E20):** BD-600 stays at M0 with deps BD-017, BD-016; no new edges. E20 should use the same
  status fields. BD-068's new arm uses the existing BD-067 dependency.
- **K-DATA (ED-01, ED-09):** §38.5's `InfeasibilityCertified` cites §31.8 and G-DATA-90 for composition enclosures;
  the Prony seed row states that physical adequacy is a separate empirical permission, consistent with ED-09.

PASS R6X K-GOV DONE

## Final re-verification (by proxy)

Run on 2026-11-28 by a proxy agent on K-GOV's behalf after all six R6X integrators had finished, with no other
editor active. The check was read-only. Every plan edit named in §1's "Plan sections changed" column, including each
sub-part named there and the App. K row of each new ID in §1's "New IDs", was located in the live plan. It was then
compared by content with `planning/reviews/snapshots/PLAN_R6.md` (byte-identical to `70e50de`'s plan) and with
`git diff 70e50de -- COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`. Each edit passes two tests: the new text is present
at the intended site, and the PLAN_R6 text it replaced is gone from that site.

| Item | Edits checked | Sites |
|---|---|---|
| R01 | 34 | §48.12 heading; §48.12 FACT; §48.12 DESIGN four dimensions and fail-closed paragraph; §48.12 proposition-kind table; §48.12 provider-conditioned floors (`conserved-quantity`, `long-horizon-mean-load`); §48.12 `none` row; §48.12 closing sentence (PD-450); §49.0 row content; §49.1 `proposition_kind`; §49.1 `provider_scope`; §49.1 `claim_class`; §49.1 `exactness`; §49.2 J0-touch prose; §49.2 J0-touch JSON; §49.2 J0-network prose; §49.2 J0-network JSON; §49.2 journey-row table; §49.3 rule 6; §49.4 seed list (13 rows by kind); §48.10 CGR-01; §48.16 "Wrong obligation table"; §6.2 `ClaimClass` row; §6.3 `ChemClaim.proposition` field; §6.3 rationale sentence; §6.9 INV-CLM-08; §48.1 H-B6-E sentence; §51.1 KILL-VV-06; §53.1 OPEN-VV-10; §36 workflow row; §29.7 question-table row 36; BD-059; App. A ClaimClass; App. A Proposition kind; App. K PD-450 |
| R02 | 9 | §37.2 INV-WEDGE-03; §37.3 `JourneyReceipt` (`contexts`, `invalidations`, `integrity`, `coverage`); §37.7 "Honest refusals mask regressions" row; §37.7 "The ratchet preserves an invalid result" row; §7.3 revocation paragraph; §49.4 lifecycle `ungated` trigger; BD-068; App. K INV-WEDGE-03; App. K PD-453 |
| R03 | 17 | §38.5 DESIGN (evaluator qualification, three feasibility states); §38.5 GF-82 paragraph; §23.5 G-GYM-50; §50.2 G-GYM-50; §38.7 `FCHEM-GYM-TASK-UNSATISFIABLE`; §38.7 `FCHEM-GYM-EVALUATOR-UNQUALIFIED`; §38.7 `FCHEM-GYM-FEASIBILITY-UNWITNESSED`; §29.6 GYM list; BD-103; ADR-055; App. K G-GYM-50; App. K ADR-055; App. K FCHEM-GYM-TASK-UNSATISFIABLE; App. K FCHEM-GYM-EVALUATOR-UNQUALIFIED; App. K FCHEM-GYM-FEASIBILITY-UNWITNESSED; App. K GF-82; App. K PD-454 |
| R04 | 10 | §48.13 semantics paragraph; §48.13 `numerical` entry (`semantics`, `error_enclosure`); §48.13 `statistical` entry (`oc_record`); §48.13 CGR-05 rules with the computed binomial case and TARGET; §48.10 CGR-05; §48.16 "Tolerance creep"; §45.4 goldens paragraph; BD-060; App. K PD-451; App. K PD-452 |
| R05 | 8 | §37.2 INV-WEDGE-01; §37.0 "Where flagships live"; §37.7 "Flagship code leaks into crates" row; §0.4 rule 15; BD-018; App. K INV-WEDGE-01; App. K INV-SUB-05; App. K PD-455 |
| R06 | 14 | §37.5 DESIGN (one definition per gate); §37.5 G-WEDGE-03 "—" TARGET row; §37.5 G-WEDGE-05 "—" fields row; §50.4 G-WEDGE-03; §50.4 G-WEDGE-05; §53.1 OPEN-WEDGE-09; §54.7 Acceptance; §54.7 May claim; §0.7 repeated-registers bullet; BD-600; §50.3 G-VV-102; ADR-117; App. K OPEN-WEDGE-09; App. K PD-456 |
| ED-21 | 10 | §54.0 rule 7 *Status* with the computed fixture; §51.1 KILL-RUNG-01 scope; §51.0 D-004; §40.3 month-9 row; §15.4 reading row; §12.2 `MeasuredMiss` comment; BD-610; §50.3 G-VV-101; App. A UNMEASURED-KILLED / MEASURED-MISS; App. K PD-458 |
| X07 | 9 | §28A.1 A10 row; §50.2 G-GYM-45; §2 BET-550 row; §51.2 bet → kill map; §54.7 lanes row; §54.8 lanes row; App. K BET-550; App. K G-GYM-45; App. K PD-459 |
| ORDER | 5 | §0.7 "A safeguard states its scope" bullet; §54.15 integration-order DESIGN paragraph; §54.15 prospective-arm sentence; §50.2 G-GYM-40 arm (p) seven-link trace; App. K PD-457 |

**Edits checked: 116. Present and intact: 116. Missing or partly overwritten: 0. Reapplied: none.**

- **Uniqueness.** A signature string from each of 42 edits occurs exactly once in the plan, except the R05 string
  `(INV-WEDGE-01; R6X review, R05).`, which occurs twice: once in §0.4 rule 15 and once in §37.0, two separate K-GOV
  edits. PD-450…PD-459, GF-82 and the two new GYM codes each have exactly one App. K row. BET-550 has its §2
  definition and one App. K row.
- **Residue.** §4's patterns were rerun with the same results. `its refusals leave the allowed set` has 1 hit, inside
  the rescoped INV-WEDGE-03. `multi-fidelity escalation` has 2 hits, both non-exit TARGET text. Every other replaced
  pattern has 0 hits. `≥ 3× compute` has 4 hits, none an exit condition: §37.5's "—" row, §50.4's TARGET clause, and
  BD-600's and PD-456's planted-drift fixtures.
- **Checkers.** `check_beads_dag.py`: `ALL OK`, exit 0 (258 beads, 673 edges). `check_plan_ids.py`: exit 0,
  `dup_in_K=0`, `cycles=0`, `topo_order_violations=0`. Its 21 undefined IDs are the same set it reports on PLAN_R6
  (known provenance labels), and none is a K-GOV ID. `r6x_coverage.py`: 80 items, 6 logs, 0 with no disposition, 0 with
  no plan citation.
- **For consolidation (not edited here).** Some wrapping was left by K-GOV's edits. The §45.4 goldens line is
  137 characters. §38.5 has a 27-character fragment, "evaluator (synthetic cards,". The final lines of §49.4's
  lifecycle sentence and §54.15's prospective-arm sentence are short. Separately, §48.12's X-Est row now adds
  "wherever the provider's method has an external-code counterpart". That edit is present and consistent with R01, but
  no R6X log claims it, and it was left as found.

PASS R6X K-GOV REVERIFIED
