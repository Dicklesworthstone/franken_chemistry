# Recipe-driven chronological PCM recharge

The staged `recipe_foam_recharge` command connects a user-supplied `fchem.recipe.v1` file to the existing PU balance,
foam gas-loss support, capsule-core inventory, melting DSC budget and chronological population model. All chemistry
comes from the original recipe. All kinetics, applicability domains and transfer assumptions are supplied explicitly.

The result is conditional available capacity for a later complete melting scan. It retains the recipe and process
identities, complete capsule identity, source cards, physical mass basis, and every chronological stage. Scientific
status remains **Estimated and unadmitted**.

## Run the complete synthetic control

From the repository root, this executes the same explicit input used by the integration tests:

```bash
python3 - <<'PY'
import json
import subprocess

with open("docs/examples/recipe_foam_recharge_args.json", encoding="utf-8") as source:
    arguments = json.load(source)
subprocess.run([
    "cargo", "run", "--locked", "--manifest-path", "annex/Cargo.toml",
    "-p", "fchem-rung-meso", "--example", "recipe_foam_recharge", "--",
    *arguments,
], check=True)
PY
```

The JSON array is an argument list for replay, not a second scientific-input schema. It uses the repository's
`illustrative-visco-pcm-b.toml` recipe, two capsule-radius classes, finite growth, two ordered holds, and explicit
synthetic DSC and kinetic inputs. None of its values are acquired evidence. Its full melting capacity is
`15 g capsules × [0.8, 0.9] core share × [180, 190] J/g-core = [2160, 2565] J`.
The shell and foam matrix contribute no latent capacity. Recharge changes the available fraction of this original
inventory; it does not create a new inventory at each hold.

Get the complete bounded argument grammar with:

```bash
cargo run --locked --manifest-path annex/Cargo.toml -p fchem-rung-meso \
  --example recipe_foam_recharge -- --help
```

## Supply a different recipe and history

The arguments have two parts. Population and history declarations precede `--foam`; the remainder is the existing
foam command, ending in `--bound-pu --recipe FILE` and its physical recipe-binding declarations.

| Input | Meaning |
|---|---|
| `--population-binding` | Capsule slot and complete expected ingredient ID, recharge cycle, specimen state, and explicit transfer of the melting reference to this population/cycle |
| `--class` | Class name, exact latent-capacity share, sourced radius interval and specimen/class state |
| `--growth-linear` or `--growth-instantaneous` | One declared growth law per class, retained through all stages |
| `--stage` | Unique stage label, sourced duration and temperature; declaration order is chronological order |
| `--hazard` | One applicable class/stage card, including explicit volume, surface and nucleant contributions and their individual sources |
| `--thermal-reduction` | Driving-temperature location, full temperature/time domain, feedback and relaxation ceilings, and the declaration covering transitions |
| `--feedback-ratio`, `--relaxation-ratio` | Sourced supports for the thermal-reduction bounds |
| Foam arguments | Water reaction, CO2 retention/loss model, whole-batch route declaration where required, and the matching full-transition melting DSC card |
| Recipe-binding arguments | Original recipe path, physical batch mass when required, residual moisture and explicit inactive-slot premises |

Physical quantities retain their source kind and full interval. Source kinds describe caller declarations; they do
not authenticate a measurement or create a positive admission. Zero hazard contributions must still be declared.
Class shares are positive, sum exactly to one, and weight **melting capacity**, not capsule count.

The expected capsule ID includes core, shell and core-share support. Obtain it from the compiled recipe/foam record
for the recipe being queried; a stale identity refuses. The DSC core and melting scan must match the conserved core
inventory. Reference-scan and queried-cycle identities are separate, with their transfer assumption retained.

## Read the result

`foam` contains the original recipe/PU/foam record. `inventory` contains the physical feed, capsule and final-article
mass supports and the full melting budget. `population` and each stage's `class_cards` retain the complete supplied
radius, kinetic and growth data. Every stage trace reports class survival, crystallization, uncrystallized tails,
recovered latent fraction and next-melt capacity. `final` repeats the final chronological state for direct consumption.

Available and unrecharged capacity are reported independently in **J** and **J/g-final-article**. Their bounds share
the original recipe and gas-loss support; independently displayed marginal endpoints must not be recombined as
independent physical states. Changing CO2 retention changes the final-article denominator without changing the
conserved capsule-core mass. Growth cohorts and accumulated hazard survive stage boundaries.

## Supported scope

The path assumes a complete initial remelt, conserved classes/core inventory, and no subsequent remelting, leakage
or damage. Each class uses one growth law across the history; stage-specific hazard cards may change. Thermal and
kinetic applicability checks cover the supplied support and cumulative history.

Missing class/stage cards, stale material identities, wrong DSC branch/core, unsupported timing or domains, and work
envelope violations refuse. Selected composition points and correlated latent segments also refuse because this
consumer does not yet retain their extra conditioning. It returns neither a capsule-integrity estimate nor a
heat-flow, cooling-duration or cycling-durability prediction.
