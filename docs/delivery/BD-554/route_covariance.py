"""Resolve the two local concentration modes after removing density fluctuations."""

import sys
from fractions import Fraction as F
from itertools import product
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import melt_window as mw
import route_baseline as io
from route_custody import digest
from route_uncertainty import number
from thermal_estimates import DomainError, check, report

FIX = "Measure an independent concentration dyad, eliminate density modes and bound the low-q and size limits."
SINGULAR = "Narrow the intensity and extrapolation errors until every admissible covariance is positive definite."
BASIS = "M,T independent; C=1-M-T"
NORM = "N times composition covariance"
RT = F(str(mw.R)) * F("281.15")


def dyad(v):
    a, b = v
    return [a * a, 2 * a * b, b * b]


def dot(row, vector):
    return sum(a * b for a, b in zip(row, vector, strict=True))


def reduce(rows):
    n = len(rows)
    mat = [list(r) + [F(i == j) for j in range(n)] for i, r in enumerate(rows)]
    rank = 0
    for col in range(3):
        pivot = next((j for j in range(rank, n) if mat[j][col]), None)
        if pivot is None:
            continue
        mat[pivot], mat[rank] = mat[rank], mat[pivot]
        mat[rank] = [x / mat[rank][col] for x in mat[rank]]
        for j in range(n):
            if j != rank:
                mat[j] = [a - mat[j][col] * b for a, b in zip(mat[j], mat[rank], strict=True)]
        rank += 1
    return rank, [r[3:] for r in mat[:rank]]


def signal(row, q):
    check(
        isinstance(row, dict)
        and set(row) == {"contrast", "values", "radius", "finite_size", "extrapolation"}
        and all(isinstance(row[k], list) and len(row[k]) == 2 for k in ("contrast", "values")),
        "invalid spectrum",
        FIX,
    )
    v = list(map(number, row["contrast"]))
    x, y = map(number, row["values"])
    radius, size, remainder = (number(row[k]) for k in ("radius", "finite_size", "extrapolation"))
    check(
        any(v) and min(radius, size, remainder, x - radius, y - radius) >= 0,
        "invalid contrast or uncertainty",
        FIX,
    )
    a, b = (w * w for w in q)
    center = (b * x - a * y) / (b - a)
    error = (a + b) * radius / (b - a) + size + remainder
    return dyad(v), (center - error, center + error)


def recover(req):
    check(
        isinstance(req, dict)
        and set(req)
        == {
            "origin",
            "basis",
            "normalization",
            "K",
            "P_Pa",
            "ensemble",
            "single_liquid",
            "density_removed",
            "isotope_invariant",
            "x_MTC",
            "q_nm_inverse",
            "rows",
        }
        and req["origin"] in ("synthetic", "observed")
        and req["basis"] == BASIS
        and req["normalization"] == NORM
        and req["K"] == "281.15"
        and req["P_Pa"] == "101000"
        and req["ensemble"] == "fixed_counts_nonzero_q"
        and req["single_liquid"] is True
        and req["density_removed"] is True
        and req["isotope_invariant"] is True
        and isinstance(req["rows"], list)
        and len(req["rows"]) == 3
        and isinstance(req["q_nm_inverse"], list)
        and len(req["q_nm_inverse"]) == 2,
        "incompatible concentration ensemble",
        FIX,
    )
    raw = req["x_MTC"]
    check(isinstance(raw, list) and len(raw) == 3, "missing composition", FIX)
    x = list(map(number, raw))
    check(min(x) > 0 and sum(x) == 1, "outside the open simplex", FIX)
    q = list(map(number, req["q_nm_inverse"]))
    check(0 < q[0] < q[1], "fixed counts have no zero mode", FIX)
    rows, bands = zip(*(signal(row, q) for row in req["rows"]), strict=True)
    rank, inverse = reduce(rows)
    if rank < 3:
        next_v = next(v for v in ((1, 0), (0, 1), (1, 1)) if reduce([*rows, dyad(v)])[0] > rank)
        raise DomainError(
            f"contrast rank {rank}", f"Add independent contrast {next_v} in M,T coordinates. " + FIX
        )

    def norm(a):
        return max(sum(map(abs, r)) for r in a)

    corners = [[dot(row, rhs) for row in inverse] for rhs in product(*bands)]
    dets = [a * c - b * b for a, b, c in corners]
    check(min(dets) > 0 and all(a > 0 for a, _, _ in corners), "singular admissible covariance", SINGULAR)
    bounds = [(min(v), max(v)) for v in zip(*corners, strict=True)]
    # Positive definite matrices form a convex cone. Concavity of log(det) bounds the minimum at vertices.
    lo, hi = min(dets), bounds[0][1] * bounds[2][1]
    if bounds[1][0] * bounds[1][1] > 0:
        hi -= min(abs(k) for k in bounds[1]) ** 2
    h = []
    for v in (bounds[2], [-b for b in bounds[1]], bounds[0]):
        ratios = [RT * x / d for x, d in product(v, (lo, hi))]
        h.append([str(min(ratios)), str(max(ratios))])
    return report(
        scope="local conditional composition curvature only",
        origin=req["origin"],
        rank=rank,
        condition_inf=str(norm(rows) * norm(inverse)),
        minimum_eigenvalue_lower=str(lo / (bounds[0][1] + bounds[2][1])),
        basis=BASIS,
        x_MTC=list(map(str, x)),
        K=req["K"],
        P_Pa=req["P_Pa"],
        normalization=NORM,
        intercepts=[list(map(str, v)) for v in bands],
        q_nm_inverse=req["q_nm_inverse"],
        intercept_half_widths=[str((b - a) / 2) for a, b in bands],
        order=["MM", "MT", "TT"],
        covariance=[list(map(str, v)) for v in bounds],
        hessian_J_mol=h,
        inputs_sha256=digest(req),
        physical_use=DomainError("no global stability or heat consequence", FIX).detail,
    )


def example():
    # Ideal 1:2:1 with C as dependent species. Rotate the axes by a 3-4-5 triangle.
    rows = []
    for a, b in ((F(3, 5), F(4, 5)), (F(-4, 5), F(3, 5)), (F(-1, 5), F(7, 5))):
        y = a * a / 4 + b * b / 2 - (a / 4 + b / 2) ** 2
        rows.append(
            {
                "contrast": [str(a), str(b)],
                "values": [str(y + F(1, 100)), str(y + F(1, 25))],
                "radius": "0",
                "finite_size": "0",
                "extrapolation": "0",
            }
        )
    return {
        "origin": "synthetic",
        "basis": BASIS,
        "normalization": NORM,
        "K": "281.15",
        "P_Pa": "101000",
        "ensemble": "fixed_counts_nonzero_q",
        "single_liquid": True,
        "density_removed": True,
        "isotope_invariant": True,
        "x_MTC": ["1/4", "1/2", "1/4"],
        "q_nm_inverse": ["0.1", "0.2"],
        "rows": rows,
    }


def main():
    return recover(example() if sys.argv[1:] == ["--example"] else io.read())


if __name__ == "__main__":
    io.c.first.trial.run(main)
