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
quantity. `MigrantState` provides this view; the broader `CoatingState` schema,
network mechanical response and surface-response providers remain separate work.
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

## Transactionality and reconciliation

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
network-response coupling and full journey admission remain open.
