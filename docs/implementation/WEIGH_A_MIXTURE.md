# Weigh a recipe selected in mole portions

A scale reads grams. The [last-melt calculation](LIQUIDUS.md) compares whole **mole** portions.
Use `--batch-g` to convert the chosen recipe to a stated total. It works on the original input,
including for [cell spectra](CELL_FUSION.md) and [regular liquids](REGULAR_LIQUID.md).

```sh
F=annex/fchem-cli/examples/inputs/partial-melt.json
fchem screen liquidus "$F" --origin synthetic --source 'invented mixture' --batch-g 100
fchem screen liquidus "$F" --origin synthetic --source 'invented mixture' --batch-g 100 --heat-from 210K
```

Both commands choose the same allocation as the [original example](PHASE_FRACTIONS.md).
The second also asks about the [heating interval](MIXTURE_HEATING.md). Adding `--fractions` or
`--solidus` still reports phase amounts and compositions on their original mole basis.

## A 100 g example

The phase energies in [the input](../../annex/fchem-cli/examples/inputs/partial-melt.json)
are invented. Its four molecular structures give three different formula masses.

| SMILES | Mole portions | Grams in a 100 g batch, rounded outwards |
|---|---:|---:|
| `CC(=O)O` | 10 | 7.4046 to 7.4063 |
| `CCC(=O)O` | 30 | 27.4029 to 27.4080 |
| `CCCC(=O)O` | 30 | 32.5917 to 32.5975 |
| `CC(C)C(=O)O` | 30 | 32.5917 to 32.5975 |

The last two species have the same formula. Their structures and their phase data remain
distinct. Taking 10, 30, 30 and 30 **grams** instead would change the composition. To check a
structure independently, try `fchem structure inspect 'CC(=O)O'`.

`batch.programmed_total_g` is the requested feed mass. `batch.ingredients` lists only components
with positive portions. Every unlisted component has zero mass. A single occupied component
receives the exact total. Each row records the SMILES, the molar mass in g/mol, the mass in
grams and the conditions on the mass calculation. The row intervals describe separate bounds
on one jointly constrained recipe. Selecting every low endpoint would usually leave a shortfall.
Changing the requested grams scales the ingredient masses without changing the temperatures,
mean molar mass or energy per gram.

## How the conversion works

For component i, let nᵢ be its mole portions and Mᵢ its molar mass in g/mol. With B grams of feed,

```text
Aᵢ = nᵢ Mᵢ
mean molar mass = Σ Aᵢ / Σ nᵢ
grams of i = B Aᵢ / Σ Aⱼ
```

For a lower gram bound take the low Aᵢ in *both* places and high masses for all other
ingredients. Reverse those choices for the upper bound. This encloses all simultaneous
masses even if several elements or the molar mass constant are shared. It need not be tight.
Molar masses are rounded outwards to 10⁻⁹ g/mol before combining. The mean and the converted
intervals are also rounded outwards at nine decimal places. The digits describe arithmetic,
not scale accuracy.

The mass source is the pinned `fchem-elements` calculation used by `structure inspect`.
Unlabelled atoms assume normal terrestrial material. An explicit isotope uses its nuclide
mass. For example, changing just the first SMILES to `[13CH3]C(=O)O` raises its calculated
share to about 7.519 g. This example holds the supplied phase functions fixed to isolate
the mass conversion. A physical isotope substitution can change the phase functions too.
Use phase data matching the actual isotopologue. A missing mass is a refusal.

## Heat per original gram

With `--heat-from`, `batch.heating` divides the molar heat intervals by the positive interval
`batch.mean_molar_mass_g_mol`. In this example that mass is about 81.09 g/mol. From 210 K to
235 K the pooled charge gains about 5794 J more than the separate ingredients per original
mole, or 71.45 J more per original gram. Starting at 235 K and heating to 310 K instead
reverses the ordering. `gain_J_g` uses the paired difference. `mixing_change_J_g` is already
included in `pooled_J_g`. The denominator includes all the feed, even what remains crystalline.

These are **Estimated** equilibrium results for pure molecular feeds. They say nothing about
the concentration of an ingredient in a commercial stock, retained solvent, additives,
encapsulation losses or weighing errors. Check lot identity, purity and isotope composition,
measure delivery errors, and repeat the phase calculation with the actual composition before
interpreting a thermal comparison. No heating rate or performance in a foam follows.

If the liquid composition is already known by mass, [test a proposed last crystal](WEIGHED_ACTIVITY.md)
against the actual weighing intervals and any independent total amount measurement.
