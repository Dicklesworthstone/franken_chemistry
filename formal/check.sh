#!/bin/sh
# FW-59.01 gate for formal/: no sorry, admit or declared axiom; standard axioms only; a statement id per theorem.
# Usage: formal/check.sh [--planted FILE ...] [--log FILE]. The gate is check.py; this wrapper is its documented name.
exec python3 -IB "$(dirname "$0")/check.py" "$@"
