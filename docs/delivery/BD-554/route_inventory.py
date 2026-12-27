"""Exact carrier allocations for the two archived commands. No phase or heat inference."""

import sys
from fractions import Fraction
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import clearing_trial as trial
import melt_window as mw
from thermal_estimates import DomainError, check, report

COMMAND_MG = {"A_menthol": 51412, "B_thymol": 35642, "A_carrier": 1588, "B_carrier": 11358}
ARMS = ("menthol_bed", "thymol_bed", "isolated")


def allocation(carrier_g, a, b):
    """a and b are fractions of the carrier alone. Return exact grams as rational strings."""
    check(all(type(v) in (int, Fraction) for v in (carrier_g, a, b)) and carrier_g > 0,
          "expected exact positive carrier inventory and rational fractions")
    weights = a, b, 1 - a - b
    check(min(weights) >= 0, "impossible carrier allocation", "Use a,b >= 0 with a+b <= 1.")
    return {
        "carrier_fraction": dict(zip(ARMS, map(str, weights), strict=True)),
        "carrier_g": {k: str(carrier_g * x) for k, x in zip(ARMS, weights, strict=True)},
    }


def inventory(custom=None, *, live=False):
    # issued() also checks the two on-disk commands before any optional reissue.
    split, pooled = trial.issued(COMMAND_MG, live=live)
    check(split["formulation_id"] == pooled["formulation_id"]
          and split["route"]["id"] != pooled["route"]["id"]
          and split["candidate_design_id"] != pooled["candidate_design_id"],
          "expected one formulation and two distinct routes and candidates")
    receipts = {}
    for mix, (name, record) in enumerate((("separate", split), ("mix", pooled))):
        masses, groups, slots = mw.mass_feed(record)
        check(len(groups) == 2 - mix and {k: v * 1000 for k, v in masses.items()} == COMMAND_MG,
              "wrong route, mass basis or compartment inventory")
        ids = {k: v["ingredient"]["id"] for k, v in slots.items()}
        check(ids["A_carrier"] == ids["B_carrier"] and len(set(ids.values())) == 3,
              "expected two solutes and one shared carrier")
        if mix:
            check(ids == receipts["separate"]["ingredient_ids"], "ingredient substitution")
        receipts[name] = {
            "ingredient_ids": ids, "candidate_design_id": record["candidate_design_id"],
            "route_id": record["route"]["id"], "input": record["input"],
        }
    carrier = masses["A_carrier"] + masses["B_carrier"]
    result = report(
        scope="archived commands and hypothetical allocations only",
        reports_sha256=trial.ISSUED, formulation_id=split["formulation_id"], issued=receipts,
        active_fill_g=str(sum(masses.values())), menthol_g=str(masses["A_menthol"]),
        thymol_g=str(masses["B_thymol"]), total_carrier_g=str(carrier),
        issued_split=allocation(carrier, masses["A_carrier"] / carrier, masses["B_carrier"] / carrier),
        hypothetical={
            "all_M": allocation(carrier, 1, 0), "all_T": allocation(carrier, 0, 1),
            "isolated": allocation(carrier, 0, 0),
            **({"custom": allocation(carrier, *custom)} if custom is not None else {}),
        },
    )
    if live:
        result["reissue"] = dict(wasm_sha256=trial.ENGINE, matched_reports=2,
                                 scope="The two original commands only. No whole-engine qualification.")
    return result


def main():
    args = sys.argv[1:]
    live = args[:1] == ["--live-wasm"]
    if live:
        args = args[1:]
    check(len(args) in (0, 2) and "--live-wasm" not in args, "expected zero or two carrier fractions",
          "Pass [--live-wasm] [a b], e.g. --live-wasm 1/3 1/6.")
    try:
        custom = tuple(map(mw.rational, args)) if args else None
    except (ValueError, ZeroDivisionError) as exc:
        raise DomainError("invalid carrier fraction", "Pass two rational numbers such as 1/3 1/6.") from exc
    return inventory(custom, live=live)


if __name__ == "__main__":
    trial.run(main)
