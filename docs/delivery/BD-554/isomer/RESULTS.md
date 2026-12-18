# Can pure properties predict a mixture that has never been measured by the model?

**One useful lead and one failed design.** Three straight-chain fatty-acid pairs gave encouraging
predictions of the temperature at which the last crystal disappears. Branched dicarboxylic acids
gave an important failure. Test the four-acid fill against its reverse ratio and equal parts.
No recipe met every target under all five sets of inputs. Keep the diacid candidate on hold.

All model values are **Estimated**. No experiment was performed in a laboratory, no material was
synthesized, no validation grant was issued and no chemical novelty or priority was established.
These experiments use the existing FrankenChemistry BD-554 Python reference calculations at
`0dd742e`. They do not exercise a native Rust discovery pipeline.

## What is actually new here?

A proposed three-threshold indicator would have three sealed compartments. Two contain the
starting blends and the third contains a mixture of the same two blends. The calculation predicts
three different temperatures at which the final solid disappears on warming. All three have the
same average carbon count (12.72), elemental ratios and nominal mean molar mass. The molecular
distributions differ. This makes a useful controlled experiment on the effect of mixing.
It cannot by itself establish that a switch will be visible, sharp, repeatable or persistent.

| Fill | Nominal composition | Neighbor model | Alternative chain model | Nearby published evidence |
|---|---|---:|---:|---|
| A | Octanoic and myristic acids, 64:236 by mole | 49.77 °C | 51.50 °C | 49.73 °C by interpolation |
| B | Lauric and stearic acids, 88:12 by mole | 41.44 °C | 42.24 °C | 39.61 °C by interpolation |
| Proposed pool | 35% A and 65% B by mass | **32.03 °C** | **32.33 °C** | Unmeasured |
| Equal pool | 50% A and 50% B by mass | 36.79 °C | 38.38 °C | Unmeasured |

A uses 14.621% octanoic acid by mass and B uses 83.776% lauric acid by mass. The proposed
pool has about 5.117%, 29.883%, 54.455% and 10.545% by mass of octanoic, myristic, lauric and
stearic acids respectively. These are estimates for nominal pure ingredients. The two binary
interpolations use [Costa et al., Tables 1 and 2](https://path.web.ua.pt/file/j.tca.2009.06.018.pdf).
Neither stock was measured at precisely this composition in those tables. In particular, the
interpolation for B crosses a change of slope near a minimum and may overestimate the temperature.

**This design is post-reveal.** After scoring the paper, we chose the two systems and searched
61 matched binary compositions and 99 pool ratios. The objective minimized the largest deviation
from 30, 40 and 50 °C across both chain models. Worst deviation was 2.33 °C, versus 6.28 °C
for the best equal pool. The eight corners of independent ±0.005 errors in the two stock
mole fractions and pooling fraction gave 31.52–32.68 °C across the models for the proposed pool.
That range omits material and model errors and is not a confidence interval.

The model explains a way to obtain the low threshold. Each component dissolves up to its
own saturation limit. Spreading the inventory across more species can let the last crystal
dissolve earlier. Even within the separate-crystal assumption, a lauric acid activity coefficient
above 1.165 in the primary model would prevent a completely liquid pool at 35 °C. Neither model
estimates that coefficient here. Mixed crystals, segregation and heating history are other
ways the prediction could fail.

The binary systems are published. A [prior composition patent](https://patents.google.com/patent/US20060233986A1/en)
also illustrates how broad the phase-change field is. A limited literature search did not establish
priority for this arrangement. The candidate is a new hypothesis in this investigation.

## Reversing the ratio gives a sharper test

Substituting measured pure properties after selecting the recipe changes the prediction for
equal parts. Most strikingly, one estimate puts both the pool and the equal control below 35 °C.
Here are the estimated temperatures for the same two stocks in °C. Each column heading is the
mass percentage of A. No pooled measurement entered these calculations.

| Pure properties | 35% | 50% | 65% | 65% minus 35%, K |
|---|---:|---:|---:|---:|
| Neighbor model | 32.03 | 36.79 | 41.58 | 9.55 |
| Affine model | 32.33 | 38.38 | 43.22 | 10.90 |
| Direct 2017 values where available | 34.03 | 34.95 | 40.05 | 6.02 |
| Costa melting points, estimated heats | 32.34 | 37.87 | 42.69 | 10.35 |
| Costa melting points, available 2017 heats | 34.28 | 36.59 | 41.74 | 7.47 |

The [2017 study](https://doi.org/10.1016/j.fluid.2017.04.007) supplies C12, C14 and C18.
Missing C8 properties use the neighbor estimate. The last two rows use all four melting
temperatures from the [2009 paper](https://path.web.ua.pt/file/j.tca.2009.06.018.pdf).
These are deliberately exposed inputs for sensitivity analysis only. The five estimates
share one thermodynamic model. Their range cannot quantify uncertainty.

Across all five sets, 10 of 6,039 recipes meet the three temperature targets within 3 K,
21 achieve both the 3 K equal-pool separation and the two successive 5 K gaps, and 22
straddle 35 °C as intended. **Zero meet all three conditions together.** The reverse ratio
was added after seeing sensitivity to the pure values. It preserves average elemental
composition and is predicted to clear at least 6.02 K later in each paired calculation
(rounded). This comparison tests the effect of composition with a larger expected signal.
The 50:50 control still tests which predictions break down. Neither outcome is known.

## The decisive next measurement

Bead `fc-bd-001-shtx1` tracks this prospective test. The following criteria are proposed before
any new experiments. An independent lab would need to freeze specimen identities and tolerances,
the blinded codebook, onset and final melting criteria, calibration, thermal histories, sample
counts and exclusions before running it.

1. Compare 35%, 50% and 65% A by mass and both stocks using independent preparations.
   Compare direct preparation of the four-acid formulation with pooling the two stocks.
2. Test the original prediction that at 35 °C only the proposed pool loses its last crystal.
   Score the 65% and 50% controls separately. A solid reverse pool cannot rescue a failed
   equal-pool prediction. Use hot-stage polarized microscopy and calorimetry. Report disagreement
   between the methods. The first endotherm alone cannot answer this question.
3. Require at least 3 K separation from the equal-parts pool and at least 5 K between successive
   selected thresholds after accounting for measurement uncertainty. Stop if the ordering
   changes with preparation, if a second liquid appears or if a method cannot distinguish the states.
4. Only then check repeated heating and cooling, phase identities, optical contrast and aging.
   These measurements decide whether a temperature indicator is feasible. An equilibrium melt
   calculation alone does not establish a temperature memory.

## How the forecasts were protected

The [NIST ThermoML index](https://www.nist.gov/mml/acmd/trc/thermoml/thermoml-archive) supplied titles,
DOIs and dataset counts. The new target DOIs were absent from the starting tracked files. The
two main target articles, abstracts and ThermoML files were first requested here **after**
their respective forecasts. The solver had no access to target rows as inputs. Pure measurements
were projected separately. For two auxiliary papers the projection process had access to the
entire file, including masked outcomes. They receive separate scores.

The first freeze covered all 31 possible binary pairs across the three panels, each on 99
compositions. The second covered four possible chain pairs, each on 101 compositions. The
continuous predictive functions and the evaluation rules were also frozen, so the reported
fractions could be evaluated exactly. The first lock committed the prediction code, protocol
and outputs, followed by the second lock for the independent chain challenge. Here a lock is a
local hash with a pre-reveal message to the user. Scoring and source reconciliation were
implemented after reveal. Times below are UTC on 2026-12-18 from the session clock.

| Trial | Manifest recorded | First target fetch started | Manifest SHA-256 |
|---|---|---|---|
| [Diacids](PROTOCOL.md) | 22:57:33 | 22:57:58 | `907361c6096769b1a032515f9071f05df7341436c0da86fc49920e3c60392a47` |
| [Fatty acids](CHAIN.md) | 23:01:11 | 23:01:31 | `0ec485b9f589a84ef5c46e53979e8cee91f830a9394ee4a66648211c7991e5bf` |

This is retrospective testing with an observable acquisition order in this session. There was
no independent custody, random selection or external timestamp. Titles, model training, shared
authors and previously studied chemistry limit independence. Earlier related experiments include
[the diacid study](../../../lab-notebook/thermal-memory/extension/ACTIVITY.md) and
[crystal transfer](../../../lab-notebook/thermal-memory/extension/TRANSFER.md). All outcomes in
this report must be considered exposed in future trials. Rows along one curve are correlated.

## Trial 1 failed

Use pure melting temperatures and fusion enthalpies, a homogeneous ideal liquid and competing
pure crystals. There are no fitted binary parameters. At liquid mole fraction x, a component's
saturation temperature satisfies 1/T = 1/Tm − R ln(x)/ΔH. The maximum gives the temperature at
which the last crystal disappears. The two branches meet at a predicted eutectic. The competing
controls use linear interpolation, a common 30 kJ/mol heat, or size-dependent lattice entropy.

| Paper and role | Interior scored / total | Within 3 K | Crystal assignment | MAE, K | Mean pair MAE, K | Worst, K | Eutectics within 3 K |
|---|---:|---:|---:|---:|---:|---:|---:|
| [2012 primary](https://doi.org/10.1021/je200800f) | 66/96 | 30/66 | 66/66 | 4.074 | 4.103 | 14.193 | 1/6 including two uncovered |
| [2013 auxiliary](https://doi.org/10.1021/je400686f) | 96/96 | 55/96 | 95/96 | 3.504 | 3.443 | 14.627 | 0/6 |
| [Benzoic auxiliary](https://doi.org/10.1021/je200681k) | 50/50 | 35/50 | 50/50 | 2.067 | 2.072 | 4.924 | 3/3 |

Pure endpoints excluded in order were 12, 12 and 6. The three control MAEs in the order linear,
common heat and lattice entropy were 12.419, 3.524 and 4.048 K for the primary, 10.699, 3.679
and 3.494 K for the 2013 paper and 17.426, 7.523 and 2.033 K for the benzoic paper.
The mean signed primary error was +4.001 K. All three papers failed at least one criterion.
A correct last-crystal assignment says little about temperature calibration.

The primary title names 3-methylheptanedioic acid. The [archived compound record](https://trc.nist.gov/ThermoML/10.1021/je200800f.json)
instead identifies 3-methylpentanedioic acid, which agrees with the shorter chain indicated
in the abstract. The prediction file therefore lacks DG and GP, 15 interior readings each.
They remain uncovered. A separate **post-reveal** diagnostic using the G card already available
from the benzoic paper gives 42/96 within 3 K and MAE 4.276 K. It cannot rescue the trial.

| Pair codes from [protocol](PROTOCOL.md) | Scored interior | MAE in K | Predicted minus archived eutectic in K |
|---|---:|---:|---:|
| Primary AP / DP / LP / PS | 17 / 16 / 17 / 16 | 3.94 / 7.08 / 2.40 / 2.98 | +5.86 / +8.00 / +2.95 / +4.72 |
| Auxiliary DL / DO / HL | 17 / 15 / 14 | 6.90 / 3.58 / 1.72 | +6.80 / +7.58 / +6.29 |
| Auxiliary HO / LS / OS | 19 / 14 / 17 | 2.57 / 2.54 / 3.34 | −5.83 / +3.75 / −5.23 |
| Auxiliary BG / BP / BS | 17 / 17 / 16 | 2.03 / 1.87 / 2.31 | +1.57 / +1.52 / −2.30 |

**Stop the original 55 °C design.** The first search ranked 33,414 designs and selected the
[dual solid feed LH–SG](PROTOCOL.md). The [2013 archive](https://trc.nist.gov/ThermoML/10.1021/je400686f.json)
places LH's eutectic only 0.80 K above the proposed bath, with reported expanded uncertainty
of 2 K. The prediction missed by 6.29 K. The [paper abstract](https://doi.org/10.1021/je400686f)
gives a value 0.99 K above the archived number, also missing the 3 K tolerance. The SG binary lacks
an independent confirmation here. Neither premise warrants treating the feeds as reliable solids.

## Trial 2 passed the specified temperature screen

The [three pairs studied by Costa and colleagues](https://doi.org/10.1016/j.tca.2009.06.018)
differ by six carbons. For each pair both target homologues were removed from the reference
library before predicting either component. Melting estimates use an existing empirical
chain-length rule and fusion heats use a linear chain fit. The remaining three or four pure
references come from [a different paper](https://doi.org/10.1016/j.fluid.2017.04.007).
Ideal mixing then generates the liquidus with no fit to the three binary curves.

| Reading of the same 33 interiors | Within 3 K | MAE | Mean pair MAE | Bias | Worst | Linear MAE | Affine chain MAE | Joback MAE |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| Archive as written | 28/33 | 2.480 | 2.704 | +2.363 | 40.966 | 4.786 | 3.595 | 85.330 |
| Original tables independently extracted | 29/33 | 1.315 | 1.281 | +1.199 | 6.484 | 3.822 | 2.418 | 83.501 |

All errors are in K. The original paper's six pure endpoints have MAE 1.091 K and were
scored separately. The data support a conditional liquidus prediction on this small panel.
The large unanchored fragment errors show why empirical information from neighboring compounds
matters. The report cannot claim emergence from fundamental physics alone.

| Shorter + longer chain | Other carbons used | Paper within 3 K | Paper MAE, K | Worst, K |
|---|---|---:|---:|---:|
| C8 + C14 | 10, 12, 16, 18 | 9/9 | 0.904 | 2.669 |
| C10 + C16 | 12, 14, 18 | 8/12 | 2.014 | 6.484 |
| C12 + C18 | 10, 14, 16 | 12/12 | 0.925 | 2.176 |

**The 41 K discrepancy is traceable.** In one C8/C14 series, the
[archive](https://trc.nist.gov/ThermoML/10.1016/j.tca.2009.06.018.json) assigns two
compositions to the longer component. [Table 2](https://path.web.ua.pt/file/j.tca.2009.06.018.pdf#page=6)
labels them as fractions of the shorter one. The two readings of the data give x8 = 0.1001
versus 0.8999 at the disputed interior point and opposite pure endpoints. We scored both sources
without altering predictions. Across all three systems the archive's crystal labels match
8/33 interior predictions, but five of six endpoint labels contradict the component present.
Do not infer the correct solid assignment by flipping labels. The paper reports multiple kinds
of phase transitions. A successful upper temperature curve cannot establish their mechanisms.
The four misses in the original tables all occur in C10/C16 at shorter fractions 0.75–0.90.

## Campaign record

For local retrieval use the Eidetic Engine graph around
`mem_01MA5PE2B2E52VBB4C6F1SE0SJ` in this workspace. The decision to seek independent
measurements is due for review on 2027-02-16 or earlier if new evidence arrives. Task
`fc-bd-001-5fh8g` records the failed screen, `fc-bd-001-dny3i` the separate temperature test
and `fc-bd-001-4akxr` the matched-stock proposal. [Reproduction instructions](REPLAY.md).
