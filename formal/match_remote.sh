#!/bin/sh
# FW-59.04: Rust's side of the Lean-vs-Rust comparison, run on an rch worker as one job from the repo root:
#   rch exec --job --require-remote -- sh formal/match_remote.sh
# It prints the honest dump of the ignored test fw59_04_dump_records_and_rust_verdicts (`FW59 ` lines, 20,000
# FW-57.02 records and 20,000 grid records), then one dump per planted mutation of match_command, with each line's `FW59 ` replaced by the mutation's
# name. A mutation is built in its own copy of the tree under target/, so the synced tree that other jobs build is
# never edited. Locally, formal/match_vs_rust.py compares each dump with the Lean model.
set -u
export CARGO_BUILD_JOBS=8
src=crates/fchem-formulation/src/basis/weighed/command.rs
dump() {
  cargo test -j 8 --locked -p fchem-formulation --test weighed_feed fw59_04_dump_records_and_rust_verdicts \
    -- --ignored --nocapture
}
# The whole weighed_feed suite first, so the generator the dump shares with FW-57.02 is checked in the same tree.
cargo test -j 8 --locked -p fchem-formulation --test weighed_feed
echo "SUITE_EXIT $?"
echo "HONEST_BEGIN $(date -u +%FT%TZ)"
FCHEM_FW59_CASES=20000 FCHEM_FW59_GRID=20000 dump
echo "HONEST_EXIT $?"
# NAME and a sed expression that must change exactly one line of match_command.
mutate() {
  name=$1
  dir="target/fw5904-$name-$(date +%s)"
  mkdir -p "$dir"
  tar --exclude=./target --exclude=./.git --exclude=./web --exclude=./formal --exclude=./.beads --exclude=./.deps \
    --exclude=./cache --exclude=./.ee --exclude='./*.pdf' -cf - . | (cd "$dir" && tar -xf -)
  sed "$2" "$src" > "$dir/$src"
  changed=$(diff "$src" "$dir/$src" | grep -c '^>')
  diff "$src" "$dir/$src" | sed "s/^/DIFF $name /"
  if [ "$changed" -ne 1 ]; then
    echo "MUTANT_EXIT $name 90 (the mutation changed $changed lines, not 1)"
    return
  fi
  (cd "$dir" && FCHEM_FW59_CASES=4000 FCHEM_FW59_GRID=4000 CARGO_TARGET_DIR="$(pwd)/../../target/fw5904-mutants" dump
   echo "MUTANT_EXIT $name $?") 2>&1 | sed "s/^FW59 /$name /"
}
# The crossing test made non-strict: a degenerate but feasible box becomes a conflict.
mutate crossing 's/if floor.scale() > ceiling.scale() {/if floor.scale() >= ceiling.scale() {/'
# The floor's tie-break made non-strict: a later pair replaces an equal floor, so certificates change.
mutate floortie 's/if scale > floor.scale() {/if scale >= floor.scale() {/'
# The same for the ceiling.
mutate ceilingtie 's/} else if scale < ceiling.scale() {/} else if scale <= ceiling.scale() {/'
# The parallel test made non-strict: coincident lines, such as a point reading's own pair, become a conflict.
mutate parallel 's/if gap.is_negative() {/if gap <= Rational::ZERO {/'
echo "DONE"
