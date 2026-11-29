# R7 review: cc_7

Reviewer cc_7 (Claude). Plan under review: `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, byte-identical to
`planning/reviews/snapshots/PLAN_R6X.md` (v0.8, `daa9f03`, 16,904 lines). Every line number below refers to that file.
Scripts used for recomputation live under
`/Volumes/SANDISK_SSD/tmp/claude-501/-Users-jemanuel-projects-franken-chemistry/57e5a928-1cce-40a8-9161-cb12531a2b4a/scratchpad/cc7/`
(`v1.py`, `ed11.py`, `x05.py`, `x05b.py`, `cites.py`); each was run with `python3 -I`.

## 1. Verdict and steady-state call

**NOT STEADY, narrowly. The reason is one High, and it is not architectural.** R6X's `CrossingForecast` (§9.7; ED-12)
gives a single marginal-only formula, the Fréchet union bound `[max_k p_k, min(1, Σ_k p_k)]`, for every crossing
forecast. Its own type distinguishes three path functionals, two between-checkpoint rules and an absorbing flag, and the
formula is valid for only one of those combinations: non-absorbing `FirstCrossing` under `DiscreteInspectionOnly`.
- For reversible `TerminalFailure`, the bound excludes the true value. Marginals `(0.10, 0.05)` give `[0.10, 0.15]`
  against a true `0.05`.
- For `PersistentFailure` and for continuous-time excursions the bound is likewise unsound.
- No arm of G-DUR-510 or BD-147 can fail an implementation that applies the formula everywhere.

This is a definite error with no test that can fail it (R7-cc_7-01). The fix is a scoping rule plus one gate arm, both
written out below. Once it lands as written, my call becomes STEADY.

Everything else I found is Medium or Low with a local fix:

- **Two Mediums are bead-level and should land before `import_beads.py` runs:**
  - R7-cc_7-02: `IdentifiedResult` has no type, no owning crate and no creating bead, although M1's BD-128 and M2's
    BD-400 and BD-506 already emit it.
  - R7-cc_7-03: ED-23 relabelled the M1 card field `state_effect` as an M3 design, and nothing mints its M1 schema.
- **Five more Mediums** each give a reflected item a missing control or remove a surviving contradiction (-04 to -08).
- **Four Lows** (-09 to -12).

R6X's vocabulary is coherent end to end:
- §54.0 rule 7's three fields.
- `CriterionNotMet`.
- `CalibrationAssessment`'s mapping onto rule 7.
- The feasibility states.
- `ScoringTarget`.
- The experiment action set.
- §48.12's four dimensions.
- INV-WEDGE-03's integrity and coverage.

These compose without contradiction where I applied them. There are three exceptions:
1. `IdentifiedResult` is named but never defined (-02).
2. "coverage" collides with interval coverage in §10.3 (-10).
3. The glossary carries almost none of the new terms (-11).

The R3X re-trace gives four entries REFLECTED and AR10 PARTIAL (section 6.1). AR10 stays PARTIAL because of one
pre-existing sentence (-09), not because of R6X.

## 2. Audit verdict table

| Item | Verdict | Where it landed (§ and IDs) | Acceptance test ID(s) | Finding ids |
|---|---|---|---|---|
| ED-02 | FULLY REFLECTED | §10.1 `MissingnessContract` (2063), §10.2; OPEN-DATA-04; PD-430 | G-DATA-70 (c); BD-456 | — |
| ED-03 | FULLY REFLECTED | §10.3 `ObservationFiltration` (2191); INV-CLM-81; PD-431 | G-CLM-07 (b) (2434); BD-159 | — |
| ED-04 | FULLY REFLECTED | §27.4 `ExperimentActionKind::DiagnosticInfeasibleFormulation` (5814); PD-435 | G-GYM-08 (b); BD-162 | — |
| ED-05 | FULLY REFLECTED | §25.7 `ExperimentalUnitHierarchy`; INV-GYM-80 | G-GYM-80 (b) (df = 18); BD-501 | — |
| ED-06 | SUBOPTIMAL | §25.7 `DeviationStrategy` (5206), `ProtocolDeviation.realized_state`; §35.1 (7748–7754) | G-GYM-80 (e); BD-501 | R7-cc_7-06 |
| ED-10 | FULLY REFLECTED | §10.1 `ScoringTarget`, §10.2, §8.4, §34.7; PD-432; `FCHEM-GYM-SCORING-TARGET` (§29.6) | G-DATA-04; BD-456 | — |
| ED-11 | GAP (no honest positive control) | §10.3 `CalibrationAssessment` (2150–2168); PD-433 | G-CLM-07 (c); BD-158, BD-159 | R7-cc_7-05 |
| ED-12 | WRONG (formula over-scoped) | §9.7 `CrossingForecast` (1948–1975); INV-DUR-510 (2003); PD-434 | G-DUR-510 (2004, 12032); BD-147 | R7-cc_7-01 |
| ED-17 | FULLY REFLECTED | §26.6 (5528–5548), §6.7 (1267–1270), §28A.1 A01; PD-437 | G-GYM-62 (b); G-GYM-43 (a) | (-02 places its three claim kinds in the owning type) |
| ED-18 | FULLY REFLECTED | §27.4 (5771–5778), §9.5 (1834–1840); PD-438 | G-GYM-82 (d); BD-506 | — |
| ED-19 | FULLY REFLECTED | §27.4 (5762–5770), §7.6 `NoKnownIdentifyingAction` (1473–1476), BET-45, A05; PD-439 | G-GYM-82 (a); G-GYM-42; BD-506 | — |
| ED-20 | FULLY REFLECTED | §6.4 `SelectionEpisodeId` (1174), §10.4, §27.3 | G-CLM-71 episode arm (BD-451); G-DATA-71 (BD-457) | — |
| ED-22 | FULLY REFLECTED | §25.7 power and batch arm | G-GYM-80 (c); BD-501 | — |
| X02 | FULLY REFLECTED (one Low) | §27.4 `ExperimentActionKind`/`ExperimentActionSpec` (5811–5826); A01, A05; BET-510, KILL-GYM-510 | G-GYM-510; §56.6 M3/M4 rows | R7-cc_7-12 |
| X05 | SUBOPTIMAL | §26.6 (5549–5571); §27.4 `ObservabilityReport.identified`; §29.7 item 2; BET-511, KILL-GYM-511; PD-436 | G-GYM-511 (5576, 12080) | R7-cc_7-02, R7-cc_7-04 |
| ED-01 | FULLY REFLECTED | §31.7, §31.8 `NormalizationMap`/`ExpressionClassCertificate`; ADR-090; PD-440 | G-DATA-90 | — |
| ED-07 | FULLY REFLECTED | §34.7 `TargetAudit`; L18; INV-DATA-96; ADR-099; PD-441 | G-DATA-99 | — |
| ED-08 | RESIDUE | §23 header, §23.1 (4698, 4718, 4738–4746); PD-442 | G-PROT-03 (4844–4853); BD-086, BD-191 | R7-cc_7-07 |
| ED-09 | FULLY REFLECTED | §36.2 (7895–7911); PD-443 | G-DATA-12 (iv); BD-128 | (-02 gives BD-128's output its type) |
| ED-13 | FULLY REFLECTED | §30.2, §30.7, §30.8; ADR-095; PD-444 | G-ID-90 (b) | — |
| ED-14 | FULLY REFLECTED | §13.3 `EquivalencePurpose` (2810), §30.2 `IngredientRef`, §30.8; PD-445 | G-ID-90 (c) | — |
| ED-15 | RESIDUE | §33.7 (7465–7520); OPEN-DATA-90 (7522, 12417); ADR-093; PD-446 | G-DATA-93 (e)–(g); BD-550 | R7-cc_7-08 |
| ED-16 | FULLY REFLECTED | §34.6 (7604–7626), §1.6 (586), §27.3 `BlindedArchive`, §37.6 (8341); PD-447 | G-GYM-09 | — |
| ED-23 | SUBOPTIMAL (phase) | §24.3 item 4 (4957–4997), §23.1 (4714); BET-530, KILL-GYM-530; PD-448 | G-GYM-530 (12081); §56.6 (13953) | R7-cc_7-03 |
| ED-24 | FULLY REFLECTED | §8.4 `InstrumentCalibrationState`, §23.1; BET-531, KILL-GYM-531; PD-449 | G-GYM-531 (12082) | — |
| X06 | FULLY REFLECTED (one Low) | §29.7 item 2 (6343–6365); BET-532, KILL-GYM-532 | G-GYM-532 (12083) | R7-cc_7-10 |
| X08 | FULLY REFLECTED | §29.7 items 4–5 (6372–6379), §37.6 (8338–8360); BET-533, KILL-GYM-533 | G-GYM-533 (12084) | — |

I checked the preserve list (external review, lines 66–79) for every item above. Items 1–7 and 10 are intact where my
partition touches them. Item 6 ("exact computation, numerical verification, empirical validation") is weakened at
exactly two places, both corrected below: INV-SUB-12's class-to-semantics shortcut (-09) and the missing soundness flag
on `IdentifiedSet` (-04).

## 3. Findings table

| id | severity | job | item or section | problem | fix |
|---|---|---|---|---|---|
| R7-cc_7-01 | High | audit | ED-12; §9.7, INV-DUR-510, G-DUR-510, BD-147 | The marginal-only Fréchet union bound is stated for every `CrossingForecast`. It is unsound for reversible `TerminalFailure`, for `PersistentFailure` and for non-absorbing continuous-time crossing, and no test can fail it | Scope the bound by functional, rule and absorbing flag; amend INV-DUR-510; add G-DUR-510 arm (e) with PD-480 |
| R7-cc_7-02 | Medium | review | X05, ED-09, ED-17; §26.6, BD-128 | `IdentifiedResult` has no type, owning crate or creating bead. M1's BD-128 (`fchem-protocol`) and M2's BD-400 (`fchem-rung-meso`, L3) and BD-506 (`fchem-arena`) already emit it, so three crates would each invent one | Define it in §26.6 as a Rust sketch in `fchem-claim` (L1, the lowest common dependency), with ED-17's claim kinds and a `SetEnclosure`; BD-128 creates it |
| R7-cc_7-03 | Medium | audit | ED-23; §24.3 item 4, BD-086 | R6's M1 lineage rule (Perturbing by default, justified NonPerturbing, replicates as siblings) was replaced by a design labelled M3/M4, while M1's `ProtocolCard.state_effect` has that type. No M1 bead mints the schema | Split the phase: the schema and the fresh-eligibility rule are M1 (BD-086); descendants, mass closure and planning stay M3/M4 |
| R7-cc_7-04 | Medium | audit | X05; §26.6, G-GYM-511 | Decision invariance can be certified from the two fitted spectra alone. The fixture cannot fail a finite-enumeration implementation, and the set-membership tolerance is unregistered | `IdentifiedSet` declares `Sound` or `Sampled`, and only a `Sound` enclosure certifies invariance. Register the tolerance, add spectrum C and a `t = 4,000 s` arm with PD-482 |
| R7-cc_7-05 | Medium | audit | ED-11; G-CLM-07 (c), BD-159, §50.2 | Arm (c) has no honest control that earns `CompatibleWithRegisteredTolerances`, so an always-negative assessor passes (against §54.0 rule 2) | Add the 1,000-point quantile-grid calibrated control with exact Clopper–Pearson intervals; PD-481 |
| R7-cc_7-06 | Medium | audit | ED-06; §25.7, G-GYM-80 (e), BD-501 | The text says each comparison's `DeviationStrategy` is part of its sealed estimand, but the type gives one strategy per `AllocationPlan`. G-GYM-80 (e) scores two strategies on the same runs | Move `deviation_strategy` into `ContrastAnalysis`; PD-484 |
| R7-cc_7-07 | Medium | audit | ED-08; §23.3 (4815, 4817, 4830, 4831), §39.7 (9012, 9016, 9022, 9023) | The tables still assign driver kernels to PROT-DSC-04, PROT-AGE-06 and (at M2) PROT-AGE-07. BD-191 and G-PROT-03 require those cards to pass with zero `ExecutionBinding`s | Relabel the columns as the driver of an admitted binding, and mark these cards "no binding" |
| R7-cc_7-08 | Medium | audit | ED-15; OPEN-DATA-01 defaults (7448, 12410), §33.7 | OPEN-DATA-01's default still allows ThermoML "fetch-at-test" and T-FACTS extraction, which OPEN-DATA-90 denies for `Unknown`-basis releases. `Obtain`/`Retain` against T-QUARANTINE is unstated | Condition the default on OPEN-DATA-90 grants; state `Obtain`/`Retain` for quarantine; add G-DATA-93 arm (h) |
| R7-cc_7-09 | Low | review (R3X re-trace AR10) | INV-SUB-12 (10489–10490), BD-604 | "`Exact` adds `ExactValue`" gives outward-rounded intervals, which §45.1 places in class `Exact`, exact-value semantics. That contradicts §45.5 rule 3, and no test fails it | Split the semantics by representation; add a BD-604 planted arm, PD-483 |
| R7-cc_7-10 | Low | review | Integrity vs coverage; §10.3 (2167), INV-WEDGE-03 (8153), §29.7 | "Coverage" is defined as the share of journey stages, but §10.3 reuses it inside a paragraph where coverage means interval coverage, and §29.7 applies it to decisions | Name it evaluation coverage and give its denominator per receipt scope |
| R7-cc_7-11 | Low | review | App. A glossary (14081–14237) | The header says R6X terms were added, but the core R6X vocabulary has 0 rows (section 5, sweep 15) | Add the 18 rows given |
| R7-cc_7-12 | Low | audit | X02; §27.4 enum (5811–5822) | X02's "method comparisons" action has no variant | Add `MethodComparison` |

## 4. Findings in detail

### R7-cc_7-01 (High, audit, ED-12): the marginal-only crossing bound is stated for combinations where it is unsound

**Rationale.** §9.7's own type separates three things:
- `event: PathFunctionalKind`: `FirstCrossing`, `PersistentFailure{dwell}` or `TerminalFailure`;
- `between_checkpoints: CrossingInterpRule`: `DiscreteInspectionOnly` or `ContinuousTimeBridge`;
- `absorbing: bool`.

It then gives one marginal-only formula for all of them. The formula `[max_k p_k, min(1, Σ_k p_k)]` bounds the union
of the checkpoint failure events. That union is the event only for `FirstCrossing` observed at checkpoints. Checked
with python3 (`x05b.py`):

1. **Reversible `TerminalFailure`** (the paragraph names water uptake and temporary tack). The event at a checkpoint
   horizon `t_K` is the failed state at `t_K`, whose probability is the marginal `p_K` itself.
   - Marginals `(0.10, 0.05)`: `TerminalFailure` at `t_2` = `0.05`.
   - The stated formula gives `[0.10, 0.15]`, which excludes the true value.
   - INV-DUR-510 ("checkpoint marginals alone never yield a point crossing probability") also forbids reporting the
     correct point.
2. **`PersistentFailure` whose dwell spans both checkpoints.** The event is an intersection, bounded by
   `[max(0, p_1 + p_2 − 1), min(p_1, p_2)]` = `[0, 0.10]` for `(0.1, 0.1)`.
   - The comonotone, independent and exclusive worlds give `0.10`, `0.01` and `0`.
   - The stated `[0.10, 0.20]` excludes two of them.
3. **Non-absorbing `ContinuousTimeBridge`.** An excursion that recovers between checkpoints enters no `p_k`. A world in
   which every unit crosses between `t_1` and `t_2` has crossing probability `1.0` for any checkpoint marginals, so the
   upper end `Σ_k p_k` is unsound and the valid marginal-only bound is `[max_k p_k, 1]`.
4. **With `absorbing = true`** a crossing leaves the failed state at every later checkpoint. `FirstCrossing` by `t_K`
   is then the point `p_K`, and decreasing marginals contradict the declaration.

The plan's own three-world example (`0.10`, `0.19`, `0.20`) is a non-absorbing world under discrete inspection, so the
existing arm (a) stays correct once that combination is declared.

**Why High.** An implementer of BD-147 who follows §9.7 writes one `frechet(p)` function for the `MarginalFrechetBounds`
derivation. They then emit set-valued bounds that exclude the truth for a functional the plan names for reversible
properties. That is a sound-bound claim that is false, which the epistemic contract forbids. G-DUR-510 (a)–(d), its
§50.2 row and BD-147 test only non-absorbing discrete `FirstCrossing`, so no arm can fail the implementation.

**Current text (§9.7, 1966–1969):**

```
only checkpoint marginals are available, the system emits set-valued Fréchet crossing bounds
`[max_k p_k, min(1, Σ_k p_k)]` rather than silently imposing temporal independence; requesting a point crossing
probability from marginals alone refuses `FCHEM-DUR-PATH-LAW-UNDECLARED` (INV-DUR-510).
```

**Replacement:**

```
only checkpoint marginals `p_k` (the probability of the failed state at checkpoint `t_k ≤ t_h`) are available, the
system emits the set-valued bound that the declared path functional, between-checkpoint rule and absorbing flag
determine, rather than silently imposing temporal independence (R7 review). With `absorbing = false`:
`FirstCrossing` under `DiscreteInspectionOnly` gets the Fréchet union bound `[max_k p_k, min(1, Σ_k p_k)]`, and under
`ContinuousTimeBridge` gets `[max_k p_k, 1]`, because an excursion that recovers between checkpoints enters no `p_k`;
`TerminalFailure` at a checkpoint horizon `t_K` is the marginal `p_K` itself and between checkpoints is `[0, 1]`;
`PersistentFailure{dwell}` over the checkpoint windows `w` its dwell spans gets
`[max_w max(0, Σ_{k∈w} p_k − (|w| − 1)), min(1, Σ_w min_{k∈w} p_k)]`. With `absorbing = true`, `FirstCrossing` and
`TerminalFailure` by a checkpoint horizon are the point `p_K` (between checkpoints `t_K < t_h < t_{K+1}`:
`[p_K, p_{K+1}]` under `ContinuousTimeBridge`, `p_K` under `DiscreteInspectionOnly`), and marginals that decrease
refuse `FCHEM-DUR-PATH-LAW-UNDECLARED` as inconsistent with absorption. Requesting any other point probability from
marginals alone refuses `FCHEM-DUR-PATH-LAW-UNDECLARED` (INV-DUR-510).
```

**Current text (INV-DUR-510, 2003):**

```
checkpoint marginals alone never yield a point crossing probability, and nested horizon probabilities stay coherent (§9.7; R6X review, ED-12)
```

**Replacement:**

```
checkpoint marginals alone yield a point value only for `TerminalFailure` at a checkpoint horizon and for an absorbing `FirstCrossing` at a checkpoint horizon, and otherwise only §9.7's bound for the declared functional, between-checkpoint rule and absorbing flag; nested horizon probabilities stay coherent (§9.7; R6X review, ED-12; R7 review)
```

**Current text (G-DUR-510, §9.7 table, 2004):**

```
(d) path-functional validation scores observed path functionals directly and never passes solely on per-checkpoint marginal coverage | M2 (BD-147) |
```

**Replacement:**

```
(d) path-functional validation scores observed path functionals directly and never passes solely on per-checkpoint marginal coverage; (e) marginal-only bounds by functional and rule (R7 review): arm (a)'s worlds declare `absorbing = false` and `DiscreteInspectionOnly`; with marginals `(0.10, 0.05)` and `absorbing = false`, `TerminalFailure` at `t_2` is `0.05`, and `FirstCrossing` is `[0.10, 0.15]` under `DiscreteInspectionOnly` and `[0.10, 1]` under `ContinuousTimeBridge`, with a planted world whose every unit makes an excursion between the checkpoints (crossing probability `1.0`) inside the latter; with marginals `(0.1, 0.1)`, `PersistentFailure` spanning both checkpoints is `[0, 0.10]` and contains the comonotone `0.10`, independent `0.01` and exclusive `0` worlds; with `absorbing = true` the same marginals give the point `0.10` and decreasing marginals refuse `FCHEM-DUR-PATH-LAW-UNDECLARED`; a mutant applying the union bound to every functional and rule (PD-480) emits `[0.10, 0.15]` for `TerminalFailure`, excluding the true `0.05`, and fails | M2 (BD-147) |
```

**Current text (§50.2 G-DUR-510†, 12032):**

```
path-functional predictions validated directly rather than from checkpoint marginals alone | Planted path-law fixtures (PD-434) |
```

**Replacement:**

```
path-functional predictions validated directly rather than from checkpoint marginals alone; arm (e): marginal-only bounds scoped by functional, rule and absorbing flag (`TerminalFailure` at `t_2` = 0.05 from marginals (0.10, 0.05); continuous non-absorbing `FirstCrossing` [0.10, 1]; `PersistentFailure` [0, 0.10]; union-bound-everywhere mutant PD-480 fails; R7 review) | Planted path-law fixtures (PD-434, PD-480) |
```

**Current text (BD-147, 13821):**

```
and path-functional predictions are validated directly rather than from checkpoint marginals alone; CG3-06 fails PD-30;
```

**Replacement:**

```
and path-functional predictions are validated directly rather than from checkpoint marginals alone; G-DUR-510 arm (e): marginal-only bounds by functional, between-checkpoint rule and absorbing flag, with the union-bound-everywhere mutant PD-480 failing (R7 review); CG3-06 fails PD-30;
```

**App. K, after the PD-434 row:**

```
| PD-480 | applying the marginal-only Fréchet union bound to every crossing functional and between-checkpoint rule (`[0.10, 0.15]` for a reversible `TerminalFailure` whose true value is `0.05`) | §9.7 (G-DUR-510 (e); BD-147) |
```

### R7-cc_7-02 (Medium, review, X05, ED-09, ED-17): `IdentifiedResult` is named everywhere and defined nowhere

**Rationale.** `grep -n -E 'enum IdentifiedResult|struct IdentifiedResult|IdentifiedResult *\{|IdentifiedSet *\{' PLAN`
returns 0 hits. The one typed use is `ObservabilityReport.identified: Vec<IdentifiedResult>` (5748, in `fchem-arena`).
The type is nevertheless emitted before its §26.6 phase label ("M3 synthetic, M4 flagship"):

| Bead | Phase | Crate | Use |
|---|---|---|---|
| BD-128 | M1 | `fchem-protocol`/`fchem-packs`, L4/L1 | Fixture class (iv) "returning `IdentifiedResult` (§26.6; X05)" (13722) |
| BD-400 | M2 | `fchem-rung-meso`, L3, deps "polymer, claim" | "the integrity output an `IdentifiedSet`" |
| BD-506 | M2 | `fchem-arena` | "never enlarges an `IdentifiedSet` (§26.6)" |

`fchem-rung-meso` (L3) cannot depend on `fchem-protocol` or `fchem-arena` (L4; §44.2 rows 15, 18, 19). Each bead would
therefore define its own type. That breaks the one-owner rule (brief rule 5: K-STAT owns `IdentifiedResult`), and §27.4
and §29.7 would receive three incompatible types.

The plan's own layering determines the home: `fchem-claim` (L1) is the lowest crate that all consumers depend on, and
it already owns `ClaimForm`. `planning/tools/plan_beads_parse.py` confirms that BD-128 is an ancestor of BD-400 and
BD-506, so BD-128 can create the type without a DAG change.

The fix also gives ED-17's three claim kinds (5534–5537: `PhysicalParameterClaim`, `PredictiveEffectiveParameter`,
`IdentifiedCombination`) a typed home. Today they too appear only in prose. The `enclosure` field carries R7-cc_7-04.

**Current text (§26.6, 5549–5550):**

```
- **First-class partial identification and decision invariance (`IdentifiedResult`; M3 synthetic, M4 flagship; extends
  A01 and A05; R6X review, X05).**
```

**Replacement:**

```
- **First-class partial identification and decision invariance (`IdentifiedResult`; type in `fchem-claim` from M1,
  BD-128; decision consumer M3 synthetic, M4 flagship; extends A01 and A05; R6X review, X05; R7 review).**
```

**Current text (§26.6, 5569–5571):**

```
  propagating `IdentifiedResult` sets with decision-invariance checking preserves functional coverage and achieves lower
  decision regret per measurement than a forced point-parameter pipeline (entry: G-GYM-62 and G-GYM-82; acceptance:
  G-GYM-511; kill: KILL-GYM-511).
```

**Replacement (the same three lines, followed by a new block before the gate table):**

````
  propagating `IdentifiedResult` sets with decision-invariance checking preserves functional coverage and achieves lower
  decision regret per measurement than a forced point-parameter pipeline (entry: G-GYM-62 and G-GYM-82; acceptance:
  G-GYM-511; kill: KILL-GYM-511).

```rust
pub enum IdentifiedResult {                     // fchem-claim (L1): the one owner (R6X review, X05; R7 review)
    IdentifiedFunctional { functional: FunctionalId, support: ValidityDomain, value: Evidence<f64> },
                                                // e.g. E′(ω) on [ω_min, ω_max], K√D, recoverable latent capacity
    IdentifiedSet { members: SetRepresentation, compatibility: CompatibilityToleranceRef, enclosure: SetEnclosure },
    CompatibleExplanationDistribution { hypotheses: Vec<(MechanismId, Prob)>, compatibility: CompatibilityToleranceRef },
}
pub enum SetEnclosure {                         // how the compatible set is represented (R7 review)
    Sound { certificate: EnclosureReceipt },    // `CertifiedEnclosure` semantics (§45.5) of the set or of each
                                                //   decision functional over it
    Sampled { members: u32 },                   // finitely many compatible members: refutes invariance, never certifies it
}
pub struct IdentifiedOutput {                   // what an inverse or fitting pass returns (§36.2, §26.6, §27.4)
    pub result: IdentifiedResult,
    pub kind: InverseClaimKind,                 // PhysicalParameterClaim | PredictiveEffectiveParameter{endpoint}
                                                //   | IdentifiedCombination (R6X review, ED-17)
    pub status: ExtrapolationStatus,            // InSupport | Extrapolated{distance}
    pub propagation: UncertaintyPropagationRef,
}
```

An `IdentifiedResult` is an analysis output, never a `ClaimForm` or a grant. A slot claim built from it takes the form
and grants its own admission earns (§6.4), and an `IdentifiedSet` never yields a point value for a parameter it leaves
unidentified.
````

**Current text (BD-128, 13722):**

```
and (iv) limited-band DMA returning `IdentifiedResult` (§26.6; X05) rather than unrestricted point recovery (`PD-443` fails)
```

**Replacement:**

```
and (iv) limited-band DMA returning §26.6's `IdentifiedResult`, which this bead defines in `fchem-claim` as its one owner (`SetEnclosure::Sampled` unless a sound enclosure is computed; R7 review), rather than unrestricted point recovery (`PD-443` fails)
```

### R7-cc_7-03 (Medium, audit, ED-23): the M1 card field `state_effect` lost its M1 schema and rule

**Rationale.** In R6, §24.3 item 4 was an M1 rule:

> The card's `state_effect` decides lineage. `Destructive` (compression set, extraction, TGA) ends it; replicates are
> siblings. `Perturbing{slots}` ... The default is `Perturbing` of every slot; `NonPerturbing` must be justified on the
> card.

(`snapshots/PLAN_R6.md:4421–4423`.) R6X replaced it with a design headed "DESIGN; M3 synthetic, M4 flagship" (4957). §56.6
mints `MaterialFlowEffect` only at M3–M4 (13953). However, the M1 `ProtocolCard` already carries
`pub state_effect: StateEffect` of the new type (4714), and BD-086 (M1) implements that card schema without mentioning
it.

The M2 sequential-design gate G-GYM-81 (BD-503) relies on "a destructive assay consumes its specimen" (13846). An M1
implementer must therefore choose between:
- implementing the M3 type early, without a bead; or
- inventing an M1 subset, whose later replacement changes the canonical card schema.

The dependent sentence "replicates are siblings" is gone. The fix is determined by the plan's own text: the
`NonPerturbing`, `Perturbing` and `Consumed` variants already encode R6's rule, and KILL-GYM-530's fallback ("binary
fresh-specimen consumption in planning while keeping mass-balance descendant lineage records") already defines the
pre-M3 behaviour.

**Current text (§24.3, 4957):**

```
4. **Material flow and eligibility (DESIGN; M3 synthetic, M4 flagship; R6X review, ED-23).** A protocol's `state_effect`
```

**Replacement:**

```
4. **Material flow and eligibility (DESIGN; schema and fresh-eligibility rule M1, BD-086; descendants, mass closure and
   planning M3 synthetic, M4 flagship; R6X review, ED-23; R7 review).** A protocol's `state_effect`
```

**Current text (§24.3, 4977):**

```
   Fresh-state eligibility ends whenever a protocol is destructive or perturbs required slots, so offering a
```

**Replacement:**

```
   From M1 every card declares its full `StateEffect` (BD-086): the default flow is `Perturbing` of every slot,
   `NonPerturbing` carries its justification, and replicates on distinct specimens are siblings. Until G-GYM-530
   passes, a declared descendant flow (`SurvivingTransformed`, `Subsamples`, `ExtractsAndResidues`, `UnretainedLoss`)
   is recorded for audit, but planning treats it as binary fresh-specimen consumption (KILL-GYM-530's fallback;
   R7 review). Fresh-state eligibility ends whenever a protocol is destructive or perturbs required slots, so offering a
```

**Current text (BD-086, 13641):**

```
and adding/swapping an `ExecutionBinding` leaves `ProtocolId` byte-identical (`PD-442` fails); a mutated card refuses |
```

**Replacement:**

```
and adding/swapping an `ExecutionBinding` leaves `ProtocolId` byte-identical (`PD-442` fails); every card carries §24.3's full `StateEffect` schema, and `protocol.check` refuses a card without one or a `NonPerturbing` flow without its justification (R6X review, ED-23; R7 review); a mutated card refuses |
```

### R7-cc_7-04 (Medium, audit, X05): decision invariance can be certified from a finite list of fitted spectra

**Rationale.** §26.6 says the engine "evaluates whether every compatible explanation in the set yields the same
optimal, requirement-satisfying decision" (5557–5558). That is the right intent. However:
- G-GYM-511's fixture holds only the two fitted spectra A and B.
- The membership tolerance is never registered. Only B's distances are given.

So an implementation that checks the decision on the listed members passes every arm, while it certifies invariance
where a third compatible spectrum would change the decision. Recomputed with python3 (`x05.py`, `x05b.py`), against the
fixture's registered requirement `E(t) ≥ 1.25` MPa (5576).

Proposed tolerance: `max |ΔE″| ≤ 1.0e-3` MPa and `max rel |ΔE′| ≤ 1.0e-6` over `ω ∈ [0.1, 100]` rad/s, and B meets it.
Spectrum C has `E_∞ = 0.6` MPa, `E₁ = 2.0` MPa at `τ₁ = 1.0` s, and `E₂ = 0.9` MPa at `τ₂ = 10⁴` s.

| Spectrum | max rel ΔE′ | max \|ΔE″\| (MPa) | E(10 s) | E(4,000 s) | E(20,000 s) |
|---|---|---|---|---|---|
| A | — | — | 1.50009 | 1.50000 | 1.50000 |
| B (plan) | 3.29e-7 | 5.00e-4 | 1.49959 | 1.33516 | 1.06767 |
| C (new) | 5.92e-7 | 9.00e-4 | 1.49919 | 1.20329 | 0.72180 |

At `t = 4,000 s`, A and B pass the requirement and C fails. A finite-enumeration implementation over {A, B} certifies
invariance; a sound one does not. I scanned single added modes within the same tolerance. The minimum of `E(4,000 s)`
is 1.14890 and the minimum of `E(10 s)` is 1.49900, both at `τ ≈ 1.5 × 10⁴` s with `E_∞ → 0`. A sound enclosure
therefore still certifies the `t = 10 s` arm and refutes the `t = 4,000 s` one. The multi-mode linear-program minimum
is **[U]**; any enclosure whose lower end at `t = 10 s` stays above 1.25 certifies that arm.

The fix is determined by §45.5's numerical semantics (`CertifiedEnclosure` versus `EmpiricalEstimate`) and the
fail-closed defaults. It is carried by the `SetEnclosure` field of R7-cc_7-02.

**Current text (§26.6, 5557–5558):**

```
every compatible explanation in the set yields the same optimal, requirement-satisfying decision
  (*decision invariance*); if so,
```

**Replacement:**

```
every compatible explanation in the set yields the same optimal, requirement-satisfying decision
  (*decision invariance*), certified only from a `SetEnclosure::Sound` enclosure of the decision functional over the
  set, while a `Sampled` set can refute invariance and never certify it, so an unresolved check counts as not invariant
  (R7 review); if so,
```

**Current text (G-GYM-511, §26.6 table, 5576):**

```
on the two-spectrum Prony fixture (`ω ∈ [0.1, 100]` rad/s, max rel `ΔE′ = 3.29e-7`), both compatible spectra remain in `IdentifiedSet`; against the fixture's registered requirement `E(t) ≥ 1.25` MPa, propagation to `t = 10` s certifies decision invariance (`1.50009` and `1.49959` MPa both pass) and requests zero extra assays,
```

**Replacement:**

```
on the Prony fixture (`ω ∈ [0.1, 100]` rad/s; registered compatibility tolerance `max |ΔE″| ≤ 1.0e-3` MPa and `max rel |ΔE′| ≤ 1.0e-6`; spectrum B at `5.00e-4` MPa and `3.29e-7`, and a third spectrum C, `E_∞ = 0.6` MPa, `E₁ = 2.0` MPa at `τ₁ = 1.0` s, `E₂ = 0.9` MPa at `τ₂ = 10⁴` s, at `9.00e-4` MPa and `5.92e-7`; R7 review), the compatible spectra remain in `IdentifiedSet`; against the fixture's registered requirement `E(t) ≥ 1.25` MPa, propagation to `t = 10` s certifies decision invariance from a sound enclosure (A, B and C at `1.50009`, `1.49959` and `1.49919` MPa; single-added-mode lower end `1.49900`) and requests zero extra assays; at `t = 4,000` s A (`1.50000`) and B (`1.33516`) pass while C (`1.20329`) fails, so the sound enclosure reports non-invariance, and a finite-enumeration mutant certifying invariance from the fitted members A and B alone (PD-482) fails;
```

**Current text (§50.2 G-GYM-511†, 12080):**

```
On two-spectrum Prony fixture (`ω ∈ [0.1, 100]` rad/s, max rel `ΔE′ = 3.29e-7`; entry: G-GYM-62, G-GYM-82), both spectra stay in `IdentifiedSet`; short-time `t = 10` s (`1.50009` vs `1.49959` MPa) certifies decision invariance with zero extra assays,
```

**Replacement:**

```
On the Prony fixture (`ω ∈ [0.1, 100]` rad/s; tolerance `|ΔE″| ≤ 1.0e-3` MPa, rel `|ΔE′| ≤ 1.0e-6`; spectra A, B and C; entry: G-GYM-62, G-GYM-82), all stay in `IdentifiedSet`; against `E(t) ≥ 1.25` MPa, short-time `t = 10` s certifies decision invariance from a sound enclosure with zero extra assays, `t = 4,000` s (A `1.50000`, B `1.33516` pass; C `1.20329` fails) reports non-invariance, and the finite-enumeration mutant (PD-482) fails (R7 review);
```

In the same row's Evidence cell, replace `Planted partial-ID fixture suite (PD-436)` with
`Planted partial-ID fixture suite (PD-436, PD-482)`.

**App. K, after the PD-436 row:**

```
| PD-482 | certifying decision invariance from a finite list of fitted compatible members (`SetEnclosure::Sampled`) instead of a sound enclosure of the decision functional | §26.6 (G-GYM-511) |
```

### R7-cc_7-05 (Medium, audit, ED-11): the calibration-assessment arm has no honest positive control

**Rationale.** All four fixtures in G-CLM-07 (c) must receive `Contradicted` or `InsufficientlyInformative` (2434; §50.2
12012; BD-159 13843). An assessor that never emits `CompatibleWithRegisteredTolerances` therefore passes the arm.
§54.0 rule 2 requires two-directional liveness: "its planted defect fails and its honest control passes (G-VV-CGR-06)".

A deterministic honest control exists:
- **Fixture.** A calibrated `N(0, 1)` forecast scored on the 1,000-point quantile-grid truth
  `y_i = Φ⁻¹((i − 0.5)/1000)`, with two declared interleaved subgroups of 500 (odd and even `i`).
- **Coverage.** Exactly 0.500, 0.800 and 0.950, overall and in each subgroup (`ed11.py`).
- **Exact Clopper–Pearson 95% intervals:**

  | Level | Overall (n = 1,000) | Per subgroup (n = 500) |
  |---|---|---|
  | 50% | [0.46855, 0.53145] | [0.45529, 0.54471] |
  | 80% | [0.77384, 0.82438] | [0.76221, 0.83420] |
  | 95% | [0.93461, 0.96266] | [0.92707, 0.96738] |

- **Tolerance.** Every interval lies inside a registered tolerance of ±0.05 about nominal.
- **Check on the script.** The same script reproduces the plan's n = 2 interval `[0.15811, 1.00000]`.

**Current text (G-CLM-07, §11.4, 2434):**

```
receive distinct, correctly scoped assessments (`Contradicted` naming, respectively, the coverage-and-sharpness, 95%-tail and subgroup diagnostics; `InsufficientlyInformative` for the two-observation family) and never acquire `CompatibleWithRegisteredTolerances` by default no-alarm logic | M2 |
```

**Replacement:**

```
receive distinct, correctly scoped assessments (`Contradicted` naming, respectively, the coverage-and-sharpness, 95%-tail and subgroup diagnostics; `InsufficientlyInformative` for the two-observation family) and never acquire `CompatibleWithRegisteredTolerances` by default no-alarm logic; the honest control, a calibrated N(0, 1) forecast on the 1,000-point quantile-grid truth `y_i = Φ⁻¹((i − 0.5)/1000)` (coverages exactly 0.500, 0.800 and 0.950 overall and in two declared interleaved subgroups of 500; exact 95% Clopper–Pearson intervals [0.46855, 0.53145], [0.77384, 0.82438] and [0.93461, 0.96266] overall and [0.45529, 0.54471], [0.76221, 0.83420] and [0.92707, 0.96738] per subgroup, all inside the fixture's registered ±0.05 tolerance), receives `CompatibleWithRegisteredTolerances{scope, record}` on its sealed holdout record, so an always-negative assessor (PD-481) fails (R7 review) | M2 |
```

**Current text (§50.2 G-CLM-07†, 12012):**

```
n=2 no-alarm ([0.15811,1.0]; PD-433) get distinct scoped assessments | Fixture run and OC envelope (PD-431, PD-433) |
```

**Replacement:**

```
n=2 no-alarm ([0.15811,1.0]; PD-433) get distinct scoped assessments, and the calibrated 1,000-point quantile-grid control earns `CompatibleWithRegisteredTolerances` (always-negative assessor PD-481 fails; R7 review) | Fixture run and OC envelope (PD-431, PD-433, PD-481) |
```

**Current text (BD-159, 13843):**

```
n=2 no-alarm [[0.15811, 1.0]; PD-433] get distinct scoped assessments, never `CompatibleWithRegisteredTolerances` by default no-alarm logic);
```

**Replacement:**

```
n=2 no-alarm [[0.15811, 1.0]; PD-433] get distinct scoped assessments, never `CompatibleWithRegisteredTolerances` by default no-alarm logic, while the 1,000-point quantile-grid calibrated control earns it and an always-negative assessor (PD-481) fails; R7 review);
```

**App. K, after the PD-433 row:**

```
| PD-481 | a calibration assessor that never emits `CompatibleWithRegisteredTolerances`, failing the quantile-grid calibrated control | §10.3 (G-CLM-07 (c); BD-159) |
```

### R7-cc_7-06 (Medium, audit, ED-06): one deviation strategy per plan, but one per estimand in the text and the gate

**Rationale.** §25.7 says: "Every comparison declares a `DeviationStrategy` as part of its sealed estimand" (5234). §35.1
analyses each deviation "strictly under the sealed `DeviationStrategy`" (7751). G-GYM-80 (e) and BD-501 score
`AsAssignedPolicy` (RMSE 1.0000) and `RealizedMaterialPrediction` (RMSE 0.0000) on the same swapped runs.

The type, however, puts one `deviation_strategy` on `AllocationPlan` (5206), while the estimand lives in
`ContrastAnalysis` (5197). The one sealed plan of the swapped-runs fixture cannot carry both strategies. An implementer
would either seal two plans for one run order, which defeats the seal, or let a single strategy serve both estimands,
which the text forbids. The plan's own sentence decides the fix.

**Current text (§25.7, 5197):**

```
    pub contrasts: Vec<ContrastAnalysis>,     // { estimand, factor_terms, error_strata, target_population }
```

**Replacement:**

```
    pub contrasts: Vec<ContrastAnalysis>,     // { estimand, factor_terms, error_strata, target_population,
                                              //   deviation_strategy } (R6X review, ED-06; R7 review)
```

**Current text (§25.7, 5206–5207):**

```
    pub deviation_strategy: DeviationStrategy,// AsAssignedPolicy | RealizedMaterialPrediction{state_binding}
                                              // | PerProtocolCausal{identification_assumptions} (R6X review, ED-06)
```

**Replacement:**

```
                                              // each ContrastAnalysis seals its DeviationStrategy: AsAssignedPolicy
                                              // | RealizedMaterialPrediction{state_binding}
                                              // | PerProtocolCausal{identification_assumptions} (R6X review, ED-06; R7 review)
```

**Current text (§25.7, 5212):**

```
    pub reason: String, pub recorded_at: LedgerSeq } // immutable; full enrollment kept; handled by deviation_strategy
```

**Replacement:**

```
    pub reason: String, pub recorded_at: LedgerSeq } // immutable; full enrollment kept; handled by each contrast's
                                                     //   sealed deviation_strategy (R7 review)
```

**Current text (G-GYM-80 (e), 5284):**

```
and on the swapped-runs fixture (ED-06, §35.1) `AsAssignedPolicy` records two
```

**Replacement:**

```
and on the swapped-runs fixture (ED-06, §35.1), whose one sealed plan carries two `ContrastAnalysis` entries with their
own strategies (R7 review), `AsAssignedPolicy` records two
```

**Current text (G-GYM-80 (e), 5288–5289):**

```
(post-hoc reassignment refuses `FCHEM-GYM-DEVIATION-STRATEGY`); month 12 (M2; BD-501).
```

**Replacement:**

```
(post-hoc reassignment refuses `FCHEM-GYM-DEVIATION-STRATEGY`, as does scoring either contrast under the other's
strategy, PD-484); month 12 (M2; BD-501).
```

**Current text (BD-501, 13833):**

```
and on swapped runs (ED-06, §35.1) `AsAssignedPolicy` records two immutable `ProtocolDeviation`s
```

**Replacement:**

```
and on swapped runs (ED-06, §35.1), with one sealed plan whose two `ContrastAnalysis` entries carry their own strategies (scoring either under the other's refuses, PD-484; R7 review), `AsAssignedPolicy` records two immutable `ProtocolDeviation`s
```

**App. K, after the PD-183 row family (or at the end of the PD-48x block):**

```
| PD-484 | scoring a sealed contrast under a `DeviationStrategy` other than the one its `ContrastAnalysis` sealed, or one plan-level strategy applied to both estimands of the swapped-runs fixture | §25.7 (G-GYM-80 (e); BD-501) |
```

### R7-cc_7-07 (Medium, audit, ED-08): instrument tables still assign kernels to measured-only cards

**Rationale.** Several texts require PROT-DSC-04, PROT-AGE-06 and, at M2, PROT-AGE-07 to "pass `protocol.check` with zero
`ExecutionBinding`s (no dummy kernel)":
- §23.1 (4740–4743);
- G-PROT-03 (4848–4849);
- BD-191 (13862), which an implementer reads together with §23.3.

Both instrument tables still assign them driver kernels:

| Table | Rows |
|---|---|
| §23.3 | DSC row ending "· `thermal_scan`" (4817, covering PROT-DSC-04); "· `isothermal_hold` with `Irradiance` segments" (4830); "PROT-AGE-07 · `isothermal_hold`" (4831) |
| §39.7 | 9016, 9022 and 9023 |

The column headers are "PROT ids · kernel" (4815) and "Kernel" (9012). PROT-SPEC-01 and PROT-SURF-01 were already
marked "no kernel" (4837, 4838, 9024), so the omission is specific to these three cards. This is residue in tables that
BD-088 and BD-191 implementers read, and §23.1 decides the fix.

**Current text (4815):**

```
| Instrument | PROT ids · kernel | Measures (keys) |
```

**Replacement:**

```
| Instrument | PROT ids · driver kernel of any admitted `ExecutionBinding` (§23.1) | Measures (keys) |
```

**Current text (4817):**

```
(ISO 11357-6 family [U]; measured only; added for J-B, §39.6) · `thermal_scan` |
```

**Replacement:**

```
(ISO 11357-6 family [U]; measured only, zero `ExecutionBinding`s; added for J-B, §39.6) · `thermal_scan` (PROT-DSC-01/02/03 bindings only; R7 review) |
```

**Current text (4830):**

```
a dark-control arm at matched specimen T and RH is mandatory · `isothermal_hold` with `Irradiance` segments |
```

**Replacement:**

```
a dark-control arm at matched specimen T and RH is mandatory · **no binding** (measured only, zero `ExecutionBinding`s, §23.1; its stages are a hold with `Irradiance` segments; R7 review) |
```

**Current text (4831):**

```
| PROT-AGE-07 · `isothermal_hold` (Expose{medium = cleaner,
```

**Replacement:**

```
| PROT-AGE-07 · no binding at M2 (BD-191); from M3 `isothermal_hold` (Expose{medium = cleaner,
```

**Current text (9012):**

```
| PROT | Kernel | Observables (R1 keys) | Mandatory axes | First phase |
```

**Replacement:**

```
| PROT | Driver kernel of an admitted `ExecutionBinding` (§23.1) | Observables (R1 keys) | Mandatory axes | First phase |
```

**Current text (9016):**

```
| PROT-DSC-04 oxidation-induction time | `thermal_scan` (isothermal hold under O₂) |
```

**Replacement:**

```
| PROT-DSC-04 oxidation-induction time | **no binding** (measured only; stages: isothermal hold under O₂; R7 review) |
```

**Current text (9022):**

```
| PROT-AGE-06 light exposure | `isothermal_hold` with `Irradiance` segments |
```

**Replacement:**

```
| PROT-AGE-06 light exposure | **no binding** (measured only; stages: hold with `Irradiance` segments; R7 review) |
```

**Current text (9023):**

```
| PROT-AGE-07 cleaner wipe | `isothermal_hold` (Expose with cleaner, cycles) |
```

**Replacement:**

```
| PROT-AGE-07 cleaner wipe | no binding at M2 (BD-191); from M3 `isothermal_hold` (Expose with cleaner, cycles) inside an admitted `SurfaceTransitionCard`'s box |
```

### R7-cc_7-08 (Medium, audit, ED-15): OPEN-DATA-01's default still permits what OPEN-DATA-90 denies

**Rationale.** ED-15's default (§33.7 7505–7510; OPEN-DATA-90 7522, 12417; BD-550) is that an `Unknown`-basis NIST SRD or
ThermoML release "stays denied for `Compute`, `Validate`, `Train`, commercial use and redistribution". OPEN-DATA-01's
default, unchanged since R1, still reads:
- §33.6 table (7448): "T-FACTS extraction or fetch-at-test only";
- §53.1 (12410): "ThermoML bulk XML is T-QUARANTINE fetch-at-test; commit locators, SHA-256 and bounded T-FACTS".

Fetch-at-test is `Obtain` plus `Compute`. T-FACTS extraction without a counsel-signed `FactsOnly` basis inherits the
container's restrictions (§33.7 "Joins").

Separately, `Purpose` includes `Obtain` and `Retain` (7481), and "a purpose absent from the map is denied" (7471).
§33.7 never says what an `Unknown`-basis release's T-QUARANTINE entry may hold. The tier row (7369) says "locator,
digest and derived receipts", and both a digest of the bytes and derived receipts need purposes that are denied.

No G-DATA-93 arm exercises fetch-at-test, so the surviving default could not be caught.

**Current text (7448):**

```
| OPEN-DATA-01 (R1) | Do NIST/TRC ThermoML terms permit compiled derived packs? | T-FACTS extraction or fetch-at-test only |
```

**Replacement:**

```
| OPEN-DATA-01 (R1) | Do NIST/TRC ThermoML terms permit compiled derived packs? | Locators only; fetch-at-test or bounded T-FACTS extraction only for a release whose `RightsRecord` grants `Obtain`, `Retain` and `Compute` or carries a counsel-signed `FactsOnly` basis (OPEN-DATA-90; R7 review) |
```

**Current text (12410):**

```
ThermoML bulk XML is T-QUARANTINE fetch-at-test; commit locators, SHA-256 and bounded T-FACTS (≤ 32 claims per source)
```

**Replacement:**

```
ThermoML bulk XML is T-QUARANTINE; commit locators, plus SHA-256 digests of bytes obtained under a granted `Obtain`; fetch-at-test and bounded T-FACTS (≤ 32 claims per source) only for a release whose §33.7 `RightsRecord` grants `Obtain`, `Retain` and `Compute` or carries a counsel-signed `FactsOnly` basis, otherwise denied under OPEN-DATA-90's default (R7 review)
```

**Current text (§33.7, 7499):**

```
licence). Metadata discovery and acquisition planning remain available wherever their own permission basis allows it.
```

**Replacement:**

```
licence). Metadata discovery and acquisition planning remain available wherever their own permission basis allows it.
`Obtain` and `Retain` are purposes like any other, so the T-QUARANTINE entry of an `Unknown`-basis release holds its
locator alone until they are granted (R7 review).
```

**Current text (G-DATA-93, 7521):**

```
(g) a `ProvisionalGrant` with recorded scope, evidence, expiry and reviewers operates before expiry and deterministically refuses `FCHEM-DATA-RIGHTS-PURPOSE` once expired or superseded |
```

**Replacement:**

```
(g) a `ProvisionalGrant` with recorded scope, evidence, expiry and reviewers operates before expiry and deterministically refuses `FCHEM-DATA-RIGHTS-PURPOSE` once expired or superseded; (h) fetch-at-test or T-FACTS extraction from a ThermoML release whose basis is `Unknown` refuses `FCHEM-DATA-RIGHTS-PURPOSE` naming `Obtain` (R7 review) |
```

In the same row's planted-defect cell, append:

```
; fetch-at-test of an `Unknown`-basis release under OPEN-DATA-01's former default
```

### R7-cc_7-09 (Low, R3X re-trace AR10): INV-SUB-12 gives intervals exact-value semantics

**Rationale.** The re-trace (section 6.1) found this, and I verified each line. The texts disagree:
- INV-SUB-12 (10489–10490): "`Exact` adds `ExactValue` numerical semantics".
- §45.1 `Exact` row (10469): class `Exact` includes "outward-rounded intervals ..., certified enclosures of nonzero
  width, not exact values".
- §45.5 rule 3 (10566): "Interval arithmetic remains a certified enclosure, not exact-value arithmetic".
- §48.12 item 2 separates `Exact` and `Enclosure` too.

The text has been unchanged since R5. `ExactValue` occurs only at 10490 and 10555, and none of BD-604's planted defects
(13594) is an interval declared `ExactValue`. This is preserve-list item 6.

**Current text (10489–10490):**

```
only those four are ordered, strongest first. `Exact` adds `ExactValue` numerical
semantics, and `Statistical` adds a declared stochastic estimand; neither is a replay strength.
```

**Replacement:**

```
only those four are ordered, strongest first. `Exact` adds `ExactValue` numerical
semantics for integers, rationals and hashes and `CertifiedEnclosure` for outward-rounded intervals (§45.1 `Exact` row,
§45.5 rule 3; R7 review), and `Statistical` adds a declared stochastic estimand; neither is a replay strength.
```

**Current text (BD-604, 13594):**

```
and a crate-level single class is rejected by the CG5-01 map;
```

**Replacement:**

```
and a crate-level single class is rejected by the CG5-01 map, as is an outward-rounded fs-ivl interval operation declaring `ExactValue` (PD-483; R7 review);
```

**App. K:**

```
| PD-483 | an outward-rounded interval operation declaring `ExactValue` numerical semantics because its replay class is `Exact` | §45.5 (INV-SUB-12; BD-604) |
```

### R7-cc_7-10 (Low, review): "coverage" collides with interval coverage

**Rationale.** INV-WEDGE-03 (8153) defines **coverage** as "the share of scheduled stages that evaluate". §10.3 reuses
the word inside the `CalibrationAssessment` paragraph, where every other "coverage" means interval coverage (2154–2167):
"returns a positive state to `Unassessed`, lowering coverage while integrity passes". §29.7 item 2 (6354) applies it to
claims, grants and decisions rather than stages.

A BD-159 reader could take "lowering coverage" to mean lowering the coverage statistic. The concept itself is coherent;
only its name and denominator need to be stated.

**Current text (INV-WEDGE-03, 8153):**

```
and **coverage**, the share of scheduled stages that evaluate, which falls and is reported.
```

**Replacement:**

```
and **coverage** (evaluation coverage, never a statistical interval coverage), the share of the receipt's scheduled evaluations that evaluate (journey stages here; in §10.3 and §29.7, the assessments, claims, grants and decisions in the event's dependency closure), which falls and is reported (R7 review).
```

**Current text (§10.3, 2167):**

```
or holdout record returns a positive state to `Unassessed`, lowering coverage while integrity passes (INV-WEDGE-03;
```

**Replacement:**

```
or holdout record returns a positive state to `Unassessed`, lowering evaluation coverage (INV-WEDGE-03's term, not
interval coverage) while integrity passes (INV-WEDGE-03;
```

### R7-cc_7-11 (Low, review): the glossary lacks R6X's vocabulary

**Rationale.** App. A's header (14084–14085) says "the R2, R3, R3X, R4 and R6X additions are unmarked". A sweep of
14081–14237 nevertheless finds 0 rows for each of:
- `CalibrationAssessment`, `ScoringTarget`, `IdentifiedResult`, `ConfusionGraph`, `StructuralEquivalenceClass`;
- `ExperimentActionKind`, `SelectionEpisodeId`, the three feasibility states, `CrossingForecast`, `EquivalencePurpose`;
- `ProvisionalGrant`, `TargetAudit`, `MaterialFlowEffect`, `ObservationFiltration`, `MissingnessContract`;
- `DeviationStrategy`, `ExpressionClassCertificate`, `InstrumentCalibrationState`;
- "decision invariance" and "coverage" (section 5, sweep 15).

The header's `tools/gen_glossary.py` is not in the repository (`git ls-files | grep -i glossary` is empty) **[U]**, so
the rows must be added by hand. Insert them alphabetically:

```
| **CalibrationAssessment** | A scoped view of whether a forecast family's registered diagnostics meet their tolerances: `Unassessed`, `CompatibleWithRegisteredTolerances`, `Contradicted`, `InsufficientlyInformative`, each a label on §54.0 rule 7's fields, never a third status lattice (§10.3). |
| **CompatibleHypothesisSet / ConfusionGraph** | Hypotheses that are indistinguishable at the stated precision or sample size; pairwise edges are not transitive (§27.4). |
| **CrossingForecast** | A crossing-by-time forecast that names its path functional, path law, cadence, between-checkpoint rule and absorbing flag; marginals alone give only the bound §9.7 assigns (§9.7). |
| **Decision invariance** | Every member of a soundly enclosed compatible set yields the same requirement-satisfying decision; a sampled set can only refute it (§26.6). |
| **DeviationStrategy** | How a sealed contrast treats protocol deviations: as assigned, on independently measured realized state, or per-protocol with declared assumptions (§25.7). |
| **EquivalencePurpose** | The purpose for which an equivalence class is valid (graph identity, retrieval, substitution, property transfer); evidence never transports across a retrieval-only class (§30.8). |
| **ExperimentActionKind** | The canonical set of experiment actions, including diagnostic infeasible formulations, calibration standards and no experiment, with a firewall between information and product acceptance (§27.4). |
| **ExpressionClassCertificate** | A proof of a composition map's expression class and positive denominator, selecting a sound enclosure method (§31.8). |
| **FeasibilityWitnessed / InfeasibilityCertified / FeasibilityUnknown** | A task's feasibility status: a real or certified witness, a sound infeasibility bound under stated premises, or neither (§38.5). |
| **IdentifiedResult** | What data actually fix when point parameters are not identified: a functional, a set or a compatible-explanation distribution, with support and extrapolation status (§26.6). |
| **InstrumentCalibrationState** | An instrument's active calibration receipt, drift, baseline, geometry and validity, used by joint material and calibration VOI (§8.4). |
| **Integrity / coverage (journey receipts)** | After a registered invalidation event: integrity passes when every affected evaluation withdraws as derived; evaluation coverage is the share still evaluating (INV-WEDGE-03). |
| **MaterialFlowEffect** | What a protocol does to its specimen's material: unchanged, perturbed, consumed, or split into typed descendants with mass closure (§24.3). |
| **MissingnessContract** | How a score handles unresolved outcomes: IPCW (capped or not), restricted population, partial-identification bounds or conditional ascertainment (§10.1). |
| **ObservationFiltration** | The information order a monitor may use; resolution-order processing only under a filtration-valid guarantee (§10.3). |
| **ProvisionalGrant** | An expiring, two-reviewer rights grant with recorded scope and evidence, valid only before expiry (§33.7). |
| **ScoringTarget** | What a score compares: latent property or next observation, the observation law, and how the scored distribution is formed (§10.1). |
| **SelectionEpisodeId / StructuralEquivalenceClass / TargetAudit** | An optimizer selection event that bounds independent replication (§6.4); hypotheses with identical predicted observation laws (§27.4); a check that a target is not circular with its predictors (§34.7). |
```

### R7-cc_7-12 (Low, audit, X02): no action variant for method comparisons

**Rationale.** X02 lists "method comparisons" (external review, line 1528). `ExperimentActionKind` (5811–5821) has no
variant for it, and `StructuralOrOrthogonalMeasurement` informs a candidate latent, not a method bias. A comparison of
one property by two method keys on shared specimens (DSC versus DMA Tg; §8.4, §30) informs the measurement model. It is
a different action for VOI.

**Current text (5818):**

```
    StructuralOrOrthogonalMeasurement,        // additional structural, imaging or orthogonal marker assay
```

**Replacement:**

```
    StructuralOrOrthogonalMeasurement,        // additional structural, imaging or orthogonal marker assay
    MethodComparison,                         // one property by two method keys on shared specimens: informs the
                                              //   measurement model's method bias (§8.4, §30), never a latent (R7 review)
```

## 5. Residue-sweep appendix

The file is `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md`, and each pattern was run with `grep -n -E` (or `-c`) unless
noted. Sweeps 1–6 and 9–10 come from earlier in this session, and their per-hit dispositions are summarized.

| # | Item | Pattern | Hits | Disposition |
|---|---|---|---|---|
| 1 | ED-05/06/22 | `as assigned\|randomization_unit\|inference_unit\|never raises reported power` | 2 | 4839 unrelated; 5230 is the new negated phrase. Clean |
| 2 | ED-01 | `linear-fractional\|vertices of` | 3 | All new scoped text in §31.8. Clean |
| 3 | ED-13/14 | `one EquivalenceClassId\|unchanged FormulationId\|salt strip\|tautomer polic` | 2 | Both new text. Clean |
| 4 | ED-08 | `PROT ids · kernel\|\| PROT \| Kernel \|` | 3 headers (4815, 8628, 9012) | 4815 and 9012 head rows that still assign kernels to measured-only cards (4817, 4830, 4831, 9016, 9022, 9023) → R7-cc_7-07; 8628's table has no measured-only rows. Clean |
| 5 | ED-08 | `kernel: Kernel\|pub kernel` | 0 | No mandatory kernel field survives. Clean |
| 6 | ED-08 | out-of-band codes `FCHEM-PROT-OUT-OF-BAND\|FS-MAT-VISCO-OUT-OF-BAND` | consistent | Upstream code surfaced as the local one. Clean |
| 7 | ED-15 | `non-?commercial (research\|compute\|use)\|compute and validate (only\|for)\|pending (the \|a )?(ruling\|OPEN-DATA-90)` | 7 (7393, 7507, 7521, 11962, 13579, 15213, 16597) | All new or consistent. Clean |
| 8 | ED-15 | `fetch.at.test` (case-insensitive) | 2 (7448, 12410) | Residue → R7-cc_7-08 |
| 9 | ED-16 | `only route\|without a (new )?lab\|no lab\|lab is the only\|requires a lab\|unreachable without` | 27 | §34.6 rows are new text; the "no lab" rows (7545, 7562, 7597, 8259, 9200, 9203, 10347, 12225, 12778, 12893, 13166, 15839) are data-availability branches (D-003, KILL-DATA-04), not the ER-V criterion; the others are unrelated ("only route" for slot conversions and so on). Clean |
| 10 | ED-23 | `destructive\|consumes (its\|the) specimen\|ends (the \|its )?lineage\|fresh.(state )?eligib` (-i) | 14 | All consistent with `MaterialFlowEffect`. The deleted R6 M1 lineage rule (`PLAN_R6.md:4421`) has no M1 successor → R7-cc_7-03 |
| 11 | ED-17/18/19 | `equivalence class(es)?\|indistinguishab\|one class\|same class`, minus `EquivalenceClassId` | 15 | All consistent (structural vs finite-precision split kept; 9524 and 9926 are unrelated development equivalence classes). Clean |
| 12 | X05 | `enum IdentifiedResult\|struct IdentifiedResult\|IdentifiedResult *\{\|IdentifiedSet *\{\|pub identified` | 1 (5748, a field) | No definition → R7-cc_7-02 |
| 13 | X05 | `IdentifiedResult\|IdentifiedSet` (line list) | 38 lines | Consumers in BD-128 (M1), BD-400 and BD-506 (M2) and §26.6/§27.4/§29.7 → R7-cc_7-02 |
| 14 | ED-12 | `Fréchet\|Frechet` | 7 (1953, 1967, 1975, 2003, 2004, 12032, 13821) | All carry the unscoped bound → R7-cc_7-01 |
| 15 | Glossary | per-term `grep -c -i` over 14081–14237 | 0 for 21 R6X terms (`integrity` 1, `ExecutionBinding` 1, `CriterionNotMet` 1, `BlindedArchive` 1, `Proposition` 2, `replay capsule` 1) | → R7-cc_7-11 |
| 16 | ED-06 | `deviation_strategy\|DeviationStrategy\|AsAssignedPolicy\|RealizedMaterialPrediction` | 13 | One plan-level field against per-estimand text → R7-cc_7-06 |
| 17 | ED-11 | `CompatibleWithRegisteredTolerances` | 3 lines (2158, 2164, 2434), plus BD-159 | No arm earns it → R7-cc_7-05 |
| 18 | ED-11 | `Calibrated\{\|Calibrated \{` | 3 (1060, 2150, 13840) | 1060 is `ClaimOrigin::Calibrated`, a different concept; 2150 and 13840 are the replacement text. Clean |
| 19 | ED-02/03 | `IPCW`; `reveal.order\|resolution.order` | 14; 9 | All new or consistent. Clean |
| 20 | ED-10 | `ScoringTarget\|scoring_target` | 15 | All consistent with §10.1. Clean |
| 21 | ED-20 | `SelectionEpisodeId` | 8 | §6.4, §10.4, BD-451, BD-457. Clean |
| 22 | ED-24 | `InstrumentCalibrationState` | 9 | Consistent. Clean |
| 23 | X06/X08 | `explain --(stale\|options\|recover)`; `redistributable\|recovery archive` | 10; 15 | Consistent; E20 recovery archives kept distinct from capsules. Clean |
| 24 | AR10 | `ExactValue` | 2 (10490, 10555) | 10490 conflicts with 10469/10566 → R7-cc_7-09 |
| 25 | §56 cites | `cites.py`: every `§n` in §56 bead rows against headings | 2 unresolved (§36.2, §36.4) | Both are inline bold subsection labels (7895, 7918). Clean |
| 26 | §56 IDs | `cites.py`: gate/PD/BET/KILL/INV/GF/OPEN IDs cited in §56 that occur once in the plan | 0 | Clean |
| 27 | ID block | `-61[0-9]\b`; `PD-48[0-4]` | `BD-610` only (in use); 0 | New IDs taken from PD-480–484; no -61x gate ID needed |

## 6. Checked and sound

**Decidability statements recomputed (python3, `v1.py` unless noted; all match the plan):**

| Item | Quantity | Result |
|---|---|---|
| ED-03 | P(K ≥ 9) | 0.9991446 |
| ED-03 | Type I at k ≥ 28; power at 0.40 | 0.034152; 0.995400 |
| ED-03 | λ min; W₉ | 0.493688; 20.661 |
| ED-11 | N(0, 9) 80% coverage; widths | 0.999879; 7.689 vs 2.563 |
| ED-11 | Wrong-tail 95% coverage | 0.8064 |
| ED-11 | CP lower bound for 2/2 | 0.15811 |
| ED-10 | Direct log scores | 2.57023 vs 5.91894 |
| ED-10 | Pushforward log scores | 2.57023 vs 2.65432 |
| ED-20 | E[max] at M = 20 and M = 10,000 | 1.8675; 3.8516 |
| ED-20 | n_eff at ICC 0.5 / 0.9 / 1.0 | 1.905 / 1.105 / 1.0 |
| ED-12 | Two-checkpoint worlds; Fréchet | 0.10 / 0.19 / 0.20; [0.10, 0.20] (correct for the non-absorbing discrete case) |
| ED-04 | EVSI; net VOI | 40; 39 |
| ED-24 | Net VOI: repeat / reference standard / slow scan | −5.0 / +45.99997 / +43.9968 |
| ED-22 | Power, unpaired vs paired | 0.32304 vs 0.91836 |
| X06 | Savings vs per-decision and full rerun | 80% / 86.7% |
| ED-14 | Acetate molar-mass increase | +36.6% |
| X05 (`x05.py`) | B's distances from A | 3.29e-7 / 5.00e-4 |
| X05 (`x05.py`) | E(10 s), E(20,000 s) | 1.50009 / 1.49959; 1.50000 / 1.06767 |

**Checked by hand:**
- ED-02's capped-IPCW numbers.
- ED-05's strata:
  - SE values 2.0109 (df 2), 2.0011 at m = 60, naive 0.4882 (df 70), F 0.2095 and T × F 0.4190.
  - df = 18 holds only without a chamber × F term. The plan states that, and the K-STAT log's df = 16 was corrected by
    the consolidator.
- ED-17's OLS θ̂ = 8/2.2 = 3.6364.
- ED-18's LLR = 3/(1 + ρ) and KL = 9/(1 + ρ).
- X05's Prony values.
- ED-01's interval branch-and-bound values 1/2, 3/8, 9/32 and 129/512.
- ED-07's ν_e = 1002.27 and slope/SD pairs.
- ED-23's mass closure (9.420 + 0.550 + 0.030 = 10.000 g).

**Vocabulary coherence (my lens).**
- **§54.0 rule 7, `CriterionNotMet` and `CalibrationAssessment`.** §10.3's mapping (2161–2165) sends each assessment state
  to exactly one test disposition and leaves the scientific conclusion `Inconclusive` by default. This is consistent
  with rule 7 and with PD-458 (no `CriterionNotMet` → `Disproven` map).
- **Feasibility states (§38.5, 8583–8595).**
  - The three states are exclusive.
  - `FCHEM-GYM-TASK-UNSATISFIABLE` is reserved for `InfeasibilityCertified`, which reuses ED-01's
    `ExpressionClassCertificate` (brief rule 7).
  - ED-04's "infeasible candidate" is a per-candidate verdict, not a task state. The words differ in scope but do not
    conflict.
- **§48.12's four dimensions.** These are consistent with §45.5 except at INV-SUB-12 (-09).
- **Experiment action set.** One owner (§27.4), cited by ED-23, ED-24, X06 and A01/A05 (brief rule 6).
- **`ScoringTarget`.** One owner (§10.1), consumed by §10.3's assessment (2154).
- **Integrity and coverage.** One owner (INV-WEDGE-03), reused in §10.3, §29.7 and E20 (6396). Only the name needs
  qualifying (-10).

**First-implementer reading.**
- §0.4's seventeen sentences stay true after R6X. Sentence 3's "independent acquisition commitment" matches ED-16's
  acquisition modes, and sentence 4's "irreducible-ambiguity result" matches `NoKnownIdentifyingAction` (1473–1476).
- §1.6's M3–M4 row carries ED-16.
- Every `§n` that a §56.3–§56.5 bead row cites resolves (sweep 25).
- No §56 row cites an ID found nowhere else (sweep 26).
- `plan_beads_parse.load` reads every bead row without error, and BD-128 is an ancestor of BD-400, BD-506, BD-162,
  BD-147, BD-159, BD-501 and BD-456.
- I did not run `check_beads_dag.py` or `check_plan_ids.py`; that is cc_8's lens **[U]**.

**Other checks:**
- ED-08's `ProtocolId` hashes procedure fields only (4698).
- ED-09's four fixture classes appear in both G-DATA-12 and BD-128.
- ED-16's DUR4 row keeps §9.6's frozen design (7625).
- X08's capsule rights rule (6372–6376) and §37.6's contribution checks cite §47.6 and §33.7 consistently.
- All K-STAT and K-DATA IDs (PD-430–449, BET/G/KILL-GYM-510/511/530–533, G-DUR-510, INV-DUR-510) have register and
  App. K rows.
- Every R6X refusal code cited by these items is in §29.6.

### 6.1 R3X re-trace: R6's five PARTIAL entries

A read-only subagent ran this re-trace under my brief. I spot-checked its AR10 claim myself at 10469, 10489–10490, 10555
and 10566, and its fix sites for S01 (13103) and EP-18 (6290). The R6→R6X diff it used is at
`/Volumes/SANDISK_SSD/tmp/claude-501/-Users-jemanuel-projects-franken-chemistry/57e5a928-1cce-40a8-9161-cb12531a2b4a/scratchpad/r6x.diff`.

| Entry | R6 defect (R6_cc_6) | Normative rule now | Executable test | Residue greps (hits → disposition) | New verdict |
|---|---|---|---|---|---|
| S01 | -07: scorecard label read as a slot admission | §20A.6 (4297–4313): the comparison is a `UtilityComparison`, "never a grant"; grants only through §12.5 per-slot admission; ADR-040, BET-40 | G-RUNG-40 (4427, 12053) with PD-220/221; G-RUNG-140 (4432, 12054); GF-40/41; BD-306/307 | `Slot admissions` 1 (13103, now with §12.5 item 2b) → fixed; `SeedPrior until` 6, all "until … own §12.5 admission" → clean; G-RUNG-40 near earn/admit 2 (3005, 12493, OPEN-RUNG-10's conjunctive default kept deliberately) → not residue | **REFLECTED** |
| S11 | -04, -05: single master curve as the only route; passivity label | §20.4 (4037–4080): refusals mark where a single curve ends; stage 1 interpolates inside the hull, stage 2 never crosses an unbracketed Tg band; §20.3 names the M3 route | G-RUNG-60 (4084; causality CG0-10, passivity CG0-80); GF-61; KILL-RUNG-62 | `comes only from` 1 relevant (4014, M3 route added) → fixed; `Measured master curve across Tg` 1 (8654, now with the M3 provider) → fixed; `passivity (CG0-10)` 0 | **REFLECTED** (§29.6's `-THROUGH-TG` repair cell, 6256, does not name the M3 provider but claims no exclusivity; not residue) |
| EP-18 | -02: SERVICE-LIFE vs NOT-QUALIFIED routing | §9.7 (1977–1991): SERVICE-LIFE for a bare time or non-conforming prognosis "whatever the request"; NOT-QUALIFIED for a conforming prognosis used as authority; INV-DUR-02, INV-DUR-80 | G-DUR-80 (a)–(e) (2009, 12029); BD-504; KILL-WEDGE-05 | `offered as a qualified claim` 4 (6290, 8666, 9100, 16687) → all NOT-QUALIFIED; `bare lifetime` 2 → SERVICE-LIFE; 10 SERVICE-LIFE lines with "qualif" → consistent | **REFLECTED** (R6X added only `-PATH-LAW-UNDECLARED` and `CrossingForecast`; routing untouched) |
| AR10 | -06: replay-scope ordering, C1 pairing, weakest-owner wording, §21.4 | §45.5 rules 1–5 (10564–10570); §45.1 (10498–10500); INV-SUB-12 (10486–10497); ADR-107 | G-GYM-101 positive arm and `none`-arm refusal (10606–10610, 12041); BD-609; BD-604; G-VV-103 | `C1 pairing` 0; `weakest-owner` 10, all replay-scope only → fixed; §21.4 fixed; `ExactValue` 2 → 10490 conflicts with 10469/10566 | **PARTIAL**: R6's four items are closed; one pre-existing sentence remains → R7-cc_7-09 (Low) |
| A09 | -03: false-transfer rate undefined; pooling scope | §28A.1 A09 (6077): pooling of shells and substrates; polyol families only once OPEN-OWN-10 rules them admissible (§39.3, 8904–8905) | G-GYM-44 (12061): rate over scored sealed held-out families, zero families → `Indeterminate`; PD-395 refused `FCHEM-CLM-PROXY-TRANSFER`; two honest controls | `false-transfer` 5, defined at 12061 → fixed; `polyol famil` 4 → clean; `PROXY-TRANSFER` 11 → consistent | **REFLECTED** |

**Unverifiable [U]:**
- The multi-mode linear-program minimum of the X05 enclosure. Single added modes give 1.14890 at 4,000 s and 1.49900 at
  10 s.
- The glossary generator named in App. A's header.
- The bead-DAG and ID-checker runs, which are cc_8's lens.
- The re-trace did not re-run the fix log's numeric examples for C141, G-GYM-101 and PD-395.

PASS R7 DONE planning/reviews/R7_cc_7.md
