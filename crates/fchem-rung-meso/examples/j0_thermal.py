"""Run the illustrative §31.6 foam through the recipe-bound thermal diagnostic.

All default material properties, temperatures and specimen labels are illustrative.
An observed contact window is included only when the caller supplies its measured
time/source and both temperature domains. The foam DSC budget remains absent unless
the underlying command is separately supplied with a real core record.
"""

import argparse
import json
import runpy
import subprocess
import sys
from fractions import Fraction
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
FOAM_EXAMPLE = ROOT / "crates/fchem-formulation/examples/visco_pcm_b.py"


def run_example(package, name, arguments):
    result = subprocess.run(
        ["cargo", "run", "--quiet", "--locked", "-p", package,
         "--example", name, "--", *arguments],
        cwd=ROOT, stdout=subprocess.PIPE, text=True, check=False,
    )
    if result.returncode:
        sys.stdout.write(result.stdout)
        raise SystemExit(result.returncode)
    return result.stdout, json.loads(result.stdout)


def add_quantity(arguments, flag, values, source):
    arguments += [flag, values[0], values[-1], "illustrative", source]


def foam_arguments(fixture, recipe, formulation_id, options):
    args = [
        "--water-reaction", "exhaust-limiting-reagent", "--loss-model", "co2-only",
        "--retained-co2-fraction", options.retained_co2[0], options.retained_co2[-1],
        "illustrative", "declared generated CO2 retention in the thermal control",
        "--point", *options.article_point,
    ]
    total = Fraction(fixture["CAPSULE_G"]) + sum(
        Fraction(grams) for _, grams, _ in fixture["ROWS"]
    )
    args += [
        "--bound-pu", "--expect-formulation", formulation_id,
        "--batch-g", str(total), "--index", "90", "--acid-convention", "exclude",
    ]
    for flag, slot, nominal, lo, hi in [
        ("--oh", "polyol_a", "56", "54", "58"),
        ("--oh", "polyol_b", "170", "160", "180"),
        ("--nco", "pmdi", "31", "30.5", "31.5"),
    ]:
        if options.specs == "nominal":
            lo = hi = nominal
        args += [flag, slot, lo, hi, "illustrative", f"plan §31.6 {slot} {options.specs}"]
    return args + [
        "--active-h", "deoa", "5257/150", "5257/150", "illustrative",
        "105.14 g/mol with three active-H sites",
        "--exclude", "surfactant", "no active hydrogen assumed",
        "--exclude", "catalysts", "no active hydrogen assumed",
        "--exclude", "mpcm", "capsule mass and core-shell partition conserved",
        "--residual-water-g", "0", "0", "illustrative", "dry except for commanded water",
        "--design", *recipe,
    ]


def thermal_arguments(formulation_id, foam, options):
    args = [
        "--thermal-expect-formulation", formulation_id,
        "--article-point", *options.article_point,
        "--specimen", options.specimen,
        "--bulk-temperature-domain", *options.temperature_domain,
        "--counterface", options.counterface,
        "--counterface-temperature-domain", *options.temperature_domain,
    ]
    for flag, values, source in [
        ("--bulk-k", options.bulk_k, "illustrative effective BULK foam conductivity"),
        ("--bulk-rho", options.bulk_rho, "illustrative effective BULK foam density"),
        ("--bulk-cp", options.bulk_cp, "illustrative BULK sensible specific heat, excluding latent heat"),
        ("--counterface-k", ["0.5"], "illustrative constant-property counterface conductivity"),
        ("--counterface-rho", ["1000"], "illustrative counterface density"),
        ("--counterface-cp", ["4500"], "illustrative counterface sensible specific heat"),
        ("--foam-temperature-k", options.foam_temperature, "declared illustrative foam initial temperature"),
        ("--counterface-temperature-k", options.counterface_temperature,
         "declared illustrative counterface initial temperature"),
        ("--contact-time-s", options.time, "selected time in the ideal contact diagnostic"),
    ]:
        add_quantity(args, flag, values, source)
    if options.observed_contact_window:
        args += [
            "--observed-contact-window", *options.observed_contact_window,
            "--observed-foam-temperature-domain", *options.observed_foam_temperature_domain,
            "--observed-counterface-temperature-domain", *options.observed_counterface_temperature_domain,
        ]
    return args + ["--foam", *foam]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--specs", choices=("nominal", "ranged"), default="nominal")
    parser.add_argument(
        "--article-point", nargs=2, default=["4", "0.85"],
        metavar=("ESCAPED_CO2_G", "CORE_SHARE"),
        help="selected final composition; default 4 g escaped CO2 and 0.85 capsule core share",
    )
    for name, default, help_text in [
        ("retained-co2", "0", "fraction of generated CO2 retained; default 0"),
        ("bulk-k", "0.035", "illustrative effective bulk conductivity in W/(m K)"),
        ("bulk-rho", "50", "illustrative effective bulk density in kg/m^3"),
        ("bulk-cp", "1500", "illustrative sensible specific heat in J/(kg K)"),
        ("foam-temperature", "295.15", "illustrative foam initial temperature in K"),
        ("counterface-temperature", "307.15", "illustrative counterface initial temperature in K"),
        ("time", "1", "queried diagnostic time in seconds"),
    ]:
        parser.add_argument(f"--{name}", nargs="+", default=[default],
                            metavar="VALUE", help=f"{help_text}; one value or two bounds")
    parser.add_argument("--temperature-domain", nargs=2, default=["280", "320"],
                        metavar=("LOW_K", "HIGH_K"), help="declared constant-property validity for both bodies")
    parser.add_argument("--specimen", default="illustrative §31.6 final foam, selected article")
    parser.add_argument("--counterface", default="illustrative constant-property counterface")
    parser.add_argument("--observed-contact-window", nargs=3, metavar=("LOW_S", "HIGH_S", "SOURCE"),
                        help="optional caller-supplied measured window for these specimen declarations")
    parser.add_argument("--observed-foam-temperature-domain", nargs=2, metavar=("LOW_K", "HIGH_K"))
    parser.add_argument("--observed-counterface-temperature-domain", nargs=2, metavar=("LOW_K", "HIGH_K"))
    options = parser.parse_args()
    for name in ("retained_co2", "bulk_k", "bulk_rho", "bulk_cp", "foam_temperature",
                 "counterface_temperature", "time"):
        if len(getattr(options, name)) not in (1, 2):
            parser.error(f"--{name.replace('_', '-')} takes one value or two bounds")
    observed = [options.observed_contact_window, options.observed_foam_temperature_domain,
                options.observed_counterface_temperature_domain]
    if any(observed) and not all(observed):
        parser.error("an observed window requires its time/source and both observed temperature domains")

    fixture = runpy.run_path(str(FOAM_EXAMPLE))
    recipe = fixture["design_arguments"]()
    _, design = run_example("fchem-formulation", "design", recipe)
    formulation_id = design["recipe"]["id"]
    foam = foam_arguments(fixture, recipe, formulation_id, options)
    _, baseline = run_example("fchem-formulation", "foam", foam)
    # Check the chosen article against the actual Rust-computed joint support.
    support = baseline["composition"]["joint_support"]
    for selected, key in zip(options.article_point, ("escaped_co2_mass", "capsule_core_share")):
        bounds = support[key]
        if not Fraction(bounds["lo"]) <= Fraction(selected) <= Fraction(bounds["hi"]):
            raise RuntimeError(f"selected {key} lies outside the Rust foam support")
    args = thermal_arguments(formulation_id, foam, options)
    raw, result = run_example("fchem-rung-meso", "foam_thermal", args)
    if result["foam"] != baseline:
        raise RuntimeError("the nested foam result differs from the identical standalone foam command")
    sys.stdout.write(raw)


if __name__ == "__main__":
    main()
