# Continue a reacted film through extraction and drying

The staged `migrant_film` command can carry the same molecular film profile
through successive passive exposures. Start with an accepted exact reaction
ledger, run a finite-receiver extraction, replace carrier or change the
contacting environment, supply explicitly declared incoming molecules, and
continue diffusion from the calculated profile.
Original reaction products, the shared water identity, previously removed
material and persistent damage remain attached to the result.

This is a selected **Estimated, unadmitted** scenario. Reaction extents and
transport properties are supplied inputs. No reaction or binding continues
during transport, and numerical endpoints do not become exact reaction records.

## Run the complete synthetic example

From the repository root, using its pinned toolchain:

```sh
timeout 850 cargo run -j 1 --locked --manifest-path annex/Cargo.toml -p fchem-durability \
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

The companion input `hydrolysis-film-refill.transport` uses the same sequence
with an explicit partial water-bearing carrier refill. Supply that filename as
`--transport` to retain half the existing bath and introduce a separately
declared total of `1/100000 mol` water. The example's carrier is explicitly
synthetic; its water amount is not inferred from its volume or density.

Either input may be `-` for stdin, but both cannot consume the same stdin stream.
The existing single-segment transport document remains supported unchanged.

## Heat the film without draining the bath

Use [hydrolysis-film-phases.transport](../../annex/fchem-durability/examples/inputs/hydrolysis-film-phases.transport)
to keep the same liquid in contact with the film through two temperature changes.

```sh
timeout 850 cargo run -j 1 --locked --manifest-path annex/Cargo.toml -p fchem-durability \
  --example migrant_film -- \
  --ledger annex/fchem-durability/examples/inputs/hydrolysis.ledger \
  --transport annex/fchem-durability/examples/inputs/hydrolysis-film-phases.transport
```

The control starts at 300 K. At 60, 120 and 180 seconds it replaces a fraction
of the bath and adds `1/5000 mol` of water each time. At 180 seconds it switches
to a new set of diffusion coefficients at 330 K. At 240 seconds it imposes
340 K and halves the water partition coefficient. The run ends at 300 seconds.
The total water across film, receiver and withdrawn material should be
`3/10000 + 3 × 1/5000 = 9/10000 mol`. Neither temperature change moves material.

The decimal withdrawal fraction `0.3333333333333` is intentional. Each refill
increases the size of the exact denominator. Let `C` bound the prior concentration
on the film basis, `f` be the withdrawn fraction and `a = incoming_mol / (V × K)`.
The next bound covers both the film and the refilled bath with
`max(C, (1 − f) × C + a)`. If that calculation overflows for positive `f`, the
mixture is still between `C` and `a / f`. The larger endpoint is a conservative
bound derived solely from the inputs. This can cause a narrow subsequent domain
to refuse. In this control the final change in partition coefficient requires
coverage through `4 / 0.3333333333333` mol/m³, slightly above 12.

## Describe a history

Keep the complete `fchem.molar-film.v1` declaration, including `duration`,
`control`, every molecular profile, diffusion support and both initial faces.
Append a line containing `history`. Lines after it are chronological actions:

```text
history
advance | SECONDS
replace-receiver | substrate/top | FRACTION | SOURCE
exchange-receiver | substrate/top | FRACTION | SOURCE
incoming | SPECIES | EXACT_TOTAL_INCOMING_MOL
... one incoming row for every transported species, including explicit zeros ...
end-exchange
change-boundary | substrate/top | SOURCE
... one existing boundary row for every transported species at that face ...
end-boundary
change-transport | TEMPERATURE_K | SOURCE | FIXED_GEOMETRY_PREMISE
... one phase-diffusion and phase-gamma pair and both retained faces per species ...
end-transport
change-conditions | TEMPERATURE_K | SOURCE | FIXED_GEOMETRY_PREMISE
... both retained faces per species ...
end-conditions
advance | SECONDS
```

Blank lines and whole-line comments are allowed. The same pipe-delimited
`sealed`, `sink`, `partition` and `evaporating` rows used for the initial model
declare a changed boundary. Every row in a boundary block names the block's
face. Missing species, duplicates, nested blocks, an unmatched terminator and
unsupported fields refuse. Initial declarations cannot be inserted into a history.

### Continue for a specified duration

`advance` starts from the current numerical cell and receiver amounts. It uses
the active diffusion coefficients, geometry, temperature and state while keeping
the original source declarations. It does not redistribute the current bulk uniformly or
recreate an earlier receiver charge. The original `control` applies to every
segment; solver attempts accumulate across all species and all advances.

### Replace carrier without supplying tracked molecules

`replace-receiver` requires a finite non-vapour receiver and a fraction between
zero and one. It removes the same fraction of each tracked species from the
well-mixed receiver. The remaining liquid has the same declared volume after
replacement with a carrier containing **none of the tracked species**. Film
cells, elapsed time and cumulative film-interface flux are unchanged by this
instantaneous action. The removed amounts remain in the wipe ledger.

When water is tracked, this operation is **not a fresh-water refill**.
Use `exchange-receiver` for a partial refill with declared tracked molecules,
or `change-boundary` to replace the entire contacting environment.

### Replenish tracked water or other molecules

A receiver exchange withdraws a declared fraction of the existing well-mixed
finite bath and replenishes its volume with an explicitly supplied composition:

```text
exchange-receiver | top | 1/2 | independently declared incoming carrier batch
incoming | acid | 0
incoming | alcohol | 0
incoming | ester | 0
incoming | water | 1/100000
end-exchange
```

Every transported species needs an `incoming` row, including explicit zeros.
Amounts are exact **total delivered moles in the replacement carrier**. They
are not concentrations and are not multiplied by the withdrawn fraction again.
For each species, the numerical update is:

```text
removed_mol = fraction × previous_receiver_mol
current_receiver_mol = (1 − fraction) × previous_receiver_mol + incoming_mol
```

The unremoved bath remains in the current receiver. Removed molecules enter the
wipe ledger; separately supplied molecules increase the exact introduced totals
and carry the exchange's source and event index. Film cells, cumulative
film-interface flux, elapsed time and already consumed work stay unchanged.
The same shared water inventory and explicit isotope identities are used.

All participating species must share one finite non-vapour receiver role and
volume. That receiver role cannot also occur at the opposite face for any
species: a face-scoped withdrawal could otherwise remove only part of a shared
bath's composition. Both clean replacement and explicit exchange refuse that
ambiguous configuration; distinct receiver roles at opposite faces remain
supported. A sealed species must have zero incoming charge. Fractions must lie
between zero and one, and a zero-fraction exchange cannot supply positive moles.
A full-fraction exchange is supported. Each exchange consumes one history
event even when its fraction and all incoming charges are zero.

The **combined remaining and incoming bath** must fit the existing sourced
transport domain. For the supported partition boundary, the numerical receiver
amount is checked against the outward enclosure of `V × K × c_max`.
An incoming amount that fits alone can still refuse after mixing with retained
material. A concentrated replacement is acceptable when its mixed bath fits
the declared domain. This operation assumes the existing receiver volume and
transport law remain applicable after mixing. It derives no molecular charge
from volume or density and does not turn calculated bath contents into an
exact source declaration.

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
retained or retired checkpoint entry. Its concentration must fit the active
sourced diffusion domain. A shared named receiver must have one physical volume
across species and cannot supply duplicate independent face compartments for
the same species.

### Keep the existing receiver

`change-conditions` keeps the current diffusion and thermodynamic factor
supports. The new uniform temperature and concentration envelope must fit
those supports. Use `change-transport` to supply a replacement diffusion
domain, selected mutual diffusivity and positive thermodynamic factor for
every species. The example above shows the complete row order.

Both actions require a row for each face of every species. Use `keep-sealed`,
`keep-sink`, `retain-partition` or `retain-evaporating` to match the current face
type. The receiver role and volume stay fixed. Changing the partition
coefficient from `K_old` to `K_new` scales that face's prior bound by
`K_old / K_new` because the receiver contents stay in place. Each face uses
the same prior bound independently. A temperature change supplies no heating
curve or interpolation between transport cards.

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
| `introduced` | Exact charges from partial exchanges or boundary replacements, with sources and event indices |
| `species[].face_net_transfers_mol` | Cumulative signed transfer out of the film; ingress is negative |
| `numerical_species_balance` | Exact initial + introduced totals against all numerical compartments |
| `numerical_element_balance` | The corresponding element and explicit-isotope reconciliation |
| `active_conditions` | Final temperature, state and active transport declarations |
| `events` | Ordered advances, exchanges, boundary and phase changes with diagnostics and sources |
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

The model keeps fixed geometry and the declared state. Each phase uses a
uniform imposed temperature and constant mutual diffusivity for each independent
neutral species. Swelling, electrochemical transport and simultaneous
reaction–diffusion remain outside this API. A local time-error
estimate and numerical conservation residuals do not certify spatial error,
physical validity or complete source uncertainty. Full BD-190/BD-354 admission
and the M1/M2 workspace gates remain open.

Histories permit at most 128 events including the initial duration; even a
zero-duration advance consumes an event slot. Splitting a history cannot refresh
its accepted-segment work cap. Failed attempts still require the outer runtime's
resource accounting.

Focused regression targets are `molar_history`, `molar_exchange` and
`molar_transport_history` in `fchem-rung-meso` and `film_history`, `receiver_exchange`,
`migrant_film_history_cli`, `migrant_film_exchange_cli` and
`migrant_film_conditions_cli` in `fchem-durability`. The existing
`molar_film`, `film_transport` and `migrant_film_cli` targets check the shared
solver and unchanged single-segment path. To run the focused suites:

```sh
timeout 850 cargo test -j 1 --locked --manifest-path annex/Cargo.toml -p fchem-rung-meso \
  --test molar_history --test molar_exchange --test molar_transport_history --test molar_film
timeout 850 cargo test -j 1 --locked --manifest-path annex/Cargo.toml -p fchem-durability \
  --test film_history --test receiver_exchange --test film_transport \
  --test migrant_film_history_cli --test migrant_film_exchange_cli --test migrant_film_conditions_cli --test migrant_film_cli
timeout 850 cargo build -j 1 --locked --manifest-path annex/Cargo.toml -p fchem-durability --example migrant_film
python3 annex/fchem-durability/tests/migrant_film_history_process.py \
  --bin annex/target/debug/examples/migrant_film --work-dir /path/to/retained-test-output
```

If `CARGO_TARGET_DIR` is set, use that directory's `debug/examples/migrant_film`
path instead. The process runner keeps its input/output files for inspection.
Scientific file/stdin comparisons retain all result and provenance fields.
Only the ledger envelope's top-level wall-clock `ts` and `elapsed_ms` fields
are normalized after validating that they are nonnegative integers.

These tests require a usable native pinned toolchain. The baseline history
implementation passed 54 direct native Rust diagnostic tests. Verify the
receiver exchanges and retained phases on the current inputs separately.
The process suite also needs a binary built for the host running the suite.
None of these controls establishes scientific admission.
