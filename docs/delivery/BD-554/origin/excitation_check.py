"""Rebuild each hydrogen counterpoise subtraction and score the frozen signed forecasts."""

import hashlib
import json
import math
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
import excitation as plan
import score
from study import check, number, read_json, refusal, report

BANDS = (2.95, 3.64, 5.50)


def fragment(data, count):
    ci = data["ci"]
    fit, direct = data["fit"], data["direct"]
    check(
        all(
            isinstance(v, list)
            and len(v) == 4
            and all(number(x) and x < 0 for x in v)
            and v[1] < v[0]
            and v[2] < v[0]
            and v[3] <= v[2]
            and (count == 4 or v[2] == v[3])
            for v in (fit, direct)
        )
        and number(ci["total"])
        and ci["total"] < direct[0]
        and all(number(ci[k]) and ci[k] >= 0 for k in ("residual", "independent", "weight"))
        and 0 < ci["weight"] <= 1
        and (ci["calls"] is None if count == 2 else type(ci["calls"]) is int and 1 <= ci["calls"] <= 65),
        "invalid fragment state",
    )
    return [*fit, *direct, ci["total"]]


def recover(raw, cfg):
    check(
        raw["schema"] == "fchem.h2.excitation.v1"
        and raw["lock"] == score.DIAGNOSTICS[plan.LOCK]
        and raw["colour"] == "Estimated"
        and raw["admitted"] is False
        and raw["grants"] == []
        and raw["post_reveal"] is True
        and raw["numerical_only"] is True
        and raw["writes_to_chemdb"] is False
        and raw["pyscf"] == cfg["pyscf"]
        and type(raw["workers"]) is int
        and raw["workers"] == cfg["workers"]
        and type(raw["prior_charge_s"]) is int
        and raw["prior_charge_s"] >= 0
        and number(raw["elapsed_s"])
        and 0 < raw["elapsed_s"] < cfg["electronic_s"] - raw["prior_charge_s"]
        and isinstance(raw["rows"], list)
        and len(raw["rows"]) == len(cfg["jobs"]) == 243,
        "unmatched excitation run",
    )
    controls = cfg["limits"]
    values = {}
    k = cfg["hartree_K"]
    ghost, residual, ratio, minimum = 0.0, 0.0, 0.0, 1.0
    for row, job in zip(raw["rows"], cfg["jobs"], strict=True):
        check(
            row["job"] == job
            and tuple(job) not in values
            and type(row["job"][1]) is int
            and number(row["job"][2])
            and number(row["wall_s"])
            and 0 < row["wall_s"] <= raw["elapsed_s"]
            and number(row["peak_MiB"])
            and 0 < row["peak_MiB"] < cfg["worker_MiB"]
            and isinstance(row["hartree"], list)
            and len(row["hartree"]) == 3,
            "bad excitation job or resource record",
        )
        mode, i, _ = job
        a, b, d = [fragment(v, n) for v, n in zip(row["hartree"], (2, 2, 4), strict=True)]
        for state in row["hartree"]:
            ci = state["ci"]
            err = max(ci["residual"], ci["independent"])
            residual = max(residual, err)
            ratio = max(ratio, err / cfg["tolerances"][mode][-1])
            minimum = min(minimum, ci["weight"])
        ghost = max(ghost, abs(a[7] - a[8]) * k, abs(b[7] - b[8]) * k)
        if cfg["orientations"][i][0] == cfg["orientations"][i][1]:
            ghost = max(ghost, k * max(abs(x - y) for x, y in zip(a, b, strict=True)))
        values[tuple(job)] = [math.fsum((z, -x, -y)) * k for x, y, z in zip(a, b, d, strict=True)]
    grid = np.asarray([[values["main", i, r] for r in cfg["r_A"]] for i in range(9)])
    earlier = np.asarray([c["energies_K"] for c in score.load_diagnostic(plan.OLD)["curves"][24:]])
    replay = float(abs(grid[:, :, 1:4] - earlier[:, :, :3]).max())
    repeats = [
        {"i": i, "r_A": r, "max_K": float(abs(np.subtract(v, values["main", i, r])).max())}
        for (mode, i, r), v in values.items()
        if mode == "tight"
    ]
    tests = {
        "replay": replay <= controls["old_K"],
        "ghost": ghost <= controls["ghost_K"],
        "residual": ratio <= controls["residual_factor"],
        "repeat": len(repeats) == 9 and all(z["max_K"] <= controls["repeat_K"] for z in repeats),
    }
    return grid, {
        "max_old_K": replay,
        "max_ghost_K": ghost,
        "max_residual": residual,
        "residual_ratio": ratio,
        "min_reference_weight": minimum,
        "repeats": repeats,
        "checks": tests,
    }


def stats(err, hit):
    return {
        "count": int(err.size),
        "hits": int(hit.sum()),
        "mean_K": float(err.mean()),
        "MAE_K": float(abs(err).mean()),
        "max_K": float(abs(err).max()),
    }


def compare(cfg, name, actual):
    forecast = cfg["forecasts"][name]
    pred = np.asarray(forecast["prediction_K"])
    check(actual.shape == pred.shape == (9, 26) and np.isfinite(actual).all(), "incomplete error surface")
    err = pred - actual
    hit = abs(err) <= np.maximum(forecast["absolute_K"], forecast["relative"] * abs(pred))
    weights = np.asarray(cfg["orientations"])[:, 3]
    mean = weights @ actual
    delta = weights @ err
    bands = np.searchsorted(BANDS, cfg["r_A"], side="right")
    well = [cfg["r_A"].index(r) for r in cfg["limits"]["well_A"]]
    tests = {
        "poses": int(hit.sum()) >= cfg["limits"]["hits"],
        "well": bool(np.all(abs(delta[well]) <= forecast["well_K"])),
        "negative": bool(np.all(mean[well] < 0)),
    }
    return {
        **stats(err, hit),
        "region": [stats(err[:, bands == j], hit[:, bands == j]) for j in range(4)],
        "actual_K": actual.tolist(),
        "error_K": err.tolist(),
        "within": hit.tolist(),
        "angular_K": mean.tolist(),
        "angular_error_K": delta.tolist(),
        "checks": tests,
        "passed": all(tests.values()),
    }


def evaluate(blob):
    cfg = plan.protocol()
    grid, controls = recover(read_json(blob), cfg)
    fit = grid[:, :, 7] - grid[:, :, 3]
    post = grid[:, :, 8] - grid[:, :, 7]
    increment = fit - (grid[:, :, 5] - grid[:, :, 1])
    check(
        np.allclose(
            increment + post,
            (grid[:, :, 8] - grid[:, :, 5]) - (grid[:, :, 3] - grid[:, :, 1]),
            atol=1e-10,
            rtol=0,
        ),
        "inconsistent correlation increment",
    )
    return report(
        schema="fchem.h2.excitation-score.v1",
        post_reveal=True,
        numerical_only=True,
        writes_to_chemdb=False,
        lock=score.DIAGNOSTICS[plan.LOCK],
        input_sha256=hashlib.sha256(blob).hexdigest(),
        controls=controls,
        integrate=all(controls["checks"].values()),
        r_A=cfg["r_A"],
        bands_A=list(BANDS),
        order=["DF-" + x for x in cfg["levels"][:4]] + cfg["levels"],
        interaction_K=grid.tolist(),
        increment_K=increment.tolist(),
        errors={"fitting": compare(cfg, "fitting", fit), "excitation": compare(cfg, "excitation", post)},
    )


if __name__ == "__main__":
    try:
        check(len(sys.argv) == 2, "supply a single excitation ledger")
        print(json.dumps(evaluate(Path(sys.argv[1]).read_bytes()), indent=2, allow_nan=False))
    except (ValueError, RuntimeError, TypeError, ArithmeticError, IndexError, KeyError, OSError) as exc:
        refusal(
            exc,
            "unresolved excitation comparison",
            "Check the protocol, component energies, jobs and gas eligibility.",
        )
