"""Post-reveal C4 contrast. Consume only the pinned archive, never distribute source rows."""

import json
import re
import sys
from dataclasses import dataclass
from fractions import Fraction as F
from itertools import combinations
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
sys.path.insert(1, str(HERE.parents[1] / "lab-notebook/thermal-memory/extension"))
import acid_activity as study
import thermal_activity as activity
from thermal_equilibrium import outward
from thermal_estimates import DomainError, R, check, report

TARGET = 4
COLD = (26, 8)
WARM = (13, 10)
RADII = tuple(map(F, ("0", ".01", ".025", ".05")))
DT = F(3)
FIX = "Check the original Noshadi and Sadeghi liquid rows, crystal assignments and 84.5 kPa pressure."


@dataclass(frozen=True)
class Reading:
    source: tuple[int, int]
    pair: tuple[int, int]
    crystal: int
    temperature: F
    x_first: F

    def fraction(self, key):
        check(key in self.pair, "absent component", FIX)
        return self.x_first if key == self.pair[0] else 1 - self.x_first


def observations(doc):
    """Keep the paper's order. In group 13 the source variable is formic, not butanoic."""
    trial = study.trial
    _, names, pressure = trial.SOURCES[trial.ACIDS]
    check(doc["Citation"]["sDOI"] == trial.ACIDS and pressure * 1000 == study.PRESSURE, "wrong study", FIX)
    identities = {i: name + "-UHFFFAOYSA-N" for i, name in enumerate(names.split(), 1)}
    check(trial.identifiers(doc) == identities and len(doc["Compound"]) == 5, "wrong species", FIX)
    for item in doc["Compound"]:
        (sample,) = item["Sample"]
        stated, prep = sample["purity"]
        check(
            sample["nSampleNm"] == 1
            and stated["eAnalMeth"] == ["Stated by supplier"]
            and stated["nPurityMass"] == 99
            and prep["ePurifMethod"] == ["None used"],
            "different stocks",
            FIX,
        )
    rows = {}
    endpoints = 0
    for group in doc["PureOrMixtureData"]:
        if trial.property_name(group) != trial.SLE:
            continue
        pair = trial.component_ids(group)
        check(len(set(pair)) == len(pair) == 2 and all(k in identities for k in pair), "invalid pair", FIX)
        solids = [p["RegNum"]["nOrgNum"] for p in group["PhaseID"] if p["ePhase"] == "Crystal"]
        check(
            len(solids) == 1
            and solids[0] in pair
            and group["Property"][0]["PropPhaseID"]["ePropPhase"] == "Liquid"
            and all(c["nSampleNm"] == 1 for c in group["Component"]),
            "wrong phase or sample",
            FIX,
        )
        xs = trial.fractions(group, pair, pressure)
        for i, (value, point) in enumerate(zip(xs, group["NumValues"], strict=True), 1):
            key = group["nPureOrMixtureDataNumber"], i
            t = F(str(study.checked_value(group, point)))
            check(key not in rows and 0 <= value <= 1 and t > DT, "invalid observation", FIX)
            if value in (0, 1):
                endpoints += 1
                continue
            if key in (COLD, WARM):
                check(
                    point["PropertyValue"][0]["CombinedUncertainty"]["nCombExpandUncertValue"] == 2,
                    "different temperature uncertainty",
                    FIX,
                )
            rows[key] = Reading(key, pair, solids[0], t, F(str(value)))
    check(
        endpoints == 10
        and len(rows) == 271
        and {r.pair for r in rows.values()} == set(combinations(sorted(identities), 2)),
        "incomplete panel",
        FIX,
    )
    return rows


class Binary:
    """Two active UNIFAC main groups, nonnegative interaction temperatures."""

    def __init__(self, pair, parameters, t_min):
        self.pair = pair
        self.t_min = t_min
        self.parameters = parameters
        self.counts = {k: study.counts(k) for k in pair}
        groups, _ = activity.group_models(pair, self.counts, parameters)
        check(
            len(groups.a) == 2 and all(a >= 0 for row in groups.a for a in row) and t_min > 0,
            "unsupported interaction table",
            "Supply the frozen two-group original UNIFAC parameters.",
        )
        self.pure = activity._group_totals(list(self.counts.values()), parameters["subgroups"])
        self.factors = [
            [activity._boltzmann_bound(F(groups.a[1 - j][j]) / t_min, upper) for j in range(2)]
            for upper in (False, True)
        ]
        self.floor = self.curvature()

    def curvature_bound(self, left, right, *, point_upper=False):
        """Floor for all T >= t_min, or a point ceiling at t_min only."""
        check(
            0 <= left <= right <= 1 and left < 1 and right > 0 and (not point_upper or left == right),
            "invalid curvature interval",
            "Use an interior mole fraction for a point ceiling.",
        )
        (r, q, area), (s, u, other) = self.pure
        points = (left, right)
        v = [x * r + (1 - x) * s for x in points]
        w = [x * q + (1 - x) * u for x in points]
        y = min(right, max(left, F(1, 2)))
        result = 1 / (y * (1 - y)) + ((r - s) / max(v)) ** 2 - 5 * ((r * u - s * q) / min(v)) ** 2 / min(w)
        for a, b, p in zip(area, other, self.factors[point_upper], strict=True):
            # Residual is w f(z), z = A/w, f(z) = -z ln(p + (1-p)z).
            # -f'' decreases with z and p, including the limit at z=0.
            z = min((x * a + (1 - x) * b) / total for x, total in zip(points, w, strict=True))
            d = p + (1 - p) * z
            result -= (a * u - b * q) ** 2 / min(w) ** 3 * (1 - p) * (p + d) / d**2
        return result

    def curvature(self):
        stack = [(F(0), F(1))]
        bounds = []
        for _ in range(256):
            if not stack:
                return min(bounds)
            lo, hi = stack.pop()
            value = self.curvature_bound(lo, hi)
            if value > 0:
                bounds.append(value)
            elif hi - lo <= F(1, 1024):
                return None
            else:
                mid = (lo + hi) / 2
                stack.extend(((lo, mid), (mid, hi)))
        return None

    def stability(self):
        if self.floor is not None:
            return {"pair": self.pair, "lower": outward(self.floor, True)}
        # Refusing monotonicity need not imply instability. Look for an
        # independent negative upper bound, retaining all rows either way.
        grid = [
            (self.curvature_bound(x, x, point_upper=True), x) for x in (F(i, 1000) for i in range(1, 1000))
        ]
        negative = [(value, x) for value, x in grid if value < 0]
        witness = None
        if negative:
            value, x = min(negative)
            witness = {"x_first_per_thousand": int(x * 1000), "upper": outward(value, False)}
        return {
            "pair": self.pair,
            "lower": None,
            "grid_at_minimum_T": len(grid),
            "negative_upper_bounds": len(negative),
            "witness": witness,
        }

    def box(self, row, radius):
        check(
            row.pair == self.pair and row.temperature - DT >= self.t_min and 0 <= radius < 1,
            "outside curvature domain",
            FIX,
        )
        xs = {
            k: (max(0, row.fraction(k) - radius) or None, min(1, row.fraction(k) + radius))
            for k in row.pair
        }
        ts = row.temperature - DT, row.temperature + DT

        def bounds(fractions):
            return activity._group_activity_bounds(self.pair, self.counts, self.parameters, ts, fractions)

        coarse = bounds(xs)
        if self.floor is None:
            return xs, coarse, coarse
        # d ln(a_1)/dx = (1-x) g'', d ln(a_2)/dx = -x g''. Each
        # component uses the opposite corner, retaining its own full T band.
        a, b = self.pair
        left = bounds({a: (xs[a][0],) * 2, b: (xs[b][1],) * 2})
        right = bounds({a: (xs[a][1],) * 2, b: (xs[b][0],) * 2})
        tight = {a: (left[a][0], right[a][1]), b: (right[b][0], left[b][1])}
        return xs, coarse, tight


def _stock_edges(x, y, masses, q, minimum):
    """Worst cold/warm C4 fraction ratio. x and y already include opposite assay errors."""
    m, c, w = masses[4], masses[5], masses[1]
    check(
        0 < x < 1 and 0 < y < 1 and 0 <= q < 1 and 0 < minimum <= min(m, c, w),
        "invalid impurity limits",
        "Check stock purity, molecular masses and the amount of each component.",
    )
    a = 1 - q
    # Per one mole of nominal blend, add maximal diluent from C5 and maximal C4 from C1.
    cold_partner = (1 - x) * (a + q * c / minimum)
    added = (1 - y) * q * w / m
    warm_partner = (1 - y) * a

    def cold(b):
        return x * a / (x * (a + b) + cold_partner)

    def warm(target, b):
        return (y * target + added) / (y * (target + b) + added + warm_partner)

    max_b = q * m / minimum
    independent = cold(max_b) / warm(F(1), F(0))
    # For shared C4 the dependence on b is linear-fractional. Both limiting
    # edges have their minimum at the smallest allowed C4 mass fraction.
    return independent, cold(F(0)) / warm(a, F(0)), cold(max_b) / warm(a, max_b)


def impurity_ratios(x, y, masses, q=F(1, 100), minimum=F(18)):
    """Lower bounds on the cold/warm C4 fraction ratio at fixed purity limits."""
    independent, heavy, light = _stock_edges(x, y, masses, q, minimum)
    return independent, min(heavy, light)


def stock_switch(x, y, masses, gamma_ratio):
    """Bracket the per-stock impurity allowance that could first clear the strict order test."""
    check(
        all(type(v) in (int, F) for v in (x, y, gamma_ratio, masses[1], masses[4], masses[5]))
        and gamma_ratio >= 1,
        "expected exact stock inputs and gamma ratio of at least one",
        FIX,
    )
    nominal, _ = impurity_ratios(x, y, masses, F(0))

    def bracket(shared):
        if nominal < gamma_ratio:
            return {"excluded_through": None, "ordering_possible_at": 0.0}
        lo, hi = F(0), F(1)
        for _ in range(40):
            mid = (lo + hi) / 2
            if impurity_ratios(x, y, masses, mid)[int(shared)] >= gamma_ratio:
                lo = mid
            else:
                hi = mid
        # Even the most diluted C4 stock must be richer in C4 than the
        # most contaminated warm partner for y to be the worst composition.
        check(hi < 1 and (1 - hi) ** 2 * 18 > hi**2 * masses[1], "stock order unresolved", FIX)
        separate, _, light = _stock_edges(x, y, masses, hi, F(18))
        # Give an attainable upper witness. Do not use zero moles of
        # contaminant at nonzero contaminant mass as a possible blend.
        check((light if shared else separate) < gamma_ratio, "missing finite impurity witness", FIX)
        return {"excluded_through": outward(lo, True), "ordering_possible_at": outward(hi, False)}

    return {"independent": bracket(False), "shared_c4": bracket(True)}


def conflicts(rows, boxes):
    """Strict temperature separation only. No inference from a colder crystal label."""
    named = free = 0
    target = []
    for key, warm in rows.items():
        blocked = []
        for species in warm.pair:
            high = boxes[key][species][1]
            if any(
                cold.temperature + 2 * DT < warm.temperature
                and species in cold.pair
                and (low := boxes[other][species][0]) is not None
                and low >= high
                for other, cold in rows.items()
            ):
                blocked.append(species)
        named += warm.crystal in blocked
        free += len(blocked) == 2
        if key == WARM:
            target = blocked
    return {"assigned": named, "unassigned": free, "warm_blocked_components": target}


def gap(cold, warm):
    """Lower ln(a_cold) minus upper ln(a_warm)."""
    return cold[TARGET][0] - warm[TARGET][1]


def corner(model, row, radius, sign):
    """Enclose a realizable *model* value before calling the ordering feasible."""
    z = row.fraction(TARGET) + sign * radius
    t = row.temperature - sign * DT
    check(
        0 < z < 1 and t >= model.t_min and row.pair == model.pair and sign in (-1, 1),
        "invalid activity corner",
        FIX,
    )
    point = {k: ((z if k == TARGET else 1 - z),) * 2 for k in row.pair}
    return activity._group_activity_bounds(row.pair, model.counts, model.parameters, (t, t), point)[TARGET]


def separation(models, cold, warm, radius):
    """Worst log cold/warm ratio. The upper limit uses one explicit pair of corners."""
    first, second = models[cold.pair], models[warm.pair]
    check(
        cold.temperature + 2 * DT < warm.temperature
        and warm.crystal == TARGET
        and first.floor is not None
        and second.floor is not None,
        "unresolved contrast",
        "Separate the temperatures and check the warmer pure phase and convexity of both model liquids.",
    )
    left, right = first.box(cold, radius), second.box(warm, radius)
    loose = gap(left[1], right[1])
    lower = gap(left[2], right[2])
    c = corner(first, cold, radius, -1)
    w = corner(second, warm, radius, 1)
    check(loose <= lower == c[0] - w[1] <= c[1] - w[0], "inconsistent corner bounds", FIX)
    return loose, lower, c[1] - w[0]


def threshold(models, cold, warm):
    """Bracket loss of this necessary inequality, never a fit or a phase boundary."""
    lo, hi = F(0), F(1, 10)
    if separation(models, cold, warm, lo)[1] <= 0 or separation(models, cold, warm, hi)[2] >= 0:
        return None
    for _ in range(12):
        mid = (lo + hi) / 2
        _, low, high = separation(models, cold, warm, mid)
        if low > 0:
            lo = mid
        elif high < 0:
            hi = mid
        else:
            return None
    return {
        "excluded_through": outward(lo, True),
        "ordering_possible_at": outward(hi, False),
        "ln_ratio_lower_at_exclusion": outward(separation(models, cold, warm, lo)[1], True),
        "ln_ratio_upper_at_corner": outward(separation(models, cold, warm, hi)[2], False),
    }


def panel(rows, parameters, masses):
    cold, warm = rows[COLD], rows[WARM]
    check(
        cold.pair == (4, 5) and warm.pair == (1, 4) and warm.crystal == TARGET,
        "different target states",
        FIX,
    )
    keys = sorted({v.pair for v in rows.values()})
    models = {
        pair: Binary(pair, parameters, min(r.temperature - DT for r in rows.values() if r.pair == pair))
        for pair in keys
    }
    scores = []
    for radius in RADII:
        boxes = {key: models[row.pair].box(row, radius) for key, row in rows.items()}
        arms = {
            label: conflicts(rows, {key: b[i] for key, b in boxes.items()})
            for i, label in enumerate(("ideal", "unifac_unsplit", "unifac"))
        }
        x = cold.fraction(TARGET) - radius
        y = warm.fraction(TARGET) + radius
        independent, shared = impurity_ratios(x, y, masses)
        loose, lower, upper = separation(models, cold, warm, radius)
        result = {
            "x_half_width": float(radius),
            "pooled": arms,
            "gamma_ratio_required_above": outward(x / y, True),
            "independent_stocks_above": outward(independent, True),
            "shared_c4_stock_above": outward(shared, True),
            "unifac_unsplit_lower": outward(loose, True),
            "unifac_min_log_ratio": [outward(lower, True), outward(upper, False)],
            "unifac_conflict": lower > 0,
        }
        if lower > 0:
            alpha = activity._boltzmann_bound(lower, True)
            result.update(
                warm_solid_activity_upper=outward(alpha, False),
                required_warm_stabilization_J_mol_lower=outward(
                    F(R) * (warm.temperature - DT) * lower, True
                ),
                independent_relative_error_below=outward((1 - alpha) / (1 + alpha), True),
            )
        scores.append(result)
    stress_x = cold.fraction(TARGET) - RADII[-1]
    stress_y = warm.fraction(TARGET) + RADII[-1]
    return report(
        doi=study.trial.ACIDS,
        post_reveal=True,
        writes_to_chemdb=False,
        pressure_Pa=study.PRESSURE,
        cold=COLD,
        warm=WARM,
        temperature_half_width_K=int(DT),
        interiors=len(rows),
        minimum_gap_K=outward(warm.temperature - cold.temperature - 2 * DT, True),
        curvature=[model.stability() for model in models.values()],
        tests=scores,
        composition_threshold=threshold(models, cold, warm),
        stock_limits={
            "x_half_width": float(RADII[-1]),
            "equal_activity_coefficients": stock_switch(stress_x, stress_y, masses, F(1)),
            "ratio_1_2649": stock_switch(stress_x, stress_y, masses, F("1.2649")),
        },
        basis="Conditional on equilibrium at common pressure, stable pure C4 last at the warm "
        "point and positive pure fusion heat. Stock sensitivities apply to the fraction "
        "ratio alone. No independent chemical potentials, lot assays or phase confirmation.",
    )


def run():
    check(__debug__, "archived input checks disabled", "Use Python without -O or -OO.")
    trial = study.trial
    raw = study.pinned(trial.ROOT / "j.fluid.2018.12.035.json", trial.SOURCES[trial.ACIDS][0])
    rows = observations(study.document(raw))
    parameters = study.activity_inputs(
        {"CH3": "[1]CH2", "CH2": "[1]CH2", "COOH": "[20]COOH", "HCOOH": "[20]COOH"}
    )
    masses = {}
    for k in (1, 4, 5):
        cas, digest = trial.WEBBOOK[k - 1]
        page = study.read_page(trial.ROOT / f"C{cas}.html", digest)
        values = re.findall(r"Molecular weight</a>:</strong> ([\d.]+)", page)
        check(len(values) == 1, "missing molar mass", "Check the matching WebBook record.")
        masses[k] = F(values[0])
    return panel(rows, parameters, masses)


def main():
    try:
        check(
            len(sys.argv) == 1, "unexpected arguments", "Run the fixed replay from the archive directory."
        )
        result = run()
    except DomainError as error:
        result = error.detail
    except (AssertionError, ArithmeticError, KeyError, OSError, TypeError, ValueError):
        result = DomainError(
            "missing or changed acid archive",
            "Check the pinned ThermoML, original UNIFAC and WebBook sources in quarantine.",
        ).detail
    print(json.dumps(result, allow_nan=False, sort_keys=True, indent=2))
    return 2 if "refusal" in result else 0


if __name__ == "__main__":
    sys.exit(main())
