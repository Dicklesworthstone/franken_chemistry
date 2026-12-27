# When does this charge first melt?

`fchem screen liquidus` chooses whole mole portions to minimize the temperature of
the **last** melt. Add `--solidus` to find the **first** melt of that same charge.
Add `--fractions` for its phase amounts at the requested target temperature.

```sh
fchem screen liquidus annex/fchem-cli/examples/inputs/partial-melt.json --origin synthetic --source 'invented mixture' --fractions --solidus
```

## One recipe, three temperatures

The [input](../../annex/fchem-cli/examples/inputs/partial-melt.json) gives four
ingredients identical invented free energies. The optimizer selects 10, 30, 30 and 30
mole portions. Only the first ingredient has a cap of ten. The following numbers are
**Estimated** under the stated equilibrium model.

| On heating | K | What the model says |
|---|---:|---|
| First melt | 232.891 | Any amount from zero through 40 portions can be liquid. The liquid, if present, is one quarter of each component. |
| Target | 235 | About 48.29 portions are liquid. All ten portions of the first component have dissolved. |
| Last melt | 239.950 | The charge reaches its liquidus about 7.06 K after first melt. |

The liquid at the target therefore contains about 10/48.29 or 20.7% of the first ingredient,
down from 25% at first melt. The total liquid amount has **increased**.
The target is excluded for complete melting, even though some material is already liquid.

Compare the [equal split](../../annex/fchem-cli/examples/inputs/four-solids.json).
The same four substances are present, so the onset is the same. Enough of every
ingredient is available to melt the entire charge at that temperature. A melting
interval that includes zero can also reflect overlapping uncertainty bounds.

## Read the result

* `solidus.temperature_K` bounds the first equilibrium liquid for the returned recipe.
  It can be much lower than the first pure-component melting point.
* `solidus.melting_span_K` bounds `recipe_liquidus_K` minus the solidus. Use the
  liquidus of this recipe. The lower bound on the best liquidus across all
  allocations can come from a different recipe.
* `solidus.first_liquid` gives **mole fractions within the first liquid**. Match each
  row by `smiles` in recipe order. An ingredient assigned no portions has zero share.
  No composition is assigned to a sample that actually contains zero liquid.
* `solidus.max_liquid_mole_fraction` bounds the **maximum** fraction of the whole
  charge that can be liquid at the boundary. At each realization of the inputs,
  anything from zero to that maximum can coexist. The lower bound on the maximum
  does not mean that much liquid must be present.
* [`fractions`](PHASE_FRACTIONS.md) describes a different question, the amounts
  at `target_K`. Varying the target alone leaves the selected recipe and first
  melt unchanged. Varying the allowable ingredients can change both.

The bounds can refer to different realizations of the energy inputs. Do not combine
their ends as if they specified a single liquid or a measured uncertainty distribution.

## Check the first drop

Assume a single homogeneous ideal liquid and the listed separate pure crystals.
At a fixed pressure let Gₛᵢ be the least Gibbs energy per mole among the crystal
forms of i and Gₗᵢ the pure liquid energy on the same reference. At equilibrium
with the solid the liquid mole fraction is

    sᵢ(T) = exp((Gₛᵢ(T) − Gₗᵢ(T))/(R T)).

In a [binary regular liquid](REGULAR_LIQUID.md) solve instead

    Gₗᵢ(T) + R T ln sᵢ + W (1 − sᵢ)² = Gₛᵢ(T).

The strictly convex liquid has increasing chemical potential in its own fraction.
Positive partial fusion enthalpies make the saturation fractions increase with
temperature before clipping at one. The same arguments apply to the cell partition
sums [per molecule](CELL_FUSION.md). Existing checks for a single liquid, common
pressure, phase references, heat signs and common temperature range still apply.

Omit absent ingredients. For two or more present, a positive amount of liquid
requires the sum of saturations to reach one. Below one no composition can fit
every cap. At the first crossing the liquid must be exactly xᵢ = sᵢ for each
present ingredient. All the solids can supply an arbitrarily small amount of it.
For nᵢ portions of i and N portions overall the largest coexisting liquid fraction is

    min over present i of nᵢ / (N xᵢ).

Here the first ingredient runs out at 10/(100 × 0.25) = 0.4. A trace ingredient can
pin the same boundary but leave very little liquid there. With only one ingredient
present the pure crossing is both boundaries, the span is exactly zero and the
maximum liquid fraction is one, even when the crossing temperature is uncertain.

## Bounds and refusals

The evaluator reuses the [last-melt](LIQUIDUS.md) phase functions and the selected
allocation. A lower temperature where the upper sum is below one and an upper
temperature where the lower sum reaches one enclose the first melt. The proven
last-melt upper bound also suffices as an upper endpoint. Two binary searches
refine those bounds in microkelvin. Each saturation is bounded to a part in
10¹² for the numerical inversion, with energy uncertainty retained. Intersect each
liquid fraction with one minus the sum of the other fractions before bounding the
maximum amount. A lower composition bound of zero gives no finite upper constraint
from that ingredient.

If the cold end could already admit liquid, the command refuses `--solidus` with
`FCHEM-RUNG-OUT-OF-DOMAIN`. Extend the functions to colder conditions with a
justified reference, tighten their bounds, or omit this option. A last-melt
answer can remain available. For a charge with multiple present ingredients,
the existing shared limit of 2,097,152 cell-level visits includes up to 83 extra
temperature probes per active cell pair.

These boundaries depend on the supplied phase inventory and energy functions.
They do not identify crystals, infer heat from composition, predict a heating
scan onset or establish behavior in a particular lot. To test this calculation,
measure the compositions and amounts of the coexisting phases at matched pressure
and temperature and check the assumed solid forms and liquid stability.
