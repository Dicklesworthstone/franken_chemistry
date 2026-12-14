# Third freeze, ternary stress test

Does a measured binary stock improve the forecast when a third component is added? Use all 66 strictly
interior states and three quantities in DOI 10.1016/j.tca.2005.04.030. No values from ternary blocks,
including binary edges, available to the predictor. Accept the paper's nominal 298.15 K condition,
stored as 298 K for mixtures and 298.1 or 298.15 K for pure properties at near atmospheric pressure.
For each alcohol take the nearest alcohol/ether binary by normalized nonwater mole fraction (require
difference <=0.0001), retaining the target mass balance. Compare with direct prediction from the three
pure liquids. No fitting. This tests adding water to binary feeds, a different system to the lactates.

Use first-run tolerances and errors. Primary comparison uses additive density, simple volume-averaged
index and volume-averaged speed (chosen after previous reveals). Report the same controls plus Wood,
Nomoto and LL. Count an improvement on a property only if the stock reduces MAE overall and for each
alcohol separately. A model can improve and still be unusable. Count joint states meeting all three
thresholds. No grant, interpolation of outcomes, or re-selection.
