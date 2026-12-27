# When does mixing help a foam take up heat?

`fchem meso touch --ideal-pair` compares one mixed core with the same two masses in separate capsules. It asks
how much heat has left the skin by a particular time. [The equilibrium calculation](MELT_WINDOW.md) alone can
give the wrong ordering for that question.

## Try an invented example

```bash
fchem meso touch --thickness-mm 1 --conductivity 0.04 --density 100 --heat-capacity 1.5 \
  --pcm-share 0.3 --ideal-pair 0.8 --first A 150 320 200 --second B 150 295 200 \
  --start 20.85 --skin 36.85 --resistance 0.03 --seconds 1 5 30 180 --source 'invented pair' --format json
```

The pure properties after each name are molar mass in g/mol, melting point in K and fusion heat in J/g.
Confirm any pure melting point below 200 K with a [`K` suffix](MELT_WINDOW.md#kelvin-or-celsius).
For example, 21.85 °C corresponds to 295 K. Write `295` in the second feed above.
The layer starts at 294 K. Its skin boundary stays at 310 K. Give both contact temperatures in °C.

Give the [feed masses and heats](MELT_WINDOW.md#grams-or-kilograms) in g/mol and J/g.
For example, enter 0.15 kg/mol as `150` and 200000 J/kg as `200`. Confirm any molar mass
below 1 g/mol with `g/mol` and any heat above 3000 J/g with `J/g` on that number.

The whole foam weighs 100 g/m². Of these, 30 g are active material (`--pcm-share`). The fraction of that
material supplied as A (`--ideal-pair`) is 0.8. The masses are 24 g A and 6 g B per square metre in **both**
arrangements. Use the sensible heat capacity of the entire foam. Count the shell in that mass and capacity.

The following reference values are estimates from an independent numerical calculation on these inputs.

| Contact time | Mixed core (J/m²) | Separate cores (J/m²) | Mixed minus separate (J/m²) |
|---:|---:|---:|---:|
| 1 s | 414.74 | 456.63 | −41.90 |
| 5 s | 1566.77 | 1828.59 | −261.82 |
| 30 s | 3868.15 | 3576.02 | +292.13 |
| 180 s | 4433.77 | 3600.00 | +833.77 |

B melts just 1 K above the start in the separate capsules. This keeps the front cool and the initial heat
flow high. In the pool, about 31.69% of the fusion heat is already spent at the start. The pool can still
absorb 67.798 J/g of core by 310 K, compared with 40 J/g for B alone. With 2400 J/m² of sensible heat,
the full limits are 4433.95 and 3600 J/m². Compare the equilibrium part directly.

```bash
fchem meso melt-window --first A 150 320 200 --second B 150 295 200 \
  --first-share 0.8 0.8 --kelvin 294 310 --source 'invented pair'
```

## Read the result

The paired result has schema `fchem.meso-touch-pair.v1`. The earlier single-layer and
[whole-foam scan](SCAN_TOUCH.md) results keep `fchem.meso-touch.v1`.

* `pair.fusion_capacity_kj_m2` counts every transition from fully solid to fully liquid. Each arrangement's
  `available_kj_m2` counts only the part between the starting and skin temperatures.
* `after` preserves the requested order. Each contact starts afresh. `heat_kj_m2` includes sensible and
  fusion heat. `fusion_uptake_kj_m2` is the energy spent melting since first contact. The difference is the
  sensible contribution in this run. The shares are weighted by fusion heat, which can differ per gram.
* `heat_flow_w_m2` and `surface_c` are means over the last tenth of the dwell. With a positive contact
  resistance, surface temperature equals skin temperature minus resistance times mean flux.
* `gain_kj_m2` subtracts **total** heat at the same time. `grid_comparison` leaves the order unresolved
  if the two estimated grid errors and display rounding can cover the gap. `most_kj_m2` compares the full
  limits if every cell reaches skin temperature. Errors on heat and flux estimate discretization effects only.

## Which assumptions matter?

One ideal liquid is in immediate equilibrium with pure crystalline solids at fixed pressure. In the separated
arrangement each pure component melts independently. Both calculations use identical layer properties, constant
heats of fusion, no enthalpy of mixing and an insulated back. A fixed pressure and constant thermal resistance
stand in for the way this foam touches the skin. No heat is lost sideways.

A fixed recipe is required. A pure melt at an active endpoint or unresolved coexistence at the eutectic
leaves the initial or final enthalpy unknown. The command refuses these cases. It also refuses a second
transition law or a whole-composite scan on top of the pair.

To check the assumptions, weigh the active components and compare heating scans and phase fractions after
the same conditioning. Measure heat flux for both constructions at matched pressure, thickness and dwell.
Shell geometry, segregation, nonideal mixing, finite melting rate and changes in conduction can reverse an
ordering. Cooling and recharge require separate experiments. These conditional estimates carry no admission,
comfort rating or service-life claim.

## From equilibrium to conduction

The calculation first uses `Window::compare` at one recipe. It checks the change of fusion heat in each
constructed heating path against that endpoint result before advancing a cell. The reference enthalpy is zero
at the cold state. Sensible heat adds the whole-foam heat capacity times the temperature rise.

Let $n_i$ be moles of component $i$ per gram of core, $B_i$ its molar heat of fusion divided by $R$, and
$s_i=\exp[-B_i(1/T-1/T_{m,i})]$ the saturated mole fraction below its pure melt. Find the eutectic by
bisecting $s_A+s_B=1$. The amount of heat absorbed there is a jump in enthalpy, so the inverse temperature
stays constant through the jump. Above the eutectic, if solid $i$ remains, all of $j$ is liquid. The liquid
fraction of $i$ is the lesser of one and $n_j s_i/[n_i(1-s_i)]$. The last solid disappears at the higher
of the two temperatures where $s_i=n_i/(n_i+n_j)$. Each separate pure melt has its own jump. A pure recipe
uses the same law for both calculations.

Only the single-solid branch needs interpolation. Its varying term is proportional to
$1/(\exp(z)-1)$ with $z=B_i(1/T-1/T_{m,i})>0$. The second derivative has the sign of
$B_i\coth(z/2)-2T$, positive because $\coth(z/2)>2/z$ and $z<B_i/T$. The chord gap is concave and
zero at the ends, so at most twice its midpoint value. Divide that bound by the sensible heat capacity
to estimate the inverse temperature error. Subdivide to a target of one microkelvin or a temperature span
that small. A nonmonotone or unresolved path or exhaustion of the knot limit stops the calculation. Ordinary
floating-point arithmetic and grid refinement leave these results Estimated.

The shared explicit finite-volume solver advances cell enthalpies. It interpolates stored fusion heat in
enthalpy coordinates, so a partly consumed plateau is preserved. Refinement uses heat at the dwell and at the
start of the final tenth, and allows for a melting front between the surface and the first cell.

## Independent check

An independent calculation integrated cell enthalpy by LSODA with relative tolerance 2×10⁻⁹ and absolute
tolerance 3×10⁻⁷. It also integrated the face flux as a separate state. For thickness $d$ the faces
were at $d(0.2u+0.8u^2)$ with $u=i/N$. The reference inverted a table of 65,537 equally spaced temperatures
on the curved branch with independent mole caps on both feeds. Pure and eutectic plateaux
use coincident temperature knots. The example above uses 256 cells.

Across ten synthetic recipes and layer conditions, two arrangements and 64 readings per grid, the largest
relative change in heat from 128 to 256 cells was 0.075%. Face heat agreed with mass-weighted cell energy
within 6×10⁻⁹ J/m² on the four grids. These are numerical checks. The [solver tests](../../annex/fchem-rung-meso/tests/pair_touch.rs)
exercise the analytic inverse, heat balance and the early and late rankings. The
[command tests](../../annex/fchem-cli/tests/touch_pair.rs) exercise the public contract, refusals and replay.
