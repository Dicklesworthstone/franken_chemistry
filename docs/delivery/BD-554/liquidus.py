"""Last-solid temperature for a specified liquid composition, with optional original UNIFAC."""
import argparse
import json
from math import exp, fsum, isfinite, log


def check(test, message):
    if not test:
        raise ValueError(message)


def dot(x, y):
    return fsum(a * b for a, b in zip(x, y, strict=True))


class Groups:
    """Original UNIFAC. Aggregate subgroup areas by main group before calculating residuals."""

    def __init__(self, counts, subgroups, interaction_K):
        # Each subgroup entry is [main group, R, Q]. Never fill a missing interaction with zero.
        radii, areas = [], []
        for species in counts:
            radius, area = 0., {}
            for group, n in species.items():
                key, r, q = subgroups[group]
                check(type(n) is int and n > 0 and isfinite(r) and r > 0 and isfinite(q) and q >= 0,
                      "invalid group specification")
                radius += n * r
                area[key] = area.get(key, 0.) + n * q
            check(radius > 0 and fsum(area.values()) > 0, "empty molecule")
            radii.append(radius)
            areas.append(area)
        keys = sorted({k for row in areas for k in row if row[k]})
        self.r = radii
        self.areas = [[row.get(k, 0.) for k in keys] for row in areas]
        self.q = list(map(fsum, self.areas))
        self.a = [[0. if i == j else interaction_K[i][j] for j in keys] for i in keys]
        check(all(isfinite(a) for row in self.a for a in row), "invalid interaction temperature")

    def log_gamma(self, x, t):
        r_bar, q_bar = dot(x, self.r), dot(x, self.q)
        psi = [[exp(-a / t) for a in row] for row in self.a]

        def residual(area):
            total = fsum(area)
            theta = [q / total for q in area]
            denom = [dot(theta, col) for col in zip(*psi)]
            norm = [share / d for share, d in zip(theta, denom)]
            return [1 - log(d) - dot(row, norm) for d, row in zip(denom, psi)]

        bulk = residual([dot(x, col) for col in zip(*self.areas)])
        out = []
        for r, q, area in zip(self.r, self.q, self.areas):
            v = r / r_bar
            ratio = v * q_bar / q
            comb = 1 - v + log(v) - 5 * q * (1 - ratio + log(ratio))
            out.append(comb + dot(area, bulk) - dot(area, residual(area)))
        return out


def liquidus(x, tm_K, fusion_J_mol, bracket_K, groups=None):
    """One homogeneous liquid and competing immiscible pure solids. Constant fusion heats."""
    check(0 < len(x) == len(tm_K) == len(fusion_J_mol) <= 64, "check component count")
    check(all(isfinite(v) and v > 0 for col in (x, tm_K, fusion_J_mol) for v in col)
          and abs(fsum(x) - 1.) <= 1e-10, "positive mole fractions summing to one and pure data required")
    lo, hi = bracket_K
    check(0 < lo < hi and isfinite(hi), "invalid temperature bracket")

    def drive(t):
        correction = groups.log_gamma(x, t) if groups else [0.] * len(x)
        values = [log(xi) + g + h / 8.31446261815324 * (1 / t - 1 / tm)
                  for xi, g, h, tm in zip(x, correction, fusion_J_mol, tm_K, strict=True)]
        check(all(map(isfinite, values)), "nonfinite chemical potential")
        return max(values)

    check(drive(lo) >= 0 >= drive(hi), "bracket must span the last-solid transition")
    for _ in range(55):
        t = (lo + hi) / 2
        if drive(t) > 0:
            lo = t
        else:
            hi = t
    check(abs(drive(hi)) < 1e-8, "unresolved transition")
    return hi


def forecast(x, tm_K, fusion_J_mol, bracket_K, activity=None):
    args = (x, tm_K, fusion_J_mol, bracket_K)
    result = dict(colour="Estimated", admitted=False, grants=[],
                  ideal_K=liquidus(*args), linear_K=dot(x, tm_K))
    if activity is not None:
        result["unifac_K"] = liquidus(*args, groups=Groups(**activity))
    return result


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("input", help="JSON with x, tm_K, fusion_J_mol, bracket_K and optional activity")
    try:
        with open(cli.parse_args().input, encoding="utf8") as source:
            print(json.dumps(forecast(**json.load(source)), allow_nan=False))
    except (OSError, ArithmeticError, KeyError, TypeError, ValueError, AttributeError) as exc:
        print(json.dumps(dict(refusal="FCHEM-DATA-COMPOSITION-ENCLOSURE", reason=str(exc),
                              admitted=False, grants=[],
                              repair="Check liquid mole fractions, pure fusion data, directed group "
                                     "parameters and a measured single-liquid temperature bracket.")))
        raise SystemExit(2) from exc
