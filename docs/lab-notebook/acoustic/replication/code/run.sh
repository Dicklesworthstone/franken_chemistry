#!/usr/bin/env bash
# One command reproduces everything: fetch (or reuse after digest check) the six ThermoML
# documents into raw/, then compute out/results.json, out/inputs.json and out/REPORT.md.
set -euo pipefail

WORK="$(cd "$(dirname "$0")/.." && pwd)"
RAW="$WORK/raw"
CODE="$WORK/code"
OUT="$WORK/out"
PIN="$CODE/raw_sha256.txt"
DOIS="10.1021/je060052p 10.1021/je900481e 10.1021/je0502142 10.1021/je030218b 10.1021/je0500330 10.1016/j.jct.2018.08.029"

mkdir -p "$RAW" "$OUT"

sha() {
  if command -v shasum >/dev/null 2>&1; then shasum -a 256 "$1" | cut -d' ' -f1
  else sha256sum "$1" | cut -d' ' -f1; fi
}
pinned() {
  [ -f "$PIN" ] || return 0
  awk -v f="$1" '$2 == f { print $1 }' "$PIN"
}

for doi in $DOIS; do
  f="$(printf '%s' "$doi" | tr '/' '_').json"
  want="$(pinned "$f")"
  if [ -f "$RAW/$f" ] && [ -n "$want" ] && [ "$(sha "$RAW/$f")" = "$want" ]; then
    echo "reuse    $f (SHA-256 matches recorded digest)"
    continue
  fi
  echo "download $doi"
  curl -sS -f -A research-replication/1.0 --max-time 60 -o "$RAW/$f.part" "https://trc.nist.gov/ThermoML/$doi.json"
  mv "$RAW/$f.part" "$RAW/$f"
  if [ -n "$want" ]; then
    got="$(sha "$RAW/$f")"
    if [ "$got" != "$want" ]; then
      echo "SHA-256 mismatch for $f: got $got, recorded $want" >&2
      exit 1
    fi
    echo "         SHA-256 matches recorded digest"
  fi
done

# First download only: record the digests that later runs must match.
if [ ! -f "$PIN" ]; then
  for doi in $DOIS; do
    f="$(printf '%s' "$doi" | tr '/' '_').json"
    printf '%s  %s\n' "$(sha "$RAW/$f")" "$f"
  done > "$PIN"
  echo "recorded digests in $PIN"
fi

python3 -I "$CODE/replicate.py" "$RAW" "$OUT"
python3 -I "$CODE/inputs.py" "$WORK" "$OUT/inputs.json"
python3 -I "$CODE/report.py" "$OUT/results.json" "$OUT/inputs.json" "$OUT/REPORT.md"
echo "wrote $OUT/results.json $OUT/inputs.json $OUT/REPORT.md"
