"""Post-reveal checks of ethanol vapor data and a two-solvent fugacity design."""

import argparse
import hashlib
import json
import re
import sys
from collections import Counter, defaultdict
from fractions import Fraction as F
from functools import lru_cache
from itertools import combinations
from pathlib import Path
from typing import NamedTuple

sys.path.insert(0, str(Path(__file__).resolve().parent))
import solvent_bath as bath
import thermal_activity as activity
from thermal_equilibrium import outward
from thermal_estimates import DomainError, check, report

FIX = "Recover the original isotherms, pressure calibration and both phase assays or repeat on matched liquid stocks."
TABLE = "11f2a06652ad0eb935f48d331856a17ac08ba9b40e3efdbb0363b0a7927f8dc9"
HEAD = '<h2 id="ref-P-kPa-x-T-K-x-x1-mol-mol-x-y1-mol-mol-1">'
COLUMNS = [
    "P [kPa] - VLE",
    "T [K] - VLE",
    "x1[mol/mol] of Ethanol (1) - Liquid",
    "y1[mol/mol] of Ethanol (1) - Vapour",
]
ETH, NAP, HEP = "ethanol", "naphthalene", "heptane"
MODELS = ("ideal", "original", "dortmund")
SIZE = {F("353.15"): 5, F("343.15"): 5, F("313.15"): 4, F("298.15"): 8}
ERROR = F(1, 1000)


class Reading(NamedTuple):
    index: int
    pressure: F
    temperature: F
    liquid_ethanol: F
    vapor_ethanol: F


def parse_block(body):
    check(
        re.findall(r"<th>([^<]*)</th>", body) == COLUMNS and body.count("</thead>") == 1,
        "unexpected VLE axes",
        FIX,
    )
    grid = body.split("</thead>")[1]
    lines = re.findall(r"<tr>(.*?)</tr>", grid, re.DOTALL)
    check(
        grid.count("<tr") == len(lines) == grid.count("</tr>") == 22 and grid.count("<td") == 88,
        "incomplete VLE panel",
        FIX,
    )
    rows = []
    for number, line in enumerate(lines, 1):
        fields = re.findall(r'<td class="r">([^<]*)</td>', line)
        check(
            len(fields) == 4
            and all(
                re.fullmatch(r"\d+\.\d{" + str(n) + "}", v)
                for v, n in zip(fields, (3, 2, 4, 4), strict=True)
            ),
            "unexpected precision or missing vapor assay",
            FIX,
        )
        p, t, x, y = map(F, fields)
        check(p > 0 and 0 < x < 1 and 0 < y < 1, "invalid pressure or composition", FIX)
        rows.append(Reading(number, p, t, x, y))
    check(
        Counter(r.temperature for r in rows) == SIZE
        and len({(r.temperature, r.liquid_ethanol) for r in rows}) == len(rows),
        "different or repeated conditions",
        FIX,
    )
    return rows


def read_vle(raw):
    text = raw.decode("utf-8").replace("\r\n", "\n")
    check(
        text.count(HEAD) == 1
        and "Ethanol &#43; Naphthalene" in text
        and "VLE%20Ethanol%3BNaphthalene.php" in text,
        "wrong source or mixture",
        FIX,
    )
    body, sep, _ = text.partition(HEAD)[2].partition("</table>")
    check(sep and hashlib.sha256(body.encode()).hexdigest() == TABLE, "VLE table digest mismatch", FIX)
    return parse_block(body)


def diff(a, b):
    return a[0] - b[1], a[1] - b[0]


def bounded(c, w):
    check(
        all(type(v) in (F, int) for v in (c, w)) and 0 < c - w <= c + w < 1,
        "fraction reaches a pure limit",
        FIX,
    )
    return c - w, c + w


def fugacity(p, y, dp, dy, error=ERROR):
    """Conditional log fugacity relative to 1 kPa, with a common pressure-transport allowance."""
    check(
        all(type(v) in (F, int) for v in (p, y, dp, dy, error))
        and p > dp >= 0
        and 1 >= y + dy >= y - dy > 0
        and dy >= 0
        and error >= 0,
        "invalid gas interval",
        FIX,
    )
    low, high = (p - dp) * (y - dy), (p + dp) * (y + dy)
    return activity._ln_bound(low, False) - error, activity._ln_bound(high, True) + error


def intervals(row, stress=False, extra_y=False):
    dp = (F(1, 20) if stress else F(1, 200)) + F(1, 2000)
    dx = (F(1, 1000) if stress else F(1, 2000)) + F(1, 20000)
    dy = F(1, 20000) + (F(1, 10000) if extra_y else 0)
    return {
        "x": bounded(1 - row.liquid_ethanol, dx),
        "y": bounded(row.vapor_ethanol, dy),
        "ln_p": fugacity(row.pressure, 1, dp, 0, error=0),
        "total": fugacity(row.pressure, 1, dp, 0),
        ETH: fugacity(row.pressure, row.vapor_ethanol, dp, dy),
        NAP: fugacity(row.pressure, 1 - row.vapor_ethanol, dp, dy),
    }


def ordered(a, b):
    """Necessary conditions when x_N(a) <= x_N(b), relaxing all interval correlations."""
    lo, hi = a["x"][0], b["x"][1]
    if lo > hi:
        return False, False
    dn = diff(b[NAP], a[NAP])
    de = diff(a[ETH], b[ETH])
    if min(dn[1], de[1]) < 0:
        return False, False
    # On a stable single liquid branch -dμ_E = [x_N/(1-x_N)] dμ_N.
    return True, max(0, de[0], lo * max(0, dn[0]) / (1 - lo)) <= min(de[1], hi * dn[1] / (1 - hi))


def twoway(a, b):
    """Consider both orders even if the two concentration intervals touch."""
    u, v = ordered(a, b), ordered(b, a)
    if not (u[0] or v[0]):
        return "order"
    return "unresolved" if u[1] or v[1] else "gibbs_duhem"


def pressure_pairs(rows):
    pairs = defaultdict(list)
    for a, b in combinations(rows, 2):
        if a.temperature != b.temperature:
            continue
        tag = str(float(a.temperature))
        # The metadata preview ended at the penultimate row. Keep its original denominator.
        if b.index == 22:
            tag += " extra"
        pairs[tag].append((a.index, b.index))
    check(
        {k: len(v) for k, v in pairs.items()}
        == {"298.15": 21, "298.15 extra": 7, "313.15": 6, "343.15": 10, "353.15": 10},
        "changed within-bath pairing",
        FIX,
    )
    return pairs


class Model:
    """Use the exact decoded coefficients of the existing calculations, including direction."""

    def __init__(self, name, parameters):
        check(name in MODELS, "unknown liquid model", FIX)
        self.name = name
        self.modified = name == "dortmund"
        self.parameters = None if name == "ideal" else parameters[name]
        self.counts = bath.counts(name)
        self.box = lru_cache(maxsize=512)(self._box)
        self.build = lru_cache(maxsize=6)(self._build)

    def _build(self, first, second):
        pair = [first, second]
        counts = {k: self.counts[k] for k in pair}
        groups, bulk = activity._solute_models(pair, counts, self.parameters)
        if self.modified:
            matrix = [
                [tuple(map(F, coeffs)) for coeffs in row] for row in zip(*bulk.interactions, strict=True)
            ]
        else:
            matrix = [list(map(F, r)) for r in groups(310).a]
        pure = activity._group_totals([counts[k] for k in pair], self.parameters["subgroups"])
        return pure, matrix, groups, bulk

    def _box(self, first, second, ts, xs):
        check(
            first != second
            and {first, second} in ({ETH, NAP}, {HEP, NAP})
            and 0 < xs[0] <= xs[1] < 1
            and 290 <= ts[0] <= ts[1] <= 360,
            "unsupported bath or mixture",
            FIX,
        )
        if self.name == "ideal":
            return activity._ln_bound(xs[0], False), activity._ln_bound(xs[1], True)
        pure, matrix, _, _ = self.build(first, second)
        return activity._solute_box(pure, matrix, ts, xs, modified=self.modified)

    def support(self, solvent, t, x):
        """Numerical tangent check at the center, never a whole-box phase grant."""
        if self.name == "ideal":
            return None
        _, _, groups, bulk = self.build(NAP, solvent)
        try:
            activity.check_binary_tangent(float(x), groups(float(t)), float(t), bulk.at(float(t)))
        except DomainError as exc:
            return exc.detail
        return None


def refine(model, first, second, ts, xs, slices):
    """Intersect two enclosures. No favorable subinterval can replace the full input range."""
    check(slices in (1, 8), "unknown subdivision", FIX)
    outer = model.box(first, second, ts, xs)
    if slices == 1 or model.name == "ideal":
        return outer
    a, b = xs
    step = (b - a) / slices
    segments = [model.box(first, second, ts, (a + k * step, a + (k + 1) * step)) for k in range(slices)]
    low = max(outer[0], min(x for x, _ in segments))
    high = min(outer[1], max(y for _, y in segments))
    check(low <= high, "inconsistent activity bounds", FIX)
    return low, high


def reference_intervals(rows, gas, model, slices=1):
    """Each row gives a necessary interval for the same log pure fugacity within its bath."""
    values = {}
    for r in rows:
        band = gas[r.index]
        xs = band["x"]
        ts = (r.temperature,) * 2
        a = refine(model, NAP, ETH, ts, xs, slices)
        b = refine(model, ETH, NAP, ts, (1 - xs[1], 1 - xs[0]), slices)
        values[r.index] = {
            NAP: diff(band[NAP], a),
            ETH: diff(band[ETH], b),
            "total": diff(band["total"], b),
        }
    return values


def gap(a, b):
    return max(0, a[0] - b[1], b[0] - a[1])


def ceiling(bands):
    """The largest overlapping subset bounds how many rows can share one reference."""
    check(bands and all(a <= b for a, b in bands), "empty or reversed reference interval", FIX)
    return max(sum(a <= x <= b for a, b in bands) for x, _ in bands)


def conflict_floor(rows, cross):
    """Minimum number of rows needed to touch every forced conflict, in each full isotherm."""
    edges = [pair for bath_failures in cross.values() for pairs in bath_failures.values() for pair in pairs]
    out = {}
    for t, size in SIZE.items():
        ids = {r.index for r in rows if r.temperature == t}
        check(len(ids) == size, "wrong isotherm size", FIX)
        pairs = [(a, b) for a, b in edges if a in ids]
        check(all(b in ids for _, b in pairs), "different baths in one comparison", FIX)
        out[str(float(t))] = next(
            n
            for n in range(size + 1)
            if any(
                all(a in chosen or b in chosen for a, b in pairs) for chosen in combinations(sorted(ids), n)
            )
        )
    return out


@lru_cache(maxsize=2048)
def vapor_support(x, ys, upper):
    """Bound x ln(1-y) + (1-x) ln(y) at fixed liquid solute x and vapor ethanol y."""
    def value(y):
        return x * activity._ln_bound(1 - y, upper) + (1 - x) * activity._ln_bound(y, upper)

    # Concave with maximum at y = 1-x. The minimum is at an endpoint.
    lo, hi = ys
    return value(min(hi, max(lo, 1 - x))) if upper else min(value(lo), value(hi))


def pressure_limit(a, b):
    """Necessary upper bound on ln P_b - ln P_a from the tangent at b evaluated at a."""
    # Maximize a difference of weighted log vapors. For any fixed pair of
    # vapor readings it is affine in x_a, so only the two ends can matter.
    return max(
        vapor_support(x, a["y"], True) - vapor_support(x, b["y"], False) for x in a["x"]
    ) + 2 * ERROR


def extra_log_error(a, b, ab, ba):
    """Lower bound on added per-component half-width in ln f for the two supports."""
    lo_a, hi_a = a["ln_p"]
    lo_b, hi_b = b["ln_p"]
    # A slack d on each component loosens each directed limit by 2d.
    return max(F(0), (lo_b - hi_a - ab) / 2, (lo_a - hi_b - ba) / 2, -(ab + ba) / 4)


def consistent_pressures(ids, gas, limits):
    """Feasibility of the projected log-pressure constraints, including multirow cycles."""
    if not ids:
        return True
    p = {i: gas[i]["ln_p"][1] for i in ids}
    for _ in ids:
        next_p = {j: min(p[i] + limits[i, j] for i in ids) for j in ids}
        if p == next_p:
            return True
        if any(next_p[i] < gas[i]["ln_p"][0] for i in ids):
            return False
        p = next_p
    # A strictly shorter walk of n edges on n vertices needs a negative cycle.
    return False


def coupled(rows, pairs, gas, cross):
    """Enforce shared pressures while still relaxing vapor and liquid choices between pairs."""
    limits = {(i, i): F(0) for i in gas}
    odds = {}
    for i, band in gas.items():
        lo, hi = band["y"]
        odds[i] = (
            activity._ln_bound((1 - hi) / hi, False) - 2 * ERROR,
            activity._ln_bound((1 - lo) / lo, True) + 2 * ERROR,
        )
    edges = {tuple(pair) for failures in cross.values() for group in failures.values() for pair in group}
    margins = []
    extra = {}
    for name, indices in pairs.items():
        failures = defaultdict(list)
        for i, j in indices:
            a, b = gas[i], gas[j]
            limits[i, j], limits[j, i] = pressure_limit(a, b), pressure_limit(b, a)
            if (i, j) in edges:
                continue
            # ln(f_N/f_E) is nondecreasing with x_N. Pressure cancels.
            if any(gas[u]["x"][1] < gas[v]["x"][0] and odds[u][0] > odds[v][1]
                   for u, v in ((i, j), (j, i))):
                failures["vapor_odds"].append([i, j])
            elif (slack := extra_log_error(a, b, limits[i, j], limits[j, i])) > 0:
                failures["support"].append([i, j])
                margins.append({"pair": [i, j], "additional_log_half_width_lower": outward(slack, True)})
            else:
                continue
            edges.add((i, j))
        extra[name] = dict(failures)

    minimum = {}
    for t, size in SIZE.items():
        ids = sorted(r.index for r in rows if r.temperature == t)
        minimum[str(float(t))] = next(
            n for n in range(size)
            if any(
                all(edge not in edges for edge in combinations(keep, 2))
                and consistent_pressures(keep, gas, limits)
                for keep in combinations(ids, size - n)
            )
        )
    return {
        "additional_exclusions": extra,
        "support_witnesses": margins,
        "minimum_rows_in_conflict": minimum,
    }


def summarize(rows, pairs, bands):
    out = {}
    for prop in ("total", ETH, NAP):
        gaps = {}
        for name, indices in pairs.items():
            tests = {(i, j): gap(bands[i][prop], bands[j][prop]) for i, j in indices}
            witness = max(tests, key=tests.get)
            gaps[name] = {
                "pairs": len(tests),
                "excluded": sum(v > 0 for v in tests.values()),
                "strongest_pair": list(witness) if tests[witness] else None,
                "gap_lower": outward(tests[witness], True),
            }
        groups = defaultdict(list)
        for r in rows:
            groups[str(float(r.temperature))].append(bands[r.index][prop])
        out[prop] = {"pairs": gaps, "hit_ceiling_by_bath": {k: ceiling(v) for k, v in groups.items()}}
    return out


def vle(rows, models):
    pairs = pressure_pairs(rows)
    supports = {}
    for model in models:
        results = {r.index: model.support(ETH, r.temperature, 1 - r.liquid_ethanol) for r in rows}
        supports[model.name] = {k: v for k, v in results.items() if v is not None}
    scenarios = {}
    for name, stress, extra_y in (
        ("printed", False, False),
        ("stress", True, False),
        ("vapor", False, True),
        ("combined", True, True),
    ):
        gas = {r.index: intervals(r, stress, extra_y) for r in rows}
        cross = {}
        for key, indices in pairs.items():
            failures = defaultdict(list)
            for i, j in indices:
                issue = twoway(gas[i], gas[j])
                if issue != "unresolved":
                    failures[issue].append([i, j])
            cross[key] = dict(failures)
        scenarios[name] = {
            "stability_exclusions": cross,
            "minimum_rows_in_conflict": conflict_floor(rows, cross),
            "coupled": coupled(rows, pairs, gas, cross),
            "models": {m.name: summarize(rows, pairs, reference_intervals(rows, gas, m)) for m in models},
            "subdivided": {
                m.name: summarize(rows, pairs, reference_intervals(rows, gas, m, 8)) for m in models
            },
        }
    return {
        "rows": len(rows),
        "pairs": sum(map(len, pairs.values())),
        "tangent_refusals": supports,
        "cases": scenarios,
    }


def comparison(models, cui):
    """One matched liquid per solvent. Both fugacities refer to the same T and pressure."""
    xs = bounded(F("0.0200"), F("0.0005"))
    result = {}
    for bath_t in ("310", "298.15", "300", "313.15", "320"):
        t = F(bath_t)
        ts = t - F(".02"), t + F(".02")
        cold = {
            s: [
                i
                for i, r in enumerate(cui[s], 1)
                if r["temperature_K"][1] < ts[0] and r["x_first"][0] > xs[1]
            ]
            for s in (ETH, HEP)
        }
        contrasts = {}
        refusals = {}
        for m in models:
            for solvent in (ETH, HEP):
                fail = m.support(solvent, t, F(".02"))
                if fail:
                    refusals[m.name + "/" + solvent] = fail
            contrasts[m.name] = diff(m.box(NAP, ETH, ts, xs), m.box(NAP, HEP, ts, xs))
        margins = {}
        for i, j in combinations(MODELS, 2):
            margins[i + "/" + j] = outward(gap(contrasts[i], contrasts[j]) - F(1, 5), True)
        result[bath_t] = {
            "cold_rows": cold,
            "tangent_refusals": refusals,
            "log_fugacity_ratio": {k: activity._out(v) for k, v in contrasts.items()},
            "margin_lower": margins,
        }
    return result


def audit(path, *, vapor_only=False):
    raw = path.read_bytes()
    rows = read_vle(raw)
    if vapor_only:
        return report(
            vle=vle(rows, []),
            html_sha256=hashlib.sha256(raw).hexdigest(),
            table_sha256=TABLE,
            basis="Post-reveal vapor consistency only. Conditional on a common bath, log fugacity "
            "allowance and stable single liquid. Reuses rows. No model comparison or phase identification.",
            next_experiment=FIX,
        )
    params = bath.parameters()
    models = [Model(n, params) for n in MODELS]
    checks = vle(rows, models)
    design = comparison(models, bath.cui_intervals())
    return report(
        vle=checks,
        design=design,
        html_sha256=hashlib.sha256(raw).hexdigest(),
        table_sha256=TABLE,
        basis="Post-reveal comparisons conditional on pressure, gas and single-liquid "
        "assumptions. All pairs reuse rows. No independent paired measurement or crystal assignment.",
        next_experiment=FIX,
    )


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--vle", type=Path, default=Path("quarantine/nap-eth.html"))
    parser.add_argument("--vapor-only", action="store_true", help="Test the VLE table without liquid models.")
    args = parser.parse_args()
    try:
        result = audit(args.vle, vapor_only=args.vapor_only)
        print(json.dumps(result, indent=2, sort_keys=True, allow_nan=False))
        return 0
    except DomainError as exc:
        print(json.dumps(exc.detail), file=sys.stderr)
    except (ValueError, ArithmeticError, LookupError, OSError, AssertionError):
        print(json.dumps(DomainError("incomplete vapor or source record", FIX).detail), file=sys.stderr)
    return 2


if __name__ == "__main__":
    sys.exit(main())
