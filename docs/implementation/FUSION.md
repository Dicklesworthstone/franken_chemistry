# Which crystal melts last?

**Estimated.** Given simultaneous bounds on the phase functions of one pure substance at one
pressure, `fchem screen fusion` bounds the final equilibrium melting temperature and molar fusion
heat. It identifies which of the listed crystals could be last. A SMILES identifies the molecule.
The caller supplies all the energies, their common reference and the competing forms.

## A crystal can disappear before its own melting point

Run the [invented example](../../annex/fchem-cli/examples/inputs/two-solids.json) from the repository root.

```sh
fchem screen fusion annex/fchem-cli/examples/inputs/two-solids.json --origin synthetic --source 'invented phases'
```

For this example only, the molar Gibbs energies in J/mol are straight lines in absolute temperature.
At 101325 Pa the liquid has G = 12000 − 40 T, alpha has G = 0 and beta has G = 4500 − 16 T.
Alpha starts as the stable solid at 250 K. Beta overtakes it at 281.25 K. The liquid crosses alpha
at 300 K while beta is still more stable. At **312.5 K** the liquid finally crosses beta. The
reported fusion heat is 12000 − 4500 = **7500 J/mol**. The 4500 J/mol difference between the
solids belongs to an earlier transition.

Try changing beta's reference energy from `[500, 500]` to `[750, 750]`. All three Gibbs curves
then meet at 300 K. Both solids remain in `possible_last`. The heat of fusion is 12000 J/mol
for alpha and 7500 J/mol for beta. The overall heat interval covers both. It does not specify
their amounts. Widen that reference to `[600, 900]` and the reported temperature range becomes
300 to 307.377050 K. The separate candidate rows show that alpha could only melt last at 300 K.

Here is a way to run the tie without changing the example file.

```sh
python3 -IB -c '
import json, sys
x = json.load(sys.stdin)
x["inputs"]["phase_data"]["crystals"]["beta"]["g_ref_J_mol"] = [750, 750]
json.dump(x, sys.stdout)
' < annex/fchem-cli/examples/inputs/two-solids.json |
  fchem screen fusion - --origin synthetic --source 'invented tie' --format json
```

The example uses the graph of hexanoic acid for identification only. None of the three invented
curves is evidence about hexanoic acid. The [two prior acid failures](../lab-notebook/thermal-memory/extension/ACIDS.md)
stand. An actual prediction needs independently calculated liquid and solid free energies with a
common pressure, normalization and uncertainty, plus convergence checks on phase sampling, cell size
and the Hamiltonian. A crystal structure by itself cannot supply those inputs.

## What to give the program

Use one JSON request as in the example. For the same molar inputs the original study can be run with
`python3 -IB docs/delivery/BD-554/thermal.py - < annex/fchem-cli/examples/inputs/two-solids.json`.
Its [calculator](../delivery/BD-554/thermal_equilibrium.py) also supports other operations and
measured liquidus constraints. The native command takes the `melting` operation with
`inputs.smiles` and `inputs.phase_data`. Keep measured comparisons and the temperature being
predicted out of the input. For discrete states, use the [cell format](CELL_FUSION.md) in place
of the molar functions below. It also gives the volume change and local pressure slope.

* Use `--origin computed` for independent calculations, `measured` for measured functions,
  `calibrated` for functions that rely on calibration, or `synthetic` for invented examples.
  Identify the calculation, experiment or assumption with `--source`. These are declarations.
  For mixed provenance, disclose the dependencies in the source and any use of calibration.
* Give `pressure_Pa` as a positive absolute pressure. Use 2–256 increasing temperatures in
  `grid_K`. Every phase must cover this same grid at that pressure. Changing the pressure label
  cannot correct energies for a pressure change.
* Supply one `liquid` and a `crystals` object with 1–32 named forms. Each phase needs an
  `h_J_mol` array with one [low, high] pair at every temperature, including the first.
  Use molar enthalpy of that phase on the same energy zero throughout. No midpoint is taken.
* Give each phase a `g_ref_J_mol` interval at the first temperature, or replace that field with
  one `linear_coupling` object as below. The phases need the same entropy convention too.
  Independent offsets per phase can move the temperature by an arbitrary amount.
* Use plain decimal numbers with at most six significant fractional places. Magnitudes must be
  at most 10¹², and temperatures positive and at most 10⁶ K. The UTF-8 input is limited to 4 MiB
  and 16384 colons. Use distinct keys. The file or stdin, origin and source are bound to replay.

### Thermodynamic integration

For example, replace the liquid's `g_ref_J_mol` field with this member, keeping its enthalpy grid.

```json
{
  "linear_coupling": {
    "g0_J_mol": [1000, 1000],
    "lambda": [0, 0.5, 1],
    "mean_delta_u_J_mol": [[1100, 1100], [1000, 1000], [900, 900]]
  }
}
```

Use a normalized reference free energy at coupling zero. At **fixed** temperature, pressure,
phase restriction and counting measure, let U(λ) = U₀ + λ(U₁ − U₀). Supply simultaneous bounds
on the ensemble mean of U₁ − U₀ in J/mol at 2–1024 increasing couplings including 0 and 1.
A raw frame, its extrema or a path that changes which configurations are counted cannot serve as
these means. The temperature grid still describes the target at λ = 1.

The mean is the derivative of G with respect to λ. Its slope is proportional to the negative
variance of the energy difference. Consequently the mean cannot increase. The solver intersects
the bounds with this ordering, integrates the right and left sums and adds the reference range.
Here the liquid starts with G in [1950, 2050] J/mol. The resulting melting interval is
309.917355 to 315.126051 K. The output shows the resulting reference interval for every phase.

## How to read the bounds

For each crystal form compare ΔG = G(liquid) − G(crystal). Stable solid means the lowest
solid G, hence the **largest** ΔG. At fixed pressure, d(ΔG/T)/dT = −ΔH/T². A nonnegative
heat capacity makes each phase enthalpy nondecreasing. Intersect each lower bound with every
earlier lower bound and each upper bound with every later upper bound. On a grid segment [a,b],
the least possible ΔH is the liquid low at a minus the solid high at b. The greatest is the
liquid high at b minus the solid low at a. The least must be positive for an ordinary crossing.

For a constant heat limit H on that segment, ΔG(b) = H + (ΔG(a) − H)b/a. The crossing, if
present, is at a H / (H − ΔG(a)). A larger H or smaller initial difference can only advance it.
The program uses integer arithmetic in millionths of the input units. Products with coupling
increments and the propagated Gibbs energies use trillionths of a J/mol. At each temperature step
it rounds the energy limits outward by less than that unit. Crossing temperatures round outward
to millionths of a kelvin. Decimal strings in the result preserve the reported endpoints.

* `dominated` lists crystals proven to be above another form on the entire grid by a direct
  comparison that cancels the liquid. `earlier` lists other crystals whose upper crossing
  precedes the latest lower crossing. Neither contributes to the reported heat.
* The maximum lower and maximum upper crossing bound the last melt. `possible_last` retains
  each surviving crystal with its own intersection with this temperature range. Heat bounds
  use only cells that intersect the candidate's window, or the node value for an exact node.
  These are outer bounds. Overlap alone cannot establish a tie or joint attainability.
* If the first point does not establish a stable solid or the final point does not bracket
  all remaining crossings, extend the grid or improve the energy bounds. Inconsistent branches
  or unresolved positive heat need better calculations or a different phase model.

The screen does not identify the phases in an experiment, determine melting rates, or predict
a heating trace. A foam lot can have a different composition, onset, midpoint, heat per gram and
freezing history. Its `decide touch joint` record needs separate lot and endpoint evidence.
