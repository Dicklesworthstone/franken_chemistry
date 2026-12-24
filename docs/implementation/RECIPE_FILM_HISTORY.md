# Recipe-derived exposure histories

**DESIGN / conditional annex slice.** `recipe_film_history` extends
[recipe-derived finite transport](RECIPE_FILM_TRANSPORT.md) through ordered washing, receiver
replacement, drying and re-exposure. The original authored recipe, physical batch and optional
initial network-scission state remain attached to the actual evolving film. All results remain
**Estimated**, **unadmitted**, with no operation grants.

## Run the complete synthetic chronology

Use the pinned toolchain, build environment and resource envelope in `AGENTS.md`. From `annex/`:

```bash
cargo build -j1 -p fchem-rung-meso --example recipe_film_history

python3 - "${CARGO_TARGET_DIR:-target}/debug/examples/recipe_film_history" <<'PY'
from pathlib import Path
import runpy
import subprocess
import sys

fixture = runpy.run_path("fchem-rung-meso/tests/recipe_film_history_process.py")
arguments, _, _ = fixture["arguments"]()
subprocess.run([str(Path(sys.argv[1]).resolve()), *arguments], check=True)
PY
```

`fchem migrate recipe-history` takes the same arguments and gives the same record, but reads the
recipe from a file only. The [annex README](../../annex/README.md) has an example. Without
`--history` it gives the record of `recipe_film_migration`. It refuses a film whose batch, area and
thickness give less than 10 or more than 25,000 kg/m³, a temperature below 150 K, and a substrate,
surface or counterface that would lie more than 1 m thick on the film, because a wrong unit is the
likeliest cause of each. A volume in litres stays unnoticed if it gives less than that.

If a substance moves fast, rounding can add up to more than the mass balance allows, and the history is
refused. Use fewer cells then. An example is the README film with 10⁻¹² m²/s for both substances, where
half of the foil is replaced after 30 days and 30 more days follow. 32 cells are refused there, 8 as well, and 4 are
enough, because the substances are spread evenly anyway.

Too few cells make the amounts of a slow substance too small. The answer says that this error is not
enclosed, but gives no estimate of it. If a cloth lies on the README film from the start, this is what is
missing after 30 days, compared with the series solution:

| Diffusion coefficient | 8 cells | 16 cells | 32 cells | 64 cells |
|---|---|---|---|---|
| 2·10⁻¹⁶ m²/s | 0.5% | 0.1% | 0.03% | 0.01% |
| 10⁻¹⁷ m²/s | 11% | 2.5% | 0.6% | 0.15% |

To check a history, run it again with twice as many cells. The two answers should agree.

This emits one `fchem.recipe-film-history.v1` JSON record. The complete grammar is available with:

```bash
cargo run -j1 -p fchem-rung-meso --example recipe_film_history -- --help
```

The native fixture starts with the same independently dosed 300 g A3+B3 recipe and optional initial
one-quarter bond scission as the finite-transport integration fixture. Each selected sol bin first
approaches its finite receiver's equilibrium. It then replaces half the well-mixed receiver,
continues transport, retires the used liquid, dries into an explicit zero-ambient evaporation
boundary, retires the collected vapour, and contacts a new receiver charged with 0.01 kg of that
same named bin. Four 100 s segments give a 400 s history.

These are synthetic numerical fixtures. The new receiver's charge is an explicit addition to the
ledger. It never restores the original film profile or makes previously wiped, retired or
evaporated material available for reinjection.

## Ordered input and retained state

Supply the complete `recipe_film_migration` arguments, then `--history` and at least one action.
The existing finite-history grammar is shared:

| Action | State change |
| --- | --- |
| `--replace-receiver FACE FRACTION SOURCE` | Removes the stated well-mixed receiver fraction into the wiped ledger and replaces its carrier with clean material of the same volume. Film cells stay unchanged. |
| `--advance DURATION_S` | Continues the actual cell profile and current receiver amounts using the active transport phase. |
| `--change-boundary FACE SOURCE ... --end-boundary` | Requires a complete boundary map for every active species on that face; retires old endpoint contents under their old declaration and records any explicit new receiver charges. |
| `--change-conditions TEMPERATURE_K SOURCE FIXED_GEOMETRY_PREMISE ... --end-conditions` | Retains all amounts, receiver roles/volumes, D and Gamma while explicitly changing supported temperature and interface conditions. |
| `--change-transport TEMPERATURE_K SOURCE FIXED_GEOMETRY_PREMISE ... --end-transport` | Requires a complete sourced D/Gamma phase and both retained face conditions for every active species. Actual amounts and the original recipe remain unchanged. |

A conditions or transport block must declare both faces for every active species. A boundary-change
block must declare every species on its selected face. Missing, duplicate, unknown, mismatched or
unterminated declarations refuse. Boundary grammar and phase input details are in `--help`.

The recipe is compiled once, including `--recipe -` stdin, and initial transport runs once.
`FilmHistory::from_evolution` imports the resulting profile, receivers, numerical receipts and
already-consumed work. Every later action operates on that live state. Delimiters are recognized
only at option boundaries: source strings, slot names and filenames spelling `--film` or
`--history` remain values.

## Conservation and numerical work

For every named mobile bin, the reported history maintains:

```text
current film + current receivers + wiped + retired
    = original accounted mass + explicitly introduced receiver charges
```

Wiping, retirement, new charge and signed transport remain separate fields. Finite receivers may
return material to the film; retired sinks or vapour collectors cannot. The original full physical
batch mass continues to identify the initial recipe binding, not the current total mass after
material transfer.

The initial `--time-control` maximum attempts is shared across all species and every segment,
including the initial evolution. Accepted and rejected attempts are counted. Changing a boundary
or splitting a long exposure into many advances cannot reset that allowance. The existing hard
100000-attempt limit and 128-event limit also remain in force, with the initial advance counted
as an event.

The library adds `FilmHistory::advance_with_cumulative_budget`, which subtracts recorded work
before delegating to the existing evolution loop. Its zero remaining allowance is handled by the
same solver logic: zero-duration, zero-rate and other identity evolutions use no attempts, while
an active evolution refuses. The existing `FilmHistory::advance` retains its per-segment-control
semantics and shared hard cap for existing library callers. Both command-line history workflows
use the cumulative method with their original controls.

No individual event gets a fresh film solve or a separately authored mass inventory. A failed
history returns one typed `fchem.refusal.v1` record with exit code 2 and no partial success record.

## Report and scope

The top-level `initial` field is the complete `fchem.recipe-film-migration.v1` record, including
original recipe/candidate/route identities, physical mass binding, excluded ingredients, precursor
assignments, optional initial scission, diffusion declarations and uncertainty supports.

The `history` field preserves the existing `fchem.film-history.v1` shape: its own `initial` is the
ordinary `fchem.film-migration.v1` record, equal to the outer `initial.film_transport` projection.
These records are projected from the same already evolved state; no JSON is parsed and no recipe,
inventory or solver is rerun to produce them. Ordered events retain their source declarations,
physical times, previous and active boundary/phase conditions, introduced/removed amounts and
numerical diagnostics.

The model remains independent nonreacting transport in a fixed geometry, with explicitly sourced
constant mutual D and strictly positive Gamma on each phase's complete supported domain.
Temperature changes are imposed conditions, not a solved thermal trajectory. A new D declaration
does not infer a D(T) law between phases. Initial scission is not continuing degradation, hydrolysis
kinetics or a fragment-size prediction. No swelling, empirical admission, tack verdict or service
life is inferred. Original uncertain supports are preserved but the selected trajectory does not
propagate all their uncertainty; local error diagnostics are not certified total-error enclosures.

## Verification and bead relationship

Focused checks, from `annex/`:

```bash
cargo test -j1 -p fchem-rung-meso \
  --test recipe_film_history_cli \
  --test recipe_film_migration_cli \
  --test film_history_cli \
  --test film_history

python3 fchem-rung-meso/tests/recipe_film_history_process.py \
  "${CARGO_TARGET_DIR:-target}/debug/examples/recipe_film_history"
```

The new integration tests exercise cleaner ingress into an exactly insoluble physical recipe,
partial washing, exposed drying, explicit recharging, exact profile continuation, every mass-ledger
component, independent A3+B3 scission inventory, sourced temperature and diffusion phases,
delimiter-like source values and typed refusal paths. Budget regressions require active work to
refuse at the exhausted original limit while zero-time and zero-rate continuations still succeed;
another case checks one smaller allowance across two species and multiple positive-time stages.

The native process runner parses real JSON, checks chronological event order and independent mass
and equilibrium oracles, verifies escaping and file/stdin equivalence, and verifies cumulative-budget
refusal. It uses an already-built binary and installs nothing.

This supplies a usable recipe-to-history path toward **BD-190.08**, **BD-353.10** and **BD-354.08**.
Their remaining empirical evidence, admission, delivery and substrate requirements remain open.
This feature does not close those beads or grant root-workspace schedule admission.
