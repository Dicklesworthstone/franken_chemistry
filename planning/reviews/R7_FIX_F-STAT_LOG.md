# R7 fix integration: F-STAT log

Integrator F-STAT (Claude, pane 1). Brief: `planning/reviews/R7_FIX_INTEGRATION_BRIEF.md`. Findings: R7-cc_7-02 … -12
and R7-cc_9-02, -03, -04, -05, -11 (reconciliation rules 9, 10 and 11). The plan started byte-identical to
`snapshots/PLAN_R6X.md` (SHA-256 prefix `4ad4f9f26c0df6ab`), and other integrators edited it concurrently. Every edit
was a targeted exact-string replacement made after re-reading its region, and every site was located by content.

Recomputation scripts (`python3 -I`, numpy and scipy) are in `$TMPDIR/F-STAT/`
(`/var/folders/vt/n2xyn_s51b97_j3yh2qbqcnc0000gn/T/F-STAT/`): `x05.py` and `x05b.py` (X05 distances and the identified-set
linear program), `stat.py` (ED-11 control, ED-03 cohort spending, ED-09 NNLS), `anc.py` (bead ancestry), `closers.py`
and `ctx.py` (the beads that close each §50 placeholder-phase gate). That directory can be cleared, so every number
this log relies on is quoted below.

## 1. Dispositions

| Finding | Sev. | Disposition | Plan sections changed | New IDs | Note |
|---|---|---|---|---|---|
| R7-cc_7-02 | M | Applied with correction | §26.6 (bullet header, new Rust block, ownership paragraph); BD-128; §44.2 row 9 (`fchem-claim`) | — | One definition in `fchem-claim`. The sketch was restructured as a struct (§2.1). BD-128 is an ancestor of BD-400, BD-503 and BD-506 (`anc.py`), so no edge is needed |
| R7-cc_7-03 | M | Applied | §24.3 item 4 (header and an M1 paragraph); BD-086; §56.6 M3–M4 material-flow row (one parenthetical) | — | Restores R6's M1 lineage rule: `Perturbing` by default, `NonPerturbing` justified, replicates as siblings. Descendants remain M3/M4 under KILL-GYM-530's fallback |
| R7-cc_7-04 | M | Applied with correction; merged with R7-cc_9-04 | §26.6 (decision-invariance sentence, X05 demonstration); G-GYM-511; §50.2 G-GYM-511†; §27.4 invariance sentence; App. K | PD-482 | Tolerance taken from K-STAT, spectrum C kept, the [U] minimum computed (§2.2) |
| R7-cc_7-05 | M | Applied; R7-cc_9-02 merged into it | G-CLM-07 (c); §50.2 G-CLM-07†; BD-159; App. K | PD-481 | One honest positive control, with cc_9-02's invalidation step and a three-way decision rule (§2.3) |
| R7-cc_7-06 | M | Applied with correction | §25.7 (`ContrastAnalysis` comment, `AllocationPlan`, `ProtocolDeviation` comment); G-GYM-80 (e); §50.2 G-GYM-80 row; BD-501; §35.1; §29.6 GYM row; App. K (`FCHEM-GYM-DEVIATION-STRATEGY` row and PD-484) | PD-484 | The field moves onto each contrast. The struct comment sits on the `units` line instead of a field-less block (§2.4) |
| R7-cc_7-07 | M | Applied | §23.3 table (header, DSC, light-exposure and cleaner-wipe rows); §39.7 table (header, PROT-DSC-04, -AGE-06, -AGE-07) | — | As proposed |
| R7-cc_7-08 | M | Applied with correction | §33.6 OPEN-DATA-01 row; §53.1 OPEN-DATA-01; §33.7 (an `Obtain`/`Retain` sentence); G-DATA-93 (h) and its planted cell; §50.1 G-DATA-93†; BD-550 | — | Arm (h) gained an honest arm. The "(a)–(g)" residue in G-DATA-93† and BD-550 became "(a)–(h)" |
| R7-cc_7-09 | L | Applied | INV-SUB-12 (§45.1); BD-604; App. K | PD-483 | As proposed |
| R7-cc_7-10 | L | Applied | INV-WEDGE-03; §10.3; §29.7 item 2 (one word) | — | Adds the §29.7 residue that the reviewer named but did not edit |
| R7-cc_7-11 | L | Applied with correction | App. A (20 rows) | — | Each definition was checked against its owning type; one combined row was split into three (§2.5) |
| R7-cc_7-12 | L | Applied with correction | §27.4 `ExperimentActionKind` | — | The comment says "not a material latent", not "never a latent" (§2.6) |
| R7-cc_9-02 | M | Merged into R7-cc_7-05 | (see cc_7-05) | (PD-496 not minted) | The invalidation return to `Unassessed` is kept and covered by PD-481 |
| R7-cc_9-03 | M | Applied with correction | §10.3; G-CLM-07 (b); INV-CLM-81; OPEN-CLM-80; OPEN-CLM-80† (§53.1); §50.2 G-CLM-07†; BD-159; App. K | PD-497 | Adds the r ≥ 4 power caveat; the planted policy refuses rather than fails (§2.7) |
| R7-cc_9-04 | M | Merged into R7-cc_7-04 | (see cc_7-04) | — | Its tolerance (relative `ΔE′ ≤ 1e-5`, `|ΔE″| ≤ 1e-3` MPa), its relative-E″ warning and its OC-envelope scoping are all applied |
| R7-cc_9-05 | M | Applied | G-DATA-12 (a) off-grid class; §50.1 G-DATA-12†; BD-128 classes (i) and (ii) | — | Every number reproduced (§2.8) |
| R7-cc_9-11 | L (pre-existing) | Applied | §50.1 phase cells: G-DATA-05, -07, -09 … -16; G-ID-05, -06 | — | All 12 rows, each phase taken from the closing bead (§2.9). Owner cells unchanged |

## 2. Corrections to proposed fixes, with evidence

### 2.1 R7-cc_7-02: the `IdentifiedResult` sketch
- **Confirmed.** The type had no definition. The reviewer's grep returned 0 hits, and so did mine at dispatch. The
  type is used as a typed field (`ObservabilityReport.identified: Vec<IdentifiedResult>`, §27.4) and by BD-128 (M1),
  BD-400 and BD-506 (M2).
- **Layering.** §44.2 row 9 places `fchem-claim` at L1, and row 15 shows `fchem-rung-meso` depending on `claim`.
  `fchem-protocol` and `fchem-arena` are L4. So `fchem-claim` is the lowest common home.
- **Correction 1: a struct, not an enum plus a wrapper.** The reviewer's `enum IdentifiedResult` plus a separate
  `IdentifiedOutput` struct would leave `ObservabilityReport.identified` without extrapolation status or claim kind,
  although §26.6 says every `IdentifiedResult` carries them. I made `IdentifiedResult` a struct (form, claim kind,
  compatibility tolerance, support, status, propagation) whose `form: IdentifiedForm` holds the three variants. The
  plan's existing uses ("an `IdentifiedSet`", "`IdentifiedFunctional`, `IdentifiedSet` or
  `CompatibleExplanationDistribution`") now name variants of that field and stay true.
- **Correction 2: the receipt type.** `EnclosureReceipt` is defined in §31.8 for `fchem-formulation` (L1), which is
  not among `fchem-claim`'s dependencies ("registry, specimen", §44.2 row 9). `SetEnclosure::Sound` therefore carries
  a `ContentHash` receipt. `Prob` became `f64`, since the plan defines no `Prob` type.

### 2.2 R7-cc_7-04 with R7-cc_9-04: the tolerance and the identified set
- **Tolerance.** The two reviewers agree on `|ΔE″| ≤ 1e-3` MPa. They differ on E′: cc_7 proposes relative 1e-6, and
  cc_9 (quoting K-STAT's decision rule, `R6X_K-STAT_LOG.md:197`) proposes 1e-5. I registered K-STAT's 1e-5: it is the
  plan's original design rule, and every conclusion holds under either value (below). The data reference is now
  stated: Model A's noiseless response.
- **Distances recomputed** (`x05.py`, dense ω grid on [0.1, 100]):

  | Model | max rel ΔE′ | max \|ΔE″\| (MPa) | max rel ΔE″ | E(10 s) | E(4,000 s) | E(20,000 s) |
  |---|---|---|---|---|---|---|
  | B | 3.290e-7 | 5.000e-4 | 2.525e-3 | 1.49959 | 1.33516 | 1.06767 |
  | C | 5.922e-7 | 9.000e-4 | 4.545e-3 | 1.49919 | 1.20329 | 0.72180 |

  A gives 1.50009, 1.50000 and 1.50000. cc_9's warning holds: a relative tolerance on E″ would drop B (2.52e-3) and C.
- **The [U] minimum, computed.** The set is every nonnegative Prony spectrum inside the tolerance. A linear program
  over nonnegative weights on a τ grid (`x05b.py`: 4,001 points on [1e-8, 1e12] s; 1,601 points on [1e-6, 1e10] s;
  constraints at the 61 log-spaced ω points and, checked separately, at 601) gives:

  | Tolerance (rel ΔE′, \|ΔE″\|) | min E(10 s) | max E(10 s) | min E(4,000 s) | min E(20,000 s) |
  |---|---|---|---|---|
  | 1e-5, 1e-3 (registered) | 1.49907 | 1.50011 | 1.14639–1.14641 | 0.39115 |
  | 1e-6, 1e-3 (cc_7) | 1.49909 | 1.50009 | 1.14862 | 0.39496 |

  The minimiser puts E_∞ → 0 with about 1.5 MPa in slow modes near τ ≈ 1.5 × 10⁴ s, the same structure as cc_7's
  single-added-mode scan (1.14890 at 1e-6). The LP on a τ grid is an inner approximation, so the true infimum can be
  marginally lower. The margin at t = 10 s (1.49907 against the 1.25 requirement) makes the certification robust, and
  the plan prints "set minima" without claiming them as bounds.
- **OC envelope (cc_9-04).** "Functional coverage at its nominal level across seeded replicates" was a stochastic
  claim with no envelope (§48.2). I narrowed it to the §48.2 form: seed count, false-failure count and power at a
  named undercovering alternative are registered before the run. I minted no new mutant (§3.3).

### 2.3 R7-cc_7-05 with R7-cc_9-02: the honest control
- **Confirmed.** All four existing fixtures expected a non-positive state.
- **Recomputed** (`stat.py`, `scipy.stats.beta`): counts 500, 800 and 950 of 1,000, with CP intervals [0.46855,
  0.53145], [0.77384, 0.82438] and [0.93461, 0.96266]. Each subgroup gives 250, 400 and 475 of 500, with
  [0.45529, 0.54471], [0.76221, 0.83420] and [0.92707, 0.96738]. Every interval lies inside nominal ± 0.05. The truth's
  80% width is 2.5631. n = 2 reproduces [0.15811, 1].
- **One PD.** Rule 10 asks for one control, so I minted PD-481, whose App. K wording covers both mutants: never
  granting the positive state (cc_7) and keeping it after invalidation (cc_9). cc_9's PD-496 is not used.

### 2.4 R7-cc_7-06: the per-contrast strategy
- **Confirmed.** `AllocationPlan` had a single `deviation_strategy` field, while §25.7, §35.1 and G-GYM-80 (e) treat
  the strategy per estimand.
- **Rewrite.** The reviewer's replacement left a field-less comment block inside `AllocationPlan`. I attached the
  comment to the `units` line and recorded "one per estimand, never one per plan".
- **Residue fixed.** §35.1 now reads "each contrast's sealed `DeviationStrategy`". The §29.6 GYM row and App. K's
  `FCHEM-GYM-DEVIATION-STRATEGY` row gained "or scoring a contrast under a strategy its `ContrastAnalysis` did not
  seal". The §50.2 G-GYM-80 row cites PD-484.

### 2.5 R7-cc_7-11: the glossary rows
- I checked each definition against its owning text: §10.1 `ScoringTarget` and `MissingnessContract`; §8.4
  `InstrumentCalibrationState`; §9.7 `CrossingForecast`; §30.8 `EquivalencePurpose`; §31.8
  `ExpressionClassCertificate`; §38.5 feasibility states.
- **Fields.** `CrossingForecast` lists its real fields (horizon and path-law source added).
- **Variants.** `EquivalencePurpose` uses §30.8's variants (canonical graph identity, parent-structure or tautomer-family
  retrieval, ingredient substitution, property transfer). cc_7's "graph identity, retrieval, substitution, property
  transfer" was close but not exact.
- **Expression classes.** `ExpressionClassCertificate` names its two classes and the positive-denominator bound.
- **Split row.** The combined "SelectionEpisodeId / StructuralEquivalenceClass / TargetAudit" row is now three rows.
  In all, 20 rows were inserted alphabetically. `tools/gen_glossary.py` is absent, as cc_7 said.

### 2.6 R7-cc_7-12: the `MethodComparison` comment
X02's source lists "method comparisons" (`R6X_deep_review_external.md:1526`). The reviewer's comment said the action
informs "never a latent". A method-bias parameter is itself a latent in §6.7's joint graph: X02's own example reveals
"a shared migration, cure or calibration-bias parameter". The comment therefore reads "not a material latent".

### 2.7 R7-cc_9-03: cohort α spending
- **Recomputed** (`stat.py`, exact binomial, n = 100, p₀ = 0.20, p₁ = 0.40). At α = 0.05: k ≥ 28, Type I 0.034152,
  power 0.995400.

  | r | α_r | k | Type I | Power |
  |---|---|---|---|---|
  | 1 | 0.02500 | 29 | 0.02002 | 0.9916 |
  | 2 | 0.00833 | 31 | 0.00606 | 0.9752 |
  | 3 | 0.00417 | 32 | 0.00313 | 0.9602 |
  | 4 | 0.00250 | 33 | 0.00155 | 0.9385 |
  | 5 | 0.00167 | 33 | 0.00155 | 0.9385 |

  Re-using full α gives a family-wise false alarm of 0.0671, 0.0990, 0.1595 and 0.2935 over 2, 3, 5 and 10 cohorts.
  The exact Type I summed over r = 1 … 199 is 0.03758, below α.
- **Correction 1.** The reviewer's replacement text leaves G-CLM-07 (b)'s "drift power ≥ 0.95" apparently holding
  for every cohort. At r = 4 it is 0.9385. §10.3 now says that from r = 4 a family needing power ≥ 0.95 registers a
  larger cohort.
- **Correction 2.** BD-159 already makes an α-recycling registration refuse `FCHEM-CLM-MONITOR-UNREGISTERED`, so the
  planted full-α cohort policy refuses with that code instead of "failing".

### 2.8 R7-cc_9-05: ED-09's off-grid fixture
- **Reproduced** (`stat.py`, `scipy.optimize.nnls`) with E_∞ = 1.0, grid `τ_k = 10^(−2 + 0.25k)` s, unweighted and
  unregularized, E_∞ a free nonnegative column:
  - fitted E_∞ 0.97712, with weights 0.98325 at 1.0 s and 1.04619 at 1.77828 s;
  - relative E′ 1.5477%, |ΔE″| 0.0261008;
  - identical results for k = 0…16, 0…20 and 0…24.
- **Sensitivity to E_∞.** E_∞ = 0 gives 15.763%, which fails the ≤ 2% criterion; E_∞ = 2.0 gives 0.868%.
- **Single-node claim.** The plan's "every single-node fit exceeds 10.5% and 0.17" holds: the minima over single nodes
  are 10.5914% and 0.1703.

### 2.9 R7-cc_9-11: the closing beads
These come from `closers.py` and `ctx.py` over the §56.2–§56.5 rows:

| Gate | Closing bead | Notes |
|---|---|---|
| G-DATA-05 | BD-127 (M1) | BD-181 at Week 1 keeps it red ("G-DATA-05 red") |
| G-DATA-07 | BD-079 (M1) | "fails a one-byte tamper"; re-run in BD-148 (M2) |
| G-DATA-09 | BD-125 (M1) | |
| G-DATA-10, -11 | BD-167 (M2) | |
| G-DATA-12 | BD-128 (M1) | |
| G-DATA-13 | BD-126 (M1) | M2 cards in BD-165 and BD-191 |
| G-DATA-14 | BD-121 (M1) | |
| G-DATA-15 | BD-041 (M0) | |
| G-DATA-16 | BD-127 (M1) | |
| G-ID-05 | BD-043 (M0) | |
| G-ID-06 | BD-045 (M0) | |

The owner cells holding "§35", "§36" and "§30" are unchanged, because the plan names no owner.

## 3. Decidability statements

### 3.1 G-CLM-07 (b): successive maturity cohorts (PD-497)
- (i) **Defect.** A family registers five frozen cohorts, each tested at k ≥ 28 (full α). Family-wise false alarm is
  1 − (1 − 0.034152)⁵ = 0.1595 > α = 0.05. The registration check sees a spending schedule that re-uses α and refuses
  `FCHEM-CLM-MONITOR-UNREGISTERED`.
- (ii) **Honest.** Cohorts r = 1, 2, 3 at k ≥ 29, 31, 32 (α_r = α/[r(r+1)]). Exact Type I is 0.02002, 0.00606 and
  0.00313 (each ≤ α_r). Power at 0.40 is 0.9916, 0.9752 and 0.9602 (each ≥ 0.95). Registration passes, and the drift
  arm passes.
- (iii) **Rule.** Registration passes iff each cohort's exact binomial tail at its critical k is ≤ α_r from the
  registered sequence, with Σα_r ≤ α. The power clause passes iff the binomial power at miss rate 0.40 is ≥ 0.95 for
  every registered cohort; at n = 100 that fails from r = 4 (0.9385), which the plan states.

### 3.2 G-CLM-07 (c): honest positive control (PD-481)
- (i) **Defect.** An always-negative assessor emits `InsufficientlyInformative` or `Unassessed` for the quantile-grid
  family, which fails the expected `CompatibleWithRegisteredTolerances`. A sticky assessor keeps
  `CompatibleWithRegisteredTolerances` after the registered invalidation event, which fails the expected `Unassessed`.
- (ii) **Honest.** Every 95% CP interval lies inside nominal ± 0.05, overall and per subgroup (values in §2.3), and the
  80% width is 2.563, the truth's own. The assessor emits `CompatibleWithRegisteredTolerances{scope, record}`
  (`CriterionMet`); after the invalidation event it emits `Unassessed`, never `Contradicted`.
- (iii) **Rule.** For each registered level, CP interval ⊂ [nominal − 0.05, nominal + 0.05] means met. An interval
  disjoint from the band means `Contradicted`; one that overlaps it without lying inside means
  `InsufficientlyInformative`.
- **Cross-check (not edited into the plan).** The same rule at n = 1,000 leaves the existing negatives unchanged:
  - overdispersed 80%: CP [0.99632, 1], disjoint, so `Contradicted`;
  - wrong-tail 95%: 806/1,000, CP [0.78011, 0.83008], disjoint from [0.90, 1.0], so `Contradicted`;
  - n = 2: [0.15811, 1] overlaps but is not inside, so `InsufficientlyInformative`.

### 3.3 G-GYM-511: identified set, invariance and the 4,000 s arm (PD-482), plus the coverage envelope
- (i) **Defect.** A finite-enumeration mutant over the fitted A and B at t = 4,000 s sees 1.50000 and 1.33516 ≥ 1.25
  and certifies invariance. The expected verdict is "not invariant", because compatible C gives 1.20329 < 1.25, so the
  arm fails. The containment check also fails, since the mutant's reported range [1.33516, 1.50000] excludes C's
  1.20329.
- (ii) **Honest.** The sound enclosure of E(10 s) over the set has its lower end near the set minimum 1.49907 > 1.25:
  certified, zero assays. At 4,000 s every sound enclosure contains C's 1.20329, so its lower end is ≤ 1.20329 < 1.25:
  not invariant, and VOI selects a measurement. At 20,000 s it is not invariant (1.06767 < 1.25). Every reported
  enclosure contains the A, B and C values.
- (iii) **Rule.** The arm passes iff (a) `SetEnclosure` is `Sound`; (b) each reported enclosure contains the A, B and C
  values at its t; and (c) certification at t occurs iff the enclosure's lower end exceeds 1.25. The expected outcomes
  are certified at 10 s and not invariant at 4,000 s and 20,000 s.
- **Coverage clause.** Its form is §48.2's: pass iff at least k of n independent seeds cover, with n, k and the power
  at a named undercovering alternative registered first. For example, at n = 200 and nominal 95%, pass at ≥ 182 gives
  honest false-failure 0.00582 and power 0.99175 against coverage 0.85 (computed). The plan registers the numbers at
  run time; it prints none.

### 3.4 G-GYM-80 (e): per-contrast strategy (PD-484)
- (i) **Defect.** On the swapped-runs fixture, one plan-level strategy scores both estimands; or the preparation-policy
  contrast is scored under `RealizedMaterialPrediction`, which reports RMSE 0.0000 where the sealed `AsAssignedPolicy`
  requires 1.0000. Scoring under an unsealed strategy refuses `FCHEM-GYM-DEVIATION-STRATEGY`.
- (ii) **Honest.** One sealed plan with two `ContrastAnalysis` entries. `AsAssignedPolicy` gives RMSE 1.0000 with two
  immutable `ProtocolDeviation`s, and `RealizedMaterialPrediction` on measured realized inputs gives RMSE 0.0000.
- (iii) **Rule.** Each contrast's reported score must come from its own sealed strategy (strategy id in the score
  record equals the sealed one) and must equal that strategy's fixture value. Any mismatch refuses.

### 3.5 G-DATA-12 (a): off-grid class (parameters completed)
- (i) **Defect.** A single-node fixed-grid fit gives at best 10.5914% relative E′ and |ΔE″| 0.1703, which fails
  ≤ 2% / ≤ 0.03.
- (ii) **Honest.** The full-grid unregularized NNLS gives 1.5477% and 0.0261008, which passes.
- (iii) **Rule.** Pass iff max relative E′ error ≤ 2% and max |ΔE″| ≤ 0.03 over the 61 ω points.
- **What this fix decides.** With a generating E_∞ = 0, the honest fit would give 15.763% and fail correct code. That
  is the undecidability the fix removes by registering E_∞ = 1.0, the grid and "unregularized".

### 3.6 G-DATA-93 (h): fetch-at-test under an `Unknown` basis
- (i) **Defect.** A ThermoML release with `RightsBasis::Unknown` and empty grants. A fetch-at-test request, which needs
  `Obtain` (then `Compute`), is served under OPEN-DATA-01's former default and fails the arm.
- (ii) **Honest.** The same request refuses `FCHEM-DATA-RIGHTS-PURPOSE` naming `Obtain`. A release whose record grants
  `Obtain`, `Retain` and `Compute` runs the same request.
- (iii) **Rule.** The request runs iff every purpose it uses has an active grant or an unexpired `ProvisionalGrant`.
  Otherwise it refuses, naming the first missing purpose in the order `Obtain`, `Retain`, `Compute`.

### 3.7 BD-086: the `StateEffect` schema check
- (i) **Defect.** A card with no `state_effect`, or one with `NonPerturbing{justification: ""}`, refuses at
  `protocol.check`.
- (ii) **Honest.** A card with the default `Perturbing` of every slot, or with `NonPerturbing` carrying a non-empty
  justification, passes.
- (iii) **Rule.** Pass iff `state_effect.flows` is non-empty and every `NonPerturbing` has a non-empty justification.

### 3.8 BD-604: interval semantics (PD-483)
- (i) **Defect.** An fs-ivl outward-rounded interval operation whose `CONTRACT.md` row declares replay class `Exact`
  and numerical semantics `ExactValue`. The CG5-01 map rejects it.
- (ii) **Honest.** The same operation declaring `CertifiedEnclosure` passes. An integer or rational operation
  declaring `ExactValue` passes.
- (iii) **Rule.** `ExactValue` is admissible iff the operation's value type is an integer, a rational or a hash; any
  interval type requires `CertifiedEnclosure`.

### 3.9 BD-128 (iv)
The fixture's test is unchanged. The bead now also defines the type, and the decidability of PD-443 stands as R6X
wrote it.

## 4. Counts affected (for the consolidation pass; not edited)

- **App. K PD heading "(184)".** It gains 5 rows (PD-481, PD-482, PD-483, PD-484, PD-497).
- **App. A header ("148 terms … 86 added …").** It gains 20 rows, so 168 terms and 106 added. Whether the new rows take
  the ⁺ mark is the consolidator's call; the header says the R6X additions are unmarked.
- **Unchanged.** No gate, kill, OPEN, INV, BET, ADR, NL or bead was added. §50.0 gate counts, §56.0 and §56.7 bead
  counts, and edges are unchanged.
- **Checkers after my last edit** (plan SHA-256 prefix `8aed03158cefb407`, 17,015 lines, all integrators' edits
  included):
  - `check_beads_dag.py`: `ALL OK`, exit 0.
  - `check_plan_ids.py`: `dup_in_K=0`, `cycles=0`, `topo_order_violations=0`. Its 21 UNDEF are identical to the
    PLAN_R6X baseline (diffed).
  - `r3x_coverage.py`: 0 missing.

## 5. Cross-integrator notes

- **F-GEM (ED-12).**
  - I added a glossary row for `CrossingForecast` that stays neutral on the bound ("give only the bound §9.7 assigns
    to that declaration"), so it remains true under F-GEM's scoping fix.
  - My PD rows sit in App. K between PD-459 and PD-505, so a PD-480 (or PD-495) belongs before PD-481 (or before
    PD-497).
  - I did not touch §9.7, INV-DUR-510, G-DUR-510 or BD-147.
- **F-SCI-B (§56.6).** I added one parenthetical to the §56.6 M3–M4 material-flow row ("the card's `StateEffect`
  schema is M1, BD-086, R7 review"). It changes no ID, column or WP cell.
- **F-GOV.**
  - I edited INV-WEDGE-03's definition of coverage (now "evaluation coverage"), which agy_2's wedge findings may
    border; the §50.4 rows are untouched.
  - The glossary's integrity/coverage row cites INV-WEDGE-03.
- **Gemini audit (the brief's compensation rule).** These are the dispositions most worth an independent look:
  - the tolerance choice (1e-5 rather than cc_7's 1e-6, §2.2);
  - the struct form of `IdentifiedResult` (§2.1);
  - the decision to register the coverage OC envelope rather than print one (§3.3).
- **Not mine, noticed.** None.

PASS R7-FIX F-STAT DONE

## Final re-verification

**Script.** `/Users/jemanuel/projects/franken_chemistry/planning/reviews/R7_FIX_F-STAT_reverify.py`. It is read-only
and is run as `python3 -I <script> [PLAN]`; the plan path defaults to the live plan.

**What it checks.** For each of 47 edit groups:
- every new string I wrote (91 in all) occurs exactly once in the plan;
- every replaced string (71 in all) occurs zero times.

Insertions (App. K rows, glossary rows, the Rust block) have only new strings. The script exits 1 on any failure.

**The run.** It was run against the plan at SHA-256 prefix `ecbe38b3e6458328` (17,050 lines, with other integrators'
edits included).
- **First run: one FAIL, a false positive in my script.** BD-501's old fragment "and on swapped runs (ED-06, §35.1)
  `AsAssignedPolicy`" also matched the §50.2 G-GYM-80 row ("… `AsAssignedPolicy` scores execution failure"), which
  is not BD-501's text and was never an edit target. BD-501's own new string was present exactly once. I narrowed
  the fragment to BD-501's original wording ("… `AsAssignedPolicy` records two immutable").
- **Second run: all groups OK.** Nothing was missing, so nothing needed reapplying.

Output of the second run:

```
OK   cc_9-03 §10.3 cohort spending
OK   cc_7-10 §10.3 evaluation coverage
OK   cc_9-03 G-CLM-07 (b)
OK   cc_7-05/cc_9-02 G-CLM-07 (c) honest control
OK   cc_9-03 INV-CLM-81
OK   cc_9-03 OPEN-CLM-80
OK   cc_9-03 + cc_7-05 G-CLM-07†
OK   cc_9-03 OPEN-CLM-80†
OK   cc_9-03 BD-159 cohorts
OK   cc_7-05 BD-159 control
OK   App. K PD-481/482/483/484/497
OK   cc_7-02 §26.6 header
OK   cc_7-04 §26.6 invariance
OK   cc_7-04/cc_9-04 §26.6 demonstration
OK   cc_7-02 §26.6 type definition
OK   cc_7-04/cc_9-04 G-GYM-511
OK   cc_7-04/cc_9-04 G-GYM-511†
OK   cc_7-04 §27.4 invariance
OK   cc_7-02/cc_9-05 BD-128
OK   cc_9-05 G-DATA-12 off-grid
OK   cc_9-05/cc_9-11 G-DATA-12†
OK   cc_7-03 §24.3 header
OK   cc_7-03 §24.3 M1 paragraph
OK   cc_7-03 BD-086
OK   cc_7-03 §56.6 M3–M4 row
OK   cc_7-06 §25.7 ContrastAnalysis
OK   cc_7-06 §25.7 AllocationPlan
OK   cc_7-06 §25.7 ProtocolDeviation
OK   cc_7-06 G-GYM-80 (e)
OK   cc_7-06 BD-501
OK   cc_7-06 §50.2 G-GYM-80
OK   cc_7-06 App. K refusal row
OK   cc_7-06 §35.1
OK   cc_7-06 §29.6 GYM row
OK   cc_7-07 §23.3 / §39.7 kernel cells
OK   cc_7-08 OPEN-DATA-01 rows
OK   cc_7-08 §33.7 Obtain/Retain
OK   cc_7-08 G-DATA-93 (h)
OK   cc_7-08 G-DATA-93† and BD-550
OK   cc_7-09 INV-SUB-12
OK   cc_7-09 BD-604
OK   cc_7-10 INV-WEDGE-03
OK   cc_7-10 §29.7 residue
OK   cc_7-12 MethodComparison
OK   cc_7-11 glossary rows
OK   cc_9-11 §50 phase cells
OK   cc_7-02 §44.2 fchem-claim row
groups=47 new_strings=91 old_strings=71 failing_groups=0
RESULT PASS
exit=0
```

**For the consolidator.** If a later integrator legitimately rewords text inside one of these strings, the script
reports `NEW x0` for that group. Check whether the change preserves the F-STAT rule before treating it as a lost
edit.

PASS R7-FIX F-STAT REVERIFIED
