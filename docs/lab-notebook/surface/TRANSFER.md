# Prereveal generalization check

After the Chang comparisons, freeze all remaining tests together. These are different papers spotted by
metadata search, not a random sample of chemistry. Sources are 10.1016/j.jct.2016.01.019 (isomers)
and 10.1016/j.fluid.2014.02.006 (transfer). Only input fields, pure measurements and structural metadata
were viewed. One separate azeotrope table exists. Do not predict existence or use that table.
No property values of any mixtures from these two papers were consulted. No fits or tuning.

Set 9 of isomers. Predict boiling temperatures from 93 liquid compositions and pressures using the
same ideal and UNIFAC models. Use the previous 1,2-propanediol pure vapor pressure curve and NIST
WebBook 1,3-propanediol curve. Control is pure 1,2-propanediol at each pressure. No matching within-paper
pure boiling data used. Temperature MAE <= 2 K and 25% improvement over control. Report every case.

Transfer sets 7/8, 9/10, 11/12. Predict binary IPA/1,3-propanediol, ternary IPA/water/1,3-propanediol,
binary IPA/water at 101.3 kPa. All 18, 35, 15 non-pure pairs. Same success rules as before for
temperature and reported vapor IPA, the sole gas label. Pure IPA boiling temperature and y=x as
controls. Original group decomposition for 1,3-propanediol is three CH2 and two OH. No parameter
changes. Test each system separately. A miss remains a miss.

Optical test set 10 Na D and set 12 other wavelengths (54 and 432 rows). At matched temperature,
use only pure densities and pure refractive indices. Assume additive volume and additive molar
refractivity with Lorentz-Lorenz. Equal molar mass. Compare against mole-linear and volume-linear n.
No mixture density use. Absolute engineering goal MAE <=0.0005 per set, superiority goal >=25% lower
MAE than mole-linear. Report both separately, bounds on worst miss and bias. Density set 11 (54 rows)
volume additivity vs mole-linear. MAPE <= 1%, superiority >=25% MAE improvement separately.
Exclude all pure endpoints from scoring. No independence claim across rows, wavelengths or papers.
Freeze scripts and outputs before opening the measurements. Conditional estimates only.
