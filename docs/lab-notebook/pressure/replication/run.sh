#!/usr/bin/env bash
# FW-61.05: rerun the clean-room replication in a private directory, then compare it with the original scores.
# Usage, from anywhere: bash docs/lab-notebook/<study>/replication/run.sh WORK_DIR
# WORK_DIR must be empty or absent, its parent must exist, and both must be outside any git checkout: the raw ThermoML downloads are
# licence-restricted and stay there. code/ is the replicator's program, unchanged; this wrapper only copies it.
set -euo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
WORK="${1:?usage: run.sh WORK_DIR (a private, empty directory outside any git checkout)}"
PARENT="$(cd "$(dirname "$WORK")" && pwd)"
if git -C "$PARENT" rev-parse --is-inside-work-tree >/dev/null 2>&1; then
  echo "refusing: $WORK is inside a git checkout, and the raw ThermoML files are licence-restricted" >&2
  exit 2
fi
mkdir -p "$WORK"
WORK="$(cd "$WORK" && pwd)"
if [ -e "$WORK/code" ]; then
  echo "refusing: $WORK/code exists; use an empty directory" >&2
  exit 2
fi
cp -R "$HERE/code" "$WORK/code"
bash "$WORK/code/run.sh"
python3 -I "$HERE/compare.py" "$WORK/out/results.json" "$HERE/../scores.json"
