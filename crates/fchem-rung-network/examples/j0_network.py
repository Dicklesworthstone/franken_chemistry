"""Run the plan's illustrative J0-network precursor through the Rust commands."""

import argparse
import json
import subprocess
import sys
from fractions import Fraction
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
# The ideal-network control uses a synthetic B2 grade with EW 111.1 g/eq.
# Its index-105 dose includes the 0.06 g water's two NCO equivalents per molecule.
ACTIVE_H_EQ = (
    Fraction(70 * 112, 56105)
    + Fraction(10 * 330, 56105)
    + Fraction("0.06") / Fraction("9.0075")
)
NCO_EQ = ACTIVE_H_EQ * Fraction("1.05")
ISOCYANATE_G = NCO_EQ * Fraction("111.1")
NCO_PERCENT = Fraction("4201.7") / Fraction("111.1")
BATCH_G = Fraction("120.11") + ISOCYANATE_G


def design_arguments(functionality):
    rows = [
        ("diol", "70", "polyol"),
        ("triol", "10", "crosslinker"),
        ("solvent", "40", "solvent"),
        ("catalyst", "0.05", "catalyst"),
        ("water", "0.06", "water"),
        ("isocyanate", str(ISOCYANATE_G), "isocyanate"),
    ]
    args = ["--basis", "mass"]
    for index, (name, grams, role) in enumerate(rows, start=1):
        grade = f"synthetic-B{functionality}-EW111.1" if name == "isocyanate" else name
        # These document digests identify synthetic controls within this example.
        args += [
            "--slot", name, grams, role, "feed", "mix",
            "illustrative", grade, "fixture-v1", f"{index:02x}" * 32, "T-QUARANTINE",
        ]
    # The route records an illustrative mixing command. Conversion is supplied separately.
    return args + ["--whole-feed", "--mix", "feed", "60", "300"]


def network_arguments(formulation_id, recipe, conversion, point, functionality, scission=None):
    args = [
        "--conversion", conversion[0], conversion[-1], "illustrative",
        "declared active-H conversion in the ideal J0-network control",
        "--functionality", "diol", "2", "illustrative diol functionality",
        "--functionality", "triol", "3", "illustrative triol functionality",
        "--functionality", "isocyanate", str(functionality),
        f"hypothetical B{functionality} population with fixed EW111.1 g/eq",
        "--water-network", "bifunctional-linker",
    ]
    if point is not None:
        args += ["--point-conversion", point]
    if scission is not None:
        args += [
            "--scission", scission[0], scission[-1], "illustrative",
            "declared fraction of initially formed A-B bonds cleaved",
            "--scission-model", "uniform-independent-ab",
        ]
    args += [
        "--bound-pu", "--expect-formulation", formulation_id,
        "--batch-g", str(BATCH_G), "--index", "105", "--acid-convention", "exclude",
        "--oh", "diol", "112", "112", "illustrative", "plan 31.5 nominal diol OH number",
        "--oh", "triol", "330", "330", "illustrative", "plan 31.5 nominal triol OH number",
        "--nco", "isocyanate", str(NCO_PERCENT), str(NCO_PERCENT),
        "illustrative", "ideal-network control EW111.1 under PU-CONV-1",
        "--exclude", "solvent", "excluded from participating precursor inventory",
        "--exclude", "catalyst", "no reactive sites declared in this control",
        "--residual-water-g", "0", "0", "illustrative",
        "all participating water is in the commanded water slot",
        "--design", *recipe,
    ]
    return args


def run_example(package, name, arguments):
    result = subprocess.run(
        [
            "cargo", "run", "--quiet", "--locked", "-p", package,
            "--example", name, "--", *arguments,
        ],
        cwd=ROOT,
        stdout=subprocess.PIPE,
        text=True,
        check=False,
    )
    if result.returncode:
        sys.stdout.write(result.stdout)
        raise SystemExit(result.returncode)
    return result.stdout


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--conversion", nargs="+", default=["0.95"], metavar="FRACTION",
        help="one exact active-H conversion or its lower and upper bounds",
    )
    parser.add_argument(
        "--point", metavar="FRACTION",
        help="also solve one conversion within the declared support",
    )
    parser.add_argument(
        "--isocyanate-functionality", type=int, choices=(2, 3), default=2,
        help="hypothetical B functionality at fixed EW111.1 and group count",
    )
    parser.add_argument(
        "--scission", nargs="+", metavar="FRACTION",
        help="one bond-loss fraction or its bounds; assumes uniform independent loss of formed A-B bonds",
    )
    options = parser.parse_args()
    if len(options.conversion) not in (1, 2):
        parser.error("--conversion takes one value or two interval endpoints")
    if options.scission is not None and len(options.scission) not in (1, 2):
        parser.error("--scission takes one value or two interval endpoints")
    recipe = design_arguments(options.isocyanate_functionality)
    design = json.loads(run_example("fchem-formulation", "design", recipe))
    arguments = network_arguments(
        design["recipe"]["id"], recipe, options.conversion,
        options.point, options.isocyanate_functionality, options.scission,
    )
    sys.stdout.write(run_example("fchem-rung-network", "network", arguments))


if __name__ == "__main__":
    main()
