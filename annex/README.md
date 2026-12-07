# Staged Milestone Annex (`annex/`)

`annex/` is excluded from the root Cargo workspace (`Cargo.toml` `exclude = [..., "annex"]`) while M0 closes and M1/M2 remain gated under `registries/schedule.toml`.

Contains accretive crates harmonized from `origin/main` (`2f66c09`) ahead of their scheduled milestone opening:
- `fchem-rung-network/`: M1 (`G-WEDGE-00` opens M1; minimal closed-form step-growth network statistics, gel point, Miller–Macosko recursion, scission, DiBenedetto Tg, plateau shear, `j0_network`).
- `fchem-rung-meso/`: M2 (`G-WEDGE-01` opens M2; two-phase conductivity bounds, thermal contact effusivity diagnostics, cellular scaling, foam thermal diagnostics, isothermal & multi-stage capsule PCM recharge).

Note: M0 accretive capabilities from `origin/main` (`fchem-formula` exact rational reaction solver & isotope conservation; `fchem-molgraph` `Molecule::formula` projection; `fchem-formulation` foam/PCM/bound-PU kernels) live directly inside the active M0 crates under `crates/`.

## Run the staged kernels

The annex is an independent Cargo workspace with a checked-in lockfile. It uses the
current core crates by path and the same exact FrankenSim Git revision as the root
workspace. Run from the repository root with `--manifest-path annex/Cargo.toml`:

```bash
cargo test --locked --manifest-path annex/Cargo.toml --workspace --all-targets
cargo run --locked --manifest-path annex/Cargo.toml -p fchem-rung-network --example j0_network
cargo run --locked --manifest-path annex/Cargo.toml -p fchem-rung-network --example network -- --help
cargo run --locked --manifest-path annex/Cargo.toml -p fchem-rung-meso --example j0_thermal
cargo run --locked --manifest-path annex/Cargo.toml -p fchem-rung-meso --example j0_foam_recharge -- --time 600
```

These examples return one JSON line, with sourced inputs, units and typed refusals.
Successful calculations and help exit 0; refusals exit 2. The root workspace and
schedule remain unchanged: a runnable staged kernel does not open M1/M2 or admit a
physical claim. Model results remain `Estimated` and unadmitted.

| Capability | Entry point | Scope |
|---|---|---|
| Recipe to gel point, sol fraction and chemical network statistics | `j0_network`, `network` | Declared equal-reactivity, tree-like A–B step growth; includes water accounting and excluded feed |
| Chemical, trapped-entanglement and temporary plateau members | `network` with optional entanglement flags | Explicit linear-precursor contour fractions, sourced precursor plateau and junction constraint factor, matching dry-volume and thermal/frequency reference |
| Random-bond scission and reverse gel | `j0_network -- --scission LOW HIGH`, `network` | Independent cleavage of initially formed A–B bonds; no hydrolysis kinetics inferred |
| Conversion-dependent glass transition | `cure_tg` | Sourced DiBenedetto endpoint parameters and a declared single-phase applicability domain |
| Conductivity, thermal contact and cellular scaling | `thermal`, `foam_thermal`, `j0_thermal` | Each member preserves its declared regime and refuses unsupported extrapolation |
| Population recharge and chronological memory | `recharge`, `recharge_history`, `j0_recharge` | Nucleation, finite growth, slow tails and prescribed thermal stages; no invented capsule-integrity estimate |
| Recipe-bound available PCM melting capacity | `recipe_foam_recharge`, `j0_foam_recharge`, `pcm_inventory::BoundPcmRecharge` | User recipes, sourced population/stage cards, full formulation/capsule/DSC binding, total J and J/g final article, and original inventory retained across stages |
| Species-resolved film release through depletion | `migration --model finite-slab`, `j0_network_migration --model finite-slab` | Constant mutual diffusion, one absorbing face and one sealed face, conserved bin inventories and constrained uncertainty |
| User recipe to network, mobile inventory and film release | `recipe_network_migration` | Original physical batch and recipe/route identities; explicit precursor maps, excluded-slot mobile/immobile accounting, supported mutual diffusion and shared sol uncertainty |

`network --help` describes the entanglement declarations; the network
[contract](fchem-rung-network/CONTRACT.md#trapped-entanglements-and-relaxing-response)
states the equations and reference-volume requirements. The meso
[contract](fchem-rung-meso/CONTRACT.md) describes each thermal and recharge model.
The built-in journeys are illustrative or explicitly synthetic controls, not
acquired measurements or qualified recipes.

## Shared recipe and process adapters

`support/formulation/` keeps the example grammar connected to the current
`FormulationSpec`, PU, foam and DSC APIs. A formulation identity is always computed
from the current typed recipe; opaque grades never stand in for molecular water.
Unsupported partial nonvolatile fractions and legacy inline polymer moments refuse
instead of silently changing the recipe.

Detailed process declarations now bind to the core version-2 `ProcessRoute`:
mixing duration/speed, foam pressure/duration, cut dimensions, explicit package
inputs, exact split fractions, consume-once merges and environmental setpoint
knots all contribute to the route and candidate identities. `DeclaredRoute`
retains its separate transcript identity too. Whole-feed application and cure
routes that already had a complete version-1 encoding keep those original bytes.
These records specify commanded actions and material flow; they do not establish
that a batch executed the route or predict its achieved state.
