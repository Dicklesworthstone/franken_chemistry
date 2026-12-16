#!/bin/sh
# FW-60.03 (KILL-VV-04): one shard of the cargo-mutants audit, run on an rch worker as one job, from the repo root:
#   rch exec --job --require-remote -- sh planning/tools/mutation_audit.sh SHARD PACKAGE FILE...
# SHARD is k/n with 0 <= k < n, or "list" to print the mutants without running them. cargo-mutants is installed under target/ in
# the job's own tree, never into the worker's home. Mutants run in place, which cargo-mutants does one at a time
# (RULE 1.1 envelope: build jobs capped at 8). Every outcome is printed, because nothing under target/ comes back
# from the worker.
set -u
shard=$1
pkg=$2
shift 2
tools=target/fw6003-tools
export CARGO_BUILD_JOBS=8
if [ ! -x "$tools/bin/cargo-mutants" ]; then
  cargo install cargo-mutants --locked --root "$tools" -j 8 >&2 || exit 3
fi
mutants="$tools/bin/cargo-mutants"
echo "TOOL $("$mutants" mutants --version)"
files=""
for f in "$@"; do files="$files -f $f"; done
if [ "$shard" = list ]; then
  # shellcheck disable=SC2086
  "$mutants" mutants -p "$pkg" $files --list
  exit $?
fi
# A fresh output directory per run, so nothing from an earlier run is overwritten or removed.
out="target/fw6003-$(echo "$shard" | tr / -)-$(date +%s)"
# shellcheck disable=SC2086
"$mutants" mutants -p "$pkg" $files --in-place --no-shuffle --shard "$shard" -o "$out" --timeout-multiplier 3
code=$?
for kind in caught missed timeout unviable; do
  f="$out/mutants.out/$kind.txt"
  [ -f "$f" ] || continue
  echo "COUNT $kind $(wc -l < "$f" | tr -d ' ')"
  [ "$kind" = caught ] || sed "s/^/OUTCOME $kind /" "$f"
done
echo "MUTANTS_EXIT $code"
