# Replaying the pressure and polyol tests

[Results](RESULTS.md) · [Scores by paper, system and method](scores.json) ·
[Decision and sensitivity checks](audit.json) · [Polyol curve check](curve-score.json)

This reproduces a retrospective calculation. The outcomes have now been seen. Use an independent custodian
and new measurements for a fresh blind test. The code here is an experiment snapshot. Run it from a clean,
private SSD directory outside the checkout. Keep full inputs, masked pure cards, ranks and joined rows
there. The forecast files include pure reference controls. The public record includes their digests only.

The original run used Python 3.15 on macOS. Use Python 3.10 or later without optimization. Python and
libm differences can change last digits. Stop if any input or forecast digest differs. All verification
commands below run in the same Bash shell. Start at the project root. Set RAW to an existing private
directory of the original six JSON files and extra-full.pdf for offline replay. If unset, this will
request the selected sources from NIST and DiVA. Use a fresh directory for every replay.

```bash
set -euo pipefail
BOOK="$PWD/docs/lab-notebook/pressure"
REF="$PWD/docs/delivery/BD-554"
RUN=$(mktemp -d "$BUILD_SSD/scratch/fchem-pressure.XXXXXXXX")
export TMPDIR="$RUN" OPENBLAS_NUM_THREADS=1 VECLIB_MAXIMUM_THREADS=1 OMP_NUM_THREADS=1
echo "$RUN"
cd "$RUN"
mkdir quarantine isolated
cp -n "$BOOK"/{PROTOCOL.md,extra.md,lock.sha256,extra.sha256,intake.py,mask.py,score.py,audit.py,check_curve.py} .
cp -n "$BOOK"/isolated/{predict,extra}.py "$REF"/{liquidus,melt_window}.py isolated/
if [[ -n "${RAW:-}" ]]; then
  while read -r hash path; do
    if [[ $path == quarantine/*.json ]]; then cp -n "$RAW/${path##*/}" "$path"; fi
  done < lock.sha256
else
  python3 -IB intake.py 10.1016/{j.tca.2015.12.010,j.fluid.2014.09.007,j.fluid.2013.10.024,j.fluid.2016.01.044,j.fluid.2015.09.038,j.jct.2016.05.008}
fi
grep '  quarantine/' lock.sha256 | shasum -a 256 -c -
python3 -IB mask.py
cp -Rn quarantine/masked isolated/
(cd isolated && python3 -IB predict.py | tee forecasts.json | wc -c)
shasum -a 256 -c lock.sha256
(cd isolated && python3 -IB extra.py | tee extra.json | wc -c)
shasum -a 256 -c extra.sha256
python3 -IB score.py | cmp - "$BOOK/scores.json"
python3 -IB audit.py | cmp - "$BOOK/audit.json"
```

The [first manifest](lock.sha256) covers the protocol, reference sources, prediction program, masked
inputs, forecasts and raw inputs. The [second](extra.sha256) binds the first manifest and the additional
prediction. The [local timestamp](frozen-utc.txt) is for the first lock. The first forecast hash and
the second numerical prediction were announced before inspecting their respective outcomes. Scoring scripts and
sensitivity analyses were written after prediction. The separate SHA256SUMS here checks notebook files only.

The optional final check needs Poppler's pdfimages and Pillow. It uses the [accepted manuscript](https://www.diva-portal.org/smash/get/diva2:1135689/FULLTEXT01.pdf)
on PDF page 23, printed page 22. The stored raster begins at the low-temperature end of the axis.
Only the dark red liquidus markers in Figure 8 are scored, excluding pure endpoints. The temperature
onset and composition bracket come from the authors' text. The plot check compares the already frozen
curve at each interior marker's composition. Pixel rounding limits the precision of the comparison.

```bash
if [[ -n "${RAW:-}" ]]; then
  cp -n "$RAW/extra-full.pdf" quarantine/
else
  curl -fsSL --max-time 120 'https://www.diva-portal.org/smash/get/diva2:1135689/FULLTEXT01.pdf' -o quarantine/extra-full.pdf
fi
echo 'c52963899e4c2401913877203e661451bbb860d1f258deb925b5bc062bc84d58  quarantine/extra-full.pdf' | shasum -a 256 -c -
pdfimages -f 23 -l 23 -png quarantine/extra-full.pdf quarantine/phases
python3 -IB check_curve.py | cmp - "$BOOK/curve-score.json"
```

All three cmp commands are silent on success. For the interactive view, run `node check.cjs` in the
notebook's pressure directory. It exercises state changes and the two nominal margins without a network.
