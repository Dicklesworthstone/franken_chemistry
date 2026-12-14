# Two-stage cooling study and independent liquidus challenge

All results are Estimated, unadmitted. The experimental datasets test temperatures, not available heat in the new recipe.
The candidate design and the earlier vapor data are exploratory. No specimen, synthesis, new molecule, mechanism proof, safety qualification or novelty claim.

## Experimental challenge

[2017 hexadecane](https://trc.nist.gov/ThermoML/10.1021/acs.jced.6b00355.html),
[2019 fatty alcohols](https://trc.nist.gov/ThermoML/10.1021/acs.jced.8b01006.html) and
[2016 ternary](https://trc.nist.gov/ThermoML/10.1016/j.fluid.2016.01.011.html).
Use interior liquid-phase mole fractions from the SLE temperature tables. Exclude 18 pure boundary rows.
Eutectic and peritectic point properties are different targets. Keep every interior row, including complex solid regimes.
Use pure temperature and fusion heat from each paper, plus [Finke et al. for hexadecane](https://webbook.nist.gov/cgi/cbook.cgi?ID=C544763&Mask=4).
Assume constant fusion heat and neglect pressure. Group identities come from the named homologous series and formulas.
That mapping is only appropriate for these identified molecules. The reusable code takes explicit group counts.
[Original UNIFAC data](https://www.ddbst.com/published-parameters-unifac.html) are empirical. Reference calculation
[hexane–butanone example](https://thermo.readthedocs.io/thermo.unifac.html) matched both activity coefficients within 1e-9.

Before scoring, local program access to target documents projected pure anchors and independent variables. Whole source files were present
in quarantine and parsed. Only metadata and permitted inputs were displayed, and the numerical predictor received the stripped file.
The file of 161 forecasts and the scoring thresholds were hashed before inspecting mixture temperature values. The scores and forecasts
replayed with no retuning. These are analyst-masked retrospective results, with neither independent custody nor guaranteed absence from
pretraining or older parameter fits. There are only 14 distinct ingredient sets. Repeated compositions cannot support independent confidence claims.

The screens required MAE ≤3 K, ≥75% within 3 K, and ≥30% mean absolute error reduction against interpolation.
UNIFAC superiority also required ≥15% reduction against ideal. The hexadecane set passed for UNIFAC alone.
Its acid subset (47 rows) improved from 5.455 to 1.280 K, while the triglycerides (51) went from 0.905 to 1.176 K.
The alcohol set passed the basic screen with both models. Ideal was better. Neither passed on the ternary.
The split by acid versus triglyceride is a post-score diagnostic. The ternary experiments involve solid phase behavior
beyond these pure-crystal models. Neither model proves those phases exist at a given temperature.

## Candidate and falsifier

Use the isolated cold cell with 31.671 g capric and 18.474 g lauric acid, warm cell with 41.794 g capric and
8.061 g palmitic acid, as a virtual 100 g control. See [variant](variant.toml) and [pooled](control.toml).
All 15 binary predictions from the earlier study entered the screen. At the predicted near-eutectic compositions require
both nominal ideal and original UNIFAC last melts to fit the interior 2 K of each target 4 K window.
Only one pair qualified per zone. Allocate mass for equal nominal heat and round to mg. The capric–palmitic pair was
previously exposed. Treat it strictly as design work. It is absent from the masked score.

The original warm-cell peak was too close to a window edge. The earlier ideal inner-window heat of zero becomes 85.32 J/g
in the variant. The pooled control gives zero warm-window heat. The modeled 81.61 J/g minimum under ±1 g reading errors
does not include model error. The warm last-solid prediction is 27.38 °C ideal versus 27.56 °C with UNIFAC.
Different [capric–palmitic compositions](https://www.sciencedirect.com/science/article/pii/S0167577X0700715X)
have [lower reported transitions](https://www.mdpi.com/1996-1944/14/16/4707).
A direct calorimetry comparison is decisive. Use the three-batch falsifier in the report before pursuing foam performance.
Do not infer useful heat by subtracting two liquidus temperatures. No cycling, insulation, segregation kinetics or shell mass is included.

## Vapor cross-check

The same activity model replaced the liquid term only in the previous vapor trial,
using the existing pure PR liquid fugacity at mixture T and P and the old vapor model. See transfer.py.
No fresh holdout here. At 100–101.325 kPa all 511 solved and composition MAE changed from 2.199 to 1.112 percentage points.
Temperature MAE changed from 1.759 to 1.109 K. At 1500 kPa only 114/130 produced separated roots. Counting missing as
failures the new model met the old joint 5 pp and 5 K limits on 30/130 versus 105/130 before. Do not deploy a universal
switch or claim the previous recovery target succeeded. The test has no new global phase-stability proof.

[Lab notebook guide](../README.md) · [Original file hashes](../sources.tsv)
