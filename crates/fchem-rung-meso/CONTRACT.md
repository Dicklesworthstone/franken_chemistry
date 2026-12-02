# Conditional SR2 mesoscale models

This crate implements pure, runtime-free closed forms from plan §16 and Appendix E.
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
cargo run --locked -p fchem-rung-meso --example thermal -- conductivity \
  --phase1-k 1 1 illustrative "phase 1 control" \
  --phase2-k 10 10 illustrative "phase 2 control" \
  --phase2-volume-fraction 0.5 0.5 illustrative "volume-fraction control"
```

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
cargo run --locked -p fchem-rung-meso --example thermal -- cellular \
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
cargo run --quiet --locked -p fchem-rung-meso --example j0_thermal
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
`cargo run --locked -p fchem-rung-meso --example j0_recharge --`.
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

| Operation | Numerical semantics and bound provenance | Replay scope |
|---|---|---|
| `HazardCard::hazard_per_s` | Checked exact rational interval extrema of nonnegative radius and rate supports | Exact, cross-ISA |
| `isothermal_recharge` | Outward binary64 intervals; upstream `fs_ivl::decay::exp_neg` bounded-series remainder; analytic convolution with an alternating-series remainder near λt=0; no model-discrepancy bound | Same-ISA replay tested; cross-ISA not qualified here |
| `PopulationRecharge::latent_ledger` | Outward interval products and residual over the conditional population capacity; no observed exotherm comparison | Same-ISA replay tested |

The small-argument convolution uses the alternating series
`x/2 - x²/6 + x³/24 - ...` through degree 12 for 0≤x<1/4. Its next positive
term bounds the remainder. Elementary attenuation is consumed from the pinned
upstream implementation; no local exponential implementation or libm error
assumption is used. Tests cover GF-60 volume and surface results, independent
convolution quadrature, interval corners, 256 seeded monotonicity/split cases,
wrong hazard-scaling direction, finite-growth time scaling, zero-rate tails,
held-out scalar failures, state ambiguity, stale domains and thermal refusals.
