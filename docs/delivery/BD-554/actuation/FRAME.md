# Why the frame changes the inferred stiffness

**Estimated · BD-554 · fc-bd-001-w55pw · Q208–214 · 24 December 2026**

An idealized flat frame brings one apparent stiffness into the reported range.
**The same fit puts the outer ring into enough compression to make the flat shape
unstable in the model.** We need to see what the untreated part of the film does
before using its active radius to size a pad.

[Forecasts for the ring](ANNULUS_FORECAST.md) · [Transverse tests](BUCKLE_FORECAST.md) ·
[Flat results](frame_test.json) · [Stability results](buckling.json) · [Replay](REPLAY.md)

## The comparison that prompted the test

[Adeli et al., Tables 2–3 and Figs. 4–5](https://pmc.ncbi.nlm.nih.gov/articles/PMC10141291/pdf/#page=6)
give a tensile slope at 10% strain of 19 ± 5 kPa for exo-E62′. A 66 µm film
gave 12.1% lateral strain at 1,000 V. The circular electrode and opening have
diameters of 8 and 25 mm. The authors describe no prestretch. The cyclic example
for this film was at 0.25 Hz. The 10 kHz dielectric value and the mechanical rate
are different experimental conditions. The separate [campaign sizing exercise](CAMPAIGN.md#stack-sizing)
exposed these numbers before the forecasts.

At a radius ratio of 1.121, uniform incompressibility would give 66/1.121² = 52.52 µm.
That implies 19.04 V/µm. Table 3 gives 20.9 V/µm and the [thesis, Table 2.3](https://infoscience.epfl.ch/bitstreams/58423cfc-e90f-49b1-ba4d-7bbfdc5c72b9/download#page=95)
repeats the discrepancy. Only one of the five table comparisons differs by more than 5%
on this calculation. Keep the disagreement open. The following models use the printed
voltage and *initial* thickness. These are comparison inputs, with no operating limits inferred.

## Q208–210 · Three different slopes

For a free neo-Hookean disk with shear modulus G the inferred **initial** Young's
modulus is 3G = 46.65 kPa. For the same law the **nominal tensile tangent at
10% extension** is G(1 + 2/1.1³) = 38.92 kPa. Including the flat passive annulus
gives G = 9.29 kPa and a tangent of **23.25 kPa**. A linearized ring gives 23.82 kPa.
I overestimated the importance of its nonlinearity.

In the [radial solver](annulus.py), R and r are original and current radii in
units of the original electrode radius. For h = dr/dR and k = r/R, the principal
stretches are h, k and 1/(hk). Divide nominal stresses by G. Then

    pᵣ = h − 1/(h³ k²)           pθ = k − 1/(k³ h²)
    d(R pᵣ)/dR = pθ              r(1) = a,   r(25/8) = 25/8
    ε(V/d₀)² / G = (a − a⁻⁵ − pᵣ(1)) / a³

Here a is the assumed active radius ratio. At 1.121 the disk term is 0.5561 and
the ring adds 0.3746. The required voltage at fixed G rises by 29.37%. Separate
energy minimization on 64, 256 and 1,024 radial elements gives absolute inner
traction errors of 4.77 × 10⁻⁵, 2.98 × 10⁻⁶ and 1.86 × 10⁻⁷ in units of G.
The pressure response rises locally with radius. On the refined sweeps none of
the five diameter ratios, including free expansion, gave a voltage or charge
turn through stretch 1.25. The analytical free voltage turn is at 4^(1/6) ≈ 1.260.

| Film key in [the comparison](frame_test.py) | Reported slope ± spread, kPa | Free tangent, kPa | Flat frame, kPa | Compression / bending¹ |
|---|---:|---:|---:|---:|
| mix41 | 55 ± 8 | 58.76 | 35.85 | 136.3 |
| exo62 | 30 ± 3 | 77.17 | 48.51 | 93.3 |
| exo62p | 19 ± 5 | 38.92 | **23.25** | **166.3** |
| exo50 | 27 ± 11 | 100.04 | 62.89 | 108.1 |
| exo50p | 11 ± 1 | 80.71 | 52.05 | 21.2 |
| modified50p² | 127 ± 18 | 312.69 | 199.69 | 325.6 |

¹ Magnitude ratio for the single clamped shape below. ² Sensitivity using the text
on exo-ME50′ and the same assumed diameter ratio. The source for all six comparisons
is [Adeli et al.](https://doi.org/10.1021/acsami.2c23026).

The ring improves absolute log error in five cases. Only **one of six** lands in its
quoted range. I predicted the modified ratio would be below one. It is 1.57. For the
first five, fit a common stress multiplier by geometric mean on four cases at a time.
On the left-out case the larger of predicted/observed voltage and its reciprocal
has median 1.228 and maximum 1.896. This is a transfer check on exposed examples.

## Q211 · A different way to fit the point

For the free test, adding G b max(I₂ − I₁, 0)² to the strain energy leaves the
whole uniaxial tensile curve unchanged. I₁ and I₂ are the first two invariants
of the right Cauchy–Green tensor. With G chosen from the central 10% slope,
b = 42.271 fits the voltage point. At 141 layers and eight reference volumes
the modeled static receiver travel moves from 1.344 to 1.165 mm. The positive
voltage slope checks only the selected motion. [An independent shear test](COMPRESSION.md)
finds a direction in which the fitted energy decreases and constructs a better control.
The original Q211 score stays in the record.

## Q212–214 · A displacement the radius calculation misses

In the fitted 66 µm example, radial stress is compressive across the entire ring.
Keep the active disk and both edges fixed. Bend only the passive part by a height
proportional to t²(1 − t)², with t running from zero to one across its current width.
The [plate calculation](buckling.py) adds the following contributions to the second
variation, integrated over the current ring area for an axisymmetric height w.

    bending      (G d₀³/3) [(w″)² + w″ w′/r + (w′/r)²]
    membrane     (G d₀ pᵣ/k) (w′)²

Here derivatives use the dimensional current radius. The clamped shape and its slope
vanish at both edges. Direct changes of the three-dimensional membrane energy agree
with the geometric term. Every row has a negative total. Substituting the local
thickness in the bending term changes 166.35 to 152.07 for the main example.
The largest relative change was 8.58%, below the predicted 10%.

With successively richer clamped radial polynomials the estimated onset of this
instability moves from **0.06881%** expansion for one shape to **0.06055%** for
16, agreeing with 24 at the displayed precision. At 12.1% the 48-mode tests would
require at least 0.161 N/m of extra radial tension, or separately 6.75 × 10⁶ N/m³
of linear support, to remove the sampled negative directions while keeping that
membrane solution. These are two alternative terms in a quadratic form. They do
not model how a support would change the initial stresses.

In a **different hypothetical fixture**, 6.27% initial equibiaxial stretch brings the
inner radial stress to zero at the target. Refitting then gives 33.54 kPa, outside
14–24 kPa. This calculation supplies no evidence of hidden prestretch or actual
buckling in the reported sample. The assumed bending law, electrodes, passive film,
residual stresses and allowed motions all matter.

**Next observation.** Record the full height and in-plane displacement of the active
region and the passive rim, initial thickness and installed strain, frame reactions
and simultaneous charge, under the same mounting. Compare with a mechanically
loaded film at that temperature and rate. A single radius cannot separate these
effects. The independent target-stress test is [here](COMPRESSION.md).

Q208–214 met **31/35** forecast conditions (4, 4, 4, 5, 4, 5, 5).
All model outputs are Estimated. No measurement was acquired or admitted.
