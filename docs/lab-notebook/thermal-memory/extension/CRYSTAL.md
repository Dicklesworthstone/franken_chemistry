# Predicting crystal melting points from neighboring chain lengths

> Forecast order is asserted for webbook, bradley.
> Git history cannot establish that these predictions preceded access to the outcomes.

**Estimated · 14 December 2026 · No validation or operation grant**

[Scores and hashes](crystal-scores.json) · [Run the calculator](#run-the-calculator) ·
[Replay](#replay) · [Previous heat versus temperature comparison](CHALLENGE.md)

[Follow-up on odd chains, alkanes, source disagreement and six unseen binary curves](TRANSFER.md)

**Start with one nearby melting measurement.** A second reference helps when the two bracket
the target. When both are on the same side, limit the influence of their slope. On 20 structures
the revised estimate had 1.45 K mean absolute error (MAE), compared with 4.24 K for a straight
line through the same two references. In five additional papers a single reference did just as well.

The scope is narrow. Use even, saturated, straight primary alcohols and monocarboxylic acids
at approximately ambient pressure. Carbon count includes the acid carbon. The model cannot
choose a polymorph, predict crystallization time or infer the heat of fusion from a melting point.

## How much did the second reference buy?

Every entry is a temperature MAE in kelvin except the last column. Each target was removed from
the reference set by structure across papers. The predictor used at most two other temperatures
from the same family and no fusion heats. The two-reference rule breaks distance ties toward the
shorter chain. The single-reference model uses the nearer member of exactly that pair.

| Outcome set | Copy nearest | Linear in carbon count | One reference | Two, unrestricted slope | Two, damped slope | Damped within 3 K |
|---|---:|---:|---:|---:|---:|---:|
| Development, 10 exposed structures | 12.16 | 2.13 | 1.02 | 0.59 | 0.56 | 10/10 |
| Bradley, C6–C24 | 15.30 | 4.24 | 1.89 | 1.68 | 1.45 | 18/20 |
| Bradley, C6 and C20–C24 subset | 18.75 | 7.01 | 2.30 | 2.52 | 2.03 | 6/8 |
| Bradley, C8–C12 alcohols all withheld together | 32.41 | 7.49 | 3.20 | 10.07 | 0.85 | 3/3 |
| Five ThermoML papers, 8 distinct structures | 11.79 | 2.06 | 1.38 | 1.42 | 1.39 | 15/16 |

The [Bradley collection, version 2](https://doi.org/10.6084/m9.figshare.1031637.v2) supplied
66 retained entries. We excluded flagged records and took the median per structure. The last
row uses every matching normal crystal–liquid melting measurement from
[three acids](https://trc.nist.gov/ThermoML/10.1016/j.fluid.2007.02.007.html),
[one alcohol](https://trc.nist.gov/ThermoML/10.1016/j.fluid.2009.10.009.html),
[five acids](https://trc.nist.gov/ThermoML/10.1016/j.fluid.2017.04.007.html),
[another five acids](https://trc.nist.gov/ThermoML/10.1021/je060146z.html) and
[two alcohols](https://trc.nist.gov/ThermoML/10.1021/je050262m.html).
These panels reuse molecules, and compilations may share sources. Do not add the denominators.

**Both Bradley misses were acids.** Hexanoic acid missed by 5.03 K and docosanoic acid by
4.88 K. For the latter, the three Bradley entries (keys 6406, 15763 and 20339) trace to
a supplier, an academic site and PHYSPROP. Their median differs from the
[WebBook value](https://webbook.nist.gov/cgi/cbook.cgi?ID=C112856&Mask=4) by 4.05 K.
The frozen estimate was 354.03 K. A subsequent check of [Wilson and Chickos](https://doi.org/10.1021/je300902c)
found a separate solid–solid transition and fusion at 352.3 K, leaving a 1.73 K fusion error.
We retained the Bradley score. A useful next experiment would measure hexanoic acid and
docosanoic acid with matched purity, thermal history and onset definition, identifying the solid
phase and recording the solid–solid transition separately.

## Why extrapolation failed and what changed

The old ratio of fitted fusion heat to fitted entropy missed 1-decanol by 13.62 K in
leave-one-structure-out development tests. Its MAE was 2.52 K. Direct temperature prediction
removes that dependence on heat measurements. We borrowed a [finite-chain relation for
alkanes](https://www.sciencedirect.com/science/article/pii/S0032386102003051).
The 414.3 K limit and offset of five are empirical hypotheses for these polar series.

* With one reference at carbon count i, use `T(n) = L − (L − T(i))(i + 5)/(n + 5)`, with `L = 414.3 K`.
* With i < j, fit a line in `1/(L − T)` against carbon count, then invert at n. This fits
  `T(n) = L − A/(n + b)` without solving for two potentially ill-conditioned parameters.
* Between references retain that estimate. Outside, multiply its correction to the nearer
  one-reference prediction by `(j − i)/(|n − i| + |n − j|)`. This is the inverse sum of absolute
  interpolation weights. It bounds the influence of the fitted slope in the blend. It supplies
  no guarantee on error after the nonlinear inversion.

The first freeze used the unrestricted slope. On [WebBook](https://webbook.nist.gov/chemistry/)
we preferred the reported average fusion temperature and otherwise used the median of tabulated
fusion temperatures in kelvin. Only 19/20 had a value. The C24 alcohol was missing. MAE was
1.74 K, with 17/19 within 3 K. Only 5/7 outside C8–C18 met that tolerance. The full panel failed.
For [ketone–alcohol mixtures](https://trc.nist.gov/ThermoML/10.1021/je100725a.html),
using the next two longer alcohols gave 2.40 K MAE on three pure alcohols, with only 2/3
within 3 K. Withholding C8, C10 and C12 simultaneously left C14 and C16 as references.
The resulting C8 extrapolation missed by 19.93 K. This failure motivated damping.

We froze the revision before inspecting the Bradley and five-paper temperatures. Both freezes
required full coverage, MAE ≤3 K, at least 75% within 3 K, and lower MAE than copying the nearest
and fitting a straight line. The revised predictions met those screens on both additional panels.
The one-reference alternative remains competitive. These are retrospective, analyst-masked
tests. Papers were locally accessible during preprocessing. No independent custodian enforced
masking. The earlier study had already used the alcohol heats. New labels for familiar molecules
test transfer across sources. They cannot establish performance on new chemical families.

## Does a better melting point improve a mixture forecast?

For the exposed [C8/C10 acid–alcohol study](https://trc.nist.gov/ThermoML/10.1016/j.jct.2014.06.011.html)
withhold all four structures and keep both original C12-anchored heat estimates unchanged.
Switching only the melting rule from a constant increment to the damped estimate reduced
pure MAE from 9.17 to 1.37 K, liquidus MAE from 9.02 to 1.77 K (46/57 within 3 K) and
eutectic MAE from 9.56 to 2.26 K (3/5 within 3 K). A pure-crystal model cannot represent every
compound-forming branch. The worst liquidus miss was 7.46 K.

For the ketone paper, retain 297 interior liquidus rows across all 15 pairs and exclude 30
endpoints. Use the liquid mole fraction of ketone even when component order changes. Supply
measured heats in every calculation, average the two reported pure melting temperatures for
each ketone, and predict each alcohol from the next two longer chains. The original ideal
prediction failed at 4.48 K, with 133/297 within 3 K. It beat the straight line on just 4/15 pairs.

**Diagnostic after reveal.** With measured melting points, the ideal calculation undershot 273/297
temperatures. We then ran the existing [liquidus solver](../../../delivery/BD-554/liquidus.py)
with [original UNIFAC parameters](https://www.ddbst.com/published-parameters-unifac.html).
No interaction was fitted to the mixture outcomes.

| Alcohol melting input | Ideal MAE | UNIFAC MAE | UNIFAC within 3 K |
|---|---:|---:|---:|
| Constant increment | 6.24 K | 3.83 K | 146/297 |
| One reference | 3.49 K | 1.53 K | 262/297 |
| Two, unrestricted | 4.48 K | 2.20 K | 203/297 |
| Two, damped | 3.71 K | 1.57 K | 253/297 |
| Measured | 3.93 K | 1.64 K | 246/297 |

Weighting each pair equally gives 1.60 K for damped UNIFAC. Its worst point missed by 9.62 K.
Similar or slightly better scores with estimated inputs can reflect cancellation of errors.
These rows do not validate the activity model, pure crystal assumption or the candidate material.

## Run the calculator

These inputs are illustrative. The result is 282.08 K for 1-decanol. Omit either reference to
use only one. The stress range perturbs each supplied reference independently by ±0.5 K and
holds the relation fixed. It excludes model and phase uncertainty.

```sh
B=docs/delivery/BD-554
python3 -IB "$B/thermal.py" - <<'JSON'
{"operation":"melting","inputs":{"smiles":"CCCCCCCCCCO",
 "references_K":{"CCCCCCCCCCCCO":298,"CCCCCCCCCCCCCCO":311}}}
JSON
python3 -IB -Werror "$B/test_thermal_crystal.py"
```

Use canonical chains only, such as `CCCCCCCC(=O)O` for octanoic acid. The nearest reference
must be within six carbons, the other within eight, and their separation at most four. The
calculator refuses reversed or unresolved trends, poles and out-of-range predictions.
With `fragment_pair`, supply `references_K` as two maps in component order, excluding both
targets. This replaces the melting input to the curve and leaves the fragment estimates intact.
Use `melting_K` separately for measured temperatures. With `chain` or `mixture`, remove the
target from the library and set `include_crystal` to true to compare the original estimates with
`crystal` at the same heat. The existing full-card operations retain their C8–C20 domain.

## Replay

Bead fc-bd-001-u7hwp recorded criteria and forecast hashes in comments 1134–1137.
[First predictor](crystal_trial.py) · [Second predictor](crystal_transfer.py) ·
[Scorer](crystal_score.py). Raw data and forecast files containing copied reference values
stay outside Git. The scorer regenerates both forecasts and checks their SHA-256 hashes
before comparing scores. Source changes require a new review.

Run from the repository root with a fresh scratch directory on the build SSD. Use local
quarantined copies where available. The following downloads are for research replay only.

```sh
W=$PWD
E=$W/docs/lab-notebook/thermal-memory/extension
D=$(mktemp -d "$BUILD_SSD/scratch/crystal.XXXXXXXX")
cd "$D" || exit
mkdir quarantine
python3 -IB "$W/docs/lab-notebook/pressure/intake.py" \
  10.1016/j.fluid.2014.01.004 10.1016/j.fluid.2019.05.020 10.1016/j.jct.2014.06.011 \
  10.1021/je100725a 10.1016/j.fluid.2007.02.007 10.1016/j.fluid.2009.10.009 \
  10.1016/j.fluid.2017.04.007 10.1021/je060146z 10.1021/je050262m
python3 -IB - "$E" <<'PY'
import subprocess, sys, time
from pathlib import Path
sys.path.insert(0, sys.argv[1])
from crystal_trial import CAS
urls = {"BradleyMeltingPointDataset.xlsx": "https://ndownloader.figshare.com/files/1503990",
        "unifac.html": "https://www.ddbst.com/published-parameters-unifac.html"}
for series in CAS.values():
    for cas in series:
        urls[f"C{cas}.html"] = f"https://webbook.nist.gov/cgi/cbook.cgi?ID=C{cas}&Mask=4"
for name, url in urls.items():
    path = Path("quarantine", name)
    if not path.exists():
        data = subprocess.check_output(["curl", "-fsSL", "--max-time", "30", url])
        with path.open("xb") as f:
            f.write(data)
        time.sleep(0.5)
PY
python3 -IB -Werror "$E/crystal_score.py"
```

For a separate first prediction process, run `crystal_trial.py mask` in the scratch directory
and `crystal_trial.py predict` in a fresh directory containing only `crystal-input.json`.
`crystal_transfer.py` needs just the 2014 and 2019 Fluid Phase Equilibria reference files under
`quarantine/`. All three commands create new files and refuse to replace existing ones.
