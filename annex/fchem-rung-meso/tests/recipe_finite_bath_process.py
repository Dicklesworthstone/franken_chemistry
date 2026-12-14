#!/usr/bin/env python3
"""Exercise the real recipe command against analytic finite-receiver controls.

Usage: python3 recipe_finite_bath_process.py /path/to/recipe_coupled_recharge
All supplied observations and material declarations are synthetic API fixtures.
"""
import json
import math
from pathlib import Path
import subprocess
import sys


ROOT = Path(__file__).resolve().parents[3]
SOURCE = 'SYNTHETIC receiver "quoted" \\ source\nwith μ and --foam'


def arguments():
    args = json.loads((ROOT / "docs/examples/recipe_coupled_recharge_args.json").read_text())
    recipe = args.index("--recipe") + 1
    args[recipe] = str(ROOT / args[recipe])
    while "--stage" in args:
        i = args.index("--stage")
        del args[i:i + 14]
    i = args.index("--controls")
    args[i + 3:i + 5] = ["0.0001", "0.0001"]
    receiver = [
        "--bath-capacity-j-k", "500", "500", "illustrative", SOURCE,
        "--bath-initial-temperature-k", "290", "290", "illustrative", "SYNTHETIC receiver charge",
        "--bath-temperature-domain", "280", "320",
        "--bath-assumption", "SYNTHETIC retained mixed receiver",
        "--contact-stage", "first", "20", "20", "illustrative", "SYNTHETIC first contact",
        "1", "1", "illustrative", "SYNTHETIC conductance",
        "--contact-stage", "next", "30", "30", "illustrative", "SYNTHETIC second contact",
        "0.5", "0.5", "illustrative", "SYNTHETIC changed conductance",
    ]
    return receiver + args


def reject_constant(value):
    raise AssertionError("non-finite JSON constant: " + value)


def unique_object(pairs):
    result = {}
    for key, value in pairs:
        assert key not in result, "duplicate JSON key: " + key
        result[key] = value
    return result


def invoke(binary, args, stdin=None, code=0):
    process = subprocess.run(
        [binary, *args], input=stdin, text=True, capture_output=True, timeout=60, cwd=ROOT,
    )
    assert process.returncode == code, (process.returncode, process.stdout, process.stderr)
    assert len(process.stdout.splitlines()) == 1, process.stdout
    report = json.loads(
        process.stdout, parse_constant=reject_constant, object_pairs_hook=unique_object,
    )
    if code:
        assert report["schema"] == "fchem.refusal.v1"
        assert "stage_means" not in report and "final_next_melt_capacity" not in report
    elif args != ["--help"]:
        assert report["model_status"] == "Estimated" and report["admitted"] is False
        assert report["grants"] == []
    return report


def zero_exotherm(args):
    args = args.copy()
    i = args.index("--crystallization-dsc")
    args[i + 2:i + 4] = ["0", "0"]
    i = args.index("--physical-point")
    args[i + 3] = "0"
    i = args.index("--bath-initial-temperature-k")
    args[i + 1:i + 3] = ["295", "295"]
    return args


def row(source, scale, capsule="10", crystal="0", sensible="10"):
    result = [
        "--balance-point", scale, "0", "50", "0.85", crystal, sensible, source,
    ]
    for name in ["polyol_a", "polyol_b", "water", "deoa", "surfactant", "catalysts", "mpcm", "pmdi"]:
        result += ["--feed-reading", name, capsule if name == "mpcm" else "10"]
    return result


def weighed(args, selection):
    recipe = args[args.index("--recipe") + 1]
    args = args[:args.index("--foam")]
    i = args.index("--physical-point")
    del args[i:i + 6]
    args += selection + ["--weighed-article", recipe, "-"]
    record = (ROOT / "docs/examples/recipe_coupled_weighing.toml").read_text().split("[pu]")[0]
    record += (
        '\n[article.partial_retention.water]\nfraction = "1/2"\n'
        'source = "SYNTHETIC separate water retention"\n'
    )
    return args, record


def growth(rate, duration, time):
    if time <= duration:
        return (time + math.expm1(-rate * time) / rate) / duration
    return 1 - math.exp(-rate * (time - duration)) * -math.expm1(-rate * duration) / (rate * duration)


def recovered(time):
    return 0.25 * growth(1 / 60, 90, time) + 0.75 * growth(1 / 7500, 120, time)


def close(actual, expected, tolerance=1e-8):
    assert abs(actual - expected) < tolerance, (actual, expected, tolerance)


def main():
    assert len(sys.argv) == 2, "supply the compiled recipe_coupled_recharge example path"
    binary = str(Path(sys.argv[1]).resolve())
    args = zero_exotherm(arguments())
    report = invoke(binary, args)
    assert report["schema"] == "fchem.recipe-finite-bath-recharge.v1"
    finite = report["finite_bath"]
    assert finite["schema"] == "fchem.finite-bath-recharge.v1"
    assert finite["bath"]["heat_capacity"]["source"] == SOURCE
    assert report["selected_realization"]["core_mass_g"] == "51/4"
    assert report["thermal_inventory"]["crystallization_energy"]["quantity"]["lo"] == "0"
    for trace, capacity, time in zip(finite["coupled"]["stages"], report["stage_capacities"], [20, 50]):
        assert trace["specimen"]["temperature_k"] == trace["bath_temperature_k"] == 295
        assert trace["specimen"]["released_crystallization_energy_j"] == 0
        expected = recovered(time)
        close(capacity["next_melt_capacity"]["available_total"]["lo"], 2295 * expected)
        close(capacity["next_melt_capacity"]["available_total"]["hi"], 2422.5 * expected)

    # The closed form uses the measured article's 75 g times 10 J/(g K),
    # never the programmed feed mass or the initial capsule stream's mass.
    inactive = arguments()
    for i, flag in enumerate(inactive):
        if flag == "--volume-rate":
            inactive[i + 2:i + 4] = ["0", "0"]
    inactive, record = weighed(inactive, row("SYNTHETIC one complete weighing", "1.5", crystal="100"))
    measured = invoke(binary, inactive, record)
    assert measured["schema"] == "fchem.weighed-article-finite-bath-recharge.v1"
    assert measured["selected_realization"]["article_mass_g"] == "75"
    assert measured["selected_inventory"]["sensible_capacity"]["quantity"]["lo"] == "750"
    assert measured["composition"]["partial_retention"][0]["source"] == "SYNTHETIC separate water retention"
    for stage, exposure in zip(measured["finite_bath"]["coupled"]["stages"], [20, 35]):
        decay = math.exp(-(1 / 750 + 1 / 500) * exposure)
        close(stage["specimen"]["temperature_k"], 293 + 2 * decay)
        close(stage["bath_temperature_k"], 293 - 3 * decay)
        close(stage["specimen"]["sensible_energy_change_j"] + stage["bath_sensible_energy_change_j"], 0)
        assert stage["specimen"]["remaining_crystallization_energy_j"] == 1275

    # Average complete trajectories after each article's own normalization.
    # The second article has a different capsule reading and finished mass.
    selection = (
        ["--empirical", "SYNTHETIC finite sample", "--count", "1"]
        + row("a", "1")
        + ["--count", "3"]
        + row("b", "1.5", capsule="11", sensible="8")
    )
    counted_args, record = weighed(zero_exotherm(arguments()), selection)
    counted = invoke(binary, counted_args, record)
    assert counted["schema"] == "fchem.counted-article-finite-bath-recharge.v1"
    assert counted["count"] == 4 and counted["distinct"] == 2
    assert "not pooled" in counted["receiver_scope"]
    for stage, time in zip(counted["stage_means"], [20, 50]):
        fraction = recovered(time)
        mean_core = (8.5 + 3 * 14.025) / 4
        mean_core_fraction = (0.17 + 3 * 0.187) / 4
        close(stage["available_total"]["lo"], 180 * mean_core * fraction)
        close(stage["available_total"]["hi"], 200 * mean_core * fraction)
        close(stage["available_per_final_mass"]["lo"], 180 * mean_core_fraction * fraction)
        close(stage["available_per_final_mass"]["hi"], 200 * mean_core_fraction * fraction)
        assert abs(stage["available_per_final_mass"]["lo"] - stage["available_total"]["lo"] / 68.75) > 1e-4
        assert stage["receiver_temperature"]["lo"] <= 295 <= stage["receiver_temperature"]["hi"]
        assert stage["receiver_sensible_energy_change"]["lo"] == stage["receiver_sensible_energy_change"]["hi"] == 0
    limited = counted_args.copy()
    limited[limited.index("--controls") + 6] = str(counted["work_evaluations"] - 1)
    invoke(binary, limited, record, code=2)

    mixed = args.copy()
    mixed[:0] = [
        "--stage", "invalid", "1", "1", "illustrative", "duration",
        "295", "295", "illustrative", "fixed bath", "1", "1", "illustrative", "conductance",
    ]
    invoke(binary, mixed, code=2)
    help_report = invoke(binary, ["--help"])
    assert any("--contact-stage" in flag for flag in help_report["options"])
    print("PASS recipe finite receiver: strict JSON, original supports, independent growth and exchange, weighed stdin, counted normalization and shared budget")


if __name__ == "__main__":
    main()
