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
python3 crates/fchem-rung-meso/examples/j0_thermal.py
```

The wrapper obtains the actual design identity, verifies the selected point against
the Rust composition support, and checks that the nested foam record matches the
standalone result exactly. All default properties and temperatures are illustrative.
It invents neither a measured window nor a core DSC record, so the default observed
result refuses while the ideal diagnostic succeeds. Use `foam_thermal --help` for
the complete JSON flag schema and explicit source declarations.

Tests cover stale formulation and property declarations, mismatched selected points,
source retention, positive/negative heat direction, original DSC-budget preservation,
temperature and time support, and exclusion of cumulative heat from late-starting
observed windows.
