# R3X integration log: I-EP1 (central contract change, EP-01–EP-04, EP-11–EP-14, EP-24–EP-27, S22)

Integrator I-EP1. Scope: "The central contract change", EP-01–EP-04, EP-11–EP-14, EP-24–EP-27 and S22 (merged with
EP-03) of `R3X_deep_review_external.md`, integrated into `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` by targeted
Edit-tool replacements only.
- **ID block:** 70–79, ADR-070…079, BD-450…499.
- **Python checks:** `iep1/checks.py`, with output in `iep1/checks.out`, both in the session scratchpad. They were run with
  python3, numpy and scipy.
- **Builds:** none were needed.

## Dispositions

| Entry | Disposition | Count |
|---|---|---|
| Central contract change; EP-01; EP-02; EP-03 with S22; EP-04; EP-11; EP-12; EP-13; EP-14; EP-24 | Applied | 10 |
| S22 | Applied (merged with EP-03) | 1 |
| EP-25, EP-26 | Adopted as capability (designed section, owner crate, gate, beads) | 2 |
| EP-27 | Applied with correction | 1 |

None is OPEN. One new OPEN item was minted inside EP-01: OPEN-CLM-70, on selection-aware bounds.

## Retained mathematics (review "should remain" list)

Every figure was recomputed and every figure reproduced.
- **αᵣ = 0.05.**
  - n = 30 needs ≥ 28 successes (power 0.812).
  - n = 31 and n = 36 fall below 80% power (0.799 and 0.732).
  - n = 37 needs ≥ 34 (0.888).
- **αᵣ = 0.025.**
  - 29/30 gives 0.554, 35/37 gives 0.718 and 38/41 gives 0.853.
  - n = 47 needs ≥ 44 (0.793).
  - n = 14 has no passing count.
- **59 units.**
  - Zero failures give a bound of 0.0495.
  - One failure gives a bound of 0.0779, with P[Bin(59, 0.05) ≤ 1] = 0.199.
  - The one-failure design first works at n = 93.
- **G-GYM-07 tails:** 0.0095 at ≥ 124 and 0.0123 at ≥ 123.
- **Other figures:** the alpha-spend factor is 2.569, and the sign test at 4/4 gives 0.0625.

Nothing in §10.5 or G-GYM-07 changed.

## Per entry

### The central contract change (three normative replacements)
- **Disposition:** Applied.
- **Verification.** The rules restate review text. Their numerical support is the per-entry checks below.
- **Sections:**
  - New §6.0 "The evidence contract (normative)": an eight-question table and six rules.
  - **Evidence rule** (rules 1–3): compositional use under NL-07, endpoint use under NL-70, selection scope under NL-71.
  - **Future methods** (rule 4): INV-CLM-71 (permission policy v1).
  - **Measurement-origin rule** (rule 5).
  - **Campaign stopping** (rule 6).
  - Other sections: the §6 header rows (Permission, Propagation, Guarantee, Shared uncertainty); §0.4 item 3; the
    §0.1 item 4 vocabulary; §0.5 Assayer; the §1 Q-001 reading (ii).
- **IDs:** none of its own; it is carried by the IDs of EP-01–EP-04 and S22.
- **Cross-references:**
  - Rule 5 rests on I-D's D11 role graph (§32.8 NL-05 and §36.8).
  - Rule 6 rests on I-EP2's EP-16, EP-17 and EP-21 (`CampaignState`, `EvidenceActionPlan`, §27.4).
  - §26.5's stopping paragraph points to both.

### EP-01: a marginal guarantee does not authorize an optimized point
- **Disposition:** Applied.
- **Verification.** A 1% island with +100 overprediction:
  - With success 1.0 off the island, the population rate is 0.99; a random n = 37 holdout passes ≥ 34 with probability
    0.9995 and misses the island entirely with probability 0.689.
  - With N(0, 1) error and τ = 3, per-unit success is 0.9973 off the island and 0.9873 overall; the holdout passes
    with probability 0.9988.
  - The optimizer's top 37 are 100% in the island (mean overprediction 100.19), so selected-candidate success is 0/37.
  - An honest model's selected picks score 36/37; P[Bin(37, 0.9973) ≥ 34] = 0.999997.
- **Sections:**
  - §6.3: `PredictiveGuarantee` and `SelectionPolicy`.
  - §6.4: the DESIGN paragraph on selection scope, with options (a)–(c).
  - §6.5: a demotion row for an uncovered selection policy.
  - §7.2: clause A12. §7.4: NL-71. §7.5: L13.
  - §26.4: selection-policy bullet. §27 lane table: physical confirmation.
  - §27.3: DESIGN paragraph on selected-candidate confirmation.
  - NS-05 (§5): the shortlist prints "exploratory: selection not covered".
- **IDs:**
  - Rules and gates: NL-71, INV-CLM-72, G-CLM-71, PD-170, OPEN-CLM-70.
  - Refusal code: `FCHEM-CLM-SELECTION-NOT-COVERED`.
  - Decision record: ADR-072.
  - Beads: BD-451; a §56.6 M3 row (selection-aware bounds); a §56.6 M4 row (live K-PROMO).

### EP-02: ranking, contrasts and thresholds are not one ladder
- **Disposition:** Applied.
- **Verification.**
  - ±1 K at 95% gives σ = 0.510 and an SD of the difference of 0.722, so a pair 0.1 K apart reverses with probability
    0.445.
  - Joint 95% coverage needs z = 2.2414 per interval, so disjointness needs a separation ≥ 2.287 K.
  - A +100 K offset keeps Kendall τ = 1.
- **Sections:**
  - §6.3: `UsePermission` is kept only as an unordered kind label with no `Ord`. New `OperationGrant` variants
    (`PriorUse`, `RankGrant`, `ContrastGrant`, `ThresholdGrant`); the private `GrantSet` replaces `GrantedPermission`.
  - §6.4: the GR table rewritten; new IR-1…IR-4; the non-implication sentence.
  - §6.9: INV-CLM-03 restated; ladder inference added to the failure modes.
  - §7.5: L15.
  - §12.2: `AdmissionVerdict` now carries `grant`. §12.3: the Permission row and the column header of the propagation
    table.
  - §25.1: `requested: OperationRequest`. §25.8: sign-only pass.
  - §49.0, §49.1 and §49.2: `permission_ceiling` replaced by `permitted_uses`, a set of kinds with scope refs.
  - §49.3 rule 8. CGX-06 (§48.9).
- **"Rank-capped" → "Rank-only" everywhere:**
  - Parts 0 and I: §1.6, §5 NS-05.
  - Part III: the summary table, KILL-RUNG-03, INV-RUNG-11, OPEN-RUNG-03.
  - Parts VI and VIII: §37.4 J-B-01, §40.0, §48.12, §49.2, §54.0.
  - Part IX and appendices: BD-129, the glossary.
- **Other wording:**
  - "capped at Rank" / "cap GC at Rank" became "Rank-only" / "restrict GC to Rank-only" in BET-07 (§2), KILL-RUNG-03
    (§14 and §51), G-RUNG-14 (§50.2) and BD-134.
  - "permission ≤ Rank" became `permitted_uses` ⊆ {SeedPrior, Rank} in OPEN-VV-10.
  - "≤ SeedPrior" became "at most `PriorUse`" in INV-RUNG-16 (§18 and Appendix K).
- **IDs:**
  - Rules and gates: INV-CLM-70, G-CLM-70, PD-171.
  - Refusal code: `FCHEM-CLM-NO-IMPLICATION`.
  - Decision record: ADR-070.
  - Bead: BD-450.

### EP-03 with S22: endpoint validation and the amendment route for future methods
- **Disposition:** Applied. S22 is merged here.
- **Verification.** Common bias σ_b = 10 with σ_e = 0.5:
  - SD(â) = 10.0125, while SD(â − ĉ) = 0.7071.
  - Root-sum-square ignoring covariance gives 14.16; the sum of SDs gives 20.02.
  - The cancelling pipeline is therefore valid at the endpoint while each component is not.
- **Sections:**
  - §6.0 rules 2 and 4; §6.4 GR-8; §6.7, retitled; the DESIGN paragraph on `ComposedEvidence` versus
    `EndpointValidation`; the Gibson–Ashby sentence on the chain example.
  - §6.9: INV-CLM-04 restated, INV-CLM-71 added, G-CLM-03 extended.
  - §7.1 K-PROMO; §7.4 NL-07 (compositional default) and NL-70; §7.5 L14.
  - Ceilings restated as permission policy v1:
    - §14.4 (GC/QSPR);
    - §17 "Never" row, a new §17.5 row for a transferred estimate of a measured Tg key, and INV-RUNG-14;
    - §18.3 (MLIP: a new observable only through a new consuming-law contract);
    - §18.4 (surrogate emulators);
    - §39.8 (output policy v1);
    - §48.12 (X-Est);
    - §49.3 rule 8.
  - §37.2 INV-WEDGE-05. §36: the fitted-card row and NL-10.
- **What stays.** W4–W6 stay physically refused, and the raw `tg_md_descriptor` never carries an absolute threshold.
- **IDs:**
  - Rules and gates: NL-70, INV-CLM-71, G-CLM-72, PD-172.
  - Refusal code: `FCHEM-CLM-ENDPOINT-SCOPE`.
  - Decision record: ADR-071.
  - Beads: BD-459; a §56.6 M4 row.
- **Cross-references:**
  - EP-15 (I-EP2) owns G-RUNG-06's per-slot risk contract; its "above SeedPrior" text was left untouched.
  - EP-18 (I-EP2): `ConditionalPrognosis` is cited in §39.8 as decision-free.

### EP-04: joint uncertainty graph
- **Disposition:** Applied.
- **Verification:**
  - Under a shared anchor, the contrast SD is 0.71 K, not 10.01.
  - Independent anchors give 14.15.
  - At ρ = −0.5 with SDs of 2: true 3.464, root-sum-square 2.828, worst case 4.000.
  - A discrepancy fitted from a model SD of 2.0 and a reference SD of 1.31 gives 2.391. Re-adding the reference gives
    2.726, which double counts.
- **Sections:**
  - §6.3: `SourceContribution`, and `sources` on `ChemClaim`.
  - §6.7: the "Shared uncertainty" row and the DESIGN paragraph on the joint graph.
  - §6.8, example 3.
  - §12.3: the anchored-contrast text, now over the named-source graph.
  - §36 NL-10: shared errors counted once.
- **IDs:**
  - Rules and gates: INV-CLM-73, G-CLM-73, PD-173, PD-174.
  - Refusal code: `FCHEM-CLM-SOURCE-DOUBLE-COUNT`.
  - Decision record: ADR-073.
  - Bead: BD-452.
- **Cross-references:** I-D's D01 (shared calibration covariance in `RealizedComposition`) and D13 (spread is not
  uncertainty).

### EP-11: target-scoped reference uncertainty
- **Disposition:** Applied.
- **Verification:**
  - σ_L = √(σ_R² − σ_r²) gives 8.277, 1.575 and 8.073 (from 8.38/1.31, 1.86/0.99 and 8.18/1.32).
  - The L-lab mean with u_cal = 1 K, σ_L = 1.57, σ_r = 0.99 and n = 3:
    - with u_cal: 1.947, 1.248, 1.068 and 1.001 at L = 1, 5, 20 and 1,000;
    - under the independent model: 1.671, 0.747, 0.374 and 0.053.
- **Sections:**
  - §8 header: the "Reference error" row.
  - §8.4: `ReferenceUncertainty` replaced by `MeasurementModel`, `UncertaintyComponent`, `ComponentKind` and
    `ReferenceScope`; the C128 DESIGN paragraph restated as one balanced independent-effects model. I-D then appended
    the D13 `BetweenSourceSpread` pointer.
  - §7.2 A6.
  - §8.7: INV-ID-05, G-ID-04 and OPEN-ID-04.
  - §11.2 row; §12.3 measurement row; §30.5 Tg text.
  - §50.1 G-ID-04; §53.1 OPEN-ID-04; BD-126 text.
- **IDs:**
  - Gate and planted defect: PD-175 (G-ID-04 is restated, not new).
  - Refusal code: `FCHEM-ID-REFERENCE-SCOPE`.
  - Decision record: ADR-073.
  - Bead: BD-453.
- **Cross-references:** I-D's D13 and D14 (§34.7) consume the same `MeasurementModel`.

### EP-12: proper scores for the emitted representation
- **Disposition:** Applied.
- **Verification:**
  - **Brier.** p = 0.51 scores 0.2401 if the event occurs and 0.2601 if not; p = 0.99 scores 0.0001 and 0.9801.
  - **Log score.** p = 0.51 scores 0.673 and 0.713; p = 0.99 scores 0.0101 and 4.605.
  - **Expected Brier at truth 0.8.** Reports 0.51, 0.8 and 0.99 give 0.2441, 0.1600 and 0.1961.
  - **CRPS at y = 0.3.** 0.2693 for the normal and 0.3129 for a piecewise-linear CDF with the same 0.1/0.5/0.9 quantiles.
  - **Pinball loss.** It recovers the lognormal 0.9-quantile (3.60) and the discrete 0.6-quantile (1).
- **Sections:**
  - §10 header "Scores".
  - §10.1: `PredictiveRepr`, `Measurand`, `MissingnessContract` and the `threat` field.
  - §10.2: table rows for the quantile grid, the full distribution, pair probabilities and ordinal diagnostics; a
    DESIGN note.
  - §10.6: G-DATA-04 and J-A. §50.1: G-DATA-04.
  - §29.6: a GYM row.
- **IDs:**
  - Refusal code: `FCHEM-GYM-SCORE-REPRESENTATION`.
  - Decision record: ADR-074.
  - Bead: BD-456.

### EP-13: the missingness contract
- **Disposition:** Applied.
- **Verification.** True rate 0.3; 75% of would-fail and 5% of would-survive units withdraw.
  - The forecast 0.1 scores 0.0918 on complete cases against a population 0.2509.
  - The calibrated 0.3 scores 0.1309 against 0.2104.
  - The bounds for 0.1 are [0.0704, 0.2792].
  - Under independent exponential censoring, IPCW gives 0.2511 for 0.2509, and 0.2105 for 0.2104.
- **Sections:**
  - §10.2: the threshold row and the DESIGN paragraph on the missingness contract (DUR4's rule that an unresolved
    withdrawal counts as a failure is kept as the fallback).
  - §10.6: G-DATA-70, OPEN-DATA-04, failure modes and J-B.
  - §50.1; §53.1 OPEN-DATA-04.
- **IDs:**
  - Gate and planted defect: G-DATA-70, PD-177.
  - Refusal code: `FCHEM-GYM-CENSORED-SCOPE`.
  - Decision record: ADR-074.
  - Bead: BD-456.

### EP-14: an explicit dependence hierarchy
- **Disposition:** Applied.
- **Verification.** Six labs × 5 specimens, σ_L = 2, σ_w = 1:
  - same-lab conditional SE 0.183;
  - new-lab population SE 0.837;
  - a single new-lab unit has prediction SD 2.236.
- **Sections:**
  - §10 header "Independence".
  - §10.4: the DESIGN paragraph on the explicit hierarchy, which reconciles with §27.2 (a frozen model does not
    collapse independent future units).
  - §7.2 A9.
  - §10.6 G-DATA-71; §50.1.
- **What stays (R1 decisions).** Transitive components stay the default and fallback. Family and the frozen model
  define strata, not blocks.
- **IDs:**
  - Gate: G-DATA-71.
  - Decision record: ADR-074.
  - Bead: BD-457.

### EP-24: contamination as a separate blind-evaluation threat
- **Disposition:** Applied.
- **Verification.** None numerical; it is a policy rule, enforced by the G-GYM-70 fixture.
- **Sections:**
  - §27.1: the DESIGN paragraph on contamination.
  - §10.1: the `threat` field.
  - §7.2 A13; §7.5 L16.
  - §48.11 CGO-03: relabelled as a workflow check, with an independent numerical or analytic check added for critical
    equations and tables.
  - §27.3 G-GYM-70; §50.2.
- **IDs:**
  - Gate and planted defect: G-GYM-70, PD-179.
  - Refusal code: `FCHEM-CLM-EXPOSED-BENCHMARK`.
  - Decision record: ADR-074.
  - Bead: BD-458.

### EP-25: declared ambiguity sets
- **Disposition:** Adopted as capability.
- **Verification.** Toy case: A leads B by 3 under the nominal model.
  - The worst-case values over e = 0, 1, 1.5, 2 and 3 are 13, 12, 11.5, 11 and 10 against B = 10.
  - The tipping point is e = 3 (a tie).
  - Monotonicity holds by construction: an infimum over a superset is never higher.
- **Sections:**
  - §11.3: the DESIGN paragraph on declared ambiguity sets.
  - §11.4: G-CLM-74 and a failure mode.
  - §26.5: stopping over a declared set.
  - §50.2.
- **IDs:**
  - Gate and planted defect: G-CLM-74, PD-178.
  - Decision record: ADR-074.
  - Beads: BD-460; a §56.6 M3 row.
- **Cross-references:** the tipping point feeds I-EP2's EP-21 evidence-action plan and EP-16 `CampaignState.beliefs`.

### EP-26: semantic estimands
- **Disposition:** Adopted as capability.
- **Verification.** None numerical; acceptance is G-ID-70's three cases.
- **Sections:**
  - §8 header: an "Estimand" row.
  - §8.1: the DESIGN paragraph on semantic estimands, `Estimand` and `ProtocolTransfer`, and
    `fchem-registry::comparable`.
  - §8.7 G-ID-70; §30.5 Tg text; §50.1.
- **IDs:**
  - Gate and planted defect: G-ID-70, PD-176.
  - Refusal code: `FCHEM-ID-ESTIMAND-MISMATCH`.
  - Decision record: ADR-073.
  - Bead: BD-454.
- **Cross-references:**
  - I-D's D07 (native-file normalization).
  - I-S1's S08 (slot quantity semantics, §12.3), which references the same object.

### EP-27: quality versus authenticity versus independence
- **Disposition:** Applied with correction.
- **What was applied.**
  - The three fields are split, and each observation lists its authorized uses.
  - The legacy-attestation import path is designed: graded source authenticity, no false prospective label, and no
    holdout for a model whose lineage touched the observation.
- **The correction: positive K-OBS authority stays deny-all.**
  - Positive authority for legacy observations stays deny-all with the other modes until OPEN-CLM-01. This is R1's
    ruling, and the review asks for its strictness to be kept.
  - The acceptance arm "a historical calibrated observation can serve as an honestly labelled anchor" therefore holds
    now for `Estimated` anchored contrasts. Measured origin and INV-CLM-13 are unchanged.
  - The same observation gets a `Validated` K-OBS colour only once a witness mechanism is approved.
- **Sections:** §7.1 K-OBS; §7.2 A3 and A13.
- **IDs:**
  - Refusal code: `FCHEM-CLM-OBSERVATION-USE`.
  - Decision record: ADR-074.
  - Bead: BD-455, which follows BD-151.

## Registers touched (no counts edited)

- **§29.6 refusal catalogue.**
  - GYM row: `-SCORE-REPRESENTATION` and `-CENSORED-SCOPE`.
  - CLM authority row: now clauses A1–A13, adding `-SELECTION-NOT-COVERED`, `-OBSERVATION-USE` and
    `-EXPOSED-BENCHMARK`.
  - CLM use row: `-NO-IMPLICATION`, `-ENDPOINT-SCOPE` and `-SOURCE-DOUBLE-COUNT`.
  - ID row: `-REFERENCE-SCOPE` and `-ESTIMAND-MISMATCH`.
  - All ten codes were grepped as new. §7.6 lists the CLM and ID codes. §0.3 now cites A1–A13.
- **§50.1 and §50.2.** G-DATA-04 restated; G-DATA-70 and -71; G-ID-04 restated; G-ID-70; G-CLM-03 extended;
  G-CLM-70…74; G-GYM-70.
- **§53.1.** OPEN-CLM-70 added; OPEN-DATA-04, OPEN-ID-04 and OPEN-VV-10 restated.
- **Appendix J:** ADR-070…074.
- **Appendix K rows.**
  - INV-CLM-70…73 and NL-70, -71.
  - G-CLM-70…74, G-DATA-70, -71, G-GYM-70 and G-ID-70.
  - OPEN-CLM-70, ADR-070…074 and PD-170…179 (PD block per the lead's note; PD-01…66 and other three-digit blocks
    were checked first, and no PD-17x existed).
  - The ten FCHEM codes.
  - Restated meanings: INV-CLM-03, -04, INV-ID-05, NL-07, G-ID-04, INV-RUNG-16 and INV-WEDGE-05.
- **Appendix A:** Ambiguity set, EndpointValidation, Estimand, GrantSet, MeasurementModel, OperationGrant,
  PredictiveGuarantee, Rank-only, SelectionPolicy and Uncertainty source graph, plus a restated UsePermission.
- **§55.1:** the WP-05 description only.
- **§56.**
  - BD-450 (M0); BD-451…454 (M1); BD-455…460 (M2); three §56.6 rows.
  - BD-047, BD-126, BD-129 and BD-134 texts updated.
  - A python topological check over the §56 tables found every dependency in an earlier row.
- **Not touched:** no §51 kill and no §53.2 owner item. INV-CLM-71 requires an owner-approved ADR per future
  amendment, but needs no ruling now.

## Consolidation notes

1. Count lines were left unedited, as the brief requires. They will need regenerating at consolidation:
   - §50.0: Claims, Data, Identity, Gym and Total;
   - §53.0: Identity/claims;
   - the Appendix K headers and total;
   - §56.0 "first 193 units" and "the R3 review minted no bead";
   - the §56.1 graph facts.
2. §55.1 "Draws on" is stale for the new edges, which was not edited:
   - WP-05 → WP-28 (BD-450 on BD-059);
   - WP-03 → WP-05 and WP-08 (BD-453);
   - WP-09 → WP-05 (BD-454);
   - WP-06 → WP-22 (BD-459);
   - WP-19 → WP-05 (BD-460).

   My beads have no dependents yet. At regeneration, BD-142 and BD-143 (and the M2 exit) should gain the edges to them.
3. G-RUNG-06's "above `SeedPrior`" (§50.2) is left to EP-15 (I-EP2). INV-CLM-12 and the §7.6 `fix` text are left to
   EP-21 (I-EP2).
4. NL-05 is restated twice, consistently: §7.4 (mine, "measured, measured-derived or reference") and §32.8 (I-D, the
   role-and-root lint). Consolidation may keep one with an "also" pointer.
5. The admission clauses are now A1–A13. A12 and A13 are mine; no other integrator added a clause.
6. I-D's ADR-090…099 and I-EP2's ADR-08x have no Appendix J rows yet; mine sit after ADR-019.
7. The `"permission"` field in the §56.0 e2e log line is BD-018's fixed name. It was kept, and now carries the
   `GrantSet`.
8. The prior §6 notation `UsePermission` is kept as an unordered label so that the roughly 90 occurrences need no
   rename. The ordinal proof rule is gone (INV-CLM-70), and every "Rank-capped" now reads "Rank-only".
