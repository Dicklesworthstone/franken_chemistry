#!/bin/bash
# From the repository root. Pass --check to inspect the commands without starting a build.
set -eu
cd -- "$(dirname -- "$0")" || exit 1
exec python3 -IB planning/tools/fchem_session.py "$@"
