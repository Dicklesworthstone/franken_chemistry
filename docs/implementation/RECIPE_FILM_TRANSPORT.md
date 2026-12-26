# Recipe-derived finite-film transport

**DESIGN / implemented conditional annex slice.** The `recipe_film_migration` example carries an authored
PU recipe through physical batch binding, ideal network connectivity, optional declared bond scission,
and finite-volume film transport. The same original mass inventory reaches the transport solver; a
second user-authored film inventory is unnecessary.

This connects the existing recipe/network migration workflow to sealed, perfect-sink, finite-partition
receiver and evaporation boundaries. It supports external-only ingress from explicitly charged receivers,
including a recipe with exactly zero chemical sol. All outputs are **Estimated**, **unadmitted**, and
carry no grants. This is not an empirical material, tack or service-life prediction.

`fchem migrate recipe-history` takes the same arguments and gives the same record, with two differences.
It reads the recipe from a file only, and it refuses numbers that look like a wrong unit, such as the
0.3 kg/m³ of the synthetic example below. With `--history` it goes on to
[washing, wiping and new surroundings](RECIPE_FILM_HISTORY.md), which also lists these limits.

In `--select` the words `least` and `most` stand for the two ends of the mass range that the recipe
leaves a bin. With a single conversion the range is so narrow that a typed decimal hardly ever lies in
it. Use one of the words then.

## Run a complete synthetic example

Use the repository's pinned toolchain, build environment and resource envelope from `AGENTS.md`.
From the independent `annex/` workspace:

```bash
cargo build -j1 -p fchem-rung-meso --example recipe_film_migration

python3 - "${CARGO_TARGET_DIR:-target}/debug/examples/recipe_film_migration" <<'PY'
from pathlib import Path
import runpy
import subprocess
import sys

fixture = runpy.run_path("fchem-rung-meso/tests/recipe_film_migration_process.py")
arguments, _, _ = fixture["arguments"]()
binary = str(Path(sys.argv[1]).resolve())
subprocess.run([binary, *arguments], check=True)
PY
```

The fixture generator supplies every declaration; it does not run the example or install anything.
The native executable emits one JSON record. For the exact command-line grammar:

```bash
cargo run -j1 -p fchem-rung-meso --example recipe_film_migration -- --help
```

The synthetic input uses the existing
`fchem-rung-meso/tests/data/recipe-network-migration/illustrative-ratio.toml`.
Its 100-part triol and nominal index-100 HDI-trimer dose are bound to a 300 g physical batch.
The original chemical conversion is explicitly 1; uniform independent deletion of one quarter of
formed A–B bonds gives occupied bond probability 3/4. For ideal A3+B3 connectivity, the finite-branch
root is 1/3 and each precursor's sol fraction is 1/27. The selected chemical-sol total is therefore
1/90 kg, derived independently from the recipe dose.

The finite example uses a deliberately synthetic unit-volume film and equal-volume receiver, with
partition coefficient `K = c_receiver / c_film = 2`. At equilibrium one third of each selected mobile
mass remains in the film and two thirds enters the receiver. Thus the total mobile film mass tends
to 1/270 kg and receiver mass to 1/135 kg. The original 0.3 kg batch remains the **initial** mass record;
it is not a claim that current film mass remains unchanged after extraction. These artificial
transport scales are numerical integration fixtures, not suggested material parameters.

## Supply your own recipe and scenario

The command has three sections, in this order:

1. Recipe-derived inventory declarations: `--film-basis retained-batch SOURCE` (or `dried-batch SOURCE` with
   `--evaporated SLOT SOURCE` for each ingredient that has left completely, such as a solvent),
   `--inventory-source SOURCE`, network conversion/functionality/equivalent selections, optional
   `--scission` with `--scission-model uniform-independent-ab`, and complete mobile-bin declarations.
2. `--bound-pu --recipe FILE` followed by the physical binding options. Ratio recipes require
   `--batch-g`; residual water is explicit. `--recipe -` reads one bounded UTF-8 document from stdin.
3. `--film` followed by finite geometry, each species' selected total mass and D, sourced positive
   Gamma, both face boundaries, duration and numerical controls.

Before `--film`, `--network-bin` maps each generated precursor population to an explicitly declared
transport pseudobin. Non-network recipe ingredients require their existing `--excluded-bin` and/or
`--immobile-remainder` accounting. Optional water participation keeps its original model and mass
premises. The recipe batch, without what has evaporated, owns the film mass.

After `--film`, `--select ID TOTAL_MASS_KG D_M2_S SOURCE` chooses a uniform initial profile and a
diffusivity inside the original supports. Every active bin requires a selection, `--stable-gamma`,
and both substrate and top boundaries, even when its selected mass is zero. The existing
`FilmProblem::from_inventory` constructor enforces the common chemical-sol total as well as each
individual bin support. Selecting a point does not propagate all original uncertainty.

Transport-side `--film-mass-kg`, `--chemical-sol-mass-kg`, `--inventory-source` and `--bin` cannot
replace the original inventory, even if their numbers happen to agree. Recipe-bin diffusion support,
state, source and nonreacting assumptions also cannot be reauthored in the finite section. Exactly
zero-sol precursor bins retain their original assignment records and reserved IDs, although the
solver has no active species for them.

New external-only sources use `--external-bin`, transport-side diffusion semantics, their own support
and nonreacting declarations, and explicit face charges. They start outside the film with zero
initial film mass. Their IDs must differ from every recipe-owned bin, including an exactly absent
recipe-sol bin. Area and thickness determine cell volume and concentration; neither infers a new
batch mass or density.

The `--film` separator is recognized only at a recipe-option boundary. A filename, source or slot
value equal to `--film` remains a value. The recipe is compiled once; nested reports and finite
transport never reopen the file or reread stdin.

## Report and scientific limits

The top-level schema is `fchem.recipe-film-migration.v1`. It retains:

- `recipe_inventory`, schema `fchem.recipe-network-inventory.v1`: original design/candidate/route
  identities, physical batch, equivalent selection, initial chemical conversion, optional damage
  state, all precursor assignments, excluded-slot accounting, source declarations and uncertain mass
  supports.
- `film_transport`, the existing `fchem.film-migration.v1` report: initial selected profiles,
  unchanged inventory supports, fixed geometry, diffusion and Gamma premises, finite receivers,
  final cell masses, signed face transfers, and numerical/conservation diagnostics.
- `film_density`: the initial film mass divided by area × thickness, in kg/m³. Arithmetic on the
  inputs, to compare with a datasheet, not a predicted density.
- Original argument sections and explicit scope limits. Every model record remains Estimated and
  unadmitted, with an empty grants list.

The finite model assumes independent nonreacting transport bins, constant sourced mutual D over the
whole declared T/concentration/state domain, strictly positive Gamma, and the existing fixed-domain
kinematic premise. Finite receivers are well mixed. Scission is an independently declared initial
connectivity change; it does not infer exposure kinetics, reaction products or a fragment-size
distribution. A source string is provenance supplied by the caller, not independent verification of
the underlying evidence.

Local time-error estimates and conservation diagnostics are not certified temporal/spatial error
enclosures. The existing shared attempted-step limits and positivity/domain refusals still apply.
The adapter introduces no new transport, scission, reaction or thermodynamic law and does not silently
clip failed selections. A failure emits one typed `fchem.refusal.v1` record and exit status 2 without
a partial success report.

The standalone analytic `recipe_network_migration`, finite `film_migration`, and `film_history`
commands retain their input grammars. To continue the actual recipe-derived profile through washing,
drying, temperature or transport-phase changes and renewed exposure, use `recipe_film_history`.
The [recipe exposure-history guide](RECIPE_FILM_HISTORY.md) gives a complete control with one retained
inventory, cumulative material ledgers and a shared numerical attempt allowance.

## Verification targets and bead ownership

Focused integration targets, from `annex/`:

```bash
cargo test -j1 -p fchem-rung-meso \
  --test recipe_film_migration_cli \
  --test recipe_network_migration_cli \
  --test film_migration_cli

python3 fchem-rung-meso/tests/recipe_film_migration_process.py \
  "${CARGO_TARGET_DIR:-target}/debug/examples/recipe_film_migration"
```

The new Rust tests cover independent stoichiometric dosing and the exact A3+B3 scission sol oracle,
finite partition equilibrium, per-species conservation and positivity, identity/source retention,
external ingress into an exactly insoluble recipe, reserved absent-bin IDs, inventory/support
override refusals, missing and unknown bins, state mismatch, delimiter-like sources, typed exit
status and numerical work limits.

The native Python runner parses the actual process output as JSON, rejects nonfinite constants,
checks the same independent equilibrium and conservation oracle, tests Unicode/quote/backslash
escaping, verifies file/stdin equivalence, and exercises refusal/help exits. It runs an already-built
binary and does not build or install dependencies.

This is implementation evidence toward the existing **BD-190.08** finite-film profile/receiver
integration and **BD-353.10** recipe inventory end-to-end work. It also establishes the initial-state
boundary for **BD-354.08** cleaner/wipe/drying histories. Their complete scientific admission,
substrate, evidence and delivery requirements remain open; this adapter does not close those beads
or grant a root-workspace schedule admission.
