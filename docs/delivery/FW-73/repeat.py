"""Does the rival foam still absorb more heat on a second 30-minute contact?

    repeat.py 26.19 113.4 --shifts 2 2 --shifts 4 2

Each pair gives assumed supercooling in kelvin (rival first, reference second).
Both uses share the same foam. The 22 °C rest starts where the first use ends.
Requires NumPy and SciPy. See README.md for assumptions and limitations.
"""
import argparse
import json
import runpy
import sys
import tomllib
from fractions import Fraction as F
from functools import cache
from math import isfinite
from pathlib import Path

HERE = Path(__file__).resolve().parent
chart = runpy.run_path(str(HERE / "decision.py"))
MAX_PAIRS = 8
BALANCE_J_M2 = 0.001
NEXT = ("On each lot, measure heat flux and temperature through the first contact, the rest and the repeat "
        "at the same compression. Check the freezing branch and time to crystallize during the rest.")


class BudgetError(ValueError):
    pass


def parse(argv):
    p = chart["Parser"](description=__doc__, allow_abbrev=False, formatter_class=argparse.RawDescriptionHelpFormatter)
    number = chart["number"]
    p.add_argument("melting_C", type=number, help="rival melting midpoint, 18–38 °C")
    p.add_argument("fusion_J_g", type=number, help="rival heat of fusion, 50–250 J/g of PCM")
    p.add_argument("--shifts", type=number, nargs=2, metavar=("RIVAL_K", "REFERENCE_K"), action="append",
                   required=True, help="one pair of 0–8 K shifts per case, up to eight separate cases")
    p.add_argument("--rest-minutes", type=number, help="whole minutes at 22 °C, 1–1440 (default 480)")
    p.add_argument("--meter", type=number, nargs=5, metavar=("G_LOW", "G_HIGH", "Z_LOW", "Z_HIGH", "ERROR"),
                   help="plan a repeat comparison with one gain, one unloaded zero in W/m² and "
                        "absolute indication error per stage and foam in J/m²")
    for stage in ("first", "rest"):
        p.add_argument(f"--{stage}-j-m2", nargs=2, metavar=("RIVAL", "REFERENCE"),
                       type=lambda value: None if value == "-" else number(value),
                       help="with --meter, signed indicated totals into foam for the whole stage, - for missing")
    p.add_argument("--trace", metavar="FILE", help="paired interval means over first contact and rest, or -")
    p.add_argument("--check-repeat", nargs=2, metavar=("SAVED", "SECOND"),
                   help="with --trace, replay its saved JSON before testing the second-contact record")
    p.add_argument("--json", action="store_true", help="include stage balances and both numerical grids")
    for flag in ("--rest-minutes", "--json", "--meter", "--first-j-m2", "--rest-j-m2", "--trace", "--check-repeat"):
        if sum(a.partition("=")[0] == flag for a in argv) > 1:
            raise ValueError(f"provide {flag} only once")
    args = p.parse_args(argv)
    if not (18 <= args.melting_C <= 38 and 50 <= args.fusion_J_g <= 250):
        raise ValueError("use 18–38 °C and 50–250 J/g of PCM")
    if len(args.shifts) > MAX_PAIRS:
        raise BudgetError(f"at most {MAX_PAIRS} paired cases per comparison")
    if any(not 0 <= x <= 8 for pair in args.shifts for x in pair):
        raise ValueError("each supercooling shift must be 0–8 K")
    if len({tuple(pair) for pair in args.shifts}) != len(args.shifts):
        raise ValueError("provide each pair of shifts only once")
    if args.rest_minutes is not None and not (1 <= args.rest_minutes <= 1440 and args.rest_minutes.denominator == 1):
        raise ValueError("give a whole number of rest minutes from 1 to 1440")
    if args.meter is not None:
        low, high, z0, z1, error = args.meter
        if not (0 < low <= high and z0 <= z1 and error >= 0):
            raise ValueError("give ordered positive gains, ordered zero bounds and a nonnegative heat error")
    for pair in (args.first_j_m2, args.rest_j_m2):
        if pair is not None and (args.meter is None or pair == [None, None]):
            raise ValueError("supply --meter and at least one signed total in each requested pair")
    if args.trace is not None and any(v is not None for v in (args.meter, args.first_j_m2, args.rest_j_m2)):
        raise ValueError("--trace supplies its own calibration and both signed records")
    if args.check_repeat is not None:
        if args.trace is None:
            raise ValueError("--check-repeat requires --trace and the original simulation settings")
        if [args.trace, *args.check_repeat].count("-") > 1:
            raise ValueError("only one input may use standard input")
    return args


def stage(slab, layer, previous, temperature, resistance, times, step):
    """Only the boundary and its heat counter change. Pass the full fields across both reversals."""
    col = slab["Column"]([dict(layer, resistance_before=resistance)], None)
    if previous is not None:
        col.carry(previous, ["foam"])
        for field in ("t", "q", "energy"):
            if not (getattr(col, field) == getattr(previous, field)).all():
                raise ValueError(f"state transfer changed {field}")
    run = slab["drive"](col, [[t, temperature, temperature] for t in times], step)
    if run["colour"] != "Estimated" or run["grants"] or run["admitted"] or not run["rear_insulated"]:
        raise ValueError("unexpected slab scope or boundary")
    at = {r["time_s"]: r["layers"]["foam"] for r in run["history"]}
    if any(not abs(p["residual_J_m2"]) <= BALANCE_J_M2 for p in at.values()):
        raise ValueError("stage heat balance unresolved")
    return col, at


def history(model, s, rest_s, tm, fusion, shift, refine):
    room = s["recharge.room_C"]
    cells = 100 * refine
    layer = model["layer"](s, tm, fusion, room, shift, cells)
    contact = (s["contact.temperature_C"] + model["C"], s["contact.resistance_m2K_W"],
               model["knots"]([60, 1800], refine), 120)
    cooling = (room + model["C"], s["recharge.surface_resistance_m2K_W"], [0, rest_s], 60 / refine)
    slab = model["slab"]
    first, a = stage(slab, layer, None, *contact)
    held, b = stage(slab, layer, first, *cooling)
    _, c = stage(slab, layer, held, *contact)
    loaded = a[1800]["inventory_J_m2"]
    released = loaded - b[rest_s]["inventory_J_m2"]
    capacity = a[1800]["full_transition_J_m2"]
    if not abs(released + b[rest_s]["transition_J_m2"]) <= BALANCE_J_M2:
        raise ValueError("rest inventory disagrees with the transition heat")
    # The net release need not equal the gain on contact. The initial warming branch can already be molten.
    return {
        "initial_inventory_J_m2": a[0]["inventory_J_m2"],
        "first_60s": a[60], "first_1800s": a[1800], "after_rest": b[rest_s],
        "released_J_m2": released,
        "released_fraction_of_unloading_inventory": released / loaded if loaded > BALANCE_J_M2 else None,
        "released_fraction_of_full_capacity": released / capacity,
        "repeat_60s": c[60], "repeat_1800s": c[1800],
    }


def leader(deltas):
    """Agreement on the two meshes, never an enclosure or a claim about a continuous range."""
    lo, hi = min(deltas), max(deltas)
    # Withhold a direction if one observed refinement change or the two balance tolerances can erase it.
    margin = max(hi - lo, 2 * BALANCE_J_M2 / 1000)
    return "rival" if lo > margin else "reference" if hi < -margin else "unresolved"


@cache
def rest_meter():
    return runpy.run_path(str(HERE / "rest_meter.py"))


@cache
def trace_reader():
    return runpy.run_path(str(HERE / "repeat_trace.py"))


def compare(args):
    raw = tomllib.loads(chart["checked"](HERE / "scenario.toml", chart["SCENARIO"]))
    model = runpy.run_path(str(HERE / "accuracy.py"))
    s = model["flatten"](raw)
    rest_s = 60 * int(args.rest_minutes) if args.rest_minutes is not None else s["recharge.duration_s"]
    prepared = None
    if args.trace is not None:
        trace = trace_reader()
        saved = None
        if args.check_repeat is not None and args.check_repeat[0] != "-":
            saved = trace["saved_answer"](args.check_repeat[0])
        trace_raw = trace["read"](args.trace, trace["plate"]["LIMIT"])
        prepared = trace["early"](trace_raw, args, s, rest_s)
    rival = (float(args.melting_C), float(args.fusion_J_g))
    reference = (s["reference_candidate.melting_point_C"], s["reference_candidate.fusion_heat_J_g"])

    @cache
    def solve(material, shift, refine):
        return history(model, s, rest_s, *material, shift, refine)

    keys = ("first_60s", "first_1800s", "repeat_60s", "repeat_1800s")
    cases = []
    for pair in args.shifts:
        r, ref = map(float, pair)
        grids = []
        for refine in (1, 2):
            a, b = solve(rival, r, refine), solve(reference, ref, refine)
            delta = {k: (a[k]["front_J_m2"] - b[k]["front_J_m2"]) / 1000 for k in keys}
            if not all(map(isfinite, delta.values())):
                raise ValueError("nonfinite heat difference")
            grids.append({"cells": 100 * refine, "rival": a, "reference": b, "difference_kJ_m2": delta})
        winners = {k: leader([g["difference_kJ_m2"][k] for g in grids]) for k in keys}
        cases.append({"rival_shift_K": r, "reference_shift_K": ref, "grids": grids, "leader": winners})

    def consensus(key):
        choices = {case["leader"][key] for case in cases}
        return choices.pop() if len(choices) == 1 else "unresolved"

    result = {
        "colour": "Estimated", "admitted": False, "grants": [],
        "scope": ("FW-73 fixed layer, published inputs and assumed properties. Hypothetical paired shifts only. "
                  "Both grids must agree beyond their observed difference and the heat balance tolerance. "
                  "This tests numerical sensitivity only. No kinetics, comfort prediction or product approval."),
        "scenario_sha256": chart["SCENARIO"],
        "balance_tolerance_J_m2": BALANCE_J_M2,
        "difference_basis": "Rival minus reference, cumulative heat entering the front since each contact began.",
        "release_basis": ("Unloading inventory less inventory after rest. Negative means further melting. "
                          "An unloading inventory at or below the balance tolerance has no resolved ratio."),
        "protocol": {"initial_branch": "warming", "room_C": s["recharge.room_C"], "rest_s": rest_s,
                     "contact_C": s["contact.temperature_C"], "contact_s": 1800, "rear": s["contact.rear"],
                     "contact_resistance_m2K_W": s["contact.resistance_m2K_W"],
                     "rest_resistance_m2K_W": s["recharge.surface_resistance_m2K_W"],
                     "foam": raw["foam"], "law": "linear melt and shifted freeze, rate-independent scanning"},
        "rival": {"melting_C": rival[0], "fusion_J_g": rival[1]},
        "reference": {"melting_C": reference[0], "fusion_J_g": reference[1]},
        "leader_across_cases": {k: consensus(k) for k in keys},
        "product_verdict": "Indeterminate", "product_threshold": "ThresholdUnset (OPEN-OWN-11)",
        "next_measurement": NEXT, "cases": cases,
    }
    if prepared is not None:
        result["rest_meter"] = rest_meter()["assess"](result, *prepared[1:])
        result["trace"] = trace["predict"](result, prepared, rest_meter())
        if args.check_repeat is not None:
            if saved is None:
                saved = trace["saved_answer"]("-")
            result["repeat_check"] = trace["against"](result, prepared, rest_meter(), saved, args.check_repeat[1],
                                                     encode(result).encode("utf-8"))
    elif args.meter is not None:
        result["rest_meter"] = rest_meter()["assess"](result, args.meter, args.first_j_m2, args.rest_j_m2)
    return result


def summary(report):
    p = report["protocol"]
    def title(x):
        return f"{x['melting_C']:.12g} °C, {x['fusion_J_g']:.12g} J/g"

    lines = [
        f"Estimated heat uptake · rival ({title(report['rival'])}) minus reference ({title(report['reference'])})",
        f"Two 30 min contacts at {p['contact_C']:g} °C with {p['rest_s']//60} min at {p['room_C']:g} °C between them.",
        "Differences in kJ/m² on 100 and 200 cells. Positive means the rival absorbed more.",
    ]
    for case in report["cases"]:
        lines.append(f"\nAssumed supercooling  ·  rival {case['rival_shift_K']:.12g} K, reference {case['reference_shift_K']:.12g} K")
        for k, label in (("first_60s", "First   1 min"), ("first_1800s", "First  30 min"),
                         ("repeat_60s", "Repeat  1 min"), ("repeat_1800s", "Repeat 30 min")):
            values = "  ".join(f"{g['difference_kJ_m2'][k]:+10.5g}" for g in case["grids"])
            lines.append(f"{label}  {values}    {case['leader'][k]}")
        for who in ("rival", "reference"):
            fine = case["grids"][-1][who]
            fraction = fine["released_fraction_of_unloading_inventory"]
            amount = fine["released_J_m2"]
            if abs(amount) <= BALANCE_J_M2:
                lines.append(f"{who.capitalize()} had no resolved net transition heat during rest on 200 cells.")
                continue
            verb = "released" if amount > 0 else "stored"
            share = f"{abs(fraction):.1%}" if fraction is not None else "undefined share"
            full = abs(fine["released_fraction_of_full_capacity"])
            lines.append(f"{who.capitalize()} {verb} {abs(amount)/1000:.4g} kJ/m² of transition heat during rest "
                         f"({share} of unloading inventory, {full:.1%} of capacity on 200 cells).")
    wins = report["leader_across_cases"]
    lines += ["", f"Across the listed cases at 30 min  ·  first {wins['first_1800s']}, repeat {wins['repeat_1800s']}.",
              "A lead must clear both the grid change and the heat balance tolerance on both grids.",
              "Assumed FW-73 layer and rate-independent freezing. Product threshold unset. No admission or grants.", NEXT]
    if "rest_meter" in report:
        lines.extend(rest_meter()["display"](report["rest_meter"]))
    if "trace" in report:
        lines.extend(trace_reader()["display"](report))
    return "\n".join(lines)


def exact(value):
    if isinstance(value, F):
        return str(value)
    raise TypeError(f"unexpected output type {type(value).__name__}")


def encode(result):
    return json.dumps(result, allow_nan=False, ensure_ascii=False, indent=2, default=exact)


def main(argv):
    try:
        args = parse(argv)
        result = compare(args)
        print(encode(result) if args.json else summary(result))
    except (ArithmeticError, ImportError, OSError, RuntimeError, ValueError) as error:
        budget = isinstance(error, BudgetError)
        step = (f"Limit the comparison to {MAX_PAIRS} paired cases." if budget else
                "Check --help, NumPy, SciPy and the pinned scenario. " + NEXT)
        code = "FCHEM-RUNG-BUDGET" if budget else "FCHEM-RUNG-OUT-OF-DOMAIN"
        if hasattr(error, "code"):
            code, step = error.code, trace_reader()["GUIDE"]
        print(json.dumps({"refusal": code,
                          "reason": str(error), "admitted": False, "grants": [], "next_step": step}, ensure_ascii=False))
        return 2
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
