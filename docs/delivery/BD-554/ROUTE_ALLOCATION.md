# Three supported controls determine terminal heat

Use the [private study directory](CLEARING.md#replay) and set CALC to the absolute path of this directory.
Keep inputs and output private. Run the synthetic tests from any directory.

```sh
python3 -IB -Werror "$CALC/test_route_allocation.py"
python3 -IB -Werror "$CALC/route_allocation.py" --ideal
python3 -IB -Werror "$CALC/route_allocation.py" < allocation.json
```

Heat is positive into the fill in J/g of active charge. All estimates are conditional, with no admission or
grant. The model applies only at equilibrium. There is no forecast of cooling power or uptake by 60 seconds.

## Why it works

At fixed T and P the saturated liquid in bed i has solute fraction x and molar enthalpy hL. For nC moles
of liquid carrier we have nC/(1−x) moles of liquid and ni−nC x/(1−x) moles of solid. Adding their enthalpies
gives `ni hS + nC (hL − x hS)/(1−x)`. At zero carrier the same dry polymorph must remain. The separately
held pure liquid contributes nC hC. Thus the initial enthalpy is affine in the two fractions a and b of
carrier sent to menthol and thymol. Subtracting it from one common final enthalpy preserves affinity.

For full arms, `q = a qM + b qT + (1−a−b) q0`. In the issued split these weights are 794/6473, 5679/6473
and zero. Any three eligible noncollinear controls give barycentric interpolation on their own triangle.
The program rebuilds the [branch support](ROUTE_SUPPORT.md), bounds the reserves at each control and
refuses equality, a dissolved bed, a mismatched phase or an extrapolation outside that triangle.
A failed full arm needs a replacement control with strictly positive excess solid. Even with a common
multiphase final state the heat identity may hold while the single-liquid design fails.

## What could reverse the ranking?

The exposed ideal calculation uses the pinned pure fusion inputs and the existing equilibrium solver.
Separate carrier gives about 85.61 J/g in each bath. The issued split gives 76.12, 74.27 and 68.86 J/g
at 8, 12 and 20 °C. The constant result follows from full final melting and constant fusion enthalpies.
The broad liquidus test failed its accuracy gate. These values are arithmetic controls only.
The reported residual masses use the separate experimental saturation brackets, never the ideal liquidus.

In a wet bed write hL as the mole-weighted pure liquid enthalpies plus an excess hE. Then
`q0−qi = (nC/mass) (x Δh_fus,i + hE)/(1−x)`. This contrast cancels the entire final mixture.
Holding the archived fusion enthalpies constant at the bath, the break-even excess is −x Δh_fus,i.
At 20 °C with ±0.01 mole fraction stress the thresholds span roughly −9.70 to −8.84 kJ/mol liquid
for menthol and −10.63 to −9.89 for thymol. Above the whole interval isolated carrier wins that pair.
Below the interval the corresponding wet arm wins. Measure the heat of dissolution to saturation at
the bath or the excess liquid enthalpy and fusion correction on compatible references. The equality
test alone identifies neither kinetics nor the actual solid forms.

## Interface

The stdin object contains `panel` and either `fraction_C` (two rational strings) or `carrier_readings`
(three objects in M, T, isolated order with nominal `g` and named signed `effects_g`). For the latter,
every effect must transfer mass without changing total carrier. All joint corners are checked. To make a
synthetic example from the private directory with this module on the Python path use

```python
import route_allocation as a
p = a.support.replay()
panel = a.panel_for(p, p["regions"][0], [7, 13, 21])
model = a.compile_plane(p, panel)
print(model.describe([a.issued(p)]))
```

For other controls supply the same fields explicitly with basis `conditional`. Bind each panel to its
support digest, bath, pressure and absolute saturation stress. Use measured fractions of carrier, heat
already corrected for work, the individual absolute `error_J_g`, phase IDs, dry and wet forms, matched
pooled state and zero loss. These declarations are assumptions. The checks cannot authenticate a physical
state. Pass the original common charge error panel as the third argument to `compile_plane` if applicable.
For signed transfers add `signed=(signature, pinned_key)`. Local replay uses no signing identity.

One common fractional heat gain within ±`gain_bound` scales all three central readings. Independent
additive errors enter with the barycentric weights. Bound remaining differential work and wall effects
in J/g plus differential interface area in cm² times a surface **enthalpy** bound in J/m² divided by
10,000 and the minimum active grams. Use bounds valid across the entire triangle. Slope signs refer
to M replacing isolated, T replacing isolated, then M replacing T in the underlying affine comparison.
They cannot guarantee monotonicity of unmodeled wall or film terms. No simultaneous probability is implied.
