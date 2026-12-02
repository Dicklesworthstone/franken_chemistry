#!/usr/bin/env python3
"""Run the illustrative two-size PCM recharge control from plan §16.8.

This fixture is not a material card, measured recharge result or product prediction.
The Rust command retains the source, support and thermal-ratio declarations.
"""

import argparse
import json
import subprocess
import sys


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--time", default="600", help="isothermal hold in seconds (0..30000)")
    parser.add_argument("--surface", action="store_true", help="use surface instead of volume scaling")
    parser.add_argument("--growth-seconds", help="optional linear growth duration after nucleation")
    options = parser.parse_args()
    args = ["cargo", "run", "--quiet", "--locked", "-p", "fchem-rung-meso", "--example", "recharge", "--"]

    def sourced(flag, lo, hi, source):
        args.extend([flag, lo, hi, "illustrative", source])

    for name, radius in [("large", "0.000005"), ("small", "0.000001")]:
        args.extend(["--class", name, "1/2", radius, radius, "illustrative", "synthetic size class", "same core and shell; no nucleant", "0"])
    args.extend(["--reference-radius-m", "0.000005"])
    sourced("--volume-rate", "0" if options.surface else "1/60", "0" if options.surface else "1/60", "synthetic rate at 5 micrometers")
    sourced("--surface-rate", "1/60" if options.surface else "0", "1/60" if options.surface else "0", "synthetic rate at 5 micrometers")
    sourced("--nucleant-rate", "0", "0", "synthetic absent nucleant contribution")
    args.extend(["--rate-temperature-domain", "294", "296", "--rate-radius-domain", "0.000001", "0.000005"])
    if options.growth_seconds is None:
        args.extend(["--growth", "instantaneous"])
    else:
        args.extend(["--growth", "linear", options.growth_seconds, options.growth_seconds, "illustrative", "synthetic finite growth", "294", "296"])
    args.extend(["--driving-temperature", "core", "--thermal-temperature-domain", "294", "296", "--thermal-hold-domain", "0", "30000"])
    sourced("--feedback-ratio", "0.001", "0.002", "illustrative low-loading latent feedback")
    sourced("--relaxation-ratio", "0.001", "0.002", "illustrative fast core shell matrix equilibration")
    args.extend(["--thermal-limits", "0.01", "0.01", "illustrative small-ratio tolerances, not admission"])
    sourced("--temperature-k", "295", "295", "synthetic isothermal hold")
    sourced("--time-s", options.time, options.time, "selected illustrative hold")
    sourced("--latent-capacity-j", "1000", "1000", "synthetic initial latent capacity")
    completed = subprocess.run(args, text=True, capture_output=True, check=False)
    if completed.stderr:
        print(completed.stderr, end="", file=sys.stderr)
    if completed.stdout:
        record = json.loads(completed.stdout)
        print(json.dumps(record, indent=2, ensure_ascii=False))
    raise SystemExit(completed.returncode)


if __name__ == "__main__":
    main()
