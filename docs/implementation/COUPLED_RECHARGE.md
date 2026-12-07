# Capsule crystallization with specimen thermal feedback

`pcm_coupled::coupled_recharge` and the `coupled_recharge` example evaluate a
declared capsule population while crystallization heat changes the specimen
temperature and its subsequent nucleation rates. Ordered bath stages exchange
heat through a finite conductance. The original class identities, survival and
crystallization-energy inventory persist across every stage.

This is an **Estimated, unadmitted, common-temperature, instantaneous-growth
subset** of plan §16.8 and FW-29.05–.06. It supplies no measured evidence or
scientific grant and does not close those beads. The existing prescribed-history
population keeps its thermal-reduction refusals. A declaration of rapid internal
relaxation is an explicit premise, not a fitted or admitted interface model.

## Run an explicit synthetic control

The command has no default material, population, bath history or numerical
controls. Each sourced quantity is `LOW HIGH KIND SOURCE`, using `specification`,
`measurement` or `illustrative`. This solver requires `LOW = HIGH`; uncertain
supports refuse even when a nominal is available. Temperature is in K, sensible
heat capacity in J/K, conductance in W/K, time in s, radius in m and rates in 1/s.

From the repository root:

```sh
cargo run --locked --manifest-path annex/Cargo.toml -p fchem-rung-meso \
  --example coupled_recharge -- \
  --initial-state fully-remelted --growth instantaneous \
  --heat-capacity-j-k 1 1 illustrative 'synthetic whole-specimen sensible capacity' \
  --initial-temperature-k 295 295 illustrative 'synthetic initial liquid temperature' \
  --temperature-domain 280 320 \
  --melting-onset-k 330 330 illustrative 'synthetic melting onset' \
  --relaxation-ratio 0.001 0.001 illustrative 'synthetic rapid internal relaxation at both boundaries' \
  --relaxation-limit 0.01 \
  --thermal-assumption 'synthetic common temperature; constant sensible C includes shell and matrix' \
  --crystallization-energy-j 5 5 illustrative 'synthetic full specimen crystallization exotherm' \
  --energy-allocation 'the single original class carries all specimen crystallization energy' \
  --controls 10 0.000001 0.000000001 0.000000001 0.00000001 1000000 \
  --class one 1 0.000005 0.000005 illustrative 'synthetic five-micrometre radius' 'fully remelted core A shell B' \
  --hazard one 0.000005 \
    295 295 illustrative 'synthetic reference temperature' \
    1 1 illustrative 'synthetic exponential temperature scale' \
    280 320 0.0000001 0.00001 'declared synthetic exponential law; no calibrated kinetics' \
  --volume-rate one 1/60 1/60 illustrative 'synthetic reference volume contribution' \
  --surface-rate one 0 0 illustrative 'declared absent surface contribution' \
  --nucleant-rate one 0 0 illustrative 'declared absent nucleant contribution' \
  --stage adiabatic \
    60 60 illustrative 'first hold duration' \
    295 295 illustrative 'first bath' \
    0 0 illustrative 'adiabatic boundary' \
  --stage cooled \
    60 60 illustrative 'second hold duration' \
    290 290 illustrative 'cooling bath' \
    0.05 0.05 illustrative 'finite conductance to bath'
```

The first 60 s stage reproduces the plan's self-heating control: crystallized
fraction about 0.3199 and temperature about 296.5995 K. Holding the specimen at
295 K would give about 0.6321 under the same reference hazard. The second stage
continues the first stage's surviving population while exchanging heat with the
cooling bath; it does not restart the capsules.

Use `--help` for the complete grammar. Success emits one JSON record and exits 0;
typed refusals exit 2. Every accepted report retains the original sourced inputs,
per-class energies, all bath stages, per-stage temperature and survival, released
and remaining energy, boundary heat and numerical diagnostics.

## Physical state and energy basis

Each class retains its radius and the separate volume, surface and nucleant
contributions from `HazardCard`. The declared temperature law is

\[
\lambda_p(T)=\lambda_p(T_{\mathrm{ref},p})
\exp[-(T-T_{\mathrm{ref},p})/\theta_p],\qquad \theta_p>0.
\]

All three contributions share that multiplier only because the caller explicitly
declares this model. The solver neither identifies their experimental split nor
infers a universal PCM rate law.

The initially fully remelted population has survival `S_p = 1`; instantaneous
growth gives `X_p = 1 - S_p`. The equations are

\[
\dot S_p=-\lambda_p(T)S_p,\qquad
C\dot T=G(T_b-T)+\sum_p Q_p\dot X_p.
\]

`C` is the whole specimen's **sensible** heat capacity, including inert shell and
matrix. `Q_p` is the class's complete crystallization exotherm, allocated exactly
from the separately sourced total energy and shares that sum to one. Latent heat
must not be hidden in `C`. A melting DSC endotherm or the available next-melt
capacity from `BoundPcmRecharge` is not silently substituted for the exotherm.
There is no automatic recipe-to-exotherm binding in this subset.

The trace keeps zero-hazard classes and their unreleased energy. Class splitting,
permutation and simultaneous scaling of `C`, `Q` and `G` preserve the represented
physics. Heating within the domain does not erase prior nucleation. Remelting,
retained seeds, finite growth, internal temperature gradients, leakage and
population changes require additional models and are refused or outside scope.

## Numerical contract

For a trial duration `h`, the solver brackets one implicit scalar latent release
`L` between zero and the complete remaining crystallization energy. The heat
equation is integrated analytically for the corresponding constant mean latent
power. Hazards are evaluated at that trajectory's midpoint; survival is updated
through integrated hazard. The latent root is unique for the declared decreasing
exponential temperature law. Stable `expm1` expressions retain tiny crystallized
fractions and late surviving tails.

The boundary heat is independently integrated from the bath flux. Each trial
checks both step and cumulative first-law residuals:

\[
C(T-T_0)-\sum_p Q_p X_p-Q_{\mathrm{boundary}}.
\]

A full step and two half steps supply second-order local error estimates for
temperature and **every class**. Accepted states use the two half steps. The
inner latent solve also respects the energy, temperature and fraction controls.
These binary64 estimates are not physical uncertainty enclosures, certified
truncation bounds or global error guarantees. Cross-ISA replay is unqualified.

The controls are, in order, maximum step, minimum step, temperature tolerance,
fraction tolerance, energy tolerance and maximum work. The public bound is
20,000,000 work evaluations, 256 classes and 64 stages. Exhausted work, unresolved
precision, nonfinite rates or energy imbalance return typed domain refusals with
no partial trajectory presented as success.

The complete body domain must lie strictly below the sourced melting onset and
inside every class's hazard domain. Each bath also lies in that body domain.
A conservative envelope from the bath/current temperature and all remaining
adiabatic release must fit inside it. This can refuse a trajectory that a more
refined domain certificate could support; the solver does not extrapolate a
material card to avoid that refusal. A declared relaxation ratio above its
explicit common-temperature limit also refuses.

## Verification scope

`tests/pcm_coupled.rs` checks the plan's 0, 0.5 and 5 K adiabatic-rise controls
against independent separated-variable quadrature, exact zero-hazard Newton
cooling, temperature-dependent nucleation with zero exotherm, second-order
convergence, chronological memory, class and mass transformations, persistent
zero-hazard tails, tiny positive tails, energy closure, source domains and work
limits. `tests/coupled_recharge_cli.rs` checks the actual input path, required
declarations, uncertainty and unsupported-state refusals and JSON escaping.

These are numerical and interface controls. Full core/shell/matrix coupling,
admitted interface resistance, finite-growth feedback, experimental calibration,
model discrepancy and the complete FW-29/G-RUNG-61 gates remain open.
