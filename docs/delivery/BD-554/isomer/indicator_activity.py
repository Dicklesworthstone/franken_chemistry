"""Two-group UNIFAC checks for the C12.72 stocks, pools and reverse control only."""

import argparse
import json
import re
import sys
from fractions import Fraction as F
from functools import lru_cache
from hashlib import sha256
from itertools import product
from math import fsum, log
from pathlib import Path
from subprocess import SubprocessError

sys.path.insert(0, str(Path(__file__).resolve().parent))
import indicator as design
import thermal_activity as act
from mixing import Mixture
from thermal_crystal import check_group_curvature
from thermal_equilibrium import outward
from thermal_estimates import DomainError, R, check, report

PAGES = {
    "original": ("unifac.html", "3c876c0e64f614adee34e3bfac72abbb86bf2151dd404ef9d70d99958cc3e9ad"),
    "dortmund": ("dortmund.html", "a98af35e11f95298065890aef88af36d24b05950427ff16492774a69dd271f70"),
}
AXES = {"CH3": ("1", "1", "CH2"), "CH2": ("2", "1", "CH2"), "COOH": ("42", "20", "COOH")}
FIX = "Recover both published subgroup tables and both interaction directions for main groups 1 and 20."
ASSAY = "Resolve the four-acid liquid activities, solid identities and phase stability at 35 °C."
BATH = design.ICE + 35


def read_table(folder, model):
    check(model in PAGES, "unknown parameter set", FIX)
    filename, digest = PAGES[model]
    raw = (folder / filename).read_bytes()
    check(sha256(raw).hexdigest() == digest, "changed parameter page", FIX)
    modified = model == "dortmund"
    subgroups, matrix = {}, {}
    for tr in re.findall(r"<tr\b[^>]*>(.*?)</tr>", raw.decode("utf-8"), re.DOTALL):
        row = [c.strip() for c in re.findall(r"<td\b[^>]*>(.*?)</td>", tr, re.DOTALL)]
        if len(row) == 5 + modified and row[1] in AXES:
            key = row[1]
            number, main, name = AXES[key]
            expected = [main, name] if modified else [f"[{main}]{name}"]
            check(
                row[0] == number and row[2:-2] == expected and key not in subgroups,
                "wrong acid subgroup",
                FIX,
            )
            subgroups[key] = [main, float(row[-2]), float(row[-1])]
        if row[:2] == ["1", "20"]:
            check(
                not matrix and len(row) == (8 if modified else 4) and all(row),
                "incomplete acid interactions",
                FIX,
            )
            ab, ba = (
                [list(map(float, row[2:5])), list(map(float, row[5:]))] if modified else map(float, row[2:])
            )
            matrix = {"1": {"20": ab}, "20": {"1": ba}}
    check(subgroups.keys() == AXES.keys() and matrix, "missing acid terms", FIX)
    return {"subgroups": subgroups, "interaction_K": matrix}


def penalty(values, upper):
    """Bound z-1-ln(z) on a positive interval."""
    if not upper and min(values) <= 1 <= max(values):
        return F(0)
    return (max if upper else min)(act._capacity_factor(1, z, upper) for z in values)


def interval(values):
    values = tuple(values)
    return min(values), max(values)


def formulas(name, stress):
    recipes = design.corners(name) if stress else [(design.A, design.B, design.MASS[name])]
    return [design.candidate.weighed(a, b, f)[0] for a, b, f in recipes]


class Acids:
    def __init__(self, folder, model):
        data = read_table(folder, model)
        self.modified = model == "dortmund"
        counts = [{"CH3": 1, "CH2": n - 2, "COOH": 1} for n in design.CARBONS]
        self.bulk = Mixture(counts, **data, model=model)
        self.original = None if self.modified else act.Groups(counts, **data)
        self.pure = act._group_totals(counts, data["subgroups"])
        self.volumes = [
            [(act._volume_ratio_bounds(s, r) if self.modified else (s / r, s / r)) for s, _, _ in self.pure]
            for r, _, _ in self.pure
        ]
        matrix = data["interaction_K"]
        # For each *column*, take the contribution from the other main group.
        self.ab = (matrix["20"]["1"], matrix["1"]["20"])
        self.losses = lru_cache(maxsize=128)(self._losses)

    def at(self, t):
        return act._DortmundGroups(self.bulk, t) if self.modified else self.original

    def _losses(self, ts):
        lo, hi = ts
        losses = [
            act._dortmund_loss(tuple(map(F, p)), ts) if self.modified else (F(p) / hi, F(p) / lo)
            for p in self.ab
        ]
        check(
            0 < lo <= hi and min(low for low, _ in losses) >= 0,
            "unsupported interaction sign or range",
            ASSAY,
        )
        return losses

    def liquid_floor(self, ts, steps=32):
        """Global lower bound relative to ideal curvature over the whole composition simplex.

        All nonlinear terms except volume entropy depend on the mean chain length.
        Drop the nonnegative volume curvature. Bound the negative terms as in the
        binary acid calculation, using s = mean((C-8)/10) in place of a binary fraction.
        """
        check(type(steps) is int and 1 <= steps <= 1024, "invalid mean composition mesh", ASSAY)
        r, q, area = self.pure[0]
        u, w, other = self.pure[-1]
        factors = [act._boltzmann_bound(hi, False) for _, hi in self.losses(ts)]
        bounds = []
        for k in range(steps):
            ss = (F(k, steps), F(k + 1, steps))
            size = min((1 - x) * r + x * u for x in ss)
            surface = [(1 - x) * q + x * w for x in ss]
            scale = min(surface)
            loss = 5 * (r * w - u * q) ** 2 / (size**2 * scale)
            for a, b, p in zip(area, other, factors, strict=True):
                z = min(((1 - x) * a + x * b) / v for x, v in zip(ss, surface, strict=True))
                d = p + (1 - p) * z
                loss += (a * w - b * q) ** 2 / scale**3 * (1 - p) * (p + d) / d**2
            # (ds)^2 <= Var((C-8)/10) sum(dx_i^2/x_i), variance <= s(1-s).
            near = min(ss[1], max(ss[0], F(1, 2)))
            bounds.append(1 - near * (1 - near) * loss)
        return min(bounds)

    def log_gamma_bounds(self, xs, index, ts):
        """Directed enclosure using all stock corners, including the true Dortmund volume."""
        r, q, area = self.pure[index]

        # Each ratio of two positive weighted sums is linear fractional in
        # any one recipe input with the other two held fixed.
        def mean(x, vals):
            return sum(z * v for z, v in zip(x, vals, strict=True))

        sizes = interval(1 / mean(x, col) for col in zip(*self.volumes[index], strict=True) for x in xs)
        shapes = []
        theta = []
        for x in xs:
            v = mean(x, [v for v, _, _ in self.pure])
            surface = mean(x, [s for _, s, _ in self.pure])
            shapes.append(r * surface / (q * v))
            theta.append([mean(x, [row[2][j] for row in self.pure]) / surface for j in range(2)])
        shape = interval(shapes)

        def bound(upper):
            value = -penalty(sizes, not upper) + 5 * q * penalty(shape, upper)
            for z, ys, loss in zip(area, zip(*theta, strict=True), self.losses(ts), strict=True):
                # Tangent excess is minimum at y=z/q and increases in loss.
                y0, y1 = interval(ys)
                if not upper and y0 <= z / q <= y1:
                    continue
                value += q * (max if upper else min)(
                    act._residual_bound(y, z / q, loss[upper], F(1), upper) for y in (y0, y1)
                )
            return value

        return bound(False), bound(True)

    def drives(self, xs, ts):
        terms = {}
        for i, (name, column) in enumerate(zip(design.ACIDS, zip(*xs, strict=True), strict=True)):
            u, v = interval(column)
            if v:
                check(u > 0, "zero mole fraction on an active branch", ASSAY)
                lo, hi = self.log_gamma_bounds(xs, i, ts)
                terms[i] = (name, lo, hi, design.ln(u)[0] + lo, design.ln(v)[1] + hi)
        return terms


def solid_drives(cards, ts, terms):
    result = {}
    for i, (name, _, _, a, b) in terms.items():
        h = F(cards[i].fusion_J_mol) / F(R)
        tm = F(cards[i].tm_K)
        result[name] = a + h * (1 / ts[1] - 1 / tm), b + h * (1 / ts[0] - 1 / tm)
    return result


def state(cards, terms):
    entries = solid_drives(cards, (BATH, BATH), terms)
    lo, hi = map(max, zip(*entries.values(), strict=True))
    return {
        "log_supersaturation": act._out((lo, hi)),
        "state": "clear" if hi < 0 else "solid" if lo > 0 else "unresolved",
        "active": [k for k, band in entries.items() if band[1] >= lo],
    }


def physical_root(model, cards, x):
    """Numerical crossing, including checks on each side. No uniqueness from a grid."""

    def values(t):
        groups = model.at(t)
        gammas = groups.log_gamma(x, t)
        return [
            (log(xi) + g + c.fusion_J_mol / R * (1 / t - 1 / c.tm_K), i)
            for i, (xi, g, c) in enumerate(zip(x, gammas, cards, strict=True))
            if xi
        ]

    lo, hi = 280.0, 350.0
    last = None
    for j in range(36):
        t = lo + 2 * j
        trial = values(t)
        current = [v for v, _ in trial]
        check(
            last is None or all(a > b for a, b in zip(last, current, strict=True)),
            "sampled reentrant drive",
            ASSAY,
        )
        last = current
    check(max(values(lo))[0] > 0 > max(values(hi))[0], "unbracketed last crystal", ASSAY)
    for _ in range(45):
        mid = (lo + hi) / 2
        if max(values(mid))[0] > 0:
            lo = mid
        else:
            hi = mid
    ((v, i), (u, _)) = sorted(values(hi), reverse=True)[:2]
    check(abs(v) < 1e-9 and v - u > 1e-8, "unresolved or tied final solid", ASSAY)
    check_group_curvature(x, model.at(hi), hi)
    return {"C": hi - 273.15, "last": design.ACIDS[i]}


def challenge(m, sets):
    """Test which single assay improvement suffices over the whole 35:65 input set."""
    out = {}
    corners = []
    for a, b, w in design.corners("pool"):
        xs = [design.candidate.weighed(a, b, w)[0]]
        terms = m.drives(xs, (BATH, BATH))
        corners.append(
            {"a_b_w": list(map(float, (a, b, w))), "states": {k: state(v, terms) for k, v in sets.items()}}
        )
    for selected in ("none", "x8", "x12", "mass_A"):
        axes = [
            design.extremes(c, design.TOL / 2 if selected == label else design.TOL)
            for c, label in zip(
                (design.A, design.B, design.MASS["pool"]), ("x8", "x12", "mass_A"), strict=True
            )
        ]
        xs = [design.candidate.weighed(*p)[0] for p in product(*axes)]
        result = {}
        for label, error in (("exact", F(0)), ("expanded", F(".1"))):
            ts = (BATH - error, BATH + error)
            drives = m.drives(xs, ts)
            worst = {k: max(hi for _, hi in solid_drives(v, ts, drives).values()) for k, v in sets.items()}
            result[label] = {
                "upper": {k: outward(val, False) for k, val in worst.items()},
                "all_clear": max(worst.values()) < 0,
            }
        out[selected] = result
    return {"corners": corners, "halve_tolerance": out, "x12_grid": precision(m, sets)}


def precision(m, sets):
    """Enclose the worst drive both ways. A real point can disprove the all-clear claim."""
    rows = []
    for step in range(11):
        width = F(step, 2000)
        axes = [
            design.extremes(c, w)
            for c, w in ((design.A, design.TOL), (design.B, width), (design.MASS["pool"], design.TOL))
        ]
        xs = [design.candidate.weighed(*p)[0] for p in product(*axes)]
        row = {"half_width": float(width)}
        for label, error in (("exact", F(0)), ("expanded", F(".1"))):
            ts = (BATH - error, BATH + error)
            low = (ts[0], ts[0])
            terms = m.drives(xs, ts)
            point = m.drives(xs[:1], low)
            upper = max(b for v in sets.values() for _, b in solid_drives(v, ts, terms).values())
            lower, key, acid = max(
                (a, k, name)
                for k, v in sets.items()
                for name, (a, _) in solid_drives(v, low, point).items()
            )
            check(lower <= upper, "witness outside stock error bound", ASSAY)
            row[label] = {
                "worst_drive": act._out((lower, upper)),
                "all_low_input": [key, acid],
                "status": "clear" if upper < 0 else "counterexample" if lower > 0 else "unresolved",
            }
        rows.append(row)
    return rows


def calculate(folder, sets, model):
    m = Acids(folder, model)
    floor = m.liquid_floor((F(280), F(350)))
    check(floor > 0, "global liquid curvature unresolved in the temperature bracket", ASSAY)
    result = {}
    for name in design.MASS:
        point = formulas(name, False)
        x = list(map(float, point[0]))
        groups = m.at(float(BATH))
        check_group_curvature(x, groups, float(BATH))
        gammas = groups.log_gamma(x, float(BATH))
        check(
            abs(
                fsum(xi * g for xi, g in zip(x, gammas, strict=True))
                - m.bulk.at(float(BATH))(x)[0] / (R * float(BATH))
            )
            < 1e-11,
            "bulk chemical potentials disagree",
            ASSAY,
        )
        here = m.drives(point, (BATH, BATH))
        box = m.drives(formulas(name, True), (BATH, BATH))
        check(
            all(float(lo) - 1e-11 <= gammas[i] <= float(hi) + 1e-11 for i, (_, lo, hi, *_) in here.items()),
            "directed bounds disagree with analytical activities",
            ASSAY,
        )
        out = {}
        for key, cards in sets.items():
            root = physical_root(m, cards, x)
            nominal = state(cards, here)
            check(
                (nominal["state"] == "clear" and root["C"] < 35)
                or (nominal["state"] == "solid" and root["C"] > 35),
                "35 C and root disagree",
                ASSAY,
            )
            out[key] = {"nominal": nominal, "stock_error": state(cards, box), "crossing": root}
        result[name] = {
            "ln_gamma": dict(zip(design.ACIDS, gammas, strict=True)),
            "stock_error_ln_gamma": {k: act._out((lo, hi)) for k, lo, hi, *_ in box.values()},
            "sets": out,
        }
    return {
        "curvature_ratio_lower": outward(floor, True),
        "fills": result,
        "pool_check": challenge(m, sets),
    }


def analyze(pure, groups):
    sets = design.sensitivity.variants(pure)
    return report(
        post_reveal=True,
        models={m: calculate(groups, sets, m) for m in PAGES},
        bath_C=35,
        basis="Fixed four acids. Separate pure crystals with constant fusion heats. "
        "Directed 35 C comparisons. Numerical crossings with two-kelvin checks. "
        "Inactive component gamma values are test-particle limits. No lab data or grants.",
    )


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--sources", type=Path, required=True)
    parser.add_argument("--groups", type=Path, required=True)
    args = parser.parse_args()
    try:
        print(json.dumps(analyze(args.sources, args.groups), sort_keys=True, allow_nan=False, indent=2))
        return 0
    except DomainError as exc:
        print(json.dumps(exc.detail), file=sys.stderr)
    except (OSError, ArithmeticError, ValueError, LookupError, SubprocessError):
        print(
            json.dumps(DomainError("incomplete four-acid inputs", FIX + " " + design.FIX).detail),
            file=sys.stderr,
        )
    return 2


if __name__ == "__main__":
    sys.exit(main())
