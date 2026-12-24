#!/bin/sh
# FW-79.04: Repo-standard RCH cargo wrapper enforcing 1-slot admission, zero dev/test DWARF debug
# bloat, and a 23 h default queue wait (preventing the -j 2 / default-8-slot / 300s-timeout /
# RCH-E330 failures measured in docs/delivery/FW-79/FLEET.md). rch drops a build that reaches its wait limit, and the next
# attempt starts at the back of the queue. The former 1800 s lost every place on 2026-12-24, when waits took 3 to 12 hours.
# rch keeps a build for at most 24 h.
#
# Usage:
#   sh planning/tools/rch_cargo.sh test --locked -p fchem-elements
#   sh planning/tools/rch_cargo.sh clippy --locked --all-targets -- -D warnings
#
# Never falls back to local execution: uses `rch exec --require-remote -- cargo ...`.
# Leaves `.cargo/config.toml` untouched so BD-003.08 (§46.5) and M0 gate receipts remain valid.
set -eu

if [ "$#" -lt 1 ]; then
  echo "Usage: sh planning/tools/rch_cargo.sh <cargo-subcommand> [args...]" >&2
  exit 2
fi

subcmd=$1
shift 1

# Detect whether caller already supplied -j / --jobs before `--`.
has_jobs=0
for arg in "$@"; do
  case "$arg" in
    --) break ;;
    -j|--jobs|-j*|--jobs=*) has_jobs=1; break ;;
  esac
done

export RCH_BUILD_SLOTS="${RCH_BUILD_SLOTS:-1}"
export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-1}"
export CARGO_PROFILE_DEV_DEBUG="${CARGO_PROFILE_DEV_DEBUG:-0}"
export CARGO_PROFILE_TEST_DEBUG="${CARGO_PROFILE_TEST_DEBUG:-0}"
export RCH_DAEMON_WAIT_RESPONSE_TIMEOUT_SECS="${RCH_DAEMON_WAIT_RESPONSE_TIMEOUT_SECS:-82800}"

case "$subcmd" in
  test|clippy|check|build|run|doc|rustdoc|bench)
    if [ "$has_jobs" -eq 0 ]; then
      exec rch exec --require-remote -- cargo "$subcmd" -j "$CARGO_BUILD_JOBS" "$@"
    fi
    ;;
esac
exec rch exec --require-remote -- cargo "$subcmd" "$@"
