#!/usr/bin/env bash
# One command reproduces everything: bash code/run.sh
# Downloads the six ThermoML documents (or reuses raw/ after checking pinned SHA-256
# digests), runs the analysis and writes out/results.json, out/REPORT.md, out/inputs.json.
set -euo pipefail

CODE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
WORK="$(dirname "$CODE")"
RAW="$WORK/raw"
OUT="$WORK/out"
PY="${PYTHON:-python3}"
PIN="$CODE/raw_sha256.txt"

DOIS=(
  10.1016/j.tca.2015.12.010
  10.1016/j.fluid.2014.09.007
  10.1016/j.fluid.2013.10.024
  10.1016/j.fluid.2016.01.044
  10.1016/j.fluid.2015.09.038
  10.1016/j.jct.2016.05.008
)

mkdir -p "$RAW" "$OUT"
NAMES=()
for doi in "${DOIS[@]}"; do
  name="$(printf '%s' "$doi" | tr '/' '_').json"
  NAMES+=("$name")
  if [ -s "$RAW/$name" ]; then
    echo "reuse raw/$name"
  else
    echo "download $doi"
    curl -sS -f -A research-replication/1.0 --max-time 60 \
      -o "$RAW/$name.part" "https://trc.nist.gov/ThermoML/$doi.json"
    mv "$RAW/$name.part" "$RAW/$name"
  fi
done

# Pin digests on the first download; verify on every later run (fails closed on mismatch).
"$PY" -I "$CODE/verify_raw.py" "$RAW" "$PIN" "${NAMES[@]}"

rm -f "$OUT/results.json" "$OUT/REPORT.md" "$OUT/inputs.json"
"$PY" -I "$CODE/analysis.py" "$RAW" "$OUT"
"$PY" -I "$CODE/report.py" "$OUT" "$CODE/report_notes.md"
"$PY" -I "$CODE/inputs.py" "$RAW" "$CODE" "$OUT"
echo "done: $OUT/results.json $OUT/REPORT.md $OUT/inputs.json"
