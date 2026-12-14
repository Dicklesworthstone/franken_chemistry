# Second prediction, separate from the revealed surface experiment

Chang et al. 10.1016/j.fluid.2014.12.040 ThermoML set 13. Freeze all 36 predictions. Use only liquid
IPA and water mole fractions, the balance to PG, total pressure, pure vapor pressure curves (Perry
Table 2-8 as tabulated by chemicals, DIPPR 101) and the original UNIFAC groups used in the first test.
The reported temperature is a variable in the archive but remains hidden. Liquid water is stored
as a property but is a conditioning input. Predict temperature and both reported gas mole fractions
(IPA and water). Report gas PG by balance separately, sensitive to rounding. Do not fit or adjust.
Previously inspected tension and density measurements are excluded from computation.

Primary model Raoult (pure inputs, ideal gas, unit liquid activities coefficients).
Secondary modified Raoult using the fixed FrankenChemistry original UNIFAC. Solve by equality
of total pressure to summed partial pressures. Ignore vapor fugacity and pressure corrections.
Compare temperature with the pure IPA boiling point at experiment pressure and gas with liquid.
Report absolute, signed and worst errors for every target. Require n=36, temperature MAE <=2 K
and MAE <=0.04 mole fraction for each reported gas, all improving by >=25% over the control.
An endpoint passing by itself does not pass the combined criterion. Compare on the same 36 rows.
No tuning. Different endpoint, same group and material, possibly overlapping parameter development.
This tests equilibrium, not the kinetics of a drying droplet.
