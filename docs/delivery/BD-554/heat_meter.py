"""Replay Fantucci, Goia, Perino & Serra (2018), Mendeley Data 10.17632/ygxk82g498.1.

Nominal properties from the workbook, Tables 1 and 2 (CC BY 4.0). The original
forecasts were frozen before scoring. Replays are retrospective comparisons.
"""
import argparse
from hashlib import sha256
from itertools import accumulate, pairwise
import json
from math import fsum, isfinite
from pathlib import Path
import runpy

import numpy as np

slab = runpy.run_path(str(Path(__file__).with_name("slab.py")))
check = slab["check"]
DATA = "8a10d12e6831e28c364cffa6f7c6090eefc8b536968333ea09a925bf6f32f94d"
FORECAST = "ef6704f0edc06449815f43e2d5ed742b4b0002c65a3982146ff4e3aa3ecefb64"
TESTS = ("RT28HC-12K", "RT28HC-6K", "SP26E-12K", "SP26E-6K")
CHANNELS = ("core_K", "upper_K", "lower_K", "upper_magnitude_W_m2", "lower_magnitude_W_m2")
METHODS = ("sensible", "equilibrium", "branches", "refined")


def specimen(wax, model, refinement):
    """Fixed volume and solid density. Approximate the webs by parallel conduction."""
    initial = 273.15 + (28 if wax else 26)

    def layer(name, mm, n, k, rho, cp):
        return dict(name=name, thickness_m=mm*.001, cells=n*refinement, k_W_mK=k,
                    rho_kg_m3=rho, cp_J_kgK=cp, initial_K=initial)

    plaster = layer("upper", 12.5, 8, .19, 720., 1090.)
    wall = layer("skin1", .5, 1, .205, 1200., 1200.)
    volume = 9/9.5
    density = 880 if wax else 1500
    rho = volume*density + (1-volume)*1200
    w = volume*density/rho
    core = layer("core", 9, 10, volume*(.2 if wax else .6)+(1-volume)*.205, rho, w*2000+(1-w)*1200)
    if model != "sensible":
        # Subtract the 15 K sensible contribution from quoted storage.
        capacity = w*((250 if wax else 180)-15*2)
        core["melt"] = [[initial-1, 0], [initial+1, capacity]]
        core["initial_J_g"] = capacity*.5
        if model == "branches" and not wax:
            core["freeze"] = [[297.15, 0], [298.15, capacity]]
    return [plaster, wall, core, dict(wall, name="skin2"), dict(plaster, name="lower")]


def last_cycle(layers, forcing, scale):
    """Repeat the same 48 h boundary history twice before reading the third cycle."""
    knots = [[t + cycle*172800, a, b] for cycle in range(3) for t, a, b in forcing]
    return slab["simulate"](layers, knots, 111./scale, 0.)["history"][-len(forcing):]


def predict(wax, forcing, relaxation=None):
    out = {}
    for method in METHODS:
        if method == "branches" and wax and relaxation is None:
            out[method] = out["equilibrium"]
            continue
        scale = 2 if method == "refined" else 1
        layers = specimen(wax, "branches" if scale == 2 else method, scale)
        if relaxation is not None and method in ("branches", "refined"):
            core, = (layer for layer in layers if layer["name"] == "core")
            core["relaxation"] = relaxation
        series = last_cycle(layers, forcing, scale)
        out[method] = [[r["layers"]["core"]["center_K"]-273.15, r["layers"]["skin1"]["front_K"]-273.15,
                        r["layers"]["skin2"]["rear_K"]-273.15, r["front_W_m2"], r["rear_W_m2"]]
                       for r in series]
    return out


def score(forecasts, observed):
    def magnitudes(rows):
        # Inspect the supplied samples before converting them to floats.
        values = slab["numeric_rows"](rows, len(CHANNELS)).T
        check(len(values) > 0, "empty panel trace")
        values[:, 3:] = abs(values[:, 3:])
        return values

    check(forecasts.keys() == set(METHODS), "expected one trace per panel model")
    target = magnitudes(observed)
    result = dict(count=len(target))
    predictions = {k: magnitudes(forecasts[k]) for k in METHODS}
    for k, prediction in predictions.items():
        check(prediction.shape == target.shape, "unpaired measurements")
        error = prediction-target
        result[k] = dict(mae=dict(zip(CHANNELS, abs(error).mean(axis=0))),
                         peak_core_K=abs(error[:, 0]).max(), bias_core_K=error[:, 0].mean())
    base, model = (result[k]["mae"]["core_K"] for k in ("sensible", "branches"))
    check(base > 0, "no positive baseline error")
    result["reduction"] = 1-model/base
    result["meets_both"] = bool(model <= 1 and result["reduction"] >= .25)
    result["mesh_mae"] = dict(zip(CHANNELS, abs(predictions["branches"]-predictions["refined"]).mean(axis=0)))
    return result


def score_panels(forecasts, targets, matches_frozen_bytes):
    check(forecasts.keys() == set(range(len(TESTS))) and len(targets) == len(TESTS),
          "unpaired panel cases")
    cases = {name: score(forecasts[i], targets[i]) for i, name in enumerate(TESTS)}
    # Always pair the pooled rows by test index, independent of insertion order.
    combined = {k: np.concatenate([forecasts[i][k] for i in range(len(TESTS))]) for k in METHODS}
    pooled = score(combined, np.concatenate(targets))
    if not matches_frozen_bytes:
        for report in [*cases.values(), pooled]:
            report["meets_both"] = None
        return cases, pooled, None
    return cases, pooled, sum(c["meets_both"] for c in cases.values())


def storage_check(layers, forcing, core_K):
    """Post-reveal diagnostic for the sensor at the midpoint of thermal resistance.

    Integrate the 1D heat equation in time. In resistance coordinates the
    mean temperature is a straight line between mean plate temperatures
    plus a term from the change in stored heat. The Dirichlet Green function
    min(r,s)*(R-max(r,s))/R is at most R/4 anywhere in the column.
    """
    t, front, rear = np.asarray(forcing, dtype=float).T
    dt = np.diff(t)
    core = np.asarray(core_K, dtype=float)
    check(core.shape == t.shape and len(dt) and min(dt) > 0
          and np.isfinite([t, front, rear, core]).all(), "need aligned plate and core temperatures")
    # The measured samples stand in for continuous signals by linear interpolation.
    gap = (front+rear)/2-core
    mean = np.dot(dt, (gap[1:]+gap[:-1])/2)/(t[-1]-t[0])
    low, high = min(min(front), min(rear)), max(max(front), max(rear))
    resistance = capacity = 0.
    for spec in layers:
        layer = slab["Layer"](**spec)
        check(low <= layer.initial <= high, "initial state exceeds the assumed temperature span")
        resistance += layer.contact + 2*layer.n*layer.half
        capacity += layer.n*layer.mass*(layer.cp*(high-low)+layer.capacity)
    limit = resistance*capacity/(4*(t[-1]-t[0]))
    return dict(mean_plate_minus_core_K=mean, storage_limit_K=limit,
                excess_K=max(0., abs(mean)-limit), temperature_span_K=high-low,
                resistance_m2K_W=resistance, capacity_J_m2=capacity)


def midpoint_budget(layers, low, high):
    """Integrate the midpoint Green function against each layer's storage span."""
    check(1 <= len(layers) <= 2048 and len(layers) % 2 == 1, "need a central layer")
    stack = [slab["Layer"](**spec) for spec in layers]
    widths = [2*p.n*p.half for p in stack]
    check(all(p.contact == 0 for p in stack) and widths == widths[::-1],
          "need symmetric resistance widths and no contact jumps")
    check(all(low <= p.initial <= high for p in stack), "initial state exceeds the assumed temperature span")
    # At r=R/2 the weight of storage at s is min(s, R-s)/2. It is linear
    # through each outer layer and triangular about the central layer's middle.
    middle = len(stack)//2
    weights = []
    left = 0.
    for width in widths[:middle]:
        weights.append(left/2+width/4)
        left += width
    weights = weights + [left/2+widths[middle]/8] + weights[::-1]
    budget = fsum(w*p.n*p.mass*(p.cp*(high-low)+p.capacity) for w, p in zip(weights, stack, strict=True))
    check(isfinite(budget), "nonfinite storage budget")
    return budget


def minimum_budget(times, areas):
    """Smallest window budget possible with any one constant correction.

    Let S be the cumulative integral. The worst corrected window is the
    range of S(t)-b*t. Subtracting a line preserves every vertical gap
    between a point and a chord spanning it, so each gap is a lower bound.
    At the widest vertical slice of the convex hull, parallel supporting
    lines touch an edge and an opposite vertex. The edge slope attains
    the bound. Only the knots spanned by each hull edge need inspection.
    """
    total = list(accumulate(areas, initial=0.))

    def slope(i, j):
        value = (total[j]-total[i])/(times[j]-times[i])
        check(isfinite(value), "nonfinite storage slope")
        return value

    last = len(times)-1
    bias, gap, knots = slope(0, last), 0., None
    for sign in (1, -1):
        hull = []
        for k in range(len(times)):
            while len(hull) >= 2 and sign*slope(hull[-2], hull[-1]) >= sign*slope(hull[-1], k):
                hull.pop()
            hull.append(k)
        for i, j in pairwise(hull):
            b = slope(i, j)
            for k in range(i+1, j):
                distance = abs((total[k]-total[i])-b*(times[k]-times[i]))
                if distance > gap:
                    bias, gap, knots = b, distance, [i, k, j]
    corrected = [s-bias*(t-times[0]) for t, s in zip(times, total, strict=True)]
    attained = max(corrected)-min(corrected)
    check(isfinite(gap) and all(map(isfinite, corrected)) and isfinite(attained), "nonfinite storage fit")
    return dict(knots=knots, witness_K_s=gap, correction_K=bias, attained_K_s=attained)


def window_check(layers, forcing, core_K):
    """Necessary storage bounds on a constant added to the measured center temperature."""
    check(2 <= len(forcing) == len(core_K) <= 1024, "need 2 to 1024 paired times")
    times, front, rear = slab["numeric_rows"](forcing, 3).tolist()
    check(times[0] >= 0 and all(a < b for a, b in pairwise(times)), "need increasing times")
    check(min(front+rear) > 0 and all(slab["positive"](v) for v in core_K), "need positive kelvin")
    # Every window can inherit stored energy from before it. Use the plate
    # envelope of the whole experiment even for short, nearly isothermal windows.
    budget = midpoint_budget(layers, min(front+rear), max(front+rear))
    gap = [a/2+b/2-float(c) for a, b, c in zip(front, rear, core_K, strict=True)]
    areas = [(b-a)*(x/2+y/2) for (a, b), (x, y) in zip(pairwise(times), pairwise(gap), strict=True)]
    lower = upper = None
    violations = 0
    for start in range(len(areas)):
        integral = 0.
        for end in range(start+1, len(times)):
            integral += areas[end-1]
            duration = times[end]-times[start]
            # |integral - correction * duration| <= budget, endpoints included.
            lo, hi = (integral-budget)/duration, (integral+budget)/duration
            check(isfinite(lo) and isfinite(hi), "nonfinite storage window")
            violations += abs(integral) > budget
            if lower is None or lo > lower["correction_K"]:
                lower = dict(start=start, end=end, duration_s=duration, correction_K=lo)
            if upper is None or hi < upper["correction_K"]:
                upper = dict(start=start, end=end, duration_s=duration, correction_K=hi)
    return dict(windows=len(times)*len(areas)//2, violations_at_zero=violations,
                budget_K_s=budget, lower=lower, upper=upper, interval_K=intersection(lower, upper),
                minimum_budget=minimum_budget(times, areas))


def intersection(lower, upper):
    lo, hi = lower["correction_K"], upper["correction_K"]
    return [lo, hi] if lo <= hi else None


def panel_windows(plates, targets):
    reports = {name: window_check(specimen(i < 2, "branches", 1), plates[i],
                                  [v[0]+273.15 for v in targets[i]]) for i, name in enumerate(TESTS)}
    lower = max(reports, key=lambda k: reports[k]["lower"]["correction_K"])
    upper = min(reports, key=lambda k: reports[k]["upper"]["correction_K"])
    return dict(cases=reports, lower_case=lower, upper_case=upper,
                shared_interval_K=intersection(reports[lower]["lower"], reports[upper]["upper"]))


def separated(wax, plates, interfaces, scale, relaxation=None):
    """Drive three disjoint slabs. Inputs contain boundary temperatures in K only."""
    check(scale in (1, 2) and type(scale) is int, "use the panel grid or its refinement")
    t, front, rear = slab["numeric_rows"](plates, 3)
    clock, upper, lower = slab["numeric_rows"](interfaces, 3)
    check(2 <= len(t) <= 1024 and np.array_equal(t, clock) and t[0] == 0 and t[-1] < 172800
          and np.all(np.diff(t) > 0), "align plate and interface times in a 48 h cycle")
    check(min(front) > 0 and min(rear) > 0 and min(upper) > 0 and min(lower) > 0,
          "need positive plate and interface kelvin")
    top, skin1, core, skin2, bottom = specimen(wax, "branches", scale)
    if relaxation is not None:
        core["relaxation"] = relaxation
    insert = last_cycle([skin1, core, skin2], interfaces, scale)
    sensible = last_cycle(specimen(wax, "sensible", scale)[1:-1], interfaces, scale)
    # Both boards run from the outer plate toward the insert. At the lower
    # interface, inward heat is the negative of the insert's rear flux.
    a = last_cycle([top], list(zip(t, front, upper, strict=True)), scale)
    b = last_cycle([bottom], list(zip(t, rear, lower, strict=True)), scale)
    return dict(core=np.array([r["layers"]["core"]["center_K"]-273.15 for r in insert]),
                sensible=np.array([r["layers"]["core"]["center_K"]-273.15 for r in sensible]),
                upper=np.array([r["front_W_m2"] for r in a]),
                lower=np.array([r["front_W_m2"] for r in b]),
                upper_jump=np.array([p["rear_W_m2"]-q["front_W_m2"] for p, q in zip(a, insert, strict=True)]),
                lower_jump=np.array([p["rear_W_m2"]+q["rear_W_m2"] for p, q in zip(b, insert, strict=True)]))


def interface_score(base, fine, observed):
    """Only center temperature and plate fluxes remain outcomes in this comparison."""
    center, _, _, upper, lower = slab["numeric_rows"](observed, len(CHANNELS))

    def describe(run):
        check(all(v.shape == center.shape and np.isfinite(v).all() for v in run.values()),
              "unpaired panel predictions")
        error = run["core"]-center
        out = dict(core_mae_K=abs(error).mean(), core_bias_K=error.mean(), peak_core_K=abs(error).max(),
                   sensible_mae_K=abs(run["sensible"]-center).mean())
        for name, flux in (("upper", upper), ("lower", lower)):
            inward = run[name]
            out[name] = dict(magnitude_mae_W_m2=abs(abs(inward)-abs(flux)).mean(),
                             if_positive_inward_mae_W_m2=abs(inward-flux).mean(),
                             if_positive_outward_mae_W_m2=abs(inward+flux).mean(),
                             mean_abs_interface_jump_W_m2=abs(run[name+"_jump"]).mean())
        return out

    return dict(count=len(center), branches=describe(base), refined=describe(fine),
                mesh_core_mae_K=abs(base["core"]-fine["core"]).mean())


def interface_replay(plates, targets, relaxation=None):
    check(len(plates) == len(targets) == len(TESTS), "need all four panel histories")
    cases, runs = {}, {1: [], 2: []}
    for i, (name, forcing, rows) in enumerate(zip(TESTS, plates, targets, strict=True)):
        center, top, bottom, _, _ = slab["numeric_rows"](rows, len(CHANNELS))
        times = slab["numeric_rows"](forcing, 3)[0]
        check(len(times) == len(center), "unpaired panel history")
        interfaces = list(zip(times, top+273.15, bottom+273.15, strict=True))
        for scale in runs:
            runs[scale].append(separated(i < 2, forcing, interfaces, scale, relaxation))
        case = interface_score(runs[1][-1], runs[2][-1], rows)
        case["insert_storage"] = window_check(specimen(i < 2, "branches", 1)[1:-1], interfaces, center+273.15)
        cases[name] = case

    def pool(group):
        return {k: np.concatenate([run[k] for run in group]) for k in group[0]}

    return dict(cases=cases, pooled=interface_score(pool(runs[1]), pool(runs[2]), np.concatenate(targets)))


def replay(path, relaxation=None, *, storage_windows=False, interfaces=False):
    data = Path(path).read_bytes()
    check(sha256(data).hexdigest() == DATA, "expected version 1 Dataset.txt, original bytes")
    rows = [line.split("\t") for line in data.decode("latin1").splitlines()[3:] if line.split("\t")[0].strip()]
    check(len(rows) == 260, "incomplete time series")

    def number(row, j):
        return float(row[j].replace(",", "."))

    columns = (2, 9, 16, 23)
    plates = [[[number(row, 0), number(row, j)+273.15, number(row, j+1)+273.15] for row in rows]
              for j in columns]
    forecasts = {i: predict(i < 2, forcing, relaxation) for i, forcing in enumerate(plates)}
    digest = sha256(json.dumps(forecasts, allow_nan=False).encode()).hexdigest()
    targets = [[[number(row, j+k) for k in (4, 5, 6, 2, 3)] for row in rows] for j in columns]
    # Only the original model and original bytes can receive frozen marks.
    cases, pooled, passing = score_panels(forecasts, targets, relaxation is None and digest == FORECAST)
    diagnostics = {name: storage_check(specimen(i < 2, "branches", 1), plates[i],
                                       [v[0]+273.15 for v in targets[i]]) for i, name in enumerate(TESTS)}
    result = dict(colour="Estimated", admitted=False, grants=[], forecast_sha256=digest,
                  matches_frozen_bytes=digest == FORECAST, cases=cases, pooled=pooled,
                  passing_cases=passing, posthoc_storage=diagnostics)
    if relaxation is not None:
        result.update(retrospective_relaxation=relaxation)
    if storage_windows:
        result["posthoc_windows"] = panel_windows(plates, targets)
    if interfaces:
        result["posthoc_interfaces"] = interface_replay(plates, targets, relaxation)
    return result


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("dataset", help="original Dataset.txt from Mendeley Data 10.17632/ygxk82g498.1")
    cli.add_argument("--relaxation", help="Retrospective only. JSON with melt_s, freeze_s and source")
    cli.add_argument("--storage-windows", action="store_true",
                     help="Retrospective storage bounds on a constant added to the core reading")
    cli.add_argument("--interfaces", action="store_true",
                     help="Retrospectively drive each board and the insert from measured interface temperatures")
    args = cli.parse_args()
    try:
        rates = slab["common"]["read_optional"](args.relaxation)
        print(json.dumps(replay(args.dataset, rates, storage_windows=args.storage_windows,
                                interfaces=args.interfaces), allow_nan=False))
    except (OSError, ArithmeticError, TypeError, ValueError, RuntimeError) as err:
        print(json.dumps(dict(refusal="FCHEM-RUNG-OUT-OF-DOMAIN", reason=str(err), admitted=False, grants=[],
                              repair="Check original data bytes and plate histories before scoring.")))
        raise SystemExit(2) from err
