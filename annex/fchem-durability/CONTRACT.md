# Declared migrant histories

This staged crate implements the exact inventory and transition kernel from
plan §39.2, ADR-051 and BD-354. It is in the independent annex workspace.
Its physical outputs are **Estimated, unadmitted**. Exact accounting does not
establish kinetics, a degradation mechanism, a damage response or material
qualification. It mints no observation, colour upgrade or scientific grant.

## Amounts, identity and water

`MobileSpeciesInventory` keeps named species in bulk, surface, wipe, counterface,
medium and vapour reservoirs. Bound reacting groups occupy a separately named
network. Molecular and bound-group amounts are exact moles. A nonreacting bin
can instead use exact kg, but cannot participate in a reaction or stoichiometric
binding. No mean molecular weight is substituted to manufacture exact moles.

The caller declares species identity separately from formula composition, so
isomers and distinct bound groups remain distinct. Element, isotope-label and
charge totals include network groups. Opaque mass bins conserve their own named
mass without receiving an invented chemical formula.

`WaterView` borrows the inventory's declared neutral H2O entry. Uptake, transfer
and hydrolysis therefore act on the same water amount. It holds no second water
quantity. `MigrantState` provides this view; the broader `CoatingState` schema
and surface-response providers remain separate work. Explicit checkpoint queries
can couple a supported scission history to permanent network shear as described below.
The selected water identity must be the only ordinary molecular H2O declaration,
including zero-valued entries, so a renamed second water store cannot bypass it.

## Ten transitions and declared extents

The kernel supports sorption, desorption, evaporation, extraction to medium,
wipe transfer, counterface transfer, surface migration, binding, reaction and
persistent damage. Each declaration retains its forward-law semantics and source,
plus a reverse law or explicit irreversibility reason. Sorption/desorption requires
the declared reverse path to the same reservoir. Evaporation also requires sources
for volatility and face mass transfer. These references are caller declarations,
not admitted rate cards or verified measurements.

Physical transfers move a declared amount between compatible reservoirs.
Binding and reaction apply supplied signed stoichiometry to a declared molar
extent. Ordinary and isotope-labelled chemical closure delegates to the existing
`fchem-formula` conservation adapter. Pure same-composition speciation preserves
the named species identities and checks exact composition cancellation; it does
not collapse isomers or infer a reaction's physical feasibility. A physical
relocation cannot masquerade as chemical speciation.

Forward extents are nonnegative. Running a declared reverse direction reverses
every booked delta and reports a negative extent in that channel. No local
hydrolysis, oxidation, autocatalytic or diffusion rate law is invented. A caller
must obtain predictive extents from measurements or an appropriate rate provider.

Persistent damage records crazing, extraction voids or plasticizer loss as a
structural event. It changes no inventory and cannot hide removed material.
The record persists after drying; it does not predict a crack density, modulus,
tack or friction. Removed material remains in its explicit reservoir.

## Current-inventory forward extent limits

`Mechanism::forward_extent_limit` validates the complete declared mechanism and
returns the minimum of `available_mol / (-coefficient)` over its consuming
species/location entries. `ExtentLimit` retains the exact `maximum_mol` and all
tied `LimitingReactant` identities, sorted by species and location. Amounts at
different reservoirs are independent constraints, including when they have the
same species name. Bound groups are limited at their declared network.

The original coefficient scale is retained. A common coefficient multiplier
therefore changes the extent convention while preserving the material deltas at
the corresponding limit. Known omitted legal entries mean declared zero, as in
the inventory itself. Unknown species, invalid locations, opaque mass bases and
unclosed stoichiometry refuse before a zero limit can be returned. Exact
arithmetic overflow refuses through the existing numeric owner.

This immutable query applies no reaction, binds no material, changes no water or
residue, and appends no receipt. It reports available inventory under the authored
forward stoichiometry; it does not establish reaction feasibility, kinetics,
equilibrium or permission for a reverse transition.

The `migrant_ledger` command accepts `extent-limit | QUERY_ID | MECHANISM_ID`
anywhere in the ordered action history. JSON retains the mechanism source,
original coefficient basis, exact bound, limiting entries, action position and
number of preceding physical steps. Queries and transitions share the command's
512-action bound; final `steps` still counts accepted transitions only.
`extent_limits` and `extent_limit_cli` exercise scaling, tied and asymmetric
reservoir limits, bound groups, sparse zeros, arithmetic extremes, chronological
water depletion and unchanged state after query-only histories.

### What the declared reactions conserve

`reaction_structure` reads the reactions and bindings of a history and returns
`fchem_formula::conservation::crnt::NetworkStructure`: every independent
conserved total, the complexes, linkage classes and rank, and the deficiency. A
declared reverse law adds the reverse reaction, and a species in two locations
counts as two. Physical transfers are excluded. The command reports this as
`reaction_structure` in its `complete` record, or `null` without a reaction. If
the analysis refuses, that field holds the refusal and the closed ledger stands.

A conserved total the chemistry should not have, such as one that keeps two
products in lockstep, shows a missing or miscoded step. The verdict holds only if
every step follows mass action with the authored coefficients as exponents. It
does not establish that the declared laws do, and it gives no rate or amount.

## Transactionality and reconciliation

### Molar transport from an accepted checkpoint

`CheckpointTransport::new` binds the complete exact `MigrantState` to a
`film_migration::molar::MolarFilmProblem`. Every mobile species must be a neutral
molecule. Exact initial cell totals and mapped receiver amounts equal the
checkpoint entries; a species/location cannot supply two face compartments.
Every positive entry outside those compartments requires an explicit
`RetainedLocation`, including bound groups, charged species, opaque mass bins
and already used wipes. Formula, isotope, charge, water identity and persistent
residue remain attached to the original checkpoint.

`evolve` returns a separate numerical molar trajectory and complete-inventory
species/element/isotope audits. The same conservative chain core serves kg and
mol through typed public controls/reports; no molar-mass conversion is used.
Neutral transport leaves retained charge and opaque masses unchanged. Numerical
endpoints cannot become an exact ledger continuation. The caller declares no
reaction/binding during transport and independent passive transport; no local
rate law or electrochemical treatment is inferred.

`migrant_film --ledger PATH|- --transport PATH|-` reuses the accepted ledger
runner checkpoint, including its optional topology/plateau queries. Any prior
refusal prevents transport. Its initial JSON-lines record retains the sourced
transport input, exact initial inventory, numerical profiles, receiver amounts,
retained entries and audit diagnostics. The two inputs are individually bounded
to 256 KiB, and only one may consume stdin. See the
[complete guide](../../docs/implementation/MOLAR_FILM.md).

The command refuses a film over 1 cm thick or below 150 K with `FCHEM-RUNG-OUT-OF-DOMAIN`. Most often such a thickness is in
µm or mm, and such a temperature in °C. That holds for every phase of a history. An area in cm² and a D in cm²/s are possible
values and are not found, and neither is a thin film in mm: 5 µm typed as 0.005 is a film of 5 mm.

`molar_film`, `film_transport` and `migrant_film_cli` exercise independent
diffusion-mode convergence, finite-receiver equilibrium, booked hydrolysis,
isotope and species identity, exact checkpoint coverage, retained water and
residue, source preservation and failed-query boundaries. Existing kg solver
controls exercise the shared numerical core. This is partial §16.4/§39.2 work;
all physical results remain Estimated and unadmitted.

### Continuing molar exposure histories

`CheckpointTransport::history(control)` starts a `CheckpointTransportHistory`;
`CheckpointTransportEvolution::history()` continues an existing numerical
endpoint without reconstructing exact source amounts or resetting spent work.
`advance`, `replace_receiver`, `exchange_receiver`, `change_boundary`,
`change_conditions` and `change_transport` each
return a new audited state or refuse without changing the prior value. Numerical
controls are fixed for the whole checkpoint-bound history, with a shared attempt
budget and 128-event limit including zero-duration actions.

Receiver replacement removes the same fraction of each tracked molecule into
the cumulative wipe inventory and introduces none. A replacement carrier must
therefore contain none of the tracked species. In particular, when water is
tracked, this operation is not a fresh-water refill. Replacing the whole
contacting environment uses `change_boundary` with exact, independently sourced
new charges for every transported species. Old receiver, sink or vapour contents
remain retired under their former physical roles. Every boundary change checks
complete species coverage, one volume for a shared named receiver, distinct
compartments at the two faces, and the existing diffusion validity domain.

`exchange_receiver` supports a partial refill containing tracked molecules,
including the same declared water species. It removes the declared well-mixed
fraction into the cumulative wipe inventory, retains the remaining numerical
receiver, and adds an exact, sourced incoming molar amount for every transported
species. Each amount is the total in the incoming carrier volume, not a
concentration and not multiplied by the replacement fraction again. Explicit
zeros are required; unknown species and positive charges for sealed species
refuse. A zero replacement fraction cannot introduce a positive charge.

The exchanged carrier occupies the same volume it replaces. All participating
species must share one finite non-vapour receiver role and volume. The combined
post-exchange receiver must remain within each species' existing concentration
support, including its partition coefficient. No density, solvent composition
or water amount is inferred from volume. Exchange leaves the film profile,
interface flux, elapsed time, active boundary coefficients and original exact
declarations unchanged. It consumes one event slot and never refreshes the
history's solver budget. The receipt retains exact incoming amounts separately
from numerical removed amounts; positive incoming charges receive the physical
receiver location, exchange source and event index in `introduced()`.

Temperature phases use `change_conditions` with both retained face conditions
for every species inside the active D/Gamma domain. A separately sourced
`change_transport` phase supplies new molar mutual-D supports, explicit D
selections and positive Gamma cards, allowing a temperature outside the old
domain only when covered by the replacement declarations. The original exact
checkpoint, current molecular profiles, shared water store, damage, receiver
roles/volumes, material ledgers and numerical budget persist. These actions
move no molecules; receiver replacement remains a separate operation. Every
phase rechecks the complete retained concentration envelope, including past
refills and changed partition coefficients at both faces, and re-runs the
complete species/element/isotope reconciliation. No temperature interpolation,
swelling, coupled heating or continuing reaction is inferred. The molecular
history remains an unadmitted selected scenario.

`amount_mol` aggregates current, retained, wiped and retired amounts under the
requested location. The live face amounts remain separately accessible through
`transport().species()`. This distinction prevents a drained liquid from being
mistaken for new vapour or a newly declared charge from borrowing retained
material. `water_amount_mol` aliases the same molecular inventory. Exact initial
and introduced species/element/isotope totals determine the expected amounts;
the final sums are numerical diagnostics, with retained charge and opaque mass
unchanged. The exact checkpoint, its receipts and persistent damage never change.

The `film_history` regression target covers hydrolysis followed by extraction,
carrier replacement and drying; new isotope-labelled charges; retained old
receivers; continuing profiles; cumulative budgets; and transactional refusal.
`receiver_exchange` covers partial water replenishment, repeated exact incoming
charges, initially absent isotope-labelled material, old wipes and detached
receivers, source and physical-location receipts, unchanged damage/charge/opaque
mass, domain refusals, and the same cumulative work bounds.
The meso `molar_history` target exercises the shared transport owner directly.
The same `migrant_film` command accepts an ordered `history` tail, documented in
the [exposure-history guide](../../docs/implementation/MOLAR_FILM_HISTORY.md).
Its final history record retains action chronology, new/old boundary sources,
current profiles and numerical diagnostics. Malformed or failed actions return a
typed refusal without emitting a completed-history record. The
`migrant_film_history_cli` target and explicit native process runner cover this
path, including file/stdin equivalence and strict JSON-lines parsing.
These are selected passive histories on one fixed geometry, temperature, state
and sourced constant-D support. No reaction kinetics, simultaneous
reaction-diffusion, swelling, new scientific authority or total-error certificate
is inferred. Full BD-190/BD-354 verification and admission remain open.

### Exact reaction-history reconciliation

`MigrantState::apply` returns a new state only after validating declarations,
nonnegative remaining amounts, and exact element/charge/nonreacting-bin closure.
The original survives any refusal. `apply_sequence` provides the same property
for an ordered batch. Receipts retain the full declaration, direction, signed
extent and per-location deltas. Transfers, binding and reactions have separate
extent channels.
The cumulative channels are checked before publishing each state. If a long
cycle would exceed the bounded exact representation, the step refuses atomically;
opposite-sign residual terms cancel before summation to avoid a false overflow.

`audit` reconstructs each location's balance:

```text
current - initial = transfer delta + binding delta + reaction delta
```

The residual is exactly zero, not a floating-point tolerance. `audit_candidate`
checks an external exact checkpoint against the booked inventory, including
identity and location. Missing acid after hydrolysis, a stale water amount, an
undeclared transfer or a changed species declaration refuses
`FCHEM-DUR-TRANSITION-UNDECLARED`. Exact representation overflow retains the
existing `FCHEM-NUM-OVERFLOW` refusal; invalid formula/stoichiometric proof errors
retain their owner codes. Candidate reconciliation is not a measurement-fit or
uncertainty-enclosure operation.

Inputs are bounded to 256 species, 2048 initial entries, 128 mechanism terms and
512 history steps, with bounded declaration strings. The crate is pure Rust,
forbids unsafe code and has no runtime, network, observation or admission writer.

## Scope of verification

The regression controls exercise the plan's 1.0 mmol ester / 0.5 mmol water /
0.2 mmol hydrolysis extent, exact reaction-product transfer, reversible sorption
and binding, and extraction followed by drying. They check that unexplained
0.05 mmol acid loss and a stale water store refuse, and that damage cannot restore
extracted sol. Seeded histories check reactions and transfers together.

This supplies executable kernels toward INV-DUR-50 and G-DUR-50. It does not close
the full BD-354 admission/ledger gate, qualify J-B-05, or promote the M2 schedule.
Coupled transport/kinetics, empirical surface cards, measured rate-card domains,
general mechanical response and full journey admission remain open.

## Damaged-network plateau mechanics

`solve_history_plateau` composes `solve_history_scission`, the surviving network's
`NetworkDensity`, and `PlateauResponse`. No new material law is implemented.
`DamagedNetworkReference` binds a named network and damaged family/phase to the
completed physical-history step count, a sourced dry reference volume, an explicit
same-state/population premise, and sourced temperature/frequency applicability.
The measured method-keyed Tg and query must share that damaged phase scope.
The existing plateau owner enforces a positive declared margin and a complete
use-temperature band strictly above measured Tg plus that margin. The complete
query support must also fit the authored applicability. A later physical step
cannot silently reuse the old reference; a matching new declaration is required.
These labels and positions preserve caller intent, not scientific authentication.

The optional `RetainedNetworkMass` has its own source and same-state/population
mapping. It is never derived from group formulas, cleavage extent or original
precursor sol fractions. The existing density owner requires positive dry mass
no greater than the initial precursor inventory; uptake needs another model.
Without this optional mass, shear remains available while mass density and
finite strand molar mass remain absent. Strand molar mass uses retained mass
divided by effective strand moles directly, preserving cancellation of the
shared volume. At reverse gel the permanent members vanish and the strand-mass
status reports no network.

`HistoryPlateauSolution` retains the complete scission report, damaged reference
and existing plateau response. It is Estimated/unadmitted, supplies no grant,
and leaves the chemical state untouched. The affine/phantom members are permanent
shear on the declared dry reference; their spread is not a physical error bound.
No entanglement, swollen tangent, full stress curve, tack acceptance or service
life is inferred. Scission occupancy is never reinterpreted as chemical conversion
for a cure-Tg law. The library and authored CLI controls cover an independent
A3+B3 quarter-deletion `νRT` oracle, reverse gel, complete input supports,
reference-state refusal, retained-mass provenance and unchanged chemical history.

## Booked bond cleavage to conditional network statistics

`solve_history_scission` connects a declared bond census to the existing
`fchem-rung-network::solve_scission` owner. The mapping explicitly selects the
**initially formed A–B bond population**, with one tracked bound group per bond,
uniform independent cleavage of every initially formed A–B bond, and terminal
remnants that introduce no new connectivity. These are caller-supplied physical
premises; exact accounting does not establish them experimentally.

The original network conversion must be a sourced point value. The initial
tracked amount must equal the exact A-group inventory times that conversion.
The tracked group must belong to the named network. Reaction receipts supply
the actual booked loss, including the selected forward/reverse law, mechanism
source and signed extent. The loss fraction is the lost bond moles divided by
the original formed bond moles, without a second independently supplied scission
fraction. Water and the products remain accounted for in the migrant inventory.

Binding in that network, regeneration of intact bonds, other consumed network
groups, unclassified bound-group chemistry and reactions touching a second
network refuse. Typed precursor-internal and pendant populations also refuse:
an ester in a polyester soft segment is not automatically an initially formed
A–B network edge. Unrelated free-molecule reactions do not change the census.

The returned solver result retains the original network input. Its occupied
bond probabilities are connectivity variables, not a new chemical-conversion
measurement. Sol fraction and species sol shares remain on the **original
precursor mass basis**, as defined by the network owner. They do not report the
current film mass, escaped fragments or measured extractables. The response is
a conditional topology calculation, with no modulus, tack, oxidation/hydrolysis
rate, lifetime or scientific admission inferred.
The mapping requires a non-overlapping group census on that same precursor
batch. Precursor masses are caller-declared weights; this adapter does not
reconstruct or reconcile them from the partial reacting-group formulas.

For the declared perfect A3+B3 control, consuming 0.75 mol of 3 mol formed bonds
gives a 1/4 cleavage fraction and the independent closed-form sol fraction
1/27. At total cleavage 1/2, the conditional infinite network disappears. The
CLI's `network-scission.ledger` supplies a balanced reacting-group example,
using CHNO2 + H2O → NH2 + OH + CO2 with the explicit bond-population premise.

## Melting heat after cycling

`retention::analyze` reduces the [melting branches](../../docs/implementation/PCM_RETENTION.md)
of one original composite coupon under a declared program. It uses the PCM trace integrator
with a common original mass in mg. It makes no core card. Dividing corrected total areas
keeps the common original mass out of the ratio. A shared multiplicative calibration cancels
only with an explicit common-gain declaration. The result describes the supplied scans only.

## Sampled tack documents

`tack_documents::Withdrawal::parse` reads one PROT-TACK-01 pull-off, and
`tack_documents::panel::PanelDocuments` reads a schedule of visits with one such
document for each visit, or a stated reason for its absence. Both take text that
the caller already holds and open no file. `cli::probe_tack` and
`cli::tack_panel` turn the answer into the JSON record; the examples
`probe_tack` and `coating_crossing` call them.

`cli::coating_crossing::CrossingQuestion` reads the other document of that
example, a failure law with the question asked about it. `fchem durability
crossing` answers the same document.

- A document holds at most 1 MiB and 16,384 samples. A schedule and its
  withdrawals together hold at most 16 MiB, 4,096 visits and 256 inspections.
  The commands stop reading one byte past a limit.
- A number in a trace is a decimal, an integer, a fraction, or a decimal with a
  power of ten between -30 and 30, such as `1.25E-03`. It is read exactly.
- A refusal about a planned visit names its specimen and checkpoint.
- A repeated, unknown or missing field is refused and named. The five
  calibration rows come together or not at all, and so do `probe_site` and
  `exposure_protocol`. A trace in a panel must have its calibration.
- `PanelDocuments` matches traces with visits by their acquisition reference, so
  the order in which they are added changes nothing. Every trace must belong to
  exactly one planned visit.
- For `origin=declared-measurement` the trace itself must name its site and
  exposure, and both must agree with the plan. A synthetic control may omit them.
- `PanelAnswer::missing` lists the visits without a trace. Their specimens stay in
  the count, as clear for the lower bound and as failed for the upper one.
- Peak stress is in Pa and work in J/m². Only a value strictly above the
  threshold is a failure.

An answer describes the named specimens at the named inspections. It carries no
grant, and it says nothing about finger tack, other methods or service life.
`tests/tack_documents.rs` covers the limits, the sixteen corners of a calibration
box, the order of the documents and every refusal above.
