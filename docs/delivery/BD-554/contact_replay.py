"""Replay the robot trials from Healthcare-Robotics/thermal-ambiguity-ToH.

Bhattacharjee, Clever, Wade & Kemp, IEEE Transactions on Haptics (2021).
Pinned robot_study/test at 70dbe35c6096b3793ed0565656d6ff2a30fdcf5a.
"""
import argparse
from hashlib import sha256
import json
from pathlib import Path
import pickletools
import runpy

import numpy as np

sensor = runpy.run_path(str(Path(__file__).with_name("sensor.py")))
check = sensor["check"]
FILES = "b23ceb6452571c3a0b5e4e9f5304290b2c246d853488f9825910cc56a09367c2"
FROZEN = "4bfd91eb59fa38e0b01ee123343195611dad70a253206ba719539027f1c315c7"
TIMES = np.arange(1, 1001)*.005


def robot_data(root):
    """Check the exact file set before extracting numeric buffers. Never unpickle."""
    files = sorted(root.glob("R_*/*.pkl"))
    check(len(files) == 270, "expected exactly 270 robot trial files")
    digest = sha256()
    buffers = {}
    for path in files:
        name = "robot_study/test/"+path.relative_to(root).as_posix()
        with path.open("rb") as f:
            raw = f.read(180001)
        check(len(raw) <= 180000, "unexpected trial size")
        digest.update(name.encode()+b"\0"+sha256(raw).digest())
        buffers[name] = raw
    check(digest.hexdigest() == FILES, "robot file set differs from pinned version")
    for name, raw in buffers.items():
        # Protocol 0 stores the array as an escaped byte literal in a
        # STRING opcode. Parsing opcodes never calls the recorded globals.
        fields = [v for op, v, _ in pickletools.genops(raw) if op.name == "STRING"]
        check(len(fields) == 4 and fields[:3] == ["b", "f8", "<"], "unexpected array format")
        yield name, np.frombuffer(fields[-1].encode("latin-1"), "<f8").reshape((1601, 5), order="F")


def forecast(calibration, trials):
    fit = sensor["fit"](TIMES, 892, calibration)
    forecasts = {}
    for name, row in trials.items():
        hot, cold, et = row["probe_K"], row["target_K"], row["target_effusivity"]
        rc, beta = fit["resistance"], fit["beta"]

        def trace(ep, target, resistance, depth):
            return sensor["predict"](TIMES, hot, cold, ep, target, resistance, depth)["sensor_K"]

        forecasts[name] = dict(primary=trace(892, et, rc, beta), metal=trace(892, 23664, rc, beta),
                               nominal=trace(892, et, .001, .4),
                               rough=trace(1000, 20000 if row["material"] == "M" else 400, .001, .4),
                               ideal=trace(892, et, 0, 0), unchanged=[hot]*len(TIMES))
    return fit, forecasts


def metrics(prediction, observed, names):
    check(names and len(set(names)) == len(names) and set(names) <= prediction.keys() & observed.keys(),
          "unpaired or duplicate trials")

    def matrix(traces):
        rows = []
        for row in traces:
            check(np.shape(row) == TIMES.shape, "unpaired trace")
            rows.append(sensor["positive_series"](row))
        return np.asarray(rows)

    target = matrix(observed[k] for k in names)
    out = {}
    for method in ("unchanged", "ideal", "rough", "nominal", "metal", "primary"):
        values = matrix(prediction[k][method] for k in names)
        error = values-target
        mae = abs(error).mean(axis=1)
        out[method] = dict(n=len(names), mae=mae.mean(), bias=error.mean(), worst=mae.max(),
                           worst_trace=names[mae.argmax()], end_mae=abs(error[:, -1]).mean(),
                           peak=abs(error).max(), mean_at_1s=abs(error[:, 199]).mean())
    return out


def score_conditions(forecasts, observed, trials, matches_frozen_bytes):
    check(forecasts.keys() == observed.keys() == trials.keys(), "unpaired robot trial sets")
    scores = {}
    for material, count in (("M", 60), ("W", 90), ("CW", 90), ("all", 240)):
        names = [k for k, r in trials.items() if material == "all" or r["material"] == material]
        check(len(names) == count, "unexpected robot condition counts")
        part = metrics(forecasts, observed, names)
        # A numerically different replay can still be inspected. It cannot
        # claim a pass for the frozen experiment.
        part["passes"] = None
        if matches_frozen_bytes and material != "all":
            primary = part["primary"]["mae"]
            part["passes"] = bool(primary <= .5 and (material == "M" or all(
                primary <= .75*part[k]["mae"] for k in ("unchanged", "metal"))))
        scores[material] = part
    return scores


def replay(root):
    calibration, trials, held = [], {}, {}
    for name, data in robot_data(root):
        group = int(name.split("/")[2][2:])
        material = name.split("/")[3].split("_")[0]
        start = int(np.flatnonzero(data[:, 4] > 2.)[0])
        check(199 <= start <= 200 and np.max(abs(np.diff(data[:, 0])-.005)) < 1e-9, "unexpected contact timing")
        before = data[start-140:start-60]
        # The unheated sensor proxies ambient, column 3 proxies the cold block.
        row = dict(source=name, probe_K=273.15+float(before[:, 2].mean()),
                   target_K=273.15+float(before[:, 3 if material == "CW" else 1].mean()),
                   target_effusivity=23664 if material == "M" else 331)
        if group <= 10 and material == "M":
            row["observed_K"] = (data[start+1:start+1001, 2]+273.15).tolist()
            calibration.append(row)
        else:
            trials[name] = dict(row, material=material)
            held[name] = (data, start)
    check(len(calibration) == 30 and len(trials) == 240, "unexpected calibration split")
    fit, forecasts = forecast(calibration, trials)
    digest = sha256(json.dumps(forecasts, allow_nan=False).encode()).hexdigest()
    observed = {k: data[i+1:i+1001, 2]+273.15 for k, (data, i) in held.items()}
    scores = score_conditions(forecasts, observed, trials, digest == FROZEN)
    return dict(colour="Estimated", admitted=False, grants=[], calibration=fit, forecast_sha256=digest,
                matches_frozen_bytes=digest == FROZEN, scores=scores)


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("directory", type=Path, help="original robot_study/test directory")
    try:
        print(json.dumps(replay(cli.parse_args().directory), allow_nan=False))
    except (OSError, ArithmeticError, IndexError, TypeError, ValueError, RuntimeError) as err:
        print(json.dumps(dict(refusal="FCHEM-RUNG-OUT-OF-DOMAIN", reason=str(err), admitted=False, grants=[],
                              repair="Check pinned robot traces, pre-contact baselines and calibration.")))
        raise SystemExit(2) from err
