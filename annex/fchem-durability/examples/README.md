# Declared migrant histories

`migrant_ledger` runs a user-supplied inventory through an ordered history of transfers,
reactions, binding and persistent structural events. It emits one JSON line for the
input, one for each accepted transition or inventory-limit query and a final audited state. A refused step
stops the run and returns a nonzero exit status. Earlier accepted steps remain visible
in the output; a refused run has no success summary.

From the repository root:

```sh
cargo run --locked --manifest-path annex/Cargo.toml -p fchem-durability \
  --example migrant_ledger -- --input annex/fchem-durability/examples/inputs/hydrolysis.ledger

cargo run --locked --manifest-path annex/Cargo.toml -p fchem-durability \
  --example migrant_ledger -- --input annex/fchem-durability/examples/inputs/cleaner-extraction.ledger

cargo run --locked --manifest-path annex/Cargo.toml -p fchem-durability \
  --example migrant_ledger -- --input annex/fchem-durability/examples/inputs/reversible-binding.ledger

cargo run --locked --manifest-path annex/Cargo.toml -p fchem-durability \
  --example migrant_ledger -- --input annex/fchem-durability/examples/inputs/network-scission.ledger
```

Use `--input -` to read stdin and `--help` for the full row schema. No document is
selected implicitly. The native command performs no network access.

To transport remaining molecules and reaction products from the completed
checkpoint, use the separate `migrant_film` command:

```sh
cargo run --locked --manifest-path annex/Cargo.toml -p fchem-durability \
  --example migrant_film -- \
  --ledger annex/fchem-durability/examples/inputs/hydrolysis.ledger \
  --transport annex/fchem-durability/examples/inputs/hydrolysis-film.transport
```

The [molar-film guide](../../../docs/implementation/MOLAR_FILM.md) describes its
sourced geometry, diffusion, receiver and retained-inventory declarations. The
accepted exact checkpoint remains unchanged beside the numerical transport;
continuing reaction kinetics and exact-ledger continuation from floating
endpoints are outside this member.

For continuing extraction, carrier replacement and drying, substitute
`hydrolysis-film-history.transport` in the command above. Its ordered `history`
tail continues the current film profile, retains removed and retired receiver
material, and appends a `fchem.migrant-film-history.v1` record with the complete
event audit. See the [exposure-history guide](../../../docs/implementation/MOLAR_FILM_HISTORY.md)
for the full grammar and physical scope. Carrier replacement adds none of the
tracked molecules. For partial replenishment with tracked water, use
`hydrolysis-film-refill.transport`: its `exchange-receiver` block retains the
unremoved bath and supplies an explicit total incoming-mole map. Incoming moles
are not inferred from volume or multiplied by the withdrawal fraction again.
The mixed bath must fit the active transport domain. Every segment shares
the original numerical controls and work budget. The exact reaction checkpoint
and persistent residue stay unchanged.

Use [hydrolysis-film-phases.transport](inputs/hydrolysis-film-phases.transport)
to follow three refills with two imposed temperature changes in the same bath.
The [worked example](../../../docs/implementation/MOLAR_FILM_HISTORY.md#heat-the-film-without-draining-the-bath)
shows when a new diffusion card is needed and how to check the total water inventory.

## Input format

Rows use `|` separators. Whitespace around a field is removed, while spaces inside
sources, descriptions and law semantics are preserved. Blank lines and whole-line
`#` comments are ignored. A field cannot contain `|`. The document is bounded to
256 KiB, 4096 lines, 8192 bytes per line and 1024 bytes per field. At most 512
total actions (transitions plus queries) are accepted. All declarations must appear
before all transitions and queries. Omitted legal species/location entries are
declared zero, matching the inventory's sparse representation.

Every document begins with `schema | fchem.migrant-ledger.v1` and has one
`run | RUN_ID` row. Declare molecular species with `molecule`, network-bound group
species with `bound`, and explicitly nonreacting mass bins with `mass`. An `amount`
row names a species, location, unit and exact value. Values may be integers,
decimals or fractions; molar values are **moles**, so 0.2 mmol is `1/5000 mol`.
Locations are `bulk`, `surface`, `wipe`, `counterface`, `medium`, `vapour`, or
`network:NAME` for a declared bound group.

Every `law` requires exactly one `reverse-law` or `irreversible` declaration.
Transition rows select a law and a direction. A reverse step applies the opposite
signed extent of that same declaration; it does not infer equilibrium or kinetics.
Sorption and desorption require declared reverse laws, and persistent damage must
be irreversible. Evaporation additionally retains explicit volatility and face
mass-transfer sources. These are declared sources, with no implied admission.

Reaction and binding rows name a `mechanism` assembled from signed `term` rows.
Each term names the actual species and location. Reactants have negative
coefficients, products positive coefficients, and the step supplies its extent in
moles. Formula/charge closure is checked before execution. Mass-only bins cannot
participate in reaction or stoichiometric binding. All supplied mechanisms are
checked even when no step references them, so an invalid declaration cannot hide
in an otherwise successful document.

The hydrolysis control starts with 1.0 mmol ethyl acetate and 0.5 mmol water. The
declared 0.2 mmol reaction leaves 0.8 mmol ester, 0.3 mmol water, 0.2 mmol acetic
acid and 0.2 mmol ethanol. Its following wipe moves 0.05 mmol acid to the wipe
reservoir while retaining the full acid total. Water is read from the same
authoritative inventory as every reaction term.

The cleaner control takes up ethanol, extracts a declared mass of soluble material,
records a persistent extraction event, then evaporates all film ethanol. Extracted
sol remains in the medium, ethanol remains counted in vapour and the persistent
event remains in the history. The dry film therefore retains its sol loss.

The binding control creates a declared network adduct and then applies the supplied
reverse extent. It is a bookkeeping control, not evidence that the reverse chemistry
is physically accessible under a particular exposure.

## Query the available forward reaction extent

Insert a query between transitions to inspect the current inventory:

```text
extent-limit | before-hydrolysis | ester-hydrolysis
reaction | hydrolyse | ester-hydrolysis | 1/5000 | hydrolysis | forward
extent-limit | after-hydrolysis | ester-hydrolysis
```

For the hydrolysis control, the first query reports `1/2000` mol
(0.5 mmol), limited by water in bulk. After the declared 0.2 mmol reaction,
the second reports `3/10000` mol (0.3 mmol). The query returns every
tied limiting species/location in deterministic order. Amounts at different
locations are separate constraints, even when the species identity is the same.
Bound reacting groups are constrained at their declared network.

The extent is expressed in the **original authored coefficient scale**:
multiplying every coefficient by `7/3` changes the initial limit to
`3/14000` mol of that scaled mechanism. The code never normalizes
coefficients silently. Every mechanism is validated before querying, including
products and zero-inventory cases.

An extent-limit row changes no material, water, residue or physical ledger.
It needs a mechanism, not a transition law, and can be used in a query-only
document. A positive bound does not predict that the reaction occurs, establish
a rate or equilibrium, or grant permission for a reverse step. Transitions still
require their own law and explicit extent.

Each query emits an `extent-limit` record with its query identity,
mechanism/source, exact `maximum_mol`, limiting species/locations,
one-based `action_index`, the count of preceding physical
`after_steps`, and `applied: false`. The final `steps`
count includes accepted transitions only; `actions` includes transitions
and queries. A refusal retains a one-based physical `step` for a failed transition
and a separate one-based `action_index` for its position in the input history.
A failed query has `step: null`; it cannot masquerade as an attempted transition.
Queries and transitions share the 512-action input budget. Unrepresentable exact arithmetic refuses instead of returning a rounded
or guessed capacity.

The standalone control is
`examples/inputs/hydrolysis-limits.ledger`; run it with the same
`migrant_ledger --input PATH` command.

## Optional network topology after mapped bond cleavage

The following optional declarations connect ledger-booked cleavage to the existing
ideal random-scission network solver:

```text
network | film | 1 | specified initial conversion source
network-a | A3 | 3 | 1 | 300
network-b | B3 | 3 | 1 | 600
bond-population | formed-ab | intact-group | mapping source | uniform independent deletion premise
```

`network` declares one network identifier, an exact point initial A-group conversion
and its source. The conversion is a `Specification`; it is not relabelled as measured
or inferred from a recipe command. `network-a` and `network-b` each declare a named
population, its functionality, original precursor molecule moles and original mass
in grams. Each family may contain several populations, within the existing network
solver's 128-population limit. Names must be unique across both families.

The bond mapping must name a network-bound reacting group that represents **every
initially formed A–B edge, one group per edge**. Its initial amount must equal the
formed bond count from those original precursor populations and conversion. The
premise names the same precursor batch, a non-overlapping edge census, uniform
independent deletion, and bound products that are terminal remnants with no new
connectivity. `precursor-internal` and `pendant` are recognized population kinds
that refuse; neither is silently treated as a network edge. In particular, a declared
internal polyester hydrolysis event is not enough to establish this mapping.

The bridge consumes booked reaction losses of that intact group. New mapped bonds,
binding mutations and a reverse reaction that recreates the group refuse this
deletion-only model. Each coupled state is checked before its accepted output is
emitted. An unsupported later transition ends the run with a refusal and no final
success summary.

The scission fixture uses the balanced reacting-group equation
`CHNO2 + H2O → NH2 + OH + CO2`, retaining the two end groups in the network and
the carbon dioxide in the free inventory. Its declared A3+B3 network starts with
three moles of formed edges at conversion one. A supplied 3/4 mol cleavage extent
therefore deletes one quarter of the initial edges, producing the ideal model's
sol fraction 1/27. A second 3/4 mol extent reaches one-half deletion and the model's
reverse-gel boundary. Water falls from 3 mol to 3/2 mol through the same inventory.
The 300 g and 600 g precursor masses are illustrative original population masses;
the reacting-group inventory omits host backbones consistently and does not replace
the precursor mass basis. The bridge does not reconcile those original mass weights
from partial reacting-group formulas; the common batch basis is a caller declaration.

`network_topology` reports original conversion unchanged, exact initial/lost/remaining
bond amounts, the fraction lost, occupied-bond probabilities, gel regime, conditional
reverse-gel threshold, and sol/strand/junction enclosures. These topology outputs retain
the **initial precursor mass and molecule basis**. They do not describe actual
extracted mass, fragment composition, modulus, tack or lifetime. The chemistry
inventory and the topology model share the explicit bond mapping; formula balance
alone does not validate that mapping or the independent-deletion assumption.

## Damaged-state permanent shear at an authored checkpoint

`network-plateau.ledger` connects the preceding balanced cleavage history to the
existing ideal-network plateau owner. It queries the intact state, one-quarter
bond deletion and the reverse-gel boundary:

```sh
cargo run --locked --manifest-path annex/Cargo.toml -p fchem-durability \
  --example migrant_ledger -- --input annex/fchem-durability/examples/inputs/network-plateau.ledger
```

A card declares its network, completed physical-step count and damaged phase;
its dry reference volume and method-keyed measured Tg must describe that state.
The following card is usable after one physical transition:

```text
plateau-state | damaged | film | 1 | dry-damaged-phase | checkpoint record | same damaged dry participating population and history checkpoint
plateau-volume | damaged | 1/1000 | 1/1000 | specification | declared dry reference volume
plateau-domain | damaged | 290 | 320 | 1 | 10 | damaged-phase plateau applicability
plateau-tg | damaged | 250 | 260 | DMA tan-delta peak | damaged-phase Tg measurement record
plateau-use | damaged | 300 | 300 | specification | declared use temperature | 1 | 1 | 20
```

Put every card declaration before the first action. Insert
`plateau | after-cleavage | damaged` after the corresponding physical transition.
Queries do not book material or advance the physical-step count. A later reaction,
transfer or persistent-damage event requires a card for the new checkpoint; a
card for the wrong step or network refuses. Scope and source labels preserve an
authored association, rather than authenticate a specimen or measurement.

Volumes use m³, temperatures K, frequencies Hz, and the margin K. The use-temperature
lower bound must be **strictly greater** than the measured Tg upper bound plus the
margin. The complete query temperature and frequency supports must fit the
declared applicability. Kinds are `specification`, `measurement`, `illustrative`
or `derived`; Tg is always declared measured and carries its method and record.
The bundled control's Tg records are synthetic fixtures exercising that contract,
not laboratory observations. A missing Tg, applicability, source or reference
premise refuses. Every card's required fields, sources, Tg margin and declared
query support are validated at intake, including unused cards. History position
and the density owner's mass-basis constraints are checked when queried.

An optional independently sourced mass enables mass density and strand molar mass:

```text
plateau-dry-mass | damaged | 600 | 600 | specification | declared retained dry mass | same damaged dry participating population and reference state
```

The strands are counted for the whole network population, so the volume and the mass
must be those of all of it. The values of a cut test piece refuse, and so does a volume
in cm³. Scale both up to the batch first.

The mass must be positive and cannot exceed the initial participating precursor
mass under the existing density owner's no-uptake model. It is never computed
from partial reacting-group formulas, cleavage extent or original-basis sol
fraction. Omitting it yields `null` mass density and
`missing-reference-mass` for strand molar mass while still allowing shear.
At reverse gel, the permanent shear members are zero and strand molar mass is
`no-network`, without division by zero or a fabricated finite value.

Each `plateau` output records its query/card identity, action index, completed
physical steps, the full reference and measured-Tg declarations, retained mass
mapping when supplied, numerical density/shear intervals, and the complete
ledger-to-scission topology report. The two permanent members are
`G_affine = ν_e R T` and `G_phantom = (ν_e − μ_e) R T` on the declared dry volume.
For the control at one-quarter deletion, the independent A3+B3 values are
`ν_e V = 8/9 mol` and `(ν_e − μ_e) V = 8/27 mol`; at one-half deletion both vanish.
Original chemical conversion remains one throughout. Scission occupancy is never
passed to a cure-Tg law.

These are conditional permanent shear responses. Their difference is not a
physical uncertainty bound; this adapter adds no trapped-entanglement, swollen
tangent, full stress curve, tack acceptance or lifetime model.

## Output and scientific scope

Every output line carries `colour: "Estimated"`, `authority: "unadmitted"` and an
empty grants array. Exact rational closure describes the supplied bookkeeping;
it does not make the physical model exact or validate a mechanism. The command
does not infer rates, exposure lifetime, tack or experimental observations. Permanent
shear is reported only by an explicit damaged-state plateau query with its complete
reference and measured-Tg premise.

The first line retains the full input document. Transition receipts retain law
sources, signed extents, per-location changes and element/charge closure. Every
state includes species identities and totals, all nonzero reservoir amounts, the
authoritative water view when bound, persistent residue and total atom/charge
inventory. The final audit shows initial and current amounts, separate transfer,
binding and reaction contributions, and exact residuals for every affected
species/location. A missing water binding is `null`, never an assumed zero. JSON rational
values are strings to avoid precision loss. `git_rev` is `unknown` unless the
build supplies `FCHEM_GIT_REV`; no revision is guessed.

## Reduce a probe-tack withdrawal

From the repository root, run the supplied synthetic control with

```sh
cargo run --locked --manifest-path annex/Cargo.toml -p fchem-durability --example probe_tack -- annex/fchem-durability/examples/inputs/withdrawal.tack
```

Pass a UTF-8 file or `-` for stdin. The [withdrawal control](inputs/withdrawal.tack) lists every required field with its units. Use `origin=declared-measurement` for a trace the caller identifies as a physical acquisition, or `synthetic-control` for a constructed check. Supply the original contact area and its source, the baseline correction source, specimen and exposure checkpoint, and all eleven PROT-TACK-01 method axes. Record failure mode and residue as observations or `unknown`. The reduction uses neither field to infer a mechanism.

Supply a complete baseline-corrected withdrawal with strictly increasing separation, starting and ending at or below zero force. Compression is negative and tension is positive. The sampled peak tensile force and the area under the positive part of the piecewise-linear force curve are each divided by the original contact area. Linear interpolation locates each zero crossing, including the transition out of compression. The command expects the caller to select the withdrawal segment and establish the baseline, separation and contact area before extraction.

The control has a 2 N peak and 0.003 J tensile work on a 0.0001 m² footprint, yielding **20,000 Pa** and **30 J/m²**. The JSON record preserves the complete input, the declared origin and exact rational results. These describe the sampled curve under the declared interpolation. Optional instrument calibration bounds are supported below. Between-sample shape and physical measurement provenance require separate evidence. The record carries no threshold verdict or grant.

To propagate a stated calibration support, append all five rows below to the control. Bounds use `low,high`; these example values are synthetic.

```text
calibration_source=synthetic calibration support
baseline_offset_n=-0.5,0.5
force_gain=0.9,1.1
separation_gain=0.8,1.2
area_support_m2=0.00009,0.00011
```

One baseline offset and one force gain apply to every force sample, with corrected tension equal to `force_gain × (recorded_force − baseline_offset_n)`. One travel gain multiplies all separation increments. The area interval describes the original contact area. Gains must be positive and span one, the offset must span zero, and the area bounds must be positive and include the nominal area. The complete trace must cover tensile onset and release over the entire supplied offset range.

The command recomputes the tensile crossings at both extremes of the shared offset. It then bounds the peak and integral over the positive force, travel and area factors. The resulting `calibration_support` is a conservative range conditional on the stated inputs. It covers the supplied calibration box even if the factors are correlated; it carries no confidence probability. Omission of the five rows reports `calibration_support: null`. Sample-specific noise, compliance correction and unsampled force excursions lie outside this calculation.

## Evaluate a coating endpoint over exposure checkpoints

The `coating_crossing` command evaluates an authored failure law for a named endpoint, population, exposure protocol and horizon. For example, a coated panel may exceed a probe-tack work threshold during a humid segment and recover on drying. The probability of ever exceeding the threshold can differ from the probability at the last inspection. Run the [synthetic panel](inputs/tack-crossing.exposure) from the repository root with

```sh
cargo run --locked --manifest-path annex/Cargo.toml -p fchem-durability --example coating_crossing -- annex/fchem-durability/examples/inputs/tack-crossing.exposure
```

`fchem durability crossing FILE` reads the same document. It also names the line that is wrong and says what would narrow the bounds.

The example's two inspection states each have failure probability 0.10. Its explicit joint law yields 0.19 for `event=first`, 0.10 for `event=terminal`, and 0.01 for `event=persistent` with `dwell_s=10`. A `path=weight,bits` row gives the probability of an entire trajectory. Each bit records failure (1) or survival (0) at the corresponding inspection. Weights must be positive and sum to one. Weighted inspections require the discrete rule.

To use failed-state marginals alone, replace the law and path rows with

```text
law=marginals
probabilities=0.1,0.1
```

Under discrete inspection the same first-crossing probability then lies between 0.10 and 0.20. For discrete dwell, each contiguous window spanning the required elapsed time contributes its intersection bound. The union of those windows bounds the event. Irregularly spaced inspections use their actual times. Under `rule=continuous`, reversible endpoints can cross and recover between inspections; continuous first-crossing support can extend to one, and checkpoint marginals generally leave continuous dwell unresolved. A reversible terminal event off the observation grid has support [0,1].

Select `absorbing=true` only when failure is permanent throughout the declared exposure. The runner checks all marginals for monotonicity or all weighted paths for recovery, including inspections beyond the query horizon. With absorbing continuous failure, persistence by a horizon is determined by failure at the horizon minus the dwell. Neighboring inspections bound that probability when the dwell onset falls between them.

The UTF-8 file or stdin document (`-`) has a 1 MiB limit. The result includes the original document, law source, scoped endpoint and exact rational support. Each value is conditional on the caller's failure definition and input law. Calibration, prospective scoring, field transfer and cohort qualification require independent evidence.

An optional `answer=point` requests a single probability. The command returns it only when the declared law, event, rule and horizon identify that value. For the example marginals this permits terminal failure at the final inspection and refuses a point for first crossing, with the remaining support in the refusal reason. The default `answer=support` returns the bounds, which coincide in identified cases.

## Inspect a finite coating panel from calibrated tack traces

`coating_crossing tack-panel PANEL TRACE...` answers a different experimental question from a population forecast: which named specimens meet a path event on the scheduled inspections? It reduces the supplied PROT-TACK-01 withdrawal files, applies the same sourced threshold at every inspection and returns lower and upper event counts and the fraction of the original panel. Run the supplied synthetic control from the repository root:

```sh
panel=annex/fchem-durability/examples/inputs/tack-panel
cargo run --locked --manifest-path annex/Cargo.toml -p fchem-durability --example coating_crossing -- tack-panel "$panel/panel.exposure" "$panel/a-wet.tack" "$panel/a-dry.tack" "$panel/b-wet.tack"
```

The [manifest](inputs/tack-panel/panel.exposure) names the exposure protocol, source for the threshold, source for the fresh-site sampling premise, ordered time/checkpoint pairs, and full specimen roster. Each planned specimen/checkpoint pair needs either a site and unique withdrawal acquisition reference or an explicit missing reason. A specimen may contribute several withdrawals only from distinct locations; the caller declares that earlier tests leave later sites representative and undisturbed. Coupons consumed by the test cannot be substituted for later observations of the same specimen. All traces must match their bound specimen, checkpoint, acquisition origin and all eleven PROT-TACK-01 method axes. Each supplies explicit calibration support, including point supports where justified. Trace files may appear in any order. At most one input can be stdin (`-`), with 1 MiB per document and 16 MiB across the full submission.

Choose `probe_tack_work` with `J/m2`, or `probe_tack_max_stress` with `Pa`. Failure means the calibrated endpoint is strictly above the threshold. An interval ending exactly at the threshold counts as clear; an interval straddling it contributes a possible failure. A missing observation allows either state. The same discrete first, terminal and positive-dwell functionals as the probability command evaluate the lower and upper failure paths through the selected inspection horizon. This monotone construction encloses every joint calibration and missing-state realization, including correlated errors across specimens. The bounds can be conservative and contain no sampling or independence assumption.

In the example the common force gain lies between one and two. Specimen A has work supports of 30–60 and 10–20 J/m², so it exceeded the 20 J/m² threshold at the wet inspection and was clear at the dry inspection. B has 20–40 J/m² at the wet inspection and a missing dry withdrawal. The observed **first-crossing fraction is 1/2–1**. Switching the event to `terminal` or `persistent` with `dwell_s=10` gives **0–1/2**. The JSON retains every raw document and calibration, each checkpoint support or missing status, and each specimen's possible/certain event indicators. These are conditional instrumental results on the named panel; population probabilities, continuous-time excursions and service-life qualification require separate evidence.

For declared measurements the withdrawal file must carry its own `probe_site` and `exposure_protocol`. Use the site identifier from the acquisition record and the exposure schedule identifier recorded for that specimen. Both must match the planned visit. A roster entry alone cannot identify the acquisition site or exposure. Standalone withdrawals and older synthetic controls can omit the pair. Where provided, the panel checks both fields for either origin.

Both commands are part of the library (`fchem_durability::cli::{probe_tack, tack_panel}`), and `fchem_durability::tack_documents` reads the same documents from text that a program already holds.
