# Recipe-bound recharge against a finite receiver

`recipe_coupled_recharge` can derive the complete thermal inventory from an
authored foam recipe or a jointly selected measured article, then recharge it
against one warming or cooling finite receiver. The original recipe and weighing
supports, separate cooling and melting DSC records, core-loading selection,
sensible capacity and class melting shares remain attached to the result.

This composes the existing recipe inventory and finite-receiver kernels. It is an
**Estimated, unadmitted common-temperature model** under plan §16.8. It does not
admit the common-temperature premise, identify capsule integrity or close the
M3 thermal-provider bead.

## Select the thermal boundary explicitly

Use the existing `recipe_coupled_recharge` command (`fchem meso foam-coupled-recharge`) and replace all prescribed
`--stage` declarations with the following receiver options, before `--foam` or
`--weighed-article`:

~~~sh
--bath-capacity-j-k 500 500 illustrative 'synthetic receiver sensible capacity' \
--bath-initial-temperature-k 290 290 illustrative 'synthetic initial receiver charge' \
--bath-temperature-domain 280 320 \
--bath-assumption 'synthetic isolated well-mixed receiver with constant sensible capacity' \
--contact-stage first \
  20 20 illustrative 'synthetic first contact duration' \
  1 1 illustrative 'synthetic first contact conductance' \
--contact-stage next \
  30 30 illustrative 'synthetic second contact duration' \
  0.5 0.5 illustrative 'synthetic second contact conductance'
~~~

Capacities are J/K, temperatures K, durations s and conductances W/K. Every
quantity requires its original input kind and source. The finite-receiver
point-input restrictions still apply. Supplying any receiver option selects this
boundary and requires the complete receiver declaration; there is no default
capacity or temperature. Mixed `--stage` and receiver options refuse.

The existing recipe grammar is unchanged: declare the separate crystallization
DSC, whole-article specific sensible capacity, explicit physical or balance
selection, complete population and independent `--melting-share` allocation.
Total `--crystallization-energy-j` and `--heat-capacity-j-k` inputs remain
forbidden because the conserved recipe supplies them.

For the full synthetic authored recipe, start from
[`recipe_coupled_recharge_args.json`](../examples/recipe_coupled_recharge_args.json).
Replace its two `--stage` groups, each with 13 following values, with the receiver
options above. The native-process test
[`recipe_finite_bath_process.py`](../../annex/fchem-rung-meso/tests/recipe_finite_bath_process.py)
performs that composition and checks its output against independent analytic
controls:

~~~sh
cargo build --locked --manifest-path annex/Cargo.toml -p fchem-rung-meso \
  --example recipe_coupled_recharge
python3 annex/fchem-rung-meso/tests/recipe_finite_bath_process.py \
  annex/target/debug/examples/recipe_coupled_recharge
~~~

Use the actual executable path if `CARGO_TARGET_DIR` relocates build output.

## Conservation and next-melt capacity

The selected retained core mass times the independent crystallization DSC heat
sets the available exotherm. Selected final article mass times the sourced
sensible specific capacity sets the specimen heat capacity. Receiver capacity
is additional sensible storage and cannot add PCM mass or next-melt capacity.

Each contact stage carries forward specimen temperature, receiver temperature,
integrated hazards, surviving population and partly grown cohorts. The specimen
and receiver have separate heat ledgers, and their sensible changes sum to the
released crystallization heat. The original receiver charge is used only at the
beginning of the history.

Next-melt capacity uses the separate melting DSC support and the declared
melting shares of the actual crystallized fractions. Cooling-energy shares are
not substituted for those shares. Material in nucleated but incompletely grown
capsules remains partly unavailable. A declared zero cooling exotherm therefore
does not erase a positive independent melting inventory.

The resulting intervals retain melting DSC support and arithmetic rounding
conditional on the computed trajectory. They are not global numerical-error or
physical-uncertainty enclosures. The selected thermal point does not replace its
original uncertain recipe and DSC supports.

## Library checkpoints

`PcmRecipeThermalInventory::couple` still checks that the population carries the
exact recipe-derived energy and sensible-capacity inputs, including their
provenance. The bound population now offers:

~~~rust
let first = inventory
    .couple(population)?
    .finite_bath_recharge(&receiver, &first_contacts, controls)?;
let continued = first.continue_recharge(&later_contacts)?;
let capacity = continued.final_capacity();
~~~

`BoundFiniteBathRecharge` retains the original bound recipe, full thermal
trajectory and all stage capacities. Continuation uses the same receiver and
private solver checkpoint, including growing cohorts and the original cumulative
work allowance. No reconstruction from rounded report fields occurs.

For an actual jointly selected weighing, use
`WeighedThermalInventory::finite_bath_recharge`. It returns
`WeighedFiniteBathRecharge`, which similarly retains the weighing, material
selection, partial-retention declarations, both DSC records and capacities while
supporting `continue_recharge`. Independent typed totals, even if numerically
equal, cannot replace its derived inventory. Partial capsule mass retention
without a supported retained-core premise keeps its existing refusal.

## JSON and counted observations

The fixed-boundary command retains its existing schemas. Finite-receiver results
identify their boundary explicitly:

| Input | Top-level schema |
|---|---|
| Authored foam recipe | `fchem.recipe-finite-bath-recharge.v1` |
| One joint weighing selection | `fchem.weighed-article-finite-bath-recharge.v1` |
| Counted complete weighing selections | `fchem.counted-article-finite-bath-recharge.v1` |

Single-article results carry the complete `fchem.finite-bath-recharge.v1` report
under `finite_bath`, plus `stage_capacities` and `final_next_melt_capacity`.
Original recipe and source fields remain alongside them. All successful
predictions say `Estimated`, `admitted: false` and `grants: []`.

`--empirical` keeps its finite-sample meaning. Every distinct observation is one
complete article and receiver experiment from the same declared receiver initial
condition. Articles do not share a single receiver across observations. Counts
weight the results; they do not multiply executed trajectories or restart the
work budget. Stage means now include receiver temperature and receiver sensible
energy change. J/g is computed for each article using its own finished mass
before averaging. The complete sample shares one `MAX_WORK` allowance, and any
failed observation returns a refusal without a partial aggregate.

## Remaining scope

This path has one constant-capacity mixed receiver and a common-temperature
specimen. It does not supply separate core, shell and matrix temperatures,
receiver phase change, external heating, receiver replacement, remelting or
damage kinetics. Those require additional explicit physical state and source
models. No measured endpoint validation or operation grant is created by this
composition.
