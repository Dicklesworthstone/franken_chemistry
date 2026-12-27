# How much of this recipe is liquid?

A liquidus tells you when the last crystal can disappear. Below that temperature a
batch can be dry or partly liquid. Add `--fractions` to
[`fchem screen liquidus`](LIQUIDUS.md) to find out which, and how much of each
ingredient is still crystalline. Add [`--solidus`](SOLIDUS.md) to bound when the first
liquid appears and how its composition differs from this inventory.

```sh
fchem screen liquidus annex/fchem-cli/examples/inputs/partial-melt.json --origin synthetic --source 'invented mixture' --fractions
```

## Read the answer

The [invented input](../../annex/fchem-cli/examples/inputs/partial-melt.json) has four
substances and 100 equal mole portions. Each liquid has a Gibbs energy 12000 − 40 T J/mol
above its own crystal at 101325 Pa. The first ingredient is limited to ten portions.

The returned recipe has 10 portions of the first ingredient and 30 each of the others.
The lowest possible last-melt temperature is about 239.950 K. At 235 K each ingredient
can supply at most 26 whole portions in a completely liquid recipe. Even 10 + 3 × 26
falls short of 100, so the target is `excluded`. Yet the chosen recipe is **48.29%
liquid by mole** at that temperature.

| Ingredient in the input | Feed | Liquid at 235 K | Solid at 235 K |
|---|---:|---:|---:|
| `CC(=O)O` | 10 | 10 | 0 |
| `CCC(=O)O` | 30 | 12.7618 | 17.2382 |
| `CCCC(=O)O` | 30 | 12.7618 | 17.2382 |
| `CC(C)C(=O)O` | 30 | 12.7618 | 17.2382 |

These are estimates for synthetic phase functions. The structures identify the rows.
All amounts count moles in the same unit as the feed. A portion can split between phases.
Temperature alone gives no conversion to mass, volume, latent heat or cooling power.

Change only `target_K` in the request to explore the same recipe.

| Temperature (K) | Liquid mole fraction | Interpretation |
|---:|---:|---|
| 230 | 0 | No liquid can be stable. |
| 232.890809 | 0 | Just below the first drop in this model. |
| 232.890810 | About 0.40 | All ten portions of the first substance are dissolved. |
| 235 | About 0.482854 | Three crystal phases remain. |
| 240 | 1 | The whole batch is liquid. |

At the exact temperature where the four saturation fractions sum to one, **any**
amount from 0 to 40 portions of liquid can coexist with the remaining solids. A temperature
rounded to six decimals cannot select an amount at that transition. A phase-resolved
measurement, or a total enthalpy and the corresponding thermal data, could help.

## What to use in the JSON

The result still gives the chosen `recipe`, the best liquidus interval and
`at_target` across **all** allowed allocations. The extra `payload.fractions` object
refers to **that recipe alone** at `target_K`. The solver minimizes the upper bound on
the last-melt temperature. It does not maximize the amount of liquid at a lower temperature.

* `liquid_mole_fraction` bounds the total moles in the liquid divided by the whole feed.
* `state` is `solid` for [0, 0], `liquid` for [1, 1], `partial` for bounds strictly
  between zero and one, and `unresolved` otherwise. An unresolved interval can reflect
  multiple equilibria, uncertainty in the supplied functions or numerical bounds.
* `amounts` follows the order of `recipe`, which can differ from input order. Match by
  `smiles`. Within a row, the lower `liquid_parts` bound and upper `solid_parts` bound
  add to the feed exactly, as do the other two ends. Solid amounts include every crystal
  form of the ingredient together. `possible_last` at the liquidus does not specify the
  crystal form at a lower temperature.
* Use the bounds in the JSON for calculations. Total and row amounts round outward
  independently. Mixing unrelated endpoints can describe an impossible inventory.

The same switch works with [finite cells](CELL_FUSION.md). In
[the two-component example](../../annex/fchem-cli/examples/inputs/level-mixture.json)
change `target_K` from 199 to 198. Of the 38 and 62 molecular portions, all 38 of the
first dissolve and about 0.16128 of the second remain crystalline. Counting cells would
give a different composition because the two cells contain different numbers of molecules.

## Check the balance

Assume a single ideal homogeneous liquid and separate pure solids. Each present
ingredient i has a saturation mole fraction

    s_i = min over forms j of exp((G_solid,ij − G_liquid,i)/(RT)).

Values above one impose no constraint on liquid composition. For a finite cell containing
m molecules use the m-th root of the liquid to solid partition sum ratio. The cell energies
include pressure work. G in the expression above is per mole of molecules.

For a [binary regular liquid](REGULAR_LIQUID.md), solve the saturation condition with
an additional W(1−sᵢ)² in the liquid chemical potential. The solver bounds that root
directly. The balance below then holds with these new saturations.

Write nᵢ for the feed of i and L for total liquid. For L > 0 the amount of i in the
liquid is min(nᵢ, sᵢ L). If solid remains, its chemical potential equals that in the
liquid. If it all dissolves, the liquid composition cannot exceed saturation. Thus

    L = sum_i min(n_i, s_i L).

Omit ingredients with zero feed. Below unit total saturation the liquid cannot exist.
At equality, the allowed L span zero through the smallest nᵢ/sᵢ. Above equality, there
is a unique positive balance. This follows by dividing by L. The right-hand side
starts constant, then decreases strictly once the first component fully dissolves.
A pure feed requires a separate comparison against the crystal before clipping saturation
at one. Even a single ingredient can coexist with its crystal at the transition.

In this example all four saturation fractions are
s = exp((40 − 12000/235)/R). Three solids remain. Substituting gives
L = 10 + 3 s L, hence L = 10/(1 − 3s) ≈ 48.2854.

The implementation starts with all portions liquid. Remove each oversaturated
ingredient from the group assumed fully dissolved and set its contribution to sᵢ L.
Recompute L by dividing the feed still fully dissolved by one minus the sum of the
saturations of those removed. Each such change reduces L. A removed ingredient cannot
return to the fully dissolved group, so the process takes at most one pass per component.

To handle uncertainty the solver inverts the same directed logarithm bounds as
[the recipe search](LIQUIDUS.md), on a grid of 10⁻¹² in mole fraction. Whole-portion
caps alone would lose the split. Increasing any saturation enlarges the set satisfying
L ≤ Σ min(nᵢ, sᵢ L). Its largest L and every dissolved amount can only increase. Evaluate
the low and high corners, keeping zero as the lower end whenever equality could allow it.
The balance uses integer products and ratios until the final outward rounding.

## What would change the interpretation?

The calculation is **Estimated** and conditional on the supplied functions and complete
phase lists. Errors in activity, mixed crystals, a new compound, liquid separation or
supercooling can invalidate it. For a real sample, check pressure, composition and the
identity and amounts of coexisting phases independently at the target temperature. A
clear-melt observation alone cannot establish the amount dissolved at a lower temperature.
