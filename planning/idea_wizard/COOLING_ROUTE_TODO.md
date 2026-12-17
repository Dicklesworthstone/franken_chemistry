# Cooling route research checklist

This is the working index for [the research proposal](COOLING_ROUTE_PHYSICS.md). The live checklists,
dependencies and evidence belong to `fc-bd-001-h3sqd` and its children. The suffixes below refer to that epic.
Physical acquisition belongs to `fc-bd-001-jpuut`. No experiment can be marked complete from a software replay.

## Work on the graph

- [x] Read the research proposal, compare all 15 selected ideas with their existing descriptions, and retain
  the other 15 as explicit limitations and adversarial checks.
- [x] Check the previous study, its exposure status, both forecast locks and specimen ownership.
- [x] Inspect the initial queue, critical dependencies, duplicate suggestions and priorities in br and bv.
- [x] Separate inventory, uncertainty, phase evidence, heat accounting and instrument readiness.
- [x] Make the three control arms, worst-bath choice, early transient and absolute heat independently testable.
- [x] Specify masks, custody stages, pilot separation, power, baselines, grouped scoring and evidence release.
- [x] Bound the microscopic, stability and transport problems and record what missing information stops each.
- [x] Attach signed conventions, units, deliverables, failure cases, unit tests and end-to-end evidence to each task.
- [x] Add an early decision that can run without a molecular simulation, external reveal or procurement.
- [x] Trace every accepted idea to its verification path and every rejected shortcut to a safeguard.
- [x] Review the resulting graph for cycles, false blockers, missing inputs and redundant edges.
- [x] Obtain an independent critique, address findings and repeat the review until further changes are marginal.
- [x] Reconcile checklists and dependency endpoints against the exported JSONL and the live queue.
- [x] Exercise the first independent calculation and record its limits alongside the remaining work.
- [x] Check the exact convexity threshold for the phase counterexample and the size of the hidden heat effect.

## Research sequence

1. Check the initial beds and the single-liquid requirement independently. A persistent competing phase
   rejects that target even if there is plenty of heat.
2. Compare three starting states at matched final conditions. Lock the predicted split before its reveal.
3. Score the first minute against every simpler device. Reserve the fine pitch and an independent reference heat.
4. Design new measurements only for unresolved choices. Keep the archived calculations in the exposed evidence class.

## Selection and verification on 17 December 2026

The 40 tasks have 130 checks. Three additional checks apply to the epic. The three completed tasks
account for 10 checked items. The next three independent starts are .8 for custody, .23 for the
binary phases and .4 for the mixed-crystal challenge. There are ten ready tasks in all.
All 41 live records matched the export on title, type, status, priority, description, design, notes,
acceptance criteria, close reason, labels, comment text and dependency targets. The checklist below
matched all 133 acceptance lines.

| Review | Evidence or change |
|---|---|
| 1. Coverage | Matched the 15 selected proposals to .1–.15 and retained the original four verification tasks and .20. |
| 2. Ownership | Split independent inputs, uncertainty, measurements, comparison and experiment selection into .21–.40. |
| 3. Physics | Fixed signs, mass bases, formula units, support at partial doses and the common potential for path integrals. |
| 4. Decision order | Added .34, .35 and .40. The early decision has no dependency on an expensive simulator or external release. |
| 5. Adversarial testing | Added interior error extrema, hidden phases, denominator and leakage tests with typed refusal paths. |
| 6. Independent review | Addressed seven findings including the exposed-pitch trap, an invalid interpolation anchor and an edge optimum mistaken for an interior one. |
| 7. Graph reduction | Reduced 77 direct prerequisites to 63. All 251 ordered prerequisite pairs remained reachable. Forty parent links and two nonblocking references are separate. |
| 8. Readback | All 39 other tasks feed .20. No remaining redundant blocking links or cycles in this graph. No active cycles across the repository. |

The initial and final `bv` analyses covered plan, triage, next, insights, priority and suggestions.
Standalone extracts were used for the expensive comparisons. The live next recommendation agreed with
the final scoped triage. Shared vocabulary suggested links between independent assays and between test
suites. Those tasks can run independently. Related work is linked when it supplies evidence, including
the existing specimen study and the earlier shared-reading study.

### Reproduce the software checks

From the checkout run the following commands. The study replays additionally need the restricted
[local inputs](../../docs/delivery/BD-554/CLEARING.md#replay).

```sh
br list --label thermal-route-research --status open --limit 0 --json
br ready --limit 0 --json
br dep cycles --json
bv --robot-triage --label thermal-route-research
python3 -IB -Werror docs/delivery/BD-554/test_route_inventory.py
python3 -IB -Werror docs/delivery/BD-554/test_route_twins.py
python3 -IB -Werror docs/delivery/BD-554/test_route_uncertainty.py
```

- .21 passed 6 tests including all 12,947 milligram allocations on the two-bed edge.
- .5 passed 7 tests including the sharp positive-curvature boundary and an explicit lower-energy split
  above it. The [derivation](COOLING_ROUTE_PHYSICS.md) states the ideal-liquid assumptions.
- .22 passed 6 tests including the shared drift, all 64 heat and 32 vapor corners in the fixtures,
  201 drift values and rejection of censored observations. A separate numerical check placed 2,048
  sampled values inside the computed bounds across 64 synthetic panels. See the
  [input contract and worked example](../../docs/delivery/BD-554/ROUTE_UNCERTAINTY.md).
- The research suite passed 950 tests in 52 files. Both exposed clearing replays matched.
  Independent confirmation of device performance still requires new specimens.

## Where each rejected proposal is tested

These numbers refer to rows 16–30 of the proposal, which remain exclusions. Issue suffixes start with a dot.

| Row | Failure to prevent | Responsible checks |
|---|---|---|
| 16 | A single unequilibrated trajectory masquerading as evidence | .12, .18 |
| 17 | Selecting a ternary fit whose distinguishing terms vanish on the binary faces | .5, .38 |
| 18 | Transfer scores inflated by related publications or preparations | .8, .31, .32, .19 |
| 19 | Paying for an unrestricted lattice search before testing known competing forms | .4, .30, .39 |
| 20 | Treating melt order as useful heat or rate | .24, .28, .35 |
| 21 | Retuning enthalpy on the two selected, exposed feeds | .6, .8, .16 |
| 22 | Inferring a temperature derivative from one isothermal surface | .2, .5, .17 |
| 23 | Reading raw detector area as fugacity | .29, .2 |
| 24 | Calling a visibly clear, metastable batch an equilibrium liquid | .10, .24 |
| 25 | Brute-forcing redundant splits within a coexistence region | .1, .25 |
| 26 | Equating a positive local Hessian with global stability | .9, .17 |
| 27 | Assigning all nonadditive effects to a universal hydrogen bond | .15, .18 |
| 28 | Substituting tracer motion for a full transport matrix | .14, .36 |
| 29 | Treating one dilution line as two composition derivatives | .5, .7, .38 |
| 30 | Smoothing rounded densities until pressure curvature appears precise | .22, .37 |

## Evidence required outside the calculator work

- [ ] `fc-bd-001-jpuut` needs an independent custodian, source and lot exclusion records, eligible fresh
  preparations and separate pilot and confirmatory assignments.
- [ ] Identify solids and assay liquid in both extreme beds. Compare pooled histories at 281.15 K with
  diffraction, sham and seed controls. Record water, material recovery, detection limits and failures.
- [ ] For eligible endpoints, measure heat of the three vertices at matched work and hardware. Seal the split
  prediction before recording its score. Obtain one independent reference heat for absolute closure.
- [ ] Establish the application load and whole-device mass basis before scoring utility. Preserve failed devices
  and the best eligible simpler comparator at each bath.
- [ ] Freeze participating pitch predictions before opening their test units. Reserve disjoint units for a later
  model if the original comparison is already exposed.
- [ ] Reconcile signed release receipts, private raw traces, rights and public aggregate counts. Distinguish a
  failed hypothesis, an inconclusive measurement, a declined experiment and an unavailable signature.

## Task and acceptance index

Snapshot of the tracker on 17 December 2026. Use `br show fc-bd-001-h3sqd.23 --json` with the relevant
suffix for the current evidence, scope and checklist. Each prerequisite list contains immediate blocking
dependencies. The epic groups the work. It is excluded from the count of executable tasks.

### Controlled inputs and measurement limits

**.21 · Compile exact carrier allocations from the two frozen recipe reports**

P1 · No prerequisites · closed

- [x] Bind the archived pair and ingredient IDs, preserve source status and distinguish issued from hypothetical
  routes.
- [x] Check 794/6473 and 5679/6473, all vertices, an interior point and exact 100 g closure.
- [x] Run unit and CLI success and tamper paths, cite counts, lock and output hashes.

**.22 · Track shared calibration, individual error and censoring across physical contrasts**

P1 · No prerequisites · closed

- [x] Document event, calibration and unit schema with a complete worked example.
- [x] Enclose every feasible corner and keep ambiguous signs where individual errors suffice to reverse them.
- [x] Show deterministic replay and rejection of censored log ratios and nonphysical denominators.
- [x] Enclose the interior maximum of the shared-source four-reading log fixture. Never certify separation using
  only corner values.

**.37 · Stress the shared-error ledger against the archived zero-curvature witnesses**

P2 · Requires .22 · open

- [ ] Verify input definitions and all 2,976 designs or explicitly report inaccessible replay inputs.
- [ ] Reproduce the feasible null and an infeasible joint synthetic case with signs and units.
- [ ] Prove the new route ledger does not create information by duplicating an event or smoothing it.

**.23 · Bound the excess crystal domain before interpolating the carrier split**

P1 · Requires .21, .22 · open

- [ ] Return provenance, bracket endpoints and saturation assumptions for each of six bed and bath pairs.
- [ ] Separate positive excess, boundary-only and unsupported regions and list the missing assay.
- [ ] Check both sensitivity settings and independent species closure with refusal fixtures.
- [ ] Bind charge, source digest, phase IDs and validity polygon together. Test a truncated tie line and an
  unsupported extreme vertex.

**.26 · Integrate signed heat traces and match device blanks without double subtraction**

P1 · Requires .21, .22 · open

- [ ] Close the signed energy budget on analytic traces with stated tolerances and no double correction.
- [ ] Report both normalizations at 60 s and at supported terminal time.
- [ ] Exercise lag, gaps, censoring and hardware confounding through the CLI.

**.29 · Determine whether four headspace readings can resolve the heat contrast**

P1 · Requires .22 · open

- [ ] Reproduce the 1 J/g ratio threshold near 1.02164 and individual limit near 0.535% before other losses.
- [ ] Reject raw peak area, loss of phase support, censoring and incompatible standards.
- [ ] Show the fallback to matched heat measurements when bounded corrections consume the margin.
- [ ] Check a shared calibration with opposing slopes and an interior log-ratio extremum using the .22
  dependency-aware bound.

### Competing phases and the common final state

**.4 · Challenge the nearby 3:2 cocrystal by changing stoichiometry**

P1 · No prerequisites · open

- [ ] Recover the nominal 0.60 arm near 53.0589, 34.0036 and 12.9376 g without treating displayed rounding as
  actual masses.
- [ ] Catch formula-unit and chirality mistakes and a mixed solid missed by the pure checks.
- [ ] Document phase rejection, detection limits, sham control and action on inconclusive net growth.

**.30 · Enumerate solid competitors and standardize formula-unit evidence**

P1 · Requires .4 · open

- [ ] Give all pure and mixed competitors a reference, domain, evidence class and explicit missing fields.
- [ ] Check formula normalization and sign against an independently balanced toy decomposition.
- [ ] Retain a potentially decisive unknown phase as an unresolved result.

**.10 · Use two temperature histories to distinguish kinetics from equilibrium**

P1 · Requires .4 · open

- [ ] Run converged, discordant, metastable and seed-only timelines through the masked assay workflow.
- [ ] Differentiate persistent second phase, no detection within limit and insufficient holding time.
- [ ] Deliver a time-stamped schedule with sham, seed and unseeded blocks and no duplicate acquisition.

**.24 · Decide whether each arm reaches the same pooled state within measurement limits**

P1 · Requires .10, .23 · open

- [ ] Output separate common-state and single-liquid decisions for each bath.
- [ ] Show that common multiphase arms may allow the contrast while failing the product.
- [ ] Reject unbounded detection limits, censored histories and failed equivalence as support.

**.5 · Construct indistinguishable free energies with different heat or phase predictions**

P1 · Requires .21 · closed

- [x] Show +141.40 to about −13.01 J/mol for pure thymol without a demixing instability.
- [x] Show a λ=10 kJ/mol companion shifts heat by about 1.5202 J/g at identical isothermal surface and composition
  derivatives.
- [x] Test equal-ratio invisibility, trace insertion and a separating observation with a stated domain for all
  three witnesses.

**.7 · Map chemical potentials along two intersecting composition paths**

P2 · Requires .5 · open

- [ ] Recover a known surface on connected tracks in both loop orientations with consistent units.
- [ ] Show an inconsistent field and missing anchor fail distinctly and identify a useful transverse measurement.
- [ ] Hold out one off-ratio prediction, returning an unscored lock if independent data are unavailable.
- [ ] Use an exact nonseparable F=r z loop to catch an extra factor of (1−z) on the r leg. The correct differential
  is z dr + r dz.

**.9 · Bound global stability against crystals and distant liquid splits**

P2 · Requires .5, .30 · open

- [ ] Match the finite hull oracle on remote split, mixed-crystal and exact-tie cases.
- [ ] Return gap, phase domain, missing competitors and numerical budget for incomplete searches.
- [ ] Verify each lower-energy witness conserves all three species and explicitly label conditional stability.

### Equilibrium heat and robust allocation

**.1 · Eliminate the unknown final enthalpy with three carrier allocations**

P1 · Requires .23 · open

- [ ] Reproduce 794/6473 and 5679/6473 on the issued edge and a nonzero third weight off it.
- [ ] Verify all three bath extrema and monotonicity only inside the certified coexistence domain.
- [ ] Return bounded q∞ or request a phase or work observation on every negative fixture. Reserve t=60 s for .28.
- [ ] Reject a dissolved full-arm anchor despite excess solid at a partial dose. Check a valid restricted
  interpolation separately.

**.25 · Maximize the guaranteed terminal heat across baths with one allocation**

P2 · Requires .1 · open

- [ ] Certify the lower and upper objective bounds or return an explicit unresolved gap.
- [ ] Compare issued, all three vertices and robust design at every bath under identical scenarios.
- [ ] Test the exact interior optimum, infeasible, tie and rounding cases. Never use the result as a rate forecast.
- [ ] Recover both the two-arm edge solution and the three-arm interior optimum, including the dual bound and
  integer command gap.

**.2 · Predict a heat contrast from two carrier activity ratios**

P1 · Requires .1, .29 · open

- [ ] Compare both ratio directions and pure-C contrasts on supported states, flag missing vapor support.
- [ ] Reproduce the ideal 4.90054 J/g result to 1e−8 J/g against independent quadrature and close the nonideal
  case.
- [ ] Report the reciprocal-temperature average, propagated interval and choice of independent calorimetry for each
  failure.

**.6 · Recover absolute heat with one independent reference cycle**

P1 · Requires .1, .26 · open

- [ ] Reconcile reference, separate and pooled path signs on analytic, reversed and latent-step cases.
- [ ] Show a double-counted transition, changing specimen or unsupported path invalidates closure.
- [ ] Lock the direct-control interval, uncertainty and state IDs before revealing the held temperature.

### Eligibility, prediction locks and independent release

**.8 · Hold out the most discriminating mixtures under separate custody**

P1 · No prerequisites · open

- [ ] Generate separate pre-grid and response-blind locks covering all method, data and threshold commitments.
- [ ] Reject each contaminated group, reused publication, swapped alias and out-of-order release on synthetic
  fixtures.
- [ ] Demonstrate byte-stable forecasts on withheld-label removal and an explicit refusal when real custody is
  unavailable.

**.31 · Freeze baselines and disagreement strata without inspecting responses**

P1 · Requires .8 · open

- [ ] Demonstrate mask invariance for all baselines and freeze minima before grid access.
- [ ] Keep the full panel and model-selected difficult subset distinct even if the subset is empty.
- [ ] Reject family overlap and withheld covariates including response-derived ordering.

**.32 · Score the locked panel once with independent-group denominators**

P1 · Requires .31 · open

- [ ] Show score lineage and denominator reconciliation for each baseline, endpoint and stratum.
- [ ] Make duplicate releases idempotent and changed forecasts invalidate the comparison.
- [ ] Demonstrate the grouped example and typed no-custody path.

**.27 · Freeze the useful load, precision pilot and simultaneous comparison rule**

P1 · Requires .8 · open

- [ ] Lock margin provenance, controls, blocked allocation, stopping policy, power and attrition rules.
- [ ] Distinguish calibration repeats from independent preparations and reserve untouched confirmatory units.
- [ ] Demonstrate uncertainty, missing load and inadequate precision prevent promotion.

**.33 · Prepare the independent acquisition and release packet for the existing specimen study**

P1 · Requires .24, .27 · open

- [ ] Deliver separate empty intake, forecast, outcome and release manifests with role and join rules.
- [ ] Prove the staged synthetic handoff detects leaks and cannot grant real custody.
- [ ] Link the actual acquisition owner and identify the first missing specimen or permission.

### Device geometry, withheld rate test and early decisions

**.3 · Test interleaved dry beds with a separately released carrier**

P1 · Requires .1 · open

- [ ] Issue a mass-, area- and work-balanced arm register including inactive mass, pitch and channel dead volume.
- [ ] Test timing and actuation artifacts, missing controls and unmatched apparatus on synthetic flux.
- [ ] Produce a blinded instrument schedule and retain a pending decision for any unavailable threshold or physical
  run.

**.36 · Hold out the finest pitch and separate wetting, heat flow and activation delay**

P1 · Requires .3, .27 · open

- [ ] Freeze pitch assignments and predictors before withheld trace access.
- [ ] Compare at least diffusion, thermal and actuator baselines against a confounded fixture.
- [ ] Show which independent wall or tracer control separates alternatives and when none can.
- [ ] Exclude response-derived summaries from training. Verify both forecast commitments predate any shared
  physical release or use disjoint units.

**.28 · Compare first-minute uptake with every simpler arm and diagnose late residuals**

P1 · Requires .26, .36 · open

- [ ] Publish each signed contrast, denominator and limiting comparator including censored arms.
- [ ] Demonstrate distinct residual, absolute heat and application outcomes in the planted cases.
- [ ] Check rejection on a missing control, unbounded tail or changed selection after reveal.
- [ ] Bind confirmatory device and pitch IDs to release receipts. After opening, deny reuse as an independent
  prediction by a later solver.

**.34 · Issue an early phase and heat decision before molecular modeling**

P1 · Requires .3, .24, .26, .27 · open

- [ ] Produce separate phase, terminal forecast and decision-to-test outputs, each with explicit evidence class.
- [ ] Show masked and scrambled split heat yield identical forecast bytes.
- [ ] Exercise all stop conditions without a simulation, real measurement, grant or spending.

**.35 · Choose a build candidate or stop after comparing allocation and pitch controls**

P1 · Requires .25, .28, .34 · open

- [ ] Compare all supported candidates on one declared device basis, retaining every failure.
- [ ] Show equilibrium ranking, kinetic ranking and eligibility can disagree independently.
- [ ] Check every early-stop branch without using a molecular model or final audit.

**.40 · Exercise the early route decision end to end with no private data or simulator**

P1 · Requires .35 · open

- [ ] Check the independent ledger of expected decisions and exact refusal codes for all mutations.
- [ ] Show the test runs without private data, simulator, physical claims or admission privileges.
- [ ] Record one reproducible command, case counts, hashes and evidence for each failure path.

### What to measure next

**.38 · Turn the hidden free-energy directions into observable measurement contrasts**

P2 · Requires .5, .22 · open

- [ ] Document all observable units, candidate IDs, common standards and support constraints.
- [ ] Verify the three blind directions and discriminatory controls independently.
- [ ] Pass explicit prediction sets, uncertainty dependence and unresolved pairs to the cost selector.

**.11 · Choose experiments that separate opposite decisions**

P2 · Requires .8, .38 · open

- [ ] Exhaustively verify minimum cost and worst residual loss on small fixtures including jointly informative
  groups.
- [ ] Demonstrate an undetectable interior direction produces a surviving pair even with repeated observations.
- [ ] Report assumptions, evidence limits and results for the empty and unaffordable catalogs.

**.39 · Compile a budgeted next experiment for each unresolved route decision**

P2 · Requires .11, .35 · open

- [ ] Link each proposed observation to one opposite-action pair and predicted resolving precision.
- [ ] Match an exhaustive small-catalog optimum including the no-test option.
- [ ] Return a concrete alternative witness when no permissible experiment can decide.

### Conditional molecular and transport work

**.12 · Compute solvent exchange as a closed molecular free-energy cycle**

P3 · No prerequisites · open

- [ ] Recover the analytic exchange in both directions with standard-state corrections applied once.
- [ ] Reject wrong concentration, poor effective overlap, unbalanced endpoints and unsupported finite-size
  extrapolation.
- [ ] Report interval agreement on the exposed contrast or a resource-bounded refusal with the missing physical
  inputs.

**.13 · Reconstruct local concentration susceptibility with independent contrasts**

P3 · No prerequisites · open

- [ ] Recover the three covariance entries on an ideal mixture with a rotated basis.
- [ ] Refuse collinear contrasts, singular admissible covariances, contamination and canonical zero-mode data.
- [ ] Publish conditioning, low-wavevector error and an independent useful contrast or explain irreducible
  ambiguity.

**.14 · Predict the speed crossover with coupled species and heat transport**

P3 · Requires .36 · open

- [ ] Pass manufactured diffusion, moving-front heat and blocked-channel conservation cases at refined mesh and
  time steps.
- [ ] Reject a negative mobility mode or an unidentified tracer substitution and log every rejected time step.
- [ ] Forecast withheld pitch and 60 s advantage with convergence error and capture indistinguishable mechanisms.
- [ ] Reject a model lock following reveal of its test cohort. Demonstrate two pre-reveal locks and the
  fresh-cohort fallback.

**.15 · Test directional association with a closed donor and acceptor swap**

P3 · Requires .12 · open

- [ ] Cancel arbitrary additive row and column offsets exactly and detect a planted nonadditive term.
- [ ] Retain an unresolved mechanism when polarity or sterics also explain the interaction.
- [ ] Deliver the independent spectral or structural discriminator, signed prediction and masked transfer
  comparison or documented absence.

### Integration, negative controls and final decisions

**.16 · Cross-check all carrier allocations, the vapor identity and the reference heat cycle**

P1 · Requires .2, .6, .40 · open

- [ ] Record all 38,841 edge cases, interior points, units and analytic residual tolerances.
- [ ] Kill hidden-phase, unsupported-vapor, missed-latent-event, timing and hardware mutations with their expected
  reason.
- [ ] Replay both archived clearing reports, reconcile hashes and run the offline decision smoke check.

**.17 · Challenge phase and entropy inferences with adversarial thermodynamic twins**

P2 · Requires .7, .9, .24 · open

- [ ] Verify signs, Euler closure and convexity separately for entropy and temperature witnesses.
- [ ] Catch the remote split, cocrystal scaling error, unsupported seed and false optical plateau.
- [ ] Replay both histories through state, path and stability checks and retain unresolved bounds as such.

**.18 · Check microscopic and transport calculations against independent soluble limits**

P3 · Requires .13, .14, .15 · open

- [ ] Cross-check reversible exchange, rotated covariance, donor swap and front motion by independent solutions.
- [ ] Show mutation sensitivity for disconnected sampling, singularity, confounding, negative entropy and coarse
  meshes.
- [ ] Report per-model numerical tolerances, resource stops and any unavailable real simulation separately.

**.19 · Detect leakage, selective scoring and cost errors in the holdout workflow**

P1 · Requires .32, .33, .39 · open

- [ ] Reject every alias, timing, grid, changed-loss, missing-cost and selective-exclusion mutation with an
  expected reason.
- [ ] Confirm byte-identical forecast output under label removal and order changes and independently recompute
  grouped losses.
- [ ] Reconcile public and private denominators and prove an unsigned synthetic receipt never counts as real
  custody.
- [ ] Exercise early score followed by late transport fit on the same units and require explicit exposure or fresh
  disjoint units.

**.20 · Audit the physics decisions and retain every negative result**

P2 · Requires .16, .17, .18, .19, .37 · open

- [ ] Cover all 15 retained hypotheses and all 15 excluded shortcuts with tests or explicit boundaries.
- [ ] Reconcile every prediction, refusal, failed arm and missing independent observation without promoting
  synthetic evidence.
- [ ] Run the suite and applicable locked replays, then publish a rights-safe decision table and a separate
  physical handoff.

**Epic · Decide which thermal mixing routes are worth building from phase and transport physics**

- [ ] Reconcile every research child with its acceptance evidence and every failed or unavailable arm with its
  denominator.
- [ ] Demonstrate the cheap decision without waiting for .12–.15 and preserve the independent test at .40.
- [ ] Deliver .16–.20 receipts and distinguish scientific rejection, unresolved evidence and successful
  implementation.
