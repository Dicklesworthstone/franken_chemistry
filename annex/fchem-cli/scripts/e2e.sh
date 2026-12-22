#!/bin/sh
# FW-76.07. Keep --bin and --out relative to the caller, even outside the checkout.
set -eu
here=$(CDPATH= cd -P -- "$(dirname -- "$0")" && pwd -P) || exit 1
exec python3 -IB "$here/../../../planning/tools/fchem_e2e.py" "$@"
