# Two feeds for a coating experiment

> Forecast order is asserted for tension, bubbles, transfer, index.
> Git history cannot establish that these predictions preceded access to the outcomes.

[Interactive experiment](research.html) · [First frozen protocol](PROTOCOL.md) · [Replay instructions](REPLAY.md)

**Decision.** Keep one mixture as a lead for testing. Both model-selected paths failed the
original test. The new feed pair emerged after inspecting the results. The strongest pure-input
success was predicting the boiling temperatures of closely related diols. All results are
**Estimated**. No new molecule, laboratory synthesis, priority claim or validation grant.

## Material and route

The proposed test liquid lets a droplet experiment vary propylene glycol (PG) content while
holding surface tension and density nearly fixed. This would help isolate composition effects
before adding pigments or binders. Related work on [drop dynamics](https://www.jstage.jst.go.jp/article/kikaib1979/67/664/67_664_3093/_article/-char/en)
and [in-flight measurements](https://doi.org/10.1007/s00348-016-2284-8) motivates the intended use.
The ingredients and related blends are known. Novelty of the proposed path remains unestablished.

Vary the mass flow ratio of two stock liquids. The table gives grams per 100 g of the final
vehicle at 25 °C. IPA is isopropanol. Ranges show the spread of three estimates at each
composition. They do not measure experimental uncertainty.

| Feed B by mass | IPA | PG | Water | Tension, mN/m | Density, kg/m³ |
|---|---:|---:|---:|---:|---:|
| 0% | 20.70 | 50.00 | 29.30 | 30.34–30.71 | 977.41–978.50 |
| 25% | 19.85 | 57.77 | 22.38 | 29.73–30.22 | 980.55–981.62 |
| 50% | 19.00 | 65.55 | 15.45 | 29.41–29.91 | 983.16–984.19 |
| 75% | 18.15 | 73.33 | 8.52 | 29.63–29.87 | 984.90–985.34 |
| 100% | 17.30 | 81.10 | 1.60 | 29.55–29.55 | 982.55–982.63 |

This changes PG by **31.1 mass percentage points**. The path replaces water with PG while
slightly decreasing the IPA mass fraction. The IPA mole fraction actually rises. This is a
formulation process. The equilibrium model predicts no special advantage to mixing order.
Viscosity, evaporation, dynamic surface tension, substrate wetting and print quality still
need direct testing. No applicability to a finished solid film has been established.

**Where the idea came from.** Seven near-collinear [Chang et al. measurements](https://trc.nist.gov/ThermoML/10.1016/j.fluid.2014.12.040.html)
near 10 mol% IPA spanned 51.8–90.3 wt% PG but only 31.79–32.29 mN/m. The reported expanded
uncertainty was 0.20 mN/m at 95% coverage per point. Some values exceed 32. None of the 161
eligible measured paths met the original target.

**After reveal**, I screened 4,967 endpoint pairs at PG mole fractions of 0.25 and 0.74.
At 41 mass ratios, the score penalized both the maximum error from 30 mN/m and density
variation. Search used a triangular linear mesh and sequential shape-preserving cubic
interpolation on nominal IPA columns. I rounded feeds to 0.1 g per 100 g and added a third
estimate using interpolated residuals from the group model. All three depend on the same
measurements. [Design calculation](design.py) · [41 predictions](design.json)

The three approaches span 29.40–30.71 mN/m and 977.4–985.5 kg/m³. Uncorrected UNIFAC
Butler predicts 31.60–35.86 mN/m. Reallocating 0.2 g per 100 g between constituents in each
feed gave 49 perturbation pairs including nominal, spanning 29.33–30.79 mN/m across the
first two methods. Some reach 0.203 IPA mole fraction, slightly above the cubic model's
0.20 column. Nominal points stay inside the mesh. Leaving out 12 adjacent points one
at a time gave linear interpolation MAE 0.56 and worst error **1.42 mN/m**.
That could overturn apparent success. This check was done after selection.

**Decisive experiment.** Test the five compositions in randomized order with three independent
batches each. Include a separately prepared midpoint control. Check mass and temperature
before and after each observation. At 298.15 K measure equilibrium Wilhelmy-plate tension
and density, then time-dependent tension and viscosity. Keep the original requirements
of 28–32 mN/m throughout and ≤2 mN/m between extreme means. For the revised candidate also
require ≤10 kg/m³ density spread. Preserve replicate variation and leave borderline results
unresolved. A later test should measure evaporation and contact angles directly.

## How the outcomes were hidden

Five published studies, four sequential freezes, **1,565 scalar outcomes**. These are 225 surface
tensions, 279 densities, 197 boiling temperatures, 140 vapor mole fractions and 724 refractive
indices. Rows share specimens, compositions and temperature series. They are correlated. Chang
and Lin also share an author.

Scripts downloaded complete ThermoML files and extracted only permitted inputs before the
corresponding reveal. I inspected metadata and pure properties. No target mixture values or
summaries were displayed to the forecasting analyst ahead of their freeze. I reproduced each
forecast without the target files in its input folder and hashed code, protocol, raw files, inputs
and outputs. Forecast hashes were sent in chat before scoring. Files were accessible to the
same operator. Prior model training, parameter overlap or accidental prior familiarity cannot
be excluded. This was local retrospective masking. A prospective test needs another custodian.

| Protocol | Frozen prediction | Allowed inputs |
|---|---|---|
| [Surface](PROTOCOL.md) | [e5581e7f](original/freeze.sha256) | Pure properties, composition, optional empirical interactions |
| [Vapor](PHASE.md) | [02692592](original/phase.sha256) | Liquid composition, pressure and pure curves. Temperature and two gas fractions hidden |
| [Transfer](TRANSFER.md) | [901507ad](original/transfer.sha256) | Two fresh papers, pure properties and conditions |
| [Optics](OPTICS.md) | [4067c9e7](original/opt.sha256) | Separate study, mixture density allowed only in the conditional model |

## Predictive results

### Where pure-input physics worked

For [Rane et al., set 9](https://trc.nist.gov/ThermoML/10.1016/j.jct.2016.01.019.html),
I solved Σ xᵢ Pᵢ⁰(T) = P for mixtures of 1,2- and 1,3-propanediol. With external pure vapor
pressure curves, liquid compositions and seven pressures from 6.67 to 46.66 kPa, the ideal model
achieved **0.835 K MAE**, +0.235 K bias and 3.888 K worst miss. 90/93 were within 2 K.
The pure 1,2-propanediol baseline missed by 10.27 K on average. Group interactions made
almost no difference. No fitted mixture parameter was needed for the ideal forecast. The pure
curves are empirical. This is not an ab initio electronic calculation.

### Where interactions mattered

The secondary calculation solves Σ xᵢ γᵢ Pᵢ⁰(T) = P and normalizes the partial pressures. It
uses [FrankenChemistry group calculations](../../delivery/BD-554/liquidus.py) with [original UNIFAC parameters](https://www.ddbst.com/published-parameters-unifac.html).
Both models assume ideal vapor, one liquid and negligible pressure corrections.

| System | n | Temperature MAE, ideal / UNIFAC in K | Vapor IPA MAE, ideal / UNIFAC in percentage points | Combined UNIFAC test |
|---|---:|---:|---:|---|
| IPA / PG / water | 36 | 6.883 / 0.861 | 9.16 / 2.03 | Pass |
| IPA / 1,3-propanediol / water | 35 | 6.835 / 0.994 | 9.69 / 2.92 | Pass |
| IPA / 1,3-propanediol | 18 | 5.321 / 3.647 | 2.48 / 1.82 | Fail |
| IPA / water | 15 | 7.067 / 0.979 | 13.66 / 2.30 | Pass |

The first study also reported vapor water, with 9.14 / 2.02 points MAE. The remaining fraction
by subtraction is excluded from the outcome count. Requirements were ≤2 K and ≤4 points on
each reported fraction, with ≥25% improvement over the pure IPA and y=x controls. The worst
IPA / 1,3-propanediol temperature error with UNIFAC was 13.97 K.

Sources are [Chang et al., set 13](https://trc.nist.gov/ThermoML/10.1016/j.fluid.2014.12.040.html)
and [Lin and Tu, sets 7–12](https://trc.nist.gov/ThermoML/10.1016/j.fluid.2014.02.006.html).
Pure curves use [DIPPR 101](https://chemicals.readthedocs.io/chemicals.dippr.html#chemicals.dippr.EQ101)
with the [Perry compilation](https://github.com/CalebBell/chemicals/tree/master/chemicals/Vapor%20Pressure)
and [NIST Antoine parameters](https://webbook.nist.gov/cgi/cbook.cgi?ID=C504632&Mask=4).
[Phase results](vle.json) · [Transfer results](transfer_scores.json)

### Surface tension failure

I coupled the [Butler surface equilibrium equations](https://pmc.ncbi.nlm.nih.gov/articles/PMC10132450/)
to the existing [mixing energy](../../delivery/BD-554/mixing.py) and [simplex grid](../../delivery/BD-554/coexist.py). The
[new calculation](src/surface.py) sets Aᵢ = Nₐ^(1/3) Vᵢ^(2/3). Tension equals each pure value
plus RT/Aᵢ times the log ratio of surface and bulk activities. Surface fractions must sum
to one. The secondary model uses the same UNIFAC law in both phases. Neither version
models orientation or separate adsorption sites. A grid stability check cannot prove uniqueness.

| System | n | Ideal Butler | UNIFAC Butler | Mole-linear | Volume-linear | Fourth power |
|---|---:|---:|---:|---:|---:|---:|
| IPA / PG | 76 | 1.249 | 1.138 | 2.528 | 2.396 | 1.817 |
| IPA / PG / water | 55 | 5.057 | 3.107 | 15.659 | 7.004 | 5.016 |
| PG / water | 76 | 3.770 | 2.831 | 12.360 | 4.418 | 3.191 |
| Ethanol / glycerol | 18 | 4.091 | 3.736 | 10.515 | 12.043 | 9.427 |
| Row weighted | 225 | 3.259 | 2.399 | 9.698 | 4.977 | 3.672 |

Numbers are MAE in mN/m. Only IPA / PG passed both 2 mN/m and 25% improvement over the
better linear baseline for each model. The ideal model overpredicted all 225 rows. It put
102/225 within 2 mN/m versus 114/225 with UNIFAC. Its selected route predicted 29.24–31.08
and measured 23.00–25.44. The group route predicted 30.19–30.44 and measured 24.35–27.00.
Additive-volume density MAPE was 0.832% pooled, but only IPA / PG cleared 1% individually.
[Chang et al., sets 7–12](https://trc.nist.gov/ThermoML/10.1016/j.fluid.2014.12.040.html) ·
[Alkindi et al., sets 1 and 4](https://trc.nist.gov/ThermoML/10.1021/je8004479.html) · [Scores](scores.json)

### Optical diagnosis and a test on fresh data

For the two isomers I combined pure densities and optical indices via the
[Lorentz–Lorenz relation](https://link.springer.com/article/10.1007/s10953-023-01317-9).
Assuming additive volume and specific refraction, the model missed 54 Na D and 432 other
wavelength readings by 0.000803 and 0.000766 on average, worse than mole-linear.
Additive density missed by 0.175% on 54 mixtures. Substituting actual mixture density
**after reveal** reduced optical MAE to 0.000145 and 0.000183.

I then tested the density correction on a fresh [Moosavi and Rostami study](https://trc.nist.gov/ThermoML/10.1021/acs.jced.6b00526.html).
Pure inputs alone predict the first column of errors. The second uses a separate table of
mixture densities at matching temperature. All mixture indices stayed hidden until freeze.

| Aqueous diol | n | Pure-input MAE | With mixture density | Passed both |
|---|---:|---:|---:|---|
| 1,2-ethanediol | 56 | 0.003456 | 0.000147 | Yes |
| 1,3-propanediol | 56 | 0.002916 | 0.000636 | No |
| 1,4-butanediol | 63 | 0.003199 | 0.001112 | No |
| 1,5-pentanediol | 63 | 0.009653 | 0.005982 | No |

All improved by ≥25%. Only one met the 0.0005 MAE target. Conditional MAE was 0.000669
on 168 exact matches and 0.005404 on 70 interpolated rows. All 63 pentanediol rows were
interpolated. Changing to cubic interpolation shifted predicted index by at most 0.000213.
That leaves substantial error unexplained. [Optical scores](optical.json)


## Reproduction

The historical replay matched all eleven numerical files after correcting a staging error.
[Forecast files and instructions](REPLAY.md) distinguish the complete original digests from
the reduced tables in this archive. The design calculation needs the revealed observations.


[Lab notebook guide](../README.md) · [Original file hashes](../sources.tsv)
