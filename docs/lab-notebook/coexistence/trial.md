# Calorimetry forecast protocol

Use every mixture enthalpy in the four selected studies (738 observations). Report per paper M AE, signed bias, fraction with correct sign, and row-pooled mean absolute error vs zero excess heat. Report separate ternary-only performance. Score original UNIFAC and modified UNIFAC (Dortmund) separately without fitting or post-selection. A useful screening result per study requires MAE <=250 J/mol and >=25% reduction vs zero. The 10 MPa study is pressure-blind extrapolation. No extrapolation of these metrics to freezing.

Use all 270 decanol/heptane isobaric heat capacities. Compare the 210 interior deviations from the straight line between extreme compositions at each matched temperature to the equivalent deviations of predicted excess Cp. Affine pure terms cancel. Score against zero curvature with a >=25% MAE reduction screen. Do not score absolute Cp.

Retrospective analyst masking only. Published parameter training overlap and prior familiarity are possible. Rows within a study are correlated. Titles, chemical identities and input conditions accessible, no mixture labels displayed to forecaster. No validation grant. Keep raw files, extracted parameters and numeric tables off git.
