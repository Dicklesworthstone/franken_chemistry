# R3X second-pass audit V1: the central contract change, EP-01–EP-04, EP-11–EP-14, EP-24–EP-27, S22

Auditor V1. Plan: `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, 14,476 lines, byte-identical to
`planning/reviews/snapshots/PLAN_R3.md` (checked with `cmp`). Line numbers below are raw plan lines. Integrator log:
`R3X_I-EP1_INTEGRATION.md`. Known findings cited, not re-reported: R4-cc_4-01 (weakest-input wins on every axis),
-04 (GR-3 margin), -05 (NL-05), -07 (GR-3 "GR-2 plus"), -08 (§54.3 form/grant mix). Helper scripts:
`$TMPDIR/V1/ms.py` (multi-line regex over the plan), `checks.py`, `crps.py`, `wc.py`, `uniq.py` (every "old text"
below was confirmed to occur exactly once, or is qualified by its line).

**Summary.** 14 entries: 8 FULLY REFLECTED, 4 RESIDUE, 1 GAP, 1 SUBOPTIMAL, 0 WRONG. 18 findings: 1 High, 9 Medium,
8 Low. The core machinery is in place and sound: unordered grants, IR rules, `PredictiveGuarantee`, endpoint
validation, the joint source graph, scoped measurement models, estimands, proper scores, missingness, hierarchies,
threat models, ambiguity sets and the K-OBS split. The planted selection test exists (G-CLM-71, PD-170, M1 and M4).
What survives is the old ladder vocabulary in examples, journey tables, refusal codes, the passport schema, NL-10 and
the MLIP summary, plus three places where the selection policy does not reach: the ER-V registration (§10), VOI
(§27.4) and the discard rule (§26.4).

## 1. Verdict table

| Entry | Verdict | Where it landed (§ and IDs) | Acceptance test ID(s) | Findings |
|---|---|---|---|---|
| Central contract change (evidence rule, measurement origin, campaign stopping) | RESIDUE | §6.0 rules 1–6 (909–936); NL-07, NL-70, NL-71; §36.8 roles; §7.6 `EvidenceActionPlan`; §26.5 `CampaignObjective` | G-CLM-03 (M0), G-CLM-72/PD-172 (M2), G-DATA-97 (M1), G-CLM-06/PD-187 (M1), G-GYM-81 (M2) | V1-10 (High), V1-13; R4-cc_4-01, -05 known |
| EP-01 Predictive guarantees, selection scope | GAP | §6.4 selection DESIGN (1066–1079); `PredictiveGuarantee`, `SelectionPolicy`; GR-4; A12 (1260); NL-71; INV-CLM-72; L13; OPEN-CLM-70; §26.4; §27 lane table; §27.3; NS-05; BD-451; ADR-072 | G-CLM-71/PD-170 (M1 fixture; M4 K-PROMO); BD-451 property test | V1-01, V1-02, V1-03, V1-04 |
| EP-02 Operation-scoped grants | RESIDUE | §6.3 (`UsePermission` no `Ord`, `OperationGrant`, private `GrantSet`); §6.4 GR-0…GR-8, IR-1…IR-4; INV-CLM-70; `check-chem-claims` rule 8; BD-450; ADR-070; glossary | G-CLM-70/PD-171 (M0); BD-450 compile-fail and IR property tests | V1-05, V1-06, V1-07, V1-08, V1-09, V1-14, V1-15; R4-cc_4-01, -04, -07, -08 known |
| EP-03 `ComposedEvidence` vs `EndpointValidation` | FULLY REFLECTED | §6.7 DESIGN (1126–1138); GR-8; NL-70; §6.0 rule 2; §48.12 X-Est; rule 8; BD-459; ADR-071 | G-CLM-72/PD-172 (M2 fixture, M4 live); G-CLM-03 rerun in BD-459 | none new (V1-05's last clause is wording); R4-cc_4-01 known |
| EP-04 Joint uncertainty source graph | RESIDUE | §6.7 joint-graph DESIGN (1140–1153) and Shared-uncertainty row; `SourceContribution`; `fchem-claim::budget`; INV-CLM-73; §12.3; BD-452 | G-CLM-73/PD-173, PD-174 (M1) | V1-10 (NL-10 "weakest … uncertainty"), V1-16 (14.15 → 14.16) |
| EP-11 Scoped reference uncertainty | FULLY REFLECTED | §8 table; §8.4 `MeasurementModel`, `UncertaintyComponent`, `ReferenceScope`, C128 formulas; A6; INV-ID-05; OPEN-ID-04; BD-453 | G-ID-04/PD-175 (M1) | none |
| EP-12 Representation-proper scores | SUBOPTIMAL | §10.1 `PredictiveRepr`, `Measurand`; §10.2 table and DESIGN; `FCHEM-GYM-SCORE-REPRESENTATION`; BD-456 | G-DATA-04 (M2) | V1-16 (CRPS example and BD-456 unit test omit the tail convention they depend on) |
| EP-13 Missingness contract | FULLY REFLECTED | §10.1 `MissingnessContract`; §10.2 DESIGN; OPEN-DATA-04 default; §9.6 kept as fallback; BD-456 | G-DATA-70/PD-177 (M2) | V1-16 (Low: simulated values stated as the world's) |
| EP-14 Dependence hierarchies | FULLY REFLECTED | §10.4 `DependenceDesign` DESIGN; connected components kept as default; BD-457 | G-DATA-71 (M2) | V1-16 (Low: "predictive SD 2.24" omits mean uncertainty) |
| EP-24 Contamination as a blind-evaluation threat | FULLY REFLECTED | §27.1 `EvaluationThreatModel`; A13; L16; CGO-03 relabelled with independent numerical check; BD-458 | G-GYM-70/PD-179 (M2) | none |
| EP-25 Declared ambiguity sets | FULLY REFLECTED | §11.3 DESIGN, `AmbiguitySet`, `AssumedAmbiguity`; §27.4 "robustly bounded"; BD-460 | G-CLM-74/PD-178 (M2) | none |
| EP-26 Semantic estimands | FULLY REFLECTED | §8 table; §8.1 `Estimand`, `ProtocolTransfer`, `comparable()`; INV-ID-04; BD-454 | G-ID-70/PD-176 (M1) | none |
| EP-27 Quality vs authenticity vs independence (Applied with correction) | FULLY REFLECTED | §7.1 K-OBS (1231); A3 legacy-attestation mode (1251); A13; BD-455 | G-CLM-04 K-OBS arm (M2); BD-455 property tests | V1-17 (Low: name the review's three arms). Correction verified right (below) |
| S22 Validated upgrades, not permanent method ceilings | RESIDUE | §6.0 rule 4; INV-CLM-71; `registries/permission_policy.toml`; §14.4; §17.5 transfer row; INV-RUNG-14; §18.3; §39.8; §48.12; ADR-071 | G-CLM-72 (test-only policy fingerprint, BD-157/BD-459); rule 8 | V1-11, V1-12 |

**EP-27 correction check.** The integrator kept positive K-OBS authority deny-all for legacy observations until
OPEN-CLM-01, as R1 ruled. The review itself says "Keep the strict confirmation policy", so the correction keeps the
review's intent. Its anchor arm still holds now, through `Estimated` anchored contrasts. A3 (1251) states the legacy
mode: graded authenticity, no prospective or blind label, and no holdout for a model whose lineage touched the
observation. The correction is right and loses nothing.

## 2. Findings

### R3XA-V1-01 | Medium | EP-01 (consistency with EP-03 and GR-4) | lines 1830, 1971, 1192, 10055, 6881, 10783

**Problem.** The ER-V design that produces every K-PROMO receipt never registers the `PredictiveGuarantee` that A12
and GR-4 check. §10.1's `ForecastRegistration` has no selection or guarantee field. §10.5's design list, G-CLM-05
(§6.9 and §50.2), G-WEDGE-04 row 4 and §54.6 list "frame, estimand, one unit per dependence block, success predicate,
p₀, p₁, power", with no scope and no covered selection policies. An implementer who builds G-CLM-05 from §10 produces
receipts that A12 must refuse. This fails closed, so it is a liveness and consistency defect, not a soundness hole.
Nothing in §10 says that a fixed random sampling rule covers `RandomFromFrame` only.

Old (1830):
```
    pub family: ForecastFamilyId,               // model × regime × endpoint × horizon: the scoring segment
```
New:
```
    pub family: ForecastFamilyId,               // model × regime × endpoint × horizon: the scoring segment
    pub guarantee: PredictiveGuarantee,         // scope and covered SelectionPolicy set the receipt binds (A12,
                                                //   §6.4): RandomFromFrame unless the frozen policy's picks are the
                                                //   scored population (§27.3; R3X review, EP-01)
```

Old (1971):
```
and the planned power (default ≥ 0.80 at p₁). Every allocated unit stays in the denominator: a refusal, an unusable
```
New:
```
and the planned power (default ≥ 0.80 at p₁); and the `PredictiveGuarantee` the receipt will bind (A12): its scope and
the selection policies its sampling law covers, `RandomFromFrame` alone unless the frozen `OptimizerSelected` policy's
picks are the sampled and scored population (§6.4, §27.3; R3X review, EP-01). Every allocated unit stays in the
denominator: a refusal, an unusable
```

Old (1192, the whole row):
```
| G-CLM-05 | ER-V promotion per regime: the registered §10.5 design and its one-sided exact (Clopper–Pearson) test at the allocated αᵣ over independent dependence blocks, plus P-FCHEM-ADMIT-1 | M4 |
```
New:
```
| G-CLM-05 | ER-V promotion per regime: the registered §10.5 design, with the `PredictiveGuarantee` it binds (A12), and its one-sided exact (Clopper–Pearson) test at the allocated αᵣ over independent dependence blocks, plus P-FCHEM-ADMIT-1; an `OptimizerSelected` query against a receipt whose guarantee lists only `RandomFromFrame` refuses `FCHEM-CLM-SELECTION-NOT-COVERED` (G-CLM-71's M4 arm) | M4 |
```

Old (10055): `The registered §10.5 design (frame, estimand, one unit per dependence block, success predicate, p₀, p₁, power): one look`
New: `The registered §10.5 design (frame, estimand, one unit per dependence block, success predicate, p₀, p₁, power, and the bound PredictiveGuarantee with its covered selection policies, A12): one look`

Old (6881): `the registered §10.5 G-CLM-05 design (frame, estimand, one unit per dependence block, success predicate, p₀, p₁, planned power) registered before outcome access and passed`
New: `the registered §10.5 G-CLM-05 design (frame, estimand, one unit per dependence block, success predicate, p₀, p₁, planned power, and the PredictiveGuarantee with its covered selection policies, A12) registered before outcome access and passed`

Old (10783): `G-CLM-05: the registered §10.5 design (frame, estimand, one unit per dependence block, success predicate, p₀, p₁, planned power), registered before outcome access on a cohort`
New: `G-CLM-05: the registered §10.5 design (frame, estimand, one unit per dependence block, success predicate, p₀, p₁, planned power, and the PredictiveGuarantee with its covered selection policies, A12), registered before outcome access on a cohort`

**Acceptance test.** G-CLM-71's M4 arm already exists; the G-CLM-05 row above names it.

### R3XA-V1-02 | Medium | EP-01 × EP-16/EP-17 (consistency) | lines 4810, 4814, 4820, 10046, 11677, App. K after 14152

**Problem.** §27.4's decision-focused VOI and §26.5's campaign loop compute an action's decision value from beliefs
about candidates the campaign itself chose. They never say which guarantee those beliefs rest on. G-GYM-08 has no
selection arm. Take a predictor that is marginally truthful but overpredicts by 100 units on a 1% island. VOI fed by
it values confirming island picks and can STOP on a dominance verdict that the island manufactured. The brief's
consistency item, that EP-01 be carried by VOI, is not met.

Old (4810):
```
for a laboratory deployment need prospective calibration of the probabilities, losses and effects first (GF-10).
```
New:
```
for a laboratory deployment need prospective calibration of the probabilities, losses and effects first (GF-10).
Beliefs about a campaign-selected candidate are `OptimizerSelected` queries (§6.4, NL-71). A decision value, dominance
verdict or STOP that rests on a grant whose `PredictiveGuarantee` does not list the campaign's policy is labelled
"exploratory: selection not covered", and the recommendation it supports keeps that label until selected-candidate
confirmation (§27.3), itself a candidate action, covers it (R3X review, EP-01, EP-17).
```

Old (4814): `95 % paired lower bound > 0 (X4 §2 F), in three arms:` New: `95 % paired lower bound > 0 (X4 §2 F), in four arms:`

Old (4820):
```
rare high-cost failure mode, both score worse than the honest policy under the registered loss. A deliberately
```
New:
```
rare high-cost failure mode, both score worse than the honest policy under the registered loss; (d) selection
(PD-120): on a planted world whose predictor is exact on 99% of the frame and overpredicts utility by 100 units on a
1% island, a policy that values assays from marginal grants and stops on its own picks has higher realized regret than
the honest policy, which labels its recommendation "exploratory: selection not covered" until its picks pass
selected-candidate confirmation (R3X review, EP-01). A deliberately
```

Old (10046): `95% paired lower bound > 0, three arms (§27.4; R3X review, EP-17):` New: `95% paired lower bound > 0, four arms (§27.4; R3X review, EP-17, EP-01):`
Old (10046): `(c) PD-186's gaming policies (false decision to stop early; ignoring a rare high-cost failure) score worse than the honest policy | Seeded campaigns |`
New: `(c) PD-186's gaming policies (false decision to stop early; ignoring a rare high-cost failure) score worse than the honest policy; (d) PD-120's selection arm: a policy that values or stops on uncovered OptimizerSelected beliefs over a planted 1% overprediction island scores worse than the honest policy, whose recommendation stays labelled until confirmed | Seeded campaigns |`

Old (11677): `G-GYM-08's three arms (§27.4; R3X review, EP-17):` New: `G-GYM-08's four arms (§27.4; R3X review, EP-17, EP-01):`. Then, after the bead's arm (c), add: `(d) PD-120's selection arm on the planted island (property test: no VOI recommendation built from an uncovered selection loses its label);`

App. K, insert after the PD-66 row (14152):
```
| PD-120 | a VOI policy that values or stops on beliefs about its own picks drawn from a marginal guarantee | §27.4 (G-GYM-08) |
```

### R3XA-V1-03 | Low | EP-01 | lines 4525–4526, 4320

**Problem.** The discard rule lets a population rank record, valid for `RandomFromFrame`, remove candidates the optimizer
proposed. That is the use NL-71 and INV-CLM-72 forbid. The verdict-reason list has no reason for "selection not
covered".

Old (4525–4526):
```
- **Discard rule.** Reorder freely; discard only on a passed rank-agreement record for that rung and edit class
  (G-CLM-01; robotics FROB-REF-537), which is why IW-14's funnel is not the default shape.
```
New:
```
- **Discard rule.** Reorder freely; discard only on a passed rank-agreement record for that rung and edit class whose
  `PredictiveGuarantee` lists the campaign's `OptimizerSelected` policy (G-CLM-01, INV-CLM-72; robotics
  FROB-REF-537); otherwise a candidate is deprioritized, never discarded, and stays in the denominator. This is why
  IW-14's funnel is not the default shape (R3X review, EP-01).
```

Old (4320): `a cell with no usable input is `indeterminate` and names the reason (invalid, out-of-domain, refused, cancelled, missing data) |`
New: `a cell with no usable input is `indeterminate` and names the reason (invalid, out-of-domain, refused, selection not covered, cancelled, missing data) |`

### R3XA-V1-04 | Low | EP-01 (acceptance test optimality) | lines 1189, 11551, App. K after 14152

**Problem.** G-CLM-71's honest arm does not say how the honest predictor's error relates to the selection, and the gate
tests only the island mechanism. The ordinary selection failure is the winner's curse, and it needs no island. I
recomputed it (`wc.py`, 3,000 seeds). A predictor with unbiased noise on the truth (ŷ = y + e, e ~ N(0, 1), truth
SD 1) passes a random 37-unit holdout in every seed. Its top 37 of 10⁵ candidates succeed at |e| ≤ 3 with per-unit
rate 0.726, and reach ≥ 34/37 in 0.47% of seeds. A predictor calibrated on its own score (y = ŷ + ε, ε independent
of ŷ) keeps 0.997 on its picks and passes in 100% of seeds; the exact pass probability is 0.9999967. If an implementer
plants the honest arm as ŷ = y + e, the honest arm fails whenever the truth spread is small.

Old (1189): `An honest predictor passes selected-candidate confirmation (P[≥ 34/37] > 0.9999 at per-unit success 0.997) | M1 grant-layer fixture; M4 with K-PROMO |`
New: `An honest predictor, calibrated on its own score (y = ŷ + ε, ε ~ N(0, 1) independent of ŷ and of the selection), passes selected-candidate confirmation (P[≥ 34/37] > 0.9999 at per-unit success 0.997). Winner's-curse arm (PD-121): a predictor with unbiased noise on the truth (ŷ = y + e, e ~ N(0, 1), truth SD 1) passes the random holdout, but its top 37 of 10⁵ candidates succeed at about 0.73 per unit and reach ≥ 34/37 in under 1% of seeds, so the selected-candidate claim refuses with no island planted | M1 grant-layer fixture; M4 with K-PROMO |`

Old (11551): `the honest predictor passes)` New: `the honest, score-calibrated predictor passes; PD-121's winner's-curse arm refuses its top 37 of 10⁵ at truth SD 1)`

App. K, insert after the PD-66 row:
```
| PD-121 | an unbiased-noise predictor's top picks scored as if unselected (winner's curse) | §6.9 (G-CLM-71) |
```

### R3XA-V1-05 | Medium | EP-02 (and EP-03 wording) | lines 1157–1160, 2810–2811

**Problem.** The §6.7 chain example is a normative DESIGN example, and it still reads as a ladder. A measured
k, ρ, c_p set "lifts it to `AnchoredDelta`", with no contrast record. GR-3 needs a measured anchor *and* a passed
G-CLM-01 contrast record for the edit class. "drops `Rank` to `Prior`" mixes the form axis with the grant label
(cf. R4-cc_4-08). §16's calibration bullet repeats the anchor-only route.

Old (1157–1160):
```
chain is `Rank`, ER-E0, inside the GC rank record's family only; a measured k, ρ, c_p set with stated uncertainty lifts
it to `AnchoredDelta` for in-family contrasts. A Gibson–Ashby step across densities drops `Rank` to `Prior`
compositionally; a whole-chain endpoint record on held-out measured foams across densities, of the kind G-WEDGE-02 (1)
runs, earns the chain's endpoint its own grant under GR-8 without lifting the Gibson–Ashby slot.
```
New:
```
chain holds a family-scoped `RankGrant`, ER-E0, inside the GC rank record's family only. A measured k, ρ, c_p set with
stated uncertainty supplies GR-3's anchor; the chain holds a `ContrastGrant` for in-family contrasts only once a
contrast record for that edit class passes both G-CLM-01 arms (GR-3). Across densities a Gibson–Ashby step is not a
declared monotone map, so the form drops to `Prior` and the composite holds only `PriorUse` (INV-RUNG-05); a
whole-chain endpoint record on held-out measured foams across densities, of the kind G-WEDGE-02 (1) runs, earns the
chain's endpoint its own grant under GR-8 while the Gibson–Ashby slot keeps its own grants (NL-70; R3X review, EP-02).
```

Old (2810–2811):
```
  a calibrated interpolator: SeedPrior, or AnchoredDelta within a measured family. Rank across different densities
  drops to SeedPrior under INV-RUNG-05. Pneumatic (air-flow) contributions are excluded (OPEN-RUNG-06).
```
New:
```
  a calibrated interpolator: `PriorUse`, and a `ContrastGrant` within a measured family once that family's contrast
  record passes (GR-3, G-CLM-01). A ranking across different densities holds only `PriorUse` (INV-RUNG-05).
  Pneumatic (air-flow) contributions are excluded (OPEN-RUNG-06).
```

**Acceptance test.** BD-450's per-constructor unit tests; add the arm "a measured anchor with no passed contrast record
yields no `ContrastGrant`" to BD-450's GR-3 unit test.

### R3XA-V1-06 | Medium | EP-02 | lines 1167, 2315–2317

**Problem.** "`Rank` survives" is the old ladder fall-through, where a failed contrast falls one rung down. Under
§6.4 an `Unstated` anchor is a NoClaim load-bearing input, so GR-0 refuses the contrast. A `RankGrant` exists only if
GR-2's own rank record holds. No rule grants "everything below" (§6.4). §12.3 is the handoff contract implementers
read, and its line 2315 is also 167 characters long.

Old (1167): ``An `Unstated` anchor makes the absolute value NoClaim; `Rank` survives (B2 inv. 5).``
New: ``An `Unstated` anchor makes the absolute value NoClaim, so GR-0 refuses the contrast; a `RankGrant` remains only where GR-2's own rank record holds for the family, never as a fall-back from the refused contrast (§6.4; R3X review, EP-02).``

Old (2315–2317):
```
takes the conservative bound. An anchor with `Unstated` uncertainty makes the absolute value NoClaim; its Rank use survives (B2 §5.2 inv. 5). A Rank claim travels to a
downstream quantity only along a declared monotone map with the other inputs fixed or bounded (DR-X3-09); otherwise
it drops to SeedPrior (INV-RUNG-05). Gibson–Ashby across differing densities is the standard example of a map that
```
New:
```
takes the conservative bound. An anchor with `Unstated` uncertainty makes the absolute value NoClaim and refuses the
contrast (GR-0); a `RankGrant` remains only where its own GR-2 record holds, never as a fall-back between grant kinds
(§6.4; R3X review, EP-02). A `RankGrant` travels to a downstream quantity only along a declared monotone map with the
other inputs fixed or bounded (DR-X3-09); otherwise the downstream quantity holds only `PriorUse` (INV-RUNG-05).
Gibson–Ashby across differing densities is the standard example of a map that
```

### R3XA-V1-07 | Medium | EP-02 (residue in journey summaries) | lines 7051, 7406, 7414

**Problem.** Both journey tables still head the claim column "max permission". That is the ladder maximum, and it
reads one permission per stage. J-B stage 6 reads "AnchoredDelta at most".

Old (7051): `| # | Stage | Physics | Owner | FrankenSim module (worker) | Status | Claim class: origin · form · max permission · rung |`
New: `| # | Stage | Physics | Owner | FrankenSim module (worker) | Status | Claim class: origin · form · permitted uses (policy v1; a set of grant kinds, none above another, §6.4) · rung |`

Old (7406): `| # | Stage | Physics | Owner | Status | Claim class: origin · form · max permission · rung | Refusal |`
New: `| # | Stage | Physics | Owner | Status | Claim class: origin · form · permitted uses (policy v1; a set of grant kinds, none above another, §6.4) · rung | Refusal |`

Old (7414): `Computed from a measured curve · Estimated in band · AnchoredDelta at most`
New: `` Computed from a measured curve · Estimated in band · `AnchoredDelta` after its G-CLM-01 record (GR-3); no `AbsoluteThreshold` ``

### R3XA-V1-08 | Medium | EP-02 | lines 14241, 1362, 5138

**Problem.** `FCHEM-CLM-PERMISSION-EXCEEDED` is defined in Appendix K as "Use above the claim's granted permission",
which is an ordering. It also overlaps `FCHEM-CLM-NO-IMPLICATION` (§6.4: "A request no held grant supports refuses
with `FCHEM-CLM-NO-IMPLICATION`"). An implementer cannot tell which code to raise.

Old (14241): `| FCHEM-CLM-PERMISSION-EXCEEDED | Use above the claim's granted permission | §7.6 (also §29.6) |`
New: `| FCHEM-CLM-PERMISSION-EXCEEDED | A use of a held grant kind outside that grant's scope (separation, edit class, threshold, margin, population); a kind no held grant supports is NO-IMPLICATION | §7.6 (also §29.6) |`

Old (1362): ``| FCHEM-CLM-* use | `PERMISSION-EXCEEDED`, `COMPILATION-CAP`,``
New: ``| FCHEM-CLM-* use | `PERMISSION-EXCEEDED` (a use outside the scope of every held grant of its kind; a kind no held grant supports is `NO-IMPLICATION`, §6.4), `COMPILATION-CAP`,``

Old (5138): `FCHEM-CLM-PERMISSION-EXCEEDED · -COMPILATION-CAP`
New: `FCHEM-CLM-PERMISSION-EXCEEDED (a use outside the scope of every held grant of its kind, §6.4; EP-02) · -COMPILATION-CAP`

### R3XA-V1-09 | Medium | EP-01, EP-02 | lines 5056, 5060, 11227

**Problem.** The `fchem.passport.v1` example has one `"permission":"Rank"` field. It carries no grants, no grant
scope, no guarantee scope, no selection policy and no policy version. §6.4 (1067) requires that "the passport prints
the guarantee's scope". BD-450 and BD-451 log a `GrantSet`, a policy fingerprint and a selection digest, yet the
§56.0 e2e log line still fixes a `"permission"` field. Implementers copy these schemas.

Old (5056): ``steps suffice, and a `NoKnownIdentifyingAction` result is printed as such (R3X review, EP-21).``
New:
```
steps suffice, and a `NoKnownIdentifyingAction` result is printed as such (R3X review, EP-21). The passport prints
the `GrantSet` with each grant's scope, the `PredictiveGuarantee`'s scope and covered selection policies, and the
permission-policy version; it never prints a single permission level (§6.4; R3X review, EP-01, EP-02).
```

Old (5060):
```
 "form":"Absolute","permission":"Rank","domain":"inside","determinism":"C1","provenance":"b3:5e1c…",
```
New:
```
 "form":"Absolute","grants":[{"kind":"Rank","family":"…","separation":"…"}],"policy":"v1",
 "guarantee":{"scope":"Marginal","selection":["RandomFromFrame"]},"domain":"inside","determinism":"C1",
 "provenance":"b3:5e1c…",
```

Old (11227):
```
 "refusal":null,"colour":"Verified","permission":null,"budget":{"wall_s":0.004,"rss_mib":12,"cores":1},
```
New:
```
 "refusal":null,"colour":"Verified","grants":["AbsoluteThreshold"],"policy":"v1",
 "budget":{"wall_s":0.004,"rss_mib":12,"cores":1},
```
A `Verified` K-VER enclosure holds GR-7's `ThresholdGrant`, so `null` was also wrong. BD-018's schema check
validates the new field names.

### R3XA-V1-10 | High | Central contract change (evidence and measurement-origin rules), EP-04; extends R4-cc_4-01 | lines 6522, 6616, 13251, 6657

**Problem.** These are new locations of R4-cc_4-01's defect. NL-10 is a binding ledger rule, and it says "A fitted
card inherits the weakest origin, tier and uncertainty of its inputs". That contradicts three rules:
- **§6.0 rule 5** ("A fitted law remains a calibrated model") and §32.7 item 4 (5949: `ConstitutiveFit` cards carry
  `origin = Calibrated`). The "weakest origin" of measured inputs is `Measured`.
- **EP-04's joint graph.** "Weakest … uncertainty" is a max-of-inputs rule. NL-10's own next sentence compiles the
  uncertainty over named sources.
- **INV-CLM-70** (no minimum over uses). The §36 table says "never stronger than its weakest input", and §36.8 makes
  "admissible uses … the minimum over its load-bearing chain".

An implementer who writes NL-10's test would follow the first clause. "Tier" is the licence tier (§33), where "most
restrictive" is meaningful.

Old (6616): ``| NL-10 | A fitted card inherits the weakest origin, tier and uncertainty of its inputs; fits on computed or Shadow inputs go to `ledger/computed` only.``
New: ``| NL-10 | A fitted card's origin is `Calibrated` with role `ConstitutiveFit` whatever its inputs' origins (§6.0 rule 5; §32.7 item 4); it takes the most restrictive licence tier of its inputs (§33) and holds only the grants its inputs and its own records support (NL-07); fits on computed or Shadow inputs go to `ledger/computed` only.``
(The rest of the NL-10 row, from "Its uncertainty is compiled over the inputs' named sources", stays.)

Old (6522): ``| A fitted card is never stronger than its weakest input | **DESIGN** | Origin, tier and role propagate;``
New: ``| A fitted card holds only what its inputs and its own fit records support | **DESIGN** | Origin becomes `Calibrated` with role `ConstitutiveFit` (§6.0 rule 5); the most restrictive licence tier propagates;``
(The rest of the row stays.)

Old (13251): `| NL-10 | A fitted card inherits the weakest origin, tier and uncertainty of its … | §36 |`
New: `| NL-10 | A fitted card is Calibrated (ConstitutiveFit), takes its inputs' most restrictive tier, and compiles … | §36 |`

Old (6657):
```
- **Eligibility.** A record's admissible uses and destination are the minimum over its load-bearing chain (§32.7 item
```
New:
```
- **Eligibility.** A record's admissible uses and destination are those every step of its load-bearing chain admits
  (an intersection, not a minimum; §32.7 item
```

**Acceptance test.** Add to G-DATA-97 (BD-557, M1): "a Prony fit on measured, chemdb-eligible DMA inputs is sealed
with `origin = Calibrated` and refused as `Measured`; its budget equals the joint-graph compilation, not the largest
input uncertainty".

### R3XA-V1-11 | Medium | S22 (residue in summary) | lines 3241, 3318, 3331–3332

**Problem.** The §18 rung table still sets a permanent MLIP limit: "SRM-QM and SR3 slots only, at ≤ their
permission". That is the "opens no new slot forever" form S22 replaced, written as a permission order. §18.3 now
gives a consuming-law route. §18.3's own wording "permission never exceeds" and "never exceed their source" is also
ladder phrasing for an NL-07 intersection.

Old (3241): `SRM-QM and SR3 slots only, at ≤ their permission`
New: `SRM-QM and SR3 slots under permission policy v1, holding only grants the imitated source supports (NL-07); a new observable only through a new consuming-law contract and its own admission (§18.3)`

Old (3318): `its permission never exceeds the source it imitates (NL-07)`
New: `it holds only the grants its source supports (NL-07)`

Old (3331–3332):
```
  own SR1–SR3 outputs for fs-surrogate/fs-bo search (E027) take the same gate and never exceed their source by
  composition;
```
New:
```
  own SR1–SR3 outputs for fs-surrogate/fs-bo search (E027) take the same gate and, by composition, hold only grants
  their source supports (NL-07);
```

### R3XA-V1-12 | Low | S22 | lines 919, 2276, 2553, 2655, 2783, 2977, 3166

**Problem.** INV-CLM-71 is universal: every permission ceiling is a policy-v1 row. §6.0 rule 4 lists only §14.4,
§17.7, §18.3, §39.8 and §48.12, and six table columns titled "Ceiling" or "Claim ceiling" in §12 and §14–§17 carry no
policy label. A reader takes them as method-name ceilings. §12.3 already shows the right form: "Uses until admitted
(permission policy v1; each a separate grant, §6.4)". The SRM-QM "Ordinal ceiling" (§18.1, App. E, ADR-062) is a
form limit derived from barrier-error amplification, so it is left as is.

Old (919): `4. **Future methods (INV-CLM-71).** The permission ceilings stated in this plan (§14.4, §17.7, §18.3, §39.8, §48.12)`
New:
```
4. **Future methods (INV-CLM-71).** The permission ceilings stated in this plan (§14.4, §17.7, §18.3, §39.8, §48.12,
   and every "Ceiling" or "Claim ceiling" column of §12 and §14–§18)
```

Header replacements (each old text unique):
- 2276 `| W | Workload | Simulated time | One-hour runs | Feeds slot | Ceiling | Status |` → `| W | Workload | Simulated time | One-hour runs | Feeds slot | Ceiling (policy v1) | Status |`
- 2553 `| Item | Content | Claim ceiling | Source |` → `| Item | Content | Claim ceiling (policy v1, §6.0 rule 4) | Source |`
- 2655 `| Ceiling | Rank (beside R∅ and Null-R) | meta §1.3 |` → `| Ceiling (policy v1) | Rank (beside R∅ and Null-R) | meta §1.3; §6.0 rule 4 |`
- 2783 `| Module | Model | Where it runs | Ceiling | Gate |` → `| Module | Model | Where it runs | Ceiling (policy v1) | Gate |`
- 2977 `| Term | Providers | Ceiling until admitted |` → `| Term | Providers | Ceiling until admitted (policy v1) |`
- 3166 `| Slot | MD product | Ceiling | Cheaper null it must beat | Limits |` → `| Slot | MD product | Ceiling (policy v1) | Cheaper null it must beat | Limits |`

### R3XA-V1-13 | Medium | Central contract change (campaign stopping, rule 6) | lines 405–406, 6681–6682, 7501, 7589–7590

**Problem.** Rule 6 replaced "a single guaranteed deciding measurement" with an evidence-action plan, or an explicit
absence of an identifying action. The opening abstract (10–11) and §7's refusal row (1221) were corrected. The thesis
list, the journey summary and J-B's two output statements still promise the deciding measurement. §39.8 item 4 is
normative: "the cheapest deciding sequence".

Old (405–406):
```
   deny-all `AdmissionVerifier` requiring independent, anchored measurements) or a typed refusal that names the
   measurement that would decide the question.
```
New:
```
   deny-all `AdmissionVerifier` requiring independent, anchored measurements) or a typed refusal whose `fix` is an
   `EvidenceActionPlan`, or `NoKnownIdentifyingAction` where no available action identifies the answer (§7.6; §6.0
   rule 6).
```

Old (6681–6682):
```
  C075). Its honest products are screens, comparisons, mechanism discrimination and refusals that name the deciding
  measurement. If J-B ends as refusals plus a measurement plan, the system has worked (meta §7).
```
New:
```
  C075). Its honest products are screens, comparisons, mechanism discrimination and refusals with their
  evidence-action plans (§7.6). If J-B ends as refusals plus a measurement plan, the system has worked (meta §7).
```

Old (7501): ``measurement plan**, the cheapest deciding sequence from the gap ladder (§27).``
New:
```
measurement plan**: the gap ladder's `EvidenceActionPlan` (§27.4), or `NoKnownIdentifyingAction` where no available
assay separates the alternatives (§6.0 rule 6; R3X review, EP-21).
```

Old (7589–7590):
```
measurement plan (probe tack, markers, extraction, DMA at skin temperature) plus typed refusals that name their deciding
measurements (meta §7). That is the honest output, not a system failure.
```
New:
```
measurement plan (probe tack, markers, extraction, DMA at skin temperature) plus typed refusals with their
evidence-action plans (§7.6; meta §7). That is the honest output, not a system failure.
```

### R3XA-V1-14 | Low | EP-02 wording | lines 786–787, 2765, 11580, 11975, 1773, 1789, 11652, 1283, 7792, 735, 793

**Problem.** Ladder words survive in wording only. "At most a `RankGrant`", "a grant above `PriorUse`", the
"permission-lattice meet", "Rank permission" and the §7.3 digest's stale `permission` field (§6.3 renamed it
`grants`, 1026–1027).

| Line | Old (verbatim) | New |
|---|---|---|
| 786–787 | ``slot claim holding at most a`` / ``family-scoped `RankGrant` (no contrast or threshold grant)`` | ``slot claim whose grants are`` / `` `PriorUse` and at most one family-scoped `RankGrant` (no contrast or threshold grant) `` |
| 2765 | ``Rank-only (at most a `RankGrant`)`` | ``Rank-only (`PriorUse` plus at most one family `RankGrant`)`` |
| 11580 | ``(a family-scoped `RankGrant` at most)`` | ``(`PriorUse` plus at most one family-scoped `RankGrant`)`` |
| 11975 | ``A claim holding at most a family-scoped `RankGrant`: no contrast or threshold grant`` | ``A claim whose grants are `PriorUse` and at most one family-scoped `RankGrant`: no contrast or threshold grant`` |
| 1773 | `// no DUR rung, no grant above PriorUse, never a ThresholdGrant` | `// no DUR rung, no grant other than PriorUse` |
| 1789 | ``never yields a grant above `PriorUse` `` | ``never yields a grant other than `PriorUse` `` |
| 11652 | ``a grant above `PriorUse` or a bare time string`` | ``a grant other than `PriorUse` or a bare time string`` |
| 1283 | `` `authority`, `permission` and `rung` fields, so it has no self-reference. `` | `` `authority`, `grants`, `rung` and `dur` fields, so it has no self-reference. `` |
| 7792 | `Lemmas such as the permission-lattice meet.` | `Lemmas such as grant-set intersection and the soundness of IR-1…IR-4 (§6.4).` |
| 735 | `` `Estimated` with Rank permission (AnchoredContrast against a measured in-family anchor where one exists) beside `` | `` `Estimated` with a family `RankGrant` (a `ContrastGrant` once a measured in-family anchor and G-CLM-01 exist) beside `` |
| 793 | `BET-07 decides whether GC keeps Rank permission at all.` | ``BET-07 decides whether GC earns a `RankGrant` at all.`` |

("At most one" is a count; a set of unordered kinds has no "most".)

### R3XA-V1-15 | Low | EP-02 (owner implication rule) | lines 1056, 1188

**Problem.** The owner's rule, and EP-02's own example, is "two simultaneous absolute *enclosures* imply an ordering
only when disjoint". IR-2 names only "two absolute predictive intervals … under one joint guarantee", so two disjoint
`Verified` K-VER enclosures (GR-7) have no rule and would refuse `FCHEM-CLM-NO-IMPLICATION`. That is sound, but it
loses a legitimate implication the owner stated. Model-free enclosures under one pinned convention hold
simultaneously by construction.

Old (1056): `| IR-2 | Two absolute predictive intervals, for A and B, admitted under one joint guarantee | An ordering of that pair only |`
New: `| IR-2 | Two absolute predictive intervals, for A and B, admitted under one joint guarantee, or two Verified enclosures (GR-7) under one pinned convention and applicability predicate, which hold simultaneously by construction | An ordering of that pair only |`

Old (1188): `IR-2 orders a pair whose simultaneous intervals are disjoint;`
New: `IR-2 orders a pair whose simultaneous intervals, or whose two Verified enclosures, are disjoint, and two overlapping enclosures get no order;`

### R3XA-V1-16 | Low | EP-04, EP-12, EP-13, EP-14 (numbers; recomputed with python3) | lines 1150, 11552, 1853, 11672, 1866, 1876–1878, 2029, 9993, 1939

**Problem.**
- **Independent anchors.** √(2·(10² + 0.5²)) = 14.1598, which rounds to 14.16, not 14.15.
- **CRPS example.** The 0.313 depends on a tail convention the plan does not state, which is EP-12's own point. It
  reproduces (0.3128) with linear tails to the N(0, 1) 10⁻⁵ and 1 − 10⁻⁵ quantiles (±4.265). Continuing the inner
  slope (tails at ±1.60) gives 0.295, and point masses at the outer quantiles give 0.293.
- **Three-point law.** The law needs its masses.
- **EP-13 world.** The stated values are one simulation draw. The exact expectations are complete-case 0.0911 against
  population 0.2500, calibrated 0.1305 against 0.2100, and bounds [0.0700, 0.2780]. The plan says 0.092, 0.251 and
  0.279.
- **EP-14 case.** 2.24 = √(2² + 1²) is the spread about the true mean; predicting from these data adds the mean's
  0.84, giving 2.39.

Replacements:
- 1150 `(14.15 K for the same magnitudes)` → `(14.16 K for the same magnitudes)`; 11552 `independent anchors: 14.15 K` → `independent anchors: 14.16 K`.
- 1853 `(at y = 0.3, a normal and a piecewise-linear CDF sharing the 0.1/0.5/0.9 quantiles give CRPS 0.269 and 0.313)` → `(at y = 0.3, N(0, 1) gives CRPS 0.269; a CDF linear between the same 0.1/0.5/0.9 quantiles with linear tails to its 10⁻⁵ and 1 − 10⁻⁵ quantiles, ±4.265, gives 0.313, and with the inner slope continued, ±1.60, 0.295)`.
- 11672 `CRPS 0.269 and 0.313 at y = 0.3` → `CRPS 0.269 and 0.313 at y = 0.3 under §10.2's stated tail convention (0.295 with the inner slope continued)`.
- 1866 `of a three-point law on {0, 1, 5}` → `of a three-point law with mass 1/3 on each of {0, 1, 5}`.
- 1876–1878: replace `scores 0.092 on complete` / `cases against 0.131 for the calibrated forecast 0.3, yet its population Brier is 0.251 against 0.210; its bounds over` / `the withdrawn units are [0.070, 0.279].` with:
```
scores 0.091 in
expectation on complete cases against 0.131 for the calibrated forecast 0.3, yet its population Brier is 0.250
against 0.210; its bounds over the withdrawn units are [0.070, 0.278] (one registered simulated draw gives 0.092,
0.251 and [0.070, 0.279]).
```
- 2029 and 9993 `(0.092 against a population 0.251)` → `(0.091 against a population 0.250 in expectation)`; 11672 `complete-case 0.092 against a population 0.251 refused or bounded [0.070, 0.279]` → `complete-case 0.091 against a population 0.250 in expectation, refused or bounded [0.070, 0.278]`.
- 1939 `and a single new-lab unit has predictive SD 2.24.` → `and a single new-lab unit scatters about the population mean with SD 2.24 (2.39 when predicted from these data, adding the mean's 0.84).`

### R3XA-V1-17 | Low | EP-27 (acceptance test naming) | line 11659

**Problem.** The review's three acceptance arms are covered only generically, by BD-455's property test ("no field's
value changes another's verdict") and by the authorized-use refusal. Name them:
- a historical anchor that is forbidden as a holdout;
- an authenticated but uncertain observation that is not a high-precision reference;
- a prospective witness that does not cure an invalid measurement model.

Old (11659): ``property test: no field's value changes another's verdict, and a use outside the authorized set refuses `FCHEM-CLM-OBSERVATION-USE`;``
New: ``property test: no field's value changes another's verdict, and a use outside the authorized set refuses `FCHEM-CLM-OBSERVATION-USE`; planted arms (PD-122): a legacy-attested calibrated observation anchors an `Estimated` contrast yet refuses as a holdout for the model whose fit used it (A13); an authenticated observation with an incomplete budget refuses as a same-lab high-precision reference (A6, G-ID-04); a valid prospective witness on an observation whose `MeasurementModel` fails A6 still refuses;``

App. K, insert after the PD-66 row:
```
| PD-122 | a prospective witness or authenticity grade accepted as curing an invalid measurement model | §7.2 (BD-455) |
```

### R3XA-V1-18 | Low | EP-02, EP-11 (layout) | lines 1031–1032, 1495

**Problem.** Integrated sentences run past the ~118-character wrap: 143, 168 and 156 characters (2315 is fixed in
V1-06).

Old (1031–1032):
```
+100 K offset keeps every rank while ruining every absolute value (R3X review, EP-02). `claim_class` is optional because a contrast forced into
`StatisticalObservableWithModelEvidence` borrows `LongHorizonMeanLoad`'s doctrine (DR-X4-3); `rung` is optional because a definitional quantity has numerical authority.
```
New:
```
+100 K offset keeps every rank while ruining every absolute value (R3X review, EP-02). `claim_class` is optional
because a contrast forced into `StatisticalObservableWithModelEvidence` borrows `LongHorizonMeanLoad`'s doctrine
(DR-X4-3); `rung` is optional because a definitional quantity has numerical authority.
```

Old (1495): ``D13; §34.3); it is the separate `BetweenSourceSpread` field of §34.7, with its limited uses. The generic part is UA-17, with a local fallback in `fchem-vv`.``
New:
```
D13; §34.3); it is the separate `BetweenSourceSpread` field of §34.7, with its limited uses. The generic part is
UA-17, with a local fallback in `fchem-vv`.
```

## 3. Checked and sound

**Owner implication rules.**
- **Disjoint simultaneous enclosures imply a ranking; an "absolute" label alone does not.** IR-2 (1056) requires one
  joint guarantee and disjoint simultaneous intervals. PD-171 (G-CLM-70) refuses an order from overlapping ±1 K
  intervals. The one gap is that certified enclosures are not named (V1-15).
- **±1 K accuracy can reverse every pair 0.1 K apart.** §6.3 (1030) says so. A reflection witness (ŷ = −y on a 1 K
  band) has maximum error 1.0 K and reverses all 55 pairs. Under independent errors (σ = 1/1.96 = 0.5102, SD of the
  difference 0.7216) the reversal probability at 0.1 K is Φ(−0.1/0.7216) = 0.4449, as stated (IR-2: 0.445).
  Simultaneous 95% needs z = 2.2414 each, so disjointness needs a separation of 2.287 K (IR-2: 2.29).
- **A constant 100 K bias preserves rankings and contrasts.** Kendall τ = 1.0 and the differences are unchanged
  (computed). §6.4 (1060) states the rank part. G-CLM-70 gives the common-bias model a `ContrastGrant` and no
  `ThresholdGrant`. BD-450's metamorphic test keeps the `RankGrant` and never yields a `ThresholdGrant`.
- **a + b, c + b cancellation; endpoint authority never propagates back.** §6.7 (1130–1137) states it:
  SD(â) = √(10² + 0.5²) = 10.0125, and SD(â − ĉ) = √0.5 = 0.7071. NL-70, GR-8 and G-CLM-72 (PD-172) refuse reuse of
  the receipt for a component, endpoint, version or population. BD-459 shows that components keep their grants.

**Planted selection test.** It exists: G-CLM-71 (1189; register 10060), PD-170 (14156), BD-451 (11551) and §6.4
(1072–1076), at M1 on the grant layer and M4 with K-PROMO. Its numbers are right:
- the random holdout passes at P[Bin(37, 0.99·0.9973) ≥ 34] = 0.99878, about 0.999 (0.99949 at a per-unit rate of
  0.99);
- the island is absent from 37 draws with probability 0.99³⁷ = 0.689;
- the island picks score 0/37;
- the honest arm passes at P[Bin(37, 0.9973) ≥ 34] = 0.9999967.

V1-04 tightens how the honest arm is specified.

**Other recomputed numbers that match.**
- **EP-04.** 2.83 / 3.46 / 4.00 at ρ = −0.5, and the double-count 2.39 → 2.73.
- **EP-11.** σ_L = 8.277, 1.575 and 8.073. The L-lab means with u_cal are 1.947, 1.248, 1.068 and 1.001, against
  1.671, 0.747, 0.374 and 0.053 without it. C129 gives 3.04, 6.08 and 9.12; σ_model 2.743 and 2.404; pass
  probabilities 0.993 and 0.767.
- **EP-12.** Brier 0.2401, 0.2601, 0.0001 and 0.9801. Log score 0.673, 0.713, 0.0101 and 4.605. Expected Brier
  0.2441, 0.1600 and 0.1961. The lognormal quantile is 3.602.
- **EP-14.** SE 0.1826 and 0.8367.
- **EP-25.** The tipping point is at e = 3.
- **Upstream budget.** The fs-evidence eight-term budget composes by conservative linear addition, except within
  validated covariance blocks (`frankensim/crates/fs-evidence/src/uncertainty.rs:8-11`). That is consistent with
  §6.7's unknown-dependence rule, so it is no independent-sum residue.

**Review's "should remain" and Part VIII lists (my area).** All still state correct values:
- at n = 30, k ≥ 28, power 0.8122 ("0.81");
- n = 31–36 give 0.7992 → 0.7321 ("0.73–0.80");
- n = 37, k ≥ 34, power 0.8881;
- at α = 0.025: 29/30 at 0.5535, 35/37 at 0.7183, 38/41 at 0.8526, and the n = 47 dip to 0.7926;
- 59 units: 0.07790, 0.19908, 0.049508; 58 gives 0.050339; n = 93;
- 14/14 gives 0.807364;
- G-GYM-07: 0.0095326 and 0.0122817; a pass at 0.0615 has probability 0.524;
- the α-spend factor is 2.56906;
- 1/16 = 0.0625; 10/10 gives 0.107374;
- ln 0.025 / ln 0.8 = 16.53.

No integrator "fixed" a correct value.

**§14.4.** R4-cc_4 checked it as consistent with GR-8 and INV-CLM-71, and I agree. "At most ER-E1" is scoped by the
paragraph's "Under permission policy v1", and the endpoint route needs an amendment.

## Appendix A. Residue sweep

Patterns were run with `ms.py`, which joins wrapped lines and is case-insensitive unless noted, over the whole plan
(Part 0/I, tables, Part IX beads, appendices, glossary, App. K). "Known" means already a R4-cc_4 finding.

| # | Pattern | Hits | Disposition |
|---|---|---|---|
| 1 | `SeedPrior *<` | 0 | clean |
| 2 | ``< *`?Rank`` | 1 | 1020 `Option<RankValidity>`, a Rust generic |
| 3 | `SeedPrior.{0,4}Rank.{0,4}AnchoredDelta` | 4 | 975, 2295, 9758, 11998: unordered kind lists, each saying "no Ord" or "unordered"; OK |
| 4 | `Rank-capped` | 1 | 11975 glossary rename note; OK |
| 5 | `permission ceiling` | 4 | 919, 1178, 12920, 13094: policy-v1 vocabulary; OK |
| 6 | `permission[_ ]ladder\|ordinal permission` | 1 | 13634 ADR-070 title ("replace the ordinal permission ladder"); OK |
| 7 | `weakest` | 35 | Known R4-cc_4-01: 887, 1176, 11132, 11417, 11882, 12920, 13080. New: 6522, 6616, 13251 (V1-10). The other 25 are ordered axes (numerical kind, determinism, replay scope, bound provenance: 442, 1012, 1117, 1123, 2291, 2525, 3783, 6792, 7192, 7704, 8763, 8791, 8801, 8802, 8859–8861, 9316, 9551, 9562, 9755, 9764, 9842, 11457, 11892); OK |
| 8 | `inherits the weakest` | 2 | 6616, 13251 (V1-10) |
| 9 | `stronger use` | 4 | §6.0 rule 3 (917), rule 4, INV-CLM-71: amendment or evidence routes; NL-07 optional wording is known (R4-cc_4-01) |
| 10 | `stronger than` | 3 | 6522 (V1-10); 8802, 8860 bound/replay ordered axes; OK |
| 11 | `never exceeds?\|never exceed` | 7 | 3318, 3331 (V1-11). 1118 colour (fs-evidence FACT), 1709 horizon, 11388 wall time, 11431 licence-grant meet, 11676 VOI value: not permissions |
| 12 | `≤ (its\|their) permission` | 1 | 3241 (V1-11) |
| 13 | `max(imum)? permission` | 2 | 7051, 7406 (V1-07) |
| 14 | ``at most `?(a )?(family-scoped )?`?Rank`` / ``RankGrant` at most\|AnchoredDelta at most`` | 3 / 2 | 786, 2765, 11975, 11580 (V1-14); 7414 (V1-07) |
| 15 | ``above `?PriorUse`` | 3 | 1773, 1789, 11652 (V1-14) |
| 16 | ``above `?(Rank\|AnchoredDelta\|Prior\|SeedPrior)`?`` | 3 | same three as row 15 |
| 17 | `above NoClaim` | 1 | 9543 CG4-03 (form axis; a cancelled partial is NoClaim); OK |
| 18 | `higher (permission\|grant\|use)` / `upgrade to` | 0 / 0 | clean |
| 19 | `upgrade` | 14 | All "never upgrades …" (NL-70, §6.0 rule 2, GR-8) or unrelated; OK |
| 20 | ``lifts? (it\|the chain\|a claim) to`` / ``drops? `?Rank`? to`` / ``drops? to `?SeedPrior`` | 1 / 1 / 2 | 1157–1158, 2810–2811 (V1-05); 2317 (V1-06) |
| 21 | ``Rank`? survives\|Rank use survives`` | 2 | 1167, 2315 (V1-06) |
| 22 | `permission-lattice\|lattice meet` | 1 | 7792 (V1-14) |
| 23 | `min\(\|minimum over\|meet of` | 7 | 6657 (V1-10). 1029 says "no code … takes a minimum" (OK); 1122 ER rung is an ordered axis (OK); 6211, 6230, 11431 are licence grants (OK); 8100 deadline (OK) |
| 24 | `PERMISSION-EXCEEDED` | 3 | 1362, 5138, 14241 (V1-08) |
| 25 | `"permission"` (JSON) | 2 | 5060, 11227 (V1-09) |
| 26 | `Rank permission` | 2 | 735, 793 (V1-14) |
| 27 | `ceiling` | 61 | Method/permission columns 2276, 2553, 2655, 2783, 2977, 3166 (V1-12); 3241 (V1-11); SRM-QM "Ordinal ceiling" 3285, 12377, 12916 is a form limit from error amplification (OK, noted in V1-12); §17 "a physical timescale gap, not a policy ceiling" (OK); the rest are LOC, feature, replay-scope and cost ceilings, unrelated |
| 28 | `claim ceiling` | 2 | 2553 (V1-12); §0.6.1 bookkeeping (OK) |
| 29 | `capped` / `caps? at` | 20 / 12 | None are permissions. ER-E1 compilation caps (INV-CLM-09) are legitimate; 4944 thread pool, 5053 promotion steps, 9551 replay scope |
| 30 | `MD can never\|GC is capped\|never above Rank\|SR3 ceiling\|at most Rank` | 0 | clean |
| 31 | `can never` | 10 | none about permissions; OK |
| 32 | `opens no new slot` | 1 | 3317, scoped "Under permission policy v1", with the consuming-law route; OK |
| 33 | ``promot\w* (to\|into) `?(Rank\|AnchoredDelta\|AbsoluteThreshold\|Prior\|SeedPrior)`` | 0 | clean (the other "promot*" hits concern ER-V promotion or passports' promotion steps) |
| 34 | `selection[_ -]policy\|SelectionPolicy\|OptimizerSelected\|selection not covered\|selected-candidate` | 57 | Present in §0/NS-05, §6, §7, §26.4, §27 lanes and §27.3, §29.6, §50.2, §53.1, §56, App. J/K and the glossary. Absent from §10.1/§10.5, G-CLM-05, G-WEDGE-04, §54.6 (V1-01); §27.4 VOI and G-GYM-08 (V1-02); §26.4 discard and §25.6 (V1-03); the J-A/J-B tables (no optimizer step there; the J-B G′ screen "never accepts" a candidate, so OK) |
| 35 | `PredictiveGuarantee` | 20 | as row 34; passport example lacks it (V1-09) |
| 36 | `shortlist` | 4 | 4522, 4633, 4723, 11551, all with selection scope; OK |
| 37 | `root-sum\|quadrature` | 4 | 1148 ("never an independence assumption"), 11552 (test), 7025 and 12341 numerical quadrature; OK |
| 38 | `additive dispersion` | 3 | 1118 (fs-evidence FACT), 1124 and 1147 (conservative fallback); OK |
| 39 | `variances? (add\|sum)\|uncorrelated\|independent errors\|assum\w* independen` | 0 | clean |
| 40 | `eight-term budget` | 4 | upstream composes conservatively (fs-evidence `uncertainty.rs:8-11`); 3982 names terms as sources; OK |
| 41 | `sigma_between\|σ_between\|σ_R-or-σ_L` | 1 | 1471 "never one σ_R-or-σ_L field"; OK |
| 42 | `deciding[_ ]measurement\|deciding sequence\|deciding assay\|that would decide` | 18 | 405–406, 6681, 7501, 7589 (V1-13). 161, 934, 1221, 1332, 1374, 1382, 4576, 11509 are the corrected forms; 2337 and 2340 name a slot-filling measurement for a missing input (legitimate); 2741, 5121, 5216, 7163 name slot or lab sheets; OK |
| 43 | `stops? only (when\|after)\|until every (cell\|unknown)\|all cells` | 1 | 4558 §26.5 (characterization vs decision campaigns); OK |
| 44 | ``relabel\w* (as )?`?Measured\|becomes? `?measured\|counts? as (a )?measured`` | 1 | 9186 "never becomes measured evidence"; OK |
| 45 | `complete-case` | 7 | all labelled "conditional on ascertainment" or refused (EP-13); OK |
| 46 | `sign accuracy` | 2 | 1857 "decisions only … diagnostics"; 10029 G-CLM-01 ordinal arm (known R4-cc_4-04); OK |
| 47 | `transitive` | 22 | connected components kept as the registered default fallback (EP-14 intent); OK |
| 48 | `two-person\|other than the transcriber` | 2 | 4655, 9610 CGO-03 relabelled as a workflow check with an independent numerical check (EP-24); OK |
| 49 | `catch-all` | 2 | §11.3 with an `AmbiguitySet` alternative; OK |

## Appendix B. Recomputation scripts

All are under `$TMPDIR/V1/`, run with python3, numpy and scipy:
- `checks.py`: EP-01–EP-04, EP-11–EP-14, EP-25 and the "should remain" list;
- `crps.py`: CRPS tail conventions;
- `wc.py`: the winner's curse, 3,000 seeds, N = 10⁵, truth SD 1 / 3 / 10 (table below);
- `uniq.py`: every old-text string above occurs once in the plan, or is qualified by its line where it repeats ("max
  permission" at 7051 and 7406; "(0.092 against a population 0.251)" at 2029 and 9993).

| Truth SD | Classical picks: per-unit success | Classical picks: pass rate | Calibrated picks: pass rate |
|---|---|---|---|
| 1 | 0.7257 | 0.0047 | 1.0000 |
| 3 | 0.9736 | 0.9863 | 1.0000 |
| 10 | 0.9954 | 1.0000 | 1.0000 |

The random holdout passes in every seed.
