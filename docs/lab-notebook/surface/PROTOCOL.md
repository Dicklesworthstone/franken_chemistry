# Before inspecting mixture labels

Purpose. Test whether general interfacial thermodynamics can predict equilibrium liquid-air
surface tension and enable a two-feed coating vehicle with large variation in propylene glycol (PG)
content along one mixing line. A new experimental design hypothesis only. No material novelty or
wetting or evaporation claims. No tuning after this protocol. Data are retrospective and public.
No independent custody, training separation guarantee or admission.

## Data and exclusion
Chang et al., 10.1016/j.fluid.2014.12.040 sets 7–12, and 10.1021/je8004479 sets 1 and 4.
Use every interior composition from the respective surface tension and density tables.
Pure entries and duplicates of pure states are inputs or excluded. 225 mixture points per property
in four groups of 76, 76, 55 and 18. IPA/PG and PG/water at 298.15–328.15 K, ternary
IPA/PG/water at 298.15 K, and ethanol/glycerol at 294 K. Do not use mixture densities as inputs.
Pure properties at matching temperatures are allowed. Source acquisition saw titles and experimental
metadata only. No mixture labels printed or consulted. Freeze model, data hashes, inputs, predictions,
candidate IDs and scoring script before revealing any mixture outcome. A failed digest stops scoring.

## Fixed predictions
Primary: ideal Butler surface layer using measured pure tensions and pure molar volumes.
Area per mole = NA^(1/3) V^(2/3), no fitted multiplier. Surface fractions follow from equal
Butler tensions for all components and normalization. No mixture coefficients.
Secondary: same bulk and surface activity law using FrankenChemistry original UNIFAC with the
previously archived DDBST group tables. No new fitting. Its parameters were empirically estimated
and could overlap these systems. Evaluate both regardless of performance. Never combine winners.
Baselines are mole-linear and additive-volume-fraction-linear tension and the fourth-power rule
using volume fractions. Side prediction is volume-additive density versus mole-linear density.

Per group and pooled report n, MAE, signed error, worst absolute error, fraction within 2 mN/m
and baseline MAEs. Surface success requires full coverage, MAE <= 2 mN/m and >= 25% lower MAE than
the better linear baseline in each group. Report fourth-power rule independently. Density success
requires <= 1% MAPE in each group. No dropping unavailable predictions. These are engineering
screens, not statistical confidence intervals. Data within papers and temperatures are correlated.

## Design test on the 55 ternary points
Enumerate all segments between two ternary grid points with at least two strictly intermediate
measured compositions, perpendicular distance <= 0.00045 in the three mole fractions. Require
endpoints differing by >= 0.30 in PG mass fraction. Include every on-segment grid point.
Select one segment per model by minimum maximum absolute distance from 30 mN/m, then minimum
range, largest PG mass span, most points, then deterministic endpoint IDs. Test all choices
including models predicting a miss. A design passes only if all observed points lie in 28–32 mN/m
and observed range <= 2 mN/m. Also report best physically observed segment in hindsight, clearly
marked exploratory. No interpolation of experimental labels. A path consists of equilibrium compositions
near a line, not evidence for dynamic mixing. Remeasure continuous paths, contact angles, viscosity
and drying behavior before treating this as an ink. Do not retune a failed test.
