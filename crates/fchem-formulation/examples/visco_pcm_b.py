"""Run the illustrative PCM-loaded foam in plan §31.6 through both Rust examples."""

import argparse
import json
import subprocess
import sys
from fractions import Fraction
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
# Exact nominal pMDI command on 100 g polyols under PU-CONV-1 at index 90.
DOSE_G = "1434706003860957/31374455730100"
ROWS = [
    ("polyol_a", "70", "polyol"),
    ("polyol_b", "30", "polyol"),
    ("water", "1.8", "water"),
    ("deoa", "0.5", "crosslinker"),
    ("surfactant", "1", "surfactant"),
    ("catalysts", "0.3", "catalyst"),
    ("pmdi", DOSE_G, "isocyanate"),
]
CAPSULE_G = "15"


def grade(name, fixture_digest):
    # These digests stand for synthetic specification revisions in this example.
    return ["illustrative", name, "fixture-v1", fixture_digest, "T-QUARANTINE"]


def design_arguments():
    args = ["--basis", "pphp", "--reference", "polyol_a", "--reference", "polyol_b"]
    for index, (name, grams, role) in enumerate(ROWS, start=1):
        args += ["--slot", name, grams, role, "batch", "feed"]
        args += grade(name, f"{index:02x}" * 32)
    args += ["--pcm-slot", "mpcm", CAPSULE_G, "pcm-capsule", "batch", "feed", "0.80", "0.90"]
    args += ["grade", *grade("core", "cc" * 32), "grade", *grade("shell", "ee" * 32)]
    # A minimal illustrative whole-feed route, with declared time and pressure.
    return args + ["--whole-feed", "--foam", "feed", "60", "101325"]


def run_example(name, args):
    result = subprocess.run(
        ["cargo", "run", "--quiet", "--locked", "-p", "fchem-formulation",
         "--example", name, "--", *args],
        cwd=ROOT, stdout=subprocess.PIPE, text=True, check=False,
    )
    if result.returncode:
        sys.stdout.write(result.stdout)  # Preserve the Rust example's typed refusal.
        raise SystemExit(result.returncode)
    return result.stdout


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--specs", choices=("nominal", "ranged"), default="nominal",
                        help="illustrative polyol OH numbers and pMDI NCO percent")
    parser.add_argument("--retained-co2", nargs="+", default=["0"], metavar="FRACTION",
                        help="one exact retained fraction or its lower and upper bounds (default 0)")
    parser.add_argument("--point", nargs=2, metavar=("ESCAPED_CO2_G", "CAPSULE_CORE_SHARE"),
                        help="also evaluate this exact parameter point on the declared joint support")
    opts = parser.parse_args()
    if len(opts.retained_co2) not in (1, 2):
        parser.error("--retained-co2 takes one fraction or two interval endpoints")
    recipe = design_arguments()
    formulation_id = json.loads(run_example("design", recipe))["recipe"]["id"]
    args = [
        "--water-reaction", "exhaust-limiting-reagent", "--loss-model", "co2-only",
        "--retained-co2-fraction", opts.retained_co2[0], opts.retained_co2[-1],
        "illustrative", "declared fraction of generated CO2 retained in this example",
    ]
    if opts.point:
        args += ["--point", *opts.point]
    # Widening the grade specifications keeps the original commanded batch fixed.
    total = Fraction(CAPSULE_G) + sum(Fraction(grams) for _, grams, _ in ROWS)
    args += ["--bound-pu", "--expect-formulation", formulation_id, "--batch-g", str(total),
             "--index", "90", "--acid-convention", "exclude"]
    properties = [
        ("--oh", "polyol_a", "56", "54", "58"),
        ("--oh", "polyol_b", "170", "160", "180"),
        ("--nco", "pmdi", "31", "30.5", "31.5"),
    ]
    for flag, slot, nominal, lo, hi in properties:
        if opts.specs == "nominal":
            lo = hi = nominal
        args += [flag, slot, lo, hi, "illustrative", f"plan §31.6 {slot} {opts.specs}"]
    args += [
        "--active-h", "deoa", "5257/150", "5257/150", "illustrative", "105.14 g/mol with three sites",
        "--exclude", "surfactant", "no active hydrogen assumed",
        "--exclude", "catalysts", "no active hydrogen assumed",
        "--exclude", "mpcm", "capsule mass and core-shell partition conserved",
        "--residual-water-g", "0", "0", "illustrative", "dry except for commanded water",
        "--design", *recipe,
    ]
    sys.stdout.write(run_example("foam", args))


if __name__ == "__main__":
    main()
