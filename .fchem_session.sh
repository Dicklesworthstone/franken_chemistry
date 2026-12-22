#!/bin/bash
# A new user's first session, on a clean checkout, using only the commands printed in annex/README.md.
# Prints one line per command: exit code, milliseconds, command. Fails on any exit code the README does not lead to expect.
set -u
seal() { sha256sum data/chemdb/SEAL | cut -d' ' -f1; }
before=$(seal)
echo "checkout: $(git rev-parse HEAD 2>/dev/null || echo 'no .git here') SEAL $before"

# The fenced bash blocks after the "Try it" heading, with continued lines joined.
commands=$(awk '/^## Try it/{on=1; next} on && /^## /{exit} on && /^```bash/{code=1; next} on && /^```/{code=0; next} on && code' annex/README.md |
  awk '{ if (sub(/\\$/, "")) printf "%s", $0; else print }')
build=$(grep '^cargo build' <<<"$commands")
echo "build: $build"
$build || exit 1
bin=${CARGO_TARGET_DIR:-annex/target}/release/fchem
[ -x "$bin" ] || bin=annex/target/release/fchem
[ -x "$bin" ] || { echo "NO BINARY"; exit 1; }
echo "binary: $(stat -c %s "$bin") bytes"

bad=0
: > "$TMPDIR/envelopes.jsonl" 2>/dev/null || TMPDIR=$(mktemp -d)
while read -r line; do
  read -r -a words <<<"$line"
  start=$(date +%s%N)
  out=$("$bin" "${words[@]:1}")
  code=$?
  ms=$((($(date +%s%N) - start) / 1000000))
  want=0
  [ "${words[1]} ${words[2]:-}" = "durability screen" ] && want=2
  [ "$code" = "$want" ] || bad=1
  [ "$ms" -le 2000 ] || echo "SLOW: over the 2 s target"
  echo "exit $code (expected $want) ${ms} ms: $line"
  [ "${words[1]}" = "--help" ] || echo "$out" >> "$TMPDIR/envelopes.jsonl"
done < <(grep '^fchem ' <<<"$commands")

python3 -I docs/delivery/FW-51/validate_envelope_v1.py - < "$TMPDIR/envelopes.jsonl" || bad=1
echo "revisions named: $(grep -o '"git_rev":"[^"]*"' "$TMPDIR/envelopes.jsonl" | sort | uniq -c)"
echo "session digest: $(sed -E 's/"(wall_ms|peak_rss_mib)":[0-9.]+/"\1":0/g' "$TMPDIR/envelopes.jsonl" | sha256sum | cut -d' ' -f1)"
[ "$(seal)" = "$before" ] && echo "SEAL unchanged" || { echo "SEAL CHANGED"; bad=1; }
[ "$bad" = 0 ] && echo "SESSION-OK" || echo "SESSION-FAILED"
exit "$bad"
