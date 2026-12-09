# Sourced diffusion changes through a retained film history

`FilmHistory::change_transport` and the native `film_history --change-transport`
action continue a finite-film calculation with newly sourced mutual diffusion
and stable-phase declarations. This supports imposed temperature histories in
which one constant-D card cannot describe every phase.

The operation preserves the actual cell profiles and receiver masses. It does
not rebuild a uniform film, reset elapsed time, refill a contacting receiver,
or infer an Arrhenius law between the supplied phases.

## What a phase declares

Each existing species, including external source-only bins, receives a
`TransportPhase` with:

- A sourced `ConstantDiffusion` card: Fick mutual diffusion in the polymer
  frame, kg/current-m³ concentration basis, and complete T/c/state support.
- An explicit diffusivity selection within that card's original support.
- A sourced Gamma support wholly above zero over the declared region.
- A source explaining the selected physical case.

The new uniform temperature, both retained face conditions for every species,
phase source and fixed-geometry premise are also mandatory. The two face
conditions use the existing sealed, perfect-sink, finite-partition or
evaporating interface variants. Receiver roles, volumes and types stay fixed;
changing them uses the separate `change_boundary` operation.

Gamma is a stability condition. It is not multiplied into a diffusivity
already declared as Fick mutual diffusion. Self/tracer diffusion and other
frames or bases still require their supported conversion paths.

## State and source continuity

The original `FilmProblem` remains inspectable. Its original inventory,
uncertainty support, source cards, geometry and selected initial state are not
rewritten. The active problem holds the current phase. The event retains both
old and new D/Gamma declarations and both boundary maps.

Every successful phase change leaves these quantities unchanged:

- Cell and receiver amounts, including material already collected in sinks or
  vapour destinations.
- Cumulative signed face transfers and wiped, retired and introduced material.
- Original mass, elapsed time, numerical work counters and accumulated audits.
- Physical mesh, dimensions and material-state identity.

The new D card must cover the entire retained concentration envelope. If a
partition coefficient changes from `K_old` to `K_new`, the retained receiver's
film-equivalent concentration is bounded using the previous envelope times
`K_old/K_new`. Each face uses the same prior envelope independently; unrelated
face ratios are not multiplied together. New cards are checked against the
resulting maximum before anything changes. Floating live concentrations never
become invented exact measurements.

`change_conditions` keeps its existing meaning: it changes imposed temperature
and interface coefficients inside the **existing** D/Gamma declaration. The
new operation explicitly supplies replacement transport declarations and may
therefore move to a temperature outside the previous card but inside the new
one. It never extrapolates the old card.

## Native grammar

Start with complete `film_migration` inputs, then append ordered history
actions. A transport block has this form:

```text
--history
--change-transport TEMPERATURE_K PHASE_SOURCE FIXED_GEOMETRY_PREMISE
  --phase-diffusion ID D_LOW D_HIGH D_SELECTED D_KIND D_SOURCE
                    TMIN TMAX CMIN CMAX STATE CONSTANT_D_PREMISE
                    GAMMA_LOW GAMMA_HIGH GAMMA_KIND GAMMA_SOURCE SELECTION_SOURCE
  --keep-sealed ID substrate SOURCE
  --keep-sink ID top SOURCE
--end-transport
--advance DURATION_S
```

Supply exactly one `--phase-diffusion` and both faces for every species.
`D_KIND` and `GAMMA_KIND` are `measurement`, `specification` or `illustrative`.
D is in m²/s, concentration in kg/m³, temperature in K, and Gamma is
dimensionless. No point is chosen automatically from a range.

Retained finite and evaporating contacts use the existing grammar:

```text
--retain-partition ID FACE K H_M_PER_S SOURCE
--retain-evaporating ID FACE H_M_PER_S SOURCE
```

All source strings and original supports appear in JSON. New phase events have
`kind: "transport-change"`, `previous_transport`, `transport`, old/new face
conditions and the explicit no-material-transfer statement. The final
`active_conditions.transport` records the active declarations and selections.
Ordinary conditions events retain their existing kind and have null transport
replacement maps.

## Runnable synthetic history

The complete control is in
[`docs/examples/film_transport_history.args`](../examples/film_transport_history.args),
with one command argument per line. From the repository root:

```sh
python - <<'PY'
from pathlib import Path
import subprocess
args = Path("docs/examples/film_transport_history.args").read_text().splitlines()
subprocess.run([
    "cargo", "run", "--manifest-path", "annex/Cargo.toml",
    "-p", "fchem-rung-meso", "--example", "film_history", "--", *args,
], check=True)
PY
```

The explicitly synthetic case evolves at 300 K with D=0.1 m²/s, changes to
330 K with D=0.4 selected from a separately sourced [0.3,0.5] support, then
returns to a declared zero-D phase. The last hold preserves the already evolved
profile and collected mass. These large unit-scale values are numerical
controls, not acquired material properties.

## Independent validation

`film_transport_history` compares a sealed/perfect-sink history with
`D₁t₁ + D₂t₂` against a constant-D run at the same integrated diffusion time.
It also checks that zero-D holds preserve the profile, changed D affects the
approach speed but not closed receiver partition equilibrium, and both new
domains and exact species coverage are required. Refused changes leave the
entire previous immutable history unchanged.

`film_transport_cli` replays the documented control and checks complete source
retention, the distinction between changed-D and unchanged-D temperature
actions, zero-D continuation, missing or duplicate declarations, domain and
Gamma failures, and escaped source strings. Existing conditions-history tests
exercise the unchanged-D path through the shared validation logic.

## Scope

This remains nonreacting fixed-domain transport under imposed uniform
temperature. It does not calculate heat flow, interpolate D between phases,
change material identity, create reaction products, infer swelling or add an
electrochemical closure. Molecular products from an exact reaction checkpoint
use the separately typed [molar transport path](MOLAR_FILM.md).

Results are `Estimated` and unadmitted selected scenarios. Original and new
input supports remain visible but are not propagated as a global physical
uncertainty envelope. Numerical time-error estimates and mass-balance audits
keep their existing conditional meaning.
