# A blend that remembers mixing

> Forecast order is asserted for primary, transfer.
> Git history cannot establish that these predictions preceded access to the outcomes.

**14 December 2026 · Estimated · No synthesis or validation grant**

[Try the offline experiment](explorer.html) · [First protocol](protocol.md) · [Transfer protocol](transfer.md) · [Replay](REPLAY.md)

**Decision.** Test the two-cell readout on a bench. The published phase diagram supports a
difference in *phase state* at 32 °C if the cells mix completely and equilibrate. Whether that difference
is actually visible or survives a thermal cycle remains open. The strongest failure in the six-paper
test was predicting pressure effects. Use the calculations to choose experiments. Do not use them
to certify a temperature indicator, cooling capacity, or synthesis route.

## The candidate

Store two off-eutectic blends in separate cells. An independent gate opens during an event when
both cells are liquid. After full mixing and cooling, rewarm the material to 32 °C. If crystals
remain in each untouched cell but disappear from the mixed sample, the allocation of the chemicals
can record a past change even when the current temperature is identical.

The model says nothing about what opens that gate. A broken divider could give the same result as a
heat event. A divider that simply exposes an interface might allow too little exchange. Heating and
cooling alone cannot recreate the original two compositions. This is a proposed one-use mixing witness.

| State | Lauric acid (g) | 1-tetradecanol (g) | Predicted last crystal (°C) | Published curve at design x (°C) | Predicted crystals at 32 °C (g) |
|---|---:|---:|---:|---:|---:|
| A | 3.796 | 45.651 | 36.00 | 36.27 | 34.38 |
| B | 40.201 | 10.352 | 40.00 | 39.70 | 27.08 |
| Combined A + B | 43.997 | 56.003 | 26.73 | 28.69 | 0.00 |

The last row is the same 100 g inventory. The experimental column uses linear interpolation between
neighboring [2014 liquidus measurements](https://trc.nist.gov/ThermoML/10.1016/j.fluid.2014.01.004.html).
None of the three exact formulations was measured. Acid mole-fraction bracket widths were 0.0998,
0.0974 and 0.0488 respectively. A uses a pure endpoint as one neighbor. The nearest interior points
differed from the target compositions by 0.0181, 0.0066 and 0.0052 in mole fraction and from the
predicted temperatures by 0.16, 0.45 and 1.73 K.

The lower of the two separate clearing temperatures exceeded the pooled value by an interpolated
**7.58 K**. Both sides passed the 32 °C screen with a 1 K guard band. The largest interpolated error,
**1.96 K**, barely passed the frozen 2 K cutoff. The source's expanded temperature uncertainty of
0.7 K alone exceeds that 0.04 K cushion. Interpolation adds uncertainty of its own.

**Why premix at all?** Separating the two pure ingredients would give an even stronger crystal
signal at 32 °C. However, the model still leaves the pure acid solid at 41 °C. Premixing lowers
both clearing points and allows a lower write temperature in principle. This trade-off is worth
testing alongside a pure-component control. An application that tolerates a hotter write may
prefer pure components. Both split cells already contain liquid at 32 °C. The first drop of liquid
is a poor choice of trigger.

The chemistry is known. [Earlier thermal storage work](https://www.mdpi.com/1996-1944/6/10/4758)
studied this pair. [Eutectic temperature indicators](https://patents.google.com/patent/US20220244108A1/en)
also predate this exercise. The research proposal is to set two different pre-event clearing points
and one post-event readout using the same two ingredients. No priority claim or new molecular species.

## What was predicted before reveal

The Rust formulation example checks molecular identities, exact gram commands, package bases
and the two different routes in [split.toml](split.toml) and [pooled.toml](pooled.toml). Its output
feeds the BD-554 [equilibrium calculation](../../delivery/BD-554/melt_window.py).
The [liquidus solver](../../delivery/BD-554/liquidus.py) and the research scripts are Python
reference calculations outside the production admission graph. No reaction, molecular dynamics
simulation, generative synthesis search or autonomous trigger is involved.

For component i, use measured pure melting temperature Tm and molar heat of fusion H. Ideal mixing
lowers its liquid chemical potential by a term involving ln(x). The temperature at which its last
crystal can coexist with that liquid is 1 / (1/Tm − R ln(x)/H). Take the higher of the two competing
temperatures. Their intersection predicts a minimum without fitting the mixture curve. Solving
the same equations backward gives the two cell ratios and the amount of each needed to reach
the predicted minimum on mixing. The solver assumes pure solids, one ideal liquid, constant
fusion heats, and equilibrium. It cannot derive the input constants from molecular structure.

Using only [2019 pure inputs](https://trc.nist.gov/ThermoML/10.1016/j.fluid.2019.05.020.html),
the primary forecast of the 2014 pair had **1.06 K mean absolute error** (MAE) versus 8.96 K for
linear blending and 13.11 K for the higher pure melting point. All 13 interior rows were within
3 K. One point occurs on both reported branches. Counting it once gives 12/12 with 0.98 K MAE.
Only 5/13 errors fell within the source's expanded measurement uncertainty.

An important distinction is that the **eutectic temperature** estimate of 26.73 °C was only 0.24 K
above the reported 26.49 °C. This does not establish the composition of the minimum. At the
**predicted composition** the published curve gives 28.69 °C. Its lowest sampled interior point
is near 0.398 acid mole fraction, well away from the model's 0.457. The latter is a poor basis
for claiming that this exact recipe maximizes heat storage near the minimum.

### Two separately frozen rounds

The survey uses pure inputs from each tested paper. Transfer uses pure inputs from other
publications. The primary challenge above overlaps the first survey with a different input source.
The atmospheric transfer columns exclude even the test papers' own pure temperatures.

| Mixture study | Interior rows within 3 K | MAE (K) | Better simple baseline MAE (K) | Worst miss (K) |
|---|---:|---:|---:|---:|
| [Acids and alcohols, 2014](https://trc.nist.gov/ThermoML/10.1016/j.fluid.2014.01.004.html) | 35/37 | 1.15 | 7.75 | 3.50 |
| [Saturated and unsaturated acids, 2016](https://trc.nist.gov/ThermoML/10.1016/j.tca.2016.02.008.html) | 54/54 | 0.75 | 13.91 | 2.69 |
| [Tripalmitin mixtures, 2019](https://trc.nist.gov/ThermoML/10.1016/j.fluid.2019.05.020.html) | 41/44 | 1.13 | 5.09 | 5.07 |
| [Transfer to even-chain alcohols, 2014](https://trc.nist.gov/ThermoML/10.1016/j.tca.2014.05.022.html) | 34/41 | 1.90 | 4.25 | 5.96 |
| [Transfer to acids near their eutectics, 2017](https://trc.nist.gov/ThermoML/10.1016/j.tca.2017.03.015.html) | 37/42 | 1.82 | 22.25 | 6.02 |
| [Transfer to atmospheric alcohol measurements, 2015](https://trc.nist.gov/ThermoML/10.1021/acs.jced.5b00330.html) | 51/66 | 1.88 | 3.14 | 7.02 |

- **Survey** had 130/135 within 3 K, 0.98 K MAE. Removing exact repeats gives 129/133, 0.95 K.
  The extra molecular-size entropy correction made tripalmitin predictions worse, from 1.13 to 2.56 K.
- **Transfer** had 122/149 within 3 K, 1.87 K MAE. Every paper met the atmospheric rule, but four
  pair-level subsets failed it. For 1-tetradecanol with 1-hexadecanol in the pressure study,
  linear blending won 1.78 to 2.55 K. Missing octanol inputs forced abstention on 13 additional
  liquidus rows and one eutectic. Across both rounds 93 pure endpoints were excluded.
- **Measurement precision** was much harder. Only 47/135 survey and 55/149 transfer errors fit
  within the respective ThermoML compiler's 95% expanded temperature uncertainties. This diagnostic
  does not propagate uncertainty in composition, inputs or the model itself.
- **Eutectics** scored separately. All nine in each round were within 3 K. Survey MAE was 1.22 K
  versus 4.49 K for the lower pure point, transfer 0.75 K versus a weighted 2.28 K.
- **Mechanism** remains uncertain. The alcohol study reports additional solid transitions and
  the tripalmitin study reports systems with more complicated phase behavior. One last-solid
  temperature can agree while the predicted phase diagram is wrong.

[First scores](scores.json) · [Transfer scores](transfer-scores.json) · [Uncertainty and repeats](audit.json)

### Pressure falsification

Use two low-pressure melting measurements per pure alcohol to extrapolate each melting
slope, then predict binary mixtures without fitting any binary observation. Test pressures
of 40, 60 and 80 MPa and compare each shift to the same composition at 0.1 MPa.
The [study](https://trc.nist.gov/ThermoML/10.1021/acs.jced.5b00330.html) distinguishes measurements
by microscopy and calorimetry. The shift comparison uses the matching pressure series.

| Model | Absolute temperature MAE (K) | Pressure shift MAE (K) |
|---|---:|---:|
| No pressure effect | 14.18 | 13.79 |
| Individual slopes plus phase equilibrium | 2.46 | 1.42 |
| One common slope for all mixtures | **2.15** | **1.02** |

**Failure.** Only 76/117 absolute predictions were within 3 K, short of the required 75%.
The shift error exceeded 1 K and lost to the common slope. All 12 withheld pure points were
within 3 K, yet the mixture prediction failed. The 39 rows at the 20 MPa calibration boundary
were scored separately. After reveal, supplying the actual pure melting temperatures at high
pressure reduced shift MAE to 1.002 K. This diagnostic leaves the original failure intact.

### Other checks after seeing the answers

- At 32 °C the estimated latent-only uptake from 20 °C is 72.25 J/g for the sealed cells and
  187.42 J/g after pooling. These ideal equilibrium differences do not predict heat flow or speed.
  For the [published 46.4% acid blend](https://www.mdpi.com/1996-1944/6/10/4758), the model gives
  27.89 °C versus a DSC melting end of 27.91 °C. Predicted fusion heat is 186.54 J/g versus
  162.70 J/g measured, **14.7% too high**. A scan endpoint is only a proxy for equilibrium.
  This check uses a different ratio and occurred after inspecting the paper.
- As each cell moves halfway to the pooled composition at fixed cell mass, predicted residual
  crystals fall from 61.46 to 6.71 g per 100 g. On a one-percent grid the model loses the last
  crystals at 67% progress, versus 76% using interpolated experimental curves. The agreement
  at complete mixing hides a substantial difference in how much exchange is needed.
  [Route estimates](routes.json) · [Pressure and enthalpy checks](posthoc.json)

## The deciding experiment

An independent lab should code and randomize separately prepared replicates of each premix,
the directly prepared pool, an intact two-cell control, and the same cells opened and mixed
while fully liquid. Include a pure-component split and a partially exchanged control. Keep
the temperature history identical except for intentional events, verify actual composition
in both regions, and score the codes before unblinding. Separate activation testing from phase testing.

1. Measure last-crystal disappearance on heating, fusion heat, and freezing hysteresis with
   calorimetry and polarized microscopy. Check 32 °C after full cooling and a common hold.
   Apply the original 33/31 °C bounds and 4 K gap to actual preparations. Report batch spread.
2. Reject the readout if either intact cell loses its crystals at 32 °C or mixed material retains
   them. Compare opened and directly pooled samples to detect incomplete mixing or segregation.
   A state difference without readable contrast fails the proposed indicator.
3. Only then test a physical gate with randomized below-threshold and above-threshold exposures,
   recording false trips, missed trips, dwell-time sensitivity and retention. Premature contact
   is an alternative explanation that the equilibrium calculation cannot exclude.

Both rounds are retrospective and now exposed. Scripts filtered outcomes before analyst inspection.
Beads comments 1105 and 1106 record the forecast hashes before the respective reveals. There was
no independent custodian. The articles are public, authors overlap, and some systems recur.
The row counts describe prediction errors on those records, not independent replications.
