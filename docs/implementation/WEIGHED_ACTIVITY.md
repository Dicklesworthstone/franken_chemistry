# Could this liquid coexist with the proposed last crystal?

A measurement gives **grams**. Phase equilibrium depends on **activity**. If the last crystal is
pure A, the phase functions give the activity A would need in the liquid at that temperature and
pressure. Divide by the mole fraction of A to find the required activity coefficient γ.

Use `phase_composition` in the [research calculator](../delivery/BD-554/thermal.py) for this inverse
question. Use [the native recipe search](LIQUIDUS.md) to choose mole portions before weighing.
Both calculations are **Estimated**. A composition or a temperature supplied here is an input to
the comparison. It cannot serve as an independent prediction of that same observation.

## Equal masses can reverse a conclusion

Run this example from the repository root. A and B are synthetic labels. A has twice the molar
mass of B. Both have 50 g in the liquid. The phase functions for A are invented.

```sh
python3 -IB docs/delivery/BD-554/thermal.py - <<'JSON'
{
  "operation": "phase_composition",
  "inputs": {
    "smiles": "A",
    "temperatures_K": [250, 300, 325],
    "phase_data": {
      "pressure_Pa": 101325,
      "grid_K": [250, 350],
      "liquid": {"g_ref_J_mol": [2000, 2000], "h_J_mol": [[12000, 12000], [12000, 12000]]},
      "crystals": {"alpha": {"g_ref_J_mol": [0, 0], "h_J_mol": [[0, 0], [0, 0]]}}
    },
    "composition": {
      "total_g": 100,
      "ingredients": {
        "A": {"grams": [50, 50], "molar_mass_g_mol": [100, 100]},
        "B": {"grams": [50, 50], "molar_mass_g_mol": [50, 50]}
      }
    }
  }
}
JSON
```

A contributes 0.5 mol, B contributes 1 mol. The mole fraction of A is 1/3. At 250 K,
`G_liquid − G_alpha = 12000 − 40 T` gives 2000 J/mol, so `ln a = −2000/(250 R)`.
The required `ln γ = ln a − ln x` is about **+0.1364**.

Replace the entire `composition` object with `{"mole_fraction": [0.5, 0.5]}` to test equal
numbers of molecules instead. Now `ln γ` is about **−0.2690**. Mistaking the mass share for
the mole share would reverse the sign.

Read each temperature separately. The intervals in `points` are natural logarithms.

| Result | What follows under the supplied assumptions |
|---|---|
| `required_gamma` is `above_one` or `below_one` | Equilibrium with this pure crystal would require a departure from ideal liquid behavior in the indicated direction. |
| `required_gamma` is `unresolved` | The bounds on ln γ include zero. This alone cannot establish ideality or coexistence. |
| `above_pure_liquid` is true | The whole required activity range exceeds one. Even a nonideal liquid cannot sustain that stable equilibrium against the pure liquid. See 325 K in the example. |
| More than one entry in `possible_solids` | The phase data leave more than one candidate crystal of A. |

## Describe the liquid

Use the same `smiles`, `phase_data` and `temperatures_K` as
[`phase_activity`](../lab-notebook/thermal-memory/extension/ACIDS.md#what-would-those-temperatures-require).
The calculator treats each identifier as a label. Supply independently checked molar masses,
pressure and pure phase data, including [finite cells](CELL_FUSION.md) when appropriate.
Use one composition for all requested temperatures. Compare different liquids in separate requests.

* For a measured mole fraction give only `mole_fraction` as a positive interval within (0, 1].
* For masses give `total_g` as one fixed positive number and `ingredients` with 1 to 64 keys.
  One key must match `smiles` exactly. Each ingredient requires an interval in grams and a
  positive molar mass interval in g/mol. Repeat a value for an exact input. Represent known
  mass shares on a 100 g basis if convenient.
* Optionally add `total_mol` alongside `total_g` and `ingredients`. It bounds the total moles of
  **all molecules** on the same basis. For example, a count of acid equivalents only supplies
  this quantity when each molecule contributes exactly one measured equivalent.
* A remainder group may use bounds on its effective mass per mole. Keep all of A in its own
  row. Do not substitute uncalibrated peak areas, a grade name or an uncertain total mass
  for a known composition. See [the C22 comparison](../rigor/ACID_LINEAGE.md#can-an-85-label-settle-the-midpoint).

The program accepts `total_g` from 10⁻¹² to 10¹², masses from 0 to 10¹² g, molar masses from
10⁻⁹ to 10¹² g/mol and amount bounds from 0 to 10²⁴ mol. The solver treats intervals as
simultaneous bounds. It refuses infeasible totals or any case that allows A to be absent.
A feed describes the liquid only if no mass has been lost or partitioned into other phases.

## How the total constrains a weighing

For fixed mass t of A, the other ingredients weigh `total_g − t`. Give each its minimum grams.
To minimize their moles, take their highest molar masses and fill the remaining grams in order
of increasing mol/g, respecting each maximum. Reverse these choices to maximize their moles.
Moving any available gram to a cheaper rate proves the minimum rule. The resulting bounds
are piecewise linear. In grams and moles the constraints are linear, so every amount between
the two bounds is attainable under this model.

The optional amount assay must intersect the possible total moles at t. Intersecting each
linear bound with the assay gives the allowed interval of t. To minimize x at a given t,
take the least feasible moles of A and most feasible moles of everything else, respecting
the **same** assay. Both bounds on moles of A increase with t and both bounds on remaining
moles decrease. Therefore the extreme fractions occur at the ends of the clipped interval.
The [solver](../delivery/BD-554/thermal_composition.py) uses the shortest decimal representation
of each decoded composition number. This keeps 0.1 g plus 0.2 g consistent with 0.3 g without
adding a tolerance. Extra input digits lost while reading JSON cannot be recovered. Arithmetic on
those decimals is rational. Reported intervals are rounded outwards, so even an exact decimal can
need two adjacent floating-point endpoints. The original phase calculations are unchanged.

For example, let 10 g consist of A (1–8 g, 2 g/mol), B (0–6 g, 1 g/mol) and C (0–6 g, 4 g/mol).
An assay of 8 mol requires 4 g of A, 6 g of B and no C. Checking only 1 and 8 g of A would
miss the unique solution. With 4 mol instead, the possible mass of A runs from 3 to 6 g
and its mole fraction from 3/8 to 3/4. Both cases are in the
[executable checks](../delivery/BD-554/test_thermal_composition.py).

These are necessary conditions for a single homogeneous liquid and the specified pure last
crystal. They do not test other species' solids, solid solutions, liquid separation, kinetics,
or whether an observed range is a final clear melt. The report issues no grants.
