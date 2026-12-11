# Continue a reacted film through extraction and drying

The staged `migrant_film` command can carry the same molecular film profile
through successive passive exposures. Start with an accepted exact reaction
ledger, run a finite-receiver extraction, replace carrier or change the
contacting environment, and continue diffusion from the calculated profile.
Original reaction products, the shared water identity, previously removed
material and persistent damage remain attached to the result.

This is a selected **Estimated, unadmitted** scenario. Reaction extents and
transport properties are supplied inputs. No reaction or binding continues
during transport, and numerical endpoints do not become exact reaction records.

## Run the complete synthetic example

From the repository root, using its pinned toolchain:

```sh
cargo run --locked --manifest-path annex/Cargo.toml -p fchem-durability \
  --example migrant_film -- \
  --ledger annex/fchem-durability/examples/inputs/hydrolysis.ledger \
  --transport annex/fchem-durability/examples/inputs/hydrolysis-film-history.transport
```

The ledger books a supplied hydrolysis extent and an acid wipe. The transport
document then specifies four neutral molecular species: remaining ester, water,
acid and alcohol. Its geometry and coefficients are explicitly synthetic controls.
The sequence is:

1. Extract for 3,600 seconds into a finite, initially clean contacting medium.
2. Replace half of that well-mixed carrier, booking the removed molecules as wipe material.
3. Continue extraction for 1,800 seconds from the current cell profile.
4. Drain the liquid, preserving its remaining contents as retired medium.
5. Dry for 7,200 seconds with explicitly supplied evaporation laws for water and
   alcohol. Ester and acid have sealed top boundaries during this stage.

The numerical elapsed time is 12,600 seconds. This is an authored exposure
duration, not a prediction of coating lifetime. No tack or mechanical acceptance
is inferred from the remaining material.

Either input may be `-` for stdin, but both cannot consume the same stdin stream.
The existing single-segment transport document remains supported unchanged.

## Describe a history

Keep the complete `fchem.molar-film.v1` declaration, including `duration`,
`control`, every molecular profile, diffusion support and both initial faces.
Append a line containing `history`. Lines after it are chronological actions:

```text
history
advance | SECONDS
replace-receiver | substrate/top | FRACTION | SOURCE
change-boundary | substrate/top | SOURCE
... one existing boundary row for every transported species at that face ...
end-boundary
advance | SECONDS
```

Blank lines and whole-line comments are allowed. The same pipe-delimited
`sealed`, `sink`, `partition` and `evaporating` rows used for the initial model
declare a changed boundary. Every row in a boundary block names the block's
face. Missing species, duplicates, nested blocks, an unmatched terminator and
unsupported fields refuse. Initial declarations cannot be inserted into a history.

### Continue for a specified duration

`advance` starts from the current numerical cell and receiver amounts. It retains
the original exact source declarations, diffusion coefficients, geometry,
temperature and state. It does not redistribute the current bulk uniformly or
recreate an earlier receiver charge. The original `control` applies to every
segment; solver attempts accumulate across all species and all advances.

### Replace carrier without supplying tracked molecules

`replace-receiver` requires a finite non-vapour receiver and a fraction between
zero and one. It removes the same fraction of each tracked species from the
well-mixed receiver. The remaining liquid has the same declared volume after
replacement with a carrier containing **none of the tracked species**. Film
cells, elapsed time and cumulative film-interface flux are unchanged by this
instantaneous action. The removed amounts remain in the wipe ledger.

When water is tracked, this operation is **not a fresh-water refill**. To supply
water or another tracked molecule, replace the entire contacting environment
with `change-boundary` and declare the incoming amount explicitly. Partial
refilling with an arbitrary tracked composition is outside this slice.

### Change the contacting environment

For example, a top drying boundary for tracked water has this form:

```text
change-boundary | top | independently specified drying exposure
evaporating | water | top | 0 | 1/1000000 | 0 | illustrative | supplied effective transfer coefficient
... boundary rows for every other transported species ...
end-boundary
```

The evaporation fields are species, face, initial vapour moles, transfer
coefficient in m/s, ambient concentration in mol/current-m³, input kind and
source. Ambient concentration must be exactly zero for the supported law. The
command does not infer vapour pressure, latent heat, gas partitioning or volatility.

The old face inventory is retired in full, even when the new boundary has the
same role and volume. A new partition receiver introduces its separately
declared exact charge. That charge is additional material, never a reuse of a
retained or retired checkpoint entry. Its concentration must fit the original
sourced diffusion domain. A shared named receiver must have one physical volume
across species and cannot supply duplicate independent face compartments for
the same species.

## Read the result

Stdout remains JSON Lines. The accepted reaction-ledger records appear first,
followed by the existing `fchem.migrant-film.v1` initial transport record. A
successful continuation appends one `fchem.migrant-film-history.v1` record.
That final record contains:

| Field | Meaning |
|---|---|
| `species[].cell_amounts_mol` | Current numerical cell profile, in mol |
| `species[].substrate_mol`, `top_mol` | Live face-compartment amounts only |
| `species[].wiped_by_face_mol` | Removed carrier material, substrate then top |
| `retired` | Detached receiver/collector amounts with their former physical roles and event indices |
| `introduced` | Exact separately declared incoming charges and their sources |
| `species[].face_net_transfers_mol` | Cumulative signed transfer out of the film; ingress is negative |
| `numerical_species_balance` | Exact initial + introduced totals against all numerical compartments |
| `numerical_element_balance` | The corresponding element and explicit-isotope reconciliation |
| `events` | Ordered advances, replacements and boundary changes, with numerical diagnostics and boundary sources |
| `attempted_steps`, `max_attempts` | Work consumed and the original shared attempt cap |

Per-species `accounted_mol` covers the transport compartments, including removed
and retired material. The complete-inventory balance also includes exact entries
retained outside transport, such as an earlier wipe, bound groups or retained ions.
Neutral-only transport leaves charge and opaque mass unchanged. The complete
original checkpoint remains in the binding, with its ledger and persistent residue.

The library's `amount_mol(species, location)` aggregates all current, retained
and retired amounts under the named location. For example, retired liquid stays
under `medium` after a vapour boundary becomes active. Use the live face getters
when asking how much remains in the current receiver alone. `water_amount_mol`
uses the same inventory and never introduces a second water store.

If an action refuses, the process exits 2 and emits a typed refusal identifying
the action. Earlier successful records remain valid, but no completed-history
record is emitted. All returned history operations are immutable: a refusal
does not mutate the caller's previous state.

## Scope and checks

The model keeps fixed geometry, uniform temperature, the declared state and
sourced constant mutual diffusivity for each independent neutral species.
Changed temperature or diffusivity phases, swelling, electrochemical transport
and simultaneous reaction–diffusion remain outside this API. A local time-error
estimate and numerical conservation residuals do not certify spatial error,
physical validity or complete source uncertainty. Full BD-190/BD-354 admission
and the M1/M2 workspace gates remain open.

Histories permit at most 128 events including the initial duration; even a
zero-duration advance consumes an event slot. Splitting a history cannot refresh
its accepted-segment work cap. Failed attempts still require the outer runtime's
resource accounting.

Focused regression targets are `molar_history` in `fchem-rung-meso` and
`film_history` / `migrant_film_history_cli` in `fchem-durability`. The existing
`molar_film`, `film_transport` and `migrant_film_cli` targets check the shared
solver and unchanged single-segment path. To run the focused suites:

```sh
cargo test --locked --manifest-path annex/Cargo.toml -p fchem-rung-meso \
  --test molar_history --test molar_film
cargo test --locked --manifest-path annex/Cargo.toml -p fchem-durability \
  --test film_history --test film_transport --test migrant_film_history_cli --test migrant_film_cli
cargo build --locked --manifest-path annex/Cargo.toml -p fchem-durability --example migrant_film
python3 annex/fchem-durability/tests/migrant_film_history_process.py \
  --bin annex/target/debug/examples/migrant_film --work-dir /path/to/retained-test-output
```

If `CARGO_TARGET_DIR` is set, use that directory's `debug/examples/migrant_film`
path instead. The process runner keeps its input/output files for inspection.
These tests require a usable native pinned toolchain; Rust syntax checks alone
are not execution evidence or a scientific-admission gate.
