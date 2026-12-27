# How much melting heat lies between two temperatures?

The staged command `fchem meso melt-window` answers one design question for J-A. Put two pure feeds into
one ideal liquid or isolate them in separate capsules. For the **same weighed recipe**, which takes up more
heat of fusion on warming between two equilibrium states? This is an unadmitted estimate (7rx4w, §38).
The question concerns the feeds alone. The shell and the foam have no mass in the calculation.

## Try it

```bash
fchem meso melt-window --first A 100 300 200 --second B 100 320 200 \
  --first-share 0.1 0.9 --kelvin 250 310 --source 'invented pair'
```

Give each component a distinct name, molar mass in g/mol, pure melting point in K and positive heat of
fusion in J/g of that component. Supply a source for these inputs. The command records that statement
without checking it. Use the mass fraction of the first component in the combined feeds, from low to high.
Repeat a value for one composition. The temperatures are in K, cold first. Integers, decimals and ratios
are accepted. Use `--format json` for the inputs and numerical bounds and `fchem replay FILE` on a saved answer.

These constants are invented. The following examples keep both pure properties fixed.

| Cold to hot (K) | First mass fraction | Comparison | Reason |
|---|---|---|---|
| 250 to 310 | 0.1 to 0.9 | pooled-higher | Both start solid. The gain peaks inside the range at about 157 J/g near 0.2153. |
| 295 to 310 | 0.1 to 0.9 | both-signs | Some recipes have already melted too much at 295 K to beat the separate feeds. |
| 295 to 310 | 0.5 | separate-higher | The pool is fully liquid at the start. Only separate A melts in the window, giving 100 J/g. |
| 290 to 295 | 0.1 to 0.9 | pooled-or-equal | Either recipe end favors mixing. In between, some mixtures stay liquid through the whole window. |
| 250 to 340 | 0.1 to 0.9 | equal | Both arrangements melt completely, giving 200 J/g. |

## Kelvin or Celsius?

Give both melting points and both endpoints in kelvin. For any value below 200 K, append
`K` directly to **each** number, as in `--kelvin 20K 35K`. If the heating actually runs
from 20 °C to 35 °C, write `--kelvin 293.15 308.15`. The command refuses ambiguous readings
and shows what those numbers mean if you meant °C. It never changes the temperature on its own.

For example, compare equal masses using the following illustrative properties.

```bash
fchem meso melt-window --first A 254.50 301.35 244 --second B 282.55 309.75 247 \
  --first-share 0.5 0.5 --kelvin 293.15 308.15 --source 'unit example'
```

The model gives 245.5 J/g for the mixture and 122 J/g for the separate feeds. The gain is
123.5 J/g. Typing the melting points as `28.2 36.6` would put both pure melts below the
starting temperature in kelvin. Typing the window as `20 35` would leave everything solid.
Either slip would erase the gain. When both constructions really take up zero melting
heat the comparison is `equal`. Check `pooled_j_g` and `separate_j_g` to distinguish that
case from two equal, positive heats.

## Grams or kilograms?

Read `--first A 100 300 200` as 100 g/mol, 300 K and 200 J/g. A table in kg/mol and J/kg
would list 0.1 and 200000 for those same properties. Multiply kg/mol by 1000 and divide
J/kg by 1000 before entering them. The command refuses either unit and suggests
a conversion.

The units matter even when only one number slips through. Give both feeds 100 g/mol and
200 J/g, with A melting at 300 K and B at 320 K. Heat equal masses from 295 to 310 K. The separate feeds take up
100 J/g more than the mixture. Giving A a heat of fusion of 200000 J/g instead reverses
that result. These are equilibrium estimates for invented inputs.

For a molar mass below 1 g/mol or heat above 3000 J/g, confirm the value with a suffix on
that number. For example, `0.1g/mol` really means a tenth of a gram per mole, and `200000J/g`
means two hundred thousand joules per gram. Those checks catch common scale mistakes.
They cannot detect every wrong unit. Each confirmed value is used as written. The input
record keeps the spelling and the result gives the numeric value in the stated unit.

## Assumptions and calculation

Fixed pressure, one ideal liquid and a separate pure crystal for each component. Constant positive
fusion heats, zero liquid–solid heat capacity difference. All phases equilibrate at each endpoint.
No solid solutions, additional crystal forms, confinement shifts or chemical reactions.

For component i let M be its molar mass, h its heat of fusion per gram and Tm its pure melting point.
Below Tm the saturation mole fraction is

```text
s_i(T) = exp[−(M_i h_i / R)(Tm_i − T)/(T Tm_i)]
R      = 8.31446261815324 J/(mol K)
```

Above Tm the component has no solid. At Tm the isolated feed could be anywhere along its melting plateau.
For a component present in any allowed recipe the command refuses this endpoint. An absent feed cannot
impose its melting point on a pure recipe.

When both pure solids are stable in isolation, a sum of saturations less than one leaves the pool solid.
A sum of one permits both solids and liquid together. The feed composition alone cannot fix the amount of
liquid. The calculation refuses if the outward sum intersects a band of 10⁻¹⁰ about one, or a sub-melting
saturation is numerically indistinguishable from one. Otherwise a sum greater than one admits liquid.
There is also liquid if any component present is above its pure melting point.

With liquid present, at most one crystal species remains. If i is saturated all of j is in solution.
For one gram of feed the two available masses are w and 1 − w. Converting the saturated mole ratio into
a mass ratio gives

```text
q_i             = M_i s_i / (M_j (1 − s_i))
L_i(T)          = min(m_i, q_i m_j)     below Tm_i
L_i(T)          = m_i                   above Tm_i
pooled          = Σ h_i [L_i(hot) − L_i(cold)]
separate        = Σ h_i m_i            over cold < Tm_i < hot
gain            = pooled − separate
```

For an all-solid state all L are zero. In a pure recipe with no other mass to dissolve into, these
rules recover the pure state. When i crosses its pure melting point the contribution to gain reduces
to −h_i L_i(cold), retaining exact zero when it started solid.

Each L is piecewise linear in w. The only possible changes of slope are at w = q₁/(1 + q₁) or
w = 1/(1 + q₂) for either temperature. Evaluating the two recipe ends and up to four such compositions
therefore suffices for all three extrema pairs. Subtracting the highest separate value from the lowest
pooled value would allow two different recipes and can reverse the conclusion.

## Reading the bounds

The `min` and `max` of each quantity are themselves intervals. For example the lower and upper ends of
`gain_j_g.min` are the smallest lower and smallest upper values among the paired witnesses. The same
rule with largest values bounds the maximum. The two ends of a single interval describe numerical
rounding. Variation between the minimum and maximum describes recipe tolerance. Neither accounts for
error of the pure properties or model discrepancy.

The solver uses the pinned outward interval operations and exponential series in `fchem-elements`. If a
computed change of slope overlaps a recipe end its location is projected onto the allowed range, so a
witness may coincide with another. The exact composition is inside the displayed interval. Liquid amounts
are grams per gram of **combined feeds**, including each individual component of the pool. At each
temperature `liquid` is their sum and `separate_liquid` is the corresponding total in separate capsules.

The comparisons `pooled-higher` and `separate-higher` require a strict sign throughout. `both-signs`
requires a feasible witness in each direction. `equal` requires zero throughout. The two `-or-equal`
answers require at least one strict gain and exclude a loss for the named arrangement. `unresolved`
leaves the sign open. Keep the JSON bounds for small differences.

## What would decide it

At coexistence (`FCHEM-RUNG-OUT-OF-DOMAIN`) move the endpoint away from the transition or measure the
phase fractions and integrated heat in both arrangements. To check the model, compare matched heating
scans (PROT-DSC-02) with the same masses, composition, pressure, conditioning and baseline. Check the
phases independently, especially near the predicted change of solid. Real transitions can shift or lag.
A cooling cycle and a reheat are needed to check recharge. A contact test is needed for heat taken from
skin. This estimate supplies neither a product verdict nor a measured card.

## Checks

- [Kernel tests](../../annex/fchem-rung-meso/tests/melt_window.rs) cover the internal optimum, changes
  of sign, pure limits, unequal molar masses, complement symmetry, coexistence, invalid inputs and
  exponential underflow.
- [CLI tests](../../annex/fchem-cli/tests/melt_window.rs) exercise both branches of the
  [schema](../../annex/fchem-cli/schemas/meso-melt-window.schema.json), option order, source changes,
  altered results and replay. The two public examples and negative controls also run under FW-51.
- [BD-554](../delivery/BD-554/melt_window.py) independently solves an active set in moles for each
  compartment. For comparison use positive masses, enter M h in J/mol, set the heat capacity difference
  to zero and take the change between endpoints for each arrangement. Its multi-component, nonzero
  heat capacity and allocation options lie outside this command.
