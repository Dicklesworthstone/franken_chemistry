"""FW-73.01. Which errors could change this choice on the refined Estimated grid?

Use 'contact 26.19 113.4 --errors 0.2 2' or 'recharge 27.10 100 --supercooling 4'.
Axis limits locate the nominal crossing. Only the box includes input errors and the
observed discrepancy against a finer slab calculation. This is not a physical bound.
"""
import argparse
import hashlib
import json
import re
import sys
import tomllib
from bisect import bisect_left, bisect_right
from copy import deepcopy
from fractions import Fraction as F
from functools import lru_cache
from itertools import product
from math import ceil
from pathlib import Path

HERE = Path(__file__).resolve().parent
RESULT = "aa95a41435d674a4cbbe511e6db6ec5a6e6552d75c96e49a2fc9b37166765bf5"
TABLE = HERE.parent / "FW-77" / "touch_grid.json"
TABLE_SHA256 = "2c35cc5d9e62a0f7f32b4d3b05b98ad94dee7f999a618d1cfc87e64af0a40d82"
SCENARIO = "9fb6c9dcd7bb0b6fb85e4ce5240dc553e94295210b94e028ad512ac1394a7c1d"


def checked(path, digest):
    data = path.read_bytes()
    if hashlib.sha256(data).hexdigest() != digest:
        raise ValueError(f"changed {path.name} — replay and review the grid before using these margins")
    return data.decode("utf-8")


def split(axis, low, high):
    """Every knot matters. The best melting point can lie strictly inside the interval."""
    if not axis[0] <= low <= high <= axis[-1]:
        raise ValueError(f"interval [{float(low)}, {float(high)}] outside [{float(axis[0])}, {float(axis[-1])}]")
    if low == high:
        return [low]
    return [low, *axis[bisect_right(axis, low):bisect_left(axis, high)], high]


def weights(axis, x):
    right = bisect_left(axis, x)
    if axis[right] == x:
        return ((right, 1),)
    fraction = (x - axis[right - 1]) / (axis[right] - axis[right - 1])
    return ((right - 1, 1 - fraction), (right, fraction))


class Grid:
    def __init__(self, t, h, table, allowance=0):
        self.t, self.h, self.table = t, h, table
        self.allowance = allowance
        self._rows = {x: i for i, x in enumerate(t)}
        self._columns = {y: j for j, y in enumerate(h)}

    def at(self, t, h):
        # Most points of a wide box are stored knots. Only its boundary needs interpolation.
        i, j = self._rows.get(t), self._columns.get(h)
        if i is not None and j is not None:
            return self._cell(i, j)
        if not (self.t[0] <= t <= self.t[-1] and self.h[0] <= h <= self.h[-1]):
            raise ValueError("point outside the published grid")
        return sum(self._cell(i, j) * a * b for (i, a), (j, b) in product(weights(self.t, t), weights(self.h, h)))

    def _cell(self, i, j):
        cell = self.table[i][j]
        if cell is None:
            raise ValueError("interpolation needs a refused grid point")
        return cell

    def bounds(self, t, h, dt, dh):
        # On each subrectangle the bilinear value is a convex combination of its corners.
        ts = split(self.t, t - dt, t + dt)
        hs = split(self.h, h - dh, h + dh)
        values = [self.at(x, y) for x, y in product(ts, hs)]
        # Apply once per surface. A contact comparison uses two heats, recharge one fraction.
        return min(values) - self.allowance, max(values) + self.allowance


def decision(delta, recharge):
    if recharge:
        return "meets" if delta >= 0 else "below"
    return "rival" if delta > 0 else "reference" if delta < 0 else "tie"


def limits(axis, center, delta, recharge=False):
    """First loss of the nominal decision on either side, capped by the supported domain."""
    initial = decision(delta(center), recharge)

    def side(points):
        x, y = center, delta(center)
        if initial == "tie":
            return {"distance": 0, "at": "tie"}
        for z in points:
            v = delta(z)
            if decision(v, recharge) != initial:
                # Affine on this segment. Equality meets a recharge threshold but loses a strict rank.
                root = abs((x - center) + (z - x) * y / (y - v))
                return {"distance": (root * 1000 // 1) / 1000, "at": "boundary"}
            x, y = z, v
        return {"distance": (abs(x - center) * 1000 // 1) / 1000, "at": "edge"}

    return {"down": side(sorted((x for x in axis if x < center), reverse=True)),
            "up": side(x for x in axis if x > center)}


def single_error_limit(width, ticks_per_unit, evaluate):
    """Find the last resolving chart setting inside an unresolved box, with every other error unchanged."""
    step = 1 / ticks_per_unit
    held = evaluate(0)
    if held == "unresolved":
        return {"at_zero": held, "step": step, "last_resolving": None, "first_unresolved": 0}
    # The boxes are nested. Widening can lose the unique verdict but cannot recover it.
    # For an off-step width, the upper sentinel denotes the original width. Never extrapolate past it.
    left, right = 0, ceil(width * ticks_per_unit)
    while right - left > 1:
        mid = (left + right) // 2
        if evaluate(F(mid, ticks_per_unit)) == "unresolved":
            right = mid
        else:
            left = mid
    return {
        "at_zero": held, "step": step, "last_resolving": left / ticks_per_unit,
        "first_unresolved": float(min(width, F(right, ticks_per_unit))),
    }


@lru_cache(maxsize=2)
def _table(text):
    # Recheck the bytes on every call, but parse the same exact decimals only once per batch.
    return json.loads(text, parse_float=F)


def compare(args):
    return compare_exact(args)[0]


def compare_exact(args):
    """Return the report and exact (center, lower, upper) differences for cross-language replay."""
    return _compare(args, _table(checked(TABLE, TABLE_SHA256)), TABLE_SHA256)


def _compare(args, doc, digest):
    # result.json is retained for the historical study's regression tests only.
    historical = digest == RESULT
    scenario = tomllib.loads(checked(HERE / "scenario.toml", SCENARIO), parse_float=F)
    t, h = args.melting_C, args.fusion_J_g
    dt, dh = args.errors
    if min(dt, dh) < 0:
        raise ValueError("absolute errors must be nonnegative")
    axes = doc["grid"]
    recharge = args.mode == "recharge"
    details = {}
    widths = {"melting_K": dt, "fusion_J_g": dh}
    if recharge:
        sc, ds = args.supercooling, args.supercooling_error
        warm = scenario["contact"]["temperature_C"]["value"] - scenario["foam"]["melting_width_K"]["value"] / 2
        sc_max = scenario["grid"]["supercooling_K"][-1]
        if not (ds >= 0 and 0 <= sc - ds <= sc + ds <= sc_max and t + dt <= warm):
            raise ValueError("require 0–8 K supercooling and a fully liquid start at 34 °C throughout the box")
        # On monotone cooling from that start, the freeze chart depends on Tm - supercooling.
        part = doc["recharge"]
        grid = Grid(axes["recharge_melting_point_C"], axes["fusion_heat_J_g"], part["fraction"],
                    0 if historical else part["allowance"])
        widths["supercooling_K"] = ds
        target = F(args.threshold)
        t -= sc
        units = "fraction minus threshold"
    else:
        ref = scenario["reference_candidate"]
        rt, rh = ref["melting_point_C"]["value"], ref["fusion_heat_J_g"]["value"]
        if min(args.reference_errors) < 0:
            raise ValueError("absolute reference errors must be nonnegative")
        ts = axes["melting_point_C"]
        part = doc["contact"][args.seconds]
        grid = Grid(ts, axes["fusion_heat_J_g"], part["heat_kJ_m2_by_melting_point_and_fusion_heat"],
                    0 if historical else part["allowance"])
        target = grid.at(rt, rh)
        widths["reference_melting_K"], widths["reference_fusion_J_g"] = args.reference_errors
        units = "rival minus reference, kJ/m²"

    def assess(errors):
        # On cooling, the two temperature errors add. They can still be reduced separately.
        if recharge:
            lower = upper = target
        else:
            lower, upper = grid.bounds(rt, rh, errors["reference_melting_K"], errors["reference_fusion_J_g"])
        radius = errors["melting_K"] + errors.get("supercooling_K", 0)
        low, high = grid.bounds(t, h, radius, errors["fusion_J_g"])
        lo, hi = low - upper, high - lower
        # A center value can meet a target exactly. Settling a requirement over the
        # widened range needs strictly positive or strictly negative clearance (§22.3).
        if not historical and lo <= 0 <= hi:
            return "unresolved", lo, hi
        left, right = decision(lo, recharge), decision(hi, recharge)
        return (left if left == right else "unresolved"), lo, hi

    box, lo, hi = assess(widths)
    if recharge:
        tm = args.melting_C
        ts = split(grid.t, grid.t[0], min(grid.t[-1], warm - sc))
        shifts = split([tm - x for x in reversed(grid.t)], max(0, tm - grid.t[-1]), min(sc_max, tm - grid.t[0]))
        details["supercooling_K"] = limits(shifts, sc, lambda s: grid.at(tm - s, h) - target, True)
    details["melting_K"] = limits(ts, t, lambda x: grid.at(x, h) - target, recharge)
    details["fusion_J_g"] = limits(grid.h, h, lambda x: grid.at(t, x) - target, recharge)
    center = grid.at(t, h) - target
    result = {
        "colour": "Estimated", "admitted": False, "grants": [],
        "basis": "FW-73.01 historical replay" if historical else "FW-77.02 refined FW-73.01 slab grid",
        "grid_sha256": digest, "inputs": deepcopy(vars(args)),
        "nominal": decision(center, recharge),
        "numerical_allowance": float(grid.allowance * (1 if recharge else 2)),
        "checks_per_surface": 0 if historical else part["checked"],
        "box": box, "difference_units": units,
        "box_difference": [(lo * 10**6 // 1) / 10**6, -(-hi * 10**6 // 1) / 10**6],
        "one_axis_limits": details,
        "scope": (
            "Nominal and one-axis crossings describe interpolation only. Edge means the grid or model ends. "
            "Use box for the decision. It includes input ranges and the observed numerical allowance, "
            "which is not a guaranteed bound or a measure of model error."
        ),
    }
    if not historical:
        result["verdict"] = "Satisfied" if lo > 0 else "Violated" if hi < 0 else "Indeterminate"
        result["exact_difference"] = {"center": str(center), "lo": str(lo), "hi": str(hi)}
        result["scope"] += (
            " A range touching zero is Indeterminate. The verdict uses the exact difference before rounding."
        )
    if getattr(args, "precision", False):
        rows = {}
        if box == "unresolved":
            for key, width in widths.items():
                if width:
                    rows[key] = single_error_limit(width, 100 if key.endswith("_K") else 10,
                                                   lambda w, k=key: assess({**widths, k: w})[0])
        result["single_error_limits"] = rows
        result["precision_scope"] = (
            "Vary one symmetric error at a time, keeping all other ranges. Null means even zero cannot settle it. "
            "Zero means no positive chart step suffices. The first unresolved step stops at the supplied error. "
            "The study resolves about 0.1 K and 3 J/g. Finer settings describe interpolation only."
        )
    return result, center, lo, hi


def number(token):
    if not re.fullmatch(r"[+-]?(?:[0-9]{1,8}(?:\.[0-9]{0,9})?|\.[0-9]{1,9})", token):
        raise ValueError("expected a finite decimal")
    return F(token)


class Parser(argparse.ArgumentParser):
    def error(self, message):
        raise ValueError(message)


def parse(argv):
    parser = Parser(description=__doc__)
    flags = [token.split("=", 1)[0] for token in argv if token.startswith("--")]
    if len(set(flags)) != len(flags):
        raise ValueError("provide each option only once")
    modes = parser.add_subparsers(dest="mode", required=True)
    contact = modes.add_parser("contact", allow_abbrev=False)
    recharge = modes.add_parser("recharge", allow_abbrev=False)
    for mode in (contact, recharge):
        mode.add_argument("melting_C", type=number)
        mode.add_argument("fusion_J_g", type=number)
        mode.add_argument("--errors", nargs=2, type=number, metavar=("K", "J/g"), default=(0, 0))
        mode.add_argument("--precision", action="store_true", default=argparse.SUPPRESS,
                          help="find the largest resolving error on the chart for each uncertain input")
    contact.add_argument("--seconds", choices=("60", "1800", "28800"), default="1800")
    contact.add_argument("--reference-errors", nargs=2, type=number, metavar=("K", "J/g"), default=(0, 0))
    recharge.add_argument("--threshold", choices=("0.8", "0.9", "0.95"), default="0.9")
    recharge.add_argument("--supercooling", type=number, default=0, metavar="K")
    recharge.add_argument("--supercooling-error", type=number, default=0, metavar="K")
    return parser.parse_args(argv)


def main(argv):
    try:
        print(json.dumps(compare(parse(argv)), default=float, ensure_ascii=False, indent=2))
    except (OSError, ValueError) as exc:
        print(json.dumps({
            "refusal": "FCHEM-RUNG-OUT-OF-DOMAIN", "reason": str(exc), "admitted": False, "grants": [],
            "next_step": "Use supported inputs or measure contact heat and recharge over this range.",
        }))
        return 2
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
