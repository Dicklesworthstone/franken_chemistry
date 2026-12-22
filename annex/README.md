# Staged Milestone Annex (`annex/`)

`annex/` is excluded from the root Cargo workspace (`Cargo.toml` `exclude = [..., "annex"]`) while M0 closes and M1/M2 remain gated under `registries/schedule.toml`.

Contains staged crates ahead of their scheduled milestone opening:
- `fchem-rung-network/`: M1 (`G-WEDGE-00` opens M1; minimal closed-form step-growth network statistics, gel point, Miller–Macosko recursion, scission, DiBenedetto Tg, plateau shear, `j0_network`).
- `fchem-rung-meso/`: M2 (`G-WEDGE-01` opens M2; two-phase conductivity bounds, thermal contact effusivity diagnostics, cellular scaling, foam thermal diagnostics, isothermal & multi-stage capsule PCM recharge).
- `fchem-durability/`: M2 (declared-extent reactive migrant inventories, bound network groups, ten transition kinds, exact water/reaction/transfer accounting and persistent damage records; BD-354 remains partial).
- `fchem-cli/`: the staged `fchem` binary (FW-51.08). One command for the working examples in these crates and in the
  core crates.

Note: M0 accretive capabilities from `origin/main` (`fchem-formula` exact rational reaction solver & isotope conservation; `fchem-molgraph` `Molecule::formula` projection; `fchem-formulation` foam/PCM/bound-PU kernels) live directly inside the active M0 crates under `crates/`.

## Try it

Build the command once, from the repository root:

```bash
cargo build --release --locked --manifest-path annex/Cargo.toml -p fchem-cli
alias fchem=annex/target/release/fchem
```

Then try a first session:

```bash
fchem --help
fchem formula balance C3H8 O2 --to CO2 H2O
fchem formulate recipe crates/fchem-formulation/tests/data/recipes/illustrative-2k-pu-a.toml
fchem network --illustrative
fchem compare index crates/fchem-formulation/tests/data/recipes/illustrative-2k-pu-a.toml \
  annex/fchem-cli/examples/inputs/illustrative-2k-pu-index-108.toml
fchem durability screen data/journeys/j-b-02-coating-refusal/tasks/TASK-J-B-02-01.req
fchem explain FCHEM-DUR-SERVICE-LIFE
```

The balance gives `C3H8 + 5 O2 → 3 CO2 + 4 H2O`. The durability question is refused, with the measurements that would
answer it. That is a normal result, and the exit code is 2.

`compare` asks whether the datasheets can tell two recipes apart. These two aim for index 105 and 108. From separate
lots the datasheet ranges leave the order open, and the result names the assay that would settle most of its range. If
both batches draw every ingredient from the same lots, the second recipe is always higher. Add `--shared SLOT` for each
such ingredient.

`compare latent` asks the same about the heat that phase-change capsules can store per gram, from the ranges of your DSC
scans. It gives an upper limit for each recipe. It does not say which one feels cooler.

In a terminal each result prints as a table that leads with the answer. Pipe it, or add `--format json`, for one JSON
line with every input, digest and derivation. `fchem VERB --help` shows a verb's flags and an example that runs.

Every result says `NoClaim`, `Estimated` or `Refused`, and `not admitted`. Nothing here is validated against a
measurement. The [crate contract](fchem-cli/CONTRACT.md) lists what the staged build leaves out.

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

The mesoscale crate uses the interval type, π bracket and bounded decay from
`fchem_elements::enclosure`. Recipe reports hash the original UTF-8 documents. The
route transcript retains its own versioned digest even when a command has no
compiled route. These paths keep direct FrankenSim dependencies within the §41.4
owners. Film integration tests evaluate their independent analytic references with
host math at the existing tolerances. They provide no cross-ISA replay guarantee.

| Capability | Entry point | Scope |
|---|---|---|
| Recipe to gel point, sol fraction and chemical network statistics | `j0_network`, `network` | Declared equal-reactivity, tree-like A–B step growth; includes water accounting and excluded feed |
| Chemical, trapped-entanglement and temporary plateau members | `network` with optional entanglement flags | Explicit linear-precursor contour fractions, sourced precursor plateau and junction constraint factor, matching dry-volume and thermal/frequency reference |
| Random-bond scission and reverse gel | `j0_network -- --scission LOW HIGH`, `network` | Independent cleavage of initially formed A–B bonds; no hydrolysis kinetics inferred |
| Conversion-dependent glass transition | `cure_tg` | Sourced DiBenedetto endpoint parameters and a declared single-phase applicability domain |
| Whether a mixture stays one phase | `phase_stability`, `migration::phase_tpd` | Binary or ternary Flory–Huggins feed with declared segment counts and interactions; proves a split or global stability over their ranges, including splits a local spinodal check misses, or refuses `FCHEM-CLM-BOUND-UNPROVEN` |
| Conductivity, thermal contact and cellular scaling | `thermal`, `foam_thermal`, `j0_thermal` | Each member preserves its declared regime and refuses unsupported extrapolation |
| Population recharge and chronological memory | `recharge`, `recharge_history`, `j0_recharge` | Nucleation, finite growth, slow tails and prescribed thermal stages; no invented capsule-integrity estimate |
| Population crystallization with thermal feedback | `coupled_recharge`, `pcm_coupled::coupled_recharge` | Experimental common-temperature subset with instantaneous or sourced finite linear growth; separate nucleation/growth states, retained cohorts across bath changes, sourced exotherm and sensible capacity, finite bath conductance and numerical energy audit |
| Recharge against a warming finite receiver | `finite_bath_recharge`, `pcm_coupled::coupled_recharge_finite_bath` | One sourced constant-capacity receiver retained across contact stages; specimen/receiver temperatures and separate energy ledgers evolve together; sub-ulp receiver changes remain visible |
| Recipe-bound coupled recharge and next-melt capacity | `recipe_coupled_recharge`, `pcm_coupled_inventory::PcmRecipeThermalInventory` | Prescribed or retained finite receiver; separate crystallization/melting DSC records; original recipe/weighing supports, conserved core exotherm, whole-article sensible capacity and independently allocated next-melt capacity; bound checkpoint continuation |
| Recipe-bound available PCM melting capacity | `recipe_foam_recharge`, `j0_foam_recharge`, `pcm_inventory::BoundPcmRecharge` | User recipes, sourced population/stage cards, full formulation/capsule/DSC binding, total J and J/g final article, and original inventory retained across stages |
| Species-resolved film release through depletion | `migration --model finite-slab`, `j0_network_migration --model finite-slab` | Constant mutual diffusion, one absorbing face and one sealed face, conserved bin inventories and constrained uncertainty |
| User recipe to network, mobile inventory and film release | `recipe_network_migration` | Original physical batch and recipe/route identities; optional sourced random-scission state, explicit precursor maps, excluded-slot mobile/immobile accounting, supported mutual diffusion and shared sol uncertainty |
| User recipe to finite film profiles and contacting receivers | `recipe_film_migration` | Same original recipe/network/scission inventory; explicit selected profiles, both face boundaries, finite partition receivers and new external ingress; original support/source declarations cannot be overwritten |
| Recipe-derived cleaner, wash, drying and renewed exposure histories | `recipe_film_history` | Original recipe and actual finite-film state retained; explicit receiver, boundary, temperature and D/Gamma phase changes; removed/retired/introduced mass closes on one ledger and advances share one attempt budget |
| Wetting, receiver changes and subsequent drying | `film_history` with `--change-boundary` blocks | Actual film profile and flux history retained; retired liquid/sink/vapour material and introduced receiver charges close separately on both faces |
| Temperature cycles with the same contacting receivers | `film_history` with `--change-conditions` blocks | Imposed uniform temperature and sourced K/h changes preserve live amounts; complete face/species declarations, original constant-D domain and explicit fixed-geometry premise |
| Temperature histories with independently sourced diffusion phases | `film_history` with `--change-transport` blocks | New D/Gamma supports and explicit selections, both retained faces, whole-trajectory domain checks, unchanged physical inventory and cumulative ledgers |
| Reactive migrant histories from a file or stdin | `migrant_ledger --input PATH|-` | Exact molar reactions and binding, six free reservoirs plus bound groups, one water inventory, explicit laws/reversibility, separate persistent damage and full JSON-lines balances |
| Reaction checkpoint to molecular film transport | `migrant_film --ledger PATH|- --transport PATH|-` | Exact checkpoint binding, neutral molecular diffusion in mol, finite receivers, explicitly retained material and numerical species/element/isotope balances |
| Reacted molecular profiles through extraction, carrier replacement and drying | `migrant_film` with an ordered `history` tail | Current profiles and the shared water inventory continue; removed and retired material stay accounted, new charges are explicit, and original reaction receipts and damage remain unchanged |
| Booked bond loss to surviving network statistics | `migrant_ledger` with explicit `network` and `bond-population` declarations | One bound group per initially formed A–B edge, uniform independent deletion, exact census binding, original-precursor sol/strand statistics and reverse-gel threshold |
| Booked cleavage to damaged-state permanent shear | `migrant_ledger` with `plateau` cards/queries | Checkpoint-bound dry reference, measured Tg and applicability, existing affine/phantom network mechanics, optional explicitly mapped retained mass; no automatic lifetime or tack |

`network --help` describes the entanglement declarations; the network
[contract](fchem-rung-network/CONTRACT.md#trapped-entanglements-and-relaxing-response)
states the equations and reference-volume requirements. The meso
[contract](fchem-rung-meso/CONTRACT.md) describes each thermal and recharge model.
The built-in journeys are illustrative or explicitly synthetic controls, not
acquired measurements or qualified recipes.

The [coupled recharge guide](../docs/implementation/COUPLED_RECHARGE.md) supplies
an explicit synthetic recalescence and cooling history. This stages part of the
M3 thermal-feedback research lane without opening its schedule or admission
gates. Its crystallization exotherm is a separately sourced input; the existing
recipe-bound melting capacity is not silently reused as released heat.
The [recipe finite-receiver guide](../docs/implementation/RECIPE_FINITE_BATH_RECHARGE.md)
connects that conserved inventory to an evolving thermal receiver, including
jointly weighed articles and counted observations.

## Reactive migrant histories

Run a user-authored inventory and ordered transitions with the staged durability
command. For example, this declared hydrolysis control consumes 0.2 mmol of
ester and water, then transfers 0.05 mmol of the acid product to a wipe:

```sh
cargo run --locked --manifest-path annex/Cargo.toml -p fchem-durability \
  --example migrant_ledger -- \
  --input annex/fchem-durability/examples/inputs/hydrolysis.ledger
```

The [input guide](fchem-durability/examples/README.md) documents the file/stdin
format and includes cleaner extraction followed by drying, reversible network
binding, and all six mobile reservoirs. Each JSON line preserves the declared
sources, laws, direction, exact extent and resulting inventory; the final record
includes separate transfer/binding/reaction balance rows and persistent residue.
Extents are supplied inputs, not predicted kinetics. The [durability contract](fchem-durability/CONTRACT.md)
states the conservation rules, limits and remaining coupling/admission work.

The [molar exposure-history guide](../docs/implementation/MOLAR_FILM_HISTORY.md)
connects that exact checkpoint to successive extraction and drying stages.
Its synthetic example preserves the evolving film profile while changing the
contacting environment. Carrier replacement adds none of the tracked molecules;
a fresh charge of tracked water requires an explicit new boundary declaration.

An optional network declaration connects the booked loss of explicitly mapped
initial A–B bonds to the existing scission solver. The
`network-scission.ledger` example follows two hydrolysis extents through the
conditional reverse-gel point while retaining water and all reaction products.
It requires an exact initial bond census and an explicit uniform-independent
deletion premise. Precursor-internal or pendant cleavage, binding, repair and
unclassified changes to the mapped network refuse. Network sol shares retain
the original precursor mass basis; they do not establish actual extractables.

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
