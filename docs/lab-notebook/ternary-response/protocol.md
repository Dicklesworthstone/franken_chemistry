# Transfer an interior correction across a composition triangle

13 December 2026. Five new ThermoML articles, selected by component and pure/binary coverage, no access
to target values in the predictor. The analyst controls the files. Source, protocol, input and code hashes
are local evidence of sequencing. Previously exposed papers motivated this choice of equations and controls.

For each paper take three distinct compositions closest in Euclidean mole-fraction distance to permutations
of (0.6, 0.2, 0.2) at the temperature closest to 298.15 K, lower temperature on ties. Exclude those
three rows from every method. Keep all other strictly interior states, even at different temperatures.
Retain equal-composition cross-temperature cases. Rebuild inputs with all non-anchor ternary values removed.
No replacement studies. A study with conflicting pure indices (j.jct.2010.08.019) was excluded at intake.

The three ordinary systems have all controls at one temperature. Two more challenging studies are separate.

- je201010s reports mass fractions. Convert using molar masses, linearly interpolate one binary index
  onto its density grid in mass coordinates and transfer the alcohol/ionic liquid binary molar departures
  from 323.15 K onto the 298.15 K pure controls. No other pair is transferred.
- j.jct.2016.07.041 provides density over five temperatures. Estimate the missing pure water density
  with the atmospheric Kell correlation. Transfer the same reduced ternary residual across temperatures,
  using each target temperature's own pure and binary properties. All pressures are nominally atmospheric.

The primary correction fits the residual in molar volume and molar refraction relative to the published
Köhler pair implementation. Divide by the product of three mole fractions and interpolate affinely in the
composition triangle. Restore the product at prediction. This leaves all pure and binary limits unchanged.
Controls are the original pair rule, a size-weighted pair rule, and the identical affine correction to
raw density and index using the same three measurements. No compound-specific constants.

Score 447 targets, 447 densities and 225 sodium D indices, by paper, ordinary versus stress group, and
pooled. Report mean absolute error (MAE), bias, worst error, and joint hits at the earlier tolerances of
5 kg/m³ and 0.001 respectively. Density-only rows are separate from two-property hits. Require both pooled
and equal-paper MAE to decrease versus pairs before calling an endpoint improved. Same requirement versus
the raw control to credit the molar transformation. Report any paper harmed. No universal accuracy claim.
