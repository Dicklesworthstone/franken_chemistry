# Which mixture has the lowest last-melt temperature?

`fchem screen liquidus` searches integer recipes. It takes phase functions for 2 to 16
molecular substances, a total number of equal **mole portions**, a range of counts for each
ingredient and a target temperature. It returns one recipe, bounds on the lowest liquidus
and a way to check other recipes at that target. Add [`--fractions`](PHASE_FRACTIONS.md)
to see the liquid and solid amounts in the chosen recipe at that temperature. Add
[`--solidus`](SOLIDUS.md) to bound the first melt and the composition of the first liquid.

**Estimated.** One homogeneous liquid competes with the listed pure crystals. It is ideal
by default. Two ingredients can instead form a [regular liquid](REGULAR_LIQUID.md) with
a declared interaction. The liquidus here is the temperature of the last crystal boundary on
heating at the supplied pressure. A sample exactly on the boundary need not have a unique
liquid fraction. This calculation concerns neither a heating rate nor the heat of fusion of
the batch.

## Try four invented ingredients

Run this from the repository root.

```sh
fchem screen liquidus annex/fchem-cli/examples/inputs/four-solids.json --origin synthetic --source 'invented mixture'
```

In the [example](../../annex/fchem-cli/examples/inputs/four-solids.json) all four liquid
Gibbs energies are 12000 − 40 T in J/mol and each pure crystal has G = 0. Each pure
substance melts at 300 K in this example. The graphs identify the ingredients. The invented
numbers say nothing about those compounds in the laboratory.

The liquid chemical potential of an ingredient at mole fraction x is lower than in its
pure liquid by −RT ln x. Its pure solid and the mixture meet at 12000 / (40 − R ln x)
kelvin. This temperature increases with x. The largest mole fraction must be at least a
quarter, so the equal split of 25 portions each is optimal. All four solids are possible
at the last melt, near **232.891 K**. The four-way tie does not establish how much of
each solid is present.

The table below uses those same synthetic functions. The last row widens the liquid reference
Gibbs energies at 200 K by ±200 J/mol. All portions have the same number of moles.

| Question about 100 portions | Sufficient cap per ingredient | Necessary cap | What follows |
|---|---:|---:|---|
| Liquidus at most 235 K | 26 | 26 | 35 allocations work. For instance, 22 + 26 + 26 + 26. |
| Liquidus at most 230 K | 23 | 23 | Even four times 23 leaves eight portions unallocated. |
| At most ten portions of the first, target 240 K | 30 | 30 | Only 10 + 30 + 30 + 30 works. The last three set the boundary near 239.950 K. |
| Wider reference ranges, target 235 K | 23 | 29 | 969 recipes survive the necessary test. None meets the sufficient test. |

To reproduce the unresolved case without editing the example, run

```sh
python3 -IB -c '
import json, sys
doc = json.load(sys.stdin)
for ingredient in doc["inputs"]["components"]:
    ingredient["phase_data"]["liquid"]["g_ref_J_mol"] = [3800, 4200]
json.dump(doc, sys.stdout)
' < annex/fchem-cli/examples/inputs/four-solids.json |
  fchem screen liquidus - --origin synthetic --source 'wider invented bounds' --format json
```

## Supply your own calculation

* Give a JSON object with `operation` equal to `liquidus`. Its `inputs` are `total_parts`
  (an integer from 1 through 1000000), `target_K` and a `components` list. For two ingredients
  you may add `liquid_interaction_J_mol` as a pair of ordered numbers. It bounds the
  coefficient W in the molar excess Gibbs energy W x(1−x). Include it in the source description.
* Each component supplies `smiles`, `parts` as [minimum, maximum] and `phase_data` in either
  [molar](FUSION.md) or [finite-cell](CELL_FUSION.md) form. Counts are inclusive nonnegative integers. A maximum
  must lie between one and the total. The minima cannot exceed the total in aggregate.
  The maxima must accommodate it. To check a fixed recipe, set each minimum equal to the
  desired count and do the same for the maximum. Omit absent ingredients. For a single pure
  substance use `screen fusion`.
* All substances need the same positive pressure in Pa and the same two outer temperature
  limits in K. Interior nodes may differ. Put the target inside those limits. Use plain
  decimals with up to six places (20 for cell energies in eV). Maximum input size is 4 MiB with at
  most 16384 colons. Supply one source string and declare the origin of the functions as
  `computed`, `measured`, `calibrated` or `synthetic`. Include any fit or shared assumption.
  Changing these labels cannot confer validation.
* Within one species, all forms need a common energy and entropy convention. Different
  substances may use different energy zeros. Supply molar enthalpy bounds and either
  starting Gibbs energy bounds or a linear coupling path for every phase, or give the
  complete cell states of every phase of that substance. Amounts always count equal
  mole portions, even when cell sizes differ. Include all competing forms. Dilution
  can change which crystal matters.
* The same molecule may occur only once. Combine its inventory across sources before
  calling the screen. For amount fractions from masses, divide each pure mass by its
  molar mass before normalizing. Equal grams generally give unequal mole counts.
  Here a chosen count is exact. For an uncertain weighing and a heating duty with two
  ingredients, see [melting recipes](MELT_RECIPES.md).

## How to use the result

`best_liquidus_K` encloses the minimum over all allowed integer recipes. The offered
`recipe` achieves the upper bound or better under the supplied energy bounds. Among choices
at the first sufficient temperature tick it fills from the minima in molecular ID order.
Its own interval is `recipe_liquidus_K`. The rows give its `parts` and each ingredient's
`possible_last` crystal names. Empty lists mean that the ingredient is absent or necessarily
finishes earlier. The recipe need not be the optimum for a particular realization of the
energies.

The two caps in each row apply to **any** recipe at `target_K`. Start at `min_parts` and
allow up to the smaller of `max_parts` and the relevant cap. The sum must be exactly
`total_parts`. A cap below a minimum makes that test infeasible. Otherwise every integer
sum between the sum of minima and the sum of clipped maxima is attainable.

* **supported** means some recipe passes the sufficient caps across the given ranges.
* **excluded** means no legal recipe can meet even the necessary caps.
* **unresolved** means the necessary and sufficient tests disagree. Tighter simultaneous
  energies or a finer temperature grid can decide a near miss. The necessary caps need
  not be jointly attainable for any realization of the true phase functions.

An excluded target still returns a recipe and the bounded minimum. A refusal means that
the inputs do not support this calculation. For example, extend the common grid if the
optimum might be colder than its start or cannot be guaranteed by its end.

## Why the search works

At a nonzero portion count k out of N, compare the chemical potentials for every form s

    ΔG_s(T) = G_liquid(T) − G_solid,s(T) + RT ln(k/N)

The last boundary has been reached when all these differences are nonpositive.
An absent species imposes no constraint. Positive fusion enthalpy makes each ΔG_s/T
strictly decreasing. The [pure calculation](FUSION.md) bounds that enthalpy on every
temperature segment and excludes globally dominated forms.

Starting with a budget of zero at the requested T, work **backward**. If a difference
of B J/mol is allowed at b, the largest allowed difference at a < b is bounded by

    (a B + (b − a) ΔH) / b

using the two segment enthalpy limits. Round the lower bound down and the upper bound
up at each step in trillionths of a J/mol. Subtract the pure starting difference and take
the smallest budget across solids. The result bounds the permitted mixing term at the
first temperature. Comparing its lower endpoint with the upper mixing term gives a
sufficient condition. Comparing its upper endpoint with the lower mixing term gives
a necessary one.

The solver uses R = 8.31446261815324 J/(mol K). It doubles k/N into the interval [1, 2],
bounds ln z there by the series for 2 atanh((z−1)/(z+1)) through degree 39 and subtracts
the corresponding multiples of ln 2. The remaining tail is below 10⁻¹⁸ before rounding.
All operations round outward. The caps increase monotonically with temperature, so two
binary searches give outer limits one microkelvin tick beyond the last failing side or
at the first passing side. Input uncertainty can make the final interval much wider.
The work depends logarithmically on the number of portions.

## Below the last melt

Use [the phase balance](PHASE_FRACTIONS.md) to distinguish a dry batch from a partial melt.
With the first ingredient limited to ten portions, the 10 + 30 + 30 + 30 recipe is about
48.29% liquid by mole at 235 K. At that temperature no permitted allocation melts completely.

## What could invalidate this model?

Separate pure crystals and the chosen liquid activities require evidence. Compounds, mixed
crystals, a liquid split, segregation or a missing form can change the result. For example,
the [earlier clearing panel](../delivery/BD-554/CLEARING.md) failed its temperature
criteria. The [four-acid pool](../delivery/BD-554/isomer/RESULTS.md) is a post-reveal
hypothesis. This example supplies no measurements for it. Check composition, pressure,
phase identity and final clear melt independently before drawing conclusions about a
real formulation.
