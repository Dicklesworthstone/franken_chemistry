# R003 thermochemistry workbench

The standalone **r003-lab** binary exposes caller-authored gas equilibrium,
reactors, real-gas flash, liquid mixing, polymer cure, the Oregonator oscillator
and dilute aqueous titration from the
excluded probes/r003-thermochem workspace. This is a partial delivery of
**FW-52.05**, **FW-52.06**, **FW-52.07** and **FW-52.10**. It does not open a main-workspace
milestone or admit a physical claim. Successful calculations are Estimated,
with admitted=false, no operation grants and no measured-corpus write.

## Run a query

Use the pinned nightly and unchanged dependency revisions. The probe's
.cargo/config.toml supplies the required dependency-graph salt, and Cargo finds
it from inside the probe directory. To build on an rch worker, run from the
repository root instead and name both files, so that the FrankenSim files read
at build time are sent too:

~~~sh
cargo check --locked --manifest-path probes/r003-thermochem/Cargo.toml \
  --config probes/r003-thermochem/.cargo/config.toml
~~~

From inside the probe directory:

~~~sh
cd probes/r003-thermochem
cargo run --locked --bin r003-lab -- --help-json

cargo run --locked --bin r003-lab -- equilibrate \
  --mech gri30 --mix 'CH4:1,O2:2,N2:7.52' \
  --mode hp --t-k 300 --p-pa 101325 --format json

cargo run --locked --bin r003-lab -- reactor \
  --mech ohmech --mix 'H2:2,O2:1,N2:7' \
  --mode uv --t-k 1000 --p-pa 101325 --t-end-s 0.001 \
  --samples 100 --rop --flux-element H --format json
~~~

The mixture contains strictly positive amounts **in moles**, with each species
appearing once. The loader rejects missing species rather than interpreting a
name as a formula. Permuting mixture pairs preserves the input digest and
numerical calculation.

| Command or option | Supported behavior |
|---|---|
| equilibrate --mode tp | Equilibrium at the declared temperature and pressure |
| equilibrate --mode hp | Adiabatic equilibrium at the declared pressure and initial feed enthalpy |
| equilibrate --mode uv | Equilibrium at the initial feed internal energy and fixed volume |
| equilibrate --mode sv --s-j-k VALUE | Equilibrium at explicit total entropy in J/K and fixed volume |
| reactor --mode uv | Homogeneous adiabatic constant-volume kinetics |
| reactor --mode hp | Homogeneous adiabatic constant-pressure kinetics, with evolving volume |
| --mech ohmech | Pinned Cantera H2/O2 bank, 300–3500 K |
| --mech gri30 | Pinned GRI-Mech 3.0 bank, 300–3000 K |
| --mech PATH.json | Existing R003 custom-mechanism schema over the GRI thermodynamic bank |
| --rop | Initial/final net reaction and species rates, plus integrated channel contributions |
| --flux-element ELEMENT | Conserved elemental attribution for C, H, O, N or Ar |
| --flux-svg PATH | Also write a deterministic, self-contained SVG to a new output file |
| --format table | Compact human-readable endpoint and scope summary |
| --schema | Print the frozen fchem.cli-envelope.v1 JSON Schema |

Equilibrium uses the selected **thermodynamic species bank**. It does not infer
a pathway from the kinetic channel list. These are ideal-gas calculations,
with no condensed phase or graphite and no real-gas high-pressure validation.
GRI's 16 originally irreversible channels remain irreversible; its results
do not assert universal detailed balance.

Adiabatic equilibrium tries product-temperature lower bounds of 1000, 600 and
300 K within the source interval, retaining the original feed temperature and
enthalpy target. This follows the existing probe's warm-to-cold bracket policy
for trace-species conditioning. The result names the bracket actually used;
cold inert feeds can fall back to 300 K. All attempts share one resource budget.

For UV and SV, volume is constructed as **n_feed × R × t_k / p_pa** from the
declared mixture and reference temperature/pressure. UV conserves the original
feed's internal energy. SV requires an explicit finite, signed total entropy
through **--s-j-k**; it never substitutes the entropy of a silently equilibrated
feed. In SV, the declared temperature and pressure construct volume and are not
endpoint constraints. The endpoint pressure is solved in both modes.

The `volume_equilibrium` record retains the actual internal energy and entropy,
the fixed targets, volume construction and successful temperature bracket.
Separate energy, entropy and volume residuals identify which quantities were
constrained. Entropy returned by a UV calculation can be reused as the SV target;
halving the same reference pressure doubles the constructed volume. These are
thermodynamic endpoints, without an inferred kinetic or reversible process path.

## Reaction production and elemental flows

The analyzer consumes upstream signed net progress rates. It reports each
species' signed channel contributions, positive and negative contribution sums,
and the independently supplied upstream net production rate. These are **net
reaction contributions**: separate forward/reverse turnover is unavailable
through the upstream API.

Volumetric rates are multiplied by each snapshot's actual volume before
integration. This matters for constant-pressure trajectories, whose volume
changes with composition and temperature. One prepared reactor workspace is
reused over the output samples; the original total internal energy or enthalpy
is retained across every segment.

Every reactor result also includes the complete baseline trajectory on one
canonical species axis: time, temperature, pressure, volume and species amounts
for each sample. This exposes intermediate accumulation and radical transients
without another solve. The declared sample limit bounds the history to 1,001
rows. A reported peak is the largest sampled temperature, with its earliest
sample time; it does not claim a continuously resolved maximum.

The graph declares the **net-stoichiometric-proportional-attribution-v1**
convention. Unchanged stoichiometric carriers are removed. When several species
donate or receive the tracked element, transfer is attributed in proportion
to their conserved stoichiometric atom counts. Negative net progress reverses
the direction. Each node is checked against its elemental production rate.
This establishes bookkeeping consistency. **Atom maps are not identified,
and the graph is not evidence for a unique molecular mechanism.**

Trajectory integrals use trapezoids on the declared output grid. The result
retains the maximum sample interval and the difference between integrated
production and actual endpoint amount change. That difference is a quadrature
diagnostic, not an exact-conservation claim. Increase the sample count and
compare results when a transient is sharp.

## Local prefactor sensitivities

For the 29-channel hydrogen mechanism, the sensitivity flag analyzes all
channels by default. Select a smaller set with IDs printed in ROP output:

~~~sh
cargo run --locked --bin r003-lab -- reactor \
  --mech ohmech --mix 'H2:2,O2:1,N2:7' \
  --mode uv --t-k 1000 --p-pa 101325 --t-end-s 0.001 \
  --samples 200 --sensitivity --reactions cantera-h2o2-r11 \
  --quantity tau_ign --budget-wall-s 240 --format json
~~~

GRI/custom mechanisms require an explicit selection of at most 50 channels.
Supported observables are **tau_ign**, **temperature_end**, **temperature_peak**,
**x_co_end** and **x_no_end**. Absent species are refused before a baseline solve.

The local derivative is estimated as:

~~~text
S = (Q(A*(1+eps)) - Q(A*(1-eps))) / (2*eps*Q(A))
~~~

It uses eps=0.01 and repeats at eps=0.005. Only finite values agreeing within
5% of their maximum absolute sensitivity enter the ranking. Every row retains
all four observations and both estimates.

Each perturbation starts from the original mechanism. Reversible channels
keep the thermodynamic reverse-rate relation. Falloff channels scale both
low- and high-pressure Arrhenius prefactors, preserving their reduced pressure
and broadening. This follows the
[Cantera reaction sensitivity convention](https://www.cantera.org/3.2/cxx/d7/def/classCantera_1_1ReactorNet.html):
a reaction multiplier affects its forward and corresponding reverse rate.

| Status | Meaning |
|---|---|
| converged | Finite derivative passed the two-step check |
| step_size_unstable | Finite values disagree between perturbation sizes |
| CLIFF_DISCONTINUITY | Successful runs switch ignition status within the fixed horizon |
| no_ignition_within_horizon | The criterion was not observed by the endpoint |
| zero_observable | Logarithmic sensitivity is undefined |
| evaluation_failed | Solver or source evaluation failed |
| numerical_resolution | The normalized difference is not reliably representable |

Ignition means a 200 K temperature rise, located by interpolation between
output samples, with sampling resolution retained. This is not a continuous
event timing certificate. Zero sampled sensitivity is not proof of physical
insensitivity; temperature_end is an endpoint, and temperature_peak is the
maximum on the declared sample grid. Refine the grid to check peak resolution.

A confidence-interval request returns FCHEM-GYM-SENSITIVITY-NOT-STATISTICAL.
No parameter covariance, statistical uncertainty, predictive validity or
scientific admission is manufactured by finite differences.

## Cure, exotherm and heat removal

The `cure` command evaluates a caller-declared, uniform-temperature specimen
with Kamal–Sourour kinetics, a DiBenedetto glass-transition relation, and heat
transfer to a fixed-temperature mold. It uses the pinned `fsci-integrate` BDF
or Radau solver. One solver retains its integration history across all output
samples, gel observations and thermal-peak events.

~~~sh
cargo run --locked --bin r003-lab -- cure \
  --spec @specs/cure-exotherm.json --format json
~~~

The supplied `r003.cure.v1` example is an **authored mathematical fixture**.
Its constants are not a material calibration, DSC measurement or operating
limit. The specification requires a printable `parameter_source`, an explicit
`temperature_range_k`, initial conversion and temperature, a gel-conversion
threshold, and the following model records:

| Record | Meaning |
|---|---|
| `kinetics.primary`, `kinetics.autocatalytic` | Each declares an Arrhenius `pre_exponential_per_s` and `activation_energy_j_per_mol` |
| `kinetics.m`, `kinetics.n` | Autocatalytic and depletion exponents; m ≥ 0 and n ≥ 1 |
| `thermal.density_kg_per_m3`, `heat_capacity_j_per_kg_k` | Positive constant bulk properties |
| `thermal.reaction_enthalpy_j_per_kg` | Nonnegative heat released per total specimen kg for conversion from zero to one |
| `thermal.heat_transfer_w_per_m3_k` | Volumetric conductance **UA/V**, in W/(m³ K) |
| `thermal.mold_temperature_k` | Fixed mold temperature within the declared domain |
| `glass_transition` | `uncured_tg_k`, `fully_cured_tg_k`, and DiBenedetto `lambda` in (0,1] |
| `diffusion` | Explicitly disabled, or the caller-declared mobility policy described below |

The model equations are:

~~~text
alpha_dot = (k1(T) + k2(T)*alpha^m) * (1-alpha)^n * f_diff
rho*cp*T_dot = rho*DeltaH*alpha_dot - (UA/V)*(T-T_mold)
~~~

The initial remaining heat is **rho × DeltaH × (1 − alpha_initial)**. This
original inventory stays fixed as the reference throughout the trajectory.
A logarithmic remaining-conversion coordinate avoids clipping the state or
recreating consumed reactant. The current formulation requires n ≥ 1;
finite-time exhaustion with n < 1 is outside its domain. To obtain the
first-order k1-only analytic control, set the autocatalytic prefactor to zero
and n to one. Setting m to zero leaves **both** kinetic channels active.

To enable the explicit diffusion policy, replace the example's `diffusion`
record with, for example:

~~~json
{"kind":"rabinowitch-exponential-mobility","rate_at_tg_per_s":0.01,"transition_width_k":10}
~~~

These two numbers are illustrative declared parameters. The mobility rate is
`k_d = rate_at_tg * exp((T − Tg)/transition_width)`, combined with the chemical
coefficient as `k_eff = 1/(1/k_chemical + 1/k_d)`. This is a named phenomenological
policy, without an implied empirical vitrification law or material validation.

The `solver` record declares `method` (`bdf` or `radau`), `end_time_s`,
`samples` (3–5,001, including both endpoints), `rtol`, `atol`, `max_step_s`,
`max_accepted_steps`, `max_rhs_evaluations` and `max_wall_seconds`.
`atol` contains exactly **two** positive values: the dimensionless cumulative
reaction-hazard tolerance, then the thermal-energy coordinate tolerance in K.
The solver's local tolerance is not a bound on peak temperature or gel time.

The payload contains the complete declared output trajectory: conversion,
temperature, Tg, cure rate, signed heat loss and remaining reaction energy.
Gel time is located using a rising conversion crossing. The reported peak is
the maximum among endpoints, a four-times-denser internal sample grid, and
bracketed falling-temperature-derivative roots. Its location type, sample
spacing and event-localization tolerance remain visible. Multiple extrema
inside a single accepted step can be missed; use `max_step_s` refinement to
investigate a sharp transient. An unreached gel threshold remains unreached.

Energy reporting separates three things:

1. The thermal-coordinate energy balance, which is enforced algebraically.
2. An **independent composite-Simpson integration** of heat transferred to the
   mold, evaluated on the denser temperature history.
3. The difference between nested quadrature grids, which diagnoses resolution
   but is not an error bound.

Heat transferred to a hotter specimen is negative heat *to* the mold. The
payload and outer dimensional residuals retain that sign. For the supplied
401-sample synthetic example, BDF gives a gel time near **65.0932 s**, a peak
near **528.4531 K at 66.1660 s**, and a temperature near **387.1476 K** at 1,000 s.
Independent BDF/Radau peaks differ by about **3.1e-7 K**. The independent energy
residual on this coarse audit grid is about **2.53e4 J/m³**, or **8.44e-5** of the
initial reaction inventory; it is reported directly and is not replaced with
the approximately **3e-8 J/m³** algebraic closure residual. These are numerical
fixture results, with no measured material or safe-thickness claim.

## Oregonator chemical oscillations

The `bz` command runs the dimensionless three-variable Oregonator. The concise
form expands to an explicit specification shown by `--help-json`:

~~~sh
cargo run --locked --bin r003-lab -- bz --f 1 --format table
cargo run --locked --bin r003-lab -- bz --f 0.3 --format json
cargo run --locked --bin r003-lab -- bz \
  --spec @specs/bz-oscillation.json --format json
~~~

The last example requests **two independent trajectories**, BDF and Radau.
In `r003.bz.v1`, `method` is `bdf`, `radau` or `compare`; all numerical inputs
are explicit. Defaults use epsilon=0.01, epsilon_prime=0.0001, q=0.0008,
a horizon of 100 dimensionless tau units, and 2,001 output samples. Time is
**dimensionless tau**, not seconds. An absent or null `initial` starts at the
positive fixed point with x increased by 1%; an explicit `[x,y,z]` selects
another initial condition. Initial-condition dependence is part of the model.

~~~text
epsilon*x_dot       = q*y - x*y + x*(1-x)
epsilon_prime*y_dot = -q*y - x*y + f*z
z_dot               = x-z
~~~

The report contains both the trajectory and local Routh–Hurwitz stability
diagnostics for the positive equilibrium. Falling x-dot roots locate peaks
using the retained solver's dense output. A sustained-oscillation observation
requires at least **five consecutive cycles** with relative period spread and
peak-height spread each at most **0.5%**, plus a nonvanishing tail amplitude.
A steady-approach observation requires a small tail amplitude, small scaled
derivatives and proximity to the fixed point. Other successful finite
trajectories are labeled unresolved; numerical failures are refusals.

For the default f=1 example, both methods observe **14 stable tail cycles**.
The BDF period is approximately **5.23713063 tau**, the Radau period
**5.23713096 tau**, and their relative difference is **6.26e-8**. The f=0.3 and
f=3 examples approach steady states and have no reported period. These
observations and the local stability calculation do not prove a Hopf boundary,
global limit cycle or physical excitation threshold.

Comparison requires the oscillatory periods to agree within 0.5%, or both
steady endpoints to meet the reported numerical comparison rule. Unresolved
or inconsistent comparisons refuse. Both solves share one cumulative
20-second, 100,000-accepted-step and one-million-actual-RHS allowance, in
addition to the CLI's shared budget. The second method's remaining controls
are visible in its report. The reduced model declares no closed elemental or
energy inventory, so the outer conservation-residual object is empty.

## Real-gas vapor/liquid flash

The `flash` command uses the pinned Peng–Robinson equation of state, tangent-plane
stability screen and two-phase flash solver. The input contains explicit feed mole
fractions, critical temperatures and pressures, acentric factors, molar masses,
a complete symmetric binary-interaction matrix, and caller-declared temperature
and pressure limits. There is no hidden property lookup or default interaction fit.

~~~sh
cargo run --locked --bin r003-lab -- flash \
  --spec @specs/flash-methane-ethane.json --format json
~~~

The sample is the pinned upstream **methane/ethane regression case at 220 K and
3 MPa**, with an equal-mole feed and a deliberately single-state declared domain.
It tests a numerical model; it does not establish measured parameter accuracy or
an empirical operating envelope. Its `parameter_source` records that distinction.

Use `r003.flash.v1` as the specification schema. Each component requires `id`,
`mole_fraction`, `critical_temperature_k`, `critical_pressure_pa`, `acentric_factor`
and `molar_mass_kg_mol`. The full `binary_interaction` matrix follows the input
component order, has a zero diagonal, and must be symmetric. The kernel sorts
identities and permutes both matrix axes together. Non-simplex compositions,
asymmetric matrices and states outside declared parameter support are refused.

The result retains both Wilson-seeded tangent-plane searches and the instability
witness used to start a flash. Independent fresh-EOS evaluations check phase
compositions, material balance, Rachford–Rice closure, equal component fugacity,
Gibbs-energy change and mechanical stiffness. Material and fugacity residuals
must meet the reported **1e-10** audit tolerance. A split must be nontrivial;
unresolved near-critical states produce a typed refusal.

Two converged starts are a **finite stability screen**, not a global-minimum
certificate. A screened homogeneous state has no invented vapor fraction or
liquid/vapor label. Pure-fluid coexistence with equal-Gibbs roots is refused as
`FCHEM-PHASE-PT-UNDERDETERMINED`: temperature and pressure alone do not determine
the phase amounts. The kernel has bounded iterations and a cooperative 15-second
cap in addition to the command's shared resource budget. Solids, electrolyte
activity, reactive equilibrium and three-fluid-phase stability are outside this model.

### Isothermal pressure paths and liquid dropout

An optional `pressure_path` extends the same `r003.flash.v1` specification into a
bounded sequence of pressure queries. Every state uses the original feed and
temperature. This is a set of independent equilibrium calculations, not a
kinetic depressurization trajectory or a process that removes a phase and
changes the remaining composition.

~~~sh
cargo run --locked --bin r003-lab -- flash \
  --spec @specs/flash-retrograde-path.json --format table
~~~

The path has an explicit `pressures_pa` array containing 3–128 finite positive
pressures, all within `pressure_range_pa`. They must be strictly increasing or
strictly decreasing; order is retained in the result and bound into the input
identity. The top-level `pressure_pa` must equal the first requested pressure.
Component ordering, both interaction-matrix axes, source declarations, support
limits and all path controls are canonicalized together. Omitting the path
preserves the existing single-state input identity.

The optional `pressure_path.controls` object accepts:

| Field | Default | Bounds and meaning |
|---|---:|---|
| `max_evaluations` | 256 | 1–512 total PT queries, including requested, refined and failed queries |
| `boundary_refinements` | 8 | 0–32 extra queries per witnessed phase-count transition |
| `max_wall_seconds` | 15 | Positive, at most 15; shared across the whole path |

For adjacent resolved samples with different phase counts, the path refines
their pressure bracket using geometric midpoints and fresh independent flash
calculations. It returns the endpoint pressures and phase counts, relative
bracket width, refinement count and stopping reason. The fixed relative
pressure target is `1e-5`; reaching an iteration cap or an unresolved midpoint
does not claim that target was reached. A finite bracket is not a proof of a
unique exact boundary, absence of hidden transitions, or a complete phase
envelope. Endpoints are classified by phase count rather than being assigned an
unsupported bubble/dew label.

Every requested and refined point remains in the JSON, with its provenance
index and either the full audited flash result or a typed refusal. A physical
or numerical failure in an otherwise usable path produces
`sampling_status="partial_unresolved"`. It interrupts phase inference; it is
never counted as a homogeneous state. If all requested states are unresolved,
the command refuses the request. Cancellation or exhaustion of the shared
work allowance also refuses the whole request. Aggregate residuals cover
resolved calculations only, with inapplicable fugacity/phase-split residuals
left absent from the outer envelope.

Liquid-dropout witnesses use three actual two-phase states at descending
pressures whose liquid mole fraction rises and then falls by more than `1e-8`.
The selected witness stays inside one contiguous sampled two-phase segment.
Homogeneous or unresolved samples break that segment. The witness records
point indices, all three pressures and phase fractions, and the observed rise
and fall. A homogeneous state's liquid fraction remains `null`, not zero.

The supplied numerical fixture uses the existing pinned methane/ethane test
constants, an equal-mole feed, zero binary interaction and 267.5 K. Its 12
requested pressures cover 7–5 MPa. The calculated liquid fraction rises from
approximately `0.0831549` at 6.7 MPa to `0.1447961` at 6.5 MPa, then falls to
`0.0819001` at 6.0 MPa. The requested endpoints are screened homogeneous states.
This is an observed finite liquid-dropout turn in the PR model. The calculation
does not locate the mixture critical temperature or cricondentherm, establish
measured-fluid accuracy, or authorize extrapolation beyond its declared inputs.

## Nonideal liquid mixtures and demixing

The `mix` command exposes three models under `r003.mix.v1`:

| Model | Declared parameters | Result |
|---|---|---|
| NRTL | Full `a`, `b_k`, `alpha` matrices; tau = a + b/T | Activities, excess thermodynamics, analytic derivatives and binary local stability; optional binary LLE or VLE analysis |
| UNIQUAC | Full `a`, `b_k` matrices; component `r`, `q`, optional `q_prime`; tau = exp(a + b/T) | The same properties and optional phase analyses with explicit molecular geometry parameters |
| Symmetric binary regular solution | `chi_constant`, `chi_inverse_k`; chi(T) = A + B/T | Homogeneous properties plus actual binary liquid coexistence, molar phase fractions, binodal and spinodal |

~~~sh
cargo run --locked --bin r003-lab -- mix --spec @specs/mix-nrtl.json
cargo run --locked --bin r003-lab -- mix --spec @specs/mix-uniquac.json
cargo run --locked --bin r003-lab -- mix --spec @specs/mix-regular.json --format table
~~~

The examples are explicitly **synthetic mathematical fixtures** with abstract
A/B/C component identities. They are not experimental parameters for named fluids.
Every caller specifies the components and mole fractions, temperature, supported
temperature interval, model object and parameter-source declaration. Matrices
and geometry vectors follow component order and are permuted together during
canonicalization. At most 16 components are accepted; the regular model is binary.

The result contains activity coefficients, excess Gibbs energy/enthalpy/entropy,
mixing quantities, and the available analytic temperature and composition
derivatives. Euler, Gibbs–Duhem and analytic Gibbs–Helmholtz identities are checked
before the result is returned. A separate central-temperature difference at two
step sizes checks the enthalpy relation when the declared domain allows it.
Boundary unavailability and numerical disagreement are reported explicitly.

For a binary NRTL/UNIQUAC mixture, negative curvature identifies **local spinodal
instability**. Positive curvature does not prove global stability. The optional
`phase_analysis` object requests liquid coexistence or an isothermal vapor–liquid
curve and azeotrope search using the same pinned excess-Gibbs potential.
The separate regular-solution owner does solve its full binary phase split;
the adapter checks the lever rule, equal chemical potentials, common tangent
and Gibbs-energy reduction. Phase fractions are fractions of **total moles**.
A negative thermodynamic factor is never reported as a negative Fick diffusivity.

These are equal-pressure non-electrolyte liquid models. They do not add polymer
chain entropy, network elasticity, swelling or electrolyte corrections. A
caller-supplied parameter-source label and validity interval do not grant
empirical validation. The canonical identity includes the actual numerical
policy, as well as all model parameters and source declarations.

### Binary liquid–liquid coexistence

Add `"phase_analysis":{"kind":"lle"}` to a binary NRTL/UNIQUAC specification.
The workbench screens the whole composition interval, locates common tangents,
polishes both component chemical-potential equalities, and computes the actual
phase amounts by the lever rule. It also reports spinodal crossings. A locally
convex feed inside a discovered miscibility gap is classified as metastable and
split into two liquids. Pure feeds and feeds outside the gap remain single phase
while retaining the discovered tie lines for inspection.

~~~sh
cargo run --locked --bin r003-lab -- mix --spec @specs/mix-nrtl-lle.json --format table
cargo run --locked --bin r003-lab -- mix --spec @specs/mix-uniquac-lle.json
~~~

The optional `controls` record has these defaults and bounds:

| Field | Default | Accepted range |
|---|---:|---|
| `screen_intervals` | 512 | 64–4096 |
| `max_root_iterations` | 100 | 16–256 |
| `max_evaluations` | 50000 | 1–1000000 |
| `max_wall_seconds` | 10 | Positive, at most 15 |

The composition screen combines uniform and log-odds grids, includes pure
endpoints, and repeats at twice the declared interval count. Fresh potential
evaluations check that each polished tangent lies below the sampled liquid
states. Chemical-potential, tangent and material-balance audits must close
within `1e-10` in the reported dimensionless units. The Gibbs change must not
increase beyond that tolerance. The report retains the sampled support distance,
screen sizes, evaluation count and root iterations. Near-critical, trivial,
overlapping or unresolved splits refuse rather than becoming usable phase
inventories.

These are **finite numerical screens, not global-minimum certificates**.
Unsampled narrow features can remain. Every result remains `Estimated` and
unadmitted. The chemical and common-tangent residuals for a single-phase feed
are `null` and are omitted from the outer envelope's scalar residual records.
The existing property-only command retains its original scientific input
identity when `phase_analysis` is absent.

### Isothermal vapor–liquid curves and azeotropes

Use `phase_analysis.kind="vle"` with two species-bound `vapor_pressures`, a
positive closed `pressure_range_pa`, and `samples` from 3 to 1001. Each vapor
pressure record supplies `species`, `source`, `a`, `b_k`, `c_k`, and
`temperature_range_k`. The exact Antoine convention is
`ln(Psat / Pa) = a - b_k / (T + c_k)`, with temperature in kelvin. The pinned
owner requires positive `b_k` and a nonsingular supported temperature interval.
The command refuses temperature extrapolation or any retained bubble pressure
outside the caller's declared pressure support.

~~~sh
cargo run --locked --bin r003-lab -- mix --spec @specs/mix-nrtl-azeotrope.json
cargo run --locked --bin r003-lab -- mix --spec @specs/mix-nrtl-azeotrope.json --format table
~~~

The unchanged upstream modified-Raoult owner supplies the K-values. Each retained
`x,y,P` record parameterizes both bubble pressure versus liquid composition and
dew pressure versus vapor composition. This paired curve does not imply a
single-valued inverse dew calculation. Fresh evaluations at the solved pressure
audit component fugacity equality, the bubble sum and the vapor simplex.

The isolated-azeotrope search solves equality of component relative volatilities
and independently checks liquid/vapor composition equality. It uses a bounded
composition scan, analytic derivative checks and strict root brackets. Pure
endpoints and roots within `1e-8` of them are excluded. Equal-volatility continua
and unresolved flat or coalescing roots refuse explicitly. Finding no root in
the finite search is not a proof that none exists.

The shared liquid coexistence screen is applied before accepting homogeneous
VLE. Every requested curve point stays in the report; a demixing or unresolved
point carries its stability classification and `equilibrium:null`. Azeotropic
candidates within a two-liquid region, including locally convex metastable
states, appear in `excluded_azeotropes`. Coexistence endpoints are retained as
curve limits but cannot become homogeneous azeotrope claims. Heterogeneous
three-phase equilibrium needs a separate treatment.

The example is a synthetic NRTL reduction with `gE/RT = x(1-x)` and equal
saturation pressures of 10000 Pa at 300 K. Its isolated azeotrope is at
`x=y=0.5`, with pressure `10000*exp(0.25)` Pa. It checks the numerical model and
does not supply experimental parameters for any fluid. Real-vapor fugacity,
Poynting, electrolyte and polymer/network corrections are outside this model.
All vapor-pressure sources, species bindings, domain limits and numerical
controls are part of the canonical request identity.

## Aqueous acid-base titration

The `titrate` command exposes the existing charge-balance solver for acetate,
closed dissolved carbonate and phosphate with NaOH. It returns the complete
curve in one envelope, including every acid species, hydrogen, hydroxide,
sodium, computed ionic strength and independent charge/inventory residuals.

~~~sh
cargo run --locked --bin r003-lab -- titrate \
  --spec @specs/titration-phosphate.json --format json

cargo run --locked --bin r003-lab -- titrate --spec \
  '{"schema":"r003.titrate.v1","acid":"acetate","acid_m":0.01,"acid_ml":25,"base_m":0.01,"base_ml":[0,12.5,25,37.5]}' \
  --format table
~~~

`--spec` accepts inline JSON or `@PATH`. A specification is bounded to 65,536
UTF-8 bytes. Unknown fields, duplicate keys, duplicate titrant volumes and
nonfinite numbers are refused. Concentrations are in **mol/L**, volumes in
**mL**, and `base_ml` contains 1–1,001 points returned in ascending order.
Stocks and titrant volumes may be zero; the acid-solution volume must be positive.

The model is fixed at **298.15 K**, with ideal activities, additive volumes
and complete NaOH dissociation. The optional `temperature_k` field may only
contain 298.15. The result retains the source-pinned pKa and pKw constants;
these do not carry empirical validation or calibrated parameter uncertainty.
Carbonate uses the apparent dissolved CO2/H2CO3 first dissociation constant
and a closed carbon inventory. Atmospheric gas exchange, precipitation and
background electrolytes are outside this specification.

Ionic strength is computed from all charged species, including the squared
charges of multivalent ions. Any point above **0.05 mol/L** refuses the whole
request with `FCHEM-CLM-OUT-OF-REGIME`. The user cannot override the computed
ionic strength with an input field. All points must satisfy a charge residual
below **1e-14 mol/L**; an unresolved point is never omitted from a successful curve.

Equivalent JSON key order, numerical spelling, volume order and inline/file
inputs produce the same scientific digest. The digest binds all stocks,
volumes, constants, solver controls and the resource budget. The input file's
location and display format do not change it.

## Replay, resource accounting and exits

Results use the [frozen CLI envelope](../delivery/FW-51/fchem_envelope_v1.schema.json).
The digest binds canonical mixture amounts, complete numerical controls,
selected channels, observation horizon/grid, model bytes or builtin identity,
and the pinned numerical owner revisions. Cure and BZ bind the FrankenSciPy
revision and their complete model/event protocol in the payload specification.
Display format and SVG destination do not
change scientific input identity. Replacing a custom mechanism's file contents
changes the digest even when its path stays the same.

The envelope carries the compile-time source revision, replay arguments,
Five Explicits, conservation residuals and resource accounting. Each outer
residual has a numeric value, unit and applicable tolerance. Inapplicable
constraints are omitted; the detailed payload retains the complete diagnostic
and model scope. An archive
without Git metadata must supply an accurate FCHEM_GIT_REV when building;
otherwise the command refuses to fabricate a source stamp.

The probe requires Linux /proc/self/status for sampled peak RSS. It uses one
thread, a 1 GiB sampled-memory ceiling and one wall budget shared by baseline,
perturbations and reporting. The default is 240 seconds; the maximum is 3600.
This is cooperative accounting, **not qualified OS containment**. Snapshot
count, custom-file size and channel count are bounded separately.

The condensed-phase runner additionally bounds accepted steps, actual RHS
calls (including Jacobian evaluations), dense samples and events. It stops
inside solver callbacks on cancellation or a work cap. This adapter requires
an unwind-enabled Rust build; a `panic=abort` build returns a typed unsupported
refusal before launching integration. Unrelated programming panics retain
their normal semantics.

| Exit | Meaning |
|---:|---|
| 0 | Successful result, help or schema |
| 1 | Usage or I/O error |
| 2 | Typed physical, epistemic or numerical refusal |
| 3 | Resource budget exhausted or exceeds machine law |

JSON mode writes one envelope to stdout. An SVG destination must be new;
existing files are preserved, and computed output into chemdb is refused.

## Verification and remaining work

~~~sh
cargo test --locked --test kinetics_analysis --test kinetics_sensitivity \
  --test mechanism_scaling --test r003_lab_cli --test r003_lab_history \
  --test r003_lab_spec --test liquid_mix --test r003_lab_mix \
  --test liquid_equilibrium --test liquid_vle --test r003_lab_liquid_phase \
  --test phase_flash --test phase_path --test r003_lab_flash --test r003_lab_phase_path \
  --test condensed_runner --test cure --test oregonator --test r003_lab_condensed
~~~

The suites cover analytic production rates, reverse directions, unchanged
carriers, variable-volume quadrature, atom balance, unchanged unselected
reactions, both falloff limits, reversible/irreversible metadata, analytic
finite differences, censored and failed observations, JSON and real commands.
Condensed-phase tests add analytic stiff trajectories, callback cancellation,
gel timing, first- and second-order cure, adiabatic inventory, Newton cooling,
signed heat transfer, energy-quadrature refinement, diffusion, coupled
exotherms, actual oscillations and independent BDF/Radau comparisons.
Liquid-phase tests add asymmetric NRTL and unequal-geometry UNIQUAC demixing,
comparison against the independent regular-solution owner, locally convex
metastable feeds, pure inventories, phase audits and near-critical refusals.
VLE tests cover known positive/negative-deviation azeotropes, unequal saturation
pressures, asymmetric owner models, demixing exclusions and shallow-root
deduplication. Command tests exercise complete reports, source and component
identity, model domains and bounded-work refusals.
Pressure-path tests add a calculated liquid-dropout turn, reversed pressure
order, real transition refinement, explicit pure-fluid PT underdetermination,
homogeneous states with unassigned phase amounts, shared refinement budgets,
and the command's partial-result and refusal semantics.

The full beads stay open. Required near-second-limit H2/O2 ranking, CH4
carbon-path and NO sensitivity studies, performance qualification and rch/DSR
evidence still need their own receipts. FW-52.06 still requires its complete
critical-locus and cricondentherm qualification for its full retrograde campaign,
independent empirical phase fixtures and qualified evidence. Finite PR pressure
paths now expose observed liquid-dropout turns and sampled transition brackets.
The finite binary LLE/VLE searches do not certify global
stability or root completeness and do not implement heterogeneous three-phase
equilibrium or multicomponent coexistence.
Peninsula sweeps remain outside this CLI slice. FW-52.07's full acceptance also
requires its parameter/thickness campaign, quantitative Semenov and Hopf
boundary studies, and qualified evidence. The cure example's independent
energy residual does not meet a blanket 1e-6 J/m³ criterion; the report retains
the actual residual and refinement diagnostic. The new commands do not promote
the probe into the main workspace or close those broader acceptance criteria.
