#!/bin/sh
# FW-60.03 (KILL-VV-04): one shard of the cargo-mutants audit, run on an rch worker as one job, from the repo root:
#   rch exec --job --require-remote -- sh planning/tools/mutation_audit.sh SHARD PACKAGE FILE...
# SHARD is k/n with 0 <= k < n, "all" for unsharded, or "list" to print the mutants without running them.
# cargo-mutants is installed under target/ in the job's own tree, never into the worker's home. Mutants run in place,
# which cargo-mutants does one at a time (RULE 1.1 envelope: build jobs capped at 8). Every outcome is printed, because
# nothing under target/ comes back from the worker.
#
# Optional environment knobs (unset preserves original single-pass behavior):
#   MUTATION_RE             regex passed to cargo-mutants -F (re-verify selected survivors)
#   MUTATION_TEST_ARGS      whitespace-separated args passed after `--` to test binaries (e.g. `--skip cg3_01_`)
#   MUTATION_TIMEOUT_MULT   timeout multiplier (default 3)
#   MUTATION_MIN_TIMEOUT    optional minimum test timeout in seconds (--minimum-test-timeout)
set -u
shard=$1
shift 1
tools=target/fw6003-tools
export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-1}"
export CARGO_PROFILE_DEV_DEBUG="${CARGO_PROFILE_DEV_DEBUG:-0}"
export CARGO_PROFILE_TEST_DEBUG="${CARGO_PROFILE_TEST_DEBUG:-0}"
if [ ! -x "$tools/bin/cargo-mutants" ]; then
  cargo install cargo-mutants --version 27.1.0 --locked --root "$tools" -j "$CARGO_BUILD_JOBS" >&2 || exit 3
fi
mutants="$tools/bin/cargo-mutants"
echo "TOOL $("$mutants" mutants --version)"

list_pkg_counts() {
  _pkg=$1
  shift 1
  echo "=== LIST $_pkg ==="
  "$mutants" mutants -p "$_pkg" "$@" --list | awk -F: '
    /^crates\// { c[$1]++ }
    END {
      t = 0
      for (k in c) { printf "%5d %s\n", c[k], k; t += c[k] }
      printf "%5d TOTAL\n", t
    }
  ' | sort -nr
}

run_inventory() {
  list_pkg_counts fchem-elements \
    -f crates/fchem-elements/src/enclosure.rs \
    -f crates/fchem-elements/src/enclosure/phase_tpd.rs \
    -f crates/fchem-elements/src/refusal.rs \
    -f crates/fchem-elements/src/lib.rs \
    -f crates/fchem-elements/src/codec/bound.rs \
    -f crates/fchem-elements/src/codec/id.rs \
    -f crates/fchem-elements/src/isotope.rs \
    -f crates/fchem-elements/src/nuclide.rs \
    -f crates/fchem-elements/src/codec/mod.rs \
    -f crates/fchem-elements/src/codec/properties.rs
  list_pkg_counts fchem-formula
  list_pkg_counts fchem-admit
  list_pkg_counts fchem-formulation \
    -f 'crates/fchem-formulation/src/basis/weighed.rs' \
    -f 'crates/fchem-formulation/src/basis/weighed/**/*.rs' \
    -f 'crates/fchem-formulation/src/recipe/**/*.rs'
  list_pkg_counts fchem-specimen
  list_pkg_counts fchem-claim
}

if [ "$shard" = list-all ]; then
  run_inventory
  exit 0
fi
if [ "$shard" = list-and-run ]; then
  run_inventory
  shard=$1
  shift 1
fi

pkg=$1
shift 1
count=$#
i=0
while [ "$i" -lt "$count" ]; do
  f=$1
  shift
  set -- "$@" -f "$f"
  i=$((i + 1))
done
if [ -n "${MUTATION_RE:-}" ]; then
  set -- "$@" -F "$MUTATION_RE"
fi
if [ "$shard" = list ]; then
  "$mutants" mutants -p "$pkg" "$@" --list
  exit $?
fi
# A fresh output directory per run, so nothing from an earlier run is overwritten or removed.
out="target/fw6003-$(echo "$shard" | tr / -)-$(date +%s)"
set -- -p "$pkg" "$@" --in-place --no-shuffle -o "$out" --timeout-multiplier "${MUTATION_TIMEOUT_MULT:-3}"
if [ "$shard" != all ]; then
  set -- "$@" --shard "$shard"
fi
if [ -n "${MUTATION_MIN_TIMEOUT:-}" ]; then
  set -- "$@" --minimum-test-timeout "$MUTATION_MIN_TIMEOUT"
fi
if [ -n "${MUTATION_TEST_ARGS:-}" ]; then
  # shellcheck disable=SC2086
  "$mutants" mutants "$@" -- $MUTATION_TEST_ARGS
else
  "$mutants" mutants "$@"
fi
code=$?
for kind in caught missed timeout unviable; do
  f="$out/mutants.out/$kind.txt"
  [ -f "$f" ] || continue
  echo "COUNT $kind $(wc -l < "$f" | tr -d ' ')"
  [ "$kind" = caught ] || sed "s/^/OUTCOME $kind /" "$f"
done
echo "MUTANTS_EXIT $code"
