# Reading and replaying the two-feed study

[Findings](RESULTS.md) · [Blend explorer](research.html) · [All studies](../README.md)

These are four sequential retrospective tests. Each manifest ends with the digest of the complete
pre-scoring forecast. The linked forecasts omit private inputs and retain the computed values and row
identifiers. See [sources.tsv](../sources.tsv) for the mapping. Use the original manifests only with
the complete private run.

| Protocol | Forecast | Score | Original manifest |
|---|---|---|---|
| [Tension and density](PROTOCOL.md) | [225 rows per property](forecast.json) | [Model and path scores](scores.json) | [freeze](original/freeze.sha256) |
| [Bubble points](PHASE.md) | [36 rows](bubbles.json) | [Temperature and composition](vle.json) | [phase](original/phase.sha256) |
| [Transfer](TRANSFER.md) | [Seven series](transfer.json) | [Scores by series](transfer_scores.json) | [transfer](original/transfer.sha256) |
| [Optics](OPTICS.md) | [238 rows](opt.json) | [By family and density match](optical.json) | [opt](original/opt.sha256) |

Surface tension is in mN/m and mass density in kg/m³. For vapor calculations, vectors start with
temperature in K followed by vapor mole fractions in the component order in [phase.py](phase.py)
or [transfer.py](transfer.py). In the optical test, `C` counts carbons, `exact` flags an exact density
match and `density` is a **refractive index estimate** using the measured mixture density.
[design.json](design.json) records the later feed search, including interpolation and perturbations.
[design.py](design.py) uses revealed observations and belongs outside the forecast replay.

## Reproduce the original forecast hashes

For all four forecasts, run `python3 -IB docs/delivery/BD-554/surface_replay.py "$ARCHIVE"` from
the repository root. The private archive must contain the `inputs/` and `src/` directories described
below. The command checks the exact source and input versions before running the predictors in fresh
private scratch. It verifies the public transfer adaptation and its additional coefficient input
separately. The command also runs through `check_research_suite.py --replay "surface=$ARCHIVE"`.
Use the [two-feed calculator](../../delivery/BD-554/README.md#two-feed-surface-trial) to re-rank the
public predictions or prepare a separate comparison.

To inspect the archived results, no private data are needed. To regenerate them, use Bash in a fresh
shell from the repository root with Python 3.15, NumPy 2.5.4 and SciPy 1.18.1 as in the study.
Set `PRIVATE_INPUTS` to a private directory containing the seven original JSON input files listed below.
Set `FROZEN_REFERENCE` to the original study's `src` directory with the four reference modules
listed in [the freeze](original/freeze.sha256). The development copies of `coexist.py` and
`melt_window.py` have since changed. Check all historical source digests before executing anything.
The public copy of [transfer.py](transfer.py) reads one additional local file, `pdo-antoine.json`,
instead of embedding the [1,3-propanediol coefficients](https://webbook.nist.gov/cgi/cbook.cgi?ID=C504632&Mask=4).
Supply a JSON array `[A, B, C]` for log₁₀ pressure in bar with temperature in K.
This additional file was not in the original freeze. The complete output hash checks its effect.

The commands create a new directory under `$BUILD_SSD/scratch`. They run only the predictors.
Keep that directory outside Git because the regenerated outputs contain experimental inputs.

```bash
set -euo pipefail
book="$PWD/docs/lab-notebook/surface"
reference="${FROZEN_REFERENCE:?Use the original surface study source directory}"
run=$(mktemp -d "${BUILD_SSD:?}/scratch/fchem-surface.XXXXXXXX")
mkdir "$run/inputs" "$run/src"
cp "$book"/predict.py "$book"/phase.py "$book"/transfer.py "$book"/opt.py "$run/"
cp "$book/src/surface.py" "$reference"/{coexist,liquidus,melt_window,mixing}.py "$run/src/"
for name in cases groups masses new opt phase ps pdo-antoine; do
  cp "${PRIVATE_INPUTS:?}/$name.json" "$run/inputs/"
done
cd "$run"
export OPENBLAS_NUM_THREADS=1 VECLIB_MAXIMUM_THREADS=1 OMP_NUM_THREADS=1
awk '$2 ~ /^(inputs|src)\// {print}' "$book"/original/*.sha256 | sort -u | shasum -a 256 -c -
for script in predict phase transfer opt; do
  python3 -IB -W error "$script.py"
done
awk '$2 ~ /^(forecast|bubbles|transfer|opt)\.json$/ {print}' "$book"/original/*.sha256 | shasum -a 256 -c -
```

The four final checks compare full forecasts with historical digests, including serialization.
A mismatch may reflect a numerical or environment change. Inspect the difference before drawing
a scientific conclusion. These commands do not rebuild the scoring tables or recreate blinding.
