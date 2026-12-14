# Thermal memory experiment, 14 December 2026

**Hypothesis.** A partitioned lauric acid / 1-tetradecanol formulation can encode a one-time event
in the allocation of two species across cells. A separate release mechanism must open the barrier
and allow complete mixing when both cells are liquid. After cooling, reheat both histories to 32 °C.
Look for residual crystals in each untouched cell and a fully liquid pooled sample. The thermal model
assumes equilibrium and cannot predict the event trigger, mixing time, reversibility, phase separation
on cooling, optics, or long-term retention. An identical pooled control tests the role of the route.

## Freeze before opening mixture temperatures

Analyst-masked retrospective exercise, no independent custodian. Use the first three previously
unused studies in this intake with direct binary liquidus temperatures and pure fusion data.
10.1016/j.fluid.2010.10.010 lacks the direct target. URLs, compound names, pure measurements, record
counts and schema were available. Two example solid phase identifiers were visible in metadata.
No mixture temperature, plot, abstract, or fitted parameter used. The scripts must not condition on
which crystal the experiment found. Source files are local, so this is procedural blinding. Public
literature can also occur in pretraining. This cannot establish prospective blindness.

1. Primary test. Match pure species by InChIKey from 10.1016/j.fluid.2019.05.020 to forecast the
   lauric acid / 1-tetradecanol mixture in 10.1016/j.fluid.2014.01.004. Use only the 2019 pure
   melting temperatures and molar fusion heats for design and this forecast. Predict the entire
   interior liquidus and eutectic temperature. Separate publications do not guarantee independent labs.
2. Stress test. Use each publication's own pure entries to predict every interior SLE temperature
   in those two publications and 10.1016/j.tca.2016.02.008. Use the liquid-involving pure transition,
   ignoring solid-solid events. A triple temperature involving air serves as a melting proxy.
   Phase labels can differ across pure heat and temperature tables. Ignore pressure dependence.
   Count 135 interior rows and nine separate eutectic temperatures. Exclude 12 pure endpoints.
   The primary rows recur with different pure inputs. Never add them to the survey denominator.
3. Predictions. One ideal liquid, two immiscible pure crystals, constant fusion enthalpy H, no heat
   capacity correction or binary parameters. Solve max_i[ln x_i + H_i/R (1/T - 1/Tm_i)] = 0
   with BD-554. Cross-check by direct inversion. For the eutectic solve sum of saturation fractions
   equal to one. Compare against linear mole-weighted Tm and the higher Tm for the liquidus, the
   lower Tm for the eutectic. Secondary size model uses Flory-Huggins mixing entropy at zero interaction
   and equal mass density, ln a_i = ln(x_i r_i) + 1 - r_i with r_i = M_i / sum(x_j M_j).
   This tests whether size alone helps for tripalmitin. It cannot rescue a failed ideal-model test.
4. Design. Invert the alcohol and acid branches for 36 and 40 °C respectively. Set the mole split
   to pool at the ideal eutectic, then round a 100 g example to milligrams and recompute. Use the
   reference equilibrium solver to estimate residual masses at 32 °C. The readout is last-solid
   disappearance, never melting onset. Even the split material may partially melt below 36 °C.
5. Save the code, source, mask, recipe and forecast hashes in lock.json and record its digest in
   Beads before opening any observed mixture temperature. Replay must verify hashes and predictions.
   All outputs are Estimated with no admission, grants, fitted correction or measured-corpus write.

## Fixed decisions

- For the primary curve and for each paper separately require ideal mean absolute error (MAE) ≤3 K,
  at least 75% of rows within 3 K inclusive, and MAE ≤75% of the better simple baseline MAE.
  Also report signed bias (forecast minus observed), worst error and pair breakdown. Rows within a
  curve are correlated. Do not count them as independent replications. For eutectics separately
  require MAE ≤3 K and improvement over the lower pure Tm. The 3 K tolerance is an engineering
  screen, independent of reported measurement uncertainty.
- For the primary application, average observed T at duplicate x and use the nearest bracketing
  points, allowing pure endpoints only for interpolation. Refuse extrapolation or brackets wider
  than 0.20 acid mole fraction. Report bracket widths, nearest interior point distances and errors.
  Require both separate last-solid temperatures ≥33 °C, mixed ≤31 °C, and at least 4 K between the
  mixed value and the lower separate value. Separately require all three absolute forecast errors
  ≤2 K for numerical accuracy. Treat these as interpolation checks only. Curvature near a minimum
  can make a chord overestimate the minimum. Report the measured eutectic independently.
- Regardless of outcome, do not change the formulation, tolerances, model, selected study or score
  after exposure. No grant for the blend, phase fractions, heat, or device from temperature agreement.
