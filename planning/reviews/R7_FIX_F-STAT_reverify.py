"""R7 fix F-STAT: re-verify every F-STAT plan edit by content. Read-only.

usage: python3 -I planning/reviews/R7_FIX_F-STAT_reverify.py [PLAN]
Each NEW string must occur exactly once in the plan; each OLD (replaced) string must occur zero times.
Exit 0 when every check passes, 1 otherwise.
"""
import sys

PLAN = sys.argv[1] if len(sys.argv) > 1 else \
    '/Users/jemanuel/projects/franken_chemistry/COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md'

# (label, [new strings: exactly once], [old strings: zero times])
CHECKS = [
    ('cc_9-03 §10.3 cohort spending', [
        '''`0.034152 ≤ 0.05` while retaining power `0.995400` under miss-rate drift to `0.40`; that is a family that registers one
cohort. Successive frozen cohorts of one family are successive segments of the spending sequence below (R7 review): at
the default α_r, cohorts r = 1, 2 and 3 of n = 100 test at k ≥ 29, 31 and 32 (Type I `0.02002`, `0.00606`, `0.00313`;
power at `0.40` `0.9916`, `0.9752`, `0.9602`); from r = 4 (k ≥ 33, power `0.9385`) a family that needs power ≥ 0.95
registers a larger cohort; re-using k ≥ 28 at the full α on each of five cohorts gives family-wise false alarm `0.1595`
(computed, python3). A single monitor's anytime guarantee
covers one uninterrupted segment.'''],
     ['''drift to `0.40`. A single monitor's anytime guarantee''']),
    ('cc_7-10 §10.3 evaluation coverage', [
        '''or holdout record returns a positive state to `Unassessed`, lowering evaluation coverage (INV-WEDGE-03's term, not
interval coverage) while integrity passes (INV-WEDGE-03; R6X review, R02; R7 review), never to `Contradicted`. A
one-sided 80%-interval miss-rate monitor reports only that monitored property'''],
     ['lowering coverage while integrity passes']),
    ('cc_9-03 G-CLM-07 (b)', [
        '''miscalibration; successive frozen cohorts of one family spend α_r (n = 100: k ≥ 29, 31 and 32 at r = 1, 2 and 3, each with power ≥ 0.95 at 0.40), and a planted policy that re-uses k ≥ 28 at the full α on every cohort is α-recycling and refuses `FCHEM-CLM-MONITOR-UNREGISTERED` (family-wise false alarm 0.1595 over five cohorts; PD-497; R7 review). (c)'''],
     ['enrolled-population miscalibration. (c)']),
    ('cc_7-05/cc_9-02 G-CLM-07 (c) honest control', [
        '''by default no-alarm logic; the honest control (R7 review) is a calibrated N(0, 1) forecast scored on the 1,000-point quantile-grid truth `y_i = Φ⁻¹((i − 0.5)/1000)` with declared interleaved subgroups (odd and even i), whose registered tolerance on each central coverage level is nominal ± 0.05, met when that level's exact 95% Clopper–Pearson interval lies inside it: coverages exactly 500, 800 and 950 of 1,000 ([0.46855, 0.53145], [0.77384, 0.82438], [0.93461, 0.96266]) and 250, 400 and 475 of 500 in each subgroup ([0.45529, 0.54471], [0.76221, 0.83420], [0.92707, 0.96738]), with 80% width 2.563, the truth law's own, receive `CompatibleWithRegisteredTolerances{scope, record}` (`CriterionMet`) on its sealed holdout record, and a registered invalidation event on that record returns it to `Unassessed`, never `Contradicted`; an assessor that never grants the positive state, or keeps it after the invalidation (PD-481), fails | M2 |'''],
     ['`CompatibleWithRegisteredTolerances` by default no-alarm logic | M2 |']),
    ('cc_9-03 INV-CLM-81', [
        '''each restart, and each successive frozen maturity cohort of one family, spends α_r from a registered sequence (default α/[r(r+1)]); false-alarm records persist across rearming (§10.3; R3X review, EP-06; R6X review, ED-03; R7 review) |'''],
     ['each restart spends α_r from a registered sequence']),
    ('cc_9-03 OPEN-CLM-80', [
        '''| **Default:** ε = nominal miss rate; α_r = α/[r(r+1)] per fresh start or successive maturity cohort (R7 review); the betting variant; owner `fchem-vv`;'''],
     ['α_r = α/[r(r+1)]; the betting variant']),
    ('cc_9-03 + cc_7-05 G-CLM-07†', [
        '''keeps drift power (0.995400 at 0.40) and separates operational fast-failure alerts; successive cohorts spend α_r (k ≥ 29, 31, 32 at r = 1–3) and full-α reuse per cohort refuses (PD-497; R7 review). `CalibrationAssessment` arm (ED-11): overdispersed N(0,9), wrong-tail 95% (0.8064), subgroup-miscalibrated (1.00/0.60) and n=2 no-alarm ([0.15811,1.0]; PD-433) get distinct scoped assessments, and the calibrated 1,000-point quantile-grid control (each 95% CP interval inside nominal ± 0.05, overall and per subgroup) earns `CompatibleWithRegisteredTolerances` and returns to `Unassessed` on invalidation (always-negative or sticky assessor PD-481 fails; R7 review) | Fixture run and OC envelope (PD-431, PD-433, PD-481, PD-497) |'''],
     ['separates operational fast-failure alerts. `CalibrationAssessment`',
      '| Fixture run and OC envelope (PD-431, PD-433) |']),
    ('cc_9-03 OPEN-CLM-80†', [
        '''| evidence | ε = the nominal miss rate; α_r = α/[r(r+1)] per fresh start or successive maturity cohort (R7 review); the betting variant |'''],
     ['α_r = α/[r(r+1)] per fresh start; the betting variant']),
    ('cc_9-03 BD-159 cohorts', [
        '''maturity-cohort/enrollment-order monitor respects α≤0.05 [exact Type I 0.034152 at k≥28; successive cohorts at α_r, k≥29/31/32 for r=1–3, full-α reuse refuses, PD-497; R7 review], retains drift power 0.995400 at 0.40'''],
     ['[exact Type I 0.034152 at k≥28], retains']),
    ('cc_7-05 BD-159 control', [
        '''n=2 no-alarm [[0.15811, 1.0]; PD-433] get distinct scoped assessments, never `CompatibleWithRegisteredTolerances` by default no-alarm logic, while the 1,000-point quantile-grid calibrated control earns it and returns to `Unassessed` after an invalidation event, and an always-negative or sticky assessor (PD-481) fails; R7 review);'''],
     ['`CompatibleWithRegisteredTolerances` by default no-alarm logic);']),
    ('App. K PD-481/482/483/484/497', [
        '''| PD-481 | a `CalibrationAssessment` that never grants `CompatibleWithRegisteredTolerances` to the calibrated 1,000-point quantile-grid control meeting its registered tolerances, or keeps it after a registered invalidation event | §10.3 (G-CLM-07 (c); BD-159) |''',
        '''| PD-482 | certifying decision invariance from a finite list of fitted compatible members (`SetEnclosure::Sampled`) instead of a sound enclosure of the decision functional over the `IdentifiedSet` | §26.6 (G-GYM-511) |''',
        '''| PD-483 | an outward-rounded interval operation declaring `ExactValue` numerical semantics because its replay class is `Exact` | §45.5 (INV-SUB-12; BD-604) |''',
        '''| PD-484 | scoring a sealed contrast under a `DeviationStrategy` other than the one its `ContrastAnalysis` sealed, or one plan-level strategy applied to both estimands of the swapped-runs fixture | §25.7 (G-GYM-80 (e); BD-501) |''',
        '''| PD-497 | successive frozen maturity cohorts of one family each tested at the full α (k ≥ 28 at n = 100), recycling α across cohorts | §10.3 (G-CLM-07 (b); INV-CLM-81; BD-159) |'''],
     []),
    ('cc_7-02 §26.6 header', [
        '''- **First-class partial identification and decision invariance (`IdentifiedResult`; type in `fchem-claim` from M1,
  BD-128; decision consumer M3 synthetic, M4 flagship; extends A01 and A05; R6X review, X05; R7 review).** Whenever
  point parameters are not uniquely recoverable — whether from band-limited relaxation data (ED-09), capsule
  calorimetric confounding (S04), parameter–discrepancy trade-offs (ED-17) or finite-precision'''],
     ['(`IdentifiedResult`; M3 synthetic, M4 flagship; extends']),
    ('cc_7-04 §26.6 invariance', [
        '''  it evaluates whether every compatible explanation in the set yields the same optimal, requirement-satisfying decision
  (*decision invariance*), certified only from a sound enclosure of the decision functional over the whole set
  (`SetEnclosure::Sound`, below), never from a finite list of fitted members: a `Sampled` set can refute invariance and
  never certify it, and an unresolved check counts as not invariant (PD-482; R7 review). If invariance is certified,
  the workflow proceeds with the identified functional without paying to resolve decision-irrelevant parameter
  ambiguity;'''],
     ['(*decision invariance*); if so,']),
    ('cc_7-04/cc_9-04 §26.6 demonstration', [
        '''  window `ω ∈ [0.1, 100]` rad/s (max relative `E′` difference `3.29e-7`, max `|ΔE″| = 5.00e-4` MPa). Against the
  fixture's data, Model A's noiseless response, the registered compatibility tolerance is max relative `ΔE′ ≤ 1e-5`
  and max `|ΔE″| ≤ 1e-3` MPa absolute over the band (a relative tolerance on E″ would wrongly drop Model B, whose
  relative ΔE″ reaches `2.52e-3` at ω = 0.1; R7 review), so both stay in `IdentifiedSet`. The set is every
  nonnegative Prony spectrum within that tolerance, not the two fitted spectra: Model C (`E_∞ = 0.6` MPa, `E₁ = 2.0`
  MPa at `τ₁ = 1.0` s, `E₂ = 0.9` MPa at `τ₂ = 10⁴` s; `5.92e-7` and `9.00e-4` MPa) is compatible too, and a linear
  program over nonnegative spectral weights on a dense τ grid gives set minima of `1.49907` MPa for `E(10 s)` and
  `1.1464` MPa for `E(4,000 s)` (computed, python3; R7 review). Propagated to a short-time'''],
     ['`|ΔE″| = 5.00e-4` MPa), so both stay in', 'takes `E(10 s)` no lower than']),
    ('cc_7-02 §26.6 type definition', [
        '''```rust
pub struct IdentifiedResult {                   // fchem-claim (L1): the one definition (R6X review, X05; R7 review)
    pub form: IdentifiedForm,
    pub claim_kind: InverseClaimKind,           // PhysicalParameterClaim | PredictiveEffectiveParameter{endpoint}
                                                //   | IdentifiedCombination (R6X review, ED-17; above)
    pub compatibility: CompatibilityTolerance,  // registered before fitting: what "compatible with the data" means
    pub support: ValidityDomain,                // e.g. the measured band [ω_min, ω_max]
    pub status: ExtrapolationStatus,            // InSupport | Extrapolated{distance}
    pub propagation: UncertaintyPropagationRef,
}
pub enum IdentifiedForm {
    IdentifiedFunctional { functional: FunctionalId, value: Evidence<f64> }, // E′(ω) on the band, K√D, capacity
    IdentifiedSet { members: SetRepresentation, enclosure: SetEnclosure },
    CompatibleExplanationDistribution { hypotheses: Vec<(MechanismId, f64)> }, // §27.4's CompatibleHypothesisSet
}
pub enum SetEnclosure {                         // how a decision functional is bounded over the set (R7 review)
    Sound { receipt: ContentHash },             // outer enclosure of every compatible member (CertifiedEnclosure,
                                                //   §45.5): may certify decision invariance
    Sampled { members: u32 },                   // finitely many compatible members: refutes invariance, never certifies
}
```

An `IdentifiedResult` is an analysis output, never a `ClaimForm` or a grant: a slot claim built from it takes the form
and grants its own admission earns (§6.4), and an `IdentifiedSet` never yields a point value for a parameter it leaves
unidentified. §27.4's `ObservabilityReport`, §29.7's option map, §36.2's fitters and the M2 rung outputs (BD-400,
BD-506) use this type and define no other (R7 review).'''],
     []),
    ('cc_7-04/cc_9-04 G-GYM-511', [
        '''(§26.6, §27.4; R6X review, X05): on the Prony fixture (`ω ∈ [0.1, 100]` rad/s; data: Model A's noiseless response; registered compatibility tolerance max relative `ΔE′ ≤ 1e-5` and max `|ΔE″| ≤ 1e-3` MPa absolute, met by Model B at `3.29e-7` and `5.00e-4` MPa and by Model C at `5.92e-7` and `9.00e-4` MPa; R7 review), the `IdentifiedSet` is every compatible nonnegative spectrum, its `SetEnclosure` is `Sound`, and every enclosure it reports contains the A, B and C values; against the fixture's registered requirement `E(t) ≥ 1.25` MPa, propagation to `t = 10` s certifies decision invariance (A, B and C at `1.50009`, `1.49959` and `1.49919` MPa; set minimum `1.49907`) and requests zero extra assays; at `t = 4,000` s A (`1.50000`) and B (`1.33516`) pass while C (`1.20329`) fails, so the result is not invariant, and a finite-enumeration mutant certifying invariance from the fitted A and B alone (PD-482) fails; propagation to `t = 20,000` s (`1.50000` passes, `1.06767` MPa fails) flags decision-relevant extrapolation ambiguity and selects a targeted long-time or elevated-temperature measurement; physical functional coverage holds at its nominal level under an OC envelope over independent seeded noise replicates whose seed count, false-failure count and power at a named undercovering alternative are registered before the run (§48.2; R7 review), extrapolation status'''],
     ['on the two-spectrum Prony fixture', 'holds at its nominal level across seeded replicates']),
    ('cc_7-04/cc_9-04 G-GYM-511†', [
        '''| On the Prony fixture (`ω ∈ [0.1, 100]` rad/s; registered tolerance: relative `ΔE′ ≤ 1e-5`, `|ΔE″| ≤ 1e-3` MPa; spectra A, B and C compatible; entry: G-GYM-62, G-GYM-82), the `IdentifiedSet` is every compatible spectrum under a `Sound` enclosure; against `E(t) ≥ 1.25` MPa, short-time `t = 10` s (set minimum `1.49907` MPa) certifies decision invariance with zero extra assays, `t = 4,000` s (A `1.50000` and B `1.33516` pass, C `1.20329` fails) is not invariant and the finite-enumeration mutant (PD-482) fails, and long-time `t = 20,000` s (`1.50000` vs `1.06767` MPa) flags extrapolation ambiguity and selects a long-time/TTS measurement; functional coverage holds under a registered OC envelope (§48.2), extrapolation status is explicit, and beats forced point-parameter mutant (PD-436) on decision regret per measurement (R7 review) | Planted partial-ID fixture suite (PD-436, PD-482) |'''],
     ['On two-spectrum Prony fixture', '| Planted partial-ID fixture suite (PD-436) |']),
    ('cc_7-04 §27.4 invariance', [
        '''explanation in the identified set yields the same optimal, requirement-satisfying decision, which only a
`SetEnclosure::Sound` enclosure certifies (§26.6; R7 review), it proceeds without paying to narrow decision-irrelevant
parameters; otherwise VOI chooses the intervention that resolves decision-relevant ambiguity (X05).'''],
     ['''requirement-satisfying decision, it proceeds without paying
to narrow decision-irrelevant parameters''']),
    ('cc_7-02/cc_9-05 BD-128', [
        '''G-DATA-12 four Prony fixture classes — (i) well-conditioned on-grid recovery of the generating weights E_i at the grid's τ_i (τ_i recovery only on free-τ fitters), (ii) off-grid fixed-grid response accuracy without demanding point-parameter equality (`E_∞ = 1.0` generator, decade-aligned grid, unregularized NNLS), (iii) duplicate-τ functional invariance, and (iv) limited-band DMA returning §26.6's `IdentifiedResult`, which this bead defines in `fchem-claim` as its one owner (`SetEnclosure::Sampled` unless a sound enclosure is computed), rather than unrestricted point recovery (`PD-443` fails; R7 review)'''],
     ['(i) well-conditioned on-grid recovery of E_i, τ_i,',
      'returning `IdentifiedResult` (§26.6; X05) rather than']),
    ('cc_9-05 G-DATA-12 off-grid', [
        '''off-grid generating mode (`E_∞ = 1.0`, `τ* = 10^0.125 ≈ 1.3335 s`, `E* = 2.0` on the decade-aligned 4-modes/decade fixed grid `τ_k = 10^(−2 + 0.25k)` s, k = 0…16, fitted by unweighted, unregularized NNLS with `E_∞` a free nonnegative term on 61 log-spaced `ω ∈ [0.1, 100] rad/s`, passing at max relative E′ error ≤ 2% and max |ΔE″| ≤ 0.03 (computed 1.55% and 0.0261, with fitted `E_∞ = 0.97712` and weights 0.98325 at 1.0 s and 1.04619 at 1.77828 s; every single-node fit exceeds 10.5% and 0.17; with a generating `E_∞ = 0` the same honest fit misses E′ by 15.8%, so the generator's `E_∞` is part of the fixture; R7 review)'''],
     ['off-grid generating mode (`τ* = 10^0.125', '(computed 1.55% and 0.0261; every single-node']),
    ('cc_9-05/cc_9-11 G-DATA-12†', [
        '''| G-DATA-12† | Analysis planted-truth suite (§36; R6X review, ED-09) | §36 | M1 (BD-128) | Four Prony fixture classes: (i) well-conditioned on-grid spectrum recovers the generating weights E_i at the grid's τ_i (τ_i recovery only on free-τ fitters); (ii) off-grid spectrum (`E_∞ = 1.0` generator, decade-aligned grid, unregularized NNLS) on fixed grid reproduces E′/E″ response accuracy without demanding off-grid point-parameter equality;'''],
     ['spectrum recovers E_i, τ_i;', '| G-DATA-12† | Analysis planted-truth suite (§36; R6X review, ED-09) | §36 | §36 |']),
    ('cc_7-03 §24.3 header', [
        '''4. **Material flow and eligibility (DESIGN; schema and fresh-eligibility rule M1, BD-086; descendants, mass closure and
   planning M3 synthetic, M4 flagship; R6X review, ED-23; R7 review).** A protocol's `state_effect`'''],
     ['(DESIGN; M3 synthetic, M4 flagship; R6X review, ED-23).** A protocol']),
    ('cc_7-03 §24.3 M1 paragraph', [
        '''   From M1 every card declares its full `StateEffect` (BD-086): the default flow is `Perturbing` of every slot,
   `NonPerturbing` carries its justification, and replicates on distinct specimens are siblings. Until G-GYM-530
   passes, a declared descendant flow (`SurvivingTransformed`, `Subsamples`, `ExtractsAndResidues`, `UnretainedLoss`)
   is recorded for audit, but planning treats it as binary fresh-specimen consumption (KILL-GYM-530's fallback;
   R7 review). Fresh-state eligibility ends whenever a protocol is destructive or perturbs required slots, so offering a'''],
     ['''   ```

   Fresh-state eligibility ends whenever''']),
    ('cc_7-03 BD-086', [
        '''and adding/swapping an `ExecutionBinding` leaves `ProtocolId` byte-identical (`PD-442` fails); every card carries §24.3's full `StateEffect` schema, and `protocol.check` refuses a card without one or a `NonPerturbing` flow without its justification (R6X review, ED-23; R7 review); a mutated card refuses |'''],
     ['byte-identical (`PD-442` fails); a mutated card refuses |']),
    ('cc_7-03 §56.6 M3–M4 row', [
        '''inherited `DependenceGroupId`, §24.3; R6X review, ED-23; the card's `StateEffect` schema is M1, BD-086, R7 review) and joint'''],
     ['inherited `DependenceGroupId`, §24.3; R6X review, ED-23) and joint']),
    ('cc_7-06 §25.7 ContrastAnalysis', [
        '''    pub contrasts: Vec<ContrastAnalysis>,     // { estimand, factor_terms, error_strata, target_population,
                                              //   deviation_strategy } (R6X review, ED-06; R7 review)'''],
     ['error_strata, target_population }']),
    ('cc_7-06 §25.7 AllocationPlan', [
        '''    pub units: ExperimentalUnitHierarchy,     // each ContrastAnalysis seals its DeviationStrategy: AsAssignedPolicy
                                              // | RealizedMaterialPrediction{state_binding}
                                              // | PerProtocolCausal{identification_assumptions} (R6X review, ED-06;
                                              //   R7 review: one per estimand, never one per plan)'''],
     ['pub deviation_strategy: DeviationStrategy,']),
    ('cc_7-06 §25.7 ProtocolDeviation', [
        '''    pub reason: String, pub recorded_at: LedgerSeq } // immutable; full enrollment kept; handled by each contrast's
                                                     //   sealed deviation_strategy (R7 review)'''],
     ['full enrollment kept; handled by deviation_strategy']),
    ('cc_7-06 G-GYM-80 (e)', [
        '''refuses `FCHEM-GYM-NO-ALLOCATION-PLAN`, and on the swapped-runs fixture (ED-06, §35.1), whose one sealed plan carries
two `ContrastAnalysis` entries with their own strategies (R7 review), `AsAssignedPolicy` records two''',
        '''(post-hoc reassignment refuses `FCHEM-GYM-DEVIATION-STRATEGY`, as does scoring either contrast under the other's
strategy, PD-484); month 12 (M2; BD-501).'''],
     ['(ED-06, §35.1) `AsAssignedPolicy` records two', '`FCHEM-GYM-DEVIATION-STRATEGY`); month 12']),
    ('cc_7-06 BD-501', [
        '''and on swapped runs (ED-06, §35.1), with one sealed plan whose two `ContrastAnalysis` entries carry their own strategies (scoring either under the other's refuses, PD-484; R7 review), `AsAssignedPolicy` records two immutable `ProtocolDeviation`s'''],
     ['and on swapped runs (ED-06, §35.1) `AsAssignedPolicy` records two immutable']),
    ('cc_7-06 §50.2 G-GYM-80', [
        '''and an unmeasured swap refuses post-hoc reassignment (`FCHEM-GYM-DEVIATION-STRATEGY`), each contrast scored only under its own sealed strategy (PD-484; R7 review) | Shadow Lab planted worlds; CGR-80 envelope (PD-484) |'''],
     ['(`FCHEM-GYM-DEVIATION-STRATEGY`) | Shadow Lab planted worlds; CGR-80 envelope |']),
    ('cc_7-06 App. K refusal row', [
        '''| FCHEM-GYM-DEVIATION-STRATEGY | Post-hoc exclusion or reassignment of deviated runs, fitting an unmeasured swap without a registered `DeviationStrategy` and independently measured achieved state, or scoring a contrast under a strategy its `ContrastAnalysis` did not seal (R7 review) |'''],
     ['or fitting an unmeasured swap without a registered `DeviationStrategy` and independently measured achieved state |']),
    ('cc_7-06 §35.1', [
        '''state) and analysed strictly under each contrast's sealed `DeviationStrategy` (R7 review; `AsAssignedPolicy` for preparation-policy'''],
     ['analysed strictly under the sealed `DeviationStrategy`']),
    ('cc_7-06 §29.6 GYM row', [
        '''-DEVIATION-STRATEGY (post-hoc exclusion or reassignment of deviated runs, fitting an unmeasured swap to match predictions without a registered `DeviationStrategy` and independently measured achieved state, or scoring a contrast under a strategy its `ContrastAnalysis` did not seal; §25.7, §35.1, INV-GYM-80; R6X review, ED-06; R7 review)'''],
     ['measured achieved state; §25.7, §35.1, INV-GYM-80; R6X review, ED-06)']),
    ('cc_7-07 §23.3 / §39.7 kernel cells', [
        '| Instrument | PROT ids · driver kernel of any admitted `ExecutionBinding` (§23.1) | Measures (keys) |',
        '(ISO 11357-6 family [U]; measured only, zero `ExecutionBinding`s; added for J-B, §39.6) · `thermal_scan` (PROT-DSC-01/02/03 bindings only; R7 review) |',
        'a dark-control arm at matched specimen T and RH is mandatory · **no binding** (measured only, zero `ExecutionBinding`s, §23.1; its stages are a hold with `Irradiance` segments; R7 review) |',
        '| PROT-AGE-07 · no binding at M2 (BD-191; R7 review); from M3 `isothermal_hold` (Expose{medium = cleaner,',
        '| PROT | Driver kernel of an admitted `ExecutionBinding` (§23.1) | Observables (R1 keys) | Mandatory axes | First phase |',
        '| PROT-DSC-04 oxidation-induction time | **no binding** (measured only; stages: isothermal hold under O₂; R7 review) |',
        '| PROT-AGE-06 light exposure | **no binding** (measured only; stages: hold with `Irradiance` segments; R7 review) |',
        "| PROT-AGE-07 cleaner wipe | no binding at M2 (BD-191); from M3 `isothermal_hold` (Expose with cleaner, cycles) inside an admitted `SurfaceTransitionCard`'s box (R7 review) |"],
     ['| PROT ids · kernel |', 'measured only; added for J-B, §39.6) · `thermal_scan` |',
      'is mandatory · `isothermal_hold` with `Irradiance` segments |', '| PROT-AGE-07 · `isothermal_hold`',
      '| PROT | Kernel | Observables (R1 keys) |', '| `thermal_scan` (isothermal hold under O₂) |',
      '| PROT-AGE-06 light exposure | `isothermal_hold`', '| PROT-AGE-07 cleaner wipe | `isothermal_hold`']),
    ('cc_7-08 OPEN-DATA-01 rows', [
        '''| OPEN-DATA-01 (R1) | Do NIST/TRC ThermoML terms permit compiled derived packs? | Locators only; fetch-at-test or bounded T-FACTS extraction only for a release whose `RightsRecord` grants `Obtain`, `Retain` and `Compute` or carries a counsel-signed `FactsOnly` basis (§33.7, OPEN-DATA-90; R7 review) |''',
        '''| ThermoML bulk XML is T-QUARANTINE; commit locators, plus SHA-256 digests of bytes obtained under a granted `Obtain`; fetch-at-test and bounded T-FACTS (≤ 32 claims per source) only for a release whose §33.7 `RightsRecord` grants `Obtain`, `Retain` and `Compute` or carries a counsel-signed `FactsOnly` basis, otherwise denied under OPEN-DATA-90's default (R7 review) |'''],
     ['| T-FACTS extraction or fetch-at-test only |', 'ThermoML bulk XML is T-QUARANTINE fetch-at-test;']),
    ('cc_7-08 §33.7 Obtain/Retain', [
        '''  `Obtain` and `Retain` are purposes like any other, so the T-QUARANTINE entry of an `Unknown`-basis release holds its
  locator alone until they are granted (R7 review). The consumer states its purpose and whether it is commercial
  (journey run, CI validation, export, training, commercial delivery), and the refusal'''],
     []),
    ('cc_7-08 G-DATA-93 (h)', [
        '''once expired or superseded; (h) fetch-at-test or T-FACTS extraction from a ThermoML release whose basis is `Unknown` refuses `FCHEM-DATA-RIGHTS-PURPOSE` naming `Obtain`, while a release whose record grants `Obtain`, `Retain` and `Compute` runs (R7 review) | A payload byte copied into a CI log;''',
        '''an expired `ProvisionalGrant` still admitting uses; fetch-at-test of an `Unknown`-basis release under OPEN-DATA-01's former default |'''],
     ['once expired or superseded | A payload byte', 'an expired `ProvisionalGrant` still admitting uses |']),
    ('cc_7-08 G-DATA-93† and BD-550', [
        '''| M0 (BD-550) | §33.7 cases (a)–(h): `RightsBasis::Unknown` defaults to empty grants (never non-commercial compute/validate), `ProvisionalGrant` requires explicit authority + signed expiry, per-source clearance verifies exact release terms, and fetch-at-test or T-FACTS extraction from an `Unknown`-basis ThermoML release refuses naming `Obtain` (R7 review) |''',
        '''G-DATA-93 arms (a)–(h) both ways (arm (h), fetch-at-test of an `Unknown`-basis release refusing on `Obtain`; R7 review);'''],
     ['§33.7 cases (a)–(g)', 'G-DATA-93 arms (a)–(g) both ways;']),
    ('cc_7-09 INV-SUB-12', [
        '''semantics for integers, rationals and hashes and `CertifiedEnclosure` for outward-rounded intervals (§45.1 `Exact` row,
§45.5 rule 3; PD-483; R7 review), and `Statistical` adds a declared stochastic estimand; neither is a replay
strength. They are not a total order of "determinism".'''],
     ['''`Exact` adds `ExactValue` numerical
semantics, and `Statistical`''']),
    ('cc_7-09 BD-604', [
        '''and a crate-level single class is rejected by the CG5-01 map, as is an outward-rounded fs-ivl interval operation declaring `ExactValue` (PD-483; R7 review);'''],
     ['rejected by the CG5-01 map; replay']),
    ('cc_7-10 INV-WEDGE-03', [
        '''and **coverage** (evaluation coverage, never a statistical interval coverage), the share of the receipt's scheduled evaluations that evaluate (journey stages here; in §10.3 and §29.7, the assessments, claims, grants and decisions in the event's dependency closure), which falls and is reported (R7 review).'''],
     ['the share of scheduled stages that evaluate']),
    ('cc_7-10 §29.7 residue', [
        '''   grants; integrity passes while evaluation coverage falls by exactly that closure), (b) leaves 100% of unaffected
   independent branches and all immutable'''],
     ['integrity passes while coverage falls']),
    ('cc_7-12 MethodComparison', [
        '''    StructuralOrOrthogonalMeasurement,        // additional structural, imaging or orthogonal marker assay
    MethodComparison,                         // one property by two method keys on shared specimens: informs the
                                              //   measurement model's method bias (§8.4, §30), not a material latent
                                              //   (R7 review)
    ReusableDatumAcquisition,'''],
     ['never a latent (R7 review)']),
    ('cc_7-11 glossary rows', [
        "| **CalibrationAssessment** | A forecast family's computed calibration view: `Unassessed`, `CompatibleWithRegisteredTolerances`, `Contradicted` or `InsufficientlyInformative`, each a scoped label on §54.0 rule 7's fields, never a third status lattice or a badge a chain inherits (§10.3). |",
        "| **CompatibleHypothesisSet / ConfusionGraph** | Hypotheses indistinguishable at the stated precision and sample size; the graph's pairwise edges are not transitive, so two distinguishable endpoints are never merged through a middle one (§27.4). |",
        "| **CrossingForecast** | A crossing-by-time forecast that names its path functional, horizon, path-law source, observation cadence, between-checkpoint rule and absorbing flag; checkpoint marginals alone give only the bound §9.7 assigns to that declaration (§9.7). |",
        "| **Decision invariance** | Every member of an `IdentifiedSet` yields the same optimal, requirement-satisfying decision; certified only from a sound enclosure over the whole set, while a sampled set can only refute it (§26.6, §27.4). |",
        "| **DeviationStrategy** | How one sealed contrast treats protocol deviations: as assigned (`AsAssignedPolicy`), on independently measured realized state (`RealizedMaterialPrediction`) or per protocol under declared assumptions (`PerProtocolCausal`); one per estimand (§25.7). |",
        "| **EquivalencePurpose** | The purpose an equivalence relation serves: canonical graph identity, parent-structure or tautomer-family retrieval, ingredient substitution, or property transfer; retrieval equivalence is search-only and never transports evidence (§30.8). |",
        "| **ExperimentActionKind** | The canonical experiment action set: feasible-candidate and diagnostic-infeasible assays, calibration standards, repeats, exposure-order reversals, destructive assays with descendants, structural or orthogonal measurements, method comparisons, reusable data and no experiment; information gained never relaxes product acceptance (§27.4). |",
        "| **ExpressionClassCertificate** | A composition map's proved expression class (affine over positive affine, or general nonlinear) with a strictly positive denominator bound on its support; it selects the sound enclosure method (§31.8). |",
        "| **FeasibilityWitnessed / InfeasibilityCertified / FeasibilityUnknown** | A task's feasibility status, exactly one of: a real or certified admissible candidate meets every requirement jointly; a sound bound under explicit premises excludes every admissible candidate; or neither certificate exists (§38.5). |",
        "| **IdentifiedResult** | What the data fix when point parameters are not identified: a functional, a set or a compatible-explanation distribution, with its claim kind, compatibility tolerance, support and extrapolation status; one type, in `fchem-claim` (§26.6). |",
        "| **InstrumentCalibrationState** | An instrument's active calibration receipt, drift and lag, blank baseline, geometry state, validity horizon and recalibration cost, used by joint material and calibration VOI (§8.4). |",
        "| **Integrity / evaluation coverage** | After a registered invalidation event, integrity passes when every affected evaluation withdraws or downgrades as derived, and evaluation coverage, the share of scheduled evaluations still evaluating, falls and is reported; never interval coverage (INV-WEDGE-03). |",
        "| **MaterialFlowEffect** | What a protocol does to its specimen's material: unchanged (justified), perturbed, consumed, transformed, subsampled, split into extracts and residues, or lost, with descendants closing mass against the parent (§24.3). |",
        "| **MissingnessContract** | How a score treats unresolved outcomes: IPCW (uncapped, or capped with reporting), a restricted population, partial-identification bounds or conditional ascertainment (§10.1). |",
        "| **ObservationFiltration** | A monitor's registered information order (enrollment, outcome delay, censoring and revelation); resolution-order processing only under a guarantee valid for that filtration (§10.3). |",
        "| **ProvisionalGrant** | An expiring rights grant with recorded scope, evidence digests and two reviewers, valid only before expiry and until superseded (§33.7). |",
        "| **ScoringTarget** | What a score compares: a latent property or the next observation, the registered observation law, and how the scored distribution is formed (§10.1). |",
        "| **SelectionEpisodeId** | The optimizer selection event that produced a pick: the sampling unit that bounds independent replication (§6.4). |",
        "| **StructuralEquivalenceClass** | Hypotheses with identical predicted observation laws under every available action, separated only by an intervention that changes the forward operator (§27.4). |",
        "| **TargetAudit** | A check that a validation target is not circular with its predictors (tautology or train–test leakage), distinct from legitimately shared exogenous conditions (§34.7). |"],
     []),
    ('cc_9-11 §50 phase cells', [
        '| G-DATA-05† | Pack compile parity (§32.10) | `fchem-pack` | M1 (BD-127; red at Week 1, BD-181) |',
        '| G-DATA-07† | Worker seal check (§32.10) | worker | M1 (BD-079; re-run M2, BD-148) |',
        '| G-DATA-09† | MVC-0 complete (§34.5) | data lead | M1 (BD-125) |',
        '| G-DATA-10† | Shadow round trip (§35.2) | §35 | M2 (BD-167) |',
        '| G-DATA-11† | Shared extraction (§35.2) | §35 | M2 (BD-167) |',
        '| G-DATA-13† | Mandatory endpoint axes (§36) | `fchem-packs` | M1 (BD-126; M2 cards, BD-165 and BD-191) |',
        '| G-DATA-14† | Two-key curation (§34.5) | data lead | M1 (BD-121) |',
        '| G-DATA-15† | Exact recipes (§31.7) | `fchem-formulation` | M0 (BD-041) |',
        '| G-DATA-16† | Emit parity (§32.10) | `fchem-pack` | M1 (BD-127) |',
        '| G-ID-05† | 32-byte identities (§30.7) | §30 | M0 (BD-043) |',
        '| G-ID-06† | State distinctness (§30.7) | `fchem-specimen` | M0 (BD-045) |'],
     ['| G-DATA-05† | Pack compile parity (§32.10) | `fchem-pack` | §32.10 |',
      '| G-DATA-07† | Worker seal check (§32.10) | worker | §32.10 |',
      '| G-DATA-09† | MVC-0 complete (§34.5) | data lead | §34 |',
      '| G-DATA-10† | Shadow round trip (§35.2) | §35 | §35 |',
      '| G-DATA-11† | Shared extraction (§35.2) | §35 | §35 |',
      '| G-DATA-13† | Mandatory endpoint axes (§36) | `fchem-packs` | §36 |',
      '| G-DATA-14† | Two-key curation (§34.5) | data lead | §34 |',
      '| G-DATA-15† | Exact recipes (§31.7) | `fchem-formulation` | §31 |',
      '| G-DATA-16† | Emit parity (§32.10) | `fchem-pack` | §32.10 |',
      '| G-ID-05† | 32-byte identities (§30.7) | §30 | §30 |',
      '| G-ID-06† | State distinctness (§30.7) | `fchem-specimen` | §30 |']),
    ('cc_7-02 §44.2 fchem-claim row', [
        '| 9 | `fchem-claim` | L1 | Origin × form × permission; `SlotClaim`; `EstimatedDeclaration`; `IdentifiedResult` (§26.6, from M1, BD-128; R7 review) |'],
     ['`SlotClaim`; `EstimatedDeclaration` | registry']),
]


def main():
    text = open(PLAN, encoding='utf-8').read()
    bad = 0
    n_new = n_old = 0
    for label, news, olds in CHECKS:
        msgs = []
        for s in news:
            n_new += 1
            c = text.count(s)
            if c != 1:
                msgs.append(f'NEW x{c}: {s[:90]!r}')
        for s in olds:
            n_old += 1
            c = text.count(s)
            if c != 0:
                msgs.append(f'OLD x{c}: {s[:90]!r}')
        status = 'OK  ' if not msgs else 'FAIL'
        print(f'{status} {label}')
        for m in msgs:
            print('     ' + m)
        bad += bool(msgs)
    print(f'groups={len(CHECKS)} new_strings={n_new} old_strings={n_old} failing_groups={bad}')
    print('RESULT', 'PASS' if bad == 0 else 'FAIL')
    return 0 if bad == 0 else 1


if __name__ == '__main__':
    sys.exit(main())
