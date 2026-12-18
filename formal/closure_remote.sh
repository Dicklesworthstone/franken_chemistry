#!/bin/sh
# f20lj: Rust's side of the Lean-vs-Rust comparison for the ordering rule and the simplex closure, run on an rch
# worker as one job from the repo root:
#   rch exec --job --require-remote -- sh formal/closure_remote.sh
# It prints the honest dumps of the ignored tests fw59_order_dump_bounds_and_rust_verdicts (`FW59O ` lines) and
# fw59_simplex_dump_amounts_and_rust_fractions (`FW59S ` lines), then one dump per planted mutation, with each line's
# prefix replaced by the mutation's name. As in formal/match_remote.sh, a mutation is built in its own copy of the
# tree under target/. Locally, `formal/match_vs_rust.py --model order|simplex` compares each dump with the Lean model.
set -u
export CARGO_BUILD_JOBS=8
order_src=crates/fchem-claim/src/permission/implication.rs
simplex_src=crates/fchem-formulation/src/simplex.rs
order() {
  cargo test -j 8 --locked -p fchem-claim --lib fw59_order_dump_bounds_and_rust_verdicts -- --ignored --nocapture
}
simplex() {
  cargo test -j 8 --locked -p fchem-formulation --test formulation fw59_simplex_dump_amounts_and_rust_fractions \
    -- --ignored --nocapture
}
# The suites the dumps live in first, so each dump's neighbours pass in the same tree.
cargo test -j 8 --locked -p fchem-claim --lib permission::implication
echo "ORDER_SUITE_EXIT $?"
cargo test -j 8 --locked -p fchem-formulation --test formulation
echo "SIMPLEX_SUITE_EXIT $?"
echo "HONEST_BEGIN $(date -u +%FT%TZ)"
FCHEM_FW59_ORDER=30000 order
echo "ORDER_EXIT $?"
FCHEM_FW59_SIMPLEX=20000 simplex
echo "SIMPLEX_EXIT $?"
# NAME, the dump function, the source file and a sed expression that must change exactly one line of it.
mutate() {
  name=$1 run=$2 src=$3
  dir="target/f20lj-$name-$(date +%s)"
  mkdir -p "$dir"
  tar --exclude=./target --exclude=./.git --exclude=./web --exclude=./formal --exclude=./.beads --exclude=./.deps \
    --exclude=./cache --exclude=./.ee --exclude='./*.pdf' -cf - . | (cd "$dir" && tar -xf -)
  sed "$4" "$src" > "$dir/$src"
  changed=$(diff "$src" "$dir/$src" | grep -c '^>')
  diff "$src" "$dir/$src" | sed "s/^/DIFF $name /"
  if [ "$changed" -ne 1 ]; then
    echo "MUTANT_EXIT $name 90 (the mutation changed $changed lines, not 1)"
    return
  fi
  (cd "$dir" && FCHEM_FW59_ORDER=6000 FCHEM_FW59_SIMPLEX=4000 CARGO_TARGET_DIR="$(pwd)/../../target/f20lj-mutants" $run
   echo "MUTANT_EXIT $name $?") 2>&1 | sed -e "s/^FW59O /$name /" -e "s/^FW59S /$name /"
}
# Touching intervals ordered: the closed-interval rule made non-strict.
mutate ordertie order "$order_src" 's/^    if ahi < blo {/    if ahi <= blo {/'
# The second test compares the wrong bound of A.
mutate ordertypo order "$order_src" 's/^    } else if bhi < alo {/    } else if bhi < ahi {/'
# The total starts from one: every closure then fails its sum check and is refused.
mutate seedone simplex "$simplex_src" 's/^        \.try_fold(Rational::ZERO, /        .try_fold(Rational::ONE, /'
# Each slot gets the fraction of the slot at the mirrored position; the fractions still sum to one.
mutate reversed simplex "$simplex_src" \
  's/^        \.map(|(name, value)| Ok((name\.clone(), value/        .zip(amounts.values().rev()).map(|((name, _), value)| Ok((name.clone(), value/'
echo "DONE"
