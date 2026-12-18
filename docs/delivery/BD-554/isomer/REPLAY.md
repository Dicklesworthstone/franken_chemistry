# Reproduce the two forecasts and the thermal indicator search

Run the block in a fresh shell from the project or replay package root. Both contain
`docs/delivery/BD-554/`. The original reference code comes from `0dd742e`. The manifests
pin the individual files used for prediction. Use a fresh directory for every replay.
The commands read the primary outcome files only after producing both forecast files.
The two auxiliary panels came from donor files, which the projection process reads in full.

This replay concerns already exposed outcomes. For a new test, choose an unseen study,
register its population, controls, accuracy and coverage rules, then freeze code and
forecasts with an independent custodian before acquiring outcomes. Reusing the two
published studies can only check reproducibility.

## Requirements

Tested on arm64 with Python 3.15.0, Poppler pdftotext 26.04.0 (layout mode), curl,
RCH and a cached Ruff 0.17.8 through uvx. Python scripts use the standard library.
Set `BUILD_SSD` to a volume with a writable `scratch` directory. All downloads and
row-level results stay in a private directory on that volume. Observe source terms.
Only the prediction programs, protocols, checksums and supporting code are required
from this repository. The project EE database is local and separate from the package.

```sh
set -eu
export TMPDIR="$BUILD_SSD/scratch" RAYON_NUM_THREADS=2
w="$(mktemp -d "$BUILD_SSD/scratch/fchem-isomers.XXXXXXXX")"
echo "$w"
mkdir "$w/quarantine" "$w/locked"
cd docs/delivery/BD-554
q="$w/quarantine"
l="$w/locked"
uvx --offline ruff check --no-cache isomer/*.py
base=https://trc.nist.gov/ThermoML
for id in acs.jced.6b00628 je400686f je200681k; do
    curl --no-clobber -fsSL --max-time 45 "$base/10.1021/$id.json" -o "$q/$id.json"
done
curl --no-clobber -fsSL --max-time 45 "$base/10.1016/j.fluid.2017.04.007.json" -o "$q/acids.json"

rch exec -- python3 -IB -Werror isomer/trial.py project "$q" "$q/cards.json"
rch exec -- python3 -IB -Werror isomer/trial.py predict "$q/cards.json" "$l/curves.json"
rch exec -- python3 -IB -Werror isomer/chain.py "$q/acids.json" "$l/chain.json"

curl --no-clobber -fsSL --max-time 45 "$base/10.1021/je200800f.json" -o "$q/je200800f.json"
curl --no-clobber -fsSL --max-time 45 "$base/10.1016/j.tca.2009.06.018.json" -o "$q/target2.json"
curl --no-clobber -fsSL --max-time 45 https://path.web.ua.pt/file/j.tca.2009.06.018.pdf -o "$q/source.pdf"
rch exec -- python3 -IB -Werror isomer/score.py "$q" "$l/curves.json" "$q/scores.json"
rch exec -- python3 -IB -Werror isomer/chain_score.py "$q" "$l/chain.json" "$q/audit.json"
rch exec -- python3 -IB -Werror isomer/candidate.py "$q/acids.json" "$w/candidate.json"
rch exec -- python3 -IB -Werror isomer/sensitivity.py "$q" "$w/sensitivity.json"
rch exec -- python3 -IB -Werror isomer/check.py "$w"
rch exec -- python3 -IB -Werror isomer/explore.py "$q" "$w/thermal.html"
```

## Check the outcome

- `locked/curves.json` and `locked/chain.json` must match the hashes in
  [manifest.sha256](manifest.sha256) and [chain.sha256](chain.sha256). The two scorers
  check the files, manifests and forecast regeneration. Input checks include source
  hashes. If source bytes, the PDF layout or numerical behavior differ, investigate the
  mismatch and retain the original pins.
- `quarantine/scores.json` reports three separate failures. The checks recount 212
  scored and 30 uncovered interiors. Only the separately labeled diagnostic fills gaps.
- `quarantine/audit.json` has two readings of the same experiments. Expect 28/33 within
  3 K in the archive and 29/33 in the original article. The independent calculations in
  `check.py` verify the counts and errors and test that changing excluded target
  properties cannot influence predictions.
- `candidate.json` reports the search over 6,039 formulations and two sets of model
  predictions. The separate `sensitivity.json` preserves all five input variants, the
  disagreement on equal parts and zero joint passes. Open `thermal.html` locally to explore ratios.
- A successful check means the recorded results were reproduced. The failed experimental
  screen stays failed. See [the research report](RESULTS.md) for evidence and decisions.

To resume the campaign in the project workspace, use the local graph.

```sh
ee graph neighborhood mem_01MA5PE2B2E52VBB4C6F1SE0SJ --workspace /Users/jemanuel/projects/franken_chemistry --json
```
