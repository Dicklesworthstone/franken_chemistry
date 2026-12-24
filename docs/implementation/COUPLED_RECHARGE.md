# Capsule crystallization with specimen thermal feedback

`pcm_coupled::coupled_recharge` and the `coupled_recharge` example evaluate a
declared capsule population while crystallization heat changes the specimen
temperature and its subsequent nucleation rates. Ordered bath stages exchange
heat through a finite conductance. The original class identities, survival,
partially grown cohorts and crystallization-energy inventory persist across every
stage.

This is an **Estimated, unadmitted, common-temperature subset**, with declared
instantaneous or fixed-duration linear growth per class, of plan §16.8 and
FW-29.05–.06. It supplies no measured evidence or scientific grant and does not
close those beads. The existing prescribed-history population keeps its
thermal-reduction refusals. A declaration of rapid internal relaxation is an
explicit premise, not a fitted or admitted interface model.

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

`fchem meso coupled-recharge` takes the same arguments and gives the same record.

Use `--help` for the complete grammar. Success emits one JSON record and exits 0;
typed refusals exit 2. Every accepted report retains the original sourced inputs,
per-class energies, all bath stages, per-stage temperature and survival, released
and remaining energy, growth states, boundary heat and numerical diagnostics.

## Declare finite growth without an implicit fallback

The existing `--growth instantaneous` remains an explicit assumption applying to
every class. To give classes different laws, replace it with `--growth per-class`
and add **exactly one** `--class-growth` declaration for every named class. For
the single class in the command above, replace its `--growth` and `--controls`
entries with the following, keeping the remaining authored inputs:

```sh
--growth per-class \
--controls 3 0.000001 0.000001 0.0000001 0.00000001 20000000 \
--class-growth one linear 30 30 illustrative \
  'synthetic 30 s linear growth after nucleation, constant throughout 280–320 K' \
  280 320
```

This changes crystallization and its thermal feedback; the growth time is not an
extra waiting time added to the nucleation hazard. The arguments after `linear`
are `LOW HIGH KIND SOURCE TMIN_K TMAX_K`. The positive duration must be a point,
and the growth card's temperature domain must cover the **whole** declared body
domain. A narrow card covering only the initial temperature refuses even if the
requested first stage happens to stay there. An uncertain duration is retained
as uncertain input and refused by this point-input solver; it is never replaced
by a midpoint.

An explicitly instantaneous second class in the same population would use:

```sh
--class-growth second instantaneous 'declared rapid growth for this class only'
```

The source or assumption string is required for this per-class instantaneous
declaration. Global instantaneous mode cannot be mixed with class declarations;
missing, duplicated and undeclared class names refuse. Consequently, omitting
one slow class's growth card cannot silently make that class instantaneous.
The report retains each growth law, the finite duration's input kind and source,
its temperature domain and the authored declaration. The original global mode
records its explicit global assumption for every class.

For an analytic finite-growth control, use zero crystallization exotherm,
constant 295 K, reference hazard `1/30` s⁻¹, growth duration 30 s and successive
20 s and 40 s stages. At 60 s the crystallized fraction is about 0.767456, while
the never-nucleated fraction is about 0.135335. About 0.232544 of the original
capsules are still growing; the uncrystallized material within those growing
capsules is about 0.097209 of the original class inventory. These are computed
synthetic controls from the declared convolution, not material measurements.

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

The initially fully remelted population has survival `S_p = 1`. The equations are

\[
\dot S_p=-\lambda_p(T)S_p,\qquad
C\dot T=G(T_b-T)+\sum_p Q_p\dot X_p.
\]

Instantaneous growth gives `X_p = 1 - S_p`. For a finite duration `τ_p`, each
nucleated capsule instead has growth kernel `g_p(a) = min(a/τ_p, 1)` at age `a`:

\[
X_p(t)=\int_0^t \lambda_p(T(s))S_p(s)\,
              g_p(t-s)\,ds.
\]

The same constant `τ_p` applies throughout its declared temperature domain;
temperature-dependent growth durations require a different model. The kernel
retains the nucleation history needed by this convolution across bath changes.
Releasing all a capsule's heat at nucleation would change both its state and
the later temperature-dependent hazards.

The per-class trace distinguishes the following quantities on the original
class basis:

| JSON field | Meaning |
|---|---|
| `survival` | Fraction of capsules that have never nucleated. |
| `nucleated_growing_fraction` | Fraction of capsules that have nucleated but have not completed growth; for the fixed-duration law, `S(max(0,t−τ)) − S(t)`. |
| `nucleated_uncrystallized_fraction` | Remaining uncrystallized inventory in growing capsules, divided by the original class inventory. |
| `crystallized_fraction` | Actual crystallized inventory `X`; it is smaller than `1 − survival` during finite growth. |
| `uncrystallized_fraction` | `survival + nucleated_uncrystallized_fraction`, equal to `1 − X`. |

`nucleated_growing_fraction` counts partially grown capsules, whereas their
uncrystallized inventory weights each capsule by the amount still to grow. They
are different quantities. Remaining energy is `Q_p × uncrystallized_fraction`.
Instantaneous classes have zero growing fractions and retain the original
`X_p = 1 − S_p` relation.

`C` is the whole specimen's **sensible** heat capacity, including inert shell and
matrix. `Q_p` is the class's complete crystallization exotherm, allocated exactly
from the separately sourced total energy and shares that sum to one. Latent heat
must not be hidden in `C`. A melting DSC endotherm or the available next-melt
capacity from `BoundPcmRecharge` is not silently substituted for the exotherm.
The standalone authored CLI requires a separate crystallization-energy input.

The trace keeps zero-hazard classes and their unreleased energy. Class splitting,
permutation and simultaneous scaling of `C`, `Q` and `G` preserve the represented
physics. Heating within the domain does not erase prior nucleation or growing
cohorts. Remelting, retained seeds, temperature-dependent growth duration,
internal temperature gradients, leakage and population changes require
additional models and are refused or outside scope.

## Reuse the authored input path

`fchem_rung_meso::cli::coupled_recharge` exposes `prepare(args) -> PreparedCoupled`, returning the
population, ordered stages, numerical controls and a `growth_declarations` map.
Preparation parses and constructs the physical inputs without running the
integrator. Numerical controls and the complete history are checked by
`coupled_recharge` when executed. `report(&result, &growth_declarations)` renders
the same sourced JSON record used by the standalone command.

A composition that has independently established whole-specimen exotherm and
sensible capacity can call
`prepare_with_energy_and_capacity(args, crystallization, capacity)` with typed
`QuantityInput` values. Their original kinds and sources survive; a derived
value remains `derived`. In this mode both `--crystallization-energy-j` and
`--heat-capacity-j-k` are forbidden in `args`, so stale authored totals cannot
override the bound values. This API does not derive an exotherm from a melting
card or certify the caller's specimen binding.

## Continue a population without resetting it

`CoupledRecharge::continue_recharge` appends bath stages to a completed in-memory result:

```rust,ignore
let first = coupled_recharge(&population, &[cooling_stage], controls)?;
let continued = first.continue_recharge(&[storage_stage, recharge_stage])?;
```

The result retains the complete history and the original population, thermal reference and numerical controls.
Its private checkpoint includes unfinished crystal-growth cohorts, integrated nucleation hazard, compensated
crystal and growth-clock sums, boundary heat, exact elapsed time and cumulative diagnostics. A public final trace
contains insufficient information to reconstruct that state. A continuation follows the same stage integrator as
an uninterrupted history and retains its original initial-temperature energy reference.

The maximum of 64 stages and the configured work limit apply across the successful accumulated history. An empty,
out-of-domain or over-budget continuation refuses, leaving the previous result usable. Callers remain responsible
for charging failed attempts and separate branches to their enclosing runtime resource contract. This API retains
state in memory; it does not serialize a checkpoint, remelt the material, infer retained seeds or admit the result.

Recipe-bound runs created through `PcmRecipeThermalInventory::couple` return a
`BoundCoupledRecharge` with the same continuation interface:

```rust,ignore
let bound = inventory.couple(population)?;
let first = bound.coupled_recharge(&[cooling_stage], controls)?;
let continued = first.continue_recharge(&[storage_stage, recharge_stage])?;
let next_melt = continued.final_capacity();
```

This entry point retains the original recipe, separate melting and crystallization DSC records,
physical selection, and class melting shares. It refreshes the next-melt capacities for the entire
accumulated history from that same selected melting budget. Equal thermal energies and heat capacities
cannot replace the original inventory with another source record or melting budget. Unfinished growth
remains unavailable for melting until the continued population actually crystallizes it.

## Numerical contract

For a trial duration `h`, the solver brackets one implicit scalar latent release
`L` between zero and the complete remaining crystallization energy. The heat
equation is integrated analytically for the corresponding constant mean latent
power. Hazards are evaluated at that trajectory's midpoint; survival is updated
through integrated hazard. Instantaneous classes release their nucleated
inventory immediately. Finite-growth classes retain birth cohorts and integrate
their age-dependent release, including cohorts born in earlier stages. The
coupled scalar solve uses that release in the same thermal balance. Stable
`expm1` expressions retain tiny crystallized fractions and late surviving tails.

The boundary heat is independently integrated from the bath flux. Each trial
checks both step and cumulative first-law residuals:

\[
C(T-T_0)-\sum_p Q_p X_p-Q_{\mathrm{boundary}}.
\]

A full step and two half steps supply local error estimates for temperature and
the retained state of **every class**. Instantaneous-only populations divide
endpoint discrepancies by three under their smooth second-order approximation.
Finite-growth populations use unscaled discrepancies because maturation fronts
need not have that smooth local error expansion. Their norm also checks the
survival history of new births that remain capable of growing after the step,
including any interior maximum of the full-versus-half difference. Endpoint
agreement alone can hide a different birth-time distribution and therefore
different later heat release. Fully matured history needs no such memory check.
Accepted states use the two half steps. The inner latent solve also respects
the energy, temperature and fraction controls.
These binary64 estimates are not physical uncertainty enclosures, certified
truncation bounds or global error guarantees. Cross-ISA replay is unqualified.

The controls are, in order, maximum step, minimum step, temperature tolerance,
fraction tolerance, energy tolerance and maximum work. The public bound is
20,000,000 work units, 256 classes and 64 stages. Finite-growth cohort evaluation
also consumes the work allowance, and retained cohort storage is bounded.
Tighter tolerances, long growth durations or many classes can therefore require
more work than instantaneous growth. Exhausted work or storage, unresolved
precision, nonfinite rates or energy imbalance return typed domain refusals with
no partial trajectory presented as success.

The complete body domain must lie strictly below the sourced melting onset and
inside every class's hazard and finite-growth domains. Each bath also lies in
that body domain.

The specimen must also provably stay inside that domain. One of two conditions is
enough:

1. All the remaining heat, released at once from the warmer of bath and specimen,
   does not lead out of the domain.
2. At the upper end of the domain, the surroundings take up at least as much heat
   as the capsules can still release there:
   `Σ Q_p λ_p(T_end) S_p ≤ G (T_end − T_b)`. The rates fall with temperature and
   the uncrystallized part only shrinks, so the temperature cannot cross that end.
   A class with finite growth counts as `Q_p (S_p + growing fraction) / τ_p`, at
   the speed of its growth clock at `T_end`. That is coarse and can refuse a
   specimen that would have stayed inside. For a finite receiver, `T_b` is the
   warmest temperature that it can reach.

An ordinary foam needs the second condition: 100 g with 10 g of core would warm by
about 13 K if all its heat came at once, but loses it to the room over an hour and
gets only 2 K warmer. A refusal names both temperatures and both heat flows. If a
finite receiver can itself get warmer than `T_end`, it names that temperature
instead of the heat flows. The solver evaluates no law outside the domain. A declared relaxation ratio above its
explicit common-temperature limit also refuses.

## Verification scope

`tests/pcm_coupled.rs` checks the plan's 0, 0.5 and 5 K adiabatic-rise controls
against independent separated-variable quadrature, exact zero-hazard Newton
cooling, temperature-dependent nucleation with zero exotherm, second-order
convergence, chronological memory, class and mass transformations, persistent
zero-hazard tails, tiny positive tails, energy closure, source domains and work
limits. Finite-growth controls compare the retained birth-history convolution
with analytic constant-hazard solutions, exercise ongoing growth across stage
boundaries and distinguish growing capsule counts from uncrystallized inventory.
`tests/pcm_heat_loss.rs` checks the second domain condition just above and just
below its limit, after part of the heat is released, with finite growth and with
a receiver, against an integration written separately in the test.
A zero-exotherm Newton-cooling control detects inaccurate retained histories
whose endpoint fractions agree, and a separate delay-equation control checks
self-heating through the first maturation front.
`tests/coupled_recharge_cli.rs` checks the actual input path, mixed growth laws,
complete per-class declarations, uncertainty and domain refusals, source
retention, composition of derived specimen values, shadow-input refusal and
JSON escaping.

These are numerical and interface controls. Full core/shell/matrix coupling,
admitted interface resistance, temperature-dependent growth, experimental
calibration, model discrepancy and the complete FW-29/G-RUNG-61 gates remain
open.
