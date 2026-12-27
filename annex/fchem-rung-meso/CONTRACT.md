# Conditional SR2 mesoscale models

This crate implements pure, runtime-free conditional thermal, composite and
species-transport kernels from plan §16 and Appendix E.
Every physical result is Estimated with unadmitted authority. Numerical enclosure
does not establish model discrepancy, a material qualification, or a scientific grant.
The full BD-145 admission and benchmark gates remain open.

## Two-phase conduction

`ConductivityInput` retains sourced phase conductivities in W/(m K) and an explicit
phase-2 **volume fraction**. The latter is distinct from a recipe's mass fraction.
No density or capsule-shell property is inferred. The model assumes two isotropic
phases in three dimensions with perfect interfaces and no additional transport term.

The output includes the Wiener series/parallel bounds, both Hashin–Shtrikman (HS)
bounds, and Maxwell–Eucken with either named phase continuous. The continuous phase
is explicit; when it is the less conductive phase, that Maxwell member is the HS
lower bound. Reversing the phase labels preserves the HS/Wiener results and exchanges
the two Maxwell members.

All these formulas use checked reduced rational arithmetic. Positive-denominator
forms handle equal conductivities without dividing by their contrast. Pure-phase
endpoints are exact. Independent conductivity and volume-fraction supports are
enclosed using monotonic extrema, including supports in which the conductivity order
changes. Each named interval describes variation of that model member; `enclosure()`
also spans the lower and upper HS members. The Wiener interval describes broader
layer topologies.

For k1 = 1, k2 = 10, and phase-2 volume fraction 1/2, the HS bounds are exactly 14/5
and 80/17 W/(m K). A runnable illustrative control is:

```sh
cargo run --locked --manifest-path annex/Cargo.toml -p fchem-rung-meso --example thermal -- conductivity \
  --phase1-k 1 1 illustrative "phase 1 control" \
  --phase2-k 10 10 illustrative "phase 2 control" \
  --phase2-volume-fraction 0.5 0.5 illustrative "volume-fraction control"
```

## Single-material properties

Use `thermal properties` for one material at a declared constant-property temperature or range.
It uses the same `ThermalBody` as `contact`. Supply positive intervals for bulk conductivity,
bulk density and sensible specific heat. The output keeps the source of each quantity,
the declared temperature domain, a numerical enclosure for effusivity and exact rational
diffusivity bounds over the input box. The outputs share inputs and cannot be treated as
independent observations. No contact partner, dwell time or heat flow is implied.

Each command screens its inputs for possible unit errors. These limits define the supported range of the commands.
For each body, the temperature domain must reach 150 K and the specific heat band must reach 50 J/(kg K).
If the domain reaches 273 K, the command also refuses a diffusivity band wholly above 0.003 m²/s. Check for
temperatures in °C, specific heat in J/(g K) and density in g/cm³. These checks can miss a wrong unit when the
value still falls inside the supported range. Each answer records its interpretation in `assumptions`.

Contact temperatures and the temperatures in `meso recharge` and `meso foam-recharge` have the same 150 K check.
The recharge commands also refuse capsule radii above 0.01 m. Check for µm or mm. A value in mm of 0.01 or less
can pass that check even if it was meant to describe a capsule of radius 10 µm or less.

```bash
cargo run -j 1 --locked --manifest-path annex/Cargo.toml -p fchem-rung-meso --example thermal -- properties \
  --k 0.066 0.066 illustrative PMC8235355/PW1/claim-69 \
  --rho 84.0 84.0 illustrative PMC8235355/PW1/claim-4 \
  --cp 2920.0 2920.0 illustrative PMC8235355/PW1/claim-67 \
  --temperature-domain 298.15 298.15
```

### Published precision and the foam comparison

The example uses the PW1 central values from [Sobolciak et al. (2021), Tables 3–4](https://doi.org/10.3390/polym13121987)
([CC BY 4.0](https://creativecommons.org/licenses/by/4.0/)), converted to SI and evaluated at an illustrative
point. The paper reports a 25 °C conductivity test. The single point does not establish a temperature
range for all three properties. The table below reports **Estimated** results in W·s½/(m²·K).
Extra digits show the arithmetic. They carry no measurement precision.

| Foam | √(kρcₚ) | k/√α | Range from joint rounding assumptions |
|---|---:|---:|---:|
| P05 | 107.6409 | 107.6326 | 106.8458–108.4288 |
| PW05 | 86.1998 | 86.1385 | 85.4183–86.9915 |
| P1 | 126.9267 | 126.9381 | 126.1314–127.7457 |
| PW1 | 127.2340 | 127.2529 | 126.2651–128.2042 |

**Correction to the [dated search supplement](../../docs/delivery/BD-015_PCM_COMPOSITE_DOIS_SUPPLEMENT_V2.md).**
The two calculations round to the same four significant digits for P05 and P1 only. They share k.
Agreement cannot validate either method independently.

The last column assumes rounding to the nearest printed place in the original tables. Let C = ρcₚ.
Intersect the k and C intervals with αₗₒ C ≤ k ≤ αₕᵢ C, then evaluate kC at the least and greatest
feasible pairs before taking square roots. This accounts for the shared k. The displayed endpoints are
rounded for reading. These ranges express sensitivity to printing alone. Experimental uncertainty remains unstated.

For a concrete counterexample, keep P1 fixed and set PW1 to k = 0.0657 W/(m·K), ρ = 83.6 kg/m³ and
cₚ = 2920 J/(kg·K). The implied α ≈ 0.269139 mm²/s still rounds to the tabulated value, as do the other
three inputs. PW1 then gives 126.6419, below P1. PW05 stays below P05 under the same rounding assumption.
Neither comparison establishes a cooling advantage. A physical comparison needs unrounded, jointly measured
properties and matched contact transients at the intended state, pressure and dwell.

Run `python3 -I -B docs/delivery/FW-50/foam_effusivity.py --json` from the repository root for the
exact squared results, claim IDs and three argument lists. The offline calculation uses the pinned
as-prepared foam rows, excluding the leakage checkpoints. The Rust example has no Python dependency.

## Sensible-heat contact

`ThermalBody` retains conductivity, density in kg/m3, sensible heat capacity in
J/(kg K), and its declared constant-property temperature window. Its effusivity is
sqrt(k rho cp), and diffusivity is k/(rho cp). The contact calculation requires both
property windows to cover the entire hull of both initial temperature supports.
The queried time interval must be strictly positive.

`ideal_contact` implements the two homogeneous semi-infinite bodies and perfect-contact
model in Appendix E.11. It reports interface temperature, signed heat flux into body 2,
the signed integral of that flux from zero to the queried time, and both diffusion
lengths sqrt(alpha t). Diffusion length is a characteristic scale, not a sharp front.
The interface calculation uses monotone effusivity corners; the flux uses harmonic
effusivity, preserving body-exchange symmetry and exact zero heat at equilibrium.
Rational-to-floating conversion, roots, and arithmetic use outward enclosures.

Sensible heat does not include a latent integral divided by an assumed melting width.
These ideal diagnostics provide no finite-thickness, contact-resistance, perfusion,
phase-change, or recharge model. A PCM latent budget and a sensible contact integral
are separate observables. Bulk foam properties must include the actual gas/solid
structure and its declared physical state; condensed matrix/capsule conduction alone
does not supply those effective properties. A homogenized product-contact domain
needs its own measured transient support under §16.2.

## Verification and interfaces

The conductivity tests cover exact oracles, phase exchange, all pure/equal limits,
and seeded interior containment and monotonicity. Contact tests cover the plan's
temperature and flux controls, time scaling, signed reversal, complete input-box
corners, equilibrium, and temperature-domain refusals. The `thermal` command exposes
both calculations as one-line JSON, including every declared source, unit, support,
model assumption and typed refusal. Run `thermal --help` for its full flag schema.

## Cellular mechanical scaling

The open-cell member is C1 r², where r is foam/matrix relative density. The closed-cell
member is C1 phi² r² + Cface (1-phi) r, with phi the fraction of solid in cell edges.
It includes no pneumatic term. Coefficients, relative density and edge fraction retain
their sources. Their uncertainty supports are independent except for the shared phi
and (1-phi). The convex quadratic's possible interior minimum is evaluated exactly.

Every card declares a maximum relative density. A domain reaching r=1 is accepted only
when the entire parameter support recovers exactly the solid endpoint. Otherwise the
card must declare a maximum below one; queries beyond it refuse FCHEM-RUNG-ENDPOINT.
The gas endpoint is exactly zero. For the plan's PD-66 control, C1=Cface=1, r=0.05 and
phi=0.8 give 0.0116. Swapping the edge and face fractions gives 0.0401 and is a defect.

`YoungModuli` explicitly carries same-condition Young storage and loss supports. The
cellular factor scales both under the declared correspondence-principle assumption.
This performs no shear-to-Young conversion or evaluation of a constitutive spectrum.
Results have PriorUse and unadmitted authority. An illustrative executable control is:

```sh
cargo run --locked --manifest-path annex/Cargo.toml -p fchem-rung-meso --example thermal -- cellular \
  --topology closed --c1 1 1 illustrative "bending control" \
  --c-face 1 1 illustrative "face control" \
  --edge-solid-fraction 0.8 0.8 illustrative "edge fraction" \
  --relative-density 0.05 0.05 illustrative "relative density" \
  --max-relative-density 0.2
```

## Recipe-bound foam thermal diagnostics

`BoundFoamThermal` binds an effective bulk thermal card to the exact formulation
identity, an escaped-CO2/core-share point in the existing joint composition support,
and an explicit specimen/state label. The selected retained article mass divided by
the declared bulk density gives an implied volume. Conductivity, bulk density and
sensible specific heat remain sourced inputs; condensed-phase mixture bounds do not
silently become effective foam properties.

The `foam_thermal` command compiles the existing `foam` command once and nests its
complete result, including route identity, gas balance, composition support and any
separately supplied core DSC budget. If the foam command selects a composition or
reaction point, its final article must match the thermal card's selected point.
The contact convention is counterface as body 1 and foam as body 2, so positive heat
flux enters the foam.

An ideal diagnostic remains available without observed contact data. A separately
scoped `observed_contact` result requires a caller-declared measured time window and
both initial-temperature domains. The full bound foam composition and thermal card,
full counterface property declaration, specimen labels and query supports must match;
missing or mismatched
support refuses `FCHEM-PROT-SCALE-SEPARATION`. This declaration is not authenticated
measurement evidence and supplies no validation or admission grant. Its result is
still Estimated and unadmitted.

The observed result contains cumulative heat only when its declared window begins
at contact start, t=0, and covers the entire query. A window such as [10,100] s may
scope an instantaneous query at 20 s, but cannot scope an integral over [0,20] s.
The complete ideal integral remains in the separately labelled diagnostic. Every
queried time is strictly positive, including when the observed window begins at zero.

Run the complete illustrative §31.6 recipe-to-foam-to-contact workflow with:

```sh
cargo run --quiet --locked --manifest-path annex/Cargo.toml -p fchem-rung-meso --example j0_thermal
```

The native Rust runner shares the exact recipe fixture with `visco_pcm_b`, obtains
the identity from its typed recipe and uses the existing thermal binding in process
to verify the selected point against the joint foam composition support. The full
foam record is preserved by that same compiler, without subprocesses or JSON reparsing.
All default properties and temperatures are illustrative.
It invents neither a measured window nor a core DSC record, so the default observed
result refuses while the ideal diagnostic succeeds. The native runner preserves
nominal/ranged specifications, retained-gas intervals, article selection, bulk
properties, temperatures, time, specimen labels and optional observed windows.
Use `j0_thermal --help` for its JSON flag schema or `foam_thermal --help` for the
complete lower-level schema and explicit source declarations. Partial observed
declarations and invalid wrapper inputs produce typed JSON refusals with exit status 2.

Tests cover stale formulation and property declarations, mismatched selected points,
source retention, positive/negative heat direction, original DSC-budget preservation,
temperature and time support, and exclusion of cumulative heat from late-starting
observed windows.

## Recipe-file input

The `foam` example exposes the shared foam/PCM calculation independently of bulk thermal properties. It and
`foam_thermal` accept the existing strict `fchem.recipe.v1` document through a binding tail beginning
`--bound-pu --recipe FILE` (`-` for bounded stdin). The shared `RecipeDecl::bind_pu` adapter retains the original
ingredient, formulation, route and candidate identities, complete input cards and resolved commands. It requires
explicit residual moisture and per-slot inactive rationales; ratio recipes also require physical `--batch-g`.
Gram commands use their resolved total and refuse a conflicting replacement. Chemistry cannot be overridden in flags.

A strict route's named mix groups do not establish material-flow topology. File mode requires the sourced
`--whole-batch-at-foam INDEX SOURCE` declaration selecting that route's single `Foam` operation and reports
`topology_verified: false` with the original route ID. It does not translate aliases or replace the route with a
synthetic transcript. Manual declared-stream input still proves whole-positive-batch arrival through its existing
topology check and rejects this declaration flag. Both modes use the same bound PU, gas and composition kernels.

The optional DSC and correlated-support inputs remain separate from the recipe and must match its actual capsule
core. The complete recipe report, including original source digests, is retained inside `bound_pu.design` and carried
unchanged by the thermal consumer. `tests/recipe_foam_cli.rs` checks the original fixture through foam, matched DSC,
the interior latent maximum and thermal binding, plus missing/contradictory declarations and wrong identities.
See `../../docs/implementation/SR0.md` for runnable file-based commands. No scientific authority or schedule gate is
opened by this adapter.

## Joint composition and calorimetry support

The shared foam command also exposes `fchem-formulation`'s
`PcmLatentBudget::joint_segment`. Its optional `--joint-latent-segment` takes
two simultaneous `(escaped CO2 g, capsule core share, DSC J/g-core)` endpoints,
a subdivision limit and a source declaration. Every endpoint must lie inside
the already bound gas/composition/DSC input box. A single coordinate interpolates
all three inputs, so each article conserves mass and closes its core/shell/matrix
simplex exactly. The complete recipe and core DSC reference remain attached.

The output keeps the original full-box latent budget and reports the sourced
finite segment separately. It does not infer a statistical dependence, a
probability law, a measured covariance or coverage of the full box from that
segment. A point selected for the parent budget remains a parent-budget point;
it need not belong to the additional segment.

Total latent energy is quadratic along the segment. The kernel evaluates its
rational stationary point and endpoints exactly, including interior maxima
that a vertex-only calculation would miss. Specific energy uses the same path
when final mass is constant; with a varying positive final mass, exact-rational
interval subdivision encloses the nonlinear ratio. Each output reports its
outer bounds, attained inner range, residual optimization gap, method and
`Exact` or `Conservative` status. The exact minimum affine final mass proves the
denominator stays positive over the entire segment. Subdivisions are bounded
to 1..=65,536; arithmetic overflow and invalid support refuse.

For a synthetic 100 g article with 30 g capsules, core share 0.5 to 1 and DSC
heat 200 to 100 J/g-core, both endpoints contain 3,000 J but the midpoint
contains 3,375 J. The correlated segment is exactly [3,000, 3,375] J while the
unchanged independent-box budget is [1,500, 6,000] J. These are conditional
arithmetic controls, not measurements. The API covers only a declared line
segment; general joint supports, weighed masses, shared calibration laws and
the full BD-554 admission evidence remain open.

The core `pcm_joint` regressions check independent polynomial oracles, positive
denominators, exact article closure, refinement gaps, support splitting and
reversal, batch-scale invariance, input refusals and zero-heat limits. The staged
`foam_thermal_cli` controls check the complete recipe/DSC/thermal output,
separate full-box retention, source escaping and typed command refusals.

## Binary melting heat and weighing

`melt_window::Window::compare` uses the mass fraction of the first component in two combined feeds.
Both isolated melts and a single ideal liquid in equilibrium with pure crystals use the same masses and
temperatures. Changes of slope and the ends of the share interval suffice for all piecewise affine extrema.
The [comparison](../../docs/implementation/MELT_WINDOW.md) is conditional on supplied pure properties.

`melt_window::recipes::Scale::recipes` applies those extrema to a nominal batch on a scale. Each nominal
mass may vary independently within the stated absolute error. The support is continuous for one setting,
possibly disconnected across settings. The solver classifies a whole block only if the same conclusion
holds for each tick. It bisects undecided blocks down to individual settings. Exact rational comparisons
handle isolated melts and regions with whole-component melting. Other numerical ties stay unresolved.
See the [weighing proof, examples and caps](../../docs/implementation/MELT_RECIPES.md). Tests
`melt_window` and `melt_recipes` exercise both directions of the same model.

## Fixed-pressure phase competition

`fusion::Isobar::fusion` bounds the last melting temperature and heat for one liquid and
1 to 32 specified crystal forms. All branches must cover the same 2 to 256 temperatures in K.
A phase supplies molar enthalpy bounds and a first-point Gibbs energy range or a linear coupling
path with 2 to 1024 nodes on one fixed ensemble support. The branch restrictions and reference
normalization must agree. The kernel enforces the necessary monotonicity conditions and bounds
each Gibbs difference using the Gibbs–Helmholtz identity. Candidate heats include only temperatures
where the form could melt last. Overlapping intervals do not establish coexistence of the candidates.

The [derivation and limits](../../docs/implementation/FUSION.md) give the outward rounding and
decimal input domain. `tests/fusion.rs` checks competing forms, ties, common shifts, full-grid
monotonicity, coupling concavity, the logarithmic heat-capacity control and refusal boundaries.
No bulk-convergence, measurement, rate or hysteresis claim follows.

`fusion::cell::Cell::fusion` takes whole-cell energies, volumes and multiplicities on a common
measure at fixed pressure. It evaluates finite partition sums and proves positive fusion enthalpy
on the entire input interval before bounding the last crossing, its molar heat and volume and
each local pressure slope. [Examples and restrictions](../../docs/implementation/CELL_FUSION.md)
explain why equal temperatures need not imply equal heats. See `tests/cell_fusion.rs`.

## Integer liquidus design

`fusion::liquidus::design` shares the molar phase preparation and enthalpy limits with pure fusion.
`fusion::liquidus::design_from_phases` accepts `fusion::PhaseData` for each component. Finite
cells and molar functions can coexist in a recipe. Each cell's Gibbs difference is divided by its
molecule count before testing the mixing term. All the cells share one work allowance.
Find a minimum over 2–16 component allocations of 1–1000000 equal mole portions. Treat a zero amount
as absent. Reverse the Gibbs–Helmholtz calculation against each present pure crystal to bound the
allowed mixing term at a target temperature. For each component, binary search the largest
supported count and the largest count still possible. Check whole batches by intersecting these caps
with the given ingredient limits and testing the sum. The [boundary and scope](../../docs/implementation/LIQUIDUS.md)
describe the temperature search, directed rounding and interpretation of the returned recipe.

The functions above assume ideal mixing. For a [binary regular liquid](../../docs/implementation/REGULAR_LIQUID.md),
call `design` or `design_with_fractions` on `fusion::liquidus::Liquid::Regular { interaction_j_mol }`.
The coefficient bounds the constant multiplying x(1−x) in the molar excess Gibbs energy.
The solver checks convexity and partial fusion heats across the whole range, then adds the
partial excess energy of each component at every trial temperature and composition.
`tests/regular_liquid.rs` covers sign changes, crystal switches, cell normalization and both
limits of stability.

`fusion::liquidus::design_with_fractions` returns the same design plus the
[phase amounts](../../docs/implementation/PHASE_FRACTIONS.md) at the target temperature for its
chosen allocation. It inverts the directed chemical potential limits, then solves the continuous
inventory balance for each saturation bound. Both endpoints survive when equilibrium is
nonunique. `tests/phase_fractions.rs` checks conservation, dry and fully liquid feeds, a pure
transition, finite cells, small concentrations and uncertain inputs.

`fusion::liquidus::Liquid::melting_range` returns the same design and target amounts with the
[solidus](../../docs/implementation/SOLIDUS.md) of its actual charge. It brackets the sum of saturations
over present ingredients. At coexistence, composition and the maximum liquid fraction are separate outputs.
The common cell budget includes additional probes for this search. `tests/solidus.rs` checks analytic
solutions, the pure limit, trace and absent feeds, different cell sizes, interaction ranges and budget refusal.

`Liquid::heating` additionally bounds [equilibrium heat](../../docs/implementation/MIXTURE_HEATING.md)
between a supplied start and the target. It partitions the same charge twice and compares with the pure
ingredients kept separate. The basis is J/mol of feed. Molar inputs use monotone branch enthalpies.
Cell inputs use the mean of E+pV per molecule. The regular term uses the amount and composition of
liquid at each endpoint with one common W. Heating shares the finite-cell work limit with the allocation
and optional first-melt search. `tests/mixture_heating.rs` includes a reversal, competing crystals, repeated
cells, arbitrary energy origins, an uncertain interaction and sensible heating.

## Rigid dimer second virial

`virial::Pair` integrates a tabulated classical pair interaction. It accepts 3 to 128 radii
in [0.01, 1000] Å separated by at least 10⁻⁹ Å, and 1 to 128 orientations with finite positive
weights summing to one within 10⁻¹². It normalizes the weights. Every orientation requires a
positive innermost energy, and all |U/k_B| must be finite and at most 10¹⁰ K. Temperatures
must be positive, below 10⁵ K and satisfy −U/(k_B T) < 600 at every node. The staged command
uses only the six [reviewed grids](../../docs/implementation/PAIR_VIRIAL.md) and narrower limits.

Each orientation uses a monotone piecewise Hermite interpolant on each knot interval.
`Order::Issued` uses 16 Gauss–Legendre nodes per interval and `Order::Refined` uses 32.
The kernel integrates the Mayer function with the pinned FrankenSim math implementation,
compensated sums, an infinite inner core and zero outer tail. It returns nonnegative repulsion
and attraction magnitude, their difference B₂, and the result of averaging energy first,
all in cm³/mol. `boyle` bisects a sign change for at most 64 steps. A missing crossing returns
`None`. Unresolved weights or a failed search refuse. All are same-ISA numerical estimates.
The solver has no finite-density equation of state, phase authority or measurement inputs.

## Synthetic melting scan

`dsc::Scan::run` generates a GF-02a coupon trace and passes it to
`fchem_formulation::basis::pcm_budget::trace::CoreDscTrace::integrate`.
`fchem meso dsc` and the `dsc` example use the same reader. Only an equilibrium
melt under continuous heating is supported. The matrix and core sensible power
are removed together. The latent integral uses the core mass and the reciprocal
instrument gain. The reported coupon and areal quantities use the declared
mass fraction and one face. Power, onset, peak and heat are conditional model
estimates. Nothing is written to a measured store or admitted.

The [scan guide](../../docs/implementation/VIRTUAL_DSC.md) gives the input box,
sampling correction, tail and refusal cases. The test target `dsc` compares
the sample bounds and heat with the analytic response, including both edges
of the ideal plateau. Cooling requires an independent crystallization model.

## Isothermal capsule-population recharge

`pcm_population` implements a conditional slice of §16.8 and BD-400.03–.06. A
population has at most 256 named spherical classes with exact, positive shares
of the **latent-capacity** budget that sum to one. The shares are not number
fractions. When different cores have different transition enthalpies, core mass
fractions must first be converted to capacity shares by the caller. Every class
retains its sourced radius support, core/shell/nucleant state and remelt history.
The command additionally records the declared cycle index in that history.

Each class's sourced hazard card specifies three nonnegative rates at an explicit
reference radius: volume, surface and nucleant contributions. At radius R these
scale as (R/Rref)^3, (R/Rref)^2 and one, respectively. This is equivalent to
Jv V + Js A + λn, and does not infer that decomposition from a bulk DSC curve.
The card declares both temperature and radius domains. Full query supports must
fit inside them; a midpoint inside the domain is insufficient.

The population starts fully remelted at t=0. Survival is exp(-λt). Recovered
fraction is the convolution of nucleation with either instantaneous growth or
linear growth over a sourced, positive duration with its own temperature domain.
For linear growth duration τ, the exact expressions are
`[t - (1-exp(-λt))/λ]/τ` for t≤τ and
`1 - exp(-λ(t-τ)) (1-exp(-λτ))/(λτ)` for t>τ. Rate, radius, time and duration
uncertainty remain intervals. Monotonicity gives the correct coordinate extrema:
fraction increases with λ and t and decreases with τ. The survival tail and
growth lag are never hidden by reducing the initial latent capacity.

`ThermalReduction` requires the actual driving-temperature location, temperature
and hold domains, sourced bounds on latent feedback and thermal relaxation, and
explicit tolerance limits with a source. Feedback is ΔTad/θ, with
ΔTad=w_core L/cp and θ=|d ln λ/dT|^-1. Relaxation is the conservative maximum
of the relevant core/shell/matrix thermal times over induction, growth and
forcing times at the operating boundary. Those dimensionless bounds and their
derivations are caller declarations; the kernel retains them and requires their
**entire supports** to meet the declared tolerances. Missing inputs, self-heating
outside tolerance, slow thermal relaxation and extrapolation refuse
`FCHEM-RUNG-OUT-OF-DOMAIN`. The declaration is no substitute for measured ratios,
registry policy or independent scientific admission. Every physical recharge
claim remains Indeterminate and every numerical output Estimated/unadmitted.

Results retain the four-state distinction. Per-class crystallization and
conditional recoverable latent heat are reported. Both weightings of intact-shell
fraction stay the unidentified set [0,1]; retained-core reservoirs stay unknown.
Neither rates nor DSC ratios establish them. `require_integrity` refuses
`FCHEM-PROT-CAPSULE-INTEGRITY`. `require_scalar_reduction` refuses
`FCHEM-RUNG-SCALAR-REDUCTION-UNADMITTED`; no scalar or spatial admission is
manufactured by the diagnostic. Quenched and annealed one-cycle means are both
reported; cycle correlation is unidentified, and no repeated-cycle forecast is
implemented. A declared initial capacity optionally produces released and
unrecovered latent-energy ledgers with a closure residual. This is conditional
bookkeeping, not DSC agreement, total heat, sensible heat or a thermal solver.

Run the illustrative two-size control with
`cargo run --locked --manifest-path annex/Cargo.toml -p fchem-rung-meso --example j0_recharge --`.
This memory-safe Rust journey invokes the recharge evaluator in the same process.
Options `--time 25200`, `--surface` and `--growth-seconds 30` expose the slow tail
and distinguish surface/volume scaling and finite growth. Input is bounded by the
same argument envelope as the underlying command, and success, help and typed
refusals each produce one JSON line. `j0_recharge --help` describes the journey
options; `recharge --help` returns the complete input schema.
The CLI shares one card across its classes; the library supports a
different hazard and growth card per class. The full BD-400 research, arbitrary
temperature-history integration, orthogonal-evidence, registry, and measured
admission gates remain open.

## Determinism class

The separate `film_migration::molar` member carries exact declared cell and
receiver **moles** with `ConcentrationBasis::MolesPerCurrentVolume`. Its
`MolarTimeControl` and `MolarChainEvolution` reuse the conservative chain core
behind the existing kg API. Public molar inputs/reports never reinterpret a
mass-bin inventory or divide it by a nominal molecular weight. Molecular
identity and complete reaction-checkpoint binding are owned by durability's
`CheckpointTransport`; the numerical endpoint remains separate from its exact
ledger. Constant sourced mutual diffusion, positive Gamma, passive boundaries,
selected-scenario limits and local-error diagnostics follow the same fixed-film
model restrictions. Independent cosine/equilibrium controls are in `molar_film`;
see the [molar transport guide](../../docs/implementation/MOLAR_FILM.md).

`MolarFilmHistory` continues those numerical profiles through timed holds,
clean-carrier receiver replacement, explicit molecular refills, and complete
boundary changes. Original
exact declarations remain attached throughout. Replacement books removed moles
separately; boundary changes retire the old receiver under its original role
and separately declare every new charge. These operations preserve the evolved
film profile and do not count removed or introduced material as interface flux.
Clean carrier contains none of the tracked species; a refill supplying tracked
water or another tracked molecule requires an explicit new charge. No numerical
endpoint becomes an exact reaction checkpoint.

Partial refill uses `exchange_receiver` with one removed fraction and a complete
map of exact incoming total moles, including explicit zeros. The old numerical
remainder stays in the same receiver; incoming moles are added once, without
scaling them by the removed fraction again. Withdrawn material enters the wipe
ledger, while incoming material enters the separately sourced introduced
ledger. A tracked-water refill therefore replenishes water without erasing
surviving solute or changing the film profile, fluxes, clock or work counters.
The finite receiver's role, volume, K and h remain unchanged. Complete
instantaneous mixing at that fixed volume is an explicit model premise.

A zero-volume exchange cannot introduce molecules, sealed species cannot
receive them, and all participating species must share one finite non-vapour
receiver. A face-scoped replacement or exchange refuses if that receiver role
occurs at the opposite face for any species, including an opposite collector.
Independent receivers at opposite faces must have distinct roles; a shared
cross-face bath needs a coupled withdrawal model. The combined retained
and incoming amount must fit the outward numeric bound V*K*c_max.
For a fresh bath, zero time or zero diffusivity, the charge follows exactly from
the declared moles and withdrawal fractions while the rational arithmetic fits.
The larger of the prior concentration bound and the new mixed concentration
bounds later phases. A complete exchange restores this exact calculation even
after diffusion. After transport, a positive numerical remainder keeps a strict
lower bound of zero through partial exchanges, without treating its magnitude
as an exact source. When a mixed sum overflows, the check compares the remaining
moles with the room left after the refill if representable, then keeps the
incoming charge as a strict lower bound. Fresh and continuing integrations
enforce the same receiver bound. `molar_exchange` includes independent mixing
oracles, actual transport after refilling, separate isotope-named species,
mirrored faces, shared-role ambiguity across faces, distinct opposite receiver
roles, domain-edge acceptance, combined-domain refusal, legacy clean replacement
equivalence, transactional refusals and cumulative budget checks.

The history also supports `change_conditions`, which imposes a new uniform
temperature and sourced interface coefficients while retaining each physical
receiver and its current contents. Both faces of every species must match their
active boundary types. The active constant-D/Gamma declarations must cover the
new temperature and the complete retained concentration envelope.
`change_transport` additionally takes one `MolarTransportPhase` per species:
a new molar mutual-D card, an explicit value within its support, strictly
positive sourced Gamma, and a selection source. It may leave the old temperature
domain only within the replacement cards. Neither operation changes geometry,
material-state identity, profiles, amounts, transfer ledgers, elapsed time or
consumed solver work. The event retains both temperatures, both face maps,
replacement cards when present, and the explicit fixed-geometry premise.
No heat flow or coefficient interpolation is inferred.

The source-derived passive maximum concentration persists across refills and
phase changes. Each retained finite receiver's changed K expands that envelope
by its own old/new K ratio, independently of the other face. New cards must
cover the resulting conservative maximum, not just the instantaneous numerical
profile. Numerical concentrations never become exact measured inputs. This can
refuse a narrower card even if the current numerical maximum would fit it.
The `molar_transport_history` regression target covers integrated-D equivalence,
retained receiver equilibrium, both-face repartitioning, refills, source-only
species, zero-D holds, provenance, transactional refusal and event limits.

The history uses the shared conservative solver at fixed geometry and material
state, with separately declared isothermal, constant-diffusion phases. Every new
finite receiver must fit the active concentration domain. The smallest accepted `max_attempts` is a shared
cap across all species and segments, at most 100,000 attempts; 128 events bound
even zero-duration actions. Refusal returns no changed history. The molar-history
regressions cover split-run continuity, uptake and release, rinse ordering,
wet/rinse/dry conservation, new-charge accounting, positive unreplaced tails,
domain refusals and cumulative budget exhaustion. Results remain Estimated and
unadmitted, without a physical-uncertainty or global numerical-error enclosure.

| Operation | Numerical semantics and bound provenance | Replay scope |
|---|---|---|
| `dsc::Scan::run` | Checked rational heat ledger and fixed-point exponential bounds conditional on the synthetic melt and instrument | Exact, cross-ISA |
| `HazardCard::hazard_per_s` | Checked exact rational interval extrema of nonnegative radius and rate supports | Exact, cross-ISA |
| `isothermal_recharge` | Outward binary64 intervals; upstream `fs_ivl::decay::exp_neg` bounded-series remainder; analytic convolution with an alternating-series remainder near λt=0; no model-discrepancy bound | Same-ISA replay tested; cross-ISA not qualified here |
| `PopulationRecharge::latent_ledger` | Outward interval products and residual over the conditional population capacity; no observed exotherm comparison | Same-ISA replay tested |
| `BoundPcmRecharge::from_budget` | Exact identity/scan binding and checked rational full-transition budget; no evidence authentication | Exact, cross-ISA |
| `BoundPcmRecharge::{isothermal_recharge,prescribed_recharge}` | Existing population enclosures multiplied by the bound melting inventory; exact zero endpoints retained; no thermal-energy or discrepancy bound | Same-ISA numerical replay; cross-ISA not qualified here |
| `pcm_coupled::coupled_recharge` | Binary64 implicit latent-release root, analytic constant-mean-power heat update and local step-doubling estimates; explicit step/cumulative energy tolerances; no physical uncertainty or global error enclosure | Same-ISA controls; cross-ISA replay unqualified |
| `pcm_coupled::coupled_recharge_finite_bath` | Two-capacity analytic mean-power thermal update, compensated receiver temperature change, shared population/growth error control and independent specimen/receiver/joint energy audits; local estimates only | Same-ISA controls; cross-ISA replay unqualified |

The small-argument convolution uses the alternating series
`x/2 - x²/6 + x³/24 - ...` through degree 12 for 0≤x<1/4. Its next positive
term bounds the remainder. Elementary attenuation is consumed from the pinned
upstream implementation; no local exponential implementation or libm error
assumption is used. Tests cover GF-60 volume and surface results, independent
convolution quadrature, interval corners, 256 seeded monotonicity/split cases,
wrong hazard-scaling direction, finite-growth time scaling, zero-rate tails,
held-out scalar failures, state ambiguity, stale domains and thermal refusals.

## Prescribed multi-stage recharge

`pcm_history::prescribed_recharge` extends the §16.8 / BD-400.03–.06 diagnostic
to a bounded chronological sequence of piecewise-isothermal holds. It carries
both surviving capsules and all previously nucleated growth cohorts across
stage boundaries. Only the initial condition is fully remelted; a later stage
is never treated as a fresh cycle. The population, every per-stage source card,
temperature, duration, thermal declaration and class state remain in the result.
Each stage end reports exact cumulative integrated hazard, per-class survival,
crystallization and uncrystallized tail, and capacity-weighted population means.
Optional latent ledgers use the original population capacity at every stage.

For a class, the cumulative hazard is the checked exact rational sum
`H(t) = Σ λ_j Δt_j`; survival is `exp(-H(t))`, evaluated with the same upstream
bounded-series attenuation as the isothermal kernel. A fixed linear growth
duration τ is integrated analytically over every earlier segment. Each segment
is split at `t-τ`: mature nucleation contributes its full survival loss, while
recent nucleation contributes the stable early-growth integral plus the growth
accumulated since that segment ended. Thus earlier nuclei continue growing even
when a later segment's nucleation hazard is zero. Histories with identical final
cumulative hazard can have different recovered fractions when their nucleation
order differs. Increasing every hazard advances first nucleation stochastically;
all lower rates with the largest τ and all upper rates with the smallest τ give
full-support crystallization extrema. Shared radius and growth uncertainty are
preserved conservatively, with no independent resampling at stage boundaries.

Every segment has exactly the population's named class cards, its own full
temperature/radius validity domains, and a sourced thermal-reduction declaration
for the same driving-temperature location as the population. Both population
and segment hold domains cover the entire cumulative elapsed interval of that
segment. Thermal ratio bounds must satisfy their declared tolerances, including
the prescribed boundary transitions; these remain caller declarations without
an empirical admission grant. No temperature interpolation, temperature feedback,
remelting, leakage, phase-path inference or local enthalpy solver is introduced.
By default each stage must retain its class's population growth law and source.
`HistoryKinetics::with_stage_linear_growth` allows a sourced full-growth
duration specific to a stage's declared temperature domain. Each nucleus
accumulates fractional progress as the integral of dt/τ over its remaining
history, capped at one. A backward pass splits each birth stage at the time
where the later stages' progress would complete that cohort. This keeps the
analytic enclosure, including for stages with zero new nucleation. All lower
hazards and slower growth give the lower enclosure, with the reverse corner
giving the upper enclosure. Changing between instantaneous and finite growth
remains outside this model.

Durations are positive sourced point values. Uncertain durations are refused
because they need a joint boundary-uncertainty treatment. There are at most 64
stages and 4096 class-stage cells; the latter also bounds the quadratic carried
cohort work. Missing/extra/duplicate class cards, repeated stage labels, implicit growth
law changes, unsupported thermal locations, unsupported full-domain queries and
resource excess return typed refusals. Checked rational overflow returns
`FCHEM-NUM-OVERFLOW`. Evaluation is all-or-nothing: no successful partial trace
is returned after a later unsupported stage.

Run the native, memory-safe illustrative history journey with
`cargo run --locked --manifest-path annex/Cargo.toml -p fchem-rung-meso --example recharge_history --`.
Its default is a 60 s warm stage followed by a 60 s cool stage, with different
declared hazards and a fixed 90 s growth duration. Repeated
`--stage LABEL EXACT_SECONDS TEMP_LO_K TEMP_HI_K RATE_LO_PER_S RATE_HI_PER_S SOURCE`
options replace those defaults in chronological order. A stage-specific
`--stage-growth LABEL SECONDS_LO SECONDS_HI SOURCE` supplies a local growth
duration while retaining progress of all earlier nuclei. `--instantaneous`,
`--surface`, `--growth-seconds LO HI SOURCE` and
`--latent-capacity-j LO HI SOURCE` expose the assumptions explicitly. The journey
uses the same two synthetic size classes as the single-hold control. Every
parameter stays illustrative; the typed library supports other sourced class
populations and individual stage cards. Success, help and typed refusals each
produce one bounded JSON line, with per-stage cards and traces retained.

The integration uses outward binary64 intervals with analytic segment splitting
and the existing near-zero alternating-series remainder; it has no numerical
time-step error or assumed libm exponential error budget. Same-ISA replay is
tested; cross-ISA qualification and model-discrepancy bounds remain open. Tests
cover one-stage agreement, constant-stage splitting invariance, cumulative
survival without reset, order-dependent growth, zero-rate growth continuation,
independent piecewise convolution quadrature, rate/radius/shared-growth corners,
hazard scaling on the same history, source and latent-budget preservation,
unsupported histories and bounded CLI dispatch. Numerical results remain
Estimated/unadmitted; physical recharge claims remain Indeterminate. Integrity,
retained-core reservoirs, cycle correlations and scalar/spatial admission are
not identified. Full BD-400 acceptance gates and general coupled thermal/history
integration remain open.

## Coupled population and specimen-temperature subset

`pcm_coupled::coupled_recharge` stages the common-temperature,
instantaneous and finite linear-growth subset of §16.8 / FW-29.05–.06. A `CoupledPopulation`
retains original `CapsuleClass` identities, sourced point radii and rate cards,
exact crystallization-energy shares, a separate full-specimen crystallization
exotherm and the whole specimen's sensible heat capacity. Class shares sum
exactly to one; inert shell and matrix belong in sensible capacity. The exotherm
is not inferred from a melting DSC card or `BoundPcmRecharge`.

The explicit class law is
`lambda_p(T) = lambda_p(T_ref) exp(-(T-T_ref)/theta_p)`, with positive sourced
`theta_p` and full temperature/radius applicability domains. Survival follows
`dS_p/dt = -lambda_p(T) S_p`; instantaneous growth gives `X_p = 1-S_p`.
For a sourced linear growth duration `tau_p`, every cohort grows by
`min(age/tau_p, 1)`. An optional `ExponentialGrowthClock` uses age in seconds
at the reference growth speed: `du/dt = exp(-(T_specimen-T_ref)/theta_g)`.
Growth has an independently sourced reference temperature and positive scale.
The law must cover the whole common-temperature body domain. The solver freezes
the clock speed at its implicit thermal midpoint, transforms cohort duration and
birth density into clock time, and carries the unfinished distribution through
all subsequent steps. Step doubling checks the clock path and nucleation history
as well as endpoint fractions and heat. These are local numerical diagnostics.
Each stage reports cumulative `effective_growth_time_s` per finite-growth class.
This is the integrated specimen-temperature growth clock in equivalent seconds
at the growth reference. Fixed growth returns physical elapsed seconds, and the
instantaneous case returns null. A class with exactly zero hazard after the
initial complete remelt keeps its full uncrystallized inventory and contributes
zero heat. Its optional temperature-dependent clock stays unevaluated and is
reported as null. For an active class, the local progress discrepancy is bounded
by the nucleated population it can affect. Only accepted thermal steps advance
the reported exposure; the fraction tolerance governs physical fractions.
Survival, growing-capsule number fraction, unfinished material
inside those capsules, and actual crystallized fraction remain distinct.
The common temperature obeys
`C dT/dt = G(T_b-T) + sum(Q_p dX_p/dt)`.
Chronological stages change only bath temperature and conductance. They retain
temperature, integrated hazard, unfinished growth cohorts, class sources and
every original energy share.

Construction requires a sourced internal-relaxation premise below its declared
limit and a complete body domain strictly below the melting onset. The whole
domain lies in each hazard card, and bath/current temperatures must fit. The
specimen must also provably stay inside for the rest of the stage, by one of two
bounds. Either all the remaining heat at once fits, or, at the upper end of the
domain, the surroundings take up at least as much heat as the capsules can still
release there. The rates fall with temperature and the unfinished part only
shrinks, so the temperature then cannot cross that end. With finite growth every
unfinished capsule counts as growing, which is coarse and can refuse a specimen
that would have stayed inside. No law is evaluated outside the domain, and a
trial step that would end outside is repeated with half the length. That the
domain ends below melting is an explicit model premise, not a validated
interface-resistance reduction. Prescribed-history
thermal guards remain unchanged. Interval-valued inputs, undeclared temperature-dependent
growth laws, remelting, appreciable internal resistance and undeclared state changes are not
silently reduced to supported inputs.

Each step solves a monotone bracketed latent-release equation, evaluates hazards
at the analytic midpoint temperature, and uses stable incremental crystallization
from integrated hazard. Finite-growth cohorts use exact exponential birth
integrals under each frozen midpoint hazard, retaining old-cohort heat release
even when later nucleation is suppressed. While an entire block is still growing,
its mass and first birth-time moment suffice. An advance of Δ in the class clock
releases mass × Δ/τ. At the new oldest age a, the pending fraction is
mass × (1 − a/τ) plus the integral of birth offset divided by τ against the
birth measure. The clock can run at different speeds on different trials.
The solver preserves every interval and its depth, opens the block before a cut,
and integrates the matured prefix and retained remainder separately. It charges
each block visit, each interval integrated to form a block or upon opening it,
and each individual interval visit. Every interval counts against the storage
limit, including those in a block. Only mature cohorts are pruned. Growth
continues across bath boundaries. Boundary heat is independently integrated. The step and
cumulative sensible/latent/boundary energy residuals must meet an explicit
tolerance. Instantaneous-only populations use full-step versus two-half-step
differences divided by three to estimate local temperature and class errors.
Finite-growth populations use unscaled differences, including growing and
pending fractions, because maturation fronts need not have a smooth local
error expansion. They also bound the discrepancy of the newly retained
survival histories analytically over each half-step; endpoint agreement alone
cannot establish an accurate distribution of future growth. Accepted states
use the two half steps. The inner scalar solve respects all three tolerances. These are numerical
estimates, not global error bounds or physical uncertainty enclosures. Work is
bounded to 20,000,000 evaluations, 131,072 unfinished cohorts, 256 classes and 64 stages; unresolved precision,
overflow or exhausted work refuses without returning partial success.

The `coupled_recharge` example and `fchem meso coupled-recharge` take all material, class, thermal-history and
numerical declarations explicitly. Its single JSON record retains sources,
per-class survival, growing-capsule/material fractions and energy tails, per-stage temperatures, cumulative heat and
diagnostics, with `model_status: Estimated`, `admitted: false` and no grants.
See the [runnable guide](../../docs/implementation/COUPLED_RECHARGE.md).

`pcm_coupled` tests the 0.6321/0.5713/0.3199 recalescence controls against independent
quadrature, Newton cooling, second-order convergence, chronological memory,
class/permutation/mass invariants, stable small and late tails, energy closure
and typed domain/work refusals. `coupled_recharge_cli` exercises required inputs,
source preservation and escaping, mixed sourced growth laws, unsupported states and bounded dispatch.
Finite-growth controls also compare the constant-hazard convolution against the
existing isothermal kernel, early feedback against independent RK4, second-order
refinement, carried growth at bath changes, and stable tiny crystal/late tails.
The retained-history control plants a zero-exotherm Newton-cooling case whose
endpoint fractions agree while its within-step survival history exceeds the
requested tolerance, then checks refusal and successful refinement separately.
Full internal thermal states, general growth-rate curves, empirical calibration and
the complete FW-29/G-RUNG-61 admission gates remain open.

## Finite-capacity receiver during recharge

`pcm_coupled::coupled_recharge_finite_bath` couples the existing
common-temperature population to one well-mixed, finite-capacity receiver.
The original specimen, class exotherms, growth cohorts and temperature-dependent
growth clocks remain the same. A sourced `FiniteBath` declares a positive
point sensible heat capacity, initial temperature, its temperature domain and a
constant-capacity/mixing premise. Each `FiniteBathStage` declares only elapsed
contact time and nonnegative conductance. The receiver temperature persists
across all stages; zero conductance detaches it without resetting either body.
There is no implicit thermostat, ambient heat leak, receiver replacement,
evaporation, mixing of material, or phase change of the receiver.

For specimen capacity Cs, receiver capacity Cb and the existing crystallization
power q, the model is:

```text
Cs dTs/dt = G (Tb - Ts) + q
Cb dTb/dt = G (Ts - Tb)
```

Each trial treats its computed latent release as a constant mean power, as in
the prescribed-bath member. The weighted mean temperature gains Q/(Cs+Cb), while
the difference relaxes at G(1/Cs+1/Cb). This supplies an analytical two-capacity
thermal update inside the existing implicit midpoint nucleation/growth solve.
Stable small-argument series retain receiver heating when 1-phi would round to
zero. Capacity ratios avoid forming an overflowing Cs+Cb. Unsupported floating
scales or an exhausted solve return a typed refusal, never a clipped trajectory.

Both temperatures enter local full-step/two-half-step error control. The shared
fraction, retained-cohort and growth-clock error checks remain in force.
Specimen, receiver and joint energy ledgers must all satisfy the declared
energy tolerance at every step and cumulatively. Interface heat is integrated
independently of both temperature increments. A compensated receiver temperature
change is retained relative to its original temperature, so a large Cb does
not erase a small but energetically significant change when its absolute kelvin
value rounds. The report exposes that change, receiver sensible energy, separate
receiver residual and joint residual alongside the unchanged specimen ledger.

The initial receiver temperature must fit the original specimen temperature
domain even for a detached first stage, matching the prescribed-bath entry
check. The specimen keeps its two temperature bounds. The heat loss is taken at
the warmest temperature that the receiver can reach.
The receiver's complete path is bounded using its initial temperature and the
joint thermal mean: its interior temperature extrema require Ts=Tb, and that
mean increases only by the declared nonnegative crystallization heat. Its own
temperature-domain check therefore covers trial trajectories rather than endpoint
samples alone. Receiver limits are subtracted from its initial temperature as
exact rationals before conversion and checked against the retained temperature
change; sub-ulp physical changes cannot be hidden by rounded absolute kelvin
values. The original sub-melting, internal-relaxation and input-support
requirements stay in force.

At most 64 uniquely named intervals share one numerical-work and cohort budget.
A later refusal returns no partial success. The result retains the population,
receiver, contact declarations and controls. It is a selected, conditional
`Estimated` calculation with no admission or grants. It provides neither a
propagated physical-uncertainty enclosure nor a global numerical error bound,
and it does not close FW-29 or the full G-RUNG-61 gates.

`tests/pcm_heat_loss.rs` checks the bound by the heat loss on both of its sides,
for a fixed bath and for a receiver, against a separate integration.
`tests/pcm_finite_bath.rs` contains independent two-body Newton and RK4
controls, finite-versus-prescribed-bath recharge, the large-capacity limit with
a retained sub-ulp temperature change and exact narrow-domain guards, weak-contact
latent heating, exact
detachment, carried finite growth and clocks, extensive scaling, domain/source
refusals and a work budget shared across intervals. The native
`finite_bath_recharge` example accepts the complete sourced population and
finite receiver declarations and reports one JSON result.

## Recipe-bound coupled thermal and melting inventory

`pcm_coupled_inventory::PcmRecipeThermalInventory` binds two separate
`PcmLatentBudget` branches to one exact formulation, capsule stream and physical
batch. The melting and crystallization records retain their own revision, core,
scan rate, cycle and history. Original gas/composition/property supports survive
beside the explicitly sourced `CoupledRecipePoint`; no nominal is chosen
implicitly. A different gas model, capsule, recipe, scan or out-of-support
selection refuses.

The selected crystallization exotherm is conserved core mass times the selected
crystallization DSC heat. The sensible heat capacity is selected final article
mass times sourced sensible specific capacity, under a whole-article,
constant-capacity premise. Both are `QuantityInput::derived`; a bound population
must carry these exact inputs, so unrelated or stale typed totals cannot shadow
the recipe. The later capacity projection uses the original melting DSC range
unless `from_melting_segment` selects one sourced coordinate. That constructor
uses the same coordinate for gas loss, core share and melting heat before
computing any capacity. It retains both endpoints, the coordinate and source
beside the original card and budget. Cooling still uses its own DSC selection.
The thermal trajectory is conditional on its explicit physical selection; the
original uncertain inputs are not claimed to have been propagated through it.

Class melting shares are a separate exact allocation over the complete original
coupled class set. They sum to one and have their own transfer premise. Each
bath-stage trace supplies actual crystallized and complete uncrystallized
fractions, including unfinished material in growing capsules. Their separately
weighted projections report available/unrecharged melting capacity in J and
J/g final article. The melting reference remains a common factor in the
capacity residual; displayed marginal intervals are not independent states.
These intervals retain melting DSC support and arithmetic rounding conditional
on numerical fractions, not global trajectory or physical error bounds.

`recipe_coupled_recharge` composes the shared authored foam/recipe and coupled
parsers. Both commands accept
`--growth-clock NAME TREF_LO_K TREF_HI_K KIND SOURCE THETA_LO_K THETA_HI_K KIND SOURCE ASSUMPTION`
for a finite-growth class. Each quantity must be a sourced point. The full JSON
record retains the separate growth and hazard parameters. The recipe path requires both DSC branches, an explicit physical selection, all
class allocations and all thermal/numerical inputs. Shadow energy/capacity
flags refuse. Use one of `--physical-point`, `--thermal-point` with a selected
foam composition, or `--segment-point` with a foam `--joint-latent-segment`.
Competing selections and independent melting points refuse. The JSON report
retains the complete recipe, binding, both DSC cards, original supports,
selected masses, derived thermal inputs, all growth declarations, thermal
traces and next-melt capacities. Source authenticity, phase identity, integrity
and cycling durability remain unestablished; status is Estimated/unadmitted
with no grants. `fchem meso foam-coupled-recharge` takes the same arguments and gives the same record, but it does not read
standard input.

`pcm_coupled_inventory` checks independent mass arithmetic, unequal branch
energies and class shares, no-feedback nucleation, batch scaling, complete
allocation, identity/domain and shadow-input refusals. The authored
`recipe_coupled_recharge_cli` control includes finite growth and independently
checks the unrecharged capacity against a survival-only mutation, shared-input
closure, source escaping and actual recipe loading. The native documented
command is [recipe coupled recharge](../../docs/implementation/RECIPE_COUPLED_RECHARGE.md).
This advances the conditional §16.8 integration without claiming the full
BD-400/FW-29/G-RUNG-61 acceptance gates.

## Recipe-bound PCM recharge inventory

`pcm_inventory::BoundPcmRecharge` connects the conserved foam-core inventory in
`fchem_formulation::PcmLatentBudget` to the isothermal and chronological population
kernels. Its `PopulationMaterialBinding` names the exact formulation, capsule
slot and complete capsule ingredient identity (ordered core, shell and core-share
support), the reference DSC record/revision and all scan axes, the queried
recharge cycle, specimen state and an explicit transfer assumption. A mismatch
refuses before any result is emitted. The complete bound PU balance, gas support,
joint composition, melting card, population and binding remain available through
the returned object; no derived capacity is relabelled a measured input.

The reference must be a **melting** DSC card. Multiplying its full-transition
budget by the population's recovered fraction gives conditional available
melting capacity in total joules and joules per gram of final article after CO2
loss. These are capacities for a later complete melt under the reference protocol,
not a heat-release trace, crystallization exotherm, cooling power or duration.
The uncrystallized fraction is reported as unrecharged melting capacity, retaining
the slow and zero-hazard tails. The capacity-balance residual is bookkeeping only:
it is not sensible-plus-latent closure against observed DSC heat flow.

Full-transition capacity retains exact rational endpoints. Applying the numerical
recharge fractions uses the existing outward conversion and interval arithmetic.
Zero recovered fraction gives exactly zero available capacity. Total capacity
does not change when only escaped CO2 changes; the final-article normalization
does. Uniform batch scaling changes total joules while preserving recipe identity
and joules per final gram. Displays are projections of the original joint support,
not independent parameters that may be selected and recombined arbitrarily.

`prescribed_recharge` returns one capacity record for each chronological trace.
Every record uses the same original core inventory and reference melting budget;
stages do not reset survival, growth cohorts or capacity. Transfer across reference
and recharge cycles remains an explicit assumption, not evidence of durability.
No leakage, shell-integrity observation, scalar/spatial admission, new thermal
feedback model or grant is inferred. Results are Estimated and unadmitted.

Run the connected native synthetic control with:

```sh
cargo run --manifest-path annex/Cargo.toml --locked -p fchem-rung-meso \
  --example j0_foam_recharge -- --time 600
```

The control builds a 100 g recipe, compiles its PU and CO2 support, binds 30 g of
capsules with a core share of [0.7, 0.8], and applies a synthetic melting-card
range of [180, 190] J/g core to the two-size population. The reference budget is
exactly [3780, 4560] J before the recovered fraction is applied. `--batch-scale`,
`--retained-co2`, `--enthalpy-j-g-core`, `--growth-seconds` and `--surface` expose
the assumptions; `--help` describes their exact-value syntax. Temperature is an
ideal prescribed 295 K control with temperature-independent hazard within the
declared band, not a claim that a real high-loading foam has negligible feedback.
Its DSC record explicitly identifies a synthetic API fixture, `measured_data`
is false, and no physical acquisition is implied. One-line JSON retains all
input sources, full identities, reference and queried cycles, per-class traces,
mass bases and both available/unrecharged capacities. Refusals exit 2.

Verification covers the independent mass-budget and exponential-population
oracles, zero and long holds, finite growth, zero-hazard tails, class splitting,
batch scaling, gas-loss normalization, history splitting without resets,
material/record/scan mismatch refusals, crystallization-branch refusal, source
preservation and bounded native CLI dispatch. The new operations inherit the
population kernels' same-ISA numerical replay scope; neither cross-ISA qualification
nor full BD-145, BD-169 or BD-400 scientific admission is asserted.

### User-recipe chronological recharge

`recipe_foam_recharge` accepts the shared strict recipe/PU/foam grammar after `--foam`, retaining the original
`FoamGasSupport`, full `CoreDscCard`, recipe report and route identity. It constructs `PcmLatentBudget` from that
conserved inventory and binds explicit classes through `BoundPcmRecharge::from_budget`; no scalar capacity override
or fixture kinetics enter this path. The complete expected capsule identity, queried cycle, specimen state and
transfer assumption are explicit inputs. A mismatched capsule, core or melting scan refuses.

Exact positive class shares partition the full melting capacity and sum to one; they are not capsule-number
fractions. Each class requires a sourced radius and a default finite-growth law or explicit instantaneous-growth
approximation. A finite-growth class accepts a local rate through
`--stage-growth-linear STAGE CLASS SECONDS_LO SECONDS_HI KIND SOURCE TEMP_LO_K TEMP_HI_K`. Each override
applies to the named stage and class, covers its entire temperature support and retains its own source in the report. Every chronological stage requires one sourced hazard card per class, with all volume, surface and
nucleant contributions declared, including zero contributions. The thermal-reduction envelope and its sourced
feedback/relaxation bounds cover the entire history and its transitions. Existing bounded history kernels enforce
stage timing, applicability domains and work limits, and carry growing cohorts across stage boundaries.

The JSON report retains the complete foam record, all kinetic cards, per-class survival, stage-end recovered and
uncrystallized fractions, and available/unrecharged capacity in total J and J/g of the final article. CO2 loss changes
the final-article denominator while the original capsule-core inventory remains conserved. Shell and matrix mass do
not become latent capacity. Source declarations are not authenticated observations; all model results remain
Estimated/unadmitted, capsule integrity remains unidentified, and no heat-flow or durability verdict is produced.

Selected composition points and correlated latent segments refuse explicitly rather than dropping their extra
conditioning. `recipe_foam_recharge_cli` exercises actual recipe input, source/identity retention, independent
capacity arithmetic, physical scaling, gas-loss denominators, carried growth, uncertain kinetics, retained tails,
complete declarations and these refusal paths. The [usage guide](../../docs/implementation/RECIPE_RECHARGE.md)
includes the complete synthetic input used for process-level verification.

### Weighed finished articles

For a weighed batch, terminate the same prescribed-history command with
`--weighed-article RECIPE.toml WEIGHING.toml`. Either path may be `-` for
one standard-input document. Use the `fchem.weighing.v1` article record
with feed and calibration sources, a whole-article weighing, a declared
retained capsule slot, and its core-normalized melting DSC transfer.
The population binding names the same capsule identity and specimen state.
Both prescribed and coupled recharge require one capsule stream. Another
slot with a PCM capsule role or a core/shell subassembly rules out a
whole-article result, even if both slots use the same grade. The weighing
record can still give the contribution of a fully retained slot on its own.
Every stage reports available and unrecharged J per article and J per gram
of that finished article. J/g uses the shared calibration projection of
retained core fraction; total J uses corrected core mass. The calculation
preserves input ranges and makes no selection of point-valued thermal inventory.

For example, if 20 indicated g of capsules remain in an 80 indicated g article,
a common zero-offset balance scale from 1 to 2 cancels from the loading ratio.
With a core fraction of 0.7–0.8 and 180–190 J/g-core, the full transition spans
2520–6080 J and 31.5–38 J/g-finished-article. At each hold both capacities
scale by the population's recovered melting fraction. The checkpoint weighing
does not establish core retention, shell integrity or the transfer of a DSC
scan to that hold; the authored declarations remain in the result.

## Nonreacting mobile inventory and diffusion support

`migration::MobileSpeciesInventory` records named, explicitly assumed nonreacting
mass bins already present in a film. Chemical-network sol is constrained by a
shared total; additives and previously entered external migrants remain separate.
Exact rational feasibility and marginal projections retain that shared constraint
and the original declared supports. The chemical-sol fraction uses the declared
film mass and is never relabelled a protocol-dependent extractables fraction.
A scalar positive sol total without bins, an impossible split, a duplicate bin or
an external migrant with no intake face refuses. Every bin retains its fragment
or chemistry assumption, nonreacting premise and diffusion source.

`ConstantDiffusion` reuses `fchem-claim`'s `DiffusionSpec`. This bounded consumer
supports only Fick mutual diffusion in the polymer-fixed frame on a mass per
current-volume basis. Its constant coefficient has sourced nonnegative support
over exactly T, c and state. Self/tracer, Maxwell–Stefan, Onsager, unmatched frames
and bases, unsupported dependence axes and bare commanded D values refuse.
Query support must cover the complete concentration depletion region, temperature
and state; no unit match substitutes for a physical conversion or an admission.

`FixedDomain` declares positive J(0), a J(t) support containing that initial state
and an allowed swelling bound. It computes max |1 − J(0)/J(t)| exactly and refuses
beyond the bound. This reported dilution error is a required approximation-error
floor, not a certificate for all transport discrepancy. `MassLedger` separately
records exact, sourced transfers for a selected nonreacting bin across bulk,
surface, wipe, counterface, external medium and vapour. Failed or overdrawn
transfers leave the ledger unchanged. It is not a molar reaction ledger.

`migration_inventory` and `migration_semantics` exercise coupled mass constraints,
all six reservoirs, transfer atomicity including arithmetic refusal, source and
identity preservation, diffusion-kind/domain rejection, and the exact 1/3 and
1/2 swelling controls. Rational bookkeeping is deterministic; physical declarations
remain unverified and unadmitted. This implements bounded parts of BD-353 without
closing its admission, diffusion-conversion, reaction or general transport gates.

### Global phase stability of a feed

`migration::phase_tpd::phase_stability` decides whether a binary or ternary
Flory-Huggins feed lowers its mixing energy by splitting. It covers the whole
composition simplex with at most 8,192 boxes and returns one of three outcomes:
a trial phase whose tangent-plane distance `fchem_elements` encloses below zero,
a proof that no composition lies below the feed's tangent plane, or
`FCHEM-CLM-BOUND-UNPROVEN`. Segment counts and interactions may be ranges; a
verdict then holds for every value in them. The search is untrusted for a split:
`tangent_plane_distance` re-proves the trial phase alone. A stability verdict
rests on the box bounds in this module.

The local curvature at the feed is reported beside the verdict. A feed between
the binodal and the spinodal is locally convex and still splits. Inside the
spinodal, `require_downhill_transport` refuses
`FCHEM-RUNG-SPINODAL-UNREGULARIZED`. At a critical point or on the binodal the
distance touches zero, no proof exists, and the search refuses.

`migration::coexistence::coexisting_phases` encloses the two phases that a binary
feed forms, and the part of the volume in each. The compositions that split are
one open interval, because the curvature of the mixing energy is convex in the
composition. So a composition proved stable and one proved to split enclose each
end of it. The bounds are about one part in 16,000 wide for exact inputs and
cover every blend in a declared range. A phase with less than `2^-60` of a
component has the lower bound zero. The trial composition of a split is not one
of these phases. This binary routine cannot supply the phases of a ternary blend.
`coexistence` checks the bounds, the shares and the balance of the feed against
common tangents solved in 60 digits outside this repository's code.

For one solvent and free chains of one chemistry, `migration::solution::Solution`
takes a calibrated distribution, segment sizes, polymer fraction and common χ.
`stability` checks all redistributions of the positive slices against the feed
tangent. `separation_limit` brackets the first loss of stability as χ increases.
At a single χ, `phases` follows a strict split witness with a two-variable
common-tangent solve. It returns amounts only if a supporting plane excludes all
additional phases. See [the balance and proof](../../docs/implementation/CHAIN_FRACTIONATION.md)
and [the stability and limit checks](../../docs/implementation/POLYMER_SOLUTION.md).
The tests in `solution_phases` compare with independent chemical-potential roots,
binary coexistence and component balances. All these model results are `Estimated`.

`phase_tpd` checks the verdicts against the closed-form binodal of a symmetric binary,
the exact first-order threshold `4 ln 2` of a symmetric ternary, and 50-digit
values of the defining expression. Every result is `Estimated` and unadmitted:
Flory-Huggins and the supplied interactions may not describe a real blend.

```bash
cargo run --locked --manifest-path annex/Cargo.toml -p fchem-rung-meso --example phase_stability -- \
  --segments 1000 1 4 --chi 0.3 0.3 0.9 --feed 0.4 0.2 0.4 --source "illustrative values"
```

### Heat that one foam layer takes up from skin

`touch::Layer::after` follows the enthalpy of one layer that touches skin of constant temperature through a contact
resistance. The back is insulated. The heat of fusion is spread evenly between onset and end of melting, without delay, and
both may be the same temperature. The conductivity and the heat capacity do not change on melting. Explicit steps move heat
between cells, and the time step is 0.3 of the square of the cell size over the diffusivity. Only the depth that heat can
reach is divided into cells: eight times `sqrt(diffusivity · time)`.

Cells are halved from that whole depth down to a 1024th until the stated error is below 0.1 % of the heat, or until the next
cells would take more than 10^8 updates. The error is then larger. If three cell sizes already take too many updates, the
result is `None`. The arithmetic is `+ − × ÷` and `sqrt` on `f64`.

The stated error has two parts. One is twice the last change between two cell sizes, and at least half of the change before.
The other counts melted layers that every size has missed: the heat of fusion of one cell, times the share that melts at the
temperature of the surface, divided by the square root of the number of melted cells, and at most half of it. For a layer
that has warmed through, the other part is 0.01 % of the heat. Heat flow and surface temperature are means over the last
tenth of the time, and cells are halved until the heat at its beginning is known as well as that at its end.

`tests/touch.rs` compares the heat with the closed formula for a half-space behind a resistance, with that for perfect
contact, with Neumann's solutions for a sharp front that melts into a solid at its melting point and into a colder one, and
with the implicit solver of `docs/delivery/BD-554/slab.py`
for three foams of FW-77 at 1 and 30 minutes. The stated error covers the difference in every case. Every result is
`Estimated` and unadmitted: no measured foam has been compared.

## Species-resolved sink accumulation

`migration::accumulate` evaluates `M_i/A = 2 c_i0 sqrt(D_i t / pi)` for a
homogeneous film with one perfect absorbing face. Geometry, temperature, state,
sink face, Fourier cutoff and fixed-domain kinematics are explicit inputs. The
cutoff is a caller premise rather than a certified finite-film truncation error.
Exact rational Fourier support is checked before outward numerical evaluation.
The full depletion interval `[0, c_i0]` must lie in the sourced diffusion domain;
exactly matching rational support edges are accepted without widening that
domain. Negative time, an unsupported cutoff or release beyond the available
mass refuses. Zero time and zero D give exactly zero transferred mass.

Chemical-bin masses form a box intersected with the declared shared-total
interval. Positive linear accumulation objectives attain extrema by filling
available capacities in coefficient order. The implementation uses exact
rational allocations with outward coefficient endpoints and interval sums;
additives are independent. Remaining bulk is optimized with `1 - f` directly.
Per-bin bulk and sink intervals share the same mass and transfer fraction, and
must not be recombined as independent data. An unresolved inventory yields its
extremal range and an extract GPC/LC-MS action; `point_accumulation` refuses it.

The `migration` example exposes this calculation as bounded CLI inputs and one
`fchem.migration.v1` JSON record. It retains all premises, input supports and
sources, chemical-total coupling, per-bin results, numerical enclosures and the
separate swelling error. Source documents remain unverified; no product,
extractables, tack or lifetime authority is inferred.

`migration_accumulation` and `migration_cli` verify GF-52's ratio 0.55 over early
times, absolute analytical controls, identical-bin splitting, constrained extrema,
256 seeded admissible allocations, zero limits and the domain/refusal paths.
Square roots and interval reductions inherit the same-ISA numerical replay scope;
cross-ISA qualification and full G-RUNG-51/52 admission remain open. No general-purpose
PDE solver, partitioning, reactions, evaporation, moving-domain evolution or self-D
conversion is claimed.

### Finite-slab depletion

`SinkExperiment::finite_slab` (or `SinkExperiment::with_model` with
`SinkModel::FiniteSlab`) selects the constant-D finite-film solution with a
uniform initial concentration, an absorbing selected face and a sealed opposite
face. The existing `SinkExperiment::new` keeps the early-time approximation and
its required cutoff. `max_fourier_number()` returns the optional imposed cutoff;
finite-slab experiments have none. `AccumulationResult::max_fourier_number()`
still reports the actual largest Fourier support encountered across species.

For `q = D t / L²`, the retained fraction is
`S(q) = (8/pi²) sum[n>=0] exp(-(2n+1)² pi² q/4)/(2n+1)²`, and released fraction
is `1-S(q)`. The plane-sheet solution and sealed-face interpretation are also
documented in the [PolyKin diffusion reference](https://hugomvale.github.io/polykin/reference/hmt/diffusion/uptake_constc_sheet/),
which cites Crank, *The Mathematics of Diffusion* (1975), p. 48. This kernel is
independently implemented with the pinned FrankenSim interval operations; it
does not depend on PolyKin or import a numerical implementation from it.

The positive eigenfunction series encloses its omitted tail by the first omitted
exponential, since the remaining positive coefficients sum to at most one.
At `q >= 1/64`, the sum stops when that bound is at most `1e-18`, with a hard
64-term limit. The omitted tail is included in the result, not discarded as a
tolerance. At smaller positive q, the alternating image representation bounds
release between `F0 - 2 F0 exp(-1/q)` and `F0`, where `F0 = 2 sqrt(q/pi)`.
This avoids cancellation at short times. At long times retention comes directly
from the series, preserving positive remaining mass even when release rounds
close to one. Zero time or zero diffusivity gives exactly zero release.

Monotonicity in q encloses the full diffusion support, including an immobile
endpoint. The same inventory optimization retains chemical-sol total constraints,
independent additives, unresolved-bin assay recommendations and the exact
full-depletion-domain checks. Numerical intersections with `[0,1]` use the
finite-slab solution's analytic range; the early-time formula is never capped to
manufacture depletion. Fixed-domain swelling error is still reported separately.

Both `migration` and `j0_network_migration` accept `--model finite-slab`.
The former rejects an accompanying `--max-fourier-number` instead of ignoring
that early-time-only declaration. JSON retains the selected law and numerical
method; scientific status remains Estimated and unadmitted. These models supply
neither a finite surface-reservoir capacity nor partition coefficients.

`migration_finite_slab` checks independent high-precision image-series controls,
the short-time limit and crossover, late-time retained tails, zero and uncertain
D, mass closure, shared-total extrema, bin splitting and geometry/time scaling.
The CLI suites exercise explicit model selection, the full recipe-to-network-to-
transport path, contradictory options and unchanged physical-domain refusals.

### Inverting a humidity step

`migration::uptake::Step::summarize` checks the largest possible magnitude of every late secant by
exact rational arithmetic. `fit_constant_fick` additionally requires an independent equilibrium mass range
and reuses the finite-slab deficit with one or two exposed faces. All observations share the same initial
and final masses. A positive result encloses every feasible rate and gives two explicit witnesses near the
limits. The [inverse bounds](../../docs/implementation/FILM_UPTAKE.md) and the `uptake` tests cover
contradictory joint histories, the two face conventions and unresolved fast or slow rates. The result is
conditional on water alone changing the mass in a fixed film. It supplies no thermodynamic factor or
transport parameter to another model.

## Recipe-bound network to mobile inventory

`migration::NetworkMobileInventory::from_network` consumes a retained
`BoundNetwork` and its matching `NetworkSolution`. Every generated precursor
population, including participating water and populations with zero sol, needs
an explicit `NetworkMobileAssignment`. Each assignment names a transport bin,
sourced mutual-D support, a fragment/chemistry approximation and a nonreacting
premise. A precursor's mass attribution in a soluble cluster is not identified
as an independent diffusing molecule by this adapter.

Network sol shares are multiplied by the participating precursor mass in kg,
with outward enclosure; the film reference mass is a separate exact input.
Both the network binding and full conversion support are retained. Exact
binary64 endpoint conversion carries the numerical enclosure into rational mass
support, with checked representation limits and physical precursor-mass caps.
Exactly absent sol stays exactly absent; positive tiny masses are never rounded
to zero. The box-plus-total inventory is explicitly an outer relaxation of the
network's correlated conversion support, and no midpoint is selected.

Declared additive/external bins remain separate from chemical sol. They are
independent declarations, not automatically identified with excluded recipe
slots. Conserved participating mass, including gel, plus the maximum declared
supplemental mass must fit the film. A smaller aliquot requires a correspondingly
scaled original binding; changing only the film denominator refuses. Mismatched
solutions, missing/extra assignments, reused bin identifiers and chemical-sol
supplements also refuse.

`migration_network` verifies the original participating versus whole-film mass
bases, identity and source retention, interval propagation, assignment/closure
refusals and a complete recipe-to-sink path. Private adapter tests exercise exact
binary endpoint limits and physical cap intersection. Upstream network recursion
regressions retain an exact zero-sol perfect network while preserving positive
inert sol down to the declared small-mass control. These are conditional kernel
checks, not fragment-distribution or migration admission evidence.

The `j0_network_migration` example exercises the complete strict coating recipe,
PU binding, conversion support [0.95, 1], explicit precursor transport bins and
sink calculation. Its JSON retains the full original recipe report and all
load-bearing declarations. `--batch-scale` changes exact gram commands, recompiles
the from-index dose and scales exposed area, preserving normalized formulation
identity; `--time` changes the transport query. The route is retained but not
executed, and excluded solvent/catalyst mobility is explicitly outside this
synthetic control. Its tests cover identities, mass and area scaling, time
dependence, exact-zero transfer, bounded input and model-domain refusals.

### User-recipe network and migration

`recipe_network_migration` composes the shared strict recipe/PU parser, shared network declarations,
`compile_bound_network`, `solve`, `NetworkMobileInventory::from_network` and the existing sink calculation.
It accepts a recipe file or one bounded UTF-8 document on stdin. Original ingredient cards, formulation/candidate
identities, typed process route, selected equivalent-count realization and physical PU batch remain attached.
Conversion is an independent sourced input; recording a route does not execute it. Original property ranges are
retained, but a selected equivalent realization does not propagate the full property-box uncertainty.
Uncertain residual moisture likewise requires explicit ingredient attribution, including when selecting its
zero endpoint; an omitted attribution cannot silently choose dry network chemistry.

`--film-basis retained-batch SOURCE` explicitly declares that the entire physical batch remains in the film.
The film reference is the original PU batch in kg, while network sol shares use participating precursor mass.
There is no automatic solvent loss, CO2 escape, drying or aliquot rescaling.

`--film-basis dried-batch SOURCE` declares that the ingredients named by `--evaporated SLOT SOURCE` have left completely
before the film is calculated. Their mass is then neither in the film nor among the excluded slots, and the report lists
it as `physical_binding.evaporated`. The rest of the batch is the film, so its inventory, density and transport equal those
of the same recipe without these ingredients. Only an ingredient outside the network can evaporate; water that reacts
cannot. The batch size is that of the whole batch before the loss. No drying rate or remainder is calculated. For a partial
loss, the recipe has to state what is left, and the batch size has to be that of the film.
Refused: `dried-batch` without `--evaporated`, `--evaporated` with `retained-batch`, and an ingredient that is both
evaporated and part of the film.

Each generated precursor, including
water and zero-sol populations, requires an explicit transport assignment. Recipe slot plus functionality selects
mixed populations without relying on generated indices. Every bin needs typed mutual-D support over the full
queried temperature/concentration/state domain, a fragment-attribution assumption and a nonreacting premise.

Every positive network-excluded physical slot must be accounted for. `--excluded-bin` declares a mobile mass
support in grams bounded above by that slot's retained mass. Any potentially positive remainder requires
`--immobile-remainder` with an explicit source; a fully immobile slot requires that declaration too. The output
retains the exact coupled relationship `retained = mobile + immobile remainder`. Declaring PU chemical inactivity
alone never establishes transport immobility. Excluded-slot mobile bins remain separate from chemical sol.

`fchem migrate recipe` runs the same function. It refuses a film whose batch, area and thickness give less than 10 or more
than 25,000 kg/m³, and a film temperature below 150 K, because a wrong unit is the likeliest cause of either.
The field `film_density` gives this density, batch / (area × thickness), so that a smaller slip can be seen too. It is
arithmetic on the inputs, not a prediction. `fchem migrate recipe-history` reports it as well.

The `fchem.recipe-network-migration.v1` JSON report retains all bindings, sources, network shares, complete film
accounting, constrained mobile inventory and per-bin/total transfer, remaining mobile mass and accumulation per
area. The supported models are the existing early-time and finite-slab perfect-sink members. An underidentified
inventory keeps its bounds and assay recommendation; `--point` refuses it. All model results remain Estimated,
unadmitted and without grants. No moving-domain, influx, reaction, product prediction or tack verdict is inferred.

`recipe_network_migration_cli` checks actual recipe input, physical scale and identity invariance, source retention,
mixed-functionality and water assignments, excluded-slot closure, shared uncertainty and refusal paths. Native
process checks cover equivalent file/stdin payloads, escaped sources, help and typed refusal. The
[usage guide](../../docs/implementation/RECIPE_MIGRATION.md) includes the complete synthetic coating control.

### Declared scission to mobile inventory

`NetworkMobileInventory::from_scission` consumes the existing complete `ScissionSolution`, checks that its original
network input equals the retained `BoundNetwork` input, and uses its surviving network's sol shares in the same
conserved inventory builder as `from_network`. The bridge keeps one authoritative original or damaged network
state. `scission()` exposes the complete declaration and result; `solution()` is the connectivity state used for
transport. After scission, that solution's conversion fields mean occupied-bond probabilities, while the original
chemical conversion remains unchanged in `bound()` and `scission().initial()`.

The source model uniformly and independently deletes initially formed A–B bonds. It creates no new bonds, reaction
products or mass loss and leaves each precursor's physical mass intact. Assignments still cover every original
precursor, and the fragment approximation and sourced diffusivity explicitly apply to the post-scission state.
Both original conversion and scission support remain attached; precursor boxes plus the shared sol total relax
their correlated image without selecting a midpoint or asserting statistical independence of the inputs.

`recipe_network_migration` accepts the paired flags `--scission LOW HIGH KIND SOURCE` and
`--scission-model uniform-independent-ab`. The report distinguishes original conversion, surviving occupancy,
damage support, original gel point and reverse-gel threshold. This is a supplied damage-state sensitivity, with
no service-time law, continuing degradation during transport, hydrolysis kinetics or empirical admission.

Bridge and CLI controls check zero-damage equivalence, the complete-scission mass limit, the independent A3/B3
sol fraction 1/27 at occupied probability 3/4, damage-support enclosure, precursor/film mass and identity retention,
the early-time transport formula, and incorrect-binding or missing-declaration refusals.

## Conservative finite-chain transient

`film_migration::solver` supplies the local finite-volume time integrator for
plan §16.4 and BD-190. Adjacent compartments exchange nonnegative directed rates;
an absorbing receiver remains a compartment in the closed species ledger.
Crank–Nicolson uses an O(N) tridiagonal solve with one refinement for the
rounding of the node balances, compares one full step with two half steps, and
accepts the two-half-step state. Each edge contributes one
signed transfer to both adjacent compartments. Compensated cumulative transfers
must reproduce every node's mass, and total relative mass defect must remain
within the caller's tolerance, capped at 1e-12.

Negative right-hand sides or states, declared upper-bound overshoot, excessive
estimated local error and closure defects reject and halve the step. No clipping,
renormalization or extrapolation repairs a trial. Work, node count and timestep
limits are explicit; exhausted budgets refuse without returning a partial run.
Large steps can be accepted near equilibrium, but positivity of a particular
trial is not a global monotonicity claim. Optional per-node upper bounds are
checked on the full step and both half steps.

The returned accumulated local temporal error is a step-doubling estimate,
not a certified enclosure or spatial-discretization bound. The numerical layer
does not supply physical coefficient semantics or admission. Tests use independent
two-node and sequential-transfer solutions, four-level second-order temporal
convergence, bounded-step refusals, and 256 seeded closed inventories with
node-by-node transfer reconstruction and reversed-chain symmetry.

## Selected finite-film transport

`film_migration::FilmProblem` binds the mobile inventory to a fixed physical
film, 2..=256 cell-average masses, explicitly selected mutual diffusivities and
both face boundaries. All selections must lie inside their original supports;
chemical-sol masses must also satisfy their shared total. A sourced Gamma
support must be strictly positive throughout the diffusion declaration's
temperature/concentration/state region. An unstable or unresolved Gamma support
refuses `FCHEM-RUNG-SPINODAL-UNREGULARIZED`; Gamma is not multiplied into mutual D
again. Exact domain checks include initial cell peaks and incoming reservoir
concentrations expressed on the film side of the partition.

Each face is sealed, a perfect sink, a well-mixed finite partition reservoir,
or the explicitly declared linear evaporation member below.
For K = c_reservoir/c_film and polymer-side h in m/s, the face conductance is
`A / (dx/(2D) + 1/h)`. The half-cell diffusion resistance is included. Film and
reservoir concentration use the same current-volume mass basis. This API's K
is the reciprocal of the film/medium K in the BD-190.02 acceptance wording:
`K_api = 1/K_plan`; plan values must be converted explicitly at input. Film and
reservoir amounts evolve in one conservative chain, allowing finite-capacity
saturation and back-transfer. `ExternalFilmBin` represents a species initially
outside the film: exactly zero initial bulk mass and a separately charged
reservoir at its declared intake face. It does not invent an uncertain positive
bulk mass to reuse the old inventory grammar.

`evolve` returns cell profiles, both receiver amounts and signed net interface
transfers, positive out of the film. It has no early-time Fourier cutoff. Every
numerical trial must stay nonnegative and inside the declared D concentration
domain. The bounded attempt budget is shared across species. Original supports,
sources, explicit selections, fixed-domain kinematic error and all numerical
diagnostics remain attached. These point scenarios do not propagate the complete
source uncertainty and do not establish certified spatial or temporal bounds.

The `film_migration` example emits one `fchem.film-migration.v1` JSON record.
Every species requires `--select`, `--stable-gamma`, its original bin support and
assumptions, and both face declarations. CLI K/h are explicit illustrative point
premises; the library also retains wider supports via `SelectedCoefficient`.
The following synthetic control starts with no mobile species in the film and
allows entry from the substrate side:

```sh
cargo run --quiet --locked --manifest-path annex/Cargo.toml -p fchem-rung-meso --example film_migration -- \
  --film-mass-kg 1 --chemical-sol-mass-kg 0 0 --inventory-source 'synthetic empty mobile inventory' \
  --diffusion-semantics fick-mutual polymer mass-per-current-volume \
  --area-m2 1 --thickness-m 1 --cells 8 --temperature-k 300 --state dry \
  --geometry-source 'synthetic unit film' --fixed-domain 1 1 1 0 'fixed nonswelling fixture' \
  --external-bin penetrant substrate 0.1 0.1 illustrative 'synthetic mutual D' \
  --bin-support penetrant 290 310 0 1000 dry 'synthetic constant-D domain' \
  --bin-assumption penetrant 'one named nonreacting species' 'no reaction touches this bin' \
  --select penetrant 0 0.1 'explicit zero bulk mass and mutual D' \
  --stable-gamma penetrant 1 1 illustrative 'synthetic stable thermodynamics' \
  --reservoir penetrant substrate substrate 1 0.05 1 0.3 'synthetic external charge and point K/h' \
  --sealed penetrant top 'sealed opposite face' \
  --time-s 10 --time-control 0.01 0.1 1e-10 1e-5 1e-12 1e-12 100000
```

All results remain Estimated and unadmitted. This conditional constant-D,
nonreacting, fixed-domain member supplies no inferred volatility law, moving-domain
evolution, material-data validation or tack verdict. The complete BD-190 and
G-RUNG-51/52 admission requirements remain open.

## Receiver replacement and continuing film histories

`film_migration::FilmHistory` continues the actual cell profile and both live
receiver charges across time segments. The original `FilmProblem` remains
provenance; it is never reconstructed from changed amounts or used to refill a
removed external source. `from_evolution` preserves an existing completed run
without solving that first segment again.

`replace_receiver` removes an explicit fraction of a finite, well-mixed contact
receiver and replaces it with the same volume of species-free carrier. Every
participating species at that face must share the receiver's role and volume.
Sealed species have no accessible receiver mass; perfect sinks and vapour
compartments refuse replacement. This operation leaves the film profile,
geometry, elapsed time and coefficient selections unchanged. It is a declared
receiver-renewal premise, not an inferred desorption efficiency or tack reset.

Removed material is retained in separate substrate/top wipe ledgers. All live
compartments plus both wiped amounts must close against the original species
total, and cumulative signed edge transfers plus wipes must reconstruct each
original node balance. A segment's intermediate closure diagnostics are carried
onto that original mass basis. Splitting time or wiping cannot reset numerical
drift or the cumulative 100000-attempt cap. Histories have at most 128 events.
Actions return an immutable new history only after successful validation.

The `film_history` example takes the same initial inputs as `film_migration`
and an ordered `--history` tail. For the source-only example above, select
`--example film_history` and append:

```sh
--history \
  --replace-receiver substrate 1 'replace source with clean same-volume carrier' \
  --advance 10
```

This first allows uptake, then removes the remaining source solution and allows
transfer back out of the existing nonuniform film. The JSON record retains the
complete initial report, every stage and sourced replacement receipt, actual
cell profiles, per-face transfer and wiped amounts. A partial renewal uses an
explicit fraction such as `0.5`; exactly positive small retained fractions are
not erased by rounding the removed fraction to one.

Physical checks compare late finite-slab release with its analytical series,
four-level spatial convergence of sealed and finite-h partition eigenmodes,
finite-reservoir equilibrium and face reversal. History checks cover continuing
profiles, source removal and transfer reversal, two-face accounting, 32 repeated
advance/wipe cycles, near-endpoint fractions and atomic budget/domain refusals.
These remain conditional mathematical controls with Estimated, unadmitted output.

## Effective linear evaporation

`FilmBoundary::Evaporating` declares `j_out = h_eff * c_film_face` into an
explicitly zero ambient concentration. The sourced, positive h_eff is already
on the **film-side mass-concentration basis**, in m/s, throughout the film's
declared temperature/concentration/state region. Its support and selected value
remain attached. A gas-side coefficient needs its own partition/volatility
conversion before it can be supplied on this basis.

The face conductance is `A / (dx/(2D) + 1/h_eff)`, including both the half-cell
diffusion resistance and surface resistance. Small h_eff limits release, large
h_eff approaches the perfect-sink limit, and zero D gives exactly no exchange.
All escaped material accumulates in that face's vapour ledger with no return
flux. That amount survives history advances and cannot be removed by contact
receiver replacement. Nonzero ambient concentration refuses this scoped member.

The finite-film and history CLIs accept:

```sh
--evaporating migrant top 0.01 0 'sourced effective film-side evaporation premise'
```

This declares h_eff = 0.01 m/s and ambient concentration exactly zero kg/m³;
it replaces the top boundary declaration for the named species. CLI h_eff is an
explicit illustrative point premise, while the library supports wider sourced
input supports with a selected realization. No vapour-pressure, Henry/Antoine,
gas-side transfer, latent-heat or material volatility model is inferred.

The independent Robin eigenmode control uses A=L=D=h_eff=1 and the root of
`k sin(k) = cos(k)`. Its exact cell-average profile decays as exp(-k²t), and its
analytical missing film mass appears in the vapour compartment. Four mesh levels
check second-order convergence of both concentrations and escaped mass. Further
tests check the sink limit, zero D, face reversal, provenance and ambient-domain
refusals, and cumulative vapour through subsequent history segments.

## Chronological exposure-boundary changes

`FilmHistory::change_boundary` switches one face's contacting environment while
retaining the live film profile, elapsed time, diffusion realization, geometry,
temperature, species identities and cumulative signed film-interface transfers.
It requires a sourced, complete map of new boundaries for every existing species
on that face. Sealed, finite partition, perfect-sink and effective evaporation
boundaries use the same validated declarations as the initial film problem.

The action closes every old boundary compartment and moves its entire current
amount to a separate per-face **retired** ledger. A newly introduced finite
receiver contributes its explicitly declared initial species charge to an
**introduced** ledger. A sealed/sink/evaporating replacement adds zero charge.
Old sink or vapour collections remain retired; they never become the charge of
a later liquid receiver. Receipts retain both old and new roles and sources,
so a retired liquid is not silently relabelled vapour. Retirement and introduced
charge are distinct from wipes and from transport across the film interface.

For each species, the history closes:

```text
current film + current boundary compartments + wiped + retired
    = original accounted amount + introduced charges
```

Each boundary node also reconciles cumulative signed transport, wipes, retirement
and introduced mass against its original amount. Historical numerical-error
maxima, the 128-event cap and the cumulative 100000-attempt budget persist across
exposure changes. Failed validation or accounting leaves the old state intact.

The original input remains available as `problem()`; `active_problem()` is the
current phase configuration, retaining the original exact profile declaration.
Continue it through `advance`, which uses the actual numerical profile. It is
not a reconstructed exact initial-value problem. The provider's original
concentration domain still limits every film cell. New receiver concentrations
must fit it; a monotone passive concentration envelope keeps the prior domain
premise. Numerical endpoint capacity follows the actual live total after refills,
without treating floating solver states as new exact physical measurements.

For a species named `migrant` initially contacting a finite top receiver, append
this tail to the initial `film_history` inputs to detach the liquid and dry the
existing wet profile:

```sh
--history \
  --change-boundary top 'detach cleaner bath and expose to dry gas' \
    --evaporating migrant top 0.01 0 'declared effective film-side evaporation coefficient' \
  --end-boundary \
  --advance 100
```

Add one boundary declaration per existing species inside the block; every inner
face must match the block's face. A `--reservoir` declaration can instead attach
a fresh, explicitly charged medium. Even an unchanged role/volume is a complete
replacement in this operation. Partial same-volume clean-carrier renewal remains
`--replace-receiver`. These are nonreacting, constant-D, fixed-geometry scenarios;
reaction coupling, thermal gradients, changing material-state tags and swelling
remain outside this transport member.

## Temperature changes with retained receivers

`FilmHistory::change_conditions` changes the imposed uniform temperature and
explicit partition/transfer coefficients while retaining the same physical film
and receivers. Every live cell and boundary amount, signed cumulative transfer,
wipe, retired amount, introduced charge and numerical audit remains unchanged
at the instant of the change. Species, boundary variants, receiver roles and
volumes, material-state tag, mesh, selected diffusivities and positive Gamma
supports also remain fixed. New amounts and replacement receivers belong to
`change_boundary`, which books their material movement separately.

The caller supplies a `RetainedBoundaryConditions` declaration for both faces
of every species, a source for the imposed conditions and a separate premise
supporting the fixed geometry through this excursion. Each retained-boundary
variant must match the active boundary. Partition and transfer coefficients
retain their sources and explicit selections; no temperature law is fitted or
inferred. The new temperature must lie inside every existing constant-D
declaration's temperature domain. This models successive imposed isothermal
segments, without solving heat flow or thermal expansion.

Changing K can raise a receiver's film-equivalent concentration even though its
mass does not change. For each retained finite receiver, the exact passive
envelope therefore includes `C_previous * K_previous / K_new`, together with
`C_previous`. The maximum across both faces must still fit the original
diffusion concentration domain. This conservative envelope may refuse a narrow
provider after repeated cycles; no floating solver amount is promoted to an
exact physical input to evade that limit. Interior numerical concentration caps
are unchanged. Invalid or incomplete changes leave the preceding history intact.

`ConditionsChange` receipts retain old/new temperatures and complete boundary
declarations, the elapsed time, sources and fixed-geometry premise. JSON keeps
the original input, current `result.active_conditions` and every ordered
`conditions-change` event. For a single `migrant` with sealed backing and a
finite top receiver, a synthetic temperature excursion can use this history
tail when the original diffusion support includes both 300 and 310 K:

```sh
--history \
  --change-conditions 310 'synthetic warm condition' 'fixed volumes over 300-310 K' \
    --keep-sealed migrant substrate 'same sealed backing' \
    --retain-partition migrant top 4 4 'synthetic warm K and h' \
  --end-conditions --advance 32 \
  --change-conditions 300 'restore initial condition' 'same fixed-volume premise' \
    --keep-sealed migrant substrate 'same sealed backing' \
    --retain-partition migrant top 1 4 'restore initial K and h' \
  --end-conditions --advance 32
```

The independent closed-system control uses 1 m³ each of film and liquid, 1 kg
total migrant and D = 1 m²/s. Equilibrium film mass is `1 / (1 + K)` kg:
0.5 kg at K = 1, 0.2 kg at K = 4, then 0.5 kg after returning. Neither switch
creates a wipe, retired material or an introduced charge. This is a computed
control for the behavior in G-DUR-50(c) / BD-354.06; it supplies neither measured
partition cards nor scientific admission and does not close that gate.

## Independently sourced diffusion phases

`TransportPhase` binds a new sourced constant mutual-D support to an explicit
selected D, positive sourced Gamma support and selection source.
`FilmHistory::change_transport` supplies one phase and both retained face
conditions for every species, along with imposed temperature and the
fixed-geometry premise. It retains cell/receiver amounts, original inventory,
elapsed time, cumulative work, face transfers and wiped/retired/introduced
ledgers. Geometry, material-state identity, receiver type/role and volume remain
fixed. The active declarations change atomically after full validation.

The new card must cover the new exact temperature and the complete retained
concentration envelope, including each face's separate K_old/K_new factor.
Changing D does not justify a narrower domain from numerical endpoint samples.
Gamma remains a stability premise; it is never multiplied into a mutual D a
second time. Unstated or unstable Gamma, out-of-support selections, incompatible
state, unsupported domains and incomplete species/face maps refuse.

The original problem keeps the original D/Gamma supports. `ConditionsChange`
receipts additionally retain optional `previous_transport` and `transport`
maps when a new transport phase is supplied. Ordinary `change_conditions`
retains its existing unchanged-D contract and leaves those maps absent. The
native `film_history` command emits `transport-change` for the new action and
reports active transport cards beside the current boundaries. No D(T) relation,
reaction kinetics, thermal expansion or heat flow is inferred between phases.

`film_transport_history` checks the independent integrated-diffusion-time
relation D1*t1+D2*t2, zero-D pauses and continuation, unchanged closed receiver
partition equilibrium, speed changes, original-source preservation and atomic
domain/coverage refusals. `film_transport_cli` replays the complete documented
warm/immobile control and exercises the new grammar, declared supports and
escaped sources; existing conditions-history controls cover the shared path.
See [the runnable guide](../../docs/implementation/FILM_TRANSPORT_PHASES.md).
This is an Estimated, unadmitted selected history, not a propagated uncertainty
envelope or evidence for a material's temperature law.
