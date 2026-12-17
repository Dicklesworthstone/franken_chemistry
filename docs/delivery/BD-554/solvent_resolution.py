"""Post-reveal bounds on the calorimetry precision needed to distinguish two response shapes."""
from fractions import Fraction
from itertools import combinations, product
from math import ceil, floor
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
import solvent_curvature as curvature
from solvent_density import study
from thermal_equilibrium import outward
from thermal_estimates import check, mw, report
from thermal_panel import calorimetry_design, calorimetry_precision


def design(data):
    """Use the locked projection alone. Offer new readings at density knots."""
    study.locked(data, curvature.INPUTS)
    return report(panels={s: {t: calorimetry_design(**{k: v for k, v in args.items() if k != "feeds"})
                               for t, args in group.items()} for s, group in data.items()},
                  inputs=curvature.INPUTS, basis="Post-reveal experimental design using density only.")


def _affine_volumes(xs, temperatures, bands):
    """One volume per feed and temperature at one pressure, strictly inside the rounding bins."""
    keys = list(product(xs, temperatures))
    base = [bands[k][0] for k in keys]
    # Coordinates are volume increments above the lower limits, then
    # a common slack. Positive slack avoids any rounding tie convention.
    rows, rhs = [], []
    n = len(keys)
    for i, k in enumerate(keys):
        for sign in (1, -1):
            row = [0]*(n+1)
            row[i], row[-1] = sign, 1
            rows.append(row)
            rhs.append(bands[k][1]-base[i] if sign > 0 else 0)
    # Require the second difference at each bath to be affine in feed.
    # This is stronger than requiring only its pressure integral to be affine.
    for x, t in product(xs[1:-1], temperatures[1:-1]):
        w = (x-xs[0])/(xs[-1]-xs[0])
        row = [0]*n
        for z, coeff in ((xs[0], w-1), (x, 1), (xs[-1], -w)):
            i = keys.index((z, t))
            row[i-1:i+2] = [coeff, -2*coeff, coeff]
        value = -mw["dot"](row, base)
        rows.extend([row+[0], [-a for a in row]+[0]])
        rhs.extend([value, -value])
    points = mw["region_extrema"](rows, rhs, [0]*n+[1], iter(range(5000)))
    if points is None or not points[1][-1]:
        return None
    return {k: base[i]+points[1][i] for i, k in enumerate(keys)}


def rounding_witness(group):
    """Can one rounded grid remove every pressure contrast, including shared temperatures?"""
    cells = {}
    for args in group.values():
        m, n = (Fraction(str(args["molar_mass_g_mol"][k])) for k in args["pair"])
        for profile in args["profiles"]:
            x = Fraction(str(profile["x_first"]))
            for row in profile["isobars"]:
                for t, (lo, hi) in zip(args["T_K"], row["density_kg_m3"], strict=True):
                    key = x, Fraction(str(t)), row["pressure_Pa"]
                    density = (Fraction(str(lo))+Fraction(str(hi)))/2
                    cell = 1000*(x*m+(1-x)*n), density
                    check(cells.setdefault(key, cell) == cell, "inconsistent shared reading")
    xs, ts, ps = [sorted({k[i] for k in cells}) for i in range(3)]
    check(cells.keys() == set(product(xs, ts, ps)) and len({b-a for a, b in zip(ts, ts[1:])}) == 1,
          "expected complete, evenly spaced temperature data")
    radius = Fraction(1, 20)
    largest = Fraction(0)
    for p in ps:
        bands = {(x, t): (mass/(d+radius), mass/(d-radius))
                 for (x, t, q), (mass, d) in cells.items() if q == p}
        volumes = _affine_volumes(xs, ts, bands)
        if volumes is None:
            return dict(cells=len(cells), status="unresolved")
        for (x, t), v in volumes.items():
            mass, d = cells[x, t, p]
            largest = max(largest, abs(mass/v-d))
        for a, b, c in zip(ts, ts[1:], ts[2:]):
            delta = {x: volumes[x, a]-2*volumes[x, b]+volumes[x, c] for x in xs}
            slopes = {(delta[x]-delta[xs[0]])/(x-xs[0]) for x in xs[1:]}
            check(len(slopes) == 1, "inconsistent volume curvature")
    check(largest < radius, "rounding witness outside the open bin")
    return dict(cells=len(cells), status="compatible", max_change_kg_m3=outward(largest, False))


def calibration(data):
    """Precision scenarios at fixed density centers. No measured Cp enters."""
    study.locked(data, curvature.INPUTS)
    results = {}
    for solvent, group in data.items():
        grids = {t: {k: v for k, v in args.items() if k != "feeds"} for t, args in group.items()}
        if len(grids) == 2:
            first, last = sorted(grids)
            grids["paired"] = dict(grids[first], adjacent={k: grids[last][k] for k in ("T_K", "profiles")})
        panels = {}
        for t, args in grids.items():
            panels[t] = {name: calorimetry_precision(**args, shared_offset_kg_m3=.65, reading_error_kg_m3=r,
                                                      Cp_error_J_mol_K=cp)
                         for name, r, cp in (("shared", 0, 0), ("rounding", .05, 0), ("finer", .04, 0),
                                             ("extra_digit", .005, .01))}
        results[solvent] = dict(panels=panels, joint_rounding=rounding_witness(group))
    return report(studies=results, inputs=curvature.INPUTS,
                  basis="Post-reveal design scenarios. Assume nearest 0.1 kg/m3 for the rounding test. "
                        "The joint witness uses zero shared shift. No measured covariance or coverage claim.")


def calibration_screen():
    for s, src in curvature.SOURCES.items():
        doc = study.nap.paper(*src)
        grid, = (g for g in doc["PureOrMixtureData"] if g["nPureOrMixtureDataNumber"] == curvature.DENSITY[s][0])
        for row in grid["NumValues"]:
            v, = row["PropertyValue"]
            d = v["nPropValue"]
            check(v["nPropDigits"] == 4 and 100 <= d < 1000 and 10*d % 1 == 0, "changed density resolution")
    return calibration(curvature.inputs())


def line_fit(cells):
    """Least common band multiplier for a line, with a constructive witness.

    At each x we require y-u*r <= intercept+slope*x <= y+u*r.
    Each triple must allow its middle point on the chord of its outer
    points. This suffices by Helly's theorem for strips in two dimensions.
    """
    xs = sorted(cells)
    check(len(xs) >= 3 and all(u > 0 for _, u in cells.values()), "need three distinct feeds with positive bands")
    radius = Fraction(0)
    for a, x, b in combinations(xs, 3):
        ya, ua = cells[a]
        y, u = cells[x]
        yb, ub = cells[b]
        dev = abs((b-a)*y-(b-x)*ya-(x-a)*yb)
        radius = max(radius, dev/((b-a)*u+(b-x)*ua+(x-a)*ub))

    # The least possible slope lets the upper limit at a reach the
    # lower limit at b for every pair. Then intersect intercept ranges.
    lo = {x: y-radius*u for x, (y, u) in cells.items()}
    hi = {x: y+radius*u for x, (y, u) in cells.items()}
    slope = max((lo[b]-hi[a])/(b-a) for a, b in combinations(xs, 2))
    offset = max(lo[x]-slope*x for x in xs)
    check(all(lo[x] <= offset+slope*x <= hi[x] for x in xs), "no consistent line witness")
    return radius, offset, slope


def bounds(cells):
    """After subtracting a shape, require Cp(x,p) = common(x) + line_p(x)."""
    cells = {(Fraction(x), p): (Fraction(y), Fraction(u)) for (x, p), (y, u) in cells.items()}
    xs = sorted({x for x, _ in cells})
    ps = sorted({p for _, p in cells})
    check(len(ps) >= 2 and cells.keys() == set(product(xs, ps)) and all(u > 0 for _, u in cells.values()),
          "need a complete pressure grid with positive bands")
    # Any two columns must differ by a line, even if all cells can move.
    lower = Fraction(0)
    for p, q in combinations(ps, 2):
        changes = {}
        for x in xs:
            a, u = cells[x, p]
            b, v = cells[x, q]
            changes[x] = b-a, u+v
        lower = max(lower, line_fit(changes)[0])

    # One feasible common profile suffices for an upper bound. Centering
    # across pressure is invariant to adding arbitrary lines in each column.
    common = {x: sum(cells[x, p][0] for p in ps)/len(ps) for x in xs}
    upper = Fraction(0)
    for p in ps:
        deviations = {x: (cells[x, p][0]-common[x], cells[x, p][1]) for x in xs}
        r, offset, slope = line_fit(deviations)
        check(all(abs(common[x]+offset+slope*x-cells[x, p][0]) <= r*cells[x, p][1] for x in xs),
              "inconsistent shared cell")
        upper = max(upper, r)
    check(lower <= upper, "inconsistent band bounds")
    # Status uses exact comparisons. Round the printed bounds outwards.
    return dict(necessary=floor(lower*10**6)/10**6, sufficient=ceil(upper*10**6)/10**6,
                status="compatible" if upper <= 1 else "excluded" if lower > 1 else "unresolved")


def diagnostic():
    data = curvature.inputs()
    forecast = study.locked(curvature.predict(data), curvature.FORECAST)
    results = {}
    for solvent, source in curvature.SOURCES.items():
        readings = curvature.panel(study.nap.paper(*source), solvent, heat=True, reveal=True)
        results[solvent] = {}
        for t, args in data[solvent].items():
            xs = [Fraction(str(x)) for x in args["feeds"]]
            cells = {(Fraction(z), p): (Fraction(v), Fraction(u)) for (z, temp, p), (v, u) in readings.items()
                     if str(temp) == t and z in xs}
            check(cells.keys() == set(product(xs, curvature.TARGETS)), "missing shared calorimetry")
            # A chord contrast represents the whole equivalence class up to
            # adding a line. Choose zero at both anchors and at first pressure.
            corrected = cells.copy()
            for row in forecast[solvent][t]["path"]:
                key = Fraction(str(row["x_first"])), Fraction(row["pressure_Pa"], 1000)
                v, u = cells[key]
                corrected[key] = v-Fraction(str(row["estimate"])), u
            results[solvent][t] = dict(zero=bounds(cells), density=bounds(corrected))
    return report(panels=results, forecast=curvature.FORECAST,
                  basis="Exposed sensitivity. Fraction of reported Cp half-widths needed for one common grid "
                        "per shape. Lower bound from all pressure pairs, upper from one shared profile. "
                        "Individual bands, fixed density estimates, arbitrary affine shifts per pressure. "
                        "No covariance or joint coverage claim.")


if __name__ == "__main__":
    if sys.argv[1:] == ["design"]:
        result = design(study.trial.melt_window.document(sys.stdin))
    elif sys.argv[1:] == ["screen"]:
        result = design(curvature.inputs())
    elif sys.argv[1:] == ["precision"]:
        result = calibration(study.trial.melt_window.document(sys.stdin))
    elif sys.argv[1:] == ["calibration"]:
        result = calibration_screen()
    elif not sys.argv[1:]:
        result = diagnostic()
    else:
        raise SystemExit("expected design, screen, precision, calibration or no arguments")
    sys.stdout.buffer.write(study.trial.encode(result))
