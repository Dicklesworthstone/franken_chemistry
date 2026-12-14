"""Replay Fantucci, Goia, Perino & Serra (2018), Mendeley Data 10.17632/ygxk82g498.1.

Nominal properties from the workbook, Tables 1 and 2 (CC BY 4.0). The original
forecasts were frozen before scoring. Replays are retrospective comparisons.
"""
import argparse
from hashlib import sha256
import json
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


def predict(wax, forcing, relaxation=None):
    # Repeat the plate history twice before evaluating the third cycle.
    knots = [[t + cycle*172800, a, b] for cycle in range(3) for t, a, b in forcing]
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
        series = slab["simulate"](layers, knots, 111./scale, 0.)["history"][-len(forcing):]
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


def replay(path, relaxation=None):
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
    return result


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("dataset", help="original Dataset.txt from Mendeley Data 10.17632/ygxk82g498.1")
    cli.add_argument("--relaxation", help="Retrospective only. JSON with melt_s, freeze_s and source")
    args = cli.parse_args()
    try:
        rates = slab["common"]["read_optional"](args.relaxation)
        print(json.dumps(replay(args.dataset, rates), allow_nan=False))
    except (OSError, ArithmeticError, TypeError, ValueError, RuntimeError) as err:
        print(json.dumps(dict(refusal="FCHEM-RUNG-OUT-OF-DOMAIN", reason=str(err), admitted=False, grants=[],
                              repair="Check original data bytes and plate histories before scoring.")))
        raise SystemExit(2) from err
