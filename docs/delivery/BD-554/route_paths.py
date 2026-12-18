"""Gibbs energy from two connected paths with common error sources and an independent reference."""

import sys
from fractions import Fraction as F
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import melt_window as mw
import route_baseline as io
import route_reference as affine
from route_custody import digest
from route_uncertainty import identifier, number
from thermal_estimates import DomainError, check, report

FIX = "Measure both transverse solute and carrier potentials on a connected single-liquid rectangle, at one T,P and reference."
ANCHOR = "Measure an independent molar free energy at the starting composition on the same reference."
HOLD = "Obtain an independent off-axis Gibbs measurement on a fresh preparation after witnessing the forecast."
combine = affine.linear_combination
VERTICES = "ABCD"


def coords(raw):
    check(isinstance(raw, list) and len(raw) == 2, "missing r,z", FIX)
    r, z = map(number, raw)
    check(0 < r < 1 and 0 < z < 1, "path reaches a missing component", FIX)
    return r, z


def edge(row, a, b, seen):
    check(
        isinstance(row, dict)
        and set(row) == {"event", "direction", "readings", "phase", "integral_error"}
        and row["phase"] == "single_liquid"
        and identifier(row["event"])
        and row["event"] not in seen
        and isinstance(row["readings"], list)
        and len(row["readings"]) == 2,
        "missing or unqualified track",
        FIX,
    )
    seen.add(row["event"])
    r = a[1] == b[1]
    check(r != (a[0] == b[0]) and row["direction"] == ("M-T" if r else "C"), "incorrect potential direction", FIX)
    delta = b[0] - a[0] if r else b[1] - a[1]
    radius = number(row["integral_error"])
    check(radius >= 0, "unsupported interpolation", FIX)
    raw = [affine.read(item) for item in row["readings"]]
    line = combine(
        *[
            (delta / 2 if r else delta / (2 * (1 - coord[1]) ** 2), reading)
            for coord, reading in zip((a, b), raw, strict=True)
        ]
    )
    line["@" + row["event"]] = radius
    return line


def restrict(loop, values):
    """Optimize all vertices over the same loop equality. Pivot variables lie in [0,2]."""
    names = sorted(set().union(loop, *values) - {""})
    check(len(names) <= 24, "too many unresolved error sources", FIX)
    n = len(names)
    direction = [loop.get(k, F()) for k in names]
    rhs = sum(direction) - loop[""]
    rows = [direction, [-x for x in direction]] + [[int(i == j) for i in range(n)] for j in range(n)]
    costs = [[line.get(k, F()) for k in names] for line in values]
    try:
        points = mw.region_projections(rows, [rhs, -rhs] + [2] * n, costs, iter(range(1024)))
    except (ValueError, ArithmeticError) as exc:
        raise DomainError("unresolved projection", FIX) from exc
    check(points is not None, "inconsistent field around closed loop", FIX)
    return [
        [str(v[""] + sum((x - 1) * c for x, c in zip(p, objective, strict=True))) for p in pair]
        for v, objective, pair in zip(values, costs, points, strict=True)
    ]


def freeze(req):
    check(
        isinstance(req, dict)
        and set(req) == {"origin", "K", "pressure_Pa", "unit", "standard", "vertices", "tracks", "held", "anchor"}
        and req["origin"] in ("synthetic", "observed")
        and req["K"] in ("281.15", "285.15", "293.15")
        and req["pressure_Pa"] == "101000"
        and req["unit"] == "J/mol"
        and req["standard"] == "excess_pure_liquids"
        and isinstance(req["vertices"], dict)
        and set(req["vertices"]) == set(VERTICES)
        and isinstance(req["tracks"], dict)
        and set(req["tracks"]) == {"AB", "BC", "CD", "DA"}
        and identifier(req["held"]),
        "unmatched standards, support or exposed outcome",
        FIX,
    )
    anchor = req["anchor"]
    check(
        isinstance(anchor, dict)
        and set(anchor) == {"event", "g", "independent"}
        and anchor["independent"] is True
        and identifier(anchor["event"])
        and anchor["event"] != req["held"],
        "missing independent reference",
        ANCHOR,
    )
    pts = {k: coords(v) for k, v in req["vertices"].items()}
    check(
        len(set(pts.values())) == 4
        and all(len({v[i] for v in pts.values()}) == 2 for i in (0, 1))
        and pts["C"][0] != F(1, 2),
        "need a distinct off-axis corner C",
        FIX,
    )
    seen = {anchor["event"], req["held"]}
    legs = {k: edge(row, pts[k[0]], pts[k[1]], seen) for k, row in req["tracks"].items()}
    loop = combine(*[(1, v) for v in legs.values()])
    start = combine((1 / (1 - pts["A"][1]), affine.read(anchor["g"])))
    path = [start]
    for k in ("AB", "BC", "CD"):
        path.append(combine((1, path[-1]), (1, legs[k])))
    energies = [combine((1 - pts[k][1], v)) for k, v in zip(VERTICES, path, strict=True)]
    bands = restrict(loop, energies)
    out = report(
        origin=req["origin"],
        scope="conditional excess energy at four connected vertices only",
        standard=req["standard"],
        unit=req["unit"],
        K=req["K"],
        pressure_Pa=req["pressure_Pa"],
        inputs_sha256=digest(req),
        tracks={k: affine.describe(v) for k, v in legs.items()},
        loop=affine.describe(loop),
        vertices=req["vertices"],
        g=dict(zip(VERTICES, bands, strict=True)),
        held=req["held"],
        held_corner="C",
        score=None,
        independent_release=DomainError("independent holder absent", HOLD).detail,
        unresolved="Interior and exterior unmeasured. Measure M minus T halfway across the r leg through C.",
    )
    return dict(out, commitment=digest(out))


def example(reverse=False):
    # F = g/(1-z) = r z. Neither chemical potential is a constant throughout the rectangle.
    pts = {
        "A": (F("0.5"), F("0.1")),
        "B": (F("0.6"), F("0.1")),
        "C": (F("0.6"), F("0.2")),
        "D": (F("0.5"), F("0.2")),
    }
    if reverse:
        pts["B"], pts["D"] = pts["D"], pts["B"]
    tracks = {}
    for k in ("AB", "BC", "CD", "DA"):
        horizontal = pts[k[0]][1] == pts[k[1]][1]
        readings = []
        for r, z in (pts[k[0]], pts[k[1]]):
            readings.append({"value": str(z if horizontal else r * (1 - z) ** 2), "effects": {}})
        tracks[k] = {
            "direction": "M-T" if horizontal else "C",
            "readings": readings,
            "phase": "single_liquid",
            "event": "track-" + k,
            "integral_error": "0",
        }
    return {
        "origin": "synthetic",
        "unit": "J/mol",
        "K": "281.15",
        "pressure_Pa": "101000",
        "standard": "excess_pure_liquids",
        "tracks": tracks,
        "vertices": {k: list(map(str, v)) for k, v in pts.items()},
        "held": "off-ratio",
        "anchor": {"event": "separate", "g": {"value": "0.045", "effects": {}}, "independent": True},
    }


def main():
    return freeze(example() if sys.argv[1:] == ["--example"] else io.read())


if __name__ == "__main__":
    affine.history.trial.run(main)
