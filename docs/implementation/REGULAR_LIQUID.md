# Could the energy of mixing change which recipes melt?

```bash
fchem screen liquidus annex/fchem-cli/examples/inputs/regular-liquid.json --origin synthetic --source 'invented regular liquid' --fractions
```

These are **synthetic calculations**. The two molecular identities label invented curves.
For each ingredient, the pure liquid exceeds the pure crystal in Gibbs energy by
12000 − 40 T J/mol. Both melt at 300 K. The first can supply at most 30 of 100 equal
mole portions, and the target is 278 K.

Change only `inputs.liquid_interaction_J_mol` in the [input](../../annex/fchem-cli/examples/inputs/regular-liquid.json).
All four choices give a 30/70 recipe. The decision depends on the interaction.

| W range (J/mol) | Last melt (K, rounded) | Liquid at 278 K by mole | Can a recipe meet the target? |
|---|---:|---:|---|
| `[-2000, -2000]` | 275.104 | 100% | Supported |
| `[0, 0]` or omit the field | 279.293 | About 94.75% | Excluded |
| `[2000, 2000]` | 283.483 | About 73.44% | Excluded |
| `[-2000, 2000]` | 275.104–283.483 | About 73.44–100% | Unresolved |

The decision in the last column concerns the whole set of admissible recipes. The amount
in solution concerns the offered recipe only. In the positive case, 30 portions of the first ingredient
dissolve with about 43.437 of the second. The remaining 26.563 are pure crystals of the
second. The liquid composition differs from the original feed.

## What to supply

Use the [liquidus request](LIQUIDUS.md) with exactly two distinct substances and the same
pressure and temperature limits. The optional pair of numbers gives inclusive lower and upper
bounds on a **single constant** W over the entire range. Use plain decimal J/mol to at most
six places. Positive W makes mixing less favorable. Include its reference, uncertainty and
any fit in the source. An ideal calculation omits the field. An explicit zero range uses
the same arithmetic and records the declared range.

The coefficient multiplies x(1−x) in the excess Gibbs energy per mole of molecules. At
equal mole fractions the molar excess is W/4. An observed enthalpy or Gibbs energy at one
composition does not establish the constant-W model. This command uses the coefficient as
supplied. It does not estimate W from molecular identity or learn it from the chosen target.

## Check the calculation

Differentiating the total excess energy W n₁n₂/(n₁+n₂) with respect to either amount
gives W(1−xᵢ)² for that ingredient. Its liquid chemical potential relative to the pure
liquid is therefore

    RT ln xᵢ + W(1−xᵢ)².

For the invented curves the crossing of a present ingredient at fraction x is

    T(x) = [12000 + W(1−x)²] / [40 − R ln x].

The larger crossing controls the last melt. At the upper limit of 30 portions the second
ingredient still has x = 0.70 in the fully liquid feed. Reducing the first ingredient
further would only increase that second crossing. Below the last melt solve the chemical
potential equality at the target for its saturated liquid fraction s. When the first
ingredient dissolves completely, the total dissolved amount is 30/(1−s). The full
[phase balance](PHASE_FRACTIONS.md) also handles dry feeds and equality.

The implementation compares shifts on the same T₀/T scale as the pure-phase differences.
T₀ is the lowest supplied temperature. The ideal term becomes RT₀ ln x. The excess must
be rescaled at **each trial temperature**, including the final test of which forms can be
last. Two directed multiplications by (1−x) preserve bounds for either sign and avoid
squaring a large denominator. Finite-cell differences are converted to a mole of
molecules before adding the shift.

## When a single crossing is justified

* The liquid curvature RT/[x(1−x)] − 2W is strictly positive if the upper W is below
  2RT₀. This makes the partial chemical potential strictly increasing in its own mole
  fraction and justifies a single solubility cap. At or above the threshold the screen
  refuses. Check for liquid separation or establish a narrower single-phase domain.
* A temperature-independent W contributes the same partial excess to enthalpy. Each
  pure liquid-minus-crystal enthalpy must stay above max(0, −Wₗₒ) per mole of molecules.
  The derivative of the partial Gibbs difference divided by T is then negative.
  Inconclusive intervals call for tighter enthalpy and interaction bounds or a check for
  reentrant melting. This conservative condition may refuse a usable restricted recipe.
* At x = 1 the excess and ideal terms vanish. An absent ingredient adds no constraint.
  Mixed crystals, new compounds, separate liquids, kinetic arrest and incomplete exchange
  are outside this model. Use independent measurements of phase identities, compositions
  and temperatures before drawing a conclusion about a material.

The answer is **Estimated**. The [earlier comparison](../delivery/BD-554/CLEARING.md)
and its misses stand. The examples test the mathematics of a specified liquid and provide
no new physical evidence.
