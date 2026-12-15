# Thermal memory after the first six papers

> Forecast order is asserted for cold.
> Git history cannot establish that these predictions preceded access to the outcomes.

**14 December 2026 · Estimated · No validation grant**

[Try the offline trial planner](design.html) · [Pre-reveal decisions](plan.md) ·
[Replay and CLI](REPLAY.md) · [Original experiment](../RESULTS.md)

[Follow-up tests](CHALLENGE.md) compare a revised split, a recovery-aware assay and a pressure
alternative. Two further masked forecasts isolate the cost of missing pure measurements.

**Build the next test around two observations.** Look for crystals in both cold cells before
interpreting a clear warm reading. Otherwise a cell that never nucleated can masquerade as a
cell that mixed. Even with both readings, assay each cell separately to distinguish partial
exchange from an acceptable composition. A thin bilayer is worth testing before a large reservoir
connected by a narrow passage. No blend was synthesized, no divider was actuated
and no optical specimen was measured in this study.

## Missing pure properties

For each target, remove the entire molecule from the input library. Estimate its molar heat
and entropy of fusion separately as affine functions of chain length among other normal,
even-chain members of its chemical family. For an ideal liquid with pure crystals, the
ratio H/S gives the pure melting point. The equilibrium solver then predicts mixtures using
that estimate and a measured partner. This is a group-contribution approximation. It does
not calculate crystal free energies from electrons or predict crystal packing.

| Three new articles | Copy nearest homolog | Estimate H and S | Within frozen tolerance |
|---|---:|---:|---:|
| Pure melting point MAE | 12.57 K | **2.61 K** | 2/4 |
| Pure fusion heat mean absolute percentage error | 27.29% | **4.41%** | 4/4 |
| Interior liquidus MAE | 9.01 K | **1.79 K** | 24/31 |
| Eutectic temperature MAE | 6.65 K | **3.77 K** | 1/3 |
| Eutectic mole fraction MAE | 0.255 | **0.0496** | 1/2 |

The four pure records represent three distinct molecules. The molecular-property, liquidus
and composition averages met the pooled rules. **Eutectic temperatures failed** the 3 K requirement.
Only 19/26 octadecane mixture rows were within 3 K, short of the 75% criterion on that article
alone. All five ester rows were within 3 K. On the separately tracked octanol recovery,
8/13 interior temperatures were within 3 K, MAE 4.96 K. The eutectic missed by 15.75 K.
Avoid relying on extrapolation to decide a formulation.

Sources were the [octadecane mixtures](https://trc.nist.gov/ThermoML/10.1016/j.fluid.2014.04.020.html),
[butyl stearate and tetradecanol](https://trc.nist.gov/ThermoML/10.1016/j.tca.2017.07.006.html),
[a second lauric acid record](https://trc.nist.gov/ThermoML/10.1016/j.tca.2017.12.019.html)
and the [previously omitted octanol pair](https://trc.nist.gov/ThermoML/10.1016/j.tca.2014.05.022.html).
These tests use pure or unfilled binary records only, excluding encapsulated composite outcomes.

Beads comment 1108 records the [forecast](cold.json), plan and prediction script hashes before
inspection of the new outcomes. The [scores](cold-scores.json) cover 44 new scalar targets
and 14 previously omitted ones. The analyst could access source files and public pretraining
cannot be ruled out. These are masked retrospective comparisons with correlated rows. Only this
section had new masked outcomes. The calculations below use exposed data or illustrative rates.

## Pressure and heat

### Which pressure slope should travel?

Estimate a slope for each pure liquid from the two lowest pressures. The common shift for the
four alcohols is ΔT = mean(b) ΔP ≈ 0.2161 × 79.9 = 17.26 K at 80 MPa. This drops sensitivity
to which solid the ideal solver places last. For the esters the individual slopes work better.

| Shift MAE at 40, 60 and 80 MPa | Original individual | Pure pool | Other-pair median | Fitted weight |
|---|---:|---:|---:|---:|
| [Alcohols](https://trc.nist.gov/ThermoML/10.1021/acs.jced.5b00330.html), 117 rows | 1.423 K | **1.019 K** | 0.946 K | 1.291 K |
| [Ethyl esters](https://trc.nist.gov/ThermoML/10.1016/j.fluid.2014.09.007.html), 69 rows | **0.506 K** | 0.693 K | 0.812 K | 0.518 K |

Bold indicates the selected pure-input method for each family. On the alcohol panel pooling
reduces absolute temperature MAE from 2.46 to 2.15 K and raises the count within 3 K from
76 to 92 of 117. Worst shift error falls from 4.97 to 2.54 K. The other-pair median gets
a smaller average using additional mixture data, but its worst shift error rises to 3.97 K.
Its absolute count is 87/117. **The original pressure gate remains failed.** The pure pool
misses the 1 K shift requirement and cannot beat itself. The new family choice was made
after reveal and needs a new transfer panel.

The diagnostic weight uses only other pairs' low-pressure responses. For component-minus-pool
shift d and observed-minus-pool shift r, minimize the sum of pair-mean |r − w d|. Each
nonzero d contributes |d| times the distance from r/d. The lower weighted median of r/d
with weights |d| divided by the number of observations in its pair, clipped to [0,1],
minimizes that convex objective. Directions below numerical resolution are dropped.
This proves a training-loss property only. The poor transfer on alcohols is why this
challenger stays diagnostic. Comment 1109 records this test after the two-family comparison.

### How much heat is missing?

For a protocol-matched unfilled binary DSC scan, write the empirical correction as
Δq = Ω x(1−x)/M, where M is mean molar mass. Transfer the median Ω from other acids with
the same alcohol and the same residual-solid family. Withhold the target acid. Use the
additive calculation when there are no eligible analogues. This residual has the right
pure limits. It is not an identified excess enthalpy or a change to chemical potentials.

In [Tables 2 and 5](https://www.mdpi.com/1996-1944/6/10/4758), the capric acid analogue
gives Ω ≈ −15.27 kJ/mol. For the 46.4% lauric acid scan, x = 0.481 and M ≈ 207.6 g/mol.
The estimate moves from 186.54 to **168.17 J/g** versus 162.70 observed, reducing absolute
relative error from 14.65% to **3.36%**. Predicted last-solid temperature stays 27.89 °C.
Across three leave-one-acid-out cases MAE falls from 17.50 to 7.14 J/g. One pair had no
eligible analogue. The other two each used one. The branch rule was developed on exposed
data. The [later 2016 paper](https://www.mdpi.com/1996-1944/9/11/896) repeats the same
162.7 J/g value and is not counted as independent heat evidence. A different protocol,
solid form or branch calls for a new matched measurement. [All comparisons](comparisons.json)

## The readout and the route

### Check the cooling branch first

The two unfilled lauric acid scans above show heating minus cooling peak gaps of 4.65 and
4.50 K. Cooling ended at 18.65 and 19.9 °C respectively. A 20 °C excursion falls short of
both endpoints. A 1 K clearance against both suggests **17.65 °C or colder as a test point**
for that ratio. Check the actual 43.997% blend and both separate premixes independently.
A dynamic DSC endpoint is not an isothermal induction time. No kinetic parameter was
inferred from a peak gap.

### How much time is needed for contact?

In the well-mixed cell model, acid mass-fraction contrast decays as
exp[−k(1/mA + 1/mB)t]. A single progress variable moves both compositions toward the
pooled value, preserving both component totals. The inverse intersects both assays' allowed
progress intervals. If they disagree, measure component retention and time again. If full
mixing lies in the interval, the upper exchange rate is unbounded.

**A partial mix can pass the optical test.** Using the [Rust split command](split-report.json)
and the interpolated window below, cell A enters at 59.50% exchange progress. Cell B needs
89.90%. Inverting the contrast equation at 60 s gives a common rate boundary of 0.9553 g/s.
Both cells must move strictly inside. The proposed 1 g/s scenario has little margin.

| Assumed exchange | Acid mass fraction in A | Acid mass fraction in B | Both inside | Paired optical signal |
|---|---:|---:|---|---:|
| 0.40 g/s | 30.09% | 57.60% | No | 79.08–89.89% |
| 1.00 g/s | 40.70% | 47.22% | Yes | 79.08–89.89% |

These calculations use the same 120 s cold hold and 60 s warm read. The composition
window includes a temperature allowance. The optical model uses ideal phase fractions
and a visibility threshold. They answer different questions. In the 0.40 g/s case
the model still predicts residual solid in B at 32 °C. Too little remains to meet the
assumed visibility threshold. [Compare contact rates](design.html) or
[propagate paired assay errors](REPLAY.md#test-the-actual-split-recipe-against-an-exchange-window).

The [Stokes–Einstein relation](https://goldbook.iupac.org/terms/view/12260) with illustrative
315.15 K, 10 mPa s and 0.4 nm gives D ≈ 5.77 × 10⁻¹¹ m²/s. A stagnant 1 mm channel of
1 cm² area and assumed density 850 kg/m³ then has k = ρDA/L ≈ 4.91 × 10⁻⁶ g/s, only
0.00118% progress in 60 s for the original inventory. This dilute-sphere estimate is
especially uncertain for a concentrated melt. Measure mutual diffusion or exchange directly.

**Proposed alternative.** Distribute the same proportions in a thin planar bilayer. For
constant D, equal density, no flow and reflecting external faces, the nth cosine mode
of the step profile is bounded by 2|wA−wB| exp(−n²π²Dt/L²)/(nπ). Replace n² by n and
1/n by 1 and sum the geometric series. A sufficient time for every point to be within
δ of the mean is L² log(1+2|wA−wB|/(πδ))/(π²D). This is a bound on an idealized
[diffusion equation](https://math.mit.edu/classes/18.086/2006/am54.pdf), evaluated
numerically. It is not an empirical uncertainty interval.

At a 32 °C read, linear interpolation of the [published liquidus](https://trc.nist.gov/ThermoML/10.1016/j.fluid.2014.01.004.html)
plus reported expanded temperature uncertainty and a 1 K allowance gives a nominal acid
mass window of 0.293–0.476 and δ = 0.0359 around 0.440. At the illustrative D,
the sufficient times are **46 s at 100 µm** and **4,602 s at 1 mm**. A 60 s heat
event corresponds to a thickness limit near 114 µm. Tenfold slower diffusion brings
that limit down to 36 µm. This excludes interfacial resistance, incomplete melting and
unmeasured liquidus curvature. Failing the sufficient condition leaves the outcome open.
The bilayer and exchange models describe different geometries. Do not combine their rates.

### Two observations distinguish a false clear

Assume an [exponential first nucleation time](https://pmc.ncbi.nlm.nih.gov/articles/PMC2953805/)
during a constant cold hold. With no seed initially, the chance of no event in 120 s is
exp(−0.02 × 120) ≈ 9.1% per cell in the example. Fit the hazard from events divided by
exposure time including right-censored trials only at matched temperature and geometry.
No events give a one-sided upper rate under fixed censoring, with no rate supplied for prediction.

After first arrival at time u, the cold solid fraction is 1−exp[−(t−u)/τg]. Rewarming
relaxes only the excess above equilibrium with melting time τm. No new growth occurs
on rewarming. With normalized transmission T = Tsolid raised to the solid fraction, each
visibility threshold maps back to a latest nucleation time. Both observations use the same
arrival time. Subtract nested event probabilities within a cell, then bound the intersection
across cells by max(0,pA+pB−1) and min(pA,pB). No independence is required between cells.

| Conditional example | Both clear warm | Both visible cold then clear warm |
|---|---:|---:|
| Intact, 120 s cold and 60 s warm | 0–10.46% | **0–0.34%** |
| Intact, no nuclei | 100% | **0%** |
| Rapid exchange, 120 s cold and 60 s warm | 100% | 79.08–89.89% |
| Rapid exchange, 120 s cold and only 2 s warm | 0–10.85% | 0–0.73% |

These are conditional probability ranges under [illustrative assumptions](witness.json),
including optical error. They are not measured error rates or statistical confidence intervals.
Without the optical law the simulator refuses visibility estimates. The separate photo reader
uses bounded dark, blank and sample signals directly, including an unresolved outcome. It does
not infer a heat event from the pattern.

## What would decide this

The open lab task is **fc-bd-001-f4vl4**. Use blinded controls for seal integrity, no trigger,
premature mixing, partial contact, complete pooling and no nucleation. Measure both spatial
compositions through time, censored first-crystal times, growth and melting curves, and paired
transmissions under fixed exposure. Reject the readout if intact controls routinely pass the
paired rule or if mixed controls fail to clear. Fit on separate specimens before testing a
frozen decision threshold. A homogeneous liquidus alone cannot qualify that decision.
