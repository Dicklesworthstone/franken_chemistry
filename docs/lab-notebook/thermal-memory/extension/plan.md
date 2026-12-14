# Thermal memory follow-up, 14 December 2026

Goal: reduce prediction error or return a more informative refusal on the four failures.
Constraints: keep both old locks intact, use the BD-554 reference path, no measured-corpus writes.
Failure cost asymmetry: a false clear or false trip is worse than an unclassified history.
Observables we can measure now: phase boundaries, calorimetry summaries, pure transitions, numerical invariants.
Latency/resource budget: seconds on one CPU for this replay, at most 16 GiB, 8 cores and 3600 seconds.

## Selection before implementation

Initial two-lock verification plus pressure scoring and the exposed heat comparison took 0.13 s
and 30 MB peak RSS. The first two targets are already exposed. This is development work.
The scores below express engineering judgment. EV is impact times confidence divided by effort.
Fit is 35% symptom, 25% architecture, 20% proof readiness and 20% operability on a five-point scale.

| Gap | Plan | EV | Fit | Invariant and fallback |
|---|---|---|---|---|
| 1.423 K pressure shift MAE vs 1.019 pooled | Common slope, then leave-pair-out 20 MPa reporters | 5×5/2 | 5.0 | Preserve ambient T. With no reporters use only pure slopes. Check another family. |
| 186.54 vs 162.70 J/g | Transfer excess calorimetric residual on the same remaining-solid branch | 5×3/2 | 4.4 | Zero correction at pure endpoints. If no analogue, return raw estimate with a warning. Do not change the equilibrium law. |
| Missing pure inputs | Chain-additive enthalpy and entropy with molecule exclusion | 4×4/2 | 4.6 | Compare to nearest homolog. Limit to normal even chains with one functional group and one grid step of extrapolation. |
| No history or visibility | Exact two-cell exchange, first-event survival, finite growth and bounded transmission | 5×4/3 | 4.4 | Conserve component mass, keep fractions in [0,1]. No readout from mass alone. Require optical calibration and account for no-nucleus risk. |

## Fresh measurements for the structure test

Use prior pure inputs from the 2019 tripalmitin article, then 2014 acid/alcohol paper for longer
alcohols. Remove **all** records for the target structure before estimating both H and S = H/Tm by
affine least squares in carbon count. Tm = H/S. Use the nearest remaining homolog with shorter-chain
tie break as baseline. Evaluate both on identical targets. No fitted binary interaction term.

- 10.1016/j.fluid.2014.04.020. Forecast decanoic and dodecanoic acid with measured octadecane
  as partner. Predict interior liquidus, eutectic temperature and mole fraction.
- 10.1016/j.tca.2017.07.006. Forecast 1-tetradecanol with measured butyl octadecanoate.
  Convert mass fractions to mole fractions. Predict interior liquidus and eutectic temperature.
- 10.1016/j.tca.2017.12.019. Forecast pure lauric acid. This replicate is not a fourth molecule.
- 10.1016/j.tca.2014.05.022. Recover the 13 octanol/decanol rows and one eutectic omitted from
  the previous scoring. Octanol is outside the training span. This is previously accessible data,
  scored separately. Use the earlier decanol inputs.

Report MAEs on pure Tm, pure H (relative), interior temperatures and invariant points. For the
three new papers require improvement over nearest homolog, temperature MAE ≤3 K, fusion heat
mean absolute relative error ≤10%, and ≥75% of mixture rows within 3 K. Assess composition
separately with 0.05 mole fraction tolerance. No selection on these outcomes. Masked retrospective
prediction with access to local source files and public pretraining risk. Freeze before reveal.

## Development controls

Compare original pressure slopes, pure pooling and median of measured 20 MPa shifts from one
composition nearest 50:50 in each **other** binary. Break composition ties toward smaller x of
the first component. Test matching 40, 60 and 80 MPa rows. Include the previously studied ethyl
esters as a transfer check. Report all models even if they lose.

For the three unfilled DSC mixtures in the 2013 paper compare by leaving out each mixture,
using its two pure constants from the 2019 paper. An empirical excess per mole proportional to
x(1-x) transfers only between blends on the same side of the predicted eutectic with the same
residual solid family, protocol and common alcohol. Check opposite-branch refusal and quantify
the complete error including fallbacks. These are tiny exposed comparisons. Require a new
experiment for physical accuracy, kinetic rates, or optical discrimination.
